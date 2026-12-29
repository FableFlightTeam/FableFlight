//! The UH-1H's cockpit and cabin: the one-piece steam gauge panel under its
//! arched glareshield, the pedestal's two columns of radio and control
//! panels, the overhead console with its breakers, two cyclics, two
//! collectives with their twist grips, the armoured crew seats, and the
//! troop compartment round the transmission's housing.
//!
//! # Sources
//!
//! [TM] US Army TM 55-1520-210-10 (see `mod.rs`): figure 2-4 (the panel: every
//! instrument's place here is measured off it, 1.1 mm a pixel, the panel
//! being est. 0.88 m wide from its 3 1/4 inch instruments), figure 2-5 (the
//! compartment, the pedestal, the collective's and cyclic's heads, the
//! overhead console), figure 2-6 (the engine and miscellaneous panels), figure
//! 2-9 (the caution panel's words) and figure 5-1 (the instruments' markings).
//! The eye, the seats' places and the cabin's furniture are estimates from
//! the crew's station (FS 46.7 in) and photographs (those listed in `details.rs`).
//!
//! # What can be worked with the mouse
//!
//! On the pilot's (right) collective: the lever (wheel), the throttle's
//! twist grip by its scalloped ring (wheel: OFF, the idle stop, full open),
//! the start trigger (hold), the landing light (click). On the pilot's
//! cyclic: the force trim button (hold), and a trim hat on its head (wheel;
//! the H model has none: it stands in for the hand's small corrections).
//! Overhead: BAT, MAIN GEN, STBY GEN, INVTR, POSITION and ANTI COLL lights,
//! PITOT HTR, DOME LT, the pilot's instrument lights. Pedestal: FUEL MAIN,
//! DE-ICE, FORCE TRIM (the steady hand of plane/heli/afcs.rs).
//!
//! A cold start by [TM] chapter 8: BAT on, INVTR and generators on, FUEL
//! MAIN on, the twist grip to the idle stop, hold the start trigger to
//! 40 % N1, let it idle, the twist grip full open.
//!
//! # Simplified or decorative
//!
//! - The governor's EMER position, the hydraulics switch, START FUEL, the auxiliary
//!   fuel pumps, the radios, the breakers, the heater and the wipers are fixed.
//! - The cargo release, the hoist and the weapons are not fitted.
//! - The generators' and the inverter's switches are shown by the meters, the
//!   caution panel and the gyros' flags; the electrical system is the
//!   simulator's one battery and bus.
//! - The doors open together, from the keyboard (canopy).

use super::{at, exterior};
use crate::aircraft::h145::cockpit::{toggle, Face};
use crate::aircraft::rotorcraft::bits;
use crate::aircraft::Hotspot;
use crate::airframe::{lamp, mat, mt, pat, Anim, Builder, Drive, Input, Mat, Mesh, BLACK, CHROME, G_FUSE, RUBBER, SCREW_BLACK, SCREW_STEEL, SP};
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

/// The crew seats' centres across, the floor's height over the ground (est.).
pub const SEAT_X: f32 = 0.53;
pub const FLOOR_H: f32 = 0.88;
/// The pilot's eye (right seat), est.: 0.78 m over the cushion.
pub const EYE: Vec3 = Vec3::new(SEAT_X, 1.98 - super::CG_H, 1.50 - super::CG_D);

/// What the faces show (`mat::DISPLAY` extra); keep in step with deckuh1.wgsl.
pub mod screen {
    pub const ASI: f32 = 200.0;
    pub const ADI: f32 = 201.0;
    pub const ALT: f32 = 202.0;
    pub const RMI: f32 = 203.0;
    pub const VSI: f32 = 204.0;
    pub const TURN: f32 = 205.0;
    pub const CDI: f32 = 206.0;
    pub const CLOCK: f32 = 207.0;
    pub const TACH: f32 = 208.0;
    pub const TORQUE: f32 = 209.0;
    pub const N1: f32 = 210.0;
    pub const EGT: f32 = 211.0;
    pub const FUEL_P: f32 = 212.0;
    pub const FUEL_Q: f32 = 213.0;
    pub const ENG_OIL_P: f32 = 214.0;
    pub const ENG_OIL_T: f32 = 215.0;
    pub const XMSN_P: f32 = 216.0;
    pub const XMSN_T: f32 = 217.0;
    pub const LOAD_MAIN: f32 = 218.0;
    pub const VOLTS_DC: f32 = 219.0;
    pub const LOAD_STBY: f32 = 220.0;
    pub const VOLTS_AC: f32 = 221.0;
    pub const CAUTION: f32 = 222.0;
    pub const MASTER: f32 = 223.0;
    pub const RPM: f32 = 224.0;
    pub const FIRE: f32 = 225.0;
    pub const LIMITS: f32 = 226.0;
    pub const COMPASS: f32 = 227.0;
    pub const CARD: f32 = 228.0;
    pub const FREQ: f32 = 229.0;
    /// 300 + k: the engraved label `LABELS[k]`
    pub const LABEL: f32 = 300.0;
}

/// The caution panel's segments ([TM] figure 2-9), left column then right, top down.
pub const CAUTIONS: [&str; 20] = [
    "ENG OIL PRESS", "ENGINE ICING", "ENG ICE DET", "ENG CHIP DET", "LEFT FUEL BOOST", "RGHT FUEL BOOST", "ENG FUEL PUMP", "20 MINUTE", "FUEL FILTER", "GOV EMER",
    "AUX FUEL LOW", "XMSN OIL PRESS", "XMSN OIL HOT", "HYD PRESSURE", "ENG INLET AIR", "INST INVERTER", "DC GENERATOR", "EXTERNAL POWER", "CHIP DETECTOR", "IFF",
];

/// Every engraved word in the cockpit.
pub const LABELS: &[&str] = &[
    "ENGINE", "MAIN", "FUEL", "START", "ON", "OFF", "DE-ICE", "GOV", "AUTO", "EMER", "LOW RPM", "AUDIO", "INT AUX FUEL", "LEFT", "RIGHT", "HYD", "CONT",
    "FORCE TRIM", "CHIP DET", "BOTH", "XMSN", "TAIL ROTOR", "CAUTION", "BRT", "DIM", "RESET", "TEST", "DOME LT", "WHITE", "GREEN", "PITOT HTR", "EXT LTS",
    "POSITION", "ANTI COLL", "STEADY", "FLASH", "BRIGHT", "WIPERS", "PARK", "LOW", "HIGH", "CARGO REL", "ARM", "CABIN HEATING", "BLEED AIR", "AFT OUTLET",
    "INST LTG", "CONSOLE", "PED", "SEC", "ENG", "COPILOT", "PILOT", "AC POWER", "PHASE", "INVTR", "SPARE", "DC POWER", "MAIN GEN", "STBY GEN", "BAT", "VM",
    "NON-ESS BUS", "NORMAL ON", "MANUAL ON", "VHF NAV", "FM COMM", "UHF COMM", "ADF", "ICS", "IFF", "VOL", "SQ", "XMIT", "NO STEP", "PULL", "FIRE", "EXIT",
    "JETTISON", "SL", "LDG LT", "INCR", "DECR", "IDLE REL", "SEARCH", "PUSH", "FIRST AID", "MAP CASE", "HEAT", "AIR", "0", "1", "2", "3", "4",
];

/// The texts as WGSL: `uh_label(i)` the engraved words, `uh_caution(i)` the
/// caution panel's, and named constants (packed as `b747::deck::packed_string`
/// packs them; appended to the legend strings).
pub fn text_wgsl() -> String {
    let vec = |t: &str| {
        assert!(t.chars().count() <= 15, "{t} is too long");
        let p = crate::aircraft::b747::deck::packed_string(t);
        format!("vec4u({}u, {}u, {}u, {}u)", p[0], p[1], p[2], p[3])
    };
    let mut out = String::new();
    for (name, list) in [("uh_label", LABELS), ("uh_caution", &CAUTIONS[..])] {
        out += &format!("fn {name}(i: u32) -> vec4u {{\n  switch i {{\n");
        for (k, t) in list.iter().enumerate() {
            out += &format!("    case {k}u: {{ return {}; }}\n", vec(t));
        }
        out += "    default: { return vec4u(0u); }\n  }\n}\n";
    }
    for (name, t) in FACE_TEXT {
        out += &format!("const UH_{name} = {};\n", vec(t));
    }
    out
}
/// The words on the instruments' faces: deckuh1.wgsl's `UH_*` constants.
pub const FACE_TEXT: &[(&str, &str)] = &[
    ("KNOTS", "KNOTS"), ("ALT", "ALT"), ("FT100", "100 FT"), ("FPM", "1000 FPM"), ("UP", "UP"), ("DN", "DN"), ("RPM", "RPM"), ("ROTOR", "ROTOR"), ("ENGINE", "ENGINE"),
    ("TORQUE", "TORQUE"), ("PSI", "PSI"), ("PCT", "PERCENT"), ("EGT", "EXH TEMP"), ("CX100", "°C X 100"), ("FUEL", "FUEL"), ("LBS", "LBS X 100"), ("PRESS", "PRESS"),
    ("OIL", "OIL"), ("ENG", "ENG"), ("XMSN", "XMSN"), ("TEMP", "TEMP"), ("DEGC", "°C"), ("LOAD", "LOAD"), ("MAIN", "MAIN GEN"), ("STBY", "STBY GEN"), ("DC", "DC VOLTS"), ("AC", "AC VOLTS"),
    ("TURN", "2 MIN TURN"), ("L", "L"), ("R", "R"), ("OFF", "OFF"), ("TO", "TO"), ("FR", "FR"), ("MASTER", "MASTER"), ("CAUTION", "CAUTION"), ("FIRE", "FIRE"),
    ("LIM0", "AIRSPEED LIMITS"), ("LIM1", "KNOTS IAS"), ("LIM2", "GROSS WT LB"), ("W1", "7500"), ("W2", "8500"), ("W3", "9500"),
];

// ---------------------------------------------------------------- materials

/// The panels' matt black ([TM]'s photographs: lustreless black), the
/// crew compartment's dark grey, the cabin's grey-green blankets (est.).
const PANEL: Mat = mt(mat::SATIN, 0.020, 0.020, 0.021);
const SUB: Mat = mt(mat::PLASTIC, 0.024, 0.024, 0.025);
const HOOD: Mat = mt(mat::SATIN, 0.013, 0.013, 0.013);
const BEZEL: Mat = mt(mat::PLASTIC, 0.012, 0.012, 0.013);
const KNOB: Mat = mt(mat::PLASTIC, 0.010, 0.010, 0.011);
const LINING_CREW: Mat = mt(mat::SATIN, 0.060, 0.064, 0.060).pat(pat::LINING);
const LINING_CABIN: Mat = mt(mat::FABRIC, 0.125, 0.140, 0.105).pat(pat::LINING);
const FRAME: Mat = mt(mat::SATIN, 0.040, 0.042, 0.038);
/// The nose's and floor beams' sheet aluminium, painted light grey.
const WEBS: Mat = mt(mat::SATIN, 0.105, 0.110, 0.105);
const BLANKET: Mat = mt(mat::FABRIC, 0.120, 0.135, 0.100).pat(pat::SEAT);
const FLOOR: Mat = mt(mat::SATIN, 0.075, 0.080, 0.070).pat(pat::NONSLIP);
const ARMOUR: Mat = mt(mat::SATIN, 0.070, 0.076, 0.055);
const CUSHION: Mat = mt(mat::FABRIC, 0.036, 0.037, 0.024).pat(pat::SEAT);
const WEB: Mat = mt(mat::FABRIC, 0.062, 0.061, 0.040);
const CANVAS: Mat = mt(mat::FABRIC, 0.050, 0.051, 0.033).pat(pat::SEAT);
const BUCKLE: Mat = mt(mat::STEEL, 0.30, 0.30, 0.31);
const ALU: Mat = mt(mat::ALU, 0.50, 0.51, 0.52);
const TUBE: Mat = mt(mat::STEEL, 0.45, 0.46, 0.47);
const RED: Mat = mt(mat::PLASTIC, 0.40, 0.02, 0.015);
const DISPLAY: Mat = mt(mat::DISPLAY, 0.0, 0.0, 0.0);

