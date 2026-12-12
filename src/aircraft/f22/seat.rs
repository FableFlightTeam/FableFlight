//! The F-22A's ACES II ejection seat and its rudder pedals.
//!
//! The ACES II (Collins Aerospace, formerly McDonnell Douglas) is fired by
//! two yellow handles at the sides of the seat bucket's front, pulled up
//! together: the USAF museum's F-22A cockpit shows the right one, a flat
//! D-shaped yellow handle about 14 cm tall with black hazard stripes on its
//! grip bar and "PULL TO EJECT" on it, standing in a slot in the light grey
//! bucket side; behind it, lower down, the emergency (manual chute) release
//! handle. The cushions, harness, headrest and survival kit follow published
//! photographs of ACES II seats (sizes estimated). Nothing on the seat is
//! clickable: the simulator has no ejection.
//!
//! The pedals are the Raptor's own: broad plates with a raised tread, a toe
//! brake hinged along their foot, held by the brakes' hotspots.
use crate::aircraft::Hotspot;
use super::*;
use crate::aircraft::b747::deck::{legend_mat, rect, sid, style, Face};
use crate::aircraft::fa18::pit as hp;
use glam::{Quat, Vec3};
use std::f32::consts::{PI, TAU};

/// The seat reference point: where the back and pan cushions meet.
pub(super) const SRP: Vec3 = Vec3::new(0.0, 0.27, -5.32);

const BUCKET: Mat = mt(mat::SATIN, 0.30, 0.31, 0.32).pat(pat::PIT);
const BUCKET_DK: Mat = mt(mat::SATIN, 0.10, 0.104, 0.11).pat(pat::PIT);
const CUSHION: Mat = mt(mat::FABRIC, 0.050, 0.055, 0.048).pat(pat::MESH);
const CUSHION_DK: Mat = mt(mat::FABRIC, 0.030, 0.033, 0.030).pat(pat::MESH);
const WEB: Mat = mt(mat::FABRIC, 0.040, 0.050, 0.032).pat(pat::WEBBING);
const WEB_RED: Mat = mt(mat::FABRIC, 0.30, 0.028, 0.022).pat(pat::WEBBING);
const YELLOW: Mat = mt(mat::PAINT, 0.62, 0.45, 0.012);
const RAIL: Mat = mt(mat::SATIN, 0.06, 0.062, 0.066).pat(pat::PIT);

/// Points on the seat: `a` forward of the reference point along the pan, x across.
pub(super) fn pan(x: f32, a: f32, h: f32) -> Vec3 {
    SRP + Vec3::new(x, a * 0.10 + h, -a)
}
fn back_dir() -> Vec3 {
    Vec3::new(0.0, 1.0, 0.24).normalize()
}
/// Points up the back: `b` up it, `h` out in front of it.
fn back(x: f32, b: f32, h: f32) -> Vec3 {
    let up = back_dir();
    let fwd = Vec3::new(0.0, up.z, -up.y);
    SRP + Vec3::X * x + up * b + fwd * h
}

/// A closed loop of flat bar along `pts` (a handle): `hw` half its thickness
/// across (along `out`), `hd` half its width in the loop's plane.
fn bar(m: &mut Mesh, mm: &Mat, pts: &[Vec3], out: Vec3, hw: f32, hd: f32) {
    let n = pts.len();
    let segs = 16;
    let p = 3.0;
    let mut rows = Vec::new();
    let mut along = 0.0;
    for i in 0..n {
        if i > 0 {
            along += (pts[i] - pts[i - 1]).length();
        }
        let t = (pts[(i + 1).min(n - 1)] - pts[i.saturating_sub(1)]).normalize();
        let o = (out - t * out.dot(t)).normalize();
        let b = t.cross(o);
        let row: Vec<SP> = (0..=segs).map(|k| {
            let a = k as f32 / segs as f32 * TAU;
            let (c, s) = (a.cos(), a.sin());
            let ex = c.signum() * c.abs().powf(2.0 / p);
            let ey = s.signum() * s.abs().powf(2.0 / p);
            (pts[i] + o * (ex * hw) + b * (ey * hd), [a * hd, along], 0.0)
        }).collect();
        rows.push(row);
    }
    m.grid(mm, &rows, true, true);
}

