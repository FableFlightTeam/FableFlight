//! The small-airfield aircraft, built here from their dimensions, each with
//! a near model and a light far one (a few lofted stations, boxes for the
//! wings): a high-winged four-seater after the Cessna 172S, a low-winged
//! one after the Robin DR400 (its cranked Jodel wing), an agricultural
//! single after the Piper PA-25 Pawnee (hopper ahead of the cockpit, a
//! spray boom under the trailing edge, tailwheel; it is a glider tug too),
//! a jump ship after the Cessna 208 Caravan (three-bladed, with its cargo
//! pod), and a 15 m single-seat sailplane after the common modern types
//! (T-tail, monowheel). Then their propellers, a ram-air parachute canopy
//! with its lines (and one bundled on the ground), a winch truck and a unit
//! length of cable. The full aircraft of the game (aircraft/c172,
//! aircraft/dr400) stand in for the first two close up (game/airlife.rs).
//!
//! Dimensions from the makers' published figures, rounded: C172S length
//! 8.28 m, span 11.0 m, height 2.72 m, propeller 1.91 m; DR400/180 length
//! 6.96 m, span 8.72 m (the outer panels at 14 degrees), height 2.23 m;
//! PA-25-235 length 7.53 m, span 11.02 m, height 2.19 m; Cessna 208 length
//! 11.46 m, span 15.88 m, height 4.32 m, propeller 2.69 m; sailplane span
//! 15 m, length 6.5 m. Shapes between the figures are by eye.
//!
//! Body frame as the other instanced solids: x right, y up, -z forward; the
//! aircraft's origin where its main wheels touch the ground (in the level
//! attitude; the tailwheel and the glider's tail stand off the ground until
//! the attitude on the ground is applied). Materials are inst.wgsl's
//! vehicle ones (colour alpha 0 paint, the instance tint; 0.5 glass; 1 as
//! coloured).

use crate::boats::models::Mb;
use crate::render::MeshVertex;
use glam::Vec3;
use std::f32::consts::TAU;

pub type MeshData = (Vec<MeshVertex>, Vec<u32>);

const PAINT: f32 = 0.0;
const GLASS: f32 = 0.5;
const TRIM: f32 = 1.0;

/// Mesh ids among the airfield life's meshes; the far versions of the
/// first `N_FAR` at `FAR +`.
// (The aircraft are drawn by `fly::Ty::index`, in this order; the names are for the tests.)
#[cfg_attr(not(test), allow(dead_code))]
pub const HIGH: u32 = 0;
#[cfg_attr(not(test), allow(dead_code))]
pub const LOW: u32 = 1;
#[allow(dead_code)]
pub const AG: u32 = 2;
#[cfg_attr(not(test), allow(dead_code))]
pub const JUMP: u32 = 3;
#[cfg_attr(not(test), allow(dead_code))]
pub const GLIDER: u32 = 4;
pub const CANOPY: u32 = 5;
pub const PROP2: u32 = 6;
pub const PROP3: u32 = 7;
pub const CABLE: u32 = 8;
pub const WINCH: u32 = 9;
pub const BUNDLE: u32 = 10;
pub const N_NEAR: u32 = 11;
pub const N_FAR: u32 = 6;
pub const FAR: u32 = N_NEAR;
pub const N_MESHES: u32 = N_NEAR + N_FAR;

/// Where each type's propeller hub is (body frame), and the propeller's
/// radius over the 1 m blades of `PROP2`/`PROP3`.
pub const HUB: [[f32; 4]; 4] = [[0.0, 1.25, -2.42, 0.955], [0.0, 1.13, -2.32, 0.915], [0.0, 1.5, -2.55, 1.0], [0.0, 1.78, -3.55, 1.345]];
/// Wing tips (x, y, z) for the navigation lights, and the fin's top, per type (glider last).
pub const TIPS: [[f32; 3]; 5] = [[5.5, 2.36, -0.4], [4.36, 1.45, -0.6], [5.5, 1.5, -0.5], [7.94, 3.05, -0.3], [7.5, 1.3, -0.2]];
pub const FIN_TOP: [[f32; 3]; 5] = [[0.0, 2.72, 5.6], [0.0, 2.23, 4.5], [0.0, 2.65, 5.0], [0.0, 4.32, 7.8], [0.0, 2.0, 4.6]];
/// The canopy's harness point is the origin; the jumper hangs from it.
/// The tailwheel types' attitude on the ground (rad, nose up).
pub const AG_TAIL_DOWN: f32 = 0.19;
pub const GLIDER_TAIL_DOWN: f32 = 0.05;

fn c(rgb: [f32; 3], m: f32) -> [f32; 4] {
    [rgb[0], rgb[1], rgb[2], m]
}
const WHITE: [f32; 3] = [0.8, 0.8, 0.78];
const DARK: [f32; 3] = [0.03, 0.03, 0.035];
const GREY: [f32; 3] = [0.25, 0.26, 0.27];
const METAL: [f32; 3] = [0.45, 0.46, 0.47];
const TYRE: [f32; 3] = [0.02, 0.02, 0.02];

