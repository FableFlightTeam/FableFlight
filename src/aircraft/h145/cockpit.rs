//! The H145 D-3's cockpit and cabin: the Helionix instrument panel with its
//! three 6 x 8 in multifunction displays and the standby instrument, the
//! glareshield, the centre pedestal (the AFCS control panel, a GPS nav/com,
//! the audio panel and the transponder), the overhead console (the engine
//! main switches, the electrical and fuel switches, the lights and the
//! rotor brake), the crew seats, the cyclic, the collective and the pedals,
//! the windscreen's pillars and centre post, the lining the windows are cut
//! in, the floor, and the cabin behind the crew with its club seating.
//!
//! # Configuration
//!
//! The single-pilot IFR utility / EMS layout with three displays ([AIN]):
//! the pilot flies from the right seat ([T]); his display (MFD 3, right) is
//! the flight and navigation display (FND: the PFD over a compass rose),
//! the centre one (MFD 2) the Vehicle Management System page (VMS: the
//! first limit indicator, NR and N2, the engines, fuel, and the crew
//! alerting messages), the left one (MFD 1) a navigation map. Four-display
//! panels exist (the dual-pilot layout); this is not one of them. The left
//! seat has no flight controls (they are removed in this configuration;
//! dual controls are an option on the real aircraft).
//!
//! # Sources
//!
//! - [T] EASA TCDS R.010 (see `mod.rs`): one pilot, in the right seat.
//! - [AIN] Aviation International News, "EASA OKs Helionix panel for Airbus
//!   Helicopters H135 twin" (28 November 2016): Helionix "features three
//!   large electronic displays, a four-axis autopilot, first limit
//!   indicator", two Garmin GTN 750 GPS nav/coms, as on the H145 and H175.
//! - [TH] Thales press release, "Airbus Helicopters selects Thales
//!   integrated electronic standby instrument" (IESI) for the H145 family.
//! - [VM] Vertical Magazine on the five-bladed H145 (see `mod.rs`): the
//!   4-axis AFCS, its upper modes and the FLI.
//! - [R] the Ground Rescue Booklet three-view (see `mod.rs`) for the pod,
//!   the doors and the glazing (segment 2's sections, `exterior.rs`).
//!
//! Photographs of the H145 cockpit could not be retrieved while this was
//! built (the image hosts refused), so the layout below is from the sources
//! above and recollection of published photographs, and every position is
//! an estimate (est.) to a few centimetres. In particular:
//! - the displays' portrait orientation, their spacing and the standby
//!   instrument between the centre and the pilot's display;
//! - the AFCS control panel at the top of the centre pedestal, its buttons
//!   (AP1, AP2, HDG, NAV, APP, ALT, V/S, IAS: a subset of the real panel's,
//!   which also has ALT.A, GTC, CRHT, GA and others);
//! - the overhead console's panels and their order (engine main switches
//!   forward, then electrical, fuel, lights, the rotor brake lever on its
//!   right side);
//! - the cyclic grip's buttons (four on a head: the trim hat, a second hat,
//!   the force trim release and the AP disengage; the real grip has more and
//!   in other places) and the collective's switch box;
//! - the pilot's eye (`EYE`): a 50th-percentile pilot on a crash-attenuating
//!   seat with its cushion 0.33 m over the floor, the floor 1.00 m over the
//!   ground (the cabin 1.28 m high under a 2.30 m roof, [Vp] in `exterior.rs`).
//!
//! # What works (mouse and keys alike, see `game/hotspots.rs`)
//!
//! Collective (wheel); the cyclic's trim hat (wheel: beep fore and aft), its
//! second hat (wheel: beep left and right), FTR (hold: force trim release),
//! AP DISC (click); ENG 1 and ENG 2 main switches (wheel: OFF, IDLE, FLT);
//! BAT, GEN 1, GEN 2, PRIME PUMP 1 and 2, POS and ACOL (the strobes), LDG
//! LT, PITOT HEAT, INT LT (the panel lights), DOME (click); the rotor brake
//! lever (click); the AFCS panel's AP1 / AP2 (the stability augmentation),
//! HDG, NAV, APP, ALT, V/S and IAS (click). A cold and dark start: BAT on,
//! (GEN 1, GEN 2, PRIME PUMP 1 and 2 on), ENG 1 and ENG 2 to IDLE, wait for
//! idle, both to FLT, the rotor brake off (it must be off before the start).
//!
//! # Simplified or decorative
//!
//! - GEN 1 / GEN 2 and the prime pumps are switches the simulator keeps
//!   (`Plane::switches`, `H145_*` bits) and the displays and the crew
//!   alerting show, but the engines start and run without them, and the
//!   electrical system is the simulator's one battery and bus.
//! - ACOL is the strobes (the legend reads STROBE: the shared legend table
//!   has no ACOL); the INT LT knob switches the panel lights on and off.
//! - Decorative: the bus tie, the transfer pumps, the other overhead
//!   switches, the circuit breakers, the displays' bezel keys and knobs, the
//!   GPS nav/com's and the audio panel's keys, the transponder (it shows a
//!   made-up 7000 ALT), the collective's switch box but its landing light.
//! - Legends use the shared legend table's nearest strings (it may not grow:
//!   see pa28/cabin.rs `label`).
//! - The GPS nav/com is generic (no maker's name or layout copied).

use super::{at, exterior};
use crate::aircraft::b747::deck::{legend_mat, rect, screen_quad, sid, style};
use crate::aircraft::Hotspot;
use crate::airframe::{mat, mt, pat, Anim, Builder, Drive, Input, Mat, Mesh, BLACK, CHROME, G_FUSE, RUBBER, SCREW_BLACK};
use glam::{Mat3, Quat, Vec2, Vec3};
use std::f32::consts::PI;

/// The pilot's eye (right seat): over the seat's middle, 1.05 m over the
/// floor, 1.80 m aft of the nose (est.: see the module notes).
pub const EYE: Vec3 = Vec3::new(0.42, 2.05 - super::CG_H, 1.80 - super::CG_D);
/// The cabin floor's height over the ground (est.).
pub const FLOOR_H: f32 = 1.00;
/// The crew seats' centres across.
pub const SEAT_X: f32 = 0.42;

/// The switches the H145 keeps in `Plane::switches` (shared rotorcraft code).
pub use crate::aircraft::rotorcraft::bits;

/// What the screens show (`mat::DISPLAY` extra); keep in step with deck145.wgsl.
pub mod screen {
    /// the pilot's flight and navigation display (MFD 3)
    pub const FND: f32 = 150.0;
    /// the Vehicle Management System page (MFD 2)
    pub const VMS: f32 = 151.0;
    /// the navigation map (MFD 1)
    pub const NAVD: f32 = 152.0;
    /// the integrated electronic standby instrument
    pub const IESI: f32 = 153.0;
    /// the GPS nav/com's screen
    pub const GPS: f32 = 154.0;
    /// the transponder's window
    pub const XPDR: f32 = 155.0;
    /// the AFCS panel's lights: 160 + k (AFCS_BUTTONS' order)
    pub const AP_LIGHT: f32 = 160.0;
}

/// The AFCS control panel's buttons, left to right: legend, the action.
pub const AFCS_BUTTONS: [(&str, &str); 8] = [("AP1", "sas"), ("AP2", "sas"), ("HDG", "ap_hdg"), ("NAV", "ap_nav"), ("APP", "ap_apr"), ("ALT", "ap_alt"), ("V/S", "ap_vs"), ("IAS", "ap_at")];

/// Text the displays print that the shared legend table lacks: name, text
/// (deck145.wgsl's `H5_*` constants, packed by `text_wgsl`).
pub const TEXT: &[(&str, &str)] = &[
    ("TQ", "TQ"), ("TOT", "TOT"), ("NR", "NR"), ("N2", "N2"), ("N1", "N1"), ("FLI", "FLI"), ("FF", "FF"), ("KGH", "KG/H"), ("KG", "KG"),
    ("OEI30", "OEI 30S"), ("OEI2", "OEI 2MIN"), ("OEIC", "OEI CONT"), ("ENG1_FAIL", "ENG 1 FAIL"), ("ENG2_FAIL", "ENG 2 FAIL"),
    ("RPM_LO", "ROTOR RPM LOW"), ("RPM_HI", "ROTOR RPM HIGH"), ("FUEL_LOW", "FUEL LOW"), ("MAST", "MAST MOMENT"), ("GEN1", "GEN 1 OFF"),
    ("GEN2", "GEN 2 OFF"), ("PUMP1", "PRIME PUMP 1"), ("PUMP2", "PRIME PUMP 2"), ("RBRK", "ROTOR BRAKE"), ("AP_OFF", "AP OFF"),
    ("BAT_DISCH", "BAT DISCH"), ("ENG1_IDLE", "ENG 1 IDLE"), ("ENG2_IDLE", "ENG 2 IDLE"), ("START", "START"), ("CRANK", "CRANK"),
    ("IDLE", "IDLE"), ("FLT", "FLT"), ("OFF", "OFF"), ("ATT", "ATT"), ("HDG", "HDG"), ("NAV", "NAV"), ("APP", "APP"), ("ALT", "ALT"),
    ("VS", "V/S"), ("IAS", "IAS"), ("GS", "GS"), ("TAS", "TAS"), ("RA", "RA"), ("QNH", "QNH"), ("ENG1", "ENG 1"), ("ENG2", "ENG 2"),
    ("FUEL", "FUEL"), ("COM", "COM"), ("XPDR", "XPDR"), ("SAS_OFF", "SAS OFF"), ("MAP", "MAP"), ("NM", "NM"), ("CAS", "CAS"), ("VMS", "VMS"),
    ("CODE", "7000"), ("COM1", "118.700"), ("COM2", "121.500"), ("STBY", "STBY"), ("ACT", "ACT"), ("LIM", "LIM"), ("BUS", "BUS"), ("V", "V"),
    ("FREE", "FREEWHEEL"), ("OEI", "OEI"), ("NAV1", "NAV 1"), ("GPS", "GPS"), ("FPM", "FPM"), ("TOP", "TOP"), ("MCP", "MCP"), ("FAIL", "FAIL"),
];

