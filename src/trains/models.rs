//! The trains' models, built here from their dimensions: lofted car bodies
//! (an underframe skirt, sides with a band of windows, a curved roof, a
//! nose where there is a cab), the boxes and cylinders of locomotives and
//! wagons, bogies and a pantograph. Each car type has a near model and a
//! light middle one (no doors, gangways or roof units, its bogies as blocks
//! in the body), and the far trains are strips of plain boxes. Materials are
//! inst.wgsl's `train_surface` codes (`mat`); the paint comes per instance
//! (tint: the body, ext.rgb: the accent), so the liveries are the trains'
//! own (all made up, after no real operator).
//!
//! Body frame as for the cars and boats: x to the right, y up from the top
//! of the rail, z aft (the car's front, its cab where it has one, at -z);
//! the origin halfway along, on the rails.
//!
//! Dimensions are those of common European types, rounded: a 26 m
//! electric or diesel multiple unit car (2.85 m wide, roof 4.15 m above the
//! rail), a 26.4 m intercity coach, a 19 m four-axle electric locomotive
//! and a 21 m six-axle-length diesel road switcher (cab 4.6 m high), a high
//! speed trainset's 22 m power car and 18.7 m articulated trailers, an 18 m
//! metro car, a low-floor tram's 11 m end and 7 m middle sections (2.4 m
//! wide), and freight wagons: a 19.6 m container flat (a 40 ft and a 20 ft
//! box, ISO 2.44 x 2.59 m), a 16 m tank wagon, a 14 m open hopper and a
//! 17 m covered van. Bogies: 2.5 m wheelbase, 0.92 m wheels, standard
//! gauge.

use crate::boats::models::Mb;
use crate::render::MeshVertex;
use glam::{Vec2, Vec3};

/// inst.wgsl `train_surface` materials (vertex colour alpha).
pub mod mat {
    /// the body's paint (instance tint)
    pub const PAINT: f32 = 3.50;
    /// a band of windows: 2.5 m apart (coaches), a ribbon of glazing, big windows 1.8 m apart (metros, trams)
    pub const BAND: f32 = 3.53;
    pub const RIBBON: f32 = 3.54;
    pub const BIG: f32 = 3.55;
    /// the accent colour (instance ext.rgb): doors, stripes, cab fronts
    pub const ACCENT: f32 = 3.56;
    pub const ROOF: f32 = 3.60;
    /// underframe, bogies, machinery
    pub const UNDER: f32 = 3.63;
    pub const GLASS: f32 = 3.66;
    /// head and tail lamps (which are lit: instance ext.w)
    pub const LAMP: f32 = 3.70;
    /// shipping containers (vertex red: which box)
    pub const BOXES: f32 = 3.73;
    /// a wagon's paint, weathered (instance tint)
    pub const WAGON: f32 = 3.76;
    pub const METAL: f32 = 3.80;
    /// a hopper's load (coal, ballast)
    pub const LOAD: f32 = 3.83;
}

pub type MeshData = (Vec<MeshVertex>, Vec<u32>);

/// Car types (mesh ids among the trains' meshes; their middle versions are
/// `MID +`, see `build`).
pub const EMU_CAB: u8 = 0;
pub const EMU_MID: u8 = 1;
pub const COACH: u8 = 2;
pub const LOCO_E: u8 = 3;
pub const LOCO_D: u8 = 4;
pub const HS_END: u8 = 5;
pub const HS_MID: u8 = 6;
pub const METRO: u8 = 7;
pub const TRAM_END: u8 = 8;
pub const TRAM_MID: u8 = 9;
pub const FLAT_2: u8 = 10;
pub const FLAT_1: u8 = 11;
pub const TANK: u8 = 12;
pub const HOPPER: u8 = 13;
pub const VAN: u8 = 14;
pub const N_TYPES: u32 = 15;
pub const M_BOGIE: u32 = N_TYPES;
pub const M_PANTO: u32 = N_TYPES + 1;
/// the middle models' first id
pub const MID: u32 = N_TYPES + 2;
/// the far strips: passenger, freight (unit boxes, scaled)
pub const FAR_PAX: u32 = MID + N_TYPES;
pub const FAR_FREIGHT: u32 = FAR_PAX + 1;
pub const N_MESHES: u32 = FAR_FREIGHT + 1;

/// A car type's size: length, width, height, half the distance between its
/// bogies (or, articulated, its joints), and whether it carries people.
#[derive(Clone, Copy, Debug)]
pub struct Dims {
    pub len: f32,
    pub w: f32,
    pub h: f32,
    pub bog: f32,
    pub pax: bool,
    /// articulated: no bogies of its own under the body (drawn at the joints)
    pub joint: bool,
}