/// One side firing handle: a flat yellow D standing on the bucket's side,
/// its rounded grip forward with black stripes on it.
fn eject_handle(m: &mut Mesh, s: f32) {
    let foot = pan(s * 0.236, 0.30, 0.050);
    let out = Vec3::X * s;
    // in its own plane (y up, z forward): the straight back leg, the D round to the front
    let at = |y: f32, f: f32| foot + Vec3::new(0.0, y, -f);
    let mut d = vec![at(0.0, 0.0), at(0.060, 0.0), at(0.118, 0.004)];
    for k in 1..=10 {
        let a = PI * 0.5 * (1.0 - k as f32 / 10.0);
        d.push(at(0.072 + 0.050 * a.sin(), 0.034 + 0.046 * (PI * 0.5 - a).sin()));
    }
    let grip_from = d.len() - 1;
    for k in 1..=8 {
        let t = k as f32 / 8.0;
        d.push(at(0.072 - 0.064 * t, 0.080 + 0.006 * (t * PI).sin()));
    }
    let grip_to = d.len() - 1;
    for k in 1..=6 {
        let a = PI * 0.5 * k as f32 / 6.0;
        d.push(at(0.008 - 0.008 * a.sin(), 0.080 - 0.080 * (1.0 - a.cos()).min(1.0)));
    }
    bar(m, &YELLOW, &d[..=grip_from], out, 0.0048, 0.0090);
    bar(m, &hp::stripes(0.016, true), &d[grip_from..=grip_to], out, 0.0058, 0.0105);
    bar(m, &YELLOW, &d[grip_to..], out, 0.0048, 0.0090);
    // The slot it stands in, on the bucket's top edge.
    m.rbox(&BUCKET_DK, foot + Vec3::new(0.0, -0.004, -0.040), Vec3::new(0.010, 0.006, 0.050), 0.003, Quat::IDENTITY);
}