/// The display texts as WGSL constants (`const H5_<name> = vec4u(...)`, as
/// `b747::deck::packed_string` packs them; appended to the legend strings).
pub fn text_wgsl() -> String {
    let mut out = String::new();
    for (name, text) in TEXT {
        assert!(text.chars().count() <= 15, "{text} is too long");
        let p = crate::aircraft::b747::deck::packed_string(text);
        out += &format!("const H5_{name} = vec4u({}u, {}u, {}u, {}u);\n", p[0], p[1], p[2], p[3]);
    }
    out
}

// ---------------------------------------------------------------- materials

const PANEL: Mat = mt(mat::PLASTIC, 0.030, 0.031, 0.034).pat(pat::PANEL);
const PANEL_COL: Vec3 = Vec3::new(0.030, 0.031, 0.034);
const BEZEL: Mat = mt(mat::PLASTIC, 0.022, 0.022, 0.024);
const HOOD: Mat = mt(mat::FABRIC, 0.022, 0.022, 0.024);
const KEY: Mat = mt(mat::PLASTIC, 0.045, 0.045, 0.05);
const KNOB: Mat = mt(mat::PLASTIC, 0.018, 0.018, 0.02);
const LINING_DARK: Mat = mt(mat::PLASTIC, 0.085, 0.087, 0.092).pat(pat::LINING);
const LINING_CABIN: Mat = mt(mat::PLASTIC, 0.40, 0.40, 0.39).pat(pat::LINING);
const TRIM: Mat = mt(mat::PLASTIC, 0.05, 0.05, 0.053);
const FLOOR: Mat = mt(mat::PLASTIC, 0.055, 0.056, 0.06).pat(pat::NONSLIP);
const SEAT_CLOTH: Mat = mt(mat::FABRIC, 0.045, 0.047, 0.055).pat(pat::SEAT);
const SEAT_SHELL: Mat = mt(mat::PLASTIC, 0.025, 0.025, 0.027);
const CABIN_CLOTH: Mat = mt(mat::FABRIC, 0.10, 0.11, 0.13).pat(pat::SEAT);
const STRAP: Mat = mt(mat::FABRIC, 0.095, 0.097, 0.105);
const BUCKLE: Mat = mt(mat::STEEL, 0.6, 0.6, 0.62);
const SWITCH_TIP: Mat = mt(mat::STEEL, 0.75, 0.75, 0.76);
const RED: Mat = mt(mat::PLASTIC, 0.40, 0.02, 0.015);
const YELLOW: Mat = mt(mat::PAINT, 0.75, 0.55, 0.02);
/// The seats' frames and rails, the pedals: grey enamel (bare aluminium glittered at a distance).
const ALU: Mat = mt(mat::SATIN, 0.15, 0.155, 0.16);

// ---------------------------------------------------------------- helpers

/// The body-frame point `x` out, `d` aft of the nose, `h` up.
fn p(x: f32, d: f32, h: f32) -> Vec3 {
    at(x, d, h)
}

/// A flat face: its centre and the directions across and up it (the normal
/// `ax × ay` toward the one who reads it).
#[derive(Clone, Copy)]
pub(crate) struct Face {
    pub c: Vec3,
    pub ax: Vec3,
    pub ay: Vec3,
}

impl Face {
    pub fn n(&self) -> Vec3 {
        self.ax.cross(self.ay).normalize()
    }
    pub fn at(&self, u: f32, v: f32, h: f32) -> Vec3 {
        self.c + self.ax * u + self.ay * v + self.n() * h
    }
    pub fn rot(&self) -> Quat {
        Quat::from_mat3(&Mat3::from_cols(self.ax, self.ay, self.n()))
    }
    /// A box on the face (half sizes across, up and out), its back `h` out from the face.
    pub fn bx(&self, m: &mut Mesh, mm: &Mat, u: f32, v: f32, h: f32, half: Vec3, r: f32) {
        m.rbox(mm, self.at(u, v, h + half.z), half, r, self.rot());
    }
    /// A printed legend `text` (the shared legend table's) on a background of `col`, glyphs `gh` high.
    fn word(&self, m: &mut Mesh, u: f32, v: f32, h: f32, gh: f32, text: &str, col: Vec3) {
        let n = text.chars().count().max(1) as f32;
        let hw = (n * 1.45 - 0.45) * gh * 0.25 + gh * 0.3;
        rect(m, &legend_mat(style::TEXT, sid(text), col), self.at(u, v, h), self.ax, self.ay, hw, gh * 0.72);
    }
    pub fn screen(&self, m: &mut Mesh, u: f32, v: f32, h: f32, hw: f32, hh: f32, id: f32) {
        screen_quad(m, &mt(mat::DISPLAY, 0.0, 0.0, 0.0).x(id), self.at(u, v, h), self.ax, self.ay, hw, hh);
    }
}

/// The pod's inner surface: the skin's sections less `t` all round.
fn inner(d: f32, t: f32) -> exterior::Sec {
    let mut s = exterior::sec(&exterior::POD, d);
    s.w -= t;
    s.top -= t;
    s.bot += t;
    s
}

/// How far out the pod's inside is at station `d`, height `h` (inset `t`).
pub fn wall_x(d: f32, h: f32, t: f32) -> f32 {
    let s = inner(d, t);
    let (hh, n) = if h > s.mid { (s.top - s.mid, s.nt) } else { (s.mid - s.bot, s.nb) };
    let v = ((h - s.mid) / hh).abs().min(1.0);
    // (the superellipse of `exterior::sec_pt`)
    s.w * (1.0 - v.powf(n)).max(0.0).powf(1.0 / n)
}

// ---------------------------------------------------------------- the build

pub fn build(b: &mut Builder) {
    lining(b);
    pillars(b);
    floor_and_cabin(b);
    seats(b);
    panel(b);
    pedestal(b);
    overhead(b);
    cyclic(b);
    collective(b);
    pedals(b);
}

