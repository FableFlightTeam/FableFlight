//! Emergency and police helicopters, now and then: air ambulances flying
//! between the hospitals round the camera and incidents out in the country
//! or beside the main roads, landing and taking off again after a while;
//! police helicopters orbiting over a town or a motorway for a few minutes
//! before moving on. At most one or two in range at once (the airfield life
//! setting, airlife.rs `caps`), each minutes apart.
//!
//! Where: the zoom-14 vector tiles round the camera (data © OpenStreetMap
//! contributors, ODbL): hospitals from the `landuse` polygons of class
//! `hospital` and the `poi` points of class `hospital`; their landing
//! places from the `aeroway` helipads within 350 m (rooftop pads too: the
//! helicopter sets down on the roof the buildings give it), else, for a
//! hospital's grounds with no pad mapped, a point toward their edge (made
//! up; hospital grounds under 2 ha without a pad are left out);
//! incidents in a field (`landcover` farmland) 30 to 42 m beside a main
//! road out of the built-up areas (`transportation`, `landuse`), checked
//! clear of buildings and water 25 m round; the towns from the large
//! residential areas, the motorways from the roads. Read on a thread of their own, a tile at a
//! time, as the stadiums are (stadiums.rs).
//!
//! How they fly: kinematic, as the airfield life's aircraft (airlife/fly.rs),
//! but as a helicopter flies: cruise at 130 kt some 300 m above the ground,
//! a long deceleration into a steady approach on an 8 degree slope to a
//! hover over the pad, a vertical descent onto it; on the ground the
//! rotor runs down after a minute and is started again a minute before
//! lifting off; the nose goes down to speed up and up to slow down. The
//! police orbit at 60 kt and 350 m with the searchlight on what they
//! circle at night. Speeds after the H135's published figures (maximum
//! cruise about 137 kt); the timings are made up.
//!
//! Never in the player's way: a helicopter comes in from the edge of range
//! on a line that keeps well clear of the player and where they will be
//! in a minute and a half, or lifts off from a hospital away from them;
//! incidents are never picked near the player; a pad with the player on it
//! is given up; one closing on the player turns away and climbs or dives.
//! Like the airfield life's aircraft they are not solid, and they are not
//! airport traffic: ATC and the traffic displays do not list them.
//!
//! Lights: the red anti-collision beacons above and below, the navigation
//! lights on the stabiliser's tips and the tail, at night the landing light
//! on the approach and the take-off and the police searchlight, which light
//! the ground (world.rs `flood_globals`). No sound (no AI traffic has any).

pub mod models;

use crate::airfield::{Light, L_GREEN, L_RED, L_WHITE};
use crate::airlife::fly::{ang, dirv, wrap, Frame};
use crate::geo::{self, TileId};
use crate::graphics::Level;
use crate::render::{Inst, MeshVertex};
use crate::sources::Sources;
use glam::{DVec3, Mat4, Vec2, Vec3};
use std::collections::HashMap;
use std::f32::consts::TAU;
use std::sync::{mpsc, Arc};

/// The first mesh id of the helicopters among the instanced solids (game/setup.rs `solids`).
pub const BASE: u32 = crate::lighthouses::BASE + crate::lighthouses::N_MESHES;

pub fn models() -> Vec<(Vec<MeshVertex>, Vec<u32>)> {
    models::build()
}

const Z: u8 = 14;
const G: f32 = 9.81;
/// Cruise (130 kt), the police's orbit (60 kt), m/s.
const CRUISE: f32 = 67.0;
const ORBIT_V: f32 = 31.0;
/// Main rotor speed (rad/s): the H135's 395 rpm.
const ROTOR_W: f32 = 41.4;

/// What the setting allows: helicopters at once, how far round the camera
/// the places are read, how far the near model, the far one, the lights.
#[derive(Clone, Copy, Debug)]
pub struct Caps {
    pub n: usize,
    pub reach: f64,
    pub near: f64,
    pub far: f64,
    pub lights: f64,
}

pub fn caps(level: Level) -> Caps {
    match level {
        Level::Off => Caps { n: 0, reach: 0.0, near: 0.0, far: 0.0, lights: 0.0 },
        Level::Low => Caps { n: 1, reach: 7000.0, near: 600.0, far: 4000.0, lights: 10_000.0 },
        Level::Medium => Caps { n: 1, reach: 9000.0, near: 900.0, far: 6000.0, lights: 14_000.0 },
        Level::High | Level::Ultra => Caps { n: 2, reach: 11_000.0, near: 1200.0, far: 8000.0, lights: 18_000.0 },
    }
}

/// Liveries (linear body colours; a white band runs along each): air
/// ambulance red, air ambulance yellow, police dark blue. Made up, no
/// operator's.
const LIVERY: [[f32; 3]; 4] = [[0.55, 0.03, 0.02], [0.78, 0.55, 0.02], [0.02, 0.05, 0.2], [0.05, 0.08, 0.16]];

// ------------------------------------------------------------------ places

/// A hospital's landing place (radians), and whether it is a mapped pad.
#[derive(Clone, Copy, Debug)]
pub struct Hospital {
    pub lat: f64,
    pub lon: f64,
    pub pad: bool,
}

/// A point on a main road (radians), its heading (rad from north), whether
/// it is a motorway or trunk road, and which side of it (1 right, -1 left,
/// 0 neither) a field lies 35 m off, out of the built-up areas.
#[derive(Clone, Copy, Debug)]
pub struct RoadPt {
    pub lat: f64,
    pub lon: f64,
    pub hdg: f32,
    pub motorway: bool,
    pub field: i8,
}

#[derive(Default, Debug)]
pub struct Places {
    pub hospitals: Vec<Hospital>,
    pub roads: Vec<RoadPt>,
    /// the middles of large residential areas
    pub towns: Vec<(f64, f64)>,
}

/// One tile's finds, before the hospitals are matched with their pads.
#[derive(Default)]
struct TileFinds {
    /// hospital grounds: middle, a point toward their edge (radians); hospital points
    grounds: Vec<((f64, f64), (f64, f64), f32)>,
    points: Vec<(f64, f64)>,
    pads: Vec<(f64, f64)>,
    roads: Vec<RoadPt>,
    towns: Vec<(f64, f64)>,
}

fn centroid(r: &[[f32; 2]]) -> [f32; 2] {
    let n = r.len().max(1) as f32;
    let s = r.iter().fold([0.0f32; 2], |a, p| [a[0] + p[0], a[1] + p[1]]);
    [s[0] / n, s[1] / n]
}

