//! The fuselage: the skin from the radome to the tail cone, the belly
//! fairing with its fillet up to the fuselage's side, the flight deck
//! section's shell, glazing and window seals, the sixteen passenger doors
//! and three cargo doors, both cabin window rows, the main gear bays' walls
//! and roofs inside the fairing, the nose gear's well, and what stands on
//! the skin: probes, antennas, drain masts, outflow valves, lights.
//!
//! Shapes and places [AC = Airbus, *A380 Aircraft Characteristics*, rev.
//! Dec 01/25, see dims.rs; PDF pages]:
//! - Doors: M1-M5, U1-U3 and the cargo doors at the AC's stations (dims),
//!   their outlines rounded rectangles round the published 1.07 x 1.90 m
//!   openings; the corner radius, the door windows and handles [est, from
//!   photographs of A380 doors].
//! - Antennas and probes: AC p97 (2-11-0, "Antennas and Probes Location"),
//!   read off the side views (one pixel there is 3 cm) [der]: GPS 9.1/9.4 m
//!   and TCAS 11.8/13.7 m on the crown, VHF 1 15.9 m and VHF 3 31.4 m
//!   blades, the SATCOM fairing 17.4-19.1 m, ADF 1/2 about 28.7/30.1 m (put
//!   a metre forward here, clear of the beacon), the ELT 52.9 m; under the
//!   belly TCAS 2 8.05 m, DME 1 9.9 m, TCAS 1 11.2 m, DME 2 12.3 m, VHF 2
//!   16.3 m, the marker 17.1 m, the radio altimeters 47.6-51.3 m; on the
//!   nose the multifunction probes MFP 1 (left) and MFP 2, 3 (right) at
//!   3.3 m, 5.1-5.5 m up, the standby pitot (left) and standby static ports,
//!   the side-slip vanes SSA 1 (left), 2 and 3 (right) behind the radome, the
//!   ice detectors at 3.7 m, 6.2 m up, the integrated static probes ISP x3 a
//!   side at 9.2-9.5 m, 3.3 m up. Their shapes, and the drain masts, outflow
//!   valves and the wing scan lights, are estimates from photographs.
//! - Lights: the red beacons (dims BEACON_TOP, BEACON_BOTTOM), the landing
//!   lights in the belly fairing's nose either side (dims LANDING_LIGHT), the
//!   white tail light and a strobe on the tail cone [est].
//! - The belly fairing: dims's section (`fair_pt`) wherever it has grown to
//!   most of its section, a fillet from its upper edge up to the fuselage's
//!   side at `J_H` [est, from photographs: the wing-body fairing wraps the
//!   wing root's trailing edge], blending into the fuselage over its ends.
//! - APU: the exhaust at the tail cone's tip (dims APU_EXHAUST), the access
//!   doors underneath between FR112 and FR117 (AC p67: about 63.5-66.8 m
//!   [der]), the air intake on the right [est].
use super::*;
use glam::{Mat3, Quat};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

// ---------------------------------------------------------------- how the skin is sampled

/// Points round each half section: from the crown to the belly fairing's
/// join (`NT_UP` segments), and from there to the keel (`NT_LO`). Every part
/// of the skin is sampled the same way, so their edges meet exactly.
pub(super) const NT_UP: usize = 72;
pub(super) const NT_LO: usize = 40;
/// Where the belly fairing's fillet meets the fuselage's side (height) [est].
pub(super) const J_H: f32 = 4.45;
/// Of the `NT_LO` segments under the join, how many are the fillet.
const NF_FILLET: usize = 12;

/// The section angle of the fairing's join at station z (fore and aft of the
/// fairing, its end stations', so the sampling carries on unchanged).
pub(super) fn th_split(z: f32) -> f32 {
    let d = (z + ZN).clamp(FAIRING_D[0], FAIRING_D[1]);
    fuse_th(bz(d), by(J_H))
}
/// The angle of the k-th point round the half section whose join is at `s`.
fn th_k(s: f32, k: usize) -> f32 {
    if k <= NT_UP {
        s * k as f32 / NT_UP as f32
    } else {
        s + (PI - s) * (k - NT_UP) as f32 / NT_LO as f32
    }
}
/// How far the fairing stands out of the fuselage at station z (0 where it
/// is the fuselage's skin, 1 where it is dims's section).
pub(super) fn fair_g(z: f32) -> f32 {
    smoothstep(0.35, 0.85, fair_fill(z))
}
fn bez(p: [Vec3; 4], t: f32) -> Vec3 {
    let u = 1.0 - t;
    p[0] * (u * u * u) + p[1] * (3.0 * u * u * t) + p[2] * (3.0 * u * t * t) + p[3] * (t * t * t)
}
/// The k-th point (0 the fillet's join on the fuselage, `NT_LO` the keel) of
/// the belly fairing's right half at station z, `s` = `th_split(z)`.
pub(super) fn belly_pt(z: f32, s: f32, k: usize) -> Vec3 {
    let f = fuse_pt(z, th_k(s, NT_UP + k));
    let g = fair_g(z);
    if g <= 0.0 {
        return f;
    }
    let raw = if k <= NF_FILLET {
        let j = fuse_pt(z, s);
        let tj = (fuse_pt(z, s + 0.01) - fuse_pt(z, s - 0.01)).normalize();
        let e = fair_pt(z, 0.0);
        let h = (j.y - e.y).max(0.05);
        bez([j, j + tj * (0.35 * h), e + Vec3::Y * (0.5 * h), e], k as f32 / NF_FILLET as f32)
    } else {
        fair_pt(z, (k - NF_FILLET) as f32 / (NT_LO - NF_FILLET) as f32)
    };
    f.lerp(raw, g)
}
/// The fairing's fillet's height over (z, |x|) where it is there (the lowest
/// crossing): what the bays' roofs must stay under.
pub(super) fn fillet_y(z: f32, x: f32) -> Option<f32> {
    let s = th_split(z);
    let pts: Vec<Vec3> = (0..=NF_FILLET + 4).map(|k| belly_pt(z, s, k)).collect();
    let mut best: Option<f32> = None;
    for w in pts.windows(2) {
        let (a, c) = (w[0], w[1]);
        if (a.x - x) * (c.x - x) <= 0.0 && (c.x - a.x).abs() > 1e-5 {
            let y = a.y + (c.y - a.y) * (x - a.x) / (c.x - a.x);
            best = Some(best.map_or(y, |b: f32| b.min(y)));
        }
    }
    best
}

