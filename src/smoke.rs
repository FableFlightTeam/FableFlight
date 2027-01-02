//! Smoke and steam in the world: wood smoke from the houses' chimneys on
//! cold mornings and evenings, steam from power stations' cooling towers and
//! factory stacks, bonfires in the country in autumn. The plumes drift with
//! the wind at their height and the gusts (shaders/smoke.wgsl), so a pilot
//! can read the wind from them as from a windsock.
//!
//! Where:
//! - The houses: the chimneys the scenery puts on houses and terraces
//!   (buildings.rs, one fire to a house), from its building tiles near the
//!   camera. Which smoke follows the cold: the day's temperature near the
//!   ground (the real weather's, else the season's from the snow line,
//!   with the day's swing: coldest at dawn) sets how many houses heat at
//!   all; of those, a share burn wood (more in villages than in towns), lit
//!   in the morning and the evening, banked down by day and at night; on
//!   frosty days more houses show the white wisp of a gas boiler's flue.
//!   Which house and when is made up, seeded by the house and the day.
//! - Chimney stacks and cooling towers: every one OpenStreetMap knows
//!   (assets/mkstacks.py packs them into assets/stacks.bin.gz; data ©
//!   OpenStreetMap contributors, ODbL). Whether one is working is made up
//!   (seeded by the day: most cooling towers, a share of the stacks; none
//!   tagged out of use). Its plume is the water condensing in the air, so
//!   it is long on a cold damp day and short on a warm dry afternoon. The
//!   stacks the map has no building for are drawn here (a tapered shaft,
//!   banded red and white from 100 m), as are the natural-draught towers (a
//!   hyperboloid shell on its ring of legs), their outlines left out of the
//!   scenery (sources.rs).
//! - Bonfires: by some of the buildings in the country (a yard clear of
//!   buildings and streets, buildings.rs), in autumn and late winter, on
//!   dry, quiet days between mid-morning and late afternoon: made up.
//!
//! How: nothing is simulated per puff. A plume is one instance (`GpuPlume`)
//! whose source, winds, rise, life and clock the shader makes its puffs
//! from. The sources are gathered round the camera now and then (the
//! stacks when the camera has moved a good way, a house tile or two a
//! frame in turn, the nearest lit houses once a second), and each frame
//! only those are culled against the view, given a level of detail (far
//! plumes draw a half or a quarter of their puffs) and capped by the
//! setting (`caps`). Plume rise: a buoyant rise that levels off (lower in
//! wind, capped by a stable morning's inversion), radii and lives typical
//! of each kind (made up, after Briggs' plume rise for the shape).
//!
//! Not modelled: smoke lit by the town's lights at night, plumes of
//! industry other than the mapped stacks, the plumes' shadows, smoke
//! pooling in valleys, wildfires.

use crate::geo::{self, TileId};
use crate::graphics::Level;
use crate::render::{Inst, MeshVertex};
use glam::{DVec3, Vec3};
use rustc_hash::FxHashMap as HashMap;
use std::io::Read;
use std::sync::OnceLock;

/// Puffs a plume holds over its life (smoke.wgsl PUFFS).
pub const PUFFS: u32 = 24;
/// The draw groups: far plumes every fourth puff, then every second, then all
/// (drawn in this order, far to near).
pub const STRIDES: [u32; 3] = [4, 2, 1];
/// Plumes the GPU buffer holds.
pub const MAX_PLUMES: usize = 1536;

/// One plume (smoke.wgsl `Plume`).
#[repr(C)]
#[derive(Clone, Copy, Default, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct GpuPlume {
    /// xyz the source relative to the camera (m), w its radius (m)
    pub src: [f32; 4],
    /// xyz the wind at the source (planet frame, m/s), w how far above it the plume levels off (m)
    pub wlo: [f32; 4],
    /// xyz the wind up there, w the rise's time constant (s)
    pub whi: [f32; 4],
    /// x optical depth through a puff as it leaves, y life (s), z spread (m/s), w seed 0..1
    pub look: [f32; 4],
    /// x kind + 8 stride + 64 when drawn back to front, y puffs emitted (mod 4096), z phase 0..1, w fade 0..1
    pub cyc: [f32; 4],
}

/// This frame's plumes for the renderer: `groups[k]` of them drawn with
/// `STRIDES[k]`, one group after the other in `plumes`.
#[derive(Default)]
pub struct DrawData {
    pub plumes: Vec<GpuPlume>,
    pub groups: [u32; 3],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// a house's wood fire
    Wood = 0,
    /// a house's gas boiler (a white wisp on a frosty day)
    Boiler = 1,
    /// a factory's or a power station's chimney stack
    Stack = 2,
    /// a natural-draught cooling tower
    Tower = 3,
    /// a bank of mechanical-draught cooling cells
    Cells = 4,
    /// a bonfire
    Fire = 5,
}

/// What the setting allows: how far the stacks', the cooling towers', the
/// houses' and the bonfires' plumes are drawn (m), how many plumes at most.
#[derive(Clone, Copy, Debug)]
pub struct Caps {
    pub stacks: f64,
    pub towers: f64,
    pub houses: f64,
    pub fires: f64,
    pub max: usize,
}

pub fn caps(level: Level) -> Caps {
    match level {
        Level::Off => Caps { stacks: 0.0, towers: 0.0, houses: 0.0, fires: 0.0, max: 0 },
        Level::Low => Caps { stacks: 12_000.0, towers: 35_000.0, houses: 2_500.0, fires: 5_000.0, max: 256 },
        Level::Medium => Caps { stacks: 20_000.0, towers: 55_000.0, houses: 4_000.0, fires: 8_000.0, max: 640 },
        Level::High => Caps { stacks: 30_000.0, towers: 80_000.0, houses: 6_000.0, fires: 12_000.0, max: 1024 },
        Level::Ultra => Caps { stacks: 30_000.0, towers: 80_000.0, houses: 7_000.0, fires: 12_000.0, max: MAX_PLUMES },
    }
}

// -------------------------------------------------------------------- data

/// A chimney stack or a cooling tower from the pack.
#[derive(Clone, Copy, Debug)]
pub struct Stack {
    /// degrees
    pub lat: f64,
    pub lon: f64,
    /// 0 chimney, 1 natural-draught cooling tower, 2 mechanical-draught cells
    pub kind: u8,
    /// 1 an outline the map's building layer draws, 2 out of use
    pub flags: u8,
    /// tagged height (m, 0 unknown)
    pub height: f32,
    /// the outline's radius (m, 0 a point)
    pub radius: f32,
    /// 0 not tagged, 1 brick, 2 concrete, 3 steel
    pub material: u8,
}

pub const F_DRAWN: u8 = 1;
pub const F_DEAD: u8 = 2;

pub struct Data {
    raw: Vec<u8>,
    /// per 1 x 1 degree cell: where its records start, how many
    cells: HashMap<(i16, i16), (usize, u32)>,
}

