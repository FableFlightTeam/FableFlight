//! The MCP bridge on its own: no GPU, no game, just the stdio protocol.

use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

struct Bridge {
    child: Child,
    stdin: ChildStdin,
    lines: Receiver<String>,
    home: std::path::PathBuf,
}

static BRIDGES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

impl Bridge {
    fn start() -> Self {
        // (the video tools run the game: a home of the test's own, so nothing of the user's is read or written)
        let n = BRIDGES.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let home = std::env::temp_dir().join(format!("fableflight-mcp-test-{}-{n}", std::process::id()));
        let mut child = Command::new(env!("CARGO_BIN_EXE_fableflight-mcp"))
            // A port nothing is listening on: tool calls must answer with a
            // useful tool-level error instead of hanging.
            .env("FABLEFLIGHT_MCP_PORT", "1")
            .env("FABLEFLIGHT_GAME", env!("CARGO_BIN_EXE_fablegame"))
            .env("HOME", &home)
            .env("XDG_CONFIG_HOME", home.join("config"))
            .env("XDG_CACHE_HOME", home.join("cache"))
            .env("XDG_DATA_HOME", home.join("data"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("start fableflight-mcp");
        let stdin = child.stdin.take().expect("stdin");
        let stdout = child.stdout.take().expect("stdout");
        let (tx, lines) = channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                if tx.send(line).is_err() {
                    break;
                }
            }
        });
        Self { child, stdin, lines, home }
    }

    fn send(&mut self, message: Value) {
        writeln!(self.stdin, "{message}").expect("write MCP message");
        self.stdin.flush().expect("flush MCP message");
    }

    fn receive(&mut self) -> Value {
        self.receive_within(10)
    }

    fn receive_within(&mut self, secs: u64) -> Value {
        let line = self.lines.recv_timeout(Duration::from_secs(secs)).expect("a response from the bridge");
        serde_json::from_str(&line).expect("a JSON-RPC response")
    }

    /// A tool's answer: its JSON, and whether it is an error.
    fn call(&mut self, id: u64, name: &str, arguments: Value) -> (Value, bool) {
        self.send(json!({ "jsonrpc": "2.0", "id": id, "method": "tools/call", "params": { "name": name, "arguments": arguments } }));
        let r = self.receive_within(120);
        assert_eq!(r["id"], id);
        let text = r["result"]["content"][0]["text"].as_str().expect("a text result").to_string();
        (serde_json::from_str(&text).unwrap_or(Value::String(text)), r["result"]["isError"] == true)
    }
}

impl Drop for Bridge {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = std::fs::remove_dir_all(&self.home);
    }
}

#[test]
fn handshake_tools_and_offline_error() {
    let mut bridge = Bridge::start();
    bridge.send(json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {
            "protocolVersion": "2025-11-25",
            "capabilities": {},
            "clientInfo": { "name": "test", "version": "0" }
        }
    }));
    let init = bridge.receive();
    assert_eq!(init["result"]["protocolVersion"], "2025-11-25");
    assert!(init["result"]["instructions"].as_str().unwrap().contains("copilot"));

    bridge.send(json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }));
    bridge.send(json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }));
    let tools = bridge.receive();
    let names: Vec<&str> = tools["result"]["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap()).collect();
    for wanted in [
        "get_aircraft_state",
        "get_navigation",
        "get_environment",
        "get_traffic",
        "get_airport_info",
        "set_aircraft_config",
        "set_engine",
        "set_radios",
        "set_autopilot",
        "set_environment",
        "place_aircraft",
        "take_screenshot",
        "resolve_approach",
        "make_approach_video",
        "video_status",
        "video_cancel",
    ] {
        assert!(names.contains(&wanted), "missing {wanted} in {names:?}");
    }
    assert!(tools["result"]["tools"].as_array().unwrap().iter().all(|t| t["inputSchema"]["type"] == "object"));

    bridge.send(json!({ "jsonrpc": "2.0", "id": 3, "method": "ping" }));
    assert_eq!(bridge.receive()["result"], json!({}));

    bridge.send(json!({ "jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": { "name": "get_aircraft_state", "arguments": {} } }));
    let call = bridge.receive();
    assert_eq!(call["result"]["isError"], true, "no game is running on port 1");
    assert!(call["result"]["content"][0]["text"].as_str().unwrap().contains("not running"));
}

