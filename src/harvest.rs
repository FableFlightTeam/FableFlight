//! The harvest and the ploughing, seen from the air: combine harvesters
//! cutting the cereals in July and August and the maize in September and
//! October, a tractor and trailer coming alongside to take the grain and
//! going off to the farm, tractors ploughing the stubble in the autumn.
//!
//! When: the cropland's own farming year (terrain.wgsl `farm_year`, season.rs
//! `fields`) decides which day each field is harvested and ploughed: by its
//! map polygon (the tile mask's seed), a whole field on one day at an hour of
//! its own (10:00 to 18:00 local solar time). This is that calendar's twin
//! (`field_day`, `field_hour`, `events`, `due_today`, which must match the
//! shader): the fields round the camera whose work falls on today get their
//! machines for a working day's span around that hour, long enough for the
//! field at the machines' real rate, from 9:00 to 21:30 at the latest for the
//! harvest (headlamps at dusk), 7:30 to 20:00 for the ploughing. They work
//! only while it is dry: in the rain they stop where they are and pick up
//! after, as far as the light lasts. The rest of the cropland changes all at
//! once at the field's hour, as before.
//!
//! What: the zoom-14 vector tiles' farmland polygons (OSM landuse=farmland;
//! data © OpenStreetMap contributors, ODbL), the ones near enough to a
//! rectangle, between 1.5 and 150 ha, whole in their tile (where the mask's
//! seed is the polygon's own). Which crop: as the shader reads it, from the
//! photo (golden a cereal, green a spring crop). Back and forth along the
//! field's long side, pass by pass (7.5 m cereal header, a six-row maize
//! header's 6 m, a six-furrow plough's 2.4 m), turning on the headland; up
//! to three combines (two ploughs) on a big field, each on its own strip.
//! What is done shows on the ground (Globals `harvest`, terrain.wgsl
//! `harvest_slot`): the ripe crop turns to stubble, the stubble to fresh
//! furrows, behind the machines, so a field is part cut. A dust trail drifts
//! downwind off a combine on a dry day (contrails.rs, the ribbons that draw
//! the crop dusters' spray).
//!
//! Cost: the fields are read on a thread of their own; the choice of fields
//! is made every two seconds; at most `SLOTS` machines' strips, a handful of
//! instances each, drawn within a few kilometres; no allocation a frame.
//! Made up: the machines' colours, the share of fields worked by contractors'
//! fleets, the trailer's comings and goings; not modelled: balers and the
//! straw's bales, cultivators and drills, sugar beet and potato harvesters
//! (beet fields get a combine too), gulls behind the plough, roads to the farm.

pub mod models;

use crate::geo::{self, TileId};
use crate::graphics::Level;
use crate::render::Inst;
use crate::sources::{Sources, LC_FARM};
use glam::{DVec3, Vec2};
use std::collections::HashMap;
use std::sync::{mpsc, Arc};

const Z: u8 = crate::sources::DATA_ZOOM;
/// The machines' strips at once (terrain.wgsl HARVEST_N).
pub const SLOTS: usize = 8;
/// The first mesh id of the farm machines among the instanced solids.
pub const BASE: u32 = crate::smoke::BASE + crate::smoke::N_MESHES;

/// Globals `harvest` with no field at work.
pub const EMPTY: [[f32; 4]; 3 * SLOTS] = {
    let mut a = [[0.0; 4]; 3 * SLOTS];
    a[2] = [0.0, 0.0, 0.0, -1.0];
    a
};

pub fn models() -> Vec<models::MeshData> {
    models::build()
}

/// What the setting (World details) allows: how many machines' strips, how
/// far round the camera fields are worked, how far machines are drawn (m).
pub struct Caps {
    pub slots: usize,
    pub reach: f64,
    pub draw: f64,
}
pub fn caps(level: Level) -> Caps {
    match level {
        Level::Off => Caps { slots: 0, reach: 0.0, draw: 0.0 },
        Level::Low => Caps { slots: 3, reach: 3_000.0, draw: 2_500.0 },
        Level::Medium => Caps { slots: 5, reach: 4_000.0, draw: 3_500.0 },
        Level::High | Level::Ultra => Caps { slots: SLOTS, reach: 5_000.0, draw: 4_500.0 },
    }
}

