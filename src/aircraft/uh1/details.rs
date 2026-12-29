//! The UH-1H's small parts on the shapes `exterior.rs` lofts (its
//! coordinates): handles, hinges and rollers, window frames' screws, the
//! cowlings' louvres and screens, the drive shaft's covers and bearings'
//! hangers, the two tail gearboxes, the aerials, the lights, the skids'
//! clamps and wear shoes, the steps and the cargo hook.
//!
//! Places from [D] and [TM] (figure 2-1, general arrangement: the aerials,
//! the lights, the receptacles); sizes under about 5 cm and how far things
//! stand proud are estimates from photographs of the type, on Wikimedia
//! Commons (https://commons.wikimedia.org/wiki/File:...):
//! - `Bell_'Huey'_UH-1H_Iroquois_2015-06_593.jpg` and `..._599.jpg`,
//! - `Bell_UH-1H_Iroquois-Huey_9528.jpg`, `..._9529.jpg` and `..._9531.jpg`,
//! - `64-13895_Bell_UH-1H_Iroquois_(8747615292).jpg`.
//!
//! Screws, rivets and plates follow those pictures' pattern, not a drawing's count.

use super::exterior::{self as ext, boom_at, boom_th, cowl_at, cowl_th, fin_at, pod_at, pod_th, Door, SKIN_COWL, SKIN_TAIL};
use super::{at, by, bz};
use crate::airframe::{lamp, mat, mt, pat, Builder, Mat, Mesh, Role, BLACK, G_FUSE, G_TAIL, RUBBER, SP, WHITE};
use glam::{Mat3, Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

pub const SKID_PAINT: Mat = mt(mat::SATIN, 0.026, 0.027, 0.018);
/// Cadmium plated steel gone dull. `pat::NACELLE` marks what is fitted
/// outside: skinuh1.wgsl `finish_uh1` weathers it, and paints the screws with the skin.
const STEEL: Mat = mt(mat::STEEL, 0.25, 0.25, 0.24).pat(pat::NACELLE);
const DARK: Mat = mt(mat::BLACK, 0.010, 0.010, 0.011).pat(pat::NACELLE);
const SCREW_STEEL: Mat = crate::airframe::SCREW_STEEL.pat(pat::NACELLE);
const SCREW_PAINT: Mat = crate::airframe::SCREW_PAINT.pat(pat::NACELLE);
const SCREW_BLACK: Mat = crate::airframe::SCREW_BLACK.pat(pat::NACELLE);
/// The walkways' and steps' black non-skid.
const NONSKID: Mat = mt(mat::BLACK, 0.016, 0.016, 0.016).pat(pat::NACELLE);
/// Fittings painted with the airframe.
const PAINTED: Mat = WHITE.pat(pat::NACELLE);
const GRIP: Mat = mt(mat::SATIN, 0.022, 0.022, 0.024);
const WEAR: Mat = mt(mat::STEEL, 0.40, 0.40, 0.41).pat(pat::NACELLE);
/// Magnesium and aluminium castings under their grey-green primer.
const CASTING: Mat = mt(mat::SATIN, 0.13, 0.14, 0.12);
const FUSE: Mat = WHITE.pat(pat::FUSE);
/// A wire screen: a dark hole under a mesh.
const SCREEN: Mat = mt(mat::BLACK, 0.05, 0.05, 0.048).pat(pat::MESH);

/// A frame on a surface: local Y out along `n`, local Z as near aft as it goes.
fn seat(n: Vec3) -> Quat {
    let n = n.normalize();
    let z = (Vec3::Z - n * n.z).normalize();
    Quat::from_mat3(&Mat3::from_cols(n.cross(z), n, z))
}

/// A row of screws holding a window's frame, round the outline `q` rounded by `r`.
fn window_screws(m: &mut Mesh, q: &[Vec2], r: f32, pitch: f32) {
    let c = q.iter().copied().sum::<Vec2>() / q.len() as f32;
    for i in 0..q.len() {
        let (a, b) = (q[i], q[(i + 1) % q.len()]);
        let e = (b - a).normalize();
        let mut out = Vec2::new(e.y, -e.x);
        if out.dot(a - c) < 0.0 {
            out = -out;
        }
        let n = ((b - a).length() / pitch).round().max(1.0) as usize;
        for k in 0..n {
            let x = a.lerp(b, (k as f32 + 0.5) / n as f32) + out * (r + 0.014);
            let (p, nn) = pod_at(x.x, x.y, 1.0);
            m.screw(&SCREW_BLACK, p + nn * 0.0004, nn, 0.0038, x.x * 13.0 + x.y);
        }
    }
}
fn rect(r: &[f32; 5]) -> [Vec2; 4] {
    [Vec2::new(r[0], r[1]), Vec2::new(r[2], r[1]), Vec2::new(r[2], r[3]), Vec2::new(r[0], r[3])]
}

/// A door handle: a flat lever on its boss, leaning down aft.
fn lever(m: &mut Mesh, d: f32, h: f32, len: f32) {
    let (p, n) = pod_at(d, h, 1.0);
    m.lathe(&STEEL, p, n, &[[0.024, 0.0], [0.024, 0.004], [0.014, 0.008], [0.013, 0.022], [0.0, 0.024]], 18, false);
    let (q, nq) = pod_at(d - len, h - 0.018, 1.0);
    m.tube(&GRIP, &[p + n * 0.020, p.lerp(q, 0.3) + n * 0.026, q + nq * 0.024], &|t| 0.0095 - 0.002 * t, 10, true);
}
/// A hinge: its two leaves and the pin between them, upright, at (d, h).
fn hinge(m: &mut Mesh, d: f32, h: f32, strap: f32) {
    let (p, n) = pod_at(d, h, 1.0);
    // (the leaf is on the frame ahead of the door's edge, which swings round the pin)
    let (pl, nl) = pod_at(d - 0.028, h, 1.0);
    let q = seat(nl);
    m.rbox(&PAINTED, pl + nl * 0.002, Vec3::new(0.050, 0.004, 0.022), 0.003, q);
    let up = (pod_at(d, h + 0.05, 1.0).0 - pod_at(d, h - 0.05, 1.0).0).normalize();
    m.tube(&STEEL, &[p + n * 0.010 - up * 0.040, p + n * 0.010 + up * 0.040], &|_| 0.0085, 10, true);
    // its strap, tapering away forward along the skin (short where a window begins ahead of it)
    let strap: Vec<Vec3> = (0..=5).map(|i| { let (p, n) = pod_at(d - 0.004 - strap * i as f32 / 5.0, h, 1.0); p + n * 0.0035 }).collect();
    m.tube(&PAINTED, &strap, &|t| 0.0105 - 0.0070 * t, 8, true);
    for (a, b) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        m.screw(&SCREW_STEEL, pl + q * Vec3::new(a * 0.036, 0.006, b * 0.013), nl, 0.0045, a + b * 2.0 + d);
    }
}

