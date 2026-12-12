//! Lighthouses: every one OpenStreetMap knows (man_made=lighthouse, and the
//! major lights, seamark:type=light_major; data © OpenStreetMap
//! contributors, ODbL), packed by assets/mklighthouses.py into
//! assets/lighthouses.bin.gz with their lights as the seamark:light:* tags
//! give them: the rhythm (character, group and period, or the sequence tag's
//! own on and off times), the colours, the nominal range and the sectors.
//!
//! Each light keeps its own rhythm, out of step with the others, and shows
//! its colour by the sector the camera is in: the sectors' bearings are
//! taken from seaward, as on the charts (the bearing from the camera to the
//! light); outside them the light is obscured. Its brightness comes from
//! its nominal range (the IALA relation between luminous intensity and
//! range in a 10 nm visibility), and falls off above the beam, which the
//! lens keeps to the horizon: seen from high above a light is dimmer than
//! from the sea. Lit from dusk to dawn.
//!
//! The tower is generic, sized to the lighthouse: its height from the tags,
//! else from the light's focal height above the sea less the ground's, else
//! from the range (made up: 28 m for a major light, 18 m for a medium one,
//! 10 m for a minor one); a tapered round tower painted as tagged (white,
//! or banded in the tagged colours), else white; a gallery, a glazed
//! lantern glowing at night, a dark red dome. Standing in the sea, it gets
//! a granite base. Not modelled: square, octagonal or skeletal towers, the
//! keepers' houses, the beams swept through haze.
//!
//! Lighthouses OpenStreetMap gives no light for (about half of them: it
//! does not say whether they are in service) show a generic white flash,
//! every 10 s, of a 10 nm light: made up. Those tagged disused,
//! extinguished or a ruin stay dark.
//!
//! Levels of detail: the full tower near, a light model (eight sides) out to
//! the setting's tower reach, beyond it the lights alone, as sprites in the
//! lights pass, out to the light reach.

use crate::boats::models::Mb;
use crate::geo;
use crate::graphics::Level;
use crate::render::{Inst, MeshVertex};
use glam::{DVec3, Vec3};
use std::collections::HashMap;
use std::io::Read;
use std::sync::OnceLock;

// ------------------------------------------------------------------ models

/// Mesh pieces: shaft plain and banded (unit height, base radius 1), the
/// lantern (unit: its scale is the shaft top's radius), each near and far,
/// and the granite base of a tower in the sea.
const SHAFT: u32 = 0;
const SHAFT_BANDS: u32 = 1;
const LANTERN: u32 = 2;
const SHAFT_FAR: u32 = 3;
const SHAFT_BANDS_FAR: u32 = 4;
const LANTERN_FAR: u32 = 5;
const BASE_ROCK: u32 = 6;
pub const N_MESHES: u32 = 7;
/// The first mesh id of the lighthouses among the instanced solids.
pub const BASE: u32 = crate::airlife::BASE + crate::airlife::models::N_MESHES;

/// The shaft's top radius against its base.
const TAPER: f32 = 0.64;
/// The lamp's height above the shaft, in units of the shaft's top radius.
const LAMP_AT: f32 = 1.15;
/// Bands up the shaft: of seven, the 2nd, 4th and 6th (counted from the foot) take the band colour.
const BANDS: usize = 7;

/// inst.wgsl's vehicle materials (colour alpha): 0 paint (the instance's
/// tint), 0.25 lamp glass (glows at night), 0.5 glass, 1 as coloured.
const PAINT: f32 = 0.0;
const LAMP: f32 = 0.25;
const PLAIN: f32 = 1.0;

fn col(rgb: [f32; 3], m: f32) -> [f32; 4] {
    [rgb[0], rgb[1], rgb[2], m]
}

const WHITE: [f32; 3] = [0.72, 0.72, 0.7];
const IRON: [f32; 3] = [0.035, 0.038, 0.04];
const DOME: [f32; 3] = [0.22, 0.035, 0.025];
const STONE: [f32; 3] = [0.25, 0.24, 0.22];