impl Data {
    pub fn parse(gz: &[u8]) -> Data {
        let mut raw = Vec::new();
        flate2::read::GzDecoder::new(gz).read_to_end(&mut raw).expect("stacks pack");
        assert_eq!(&raw[0..4], b"FFST", "stacks: not a pack");
        let u32_at = |p: usize| u32::from_le_bytes(raw[p..p + 4].try_into().unwrap());
        assert_eq!(u32_at(4), 1, "stacks: unknown version (rebuild it with assets/mkstacks.py)");
        let n = u32_at(8) as usize;
        let mut cells = HashMap::with_capacity_and_hasher(n, Default::default());
        let mut p = 12 + n * 8;
        for k in 0..n {
            let q = 12 + k * 8;
            let la = i16::from_le_bytes([raw[q], raw[q + 1]]);
            let lo = i16::from_le_bytes([raw[q + 2], raw[q + 3]]);
            let c = u32_at(q + 4);
            cells.insert((la, lo), (p, c));
            p += c as usize * 8;
        }
        assert_eq!(p, raw.len(), "stacks: pack cut short");
        Data { raw, cells }
    }

    fn read(&self, p: usize, cell: (i16, i16)) -> Stack {
        let r = &self.raw;
        let u16_at = |q: usize| u16::from_le_bytes([r[q], r[q + 1]]);
        Stack {
            lat: cell.0 as f64 + u16_at(p) as f64 / 65536.0,
            lon: cell.1 as f64 + u16_at(p + 2) as f64 / 65536.0,
            kind: r[p + 4] & 3,
            flags: r[p + 4] >> 2,
            height: r[p + 5] as f32,
            radius: r[p + 6] as f32 * 0.5,
            material: r[p + 7],
        }
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn len(&self) -> usize {
        self.cells.values().map(|c| c.1 as usize).sum()
    }

    /// The stacks within `km` of (lat, lon) (degrees), each with a steady id, into `out`.
    pub fn near(&self, lat: f64, lon: f64, km: f64, out: &mut Vec<(u64, Stack)>) {
        let dlat = km / 111.0;
        let dlon = km / (111.0 * lat.to_radians().cos().max(0.05));
        for la in (lat - dlat).floor() as i32..=(lat + dlat).floor() as i32 {
            for lo in (lon - dlon).floor() as i32..=(lon + dlon).floor() as i32 {
                let lo_w = (lo + 180).rem_euclid(360) - 180;
                let cell = (la as i16, lo_w as i16);
                let Some(&(p0, c)) = self.cells.get(&cell) else { continue };
                for k in 0..c as usize {
                    let p = p0 + k * 8;
                    let s = self.read(p, cell);
                    let dy = (s.lat - lat) * 111.0;
                    let mut dx = s.lon - lon;
                    dx -= 360.0 * (dx / 360.0).round();
                    let dx = dx * 111.0 * lat.to_radians().cos();
                    if dx * dx + dy * dy < km * km {
                        out.push((p as u64, s));
                    }
                }
            }
        }
    }
}

pub fn data() -> &'static Data {
    static D: OnceLock<Data> = OnceLock::new();
    D.get_or_init(|| Data::parse(include_bytes!("../assets/stacks.bin.gz")))
}

/// A stack's height (m): as tagged, else made up from its kind and outline:
/// a chimney 30 m (eight times its radius where it is an outline), a
/// natural-draught tower 2.4 times its base radius (the shells are a little
/// taller than they are wide), a bank of cells as the scenery draws an
/// untagged building (6 m).
pub fn stack_height(s: &Stack) -> f32 {
    if s.height > 0.0 {
        return match s.kind {
            1 => s.height.clamp(30.0, 220.0),
            _ => s.height.clamp(4.0, 420.0),
        };
    }
    match s.kind {
        0 if s.radius > 0.0 => (s.radius * 8.0).clamp(15.0, 120.0),
        0 => 30.0,
        1 if s.radius > 0.0 => (s.radius * 2.4).clamp(50.0, 200.0),
        1 => 110.0,
        _ => 6.0,
    }
}

/// A chimney mapped as a short outline the building layer draws: one on a
/// roof (a building part), left to the scenery's buildings, its smoke from
/// the tagged height (made up: under 20 m).
pub fn on_roof(s: &Stack) -> bool {
    s.kind == 0 && s.flags & F_DRAWN != 0 && s.radius > 0.0 && s.height > 0.0 && s.height < 20.0
}

/// A stack's base radius and its top's (m).
pub fn stack_radii(s: &Stack, h: f32) -> (f32, f32) {
    match s.kind {
        0 => {
            let rb = if s.radius > 0.0 { (s.radius * 0.95).clamp(0.6, 12.0) } else { (0.6 + h / 30.0).min(8.0) };
            (rb, rb * TAPER)
        }
        1 => {
            let rb = if s.radius > 0.0 { s.radius.clamp(15.0, 90.0) } else { h / 2.4 };
            (rb, rb * HYP_TOP)
        }
        _ => {
            let r = if s.radius > 0.0 { s.radius.min(40.0) } else { 6.0 };
            (r, (r * 0.6).min(12.0))
        }
    }
}

/// Where the stacks this module draws stand in a tile (tile units, its
/// `extent` a side), with the largest footprint (m²) that can be theirs:
/// the scenery leaves out the building mapped there (sources.rs).
pub fn in_tile(id: TileId, extent: f32) -> Vec<([f32; 2], f32)> {
    let (la0, lo0) = id.lat_lon(0.0, 0.0);
    let (la1, lo1) = id.lat_lon(1.0, 1.0);
    let (lat, lon) = (((la0 + la1) * 0.5).to_degrees(), ((lo0 + lo1) * 0.5).to_degrees());
    let km = id.width_m() / 1000.0 * 0.75;
    let (x0, x1) = (geo::lon_to_merc_x(lo0), geo::lon_to_merc_x(lo1));
    let (y0, y1) = (geo::lat_to_merc_y(la0), geo::lat_to_merc_y(la1));
    let mut near = Vec::new();
    data().near(lat, lon, km, &mut near);
    near.into_iter()
        .filter(|(_, s)| s.radius > 0.0 && (s.kind == 1 || (s.kind == 0 && !on_roof(s))))
        .filter_map(|(_, s)| {
            let u = (geo::lon_to_merc_x(s.lon.to_radians()) - x0) / (x1 - x0);
            let v = (geo::lat_to_merc_y(s.lat.to_radians()) - y0) / (y1 - y0);
            let area = 1.6 * std::f32::consts::PI * s.radius * s.radius + 30.0;
            ((0.0..1.0).contains(&u) && (0.0..1.0).contains(&v)).then(|| ([(u * extent as f64) as f32, (v * extent as f64) as f32], area))
        })
        .collect()
}

// ------------------------------------------------------------------ models

/// Mesh pieces: a chimney's shaft plain and banded (unit height, base radius
/// 1, tapering to TAPER), a natural-draught cooling tower (unit height, base
/// radius 1), each near and far.
const SHAFT: u32 = 0;
const SHAFT_BANDS: u32 = 1;
const TOWER: u32 = 2;
const SHAFT_FAR: u32 = 3;
const SHAFT_BANDS_FAR: u32 = 4;
const TOWER_FAR: u32 = 5;
pub const N_MESHES: u32 = 6;
/// The first mesh id of the stacks among the instanced solids.
pub const BASE: u32 = crate::helis::BASE + crate::helis::models::N_MESHES;