/// The lining: the pod's inside 3 cm in from the skin, the windows cut in it
/// as in the skin (pat::LINING, plane.wgsl `window_h145`): dark grey round
/// the cockpit, light grey in the cabin. Where it is on a door it goes with
/// that door. (Segment 2's skin alone showed its paint inside the glazing's frames.)
fn lining(b: &mut Builder) {
    const T: f32 = 0.03;
    let mut ds = Vec::new();
    let mut d = 0.04f32;
    while d < 6.10 {
        ds.push(d);
        d += if d < 1.0 { 0.02 } else { 0.04 };
    }
    ds.push(6.10);
    let nt = 72;
    // Rows from the keel round to the top (the inside faces in), the right half.
    let rows: Vec<Vec<crate::airframe::SP>> = ds
        .iter()
        .map(|&d| {
            let s = inner(d, T);
            (0..=nt)
                .map(|i| {
                    let u = i as f32 / nt as f32;
                    let th = PI * (1.0 - u);
                    let q = exterior::sec_pt(&s, th);
                    (at(q.x, d, q.y), [d, q.y], 0.0)
                })
                .collect()
        })
        .collect();
    let mut cockpit = Mesh::default();
    let mut cabin = Mesh::default();
    cockpit.grid(&LINING_DARK, &rows, false, false);
    cabin.grid(&LINING_CABIN, &rows, false, false);
    // Doors: 0 fixed, 1 pilot's, 2 sliding, 3 clamshell (judged where the skin is, 3 cm out).
    let door_of = |c: Vec3| {
        let o = Vec3::new(c.x + T * c.x.signum(), c.y, c.z);
        match exterior::door_at(o) {
            exterior::Door::None => 0,
            exterior::Door::Pilot => 1,
            exterior::Door::Slide => 2,
            exterior::Door::Clam => 3,
        }
    };
    let pick = |m: &Mesh, keep: &dyn Fn(Vec3) -> bool| {
        let mut out = Mesh::default();
        let mut remap = vec![u32::MAX; m.v.len()];
        for t in m.i.chunks(3) {
            let c = t.iter().map(|&i| Vec3::from(m.v[i as usize].pos)).sum::<Vec3>() / 3.0;
            if !keep(c) {
                continue;
            }
            for &i in t {
                if remap[i as usize] == u32::MAX {
                    remap[i as usize] = out.v.len() as u32;
                    out.v.push(m.v[i as usize]);
                }
                out.i.push(remap[i as usize]);
            }
        }
        out
    };
    // The cockpit's dark lining ahead of the crew seats' backs, the cabin's aft of them.
    let split = super::bz(2.20);
    let mut parts: Vec<Mesh> = Vec::new();
    for k in 0..4 {
        let mut m = pick(&cockpit, &|c| door_of(c) == k && c.z < split);
        m.append(&pick(&cabin, &|c| door_of(c) == k && c.z >= split));
        let l = m.mirror_x();
        m.append(&l);
        parts.push(m);
    }
    let k = b.fixed("cabin lining", G_FUSE, parts[0].clone());
    b.pieces[k].occluder = true;
    for (k, names) in [(1usize, ["left pilot door", "right pilot door"]), (2, ["left sliding door", "right sliding door"]), (3, ["left clamshell door", "right clamshell door"])] {
        let m = &parts[k];
        for (side, name) in names.iter().enumerate() {
            let Some(parent) = b.pieces.iter().position(|q| q.name == *name) else { continue };
            // (each door's own side only)
            let half = pick(m, &|c| (c.x > 0.0) == (side == 1));
            if !half.v.is_empty() {
                b.add(if side == 0 { "left door lining" } else { "right door lining" }, G_FUSE, half, Anim::Fixed, Vec3::ZERO, Vec3::X, Some(parent));
            }
        }
    }
}

/// The windscreen's pillars, its centre post and the frame over the chin
/// windows, trimmed inside.
fn pillars(b: &mut Builder) {
    let mut m = Mesh::default();
    // The inside's height over (x, d) (its upper half).
    let roof = |x: f32, d: f32| {
        let s = inner(d, 0.035);
        let u = (x.abs() / s.w).min(1.0);
        s.mid + (s.top - s.mid) * (1.0 - u.powf(s.nt)).max(0.0).powf(1.0 / s.nt)
    };
    // The windscreen's top edge (`exterior::SCREEN_TOP`, plane.wgsl `window_h145`)
    // meets the pillar's (d = pillar(h) - 0.05) at xj: the header runs over
    // the roof to there, the pillars on down to the belt. (Their frames 3 cm
    // aft of the glazing's edges.)
    let top_d = |x: f32| exterior::SCREEN_TOP[0] - exterior::SCREEN_TOP[1] * x * x;
    let mut xj = 0.6;
    for i in 0..300 {
        let x = i as f32 * 0.003;
        if exterior::pillar(roof(x, top_d(x))) - 0.05 <= top_d(x) {
            xj = x;
            break;
        }
    }
    let hj = roof(xj, top_d(xj));
    for sx in [-1.0f32, 1.0] {
        let mut pts: Vec<Vec3> = (0..=12).map(|i| {
            let x = xj * i as f32 / 12.0;
            let d = top_d(x) + 0.03;
            p(sx * x, d, roof(x, d) - 0.012)
        }).collect();
        pts.extend((1..=16).map(|i| {
            let h = hj + (1.37 - hj) * i as f32 / 16.0;
            let d = exterior::pillar(h) - 0.02;
            p(sx * (wall_x(d, h, 0.035) - 0.012), d, h)
        }));
        // (rounded where the header turns down into the pillar)
        for _ in 0..8 {
            let q = pts.clone();
            for i in 1..pts.len() - 1 {
                pts[i] = q[i] * 0.5 + (q[i - 1] + q[i + 1]) * 0.25;
            }
        }
        m.tube(&TRIM, &pts, &|_| 0.021, 10, true);
        // the frame over the chin window, from the pillar forward to the post
        let pts: Vec<Vec3> = (0..=14)
            .map(|i| {
                let d = 0.10 + (exterior::pillar(1.33) - 0.04 - 0.10) * i as f32 / 14.0;
                let h = exterior::CHIN_FRAME[0] + exterior::CHIN_FRAME[1] * d;
                let x = wall_x(d, h, 0.03);
                p(sx * x * (1.0 - 0.02), d, h)
            })
            .collect();
        m.tube(&TRIM, &pts, &|_| 0.018, 8, true);
    }
    // The centre post: up the windscreen's middle from the nose to the header.
    let pts: Vec<Vec3> = (0..=16)
        .map(|i| {
            let d = 0.12 + (exterior::SCREEN_TOP[0] - 0.12) * i as f32 / 16.0;
            let s = inner(d, 0.035);
            p(0.0, d, s.top.max(exterior::CHIN_FRAME[0] + 0.05))
        })
        .collect();
    m.tube(&TRIM, &pts, &|_| 0.022, 8, true);
    // the bulkhead in the nose cap, closing the lining's forward end
    m.disc(&mt(mat::PLASTIC, 0.085, 0.087, 0.092), p(0.0, 0.05, 1.336), Vec3::Z, Vec3::Y, 0.138, 32);
    b.fixed("windscreen frames", G_FUSE, m);
}

/// The floor over the fuel tanks, the cabin's club seating (three seats
/// facing aft behind the crew, three facing forward ahead of the
/// clamshells: the utility layout).
fn floor_and_cabin(b: &mut Builder) {
    let mut m = Mesh::default();
    let rows: Vec<Vec<crate::airframe::SP>> = (0..=48)
        .map(|i| {
            let d = 0.48 + (4.55 - 0.48) * i as f32 / 48.0;
            let w = wall_x(d, FLOOR_H, 0.03);
            (0..=4).map(|j| (p(w * (j as f32 / 2.0 - 1.0), d, FLOOR_H), [d, w * (j as f32 / 2.0 - 1.0)], 0.0)).collect()
        })
        .collect();
    m.grid(&FLOOR, &rows, false, false);
    // the seat rails along the cabin
    for x in [-0.62f32, -0.22, 0.22, 0.62] {
        m.rbox(&ALU, p(x, 3.30, FLOOR_H + 0.004), Vec3::new(0.012, 0.004, 1.05), 0.002, Quat::IDENTITY);
    }
    // the bulkhead step at the floor's front, down to the nose's lining
    m.rbox(&TRIM, p(0.0, 0.50, FLOOR_H - 0.03), Vec3::new(wall_x(0.50, FLOOR_H, 0.03) - 0.01, 0.03, 0.02), 0.01, Quat::IDENTITY);
    // The cabin's seats: cushion, back and frame.
    for (dc, facing) in [(2.62f32, 1.0f32), (3.72, -1.0)] {
        for x in [-0.46f32, 0.0, 0.46] {
            let back_d = dc - facing * 0.24;
            m.rbox(&CABIN_CLOTH, p(x, dc, 1.40), Vec3::new(0.21, 0.05, 0.22), 0.04, Quat::IDENTITY);
            m.rbox(&CABIN_CLOTH, p(x, back_d, 1.78), Vec3::new(0.21, 0.32, 0.05), 0.04, Quat::from_rotation_x(0.12 * facing));
            m.rbox(&mt(mat::PLASTIC, 0.06, 0.06, 0.065), p(x, back_d, 2.12), Vec3::new(0.12, 0.06, 0.05), 0.03, Quat::IDENTITY);
            for sx in [-1.0f32, 1.0] {
                m.tube(&ALU, &[p(x + sx * 0.17, dc + 0.12, FLOOR_H), p(x + sx * 0.17, dc + 0.05, 1.34)], &|_| 0.012, 6, false);
                m.tube(&ALU, &[p(x + sx * 0.17, dc - 0.12, FLOOR_H), p(x + sx * 0.17, dc - 0.05, 1.34)], &|_| 0.012, 6, false);
            }
            // the lap belt's halves
            m.rbox(&STRAP, p(x - 0.08, dc + facing * 0.05, 1.455), Vec3::new(0.10, 0.004, 0.022), 0.002, Quat::IDENTITY);
            m.rbox(&BUCKLE, p(x + 0.03, dc + facing * 0.05, 1.458), Vec3::new(0.025, 0.005, 0.02), 0.003, Quat::IDENTITY);
        }
    }
    b.fixed("cabin furnishings", G_FUSE, m);
}