/// A shaft of `n` sides from y 0 to 1, radius 1 tapering to TAPER; banded,
/// its bands painted (the tint) between plain white.
fn shaft(m: &mut Mb, n: usize, banded: bool) {
    if !banded {
        m.cylinder(Vec3::ZERO, 1.0, TAPER, 1.0, n, col(WHITE, PAINT));
        return;
    }
    for k in 0..BANDS {
        let (y0, y1) = (k as f32 / BANDS as f32, (k + 1) as f32 / BANDS as f32);
        let r = |y: f32| 1.0 + (TAPER - 1.0) * y;
        let c = if k % 2 == 1 { col(WHITE, PAINT) } else { col(WHITE, PLAIN) };
        // (The plain bands are white; the painted ones the band colour.)
        m.cylinder(Vec3::new(0.0, y0, 0.0), r(y0), r(y1), y1 - y0, n, c);
    }
}

/// The gallery, the lantern and its dome, on the shaft's top (y 0 there),
/// in units of the shaft's top radius.
fn lantern(m: &mut Mb, n: usize, near: bool) {
    // The gallery's deck overhanging the shaft, its railing.
    m.cylinder(Vec3::new(0.0, -0.12, 0.0), 1.02, 1.3, 0.12, n, col(IRON, PLAIN));
    if near {
        m.cylinder(Vec3::new(0.0, 0.0, 0.0), 1.28, 1.28, 0.03, n, col(IRON, PLAIN));
        m.cylinder(Vec3::new(0.0, 0.5, 0.0), 1.29, 1.29, 0.04, n, col(IRON, PLAIN));
        for k in 0..12 {
            let a = k as f32 / 12.0 * std::f32::consts::TAU;
            let p = Vec3::new(a.cos() * 1.28, 0.0, a.sin() * 1.28);
            m.beam(p, p + Vec3::Y * 0.52, 0.025, 0.025, col(IRON, PLAIN));
        }
    }
    // The lantern's low wall, its glazing (lit at night), the dome and its vent.
    m.cylinder(Vec3::ZERO, 0.78, 0.78, 0.55, n, col(WHITE, PLAIN));
    m.cylinder(Vec3::new(0.0, 0.55, 0.0), 0.74, 0.74, 1.2, n, col([0.9, 0.85, 0.7], LAMP));
    if near {
        // Astragals: the glazing's frame.
        for k in 0..8 {
            let a = (k as f32 + 0.5) / 8.0 * std::f32::consts::TAU;
            let p = Vec3::new(a.cos() * 0.75, 0.55, a.sin() * 0.75);
            m.beam(p, p + Vec3::Y * 1.2, 0.035, 0.035, col(IRON, PLAIN));
        }
    }
    m.cylinder(Vec3::new(0.0, 1.75, 0.0), 0.84, 0.15, 0.85, n, col(DOME, PLAIN));
    if near {
        m.cylinder(Vec3::new(0.0, 2.55, 0.0), 0.12, 0.06, 0.2, 6, col(IRON, PLAIN));
    }
}

pub fn models() -> Vec<(Vec<MeshVertex>, Vec<u32>)> {
    let mut out = Vec::new();
    for (near, n) in [(true, 24usize), (false, 8)] {
        for banded in [false, true] {
            let mut m = Mb::default();
            shaft(&mut m, n, banded);
            out.push(m.finish());
        }
        let mut m = Mb::default();
        lantern(&mut m, if near { 16 } else { 8 }, near);
        out.push(m.finish());
    }
    // (Order: the near three, then the far three.)
    let mut m = Mb::default();
    m.cylinder(Vec3::new(0.0, -6.0, 0.0), 1.0, 0.9, 7.0, 16, col(STONE, PLAIN));
    out.push(m.finish());
    debug_assert_eq!(out.len() as u32, N_MESHES);
    out
}

