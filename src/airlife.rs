//! Life at the small airfields round the camera: light aircraft flying
//! circuits, gliders launched on the winch or behind a tug and thermalling
//! on sunny days, parachutists under their canopies over the drop zones,
//! crop dusters working the fields in summer. Airport traffic (traffic.rs)
//! is the airliners at the stands and on the runways of the bigger fields;
//! this is the grass strips and GA aerodromes.
//!
//! Each field (sites.rs) is read from the airport database and the map:
//! its runways, what it is used for (by its name where that says so, else
//! made up, see sites.rs), and open ground round it to park on. How busy it
//! is comes from the place, the day and the hour, and the weather (nobody
//! flies circuits in rain or a gale, gliders need the sun to soar,
//! parachutists a fair sky, crop dusters calm summer air), the numbers on a
//! given day chosen from the field and the date, so the same day looks the
//! same each time it is flown. The runway in use follows the wind as the
//! airport traffic's does.
//!
//! Circuit traffic (fly.rs) flies left-hand circuits at 300 m (1000 ft)
//! above the field, keeping its spacing: it extends the downwind leg (and,
//! extended far enough, makes a 360) while someone is ahead of it on base
//! or final, the player included, goes round if the runway is not free,
//! holds short while anyone is landing, and turns away from an aircraft
//! coming close (the player's too). The airport traffic's arrivals at the
//! same field are given way to. Touch-and-goes, then a full stop and taxi
//! back to a place on the grass, or away out of the circuit; others join
//! from outside at 45 degrees to the downwind leg.
//!
//! Gliders are winched to about 400 m (the cable drawn, falling back to the
//! winch after release) or towed to 600 m behind a tug, then circle in the
//! weather's thermals (weather.rs `thermal`, which the buzzards use too)
//! and come back to land in their own lower circuit with the airbrakes out,
//! to be pushed back to the launch point. With no thermals they fly a
//! circuit and land. The jump ship climbs to 3800 m in a wide spiral round
//! the drop zone, runs in upwind over it, the jumpers leave in a stream,
//! fall for most of a minute, open their canopies at about 900 m and fly a
//! landing pattern to the landing area beside the runway, into the wind,
//! while the ship spirals down to land and load again, every half hour or
//! so. Crop dusters fly passes 3 to 4 m over a field of the map's
//! farmland, spraying, a swath further over each time, pulling up and
//! turning back at the ends.
//!
//! Levels of detail (`caps`): within a few hundred metres the circuit's
//! high- and low-winged aircraft are the game's own C172 and DR400 where
//! that model is loaded already (game/airlife.rs, as the other players are
//! drawn; loading one just for this would stall a frame), then the models of
//! models.rs near and far, then only their lights at dusk; parachutists are
//! the people of the balloon baskets under a canopy. Aircraft far from the
//! camera are moved on less often. All liveries and colours are made up.
//!
//! No collisions: as the airport traffic, these aircraft are not solid.

pub mod fly;
pub mod models;
pub mod sites;

use crate::airfield::{Light, L_GREEN, L_RED, L_STROBE, L_WHITE};
use crate::airports::Db;
use crate::geo;
use crate::graphics::Level;
use crate::render::{Inst, MeshVertex};
use crate::sources::Sources;
use fly::{ang, dirv, ss, wrap, Craft, Frame, Leg, Pattern, Role, Ty};
use glam::{DQuat, DVec3, Mat3, Mat4, Vec2, Vec3};
use sites::{hash, unit, Launch, Roles, SiteData};
use std::sync::Arc;

/// The first mesh id of the airfield life among the instanced solids (game/setup.rs `solids`).
pub const BASE: u32 = crate::trains::BASE + crate::trains::models::N_MESHES;

pub fn models() -> Vec<(Vec<MeshVertex>, Vec<u32>)> {
    models::build()
}

/// What the setting allows: aircraft and parachutists at most, the fields
/// looked at within `reach`, how many; how far the game's own models are
/// drawn, the near models, the far ones, and the lights.
#[derive(Clone, Copy, Debug)]
pub struct Caps {
    pub craft: usize,
    pub jumpers: usize,
    pub reach: f64,
    pub sites: usize,
    pub full: f64,
    pub near: f64,
    pub far: f64,
    pub lights: f64,
    /// share of a field's usual traffic
    pub busy: f32,
}

pub fn caps(level: Level) -> Caps {
    match level {
        Level::Off => Caps { craft: 0, jumpers: 0, reach: 0.0, sites: 0, full: 0.0, near: 0.0, far: 0.0, lights: 0.0, busy: 0.0 },
        Level::Low => Caps { craft: 10, jumpers: 6, reach: 9000.0, sites: 3, full: 0.0, near: 500.0, far: 5000.0, lights: 9000.0, busy: 0.55 },
        Level::Medium => Caps { craft: 24, jumpers: 12, reach: 13_000.0, sites: 5, full: 300.0, near: 900.0, far: 7000.0, lights: 13_000.0, busy: 0.8 },
        Level::High | Level::Ultra => Caps { craft: 40, jumpers: 20, reach: 18_000.0, sites: 8, full: 450.0, near: 1300.0, far: 9000.0, lights: 18_000.0, busy: 1.0 },
    }
}

/// Body colours (linear): mostly white, some cream, a few bold.
const BODY: [[f32; 3]; 10] = [[0.82, 0.82, 0.8], [0.82, 0.82, 0.8], [0.82, 0.82, 0.8], [0.8, 0.76, 0.62], [0.82, 0.82, 0.8], [0.6, 0.08, 0.05], [0.05, 0.12, 0.35], [0.82, 0.82, 0.8], [0.72, 0.72, 0.7], [0.12, 0.3, 0.12]];
/// Crop dusters' yellow and the tugs' colours.
const AG_BODY: [[f32; 3]; 4] = [[0.75, 0.52, 0.02], [0.75, 0.52, 0.02], [0.62, 0.05, 0.03], [0.82, 0.82, 0.8]];
/// Canopies: bright, as parachutes are.
const CANOPY: [[f32; 3]; 8] = [[0.7, 0.04, 0.03], [0.04, 0.12, 0.6], [0.8, 0.55, 0.02], [0.05, 0.4, 0.08], [0.8, 0.25, 0.02], [0.35, 0.05, 0.45], [0.03, 0.03, 0.04], [0.05, 0.45, 0.6]];

// ------------------------------------------------------------------- inputs

/// The player's aircraft, to keep clear of and give way to.
#[derive(Clone, Copy, Debug)]
pub struct Player {
    pub pos: DVec3,
    pub vel: DVec3,
    pub ground: bool,
}

/// The airport traffic (traffic.rs) at a field: its runway in use, someone
/// on the runway, and how far out its nearest arrival on final is (m).
#[derive(Clone, Copy, Debug, Default)]
pub struct Others {
    pub active: Option<(usize, usize)>,
    pub on_runway: bool,
    pub final_at: Option<f32>,
}

/// What the airfield life needs from the world.
pub struct Env<'a> {
    pub utc: f64,
    pub doy: f64,
    /// surface wind: where it blows from (degrees) and how hard (m/s)
    pub wind_from: f32,
    pub wind: f32,
    pub rain: f32,
    pub storms: f32,
    pub clouds: f32,
    /// the sun's direction (planet frame)
    pub sun: DVec3,
    /// thermal lift (m/s) at a point `agl` metres up
    pub thermal: &'a dyn Fn(DVec3, f64) -> f64,
    /// the ground's height at (lat, lon) radians, where loaded
    pub ground: &'a dyn Fn(f64, f64) -> Option<f64>,
    pub player: Option<Player>,
    /// the airport traffic at a field (by its database index)
    pub others: &'a dyn Fn(u32) -> Option<Others>,
}

impl Env<'_> {
    /// Where the wind blows to (east, north), m/s.
    fn wind_to(&self) -> Vec2 {
        let a = (self.wind_from + 180.0).to_radians();
        Vec2::new(a.sin(), a.cos()) * self.wind
    }
    fn weather(&self) -> f32 {
        (1.0 - ss(0.05, 0.3, self.rain)) * (1.0 - ss(0.1, 0.4, self.storms)) * (1.0 - ss(9.0, 14.0, self.wind)) * (1.0 - 0.5 * ss(0.75, 0.98, self.clouds))
    }
}

/// How much flying a place sees by the season (1 in midsummer; the tropics all year).
fn season(doy: f64, lat: f64) -> f32 {
    let peak = if lat >= 0.0 { 196.0 } else { 15.0 };
    let summer = (0.5 + 0.5 * (std::f64::consts::TAU * (doy - peak) / 365.25).cos()) as f32;
    let tropic = 1.0 - ss(18.0, 30.0, lat.abs() as f32);
    summer + (1.0 - summer) * tropic
}

// -------------------------------------------------------------------- sites

/// A winch cable: where its free end is, how high, and the glider on it.
#[derive(Clone, Copy, Debug)]
struct Cable {
    end: Vec2,
    h: f32,
    glider: Option<u32>,
}

struct Site {
    idx: u32,
    data: Box<SiteData>,
    fr: Frame,
    roles: Roles,
    seed: u64,
    lat: f64,
    lon: f64,
    pat: Option<Pattern>,
    /// parking places on the grass (place, heading) and which are taken
    parking: Vec<(Vec2, f32)>,
    taken: Vec<bool>,
    /// aircraft only parked (where the airport traffic parks none)
    statics: Vec<(Vec2, f32, Ty, u8)>,
    /// the gliders' launch line, the tug's place, the drop zone's landing area, the winch
    queue: Vec<(Vec2, f32)>,
    tug_at: Option<(Vec2, f32)>,
    dz: Option<Vec2>,
    load_at: Option<(Vec2, f32)>,
    winch: Option<Vec2>,
    cable: Option<Cable>,
    /// how busy now: circuits, gliding, parachuting (0..1)
    act: f32,
    glide: f32,
    para: f32,
    /// when the next one goes (game seconds)
    next_out: f64,
    next_launch: f64,
    next_jump: f64,
    started: bool,
}

/// A parachutist.
#[derive(Clone, Debug)]
pub struct Jumper {
    site: u32,
    fr: Frame,
    p: Vec2,
    /// the harness's height above the sphere
    h: f32,
    vel: Vec2,
    vs: f32,
    hdg: f32,
    bank: f32,
    /// 0 freefall, 1 opening, 2 under the canopy, 3 down
    phase: u8,
    t: f32,
    target: Vec2,
    open_at: f32,
    gh: f32,
    seed: u64,
}

/// A crop duster's patch of country: its key, and the field when found.
struct Patch {
    key: u64,
    /// its middle, planet frame
    at: DVec3,
    asked: bool,
    farm: Option<sites::Farm>,
    flying: bool,
}

/// One of the circuit's light aircraft near enough to be the game's own model.
#[derive(Clone, Copy, Debug)]
pub struct Full {
    pub id: u32,
    /// 0 the C172, 1 the DR400
    pub kind: u8,
    /// where its wheels touch (planet frame), its attitude (body: +x right, +y up, -z forward)
    pub pos: DVec3,
    pub rot: DQuat,
    pub flaps: f32,
    pub throttle: f32,
    pub ground: bool,
    pub dist: f64,
    pub landing_light: bool,
}

#[derive(Clone, Copy)]
struct Snap {
    site: u32,
    id: u32,
    leg: Leg,
    p: Vec2,
    h: f32,
    link: Option<u32>,
    role: Role,
}

#[derive(Default)]
pub struct AirLife {
    loader: Option<sites::Loader>,
    sites: Vec<Site>,
    asked: Vec<u32>,
    failed: Vec<u32>,
    scan_t: f64,
    crafts: Vec<Craft>,
    jumpers: Vec<Jumper>,
    patches: Vec<Patch>,
    next_id: u32,
    frame: u64,
    time: f64,
    day: Option<u32>,
    snap: Vec<Snap>,
    /// the aircraft near enough for the game's own models (game/airlife.rs), nearest first
    pub full: Vec<Full>,
    /// crop dusters spraying, for the contrail ribbons: (id, boom, velocity)
    pub spray: Vec<(u32, DVec3, DVec3)>,
    /// this frame: aircraft and parachutists drawn, instances, nearest (m)
    pub drawn: (usize, usize),
    pub nearest: f64,
    /// --airlife-view: a kind wanted in view (made to happen near the camera if it is not)
    pub force: Option<i32>,
    forced: Option<u32>,
    forced_patch: Option<u64>,
}

/// Seconds since the start of the year (UTC), for the schedules.
fn clock(utc: f64, doy: f64) -> f64 {
    doy.floor() * 86400.0 + utc * 3600.0
}

impl AirLife {
    /// With a kind wanted in view (--airlife-view).
    pub fn with_force(force: Option<i32>) -> Self {
        AirLife { force, ..Default::default() }
    }

