//! The farm machines' models, low-poly and at real scale, built from boxes,
//! prisms and wheels: a combine harvester, its cereal header and its maize
//! header, a tractor, a grain trailer and a reversible plough. They are
//! seen from the air, a few hundred metres off at the nearest, so they are
//! shapes and colours: no lettering, no brand. Materials are inst.wgsl's
//! vehicle codes (colour alpha: 0 paint, the instance's tint; 0.25 a lamp,
//! lit at dusk; 0.5 glass; 0.75 a tail light; 1 as coloured).
//!
//! Body frame as the cars, boats and trains: x to the right, y up from the
//! ground, z aft (the front at -z). Origins: a combine's at its front axle
//! on the ground, its header's at the cutter bar's middle on the ground (so
//! the header sits `HEADER_AT` ahead of the combine's origin); a tractor's
//! at its rear axle, a trailer's and a plough's at their hitch eye.
//!
//! Sizes are typical of the machines on European farms, rounded (from
//! makers' brochures for class 7 to 8 combines, 200 hp tractors, 18 t
//! tipping trailers and six-furrow reversible ploughs; not any one model):
//! - combine, without header: 8.8 m long, 3.4 m wide over the front tyres,
//!   3.95 m to the cab roof; drive wheels 2.05 m across (800/65 R32), steered
//!   rear wheels 1.5 m, wheelbase 3.8 m; the grain tank behind the cab, the
//!   unloading auger along the left side, 7 m long, swung out to unload.
//! - cereal header 7.5 m wide (25 ft), a 1.1 m reel; maize header eight rows
//!   at 0.75 m: 6 m wide, its snouts 1.6 m long.
//! - tractor 5.0 m long, 2.5 m wide, 3.0 m to the cab roof; rear wheels 1.85
//!   m (650/85 R38), front 1.4 m, wheelbase 2.9 m.
//! - trailer 8 m long over the body, 2.55 m wide, sides 2.9 m high, a
//!   tandem axle on 1.3 m wheels, the drawbar 1.8 m.
//! - plough: six 0.4 m furrows (2.4 m worked), 7 m long, its bodies on both
//!   sides of the beam (reversible).

use crate::boats::models::Mb;
use crate::render::MeshVertex;
use glam::Vec3;

pub type MeshData = (Vec<MeshVertex>, Vec<u32>);

pub const COMBINE: u32 = 0;
pub const HEADER_CEREAL: u32 = 1;
pub const HEADER_MAIZE: u32 = 2;
pub const TRACTOR: u32 = 3;
pub const TRAILER: u32 = 4;
pub const PLOUGH: u32 = 5;
/// the combine's unloading auger folded along its side, and swung out to unload
pub const AUGER: u32 = 6;
pub const AUGER_OUT: u32 = 7;
pub const N_MESHES: u32 = 8;

/// How far ahead of the combine's origin the cutter bar is (m).
pub const HEADER_AT: f32 = 2.9;
/// From the tractor's rear axle back to its hitch (m).
pub const HITCH: f32 = 1.1;
/// The plough's length from its hitch eye to its last body.
pub const PLOUGH_LEN: f32 = 7.0;
/// The combine's length from its origin back to its tail.
pub const COMBINE_TAIL: f32 = 6.4;

const PAINT: f32 = 0.0;
const LAMP: f32 = 0.25;
const GLASS: f32 = 0.5;
const TAIL: f32 = 0.75;
const AS_IS: f32 = 1.0;

fn c(rgb: [f32; 3], m: f32) -> [f32; 4] {
    [rgb[0], rgb[1], rgb[2], m]
}
const TYRE: [f32; 3] = [0.03, 0.03, 0.03];
const RIM: [f32; 3] = [0.35, 0.33, 0.28];
const STEEL: [f32; 3] = [0.3, 0.3, 0.31];
const DARK: [f32; 3] = [0.06, 0.06, 0.06];
const ROOF_W: [f32; 3] = [0.75, 0.75, 0.73];
const GLASS_C: [f32; 3] = [0.08, 0.1, 0.11];
const WHITE: [f32; 3] = [1.0, 1.0, 1.0];