/// What the setting allows: how far the towers are drawn, how far their
/// lights are seen (m).
pub fn caps(level: Level) -> (f64, f64) {
    match level {
        Level::Off => (0.0, 0.0),
        Level::Low => (6_000.0, 25_000.0),
        Level::Medium => (10_000.0, 40_000.0),
        Level::High | Level::Ultra => (16_000.0, 60_000.0),
    }
}
/// Up to here the full tower, beyond the light one.
const NEAR: f64 = 2_000.0;

// -------------------------------------------------------------------- data

/// One light of a lighthouse: its rhythm (on and off times), colour, range
/// and sectors.
#[derive(Clone, Debug, Default)]
pub struct Light {
    /// nominal range (nm)
    pub range: f32,
    /// pack colour code (1 white, 2 red, 3 green, ...)
    pub colour: u8,
    /// on and off, 1/10 s in the low 12 bits, the colour in the high 4 (0
    /// dark, 15 the sector's); none: fixed
    pub steps: Vec<u16>,
    pub period: f32,
    /// from seaward: start, end (degrees, clockwise), colour, range (nm)
    pub sectors: Vec<(f32, f32, u8, f32)>,
}

#[derive(Clone, Debug)]
pub struct House {
    pub lat: f64,
    pub lon: f64,
    /// tower height (m, 0 unknown), the light's height above the sea (m, 0 unknown)
    pub tower: f32,
    pub focal: f32,
    pub body: u8,
    pub band: u8,
    pub flags: u8,
    /// the outline's radius where it is mapped as one (m, 0 unknown)
    pub radius: f32,
    pub lights: Vec<Light>,
}

pub const F_NO_TAGS: u8 = 8;

pub struct Data {
    raw: Vec<u8>,
    /// per 1 x 1 degree cell: where its records start, how many
    cells: HashMap<(i16, i16), (usize, u32)>,
}

impl Data {
    pub fn parse(gz: &[u8]) -> Data {
        let mut raw = Vec::new();
        flate2::read::GzDecoder::new(gz).read_to_end(&mut raw).expect("lighthouses pack");
        assert_eq!(&raw[0..4], b"FFLH", "lighthouses: not a pack");
        let u32_at = |p: usize| u32::from_le_bytes(raw[p..p + 4].try_into().unwrap());
        assert_eq!(u32_at(4), 1, "lighthouses: unknown version (rebuild it with assets/mklighthouses.py)");
        let n = u32_at(8) as usize;
        let mut cells = HashMap::with_capacity(n);
        let mut p = 12 + n * 8;
        for k in 0..n {
            let q = 12 + k * 8;
            let la = i16::from_le_bytes([raw[q], raw[q + 1]]);
            let lo = i16::from_le_bytes([raw[q + 2], raw[q + 3]]);
            let c = u32_at(q + 4);
            cells.insert((la, lo), (p, c));
            for _ in 0..c {
                p = Self::skip(&raw, p);
            }
        }
        assert_eq!(p, raw.len(), "lighthouses: pack cut short");
        Data { raw, cells }
    }

    fn skip(raw: &[u8], mut p: usize) -> usize {
        let nl = raw[p + 9];
        p += 10;
        for _ in 0..nl {
            p += 4 + 2 * raw[p + 2] as usize + 6 * raw[p + 3] as usize;
        }
        p
    }