    /// What everyone is doing, for the log: role and leg, how many, and the height of the first above its field.
    pub fn summary(&self, cam: DVec3) -> String {
        let mut seen: Vec<(Role, Leg, usize, f32)> = Vec::new();
        // (The field nearest the camera only, and the crop dusters.)
        let near = self.sites.iter().min_by(|a, b| (a.fr.origin - cam).length().total_cmp(&(b.fr.origin - cam).length()));
        for c in self.crafts.iter().filter(|c| near.is_none_or(|s| s.idx == c.site) || c.role == Role::Duster) {
            let h = c.h - self.sites.iter().find(|s| s.idx == c.site).and_then(|s| s.pat).map_or(c.gh, |p| p.ref_h);
            match seen.iter_mut().find(|x| x.0 == c.role && x.1 == c.leg) {
                Some(x) => x.2 += 1,
                None => seen.push((c.role, c.leg, 1, h)),
            }
        }
        let name = near.map_or("", |s| Db::get().apts[s.idx as usize].ident.as_str());
        format!("{name}: {}", seen.iter().map(|(r, l, n, h)| format!("{r:?}/{l:?} x{n} ({h:.0} m)")).collect::<Vec<_>>().join(", "))
    }

    pub fn count(&self) -> (usize, usize, usize) {
        (self.sites.len(), self.crafts.len(), self.jumpers.len())
    }

    fn id(&mut self) -> u32 {
        self.next_id = self.next_id.wrapping_add(1).max(1);
        self.next_id
    }

    /// Advances the airfield life by `dt` (0 while paused: then only placed).
    pub fn step(&mut self, dt: f64, cam: DVec3, level: Level, src: &Arc<Sources>, env: &Env) {
        let cap = caps(level);
        self.full.clear();
        self.spray.clear();
        if cap.craft == 0 {
            self.crafts.clear();
            self.jumpers.clear();
            self.sites.clear();
            self.asked.clear();
            return;
        }
        self.frame += 1;
        self.time += dt;
        let day = env.doy.floor() as u32;
        if self.day != Some(day) {
            // A new day: its own traffic.
            self.day = Some(day);
            self.crafts.clear();
            self.jumpers.clear();
            self.patches.clear();
            for s in &mut self.sites {
                s.started = false;
                s.cable = None;
            }
        }
        let loader = self.loader.get_or_insert_with(|| sites::Loader::start(src.clone()));
        while let Ok(g) = loader.got.try_recv() {
            match g {
                sites::Got::Site(i, Some(d)) => {
                    let a = &Db::get().apts[i as usize];
                    if let Some(roles) = sites::roles(i, a) {
                        let fr = Frame { origin: d.geo.origin, e: d.geo.e, n: d.geo.n, u: d.geo.u };
                        self.sites.push(Site { idx: i, data: d, fr, roles, seed: hash(i as u64 ^ 0xa1f1_e1d5), lat: a.lat, lon: a.lon, pat: None, parking: Vec::new(), taken: Vec::new(), statics: Vec::new(), queue: Vec::new(), tug_at: None, dz: None, load_at: None, winch: None, cable: None, act: 0.0, glide: 0.0, para: 0.0, next_out: 0.0, next_launch: 0.0, next_jump: 0.0, started: false });
                    }
                }
                sites::Got::Site(i, None) => self.failed.push(i),
                sites::Got::Farm(k, f) => {
                    if let Some(p) = self.patches.iter_mut().find(|p| p.key == k) {
                        p.farm = f;
                    }
                }
            }
        }
        let (clat, clon, _) = geo::pos_to_lla(cam);
        let (clat, clon) = (clat.to_degrees(), clon.to_degrees());
        // The fields within reach (looked for every few seconds).
        self.scan_t -= dt.max(0.016);
        if self.scan_t <= 0.0 {
            self.scan_t = 3.0;
            let db = Db::get();
            let mut n = 0;
            for (i, d) in db.near(clat, clon, cap.reach) {
                let a = &db.apts[i as usize];
                let Some(mut roles) = sites::roles(i, a) else { continue };
                if self.force.is_some_and(|k| (1..=4).contains(&k)) && n == 0 && self.forced.is_none_or(|f| f == i) {
                    self.forced = Some(i);
                    // (--airlife-view: the nearest field made a gliding site or a drop zone.)
                    roles.gliding = roles.gliding.or(Some(if self.force == Some(2) { Launch::Aerotow } else { Launch::Winch }));
                    roles.dropzone = roles.dropzone || matches!(self.force, Some(3) | Some(4));
                    if let Some(s) = self.sites.iter_mut().find(|s| s.idx == i) {
                        s.roles.gliding = s.roles.gliding.or(roles.gliding);
                        s.roles.dropzone = roles.dropzone;
                    }
                }
                if n >= cap.sites {
                    break;
                }
                n += 1;
                let _ = (d, roles);
                if !self.asked.contains(&i) {
                    self.asked.push(i);
                    loader.ask(sites::Ask::Site(i));
                }
            }
            // Fields left behind.
            let far = cap.reach + 5000.0;
            let gone: Vec<u32> = self.sites.iter().filter(|s| (s.fr.origin - cam).length() > far).map(|s| s.idx).collect();
            if !gone.is_empty() {
                self.sites.retain(|s| !gone.contains(&s.idx));
                self.asked.retain(|i| !gone.contains(i));
                self.crafts.retain(|c| !gone.contains(&c.site));
                self.jumpers.retain(|j| !gone.contains(&j.site));
            }
            self.asked.retain(|i| self.sites.iter().any(|s| s.idx == *i) || !self.failed.contains(i) || {
                let a = &db.apts[*i as usize];
                (geo::lla_to_pos(a.lat.to_radians(), a.lon.to_radians(), 0.0) - cam).length() < far
            });
        }
        let wx = env.weather();
        let t = self.time;
        let clk = clock(env.utc, env.doy);
        // Each field: its runway, how busy it is, who goes next.
        for si in 0..self.sites.len() {
            self.site_step(si, dt, cam, &cap, env, wx, clk);
        }
        // Crop dusters over the farmland round the camera.
        self.dusters(cam, clat, clon, &cap, env, wx);
        // Everybody moves.
        let mut snap = std::mem::take(&mut self.snap);
        snap.clear();
        snap.extend(self.crafts.iter().map(|c| Snap { site: c.site, id: c.id, leg: c.leg, p: c.p, h: c.h, link: c.link, role: c.role }));
        let n = self.crafts.len();
        for i in 0..n {
            let d = (self.crafts[i].world() - cam).length();
            self.crafts[i].dist = d;
            let every = if d < 3000.0 { 1 } else if d < 8000.0 { 2 } else { 4 };
            self.crafts[i].acc += dt as f32;
            if (self.frame + i as u64) % every != 0 || dt <= 0.0 {
                continue;
            }
            let step = self.crafts[i].acc.min(0.25);
            self.crafts[i].acc = 0.0;
            self.craft_step(i, step, env, &snap, t);
        }
        // Gliders on tow follow their tugs.
        for i in 0..self.crafts.len() {
            if self.crafts[i].leg != Leg::Tow {
                continue;
            }
            let Some(tug) = self.crafts[i].link.and_then(|l| self.crafts.iter().find(|c| c.id == l)) else {
                let c = &mut self.crafts[i];
                c.link = None;
                c.set(Leg::Free);
                continue;
            };
            if !tug.leg.airborne() && tug.leg != Leg::Roll {
                continue;
            }
            let (p, h, hdg, v, ground, pitch, bank) = behind(tug, 60.0);
            let c = &mut self.crafts[i];
            // (The glider comes off the ground first, and flies a little above the tug.)
            let lift = if ground { ((v - c.sp().vr) * 0.4).clamp(0.0, 1.5) } else { 4.0 };
            c.p = p;
            c.h = h + lift;
            c.hdg = hdg;
            c.v = v;
            c.pitch = pitch + if ground && lift <= 0.0 { models::GLIDER_TAIL_DOWN * (1.0 - ss(8.0, 16.0, v)) } else { 0.0 };
            c.bank = bank;
            c.rest *= 0.9;
        }
        self.snap = snap;
        self.crafts.retain(|c| !c.gone);
        // Parachutists.
        let wind = env.wind_to();
        for j in &mut self.jumpers {
            if dt > 0.0 {
                jumper_step(j, dt as f32, wind);
            }
        }
        self.jumpers.retain(|j| !(j.phase == 3 && j.t > 120.0));
        // The ones near enough for the game's own models.
        if cap.full > 0.0 {
            for c in &self.crafts {
                if c.role == Role::Circuit && matches!(c.ty, Ty::High | Ty::Low) && c.dist < cap.full {
                    let (f, r, u) = c.axes();
                    let m = Mat3::from_cols(c.fr.dir3(r).as_vec3(), c.fr.dir3(u).as_vec3(), -c.fr.dir3(f).as_vec3());
                    self.full.push(Full { id: c.id, kind: (c.ty == Ty::Low) as u8, pos: c.world(), rot: DQuat::from_mat3(&m.as_dmat3()).normalize(), flaps: c.flaps, throttle: c.throttle, ground: !c.leg.airborne(), dist: c.dist, landing_light: matches!(c.leg, Leg::Final | Leg::Flare | Leg::Roll | Leg::Upwind) });
                }
            }
            self.full.sort_by(|a, b| a.dist.total_cmp(&b.dist));
            self.full.truncate(2);
        }
        for c in &self.crafts {
            if c.spraying && c.dist < 4000.0 {
                let (f, r, u) = c.axes();
                let boom = c.world() + c.fr.dir3(u * 0.7 + f * -0.6);
                let _ = r;
                self.spray.push((c.id.wrapping_mul(64) + (c.pass as u32 & 63), boom, c.fr.dir3(f) * c.v as f64));
            }
        }
    }

    // ------------------------------------------------------------- fields