/// A chimney's top radius against its base.
const TAPER: f32 = 0.62;
/// A cooling tower's shell (in units of its base radius and its height):
/// the throat's radius and height, the top's radius, the height of the legs.
const HYP_THROAT: f32 = 0.58;
const HYP_THROAT_AT: f32 = 0.78;
const HYP_TOP: f32 = 0.625;
const HYP_LEGS: f32 = 0.07;
/// From this many metres a chimney is banded red and white (the obstacle marking).
const BANDED_FROM: f32 = 100.0;
/// Up to here the full models, beyond them the light ones; stacks drawn this far.
const MODEL_NEAR: f64 = 2_500.0;
const MODEL_FAR: f64 = 12_000.0;

/// inst.wgsl's materials (colour alpha): 0 paint (the instance's tint), 1 as coloured.
const PAINT: f32 = 0.0;
const PLAIN: f32 = 1.0;

/// A surface of revolution about +y: `profile` (radius, height) from the
/// bottom up, `n` sides, normals from the profile's slope; facing in when
/// `inward`. Open at both ends.
fn lathe(v: &mut Vec<MeshVertex>, idx: &mut Vec<u32>, profile: &[(f32, f32)], n: usize, col: [f32; 4], inward: bool) {
    let b = v.len() as u32;
    let m = profile.len();
    for k in 0..=n {
        let a = k as f32 / n as f32 * std::f32::consts::TAU;
        let (ca, sa) = (a.cos(), a.sin());
        for j in 0..m {
            let (r, y) = profile[j];
            // The slope here, from the neighbours.
            let (r0, y0) = profile[j.saturating_sub(1)];
            let (r1, y1) = profile[(j + 1).min(m - 1)];
            let (dr, dy) = (r1 - r0, y1 - y0);
            let nn = Vec3::new(ca * dy, -dr, sa * dy).normalize_or_zero();
            let nn = if inward { -nn } else { nn };
            v.push(MeshVertex { pos: [ca * r, y, sa * r], nrm: nn.into(), col });
        }
    }
    for k in 0..n as u32 {
        for j in 0..m as u32 - 1 {
            let (p, q) = (b + k * m as u32 + j, b + (k + 1) * m as u32 + j);
            if inward {
                idx.extend([p, p + 1, q + 1, p, q + 1, q]);
            } else {
                idx.extend([p, q, q + 1, p, q + 1, p + 1]);
            }
        }
    }
}

/// The shell's radius at height `y` (unit height, base radius 1): a hyperboloid through the throat and the foot.
fn hyp_radius(y: f32) -> f32 {
    let b = HYP_THROAT_AT / ((1.0 / HYP_THROAT).powi(2) - 1.0).sqrt();
    HYP_THROAT * (1.0 + ((y - HYP_THROAT_AT) / b).powi(2)).sqrt()
}

pub fn models() -> Vec<(Vec<MeshVertex>, Vec<u32>)> {
    let concrete = [0.36, 0.355, 0.34, PAINT];
    let inside = [0.2, 0.2, 0.19, PLAIN];
    let soot = [0.05, 0.045, 0.04, PLAIN];
    let dark = [0.03, 0.03, 0.03, PLAIN];
    let mut out = Vec::new();
    for (n_shaft, n_tower, near) in [(20usize, 40usize, true), (8, 14, false)] {
        for banded in [false, true] {
            let (mut v, mut i) = (Vec::new(), Vec::new());
            let r = |y: f32| 1.0 + (TAPER - 1.0) * y;
            if banded {
                // Seven bands, red (the tint) and white, the top one red.
                for k in 0..7 {
                    let (y0, y1) = (k as f32 / 7.0, (k + 1) as f32 / 7.0);
                    let c = if k % 2 == 0 { [0.62, 0.62, 0.6, PLAIN] } else { [0.0, 0.0, 0.0, PAINT] };
                    lathe(&mut v, &mut i, &[(r(y0), y0), (r(y1), y1)], n_shaft, c, false);
                }
            } else {
                lathe(&mut v, &mut i, &[(1.0, 0.0), (r(0.96), 0.96)], n_shaft, [0.0, 0.0, 0.0, PAINT], false);
                // The top blackened by the smoke.
                lathe(&mut v, &mut i, &[(r(0.96), 0.96), (r(1.0), 1.0)], n_shaft, soot, false);
            }
            // The flue: a dark disc just under the rim.
            let top: Vec<MeshVertex> = (0..n_shaft)
                .map(|k| {
                    let a = k as f32 / n_shaft as f32 * std::f32::consts::TAU;
                    MeshVertex { pos: [a.cos() * r(1.0) * 0.8, 0.995, a.sin() * r(1.0) * 0.8], nrm: [0.0, 1.0, 0.0], col: dark }
                })
                .collect();
            let b = v.len() as u32;
            v.extend(top);
            for k in 1..n_shaft as u32 - 1 {
                i.extend([b, b + k + 1, b + k]);
            }
            out.push((v, i));
        }
        // The cooling tower: the shell from the top of its legs, the inside
        // darker, the ring of legs and the dark gap under the shell.
        let (mut v, mut i) = (Vec::new(), Vec::new());
        let rows = if near { 14 } else { 6 };
        let prof: Vec<(f32, f32)> = (0..=rows)
            .map(|j| {
                let y = HYP_LEGS + (1.0 - HYP_LEGS) * j as f32 / rows as f32;
                (hyp_radius(y), y)
            })
            .collect();
        lathe(&mut v, &mut i, &prof, n_tower, concrete, false);
        let inner: Vec<(f32, f32)> = prof.iter().map(|(r, y)| (r * 0.985, *y)).collect();
        lathe(&mut v, &mut i, &inner, n_tower, inside, true);
        // The basin's water, deep in shadow, seen past the legs and from above.
        lathe(&mut v, &mut i, &[(0.0, 0.01), (hyp_radius(HYP_LEGS) * 0.98, 0.012)], n_tower, dark, true);
        if near {
            // Diagonal legs in pairs.
            let rl = hyp_radius(HYP_LEGS);
            let legs = 44;
            for k in 0..legs {
                let a = k as f32 / legs as f32 * std::f32::consts::TAU;
                let s = if k % 2 == 0 { 1.0 } else { -1.0 };
                let a1 = a + s * 0.07;
                let foot = Vec3::new(a.cos() * rl * 1.01, 0.0, a.sin() * rl * 1.01);
                let head = Vec3::new(a1.cos() * rl, HYP_LEGS, a1.sin() * rl);
                beam(&mut v, &mut i, foot, head, 0.006, concrete);
            }
        } else {
            // Far off the legs are a darker band.
            let rl = hyp_radius(HYP_LEGS);
            lathe(&mut v, &mut i, &[(rl, 0.0), (rl, HYP_LEGS)], n_tower, [0.12, 0.12, 0.115, PLAIN], false);
        }
        out.push((v, i));
    }
    debug_assert_eq!(out.len() as u32, N_MESHES);
    out
}