fn read_tile(src: &Sources, id: TileId) -> TileFinds {
    let mut out = TileFinds::default();
    let Ok(mut layers) = src.vector_layers(id, &["landuse", "landcover", "poi", "aeroway", "transportation"]) else { return out };
    let ll = |p: [f32; 2], ext: f32| id.lat_lon((p[0] / ext) as f64, (p[1] / ext) as f64);
    let inside = |p: [f32; 2], ext: f32| (0.0..ext).contains(&p[0]) && (0.0..ext).contains(&p[1]);
    let w = id.width_m() as f32;
    // Built-up areas (the roads in them are not "in the country"), in units of the tile.
    let mut built: Vec<Vec<[f32; 2]>> = Vec::new();
    if let Some(lu) = layers.remove("landuse") {
        let ext = lu.extent;
        let unit = w / ext;
        for f in lu.features {
            if f.kind != 3 || f.rings.is_empty() || f.rings[0].len() < 3 {
                continue;
            }
            let class = f.props.get("class").and_then(|v| v.str()).unwrap_or("");
            let ring = &f.rings[0];
            let area = crate::mvt::signed_area(ring).abs() * unit * unit;
            let mid = centroid(ring);
            match class {
                "hospital" if area > 3000.0 && inside(mid, ext) => {
                    // (Toward the edge: the vertex farthest from the middle, a quarter of the way back.)
                    let far = ring.iter().copied().max_by(|a, b| ((a[0] - mid[0]).powi(2) + (a[1] - mid[1]).powi(2)).total_cmp(&((b[0] - mid[0]).powi(2) + (b[1] - mid[1]).powi(2)))).unwrap_or(mid);
                    let edge = [far[0] + (mid[0] - far[0]) * 0.25, far[1] + (mid[1] - far[1]) * 0.25];
                    out.grounds.push((ll(mid, ext), ll(edge, ext), area));
                }
                "residential" | "commercial" | "industrial" | "retail" => {
                    if class == "residential" && area > 250_000.0 && inside(mid, ext) && out.towns.len() < 4 {
                        out.towns.push(ll(mid, ext));
                    }
                    let k = 1.0 / ext;
                    built.push(ring.iter().map(|p| [p[0] * k, p[1] * k]).collect());
                }
                _ => {}
            }
        }
    }
    // Farmland (in units of the tile), for incidents beside the road (not the
    // grass of parks and verges: trees grow there that the map does not show).
    let mut fields: Vec<Vec<[f32; 2]>> = Vec::new();
    if let Some(lc) = layers.remove("landcover") {
        let ext = lc.extent;
        let unit = w / ext;
        for f in lc.features {
            if f.kind != 3 || f.rings.is_empty() || f.rings[0].len() < 3 {
                continue;
            }
            let class = f.props.get("class").and_then(|v| v.str()).unwrap_or("");
            let ring = &f.rings[0];
            if class == "farmland" && crate::mvt::signed_area(ring).abs() * unit * unit > 20_000.0 {
                fields.push(ring.iter().map(|p| [p[0] / ext, p[1] / ext]).collect());
            }
        }
    }
    if let Some(poi) = layers.remove("poi") {
        let ext = poi.extent;
        for f in poi.features {
            let class = f.props.get("class").and_then(|v| v.str()).unwrap_or("");
            let sub = f.props.get("subclass").and_then(|v| v.str()).unwrap_or("");
            if f.kind == 1 && class == "hospital" && sub == "hospital" {
                if let Some(p) = f.rings.first().and_then(|r| r.first()).copied().filter(|p| inside(*p, ext)) {
                    out.points.push(ll(p, ext));
                }
            }
        }
    }
    if let Some(ae) = layers.remove("aeroway") {
        let ext = ae.extent;
        for f in ae.features {
            let class = f.props.get("class").and_then(|v| v.str()).unwrap_or("");
            if matches!(class, "helipad" | "heliport") {
                let Some(r) = f.rings.first() else { continue };
                let p = if f.kind == 3 { centroid(r) } else { r[0] };
                if inside(p, ext) {
                    out.pads.push(ll(p, ext));
                }
            }
        }
    }
    if let Some(tr) = layers.remove("transportation") {
        let ext = tr.extent;
        let unit = w / ext;
        for f in tr.features {
            if f.kind != 2 || out.roads.len() >= 48 {
                continue;
            }
            let class = f.props.get("class").and_then(|v| v.str()).unwrap_or("");
            let motorway = matches!(class, "motorway" | "trunk");
            if !(motorway || matches!(class, "primary" | "secondary" | "tertiary")) || f.props.get("brunnel").and_then(|v| v.str()).is_some_and(|b| !b.is_empty()) || f.props.get("ramp").is_some() {
                continue;
            }
            for line in &f.rings {
                // A point every 700 m along it, the first 200 m in.
                let mut next = 200.0f32;
                let mut run = 0.0f32;
                for s in line.windows(2) {
                    let (a, b) = (s[0], s[1]);
                    let d = [b[0] - a[0], b[1] - a[1]];
                    let len = (d[0] * d[0] + d[1] * d[1]).sqrt() * unit;
                    while len > 0.0 && run + len >= next {
                        let t = (next - run) / len;
                        let p = [a[0] + d[0] * t, a[1] + d[1] * t];
                        if inside(p, ext) && out.roads.len() < 48 {
                            let q = [p[0] / ext, p[1] / ext];
                            // (Right of the way along it, in the tile's units: y runs south.)
                            let dl = (d[0] * d[0] + d[1] * d[1]).sqrt();
                            let k = 35.0 / w;
                            let rt = [-d[1] / dl * k, d[0] / dl * k];
                            let in_field = |s: f32| {
                                let x = [q[0] + rt[0] * s, q[1] + rt[1] * s];
                                fields.iter().any(|r| crate::buildings::point_in_ring(x, r))
                            };
                            let rural = !built.iter().any(|r| crate::buildings::point_in_ring(q, r));
                            let field = if !rural { 0 } else if in_field(1.0) { 1 } else if in_field(-1.0) { -1 } else { 0 };
                            if field != 0 || motorway {
                                let (lat, lon) = ll(p, ext);
                                out.roads.push(RoadPt { lat, lon, hdg: d[0].atan2(-d[1]), motorway, field });
                            }
                        }
                        next += 700.0;
                    }
                    run += len;
                }
            }
        }
    }
    out
}

fn dist_m(a: (f64, f64), b: (f64, f64)) -> f64 {
    (geo::lla_to_pos(a.0, a.1, 0.0) - geo::lla_to_pos(b.0, b.1, 0.0)).length()
}

