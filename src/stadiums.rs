//! Floodlit stadiums and pitches on match and training evenings.
//!
//! Where: the zoom-14 vector tiles' `landuse` polygons of class `stadium`
//! and `pitch` (OSM leisure=stadium, leisure=pitch; data © OpenStreetMap
//! contributors, ODbL), with the sport from the `poi` points on them
//! (class `pitch`, subclass the sport tag). A stadium of 1.5 ha or more is
//! lit round its largest pitch; a pitch of 0.4 ha or more for a sport
//! played under floodlights (football, rugby, American, Australian and
//! Gaelic football, hockey, baseball, cricket, lacrosse) is lit on its own.
//! Read on a thread of their own, a tile at a time, round the camera.
//!
//! When: which evenings is made up, but follows the week (calendar.rs): a
//! stadium has a match on a good share of Saturdays, fewer Fridays and
//! Sundays, some midweek evenings, few between seasons (June and July in
//! the north, December and January in the south); a club's pitches are lit
//! for training most weekday evenings. Seeded by the venue and the date, so
//! the same evening is the same everywhere it is flown. The lights are on
//! from dusk (not before 17:00) until the match or the training is over
//! (21:30 to 22:45, by the venue).
//!
//! How: generic masts (airmodels.rs's floodlight mast, scaled): four tall
//! ones at a stadium's corners, six shorter ones along a club pitch's
//! sides; their heads as bright sprites in the lights pass, seen far off;
//! and the nearest venues' masts light the ground (common.wgsl
//! `flood_light`, the slots the apron floodlights use), a bright pool over
//! the pitch. Not modelled: floodlights on stadium roofs, the stands, light
//! spilling up into haze.

use crate::geo::{self, TileId};
use crate::graphics::Level;
use crate::render::Inst;
use crate::sources::Sources;
use glam::{DVec3, Vec3};
use std::collections::HashMap;
use std::sync::{mpsc, Arc};

const Z: u8 = 14;

/// What the setting allows: how far round the camera the venues are read
/// and their lights seen (m).
pub fn reach(level: Level) -> f64 {
    match level {
        Level::Off => 0.0,
        Level::Low => 5_000.0,
        Level::Medium => 8_000.0,
        Level::High | Level::Ultra => 12_000.0,
    }
}
/// Masts drawn this near; the ground lit this near.
const MAST_FAR: f64 = 3_000.0;
const POOL_FAR: f64 = 6_000.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Venue {
    /// a steady id (from where it is)
    pub id: u64,
    /// middle of the pitch (radians)
    pub lat: f64,
    pub lon: f64,
    /// half the pitch's length and width (m), its long axis (radians from east toward north)
    pub half_len: f32,
    pub half_wid: f32,
    pub axis: f32,
    pub stadium: bool,
}

/// Sports played under floodlights.
const LIT_SPORTS: &[&str] = &["soccer", "rugby_union", "rugby_league", "rugby", "american_football", "australian_football", "gaelic_games", "field_hockey", "hockey", "baseball", "cricket", "lacrosse", "multi", "football", "canadian_football"];

fn hash(a: u64) -> u64 {
    let mut h = a.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    h ^= h >> 31;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^ (h >> 29)
}
fn unit(h: u64) -> f64 {
    (h >> 11) as f64 / (1u64 << 53) as f64
}