/// A square post from `a` to `b`, `w` across.
fn beam(v: &mut Vec<MeshVertex>, idx: &mut Vec<u32>, a: Vec3, b: Vec3, w: f32, col: [f32; 4]) {
    let d = (b - a).normalize_or_zero();
    let s = d.cross(Vec3::Y).normalize_or(Vec3::X) * w;
    let u = s.cross(d).normalize_or_zero() * w;
    let q = [a - s - u, a + s - u, a + s + u, a - s + u];
    let r = [b - s - u, b + s - u, b + s + u, b - s + u];
    for k in 0..4 {
        let k1 = (k + 1) % 4;
        let n = ((q[k] + q[k1]) * 0.5 - a).normalize_or_zero();
        let base = v.len() as u32;
        for p in [q[k], q[k1], r[k1], r[k]] {
            v.push(MeshVertex { pos: p.into(), nrm: n.into(), col });
        }
        idx.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }
}

/// Linear paint of a stack by its material: brick, concrete (the default), steel.
fn stack_paint(m: u8, seed: u64) -> [f32; 3] {
    let k = 0.85 + 0.3 * unit(seed, 3) as f32;
    match m {
        1 => [0.25 * k, 0.09 * k, 0.06 * k],
        3 => [0.3 * k, 0.3 * k, 0.31 * k],
        _ => [0.33 * k, 0.32 * k, 0.3 * k],
    }
}

// --------------------------------------------------------------- the air

/// The weather the plumes are made for, round the camera.
#[derive(Clone, Copy, Debug)]
pub struct Env {
    /// game time (s): the puffs' clock
    pub time: f64,
    pub doy: f64,
    pub utc: f64,
    /// the air's temperature near the ground (°C)
    pub temp: f64,
    /// relative humidity near the ground (0..1)
    pub humid: f64,
    /// rain falling at the camera (0..1)
    pub rain: f64,
    /// 0 a sunny afternoon's mixing .. 1 a clear calm night's inversion (weather.rs `stability`)
    pub stability: f64,
    /// the steady wind (planet frame, m/s) at WIND_H metres above the ground round the camera
    pub wind: [DVec3; 5],
}

pub const WIND_H: [f64; 5] = [10.0, 40.0, 120.0, 300.0, 700.0];

impl Env {
    /// The wind `agl` metres above the ground, made level at `up`.
    pub fn wind_at(&self, agl: f64, up: DVec3) -> DVec3 {
        let h = agl.max(WIND_H[0]);
        let mut w = self.wind[4];
        for k in 0..4 {
            if h <= WIND_H[k + 1] {
                let t = (h - WIND_H[k]) / (WIND_H[k + 1] - WIND_H[k]);
                w = self.wind[k].lerp(self.wind[k + 1], t);
                break;
            }
        }
        w - up * w.dot(up)
    }

    /// How long and dense a plume of condensed water stays (0 a warm dry
    /// afternoon .. 1 a raw damp winter's morning).
    pub fn moist(&self) -> f64 {
        0.5 * ((self.humid - 0.35) / 0.55).clamp(0.0, 1.0) + 0.5 * ((20.0 - self.temp) / 22.0).clamp(0.0, 1.0)
    }
}

fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How much the houses heat (0 none .. 1 all of them that can): from the
/// air's temperature (°C), as the degree-days count it (no heating from
/// about 16 °C).
pub fn heating(temp: f64) -> f64 {
    smooth(16.0, 1.0, temp)
}

/// When a wood fire burns over the day (`local` hours): lit in the
/// morning, banked down by day, burning all evening, out at night (made up).
pub fn fire_hours(local: f64) -> f64 {
    let h = local.rem_euclid(24.0);
    let morning = smooth(5.5, 7.0, h) * (1.0 - smooth(9.0, 11.0, h));
    let evening = smooth(15.5, 17.5, h) * (1.0 - smooth(22.0, 23.5, h));
    (0.12 + 0.3 * smooth(9.0, 11.0, h) * (1.0 - smooth(15.5, 17.5, h))).max(morning).max(evening)
}

/// How likely a bonfire is on a day of the year (the north's calendar): the
/// autumn's leaves and prunings from late September to November, the late
/// winter's (February, March) less (made up).
pub fn bonfire_season(season_day: f64) -> f64 {
    let d = season_day.rem_euclid(365.0);
    let autumn = smooth(262.0, 285.0, d) * (1.0 - smooth(320.0, 340.0, d));
    let spring = smooth(35.0, 50.0, d) * (1.0 - smooth(80.0, 95.0, d)) * 0.5;
    autumn.max(spring)
}

fn hash(a: u64) -> u64 {
    let mut h = a.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    h ^= h >> 31;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^ (h >> 29)
}
fn unit(h: u64, k: u32) -> f64 {
    (hash(h ^ (k as u64).wrapping_mul(0xD6E8_FEB8_6659_FD93)) >> 11) as f64 / (1u64 << 53) as f64
}

// ----------------------------------------------------------- the plumes

/// A plume's shape for its kind and the weather: radius at the source, the
/// height it levels off at above it, the rise's time constant, life,
/// spread, optical depth (the made-up typical values, see the module notes).
#[derive(Clone, Copy, Debug, Default)]
struct Shape {
    r0: f32,
    rise: f32,
    tr: f32,
    life: f32,
    spread: f32,
    tau: f32,
}

fn shape(kind: Kind, r0: f32, env: &Env, wind: f64, seed: u64) -> Shape {
    let s = env.stability;
    let moist = env.moist();
    let u = wind.max(0.3);
    let vary = 0.75 + 0.5 * unit(seed, 7);
    // A stable morning's inversion caps the rise: the smoke spreads out in a layer.
    let cap = |h: f64, low: f64| h.min(low + (h - low).max(0.0) * (1.0 - 0.85 * s));
    match kind {
        Kind::Wood => Shape {
            r0: r0.max(0.18),
            rise: cap(36.0 / (1.0 + u / 1.4) + 4.0, 10.0) as f32 * vary as f32,
            tr: 7.0,
            life: (19.0 + 18.0 * moist) as f32 * vary as f32,
            spread: (0.055 + 0.04 * u) as f32,
            tau: (2.6 + 2.0 * unit(seed, 8)) as f32,
        },
        Kind::Boiler => Shape {
            r0: 0.12,
            rise: (5.0 / (1.0 + u / 1.5) + 1.0) as f32,
            tr: 2.0,
            life: (4.0 + 10.0 * smooth(7.0, -6.0, env.temp) * (0.4 + 0.6 * moist)) as f32,
            spread: (0.18 + 0.08 * u) as f32,
            tau: 3.3,
        },
        Kind::Stack => Shape {
            r0,
            rise: cap(70.0 / (1.0 + u / 3.0) * vary, 25.0) as f32,
            tr: 18.0,
            life: ((35.0 + 230.0 * moist * moist) * vary) as f32,
            spread: (0.45 + 0.12 * u) as f32,
            tau: (1.4 + 1.6 * moist) as f32,
        },
        Kind::Tower => Shape {
            r0,
            rise: cap(380.0 / (1.0 + u / 4.0) * vary, 120.0) as f32,
            tr: 55.0,
            life: ((110.0 + 520.0 * moist * moist) * vary) as f32,
            spread: (1.1 + 0.18 * u) as f32,
            tau: (4.5 + 3.5 * moist) as f32,
        },
        Kind::Cells => Shape {
            r0,
            rise: cap(45.0 / (1.0 + u / 3.0), 20.0) as f32,
            tr: 12.0,
            life: ((30.0 + 140.0 * moist * moist) * vary) as f32,
            spread: (0.6 + 0.12 * u) as f32,
            tau: (2.5 + 2.0 * moist) as f32,
        },
        Kind::Fire => Shape {
            r0: 1.1,
            rise: cap(40.0 / (1.0 + u / 2.0) * vary, 15.0) as f32,
            tr: 11.0,
            life: (80.0 + 40.0 * moist) as f32,
            spread: (0.3 + 0.1 * u) as f32,
            tau: (2.8 + 1.5 * unit(seed, 9)) as f32,
        },
    }
}

