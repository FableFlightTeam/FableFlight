//! The H145 D-3's rotors as they are drawn: the five-bladed bearingless
//! main rotor (the flat "star" hub under its big dome, a flexbeam and a
//! control cuff at each blade's root, the blades with their swept tips) on
//! the shared rotor pieces (`rotorcraft::add_main_rotor`), the swashplate
//! under it, and the Fenestron's fan with its ten unevenly spaced blades.
//!
//! From [R]'s side view: the blades' root plane 3.40 m up, the dome 0.80 m
//! across (3.15 to 3.95 m aft of the nose) and 0.17 m tall, the swashplate
//! and the pitch links between the deck (2.95 m) and the blades. The blade's
//! planform (the tip's sweep and taper over its last 0.4 m), the deep cuffs
//! that run out from under the dome (0.20 m deep at the hub against the
//! dome's 0.80 m, measured on [P2], thinning into the blade by 1.2 m out)
//! and the finish (grey, a metal erosion shield on the outer leading edge,
//! amber tips: `finish_h145`) are from the photographs [P2] to [P7]
//! `details.rs` lists; the chord (0.30 m) and twist are `flight::ROTOR`'s.

use super::flight::ROTOR;
use crate::aircraft::rotorcraft::{add_main_rotor, blur_disc};
use crate::airframe::{mat, mt, pat, Anim, Builder, Drive, Input, Mat, Mesh, Role, Vis, G_PROP, G_TAIL, SCREW_STEEL, SP, WHITE};
use glam::{Mat4, Quat, Vec3};
use std::f32::consts::TAU;

/// The blades' colour (linear), and where the cuff ends and the tip begins.
pub const BLADE_GREY: [f32; 3] = [0.070, 0.073, 0.078];
pub const CUFF_END: f32 = 1.20;
pub const TIP_START: f32 = 5.00;
/// Where the cuff starts, under the dome's edge (round its flexbeam, out of the hub's star).
pub const CUFF_START: f32 = 0.27;
/// Where the pitch horn, its link and the lead-lag dampers are along it.
const HORN: f32 = 0.54;

const DARK: Mat = mt(mat::SATIN, BLADE_GREY[0], BLADE_GREY[1], BLADE_GREY[2]);
const HUB_GREY: Mat = mt(mat::SATIN, 0.08, 0.08, 0.085);
const CUFF_GREY: Mat = mt(mat::SATIN, 0.095, 0.098, 0.104);
const METAL: Mat = mt(mat::STEEL, 0.45, 0.46, 0.48);
/// The head's fittings: anodised and painted, dull, not bright steel.
const FITTING: Mat = mt(mat::SATIN, 0.13, 0.13, 0.135);

/// The Fenestron's blades: black composite ([P2]).
const FAN_BLADE: Mat = mt(mat::SATIN, 0.022, 0.022, 0.024);

/// A blade section: thickness 11 % (est.), a little camber.
fn foil(u: f32) -> (f32, f32) {
    let t = 0.11 * 5.0 * (0.2969 * u.sqrt() - 0.126 * u - 0.3516 * u * u + 0.2843 * u.powi(3) - 0.1036 * u.powi(4));
    let camber = 0.02 * 4.0 * u * (1.0 - u);
    (camber + t, camber - t)
}

/// The blade's planform at `r` (m from the hub): its leading edge's offset
/// back from the pitch axis and its chord (the cuff's oval section is
/// built separately).
fn planform(r: f32) -> (f32, f32) {
    let c = ROTOR.main.chord as f32;
    let tip = ((r - TIP_START) / (ROTOR.main.radius as f32 - TIP_START)).clamp(0.0, 1.0);
    // the tip swept back and tapered (to 40 % of the chord)
    let sweep = 0.16 * tip * tip;
    let chord = c * (1.0 - 0.6 * tip * tip);
    (-0.25 * c + sweep, chord)
}

