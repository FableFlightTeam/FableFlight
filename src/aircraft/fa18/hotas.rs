//! What the Hornet's pilot handles: the control stick and its grip, the two
//! throttles with every HOTAS switch on them, the quadrant they run in, the
//! landing gear handle, the emergency and parking brake handle, the arresting
//! hook handle, the rudder pedals and the SJU-17 (NACES) ejection seat with
//! its firing, safe/armed and override handles. Only the Hornet uses these;
//! the Phantom, Raptor and Blackbird keep `pit::controls` and `pit::seat`.
//!
//! References (A1-F18AC-NFM-000, the F/A-18A/B/C/D NATOPS flight manual,
//! https://www.vmfa251.org/pdffiles/F18-ABCD-000.pdf):
//! - figure 2-13, control stick: the A/G weapon release button on the left
//!   of the head, the pitch and roll trim switch on top, the sensor control
//!   switch (4 way) on the left beside it, the recce event mark switch to its
//!   right (164279 and up), the weapon select switch low on the left, the
//!   trigger at the front, the undesignate/nosewheel steering button below
//!   it and the paddle switch (NWS and autopilot disengage, g-limiter
//!   override) low on the front;
//! - figure 2-2, throttle grips: on the right (inboard) grip the
//!   communications switch (4 way), the cage/uncage button, the speed brake
//!   switch (EXTEND aft, spring-loaded off, RETRACT forward; 2.8.4.8.1), the
//!   throttle designator controller, the dispense switch (2.1.1.7.3: "top
//!   inboard side of the right throttle") and the antenna elevation
//!   control; on the left grip the RAID/FLIR FOV select button, the ATC
//!   engage/disengage button and the exterior lights switch (2.7: "left
//!   throttle grip"); finger lifts on the front of both, which are raised to
//!   bring the throttles back to OFF (2.1.1.7.2); a friction lever next to
//!   the right throttle; detents OFF, IDLE, MIL, MAX;
//! - FO-5, front cockpit 163985 and up: the LDG GEAR panel (the wheel-shaped
//!   handle in its UP/DN slot, WARN TONE SIL, DOWN LOCK ORIDE, EMERG ROTATE
//!   AND PULL), the EMERG/PARK brake handle (EMERG BRK PULL, PARK BRK TURN
//!   PULL) and the brake accumulator gauge on the left vertical console, the
//!   HOOK handle on the right one, the rudder pedals;
//! - FO-10 and 2.15.3, the SJU-17(V) 1/A seat: the loop-shaped ejection
//!   control handle between the pilot's legs on the front of the seat pan,
//!   the SAFE/ARMED handle forward on the right armrest (yellow and black,
//!   ARMED, when armed), the manual override handle just aft of it, the
//!   shoulder harness lock/unlock handle and the seat bucket position switch
//!   on the left of the bucket, the headbox with its two canopy breakers.
//!
//! Sizes are estimates scaled from those drawings and from a hand (a grip is
//! about 14 cm round); no surveyed dimensions were available.
use super::*;
use super::pit::{catmull, stripes, wind, word, BEZEL, BLK, CON_Y, FLOOR, GREY_DK, INK, KNOB, SRP, STICK};
use crate::aircraft::b747::deck::{legend_mat, rect, sid, style, Face};
use crate::aircraft::Hotspot;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

// ---------------------------------------------------------------- materials

/// The grips: black, with a fine moulded texture where the hand holds them.
const GRIP: Mat = mt(mat::PLASTIC, 0.020, 0.020, 0.022).pat(pat::KNURL);
/// The smooth moulded parts of a grip, rubbed a little glossy by gloves.
const GRIP_HEAD: Mat = mt(mat::PLASTIC, 0.034, 0.034, 0.036);
/// The switch caps on the grips.
const CAP: Mat = mt(mat::PLASTIC, 0.012, 0.012, 0.013);
const CAP_RUB: Mat = mt(mat::RUBBER, 0.040, 0.040, 0.042).pat(pat::KNURL);
/// Black anodised levers and collars.
const ANOD: Mat = mt(mat::STEEL, 0.05, 0.05, 0.055);
const ALU_DK: Mat = mt(mat::ALU, 0.30, 0.31, 0.33);
const BOOT: Mat = mt(mat::RUBBER, 0.028, 0.028, 0.030);
const SEAT_GREY: Mat = mt(mat::SATIN, 0.050, 0.052, 0.056).pat(pat::PIT);
const SEAT_BLK: Mat = mt(mat::SATIN, 0.020, 0.020, 0.022).pat(pat::PIT);
const CUSHION: Mat = mt(mat::FABRIC, 0.10, 0.115, 0.060).pat(pat::MESH);
const CUSHION_DK: Mat = mt(mat::FABRIC, 0.045, 0.052, 0.030).pat(pat::MESH);
const WEB: Mat = mt(mat::FABRIC, 0.040, 0.050, 0.032).pat(pat::WEBBING);
const WEB_RED: Mat = mt(mat::FABRIC, 0.30, 0.028, 0.022).pat(pat::WEBBING);
const HOSE: Mat = mt(mat::RUBBER, 0.055, 0.065, 0.040).pat(pat::HOSE);
const WHITE_PL: Mat = mt(mat::PLASTIC, 0.70, 0.70, 0.66);
/// The red lens of the lamp inside the gear handle. (Unlit: it comes on
/// while the gear disagrees with the handle, which the lamps cannot show.)
const GEAR_LAMP: Mat = mt(mat::PLASTIC, 0.30, 0.025, 0.02);
const TREAD: Mat = mt(mat::RUBBER, 0.05, 0.05, 0.052).pat(pat::KNURL);

/// Yellow and black stripes in rings along a tube, `pitch` m apart.
fn rings(pitch: f32) -> Mat {
    stripes(pitch, true)
}

// ---------------------------------------------------------------- a frame on a curved surface

/// A point on a grip's surface and its outward normal, for laying switches on it.
#[derive(Clone, Copy)]
struct Spot {
    p: Vec3,
    n: Vec3,
}
/// A frame with z along `n` and y as near `up` as it can be.
fn frame(n: Vec3, up: Vec3) -> Quat {
    let n = n.normalize();
    let y = (up - n * up.dot(n)).normalize_or_zero();
    let y = if y == Vec3::ZERO { n.any_orthonormal_vector() } else { y };
    Quat::from_mat3(&glam::Mat3::from_cols(y.cross(n), y, n))
}

/// A superellipse point: `c` the cosine-like and `s` the sine-like part of angle `a`.
fn se(a: f32, p: f32) -> (f32, f32) {
    let (c, s) = (a.cos(), a.sin());
    (c.signum() * c.abs().powf(2.0 / p), s.signum() * s.abs().powf(2.0 / p))
}