pub fn dims(t: u8) -> Dims {
    let d = |len: f32, w: f32, h: f32, bog: f32, pax: bool, joint: bool| Dims { len, w, h, bog, pax, joint };
    match t {
        EMU_CAB | EMU_MID => d(26.0, 2.85, 4.15, 9.4, true, false),
        COACH => d(26.4, 2.9, 4.05, 9.5, true, false),
        LOCO_E => d(19.0, 3.0, 4.3, 5.0, false, false),
        LOCO_D => d(21.0, 3.0, 4.6, 6.6, false, false),
        HS_END => d(22.0, 2.9, 4.0, 7.0, false, false),
        HS_MID => d(18.7, 2.9, 3.9, 9.35, true, true),
        METRO => d(18.0, 2.9, 3.65, 6.25, true, false),
        TRAM_END => d(11.0, 2.4, 3.55, 5.5, true, true),
        TRAM_MID => d(7.0, 2.4, 3.55, 3.5, true, true),
        FLAT_2 | FLAT_1 => d(19.6, 2.7, 3.85, 7.0, false, false),
        TANK => d(16.0, 2.9, 3.9, 5.6, false, false),
        HOPPER => d(14.0, 3.0, 3.9, 4.5, false, false),
        _ => d(17.0, 2.9, 4.2, 6.0, false, false),
    }
}

fn c(rgb: [f32; 3], m: f32) -> [f32; 4] {
    [rgb[0], rgb[1], rgb[2], m]
}
const ONE: [f32; 3] = [1.0, 1.0, 1.0];
const DARK: [f32; 3] = [0.035, 0.033, 0.03];
const STEEL: [f32; 3] = [0.5, 0.5, 0.52];
/// grey roofs
const ROOFC: [f32; 3] = [0.34, 0.34, 0.35];

/// A cylinder along z (a tank, a boiler), `n` sides, capped.
fn cyl_z(m: &mut Mb, x: f32, y: f32, r: f32, z0: f32, z1: f32, n: usize, col: [f32; 4]) {
    let p = |k: usize, z: f32| {
        let a = k as f32 / n as f32 * std::f32::consts::TAU;
        Vec3::new(x + r * a.cos(), y + r * a.sin(), z)
    };
    for k in 0..n {
        m.poly(&[p(k, z1), p(k + 1, z1), p(k + 1, z0), p(k, z0)], col);
    }
    let ring0: Vec<Vec3> = (0..n).map(|k| p(k, z0) - Vec3::Z * 0.25).collect();
    let ring1: Vec<Vec3> = (0..n).rev().map(|k| p(k, z1) + Vec3::Z * 0.25).collect();
    for k in 0..n {
        m.poly(&[p(k, z0), p(k + 1, z0), ring0[(k + 1) % n], ring0[k]], col);
        let (a, b) = (n - 1 - k, n - 1 - ((k + 1) % n));
        m.poly(&[p(k + 1, z1), p(k, z1), ring1[a], ring1[b]], col);
    }
    m.poly(&ring0.iter().rev().copied().collect::<Vec<_>>(), col);
    m.poly(&ring1.iter().rev().copied().collect::<Vec<_>>(), col);
}

/// A wheel: a disc across x, `r` round, centred at (x, r, z).
fn wheel(m: &mut Mb, x: f32, z: f32, r: f32, t: f32, n: usize) {
    let col = c(STEEL, mat::METAL);
    let p = |k: usize, xx: f32| {
        let a = k as f32 / n as f32 * std::f32::consts::TAU;
        Vec3::new(xx, r + r * a.sin(), z + r * a.cos())
    };
    let (x0, x1) = (x - t * 0.5, x + t * 0.5);
    for k in 0..n {
        m.poly(&[p(k, x1), p(k + 1, x1), p(k + 1, x0), p(k, x0)], col);
    }
    let dark = c([0.08, 0.075, 0.07], mat::UNDER);
    m.poly(&(0..n).map(|k| p(k, x1)).collect::<Vec<_>>(), dark);
    m.poly(&(0..n).rev().map(|k| p(k, x0)).collect::<Vec<_>>(), dark);
}

/// A bogie: frame, springs, four wheels.
fn bogie(far: bool) -> MeshData {
    let mut m = Mb::default();
    let u = c(DARK, mat::UNDER);
    m.cuboid(Vec3::new(-1.05, 0.42, -1.55), Vec3::new(1.05, 0.82, 1.55), u);
    m.cuboid(Vec3::new(-1.25, 0.55, -0.35), Vec3::new(1.25, 0.95, 0.35), u);
    for z in [-1.25f32, 1.25] {
        for x in [-0.78f32, 0.78] {
            wheel(&mut m, x, z, 0.46, 0.13, if far { 8 } else { 14 });
        }
        // Axle boxes.
        m.cuboid(Vec3::new(-1.0, 0.3, z - 0.18), Vec3::new(-0.86, 0.62, z + 0.18), u);
        m.cuboid(Vec3::new(0.86, 0.3, z - 0.18), Vec3::new(1.0, 0.62, z + 0.18), u);
    }
    (m.v, m.i)
}