// ------------------------------------------------------- the farming year

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
fn fract(x: f32) -> f32 {
    x - x.floor()
}
/// A field's lateness by its polygon (terrain.wgsl `jf`), from the mask's seed.
pub fn lateness(seed: u8) -> f32 {
    fract(seed as f32 * 0.618)
}
/// terrain.wgsl `farm_day`: the field's day of the farming year at `x`
/// (season.rs `fields` [0]), `shift` (its [2]).
pub fn field_day(x: f32, jf: f32, shift: f32) -> f32 {
    let d0 = x + (jf - 0.5) * 20.0;
    d0 - shift * (1.0 - 2.0 * smoothstep(150.0, 230.0, d0))
}
/// terrain.wgsl `farm_hour`: the hour (local solar time) of a field's work.
pub fn field_hour(jf: f32) -> f32 {
    10.0 + 8.0 * fract(jf * 7.31)
}
/// terrain.wgsl `farm_events`: the harvest and ploughing days.
pub fn events(jf: f32, cereal: bool) -> (f32, f32) {
    let jp = fract(jf * 3.7 + 0.21);
    if cereal {
        let h = 200.0 + jf * 22.0;
        (h, h + 22.0 + jp * 40.0)
    } else {
        let h = 268.0 + jf * 35.0;
        (h, (h + 8.0 + jp * 40.0).min(352.0))
    }
}
/// Whether the work due on day `e` falls on today (terrain.wgsl `farm_past`:
/// on the first day whose noon is past it).
pub fn due_today(x: f32, e: f32, jf: f32, shift: f32) -> bool {
    let day = x.floor();
    field_day(day - 0.5, jf, shift) < e && field_day(day + 0.5, jf, shift) >= e
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Work {
    Harvest,
    Plough,
}

/// A machine's pass width (m), working speed (m/s), the time a turn on the
/// headland takes (s), the earliest and latest hours of work.
struct Rate {
    pass: f32,
    speed: f32,
    turn: f32,
    from: f32,
    until: f32,
    most: usize,
}
fn rate(work: Work, cereal: bool) -> Rate {
    match (work, cereal) {
        // 7.5 m header at 6.5 km/h; a maize header's 6 m at 6 km/h.
        (Work::Harvest, true) => Rate { pass: 7.5, speed: 1.8, turn: 30.0, from: 9.0, until: 21.5, most: 3 },
        (Work::Harvest, false) => Rate { pass: 6.0, speed: 1.65, turn: 30.0, from: 9.0, until: 21.5, most: 3 },
        // Six furrows of 0.4 m at 7.5 km/h.
        (Work::Plough, _) => Rate { pass: 2.4, speed: 2.1, turn: 22.0, from: 7.5, until: 20.0, most: 2 },
    }
}

// ------------------------------------------------------------------ fields

/// A field of the map: its box along its longest side, as the tile mask has
/// its direction and seed.
pub struct Field {
    pub id: u64,
    /// the box's middle (radians)
    pub lat: f64,
    pub lon: f64,
    /// the long axis (radians from east toward north), half its length and width (m)
    pub axis: f32,
    pub half_len: f32,
    pub half_wid: f32,
    pub area: f32,
    pub seed: u8,
    /// seed << 8 | the direction byte (sources.rs `ground_mask`)
    pub key: u32,
    /// a cereal, else a spring crop (by the photo, as terrain.wgsl reads it)
    pub cereal: bool,
    /// the polygon in the box's frame (along, across; m)
    pub ring: Vec<Vec2>,
}

fn srgb_lin(c: u8) -> f32 {
    let c = c as f32 / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// The crop in the photo at a point (tile units) as the shader reads it:
/// how much a cereal (1) rather than a spring crop (0).
fn crop_at(img: &image::RgbaImage, ext: f32, t: [f32; 2], seed: u8) -> f32 {
    let (iw, ih) = (img.width() as i64, img.height() as i64);
    let (px, py) = ((t[0] / ext * iw as f32) as i64, (t[1] / ext * ih as f32) as i64);
    let mut c = [0f32; 3];
    for dy in -1..=1 {
        for dx in -1..=1 {
            let p = img.get_pixel((px + dx).clamp(0, iw - 1) as u32, (py + dy).clamp(0, ih - 1) as u32);
            for k in 0..3 {
                c[k] += srgb_lin(p[k]) / 9.0;
            }
        }
    }
    let sum = c[0] + c[1] + c[2] + 0.02;
    let gex = (2.0 * c[1] - c[0] - c[2]) / sum;
    let yel = (c[0] + c[1] - 2.0 * c[2]) / sum;
    let green = smoothstep(0.02, 0.08, gex);
    let gold = smoothstep(0.08, 0.14, yel) * smoothstep(0.12, 0.2, sum / 3.0) * (1.0 - green);
    let bare = if seed & 1 != 0 { 1.0 } else { 0.0 };
    gold + (1.0 - gold - green) * bare
}

/// The fields of one tile. The map's farmland polygons are seldom single
/// fields (they are often whole stretches of open country), so fields are
/// cut out of them: rectangles of a field's size (300 to 560 m by 150 to
/// 260 m, by the polygon, or as much as a smaller polygon holds) along the
/// polygon's longest side, as the tile mask lays its crop rows, a track's
/// width apart, wholly inside it, where it is the polygon on top in the
/// mask, and in this tile (where the mask's seed is the polygon's), clear
/// of woods, water, buildings, towns and roads (airlife/sites.rs `Raster`).
fn read_tile(src: &Sources, id: TileId) -> Vec<Arc<Field>> {
    use crate::airlife::sites::{hash, unit, Raster, R_BUILDING, R_PAVED, R_TOWN, R_WATER, R_WOOD};
    let Ok(vt) = src.vector(id) else { return Vec::new() };
    if !vt.landcover.iter().any(|(c, _)| *c == LC_FARM) {
        return Vec::new();
    }
    let img = src.imagery(id).ok();
    let ext = vt.extent;
    let unit_m = (id.width_m() / ext as f64) as f32;
    // What is in the way, on 20 m cells round the tile.
    let (clat, clon) = id.lat_lon(0.5, 0.5);
    let origin = geo::lla_to_pos(clat, clon, 0.0);
    let mut raster = Raster::build(src, origin, (id.width_m() * 0.5) as f32 + 40.0, 20.0);
    raster.trees_from_imagery(src, origin);
    let (e0, n0, u0) = geo::enu(origin);
    let local = |t: [f32; 2]| {
        let (la, lo) = id.lat_lon((t[0] / ext) as f64, (t[1] / ext) as f64);
        let w = geo::lla_to_pos(la, lo, 0.0);
        let v = w * (geo::R / w.dot(u0).max(1.0)) - origin;
        Vec2::new(v.dot(e0) as f32, v.dot(n0) as f32)
    };
    let block = R_BUILDING | R_WOOD | R_WATER | R_PAVED | R_TOWN;
    // The polygons as the mask stamps them (sources.rs `ground_mask`): the
    // farmland in order, the last on top (a field drawn over a stretch of
    // farmland), then the kinds stamped over it; with their boxes.
    type Poly = ([f32; 4], Vec<Vec<Vec2>>);
    let poly = |rings: &Vec<Vec<[f32; 2]>>| -> Poly {
        let mut b = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
        for p in &rings[0] {
            b = [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])];
        }
        (b, rings.iter().map(|r| r.iter().map(|p| Vec2::new(p[0], p[1])).collect()).collect())
    };
    let inside = |q: &Poly, t: Vec2| t.x >= q.0[0] && t.y >= q.0[1] && t.x <= q.0[2] && t.y <= q.0[3] && crate::airports::in_poly(t, &q.1);
    let farms: Vec<(usize, Poly)> = vt.landcover.iter().enumerate().filter(|(_, (c, r))| *c == LC_FARM && !r.is_empty() && r[0].len() >= 4).map(|(i, (_, r))| (i, poly(r))).collect();
    let over: Vec<Poly> = vt.landcover.iter().filter(|(c, r)| matches!(*c, crate::sources::LC_WET | crate::sources::LC_SCRUB | crate::sources::LC_WOOD | crate::sources::LC_BARE | crate::sources::LC_ROCK) && !r.is_empty()).map(|(_, r)| poly(r)).chain(vt.landuse.iter().filter(|(c, r)| *c == crate::sources::LU_OPEN && !r.is_empty()).map(|(_, r)| poly(r))).collect();
    let mut out = Vec::new();
    let mut polys = 0;
    for (fi, &(li, _)) in farms.iter().enumerate() {
        let rings = &vt.landcover[li].1;
        let r0 = &rings[0];
        let area = crate::mvt::signed_area(r0).abs() * unit_m * unit_m;
        if area < 12_000.0 {
            continue;
        }
        polys += 1;
        // The seed and direction as the tile mask has them (sources.rs `ground_mask`).
        let first = r0[0];
        let seed = ((first[0].to_bits().wrapping_mul(0x9e37_79b9) ^ first[1].to_bits().wrapping_mul(0x85eb_ca6b)) >> 28) as u8;
        let (mut best, mut ang, mut ax) = (0f32, 0f32, [1f32, 0.0]);
        for i in 0..r0.len() {
            let (a, b) = (r0[i], r0[(i + 1) % r0.len()]);
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let l = dx * dx + dy * dy;
            if l > best {
                best = l;
                ang = (-dy).atan2(dx).rem_euclid(std::f32::consts::PI);
                let n = l.sqrt();
                ax = [dx / n, dy / n];
            }
        }
        let abyte = ((ang / std::f32::consts::PI * 256.0) as u32).min(255);
        // The polygon's box along its longest side (tile units; y runs south).
        let pe = [-ax[1], ax[0]];
        let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
        for p in r0 {
            let (u, v) = (p[0] * ax[0] + p[1] * ax[1], p[0] * pe[0] + p[1] * pe[1]);
            lo = [lo[0].min(u), lo[1].min(v)];
            hi = [hi[0].max(u), hi[1].max(v)];
        }
        let axis = (-ax[1]).atan2(ax[0]);
        let ph = hash(seed as u64 ^ ((first[0].to_bits() as u64) << 20) ^ first[1].to_bits() as u64);
        // (A field drawn on its own is one cell, as big as it will hold.)
        let (bl, bw) = ((hi[0] - lo[0]) * unit_m, (hi[1] - lo[1]) * unit_m);
        let (len, wid, gap) = ((300.0 + 260.0 * unit(ph)).min(bl - 24.0), (150.0 + 110.0 * unit(hash(ph))).min(bw - 24.0), 12.0);
        if len < 150.0 || wid < 70.0 {
            continue;
        }
        let (lu, lv) = ((len + gap) / unit_m, (wid + gap) / unit_m);
        let (ni, nj) = (((hi[0] - lo[0]) / lu).floor() as i32, ((hi[1] - lo[1]) / lv).floor() as i32);
        if ni < 1 || nj < 1 {
            continue;
        }
        // (Centred in the box, the spare length shared at both ends.)
        let (su, sv) = ((hi[0] - lo[0] - ni as f32 * lu) * 0.5, (hi[1] - lo[1] - nj as f32 * lv) * 0.5);
        for i in 0..ni {
            for j in 0..nj {
                let (cu, cv) = (lo[0] + su + (i as f32 + 0.5) * lu, lo[1] + sv + (j as f32 + 0.5) * lv);
                // (Along, across in metres; across toward the north side of the axis, as `Slot::ac`.)
                let to_tile = |du: f32, dv: f32| {
                    let (u, v) = (cu + du / unit_m, cv - dv / unit_m);
                    [u * ax[0] + v * pe[0], u * ax[1] + v * pe[1]]
                };
                let mut ok = true;
                'pts: for fu in [-0.5, -0.25, 0.0, 0.25, 0.5] {
                    for fv in [-0.5, 0.0, 0.5] {
                        let t = to_tile(fu * (len - 4.0), fv * (wid - 4.0));
                        let tv = Vec2::new(t[0], t[1]);
                        // (In this polygon and on top there, nothing stamped over it, nothing in the way.)
                        if t[0] <= 1.0 || t[1] <= 1.0 || t[0] >= ext - 1.0 || t[1] >= ext - 1.0 || !inside(&farms[fi].1, tv) || farms[fi + 1..].iter().any(|q| inside(&q.1, tv)) || over.iter().any(|q| inside(q, tv)) || raster.at(local(t)) & block != 0 {
                            ok = false;
                            break 'pts;
                        }
                    }
                }
                if !ok {
                    continue;
                }
                let mid = to_tile(0.0, 0.0);
                // The crop as the shader reads it from the photo, at nine points inside.
                let cereal = match &img {
                    Some(img) => {
                        let mut w = 0.0;
                        for fu in [-0.3, 0.0, 0.3] {
                            for fv in [-0.3, 0.0, 0.3] {
                                w += crop_at(img, ext, to_tile(fu * len, fv * wid), seed);
                            }
                        }
                        w / 9.0 > 0.5
                    }
                    None => seed & 1 != 0,
                };
                let (lat, lon) = id.lat_lon((mid[0] / ext) as f64, (mid[1] / ext) as f64);
                let (hl, hw) = (len * 0.5, wid * 0.5);
                let k = ((lat.to_degrees() * 1e5).round() as i64 as u64) << 32 ^ ((lon.to_degrees() * 1e5).round() as i64 as u64 & 0xFFFF_FFFF);
                let ring = vec![Vec2::new(-hl, -hw), Vec2::new(hl, -hw), Vec2::new(hl, hw), Vec2::new(-hl, hw)];
                out.push(Arc::new(Field { id: hash(k ^ seed as u64), lat, lon, axis, half_len: hl, half_wid: hw, area: len * wid, seed, key: (seed as u32) << 8 | abyte, cereal, ring }));
            }
        }
    }
    log::debug!("harvest: tile {id:?}: {} fields in {polys} farmland polygons", out.len());
    out
}

