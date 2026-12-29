//! The UH-1H's rotors as they are drawn: the two-bladed main rotor on its
//! teetering (see-saw) yoke with the stabiliser bar across it, the mast with
//! its control rods down to the swashplate, and the two-bladed tail rotor.
//!
//! Dimensions from [TM] figure 2-2 (48 ft 3.2 in across, 1 ft 9 in chord, the
//! bar 9 ft 0.5 in over its weights, its top 4.15 m over the ground) and
//! [HJ] (NACA 0012, -10.9° of twist, precone 2.75°). The head's parts, their
//! sizes and the blades' finish (olive or black with yellow tips, a
//! stainless abrasion strip) are estimates from photographs (those listed in `details.rs`).
//!
//! On the real rotor the bar is a gyroscope: it keeps its own plane while the
//! hub see-saws under it, and the mixing levers on it feed that into the
//! blades' pitch. Here it is fixed to the mast's head (its effect is
//! `Afcs::bar`), and the mixing levers are drawn with it.

use super::flight::ROTOR;
use crate::aircraft::rotorcraft::{add_main_rotor, blur_disc};
use crate::airframe::{mat, mt, pat, Anim, Builder, Drive, Input, Mat, Mesh, Role, Vis, G_PROP, G_TAIL, RUBBER, SP};
use glam::{Mat4, Quat, Vec3};
use std::f32::consts::TAU;

/// The blades' colour (linear), and where their skin starts outside the grips.
pub const BLADE_BLACK: [f32; 3] = [0.022, 0.023, 0.021];
pub const BLADE_START: f32 = 1.02;
const BLADE: Mat = mt(mat::SATIN, BLADE_BLACK[0], BLADE_BLACK[1], BLADE_BLACK[2]).pat(pat::BLADE);
const FORGED: Mat = mt(mat::SATIN, 0.100, 0.105, 0.085);
const METAL: Mat = mt(mat::STEEL, 0.30, 0.30, 0.30).pat(pat::NACELLE);
const ALU: Mat = mt(mat::STEEL, 0.42, 0.42, 0.42).pat(pat::NACELLE);
/// The mast: steel under a dark preservative.
const MAST: Mat = mt(mat::STEEL, 0.115, 0.115, 0.115).pat(pat::NACELLE);
/// The bar's height over the hub along the mast.
const BAR_Y: f32 = 0.415;

/// NACA 0012: half the thickness at `u` back along the chord.
fn half(u: f32) -> f32 {
    0.12 * 5.0 * (0.2969 * u.sqrt() - 0.126 * u - 0.3516 * u * u + 0.2843 * u.powi(3) - 0.1036 * u.powi(4))
}