    #[allow(clippy::too_many_arguments)]
    fn site_step(&mut self, si: usize, dt: f64, cam: DVec3, cap: &Caps, env: &Env, wx: f32, clk: f64) {
        let others = (env.others)(self.sites[si].idx);
        let s = &mut self.sites[si];
        let g = s.data.geo.clone();
        // The runway in use: as the airport traffic has it, else into the wind; changed only when the circuit is quiet.
        let want = others.and_then(|o| o.active).filter(|_| s.data.runways.len() == g.runways.len()).or_else(|| {
            let score = |ri: usize, e: usize| {
                let r = &s.data.runways[ri];
                let hd = crate::airports::bearing(r.end(e).1);
                r.len * if r.paved { 1.0 } else { 0.8 } + ((hd - env.wind_from).to_radians()).cos() * env.wind.max(0.5) * 300.0
            };
            (0..s.data.runways.len()).flat_map(|ri| [(ri, 0), (ri, 1)]).max_by(|a, b| score(a.0, a.1).total_cmp(&score(b.0, b.1)))
        });
        let busy = self.crafts.iter().any(|c| c.site == s.idx && c.leg.airborne() && !matches!(c.leg, Leg::Free | Leg::Thermal | Leg::Climb | Leg::Run | Leg::Depart));
        if let Some(w) = want {
            if s.pat.is_none_or(|p| p.rwy != w && !busy) {
                s.pat = Some(pattern(&s.data, &g, w));
                layout(s);
                log::info!("airfield life: {} runway {} in use; circuit {:.1}, gliding {:?}, drop zone {}{}; {} parking places, {} in the launch line", g.apt().ident, s.data.runways[w.0].ident[w.1], s.roles.circuit, s.roles.gliding, s.roles.dropzone, if s.roles.named { " (by name)" } else { "" }, s.parking.len(), s.queue.len());
            }
        }
        let Some(pat) = s.pat else { return };
        // How busy: daylight (at dusk the lit runways a while longer), the season, the weather, the day.
        let up = s.fr.u;
        let el = env.sun.dot(up) as f32;
        let local = (env.utc + s.lon / 15.0).rem_euclid(24.0) as f32;
        let lit = s.data.runways[pat.rwy.0].lighted;
        let day_k = ss(0.02, 0.25, el).max(if lit && local > 12.0 { 0.6 * ss(-0.12, 0.0, el) } else { 0.0 });
        let seas = season(env.doy, s.lat);
        let dayr = 0.5 + 0.9 * unit(hash(s.seed ^ env.doy.floor() as u64));
        // (More flying at the weekend, the real one there: calendar.rs. The factor is made up.)
        let weekend = if crate::calendar::is_weekend(crate::calendar::weekday(env.doy, env.utc, s.lon).0) { 1.3 } else { 1.0 };
        let forced = self.force.is_some();
        s.act = (day_k * (0.3 + 0.7 * seas) * wx * dayr * weekend).min(1.5);
        s.glide = if s.roles.gliding.is_some() { ss(0.08, 0.3, el) * (0.1 + 0.9 * seas.powf(1.5)) * wx * (1.0 - ss(7.0, 11.0, env.wind)) * dayr.min(1.0) } else { 0.0 };
        s.para = if s.roles.dropzone { ss(0.08, 0.3, el) * (0.2 + 0.8 * seas) * wx * (1.0 - ss(7.0, 10.0, env.wind)) * (1.0 - ss(0.6, 0.85, env.clouds)) } else { 0.0 };
        if forced {
            s.glide = s.glide.max(if s.roles.gliding.is_some() { 0.8 } else { 0.0 });
            s.para = s.para.max(if s.roles.dropzone { 0.8 } else { 0.0 });
            s.act = s.act.max(0.6);
        }
        let n_circuit = ((s.roles.circuit * s.act * cap.busy) + unit(hash(s.seed ^ 0x51)) * 0.8).floor() as usize;
        let idx = s.idx;
        let fr = s.fr;
        let seed = s.seed;
        let total = self.crafts.len();
        let mine = |role: Role| self.crafts.iter().filter(|c| c.site == idx && c.role == role).count();
        let (n_c, n_g, n_t, n_j) = (mine(Role::Circuit), mine(Role::Glider), mine(Role::Tug), mine(Role::Jump));
        let room = cap.craft.saturating_sub(total);
        let mut spawn: Vec<Craft> = Vec::new();
        let s = &mut self.sites[si];
        let gh = |p: Vec2| g.h(p);
        if !s.started {
            s.started = true;
            // Already up: some of the circuit in the air, the rest parked.
            let slots = [(Leg::Upwind, pat.len * 0.7, 0.0, 120.0), (Leg::Crosswind, pat.len + 250.0, pat.d * 0.5, 230.0), (Leg::Downwind, pat.len * 0.6, pat.d, pat.alt), (Leg::Downwind, -100.0, pat.d, pat.alt - 20.0), (Leg::Base, -pat.b - 50.0, pat.d * 0.45, pat.alt * 0.6), (Leg::Final, -1100.0, 0.0, 0.0)];
            let n_up = (n_circuit * 2).div_ceil(3).min(room);
            let off = (unit(hash(seed ^ clk as u64 / 600)) * 6.0) as usize;
            let pl = player_in(env, &fr, &pat);
            for k in 0..n_up {
                let (leg, a, c, h) = slots[(off + k * 6 / n_up.max(1)) % 6];
                // (Not in the player's way: nobody put ahead of them on base or final, or close by.)
                if let Some((pa, pc, ph, _, _)) = pl {
                    let landing = pa < 300.0 && pa > -9000.0 && pc.abs() < 2500.0 && ph < 900.0;
                    if (landing && matches!(leg, Leg::Base | Leg::Final)) || (Vec2::new(pa - a, pc - c).length() < 1500.0 && (ph + pat.ref_h - (pat.ref_h + h)).abs() < 300.0) {
                        continue;
                    }
                }
                let h = if leg == Leg::Final { pat.ref_h + (pat.aim - a) * 3.5f32.to_radians().tan() } else { pat.ref_h + h };
                let hdg = match leg {
                    Leg::Upwind | Leg::Final => ang(pat.u),
                    Leg::Crosswind => ang(pat.s),
                    Leg::Downwind => ang(-pat.u),
                    _ => ang(-pat.s),
                };
                let sd = hash(seed ^ (k as u64 + 1) * 0x9e37);
                let ty = if unit(sd) < 0.6 { Ty::High } else { Ty::Low };
                let mut c = Craft::new(0, ty, Role::Circuit, idx, fr, pat.pt(a, c), h, hdg, sd);
                c.v = ty.speeds().cruise * 0.85;
                c.laps = 1 + (sd % 4) as u8;
                c.mark = if leg == Leg::Base { a } else { pat.len + 250.0 };
                c.set(leg);
                c.throttle = 0.6;
                spawn.push(c);
            }
            // The parked ones (some will go flying).
            let n_park = (s.parking.len()).min(3 + (seed % 4) as usize).min(room.saturating_sub(n_up));
            for k in 0..n_park {
                let (p, hd) = s.parking[k];
                let sd = hash(seed ^ (k as u64 + 11) * 0x9e37);
                let ty = if unit(sd) < 0.55 { Ty::High } else { Ty::Low };
                let mut c = Craft::new(0, ty, Role::Circuit, idx, fr, p, gh(p), hd, sd);
                c.slot = k;
                c.laps = 1 + (sd % 4) as u8;
                s.taken[k] = true;
                spawn.push(c);
            }
            // Gliders in the launch line, a tug, the jump ship.
            if s.roles.gliding.is_some() && s.glide > 0.1 {
                let n = (3 + (seed >> 5) % 5) as usize;
                let n = ((n as f32 * cap.busy).ceil() as usize).min(s.queue.len()).min(room.saturating_sub(spawn.len()));
                // (On a soaring day a third of them are already up.)
                let conv = ss(0.1, 0.65, el) * (1.0 - 0.85 * ss(0.6, 0.97, env.clouds));
                for k in 0..n {
                    let (p, hd) = s.queue[k];
                    let sd = hash(seed ^ (k as u64 + 31) * 0x9e37);
                    let mut c = Craft::new(0, Ty::Glider, Role::Glider, idx, fr, p, gh(p), hd, sd);
                    c.slot = k;
                    c.endurance = 600.0 + unit(sd) * 1500.0;
                    c.rest = if sd & 4 == 0 { 0.15 } else { -0.15 };
                    c.pitch = models::GLIDER_TAIL_DOWN;
                    if k % 3 == 1 && conv > 0.3 {
                        let a = unit(hash(sd ^ 1)) * std::f32::consts::TAU;
                        c.p = pat.thr + dirv(a) * (1200.0 + 2500.0 * unit(hash(sd ^ 2)));
                        c.h = pat.ref_h + 450.0 + 700.0 * unit(hash(sd ^ 3));
                        c.hdg = a + 1.5;
                        c.v = 27.0;
                        c.rest = 0.0;
                        c.pitch = 0.0;
                        c.mark = c.hdg;
                        c.flown = unit(hash(sd ^ 4)) * c.endurance * 0.5;
                        c.set(Leg::Free);
                    }
                    spawn.push(c);
                }
                if s.roles.gliding == Some(Launch::Aerotow) {
                    if let Some((p, hd)) = s.tug_at {
                        let sd = hash(seed ^ 0x7a6);
                        let mut c = Craft::new(0, if seed % 3 == 0 { Ty::Low } else { Ty::Ag }, Role::Tug, idx, fr, p, gh(p), hd, sd);
                        c.pitch = if c.ty == Ty::Ag { models::AG_TAIL_DOWN } else { 0.0 };
                        spawn.push(c);
                    }
                }
                s.next_launch = self.time + 5.0 + unit(hash(seed ^ clk as u64)) as f64 * 40.0;
            }
            if s.roles.dropzone && s.para > 0.1 {
                if let Some((p, hd)) = s.load_at {
                    let mut c = Craft::new(0, Ty::Jump, Role::Jump, idx, fr, p, gh(p), hd, hash(seed ^ 0x3b));
                    c.laps = 0;
                    // Where it is in its half-hour cycle by the clock: loading, climbing (or about to run in).
                    let period = 1800.0;
                    let phase = (clk + unit(seed) as f64 * period).rem_euclid(period) as f32;
                    let phase = if matches!(self.force, Some(3) | Some(4)) { 1100.0 } else { phase };
                    let dz = s.dz.unwrap_or(pat.pt(pat.len * 0.5, 0.0));
                    if phase > 300.0 && phase < 1500.0 {
                        let k = ((phase - 300.0) / 800.0).min(0.995);
                        let a = k * 9.0;
                        c.p = dz + dirv(a) * 2600.0;
                        c.hdg = a - std::f32::consts::FRAC_PI_2;
                        c.h = pat.ref_h + 200.0 + 3550.0 * k;
                        c.v = c.ty.speeds().climb;
                        c.throttle = 1.0;
                        c.set(Leg::Climb);
                        s.next_jump = self.time + 1800.0;
                    } else {
                        s.next_jump = self.time + 20.0 + (300.0 - phase).max(0.0) as f64 * 0.3;
                    }
                    spawn.push(c);
                }
            }
            // Parked aircraft that never move, where the airport traffic parks none.
            if g.stands.is_empty() {
                for k in n_park..s.parking.len().min(n_park + 2 + (seed % 5) as usize) {
                    let (p, hd) = s.parking[k];
                    let sd = hash(seed ^ (k as u64 + 77));
                    s.statics.push((p, hd, if unit(sd) < 0.5 { Ty::High } else { Ty::Low }, (sd % 97) as u8));
                    s.taken[k] = true;
                }
            }
        } else if dt > 0.0 {
            // Someone else goes flying, or joins from outside.
            if self.time > s.next_out && n_c < n_circuit && room > 0 {
                s.next_out = self.time + 50.0 + unit(hash(seed ^ self.frame)) as f64 * 100.0;
                let parked = self.crafts.iter_mut().filter(|c| c.site == idx && c.role == Role::Circuit && c.leg == Leg::Park && c.t > 30.0).min_by_key(|c| c.seed % 1000);
                if let Some(c) = parked {
                    let path = taxi_out(&pat, c.p);
                    c.laps = 1 + (c.seed % 4) as u8;
                    c.depart = c.seed % 7 == 0;
                    if c.slot < s.taken.len() {
                        s.taken[c.slot] = false;
                    }
                    c.slot = usize::MAX;
                    c.go(Leg::TaxiOut, path);
                } else {
                    let sd = hash(seed ^ (self.frame << 8));
                    let mid = pat.pt(pat.len * 0.5, pat.d);
                    let from = mid + (pat.u + pat.s).normalize() * 3500.0;
                    let ty = if unit(sd) < 0.6 { Ty::High } else { Ty::Low };
                    let mut c = Craft::new(0, ty, Role::Circuit, idx, fr, from, pat.ref_h + pat.alt + 150.0, ang(mid - from), sd);
                    c.v = ty.speeds().cruise;
                    c.laps = (sd % 3) as u8;
                    c.set(Leg::Join);
                    spawn.push(c);
                }
            }
            // Too many: the next ones round make a full stop.
            if n_c > n_circuit {
                let mut extra = n_c - n_circuit;
                for c in self.crafts.iter_mut().filter(|c| c.site == idx && c.role == Role::Circuit && c.leg == Leg::Downwind) {
                    if extra == 0 {
                        break;
                    }
                    if c.laps > 0 {
                        c.laps = 0;
                        extra -= 1;
                    }
                }
            }
            // A launch: the glider at the head of the line, on the winch or behind the tug.
            if s.roles.gliding.is_some() && self.time > s.next_launch && s.glide > 0.1 {
                let clear = lineup_clear(idx, &pat, &self.snap, env, &others.unwrap_or_default(), &fr);
                let head = self.crafts.iter().filter(|c| c.site == idx && c.role == Role::Glider && c.leg == Leg::Park && c.t > 20.0).min_by_key(|c| c.slot).map(|c| c.id);
                let tug = self.crafts.iter().find(|c| c.site == idx && c.role == Role::Tug && c.leg == Leg::Park && c.t > 30.0).map(|c| c.id);
                let winch = s.roles.gliding == Some(Launch::Winch);
                if let (true, Some(gid), true) = (clear, head, winch || tug.is_some()) {
                    let tt = pat.u.dot(pat.rdir).signum();
                    let x0 = pat.axis_x(pat.start);
                    let g_at = pat.axis(x0 + tt * 15.0, 0.0);
                    if let Some(gl) = self.crafts.iter_mut().find(|c| c.id == gid) {
                        let p0 = gl.p;
                        gl.go(Leg::LineUp, vec![(p0 + g_at) * 0.5 + pat.u * 5.0, g_at, g_at + pat.u * 3.0]);
                        gl.mark = if winch { 1.0 } else { 2.0 };
                        gl.link = tug;
                        gl.flown = 0.0;
                    }
                    if let Some(tid) = tug {
                        if let Some(tg) = self.crafts.iter_mut().find(|c| c.id == tid) {
                            let p0 = tg.p;
                            let ahead = g_at + pat.u * 62.0;
                            tg.go(Leg::LineUp, vec![pat.axis(pat.axis_x(pat.ac(p0).0), pat.lane()), pat.axis(x0 + tt * 40.0, pat.lane() * 0.5), ahead, ahead + pat.u * 3.0]);
                            tg.link = Some(gid);
                            tg.hist.clear();
                        }
                    }
                    s.next_launch = self.time + if winch { 200.0 } else { 360.0 } + unit(hash(seed ^ self.frame)) as f64 * 180.0;
                }
            }
            // The jump ship's next load.
            if s.roles.dropzone && s.para > 0.1 && self.time > s.next_jump {
                if let Some(c) = self.crafts.iter_mut().find(|c| c.site == idx && c.role == Role::Jump && c.leg == Leg::Park) {
                    let path = taxi_out(&pat, c.p);
                    c.go(Leg::TaxiOut, path);
                    s.next_jump = self.time + 1800.0;
                } else if n_j == 0 {
                    s.next_jump = self.time + 60.0;
                    if let Some((p, hd)) = s.load_at.filter(|_| room > 0) {
                        let mut c = Craft::new(0, Ty::Jump, Role::Jump, idx, fr, p, gh(p), hd, hash(seed ^ 0x3b ^ self.frame));
                        c.laps = 0;
                        spawn.push(c);
                    }
                } else {
                    s.next_jump = self.time + 30.0;
                }
            }
        }
        // The winch's cable: out to the glider being launched (laid along the
        // ground while it lines up), then falling back and wound in.
        let s = &mut self.sites[si];
        if s.roles.gliding == Some(Launch::Winch) {
            let on = self.crafts.iter().find(|c| c.site == idx && (c.leg == Leg::Winch || (c.role == Role::Glider && c.leg == Leg::LineUp && c.mark == 1.0)));
            match (on, s.cable.as_mut()) {
                (Some(c), _) => s.cable = Some(Cable { end: c.p, h: c.h, glider: Some(c.id) }),
                (None, Some(cb)) => {
                    cb.glider = None;
                    let wp = s.winch.unwrap_or(pat.pt(pat.len, 0.0));
                    let to = wp - cb.end;
                    let k = (14.0 * dt as f32).min(to.length());
                    cb.end += to.normalize_or_zero() * k;
                    cb.h = (cb.h - 6.0 * dt as f32).max(g.h(cb.end) + 0.3);
                    if to.length() < 5.0 {
                        s.cable = None;
                    }
                }
                _ => {}
            }
        }
        let _ = (n_g, n_t, cam);
        for mut c in spawn {
            c.id = self.id();
            // (Those already standing there have been for a while.)
            c.t = 60.0;
            self.crafts.push(c);
        }
    }