/// A plume as gathered: where, what, and its clock.
#[derive(Clone, Copy, Debug)]
struct Src {
    /// the top of the stack or chimney (planet frame)
    pos: DVec3,
    kind: Kind,
    seed: u64,
    /// the source's own radius (m)
    r0: f32,
    /// burning now (or about to), and how far it has come up (0..1)
    want: bool,
    on: f32,
    /// puffs emitted (fractional) and when it was last drawn (game s)
    clock: f64,
    t_last: f64,
    /// not yet decided: what it is first found doing it is already doing (no fade in)
    fresh: bool,
    /// its shape and the winds at its foot and where it levels off, for the
    /// weather now (made again now and then, not every frame)
    prep: Option<(Shape, Vec3, Vec3)>,
}

impl Src {
    fn new(pos: DVec3, kind: Kind, seed: u64, r0: f32) -> Self {
        Src { pos, kind, seed, r0, want: false, on: 0.0, clock: unit(seed, 11) * 4096.0, t_last: f64::NAN, fresh: true, prep: None }
    }

    /// Its shape and winds for the weather (`agl`: the source's height above the ground).
    fn prepare(&mut self, env: &Env, agl: f64) {
        let up = self.pos.normalize();
        let wl = env.wind_at(agl, up);
        let sh = shape(self.kind, self.r0, env, wl.length(), self.seed);
        let wh = env.wind_at(agl + sh.rise as f64, up);
        self.prep = Some((sh, wl.as_vec3(), wh.as_vec3()));
    }

    /// How high above the ground a source of its kind is (a stack's own height aside).
    fn agl(kind: Kind) -> f64 {
        match kind {
            Kind::Wood | Kind::Boiler => 8.0,
            Kind::Fire => 2.0,
            Kind::Cells => 10.0,
            _ => 40.0,
        }
    }

    /// Burning or not from now on: at once when first decided, else fading.
    fn set(&mut self, want: bool) {
        self.want = want;
        if self.fresh {
            self.fresh = false;
            self.on = if want { 1.0 } else { 0.0 };
        }
    }
}

/// A stack near the camera.
struct NearStack {
    id: u64,
    stack: Stack,
    /// its foot, once the ground under it is known
    foot: Option<DVec3>,
    height: f32,
    src: Src,
}

/// A house tile's chimneys that can smoke (those with a stove or a boiler),
/// and its yards.
struct HouseTile {
    houses: Vec<(DVec3, u64, u8)>,
    yards: Vec<(DVec3, u64)>,
    /// the gathering round it was last seen in
    seen: u32,
}

#[derive(Default)]
pub struct Smoke {
    stacks: Vec<NearStack>,
    at: Option<(DVec3, f64)>,
    since_ground: f64,
    since_state: f64,
    /// the building tiles with chimneys near the camera, the next one to read, the round
    tiles: Vec<TileId>,
    cursor: usize,
    round: u32,
    since_tiles: f64,
    houses: HashMap<TileId, HouseTile>,
    /// the houses and bonfires burning or dying down, by (tile, index) key
    lit: HashMap<u64, Src>,
    /// the funnels of FlightGear's ships near (fgscenery.rs)
    funnels: Vec<Src>,
    /// the nearest of them, drawn each frame
    pick: Vec<u64>,
    since_pick: f64,
    /// scratch for `draw` (kept to save allocating)
    cand: Vec<(f32, u32, GpuPlume)>,
    near_scratch: Vec<(u64, Stack)>,
    pick_d: Vec<(f64, u64)>,
    /// plumes drawn last frame by kind, and stacks and towers drawn
    pub drawn: [usize; 6],
    pub models: usize,
}

fn key(id: TileId, i: usize, yard: bool) -> u64 {
    hash(((id.x as u64) << 40) ^ ((id.y as u64) << 16) ^ (i as u64) << 1 ^ yard as u64) | 1
}