    fn read(&self, p: usize, cell: (i16, i16)) -> House {
        let r = &self.raw;
        let u16_at = |q: usize| u16::from_le_bytes([r[q], r[q + 1]]);
        let lat = cell.0 as f64 + u16_at(p) as f64 / 65536.0;
        let lon = cell.1 as f64 + u16_at(p + 2) as f64 / 65536.0;
        let nl = r[p + 9];
        let mut lights = Vec::with_capacity(nl as usize);
        let mut q = p + 10;
        for _ in 0..nl {
            let (ns, nsec) = (r[q + 2] as usize, r[q + 3] as usize);
            let steps: Vec<u16> = (0..ns).map(|k| u16_at(q + 4 + 2 * k)).collect();
            let s0 = q + 4 + 2 * ns;
            let sectors = (0..nsec).map(|k| {
                let s = s0 + 6 * k;
                (u16_at(s) as f32 / 10.0, u16_at(s + 2) as f32 / 10.0, r[s + 4], r[s + 5] as f32)
            });
            let period = steps.iter().map(|s| (s & 4095) as f32 / 10.0).sum();
            lights.push(Light { range: r[q] as f32, colour: r[q + 1], steps, period, sectors: sectors.collect() });
            q = s0 + 6 * nsec;
        }
        House { lat, lon, tower: r[p + 4] as f32, focal: r[p + 5] as f32, body: r[p + 6] & 15, band: r[p + 6] >> 4, flags: r[p + 7], radius: r[p + 8] as f32 / 10.0, lights }
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn len(&self) -> usize {
        self.cells.values().map(|c| c.1 as usize).sum()
    }

    /// The lighthouses within `km` of (lat, lon) (degrees), with a steady id each.
    pub fn near(&self, lat: f64, lon: f64, km: f64) -> Vec<(u64, House)> {
        let dlat = km / 111.0;
        let dlon = km / (111.0 * lat.to_radians().cos().max(0.05));
        let mut out = Vec::new();
        for la in (lat - dlat).floor() as i32..=(lat + dlat).floor() as i32 {
            for lo in (lon - dlon).floor() as i32..=(lon + dlon).floor() as i32 {
                let lo_w = (lo + 180).rem_euclid(360) - 180;
                let cell = (la as i16, lo_w as i16);
                let Some(&(mut p, c)) = self.cells.get(&cell) else { continue };
                for _ in 0..c {
                    let h = self.read(p, cell);
                    let id = (p as u64) << 1 | 1;
                    p = Self::skip(&self.raw, p);
                    let dy = (h.lat - lat) * 111.0;
                    let mut dx = h.lon - lon;
                    dx -= 360.0 * (dx / 360.0).round();
                    let dx = dx * 111.0 * lat.to_radians().cos();
                    if dx * dx + dy * dy < km * km {
                        out.push((id, h));
                    }
                }
            }
        }
        out
    }
}

pub fn data() -> &'static Data {
    static D: OnceLock<Data> = OnceLock::new();
    D.get_or_init(|| Data::parse(include_bytes!("../assets/lighthouses.bin.gz")))
}

/// The generic light given to a lighthouse with no light tags: a white
/// flash of half a second every 10 s, a 10 nm light (made up).
fn generic() -> &'static Light {
    static G: OnceLock<Light> = OnceLock::new();
    G.get_or_init(|| Light { range: 10.0, colour: 1, steps: vec![5 | 1 << 12, 95], period: 10.0, sectors: Vec::new() })
}

/// Linear colour of a pack colour code (a light's).
fn light_rgb(c: u8) -> [u8; 3] {
    match c {
        2 => [255, 30, 22],
        3 => [40, 255, 120],
        4 => [255, 200, 60],
        5 => [60, 110, 255],
        6 => [255, 140, 30],
        7 => [190, 80, 255],
        _ => [255, 244, 225],
    }
}

/// Linear colour of a pack colour code (paint).
fn paint_rgb(c: u8) -> [f32; 3] {
    match c {
        2 => [0.42, 0.035, 0.03],
        3 => [0.05, 0.2, 0.08],
        4 => [0.62, 0.45, 0.05],
        5 => [0.04, 0.1, 0.35],
        6 => [0.65, 0.22, 0.03],
        8 => [0.025, 0.025, 0.027],
        9 => [0.3, 0.3, 0.29],
        10 => [0.2, 0.12, 0.07],
        _ => WHITE,
    }
}