/// Station spacing: fine round the nose and the tail cone's tip, coarser
/// along the constant section.
fn step(d: f32) -> f32 {
    if d < 0.5 {
        0.03
    } else if d < 1.6 {
        0.06
    } else if d < 6.6 {
        0.08
    } else if (24.0..40.0).contains(&d) {
        0.5
    } else if d < 56.0 {
        0.25
    } else if d < 71.5 {
        0.2
    } else {
        0.06
    }
}
fn stations_v(d0: f32, d1: f32) -> Vec<f32> {
    let mut v = Vec::new();
    let mut d = d0;
    while d < d1 - 1e-4 {
        v.push(d);
        d += step(d);
    }
    v.push(d1);
    v
}

/// The fuselage skin between stations, both halves; `upper` stops it at
/// the fairing's join. uv = (z, arc length from the crown).
fn skin(ds: &[f32], upper: bool, m: &Mat) -> Mesh {
    let nk = if upper { NT_UP } else { NT_UP + NT_LO };
    let rows: Vec<Vec<SP>> = ds
        .iter()
        .map(|&d| {
            let z = bz(d);
            let s = th_split(z);
            let mut arc = 0.0;
            let mut prev = fuse_pt(z, 0.0);
            (0..=nk)
                .map(|k| {
                    let p = fuse_pt(z, th_k(s, k));
                    arc += (p - prev).length();
                    prev = p;
                    (p, [z, arc], 0.0)
                })
                .collect()
        })
        .collect();
    let mut r = Mesh::default();
    r.grid(m, &rows, false, false);
    both_sides(r)
}

/// The belly fairing, both halves.
fn belly(ds: &[f32], m: &Mat) -> Mesh {
    let rows: Vec<Vec<SP>> = ds
        .iter()
        .map(|&d| {
            let z = bz(d);
            let s = th_split(z);
            let mut arc = 0.0;
            let mut prev = fuse_pt(z, 0.0);
            for k in 1..=NT_UP {
                let q = fuse_pt(z, th_k(s, k));
                arc += (q - prev).length();
                prev = q;
            }
            (0..=NT_LO)
                .map(|k| {
                    let p = belly_pt(z, s, k);
                    arc += (p - prev).length();
                    prev = p;
                    (p, [z, arc], 0.0)
                })
                .collect()
        })
        .collect();
    let mut r = Mesh::default();
    r.grid(m, &rows, false, false);
    both_sides(r)
}

// ---------------------------------------------------------------- things on the skin

/// A rounded rectangle (half sizes, corner radius) as an outline,
/// counter-clockwise in (d, h): `n` segments a corner, `eh` / `ev` more
/// points along the horizontal / vertical sides.
pub(super) fn rrect(hw: f32, hh: f32, r: f32, n: usize, eh: usize, ev: usize) -> Vec<Vec2> {
    let r = r.min(hw * 0.999).min(hh * 0.999);
    let c = [(hw - r, hh - r), (r - hw, hh - r), (r - hw, r - hh), (hw - r, r - hh)];
    let mut v = Vec::new();
    for i in 0..4 {
        let a0 = i as f32 * FRAC_PI_2;
        for k in 0..=n {
            let a = a0 + FRAC_PI_2 * k as f32 / n as f32;
            v.push(Vec2::new(c[i].0 + r * a.cos(), c[i].1 + r * a.sin()));
        }
        let a1 = (i + 1) as f32 * FRAC_PI_2;
        let p0 = *v.last().unwrap();
        let j = (i + 1) % 4;
        let p1 = Vec2::new(c[j].0 + r * a1.cos(), c[j].1 + r * a1.sin());
        let e = if i % 2 == 0 { eh } else { ev };
        for k in 1..=e {
            v.push(p0.lerp(p1, k as f32 / (e + 1) as f32));
        }
    }
    v
}

/// A point on the skin's right side at (d, h), `off` out along its normal,
/// with the normal and the arc length from the crown.
pub(super) fn side_at(d: f32, h: f32, off: f32) -> (Vec3, Vec3) {
    on_side(bz(d), by(h), 1.0, off)
}
/// The skin's frame there as a rotation: local X forward along the skin,
/// Y up it, Z out of it.
pub(super) fn skin_quat(n: Vec3) -> Quat {
    let up = (Vec3::Y - n * n.y).normalize_or_zero();
    let fwd = up.cross(n);
    Quat::from_mat3(&Mat3::from_cols(fwd, up, n))
}

/// Rings of an outline (offsets in (d, h)) round `c` on the right side of
/// the skin, scaled by `scales`, `off` out; a grid made of them that faces
/// out of the skin. `uv` gives each point's surface coordinates.
fn side_rings(m: &mut Mesh, mat: &Mat, c: Vec2, rings: &[(&[Vec2], f32, f32)], uv: &dyn Fn(Vec3) -> [f32; 2]) {
    let rows: Vec<Vec<SP>> = rings
        .iter()
        .map(|(ol, sc, off)| {
            let mut row: Vec<SP> = ol
                .iter()
                .map(|o| {
                    let (p, _) = side_at(c.x + o.x * sc, c.y + o.y * sc, *off);
                    (p, uv(p), 0.0)
                })
                .collect();
            row.push(row[0]);
            row
        })
        .collect();
    let (_, n) = side_at(c.x, c.y, 0.0);
    faced_grid(m, mat, rows, n, true);
}
/// A grid whose faces turn towards `out` (tested on its middle).
fn faced_grid(m: &mut Mesh, mat: &Mat, rows: Vec<Vec<SP>>, out: Vec3, wrap: bool) {
    let (nr, nc) = (rows.len(), rows[0].len());
    let i = nr / 2;
    let j = nc / 3;
    let (a, b) = (i.saturating_sub(1), (i + 1).min(nr - 1));
    let (c, d) = (j.saturating_sub(1), (j + 1).min(nc - 1));
    let n = (rows[b][j].0 - rows[a][j].0).cross(rows[i][d].0 - rows[i][c].0);
    m.grid(mat, &rows, wrap, n.dot(out) < 0.0);
}

/// Arc length from the crown at station z to angle th, as a table.
struct ArcTab {
    z: f32,
    a: Vec<f32>,
}
impl ArcTab {
    const N: usize = 96;
    fn new(z: f32) -> Self {
        let mut a = vec![0.0];
        let mut prev = fuse_pt(z, 0.0);
        for k in 1..=Self::N {
            let q = fuse_pt(z, PI * k as f32 / Self::N as f32);
            a.push(a[k - 1] + (q - prev).length());
            prev = q;
        }
        Self { z, a }
    }
    /// The skin's uv at a point near its station: (z, arc).
    fn uv(&self, p: Vec3) -> [f32; 2] {
        let th = fuse_th(self.z, p.y);
        let t = (th / PI * Self::N as f32).clamp(0.0, Self::N as f32 - 1e-3);
        let i = t as usize;
        [p.z, self.a[i] + (self.a[i + 1] - self.a[i]) * (t - i as f32)]
    }
}