pub(super) fn seat(m: &mut Mesh) {
    let up = back_dir();
    let tilt = Quat::from_rotation_arc(Vec3::Y, up);
    let pan_rot = Quat::from_rotation_x(0.10);
    // The bucket: its sides (light grey) either side of the pan and up the
    // back, the rails behind it on the catapult.
    for s in [-1.0f32, 1.0] {
        m.rbox(&BUCKET, pan(s * 0.236, 0.21, -0.045), Vec3::new(0.008, 0.105, 0.245), 0.005, pan_rot);
        // the bucket side's raised front edge, rounded over for the legs
        m.tube(&BUCKET, &[pan(s * 0.236, 0.44, -0.12), pan(s * 0.236, 0.455, -0.02), pan(s * 0.236, 0.42, 0.055)], &|_| 0.009, 10, true);
        m.rbox(&BUCKET, back(s * 0.224, 0.30, -0.045), Vec3::new(0.008, 0.33, 0.05), 0.004, tilt);
        m.rbox(&RAIL, back(s * 0.13, 0.48, -0.17), Vec3::new(0.018, 0.55, 0.022), 0.005, tilt);
        // rivets down the bucket side
        for k in 0..7 {
            let p = pan(s * 0.2445, 0.02 + k as f32 * 0.065, -0.02);
            m.screw(&SCREW_PAINT, p, Vec3::X * s, 0.0018, k as f32 + s);
        }
        eject_handle(m, s);
    }
    // The survival kit under the cushion, its release handle.
    m.rbox(&BUCKET_DK, pan(0.0, 0.22, -0.10), Vec3::new(0.21, 0.06, 0.23), 0.02, pan_rot);
    // Cushions: the pan (with its thigh rolls), the back in two parts, the headrest pad.
    m.rbox(&CUSHION, pan(0.0, 0.23, -0.028), Vec3::new(0.212, 0.030, 0.225), 0.022, pan_rot);
    for s in [-1.0f32, 1.0] {
        m.tube(&CUSHION, &[pan(s * 0.165, 0.10, 0.008), pan(s * 0.175, 0.40, 0.012)], &|_| 0.018, 12, true);
    }
    m.rbox(&CUSHION, back(0.0, 0.17, 0.028), Vec3::new(0.19, 0.14, 0.028), 0.022, tilt);
    m.rbox(&CUSHION, back(0.0, 0.47, 0.024), Vec3::new(0.18, 0.15, 0.026), 0.022, tilt);
    // The headrest: a padded block on the front of the parachute container.
    m.rbox(&CUSHION_DK, back(0.0, 0.76, 0.034), Vec3::new(0.10, 0.085, 0.034), 0.028, tilt);
    m.rbox(&BUCKET, back(0.0, 0.32, -0.02), Vec3::new(0.215, 0.33, 0.012), 0.006, tilt);
    m.rbox(&BUCKET_DK, back(0.0, 0.76, -0.085), Vec3::new(0.165, 0.15, 0.095), 0.04, tilt);
    // The drogue mortar's can on the right of the head box, the pitot booms on top.
    m.lathe(&BUCKET, back(0.135, 0.80, -0.12), up, &[[0.034, 0.0], [0.034, 0.17], [0.030, 0.18], [0.0, 0.18]], 18, false);
    for s in [-1.0f32, 1.0] {
        m.lathe(&STEEL, back(s * 0.07, 0.90, -0.06), up, &[[0.008, 0.0], [0.008, 0.012], [0.005, 0.03], [0.0, 0.042]], 10, false);
    }
    // Warning placards on the head box's sides.
    for s in [-1.0f32, 1.0] {
        let c = back(s * 0.166, 0.78, -0.085);
        let f = Face::new(c, -Vec3::Z * s, up);
        rect(m, &legend_mat(style::RED_PLACARD, sid("EJECTION SEAT"), BUCKET_DK.col), c + Vec3::X * s * 0.0005, f.ax, f.ay, 0.045, 0.012);
    }
    // Harness: shoulder straps down the back onto the pan, lap belts from
    // the bucket sides, their fittings; leg restraint lines.
    for s in [-1.0f32, 1.0] {
        let sh: Vec<Vec3> = hp::catmull(&[back(s * 0.07, 0.66, 0.05), back(s * 0.075, 0.50, 0.054), back(s * 0.09, 0.26, 0.060), back(s * 0.11, 0.08, 0.06), pan(s * 0.14, 0.05, 0.004), pan(s * 0.15, 0.14, 0.003)], 5);
        hp::strap(m, &WEB, &sh, 0.044, &|p| if p.y > SRP.y + 0.04 { Vec3::new(0.0, up.z, -up.y) } else { Vec3::Y });
        let end = pan(s * 0.15, 0.15, 0.006);
        m.rbox(&ALU, end, Vec3::new(0.022, 0.005, 0.03), 0.003, pan_rot);
        m.rbox(&STEEL, end + Vec3::new(0.0, 0.004, -0.032), Vec3::new(0.02, 0.004, 0.006), 0.002, pan_rot);
        let lap: Vec<Vec3> = hp::catmull(&[pan(s * 0.235, 0.06, 0.03), pan(s * 0.22, 0.10, 0.004), pan(s * 0.17, 0.24, 0.002), pan(s * 0.10, 0.30, 0.002)], 5);
        hp::strap(m, &WEB, &lap, 0.05, &|_| Vec3::Y);
        m.rbox(&ALU, pan(s * 0.09, 0.31, 0.006), Vec3::new(0.025, 0.005, 0.02), 0.003, pan_rot);
        let leg: Vec<Vec3> = hp::catmull(&[Vec3::new(s * 0.20, hp::FLOOR + 0.005, -5.82), Vec3::new(s * 0.21, hp::FLOOR + 0.04, -5.78), pan(s * 0.205, 0.46, -0.05), pan(s * 0.20, 0.40, 0.004)], 5);
        hp::strap(m, &WEB_RED, &leg, 0.022, &|p| if p.z < -5.76 { Vec3::new(0.0, 0.3, 1.0).normalize() } else { Vec3::Y });
    }
    // The emergency oxygen's green ring on the left of the kit.
    let ox = pan(-0.236, 0.08, 0.02);
    let ring: Vec<Vec3> = (0..=16).map(|k| {
        let a = k as f32 / 16.0 * TAU;
        ox + Vec3::new(-0.010, 0.012 * a.sin(), 0.016 * a.cos())
    }).collect();
    m.tube(&mt(mat::PAINT, 0.03, 0.22, 0.05), &ring, &|_| 0.0035, 8, false);
    // The emergency release (manual chute) handle low on the right, behind the firing handle.
    let er = pan(0.247, 0.10, 0.012);
    m.rbox(&BUCKET_DK, er, Vec3::new(0.008, 0.010, 0.028), 0.003, pan_rot);
    m.tube(&hp::stripes(0.012, true), &[er + Vec3::new(0.012, 0.0, 0.022), er + Vec3::new(0.012, 0.004, -0.022)], &|_| 0.0055, 10, true);
    // The oxygen and comm hose from the seat's left, drooping over the console.
    let hose = hp::catmull(&[pan(-0.22, 0.05, 0.05), pan(-0.24, 0.12, 0.10), Vec3::new(-0.26, hp::CON_Y + 0.025, -5.28), Vec3::new(-0.30, hp::CON_Y + 0.018, -5.15), Vec3::new(-0.36, hp::CON_Y + 0.03, -5.00)], 8);
    m.tube(&mt(mat::RUBBER, 0.055, 0.065, 0.040).pat(pat::HOSE), &hose, &|_| 0.011, 12, true);
}