struct Ask {
    tiles: Vec<TileId>,
}

struct Loader {
    ask: mpsc::Sender<Ask>,
    got: mpsc::Receiver<Vec<Arc<Field>>>,
}

impl Loader {
    fn start(src: Arc<Sources>) -> Self {
        let (ask, rx) = mpsc::channel::<Ask>();
        let (tx, got) = mpsc::channel();
        std::thread::Builder::new()
            .name("harvest".into())
            .spawn(move || {
                let mut cache: HashMap<TileId, Arc<Vec<Arc<Field>>>> = HashMap::new();
                while let Ok(first) = rx.recv() {
                    // Only the latest request matters.
                    let a = rx.try_iter().last().unwrap_or(first);
                    let t = std::time::Instant::now();
                    let mut all = Vec::new();
                    for id in &a.tiles {
                        let v = cache.entry(*id).or_insert_with(|| Arc::new(read_tile(&src, *id))).clone();
                        all.extend(v.iter().cloned());
                    }
                    cache.retain(|id, _| a.tiles.contains(id));
                    log::info!("harvest: {} fields in {} tiles ({:.0} ms)", all.len(), a.tiles.len(), t.elapsed().as_secs_f64() * 1000.0);
                    if tx.send(all).is_err() {
                        break;
                    }
                }
            })
            .expect("harvest thread");
        Self { ask, got }
    }
}