/// A single-arm pantograph, raised: from its foot on the roof (the origin).
fn pantograph() -> MeshData {
    let mut m = Mb::default();
    let met = c([0.35, 0.36, 0.38], mat::METAL);
    let ins = c([0.45, 0.2, 0.12], mat::ROOF);
    m.cuboid(Vec3::new(-0.7, 0.0, -0.9), Vec3::new(0.7, 0.18, 0.9), c(DARK, mat::UNDER));
    for x in [-0.6f32, 0.6] {
        for z in [-0.75f32, 0.75] {
            m.cuboid(Vec3::new(x - 0.07, -0.05, z - 0.07), Vec3::new(x + 0.07, 0.3, z + 0.07), ins);
        }
    }
    let (a, b, t) = (Vec3::new(0.0, 0.3, 0.7), Vec3::new(0.0, 1.25, -0.6), Vec3::new(0.0, 1.95, 0.25));
    for x in [-0.32f32, 0.32] {
        m.beam(a + Vec3::X * x, b + Vec3::X * x * 0.4, 0.07, 0.07, met);
    }
    m.beam(b, t, 0.05, 0.05, met);
    m.beam(t + Vec3::new(-0.95, 0.0, 0.0), t + Vec3::new(0.95, 0.0, 0.0), 0.06, 0.06, met);
    m.beam(t + Vec3::new(-0.95, 0.0, 0.25), t + Vec3::new(0.95, 0.0, 0.25), 0.06, 0.06, met);
    (m.v, m.i)
}

/// A car body's cross-section and its band of windows.
#[derive(Clone, Copy)]
struct Prof {
    w: f32,
    /// bottom of the sides, windows' bottom and top, eaves, roof top
    floor: f32,
    win0: f32,
    win1: f32,
    eave: f32,
    top: f32,
    band: f32,
}

/// A cab end: its length, how much it narrows and how far its top comes
/// down at the tip, and where along it (0 the body, 1 the tip) the
/// windscreen is.
#[derive(Clone, Copy)]
struct Nose {
    len: f32,
    narrow: f32,
    drop: f32,
    pow: f32,
    screen: (f32, f32),
    /// a flat front: windscreen and lamps on the end face
    flat: bool,
    /// a streamlined nose: the whole front comes down to a low tip (not just
    /// the windscreen above the windows' bottom)
    low: bool,
}

/// The cross-section ring, anticlockwise (x right, y up), each point with
/// the material of the edge to the next; `t` along a nose (0 none).
fn ring(p: &Prof, nose: Option<&Nose>, t: f32) -> Vec<(Vec2, f32)> {
    let hw = p.w * 0.5;
    let rh = p.top - p.eave;
    let mut side = [
        (Vec2::new(hw * 0.93, p.floor), mat::PAINT),
        (Vec2::new(hw, p.floor + 0.28), mat::PAINT),
        (Vec2::new(hw, p.win0), p.band),
        (Vec2::new(hw, p.win1), mat::PAINT),
        (Vec2::new(hw, p.eave), mat::ROOF),
        (Vec2::new(hw * 0.8, p.eave + rh * 0.62), mat::ROOF),
        (Vec2::new(hw * 0.32, p.top), mat::ROOF),
    ];
    if let Some(n) = nose {
        let k = 1.0 - n.narrow * t * t;
        let dy = 1.0 - n.drop * t.powf(n.pow);
        let glass = t > n.screen.0 && t <= n.screen.1 + 1e-4;
        let base = if n.low { p.floor + 0.3 } else { p.win0 };
        for (i, (q, m)) in side.iter_mut().enumerate() {
            q.x *= k;
            if q.y > base {
                q.y = base + (q.y - base) * dy;
            } else if n.low {
                // (The chin curves up under the nose.)
                q.y += 0.25 * t * t;
            }
            if glass && (2..=4).contains(&i) {
                *m = mat::GLASS;
            } else if (2..=3).contains(&i) {
                *m = mat::PAINT;
            }
        }
    }
    let mut out: Vec<(Vec2, f32)> = side.to_vec();
    // (The top's middle edge, then down the left side.)
    for i in (0..side.len()).rev() {
        let m = if i == 0 { mat::UNDER } else { side[i - 1].1 };
        out.push((Vec2::new(-side[i].0.x, side[i].0.y), m));
    }
    // (out[6] -> out[7] is across the roof: the roof material, as side[6].1.)
    out
}

fn loft(m: &mut Mb, rings: &[(f32, Vec<(Vec2, f32)>)], rgb: [f32; 3]) {
    for w in rings.windows(2) {
        let ((z0, a), (z1, b)) = (&w[0], &w[1]);
        let n = a.len();
        for i in 0..n {
            let j = (i + 1) % n;
            let p = |q: Vec2, z: f32| Vec3::new(q.x, q.y, z);
            // (The materials of the section nearer the middle.)
            let mm = if z0.abs() < z1.abs() { a[i].1 } else { b[i].1 };
            let col = if mm == mat::UNDER { DARK } else if mm == mat::ROOF { ROOFC } else { rgb };
            m.poly(&[p(a[i].0, *z0), p(a[j].0, *z0), p(b[j].0, *z1), p(b[i].0, *z1)], c(col, mm));
        }
    }
}