/// The blade from the cuff out, in `blade_frame`'s coordinates: along +X,
/// its leading edge toward `lead` along Z, twisted about its quarter chord.
fn blade_local(lead: f32) -> Mesh {
    let mut m = Mesh::default();
    let big = ROTOR.main.radius as f32;
    let twist = ROTOR.main.twist as f32;
    let ns = 60;
    let nc = 24;
    let point = |r: f32, v: f32| -> (Vec3, [f32; 2], bool) {
        let (le_back, chord) = planform(r);
        let (u, upper) = if v < 0.5 { (1.0 - v * 2.0, true) } else { ((v - 0.5) * 2.0, false) };
        let u = u * u;
        let (yu, yl) = foil(u);
        let y = (if upper { yu } else { yl }) * chord;
        // chordwise: from the leading edge (u 0) back to the trailing edge
        let back = le_back + u * chord;
        // twisted about the quarter chord (pitch 0 at 0.75 R): nose up at the root
        let th = twist * (r / big - 0.75);
        let (s, c) = th.sin_cos();
        let (z, yy) = (back * c + y * s, -back * s + y * c);
        // the tip droops a little (anhedral, est.)
        let dr = ((r - TIP_START) / (big - TIP_START)).clamp(0.0, 1.0);
        (Vec3::new(r, yy - 0.025 * dr * dr, -lead * z), [r / big, -z], upper)
    };
    let r0 = CUFF_END - 0.05;
    let rs: Vec<f32> = (0..=ns).map(|i| r0 + (big - r0) * i as f32 / ns as f32).collect();
    let mut rows: Vec<Vec<SP>> = Vec::new();
    for &r in &rs {
        rows.push((0..=nc).map(|j| { let (p, uv, _) = point(r, j as f32 / nc as f32); (p, uv, 0.0) }).collect());
    }
    m.grid(&DARK.pat(pat::BLADE), &rows, false, lead > 0.0);
    // the tip's cap (the erosion shield, the tip's paint and the bands are the
    // shader's, plane.wgsl `finish_h145`: their edges would be ragged on the mesh)
    let ring: Vec<Vec3> = (0..nc).map(|j| point(big, j as f32 / nc as f32).0).collect();
    let c = ring.iter().copied().sum::<Vec3>() / nc as f32;
    let k0 = m.v.len();
    m.fan(&DARK.pat(pat::BLADE), c, &ring, Vec3::X);
    for v in &mut m.v[k0..] {
        v.uv = [1.0, 0.0];
    }
    // two trim tabs on the trailing edge at about three quarters of the span (est.)
    let chord = ROTOR.main.chord as f32;
    for r in [3.75f32, 4.20] {
        let th = twist * (r / big - 0.75);
        let back = 0.75 * chord + 0.012;
        let k0 = m.v.len();
        m.rbox(&DARK.pat(pat::BLADE), Vec3::new(r, -back * th.sin(), -lead * back), Vec3::new(0.16, 0.0016, 0.022), 0.001, Quat::IDENTITY);
        for v in &mut m.v[k0..] {
            v.uv = [v.pos[0] / big, -back];
        }
    }
    m
}

/// The cuff's section at `r`: its width, half height, the height of its
/// middle over the flexbeam and how far back of the pitch axis its middle is.
fn cuff_at(r: f32) -> (f32, f32, f32, f32) {
    let t = ((r - CUFF_START) / (CUFF_END - CUFF_START)).clamp(0.0, 1.0);
    let e = t * t * (3.0 - 2.0 * t);
    // (deep over its inner third, then drawn down into the blade)
    let deep = 1.0 - ((t - 0.18) / 0.82).clamp(0.0, 1.0);
    let hh = 0.019 + 0.077 * deep * deep * (3.0 - 2.0 * deep);
    (0.258 + 0.044 * e, hh, -0.62 * (hh - 0.019), 0.074 * e)
}

