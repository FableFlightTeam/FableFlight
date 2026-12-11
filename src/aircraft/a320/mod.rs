//! The Airbus A320neo: the A320-251N, two CFM LEAP-1A26s and sharklets, the
//! 79.0 t weight variant. Modelled in Blender by assets/blender/a320.py (the
//! exterior and everything that moves on it, the flight deck and the
//! passenger cabin); this file animates it, makes the flight deck's controls
//! clickable and flies it. Dimensions, sources and what is estimated are in
//! docs/a320-airframe.md: the Airbus Aircraft Characteristics (the "AC")
//! https://mediaassets.airbus.com/pm_38_916_916266-iujedqawwy.pdf?fileName=aca32001-jul-2026-2.pdf
//! for the airframe, the LEAP-1A type certificate data sheet for the engines
//! https://www.caa.co.uk/Documents/Download/3939/984aa08e-5352-4da9-824b-309ec7cec37d/3707
//!
//! The flap lever is the A350's (0, 1, 2, 3, FULL, CONF 1+F on the ground:
//! `LAW`), and so are the normal law, the displays (drawn from the A350's,
//! deck350.wgsl) and the autopilot's controls.
//!
//! Body frame as everywhere: +X right, +Y up, -Z forward, origin at the
//! centre of gravity. Drawing positions are given as `d` (m behind the radome's
//! tip) and `h` (m above the ground, at rest): `bz(d)`, `by(h)`.
use super::a350::{fillet, hermite, lerpf, pl, densify, Section};
use super::b747::deck::{legend_mat, sid, style};
use super::*;
use crate::airframe::*;
use glam::Vec2;
use std::collections::HashMap;

const KT: f64 = 1.0 / 1.94384;

// ---------------------------------------------------------------- the frame (in step with a320.py)

/// The reference centre of gravity behind the radome's tip, and its height
/// above the ground with the aircraft at rest (m).
pub const CG_D: f32 = 16.393;
pub const CG_H: f32 = 3.30;
/// Body z and y of a drawing station `d` (m behind the radome's tip) and height `h` (m above the ground).
pub const fn bz(d: f32) -> f32 {
    d - CG_D
}
pub const fn by(h: f32) -> f32 {
    h - CG_H
}

/// The radome's joint and the flight deck's aft bulkhead, where the nose section ends (body z).
pub const RADOME_Z: f32 = bz(0.95);
pub const DECK_Z: f32 = bz(4.40);
/// The flight deck's and the cabin's floor (body y): door 1's sill (AC).
pub const FLOOR_Y: f32 = by(3.46);
/// The captain's design eye: 0.53 m left of the centreline, 2.41 m behind the radome's tip, 4.56 m up (the AC's).
pub const EYE: Vec3 = Vec3::new(-0.53, by(4.56), bz(2.41));
/// A passenger's eye, in the window seat of row 19 on the left, stooping a little to look out (a320.py `PAX_EYE`).
pub const PAX_EYE: Vec3 = Vec3::new(-1.42, by(4.50), bz(20.05));

/// The fuselage's sections (a320.py `FUSE_DH`): station d, half width, top,
/// height of the widest point, bottom (h), superellipse exponents of the
/// upper and lower half. A smooth curve (`hermite`) runs through them.
#[rustfmt::skip]
const FUSE: [[f32; 7]; 53] = [
    [0.00, 0.000, 3.110, 3.110, 3.110, 2.0, 2.0],
    [0.008, 0.075, 3.183, 3.110, 3.038, 2.0, 2.0],
    [0.03, 0.143, 3.250, 3.110, 2.975, 2.0, 2.0],
    [0.10, 0.258, 3.375, 3.112, 2.850, 2.0, 2.0],
    [0.20, 0.362, 3.510, 3.120, 2.705, 2.0, 2.0],
    [0.30, 0.455, 3.618, 3.130, 2.595, 2.0, 2.0],
    [0.45, 0.585, 3.740, 3.145, 2.490, 2.0, 2.0],
    [0.60, 0.700, 3.850, 3.160, 2.410, 2.0, 2.0],
    [0.80, 0.830, 3.975, 3.185, 2.320, 2.0, 2.0],
    [1.00, 0.945, 4.080, 3.215, 2.250, 2.05, 2.0],
    [1.25, 1.080, 4.205, 3.260, 2.165, 2.12, 2.0],
    [1.50, 1.185, 4.400, 3.310, 2.100, 2.20, 2.0],
    [1.75, 1.275, 4.650, 3.365, 2.030, 2.25, 2.0],
    [2.00, 1.362, 4.880, 3.420, 1.978, 2.25, 2.0],
    [2.25, 1.448, 5.055, 3.475, 1.938, 2.22, 2.0],
    [2.50, 1.525, 5.195, 3.525, 1.890, 2.20, 2.0],
    [2.75, 1.595, 5.315, 3.570, 1.860, 2.18, 2.0],
    [3.00, 1.655, 5.405, 3.615, 1.830, 2.15, 2.0],
    [3.50, 1.765, 5.560, 3.690, 1.800, 2.10, 2.0],
    [4.00, 1.855, 5.690, 3.750, 1.785, 2.05, 2.0],
    [4.50, 1.915, 5.785, 3.800, 1.780, 2.0, 2.0],
    [5.00, 1.950, 5.860, 3.830, 1.780, 2.0, 2.0],
    [5.50, 1.970, 5.895, 3.845, 1.780, 2.0, 2.0],
    [6.00, 1.975, 5.915, 3.850, 1.780, 2.0, 2.0],
    [7.00, 1.975, 5.920, 3.850, 1.780, 2.0, 2.0],
    [10.5, 1.975, 5.920, 3.850, 1.780, 2.0, 2.0],
    [11.2, 1.975, 5.920, 3.850, 1.740, 2.0, 2.3],
    [12.0, 1.975, 5.920, 3.850, 1.670, 2.0, 3.0],
    [13.0, 1.975, 5.920, 3.850, 1.630, 2.0, 4.0],
    [14.5, 1.975, 5.920, 3.850, 1.620, 2.0, 4.8],
    [18.6, 1.975, 5.920, 3.850, 1.620, 2.0, 4.8],
    [19.6, 1.975, 5.920, 3.850, 1.640, 2.0, 4.0],
    [20.6, 1.975, 5.920, 3.850, 1.690, 2.0, 3.0],
    [21.6, 1.975, 5.920, 3.850, 1.750, 2.0, 2.3],
    [22.3, 1.975, 5.920, 3.850, 1.780, 2.0, 2.0],
    [23.5, 1.975, 5.920, 3.850, 1.790, 2.0, 2.0],
    [24.5, 1.975, 5.920, 3.852, 1.825, 2.0, 2.0],
    [25.5, 1.975, 5.920, 3.865, 1.890, 2.0, 2.0],
    [26.5, 1.975, 5.920, 3.900, 1.985, 2.0, 2.0],
    [27.5, 1.972, 5.920, 3.965, 2.130, 2.0, 2.0],
    [28.5, 1.920, 5.920, 4.060, 2.325, 2.0, 2.0],
    [29.5, 1.780, 5.915, 4.180, 2.550, 2.0, 2.0],
    [30.5, 1.620, 5.895, 4.310, 2.770, 2.0, 2.0],
    [31.5, 1.435, 5.860, 4.430, 2.980, 2.0, 2.0],
    [32.5, 1.260, 5.810, 4.540, 3.220, 2.0, 2.0],
    [33.5, 1.090, 5.750, 4.640, 3.500, 2.0, 2.0],
    [34.5, 0.925, 5.700, 4.730, 3.790, 2.0, 2.0],
    [35.5, 0.760, 5.620, 4.820, 4.060, 2.0, 2.0],
    [36.0, 0.680, 5.565, 4.870, 4.190, 2.0, 2.0],
    [36.5, 0.530, 5.515, 4.915, 4.340, 2.0, 2.0],
    [37.0, 0.380, 5.430, 4.960, 4.490, 2.0, 2.0],
    [37.4, 0.250, 5.340, 4.995, 4.665, 2.0, 2.0],
    [37.57, 0.190, 5.270, 5.010, 4.750, 2.0, 2.0],
];
/// The tail cone's end (the APU's exhaust), m behind the radome's tip.
const D_TAIL: f32 = 37.57;

pub fn section(z: f32) -> Section {
    let d = z + CG_D;
    let c = |k| hermite(&FUSE, d, k);
    Section { hw: c(1).max(0.0), top: by(c(2)), mid: by(c(3)), bot: by(c(4)), p_up: c(5), p_lo: c(6) }
}