/// A rounded window pane with its frame, flush on the right side at (d, h).
#[allow(clippy::too_many_arguments)]
fn pane(m: &mut Mesh, d: f32, h: f32, hw: f32, hh: f32, r: f32, frame: f32, off: f32, glass: &Mat, rim: &Mat) {
    let ol = rrect(hw, hh, r, 4, 1, 2);
    let big = rrect(hw + frame, hh + frame, r + frame, 4, 1, 2);
    let c = Vec2::new(d, h);
    let no = |_: Vec3| [0.0, 0.0];
    side_rings(m, glass, c, &[(&ol, 0.0, off), (&ol, 0.6, off), (&ol, 1.0, off)], &no);
    side_rings(m, rim, c, &[(&ol, 1.0, off + 0.0005), (&big, 1.0, off - 0.0015)], &no);
}

/// A seam line round an outline: a dark strip just proud of the skin.
fn seam(m: &mut Mesh, c: Vec2, ol: &[Vec2], ol_out: &[Vec2], off: f32) {
    let no = |_: Vec3| [0.0, 0.0];
    side_rings(m, &SEAM, c, &[(ol, 1.0, off), (ol_out, 1.0, off)], &no);
}
/// The skin's seams and the dark gap round a door or panel.
const SEAM: Mat = mt(mat::BLACK, 0.035, 0.036, 0.04);
/// Cabin and door windows: the dark tinted pane, and the window's grey reveal.
const PANE: Mat = mt(mat::PAINT, 0.012, 0.016, 0.022);
const REVEAL: Mat = mt(mat::PAINT, 0.16, 0.165, 0.17);
/// Clear lenses that do not light (logo, wing scan).
const LENS: Mat = mt(mat::PAINT, 0.55, 0.56, 0.55);

/// A door's outer panel on the right side round (d, h) with its outline,
/// standing `PROUD` out of the skin, its edge, the seam round it; uv as the
/// skin's.
const PROUD: f32 = 0.004;
fn door_panel(m: &mut Mesh, c: Vec2, hw: f32, hh: f32, r: f32) {
    let ol = rrect(hw, hh, r, 6, 3, 6);
    let tab = ArcTab::new(bz(c.x));
    let uv = |p: Vec3| tab.uv(p);
    side_rings(m, &SKIN.pat(pat::FUSE), c, &[(&ol, 0.0, PROUD), (&ol, 0.3, PROUD), (&ol, 0.6, PROUD), (&ol, 0.85, PROUD), (&ol, 1.0, PROUD)], &uv);
    // its edge, down into the frame
    let no = |_: Vec3| [0.0, 0.0];
    side_rings(m, &SEAM, c, &[(&ol, 1.0, -0.02), (&ol, 1.0, PROUD)], &no);
    let out = rrect(hw + 0.012, hh + 0.012, r + 0.012, 6, 3, 6);
    seam(m, c, &ol, &out, 0.0015);
}

/// Small parts' material on the doors: the flush handles' dark recesses and their grey flaps.
const HANDLE: Mat = mt(mat::SATIN, 0.30, 0.31, 0.32);

/// A passenger door (right side; the left is its mirror image): the plug
/// door's panel round the 1.07 x 1.90 m opening [pub AC p56], its window,
/// the flush handle and the arming indicator's small window below it, the
/// assist handle's cover and the rain gutter over it [est].
fn passenger_door(d: f32, sill: f32) -> (Mesh, Vec3) {
    let mut m = Mesh::default();
    let (hw, hh) = (DOOR_W * 0.5 + 0.02, DOOR_H * 0.5 + 0.02);
    let c = Vec2::new(d, sill + DOOR_H * 0.5);
    door_panel(&mut m, c, hw, hh, 0.17);
    // the window, high in the door [est: about 0.20 x 0.26 m]
    pane(&mut m, d, c.y + 0.43, 0.10, 0.13, 0.06, 0.02, PROUD + 0.002, &PANE, &REVEAL);
    // the flush handle: its recess and the flap in it
    let (p, n) = side_at(d, c.y + 0.02, PROUD);
    let q = skin_quat(n);
    m.rbox(&SEAM, p, Vec3::new(0.20, 0.06, 0.003), 0.01, q);
    m.rbox(&HANDLE, p + n * 0.002, Vec3::new(0.18, 0.045, 0.003), 0.01, q);
    // the slide-armed indicator's small window and the vent flap below
    let (p, n) = side_at(d - 0.18, c.y - 0.12, PROUD);
    m.rbox(&PANE, p, Vec3::new(0.025, 0.018, 0.002), 0.006, skin_quat(n));
    let (p, n) = side_at(d, sill + 0.30, PROUD);
    m.rbox(&SEAM, p, Vec3::new(0.10, 0.05, 0.002), 0.008, skin_quat(n));
    m.rbox(&HANDLE, p + n * 0.001, Vec3::new(0.09, 0.04, 0.002), 0.008, skin_quat(n));
    // the rain gutter over the door: a thin curved lip
    let pts: Vec<Vec3> = (0..=10)
        .map(|k| {
            let u = k as f32 / 10.0 * 2.0 - 1.0;
            side_at(d + u * (hw + 0.08), c.y + hh + 0.07 - 0.04 * u * u, 0.008).0
        })
        .collect();
    m.tube(&SKIN, &pts, &|_| 0.008, 6, true);
    // (the hinge is on its forward edge: the door swings out and forward)
    let hinge = side_at(d - hw, c.y, 0.0).0;
    (m, hinge)
}

/// A cargo door (right side) between d0..d1 and h0..h1: hinged along its top
/// edge [pub AC p316: they open upward], its latches' row along the sill,
/// the handle and the view port [est].
fn cargo_door(dd: [f32; 4]) -> (Mesh, Vec3) {
    let [d0, d1, h0, h1] = dd;
    let mut m = Mesh::default();
    let c = Vec2::new((d0 + d1) * 0.5, (h0 + h1) * 0.5);
    let (hw, hh) = ((d1 - d0) * 0.5, (h1 - h0) * 0.5);
    door_panel(&mut m, c, hw, hh, 0.12);
    // the latch row along its lower edge, the hinge line along the top
    let n_latch = ((d1 - d0) / 0.38).round().max(2.0) as usize;
    for k in 0..n_latch {
        let d = d0 + 0.20 + (d1 - d0 - 0.40) * k as f32 / (n_latch - 1) as f32;
        let (p, n) = side_at(d, h0 + 0.07, PROUD);
        m.rbox(&HANDLE, p, Vec3::new(0.035, 0.022, 0.003), 0.006, skin_quat(n));
    }
    let pts: Vec<Vec3> = (0..=12).map(|k| side_at(d0 + 0.15 + (d1 - d0 - 0.3) * k as f32 / 12.0, h1 - 0.05, PROUD + 0.001).0).collect();
    m.tube(&SEAM, &pts, &|_| 0.004, 4, true);
    // the handle's flap, and a small view port
    let (p, n) = side_at(c.x, h0 + 0.32, PROUD);
    m.rbox(&SEAM, p, Vec3::new(0.16, 0.06, 0.003), 0.01, skin_quat(n));
    m.rbox(&HANDLE, p + n * 0.002, Vec3::new(0.145, 0.047, 0.003), 0.01, skin_quat(n));
    if d1 - d0 > 2.0 {
        pane(&mut m, c.x - hw * 0.55, c.y + hh * 0.35, 0.05, 0.05, 0.05, 0.012, PROUD + 0.002, &PANE, &REVEAL);
    }
    let hinge = side_at(c.x, h1, 0.0).0;
    (m, hinge)
}