// ------------------------------------------------------------------- slots

/// Where a machine is on its strip: the passes done, how far along the next
/// it has got (the cut's edge, m along the strip from its middle), which
/// way it goes, its place across, and its heading (along, across: unit).
#[derive(Clone, Copy, Default)]
struct Pose {
    done: f32,
    edge: f32,
    dir: f32,
    u: f32,
    v: f32,
    head: Vec2,
    turning: bool,
}

/// One machine's strip of a field.
struct Slot {
    field: u64,
    strip: u8,
    work: Work,
    cereal: bool,
    key: u32,
    /// the strip's middle on the ground (planet frame), along and across (unit, tangent)
    mid: DVec3,
    ax: DVec3,
    ac: DVec3,
    half_len: f32,
    half_wid: f32,
    pass: f32,
    /// each pass's start and end along the strip (m from its middle), inside the polygon
    passes: Vec<(f32, f32)>,
    /// the whole way (m, a turn as the way it would go meanwhile)
    total: f32,
    speed: f32,
    turn_m: f32,
    /// the working day: start (local hours), length (hours)
    start: f32,
    hours: f32,
    prog: f32,
    working: bool,
    rain: bool,
    pose: Pose,
    /// seconds of the trailer's round
    t: f64,
    colour: usize,
    keep: bool,
}

impl Slot {
    fn pose_at(&self, prog: f32) -> Pose {
        let n = self.passes.len();
        let v_of = |i: usize| -self.half_wid + (i as f32 + 0.5) * self.pass;
        let mut s = if prog < 1.0 { prog * self.total } else { f32::MAX };
        for (i, &(a, b)) in self.passes.iter().enumerate() {
            let dir = if i % 2 == 0 { 1.0 } else { -1.0 };
            let l = (b - a).max(0.0);
            if s <= l {
                let u = if dir > 0.0 { a + s } else { b - s };
                return Pose { done: i as f32, edge: u, dir, u, v: v_of(i), head: Vec2::new(dir, 0.0), turning: false };
            }
            s -= l;
            if i + 1 < n && s <= self.turn_m {
                // Round on the headland onto the next pass, the other way.
                let f = s / self.turn_m;
                let end = if dir > 0.0 { b } else { a };
                let (na, nb) = self.passes[i + 1];
                let next = if dir > 0.0 { nb } else { na };
                let ang = f * std::f32::consts::PI;
                let u = end + (next - end) * f + dir * ang.sin() * 7.0;
                return Pose { done: (i + 1) as f32, edge: next, dir: -dir, u, v: v_of(i) + (v_of(i + 1) - v_of(i)) * f, head: Vec2::new(dir * ang.cos(), ang.sin()), turning: true };
            }
            s -= self.turn_m;
        }
        // Done: standing at the end of the last pass.
        let i = n.saturating_sub(1);
        let dir = if i % 2 == 0 { 1.0 } else { -1.0 };
        let (a, b) = self.passes.get(i).copied().unwrap_or((0.0, 0.0));
        let u = if dir > 0.0 { b } else { a };
        Pose { done: n as f32 + 1.0, edge: u, dir, u, v: v_of(i), head: Vec2::new(dir, 0.0), turning: false }
    }

    /// A point of the strip (along, across) on the sphere (ground at 0).
    fn at(&self, u: f32, v: f32) -> DVec3 {
        self.mid + self.ax * u as f64 + self.ac * v as f64
    }
}

/// A field whose work falls now: which, the work, its strips, the day's span.
#[derive(Clone, Copy)]
struct Pick {
    fi: usize,
    work: Work,
    n: u8,
    start: f32,
    hours: f32,
    dist: f64,
}

#[derive(Default)]
pub struct Harvest {
    loader: Option<Loader>,
    fields: Vec<Arc<Field>>,
    slots: Vec<Slot>,
    picks: Vec<Pick>,
    at: Option<(DVec3, f64)>,
    since: f64,
    last_x: Option<f32>,
    /// combines' dust, for contrails.rs: (key, where, velocity)
    pub dust: Vec<(u32, DVec3, DVec3)>,
    /// fields near, strips worked, combines and tractors drawn, the nearest machine (m)
    pub drawn: (usize, usize, usize, usize, f64),
    /// --detail-view 6 (a combine) or 7 (a plough): one at work on the nearest field, whatever the date
    force: Option<Work>,
    /// fields near whose harvest, whose ploughing falls today (and their hours, the first)
    pub due: (usize, usize, f32),
}

/// Machines' colours (linear): a farm's own, made up, after no maker.
const COLOURS: [[f32; 3]; 5] = [[0.06, 0.2, 0.04], [0.42, 0.03, 0.02], [0.55, 0.42, 0.03], [0.3, 0.36, 0.1], [0.04, 0.09, 0.3]];