/// Half width of the skin at station z, height y (0 above or below it).
pub fn skin_half_width(z: f32, y: f32) -> f32 {
    let s = section(z);
    let (h, p) = if y >= s.mid { (s.top - s.mid, s.p_up) } else { (s.mid - s.bot, s.p_lo) };
    let f = ((y - s.mid).abs() / h.max(1e-6)).min(1.0);
    s.hw * (1.0 - f.powf(p)).max(0.0).powf(1.0 / p)
}

/// Height of the skin's upper (or lower) surface at station z, x out.
pub fn skin_height(z: f32, x: f32, upper: bool) -> f32 {
    let s = section(z);
    let p = if upper { s.p_up } else { s.p_lo };
    let f = (1.0 - (x.abs().min(s.hw) / s.hw.max(1e-6)).powf(p)).max(0.0).powf(1.0 / p);
    if upper { s.mid + (s.top - s.mid) * f } else { s.mid - (s.mid - s.bot) * f }
}

/// How far inside the skin p is (m, about; negative outside, and anywhere ahead of or behind the fuselage).
pub fn skin_depth(p: Vec3) -> f32 {
    let d = p.z + CG_D;
    if !(0.0..D_TAIL).contains(&d) {
        return -1.0;
    }
    (p.y - skin_height(p.z, p.x, false)).min(skin_height(p.z, p.x, true) - p.y).min(skin_half_width(p.z, p.y) - p.x.abs())
}

/// The point of the skin straight out from the fuselage's axis through p (a320.py `to_skin`).
pub fn to_skin(p: Vec3) -> Vec3 {
    let c = Vec3::new(0.0, section(p.z).mid, p.z);
    let r = Vec3::new(p.x, p.y - c.y, 0.0).try_normalize().unwrap_or(Vec3::Y);
    let (mut lo, mut hi) = (0.0f32, 4.0f32);
    for _ in 0..44 {
        let m = 0.5 * (lo + hi);
        if skin_depth(c + r * m) > 0.0 { lo = m } else { hi = m }
    }
    c + r * lo
}

// ---------------------------------------------------------------- the flight deck's six windows (in step with a320.py)

/// The right windshield pane's corners (x out, h) on the nose's upper skin,
/// and the right side's two lateral windows' (d, h) on the side skin; each
/// corner rounded off to its radius. The left ones are their mirror images.
const WINDSHIELD: [[f32; 2]; 4] = [[0.045, 4.215], [0.88, 4.275], [0.925, 4.725], [0.045, 4.800]];
const WS_R: [f32; 4] = [0.04, 0.08, 0.08, 0.04];
const SIDE_WINDOWS: [[[f32; 2]; 4]; 2] = [[[1.91, 4.250], [2.600, 4.150], [2.600, 4.715], [2.270, 4.710]], [[2.690, 4.150], [3.260, 4.160], [3.205, 4.700], [2.690, 4.715]]];
const SW_R: [[f32; 4]; 2] = [[0.05, 0.06, 0.05, 0.06], [0.05, 0.07, 0.10, 0.05]];

/// The station on the nose's rising crown where the upper skin, x out, is h high.
fn top_d(x: f32, h: f32) -> f32 {
    let (mut lo, mut hi) = (0.2f32, 5.0f32);
    for _ in 0..50 {
        let m = 0.5 * (lo + hi);
        if skin_height(bz(m), x, true) < by(h) { lo = m } else { hi = m }
    }
    0.5 * (lo + hi)
}

/// The opening of the windshield pane on side `s` (+1 right, -1 left): a
/// closed outline on the skin, body frame, a point every 3 cm. Its glass (the
/// "windshield" piece) lies 8 mm inside it.
pub fn windshield_outline(s: f32) -> Vec<Vec3> {
    densify(&fillet(&WINDSHIELD, &WS_R, 4), 0.03).iter().map(|q| {
        let z = bz(top_d(q.x, q.y));
        Vec3::new(s * q.x, skin_height(z, q.x, true), z)
    }).collect()
}

/// The opening of lateral window `k` (0 the forward, 1 the aft one) on side `s`, as `windshield_outline`.
#[cfg(test)]
pub fn side_window_outline(s: f32, k: usize) -> Vec<Vec3> {
    densify(&fillet(&SIDE_WINDOWS[k], &SW_R[k], 4), 0.03).iter().map(|q| {
        let (z, y) = (bz(q.x), by(q.y));
        Vec3::new(s * skin_half_width(z, y), y, z)
    }).collect()
}

/// Is this point of the skin (or near it) in one of the flight deck's window
/// openings? The lateral windows are told in side view (d, h), the
/// windshield panes in plan view (d, |x|), above the nose's lower half.
pub fn in_glazing(p: Vec3) -> bool {
    let (d, h) = (p.z + CG_D, p.y + CG_H);
    for k in 0..2 {
        let side = densify(&fillet(&SIDE_WINDOWS[k], &SW_R[k], 4), 0.05);
        if sd_poly(Vec2::new(d, h), &side) < 0.0 {
            return true;
        }
    }
    let ws: Vec<Vec2> = windshield_outline(1.0).iter().map(|q| Vec2::new(q.z + CG_D, q.x)).collect();
    h > 4.15 && sd_poly(Vec2::new(d, p.x.abs()), &ws) < 0.0
}

// ---------------------------------------------------------------- the wing (in step with a320.py)

/// The wing's tip, where the sharklet takes over (span station, m); the
/// sharklet's top is 17.90 m out.
pub const W_X1: f32 = 16.29;
const W_ROOT: f32 = 1.975;
/// The leading and trailing edges (station d) at span stations (the AC's plan view).
const WING_LE: [[f32; 2]; 2] = [[0.0, 11.885], [16.29, 20.283]];
const WING_TE: [[f32; 2]; 3] = [[0.0, 18.87], [6.42, 18.87], [16.29, 21.945]];
/// The chord plane's height (at 40% of the chord) on the centreline, its
/// rise per metre out (tan 5.1 degrees); incidence at the root and the tip (degrees).
const W_H0: f32 = 2.72;
const W_DIH: f32 = 0.089248;
const W_INC: [f32; 2] = [4.0, -0.5];

fn wing_h(x: f32) -> f32 {
    W_H0 + W_DIH * x
}

/// The right wing's section at span station x (a320.py `wing_sect`).
pub fn wing_sect(x: f32) -> Sect {
    let x = x.clamp(0.0, W_X1);
    let i = lerpf(W_INC[0], W_INC[1], ((x - W_ROOT) / (W_X1 - W_ROOT)).clamp(0.0, 1.0)).to_radians();
    let c = pl(&WING_TE, x) - pl(&WING_LE, x);
    Sect {
        le: Vec3::new(x, by(wing_h(x) + 0.4 * c * i.sin()), bz(pl(&WING_LE, x))),
        c,
        cdir: Vec3::new(0.0, -i.sin(), i.cos()),
        up: Vec3::new(-W_DIH, i.cos(), i.sin()).normalize(),
        tf: 1.0,
    }
}

fn fuse(z: f32) -> (f32, f32, f32) {
    let s = section(z);
    (s.top, s.mid, s.bot)
}

// ---------------------------------------------------------------- the model

