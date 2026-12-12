//! The four Rolls-Royce Trent 970 nacelles: the inlet with its bare lip and
//! acoustic liner, the 24-blade fan and spinner, the nose cowl, fan cowl and
//! (inboard engines only) the translating-cowl thrust reverser over its
//! cascades, or (outboard) the fixed fan exhaust cowl; the bypass duct with
//! its outlet guide vanes and bifurcations, the core cowl, primary nozzle
//! and plug; the pylons faired into the wing with their heat shields;
//! strakes, latches, seams, the drain mast, scoops and vents.
//!
//! # References
//!
//! - The nacelle's outline: the AC's Trent 900 nacelle drawing (p112),
//!   read from its vector lines at 34.0 pt/m: the lip scarfed (its bottom
//!   0.35 m behind its top), the cowl 3.86 m deep, 1.85 m above the axis
//!   and 2.02 m below it (the fan case's gearbox bulge), 3.88 m wide; the
//!   joints at 1.67 m (nose cowl / fan cowl) and 3.77 m (fan cowl / thrust
//!   reverser) behind the lip's top, the fan nozzle at 6.17-6.20 m, the core
//!   cowl stepping down to the primary nozzle at 6.93 m (0.84 m radius), the
//!   plug from 0.60 m to its tip at 8.39 m [der]. Thrust reversers on the
//!   inboard engines, fixed fan exhaust cowls outboard [pub AC p112 text].
//! - Ground clearance 1.05 m inboard, 1.90 m outboard at MRW forward CG
//!   [pub AC p37]: the axis is set so the cowl's lowest point is there
//!   (the test checks).
//! - Fan: 2.95 m, 24 swept wide-chord hollow titanium blades [pub EASA
//!   E.012 for the diameter; the blade count sec, Rolls-Royce]; turning
//!   anticlockwise seen from behind, as Rolls-Royce's three-shaft fans do
//!   [sec, unverified for the 970].
//! - Shapes the drawing does not give (the inlet's inside, the fan's hub,
//!   the blades' twist and sweep, the bifurcations, the pylons' sections
//!   and fairings, strakes, latches and vents) are ESTIMATES from
//!   photographs, e.g.
//!   https://commons.wikimedia.org/wiki/File:Rolls-Royce_Trent_900_on_A380.jpg ,
//!   https://commons.wikimedia.org/wiki/File:A380_engine_pylon.jpg .
//! - The pylons' toe-in (1.0°) and nose-down pitch (1.5°) are ESTIMATES
//!   (typical of underwing installations; the A380's are not published).
//!
//! # Simplifications
//!
//! - The four fans turn together on the shared `Input::Prop` (one engine
//!   state drives all four); the fan is drawn turning at every speed, as the
//!   747's (no blur disc).
//! - The thrust reversers' blocker doors are not modelled; the cascades
//!   show when the translating cowls run aft.
use super::wing::{wing_lower_y, wpt};
use super::*;
use glam::{Mat3, Quat};
use std::f32::consts::{PI, TAU};

/// Toe-in and nose-down pitch of the engines' axes [est].
const TOE_DEG: f32 = 1.0;
const PITCH_DEG: f32 = 1.5;

// ---------------------------------------------------------------- the nacelle's lines

/// The cowl's outline from AC p112: distance aft of the lip's top, its top
/// and bottom above and below the axis, its half width [der; width est
/// from the published 3.88 m at the widest].
#[rustfmt::skip]
const COWL: [[f32; 4]; 12] = [
    [0.90, 1.775, 1.905, 1.835],
    [1.20, 1.810, 1.950, 1.875],
    [1.67, 1.850, 2.000, 1.920],
    [2.23, 1.860, 2.020, 1.940],
    [3.00, 1.845, 2.000, 1.925],
    [3.77, 1.800, 1.930, 1.870],
    [4.20, 1.770, 1.885, 1.830],
    [4.63, 1.730, 1.830, 1.785],
    [5.10, 1.670, 1.750, 1.715],
    [5.50, 1.600, 1.660, 1.635],
    [5.85, 1.530, 1.575, 1.555],
    [6.17, 1.450, 1.500, 1.475],
];
/// The joints: nose cowl / fan cowl, fan cowl / reverser (or fan exhaust
/// cowl), and the fan nozzle's exit [der AC p112].
const J_FAN: f32 = 1.67;
const J_REV: f32 = 3.77;
const S_EXIT: f32 = 6.17;
/// The lip's highlight: a circle 1.62 m round, its centre 0.15 m under the
/// axis, scarfed (its bottom `SCARF` behind its top) [der AC p112].
const HL_R: f32 = 1.62;
const HL_DY: f32 = -0.15;
const SCARF: f32 = 0.353;
/// The inlet's throat (radius, distance behind the highlight) and the fan
/// case's radius [est].
const THROAT: (f32, f32) = (1.42, 0.30);
const CASE_R: f32 = 1.495;
/// The spinner's tip, the fan blades' roots and tips [est round `FAN_FACE`].
const SPIN_TIP: f32 = 1.02;
const HUB_R: f32 = 0.48;
/// Where the bypass duct's walls run: the core cowl's radius along it
/// (inside, then the part showing aft of the fan nozzle) [der aft of 6.17 m
/// from AC p112; est inside].
#[rustfmt::skip]
const CORE: [[f32; 2]; 8] = [[2.00, 0.80], [2.60, 0.95], [3.40, 1.06], [4.20, 1.12], [5.20, 1.08], [6.20, 1.00], [6.63, 0.89], [CORE_EXIT, CORE_R]];
/// The reverser's run aft when deployed [est: enough to uncover 0.65 m of cascades].
const REV_TRAVEL: f32 = 0.65;