// ---------------------------------------------------------------- helpers

/// The engraved word `text` at (u, v) on face `f`, its letters `gh` high.
fn word(m: &mut Mesh, f: &Face, u: f32, v: f32, h: f32, gh: f32, text: &str) {
    let k = LABELS.iter().position(|t| *t == text).unwrap_or_else(|| panic!("no label {text:?}"));
    // (deckuh1.wgsl `uh_label_face` works the margins out from the word's length)
    let hw = ((text.chars().count() as f32 * 1.45 - 0.45) * 0.25 + 0.3) * gh;
    f.screen(m, u, v, h, hw, gh * 0.72, screen::LABEL + k as f32);
}
/// A quarter-turn (Dzus) fastener.
fn dzus(m: &mut Mesh, f: &Face, u: f32, v: f32, h: f32) {
    let (c, n) = (f.at(u, v, h), f.n());
    m.lathe(&mt(mat::STEEL, 0.30, 0.30, 0.31), c, n, &[[0.0052, 0.0], [0.0052, 0.0012], [0.0040, 0.0022], [0.0, 0.0022]], 10, false);
    m.rbox(&BLACK, f.at(u, v, h + 0.0023), Vec3::new(0.0034, 0.0007, 0.0002), 0.0, f.rot() * Quat::from_rotation_z(u * 91.0 + v * 37.0));
}
/// A round knob with a skirt and a white pointer.
fn knob(m: &mut Mesh, f: &Face, u: f32, v: f32, h: f32, r: f32, turn: f32) {
    let (c, n) = (f.at(u, v, h), f.n());
    m.lathe(&KNOB, c, n, &[[r, 0.0], [r, r * 0.35], [r * 0.80, r * 0.45], [r * 0.74, r * 1.05], [r * 0.60, r * 1.15], [0.0, r * 1.15]], 18, false);
    let q = f.rot() * Quat::from_rotation_z(turn);
    m.rbox(&mt(mat::PAINT, 0.6, 0.6, 0.57), c + n * r * 1.16 + q * Vec3::Y * r * 0.38, Vec3::new(r * 0.07, r * 0.32, r * 0.03), 0.0, q);
}
/// A fixed toggle switch (decorative), thrown up (`on`) or down.
fn fixed_toggle(m: &mut Mesh, f: &Face, u: f32, v: f32, h: f32, on: bool) {
    let (c, n) = (f.at(u, v, h), f.n());
    m.lathe(&mt(mat::STEEL, 0.5, 0.5, 0.5), c, n, &[[0.0072, 0.0], [0.0072, 0.0025], [0.0, 0.0028]], 6, false);
    m.lathe(&CHROME, c, n, &[[0.0048, 0.0], [0.0048, 0.0055], [0.0, 0.006]], 10, false);
    let tip = c + n * 0.020 + f.ay * if on { 0.008 } else { -0.008 };
    m.tube(&TUBE, &[c + n * 0.004, tip], &|t| 0.0018 + 0.0012 * t, 8, true);
}

/// The panel's face and the drawing's pixels on it ([TM] figure 2-4).
fn panel_face() -> Face {
    let t = 0.14f32;
    Face { c: at(0.0, 0.80, 1.405), ax: Vec3::X, ay: Vec3::new(0.0, t.cos(), -t.sin()) }
}
fn px(x: f32, y: f32) -> (f32, f32) {
    ((x - 730.0) * 0.0011, (402.0 - y) * 0.0011)
}

/// An instrument: its flange with four screws, the rounded case rim, the face a little down in it.
fn instrument(m: &mut Mesh, f: &Face, x: f32, y: f32, r_px: f32, id: f32) {
    let (u, v) = px(x, y);
    let r = r_px * 0.0011;
    let n = f.n();
    f.bx(m, &BEZEL, u, v, 0.0, Vec3::new(r * 1.06, r * 1.06, 0.0022), 0.002);
    for (a, b) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        m.screw(&SCREW_BLACK, f.at(u + a * r * 0.88, v + b * r * 0.88, 0.0044), n, 0.0026, u * 31.0 + a + b * 3.0);
    }
    let c = f.at(u, v, 0.0);
    m.lathe(&BEZEL, c, n, &[[r * 1.0, 0.004], [r * 1.0, 0.0085], [r * 0.95, 0.0105], [r * 0.90, 0.0090], [r * 0.885, 0.0050]], 40, true);
    m.disc(&DISPLAY.x(id), c + n * 0.0052, n, f.ay, r * 0.89, 48);
}

/// The cabin's inner surface: the skin's sections less `t` all round.
fn inner(d: f32, t: f32) -> exterior::Sec {
    let mut s = exterior::sec(&exterior::POD, d);
    s.w -= t;
    s.top -= t;
    s.bot += t;
    s
}
/// How far out the cabin's inside is at station `d`, height `h` (inset `t`).
pub fn wall_x(d: f32, h: f32, t: f32) -> f32 {
    let s = inner(d, t);
    let (hh, n) = if h > s.mid { (s.top - s.mid, s.nt) } else { (s.mid - s.bot, s.nb) };
    let v = ((h - s.mid) / hh).abs().min(1.0);
    s.w * (1.0 - v.powf(n)).max(0.0).powf(1.0 / n)
}
fn ceiling(x: f32, d: f32, t: f32) -> f32 {
    let s = inner(d, t);
    s.mid + (s.top - s.mid) * (1.0 - (x.abs() / s.w).min(1.0).powf(s.nt)).max(0.0).powf(1.0 / s.nt)
}

// ---------------------------------------------------------------- the build

pub fn build(b: &mut Builder) {
    lining(b);
    frames(b);
    floor(b);
    cabin(b);
    seats(b);
    panel(b);
    pedestal(b);
    overhead(b);
    for (k, x) in [SEAT_X, -SEAT_X].into_iter().enumerate() {
        cyclic(b, x, k == 0);
        collective(b, x - 0.295, k == 0);
        pedals(b, x);
    }
}

/// The inside skin, 3 cm in, its windows cut as the outside's (pat::LINING):
/// painted over the crew, quilted blankets in the cabin. Each door's goes with the door.
fn lining(b: &mut Builder) {
    const T: f32 = 0.03;
    const AFT: f32 = 4.52;
    let mut ds = Vec::new();
    let mut d = 0.05f32;
    while d < AFT {
        ds.push(d);
        d += if d < 1.3 { 0.02 } else { 0.04 };
    }
    ds.push(AFT);
    let nt = 80;
    let rows: Vec<Vec<SP>> = ds
        .iter()
        .map(|&d| {
            let s = inner(d, T);
            (0..=nt).map(|i| { let q = exterior::sec_pt(&s, PI * (1.0 - i as f32 / nt as f32)); (at(q.x, d, q.y), [d, q.y], 0.0) }).collect()
        })
        .collect();
    let split = super::bz(1.98);
    let door_of = |c: Vec3| match exterior::door_at(Vec3::new(c.x + T, c.y, c.z)) {
        exterior::Door::None => 0usize,
        exterior::Door::Crew => 1,
        exterior::Door::Panel => 2,
        exterior::Door::Slide => 3,
    };
    let mut parts: [Mesh; 4] = Default::default();
    for (mt_, aft) in [(LINING_CREW, false), (LINING_CABIN, true)] {
        let mut whole = Mesh::default();
        whole.grid(&mt_, &rows, false, false);
        let whole = exterior::cut_at_doors(&whole);
        for (k, part) in crate::aircraft::h145::exterior::sort_tris(&whole, 8, |c| door_of(c) + if (c.z >= split) == aft { 0 } else { 4 }).into_iter().enumerate().take(4) {
            parts[k].append(&part);
        }
    }
    let mut fixed = parts[0].clone();
    let l = fixed.mirror_x();
    fixed.append(&l);
    b.fixed("cabin lining", G_FUSE, fixed);
    for (k, names) in [(1usize, ["left crew door", "right crew door"]), (2, ["left door panel", "right door panel"]), (3, ["left sliding door", "right sliding door"])] {
        // the inside's handle and the armrest of the crew's doors
        let mut m = parts[k].clone();
        if k == 1 {
            let (d, h) = (1.60, 1.22);
            let x = wall_x(d, h, 0.029);
            m.tube(&TUBE, &[at(x, d, h), at(x - 0.035, d, h), at(x - 0.040, d - 0.13, h + 0.01)], &|_| 0.008, 10, true);
        }
        if k == 3 {
            let (d, h) = (2.72, 1.24);
            let x = wall_x(d, h, 0.029);
            m.tube(&TUBE, &[at(x, d, h), at(x - 0.030, d, h), at(x - 0.030, d + 0.12, h)], &|_| 0.008, 10, true);
        }
        let l = m.mirror_x();
        for (name, mesh) in [(names[0], l), (names[1], m)] {
            let parent = b.pieces.iter().position(|q| q.name == name).expect("a door");
            b.add(if name.starts_with("left") { "left door lining" } else { "right door lining" }, G_FUSE, mesh, Anim::Fixed, Vec3::ZERO, Vec3::X, Some(parent));
        }
    }
}

/// The structure one sees inside: the windscreens' frames and centre post, the
/// door posts, the roof's beams between the green windows.
fn frames(b: &mut Builder) {
    let mut m = Mesh::default();
    let top_d = exterior::SCREEN_TOP + 0.030;
    // where the header runs into the leaning pillar
    let mut xj = 0.9;
    for i in 0..400 {
        let x = i as f32 * 0.003;
        if exterior::pillar(ceiling(x, top_d, 0.03)) - 0.055 <= exterior::SCREEN_TOP {
            xj = x;
            break;
        }
    }
    let hj = ceiling(xj, top_d, 0.035);
    for sx in [-1.0f32, 1.0] {
        let mut pts: Vec<Vec3> = (0..=12).map(|i| { let x = xj * i as f32 / 12.0; at(sx * x, top_d, ceiling(x, top_d, 0.035) - 0.006) }).collect();
        pts.extend((1..=14).map(|i| { let h = hj + (1.36 - hj) * i as f32 / 14.0; let d = exterior::pillar(h) - 0.034; at(sx * (wall_x(d, h, 0.035) - 0.010), d, h) }));
        // (one bent tube: the corner rounded by cutting it twice)
        for _ in 0..2 {
            let mut q = vec![pts[0]];
            for w in pts.windows(2) {
                q.extend([w[0].lerp(w[1], 0.25), w[0].lerp(w[1], 0.75)]);
            }
            q.push(*pts.last().unwrap());
            pts = q;
        }
        m.tube(&FRAME, &pts, &|_| 0.021, 12, true);
        // the door post between the crew's door and the cabin, floor to roof, with its stiffeners
        let post: Vec<Vec3> = (0..=14).map(|i| { let h = 0.88 + (2.20 - 0.88) * i as f32 / 14.0; at(sx * (wall_x(1.86, h, 0.035) - 0.020), 1.86, h) }).collect();
        m.tube(&FRAME, &post, &|_| 0.042, 14, true);
        // along the sill of the screens
        let pts: Vec<Vec3> = (0..=12).map(|i| { let x = 0.02 + 0.86 * i as f32 / 12.0; let h = exterior::SCREEN_BASE[0] - exterior::SCREEN_BASE[1] * x * x - 0.022; let mut d = 0.30; while d < 1.0 && ceiling(x, d, 0.03) < h { d += 0.004; } at(sx * x, d + 0.015, h) }).collect();
        m.tube(&FRAME, &pts, &|_| 0.014, 10, true);
        // the roof window's fore and aft beam outboard, and by the console
        for x in [exterior::ROOF_WIN[2] - 0.02, exterior::ROOF_WIN[3] + 0.002] {
            let pts: Vec<Vec3> = (0..=8).map(|i| { let d = 1.12 + 0.62 * i as f32 / 8.0; at(sx * x, d, ceiling(x, d, 0.035) - 0.004) }).collect();
            m.tube(&FRAME, &pts, &|_| 0.013, 10, true);
        }
    }
    // the beam across behind the roof windows (between the rails: the crew's doors shut outboard of them), and the cabin's roof bows
    for (d, r) in [(1.685f32, 0.020f32), (2.50, 0.024), (3.40, 0.024), (4.20, 0.024)] {
        let pts: Vec<Vec3> = (0..=20).map(|i| { let w = if d < 1.8 { 0.84 } else { 0.98 }; let x = w * (i as f32 / 10.0 - 1.0); at(x, d, ceiling(x, d, 0.035) - 0.010) }).collect();
        // (run out thin into the lining at their ends)
        m.tube(&FRAME, &pts, &|t| r * (1.0 - 0.6 * (2.0 * t - 1.0).abs().powi(8)), 10, true);
    }
    // the centre post, up the middle of the windscreen
    let pts: Vec<Vec3> = (0..=12).map(|i| { let d = 0.545 + (top_d - 0.545) * i as f32 / 12.0; at(0.0, d, inner(d, 0.046).top) }).collect();
    m.tube(&FRAME, &pts, &|_| 0.024, 12, true);
    b.fixed("windscreen frames", G_FUSE, m);
}