/// Every piece of the exterior: name (as in the .blend), breakable group,
/// what it is to the damage model, and the piece it hangs from (listed before
/// it). The engines hang from the wings: they go with them.
#[rustfmt::skip]
const PIECES: &[(&str, usize, Role, Option<&str>)] = &[
    ("radome", G_PROP, Role::Other, None),
    ("nose section", G_ENGINE, Role::Other, None),
    ("windshield", G_ENGINE, Role::Other, None),
    ("windshield frame", G_ENGINE, Role::Other, None),
    ("fuselage", G_FUSE, Role::Other, None),
    ("cabin windows", G_FUSE, Role::Other, None),
    ("door 1L", G_FUSE, Role::Other, None),
    ("door 1R", G_FUSE, Role::Other, None),
    ("door 4L", G_FUSE, Role::Other, None),
    ("door 4R", G_FUSE, Role::Other, None),
    ("forward cargo door", G_FUSE, Role::Other, None),
    ("aft cargo door", G_FUSE, Role::Other, None),
    ("tail cone", G_TAIL, Role::TailCone, None),
    ("tail light", G_TAIL, Role::Other, None),
    ("APU flap", G_TAIL, Role::Other, None),
    ("fin", G_TAIL, Role::Stab, None),
    ("rudder", G_TAIL, Role::Rudder, None),
    ("stabiliser", G_TAIL, Role::Stab, None),
    ("left elevator", G_TAIL, Role::Elevator, Some("stabiliser")),
    ("right elevator", G_TAIL, Role::Elevator, Some("stabiliser")),
    ("left wing", G_LWING, Role::Other, None),
    ("right wing", G_RWING, Role::Other, None),
    ("left slat 1", G_LWING, Role::Other, None),
    ("right slat 1", G_RWING, Role::Other, None),
    ("left slat 2", G_LWING, Role::Other, None),
    ("right slat 2", G_RWING, Role::Other, None),
    ("left slat 3", G_LWING, Role::Other, None),
    ("right slat 3", G_RWING, Role::Other, None),
    ("left slat 4", G_LWING, Role::Other, None),
    ("right slat 4", G_RWING, Role::Other, None),
    ("left slat 5", G_LWING, Role::Other, None),
    ("right slat 5", G_RWING, Role::Other, None),
    ("left inboard flap", G_LWING, Role::Flap(0), None),
    ("right inboard flap", G_RWING, Role::Flap(1), None),
    ("left outboard flap", G_LWING, Role::Flap(0), None),
    ("right outboard flap", G_RWING, Role::Flap(1), None),
    ("left aileron", G_LWING, Role::Aileron(0), None),
    ("right aileron", G_RWING, Role::Aileron(1), None),
    ("left spoiler 1", G_LWING, Role::Other, None),
    ("right spoiler 1", G_RWING, Role::Other, None),
    ("left spoiler 2", G_LWING, Role::Other, None),
    ("right spoiler 2", G_RWING, Role::Other, None),
    ("left spoiler 3", G_LWING, Role::Other, None),
    ("right spoiler 3", G_RWING, Role::Other, None),
    ("left spoiler 4", G_LWING, Role::Other, None),
    ("right spoiler 4", G_RWING, Role::Other, None),
    ("left spoiler 5", G_LWING, Role::Other, None),
    ("right spoiler 5", G_RWING, Role::Other, None),
    ("left nav light", G_LWING, Role::Other, None),
    ("right nav light", G_RWING, Role::Other, None),
    ("left wing light", G_LWING, Role::Other, None),
    ("right wing light", G_RWING, Role::Other, None),
    ("left landing light", G_LWING, Role::Other, None),
    ("right landing light", G_RWING, Role::Other, None),
    ("left nacelle", G_LWING, Role::Other, None),
    ("right nacelle", G_RWING, Role::Other, None),
    ("left fan", G_LWING, Role::Other, Some("left nacelle")),
    ("right fan", G_RWING, Role::Other, Some("right nacelle")),
    ("left reverser", G_LWING, Role::Other, Some("left nacelle")),
    ("right reverser", G_RWING, Role::Other, Some("right nacelle")),
    ("nose leg", G_GEAR, Role::Gear(0), None),
    ("nose upper stay", G_GEAR, Role::Gear(0), None),
    ("nose lower stay", G_GEAR, Role::Gear(0), Some("nose leg")),
    ("nose fork", G_GEAR, Role::Gear(0), Some("nose leg")),
    ("nose upper link", G_GEAR, Role::Gear(0), Some("nose fork")),
    ("nose lower link", G_GEAR, Role::Gear(0), Some("nose fork")),
    ("nose wheel", G_GEAR, Role::Gear(0), Some("nose fork")),
    ("left main leg", G_GEAR, Role::Gear(1), None),
    ("left main upper stay", G_GEAR, Role::Gear(1), None),
    ("left main lower stay", G_GEAR, Role::Gear(1), Some("left main leg")),
    ("left main oleo", G_GEAR, Role::Gear(1), Some("left main leg")),
    ("left main upper link", G_GEAR, Role::Gear(1), Some("left main leg")),
    ("left main lower link", G_GEAR, Role::Gear(1), Some("left main oleo")),
    ("left main wheels", G_GEAR, Role::Gear(1), Some("left main oleo")),
    ("right main leg", G_GEAR, Role::Gear(2), None),
    ("right main upper stay", G_GEAR, Role::Gear(2), None),
    ("right main lower stay", G_GEAR, Role::Gear(2), Some("right main leg")),
    ("right main oleo", G_GEAR, Role::Gear(2), Some("right main leg")),
    ("right main upper link", G_GEAR, Role::Gear(2), Some("right main leg")),
    ("right main lower link", G_GEAR, Role::Gear(2), Some("right main oleo")),
    ("right main wheels", G_GEAR, Role::Gear(2), Some("right main oleo")),
    ("left nose gear door", G_ENGINE, Role::Other, None),
    ("right nose gear door", G_ENGINE, Role::Other, None),
    ("left aft nose gear door", G_ENGINE, Role::Other, None),
    ("right aft nose gear door", G_ENGINE, Role::Other, None),
    ("left main gear door", G_FUSE, Role::Other, None),
    ("right main gear door", G_FUSE, Role::Other, None),
];

/// How an exterior piece moves. Hinges point so that a positive angle puts a
/// trailing edge down (the rudder: to the right; the spoilers: up; the slats:
/// their leading edges down); the gear is modelled down and locked with its
/// oleos extended and its doors open; the flaps, slats, spoilers and
/// reversers stowed, the doors shut. A piece's `angle` (from the .blend) is
/// how far it turns to stow (the legs, their stays, the gear doors), to full
/// flap, slat, spoiler or open (the cargo doors, the APU's intake flap, the
/// landing lights), how far it slides (the reversers' sleeves, the passenger
/// doors), or how far a torque link turns per metre of compression.
fn anim(name: &str, stow: f32, axis: Vec3, fork: Vec3) -> Anim {
    let left = name.starts_with("left");
    let s = if left { -1.0 } else { 1.0 };
    let leg = if name.starts_with("nose") { 0 } else if left { 1 } else { 2 };
    if name.ends_with("cargo door") {
        Anim::hinge(Drive::new(Input::Canopy, stow))
    } else if name.starts_with("door ") {
        // the passenger doors, worked with the cargo doors by the canopy key
        Anim::slide(Drive::new(Input::Canopy, stow), axis)
    } else if name == "APU flap" {
        Anim::hinge(Drive::new(Input::Master, stow))
    } else if name.ends_with(" flap") {
        Anim::hinge(Drive::new(Input::Flaps, stow))
    } else if name.contains(" slat ") {
        Anim::hinge(Drive::new(Input::Slats, stow))
    } else if name.ends_with("aileron") {
        // 25 degrees either way, drooping 10 with the flaps (estimates)
        Anim::hinge2(Drive::new(Input::Aileron(s), 0.4363), Drive::new(Input::Flaps, 0.1745))
    } else if name.contains("spoiler") {
        // (the inboard panel is no roll spoiler)
        Anim::hinge(Drive::new(if name.ends_with(" 1") { Input::Speedbrake } else { Input::Spoiler(s) }, stow))
    } else if name.ends_with("elevator") {
        Anim::hinge(Drive::new(Input::Elevator, 0.45))
    } else if name == "stabiliser" {
        // (`Plane::trim`, radians nose up: its leading edge down)
        Anim::hinge(Drive::new(Input::Trim, -1.0))
    } else if name == "rudder" {
        Anim::hinge(Drive::new(Input::Rudder, 0.4363))
    } else if name.ends_with("reverser") {
        Anim::slide(Drive::new(Input::Reverser, stow), axis)
    } else if name.ends_with(" fan") {
        Anim::hinge(Drive::new(Input::Prop, -1.0))
    } else if name.ends_with("landing light") {
        Anim::hinge(Drive::new(Input::LandingLights, stow))
    } else if name.ends_with(" leg") || name.ends_with(" stay") {
        Anim::hinge(Drive::new(Input::Gear, -stow).smooth(0.15, 0.85).offset(stow))
    } else if name.ends_with("aft nose gear door") {
        // open as long as the leg is down
        Anim::hinge(Drive::new(Input::Gear, -stow).smooth(0.0, 0.15).offset(stow))
    } else if name.ends_with("gear door") {
        // open for the wheels to pass, shut again behind them either way
        Anim::hinge(Drive::new(Input::Gear, -stow).pulse(0.0, 0.15, 0.88, 1.0).offset(stow))
    } else if name == "nose fork" {
        // Compression is vertical wheel travel. Slide along the inclined oleo
        // while preserving that vertical displacement at the contact point.
        Anim::turn_slide(Drive::new(Input::Steer, 1.0), Drive::new(Input::Compress(0), 1.0), axis / axis.y)
    } else if name == "nose upper link" {
        // steered with the fork, but held up on the strut's collar: back down what the fork rises
        Anim::turn_slide(Drive::new(Input::Compress(0), stow), Drive::new(Input::Compress(0), -1.0), fork / fork.y)
    } else if name.ends_with(" link") {
        Anim::hinge(Drive::new(Input::Compress(leg), stow))
    } else if name.ends_with("main oleo") {
        Anim::slide(Drive::new(Input::Compress(leg), 1.0), axis)
    } else if name.ends_with("wheel") || name.ends_with("wheels") {
        Anim::hinge(Drive::new(Input::Wheel(leg), -1.0))
    } else {
        Anim::Fixed
    }
}