/// The crew seats: crash-attenuating bucket seats on rails, the cushions,
/// the four-point harness.
fn seats(b: &mut Builder) {
    let mut m = Mesh::default();
    for x in [-SEAT_X, SEAT_X] {
        // the bucket: pan and back
        m.rbox(&SEAT_SHELL, p(x, 1.80, 1.26), Vec3::new(0.23, 0.035, 0.24), 0.03, Quat::from_rotation_x(-0.06));
        m.rbox(&SEAT_CLOTH, p(x, 1.79, 1.31), Vec3::new(0.21, 0.035, 0.22), 0.03, Quat::from_rotation_x(-0.06));
        let back = Quat::from_rotation_x(0.17);
        m.rbox(&SEAT_SHELL, p(x, 2.12, 1.72), Vec3::new(0.23, 0.36, 0.035), 0.03, back);
        m.rbox(&SEAT_CLOTH, p(x, 2.08, 1.70), Vec3::new(0.20, 0.32, 0.03), 0.03, back);
        m.rbox(&SEAT_CLOTH, p(x, 2.17, 2.16), Vec3::new(0.13, 0.09, 0.04), 0.03, back);
        // side bolsters
        for sx in [-1.0f32, 1.0] {
            m.rbox(&SEAT_SHELL, p(x + sx * 0.22, 1.95, 1.40), Vec3::new(0.015, 0.10, 0.20), 0.01, Quat::IDENTITY);
        }
        // the energy-absorbing frame and the rails
        for sx in [-1.0f32, 1.0] {
            m.tube(&ALU, &[p(x + sx * 0.18, 1.62, FLOOR_H), p(x + sx * 0.18, 1.72, 1.22)], &|_| 0.014, 6, false);
            m.tube(&ALU, &[p(x + sx * 0.18, 2.08, FLOOR_H), p(x + sx * 0.18, 2.08, 1.22), p(x + sx * 0.18, 2.16, 1.90)], &|_| 0.014, 6, false);
            m.rbox(&ALU, p(x + sx * 0.18, 1.85, FLOOR_H + 0.01), Vec3::new(0.015, 0.01, 0.32), 0.004, Quat::IDENTITY);
        }
        // the harness: shoulder straps over the cushion, the lap belt, the buckle
        for sx in [-1.0f32, 1.0] {
            m.rbox(&STRAP, p(x + sx * 0.075, 2.043, 1.72), Vec3::new(0.022, 0.30, 0.004), 0.002, back);
            m.rbox(&STRAP, p(x + sx * 0.13, 1.72, 1.35), Vec3::new(0.022, 0.004, 0.11), 0.002, Quat::from_rotation_y(sx * 0.5));
        }
        m.rbox(&BUCKLE, p(x, 1.66, 1.36), Vec3::new(0.035, 0.008, 0.035), 0.006, Quat::IDENTITY);
    }
    b.fixed("crew seats", G_FUSE, m);
}

/// The instrument panel's face: tilted back 11.5° (est.), its middle 0.88 m aft of the nose and 1.43 m up.
fn panel_face() -> Face {
    let t = 0.20f32;
    Face { c: p(0.0, 0.88, 1.43), ax: Vec3::X, ay: Vec3::new(0.0, t.cos(), -t.sin()) }
}
/// The displays across the panel (u): MFD 1, 2, 3; their bezels' half size.
const MFD_U: [f32; 3] = [-0.39, 0.0, 0.39];
const MFD_HALF: Vec2 = Vec2::new(0.098, 0.132);
/// The screens' half size: 6.1 x 8.2 in (a 6 x 8 in active area).
const SCREEN_HALF: Vec2 = Vec2::new(0.078, 0.104);

/// The panel, its glareshield, the three MFDs and the IESI.
fn panel(b: &mut Builder) {
    let f = panel_face();
    let mut m = Mesh::default();
    // The panel: a deep box behind the face, its outboard ends cut back
    // (the pilot sees past them through the chin windows).
    f.bx(&mut m, &PANEL, 0.0, 0.0, -0.16, Vec3::new(0.54, 0.165, 0.08), 0.03);
    // The glareshield: a hood over the displays, padded.
    let top = f.at(0.0, 0.165, 0.0);
    // (its aft edge kept clear of the line from the eye to the displays' tops)
    m.rbox(&HOOD, top + Vec3::new(0.0, 0.030, 0.01), Vec3::new(0.56, 0.014, 0.07), 0.012, Quat::IDENTITY);
    m.tube(&HOOD, &[top + Vec3::new(-0.56, 0.028, 0.08), top + Vec3::new(0.56, 0.028, 0.08)], &|_| 0.012, 8, true);
    // The standby magnetic compass on the glareshield's middle (decorative, est.).
    let c = top + Vec3::new(0.0, 0.075, 0.0);
    m.rbox(&BLACK, c, Vec3::new(0.035, 0.03, 0.03), 0.008, Quat::IDENTITY);
    m.rbox(&mt(mat::PLASTIC, 0.6, 0.6, 0.55), c + Vec3::new(0.0, 0.0, 0.031), Vec3::new(0.022, 0.012, 0.001), 0.001, Quat::IDENTITY);
    // The displays: bezel, the black mask, keys along the bottom, two knobs at the top.
    for (k, &u) in MFD_U.iter().enumerate() {
        f.bx(&mut m, &BEZEL, u, 0.0, 0.0, Vec3::new(MFD_HALF.x, MFD_HALF.y, 0.012), 0.008);
        let id = [screen::NAVD, screen::VMS, screen::FND][k];
        f.screen(&mut m, u, 0.006, 0.0245, SCREEN_HALF.x, SCREEN_HALF.y, id);
        for i in 0..6 {
            let ku = u - 0.07 + 0.028 * i as f32;
            f.bx(&mut m, &KEY, ku, -0.118, 0.024, Vec3::new(0.010, 0.006, 0.003), 0.002);
        }
        for su in [-1.0f32, 1.0] {
            m.lathe(&KNOB, f.at(u + su * 0.080, 0.118, 0.024), f.n(), &[[0.009, 0.0], [0.009, 0.010], [0.007, 0.012], [0.0, 0.012]], 12, false);
        }
        for (du, dv) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            m.screw(&SCREW_BLACK, f.at(u + du * (MFD_HALF.x - 0.006), dv * (MFD_HALF.y - 0.006), 0.024), f.n(), 0.002, u * 7.0 + du + dv * 3.0);
        }
    }
    // The IESI between the centre display and the pilot's (est.).
    let (iu, iv) = (0.195, 0.04);
    f.bx(&mut m, &BEZEL, iu, iv, 0.0, Vec3::new(0.047, 0.047, 0.012), 0.006);
    f.screen(&mut m, iu, iv + 0.004, 0.0245, 0.036, 0.034, screen::IESI);
    for i in 0..3 {
        f.bx(&mut m, &KEY, iu - 0.026 + 0.026 * i as f32, iv - 0.040, 0.024, Vec3::new(0.008, 0.004, 0.002), 0.0015);
    }
    m.lathe(&KNOB, f.at(iu + 0.038, iv - 0.038, 0.024), f.n(), &[[0.006, 0.0], [0.006, 0.008], [0.0, 0.009]], 10, false);
    // Between the left and centre displays: the displays' brightness knobs and their legend (decorative).
    f.word(&mut m, -0.195, 0.10, 0.0008, 0.011, "DSPL BRT", PANEL_COL);
    for v in [0.05f32, -0.01, -0.07] {
        m.lathe(&KNOB, f.at(-0.195, v, 0.0), f.n(), &[[0.011, 0.0], [0.011, 0.012], [0.009, 0.016], [0.0, 0.016]], 14, false);
    }
    // Panel screws along the edges.
    for i in 0..9 {
        let u = -0.50 + 0.125 * i as f32;
        for v in [-0.155f32, 0.155] {
            m.screw(&SCREW_BLACK, f.at(u, v, 0.0), f.n(), 0.0022, u * 13.0 + v);
        }
    }
    b.fixed("instrument panel", G_FUSE, m);
}

/// The centre pedestal's sloping face, from under the panel down to the floor.
fn pedestal_face() -> Face {
    let (a, z) = (p(0.0, 0.93, 1.26), p(0.0, 1.58, 1.04));
    let ay = (a - z).normalize();
    Face { c: (a + z) * 0.5, ax: Vec3::X, ay }
}
/// Where along the pedestal face (v) the AFCS panel's buttons are.
const AFCS_V: f32 = 0.27;

