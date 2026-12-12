//! Boats and ships on the water below: ferries on the real routes, ships on
//! passage and at anchor, sailing yachts and motor boats out of the
//! harbours and on the lakes, with their wakes (boatwake.rs) and their
//! navigation lights at night.
//!
//! Where they go (region.rs): the ferries follow the OpenStreetMap ferry
//! routes of the vector tiles, on a timetable made from the route and the
//! clock (a departure from the route's first end every so often, through the
//! day from 06:00 to 22:00 local solar time, and the boats coming the other
//! way), so the same hour always looks the same. Ships go round loops laid
//! over open water, each loop's ship (or none) chosen by the date, also
//! where they are by the clock alone; others lie at anchor off the coastal
//! cities, head to the wind. The tiles carry no shipping lanes or
//! anchorages: those are made up, from where there is room for them.
//!
//! Small craft are sailed rather than timetabled: each stretch of water with
//! room on it, and each harbour, has its boats for the day (from its seed and
//! the date), more in summer, by day and in fair weather (sailing yachts in a
//! sailing breeze, motor boats in lighter air, nobody in rain or a gale);
//! they cruise to and fro, keep off the land (the vector tiles' water, then
//! the terrain's own where it is loaded), give way to each other and to the
//! ships, and the yachts beat to windward in tacks, their sails trimmed to
//! the wind and heeling to it. Harbours' berths along their piers hold boats
//! moored bow-to.
//!
//! Every boat rides the ocean's long waves (World::terrain_ground: the
//! water's height there), pitching and rolling with them as its length and
//! beam allow.
//!
//! Levels of detail: the full model near (ships within 2.5 km, small craft
//! within 600 m), a light one beyond (a dozen hull stations, no fittings),
//! nothing past the setting's reach (`caps`); the wake goes on being drawn
//! wherever the wake field reaches. Far boats' water heights are looked up a
//! few times a second only. Hull colours and funnel colours are generic
//! (fictional companies); no names are drawn.

pub(crate) mod models;
pub mod region;

use crate::boatwake::WakeField;
use crate::geo;
use crate::graphics::Level;
use crate::render::{Inst, MeshVertex};
use crate::sources::Sources;
use glam::{DVec2, DVec3, Mat4};
use region::{from_m, hash, to_m, Region, Rng};
use std::collections::HashMap;
use std::sync::Arc;


/// The first mesh id of the boats among the instanced solids (game/setup.rs `solids`).
pub const BASE: u32 = crate::power::BASE + crate::power::PIECES.len() as u32;
/// Meshes: eleven near (models.rs `build`), then their far versions.
pub const N_MESHES: u32 = 22;
const FAR: u32 = 11;
const M_PONTOON: u32 = 10;
const M_MAIN: u32 = 6;
const M_JIB: u32 = 7;

pub fn models() -> Vec<(Vec<MeshVertex>, Vec<u32>)> {
    models::build()
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Container,
    Tanker,
    Bulker,
    Ropax,
    Ferry,
    Sloop,
    Cruiser,
    Runabout,
}

/// A type's size and its wake.
struct Spec {
    model: u32,
    len: f64,
    beam: f64,
    /// stern trail: foam, aerated water; Kelvin waves' steepness, bow-wave foam
    foam: f64,
    aer: f64,
    steep: f64,
    bow: f64,
    /// the masthead light's height
    mast: f64,
    /// the full model within this (m)
    near: f64,
}

impl Kind {
    fn spec(self) -> Spec {
        match self {
            Kind::Container => Spec { model: 0, len: 200.0, beam: 32.2, foam: 0.85, aer: 1.0, steep: 0.09, bow: 0.5, mast: 32.0, near: 2500.0 },
            Kind::Tanker => Spec { model: 1, len: 183.0, beam: 32.2, foam: 0.8, aer: 1.0, steep: 0.09, bow: 0.45, mast: 29.0, near: 2500.0 },
            Kind::Bulker => Spec { model: 2, len: 190.0, beam: 32.2, foam: 0.8, aer: 1.0, steep: 0.09, bow: 0.45, mast: 29.0, near: 2500.0 },
            Kind::Ropax => Spec { model: 3, len: 175.0, beam: 28.0, foam: 1.0, aer: 1.0, steep: 0.1, bow: 0.6, mast: 40.0, near: 2500.0 },
            Kind::Ferry => Spec { model: 4, len: 60.0, beam: 15.0, foam: 0.9, aer: 0.9, steep: 0.11, bow: 0.5, mast: 14.0, near: 1500.0 },
            Kind::Sloop => Spec { model: 5, len: 11.0, beam: 3.7, foam: 0.25, aer: 0.35, steep: 0.06, bow: 0.15, mast: 15.5, near: 600.0 },
            Kind::Cruiser => Spec { model: 8, len: 10.0, beam: 3.4, foam: 0.95, aer: 0.75, steep: 0.18, bow: 0.7, mast: 3.6, near: 600.0 },
            Kind::Runabout => Spec { model: 9, len: 6.0, beam: 2.3, foam: 0.9, aer: 0.6, steep: 0.16, bow: 0.6, mast: 2.0, near: 500.0 },
        }
    }
    fn small(self) -> bool {
        matches!(self, Kind::Sloop | Kind::Cruiser | Kind::Runabout)
    }
}

/// By setting: the most boats drawn, and how far out small craft, ships and
/// moored boats are drawn (m).
pub fn caps(level: Level) -> (usize, f64, f64, f64) {
    match level {
        Level::Off => (0, 0.0, 0.0, 0.0),
        Level::Low => (40, 3000.0, 15_000.0, 1200.0),
        Level::Medium => (100, 5000.0, 25_000.0, 2000.0),
        Level::High | Level::Ultra => (200, 7000.0, 35_000.0, 3000.0),
    }
}

// --------------------------------------------------------------- liveries

/// Hull colours (linear), ships and ferries; small craft.
const SHIP_HULLS: [[f32; 3]; 8] = [[0.015, 0.015, 0.017], [0.015, 0.03, 0.09], [0.16, 0.025, 0.02], [0.03, 0.08, 0.045], [0.22, 0.22, 0.22], [0.1, 0.22, 0.35], [0.015, 0.015, 0.017], [0.3, 0.12, 0.02]];
const FERRY_HULLS: [[f32; 3]; 5] = [[0.015, 0.03, 0.12], [0.2, 0.02, 0.02], [0.02, 0.1, 0.05], [0.6, 0.6, 0.58], [0.02, 0.12, 0.22]];
const YACHT_HULLS: [[f32; 3]; 7] = [[0.62, 0.62, 0.6], [0.62, 0.62, 0.6], [0.62, 0.62, 0.6], [0.6, 0.57, 0.48], [0.015, 0.03, 0.1], [0.18, 0.02, 0.02], [0.02, 0.07, 0.04]];
/// Funnels in made-up companies' colours.
const FUNNELS: [[f32; 3]; 7] = [[0.55, 0.05, 0.02], [0.02, 0.06, 0.25], [0.62, 0.45, 0.03], [0.6, 0.6, 0.58], [0.02, 0.02, 0.02], [0.04, 0.25, 0.12], [0.45, 0.2, 0.02]];

