//! What the boats know of the water around the camera, from the same
//! OpenMapTiles vector tiles the scenery is made of (data © OpenStreetMap
//! contributors, ODbL), read and planned on a thread of their own:
//!
//! - the water: the zoom-10 tiles' water polygons (ocean, lake, river),
//!   rasterised 512 texels a tile (some 50-75 m a texel at mid latitudes),
//!   5 x 5 tiles round the camera (about 125 to 200 km across);
//! - the ferries: the same tiles' `transportation` lines of class `ferry`
//!   (OSM route=ferry), cut at the tile edges and joined up again;
//! - where ships go: the tiles carry no shipping lanes or anchorages, so
//!   those are made up, honestly: loops of 12-30 km across open water (every
//!   point of them 700 m or more from land), and anchorages a few kilometres
//!   off the cities on the coast (`place` points of class city or town);
//! - where small craft go: water by a shore with room on it (lakes, bays),
//!   and the marinas and harbours of the zoom-14 tiles near the camera
//!   (`poi` class `harbor`), with berths along their piers (`transportation`
//!   class `pier`).
//!
//! Everything planned here depends only on the tiles (and the tile's own
//! seed), never on when it was asked for, so the same water always gets the
//! same lanes and berths.

use crate::geo::{self, TileId};
use crate::sources::Sources;
use glam::DVec2;
use std::collections::HashMap;
use std::sync::{mpsc, Arc};

/// Zoom of the water and ferry tiles.
pub const Z: u8 = 10;
/// Texels across a tile's water.
const RES: usize = 512;
/// Tiles either side of the centre one.
const SPAN: i32 = 2;
/// Zoom of the harbour tiles, and how far round the camera they are read (m).
const ZH: u8 = 14;
pub const HARBOUR_REACH: f64 = 4500.0;

pub const LAND: u8 = 0;
pub const OCEAN: u8 = 1;
pub const LAKE: u8 = 2;
pub const RIVER: u8 = 3;

/// Metres per degree of latitude (the game's sphere).
pub const M_PER_DEG: f64 = geo::R * std::f64::consts::PI / 180.0;

/// (lon, lat) in degrees to metres east and north of `o`.
pub fn to_m(p: DVec2, o: DVec2) -> DVec2 {
    let mut dx = p.x - o.x;
    dx -= 360.0 * (dx / 360.0).round();
    DVec2::new(dx * M_PER_DEG * o.y.to_radians().cos(), (p.y - o.y) * M_PER_DEG)
}
/// `d` metres (east, north) from `o`.
pub fn from_m(o: DVec2, d: DVec2) -> DVec2 {
    DVec2::new(o.x + d.x / (M_PER_DEG * o.y.to_radians().cos().max(0.05)), o.y + d.y / M_PER_DEG)
}

#[derive(Clone, Copy, Debug)]
pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.next()
    }
}
pub fn hash(mut h: u64) -> u64 {
    h = h.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    h ^= h >> 31;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    (h ^ (h >> 29)) | 1
}
fn hash_pt(p: DVec2, salt: u64) -> u64 {
    hash(((p.x * 1000.0).round() as i64 as u64).wrapping_mul(0x1000_0000_01B3) ^ ((p.y * 1000.0).round() as i64 as u64) ^ salt.wrapping_mul(0x2545_F491_4F6C_DD1D))
}

/// A ferry route, joined across the tiles.
#[derive(Clone, Debug)]
pub struct Route {
    /// (lon, lat) degrees
    pub pts: Vec<DVec2>,
    /// distance along from the first point (m)
    pub cum: Vec<f64>,
    pub len: f64,
    /// an end at the edge of what was read: the route goes on beyond it
    pub open: [bool; 2],
    pub seed: u64,
}

impl Route {
    fn new(pts: Vec<DVec2>, open: [bool; 2]) -> Self {
        let mut cum = vec![0.0];
        for w in pts.windows(2) {
            cum.push(cum.last().unwrap() + to_m(w[1], w[0]).length());
        }
        let len = *cum.last().unwrap();
        // (Named by its ends that are known: the same route, whichever tiles were read.)
        let seed = match open {
            [false, _] => hash_pt(pts[0], 1) ^ if open[1] { 0 } else { hash_pt(*pts.last().unwrap(), 2) },
            [true, false] => hash_pt(*pts.last().unwrap(), 2),
            [true, true] => hash_pt(pts[pts.len() / 2], 3),
        };
        Route { pts, cum, len, open, seed: seed | 1 }
    }

