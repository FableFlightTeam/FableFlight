//! The emergency helicopters' models, built here from their dimensions: a
//! light twin with a four-bladed main rotor, a shrouded tail fan
//! (fenestron) and skids, after the Airbus Helicopters H135 / EC135 that
//! most air ambulance and police services fly. A near model with its
//! glazing, doors band and skids, a light far one, and the main rotor on
//! its own (turned per instance about the mast).
//!
//! Dimensions from the maker's published figures (EC135 T2+/P2+ technical
//! data, rounded): main rotor diameter 10.20 m, length overall with the
//! rotor turning 12.16 m, fuselage length 10.20 m, height 3.51 m; blade
//! chord about 0.29 m; skid track about 2.0 m. The mast is about 3.1 m
//! behind the nose, so the rotor reaches 2 m past it and the fenestron's
//! end is 7.06 m aft of the mast. Shapes between the figures are by eye.
//!
//! Body frame as the other instanced solids: x right, y up, -z forward;
//! the origin on the ground between the skids, under the mast. Materials
//! are inst.wgsl's vehicle ones (colour alpha 0 paint, the instance's tint;
//! 0.5 glass; 1 as coloured): the body takes the livery's colour, a white
//! band runs along the cabin's waterline and the tail boom (all liveries
//! are generic and made up).

use crate::boats::models::Mb;
use crate::render::MeshVertex;
use glam::Vec3;
use std::f32::consts::TAU;

pub type MeshData = (Vec<MeshVertex>, Vec<u32>);

const PAINT: f32 = 0.0;
const GLASS: f32 = 0.5;
const TRIM: f32 = 1.0;

/// Mesh ids among the helicopters' meshes.
pub const BODY: u32 = 0;
pub const ROTOR: u32 = 1;
pub const BODY_FAR: u32 = 2;
pub const N_MESHES: u32 = 3;

/// The main rotor's hub (body frame) and radius.
pub const HUB: [f32; 3] = [0.0, 3.3, 0.0];
pub const ROTOR_R: f32 = 5.1;
/// Lights (body frame): the anti-collision beacons on the engine cowling
/// and under the belly, the navigation lights at the horizontal
/// stabiliser's tips (x: the right one; the left at -x), the white tail
/// light, the landing light under the nose.
pub const BEACON_TOP: [f32; 3] = [0.0, 2.78, 1.6];
pub const BEACON_LOW: [f32; 3] = [0.0, 0.55, 0.9];
pub const NAV: [f32; 3] = [1.45, 1.95, 4.75];
pub const TAIL: [f32; 3] = [0.0, 1.9, 7.08];
pub const LANDING: [f32; 3] = [0.0, 0.6, -2.1];

fn c(rgb: [f32; 3], m: f32) -> [f32; 4] {
    [rgb[0], rgb[1], rgb[2], m]
}
const WHITE: [f32; 3] = [0.8, 0.8, 0.78];
const DARK: [f32; 3] = [0.03, 0.03, 0.035];
const GREY: [f32; 3] = [0.2, 0.21, 0.22];
const METAL: [f32; 3] = [0.5, 0.51, 0.52];

/// A lofted body along z: stations (z, centre height, half width, half
/// height), `n` points round from the right side up over the top (a rounded
/// box: squarer cabins); `bands` colours the rows round.
fn loft(m: &mut Mb, st: &[(f32, f32, f32, f32)], n: usize, bands: &[(usize, usize, [f32; 4])]) {
    let rows: Vec<Vec<Vec3>> = st
        .iter()
        .map(|&(z, y, w, h)| {
            (0..=n)
                .map(|k| {
                    let a = k as f32 / n as f32 * TAU;
                    let (s, co) = a.sin_cos();
                    let sq = |v: f32| v.signum() * v.abs().powf(0.7);
                    Vec3::new(sq(co) * w, y + sq(s) * h, z)
                })
                .collect()
        })
        .collect();
    m.grid(&rows, bands, true);
}

/// A flat panel on the centreline or level: a quad from the root's leading
/// edge (chord along +z) to the tip's, `t` thick across `across`.
fn plate(m: &mut Mb, root: Vec3, rc: f32, tip: Vec3, tc: f32, t: f32, across: Vec3, col: [f32; 4]) {
    let o = across * (t * 0.5);
    let (a, b, cc, d) = (root, root + Vec3::Z * rc, tip + Vec3::Z * tc, tip);
    m.poly(&[a + o, b + o, cc + o, d + o], col);
    m.poly(&[d - o, cc - o, b - o, a - o], col);
    m.poly(&[a - o, a + o, d + o, d - o], col);
    m.poly(&[d - o, d + o, cc + o, cc - o], col);
    m.poly(&[cc - o, cc + o, b + o, b - o], col);
}