/// The tiles' finds together: each hospital with its pad (the nearest
/// within 350 m), else its grounds' edge; hospital points with no grounds
/// and no pad are left out.
fn gather(tiles: &[Arc<TileFinds>]) -> Places {
    let mut out = Places::default();
    let pads: Vec<(f64, f64)> = tiles.iter().flat_map(|t| t.pads.iter().copied()).collect();
    let pad_near = |p: (f64, f64)| pads.iter().copied().map(|q| (q, dist_m(p, q))).filter(|x| x.1 < 350.0).min_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0);
    let mut seen: Vec<(f64, f64)> = Vec::new();
    for t in tiles {
        for &(mid, edge, area) in &t.grounds {
            seen.push(mid);
            match pad_near(mid) {
                Some(q) => out.hospitals.push(Hospital { lat: q.0, lon: q.1, pad: true }),
                // (Only the big ones without a pad: not every clinic.)
                None if area > 20_000.0 => out.hospitals.push(Hospital { lat: edge.0, lon: edge.1, pad: false }),
                None => {}
            }
        }
    }
    for t in tiles {
        for &p in &t.points {
            if seen.iter().any(|s| dist_m(*s, p) < 300.0) {
                continue;
            }
            if let Some(q) = pad_near(p) {
                seen.push(p);
                out.hospitals.push(Hospital { lat: q.0, lon: q.1, pad: true });
            }
        }
        out.roads.extend(t.roads.iter().copied());
        out.towns.extend(t.towns.iter().copied());
    }
    // (Two hospitals on one pad: once.)
    let mut k = 0;
    while k < out.hospitals.len() {
        let h = out.hospitals[k];
        if out.hospitals[..k].iter().any(|o| dist_m((o.lat, o.lon), (h.lat, h.lon)) < 30.0) {
            out.hospitals.remove(k);
        } else {
            k += 1;
        }
    }
    out
}

struct Loader {
    ask: mpsc::Sender<Vec<TileId>>,
    got: mpsc::Receiver<Places>,
}

impl Loader {
    fn start(src: Arc<Sources>) -> Self {
        let (ask, rx) = mpsc::channel::<Vec<TileId>>();
        let (tx, got) = mpsc::channel();
        std::thread::Builder::new()
            .name("helis".into())
            .spawn(move || {
                let mut cache: HashMap<TileId, Arc<TileFinds>> = HashMap::new();
                while let Ok(first) = rx.recv() {
                    let tiles = rx.try_iter().last().unwrap_or(first);
                    let all: Vec<Arc<TileFinds>> = tiles.iter().map(|id| cache.entry(*id).or_insert_with(|| Arc::new(read_tile(&src, *id))).clone()).collect();
                    cache.retain(|id, _| tiles.contains(id));
                    if tx.send(gather(&all)).is_err() {
                        break;
                    }
                }
            })
            .expect("helis thread");
        Self { ask, got }
    }
}

// ------------------------------------------------------------------ flying

/// What the world tells the helicopters.
pub struct Env<'a> {
    /// the player's aircraft: where, how fast, on the ground
    pub player: Option<(DVec3, DVec3, bool)>,
    /// what is at (lat, lon) radians, where loaded: the height to land on
    /// (the ground, or a building's roof), whether it is water, a roof
    pub spot: &'a dyn Fn(f64, f64) -> Option<(f64, bool, bool)>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Ambulance,
    Police,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    /// on the ground, the rotor stopped or running down
    Down,
    /// on the ground, the rotor coming up to speed
    Spool,
    /// straight up into the hover
    Lift,
    /// on the way to the next stop (and slowing into the approach)
    Fly,
    /// over the pad, coming straight down
    Settle,
    Orbit,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum What {
    Land,
    Orbit,
    Exit,
}

/// A stop on a helicopter's round: where (its frame), the height to land at
/// or orbit at (above the sphere), the ground under it, how long there.
#[derive(Clone, Copy, Debug)]
struct Stop {
    p: Vec2,
    h: f32,
    gh: f32,
    what: What,
    hold: f32,
}

const NO_STOP: Stop = Stop { p: Vec2::ZERO, h: 0.0, gh: 0.0, what: What::Exit, hold: 0.0 };

#[derive(Clone, Debug)]
pub struct Heli {
    pub id: u32,
    pub kind: Kind,
    livery: u8,
    fr: Frame,
    p: Vec2,
    /// height above the sphere (m)
    h: f32,
    /// heading (rad clockwise from north), speed, climb, bank, pitch
    hdg: f32,
    v: f32,
    vs: f32,
    bank: f32,
    pitch: f32,
    /// rotor turning (0..1 of its governed speed), its angle
    rpm: f32,
    rotor: f32,
    pub phase: Phase,
    t: f32,
    plan: [Stop; 4],
    n_plan: usize,
    stage: usize,
    /// the highest ground under it and ahead, looked up now and then
    gh: f32,
    gh_t: f32,
    /// turning away from the player: time left, which way, up or down
    avoid: (f32, f32, f32),
    acc: f32,
    pub dist: f64,
    gone: bool,
}

impl Heli {
    fn world(&self) -> DVec3 {
        self.fr.world(self.p, self.h as f64)
    }
    fn stop(&self) -> Stop {
        if self.stage < self.n_plan { self.plan[self.stage] } else { NO_STOP }
    }
    /// Forward, right, up in its frame (east, north, up).
    fn axes(&self) -> (Vec3, Vec3, Vec3) {
        let (sh, ch) = self.hdg.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        let fwd = Vec3::new(sh * cp, ch * cp, sp);
        let right0 = Vec3::new(ch, -sh, 0.0);
        let up0 = right0.cross(fwd);
        let (sb, cb) = self.bank.sin_cos();
        (fwd, right0 * cb - up0 * sb, up0 * cb + right0 * sb)
    }
    fn ll(&self, p: Vec2) -> (f64, f64) {
        let (la, lo, _) = geo::pos_to_lla(self.fr.world(p, 0.0));
        (la, lo)
    }
    /// The next stop, or away if a landing place is taken by the player.
    fn next_stop(&mut self) {
        self.stage += 1;
        self.phase = Phase::Fly;
        self.t = 0.0;
    }