    /// The point `s` metres along, and the way on (unit, east and north).
    pub fn at(&self, s: f64) -> (DVec2, DVec2) {
        let s = s.clamp(0.0, self.len);
        let i = self.cum.partition_point(|&c| c <= s).clamp(1, self.pts.len() - 1);
        let (a, b) = (self.pts[i - 1], self.pts[i]);
        let seg = (self.cum[i] - self.cum[i - 1]).max(1e-6);
        let t = (s - self.cum[i - 1]) / seg;
        let d = to_m(b, a);
        (a + (b - a) * t, d.normalize_or_zero())
    }
}

/// A ship's beat: out from `a` along `dir` for `len` m, round, and back
/// `SEP` m to the left of it, round again.
#[derive(Clone, Copy, Debug)]
pub struct Lane {
    pub a: DVec2,
    pub dir: DVec2,
    pub len: f64,
    pub seed: u64,
}
/// Lanes' two legs apart (m): the turns' diameter.
pub const SEP: f64 = 1200.0;

impl Lane {
    pub fn total(&self) -> f64 {
        2.0 * self.len + std::f64::consts::PI * SEP
    }
    /// Where on the loop `s` m along is (m east, north of `a`), and the way on.
    pub fn at(&self, s: f64) -> (DVec2, DVec2) {
        let s = s.rem_euclid(self.total());
        let d = self.dir;
        // (The way back to port of the way out: ships meeting pass port to port.)
        let r = DVec2::new(-d.y, d.x);
        let half = 0.5 * std::f64::consts::PI * SEP;
        let rad = 0.5 * SEP;
        if s < self.len {
            (d * s, d)
        } else if s < self.len + half {
            let a = (s - self.len) / rad;
            let c = d * self.len + r * rad;
            (c - r * rad * a.cos() + d * rad * a.sin(), (d * a.cos() + r * a.sin()).normalize())
        } else if s < 2.0 * self.len + half {
            let t = s - self.len - half;
            (d * (self.len - t) + r * SEP, -d)
        } else {
            let a = (s - 2.0 * self.len - half) / rad;
            let c = r * rad;
            (c + r * rad * a.cos() - d * rad * a.sin(), (-d * a.cos() - r * a.sin()).normalize())
        }
    }
}

/// A ship at anchor, and which way it lies (the wind decides, later).
#[derive(Clone, Copy, Debug)]
pub struct Anchor {
    pub at: DVec2,
    pub seed: u64,
}

/// Water where small craft go out: `r` m round `at`.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub at: DVec2,
    pub r: f64,
    /// how busy, against an open coast (1)
    pub weight: f64,
    pub lake: bool,
    pub seed: u64,
}

/// A berth: where a boat lies against a pier, bow to it.
#[derive(Clone, Copy, Debug)]
pub struct Berth {
    pub at: DVec2,
    /// heading of the bow, radians from north (clockwise)
    pub heading: f64,
    pub seed: u64,
}

#[derive(Clone, Debug)]
pub struct Marina {
    pub at: DVec2,
    pub berths: Vec<Berth>,
    /// its pontoons and narrow piers: the middle line's ends, and the width (m)
    pub pontoons: Vec<(DVec2, DVec2, f64)>,
    pub seed: u64,
}

pub struct Region {
    pub centre: (u32, u32),
    tiles: HashMap<(u32, u32), Vec<u8>>,
    pub routes: Vec<Route>,
    pub lanes: Vec<Lane>,
    pub anchors: Vec<Anchor>,
    pub spots: Vec<Spot>,
}

impl Region {
    /// The water at (lon, lat) degrees: None where no tile was read.
    pub fn water(&self, p: DVec2) -> Option<u8> {
        let (lat, lon) = (p.y.to_radians(), p.x.to_radians());
        let id = TileId::at(lat, lon, Z);
        let t = self.tiles.get(&(id.x, id.y))?;
        let (u, v) = id.frac(lat, lon);
        let i = ((u * RES as f64) as usize).min(RES - 1);
        let j = ((v * RES as f64) as usize).min(RES - 1);
        Some(t[j * RES + i])
    }
    pub fn wet(&self, p: DVec2) -> bool {
        self.water(p).is_some_and(|w| w != LAND)
    }
    /// Water at `p` and all round it `r` m out.
    pub fn open(&self, p: DVec2, r: f64) -> bool {
        if !self.wet(p) {
            return false;
        }
        (0..8).all(|k| {
            let a = k as f64 * std::f64::consts::FRAC_PI_4;
            self.wet(from_m(p, DVec2::new(a.cos(), a.sin()) * r))
        })
    }
    /// Water all along from `a` to `b`, every `step` m.
    pub fn clear(&self, a: DVec2, b: DVec2, step: f64) -> bool {
        let d = to_m(b, a);
        let n = (d.length() / step).ceil().max(1.0) as usize;
        (0..=n).all(|k| self.wet(from_m(a, d * (k as f64 / n as f64))))
    }
    #[cfg(test)]
    pub fn from_tiles(centre: (u32, u32), tiles: HashMap<(u32, u32), Vec<u8>>) -> Self {
        Region { centre, tiles, routes: Vec::new(), lanes: Vec::new(), anchors: Vec::new(), spots: Vec::new() }
    }
}