/// A plate lying on a surface: `f(u, v)` the surface and its normal, its
/// face `out` proud with edges turned down to the skin, a screw at each
/// `pitch` (m) round it. `flip` where u x v points inward.
fn plate(m: &mut Mesh, mt_: &Mat, size: [f32; 2], out: f32, pitch: f32, flip: bool, f: &dyn Fn(f32, f32) -> (Vec3, Vec3)) {
    let (nu, nv) = ((size[0] / 0.03).ceil().max(2.0) as usize, (size[1] / 0.03).ceil().max(2.0) as usize);
    let e = |k: usize, n: usize| if k == 0 { (0.0, true) } else if k == n + 2 { (1.0, true) } else { ((k - 1) as f32 / n as f32, false) };
    let rows: Vec<Vec<SP>> = (0..=nu + 2)
        .map(|i| {
            (0..=nv + 2)
                .map(|j| {
                    let ((u, a), (v, b)) = (e(i, nu), e(j, nv));
                    let (p, n) = f(u, v);
                    (p + n * if a || b { -0.0015 } else { out }, [u * size[0], v * size[1]], 0.0)
                })
                .collect()
        })
        .collect();
    m.grid(mt_, &rows, false, flip);
    if pitch <= 0.0 {
        return;
    }
    let (iu, iv) = (0.011 / size[0], 0.011 / size[1]);
    for (n, side) in [((size[0] / pitch).round().max(1.0) as usize, false), ((size[1] / pitch).round().max(1.0) as usize, true)] {
        for k in 0..=n {
            let t = k as f32 / n as f32;
            for s in [0.0f32, 1.0] {
                let (u, v) = if side { (iu + (1.0 - 2.0 * iu) * s, iv + (1.0 - 2.0 * iv) * t) } else { (iu + (1.0 - 2.0 * iu) * t, iv + (1.0 - 2.0 * iv) * s) };
                let (p, nn) = f(u, v);
                m.screw(&SCREW_PAINT, p + nn * (out - 0.0003), nn, 0.0040, u * 17.0 + v * 5.0 + t);
            }
        }
    }
}
/// A half-round hood standing on the surface at `p` (normal `n`), its dark mouth forward.
fn scoop(m: &mut Mesh, p: Vec3, n: Vec3, hw: f32, high: f32, len: f32) {
    let q = seat(n);
    for (k, flip) in [(0.0f32, true), (0.004, false)] {
        m.patch(&PAINTED, 12, 14, flip, |u, v| {
            let a = (v - 0.5) * PI;
            let r = (1.0 - u.powf(2.2)).max(0.0).sqrt();
            (p + q * Vec3::new(a.sin() * (hw - k) * (0.55 + 0.45 * r), a.cos() * (high - k) * r - 0.006, (u - 0.5) * len), [u * len, a * hw], 0.0)
        });
    }
    // its rolled lip, the dark throat a little way in
    let lip: Vec<Vec3> = (0..=14).map(|j| { let a = (j as f32 / 14.0 - 0.5) * PI; p + q * Vec3::new(a.sin() * (hw - 0.002), a.cos() * (high - 0.002) - 0.006, -0.5 * len) }).collect();
    m.tube(&PAINTED, &lip, &|_| 0.0042, 8, true);
    let z = -0.22 * len;
    let ring: Vec<Vec3> = (0..=14).map(|j| { let a = (j as f32 / 14.0 - 0.5) * PI; p + q * Vec3::new(a.sin() * (hw - 0.004) * 0.98, a.cos() * (high - 0.004) * 0.95 - 0.006, z) }).collect();
    m.fan(&DARK, p + q * Vec3::new(0.0, -0.004, z), &ring, q * Vec3::NEG_Z);
}