impl Harvest {
    pub fn with_force(kind: Option<i32>) -> Self {
        let force = match kind {
            Some(6) => Some(Work::Harvest),
            Some(7) => Some(Work::Plough),
            _ => None,
        };
        Self { force, ..Default::default() }
    }

    /// Asks for the fields round the camera when it has moved a good way,
    /// chooses the fields at work every two seconds, and moves the machines
    /// on (`dt` game seconds; `fields`: season.rs `fields` as the shader has
    /// it; `rain(pos)`: rain falling on the ground there; `ground(lat, lon)`
    /// radians: height).
    #[allow(clippy::too_many_arguments)]
    pub fn step(&mut self, dt: f64, cam: DVec3, level: Level, src: &Arc<Sources>, fields: [f32; 4], rain: &dyn Fn(DVec3) -> f64, ground: &dyn Fn(f64, f64) -> Option<f64>) {
        let caps = caps(level);
        if caps.slots == 0 || fields[3] < 0.5 {
            self.slots.clear();
            self.at = None;
            self.dust.clear();
            return;
        }
        if self.at.is_none_or(|(p, r)| p.distance(cam) > 1200.0 || r != caps.reach) {
            let (lat, lon, _) = geo::pos_to_lla(cam);
            let c = TileId::at(lat, lon, Z);
            let w = c.width_m();
            let k = (caps.reach / w).ceil() as i64 + 1;
            let n = 1i64 << Z;
            let mut tiles = Vec::new();
            for dy in -k..=k {
                for dx in -k..=k {
                    let (x, y) = ((c.x as i64 + dx).rem_euclid(n) as u32, c.y as i64 + dy);
                    if y < 0 || y >= n {
                        continue;
                    }
                    let id = TileId::new(Z, x, y as u32);
                    let (la, lo) = id.lat_lon(0.5, 0.5);
                    if (geo::lla_to_pos(la, lo, 0.0) - cam).length() < caps.reach + 0.75 * w {
                        tiles.push(id);
                    }
                }
            }
            self.loader.get_or_insert_with(|| Loader::start(src.clone())).ask.send(Ask { tiles }).ok();
            self.at = Some((cam, caps.reach));
        }
        if let Some(l) = &self.loader {
            if let Some(f) = l.got.try_iter().last() {
                self.fields = f;
                self.since = 1e9;
                if log::log_enabled!(log::Level::Debug) {
                    // (Which days the fields near have their work: for finding them.)
                    let mut s = String::new();
                    for day in 180..330 {
                        let x = day as f32 + 0.5;
                        let (h, p) = self.fields.iter().fold((0, 0), |(h, p), f| {
                            let jf = lateness(f.seed);
                            let (eh, ep) = events(jf, f.cereal);
                            (h + due_today(x, eh, jf, fields[2]) as usize, p + due_today(x, ep, jf, fields[2]) as usize)
                        });
                        if h + p > 0 {
                            s += &format!(" {day}:{h}/{p}");
                        }
                    }
                    log::debug!("harvest calendar (day: fields to harvest/plough):{s}");
                }
            }
        }
        let (x, shift) = (fields[0], fields[2]);
        let hour = fract(x) * 24.0;
        // The game's hours since last frame (the clock may run fast, or jump).
        let dh = self.last_x.map_or(0.0, |l| (x - l) * 24.0);
        let jumped = !(0.0..2.0).contains(&dh);
        self.last_x = Some(x);
        self.since += dt.max(0.0);
        if self.since > 2.0 || jumped {
            self.since = 0.0;
            self.choose(cam, &caps, x, shift, hour, rain, ground);
        }
        for s in self.slots.iter_mut() {
            let target = ((hour - s.start) / s.hours).clamp(0.0, 1.0);
            if jumped {
                s.prog = target;
            }
            s.working = hour >= s.start && s.prog < 1.0 && !s.rain && dh > 0.0;
            if s.working {
                // (Back from a stop in the rain: a little faster till it has caught up.)
                let k = if s.prog < target - 0.01 { 2.0 } else { 1.0 };
                s.prog = (s.prog + dh / s.hours * k).min(1.0);
                s.t += dt;
            }
            s.pose = s.pose_at(s.prog);
        }
    }

    /// Which fields have their work now, nearest first, as many strips as allowed.
    #[allow(clippy::too_many_arguments)]
    fn choose(&mut self, cam: DVec3, caps: &Caps, x: f32, shift: f32, hour: f32, rain: &dyn Fn(DVec3) -> f64, ground: &dyn Fn(f64, f64) -> Option<f64>) {
        self.picks.clear();
        self.due = (0, 0, 24.0);
        for (fi, f) in self.fields.iter().enumerate() {
            let p = geo::lla_to_pos(f.lat, f.lon, 0.0);
            let dist = p.distance(cam);
            if dist > caps.reach {
                continue;
            }
            let jf = lateness(f.seed);
            let (eh, ep) = events(jf, f.cereal);
            if due_today(x, eh, jf, shift) {
                self.due.0 += 1;
                self.due.2 = self.due.2.min(field_hour(jf));
            } else if due_today(x, ep, jf, shift) {
                self.due.1 += 1;
                self.due.2 = self.due.2.min(field_hour(jf));
            }
            let work = if due_today(x, eh, jf, shift) {
                Work::Harvest
            } else if due_today(x, ep, jf, shift) {
                Work::Plough
            } else if self.force.is_some() {
                self.force.unwrap()
            } else {
                continue;
            };
            let r = rate(work, f.cereal);
            // One machine's hours on the whole field; as many as it takes to be done in a day.
            let one = (f.area / r.pass / r.speed + (f.half_wid * 2.0 / r.pass) * r.turn) / 3600.0;
            let n = ((one / 8.0).ceil() as usize).clamp(1, r.most);
            let hours = one / n as f32;
            if hours > r.until - r.from - 0.5 {
                continue;
            }
            let at = field_hour(jf);
            let mut start = (at - hours * 0.5).clamp(r.from, r.until - hours);
            if self.force.is_some() && !due_today(x, eh, jf, shift) && !due_today(x, ep, jf, shift) {
                // (Forced: a field part done now, whatever its day.)
                start = hour - 0.4 * hours;
            }
            if hour < start - 0.5 || hour > start + hours + 0.5 {
                continue;
            }
            self.picks.push(Pick { fi, work, n: n as u8, start, hours, dist });
        }
        self.picks.sort_by(|a, b| a.dist.total_cmp(&b.dist));
        if let Some(w) = self.force {
            // (Forced: only the nearest such field.)
            if let Some(k) = self.picks.iter().position(|p| p.work == w) {
                let p = self.picks[k];
                self.picks.clear();
                self.picks.push(p);
            }
        }
        for s in self.slots.iter_mut() {
            s.keep = false;
        }
        let mut used = 0;
        for k in 0..self.picks.len() {
            let p = self.picks[k];
            if used + p.n as usize > caps.slots {
                continue;
            }
            used += p.n as usize;
            let f = self.fields[p.fi].clone();
            for strip in 0..p.n {
                if let Some(s) = self.slots.iter_mut().find(|s| s.field == f.id && s.strip == strip && s.work == p.work) {
                    s.keep = true;
                    continue;
                }
                self.slots.push(new_slot(&f, strip, p, hour, ground));
            }
        }
        self.slots.retain(|s| s.keep);
        for s in self.slots.iter_mut() {
            s.rain = rain(s.mid) > 0.03;
        }
    }