/// A polygon's box along its longest side: middle (tile units), half
/// length and half width (m), the axis (radians from east toward north),
/// and its area (m²).
fn boxed(ring: &[[f32; 2]], unit_m: f32) -> Option<([f32; 2], f32, f32, f32, f32)> {
    if ring.len() < 3 {
        return None;
    }
    let area = crate::mvt::signed_area(ring).abs() * unit_m * unit_m;
    let (mut best, mut ax) = (0f32, [1f32, 0.0]);
    for i in 0..ring.len() {
        let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
        let d = [b[0] - a[0], b[1] - a[1]];
        let l = d[0] * d[0] + d[1] * d[1];
        if l > best {
            best = l;
            let n = l.sqrt();
            ax = [d[0] / n, d[1] / n];
        }
    }
    let pe = [-ax[1], ax[0]];
    let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
    for p in ring {
        let (u, v) = (p[0] * ax[0] + p[1] * ax[1], p[0] * pe[0] + p[1] * pe[1]);
        lo = [lo[0].min(u), lo[1].min(v)];
        hi = [hi[0].max(u), hi[1].max(v)];
    }
    let (cu, cv) = ((lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5);
    let mid = [cu * ax[0] + cv * pe[0], cu * ax[1] + cv * pe[1]];
    // (Tile y runs south: north is -y.)
    let axis = (-ax[1]).atan2(ax[0]);
    Some((mid, (hi[0] - lo[0]) * 0.5 * unit_m, (hi[1] - lo[1]) * 0.5 * unit_m, axis, area))
}

/// The venues of one tile: those whose middle is in it (a polygon across
/// the edge is in both tiles' buffers).
fn read_tile(src: &Sources, id: TileId) -> Vec<Venue> {
    let Ok(mut layers) = src.vector_layers(id, &["landuse", "poi"]) else { return Vec::new() };
    let Some(lu) = layers.remove("landuse") else { return Vec::new() };
    let ext = lu.extent;
    let unit_m = (id.width_m() / ext as f64) as f32;
    let mut sports: Vec<[f32; 2]> = Vec::new();
    if let Some(poi) = layers.remove("poi") {
        let k = ext / poi.extent;
        for f in poi.features {
            let class = f.props.get("class").and_then(|v| v.str()).unwrap_or("");
            let sub = f.props.get("subclass").and_then(|v| v.str()).unwrap_or("");
            if f.kind == 1 && class == "pitch" && LIT_SPORTS.iter().any(|s| sub.split(';').any(|x| x == *s)) {
                for r in &f.rings {
                    for p in r {
                        sports.push([p[0] * k, p[1] * k]);
                    }
                }
            }
        }
    }
    let mut pitches = Vec::new();
    let mut stadiums = Vec::new();
    for f in &lu.features {
        if f.kind != 3 || f.rings.is_empty() {
            continue;
        }
        match f.props.get("class").and_then(|v| v.str()).unwrap_or("") {
            "pitch" => pitches.push(&f.rings[0]),
            "stadium" => stadiums.push(&f.rings[0]),
            _ => {}
        }
    }
    let inside = |p: [f32; 2]| (0.0..ext).contains(&p[0]) && (0.0..ext).contains(&p[1]);
    let venue = |mid: [f32; 2], hl: f32, hw: f32, axis: f32, stadium: bool| {
        let (lat, lon) = id.lat_lon((mid[0] / ext) as f64, (mid[1] / ext) as f64);
        let key = ((lat.to_degrees() * 2e4).round() as i64 as u64) << 32 ^ ((lon.to_degrees() * 2e4).round() as i64 as u64 & 0xFFFF_FFFF);
        Venue { id: hash(key), lat, lon, half_len: hl, half_wid: hw, axis, stadium }
    };
    let mut out = Vec::new();
    let mut used = vec![false; pitches.len()];
    for st in &stadiums {
        let Some((mid, hl, hw, axis, area)) = boxed(st, unit_m) else { continue };
        if area < 15_000.0 || !inside(mid) {
            continue;
        }
        // Its pitch: the biggest within it; else one of football's size in the middle.
        let mut best: Option<(usize, ([f32; 2], f32, f32, f32, f32))> = None;
        for (i, p) in pitches.iter().enumerate() {
            if let Some(b) = boxed(p, unit_m) {
                if crate::buildings::point_in_ring(b.0, st) && best.as_ref().is_none_or(|x| b.4 > x.1 .4) {
                    best = Some((i, b));
                }
            }
        }
        let v = match best {
            Some((i, b)) => {
                used[i] = true;
                venue(b.0, b.1.max(30.0), b.2.max(20.0), b.3, true)
            }
            None => venue(mid, hl.min(52.5), hw.min(34.0), axis, true),
        };
        out.push(v);
    }
    for (i, p) in pitches.iter().enumerate() {
        if used[i] {
            continue;
        }
        let Some((mid, hl, hw, axis, area)) = boxed(p, unit_m) else { continue };
        if area < 4_000.0 || hw < 15.0 || !inside(mid) || !sports.iter().any(|s| crate::buildings::point_in_ring(*s, p)) {
            continue;
        }
        out.push(venue(mid, hl, hw, axis, false));
    }
    out
}

struct Ask {
    tiles: Vec<TileId>,
}

struct Loader {
    ask: mpsc::Sender<Ask>,
    got: mpsc::Receiver<Vec<Venue>>,
}

impl Loader {
    fn start(src: Arc<Sources>) -> Self {
        let (ask, rx) = mpsc::channel::<Ask>();
        let (tx, got) = mpsc::channel();
        std::thread::Builder::new()
            .name("stadiums".into())
            .spawn(move || {
                let mut cache: HashMap<TileId, Arc<Vec<Venue>>> = HashMap::new();
                while let Ok(first) = rx.recv() {
                    // Only the latest request matters.
                    let a = rx.try_iter().last().unwrap_or(first);
                    let mut all = Vec::new();
                    for id in &a.tiles {
                        let v = cache.entry(*id).or_insert_with(|| Arc::new(read_tile(&src, *id))).clone();
                        all.extend(v.iter().copied());
                    }
                    cache.retain(|id, _| a.tiles.contains(id));
                    if tx.send(all).is_err() {
                        break;
                    }
                }
            })
            .expect("stadiums thread");
        Self { ask, got }
    }
}

/// One mast: its foot (planet frame), the way its head faces (toward the
/// pitch, level), its height.
#[derive(Clone, Copy)]
struct Mast {
    foot: DVec3,
    face: DVec3,
    h: f64,
}

struct Near {
    v: Venue,
    /// the masts, once the ground under them is known
    masts: Vec<Mast>,
    /// the pitch's middle on the ground
    mid: Option<DVec3>,
    /// lit tonight (0..1: as the lamps come up)
    on: f32,
}

#[derive(Default)]
pub struct Stadiums {
    loader: Option<Loader>,
    near: Vec<Near>,
    /// where the camera was when the tiles were last asked for, and how far
    at: Option<(DVec3, f64)>,
    since: f64,
    /// venues near, lit, masts and lights drawn last frame
    pub drawn: (usize, usize, usize),
    /// every venue lit once it is dark (--detail-view 1)
    force: bool,
}

/// Whether a venue is lit at `local` (hours) on a day (since 1970-01-01, its
/// day of the week `wd` and the day of the farming year `season_day`, the
/// north's calendar): made up, after the week's fixtures and training.
pub fn lit_tonight(v: &Venue, day: i64, wd: u32, season_day: f64, local: f64) -> bool {
    let h = hash(v.id ^ (day as u64).wrapping_mul(0x2545_F491_4F6C_DD1D));
    // Between seasons (June and July in the north's calendar), few.
    let off = if (155.0..215.0).contains(&season_day) { 0.3 } else { 1.0 };
    let p = if v.stadium {
        [0.1, 0.22, 0.28, 0.12, 0.35, 0.5, 0.3][wd as usize % 7]
    } else {
        [0.5, 0.55, 0.5, 0.55, 0.3, 0.2, 0.1][wd as usize % 7]
    } * off;
    if unit(h) >= p {
        return false;
    }
    // Until the end of the match (or the training): 21:30 to 22:45.
    let end = 21.5 + 1.25 * unit(hash(h ^ 7));
    (17.0..end).contains(&local)
}

impl Stadiums {
    pub fn with_force(force: bool) -> Self {
        Self { force, ..Default::default() }
    }

    /// Asks for the tiles round the camera when it has moved a good way, takes
    /// what the thread has read, stands the masts on the ground (`ground(lat,
    /// lon)` radians: height) and decides which venues are lit (`dark`: the sun
    /// low enough at the camera; the date and hour: `doy`, `utc`).
    #[allow(clippy::too_many_arguments)]
    pub fn step(&mut self, dt: f64, cam: DVec3, level: Level, src: &Arc<Sources>, dark: bool, doy: f64, utc: f64, ground: &dyn Fn(f64, f64) -> Option<f64>) {
        let reach = reach(level);
        if reach <= 0.0 {
            self.near.clear();
            self.at = None;
            return;
        }
        if self.at.is_none_or(|(p, r)| p.distance(cam) > 1500.0 || r != reach) {
            let (lat, lon, _) = geo::pos_to_lla(cam);
            let c = TileId::at(lat, lon, Z);
            let w = c.width_m();
            let k = (reach / w).ceil() as i64 + 1;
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
                    if (geo::lla_to_pos(la, lo, 0.0) - cam).length() < reach + 0.75 * w {
                        tiles.push(id);
                    }
                }
            }
            self.loader.get_or_insert_with(|| Loader::start(src.clone())).ask.send(Ask { tiles }).ok();
            self.at = Some((cam, reach));
        }
        if let Some(l) = &self.loader {
            if let Some(vs) = l.got.try_iter().last() {
                let mut old: HashMap<u64, Near> = self.near.drain(..).map(|n| (n.v.id, n)).collect();
                self.near = vs.into_iter().map(|v| old.remove(&v.id).unwrap_or(Near { v, masts: Vec::new(), mid: None, on: 0.0 })).collect();
                self.since = 1e9;
            }
        }
        self.since += dt;
        let look = self.since > 2.0;
        if look {
            self.since = 0.0;
        }
        let (lat, lon, _) = geo::pos_to_lla(cam);
        let (day, local) = crate::calendar::local_day(doy, utc, lon.to_degrees());
        let wd = crate::calendar::weekday_of(day);
        let season_day = if lat < 0.0 { (doy + 182.5).rem_euclid(365.0) } else { doy };
        for n in self.near.iter_mut() {
            let p0 = geo::lla_to_pos(n.v.lat, n.v.lon, 0.0);
            let d0 = p0.distance(cam);
            // (Again as the terrain sharpens, but only near: far off only their lamps are seen.)
            if look && d0 < reach * 1.1 && (n.masts.is_empty() || d0 < POOL_FAR * 1.2) {
                if let Some(h) = ground(n.v.lat, n.v.lon) {
                    n.mid = Some(geo::lla_to_pos(n.v.lat, n.v.lon, h));
                    n.masts = masts(&n.v, ground);
                }
            }
            let want = dark && (self.force || lit_tonight(&n.v, day, wd, season_day, local));
            // (Metal halide lamps take a few minutes to come up; out at once.)
            n.on = if want { (n.on + dt as f32 / 90.0).min(1.0) } else { 0.0 };
        }
    }

    pub fn census(&self) -> (usize, usize) {
        (self.near.len(), self.near.iter().filter(|n| n.on > 0.0).count())
    }

    /// The nearest venue's pitch (for --detail-view), and its half length.
    pub fn view_target(&self, from: DVec3, lit_only: bool) -> Option<(DVec3, f32)> {
        self.near.iter().filter(|n| !lit_only || n.on > 0.0).filter_map(|n| n.mid.map(|m| (m, n.v.half_len))).min_by(|a, b| a.0.distance(from).total_cmp(&b.0.distance(from)))
    }

    /// The masts in view, the lamps on them, and the floodlights that light the
    /// ground near the camera (for Globals `flood`, world.rs `flood_globals`:
    /// distance, lamp relative to the camera, beam direction, intensity, cosine of the beam's half-angle).
    #[allow(clippy::type_complexity)]
    pub fn instances(&mut self, cam: DVec3, level: Level, visible: &dyn Fn(DVec3, f64) -> bool, out: &mut Vec<(u32, Inst)>, lights: &mut Vec<crate::airfield::Light>, floods: &mut Vec<(f64, DVec3, Vec3, f32, f32)>) {
        let reach = reach(level);
        let mut drawn = (self.near.len(), 0, 0);
        for n in &self.near {
            let Some(mid) = n.mid else { continue };
            let dm = (mid - cam).length();
            if dm > reach || n.masts.is_empty() {
                continue;
            }
            if n.on > 0.0 {
                drawn.1 += 1;
            }
            let near = dm < MAST_FAR && visible(mid - cam, (n.v.half_len + 30.0) as f64);
            for m in &n.masts {
                let up = m.foot.normalize();
                let head = m.foot + up * m.h;
                // The beam: from the head down to the pitch, a little short of its middle.
                let aim = (mid + (m.foot - mid) * 0.25 - head).normalize();
                if near {
                    let right = m.face.cross(up);
                    let sx = if n.v.stadium { 1.6 } else { 1.0 };
                    let sy = m.h / 22.0;
                    let (x, y, z) = ((right * sx).as_vec3(), (up * sy).as_vec3(), (-m.face).as_vec3());
                    let o = (m.foot - cam).as_vec3();
                    out.push((crate::airmodels::M_MAST, Inst { m: [[x.x, y.x, z.x, o.x], [x.y, y.y, z.y, o.y], [x.z, y.z, z.z, o.z]], tint: [1.0, 1.0, 1.0, 0.0], ext: [0.0; 4] }));
                    drawn.2 += 1;
                }
                if n.on <= 0.0 {
                    continue;
                }
                // The lamps on the head, as sprites: seen from the front and the sides.
                let right = m.face.cross(up);
                let k = if n.v.stadium { 4 } else { 2 };
                let w = if n.v.stadium { 1.3 } else { 0.8 };
                let inten = if n.v.stadium { 700.0 } else { 220.0 } * n.on;
                if lights.len() + k + 4 < crate::render::MAX_DYN_LIGHTS {
                    for i in 0..k {
                        let s = (i as f64 + 0.5) / k as f64 * 2.0 - 1.0;
                        let p = head - cam + right * (s * w * if n.v.stadium { 1.6 } else { 1.0 });
                        lights.push(crate::airfield::Light { pos: p.as_vec3().into(), inten, dir: aim.as_vec3().into(), spread: -0.55, col: [255, 246, 228, 0], fx: [0, 0, 255, 0] });
                    }
                }
                if dm < POOL_FAR {
                    // Globals units, as the apron floodlights (1e5 cd: 191):
                    // a stadium mast's bank some 3e6 cd, a club's 4e5.
                    let i = if n.v.stadium { 5700.0 } else { 760.0 } * n.on * ((POOL_FAR - dm) / 800.0).clamp(0.0, 1.0) as f32;
                    floods.push((dm, head - cam, aim.as_vec3(), i, if n.v.stadium { 0.8 } else { 0.72 }));
                }
            }
        }
        self.drawn = drawn;
    }
}

