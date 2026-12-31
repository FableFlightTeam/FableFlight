//! Control bindings: joysticks, rudder pedals, throttle quadrants and wheels
//! (any device gilrs can open, laid out or not), and the keyboard's keys
//! moved to suit. Kept in `<config dir>/fablegame/bindings.json`.
//!
//! - An axis is bound by moving it the way that means "more": nose up,
//!   right roll, right rudder, full throttle, brake pressed. Its sign is
//!   learnt from that, so there is nothing to invert by hand.
//! - An axis's calibration, dead zone and curve are its `Response`
//!   (response.rs), adjusted in one window (`Tuning`), a gamepad's too.
//! - A joystick button does what a key does (`Action::key`): the game's own
//!   key handling then takes it, held or pressed.
//! - A key moved elsewhere is translated back to the key it stands for as
//!   it comes in (`map_key`), so the rest of the game is none the wiser.

use crate::padmap::PadAxis;
use crate::response::{Calibration, Measure, Response};
use std::collections::HashMap;
use winit::keyboard::KeyCode;

/// The flight axes a device axis can drive.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash)]
pub enum AxisAct {
    Pitch,
    Roll,
    Yaw,
    Throttle,
    BrakeLeft,
    BrakeRight,
}

impl AxisAct {
    pub const ALL: [AxisAct; 6] = [AxisAct::Pitch, AxisAct::Roll, AxisAct::Yaw, AxisAct::Throttle, AxisAct::BrakeLeft, AxisAct::BrakeRight];

    pub fn id(self) -> &'static str {
        match self {
            AxisAct::Pitch => "pitch",
            AxisAct::Roll => "roll",
            AxisAct::Yaw => "rudder",
            AxisAct::Throttle => "throttle",
            AxisAct::BrakeLeft => "brake_left",
            AxisAct::BrakeRight => "brake_right",
        }
    }

    pub fn label(self) -> &'static str {
        use crate::i18n::t;
        match self {
            AxisAct::Pitch => t!("bind.pitch"),
            AxisAct::Roll => t!("bind.roll"),
            AxisAct::Yaw => t!("bind.rudder"),
            AxisAct::Throttle => t!("bind.throttle"),
            AxisAct::BrakeLeft => t!("bind.left_toe_brake"),
            AxisAct::BrakeRight => t!("bind.right_toe_brake"),
        }
    }

    /// What to do to bind it.
    pub fn how(self) -> &'static str {
        use crate::i18n::t;
        match self {
            AxisAct::Pitch => t!("bind.pull_the_stick_back_nose"),
            AxisAct::Roll => t!("bind.push_the_stick_all_the"),
            AxisAct::Yaw => t!("bind.push_the_right_rudder_pedal"),
            AxisAct::Throttle => t!("bind.push_the_throttle_all_the"),
            AxisAct::BrakeLeft => t!("bind.press_the_left_toe_brake"),
            AxisAct::BrakeRight => t!("bind.press_the_right_toe_brake"),
        }
    }

    /// Centred axes (stick, pedals) as against one-ended ones (throttle, brakes).
    pub fn centred(self) -> bool {
        matches!(self, AxisAct::Pitch | AxisAct::Roll | AxisAct::Yaw)
    }

    /// The dead zone a new binding starts with.
    pub fn default_dead(self) -> f32 {
        if self.centred() { 0.05 } else { 0.02 }
    }

    fn parse(s: &str) -> Option<AxisAct> {
        AxisAct::ALL.into_iter().find(|a| a.id() == s)
    }
}

/// Something a key or a joystick button can do. Each stands for the key
/// that does it by default (`key`); `keyboard` says whether the keyboard
/// may move it (Esc and Tab stay put: the menus need them).
#[derive(Copy, Clone, Debug)]
pub struct Action {
    pub id: &'static str,
    pub key: KeyCode,
    pub keyboard: bool,
}

impl Action {
    /// What it does, from the `action.<id>` key of the language files.
    pub fn label(&self) -> &'static str {
        crate::i18n::tr(&format!("action.{}", self.id))
    }
}

const fn act(id: &'static str, key: KeyCode) -> Action {
    Action { id, key, keyboard: true }
}

pub const ACTIONS: &[Action] = &[
    act("pitch_down", KeyCode::KeyW),
    act("pitch_up", KeyCode::KeyS),
    act("roll_left", KeyCode::KeyA),
    act("roll_right", KeyCode::KeyD),
    act("rudder_left", KeyCode::KeyQ),
    act("rudder_right", KeyCode::KeyE),
    act("throttle_up", KeyCode::ShiftLeft),
    act("throttle_down", KeyCode::ControlLeft),
    act("trim_down", KeyCode::Numpad7),
    act("trim_up", KeyCode::Numpad1),
    act("brakes", KeyCode::KeyB),
    act("parking_brake", KeyCode::Period),
    act("flaps_down", KeyCode::KeyF),
    act("flaps_up", KeyCode::KeyV),
    act("gear", KeyCode::KeyL),
    act("speedbrake", KeyCode::Slash),
    act("canopy", KeyCode::Digit6),
    act("reversers", KeyCode::KeyZ),
    act("boost", KeyCode::Space),
    act("engines", KeyCode::Digit1),
    act("stage", KeyCode::Backspace),
    act("autoland", KeyCode::Digit2),
    act("master_arm", KeyCode::Digit3),
    act("target_lock", KeyCode::Digit4),
    act("fire_missile", KeyCode::Digit5),
    act("engine_auto", KeyCode::F4),
    act("master", KeyCode::Insert),
    act("ignition", KeyCode::KeyI),
    act("starter", KeyCode::KeyO),
    act("mixture_rich", KeyCode::PageUp),
    act("mixture_lean", KeyCode::PageDown),
    act("obs_left", KeyCode::BracketLeft),
    act("obs_right", KeyCode::BracketRight),
    act("baro_qnh", KeyCode::KeyX),
    act("carb_heat", KeyCode::F7),
    act("pitot_heat", KeyCode::F8),
    act("anti_ice", KeyCode::Home),
    act("panel_lights", KeyCode::F10),
    act("dome_light", KeyCode::End),
    act("show_controls", KeyCode::Delete),
    act("ap", KeyCode::F5),
    act("ap_hdg", KeyCode::Digit7),
    act("ap_nav", KeyCode::Digit8),
    act("ap_apr", KeyCode::Digit9),
    act("ap_alt", KeyCode::Digit0),
    act("ap_hdg_left", KeyCode::Minus),
    act("ap_hdg_right", KeyCode::Equal),
    act("ap_alt_down", KeyCode::Semicolon),
    act("ap_alt_up", KeyCode::Quote),
    act("heading_sync", KeyCode::KeyK),
    act("mouse_yoke", KeyCode::Backslash),
    act("atc_talk", KeyCode::CapsLock),
    act("camera", KeyCode::KeyC),
    act("tail_view", KeyCode::F6),
    act("hud", KeyCode::KeyH),
    act("minimap", KeyCode::Backquote),
    act("full_map", KeyCode::KeyJ),
    act("goto", KeyCode::KeyG),
    act("respawn", KeyCode::KeyR),
    act("pause", KeyCode::KeyP),
    act("sound", KeyCode::KeyU),
    act("time_forward", KeyCode::KeyT),
    act("time_back", KeyCode::KeyY),
    act("clouds_more", KeyCode::KeyN),
    act("clouds_less", KeyCode::KeyM),
    act("taa", KeyCode::F2),
    act("screenshot", KeyCode::F12),
    act("trainer_guides", KeyCode::F9),
    act("plate", KeyCode::Comma),
    // a helicopter's: the cyclic's beep trim sideways and the force trim
    // release, both engine main switches a step up or down (OFF, IDLE,
    // FLT), the rotor brake, the AFCS's stability augmentation on or off
    act("trim_left", KeyCode::Numpad4),
    act("trim_right", KeyCode::Numpad6),
    act("trim_release", KeyCode::Numpad5),
    act("eng_up", KeyCode::NumpadAdd),
    act("eng_down", KeyCode::NumpadSubtract),
    act("rotor_brake", KeyCode::NumpadMultiply),
    act("sas", KeyCode::NumpadDivide),
    Action { id: "pause_menu", key: KeyCode::Escape, keyboard: false },
    Action { id: "flight_panel", key: KeyCode::Tab, keyboard: false },
];