// ---------------------------------------------------------------- reading

/// What one zoom-10 tile gives.
struct TileData {
    water: Vec<u8>,
    ferries: Vec<Vec<DVec2>>,
    places: Vec<(DVec2, bool)>,
}

/// The segment a-b cut to the square 0..e (Liang-Barsky): its ends' t.
fn clip(a: [f32; 2], b: [f32; 2], e: f32) -> Option<(f32, f32)> {
    let (mut t0, mut t1) = (0.0f32, 1.0f32);
    let d = [b[0] - a[0], b[1] - a[1]];
    for (p, q) in [(-d[0], a[0]), (d[0], e - a[0]), (-d[1], a[1]), (d[1], e - a[1])] {
        if p == 0.0 {
            if q < 0.0 {
                return None;
            }
        } else {
            let r = q / p;
            if p < 0.0 {
                t0 = t0.max(r);
            } else {
                t1 = t1.min(r);
            }
        }
    }
    (t0 < t1).then_some((t0, t1))
}

fn read_tile(src: &Sources, id: TileId) -> Option<TileData> {
    let layers = src.vector_layers(id, &["water", "transportation", "place"]).ok()?;
    let mut water = vec![LAND; RES * RES];
    let to_ll = |p: [f32; 2], e: f32| {
        let (lat, lon) = id.lat_lon(p[0] as f64 / e as f64, p[1] as f64 / e as f64);
        DVec2::new(lon.to_degrees(), lat.to_degrees())
    };
    if let Some(l) = layers.get("water") {
        let k = RES as f32 / l.extent;
        for f in &l.features {
            if f.kind != 3 {
                continue;
            }
            let class = match f.props.get("class").and_then(|v| v.str()) {
                Some("ocean") | Some("dock") => OCEAN,
                Some("lake") | Some("pond") => LAKE,
                Some("river") => RIVER,
                _ => continue,
            };
            let rings: Vec<Vec<[f32; 2]>> = f.rings.iter().map(|r| r.iter().map(|p| [p[0] * k, p[1] * k]).collect()).collect();
            crate::mvt::fill_rings(&mut water, RES, RES, &rings, class);
        }
    }
    let mut ferries = Vec::new();
    if let Some(l) = layers.get("transportation") {
        let e = l.extent;
        for f in &l.features {
            if f.kind != 2 || f.props.get("class").and_then(|v| v.str()) != Some("ferry") {
                continue;
            }
            for line in &f.rings {
                // Cut at the tile's edge (the tiles overlap by a margin).
                let mut run: Vec<DVec2> = Vec::new();
                for w in line.windows(2) {
                    match clip(w[0], w[1], e) {
                        Some((t0, t1)) => {
                            let at = |t: f32| [w[0][0] + (w[1][0] - w[0][0]) * t, w[0][1] + (w[1][1] - w[0][1]) * t];
                            if t0 > 0.0 || run.is_empty() {
                                if run.len() >= 2 {
                                    ferries.push(std::mem::take(&mut run));
                                }
                                run.clear();
                                run.push(to_ll(at(t0), e));
                            }
                            run.push(to_ll(at(t1), e));
                            if t1 < 1.0 {
                                ferries.push(std::mem::take(&mut run));
                            }
                        }
                        None => {
                            if run.len() >= 2 {
                                ferries.push(std::mem::take(&mut run));
                            }
                            run.clear();
                        }
                    }
                }
                if run.len() >= 2 {
                    ferries.push(run);
                }
            }
        }
    }
    let mut places = Vec::new();
    if let Some(l) = layers.get("place") {
        for f in &l.features {
            let class = f.props.get("class").and_then(|v| v.str()).unwrap_or("");
            let rank = f.props.get("rank").and_then(|v| v.num()).unwrap_or(99.0);
            let city = class == "city";
            if !(city || (class == "town" && rank <= 14.0)) {
                continue;
            }
            if let Some(p) = f.rings.first().and_then(|r| r.first()) {
                if (0.0..=l.extent).contains(&p[0]) && (0.0..=l.extent).contains(&p[1]) {
                    places.push((to_ll(*p, l.extent), city));
                }
            }
        }
    }
    Some(TileData { water, ferries, places })
}