    // ------------------------------------------------------------- aircraft

    fn craft_step(&mut self, i: usize, dt: f32, env: &Env, snap: &[Snap], time: f64) {
        let site_i = self.sites.iter().position(|s| s.idx == self.crafts[i].site);
        if self.crafts[i].role == Role::Duster {
            duster_step(&mut self.crafts[i], dt, env);
            return;
        }
        let Some(si) = site_i else {
            self.crafts[i].gone = true;
            return;
        };
        let s = &self.sites[si];
        let Some(pat) = s.pat else { return };
        let g = s.data.geo.clone();
        let others = (env.others)(s.idx).unwrap_or_default();
        let fr = s.fr;
        let c = &mut self.crafts[i];
        // (The field's ground near it; the terrain's further out.)
        let ground = if (c.p - pat.thr).length() < 2500.0 {
            g.h(c.p)
        } else {
            c.gh_t -= dt;
            if c.gh_t <= 0.0 {
                c.gh_t = 2.0;
                let (la, lo, _) = geo::pos_to_lla(c.fr.world(c.p, 0.0));
                c.gh = (env.ground)(la, lo).map_or(pat.ref_h, |h| h as f32);
            }
            c.gh
        };
        // Out of the way of whoever comes close.
        if c.leg.airborne() && c.avoid.0 <= 0.0 && c.leg != Leg::Tow && c.leg != Leg::Winch {
            if let Some(pl) = env.player.filter(|p| !p.ground) {
                let rel = pl.pos - c.world();
                let hor = rel - fr.u * rel.dot(fr.u);
                let vrel = pl.vel - c.fr.dir3(c.axes().0) * c.v as f64;
                if hor.length() < 450.0 && rel.dot(fr.u).abs() < 120.0 && rel.dot(vrel) < 0.0 {
                    let above = rel.dot(fr.u) > 0.0;
                    c.avoid = (10.0, 0.5, if above { -1.0 } else { 1.0 } * if c.ty == Ty::Glider { 0.4 } else { 1.0 });
                }
            }
            for o in snap.iter() {
                if o.id == c.id || o.site != c.site || !o.leg.airborne() || o.link == Some(c.id) || c.link == Some(o.id) || o.id < c.id {
                    continue;
                }
                let d = o.p - c.p;
                if d.length() < 160.0 && (o.h - c.h).abs() < 45.0 && d.dot(dirv(c.hdg)) > 0.0 {
                    c.avoid = (6.0, 0.45, if o.h > c.h { -1.0 } else { 1.0 });
                }
            }
        }
        // (Gliders cannot go round: they have the right of way, and land.)
        let clear = |c: &Craft| if c.ty == Ty::Glider { (true, true) } else { (base_clear(c, &pat, snap, env, &others, &fr), land_clear(c, &pat, snap, env, &others, &fr)) };
        let sp = c.sp();
        match (c.role, c.leg) {
            (_, Leg::Park) => {
                c.t += dt;
                c.v = 0.0;
                c.throttle = 0.0;
                c.h = ground;
                c.ground_attitude(dt);
            }
            (_, Leg::TaxiOut) => {
                if c.taxi(dt, 6.0, ground) {
                    c.set(Leg::Hold);
                }
                c.ground_attitude(dt);
            }
            (_, Leg::Hold) => {
                c.t += dt;
                c.v = 0.0;
                c.h = ground;
                if c.t > 8.0 && lineup_clear(c.site, &pat, snap, env, &others, &fr) {
                    let tt = pat.u.dot(pat.rdir).signum();
                    let x0 = pat.axis_x(pat.start);
                    let path = vec![pat.axis(x0 + tt * 25.0, pat.lane() * 0.3), pat.axis(x0 + tt * 32.0, 0.0), pat.axis(x0 + tt * 50.0, 0.0)];
                    c.go(Leg::LineUp, path);
                }
            }
            (_, Leg::LineUp) => {
                if c.taxi(dt, if c.ty == Ty::Glider { 2.5 } else { 4.0 }, ground) {
                    c.hdg = ang(pat.u);
                    match c.role {
                        Role::Glider if c.mark == 1.0 => {
                            c.set(Leg::Winch);
                            let wp = s.winch.unwrap_or(pat.pt(pat.len + 40.0, 0.0));
                            let _ = wp;
                        }
                        Role::Glider => {
                            c.set(Leg::Tow);
                        }
                        Role::Tug => {
                            // Waits for the glider behind it to be lined up too.
                            let ready = c.link.is_some_and(|l| snap.iter().any(|o| o.id == l && o.leg == Leg::Tow));
                            if ready {
                                c.set(Leg::Roll);
                            } else {
                                c.path_i = c.path.len();
                            }
                        }
                        _ => c.set(Leg::Roll),
                    }
                }
                c.ground_attitude(dt);
            }
            (_, Leg::Roll) => {
                let towing = c.link.is_some() && c.role == Role::Tug;
                let accel = if towing { sp.accel * 0.55 } else { sp.accel };
                c.throttle = 1.0;
                c.v += accel * dt * (1.0 - c.v / (sp.vr * 2.0));
                c.hdg = wrap(c.hdg + wrap(ang(pat.u) - c.hdg).clamp(-0.1 * dt, 0.1 * dt));
                c.p += dirv(c.hdg) * c.v * dt;
                c.h = ground;
                c.ground_attitude(dt);
                let vr = if towing { sp.vr * 1.1 } else { sp.vr };
                if c.v > vr * 0.92 {
                    c.pitch += (0.12 - c.pitch) * (dt * 2.0).min(1.0);
                }
                if c.v >= vr {
                    c.vs = 1.0;
                    c.set(Leg::Upwind);
                }
                record(c, dt);
            }
            (Role::Circuit, Leg::Depart) => {
                c.throttle = 0.8;
                let b = c.heading(c.mark, 0.4);
                c.fly(dt, b, pat.ref_h + 650.0, sp.vs_up, 2.0, sp.cruise);
                if (c.p - pat.thr).length() > 10_000.0 {
                    c.gone = true;
                }
            }
            (Role::Circuit, Leg::TaxiIn) | (Role::Jump, Leg::TaxiIn) | (Role::Tug, Leg::TaxiIn) => {
                if c.taxi(dt, 6.0, ground) {
                    c.throttle = 0.0;
                    if c.slot == usize::MAX && c.role == Role::Circuit {
                        c.gone = true;
                    }
                    c.set(Leg::Park);
                }
                c.ground_attitude(dt);
            }
            (Role::Glider, Leg::TaxiIn) => {
                // A while where it stopped, then pushed back along the edge of the runway to the launch line.
                if c.t < 0.0 {
                    c.t += dt;
                    c.v = 0.0;
                    c.h = ground;
                } else if c.taxi(dt, 2.5, ground) {
                    c.set(Leg::Park);
                }
                c.throttle = 0.0;
                c.ground_attitude(dt);
            }
            (Role::Glider, Leg::Winch) => {
                c.t += dt;
                let wp = s.winch.unwrap_or(pat.pt(pat.len + 40.0, 0.0));
                let to = wp - c.p;
                let dist = to.length().max(1.0);
                let agl = c.h - ground;
                let elev = agl.atan2(dist);
                // The ground run of a few seconds, the rotation into the steep climb, easing as it comes over the winch.
                c.v = (c.v + 9.0 * dt).min(31.0);
                let gamma = if c.v < 22.0 { 0.0 } else { (0.68 * ss(0.0, 4.0, c.t - 2.5)) * (1.0 - ss(0.75, 1.15, elev)) };
                c.vs = c.v * gamma.sin();
                c.h = (c.h + c.vs * dt).max(ground);
                c.hdg = wrap(c.hdg + wrap(ang(to) - c.hdg).clamp(-0.2 * dt, 0.2 * dt));
                c.p += dirv(c.hdg) * c.v * gamma.cos() * dt;
                c.pitch += (gamma + 0.06 - c.pitch) * (dt * 2.0).min(1.0);
                c.rest *= 1.0 - (dt * 4.0).min(1.0);
                if elev > 1.12 || agl > 0.42 * (pat.len + 60.0) || (c.t > 10.0 && dist < 120.0) {
                    // Released: nose down, cable falls away.
                    c.set(Leg::Free);
                    c.flown = 0.0;
                    c.mark = c.hdg + 0.8;
                }
            }
            (Role::Glider, Leg::Tow) => {
                c.t += dt;
                // (Placed behind the tug each frame; the tug lets go at 600 m.)
                let towed = c.link.is_some_and(|l| snap.iter().any(|o| o.id == l && o.link == Some(c.id)));
                if !towed && c.t > 2.0 {
                    c.link = None;
                    c.set(Leg::Free);
                    c.flown = 0.0;
                    c.mark = c.hdg + 1.2;
                }
            }
            (Role::Glider, Leg::Free) | (Role::Glider, Leg::Thermal) | (Role::Glider, Leg::Home) => {
                glider_soar(c, dt, &pat, ground, env, time);
            }
            (Role::Tug, Leg::Upwind) | (Role::Tug, Leg::Climb) if c.link.is_some() => {
                // A wide climbing turn round the field with the glider behind, to 600 m.
                c.throttle = 1.0;
                let center = pat.pt(pat.len * 0.5, pat.d * 1.4);
                let b = if c.leg == Leg::Upwind { c.line(pat.thr, pat.u, 300.0, 0.3) } else { orbit(c, center, 1600.0, -1.0, 0.35) };
                c.fly(dt, b, pat.ref_h + 650.0, 2.6, 1.0, 34.0);
                if c.leg == Leg::Upwind && c.h - pat.ref_h > 120.0 {
                    c.set(Leg::Climb);
                }
                record(c, dt);
                if c.h - pat.ref_h > 600.0 {
                    // Release: the glider breaks right, the tug left and down.
                    c.link = None;
                    c.set(Leg::Descend);
                }
            }
            (Role::Tug, Leg::Descend) => {
                c.throttle = 0.15;
                let entry = pat.pt(pat.len * 0.4, pat.d);
                let b = c.toward(entry, 0.5);
                c.fly(dt, b, pat.ref_h + pat.alt, 1.0, 5.5, 48.0);
                if (c.p - entry).length() < 500.0 || c.h - pat.ref_h < pat.alt + 40.0 && (c.p - entry).length() < 1500.0 {
                    c.laps = 0;
                    c.set(Leg::Downwind);
                }
            }
            (Role::Jump, Leg::Upwind) => {
                let b = c.line(pat.thr, pat.u, c.look_ahead(), 0.4);
                c.throttle = 1.0;
                c.fly(dt, b, pat.ref_h + 4000.0, sp.vs_up, 2.0, sp.climb);
                if c.h - pat.ref_h > 150.0 {
                    c.set(Leg::Climb);
                }
            }
            (Role::Jump, Leg::Climb) => {
                // Spiralling up round the drop zone to 3800 m (12,500 ft) above it.
                let dz = s.dz.unwrap_or(pat.pt(pat.len * 0.5, 0.0));
                let b = orbit(c, dz, 2600.0, -1.0, 0.4);
                c.fly(dt, b, pat.ref_h + 3800.0, sp.vs_up, 2.0, sp.climb);
                if c.h - pat.ref_h > 3750.0 {
                    // The jump run: into the wind, over the drop zone.
                    let into = -env.wind_to().normalize_or(Vec2::new(0.0, 1.0));
                    c.mark = ang(into);
                    c.set(Leg::Run);
                }
            }
            (Role::Jump, Leg::Run) => {
                c.t += dt;
                let dz = s.dz.unwrap_or(pat.pt(pat.len * 0.5, 0.0));
                let d = dirv(c.mark);
                let spot = dz + d * 200.0;
                let b = c.line(spot, d, 600.0, 0.35);
                c.throttle = 0.5;
                c.fly(dt, b, pat.ref_h + 3800.0, 1.0, 1.0, 40.0);
                let along = (c.p - spot).dot(d);
                if along > -250.0 && c.pass == 0 && c.t > 20.0 {
                    c.pass = 1 + (c.seed % 9 + 5) as i32;
                    c.look_t = 0.0;
                }
                if c.pass > 0 && c.pass < 1000 {
                    // The jumpers leave a few seconds apart.
                    c.look_t -= dt;
                    if c.look_t <= 0.0 {
                        c.look_t = 2.0 + unit(hash(c.seed ^ c.pass as u64)) * 3.0;
                        c.pass -= 1;
                        c.door += 1;
                        if c.pass == 0 {
                            c.pass = 1000;
                        }
                    }
                }
                if c.pass >= 1000 {
                    c.pass = 0;
                    c.set(Leg::Descend);
                }
            }
            (Role::Jump, Leg::Descend) => {
                let dz = s.dz.unwrap_or(pat.pt(pat.len * 0.5, 0.0));
                c.throttle = 0.1;
                let b = orbit(c, dz, 1800.0, -1.0, 0.55);
                c.fly(dt, b, pat.ref_h + pat.alt + 50.0, 1.0, 10.0, 62.0);
                if c.h - pat.ref_h < pat.alt + 120.0 {
                    c.laps = 0;
                    c.set(Leg::Join);
                }
            }
            (_, l) if matches!(l, Leg::Upwind | Leg::Crosswind | Leg::Downwind | Leg::Base | Leg::Final | Leg::Flare | Leg::Rollout | Leg::Orbit | Leg::Join) => {
                if c.role != Role::Circuit {
                    c.laps = 0;
                }
                let cl = clear(c);
                if c.circuit(dt, &pat, ground, cl) {
                    // Stopped: off the runway and back to its place.
                    let tt = pat.u.dot(pat.rdir).signum();
                    let x = pat.axis_x(pat.ac(c.p).0);
                    let to = match c.role {
                        Role::Glider => s.queue.get(c.slot).or(s.queue.first()).map(|q| q.0),
                        Role::Tug => s.tug_at.map(|q| q.0),
                        Role::Jump => s.load_at.map(|q| q.0),
                        _ => {
                            let free = (0..s.parking.len()).find(|k| !s.taken[*k]);
                            c.slot = free.unwrap_or(usize::MAX);
                            free.map(|k| s.parking[k].0)
                        }
                    };
                    let lane = if c.role == Role::Glider { pat.side * (pat.width * 0.5 + 8.0) } else { pat.lane() };
                    let mut path = vec![pat.axis(x + tt * 20.0, lane)];
                    if let Some(q) = to {
                        let xq = (q - pat.ra).dot(pat.rdir);
                        path.push(pat.axis(xq, lane));
                        path.push(q);
                    }
                    c.go(if c.role == Role::Glider { Leg::TaxiIn } else { Leg::TaxiIn }, path);
                    c.airbrake = 0.0;
                    c.flaps = 0.0;
                    if c.role == Role::Glider {
                        c.t = -20.0;
                    }
                }
                if c.role == Role::Tug {
                    record(c, dt);
                }
            }
            _ => {}
        }
        c.prop = (c.prop + (8.0 + c.throttle * 180.0) * dt * if matches!(c.leg, Leg::Park) { 0.0 } else { 1.0 }).rem_euclid(std::f32::consts::TAU * 100.0);
        // Jumpers out of the door.
        if c.role == Role::Jump && c.door > 0 {
            c.door -= 1;
            if self.jumpers.len() < 64 {
                let s = &self.sites[si];
                let dz = s.dz.unwrap_or(pat.pt(pat.len * 0.5, 0.0));
                let c = &self.crafts[i];
                let sd = hash(c.seed ^ c.pass as u64 ^ (time * 10.0) as u64);
                let off = Vec2::new(unit(sd) - 0.5, unit(hash(sd)) - 0.5) * 50.0;
                self.jumpers.push(Jumper { site: c.site, fr: c.fr, p: c.p - dirv(c.hdg) * 4.0, h: c.h - 1.0, vel: dirv(c.hdg) * c.v, vs: 0.0, hdg: c.hdg, bank: 0.0, phase: 0, t: 0.0, target: dz + off, open_at: pat.ref_h + 850.0 + unit(hash(sd ^ 5)) * 300.0, gh: pat.ref_h, seed: sd });
            }
        }
    }