/// A lofted body along z: stations (z, centre height, half width, half height), `n` points round.
fn body(m: &mut Mb, st: &[(f32, f32, f32, f32)], n: usize, bands: &[(usize, usize, [f32; 4])]) {
    let rows: Vec<Vec<Vec3>> = st
        .iter()
        .map(|&(z, y, w, h)| {
            (0..=n)
                .map(|k| {
                    let a = k as f32 / n as f32 * TAU;
                    // (A rounded box rather than an ellipse: squarer cabins.)
                    let (s, co) = a.sin_cos();
                    let sq = |v: f32| v.signum() * v.abs().powf(0.75);
                    Vec3::new(sq(co) * w, y + sq(s) * h, z)
                })
                .collect()
        })
        .collect();
    m.grid(&rows, bands, true);
}

/// One colour all round.
fn body1(m: &mut Mb, st: &[(f32, f32, f32, f32)], n: usize, col: [f32; 4]) {
    body(m, st, n, &[(0, n, col)]);
}

/// A wing or tail panel from the root's leading edge (chord along +z) to
/// the tip's, `t` thick (share of the chord), the thickness along `up`.
fn panel(m: &mut Mb, root: Vec3, rc: f32, tip: Vec3, tc: f32, t: f32, up: Vec3, col: [f32; 4]) {
    let sect = |le: Vec3, ch: f32| -> Vec<Vec3> {
        let p = |f: f32, s: f32| le + Vec3::Z * ch * f + up * (s * ch * t);
        vec![p(1.0, 0.0), p(0.62, 0.32), p(0.3, 0.5), p(0.08, 0.38), p(0.0, 0.0), p(0.08, -0.22), p(0.3, -0.3), p(0.62, -0.2), p(1.0, 0.0)]
    };
    let (a, b) = (sect(root, rc), sect(tip, tc));
    m.grid(&[a.clone(), b.clone()], &[(0, 8, col)], (tip - root).cross(Vec3::Z).dot(up) > 0.0);
    m.poly(&b[..8], col);
    m.poly(&a[..8], col);
}

/// A wheel turning about x.
fn wheel(m: &mut Mb, at: Vec3, r: f32, w: f32, n: usize) {
    let ring = |x: f32, rr: f32| -> Vec<Vec3> { (0..=n).map(|k| { let a = k as f32 / n as f32 * TAU; at + Vec3::new(x, a.cos() * rr, a.sin() * rr) }).collect() };
    m.grid(&[ring(-w * 0.5, r * 0.8), ring(-w * 0.5, r), ring(w * 0.5, r), ring(w * 0.5, r * 0.8)], &[(0, n, c(TYRE, TRIM))], false);
    for s in [-1.0f32, 1.0] {
        let hub: Vec<Vec3> = ring(s * w * 0.5, r * 0.8)[..n].to_vec();
        m.poly(&hub, c(METAL, TRIM));
    }
}

/// A wheel fairing (spat) round a wheel.
fn spat(m: &mut Mb, at: Vec3, r: f32, w: f32, col: [f32; 4]) {
    let y = at.y + r * 0.1;
    body1(m, &[(at.z - r * 1.5, y, 0.02, 0.02), (at.z - r * 1.2, y, w * 0.5, r * 0.6), (at.z - r * 0.3, y, w * 0.62, r * 0.95), (at.z + r * 0.8, y + r * 0.1, w * 0.5, r * 0.8), (at.z + r * 1.9, y + r * 0.3, 0.02, 0.06)], 8, col);
}

/// A strut or leg between two points.
fn strut(m: &mut Mb, a: Vec3, b: Vec3, w: f32, h: f32, col: [f32; 4]) {
    m.beam(a, b, w, h, col);
}

/// Window panes on both sides of a cabin: (z0, z1, y0, y1) at half width `x`.
fn side_windows(m: &mut Mb, x: f32, panes: &[(f32, f32, f32, f32)]) {
    for &(z0, z1, y0, y1) in panes {
        for s in [-1.0f32, 1.0] {
            let xx = s * x;
            m.poly(&[Vec3::new(xx, y0, z0), Vec3::new(xx, y0, z1), Vec3::new(xx * 0.95, y1, z1 - 0.05), Vec3::new(xx * 0.95, y1, z0 + 0.1)], c(DARK, GLASS));
        }
    }
}

// ------------------------------------------------------------- aircraft