/// The centre pedestal: the AFCS control panel at its top, the GPS nav/com,
/// the audio control panel and the transponder.
fn pedestal(b: &mut Builder) {
    let f = pedestal_face();
    let half_len = (p(0.0, 0.93, 1.26) - p(0.0, 1.58, 1.04)).length() * 0.5;
    let mut m = Mesh::default();
    // the body: under the face down to the floor
    let side: Vec<Vec2> = vec![Vec2::new(0.93, 1.26), Vec2::new(1.58, 1.04), Vec2::new(1.58, FLOOR_H), Vec2::new(0.90, FLOOR_H), Vec2::new(0.90, 1.26)];
    let pts: Vec<Vec2> = side.iter().map(|q| Vec2::new(super::bz(q.x), super::by(q.y))).collect();
    m.slab(&PANEL, &pts, &[], Vec3::new(-0.13, 0.0, 0.0), Vec3::Z, Vec3::Y, 0.26);
    // the face plate, a little proud
    f.bx(&mut m, &PANEL, 0.0, 0.0, -0.004, Vec3::new(0.128, half_len, 0.004), 0.004);
    // The AFCS control panel: a strip of eight lit pushbuttons (their own pieces, below).
    f.bx(&mut m, &BEZEL, 0.0, AFCS_V, 0.004, Vec3::new(0.122, 0.040, 0.004), 0.004);
    // The GPS nav/com (generic): bezel, screen, keys, two concentric knobs.
    let gv = 0.10;
    f.bx(&mut m, &BEZEL, 0.0, gv, 0.004, Vec3::new(0.118, 0.075, 0.006), 0.005);
    f.screen(&mut m, 0.012, gv + 0.004, 0.0165, 0.080, 0.062, screen::GPS);
    for i in 0..4 {
        f.bx(&mut m, &KEY, -0.104, gv + 0.045 - 0.03 * i as f32, 0.016, Vec3::new(0.008, 0.009, 0.002), 0.0015);
    }
    m.lathe(&KNOB, f.at(-0.104, gv - 0.062, 0.016), f.n(), &[[0.010, 0.0], [0.010, 0.008], [0.006, 0.009], [0.006, 0.016], [0.0, 0.016]], 14, false);
    // The audio control panel: two rows of keys and volume knobs.
    let av = -0.04;
    f.bx(&mut m, &BEZEL, 0.0, av, 0.004, Vec3::new(0.118, 0.042, 0.004), 0.004);
    for r in 0..2 {
        for i in 0..6 {
            f.bx(&mut m, &KEY, -0.085 + 0.034 * i as f32, av + 0.018 - 0.030 * r as f32, 0.008, Vec3::new(0.012, 0.008, 0.003), 0.002);
        }
    }
    f.word(&mut m, -0.105, av + 0.034, 0.0088, 0.006, "VOL", Vec3::new(0.022, 0.022, 0.024));
    // The transponder: its window and keys.
    let xv = -0.13;
    f.bx(&mut m, &BEZEL, 0.0, xv, 0.004, Vec3::new(0.118, 0.032, 0.004), 0.004);
    f.screen(&mut m, -0.035, xv + 0.008, 0.0085, 0.055, 0.014, screen::XPDR);
    for i in 0..8 {
        f.bx(&mut m, &KEY, -0.09 + 0.026 * i as f32, xv - 0.018, 0.008, Vec3::new(0.008, 0.006, 0.002), 0.0015);
    }
    m.lathe(&KNOB, f.at(0.075, xv + 0.008, 0.008), f.n(), &[[0.010, 0.0], [0.010, 0.010], [0.0, 0.011]], 12, false);
    f.word(&mut m, 0.075, xv + 0.025, 0.0088, 0.006, "XPDR", Vec3::new(0.022, 0.022, 0.024));
    b.fixed("pedestal", G_FUSE, m);
    // The AFCS panel's pushbuttons: a cap with its legend and a light bar each.
    for (k, (text, action)) in AFCS_BUTTONS.iter().enumerate() {
        let u = -0.0945 + 0.027 * k as f32;
        let mut cap = Mesh::default();
        f.bx(&mut cap, &KEY, u, AFCS_V + 0.004, 0.008, Vec3::new(0.0115, 0.026, 0.004), 0.002);
        let face = Face { c: f.at(u, AFCS_V + 0.004, 0.0162), ..f };
        face.word(&mut cap, 0.0, 0.010, 0.0, 0.0055, text, Vec3::new(0.045, 0.045, 0.05));
        face.screen(&mut cap, 0.0, -0.012, 0.0002, 0.0075, 0.0022, screen::AP_LIGHT + k as f32);
        let name = ["afcs ap1", "afcs ap2", "afcs hdg", "afcs nav", "afcs app", "afcs alt", "afcs vs", "afcs ias"][k];
        let i = b.fixed(name, G_FUSE, cap);
        b.pieces[i].hotspot = Some(Hotspot::click(face.at(0.0, 0.0, 0.002), 0.0125, action));
    }
}

/// The overhead console's lower face: 2.24 m up, the text's top toward the
/// tail (as read by a pilot looking up and forward).
fn overhead_face(d: f32) -> Face {
    Face { c: p(0.0, d, 2.24), ax: Vec3::X, ay: Vec3::Z }
}

/// A two-position toggle switch on face `f` at (u, v): on swings its lever
/// toward the nose (the face's -ay). Its hotspot is on the lever's tip.
#[allow(clippy::too_many_arguments)]
pub(crate) fn toggle(b: &mut Builder, name: &'static str, f: &Face, u: f32, v: f32, drive: Drive, action: &'static str, big: bool) -> usize {
    let mut m = Mesh::default();
    let base = f.at(u, v, 0.0);
    let n = f.n();
    m.lathe(&CHROME, base, n, &[[0.0055, 0.0], [0.0055, 0.004], [0.0035, 0.005], [0.0, 0.005]], 10, false);
    let len = if big { 0.024 } else { 0.019 };
    m.tube(&SWITCH_TIP, &[base, base + n * len], &|t| 0.0022 - 0.0006 * t, 8, false);
    if big {
        // the engine main switches: a flat paddle, easy to find by feel
        m.rbox(&mt(mat::PLASTIC, 0.6, 0.6, 0.58), base + n * len, Vec3::new(0.008, 0.004, 0.006), 0.002, f.rot());
    } else {
        m.lathe(&SWITCH_TIP, base + n * len, n, &[[0.0, -0.002], [0.003, -0.001], [0.003, 0.002], [0.0, 0.003]], 8, true);
    }
    let k = b.add(name, G_FUSE, m, Anim::hinge(drive), base, f.ax, None);
    b.pieces[k].hotspot = Some(Hotspot::click(n * len, if big { 0.013 } else { 0.011 }, action));
    k
}