/// A push button set in a raised collar, facing `n`.
fn button(m: &mut Mesh, at: Vec3, n: Vec3, r: f32, cap: &Mat) {
    m.lathe(&GRIP_HEAD, at - n * 0.002, n, &[[r * 1.55, 0.0], [r * 1.55, 0.0024], [r * 1.25, 0.0034], [r * 1.12, 0.0032], [0.0, 0.0032]], 16, false);
    m.lathe(cap, at, n, &[[r, 0.0], [r, 0.0018], [r * 0.82, 0.0027], [0.0, 0.0029]], 16, false);
}
/// A four-way hat ("castle") switch: a ribbed cone on a boot, facing `n`.
fn hat(m: &mut Mesh, at: Vec3, n: Vec3, r: f32, h: f32) {
    m.lathe(&BOOT, at - n * 0.0015, n, &[[r * 1.6, 0.0], [r * 1.6, 0.0012], [r * 1.25, 0.0026], [r * 0.7, 0.003], [0.0, 0.003]], 16, true);
    // A cone of rings, each a step smaller: the ridges the thumb feels.
    let mut prof = vec![[r * 0.55, 0.0]];
    let steps = 4;
    for k in 0..steps {
        let t0 = k as f32 / steps as f32;
        let t1 = (k as f32 + 1.0) / steps as f32;
        let rr = r * (1.0 - 0.55 * t0);
        prof.push([rr, h * t0 + 0.0004]);
        prof.push([rr, h * t1 - 0.0006]);
        prof.push([r * (1.0 - 0.55 * t1) * 0.92, h * t1]);
    }
    prof.push([0.0, h + 0.0006]);
    m.lathe(&CAP, at, n, &prof, 14, false);
}

// ---------------------------------------------------------------- the stick

/// The grip's spine from the top of the stick (`s0`): straight up, then
/// curving forward into the head.
fn grip_spine(s0: Vec3) -> Vec<Vec3> {
    catmull(&[
        s0, s0 + Vec3::new(0.0, 0.035, -0.002), s0 + Vec3::new(0.0, 0.075, -0.007), s0 + Vec3::new(0.0, 0.108, -0.016),
        s0 + Vec3::new(0.0, 0.132, -0.030), s0 + Vec3::new(0.0, 0.147, -0.047), s0 + Vec3::new(0.0, 0.152, -0.062),
    ], 6)
}
fn bump(t: f32, c: f32, w: f32) -> f32 {
    let x = (t - c) / w;
    if x.abs() >= 1.0 { 0.0 } else { 0.5 + 0.5 * (x * PI).cos() }
}
/// The grip's section at `t` (0 at its collar, 1 at the tip of its head):
/// half width across, depth forward, depth aft.
fn grip_sec(t: f32) -> (f32, f32, f32) {
    let head = smoothstep(0.60, 0.84, t);
    // three finger grooves down the front, under the trigger
    let grooves = if (0.10..0.56).contains(&t) { -0.0022 * (0.5 - 0.5 * ((t - 0.10) / 0.153 * TAU).cos()) } else { 0.0 };
    let a = 0.0148 + 0.0022 * bump(t, 0.36, 0.30) + 0.0068 * head;
    let f = 0.0150 + 0.0012 * bump(t, 0.3, 0.3) + grooves + 0.0115 * head;
    let k = 0.0165 + 0.0055 * bump(t, 0.40, 0.28) + 0.0050 * head;
    // the head domed shut at its tip
    let close = if t > 0.90 { (1.0 - ((t - 0.90) / 0.10).powi(2)).max(0.0).sqrt() } else { 1.0 };
    (a * close, f * close, k * close)
}

struct Grip {
    spine: Vec<Vec3>,
}
impl Grip {
    fn n(&self) -> usize {
        self.spine.len()
    }
    /// The frame at spine index i: the point, across (x), forward.
    fn at(&self, i: usize) -> (Vec3, Vec3, Vec3) {
        let n = self.n();
        let tan = (self.spine[(i + 1).min(n - 1)] - self.spine[i.saturating_sub(1)]).normalize();
        let fwd = tan.cross(Vec3::X).normalize();
        (self.spine[i], Vec3::X, fwd)
    }
    /// A point on the surface at t, angle `a` (0 right, 90 deg forward, 180 left, 270 aft or on top of the head).
    fn spot(&self, t: f32, a_deg: f32) -> Spot {
        let n = self.n();
        let x = t * (n - 1) as f32;
        let i = (x.floor() as usize).min(n - 2);
        let f = x - i as f32;
        let (p0, s, fw0) = self.at(i);
        let (p1, _, fw1) = self.at(i + 1);
        let c = p0.lerp(p1, f);
        let fwd = fw0.lerp(fw1, f).normalize();
        let along = (p1 - p0).normalize();
        let (a, df, dk) = grip_sec(t.min(0.96));
        let ang = a_deg.to_radians();
        let (cx, sy) = se(ang, 2.3);
        let d = if sy > 0.0 { df } else { dk };
        let p = c + s * (cx * a) + fwd * (sy * d);
        let nrm = (s * (ang.cos() / a) + fwd * (ang.sin() / d)).normalize();
        let _ = along;
        Spot { p, n: nrm }
    }
}

