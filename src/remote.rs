//! Control from other programs over UDP, on this computer or another: remote
//! panels, cockpit hardware, scripts. Switched on in Settings, Network, or
//! with `--udp [PORT]`; docs/udp.md.
//!
//! Each packet is one JSON object, with any of these:
//!
//! - `"set": {"throttle": 0.6, "gear": true}`: puts controls where they are
//!   told; `null` gives the stick, pedals or a brake back.
//! - `"step": {"ap_heading_deg": 1}`: moves them by as much (a rotary encoder).
//! - `"do": ["flaps_down"]`: the game's own actions, once each; `"hold"` and
//!   `"release"` keep an action's key down.
//! - `"call": {"set_environment": {...}}`: the copilot's tools (docs/mcp.md).
//! - `"get": ["ias_kt"]` answers once; `"subscribe"` with `"rate"` keeps
//!   sending. `"all"` is every value.
//! - `"timeout": 2`: when nothing comes from this program for 2 s, lets go of
//!   the stick, pedals, brakes and held keys.
//! - `"discover": true`: who is there, for finding the game on the network.
//! - `"key"`: the one set in the game, from other computers.
//! - `"list": true` answers with every name there is.
//!
//! The answers are JSON objects as well: `values`, `results`, `list`, `errors`.
//! The socket never blocks: the game reads it on its main thread.

use crate::*;
use serde_json::{Map, Value, json};
use crate::plane::heli::engine::Phase;
use std::net::{Ipv4Addr, SocketAddr, UdpSocket};

pub(crate) const DEFAULT_PORT: u16 = 42762;
/// Packets read at a time, and programs sent values to, at most.
const MAX_PACKETS: usize = 512;
const MAX_SUBS: usize = 64;
/// A program not heard from for this long (s) is sent no more.
const SUB_LIFE: f64 = 30.0;
/// knots in a metre a second
const KT: f64 = 1.943_84;

/// Whether it is on, open to the network, and its port (settings.rs).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Prefs {
    pub on: bool,
    pub lan: bool,
    pub port: u16,
    /// what other computers' packets must carry as `"key"` (empty: nothing)
    pub key: String,
}

impl Default for Prefs {
    fn default() -> Self {
        Prefs { on: false, lan: false, port: DEFAULT_PORT, key: String::new() }
    }
}

/// What can be read, and mostly set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ref {
    // set and read (`SETTABLE`)
    Pitch, Roll, Yaw, BrakeLeft, BrakeRight, ParkingBrake, Throttle, Mixture, Prop, CowlFlaps, CarbHeat,
    Reverse, Ignition, Starter, FlapHandle, GearHandle, Speedbrake, Trim, Canopy, Battery, LandingLights,
    NavLights, Strobes, PitotHeat, AntiIce, FuelPump, FuelSelector, ApOn, ApHeading, ApAltitude, ApVs,
    ApSpeed, AutoThrottle, NavFreq, AdfFreq, Obs, Baro, FailEngine, FailAlternator, FailBattery, FailVacuum,
    FailPitot, FailStatic, FailFuelLeak,
    // read only (`READINGS`)
    FlapPos, GearPos, Lat, Lon, AltFt, AglFt, AltIndicated, PitchDeg, RollDeg, Heading, IasKt, TasKt, GsKt,
    VsFpm, Mach, Alpha, Load, Rpm, N1, Running, FuelFlow, Fuel, Volts, Stall, OnGround, Paused, SimTime, Utc,
    NavNeedle, NavSlope, NavDme,
    // a helicopter's engines, from 0
    EngineRunning(u8), EngineNg(u8), EngineTorque(u8), EngineTot(u8), EngineFlow(u8),
}

/// The values that can be set (and read).
const SETTABLE: &[(&str, Ref)] = &[
    ("pitch", Ref::Pitch),
    ("roll", Ref::Roll),
    ("rudder", Ref::Yaw),
    ("brake_left", Ref::BrakeLeft),
    ("brake_right", Ref::BrakeRight),
    ("parking_brake", Ref::ParkingBrake),
    ("throttle", Ref::Throttle),
    ("mixture", Ref::Mixture),
    ("propeller", Ref::Prop),
    ("cowl_flaps", Ref::CowlFlaps),
    ("carb_heat", Ref::CarbHeat),
    ("reverse", Ref::Reverse),
    ("ignition", Ref::Ignition),
    ("starter", Ref::Starter),
    ("flaps", Ref::FlapHandle),
    ("gear", Ref::GearHandle),
    ("speedbrake", Ref::Speedbrake),
    ("trim", Ref::Trim),
    ("canopy", Ref::Canopy),
    ("battery", Ref::Battery),
    ("landing_lights", Ref::LandingLights),
    ("nav_lights", Ref::NavLights),
    ("strobes", Ref::Strobes),
    ("pitot_heat", Ref::PitotHeat),
    ("anti_ice", Ref::AntiIce),
    ("fuel_pump", Ref::FuelPump),
    ("fuel_selector", Ref::FuelSelector),
    ("ap", Ref::ApOn),
    ("ap_heading_deg", Ref::ApHeading),
    ("ap_altitude_ft", Ref::ApAltitude),
    ("ap_vs_fpm", Ref::ApVs),
    ("ap_speed_kt", Ref::ApSpeed),
    ("autothrottle", Ref::AutoThrottle),
    ("nav1_mhz", Ref::NavFreq),
    ("adf_khz", Ref::AdfFreq),
    ("obs_deg", Ref::Obs),
    ("altimeter_hpa", Ref::Baro),
    ("fail_engine", Ref::FailEngine),
    ("fail_alternator", Ref::FailAlternator),
    ("fail_battery", Ref::FailBattery),
    ("fail_vacuum", Ref::FailVacuum),
    ("fail_pitot", Ref::FailPitot),
    ("fail_static", Ref::FailStatic),
    ("fail_fuel_leak", Ref::FailFuelLeak),
];