fn livery(kind: Kind, seed: u64) -> ([f32; 3], [f32; 3]) {
    let a = (seed >> 7) as usize;
    let b = (seed >> 19) as usize;
    let hull = match kind {
        Kind::Ropax | Kind::Ferry => FERRY_HULLS[a % FERRY_HULLS.len()],
        k if k.small() => YACHT_HULLS[a % YACHT_HULLS.len()],
        _ => SHIP_HULLS[a % SHIP_HULLS.len()],
    };
    (hull, FUNNELS[b % FUNNELS.len()])
}

// ---------------------------------------------------------------- boats

/// A boat as it is this frame.
#[derive(Clone, Copy, Debug)]
struct Boat {
    kind: Kind,
    /// (lon, lat) degrees, and the heading (unit, east and north)
    ll: DVec2,
    head: DVec2,
    speed: f64,
    /// the same `dt` ago, for the wake
    prev: Option<(DVec2, DVec2)>,
    /// small car ferries are scaled to their route
    scale: f64,
    seed: u64,
    /// the operator's colours (a route's ferries share them)
    livery: u64,
    /// sails: the boom's angle off the centreline (+ to starboard) and the heel (+ to starboard)
    sail: Option<(f64, f64)>,
    /// bow-up trim (rad), planing
    trim: f64,
    anchored: bool,
    moored: bool,
    /// from the camera (m), this frame
    dist: f64,
}

/// A small craft out sailing or motoring (simulated).
#[derive(Clone, Debug)]
struct Small {
    kind: Kind,
    ll: DVec2,
    /// heading, radians from north (clockwise)
    head: f64,
    speed: f64,
    wp: DVec2,
    home: DVec2,
    home_r: f64,
    /// stopped for a while (fishing, swimming), s
    idle: f64,
    /// beating: which tack (+1 starboard), and time to the next
    tack: f64,
    tack_t: f64,
    /// turning away from something, s left and which way
    avoid: (f64, f64),
    boom: f64,
    heel: f64,
    spot: u64,
    seed: u64,
    rng: Rng,
    prev: DVec2,
    prev_head: f64,
    /// the land ahead looked for again in this long (s), and the way found round it
    look_t: f64,
    land: Option<(f64, bool)>,
}

/// A boat in its berth.
#[derive(Clone, Debug)]
struct Moored {
    kind: Kind,
    ll: DVec2,
    head: f64,
    seed: u64,
    /// the terrain's water agrees there is water at the berth
    ok: Option<bool>,
}

/// A water height looked up, and when (game seconds).
#[derive(Clone, Copy)]
struct HCache {
    h: f64,
    at: f64,
    water: bool,
}

/// What the boats need from the world.
pub struct Env<'a> {
    /// the water's (or ground's) height and whether it is water, at (lat, lon) radians
    pub ground: &'a dyn Fn(f64, f64) -> Option<(f64, bool)>,
    /// the wind at 10 m where the camera is: where it blows to (m/s, east and north)
    pub wind: DVec2,
    /// rain 0..1 and storms 0..1 round the camera
    pub rain: f64,
    pub storms: f64,
    /// UTC hours and the day of the year (with its fraction)
    pub utc: f64,
    pub doy: f64,
}

#[derive(Default)]
pub struct Boats {
    loader: Option<region::Loader>,
    region: Option<Box<Region>>,
    asked: Option<(u32, u32)>,
    marinas: Vec<region::Marina>,
    marinas_at: Option<DVec2>,
    small: Vec<Small>,
    /// spots whose boats are out today (seed), and the day
    spawned: Vec<u64>,
    day: Option<u32>,
    moored: Vec<Moored>,
    /// this frame's boats
    list: Vec<Boat>,
    hcache: HashMap<u64, HCache>,
    frame: u64,
    time: f64,
    pub wake: WakeField,
    /// this frame: boats and pieces drawn, nearest boat (m)
    pub drawn: (usize, usize),
    pub nearest: f64,
    wind: DVec2,
    /// scratch lists, kept so the frames allocate nothing
    spots: Vec<(DVec2, f64, f64, u64, bool)>,
    keep: Vec<u64>,
    big: Vec<(DVec2, DVec2, f64, f64)>,
    others: Vec<(DVec2, f64)>,
    /// the moored boats drawn (distance, index), and when to choose them again
    moored_near: Vec<(f64, usize)>,
    moored_t: f64,
    moored_r: f64,
    /// the harbours' pontoons, those near placed (refreshed every second)
    pontoons: Vec<(DVec2, DVec2, f64)>,
    pontoon_near: Vec<(DVec3, DVec3, DVec3, f64, f64)>,
    pontoon_t: f64,
}

/// Seconds since the start of the year (UTC), for the timetables.
fn clock(utc: f64, doy: f64) -> f64 {
    doy.floor() * 86400.0 + utc * 3600.0
}

/// Local solar hour at a longitude (degrees).
fn local_hour(utc: f64, lon: f64) -> f64 {
    (utc + lon / 15.0).rem_euclid(24.0)
}