fn action(id: &str) -> Option<&'static Action> {
    ACTIONS.iter().find(|a| a.id == id)
}

/// A device: gilrs's UUID (stable across runs and ports) and its name.
pub type Uuid = [u8; 16];

/// An axis whose response can be adjusted.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Tuned {
    Joy(AxisAct),
    /// a gamepad's, by what it does: the response is its stick's
    Pad(PadAxis),
}

impl Tuned {
    pub fn label(self) -> &'static str {
        match self {
            Tuned::Joy(a) => a.label(),
            Tuned::Pad(a) => a.label(),
        }
    }

    pub fn centred(self) -> bool {
        match self {
            Tuned::Joy(a) => a.centred(),
            Tuned::Pad(_) => true,
        }
    }
}

/// What is held on the graph.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Grab {
    /// a point of the curve: whether on the side below the centre, and which
    Point(bool, usize),
    Dead,
}

/// An axis's response being adjusted, in its window over the settings. What
/// is changed counts at once; `back` undoes it.
#[derive(Clone, Debug, PartialEq)]
pub struct Tuning {
    pub what: Tuned,
    /// calibrating it
    pub measure: Option<Measure>,
    pub grab: Option<Grab>,
    /// the response and sign it had
    was: (Response, f32),
    /// when the settings screen last showed it (real seconds): left behind, it is dropped
    pub shown: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AxisBind {
    pub dev: Uuid,
    pub name: String,
    /// the device's own axis code (evdev's on Linux)
    pub code: u32,
    /// +1 or -1: the way that means "more"
    pub sign: f32,
    pub resp: Response,
}

impl AxisBind {
    pub fn new(dev: Uuid, name: &str, code: u32, sign: f32, dead: f32) -> Self {
        AxisBind { dev, name: name.to_string(), code, sign, resp: Response::new(dead) }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ButtonBind {
    pub dev: Uuid,
    pub name: String,
    pub code: u32,
}

/// How far an axis has to move (of -1..1) to be taken for a binding.
const CAPTURE_TRAVEL: f32 = 0.6;

/// What is waiting for an input to be bound to it.
#[derive(Clone, Debug, PartialEq)]
pub enum Capture {
    Axis(AxisAct),
    Button(&'static str),
    Key(&'static str),
    /// the gamepad's flying layout (padmap.rs): a button or Y + a button
    Pad(&'static str),
    PadAxis(crate::padmap::PadAxis),
}

impl Capture {
    /// Taken from the gamepad (as against a joystick or the keyboard).
    pub fn from_pad(&self) -> bool {
        matches!(self, Capture::Pad(_) | Capture::PadAxis(_))
    }
}

#[derive(Default)]
pub struct Bindings {
    pub axes: HashMap<AxisAct, AxisBind>,
    /// action id -> button
    pub buttons: HashMap<&'static str, ButtonBind>,
    /// action id -> the key it has moved to (None: no key)
    pub keys: HashMap<&'static str, Option<KeyCode>>,
    /// incoming key -> the key it stands for (None: does nothing now)
    remap: HashMap<KeyCode, Option<KeyCode>>,
    /// the devices' axes and buttons as they are now
    axis_now: HashMap<(Uuid, u32), f32>,
    button_now: HashMap<(Uuid, u32), bool>,
    /// joystick buttons pressed and let go since last asked: (action id, down)
    edges: Vec<(&'static str, bool)>,
    pub capture: Option<Capture>,
    /// an axis whose response is being adjusted
    pub tuning: Option<Tuning>,
    /// another device worked than the one waited for (or a gamepad, for a
    /// joystick's button): its name, to say why nothing happens
    pub pad_tried: Option<String>,
    /// the device an axis is waited for from, when one has been chosen
    capture_dev: Option<Uuid>,
    /// the axes when the capture began, to see which one moves
    baseline: HashMap<(Uuid, u32), f32>,
    /// devices a preset has been offered to on its own (once each)
    auto_done: std::collections::HashSet<Uuid>,
    /// the gamepad's flying layout
    pub pad: crate::padmap::PadMap,
    /// a capture from the gamepad, under way
    pub pad_catch: crate::padmap::Catch,
}

impl Bindings {
    // ------------------------------------------------------------ the keyboard

    /// The key an action is on now.
    pub fn key_of(&self, a: &Action) -> Option<KeyCode> {
        self.keys.get(a.id).copied().unwrap_or(Some(a.key))
    }

    /// An incoming key as the game should see it: the key it stands for,
    /// itself when it has not been touched, None when it does nothing now.
    pub fn map_key(&self, k: KeyCode) -> Option<KeyCode> {
        if let Some(mapped) = self.remap.get(&k) {
            return *mapped;
        }
        // The extra key beside left Shift on ISO keyboards is within reach of ZQSD.
        if k == KeyCode::IntlBackslash && !self.keys.contains_key("tail_view") {
            return Some(KeyCode::F6);
        }
        Some(k)
    }

    /// Moves an action to a key; any other action on that key loses it.
    pub fn set_key(&mut self, id: &'static str, k: KeyCode) {
        for a in ACTIONS.iter().filter(|a| a.keyboard && a.id != id) {
            if self.key_of(a) == Some(k) {
                self.keys.insert(a.id, None);
            }
        }
        self.keys.insert(id, Some(k));
        self.tidy();
    }

    pub fn reset_key(&mut self, id: &str) {
        self.keys.remove(id);
        self.tidy();
    }

    /// Drops what is back to its default, and works the translation out again.
    fn tidy(&mut self) {
        self.keys.retain(|id, k| action(id).is_some_and(|a| *k != Some(a.key)));
        self.remap.clear();
        for a in ACTIONS.iter().filter(|a| a.keyboard) {
            if self.keys.contains_key(a.id) {
                // Its own key no longer does it…
                self.remap.entry(a.key).or_insert(None);
            }
        }
        for a in ACTIONS.iter().filter(|a| a.keyboard) {
            if let Some(Some(k)) = self.keys.get(a.id) {
                // …the new one does.
                self.remap.insert(*k, Some(a.key));
            }
        }
    }

    // ------------------------------------------------------------ the devices

    pub fn uses(&self, dev: &Uuid) -> bool {
        self.axes.values().any(|b| b.dev == *dev) || self.buttons.values().any(|b| b.dev == *dev)
    }

    /// A device axis moved (-1..1).
    pub fn axis_event(&mut self, dev: Uuid, name: &str, code: u32, v: f32) {
        self.axis_now.insert((dev, code), v);
        if let Some(Capture::Axis(a)) = self.capture.clone() {
            let base = *self.baseline.entry((dev, code)).or_insert(v);
            let d = v - base;
            if d.abs() > CAPTURE_TRAVEL && self.capture_dev.is_some_and(|only| only != dev) {
                self.pad_tried = Some(name.to_string());
            } else if d.abs() > CAPTURE_TRAVEL {
                let new = self.rebound(a, AxisBind::new(dev, name, code, d.signum(), a.default_dead()));
                self.axes.retain(|_, b| !(b.dev == dev && b.code == code));
                self.axes.insert(a, new);
                self.capture = None;
            }
        }
    }

    /// A device button pressed or let go.
    pub fn button_event(&mut self, dev: Uuid, name: &str, code: u32, down: bool) {
        self.button_now.insert((dev, code), down);
        if down {
            if let Some(Capture::Button(id)) = self.capture.clone() {
                self.buttons.retain(|_, b| !(b.dev == dev && b.code == code));
                self.buttons.insert(id, ButtonBind { dev, name: name.to_string(), code });
                self.capture = None;
                return;
            }
        }
        for (id, b) in &self.buttons {
            if b.dev == dev && b.code == code {
                self.edges.push((id, down));
            }
        }
    }

    pub fn start_capture(&mut self, c: Capture) {
        self.baseline = self.axis_now.clone();
        self.pad_catch = Default::default();
        self.tuning = None;
        self.pad_tried = None;
        self.capture_dev = None;
        self.capture = Some(c);
    }

    /// Waits for an axis of one device alone.
    pub fn start_axis_capture(&mut self, a: AxisAct, dev: Uuid) {
        self.start_capture(Capture::Axis(a));
        self.capture_dev = Some(dev);
    }

    /// Waiting for an input to bind, or adjusting an axis: the devices then work
    /// nothing else (the menus, the aircraft's buttons).
    pub fn waiting(&self) -> bool {
        self.capture.is_some() || self.tuning.is_some()
    }

    /// How far the axis moved the most has gone towards being taken (0..1).
    pub fn capture_progress(&self) -> f32 {
        let most = self.axis_now.iter().filter(|(k, _)| self.capture_dev.is_none_or(|dev| dev == k.0)).filter_map(|(k, v)| Some((v - self.baseline.get(k)?).abs())).fold(0.0, f32::max);
        (most / CAPTURE_TRAVEL).min(1.0)
    }

    /// A new binding for an action: the same axis as before keeps its
    /// calibration and curve, whatever its dead zone is now.
    fn rebound(&self, a: AxisAct, new: AxisBind) -> AxisBind {
        match self.axes.get(&a) {
            Some(b) if b.dev == new.dev && b.code == new.code => AxisBind { resp: Response { dead: new.resp.dead, ..b.resp.clone() }, ..new },
            _ => new,
        }
    }

    /// Where the device's axis bound to an action is now (-1..1, its own way
    /// round), None until it has moved.
    pub fn raw(&self, a: AxisAct) -> Option<f32> {
        let b = self.axes.get(&a)?;
        self.axis_now.get(&(b.dev, b.code)).copied()
    }

    // ------------------------------------------------------------ adjusting an axis

    /// An axis's response and sign; None when nothing is bound to it.
    pub fn response(&self, w: Tuned) -> Option<(Response, f32)> {
        match w {
            Tuned::Joy(a) => self.axes.get(&a).map(|b| (b.resp.clone(), b.sign)),
            Tuned::Pad(a) => self.pad.axis(a).map(|s| (self.pad.response(s.stick), s.sign)),
        }
    }

    pub fn set_response(&mut self, w: Tuned, r: Response) {
        match w {
            Tuned::Joy(a) => {
                if let Some(b) = self.axes.get_mut(&a) {
                    b.resp = r;
                }
            }
            Tuned::Pad(a) => {
                if let Some(s) = self.pad.axis(a) {
                    self.pad.set_response(s.stick, r);
                }
            }
        }
    }

    /// Whether it is held the other way round from usual.
    pub fn inverted(&self, w: Tuned) -> bool {
        match w {
            Tuned::Joy(a) => self.axes.get(&a).is_some_and(|b| b.sign < 0.0),
            Tuned::Pad(a) => self.pad.axis(a).is_some_and(|s| s.inverted(a)),
        }
    }

    /// Turns it round (a joystick's sign is learnt when binding; this flips it).
    pub fn flip(&mut self, w: Tuned) {
        match w {
            Tuned::Joy(a) => {
                if let Some(b) = self.axes.get_mut(&a) {
                    b.sign = -b.sign;
                }
            }
            Tuned::Pad(a) => {
                if let Some(s) = self.pad.axis(a) {
                    self.pad.set_axis(a, Some(crate::padmap::AxisSrc { sign: -s.sign, ..s }));
                }
            }
        }
    }

    /// What it has before anything is adjusted.
    pub fn default_response(&self, w: Tuned) -> Response {
        match w {
            Tuned::Joy(a) => Response::new(a.default_dead()),
            Tuned::Pad(a) => Response::new(self.pad.axis(a).map_or(0.0, |s| s.stick.default_dead())),
        }
    }

    /// Where it is now, as the device reads; None until it is heard from.
    pub fn reading(&self, w: Tuned, pad: Option<crate::padmap::Live>) -> Option<f32> {
        match w {
            Tuned::Joy(a) => self.raw(a),
            Tuned::Pad(a) => Some(pad?.at(self.pad.axis(a)?.stick)),
        }
    }

    pub fn start_tuning(&mut self, what: Tuned, now: f64) {
        let Some(was) = self.response(what) else { return };
        self.capture = None;
        self.tuning = Some(Tuning { what, measure: None, grab: None, was, shown: now });
    }

    pub fn start_measuring(&mut self, now: f64) {
        if let Some(t) = self.tuning.as_mut() {
            t.grab = None;
            t.measure = Some(Measure::new(t.what.centred(), now));
        }
    }

    /// Every frame: the calibration under way follows the axis, and a window
    /// that is gone (the settings closed) lets go of the devices.
    pub fn tuning_step(&mut self, pad: Option<crate::padmap::Live>, now: f64) {
        if self.tuning.as_ref().is_some_and(|t| now - t.shown > 2.0) {
            self.tuning = None;
        }
        let Some(raw) = self.tuning.as_ref().and_then(|t| self.reading(t.what, pad)) else { return };
        if let Some(m) = self.tuning.as_mut().and_then(|t| t.measure.as_mut()) {
            m.step(raw, now);
        }
    }

    /// What the calibration under way has come to, once it is enough.
    pub fn measured(&self) -> Option<(Calibration, Option<f32>)> {
        let t = self.tuning.as_ref()?;
        t.measure.as_ref()?.found(self.default_response(t.what).dead.min(0.05))
    }

    /// Done: takes the calibration under way (nothing happens until it is
    /// enough), else closes the window.
    pub fn tuning_done(&mut self) {
        let Some(w) = self.tuning.as_ref().map(|t| t.what) else { return };
        if self.tuning.as_ref().is_some_and(|t| t.measure.is_none()) {
            self.tuning = None;
        } else if let (Some((cal, dead)), Some((mut r, _))) = (self.measured(), self.response(w)) {
            r.cal = Some(cal);
            r.dead = dead.unwrap_or(r.dead);
            self.set_response(w, r);
            if let Some(t) = self.tuning.as_mut() {
                t.measure = None;
            }
        }
    }

    /// Back: leaves the calibration under way, else puts the response back
    /// as it was and closes the window.
    pub fn tuning_back(&mut self) {
        let Some(mut t) = self.tuning.take() else { return };
        if t.measure.take().is_some() {
            self.tuning = Some(t);
        } else {
            let (r, sign) = t.was;
            self.set_response(t.what, r);
            if self.response(t.what).is_some_and(|now| now.1 != sign) {
                self.flip(t.what);
            }
        }
    }

    pub fn take_edges(&mut self) -> Vec<(&'static str, bool)> {
        std::mem::take(&mut self.edges)
    }

    /// An axis's value now, as the action reads it: -1..1 for the stick and
    /// pedals (calibrated, dead zone taken off, curve put on), 0..1 for the throttle and brakes.
    pub fn axis(&self, a: AxisAct) -> Option<f64> {
        let b = self.axes.get(&a)?;
        Some(b.resp.value(a.centred(), b.sign, self.raw(a)?))
    }

    /// What a binding reads as, for the bindings page.
    pub fn describe_axis(&self, a: AxisAct) -> Option<String> {
        self.axes.get(&a).map(|b| crate::i18n::t!("bind.axis", short(&b.name), axis_name(b.code)))
    }

    pub fn describe_button(&self, id: &str) -> Option<String> {
        self.buttons.get(id).map(|b| crate::i18n::t!("bind.button", short(&b.name), button_name(b.code)))
    }

    // ------------------------------------------------------------ the file

    fn path() -> Option<std::path::PathBuf> {
        dirs::config_dir().map(|d| d.join("fablegame").join("bindings.json"))
    }

    pub fn load() -> Self {
        let mut b = Self::default();
        if let Some(j) = Self::path().and_then(|p| std::fs::read(p).ok()).and_then(|d| serde_json::from_slice::<serde_json::Value>(&d).ok()) {
            b.read(&j);
        }
        b
    }

    fn read(&mut self, j: &serde_json::Value) {
        if let Some(m) = j["keys"].as_object() {
            for (id, k) in m {
                if let Some(a) = action(id).filter(|a| a.keyboard) {
                    self.keys.insert(a.id, k.as_str().and_then(key_from_name));
                }
            }
        }
        let dev = |v: &serde_json::Value| -> Option<(Uuid, String, u32)> {
            Some((uuid_from_hex(v["device"].as_str()?)?, v["name"].as_str().unwrap_or("").to_string(), v["code"].as_u64()? as u32))
        };
        for v in j["axes"].as_array().into_iter().flatten() {
            if let (Some(a), Some((dev, name, code))) = (v["action"].as_str().and_then(AxisAct::parse), dev(v)) {
                let sign = if v["sign"].as_f64().unwrap_or(1.0) < 0.0 { -1.0 } else { 1.0 };
                self.axes.insert(a, AxisBind { resp: Response::read(v, a.centred(), a.default_dead()), ..AxisBind::new(dev, &name, code, sign, 0.0) });
            }
        }
        for v in j["buttons"].as_array().into_iter().flatten() {
            if let (Some(a), Some((dev, name, code))) = (v["action"].as_str().and_then(action), dev(v)) {
                self.buttons.insert(a.id, ButtonBind { dev, name, code });
            }
        }
        self.pad.read(&j["gamepad"]);
        for v in j["presets_applied"].as_array().into_iter().flatten() {
            if let Some(u) = v.as_str().and_then(uuid_from_hex) {
                self.auto_done.insert(u);
            }
        }
        self.tidy();
    }

    fn json(&self) -> serde_json::Value {
        let hex = |u: &Uuid| u.iter().map(|b| format!("{b:02x}")).collect::<String>();
        let mut keys = serde_json::Map::new();
        for (id, k) in &self.keys {
            keys.insert(id.to_string(), k.map(|k| serde_json::Value::String(format!("{k:?}"))).unwrap_or(serde_json::Value::Null));
        }
        let mut axes: Vec<_> = self
            .axes
            .iter()
            .map(|(a, b)| {
                let mut v = serde_json::json!({ "action": a.id(), "device": hex(&b.dev), "name": b.name, "code": b.code, "sign": b.sign });
                b.resp.write(&mut v);
                v
            })
            .collect();
        let mut buttons: Vec<_> = self.buttons.iter().map(|(id, b)| serde_json::json!({ "action": id, "device": hex(&b.dev), "name": b.name, "code": b.code })).collect();
        axes.sort_by_key(|v| v["action"].to_string());
        buttons.sort_by_key(|v| v["action"].to_string());
        let mut done: Vec<String> = self.auto_done.iter().map(hex).collect();
        done.sort();
        serde_json::json!({ "keys": keys, "axes": axes, "buttons": buttons, "presets_applied": done, "gamepad": self.pad.json() })
    }

    pub fn save(&self) {
        let Some(p) = Self::path() else { return };
        if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let tmp = p.with_extension("json.tmp");
        let data = serde_json::to_vec_pretty(&self.json()).unwrap_or_default();
        if let Err(e) = std::fs::write(&tmp, data).and_then(|_| std::fs::rename(&tmp, &p)) {
            log::warn!("saving bindings to {}: {e}", p.display());
        }
    }

    /// A fingerprint of what is bound, to see when it needs saving.
    pub fn stamp(&self) -> String {
        self.json().to_string()
    }
}

// ------------------------------------------------------------ presets

/// The device codes as gilrs gives them: the evdev event type in the high
/// half (3 for an axis, 1 for a key), its code in the low half.
const ABS: u32 = 3 << 16;
const BTN: u32 = 1 << 16;
const ABS_X: u32 = ABS;
const ABS_Y: u32 = ABS + 1;
const ABS_Z: u32 = ABS + 2;
const ABS_RZ: u32 = ABS + 5;
const ABS_THROTTLE: u32 = ABS + 6;
const BTN_TRIGGER: u32 = BTN + 0x120;
const BTN_THUMB: u32 = BTN + 0x121;
const BTN_THUMB2: u32 = BTN + 0x122;
const BTN_TOP: u32 = BTN + 0x123;
const BTN_TOP2: u32 = BTN + 0x124;

/// A ready-made set of bindings for a kind of device.
pub struct Preset {
    /// its name's key in the language files
    key: &'static str,
    /// lower-case pieces of a device name it is put on by itself (none: only by hand)
    names: &'static [&'static str],
    /// (axis, code, sign, dead zone)
    axes: &'static [(AxisAct, u32, f32, f32)],
    /// (action id, button code)
    buttons: &'static [(&'static str, u32)],
}

impl Preset {
    pub fn label(&self) -> &'static str {
        crate::i18n::tr(self.key)
    }
}

pub const PRESETS: &[Preset] = &[
    // Measured on the stick itself: Y pitch, X roll (reversed), the twist (Z)
    // rudder, the throttle wheel on the base on Rz.
    Preset {
        key: "preset.velocityone",
        names: &["velocityone flightstick"],
        axes: &[(AxisAct::Pitch, ABS_Y, 1.0, 0.05), (AxisAct::Roll, ABS_X, -1.0, 0.05), (AxisAct::Yaw, ABS_Z, 1.0, 0.08), (AxisAct::Throttle, ABS_RZ, 1.0, 0.02)],
        buttons: &[("brakes", BTN_TRIGGER), ("camera", BTN_THUMB), ("flaps_down", BTN_THUMB2), ("flaps_up", BTN_TOP), ("gear", BTN_TOP2)],
    },
    // The usual HID layout (Logitech Extreme 3D, Thrustmaster T.16000M and
    // the like): X roll, Y pitch, the twist on Rz, a throttle that reads
    // lowest pushed forward.
    Preset {
        key: "preset.joystick",
        names: &[],
        axes: &[(AxisAct::Pitch, ABS_Y, 1.0, 0.05), (AxisAct::Roll, ABS_X, 1.0, 0.05), (AxisAct::Yaw, ABS_RZ, 1.0, 0.08), (AxisAct::Throttle, ABS_THROTTLE, -1.0, 0.02)],
        buttons: &[("brakes", BTN_TRIGGER), ("camera", BTN_THUMB), ("flaps_down", BTN_THUMB2), ("flaps_up", BTN_TOP), ("gear", BTN_TOP2)],
    },
    // Rudder pedals (Logitech/Saitek, Thrustmaster TFRP…): rudder on Rz,
    // the toe brakes on X and Y.
    Preset {
        key: "preset.pedals",
        names: &["rudder", "pedal"],
        axes: &[(AxisAct::Yaw, ABS_RZ, 1.0, 0.03), (AxisAct::BrakeLeft, ABS_X, 1.0, 0.05), (AxisAct::BrakeRight, ABS_Y, 1.0, 0.05)],
        buttons: &[],
    },
];

/// The preset that goes on a device by its name, if any.
pub fn preset_for(name: &str) -> Option<&'static Preset> {
    let n = name.to_lowercase();
    PRESETS.iter().find(|p| p.names.iter().any(|m| n.contains(m)))
}

impl Bindings {
    /// Puts a preset on a device. `over`: replace what is bound already
    /// (by hand); else only fill in what is free (on its own).
    pub fn apply_preset(&mut self, p: &Preset, dev: Uuid, name: &str, over: bool) {
        for &(a, code, sign, dead) in p.axes {
            if over || !self.axes.contains_key(&a) {
                let new = self.rebound(a, AxisBind::new(dev, name, code, sign, dead));
                self.axes.insert(a, new);
            }
        }
        for &(id, code) in p.buttons {
            if let Some(a) = action(id) {
                if over || !self.buttons.contains_key(a.id) {
                    self.buttons.retain(|_, b| !(b.dev == dev && b.code == code));
                    self.buttons.insert(a.id, ButtonBind { dev, name: name.to_string(), code });
                }
            }
        }
        self.auto_done.insert(dev);
    }