/// The honeycomb floor with its tie-down rings, the nose's box between the chin bubbles.
fn floor(b: &mut Builder) {
    let mut m = Mesh::default();
    let rows: Vec<Vec<SP>> = (0..=50)
        .map(|i| {
            let d = 0.72 + (4.50 - 0.72) * i as f32 / 50.0;
            let w = wall_x(d, FLOOR_H, 0.03);
            (0..=6).map(|j| { let x = w * (j as f32 / 3.0 - 1.0); (at(x, d, FLOOR_H), [d, x], 0.0) }).collect()
        })
        .collect();
    m.grid(&FLOOR, &rows, false, false);
    m.rbox(&FRAME, at(0.0, 0.72, FLOOR_H - 0.03), Vec3::new(wall_x(0.72, FLOOR_H, 0.05), 0.03, 0.012), 0.006, Quat::IDENTITY);
    // the battery's and the radios' box in the nose
    // (the webs either side of the nose's middle, seen through the chin bubbles, with their lightening holes)
    let keel = |x: f32, d: f32| { let s = inner(d, 0.034); s.mid - (s.mid - s.bot) * (1.0 - (x / s.w).min(1.0).powf(s.nb)).max(0.0).powf(1.0 / s.nb) };
    const WEB_X: f32 = 0.225;
    let v = |d: f32, h: f32| Vec2::new(super::bz(d), super::by(h));
    let mut edge: Vec<Vec2> = (0..=16).map(|i| { let d = 0.13 + 0.585 * i as f32 / 16.0; v(d, keel(WEB_X, d)) }).collect();
    edge.extend((0..=16).rev().map(|i| { let d = 0.13 + 0.585 * i as f32 / 16.0; v(d, ceiling(WEB_X, d, 0.05).min(1.225)) }));
    let holes = [(0.270f32, 0.930f32, 0.050f32), (0.400, 0.930, 0.052), (0.535, 0.930, 0.052), (0.655, 0.930, 0.036), (0.420, 0.760, 0.034), (0.520, 0.745, 0.036), (0.620, 0.735, 0.036)];
    let cut: Vec<Vec<Vec2>> = holes.iter().map(|&(d, h, r)| (0..24).map(|i| { let a = i as f32 / 24.0 * TAU; v(d + r * a.cos(), h + r * a.sin()) }).collect()).collect();
    for sx in [-1.0f32, 1.0] {
        m.slab(&WEBS, &edge, &cut, Vec3::X * (sx * WEB_X + 0.0015), Vec3::NEG_Z * -1.0, Vec3::Y, 0.003);
        for &(d, h, r) in &holes {
            m.lathe(&WEBS, at(sx * WEB_X, d, h), Vec3::X, &[[r - 0.001, -0.003], [r + 0.006, -0.0035], [r + 0.006, 0.0035], [r - 0.001, 0.003]], 24, true);
        }
    }
    // the panel's shock mounts on the webs' top edges
    for sx in [-1.0f32, 1.0] {
        m.rbox(&RUBBER, at(sx * WEB_X, 0.680, 1.2305), Vec3::new(0.014, 0.0075, 0.028), 0.003, Quat::IDENTITY);
    }
    m.rbox(&WEBS, at(0.0, 0.48, 0.815), Vec3::new(WEB_X, 0.004, 0.20), 0.002, Quat::IDENTITY);
    m.rbox(&FRAME, at(0.0, 0.47, 0.955), Vec3::new(0.135, 0.137, 0.150), 0.012, Quat::IDENTITY);
    // the deck behind the panel, under the screens' foot
    m.patch(&HOOD, 10, 16, true, |u, v| {
        let d = 0.24 + (0.79 - 0.24) * u;
        let w = wall_x(d, 1.44, 0.035).min(0.40);
        let x = w * (v * 2.0 - 1.0);
        // (over the instruments' cases, up to the glareshield's top)
        // (`arch` in `panel`)
        let arch = 1.405 + (402.0 - 212.0 - 88.0 * ((x / 0.0011 + 10.0) / 460.0).abs().powf(2.1)) * 0.0011 * 0.99 - 0.014;
        // (falling away ahead, out of the pilot's sight over the glareshield)
        let h = if d > 0.40 { 1.36 + (arch - 1.36) * (d - 0.40) / 0.39 } else { 1.36 - 0.75 * (0.40 - d) };
        let h = h.min(ceiling(x, d, 0.05));
        (at(x, d, h), [d, x], 0.0)
    });
    // the tie-down fittings along the cabin floor
    for d in [2.15f32, 2.65, 3.15] {
        for x in [-0.90f32, -0.45, 0.0, 0.45, 0.90] {
            let c = at(x, d, FLOOR_H + 0.0015);
            m.lathe(&TUBE, c, Vec3::Y, &[[0.030, 0.0], [0.030, 0.002], [0.022, 0.0025], [0.020, 0.0006], [0.0, 0.0006]], 20, false);
            m.lathe(&TUBE, c + Vec3::Y * 0.003, Vec3::Y, &[[0.012, 0.0], [0.016, 0.002], [0.012, 0.004]], 14, true);
        }
    }
    b.fixed("cabin floor", G_FUSE, m);
}

/// The troop compartment: the transmission's housing in the middle of its aft
/// end under quilted blankets, the canvas and tube seats (four facing
/// forward ahead of it, two facing out either side), the bulkhead.
fn cabin(b: &mut Builder) {
    let mut m = Mesh::default();
    // the housing round the transmission and the bulkhead, each panel of blanket held by studs
    m.rbox(&BLANKET, at(0.0, 3.95, 1.56), Vec3::new(0.46, 0.69, 0.50), 0.04, Quat::IDENTITY);
    for (x, d, n) in [(0.0f32, 3.45f32, Vec3::NEG_Z), (0.46, 3.95, Vec3::X), (-0.46, 3.95, Vec3::NEG_X)] {
        for i in 0..5 {
            for j in 0..4 {
                let o = (i as f32 / 4.0 - 0.5) * if n.z != 0.0 { 0.80 } else { 0.88 };
                let h = 1.02 + 0.36 * j as f32;
                let p = if n.z != 0.0 { at(o, d - 0.002, h) } else { at(x, d + o, h) };
                m.lathe(&BUCKLE, p, n, &[[0.010, 0.0], [0.009, 0.004], [0.0, 0.006]], 10, true);
            }
        }
    }
    let s = inner(4.50, 0.04);
    let ring: Vec<Vec3> = (0..72).map(|i| { let a = i as f32 / 36.0 * PI; let (t, sx) = if a > PI { (TAU - a, -1.0) } else { (a, 1.0) }; let q = exterior::sec_pt(&s, t); at(q.x * sx, 4.50, q.y) }).collect();
    m.fan(&BLANKET, at(0.0, 4.50, s.mid), &ring, Vec3::NEG_Z);
    // the seats: a tube frame, the canvas pan and back, the lap belts
    let mut seat = |c: Vec3, facing: Vec3, n: usize| {
        let side = Vec3::Y.cross(facing);
        let q = Quat::from_rotation_arc(Vec3::NEG_Z, facing);
        let w = 0.25 * n as f32;
        m.rbox(&CANVAS, c + Vec3::Y * 0.42, Vec3::new(w, 0.010, 0.20), 0.008, q * Quat::from_rotation_x(0.06));
        m.rbox(&CANVAS, c - facing * 0.215 + Vec3::Y * 0.80, Vec3::new(w, 0.28, 0.008), 0.006, q * Quat::from_rotation_x(-0.10));
        for k in [-1.0f32, 1.0] {
            let e = side * (w * k);
            m.tube(&ALU, &[c + e + facing * 0.20 + Vec3::Y * 0.42, c + e - facing * 0.20 + Vec3::Y * 0.42, c + e - facing * 0.25 + Vec3::Y * 1.10], &|_| 0.0125, 10, true);
        }
        for (f, h) in [(0.20f32, 0.425f32), (-0.20, 0.425), (-0.25, 1.10)] {
            m.tube(&ALU, &[c - side * w + facing * f + Vec3::Y * h, c + side * w + facing * f + Vec3::Y * h], &|_| 0.0125, 10, true);
        }
        for k in 0..=n {
            let e = side * (w * (k as f32 / n as f32 * 2.0 - 1.0) * 0.98);
            m.tube(&ALU, &[c + e + facing * 0.19 + Vec3::Y * 0.42, c + e + facing * 0.16], &|_| 0.011, 8, true);
            m.tube(&ALU, &[c + e - facing * 0.19 + Vec3::Y * 0.42, c + e + facing * 0.10 + Vec3::Y * 0.02], &|_| 0.008, 8, true);
        }
        for k in 0..n {
            let e = side * (w * ((k as f32 + 0.5) / n as f32 * 2.0 - 1.0));
            for s in [-1.0f32, 1.0] {
                m.rbox(&WEB, c + e + side * s * 0.10 + Vec3::Y * 0.4315 - facing * 0.03, Vec3::new(0.075, 0.003, 0.022), 0.002, q * Quat::from_rotation_y(s * 0.35));
            }
            m.rbox(&BUCKLE, c + e + Vec3::Y * 0.4365 - facing * 0.005, Vec3::new(0.024, 0.005, 0.022), 0.003, q);
            // the webbing of the back
            for s in [-0.12f32, 0.12] {
                m.rbox(&WEB, c + e + side * s - facing * 0.203 + Vec3::Y * 0.80, Vec3::new(0.020, 0.28, 0.003), 0.002, q * Quat::from_rotation_x(-0.10));
            }
        }
    };
    seat(at(0.0, 3.12, FLOOR_H), Vec3::NEG_Z, 4);
    for sx in [-1.0f32, 1.0] {
        seat(at(sx * 0.80, 3.98, FLOOR_H), Vec3::X * sx, 2);
    }
    // the fire extinguisher on its bracket and the first aid kits on the door posts
    let e = at(0.36, 2.02, FLOOR_H);
    m.lathe(&mt(mat::PAINT, 0.42, 0.018, 0.012), e, Vec3::Y, &[[0.0, 0.0], [0.046, 0.0], [0.054, 0.02], [0.054, 0.30], [0.040, 0.35], [0.018, 0.37], [0.018, 0.40], [0.0, 0.40]], 22, true);
    m.tube(&BLACK, &[e + Vec3::Y * 0.39, e + Vec3::new(0.0, 0.43, 0.05), e + Vec3::new(0.0, 0.41, 0.10)], &|_| 0.008, 8, true);
    for sx in [-1.0f32, 1.0] {
        // (leaning with the post it is strapped to)
        let post = |h: f32| at(sx * (wall_x(1.86, h, 0.035) - 0.020), 1.86, h);
        let up = (post(2.035) - post(1.865)).normalize();
        let q = Quat::from_rotation_arc(Vec3::Y, up);
        let c = (post(2.035) + post(1.865)) * 0.5 + Vec3::Z * 0.030 - q * Vec3::X * (sx * 0.0745);
        m.rbox(&CANVAS, c, Vec3::new(0.035, 0.085, 0.060), 0.020, q);
        let f = Face { c: c - q * Vec3::X * (sx * 0.0355), ax: Vec3::Z * sx, ay: up };
        word(&mut m, &f, 0.0, 0.0, 0.001, 0.010, "FIRST AID");
    }
    // the two litter poles, floor to roof, each with its three bracket collars
    for sx in [-1.0f32, 1.0] {
        let x = sx * 0.78;
        let (a, z) = (at(x, 3.425, FLOOR_H), at(x, 3.425, ceiling(x, 3.425, 0.034)));
        m.tube(&ALU, &[a, z], &|_| 0.021, 16, true);
        m.lathe(&ALU, a, Vec3::Y, &[[0.042, 0.0], [0.042, 0.006], [0.026, 0.012], [0.021, 0.030]], 18, false);
        for h in [0.30f32, 0.68, 1.06] {
            m.lathe(&TUBE, a + Vec3::Y * h, Vec3::Y, &[[0.0205, 0.0], [0.027, 0.0], [0.027, 0.060], [0.0205, 0.060]], 16, false);
            m.rbox(&TUBE, a + Vec3::new(-sx * 0.030, h + 0.030, 0.0), Vec3::new(0.012, 0.024, 0.010), 0.004, Quat::IDENTITY);
        }
    }
    // the dome light over the cabin
    let c = at(0.0, 2.30, ceiling(0.0, 2.30, 0.035));
    m.lathe(&FRAME, c, Vec3::NEG_Y, &[[0.060, -0.005], [0.060, 0.012], [0.050, 0.018], [0.0, 0.018]], 24, false);
    m.disc(&mt(mat::LAMP, 0.92, 0.90, 0.84).x(lamp::DOME), c - Vec3::Y * 0.0185, Vec3::NEG_Y, Vec3::Z, 0.046, 22);
    b.fixed("cabin furnishings", G_FUSE, m);
}