    // ------------------------------------------------------------- dusters

    fn dusters(&mut self, cam: DVec3, clat: f64, clon: f64, cap: &Caps, env: &Env, wx: f32) {
        let local = (env.utc + clon / 15.0).rem_euclid(24.0);
        let seas = season(env.doy, clat);
        // Summer, calm and dry: (made up) about one patch of farmland in eight has a duster at work some time in the day.
        let calm = env.wind < 6.0 && env.rain < 0.02 && env.storms < 0.1;
        let cell = 0.045f64;
        let reach = (cap.far * 0.9).min(7000.0);
        let (ci, cj) = ((clat / cell).floor() as i64, (clon / (cell / clat.to_radians().cos().max(0.2))).floor() as i64);
        let day = env.doy.floor() as u64;
        let forced = self.force == Some(5);
        for dj in -2..=2i64 {
            for di in -2..=2i64 {
                let (i, j) = (ci + di, cj + dj);
                let key = hash((i as u64).wrapping_mul(0x9e37_79b9) ^ (j as u64).wrapping_mul(0x85eb_ca6b) ^ day << 40);
                let start = 6.5 + unit(hash(key ^ 1)) as f64 * 10.0;
                let len = 1.5 + unit(hash(key ^ 2)) as f64 * 1.5;
                // (--airlife-view 5: the patch under the camera when it was first asked for.)
                let force_here = forced && self.forced_patch.is_none_or(|f| f == key) && (self.forced_patch.is_some() || (di == 0 && dj == 0));
                if force_here {
                    self.forced_patch = Some(key);
                }
                let today = unit(key) < 0.13 * seas * wx || force_here;
                let working = today && (calm || force_here) && (force_here || (local > start && local < start + len));
                let (la, lo) = ((i as f64 + 0.5) * cell, (j as f64 + 0.5) * cell / clat.to_radians().cos().max(0.2));
                let near = (geo::lla_to_pos(la.to_radians(), lo.to_radians(), 0.0) - cam).length() < reach + 2500.0;
                let idx = self.patches.iter().position(|p| p.key == key);
                if !working || !near {
                    if let Some(k) = idx {
                        // Done for the day, or far behind: it flies off.
                        self.patches[k].flying = false;
                        for c in self.crafts.iter_mut().filter(|c| c.role == Role::Duster && c.seed == key) {
                            if c.leg != Leg::Ferry {
                                c.set(Leg::Ferry);
                                c.mark = c.hdg;
                            }
                        }
                        if !near {
                            self.patches.swap_remove(k);
                            if self.forced_patch == Some(key) {
                                self.forced_patch = None;
                            }
                        }
                    }
                    continue;
                }
                let k = match idx {
                    Some(k) => k,
                    None => {
                        self.patches.push(Patch { key, at: geo::lla_to_pos(la.to_radians(), lo.to_radians(), 0.0), asked: false, farm: None, flying: false });
                        self.patches.len() - 1
                    }
                };
                if !self.patches[k].asked {
                    self.patches[k].asked = true;
                    if let Some(l) = &self.loader {
                        l.ask(sites::Ask::Farm(key, la, lo));
                    }
                }
                if let (Some(f), false) = (self.patches[k].farm, self.patches[k].flying) {
                    if self.crafts.len() < cap.craft {
                        self.patches[k].flying = true;
                        let fr = Frame::at(f.at.0.to_radians(), f.at.1.to_radians());
                        let n_pass = (f.width / 18.0) as i32;
                        let pass = (unit(hash(key ^ 9)) * n_pass as f32) as i32;
                        let s = Vec2::new(f.dir.y, -f.dir.x);
                        let dirp = if pass % 2 == 0 { f.dir } else { -f.dir };
                        let p0 = s * (-f.width * 0.5 + 9.0 + 18.0 * pass as f32) - dirp * f.len * 0.3;
                        let gh = (env.ground)(f.at.0.to_radians(), f.at.1.to_radians()).unwrap_or(0.0) as f32;
                        let mut c = Craft::new(0, Ty::Ag, Role::Duster, u32::MAX, fr, p0, gh + 4.0, ang(dirp), key);
                        c.farm = Some((f.dir, f.len, f.width));
                        c.pass = pass;
                        c.v = 50.0;
                        c.gh = gh;
                        c.throttle = 1.0;
                        c.set(Leg::Pass);
                        c.id = self.id();
                        self.crafts.push(c);
                    }
                }
            }
        }
        // Patches left far behind are forgotten.
        let fp = self.forced_patch;
        self.patches.retain(|p| (p.at - cam).length() < reach + 12_000.0);
        if fp.is_some_and(|k| !self.patches.iter().any(|p| p.key == k)) {
            self.forced_patch = None;
        }
        // Dusters whose patch is gone fly off.
        let patches = &self.patches;
        for c in self.crafts.iter_mut().filter(|c| c.role == Role::Duster && c.leg != Leg::Ferry && !patches.iter().any(|p| p.key == c.seed)) {
            c.set(Leg::Ferry);
            c.mark = c.hdg;
        }
    }

    // ------------------------------------------------------------- drawing

    /// The nearest aircraft or parachutist of a kind (0 circuit, 1 glider, 2
    /// tug or a glider on the winch, 3 jump ship, 4 parachutist, 5 crop
    /// duster, 6 a parked aircraft; -1 any flying) to `p`: where, its
    /// heading and size (--airlife-view).
    pub fn view_target(&self, kind: i32, p: DVec3) -> Option<(DVec3, DVec3, f64)> {
        if kind == 4 {
            let j = self.jumpers.iter().filter(|j| j.phase < 3).min_by(|a, b| (a.fr.world(a.p, a.h as f64) - p).length().total_cmp(&(b.fr.world(b.p, b.h as f64) - p).length()))?;
            let w = j.fr.world(j.p, j.h as f64 + 2.0);
            return Some((w, j.fr.dir3(dirv(j.hdg).extend(0.0)), 8.0));
        }
        let pick = |c: &&Craft| match kind {
            0 => c.role == Role::Circuit && c.leg.airborne(),
            1 => c.role == Role::Glider && c.leg.airborne() && c.leg != Leg::Winch,
            2 => (c.role == Role::Tug && c.link.is_some()) || c.leg == Leg::Winch || (c.role == Role::Glider && c.leg == Leg::LineUp),
            3 => c.role == Role::Jump,
            5 => c.role == Role::Duster && c.leg != Leg::Ferry,
            6 => !c.leg.airborne(),
            _ => c.leg.airborne(),
        };
        let c = self.crafts.iter().filter(pick).min_by(|a, b| (a.world() - p).length().total_cmp(&(b.world() - p).length()))?;
        let (f, _, _) = c.axes();
        Some((c.world(), c.fr.dir3(f), if c.ty == Ty::Jump || c.ty == Ty::Glider { 15.0 } else { 10.0 }))
    }

    /// The field nearest `p` within `r` (its database index, how far), and
    /// its life: aircraft in the circuit, gliders flying, parachuting, and
    /// whether someone is on the runway or a short final (for the radio, atc.rs).
    pub fn near_field(&self, p: DVec3, r: f64) -> Option<(u32, f64, (usize, bool, bool, bool))> {
        let s = self.sites.iter().map(|s| (s, (s.fr.origin - p).length())).filter(|x| x.1 < r).min_by(|a, b| a.1.total_cmp(&b.1))?;
        Some((s.0.idx, s.1, self.at_field(s.0.idx)?))
    }

    fn at_field(&self, idx: u32) -> Option<(usize, bool, bool, bool)> {
        let s = self.sites.iter().find(|s| s.idx == idx)?;
        let mine = self.crafts.iter().filter(|c| c.site == idx);
        let circuit = mine.clone().filter(|c| c.role == Role::Circuit && c.leg.airborne()).count();
        let gliding = mine.clone().any(|c| c.role == Role::Glider && c.leg.airborne());
        let para = !self.jumpers.is_empty() && self.jumpers.iter().any(|j| j.site == idx && j.phase < 3) || mine.clone().any(|c| c.role == Role::Jump && matches!(c.leg, Leg::Run));
        let busy = s.pat.is_some_and(|p| mine.clone().any(|c| c.leg.on_runway() || (c.leg == Leg::Final && p.ac(c.p).0 > -1500.0)));
        Some((circuit, gliding, para, busy))
    }