/// The approach video tools, answered by the bridge itself through the game's
/// one-shot command: no game running, no window, nothing rendered.
#[test]
fn approach_video_tools_without_the_game() {
    let mut bridge = Bridge::start();
    bridge.send(json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": { "protocolVersion": "2025-11-25", "capabilities": {}, "clientInfo": { "name": "test", "version": "0" } } }));
    assert!(bridge.receive()["result"]["instructions"].as_str().unwrap().contains("make_approach_video"));
    bridge.send(json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }));
    let tools = bridge.receive();
    let make = tools["result"]["tools"].as_array().unwrap().iter().find(|t| t["name"] == "make_approach_video").expect("make_approach_video listed").clone();
    assert_eq!(make["inputSchema"]["required"], json!(["query"]));
    for p in ["aircraft", "ending", "minimums_ft", "size", "fps", "overlays", "view", "max_seconds", "out"] {
        assert!(make["inputSchema"]["properties"][p].is_object(), "{p}");
    }

    // a city alone: the approach and the video it would make, as the command's dry run says it.
    let (v, err) = bridge.call(3, "resolve_approach", json!({ "query": "Monterey" }));
    assert!(!err, "{v}");
    assert_eq!((v["status"].as_str(), v["dry_run"].as_bool(), v["resolved"]["airport"].as_str()), (Some("ok"), Some(true), Some("KMRY")), "{v}");
    assert_eq!(v["minimums"]["source"], "trainer_default");
    assert_eq!(v["aircraft"]["key"], "c172");
    assert!(v["out"].as_str().unwrap().ends_with(".mp4") && v["notice"].as_str().unwrap().contains("not for navigation"));
    assert!(v["job"]["video"].is_null() && v["job"]["width"] == 1920, "the job is flat: {}", v["job"]);

    // the user's choices carried through.
    let (v, _) = bridge.call(4, "resolve_approach", json!({ "query": "KSFO 28R", "aircraft": "bonanza", "ending": "missed", "minimums_ft": 213, "size": "720p", "overlays": ["coach"] }));
    assert_eq!((v["resolved"]["approach"].as_str(), v["aircraft"]["key"].as_str(), v["ending"].as_str(), v["minimums"]["source"].as_str()), (Some("I28R"), Some("bonanza"), Some("missed"), Some("entered")), "{v}");
    assert_eq!((v["job"]["width"].as_u64(), v["job"]["overlays"]["gates"].as_bool()), (Some(1280), Some(false)));

    // ambiguous: a question back, and nothing started.
    let (v, err) = bridge.call(5, "make_approach_video", json!({ "query": "New York" }));
    assert!(!err && v["status"] == "ambiguous" && v["what"] == "airport", "{v}");
    assert!(v["choices"].as_array().unwrap().iter().any(|c| c["query"] == "KJFK"), "{v}");
    let (v, _) = bridge.call(6, "video_status", json!({}));
    assert_eq!(v["jobs"], json!([]), "{v}");

    // not found, a bad value, a bad argument.
    let (v, err) = bridge.call(7, "resolve_approach", json!({ "query": "zzzzqqq" }));
    assert!(!err && v["status"] == "not_found", "{v}");
    let (v, err) = bridge.call(8, "resolve_approach", json!({ "query": "KSFO", "weather": "fog" }));
    assert!(err && v["status"] == "failed" && v["error"].as_str().unwrap().contains("weather"), "{v}");
    let (v, err) = bridge.call(9, "make_approach_video", json!({ "query": "KSFO", "speed": 3 }));
    assert!(err && v["error"].as_str().unwrap().contains("invalid arguments"), "{v}");
    let (v, err) = bridge.call(10, "video_status", json!({ "job_id": "v9" }));
    assert!(err && v["error"].as_str().unwrap().contains("no video job"), "{v}");
}