/// A blade antenna on the skin at p (normal n), swept back, its chord along
/// `fwd`: height h, root chord c [est: the A380's are swept blades].
fn blade(m: &mut Mesh, p: Vec3, n: Vec3, fwd: Vec3, h: f32, c: f32, mat: &Mat) {
    let n = n.normalize();
    let ax = (-fwd - n * (-fwd).dot(n)).normalize();
    let side = n.cross(ax);
    let pts = [Vec2::new(-c * 0.5, -0.01), Vec2::new(c * 0.5, -0.01), Vec2::new(c * 0.5, 0.0), Vec2::new(c * 0.42 + h * 0.75, h), Vec2::new(c * 0.12 + h * 0.75, h)];
    m.slab(mat, &pts, &[], p + side * 0.008, ax, n, 0.016);
    m.rbox(mat, p + ax * (c * 0.05), Vec3::new(0.022, 0.006, c * 0.6), 0.005, Quat::from_mat3(&Mat3::from_cols(side, n, ax)));
}
/// A low streamlined housing (TCAS, ADF, SATCOM, GPS) on the skin at p.
fn housing(m: &mut Mesh, p: Vec3, n: Vec3, l: f32, w: f32, h: f32, mat: &Mat) {
    let mut q = Mesh::default();
    let prof: Vec<[f32; 2]> = (0..=10).map(|k| { let t = k as f32 / 10.0; let a = t * PI; [0.5 * a.sin().max(0.0).powf(0.6), t - 0.5] }).collect();
    q.lathe(mat, Vec3::ZERO, Vec3::Z, &prof, 20, true);
    for v in &mut q.v {
        let s = Vec3::from(v.pos);
        v.pos = [s.x * w, (s.y * h * 2.0).max(-0.01), s.z * l];
        let nn = Vec3::from(v.nrm);
        v.nrm = Vec3::new(nn.x / w, nn.y / (2.0 * h), nn.z / l).normalize().into();
    }
    let up = n.normalize();
    let ax = (Vec3::Z - up * up.z).normalize();
    let side = up.cross(ax);
    q.transform(0, glam::Mat4::from_rotation_translation(Quat::from_mat3(&Mat3::from_cols(side, up, ax)), p));
    m.append(&q);
}

/// A probe on the skin at p (normal n): base plate, strut out, tube forward.
fn pitot(m: &mut Mesh, p: Vec3, n: Vec3, out: f32, len: f32, r: f32) {
    let probe = mt(mat::STEEL, 0.45, 0.45, 0.47);
    m.lathe(&ALU, p, n, &[[0.06, 0.0], [0.06, 0.006], [0.045, 0.012], [0.0, 0.012]], 16, false);
    let tip = p + n * out;
    m.tube(&probe, &[p + n * 0.01 - Vec3::Z * 0.03, tip + Vec3::Z * 0.02, tip - Vec3::Z * len], &|t| r * (1.4 - 0.5 * t), 10, true);
}