/// Luminous intensity (cd) of a light of nominal range `nm`: IALA's
/// I = 3.43e6 x E x d^2 x T^-d, E = 2e-7 lux at night, T = 0.74 a nautical
/// mile (10 nm visibility).
pub fn candela(nm: f32) -> f32 {
    let d = nm.clamp(1.0, 32.0);
    3.43e6 * 2e-7 * d * d * 0.74f32.powf(-d)
}

impl Light {
    /// How bright (0..1, smoothed at the edges of the flashes) and which
    /// colour code it shows at `t` (s), seen from a bearing `from_sea`
    /// (degrees, the camera's bearing to the light); `None` where it is
    /// obscured or between flashes.
    pub fn shows(&self, t: f64, from_sea: f32) -> Option<(f32, u8, f32)> {
        let (mut colour, mut range) = (self.colour, self.range);
        if !self.sectors.is_empty() {
            let inside = |a: f32, b: f32| if a <= b { from_sea >= a && from_sea < b } else { from_sea >= a || from_sea < b };
            let (_, _, c, r) = *self.sectors.iter().find(|s| inside(s.0, s.1))?;
            (colour, range) = (c, r);
        }
        if self.steps.is_empty() || self.period <= 0.0 {
            return Some((1.0, colour, range));
        }
        let mut x = t.rem_euclid(self.period as f64) as f32;
        for s in &self.steps {
            let d = (s & 4095) as f32 / 10.0;
            if x < d {
                let c = (s >> 12) as u8;
                if c == 0 {
                    return None;
                }
                // (An incandescent lamp, a turning lens: a short rise and fall.)
                let edge = (d * 0.25).min(0.12);
                let k = (x.min(d - x) / edge.max(1e-3)).clamp(0.0, 1.0);
                return Some((k * (2.0 - k), if c == 15 { colour } else { c }, range));
            }
            x -= d;
        }
        None
    }
}

// ------------------------------------------------------------ in the world

struct Near {
    house: House,
    seed: u64,
    /// the foot (planet frame), whether it stands in the sea, the tower's height (m)
    foot: Option<(DVec3, bool, f32)>,
}

#[derive(Default)]
pub struct Lighthouses {
    near: Vec<Near>,
    at: Option<(DVec3, f64)>,
    since: f64,
    /// towers and lights drawn last frame
    pub drawn: (usize, usize),
}

fn hash(i: u64) -> u64 {
    let mut h = i.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    h ^= h >> 31;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^ (h >> 29)
}
fn unit(h: u64, k: u32) -> f64 {
    ((h >> (k * 8)) & 0xFFFF) as f64 / 65535.0
}

/// A tower's height when it is not tagged: from the light's focal height
/// over the ground (`ground`, m above the sea), else from its range (made up).
fn tower_height(h: &House, ground: f64) -> f32 {
    if h.tower > 0.0 {
        return h.tower.clamp(4.0, 120.0);
    }
    if h.focal > 0.0 {
        return (h.focal - ground.max(0.0) as f32 + 2.0).clamp(8.0, 60.0);
    }
    let r = h.lights.iter().map(|l| l.range).fold(0.0, f32::max);
    if r >= 18.0 {
        28.0
    } else if r >= 10.0 || h.lights.is_empty() {
        18.0
    } else {
        10.0
    }
}

/// The base radius of a tower of height `h` (m): its outline's where it
/// is mapped (a little inside it: the outline is the widest part), else
/// one in proportion (made up).
fn base_radius(h: &House, tall: f32) -> f32 {
    if h.radius > 0.0 {
        return (h.radius * 0.9).clamp(1.0, 9.0);
    }
    (1.2 + 0.075 * tall).min(6.0)
}