/// A disc facing ±x (the fenestron's duct seen from the side).
fn disc_x(m: &mut Mb, ctr: Vec3, r: f32, n: usize, side: f32, col: [f32; 4]) {
    let mut pts: Vec<Vec3> = (0..n).map(|k| { let a = k as f32 / n as f32 * TAU; ctr + Vec3::new(0.0, a.sin() * r, a.cos() * r) }).collect();
    if side < 0.0 {
        pts.reverse();
    }
    m.poly(&pts, col);
}

/// The helicopter without its main rotor.
fn body(far: bool) -> MeshData {
    let mut m = Mb::default();
    let paint = c(WHITE, PAINT);
    let band = c(WHITE, TRIM);
    let glass = c(DARK, GLASS);
    // Stations: the glazed nose, the cabin with its sliding doors, the
    // clamshell doors at the back tapering into the boom.
    let nose = [(-3.12, 1.12, 0.04, 0.04), (-3.0, 1.14, 0.38, 0.4), (-2.7, 1.25, 0.62, 0.62), (-2.2, 1.38, 0.74, 0.76), (-1.6, 1.42, 0.78, 0.8)];
    let cabin = [(-1.6, 1.42, 0.78, 0.8), (-0.6, 1.45, 0.8, 0.8), (0.7, 1.45, 0.8, 0.78), (1.6, 1.52, 0.72, 0.68)];
    let tail = [(1.6, 1.52, 0.72, 0.68), (2.2, 1.66, 0.48, 0.44), (2.7, 1.74, 0.3, 0.28), (4.5, 1.8, 0.2, 0.2), (5.9, 1.85, 0.16, 0.17)];
    if far {
        let n = 6;
        let all = [nose[0], nose[2], cabin[1], cabin[3], tail[2], tail[4]];
        loft(&mut m, &all, n, &[(0, n, paint)]);
        m.block(Vec3::new(-0.5, 2.1, -0.6), Vec3::new(0.5, 2.7, 2.3), 0.15, 0.4, paint);
        m.cuboid(Vec3::new(-0.15, 1.2, 5.7), Vec3::new(0.15, 3.4, 7.06), paint);
        m.cuboid(Vec3::new(-1.45, 1.75, 4.5), Vec3::new(1.45, 1.85, 5.1), paint);
        for s in [-1.0f32, 1.0] {
            m.cuboid(Vec3::new(s * 1.0 - 0.05, 0.0, -1.9), Vec3::new(s * 1.0 + 0.05, 0.1, 1.3), c(GREY, TRIM));
        }
        return m.finish();
    }
    let n = 16;
    // (Round from the right side: 0 the right waterline, 4 the top, 8 the left, 12 the belly.)
    // The nose: glazed above the waterline (the big windscreen and the roof windows), chin windows below.
    loft(&mut m, &nose, n, &[(0, 1, band), (1, 7, glass), (7, 9, band), (9, 10, paint), (10, 14, glass), (14, 15, paint), (15, 16, band)]);
    // The cabin: windows in the doors on both sides, the white band below them.
    loft(&mut m, &cabin, n, &[(0, 1, band), (1, 3, glass), (3, 5, paint), (5, 7, glass), (7, 9, band), (9, 15, paint), (15, 16, band)]);
    loft(&mut m, &tail, n, &[(0, 1, band), (1, 7, paint), (7, 9, band), (9, 15, paint), (15, 16, band)]);
    // Engine cowling and the fairing round the mast.
    m.block(Vec3::new(-0.55, 2.1, -0.9), Vec3::new(0.55, 2.62, 2.4), 0.12, 0.45, paint);
    m.cylinder(Vec3::new(0.0, 2.6, 0.0), 0.28, 0.16, 0.5, 10, c(GREY, TRIM));
    // Exhausts at the cowling's back.
    for s in [-1.0f32, 1.0] {
        m.beam(Vec3::new(s * 0.3, 2.35, 2.2), Vec3::new(s * 0.42, 2.45, 2.75), 0.22, 0.2, c(GREY, TRIM));
    }
    // The fenestron: its shroud, the dark duct on both sides, the fin above.
    m.block(Vec3::new(-0.2, 1.15, 5.6), Vec3::new(0.2, 2.7, 7.06), 0.03, 0.15, paint);
    for s in [-1.0f32, 1.0] {
        disc_x(&mut m, Vec3::new(s * 0.205, 1.92, 6.35), 0.5, 14, s, c(DARK, TRIM));
    }
    plate(&mut m, Vec3::new(0.0, 2.6, 5.95), 1.1, Vec3::new(0.0, 3.45, 6.55), 0.6, 0.1, Vec3::X, paint);
    // The horizontal stabiliser and its endplates.
    plate(&mut m, Vec3::new(-1.45, 1.86, 4.5), 0.6, Vec3::new(1.45, 1.86, 4.5), 0.6, 0.07, Vec3::Y, paint);
    for s in [-1.0f32, 1.0] {
        plate(&mut m, Vec3::new(s * 1.45, 1.55, 4.45), 0.65, Vec3::new(s * 1.45, 2.2, 4.6), 0.5, 0.05, Vec3::X, paint);
    }
    // Skids and their cross tubes.
    let tube = c(METAL, TRIM);
    for s in [-1.0f32, 1.0] {
        let x = s * 1.0;
        m.beam(Vec3::new(x, 0.05, 1.35), Vec3::new(x, 0.05, -1.75), 0.09, 0.09, tube);
        m.beam(Vec3::new(x, 0.05, -1.75), Vec3::new(x, 0.35, -2.2), 0.09, 0.09, tube);
        for z in [-0.95f32, 0.75] {
            m.beam(Vec3::new(x, 0.05, z), Vec3::new(s * 0.62, 0.68, z), 0.08, 0.08, tube);
        }
        // A step on each side.
        m.cuboid(Vec3::new(x - 0.12, 0.35, -0.6), Vec3::new(x + 0.12, 0.38, -0.2), c(GREY, TRIM));
    }
    // The searchlight / landing light under the nose.
    m.cylinder(Vec3::new(0.0, 0.48, -2.1), 0.12, 0.14, 0.14, 8, c(GREY, TRIM));
    m.finish()
}