/// After the Cessna 172S: high strut-braced wing, fixed tricycle gear in spats.
fn high(far: bool) -> MeshData {
    let mut m = Mb::default();
    let n = if far { 6 } else { 14 };
    let fus = [(-2.55, 1.25, 0.02, 0.02), (-2.42, 1.25, 0.16, 0.16), (-2.3, 1.24, 0.42, 0.38), (-1.9, 1.3, 0.52, 0.5), (-1.35, 1.42, 0.56, 0.62), (-0.7, 1.55, 0.56, 0.66), (0.5, 1.57, 0.56, 0.62), (1.4, 1.53, 0.46, 0.5), (2.6, 1.5, 0.3, 0.33), (4.0, 1.52, 0.17, 0.22), (5.4, 1.56, 0.08, 0.14), (5.7, 1.57, 0.02, 0.04)];
    let fus: Vec<_> = if far { [0, 2, 4, 6, 8, 11].iter().map(|&i| fus[i]).collect() } else { fus.to_vec() };
    // (A stripe down each side: the rows round at the waterline.)
    let k = n / 4;
    let stripe = c([0.05, 0.12, 0.38], TRIM);
    if far {
        body1(&mut m, &fus, n, c(WHITE, PAINT));
    } else {
        body(&mut m, &fus, n, &[(0, 1, stripe), (1, 2 * k - 1, c(WHITE, PAINT)), (2 * k - 1, 2 * k + 1, stripe), (2 * k + 1, n - 1, c(WHITE, PAINT)), (n - 1, n, stripe)]);
    }
    let paint = c(WHITE, PAINT);
    let wy = 2.2;
    for s in [-1.0f32, 1.0] {
        // Wing: constant chord to 2.5 m, tapered outboard; 1.7 degrees of dihedral.
        let tip_y = wy + 5.3 * 0.03;
        if far {
            m.cuboid(Vec3::new(if s > 0.0 { 0.0 } else { -5.5 }, wy - 0.06, -0.8), Vec3::new(if s > 0.0 { 5.5 } else { 0.0 }, wy + 0.1, 0.65), paint);
        } else {
            panel(&mut m, Vec3::new(s * 0.2, wy, -0.85), 1.63, Vec3::new(s * 2.5, wy + 0.07, -0.85), 1.63, 0.13, Vec3::Y, paint);
            panel(&mut m, Vec3::new(s * 2.5, wy + 0.07, -0.85), 1.63, Vec3::new(s * 5.5, tip_y, -0.62), 1.12, 0.12, Vec3::Y, paint);
            strut(&mut m, Vec3::new(s * 0.55, 1.0, -0.15), Vec3::new(s * 2.55, wy - 0.05, -0.35), 0.1, 0.035, paint);
        }
        // Main gear: spring-steel legs, wheels in spats.
        if far {
            m.cuboid(Vec3::new(s * 1.2 - 0.08, 0.0, -0.25), Vec3::new(s * 1.2 + 0.08, 0.6, 0.25), c(WHITE, PAINT));
        } else {
            strut(&mut m, Vec3::new(s * 0.45, 0.95, 0.0), Vec3::new(s * 1.2, 0.3, 0.0), 0.12, 0.04, c(GREY, TRIM));
            wheel(&mut m, Vec3::new(s * 1.25, 0.3, 0.0), 0.3, 0.15, 10);
            spat(&mut m, Vec3::new(s * 1.25, 0.3, 0.0), 0.3, 0.26, paint);
        }
    }
    if !far {
        strut(&mut m, Vec3::new(0.0, 1.0, -1.7), Vec3::new(0.0, 0.25, -1.68), 0.08, 0.08, c(METAL, TRIM));
        wheel(&mut m, Vec3::new(0.0, 0.25, -1.68), 0.25, 0.13, 10);
        spat(&mut m, Vec3::new(0.0, 0.25, -1.68), 0.25, 0.22, paint);
        // Windscreen, side and rear windows.
        m.poly(&[Vec3::new(-0.48, 1.88, -1.32), Vec3::new(0.48, 1.88, -1.32), Vec3::new(0.52, 2.17, -0.8), Vec3::new(-0.52, 2.17, -0.8)], c(DARK, GLASS));
        side_windows(&mut m, 0.565, &[(-1.15, -0.2, 1.62, 2.1), (-0.12, 0.75, 1.62, 2.08), (0.85, 1.5, 1.66, 2.02)]);
        // Tail: tailplane, fin with its dorsal strake.
        for s in [-1.0f32, 1.0] {
            panel(&mut m, Vec3::new(s * 0.1, 1.6, 4.45), 1.05, Vec3::new(s * 1.72, 1.62, 4.75), 0.72, 0.09, Vec3::Y, paint);
        }
        panel(&mut m, Vec3::new(0.0, 1.66, 4.25), 1.45, Vec3::new(0.0, 2.72, 5.15), 0.75, 0.1, Vec3::X, paint);
        panel(&mut m, Vec3::new(0.0, 1.72, 2.6), 1.8, Vec3::new(0.0, 1.9, 4.2), 0.4, 0.06, Vec3::X, paint);
    } else {
        m.cuboid(Vec3::new(-1.7, 1.56, 4.5), Vec3::new(1.7, 1.66, 5.5), paint);
        m.cuboid(Vec3::new(-0.05, 1.6, 4.4), Vec3::new(0.05, 2.72, 5.6), paint);
        m.poly(&[Vec3::new(-0.48, 1.88, -1.32), Vec3::new(0.48, 1.88, -1.32), Vec3::new(0.52, 2.17, -0.8), Vec3::new(-0.52, 2.17, -0.8)], c(DARK, GLASS));
    }
    m.finish()
}