/// How many small craft are out, 0..1: by daylight, the season and the weather.
fn activity(local: f64, doy: f64, lat: f64, wind: f64, rain: f64, storms: f64) -> f64 {
    // (Polar day and night: up all day, or not at all.)
    let decl = (-23.44f64).to_radians() * (std::f64::consts::TAU * (doy + 10.0) / 365.25).cos();
    let c = ((-0.83f64).to_radians().sin() - lat.to_radians().sin() * decl.sin()) / (lat.to_radians().cos() * decl.cos());
    let half = c.clamp(-1.0, 1.0).acos().to_degrees() / 15.0;
    if half <= 0.0 {
        return 0.0;
    }
    let (rise, set) = (12.0 - half, 12.0 + half);
    let ss = |a: f64, b: f64, x: f64| {
        let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let day = ss(rise + 0.5, rise + 3.0, local) * (1.0 - ss(set - 1.5, set + 0.3, local));
    // Summer (July in the north, January in the south); the tropics all year.
    let peak = if lat >= 0.0 { 196.0 } else { 15.0 };
    let summer = 0.5 + 0.5 * (std::f64::consts::TAU * (doy - peak) / 365.25).cos();
    let season = 0.2 + 0.8 * summer.powf(1.5);
    let season = season + (1.0 - season) * (1.0 - ss(15.0, 30.0, lat.abs()));
    let weather = (1.0 - ss(0.05, 0.4, rain)) * (1.0 - ss(0.1, 0.5, storms)) * (1.0 - ss(10.0, 15.0, wind));
    day * season * weather
}

/// A sailing yacht's speed (m/s) at `twa` (rad off the wind) in `wind` m/s.
fn sail_speed(twa: f64, wind: f64) -> f64 {
    let d = twa.to_degrees().abs();
    let ss = |a: f64, b: f64, x: f64| {
        let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let polar = ss(30.0, 60.0, d) * (0.85 + 0.15 * ss(60.0, 95.0, d)) * (1.0 - 0.18 * ss(130.0, 180.0, d));
    (0.45 * wind).clamp(0.8, 4.2) * polar
}

impl Boats {
    pub fn count(&self) -> usize {
        self.list.len()
    }

    /// The nearest boat of a kind (`Kind` as a number, -1 any moving one, 8 a moored one) to
    /// `p`: where it floats, its heading and length (--boat-view).
    pub fn view_target(&self, kind: i32, p: DVec3) -> Option<(DVec3, DVec3, f64)> {
        const KINDS: [Kind; 8] = [Kind::Container, Kind::Tanker, Kind::Bulker, Kind::Ropax, Kind::Ferry, Kind::Sloop, Kind::Cruiser, Kind::Runabout];
        let pos = |b: &Boat| {
            let h = self.hcache.get(&b.seed).map_or(0.0, |c| c.h);
            geo::lla_to_pos(b.ll.y.to_radians(), b.ll.x.to_radians(), h)
        };
        let b = self.list.iter().filter(|b| match kind {
                -1 => b.speed > 1.0,
                8 => b.moored,
                k => KINDS.get(k as usize) == Some(&b.kind),
            }).min_by(|a, b| {
            // (Under way first: the moored and the anchored only if nothing else.)
            let d = |b: &Boat| pos(b).distance(p) + if b.speed < 0.5 { 1e7 } else { 0.0 };
            d(a).total_cmp(&d(b))
        })?;
        let q = pos(b);
        let (e, n, _) = geo::enu(q);
        Some((q, (e * b.head.x + n * b.head.y).normalize(), b.kind.spec().len * b.scale))
    }

    /// The boats within `within` m of `cam` that gulls may follow (birds.rs):
    /// ferries most, ships and motor boats less, not the yachts, those
    /// moored or at anchor, or anything too fast for a gull to keep up with.
    /// (Those stopped a while, a ferry at its terminal, a motor boat
    /// fishing, are given too: the gulls already with them wait over them.)
    pub fn lures(&self, cam: DVec3, within: f64, out: &mut Vec<crate::birds::Lure>) {
        out.clear();
        for b in &self.list {
            let pull = match b.kind {
                Kind::Ferry | Kind::Ropax => 0.85,
                Kind::Container | Kind::Tanker | Kind::Bulker => 0.3,
                Kind::Cruiser => 0.2,
                Kind::Sloop | Kind::Runabout => 0.0,
            };
            if pull == 0.0 || b.moored || b.anchored || b.speed >= 13.0 || b.dist > within * 1.2 {
                continue;
            }
            let h = self.hcache.get(&b.seed).map_or(0.0, |c| c.h);
            let p = geo::lla_to_pos(b.ll.y.to_radians(), b.ll.x.to_radians(), h);
            if p.distance(cam) > within {
                continue;
            }
            let (e, n, _) = geo::enu(p);
            let fwd = e * b.head.x + n * b.head.y;
            out.push(crate::birds::Lure { id: b.seed, p, v: fwd * b.speed, len: b.kind.spec().len * b.scale, pull });
        }
    }

    /// The harbours (marinas) within `within` m of `cam`, at sea level.
    pub fn harbours(&self, cam: DVec3, within: f64, out: &mut Vec<DVec3>) {
        out.clear();
        for m in &self.marinas {
            let p = geo::lla_to_pos(m.at.y.to_radians(), m.at.x.to_radians(), 0.0);
            if p.distance(cam) < within {
                out.push(p);
            }
        }
    }

    fn ask(&mut self, src: &Arc<Sources>, centre: (u32, u32), ll: DVec2) {
        let loader = self.loader.get_or_insert_with(|| region::Loader::start(src.clone()));
        if self.asked != Some(centre) {
            self.asked = Some(centre);
            loader.ask(region::Ask::Region(centre));
        }
        if self.marinas_at.is_none_or(|p| to_m(p, ll).length() > 1500.0) {
            self.marinas_at = Some(ll);
            loader.ask(region::Ask::Marinas(ll));
        }
        while let Ok(g) = loader.got.try_recv() {
            match g {
                region::Got::Region(r) => self.region = Some(r),
                region::Got::Marinas(m) => {
                    self.moored.clear();
                    self.pontoons = m.iter().flat_map(|x| x.pontoons.iter().copied()).collect();
                    self.pontoon_t = 0.0;
                    self.moored_near.clear();
                    self.moored_t = 0.0;
                    for mar in &m {
                        for b in &mar.berths {
                            let mut rng = Rng(b.seed ^ 0x3c);
                            if rng.next() < 0.15 {
                                continue;
                            }
                            let r = rng.next();
                            let kind = if r < 0.5 { Kind::Sloop } else if r < 0.85 { Kind::Cruiser } else { Kind::Runabout };
                            self.moored.push(Moored { kind, ll: b.at, head: b.heading, seed: b.seed, ok: None });
                        }
                    }
                    self.marinas = m;
                }
            }
        }
    }

    /// Advances the boats. `cam` the camera; `src` for the map data.
    pub fn step(&mut self, dt: f64, cam: DVec3, level: Level, src: &Arc<Sources>, env: &Env) {
        let (max, small_r, ship_r, moored_r) = caps(level);
        self.moored_r = moored_r;
        self.list.clear();
        self.frame += 1;
        self.time += dt;
        self.wind = env.wind;
        if max == 0 {
            self.small.clear();
            self.spawned.clear();
            return;
        }
        let (clat, clon, _) = geo::pos_to_lla(cam);
        let cll = DVec2::new(clon.to_degrees(), clat.to_degrees());
        let ct = geo::TileId::at(clat, clon, region::Z);
        self.ask(src, (ct.x, ct.y), cll);
        let day = env.doy.floor() as u32;
        if self.day != Some(day) {
            self.day = Some(day);
            self.small.clear();
            self.spawned.clear();
        }
        let t = clock(env.utc, env.doy);
        let Some(reg) = self.region.as_deref() else { return };
        // Ferries and ships: where the timetable and the clock put them.
        for r in &reg.routes {
            if r.pts.iter().step_by(4).chain(r.pts.last()).all(|p| to_m(*p, cll).length() > ship_r + r.len.min(5000.0)) {
                continue;
            }
            ferries(r, t, dt, env.utc, &mut self.list);
        }
        for l in &reg.lanes {
            if to_m(l.a, cll).length() > ship_r + l.len + 2000.0 {
                continue;
            }
            if let Some(b) = lane_ship(l, t, dt, day) {
                self.list.push(b);
            }
        }
        let wind = env.wind;
        let from = if wind.length() > 0.3 { -wind.normalize() } else { DVec2::new(0.0, 1.0) };
        for a in &reg.anchors {
            if to_m(a.at, cll).length() > ship_r {
                continue;
            }
            let mut rng = Rng(hash(a.seed ^ day as u64));
            if rng.next() > 0.75 {
                continue;
            }
            let kind = [Kind::Container, Kind::Tanker, Kind::Bulker, Kind::Tanker][(rng.next() * 4.0) as usize % 4];
            // Head to the wind, each a little off it (the current, her chain).
            let off = rng.range(-0.3, 0.3);
            let head = DVec2::new(from.x * off.cos() - from.y * off.sin(), from.x * off.sin() + from.y * off.cos());
            self.list.push(Boat { kind, ll: a.at, head, speed: 0.0, prev: None, scale: 1.0, seed: a.seed, livery: a.seed, sail: None, trim: 0.0, anchored: true, moored: false, dist: 0.0 });
        }
        // Small craft: out from the spots and harbours near the camera.
        let lat = cll.y;
        // (More pleasure craft out at the weekend: calendar.rs; the factor is made up.)
        let weekend = if crate::calendar::is_weekend(crate::calendar::weekday(env.doy, env.utc, cll.x).0) { 1.3 } else { 1.0 };
        let act = (activity(local_hour(env.utc, cll.x), env.doy, lat, wind.length(), env.rain, env.storms) * weekend).min(1.0);
        let mut spots = std::mem::take(&mut self.spots);
        spots.clear();
        for s in &reg.spots {
            spots.push((s.at, s.r, s.weight, s.seed, s.lake));
        }
        for m in &self.marinas {
            spots.push((m.at, 2000.0, 2.5, m.seed, false));
        }
        let base = match level {
            Level::Low => 2.0,
            Level::Medium => 4.0,
            _ => 7.0,
        };
        for &(at, r, w, seed, lake) in &spots {
            let d = to_m(at, cll).length();
            if d > small_r + r + 1500.0 || self.spawned.contains(&seed) {
                continue;
            }
            self.spawned.push(seed);
            let mut rng = Rng(hash(seed ^ (day as u64) << 20));
            let n = (w * base * act + rng.next()).floor() as usize;
            let sailing = (wind.length() > 2.5 && wind.length() < 11.0) as u32 as f64;
            for _ in 0..n {
                if self.small.len() >= max {
                    break;
                }
                // Somewhere on the water near the spot.
                let mut pos = None;
                for _ in 0..12 {
                    let (a, dd) = (rng.range(0.0, std::f64::consts::TAU), r * rng.next().sqrt());
                    let q = from_m(at, DVec2::new(a.cos(), a.sin()) * dd);
                    if reg.open(q, 60.0) {
                        pos = Some(q);
                        break;
                    }
                }
                let Some(p) = pos else { continue };
                let k = rng.next();
                let kind = if k < 0.25 + 0.45 * sailing + if lake { 0.1 } else { 0.0 } { Kind::Sloop } else if k < 0.8 { Kind::Cruiser } else { Kind::Runabout };
                let s = rng.0 | 1;
                let head = rng.range(0.0, std::f64::consts::TAU);
                self.small.push(Small { kind, ll: p, head, speed: 0.0, wp: p, home: at, home_r: r, idle: rng.range(0.0, 60.0), tack: if rng.next() < 0.5 { 1.0 } else { -1.0 }, tack_t: rng.range(30.0, 200.0), avoid: (0.0, 0.0), boom: 0.0, heel: 0.0, spot: seed, seed: s, rng: Rng(s), prev: p, prev_head: head, look_t: 0.0, land: None });
            }
        }
        // Spots left far behind: their boats go home (to be sent out again if met again).
        let mut keep = std::mem::take(&mut self.keep);
        keep.clear();
        keep.extend(spots.iter().filter(|s| to_m(s.0, cll).length() < small_r + s.1 + 4000.0).map(|s| s.3));
        self.small.retain(|b| keep.contains(&b.spot));
        self.spawned.retain(|s| keep.contains(s));
        self.keep = keep;
        self.spots = spots;
        // Sail them (the far ones less often).
        let mut big = std::mem::take(&mut self.big);
        big.clear();
        big.extend(self.list.iter().map(|b| (b.ll, b.head, b.speed, b.kind.spec().len)));
        let mut others = std::mem::take(&mut self.others);
        let n = self.small.len();
        for i in 0..n {
            let d = to_m(self.small[i].ll, cll).length();
            let every = if d < 1500.0 { 1 } else if d < 4000.0 { 2 } else { 4 };
            if (self.frame + i as u64) % every != 0 {
                continue;
            }
            let me = self.small[i].ll;
            others.clear();
            others.extend(self.small.iter().enumerate().filter(|(j, o)| *j != i && (o.ll - me).abs().max_element() < 0.004 && to_m(o.ll, me).length() < 300.0).map(|(_, o)| (o.ll, o.kind.spec().len)));
            let b = &mut self.small[i];
            step_small(b, dt * every as f64, reg, env, wind, &big, &others);
        }
        self.big = big;
        self.others = others;
        for b in &self.small {
            let hd = DVec2::new(b.head.sin(), b.head.cos());
            let ph = DVec2::new(b.prev_head.sin(), b.prev_head.cos());
            let sail = (b.kind == Kind::Sloop).then_some((b.boom, b.heel));
            let trim = if b.kind != Kind::Sloop { 0.07 * smooth(3.0, 9.0, b.speed) - 0.03 * smooth(9.0, 14.0, b.speed) } else { 0.0 };
            self.list.push(Boat { kind: b.kind, ll: b.ll, head: hd, speed: b.speed, prev: Some((b.prev, ph)), scale: 1.0, seed: b.seed, livery: b.seed, sail, trim, anchored: false, moored: false, dist: 0.0 });
        }
        // (Boats beyond their reach are not kept this frame; the nearest within the cap.)
        let (sr, shr) = (small_r, ship_r);
        self.list.retain_mut(|b| {
            b.dist = to_m(b.ll, cll).length();
            b.dist < if b.kind.small() { sr } else { shr }
        });
        if self.list.len() > max {
            self.list.sort_unstable_by(|a, b| a.dist.total_cmp(&b.dist));
            self.list.truncate(max);
        }
        // Moored boats: a cap of their own, the nearest (sorted again now and then).
        self.moored_t -= dt.max(0.02);
        if self.moored_t <= 0.0 {
            self.moored_t = 1.0;
            let mut near = std::mem::take(&mut self.moored_near);
            near.clear();
            near.extend(self.moored.iter().enumerate().filter(|(_, m)| m.ok != Some(false)).map(|(i, m)| (to_m(m.ll, cll).length(), i)).filter(|(d, _)| *d < moored_r));
            near.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
            near.truncate(max);
            self.moored_near = near;
        }
        for &(_, i) in &self.moored_near {
            let m = &self.moored[i];
            self.list.push(Boat { kind: m.kind, ll: m.ll, head: DVec2::new(m.head.sin(), m.head.cos()), speed: 0.0, prev: None, scale: 1.0, seed: m.seed, livery: m.seed, sail: None, trim: 0.0, anchored: false, moored: true, dist: 0.0 });
        }
        // Moored boats whose berth the terrain calls dry are not drawn.
        for m in self.moored.iter_mut().filter(|m| m.ok.is_none()) {
            if to_m(m.ll, cll).length() < moored_r {
                if let Some((_, w)) = (env.ground)(m.ll.y.to_radians(), m.ll.x.to_radians()) {
                    m.ok = Some(w);
                }
            }
        }
    }

    /// Water height under a boat (looked up again less often far away).
    fn height(&mut self, b: &Boat, d: f64, env_ground: &dyn Fn(f64, f64) -> Option<(f64, bool)>) -> Option<(f64, bool)> {
        let key = b.seed;
        let every = if b.moored { 1.0 } else if d < 600.0 { 0.0 } else if d < 2500.0 { 0.25 } else if d < 8000.0 { 1.0 } else { 2.0 };
        if let Some(c) = self.hcache.get(&key) {
            if self.time - c.at < every {
                return Some((c.h, c.water));
            }
        }
        // (Where no terrain is loaded, as offline: the sea at sea level.)
        let (h, w) = match env_ground(b.ll.y.to_radians(), b.ll.x.to_radians()) {
            Some(g) => g,
            None if self.region.as_ref().and_then(|r| r.water(b.ll)) == Some(region::OCEAN) => (0.0, true),
            None => return None,
        };
        self.hcache.insert(key, HCache { h, at: self.time, water: w });
        Some((h, w))
    }

    /// The boats in view as instanced solids, their lights at night, and
    /// their wakes into the wake field (for this frame: `wake.finish` after).
    #[allow(clippy::too_many_arguments)]
    pub fn instances(&mut self, cam: DVec3, dt: f64, night: bool, env: &Env, visible: &dyn Fn(DVec3, f64) -> bool, out: &mut Vec<(u32, Inst)>, lights: &mut Vec<crate::airfield::Light>) {
        // The water drifts as the foam does (ocean.wgsl, 3 % of the wind).
        self.wake.begin(cam, env.wind * 0.03, dt);
        self.drawn = (0, 0);
        self.nearest = f64::INFINITY;
        if self.hcache.len() > 4 * self.list.len() + 64 {
            let t = self.time;
            self.hcache.retain(|_, c| t - c.at < 10.0);
        }
        let list = std::mem::take(&mut self.list);
        let before = out.len();
        for b in &list {
            let sp = b.kind.spec();
            let pos0 = geo::lla_to_pos(b.ll.y.to_radians(), b.ll.x.to_radians(), 0.0);
            let d0 = (pos0 - cam).length();
            // (Moored boats out of view: nothing else to do for them.)
            if b.moored && !visible(pos0 - cam, 0.6 * sp.len.max(sp.mast) + 5.0) {
                continue;
            }
            let Some((h, water)) = self.height(b, d0, env.ground) else { continue };
            // (A ship planned on the coarse water that the terrain puts on land: not drawn.)
            if !water && !b.moored && !matches!(b.kind, Kind::Ferry | Kind::Ropax) && !b.kind.small() {
                continue;
            }
            let h = if water { h } else { h.max(0.0) };
            let pos = pos0 * ((geo::R + h) / geo::R);
            let rel = pos - cam;
            let d = rel.length();
            self.nearest = self.nearest.min(d);
            let up = pos.normalize();
            let (be, bn, _) = geo::enu(pos);
            let fwd = (be * b.head.x + bn * b.head.y).normalize();
            let right = fwd.cross(up).normalize();
            let len = sp.len * b.scale;
            let beam = sp.beam * b.scale;
            // Riding the waves: pitch and roll from the water's height under
            // the bow and stern, either beam (near boats only).
            let (mut pitch, mut roll) = (0.0, 0.0);
            if water && !b.moored && d < if b.kind.small() { 700.0 } else { 1500.0 } {
                let at = |off: DVec3| {
                    let (la, lo, _) = geo::pos_to_lla(pos0 + off);
                    (env.ground)(la, lo).map(|g| g.0).unwrap_or(h)
                };
                let (hb, hs) = (at(fwd * 0.35 * len), at(-fwd * 0.35 * len));
                let (hp, hst) = (at(-right * 0.45 * beam), at(right * 0.45 * beam));
                pitch = ((hb - hs) / (0.7 * len)).atan();
                roll = ((hp - hst) / (0.9 * beam)).atan();
            }
            pitch += b.trim;
            if let Some((_, heel)) = b.sail {
                roll += heel;
            }
            // The wake: the stern's track since the last frame, the Kelvin waves.
            if b.speed > 0.3 && water {
                let stern = pos - fwd * 0.47 * len;
                let bow = pos + fwd * 0.5 * len;
                let (pll, phd) = b.prev.unwrap_or((b.ll, b.head));
                let pp = geo::lla_to_pos(pll.y.to_radians(), pll.x.to_radians(), h);
                let (pe, pn, _) = geo::enu(pp);
                let pstern = pp - (pe * phd.x + pn * phd.y) * 0.47 * len;
                let qa = self.wake.q(pstern) + self.wake.drift_since(dt);
                let qb = self.wake.q(stern);
                let k = smooth(0.5, 5.0, b.speed);
                self.wake.trail(qa, qb, 0.5 * beam * if b.kind.small() { 0.9 } else { 0.75 }, sp.foam * k, sp.aer * smooth(0.3, 3.0, b.speed));
                let fq = self.wake.dir(fwd).normalize_or_zero();
                let fr = b.speed / (9.81 * len).sqrt();
                self.wake.kelvin(self.wake.q(bow), fq, b.speed, len, beam, sp.steep * smooth(0.1, 0.5, fr).max(0.3), sp.bow * smooth(0.15, 0.45, fr));
            }
            // Lights at night.
            if night && d < if b.kind.small() { 5000.0 } else { 20_000.0 } {
                nav_lights(b, &sp, rel, up, fwd, right, len, lights);
            }
            let far = d > sp.near * b.scale.max(0.5);
            let rad = 0.6 * len.max(sp.mast);
            if !visible(rel + up * (0.3 * sp.mast), rad) {
                continue;
            }
            let model = if far { sp.model + FAR } else { sp.model };
            let basis = Mat4::from_cols(
                (right * b.scale).as_vec3().extend(0.0),
                (up * b.scale).as_vec3().extend(0.0),
                (-fwd * b.scale).as_vec3().extend(0.0),
                rel.as_vec3().extend(1.0),
            ) * Mat4::from_rotation_x(-pitch as f32)
                * Mat4::from_rotation_z(-roll as f32);
            let (hull, accent) = livery(b.kind, b.livery);
            let tint = [hull[0], hull[1], hull[2], (b.seed % 1000) as f32 / 1000.0 * 0.4];
            let ext = [accent[0], accent[1], accent[2], 0.0];
            out.push((BASE + model, inst(basis, tint, ext)));
            self.drawn.0 += 1;
            if b.kind == Kind::Sloop && !b.moored && !b.anchored {
                if let Some((boom, _)) = b.sail {
                    // Main on the mast, jib on the forestay: to leeward,
                    // bellied that way (mirrored on starboard tack).
                    let mirror = if boom < 0.0 { -1.0f32 } else { 1.0 };
                    let [yd, zm] = models::SLOOP_MAST;
                    let m = basis * Mat4::from_translation(glam::Vec3::new(0.0, yd, zm)) * Mat4::from_rotation_y(boom as f32) * Mat4::from_scale(glam::Vec3::new(mirror, 1.0, 1.0));
                    out.push((BASE + if far { M_MAIN + FAR } else { M_MAIN }, inst(m, [1.0, 1.0, 1.0, tint[3]], ext)));
                    let [tx, ty, tz] = models::SLOOP_TACK;
                    let m = basis * Mat4::from_translation(glam::Vec3::new(tx, ty, tz)) * Mat4::from_rotation_y((boom * 0.75) as f32) * Mat4::from_scale(glam::Vec3::new(mirror, 1.0, 1.0));
                    out.push((BASE + if far { M_JIB + FAR } else { M_JIB }, inst(m, [1.0, 1.0, 1.0, tint[3]], ext)));
                }
            }
        }
        // The pontoons the moored boats lie against: those near placed now
        // and then (planet frame: where, along, across, length, width).
        self.pontoon_t -= dt.max(0.02);
        if self.pontoon_t <= 0.0 {
            self.pontoon_t = 1.0;
            let (cla, clo, _) = geo::pos_to_lla(cam);
            let cll = DVec2::new(clo.to_degrees(), cla.to_degrees());
            let mut near = std::mem::take(&mut self.pontoon_near);
            near.clear();
            for &(a, b, w) in &self.pontoons {
                let mid = (a + b) * 0.5;
                if to_m(mid, cll).length() > self.moored_r {
                    continue;
                }
                let Some((h, _)) = (env.ground)(mid.y.to_radians(), mid.x.to_radians()) else { continue };
                let d = to_m(b, a);
                let len = d.length();
                if len < 1.0 {
                    continue;
                }
                let p = geo::lla_to_pos(mid.y.to_radians(), mid.x.to_radians(), h);
                let up = p.normalize();
                let (e, nn, _) = geo::enu(p);
                let along = (e * d.x + nn * d.y) / len;
                let across = along.cross(up).normalize();
                near.push((p, along, across, len + if w < 3.0 { 2.0 } else { 0.0 }, w));
            }
            self.pontoon_near = near;
        }
        for &(p, along, across, len, w) in &self.pontoon_near {
            let rel = p - cam;
            if !visible(rel, 0.5 * len + 2.0) {
                continue;
            }
            let far = rel.length() > 600.0;
            let up = p.normalize();
            let m = Mat4::from_cols((across * w).as_vec3().extend(0.0), up.as_vec3().extend(0.0), (along * len).as_vec3().extend(0.0), rel.as_vec3().extend(1.0));
            out.push((BASE + if far { M_PONTOON + FAR } else { M_PONTOON }, inst(m, [1.0, 1.0, 1.0, 0.0], [0.0; 4])));
        }
        self.drawn.1 = out.len() - before;
        self.list = list;
    }
}

fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn inst(m: Mat4, tint: [f32; 4], ext: [f32; 4]) -> Inst {
    let c = m.to_cols_array_2d();
    Inst { m: [[c[0][0], c[1][0], c[2][0], c[3][0]], [c[0][1], c[1][1], c[2][1], c[3][1]], [c[0][2], c[1][2], c[2][2], c[3][2]]], tint, ext }
}

/// The lights a vessel shows at night (COLREGs): underway, a white masthead
/// light (a second, higher, aft on a ship), red and green sidelights and a
/// white stern light; a sailing yacht the sidelights and stern light only;
/// at anchor, white all round, forward and aft. Moored boats show none.
#[allow(clippy::too_many_arguments)]
fn nav_lights(b: &Boat, sp: &Spec, rel: DVec3, up: DVec3, fwd: DVec3, right: DVec3, len: f64, out: &mut Vec<crate::airfield::Light>) {
    use crate::airfield::{Light, L_GREEN, L_RED, L_WHITE};
    if b.moored {
        return;
    }
    let big = !b.kind.small();
    let inten = if big { 60.0 } else { 25.0 };
    let mut l = |at: DVec3, col: [u8; 3], dir: DVec3, spread: f32, k: f64| {
        let p = (rel + at).as_vec3();
        let d = dir.as_vec3();
        out.push(Light { pos: p.into(), inten: (inten * k) as f32, dir: d.into(), spread, col: [col[0], col[1], col[2], 0], fx: [0, 0, 0, 0] });
    };
    let s = b.scale;
    if b.anchored {
        l(fwd * 0.45 * len + up * 0.6 * sp.mast * s, L_WHITE, DVec3::ZERO, 0.0, 1.0);
        l(-fwd * 0.45 * len + up * 0.4 * sp.mast * s, L_WHITE, DVec3::ZERO, 0.0, 0.8);
        // (Ships at anchor light their decks too.)
        l(up * 0.35 * sp.mast * s, [255, 210, 150], DVec3::ZERO, 0.0, 1.5);
        return;
    }
    let side = |sgn: f64| (fwd + right * sgn * 1.4).normalize();
    let deck = up * if big { 0.45 * sp.mast * s } else { 1.2 };
    // (Sidelights over 112.5 degrees from ahead, the stern light 135 degrees
    // aft, the masthead light 225 degrees forward: lights.wgsl fades each
    // over a little more than its cone.)
    l(deck + right * 0.5 * sp.beam * s - fwd * 0.1 * len, L_GREEN, side(1.0), 0.3, 1.0);
    l(deck - right * 0.5 * sp.beam * s - fwd * 0.1 * len, L_RED, side(-1.0), 0.3, 1.0);
    l(-fwd * 0.5 * len + up * if big { 0.4 * sp.mast * s } else { 1.0 }, L_WHITE, -fwd, 0.2, 0.8);
    if b.kind != Kind::Sloop {
        l(up * sp.mast * s + fwd * if big { 0.3 * len } else { 0.0 }, L_WHITE, fwd, -0.4, 1.0);
        if big && len > 50.0 {
            l(up * (sp.mast * s + 4.0) - fwd * 0.25 * len, L_WHITE, fwd, -0.4, 1.0);
        }
    }
}

/// A ferry route's boats now: departures from its first end through the
/// day, and the boats coming the other way, each eased out of and into the
/// berth; and one in its berth overnight.
fn ferries(r: &region::Route, t: f64, dt: f64, utc: f64, out: &mut Vec<Boat>) {
    let (kind, scale, v, hw, dwell, acc) = if r.len < 3000.0 {
        (Kind::Ferry, 0.6, 5.5, 1200.0, 240.0, 40.0)
    } else if r.len < 25_000.0 {
        (Kind::Ferry, if r.len < 10_000.0 { 1.0 } else { 1.25 }, 6.5, if r.len < 10_000.0 { 1800.0 } else { 3600.0 }, if r.len < 10_000.0 { 360.0 } else { 720.0 }, 60.0)
    } else {
        (Kind::Ropax, 1.0, 10.0, if r.len < 80_000.0 { 7200.0 } else { 10_800.0 }, 1500.0, 150.0)
    };
    let sp = kind.spec();
    let l = sp.len * scale;
    let span = (r.len - l).max(10.0);
    // Local solar time at the route's first end, and its own offset.
    let lon = r.pts[0].x;
    let day0 = t - (t / 86400.0).fract() * 86400.0;
    let local_off = lon / 15.0 * 3600.0;
    let mut rng = Rng(r.seed);
    let off = rng.range(0.0, hw);
    let (start, end) = (6.0 * 3600.0, 22.0 * 3600.0);
    // Distance gone `tau` s after leaving (easing out over `acc` s).
    let gone = |tau: f64| if tau < acc { v * tau * tau / (2.0 * acc) } else { v * (tau - 0.5 * acc) };
    let speed_at = |tau: f64| if tau < acc { v * tau / acc } else { v };
    let transit = if span > v * acc * 0.5 { span / v + 0.5 * acc } else { (2.0 * span * acc / v).sqrt() };
    let placed = |s: f64, outbound: bool, spd: f64, tt: f64| -> Boat {
        let place = |s: f64| {
            let s = s.clamp(0.0, span) + 0.5 * l;
            let (p, dir) = r.at(s);
            // Each keeps to the right of the route, out in the open.
            let away = smooth(0.0, 4.0 * l, (s - 0.5 * l).min(r.len - 0.5 * l - s));
            let side = if outbound { DVec2::new(dir.y, -dir.x) } else { DVec2::new(-dir.y, dir.x) };
            (from_m(p, side * 0.8 * sp.beam * scale * away), if outbound { dir } else { -dir })
        };
        let (ll, head) = place(s);
        let prev = place(s - if outbound { spd * dt } else { -spd * dt });
        Boat { kind, ll, head, speed: spd, prev: Some(prev), scale, seed: r.seed ^ hash(tt.to_bits()), livery: r.seed, sail: None, trim: 0.0, anchored: false, moored: false, dist: 0.0 }
    };
    // Departures and arrivals at the first end, today's and yesterday's late ones.
    let mut any_at_a = false;
    for d in [-1.0, 0.0] {
        let base = day0 + d * 86400.0 - local_off;
        let mut k = 0.0;
        while start + k * hw + off < end {
            let dep = base + start + k * hw + off;
            let arr = dep + 0.5 * hw;
            k += 1.0;
            // Outbound: in the berth `dwell` s before, then away to the far end.
            let tau = t - dep;
            if tau > -dwell && tau < transit + if r.open[1] { 0.0 } else { dwell } {
                let s = if tau < 0.0 { 0.0 } else { gone(tau).min(span) };
                let spd = if tau < 0.0 || s >= span { 0.0 } else { speed_at(tau) };
                any_at_a |= s < 1.0;
                out.push(placed(s, true, spd, dep));
            }
            // Inbound: coming in from the far end, then in the berth.
            let tau = arr - t;
            if tau > -dwell && tau < transit + if r.open[1] { 0.0 } else { dwell } {
                let s = if tau < 0.0 { 0.0 } else { gone(tau).min(span) };
                let spd = if tau < 0.0 || s >= span { 0.0 } else { speed_at(tau) };
                any_at_a |= s < 1.0;
                out.push(placed(s, false, spd, arr + 1.0));
            }
        }
    }
    // Overnight: one in its berth at the first end.
    let local = (utc + lon / 15.0).rem_euclid(24.0);
    if !any_at_a && !(5.5..22.8).contains(&local) {
        out.push(placed(0.0, true, 0.0, day0));
    }
}

/// The ship on a lane today, if any: where the clock puts it on the loop.
fn lane_ship(l: &region::Lane, t: f64, dt: f64, day: u32) -> Option<Boat> {
    let mut rng = Rng(hash(l.seed ^ (day as u64) << 24));
    if rng.next() > 0.7 {
        return None;
    }
    let kind = [Kind::Container, Kind::Tanker, Kind::Bulker, Kind::Container][(rng.next() * 4.0) as usize % 4];
    let v = rng.range(6.0, 8.5);
    let phase = Rng(l.seed).next() * l.total();
    let s = (phase + v * t).rem_euclid(l.total());
    let (p, dir) = l.at(s);
    let (pp, pdir) = l.at(s - v * dt);
    Some(Boat { kind, ll: from_m(l.a, p), head: dir, speed: v, prev: Some((from_m(l.a, pp), pdir)), scale: 1.0, seed: hash(l.seed ^ day as u64), livery: hash(l.seed ^ day as u64), sail: None, trim: 0.0, anchored: false, moored: false, dist: 0.0 })
}

/// One step of a small craft: to its waypoint, off the land, clear of others.
fn step_small(b: &mut Small, dt: f64, reg: &Region, env: &Env, wind: DVec2, big: &[(DVec2, DVec2, f64, f64)], others: &[(DVec2, f64)]) {
    b.prev = b.ll;
    b.prev_head = b.head;
    if dt <= 0.0 {
        return;
    }
    let sp = b.kind.spec();
    let tau = std::f64::consts::TAU;
    let wrap = |a: f64| (a + std::f64::consts::PI).rem_euclid(tau) - std::f64::consts::PI;
    let water = |p: DVec2| -> bool {
        match (env.ground)(p.y.to_radians(), p.x.to_radians()) {
            Some((_, w)) => w,
            None => reg.wet(p),
        }
    };
    // A new waypoint when this one is reached (and a rest now and then).
    let to = to_m(b.wp, b.ll);
    if to.length() < 40.0 + 4.0 * b.speed && b.idle <= 0.0 {
        if b.rng.next() < 0.25 {
            b.idle = b.rng.range(30.0, 300.0);
        }
        for _ in 0..8 {
            let (a, d) = (b.rng.range(0.0, tau), b.home_r * b.rng.next().sqrt());
            let q = from_m(b.home, DVec2::new(a.cos(), a.sin()) * d);
            if reg.open(q, 50.0) && reg.clear(b.ll, q, 80.0) {
                b.wp = q;
                break;
            }
        }
    }
    let wind_s = wind.length();
    let from = if wind_s > 0.3 { (-wind.x).atan2(-wind.y) } else { 0.0 };
    let mut want = to.x.atan2(to.y);
    let mut target = 0.0;
    if b.idle > 0.0 {
        b.idle -= dt;
        want = b.head;
    } else if b.kind == Kind::Sloop {
        // Not closer than 45 degrees to the wind: beat in tacks.
        let off = wrap(want - from);
        if off.abs() < 45f64.to_radians() {
            b.tack_t -= dt;
            if b.tack_t <= 0.0 {
                b.tack = -b.tack;
                b.tack_t = b.rng.range(60.0, 240.0);
            }
            want = from + b.tack * 45f64.to_radians();
        }
        target = sail_speed(wrap(want - from), wind_s);
    } else {
        target = match b.kind {
            Kind::Runabout => 13.0,
            _ => 10.0,
        } * (0.7 + 0.3 * Rng(b.seed).next());
    }
    // Land ahead (some 25 s at this speed): turn to where there is water.
    // (Looked for twice a second: the terrain's water costs a lookup.)
    b.look_t -= dt;
    if b.look_t <= 0.0 {
        b.look_t = 0.5;
        b.land = None;
        let look = (b.speed * 25.0).max(50.0);
        let ahead = |h: f64| from_m(b.ll, DVec2::new(h.sin(), h.cos()) * look);
        if !water(ahead(want)) {
            let mut found = None;
            for k in 1..=6 {
                for s in [1.0, -1.0] {
                    let h = want + s * k as f64 * 0.5;
                    if found.is_none() && water(ahead(h)) {
                        found = Some(h);
                    }
                }
            }
            b.land = Some(match found {
                Some(h) => (h, true),
                None => (b.head + std::f64::consts::PI, false),
            });
            // And somewhere else to go.
            b.wp = b.home;
        }
    }
    if let Some((h, go)) = b.land {
        want = h;
        if !go {
            target = 0.0;
        }
    }
    // Others close ahead: turn to starboard, slow down for ships.
    let me = b.ll;
    let fwd = DVec2::new(b.head.sin(), b.head.cos());
    for &(o, l) in others {
        let d = to_m(o, me);
        if d.length() < 3.0 * (sp.len + l) && d.normalize_or_zero().dot(fwd) > 0.3 {
            b.avoid = (8.0, 1.0);
        }
    }
    for &(o, h, v, l) in big {
        let d = to_m(o, me);
        let dist = d.length();
        if dist < 1.5 * l + 150.0 {
            // Off its path: away from its track, and stopped if right ahead of it.
            let ahead_of_it = (-d).normalize_or_zero().dot(h) > 0.5 && v > 0.5;
            if d.normalize_or_zero().dot(fwd) > 0.0 || ahead_of_it {
                b.avoid = (10.0, if d.perp_dot(fwd) > 0.0 { -1.0 } else { 1.0 });
            }
            if dist < 0.7 * l {
                target = target.min(1.0);
            }
        }
    }
    if b.avoid.0 > 0.0 {
        b.avoid.0 -= dt;
        want = b.head + b.avoid.1 * 0.8;
    }
    // Turn and speed up or slow down as the boat can.
    let rate = if b.kind == Kind::Sloop { 0.12 } else { 0.25 };
    let dh = wrap(want - b.head).clamp(-rate * dt, rate * dt);
    b.head = (b.head + dh).rem_euclid(tau);
    let acc = if b.kind == Kind::Sloop { 0.15 } else { 0.8 };
    b.speed += (target - b.speed).clamp(-acc * dt, acc * dt);
    let next = from_m(b.ll, DVec2::new(b.head.sin(), b.head.cos()) * b.speed * dt);
    if reg.wet(next) || !reg.wet(b.ll) || b.land.is_none() {
        b.ll = next;
    } else {
        b.speed = 0.0;
    }
    if b.kind == Kind::Sloop {
        // The sails trimmed to the wind on the leeward side, heeling to it.
        let twa = wrap(b.head - from);
        let a = twa.abs().to_degrees();
        let ease = ((a - 35.0) / 140.0).clamp(0.0, 1.0);
        let boom = (0.12 + 1.15 * ease) * if twa > 0.0 { -1.0 } else { 1.0 };
        let heel = 22f64.to_radians() * smooth(1.5, 9.0, wind_s) * (1.0 - smooth(90.0, 170.0, a)) * if twa > 0.0 { -1.0 } else { 1.0 };
        let k = (dt / 4.0).min(1.0);
        b.boom += (boom - b.boom) * k;
        b.heel += (heel * smooth(0.3, 1.5, b.speed) - b.heel) * k;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_craft_are_out_on_summer_afternoons_not_winter_nights() {
        let summer = activity(15.0, 196.0, 50.0, 5.0, 0.0, 0.0);
        let winter = activity(15.0, 15.0, 50.0, 5.0, 0.0, 0.0);
        let night = activity(2.0, 196.0, 50.0, 5.0, 0.0, 0.0);
        let rain = activity(15.0, 196.0, 50.0, 5.0, 0.8, 0.0);
        let gale = activity(15.0, 196.0, 50.0, 18.0, 0.0, 0.0);
        assert!(summer > 0.8, "{summer}");
        assert!(winter < 0.35 && winter > 0.0, "{winter}");
        assert!(night < 0.01 && rain < 0.05 && gale < 0.05);
    }

    #[test]
    fn a_yacht_sails_best_on_a_reach_and_not_into_the_wind() {
        let w = 6.0;
        assert!(sail_speed(0.3, w) < 0.05);
        assert!(sail_speed(1.6, w) > sail_speed(0.8, w));
        assert!(sail_speed(1.6, w) > sail_speed(3.1, w));
        assert!(sail_speed(1.6, w) <= 4.2);
    }

    #[test]
    fn the_ferries_keep_their_timetable() {
        let pts = vec![DVec2::new(0.0, 50.0), DVec2::new(0.1, 50.0)];
        let r = region::Route { cum: vec![0.0, to_m(pts[1], pts[0]).length()], len: to_m(pts[1], pts[0]).length(), pts, open: [false, false], seed: 99 };
        // Noon on day 150: some out on the route; the same again an instant later, a little on.
        let t = 150.0 * 86400.0 + 12.0 * 3600.0;
        let (mut a, mut b) = (Vec::new(), Vec::new());
        ferries(&r, t, 1.0, 12.0, &mut a);
        ferries(&r, t + 1.0, 1.0, 12.0, &mut b);
        assert!(!a.is_empty() && a.len() == b.len(), "{} {}", a.len(), b.len());
        for (x, y) in a.iter().zip(&b) {
            let moved = to_m(y.ll, x.ll).length();
            assert!(moved <= x.speed.max(y.speed) + 0.6, "jumped {moved} m");
        }
        // Small hours: one in its berth, still.
        let mut c = Vec::new();
        ferries(&r, 150.0 * 86400.0 + 2.0 * 3600.0, 1.0, 2.0, &mut c);
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].speed, 0.0);
        // A whole day: never more than a handful at once.
        for h in 0..96 {
            let mut d = Vec::new();
            ferries(&r, 150.0 * 86400.0 + h as f64 * 900.0, 1.0, h as f64 * 0.25, &mut d);
            assert!(d.len() <= 6, "{} at {}", d.len(), h);
        }
    }

    #[test]
    fn ships_on_a_lane_move_at_their_speed() {
        let l = region::Lane { a: DVec2::new(0.0, 40.0), dir: DVec2::new(1.0, 0.0), len: 20_000.0, seed: 12345 };
        for day in 0..40 {
            let Some(a) = lane_ship(&l, 1000.0, 1.0, day) else { continue };
            let b = lane_ship(&l, 1001.0, 1.0, day).unwrap();
            let d = to_m(b.ll, a.ll).length();
            assert!((d - a.speed).abs() < 0.2, "{d} vs {}", a.speed);
            return;
        }
        panic!("no ship in 40 days");
    }
}