    pub fn count(&self) -> (usize, usize) {
        (self.fields.len(), self.slots.len())
    }

    /// For Globals `harvest` (terrain.wgsl `harvest_slot`): each strip
    /// relative to the camera, on its tangent plane (`east`, `north`).
    pub fn globals(&self, cam: DVec3, out: &mut [[f32; 4]; 3 * SLOTS]) {
        let (east, north, _) = geo::enu(cam);
        let mut i = 0;
        for s in &self.slots {
            if i >= SLOTS {
                break;
            }
            let rel = s.mid - cam;
            let a = glam::DVec2::new(s.ax.dot(east), s.ax.dot(north)).normalize_or_zero();
            let mode = match (s.work, s.cereal) {
                (Work::Harvest, true) => 0.0,
                (Work::Harvest, false) => 1.0,
                (Work::Plough, true) => 2.0,
                (Work::Plough, false) => 3.0,
            };
            out[i * 3] = [rel.dot(east) as f32, rel.dot(north) as f32, a.x as f32, a.y as f32];
            out[i * 3 + 1] = [s.half_len, s.half_wid, s.pass, s.key as f32];
            out[i * 3 + 2] = [s.pose.done, s.pose.edge, s.pose.dir, mode];
            i += 1;
        }
        if i < SLOTS {
            out[i * 3 + 2] = [0.0, 0.0, 0.0, -1.0];
        }
    }

    /// The machines in view (`dusk`: the sun low enough for their lamps),
    /// their lamps, and the combines' dust.
    #[allow(clippy::too_many_arguments)]
    pub fn instances(&mut self, cam: DVec3, level: Level, dusk: bool, dry: bool, visible: &dyn Fn(DVec3, f64) -> bool, ground: &dyn Fn(f64, f64) -> Option<f64>, out: &mut Vec<(u32, Inst)>, lights: &mut Vec<crate::airfield::Light>) {
        use models::*;
        let caps = caps(level);
        self.dust.clear();
        let mut drawn = (self.fields.len(), self.slots.len(), 0, 0, f64::MAX);
        let place = |s: &Slot, u: f32, v: f32| -> DVec3 {
            let p = s.at(u, v);
            let (la, lo, _) = geo::pos_to_lla(p);
            match ground(la, lo) {
                Some(h) => geo::lla_to_pos(la, lo, h),
                None => p,
            }
        };
        for (si, s) in self.slots.iter().enumerate() {
            let d = (s.mid - cam).length() - s.half_len.max(s.half_wid) as f64;
            if d > caps.draw || !visible(s.mid - cam, (s.half_len.max(s.half_wid) + 20.0) as f64) {
                continue;
            }
            let up = s.mid.normalize();
            let tint = COLOURS[s.colour % COLOURS.len()];
            let dir3 = |h: Vec2| (s.ax * h.x as f64 + s.ac * h.y as f64).normalize();
            let pose = s.pose;
            let fwd = dir3(pose.head);
            match s.work {
                Work::Harvest => {
                    // The cutter bar on the cut's edge (the turns: the header's middle where the machine is).
                    let bar = place(s, pose.u, pose.v);
                    let origin = bar - fwd * HEADER_AT as f64;
                    let rel = origin - cam;
                    drawn.4 = drawn.4.min(rel.length());
                    if !visible(rel, 12.0) {
                        continue;
                    }
                    out.push((BASE + COMBINE, inst(rel, fwd, up, tint)));
                    out.push((BASE + if s.cereal { HEADER_CEREAL } else { HEADER_MAIZE }, inst(bar - cam, fwd, up, tint)));
                    drawn.2 += 1;
                    // The trailer's round: up alongside to take the grain, back to the headland, now and then off to the farm.
                    let round = 420.0;
                    let (ph, odd) = (s.t % round, (s.t / round) as u64 % 2 == 1);
                    let left = -fwd.cross(up);
                    let park_v = -s.half_wid + 3.0;
                    let park_u = s.passes.first().map_or(-s.half_len, |p| p.0) - 14.0;
                    let park = place(s, park_u, park_v);
                    let park_dir = s.ax;
                    // Alongside: the trailer's middle under the auger's spout.
                    let beside = origin + left * 7.6 + fwd * (-1.2 + (HITCH + 5.8) as f64);
                    let unloading = s.working && !pose.turning && (40.0..130.0).contains(&ph);
                    let (tp, tf, shown) = if !s.working {
                        (park, park_dir, true)
                    } else if ph < 40.0 {
                        let f = ph / 40.0;
                        (park.lerp(beside, f), (beside - park).normalize_or(park_dir), true)
                    } else if ph < 130.0 {
                        (beside, fwd, true)
                    } else if ph < 180.0 {
                        let f = (ph - 130.0) / 50.0;
                        (beside.lerp(park, f), (park - beside).normalize_or(park_dir), true)
                    } else if odd && ph < 360.0 {
                        // Gone to the farm with the grain: out along the field and away.
                        let f = ((ph - 180.0) / 60.0).min(1.0);
                        (park - s.ax * (f * 150.0), -s.ax, ph < 240.0)
                    } else if odd {
                        let f = (ph - 360.0) / 60.0;
                        (park - s.ax * ((1.0 - f) * 150.0), s.ax, true)
                    } else {
                        (park, park_dir, true)
                    };
                    let tf = (tf - up * tf.dot(up)).normalize_or(s.ax);
                    if unloading {
                        out.push((BASE + AUGER_OUT, inst(rel, fwd, up, tint)));
                    } else {
                        out.push((BASE + AUGER, inst(rel, fwd, up, tint)));
                    }
                    if shown {
                        out.push((BASE + TRACTOR, inst(tp - cam, tf, up, tint)));
                        out.push((BASE + TRAILER, inst(tp + tf * HITCH as f64 * -1.0 - cam, tf, up, [0.3, 0.03, 0.02])));
                        drawn.3 += 1;
                        if dusk {
                            lamps(lights, tp - cam, tf, up, 1.6, 3.9);
                        }
                    }
                    if dusk && (s.working || s.prog < 1.0) {
                        lamps(lights, rel, fwd, up, 4.0, 1.8);
                    }
                    if dry && s.working && !pose.turning {
                        let tail = origin - fwd * COMBINE_TAIL as f64 + up * 2.6;
                        self.dust.push((0x4841_5256 ^ (s.field as u32).wrapping_add(si as u32 * 7919), tail, fwd * s.speed as f64));
                    }
                }
                Work::Plough => {
                    // The last body on the edge of the ploughing; the tractor ahead.
                    let tail = place(s, pose.u, pose.v);
                    let axle = tail + fwd * (HITCH + PLOUGH_LEN) as f64;
                    let rel = axle - cam;
                    drawn.4 = drawn.4.min(rel.length());
                    if !visible(rel, 12.0) {
                        continue;
                    }
                    out.push((BASE + TRACTOR, inst(rel, fwd, up, tint)));
                    out.push((BASE + PLOUGH, inst(rel - fwd * HITCH as f64, fwd, up, tint)));
                    drawn.3 += 1;
                    if dusk && s.prog < 1.0 {
                        lamps(lights, rel, fwd, up, 1.6, 3.9);
                    }
                }
            }
        }
        self.drawn = drawn;
    }