/// Monotone-ish interpolation in a table (Catmull-Rom on the columns).
fn interp<const N: usize>(t: &[[f32; N]], col: usize, s: f32) -> f32 {
    let n = t.len();
    if s <= t[0][0] {
        return t[0][col];
    }
    if s >= t[n - 1][0] {
        return t[n - 1][col];
    }
    let i = (0..n - 1).find(|&i| s < t[i + 1][0]).unwrap();
    let h = t[i + 1][0] - t[i][0];
    let u = (s - t[i][0]) / h;
    let slope = |k: usize| -> f32 {
        let (a, b) = (k.saturating_sub(1), (k + 1).min(n - 1));
        (t[b][col] - t[a][col]) / (t[b][0] - t[a][0]) * h
    };
    let (y0, y1, m0, m1) = (t[i][col], t[i + 1][col], slope(i), slope(i + 1));
    let (u2, u3) = (u * u, u * u * u);
    (2.0 * u3 - 3.0 * u2 + 1.0) * y0 + (u3 - 2.0 * u2 + u) * m0 + (-2.0 * u3 + 3.0 * u2) * y1 + (u3 - u2) * m1
}

/// The cowl's main surface at station s, angle a round from the top
/// (through +x, outboard on the right engine): an ellipse off-centre on
/// the axis (engine frame: +z aft along the axis, origin on the axis at the
/// lip's top).
fn cowl(s: f32, a: f32) -> Vec3 {
    let (rt, rb, w) = (interp(&COWL, 1, s), interp(&COWL, 2, s), interp(&COWL, 3, s));
    let (yc, h) = (0.5 * (rt - rb), 0.5 * (rt + rb));
    Vec3::new(w * a.sin(), yc + h * a.cos(), s)
}
/// The lip's highlight at angle a.
fn highlight(a: f32) -> Vec3 {
    Vec3::new(HL_R * a.sin(), HL_DY + HL_R * a.cos(), SCARF * 0.5 * (1.0 - a.cos()))
}
/// Round the lip, t from -1 (the throat, inside) through 0 (the highlight)
/// to 1 (the cowl's main surface at `COWL[0]`'s station, outside).
fn lip(t: f32, a: f32) -> Vec3 {
    let h = highlight(a);
    if t >= 0.0 {
        let s = h.z + (COWL[0][0] - h.z) * t.powf(1.5);
        let e = cowl(COWL[0][0], a);
        let k = (1.0 - (1.0 - t).powi(2)).max(0.0).sqrt();
        Vec3::new(h.x + (e.x - h.x) * k, h.y + (e.y - h.y) * k, s)
    } else {
        let u = -t;
        let s = h.z + THROAT.1 * u.powf(1.5);
        let k = (1.0 - (1.0 - u).powi(2)).max(0.0).sqrt();
        let r = HL_R + (THROAT.0 - HL_R) * k;
        let dy = HL_DY * (1.0 - 0.4 * u);
        Vec3::new(r * a.sin(), dy + r * a.cos(), s)
    }
}
/// The inlet's diffuser from the throat to the fan case, v 0..1.
fn duct(v: f32, a: f32) -> Vec3 {
    let h = highlight(a);
    let s0 = h.z + THROAT.1;
    let s = s0 + (FAN_FACE - 0.15 - s0) * v;
    let r = THROAT.0 + (CASE_R - THROAT.0) * smoothstep(0.0, 1.0, v);
    let dy = HL_DY * 0.6 * (1.0 - smoothstep(0.0, 1.0, v));
    Vec3::new(r * a.sin(), dy + r * a.cos(), s)
}
/// A ring of radius r round the axis at station s.
fn ring(s: f32, r: f32, a: f32) -> Vec3 {
    Vec3::new(r * a.sin(), r * a.cos(), s)
}

/// A grid over (profile parameter, angle round from the top), the angle
/// wrapping; uv = (station, arc length round from the top, m).
fn rev_grid(m: &mut Mesh, mat: &Mat, ps: &[f32], na: usize, pt: &dyn Fn(f32, f32) -> Vec3, flip: bool) {
    let rows: Vec<Vec<SP>> = ps
        .iter()
        .map(|&p| {
            let mut arc = 0.0;
            let mut prev = pt(p, 0.0);
            (0..=na)
                .map(|k| {
                    let a = k as f32 / na as f32 * TAU;
                    let q = pt(p, a);
                    arc += (q - prev).length();
                    prev = q;
                    (q, [q.z, arc], 0.0)
                })
                .collect()
        })
        .collect();
    m.grid(mat, &rows, true, flip);
}
/// n + 1 values from a to b.
fn span(a: f32, b: f32, n: usize) -> Vec<f32> {
    (0..=n).map(|k| a + (b - a) * k as f32 / n as f32).collect()
}

// ---------------------------------------------------------------- materials