/// A blade in `blade_frame`'s coordinates: along +X, its leading edge toward `lead` along Z.
fn blade_local(lead: f32) -> Mesh {
    let mut m = Mesh::default();
    let (big, twist, c) = (ROTOR.main.radius as f32, ROTOR.main.twist as f32, ROTOR.main.chord as f32);
    let point = |r: f32, v: f32| -> (Vec3, [f32; 2]) {
        let (u, s) = if v < 0.5 { (1.0 - v * 2.0, 1.0) } else { ((v - 0.5) * 2.0, -1.0) };
        let u = u * u;
        let y = half(u) * s * c;
        let back = (u - 0.25) * c;
        let (sn, cs) = (twist * (r / big - 0.75)).sin_cos();
        let (z, yy) = (back * cs + y * sn, -back * sn + y * cs);
        (Vec3::new(r, yy, -lead * z), [r / big, -z])
    };
    let (ns, nc) = (64usize, 28usize);
    let rows: Vec<Vec<SP>> = (0..=ns)
        .map(|i| {
            let r = BLADE_START + (big - BLADE_START) * i as f32 / ns as f32;
            (0..=nc).map(|j| { let (p, uv) = point(r, j as f32 / nc as f32); (p, uv, 0.0) }).collect()
        })
        .collect();
    m.grid(&BLADE, &rows, false, lead > 0.0);
    for (r, n) in [(BLADE_START, Vec3::NEG_X), (big, Vec3::X)] {
        let ring: Vec<Vec3> = (0..nc).map(|j| point(r, j as f32 / nc as f32).0).collect();
        let k0 = m.v.len();
        m.fan(&BLADE, ring.iter().copied().sum::<Vec3>() / nc as f32, &ring, n);
        for v in &mut m.v[k0..] {
            v.uv = [r / big, 0.0];
        }
    }
    // the root's doublers: three plates bonded one on another over and under
    // the blade, each following its section and twist, narrowing to a rounded end
    let k0 = m.v.len();
    for s in [-1.0f32, 1.0] {
        for (k, (len, u0, u1)) in [(0.95f32, 0.05f32, 0.60f32), (0.68, 0.08, 0.52), (0.42, 0.11, 0.44)].into_iter().enumerate() {
            let out = 0.0022 * (k + 1) as f32;
            let (nr, nu) = (26usize, 14usize);
            let rows: Vec<Vec<SP>> = (0..=nr + 1)
                .map(|i| {
                    let t = (i.min(nr) as f32 / nr as f32).min(1.0);
                    // (the end: an ellipse over its last third)
                    let e = ((t - 0.66) / 0.34).max(0.0);
                    let w = (1.0 - e * e).max(0.0).sqrt().max(0.02);
                    let mid = 0.30;
                    (0..=nu + 2)
                        .map(|j| {
                            let edge = j == 0 || j == nu + 2 || i == nr + 1;
                            let v = (j.clamp(1, nu + 1) - 1) as f32 / nu as f32;
                            let u = mid + (u0 + (u1 - u0) * v - mid) * w;
                            let r = BLADE_START + len * t;
                            let (sn, cs) = (twist * (r / big - 0.75)).sin_cos();
                            let y = s * (half(u) * c + if edge { -0.001 } else { out });
                            let back = (u - 0.25) * c;
                            (Vec3::new(r, -back * sn + y * cs, -lead * (back * cs + y * sn)), [0.0, 0.0], 0.0)
                        })
                        .collect()
                })
                .collect();
            m.grid(&FORGED.pat(pat::BLADE), &rows, false, (s > 0.0) != (lead > 0.0));
        }
    }
    // the fixed trim tab, on the trailing edge at the blade's own pitch there
    let r = 5.55;
    let (sn, cs) = (twist * (r / big - 0.75)).sin_cos();
    let back = 0.75 * c + 0.020;
    m.rbox(&BLADE, Vec3::new(r, -back * sn, -lead * back * cs), Vec3::new(0.15, 0.0014, 0.025), 0.001, Quat::from_rotation_x(lead * sn.asin()));
    // the tip's balance weight cover screws
    for k in 0..4 {
        let (p, _) = point(big, 0.5 + 0.10 + 0.07 * k as f32);
        let (q, _) = point(big, 0.5 - 0.10 - 0.07 * k as f32);
        m.bolt(&METAL.pat(pat::BLADE), p.lerp(q, 0.5), Vec3::X, 0.006);
    }
    // ---- the grip it is bolted in: forged, forked at its outer end, the drag brace behind it
    grip(&mut m, lead);
    for v in &mut m.v[k0..] {
        v.uv = [v.pos[0] / big, lead * v.pos[2]];
    }
    m
}

/// The blade grip with its pitch horn, the retaining bolt and the drag brace.
fn grip(m: &mut Mesh, lead: f32) {
    let g = FORGED.pat(pat::BLADE);
    let met = METAL.pat(pat::BLADE);
    // the barrel over the yoke's spindle
    m.lathe(&g, Vec3::new(0.34, 0.0, 0.0), Vec3::X, &[[0.0, 0.0], [0.092, 0.0], [0.098, 0.02], [0.094, 0.20], [0.082, 0.34], [0.070, 0.40], [0.0, 0.40]], 28, true);
    for k in 0..10 {
        let a = k as f32 / 10.0 * TAU;
        m.bolt(&met, Vec3::new(0.34, a.cos() * 0.078, a.sin() * 0.078), Vec3::NEG_X, 0.007);
    }
    // its two flat tangs over and under the blade's root
    for s in [-1.0f32, 1.0] {
        m.rbox(&g, Vec3::new(0.90, s * 0.052, lead * 0.005), Vec3::new(0.26, 0.016, 0.085), 0.012, Quat::from_rotation_z(-s * 0.030));
    }
    // the hollow retaining bolt through both, its nut and lock
    m.lathe(&met, Vec3::new(1.09, 0.0, 0.0), Vec3::Y, &[[0.0, -0.095], [0.040, -0.095], [0.040, 0.085], [0.050, 0.085], [0.050, 0.105], [0.028, 0.108], [0.026, 0.06], [0.0, 0.06]], 20, false);
    // the pitch horn out ahead of the leading edge, its trunnion
    m.tube(&g, &[Vec3::new(0.46, 0.0, lead * 0.07), Vec3::new(0.42, 0.0, lead * 0.20), Vec3::new(0.30, 0.0, lead * 0.335)], &|t| 0.036 - 0.012 * t, 14, true);
    m.lathe(&met, Vec3::new(0.30, -0.030, lead * 0.335), Vec3::Y, &[[0.0, 0.0], [0.024, 0.0], [0.026, 0.02], [0.024, 0.060], [0.0, 0.062]], 14, false);
    // the drag brace from the grip's horn back to the blade's trailing edge
    let (a, b) = (Vec3::new(0.50, 0.0, -lead * 0.12), Vec3::new(1.36, -0.012, -lead * 0.30));
    m.tube(&g, &[Vec3::new(0.50, 0.0, -lead * 0.06), a], &|_| 0.026, 12, true);
    m.tube(&met, &[a, b], &|_| 0.0145, 12, true);
    for t in [0.16f32, 0.80] {
        m.lathe(&ALU.pat(pat::BLADE), a.lerp(b, t), (b - a).normalize(), &[[0.0, -0.030], [0.022, -0.030], [0.022, 0.030], [0.0, 0.030]], 6, false);
    }
    for s in [-1.0f32, 1.0] {
        m.bolt(&met, b + Vec3::Y * s * 0.014, Vec3::Y * s, 0.011);
    }
}