/// The control cuff round the flexbeam, from `CUFF_START` to `CUFF_END`: a
/// deep oval shell of composite thinning into the blade's root, its pitch
/// horn on the leading edge, the elastomeric lead-lag damper under its
/// inboard end and the two bolts that hold the blade ([P2], [P3]; the parts'
/// sizes est.).
fn cuff_local(lead: f32) -> Mesh {
    let mut m = Mesh::default();
    let big = ROTOR.main.radius as f32;
    let n = 26;
    let mut rows: Vec<Vec<SP>> = Vec::new();
    for i in 0..=n {
        let r = CUFF_START + (CUFF_END - CUFF_START) * i as f32 / n as f32;
        let (w, h, yc, back) = cuff_at(r);
        rows.push((0..=32).map(|j| {
            let a = j as f32 / 32.0 * TAU;
            // (a flattened oval)
            let (s, c) = (a.sin(), a.cos());
            let z = c.signum() * c.abs().powf(0.75) * w * 0.5 + back;
            (Vec3::new(r, yc + s.signum() * s.abs().powf(0.85) * h, -lead * z), [r / big, -z], 0.0)
        }).collect());
    }
    m.grid(&CUFF_GREY.pat(pat::BLADE), &rows, false, lead < 0.0);
    // (its open end, dark)
    let ring: Vec<Vec3> = rows[0][..32].iter().map(|p| p.0).collect();
    m.fan(&mt(mat::BLACK, 0.012, 0.012, 0.013).pat(pat::BLADE), Vec3::new(CUFF_START + 0.02, cuff_at(CUFF_START).2, 0.0), &ring, Vec3::NEG_X);
    // the pitch horn, forward of the cuff's leading edge, and its link down to the swashplate
    m.rbox(&FITTING.pat(pat::BLADE), Vec3::new(HORN, -0.03, lead * 0.130), Vec3::new(0.035, 0.016, 0.048), 0.006, Quat::IDENTITY);
    // (what is fixed to the cuff bends with it: the span fraction in uv.x)
    let k0 = m.v.len();
    for side in [-1.0f32, 1.0] {
        // the damper under the inboard end: rubber between two plates
        if side < 0.0 {
            let (_, hh, yc, _) = cuff_at(0.36);
            let o = Vec3::new(0.36, yc - hh, 0.0);
            m.lathe(&FITTING.pat(pat::BLADE), o, Vec3::NEG_Y, &[[0.0, 0.046], [0.040, 0.046], [0.045, 0.042], [0.045, 0.034]], 20, false);
            m.lathe(&mt(mat::RUBBER, 0.02, 0.02, 0.02).pat(pat::BLADE), o, Vec3::NEG_Y, &[[0.048, 0.034], [0.051, 0.022], [0.048, 0.012], [0.053, 0.0], [0.053, -0.012]], 20, true);
        }
        // the blade's two bolts through the cuff's outer end, with their washers
        for z in [-0.045f32, 0.045] {
            let (_, hh, yc, _) = cuff_at(CUFF_END - 0.14);
            let c = Vec3::new(CUFF_END - 0.14, yc + side * (hh - 0.003), z);
            m.lathe(&FITTING.pat(pat::BLADE), c, Vec3::Y * side, &[[0.0, 0.014], [0.011, 0.014], [0.012, 0.011], [0.012, 0.005], [0.020, 0.004], [0.020, -0.004]], 12, false);
        }
    }
    for v in &mut m.v[k0..] {
        v.uv = [v.pos[0] / big, -lead * v.pos[2]];
    }
    m
}

/// The flexbeam's visible stretch between the hub's star and the cuff.
fn flex_local() -> Mesh {
    let mut m = Mesh::default();
    m.rbox(&HUB_GREY, Vec3::new((0.26 + CUFF_START + 0.06) * 0.5, 0.0, 0.0), Vec3::new((CUFF_START + 0.06 - 0.26) * 0.5, 0.018, 0.055), 0.008, Quat::IDENTITY);
    // the pitch link (it flaps with the root and stays upright)
    m.tube(&FITTING, &[Vec3::new(HORN, -0.03, 0.15), Vec3::new(HORN - 0.20, -0.31, 0.15)], &|_| 0.0115, 10, true);
    // its rod ends, with their bolts, and the lock nuts on its turnbuckle
    for (p, out) in [(Vec3::new(HORN, -0.03, 0.15), 1.0f32), (Vec3::new(HORN - 0.20, -0.31, 0.15), 1.0)] {
        m.lathe(&FITTING, p - Vec3::Z * 0.014, Vec3::Z, &[[0.0, 0.0], [0.021, 0.0], [0.024, 0.008], [0.024, 0.020], [0.021, 0.028], [0.0, 0.028]], 14, false);
        m.bolt(&METAL, p + Vec3::Z * 0.014 * out, Vec3::Z * out, 0.009);
    }
    for t in [0.2f32, 0.8] {
        let (a, b) = (Vec3::new(HORN, -0.03, 0.15), Vec3::new(HORN - 0.20, -0.31, 0.15));
        m.lathe(&FITTING, a.lerp(b, t), (b - a).normalize(), &[[0.0, -0.012], [0.018, -0.012], [0.018, 0.012], [0.0, 0.012]], 6, false);
    }
    m
}