    /// A device seen: the first time, if it has nothing bound and a preset
    /// knows it by name, that preset goes on. Returns the preset's name.
    pub fn auto_preset(&mut self, dev: Uuid, name: &str) -> Option<&'static str> {
        if !self.auto_done.insert(dev) || self.uses(&dev) {
            return None;
        }
        let p = preset_for(name)?;
        self.apply_preset(p, dev, name, false);
        Some(p.label())
    }

    /// Takes everything off a device.
    pub fn clear_device(&mut self, dev: &Uuid) {
        self.axes.retain(|_, b| b.dev != *dev);
        self.buttons.retain(|_, b| b.dev != *dev);
    }
}

fn uuid_from_hex(hex: &str) -> Option<Uuid> {
    let mut u = [0u8; 16];
    for (i, b) in u.iter_mut().enumerate() {
        *b = u8::from_str_radix(hex.get(i * 2..i * 2 + 2)?, 16).ok()?;
    }
    Some(u)
}

/// An axis by its evdev name ("Y", "Rz", "Throttle"), else its number.
fn axis_name(code: u32) -> String {
    const N: [&str; 11] = ["X", "Y", "Z", "Rx", "Ry", "Rz", "Throttle", "Rudder", "Wheel", "Gas", "Brake"];
    match (code >> 16, code & 0xffff) {
        (3, c) if (c as usize) < N.len() => N[c as usize].to_string(),
        (_, c) => c.to_string(),
    }
}

/// A button by its number on a joystick (1 = trigger), or its gamepad name.
fn button_name(code: u32) -> String {
    const PAD: [&str; 15] = ["A", "B", "C", "X", "Y", "Z", "LB", "RB", "LT", "RT", "Select", "Start", "Mode", "L3", "R3"];
    match code & 0xffff {
        c @ 0x120..=0x12f => (c - 0x120 + 1).to_string(),
        c @ 0x130..=0x13e => PAD[(c - 0x130) as usize].to_string(),
        c @ 0x2c0..=0x2ff => (c - 0x2c0 + 17).to_string(),
        c => format!("0x{c:x}"),
    }
}

/// A device's name, cut short for the bindings page.
fn short(name: &str) -> String {
    let n: String = name.chars().take(40).collect();
    if n.is_empty() { "?".into() } else { n }
}

/// The keys a binding can be put on, by the name winit gives them.
const KEYS: &[KeyCode] = {
    use KeyCode::*;
    &[
        KeyA, KeyB, KeyC, KeyD, KeyE, KeyF, KeyG, KeyH, KeyI, KeyJ, KeyK, KeyL, KeyM, KeyN, KeyO, KeyP, KeyQ, KeyR, KeyS, KeyT, KeyU, KeyV, KeyW, KeyX, KeyY, KeyZ,
        Digit0, Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9,
        Numpad0, Numpad1, Numpad2, Numpad3, Numpad4, Numpad5, Numpad6, Numpad7, Numpad8, Numpad9, NumpadAdd, NumpadSubtract, NumpadMultiply, NumpadDivide, NumpadDecimal,
        F2, F4, F5, F6, F7, F8, F9, F10, F11, F12,
        ArrowUp, ArrowDown, ArrowLeft, ArrowRight, Home, End, PageUp, PageDown, Insert, Delete,
        ShiftLeft, ShiftRight, ControlLeft, ControlRight, AltLeft, AltRight, Space, Backspace,
        Comma, Period, Slash, Semicolon, Quote, BracketLeft, BracketRight, Backslash, Minus, Equal, Backquote, IntlBackslash,
    ]
};

fn key_from_name(s: &str) -> Option<KeyCode> {
    KEYS.iter().copied().find(|k| format!("{k:?}") == s)
}

/// Whether a key can take a binding (not Esc, Tab, F1, F3, Enter: the menus' own).
pub fn bindable(k: KeyCode) -> bool {
    KEYS.contains(&k)
}

/// A key's name for the bindings page: "W", "Left Shift", "Num 7"…
pub fn key_name(k: KeyCode) -> String {
    let s = format!("{k:?}");
    if let Some(c) = s.strip_prefix("Key").or_else(|| s.strip_prefix("Digit")) {
        return c.to_string();
    }
    if let Some(c) = s.strip_prefix("Numpad") {
        return format!("{} {c}", crate::i18n::tr("key.numpad"));
    }
    let named = match k {
        KeyCode::ShiftLeft => crate::i18n::tr("key.left_shift"),
        KeyCode::ShiftRight => crate::i18n::tr("key.right_shift"),
        KeyCode::ControlLeft => crate::i18n::tr("key.left_ctrl"),
        KeyCode::ControlRight => crate::i18n::tr("key.right_ctrl"),
        KeyCode::AltLeft => "Alt",
        KeyCode::AltRight => "Alt Gr",
        KeyCode::Space => crate::i18n::tr("key.space"),
        KeyCode::Period => ".",
        KeyCode::Comma => ",",
        KeyCode::Slash => "/",
        KeyCode::Semicolon => ";",
        KeyCode::Quote => "'",
        KeyCode::Minus => "-",
        KeyCode::Equal => "=",
        KeyCode::Backquote => "`",
        KeyCode::IntlBackslash => return crate::i18n::tr("key.iso").to_string(),
        KeyCode::ArrowUp => "↑",
        KeyCode::ArrowDown => "↓",
        KeyCode::ArrowLeft => "←",
        KeyCode::ArrowRight => "→",
        KeyCode::PageUp => crate::i18n::tr("key.page_up"),
        KeyCode::PageDown => crate::i18n::tr("key.page_down"),
        KeyCode::Escape => crate::i18n::tr("key.esc"),
        _ => "",
    };
    if named.is_empty() { s } else { named.to_string() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::response::Curve;

    #[test]
    fn canopy_and_master_arm_rebind_independently() {
        let mut b = Bindings::default();
        let canopy = action("canopy").unwrap();
        let arm = action("master_arm").unwrap();
        assert_ne!(b.key_of(canopy), b.key_of(arm));
        b.set_key("canopy", KeyCode::Digit7);
        assert_eq!(b.map_key(KeyCode::Digit7), Some(canopy.key));
        assert_eq!(b.key_of(arm), Some(arm.key));
        assert_eq!(b.map_key(arm.key), Some(arm.key));
        b.set_key("master_arm", KeyCode::Digit8);
        assert_eq!(b.map_key(KeyCode::Digit8), Some(arm.key));
        assert_eq!(b.map_key(KeyCode::Digit7), Some(canopy.key));
    }

    #[test]
    fn rear_camera_iso_shortcut_respects_custom_bindings() {
        use KeyCode::{F6, F9, IntlBackslash, KeyL};
        let mut b = Bindings::default();
        assert_eq!(b.map_key(F6), Some(F6));
        assert_eq!(b.map_key(IntlBackslash), Some(F6));
        b.set_key("gear", IntlBackslash);
        assert_eq!(b.map_key(IntlBackslash), Some(KeyL));
        b.reset_key("gear");
        b.set_key("tail_view", F9);
        assert_eq!(b.map_key(IntlBackslash), Some(IntlBackslash));
        assert_eq!(b.map_key(F6), None);
        assert_eq!(b.map_key(F9), Some(F6));
    }

    #[test]
    fn moving_keys() {
        let mut b = Bindings::default();
        let pitch_down = action("pitch_down").unwrap();
        let pitch_up = action("pitch_up").unwrap();
        assert_eq!(b.map_key(KeyCode::KeyW), Some(KeyCode::KeyW));
        // Pitch down onto F13 (a key no action has): F13 now pitches down, W does nothing.
        b.set_key("pitch_down", KeyCode::F13);
        assert_eq!(b.map_key(KeyCode::F13), Some(KeyCode::KeyW));
        assert_eq!(b.map_key(KeyCode::KeyW), None);
        // Pitch down onto S takes it from pitch up, which is left without a key.
        b.set_key("pitch_down", KeyCode::KeyS);
        assert_eq!(b.map_key(KeyCode::KeyS), Some(KeyCode::KeyW));
        assert_eq!(b.key_of(pitch_up), None);
        assert_eq!(b.map_key(KeyCode::F13), Some(KeyCode::F13));
        // Back to the defaults.
        b.reset_key("pitch_down");
        b.reset_key("pitch_up");
        assert_eq!((b.key_of(pitch_down), b.key_of(pitch_up)), (Some(KeyCode::KeyW), Some(KeyCode::KeyS)));
        assert_eq!(b.map_key(KeyCode::KeyS), Some(KeyCode::KeyS));
        assert!(b.keys.is_empty());
    }

    #[test]
    fn axes_learn_their_sign() {
        let mut b = Bindings::default();
        let dev = [7u8; 16];
        b.axis_event(dev, "Stick", 1, 0.02);
        b.start_capture(Capture::Axis(AxisAct::Pitch));
        // Another axis drifting a little is not taken; this one pulled back (to -1) is.
        b.axis_event(dev, "Stick", 5, 0.3);
        b.axis_event(dev, "Stick", 1, -0.28);
        assert!(b.waiting() && (b.capture_progress() - 0.5).abs() < 1e-6);
        b.axis_event(dev, "Stick", 1, -0.9);
        assert_eq!(b.capture, None);
        assert!(!b.waiting());
        assert_eq!(b.axes[&AxisAct::Pitch].sign, -1.0);
        assert!((b.axis(AxisAct::Pitch).unwrap() - 0.896).abs() < 0.01);
        // A throttle at idle reads 0, full 1.
        b.start_capture(Capture::Axis(AxisAct::Throttle));
        b.axis_event(dev, "Stick", 2, -1.0);
        b.axis_event(dev, "Stick", 2, 1.0);
        assert_eq!(b.axis(AxisAct::Throttle), Some(1.0));
        b.axis_event(dev, "Stick", 2, -1.0);
        assert_eq!(b.axis(AxisAct::Throttle), Some(0.0));
    }

    #[test]
    fn buttons_and_file() {
        let mut b = Bindings::default();
        let dev = [0xab; 16];
        b.start_capture(Capture::Button("gear"));
        b.button_event(dev, "Throttle quadrant", 290, true);
        b.button_event(dev, "Throttle quadrant", 290, false);
        b.button_event(dev, "Throttle quadrant", 290, true);
        assert_eq!(b.take_edges(), vec![("gear", false), ("gear", true)]);
        b.set_key("gear", KeyCode::KeyJ);
        b.axes.insert(AxisAct::Yaw, AxisBind { resp: Response { dead: 0.1, cal: Some(Calibration { min: -0.8, centre: 0.1, max: 0.9 }), curve: Curve::shaped(0.4) }, ..AxisBind::new(dev, "Pedals", 5, -1.0, 0.1) });
        let mut c = Bindings::default();
        c.read(&b.json());
        assert_eq!(c.buttons, b.buttons);
        assert_eq!(c.axes, b.axes);
        assert_eq!(c.map_key(KeyCode::KeyJ), Some(KeyCode::KeyL));
        assert!(c.uses(&dev));
        assert_eq!((axis_name(ABS_Y), axis_name(ABS_RZ), button_name(BTN_TRIGGER), button_name(BTN + 0x2c5)), ("Y".into(), "Rz".into(), "1".into(), "22".into()));
    }

    #[test]
    fn dead_zones() {
        let mut b = Bindings::default();
        let dev = [1u8; 16];
        b.axes.insert(AxisAct::Roll, AxisBind::new(dev, "S", 0, 1.0, 0.2));
        b.axes.insert(AxisAct::Throttle, AxisBind::new(dev, "S", 6, 1.0, 0.1));
        b.axis_event(dev, "S", 0, 0.15);
        b.axis_event(dev, "S", 6, -0.85);
        assert_eq!((b.axis(AxisAct::Roll), b.axis(AxisAct::Throttle)), (Some(0.0), Some(0.0)));
        b.axis_event(dev, "S", 0, 0.6);
        b.axis_event(dev, "S", 6, 1.0);
        assert!((b.axis(AxisAct::Roll).unwrap() - 0.5).abs() < 1e-6);
        assert_eq!(b.axis(AxisAct::Throttle), Some(1.0));
    }

    #[test]
    fn an_axis_from_the_device_chosen() {
        let mut b = Bindings::default();
        let (stick, pedals) = ([1u8; 16], [2u8; 16]);
        b.axis_event(stick, "Stick", 0, 0.0);
        b.axis_event(pedals, "Pedals", 0, 0.0);
        b.start_axis_capture(AxisAct::Yaw, pedals);
        b.axis_event(stick, "Stick", 0, 0.9);
        assert_eq!((b.pad_tried.as_deref(), b.capture_progress()), (Some("Stick"), 0.0));
        assert!(b.waiting() && b.axes.is_empty());
        b.axis_event(pedals, "Pedals", 0, 0.9);
        assert_eq!((b.waiting(), b.axes[&AxisAct::Yaw].dev), (false, pedals));
        // Not chosen, any will do.
        b.start_capture(Capture::Axis(AxisAct::Roll));
        b.axis_event(stick, "Stick", 0, -0.2);
        assert_eq!(b.axes[&AxisAct::Roll].dev, stick);
    }

    #[test]
    fn adjusting_an_axis() {
        let mut b = Bindings::default();
        let dev = [9u8; 16];
        let mut now = 0.0;
        // A stick that rests at 0.1, reaches only -0.7 and 0.8, and is bound the other way round.
        let pitch = Tuned::Joy(AxisAct::Pitch);
        b.start_tuning(pitch, now);
        assert!(!b.waiting(), "nothing bound, nothing to adjust");
        b.axes.insert(AxisAct::Pitch, AxisBind::new(dev, "S", 1, -1.0, 0.05));
        b.start_tuning(pitch, now);
        b.start_measuring(now);
        b.tuning_done();
        assert!(b.waiting() && b.measured().is_none(), "not moved yet");
        for raw in [-0.7, 0.1, 0.8, 0.1, -0.7, 0.1] {
            b.axis_event(dev, "S", 1, raw);
            // Another axis of the same device is none of its business.
            b.axis_event(dev, "S", 2, -1.0);
            for _ in 0..30 {
                now += 1.0 / 60.0;
                b.tuning.as_mut().unwrap().shown = now;
                b.tuning_step(None, now);
            }
        }
        b.tuning_done();
        assert!(b.tuning.as_ref().is_some_and(|t| t.measure.is_none()), "back on the graph");
        for (raw, want) in [(0.1, 0.0), (-0.7, 1.0), (0.8, -1.0), (1.0, -1.0)] {
            b.axis_event(dev, "S", 1, raw);
            assert!((b.axis(AxisAct::Pitch).unwrap() - want).abs() < 1e-6, "{raw}");
        }
        b.tuning_done();
        assert!(!b.waiting());
        // Cancelled, it is as it was.
        let kept = b.axes[&AxisAct::Pitch].resp.clone();
        b.start_tuning(pitch, now);
        b.set_response(pitch, Response::new(0.3));
        b.flip(pitch);
        assert!(!b.inverted(pitch));
        b.tuning_back();
        assert!(b.inverted(pitch));
        assert_eq!((b.tuning.clone(), &b.axes[&AxisAct::Pitch].resp), (None, &kept));
        // Bound again on the same axis it stays calibrated; on another it does not.
        b.axis_event(dev, "S", 1, 0.1);
        b.start_capture(Capture::Axis(AxisAct::Pitch));
        b.axis_event(dev, "S", 1, -0.7);
        assert_eq!(b.axes[&AxisAct::Pitch].resp.cal, kept.cal);
        b.start_capture(Capture::Axis(AxisAct::Pitch));
        b.axis_event(dev, "S", 2, 1.0);
        assert_eq!((b.axes[&AxisAct::Pitch].code, b.axes[&AxisAct::Pitch].resp.cal), (2, None));
        // The settings gone, the devices are free again.
        b.start_tuning(pitch, now);
        b.tuning_step(None, now + 3.0);
        assert!(!b.waiting());
        // A gamepad's: the stick the action is on.
        let roll = Tuned::Pad(PadAxis::Roll);
        b.start_tuning(roll, now);
        b.flip(roll);
        assert!(b.inverted(roll));
        b.tuning_back();
        assert!(!b.inverted(roll) && b.pad.is_default());
        b.start_tuning(roll, now);
        b.set_response(roll, Response { curve: Curve::shaped(0.5), ..Response::new(0.03) });
        b.tuning_done();
        assert_eq!(b.pad.response(crate::padmap::Stick::LX).dead, 0.03);
        assert_eq!(b.pad.response(crate::padmap::Stick::LY), b.default_response(Tuned::Pad(PadAxis::Pitch)));
        let live = crate::padmap::Live { ls: [0.4, 0.2], ..Default::default() };
        assert_eq!((b.reading(roll, Some(live)), b.reading(roll, None)), (Some(0.4), None));
    }

    #[test]
    fn files_from_before() {
        let mut b = Bindings::default();
        b.read(&serde_json::json!({ "axes": [{ "action": "roll", "device": "01".repeat(16), "name": "S", "code": 0, "sign": 1.0, "dead": 0.07 }] }));
        assert_eq!(b.axes[&AxisAct::Roll], AxisBind::new([1; 16], "S", 0, 1.0, 0.07));
    }

    #[test]
    fn presets() {
        let mut b = Bindings::default();
        let stick = [2u8; 16];
        // A VelocityOne seen for the first time gets its preset, once.
        assert!(b.auto_preset(stick, "Turtle Beach VelocityOne Flightstick").is_some());
        assert_eq!(b.axes[&AxisAct::Yaw].code, ABS_Z);
        assert_eq!(b.buttons["gear"].code, BTN_TOP2);
        b.clear_device(&stick);
        assert!(b.auto_preset(stick, "Turtle Beach VelocityOne Flightstick").is_none());
        assert!(b.axes.is_empty());
        // Pedals fill in only what is free; an unknown device is left alone.
        let pedals = [3u8; 16];
        b.apply_preset(&PRESETS[1], stick, "Stick", true);
        assert!(b.auto_preset(pedals, "Thrustmaster T-Rudder").is_some());
        assert_eq!(b.axes[&AxisAct::Yaw].dev, stick);
        assert_eq!(b.axes[&AxisAct::BrakeLeft].dev, pedals);
        assert!(b.auto_preset([4u8; 16], "Some Gamepad").is_none());
        // And it is all remembered.
        let mut c = Bindings::default();
        c.read(&b.json());
        assert!(c.auto_preset(stick, "Turtle Beach VelocityOne Flightstick").is_none());
        assert_eq!(c.axes, b.axes);
    }
}