/// Joins pieces whose ends meet (within 30 m) into routes.
fn join(mut pieces: Vec<Vec<DVec2>>) -> Vec<Vec<DVec2>> {
    let near = |a: DVec2, b: DVec2| to_m(a, b).length() < 30.0;
    let mut out = Vec::new();
    while let Some(mut cur) = pieces.pop() {
        loop {
            let (s, e) = (cur[0], *cur.last().unwrap());
            let Some(k) = pieces.iter().position(|p| near(p[0], e) || near(*p.last().unwrap(), e) || near(p[0], s) || near(*p.last().unwrap(), s)) else { break };
            let mut p = pieces.swap_remove(k);
            if near(p[0], e) {
                cur.extend(p.drain(1..));
            } else if near(*p.last().unwrap(), e) {
                p.reverse();
                cur.extend(p.drain(1..));
            } else if near(*p.last().unwrap(), s) {
                p.extend(cur.drain(1..));
                cur = p;
            } else {
                p.reverse();
                p.extend(cur.drain(1..));
                cur = p;
            }
        }
        out.push(cur);
    }
    out
}

/// Reads the 5 x 5 tiles round `centre` and plans the region.
pub fn region(src: &Sources, centre: (u32, u32)) -> Region {
    let n = 1i64 << Z;
    let mut tiles = HashMap::new();
    let mut pieces = Vec::new();
    let mut places = Vec::new();
    for dy in -SPAN..=SPAN {
        for dx in -SPAN..=SPAN {
            let (x, y) = ((centre.0 as i64 + dx as i64).rem_euclid(n) as u32, centre.1 as i64 + dy as i64);
            if y < 0 || y >= n {
                continue;
            }
            let id = TileId::new(Z, x, y as u32);
            if let Some(t) = read_tile(src, id) {
                tiles.insert((x, y as u32), t.water);
                pieces.extend(t.ferries);
                if dx.abs() <= 1 && dy.abs() <= 1 {
                    places.extend(t.places);
                }
            }
        }
    }
    let mut r = Region { centre, tiles, routes: Vec::new(), lanes: Vec::new(), anchors: Vec::new(), spots: Vec::new() };
    r.routes = routes(&r, pieces);
    plan(&mut r, &places);
    r
}

/// The joined ferry routes, their open ends found.
fn routes(r: &Region, pieces: Vec<Vec<DVec2>>) -> Vec<Route> {
    let n = (1u64 << Z) as f64;
    let open = |p: DVec2| {
        // An end on a tile's edge whose neighbour was not read goes on beyond.
        let mx = geo::lon_to_merc_x(p.x.to_radians()).rem_euclid(1.0) * n;
        let my = geo::lat_to_merc_y(p.y.to_radians()) * n;
        let (fx, fy) = (mx - mx.round(), my - my.round());
        let eps = 2e-3;
        let (tx, ty) = (mx.floor() as i64, my.floor() as i64);
        let have = |x: i64, y: i64| r.tiles.contains_key(&(x.rem_euclid(n as i64) as u32, y as u32));
        (fx.abs() < eps && !(have(mx.round() as i64, ty) && have(mx.round() as i64 - 1, ty))) || (fy.abs() < eps && !(have(tx, my.round() as i64) && have(tx, my.round() as i64 - 1)))
    };
    branches(join(pieces))
        .into_iter()
        .filter(|p| p.len() >= 2)
        .map(|mut p| {
            let mut o = [open(p[0]), open(*p.last().unwrap())];
            // (Always the same way round: from a known end, the westernmost.)
            let (a, b) = (p[0], *p.last().unwrap());
            if (o[0] && !o[1]) || (o[0] == o[1] && (b.x, b.y) < (a.x, a.y)) {
                p.reverse();
                o.reverse();
            }
            Route::new(p, o)
        })
        .filter(|rt| rt.len > 300.0 && !(rt.open[0] && rt.open[1]))
        .collect()
}

/// Where several routes share a trunk out of one terminal (the tiles draw
/// it once), a branch begins at a junction out on the water: it is carried
/// on along the line it meets, the way that runs on most smoothly, to that
/// line's terminal, so its ferries do not berth at the junction.
fn branches(lines: Vec<Vec<DVec2>>) -> Vec<Vec<DVec2>> {
    let mut out = lines.clone();
    for (i, l) in lines.iter().enumerate() {
        for end in [0usize, 1] {
            let (e, inner) = if end == 0 { (l[0], l[1]) } else { (l[l.len() - 1], l[l.len() - 2]) };
            // The other line it meets, away from that line's own ends.
            let mut hit = None;
            for (j, m) in lines.iter().enumerate() {
                if j == i {
                    continue;
                }
                for k in 0..m.len() - 1 {
                    let (a, b) = (to_m(m[k], e), to_m(m[k + 1], e));
                    let ab = b - a;
                    let t = (-a).dot(ab) / ab.length_squared().max(1e-9);
                    if (0.0..=1.0).contains(&t) && (a + ab * t).length() < 30.0 {
                        let along_a = m[..=k].windows(2).map(|w| to_m(w[1], w[0]).length()).sum::<f64>() + ab.length() * t;
                        let total = m.windows(2).map(|w| to_m(w[1], w[0]).length()).sum::<f64>();
                        if along_a > 60.0 && total - along_a > 60.0 {
                            hit = Some((j, k, t));
                        }
                    }
                }
            }
            let Some((j, k, _)) = hit else { continue };
            let m = &lines[j];
            // Coming into the junction along `dir`: on whichever way bends least.
            let dir = to_m(e, inner).normalize_or_zero();
            let fwd = to_m(m[k + 1], m[k]).normalize_or_zero();
            let tail: Vec<DVec2> = if dir.dot(fwd) >= 0.0 { m[k + 1..].to_vec() } else { m[..=k].iter().rev().copied().collect() };
            let line = &mut out[i];
            if end == 0 {
                let mut t: Vec<DVec2> = tail.into_iter().rev().collect();
                t.extend(line.iter().copied());
                *line = t;
            } else {
                line.extend(tail);
            }
        }
    }
    out
}