/// The stick from its foot: the shaft and the grip with all its switches
/// (one piece: it rolls in the gimbal, which pitches).
fn stick_mesh(m: &mut Mesh) {
    let base = STICK + Vec3::Y * 0.08;
    let s0 = base + Vec3::new(0.0, 0.15, 0.010);
    // The shaft: a black tube, a clamp collar with its two bolts under the grip.
    m.tube(&mt(mat::BLACK, 0.025, 0.025, 0.027), &[STICK + Vec3::Y * 0.02, base, s0 - Vec3::Y * 0.012], &|_| 0.0135, 16, false);
    m.lathe(&ANOD, s0 - Vec3::Y * 0.030, Vec3::Y, &[[0.0150, 0.0], [0.0165, 0.002], [0.0165, 0.016], [0.0150, 0.019], [0.0, 0.019]], 20, false);
    for s in [-1.0f32, 1.0] {
        m.bolt(&STEEL, s0 + Vec3::new(s * 0.0162, -0.020, 0.0), Vec3::X * s, 0.0026);
    }
    // The grip: rings of superelliptic sections along the spine, closed at the head.
    let g = Grip { spine: grip_spine(s0) };
    let n = g.n();
    let seg = 28;
    let mut body: Vec<Vec<SP>> = Vec::new();
    let mut head: Vec<Vec<SP>> = Vec::new();
    for i in 0..n {
        let t = i as f32 / (n - 1) as f32;
        let (c, s, fwd) = g.at(i);
        let (a, df, dk) = grip_sec(t);
        let row: Vec<SP> = (0..=seg).map(|k| {
            let ang = k as f32 / seg as f32 * TAU;
            let (cx, sy) = se(ang, 2.3);
            let d = if sy > 0.0 { df } else { dk };
            (c + s * (cx * a) + fwd * (sy * d), [ang * 0.02, t * 0.16], 0.0)
        }).collect();
        if t <= 0.64 {
            body.push(row.clone());
        }
        if t >= 0.62 {
            head.push(row);
        }
    }
    m.grid(&GRIP, &body, true, true);
    m.grid(&GRIP_HEAD, &head, true, true);
    // The moulded seam down each side, where the grip's two halves meet.
    for side in [0.0f32, 180.0] {
        let pts: Vec<Vec3> = (0..=16).map(|k| { let sp = g.spot(0.04 + 0.86 * k as f32 / 16.0, side); sp.p + sp.n * 0.0002 }).collect();
        m.tube(&CAP, &pts, &|_| 0.0005, 4, false);
    }
    // Top of the head: the pitch and roll trim switch, a ribbed cone.
    let tr = g.spot(0.80, 268.0);
    hat(m, tr.p, tr.n, 0.0050, 0.0075);
    // Forward of it on the left, the A/G weapon release button in its guard ring.
    let wr = g.spot(0.93, 228.0);
    m.lathe(&GRIP_HEAD, wr.p - wr.n * 0.001, wr.n, &[[0.0078, 0.0], [0.0078, 0.0030], [0.0062, 0.0042], [0.0056, 0.0036], [0.0056, 0.0010]], 18, false);
    m.lathe(&CAP, wr.p, wr.n, &[[0.0050, 0.0], [0.0050, 0.0014], [0.0040, 0.0021], [0.0, 0.0023]], 18, false);
    // Beside the trim switch on the left, the sensor control switch: four
    // ridges round a square boss the thumb pushes four ways.
    let sc = g.spot(0.74, 212.0);
    let q = frame(sc.n, Vec3::new(0.0, 0.3, -1.0));
    m.rbox_lod(&BOOT, sc.p + sc.n * 0.0008, Vec3::new(0.0068, 0.0068, 0.0018), 0.0016, q);
    m.rbox_lod(&CAP, sc.p + sc.n * 0.0030, Vec3::new(0.0042, 0.0042, 0.0022), 0.0012, q);
    for k in 0..4 {
        let r = q * Quat::from_rotation_z(k as f32 * FRAC_PI_2);
        m.rbox_lod(&CAP, sc.p + sc.n * 0.0050 + r * Vec3::new(0.0, 0.0030, 0.0), Vec3::new(0.0028, 0.0007, 0.0012), 0.0005, r);
    }
    // To the right of the trim switch, the recce event mark button.
    let ev = g.spot(0.83, 318.0);
    button(m, ev.p, ev.n, 0.0030, &CAP);
    // Low on the left, the weapon select switch: a ribbed slide the thumb
    // pushes forward, aft or in, in its moulded recess.
    let ws = g.spot(0.62, 186.0);
    let q = frame(ws.n, Vec3::Y);
    m.rbox_lod(&BOOT, ws.p - ws.n * 0.0004, Vec3::new(0.0062, 0.0085, 0.0016), 0.0014, q);
    m.rbox_lod(&CAP, ws.p + ws.n * 0.0022, Vec3::new(0.0040, 0.0050, 0.0030), 0.0016, q);
    for k in 0..3 {
        m.rbox_lod(&CAP, ws.p + ws.n * 0.0050 + q * Vec3::new((k as f32 - 1.0) * 0.0022, 0.0, 0.0), Vec3::new(0.0005, 0.0040, 0.0007), 0.0003, q);
    }
    // The trigger: a curved blade hinged under the head, the finger's two-stage lever.
    let tp = g.spot(0.62, 90.0);
    let (_, _, fwd) = g.at(((n - 1) as f32 * 0.55) as usize);
    let prof = vec![
        Vec2::new(-0.002, 0.004), Vec2::new(0.004, 0.003), Vec2::new(0.010, -0.002), Vec2::new(0.0145, -0.010), Vec2::new(0.0155, -0.020),
        Vec2::new(0.0130, -0.029), Vec2::new(0.0088, -0.033), Vec2::new(0.0062, -0.030), Vec2::new(0.0085, -0.024), Vec2::new(0.0090, -0.014),
        Vec2::new(0.0060, -0.007), Vec2::new(0.0010, -0.004), Vec2::new(-0.002, -0.004),
    ];
    let ax = Vec3::new(0.0, fwd.y * 0.3, fwd.z).normalize();
    m.slab(&CAP, &wind(prof, false), &[], tp.p + Vec3::X * 0.0042, ax, Vec3::Y, 0.0084);
    // Under it, the undesignate / nosewheel steering button for the middle finger.
    let ud = g.spot(0.44, 90.0);
    button(m, ud.p, ud.n, 0.0042, &CAP);
    // Low on the front, the paddle switch for the little finger: a long
    // lever on a hinge block, standing just off the grip.
    let pa = g.spot(0.20, 90.0);
    let pt = g.spot(0.31, 90.0);
    let q = frame(pa.n, Vec3::Y);
    m.rbox_lod(&CAP, pt.p + pt.n * 0.0035, Vec3::new(0.0060, 0.0040, 0.0035), 0.0015, frame(pt.n, Vec3::Y));
    m.rbox_lod(&CAP, pa.p + pa.n * 0.0072 - Vec3::Y * 0.004, Vec3::new(0.0090, 0.0240, 0.0018), 0.0016, q * Quat::from_rotation_x(0.10));
    m.rbox_lod(&CAP_RUB, pa.p + pa.n * 0.0092 - Vec3::Y * 0.010, Vec3::new(0.0080, 0.0120, 0.0006), 0.0005, q * Quat::from_rotation_x(0.10));
}

/// The stick (a gimbal at its foot turns fore and aft, the stick in it from
/// side to side) under its rubber boot, on its floor housing.
fn stick(b: &mut Builder) {
    let mut boot = Mesh::default();
    // A ribbed boot over the gimbal, its flange screwed to a raised housing.
    let prof: Vec<[f32; 2]> = (0..=18).map(|i| {
        let t = i as f32 / 18.0;
        [0.060 - 0.042 * t + 0.0055 * (i % 2) as f32 * (1.0 - t * 0.5), t * 0.115]
    }).collect();
    boot.lathe(&BOOT, STICK, Vec3::Y, &prof, 24, true);
    boot.lathe(&GREY_DK, STICK - Vec3::Y * 0.015, Vec3::Y, &[[0.078, 0.0], [0.078, 0.010], [0.072, 0.016], [0.0, 0.016]], 28, false);
    for k in 0..8 {
        let a = k as f32 / 8.0 * TAU + 0.2;
        boot.screw(&SCREW_BLACK, STICK + Vec3::new(a.cos() * 0.070, 0.0012, a.sin() * 0.070), Vec3::Y, 0.0024, k as f32);
    }
    let g = b.add("stick gimbal", G_ENGINE, boot, Anim::hinge(Drive::new(Input::Pitch, 0.20)), STICK, Vec3::X, None);
    let mut st = Mesh::default();
    stick_mesh(&mut st);
    b.add("stick", G_ENGINE, st, Anim::hinge(Drive::new(Input::Roll, -0.22)), STICK, Vec3::Z, Some(g));
    // The housing the gimbal sits in, raised off the floor.
    let mut h = Mesh::default();
    h.rbox_lod(&GREY_DK, Vec3::new(0.0, FLOOR + 0.006, STICK.z), Vec3::new(0.10, 0.012, 0.11), 0.008, Quat::IDENTITY);
    b.fixed("stick housing", G_ENGINE, h);
}

// ---------------------------------------------------------------- the throttles