    /// The aircraft, parachutists and parked aircraft in view as instanced
    /// solids (`skip`: those drawn as the game's own models), the people
    /// among the parachutists, the aircraft's lights.
    #[allow(clippy::too_many_arguments)]
    pub fn instances(&mut self, cam: DVec3, level: Level, night: bool, skip: &[u32], visible: &dyn Fn(DVec3, f64) -> bool, out: &mut Vec<(u32, Inst)>, people: &mut Vec<(u32, Inst)>, lights: &mut Vec<Light>) {
        let cap = caps(level);
        self.drawn = (0, 0);
        self.nearest = f64::INFINITY;
        if cap.craft == 0 {
            return;
        }
        let before = out.len();
        for c in &self.crafts {
            let w = c.world();
            let rel = w - cam;
            let d = rel.length();
            self.nearest = self.nearest.min(d);
            if d > cap.lights {
                continue;
            }
            let (f, r, u) = c.axes();
            let (fw, rw, uw) = (c.fr.dir3(f), c.fr.dir3(r), c.fr.dir3(u));
            let basis = Mat4::from_cols(rw.as_vec3().extend(0.0), uw.as_vec3().extend(0.0), (-fw).as_vec3().extend(0.0), rel.as_vec3().extend(1.0));
            let ti = c.ty.index();
            // Lights: navigation, beacon, strobes; the landing light on the approach and take-off at dusk.
            if c.ty != Ty::Glider && c.leg != Leg::Park && lights.len() + 8 < crate::render::MAX_DYN_LIGHTS {
                let at = |q: [f32; 3]| -> [f32; 3] { (rel.as_vec3() + rw.as_vec3() * q[0] + uw.as_vec3() * q[1] - fw.as_vec3() * q[2]).into() };
                let tip = models::TIPS[ti];
                let fin = models::FIN_TOP[ti];
                let steady = [0, 0, 255, 1];
                let ph = (c.id.wrapping_mul(37) % 255) as u8;
                let mut l = |q: [f32; 3], inten: f32, col: [u8; 3], dir: Vec3, spread: f32, fx: [u8; 4]| lights.push(Light { pos: at(q), inten, dir: dir.into(), spread, col: [col[0], col[1], col[2], 0], fx });
                l([-tip[0], tip[1], tip[2]], 30.0, L_RED, Vec3::ZERO, 0.0, steady);
                l([tip[0], tip[1], tip[2]], 30.0, L_GREEN, Vec3::ZERO, 0.0, steady);
                l([0.0, fin[1] - 0.6, fin[2] + 0.2], 18.0, L_WHITE, Vec3::ZERO, 0.0, steady);
                l([fin[0], fin[1] + 0.05, fin[2] - 0.3], 90.0, L_RED, Vec3::ZERO, 0.0, [12, ph, 25, 1]);
                if c.leg.airborne() || c.leg == Leg::Roll {
                    for sx in [-1.0f32, 1.0] {
                        l([sx * tip[0], tip[1], tip[2]], 900.0, L_STROBE, Vec3::ZERO, 0.0, [11, ph.wrapping_add(60), 7, 1]);
                    }
                }
                if night && matches!(c.leg, Leg::Final | Leg::Flare | Leg::Roll | Leg::Upwind | Leg::Rollout | Leg::Pass) && d < 12_000.0 {
                    let hub = models::HUB[ti.min(3)];
                    l([0.0, hub[1] - 0.5, hub[2] + 0.6], 2500.0, L_WHITE, fw.as_vec3(), 0.86, [0, 0, 255, 1]);
                }
            }
            if d > cap.far || skip.contains(&c.id) || !visible(rel, 9.0) {
                continue;
            }
            let near = d < cap.near;
            let mesh = ti as u32 + if near { 0 } else { models::FAR };
            let tint = match c.role {
                Role::Duster | Role::Tug if c.ty == Ty::Ag => AG_BODY[c.livery as usize % AG_BODY.len()],
                Role::Glider => [0.86, 0.86, 0.85],
                _ => BODY[c.livery as usize % BODY.len()],
            };
            out.push((BASE + mesh, inst(basis, [tint[0], tint[1], tint[2], 0.0])));
            self.drawn.0 += 1;
            if near && c.ty != Ty::Glider {
                let hub = models::HUB[ti.min(3)];
                let m = basis * Mat4::from_translation(Vec3::new(hub[0], hub[1], hub[2])) * Mat4::from_rotation_z(c.prop) * Mat4::from_scale(Vec3::splat(hub[3]));
                out.push((BASE + if c.ty == Ty::Jump { models::PROP3 } else { models::PROP2 }, inst(m, [0.0; 4])));
            }
        }
        // Tow ropes and winch cables.
        for c in self.crafts.iter().filter(|c| c.role == Role::Tug && c.link.is_some()) {
            if let Some(gl) = c.link.and_then(|l| self.crafts.iter().find(|g| g.id == l && g.leg == Leg::Tow)) {
                let (f, _, u) = c.axes();
                let a = c.world() + c.fr.dir3(f * -models::FIN_TOP[c.ty.index()][2] + u * 1.2);
                let (gf, _, gu) = gl.axes();
                let b = gl.world() + gl.fr.dir3(gf * 2.0 + gu * 0.55);
                rope(cam, a, b, 0.02, 0.015, visible, out);
            }
        }
        for s in &self.sites {
            if (s.fr.origin - cam).length() > cap.far + 3000.0 {
                continue;
            }
            let Some(pat) = s.pat else { continue };
            let g = &s.data.geo;
            // The winch truck, and its cable out to the glider (or falling back).
            if let Some(wp) = s.winch {
                let w = s.fr.world(wp, g.h(wp) as f64);
                let rel = w - cam;
                if rel.length() < cap.near * 2.0 && visible(rel, 8.0) {
                    let f = s.fr.dir3((-pat.u).extend(0.0));
                    let up = w.normalize();
                    let r = f.cross(up);
                    out.push((BASE + models::WINCH, inst(Mat4::from_cols(r.as_vec3().extend(0.0), up.as_vec3().extend(0.0), (-f).as_vec3().extend(0.0), rel.as_vec3().extend(1.0)), [0.75, 0.55, 0.05, 0.0])));
                }
                if let Some(cb) = s.cable {
                    let a = w + s.fr.dir3(Vec3::new(0.0, 0.0, 1.9)) - s.fr.dir3((-pat.u).extend(0.0)) * 3.4;
                    let b = match cb.glider.and_then(|id| self.crafts.iter().find(|c| c.id == id && c.leg == Leg::Winch)) {
                        Some(gl) => {
                            let (gf, _, gu) = gl.axes();
                            gl.world() + gl.fr.dir3(gf * 0.8 + gu * 0.25)
                        }
                        None => s.fr.world(cb.end, cb.h as f64),
                    };
                    let sag = if cb.glider.is_some() { 0.015 } else { 0.06 };
                    rope(cam, a, b, sag, 0.03, visible, out);
                }
            }
            // Parked aircraft that stay parked.
            for &(p, hd, ty, liv) in &s.statics {
                let w = s.fr.world(p, g.h(p) as f64);
                let rel = w - cam;
                let d = rel.length();
                if d > cap.near * 2.5 || !visible(rel, 8.0) {
                    continue;
                }
                let f = s.fr.dir3(dirv(hd).extend(0.0));
                let up = w.normalize();
                let r = f.cross(up);
                let col = BODY[liv as usize % BODY.len()];
                out.push((BASE + ty.index() as u32 + if d < cap.near { 0 } else { models::FAR }, inst(Mat4::from_cols(r.as_vec3().extend(0.0), up.as_vec3().extend(0.0), (-f).as_vec3().extend(0.0), rel.as_vec3().extend(1.0)), [col[0], col[1], col[2], 0.0])));
            }
        }
        // Parachutists: canopy and jumper (one of the people), or falling free, or down with the canopy bundled.
        let pack = crate::scenery::people();
        let n_people = pack.meshes.len() as u32 / 2;
        let jcap = cap.jumpers;
        for (k, j) in self.jumpers.iter().enumerate() {
            if k >= jcap {
                break;
            }
            let w = j.fr.world(j.p, j.h as f64);
            let rel = w - cam;
            let d = rel.length();
            if d > cap.far * 0.8 || !visible(rel, 6.0) {
                continue;
            }
            self.drawn.0 += 1;
            let up = j.fr.dir3(Vec3::Z);
            let fwd = j.fr.dir3(dirv(j.hdg).extend(0.0));
            let right = fwd.cross(up);
            let (sb, cb) = (j.bank as f64).sin_cos();
            let (r2, u2) = (right * cb - up * sb, up * cb + right * sb);
            let col = CANOPY[(j.seed % CANOPY.len() as u64) as usize];
            let near = d < cap.near;
            let who = if n_people > 0 { (j.seed >> 9) as u32 % n_people } else { 0 };
            let person = |m: [[f32; 4]; 3], people: &mut Vec<(u32, Inst)>| {
                if n_people > 0 && d < cap.near * 1.5 {
                    people.push((who + if d < 150.0 { 0 } else { n_people }, Inst { m, tint: [0.12, 0.1, 0.08, 0.0], ext: [0.0, unit(j.seed) as f32, 0.0, 0.0] }));
                }
            };
            match j.phase {
                0 => {
                    // Belly to earth, arms and legs out: the person laid flat, face down.
                    let c = rel - fwd * 0.9;
                    let (cx, cy, cz) = ((-up).as_vec3(), (-right).as_vec3(), fwd.as_vec3());
                    let t = c.as_vec3();
                    person([[cx.x, cy.x, cz.x, t.x], [cx.y, cy.y, cz.y, t.y], [cx.z, cy.z, cz.z, t.z]], people);
                    if n_people == 0 || d > cap.near * 1.5 {
                        let m = Mat4::from_cols((right * 0.5).as_vec3().extend(0.0), (up * 0.3).as_vec3().extend(0.0), (-fwd * 0.25).as_vec3().extend(0.0), rel.as_vec3().extend(1.0));
                        out.push((BASE + models::BUNDLE, inst(m, [col[0], col[1], col[2], 0.0])));
                    }
                }
                1 | 2 => {
                    let k = if j.phase == 1 { (0.15 + 0.85 * ss(0.0, 3.0, j.t)) as f64 } else { 1.0 };
                    let m = Mat4::from_cols((r2 * k).as_vec3().extend(0.0), (u2 * k.max(0.4)).as_vec3().extend(0.0), (-fwd * k).as_vec3().extend(0.0), rel.as_vec3().extend(1.0));
                    out.push((BASE + models::CANOPY + if near { 0 } else { models::FAR }, inst(m, [col[0], col[1], col[2], 0.0])));
                    let feet = rel - u2 * 1.55;
                    let left = -r2;
                    let (cx, cy, cz, t) = (fwd.as_vec3(), left.as_vec3(), u2.as_vec3(), feet.as_vec3());
                    person([[cx.x, cy.x, cz.x, t.x], [cx.y, cy.y, cz.y, t.y], [cx.z, cy.z, cz.z, t.z]], people);
                }
                _ => {
                    let (cx, cy, cz, t) = (fwd.as_vec3(), (-right).as_vec3(), up.as_vec3(), rel.as_vec3());
                    person([[cx.x, cy.x, cz.x, t.x], [cx.y, cy.y, cz.y, t.y], [cx.z, cy.z, cz.z, t.z]], people);
                    let b = rel + fwd * 2.5 + right * 0.8;
                    let m = Mat4::from_cols(right.as_vec3().extend(0.0), up.as_vec3().extend(0.0), (-fwd).as_vec3().extend(0.0), b.as_vec3().extend(1.0));
                    out.push((BASE + models::BUNDLE, inst(m, [col[0], col[1], col[2], 0.0])));
                }
            }
        }
        self.drawn.1 = out.len() - before;
    }
}

// ----------------------------------------------------------------- helpers

fn inst(m: Mat4, tint: [f32; 4]) -> Inst {
    let c = m.to_cols_array_2d();
    Inst { m: [[c[0][0], c[1][0], c[2][0], c[3][0]], [c[0][1], c[1][1], c[2][1], c[3][1]], [c[0][2], c[1][2], c[2][2], c[3][2]]], tint, ext: [0.0; 4] }
}

/// A rope or cable from `a` to `b` (planet frame), sagging by `sag` of its
/// length in the middle, `r` thick (drawn a little thicker than it is, or it
/// would not be seen at all).
fn rope(cam: DVec3, a: DVec3, b: DVec3, sag: f64, r: f64, visible: &dyn Fn(DVec3, f64) -> bool, out: &mut Vec<(u32, Inst)>) {
    let len = (b - a).length();
    if len < 0.5 || !visible((a + b) * 0.5 - cam, len * 0.5) {
        return;
    }
    let down = -((a + b) * 0.5).normalize();
    let n = 4;
    let pt = |k: usize| {
        let t = k as f64 / n as f64;
        a + (b - a) * t + down * (4.0 * t * (1.0 - t) * sag * len)
    };
    let thick = r * (1.0 + ((a - cam).length() / 300.0).min(6.0));
    for k in 0..n {
        let (p, q) = (pt(k), pt(k + 1));
        let d = q - p;
        let side = d.cross(down).normalize_or_zero() * thick;
        let up = side.cross(d).normalize_or_zero() * thick;
        let m = Mat4::from_cols(side.as_vec3().extend(0.0), up.as_vec3().extend(0.0), (-d).as_vec3().extend(0.0), (p - cam).as_vec3().extend(1.0));
        out.push((BASE + models::CABLE, inst(m, [0.0; 4])));
    }
}

/// The circuit for a field's runway in use.
fn pattern(d: &SiteData, g: &crate::airports::Geo, rwy: (usize, usize)) -> Pattern {
    let r = &d.runways[rwy.0];
    let (thr, u) = r.end(rwy.1);
    let far = if rwy.1 == 0 { r.b } else { r.a };
    let begin = if rwy.1 == 0 { r.a } else { r.b };
    let s = Vec2::new(-u.y, u.x);
    let len = (far - thr).dot(u);
    // (The taxi lane and the parking on whichever side of the runway has more open grass.)
    let block = sites::R_BUILDING | sites::R_WOOD | sites::R_WATER;
    let right = crate::airports::right_of(r.dir);
    let open = |sg: f32| (0..12).filter(|k| d.raster.clear(r.a + r.dir * (r.len * (*k as f32 + 0.5) / 12.0) + right * sg * (r.width * 0.5 + 40.0), 12.0, block)).count();
    let side = if open(1.0) >= open(-1.0) { 1.0 } else { -1.0 };
    Pattern { rwy, thr, u, s, len, width: r.width, start: (begin - thr).dot(u) + 5.0, ref_h: g.h(thr), alt: 300.0, d: 1000.0, b: 900.0, aim: (len * 0.12).clamp(60.0, 200.0), ra: r.a, rdir: r.dir, side }
}