/// The crew's armoured seats on their tracks: the bucket's plates, the
/// sliding shoulder panel outboard, cushions, the harness.
fn seats(b: &mut Builder) {
    let mut m = Mesh::default();
    for (x, out) in [(SEAT_X, 1.0f32), (-SEAT_X, -1.0)] {
        let back = Quat::from_rotation_x(0.14);
        m.rbox(&ARMOUR, at(x, 1.42, 1.13), Vec3::new(0.235, 0.014, 0.235), 0.010, Quat::from_rotation_x(-0.07));
        m.rbox(&CUSHION, at(x, 1.402, 1.175), Vec3::new(0.212, 0.038, 0.202), 0.030, Quat::from_rotation_x(-0.07));
        m.rbox(&ARMOUR, at(x, 1.715, 1.53), Vec3::new(0.235, 0.41, 0.014), 0.010, back);
        m.rbox(&CUSHION, at(x, 1.675, 1.50), Vec3::new(0.200, 0.33, 0.026), 0.022, back);
        // the side plates (low inboard, so that the collective clears them), the shoulder panel
        m.rbox(&ARMOUR, at(x + out * 0.235, 1.50, 1.235), Vec3::new(0.008, 0.115, 0.19), 0.006, Quat::IDENTITY);
        m.rbox(&ARMOUR, at(x - out * 0.235, 1.60, 1.185), Vec3::new(0.008, 0.070, 0.10), 0.006, Quat::IDENTITY);
        m.rbox(&ARMOUR, at(x + out * 0.262, 1.645, 1.58), Vec3::new(0.008, 0.235, 0.135), 0.006, back);
        for h in [1.46f32, 1.72] {
            let d = 1.715 + (h - 1.53) * 0.141;
            m.tube(&ALU, &[at(x + out * 0.220, d, h), at(x + out * 0.258, d, h)], &|_| 0.010, 10, true);
        }
        // the back of the bucket: its stiffening bars, the two long springs that raise it, the red tilt handles
        for h in [1.24f32, 1.50, 1.76] {
            let d = 1.731 + (h - 1.53) * 0.141;
            m.rbox(&ARMOUR, at(x, d, h), Vec3::new(0.215, 0.012, 0.006), 0.004, back);
        }
        for s in [-1.0f32, 1.0] {
            let (lo, hi) = (at(x + s * 0.145, 1.690, 1.02), at(x + s * 0.145, 1.752, 1.50));
            let coil: Vec<Vec3> = (0..=260).map(|i| { let t = i as f32 / 260.0; let a = t * TAU * 26.0; lo.lerp(hi, t) + Vec3::new(a.cos() * 0.013, 0.0, a.sin() * 0.013) }).collect();
            m.tube(&BLACK, &coil, &|_| 0.0030, 6, true);
            m.tube(&TUBE, &[lo - Vec3::Y * 0.02, hi + Vec3::Y * 0.012], &|_| 0.0105, 8, true);
            m.tube(&ALU, &[at(x - s * 0.19, 1.645, 1.02), at(x + s * 0.145, 1.690, 1.02)], &|_| 0.009, 8, true);
            m.tube(&RED, &[at(x + s * 0.205, 1.700, 1.335), at(x + s * 0.205, 1.760, 1.315), at(x + s * 0.205, 1.775, 1.275)], &|_| 0.0085, 8, true);
        }
        // the legs, the tracks, the reel at the back
        for s in [-1.0f32, 1.0] {
            m.tube(&ALU, &[at(x + s * 0.19, 1.25, FLOOR_H + 0.015), at(x + s * 0.19, 1.28, 1.12)], &|_| 0.014, 10, true);
            m.tube(&ALU, &[at(x + s * 0.19, 1.64, FLOOR_H + 0.015), at(x + s * 0.19, 1.66, 1.18), at(x + s * 0.19, 1.755, 1.80)], &|_| 0.014, 10, true);
            m.tube(&ALU, &[at(x + s * 0.19, 1.64, FLOOR_H + 0.03), at(x + s * 0.19, 1.28, 1.10)], &|_| 0.010, 8, true);
            m.rbox(&ALU, at(x + s * 0.19, 1.45, FLOOR_H + 0.008), Vec3::new(0.018, 0.008, 0.30), 0.004, Quat::IDENTITY);
            // the shoulder straps and the lap belt's halves
            m.rbox(&WEB, at(x + s * 0.080, 1.6545, 1.55), Vec3::new(0.022, 0.29, 0.003), 0.002, back);
            m.rbox(&WEB, at(x + s * 0.115, 1.405, 1.219), Vec3::new(0.100, 0.003, 0.022), 0.002, Quat::from_rotation_y(s * 0.16) * Quat::from_rotation_z(-s * 0.05));
        }
        // the collective's pivot between its two lugs on the floor (`collective`)
        for s in [-1.0f32, 1.0] {
            m.rbox(&FRAME, at(x - 0.295 + s * 0.0615, 1.80, FLOOR_H + 0.074), Vec3::new(0.006, 0.074, 0.032), 0.005, Quat::IDENTITY);
        }
        m.lathe(&ARMOUR, at(x - 0.04, 1.79, 1.86), Vec3::X, &[[0.0, 0.0], [0.032, 0.0], [0.032, 0.08], [0.0, 0.08]], 16, false);
        m.lathe(&BUCKLE, at(x, 1.392, 1.220), Vec3::Y, &[[0.030, 0.0], [0.030, 0.009], [0.024, 0.013], [0.012, 0.013], [0.010, 0.010], [0.0, 0.010]], 20, false);
    }
    b.fixed("crew seats", G_FUSE, m);
}

