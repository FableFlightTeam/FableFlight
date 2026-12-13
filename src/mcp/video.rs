//! The approach trainer's training videos, for the AI copilot: tools the
//! `fableflight-mcp` bridge answers itself, with or without the game running,
//! by running the game's one-shot command (`fablegame --make-approach-video`,
//! approachmake.rs) as a process of its own. They answer with that command's
//! JSON, unchanged.
//!
//! - `resolve_approach`: the words to an approach and what the video would be (the dry run; a second or two).
//! - `make_approach_video`: the same, then the video started as a job; its id comes back at once.
//! - `video_status`: a job's progress (frames, pace, time left) and, at the end, its result.
//! - `video_cancel`: stops a job; nothing of it is kept.
//!
//! A video takes from minutes (with a GPU) to hours (software rendering), so the
//! tool does not wait for it. A job goes on if the bridge goes away; its file
//! lands where `resolve_approach` said it would.

use serde::Deserialize;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// How long a dry run may take (it reads the airport and procedure data).
pub const DRY_RUN_TIMEOUT: Duration = Duration::from_secs(120);
/// How long a cancelled job has to stop before it is killed.
const CANCEL_GRACE: Duration = Duration::from_secs(15);

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum VideoTool {
    ResolveApproach,
    MakeApproachVideo,
    VideoStatus,
    VideoCancel,
}

impl VideoTool {
    pub const ALL: [VideoTool; 4] = [VideoTool::ResolveApproach, VideoTool::MakeApproachVideo, VideoTool::VideoStatus, VideoTool::VideoCancel];

    pub fn from_name(name: &str) -> Option<VideoTool> {
        VideoTool::ALL.into_iter().find(|t| t.name() == name)
    }