/// The values that can only be read.
const READINGS: &[(&str, Ref)] = &[
    ("flaps_position", Ref::FlapPos),
    ("gear_position", Ref::GearPos),
    ("latitude_deg", Ref::Lat),
    ("longitude_deg", Ref::Lon),
    ("altitude_ft", Ref::AltFt),
    ("height_ft", Ref::AglFt),
    ("altimeter_ft", Ref::AltIndicated),
    ("pitch_deg", Ref::PitchDeg),
    ("roll_deg", Ref::RollDeg),
    ("heading_deg", Ref::Heading),
    ("ias_kt", Ref::IasKt),
    ("tas_kt", Ref::TasKt),
    ("ground_speed_kt", Ref::GsKt),
    ("vertical_speed_fpm", Ref::VsFpm),
    ("mach", Ref::Mach),
    ("alpha_deg", Ref::Alpha),
    ("load_g", Ref::Load),
    ("rpm", Ref::Rpm),
    ("n1_percent", Ref::N1),
    ("running", Ref::Running),
    ("fuel_flow_kg_h", Ref::FuelFlow),
    ("fuel_kg", Ref::Fuel),
    ("volts", Ref::Volts),
    ("stall", Ref::Stall),
    ("on_ground", Ref::OnGround),
    ("paused", Ref::Paused),
    ("sim_time_s", Ref::SimTime),
    ("utc_hours", Ref::Utc),
    ("nav1_needle", Ref::NavNeedle),
    ("nav1_slope", Ref::NavSlope),
    ("nav1_dme_nm", Ref::NavDme),
    ("engine1_running", Ref::EngineRunning(0)),
    ("engine2_running", Ref::EngineRunning(1)),
    ("engine1_ng_percent", Ref::EngineNg(0)),
    ("engine2_ng_percent", Ref::EngineNg(1)),
    ("engine1_torque_percent", Ref::EngineTorque(0)),
    ("engine2_torque_percent", Ref::EngineTorque(1)),
    ("engine1_tot_c", Ref::EngineTot(0)),
    ("engine2_tot_c", Ref::EngineTot(1)),
    ("engine1_fuel_flow_kg_h", Ref::EngineFlow(0)),
    ("engine2_fuel_flow_kg_h", Ref::EngineFlow(1)),
];

fn settable(name: &str) -> Result<Ref, String> {
    match SETTABLE.iter().find(|(n, _)| *n == name) {
        Some(&(_, r)) => Ok(r),
        None if READINGS.iter().any(|(n, _)| *n == name) => Err(format!("{name} can only be read")),
        None => Err(format!("unknown value {name}")),
    }
}

fn names(v: &Value) -> Vec<&str> {
    match v {
        Value::String(s) => vec![s.as_str()],
        Value::Array(a) => a.iter().filter_map(Value::as_str).collect(),
        _ => Vec::new(),
    }
}

/// The values asked for by name ("all": every one), the unknown ones into `errors`.
fn wanted(v: &Value, errors: &mut Vec<String>) -> Vec<(&'static str, Ref)> {
    let every = || SETTABLE.iter().chain(READINGS).copied();
    let mut out = Vec::new();
    for n in names(v) {
        if n == "all" {
            return every().collect();
        }
        match every().find(|(m, _)| *m == n) {
            Some(e) => out.push(e),
            None => errors.push(format!("unknown value {n}")),
        }
    }
    out
}

/// A number, or true and false as 1 and 0.
fn number(v: &Value) -> Option<f64> {
    v.as_f64().or_else(|| v.as_bool().map(|b| b as u8 as f64)).filter(|x| x.is_finite())
}

fn known_action(id: &str) -> bool {
    Game::action_key(id).is_some() || aircraft::c172::cabin::MOUSE_ACTIONS.contains(&id)
}

// ---------------------------------------------------------------- the link