/// Lanes, anchorages and small craft's water, tile by tile (the inner 3 x 3).
fn plan(r: &mut Region, places: &[(DVec2, bool)]) {
    let n = 1i64 << Z;
    for dy in -1..=1i64 {
        for dx in -1..=1i64 {
            let (x, y) = ((r.centre.0 as i64 + dx).rem_euclid(n) as u32, r.centre.1 as i64 + dy);
            if y < 0 || y >= n || !r.tiles.contains_key(&(x, y as u32)) {
                continue;
            }
            let id = TileId::new(Z, x, y as u32);
            let ll = |u: f64, v: f64| {
                let (la, lo) = id.lat_lon(u, v);
                DVec2::new(lo.to_degrees(), la.to_degrees())
            };
            let seed = hash((x as u64) << 32 | y as u64);
            // Ships' lanes: up to two a tile, over open water.
            let mut rng = Rng(seed ^ 0x51);
            let mut found = 0;
            for _ in 0..40 {
                if found >= 2 {
                    break;
                }
                let a = ll(rng.next(), rng.next());
                let ang = rng.range(0.0, std::f64::consts::TAU);
                let len = rng.range(12_000.0, 30_000.0);
                let lane = Lane { a, dir: DVec2::new(ang.sin(), ang.cos()), len, seed: rng.0 | 1 };
                if r.water(a) == Some(OCEAN) && lane_ok(r, &lane) {
                    r.lanes.push(lane);
                    found += 1;
                }
            }
            // Small craft: water by a shore, with room on it.
            let mut rng = Rng(seed ^ 0x77);
            for k in 0..16 {
                let (u, v) = ((k % 4) as f64 * 0.25 + rng.range(0.05, 0.2), (k / 4) as f64 * 0.25 + rng.range(0.05, 0.2));
                let p = ll(u, v);
                let Some(w) = r.water(p) else { continue };
                if w == LAND || w == RIVER {
                    continue;
                }
                let ring = |d: f64| (0..12).filter(|&j| {
                    let a = j as f64 * std::f64::consts::TAU / 12.0;
                    r.wet(from_m(p, DVec2::new(a.cos(), a.sin()) * d))
                }).count();
                let (near, far) = (ring(1200.0), ring(3500.0));
                if near >= 9 && far < 12 {
                    let lake = w == LAKE;
                    r.spots.push(Spot { at: p, r: 1500.0, weight: if lake { 1.0 } else { 0.6 }, lake, seed: rng.0 | 1 });
                }
            }
        }
    }
    // Anchorages: off the cities on the coast.
    for &(p, city) in places {
        let mut rng = Rng(hash_pt(p, 7));
        if rng.next() > if city { 0.5 } else { 0.2 } {
            continue;
        }
        let a0 = rng.range(0.0, std::f64::consts::TAU);
        let mut centre = None;
        'search: for rad in [2500.0, 3500.0, 4500.0, 5500.0, 6500.0] {
            for j in 0..16 {
                let a = a0 + j as f64 * std::f64::consts::TAU / 16.0;
                let q = from_m(p, DVec2::new(a.cos(), a.sin()) * rad);
                if r.water(q) == Some(OCEAN) && r.open(q, 900.0) {
                    centre = Some(q);
                    break 'search;
                }
            }
        }
        let Some(c) = centre else { continue };
        let want = if city { rng.range(1.0, 4.99) } else { rng.range(1.0, 2.99) } as usize;
        let mut got: Vec<DVec2> = Vec::new();
        for _ in 0..30 {
            if got.len() >= want {
                break;
            }
            let (a, d) = (rng.range(0.0, std::f64::consts::TAU), 1500.0 * rng.next().sqrt());
            let q = from_m(c, DVec2::new(a.cos(), a.sin()) * d);
            if r.open(q, 350.0) && got.iter().all(|g| to_m(*g, q).length() > 450.0) && r.anchors.iter().all(|g| to_m(g.at, q).length() > 450.0) {
                got.push(q);
                r.anchors.push(Anchor { at: q, seed: rng.0 | 1 });
            }
        }
    }
}