/// What is fixed to the cabin's doors and the skin round them, right side (the left is its mirror).
pub fn door_fittings(m: &mut Mesh, which: Door) {
    match which {
        Door::Crew => {
            lever(m, 1.665, 1.215, 0.11);
            window_screws(m, &ext::DOOR_TRI.map(|p| Vec2::new(p[0], p[1])), 0.018, 0.085);
            window_screws(m, &rect(&ext::DOOR_WIN), ext::DOOR_WIN[4], 0.085);
            // the sliding pane's finger pull, the rescue release's little window under the sill
            let (p, n) = pod_at(1.36, 1.66, 1.0);
            m.rbox(&GRIP, p + n * 0.004, Vec3::new(0.022, 0.006, 0.006), 0.003, seat(n));
            // the static port's plate ahead of the handle
            let (p, n) = pod_at(0.98, 1.10, 1.0);
            m.lathe(&STEEL, p, n, &[[0.020, 0.0], [0.020, 0.0015], [0.0, 0.002]], 18, false);
        }
        Door::Panel => {
            window_screws(m, &rect(&ext::PANEL_WIN), ext::PANEL_WIN[4], 0.085);
            for h in [0.95f32, 1.20] {
                let (p, n) = pod_at(2.46, h, 1.0);
                m.rbox(&STEEL, p + n * 0.002, Vec3::new(0.020, 0.003, 0.012), 0.002, seat(n));
            }
        }
        Door::Slide => {
            lever(m, 2.70, 1.245, 0.10);
            for w in &ext::SLIDE_WIN {
                window_screws(m, &rect(w), w[4], 0.085);
                // the red jettison tab at each window's lower front corner
                let (p, n) = pod_at(w[0] + 0.03, w[1] - w[4] - 0.035, 1.0);
                m.rbox(&mt(mat::PAINT, 0.45, 0.02, 0.015), p + n * 0.002, Vec3::new(0.010, 0.002, 0.026), 0.0015, seat(n));
            }
            // the rollers along the bottom and the top
            for d in [2.64f32, 4.34] {
                for h in [0.862f32, 2.100] {
                    let (p, n) = pod_at(d, h, 1.0);
                    m.rbox(&STEEL, p + n * 0.004, Vec3::new(0.016, 0.005, 0.036), 0.003, seat(n));
                }
            }
        }
        Door::None => {
            hinge(m, 0.752, 1.370, 0.13);
            hinge(m, 0.752, 0.890, 0.04);
            hinge(m, 1.972, 2.020, 0.13);
            hinge(m, 1.972, 1.150, 0.13);
            // the sliding door's rails, top and bottom, on past its frame
            for (h, d1) in [(0.815f32, 5.05f32), (2.150, 4.62)] {
                // (a channel with the rail's round bead lying in it)
                plate(m, &DARK, [d1 - 2.50, 0.030], 0.0030, 0.0, true, &|u, v| pod_at(2.50 + (d1 - 2.50) * u, h + (v - 0.5) * 0.030, 1.0));
                let bead: Vec<Vec3> = (0..=40).map(|i| { let (p, n) = pod_at(2.51 + (d1 - 2.52) * i as f32 / 40.0, h, 1.0); p + n * 0.0045 }).collect();
                m.tube(&STEEL, &bead, &|_| 0.0050, 8, true);
            }
            // the windscreen's frame: screws down the pillar, over the top and along the foot
            for k in 0..9 {
                let h = 1.47 + k as f32 * 0.080;
                let (p, n) = pod_at(ext::pillar(h) - 0.026, h, 1.0);
                m.screw(&SCREW_BLACK, p + n * 0.0004, n, 0.0042, k as f32);
            }
            for k in 0..12 {
                let x = 0.075 + k as f32 * 0.072;
                let (p, n) = pod_th(ext::SCREEN_TOP + 0.022, ext::th_at_x(ext::SCREEN_TOP + 0.022, x), 1.0);
                m.screw(&SCREW_BLACK, p + n * 0.0004, n, 0.0042, k as f32);
            }
            // the chin bubble's frame
            for k in 0..8 {
                let d = 0.11 + k as f32 * 0.080;
                let (p, n) = pod_at(d, 1.082, 1.0);
                m.screw(&SCREW_BLACK, p + n * 0.0004, n, 0.0042, k as f32);
            }
            // the roof windows' frames
            let [d0, d1, x0, x1] = ext::ROOF_WIN;
            for k in 0..8 {
                let x = x0 + (x1 - x0) * (k as f32 + 0.5) / 8.0;
                for d in [d0 - 0.018, d1 + 0.018] {
                    let (p, n) = pod_th(d, ext::th_at_x(d, x), 1.0);
                    m.screw(&SCREW_BLACK, p + n * 0.0004, n, 0.0042, k as f32);
                }
            }
            for k in 0..5 {
                let d = d0 + (d1 - d0) * (k as f32 + 0.5) / 5.0;
                for x in [x0 - 0.016, x1 + 0.016] {
                    let (p, n) = pod_th(d, ext::th_at_x(d, x), 1.0);
                    m.screw(&SCREW_BLACK, p + n * 0.0004, n, 0.0042, k as f32);
                }
            }
            // the rain gutter over the doors
            let pts: Vec<Vec3> = (0..=30).map(|i| { let d = 1.22 + (4.62 - 1.22) * i as f32 / 30.0; let (p, n) = pod_at(d, 2.195, 1.0); p + n * 0.004 }).collect();
            m.tube(&FUSE, &pts, &|_| 0.007, 8, true);
            // the door post: its black non-skid strip with the two kick-in steps' lids over it
            plate(m, &NONSKID, [0.026, 1.08], 0.0030, 0.0, true, &|u, v| pod_at(1.847 + 0.026 * u, 0.98 + 1.08 * v, 1.0));
            for h in [1.235f32, 1.690] {
                plate(m, &PAINTED, [0.150, 0.130], 0.0060, 0.06, true, &|u, v| pod_at(1.785 + 0.150 * u, h + 0.130 * v, 1.0));
            }
            // the sill's tie-down rings, the jacking pad's plate
            for d in [1.90f32, 4.56] {
                let (p, n) = pod_at(d, 0.735, 1.0);
                m.lathe(&STEEL, p, n, &[[0.020, -0.002], [0.020, 0.003], [0.008, 0.004], [0.007, 0.016], [0.0, 0.017]], 14, false);
                let c = p + n * 0.014 - Vec3::Y * 0.013;
                let ring: Vec<Vec3> = (0..=16).map(|i| { let a = i as f32 / 16.0 * TAU; c + Vec3::new(0.0, a.cos() * 0.016, a.sin() * 0.016) }).collect();
                m.tube(&STEEL, &ring, &|_| 0.0032, 6, false);
            }
            // the hand holds and kick-in steps aft of the doors, the way up to the roof
            for (d, h) in [(4.64f32, 1.02f32), (4.64, 1.42), (4.64, 1.82)] {
                m.patch(&DARK, 8, 6, true, |u, v| {
                    let (a, b) = ((u - 0.5) * 2.0, (v - 0.5) * 2.0);
                    let (p, n) = pod_at(d + a * 0.055, h + b * 0.034 * (1.0 - a * a * 0.25), 1.0);
                    (p + n * 0.0015, [u, v], 0.0)
                });
                let pts: Vec<Vec3> = (0..=20).map(|i| { let a = i as f32 / 20.0 * TAU; let (p, n) = pod_at(d + a.cos() * 0.060, h + a.sin() * 0.037, 1.0); p + n * 0.002 }).collect();
                m.tube(&FUSE, &pts, &|_| 0.004, 6, false);
            }
            // the engine deck's fire access and the compartments' quarter-turns aft
            for (d, h) in [(5.00f32, 1.30f32), (5.00, 1.58), (5.36, 1.30), (5.36, 1.58), (5.00, 0.92), (5.36, 0.98), (5.62, 1.30), (5.62, 1.56)] {
                let (p, n) = pod_at(d, h, 1.0);
                m.lathe(&STEEL, p, n, &[[0.0095, 0.0], [0.0095, 0.0012], [0.006, 0.0020], [0.0, 0.0020]], 12, false);
            }
            // the oil cooler's and heater's outlet high on the aft cabin ([D])
            let (d0, d1, h0, h1) = (4.90f32, 5.10f32, 1.80f32, 1.885f32);
            m.patch(&DARK, 8, 4, true, |u, v| { let (p, n) = pod_at(d0 + (d1 - d0) * u, h0 + (h1 - h0) * v, 1.0); (p + n * 0.0015, [u, v], 0.0) });
            for k in 0..3 {
                let h = h0 + (h1 - h0) * (k as f32 + 0.5) / 3.0;
                let pts: Vec<Vec3> = (0..=6).map(|i| { let (p, n) = pod_at(d0 + (d1 - d0) * i as f32 / 6.0, h, 1.0); p + n * 0.006 }).collect();
                m.tube(&FUSE, &pts, &|_| 0.006, 6, true);
            }
        }
    }
}