/// After the Robin DR400: low wing with its cranked outer panels, a
/// sliding bubble canopy, tricycle gear in spats.
fn low(far: bool) -> MeshData {
    let mut m = Mb::default();
    let n = if far { 6 } else { 14 };
    let fus = [(-2.42, 1.13, 0.02, 0.02), (-2.32, 1.13, 0.15, 0.15), (-2.2, 1.12, 0.4, 0.35), (-1.8, 1.15, 0.5, 0.45), (-1.25, 1.2, 0.56, 0.5), (-0.4, 1.22, 0.58, 0.48), (0.6, 1.22, 0.55, 0.46), (1.6, 1.28, 0.4, 0.36), (3.0, 1.38, 0.22, 0.26), (4.4, 1.46, 0.08, 0.16), (4.7, 1.48, 0.02, 0.04)];
    let fus: Vec<_> = if far { [0, 2, 4, 6, 8, 10].iter().map(|&i| fus[i]).collect() } else { fus.to_vec() };
    let k = n / 4;
    let paint = c(WHITE, PAINT);
    let trim = c([0.42, 0.04, 0.03], TRIM);
    if far {
        body1(&mut m, &fus, n, paint);
    } else {
        body(&mut m, &fus, n, &[(0, 1, trim), (1, 2 * k - 1, paint), (2 * k - 1, 2 * k + 1, trim), (2 * k + 1, n - 1, paint), (n - 1, n, trim)]);
    }
    // The bubble canopy.
    let glass = c(DARK, GLASS);
    let can = [(-1.2, 1.6, 0.05, 0.03), (-0.95, 1.6, 0.42, 0.28), (-0.4, 1.58, 0.55, 0.45), (0.4, 1.58, 0.52, 0.42), (0.9, 1.56, 0.38, 0.28), (1.2, 1.55, 0.05, 0.05)];
    if far {
        body1(&mut m, &[can[0], can[2], can[3], can[5]], 6, glass);
    } else {
        body1(&mut m, &can, 12, glass);
    }
    let wy = 0.82;
    for s in [-1.0f32, 1.0] {
        let tip = Vec3::new(s * 4.36, wy + 2.36 * 14f32.to_radians().tan(), -1.08);
        if far {
            m.cuboid(Vec3::new(if s > 0.0 { 0.0 } else { -2.0 }, wy - 0.08, -1.3), Vec3::new(if s > 0.0 { 2.0 } else { 0.0 }, wy + 0.1, 0.4), paint);
            m.beam(Vec3::new(s * 2.0, wy, -0.5), tip + Vec3::new(0.0, 0.0, 0.55), 0.18, 1.3, paint);
        } else {
            panel(&mut m, Vec3::new(s * 0.3, wy, -1.3), 1.71, Vec3::new(s * 2.0, wy, -1.3), 1.71, 0.14, Vec3::Y, paint);
            panel(&mut m, Vec3::new(s * 2.0, wy, -1.3), 1.71, tip, 1.15, 0.12, Vec3::Y, paint);
            // Main gear under the wing's crank.
            strut(&mut m, Vec3::new(s * 1.35, wy - 0.05, -0.05), Vec3::new(s * 1.35, 0.28, 0.0), 0.07, 0.12, c(GREY, TRIM));
            wheel(&mut m, Vec3::new(s * 1.35, 0.28, 0.0), 0.28, 0.14, 10);
            spat(&mut m, Vec3::new(s * 1.35, 0.28, 0.0), 0.28, 0.24, paint);
        }
    }
    if !far {
        strut(&mut m, Vec3::new(0.0, 0.9, -1.75), Vec3::new(0.0, 0.22, -1.72), 0.07, 0.07, c(METAL, TRIM));
        wheel(&mut m, Vec3::new(0.0, 0.22, -1.72), 0.22, 0.12, 10);
        spat(&mut m, Vec3::new(0.0, 0.22, -1.72), 0.22, 0.2, paint);
        // The all-moving tailplane, the swept fin.
        for s in [-1.0f32, 1.0] {
            panel(&mut m, Vec3::new(s * 0.1, 1.42, 3.75), 0.85, Vec3::new(s * 1.6, 1.42, 3.9), 0.7, 0.09, Vec3::Y, paint);
        }
        panel(&mut m, Vec3::new(0.0, 1.55, 3.3), 1.25, Vec3::new(0.0, 2.23, 4.2), 0.6, 0.1, Vec3::X, paint);
    } else {
        m.cuboid(Vec3::new(-1.6, 1.38, 3.75), Vec3::new(1.6, 1.46, 4.6), paint);
        m.cuboid(Vec3::new(-0.05, 1.45, 3.5), Vec3::new(0.05, 2.23, 4.6), paint);
    }
    m.finish()
}