const LIP: Mat = mt(mat::ALU, 0.78, 0.79, 0.81);
const LINER: Mat = mt(mat::SATIN, 0.10, 0.10, 0.11);
const DUCT: Mat = mt(mat::SATIN, 0.16, 0.16, 0.17);
const CORE_PAINT: Mat = mt(mat::PAINT, 0.50, 0.51, 0.52);
const TITANIUM: Mat = mt(mat::STEEL, 0.48, 0.49, 0.51);
const HEAT_SHIELD: Mat = mt(mat::STEEL, 0.42, 0.40, 0.37);
const LATCH: Mat = mt(mat::SATIN, 0.45, 0.46, 0.47);
const SEAM: Mat = mt(mat::BLACK, 0.03, 0.03, 0.035);
const NA: usize = 64;

// ---------------------------------------------------------------- the engine's frame

/// Engine e's frame (right side): the axis's point at the lip's top
/// station, and the rotation taking the engine frame to the body (toe-in,
/// nose-down pitch). The axis's height puts the cowl's lowest point at the
/// published ground clearance.
fn frame(e: usize) -> (Vec3, Quat) {
    let rot = Quat::from_rotation_y(TOE_DEG.to_radians()) * Quat::from_rotation_x(-PITCH_DEG.to_radians());
    // The cowl's lowest point below the axis, in the body (pitched).
    let low = (0..=120)
        .flat_map(|i| {
            let s = COWL[0][0] + (S_EXIT - COWL[0][0]) * i as f32 / 120.0;
            (0..=12).map(move |j| (s, PI + (j as f32 - 6.0) * 0.02))
        })
        .map(|(s, a)| (rot * cowl(s, a)).y)
        .fold(f32::MAX, f32::min);
    let o = Vec3::new(ENG[e][0], by(NAC_LOW_H[e]) - low, bz(ENG[e][2]));
    (o, rot)
}
/// The left engine's frame: the mirror image's origin, turned the other way (a rotation, not a reflection).
fn frame_left(e: usize) -> (Vec3, Quat) {
    let (o, _) = frame(e);
    let rot = Quat::from_rotation_y(-TOE_DEG.to_radians()) * Quat::from_rotation_x(-PITCH_DEG.to_radians());
    (o * Vec3::new(-1.0, 1.0, 1.0), rot)
}
/// The centre of engine e's core nozzle exit, right side, body frame: on
/// its axis `CORE_EXIT` aft of the lip, toed in and pitched with it (the
/// contrails' emitter, `super::exhaust`).
pub(super) fn core_exit(e: usize) -> Vec3 {
    let (o, rot) = frame(e);
    o + rot * Vec3::Z * CORE_EXIT
}
fn place(m: &mut Mesh, o: Vec3, rot: Quat) {
    m.transform(0, glam::Mat4::from_rotation_translation(rot, o));
}

// ---------------------------------------------------------------- the nacelle