/// A wheel on an axle along x: its middle, radius, width; the tyre, a rim
/// disc on the outer face.
fn wheel(m: &mut Mb, ctr: Vec3, r: f32, w: f32, n: usize) {
    let ring = |x: f32, rr: f32| -> Vec<Vec3> {
        (0..n)
            .map(|k| {
                let a = k as f32 / n as f32 * std::f32::consts::TAU;
                ctr + Vec3::new(x, a.cos() * rr, a.sin() * rr)
            })
            .collect()
    };
    let (a, b) = (ring(-w * 0.5, r), ring(w * 0.5, r));
    for k in 0..n {
        let k1 = (k + 1) % n;
        m.poly(&[a[k], a[k1], b[k1], b[k]], c(TYRE, AS_IS));
    }
    let side = |x: f32| -> Vec<Vec3> { ring(x, r * 0.62) };
    let (sa, sb) = (side(-w * 0.5 - 0.01), side(w * 0.5 + 0.01));
    m.poly(&a.iter().rev().copied().collect::<Vec<_>>(), c(TYRE, AS_IS));
    m.poly(&b, c(TYRE, AS_IS));
    m.poly(&sa.iter().rev().copied().collect::<Vec<_>>(), c(RIM, AS_IS));
    m.poly(&sb, c(RIM, AS_IS));
}

/// A pair of wheels either side at `z`, `track` apart (centre to centre).
fn axle(m: &mut Mb, z: f32, r: f32, w: f32, track: f32, n: usize) {
    for s in [-1.0, 1.0] {
        wheel(m, Vec3::new(s * track * 0.5, r, z), r, w, n);
    }
}

/// A cab: a glass box (pillars in the paint) under a pale roof.
fn cab(m: &mut Mb, lo: Vec3, hi: Vec3, roof: f32) {
    m.cuboid(lo, Vec3::new(hi.x, lo.y + 0.25, hi.z), c(WHITE, PAINT));
    m.block(Vec3::new(lo.x + 0.04, lo.y + 0.25, lo.z + 0.04), Vec3::new(hi.x - 0.04, hi.y, hi.z - 0.04), 0.0, 0.0, c(GLASS_C, GLASS));
    for (x, z) in [(lo.x, lo.z), (hi.x - 0.08, lo.z), (lo.x, hi.z - 0.08), (hi.x - 0.08, hi.z - 0.08)] {
        m.cuboid(Vec3::new(x, lo.y + 0.25, z), Vec3::new(x + 0.08, hi.y, z + 0.08), c(DARK, AS_IS));
    }
    m.cuboid(Vec3::new(lo.x - 0.08, hi.y, lo.z - 0.12), Vec3::new(hi.x + 0.08, hi.y + roof, hi.z + 0.08), c(ROOF_W, AS_IS));
}