/// What is fixed on the flight deck, and in the passenger cabin.
const DECK: &[&str] = &["flight deck lining", "flight deck aft", "instrument panel", "glareshield", "pedestal", "overhead panel", "consoles", "crew seats"];
const CABIN: &[&str] = &["cabin sidewalls", "cabin ceiling", "cabin bins", "cabin seats", "cabin floor"];

/// What moves on the flight deck or is a mouse target: name, the piece it
/// hangs from, how it moves and what the mouse does there.
fn deck_controls() -> Vec<(&'static str, Option<&'static str>, fn(&fa18::Obj) -> (Anim, Option<Hotspot>))> {
    /// The middle of a piece, and the middle of its top, relative to its pivot.
    fn extent(o: &fa18::Obj) -> (Vec3, Vec3) {
        o.mesh.v.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), v| (lo.min(v.pos.into()), hi.max(v.pos.into())))
    }
    fn mid(o: &fa18::Obj) -> Vec3 {
        let (lo, hi) = extent(o);
        0.5 * (lo + hi) - o.pivot
    }
    fn top(o: &fa18::Obj, drop: f32) -> Vec3 {
        let (_, hi) = extent(o);
        mid(o) * Vec3::new(1.0, 0.0, 1.0) + Vec3::Y * (hi.y - o.pivot.y - drop)
    }
    fn button(o: &fa18::Obj, id: &'static str) -> (Anim, Option<Hotspot>) {
        (Anim::Fixed, Some(Hotspot::click(o.axis * 0.001, 0.0095, id)))
    }
    fn knob(o: &fa18::Obj, up: &'static str, down: &'static str, click: Option<&'static str>) -> (Anim, Option<Hotspot>) {
        let mut h = Hotspot::wheel(o.axis * 0.004, 0.0125, up, down);
        h.click = click;
        (Anim::Fixed, Some(h))
    }
    fn thrust(o: &fa18::Obj) -> (Anim, Option<Hotspot>) {
        (Anim::hinge2(Drive::new(Input::Throttle, -0.80).offset(0.14), Drive::new(Input::Reverser, 0.38)), Some(Hotspot::wheel(top(o, 0.008) + Vec3::Z * 0.008, 0.018, "throttle_up", "throttle_down")))
    }
    fn reverse(o: &fa18::Obj) -> (Anim, Option<Hotspot>) {
        (Anim::Fixed, Some(Hotspot::hold(top(o, 0.004) - Vec3::Z * 0.018, 0.010, "reversers")))
    }
    fn master(o: &fa18::Obj, n: u8) -> (Anim, Option<Hotspot>) {
        (Anim::hinge(Drive::new(Input::FuelControl(n), -0.70).offset(0.35)), Some(Hotspot::click(top(o, 0.008), 0.014, ["eng_master_1", "eng_master_2"][n as usize])))
    }
    fn bat(o: &fa18::Obj, n: u8) -> (Anim, Option<Hotspot>) {
        (Anim::slide(Drive::new(Input::Battery(n), -0.0022), o.axis), Some(Hotspot::click(Vec3::ZERO, 0.0105, ["bat_1", "bat_2"][n as usize])))
    }
    fn pedal(o: &fa18::Obj, outer: f32, id: Option<&'static str>) -> (Anim, Option<Hotspot>) {
        let (lo, _) = extent(o);
        let at = Vec3::new(mid(o).x, lo.y - o.pivot.y + 0.10, mid(o).z + 0.05);
        (Anim::hinge2(Drive::new(Input::Yaw, outer * 0.16), Drive::new(Input::Brake(outer), 0.12)), id.map(|id| Hotspot::hold(at, 0.040, id)))
    }
    vec![
        ("ctl cockpit door", None, |_| (Anim::Fixed, None)),
        ("ctl gear lever", None, |o| (Anim::slide(Drive::new(Input::GearHandle, -0.5 * o.angle).offset(0.5 * o.angle), o.axis), Some(Hotspot::click(Vec3::ZERO, 0.017, "gear")))),
        ("ctl fcu ap1", None, |o| button(o, "ap")),
        ("ctl fcu ap2", None, |o| button(o, "ap")),
        ("ctl fcu athr", None, |o| button(o, "ap_at")),
        ("ctl fcu loc", None, |o| button(o, "ap_nav")),
        ("ctl fcu alt button", None, |o| button(o, "ap_alt")),
        ("ctl fcu appr", None, |o| button(o, "ap_apr")),
        ("ctl fcu spd knob", None, |o| knob(o, "ap_spd_up", "ap_spd_down", None)),
        ("ctl fcu hdg knob", None, |o| knob(o, "ap_hdg_right", "ap_hdg_left", Some("ap_hdg"))),
        ("ctl fcu altitude knob", None, |o| knob(o, "ap_alt_up", "ap_alt_down", None)),
        ("ctl fcu vs knob", None, |o| knob(o, "ap_vs_up", "ap_vs_down", Some("ap_vs"))),
        ("ctl left baro knob", None, |_| (Anim::Fixed, Some(Hotspot::click(Vec3::ZERO, 0.011, "baro_qnh")))),
        ("ctl right baro knob", None, |_| (Anim::Fixed, Some(Hotspot::click(Vec3::ZERO, 0.011, "baro_qnh")))),
        ("ctl left nd range", None, |o| (Anim::hinge(Drive::new(Input::NdRange, -o.angle).offset(2.66)), Some(Hotspot::wheel(Vec3::ZERO, 0.0105, "nd_range_up", "nd_range_down")))),
        ("ctl right nd range", None, |o| (Anim::hinge(Drive::new(Input::NdRange, -o.angle).offset(2.66)), Some(Hotspot::wheel(Vec3::ZERO, 0.0105, "nd_range_up", "nd_range_down")))),
        ("ctl left thrust lever", None, thrust),
        ("ctl right thrust lever", None, thrust),
        ("ctl left reverser lever", Some("ctl left thrust lever"), reverse),
        ("ctl right reverser lever", Some("ctl right thrust lever"), reverse),
        // (`Plane::trim` in radians; the wheel turns back for nose up)
        ("ctl left trim wheel", None, |_| (Anim::hinge(Drive::new(Input::Trim, 20.0)), Some(Hotspot::wheel(Vec3::new(0.0, 0.112, 0.030), 0.016, "trim_down", "trim_up")))),
        ("ctl right trim wheel", None, |_| (Anim::hinge(Drive::new(Input::Trim, 20.0)), Some(Hotspot::wheel(Vec3::new(0.0, 0.112, 0.030), 0.016, "trim_down", "trim_up")))),
        ("ctl speed brake lever", None, |o| (Anim::hinge(Drive::new(Input::Speedbrake, 0.62).offset(-0.31)), Some(Hotspot::click(top(o, 0.014), 0.024, "speedbrake")))),
        ("ctl flap lever", None, |o| (Anim::hinge(Drive::new(Input::FlapLever, 0.62).offset(-0.31)), Some(Hotspot::wheel(top(o, 0.014), 0.022, "flaps_up", "flaps_down")))),
        ("ctl parking brake", None, |o| (Anim::turn_slide(Drive::new(Input::ParkingBrake, -std::f32::consts::FRAC_PI_2), Drive::new(Input::ParkingBrake, 0.006), o.axis), Some(Hotspot::click(o.axis * 0.017, 0.020, "parking_brake")))),
        ("ctl engine master 1", None, |o| master(o, 0)),
        ("ctl engine master 2", None, |o| master(o, 1)),
        ("ctl engine mode", None, |o| (Anim::hinge(Drive::new(Input::Ignition, -0.785).smooth(1.1, 1.4)), Some(Hotspot::click(o.axis * 0.010, 0.014, "eng_mode")))),
        ("ctl battery 1", None, |o| bat(o, 0)),
        ("ctl battery 2", None, |o| bat(o, 1)),
        ("ctl battery 1 off", Some("ctl battery 1"), |_| (Anim::Fixed, None)),
        ("ctl battery 2 off", Some("ctl battery 2"), |_| (Anim::Fixed, None)),
        ("ctl landing lights", None, |o| (Anim::hinge(Drive::new(Input::LandingLights, 0.90).offset(-0.45)), Some(Hotspot::click(mid(o), 0.011, "landing_lights")))),
        ("ctl left sidestick gimbal", None, |_| (Anim::hinge(Drive::new(Input::Roll, 0.30)), None)),
        ("ctl left sidestick", Some("ctl left sidestick gimbal"), |_| (Anim::hinge(Drive::new(Input::Pitch, -0.28)), None)),
        ("ctl right sidestick gimbal", None, |_| (Anim::hinge(Drive::new(Input::Roll, 0.30)), None)),
        ("ctl right sidestick", Some("ctl right sidestick gimbal"), |_| (Anim::hinge(Drive::new(Input::Pitch, -0.28)), None)),
        ("ctl left tiller", None, |_| (Anim::hinge(Drive::new(Input::Steer, -1.8)), None)),
        ("ctl right tiller", None, |_| (Anim::hinge(Drive::new(Input::Steer, -1.8)), None)),
        ("ctl left left pedal", None, |o| pedal(o, -1.0, Some("brake_left"))),
        ("ctl left right pedal", None, |o| pedal(o, 1.0, Some("brake_right"))),
        ("ctl right left pedal", None, |o| pedal(o, -1.0, None)),
        ("ctl right right pedal", None, |o| pedal(o, 1.0, None)),
    ]
}