/// After the Piper PA-25 Pawnee: low wing, the hopper ahead of a high
/// cockpit, tailwheel, the spray boom under the trailing edge.
fn ag(far: bool) -> MeshData {
    let mut m = Mb::default();
    let n = if far { 6 } else { 14 };
    let paint = c(WHITE, PAINT);
    let fus = [(-2.62, 1.5, 0.02, 0.02), (-2.52, 1.5, 0.16, 0.16), (-2.38, 1.48, 0.44, 0.42), (-1.85, 1.45, 0.5, 0.5), (-1.2, 1.45, 0.55, 0.56), (-0.4, 1.5, 0.52, 0.6), (0.5, 1.5, 0.48, 0.55), (1.5, 1.5, 0.36, 0.42), (3.0, 1.5, 0.22, 0.28), (4.5, 1.52, 0.1, 0.18), (5.0, 1.52, 0.03, 0.05)];
    let fus: Vec<_> = if far { [0, 2, 4, 6, 8, 10].iter().map(|&i| fus[i]).collect() } else { fus.to_vec() };
    body1(&mut m, &fus, n, paint);
    // Hopper lid and the cockpit's greenhouse.
    let glass = c(DARK, GLASS);
    if far {
        m.cuboid(Vec3::new(-0.45, 1.9, -1.4), Vec3::new(0.45, 2.1, -0.5), paint);
        m.cuboid(Vec3::new(-0.4, 1.9, -0.4), Vec3::new(0.4, 2.35, 0.6), glass);
    } else {
        m.block(Vec3::new(-0.46, 1.9, -1.45), Vec3::new(0.46, 2.12, -0.45), 0.08, 0.08, paint);
        body1(&mut m, &[(-0.5, 1.95, 0.05, 0.05), (-0.3, 1.97, 0.4, 0.3), (0.3, 1.98, 0.42, 0.4), (0.8, 1.95, 0.3, 0.3), (1.2, 1.9, 0.05, 0.05)], 10, glass);
    }
    let wy = 0.95;
    for s in [-1.0f32, 1.0] {
        let tip = Vec3::new(s * 5.5, wy + 5.0 * 7f32.to_radians().tan(), -1.15);
        if far {
            m.beam(Vec3::new(0.0, wy, -0.4), tip + Vec3::new(0.0, 0.0, 0.75), 0.15, 1.5, paint);
        } else {
            panel(&mut m, Vec3::new(s * 0.4, wy, -1.15), 1.56, tip, 1.56, 0.13, Vec3::Y, paint);
            // Main gear legs, and the boom with its nozzles.
            strut(&mut m, Vec3::new(s * 0.4, 1.0, -0.3), Vec3::new(s * 1.0, 0.3, -0.05), 0.08, 0.08, c(GREY, TRIM));
            strut(&mut m, Vec3::new(s * 0.4, 1.0, 0.4), Vec3::new(s * 1.0, 0.3, -0.05), 0.06, 0.06, c(GREY, TRIM));
            wheel(&mut m, Vec3::new(s * 1.05, 0.3, 0.0), 0.3, 0.17, 10);
            m.beam(Vec3::new(s * 0.3, wy - 0.22, 0.5), Vec3::new(s * 5.0, wy - 0.22 + 4.6 * 0.12, 0.5), 0.05, 0.05, c(METAL, TRIM));
            // (Wires from the fin to the tailplane, a strut under it.)
            strut(&mut m, Vec3::new(0.0, 2.5, 4.6), Vec3::new(s * 1.2, 1.6, 4.6), 0.015, 0.015, c(METAL, TRIM));
        }
    }
    if !far {
        // Tailwheel (on the ground at 11 degrees tail-down).
        strut(&mut m, Vec3::new(0.0, 1.3, 4.6), Vec3::new(0.0, 1.05, 4.8), 0.05, 0.05, c(METAL, TRIM));
        wheel(&mut m, Vec3::new(0.0, 0.98, 4.85), 0.1, 0.06, 8);
        for s in [-1.0f32, 1.0] {
            panel(&mut m, Vec3::new(s * 0.1, 1.55, 4.2), 1.0, Vec3::new(s * 1.6, 1.55, 4.3), 0.85, 0.09, Vec3::Y, paint);
        }
        panel(&mut m, Vec3::new(0.0, 1.62, 3.8), 1.3, Vec3::new(0.0, 2.65, 4.45), 0.7, 0.1, Vec3::X, paint);
        // Exhaust stack, the wire cutter ahead of the windscreen.
        m.beam(Vec3::new(0.0, 2.0, -0.45), Vec3::new(0.0, 2.45, -0.3), 0.04, 0.04, c(METAL, TRIM));
    } else {
        m.cuboid(Vec3::new(-1.6, 1.5, 4.2), Vec3::new(1.6, 1.6, 5.1), paint);
        m.cuboid(Vec3::new(-0.05, 1.55, 3.9), Vec3::new(0.05, 2.65, 5.0), paint);
    }
    m.finish()
}