/// The overhead console: the engine control panel, electrical, fuel and
/// lights panels and the circuit breakers, with the rotor brake lever on its side.
fn overhead(b: &mut Builder) {
    let mut m = Mesh::default();
    let d0 = exterior::SCREEN_TOP[0] + 0.02;
    let d1 = 2.32;
    // the box: from the windscreen's header aft, its top in the roof (est.)
    m.rbox(&PANEL, p(0.0, (d0 + d1) * 0.5, 2.285), Vec3::new(0.16, 0.045, (d1 - d0) * 0.5), 0.02, Quat::IDENTITY);
    let fc = Vec3::new(0.030, 0.031, 0.034);
    // Engine control panel (d 1.56-1.70): ENG 1, ENG 2 and their positions.
    let fe = overhead_face(1.63);
    fe.word(&mut m, -0.06, 0.050, 0.0006, 0.010, "ENG 1", fc);
    fe.word(&mut m, 0.06, 0.050, 0.0006, 0.010, "ENG 2", fc);
    for su in [-0.06f32, 0.06] {
        fe.word(&mut m, su + 0.034, -0.030, 0.0006, 0.007, "FLT", fc);
        fe.word(&mut m, su + 0.034, 0.000, 0.0006, 0.007, "IDLE", fc);
        fe.word(&mut m, su + 0.034, 0.030, 0.0006, 0.007, "OFF", fc);
    }
    // (decorative: the engines' FADEC mode switches)
    for su in [-0.135f32, 0.135] {
        fe.bx(&mut m, &KEY, su, 0.0, 0.0, Vec3::new(0.012, 0.012, 0.004), 0.002);
    }
    // The panels' outlines (raised plates).
    for (d, len) in [(1.63f32, 0.07f32), (1.79, 0.07), (1.94, 0.06), (2.10, 0.08), (2.26, 0.05)] {
        overhead_face(d).bx(&mut m, &mt(mat::PLASTIC, 0.026, 0.027, 0.03), 0.0, 0.0, -0.002, Vec3::new(0.155, len, 0.002), 0.003);
    }
    // Electrical (d 1.72-1.86): BAT, GEN 1, GEN 2, BUS TIE.
    let fl = overhead_face(1.79);
    fl.word(&mut m, 0.0, 0.058, 0.0006, 0.009, "ELEC", fc);
    for (u, t) in [(-0.10f32, "BAT"), (-0.035, "GEN 1"), (0.035, "GEN 2"), (0.10, "BUS TIE")] {
        fl.word(&mut m, u, 0.035, 0.0006, 0.007, t, fc);
    }
    // Fuel (d 1.88-2.00): the prime pumps, the transfer pumps.
    let ff = overhead_face(1.94);
    ff.word(&mut m, 0.0, 0.048, 0.0006, 0.009, "FUEL PUMP", fc);
    for (u, t) in [(-0.10f32, "1"), (-0.035, "XFR"), (0.035, "XFR"), (0.10, "2")] {
        ff.word(&mut m, u, 0.028, 0.0006, 0.007, t, fc);
    }
    // Lights (d 2.02-2.18).
    let fg = overhead_face(2.10);
    fg.word(&mut m, 0.0, 0.068, 0.0006, 0.009, "LIGHTS", fc);
    for (u, v, t) in [(-0.11f32, 0.040f32, "POSITION"), (-0.04, 0.040, "STROBE"), (0.04, 0.040, "LDG LT"), (0.11, 0.040, "PITOT HEAT"), (-0.07, -0.025, "INT LT"), (0.07, -0.025, "DOME")] {
        fg.word(&mut m, u, v, 0.0006, 0.006, t, fc);
    }
    // Circuit breakers aft (decorative).
    let fb = overhead_face(2.26);
    for r in 0..3 {
        for i in 0..11 {
            let c = fb.at(-0.13 + 0.026 * i as f32, -0.03 + 0.03 * r as f32, 0.0);
            m.lathe(&BLACK, c, fb.n(), &[[0.0045, 0.0], [0.0045, 0.004], [0.003, 0.0045], [0.003, 0.009], [0.0, 0.009]], 8, false);
        }
    }
    b.fixed("overhead console", G_FUSE, m);

    // The switches that work.
    let eng = |k: u8| Drive::new(Input::Rotor(8 + k), 0.9).offset(-0.45);
    let k = toggle(b, "eng 1 main switch", &fe, -0.06, 0.0, eng(0), "eng1_up", true);
    b.pieces[k].hotspot = b.pieces[k].hotspot.map(|h| Hotspot::wheel(Vec3::from(h.at), h.r, "eng1_up", "eng1_down"));
    let k = toggle(b, "eng 2 main switch", &fe, 0.06, 0.0, eng(1), "eng2_up", true);
    b.pieces[k].hotspot = b.pieces[k].hotspot.map(|h| Hotspot::wheel(Vec3::from(h.at), h.r, "eng2_up", "eng2_down"));
    let two = |i: Input| Drive::new(i, 0.8).offset(-0.4);
    toggle(b, "battery master", &fl, -0.10, 0.0, two(Input::Master), "master", false);
    toggle(b, "gen 1 switch", &fl, -0.035, 0.0, two(Input::Switch(bits::GEN_1)), "gen_1", false);
    toggle(b, "gen 2 switch", &fl, 0.035, 0.0, two(Input::Switch(bits::GEN_2)), "gen_2", false);
    // (the bus tie and the transfer pumps: decorative, on)
    for (f, u) in [(&fl, 0.10f32), (&ff, -0.035), (&ff, 0.035)] {
        let mut s = Mesh::default();
        let base = f.at(u, 0.0, 0.0);
        s.lathe(&CHROME, base, f.n(), &[[0.0055, 0.0], [0.0055, 0.004], [0.0, 0.005]], 10, false);
        s.tube(&SWITCH_TIP, &[base, base + f.n() * 0.017 - f.ay * 0.006], &|_| 0.002, 8, true);
        b.fixed("overhead fixed switch", G_FUSE, s);
    }
    toggle(b, "prime pump 1 switch", &ff, -0.10, 0.0, two(Input::Switch(bits::PUMP_1)), "prime_pump_1", false);
    toggle(b, "prime pump 2 switch", &ff, 0.10, 0.0, two(Input::Switch(bits::PUMP_2)), "prime_pump_2", false);
    toggle(b, "position lights switch", &fg, -0.11, 0.015, two(Input::Switch(bits::POS)), "nav_lights", false);
    toggle(b, "anti-collision switch", &fg, -0.04, 0.015, two(Input::Switch(bits::ACOL)), "strobes", false);
    toggle(b, "landing light switch", &fg, 0.04, 0.015, two(Input::LandingLights), "landing_lights", false);
    toggle(b, "pitot heat switch", &fg, 0.11, 0.015, two(Input::PitotHeat), "pitot_heat", false);
    toggle(b, "panel lights switch", &fg, -0.07, -0.048, two(Input::PanelLights), "panel_lights", false);
    toggle(b, "dome light switch", &fg, 0.07, -0.048, two(Input::DomeLight), "dome_light", false);

    // The rotor brake lever on the console's right side: forward and up
    // released, pulled down (aft end) to brake. Red handle (est.).
    let piv = p(0.163, 1.70, 2.275);
    let mut rb = Mesh::default();
    let grip = Vec3::new(0.012, 0.0, 0.13);
    rb.lathe(&CHROME, piv, Vec3::X, &[[0.010, -0.004], [0.010, 0.006], [0.0, 0.006]], 10, false);
    rb.tube(&mt(mat::STEEL, 0.4, 0.4, 0.42), &[piv + Vec3::X * 0.006, piv + grip], &|_| 0.006, 8, true);
    rb.tube(&RED, &[piv + grip - Vec3::Z * 0.01 + Vec3::X * 0.0, piv + grip + Vec3::Z * 0.03], &|_| 0.011, 10, true);
    let k = b.add("rotor brake lever", G_FUSE, rb, Anim::hinge(Drive::new(Input::Rotor(7), 0.55)), piv, Vec3::X, None);
    b.pieces[k].hotspot = Some(Hotspot::click(grip + Vec3::Z * 0.012, 0.02, "rotor_brake"));
    let mut lbl = Mesh::default();
    let side = Face { c: p(0.1605, 1.76, 2.285), ax: Vec3::NEG_Z, ay: Vec3::Y };
    side.word(&mut lbl, 0.0, 0.025, 0.0, 0.007, "BRAKE", fc);
    // a yellow and black placard band behind it
    side.bx(&mut lbl, &YELLOW, 0.0, -0.018, 0.0, Vec3::new(0.05, 0.004, 0.0008), 0.0005);
    b.fixed("rotor brake placard", G_FUSE, lbl);
}

/// The cyclic between the pilot's knees: two hinges (fore and aft on the
/// lower, left and right on the upper piece), its grip with the trim hat,
/// a second hat, the force trim release and the AP disengage button.
fn cyclic(b: &mut Builder) {
    let base = p(SEAT_X, 1.50, FLOOR_H + 0.02);
    // fore and aft (Rotor(1), +1 aft: the grip aft); est. ±11° of travel
    let k0 = b.add("cyclic pitch", G_FUSE, Mesh::default(), Anim::hinge(Drive::new(Input::Rotor(1), 0.19)), base, Vec3::X, None);
    let mut m = Mesh::default();
    // the boot, the stick bending forward, the grip
    m.lathe(&RUBBER, base, Vec3::Y, &[[0.06, 0.0], [0.05, 0.03], [0.03, 0.07], [0.02, 0.10], [0.0, 0.10]], 14, true);
    let g0 = base + Vec3::new(0.0, 0.50, -0.06);
    m.tube(&BLACK, &[base, base + Vec3::new(0.0, 0.25, 0.0), base + Vec3::new(0.0, 0.42, -0.04), g0], &|_| 0.014, 10, true);
    let ax = (Vec3::new(0.0, 0.12, -0.035)).normalize();
    m.lathe(&RUBBER, g0, ax, &[[0.0, 0.0], [0.018, 0.0], [0.020, 0.03], [0.022, 0.07], [0.021, 0.10], [0.0, 0.10]], 14, true);
    // the head: a block tilted toward the pilot carrying the switches
    let head_c = g0 + ax * 0.112;
    let tilt = Quat::from_rotation_x(0.45);
    m.rbox(&mt(mat::PLASTIC, 0.035, 0.035, 0.038), head_c, Vec3::new(0.028, 0.014, 0.024), 0.008, tilt);
    let up = tilt * Vec3::Y;
    let fwd = tilt * Vec3::NEG_Z;
    let top = head_c + up * 0.014;
    // the buttons: trim hat (front middle), the second hat (left), FTR (right), AP DISC (red, aft)
    let trim_at = top + fwd * 0.012;
    let hat2_at = top - Vec3::X * 0.017 - fwd * 0.006;
    let ftr_at = top + Vec3::X * 0.017 - fwd * 0.006;
    let disc_at = top - fwd * 0.020;
    m.lathe(&BLACK, trim_at, up, &[[0.007, 0.0], [0.007, 0.004], [0.003, 0.008], [0.0, 0.008]], 10, false);
    m.lathe(&mt(mat::PLASTIC, 0.15, 0.15, 0.16), hat2_at, up, &[[0.006, 0.0], [0.006, 0.004], [0.0, 0.006]], 10, false);
    m.lathe(&mt(mat::PLASTIC, 0.5, 0.5, 0.48), ftr_at, up, &[[0.006, 0.0], [0.006, 0.004], [0.0, 0.0045]], 10, false);
    m.lathe(&RED, disc_at, up, &[[0.005, 0.0], [0.005, 0.0035], [0.0, 0.004]], 10, false);
    let gp = base;
    // left and right (Rotor(2), +1 right: the grip to the right)
    let k = b.add("stick", G_FUSE, m, Anim::hinge(Drive::new(Input::Rotor(2), 0.15)), base, Vec3::NEG_Z, Some(k0));
    b.pieces[k].hotspot = Some(Hotspot::wheel(trim_at + up * 0.006 - gp, 0.0085, "trim_up", "trim_down"));
    // (each control a piece of its own with its hotspot, riding the stick)
    let rider = |b: &mut Builder, name: &'static str, at: Vec3, h: Hotspot| {
        let i = b.add(name, G_FUSE, Mesh::default(), Anim::Fixed, at, Vec3::X, Some(k));
        b.pieces[i].hotspot = Some(h);
    };
    rider(b, "cyclic beep hat", hat2_at, Hotspot::wheel(up * 0.005, 0.0075, "trim_right", "trim_left"));
    rider(b, "cyclic trim release", ftr_at, Hotspot::hold(up * 0.004, 0.0075, "trim_release"));
    rider(b, "cyclic ap disconnect", disc_at, Hotspot::click(up * 0.003, 0.007, "ap_disc"));
}

