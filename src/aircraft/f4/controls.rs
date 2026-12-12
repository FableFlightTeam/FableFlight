//! What the F-4E's pilot handles, modelled for the Phantom alone (no longer
//! borrowed from the Hornet): the control stick with its B-8-type grip, the
//! two throttles with their grips and switches, the quadrant and the engine
//! control panels either side of it, the slats/flaps control on the left
//! wall, the canopy control, the wheel-shaped landing gear handle, the
//! EMER BRAKE handle and the hook handle, and the rudder pedals.
//!
//! References (shapes and positions; sizes are estimates scaled from them
//! against the 2.25 in engine dials and the 5 in ADI case):
//! - Heatblur F-4E manual, pilot cockpit pages (stick, throttles, left
//!   console, left wall, left and right sub-panels):
//!   https://f4.manuals.heatblur.se/cockpit/pilot/overview.html
//! - Deutsches Museum Flugwerft Schleissheim F-4E front cockpit photograph,
//!   https://commons.wikimedia.org/wiki/File:Phantom_II_Cockpit.jpg
//!
//! Body frame: +X right, +Y up, -Z forward.
use super::*;
use crate::aircraft::b747::deck::{legend_mat, rect, sid, style, Face};
use crate::aircraft::fa18::pit as hp;
use crate::aircraft::Hotspot;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

// ---------------------------------------------------------------- materials

/// The grips' black moulding, a little worn to a sheen.
pub(super) const GRIP: Mat = mt(mat::PLASTIC, 0.030, 0.030, 0.032);
/// The checkered (knurled) side panels of the stick grip.
const GRIP_KNURL: Mat = mt(mat::PLASTIC, 0.026, 0.026, 0.028).pat(pat::KNURL);
/// Black paint over metal: rubs through to bare metal where hands go (`wear`).
pub(super) const BLACK_PAINT: Mat = mt(mat::PAINT, 0.022, 0.022, 0.024);
const SHAFT: Mat = mt(mat::SATIN, 0.050, 0.051, 0.054);
const BOOT: Mat = mt(mat::RUBBER, 0.024, 0.024, 0.026);
const RED_BTN: Mat = mt(mat::PLASTIC, 0.42, 0.035, 0.03);
const RIM: Mat = mt(mat::STEEL, 0.45, 0.46, 0.47);
const PADDLE: Mat = mt(mat::PAINT, 0.30, 0.31, 0.33);
/// The gear handle's wheel: translucent red, lit from inside when the gear disagrees.
const GEAR_RED: Mat = mt(mat::LAMP, 0.85, 0.06, 0.04).x(lamp::ANNUNC);
const PEDAL_GREY: Mat = mt(mat::PAINT, 0.20, 0.205, 0.215);
const TREAD: Mat = mt(mat::RUBBER, 0.028, 0.028, 0.030);

// ---------------------------------------------------------------- where things are

/// Height of the floor and of the consoles' tops (in step with pit.rs).
pub(super) const FLOOR: f32 = 0.24;
pub(super) const CON_Y: f32 = 0.495;
/// The stick's pivot, under its boot in the floor.
pub(super) const STICK: Vec3 = Vec3::new(0.0, FLOOR + 0.02, -5.54);
/// The throttles' slots (outboard = left engine, inboard = right engine) and their pivot under the console.
pub(super) const THR_X: [f32; 2] = [-0.372, -0.326];
pub(super) const THR_PIVOT: Vec3 = Vec3::new(0.0, CON_Y - 0.17, -5.25);
/// How far each throttle leans aft of upright: OFF, IDLE, and the throttle travel to MAX (rad).
const THR_OFF: f32 = 0.40;
const THR_IDLE: f32 = 0.30;
const THR_TRAVEL: f32 = 0.55;
/// Where along the slot (z) each detent is, at the quadrant's top.
pub(super) fn thr_slot_z(angle: f32) -> f32 {
    THR_PIVOT.z + (CON_Y - THR_PIVOT.y) * angle.tan()
}
/// The throttle angle for a throttle input (the F-4's: military power at 0.88, maximum afterburner at 1).
fn thr_angle(input: f32) -> f32 {
    THR_IDLE - THR_TRAVEL * input
}

// ---------------------------------------------------------------- shapes

/// A loft of horizontal superellipse sections, from the bottom up: each
/// (centre, half width across, half depth fore and aft, exponent). `bump`
/// pushes a point out along its section's normal (finger grooves).
pub(super) fn loft(m: &mut Mesh, mm: &Mat, secs: &[(Vec3, f32, f32, f32)], n: usize, bump: &dyn Fn(f32, f32) -> f32, caps: bool) {
    let start = m.v.len();
    let ring = |s: &(Vec3, f32, f32, f32), y: f32| -> Vec<SP> {
        let (c, hx, hz, p) = *s;
        (0..=n).map(|k| {
            let a = k as f32 / n as f32 * TAU;
            let (ca, sa) = (a.cos(), a.sin());
            let e = 2.0 / p;
            let x = hx * ca.signum() * ca.abs().powf(e);
            let z = hz * sa.signum() * sa.abs().powf(e);
            let out = Vec3::new(x / hx.max(1e-5), 0.0, z / hz.max(1e-5)).normalize_or_zero();
            let b = bump(y, a);
            (c + Vec3::new(x, 0.0, z) + out * b, [a * (hx + hz) * 0.5, y], 0.0)
        }).collect()
    };
    let rows: Vec<Vec<SP>> = secs.iter().map(|s| ring(s, s.0.y)).collect();
    m.grid(mm, &rows, true, false);
    if caps {
        for (i, d) in [(0usize, -1.0f32), (rows.len() - 1, 1.0)] {
            let r: Vec<Vec3> = rows[i][..n].iter().map(|s| s.0).collect();
            m.fan(mm, secs[i].0, &r, Vec3::Y * d);
        }
    }
    let _ = start;
}

/// Mark the vertices from `start` on as worn by `f(position)` (0 none .. 1
/// rubbed through: plane.wgsl chips PAINT and SATIN by it).
pub(super) fn wear_from(m: &mut Mesh, start: usize, f: &dyn Fn(Vec3) -> f32) {
    for v in &mut m.v[start..] {
        v.mat[2] = f(Vec3::from(v.pos)).clamp(0.0, 1.0);
    }
}