/// An end face (looking along `-dir`), with its lamps; for a flat cab its
/// windscreen, for a gangway end its door.
fn end_face(m: &mut Mb, r: &[(Vec2, f32)], z: f32, dir: f32, p: &Prof, cab: bool, screen: bool, rgb: [f32; 3]) {
    let mut pts: Vec<Vec3> = r.iter().map(|q| Vec3::new(q.0.x, q.0.y, z)).collect();
    if dir < 0.0 {
        pts.reverse();
    }
    m.poly(&pts, c(rgb, if cab { mat::ACCENT } else { mat::PAINT }));
    let zz = z + dir * 0.025;
    let quad = |m: &mut Mb, x0: f32, x1: f32, y0: f32, y1: f32, col: [f32; 4]| {
        let q = [Vec3::new(x0, y0, zz), Vec3::new(x1, y0, zz), Vec3::new(x1, y1, zz), Vec3::new(x0, y1, zz)];
        if dir > 0.0 {
            m.poly(&q, col);
        } else {
            m.poly(&[q[1], q[0], q[3], q[2]], col);
        }
    };
    let hw = r.iter().map(|q| q.0.x).fold(0.0f32, f32::max);
    let low = r.iter().map(|q| q.0.y).fold(f32::MAX, f32::min);
    let high = r.iter().map(|q| q.0.y).fold(f32::MIN, f32::max);
    if screen {
        quad(m, -hw * 0.82, hw * 0.82, p.win0 + 0.05, (p.eave - 0.12).min(high - 0.15), c(ONE, mat::GLASS));
    } else if !cab {
        quad(m, -0.45, 0.45, p.floor + 0.2, (p.eave - 0.1).min(high - 0.1), c(DARK, mat::UNDER));
    }
    let ly = (low + 0.45).max(p.floor + 0.35);
    for s in [-1.0f32, 1.0] {
        quad(m, s * hw * 0.55 - 0.15, s * hw * 0.55 + 0.15, ly, ly + 0.22, c(ONE, mat::LAMP));
    }
    if cab {
        quad(m, -0.12, 0.12, high - 0.32, high - 0.12, c(ONE, mat::LAMP));
    }
}

/// A passenger car body from -len/2 (front) to len/2, with noses where
/// given, doors at `doors` (z), the far version without the small things.
#[allow(clippy::too_many_arguments)]
fn body(m: &mut Mb, len: f32, p: Prof, front: Option<Nose>, rear: Option<Nose>, doors: &[f32], far: bool, rgb: [f32; 3]) {
    let (z0, z1) = (-len * 0.5, len * 0.5);
    let fl = front.map_or(0.0, |n| n.len);
    let rl = rear.map_or(0.0, |n| n.len);
    let steps = if far { 2 } else { 6 };
    let mut rings: Vec<(f32, Vec<(Vec2, f32)>)> = Vec::new();
    if let Some(n) = &front {
        for k in (1..=steps).rev() {
            let t = k as f32 / steps as f32;
            rings.push((z0 + fl * (1.0 - t), ring(&p, Some(n), t)));
        }
    }
    rings.push((z0 + fl, ring(&p, None, 0.0)));
    rings.push((z1 - rl, ring(&p, None, 0.0)));
    if let Some(n) = &rear {
        for k in 1..=steps {
            let t = k as f32 / steps as f32;
            rings.push((z1 - rl * (1.0 - t), ring(&p, Some(n), t)));
        }
    }
    loft(m, &rings, rgb);
    let (fz, fr) = (rings[0].0, rings[0].1.clone());
    let (rz, rr) = (rings[rings.len() - 1].0, rings[rings.len() - 1].1.clone());
    end_face(m, &fr, fz, -1.0, &p, front.is_some(), front.is_some_and(|n| n.flat), rgb);
    end_face(m, &rr, rz, 1.0, &p, rear.is_some(), rear.is_some_and(|n| n.flat), rgb);
    let hw = p.w * 0.5;
    if !far {
        // Doors (both sides), a little proud of the side.
        for &dz in doors {
            for s in [-1.0f32, 1.0] {
                let x = s * (hw + 0.012);
                let (a, b) = (dz - 0.65, dz + 0.65);
                let q = [Vec3::new(x, p.floor + 0.2, a), Vec3::new(x, p.floor + 0.2, b), Vec3::new(x, p.eave - 0.18, b), Vec3::new(x, p.eave - 0.18, a)];
                m.poly(&if s > 0.0 { [q[0], q[3], q[2], q[1]] } else { q }, c(ONE, mat::ACCENT));
                // (Their windows.)
                let x = s * (hw + 0.02);
                let g = [Vec3::new(x, p.win0 + 0.1, a + 0.18), Vec3::new(x, p.win0 + 0.1, b - 0.18), Vec3::new(x, p.win1 - 0.1, b - 0.18), Vec3::new(x, p.win1 - 0.1, a + 0.18)];
                m.poly(&if s > 0.0 { [g[0], g[3], g[2], g[1]] } else { g }, c(ONE, mat::GLASS));
            }
        }
        // Equipment under the floor, between the bogies.
        let e = (len * 0.5 - 5.5).max(1.0);
        m.cuboid(Vec3::new(-hw * 0.8, (p.floor - 0.65).max(0.3), -e), Vec3::new(hw * 0.8, p.floor, e), c(DARK, mat::UNDER));
    } else {
        // (The far car's bogies are blocks in its body.)
        let e = (len * 0.5 - 2.0).max(1.0);
        m.cuboid(Vec3::new(-hw * 0.75, 0.25, -e), Vec3::new(hw * 0.75, p.floor, e), c(DARK, mat::UNDER));
    }
}