/// The legends' styles past the 747's (deck350.wgsl `legend350`).
fn legend_style(s: &str) -> u32 {
    match s {
        "TEXT" => style::TEXT,
        "KEY" => style::KEY,
        "PB" => 11,
        "WARN" => 12,
        "CAUT" => 13,
        "LITW" => 14,
        "MIMIC" => 15,
        _ => panic!("no legend style {s:?}"),
    }
}

/// Turns quads exported as plain plates into the printed legend `text`.
fn print_legend(m: &mut Mesh, style: &str, text: &str) {
    let code = legend_style(style) + 16 * if text.is_empty() { 0 } else { sid(text) };
    for q in m.v.chunks_mut(4) {
        let c = q.iter().map(|v| Vec3::from(v.pos)).sum::<Vec3>() / q.len() as f32;
        let seed = (c.x * 17.3 + c.y * 31.1 + c.z * 7.7).sin().abs();
        for v in q {
            let mm = legend_mat(0, 0, Vec3::from_slice(&v.col[..3]));
            v.mat = [mm.id, mm.pat, v.uv[0].abs(), code as f32 + 0.05 + 0.9 * seed];
        }
    }
}

pub fn build() -> Model {
    let mut objs = fa18::load(include_bytes!("../../../assets/a320.bin.gz"), "a320");
    let take = |objs: &mut HashMap<String, fa18::Obj>, name: &str| objs.remove(name).unwrap_or_else(|| panic!("a320 model has no piece called {name:?}"));
    let mut b = Builder::default();
    let mut at: HashMap<&str, usize> = HashMap::new();
    let fork = objs["nose fork"].axis;
    for &(name, group, role, parent) in PIECES {
        let o = take(&mut objs, name);
        let k = b.add(name, group, o.mesh, anim(name, o.angle, o.axis, fork), o.pivot, o.axis, parent.map(|p| at[p]));
        b.role(k, role);
        if name == "windshield" || name == "cabin windows" {
            b.pieces[k].glass = true;
        }
        at.insert(name, k);
    }
    bake_ao(&mut b.pieces, &AoBake { vox: 0.14, reach: 5.0, rays: 24, open: &|_, _| false });
    // The skin round an interior: it shuts the light out but for its openings.
    let skin = |names: &[&str], z: [f32; 2], c: &mut Builder| {
        for name in names {
            let mut skin = b.pieces[at[name]].mesh.clone();
            skin.i = skin.i.chunks(3).filter(|t| t.iter().all(|&i| { let q = skin.v[i as usize].pos[2]; q > z[0] && q < z[1] })).flatten().copied().collect();
            c.fixed("skin (occluder)", G_ENGINE, skin);
        }
    };
    // The flight deck, with its finer bake.
    let mut c = Builder::default();
    for &name in DECK {
        let o = take(&mut objs, name);
        c.fixed(name, G_ENGINE, o.mesh);
    }
    let mut ctl: HashMap<&str, usize> = HashMap::new();
    for (name, parent, how) in deck_controls() {
        let mut o = take(&mut objs, name);
        if name.ends_with(" off") {
            print_legend(&mut o.mesh, "LITW", "OFF");
        }
        let (anim, hotspot) = how(&o);
        // (by the name the VR cockpit knows a stick to grab by)
        let shown = if name.ends_with("sidestick") { "sidestick" } else { name };
        let k = c.add(shown, G_ENGINE, o.mesh, anim, o.pivot, o.axis, parent.map(|p| ctl[p]));
        c.pieces[k].hotspot = hotspot;
        ctl.insert(name, k);
    }
    // The printed legends ("label|style|text", "|k" on a dark key), in one piece.
    let mut labels: Vec<String> = objs.keys().filter(|n| n.starts_with("label|")).cloned().collect();
    labels.sort();
    let mut legends = Mesh::default();
    for name in &labels {
        let mut o = take(&mut objs, name);
        let mut part = name.split('|').skip(1);
        print_legend(&mut o.mesh, part.next().unwrap_or(""), part.next().unwrap_or(""));
        legends.append(&o.mesh);
    }
    let k = c.fixed("flight deck legends", G_ENGINE, legends);
    c.pieces[k].occluder = false;
    let n_deck = c.pieces.len();
    skin(&["nose section", "windshield frame"], [RADOME_Z, DECK_Z + 0.05], &mut c);
    bake_ao(&mut c.pieces, &AoBake { vox: 0.02, reach: 1.6, rays: 32, open: &|_, _| false });
    c.pieces.truncate(n_deck);
    // The passenger cabin: lit through its windows and by its own lights
    // (which no light reaches it from, so the bake is lifted).
    let mut e = Builder::default();
    for &name in CABIN {
        let o = take(&mut objs, name);
        e.fixed(name, G_FUSE, o.mesh);
    }
    skin(&["fuselage"], [DECK_Z, bz(D_TAIL)], &mut e);
    bake_ao(&mut e.pieces, &AoBake { vox: 0.06, reach: 2.5, rays: 24, open: &|_, _| false });
    e.pieces.truncate(CABIN.len());
    for v in e.pieces.iter_mut().flat_map(|p| p.mesh.v.iter_mut()) {
        v.col[3] = 0.35 + 0.65 * v.col[3];
    }
    assert!(objs.is_empty(), "a320 pieces the game does not know: {:?}", objs.keys().collect::<Vec<_>>());
    for part in [c, e] {
        let off = b.pieces.len();
        for mut p in part.pieces {
            p.parent = p.parent.map(|i| i + off);
            b.pieces.push(p);
        }
    }
    Model::finish(b.pieces)
}

/// Does a look from the pilot's seat end on the flight deck, rather than out
/// through a window? Followed out to the skin: the glareshield, the overhead
/// panel and the bulkhead stop it, and it is a window where the skin is open.
pub fn sees_inside(eye: Vec3, d: Vec3) -> bool {
    let d = d.normalize_or_zero();
    let mut t = 0.04;
    while t < 6.0 {
        let q = eye + d * t;
        let (dd, h) = (q.z + CG_D, q.y + CG_H);
        if dd > 4.36 || dd < 1.20 || q.y < FLOOR_Y + 0.005 {
            return true;
        }
        // (the glareshield's hood; the overhead panel)
        if dd < 1.80 && h < 4.31 && q.x.abs() < 0.96 {
            return true;
        }
        if (2.10..3.10).contains(&dd) && q.x.abs() < 0.42 && h > 4.78 + (dd - 2.10) * 0.44 {
            return true;
        }
        if skin_depth(q) < 0.03 {
            return !in_glazing(to_skin(q));
        }
        t += 0.015;
    }
    true
}

// ---------------------------------------------------------------- the gear (in step with a320.py)

/// The tyres meet the ground with the oleos fully extended 25 cm (nose) and
/// 36 cm (mains) below it: they settle that far under the aircraft's weight at
/// rest (estimates).
const NOSE_GROUND_Y: f64 = (-0.25 - CG_H) as f64;
const MAIN_GROUND_Y: f64 = (-0.36 - CG_H) as f64;
/// Radii of the 30x8.8R15 and 46x17R20 tyres (m).
const NOSE_R: f64 = 0.381;
const MAIN_R: f64 = 0.584;
/// The axles at rest (the AC): the nose's 5.07 m behind the radome's tip, the mains' 17.71 m, 3.795 m either side.
const NOSE_AXLE_Z: f64 = (5.07 - CG_D) as f64;
const MAIN_AXLE_Z: f64 = (17.71 - CG_D) as f64;
const MAIN_X: f64 = 3.795;