/// The instrument panel ([TM] figure 2-4) and the arched glareshield round it.
fn panel(b: &mut Builder) {
    use screen::*;
    let f = panel_face();
    let n = f.n();
    let mut m = Mesh::default();
    // the plate: its arched top, the notch low on the left
    let top = |x: f32| 262.0 + 78.0 * ((x - 720.0) / 400.0).powi(2) - if x < 720.0 { 22.0 * ((x - 720.0) / 390.0).powi(2) } else { 0.0 };
    let mut out: Vec<Vec2> = Vec::new();
    let mut add = |x: f32, y: f32| { let (u, v) = px(x, y); out.push(Vec2::new(u, v)); };
    for (x, y) in [(333.0f32, 540.0f32), (345.0, 568.0), (372.0, 580.0), (452.0, 580.0), (496.0, 591.0), (1088.0, 588.0), (1115.0, 578.0), (1126.0, 550.0)] {
        add(x, y);
    }
    for k in 0..=24 {
        let x = 1126.0 - (1126.0 - 333.0) * k as f32 / 24.0;
        add(x, top(x));
    }
    m.slab(&PANEL, &out, &[], f.at(0.0, 0.0, 0.0), f.ax, f.ay, 0.012);
    // the instruments' cases behind it
    f.bx(&mut m, &BLACK, 0.0, -0.042, -0.156, Vec3::new(0.385, 0.108, 0.072), 0.01);

    // ---- the copilot's side
    for (x, y, r, id) in [(383.0f32, 363.0f32, 35.0f32, ASI), (460.0, 366.0, 35.0, ADI), (540.0, 363.0, 35.0, ALT), (465.0, 447.0, 32.0, RMI), (540.0, 447.0, 35.0, VSI)] {
        instrument(&mut m, &f, x, y, r, id);
    }
    let (u, v) = px(543.0, 521.0);
    f.screen(&mut m, u, v, 0.0010, 0.062, 0.031, LIMITS);
    // ---- the engine and system instruments in the middle
    for (x, y, id) in [(664.0f32, 352.0f32, FUEL_P), (713.0, 352.0, FUEL_Q), (664.0, 399.0, ENG_OIL_P), (713.0, 399.0, ENG_OIL_T), (664.0, 447.0, XMSN_P), (713.0, 447.0, XMSN_T)] {
        instrument(&mut m, &f, x, y, 22.5, id);
    }
    for (x, y, id) in [(657.0f32, 500.0f32, LOAD_MAIN), (657.0, 548.0, LOAD_STBY)] {
        instrument(&mut m, &f, x, y, 19.0, id);
    }
    for (x, y, id) in [(717.0f32, 499.0f32, VOLTS_DC), (717.0, 552.0, VOLTS_AC)] {
        instrument(&mut m, &f, x, y, 24.0, id);
    }
    instrument(&mut m, &f, 833.0, 372.0, 33.0, TACH);
    for (x, y, id) in [(830.0f32, 438.0f32, TORQUE), (830.0, 491.0, N1), (829.0, 543.0, EGT)] {
        instrument(&mut m, &f, x, y, 24.0, id);
    }
    // ---- the pilot's side
    for (x, y, r, id) in [(912.0f32, 374.0f32, 34.0f32, ASI), (996.0, 376.0, 43.0, ADI), (1081.0, 378.0, 33.0, ALT), (994.0, 466.0, 33.0, RMI), (1081.0, 449.0, 33.0, VSI), (908.0, 540.0, 34.0, TURN), (993.0, 538.0, 33.0, CDI), (1086.0, 527.0, 30.0, CLOCK)] {
        instrument(&mut m, &f, x, y, r, id);
    }
    // ---- the lights along the top, each in its little housing
    for (x, y, hw, hh, id) in [(701.0f32, 297.0f32, 0.0175f32, 0.0095f32, MASTER), (804.0, 297.0, 0.0215, 0.0120, RPM), (896.0, 303.0, 0.0170, 0.0090, FIRE)] {
        let (u, v) = px(x, y);
        f.bx(&mut m, &BEZEL, u, v, 0.0, Vec3::new(hw + 0.004, hh + 0.004, 0.005), 0.002);
        f.screen(&mut m, u, v, 0.0102, hw, hh, id);
    }
    // (the inlet filter's light, the fuel gauge's and the fire detector's test buttons, the marker's and cargo release's lights)
    for (x, y, r, col) in [(613.0f32, 300.0f32, 0.0070f32, Vec3::new(0.30, 0.16, 0.01)), (740.0, 327.0, 0.0055, Vec3::splat(0.03)), (857.0, 301.0, 0.0065, Vec3::splat(0.03)), (1047.0, 502.0, 0.0055, Vec3::splat(0.35)), (1084.0, 567.0, 0.0050, Vec3::new(0.30, 0.16, 0.01))] {
        let (u, v) = px(x, y);
        m.lathe(&TUBE, f.at(u, v, 0.0), n, &[[r * 1.45, 0.0], [r * 1.45, 0.004], [r, 0.005]], 14, false);
        m.dome(&Mat { col, ..mt(mat::PLASTIC, 0.0, 0.0, 0.0) }, f.at(u, v, 0.004), n, r, 0.005, 12, 0.0);
    }
    for (x, y, r) in [(1045.0f32, 552.0f32, 0.010f32), (757.0, 551.0, 0.006), (1045.0, 524.0, 0.005)] {
        let (u, v) = px(x, y);
        knob(&mut m, &f, u, v, 0.0, r, x);
    }
    // the decals and the compass correction card
    let (u, v) = px(612.0, 361.0);
    f.bx(&mut m, &ALU, u, v, 0.0, Vec3::new(0.0235, 0.0350, 0.0010), 0.0008);
    f.screen(&mut m, u, v, 0.0022, 0.0205, 0.0315, CARD);
    // the panel's screws
    for (x, y) in [(350.0f32, 556.0f32), (352.0, 440.0), (425.0, 320.0), (600.0, 570.0), (600.0, 430.0), (770.0, 585.0), (880.0, 585.0), (1040.0, 585.0), (1112.0, 490.0), (760.0, 285.0), (960.0, 318.0)] {
        let (u, v) = px(x, y);
        m.screw(&SCREW_STEEL, f.at(u, v, 0.0), n, 0.0038, x);
    }

    // ---- the glareshield: the arch 9 cm aft over the panel and down its sides
    let arch: Vec<Vec2> = {
        let mut a = vec![Vec2::new(326.0, 452.0), Vec2::new(306.0, 390.0), Vec2::new(288.0, 318.0), Vec2::new(296.0, 292.0)];
        for k in 1..24 {
            let x = 296.0 + (1180.0 - 296.0) * k as f32 / 24.0;
            a.push(Vec2::new(x, 212.0 + 88.0 * ((x - 720.0) / 460.0).abs().powf(2.1)));
        }
        a.extend([Vec2::new(1184.0, 304.0), Vec2::new(1190.0, 328.0), Vec2::new(1166.0, 385.0), Vec2::new(1137.0, 442.0)]);
        a
    };
    let face = |q: Vec2, h: f32| { let (u, v) = px(q.x, q.y); f.at(u, v, h) };
    let mid = Vec2::new(730.0, 430.0);
    for (shrink, flip) in [(0.0f32, false), (6.0, true)] {
        let rows: Vec<Vec<SP>> = arch.iter().map(|&q| { let q = q + (mid - q).normalize() * shrink; (0..=4).map(|j| { let h = -0.050 + 0.135 * j as f32 / 4.0; (face(q, h), [h, q.x * 0.0011], 0.0) }).collect() }).collect();
        m.grid(&HOOD, &rows, false, flip);
    }
    let lip: Vec<Vec3> = arch.iter().map(|&q| face(q + (mid - q).normalize() * 3.0, 0.085)).collect();
    m.tube(&RUBBER, &lip, &|_| 0.0055, 10, true);
    // the ring between the arch and the panel's plate, at its back
    let back: Vec<Vec<SP>> = arch.iter().map(|&q| { let i = Vec2::new(q.x.clamp(345.0, 1115.0), q.y.max(top(q.x.clamp(345.0, 1115.0)) + 6.0)); vec![(face(q, -0.006), [0.0, 0.0], 0.0), (face(i, -0.006), [0.05, 0.0], 0.0)] }).collect();
    m.grid(&HOOD, &back, false, true);
    // the four secondary lights under its lip
    for x in [466.0f32, 692.0, 888.0, 1042.0] {
        // (its back against the arch's underside)
        let y = 212.0 + 88.0 * ((x - 720.0) / 460.0).abs().powf(2.1) + 12.0;
        let c = face(Vec2::new(x, y), 0.045);
        m.rbox(&BLACK, c, Vec3::new(0.022, 0.008, 0.013), 0.004, f.rot());
        m.lathe(&BLACK, c - Vec3::Y * 0.006 + n * 0.006, (-f.ay + n * -0.45).normalize(), &[[0.0085, -0.008], [0.0095, 0.010], [0.008, 0.011]], 12, true);
    }
    // ---- the standby compass outboard of the glareshield, on its arm
    let c = face(Vec2::new(1168.0, 448.0), 0.030);
    m.tube(&BLACK, &[face(Vec2::new(1140.0, 420.0), 0.0), c], &|_| 0.008, 8, true);
    m.rbox(&BLACK, c, Vec3::new(0.034, 0.031, 0.024), 0.010, f.rot());
    f.screen(&mut m, (1168.0 - 730.0) * 0.0011, (402.0 - 448.0) * 0.0011, 0.0546, 0.0255, 0.0165, COMPASS);
    b.fixed("instrument panel", G_FUSE, m);
}

/// The pedestal's sloping face between the crew, from under the panel aft.
const PED: [[f32; 2]; 2] = [[0.885, 1.185], [1.600, 1.045]];
fn pedestal_face() -> Face {
    let (a, z) = (at(0.0, PED[0][0], PED[0][1]), at(0.0, PED[1][0], PED[1][1]));
    Face { c: (a + z) * 0.5, ax: Vec3::X, ay: (a - z).normalize() }
}

fn pedestal(b: &mut Builder) {
    let f = pedestal_face();
    let half = (at(0.0, PED[0][0], PED[0][1]) - at(0.0, PED[1][0], PED[1][1])).length() * 0.5;
    let mut m = Mesh::default();
    let side = [Vec2::new(PED[0][0], PED[0][1]), Vec2::new(PED[1][0], PED[1][1]), Vec2::new(PED[1][0] + 0.02, FLOOR_H), Vec2::new(PED[0][0] - 0.04, FLOOR_H), Vec2::new(PED[0][0] - 0.04, PED[0][1])];
    let pts = side.map(|q| Vec2::new(super::bz(q.x), super::by(q.y)));
    m.slab(&PANEL, &pts, &[], Vec3::new(-0.155, 0.0, 0.0), Vec3::Z, Vec3::Y, 0.31);
    // the map case at its aft end
    m.rbox(&PANEL, at(0.0, 1.70, 0.975), Vec3::new(0.145, 0.095, 0.085), 0.010, Quat::IDENTITY);
    let mc = Face { c: at(0.0, 1.70, 1.0705), ax: Vec3::X, ay: Vec3::NEG_Z };
    word(&mut m, &mc, 0.0, 0.0, 0.0, 0.011, "MAP CASE");
    // ---- the two columns of panels: (column, top, bottom) down the face, each with its four fasteners
    const W: f32 = 0.0735;
    let plate = |m: &mut Mesh, col: f32, v1: f32, v0: f32| {
        let (u, v) = (col * 0.0755, 0.5 * (v0 + v1));
        f.bx(m, &SUB, u, v, 0.0, Vec3::new(W, 0.5 * (v1 - v0) - 0.0012, 0.0018), 0.0015);
        for a in [-1.0f32, 1.0] {
            for vv in [v1 - 0.011, v0 + 0.011] {
                dzus(m, &f, u + a * (W - 0.0075), vv, 0.0036);
            }
        }
        Face { c: f.at(u, v, 0.0037), ..f }
    };
    let top = half - 0.004;
    // the right column: miscellaneous, caution, engine, the UHF set, the ICS
    let misc = plate(&mut m, 1.0, top, top - 0.068);
    let caut = plate(&mut m, 1.0, top - 0.070, top - 0.170);
    let eng = plate(&mut m, 1.0, top - 0.172, top - 0.270);
    let uhf = plate(&mut m, 1.0, top - 0.272, top - 0.372);
    let ics1 = plate(&mut m, 1.0, top - 0.374, top - 0.450);
    let blank = plate(&mut m, 1.0, top - 0.452, top - 0.585);
    // the left: the VHF navigation set, the FM set, the ADF, the transponder, the copilot's ICS
    let nav = plate(&mut m, -1.0, top, top - 0.080);
    let fm = plate(&mut m, -1.0, top - 0.082, top - 0.162);
    let adf = plate(&mut m, -1.0, top - 0.164, top - 0.264);
    let iff = plate(&mut m, -1.0, top - 0.266, top - 0.386);
    let ics2 = plate(&mut m, -1.0, top - 0.388, top - 0.464);
    let _ = plate(&mut m, -1.0, top - 0.466, top - 0.585);
    let _ = blank;

    // CHIP DET, FORCE TRIM and HYD CONT ([TM] figure 2-6)
    word(&mut m, &misc, -0.044, 0.024, 0.0, 0.0050, "CHIP DET");
    knob(&mut m, &misc, -0.044, 0.0, 0.0, 0.0105, 1.57);
    word(&mut m, &misc, -0.044, -0.023, 0.0, 0.0042, "TAIL ROTOR");
    word(&mut m, &misc, 0.002, 0.026, 0.0, 0.0050, "FORCE TRIM");
    word(&mut m, &misc, 0.044, 0.026, 0.0, 0.0050, "HYD");
    for u in [0.002f32, 0.044] {
        word(&mut m, &misc, u, 0.0175, 0.0, 0.0042, "ON");
        word(&mut m, &misc, u, -0.021, 0.0, 0.0042, "OFF");
    }
    fixed_toggle(&mut m, &misc, 0.044, 0.0, 0.0, true);
    // the caution panel: its lights in two columns, BRT/DIM and TEST/RESET beside them
    caut.screen(&mut m, 0.012, 0.0, 0.0004, 0.050, 0.044, screen::CAUTION);
    word(&mut m, &caut, -0.056, 0.030, 0.0, 0.0042, "BRT");
    fixed_toggle(&mut m, &caut, -0.056, 0.018, 0.0, true);
    word(&mut m, &caut, -0.056, 0.004, 0.0, 0.0042, "DIM");
    word(&mut m, &caut, -0.056, -0.010, 0.0, 0.0042, "RESET");
    fixed_toggle(&mut m, &caut, -0.056, -0.022, 0.0, true);
    word(&mut m, &caut, -0.056, -0.036, 0.0, 0.0042, "TEST");
    // the engine panel
    word(&mut m, &eng, 0.0, 0.0435, 0.0, 0.0045, "ENGINE");
    for (u, v, above, up, down) in [
        (-0.044f32, 0.020f32, "LOW RPM", "AUDIO", "OFF"), (0.008, 0.020, "FUEL", "MAIN", "OFF"), (0.044, 0.020, "FUEL", "START", "OFF"),
        (-0.044, -0.026, "LEFT", "ON", "OFF"), (-0.018, -0.026, "RIGHT", "ON", "OFF"), (0.012, -0.026, "DE-ICE", "ON", "OFF"), (0.047, -0.026, "GOV", "AUTO", "EMER"),
    ] {
        word(&mut m, &eng, u, v + 0.0175, 0.0, 0.0038, above);
        word(&mut m, &eng, u, v + 0.0115, 0.0, 0.0036, up);
        word(&mut m, &eng, u, v - 0.0125, 0.0, 0.0036, down);
    }
    fixed_toggle(&mut m, &eng, -0.044, 0.020, 0.0, true);
    fixed_toggle(&mut m, &eng, 0.044, 0.020, 0.0, true);
    fixed_toggle(&mut m, &eng, -0.044, -0.026, 0.0, false);
    fixed_toggle(&mut m, &eng, -0.018, -0.026, 0.0, false);
    fixed_toggle(&mut m, &eng, 0.047, -0.026, 0.0, true);
    // the radios: their windows, knobs, names
    for (r, name, window, knobs) in [
        (&nav, "VHF NAV", true, [[-0.040f32, -0.018f32, 0.012f32], [0.040, -0.018, 0.012], [0.0, -0.022, 0.008]]),
        (&fm, "FM COMM", false, [[-0.040, -0.014, 0.013], [0.040, -0.014, 0.013], [0.0, 0.012, 0.009]]),
        (&adf, "ADF", true, [[-0.040, -0.026, 0.013], [0.040, -0.026, 0.013], [0.0, -0.026, 0.010]]),
        (&uhf, "UHF COMM", false, [[-0.044, -0.022, 0.012], [0.044, -0.022, 0.012], [0.0, 0.014, 0.011]]),
        (&iff, "IFF", false, [[-0.040, 0.026, 0.014], [0.040, 0.026, 0.012], [0.0, -0.036, 0.010]]),
    ] {
        word(&mut m, r, 0.0, if matches!(name, "ADF" | "UHF COMM") { 0.042 } else if name == "IFF" { 0.052 } else { 0.033 }, 0.0, 0.0050, name);
        if window {
            r.bx(&mut m, &BEZEL, 0.0, 0.012, 0.0, Vec3::new(0.026, 0.0095, 0.0016), 0.001);
            r.screen(&mut m, 0.0, 0.012, 0.0034, 0.023, 0.0070, screen::FREQ + if name == "ADF" { 1.0 } else { 0.0 });
        }
        for (k, [u, v, rr]) in knobs.into_iter().enumerate() {
            knob(&mut m, r, u, v, 0.0, rr, k as f32 * 1.7 - 1.0);
        }
        word(&mut m, r, knobs[0][0], knobs[0][1] - knobs[0][2] - 0.0050, 0.0, 0.0036, "VOL");
        word(&mut m, r, knobs[1][0], knobs[1][1] - knobs[1][2] - 0.0050, 0.0, 0.0036, "SQ");
    }
    for (u, v) in [(-0.026f32, -0.008f32), (-0.009, -0.008), (0.009, -0.008), (0.026, -0.008)] {
        iff.bx(&mut m, &KNOB, u, v, 0.0, Vec3::new(0.0055, 0.0085, 0.003), 0.002);
    }
    // the two interphone panels: six monitor switches over the transmitter selector
    for r in [&ics1, &ics2] {
        word(&mut m, r, -0.050, -0.020, 0.0, 0.0050, "ICS");
        for k in 0..6 {
            fixed_toggle(&mut m, r, -0.045 + 0.018 * k as f32, 0.021, 0.0, k % 3 != 2);
        }
        knob(&mut m, r, 0.0, -0.012, 0.0, 0.0155, 0.5);
        word(&mut m, r, 0.048, -0.020, 0.0, 0.0042, "XMIT");
    }
    b.fixed("pedestal", G_FUSE, m);

    // (a pedestal switch is ON when thrown up the face)
    let up = |i: Input| Drive::new(i, -0.8).offset(0.4);
    toggle(b, "main fuel switch", &eng, 0.008, 0.020, up(Input::Switch(bits::PUMP_1)), "main_fuel", false);
    toggle(b, "de-ice switch", &eng, 0.012, -0.026, up(Input::Rotor(17)), "anti_ice", false);
    toggle(b, "force trim switch", &misc, 0.002, 0.0, up(Input::Rotor(15)), "sas", false);
}