    pub fn name(self) -> &'static str {
        match self {
            VideoTool::ResolveApproach => "resolve_approach",
            VideoTool::MakeApproachVideo => "make_approach_video",
            VideoTool::VideoStatus => "video_status",
            VideoTool::VideoCancel => "video_cancel",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            VideoTool::ResolveApproach => "Read what an approach training video would be, without making it: turns a city, an airport (ICAO/IATA/name) or a runway (\"Monterey\", \"KSFO 28R\", \"San Francisco, runway 28R\", \"KMRY RNAV 28L\", \"KSFO I28R\") into the published instrument approach, transition, aircraft, minimums and output file the video would use, with the defaults. status is ok, ambiguous (ask the user which of the choices; each choice has the exact query that selects it), not_found (with the choices that exist) or failed. Read-only and fast. Does not need the game running.",
            VideoTool::MakeApproachVideo => "Start making an approach training video (MP4, pilot's-eye view, coach captions and narration) from as little as a city's name. Same arguments and same answers as resolve_approach; when the approach is found it starts the render as a background job and returns at once with status started and a job_id: poll video_status (every minute or so) until it is done. Rendering takes minutes with a GPU, hours with software rendering. Does not need the game running; needs ffmpeg on the PATH. For familiarisation only, not for navigation.",
            VideoTool::VideoStatus => "Read the progress of approach video jobs: frames done and to do, seconds per frame, an estimate of the time left, and when finished the result (the file's path, its summary and the flight's debrief). Without job_id, lists every job of this session. Read-only.",
            VideoTool::VideoCancel => "Stop an approach video job; what it had made is deleted. Returns its final status.",
        }
    }

    pub fn annotations(self) -> Value {
        match self {
            VideoTool::ResolveApproach | VideoTool::VideoStatus => json!({ "readOnlyHint": true, "openWorldHint": false }),
            VideoTool::MakeApproachVideo => json!({ "readOnlyHint": false, "destructiveHint": false, "openWorldHint": true }),
            VideoTool::VideoCancel => json!({ "readOnlyHint": false, "destructiveHint": true, "openWorldHint": false }),
        }
    }

    pub fn schema(self) -> Value {
        match self {
            VideoTool::ResolveApproach | VideoTool::MakeApproachVideo => json!({
                "type": "object",
                "properties": {
                    "query": { "type": "string", "minLength": 1, "description": "A city, an airport (ICAO, IATA or name) and optionally the runway or approach: \"Monterey\", \"KSFO 28R\", \"San Francisco, runway 28R\", \"KMRY RNAV 28L\", \"ILS 28R at SFO\", \"KSFO I28R\"." },
                    "aircraft": { "type": "string", "description": "Aircraft key (c172 the default: the Cessna 172RG; also bonanza, dr400, g650, a320, 747 ...)." },
                    "transition": { "type": "string", "description": "The approach's transition (an initial approach fix's name), or \"none\" to start at the intermediate fix. Default: the first published one." },
                    "ending": { "type": "string", "enum": ["land", "missed", "surprise", "maybe"], "default": "land", "description": "Land; fly the published missed approach to its end (once round its hold where it has one); or let the trainer decide (a surprise go-around at minimums; \"maybe\" is the same, the game's own name for it)." },
                    "surprise_seed": { "type": "integer", "minimum": 0, "description": "With ending surprise: the seed, so the same seed decides the same way." },
                    "minimums_ft": { "type": "number", "minimum": -1000, "maximum": 20000, "description": "The DA or MDA from the current approach plate, feet MSL. Never guess it: without it the trainer uses its own default (200 ft above the threshold), which is not a published minimum, and the answer says so." },
                    "start": { "type": "string", "description": "Where the video starts: faf (the final approach fix, the default), start (before the first fix: much longer), or a number of seconds into the procedure." },
                    "hour": { "type": "number", "minimum": 0, "maximum": 24, "description": "Local hour of day, default 12." },
                    "weather": { "type": "string", "enum": ["clear", "fair", "hazy", "overcast", "windy", "storm"], "default": "clear" },
                    "size": { "type": "string", "description": "720p, 1080p (default), 4k or WIDTHxHEIGHT (even, 320x180 to 7680x4320)." },
                    "fps": { "type": "integer", "minimum": 10, "maximum": 120, "default": 30 },
                    "overlays": { "description": "What is drawn on the picture: \"default\" (coach captions, fix gates, profile strip), \"clean\", or a list of coach, gates, profile, plate, notice.", "oneOf": [{ "type": "string" }, { "type": "array", "items": { "type": "string", "enum": ["coach", "gates", "profile", "plate", "notice"] } }] },
                    "view": { "type": "string", "enum": ["cockpit", "chase", "cuts"], "default": "cockpit", "description": "The pilot's eye, behind the aircraft, or the cockpit with short outside shots at each change of phase." },
                    "max_seconds": { "type": "number", "minimum": 0.1, "description": "Stop after this much video (a short clip)." },
                    "out": { "type": "string", "description": "A folder (the name is made from the airport, the approach and the date) or a file ending in .mp4. Default: the user's Videos folder, under Fable Flight. An existing file is never overwritten." },
                    "offline": { "type": "boolean", "default": false, "description": "Use only cached scenery." },
                    "lang": { "type": "string", "description": "Language of the captions (en default; the narration is English only)." }
                },
                "required": ["query"],
                "additionalProperties": false
            }),
            VideoTool::VideoStatus => json!({
                "type": "object",
                "properties": { "job_id": { "type": "string", "description": "The id make_approach_video returned. Omit to list every job." } },
                "additionalProperties": false
            }),
            VideoTool::VideoCancel => json!({
                "type": "object",
                "properties": { "job_id": { "type": "string" } },
                "required": ["job_id"],
                "additionalProperties": false
            }),
        }
    }
}