/// Where everything goes at a field for its runway in use: the parking,
/// the gliders' launch line and the tug, the winch, the drop zone.
fn layout(s: &mut Site) {
    let Some(pat) = s.pat else { return };
    let r = &s.data.raster;
    let len = s.data.runways[pat.rwy.0].len;
    let off = pat.width * 0.5 + 45.0;
    if s.parking.is_empty() {
        s.parking = fly::places(&pat, r, len * 0.25, len * 0.75, off, 16.0, 10);
        s.taken = vec![false; s.parking.len()];
    }
    let tt = pat.u.dot(pat.rdir).signum();
    let x0 = pat.axis_x(pat.start);
    // The launch line: gliders side by side beside the runway's start, facing down it.
    let block = sites::R_BUILDING | sites::R_WOOD | sites::R_WATER;
    s.queue.clear();
    let mut k = 0;
    while s.queue.len() < 8 && k < 20 {
        let p = pat.axis(x0 + tt * (25.0 + 4.0 * k as f32), pat.side * (pat.width * 0.5 + 12.0 + 17.0 * k as f32));
        if r.clear(p, 7.0, block) {
            s.queue.push((p, ang(pat.u)));
        }
        k += 1;
    }
    let tug = pat.axis(x0 + tt * 12.0, pat.side * (pat.width * 0.5 + 28.0));
    s.tug_at = Some((tug, ang(pat.u)));
    s.load_at = s.parking.first().copied().or(Some((pat.axis(len * 0.5, pat.side * off), ang(-pat.s))));
    // The winch past the far end, on the centreline if there is room.
    let far = pat.pt(pat.len + 60.0, 0.0);
    s.winch = Some(if r.clear(far, 6.0, sites::R_BUILDING | sites::R_WATER) { far } else { pat.pt(pat.len - 20.0, pat.side * (pat.width * 0.5 + 15.0)) });
    // The parachutists' landing area: open ground beside the runway, away from the parking.
    let cand = [(0.5, -1.0), (0.35, -1.0), (0.65, -1.0), (0.5, 1.0), (0.3, 1.0), (0.7, 1.0)];
    s.dz = cand.iter().map(|&(x, sg)| pat.axis(len * x, pat.side * sg * (pat.width * 0.5 + 90.0))).find(|p| r.clear(*p, 40.0, block | sites::R_PAVED)).or(Some(pat.axis(len * 0.5, -pat.side * (pat.width * 0.5 + 90.0))));
}

/// The way out from a parking place to the hold short of the runway's start.
fn taxi_out(pat: &Pattern, from: Vec2) -> Vec<Vec2> {
    let tt = pat.u.dot(pat.rdir).signum();
    let x0 = pat.axis_x(pat.start);
    let xf = (from - pat.ra).dot(pat.rdir);
    vec![pat.axis(xf, pat.lane()), pat.axis(x0 + tt * 30.0, pat.lane()), pat.axis(x0 + tt * 22.0, pat.lane() * 0.75)]
}

/// The player's place relative to a circuit: (a, c, height above the field, speed along the landing direction), if flying.
fn player_in(env: &Env, fr: &Frame, pat: &Pattern) -> Option<(f32, f32, f32, f32, bool)> {
    let pl = env.player?;
    let lp = fr.local(pl.pos);
    let (a, c) = pat.ac(lp);
    let h = (pl.pos.length() - geo::R) as f32 - pat.ref_h;
    let v = Vec2::new(pl.vel.dot(fr.e) as f32, pl.vel.dot(fr.n) as f32);
    Some((a, c, h, v.dot(pat.u), pl.ground))
}

/// May a craft on the downwind leg turn base now: nobody ahead of it
/// still out on base or a long final (the player, the airport traffic too).
fn base_clear(me: &Craft, pat: &Pattern, snap: &[Snap], env: &Env, others: &Others, fr: &Frame) -> bool {
    let (ma, _) = pat.ac(me.p);
    for o in snap.iter().filter(|o| o.site == me.site && o.id != me.id) {
        let (a, _) = pat.ac(o.p);
        match o.leg {
            Leg::Base => return false,
            Leg::Final if a < -1100.0 => return false,
            Leg::Downwind | Leg::Orbit if a < ma && ma - a < 2500.0 && o.role != Role::Tug => return false,
            _ => {}
        }
    }
    if others.final_at.is_some_and(|d| d > 900.0) {
        return false;
    }
    if let Some((a, c, h, along, ground)) = player_in(env, fr, pat) {
        // The player coming in: on final or a long way out lined up with it, low enough to be landing.
        if !ground && a < 200.0 && a > -8000.0 && c.abs() < 2500.0 && h < 900.0 && along > 15.0 && (-a / along) < 160.0 {
            return false;
        }
        if ground && pat.on(fr.local(env.player.unwrap().pos), 15.0) {
            return false;
        }
    }
    true
}

/// Is the runway free for a craft on final to land.
fn land_clear(me: &Craft, pat: &Pattern, snap: &[Snap], env: &Env, others: &Others, fr: &Frame) -> bool {
    let (ma, _) = pat.ac(me.p);
    if snap.iter().any(|o| o.site == me.site && o.id != me.id && o.link != Some(me.id) && matches!(o.leg, Leg::LineUp | Leg::Roll | Leg::Rollout) && pat.on(o.p, 5.0)) {
        return false;
    }
    if others.on_runway {
        return false;
    }
    if let Some((a, c, h, _, ground)) = player_in(env, fr, pat) {
        if ground && pat.on(fr.local(env.player.unwrap().pos), 10.0) {
            return false;
        }
        // The player landing ahead of it.
        if !ground && a > ma && a < pat.len && c.abs() < 250.0 && h < 150.0 {
            return false;
        }
    }
    true
}

/// May a craft holding short line up and go: nobody on the runway or about to land.
fn lineup_clear(site: u32, pat: &Pattern, snap: &[Snap], env: &Env, others: &Others, fr: &Frame) -> bool {
    for o in snap.iter().filter(|o| o.site == site) {
        let (a, _) = pat.ac(o.p);
        match o.leg {
            Leg::Roll | Leg::Rollout | Leg::Flare | Leg::Base | Leg::Winch => return false,
            Leg::LineUp if o.role != Role::Glider && o.role != Role::Tug => return false,
            Leg::Final if a > -2000.0 => return false,
            Leg::Upwind if o.h - pat.ref_h < 60.0 => return false,
            _ => {}
        }
    }
    if others.on_runway || others.final_at.is_some_and(|d| d < 2500.0) {
        return false;
    }
    if let Some((a, c, h, along, ground)) = player_in(env, fr, pat) {
        if ground && pat.on(fr.local(env.player.unwrap().pos), 15.0) {
            return false;
        }
        if !ground && a < 300.0 && a > -6000.0 && c.abs() < 1500.0 && h < 600.0 && along > 10.0 && (-a / along) < 100.0 {
            return false;
        }
    }
    true
}

/// Records a tug's track for the glider behind it.
fn record(c: &mut Craft, dt: f32) {
    if c.role != Role::Tug || c.link.is_none() {
        return;
    }
    c.hist_t -= dt;
    if c.hist_t <= 0.0 || c.hist.is_empty() {
        c.hist_t = 0.2;
        if c.hist.len() >= 160 {
            c.hist.remove(0);
        }
        c.hist.push((c.p, c.h, c.hdg));
    }
}

/// Where a glider `dist` metres behind its tug is along the tug's track:
/// place, height, heading, speed, on the ground, pitch, bank.
fn behind(tug: &Craft, dist: f32) -> (Vec2, f32, f32, f32, bool, f32, f32) {
    let ground = !tug.leg.airborne();
    let mut left = dist;
    let mut prev = (tug.p, tug.h, tug.hdg);
    for &(p, h, hd) in tug.hist.iter().rev() {
        let seg = (prev.0 - p).length();
        if seg >= left && seg > 1e-3 {
            let k = left / seg;
            let q = prev.0 + (p - prev.0) * k;
            let hh = prev.1 + (h - prev.1) * k;
            let hdg = ang(prev.0 - p);
            return (q, hh, if seg > 0.5 { hdg } else { hd }, tug.v, ground, tug.pitch * 0.6, tug.bank);
        }
        left -= seg;
        prev = (p, h, hd);
    }
    // (Not yet that much track: straight back from the oldest point.)
    let back = prev.0 - dirv(prev.2) * left;
    (back, prev.1, prev.2, tug.v, ground, 0.0, 0.0)
}

/// The bank that flies a circle of radius `r` round `c` (`dir` -1 to the left).
fn orbit(cr: &Craft, c: Vec2, r: f32, dir: f32, max: f32) -> f32 {
    let rad = cr.p - c;
    let dist = rad.length().max(1.0);
    let a = ang(rad);
    // A point on the circle a little ahead, the way round it is flown.
    let ahead = a - dir * 0.35;
    let q = c + dirv(ahead) * r;
    let b = cr.toward(q, max);
    if (dist - r).abs() < r * 0.3 {
        // On the circle: the bank that holds it.
        let hold = -dir * (cr.v * cr.v / (fly::G * r)).atan();
        return (hold + (b - hold) * 0.5).clamp(-max, max);
    }
    b
}

/// A glider off the launch: thermalling where there is lift, gliding to
/// find more, staying within reach of the field, then home to land.
fn glider_soar(c: &mut Craft, dt: f32, pat: &Pattern, ground: f32, env: &Env, _time: f64) {
    let gp = pat.glider();
    let agl = c.h - ground;
    let home = gp.pt(gp.len * 0.35, gp.d);
    let to_home = home - c.p;
    // Gliding at 55 kt sinks about 0.8 m/s; 9 km out at 30:1 needs 300 m and more.
    let reach = to_home.length() / 28.0 + 200.0;
    c.look_t -= dt;
    let w = env.wind_to();
    match c.leg {
        Leg::Free | Leg::Thermal => {
            let lift = if c.look_t <= 0.0 || c.leg == Leg::Thermal { (env.thermal)(c.world(), agl.max(1.0) as f64) as f32 } else { 0.0 };
            if c.leg == Leg::Free {
                // Straight off the launch for a moment (the break away from the tug), then look for lift.
                let b = if c.flown < 8.0 { c.heading(c.mark, 0.6) } else if let Some(t) = c.thermal { c.toward(t, 0.5) } else { c.heading(c.mark, 0.4) };
                if c.look_t <= 0.0 {
                    c.look_t = 3.0;
                    if lift > 0.9 {
                        c.thermal = Some(c.p + dirv(c.hdg) * 40.0);
                        c.set(Leg::Thermal);
                    } else if c.flown > 8.0 {
                        // The best lift within a kilometre or so, as the buzzards look for it.
                        let mut best = (0.6f32, None);
                        for k in 0..8 {
                            let q = c.p + dirv(k as f32 * 0.785 + c.hdg) * if k % 2 == 0 { 500.0 } else { 1000.0 };
                            let wv = (env.thermal)(c.fr.world(q, c.h as f64), agl.max(1.0) as f64) as f32;
                            if wv > best.0 {
                                best = (wv, Some(q));
                            }
                        }
                        c.thermal = best.1;
                        if c.thermal.is_none() {
                            c.mark = wrap(ang(to_home) + (unit(hash(c.seed ^ c.flown as u64)) - 0.5) * 2.5);
                        }
                    }
                }
                let sink = 0.75 + 1.5 * c.airbrake;
                c.fly(dt, b, c.h - sink * 5.0, 0.0, sink + 0.5, 28.0);
                c.h += lift.max(0.0) * dt * 0.5;
            } else {
                // Circling in the core as it drifts with the wind.
                let core = c.thermal.get_or_insert(c.p);
                *core += w * dt;
                let core = *core;
                let dir = if c.seed & 8 == 0 { -1.0 } else { 1.0 };
                let b = orbit(c, core, 85.0, dir, 0.75);
                let climb = lift - 0.95;
                c.fly(dt, b, c.h + climb * 5.0, 6.0, 3.0, 26.0);
                if c.look_t <= 0.0 {
                    c.look_t = 1.0;
                    if lift < 0.4 {
                        c.mark = wrap(c.hdg + 1.0);
                        c.thermal = None;
                        c.set(Leg::Free);
                    }
                }
            }
            if c.flown > c.endurance || agl < 300.0 || c.h - pat.ref_h < reach || to_home.length() > 9000.0 || env.weather() < 0.3 {
                if c.flown > c.endurance || agl < 300.0 || c.h - pat.ref_h < reach {
                    c.set(Leg::Home);
                } else {
                    c.thermal = None;
                    c.mark = ang(to_home);
                    if c.leg == Leg::Thermal {
                        c.set(Leg::Free);
                    }
                }
            }
        }
        Leg::Home => {
            let b = c.toward(home, 0.5);
            let excess = c.h - (gp.ref_h + gp.alt);
            // Airbrakes out to lose the height to spare, once near.
            c.airbrake = if to_home.length() < 2500.0 { ss(50.0, 250.0, excess) } else { 0.0 };
            let sink = 0.8 + 3.0 * c.airbrake;
            c.fly(dt, b, c.h - sink * 5.0, 0.0, sink + 0.5, 28.0);
            if (to_home.length() < 500.0 && excess < 120.0) || agl < 180.0 {
                c.airbrake = 0.2;
                c.set(Leg::Downwind);
            }
        }
        _ => {}
    }
    if c.h < ground + 30.0 && c.leg != Leg::Home {
        c.set(Leg::Home);
    }
}