// The legs' springs, dampers, tyres and brakes (estimates: no oleo data is
// public). The mains sit 1.32 m behind the centre of gravity and the nose
// wheels 11.32 m ahead of it, so at the 69.7 t of `mass` the nose leg carries
// 10.4% of the weight (71 kN) and each main leg 306 kN: the springs give them
// the static compression the model is drawn with, damped at about 0.55 of
// critical.
const fn main_leg(x: f64, name: &'static str, kick: f64) -> Leg {
    Leg {
        at: DVec3::new(x, MAIN_GROUND_Y, MAIN_AXLE_Z),
        wheel_r: MAIN_R,
        travel: 0.47,
        k: 8.5e5,
        c: 1.8e5,
        nf_max: 2.8e6,
        steer: 0.0,
        brakes: true,
        mu: 0.8,
        roll_mu: 0.012,
        brake_mu: 0.5,
        fold_vn: 5.0,
        fold_kick: DVec3::new(0.3, 0.0, kick),
        name,
        // twin 46x17R20 at about 14.4 bar (an estimate); anti-skid
        tyre: Tyre { wheels: 2, pressure: 1440.0, caster: 0.0, oleo: true, antiskid: true },
    }
}

/// The paint schemes (skin320.wgsl `livery320`), all fictional; style in
/// `colours[0][3]`:
/// - 0 "House": the model's own plain white, its fin, nacelles and sharklets navy.
/// - 1 "Orivante", 2 "Kestralis": the 747's airlines (`b747::LIVERIES`).
/// - 3 "Pikolo": a low-cost airline: the back half in its colour, cut off
///   aslant behind two stripes, a huge name across the forward windows.
/// - 4 "Tamarisso": a holiday airline: a sun's rays over the tail in three colours.
/// - 5 "Nerevia": dark all over, its line, titles and fin copper.
/// Colours: main, second, the nacelles' front ring.
#[rustfmt::skip]
pub const LIVERIES: &[Livery] = &[
    Livery { name: "House", colours: [[0.0; 4]; 4], title: "", paint: None, swatch: [[0.80, 0.80, 0.78], [0.010, 0.030, 0.085]], still: include_bytes!("../../../assets/aircraft/liveries/a320_house.png") },
    Livery { name: "Orivante", colours: [b747::ORIVANTE[0], b747::ORIVANTE[1], b747::ORIVANTE[2], [0.0; 4]], title: "ORIVANTE", paint: None, swatch: [[0.004, 0.10, 0.11], [0.80, 0.24, 0.10]], still: include_bytes!("../../../assets/aircraft/liveries/a320_orivante.png") },
    Livery { name: "Kestralis", colours: [b747::KESTRALIS[0], b747::KESTRALIS[1], b747::KESTRALIS[1], [0.0; 4]], title: "KESTRALIS", paint: None, swatch: [[0.006, 0.02, 0.10], [0.85, 0.36, 0.02]], still: include_bytes!("../../../assets/aircraft/liveries/a320_kestralis.png") },
    Livery { name: "Pikolo", colours: [[0.0, 0.27, 0.30, 3.0], [0.85, 0.55, 0.02, 0.0], [0.80, 0.80, 0.78, 0.0], [0.0; 4]], title: "PIKOLO", paint: None, swatch: [[0.0, 0.27, 0.30], [0.85, 0.55, 0.02]], still: include_bytes!("../../../assets/aircraft/liveries/a320_pikolo.png") },
    Livery { name: "Tamarisso", colours: [[0.30, 0.012, 0.045, 4.0], [0.78, 0.17, 0.02, 0.0], [0.88, 0.50, 0.06, 0.0], [0.0; 4]], title: "TAMARISSO", paint: None, swatch: [[0.30, 0.012, 0.045], [0.88, 0.50, 0.06]], still: include_bytes!("../../../assets/aircraft/liveries/a320_tamarisso.png") },
    Livery { name: "Nerevia", colours: [[0.010, 0.026, 0.052, 5.0], [0.52, 0.20, 0.075, 0.0], [0.52, 0.20, 0.075, 0.0], [0.0; 4]], title: "NEREVIA", paint: None, swatch: [[0.010, 0.026, 0.052], [0.52, 0.20, 0.075]], still: include_bytes!("../../../assets/aircraft/liveries/a320_nerevia.png") },
];

/// Its normal law (see `Law`): the A320 family's published figures, as the
/// A350's, with CONF 1+F's flaps retracting by themselves at 210 kt and its
/// VFE of 215 kt. α-prot and α-max at about 1.12 and 1.04 times the 1 g stall
/// speed (estimates).
pub static LAW: Law = Law {
    g_min: [-1.0, 0.0],
    g_flaps: 2.0,
    v_prot: 1.12,
    v_max: 1.04,
    hsp: [6.0 * KT, 16.0 * KT],
    hsp_g: 0.1,
    pitch_max: [0.5236, 0.2618],
    roll_rate: 0.2618,
    bank_hold: 0.5760,
    bank_max: [1.1694, 0.7854],
    auto_flap: Some(AutoFlap { notch: 1, flaps: ONE_F, retract: 210.0 * KT, vfe: 215.0 * KT }),
};
/// CONF 1+F's flaps, a fraction of full travel (see `flaps`).
const ONE_F: f64 = 0.33;

/// The surface-element rig (aero.rs), flown through the normal law (`LAW`) by
/// the flight control system's dynamic inversion. The tail's planforms and the
/// surfaces' spans are the model's, off the AC's plan and side views (a320.py).
/// Estimates: the sections, the surfaces' travel (elevators 30 up / 17 down,
/// rudder 25, ailerons 25, stabiliser 4 nose down to 13.5 nose up), the
/// slats' and flaps' extra lift and the flaps' effective travel (fitted to the
/// stall speeds in `SPEC`), and the fuselage's share.
pub static RIG: crate::aero::Rig = crate::aero::Rig {
    wing_foil: crate::aero::Foil2d { cl_a: 6.0, a0: -0.021, cl_max: 1.45, cd0: 0.0062, cm0: -0.04 },
    wing_strips: 14,
    // k_ind 0.0381 as the strips (which run only to the sharklets' blend, an
    // aspect ratio of 8.76) see it
    oswald: 0.965,
    flap: crate::aero::Ctrl { span: [2.1, 13.4], chord: 0.30, travel: [0.0, 0.85] },
    flap_dcl_max: 1.25,
    aileron_chord: 0.24,
    aileron_travel: [0.4363, 0.4363],
    aileron_droop: 0.1745,
    spoiler: crate::aero::Ctrl { span: [4.3, 13.28], chord: 0.13, travel: [0.0, 0.8727] },
    roll_spoiler: 0.6,
    slat_dcl_max: 0.42,
    htail: crate::aero::Planform { root: DVec3::new(0.0, by(4.70) as f64, bz(32.47) as f64), tip: DVec3::new(6.225, by(5.35) as f64, bz(35.86) as f64), chord: [3.81, 1.12], incidence: [0.0, 0.0] },
    elevator: crate::aero::Ctrl { span: [0.98, 5.95], chord: 0.31, travel: [0.5236, 0.2967] },
    trim: [0.0698, 0.2356],
    trim_stab: true,
    fin: crate::aero::Planform { root: DVec3::new(0.0, by(5.80) as f64, bz(31.26) as f64), tip: DVec3::new(0.0, by(11.78) as f64, bz(35.43) as f64), chord: [5.49, 1.71], incidence: [0.0, 0.0] },
    rudder: crate::aero::Ctrl { span: [0.22, 5.75], chord: 0.30, travel: [0.4363, 0.4363] },
    fuse: crate::aero::Fuse { cm_a: 0.6, cn_b: -0.10, cl_b: 0.0, cy_b: -0.3, cl_a: 0.0 },
    fcs: crate::aero::Fcs { g_law: true, alpha_max: 0.22, roll_rate: 0.2618, beta_cmd: 0.1396, flare_alpha: 0.12, ..crate::aero::Fcs::NONE },
    ..crate::aero::Rig::BASE
};