fn roof_units(m: &mut Mb, p: &Prof, zs: &[f32]) {
    for &z in zs {
        m.block(Vec3::new(-0.8, p.top - 0.05, z - 1.4), Vec3::new(0.8, p.top + 0.3, z + 1.4), 0.1, 0.15, c([0.42, 0.42, 0.42], mat::ROOF));
    }
}

fn emu(cab: bool, far: bool) -> MeshData {
    let mut m = Mb::default();
    let d = dims(EMU_CAB);
    let p = Prof { w: d.w, floor: 1.15, win0: 1.95, win1: 2.95, eave: 3.45, top: d.h, band: mat::BAND };
    let nose = Nose { len: 2.6, narrow: 0.12, drop: 0.3, pow: 1.4, screen: (0.2, 1.0), flat: false, low: false };
    body(&mut m, d.len, p, cab.then_some(nose), None, &[-d.len * 0.25, d.len * 0.25], far, ONE);
    if !far {
        roof_units(&mut m, &p, if cab { &[3.0] } else { &[-4.0, 4.0] });
    }
    (m.v, m.i)
}

fn coach(far: bool) -> MeshData {
    let mut m = Mb::default();
    let d = dims(COACH);
    let p = Prof { w: d.w, floor: 1.2, win0: 2.0, win1: 3.0, eave: 3.4, top: d.h, band: mat::BAND };
    body(&mut m, d.len, p, None, None, &[-d.len * 0.5 + 1.3, d.len * 0.5 - 1.3], far, ONE);
    if !far {
        roof_units(&mut m, &p, &[0.0]);
    }
    (m.v, m.i)
}

fn loco_e(far: bool) -> MeshData {
    let mut m = Mb::default();
    let d = dims(LOCO_E);
    let p = Prof { w: d.w, floor: 1.3, win0: 2.95, win1: 3.6, eave: 3.75, top: d.h - 0.1, band: mat::PAINT };
    let nose = Nose { len: 0.9, narrow: 0.1, drop: 0.08, pow: 1.0, screen: (0.0, 0.0), flat: true, low: false };
    body(&mut m, d.len, p, Some(nose), Some(nose), &[], far, ONE);
    let hw = p.w * 0.5;
    // Accent stripe, side grilles, cab side windows.
    for s in [-1.0f32, 1.0] {
        let x = s * (hw + 0.012);
        let q = |m: &mut Mb, z0: f32, z1: f32, y0: f32, y1: f32, col: [f32; 4]| {
            let q = [Vec3::new(x, y0, z0), Vec3::new(x, y0, z1), Vec3::new(x, y1, z1), Vec3::new(x, y1, z0)];
            m.poly(&if s > 0.0 { [q[0], q[3], q[2], q[1]] } else { q }, col);
        };
        q(&mut m, -d.len * 0.5 + 1.0, d.len * 0.5 - 1.0, 1.65, 2.05, c(ONE, mat::ACCENT));
        if !far {
            for k in 0..4 {
                let z = -3.6 + k as f32 * 2.4;
                q(&mut m, z - 0.9, z + 0.9, 2.3, 3.3, c(DARK, mat::UNDER));
            }
            for e in [-1.0f32, 1.0] {
                let z = e * (d.len * 0.5 - 1.9);
                q(&mut m, z - 0.45, z + 0.45, 2.95, 3.55, c(ONE, mat::GLASS));
            }
        }
    }
    if !far {
        m.block(Vec3::new(-0.9, p.top - 0.05, -2.0), Vec3::new(0.9, p.top + 0.35, 2.0), 0.1, 0.1, c([0.4, 0.4, 0.4], mat::ROOF));
    }
    (m.v, m.i)
}