/// After the Cessna 208 Caravan: a big high-winged single turboprop with
/// its cargo pod, tricycle gear.
fn jump(far: bool) -> MeshData {
    let mut m = Mb::default();
    let n = if far { 6 } else { 14 };
    let paint = c(WHITE, PAINT);
    let fus = [(-3.7, 1.78, 0.02, 0.02), (-3.55, 1.78, 0.2, 0.2), (-3.4, 1.76, 0.42, 0.4), (-2.6, 1.82, 0.55, 0.55), (-1.6, 2.0, 0.8, 0.75), (-0.5, 2.05, 0.82, 0.8), (2.5, 2.05, 0.82, 0.78), (3.8, 2.15, 0.6, 0.6), (5.5, 2.4, 0.32, 0.4), (7.4, 2.65, 0.12, 0.2), (7.75, 2.7, 0.03, 0.05)];
    let fus: Vec<_> = if far { [0, 2, 4, 6, 8, 10].iter().map(|&i| fus[i]).collect() } else { fus.to_vec() };
    let k = n / 4;
    let stripe = c([0.5, 0.1, 0.02], TRIM);
    if far {
        body1(&mut m, &fus, n, paint);
    } else {
        body(&mut m, &fus, n, &[(0, 1, stripe), (1, 2 * k - 1, paint), (2 * k - 1, 2 * k + 1, stripe), (2 * k + 1, n - 1, paint), (n - 1, n, stripe)]);
        // The cargo pod.
        body1(&mut m, &[(-2.2, 1.18, 0.05, 0.05), (-1.8, 1.15, 0.5, 0.18), (2.5, 1.18, 0.52, 0.2), (3.6, 1.35, 0.3, 0.12), (3.9, 1.4, 0.05, 0.04)], 10, paint);
        m.poly(&[Vec3::new(-0.62, 2.55, -2.35), Vec3::new(0.62, 2.55, -2.35), Vec3::new(0.66, 2.86, -1.75), Vec3::new(-0.66, 2.86, -1.75)], c(DARK, GLASS));
        side_windows(&mut m, 0.815, &[(-2.2, -1.6, 2.2, 2.65), (-1.1, -0.6, 2.25, 2.6), (-0.3, 0.2, 2.25, 2.6), (0.5, 1.0, 2.25, 2.6), (1.3, 1.8, 2.25, 2.6)]);
    }
    let wy = 2.88;
    for s in [-1.0f32, 1.0] {
        if far {
            m.cuboid(Vec3::new(if s > 0.0 { 0.0 } else { -7.94 }, wy - 0.08, -1.7), Vec3::new(if s > 0.0 { 7.94 } else { 0.0 }, wy + 0.14, 0.4), paint);
        } else {
            panel(&mut m, Vec3::new(s * 0.3, wy, -1.75), 2.1, Vec3::new(s * 3.5, wy + 0.06, -1.75), 2.1, 0.15, Vec3::Y, paint);
            panel(&mut m, Vec3::new(s * 3.5, wy + 0.06, -1.75), 2.1, Vec3::new(s * 7.94, wy + 0.17, -1.4), 1.3, 0.12, Vec3::Y, paint);
            strut(&mut m, Vec3::new(s * 0.75, 1.55, -0.9), Vec3::new(s * 3.4, wy - 0.06, -1.15), 0.14, 0.05, paint);
            strut(&mut m, Vec3::new(s * 0.6, 1.4, -0.2), Vec3::new(s * 1.8, 0.4, -0.05), 0.15, 0.05, c(GREY, TRIM));
            wheel(&mut m, Vec3::new(s * 1.82, 0.4, 0.0), 0.4, 0.2, 12);
        }
    }
    if !far {
        strut(&mut m, Vec3::new(0.0, 1.3, -2.9), Vec3::new(0.0, 0.35, -2.85), 0.1, 0.1, c(METAL, TRIM));
        wheel(&mut m, Vec3::new(0.0, 0.35, -2.85), 0.35, 0.16, 10);
        for s in [-1.0f32, 1.0] {
            panel(&mut m, Vec3::new(s * 0.1, 2.55, 6.0), 1.5, Vec3::new(s * 3.1, 2.6, 6.5), 0.95, 0.1, Vec3::Y, paint);
        }
        panel(&mut m, Vec3::new(0.0, 2.7, 5.3), 2.2, Vec3::new(0.0, 4.32, 6.9), 1.05, 0.11, Vec3::X, paint);
        // The exhaust stacks.
        for s in [-1.0f32, 1.0] {
            m.beam(Vec3::new(s * 0.45, 1.9, -2.75), Vec3::new(s * 0.62, 1.95, -2.55), 0.12, 0.12, c(DARK, TRIM));
        }
    } else {
        m.cuboid(Vec3::new(-3.1, 2.55, 6.0), Vec3::new(3.1, 2.65, 7.4), paint);
        m.cuboid(Vec3::new(-0.06, 2.6, 5.4), Vec3::new(0.06, 4.32, 7.8), paint);
    }
    m.finish()
}