/// A flat bar of rectangular section along a polyline (a lever, a paddle):
/// `w` across (along `side`), `t` thick.
fn bar(m: &mut Mesh, mm: &Mat, pts: &[Vec3], side: Vec3, w: f32, t: f32) {
    for p in pts.windows(2) {
        let d = p[1] - p[0];
        let len = d.length();
        let f = d / len;
        let s = (side - f * side.dot(f)).normalize();
        let rot = Quat::from_mat3(&glam::Mat3::from_cols(s, f, s.cross(f)));
        m.rbox(mm, (p[0] + p[1]) * 0.5, Vec3::new(w * 0.5, len * 0.5 + t * 0.3, t * 0.5), t * 0.45, rot);
    }
}

/// A round push button: a bright rim, the cap standing out of it.
fn button(m: &mut Mesh, c: Vec3, n: Vec3, r: f32, cap: &Mat) {
    m.lathe(&RIM, c, n, &[[r * 1.55, 0.0], [r * 1.55, r * 0.35], [r * 1.2, r * 0.55], [r * 1.1, r * 0.45]], 14, false);
    m.lathe(cap, c, n, &[[r, 0.0], [r, r * 0.85], [r * 0.85, r * 1.0], [0.0, r * 1.05]], 14, false);
}

// ---------------------------------------------------------------- the stick

/// The grip's surface: height `y` above its foot (0 .. 0.150 m), angle `a`
/// round it (0 = right, PI/2 = aft). Keyframes from the Heatblur pilot_stick
/// view: a slim neck over a ribbed collar, the palm swelling, the head
/// overhanging forward for the trigger finger.
fn grip_sec(y: f32) -> (f32, f32, f32, f32) {
    // y, forward offset of the centre, half width, half depth, exponent
    const K: [[f32; 5]; 10] = [
        [0.000, 0.000, 0.0150, 0.0165, 2.2],
        [0.014, 0.000, 0.0158, 0.0180, 2.3],
        [0.032, 0.002, 0.0168, 0.0220, 2.5],
        [0.058, 0.004, 0.0178, 0.0248, 2.6],
        [0.084, 0.007, 0.0182, 0.0255, 2.6],
        [0.104, 0.011, 0.0185, 0.0268, 2.6],
        [0.122, 0.017, 0.0188, 0.0295, 2.5],
        [0.136, 0.020, 0.0178, 0.0292, 2.4],
        [0.145, 0.020, 0.0145, 0.0240, 2.2],
        [0.150, 0.018, 0.0060, 0.0110, 2.0],
    ];
    let i = K.iter().position(|k| k[0] >= y).unwrap_or(K.len() - 1).max(1);
    let (a, b) = (K[i - 1], K[i]);
    let t = ((y - a[0]) / (b[0] - a[0]).max(1e-6)).clamp(0.0, 1.0);
    let t = t * t * (3.0 - 2.0 * t);
    let l = |j: usize| a[j] + (b[j] - a[j]) * t;
    (l(1), l(2), l(3), l(4))
}

/// The foot of the grip, on top of the stick's column.
fn grip_foot() -> Vec3 {
    STICK + Vec3::new(0.0, 0.250, -0.014)
}

/// A point on the grip's skin at height y, angle a, raised by `h` off it.
fn grip_at(y: f32, a: f32, h: f32) -> (Vec3, Vec3) {
    let (fz, hx, hz, p) = grip_sec(y);
    let e = 2.0 / p;
    let (ca, sa) = (a.cos(), a.sin());
    let x = hx * ca.signum() * ca.abs().powf(e);
    let z = hz * sa.signum() * sa.abs().powf(e);
    let n = Vec3::new(x / hx, 0.0, z / hz).normalize_or_zero();
    (grip_foot() + Vec3::new(x, y, z - fz) + n * h, n)
}