/// The half of the yoke that see-saws with this blade: a flat forged beam
/// out to the spindle, the trunnion's pillow block, the lightening hole's rim.
fn yoke_local(lead: f32) -> Mesh {
    let mut m = Mesh::default();
    m.rbox(&FORGED, Vec3::new(0.145, 0.0, 0.0), Vec3::new(0.150, 0.040, 0.115), 0.026, Quat::IDENTITY);
    m.lathe(&FORGED, Vec3::new(0.27, 0.0, 0.0), Vec3::X, &[[0.0, 0.0], [0.074, 0.0], [0.074, 0.056], [0.0935, 0.060], [0.0935, 0.0715], [0.0, 0.0715]], 24, false);
    for z in [-1.0f32, 1.0] {
        m.rbox(&FORGED, Vec3::new(0.055, 0.042, z * 0.105), Vec3::new(0.070, 0.022, 0.036), 0.010, Quat::IDENTITY);
        for x in [0.015f32, 0.095] {
            m.bolt(&METAL, Vec3::new(x, 0.064, z * 0.105), Vec3::Y, 0.0105);
        }
    }
    // the static stop's pad that meets the mast
    m.rbox(&METAL, Vec3::new(0.092, -0.050, 0.0), Vec3::new(0.012, 0.016, 0.050), 0.004, Quat::IDENTITY);
    let _ = lead;
    m
}

fn placed(local: Mesh, k: usize) -> Mesh {
    let mut m = local;
    let t: Mat4 = ROTOR.main.blade_frame(k);
    m.transform(0, t);
    m
}