    /// The nearest machine at a work (--detail-view 6, 7).
    pub fn view_target(&self, from: DVec3, work: Work, ground: &dyn Fn(f64, f64) -> Option<f64>) -> Option<DVec3> {
        let s = self.slots.iter().filter(|s| s.work == work).min_by(|a, b| a.mid.distance(from).total_cmp(&b.mid.distance(from)))?;
        let p = s.at(s.pose.u, s.pose.v);
        let (la, lo, _) = geo::pos_to_lla(p);
        Some(geo::lla_to_pos(la, lo, ground(la, lo)?))
    }
}

/// A machine's model matrix (body frame: x right, y up, z aft).
fn inst(rel: DVec3, fwd: DVec3, up: DVec3, tint: [f32; 3]) -> Inst {
    let right = fwd.cross(up);
    let (x, y, z) = (right.as_vec3(), up.as_vec3(), (-fwd).as_vec3());
    let o = rel.as_vec3();
    Inst { m: [[x.x, y.x, z.x, o.x], [x.y, y.y, z.y, o.y], [x.z, y.z, z.z, o.z]], tint: [tint[0], tint[1], tint[2], 0.0], ext: [0.0; 4] }
}

/// A pair of lamps shining ahead, `ahead` m forward of the origin, `h` up.
fn lamps(lights: &mut Vec<crate::airfield::Light>, rel: DVec3, fwd: DVec3, up: DVec3, h: f64, ahead: f64) {
    if lights.len() + 2 > crate::render::MAX_DYN_LIGHTS - 1100 {
        return;
    }
    let right = fwd.cross(up);
    let aim = (fwd - up * 0.25).normalize().as_vec3();
    for s in [-0.7, 0.7] {
        let p = rel + fwd * ahead + up * h + right * s;
        lights.push(crate::airfield::Light { pos: p.as_vec3().into(), inten: 70.0, dir: aim.into(), spread: -0.45, col: [255, 240, 215, 0], fx: [0, 0, 0, 0] });
    }
}