/// On one side only: the fuel filler and the ground power receptacle on the
/// right, the battery vent and the pitot's drain on the left ([TM] figure 2-1).
pub fn one_sided(m: &mut Mesh) {
    let (p, n) = pod_at(4.80, 1.16, 1.0);
    m.lathe(&FUSE, p, n, &[[0.062, 0.0], [0.062, 0.004], [0.052, 0.006], [0.050, 0.002], [0.0, 0.002]], 26, false);
    m.lathe(&STEEL, p + n * 0.002, n, &[[0.040, 0.0], [0.040, 0.010], [0.0, 0.012]], 22, false);
    m.rbox(&STEEL, p + n * 0.016, Vec3::new(0.005, 0.005, 0.026), 0.002, seat(n));
    let (p, n) = pod_at(5.72, 1.16, 1.0);
    m.rbox(&FUSE, p + n * 0.002, Vec3::new(0.055, 0.003, 0.070), 0.002, seat(n));
    for (a, b) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        m.screw(&SCREW_STEEL, p + seat(n) * Vec3::new(a * 0.045, 0.005, b * 0.058), n, 0.005, a + b * 2.0);
    }
    let (p, n) = pod_at(0.22, 1.32, -1.0);
    m.tube(&STEEL, &[p - n * 0.005, p + n * 0.02, p + n * 0.02 - Vec3::Y * 0.015], &|_| 0.006, 8, true);
}

/// A framed opening in the cowling, d0..d1 by h0..h1 (the frame following the skin).
fn opening(m: &mut Mesh, fill: &Mat, sx: f32, c: [[f32; 2]; 4]) {
    let q = |u: f32, v: f32| {
        let l = |a: [f32; 2], b: [f32; 2], t: f32| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
        l(l(c[0], c[1], u), l(c[3], c[2], u), v)
    };
    m.patch(fill, 12, 10, sx > 0.0, |u, v| {
        let [d, h] = q(u, v);
        let (p, n) = cowl_at(d, h, sx);
        (p + n * 0.0018, [d, h], 0.0)
    });
    for k in 0..4 {
        let (a, b) = (c[k], c[(k + 1) % 4]);
        let pts: Vec<Vec3> = (0..=8).map(|i| { let t = i as f32 / 8.0; let (p, n) = cowl_at(a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, sx); p + n * 0.004 }).collect();
        m.tube(&SKIN_COWL, &pts, &|_| 0.0085, 8, true);
        for t in [0.2f32, 0.5, 0.8] {
            let (p, n) = cowl_at(a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, sx);
            m.screw(&SCREW_STEEL, p + n * 0.0122, n, 0.0036, t * 17.0 + a[0]);
        }
    }
}

/// The transmission fairing's and engine cowling's fittings, both sides.
pub fn cowlings(m: &mut Mesh) {
    // the seal along its foot, where it meets the cabin's roof
    let foot = |d: f32| {
        let s = ext::sec(&ext::COWL, d);
        let (mut a, mut b) = (0.0f32, PI);
        for _ in 0..24 {
            let t = (a + b) * 0.5;
            let p = ext::sec_pt(&s, t);
            if p.y > ext::roof_h(d, p.x) { a = t } else { b = t }
        }
        ext::sec_pt(&s, a).x
    };
    let line = |sx: f32| (0..=70).map(move |i| { let d = 2.482 + (5.935 - 2.482) * (i as f32 / 70.0).powf(1.5); let x = foot(d); at(sx * (x + 0.002), d, ext::roof_h(d, x) + 0.003) });
    let seal: Vec<Vec3> = line(-1.0).rev().chain(line(1.0)).collect();
    m.tube(&RUBBER, &seal, &|_| 0.0065, 8, true);
    for sx in [-1.0f32, 1.0] {
        // the engine's air: the tall louvred intake each side ([D]: 3.97 to 4.32 m)
        let (d0, d1, h0, h1) = (3.97f32, 4.32f32, 2.345f32, 2.615f32);
        opening(m, &DARK, sx, [[d0, h0], [d1, h0], [d1, h1], [d0, h1]]);
        for k in 0..5 {
            let h = h0 + (h1 - h0) * (k as f32 + 0.62) / 5.0;
            let rows: Vec<Vec<SP>> = (0..=6)
                .map(|i| {
                    let d = d0 + (d1 - d0) * i as f32 / 6.0;
                    let (p, n) = cowl_at(d, h, sx);
                    let dn = Vec3::NEG_Y * 0.034;
                    vec![(p + n * 0.002, [d, 0.0], 0.0), (p + n * 0.026 + dn, [d, 0.04], 0.0), (p + n * 0.022 + dn, [d, 0.045], 0.0), (p - Vec3::Y * 0.004, [d, 0.08], 0.0)]
                })
                .collect();
            m.grid(&SKIN_COWL, &rows, false, sx > 0.0);
            m.grid(&SKIN_COWL, &rows, false, sx < 0.0);
        }
        // the two screened openings behind it, their feet along the cowling's sloping line
        opening(m, &SCREEN, sx, [[4.52, 2.355], [4.885, 2.315], [4.885, 2.505], [4.52, 2.520]]);
        opening(m, &SCREEN, sx, [[5.03, 2.295], [5.40, 2.215], [5.40, 2.460], [5.03, 2.495]]);
        // three upright slots ahead of the tailpipe
        for k in 0..3 {
            let d = 5.63 + k as f32 * 0.055;
            let pts: Vec<Vec3> = (0..=8).map(|i| { let (p, n) = cowl_at(d, 2.20 + 0.19 * i as f32 / 8.0, sx); p + n * 0.0005 }).collect();
            m.tube(&DARK, &pts, &|t| 0.010 * (1.0 - (2.0 * t - 1.0).powi(6)).max(0.1), 8, true);
        }
        // the latches along the cowling's foot and up its joints
        for (d, h) in [(3.30f32, 2.375f32), (3.78, 2.375), (4.43, 2.36), (4.95, 2.28), (5.50, 2.14), (3.78, 2.56), (4.43, 2.56), (5.50, 2.50)] {
            let (p, n) = cowl_at(d, h, sx);
            let q = seat(n);
            m.rbox(&DARK, p + n * 0.0005, Vec3::new(0.034, 0.003, 0.017), 0.002, q);
            m.rbox(&STEEL, p + n * 0.005, Vec3::new(0.026, 0.004, 0.009), 0.003, q);
            m.screw(&SCREW_STEEL, p + n * 0.009 + q * Vec3::X * 0.016 * sx, n, 0.004, d);
        }
        // the fairing's screws along its foot
        for k in 0..10 {
            let d = 2.62 + k as f32 * 0.115;
            let (p, n) = cowl_at(d, (2.342 + 0.02 * k as f32 / 9.0).min(ext::sec(&ext::COWL, d).top - 0.03), sx);
            m.screw(&SCREW_PAINT, p + n * 0.0004, n, 0.0048, d * 7.0);
        }
        // the roof's hand grab beside the mast and the jacking ring
        let (p, n) = pod_th(3.28, ext::th_at_x(3.28, 0.82), sx);
        m.tube(&GRIP, &[p - Vec3::Z * 0.10, p - Vec3::Z * 0.09 + n * 0.045, p + Vec3::Z * 0.09 + n * 0.045, p + Vec3::Z * 0.10], &|_| 0.0085, 10, true);
        // the cabin's ram air scoop on the roof ([D]: 3.12 to 3.40 m)
        let (p, n) = pod_th(3.26, ext::th_at_x(3.26, 0.66), sx);
        scoop(m, p, n, 0.075, 0.060, 0.28);
        // the fairing's sight port over the oil tank's gauge, its two access plates
        let (p, n) = cowl_at(3.12, 2.485, sx);
        m.lathe(&PAINTED, p, n, &[[0.030, -0.002], [0.030, 0.004], [0.022, 0.005], [0.021, 0.001]], 22, false);
        m.disc(&DARK, p + n * 0.0015, n, Vec3::Y, 0.0215, 22);
        plate(m, &PAINTED, [0.20, 0.10], 0.0045, 0.05, sx > 0.0, &|u, v| cowl_at(3.36 + 0.20 * u, 2.435 + 0.10 * v, sx));
        // the engine cowling's butt strap ahead of the tailpipe, screwed
        plate(m, &PAINTED, [0.030, 0.36], 0.0035, 0.045, sx > 0.0, &|u, v| cowl_at(5.845 + 0.030 * u, 2.130 + 0.33 * v, sx));
    }
    // the anti-collision light on top of the engine cowling
    let p = cowl_th(5.36, 0.0, 1.0).0;
    m.lathe(&CASTING, p, Vec3::Y, &[[0.062, -0.006], [0.062, 0.022], [0.052, 0.030], [0.0, 0.030]], 22, false);
    m.dome(&mt(mat::LAMP, 0.9, 0.08, 0.05).x(lamp::BEACON), p + Vec3::Y * 0.030, Vec3::Y, 0.046, 0.085, 18, 0.0);
    // the rubber boot round the mast where it comes out of the fairing
    let mr = &super::flight::ROTOR.main;
    let up = mr.shaft();
    let foot = super::HUB - up * ((super::HUB.y - by(2.63)) / up.y);
    m.lathe(&CASTING, foot, up, &[[0.215, -0.05], [0.215, 0.030], [0.190, 0.045], [0.0, 0.045]], 36, false);
    for k in 0..16 {
        let a = k as f32 / 16.0 * TAU;
        m.bolt(&STEEL, foot + up * 0.045 + Quat::from_rotation_arc(Vec3::Y, up) * Vec3::new(a.cos() * 0.172, 0.0, a.sin() * 0.172), up, 0.007);
    }
}