fn stick(m: &mut Mesh) -> Vec3 {
    let g0 = grip_foot();
    // The column: a steel tube, black, rising from the boot with a slight forward lean.
    let col = hp::catmull(&[STICK + Vec3::Y * 0.02, STICK + Vec3::new(0.0, 0.12, -0.004), STICK + Vec3::new(0.0, 0.215, -0.012), g0 - Vec3::Y * 0.012], 4);
    m.tube(&SHAFT, &col, &|t| 0.0125 - 0.0015 * t, 14, false);
    // The grip's mounting collar: ribbed, with its clamp screws.
    m.lathe(&BLACK_PAINT, g0 - Vec3::Y * 0.020, Vec3::Y, &[[0.0128, 0.0], [0.0150, 0.002], [0.0150, 0.006], [0.0140, 0.007], [0.0152, 0.009], [0.0152, 0.013], [0.0142, 0.014], [0.0154, 0.016], [0.0154, 0.020], [0.0140, 0.021]], 20, false);
    for k in 0..2 {
        let a = PI * k as f32 + 0.6;
        m.screw(&SCREW_BLACK, g0 + Vec3::new(0.0154 * a.cos(), -0.010, 0.0154 * a.sin()), Vec3::new(a.cos(), 0.0, a.sin()), 0.0018, k as f32);
    }
    // The grip: finger grooves on the front, below the trigger.
    let n = 28;
    let secs: Vec<(Vec3, f32, f32, f32)> = (0..=36).map(|i| {
        let y = 0.150 * i as f32 / 36.0;
        let (fz, hx, hz, p) = grip_sec(y);
        (g0 + Vec3::new(0.0, y, -fz), hx, hz, p)
    }).collect();
    let groove = |y: f32, a: f32| -> f32 {
        // front is -Z (a near 3PI/2): three finger rests between 0.02 and 0.085
        let front = ((a - 1.5 * PI).cos()).max(0.0).powf(3.0);
        let band = smoothstep(0.012, 0.022, y) * (1.0 - smoothstep(0.078, 0.088, y));
        -0.0022 * front * band * (0.5 + 0.5 * (y / 0.0215 * TAU).cos())
    };
    let s0 = m.v.len();
    loft(m, &GRIP, &secs, n, &groove, false);
    let top = grip_at(0.150, 0.0, 0.0).0 * Vec3::new(0.0, 1.0, 1.0);
    let ring: Vec<Vec3> = (0..n).map(|k| grip_at(0.150, k as f32 / n as f32 * TAU, 0.0).0).collect();
    m.fan(&GRIP, top + Vec3::Y * 0.0008, &ring, Vec3::Y);
    let _ = s0;
    // The checkered panels on both sides, where the palm and fingers wrap round.
    for (a0, a1) in [(-0.55f32, 0.75f32), (PI - 0.75, PI + 0.55)] {
        m.patch(&GRIP_KNURL, 10, 14, a0 > 1.0, |u, v| {
            let y = 0.034 + 0.058 * v;
            let a = a0 + (a1 - a0) * u;
            let (p, _) = grip_at(y, a, 0.0006);
            (p, [a * 0.02, y], 0.0)
        });
    }
    // Head: the trim hat on top (a ribbed coolie hat, its nub green), the red
    // bomb button on the top left for the thumb.
    let (trim_c, _) = grip_at(0.150, 0.0, 0.0);
    let trim_c = Vec3::new(0.003, trim_c.y - 0.003, g0.z - 0.012);
    let tn = Vec3::new(0.15, 1.0, 0.30).normalize();
    m.lathe(&GRIP, trim_c, tn, &[[0.0105, 0.0], [0.0105, 0.0025], [0.0092, 0.0035]], 18, false);
    let mut prof = vec![[0.0088f32, 0.0035f32]];
    for k in 0..4 {
        let h = 0.0040 + k as f32 * 0.0021;
        let r = 0.0086 - k as f32 * 0.0013;
        prof.push([r, h]);
        prof.push([r - 0.0008, h + 0.0011]);
    }
    prof.push([0.0024, 0.0128]);
    m.lathe(&mt(mat::RUBBER, 0.035, 0.035, 0.037), trim_c, tn, &prof, 18, false);
    m.dome(&mt(mat::PLASTIC, 0.10, 0.28, 0.08), trim_c + tn * 0.0127, tn, 0.0022, 0.0012, 10, 0.0);
    let (bp, bn) = grip_at(0.126, PI + 0.55, 0.0);
    button(m, bp, (bn + Vec3::Y * 0.6).normalize(), 0.0052, &RED_BTN);
    // The air refuelling release button on the left, at the thumb's rest, on a raised boss.
    let (ap, an) = grip_at(0.078, PI + 0.25, 0.0);
    m.lathe(&GRIP, ap, an, &[[0.0095, 0.0], [0.0095, 0.0015], [0.0080, 0.0030], [0.0068, 0.0030]], 16, false);
    button(m, ap + an * 0.0028, an, 0.0048, &RED_BTN);
    // The two-stage trigger at the front, under the head's overhang.
    let (tp, _) = grip_at(0.106, 1.5 * PI, 0.0);
    let trig = hp::catmull(&[tp + Vec3::new(0.0, 0.010, 0.004), tp + Vec3::new(0.0, 0.004, -0.010), tp + Vec3::new(0.0, -0.010, -0.012), tp + Vec3::new(0.0, -0.018, -0.004)], 4);
    bar(m, &GRIP, &trig, Vec3::X, 0.010, 0.006);
    // The nose gear steering button low on the front, by the little finger, and the
    // emergency quick release lever hanging below it.
    let (np, nn) = grip_at(0.020, 1.5 * PI, 0.0);
    button(m, np, nn, 0.0042, &mt(mat::PLASTIC, 0.35, 0.04, 0.03));
    let pv = g0 + Vec3::new(0.0, -0.004, -0.026);
    m.lathe(&RIM, pv - Vec3::X * 0.010, Vec3::X, &[[0.0035, 0.0], [0.0035, 0.020]], 10, false);
    let pad = [pv, pv + Vec3::new(0.0, -0.010, -0.010), pv + Vec3::new(0.0, -0.030, -0.016), pv + Vec3::new(0.0, -0.046, -0.012)];
    let s = m.v.len();
    bar(m, &PADDLE, &pad, Vec3::X, 0.017, 0.0035);
    wear_from(m, s, &|p| smoothstep(-0.02, -0.04, p.y - pv.y) * 0.8);
    // The part number moulded low on the right side.
    let (lp, ln) = grip_at(0.012, 0.25, 0.0003);
    rect(m, &legend_mat(style::TEXT, 0, GRIP.col), lp, Vec3::Y.cross(ln).normalize() * -1.0, Vec3::Y, 0.008, 0.0025);
    trim_c + tn * 0.008
}

// ---------------------------------------------------------------- the throttles