struct Sub {
    to: SocketAddr,
    what: Vec<(&'static str, Ref)>,
    every: f64,
    due: f64,
    /// when the program was last heard from
    heard: f64,
}

/// A program that asked for the controls to be let go when it falls silent.
struct Guard {
    from: SocketAddr,
    after: f64,
    heard: f64,
}

/// What the outside controls are at: they stay where they were last put, so
/// a program need only send what has changed.
#[derive(Clone, Copy, Debug, Default)]
struct Held {
    pitch: Option<f64>,
    roll: Option<f64>,
    yaw: Option<f64>,
    brakes: [f64; 2],
    starter: bool,
    reverse: bool,
}

/// The socket, who is sent what, and the outside controls.
pub(crate) struct Link {
    sock: UdpSocket,
    subs: Vec<Sub>,
    /// a packet has come in: a program is flying, or watching
    heard: bool,
    held: Held,
    /// the keys held down for a program
    keys: Vec<KeyCode>,
    guards: Vec<Guard>,
}

impl Link {
    pub(crate) fn open(port: u16, lan: bool) -> std::io::Result<Link> {
        let sock = UdpSocket::bind((if lan { Ipv4Addr::UNSPECIFIED } else { Ipv4Addr::LOCALHOST }, port))?;
        sock.set_nonblocking(true)?;
        log::info!("UDP control: listening on {}{}", sock.local_addr()?, if lan { ", open to the network" } else { "" });
        Ok(Link { sock, subs: Vec::new(), heard: false, held: Held::default(), keys: Vec::new(), guards: Vec::new() })
    }