/// The fixed nacelle of engine e (right side, engine frame): everything but
/// the fan and, inboard, the reverser's translating cowl.
fn nacelle(e: usize) -> Mesh {
    let mut m = Mesh::default();
    let cowl_mat = SKIN.pat(pat::NACELLE);
    // The lip (bare, anti-iced) round the highlight, the painted cowl behind it.
    rev_grid(&mut m, &LIP, &span(-0.55, 0.12, 12), NA, &|t, a| lip(t, a), false);
    rev_grid(&mut m, &cowl_mat, &span(0.12, 1.0, 10), NA, &|t, a| lip(t, a), false);
    // the acoustic liner inside, from the lip to the fan case
    rev_grid(&mut m, &LINER, &span(-1.0, -0.55, 4), NA, &|t, a| lip(t, a), false);
    rev_grid(&mut m, &LINER, &span(0.0, 1.0, 8), NA, &|v, a| duct(v, a), true);
    // the fan case round the blades: its rub strip
    rev_grid(&mut m, &DUCT, &[FAN_FACE - 0.15, FAN_FACE + 0.35], NA, &|s, a| ring(s, CASE_R, a), true);
    // The cowls: nose cowl to `J_FAN`, fan cowl to `J_REV`, with their seams.
    let body = |s: f32, a: f32| cowl(s, a);
    rev_grid(&mut m, &cowl_mat, &span(COWL[0][0], J_FAN - 0.004, 6), NA, &body, false);
    rev_grid(&mut m, &cowl_mat, &span(J_FAN + 0.004, J_REV - 0.004, 12), NA, &body, false);
    for j in [J_FAN, J_REV] {
        rev_grid(&mut m, &SEAM, &[j - 0.0045, j + 0.0045], NA, &|s, a| cowl(s, a) * Vec3::new(0.996, 1.0, 1.0) - Vec3::new(0.0, 0.004 * a.cos(), 0.0), false);
    }
    if !HAS_REVERSER[e] {
        // The fixed fan exhaust cowl and its inner wall (outboard engines).
        aft_cowl(&mut m, J_REV + 0.004);
    } else {
        // The reverser's cascades under the translating cowl: a dark grille
        // ring with its vanes, and the fixed structure's ring ahead of it.
        let r = |s: f32| interp(&COWL, 3, s).min(interp(&COWL, 1, s)) - 0.10;
        rev_grid(&mut m, &mt(mat::SATIN, 0.06, 0.06, 0.065), &[J_REV + 0.01, J_REV + REV_TRAVEL + 0.05], NA, &|s, a| ring(s, r(s), a), false);
        for k in 0..72 {
            let a = (k as f32 + 0.5) / 72.0 * TAU;
            let p = ring(J_REV + 0.36, r(J_REV) + 0.02, a);
            let n = Vec3::new(a.sin(), a.cos(), 0.0);
            m.rbox(&mt(mat::SATIN, 0.16, 0.16, 0.17), p, Vec3::new(0.006, 0.03, 0.32), 0.002, Quat::from_mat3(&Mat3::from_cols(n.cross(Vec3::Z), n, Vec3::Z)));
        }
        // the cascades' frame where the sleeve slides off it, and the duct's wall inside behind them
        rev_grid(&mut m, &DUCT, &[FAN_FACE + 0.35, J_REV + 0.02], NA, &|s, a| ring(s, CASE_R - 0.01 * (s - FAN_FACE) / 3.0, a), true);
        // the fan cowl's trailing edge, which the sleeve uncovers
        rev_grid(&mut m, &WELL_MAT, &[0.0, 1.0], NA, &|t, a| cowl(J_REV - 0.004, a).lerp(ring(J_REV - 0.004, r(J_REV), a), t), false);
    }
    // Bypass duct: the fan case's wall behind the fan to the reverser.
    if !HAS_REVERSER[e] {
        rev_grid(&mut m, &DUCT, &[FAN_FACE + 0.35, J_REV], NA, &|s, a| ring(s, CASE_R - 0.01 * (s - FAN_FACE) / 3.0, a), true);
    }
    // The core: the splitter's lip, the core cowl down the duct and out
    // behind the fan nozzle, the primary nozzle and the plug.
    let core_r = |s: f32| interp(&CORE, 1, s);
    rev_grid(&mut m, &LIP, &[1.93, 1.97, 2.0], NA, &|s, a| ring(s, if s < 1.95 { 0.74 } else { 0.78 + (s - 1.97) * 0.6 }, a), false);
    m.disc(&DARK, Vec3::Z * 1.96, Vec3::NEG_Z, Vec3::Y, 0.74, 40);
    rev_grid(&mut m, &DUCT, &span(2.0, 4.2, 6), NA, &|s, a| ring(s, core_r(s), a), false);
    rev_grid(&mut m, &CORE_PAINT, &span(4.2, 6.60, 10), NA, &|s, a| ring(s, core_r(s), a), false);
    rev_grid(&mut m, &EXHAUST_MAT, &span(6.60, CORE_EXIT, 3), NA, &|s, a| ring(s, core_r(s), a), false);
    // the primary nozzle's lip and the inside of its exit
    rev_grid(&mut m, &EXHAUST_MAT, &[CORE_EXIT, CORE_EXIT - 0.002, CORE_EXIT - 0.45], NA, &|s, a| ring(s, if s > CORE_EXIT - 0.01 { CORE_R - 0.03 } else { CORE_R - 0.05 }, a), false);
    m.disc(&DARK, Vec3::Z * (CORE_EXIT - 0.45), Vec3::Z, Vec3::Y, CORE_R - 0.05, 32);
    // the plug: from inside the nozzle to its rounded tip at `NAC_L`
    let plug: Vec<f32> = span(CORE_EXIT - 0.25, NAC_L, 16);
    rev_grid(&mut m, &EXHAUST_MAT, &plug, 40, &|s, a| {
        let u = ((s - CORE_EXIT) / (NAC_L - CORE_EXIT)).max(0.0);
        let r = if s < CORE_EXIT { PLUG_R + 0.02 * (CORE_EXIT - s) } else { PLUG_R * (1.0 - u) * (1.0 + 0.18 * u) };
        let r = if u > 0.96 { r.min(0.05 * ((1.0 - u) / 0.04).max(0.0).sqrt()) } else { r };
        ring(s, r.max(0.0), a)
    }, false);
    // The outlet guide vanes behind the fan, and the bifurcations.
    let ogv = mt(mat::SATIN, 0.22, 0.22, 0.23);
    for k in 0..48 {
        let a = (k as f32 + 0.5) / 48.0 * TAU;
        let rad = Vec3::new(a.sin(), a.cos(), 0.0);
        let tang = Vec3::Z.cross(rad);
        m.patch(&ogv, 3, 4, false, |u, v| {
            let r = core_r(2.3) + (CASE_R - 0.012 - core_r(2.3)) * u;
            let z = 2.18 + 0.26 * v;
            // cambered to take the fan's swirl out: the leading edge turned with it
            (rad * r + tang * (0.06 * (1.0 - v) * (1.0 - v)) + Vec3::Z * z, [r, z], 0.0)
        });
    }
    for (a, th, s1) in [(0.0f32, 0.11f32, 6.05f32), (PI, 0.07, 5.60)] {
        let rad = Vec3::new(a.sin(), a.cos(), 0.0);
        let side = Vec3::Z.cross(rad);
        let pts: Vec<Vec2> = vec![Vec2::new(2.55, core_r(2.55) - 0.02), Vec2::new(s1, core_r(s1) - 0.02), Vec2::new(s1 - 0.15, CASE_R + 0.02), Vec2::new(2.85, CASE_R + 0.02)];
        m.slab(&DUCT, &pts, &[], side * th, Vec3::Z, rad, 2.0 * th);
    }
    // Latches under the fan cowl and the reverser (or exhaust cowl), on the
    // bottom split line, and the split line itself.
    for s in [2.25f32, 2.85, 3.40, 4.40, 5.05, 5.60] {
        let p = cowl(s, PI);
        m.rbox(&LATCH, p - Vec3::Y * 0.004, Vec3::new(0.05, 0.008, 0.11), 0.004, Quat::IDENTITY);
    }
    m.rbox(&SEAM, cowl(0.5 * (J_FAN + S_EXIT), PI) + Vec3::Y * 0.001, Vec3::new(0.004, 0.004, 0.5 * (S_EXIT - J_FAN)), 0.001, Quat::from_rotation_x(((interp(&COWL, 2, J_FAN) - interp(&COWL, 2, S_EXIT)) / (S_EXIT - J_FAN)).atan()));
    // The drain mast under the nacelle behind the fan cowl.
    {
        let p = cowl(J_REV + 0.18, PI);
        let pts = [Vec2::new(-0.10, 0.0), Vec2::new(0.12, 0.0), Vec2::new(0.16, -0.17), Vec2::new(0.06, -0.17)];
        m.slab(&LATCH, &pts, &[], p + Vec3::new(-0.008, 0.01, 0.0), Vec3::Z, Vec3::Y, 0.016);
        m.tube(&DARK, &[p + Vec3::new(0.0, -0.16, 0.14), p + Vec3::new(0.0, -0.17, 0.19)], &|_| 0.008, 6, true);
    }
    // The strake on the inboard side of the fan cowl [est: as drawn on AC
    // p112, s 2.3-3.2], a thin plate standing off the cowl.
    {
        let a = -0.95f32;
        let base = |s: f32| cowl(s, a);
        let n = Vec3::new(a.sin(), a.cos(), 0.0);
        let along = (base(3.2) - base(2.2)).normalize();
        let up = (n - along * n.dot(along)).normalize();
        let pts = [Vec2::new(0.0, -0.02), Vec2::new(1.0, -0.02), Vec2::new(1.0, 0.30), Vec2::new(0.86, 0.31)];
        m.slab(&cowl_mat, &pts, &[], base(2.2) + along.cross(up).normalize() * 0.008, along, up, 0.016);
    }
    // A scoop and its exhaust grille on the fan cowl's lower outboard side,
    // the inlet anti-ice exhaust grille on the nose cowl [est, from AC p112].
    {
        let a = PI - 0.55;
        let n = Vec3::new(a.sin(), a.cos(), 0.0);
        let rot = Quat::from_mat3(&Mat3::from_cols(Vec3::Z.cross(n), n, Vec3::Z));
        m.rbox(&cowl_mat, cowl(3.05, a) + n * 0.02, Vec3::new(0.10, 0.05, 0.16), 0.03, rot);
        m.rbox(&DARK, cowl(3.05, a) + n * 0.04 - Vec3::Z * 0.161, Vec3::new(0.07, 0.025, 0.004), 0.003, rot);
        m.rbox(&DARK, cowl(3.28, a + 0.12) + n * 0.002, Vec3::new(0.12, 0.004, 0.05), 0.002, rot);
        let a2 = PI - 0.35;
        let n2 = Vec3::new(a2.sin(), a2.cos(), 0.0);
        let rot2 = Quat::from_mat3(&Mat3::from_cols(Vec3::Z.cross(n2), n2, Vec3::Z));
        for k in 0..6 {
            m.rbox(&DARK, cowl(1.10 + k as f32 * 0.05, a2) + n2 * 0.001, Vec3::new(0.11, 0.004, 0.012), 0.002, rot2);
        }
    }
    m
}