/// A lane's whole loop over water, 700 m clear either side.
fn lane_ok(r: &Region, l: &Lane) -> bool {
    let n = (l.total() / 300.0) as usize;
    (0..n).all(|k| {
        let (p, _) = l.at(k as f64 * 300.0);
        r.open(from_m(l.a, p), 700.0)
    })
}

/// The harbours near (lon, lat), and the berths along their piers.
pub fn marinas(src: &Sources, at: DVec2) -> Vec<Marina> {
    let (lat, lon) = (at.y.to_radians(), at.x.to_radians());
    let c = TileId::at(lat, lon, ZH);
    let w = c.width_m();
    let k = (HARBOUR_REACH / w).ceil() as i64;
    let n = 1i64 << ZH;
    let mut pois: Vec<DVec2> = Vec::new();
    // (ends, and for a solid pier's outline the side its water is on)
    let mut piers: Vec<(DVec2, DVec2, Option<f64>)> = Vec::new();
    let mut docks: Vec<(DVec2, DVec2, f64)> = Vec::new();
    for dy in -k..=k {
        for dx in -k..=k {
            let (x, y) = ((c.x as i64 + dx).rem_euclid(n) as u32, c.y as i64 + dy);
            if y < 0 || y >= n {
                continue;
            }
            let id = TileId::new(ZH, x, y as u32);
            let Ok(layers) = src.vector_layers(id, &["poi", "transportation"]) else { continue };
            let ll = |p: [f32; 2], e: f32| {
                let (la, lo) = id.lat_lon(p[0] as f64 / e as f64, p[1] as f64 / e as f64);
                DVec2::new(lo.to_degrees(), la.to_degrees())
            };
            if let Some(l) = layers.get("poi") {
                for f in &l.features {
                    let class = f.props.get("class").and_then(|v| v.str()).unwrap_or("");
                    let sub = f.props.get("subclass").and_then(|v| v.str()).unwrap_or("");
                    if class != "harbor" && sub != "marina" {
                        continue;
                    }
                    if let Some(p) = f.rings.first().and_then(|r| r.first()) {
                        let q = ll(*p, l.extent);
                        if pois.iter().all(|o| to_m(*o, q).length() > 200.0) {
                            pois.push(q);
                        }
                    }
                }
            }
            if let Some(l) = layers.get("transportation") {
                for f in &l.features {
                    if f.props.get("class").and_then(|v| v.str()) != Some("pier") {
                        continue;
                    }
                    for ring in &f.rings {
                        // (Polygons by their outline: the long sides are the berths.)
                        let closed = f.kind == 3;
                        let m = ring.len();
                        if m < 2 {
                            continue;
                        }
                        // (Tile y runs down: a ring clockwise on the tile is anticlockwise on
                        // the ground, its inside to the left, its water to the right.)
                        let side = closed.then(|| if crate::mvt::signed_area(ring) < 0.0 { 1.0 } else { -1.0 });
                        let pts: Vec<DVec2> = ring.iter().map(|p| ll(*p, l.extent)).collect();
                        // (Each piece once: the tiles overlap by a margin.)
                        let inside = |p: [f32; 2]| (0.0..=l.extent).contains(&p[0]) && (0.0..=l.extent).contains(&p[1]);
                        let first = inside(ring[0]);
                        if closed && m >= 3 && first {
                            // A narrow one is a dock: a box along its longest side.
                            let o = pts[0];
                            let mut best = (0.0, DVec2::X);
                            for i in 0..m {
                                let d = to_m(pts[(i + 1) % m], pts[i]);
                                if d.length() > best.0 {
                                    best = (d.length(), d / d.length());
                                }
                            }
                            let (u, v) = (best.1, best.1.perp());
                            let (mut lo, mut hi) = (DVec2::splat(f64::MAX), DVec2::splat(f64::MIN));
                            for q in &pts {
                                let r = to_m(*q, o);
                                let c = DVec2::new(r.dot(u), r.dot(v));
                                lo = lo.min(c);
                                hi = hi.max(c);
                            }
                            let (len, wid) = (hi.x - lo.x, hi.y - lo.y);
                            if wid < 10.0 && len > 5.0 {
                                let mid = 0.5 * (lo.y + hi.y);
                                docks.push((from_m(o, u * lo.x + v * mid), from_m(o, u * hi.x + v * mid), wid.max(1.5)));
                            } else if len * wid < 40_000.0 {
                                // A comb of fingers drawn as one outline: a strip
                                // just inside each side makes up the narrow fingers.
                                let s = side.unwrap_or(1.0);
                                for i in 0..m {
                                    let (a, b) = (pts[i], pts[(i + 1) % m]);
                                    let d = to_m(b, a);
                                    if d.length() < 2.0 {
                                        continue;
                                    }
                                    let inward = -DVec2::new(d.y, -d.x).normalize() * s * 0.8;
                                    docks.push((from_m(a, inward), from_m(b, inward), 1.6));
                                }
                            }
                        } else if !closed {
                            for (i, w) in pts.windows(2).enumerate() {
                                if inside(ring[i]) && inside(ring[i + 1]) {
                                    docks.push((w[0], w[1], 2.4));
                                }
                            }
                        }
                        for i in 0..m - if closed { 0 } else { 1 } {
                            let (a, b) = (ring[i], ring[(i + 1) % m]);
                            let inside = |p: [f32; 2]| (0.0..=l.extent).contains(&p[0]) && (0.0..=l.extent).contains(&p[1]);
                            if inside(a) && inside(b) {
                                piers.push((ll(a, l.extent), ll(b, l.extent), side));
                            }
                        }
                    }
                }
            }
        }
    }
    pois.iter()
        .map(|&p| {
            let seed = hash_pt(p, 11);
            let mut rng = Rng(seed);
            let mut berths: Vec<Berth> = Vec::new();
            let mut pontoons = Vec::new();
            for &(a, b, w) in docks.iter().filter(|(a, b, _)| to_m(*a, p).length() < 600.0 || to_m(*b, p).length() < 600.0) {
                if pontoons.len() < 400 {
                    pontoons.push((a, b, w));
                }
            }
            for &(a, b, only) in piers.iter().filter(|(a, b, _)| to_m(*a, p).length() < 600.0 || to_m(*b, p).length() < 600.0) {
                let d = to_m(b, a);
                let len = d.length();
                if len < 8.0 {
                    continue;
                }
                let u = d / len;
                let nrm = DVec2::new(u.y, -u.x);
                let slots = ((len - 3.0) / 4.2) as usize;
                for k in 0..slots {
                    for side in [-1.0f64, 1.0] {
                        if rng.next() < 0.18 || only.is_some_and(|o| o != side) {
                            continue;
                        }
                        let along = 2.5 + k as f64 * 4.2;
                        let q = from_m(a, u * along + nrm * side * 6.5);
                        // Bow to the pier: the heading from the berth back to it.
                        let to = -nrm * side;
                        let heading = to.x.atan2(to.y);
                        // (Clear of the boats already berthed: side by side, or end to end.)
                        let clash = berths.iter().any(|o| {
                            let d = to_m(o.at, q);
                            let f = DVec2::new(o.heading.sin(), o.heading.cos());
                            if (o.heading - heading).cos().abs() > 0.98 {
                                d.dot(f).abs() < 11.0 && d.perp_dot(f).abs() < 3.9
                            } else {
                                d.length() < 11.0
                            }
                        });
                        if clash {
                            continue;
                        }
                        berths.push(Berth { at: q, heading, seed: rng.0 | 1 });
                    }
                }
                if berths.len() > 160 {
                    break;
                }
            }
            Marina { at: p, berths, pontoons, seed }
        })
        .collect()
}