/// The overhead console ([TM] figure 2-5, sheet 3): the switch panels ahead, the breakers aft.
fn overhead(b: &mut Builder) {
    const H: f32 = 2.205;
    // (the drawing's pixels: 0.517 mm each; its top is aft)
    let f = Face { c: at(0.0, 1.67, H), ax: Vec3::X, ay: Vec3::Z };
    let q = |x: f32, y: f32| ((x - 628.0) * 0.000517, -(y - 348.0) * 0.000517);
    let mut m = Mesh::default();
    // (its housing: deep enough to meet the roof's lining, which comes down to its front edge)
    let (d0, d1) = (1.126f32, 2.130f32);
    let top = |d: f32| ceiling(0.213, d, 0.032).clamp(H + 0.002, H + 0.075);
    let rows: Vec<Vec<SP>> = (0..=40)
        .map(|i| {
            let d = d0 + (d1 - d0) * i as f32 / 40.0;
            let t = top(d);
            let r = 0.006f32.min((t - H) * 0.45);
            [(-0.213f32, t), (-0.213, H + r), (-0.213 + r, H), (0.213 - r, H), (0.213, H + r), (0.213, t), (-0.213, t)].map(|(x, h)| (at(x, d, h), [x, d], 0.0)).to_vec()
        })
        .collect();
    // (side by side, so that each face is flat)
    for j in 0..6 {
        let strip: Vec<Vec<SP>> = rows.iter().map(|r| r[j..j + 2].to_vec()).collect();
        m.grid(&PANEL, &strip, false, true);
    }
    for (d, n) in [(d0, Vec3::NEG_Z), (d1, Vec3::Z)] {
        let t = top(d);
        m.fan(&PANEL, at(0.0, d, 0.5 * (H + t)), &[at(-0.213, d, H), at(0.213, d, H), at(0.213, d, t), at(-0.213, d, t)], n);
    }
    // the switch panels' plates
    for (x0, y0, x1, y1) in [(243.0f32, 375.0f32, 588.0f32, 540.0f32), (243.0, 545.0, 584.0, 684.0), (240.0, 690.0, 580.0, 848.0), (240.0, 854.0, 578.0, 1040.0), (237.0, 1045.0, 574.0, 1220.0), (234.0, 1226.0, 570.0, 1388.0), (664.0, 375.0, 1012.0, 858.0), (658.0, 874.0, 1006.0, 1032.0), (655.0, 1038.0, 1000.0, 1290.0), (652.0, 1296.0, 996.0, 1388.0)] {
        let ((a, v1), (c, v0)) = (q(x0, y0), q(x1, y1));
        f.bx(&mut m, &SUB, 0.5 * (a + c), 0.5 * (v0 + v1), 0.0, Vec3::new(0.5 * (c - a), 0.5 * (v1 - v0), 0.0014), 0.001);
        for (x, y) in [(x0 + 16.0, y0 + 26.0), (x1 - 16.0, y0 + 26.0), (x0 + 16.0, y1 - 26.0), (x1 - 16.0, y1 - 26.0)] {
            let (u, v) = q(x, y);
            dzus(&mut m, &f, u, v, 0.0028);
        }
    }
    let p = Face { c: f.at(0.0, 0.0, 0.0030), ..f };
    for (x, y, gh, t) in [
        (332.0f32, 402.0f32, 0.0052f32, "DOME LT"), (332.0, 424.0, 0.0042, "WHITE"), (332.0, 512.0, 0.0042, "GREEN"), (487.0, 407.0, 0.0052, "PITOT HTR"), (487.0, 430.0, 0.0042, "OFF"), (487.0, 505.0, 0.0042, "ON"),
        (412.0, 558.0, 0.0052, "POSITION"), (316.0, 588.0, 0.0040, "STEADY"), (316.0, 645.0, 0.0040, "FLASH"), (416.0, 580.0, 0.0040, "OFF"), (416.0, 648.0, 0.0040, "BRIGHT"), (514.0, 558.0, 0.0052, "ANTI COLL"), (516.0, 580.0, 0.0040, "OFF"), (516.0, 648.0, 0.0040, "ON"),
        (402.0, 706.0, 0.0052, "WIPERS"), (288.0, 735.0, 0.0040, "PILOT"), (288.0, 800.0, 0.0040, "COPILOT"), (527.0, 702.0, 0.0045, "CARGO REL"), (530.0, 728.0, 0.0040, "OFF"), (530.0, 798.0, 0.0040, "ARM"),
        (340.0, 868.0, 0.0052, "BLEED AIR"), (488.0, 868.0, 0.0052, "AFT OUTLET"), (405.0, 1026.0, 0.0045, "CABIN HEATING"),
        (762.0, 412.0, 0.0052, "CONSOLE"), (908.0, 412.0, 0.0052, "PED"), (766.0, 549.0, 0.0052, "SEC"), (904.0, 556.0, 0.0052, "ENG"), (765.0, 696.0, 0.0052, "COPILOT"), (902.0, 694.0, 0.0052, "PILOT"),
        (752.0, 890.0, 0.0052, "AC POWER"), (924.0, 889.0, 0.0052, "INVTR"), (920.0, 914.0, 0.0040, "OFF"), (920.0, 994.0, 0.0040, "ON"),
        (725.0, 1049.0, 0.0052, "MAIN GEN"), (775.0, 1090.0, 0.0040, "OFF"), (772.0, 1162.0, 0.0040, "ON"), (904.0, 1046.0, 0.0052, "VM"), (742.0, 1207.0, 0.0052, "BAT"), (750.0, 1278.0, 0.0040, "ON"),
        (815.0, 1186.0, 0.0045, "STBY GEN"), (812.0, 1207.0, 0.0040, "OFF"), (812.0, 1278.0, 0.0040, "ON"), (936.0, 1190.0, 0.0045, "NON-ESS BUS"), (932.0, 1278.0, 0.0040, "NORMAL ON"),
    ] {
        let (u, v) = q(x, y);
        word(&mut m, &p, u, v, 0.0, gh, t);
    }
    // the knobs: the instrument lights' (the pilot's is a piece of its own), the meters', the heater's, the wipers'
    for (x, y, r, t) in [(764.0f32, 480.0f32, 0.0125f32, 0.4f32), (908.0, 480.0, 0.0125, 0.3), (762.0, 622.0, 0.0125, 0.0), (906.0, 622.0, 0.0125, 0.5), (760.0, 763.0, 0.0125, 0.2), (752.0, 951.0, 0.0150, 0.0), (906.0, 1117.0, 0.0150, 0.9), (402.0, 778.0, 0.0150, 2.6), (341.0, 936.0, 0.0125, 1.57), (484.0, 936.0, 0.0125, 1.57)] {
        let (u, v) = q(x, y);
        knob(&mut m, &p, u, v, 0.0, r, t);
    }
    for (x, y, on) in [(313.0f32, 616.0f32, true), (287.0, 766.0, true), (530.0, 762.0, true), (932.0, 1242.0, false)] {
        let (u, v) = q(x, y);
        fixed_toggle(&mut m, &p, u, v, 0.0, on);
    }
    // the breakers: eight rows either side of the middle, some places blanked ([TM] figure 2-5, sheet 1)
    for side in [-1.0f32, 1.0] {
        for r in 0..8 {
            for i in 0..8 {
                if (r == 7 && i > 5) || (r == 0 && i < 1) || (side > 0.0 && r == 6 && (2..6).contains(&i)) {
                    continue;
                }
                let (u, v) = (side * (0.026 + 0.0225 * i as f32), 0.045 + 0.050 * r as f32);
                let c = f.at(u, v, 0.0);
                let n = f.n();
                m.lathe(&TUBE, c, n, &[[0.0068, 0.0], [0.0068, 0.0020], [0.0055, 0.0024]], 8, false);
                m.lathe(&BLACK, c, n, &[[0.0050, 0.0], [0.0050, 0.0075], [0.0038, 0.0085], [0.0, 0.0085]], 10, false);
                m.disc(&mt(mat::PAINT, 0.55, 0.55, 0.52), c + n * 0.0087, n, f.ay, 0.0024, 8);
            }
        }
    }
    // the cockpit (map) lights on their coiled cords, either side
    for sx in [-1.0f32, 1.0] {
        let c = at(sx * 0.30, 1.72, 2.155);
        m.tube(&BLACK, &[c + Vec3::Z * 0.05, c - Vec3::Z * 0.045], &|_| 0.021, 14, true);
        m.lathe(&mt(mat::PLASTIC, 0.10, 0.006, 0.005), c - Vec3::Z * 0.045, Vec3::NEG_Z, &[[0.021, 0.0], [0.023, 0.006], [0.017, 0.008], [0.0, 0.008]], 14, false);
        // its bracket on the console's side, the coiled cord hanging from its back to the console
        m.tube(&TUBE, &[at(sx * 0.208, 1.72, 2.224), at(sx * 0.300, 1.72, 2.224), c], &|_| 0.0065, 8, true);
        let (a0, a1) = (c + Vec3::Z * 0.045, at(sx * 0.207, 1.93, 2.222));
        let cord: Vec<Vec3> = (0..=220).map(|i| { let t = i as f32 / 220.0; let a = t * TAU * 18.0; let r = 0.0095 * (t * (1.0 - t) * 12.0).min(1.0); a0.lerp(a1, t) - Vec3::Y * (t * (1.0 - t) * 0.17) + Vec3::new(a.cos() * r, a.sin() * r, 0.0) }).collect();
        m.tube(&BLACK, &cord, &|_| 0.0028, 6, true);
    }
    b.fixed("overhead console", G_FUSE, m);

    // The switches that work: ON is down the drawing (toward the nose), as the H145's overhead.
    let two = |i: Input| Drive::new(i, 0.8).offset(-0.4);
    for (name, x, y, i, action) in [
        ("battery switch", 750.0f32, 1242.0f32, Input::Master, "master"),
        ("main generator switch", 727.0, 1128.0, Input::Switch(bits::GEN_1), "gen_1"),
        ("standby generator switch", 812.0, 1242.0, Input::Switch(bits::GEN_2), "gen_2"),
        ("inverter switch", 922.0, 954.0, Input::Switch(bits::PUMP_2), "inverter"),
        ("position lights switch", 417.0, 612.0, Input::Switch(bits::POS), "nav_lights"),
        ("anti-collision switch", 516.0, 612.0, Input::Switch(bits::ACOL), "strobes"),
        ("pitot heater switch", 490.0, 466.0, Input::PitotHeat, "pitot_heat"),
        ("dome light switch", 332.0, 467.0, Input::DomeLight, "dome_light"),
    ] {
        let (u, v) = q(x, y);
        toggle(b, name, &p, u, v, two(i), action, false);
    }
    let (u, v) = q(902.0, 763.0);
    let mut k = Mesh::default();
    knob(&mut k, &p, u, v, 0.0, 0.0125, 0.0);
    let c = p.at(u, v, 0.0);
    let i = b.add("instrument lights knob", G_FUSE, k, Anim::hinge(Drive::new(Input::PanelLights, -2.2).offset(1.3)), c, p.n(), None);
    b.pieces[i].hotspot = Some(Hotspot::click(p.n() * 0.010, 0.013, "panel_lights"));
}