/// The throttles' slots (x, body frame): the left grip outboard, the right
/// grip inboard, side by side under one hand. The pivot is under the console.
pub(crate) const HTHR_X: [f32; 2] = [-0.360, -0.318];
pub(crate) const HTHR_PIVOT: Vec3 = Vec3::new(0.0, CON_Y - 0.17, -4.70);
/// Where the lever's top is along the console at a throttle input:
/// `pit` hinge angle 0.30 - 0.55 x (the military detent at 0.88).
fn lever_z(x: f32) -> f32 {
    HTHR_PIVOT.z + 0.17 * (0.30 - 0.55 * x).sin()
}

/// One throttle grip, a loft along z of rounded sections, `c` the middle of
/// its foot: `w` half width, the front lower than the back.
fn grip_loft(m: &mut Mesh, c: Vec3, w: f32, h: f32, len: f32, lean: f32) -> Box<dyn Fn(f32, f32) -> Spot> {
    // s from the back (0) to the front (1); a: 0 inboard (+x), 90 up, 180 outboard, 270 down.
    let shape = move |s: f32, a: f32| -> Vec3 {
        let e = (1.0 - (2.0 * s - 1.0).abs().powf(3.2)).max(0.0).powf(1.0 / 3.2);
        let top = h * (1.0 - 0.32 * s.powf(1.4)) + 0.004 * (1.0 - s);
        let bot = 0.004 + 0.012 * smoothstep(0.55, 1.0, s);
        let mid = (top + bot) * 0.5;
        let hh = (top - bot) * 0.5;
        // wider under the palm, the sides leaning in a little at the top
        let ww = w * (0.86 + 0.14 * (s * PI).sin());
        let (cx, sy) = se(a, 3.0);
        let y = mid + hh * sy * e;
        Vec3::new(c.x + ww * cx * e + lean * (y - bot), c.y + y, c.z + len * (0.5 - s) * 1.0)
    };
    let ns = 22;
    let na = 28;
    let rows: Vec<Vec<SP>> = (0..=ns).map(|i| {
        let s = i as f32 / ns as f32;
        (0..=na).map(|k| {
            let a = k as f32 / na as f32 * TAU;
            (shape(s, a), [a * w, s * len], 0.0)
        }).collect()
    }).collect();
    // the back half textured where the palm is, the front smooth
    m.grid(&GRIP, &rows[..=ns / 2 + 1], true, false);
    m.grid(&GRIP_HEAD, &rows[ns / 2..], true, false);
    Box::new(move |s: f32, a_deg: f32| {
        let a = a_deg.to_radians();
        let p = shape(s, a);
        let ds = shape((s + 0.01).min(1.0), a) - shape((s - 0.01).max(0.0), a);
        let da = shape(s, a + 0.02) - shape(s, a - 0.02);
        let n = ds.cross(da).normalize();
        Spot { p, n }
    })
}

/// A throttle lever and its grip (`left`: the outboard one). Returns where
/// the speed brake switch is, on the right grip.
fn throttle(m: &mut Mesh, x: f32, left: bool) -> Option<(Vec3, Vec3)> {
    let piv = Vec3::new(x, HTHR_PIVOT.y, HTHR_PIVOT.z);
    let top = piv + Vec3::Y * 0.236;
    // The lever: a flat bar up through the slot, a boss under the grip.
    m.rbox_lod(&ANOD, piv + Vec3::Y * 0.17, Vec3::new(0.0045, 0.075, 0.011), 0.003, Quat::IDENTITY);
    m.rbox_lod(&ANOD, top - Vec3::Y * 0.004, Vec3::new(0.008, 0.008, 0.016), 0.004, Quat::IDENTITY);
    // The grips lean toward each other a little and sit side by side.
    let (w, h, len, dx) = if left { (0.0150, 0.064, 0.112, -0.002) } else { (0.0185, 0.074, 0.118, 0.002) };
    let c = top + Vec3::new(dx, 0.0, -0.012);
    let on = grip_loft(m, c, w, h, len, if left { 0.04 } else { -0.05 });
    // The finger lift under the front: a curved lever the fingers pull up.
    let f0 = on(0.86, 270.0);
    let lift = catmull(&[f0.p + Vec3::new(0.0, 0.002, 0.010), f0.p + Vec3::new(0.0, -0.008, 0.004), f0.p + Vec3::new(0.0, -0.014, -0.006), f0.p + Vec3::new(0.0, -0.012, -0.016)], 4);
    m.tube(&ANOD, &lift, &|t| 0.0030 + 0.0012 * t, 10, true);
    m.rbox_lod(&CAP_RUB, f0.p + Vec3::new(0.0, -0.0125, -0.0150), Vec3::new(w * 0.6, 0.0035, 0.004), 0.0025, Quat::from_rotation_x(-0.5));
    if left {
        // RAID/FLIR FOV select: a round button on the front top, under the forefinger.
        let r = on(0.84, 120.0);
        button(m, r.p, r.n, 0.0040, &CAP);
        // ATC engage/disengage: low on the front.
        let a = on(0.95, 20.0);
        button(m, a.p, a.n, 0.0036, &CAP);
        // The exterior lights master switch at the very front, a small toggle.
        let e = on(0.99, 100.0);
        m.lathe(&CHROME, e.p, e.n, &[[0.0032, 0.0], [0.0032, 0.0015], [0.0022, 0.0020], [0.0, 0.0021]], 10, false);
        let tip = e.p + e.n * 0.008 + Vec3::Y * 0.003;
        m.tube(&CHROME, &[e.p + e.n * 0.002, tip], &|t| 0.0011 + 0.0004 * t, 8, true);
        None
    } else {
        // Communications: a 4-way hat at the back of the top, inboard, under the thumb.
        let cm = on(0.22, 55.0);
        hat(m, cm.p, cm.n, 0.0042, 0.0060);
        // Cage/uncage below it.
        let cg = on(0.27, 12.0);
        button(m, cg.p, cg.n, 0.0038, &CAP);
        // The throttle designator controller: a square, rubber-topped pad
        // on top, in a raised bezel, the thumb's force stick.
        let td = on(0.46, 74.0);
        let q = frame(td.n, Vec3::NEG_Z);
        m.rbox_lod(&GRIP_HEAD, td.p + td.n * 0.0012, Vec3::new(0.0090, 0.0090, 0.0026), 0.0022, q);
        m.rbox_lod(&BOOT, td.p + td.n * 0.0032, Vec3::new(0.0068, 0.0068, 0.0016), 0.0014, q);
        m.rbox_lod(&CAP_RUB, td.p + td.n * 0.0052, Vec3::new(0.0054, 0.0054, 0.0012), 0.0012, q);
        // The dispense switch forward of it, a little rocker on the top inboard edge.
        let ds = on(0.64, 48.0);
        let q = frame(ds.n, Vec3::NEG_Z);
        m.rbox_lod(&BOOT, ds.p + ds.n * 0.0008, Vec3::new(0.0040, 0.0060, 0.0014), 0.0012, q);
        m.rbox_lod(&CAP, ds.p + ds.n * 0.0030, Vec3::new(0.0028, 0.0042, 0.0018), 0.0012, q * Quat::from_rotation_x(0.25));
        // The antenna elevation thumbwheel standing out of the front of the top.
        let ae = on(0.78, 92.0);
        m.rbox_lod(&BOOT, ae.p, Vec3::new(0.0050, 0.0018, 0.0080), 0.0012, frame(Vec3::Y, Vec3::NEG_Z) * Quat::IDENTITY);
        m.lathe(&CAP_RUB, ae.p + Vec3::new(-0.0025, 0.0020, 0.0), Vec3::X, &[[0.0, 0.0], [0.0062, 0.0], [0.0066, 0.0006], [0.0066, 0.0044], [0.0062, 0.0050], [0.0, 0.0050]], 18, false);
        // The speed brake switch: a slide low on the inboard side (a piece of its own).
        let sb = on(0.48, -18.0);
        m.rbox_lod(&BOOT, sb.p, Vec3::new(0.0026, 0.0040, 0.0120), 0.0014, frame(sb.n, Vec3::Y));
        Some((sb.p + sb.n * 0.0016, sb.n))
    }
}