// ----------------------------------------------------------------- thread

pub enum Ask {
    Region((u32, u32)),
    Marinas(DVec2),
}
pub enum Got {
    Region(Box<Region>),
    Marinas(Vec<Marina>),
}

pub struct Loader {
    ask: mpsc::Sender<Ask>,
    pub got: mpsc::Receiver<Got>,
}

impl Loader {
    pub fn start(src: Arc<Sources>) -> Self {
        let (ask, rx) = mpsc::channel::<Ask>();
        let (tx, got) = mpsc::channel();
        std::thread::Builder::new()
            .name("boats".into())
            .spawn(move || {
                while let Ok(first) = rx.recv() {
                    // Only the latest of each kind of request matters.
                    let (mut reg, mut mar) = (None, None);
                    for a in std::iter::once(first).chain(rx.try_iter()) {
                        match a {
                            Ask::Region(c) => reg = Some(c),
                            Ask::Marinas(p) => mar = Some(p),
                        }
                    }
                    if let Some(c) = reg {
                        let t = std::time::Instant::now();
                        let r = region(&src, c);
                        log::info!("boats: region {:?}: {} tiles, {} ferry routes, {} lanes, {} anchorages, {} small-craft spots ({:.0} ms)", c, r.tiles.len(), r.routes.len(), r.lanes.len(), r.anchors.len(), r.spots.len(), t.elapsed().as_secs_f64() * 1000.0);
                        if tx.send(Got::Region(Box::new(r))).is_err() {
                            return;
                        }
                    }
                    if let Some(p) = mar {
                        let m = marinas(&src, p);
                        log::info!("boats: {} harbours near {:.3},{:.3} ({} berths, {} pontoons)", m.len(), p.y, p.x, m.iter().map(|m| m.berths.len()).sum::<usize>(), m.iter().map(|m| m.pontoons.len()).sum::<usize>());
                        if tx.send(Got::Marinas(m)).is_err() {
                            return;
                        }
                    }
                }
            })
            .expect("boats thread");
        Loader { ask, got }
    }