/// A cyclic: the tall bent tube from the floor, its grip with the force trim
/// button, the radio trigger and the cargo release ([TM] figure 2-5, sheet 2).
fn cyclic(b: &mut Builder, x: f32, pilot: bool) {
    let base = at(x, 1.02, FLOOR_H + 0.03);
    let k0 = b.add(if pilot { "cyclic pitch" } else { "copilot cyclic pitch" }, G_FUSE, Mesh::default(), Anim::hinge(Drive::new(Input::Rotor(1), 0.19)), base, Vec3::X, None);
    let mut m = Mesh::default();
    m.lathe(&RUBBER, base - Vec3::Y * 0.03, Vec3::Y, &[[0.075, 0.0], [0.066, 0.02], [0.070, 0.03], [0.055, 0.05], [0.058, 0.06], [0.040, 0.085], [0.024, 0.11], [0.0, 0.11]], 22, true);
    // the friction collar
    m.lathe(&KNOB, base + Vec3::Y * 0.11, Vec3::Y, &[[0.0160, 0.0], [0.034, 0.006], [0.030, 0.014], [0.034, 0.022], [0.0160, 0.028]], 14, true);
    let top = base + Vec3::new(0.0, 0.375, -0.02);
    m.tube(&SUB, &[base, base + Vec3::Y * 0.21, base + Vec3::new(0.0, 0.32, -0.015), top, top + Vec3::new(0.0, 0.028, 0.030), top + Vec3::new(0.0, 0.022, 0.070), top + Vec3::new(0.0, 0.030, 0.092)], &|_| 0.0165, 16, true);
    // the grip, raked forward
    let g0 = top + Vec3::new(0.0, 0.035, 0.092);
    let ax = Vec3::new(0.0, 0.97, -0.24).normalize();
    let fwd = Vec3::new(0.0, 0.24, 0.97).normalize() * -1.0;
    m.lathe(&BLACK, g0, ax, &[[0.0, 0.0], [0.034, 0.0], [0.036, 0.006], [0.022, 0.014], [0.0205, 0.04], [0.0225, 0.075], [0.0195, 0.105], [0.023, 0.125], [0.027, 0.145], [0.025, 0.160], [0.0, 0.163]], 20, true);
    let head = g0 + ax * 0.162;
    m.rbox(&BLACK, g0 + ax * 0.140 + fwd * 0.010, Vec3::new(0.022, 0.022, 0.026), 0.012, Quat::from_rotation_arc(Vec3::Y, ax));
    // the trigger, the cargo release low on the left, the hoist's switch
    m.rbox(&mt(mat::SATIN, 0.05, 0.05, 0.05), g0 + ax * 0.112 + fwd * 0.028, Vec3::new(0.006, 0.014, 0.006), 0.004, Quat::from_rotation_arc(Vec3::Y, ax));
    m.lathe(&RED, g0 + ax * 0.045 - Vec3::X * 0.021, Vec3::NEG_X, &[[0.0065, 0.0], [0.0065, 0.004], [0.0, 0.005]], 10, false);
    let hat = head + fwd * 0.012 + ax * 0.002;
    let ftr = head - Vec3::X * 0.014 - fwd * 0.008;
    m.lathe(&KNOB, hat, ax, &[[0.0075, -0.004], [0.0075, 0.003], [0.0040, 0.006], [0.0045, 0.009], [0.0, 0.010]], 12, false);
    m.lathe(&mt(mat::PLASTIC, 0.35, 0.02, 0.015), ftr, ax, &[[0.0060, -0.004], [0.0060, 0.004], [0.0, 0.005]], 12, false);
    let k = b.add(if pilot { "stick" } else { "copilot stick" }, G_FUSE, m, Anim::hinge(Drive::new(Input::Rotor(2), 0.15)), base, Vec3::NEG_Z, Some(k0));
    if pilot {
        b.pieces[k].hotspot = Some(Hotspot::wheel(hat + ax * 0.006 - base, 0.0090, "trim_up", "trim_down"));
        let rel = b.add("cyclic force trim button", G_FUSE, Mesh::default(), Anim::Fixed, ftr, Vec3::X, Some(k));
        b.pieces[rel].hotspot = Some(Hotspot::hold(ax * 0.003, 0.0080, "trim_release"));
        // (a roll trim on the same hat, its right side: a target of its own)
        let roll = b.add("cyclic roll trim", G_FUSE, Mesh::default(), Anim::Fixed, head + Vec3::X * 0.0165 - fwd * 0.006, Vec3::X, Some(k));
        let mut h = Mesh::default();
        h.lathe(&KNOB, head + Vec3::X * 0.0165 - fwd * 0.006, ax, &[[0.0055, -0.006], [0.0055, 0.003], [0.0, 0.0045]], 10, false);
        b.pieces[roll].mesh = h;
        b.pieces[roll].hotspot = Some(Hotspot::wheel(ax * 0.002, 0.0070, "trim_right", "trim_left"));
    }
}

/// A collective: the lever by the seat's left, its friction collar, the
/// twist grip (the throttle) and the switch box at its end.
fn collective(b: &mut Builder, x: f32, pilot: bool) {
    let piv = at(x, 1.80, FLOOR_H + 0.12);
    let end = at(x, 1.16, 1.215);
    let dir = (end - piv).normalize();
    let up = Vec3::X.cross(dir).normalize();
    let back = |s: f32| end - dir * s;
    let mut m = Mesh::default();
    m.tube(&FRAME, &[piv - Vec3::X * 0.055, piv + Vec3::X * 0.055], &|_| 0.026, 18, true);
    m.lathe(&RUBBER, back(0.52), dir, &[[0.046, -0.07], [0.040, -0.04], [0.042, -0.02], [0.030, 0.0], [0.0172, 0.02]], 16, true);
    m.tube(&SUB, &[piv, back(-0.010)], &|_| 0.0175, 16, true);
    // the collective's friction collar, knurled
    m.lathe(&TUBE, back(0.275), dir, &[[0.0175, 0.0], [0.0245, 0.004], [0.0245, 0.030], [0.0175, 0.034]], 22, false);
    // the switch box: LDG LT, the searchlight's switches, GOV INCR/DECR, the idle release
    let rot = Quat::from_mat3(&glam::Mat3::from_cols(Vec3::X, up, Vec3::X.cross(up)));
    let bc = end + dir * 0.035 + up * 0.012;
    m.rbox(&SUB, bc, Vec3::new(0.044, 0.026, 0.040), 0.008, rot);
    m.rbox(&SUB, bc + dir * 0.052 + up * 0.004, Vec3::new(0.033, 0.023, 0.022), 0.007, rot);
    let face = Face { c: bc + up * 0.0265, ax: Vec3::X, ay: dir };
    let ft = Face { c: bc + dir * 0.052 + up * 0.0275, ..face };
    word(&mut m, &face, -0.026, 0.026, 0.0, 0.0040, "GOV");
    word(&mut m, &face, -0.026, 0.018, 0.0, 0.0036, "INCR");
    word(&mut m, &face, -0.026, -0.016, 0.0, 0.0036, "DECR");
    fixed_toggle(&mut m, &face, -0.026, 0.001, 0.0, true);
    word(&mut m, &face, 0.004, 0.026, 0.0, 0.0038, "SEARCH");
    m.lathe(&KNOB, face.at(0.004, 0.003, 0.0), face.n(), &[[0.0115, 0.0], [0.0115, 0.003], [0.005, 0.005], [0.006, 0.013], [0.0, 0.015]], 14, false);
    word(&mut m, &face, 0.028, -0.030, 0.0, 0.0036, "IDLE REL");
    m.lathe(&TUBE, face.at(0.028, -0.014, 0.0), face.n(), &[[0.0100, 0.0], [0.0100, 0.003], [0.0065, 0.004], [0.0065, 0.008], [0.0, 0.009]], 16, false);
    word(&mut m, &ft, -0.016, 0.0150, 0.0, 0.0036, "SL");
    fixed_toggle(&mut m, &ft, -0.016, 0.0, 0.0, false);
    word(&mut m, &ft, 0.014, 0.0150, 0.0, 0.0036, "LDG LT");
    let lever = b.add(if pilot { "collective" } else { "copilot collective" }, G_FUSE, m, Anim::hinge(Drive::new(Input::Throttle, 0.24)), piv, Vec3::X, None);
    // the twist grip: rubber, with the scalloped ring at its front (est. 80° from OFF to full open)
    let mut g = Mesh::default();
    g.lathe(&RUBBER, back(0.225), dir, &[[0.0176, 0.0], [0.0225, 0.004], [0.0215, 0.08], [0.0225, 0.160], [0.0176, 0.165]], 24, true);
    for k in 0..12 {
        let a = k as f32 / 12.0 * TAU;
        let o = (Vec3::X * a.cos() + up * a.sin()) * 0.0218;
        g.tube(&RUBBER, &[back(0.215) + o, back(0.070) + o], &|_| 0.0022, 6, true);
    }
    g.lathe(&KNOB, back(0.058), dir, &[[0.018, 0.0], [0.028, 0.004], [0.028, 0.020], [0.018, 0.024]], 24, false);
    for k in 0..9 {
        let a = k as f32 / 9.0 * TAU;
        g.dome(&KNOB, back(0.046) + (Vec3::X * a.cos() + up * a.sin()) * 0.026, Vec3::X * a.cos() + up * a.sin(), 0.0075, 0.006, 10, 0.0);
    }
    // a painted index on the ring
    g.rbox(&mt(mat::PAINT, 0.6, 0.6, 0.57), back(0.046) + up * 0.0325, Vec3::new(0.0012, 0.0006, 0.007), 0.0, rot);
    let grip = b.add(if pilot { "throttle twist grip" } else { "copilot twist grip" }, G_FUSE, g, Anim::hinge(Drive::new(Input::Rotor(8), 1.4).offset(-0.7)), back(0.046), dir, Some(lever));
    // the start trigger under the box, sprung, its tab out past the box's side under the fingers
    let mut t = Mesh::default();
    let tp = end + dir * 0.004 - up * 0.014;
    let tab = tp + Vec3::X * 0.058 - up * 0.014 - dir * 0.004;
    t.tube(&SUB, &[tp + Vec3::X * 0.02, tp + Vec3::X * 0.040 - up * 0.014, tab], &|_| 0.0050, 10, true);
    t.rbox(&RED, tab, Vec3::new(0.008, 0.005, 0.011), 0.004, rot);
    let trig = b.add(if pilot { "start trigger" } else { "copilot start trigger" }, G_FUSE, t, Anim::hinge(Drive::new(Input::Rotor(16), 0.35)), tp, Vec3::X, Some(lever));
    let sw = ft.at(0.014, 0.0, 0.0);
    let mut l = Mesh::default();
    fixed_toggle(&mut l, &Face { c: sw, ..ft }, 0.0, 0.0, 0.0, false);
    if pilot {
        b.pieces[lever].hotspot = Some(Hotspot::wheel(back(0.150) + up * 0.008 - piv, 0.030, "throttle_up", "throttle_down"));
        b.pieces[grip].hotspot = Some(Hotspot::wheel(up * 0.012, 0.024, "eng1_up", "eng1_down"));
        b.pieces[trig].hotspot = Some(Hotspot::hold(tab - tp, 0.013, "starter"));
        let mut s = Mesh::default();
        let n = ft.n();
        s.lathe(&mt(mat::STEEL, 0.5, 0.5, 0.5), sw, n, &[[0.0072, 0.0], [0.0072, 0.0025], [0.0, 0.0028]], 6, false);
        s.tube(&TUBE, &[sw, sw + n * 0.021], &|t| 0.0018 + 0.0014 * t, 8, true);
        let k = b.add("landing light switch", G_FUSE, s, Anim::hinge(Drive::new(Input::LandingLights, -0.8).offset(0.4)), sw, Vec3::X, Some(lever));
        b.pieces[k].hotspot = Some(Hotspot::click(n * 0.020, 0.011, "landing_lights"));
    } else {
        b.add("copilot landing light switch", G_FUSE, l, Anim::Fixed, sw, Vec3::X, Some(lever));
    }
}