/// The aft cowl (the translating cowl of a reverser, or the fixed fan
/// exhaust cowl) from station s0 to the fan nozzle, with its inner wall
/// round the bypass duct, its front face and the nozzle's lip.
fn aft_cowl(m: &mut Mesh, s0: f32) {
    let cowl_mat = SKIN.pat(pat::NACELLE);
    rev_grid(m, &cowl_mat, &span(s0, S_EXIT, 12), NA, &|s, a| cowl(s, a), false);
    // the nozzle's lip, and the duct's wall inside back to the front
    let inner = |s: f32| CASE_R - 0.01 * (s - FAN_FACE) / 3.0 - 0.09 * smoothstep(J_REV, S_EXIT, s);
    rev_grid(m, &LIP, &[S_EXIT, S_EXIT + 0.004], NA, &|s, a| if s > S_EXIT { ring(S_EXIT + 0.004, inner(S_EXIT) + 0.01, a) } else { cowl(S_EXIT, a) }, false);
    rev_grid(m, &DUCT, &span(s0, S_EXIT + 0.004, 8), NA, &|s, a| ring(s, inner(s) + if s > S_EXIT { 0.01 } else { 0.0 }, a), true);
    // its front face
    rev_grid(m, &WELL_MAT, &[0.0, 1.0], NA, &|t, a| cowl(s0, a).lerp(ring(s0, inner(s0), a), t), true);
}