/// A venue's masts: four tall ones off a stadium's corners, six along a
/// club pitch's sides, each facing the pitch (sizes made up, typical).
fn masts(v: &Venue, ground: &dyn Fn(f64, f64) -> Option<f64>) -> Vec<Mast> {
    let mid = geo::lla_to_pos(v.lat, v.lon, 0.0);
    let (e, n, _) = geo::enu(mid);
    let ax = e * (v.axis as f64).cos() + n * (v.axis as f64).sin();
    let pe = -e * (v.axis as f64).sin() + n * (v.axis as f64).cos();
    let (hl, hw) = (v.half_len as f64, v.half_wid as f64);
    let spots: Vec<(f64, f64, f64)> = if v.stadium {
        [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].iter().map(|(a, b)| (a * (hl + 14.0), b * (hw + 18.0), 42.0)).collect()
    } else {
        let mut s = Vec::new();
        for a in [-0.72, 0.0, 0.72] {
            for b in [-1.0, 1.0] {
                s.push((a * hl, b * (hw + 5.0), 18.0));
            }
        }
        s
    };
    let mut out = Vec::with_capacity(spots.len());
    for (a, b, h) in spots {
        let p = mid + ax * a + pe * b;
        let (la, lo, _) = geo::pos_to_lla(p);
        let Some(g) = ground(la, lo) else { continue };
        let foot = geo::lla_to_pos(la, lo, g);
        let up = foot.normalize();
        let to = mid - p;
        let face = (to - up * to.dot(up)).normalize_or(ax);
        out.push(Mast { foot, face, h });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pitch_box_follows_its_long_side() {
        // A 100 x 60 m pitch, turned 30 degrees, in a tile of 1 m units.
        let (c, s) = (30f32.to_radians().cos(), 30f32.to_radians().sin());
        let p = |u: f32, v: f32| [500.0 + u * c - v * s, 500.0 - (u * s + v * c)];
        let ring = vec![p(-50.0, -30.0), p(50.0, -30.0), p(50.0, 30.0), p(-50.0, 30.0)];
        let (mid, hl, hw, axis, area) = boxed(&ring, 1.0).unwrap();
        assert!((mid[0] - 500.0).abs() < 0.1 && (mid[1] - 500.0).abs() < 0.1, "{mid:?}");
        assert!((hl - 50.0).abs() < 0.1 && (hw - 30.0).abs() < 0.1 && (area - 6000.0).abs() < 1.0);
        let a = axis.to_degrees().rem_euclid(180.0);
        assert!((a - 30.0).abs() < 0.5, "{a}");
    }

    #[test]
    fn stadiums_are_lit_on_more_saturdays_than_mondays_and_only_in_the_evening() {
        let v = |i: u64| Venue { id: hash(i), lat: 0.0, lon: 0.0, half_len: 52.0, half_wid: 34.0, axis: 0.0, stadium: true };
        let count = |wd: u32| (0..2000u64).filter(|i| lit_tonight(&v(*i), 20_000, wd, 300.0, 20.0)).count();
        assert!(count(5) > 2 * count(0), "{} {}", count(5), count(0));
        assert!((0..200u64).all(|i| !lit_tonight(&v(i), 20_000, 5, 300.0, 14.0)));
        assert!((0..200u64).all(|i| !lit_tonight(&v(i), 20_000, 5, 300.0, 23.5)));
    }
}