/// The pedals on their adjustable arms ahead of the seat (+1 right: the right one forward).
fn pedals(b: &mut Builder, x: f32) {
    for (sx, sign) in [(-1.0f32, 1.0f32), (1.0, -1.0)] {
        let c = at(x + sx * 0.115, 0.745, 1.055);
        let tilt = Quat::from_rotation_x(-0.30);
        let mut m = Mesh::default();
        m.rbox(&ALU, c, Vec3::new(0.050, 0.062, 0.006), 0.006, tilt);
        for i in 0..5 {
            m.rbox(&BLACK, c + tilt * Vec3::new(0.0, -0.044 + 0.022 * i as f32, 0.008), Vec3::new(0.044, 0.005, 0.003), 0.002, tilt);
        }
        m.tube(&ALU, &[c + tilt * Vec3::new(0.0, -0.045, -0.008), at(x + sx * 0.115, 0.80, 0.95), at(x + sx * 0.085, 0.86, FLOOR_H + 0.02)], &|_| 0.012, 10, true);
        b.add("pedal", G_FUSE, m, Anim::slide(Drive::new(Input::Rotor(3), 0.06 * sign), Vec3::Z), c, Vec3::X, None);
    }
    let mut t = Mesh::default();
    t.rbox(&FRAME, at(x, 0.86, FLOOR_H + 0.014), Vec3::new(0.14, 0.014, 0.085), 0.006, Quat::IDENTITY);
    knob(&mut t, &Face { c: at(x, 0.95, FLOOR_H + 0.028), ax: Vec3::X, ay: Vec3::NEG_Z }, 0.0, 0.0, 0.0, 0.020, 0.3);
    b.fixed("pedal tracks", G_FUSE, t);
}

/// Does a look from the eye along `d` see the cabin rather than out of a window?
pub fn sees_inside(_: Vec3, d: Vec3) -> bool {
    d.y < -0.50 || d.z > 0.25 || (d.y > 0.55 && d.x < -0.2)
}

// ---------------------------------------------------------------- the instruments' data

/// The caution panel's bits (`CAUTIONS`' order) from the aircraft's state.
pub fn caution_bits(p: &crate::plane::Plane, psi: [f32; 2], xmsn_hot: bool) -> u32 {
    use crate::plane::heli::Phase;
    let Some(h) = p.heli() else { return 0 };
    if !p.sys.powered() {
        return 0;
    }
    let on = |b: u8| p.switches >> b & 1 != 0;
    let e = &h.engines[0];
    let mut c = 0u32;
    let mut set = |k: usize, v: bool| if v { c |= 1 << k };
    set(0, psi[0] < 25.0);
    let boost = on(bits::PUMP_1);
    set(4, !boost);
    set(5, !boost);
    set(6, p.dmg.engine < 0.5);
    set(7, p.fuel < 77.0);
    set(11, psi[1] < 30.0);
    set(12, xmsn_hot);
    set(13, h.nr(p.spec.rotor.expect("a rotorcraft")) < 0.40);
    set(15, !on(bits::PUMP_2));
    set(16, !on(bits::GEN_1) || !matches!(e.phase, Phase::Idle | Phase::Flight));
    set(3, e.health < 0.95);
    set(18, h.harm.seized);
    c
}

/// Rows 12-17 of the cockpit globals (deckuh1.wgsl's header lists them).
/// `oil_f` is the warmed-up engine oil's temperature (`gauges.rs`, deg F),
/// `clock` the local time (s).
pub fn globals(p: &crate::plane::Plane, oil_f: f32, clock: f64, data: &mut [[f32; 4]; 22]) {
    use crate::plane::heli::Phase;
    let (Some(rc), Some(h)) = (p.spec.rotor, p.heli()) else { return };
    let e = &h.engines[0];
    let on = |b: u8| p.switches >> b & 1 != 0;
    let pw = p.sys.powered();
    let nr = h.nr(rc) as f32;
    let (n1, n2) = (e.ng as f32, e.n2 as f32);
    let sound = (p.dmg.engine).clamp(0.0, 1.0);
    let (_, _, alt) = crate::geo::pos_to_lla(p.pos);
    let oat = (crate::plane::atmosphere(alt).0 - 273.15) as f32;
    // est.: the pressures follow the gas producer's and the rotor's speed
    // into their green arcs; the temperatures warm with the gauges' own lag
    // (about 70 °C in the engine, 60 in the transmission, at work).
    let oil_p = 92.0 * (n1 / 0.80).clamp(0.0, 1.0).powf(0.8) * sound;
    let xmsn_p = if h.harm.seized { 0.0 } else { 50.0 * (nr / 0.9).clamp(0.0, 1.0).powf(0.7) };
    let warm = ((oil_f - 120.0) / 70.0).clamp(0.0, 2.0);
    let work = (e.tq as f32 / 100.0).clamp(0.0, 1.5);
    let oil_t = oat + (62.0 + 10.0 * work) * warm;
    let xmsn_t = oat + (48.0 + 12.0 * work) * warm + if h.harm.seized { 80.0 } else { 0.0 };
    let running = matches!(e.phase, Phase::Idle | Phase::Flight);
    let (main, stby) = (on(bits::GEN_1) && running && pw, on(bits::GEN_2) && running && pw);
    let fuel_p = if pw && on(bits::PUMP_1) { 14.0 } else if e.lit() { 6.0 } else { 0.0 };
    let inv = pw && on(bits::PUMP_2);
    data[12] = [nr * 324.0, n2 * 66.0, n1 * 100.0, e.tot as f32];
    data[13] = [(e.tq * 0.5) as f32, if inv { (p.fuel * 2.20462) as f32 } else { 0.0 }, if inv { oil_p } else { 0.0 }, if pw { oil_t } else { -50.0 }];
    data[14] = [if inv { xmsn_p } else { 0.0 }, if pw { xmsn_t } else { -50.0 }, if inv { fuel_p } else { 0.0 }, if main { 0.35 + 0.05 * p.landing_lights as u8 as f32 } else { 0.0 }];
    let volts = if !pw { 0.0 } else if main { 27.5 } else if stby { 27.0 } else { 24.0 };
    let cautions = caution_bits(p, [oil_p, xmsn_p], xmsn_t > 110.0);
    let bit = |v: bool, b: u32| if v { b } else { 0 };
    let fire = e.fire && pw;
    // (the low and high rotor speed warning light: [TM] 300 to 310 and 329 to 339 rpm; est.: at 305 and 334)
    let rpm = pw && (nr * 324.0 < 305.0 || nr * 324.0 > 334.0 || (e.lit() && n1 < 0.55));
    let flags = bit(pw, 1) | bit(inv, 2) | bit(rpm, 4) | bit(fire, 8) | bit(cautions != 0, 16);
    data[15] = [volts, if stby && !main { 0.30 } else { 0.0 }, if inv { 115.0 } else { 0.0 }, flags as f32];
    data[16] = [cautions as f32, oat, clock as f32, 0.0];
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every engraved word and face text has its glyphs, and every `UH_`
    /// constant the shader names is defined.
    #[test]
    fn display_texts_print() {
        let all = LABELS.iter().chain(CAUTIONS.iter()).copied().chain(FACE_TEXT.iter().map(|t| t.1));
        for text in all {
            assert!(text.chars().count() <= 15, "{text}");
            for c in text.chars() {
                assert!(crate::aircraft::b747::deck::glyph(c) != 15 || c == ' ', "no glyph for {c:?} in {text}");
            }
        }
        let src = text_wgsl();
        let shader = include_str!("../../shaders/deckuh1.wgsl");
        for w in shader.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).filter(|w| w.starts_with("UH_") && w.len() > 3) {
            assert!(src.contains(&format!("const {w} ")) || shader.contains(&format!("const {w} ")), "deckuh1.wgsl uses {w}, not defined");
        }
        assert!(crate::render::OWN_DISPLAYS.contains(&19));
    }

    /// [TM] chapter 8's start, by the cockpit's own controls: nothing without
    /// the main fuel or the trigger; let go at 40 % N1, it runs on to idle.
    #[test]
    fn cold_start_by_hand() {
        use crate::plane::heli::{Phase, Switch};
        use crate::plane::{Controls, Plane};
        let mut p = Plane::spawn_ground(&super::super::SPEC, 0.6, -2.1, 0.0, 0.0, 0.0);
        p.hold = false;
        p.cold_and_dark();
        assert_eq!(p.switches, 0);
        let world = crate::plane::heli::tests::flat_world();
        let run = |p: &mut Plane, starter: bool, secs: f64| {
            let c = Controls { starter, ..Default::default() };
            for _ in 0..(secs * 100.0) as usize {
                p.step(0.01, &c, &world);
            }
        };
        p.sys.elec.master = true;
        p.heli_switch(Some(0), true);
        run(&mut p, true, 5.0);
        assert_eq!(p.heli().unwrap().engines[0].phase, Phase::Off, "no main fuel");
        p.switches |= bits::START;
        run(&mut p, false, 2.0);
        assert_eq!(p.heli().unwrap().engines[0].phase, Phase::Off, "no trigger");
        run(&mut p, true, 3.0);
        assert_eq!(p.heli().unwrap().engines[0].phase, Phase::Cranking);
        run(&mut p, false, 1.0);
        assert_eq!(p.heli().unwrap().engines[0].phase, Phase::Off, "let go too soon");
        run(&mut p, false, 8.0);
        let mut t = 0.0;
        while p.heli().unwrap().engines[0].ng < 0.40 {
            run(&mut p, true, 0.1);
            t += 0.1;
            assert!(t < 40.0, "past the starter's 40 s limit");
        }
        run(&mut p, false, 30.0);
        assert_eq!(p.heli().unwrap().engines[0].phase, Phase::Idle);
        p.heli_switch(Some(0), true);
        assert_eq!(p.heli().unwrap().engines[0].switch, Switch::Flight);
        run(&mut p, false, 40.0);
        let nr = p.heli().unwrap().nr(&super::super::flight::ROTOR);
        assert!((nr - 1.0).abs() < 0.02, "rotor at {nr}");
    }
}