/// Where lighthouses mapped as an outline stand in a tile (tile units, its
/// `extent` a side): the scenery leaves out the building drawn there
/// (sources.rs), as the tower is drawn here.
pub fn in_tile(id: geo::TileId, extent: f32) -> Vec<[f32; 2]> {
    let (la0, lo0) = id.lat_lon(0.0, 0.0);
    let (la1, lo1) = id.lat_lon(1.0, 1.0);
    let (lat, lon) = (((la0 + la1) * 0.5).to_degrees(), ((lo0 + lo1) * 0.5).to_degrees());
    let km = id.width_m() / 1000.0 * 0.75;
    let (x0, x1) = (geo::lon_to_merc_x(lo0), geo::lon_to_merc_x(lo1));
    let (y0, y1) = (geo::lat_to_merc_y(la0), geo::lat_to_merc_y(la1));
    data()
        .near(lat, lon, km)
        .into_iter()
        .filter(|(_, h)| h.radius > 0.0)
        .filter_map(|(_, h)| {
            let u = (geo::lon_to_merc_x(h.lon.to_radians()) - x0) / (x1 - x0);
            let v = (geo::lat_to_merc_y(h.lat.to_radians()) - y0) / (y1 - y0);
            ((0.0..1.0).contains(&u) && (0.0..1.0).contains(&v)).then(|| [(u * extent as f64) as f32, (v * extent as f64) as f32])
        })
        .collect()
}

impl Lighthouses {
    /// Gathers the lighthouses around the camera (again when it has moved
    /// a good way) and stands them on the ground (`ground(lat, lon)` in
    /// radians: height and whether it is water), the near ones every so
    /// often as the terrain sharpens.
    pub fn step(&mut self, dt: f64, cam: DVec3, level: Level, ground: &dyn Fn(f64, f64) -> Option<(f64, bool)>) {
        let (towers, reach) = caps(level);
        if reach <= 0.0 {
            self.near.clear();
            self.at = None;
            return;
        }
        if self.at.is_none_or(|(p, r)| p.distance(cam) > 0.15 * reach || r != reach) {
            let (lat, lon, _) = geo::pos_to_lla(cam);
            let mut old: HashMap<u64, Option<(DVec3, bool, f32)>> = self.near.drain(..).map(|n| (n.seed, n.foot)).collect();
            self.near = data()
                .near(lat.to_degrees(), lon.to_degrees(), reach * 1.1 / 1000.0)
                .into_iter()
                .map(|(id, house)| {
                    let seed = hash(id);
                    Near { house, seed, foot: old.remove(&seed).flatten() }
                })
                .collect();
            self.at = Some((cam, reach));
            self.since = 1e9;
        }
        self.since += dt;
        if self.since > 1.5 {
            self.since = 0.0;
            for n in self.near.iter_mut() {
                let (la, lo) = (n.house.lat.to_radians(), n.house.lon.to_radians());
                // (The far ones only once: their towers are not drawn, and
                // the light stands at its height above the sea till then.)
                let p0 = geo::lla_to_pos(la, lo, 0.0);
                if n.foot.is_some() && p0.distance(cam) > towers * 1.2 {
                    continue;
                }
                if let Some((h, water)) = ground(la, lo) {
                    let h = if water { h.max(0.0) } else { h };
                    n.foot = Some((geo::lla_to_pos(la, lo, h), water, tower_height(&n.house, h)));
                }
            }
        }
    }

    /// How many near, how many stood on the ground, and how far the nearest is (m).
    pub fn census(&self, cam: DVec3) -> (usize, usize, f64) {
        let standing = self.near.iter().filter(|n| n.foot.is_some()).count();
        let nearest = self.near.iter().map(|n| geo::lla_to_pos(n.house.lat.to_radians(), n.house.lon.to_radians(), 0.0).distance(cam)).fold(f64::MAX, f64::min);
        (self.near.len(), standing, nearest)
    }

    /// The nearest one: where its lamp is and how tall its tower (for --lighthouse-view).
    pub fn view_target(&self, from: DVec3) -> Option<(DVec3, f32)> {
        self.near
            .iter()
            .filter_map(|n| n.foot.map(|(p, _, h)| (p, h)))
            .min_by(|a, b| a.0.distance(from).total_cmp(&b.0.distance(from)))
            .map(|(p, h)| (p + p.normalize() * h as f64, h))
    }