pub(super) fn fuselage(b: &mut Builder) {
    let skin_m = SKIN.pat(pat::FUSE);

    // ---- the skin: body (to the tail cone's break), the tail cone
    let mut body = skin(&stations_v(D_DECK, FAIRING_D[0]), false, &skin_m);
    body.append(&skin(&stations_v(FAIRING_D[0], FAIRING_D[1]), true, &skin_m));
    body.append(&skin(&stations_v(FAIRING_D[1], D_CONE), false, &skin_m));
    let mut cone = skin(&stations_v(D_CONE, D_TAIL), false, &skin_m);
    // right-side details, mirrored at the end, and the centreline ones
    let mut r = Mesh::default();
    let mut rc = Mesh::default();
    let mut cl = Mesh::default();

    // ---- the cabin windows, main and upper deck, skipping the doors
    for (h, (d0, d1), deck_doors) in [(MAIN_WIN_H, (MAIN_WIN_D[0], MAIN_WIN_D[1]), &MAIN_DOORS[..]), (UPPER_WIN_H, (UPPER_WIN_D[0], UPPER_WIN_D[1]), &UPPER_DOORS[..])] {
        let n = ((d1 - d0) / WIN_PITCH).floor() as usize;
        for k in 0..=n {
            let d = d0 + k as f32 * WIN_PITCH;
            if deck_doors.iter().any(|&dd| (d - dd).abs() < DOOR_W * 0.5 + 0.30) {
                continue;
            }
            let into = if d < D_CONE { &mut r } else { &mut rc };
            pane(into, d, h, WIN_SIZE[0] * 0.5, WIN_SIZE[1] * 0.5, 0.09, 0.018, 0.002, &PANE, &REVEAL);
        }
    }

    // ---- the passenger doors, M1-M5 and U1-U3 a side
    const NAMES: [[&str; 2]; 8] = [
        ["left M1 door", "right M1 door"],
        ["left M2 door", "right M2 door"],
        ["left M3 door", "right M3 door"],
        ["left M4 door", "right M4 door"],
        ["left M5 door", "right M5 door"],
        ["left U1 door", "right U1 door"],
        ["left U2 door", "right U2 door"],
        ["left U3 door", "right U3 door"],
    ];
    for (k, (d, sill)) in MAIN_DOORS.iter().map(|&d| (d, MAIN_DECK_H)).chain(UPPER_DOORS.iter().map(|&d| (d, UPPER_DECK_H))).enumerate() {
        let (m, hinge) = passenger_door(d, sill);
        b.pair(NAMES[k], [G_FUSE, G_FUSE], m, |_| Anim::Fixed, hinge, Vec3::Y, [None, None]);
    }
    // ---- the cargo doors, right side
    for (dd, name) in [(FWD_CARGO_DOOR, "forward cargo door"), (AFT_CARGO_DOOR, "aft cargo door"), (BULK_CARGO_DOOR, "bulk cargo door")] {
        let (m, hinge) = cargo_door(dd);
        b.add(name, G_FUSE, m, Anim::Fixed, hinge, Vec3::Z, None);
    }

    // ---- access panels' seams: the avionics bay's under the M1 doors, the
    // potable water and waste service panels aft [est]
    for (d, h, hw, hh) in [(6.15f32, 3.15f32, 0.20f32, 0.24f32), (49.9, 3.55, 0.16, 0.14), (52.4, 4.0, 0.16, 0.14)] {
        let ol = rrect(hw, hh, 0.04, 3, 1, 1);
        let out = rrect(hw + 0.008, hh + 0.008, 0.048, 3, 1, 1);
        seam(&mut r, Vec2::new(d, h), &ol, &out, 0.0012);
    }

    // ---- probes and sensors on the forward fuselage (the deck section's are there)
    // the integrated static probes, three a side [der AC p97]
    for (d, h) in [(9.2f32, 3.38f32), (9.45, 3.38), (9.32, 3.22)] {
        let (p, n) = side_at(d, h, 0.0);
        pitot(&mut r, p, n, 0.07, 0.07, 0.008);
    }
    // the outflow valves: two forward, two aft, low on the sides [est]
    for (d, h) in [(7.9f32, 2.95f32), (52.3, 3.75)] {
        let (p, n) = side_at(d, h, 0.0);
        let q = skin_quat(n);
        r.rbox(&SEAM, p, Vec3::new(0.24, 0.13, 0.004), 0.02, q);
        for k in 0..4 {
            r.rbox(&mt(mat::SATIN, 0.32, 0.32, 0.33), p + n * 0.006 + (q * Vec3::X) * (-0.17 + k as f32 * 0.113), Vec3::new(0.045, 0.11, 0.004), 0.004, q * Quat::from_rotation_y(0.35));
        }
    }
    // the wing scan lights, over the wing's root ahead of the leading edge [est]
    {
        let (p, n) = side_at(17.75, 6.95, 0.0);
        let q = skin_quat(n);
        r.rbox(&SKIN, p, Vec3::new(0.09, 0.05, 0.02), 0.015, q);
        r.disc(&LENS, p + n * 0.021, (n + q * Vec3::X * -0.4).normalize(), Vec3::Y, 0.035, 14);
    }

    // ---- on the crown: GPS, TCAS, VHF, SATCOM, ADF, the beacon, ELT
    let ant = SKIN;
    let crown = |d: f32| Vec3::new(0.0, sec(bz(d)).top, bz(d));
    for d in [9.1f32, 9.4] {
        housing(&mut cl, crown(d), Vec3::Y, 0.16, 0.12, 0.03, &ant);
    }
    for d in [11.8f32, 13.7] {
        housing(&mut cl, crown(d), Vec3::Y, 0.42, 0.20, 0.035, &ant);
    }
    blade(&mut cl, crown(15.9), Vec3::Y, Vec3::NEG_Z, 0.30, 0.32, &ant);
    housing(&mut cl, crown(18.25), Vec3::Y, 1.75, 0.62, 0.13, &ant);
    for d in [28.3f32, 29.3] {
        housing(&mut cl, crown(d), Vec3::Y, 0.55, 0.36, 0.045, &ant);
    }
    blade(&mut cl, crown(31.4), Vec3::Y, Vec3::NEG_Z, 0.30, 0.32, &ant);
    let beacon = mt(mat::LAMP, 0.9, 0.06, 0.03).x(lamp::BEACON);
    let top = crown(BEACON_TOP.z + ZN);
    cl.lathe(&SKIN, top, Vec3::Y, &[[0.14, 0.0], [0.14, 0.02], [0.11, 0.03]], 20, false);
    cl.lathe(&beacon, top + Vec3::Y * 0.025, Vec3::Y, &[[0.095, 0.0], [0.095, 0.04], [0.07, 0.10], [0.0, 0.12]], 16, true);
    blade(&mut rc, Vec3::new(0.0, sec(bz(52.9)).top, bz(52.9)), Vec3::Y, Vec3::NEG_Z, 0.12, 0.16, &ant);

    // ---- under the belly: TCAS, DME, VHF 2, the marker, the radio altimeters, drain masts
    let keel = |d: f32| Vec3::new(0.0, sec(bz(d)).bot, bz(d));
    for d in [8.05f32, 11.2] {
        housing(&mut cl, keel(d), Vec3::NEG_Y, 0.42, 0.20, 0.035, &ant);
    }
    for d in [9.9f32, 12.3] {
        blade(&mut cl, keel(d), Vec3::NEG_Y, Vec3::NEG_Z, 0.11, 0.14, &ant);
    }
    blade(&mut cl, keel(16.3), Vec3::NEG_Y, Vec3::NEG_Z, 0.30, 0.32, &ant);
    cl.rbox(&mt(mat::SATIN, 0.30, 0.31, 0.30), keel(17.1) - Vec3::Y * 0.003, Vec3::new(0.12, 0.006, 0.18), 0.005, Quat::IDENTITY);
    for d in [47.9f32, 48.7, 49.5] {
        let p = keel(d);
        let n = fuse_n(bz(d), PI - 0.001);
        cl.rbox(&mt(mat::SATIN, 0.28, 0.29, 0.28), p + n * 0.003, Vec3::new(0.11, 0.004, 0.11), 0.004, Quat::from_rotation_arc(Vec3::NEG_Y, n));
    }
    // drain masts: forward and aft of the fairing, small swept blades [est]
    for d in [14.6f32, 50.6] {
        let p = keel(d) + Vec3::X * 0.35;
        let pts = [Vec2::new(-0.06, 0.0), Vec2::new(0.07, 0.0), Vec2::new(0.13, -0.17), Vec2::new(0.07, -0.18)];
        cl.slab(&mt(mat::PAINT, 0.62, 0.63, 0.62), &pts, &[], Vec3::new(0.35 + 0.01, p.y + 0.02, p.z), Vec3::Z, Vec3::Y, 0.02);
        cl.tube(&SEAM, &[Vec3::new(0.35, p.y - 0.165, p.z + 0.10), Vec3::new(0.35, p.y - 0.17, p.z + 0.14)], &|_| 0.006, 6, true);
    }

    // ---- the tail cone: the APU's exhaust, its intake, its doors; the tail light and strobe
    let tip = Vec3::new(0.0, APU_EXHAUST.y, bz(D_TAIL));
    rc.lathe(&EXHAUST_MAT, tip, Vec3::Z, &[[0.31, -0.10], [0.305, 0.0], [0.29, 0.025], [0.27, 0.02], [0.26, -0.5]], 28, false);
    rc.disc(&DARK, tip - Vec3::Z * 0.45, Vec3::Z, Vec3::Y, 0.27, 24);
    // the exhaust's inner cone
    rc.lathe(&EXHAUST_MAT, tip - Vec3::Z * 0.44, Vec3::Z, &[[0.10, 0.0], [0.07, 0.18], [0.0, 0.24]], 16, true);
    // the intake on the right [est], its ram door shut
    {
        let (p, n) = side_at(64.6, 7.35, 0.0);
        let ol = rrect(0.38, 0.20, 0.06, 3, 2, 1);
        let out = rrect(0.395, 0.215, 0.075, 3, 2, 1);
        seam(&mut rc, Vec2::new(64.6, 7.35), &ol, &out, 0.0012);
        rc.rbox(&DARK, p + n * 0.004 + Vec3::Z * 0.30, Vec3::new(0.02, 0.15, 0.06), 0.01, skin_quat(n));
    }
    // the APU's access doors under the cone, FR112-FR117 [der AC p67]
    {
        let (d0, d1, hw) = (63.5f32, 66.8f32, 0.55f32);
        let row = |dd: f32| -> Vec<SP> {
            (0..=12)
                .map(|k| {
                    let x = -hw + 2.0 * hw * k as f32 / 12.0;
                    let z = bz(dd);
                    let y = fuse_bottom_y(z, x).unwrap_or(sec(z).bot);
                    (Vec3::new(x, y - 0.0012, z), [0.0, 0.0], 0.0)
                })
                .collect()
        };
        let mut seams = Mesh::default();
        for dd in [d0, d1] {
            let rows = vec![row(dd - 0.006), row(dd + 0.006)];
            faced_grid(&mut seams, &SEAM, rows, Vec3::NEG_Y, false);
        }
        let cut = |x: f32| -> Vec<Vec<SP>> {
            [x - 0.006, x + 0.006]
                .iter()
                .map(|&xx| {
                    stations_v(d0, d1)
                        .iter()
                        .map(|&dd| {
                            let z = bz(dd);
                            (Vec3::new(xx, fuse_bottom_y(z, xx).unwrap_or(sec(z).bot) - 0.0012, z), [0.0, 0.0], 0.0)
                        })
                        .collect()
                })
                .collect()
        };
        for x in [-hw, 0.0, hw] {
            faced_grid(&mut seams, &SEAM, cut(x), Vec3::NEG_Y, false);
        }
        rc.append(&seams);
    }
    // the white tail light and a strobe on top of the cone's tip, facing aft [est]
    let s = sec(TAIL_LIGHT.z);
    let tl = Vec3::new(0.0, s.top - 0.01, TAIL_LIGHT.z);
    rc.rbox(&SKIN, tl + Vec3::new(0.0, 0.03, 0.0), Vec3::new(0.07, 0.035, 0.10), 0.03, Quat::IDENTITY);
    rc.lathe(&mt(mat::LAMP, 0.95, 0.95, 0.92).x(lamp::TAIL), tl + Vec3::new(0.0, 0.035, 0.09), Vec3::Z, &[[0.035, 0.0], [0.035, 0.02], [0.0, 0.035]], 12, true);
    rc.lathe(&mt(mat::LAMP, 0.92, 0.92, 0.95).x(lamp::STROBE), tl + Vec3::new(0.0, 0.07, -0.02), Vec3::Y, &[[0.025, 0.0], [0.025, 0.02], [0.0, 0.035]], 10, true);

    // ---- the belly fairing, its bays, its lights
    let mut fair = belly(&stations_v(FAIRING_D[0], FAIRING_D[1]), &skin_m);
    let mut fr = Mesh::default();
    bays(&mut fr);
    // the landing lights in the fairing's nose either side, facing ahead [est]
    {
        let z = LANDING_LIGHT.z;
        let s = th_split(z);
        let k = (0..=NT_LO).min_by(|&a, &c| (belly_pt(z, s, a).x - LANDING_LIGHT.x).abs().total_cmp(&(belly_pt(z, s, c).x - LANDING_LIGHT.x).abs())).unwrap_or(20);
        let p = belly_pt(z, s, k);
        let n = (belly_pt(z + 0.05, s, k) - belly_pt(z - 0.05, s, k)).cross(belly_pt(z, s, k + 1) - belly_pt(z, s, k.saturating_sub(1))).normalize();
        let aim = Vec3::new(0.15, -0.12, -1.0).normalize();
        fr.lathe(&SEAM, p - n * 0.02, n, &[[0.17, 0.0], [0.17, 0.025], [0.0, 0.025]], 20, false);
        fr.lathe(&mt(mat::STEEL, 0.75, 0.75, 0.76).x(1.0), p - aim * 0.06, aim, &[[0.0, -0.02], [0.12, 0.0], [0.15, 0.06]], 20, true);
        fr.disc(&mt(mat::LAMP, 0.95, 0.93, 0.86).x(lamp::LANDING), p + aim * 0.005, aim, Vec3::Y, 0.14, 20);
    }
    let bot = Vec3::new(0.0, skin_bottom(BEACON_BOTTOM.z, 0.0), BEACON_BOTTOM.z);
    fair.lathe(&SKIN, bot, Vec3::NEG_Y, &[[0.14, 0.0], [0.14, 0.02], [0.11, 0.03]], 20, false);
    fair.lathe(&beacon, bot - Vec3::Y * 0.025, Vec3::NEG_Y, &[[0.095, 0.0], [0.095, 0.04], [0.07, 0.10], [0.0, 0.12]], 16, true);
    fair.append(&both_sides(fr));
    b.fixed("belly fairing", G_FUSE, fair);

    body.append(&both_sides(r));
    body.append(&cl);
    cone.append(&both_sides(rc));
    b.fixed("fuselage", G_FUSE, body);
    let t = b.fixed("tail cone", G_TAIL, cone);
    b.role(t, Role::TailCone);
}