/// The speed brake switch's thumb slide (it moves aft as the brake comes out).
fn speedbrake_slide(m: &mut Mesh, at: Vec3, n: Vec3) {
    let q = frame(n, Vec3::Y);
    m.rbox_lod(&CAP, at + n * 0.0020, Vec3::new(0.0036, 0.0055, 0.0030), 0.0016, q);
    for k in 0..3 {
        m.rbox_lod(&CAP, at + n * 0.0050 + q * Vec3::new((k as f32 - 1.0) * 0.0022, 0.0, 0.0), Vec3::new(0.0005, 0.0045, 0.0007), 0.0003, q);
    }
}

fn throttles(b: &mut Builder) {
    let mut right = None;
    for (k, &x) in HTHR_X.iter().enumerate() {
        let mut t = Mesh::default();
        let sb = throttle(&mut t, x, k == 0);
        let piv = Vec3::new(x, HTHR_PIVOT.y, HTHR_PIVOT.z);
        let piece = b.add("throttle", G_ENGINE, t, Anim::hinge(Drive::new(Input::Throttle, -0.55).offset(0.30)), piv, Vec3::X, None);
        // (on the front of the top of the grip, where the hand pushes it)
        b.pieces[piece].hotspot = Some(Hotspot::wheel(Vec3::new(0.0, 0.236 + if k == 0 { 0.050 } else { 0.060 }, -0.050), 0.020, "throttle_up", "throttle_down"));
        if let Some(s) = sb {
            right = Some((piece, s));
        }
    }
    if let Some((parent, (at, n))) = right {
        let mut s = Mesh::default();
        speedbrake_slide(&mut s, at, n);
        let piece = b.add("speed brake switch", G_ENGINE, s, Anim::slide(Drive::new(Input::Speedbrake, 0.009).offset(-0.0045), Vec3::Z), at, Vec3::X, Some(parent));
        b.pieces[piece].hotspot = Some(Hotspot::click(n * 0.009, 0.010, "speedbrake"));
    }
}

/// The throttle quadrant on the left console: the housing, its two slots
/// with brush seals, the detent legends, the MIL gate and the friction lever.
pub(super) fn quadrant(m: &mut Mesh, f: &Face, u0: f32, u1: f32, v0: f32, v1: f32) {
    let (cu, cv) = ((u0 + u1) * 0.5, (v0 + v1) * 0.5);
    m.rbox_lod(&BLK, f.at_h(cu, cv, 0.012), Vec3::new((u1 - u0) * 0.5, (v1 - v0) * 0.5, 0.012), 0.008, f.rot());
    let g = f.sub(0.0, 0.0, 0.024);
    let sgn = if f.ax.x > 0.0 { 1.0 } else { -1.0 };
    // (v runs forward along the console: v = -z)
    let (zi, zm) = (lever_z(0.0), lever_z(1.0));
    let (va, vb) = (-(zi + 0.034), -(zm - 0.022));
    for x in HTHR_X {
        let u = sgn * x;
        m.rbox_lod(&mt(mat::BLACK, 0.004, 0.004, 0.004), g.at_h(u, (va + vb) * 0.5, 0.0003), Vec3::new(0.0055, (vb - va) * 0.5, 0.0004), 0.0003, g.rot());
        // the brush seals either side of the slot
        for s in [-1.0f32, 1.0] {
            m.rbox_lod(&mt(mat::FABRIC, 0.02, 0.02, 0.022), g.at_h(u + s * 0.0035, (va + vb) * 0.5, 0.0008), Vec3::new(0.0012, (vb - va) * 0.5, 0.0008), 0.0006, g.rot());
        }
    }
    // The MIL detent: a raised gate across both slots that the levers ride over, its edge white.
    let vmil = -lever_z(0.88);
    let ul = sgn * HTHR_X[0];
    let ur = sgn * HTHR_X[1];
    let (ua, ub) = (ul.min(ur) - 0.010, ul.max(ur) + 0.010);
    for (k, s) in [(0, "OFF"), (1, "IDLE"), (2, "MIL"), (3, "MAX")] {
        let v = [-(zi + 0.022), -zi, vmil, -zm + 0.010][k];
        word(m, &g, ub + 0.020, v, 0.0034, s);
        m.rbox_lod(&INK, g.at_h(ub + 0.0055, v, 0.0004), Vec3::new(0.0030, 0.0005, 0.0003), 0.0002, g.rot());
    }
    m.rbox_lod(&GREY_DK, g.at_h((ua + ub) * 0.5, vmil + 0.004, 0.0012), Vec3::new((ub - ua) * 0.5, 0.0016, 0.0012), 0.0008, g.rot());
    // The friction lever inboard of the right throttle, in its own short slot.
    let fu = ub + 0.004;
    let fv = vmil - 0.040;
    m.rbox_lod(&mt(mat::BLACK, 0.004, 0.004, 0.004), g.at_h(fu, fv, 0.0003), Vec3::new(0.0030, 0.028, 0.0004), 0.0003, g.rot());
    let base = g.at_h(fu, fv - 0.012, 0.0);
    let tip = base + g.n() * 0.034 + g.ay * 0.006;
    m.tube(&ANOD, &[base, tip], &|_| 0.0026, 8, false);
    m.lathe(&KNOB, tip, (tip - base).normalize(), &[[0.0, -0.002], [0.0065, -0.002], [0.0072, 0.004], [0.0060, 0.010], [0.0, 0.011]], 14, true);
    // Screws round the housing's top.
    for (du, dv) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        m.screw(&SCREW_BLACK, g.at(cu + du * ((u1 - u0) * 0.5 - 0.006), cv + dv * ((v1 - v0) * 0.5 - 0.006)), g.n(), 0.0020, du * 3.0 + dv);
    }
}

// ---------------------------------------------------------------- the left vertical console's handles