/// One throttle lever, drawn upright about its pivot (the animation leans
/// it): the arm, the red ignition button on its back, the finger lift, the
/// grip. Returns the grip's top (for the target).
fn throttle(m: &mut Mesh, x: f32, outboard: bool) -> Vec3 {
    let piv = Vec3::new(x, THR_PIVOT.y, THR_PIVOT.z);
    // The arm: a flat bar up through the slot.
    m.rbox(&BLACK_PAINT, piv + Vec3::Y * 0.13, Vec3::new(0.0045, 0.11, 0.011), 0.003, Quat::IDENTITY);
    let base = piv + Vec3::Y * 0.235;
    // The ignition button on the back of the arm, above the slot, in its brass-edged boss.
    let ign = piv + Vec3::new(0.0, 0.212, 0.0115);
    m.lathe(&mt(mat::STEEL, 0.30, 0.25, 0.14), ign, Vec3::Z, &[[0.0085, 0.0], [0.0085, 0.0018], [0.0060, 0.0026]], 16, false);
    m.lathe(&RED_BTN, ign, Vec3::Z, &[[0.0042, 0.0], [0.0042, 0.0060], [0.0034, 0.0072], [0.0, 0.0074]], 12, false);
    // The grip: a squarish block, the outboard one taller with a rounded
    // housing over its top, the inboard one carrying the switches.
    let (h, hx, hz) = if outboard { (0.088, 0.0165, 0.029) } else { (0.078, 0.0170, 0.030) };
    let dx = if outboard { -0.004 } else { 0.002 };
    let secs: Vec<(Vec3, f32, f32, f32)> = (0..=10).map(|i| {
        let t = i as f32 / 10.0;
        let y = h * t;
        let fat = 1.0 + 0.10 * (t * PI).sin();
        let tip = if t > 0.85 { 1.0 - (t - 0.85) / 0.15 * 0.55 } else { 1.0 };
        (base + Vec3::new(dx, y, -0.004 * t), hx * fat * tip.max(0.45), hz * fat * tip.max(0.6), 4.0)
    }).collect();
    let s = m.v.len();
    loft(m, &BLACK_PAINT, &secs, 24, &|_, _| 0.0, true);
    // Black paint rubbed through on the top and the back edges, where the palm rides.
    wear_from(m, s, &|p| smoothstep(base.y + h * 0.6, base.y + h, p.y) * 0.9 + smoothstep(0.016, 0.03, p.z - base.z) * 0.4);
    if outboard {
        let c = base + Vec3::new(dx, h - 0.010, -0.003);
        let s = m.v.len();
        m.lathe(&BLACK_PAINT, c - Vec3::Z * 0.026, Vec3::Z, &[[0.0, 0.0], [0.0150, 0.0], [0.0172, 0.003], [0.0172, 0.049], [0.0150, 0.052], [0.0, 0.052]], 22, true);
        wear_from(m, s, &|p| smoothstep(c.y + 0.008, c.y + 0.017, p.y));
        // The antenna elevation thumbwheel on its back (item 7 on the reference view).
        m.lathe(&mt(mat::RUBBER, 0.03, 0.03, 0.032).pat(pat::KNURL), c + Vec3::new(0.0, 0.006, 0.026) - Vec3::X * 0.004, Vec3::X, &[[0.0075, 0.0], [0.0075, 0.008]], 16, false);
    } else {
        // Inboard face: the cage button in its collar; low on the front the pinky switch wheel.
        let cage = base + Vec3::new(dx + hx * 1.05, 0.052, -0.002);
        m.lathe(&RIM, cage, Vec3::X, &[[0.0068, 0.0], [0.0068, 0.0040], [0.0058, 0.0048]], 14, false);
        m.lathe(&mt(mat::RUBBER, 0.03, 0.03, 0.032), cage, Vec3::X, &[[0.0050, 0.0], [0.0050, 0.0068], [0.0040, 0.0076], [0.0, 0.0078]], 14, false);
        let pinky = base + Vec3::new(dx + hx * 1.08, 0.016, -0.020);
        m.lathe(&RIM, pinky, Vec3::X, &[[0.0028, 0.0], [0.0028, 0.004]], 8, false);
        m.lathe(&mt(mat::RUBBER, 0.03, 0.03, 0.032), pinky + Vec3::X * 0.004, Vec3::X, &[[0.0090, 0.0], [0.0090, 0.0070]], 16, true);
        // Aft face, below the speedbrake switch (a piece of its own): the CAGE
        // plate, the mic switch's ribbed rocker; the dispense button on the inboard edge.
        let back = base.z + hz * 1.05;
        let plate = Face::new(Vec3::new(x + dx, base.y + 0.040, back + 0.0012), Vec3::X, Vec3::Y);
        m.rbox(&mt(mat::PAINT, 0.03, 0.03, 0.032), plate.o, Vec3::new(0.016, 0.0055, 0.0012), 0.0008, Quat::IDENTITY);
        rect(m, &legend_mat(style::TEXT, sid("CAGE"), Vec3::splat(0.03)), plate.o + Vec3::Z * 0.0013, Vec3::X, Vec3::Y, 0.010, 0.0032);
        let arc: Vec<Vec3> = (0..=8).map(|k| {
            let a = -0.6 + 1.2 * k as f32 / 8.0;
            Vec3::new(x + dx + 0.016 * a.sin(), base.y + 0.026 - 0.004 * a.cos(), back + 0.002 + 0.003 * a.cos())
        }).collect();
        m.tube(&mt(mat::RUBBER, 0.03, 0.03, 0.032).pat(pat::KNURL), &arc, &|_| 0.0048, 10, true);
        button(m, base + Vec3::new(dx + hx * 0.75, 0.066, back - base.z - 0.006), Vec3::new(0.6, 0.0, 0.8).normalize(), 0.0030, &mt(mat::RUBBER, 0.03, 0.03, 0.032));
    }
    // The finger lift on the front: a ribbed tab to lift before the lever will go back past IDLE to OFF.
    let fl = base + Vec3::new(dx, 0.008, -hz - 0.004);
    for k in 0..4 {
        m.rbox(&BLACK_PAINT, fl + Vec3::new(0.0, -0.003 * k as f32, -0.002 * k as f32), Vec3::new(hx * 0.75, 0.0016, 0.004), 0.0012, Quat::from_rotation_x(0.5));
    }
    base + Vec3::new(dx, h, -0.004)
}