/// Along the boom: the tail rotor drive shaft under its hinged covers
/// down the top, the bearing hangers between them, the joint's bolts, the
/// aerials on its sides. It breaks off with the boom.
pub fn boom(m: &mut Mesh) {
    // the covers: four lengths, a half round 9 cm wide on the boom's top
    let cover = |m: &mut Mesh, d0: f32, d1: f32| {
        let rows: Vec<Vec<SP>> = (0..=16)
            .map(|i| {
                let d = d0 + (d1 - d0) * i as f32 / 16.0;
                let top = ext::sec(&ext::BOOM, d).top;
                (0..=14)
                    .map(|j| {
                        let a = (j as f32 / 14.0 - 0.5) * PI;
                        let y = a.cos().max(0.0).powf(0.55) * 0.072 - 0.020;
                        (at(a.sin() * 0.058, d, top + y), [bz(d), a * 0.07], 0.0)
                    })
                    .collect()
            })
            .collect();
        m.grid(&SKIN_TAIL, &rows, false, false);
        for (d, n) in [(d0, Vec3::NEG_Z), (d1, Vec3::Z)] {
            let top = ext::sec(&ext::BOOM, d).top;
            let ring: Vec<Vec3> = (0..=14).map(|j| { let a = (j as f32 / 14.0 - 0.5) * PI; at(a.sin() * 0.058, d, top + a.cos().max(0.0).powf(0.55) * 0.072 - 0.020) }).collect();
            m.fan(&SKIN_TAIL, at(0.0, d, top + 0.01), &ring, n);
        }
        // its latches down both sides
        for k in 0..3 {
            let d = d0 + (d1 - d0) * (k as f32 + 0.5) / 3.0;
            let top = ext::sec(&ext::BOOM, d).top;
            for sx in [-1.0f32, 1.0] {
                m.rbox(&STEEL, at(sx * 0.0585, d, top + 0.018), Vec3::new(0.0030, 0.013, 0.020), 0.002, Quat::IDENTITY);
            }
        }
    };
    let ends = [6.34f32, 7.46, 8.58, 9.70, 10.76];
    for k in 0..4 {
        cover(m, ends[k] + 0.035, ends[k + 1] - 0.035);
        // the hanger bearing showing between two covers, and the shaft through it
        let d = ends[k + 1];
        let top = ext::sec(&ext::BOOM, d).top;
        m.lathe(&CASTING, at(0.0, d - 0.018, top + 0.020), Vec3::Z, &[[0.0, 0.0], [0.034, 0.0], [0.034, 0.036], [0.0, 0.036]], 18, false);
        m.tube(&STEEL, &[at(0.0, d - 0.06, top + 0.020), at(0.0, d + 0.06, top + 0.020)], &|_| 0.017, 12, false);
    }
    // the shaft out of the cowling's end
    m.tube(&STEEL, &[at(0.0, 5.96, 1.955), at(0.0, 6.36, 1.905)], &|_| 0.017, 12, false);
    for sx in [-1.0f32, 1.0] {
        // the four attachment bolts' fittings at the joint
        for h in [1.04f32, 1.70] {
            let (p, n) = boom_at(6.325, h, sx);
            m.rbox(&SKIN_TAIL, p + n * 0.006, Vec3::new(0.026, 0.008, 0.038), 0.005, seat(n));
            m.bolt(&STEEL, p + n * 0.013, n, 0.009);
        }
        // the VOR/ILS aerial: a slim tube on two mounts along the boom's side, aft ([D], [TM] fig. 2-2)
        let (a, na) = boom_at(10.10, 1.820, sx);
        let (c, nc) = boom_at(10.46, 1.826, sx);
        for (p, n) in [(a, na), (c, nc)] {
            m.lathe(&CASTING, p, n, &[[0.032, 0.0], [0.032, 0.006], [0.016, 0.014], [0.013, 0.050], [0.0, 0.052]], 16, false);
        }
        m.tube(&SKIN_TAIL, &[a + na * 0.046 - Vec3::Z * 0.03, a + na * 0.050, c + nc * 0.050, c + nc * 0.046 + Vec3::Z * 0.03], &|_| 0.013, 12, true);
        // the HF wire, in long shallow loops on stand-offs up the boom's side
        // (left side only)
        if sx < 0.0 {
            let st: Vec<Vec3> = (0..6)
                .map(|k| {
                    let (p, n) = boom_at(6.75 + k as f32 * 0.56, 1.62 + 0.035 * k as f32, sx);
                    m.lathe(&PAINTED, p, n, &[[0.016, -0.002], [0.016, 0.004], [0.008, 0.007]], 12, false);
                    m.tube(&BLACK, &[p, p + n * 0.075], &|_| 0.006, 8, true);
                    p + n * 0.072
                })
                .collect();
            m.tube(&BLACK, &st, &|_| 0.0030, 6, true);
        }
        // the elevator's slot plate
        let (p, n) = boom_at(9.34, 1.60, sx);
        m.lathe(&SKIN_TAIL, p - n * 0.004, n, &[[0.075, 0.0], [0.075, 0.008], [0.062, 0.012], [0.0, 0.012]], 24, true);
    }
}