/// The landing gear handle on the LDG GEAR panel `w` (its slot at (u, v)):
/// a lever out of the slot ending in a wheel-shaped knob with a red lamp in
/// it, sliding down for DN.
pub(super) fn gear_handle(b: &mut Builder, w: &Face) {
    let mut gh = Mesh::default();
    let root = w.at_h(0.0, 0.0, -0.004);
    let arm_end = w.at_h(0.0, 0.0, 0.056);
    // A flat lever, thicker at its root, a collar where it leaves the slot.
    gh.rbox_lod(&STEEL, (root + arm_end) * 0.5, Vec3::new(0.0038, 0.0060, 0.030), 0.0025, w.rot());
    gh.lathe(&ANOD, w.at_h(0.0, 0.0, 0.002), w.n(), &[[0.0075, 0.0], [0.0075, 0.004], [0.0060, 0.006], [0.0, 0.006]], 14, false);
    // The wheel: a white tyre with moulded treads round a red lens hub,
    // its axle across the panel.
    let c = arm_end + w.n() * 0.010;
    let ax = w.ax;
    let prof = [[0.0, -0.0125], [0.012, -0.0125], [0.0175, -0.0120], [0.0200, -0.0090], [0.0205, 0.0], [0.0200, 0.0090], [0.0175, 0.0120], [0.012, 0.0125], [0.0, 0.0125]];
    gh.lathe(&WHITE_PL, c, ax, &prof, 28, true);
    for k in 0..18 {
        let a = k as f32 / 18.0 * TAU;
        let d = Quat::from_axis_angle(ax, a) * w.n();
        gh.rbox_lod(&WHITE_PL, c + d * 0.0203, Vec3::new(0.0105, 0.0016, 0.0012), 0.0006, Quat::from_mat3(&glam::Mat3::from_cols(ax, ax.cross(d), d)));
    }
    for s in [-1.0f32, 1.0] {
        gh.lathe(&GEAR_LAMP, c + ax * s * 0.0118, ax * s, &[[0.0090, 0.0], [0.0090, 0.0012], [0.0060, 0.0022], [0.0, 0.0025]], 18, false);
    }
    let piece = b.add("gear handle", G_ENGINE, gh, Anim::slide(Drive::new(Input::GearHandle, -0.028), w.ay), w.o, Vec3::X, None);
    b.pieces[piece].hotspot = Some(Hotspot::click(c - w.o, 0.021, "gear"));
}

/// The emergency and parking brake handle (lower left, the EMERG BRK panel
/// `f`): a broad oval T handle pulled out to set, turned and pulled for PARK.
pub(super) fn brake_handle(b: &mut Builder, f: &Face) {
    let mut ph = Mesh::default();
    ph.tube(&STEEL, &[f.at_h(0.0, 0.0, -0.004), f.at_h(0.0, 0.0, 0.026)], &|_| 0.0042, 12, false);
    ph.lathe(&ANOD, f.at_h(0.0, 0.0, 0.004), f.n(), &[[0.0065, 0.0], [0.0065, 0.004], [0.0050, 0.006], [0.0, 0.006]], 12, false);
    // The grip: a flattened oval bar across, ridged on its pulling face, EMERG and PARK on it.
    let c = f.at_h(0.0, 0.0, 0.032);
    let ring: Vec<Vec<SP>> = (0..=24).map(|i| {
        let t = i as f32 / 24.0;
        let x = (t - 0.5) * 0.068;
        let hh = 0.0085 * (1.0 - (2.0 * t - 1.0).powi(6)).max(0.0).sqrt() + 0.0005;
        (0..=16).map(|k| {
            let a = k as f32 / 16.0 * TAU;
            let (cx, sy) = se(a, 2.6);
            (c + f.ax * x + f.ay * (hh * sy) + f.n() * (0.0070 * cx * (hh / 0.009).min(1.0)), [a * 0.01, x], 0.0)
        }).collect()
    }).collect();
    ph.grid(&mt(mat::PLASTIC, 0.030, 0.030, 0.032), &ring, true, false);
    let g = f.sub(0.0, 0.0, 0.0395);
    word(&mut ph, &g, 0.0, 0.0012, 0.0030, "EMERG");
    word(&mut ph, &g, 0.0, -0.0042, 0.0030, "PARK");
    let piece = b.add("parking brake handle", G_ENGINE, ph, Anim::slide(Drive::new(Input::ParkingBrake, 0.03), f.n()), f.o, Vec3::X, None);
    b.pieces[piece].hotspot = Some(Hotspot::click(f.n() * 0.034, 0.018, "parking_brake"));
}

/// The arresting hook handle on the right vertical panel `f`: a lever in a
/// vertical slot with an L-shaped hook grip and the HOOK light above it.
/// (No hook is simulated: the handle stays UP.)
pub(super) fn hook_handle(m: &mut Mesh, f: &Face) {
    m.rbox_lod(&BLK, f.at_h(0.0, 0.0, 0.0006), Vec3::new(0.0055, 0.040, 0.0008), 0.0004, f.rot());
    let root = f.at_h(0.0, 0.030, -0.002);
    let out = f.at_h(0.0, 0.030, 0.040);
    m.rbox_lod(&STEEL, (root + out) * 0.5, Vec3::new(0.0035, 0.0055, 0.021), 0.0022, f.rot());
    // The grip: a black bar bent down like a hook's shank, a ball at its end.
    let pts = catmull(&[out - f.n() * 0.004, out + f.n() * 0.004, out + f.n() * 0.012 - f.ay * 0.008, out + f.n() * 0.013 - f.ay * 0.032], 5);
    m.tube(&KNOB, &pts, &|t| 0.0068 - 0.0010 * t, 14, true);
    m.dome(&KNOB, out + f.n() * 0.013 - f.ay * 0.032, -f.ay, 0.0062, 0.004, 12, 0.0);
    word(m, &f.sub(0.0, 0.052, 0.0), 0.0, 0.0, 0.0034, "HOOK");
    let lf = f.sub(0.0, 0.066, 0.0);
    m.rbox_lod(&BEZEL, lf.at_h(0.0, 0.0, 0.0025), Vec3::new(0.012, 0.0065, 0.0025), 0.0012, lf.rot());
    m.rbox_lod(&mt(mat::PLASTIC, 0.02, 0.02, 0.02), lf.at_h(0.0, 0.0, 0.0050), Vec3::new(0.0100, 0.0050, 0.0004), 0.0003, lf.rot());
    rect(m, &legend_mat(style::BUTTON, sid("HOOK"), Vec3::new(0.03, 0.02, 0.02)), lf.at_h(0.0, 0.0, 0.0059), lf.ax, lf.ay, 0.0095, 0.0045);
}

// ---------------------------------------------------------------- rudder pedals