// ---------------------------------------------------------------- the main gear bays

/// The bays' roofs (heights) [est: over the stowed wheels, under the main deck's floor].
pub(super) const WING_BAY_ROOF_H: f32 = 4.62;
pub(super) const BODY_BAY_ROOF_H: f32 = 4.40;
pub(super) const NOSE_WELL_ROOF_H: f32 = 5.05;

/// A bay's ceiling over (z, |x|): its roof, kept under the fairing's fillet.
fn roof_y(z: f32, x: f32, roof: f32) -> f32 {
    match fillet_y(z, x) {
        Some(f) => roof.min(f - 0.08),
        None => roof,
    }
}
/// Walls up from the skin round an outline in plan (z, x0..x1) and a
/// ceiling over it, right side (or straddling the centreline), facing in.
pub(super) fn bay(m: &mut Mesh, w: [f32; 4], roof: f32) {
    let well = WELL_MAT;
    let pts = [(w[0], w[2]), (w[1], w[2]), (w[1], w[3]), (w[0], w[3])];
    let ctr = Vec3::new((w[2] + w[3]) * 0.5, by(1.0), (w[0] + w[1]) * 0.5);
    for k in 0..4 {
        let (a, c) = (pts[k], pts[(k + 1) % 4]);
        let rows: Vec<Vec<SP>> = (0..=14)
            .map(|i| {
                let t = i as f32 / 14.0;
                let (z, x) = (a.0 + (c.0 - a.0) * t, a.1 + (c.1 - a.1) * t);
                let ys = skin_bottom(z, x) - 0.03;
                let yt = roof_y(z, x, roof).max(ys + 0.05);
                vec![(Vec3::new(x, ys, z), [z, ys], 0.0), (Vec3::new(x, yt, z), [z, yt], 0.0)]
            })
            .collect();
        // facing into the bay
        let mid = rows[7][0].0;
        let inward = (Vec3::new(ctr.x, mid.y, ctr.z) - mid).normalize();
        faced_grid(m, &well, rows, inward, false);
    }
    m.patch(&well, 14, 10, false, |u, v| {
        let z = w[0] + (w[1] - w[0]) * u;
        let x = w[2] + (w[3] - w[2]) * v;
        (Vec3::new(x, roof_y(z, x, roof), z), [z, x], 0.0)
    });
    // fix the ceiling's facing: down into the bay
    let n0 = m.v.len() - 15 * 11;
    if m.v[n0 + 5 * 11 + 5].nrm[1] > 0.0 {
        for v in &mut m.v[n0..] {
            v.nrm = [-v.nrm[0], -v.nrm[1], -v.nrm[2]];
        }
    }
    // frames across the ceiling and a beam along it, hydraulic lines down the walls
    let mut z = w[0] + 0.30;
    while z < w[1] - 0.15 {
        let pts: Vec<Vec3> = (0..=10).map(|k| { let x = w[2] + 0.04 + (w[3] - w[2] - 0.08) * k as f32 / 10.0; Vec3::new(x, roof_y(z, x, roof) - 0.04, z) }).collect();
        m.tube(&well, &pts, &|_| 0.035, 5, true);
        z += 0.55;
    }
    let pipe = mt(mat::STEEL, 0.48, 0.48, 0.50);
    for (k, dx) in [0.10f32, 0.16, 0.22].iter().enumerate() {
        let x = w[2] + dx;
        let pts: Vec<Vec3> = (0..=10).map(|i| { let z = w[0] + 0.1 + (w[1] - w[0] - 0.2) * i as f32 / 10.0; Vec3::new(x, roof_y(z, x, roof) - 0.09 - 0.03 * k as f32, z) }).collect();
        m.tube(if k == 1 { &HOSE } else { &pipe }, &pts, &|_| 0.014, 6, true);
    }
}
const HOSE: Mat = mt(mat::BLACK, 0.03, 0.03, 0.032);