/// The main rotor: four blades from the hub out to `ROTOR_R`, turning about
/// y with the hub at the origin; the hub and its cap.
fn rotor() -> MeshData {
    let mut m = Mb::default();
    let blade = c([0.06, 0.06, 0.065], TRIM);
    for k in 0..4 {
        let a = k as f32 / 4.0 * TAU;
        let d = Vec3::new(a.cos(), 0.0, a.sin());
        // (A little droop toward the tips; yellow-tipped.)
        m.beam(d * 0.35, d * (ROTOR_R - 0.3) - Vec3::Y * 0.08, 0.29, 0.04, blade);
        m.beam(d * (ROTOR_R - 0.3) - Vec3::Y * 0.08, d * ROTOR_R - Vec3::Y * 0.09, 0.29, 0.04, c([0.7, 0.55, 0.03], TRIM));
    }
    m.cylinder(Vec3::new(0.0, -0.12, 0.0), 0.32, 0.22, 0.2, 10, c(GREY, TRIM));
    m.cylinder(Vec3::new(0.0, 0.08, 0.0), 0.16, 0.05, 0.15, 8, c(GREY, TRIM));
    m.finish()
}

pub fn build() -> Vec<MeshData> {
    let out = vec![body(false), rotor(), body(true)];
    debug_assert_eq!(out.len() as u32, N_MESHES);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn models_are_sound_and_to_scale() {
        let all = build();
        for (k, (v, i)) in all.iter().enumerate() {
            assert!(!v.is_empty() && i.len() % 3 == 0, "model {k}");
            assert!(i.iter().all(|&j| (j as usize) < v.len()), "model {k}");
            assert!(v.iter().all(|v| v.pos.iter().chain(v.nrm.iter()).all(|x| x.is_finite())), "model {k}");
        }
        assert!(all[BODY_FAR as usize].1.len() * 3 < all[BODY as usize].1.len());
        let ext = |k: u32, f: &dyn Fn(&[f32; 3]) -> f32| all[k as usize].0.iter().map(|v| f(&v.pos)).fold(f32::MIN, f32::max);
        // Rotor 10.2 m across; the fuselage 10.2 m long; 12.16 m overall with the rotor turning; 3.51 m high.
        assert!((ext(ROTOR, &|p| p[0]) * 2.0 - 10.2).abs() < 0.1);
        let nose = -ext(BODY, &|p| -p[2]);
        let tail = ext(BODY, &|p| p[2]);
        assert!((tail - nose - 10.2).abs() < 0.2, "{nose} {tail}");
        assert!((tail + ROTOR_R - 12.16).abs() < 0.1, "{tail}");
        assert!((ext(BODY, &|p| p[1]) - 3.5).abs() < 0.1);
    }
}
