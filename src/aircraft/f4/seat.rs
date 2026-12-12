//! The Martin-Baker Mk H7 ejection seat (the F-4E's, both cockpits), its own
//! rather than the Hornet's SJU-5/6: the tall headbox with the face-curtain
//! firing handle over the crewman's head, the lower firing handle between
//! the knees, the seat bucket with the rigid survival kit under the cushion,
//! the guide rails and the catapult behind, the parachute harness (tan torso
//! straps with Koch fittings, grey lap belts) and the leg restraint lines.
//!
//! References: Heatblur F-4E manual, "Stick and Seat"
//! (https://f4.manuals.heatblur.se/cockpit/pilot/stick_seat.html) and its
//! pilot_seat view; Martin-Baker Mk H7 descriptions (face curtain and
//! seat-pan firing handles). Sizes are estimates.
use super::*;
use crate::aircraft::b747::deck::{legend_mat, rect, sid, style, Face};
use crate::aircraft::fa18::pit as hp;
use glam::{Quat, Vec3};
use std::f32::consts::PI;

const BUCKET: Mat = mt(mat::PAINT, 0.030, 0.031, 0.033);
const CUSHION: Mat = mt(mat::FABRIC, 0.040, 0.046, 0.058).pat(pat::MESH);
const KIT: Mat = mt(mat::SATIN, 0.055, 0.065, 0.040);
const TAN: Mat = mt(mat::FABRIC, 0.26, 0.17, 0.075).pat(pat::WEBBING);
const BELT: Mat = mt(mat::FABRIC, 0.13, 0.14, 0.15).pat(pat::WEBBING);
const LEGLINE: Mat = mt(mat::FABRIC, 0.30, 0.03, 0.02).pat(pat::WEBBING);
const FITTING: Mat = mt(mat::STEEL, 0.50, 0.51, 0.52);

/// The seat's frame: its reference point (where the back and pan cushions
/// meet), the back's up direction (leaning back 17 degrees) and forward.
struct S {
    srp: Vec3,
    up: Vec3,
    fwd: Vec3,
}
impl S {
    fn pan(&self, x: f32, a: f32, h: f32) -> Vec3 {
        self.srp + Vec3::new(x, a * 0.12 + h, -a)
    }
    fn back(&self, x: f32, b: f32, h: f32) -> Vec3 {
        self.srp + Vec3::X * x + self.up * b + self.fwd * h
    }
}