/// The fan (engine frame): the spinner, the hub, 24 swept wide-chord
/// blades turning anticlockwise seen from behind.
fn fan() -> Mesh {
    let mut m = Mesh::default();
    // The spinner: a cone, slightly ogival, its tip rounded.
    let face = FAN_FACE - 0.08;
    let prof: Vec<[f32; 2]> = (0..=18)
        .map(|k| {
            let u = k as f32 / 18.0;
            let r = HUB_R * u.powf(0.82);
            [if k == 0 { 0.0 } else { r.max(0.01) }, SPIN_TIP + (face - SPIN_TIP) * u]
        })
        .collect();
    // (the lathe runs up its axis: from the tip aft)
    m.lathe(&mt(mat::SATIN, 0.50, 0.51, 0.53).pat(pat::SPINNER), Vec3::ZERO, Vec3::Z, &prof, 40, true);
    // the hub behind it, under the blades' roots
    m.lathe(&mt(mat::SATIN, 0.36, 0.37, 0.38), Vec3::ZERO, Vec3::Z, &[[HUB_R, face], [HUB_R + 0.02, FAN_FACE + 0.10], [0.70, 1.94]], 40, true);
    for k in 0..24 {
        let rot = Quat::from_rotation_z(k as f32 / 24.0 * TAU);
        let rad = rot * Vec3::Y;
        let tang = Vec3::Z.cross(rad);
        let blade = Foil {
            at: Box::new(move |r: f32| {
                let u = ((r - HUB_R) / (FAN_R - 0.01 - HUB_R)).clamp(0.0, 1.0);
                // stagger from the axis: 25° at the hub to 62° at the tip
                let beta = (25.0 + 37.0 * u.powf(0.8)).to_radians();
                let cdir = Vec3::Z * beta.cos() - tang * beta.sin();
                let up = -(tang * beta.cos() + Vec3::Z * beta.sin());
                // wide chord, the leading edge swept back toward the tip
                let ch = 0.48 + 0.20 * (PI * u * 0.8).sin();
                let s_le = FAN_FACE - 0.10 - 0.03 * (PI * u).sin() + 0.16 * u * u;
                Sect { le: Vec3::Z * s_le + rad * r, c: ch, cdir, up, tf: 1.8 - 1.3 * u }
            }),
            t: 0.05,
            camber: 0.05,
        };
        blade.skin(&mut m, &TITANIUM, HUB_R - 0.01, FAN_R - 0.012, 10, &|_| 0.0, &|_| 1.0, 7, false);
        blade.cap(&mut m, &TITANIUM, FAN_R - 0.012, 0.0, 1.0, false);
    }
    m
}

/// The pylon of engine e (right side, body frame): from its nose over the
/// fan cowl up into the wing, back along the reverser and the core to its
/// heat shield over the plug, and its aft fairing up under the wing.
fn pylon(e: usize) -> Mesh {
    let (o, rot) = frame(e);
    let at = |s: f32, y: f32| o + rot * Vec3::new(0.0, y, s);
    let x = ENG[e][0];
    let le_z = bz(le_d(x));
    let le_low = wpt(x, 0.012, -1.0).y;
    let s_le = le_z - o.z;
    // its tail under the wing, short of the flap-track fairings [est]
    let s_end = bz(le_d(x)) + 0.56 * chord(x) - o.z;
    // The keel line it sits on: the cowl's top, the core cowl's, the heat
    // shield rising off the plug, the aft fairing's underside up to the wing.
    let core_r = |s: f32| interp(&CORE, 1, s);
    let hs_end = NAC_L - 0.45;
    let bottom = |s: f32| -> f32 {
        if s <= S_EXIT {
            at(s, cowl(s, 0.0).y - 0.05).y
        } else if s <= CORE_EXIT {
            at(s, core_r(s) - 0.04).y
        } else if s <= hs_end {
            let u = (s - CORE_EXIT) / (hs_end - CORE_EXIT);
            at(s, CORE_R - 0.04 + 0.30 * u * u).y
        } else {
            let u = ((s - hs_end) / (s_end - hs_end)).clamp(0.0, 1.0);
            let top = wing_lower_y(x, o.z + s).unwrap_or(le_low);
            let a = at(s, CORE_R + 0.26).y;
            a + (top - a) * smoothstep(0.0, 1.0, u)
        }
    };
    // Its top: up into the wing behind the leading edge; ahead of it a
    // fairing from its nose rising to under the leading edge.
    let s_nose = 1.35;
    let top = |s: f32| -> f32 {
        if s >= s_le + 0.05 {
            wing_lower_y(x, o.z + s).unwrap_or(le_low) + 0.30
        } else {
            let line = le_low + 0.05 - (s_le - s) * 0.16;
            let base = at(s, cowl(s.min(S_EXIT), 0.0).y).y;
            line.max(base + 0.34 * smoothstep(s_nose, s_nose + 0.9, s).sqrt())
        }
    };
    let half_w = |s: f32| -> f32 { 0.30 * smoothstep(s_nose - 0.05, s_nose + 0.9, s).sqrt().max(0.06) * (1.0 - smoothstep(s_end - 2.5, s_end, s) * 0.6) };
    let mut m = Mesh::default();
    let mat = SKIN.pat(pat::NACELLE);
    let section = |s: f32, a0: f32, a1: f32| -> Vec<SP> {
        let (yb, yt) = (bottom(s), top(s).max(bottom(s) + 0.02));
        let c = at(s, 0.0);
        let w = half_w(s);
        let n = 14;
        let mut arc = 0.0;
        let mut prev: Option<Vec3> = None;
        (0..=n)
            .map(|j| {
                let a = a0 + (a1 - a0) * j as f32 / n as f32;
                let (sn, cs) = a.sin_cos();
                let ex = |v: f32| v.signum() * v.abs().powf(2.0 / 3.5);
                let p = Vec3::new(c.x + w * ex(cs), yt - (yt - yb) * ex(sn), c.z);
                if let Some(q) = prev {
                    arc += (p - q).length();
                }
                prev = Some(p);
                (p, [s, arc], 0.0)
            })
            .collect()
    };
    let grid = |m: &mut Mesh, mat: &Mat, ss: &[f32], a0: f32, a1: f32| {
        let rows: Vec<Vec<SP>> = ss.iter().map(|&s| section(s, a0, a1)).collect();
        m.grid(mat, &rows, false, false);
    };
    let n_front = (((S_EXIT - s_nose) / 0.15).ceil() as usize).max(4);
    let mut front = span(s_nose, S_EXIT, n_front);
    front[0] += 0.001;
    grid(&mut m, &mat, &front, 0.0, PI);
    // behind the fan nozzle: the heat shield under it as far as the plug's middle, then the painted aft fairing
    let hot = span(S_EXIT, hs_end, (((hs_end - S_EXIT) / 0.15).ceil() as usize).max(4));
    grid(&mut m, &mat, &hot, 0.0, 0.30 * PI);
    grid(&mut m, &mat, &hot, 0.70 * PI, PI);
    grid(&mut m, &HEAT_SHIELD, &hot, 0.30 * PI, 0.70 * PI);
    let aft = span(hs_end, s_end, (((s_end - hs_end) / 0.15).ceil() as usize).max(4));
    grid(&mut m, &mat, &aft, 0.0, PI);
    // its nose and tail closed
    let pts: Vec<Vec3> = section(front[0], 0.0, PI).into_iter().map(|q| q.0).collect();
    let c = pts.iter().fold(Vec3::ZERO, |a, p| a + *p) / pts.len() as f32;
    m.fan(&mat, c, &pts, -Vec3::Z);
    // Fasteners along the pylon's side panels [est].
    for side in [-1.0f32, 1.0] {
        let mut s = 2.2;
        while s < s_le - 0.3 {
            let (yb, yt) = (bottom(s), top(s));
            if yt - yb > 0.25 {
                let c = at(s, 0.0);
                let p = Vec3::new(c.x + side * (half_w(s) + 0.0005), yb + 0.55 * (yt - yb), c.z);
                m.screw(&mt(mat::LIVERY, 0.8, 0.8, 0.78), p, Vec3::X * side, 0.006, s * 13.0 + side);
            }
            s += 0.25;
        }
    }
    m
}