    fn step(&mut self, dt: f32, env: &Env) {
        self.t += dt;
        // The rotor: run down a minute after landing, started again before lifting off.
        let want = match self.phase {
            Phase::Down => if self.t < 60.0 && self.rpm > 0.0 { 1.0 } else { 0.0 },
            _ => 1.0,
        };
        self.rpm = (self.rpm + (want - self.rpm).clamp(-dt / 25.0, dt / 20.0)).clamp(0.0, 1.0);
        self.rotor = (self.rotor + self.rpm * ROTOR_W * dt).rem_euclid(TAU * 100.0);
        let stop = self.stop();
        // The ground under it and ahead (the highest), now and then.
        self.gh_t -= dt;
        if self.gh_t <= 0.0 && matches!(self.phase, Phase::Fly | Phase::Orbit) {
            self.gh_t = 1.5;
            let ahead = self.p + dirv(self.hdg) * (self.v * 10.0).max(80.0);
            let mut g = f32::MIN;
            for q in [self.p, ahead] {
                let (la, lo) = self.ll(q);
                if let Some((h, _, _)) = (env.spot)(la, lo) {
                    g = g.max(h as f32);
                }
            }
            if g > f32::MIN {
                self.gh = g;
            }
        }
        // Closing on the player: turn away, climb or dive (for 10 s).
        if let Some((pp, pv, ground)) = env.player {
            let me = self.world();
            let rel = pp - me;
            let d = rel.length();
            if !ground && d < 1000.0 && matches!(self.phase, Phase::Fly | Phase::Orbit) && self.avoid.0 <= 0.0 {
                let mv = self.fr.dir3(dirv(self.hdg).extend(0.0) * self.v + Vec3::Z * self.vs);
                if (pv - mv).dot(rel) < 0.0 || d < 400.0 {
                    let lr = self.fr.local(pp) - self.p;
                    let above = rel.dot(me.normalize()) > 0.0;
                    self.avoid = (10.0, ang(-lr), if above { -1.0 } else { 1.0 });
                }
            }
        }
        if self.avoid.0 > 0.0 {
            self.avoid.0 -= dt;
        }
        match self.phase {
            Phase::Down => {
                self.v = 0.0;
                self.vs = 0.0;
                self.bank *= 1.0 - (dt * 3.0).min(1.0);
                self.pitch *= 1.0 - (dt * 2.0).min(1.0);
                if self.t > stop.hold - 40.0 {
                    self.phase = Phase::Spool;
                    self.t = 0.0;
                }
            }
            Phase::Spool => {
                if self.rpm >= 1.0 && self.t > 10.0 {
                    self.phase = Phase::Lift;
                    self.t = 0.0;
                    // (Lifting off: the stop it was at is done.)
                    self.stage += 1;
                }
            }
            Phase::Lift => {
                let base = self.gh;
                self.vs += (2.5 - self.vs) * (dt * 1.5).min(1.0);
                self.h += self.vs * dt;
                if self.h > base + 15.0 {
                    self.phase = Phase::Fly;
                    self.t = 0.0;
                }
            }
            Phase::Settle => {
                self.p += (stop.p - self.p) * (dt * 0.6).min(1.0);
                self.v *= 1.0 - (dt * 2.0).min(1.0);
                let above = self.h - stop.h;
                let want = if above > 4.0 { -1.6 } else { -0.5 };
                self.vs += (want - self.vs) * (dt * 1.2).min(1.0);
                self.h += self.vs * dt;
                self.bank *= 1.0 - (dt * 2.0).min(1.0);
                self.pitch += (0.03 - self.pitch) * (dt * 1.0).min(1.0);
                if self.h <= stop.h + 0.02 {
                    self.h = stop.h;
                    self.gh = stop.h;
                    self.phase = Phase::Down;
                    self.t = 0.0;
                    self.vs = 0.0;
                }
                // The player on the pad: give it up.
                if let Some((pp, _, _)) = env.player {
                    if (self.fr.local(pp) - stop.p).length() < 40.0 && (pp.length() - geo::R) < stop.h as f64 + 20.0 {
                        self.next_stop();
                    }
                }
            }
            Phase::Fly | Phase::Orbit => self.fly(dt, stop, env),
        }
    }

    fn fly(&mut self, dt: f32, stop: Stop, env: &Env) {
        let to = stop.p - self.p;
        let d = to.length();
        let cruise_h = (self.gh + 300.0).max(stop.gh + 300.0);
        let (mut want, mut v_to, mut h_to) = match (stop.what, self.phase) {
            (What::Orbit, Phase::Orbit) => {
                // Round the middle, 600 m out, anticlockwise (the observer on the left looks in).
                let a = ang(self.p - stop.p);
                let q = stop.p + dirv(a - 0.45) * 600.0;
                if self.t > stop.hold {
                    self.next_stop();
                }
                (ang(q - self.p), ORBIT_V, stop.h)
            }
            (What::Orbit, _) => {
                if d < 700.0 {
                    self.phase = Phase::Orbit;
                    self.t = 0.0;
                }
                (ang(to), CRUISE, stop.h.max(cruise_h - 100.0))
            }
            (What::Land, _) => {
                // A steady deceleration onto an 8 degree slope down to a hover 12 m over the pad.
                let v = (2.0 * 0.7 * (d - 8.0).max(0.0)).sqrt().min(CRUISE);
                let slope = stop.h + 12.0 + (d - 30.0).max(0.0) * 0.14;
                if d < 1200.0 {
                    if let Some((pp, _, true)) = env.player {
                        if (self.fr.local(pp) - stop.p).length() < 60.0 {
                            self.next_stop();
                        }
                    }
                }
                if d < 8.0 && self.v < 2.5 {
                    self.phase = Phase::Settle;
                    self.t = 0.0;
                }
                // (Over the roofs and trees on the way in; the last 80 m down steeply.)
                (ang(to), v, slope.min(cruise_h).max(if d > 80.0 { self.gh + 30.0 } else { stop.h + 12.0 }))
            }
            (What::Exit, _) => {
                if d < 500.0 {
                    self.gone = true;
                }
                (ang(to), CRUISE, cruise_h + 50.0)
            }
        };
        if self.avoid.0 > 0.0 {
            want = self.avoid.1;
            h_to = self.h + self.avoid.2 * 150.0;
            v_to = v_to.max(30.0);
        }
        let avoiding = self.avoid.0 > 0.0;
        let err = wrap(want - self.hdg);
        // Slower while it points away (a tight turn onto the pad, not circling it).
        v_to *= 0.35 + 0.65 * err.cos().max(0.0);
        let max_w = if self.v > 20.0 { G * (if avoiding { 45f32 } else { 25.0 }).to_radians().tan() / self.v } else { 0.35 };
        let w = (err * 0.6).clamp(-max_w, max_w);
        self.hdg = wrap(self.hdg + w * dt);
        let bank = (w * self.v / G).atan();
        self.bank += (bank - self.bank) * (dt * 2.0).min(1.0);
        let v0 = self.v;
        self.v += (v_to - self.v).clamp(-1.1 * dt, 1.8 * dt);
        let acc = if dt > 0.0 { (self.v - v0) / dt } else { 0.0 };
        let mut want_vs = ((h_to - self.h) * 0.25).clamp(if avoiding { -10.0 } else { -6.0 }, if avoiding { 10.0 } else { 7.0 });
        if self.h < self.gh + 60.0 && !(stop.what == What::Land && d < 400.0) {
            want_vs = want_vs.max(3.0);
        }
        self.vs += (want_vs - self.vs) * dt.min(1.0);
        self.h += self.vs * dt;
        // (Close in, it moves straight for the pad, crabbing if it must.)
        let track = if stop.what == What::Land && d < 60.0 && d > 0.1 { to / d } else { dirv(self.hdg) };
        self.p += track * self.v * dt;
        // Nose down to go fast and to speed up, up to slow down.
        let pitch = (-0.075 * self.v / CRUISE - 0.06 * acc).clamp(-0.2, 0.18);
        self.pitch += (pitch - self.pitch) * (dt * 1.5).min(1.0);
    }
}