/// The combine without its header.
fn combine() -> MeshData {
    let mut m = Mb::default();
    let p = c(WHITE, PAINT);
    // Front drive wheels (track 2.9 m between the tyres' middles) and the steered rear ones.
    axle(&mut m, 0.0, 1.025, 0.8, 2.6, 14);
    axle(&mut m, 3.8, 0.75, 0.6, 2.4, 12);
    // The body: threshing drum and separator housing between the wheels, 1.9 m wide.
    m.cuboid(Vec3::new(-0.95, 0.55, -0.9), Vec3::new(0.95, 3.0, COMBINE_TAIL - 0.6), p);
    // Feeder house rising from the header to the drum.
    m.block(Vec3::new(-0.65, 0.5, -HEADER_AT + 0.9), Vec3::new(0.65, 1.55, -0.6), 0.0, 0.0, p);
    // The engine bay and straw chopper hood at the back, a dark grille.
    m.block(Vec3::new(-0.95, 1.0, COMBINE_TAIL - 0.6), Vec3::new(0.95, 2.4, COMBINE_TAIL), 0.0, 0.25, p);
    m.cuboid(Vec3::new(-0.8, 2.4, 3.6), Vec3::new(0.8, 3.15, 5.4), c(DARK, AS_IS));
    // Grain tank: wider than the body, behind the cab, its lids.
    m.block(Vec3::new(-1.6, 3.0, -0.3), Vec3::new(1.6, 3.75, 3.3), 0.1, 0.1, p);
    m.cuboid(Vec3::new(-1.45, 3.75, -0.15), Vec3::new(1.45, 3.82, 3.15), c(STEEL, AS_IS));
    // The cab, over the feeder house, forward of the tank.
    cab(&mut m, Vec3::new(-0.85, 2.3, -1.65), Vec3::new(0.85, 3.85, -0.25), 0.12);
    // Ladder and platform down the left, steps by the cab.
    m.cuboid(Vec3::new(-1.35, 0.4, -1.2), Vec3::new(-1.25, 2.3, -0.8), c(DARK, AS_IS));
    // Lamps: work lights on the cab roof, headlamps on the front; tail lights.
    for s in [-1.0, 1.0] {
        m.cuboid(Vec3::new(s * 0.6 - 0.1, 3.97, -1.82), Vec3::new(s * 0.6 + 0.1, 4.07, -1.76), c([1.0, 0.97, 0.9], LAMP));
        m.cuboid(Vec3::new(s * 1.1 - 0.12, 1.9, -0.95), Vec3::new(s * 1.1 + 0.12, 2.05, -0.9), c([1.0, 0.97, 0.9], LAMP));
        m.cuboid(Vec3::new(s * 0.85 - 0.1, 1.2, COMBINE_TAIL), Vec3::new(s * 0.85 + 0.1, 1.35, COMBINE_TAIL + 0.03), c([0.6, 0.05, 0.03], TAIL));
    }
    // Amber beacon on the roof.
    m.cuboid(Vec3::new(-0.1, 3.97, -0.6), Vec3::new(0.1, 4.12, -0.4), c([1.0, 0.55, 0.05], AS_IS));
    m.finish()
}

/// The unloading auger folded along the left side, its spout forward.
fn auger() -> MeshData {
    let mut m = Mb::default();
    m.beam(Vec3::new(-1.7, 3.3, 3.2), Vec3::new(-1.7, 3.4, -1.9), 0.38, 0.38, c(STEEL, AS_IS));
    m.finish()
}

/// The unloading auger swung out to the left, its spout over a trailer.
fn auger_out() -> MeshData {
    let mut m = Mb::default();
    m.beam(Vec3::new(-1.5, 3.3, 1.6), Vec3::new(-7.6, 4.2, 1.2), 0.38, 0.38, c(STEEL, AS_IS));
    m.beam(Vec3::new(-7.6, 4.2, 1.2), Vec3::new(-7.6, 3.6, 1.2), 0.3, 0.3, c(STEEL, AS_IS));
    m.finish()
}

/// A cereal header: the cutter bar 7.5 m wide, end dividers, the auger trough, the reel.
fn header_cereal() -> MeshData {
    let mut m = Mb::default();
    let p = c(WHITE, PAINT);
    let hw = 3.75;
    // Trough and back wall.
    m.cuboid(Vec3::new(-hw, 0.12, -0.2), Vec3::new(hw, 0.35, 1.5), c(STEEL, AS_IS));
    m.cuboid(Vec3::new(-hw, 0.35, 1.2), Vec3::new(hw, 1.2, 1.5), p);
    // Side sheets, their crop dividers pointed forward.
    for s in [-1.0, 1.0] {
        let x = s * hw;
        m.poly(&[Vec3::new(x, 0.1, 1.5), Vec3::new(x, 0.1, -0.5), Vec3::new(x, 0.9, 0.4), Vec3::new(x, 1.2, 1.5)], p);
        m.beam(Vec3::new(x, 0.15, -0.9), Vec3::new(x, 0.6, 0.6), 0.12, 0.12, p);
    }
    // The reel: tine bars on arms, 1.1 m across, above the cutter bar.
    let (rc, rz) = (1.45, 0.2);
    for k in 0..5 {
        let a = k as f32 / 5.0 * std::f32::consts::TAU;
        m.beam(Vec3::new(-hw + 0.1, rc + a.sin() * 0.55, rz + a.cos() * 0.55), Vec3::new(hw - 0.1, rc + a.sin() * 0.55, rz + a.cos() * 0.55), 0.06, 0.06, c(DARK, AS_IS));
    }
    for s in [-1.0, 1.0] {
        m.beam(Vec3::new(s * (hw - 0.15), rc, rz), Vec3::new(s * (hw - 0.15), 1.25, 1.4), 0.08, 0.08, p);
    }
    m.beam(Vec3::new(-hw + 0.1, rc, rz), Vec3::new(hw - 0.1, rc, rz), 0.1, 0.1, c(STEEL, AS_IS));
    m.finish()
}