pub static SPEC: Spec = Spec {
    id: 13,
    rig: Some(&RIG),
    name: "Airbus A320neo",
    keys: &["a320", "a320neo", "a20n"],
    blurb: "Short-haul single-aisle airliner, 70 t. Mach 0.78 cruise at 33-39,000 ft; fly-by-wire, slats and flaps 1/2/3/FULL, about 135 kt approach. / speedbrake, Z reversers, canopy key: doors, V: a window seat in the cabin.",
    origin: None,
    ext: None,
    still: include_bytes!("../../../assets/aircraft/a320.png"),
    paint: None,
    build,
    // Estimates of how its empty mass (about 44.3 t) divides; each wing with its engine (3.2 t) and nacelle.
    groups: [("fuselage", 17_000.0), ("tail", 2_200.0), ("left wing", 10_600.0), ("right wing", 10_600.0), ("flight deck", 1_500.0), ("radome", 100.0), ("gear", 2_300.0)],
    span: W_X1,
    wing_sect,
    fuse,
    aileron: [13.44, 16.18],
    tank: [2.0, 14.0],
    tail: Tail {
        fin_y0: by(5.80),
        fin_h: 11.78 - 5.80,
        rudder_y0: by(6.02),
        rudder_h: 11.55 - 6.02,
        stab_root: 0.95,
        elev_root: 0.98,
        break_z: [bz(29.0), bz(31.0)],
        fin_base: DVec3::new(0.0, by(5.80) as f64, bz(32.6) as f64),
        fin_tip: DVec3::new(0.0, by(11.78) as f64, bz(35.9) as f64),
        stab_tip: DVec3::new(6.225, by(5.35) as f64, bz(36.1) as f64),
    },
    eye: EYE,
    eye2: Some(PAX_EYE),
    sees_inside,
    hotspots: &[],
    contacts: &[
        ([0.0, by(3.11) as f64, bz(0.0) as f64], Part::Nose),
        ([0.0, by(2.25) as f64, bz(1.0) as f64], Part::Nose),
        ([0.0, by(4.88) as f64, bz(2.0) as f64], Part::Nose),
        ([-1.36, by(3.42) as f64, bz(2.0) as f64], Part::Nose),
        ([1.36, by(3.42) as f64, bz(2.0) as f64], Part::Nose),
        ([0.0, by(1.78) as f64, bz(5.0) as f64], Part::Belly),
        ([0.0, by(1.78) as f64, bz(9.0) as f64], Part::Belly),
        ([0.0, by(1.62) as f64, bz(16.0) as f64], Part::Belly),
        ([0.0, by(1.79) as f64, bz(23.5) as f64], Part::Belly),
        ([-1.975, by(3.85) as f64, bz(7.0) as f64], Part::Side),
        ([1.975, by(3.85) as f64, bz(7.0) as f64], Part::Side),
        ([-1.975, by(3.85) as f64, bz(16.0) as f64], Part::Side),
        ([1.975, by(3.85) as f64, bz(16.0) as f64], Part::Side),
        ([-1.972, by(3.96) as f64, bz(27.5) as f64], Part::Side),
        ([1.972, by(3.96) as f64, bz(27.5) as f64], Part::Side),
        ([0.0, by(5.92) as f64, bz(7.0) as f64], Part::Roof),
        ([0.0, by(5.92) as f64, bz(16.0) as f64], Part::Roof),
        ([0.0, by(5.92) as f64, bz(28.0) as f64], Part::Roof),
        // the nacelles: under their intakes, and under their bypass exits
        ([-5.75, by(0.50) as f64, bz(12.2) as f64], Part::Pod(0)),
        ([5.75, by(0.50) as f64, bz(12.2) as f64], Part::Pod(1)),
        ([-5.75, by(0.75) as f64, bz(14.6) as f64], Part::Pod(0)),
        ([5.75, by(0.75) as f64, bz(14.6) as f64], Part::Pod(1)),
    ],
    // under the tail cone, back to the APU's exhaust
    tail_pts: &[[0.0, by(1.985) as f64, bz(26.5) as f64], [0.0, by(2.55) as f64, bz(29.5) as f64], [0.0, by(2.98) as f64, bz(31.5) as f64], [0.0, by(3.50) as f64, bz(33.5) as f64], [0.0, by(4.34) as f64, bz(36.5) as f64]],
    wing_st: [2.5 / W_X1, 5.5 / W_X1, 9.0 / W_X1, 12.5 / W_X1, 15.8 / W_X1],
    hard: [
        DVec3::new(0.0, by(3.11) as f64, bz(0.0) as f64),
        DVec3::new(-17.90, by(6.76) as f64, bz(23.4) as f64),
        DVec3::new(17.90, by(6.76) as f64, bz(23.4) as f64),
        DVec3::new(0.0, by(5.01) as f64, bz(37.57) as f64),
        DVec3::new(0.0, by(11.78) as f64, bz(35.9) as f64),
        DVec3::new(0.0, by(1.62) as f64, bz(16.0) as f64),
        DVec3::new(5.75, by(0.47) as f64, bz(12.4) as f64),
    ],
    gear: &[
        // (estimates, as the main legs': see `main_leg`)
        Leg {
            at: DVec3::new(0.0, NOSE_GROUND_Y, NOSE_AXLE_Z),
            wheel_r: NOSE_R,
            travel: 0.43,
            k: 2.85e5,
            c: 5.0e4,
            nf_max: 6.4e5,
            steer: 1.0,
            brakes: false,
            mu: 0.8,
            roll_mu: 0.013,
            brake_mu: 0.0,
            fold_vn: 4.0,
            fold_kick: DVec3::new(-0.4, 0.0, 0.0),
            name: "NOSE GEAR",
            // twin 30x8.8R15 at about 11.6 bar (an estimate)
            tyre: Tyre { wheels: 2, pressure: 1160.0, caster: 0.0, oleo: true, antiskid: true },
        },
        main_leg(-MAIN_X, "LEFT MAIN GEAR", 0.3),
        main_leg(MAIN_X, "RIGHT MAIN GEAR", -0.3),
    ],
    // The airframe sliding on the ground: the A350's scaled by mass (an estimate).
    hull: Hull { k: 3.8e6, c: 5.7e5, nf_max: 7.6e6, drag: 1.9e5 },
    hole: Hole { fus: [1.975, 2.07, by(3.85), 1.7], wing: [by(W_H0), 0.089, 0.55, 0.10], stab: [by(4.70), 0.22, 6.22], fin: [by(5.80), 5.98, 0.28, 0.14], pods: [[5.75, by(1.815), 1.25], [0.0; 3]] },
    // ---- mass, balance and aerodynamics (docs/a320-airframe.md).
    // About 44.3 t operating weight (an estimate), 16.1 t of passengers and
    // bags and half its fuel; full, it is at its 79.0 t MTOW.
    mass: 69_718.0,
    // 23,740 l at 0.785 kg/l (the AC). Two LEAP-1A26s, 0.091 kg/s each idling
    // and 0.861 at take-off (estimates); the full-thrust figure is 2.5 kg/s
    // for both, not 1.72, so that the burn, linear in thrust here, is about
    // right in the cruise (about 1.9 t/h); the third figure is the game's
    // arcade boost, not a real rating.
    fuel_kg: 18_636.0,
    fuel_flow: [0.182, 2.5, 2.7],
    // MZFW 64.3 t less the 44.3 t operating weight: 20 t at most.
    payload: [16_100.0, 20_000.0, 0.3],
    mac: 4.1935,
    cg: [0.27, 0.17, 0.40],
    fuel_arm: 0.1,
    // Pitch, yaw, roll: estimates (radii of gyration of 0.25 semispans, 0.38
    // half-lengths and 0.46 of their mean).
    inertia: DVec3::new(3.55e6, 4.96e6, 1.40e6),
    wing_area: 122.6,
    b: 35.80,
    // CD0 and k (A 10.45, e 0.80) for a lift over drag of about 17.5 in the
    // cruise; the flaps' lift from the approach speed (estimates).
    cl0: 0.26,
    cl_a: 5.2,
    cd0: 0.0193,
    k_ind: 0.0381,
    cd_gear: 0.017,
    cd_flap: [0.025, 0.045],
    flap_cl: 1.06,
    // CLmax 1.50 clean, 1.85 CONF 1, 2.20 1+F, 2.91 FULL: VS1g 107 kt FULL at
    // the 67.4 t MLW, from its 131.5 kt approach speed (1.23 VS1g; the AC).
    stall_alpha: 0.2385,
    stall_flap: 0.0,
    stall_slat: 0.0673,
    alpha_trim: 0.22,
    mcrit: 0.755,
    cd_wave: 0.0,
    spoiler_cd: 0.06,
    spoiler_cl: 0.45,
    chute: None,
    canopy_q: None,
    // The flap lever: 0, 1 (CONF 1, slats only; CONF 1+F: see `LAW`), 2, 3,
    // FULL, set by the lift each gives, not the real 10/15/20/35 degrees;
    // VFE 230/200/185/177 (1+F's 215 in `LAW`).
    flaps: &[0.0, 0.0, 18.2, 26.4, 35.0],
    vfe: &[1e9, 230.0 * KT, 200.0 * KT, 185.0 * KT, 177.0 * KT],
    flap_rate: 1.0 / 25.0,
    slats_at: 1,
    lever: None,
    gear_rate: 1.0 / 10.0,
    electric_actuators: false,
    vne: 350.0 * KT,
    mmo: 0.82,
    flutter_v: 450.0 * KT,
    inlet_mach: 0.0,
    dry_mach: 0.0,
    // Limit load 2.5 g, ultimate 3.75 g (CS 25.337).
    g_limit: 2.6,
    g_break: 3.8,
    fbw_g: 2.5,
    steer_max: 1.3,
    steer_fade: 12.0,
    // Two LEAP-1A26s, 120.64 kN each at take-off; 100% N1 is 3,856 rpm (TCDS).
    // Idle, spool rates, reverser effect and the thrust lapse are estimates.
    engine: Engine::Fan(Fan { n: 2, thrust: 120_640.0, idle: 0.20, idle_thrust: 0.035, n1_rpm: 3_856.0, spool_up: 0.55, spool_down: 0.5, reverse: 0.30, reverser_time: 2.0, boost: 1.08, mach_lapse: [0.74, 0.30], nozzle_z: bz(15.73) as f64 }),
    // (the A350's, crisper: in the air the normal law flies pitch and roll)
    handling: Handling {
        q_ref: 11_000.0,
        a_max: 1.6,
        damp_v: 68.0,
        ad_min: 0.3,
        ad_max: 1.6,
        pitch_k: 3.0,
        pitch_k_lost: 1.0,
        pitch_ctl: 0.28,
        alpha_ctl: 0.2,
        pitch_d: 5.5,
        roll_ctl: 0.8,
        roll_d: 2.9,
        roll_beta: 0.25,
        roll_clean: 0.8,
        yaw_ctl: 0.18,
        yaw_beta: 1.2,
        yaw_d: 2.5,
        dihedral: 0.08,
        adverse: 0.05,
        stall_pitch: 0.3,
        stall_drop: 0.5,
        stall_yaw: 0.8,
    },
    cruise: 128.6,
    // Vapp at `mass` with FULL: 1.23 VS1g + 5 kt, 139 kt.
    approach: (71.4, 4),
    cam_dist: 50.0,
    shadow_r: 21.0,
    rotor: None,
    floats: false,
    // (The 747's turbofans' voice for now.)
    sound: Sound::Jet,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schemes_are_drawable() {
        for (i, l) in LIVERIES.iter().enumerate() {
            assert_eq!(l.colours[0][3], i as f32, "{}: style", l.name);
            assert!(l.title.chars().count() <= 15 && l.title.chars().all(|c| c == ' ' || crate::aircraft::b747::deck::glyph(c) != 15), "{}: title {:?}", l.name, l.title);
            assert!(image::load_from_memory(l.still).is_ok(), "{}: picture", l.name);
        }
    }

    #[test]
    fn model_builds_whole() {
        let m = build();
        let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        for p in &m.pieces {
            assert!(p.mesh.v.iter().all(|v| v.pos.iter().chain(v.nrm.iter()).all(|x| x.is_finite())), "{} has NaNs", p.name);
            assert!(!p.mesh.i.is_empty(), "{} is empty", p.name);
            for v in &p.mesh.v {
                lo = lo.min(Vec3::from(v.pos));
                hi = hi.max(Vec3::from(v.pos));
            }
        }
        // 37.57 m long, 35.80 m across the sharklets, 11.76 m tall at rest (the AC).
        let (len, span, top) = (hi.z - lo.z, hi.x - lo.x, hi.y + CG_H);
        println!("{} pieces, length {len:.2} m, span {span:.2} m, height {top:.2} m", m.pieces.len());
        assert!((len - 37.57).abs() < 0.25, "{len}");
        assert!((span - 35.80).abs() < 0.15, "{span}");
        assert!((top - 11.78).abs() < 0.15, "{top}");
        // The wing in the flight and damage models is the one drawn.
        let n = 2000;
        let dx = W_X1 / n as f32;
        let (mut area, mut c2) = (0.0, 0.0);
        for i in 0..n {
            let c = wing_sect((i as f32 + 0.5) * dx).c;
            area += 2.0 * c * dx;
            c2 += 2.0 * c * c * dx;
        }
        println!("wing area {area:.1} m², mean chord {:.2} m", c2 / area);
        assert!(area > 119.0 && area < 124.0, "{area}");
    }

    #[test]
    fn gear_stows_inside_the_skin() {
        let m = build();
        let mut p = crate::plane::Plane::spawn(&SPEC, 0.6, -2.1, 1000.0, 0.0, 120.0);
        p.gear = 0.0;
        let pose = p.pose(&m.pieces);
        let wheels: Vec<usize> = m.pieces.iter().enumerate().filter(|(_, pc)| matches!(pc.role, Role::Gear(_)) && (pc.name.ends_with(" wheel") || pc.name.ends_with(" wheels"))).map(|(i, _)| i).collect();
        assert_eq!(wheels.len(), 3);
        for (i, pc) in wheels.into_iter().map(|i| (i, &m.pieces[i])) {
            let c = pose[i].transform_point3(pc.pivot);
            println!("{} stowed at {c:?}, {:.2} m inside the skin", pc.name, skin_depth(c));
            assert!(skin_depth(c) > 0.2, "{} sticks out: {c:?}", pc.name);
        }
    }

    /// As it takes the weight, the upper link's hinge stays on the strut and the fork rises.
    #[test]
    fn nose_links_follow_the_strut() {
        let m = build();
        let i = m.pieces.iter().position(|p| p.name == "nose fork").unwrap();
        let u = m.pieces.iter().position(|p| p.name == "nose upper link").unwrap();
        let mut p = crate::plane::Plane::spawn(&SPEC, 0.6, -2.1, 1000.0, 0.0, 120.0);
        p.gear = 1.0;
        p.compress[0] = 0.0;
        let before = p.pose(&m.pieces);
        p.compress[0] = 0.25;
        let after = p.pose(&m.pieces);
        let travel = after[i].transform_point3(m.pieces[i].pivot) - before[i].transform_point3(m.pieces[i].pivot);
        assert!((travel.y - 0.25).abs() < 1e-4 && travel.cross(m.pieces[i].axis).length() < 1e-4, "{travel:?}");
        let hinge = after[u].transform_point3(m.pieces[u].pivot) - before[u].transform_point3(m.pieces[u].pivot);
        assert!(hinge.length() < 1e-3, "{hinge:?}");
    }

    /// Nothing on the flight deck or in the cabin pokes out through the skin.
    #[test]
    fn interiors_fit_inside_the_skin() {
        let m = build();
        for pc in m.pieces.iter().filter(|p| DECK.contains(&p.name) || CABIN.contains(&p.name) || p.name.starts_with("ctl ")) {
            let worst = pc.mesh.v.iter().map(|v| Vec3::from(v.pos)).min_by(|a, b| skin_depth(*a).total_cmp(&skin_depth(*b))).unwrap();
            assert!(skin_depth(worst) > -0.005, "{} sticks out of the skin at d {:.2} h {:.2} x {:.2} ({:.3})", pc.name, worst.z + CG_D, worst.y + CG_H, worst.x, skin_depth(worst));
        }
    }

    #[test]
    fn the_captain_sees_out() {
        let dir = |yaw: f32, pitch: f32| Vec3::new(yaw.sin() * pitch.cos(), -pitch.sin(), -yaw.cos() * pitch.cos());
        assert!(!sees_inside(EYE, dir(0.0, 0.0)), "ahead: the windshield");
        assert!(sees_inside(EYE, dir(0.0, 0.7)), "down ahead: the panel");
        assert!(sees_inside(EYE, dir(0.0, -1.4)), "up: the overhead");
        assert!(!sees_inside(EYE, dir(-1.4, 0.1)), "to the left: the lateral window");
        assert!(sees_inside(EYE, dir(std::f32::consts::PI, 0.0)), "behind: the bulkhead");
        for s in [-1.0, 1.0] {
            for q in windshield_outline(s).iter().chain(side_window_outline(s, 0).iter()).chain(side_window_outline(s, 1).iter()) {
                assert!(skin_depth(*q).abs() < 0.01, "{q:?}");
            }
        }
        assert!(skin_depth(EYE) > 0.4 && skin_depth(PAX_EYE) > 0.3);
    }
}