/// The fin: the drive shaft's cover up its leading edge between the 42° and
/// the 90° gearboxes, the gearboxes, the FM whip on its tip, the tail light.
pub fn fin(m: &mut Mesh) {
    // the 42° gearbox at the fin's foot, under its louvred fairing
    let g = at(0.0, 11.02, 2.075);
    let shaft = (super::TAIL_HUB - g) * Vec3::new(0.0, 1.0, 1.0);
    let up = shaft.normalize();
    m.lathe(&SKIN_TAIL, g, up, &[[0.0, -0.165], [0.060, -0.150], [0.094, -0.090], [0.104, -0.010], [0.096, 0.070], [0.074, 0.150], [0.058, 0.215]], 30, true);
    for sx in [-1.0f32, 1.0] {
        // the cooling louvres in its sides, the latches that let it off
        for k in 0..5 {
            let c = g + up * (0.062 - 0.030 * k as f32) + Vec3::X * sx * (0.099 - 0.0016 * (k as f32 - 2.3).powi(2));
            m.rbox(&DARK, c, Vec3::new(0.0050, 0.0040, 0.036), 0.002, Quat::from_rotation_arc(Vec3::Y, up));
            m.rbox(&PAINTED, c + up * 0.0085 + Vec3::X * sx * 0.002, Vec3::new(0.0060, 0.0035, 0.040), 0.002, Quat::from_rotation_arc(Vec3::Y, up) * Quat::from_rotation_z(-sx * 0.5));
        }
    }
    // the cover over the shaft, up in front of the fin
    let top = super::TAIL_HUB * Vec3::new(0.0, 1.0, 1.0) - up * 0.13;
    m.tube(&SKIN_TAIL, &[g + up * 0.06, g + up * 0.12, g.lerp(top, 0.5), top], &|t| 0.056 - 0.006 * t, 18, true);
    for t in [0.30f32, 0.62, 0.92] {
        m.lathe(&STEEL, g.lerp(top, t), up, &[[0.0535, -0.007], [0.0565, -0.006], [0.0565, 0.006], [0.0535, 0.007]], 20, false);
    }
    // the 90° gearbox, its output to the left
    let h = super::TAIL_HUB * Vec3::new(0.0, 1.0, 1.0);
    m.lathe(&CASTING, h, Vec3::NEG_X, &[[0.0, -0.085], [0.055, -0.080], [0.088, -0.040], [0.092, 0.04], [0.070, 0.11], [0.044, 0.15], [0.040, 0.235], [0.0, 0.24]], 24, true);
    m.lathe(&CASTING, h - up * 0.14, up, &[[0.0, 0.0], [0.072, 0.0], [0.076, 0.05], [0.060, 0.12], [0.0, 0.13]], 20, true);
    for k in 0..8 {
        let a = k as f32 / 8.0 * TAU;
        m.bolt(&STEEL, h + Vec3::new(-0.105, a.cos() * 0.060, a.sin() * 0.060), Vec3::NEG_X, 0.006);
    }
    // the FM whip on the fin's tip ([TM] figure 2-1)
    let a = at(0.0, 12.33, 3.11);
    m.lathe(&GRIP, a, Vec3::Y, &[[0.024, -0.04], [0.022, 0.02], [0.012, 0.06], [0.006, 0.11]], 14, true);
    m.tube(&BLACK, &[a, a + Vec3::new(0.0, 0.62, 0.22), a + Vec3::new(0.0, 1.15, 0.46)], &|t| 0.0052 * (1.0 - 0.6 * t), 8, true);
    // the white tail light on the trailing edge, the fin's screws
    let (p, _) = fin_at(0.42, 0.985, 1.0);
    let p = p * Vec3::new(0.0, 1.0, 1.0);
    m.lathe(&CASTING, p, Vec3::Z, &[[0.026, -0.03], [0.026, 0.012], [0.0, 0.014]], 14, false);
    m.dome(&mt(mat::LAMP, 0.9, 0.9, 0.85).x(lamp::TAIL), p + Vec3::Z * 0.014, Vec3::Z, 0.020, 0.024, 12, 0.0);
    for sx in [-1.0f32, 1.0] {
        for k in 0..14 {
            let (p, n) = fin_at(0.06 + k as f32 * 0.064, 0.20, sx);
            m.screw(&SCREW_PAINT, p + n * 0.0003, n, 0.0042, k as f32);
        }
    }
}

/// The elevator's tip screws and drain, each side; `skin(x, u, upper)` its surface.
pub fn elevator(m: &mut Mesh, sx: f32, skin: &dyn Fn(f32, f32, bool) -> Vec3) {
    for upper in [true, false] {
        let n = if upper { Vec3::Y } else { Vec3::NEG_Y };
        for x in [0.275f32, ext::ELEVATOR[3] - 0.05] {
            for u in [0.10f32, 0.25, 0.42, 0.60, 0.78, 0.92] {
                m.screw(&SCREW_STEEL, skin(sx * x, u, upper) + n * 0.0003, n, 0.0042, u * 23.0 + x);
            }
        }
    }
}

/// The cross tubes' saddles and caps under the belly.
pub fn cross_mounts(m: &mut Mesh) {
    for sx in [-1.0f32, 1.0] {
        for d in ext::CROSS_D {
            let x = sx * 0.40;
            m.rbox(&SKID_PAINT, at(x, d, 0.392), Vec3::new(0.070, 0.034, 0.062), 0.010, Quat::IDENTITY);
            for dz in [-0.048f32, 0.048] {
                for dx in [-0.045f32, 0.045] {
                    m.bolt(&STEEL, at(x + dx, d + dz, 0.358), Vec3::NEG_Y, 0.0075);
                }
            }
        }
    }
}