// ------------------------------------------------------------------ all of them

#[derive(Default)]
pub struct Helis {
    loader: Option<Loader>,
    places: Places,
    at: Option<(DVec3, f64)>,
    list: Vec<Heli>,
    time: f64,
    frame: u64,
    next_t: f64,
    next_id: u32,
    rng: u64,
    /// --heli-view: a kind wanted in view at once (0 an ambulance coming in to land, 1 police orbiting, 2 an ambulance lifting off)
    pub force: Option<i32>,
    /// this frame: drawn, pieces, nearest (m)
    pub drawn: (usize, usize),
    pub nearest: f64,
}

impl Helis {
    pub fn with_force(force: Option<i32>) -> Self {
        Helis { force, ..Default::default() }
    }

    fn rand(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        (self.rng >> 40) as f32 / (1u64 << 24) as f32
    }

    pub fn count(&self) -> usize {
        self.list.len()
    }

    /// For the log: the places known, and who is doing what.
    pub fn summary(&self) -> String {
        let pads = self.places.hospitals.iter().filter(|h| h.pad).count();
        let who: Vec<String> = self.list.iter().map(|h| format!("{:?} {:?} stop {}/{} ({:.0} m, {:.0} m/s, {:.0} m up)", h.kind, h.phase, h.stage, h.n_plan, h.dist, h.v, h.h - h.gh)).collect();
        format!("{} hospitals ({pads} with pads), {} road points, {} towns; {}", self.places.hospitals.len(), self.places.roads.len(), self.places.towns.len(), who.join(", "))
    }

    /// The nearest of a kind (0 an ambulance, 1 police, else any): where, which way it faces.
    pub fn view_target(&self, kind: i32, from: DVec3) -> Option<(DVec3, DVec3)> {
        let h = self.list.iter().filter(|h| match kind { 0 | 2 => h.kind == Kind::Ambulance, 1 => h.kind == Kind::Police, _ => true }).min_by(|a, b| a.world().distance(from).total_cmp(&b.world().distance(from)))?;
        Some((h.fr.world(h.p, h.h as f64 + 1.8), h.fr.dir3(dirv(h.hdg).extend(0.0))))
    }