/// The video tools as `tools/list` lists them.
pub fn catalog() -> Vec<Value> {
    VideoTool::ALL.iter().map(|t| json!({ "name": t.name(), "description": t.description(), "inputSchema": t.schema(), "annotations": t.annotations() })).collect()
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VideoArgs {
    pub query: String,
    pub aircraft: Option<String>,
    pub transition: Option<String>,
    pub ending: Option<String>,
    pub surprise_seed: Option<u64>,
    pub minimums_ft: Option<f64>,
    pub start: Option<Value>,
    pub hour: Option<f64>,
    pub weather: Option<String>,
    pub size: Option<String>,
    pub fps: Option<u32>,
    pub overlays: Option<Value>,
    pub view: Option<String>,
    pub max_seconds: Option<f64>,
    pub out: Option<String>,
    pub offline: Option<bool>,
    pub lang: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JobArgs {
    pub job_id: Option<String>,
}

/// The tool's arguments as the command's (after the program's name). The
/// command checks the values; this only puts them in its words.
pub fn command_args(args: &Value, dry_run: bool) -> Result<Vec<String>, String> {
    let a: VideoArgs = super::tools::parse(args)?;
    if a.query.trim().is_empty() {
        return Err("query: give a city, an airport or a runway".into());
    }
    let mut v: Vec<String> = vec!["--make-approach-video".into(), a.query.trim().to_string()];
    let mut push = |k: &str, x: String| {
        v.push(k.into());
        v.push(x);
    };
    let num = |x: f64| if x.fract() == 0.0 && x.abs() < 1e15 { format!("{}", x as i64) } else { format!("{x}") };
    if let Some(x) = a.aircraft {
        push("--aircraft", x);
    }
    if let Some(x) = a.transition {
        push("--transition", x);
    }
    match (a.ending.as_deref().map(str::to_ascii_lowercase).as_deref(), a.surprise_seed) {
        (Some("surprise") | Some("maybe"), Some(seed)) | (None, Some(seed)) => push("--surprise", seed.to_string()),
        (Some(e), _) => push("--ending", e.to_string()),
        (None, None) => {}
    }
    if let Some(x) = a.minimums_ft {
        push("--minimums", num(x));
    }
    match a.start {
        Some(Value::String(s)) => push("--from", s),
        Some(Value::Number(n)) => push("--from", n.to_string()),
        Some(other) => return Err(format!("start: expected faf, start or seconds, got {other}")),
        None => {}
    }
    if let Some(x) = a.hour {
        push("--time", num(x));
    }
    if let Some(x) = a.weather {
        push("--weather", x);
    }
    if let Some(x) = a.size {
        push("--video-size", x);
    }
    if let Some(x) = a.fps {
        push("--video-fps", x.to_string());
    }
    match a.overlays {
        Some(Value::String(s)) => push("--video-overlays", s),
        Some(Value::Array(l)) => {
            let w: Vec<String> = l.iter().map(|x| x.as_str().map(str::to_string).ok_or_else(|| format!("overlays: expected names, got {x}"))).collect::<Result<_, _>>()?;
            push("--video-overlays", if w.is_empty() { "clean".into() } else { w.join(",") });
        }
        Some(other) => return Err(format!("overlays: expected a string or a list, got {other}")),
        None => {}
    }
    if let Some(x) = a.view {
        push("--video-view", x);
    }
    if let Some(x) = a.max_seconds {
        push("--video-max-seconds", num(x));
    }
    if let Some(x) = a.out {
        push("--out", x);
    }
    if let Some(x) = a.lang {
        push("--lang", x);
    }
    if a.offline == Some(true) {
        v.push("--offline".into());
    }
    if dry_run {
        v.push("--dry-run".into());
    }
    Ok(v)
}

/// The job's own command, after its dry run's `plan`: on the file the plan named, and with the
/// surprise seed the plan drew (a surprise asked for without one is decided by the clock: the
/// job must use the one the answer reports, not draw another).
pub fn job_args(args: &Value, plan: &Value) -> Result<Vec<String>, String> {
    let mut args = args.clone();
    if let (Some(seed), Value::Object(m)) = (plan["surprise_seed"].as_u64(), &mut args) {
        m.insert("surprise_seed".into(), json!(seed));
    }
    let mut a = command_args(&args, false)?;
    if let Some(out) = plan["out"].as_str() {
        a.extend(["--out".to_string(), out.to_string()]);
    }
    Ok(a)
}

/// The game: `FABLEFLIGHT_GAME`, else `fablegame` beside the bridge.
pub fn game_exe() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("FABLEFLIGHT_GAME").map(PathBuf::from).filter(|p| p.is_file()) {
        return Some(p);
    }
    let me = std::env::current_exe().ok()?;
    let p = me.with_file_name(if cfg!(windows) { "fablegame.exe" } else { "fablegame" });
    p.is_file().then_some(p)
}

fn no_game() -> String {
    "the game (fablegame) was not found beside fableflight-mcp; set FABLEFLIGHT_GAME to its path".into()
}

/// Puts a child in a process group of its own (on Unix), so that it can be stopped with
/// everything it starts: the video run's `xvfb-run`, its X server and the game under it.
pub fn own_group(cmd: &mut Command) {
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    #[cfg(not(unix))]
    let _ = cmd;
}

/// Stops a child started with [`own_group`] and everything in its group: asked to (TERM),
/// made to (KILL) once it has gone or after `grace`; and waited for, so none is left a zombie.
/// (Elsewhere than Unix, the child alone.)
pub fn stop_tree(child: &mut Child, grace: Duration) {
    #[cfg(not(unix))]
    let _ = grace;
    #[cfg(unix)]
    {
        let group = format!("-{}", child.id());
        let signal = |s: &str| {
            let _ = Command::new("kill").args([s, "--", group.as_str()]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
        };
        signal("-TERM");
        let t0 = Instant::now();
        while t0.elapsed() < grace && child.try_wait().ok().flatten().is_none() {
            std::thread::sleep(Duration::from_millis(50));
        }
        signal("-KILL");
    }
    let _ = child.kill();
    let _ = child.wait();
}

/// The command's last line of JSON: its answer.
fn last_json(out: &str) -> Option<Value> {
    out.lines().rev().find(|l| l.starts_with('{')).and_then(|l| serde_json::from_str(l).ok())
}

/// Runs the command to its end (a dry run) and gives its answer.
pub fn run_once(exe: &Path, args: &[String], timeout: Duration) -> Result<Value, String> {
    let mut child = Command::new(exe).args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|e| format!("{}: {e}", exe.display()))?;
    let mut out = child.stdout.take().ok_or("no output")?;
    let reader = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = std::io::Read::read_to_string(&mut out, &mut s);
        s
    });
    let t0 = Instant::now();
    loop {
        if child.try_wait().map_err(|e| e.to_string())?.is_some() {
            break;
        }
        if t0.elapsed() > timeout {
            let _ = child.kill();
            let _ = child.wait();
            return Err(format!("the game took more than {} s to answer", timeout.as_secs()));
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let s = reader.join().unwrap_or_default();
    last_json(&s).ok_or_else(|| "the game gave no answer".into())
}

/// A job's state, as the reader of its output keeps it.
#[derive(Default)]
struct State {
    plan: Option<Value>,
    progress: Option<Value>,
    result: Option<Value>,
    exit: Option<i32>,
    cancelled: bool,
}

/// A video being made.
struct Job {
    id: String,
    started: Instant,
    child: Arc<parking_lot::Mutex<Child>>,
    stdin: Option<ChildStdin>,
    state: Arc<parking_lot::Mutex<State>>,
    plan: Value,
}

/// The jobs of this session.
#[derive(Default)]
pub struct Jobs {
    next: u32,
    jobs: Vec<Job>,
}

impl Jobs {
    /// Answers one of the video tools: the result's JSON, and whether it is an error.
    pub fn call(&mut self, tool: VideoTool, args: &Value) -> (Value, bool) {
        let r = match tool {
            VideoTool::ResolveApproach => self.resolve(args),
            VideoTool::MakeApproachVideo => self.make(args),
            VideoTool::VideoStatus => self.status(args),
            VideoTool::VideoCancel => self.cancel(args),
        };
        match r {
            Ok(v) => {
                let failed = v["status"] == "failed";
                (v, failed)
            }
            Err(e) => (json!({ "status": "failed", "error": e }), true),
        }
    }

    fn resolve(&mut self, args: &Value) -> Result<Value, String> {
        let a = command_args(args, true)?;
        run_once(&game_exe().ok_or_else(no_game)?, &a, DRY_RUN_TIMEOUT)
    }

    fn make(&mut self, args: &Value) -> Result<Value, String> {
        let exe = game_exe().ok_or_else(no_game)?;
        // first what it would be: a question back, or not found, ends here.
        let plan = run_once(&exe, &command_args(args, true)?, DRY_RUN_TIMEOUT)?;
        if plan["status"] != "ok" {
            return Ok(plan);
        }
        // then the job, on the file the plan named (another name if it is taken meanwhile), and its seed.
        let a = job_args(args, &plan)?;
        let mut cmd = Command::new(&exe);
        cmd.args(&a).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
        own_group(&mut cmd);
        let mut child = cmd.spawn().map_err(|e| format!("{}: {e}", exe.display()))?;
        let stdin = child.stdin.take();
        let out = child.stdout.take().ok_or("no output")?;
        let child = Arc::new(parking_lot::Mutex::new(child));
        let state = Arc::new(parking_lot::Mutex::new(State::default()));
        let (st, ch) = (state.clone(), child.clone());
        std::thread::spawn(move || {
            for l in BufReader::new(out).lines().map_while(Result::ok) {
                let mut s = st.lock();
                if let Some(j) = l.strip_prefix("progress ") {
                    s.progress = serde_json::from_str(j).ok();
                } else if let Some(j) = l.strip_prefix("plan ") {
                    s.plan = serde_json::from_str(j).ok();
                } else if l.starts_with('{') {
                    s.result = serde_json::from_str(&l).ok();
                }
            }
            loop {
                if let Ok(Some(e)) = ch.lock().try_wait() {
                    st.lock().exit = Some(e.code().unwrap_or(-1));
                    break;
                }
                std::thread::sleep(Duration::from_millis(200));
            }
        });
        self.next += 1;
        let id = format!("v{}", self.next);
        self.jobs.push(Job { id: id.clone(), started: Instant::now(), child, stdin, state, plan: plan.clone() });
        Ok(json!({
            "status": "started",
            "job_id": id,
            "out": plan["out"],
            "plan": plan,
            "next": "Poll video_status with this job_id about once a minute until its state is ok, failed or cancelled. video_cancel stops it.",
        }))
    }

    fn status(&mut self, args: &Value) -> Result<Value, String> {
        let a: JobArgs = super::tools::parse(args)?;
        match a.job_id {
            Some(id) => self.jobs.iter().find(|j| j.id == id).map(report).ok_or_else(|| format!("no video job {id}")),
            None => Ok(json!({ "status": "ok", "jobs": self.jobs.iter().map(report).collect::<Vec<_>>() })),
        }
    }

    fn cancel(&mut self, args: &Value) -> Result<Value, String> {
        let a: JobArgs = super::tools::parse(args)?;
        let id = a.job_id.ok_or("job_id is required")?;
        let job = self.jobs.iter_mut().find(|j| j.id == id).ok_or_else(|| format!("no video job {id}"))?;
        if job.state.lock().exit.is_none() {
            job.state.lock().cancelled = true;
            // asked to stop (it deletes what it made); killed if it does not.
            if let Some(mut s) = job.stdin.take() {
                let _ = s.write_all(b"cancel\n").and_then(|_| s.flush());
            }
            let t0 = Instant::now();
            while job.state.lock().exit.is_none() && t0.elapsed() < CANCEL_GRACE {
                std::thread::sleep(Duration::from_millis(100));
            }
            if job.state.lock().exit.is_none() {
                stop_tree(&mut job.child.lock(), Duration::from_secs(2));
            }
        }
        Ok(report(job))
    }
}

/// A job as video_status tells it.
fn report(j: &Job) -> Value {
    let s = j.state.lock();
    let state = match (&s.result, s.exit) {
        (Some(r), _) => r["status"].as_str().unwrap_or("failed").to_string(),
        (None, Some(_)) if s.cancelled => "cancelled".into(),
        (None, Some(_)) => "failed".into(),
        (None, None) => "running".into(),
    };
    let p = s.progress.clone().unwrap_or(Value::Null);
    let (frame, frames, spf) = (p["frame"].as_u64().unwrap_or(0), p["frames"].as_u64(), p["sec_per_frame"].as_f64().unwrap_or(0.0));
    let eta = frames.filter(|_| spf > 0.0 && state == "running").map(|n| (n.saturating_sub(frame) as f64 * spf).round());
    let plan = s.plan.as_ref().unwrap_or(&j.plan);
    json!({
        "status": "ok",
        "job_id": j.id,
        "state": state,
        "elapsed_s": j.started.elapsed().as_secs(),
        "out": plan["out"],
        "approach": plan["resolved"]["title"],
        "airport": plan["resolved"]["airport"],
        "progress": p,
        "eta_s": eta,
        "exit_code": s.exit,
        "result": s.result,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tools_and_arguments() {
        for t in VideoTool::ALL {
            assert_eq!(VideoTool::from_name(t.name()), Some(t));
            assert_eq!(t.schema()["type"], "object");
            assert!(super::super::tools::Tool::from_name(t.name()).is_none(), "{} is the bridge's own", t.name());
        }
        assert_eq!(VideoTool::MakeApproachVideo.schema()["required"], json!(["query"]));
        let a = command_args(&json!({"query": " Monterey ", "aircraft": "bonanza", "ending": "surprise", "surprise_seed": 7, "minimums_ft": 457.0, "start": "faf", "hour": 18.5, "weather": "hazy", "size": "640x360", "fps": 24, "overlays": ["coach", "plate"], "view": "cuts", "max_seconds": 6, "out": "/tmp/v", "offline": true, "lang": "fr"}), true).unwrap();
        let has = |k: &str, v: &str| a.windows(2).any(|w| w[0] == k && w[1] == v);
        assert!(has("--make-approach-video", "Monterey") && has("--aircraft", "bonanza") && has("--surprise", "7") && has("--minimums", "457") && has("--from", "faf"));
        assert!(has("--time", "18.5") && has("--weather", "hazy") && has("--video-size", "640x360") && has("--video-fps", "24") && has("--video-overlays", "coach,plate"));
        assert!(has("--video-view", "cuts") && has("--video-max-seconds", "6") && has("--out", "/tmp/v") && has("--lang", "fr"));
        assert!(a.contains(&"--offline".to_string()) && a.last().unwrap() == "--dry-run");
        let b = command_args(&json!({"query": "KSFO 28R", "ending": "missed", "start": 1150}), false).unwrap();
        assert_eq!(b, ["--make-approach-video", "KSFO 28R", "--ending", "missed", "--from", "1150"]);
        assert!(command_args(&json!({"query": "KSFO", "speed": 3}), true).is_err());
        assert!(command_args(&json!({"query": "  "}), true).is_err());
        assert!(command_args(&json!({}), true).is_err());
        assert_eq!(last_json("progress {\"a\":1}\n{\"status\":\"ok\"}\n"), Some(json!({"status": "ok"})));
    }

    /// The job is run with the seed its dry run drew and reported, not one of its own.
    #[test]
    fn job_uses_the_reported_seed() {
        let plan = json!({"status": "ok", "out": "/v/KSFO-I28R.mp4", "ending": "surprise", "surprise_seed": 424242});
        for ending in ["surprise", "maybe"] {
            let a = job_args(&json!({"query": "KSFO 28R", "ending": ending}), &plan).unwrap();
            let has = |k: &str, v: &str| a.windows(2).any(|w| w[0] == k && w[1] == v);
            assert!(has("--surprise", "424242") && has("--out", "/v/KSFO-I28R.mp4") && !a.contains(&"--dry-run".to_string()), "{a:?}");
        }
        // a seed given is the one used; no surprise, no seed.
        let a = job_args(&json!({"query": "KSFO 28R", "ending": "surprise", "surprise_seed": 7}), &json!({"surprise_seed": 7})).unwrap();
        assert!(a.windows(2).any(|w| w[0] == "--surprise" && w[1] == "7"));
        let a = job_args(&json!({"query": "KSFO 28R", "ending": "land"}), &json!({"ending": "land"})).unwrap();
        assert!(!a.contains(&"--surprise".to_string()), "{a:?}");
    }
}