    pub fn ask(&self, a: Ask) {
        let _ = self.ask.send(a);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lane_loops_back_on_itself() {
        let l = Lane { a: DVec2::new(0.0, 45.0), dir: DVec2::new(0.0, 1.0), len: 10_000.0, seed: 1 };
        let (p0, d0) = l.at(0.0);
        let (p1, _) = l.at(l.total() - 0.01);
        assert!(p0.distance(p1) < 0.1, "{p0} {p1}");
        assert!(d0.distance(DVec2::new(0.0, 1.0)) < 1e-9);
        // The way back runs SEP to the left (west of a northward leg), southward.
        let (p, d) = l.at(l.len + 0.5 * std::f64::consts::PI * SEP + 5000.0);
        assert!((p.x + SEP).abs() < 1e-6 && (p.y - 5000.0).abs() < 1e-6, "{p}");
        assert!(d.y < -0.99);
        // Continuous all the way round.
        let mut last = l.at(0.0).0;
        for k in 1..2000 {
            let (q, _) = l.at(k as f64 * l.total() / 2000.0);
            assert!(q.distance(last) < 1.01 * l.total() / 2000.0 + 1e-6, "jump at {k}");
            last = q;
        }
    }

    #[test]
    fn pieces_cut_at_tile_edges_join_up() {
        let a = vec![DVec2::new(0.0, 50.0), DVec2::new(0.1, 50.0)];
        let b = vec![DVec2::new(0.2, 50.0), DVec2::new(0.1, 50.00001)];
        let c = vec![DVec2::new(0.2, 50.0), DVec2::new(0.3, 50.1)];
        let j = join(vec![a, b, c]);
        assert_eq!(j.len(), 1);
        assert_eq!(j[0].len(), 4);
        let r = Route::new(j[0].clone(), [false, false]);
        assert!((r.len - (to_m(DVec2::new(0.0, 50.0), DVec2::new(0.2, 50.0)).length() + to_m(DVec2::new(0.2, 50.0), DVec2::new(0.3, 50.1)).length())).abs() < 25.0, "{}", r.len);
    }

    #[test]
    fn a_branch_runs_on_along_the_trunk_to_its_terminal() {
        // A trunk west to east, a branch leaving it halfway, north-east.
        let trunk = vec![DVec2::new(0.0, 50.0), DVec2::new(0.05, 50.0), DVec2::new(0.1, 50.0)];
        let branch = vec![DVec2::new(0.05, 50.0), DVec2::new(0.08, 50.03)];
        let out = branches(vec![trunk.clone(), branch]);
        assert_eq!(out[0], trunk);
        // The branch now starts at the trunk's west end (coming in from the
        // north-east, it carries on west most smoothly).
        assert_eq!(out[1][0], DVec2::new(0.0, 50.0));
        assert_eq!(*out[1].last().unwrap(), DVec2::new(0.08, 50.03));
    }

    #[test]
    fn clipping_keeps_the_inside() {
        assert_eq!(clip([-10.0, 5.0], [10.0, 5.0], 20.0), Some((0.5, 1.0)));
        assert_eq!(clip([-10.0, -5.0], [-1.0, -5.0], 20.0), None);
    }

    #[test]
    fn the_water_is_looked_up_where_it_was_drawn() {
        // One tile, its west half sea.
        let id = TileId::at(0.8, 0.05, Z);
        let mut t = vec![LAND; RES * RES];
        for j in 0..RES {
            for i in 0..RES / 2 {
                t[j * RES + i] = OCEAN;
            }
        }
        let r = Region::from_tiles((id.x, id.y), [((id.x, id.y), t)].into_iter().collect());
        let (la, lo) = id.lat_lon(0.25, 0.5);
        assert_eq!(r.water(DVec2::new(lo.to_degrees(), la.to_degrees())), Some(OCEAN));
        let (la, lo) = id.lat_lon(0.75, 0.5);
        assert_eq!(r.water(DVec2::new(lo.to_degrees(), la.to_degrees())), Some(LAND));
        assert!(!r.clear(DVec2::new(id.lat_lon(0.1, 0.5).1.to_degrees(), id.lat_lon(0.1, 0.5).0.to_degrees()), DVec2::new(id.lat_lon(0.9, 0.5).1.to_degrees(), id.lat_lon(0.9, 0.5).0.to_degrees()), 50.0));
    }
}