/// The rudder pedals and the box they hang from under the panel. Each pedal
/// swings fore and aft with the rudder and tips on its toe-brake hinge; its
/// hotspot is the lower half of the tread, held for that wheel's brake.
pub(super) fn pedals(b: &mut Builder) {
    let tread = mt(mat::RUBBER, 0.028, 0.028, 0.030);
    let metal = mt(mat::SATIN, 0.08, 0.082, 0.088).pat(pat::PIT);
    for s in [-1.0f32, 1.0] {
        let mut p = Mesh::default();
        let pv = Vec3::new(s * 0.125, 0.40, -6.56);
        let pc = Vec3::new(s * 0.125, 0.235, -6.50);
        p.tube(&metal, &[pv, pc + Vec3::new(0.0, 0.03, 0.0)], &|_| 0.011, 12, true);
        let tilt = Quat::from_rotation_x(-0.42);
        let face = |x: f32, y: f32, h: f32| pc + tilt * Vec3::new(x, y, 0.012 + h);
        // The plate, its rim turned up at the sides, the tread bars across it.
        p.rbox(&metal, face(0.0, 0.0, 0.0), Vec3::new(0.052, 0.078, 0.008), 0.006, tilt);
        for sx in [-1.0f32, 1.0] {
            p.rbox(&metal, face(sx * 0.050, 0.0, 0.010), Vec3::new(0.004, 0.072, 0.008), 0.003, tilt);
        }
        for k in 0..8 {
            p.rbox(&tread, face(0.0, -0.062 + k as f32 * 0.0175, 0.0095), Vec3::new(0.043, 0.0042, 0.0022), 0.0015, tilt);
        }
        // The toe-brake hinge across the plate's foot, and the heel rest.
        p.tube(&STEEL, &[face(-0.046, -0.072, 0.006), face(0.046, -0.072, 0.006)], &|_| 0.0035, 8, true);
        p.rbox(&metal, pc + Vec3::new(0.0, -0.082, 0.040), Vec3::new(0.052, 0.010, 0.006), 0.004, Quat::from_rotation_x(0.6));
        for (k, sx) in [-1.0f32, 1.0].into_iter().enumerate() {
            p.screw(&SCREW_BLACK, face(sx * 0.040, 0.068, 0.0085), tilt * Vec3::Z, 0.0022, k as f32 + s);
        }
        let piece = b.add("rudder pedal", G_ENGINE, p, Anim::hinge2(Drive::new(Input::Yaw, s * 0.16), Drive::new(Input::Brake(s), 0.14)), pv, Vec3::X, None);
        let pad = face(0.0, -0.035, 0.012);
        b.pieces[piece].hotspot = Some(Hotspot::hold(pad - pv, 0.036, if s < 0.0 { "brake_left" } else { "brake_right" }));
    }
    let mut pb = Mesh::default();
    pb.tube(&BUCKET_DK, &[Vec3::new(-0.20, 0.40, -6.56), Vec3::new(0.20, 0.40, -6.56)], &|_| 0.014, 12, true);
    pb.rbox(&BUCKET_DK, Vec3::new(0.0, 0.42, -6.65), Vec3::new(0.22, 0.04, 0.10), 0.01, Quat::IDENTITY);
    // The pedal adjustment crank's handle on the box's face.
    pb.lathe(&hp::KNOB, Vec3::new(0.0, 0.43, -6.548), Vec3::Z, &[[0.012, 0.0], [0.012, 0.006], [0.008, 0.010], [0.0, 0.011]], 14, false);
    b.fixed("pedal box", G_ENGINE, pb);
}