/// One skid's fittings (`sx` -1 left, +1 right): the cross tubes' saddles,
/// the wear shoes, the ground handling wheels' eyes, the plugs at both ends.
pub fn skid(m: &mut Mesh, sx: f32) {
    let (x0, r) = (ext::SKID_X * sx, ext::SKID_R);
    for d in ext::CROSS_D {
        // the saddle: a half shell on the tube and the socket the cross tube stands in
        m.tube(&SKID_PAINT, &[at(x0, d - 0.12, r + 0.006), at(x0, d + 0.12, r + 0.006)], &|_| r + 0.006, 18, true);
        m.lathe(&SKID_PAINT, at(x0 - sx * 0.030, d, r + 0.065), Vec3::new(-sx * 0.75, 0.66, 0.0), &[[0.052, -0.045], [0.052, 0.005], [0.044, 0.030], [0.036, 0.032]], 18, false);
        for dz in [-0.085f32, 0.085] {
            for s in [-1.0f32, 1.0] {
                m.bolt(&STEEL, at(x0 + s * (r + 0.004), d + dz, r + 0.010), Vec3::X * s, 0.0065);
            }
        }
    }
    // the steel shoes under the tube, worn bright, in four lengths
    for (d0, d1) in [(1.84f32, 2.36f32), (2.42, 3.08), (3.14, 3.80), (3.86, 4.52)] {
        m.rbox(&WEAR, at(x0, 0.5 * (d0 + d1), 0.007), Vec3::new(0.026, 0.007, 0.5 * (d1 - d0)), 0.004, Quat::IDENTITY);
        for k in 0..4 {
            let d = d0 + 0.05 + (d1 - d0 - 0.10) * k as f32 / 3.0;
            for s in [-1.0f32, 1.0] {
                m.bolt(&STEEL, at(x0 + s * r * 0.97, d, r * 0.55), Vec3::X * s, 0.0048);
            }
        }
    }
    // the two eye bolts the ground handling wheels hook on
    for d in [3.28f32, 3.78] {
        m.tube(&STEEL, &[at(x0, d, r * 1.9), at(x0, d, r * 1.9 + 0.028)], &|_| 0.010, 10, true);
        m.lathe(&STEEL, at(x0, d, r * 1.9 + 0.040), Vec3::X, &[[0.012, -0.005], [0.020, 0.0], [0.012, 0.005]], 14, true);
    }
    let a = ext::TOE_SWEEP;
    let tip = at(x0, ext::SKID_D[0] - a.sin() * ext::TOE_R, r + (1.0 - a.cos()) * ext::TOE_R);
    m.lathe(&RUBBER, tip, Vec3::new(0.0, a.sin(), -a.cos()), &[[r * 1.03, -0.02], [r * 1.03, 0.010], [r * 0.7, 0.024], [0.0, 0.028]], 18, true);
    m.lathe(&RUBBER, at(x0, ext::SKID_D[1] + 0.24, r + 0.055), Vec3::new(0.0, 0.30, 0.95), &[[r * 1.03, -0.02], [r * 1.03, 0.010], [r * 0.7, 0.022], [0.0, 0.024]], 18, true);
}