/// What turns with the mast but does not see-saw: the mast, the mast nut
/// and its cap, the trunnion, the stabiliser bar across it with its frame, its
/// mixing levers and dampers, and the rods that run down the mast.
fn head() -> Mesh {
    let mut l = Mesh::default();
    let mr = &ROTOR.main;
    let lead = mr.lead_z();
    // the mast from the fairing up, splined under the hub
    l.lathe(&MAST, Vec3::ZERO, Vec3::Y, &[[0.0, -1.06], [0.062, -1.06], [0.062, -0.30], [0.054, -0.28], [0.054, 0.16], [0.070, 0.165], [0.070, 0.205], [0.050, 0.215], [0.050, BAR_Y - 0.05]], 28, false);
    // the trunnion the yoke see-saws on, across the blades
    l.tube(&METAL, &[Vec3::new(0.0, 0.045, -0.155), Vec3::new(0.0, 0.045, 0.155)], &|_| 0.034, 20, true);
    l.lathe(&FORGED, Vec3::new(0.0, 0.045, 0.0), Vec3::Y, &[[0.0, -0.05], [0.088, -0.05], [0.092, 0.0], [0.088, 0.05], [0.0, 0.05]], 24, true);
    // the stabiliser bar's frame: a yoke on the mast's top holding the bar's bearings
    l.rbox(&FORGED, Vec3::new(0.0, BAR_Y, 0.0), Vec3::new(0.052, 0.042, 0.130), 0.016, Quat::IDENTITY);
    l.lathe(&METAL, Vec3::new(0.0, BAR_Y + 0.040, 0.0), Vec3::Y, &[[0.044, 0.0], [0.044, 0.014], [0.026, 0.020], [0.024, 0.045], [0.0, 0.047]], 20, false);
    for s in [-1.0f32, 1.0] {
        // the support tubes the bar runs out of, then the bar and its weight
        l.lathe(&FORGED, Vec3::new(0.0, BAR_Y, s * 0.12), Vec3::Z * s, &[[0.044, 0.0], [0.042, 0.06], [0.030, 0.11], [0.022, 0.30], [0.020, 0.31]], 18, true);
        l.tube(&ALU, &[Vec3::new(0.0, BAR_Y, s * 0.20), Vec3::new(0.0, BAR_Y, s * 1.26)], &|_| 0.0135, 14, false);
        l.lathe(&FORGED, Vec3::new(0.0, BAR_Y, s * 1.232), Vec3::Z * s, &[[0.0, 0.0], [0.022, 0.002], [0.036, 0.022], [0.042, 0.060], [0.038, 0.098], [0.022, 0.126], [0.009, 0.134], [0.009, 0.146], [0.0, 0.146]], 22, true);
        l.lathe(&METAL, Vec3::new(0.0, BAR_Y, s * 1.20), Vec3::Z * s, &[[0.0, 0.0], [0.019, 0.0], [0.019, 0.030], [0.0, 0.030]], 6, false);
        // the mixing lever on the bar, its link down to the blade's pitch horn (blade by blade)
        let horn = Vec3::new(s * 0.30, 0.03, s * lead * 0.335);
        let lv = Vec3::new(s * 0.215, BAR_Y - 0.012, s * lead * 0.300);
        l.tube(&FORGED, &[Vec3::new(-s * 0.10, BAR_Y - 0.005, s * lead * 0.290), Vec3::new(0.0, BAR_Y, s * lead * 0.295), lv], &|t| 0.018 - 0.004 * t, 12, true);
        l.tube(&METAL, &[lv, horn], &|_| 0.0115, 10, true);
        for t in [0.14f32, 0.86] {
            l.lathe(&ALU, lv.lerp(horn, t), (horn - lv).normalize(), &[[0.0, -0.018], [0.018, -0.018], [0.018, 0.018], [0.0, 0.018]], 6, false);
        }
        // the long control rod from the lever's other end down to the swashplate's scissors
        let foot = Vec3::new(-s * 0.185, -0.78, s * lead * 0.10);
        let top = Vec3::new(-s * 0.10, BAR_Y - 0.012, s * lead * 0.290);
        l.tube(&METAL, &[foot, top], &|_| 0.0125, 10, true);
        for t in [0.05f32, 0.95] {
            l.lathe(&ALU, foot.lerp(top, t), (top - foot).normalize(), &[[0.0, -0.022], [0.020, -0.022], [0.020, 0.022], [0.0, 0.022]], 6, false);
        }
        // the hydraulic dampers on the mast under the hub, their arms to the bar
        l.rbox(&FORGED, Vec3::new(s * 0.105, -0.32, 0.0), Vec3::new(0.040, 0.066, 0.050), 0.014, Quat::IDENTITY);
        l.lathe(&METAL, Vec3::new(s * 0.145, -0.32, 0.0), Vec3::X * s, &[[0.030, 0.0], [0.030, 0.016], [0.0, 0.018]], 16, false);
        l.tube(&METAL, &[Vec3::new(s * 0.155, -0.32, 0.0), Vec3::new(s * 0.155, -0.31, s * 0.135), Vec3::new(s * 0.028, BAR_Y - 0.012, s * 0.175)], &|_| 0.0085, 8, true);
    }
    l.lathe(&FORGED, Vec3::new(0.0, -0.32, 0.0), Vec3::Y, &[[0.0, -0.055], [0.080, -0.050], [0.080, 0.050], [0.0, 0.055]], 20, false);
    // the rubber bellows round the mast over the scissors' sleeve, clamped at both ends
    let folds: Vec<[f32; 2]> = (0..=14).map(|k| [if k == 0 || k == 14 { 0.0615 } else if k % 2 == 1 { 0.094 } else { 0.074 }, -0.66 + 0.016 * k as f32]).collect();
    l.lathe(&RUBBER, Vec3::ZERO, Vec3::Y, &folds, 26, true);
    for y in [-0.664f32, -0.434] {
        l.lathe(&METAL, Vec3::new(0.0, y, 0.0), Vec3::Y, &[[0.061, -0.006], [0.067, -0.006], [0.067, 0.006], [0.061, 0.006]], 26, false);
    }
    // the collective sleeve and the boot round the mast's foot
    l.lathe(&RUBBER, Vec3::new(0.0, -0.98, 0.0), Vec3::Y, &[[0.125, -0.02], [0.112, 0.01], [0.120, 0.03], [0.104, 0.05], [0.110, 0.07], [0.094, 0.09], [0.100, 0.11], [0.080, 0.14], [0.062, 0.15]], 26, true);
    l.transform(0, mr.blade_frame(0));
    l
}