/// A maize header: eight rows at 0.75 m, snouts between them.
fn header_maize() -> MeshData {
    let mut m = Mb::default();
    let p = c(WHITE, PAINT);
    let hw = 3.0;
    m.cuboid(Vec3::new(-hw, 0.3, 0.4), Vec3::new(hw, 1.1, 1.5), p);
    for k in 0..9 {
        let x = -hw + k as f32 * 0.75;
        m.block(Vec3::new(x - 0.17, 0.25, -1.2), Vec3::new(x + 0.17, 0.75, 0.4), 0.12, 0.0, p);
        m.poly(&[Vec3::new(x - 0.17, 0.25, -1.2), Vec3::new(x + 0.17, 0.25, -1.2), Vec3::new(x, 0.3, -1.9)], p);
        m.poly(&[Vec3::new(x + 0.05, 0.75, -1.2), Vec3::new(x - 0.05, 0.75, -1.2), Vec3::new(x, 0.3, -1.9)], p);
    }
    m.finish()
}

/// A tractor: bonnet over the engine, the cab over the rear axle, big rear wheels.
fn tractor() -> MeshData {
    let mut m = Mb::default();
    let p = c(WHITE, PAINT);
    axle(&mut m, 0.0, 0.925, 0.65, 1.95, 14);
    axle(&mut m, -2.9, 0.7, 0.5, 1.95, 12);
    // Chassis and engine under the bonnet, the front weight block.
    m.cuboid(Vec3::new(-0.45, 0.45, -3.9), Vec3::new(0.45, 1.1, 0.4), c(DARK, AS_IS));
    m.block(Vec3::new(-0.55, 1.0, -3.85), Vec3::new(0.55, 1.95, -0.9), 0.05, 0.0, p);
    m.cuboid(Vec3::new(-0.5, 0.4, -4.4), Vec3::new(0.5, 1.1, -3.9), c(DARK, AS_IS));
    // Mudguards over the rear wheels.
    for s in [-1.0, 1.0] {
        m.cuboid(Vec3::new(s * 1.3 - 0.35, 1.9, -0.7), Vec3::new(s * 1.3 + 0.35, 1.97, 0.7), p);
    }
    // Exhaust stack by the front right pillar.
    m.cylinder(Vec3::new(0.62, 1.9, -1.0), 0.07, 0.07, 1.1, 6, c(DARK, AS_IS));
    cab(&mut m, Vec3::new(-0.8, 1.15, -1.0), Vec3::new(0.8, 2.85, 0.75), 0.13);
    // Lamps: in the grille, on the cab roof; tail lights on the mudguards.
    for s in [-1.0, 1.0] {
        m.cuboid(Vec3::new(s * 0.35 - 0.1, 1.55, -3.9), Vec3::new(s * 0.35 + 0.1, 1.68, -3.86), c([1.0, 0.97, 0.9], LAMP));
        m.cuboid(Vec3::new(s * 0.55 - 0.1, 2.9, -1.12), Vec3::new(s * 0.55 + 0.1, 3.0, -1.06), c([1.0, 0.97, 0.9], LAMP));
        m.cuboid(Vec3::new(s * 1.3 - 0.1, 1.75, 0.7), Vec3::new(s * 1.3 + 0.1, 1.88, 0.73), c([0.6, 0.05, 0.03], TAIL));
    }
    // The hitch.
    m.cuboid(Vec3::new(-0.15, 0.45, 0.4), Vec3::new(0.15, 0.6, HITCH), c(DARK, AS_IS));
    m.finish()
}