impl Smoke {
    /// Gathers the stacks round the camera (again when it has moved a good
    /// way), stands them on the ground, reads a house tile or two in turn,
    /// decides which sources burn (once a second) and picks the nearest
    /// lit houses and bonfires to draw. `dt`: game seconds.
    pub fn step(&mut self, dt: f64, cam: DVec3, level: Level, env: &Env, world: &crate::world::World) {
        let c = caps(level);
        if c.max == 0 {
            if !self.stacks.is_empty() || !self.lit.is_empty() {
                *self = Smoke::default();
            }
            return;
        }
        let (lat, lon, _) = geo::pos_to_lla(cam);
        // The stacks and towers near, when the camera has moved a good way.
        let reach = c.towers.max(c.stacks);
        if self.at.is_none_or(|(p, r)| p.distance(cam) > 3000.0 || r != reach) {
            let mut old: HashMap<u64, NearStack> = self.stacks.drain(..).map(|n| (n.id, n)).collect();
            self.near_scratch.clear();
            data().near(lat.to_degrees(), lon.to_degrees(), reach * 1.05 / 1000.0, &mut self.near_scratch);
            for &(id, st) in &self.near_scratch {
                if st.kind != 1 && geo::lla_to_pos(st.lat.to_radians(), st.lon.to_radians(), 0.0).distance(cam) > c.stacks * 1.05 {
                    continue;
                }
                let n = old.remove(&id).unwrap_or_else(|| {
                    let seed = hash(id ^ 0x5EED);
                    let kind = match st.kind {
                        1 => Kind::Tower,
                        2 => Kind::Cells,
                        _ => Kind::Stack,
                    };
                    let h = stack_height(&st);
                    let (_, rt) = stack_radii(&st, h);
                    NearStack { id, stack: st, foot: None, height: h, src: Src::new(DVec3::ZERO, kind, seed, rt) }
                });
                self.stacks.push(n);
            }
            self.at = Some((cam, reach));
            self.since_ground = 1e9;
            self.since_state = 1e9;
        }
        // Stand them on the ground (the near ones again as the terrain sharpens).
        self.since_ground += dt.abs().max(0.016);
        if self.since_ground > 1.5 {
            self.since_ground = 0.0;
            for n in self.stacks.iter_mut() {
                let (la, lo) = (n.stack.lat.to_radians(), n.stack.lon.to_radians());
                if n.foot.is_some() && geo::lla_to_pos(la, lo, 0.0).distance(cam) > MODEL_NEAR * 1.5 {
                    continue;
                }
                if let Some(g) = world.terrain_ground(la, lo) {
                    let foot = geo::lla_to_pos(la, lo, g.h);
                    n.foot = Some(foot);
                    n.src.pos = foot + foot.normalize() * n.height as f64;
                }
            }
        }
        // The house tiles: the list now and then, then one or two a frame in turn.
        self.since_tiles += dt.abs().max(0.016);
        let house_reach = c.houses.max(c.fires);
        if self.since_tiles > 2.0 {
            self.since_tiles = 0.0;
            world.smoke_tiles(cam, house_reach, &mut self.tiles);
            if self.cursor >= self.tiles.len() {
                self.cursor = 0;
                self.round = self.round.wrapping_add(1);
                let round = self.round;
                // Tiles not seen for two rounds are gone, with their fires.
                let gone: Vec<TileId> = self.houses.iter().filter(|(_, t)| round.wrapping_sub(t.seen) > 2).map(|(id, _)| *id).collect();
                for id in gone {
                    if let Some(t) = self.houses.remove(&id) {
                        for i in 0..t.houses.len() {
                            self.lit.remove(&key(id, i, false));
                        }
                        for i in 0..t.yards.len() {
                            self.lit.remove(&key(id, i, true));
                        }
                    }
                }
            }
        }
        let (day, local) = crate::calendar::local_day(env.doy, env.utc, lon.to_degrees());
        let wd = crate::calendar::weekday_of(day);
        let season_day = if lat < 0.0 { env.doy + 182.5 } else { env.doy };
        for _ in 0..2 {
            let Some(&id) = self.tiles.get(self.cursor) else { break };
            self.cursor += 1;
            if self.cursor >= self.tiles.len() {
                self.cursor = self.tiles.len();
            }
            let Some((center, chimneys, yards)) = world.tile_smoke(id) else { continue };
            let round = self.round;
            let fresh = !self.houses.contains_key(&id);
            let t = self.houses.entry(id).or_insert_with(|| HouseTile {
                // (Only the houses that heat with a stove or a boiler can smoke.)
                houses: chimneys.iter().filter_map(|c| {
                    let seed = hash(c.seed as u64 ^ (id.x as u64) << 32 ^ id.y as u64);
                    // A stove: more in villages than in town (a share of houses, made up).
                    let stove = unit(seed, 1) < 0.34 - 0.2 * (c.cover as f64 / 255.0 / 0.4).min(1.0);
                    let boiler = unit(seed, 2) < 0.45;
                    (stove || boiler).then_some((center + c.top.as_dvec3(), seed, stove as u8 | (boiler as u8) << 1))
                }).collect(),
                yards: yards.iter().map(|y| (center + y.at.as_dvec3(), hash(y.seed as u64 ^ 0xF12E_u64.wrapping_mul(id.x as u64 + 7) ^ id.y as u64))).collect(),
                seen: round,
            });
            t.seen = round;
            Self::burn_tile(id, t, fresh, &mut self.lit, env, day, wd, local, season_day, cam, &c);
        }
        // Which stacks work and how; the nearest lit houses to draw.
        self.since_state += dt.abs().max(0.016);
        if self.since_state > 1.0 {
            self.since_state = 0.0;
            for n in self.stacks.iter_mut() {
                let st = &n.stack;
                let seed = n.src.seed;
                // (Undecided till it stands on the ground.)
                if n.foot.is_none() {
                    continue;
                }
                let want = st.flags & F_DEAD == 0 && {
                    // Most cooling towers run (outages a week or two at a time); a share of the stacks.
                    let week = day.div_euclid(9) as u64;
                    match n.src.kind {
                        Kind::Tower => unit(seed ^ week, 20) < 0.82,
                        Kind::Cells => unit(seed ^ week, 20) < 0.7,
                        _ => unit(seed ^ day as u64, 21) < if st.height >= 60.0 { 0.6 } else if st.height > 0.0 { 0.4 } else { 0.28 },
                    }
                };
                n.src.set(want);
                if n.src.on > 0.0 || want {
                    n.src.prepare(env, n.height as f64);
                }
            }
        }
        self.since_pick += dt.abs().max(0.016);
        if self.since_pick > 1.0 {
            self.since_pick = 0.0;
            let mut old = std::mem::take(&mut self.funnels);
            self.funnels.extend(crate::fgscenery::funnels(cam, c.stacks, world).into_iter().map(|p| {
                // (the ground under it may have settled a little: the same one)
                let mut s = match old.iter().position(|s| s.pos.distance(p) < 20.0) {
                    Some(i) => old.swap_remove(i),
                    None => Src::new(p, Kind::Stack, hash((p.x.round() as i64 ^ (p.z.round() as i64) << 20) as u64), 0.8),
                };
                s.pos = p;
                s.set(true);
                s.prepare(env, 30.0);
                s
            }));
            // Those burnt out are dropped; the nearest of the rest are drawn.
            self.lit.retain(|_, s| s.want || s.on > 0.0);
            // (A bonfire counts as nearer: its plume is bigger.)
            self.pick_d.clear();
            for (k, s) in &self.lit {
                let (reach, w) = if s.kind == Kind::Fire { (c.fires, 0.05) } else { (c.houses, 1.0) };
                let d2 = s.pos.distance_squared(cam);
                if d2 < reach * reach {
                    self.pick_d.push((d2 * w, *k));
                }
            }
            let room = c.max * 5 / 8;
            if self.pick_d.len() > room {
                self.pick_d.select_nth_unstable_by(room, |a, b| a.0.total_cmp(&b.0));
                self.pick_d.truncate(room);
            }
            self.pick.clear();
            self.pick.extend(self.pick_d.iter().map(|p| p.1));
            for k in &self.pick {
                if let Some(s) = self.lit.get_mut(k) {
                    s.prepare(env, Src::agl(s.kind));
                }
            }
        }
    }

    /// Which of a tile's houses and yards burn now (`fresh`: the tile is new
    /// here, and what burns already burnt before it came in).
    #[allow(clippy::too_many_arguments)]
    fn burn_tile(id: TileId, t: &HouseTile, fresh: bool, lit: &mut HashMap<u64, Src>, env: &Env, day: i64, wd: u32, local: f64, season_day: f64, cam: DVec3, c: &Caps) {
        let heat = heating(env.temp);
        let hours = fire_hours(local);
        let boil = smooth(6.0, -3.0, env.temp) * (0.5 + 0.5 * hours);
        for (i, &(pos, seed, traits)) in t.houses.iter().enumerate() {
            if pos.distance_squared(cam) > c.houses * c.houses * 1.2 {
                if let Some(s) = lit.get_mut(&key(id, i, false)) {
                    s.want = false;
                }
                continue;
            }
            // Each house its own threshold for the day: it lights up when the cold and the hour call for it.
            let u = unit(seed ^ day as u64, 3);
            let kind = if traits & 1 != 0 && u < heat * hours {
                Some(Kind::Wood)
            } else if traits & 2 != 0 && unit(seed ^ day as u64, 4) < boil {
                Some(Kind::Boiler)
            } else {
                None
            };
            let k = key(id, i, false);
            match (kind, lit.get_mut(&k)) {
                (Some(kd), Some(s)) if s.kind == kd => s.want = true,
                (Some(kd), Some(s)) => {
                    // (A fire lit where the boiler was steaming: change over once it has died down.)
                    s.want = false;
                    if s.on <= 0.0 {
                        *s = Src::new(pos, kd, seed, if kd == Kind::Wood { 0.2 } else { 0.1 });
                        s.want = true;
                    }
                }
                (Some(kd), None) => {
                    let mut s = Src::new(pos, kd, seed, if kd == Kind::Wood { 0.2 } else { 0.1 });
                    s.fresh = fresh;
                    s.set(true);
                    lit.insert(k, s);
                }
                (None, Some(s)) => s.want = false,
                (None, None) => {}
            }
        }
        // Bonfires: on dry, quiet days in the season, for a few hours from mid-morning.
        let calm = env.wind[0].length() < 9.0 && env.rain < 0.05;
        let p = bonfire_season(season_day) * if wd >= 5 { 0.08 } else { 0.04 };
        for (i, &(pos, seed)) in t.yards.iter().enumerate() {
            let d = seed ^ (day as u64).wrapping_mul(0x2545_F491_4F6C_DD1D);
            let start = 9.5 + 5.0 * unit(d, 5);
            let burning = calm && unit(d, 4) < p && (start..start + 1.5 + 3.0 * unit(d, 6)).contains(&local) && pos.distance_squared(cam) < c.fires * c.fires * 1.2;
            let k = key(id, i, true);
            match lit.get_mut(&k) {
                Some(s) => s.want = burning,
                None if burning => {
                    let mut s = Src::new(pos, Kind::Fire, seed, 1.1);
                    s.fresh = fresh;
                    s.set(true);
                    lit.insert(k, s);
                }
                None => {}
            }
        }
    }