/// A diesel road switcher: cab behind a short nose, a long hood behind.
fn loco_d(far: bool) -> MeshData {
    let mut m = Mb::default();
    let d = dims(LOCO_D);
    let (z0, z1) = (-d.len * 0.5, d.len * 0.5);
    let paint = c(ONE, mat::PAINT);
    let dark = c(DARK, mat::UNDER);
    // Frame and walkway.
    m.cuboid(Vec3::new(-1.5, 1.15, z0 + 0.2), Vec3::new(1.5, 1.6, z1 - 0.2), c(ONE, mat::ACCENT));
    m.cuboid(Vec3::new(-1.2, 0.5, -4.0), Vec3::new(1.2, 1.15, 4.0), dark);
    // Short nose, cab, long hood.
    m.block(Vec3::new(-1.0, 1.6, z0 + 0.7), Vec3::new(1.0, 3.3, z0 + 2.4), 0.05, 0.05, paint);
    m.block(Vec3::new(-1.48, 1.6, z0 + 2.4), Vec3::new(1.48, d.h, z0 + 5.6), 0.06, 0.04, paint);
    m.block(Vec3::new(-1.1, 1.6, z0 + 5.6), Vec3::new(1.1, 4.0, z1 - 0.9), 0.08, 0.06, paint);
    let glass = c(ONE, mat::GLASS);
    // Windscreens front and back, the cab's side windows.
    let f = z0 + 2.38;
    m.poly(&[Vec3::new(-1.3, 3.4, f), Vec3::new(-0.1, 3.4, f), Vec3::new(-0.1, 4.25, f), Vec3::new(-1.3, 4.25, f)], glass);
    m.poly(&[Vec3::new(0.1, 3.4, f), Vec3::new(1.3, 3.4, f), Vec3::new(1.3, 4.25, f), Vec3::new(0.1, 4.25, f)], glass);
    for s in [-1.0f32, 1.0] {
        let x = s * 1.5;
        let q = [Vec3::new(x, 3.3, z0 + 2.8), Vec3::new(x, 3.3, z0 + 5.2), Vec3::new(x, 4.2, z0 + 5.2), Vec3::new(x, 4.2, z0 + 2.8)];
        m.poly(&if s > 0.0 { [q[0], q[3], q[2], q[1]] } else { q }, glass);
        // A stripe along the hood.
        let x = s * 1.115;
        let q = [Vec3::new(x, 2.2, z0 + 5.7), Vec3::new(x, 2.2, z1 - 1.0), Vec3::new(x, 2.5, z1 - 1.0), Vec3::new(x, 2.5, z0 + 5.7)];
        m.poly(&if s > 0.0 { [q[0], q[3], q[2], q[1]] } else { q }, c(ONE, mat::ACCENT));
        if !far {
            for k in 0..5 {
                let z = z0 + 7.0 + k as f32 * 2.6;
                let x = s * 1.112;
                let q = [Vec3::new(x, 2.8, z), Vec3::new(x, 2.8, z + 1.6), Vec3::new(x, 3.7, z + 1.6), Vec3::new(x, 3.7, z)];
                m.poly(&if s > 0.0 { [q[0], q[3], q[2], q[1]] } else { q }, dark);
            }
        }
    }
    if !far {
        m.cuboid(Vec3::new(-0.25, 4.0, z0 + 9.0), Vec3::new(0.25, 4.35, z0 + 10.0), dark);
        m.cuboid(Vec3::new(-0.9, 4.0, z1 - 5.0), Vec3::new(0.9, 4.15, z1 - 2.0), c([0.3, 0.3, 0.3], mat::ROOF));
    }
    // Lamps both ends.
    let lamp = c(ONE, mat::LAMP);
    for (z, dir) in [(z0 + 0.68, -1.0f32), (z1 - 0.88, 1.0)] {
        for s in [-0.5f32, 0.5] {
            let q = [Vec3::new(s - 0.14, 2.6, z), Vec3::new(s + 0.14, 2.6, z), Vec3::new(s + 0.14, 2.85, z), Vec3::new(s - 0.14, 2.85, z)];
            m.poly(&if dir > 0.0 { q } else { [q[1], q[0], q[3], q[2]] }, lamp);
        }
    }
    // The back of the hood.
    (m.v, m.i)
}

fn hs_end(far: bool) -> MeshData {
    let mut m = Mb::default();
    let d = dims(HS_END);
    let p = Prof { w: d.w, floor: 1.05, win0: 2.0, win1: 2.95, eave: 3.35, top: d.h, band: mat::ACCENT };
    let nose = Nose { len: 8.0, narrow: 0.45, drop: 0.7, pow: 0.9, screen: (0.15, 0.45), flat: false, low: true };
    body(&mut m, d.len, p, Some(nose), None, &[], far, ONE);
    if !far {
        roof_units(&mut m, &p, &[4.5]);
    }
    (m.v, m.i)
}

fn hs_mid(far: bool) -> MeshData {
    let mut m = Mb::default();
    let d = dims(HS_MID);
    let p = Prof { w: d.w, floor: 1.0, win0: 1.95, win1: 2.85, eave: 3.3, top: d.h, band: mat::RIBBON };
    body(&mut m, d.len - 0.3, p, None, None, &[d.len * 0.5 - 1.4], far, ONE);
    (m.v, m.i)
}

fn metro(far: bool) -> MeshData {
    let mut m = Mb::default();
    let d = dims(METRO);
    let p = Prof { w: d.w, floor: 1.05, win0: 1.9, win1: 2.85, eave: 3.25, top: d.h, band: mat::BIG };
    let nose = Nose { len: 0.5, narrow: 0.06, drop: 0.05, pow: 1.0, screen: (0.0, 0.0), flat: true, low: false };
    body(&mut m, d.len, p, Some(nose), Some(nose), &[-5.4, 0.0, 5.4], far, ONE);
    (m.v, m.i)
}

fn tram(end: bool, far: bool) -> MeshData {
    let mut m = Mb::default();
    let d = dims(if end { TRAM_END } else { TRAM_MID });
    let p = Prof { w: d.w, floor: 0.32, win0: 1.05, win1: 2.45, eave: 2.9, top: 3.25, band: mat::BIG };
    let nose = Nose { len: 1.7, narrow: 0.2, drop: 0.16, pow: 1.5, screen: (0.0, 1.0), flat: false, low: false };
    body(&mut m, d.len - 0.2, p, end.then_some(nose), None, if end { &[-1.0] } else { &[0.0] }, far, ONE);
    if !far {
        m.block(Vec3::new(-0.85, p.top - 0.05, -d.len * 0.5 + 2.6), Vec3::new(0.85, d.h, d.len * 0.5 - 1.0), 0.08, 0.15, c([0.5, 0.5, 0.5], mat::ROOF));
    }
    (m.v, m.i)
}