/// The wing and body gear's bays inside the belly fairing (right side): the
/// wing gear's from the keel out to the fairing's side (the wing builds its
/// part outboard), the body gear's.
fn bays(m: &mut Mesh) {
    bay(m, [WING_WELL[0], WING_WELL[1], WING_WELL[2], FAIRING_HALF_W - 0.05], by(WING_BAY_ROOF_H));
    bay(m, BODY_WELL, by(BODY_BAY_ROOF_H));
}

// ---------------------------------------------------------------- the nose: radome, flight deck section, glazing

pub(super) fn flight_deck(b: &mut Builder) {
    // The radome: composite, no pattern (no rivets or panels).
    let radome = skin(&stations_v(D_NOSE, D_RADOME), false, &SKIN);
    b.fixed("radome", G_PROP, radome);

    let mut deck = skin(&stations_v(D_RADOME, D_DECK), false, &SKIN.pat(pat::FUSE));
    let mut r = Mesh::default();
    let mut cl = Mesh::default();
    // the nose gear's well under the flight deck
    bay(&mut cl, NOSE_WELL, by(NOSE_WELL_ROOF_H));
    // the radome's joint: its ring of fasteners
    let zr = bz(D_RADOME) + 0.035;
    let s = sec(zr);
    for k in 0..90 {
        let th = k as f32 / 90.0 * TAU;
        let (t, sx) = if th > PI { (TAU - th, -1.0) } else { (th, 1.0) };
        let q = sec_pt(&s, t);
        let n = fuse_n(zr, t.clamp(0.01, PI - 0.01)) * Vec3::new(sx, 1.0, 1.0);
        cl.screw(&mt(mat::LIVERY, 0.8, 0.8, 0.78), Vec3::new(q.x * sx, q.y, zr) + n * 0.0008, n, 0.0075, k as f32 * 1.37);
    }
    // the window seals: a dark band round each opening dims::window cuts
    window_seals(&mut r);
    // the wipers, parked along the foot of each windshield, their pivots
    // under its outer corner, their blades lying on the glass along the
    // seal [est, from photographs]
    {
        let w = &WINDOWS[0];
        if let (Some((piv, n)), Some((tipp, _))) = (win_on_skin(w, Vec2::new(1.10, 6.67), 0.0), win_on_skin(w, Vec2::new(0.30, 6.66), 0.0)) {
            r.lathe(&DARK, piv, n, &[[0.035, 0.0], [0.035, 0.03], [0.02, 0.045], [0.0, 0.045]], 10, false);
            r.tube(&DARK, &[piv + n * 0.04, piv.lerp(tipp, 0.5) + n * 0.035, tipp + n * 0.025], &|t| 0.011 - 0.003 * t, 6, true);
            r.tube(&DARK, &[piv.lerp(tipp, 0.25) + n * 0.02, tipp + n * 0.02], &|_| 0.006, 4, true);
        }
    }
    // the probes [der AC p97; shapes est]
    // MFP 1 (left): only on the left, MFP 2 and 3 on the right
    let mfp = |m: &mut Mesh, d: f32, h: f32| {
        let (p, n) = side_at(d, h, 0.0);
        let q = skin_quat(n);
        m.lathe(&ALU, p, n, &[[0.075, 0.0], [0.075, 0.006], [0.06, 0.012], [0.0, 0.012]], 18, false);
        let f = q * Vec3::X;
        let pts = [Vec2::new(-0.07, 0.0), Vec2::new(0.05, 0.0), Vec2::new(0.11, 0.12), Vec2::new(0.06, 0.12)];
        m.slab(&mt(mat::STEEL, 0.40, 0.40, 0.42), &pts, &[], p + n * 0.01 + (q * Vec3::Y) * 0.006, -f, n, 0.012);
        let tipp = p + n * 0.125 + f * 0.09;
        m.tube(&mt(mat::STEEL, 0.45, 0.45, 0.47), &[tipp - f * 0.05, tipp + f * 0.13], &|t| 0.012 - 0.004 * t, 10, true);
    };
    let mut l = Mesh::default();
    mfp(&mut l, 3.3, 5.5);
    mfp(&mut r, 3.33, 5.5);
    mfp(&mut r, 3.33, 5.1);
    // standby pitot (left), the standby static ports either side
    {
        let (p, n) = side_at(3.3, 5.1, 0.0);
        pitot(&mut l, p, n, 0.10, 0.12, 0.010);
        for (d, h) in [(2.2f32, 5.25f32)] {
            let (p, n) = side_at(d, h, 0.0);
            l.lathe(&ALU, p, n, &[[0.05, 0.0], [0.05, 0.002], [0.0, 0.002]], 16, false);
            r.lathe(&ALU, p, n, &[[0.05, 0.0], [0.05, 0.002], [0.0, 0.002]], 16, false);
            for k in 0..4 {
                let a = k as f32 * FRAC_PI_2 + 0.4;
                let o = (skin_quat(n) * Vec3::new(a.cos(), a.sin(), 0.0)) * 0.018;
                l.disc(&DARK, p + n * 0.0025 + o, n, Vec3::Y, 0.004, 6);
                r.disc(&DARK, p + n * 0.0025 + o, n, Vec3::Y, 0.004, 6);
            }
        }
    }
    // the side-slip vanes behind the radome: SSA 1 left, SSA 2 and 3 right
    let vane = |m: &mut Mesh, d: f32, h: f32| {
        let (p, n) = side_at(d, h, 0.0);
        let q = skin_quat(n);
        m.lathe(&ALU, p, n, &[[0.05, 0.0], [0.05, 0.005], [0.0, 0.005]], 14, false);
        let f = q * Vec3::X;
        let up = q * Vec3::Y;
        let pts = [Vec2::new(-0.02, 0.0), Vec2::new(0.06, 0.0), Vec2::new(0.11, 0.075), Vec2::new(0.04, 0.075)];
        m.slab(&DARK, &pts, &[], p + up * 0.004 - f * 0.03, -f, n, 0.008);
    };
    vane(&mut l, 1.75, 6.35);
    vane(&mut r, 1.75, 6.35);
    vane(&mut r, 1.80, 6.05);
    // the ice detectors either side [der AC p97]
    for m in [&mut l, &mut r] {
        let (p, n) = side_at(3.7, 6.22, 0.0);
        let q = skin_quat(n);
        m.lathe(&ALU, p, n, &[[0.045, 0.0], [0.045, 0.006], [0.0, 0.006]], 12, false);
        let f = q * Vec3::X;
        let pts = [Vec2::new(-0.03, 0.0), Vec2::new(0.035, 0.0), Vec2::new(0.03, 0.08), Vec2::new(-0.005, 0.08)];
        m.slab(&ALU, &pts, &[], p + (q * Vec3::Y) * 0.006, -f, n, 0.012);
        m.tube(&ALU, &[p + n * 0.075 + f * 0.012, p + n * 0.075 - f * 0.03], &|_| 0.008, 8, true);
    }
    // the glide-track and localiser aerials are inside the radome; the
    // forward passenger door's assist step and the M1 doors are pieces.
    deck.append(&both_sides(r));
    let mut lm = mirrored(&l);
    for v in &mut lm.v {
        v.uv[1] = -v.uv[1];
    }
    deck.append(&lm);
    deck.append(&cl);
    b.fixed("flight deck section", G_ENGINE, deck);

    // One sheet of glass just inside the skin over the glazed nose: the
    // shader draws it only where `window` is negative.
    let mut g = Mesh::default();
    let rows: Vec<Vec<SP>> = stations_v(D_GLASS[0], D_GLASS[1])
        .iter()
        .map(|&d| {
            let z = bz(d);
            (0..=64).map(|k| { let th = 0.62 * PI * k as f32 / 64.0; let p = fuse_pt(z, th) - fuse_n(z, th.max(0.02)) * 0.012; (p, [z, th], 0.0) }).collect()
        })
        .collect();
    g.grid(&GLASS_MAT, &rows, false, false);
    let k = b.fixed("windows", G_ENGINE, both_sides(g));
    b.pieces[k].glass = true;
    b.pieces[k].occluder = false;
}