    /// The towers in view, and their lights from dusk to dawn (`night`).
    #[allow(clippy::too_many_arguments)]
    pub fn instances(&mut self, cam: DVec3, time: f64, level: Level, night: bool, visible: &dyn Fn(DVec3, f64) -> bool, out: &mut Vec<(u32, Inst)>, lights: &mut Vec<crate::airfield::Light>) {
        let (towers, reach) = caps(level);
        let mut drawn = (0, 0);
        for n in &self.near {
            let h = &n.house;
            let (foot, sea, tall) = match n.foot {
                Some(f) => f,
                None => {
                    // Not stood on the ground yet: the light at its height above the sea.
                    let p = geo::lla_to_pos(h.lat.to_radians(), h.lon.to_radians(), 0.0);
                    (p, true, tower_height(h, 0.0))
                }
            };
            let up = foot.normalize();
            let rel = foot - cam;
            let d = rel.length();
            let rb = base_radius(h, tall);
            let rt = rb * TAPER;
            let lamp = foot + up * (tall as f64 + (rt * LAMP_AT) as f64);
            if n.foot.is_some() && d < towers && visible(rel + up * (tall as f64 * 0.5), tall as f64 * 0.7) {
                let far = d > NEAR;
                let (e, nn, _) = geo::enu(foot);
                // (Each turned a little, so the railings and glazing are not all in line.)
                let a = unit(n.seed, 0) * std::f64::consts::TAU;
                let x = (e * a.cos() + nn * a.sin()).as_vec3();
                let z = x.cross(up.as_vec3()).normalize();
                let y = up.as_vec3();
                let o = rel.as_vec3();
                let m = |sx: f32, sy: f32, sz: f32, at: Vec3| -> [[f32; 4]; 3] {
                    let (cx, cy, cz) = (x * sx, y * sy, z * sz);
                    [[cx.x, cy.x, cz.x, at.x], [cx.y, cy.y, cz.y, at.y], [cx.z, cy.z, cz.z, at.z]]
                };
                let banded = h.band != 0 && (h.body == 1 || h.body == 0);
                let tint = if banded { paint_rgb(h.band) } else { paint_rgb(h.body) };
                let shaft = match (far, banded) {
                    (false, false) => SHAFT,
                    (false, true) => SHAFT_BANDS,
                    (true, false) => SHAFT_FAR,
                    (true, true) => SHAFT_BANDS_FAR,
                };
                out.push((BASE + shaft, Inst { m: m(rb, tall, rb, o), tint: [tint[0], tint[1], tint[2], 0.0], ext: [0.0; 4] }));
                let top = o + y * tall;
                out.push((BASE + if far { LANTERN_FAR } else { LANTERN }, Inst { m: m(rt, rt, rt, top), tint: [1.0, 1.0, 1.0, 0.0], ext: [0.0; 4] }));
                if sea && !far {
                    out.push((BASE + BASE_ROCK, Inst { m: m(rb * 1.5, 1.0, rb * 1.5, o), tint: [1.0; 4], ext: [0.0; 4] }));
                }
                drawn.0 += 1;
            }
            if !night || lights.len() + 4 >= crate::render::MAX_DYN_LIGHTS {
                continue;
            }
            let lrel = lamp - cam;
            let dl = lrel.length();
            if dl > reach || !visible(lrel, 10.0) {
                continue;
            }
            // The camera's bearing to the light (from seaward), and its
            // height above the lamp as an angle.
            let (e, nn, u) = geo::enu(lamp);
            let to_cam = -lrel / dl.max(1e-3);
            let brg = ((-to_cam.dot(e)).atan2(-to_cam.dot(nn)).to_degrees() as f32).rem_euclid(360.0);
            let elev = to_cam.dot(u).clamp(-1.0, 1.0).asin().to_degrees() as f32;
            // The lens keeps the light to a few degrees of the horizon.
            let beam = if elev < 3.0 { 1.0 } else { (0.03f32).max((-(elev - 3.0) / 7.0).exp()) };
            let t = time + unit(n.seed, 2) * 60.0;
            let ls: &[Light] = if h.lights.is_empty() && h.flags & F_NO_TAGS != 0 { std::slice::from_ref(generic()) } else { &h.lights };
            for (k, l) in ls.iter().enumerate() {
                let Some((on, c, range)) = l.shows(t + k as f64 * 1.7, brg) else { continue };
                // Out of its range (with a margin: the nominal range is in
                // 10 nm visibility), a light is not seen.
                if dl > range as f64 * 1852.0 * 1.6 + 2000.0 {
                    continue;
                }
                // Globals units: the turbines' 2000 cd lights are 60 (these
                // twice as bright for the same candela: the turbines' are
                // seen close by); the brightest pressed down, so they glare less.
                let inten = 120.0 * (candela(range) / 2000.0).powf(0.7) * on * beam;
                let rgb = light_rgb(c);
                // (A second light on the same tower stands a little below the first.)
                let p = lrel - u * (k as f64 * 0.6 * rt as f64);
                lights.push(crate::airfield::Light { pos: p.as_vec3().into(), inten, dir: [0.0; 3], spread: 0.0, col: [rgb[0], rgb[1], rgb[2], 0], fx: [0, 0, 255, 0] });
                drawn.1 += 1;
            }
        }
        self.drawn = drawn;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nearest(lat: f64, lon: f64) -> House {
        data().near(lat, lon, 2.0).into_iter().map(|x| x.1).min_by(|a, b| ((a.lat - lat).powi(2) + (a.lon - lon).powi(2)).total_cmp(&((b.lat - lat).powi(2) + (b.lon - lon).powi(2)))).expect("a lighthouse")
    }

    #[test]
    fn the_pack_reads_and_has_the_lights() {
        let d = data();
        assert!(d.len() > 10_000, "{} lighthouses", d.len());
        // Le Créac'h, Ouessant: Fl(2) W 10s, 32 nm.
        let h = nearest(48.4597, -5.1268);
        let l = &h.lights[0];
        assert!((l.period - 10.0).abs() < 0.05 && l.range >= 30.0, "{l:?}");
        assert_eq!(l.steps.iter().filter(|s| *s >> 12 != 0).count(), 2, "two flashes: {l:?}");
        // Cordouan: Oc(2+1) WRG 12s, sectored.
        let h = nearest(45.5864, -1.1733);
        assert!(h.lights[0].sectors.len() >= 4, "{:?}", h.lights[0]);
    }

    #[test]
    fn a_flash_shows_only_in_its_time_and_sector() {
        // Fl(2) every 10 s: 0.5 on, 1 off, 0.5 on, 8 off; white from 0 to
        // 180 (from seaward), red from 180 to 270, obscured beyond.
        let l = Light { range: 15.0, colour: 1, steps: vec![5 | 15 << 12, 10, 5 | 15 << 12, 80], period: 10.0, sectors: vec![(0.0, 180.0, 1, 15.0), (180.0, 270.0, 2, 12.0)] };
        assert_eq!(l.shows(0.25, 90.0).map(|s| s.1), Some(1));
        assert!(l.shows(1.0, 90.0).is_none());
        assert_eq!(l.shows(1.75, 200.0).map(|s| s.1), Some(2));
        assert!(l.shows(5.0, 90.0).is_none());
        assert!(l.shows(0.25, 300.0).is_none(), "obscured");
        // A sector across north.
        let l2 = Light { sectors: vec![(350.0, 10.0, 3, 8.0)], ..l };
        assert_eq!(l2.shows(10.25, 5.0).map(|s| s.1), Some(3));
        assert!(l2.shows(10.25, 20.0).is_none());
        // Brighter for a longer range.
        assert!(candela(25.0) > 5e5 && candela(10.0) < 2e3);
    }
}