    /// The plumes in view this frame (`dt` game seconds since the last),
    /// the stacks and towers drawn here, and the bonfires' glow by night.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(&mut self, dt: f64, cam: DVec3, level: Level, env: &Env, px_angle: f64, night: bool, visible: &dyn Fn(DVec3, f64) -> bool, out: &mut DrawData, insts: &mut Vec<(u32, Inst)>, lights: &mut Vec<crate::airfield::Light>) {
        out.plumes.clear();
        out.groups = [0; 3];
        self.drawn = [0; 6];
        self.models = 0;
        let c = caps(level);
        if c.max == 0 {
            return;
        }
        self.cand.clear();
        // Fading in and out over a while (the stacks' over longer).
        let fade = |s: &mut Src, secs: f64| {
            let k = (dt.max(0.0) / secs) as f32;
            s.on = if s.want { (s.on + k).min(1.0) } else { (s.on - k).max(0.0) };
        };
        let cand = &mut self.cand;
        let mut add = |s: &mut Src, reach: f64| {
            if s.on <= 0.0 {
                return;
            }
            let rel = s.pos - cam;
            let d = rel.length();
            if d > reach {
                return;
            }
            let up = s.pos.normalize();
            if s.prep.is_none() {
                s.prepare(env, Src::agl(s.kind));
            }
            let Some((sh, wl, wh)) = s.prep else { return };
            let (wl, wh) = (wl.as_dvec3(), wh.as_dvec3());
            let wm = (wl + wh) * 0.5;
            // The bounds: from the source, up and downwind as far as it lives.
            let reach_m = wm * (sh.life as f64 * 0.5);
            let r_end = (sh.r0 + 0.32 * sh.rise + sh.spread * sh.life) as f64;
            let mid = rel + up * (sh.rise as f64 * 0.5) + reach_m;
            if !visible(mid, sh.rise as f64 * 0.5 + reach_m.length() + r_end) {
                return;
            }
            // Its clock: puffs at the life's rate (a change of life stretches the plume, no jump).
            let rate = PUFFS as f64 / sh.life.max(1.0) as f64;
            if s.t_last.is_finite() {
                s.clock += (env.time - s.t_last).clamp(0.0, 600.0) * rate;
            }
            s.t_last = env.time;
            s.clock = s.clock.rem_euclid(4096.0 * 64.0);
            let count = s.clock.floor();
            // Level of detail by how big a puff halfway along looks.
            let r_mid = sh.r0 as f64 + 0.16 * sh.rise as f64 + sh.spread as f64 * sh.life as f64 * 0.3;
            let px = r_mid / (d.max(1.0) * px_angle);
            let (g, stride) = if px > 10.0 {
                (2, 1)
            } else if px > 3.5 {
                (1, 2)
            } else {
                (0, 4)
            };
            // Drawn from its far end: the tail first when the camera is upwind of it.
            let flip = rel.dot(wm) > 0.0;
            let fade_far = 1.0 - smooth(reach * 0.75, reach, d);
            let code = s.kind as u32 + 8 * stride + if flip { 64 } else { 0 };
            let gp = GpuPlume {
                src: [rel.x as f32, rel.y as f32, rel.z as f32, sh.r0],
                wlo: [wl.x as f32, wl.y as f32, wl.z as f32, sh.rise],
                whi: [wh.x as f32, wh.y as f32, wh.z as f32, sh.tr],
                look: [sh.tau, sh.life, sh.spread, unit(s.seed, 12) as f32],
                cyc: [code as f32, (count % 4096.0) as f32, (s.clock - count) as f32, s.on * fade_far as f32],
            };
            // Nearest first when there are too many: the big ones count as nearer.
            let scale = match s.kind {
                Kind::Tower => 60.0,
                Kind::Stack | Kind::Cells => 6.0,
                Kind::Fire => 3.0,
                _ => 1.0,
            };
            cand.push(((d / scale) as f32, g, gp));
        };
        for n in self.stacks.iter_mut() {
            let secs = if n.src.kind == Kind::Tower { 120.0 } else { 40.0 };
            fade(&mut n.src, secs);
            let reach = if n.src.kind == Kind::Tower { c.towers } else { c.stacks };
            add(&mut n.src, reach);
        }
        for s in &mut self.funnels {
            fade(s, 40.0);
            add(s, c.stacks);
        }
        for k in &self.pick {
            if let Some(s) = self.lit.get_mut(k) {
                let secs = if s.kind == Kind::Fire { 90.0 } else { 25.0 };
                fade(s, secs);
                let reach = if s.kind == Kind::Fire { c.fires } else { c.houses };
                add(s, reach);
            }
        }
        // Over the cap: the nearest (for their size).
        if self.cand.len() > c.max {
            self.cand.select_nth_unstable_by(c.max, |a, b| a.0.total_cmp(&b.0));
            self.cand.truncate(c.max);
        }
        // By draw group, and far to near within each.
        self.cand.sort_unstable_by(|a, b| a.1.cmp(&b.1).then(b.0.total_cmp(&a.0)));
        for (_, g, p) in &self.cand {
            out.groups[*g as usize] += 1;
            out.plumes.push(*p);
            self.drawn[(p.cyc[0] as u32 & 7) as usize] += 1;
        }
        // The stacks and towers the scenery has no building for.
        for n in &self.stacks {
            let Some(foot) = n.foot else { continue };
            let st = &n.stack;
            if st.kind == 2 || (st.kind == 0 && on_roof(st)) {
                continue;
            }
            let rel = foot - cam;
            let d = rel.length();
            let h = n.height;
            if d > MODEL_FAR * if st.kind == 1 { 2.5 } else { 1.0 } {
                continue;
            }
            let up = foot.normalize();
            if !visible(rel + up * (h as f64 * 0.5), h as f64 * 0.6) {
                continue;
            }
            let (rb, _) = stack_radii(st, h);
            let far = d > MODEL_NEAR * if st.kind == 1 { 2.0 } else { 1.0 };
            let (e, nn, _) = geo::enu(foot);
            let a = unit(n.src.seed, 13) * std::f64::consts::TAU;
            let x = (e * a.cos() + nn * a.sin()).as_vec3();
            let y = up.as_vec3();
            let z = x.cross(y).normalize();
            let o = rel.as_vec3();
            let (cx, cy, cz) = (x * rb, y * h, z * rb);
            let m = [[cx.x, cy.x, cz.x, o.x], [cx.y, cy.y, cz.y, o.y], [cx.z, cy.z, cz.z, o.z]];
            let (mesh, tint) = if st.kind == 1 {
                (if far { TOWER_FAR } else { TOWER }, [0.36, 0.355, 0.34])
            } else if h >= BANDED_FROM {
                (if far { SHAFT_BANDS_FAR } else { SHAFT_BANDS }, [0.4, 0.035, 0.025])
            } else {
                (if far { SHAFT_FAR } else { SHAFT }, stack_paint(st.material, n.src.seed))
            };
            insts.push((BASE + mesh, Inst { m, tint: [tint[0], tint[1], tint[2], 0.0], ext: [0.0; 4] }));
            self.models += 1;
        }
        // The bonfires' flames, by dusk and night.
        if night {
            for k in &self.pick {
                let Some(s) = self.lit.get(k) else { continue };
                if s.kind != Kind::Fire || s.on <= 0.05 || lights.len() + 2 >= crate::render::MAX_DYN_LIGHTS {
                    continue;
                }
                let rel = s.pos - cam;
                if rel.length() > c.fires {
                    continue;
                }
                let p = rel + s.pos.normalize() * 0.8;
                let ph = (unit(s.seed, 14) * 255.0) as u8;
                lights.push(crate::airfield::Light { pos: p.as_vec3().into(), inten: 26.0 * s.on, dir: [0.0; 3], spread: -1.0, col: [255, 120, 40, 0], fx: [3, ph, 215, 0] });
            }
        }
    }

    /// Stacks and towers near, working; houses and bonfires lit.
    pub fn census(&self) -> (usize, usize, usize, usize) {
        let working = self.stacks.iter().filter(|n| n.src.want).count();
        let fires = self.lit.values().filter(|s| s.kind == Kind::Fire && s.want).count();
        (self.stacks.len(), working, self.lit.len() - fires, fires)
    }

    /// The nearest working source of a kind (for --detail-view: 3 a stack or a
    /// cooling tower, 4 a house, 5 a bonfire): its top, and the height of its plume.
    pub fn view_target(&self, from: DVec3, what: i32) -> Option<(DVec3, f32)> {
        let best = |it: &mut dyn Iterator<Item = &Src>| it.filter(|s| s.want && s.pos != DVec3::ZERO).min_by(|a, b| a.pos.distance(from).total_cmp(&b.pos.distance(from))).map(|s| (s.pos, s.r0));
        match what {
            3 => best(&mut self.stacks.iter().filter(|n| n.foot.is_some()).map(|n| &n.src)),
            4 => best(&mut self.lit.values().filter(|s| s.kind != Kind::Fire)),
            _ => best(&mut self.lit.values().filter(|s| s.kind == Kind::Fire)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(temp: f64, humid: f64) -> Env {
        Env { time: 0.0, doy: 330.0, utc: 8.0, temp, humid, rain: 0.0, stability: 0.5, wind: [DVec3::X * 3.0; 5] }
    }

    #[test]
    fn the_pack_has_the_big_power_stations() {
        let d = data();
        assert!(d.len() > 100_000, "{}", d.len());
        // Cattenom: four natural-draught towers 165 m tall.
        let mut near = Vec::new();
        d.near(49.415, 6.218, 3.0, &mut near);
        let towers: Vec<_> = near.iter().filter(|(_, s)| s.kind == 1).collect();
        assert_eq!(towers.len(), 4, "{towers:?}");
        assert!(towers.iter().all(|(_, s)| (stack_height(s) - 165.0).abs() < 1.0));
        // Drax: twelve, round its stack.
        near.clear();
        d.near(53.737, -0.997, 2.0, &mut near);
        assert!(near.iter().filter(|(_, s)| s.kind == 1).count() >= 10);
        assert!(near.iter().any(|(_, s)| s.kind == 0 && s.height >= 200.0));
    }

    #[test]
    fn houses_heat_when_it_is_cold_and_burn_wood_morning_and_evening() {
        assert!(heating(18.0) == 0.0 && heating(0.0) == 1.0 && heating(8.0) > 0.4);
        assert!(fire_hours(7.5) > 0.9 && fire_hours(19.0) > 0.9);
        assert!(fire_hours(13.0) < 0.5 && fire_hours(3.0) < 0.2);
    }

    #[test]
    fn bonfires_belong_to_autumn() {
        assert!(bonfire_season(300.0) > 0.9);
        assert!(bonfire_season(180.0) == 0.0);
        assert!(bonfire_season(60.0) > 0.3 && bonfire_season(60.0) < 0.6);
    }

    #[test]
    fn a_cooling_towers_plume_is_longer_on_a_raw_day() {
        let cold = shape(Kind::Tower, 30.0, &env(2.0, 0.9), 3.0, 1);
        let warm = shape(Kind::Tower, 30.0, &env(26.0, 0.35), 3.0, 1);
        assert!(cold.life > 2.5 * warm.life, "{} {}", cold.life, warm.life);
        // And it rises less in a strong wind.
        let windy = shape(Kind::Tower, 30.0, &env(2.0, 0.9), 15.0, 1);
        assert!(windy.rise < 0.5 * cold.rise);
    }

    #[test]
    fn the_wind_table_interpolates_and_is_level() {
        let mut e = env(5.0, 0.7);
        e.wind = [DVec3::new(1.0, 0.0, 0.0), DVec3::new(2.0, 0.0, 0.0), DVec3::new(3.0, 0.0, 0.0), DVec3::new(4.0, 0.0, 0.0), DVec3::new(5.0, 0.0, 1.0)];
        let w = e.wind_at(25.0, DVec3::Z);
        assert!((w.x - 1.5).abs() < 1e-9);
        assert!(e.wind_at(5000.0, DVec3::Z).z.abs() < 1e-12);
    }

    #[test]
    fn the_shell_passes_through_its_foot_throat_and_top() {
        assert!((hyp_radius(0.0) - 1.0).abs() < 1e-4);
        assert!((hyp_radius(HYP_THROAT_AT) - HYP_THROAT).abs() < 1e-6);
        assert!((hyp_radius(1.0) - HYP_TOP).abs() < 0.01, "{}", hyp_radius(1.0));
        let m = models();
        assert_eq!(m.len() as u32, N_MESHES);
        for (v, i) in &m {
            assert!(i.iter().all(|k| (*k as usize) < v.len()));
        }
    }

    #[test]
    fn the_gpu_plume_is_five_rows() {
        assert_eq!(std::mem::size_of::<GpuPlume>(), 80);
        let wgsl = include_str!("shaders/smoke.wgsl");
        assert!(wgsl.contains("const PUFFS = 24u;") && PUFFS == 24);
        assert!(STRIDES.iter().all(|s| PUFFS % s == 0 && 4096 % s == 0));
    }
}