/// The quadrant between the engine control panels: a plate with the two
/// slots, OFF, IDLE, MIL and MAX along them, the friction lever.
fn quadrant(m: &mut Mesh) {
    let (x0, x1) = (THR_X[0] - 0.028, THR_X[1] + 0.025);
    // (From the front to the back of the engine control panels either side.)
    let (z0, z1) = (-5.42f32, -5.10f32);
    let f = Face::new(Vec3::new((x0 + x1) * 0.5, CON_Y + 0.006, (z0 + z1) * 0.5), Vec3::X, -Vec3::Z);
    let (hu, hv) = ((x1 - x0) * 0.5, (z1 - z0) * 0.5);
    let outline = hp::wind(vec![Vec2::new(-hu, -hv), Vec2::new(hu, -hv), Vec2::new(hu, hv), Vec2::new(-hu, hv)], false);
    let slot = |x: f32| -> Vec<Vec2> {
        let u = x - f.o.x;
        let (a, b) = (-(thr_slot_z(THR_OFF) + 0.010 - f.o.z), -(thr_slot_z(THR_IDLE - THR_TRAVEL) - 0.010 - f.o.z));
        hp::wind(vec![Vec2::new(u - 0.0055, a), Vec2::new(u + 0.0055, a), Vec2::new(u + 0.0055, b), Vec2::new(u - 0.0055, b)], true)
    };
    m.slab(&hp::BLK, &outline, &[slot(THR_X[0]), slot(THR_X[1])], f.o, f.ax, f.ay, 0.006);
    // The slots' brush seals, deep inside.
    for &x in &THR_X {
        m.quad(&mt(mat::FABRIC, 0.01, 0.01, 0.011), [Vec3::new(x - 0.006, CON_Y - 0.004, z0 + 0.02), Vec3::new(x + 0.006, CON_Y - 0.004, z0 + 0.02), Vec3::new(x + 0.006, CON_Y - 0.004, z1 - 0.02), Vec3::new(x - 0.006, CON_Y - 0.004, z1 - 0.02)]);
    }
    let g = f.sub(0.0, 0.0, 0.0005);
    // Detent legends along the outboard edge, with tick lines across.
    for (ang, s) in [(THR_OFF, "OFF"), (THR_IDLE, "IDLE"), (thr_angle(0.88), "MIL"), (thr_angle(1.0), "MAX")] {
        let v = -(thr_slot_z(ang) - f.o.z);
        hp::word(m, &g, -hu + 0.010, v, 0.0034, s);
        m.rbox(&hp::INK, g.at_h(THR_X[1] - f.o.x + 0.014, v, 0.0), Vec3::new(0.006, 0.0005, 0.0002), 0.0, Quat::IDENTITY);
    }
    hp::word(m, &g, hu - 0.010, 0.0, 0.0026, "INCREASE");
    for (k, (du, dv)) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].iter().enumerate() {
        m.screw(&SCREW_BLACK, g.at(du * (hu - 0.005), dv * (hv - 0.005)), Vec3::Y, 0.0019, 70.0 + k as f32);
    }
}

/// The inboard engine control panel: ENGINE START, the two ENGINE MASTER
/// switches under their guard, rudder trim; the outboard one beside the
/// slots with the anti-icing and antenna switches. Switches that work are
/// pieces of their own.
fn engine_panels(b: &mut Builder, m: &mut Mesh) {
    let top = CON_Y + 0.006;
    let f = Face::new(Vec3::new(0.0, top, 0.0), Vec3::X, -Vec3::Z);
    let (u0, u1) = (THR_X[1] + 0.027, -hp::CON_X - 0.004);
    let (v0, v1) = (-(-5.10), -(-5.42));
    hp::plate(m, &f, u0, v0, u1, v1, 81.0);
    let g = f.sub(0.0, 0.0, 0.0043);
    let cu = (u0 + u1) * 0.5;
    hp::word(m, &g, cu, 5.395, 0.0030, "ENGINE START");
    hp::word(m, &g, cu, 5.205, 0.0030, "ENGINE MASTER");
    hp::word(m, &g, u0 + 0.010, 5.18, 0.0026, "L");
    hp::word(m, &g, u1 - 0.010, 5.18, 0.0026, "R");
    hp::word(m, &g, cu, 5.125, 0.0026, "RUDDER TRIM");
    hp::knob(m, &g, cu, 5.135 - 0.018, 0.0050, 83.0, false);
    hp::toggle(m, &g, u0 + 0.012, 5.30, true);
    hp::word(m, &g, u0 + 0.012, 5.318, 0.0024, "MAX");
    // The guard bar between the master switches.
    m.rbox(&BLACK_PAINT, g.at_h(cu, 5.180, 0.006), Vec3::new(0.012, 0.004, 0.006), 0.002, Quat::IDENTITY);
    // ENGINE MASTER, left and right: bat-handle switches with black caps; forward is ON.
    for (k, du) in [(0usize, -0.016f32), (1, 0.016)] {
        let at = g.at(cu + du, 5.185);
        let mut sw = Mesh::default();
        sw.lathe(&CHROME, at, Vec3::Y, &[[0.0055, 0.0], [0.0055, 0.0020], [0.0040, 0.0026]], 12, false);
        sw.tube(&CHROME, &[at, at + Vec3::Y * 0.014], &|t| 0.0020 - 0.0004 * t, 8, false);
        sw.lathe(&BLACK_PAINT, at + Vec3::Y * 0.012, Vec3::Y, &[[0.0, 0.0], [0.0048, 0.0], [0.0052, 0.010], [0.0042, 0.0135], [0.0, 0.0140]], 14, false);
        let piece = b.add("engine master switch", G_ENGINE, sw, Anim::hinge(Drive::new(Input::FuelControl(k as u8), -0.6).offset(0.3)), at, Vec3::X, None);
        b.pieces[piece].hotspot = Some(Hotspot::click(Vec3::Y * 0.020, 0.010, if k == 0 { "fuel_control_l" } else { "fuel_control_r" }));
    }
    // ENGINE START: a toggle in its raised guard, held while the starter turns the engines.
    let at = g.at(cu, 5.375);
    m.rbox(&BLACK_PAINT, at + Vec3::new(0.0, 0.004, 0.0), Vec3::new(0.019, 0.004, 0.009), 0.003, Quat::IDENTITY);
    let mut sw = Mesh::default();
    sw.lathe(&CHROME, at + Vec3::Y * 0.008, Vec3::Y, &[[0.0045, 0.0], [0.0045, 0.0018]], 10, false);
    sw.tube(&CHROME, &[at + Vec3::Y * 0.008, at + Vec3::Y * 0.022], &|t| 0.0018 - 0.0004 * t, 8, false);
    sw.dome(&CHROME, at + Vec3::Y * 0.022, Vec3::Y, 0.0026, 0.002, 8, 0.0);
    let piece = b.add("engine start switch", G_ENGINE, sw, Anim::hinge(Drive::new(Input::Ignition, -0.5).smooth(1.0, 1.5)), at + Vec3::Y * 0.008, Vec3::Z, None);
    b.pieces[piece].hotspot = Some(Hotspot::hold(Vec3::Y * 0.016, 0.010, "starter"));
    // The outboard panel: a narrow strip outboard of the slots.
    let (o0, o1) = (-0.43f32, THR_X[0] - 0.029);
    hp::plate(m, &f, o0, v0, o1, v1, 85.0);
    for (k, s) in ["DE-ICE", "UPR", "APQ-120"].iter().enumerate() {
        let v = 5.38 - k as f32 * 0.10;
        hp::toggle(m, &g, (o0 + o1) * 0.5, v, k == 1);
        hp::word(m, &g, (o0 + o1) * 0.5, v + 0.017, 0.0024, s);
    }
}