/// The rudder pedals, hung from a cross tube under the panel: each a frame
/// arm and a broad pedal with a ribbed tread, its toe brake hinged with it.
fn pedals(b: &mut Builder, adj: f32) {
    for s in [-1.0f32, 1.0] {
        let mut p = Mesh::default();
        let pv = Vec3::new(s * 0.125, 0.40, -5.66 + adj);
        let pc = Vec3::new(s * 0.125, 0.235, -5.60 + adj);
        // the arm: a box section, tapering, with a lightening hole's rim
        let dir = (pc - pv).normalize();
        let arm_q = Quat::from_rotation_arc(Vec3::NEG_Y, dir);
        p.rbox_lod(&GREY_DK, (pv + pc) * 0.5 + Vec3::new(0.0, 0.0, 0.004), Vec3::new(0.012, (pc - pv).length() * 0.5, 0.008), 0.004, arm_q);
        p.lathe(&STEEL, pv - Vec3::X * 0.016, Vec3::X, &[[0.0, 0.0], [0.016, 0.0], [0.016, 0.032], [0.0, 0.032]], 14, false);
        let tilt = Quat::from_rotation_x(-0.42);
        // the pedal plate with a raised rim
        p.rbox_lod(&GREY_DK, pc + Vec3::new(0.0, 0.0, 0.012), Vec3::new(0.050, 0.080, 0.008), 0.006, tilt);
        let face = Face::new(pc + tilt * Vec3::new(0.0, 0.0, 0.020), Vec3::X, tilt * Vec3::Y);
        p.rbox_lod(&GREY_DK, face.at_h(0.0, -0.078, 0.004), Vec3::new(0.050, 0.004, 0.006), 0.003, face.rot());
        for e in [-1.0f32, 1.0] {
            p.rbox_lod(&GREY_DK, face.at_h(e * 0.047, 0.0, 0.0025), Vec3::new(0.003, 0.078, 0.0035), 0.002, face.rot());
        }
        // ribbed rubber tread: bars across, the toe brake part above a gap
        for k in 0..11 {
            let v = -0.064 + k as f32 * 0.0128;
            if (0.020..0.030).contains(&v) {
                continue;
            }
            p.rbox_lod(&TREAD, face.at_h(0.0, v, 0.0018), Vec3::new(0.040, 0.0038, 0.0018), 0.0012, face.rot());
        }
        // the heel rest under it
        p.rbox_lod(&GREY_DK, pc + Vec3::new(0.0, -0.078, 0.036), Vec3::new(0.052, 0.012, 0.006), 0.004, Quat::from_rotation_x(0.6));
        let piece = b.add("rudder pedal", G_ENGINE, p, Anim::hinge2(Drive::new(Input::Yaw, s * 0.16), Drive::new(Input::Brake(s), 0.14)), pv, Vec3::X, None);
        // The lower half of the tread is what shows below the panel's lip.
        let pad = pc + Vec3::new(0.0, 0.003, 0.021) + tilt * Vec3::new(0.0, -0.035, 0.002);
        b.pieces[piece].hotspot = Some(Hotspot::hold(pad - pv, 0.038, if s < 0.0 { "brake_left" } else { "brake_right" }));
    }
    let mut pb = Mesh::default();
    pb.tube(&GREY_DK, &[Vec3::new(-0.20, 0.40, -5.66 + adj), Vec3::new(0.20, 0.40, -5.66 + adj)], &|_| 0.014, 12, true);
    pb.rbox_lod(&GREY_DK, Vec3::new(0.0, 0.42, -5.75 + adj), Vec3::new(0.22, 0.04, 0.10), 0.01, Quat::IDENTITY);
    for s in [-1.0f32, 1.0] {
        pb.bolt(&STEEL, Vec3::new(s * 0.205, 0.40, -5.66 + adj), Vec3::X * s, 0.006);
    }
    b.fixed("pedal box", G_ENGINE, pb);
}

pub(super) fn controls(b: &mut Builder) {
    stick(b);
    throttles(b);
    pedals(b, 0.12);
}

// ---------------------------------------------------------------- the seat

/// Points on the seat: `a` forward of the reference point along the pan,
/// `h` above it, x across; `b` up the back.
fn pan(x: f32, a: f32, h: f32) -> Vec3 {
    SRP + Vec3::new(x, a * 0.10 + h, -a)
}
fn back_dir() -> Vec3 {
    Vec3::new(0.0, 1.0, 0.24).normalize()
}
fn back(x: f32, b: f32, h: f32) -> Vec3 {
    let up = back_dir();
    let fwd = Vec3::new(0.0, up.z, -up.y);
    SRP + Vec3::X * x + up * b + fwd * h
}