/// The scissors and sleeve over the swashplate, and the swashplate with its outer ring.
fn swashplate(b: &mut Builder) {
    let mr = &ROTOR.main;
    let hub = mr.hub.as_vec3();
    let up = mr.shaft();
    let c = hub - up * 0.86;
    let mut fixed = Mesh::default();
    fixed.lathe(&FORGED, c, up, &[[0.085, -0.030], [0.190, -0.026], [0.200, 0.0], [0.085, 0.004]], 34, false);
    for k in 0..3 {
        let a = k as f32 / 3.0 * TAU + 0.5;
        let p = c + Vec3::new(a.cos() * 0.175, -0.02, a.sin() * 0.175);
        fixed.tube(&METAL, &[p, p - up * 0.16], &|_| 0.014, 10, true);
    }
    let s1 = b.add("swashplate", G_PROP, fixed, Anim::turn_slide(Drive::new(Input::Rotor(1), -0.14), Drive::new(Input::Rotor(0), 0.045), up), c, Vec3::X, None);
    let s2 = b.add("swashplate roll", G_PROP, Mesh::default(), Anim::hinge(Drive::new(Input::Rotor(2), 0.12)), c, up.cross(Vec3::X), Some(s1));
    let mut rot = Mesh::default();
    rot.lathe(&METAL, c, up, &[[0.085, 0.004], [0.205, 0.004], [0.212, 0.030], [0.085, 0.034]], 34, false);
    for k in 0..2 {
        let (r, l, _) = mr.blade_axes(k);
        // the scissor levers, and the drive link that turns it with the mast
        let o = -r * 0.185 + l * 0.10;
        rot.rbox(&FORGED, c + o + up * 0.030, Vec3::new(0.030, 0.026, 0.030), 0.008, Quat::IDENTITY);
        rot.tube(&METAL, &[c + o + up * 0.03, c + o + up * 0.085], &|_| 0.013, 10, true);
        let (a, e, z) = (c + l * (0.18 * if k == 0 { 1.0 } else { -1.0 }) + up * 0.03, c + l * (0.225 * if k == 0 { 1.0 } else { -1.0 }) + up * 0.11, c + l * (0.07 * if k == 0 { 1.0 } else { -1.0 }) + up * 0.17);
        rot.tube(&FORGED, &[a, e], &|_| 0.013, 10, true);
        rot.tube(&FORGED, &[e, z], &|_| 0.013, 10, true);
    }
    for k in 0..14 {
        let a = k as f32 / 14.0 * TAU;
        rot.bolt(&METAL, c + (Vec3::X * a.cos() + up.cross(Vec3::X) * a.sin()) * 0.145 + up * 0.033, up, 0.0065);
    }
    b.add("swashplate rotating", G_PROP, rot, Anim::hinge(Drive::new(Input::Prop, 1.0)), c, up, Some(s2));
}

pub fn main_rotor(b: &mut Builder) {
    let mr = &ROTOR.main;
    let lead = mr.lead_z();
    let disc = blur_disc(mr, 0.60, Vec3::from(BLADE_BLACK), mr.chord as f32);
    let _ = add_main_rotor(b, mr, head(), &|k| placed(yoke_local(lead), k), &|k| placed(blade_local(lead), k), disc, G_PROP);
    swashplate(b);
}