fn placed(local: Mesh, k: usize) -> Mesh {
    let mut m = local;
    let t: Mat4 = ROTOR.main.blade_frame(k);
    m.transform(0, t);
    m
}

/// The head: the mast's top, the flat star hub plate the five flexbeams
/// are bolted into, and the dome over it.
fn head() -> Mesh {
    let mut m = Mesh::default();
    let mr = &ROTOR.main;
    let t = mr.blade_frame(0);
    let mut local = Mesh::default();
    // the mast, up from the deck through the swashplate (2.95 to 3.40 m up)
    local.lathe(&FITTING, Vec3::ZERO, Vec3::Y, &[[0.0, -0.47], [0.095, -0.47], [0.095, -0.06], [0.13, -0.04], [0.13, 0.0]], 24, false);
    // the star: a thick plate with five arms out to the flexbeams
    let mut star: Vec<glam::Vec2> = Vec::new();
    let nb = mr.blades;
    for k in 0..nb * 8 {
        let a = k as f32 / (nb * 8) as f32 * TAU;
        let ph = (a * nb as f32).cos();
        let r = 0.20 + 0.11 * ph.max(0.0).powf(3.0);
        star.push(glam::Vec2::new(a.cos() * r, a.sin() * r));
    }
    // the ring of bolts that clamp each flexbeam in the star
    for k in 0..nb {
        let a = k as f32 / nb as f32 * TAU;
        for da in [-0.16f32, 0.16] {
            let (s, c) = (a + da).sin_cos();
            local.lathe(&FITTING, Vec3::new(c * 0.285, 0.025, -s * 0.285), Vec3::Y, &[[0.0, 0.020], [0.010, 0.020], [0.011, 0.016], [0.011, 0.006], [0.017, 0.005], [0.017, 0.0]], 12, false);
        }
    }
    // (in the frame's xz plane: drawn as a slab facing up)
    local.slab(&HUB_GREY, &star, &[], Vec3::new(0.0, 0.025, 0.0), Vec3::X, Vec3::NEG_Z, 0.05);
    // the dome: 0.80 m across, its base just over the blades' roots
    local.lathe(&mt(mat::LIVERY, 0.8, 0.8, 0.78).pat(pat::COWL), Vec3::new(0.0, 0.05, 0.0), Vec3::Y, &[[0.0, 0.17], [0.15, 0.165], [0.27, 0.14], [0.35, 0.095], [0.395, 0.04], [0.40, 0.0], [0.36, -0.01], [0.0, -0.01]], 40, true);
    // the dome's screws round its skirt, and the cap on its top
    for k in 0..15 {
        let (s, c) = ((k as f32 + 0.5) / 15.0 * TAU).sin_cos();
        let n = Vec3::new(c * 0.80, 0.60, s * 0.80);
        local.screw(&SCREW_STEEL, Vec3::new(c * 0.374, 0.05 + 0.0675, s * 0.374), n, 0.0065, k as f32);
    }
    local.lathe(&FITTING, Vec3::new(0.0, 0.2185, 0.0), Vec3::Y, &[[0.045, -0.002], [0.044, 0.005], [0.018, 0.007], [0.017, 0.016], [0.0, 0.017]], 20, false);
    // the nuts that hold the hub on the mast's flange, from below
    for k in 0..12 {
        let (s, c) = (k as f32 / 12.0 * TAU).sin_cos();
        local.bolt(&METAL, Vec3::new(c * 0.152, -0.026, s * 0.152), Vec3::NEG_Y, 0.011);
    }
    m.append(&local);
    m.transform(0, t);
    m
}