/// A crop duster's passes over its field: low and straight, spraying, a
/// pull-up and a teardrop turn at each end onto the next swath.
fn duster_step(c: &mut Craft, dt: f32, env: &Env) {
    let Some((d, len, width)) = c.farm else {
        c.gone = true;
        return;
    };
    c.gh_t -= dt;
    if c.gh_t <= 0.0 {
        c.gh_t = 0.2;
        let (la, lo, _) = geo::pos_to_lla(c.fr.world(c.p, 0.0));
        if let Some(h) = (env.ground)(la, lo) {
            c.gh = h as f32;
        }
    }
    let gh = c.gh;
    let s = Vec2::new(d.y, -d.x);
    let swath = 18.0;
    let n_pass = ((width / swath) as i32).max(2);
    let k = c.pass.rem_euclid(n_pass);
    let dirp = if c.pass % 2 == 0 { d } else { -d };
    let line0 = s * (-width * 0.5 + swath * 0.5 + swath * k as f32);
    let along = (c.p - line0).dot(dirp);
    c.t += dt;
    match c.leg {
        Leg::Pass => {
            let b = c.line(line0, dirp, 140.0, 0.35);
            let inside = along.abs() < len * 0.5;
            c.spraying = inside && (c.h - gh) < 8.0;
            c.flaps = 0.0;
            c.fly(dt, b, gh + if along > -len * 0.5 - 60.0 { 3.5 } else { 12.0 }, 6.0, 6.0, 52.0);
            if along > len * 0.5 + 40.0 {
                c.spraying = false;
                c.pass += 1;
                c.mark = ang(dirp);
                c.set(Leg::Turn);
            }
        }
        Leg::Turn => {
            // Pull up and away from the next swath's side, then round onto it (a teardrop).
            let next = if c.pass % 2 == 0 { d } else { -d };
            let k2 = c.pass.rem_euclid(n_pass);
            let side = (s * (swath * k2 as f32) - s * (swath * (k2 - 1) as f32)).dot(s).signum();
            let away = c.mark + side * -0.85;
            let b = if c.t < 4.5 { c.heading(away, 0.6) } else { c.heading(ang(next), 0.8) };
            c.fly(dt, b, gh + 45.0, 8.0, 5.0, 46.0);
            if c.t > 6.0 && wrap(ang(next) - c.hdg).abs() < 0.5 {
                c.set(Leg::Pass);
            }
        }
        Leg::Ferry => {
            let b = c.heading(c.mark, 0.4);
            c.spraying = false;
            c.fly(dt, b, gh + 250.0, 4.0, 2.0, 55.0);
            if c.p.length() > 9000.0 {
                c.gone = true;
            }
        }
        _ => c.set(Leg::Pass),
    }
    c.prop = (c.prop + (8.0 + c.throttle * 180.0) * dt).rem_euclid(std::f32::consts::TAU * 100.0);
}

/// A parachutist: in freefall (terminal at about 55 m/s, drifting into the
/// wind's speed), the canopy opening over three seconds, then flown (10 m/s
/// forward, 5 down) to the landing area: holding upwind of it while high,
/// a downwind leg, base and final into the wind, flared at the bottom.
fn jumper_step(j: &mut Jumper, dt: f32, wind: Vec2) {
    j.t += dt;
    let agl = j.h - j.gh;
    match j.phase {
        0 => {
            j.vs += (-54.0 - j.vs) * (dt / 4.0).min(1.0);
            j.vel += (wind - j.vel) * (dt / 3.0).min(1.0);
            j.p += j.vel * dt;
            j.h += j.vs * dt;
            if j.h < j.open_at {
                j.phase = 1;
                j.t = 0.0;
            }
        }
        1 => {
            j.vs += (-6.0 - j.vs) * (dt * 1.5).min(1.0);
            j.vel += (wind - j.vel) * (dt * 1.5).min(1.0);
            j.p += j.vel * dt;
            j.h += j.vs * dt;
            if j.t > 3.0 {
                j.phase = 2;
                j.t = 0.0;
            }
        }
        2 => {
            let down = wind.normalize_or(Vec2::new(0.0, 1.0));
            let side = Vec2::new(down.y, -down.x) * if j.seed & 2 == 0 { 1.0 } else { -1.0 };
            // Where to head for at this height.
            let aim = if agl > 300.0 {
                let hold = j.target + down * 150.0 + side * 120.0 * (j.t * 0.05 + j.seed as f32).sin();
                if (hold - j.p).length() < 90.0 { j.p + dirv(j.hdg + 0.6) * 50.0 } else { hold }
            } else if agl > 150.0 {
                j.target + down * 90.0 + side * 100.0
            } else if agl > 80.0 {
                j.target + down * 110.0
            } else {
                j.target
            };
            let want = if agl < 80.0 { ang(-down) + wrap(ang(aim - j.p) - ang(-down)).clamp(-0.5, 0.5) } else { ang(aim - j.p) };
            let err = wrap(want - j.hdg);
            let bank_to = (err * 0.8).clamp(-0.45, 0.45) * if agl < 15.0 { 0.2 } else { 1.0 };
            j.bank += (bank_to - j.bank).clamp(-0.8 * dt, 0.8 * dt);
            let air = if agl < 4.0 { 4.0 } else { 10.0 };
            j.hdg = wrap(j.hdg + fly::G * j.bank.tan() / air * dt);
            j.vs = if agl < 4.0 { -1.0 } else { -5.0 - 2.0 * j.bank.abs() };
            j.vel = dirv(j.hdg) * air + wind;
            j.p += j.vel * dt;
            j.h += j.vs * dt;
            if agl <= 0.0 {
                j.h = j.gh;
                j.phase = 3;
                j.t = 0.0;
                j.bank = 0.0;
            }
        }
        _ => {}
    }
}

impl Craft {
    fn look_ahead(&self) -> f32 {
        (self.v * 5.0).max(150.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat_site() -> (Pattern, Frame) {
        let fr = Frame::at(48.0f64.to_radians(), 8.0f64.to_radians());
        let pat = Pattern { rwy: (0, 0), thr: Vec2::ZERO, u: Vec2::new(0.0, 1.0), s: Vec2::new(-1.0, 0.0), len: 900.0, width: 25.0, start: -5.0, ref_h: 100.0, alt: 300.0, d: 1000.0, b: 900.0, aim: 110.0, ra: Vec2::new(0.0, -10.0), rdir: Vec2::new(0.0, 1.0), side: 1.0 };
        (pat, fr)
    }

    /// A light aircraft flies the whole circuit and lands, banking in the turns.
    #[test]
    fn a_circuit_is_flown_and_landed() {
        let (pat, fr) = flat_site();
        let mut c = Craft::new(1, Ty::High, Role::Circuit, 0, fr, pat.pt(0.0, 0.0), 100.0, 0.0, 7);
        c.v = 30.0;
        c.laps = 0;
        c.set(Leg::Upwind);
        let mut seen = Vec::new();
        let mut max_bank = 0.0f32;
        let mut stopped = false;
        let mut max_h = 0.0f32;
        for _ in 0..(900.0 / 0.05) as usize {
            if !seen.contains(&c.leg) {
                seen.push(c.leg);
            }
            max_bank = max_bank.max(c.bank.abs());
            max_h = max_h.max(c.h - 100.0);
            if c.circuit(0.05, &pat, 100.0, (true, true)) {
                stopped = true;
                break;
            }
        }
        assert!(stopped, "legs flown: {seen:?}");
        for l in [Leg::Upwind, Leg::Crosswind, Leg::Downwind, Leg::Base, Leg::Final, Leg::Flare, Leg::Rollout] {
            assert!(seen.contains(&l), "{l:?} not flown: {seen:?}");
        }
        assert!(max_bank > 0.3 && max_bank < 0.5, "bank {max_bank}");
        assert!((max_h - 300.0).abs() < 40.0, "circuit height {max_h}");
        let (a, cc) = pat.ac(c.p);
        assert!(a > 0.0 && a < pat.len && cc.abs() < 8.0, "stopped at {a}, {cc} off the centreline");
    }

    /// Kept from turning base, it extends downwind, then orbits.
    #[test]
    fn blocked_traffic_extends_downwind() {
        let (pat, fr) = flat_site();
        let mut c = Craft::new(1, Ty::Low, Role::Circuit, 0, fr, pat.pt(200.0, pat.d), 400.0, std::f32::consts::PI, 7);
        c.v = 45.0;
        c.set(Leg::Downwind);
        let mut orbited = false;
        for _ in 0..(240.0 / 0.05) as usize {
            c.circuit(0.05, &pat, 100.0, (false, true));
            assert!(c.leg != Leg::Base);
            orbited |= c.leg == Leg::Orbit;
        }
        assert!(orbited);
    }

    /// The parachutist lands near the target, into the wind.
    #[test]
    fn a_parachutist_lands_on_the_target() {
        let fr = Frame::at(0.5, 0.1);
        let wind = Vec2::new(3.0, 0.0);
        let mut j = Jumper { site: 0, fr, p: Vec2::new(-300.0, 200.0), h: 4000.0, vel: Vec2::new(0.0, 40.0), vs: 0.0, hdg: 0.0, bank: 0.0, phase: 0, t: 0.0, target: Vec2::ZERO, open_at: 1000.0, gh: 0.0, seed: 3 };
        for _ in 0..(600.0 / 0.05) as usize {
            jumper_step(&mut j, 0.05, wind);
            if j.phase == 3 {
                break;
            }
        }
        assert_eq!(j.phase, 3);
        assert!(j.p.length() < 120.0, "landed {:.0} m from the target", j.p.length());
    }

    /// Taxiing reaches the end of a path that starts behind it, round tight corners.
    #[test]
    fn taxiing_gets_there() {
        let (_, fr) = flat_site();
        for v_max in [2.5f32, 6.0] {
            let mut c = Craft::new(1, Ty::Glider, Role::Glider, 0, fr, Vec2::ZERO, 0.0, 0.0, 7);
            c.go(Leg::LineUp, vec![Vec2::new(-12.0, -6.0), Vec2::new(-20.0, 4.0), Vec2::new(-20.0, 7.0)]);
            let mut done = false;
            for _ in 0..(120.0 / 0.05) as usize {
                if c.taxi(0.05, v_max, 0.0) {
                    done = true;
                    break;
                }
            }
            assert!(done, "stuck at {:?} heading {}", c.p, c.hdg);
        }
    }

    /// The circuit gives way to the player: no base turn while they come in
    /// on final, no landing or line-up while they are on the runway.
    #[test]
    fn the_player_is_given_way_to() {
        let (pat, fr) = flat_site();
        let th = |_: DVec3, _: f64| 0.0;
        let gr = |_: f64, _: f64| None;
        let ot = |_: u32| None;
        let env_with = |player: Option<Player>| Env { utc: 12.0, doy: 180.0, wind_from: 0.0, wind: 3.0, rain: 0.0, storms: 0.0, clouds: 0.0, sun: fr.u, thermal: &th, ground: &gr, player, others: &ot };
        let at = |a: f32, c: f32, h: f32| fr.world(pat.pt(a, c), (pat.ref_h + h) as f64);
        let along = fr.dir3(pat.u.extend(0.0)) * 35.0;
        let me = {
            let mut c = Craft::new(1, Ty::High, Role::Circuit, 0, fr, pat.pt(-pat.b - 10.0, pat.d), pat.ref_h + 260.0, std::f32::consts::PI, 3);
            c.set(Leg::Downwind);
            c
        };
        let none = Others::default();
        // Nobody about: turn base.
        assert!(base_clear(&me, &pat, &[], &env_with(None), &none, &fr));
        // The player 3 km out on final, coming in: extend.
        let on_final = Player { pos: at(-3000.0, 0.0, 180.0), vel: along, ground: false };
        assert!(!base_clear(&me, &pat, &[], &env_with(Some(on_final)), &none, &fr));
        // The player flying away from the field: no matter.
        let away = Player { pos: at(-3000.0, 0.0, 180.0), vel: -along, ground: false };
        assert!(base_clear(&me, &pat, &[], &env_with(Some(away)), &none, &fr));
        // The player on the runway: nobody lands or lines up.
        let rolling = Player { pos: at(300.0, 0.0, 0.0), vel: along, ground: true };
        let mut fin = me.clone();
        fin.p = pat.pt(-300.0, 0.0);
        fin.set(Leg::Final);
        assert!(!land_clear(&fin, &pat, &[], &env_with(Some(rolling)), &none, &fr));
        assert!(!lineup_clear(0, &pat, &[], &env_with(Some(rolling)), &none, &fr));
        assert!(land_clear(&fin, &pat, &[], &env_with(None), &none, &fr));
        // The airport traffic's arrival far out on final: extend too.
        assert!(!base_clear(&me, &pat, &[], &env_with(None), &Others { final_at: Some(3000.0), ..Default::default() }, &fr));
    }

    /// The models' constants agree with the meshes.
    #[test]
    fn model_count_matches() {
        assert_eq!(models().len() as u32, models::N_MESHES);
    }
}