/// The tail rotor on the left of the fin: two blades on a see-saw yoke, the
/// pitch change cross head and links outboard of it, and its blur.
/// (Both blades turn at a fixed pitch here: the pedals' pitch is not drawn.)
pub fn tail_rotor(b: &mut Builder) {
    let at = &ROTOR.anti;
    let c = super::TAIL_HUB;
    let (r1, chord) = (at.radius as f32, at.chord as f32);
    let mut m = Mesh::default();
    // the hub: the shaft's end, the yoke, the crosshead on its sleeve
    m.lathe(&METAL, c + Vec3::X * 0.16, Vec3::NEG_X, &[[0.0, 0.0], [0.030, 0.0], [0.030, 0.20], [0.022, 0.205], [0.022, 0.30], [0.0, 0.302]], 18, false);
    m.rbox(&FORGED, c, Vec3::new(0.036, 0.205, 0.048), 0.016, Quat::IDENTITY);
    m.lathe(&FORGED, c - Vec3::X * 0.105, Vec3::NEG_X, &[[0.0, 0.0], [0.040, 0.0], [0.044, 0.02], [0.036, 0.045], [0.0, 0.048]], 18, false);
    m.rbox(&FORGED, c - Vec3::X * 0.125, Vec3::new(0.014, 0.020, 0.105), 0.008, Quat::IDENTITY);
    for k in 0..2 {
        let turn = Quat::from_rotation_x(k as f32 * TAU * 0.5);
        let p = |x: f32, r: f32, q: f32| c + turn * Vec3::new(x, r, q);
        // the grip and its bolts
        m.rbox(&FORGED, p(0.0, 0.245, 0.0), Vec3::new(0.030, 0.085, 0.052), 0.014, turn);
        for r in [0.20f32, 0.29] {
            for s in [-1.0f32, 1.0] {
                m.bolt(&METAL, p(s * 0.030, r, 0.0), Vec3::X * s, 0.009);
            }
        }
        // the pitch horn and its link to the crosshead
        m.tube(&FORGED, &[p(-0.010, 0.215, 0.045), p(-0.030, 0.185, 0.105)], &|_| 0.011, 10, true);
        m.tube(&METAL, &[p(-0.030, 0.185, 0.105), c + turn * Vec3::new(-0.125, 0.015, 0.098)], &|_| 0.008, 10, true);
        // the blade, NACA 0012 (est.), its root doublers, the tip's cap
        let rows: Vec<Vec<SP>> = (0..=26)
            .map(|i| {
                let r = 0.27 + (r1 - 0.27) * i as f32 / 26.0;
                let (sn, cs) = 0.10f32.sin_cos();
                (0..=20)
                    .map(|j| {
                        let v = j as f32 / 20.0;
                        let (u, s) = if v < 0.5 { (1.0 - v * 2.0, 1.0) } else { ((v - 0.5) * 2.0, -1.0) };
                        let u = u * u;
                        let t = half(u) * s * chord * 1.1;
                        // (the leading edge forward in the way it turns: over the top going aft, +a about X)
                        let q = (0.28 - u) * chord;
                        (p(q * sn - t * cs, r, q * cs + t * sn), [r, q], 0.0)
                    })
                    .collect()
            })
            .collect();
        m.grid(&mt(mat::SATIN, BLADE_BLACK[0], BLADE_BLACK[1], BLADE_BLACK[2]), &rows[..22], false, true);
        m.grid(&mt(mat::SATIN, 0.52, 0.36, 0.02), &rows[21..], false, true);
        let ring: Vec<Vec3> = rows[26][..20].iter().map(|q| q.0).collect();
        m.fan(&mt(mat::SATIN, 0.52, 0.36, 0.02), ring.iter().copied().sum::<Vec3>() / 20.0, &ring, turn * Vec3::Y);
    }
    let k = b.add("tail rotor", G_TAIL, m, Anim::hinge(Drive::new(Input::Rotor(10), 1.0)), c, Vec3::X, None);
    b.role(k, Role::TailRotor);
    let mut d = Mesh::default();
    let m_ = Mat { id: mat::PROPDISC, pat: pat::BLADE, col: Vec3::new(0.06, 0.055, 0.035), extra: r1 };
    let (na, rs) = (96u32, [0.16, 0.45, 0.75, 1.02, r1]);
    for r in rs {
        for j in 0..=na {
            let (s, co) = (j as f32 / na as f32 * TAU).sin_cos();
            let i = d.push(c + Vec3::new(0.0, r * co, r * s), Vec3::NEG_X, [r * co, r * s], &m_, 2.0);
            d.v[i as usize].col[3] = chord;
        }
    }
    for i in 0..rs.len() as u32 - 1 {
        for j in 0..na {
            let a = i * (na + 1) + j;
            d.i.extend([a, a + na + 1, a + 1, a + 1, a + na + 1, a + na + 2]);
        }
    }
    let k = b.fixed("tail rotor blur", G_TAIL, d);
    b.role(k, Role::TailRotor);
    b.pieces[k].vis = Vis::FastProp;
    b.pieces[k].glass = true;
    b.pieces[k].occluder = false;
}