/// Lamps at both ends of a wagon (the last one's are lit red).
fn wagon_lamps(m: &mut Mb, len: f32, y: f32, hw: f32) {
    for (z, dir) in [(-len * 0.5 - 0.02, -1.0f32), (len * 0.5 + 0.02, 1.0)] {
        for s in [-1.0f32, 1.0] {
            let x = s * (hw - 0.3);
            let q = [Vec3::new(x - 0.12, y, z), Vec3::new(x + 0.12, y, z), Vec3::new(x + 0.12, y + 0.22, z), Vec3::new(x - 0.12, y + 0.22, z)];
            m.poly(&if dir > 0.0 { q } else { [q[1], q[0], q[3], q[2]] }, c(ONE, mat::LAMP));
        }
    }
}

fn flat(two: bool, far: bool) -> MeshData {
    let mut m = Mb::default();
    let d = dims(FLAT_2);
    let (z0, z1) = (-d.len * 0.5, d.len * 0.5);
    m.cuboid(Vec3::new(-1.35, 0.95, z0), Vec3::new(1.35, 1.25, z1), c(ONE, mat::WAGON));
    m.cuboid(Vec3::new(-0.5, 0.55, z0 + 3.0), Vec3::new(0.5, 0.95, z1 - 3.0), c(DARK, mat::UNDER));
    // ISO boxes: a 40 ft and a 20 ft (or the 40 ft alone).
    let bx = |m: &mut Mb, za: f32, l: f32, k: f32| m.cuboid(Vec3::new(-1.22, 1.25, za), Vec3::new(1.22, 3.84, za + l), [k, 0.0, 0.0, mat::BOXES]);
    bx(&mut m, z0 + 0.5, 12.19, 0.1);
    if two {
        bx(&mut m, z0 + 13.0, 6.06, 0.3);
    }
    if !far {
        wagon_lamps(&mut m, d.len, 0.75, 1.3);
    }
    (m.v, m.i)
}

fn tank(far: bool) -> MeshData {
    let mut m = Mb::default();
    let d = dims(TANK);
    let (z0, z1) = (-d.len * 0.5, d.len * 0.5);
    m.cuboid(Vec3::new(-1.3, 0.95, z0), Vec3::new(1.3, 1.2, z1), c(DARK, mat::UNDER));
    cyl_z(&mut m, 0.0, 2.45, 1.42, z0 + 1.0, z1 - 1.0, if far { 8 } else { 14 }, c(ONE, mat::WAGON));
    if !far {
        m.cuboid(Vec3::new(-0.45, 3.8, -0.45), Vec3::new(0.45, 4.05, 0.45), c(ONE, mat::WAGON));
        m.cuboid(Vec3::new(-1.0, 3.9, -0.6), Vec3::new(1.0, 3.93, 0.6), c(STEEL, mat::METAL));
        wagon_lamps(&mut m, d.len, 0.7, 1.3);
    }
    (m.v, m.i)
}

fn hopper(far: bool) -> MeshData {
    let mut m = Mb::default();
    let d = dims(HOPPER);
    let (z0, z1) = (-d.len * 0.5, d.len * 0.5);
    let w = c(ONE, mat::WAGON);
    m.block(Vec3::new(-1.5, 1.55, z0 + 0.3), Vec3::new(1.5, 3.9, z1 - 0.3), 0.0, 0.0, w);
    m.poly(&[Vec3::new(-1.45, 3.7, z1 - 0.4), Vec3::new(1.45, 3.7, z1 - 0.4), Vec3::new(1.45, 3.7, z0 + 0.4), Vec3::new(-1.45, 3.7, z0 + 0.4)], c([0.5, 0.5, 0.5], mat::LOAD));
    for k in 0..3 {
        let z = z0 + 2.5 + k as f32 * 4.5;
        m.cuboid(Vec3::new(-1.1, 0.7, z - 0.9), Vec3::new(1.1, 1.55, z + 0.9), w);
    }
    if !far {
        m.cuboid(Vec3::new(-1.3, 0.95, z0), Vec3::new(1.3, 1.2, z1), c(DARK, mat::UNDER));
        wagon_lamps(&mut m, d.len, 0.75, 1.3);
    }
    (m.v, m.i)
}

fn van(far: bool) -> MeshData {
    let mut m = Mb::default();
    let d = dims(VAN);
    let (z0, z1) = (-d.len * 0.5, d.len * 0.5);
    m.cuboid(Vec3::new(-1.3, 0.95, z0), Vec3::new(1.3, 1.2, z1), c(DARK, mat::UNDER));
    m.block(Vec3::new(-1.45, 1.2, z0 + 0.4), Vec3::new(1.45, 3.85, z1 - 0.4), 0.0, 0.0, c(ONE, mat::WAGON));
    m.block(Vec3::new(-1.45, 3.85, z0 + 0.4), Vec3::new(1.45, d.h, z1 - 0.4), 0.55, 0.0, c([0.45, 0.45, 0.45], mat::ROOF));
    if !far {
        // The sliding walls' seams.
        for s in [-1.0f32, 1.0] {
            let x = s * 1.462;
            for k in 1..4 {
                let z = z0 + 0.4 + k as f32 * (d.len - 0.8) / 4.0;
                let q = [Vec3::new(x, 1.3, z - 0.04), Vec3::new(x, 1.3, z + 0.04), Vec3::new(x, 3.8, z + 0.04), Vec3::new(x, 3.8, z - 0.04)];
                m.poly(&if s > 0.0 { [q[0], q[3], q[2], q[1]] } else { q }, c(DARK, mat::UNDER));
            }
        }
        wagon_lamps(&mut m, d.len, 0.7, 1.3);
    }
    (m.v, m.i)
}