    /// Reads the places round the camera, sends new helicopters out now and
    /// then, and moves them on (`dt` game seconds, 0 while paused).
    pub fn step(&mut self, dt: f64, cam: DVec3, level: Level, src: &Arc<Sources>, env: &Env) {
        let cap = caps(level);
        if cap.n == 0 {
            self.list.clear();
            self.at = None;
            return;
        }
        if self.rng == 0 {
            self.rng = 0x9E37_79B9_7F4A_7C15 ^ (cam.x.to_bits() ^ cam.y.to_bits().rotate_left(21));
            self.next_t = if self.force.is_some() { 3.0 } else { 40.0 + 80.0 * self.rand() as f64 };
        }
        self.frame += 1;
        self.time += dt;
        // The places round the camera, asked for again when it has moved a good way.
        if self.at.is_none_or(|(p, r)| p.distance(cam) > 3000.0 || r != cap.reach) {
            let (lat, lon, _) = geo::pos_to_lla(cam);
            let c = TileId::at(lat, lon, Z);
            let w = c.width_m();
            let k = (cap.reach / w).ceil() as i64 + 1;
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
                    if (geo::lla_to_pos(la, lo, 0.0) - cam).length() < cap.reach + 0.75 * w {
                        tiles.push(id);
                    }
                }
            }
            // (Nearest first: the thread reads them in this order.)
            tiles.sort_by_key(|t| (t.x as i64 - c.x as i64).abs().max((t.y as i64 - c.y as i64).abs()));
            self.loader.get_or_insert_with(|| Loader::start(src.clone())).ask.send(tiles).ok();
            self.at = Some((cam, cap.reach));
        }
        if let Some(l) = &self.loader {
            if let Some(p) = l.got.try_iter().last() {
                self.places = p;
            }
        }
        // Someone new, now and then (looked at every ten seconds while none fits).
        if self.time >= self.next_t && self.list.len() < cap.n && dt > 0.0 {
            self.next_t = self.time + if self.force.is_some() { 1.0 } else { 10.0 };
            if self.spawn(cam, &cap, env) {
                self.next_t = self.time + if self.force.is_some() { 1e9 } else { 180.0 + 360.0 * self.rand() as f64 };
            }
        }
        // Everyone moves (those far off less often).
        let n = self.list.len();
        for i in 0..n {
            let h = &mut self.list[i];
            h.dist = (h.world() - cam).length();
            h.acc += dt as f32;
            let every = if h.dist < 3000.0 { 1 } else { 4 };
            if (self.frame + i as u64) % every != 0 || dt <= 0.0 {
                continue;
            }
            let step = h.acc.min(0.5);
            h.acc = 0.0;
            h.step(step, env);
            // Away out of range at the end of its round, or left far behind.
            if (h.stage >= h.n_plan || h.stop().what == What::Exit) && h.dist > cap.reach + 2000.0 || h.dist > 2.0 * cap.reach + 5000.0 {
                h.gone = true;
            }
        }
        self.list.retain(|h| !h.gone);
    }

    /// A new helicopter's round; false if none fits now.
    fn spawn(&mut self, cam: DVec3, cap: &Caps, env: &Env) -> bool {
        let force = self.force;
        let player = env.player.map(|p| (p.0, p.1));
        // Clear of the player and of where they will be in a minute and a half.
        let clear = |a: DVec3, b: DVec3, m: f64| -> bool {
            let Some((pp, pv)) = player else { return true };
            if force.is_some() {
                return true;
            }
            [pp, pp + pv * 90.0].iter().all(|q| {
                let ab = b - a;
                let t = ((*q - a).dot(ab) / ab.length_squared().max(1.0)).clamp(0.0, 1.0);
                (a + ab * t - *q).length() > m
            })
        };
        let far_from_player = |p: DVec3, m: f64| force.is_some() || player.is_none_or(|(pp, _)| (pp - p).length() > m);
        let near_cam = |la: f64, lo: f64, lo_m: f64, hi_m: f64| {
            let d = (geo::lla_to_pos(la, lo, 0.0) - cam).length();
            d > lo_m && d < hi_m
        };
        let kind = match force {
            Some(1) => Kind::Police,
            Some(_) => Kind::Ambulance,
            None => if self.rand() < 0.4 || self.places.hospitals.is_empty() { Kind::Police } else { Kind::Ambulance },
        };
        let reach = cap.reach;
        // A landing place: its point, height, and whether it will do.
        let land = |la: f64, lo: f64, roof_ok: bool| -> Option<(DVec3, f32)> {
            let (h, water, roof) = (env.spot)(la, lo)?;
            if water || (roof && !roof_ok) {
                return None;
            }
            Some((geo::lla_to_pos(la, lo, h), h as f32))
        };
        let mut stops: Vec<(DVec3, f32, What, f32)> = Vec::with_capacity(4);
        let mut start_down = false;
        match kind {
            Kind::Ambulance => {
                let mut hs: Vec<Hospital> = self.places.hospitals.iter().copied().filter(|h| near_cam(h.lat, h.lon, 0.0, reach * 0.9)).collect();
                // (The hospitals with a pad, where there are any.)
                if hs.iter().any(|h| h.pad) {
                    hs.retain(|h| h.pad);
                }
                // An incident: in a field beside a road out in the country, 30-45 m off it.
                let cands: Vec<RoadPt> = self.places.roads.iter().copied().filter(|r| r.field != 0 && near_cam(r.lat, r.lon, 1500.0, reach * 0.8)).collect();
                let mut incident = None;
                for _ in 0..12 {
                    if cands.is_empty() {
                        break;
                    }
                    let r = cands[(self.rand() * cands.len() as f32) as usize % cands.len()];
                    let off = (30.0 + 12.0 * self.rand()) as f64 * r.field as f64;
                    let (e, n, _) = geo::enu(geo::lla_to_pos(r.lat, r.lon, 0.0));
                    let p = geo::lla_to_pos(r.lat, r.lon, 0.0) + (e * (r.hdg as f64).cos() - n * (r.hdg as f64).sin()) * off;
                    let (la, lo, _) = geo::pos_to_lla(p);
                    // (Open ground: no building or water within 25 m.)
                    let (e2, n2, _) = geo::enu(p);
                    let open = [e2, -e2, n2, -n2, (e2 + n2) * 0.7, (e2 - n2) * 0.7, (n2 - e2) * 0.7, -(e2 + n2) * 0.7].iter().all(|d| {
                        let (la2, lo2, _) = geo::pos_to_lla(p + *d * 25.0);
                        (env.spot)(la2, lo2).is_some_and(|x| !x.1 && !x.2)
                    });
                    if let Some(x) = land(la, lo, false).filter(|x| open && far_from_player(x.0, 2000.0)) {
                        incident = Some(x);
                        break;
                    }
                }
                let hosp = |me: &mut Self, avoid: Option<DVec3>| -> Option<(DVec3, f32)> {
                    for _ in 0..6 {
                        if hs.is_empty() {
                            return None;
                        }
                        let h = hs[(me.rand() * hs.len() as f32) as usize % hs.len()];
                        if let Some(x) = land(h.lat, h.lon, true).filter(|x| far_from_player(x.0, 800.0) && avoid.is_none_or(|a| (a - x.0).length() > 1500.0)) {
                            return Some(x);
                        }
                    }
                    None
                };
                let h1 = hosp(self, None);
                let r = self.rand();
                match (h1, incident) {
                    // From a hospital out to an incident and back.
                    (Some(h), Some(i)) if r < 0.35 || force == Some(2) => {
                        start_down = true;
                        stops.push((h.0, h.1, What::Land, 60.0 + 120.0 * self.rand()));
                        stops.push((i.0, i.1, What::Land, 240.0 + 240.0 * self.rand()));
                        stops.push((h.0, h.1, What::Land, 200.0 + 100.0 * self.rand()));
                    }
                    // In to an incident, then to a hospital.
                    (Some(h), Some(i)) if r < 0.8 => {
                        stops.push((i.0, i.1, What::Land, 240.0 + 240.0 * self.rand()));
                        stops.push((h.0, h.1, What::Land, 200.0 + 100.0 * self.rand()));
                    }
                    // A patient brought in from further away.
                    (Some(h), _) => stops.push((h.0, h.1, What::Land, 200.0 + 100.0 * self.rand())),
                    (None, Some(i)) => stops.push((i.0, i.1, What::Land, 240.0 + 240.0 * self.rand())),
                    (None, None) => return false,
                }
                if force == Some(2) && !start_down {
                    return false;
                }
            }
            Kind::Police => {
                // Over a town, or a motorway; then perhaps a second.
                for _ in 0..2 {
                    let mw: Vec<(f64, f64)> = self.places.roads.iter().filter(|r| r.motorway).map(|r| (r.lat, r.lon)).collect();
                    let pick = if (self.rand() < 0.5 && !self.places.towns.is_empty()) || mw.is_empty() { &self.places.towns } else { &mw };
                    let ok: Vec<(f64, f64)> = pick.iter().copied().filter(|p| near_cam(p.0, p.1, if force.is_some() { 0.0 } else { 2500.0 }, reach * 0.8)).collect();
                    if ok.is_empty() {
                        break;
                    }
                    let (la, lo) = ok[(self.rand() * ok.len() as f32) as usize % ok.len()];
                    let Some((g, _, _)) = (env.spot)(la, lo) else { continue };
                    let p = geo::lla_to_pos(la, lo, g);
                    if !far_from_player(p, 2500.0) {
                        continue;
                    }
                    stops.push((p, g as f32, What::Orbit, 180.0 + 180.0 * self.rand()));
                    if self.rand() < 0.6 {
                        break;
                    }
                }
                if stops.is_empty() {
                    return false;
                }
            }
        }
        // Where it comes from: the edge of range on a line clear of the player, or the hospital.
        let first = stops[0].0;
        let up_c = cam.normalize();
        let (start, hdg_from) = if start_down {
            (first, None)
        } else {
            let mut found = None;
            for _ in 0..10 {
                let a = self.rand() as f64 * std::f64::consts::TAU;
                let (e, n, _) = geo::enu(cam);
                let dist = if force.is_some() { 2500.0 } else { reach * 0.95 };
                let base = if force.is_some() { first } else { cam };
                let s = base + (e * a.sin() + n * a.cos()) * dist;
                let s = s.normalize() * first.length();
                if clear(s, first, 1500.0) && far_from_player(s, 3000.0) {
                    found = Some(s);
                    break;
                }
            }
            let Some(s) = found else { return false };
            (s, Some(first))
        };
        // Then away, out past the edge of range, away from the camera.
        let last = stops.last().map_or(first, |s| s.0);
        let mut out_dir = (last - cam).normalize_or_zero();
        out_dir = (out_dir - up_c * out_dir.dot(up_c)).normalize_or(geo::enu(cam).0);
        let exit = last + out_dir * (reach + 6000.0);
        if !clear(last, exit, 1500.0) {
            let (e, _, _) = geo::enu(last);
            stops.push((last + e * (reach + 6000.0), 0.0, What::Exit, 0.0));
        } else {
            stops.push((exit, 0.0, What::Exit, 0.0));
        }
        let (sla, slo, _) = geo::pos_to_lla(start);
        let fr = Frame::at(sla, slo);
        let mut plan = [NO_STOP; 4];
        let n_plan = stops.len().min(4);
        for (k, s) in stops.iter().take(4).enumerate() {
            let (gh, h) = match s.2 {
                What::Orbit => (s.1, s.1 + 330.0 + 60.0 * self.rand()),
                What::Exit => (0.0, 0.0),
                What::Land => (s.1, s.1),
            };
            plan[k] = Stop { p: fr.local(s.0), h, gh, what: s.2, hold: s.3 };
        }
        let gh0 = plan[0].gh.max(stops[0].1);
        self.next_id = self.next_id.wrapping_add(1).max(1);
        let livery = match kind {
            Kind::Ambulance => if self.rand() < 0.6 { 0 } else { 1 },
            Kind::Police => if self.rand() < 0.5 { 2 } else { 3 },
        };
        let p0 = fr.local(start);
        let hdg = hdg_from.map_or(self.rand() * TAU, |f| ang(fr.local(f) - p0));
        let (h, phase, rpm, v, t) = if start_down {
            // On the pad, the rotor still or just stopped.
            (plan[0].h, Phase::Down, 0.0, 0.0, if force.is_some() { plan[0].hold - 45.0 } else { 0.0 })
        } else {
            (gh0 + 300.0, Phase::Fly, 1.0, CRUISE, 0.0)
        };
        let rotor = self.rand() * TAU;
        self.list.push(Heli { id: self.next_id, kind, livery, fr, p: p0, h, hdg, v, vs: 0.0, bank: 0.0, pitch: 0.0, rpm, rotor, phase, t, plan, n_plan, stage: 0, gh: gh0, gh_t: 0.0, avoid: (0.0, 0.0, 0.0), acc: 0.0, dist: 0.0, gone: false });
        log::info!("helicopter: {kind:?} out ({} stops, {:.0} m from the camera{})", n_plan, (start - cam).length(), if start_down { ", on the pad" } else { "" });
        true
    }

    /// The helicopters in view as instanced solids, their lights, and at
    /// night their landing lights and searchlights on the ground (`floods`,
    /// world.rs `flood_globals`: distance, lamp relative to the camera, beam,
    /// intensity, cosine of the beam's half-angle).
    #[allow(clippy::type_complexity, clippy::too_many_arguments)]
    pub fn instances(&mut self, cam: DVec3, level: Level, night: bool, visible: &dyn Fn(DVec3, f64) -> bool, out: &mut Vec<(u32, Inst)>, lights: &mut Vec<Light>, floods: &mut Vec<(f64, DVec3, Vec3, f32, f32)>) {
        let cap = caps(level);
        self.drawn = (0, 0);
        self.nearest = f64::INFINITY;
        let before = out.len();
        for hl in &self.list {
            let w = hl.world();
            let rel = w - cam;
            let d = rel.length();
            self.nearest = self.nearest.min(d);
            if d > cap.lights {
                continue;
            }
            let (f, r, u) = hl.axes();
            let (fw, rw, uw) = (hl.fr.dir3(f).as_vec3(), hl.fr.dir3(r).as_vec3(), hl.fr.dir3(u).as_vec3());
            let relf = rel.as_vec3();
            let at = |q: [f32; 3]| relf + rw * q[0] + uw * q[1] - fw * q[2];
            let stop = hl.stop();
            let airborne = hl.phase != Phase::Down && hl.phase != Phase::Spool;
            let running = hl.rpm > 0.3;
            if lights.len() + 8 < crate::render::MAX_DYN_LIGHTS && (running || airborne) {
                let ph = (hl.id.wrapping_mul(53) % 255) as u8;
                let mut l = |q: [f32; 3], inten: f32, col: [u8; 3], dir: Vec3, spread: f32, fx: [u8; 4]| lights.push(Light { pos: at(q).into(), inten, dir: dir.into(), spread, col: [col[0], col[1], col[2], 0], fx });
                let steady = [0, 0, 255, 1];
                let nav = models::NAV;
                l([-nav[0], nav[1], nav[2]], 30.0, L_RED, Vec3::ZERO, 0.0, steady);
                l([nav[0], nav[1], nav[2]], 30.0, L_GREEN, Vec3::ZERO, 0.0, steady);
                l(models::TAIL, 18.0, L_WHITE, Vec3::ZERO, 0.0, steady);
                // The anti-collision beacons: red, flashing, above and below.
                l(models::BEACON_TOP, 110.0, L_RED, Vec3::ZERO, 0.0, [10, ph, 30, 1]);
                l(models::BEACON_LOW, 110.0, L_RED, Vec3::ZERO, 0.0, [10, ph.wrapping_add(128), 30, 1]);
                if night {
                    let lamp = at(models::LANDING);
                    let landing = match hl.phase {
                        Phase::Lift | Phase::Settle | Phase::Spool => true,
                        Phase::Fly => stop.what == What::Land && (hl.fr.world(stop.p, 0.0) - hl.fr.world(hl.p, 0.0)).length() < 1500.0 || hl.h - hl.gh < 120.0,
                        _ => false,
                    };
                    if landing {
                        // Forward and down, as the landing light is set.
                        let dir = (fw * 0.55 - uw * 0.84).normalize();
                        l(models::LANDING, 2500.0, L_WHITE, dir, 0.86, [0, 0, 255, 1]);
                        if d < 3000.0 {
                            // Some 3e5 cd (the apron floodlights' units: 1e5 cd is 191).
                            floods.push((d, lamp.as_dvec3(), dir, 570.0, 0.9));
                        }
                    }
                    if hl.phase == Phase::Orbit && hl.kind == Kind::Police {
                        // The searchlight on what it circles (a 5e6 cd beam, some 8 degrees across).
                        let target = hl.fr.world(stop.p, stop.gh as f64) - cam;
                        let dir = (target.as_vec3() - lamp).normalize_or(-uw);
                        l(models::LANDING, 6000.0, L_WHITE, dir, 0.97, [0, 0, 255, 1]);
                        if d < 3000.0 {
                            floods.push((d, lamp.as_dvec3(), dir, 9500.0, 0.99));
                        }
                    }
                }
            }
            if d > cap.far || !visible(rel, 8.0) {
                continue;
            }
            let basis = Mat4::from_cols(rw.extend(0.0), uw.extend(0.0), (-fw).extend(0.0), relf.extend(1.0));
            let col = LIVERY[hl.livery as usize % LIVERY.len()];
            let tint = [col[0], col[1], col[2], 0.0];
            let near = d < cap.near;
            out.push((BASE + if near { models::BODY } else { models::BODY_FAR }, inst(basis, tint)));
            self.drawn.0 += 1;
            if near {
                let hub = models::HUB;
                // (The disc tilts a little forward with the speed.)
                let m = basis * Mat4::from_translation(Vec3::new(hub[0], hub[1], hub[2])) * Mat4::from_rotation_x(-0.04 * hl.v / CRUISE) * Mat4::from_rotation_y(-hl.rotor);
                out.push((BASE + models::ROTOR, inst(m, [0.0; 4])));
            }
        }
        self.drawn.1 = out.len() - before;
    }
}