pub(super) fn seat(m: &mut Mesh, srp: Vec3) {
    let up = Vec3::new(0.0, 1.0, 0.31).normalize();
    let s = S { srp, up, fwd: Vec3::new(0.0, up.z, -up.y) };
    let tilt = Quat::from_rotation_arc(Vec3::Y, up);
    let pan_rot = Quat::from_rotation_x(0.12);
    // The bucket: side plates, lightened, up to the arm line; the back plate.
    for x in [-1.0f32, 1.0] {
        let st = m.v.len();
        m.rbox(&BUCKET, s.pan(x * 0.228, 0.20, -0.05), Vec3::new(0.007, 0.075, 0.23), 0.004, pan_rot);
        m.rbox(&BUCKET, s.back(x * 0.218, 0.22, -0.05), Vec3::new(0.007, 0.25, 0.06), 0.004, tilt);
        crate::aircraft::f4::controls::wear_from(m, st, &|p| 0.25 * smoothstep(0.02, 0.06, p.y - srp.y));
        // The guide rails and their rollers, behind.
        m.rbox(&hp::GREY_DK, s.back(x * 0.12, 0.45, -0.165), Vec3::new(0.016, 0.62, 0.020), 0.004, tilt);
        for k in 0..3 {
            m.lathe(&FITTING, s.back(x * 0.140, 0.15 + k as f32 * 0.30, -0.165), Vec3::X * x, &[[0.011, 0.0], [0.011, 0.008]], 12, true);
        }
    }
    // The catapult tube between the rails.
    m.tube(&hp::GREY_DK, &[s.back(0.0, -0.10, -0.175), s.back(0.0, 1.02, -0.175)], &|_| 0.032, 16, true);
    m.rbox(&BUCKET, s.back(0.0, 0.25, -0.03), Vec3::new(0.214, 0.27, 0.010), 0.005, tilt);
    // The rigid survival kit under the cushion, its lid's olive green; the cushion on top.
    m.rbox(&KIT, s.pan(0.0, 0.21, -0.075), Vec3::new(0.205, 0.045, 0.215), 0.012, pan_rot);
    m.rbox(&CUSHION, s.pan(0.0, 0.22, -0.018), Vec3::new(0.206, 0.024, 0.218), 0.020, pan_rot);
    // The back pad.
    m.rbox(&CUSHION, s.back(0.0, 0.26, 0.012), Vec3::new(0.195, 0.24, 0.024), 0.020, tilt);
    // The headbox: tall, the parachute packed in it; the head pad on its front.
    let hb = s.back(0.0, 0.70, -0.055);
    m.rbox(&BUCKET, hb, Vec3::new(0.150, 0.170, 0.105), 0.035, tilt);
    m.rbox(&CUSHION, s.back(0.0, 0.66, 0.056), Vec3::new(0.105, 0.085, 0.016), 0.014, tilt);
    for x in [-1.0f32, 1.0] {
        // The canopy breakers on top of it.
        m.lathe(&FITTING, s.back(x * 0.095, 0.875, -0.07), up, &[[0.010, 0.0], [0.010, 0.012], [0.005, 0.032], [0.0, 0.042]], 10, false);
        // The warning triangle's placard on each side.
        let c = s.back(x * 0.151, 0.70, -0.06);
        let f = Face::new(c + Vec3::X * x * 0.001, -Vec3::Z * x, up);
        rect(m, &legend_mat(style::RED_PLACARD, sid("EJECTION SEAT"), BUCKET.col), f.o, f.ax, f.ay, 0.045, 0.012);
    }
    // The face curtain handle: two striped loops over the top front of the
    // headbox, reached for overhead and pulled down over the face.
    for x in [-1.0f32, 1.0] {
        let c = s.back(x * 0.062, 0.865, 0.050);
        let pts: Vec<Vec3> = (0..=14).map(|i| {
            let a = PI * i as f32 / 14.0;
            c + Vec3::X * (0.038 * a.cos()) + s.fwd * (0.040 * a.sin()) + up * (0.022 * a.sin())
        }).collect();
        m.tube(&hp::stripes(0.014, true), &pts, &|_| 0.0068, 10, true);
    }
    m.rbox(&BUCKET, s.back(0.0, 0.858, 0.040), Vec3::new(0.115, 0.012, 0.014), 0.005, tilt);
    // The lower firing handle at the front of the seat pan, between the knees.
    let c = s.pan(0.0, 0.445, -0.030);
    let lp: Vec<Vec3> = (0..=18).map(|i| {
        let a = PI * i as f32 / 18.0;
        c + Vec3::new(-0.042 * a.cos(), 0.045 * a.sin(), -0.020 * a.sin())
    }).collect();
    m.tube(&hp::stripes(0.012, true), &lp, &|_| 0.0072, 10, true);
    m.rbox(&BUCKET, c + Vec3::new(0.0, -0.006, 0.004), Vec3::new(0.058, 0.012, 0.016), 0.004, Quat::IDENTITY);
    // The harness: tan shoulder straps from the headbox down over the back
    // pad to their Koch fittings, grey lap belts, the red leg restraint lines.
    for x in [-1.0f32, 1.0] {
        let sh = hp::catmull(&[s.back(x * 0.06, 0.78, 0.045), s.back(x * 0.07, 0.56, 0.042), s.back(x * 0.09, 0.32, 0.044), s.back(x * 0.11, 0.10, 0.045), s.pan(x * 0.13, 0.05, 0.010), s.pan(x * 0.14, 0.14, 0.008)], 5);
        hp::strap(m, &TAN, &sh, 0.044, &|p| if p.y > srp.y + 0.05 { s.fwd } else { Vec3::Y });
        let end = s.pan(x * 0.14, 0.16, 0.012);
        m.rbox(&FITTING, end, Vec3::new(0.022, 0.005, 0.028), 0.003, pan_rot);
        m.lathe(&FITTING, end + Vec3::new(0.0, 0.006, -0.004), Vec3::Y, &[[0.009, 0.0], [0.009, 0.004], [0.0, 0.005]], 12, false);
        let lap = hp::catmull(&[s.pan(x * 0.225, 0.06, 0.03), s.pan(x * 0.21, 0.10, 0.008), s.pan(x * 0.16, 0.24, 0.006), s.pan(x * 0.07, 0.30, 0.006)], 5);
        hp::strap(m, &BELT, &lap, 0.048, &|_| Vec3::Y);
        let leg = hp::catmull(&[Vec3::new(x * 0.20, srp.y - 0.10, srp.z - 0.48), Vec3::new(x * 0.21, srp.y - 0.06, srp.z - 0.45), s.pan(x * 0.205, 0.44, -0.04), s.pan(x * 0.20, 0.38, 0.006)], 5);
        hp::strap(m, &LEGLINE, &leg, 0.020, &|p| if p.z < srp.z - 0.43 { Vec3::new(0.0, 0.3, 1.0).normalize() } else { Vec3::Y });
    }
    // The lap belts' buckle in the middle.
    m.rbox(&FITTING, s.pan(0.0, 0.31, 0.010), Vec3::new(0.035, 0.006, 0.026), 0.004, pan_rot);
    // Seat height switch on the right of the bucket; drogue gun on the left; the harness release handle.
    m.rbox(&hp::BLK, s.pan(0.236, 0.32, 0.03), Vec3::new(0.006, 0.010, 0.014), 0.003, pan_rot);
    m.tube(&hp::GREY_DK, &[s.back(-0.24, 0.55, -0.08), s.back(-0.24, 0.95, -0.08)], &|_| 0.017, 12, true);
    m.rbox(&mt(mat::PAINT, 0.42, 0.33, 0.03), s.pan(0.24, 0.12, 0.03), Vec3::new(0.008, 0.012, 0.03), 0.004, pan_rot);
    // The oxygen and comm hose from the kit, over the left console.
    let hose = hp::catmull(&[s.pan(-0.21, 0.08, 0.04), s.pan(-0.24, 0.14, 0.09), Vec3::new(-0.27, srp.y + 0.19, srp.z + 0.02), Vec3::new(-0.32, srp.y + 0.18, srp.z + 0.14)], 8);
    m.tube(&mt(mat::RUBBER, 0.055, 0.075, 0.040).pat(pat::HOSE), &hose, &|_| 0.011, 12, true);
}