pub(super) fn engines(b: &mut Builder) {
    for e in 0..2 {
        let (o, rot) = frame(e);
        let mut n = nacelle(e);
        place(&mut n, o, rot);
        n.append(&pylon(e));
        b.pair(NACELLE_NAMES[e], [G_LWING, G_RWING], n, |_| Anim::Fixed, Vec3::ZERO, Vec3::X, [None, None]);
        // The fans are not mirrored: all four turn the same way.
        for (side, (fo, frot)) in [(0usize, frame_left(e)), (1, (o, rot))] {
            let mut f = fan();
            place(&mut f, fo, frot);
            let k = b.add(FAN_NAMES[e][side], [G_LWING, G_RWING][side], f, Anim::hinge(Drive::new(Input::Prop, 1.0)), fo, frot * Vec3::Z, None);
            b.role(k, Role::Prop);
        }
        if HAS_REVERSER[e] {
            let mut r = Mesh::default();
            aft_cowl(&mut r, J_REV + 0.004);
            place(&mut r, o, rot);
            let dir = rot * Vec3::Z;
            b.pair(["left inboard reverser", "right inboard reverser"], [G_LWING, G_RWING], r, |sd| Anim::slide(Drive::new(Input::Reverser, REV_TRAVEL), dir * Vec3::new(sd, 1.0, 1.0)), Vec3::ZERO, Vec3::X, [None, None]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn posed(m: &Model, rev: f64, prop: f64) -> Vec<glam::Mat4> {
        let mut p = crate::plane::Plane::spawn(&SPEC, 0.6, -2.1, 1000.0, 0.0, 120.0);
        p.gear = 1.0;
        p.reverser = rev;
        p.prop = prop;
        p.pose(&m.pieces)
    }
    fn verts<'a>(m: &'a Model, pose: &'a [glam::Mat4], name: &str) -> Vec<Vec3> {
        let i = m.pieces.iter().position(|p| p.name == name).unwrap_or_else(|| panic!("no {name}"));
        m.pieces[i].mesh.v.iter().map(|v| pose[i].transform_point3(Vec3::from(v.pos))).collect()
    }

    /// The nacelles hang at the published clearances, lips and sizes, and
    /// stay under the wing.
    #[test]
    fn nacelles_where_published() {
        let m = build();
        let pose = posed(&m, 0.0, 0.0);
        for e in 0..2 {
            for side in [0usize, 1] {
                let n = NACELLE_NAMES[e][side];
                let v = verts(&m, &pose, n);
                let low = v.iter().map(|q| q.y).fold(f32::MAX, f32::min) + YG;
                let front = v.iter().map(|q| q.z).fold(f32::MAX, f32::min) + ZN;
                println!("{n}: lowest vertex (the drain mast) {low:.3} m, front {front:.2} m from the nose (AC {:.2})", ENG[e][2]);
                assert!(low > NAC_LOW_H[e] - 0.22, "{n}: {low}");
                assert!((front - ENG[e][2]).abs() < 0.06, "{n}: {front}");
            }
            // The cowl's lowest point: the published clearance.
            let (o, rot) = frame(e);
            let low = (0..=400).flat_map(|i| (0..=40).map(move |j| (COWL[0][0] + (S_EXIT - COWL[0][0]) * i as f32 / 400.0, PI + (j as f32 - 20.0) * 0.01))).map(|(s, a)| (o + rot * cowl(s, a)).y + YG).fold(f32::MAX, f32::min);
            println!("engine {e}: the cowl's lowest point {low:.3} m (AC {:.2})", NAC_LOW_H[e]);
            assert!((low - NAC_LOW_H[e]).abs() < 0.005);
            // 3.88 m wide, the cowl 3.86 m deep, 8.39 m from the lip to the plug's tip.
            let cw: Vec<Vec3> = (0..360).map(|k| cowl(2.23, k as f32 / 360.0 * TAU)).collect();
            let w = cw.iter().map(|q| q.x).fold(f32::MIN, f32::max) - cw.iter().map(|q| q.x).fold(f32::MAX, f32::min);
            let h = cw.iter().map(|q| q.y).fold(f32::MIN, f32::max) - cw.iter().map(|q| q.y).fold(f32::MAX, f32::min);
            assert!((w - 3.88).abs() < 0.02 && (h - 3.88).abs() < 0.05, "{w} x {h}");
            let tip = o + rot * Vec3::Z * NAC_L;
            println!("engine {e}: axis {:.2} m up at the lip, plug tip at d {:.2}", o.y + YG, tip.z + ZN);
            // The cowl (but for the pylon) stays below the wing's lower skin.
            let x = ENG[e][0];
            for k in 0..=60 {
                let s = COWL[0][0] + (S_EXIT - COWL[0][0]) * k as f32 / 60.0;
                let top = o + rot * cowl(s, 0.0);
                if let Some(wl) = wing_lower_y(x, top.z) {
                    assert!(top.y < wl - 0.15, "engine {e}: the cowl at {s:.2} m runs into the wing ({:.2} under {:.2})", top.y + YG, wl + YG);
                }
            }
        }
    }

    /// The contrails' emitter (`super::exhaust`) is the middle of the core
    /// nozzle's exit as drawn, toe-in and pitch included.
    #[test]
    fn exhaust_is_the_drawn_core_nozzle() {
        let m = build();
        let pose = posed(&m, 0.0, 0.0);
        for (e, names) in NACELLE_NAMES.iter().enumerate() {
            let (o, rot) = frame(e);
            let ax = rot * Vec3::Z;
            // (the exhaust-metal vertices on the nozzle's rim: not the pylon's fairing over it)
            let i = m.pieces.iter().position(|p| p.name == names[1]).unwrap();
            let ring: Vec<Vec3> = m.pieces[i].mesh.v.iter()
                .filter(|v| v.mat[0] == mat::EXHAUST)
                .map(|v| pose[i].transform_point3(Vec3::from(v.pos)))
                .filter(|q| {
                    let r = *q - o;
                    let along = r.dot(ax);
                    (along - CORE_EXIT).abs() < 0.004 && ((r - ax * along).length() - CORE_R).abs() < 0.04
                })
                .collect();
            assert!(ring.len() >= 16, "engine {e}: {} vertices on the core nozzle's rim", ring.len());
            let c = ring.iter().copied().sum::<Vec3>() / ring.len() as f32;
            let x = super::super::exhaust(e);
            println!("engine {e}: core nozzle rim centre {c:.3}, emitter {x:.3}");
            assert!((c - x).length() < 0.02, "engine {e}: {c} vs {x}");
        }
    }

    /// The fans turn about their axes (Role::Prop, `Input::Prop`), all
    /// four the same way; the reversers (inboard only) run straight aft.
    #[test]
    fn fans_turn_and_reversers_run_aft() {
        let m = build();
        let p0 = posed(&m, 0.0, 0.0);
        let p1 = posed(&m, 1.0, 0.5);
        for names in FAN_NAMES {
            for n in names {
                let i = m.pieces.iter().position(|p| p.name == n).unwrap();
                assert_eq!(m.pieces[i].role, Role::Prop);
                assert!(m.pieces[i].anim.uses(Input::Prop));
                // turning: the blades move, the hub stays on the axis
                let (a, b) = (verts(&m, &p0, n), verts(&m, &p1, n));
                let moved = a.iter().zip(&b).map(|(x, y)| (*x - *y).length()).fold(0.0f32, f32::max);
                let c0 = a.iter().fold(Vec3::ZERO, |s, q| s + *q) / a.len() as f32;
                let c1 = b.iter().fold(Vec3::ZERO, |s, q| s + *q) / b.len() as f32;
                assert!(moved > 0.5 && (c0 - c1).length() < 0.02, "{n}: moved {moved}, centre {c0} -> {c1}");
            }
            // both sides turn the same way: seen from behind, a blade tip at the top goes the same direction on each
            let tip_dx = |n: &str| {
                let (a, b) = (verts(&m, &p0, n), verts(&m, &posed(&m, 0.0, 0.05), n));
                let k = (0..a.len()).max_by(|&i, &j| a[i].y.partial_cmp(&a[j].y).unwrap()).unwrap();
                b[k].x - a[k].x
            };
            assert!(tip_dx(names[0]) * tip_dx(names[1]) > 0.0);
        }
        for n in ["left inboard reverser", "right inboard reverser"] {
            let (a, b) = (verts(&m, &p0, n), verts(&m, &p1, n));
            let d = b[0] - a[0];
            println!("{n}: {d:.3}");
            assert!(d.z > REV_TRAVEL * 0.98 && d.x.abs() < 0.03 && d.y.abs() < 0.03);
        }
    }
}