/// The generator control panel on the right console: L GEN and R GEN, the
/// simulator's one electrical master (the F-4E has no battery master switch
/// as such: the generators, or external power, feed the buses). Both drive
/// and show the same state.
pub(super) fn gen_switches(b: &mut Builder, m: &mut Mesh, f: &Face, u0: f32, v0: f32, u1: f32, v1: f32) {
    let g = f.sub(0.0, 0.0, 0.0043);
    let (cu, cv) = ((u0 + u1) * 0.5, (v0 + v1) * 0.5);
    hp::word(m, &g, cu, v1 - 0.010, 0.0038, "GEN");
    for (k, du) in [(0, -0.026f32), (1, 0.026)] {
        hp::word(m, &g, cu + du, cv + 0.030, 0.0030, if k == 0 { "L" } else { "R" });
        hp::word(m, &g, cu + du, cv - 0.032, 0.0026, "OFF");
        let at = g.at(cu + du, cv);
        let mut sw = Mesh::default();
        sw.lathe(&CHROME, at, Vec3::Y, &[[0.0055, 0.0], [0.0055, 0.0020], [0.0040, 0.0026]], 12, false);
        sw.tube(&CHROME, &[at, at + Vec3::Y * 0.016], &|t| 0.0021 - 0.0005 * t, 8, false);
        sw.dome(&CHROME, at + Vec3::Y * 0.016, Vec3::Y, 0.0027, 0.0022, 8, 0.0);
        let piece = b.add("generator switch", G_ENGINE, sw, Anim::hinge(Drive::new(Input::Master, -0.6).offset(0.3)), at, Vec3::X, None);
        b.pieces[piece].hotspot = Some(Hotspot::click(Vec3::Y * 0.016, 0.011, "master"));
    }
    hp::populate(m, f, u0 + 0.004, v0 + 0.004, u1 - 0.004, cv - 0.045, 91.0, None);
}

// ---------------------------------------------------------------- left wall

/// The slats/flaps control on the left wall outboard of the throttles: a
/// black box, its lever swinging down through NORM, OUT and OUT AND DOWN,
/// the striped EMERG pull handle on top. And the canopy control behind it.
fn left_wall(b: &mut Builder, m: &mut Mesh, wall: f32) {
    let c = Vec3::new(-wall + 0.024, CON_Y + 0.085, -5.36);
    m.rbox(&BLACK_PAINT, c, Vec3::new(0.024, 0.030, 0.034), 0.004, Quat::IDENTITY);
    m.rbox(&hp::stripes(0.008, false), c + Vec3::new(0.0, 0.040, 0.010), Vec3::new(0.014, 0.014, 0.018), 0.004, Quat::from_rotation_x(-0.2));
    // The placard on its inboard face.
    let pl = Face::new(c + Vec3::new(0.0245, 0.0, 0.0), -Vec3::Z, Vec3::Y);
    hp::word(m, &pl, 0.012, 0.020, 0.0030, "SLATS");
    hp::word(m, &pl, 0.012, -0.012, 0.0030, "FLAPS");
    hp::word(m, &pl, -0.010, 0.014, 0.0024, "NORM");
    hp::word(m, &pl, -0.010, -0.002, 0.0024, "OUT");
    hp::word(m, &pl, -0.010, -0.018, 0.0024, "OUT AND DOWN");
    let pivot = c + Vec3::new(0.024, 0.006, 0.0);
    let mut lv = Mesh::default();
    lv.lathe(&RIM, pivot, Vec3::X, &[[0.004, 0.0], [0.004, 0.008]], 10, false);
    let tip = pivot + Vec3::X * 0.040;
    lv.rbox(&BLACK_PAINT, pivot + Vec3::X * 0.016, Vec3::new(0.012, 0.0035, 0.004), 0.0015, Quat::IDENTITY);
    let s = lv.v.len();
    lv.rbox(&BLACK_PAINT, tip - Vec3::X * 0.008, Vec3::new(0.012, 0.010, 0.0045), 0.0025, Quat::from_rotation_z(0.15));
    wear_from(&mut lv, s, &|p| smoothstep(pivot.x + 0.030, pivot.x + 0.044, p.x));
    let piece = b.add("slats/flaps switch", G_ENGINE, lv, Anim::hinge(Drive::new(Input::FlapLever, -0.7).offset(0.35)), pivot, Vec3::Z, None);
    b.pieces[piece].hotspot = Some(Hotspot::wheel(Vec3::X * 0.034, 0.015, "flaps_up", "flaps_down"));

    // The canopy control: a black paddle in a recess in the wall, aft of the throttles.
    let cc = Vec3::new(-wall + 0.006, CON_Y + 0.060, -5.02);
    m.rbox(&hp::GREY_DK, cc, Vec3::new(0.006, 0.020, 0.042), 0.006, Quat::IDENTITY);
    hp::word(m, &Face::new(cc + Vec3::new(0.0062, 0.028, 0.0), -Vec3::Z, Vec3::Y), 0.0, 0.0, 0.0030, "CANOPY");
    let pv = cc + Vec3::new(0.004, 0.0, -0.028);
    let mut pd = Mesh::default();
    pd.rbox(&BLACK_PAINT, pv + Vec3::new(0.006, 0.0, 0.022), Vec3::new(0.0025, 0.004, 0.022), 0.0015, Quat::IDENTITY);
    let s = pd.v.len();
    pd.rbox(&BLACK_PAINT, pv + Vec3::new(0.010, 0.0, 0.050), Vec3::new(0.003, 0.012, 0.010), 0.002, Quat::IDENTITY);
    wear_from(&mut pd, s, &|_| 0.6);
    let piece = b.add("canopy control", G_ENGINE, pd, Anim::hinge(Drive::new(Input::Canopy, 0.35).offset(-0.12)), pv, Vec3::X, None);
    b.pieces[piece].hotspot = Some(Hotspot::click(Vec3::new(0.012, 0.0, 0.050), 0.013, "canopy"));
}