/// The swashplate: its stationary ring tilted by the cyclic (fore and aft,
/// then sideways) and raised by the collective, the rotating ring on it
/// turning with the rotor, its scissor links.
fn swashplate(b: &mut Builder) {
    let mr = &ROTOR.main;
    let hub = mr.hub.as_vec3();
    let up = mr.shaft();
    let c = hub - up * 0.30;
    let mut fixed = Mesh::default();
    fixed.lathe(&FITTING, c, up, &[[0.11, -0.03], [0.24, -0.03], [0.25, 0.0], [0.11, 0.0]], 32, false);
    // the three servo rods down into the deck
    for k in 0..3 {
        let a = k as f32 / 3.0 * TAU + 0.5;
        let p = c + Vec3::new(a.cos() * 0.22, -0.03, a.sin() * 0.22);
        fixed.tube(&FITTING, &[p, p - up * 0.12], &|_| 0.016, 8, true);
    }
    let s1 = b.add("swashplate", G_PROP, fixed, Anim::turn_slide(Drive::new(Input::Rotor(1), -0.10), Drive::new(Input::Rotor(0), 0.06), up), c, Vec3::X, None);
    let s2 = b.add("swashplate roll", G_PROP, Mesh::default(), Anim::hinge(Drive::new(Input::Rotor(2), 0.07)), c, up.cross(Vec3::X), Some(s1));
    let mut rot = Mesh::default();
    rot.lathe(&FITTING, c, up, &[[0.11, 0.0], [0.27, 0.0], [0.28, 0.035], [0.11, 0.035]], 32, false);
    for k in 0..mr.blades {
        let (r, _, _) = mr.blade_axes(k);
        rot.rbox(&FITTING, c + r * 0.27 + up * 0.02, Vec3::new(0.03, 0.03, 0.03), 0.008, Quat::IDENTITY);
    }
    // the scissors that turn it with the mast, two folding links either side,
    // and the bolts round its bearing's clamp ring
    for s in [-1.0f32, 1.0] {
        let (r, l, _) = mr.blade_axes(0);
        let r = (r * 0.8 + l * 0.6) * s;
        let side = up.cross(r);
        let (a, k, z) = (c + r * 0.21 + up * 0.035, c + r * 0.25 + up * 0.115, c + r * 0.11 + up * 0.185);
        for (p, q) in [(a, k), (k, z)] {
            for e in [-1.0f32, 1.0] {
                rot.tube(&FITTING, &[p + side * e * 0.026, q + side * e * 0.018], &|_| 0.009, 8, true);
            }
        }
        rot.tube(&FITTING, &[k - side * 0.036, k + side * 0.036], &|_| 0.011, 10, true);
        rot.tube(&FITTING, &[z - side * 0.030, z + side * 0.030], &|_| 0.013, 10, true);
    }
    for k in 0..20 {
        let a = k as f32 / 20.0 * TAU;
        let x = up.cross(Vec3::X);
        rot.bolt(&METAL, c + (Vec3::X * a.cos() + x * a.sin()) * 0.185 + up * 0.035, up, 0.0075);
    }
    b.add("swashplate rotating", G_PROP, rot, Anim::hinge(Drive::new(Input::Prop, 1.0)), c, up, Some(s2));
}

/// The main rotor: head, five blades on their roots, the blur disc, the swashplate.
pub fn main_rotor(b: &mut Builder) {
    let mr = &ROTOR.main;
    let lead = mr.lead_z();
    let blade = |k: usize| -> Mesh {
        let mut m = blade_local(lead);
        m.append(&cuff_local(lead));
        placed(m, k)
    };
    let root = |k: usize| -> Mesh {
        let mut m = flex_local();
        for v in &mut m.v {
            v.pos[2] *= lead;
        }
        placed(m, k)
    };
    let c = Vec3::from(BLADE_GREY);
    let disc = blur_disc(mr, 0.42, c, mr.chord as f32);
    let _ = add_main_rotor(b, mr, head(), &root, &blade, disc, G_PROP);
    swashplate(b);
}