/// A 15 m single-seat sailplane: slender pod and boom, long canopy,
/// shoulder wing, T-tail, a monowheel under the cockpit.
fn glider(far: bool) -> MeshData {
    let mut m = Mb::default();
    let n = if far { 6 } else { 14 };
    let paint = c(WHITE, PAINT);
    let fus = [(-2.15, 0.62, 0.02, 0.02), (-1.95, 0.61, 0.18, 0.18), (-1.4, 0.6, 0.3, 0.33), (-0.5, 0.62, 0.31, 0.38), (0.4, 0.68, 0.27, 0.34), (1.3, 0.74, 0.14, 0.18), (2.8, 0.8, 0.08, 0.11), (4.3, 0.86, 0.06, 0.09), (4.65, 0.88, 0.02, 0.03)];
    let fus: Vec<_> = if far { [0, 2, 4, 6, 8].iter().map(|&i| fus[i]).collect() } else { fus.to_vec() };
    body1(&mut m, &fus, n, paint);
    let glass = c([0.05, 0.06, 0.07], GLASS);
    let can = [(-1.82, 0.84, 0.05, 0.02), (-1.5, 0.86, 0.24, 0.12), (-0.9, 0.9, 0.28, 0.2), (-0.35, 0.92, 0.24, 0.16), (0.0, 0.92, 0.05, 0.04)];
    body1(&mut m, if far { &can[..] } else { &can[..] }, if far { 6 } else { 10 }, glass);
    let wy = 0.9;
    for s in [-1.0f32, 1.0] {
        let d = 3f32.to_radians().tan();
        if far {
            m.beam(Vec3::new(0.0, wy, -0.1), Vec3::new(s * 7.5, wy + 7.5 * d, 0.0), 0.75, 0.08, paint);
        } else {
            panel(&mut m, Vec3::new(s * 0.25, wy, -0.42), 0.92, Vec3::new(s * 4.2, wy + 4.0 * d, -0.36), 0.72, 0.14, Vec3::Y, paint);
            panel(&mut m, Vec3::new(s * 4.2, wy + 4.0 * d, -0.36), 0.72, Vec3::new(s * 7.4, wy + 7.2 * d, -0.22), 0.38, 0.12, Vec3::Y, paint);
            // Winglets.
            panel(&mut m, Vec3::new(s * 7.4, wy + 7.2 * d, -0.22), 0.38, Vec3::new(s * 7.5, wy + 7.2 * d + 0.42, -0.05), 0.18, 0.08, Vec3::X, paint);
        }
    }
    if !far {
        wheel(&mut m, Vec3::new(0.0, 0.17, 0.0), 0.17, 0.1, 10);
        // T-tail.
        panel(&mut m, Vec3::new(0.0, 0.92, 3.7), 0.95, Vec3::new(0.0, 1.95, 4.25), 0.6, 0.11, Vec3::X, paint);
        for s in [-1.0f32, 1.0] {
            panel(&mut m, Vec3::new(s * 0.04, 1.95, 4.22), 0.58, Vec3::new(s * 1.4, 1.96, 4.38), 0.36, 0.09, Vec3::Y, paint);
        }
        // (Red tips on the wings and the tailplane, as gliding clubs paint them for visibility.)
        for s in [-1.0f32, 1.0] {
            m.cuboid(Vec3::new(s * 7.0 - 0.3, wy + 0.35, -0.24), Vec3::new(s * 7.0 + 0.3, wy + 0.4, 0.12), c([0.6, 0.03, 0.02], TRIM));
        }
    } else {
        m.cuboid(Vec3::new(-0.05, 0.9, 3.8), Vec3::new(0.05, 1.95, 4.7), paint);
        m.cuboid(Vec3::new(-1.4, 1.92, 4.2), Vec3::new(1.4, 1.98, 4.75), paint);
    }
    m.finish()
}

/// A two- or three-bladed propeller, blades 1 m from the hub (scaled to
/// the type's radius), turning about z; black with yellow tips.
fn prop(blades: usize) -> MeshData {
    let mut m = Mb::default();
    for k in 0..blades {
        let a = k as f32 / blades as f32 * TAU;
        let d = Vec3::new(a.cos(), a.sin(), 0.0);
        let side = Vec3::new(-a.sin(), a.cos(), 0.0);
        let blade = |m: &mut Mb, r0: f32, r1: f32, w0: f32, w1: f32, col: [f32; 4]| {
            // (Twisted: the root broad and coarse, the tip fine.)
            let q = |r: f32, w: f32, tw: f32| [d * r + side * (w * 0.5 * tw.cos()) + Vec3::Z * (w * 0.5 * tw.sin()), d * r - side * (w * 0.5 * tw.cos()) - Vec3::Z * (w * 0.5 * tw.sin())];
            let (a0, b0) = (q(r0, w0, 0.6 + 0.3 * (1.0 - r0)), q(r1, w1, 0.6 + 0.3 * (1.0 - r1)));
            m.poly(&[a0[0], a0[1], b0[1], b0[0]], col);
        };
        blade(&mut m, 0.08, 0.86, 0.13, 0.1, c(DARK, TRIM));
        blade(&mut m, 0.86, 1.0, 0.1, 0.07, c([0.7, 0.55, 0.02], TRIM));
    }
    m.finish()
}

/// A ram-air canopy, 7 cells, 7.5 m across and 2.8 m deep, arched, with
/// its lines down to the harness at the origin (the jumper is drawn as one
/// of the people). Alternate cells take the instance's colour.
fn canopy(far: bool) -> MeshData {
    let mut m = Mb::default();
    let cells = if far { 1 } else { 7 };
    let span = 7.5f32;
    let rad = 7.0f32;
    let arc = |x: f32| -> (f32, f32) {
        // (Across the arch: height drop and the cell's outward tilt.)
        let a = (x / rad).asin();
        (rad * (1.0 - a.cos()), a)
    };
    let base_y = 4.6;
    let sect = |x: f32| -> Vec<Vec3> {
        let (dy, _) = arc(x);
        let le = Vec3::new(x, base_y - dy, -1.25);
        let ch = 2.8;
        let t = 0.17;
        let p = |f: f32, s: f32| le + Vec3::Z * ch * f + Vec3::Y * (s * ch * t) - Vec3::Y * (f * 0.25);
        vec![p(1.0, 0.0), p(0.6, 0.28), p(0.25, 0.48), p(0.04, 0.4), p(0.0, 0.1), p(0.02, -0.2), p(0.3, -0.12), p(0.65, -0.05), p(1.0, 0.0)]
    };
    let alt = c([0.85, 0.85, 0.82], TRIM);
    for k in 0..cells {
        let (x0, x1) = (-span * 0.5 + span * k as f32 / cells as f32, -span * 0.5 + span * (k + 1) as f32 / cells as f32);
        let col = if far || k % 2 == 0 { c(WHITE, PAINT) } else { alt };
        let rows = vec![sect(x0), sect((x0 + x1) * 0.5) .iter().map(|p| *p + Vec3::Y * 0.05).collect(), sect(x1)];
        m.grid(&rows, &[(0, 8, col)], false);
    }
    // End ribs.
    for x in [-span * 0.5, span * 0.5] {
        m.poly(&sect(x)[..8], c(WHITE, PAINT));
    }
    if !far {
        // Lines from four rows along each side's ribs down to the risers.
        let line = c([0.15, 0.15, 0.15], TRIM);
        for s in [-1.0f32, 1.0] {
            let riser = Vec3::new(s * 0.22, 0.35, 0.0);
            for &x in &[0.55f32, 1.6, 2.65, 3.7] {
                let (dy, _) = arc(x);
                for f in [0.05f32, 0.45, 0.85] {
                    let top = Vec3::new(s * x, base_y - dy - 0.35 - f * 0.25, -1.25 + 2.8 * f);
                    m.beam(riser, top, 0.012, 0.012, line);
                }
            }
            m.beam(Vec3::new(s * 0.2, 0.0, 0.0), riser, 0.04, 0.02, c(DARK, TRIM));
        }
    }
    m.finish()
}