/// A unit box (x and z -0.5..0.5, y 0..1) for the far strips: a passenger
/// train's with its band of windows.
fn far_box(pax: bool) -> MeshData {
    let mut m = Mb::default();
    let base = if pax { c(ONE, mat::PAINT) } else { c(ONE, mat::WAGON) };
    let r = |y0: f32, y1: f32, m: &mut Mb, col: [f32; 4]| {
        for s in [-1.0f32, 1.0] {
            let x = s * 0.5;
            let q = [Vec3::new(x, y0, -0.5), Vec3::new(x, y0, 0.5), Vec3::new(x, y1, 0.5), Vec3::new(x, y1, -0.5)];
            m.poly(&if s > 0.0 { [q[0], q[3], q[2], q[1]] } else { q }, col);
        }
    };
    m.cuboid(Vec3::new(-0.42, 0.0, -0.5), Vec3::new(0.42, 0.3, 0.5), c(DARK, mat::UNDER));
    if pax {
        r(0.3, 0.48, &mut m, base);
        r(0.48, 0.72, &mut m, c(ONE, mat::BAND));
        r(0.72, 0.85, &mut m, base);
    } else {
        r(0.3, 0.85, &mut m, base);
    }
    m.block(Vec3::new(-0.5, 0.85, -0.5), Vec3::new(0.5, 1.0, 0.5), 0.15, 0.0, if pax { c([0.45, 0.45, 0.45], mat::ROOF) } else { base });
    for z in [-0.5f32, 0.5] {
        let q = [Vec3::new(-0.5, 0.3, z), Vec3::new(0.5, 0.3, z), Vec3::new(0.5, 0.85, z), Vec3::new(-0.5, 0.85, z)];
        m.poly(&if z > 0.0 { q } else { [q[1], q[0], q[3], q[2]] }, base);
    }
    (m.v, m.i)
}

fn car(t: u8, far: bool) -> MeshData {
    match t {
        EMU_CAB => emu(true, far),
        EMU_MID => emu(false, far),
        COACH => coach(far),
        LOCO_E => loco_e(far),
        LOCO_D => loco_d(far),
        HS_END => hs_end(far),
        HS_MID => hs_mid(far),
        METRO => metro(far),
        TRAM_END => tram(true, far),
        TRAM_MID => tram(false, far),
        FLAT_2 => flat(true, far),
        FLAT_1 => flat(false, far),
        TANK => tank(far),
        HOPPER => hopper(far),
        _ => van(far),
    }
}

/// All the meshes, in mesh-id order (see the constants).
pub fn build() -> Vec<MeshData> {
    let mut out: Vec<MeshData> = (0..N_TYPES as u8).map(|t| car(t, false)).collect();
    out.push(bogie(false));
    out.push(pantograph());
    out.extend((0..N_TYPES as u8).map(|t| car(t, true)));
    out.push(far_box(true));
    out.push(far_box(false));
    debug_assert_eq!(out.len() as u32, N_MESHES);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_model_is_built_and_fits_its_size() {
        let all = build();
        assert_eq!(all.len() as u32, N_MESHES);
        for t in 0..N_TYPES as u8 {
            let d = dims(t);
            for (v, i) in [&all[t as usize], &all[(MID + t as u32) as usize]] {
                assert!(!v.is_empty() && i.len() % 3 == 0 && i.iter().all(|k| (*k as usize) < v.len()));
                let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
                for p in v.iter() {
                    lo = lo.min(Vec3::from(p.pos));
                    hi = hi.max(Vec3::from(p.pos));
                }
                // Within its length (lamps a little proud), width and height, on the rails.
                assert!(hi.z - lo.z <= d.len + 0.2 && hi.z - lo.z > d.len * 0.85, "type {t}: {lo} {hi}");
                assert!(hi.x - lo.x <= d.w + 0.1, "type {t}: {lo} {hi}");
                assert!(hi.y <= d.h + 0.4 && lo.y >= -0.01, "type {t}: {lo} {hi}");
            }
            // The middle models lighter than the near ones (the detail is
            // mostly in the shader: windows, seams, grime).
            let (near, mid) = (all[t as usize].1.len() / 3, all[(MID + t as u32) as usize].1.len() / 3);
            println!("type {t}: {near} triangles near, {mid} middle");
            assert!(near < 3000 && mid < near && mid < 400, "type {t}: {near} / {mid}");
        }
        let (b, f) = (all[M_BOGIE as usize].1.len() / 3, all[FAR_PAX as usize].1.len() / 3);
        println!("bogie {b}, far box {f}");
        assert!(b < 400 && f < 60);
    }
}