/// The Fenestron's fan: ten blades round a hub, unevenly spaced (a
/// sinusoidal modulation of their angles spreads the fan's noise over
/// several tones; the amount here is an estimate), turning in the duct
/// ahead of the stators, and its blur.
pub fn fan(b: &mut Builder) {
    let at = &ROTOR.anti;
    let c = super::FAN;
    let r1 = at.radius as f32 - 0.012;
    let r0 = 0.15;
    let mut m = Mesh::default();
    // The hub: a steel drum the blades come out of, a painted cap over it on
    // the inlet side with the bolt in its middle ([P2]: 0.2 m in radius
    // against the duct's 0.60).
    m.lathe(&mt(mat::STEEL, 0.36, 0.36, 0.37), c + Vec3::X * 0.02, Vec3::X, &[[0.0, -0.06], [0.178, -0.06], [0.184, -0.050], [0.184, 0.058], [0.180, 0.064], [0.0, 0.064]], 48, false);
    m.lathe(&WHITE.pat(pat::TAIL), c + Vec3::X * 0.02, Vec3::X, &[[0.190, 0.046], [0.192, 0.058], [0.190, 0.068], [0.184, 0.076], [0.174, 0.081], [0.160, 0.083], [0.140, 0.084], [0.06, 0.085], [0.0, 0.085]], 48, true);
    m.lathe(&mt(mat::BLACK, 0.012, 0.012, 0.013), c + Vec3::X * 0.103, Vec3::X, &[[0.014, 0.0], [0.013, 0.004], [0.0, 0.004]], 14, false);
    for k in 0..10 {
        let a = (k as f32 + 0.5) / 10.0 * TAU;
        m.screw(&SCREW_STEEL, c + Vec3::new(0.0985, a.cos() * 0.158, a.sin() * 0.158), Vec3::X, 0.0055, a);
    }
    let nbl = at.blades;
    for k in 0..nbl {
        let th = k as f32 / nbl as f32 * TAU;
        let a = th + at.uneven as f32 * (2.0 * th).sin();
        let chord = at.chord as f32;
        let mut rows: Vec<Vec<SP>> = Vec::new();
        for i in 0..=6 {
            let r = r0 + (r1 - r0) * i as f32 / 6.0;
            // pitch about 22° at the root to 14° at the tip (est.)
            let pitch = 0.38 - 0.14 * i as f32 / 6.0;
            rows.push((0..=8).map(|j| {
                let v = j as f32 / 8.0;
                let (u, upper) = if v < 0.5 { (1.0 - v * 2.0, true) } else { ((v - 0.5) * 2.0, false) };
                let (yu, yl) = foil(u * u);
                let t = (if upper { yu } else { yl }) * chord;
                let q = (u * u - 0.4) * chord;
                // in the blade's plane: q along its turning, t across (along X), pitched
                let (s, cc) = pitch.sin_cos();
                let along = q * cc - t * s;
                let x = q * s + t * cc;
                let p = Vec3::new(0.02 + x, r, along);
                (c + Quat::from_rotation_x(a) * p, [r, q], 0.0)
            }).collect());
        }
        m.grid(&FAN_BLADE, &rows, false, false);
    }
    let k = b.add("fenestron fan", G_TAIL, m, Anim::hinge(Drive::new(Input::Rotor(10), 1.0)), c, Vec3::X, None);
    b.role(k, Role::TailRotor);
    // The blades are always drawn, turning as `Plane::rotor_show` has them,
    // and their blur over them: a disc across the duct (plane.wgsl
    // `rotor_disc`, uv the point in the fan's plane, as `blur_disc`'s).
    let mut d = Mesh::default();
    let m_ = Mat { id: mat::PROPDISC, pat: pat::BLADE, col: Vec3::new(0.05, 0.05, 0.055), extra: r1 };
    let (na, rs) = (72u32, [r0, 0.5 * (r0 + r1), r1]);
    for r in rs {
        for j in 0..=na {
            let (s, co) = (j as f32 / na as f32 * TAU).sin_cos();
            let i = d.push(c + Vec3::new(0.02, r * co, r * s), Vec3::X, [r * co, r * s], &m_, nbl as f32);
            d.v[i as usize].col[3] = at.chord as f32;
        }
    }
    for i in 0..rs.len() as u32 - 1 {
        for j in 0..na {
            let a = i * (na + 1) + j;
            d.i.extend([a, a + na + 1, a + 1, a + 1, a + na + 1, a + na + 2]);
        }
    }
    let k = b.fixed("fenestron blur", G_TAIL, d);
    b.role(k, Role::TailRotor);
    b.pieces[k].vis = Vis::FastProp;
    b.pieces[k].glass = true;
    b.pieces[k].occluder = false;
}