/// The skin point where a window's outline in its projection lies
/// (`dims::window_skin_pt`), `off` out along the skin's normal.
fn win_on_skin(w: &Win, q: Vec2, off: f32) -> Option<(Vec3, Vec3)> {
    window_skin_pt(w, q).map(|(p, n)| (p + n * off, n))
}
/// Round each flight deck window: the seal, a dark band just outside the
/// opening `dims::window` cuts (its edge at the polygon offset by WIN_R).
fn window_seals(m: &mut Mesh) {
    for w in &WINDOWS {
        let poly = w.pts.map(|v| Vec2::new(v[0], v[1]));
        let ring = |off: f32| -> Vec<Vec2> {
            let n = poly.len();
            let mut out = Vec::new();
            for i in 0..n {
                let (p0, p1, p2) = (poly[(i + n - 1) % n], poly[i], poly[(i + 1) % n]);
                let e0 = (p1 - p0).normalize();
                let e1 = (p2 - p1).normalize();
                // the polygon runs counter-clockwise or clockwise: the outward normal follows
                let area: f32 = (0..n).map(|k| poly[k].perp_dot(poly[(k + 1) % n])).sum();
                let sgn = if area > 0.0 { 1.0 } else { -1.0 };
                let (n0, n1) = (Vec2::new(e0.y, -e0.x) * sgn, Vec2::new(e1.y, -e1.x) * sgn);
                let (a0, a1) = (n0.y.atan2(n0.x), n1.y.atan2(n1.x));
                let mut da = a1 - a0;
                while da > PI { da -= TAU; }
                while da < -PI { da += TAU; }
                for k in 0..=5 {
                    let a = a0 + da * k as f32 / 5.0;
                    out.push(p1 + Vec2::new(a.cos(), a.sin()) * off);
                }
                // and along the edge to the next corner
                for k in 1..6 {
                    let t = k as f32 / 6.0;
                    out.push(p1.lerp(p2, t) + n1 * off);
                }
            }
            out
        };
        let (inner, outer) = (ring(WIN_R + 0.002), ring(WIN_R + 0.032));
        let rows: Vec<Vec<SP>> = [(&inner, 0.0025), (&outer, 0.0015)]
            .iter()
            .map(|(ol, off)| {
                let mut row: Vec<SP> = ol.iter().filter_map(|q| win_on_skin(w, *q, *off)).map(|(p, _)| (p, [0.0, 0.0], 0.0)).collect();
                if row.len() == ol.len() {
                    row.push(row[0]);
                }
                row
            })
            .collect();
        if rows[0].len() != rows[1].len() || rows[0].len() < 4 {
            continue;
        }
        let c = poly.iter().copied().sum::<Vec2>() / 4.0;
        let (_, n) = win_on_skin(w, c, 0.0).unwrap_or((Vec3::ZERO, Vec3::X));
        faced_grid(m, &SEAM, rows, n, true);
    }
}