/// The collective by the pilot's left hand, between the seats: up for more
/// pitch (Input::Throttle, est. 16° of travel); its grip and the switch box at its end.
fn collective(b: &mut Builder) {
    let piv = p(0.155, 1.98, 1.12);
    let end = p(0.155, 1.36, 1.27);
    let mut m = Mesh::default();
    m.lathe(&ALU, piv, Vec3::X, &[[0.03, -0.03], [0.03, 0.03], [0.0, 0.03]], 14, false);
    let grip0 = end + (piv - end).normalize() * 0.16;
    m.tube(&BLACK, &[piv, grip0], &|_| 0.016, 10, true);
    m.tube(&RUBBER, &[grip0, end + (piv - end).normalize() * 0.04], &|t| 0.020 + 0.002 * (t * PI).sin(), 12, true);
    // the switch box at its end (landing light switch, the rest decorative)
    let dir = (end - piv).normalize();
    let box_c = end + dir * 0.01 + Vec3::Y * 0.012;
    let rot = Quat::from_rotation_arc(Vec3::NEG_Z, dir);
    m.rbox(&mt(mat::PLASTIC, 0.035, 0.035, 0.038), box_c, Vec3::new(0.026, 0.03, 0.04), 0.01, rot);
    for (i, (dx, dz)) in [(-0.012f32, -0.02f32), (0.012, -0.02), (-0.012, 0.0), (0.012, 0.0)].into_iter().enumerate() {
        let c = box_c + rot * Vec3::new(dx, 0.03, dz);
        m.lathe(if i == 0 { &RED } else { &KNOB }, c, Vec3::Y, &[[0.005, 0.0], [0.005, 0.004], [0.0, 0.005]], 8, false);
    }
    let k = b.add("collective", G_FUSE, m, Anim::hinge(Drive::new(Input::Throttle, 0.28)), piv, Vec3::X, None);
    let gm = (grip0 + end + dir * -0.04) * 0.5;
    b.pieces[k].hotspot = Some(Hotspot::wheel(gm + Vec3::Y * 0.01 - piv, 0.035, "throttle_up", "throttle_down"));
    // (the friction knob at its root, decorative)
    let mut fk = Mesh::default();
    fk.lathe(&KNOB, piv + Vec3::new(0.035, 0.0, 0.0), Vec3::X, &[[0.016, 0.0], [0.016, 0.012], [0.0, 0.014]], 12, false);
    b.fixed("collective friction", G_FUSE, fk);
}

/// The pilot's pedals (Rotor(3), +1 right: the right pedal forward, the
/// left back, 5 cm each way, est.), on their floor-mounted arms.
fn pedals(b: &mut Builder) {
    for (sx, sign) in [(-1.0f32, 1.0f32), (1.0, -1.0)] {
        let x = SEAT_X + sx * 0.11;
        let mut m = Mesh::default();
        let c = p(x, 0.80, 1.14);
        let tilt = Quat::from_rotation_x(-0.35);
        m.rbox(&ALU, c, Vec3::new(0.045, 0.075, 0.008), 0.006, tilt);
        // tread ribs
        for i in 0..5 {
            m.rbox(&BLACK, c + tilt * Vec3::new(0.0, -0.05 + 0.025 * i as f32, 0.009), Vec3::new(0.04, 0.004, 0.002), 0.001, tilt);
        }
        m.tube(&ALU, &[c + tilt * Vec3::new(0.0, -0.05, -0.01), p(x, 0.86, FLOOR_H + 0.01)], &|_| 0.012, 8, true);
        b.add("pedal", G_FUSE, m, Anim::slide(Drive::new(Input::Rotor(3), 0.05 * sign), Vec3::Z), c, Vec3::X, None);
    }
    // the pedal tracks on the floor
    let mut t = Mesh::default();
    t.rbox(&BLACK, p(SEAT_X, 0.88, FLOOR_H + 0.01), Vec3::new(0.18, 0.01, 0.10), 0.005, Quat::IDENTITY);
    b.fixed("pedal tracks", G_FUSE, t);
}

/// Does a look from the eye along `d` see the cabin rather than out of a
/// window? Down at the panel and the pedestal, up at the overhead console, behind.
pub fn sees_inside(_: Vec3, d: Vec3) -> bool {
    d.y < -0.45 || d.z > 0.25 || (d.y > 0.55 && d.x < 0.2)
}

// ---------------------------------------------------------------- the displays' data

/// The crew alerting messages (deck145.wgsl `cas145`): bit k of the warnings
/// (red), the cautions (amber, from bit 8) and the advisories (white, from
/// bit 16). The texts are in the Helionix manner but not checked against
/// the real CAS list (none was found): ENG n FAIL, ROTOR RPM LOW / HIGH,
/// FUEL LOW (under 120 kg, est.), MAST MOMENT; GEN n OFF, PRIME PUMP n,
/// ROTOR BRAKE, AP OFF, BAT DISCH; ENG n IDLE. (The whole map: the second
/// engine's bits are set by index, `ENG1_FAIL << i`.)
#[allow(dead_code)]
pub mod cas {
    pub const ENG1_FAIL: u32 = 1 << 0;
    pub const ENG2_FAIL: u32 = 1 << 1;
    pub const RPM_LO: u32 = 1 << 2;
    pub const RPM_HI: u32 = 1 << 3;
    pub const FUEL_LOW: u32 = 1 << 4;
    pub const MAST: u32 = 1 << 5;
    pub const GEN1: u32 = 1 << 8;
    pub const GEN2: u32 = 1 << 9;
    pub const PUMP1: u32 = 1 << 10;
    pub const PUMP2: u32 = 1 << 11;
    pub const RBRK: u32 = 1 << 12;
    pub const AP_OFF: u32 = 1 << 13;
    pub const BAT_DISCH: u32 = 1 << 14;
    pub const ENG1_IDLE: u32 = 1 << 16;
    pub const ENG2_IDLE: u32 = 1 << 17;
    /// the warnings (red: the master warning and its aural tone) and the cautions (amber)
    pub const WARNINGS: u32 = 0xff;
    pub const CAUTIONS: u32 = 0xff00;
}

/// The crew alerting messages now (`cas` bits), from the aircraft's state.
/// (Segment 4's aural warnings can key on `cas::WARNINGS`.)
pub fn cas_bits(p: &crate::plane::Plane) -> u32 {
    use crate::plane::heli::{Phase, Switch};
    let Some(h) = p.heli() else { return 0 };
    let pw = p.sys.powered();
    if !pw {
        return 0;
    }
    let on = |b: u8| p.switches >> b & 1 != 0;
    let mut c = 0;
    for (i, e) in h.engines.iter().enumerate().take(2) {
        let fail = e.failed || (e.switch == Switch::Flight && !e.lit() && e.phase != Phase::Cranking);
        if fail {
            c |= cas::ENG1_FAIL << i;
        }
        let g = [bits::GEN_1, bits::GEN_2][i];
        if !on(g) || !e.lit() {
            c |= cas::GEN1 << i;
        }
        if !on([bits::PUMP_1, bits::PUMP_2][i]) {
            c |= cas::PUMP1 << i;
        }
        if e.switch == Switch::Idle && e.lit() {
            c |= cas::ENG1_IDLE << i;
        }
    }
    if h.warn.low_nr {
        c |= cas::RPM_LO;
    }
    if h.warn.high_nr {
        c |= cas::RPM_HI;
    }
    if p.fuel < 120.0 {
        c |= cas::FUEL_LOW;
    }
    if h.warn.mast {
        c |= cas::MAST;
    }
    if h.rotor_brake {
        c |= cas::RBRK;
    }
    if !h.afcs.sas {
        c |= cas::AP_OFF;
    }
    if c & (cas::GEN1 | cas::GEN2) == cas::GEN1 | cas::GEN2 {
        c |= cas::BAT_DISCH;
    }
    c
}