fn inst(m: Mat4, tint: [f32; 4]) -> Inst {
    let c = m.to_cols_array_2d();
    Inst { m: [[c[0][0], c[1][0], c[2][0], c[3][0]], [c[0][1], c[1][1], c[2][1], c[3][1]], [c[0][2], c[1][2], c[2][2], c[3][2]]], tint, ext: [0.0; 4] }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::PI;

    fn flat(_: f64, _: f64) -> Option<(f64, bool, bool)> {
        Some((50.0, false, false))
    }

    fn heli(plan: &[Stop], phase: Phase) -> Heli {
        let fr = Frame::at(0.85, 0.04);
        let mut p = [NO_STOP; 4];
        p[..plan.len()].copy_from_slice(plan);
        Heli { id: 1, kind: Kind::Ambulance, livery: 0, fr, p: Vec2::new(-6000.0, 0.0), h: 350.0, hdg: PI / 2.0, v: CRUISE, vs: 0.0, bank: 0.0, pitch: 0.0, rpm: 1.0, rotor: 0.0, phase, t: 0.0, plan: p, n_plan: plan.len(), stage: 0, gh: 50.0, gh_t: 0.0, avoid: (0.0, 0.0, 0.0), acc: 0.0, dist: 0.0, gone: false }
    }

    /// `HELI=48.85,2.35 cargo test --release helis_probe -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn helis_probe() {
        let cache = dirs::cache_dir().unwrap().join("fablegame");
        let src = Sources::new(crate::fetch::Fetcher::new(cache, false), String::new());
        let v: Vec<f64> = std::env::var("HELI").unwrap_or("48.85,2.35".into()).split(',').filter_map(|x| x.parse().ok()).collect();
        let c = TileId::at(v[0].to_radians(), v[1].to_radians(), Z);
        let mut tiles = Vec::new();
        for dy in -3i64..=3 {
            for dx in -3i64..=3 {
                tiles.push(Arc::new(read_tile(&src, TileId::new(Z, (c.x as i64 + dx) as u32, (c.y as i64 + dy) as u32))));
            }
        }
        let p = gather(&tiles);
        println!("{} hospitals ({} pads), {} roads ({} motorway, {} beside fields), {} towns", p.hospitals.len(), p.hospitals.iter().filter(|h| h.pad).count(), p.roads.len(), p.roads.iter().filter(|r| r.motorway).count(), p.roads.iter().filter(|r| r.field != 0).count(), p.towns.len());
        for h in &p.hospitals {
            println!("  {:.5},{:.5} pad {}", h.lat.to_degrees(), h.lon.to_degrees(), h.pad);
        }
    }

    #[test]
    fn an_ambulance_lands_takes_off_and_leaves() {
        let env = Env { player: None, spot: &flat };
        let pad = Stop { p: Vec2::new(0.0, 0.0), h: 50.0, gh: 50.0, what: What::Land, hold: 200.0 };
        let exit = Stop { p: Vec2::new(0.0, 20_000.0), h: 0.0, gh: 0.0, what: What::Exit, hold: 0.0 };
        let mut h = heli(&[pad, exit], Phase::Fly);
        let mut landed_at = None;
        let mut max_v_low: f32 = 0.0;
        for k in 0..20_000 {
            h.step(0.05, &env);
            if h.h - 50.0 < 30.0 && h.phase == Phase::Fly && h.stage == 0 {
                max_v_low = max_v_low.max(h.v);
            }
            if h.phase == Phase::Down && landed_at.is_none() {
                landed_at = Some(k as f32 * 0.05);
                assert!(h.p.length() < 3.0, "{:?}", h.p);
            }
            if h.stage == 1 && h.phase == Phase::Fly && h.h > 300.0 {
                break;
            }
        }
        let t = landed_at.expect("never landed");
        // 6 km in at 130 kt and a slow approach: some two to five minutes.
        assert!(t > 100.0 && t < 300.0, "{t}");
        // Slow and steady near the ground.
        assert!(max_v_low < 18.0, "{max_v_low}");
        assert_eq!(h.stage, 1);
    }

    #[test]
    fn police_orbit_and_move_on() {
        let env = Env { player: None, spot: &flat };
        let o = Stop { p: Vec2::new(0.0, 0.0), h: 400.0, gh: 50.0, what: What::Orbit, hold: 200.0 };
        let exit = Stop { p: Vec2::new(0.0, 20_000.0), h: 0.0, gh: 0.0, what: What::Exit, hold: 0.0 };
        let mut h = heli(&[o, exit], Phase::Fly);
        let mut r_max: f32 = 0.0;
        let mut orbiting = 0;
        for _ in 0..12_000 {
            h.step(0.05, &env);
            if h.phase == Phase::Orbit {
                orbiting += 1;
                if h.t > 60.0 {
                    r_max = r_max.max(h.p.length());
                }
            }
        }
        assert!(orbiting > 3000, "{orbiting}");
        assert!(r_max < 900.0, "{r_max}");
        assert_eq!(h.stage, 1);
    }

    #[test]
    fn closing_on_the_player_it_turns_away() {
        let fr = Frame::at(0.85, 0.04);
        let pp = fr.world(Vec2::new(-4500.0, 0.0), 350.0);
        let env = Env { player: Some((pp, DVec3::ZERO, false)), spot: &flat };
        let exit = Stop { p: Vec2::new(20_000.0, 0.0), h: 0.0, gh: 0.0, what: What::Exit, hold: 0.0 };
        let mut h = heli(&[exit], Phase::Fly);
        let mut closest = f64::MAX;
        for _ in 0..1000 {
            h.step(0.05, &env);
            closest = closest.min((h.world() - pp).length());
        }
        assert!(closest > 150.0, "{closest}");
    }
}