// ---------------------------------------------------------------- sub-panel handles

/// The landing gear handle on the left sub-panel `f` at (u, v): a ribbed
/// wheel of translucent red plastic on a square black arm, up for gear up.
pub(super) fn gear_handle(b: &mut Builder, f: &Face, u: f32, v: f32) {
    let w = f.sub(u, v, 0.0);
    let mut gh = Mesh::default();
    let tip = w.at_h(0.0, 0.0, 0.060);
    gh.rbox(&BLACK_PAINT, w.at_h(0.0, 0.0, 0.028), Vec3::new(0.0065, 0.0065, 0.032), 0.0015, w.rot());
    for k in 0..2 {
        gh.screw(&SCREW_STEEL, w.at_h(0.0, 0.0065, 0.035 + 0.010 * k as f32) + w.ax * 0.0, w.ay, 0.0016, k as f32 + 11.0);
    }
    // The wheel, its rim knurled, a screw in its face.
    let mut prof = vec![[0.0f32, 0.0f32]];
    for k in 0..=8 {
        let y = 0.002 + k as f32 * 0.0025;
        prof.push([0.0225 - if k % 2 == 1 { 0.0012 } else { 0.0 }, y]);
    }
    prof.push([0.0205, 0.024]);
    prof.push([0.0, 0.024]);
    gh.lathe(&GEAR_RED, tip - w.ax * 0.012, w.ax, &prof, 28, false);
    gh.screw(&SCREW_BLACK, tip + w.ax * 0.0122, w.ax, 0.0022, 3.0);
    let piece = b.add("gear handle", G_ENGINE, gh, Anim::slide(Drive::new(Input::GearHandle, -0.026), w.ay), w.o, Vec3::X, None);
    b.pieces[piece].hotspot = Some(Hotspot::click(tip - w.o, 0.022, "gear"));
}

/// The EMER BRAKE handle at the inboard edge of the left sub-panel: an
/// upright striped grip on a bracket, pulled aft to set the brakes (the
/// simulator's parking brake).
pub(super) fn emer_brake(b: &mut Builder, f: &Face, u: f32, v: f32) {
    let w = f.sub(u, v, 0.0);
    let mut h = Mesh::default();
    h.rbox(&RIM, w.at_h(0.0, 0.0, 0.010), Vec3::new(0.004, 0.006, 0.012), 0.002, w.rot());
    let c = w.at_h(0.0, 0.0, 0.026);
    let s = h.v.len();
    h.rbox(&hp::stripes(0.010, false), c, Vec3::new(0.0075, 0.042, 0.0065), 0.0055, w.rot());
    wear_from(&mut h, s, &|_| 0.3);
    let lab = Face::new(c + w.n() * 0.0066, w.ay, -w.ax);
    rect(&mut h, &legend_mat(style::TEXT2, sid("EMER BRAKE"), Vec3::splat(0.05)), lab.o, lab.ax, lab.ay, 0.034, 0.0045);
    let piece = b.add("parking brake handle", G_ENGINE, h, Anim::slide(Drive::new(Input::ParkingBrake, 0.030), w.n()), w.o, Vec3::X, None);
    b.pieces[piece].hotspot = Some(Hotspot::click(c - w.o + w.n() * 0.004, 0.016, "parking_brake"));
}

/// The arresting hook handle at the top of the right sub-panel: a black arm
/// reaching aft and inboard to a red grip, pulled down to lower the hook.
/// No hook is simulated: it stays up, a decorative stand-in.
pub(super) fn hook_handle(m: &mut Mesh, f: &Face, u: f32, v: f32) {
    let w = f.sub(u, v, 0.0);
    let root = w.at_h(0.0, 0.0, 0.004);
    let elbow = w.at_h(-0.030, -0.006, 0.060);
    bar(m, &BLACK_PAINT, &[root, elbow], w.ay, 0.016, 0.010);
    let grip = elbow + (elbow - root).normalize() * 0.024 - w.ay * 0.004;
    m.rbox(&GEAR_RED, grip, Vec3::new(0.012, 0.013, 0.020), 0.006, Quat::from_rotation_arc(Vec3::Z, (elbow - root).normalize()));
}

// ---------------------------------------------------------------- the pedals