/// Rows 12-21 of the cockpit globals for the H145's displays (deck145.wgsl's
/// header lists them).
pub fn globals(p: &crate::plane::Plane, agl: f64, data: &mut [[f32; 4]; 22]) {
    use crate::plane::heli::{Limiter, Phase, RatingMode, Switch};
    let (Some(rc), Some(h)) = (p.spec.rotor, p.heli()) else { return };
    let kt = 1.943_84;
    let e = |i: usize| h.engines.get(i).cloned().unwrap_or_default();
    let (e1, e2) = (e(0), e(1));
    data[12] = [(h.nr(rc) * 100.0) as f32, (e1.n2 * 100.0) as f32, (e2.n2 * 100.0) as f32, (e1.ng * 100.0) as f32];
    data[13] = [(e2.ng * 100.0) as f32, e1.tot as f32, e2.tot as f32, e1.tq as f32];
    data[14] = [e2.tq as f32, e1.fli as f32, e2.fli as f32, p.fuel as f32];
    let (_, _, alt) = crate::geo::pos_to_lla(p.pos);
    let oat = crate::plane::atmosphere(alt).0 - 273.15;
    data[15] = [(p.fuel_flow * 3600.0) as f32, (agl * 3.28084) as f32, oat as f32, (h.vne * kt) as f32];
    let code = |e: &crate::plane::heli::EngineState| {
        let sw = match e.switch { Switch::Off => 0, Switch::Idle => 1, Switch::Flight => 2 };
        let ph = match e.phase { Phase::Off => 0, Phase::Cranking => 1, Phase::Starting => 2, Phase::Idle => 3, Phase::Flight => 4 };
        (sw * 8 + ph + if e.failed { 64 } else { 0 }) as f32
    };
    let lim = |e: &crate::plane::heli::EngineState| match e.limiter { Limiter::Torque => 0, Limiter::Ng => 1, Limiter::Tot => 2 };
    let rat = |e: &crate::plane::heli::EngineState| match e.rating { RatingMode::Aeo => 0, RatingMode::Oei30s => 1, RatingMode::Oei2min => 2, RatingMode::OeiCont => 3 };
    data[16] = [code(&e1), code(&e2), (lim(&e1) + 3 * lim(&e2)) as f32, (rat(&e1) + 4 * rat(&e2)) as f32];
    let a = &h.afcs;
    let u = &a.upper;
    let afcs = a.sas as u32 | (a.att.is_some() as u32) << 1 | (a.hdg.is_some() as u32) << 2 | (u.hdg.is_some() as u32) << 3 | (u.alt.is_some() as u32) << 4 | (u.vs.is_some() as u32) << 5 | (u.ias.is_some() as u32) << 6;
    let gens = (0..2).any(|i| p.switches >> [bits::GEN_1, bits::GEN_2][i] & 1 != 0 && h.engines.get(i).is_some_and(|e| e.lit()));
    let volts = if !p.sys.powered() { 0.0 } else if gens { 28.2 } else { 24.6 };
    data[17] = [cas_bits(p) as f32, afcs as f32, p.switches as f32, volts];
    data[18] = [(p.throttle * 100.0) as f32, h.mast_frac as f32, e1.oei_time.max(e2.oei_time) as f32, h.rotor_brake as u8 as f32];
    let air = p.airspeed();
    let (east, north, up) = crate::geo::enu(p.pos);
    let w = p.wind - up * p.wind.dot(up);
    let wind_from = (-w.dot(east)).atan2(-w.dot(north)).to_degrees().rem_euclid(360.0);
    data[19] = [(air.length() * kt) as f32, wind_from as f32, (w.length() * kt) as f32, 0.0];
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The display texts all have glyphs, and fit.
    #[test]
    fn display_texts_print() {
        for (name, text) in TEXT {
            assert!(text.chars().count() <= 15, "{name}");
            for c in text.chars() {
                assert!(crate::aircraft::b747::deck::glyph(c) != 15 || c == ' ', "no glyph for {c:?} in {text}");
            }
        }
        let src = text_wgsl();
        let shader = include_str!("../../shaders/deck145.wgsl");
        // every H5_ constant the shader names is defined
        for w in shader.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).filter(|w| w.starts_with("H5_") && w.len() > 3) {
            let defined = src.contains(&format!("const {w} ")) || shader.contains(&format!("const {w} "));
            assert!(defined, "deck145.wgsl uses {w}, not defined");
        }
    }

    /// The displays are drawn by the H145's own shader alone (render.rs `OWN_DISPLAYS`).
    #[test]
    fn its_shader_has_its_displays() {
        assert!(crate::render::OWN_DISPLAYS.contains(&18));
        let plane = include_str!("../../shaders/plane.wgsl");
        assert!(plane.contains("if (KIND == 18u) { emit = display145("), "plane.wgsl lacks the H145's display gate");
    }

    /// A cold and dark aircraft has every one of its switches off, and the F4
    /// start turns the generators and pumps on and the rotor brake off.
    #[test]
    fn cold_and_dark_and_back() {
        let mut p = crate::plane::Plane::spawn_ground(&super::super::SPEC, 0.6, -2.1, 0.0, 0.0, 0.0);
        assert_eq!(p.switches, bits::ALL, "running on the ground: every switch on");
        p.cold_and_dark();
        assert_eq!(p.switches, 0);
        assert!(p.heli().unwrap().rotor_brake);
        assert!(cas_bits(&p) == 0, "unpowered: no messages");
        p.sys.elec.master = true;
        let c = cas_bits(&p);
        assert!(c & cas::RBRK != 0 && c & cas::GEN1 != 0 && c & cas::PUMP2 != 0, "{c:#x}");
        p.start_engine();
        assert_eq!(p.switches & bits::START, bits::START);
        assert!(!p.heli().unwrap().rotor_brake);
    }

    /// (Review aid, run by hand: where each target shows on a 1600x900
    /// screenshot from the pilot's seat, for scripted --click checks.
    /// VIEWS="yaw_deg,pitch;..." FOV=deg, TYPE=uh1 for another helicopter.)
    #[test]
    #[ignore]
    fn print_hotspot_pixels() {
        use glam::DVec3;
        let s = std::env::var("TYPE").ok().and_then(|k| crate::aircraft::BUILTIN.iter().copied().find(|s| s.keys.contains(&k.as_str()))).unwrap_or(&super::super::SPEC);
        let model = (s.build)();
        let controls = crate::aircraft::cockpit_controls(s, &model.pieces);
        let mut plane = crate::plane::Plane::spawn_ground(s, 0.6, -2.1, 0.0, 0.0, 0.0);
        if std::env::var("COLD").is_ok() {
            plane.cold_and_dark();
        }
        let targets = crate::aircraft::animated_hotspots(&controls, &plane.pose(&model.pieces));
        let views: Vec<(f64, f64)> = std::env::var("VIEWS").unwrap_or("0,0.42".into()).split(';').map(|v| { let a: Vec<f64> = v.split(',').map(|x| x.parse().unwrap()).collect(); (a[0], a[1]) }).collect();
        let fov: f64 = std::env::var("FOV").ok().and_then(|f| f.parse().ok()).unwrap_or(60.0);
        let smooth = |a: f64, b: f64, x: f64| { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) };
        for (yd, p) in views {
            // (cockpit.rs `Head`: the lean with the look, the eyes round the neck)
            let y = yd.to_radians();
            let side = smooth(0.9, 1.8, y.abs());
            let back = smooth(1.9, 2.7, y.abs());
            let down = smooth(0.3, 0.9, p) * (1.0 - side * 0.5);
            let upl = smooth(-0.25, -0.7, p);
            let mut lean = if y < 0.0 { DVec3::new(-0.06, 0.0, -0.04) * side + DVec3::new(0.04, 0.01, 0.06) * back } else { DVec3::new(0.10, -0.01, -0.05) * side + DVec3::new(0.03, 0.01, 0.07) * back };
            lean += DVec3::new(0.0, -0.04, -0.07) * down + DVec3::new(0.0, -0.01, 0.04) * upl;
            let q = crate::cockpit::look(y, p);
            let neck = DVec3::new(0.0, -0.075, 0.085);
            let eye = s.eye.as_dvec3() + lean + neck - q * neck;
            let ty = (fov.to_radians() * 0.5).tan();
            let tx = ty * 1600.0 / 900.0;
            println!("view yaw {yd} pitch {p}:");
            for h in &targets {
                let c = q.inverse() * (Vec3::from(h.at).as_dvec3() - eye);
                if c.z >= -0.01 { continue; }
                let (xn, yn) = (c.x / (-c.z * tx), c.y / (-c.z * ty));
                if xn.abs() > 1.0 || yn.abs() > 1.0 { continue; }
                let id = h.click.or(h.wheel.map(|w| w.0)).or(h.hold).unwrap_or("?");
                println!("  {id:16} {:7.1} {:6.1}", (xn + 1.0) * 800.0, (1.0 - yn) * 450.0);
            }
        }
    }
}