/// A tipping grain trailer behind its drawbar.
fn trailer() -> MeshData {
    let mut m = Mb::default();
    let p = c(WHITE, PAINT);
    let z0 = 1.8;
    m.beam(Vec3::new(0.0, 0.55, 0.0), Vec3::new(0.0, 0.9, z0), 0.2, 0.2, c(DARK, AS_IS));
    axle(&mut m, z0 + 5.0, 0.65, 0.55, 2.0, 12);
    axle(&mut m, z0 + 6.4, 0.65, 0.55, 2.0, 12);
    // The body: a hopper of steel sides, flared, a little load of grain showing.
    m.cuboid(Vec3::new(-1.0, 1.0, z0), Vec3::new(1.0, 1.3, z0 + 8.0), c(DARK, AS_IS));
    m.block(Vec3::new(-1.15, 1.3, z0), Vec3::new(1.15, 2.9, z0 + 8.0), -0.12, 0.0, p);
    m.cuboid(Vec3::new(-1.15, 2.6, z0 + 0.1), Vec3::new(1.15, 2.62, z0 + 7.9), c([0.42, 0.33, 0.15], AS_IS));
    for s in [-1.0, 1.0] {
        m.cuboid(Vec3::new(s * 0.8 - 0.1, 1.05, z0 + 8.0), Vec3::new(s * 0.8 + 0.1, 1.2, z0 + 8.03), c([0.6, 0.05, 0.03], TAIL));
    }
    m.finish()
}

/// A reversible plough: the headstock, a long beam slanting back to the
/// land side, six bodies under it and six over (turned up), a depth wheel.
fn plough() -> MeshData {
    let mut m = Mb::default();
    let p = c(WHITE, PAINT);
    m.cuboid(Vec3::new(-0.5, 0.4, 0.0), Vec3::new(0.5, 1.3, 0.5), p);
    // The beam runs back and to the right, the furrow side, over the 2.4 m worked.
    let (a, b) = (Vec3::new(0.0, 0.9, 0.5), Vec3::new(1.8, 0.9, PLOUGH_LEN - 0.4));
    m.beam(a, b, 0.2, 0.25, p);
    for k in 0..6 {
        let t = (k as f32 + 0.5) / 6.0;
        let q = a + (b - a) * t;
        // A leg down to the body (mouldboard, share), and the one turned up over it.
        m.cuboid(Vec3::new(q.x - 0.05, 0.25, q.z - 0.1), Vec3::new(q.x + 0.05, 0.8, q.z + 0.1), c(STEEL, AS_IS));
        m.block(Vec3::new(q.x - 0.35, 0.0, q.z - 0.5), Vec3::new(q.x + 0.15, 0.35, q.z + 0.3), 0.0, 0.1, c(STEEL, AS_IS));
        m.cuboid(Vec3::new(q.x - 0.05, 1.0, q.z - 0.1), Vec3::new(q.x + 0.05, 1.5, q.z + 0.1), c(STEEL, AS_IS));
        m.block(Vec3::new(q.x - 0.15, 1.45, q.z - 0.5), Vec3::new(q.x + 0.35, 1.8, q.z + 0.3), 0.0, 0.1, c(STEEL, AS_IS));
    }
    wheel(&mut m, Vec3::new(b.x + 0.3, 0.38, b.z + 0.1), 0.38, 0.25, 10);
    m.finish()
}

pub fn build() -> Vec<MeshData> {
    let out = vec![combine(), header_cereal(), header_maize(), tractor(), trailer(), plough(), auger(), auger_out()];
    debug_assert_eq!(out.len() as u32, N_MESHES);
    out
}