fn pedals(b: &mut Builder) {
    let z_pv = -6.13;
    for s in [-1.0f32, 1.0] {
        let mut p = Mesh::default();
        let pv = Vec3::new(s * 0.145, 0.45, z_pv);
        let pc = Vec3::new(s * 0.145, 0.270, -6.05);
        // The hanger arm, a forked casting.
        p.tube(&PEDAL_GREY, &[pv, pv + Vec3::new(0.0, -0.06, 0.004), pc + Vec3::new(0.0, 0.06, -0.006)], &|_| 0.010, 10, true);
        let tilt = Quat::from_rotation_x(-0.40);
        // The pedal: a plate with side flanges and a heel lip; a ribbed rubber tread.
        let s0 = p.v.len();
        p.rbox(&PEDAL_GREY, pc + tilt * Vec3::new(0.0, 0.0, -0.004), Vec3::new(0.052, 0.082, 0.006), 0.004, tilt);
        for sx in [-1.0f32, 1.0] {
            p.rbox(&PEDAL_GREY, pc + tilt * Vec3::new(sx * 0.050, 0.010, 0.010), Vec3::new(0.004, 0.068, 0.012), 0.003, tilt);
        }
        p.rbox(&PEDAL_GREY, pc + tilt * Vec3::new(0.0, -0.080, 0.014), Vec3::new(0.050, 0.004, 0.016), 0.003, tilt);
        wear_from(&mut p, s0, &|q| 0.35 + 0.4 * smoothstep(0.03, 0.06, (q.x - pc.x).abs()));
        p.rbox(&TREAD, pc + tilt * Vec3::new(0.0, 0.0, 0.0035), Vec3::new(0.044, 0.074, 0.0015), 0.001, tilt);
        for k in 0..11 {
            let y = -0.064 + k as f32 * 0.0128;
            p.rbox(&TREAD, pc + tilt * Vec3::new(0.0, y, 0.0058), Vec3::new(0.042, 0.0022, 0.0013), 0.0008, tilt);
        }
        // "TOE BRAKE": the pedal itself tips about its pivot for the brakes.
        let piece = b.add("rudder pedal", G_ENGINE, p, Anim::hinge2(Drive::new(Input::Yaw, s * 0.16), Drive::new(Input::Brake(s), 0.14)), pv, Vec3::X, None);
        let pad = pc + tilt * Vec3::new(0.0, -0.012, 0.012);
        b.pieces[piece].hotspot = Some(Hotspot::hold(pad - pv, 0.030, if s < 0.0 { "brake_left" } else { "brake_right" }));
    }
    let mut pb = Mesh::default();
    pb.tube(&PEDAL_GREY, &[Vec3::new(-0.20, 0.45, z_pv), Vec3::new(0.20, 0.45, z_pv)], &|_| 0.013, 12, true);
    pb.rbox(&hp::GREY_DK, Vec3::new(0.0, 0.48, z_pv - 0.07), Vec3::new(0.22, 0.04, 0.09), 0.01, Quat::IDENTITY);
    b.fixed("pedal box", G_ENGINE, pb);
}

// ---------------------------------------------------------------- all of them

/// The stick, throttles, quadrant, engine panels, wall controls and pedals.
/// `wall` is the cockpit's half width by the left console; `console` takes
/// the fixed parts.
pub(super) fn build(b: &mut Builder, console: &mut Mesh, wall: f32) {
    // The stick: a gimbal at its foot turns fore and aft, the stick in it from side to side.
    let mut boot = Mesh::default();
    let prof: Vec<[f32; 2]> = (0..=14).map(|i| {
        let t = i as f32 / 14.0;
        [0.062 - 0.044 * t + 0.005 * (i % 2) as f32, t * 0.13]
    }).collect();
    boot.lathe(&BOOT, STICK, Vec3::Y, &prof, 22, true);
    boot.lathe(&hp::GREY_DK, STICK - Vec3::Y * 0.012, Vec3::Y, &[[0.085, 0.0], [0.085, 0.010], [0.070, 0.014], [0.0, 0.014]], 24, false);
    for k in 0..8 {
        let a = k as f32 / 8.0 * TAU;
        boot.screw(&SCREW_PAINT, STICK + Vec3::new(0.078 * a.cos(), 0.0025, 0.078 * a.sin()), Vec3::Y, 0.0024, k as f32);
    }
    let gim = b.add("stick gimbal", G_ENGINE, boot, Anim::hinge(Drive::new(Input::Pitch, 0.20)), STICK, Vec3::X, None);
    let mut st = Mesh::default();
    let trim = stick(&mut st);
    let k = b.add("stick", G_ENGINE, st, Anim::hinge(Drive::new(Input::Roll, -0.22)), STICK, Vec3::Z, Some(gim));
    b.pieces[k].hotspot = Some(Hotspot::wheel(trim - STICK, 0.012, "trim_down", "trim_up"));

    // The throttles: each on its own cut-off link (aft past IDLE to OFF while
    // that engine's fuel is off), the lever on it moved by the throttle.
    let mut grip_top = [Vec3::ZERO; 2];
    for (k, &x) in THR_X.iter().enumerate() {
        let piv = Vec3::new(x, THR_PIVOT.y, THR_PIVOT.z);
        let mut hub = Mesh::default();
        hub.lathe(&RIM, piv - Vec3::X * 0.006, Vec3::X, &[[0.010, 0.0], [0.010, 0.012]], 12, true);
        let link = b.add("throttle cutoff", G_ENGINE, hub, Anim::hinge(Drive::new(Input::FuelControl(k as u8), -(THR_OFF - THR_IDLE)).offset(THR_OFF - THR_IDLE)), piv, Vec3::X, None);
        let mut t = Mesh::default();
        grip_top[k] = throttle(&mut t, x, k == 0);
        let piece = b.add("throttle", G_ENGINE, t, Anim::hinge(Drive::new(Input::Throttle, -THR_TRAVEL).offset(THR_IDLE)), piv, Vec3::X, Some(link));
        b.pieces[piece].hotspot = Some(Hotspot::wheel(grip_top[k] - piv + Vec3::new(0.0, -0.016, 0.002), 0.017, "throttle_up", "throttle_down"));
        // The speedbrake switch on the inboard grip's back: a ribbed thumb
        // switch, slid up for OUT (momentary in the real one: OUT, STOP, IN).
        if k == 1 {
            let at = Vec3::new(x + 0.002, piv.y + 0.235 + 0.058, piv.z + 0.033);
            let mut sb = Mesh::default();
            let n = Vec3::new(0.0, 0.35, 1.0).normalize();
            let mut prof = vec![[0.0f32, 0.0f32], [0.0098, 0.0]];
            for r in 0..5 {
                let h = 0.0016 + r as f32 * 0.0014;
                prof.push([0.0094 - r as f32 * 0.0016, h]);
                prof.push([0.0084 - r as f32 * 0.0016, h + 0.0007]);
            }
            prof.push([0.0012, 0.0092]);
            prof.push([0.0, 0.0094]);
            sb.lathe(&mt(mat::RUBBER, 0.028, 0.028, 0.03), at, n, &prof, 20, false);
            let sp = b.add("speedbrake switch", G_ENGINE, sb, Anim::slide(Drive::new(Input::Speedbrake, 0.004), Vec3::Y), at, Vec3::X, Some(piece));
            b.pieces[sp].hotspot = Some(Hotspot::click(n * 0.008, 0.009, "speedbrake"));
        }
    }
    quadrant(console);
    engine_panels(b, console);
    left_wall(b, console, wall);
    pedals(b);
    let _ = FRAC_PI_2;
}