    /// The packets that have come: JSON objects, or what is wrong with them.
    fn receive(&mut self) -> Vec<(SocketAddr, Result<Map<String, Value>, String>)> {
        let mut out = Vec::new();
        let mut buf = [0u8; 8192];
        for _ in 0..MAX_PACKETS {
            match self.sock.recv_from(&mut buf) {
                Ok((n, from)) => {
                    let p = match serde_json::from_slice(&buf[..n]) {
                        Ok(Value::Object(o)) => Ok(o),
                        Ok(_) => Err("a packet is one JSON object".into()),
                        Err(e) => Err(format!("not JSON: {e}")),
                    };
                    out.push((from, p));
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                // (Windows reports here that a program we were sending to has gone.)
                Err(_) => {}
            }
        }
        out
    }

    /// A program was heard from at `now` (s).
    fn touch(&mut self, from: SocketAddr, now: f64) {
        self.heard = true;
        self.subs.iter_mut().filter(|s| s.to == from).for_each(|s| s.heard = now);
        self.guards.iter_mut().filter(|g| g.from == from).for_each(|g| g.heard = now);
    }

    /// Watches over `from` from now on: silent for `after` s, the controls are let go. 0: no more.
    fn guard(&mut self, from: SocketAddr, after: f64, now: f64) -> Result<(), String> {
        self.guards.retain(|g| g.from != from);
        if after <= 0.0 {
            return Ok(());
        }
        if self.guards.len() >= MAX_SUBS {
            return Err("too many programs with a timeout".into());
        }
        self.guards.push(Guard { from, after: after.max(0.1), heard: now });
        Ok(())
    }

    /// Whether a program that was watched over has fallen silent (told once).
    fn lost(&mut self, now: f64) -> bool {
        let n = self.guards.len();
        self.guards.retain(|g| now - g.heard < g.after);
        self.guards.len() < n
    }

    /// Sends `to` those values at that rate from now on, in place of what it had; none: stops.
    fn subscribe(&mut self, to: SocketAddr, what: Vec<(&'static str, Ref)>, rate: f64, now: f64) -> Result<(), String> {
        self.subs.retain(|s| s.to != to);
        if what.is_empty() || rate <= 0.0 {
            return Ok(());
        }
        if self.subs.len() >= MAX_SUBS {
            return Err("too many programs subscribed".into());
        }
        self.subs.push(Sub { to, what, every: 1.0 / rate.clamp(0.1, 100.0), due: 0.0, heard: now });
        Ok(())
    }

    fn answer(&self, to: SocketAddr, v: &Value) {
        let _ = self.sock.send_to(v.to_string().as_bytes(), to);
    }

    /// Sends the subscriptions due at `now` (s), the values from `read`.
    fn send(&mut self, now: f64, read: impl Fn(Ref) -> f64) {
        self.subs.retain(|s| now - s.heard < SUB_LIFE);
        for i in 0..self.subs.len() {
            let s = &mut self.subs[i];
            if s.due > now {
                continue;
            }
            s.due = if now - s.due > s.every { now + s.every } else { s.due + s.every };
            let s = &self.subs[i];
            self.answer(s.to, &json!({ "values": values(&s.what, &read) }));
        }
    }
}

/// Whether a packet may be acted on: this computer's all are, others' need the key if there is one.
fn allowed(from: SocketAddr, p: &Map<String, Value>, key: &str) -> bool {
    key.is_empty() || from.ip().is_loopback() || p.get("key").and_then(Value::as_str).is_some_and(|k| fablegame::mcp::rpc::ct_eq(k, key))
}

fn values(what: &[(&'static str, Ref)], read: impl Fn(Ref) -> f64) -> Value {
    // (JSON has no infinities: null)
    what.iter().map(|&(n, r)| (n.to_string(), json!(read(r)))).collect::<Map<_, _>>().into()
}

// ---------------------------------------------------------------- the game

impl Game {
    /// Opens the link as `udp` says, or shuts it; one that was open goes first,
    /// with the controls and keys it held.
    pub(crate) fn open_remote(&mut self) {
        if let Some(mut l) = self.remote.take() {
            self.remote_let_go(&mut l);
        }
        self.remote_err = None;
        if !self.udp.on {
            return;
        }
        match Link::open(self.udp.port, self.udp.lan) {
            Ok(l) => self.remote = Some(l),
            Err(e) => {
                log::warn!("UDP control on port {}: {e}", self.udp.port);
                self.remote_err = Some(e.to_string());
            }
        }
    }

    /// Lets go of the stick, pedals, brakes, starter, reversers and keys held from outside.
    fn remote_let_go(&mut self, link: &mut Link) {
        link.held = Held::default();
        for k in link.keys.drain(..) {
            self.keys.remove(&k);
        }
    }

    /// Reads the packets that have come and sends what is due. Called with
    /// `pump_mcp`, between frames.
    pub(crate) fn pump_remote(&mut self) {
        let Some(mut link) = self.remote.take() else { return };
        for (from, p) in link.receive() {
            let answer = match p {
                // (asked by a program that is looking for the game: it has no key yet)
                Ok(p) if p.contains_key("discover") => Some(self.remote_hello()),
                Ok(p) if !allowed(from, &p, &self.udp.key) => Some(json!({ "errors": ["wrong or missing key"] })),
                Ok(p) => {
                    link.touch(from, self.real);
                    self.remote_packet(&mut link, from, &p)
                }
                Err(e) => Some(json!({ "errors": [e] })),
            };
            if let Some(a) = answer {
                link.answer(from, &a);
            }
        }
        if link.lost(self.real) {
            log::info!("UDP control: a program fell silent, controls let go");
            self.remote_let_go(&mut link);
        }
        let held = link.held;
        link.send(self.real, |r| self.remote_read(&held, r));
        self.remote = Some(link);
    }

    /// Who is here, for a program looking for the game on the network.
    fn remote_hello(&self) -> Value {
        json!({ "game": { "name": "FableFlight", "version": env!("CARGO_PKG_VERSION"), "aircraft": self.spec.name, "port": self.udp.port, "needs_key": !self.udp.key.is_empty() } })
    }

    /// Carries out one packet; what there is to answer, if anything.
    fn remote_packet(&mut self, link: &mut Link, from: SocketAddr, p: &Map<String, Value>) -> Option<Value> {
        let mut errors: Vec<String> = Vec::new();
        let mut out = Map::new();
        for (key, v) in p {
            match (key.as_str(), v) {
                ("set" | "step", Value::Object(o)) => {
                    for (n, x) in o {
                        let r = match settable(n) {
                            Ok(r) => r,
                            Err(e) => {
                                errors.push(e);
                                continue;
                            }
                        };
                        match (number(x), key == "step") {
                            (Some(x), false) => self.remote_write(&mut link.held, r, x),
                            (Some(d), true) => {
                                let now = self.remote_read(&link.held, r);
                                self.remote_write(&mut link.held, r, now + d);
                            }
                            (None, false) if x.is_null() => match r {
                                Ref::Pitch => link.held.pitch = None,
                                Ref::Roll => link.held.roll = None,
                                Ref::Yaw => link.held.yaw = None,
                                Ref::BrakeLeft => link.held.brakes[0] = 0.0,
                                Ref::BrakeRight => link.held.brakes[1] = 0.0,
                                _ => errors.push(format!("{n} cannot be null")),
                            },
                            _ => errors.push(format!("{n} takes a number")),
                        }
                    }
                }
                ("do" | "hold" | "release", _) => {
                    for id in names(v) {
                        if !known_action(id) {
                            errors.push(format!("unknown action {id}"));
                        } else if let Err(e) = self.remote_do(&mut link.keys, id, key) {
                            errors.push(e);
                        }
                    }
                }
                ("call", Value::Object(o)) => {
                    let mut results = Map::new();
                    for (tool, args) in o {
                        match self.remote_call(tool, args) {
                            Ok(r) => {
                                results.insert(tool.clone(), r);
                            }
                            Err(e) => errors.push(format!("{tool}: {e}")),
                        }
                    }
                    out.insert("results".into(), results.into());
                }
                ("get", _) => {
                    let what = wanted(v, &mut errors);
                    let held = link.held;
                    out.insert("values".into(), values(&what, |r| self.remote_read(&held, r)));
                }
                ("subscribe", _) => {
                    let what = wanted(v, &mut errors);
                    let rate = p.get("rate").and_then(number).unwrap_or(10.0);
                    if let Err(e) = link.subscribe(from, what, rate, self.real) {
                        errors.push(e);
                    }
                }
                ("timeout", _) => {
                    if let Err(e) = link.guard(from, number(v).unwrap_or(0.0), self.real) {
                        errors.push(e);
                    }
                }
                ("rate" | "key", _) => {}
                ("list", _) => {
                    let of = |t: &[(&'static str, Ref)]| t.iter().map(|e| e.0).collect::<Vec<_>>();
                    let actions: Vec<&str> = bind::ACTIONS.iter().map(|a| a.id).chain(aircraft::c172::cabin::MOUSE_ACTIONS.iter().copied()).collect();
                    out.insert("list".into(), json!({ "settable": of(SETTABLE), "readings": of(READINGS), "actions": actions }));
                }
                (k, _) => errors.push(format!("cannot read {k:?}")),
            }
        }
        if !errors.is_empty() {
            out.insert("errors".into(), json!(errors));
        }
        (!out.is_empty()).then(|| out.into())
    }

    /// One of the copilot's tools (copilot.rs), but the screenshot, which waits for a frame.
    fn remote_call(&mut self, name: &str, args: &Value) -> Result<Value, String> {
        use fablegame::mcp::tools::Tool;
        match Tool::from_name(name) {
            Some(Tool::TakeScreenshot) => Err("use the action screenshot".into()),
            Some(t) => self.run_tool(t, args),
            None => Err("unknown tool".into()),
        }
    }

    /// An outside program is at the controls (or watching): the game does not
    /// pause when its window loses the focus, as the program's may well have it.
    pub(crate) fn remote_active(&self) -> bool {
        self.remote.as_ref().is_some_and(|l| l.heard)
    }

    /// The outside stick, pedals, toe brakes, starter and reversers, with the
    /// keys, gamepad and joystick already in `c`.
    pub(crate) fn remote_controls(&self, c: &mut Controls) {
        let Some(h) = self.remote.as_ref().map(|l| l.held) else { return };
        let add = |a: f64, b: Option<f64>| (a + b.unwrap_or(0.0)).clamp(-1.0, 1.0);
        c.pitch = add(c.pitch, h.pitch);
        c.roll = add(c.roll, h.roll);
        c.yaw = add(c.yaw, h.yaw);
        c.brake_left = c.brake_left.max(h.brakes[0]);
        c.brake_right = c.brake_right.max(h.brakes[1]);
        c.starter |= h.starter;
        c.reverse |= h.reverse;
    }

    /// Flying, with the controls to hand: not in a menu, loading or wrecked.
    fn remote_flying(&self) -> bool {
        self.mode == Mode::Fly && !self.pause_open && !self.crashed && self.replay.is_none() && self.loading.as_ref().is_none_or(|l| l.done.is_some())
    }

    /// Does one of the game's actions, as its key or the mouse in the cockpit does.
    fn remote_action(&mut self, id: &str) {
        match Self::action_key(id) {
            Some(k) => self.key(k),
            None => self.cockpit_action(id),
        }
    }

    /// `how`: "do" once, "hold" its key down, or "release" it.
    fn remote_do(&mut self, held: &mut Vec<KeyCode>, id: &str, how: &str) -> Result<(), String> {
        let key = Self::action_key(id);
        if how != "do" && key.is_none() {
            return Err(format!("{id} cannot be held"));
        }
        if let (Some(k), "release") = (key, how) {
            self.keys.remove(&k);
            held.retain(|h| *h != k);
            return Ok(());
        }
        // (the pause menu opens and shuts, and a wreck respawns)
        let menu = self.mode == Mode::Fly && (id == "pause_menu" || (id == "respawn" && self.crashed));
        if !self.remote_flying() && !menu {
            return Err(format!("{id}: not flying"));
        }
        self.remote_action(id);
        if let (Some(k), "hold") = (key, how) {
            self.keys.insert(k);
            if !held.contains(&k) {
                held.push(k);
            }
        }
        Ok(())
    }

    /// Sets a value. The switches go to the position given: sent again, nothing changes.
    fn remote_write(&mut self, held: &mut Held, r: Ref, v: f64) {
        let axis = Some(v.clamp(-1.0, 1.0));
        let unit = v.clamp(0.0, 1.0);
        let on = v >= 0.5;
        // The levers and pedals can be moved at any time.
        match r {
            Ref::Pitch => return held.pitch = axis,
            Ref::Roll => return held.roll = axis,
            Ref::Yaw => return held.yaw = axis,
            Ref::BrakeLeft => return held.brakes[0] = unit,
            Ref::BrakeRight => return held.brakes[1] = unit,
            Ref::Reverse => return held.reverse = on,
            Ref::Starter if !on => return held.starter = false,
            _ => {}
        }
        if !self.remote_flying() {
            return;
        }
        let differs = (self.remote_read(held, r) >= 0.5) != on;
        let jet = self.spec.is_jet() || self.spec.rocket().is_some();
        match r {
            Ref::Throttle => {
                // As a throttle axis: with real reheat the top of the travel is the afterburner's.
                // (Kept until the pilot moves another throttle, like the copilot's setting.)
                let p = &mut self.plane;
                if self.spec.real_boost() {
                    p.throttle = (unit / AB_GATE).min(1.0);
                    p.reheat = ((unit - AB_GATE) / (1.0 - AB_GATE)).max(0.0);
                } else {
                    p.throttle = unit;
                }
                self.mcp_throttle = Some(p.throttle);
            }
            Ref::Mixture if !jet => self.plane.mixture = unit,
            Ref::Prop => self.plane.propeller = unit,
            Ref::CowlFlaps => self.plane.cowl_flaps = unit,
            Ref::CarbHeat => self.plane.carb_heat = on,
            // (the magnetos, or a jet's fuel control; a helicopter's engine main switches)
            Ref::Ignition => {
                if differs {
                    self.remote_action("ignition");
                }
            }
            Ref::Starter => {
                if !held.starter && jet {
                    self.remote_action("starter");
                }
                held.starter = true;
            }
            Ref::ParkingBrake => {
                if differs {
                    self.remote_action("parking_brake");
                }
            }
            Ref::FlapHandle => self.plane.flap_set = (unit * self.spec.max_notch() as f64).round() as u8,
            Ref::GearHandle => {
                if differs {
                    self.plane.toggle_gear();
                }
            }
            // (in or out)
            Ref::Speedbrake => {
                if (v > 0.1) != (self.plane.speedbrake > 0.0) {
                    self.plane.toggle_speedbrake();
                }
            }
            Ref::Trim => self.plane.set_trim_gauge(0.5 * (v + 1.0)),
            Ref::Canopy => {
                if differs {
                    self.remote_action("canopy");
                }
            }
            Ref::Battery => {
                if differs {
                    self.remote_action("master");
                }
            }
            Ref::LandingLights => self.plane.landing_lights = on,
            Ref::FuelPump | Ref::NavLights | Ref::Strobes => {
                let bit = match r { Ref::FuelPump => 1, Ref::NavLights => 2, _ => 4 };
                self.plane.switches = if on { self.plane.switches | bit } else { self.plane.switches & !bit };
            }
            Ref::PitotHeat => self.plane.pitot_heat = on,
            Ref::AntiIce => self.plane.anti_ice = on,
            Ref::FuelSelector => {
                use plane::FuelSelector as F;
                self.plane.fuel_selector = match v.round() as i32 {
                    0 => F::Off,
                    1 => F::Left,
                    2 => F::Right,
                    // (the Bonanza's and the Archer's have no BOTH)
                    3 if !matches!(self.spec.id, 10 | 17) => F::Center,
                    _ => return,
                };
            }
            Ref::ApOn => {
                if differs {
                    self.ap_toggle();
                }
            }
            Ref::AutoThrottle => {
                if differs {
                    self.ap_at_toggle();
                }
            }
            Ref::ApHeading => self.ap.hdg = v.rem_euclid(360.0),
            Ref::ApAltitude => self.ap.alt = v.max(0.0) / 3.28084,
            Ref::ApVs => self.ap.vs = v.clamp(-4000.0, 4000.0) / 196.85,
            Ref::ApSpeed => self.ap.spd = v.max(0.0) / KT,
            Ref::Obs => self.radios.obs = v.rem_euclid(360.0),
            Ref::NavFreq | Ref::AdfFreq => {
                let (step, args) = if r == Ref::NavFreq { (0.005, serde_json::json!({ "nav1": format!("{v:.2}") })) } else { (0.5, serde_json::json!({ "adf": format!("{v:.0}") })) };
                if (self.remote_read(held, r) - v).abs() >= step {
                    if let Err(e) = self.mcp_set_radios(&args) {
                        log::info!("UDP control: {e}");
                    }
                }
            }
            Ref::Baro => self.radios.baro = Some(v.clamp(850.0, 1100.0)),
            Ref::FailEngine => self.plane.sys.fail.engine = on,
            Ref::FailAlternator => self.plane.sys.fail.alternator = on,
            Ref::FailBattery => self.plane.sys.fail.battery = on,
            Ref::FailVacuum => self.plane.sys.fail.vacuum = on,
            Ref::FailPitot => self.plane.sys.fail.pitot = on,
            Ref::FailStatic => self.plane.sys.fail.static_port = on,
            Ref::FailFuelLeak => self.plane.sys.fail.fuel_leak = on,
            // (a mixture that is not there; the rest is read only, see `Ref::settable`)
            _ => {}
        }
    }

    fn remote_read(&self, held: &Held, r: Ref) -> f64 {
        let p = &self.plane;
        let b = |on: bool| on as u8 as f64;
        let (lat, lon, alt) = geo::pos_to_lla(p.pos);
        let up = geo::enu(p.pos).2;
        let vs = p.vel.dot(up);
        let agl = || self.ground_under(lat, lon).0.map_or(alt, |h| alt - h);
        let nav = || self.radios.nav.as_ref().map(|st| nav::nav_reading(st, self.radios.obs, p.pos)).filter(|n| n.live);
        let engine = |i: u8| p.heli.as_ref().and_then(|h| h.engines.get(i as usize));
        match r {
            Ref::Pitch => p.stick.x,
            Ref::Yaw => p.stick.y,
            Ref::Roll => p.stick.z,
            Ref::BrakeLeft => p.toe_brake[0],
            Ref::BrakeRight => p.toe_brake[1],
            Ref::ParkingBrake => b(p.parking_brake),
            Ref::Throttle if self.spec.real_boost() => p.throttle * AB_GATE + p.reheat * (1.0 - AB_GATE),
            Ref::Throttle => p.throttle,
            Ref::Mixture => p.mixture,
            Ref::Prop => p.propeller,
            Ref::CowlFlaps => p.cowl_flaps,
            Ref::CarbHeat => b(p.carb_heat),
            Ref::Reverse => b(held.reverse),
            Ref::Ignition => b(p.ignition),
            Ref::Starter => b(p.starter_on || p.cranking),
            Ref::FlapHandle => p.flap_set as f64 / self.spec.max_notch().max(1) as f64,
            Ref::FlapPos => p.flaps,
            Ref::GearHandle => b(p.gear_down),
            Ref::GearPos => p.gear,
            Ref::Speedbrake => p.speedbrake,
            Ref::Trim => 2.0 * p.trim_gauge() - 1.0,
            Ref::Canopy => b(p.canopy_open),
            Ref::Battery => b(p.sys.elec.master),
            Ref::LandingLights => b(p.landing_lights),
            Ref::FuelPump => b(p.switches & 1 != 0),
            Ref::NavLights => b(p.switches & 2 != 0),
            Ref::Strobes => b(p.switches & 4 != 0),
            Ref::PitotHeat => b(p.pitot_heat),
            Ref::AntiIce => b(p.anti_ice),
            Ref::FuelSelector => match p.fuel_selector {
                plane::FuelSelector::Off => 0.0,
                plane::FuelSelector::Left => 1.0,
                plane::FuelSelector::Right => 2.0,
                plane::FuelSelector::Center => 3.0,
            },
            Ref::ApOn => b(self.ap.on),
            Ref::ApHeading => self.ap.hdg,
            Ref::ApAltitude => self.ap.alt * 3.28084,
            Ref::ApVs => self.ap.vs * 196.85,
            Ref::ApSpeed => self.ap.spd * KT,
            Ref::AutoThrottle => b(self.ap.at),
            Ref::NavFreq => self.radios.nav.as_ref().map_or(0.0, |s| s.freq_khz as f64 / 1000.0),
            Ref::AdfFreq => self.radios.adf.as_ref().map_or(0.0, |s| s.freq_khz as f64),
            Ref::Obs => self.radios.obs,
            Ref::Baro => self.radios.setting(self.wx.qnh),
            Ref::Lat => lat.to_degrees(),
            Ref::Lon => lon.to_degrees(),
            Ref::AltFt => alt * 3.28084,
            Ref::AglFt => agl() * 3.28084,
            Ref::AltIndicated => plane::indicated_alt(alt, self.radios.setting(self.wx.qnh)) * 3.28084,
            Ref::PitchDeg => self.heading_pitch_roll().1,
            Ref::RollDeg => self.heading_pitch_roll().2,
            Ref::Heading => self.heading_pitch_roll().0,
            Ref::IasKt => p.ias() * KT,
            Ref::TasKt => p.airspeed().length() * KT,
            Ref::GsKt => (p.vel - up * vs).length() * KT,
            Ref::VsFpm => vs * 196.85,
            Ref::Mach => p.mach(),
            Ref::Alpha => p.alpha.to_degrees(),
            Ref::Load => p.g_load,
            Ref::Rpm => p.prop_rate * 60.0 / std::f64::consts::TAU,
            Ref::N1 => p.n1 * 100.0,
            Ref::Running => b(p.running),
            Ref::FuelFlow => p.fuel_flow * 3600.0,
            Ref::Fuel => p.fuel,
            Ref::Volts => p.sys.elec.volts,
            Ref::Stall => b(p.stalled),
            Ref::OnGround => b(p.on_ground),
            Ref::Paused => b(self.paused || self.pause_open || self.mode != Mode::Fly),
            Ref::SimTime => self.time,
            Ref::Utc => self.utc,
            Ref::NavNeedle => nav().map_or(0.0, |n| n.cdi),
            Ref::NavSlope => nav().and_then(|n| n.gs).unwrap_or(0.0),
            Ref::NavDme => nav().and_then(|n| n.dme).unwrap_or(0.0),
            Ref::EngineRunning(i) => engine(i).map_or(0.0, |e| b(matches!(e.phase, Phase::Idle | Phase::Flight))),
            Ref::EngineNg(i) => engine(i).map_or(0.0, |e| e.ng * 100.0),
            Ref::EngineTorque(i) => engine(i).map_or(0.0, |e| e.tq),
            Ref::EngineTot(i) => engine(i).map_or(0.0, |e| e.tot),
            Ref::EngineFlow(i) => engine(i).map_or(0.0, |e| e.fuel_flow * 3600.0),
            Ref::FailEngine => b(p.sys.fail.engine),
            Ref::FailAlternator => b(p.sys.fail.alternator),
            Ref::FailBattery => b(p.sys.fail.battery),
            Ref::FailVacuum => b(p.sys.fail.vacuum),
            Ref::FailPitot => b(p.sys.fail.pitot),
            Ref::FailStatic => b(p.sys.fail.static_port),
            Ref::FailFuelLeak => b(p.sys.fail.fuel_leak),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn names_are_unique_and_documented() {
        let doc = include_str!("../docs/udp.md");
        let all: Vec<&str> = SETTABLE.iter().chain(READINGS).map(|e| e.0).collect();
        for (i, n) in all.iter().enumerate() {
            assert!(!all[..i].contains(n), "{n} twice");
            assert!(doc.contains(&format!("`{n}`")), "{n} is not in docs/udp.md");
        }
        assert_eq!(settable("gear"), Ok(Ref::GearHandle));
        assert!(settable("ias_kt").unwrap_err().contains("only be read") && settable("nope").is_err());
        assert!(known_action("flaps_down") && known_action("landing_lights") && !known_action("nope"));
    }

    #[test]
    fn numbers_and_names() {
        assert_eq!((number(&json!(true)), number(&json!(0.5)), number(&json!("1"))), (Some(1.0), Some(0.5), None));
        let mut e = Vec::new();
        assert_eq!(wanted(&json!(["ias_kt", "nope"]), &mut e), vec![("ias_kt", Ref::IasKt)]);
        assert_eq!(e, ["unknown value nope"]);
        assert_eq!(wanted(&json!("all"), &mut e).len(), SETTABLE.len() + READINGS.len());
    }

    #[test]
    fn packets_and_subscriptions() {
        let mut link = Link::open(0, false).unwrap();
        let me = UdpSocket::bind("127.0.0.1:0").unwrap();
        me.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let (from, game) = (me.local_addr().unwrap(), link.sock.local_addr().unwrap());
        for p in ["{\"set\":{\"gear\":true}}", "[1]", "junk", ""] {
            me.send_to(p.as_bytes(), game).unwrap();
        }
        let mut got = Vec::new();
        for _ in 0..500 {
            got.extend(link.receive());
            if got.len() == 4 {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(got.iter().map(|g| g.1.is_ok()).collect::<Vec<_>>(), [true, false, false, false]);
        link.subscribe(from, vec![("ias_kt", Ref::IasKt)], 10.0, 0.0).unwrap();
        link.send(1.0, |_| 41.5);
        // (not due again yet)
        link.send(1.05, |_| 0.0);
        let mut b = [0u8; 256];
        let n = me.recv(&mut b).unwrap();
        assert_eq!(serde_json::from_slice::<Value>(&b[..n]).unwrap(), json!({ "values": { "ias_kt": 41.5 } }));
        me.set_nonblocking(true).unwrap();
        assert!(me.recv(&mut b).is_err());
        link.subscribe(from, Vec::new(), 10.0, 0.0).unwrap();
        assert!(link.subs.is_empty());
    }

    #[test]
    fn silent_programs_are_forgotten() {
        let mut link = Link::open(0, false).unwrap();
        let from: SocketAddr = "127.0.0.1:9".parse().unwrap();
        link.subscribe(from, vec![("ias_kt", Ref::IasKt)], 10.0, 0.0).unwrap();
        link.guard(from, 2.0, 0.0).unwrap();
        link.touch(from, 5.0);
        assert!(!link.lost(6.9) && link.lost(7.1) && !link.lost(20.0), "let go once");
        link.send(5.0 + SUB_LIFE - 0.1, |_| 0.0);
        assert_eq!(link.subs.len(), 1);
        link.send(5.0 + SUB_LIFE, |_| 0.0);
        assert!(link.subs.is_empty());
        link.guard(from, 2.0, 0.0).unwrap();
        link.guard(from, 0.0, 0.0).unwrap();
        assert!(!link.lost(100.0));
    }

    #[test]
    fn the_key_is_asked_of_other_computers() {
        let (here, there): (SocketAddr, SocketAddr) = ("127.0.0.1:9".parse().unwrap(), "192.168.1.7:9".parse().unwrap());
        let p = |v: Value| v.as_object().unwrap().clone();
        let (none, right, wrong) = (p(json!({})), p(json!({ "key": "abc" })), p(json!({ "key": "abd" })));
        assert!(allowed(there, &none, "") && allowed(here, &none, "abc") && allowed(there, &right, "abc"));
        assert!(!allowed(there, &none, "abc") && !allowed(there, &wrong, "abc"));
    }
}