/// A canopy bundled up on the ground after landing (paint: its colour).
fn bundle() -> MeshData {
    let mut m = Mb::default();
    body1(&mut m, &[(-1.2, 0.08, 0.05, 0.05), (-0.9, 0.12, 0.6, 0.14), (0.2, 0.15, 0.85, 0.16), (1.0, 0.1, 0.5, 0.1), (1.3, 0.05, 0.05, 0.04)], 10, c(WHITE, PAINT));
    m.finish()
}

/// A unit length of cable along -z (scaled per instance: x and y its radius, z its length).
fn cable() -> MeshData {
    let mut m = Mb::default();
    let n = 6;
    let ring = |z: f32| -> Vec<Vec3> { (0..=n).map(|k| { let a = k as f32 / n as f32 * TAU; Vec3::new(a.cos(), a.sin(), z) }).collect() };
    m.grid(&[ring(0.0), ring(-1.0)], &[(0, n, c([0.12, 0.12, 0.12], TRIM))], false);
    m.finish()
}

/// A glider winch on its lorry: cab, the drums and the cable guide at the
/// back (-z faces down the runway toward the gliders).
fn winch() -> MeshData {
    let mut m = Mb::default();
    let paint = c(WHITE, PAINT);
    m.cuboid(Vec3::new(-1.2, 0.5, -3.2), Vec3::new(1.2, 0.9, 3.2), c(GREY, TRIM));
    m.block(Vec3::new(-1.2, 0.9, 1.5), Vec3::new(1.2, 3.0, 3.2), 0.0, 0.15, paint);
    m.poly(&[Vec3::new(-1.0, 2.0, 3.21), Vec3::new(1.0, 2.0, 3.21), Vec3::new(1.0, 2.75, 3.06), Vec3::new(-1.0, 2.75, 3.06)], c(DARK, GLASS));
    m.cuboid(Vec3::new(-1.25, 0.9, -3.0), Vec3::new(1.25, 2.6, 1.2), paint);
    // The drums' guide and the guard over it.
    for s in [-0.5f32, 0.5] {
        m.cylinder(Vec3::new(s, 0.9, -3.3), 0.25, 0.25, 0.9, 8, c(METAL, TRIM));
    }
    m.cuboid(Vec3::new(-1.0, 1.8, -3.6), Vec3::new(1.0, 2.0, -3.0), c(GREY, TRIM));
    for (x, z) in [(-1.05, -2.2), (1.05, -2.2), (-1.05, 2.2), (1.05, 2.2), (-1.05, -1.0), (1.05, -1.0)] {
        wheel(&mut m, Vec3::new(x, 0.5, z), 0.5, 0.3, 10);
    }
    m.finish()
}

pub fn build() -> Vec<MeshData> {
    let mut out = vec![high(false), low(false), ag(false), jump(false), glider(false), canopy(false), prop(2), prop(3), cable(), winch(), bundle()];
    out.extend([high(true), low(true), ag(true), jump(true), glider(true), canopy(true)]);
    debug_assert_eq!(out.len() as u32, N_MESHES);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn models_are_sound_and_the_far_ones_lighter() {
        let all = build();
        assert_eq!(all.len(), N_MESHES as usize);
        for (k, (v, i)) in all.iter().enumerate() {
            assert!(!v.is_empty() && i.len() % 3 == 0, "model {k}");
            assert!(i.iter().all(|&j| (j as usize) < v.len()), "model {k}: index out of range");
            assert!(v.iter().all(|v| v.pos.iter().chain(v.nrm.iter()).all(|x| x.is_finite())), "model {k}: not finite");
        }
        for k in 0..N_FAR as usize {
            assert!(all[FAR as usize + k].1.len() * 2 < all[k].1.len(), "far model {k} not lighter");
        }
        // Wing spans as built.
        let span = |k: usize| all[k].0.iter().map(|v| v.pos[0].abs()).fold(0.0f32, f32::max) * 2.0;
        assert!((span(HIGH as usize) - 11.0).abs() < 0.3, "{}", span(HIGH as usize));
        assert!((span(LOW as usize) - 8.72).abs() < 0.3, "{}", span(LOW as usize));
        assert!((span(JUMP as usize) - 15.88).abs() < 0.3);
        assert!((span(GLIDER as usize) - 15.0).abs() < 0.3);
    }
}