/// A field's strip as a machine works it.
fn new_slot(f: &Field, strip: u8, p: Pick, hour: f32, ground: &dyn Fn(f64, f64) -> Option<f64>) -> Slot {
    let r = rate(p.work, f.cereal);
    let mid0 = geo::lla_to_pos(f.lat, f.lon, 0.0);
    let (e, n, up) = geo::enu(mid0);
    let (ca, sa) = (f.axis.cos() as f64, f.axis.sin() as f64);
    let ax = e * ca + n * sa;
    let ac = up.cross(ax);
    let w = f.half_wid / p.n as f32;
    let v_off = -f.half_wid + (strip as f32 + 0.5) * 2.0 * w;
    let mut mid = mid0 + ac * v_off as f64;
    let (la, lo, _) = geo::pos_to_lla(mid);
    if let Some(h) = ground(la, lo) {
        mid = geo::lla_to_pos(la, lo, h);
    }
    // The passes: where each crosses the polygon, a few metres in from its edge.
    let count = ((2.0 * w / r.pass).ceil() as usize).max(1);
    let mut passes = Vec::with_capacity(count);
    let mut total = 0.0;
    for i in 0..count {
        let v = v_off - w + (i as f32 + 0.5) * r.pass;
        let (mut lo_u, mut hi_u) = (f32::MAX, f32::MIN);
        for k in 0..f.ring.len() {
            let (a, b) = (f.ring[k], f.ring[(k + 1) % f.ring.len()]);
            if (a.y - v) * (b.y - v) <= 0.0 && (a.y - b.y).abs() > 1e-4 {
                let u = a.x + (b.x - a.x) * (v - a.y) / (b.y - a.y);
                lo_u = lo_u.min(u);
                hi_u = hi_u.max(u);
            }
        }
        let (a, b) = if lo_u < hi_u { ((lo_u + 4.0).max(-f.half_len), (hi_u - 4.0).min(f.half_len)) } else { (0.0, 0.0) };
        let (a, b) = if a < b { (a, b) } else { (0.0, 0.0) };
        total += b - a;
        passes.push((a, b));
    }
    let turn_m = r.turn * r.speed;
    total += turn_m * (count as f32 - 1.0);
    let target = ((hour - p.start) / p.hours).clamp(0.0, 1.0);
    let mut s = Slot {
        field: f.id,
        strip,
        work: p.work,
        cereal: f.cereal,
        key: f.key,
        mid,
        ax,
        ac,
        half_len: f.half_len,
        half_wid: w,
        pass: r.pass,
        passes,
        total: total.max(1.0),
        speed: r.speed,
        turn_m,
        start: p.start,
        hours: p.hours,
        prog: target,
        working: false,
        rain: false,
        pose: Pose::default(),
        t: (f.id % 420) as f64 + strip as f64 * 140.0,
        colour: (f.id >> 7) as usize % COLOURS.len(),
        keep: true,
    };
    s.pose = s.pose_at(s.prog);
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `cargo test --release harvest_keys -- --ignored --nocapture`: the
    /// fields of a tile near Chartres (from the cache) against the tile
    /// mask's seed and direction where they are.
    #[test]
    #[ignore]
    fn harvest_keys() {
        let cache = dirs::cache_dir().unwrap().join("fablegame");
        let src = Sources::new(crate::fetch::Fetcher::new(cache, true), String::new());
        let mut fields = Vec::new();
        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (-1, 0), (0, -1)] {
            let c = TileId::at(48.40f64.to_radians(), 1.58f64.to_radians(), Z);
            fields.extend(read_tile(&src, TileId::new(Z, (c.x as i64 + dx) as u32, (c.y as i64 + dy) as u32)));
        }
        println!("{} fields", fields.len());
        let (mut ok, mut seed_bad, mut dir_bad, mut other) = (0, 0, 0, 0);
        for f in fields.iter().take(60) {
            for z in [14u8] {
                let t = TileId::at(f.lat, f.lon, z);
                let Ok(vt) = src.vector(t) else { continue };
                let mask = crate::sources::ground_mask(&vt, 0.0, 0.0, 1.0, t.width_m());
                let m = &mask;
                let (u, v) = t.frac(f.lat, f.lon);
                let n = crate::sources::MASK;
                let (px, py) = (((u * n as f64) as usize).min(n - 1), ((v * n as f64) as usize).min(n - 1));
                let i = (py * n + px) * 4;
                let (b8, a8) = (m[i + 2] as u32, m[i + 3] as u32);
                if b8 & 15 != LC_FARM as u32 {
                    other += 1;
                } else if b8 >> 4 != f.key >> 8 {
                    seed_bad += 1;
                    println!("z{z}: seed {} want {}", b8 >> 4, f.key >> 8);
                    continue;
                } else if (a8 as i32 - (f.key & 255) as i32).abs() > 1 {
                    dir_bad += 1;
                } else {
                    ok += 1;
                    println!("z{z}: ok");
                }
            }
        }
        println!("ok {ok}, seed differs {seed_bad}, direction differs {dir_bad}, not farmland {other}");
    }

    #[test]
    fn a_field_is_harvested_on_one_day_in_late_summer_and_ploughed_after() {
        // A cereal at 45 degrees: the harvest's day comes once, between late July and August.
        for seed in 0..16u8 {
            let jf = lateness(seed);
            let (eh, ep) = events(jf, true);
            let days: Vec<f32> = (0..365).map(|d| d as f32 + 0.3).filter(|x| due_today(*x, eh, jf, 0.0)).collect();
            assert_eq!(days.len(), 1, "seed {seed}: {days:?}");
            assert!((185.0..235.0).contains(&days[0]), "seed {seed}: {days:?}");
            let pl: Vec<f32> = (0..365).map(|d| d as f32 + 0.3).filter(|x| due_today(*x, ep, jf, 0.0)).collect();
            assert!(pl.len() == 1 && pl[0] > days[0], "seed {seed}: {pl:?}");
            let h = field_hour(jf);
            assert!((10.0..=18.0).contains(&h));
        }
        // Maize: from late September.
        let (eh, _) = events(lateness(5), false);
        assert!(eh > 265.0);
    }

    #[test]
    fn a_strip_is_worked_pass_by_pass_back_and_forth() {
        let f = Field { id: 1, lat: 0.85, lon: 0.03, axis: 0.3, half_len: 300.0, half_wid: 100.0, area: 240_000.0, seed: 3, key: 3 << 8, cereal: true, ring: vec![Vec2::new(-300.0, -100.0), Vec2::new(300.0, -100.0), Vec2::new(300.0, 100.0), Vec2::new(-300.0, 100.0)] };
        let p = Pick { fi: 0, work: Work::Harvest, n: 1, start: 10.0, hours: 5.0, dist: 0.0 };
        let s = new_slot(&f, 0, p, 10.0, &|_, _| Some(100.0));
        assert_eq!(s.passes.len(), 27);
        assert!((s.passes[0].0 + 296.0).abs() < 0.1 && (s.passes[0].1 - 296.0).abs() < 0.1);
        let a = s.pose_at(0.0);
        assert!(a.done == 0.0 && a.dir > 0.0 && (a.edge + 296.0).abs() < 0.1);
        let b = s.pose_at(0.5);
        assert!(b.done > 10.0 && b.done < 16.0, "{}", b.done);
        let c = s.pose_at(1.0);
        assert!(c.done >= 27.0);
        // The second pass comes back the other way.
        let l0 = s.passes[0].1 - s.passes[0].0;
        let d = s.pose_at((l0 + s.turn_m + 10.0) / s.total);
        assert!(d.done == 1.0 && d.dir < 0.0 && (d.edge - 286.0).abs() < 0.5, "{} {} {}", d.done, d.dir, d.edge);
    }
}