/// The lights, the aerials, the steps and the cargo hook on the cabin.
pub fn fittings(b: &mut Builder) {
    let mut m = Mesh::default();
    // the pitot tube on the roof's front edge, on its mast ([TM]: roof mounted)
    let p = at(0.0, 1.20, 2.29);
    m.tube(&STEEL, &[p, p + Vec3::new(0.0, 0.14, -0.03), p + Vec3::new(0.0, 0.165, -0.06), p + Vec3::new(0.0, 0.165, -0.23)], &|t| 0.013 - 0.004 * t, 12, true);
    m.lathe(&CASTING, p, Vec3::Y, &[[0.045, -0.01], [0.045, 0.010], [0.018, 0.024], [0.0, 0.024]], 18, false);
    // the VHF/UHF blade on the roof ([D]: 1.37 to 1.58 m, 2.62 m high)
    let blade = [Vec2::new(1.36, 2.300), Vec2::new(1.60, 2.300), Vec2::new(1.565, 2.625), Vec2::new(1.405, 2.625)];
    m.slab(&PAINTED, &blade.map(|q| Vec2::new(bz(q.x), by(q.y))), &[], Vec3::X * 0.008, Vec3::Z, Vec3::Y, 0.016);
    // the free air thermometer through the roof glass's frame
    m.tube(&STEEL, &[at(0.10, 1.42, 2.29), at(0.10, 1.42, 2.37)], &|_| 0.005, 8, true);
    for sx in [-1.0f32, 1.0] {
        // the position lights: red left, green right, over and under the cabin's sides
        let (id, c) = if sx < 0.0 { (lamp::NAV_RED, [0.9, 0.1, 0.1]) } else { (lamp::NAV_GREEN, [0.1, 0.9, 0.1]) };
        for (d, h) in [(2.36f32, 2.235f32), (2.36, 0.70)] {
            let (p, n) = pod_at(d, h, sx);
            // (a teardrop fairing along the airflow, the glass looking out of its side)
            let q = seat(n);
            m.patch(&PAINTED, 14, 14, false, |u, v| {
                let (a, b) = (u * PI, (v - 0.5) * PI);
                let (z, w) = (-a.cos(), a.sin());
                (p + q * Vec3::new(b.sin() * w * 0.042, b.cos() * w * 0.026 - 0.002, if z < 0.0 { z * 0.055 } else { z * 0.105 }), [u, v], 0.0)
            });
            m.lathe(&STEEL, p, n, &[[0.029, 0.012], [0.029, 0.027], [0.024, 0.029], [0.0, 0.029]], 18, false);
            m.dome(&mt(mat::LAMP, c[0], c[1], c[2]).x(id), p + n * 0.0285, n, 0.0235, 0.026, 14, 0.0);
        }
        // the windscreen wipers: the motor's spindle on the roof's front edge, the arm down over
        // the glass to its blade, parked along the screen's top (photographs)
        let on = |x: f32, d: f32, up: f32| { let (p, n) = pod_th(d, ext::th_at_x(d, x), sx); p + n * up };
        let (a, c) = (on(0.60, 1.150, 0.020), on(0.37, 1.045, 0.022));
        let n0 = pod_th(1.150, ext::th_at_x(1.150, 0.60), sx).1;
        m.lathe(&PAINTED, on(0.60, 1.150, -0.002), n0, &[[0.030, 0.0], [0.028, 0.008], [0.016, 0.012], [0.014, 0.026], [0.0, 0.028]], 18, false);
        m.tube(&GRIP, &[a, on(0.50, 1.085, 0.030), c], &|t| 0.0070 - 0.0025 * t, 8, true);
        m.lathe(&GRIP, c, n0, &[[0.0, -0.010], [0.009, -0.010], [0.009, 0.006], [0.0, 0.008]], 10, false);
        let blade: Vec<Vec3> = (0..=8).map(|i| on(0.15 + 0.44 * i as f32 / 8.0, 1.045, 0.012)).collect();
        m.tube(&GRIP, &blade, &|_| 0.0045, 8, true);
        let edge: Vec<Vec3> = (0..=8).map(|i| on(0.15 + 0.44 * i as f32 / 8.0, 1.045, 0.0045)).collect();
        m.tube(&RUBBER, &edge, &|_| 0.0040, 6, true);
        // the crew's ram air scoops on the roof either side of the aerial
        let (p, n) = pod_th(1.235, ext::th_at_x(1.235, 0.185), sx);
        scoop(&mut m, p, n, 0.072, 0.062, 0.19);
        // the long grab rail along the roof
        let rail: Vec<Vec3> = [1.82f32, 1.85, 2.20, 2.55, 2.58].iter().zip([0.0f32, 0.075, 0.080, 0.075, 0.0]).map(|(&d, up)| { let (p, n) = pod_th(d, ext::th_at_x(d, 0.70), sx); p + n * up }).collect();
        m.tube(&PAINTED, &rail, &|_| 0.0105, 10, true);
        for d in [1.82f32, 2.20, 2.58] {
            let (p, n) = pod_th(d, ext::th_at_x(d, 0.70), sx);
            m.lathe(&PAINTED, p, n, &[[0.030, -0.003], [0.030, 0.004], [0.015, 0.008]], 16, false);
            if d == 2.20 {
                m.tube(&PAINTED, &[p, p + n * 0.080], &|_| 0.0085, 8, true);
            }
            for s in [-1.0f32, 1.0] {
                m.screw(&SCREW_PAINT, p + n * 0.0040 + seat(n) * Vec3::X * s * 0.022, n, 0.0042, d + s);
            }
        }
        // the crew's step under each crew door, and the passenger step along the cabin
        let (p, _) = pod_at(1.25, 0.72, sx);
        m.tube(&SKID_PAINT, &[p - Vec3::X * sx * 0.02, p + Vec3::new(sx * 0.10, -0.16, 0.0), p + Vec3::new(sx * 0.10, -0.16, 0.18), p + Vec3::new(-sx * 0.02, 0.0, 0.18)], &|_| 0.011, 10, true);
    }
    // the static discharge and the tie-down ring on the nose
    m.tube(&STEEL, &[at(0.0, 0.50, 0.585), at(0.0, 0.50, 0.545)], &|_| 0.009, 10, true);
    m.lathe(&STEEL, at(0.0, 0.50, 0.530), Vec3::X, &[[0.011, -0.005], [0.020, 0.0], [0.011, 0.005]], 14, true);
    // the centre post's and the nose's battery door: hinged on top, its catches
    for sx in [-1.0f32, 1.0] {
        for d in [0.16f32, 0.30, 0.44] {
            let (p, n) = pod_th(d, ext::th_at_x(d, 0.24), sx);
            m.lathe(&PAINTED, p, n, &[[0.009, 0.0], [0.009, 0.0015], [0.0, 0.0022]], 12, false);
        }
    }
    b.fixed("roof and cabin fittings", G_FUSE, m);

    let mut u = Mesh::default();
    // the landing light (fixed, left of the middle) and the searchlight (right), under the nose ([TM] fig. 2-1)
    for (x, d, lit) in [(-0.22f32, 1.36f32, true), (0.22, 1.36, true)] {
        let h = ext::sec(&ext::POD, d).bot + 0.012;
        let n = Vec3::new(0.0, -0.80, -0.60);
        u.lathe(&CASTING, at(x, d, h), Vec3::NEG_Y, &[[0.112, -0.01], [0.112, 0.010], [0.098, 0.016], [0.0, 0.016]], 26, false);
        // (swung down out of its well: the whole lamp clear of the skin, its back in the well)
        u.lathe(&DARK, at(x, d, h - 0.085), n, &[[0.0, -0.112], [0.034, -0.110], [0.060, -0.085], [0.086, -0.035], [0.094, -0.006], [0.092, 0.006], [0.082, 0.008]], 26, true);
        if lit {
            u.disc(&mt(mat::LAMP, 0.95, 0.95, 0.9).x(lamp::LANDING), at(x, d, h - 0.085) + n * 0.0075, n, Vec3::Z, 0.0825, 26);
        }
    }
    // the cargo hook under the CG in its well ([TM]: FS 137.55)
    let c = at(0.0, 3.68, 0.4045);
    u.lathe(&DARK, c, Vec3::NEG_Y, &[[0.15, -0.002], [0.15, 0.004], [0.0, 0.004]], 30, false);
    u.tube(&STEEL, &[c, c - Vec3::Y * 0.09], &|_| 0.022, 14, true);
    u.rbox(&CASTING, c - Vec3::Y * 0.115, Vec3::new(0.028, 0.040, 0.045), 0.010, Quat::IDENTITY);
    u.tube(&STEEL, &[c + Vec3::new(0.0, -0.14, 0.035), c + Vec3::new(0.0, -0.185, 0.030), c + Vec3::new(0.0, -0.190, -0.020), c + Vec3::new(0.0, -0.160, -0.040)], &|_| 0.011, 10, true);
    // the drains, the FM homing aerials, the radar altimeter's plates
    for (x, d) in [(-0.16f32, 2.95f32), (0.16, 2.95), (0.0, 4.10), (0.30, 4.55)] {
        let h = ext::sec(&ext::POD, d).bot;
        u.tube(&STEEL, &[at(x, d, h + 0.02), at(x, d + 0.012, h - 0.035)], &|_| 0.007, 8, true);
    }
    for d in [2.45f32, 2.75] {
        let h = ext::sec(&ext::POD, d).bot;
        u.rbox(&mt(mat::SATIN, 0.60, 0.60, 0.57), at(-0.28, d, h + 0.004), Vec3::new(0.075, 0.006, 0.075), 0.003, Quat::IDENTITY);
    }
    b.fixed("belly fittings", G_FUSE, u);
    // the tail's own: a static wick each side of the elevator would go here; the tail light is on the fin
    let mut t = Mesh::default();
    for sx in [-1.0f32, 1.0] {
        let (p, n) = boom_th(7.05, 2.35, sx);
        t.lathe(&STEEL, p, n, &[[0.030, 0.0], [0.030, 0.0018], [0.0, 0.0024]], 18, false);
    }
    let k = b.fixed("boom fittings", G_TAIL, t);
    b.role(k, Role::TailCone);
}