/// The SJU-17 (NACES) seat: the bucket and its side plates, the survival
/// kit and cushions, the harness, the headbox with the parachute container
/// and canopy breakers, and the handles in yellow and black.
pub(super) fn seat(m: &mut Mesh) {
    let up = back_dir();
    let tilt = Quat::from_rotation_arc(Vec3::Y, up);
    let pan_rot = Quat::from_rotation_x(0.10);
    for s in [-1.0f32, 1.0] {
        // The bucket's side plates, their top edges rolled, a row of rivets.
        m.rbox_lod(&SEAT_GREY, pan(s * 0.232, 0.22, -0.055), Vec3::new(0.008, 0.11, 0.25), 0.004, pan_rot);
        m.rbox_lod(&SEAT_GREY, back(s * 0.222, 0.30, -0.045), Vec3::new(0.008, 0.33, 0.05), 0.004, tilt);
        m.tube(&SEAT_GREY, &[pan(s * 0.232, -0.02, 0.058), pan(s * 0.232, 0.46, 0.058)], &|_| 0.008, 10, true);
        for k in 0..9 {
            m.screw(&SCREW_PAINT, pan(s * 0.2405, 0.02 + k as f32 * 0.05, 0.0), Vec3::X * s, 0.0020, k as f32 + s);
        }
        // The guide rails behind.
        m.rbox_lod(&GREY_DK, back(s * 0.13, 0.48, -0.17), Vec3::new(0.018, 0.55, 0.022), 0.005, tilt);
    }
    // Survival kit under the pan cushion; the cushions; the back plate.
    m.rbox_lod(&CUSHION_DK, pan(0.0, 0.22, -0.10), Vec3::new(0.21, 0.06, 0.23), 0.02, pan_rot);
    m.rbox_lod(&CUSHION, pan(0.0, 0.23, -0.028), Vec3::new(0.212, 0.030, 0.225), 0.022, pan_rot);
    m.rbox_lod(&CUSHION, back(0.0, 0.17, 0.028), Vec3::new(0.19, 0.14, 0.028), 0.022, tilt);
    m.rbox_lod(&CUSHION, back(0.0, 0.47, 0.024), Vec3::new(0.18, 0.15, 0.026), 0.022, tilt);
    m.rbox_lod(&SEAT_GREY, back(0.0, 0.32, -0.02), Vec3::new(0.215, 0.33, 0.012), 0.006, tilt);
    // The headbox: the parachute container, the headpad, the inertia reel's
    // housing under it, the two canopy breakers on top.
    m.rbox_lod(&SEAT_BLK, back(0.0, 0.79, -0.075), Vec3::new(0.180, 0.17, 0.105), 0.035, tilt);
    m.rbox_lod(&CUSHION_DK, back(0.0, 0.74, 0.036), Vec3::new(0.110, 0.095, 0.034), 0.026, tilt);
    m.rbox_lod(&SEAT_GREY, back(0.0, 0.60, -0.050), Vec3::new(0.150, 0.035, 0.070), 0.012, tilt);
    for s in [-1.0f32, 1.0] {
        m.lathe(&STEEL, back(s * 0.11, 0.955, -0.06), up, &[[0.012, 0.0], [0.012, 0.010], [0.007, 0.028], [0.0, 0.048]], 12, false);
        // the stowed pitot tubes on the headbox's sides
        m.tube(&ALU_DK, &[back(s * 0.182, 0.70, -0.10), back(s * 0.184, 0.88, -0.10)], &|_| 0.006, 10, true);
        // warning placards on its sides
        let c = back(s * 0.181, 0.80, -0.03);
        let f = Face::new(c, -Vec3::Z * s, up);
        rect(m, &legend_mat(style::RED_PLACARD, sid("EJECTION SEAT"), SEAT_BLK.col), c + Vec3::X * s * 0.0005, f.ax, f.ay, 0.045, 0.012);
    }
    // Harness: shoulder straps down the back onto the pan, lap belts, fittings.
    for s in [-1.0f32, 1.0] {
        let sh: Vec<Vec3> = catmull(&[back(s * 0.07, 0.66, 0.05), back(s * 0.075, 0.50, 0.054), back(s * 0.09, 0.26, 0.060), back(s * 0.11, 0.08, 0.06), pan(s * 0.14, 0.05, 0.004), pan(s * 0.15, 0.14, 0.003)], 5);
        super::pit::strap(m, &WEB, &sh, 0.044, &|p| if p.y > SRP.y + 0.04 { Vec3::new(0.0, up.z, -up.y) } else { Vec3::Y });
        let end = pan(s * 0.15, 0.15, 0.006);
        m.rbox_lod(&ALU, end, Vec3::new(0.022, 0.005, 0.03), 0.003, pan_rot);
        m.rbox_lod(&STEEL, end + Vec3::new(0.0, 0.004, -0.032), Vec3::new(0.02, 0.004, 0.006), 0.002, pan_rot);
        let lap: Vec<Vec3> = catmull(&[pan(s * 0.235, 0.06, 0.03), pan(s * 0.22, 0.10, 0.004), pan(s * 0.17, 0.24, 0.002), pan(s * 0.10, 0.30, 0.002)], 5);
        super::pit::strap(m, &WEB, &lap, 0.05, &|_| Vec3::Y);
        m.rbox_lod(&ALU, pan(s * 0.09, 0.31, 0.006), Vec3::new(0.025, 0.005, 0.02), 0.003, pan_rot);
        // Leg restraint lines: red, from the floor to the front of the seat.
        let leg: Vec<Vec3> = catmull(&[Vec3::new(s * 0.20, FLOOR + 0.005, -4.92), Vec3::new(s * 0.21, FLOOR + 0.04, -4.88), pan(s * 0.205, 0.46, -0.05), pan(s * 0.20, 0.40, 0.004)], 5);
        super::pit::strap(m, &WEB_RED, &leg, 0.022, &|p| if p.z < -4.86 { Vec3::new(0.0, 0.3, 1.0).normalize() } else { Vec3::Y });
        m.lathe(&mt(mat::PLASTIC, 0.05, 0.25, 0.08), pan(s * 0.19, 0.40, 0.008), Vec3::Y, &[[0.016, 0.0], [0.016, 0.004], [0.010, 0.004], [0.010, 0.0]], 16, false);
    }
    // The ejection control handle: a loop, yellow and black, standing up
    // out of its housing on the front of the pan between the legs.
    let c = pan(0.0, 0.468, -0.012);
    m.rbox_lod(&SEAT_BLK, c + Vec3::new(0.0, -0.010, 0.004), Vec3::new(0.062, 0.014, 0.022), 0.006, Quat::IDENTITY);
    let loop_: Vec<Vec3> = (0..=24).map(|i| {
        let a = PI * i as f32 / 24.0;
        // a squarish loop: flat on top for the fingers
        let (cx, sy) = se(a, 3.2);
        c + Vec3::new(-0.046 * cx, 0.050 * sy, -0.010 * sy)
    }).collect();
    m.tube(&rings(0.012), &loop_, &|_| 0.0072, 12, true);
    m.tube(&rings(0.012), &[c + Vec3::new(-0.046, -0.004, 0.0), c + Vec3::new(-0.046, 0.002, 0.0)], &|_| 0.0072, 12, false);
    // The SAFE/ARMED handle forward on the right armrest: a lever, rotated
    // aft and down (armed), its yellow and black face toward the pilot.
    let sa = pan(0.242, 0.40, 0.068);
    m.rbox_lod(&SEAT_BLK, sa + Vec3::new(0.0, -0.006, 0.0), Vec3::new(0.012, 0.010, 0.020), 0.004, pan_rot);
    let lever = Quat::from_rotation_x(-0.35);
    m.rbox_lod(&stripes(0.006, false), sa + Vec3::new(0.0, 0.010, 0.012), Vec3::new(0.010, 0.010, 0.030), 0.004, lever);
    // The manual override handle just aft of it, the same colours.
    let mo = pan(0.244, 0.25, 0.064);
    m.rbox_lod(&SEAT_BLK, mo + Vec3::new(0.0, -0.006, 0.0), Vec3::new(0.010, 0.008, 0.030), 0.004, pan_rot);
    m.tube(&rings(0.008), &catmull(&[mo + Vec3::new(0.0, 0.0, 0.035), mo + Vec3::new(0.004, 0.012, 0.010), mo + Vec3::new(0.004, 0.014, -0.020), mo + Vec3::new(0.0, 0.006, -0.040)], 4), &|_| 0.0055, 10, true);
    // On the left: the shoulder harness lock/unlock handle and, forward of
    // it, the seat bucket position switch.
    let sh = pan(-0.244, 0.20, 0.060);
    m.rbox_lod(&SEAT_BLK, sh, Vec3::new(0.008, 0.008, 0.022), 0.003, pan_rot);
    m.tube(&KNOB, &[sh + Vec3::new(-0.002, 0.004, 0.0), sh + Vec3::new(-0.006, 0.030, -0.010)], &|_| 0.0042, 10, false);
    m.dome(&KNOB, sh + Vec3::new(-0.006, 0.030, -0.010), Vec3::new(-0.2, 1.0, -0.3), 0.0070, 0.006, 12, 0.0);
    let bs = pan(-0.244, 0.34, 0.055);
    m.rbox_lod(&SEAT_BLK, bs, Vec3::new(0.008, 0.012, 0.016), 0.003, pan_rot);
    m.tube(&CHROME, &[bs + Vec3::new(-0.006, 0.002, 0.0), bs + Vec3::new(-0.012, 0.014, 0.0)], &|t| 0.0018 + 0.0006 * t, 8, true);
    // The oxygen and comm hose from the seat's left, drooping over the console.
    let hose = catmull(&[pan(-0.22, 0.05, 0.05), pan(-0.24, 0.12, 0.10), Vec3::new(-0.26, CON_Y + 0.025, -4.38), Vec3::new(-0.30, CON_Y + 0.018, -4.25), Vec3::new(-0.36, CON_Y + 0.03, -4.10)], 8);
    m.tube(&HOSE, &hose, &|_| 0.011, 12, true);
}
