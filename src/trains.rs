//! Trains on the railways below: regional multiple units, intercity and
//! high-speed trains on the main lines, freight trains of mixed wagons,
//! metros, light rail and trams, with their lights at night, and rolling
//! stock standing in the yards.
//!
//! Where they run (net.rs): the track of the vector tiles, joined into
//! lines, laid exactly where the scenery draws its rails, on the bridges'
//! decks and hidden in the tunnels. Which trains run where depends on the
//! line: the main lines (those the zoom-9 tiles keep) have the expresses,
//! the regionals and most of the freight; branch lines regional trains and
//! the odd freight; the metros, light rail and trams their own. How many by
//! the local solar hour: the passenger trains from about 05:00 to past
//! midnight, busiest at the rush hours, the freight round the clock and
//! more of it at night. They are sent out by the place and the date, so
//! the same flight sees the same trains.
//!
//! How they run: each train is a consist of cars whose bogies (or, on
//! articulated sets, joints) are put on the line one by one, so it bends
//! through the curves car by car; it keeps to the line's speed (the
//! train's own top speed, the curves' limits looked ahead within its
//! braking distance), accelerates and brakes as its kind can, stops at the
//! stations it calls at (all of them for the regionals, metros and trams;
//! the big ones for the expresses; none for the freight), keeps its
//! distance from the train ahead and never runs into one (a single line is
//! entered only when no train is coming the other way), runs on through the
//! junctions or turns off at the switches, and at a buffer stop waits and
//! goes back the way it came. Double track is worked one way a line.
//!
//! Levels of detail: the full models (bodies, bogies on the curve,
//! pantographs) near, one light model a car out to the middle distance, a
//! strip of plain boxes (four cars a box) out to the reach of the setting,
//! nothing beyond; the trains far off are steered (speed, stops, gaps) a
//! few times a second only, though they move every frame. At night the
//! passenger cars' windows are lit (sprites a car where the windows are too
//! small to see), the leading cab shows its headlights and the last car
//! its red tail lights. The liveries are generic and made up.
//!
//! What is simplified or made up: the tiles carry no timetables, speed
//! limits, electrification or track usage, so the services, their speeds
//! (the curves aside) and which lines are electric are invented from the
//! line's kind and region; the platforms are where the station points
//! project onto the tracks; the catenary is not drawn (the pantographs are
//! raised to nothing); road traffic does not stop at level crossings and
//! trains do not wait for each other at flat crossings of two lines; trams
//! and street-running light rail run over the road traffic's lanes; new
//! trains appear out of sight (or beyond the far models' reach) and leave
//! at the edge of what was read, or, when held up out of sight for long,
//! are taken away.

pub mod models;
pub mod net;

use crate::geo;
use crate::graphics::Level;
use crate::render::{Inst, MeshVertex};
use crate::sources::Sources;
use glam::{DVec3, Mat4, Vec3};
use models::{dims, EMU_CAB, EMU_MID, COACH, LOCO_E, LOCO_D, HS_END, HS_MID, METRO, TRAM_END, TRAM_MID, FLAT_2, FLAT_1, TANK, HOPPER, VAN};
use net::{hash, Line, Net, END_BUFFER, END_OPEN};
use std::sync::Arc;

/// The first mesh id of the trains among the instanced solids (game/setup.rs `solids`).
pub const BASE: u32 = crate::boats::BASE + crate::boats::N_MESHES;

pub fn models() -> Vec<(Vec<MeshVertex>, Vec<u32>)> {
    models::build()
}

/// What the setting allows: the most trains running, how far round the
/// camera the railway is read (m), and how far the full models, the middle
/// ones and the far strips are drawn, and the yards' standing stock.
#[derive(Clone, Copy, Debug)]
pub struct Caps {
    pub max: usize,
    pub reach: f64,
    pub near: f64,
    pub mid: f64,
    pub far: f64,
    pub yard: f64,
    /// trains against the timetable's count
    pub busy: f64,
    pub insts: usize,
}

pub fn caps(level: Level) -> Caps {
    match level {
        Level::Off => Caps { max: 0, reach: 0.0, near: 0.0, mid: 0.0, far: 0.0, yard: 0.0, busy: 0.0, insts: 0 },
        Level::Low => Caps { max: 16, reach: 5000.0, near: 300.0, mid: 1500.0, far: 4000.0, yard: 1200.0, busy: 0.7, insts: 700 },
        Level::Medium => Caps { max: 36, reach: 6500.0, near: 450.0, mid: 2200.0, far: 5500.0, yard: 2000.0, busy: 1.0, insts: 1400 },
        Level::High | Level::Ultra => Caps { max: 60, reach: 8000.0, near: 650.0, mid: 3000.0, far: 7000.0, yard: 3000.0, busy: 1.3, insts: 2400 },
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Regional,
    Intercity,
    HighSpeed,
    Freight,
    Metro,
    Tram,
    Light,
    Narrow,
    Heritage,
}
pub const KINDS: [Kind; 9] = [Kind::Regional, Kind::Intercity, Kind::HighSpeed, Kind::Freight, Kind::Metro, Kind::Tram, Kind::Light, Kind::Narrow, Kind::Heritage];

/// A kind's top speed (m/s), acceleration and service braking (m/s²), and time at a stop (s).
fn perf(k: Kind) -> (f64, f64, f64, f64) {
    match k {
        Kind::Regional => (39.0, 0.8, 0.8, 40.0),
        Kind::Intercity => (44.0, 0.35, 0.6, 90.0),
        Kind::HighSpeed => (83.0, 0.4, 0.6, 120.0),
        Kind::Freight => (28.0, 0.15, 0.35, 0.0),
        Kind::Metro => (22.0, 1.0, 1.0, 25.0),
        Kind::Tram => (14.0, 1.1, 1.1, 20.0),
        Kind::Light => (22.0, 1.0, 1.0, 25.0),
        Kind::Narrow => (22.0, 0.6, 0.7, 40.0),
        Kind::Heritage => (17.0, 0.3, 0.5, 120.0),
    }
}

/// Does a train of this kind call at a stop?
fn calls(k: Kind, st: &net::Stop) -> bool {
    match k {
        Kind::Regional | Kind::Narrow | Kind::Heritage => st.kind <= net::ST_HALT,
        Kind::Intercity | Kind::HighSpeed => st.kind == net::ST_STATION && st.major,
        Kind::Freight => false,
        Kind::Metro => st.kind == net::ST_METRO || st.kind == net::ST_STATION,
        Kind::Tram | Kind::Light => true,
    }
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
    fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.next()
    }
    fn pick(&mut self, n: usize) -> usize {
        ((self.next() * n as f64) as usize).min(n.saturating_sub(1))
    }
}

// --------------------------------------------------------------- liveries

/// Passenger liveries (linear): body and accent; made-up operators.
const PAX: [([f32; 3], [f32; 3]); 9] = [
    ([0.66, 0.66, 0.64], [0.45, 0.02, 0.02]),
    ([0.66, 0.66, 0.64], [0.02, 0.07, 0.3]),
    ([0.4, 0.42, 0.44], [0.6, 0.4, 0.02]),
    ([0.32, 0.02, 0.02], [0.62, 0.62, 0.6]),
    ([0.02, 0.06, 0.22], [0.55, 0.55, 0.53]),
    ([0.02, 0.14, 0.06], [0.6, 0.55, 0.3]),
    ([0.6, 0.45, 0.03], [0.05, 0.05, 0.06]),
    ([0.66, 0.66, 0.64], [0.03, 0.25, 0.1]),
    ([0.55, 0.12, 0.02], [0.5, 0.5, 0.5]),
];
/// Locomotives' (freight operators').
const LOCOS: [([f32; 3], [f32; 3]); 6] = [([0.5, 0.06, 0.02], [0.6, 0.55, 0.5]), ([0.6, 0.4, 0.02], [0.04, 0.04, 0.05]), ([0.03, 0.06, 0.2], [0.6, 0.6, 0.6]), ([0.06, 0.18, 0.08], [0.55, 0.45, 0.05]), ([0.15, 0.15, 0.16], [0.55, 0.15, 0.02]), ([0.62, 0.62, 0.6], [0.05, 0.12, 0.35])];
/// Wagons: rusty browns, greys, black tanks, the odd colour.
const WAGONS: [[f32; 3]; 8] = [[0.16, 0.06, 0.03], [0.22, 0.09, 0.04], [0.12, 0.12, 0.12], [0.3, 0.3, 0.29], [0.04, 0.04, 0.045], [0.08, 0.12, 0.2], [0.35, 0.18, 0.05], [0.5, 0.5, 0.48]];

// --------------------------------------------------------------- trains

#[derive(Clone, Copy, Debug)]
struct Car {
    t: u8,
    /// from the train's head to the car's middle (m)
    mid: f32,
    /// facing the train's rear (a cab at the back)
    flip: bool,
    tint: [f32; 3],
    accent: [f32; 3],
    panto: bool,
    scale: [f32; 3],
}

/// A stretch of line a train has run along, newest last: on `chain`, it
/// ran `run` m up to `b` going `dir`.
#[derive(Clone, Copy, Debug, Default)]
struct Span {
    chain: u32,
    b: f64,
    dir: i8,
    run: f64,
}

const SPANS: usize = 8;

#[derive(Clone, Debug)]
struct Train {
    kind: Kind,
    cars: Vec<Car>,
    len: f64,
    spans: [Span; SPANS],
    ns: usize,
    v: f64,
    vmax: f64,
    acc: f64,
    dec: f64,
    target: f64,
    /// at a stop or a buffer stop: time left there
    dwell: f64,
    /// then back the way it came
    reverse: bool,
    /// the last stop called at (chain, where)
    served: (u32, f64),
    /// where it goes on at the end of this chain, and where it turns off along it
    next: Option<net::Link>,
    turn: Option<(f64, net::Link)>,
    /// switches ahead up to here are decided
    turns_to: f64,
    /// stopped (not at a stop) this long, and facing a train coming the other way
    wait: f64,
    facing: bool,
    /// until the next look ahead (s)
    ctl: f64,
    rng: Rng,
    seed: u64,
    dist: f64,
    gone: bool,
}

impl Train {
    fn cur(&self) -> Span {
        self.spans[self.ns - 1]
    }
    fn s(&self) -> f64 {
        self.cur().b
    }
    fn dir(&self) -> i8 {
        self.cur().dir
    }
    fn push(&mut self, sp: Span) {
        if self.ns == SPANS {
            self.spans.copy_within(1.., 0);
            self.ns -= 1;
        }
        self.spans[self.ns] = sp;
        self.ns += 1;
        // (The oldest are dropped once the newer ones hold the whole train.)
        while self.ns > 1 {
            let held: f64 = self.spans[1..self.ns].iter().map(|s| s.run).sum();
            if held < self.len + 30.0 {
                break;
            }
            self.spans.copy_within(1..self.ns, 0);
            self.ns -= 1;
        }
    }
    /// Where on the line the train is `d` m behind its head: (chain, s).
    fn behind(&self, d: f64) -> (u32, f64) {
        let mut rem = d;
        for k in (0..self.ns).rev() {
            let sp = self.spans[k];
            if rem <= sp.run || k == 0 {
                return (sp.chain, sp.b - sp.dir as f64 * rem);
            }
            rem -= sp.run;
        }
        unreachable!()
    }
    fn passenger(&self) -> bool {
        !matches!(self.kind, Kind::Freight)
    }
}

/// A point on the line, on or (off a chain's end) past it: where it is, the
/// way on, and whether it is in a tunnel.
fn locate(net: &Net, chain: u32, s: f64) -> (DVec3, DVec3, bool) {
    let ch = &net.chains[chain as usize];
    if ch.closed || (0.0..=ch.len).contains(&s) {
        let (p, t) = ch.at(s);
        return (p, t, ch.hidden(s));
    }
    // Past an end: on along the straightest link there, else straight on.
    let (e, over) = if s < 0.0 { (0, -s) } else { (1, s - ch.len) };
    if let Some(l) = ch.links[e].first() {
        let o = &net.chains[l.chain as usize];
        let s2 = l.s + l.dir as f64 * over;
        if o.closed || (0.0..=o.len).contains(&s2) {
            let (p, t) = o.at(s2);
            // (The way on along our chain's sense: out of the end for the far end.)
            let t = t * (l.dir as f64) * if e == 1 { 1.0 } else { -1.0 };
            return (p, t, o.hidden(s2));
        }
    }
    let (p, t) = ch.at(if e == 0 { 0.0 } else { ch.len });
    (p + t * if e == 0 { -over } else { over }, t, ch.hidden(s))
}

/// A train's occupation of a chain, for the others to keep clear of.
#[derive(Clone, Copy, Debug)]
struct Occ {
    chain: u32,
    lo: f64,
    hi: f64,
    dir: i8,
    train: u32,
}

/// Standing stock in a yard: where and how a car stands.
#[derive(Clone, Copy, Debug)]
struct Stand {
    pos: DVec3,
    right: Vec3,
    up: Vec3,
    fwd: Vec3,
    t: u8,
    tint: [f32; 3],
    accent: [f32; 3],
}

#[derive(Default)]
pub struct Trains {
    loader: Option<net::Loader>,
    net: Option<Arc<Net>>,
    asked: Option<(u32, u32)>,
    list: Vec<Train>,
    occ: Vec<Occ>,
    spawn_t: f64,
    spawned: u64,
    weights: Vec<f64>,
    day: u32,
    yard: Vec<Stand>,
    yard_at: Option<DVec3>,
    yard_t: f64,
    /// what was drawn this frame: trains, instances; the nearest train (m)
    pub drawn: (usize, usize),
    pub nearest: f64,
    caps: Option<Caps>,
}

/// Local solar hour at a position.
fn local_hour(utc: f64, p: DVec3) -> f64 {
    (utc + geo::pos_to_lla(p).1.to_degrees() / 15.0).rem_euclid(24.0)
}

/// Passenger service through the day (0..1): nothing from about 01:00 to
/// 05:00, peaks at the rush hours. Freight round the clock, more at night.
pub fn service(hour: f64, freight: bool) -> f64 {
    let ss = |a: f64, b: f64, x: f64| {
        let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    if freight {
        let night = 1.0 - ss(5.0, 7.0, hour) * (1.0 - ss(20.0, 22.0, hour));
        return 0.6 + 0.4 * night;
    }
    let h = if hour < 4.0 { hour + 24.0 } else { hour };
    let on = ss(4.8, 6.2, h) * (1.0 - ss(24.3, 25.3, h));
    let bump = |c: f64, w: f64| (-((h - c) / w).powi(2)).exp();
    on * (0.55 + 0.45 * (bump(7.8, 1.5) + bump(17.5, 1.8)).min(1.0) - 0.25 * ss(20.0, 23.0, h))
}

/// Trains an hour each way on a line at the peak, and their average speed (stops included, m/s).
fn line_rate(l: Line) -> (f64, f64) {
    match l {
        Line::Main => (10.0, 30.0),
        Line::Branch => (3.0, 22.0),
        Line::Narrow => (2.0, 14.0),
        Line::Heritage => (0.5, 10.0),
        Line::Metro => (15.0, 11.0),
        Line::Tram => (10.0, 6.0),
        Line::Light => (8.0, 9.0),
    }
}

impl Trains {
    pub fn count(&self) -> usize {
        self.list.len()
    }

    /// For the log: trains within 3 km, running, held up (stopped, not at a stop).
    pub fn census(&self) -> (usize, usize, usize) {
        let near = self.list.iter().filter(|t| t.dist < 3000.0).count();
        let moving = self.list.iter().filter(|t| t.v > 0.5).count();
        let held = self.list.iter().filter(|t| t.wait > 10.0).count();
        (near, moving, held)
    }

    /// The nearest moving train of a kind (`Kind` as its index in KINDS, -1
    /// any, -2 any on a bridge) to `p`: its leading car's middle, the way it
    /// runs, its length (--train-view).
    pub fn view_target(&self, kind: i32, p: DVec3) -> Option<(DVec3, DVec3, f64)> {
        let net = self.net.as_deref()?;
        let on_bridge = |t: &Train| {
            let (c, s) = t.behind(t.cars[0].mid as f64);
            let ch = &net.chains[c as usize];
            (0.0..=ch.len).contains(&s) && ch.seg[ch.seg_at(s).0] & 2 != 0
        };
        let best = self
            .list
            .iter()
            .filter(|t| !t.gone && (kind == -1 || kind == -2 && on_bridge(t) || KINDS.get(kind as usize) == Some(&t.kind)))
            .map(|t| {
                let c = &t.cars[0];
                let (ch, s) = t.behind(c.mid as f64);
                let (q, _, hidden) = locate(net, ch, s);
                (t, q, (q - p).length() + if t.v < 1.0 { 3e4 } else { 0.0 } + if hidden { 1e5 } else { 0.0 })
            })
            .min_by(|a, b| a.2.total_cmp(&b.2))?;
        let (t, q, _) = best;
        let d = dims(t.cars[0].t);
        let (ch, s) = t.behind((t.cars[0].mid - d.bog) as f64);
        let (f, ..) = locate(net, ch, s);
        let (ch, s) = t.behind((t.cars[0].mid + d.bog) as f64);
        let (r, ..) = locate(net, ch, s);
        Some((q, (f - r).normalize_or(DVec3::X), t.len))
    }

    fn ask(&mut self, src: &Arc<Sources>, cam: DVec3, reach: f64) {
        let loader = self.loader.get_or_insert_with(|| net::Loader::start(src.clone()));
        let (la, lo, _) = geo::pos_to_lla(cam);
        let c = geo::TileId::at(la, lo, net::Z);
        if self.asked != Some((c.x, c.y)) {
            self.asked = Some((c.x, c.y));
            loader.ask(net::Ask { centre: (c.x, c.y), cam, reach });
        }
        if let Ok(n) = loader.got.try_recv() {
            let n: Arc<Net> = Arc::from(n);
            // The trains running carry on on the new network, from where they are.
            if let Some(old) = self.net.as_deref() {
                for t in self.list.iter_mut() {
                    let (ch, s) = (t.cur().chain, t.s());
                    let o = &old.chains[ch as usize];
                    let (p, _, _) = locate(old, ch, s);
                    let (_, way) = o.p2_at(s);
                    let way = way * t.dir() as f64;
                    let q = n.to2(p);
                    match n.nearest(q, 3.0, Some(o.line.family()), None) {
                        Some((c2, s2, _, tc)) => {
                            let dir = if tc.dot(way) >= 0.0 { 1 } else { -1 };
                            t.spans = [Span::default(); SPANS];
                            t.spans[0] = Span { chain: c2, b: s2, dir, run: t.len + 50.0 };
                            t.ns = 1;
                            t.next = None;
                            t.turn = None;
                            t.turns_to = s2;
                            t.served = (u32::MAX, 0.0);
                            t.ctl = 0.0;
                        }
                        None => t.gone = true,
                    }
                }
                self.list.retain(|t| !t.gone);
            }
            self.net = Some(n);
            self.yard_at = None;
        }
    }

    /// Moves the trains on, sends new ones out and takes away those gone.
    #[allow(clippy::too_many_arguments)]
    pub fn step(&mut self, dt: f64, cam: DVec3, level: Level, src: &Arc<Sources>, utc: f64, doy: f64, visible: &dyn Fn(DVec3, f64) -> bool) {
        let caps = caps(level);
        self.caps = Some(caps);
        if caps.max == 0 {
            self.list.clear();
            self.yard.clear();
            return;
        }
        self.ask(src, cam, caps.reach);
        let Some(net) = self.net.clone() else { return };
        let day = doy.floor() as u32;
        if day != self.day {
            self.day = day;
            self.yard_at = None;
        }
        // Who is where on the line, for keeping apart.
        self.occ.clear();
        for (i, t) in self.list.iter().enumerate() {
            let mut rem = t.len;
            for k in (0..t.ns).rev() {
                let sp = t.spans[k];
                let r = if k == 0 { rem } else { sp.run.min(rem) };
                let a = sp.b - sp.dir as f64 * r;
                self.occ.push(Occ { chain: sp.chain, lo: a.min(sp.b), hi: a.max(sp.b), dir: sp.dir, train: i as u32 });
                rem -= r;
                if rem <= 0.0 {
                    break;
                }
            }
        }
        // Steer (the far ones less often) and move.
        let n = self.list.len();
        for i in 0..n {
            let (p, ..) = {
                let t = &self.list[i];
                locate(&net, t.cur().chain, t.s())
            };
            let d = (p - cam).length();
            let t = &mut self.list[i];
            t.dist = d;
            t.ctl -= dt;
            if t.ctl <= 0.0 {
                let every = if d < 2000.0 { 0.0 } else if d < 5000.0 { 0.25 } else { 0.5 };
                let span = every - t.ctl.min(0.0);
                t.ctl = every;
                control(t, &net, &self.occ, i as u32, span.max(dt));
                let vis = d < caps.far && visible(p - cam, t.len.min(400.0));
                if t.wait > 45.0 && (!vis || d > 1500.0) || t.facing && t.wait > 20.0 && !vis || d > caps.reach + 800.0 {
                    t.gone = true;
                }
            }
            run(t, &net, dt);
        }
        self.list.retain(|t| !t.gone);
        // New trains, now and then.
        self.spawn_t -= dt;
        if self.spawn_t <= 0.0 {
            self.spawn_t = 2.0;
            self.send_out(&net, cam, utc, day, &caps, visible);
        }
        // The yards' standing stock near the camera (placed again as it moves on).
        self.yard_t -= dt;
        if self.yard_t <= 0.0 && self.yard_at.is_none_or(|p| (p - cam).length() > 250.0) {
            self.yard_t = 1.0;
            self.yard_at = Some(cam);
            self.stand(&net, cam, caps.yard, day);
        }
    }

    /// Sends out trains towards the timetable's count (`caps.busy` of it),
    /// where they are not seen appearing (anywhere, the first time).
    fn send_out(&mut self, net: &Net, cam: DVec3, utc: f64, day: u32, caps: &Caps, visible: &dyn Fn(DVec3, f64) -> bool) {
        let hour = local_hour(utc, cam);
        let cam2 = net.to2(cam);
        self.weights.clear();
        let mut want = 0.0;
        for ch in &net.chains {
            let (rate, v) = line_rate(ch.line);
            let freight = matches!(ch.line, Line::Main | Line::Branch);
            let sv = if freight { 0.7 * service(hour, false) + 0.3 * service(hour, true) } else { service(hour, false) };
            let sv = if ch.line == Line::Heritage && !(9.0..18.0).contains(&hour) { 0.0 } else { sv };
            let e = ch.len * rate * sv / (3600.0 * v);
            // (Near the camera first: the far ones are hardly seen, and the
            // count is capped.)
            let d = (ch.p2[ch.p2.len() / 2] - cam2).length() - ch.len * 0.5;
            let near = 1.0 / (1.0 + (d.max(0.0) / 2500.0).powi(2));
            want += e * near;
            self.weights.push(e * near);
        }
        let want = ((want * caps.busy).round() as usize).min(caps.max);
        let first = self.list.is_empty();
        let tries = if first { want * 3 } else { 3 };
        let total: f64 = self.weights.iter().sum();
        if total <= 0.0 {
            return;
        }
        let mut rng = Rng(hash(net.centre.0 as u64 ^ (net.centre.1 as u64) << 24 ^ (day as u64) << 48 ^ self.spawned.wrapping_mul(0x9E37)));
        for _ in 0..tries {
            if self.list.len() >= want {
                break;
            }
            self.spawned += 1;
            let mut pick = rng.next() * total;
            let mut c = 0;
            for (k, w) in self.weights.iter().enumerate() {
                if pick < *w {
                    c = k;
                    break;
                }
                pick -= w;
            }
            let ch = &net.chains[c];
            let kind = choose_kind(ch, hour, &mut rng);
            let seed = rng.0 ^ hash(ch.seed);
            let mut t = consist(kind, ch, seed);
            // Which way: the line's, or on a single line the way any train on it is going.
            let dir = if ch.dir != 0 { ch.dir } else { self.occ.iter().find(|o| o.chain == c as u32).map_or(if rng.next() < 0.5 { 1 } else { -1 }, |o| o.dir) };
            if !ch.closed && ch.len < t.len + 20.0 && ch.links[if dir > 0 { 0 } else { 1 }].is_empty() {
                continue;
            }
            // Head somewhere along, the whole train on the line behind it
            // (of three tries, the nearest the camera).
            let along = |rng: &mut Rng, lo: f64, hi: f64| {
                let mut best = (f64::INFINITY, 0.0);
                for _ in 0..3 {
                    let x = rng.range(lo, hi);
                    let d = (ch.p2_at(x).0 - cam2).length();
                    if d < best.0 {
                        best = (d, x);
                    }
                }
                best.1
            };
            let s = if ch.closed {
                along(&mut rng, 0.0, ch.len)
            } else if ch.len > t.len + 20.0 {
                if dir > 0 { along(&mut rng, t.len + 10.0, ch.len - 10.0) } else { along(&mut rng, 10.0, ch.len - t.len - 10.0) }
            } else if dir > 0 {
                ch.len - 5.0
            } else {
                5.0
            };
            // Clear of the others, and not seen appearing.
            let clear = self.occ.iter().all(|o| o.chain != c as u32 || o.hi < s.min(s - dir as f64 * t.len) - 400.0 || o.lo > s.max(s - dir as f64 * t.len) + 400.0);
            if !clear {
                continue;
            }
            t.spans[0] = Span { chain: c as u32, b: s, dir, run: t.len + 50.0 };
            t.ns = 1;
            t.turns_to = s;
            let (ph, ..) = locate(net, c as u32, s);
            let (ch2, s2) = t.behind(t.len * 0.5);
            let (pm, ..) = locate(net, ch2, s2);
            let d = (pm - cam).length();
            if !first && d < caps.far + 500.0 && (visible(ph - cam, 30.0) || visible(pm - cam, t.len * 0.5)) {
                continue;
            }
            // (Running at the line's pace, unless at its end.)
            t.v = (t.vmax * 0.7).min(ch.vlim[ch.seg_at(s).0] as f64);
            self.occ.push(Occ { chain: c as u32, lo: s.min(s - dir as f64 * t.len), hi: s.max(s - dir as f64 * t.len), dir, train: self.list.len() as u32 });
            self.list.push(t);
        }
    }

    /// Wagons and coaches standing in the yards and sidings within `r`.
    fn stand(&mut self, net: &Net, cam: DVec3, r: f64, day: u32) {
        self.yard.clear();
        let cam2 = net.to2(cam);
        for sd in &net.sidings {
            let m = net.to2(sd.pts[sd.pts.len() / 2]);
            if (m - cam2).length() > r + sd.len * 0.5 || self.yard.len() > 600 {
                continue;
            }
            let mut rng = Rng(hash(sd.seed ^ (day as u64 / 3) << 32));
            if rng.next() < 0.45 {
                continue;
            }
            // A cut of wagons (or coaches) from one end.
            let coaches = rng.next() < 0.2;
            let fill = rng.range(0.35, 0.9) * sd.len;
            let from_end = rng.next() < 0.5;
            let mut s = 4.0;
            let block = [FLAT_2, FLAT_1, TANK, HOPPER, VAN][rng.pick(5)];
            let livery = PAX[rng.pick(PAX.len())];
            while s < fill {
                let t = if coaches { COACH } else if rng.next() < 0.6 { block } else { [FLAT_2, TANK, HOPPER, VAN][rng.pick(4)] };
                let d = dims(t);
                let mid = s + d.len as f64 * 0.5;
                if mid + d.len as f64 * 0.5 > sd.len - 4.0 {
                    break;
                }
                let at = |x: f64| sd.at(if from_end { sd.len - x } else { x }).0;
                let (pf, pr) = (at(mid - d.bog as f64), at(mid + d.bog as f64));
                let pos = (pf + pr) * 0.5;
                let up = pos.normalize();
                let fwd = (pf - pr).normalize_or(DVec3::X);
                let right = fwd.cross(up).normalize();
                let upv = right.cross(fwd);
                let (tint, accent) = if coaches { livery } else { (WAGONS[rng.pick(WAGONS.len())], [0.3, 0.3, 0.3]) };
                self.yard.push(Stand { pos, right: right.as_vec3(), up: upv.as_vec3(), fwd: fwd.as_vec3(), t, tint, accent });
                s += d.len as f64 + 0.9;
            }
        }
    }

    /// The trains in view as instanced solids, and their lights at night.
    #[allow(clippy::too_many_arguments)]
    pub fn instances(&mut self, cam: DVec3, night: bool, visible: &dyn Fn(DVec3, f64) -> bool, out: &mut Vec<(u32, Inst)>, lights: &mut Vec<crate::airfield::Light>) {
        self.drawn = (0, 0);
        self.nearest = f64::INFINITY;
        let Some(caps) = self.caps else { return };
        let Some(net) = self.net.clone() else { return };
        if caps.max == 0 {
            return;
        }
        let before = out.len();
        let cap = before + caps.insts;
        for t in &self.list {
            if t.dist > caps.far + t.len && !night || out.len() >= cap {
                continue;
            }
            let mut any = false;
            let last = t.cars.len() - 1;
            // Far strips: up to four cars a box.
            let mut strip: Option<(DVec3, usize)> = None;
            for (ci, c) in t.cars.iter().enumerate() {
                let d = dims(c.t);
                let [sx, sy, sz] = c.scale;
                let mid = c.mid as f64;
                let half = (d.bog * sz) as f64;
                let (cf, sf) = t.behind(mid - half);
                let (cr, sr) = t.behind(mid + half);
                let (pf, tf, hf) = locate(&net, cf, sf);
                let (pr, tr, hr) = locate(&net, cr, sr);
                let pos = (pf + pr) * 0.5;
                let rel = pos - cam;
                let dist = rel.length();
                self.nearest = self.nearest.min(dist);
                let hidden = hf && hr;
                let up = pos.normalize();
                let fwd = (pf - pr).normalize_or(tf);
                let right = fwd.cross(up).normalize();
                let upv = right.cross(fwd);
                let pax = d.pax || matches!(c.t, EMU_CAB | HS_END);
                // Lamps: the head's white, the tail's red (model front -z, unless turned).
                let (mut lf, mut lb) = (0.0, 0.0);
                if ci == 0 {
                    if c.flip { lb = 1.0 } else { lf = 1.0 }
                }
                if ci == last {
                    if c.flip { lf = 2.0 } else { lb = 2.0 }
                }
                let lit = if t.passenger() && pax { 1.0 } else { 0.0 };
                if night && !hidden && dist < caps.reach {
                    car_lights(c, ci, last, &d, pos - cam, upv, fwd, right, dist, caps.near, lit > 0.0, lights);
                }
                if hidden || dist > caps.far + 50.0 {
                    strip = None;
                    continue;
                }
                let seed = (hash(t.seed ^ ci as u64) % 1000) as f32 / 1000.0 * 0.4;
                let ext = [c.accent[0], c.accent[1], c.accent[2], 1.0 + lf + 3.0 * lb + 9.0 * lit];
                let tint = [c.tint[0], c.tint[1], c.tint[2], seed];
                if dist > caps.mid {
                    // Strip: from the front of the first car of the box to the back of the last.
                    let front = t.behind(mid - (d.len * sz) as f64 * 0.5);
                    let start = match strip {
                        Some((p, n)) if n < 4 && dist > caps.mid => {
                            strip = Some((p, n + 1));
                            Some(p)
                        }
                        _ => None,
                    };
                    let p0 = start.unwrap_or_else(|| locate(&net, front.0, front.1).0);
                    if start.is_none() {
                        strip = Some((p0, 1));
                    }
                    let end_here = ci == last || strip.is_some_and(|s| s.1 >= 4) || dims(t.cars[ci + 1].t).pax != d.pax;
                    if end_here {
                        let back = t.behind(mid + (d.len * sz) as f64 * 0.5);
                        let p1 = locate(&net, back.0, back.1).0;
                        let c3 = (p0 + p1) * 0.5;
                        let along = p0 - p1;
                        let l = along.length().max(1.0);
                        let f = along / l;
                        let r = f.cross(up).normalize();
                        let u = r.cross(f);
                        if visible(c3 - cam, l * 0.5 + 3.0) {
                            let m = Mat4::from_cols((r * (d.w * sx) as f64).as_vec3().extend(0.0), (u * (d.h * sy) as f64).as_vec3().extend(0.0), (-f * l).as_vec3().extend(0.0), (c3 - cam).as_vec3().extend(1.0));
                            out.push((BASE + if d.pax || pax { models::FAR_PAX } else { models::FAR_FREIGHT }, inst(m, tint, ext)));
                            any = true;
                        }
                        strip = None;
                    }
                    continue;
                }
                strip = None;
                if !visible(rel + up * 2.0, (d.len * sz) as f64 * 0.5 + 2.0) {
                    continue;
                }
                let flip = if c.flip { -1.0 } else { 1.0 };
                let basis = |pos: DVec3, f: DVec3, r: DVec3, u: DVec3| Mat4::from_cols((r * flip * sx as f64).as_vec3().extend(0.0), (u * sy as f64).as_vec3().extend(0.0), (-f * flip * sz as f64).as_vec3().extend(0.0), (pos - cam).as_vec3().extend(1.0));
                let m = basis(pos, fwd, right, upv);
                let near = dist < caps.near;
                out.push((BASE + if near { c.t as u32 } else { models::MID + c.t as u32 }, inst(m, tint, ext)));
                any = true;
                if near {
                    // Bogies on the curve, each turned to the track under it.
                    if !d.joint || c.t == HS_MID {
                        for (p, tt, hid) in [(pf, tf, hf), (pr, tr, hr)] {
                            if d.joint && p == pr && ci != last {
                                continue;
                            }
                            if hid || c.t == TRAM_END || c.t == TRAM_MID {
                                continue;
                            }
                            let f = (tt - up * tt.dot(up)).normalize_or(fwd);
                            let r = f.cross(up).normalize();
                            out.push((BASE + models::M_BOGIE, inst(Mat4::from_cols((r * sx as f64).as_vec3().extend(0.0), up.as_vec3().extend(0.0), (-f * sz as f64).as_vec3().extend(0.0), (p - cam).as_vec3().extend(1.0)), [0.0, 0.0, 0.0, seed], [0.0, 0.0, 0.0, 1.0])));
                        }
                    }
                    if c.panto {
                        let roof = match c.t {
                            LOCO_E => 4.15,
                            HS_END => d.h - 0.02,
                            TRAM_END | TRAM_MID => 3.5,
                            _ => d.h - 0.02,
                        } * sy;
                        let off = match c.t {
                            LOCO_E => -4.5,
                            HS_END => 6.5,
                            EMU_CAB => 6.0,
                            TRAM_MID => 0.0,
                            _ => -5.0,
                        } * sz;
                        let pm = m * Mat4::from_translation(Vec3::new(0.0, roof, off));
                        out.push((BASE + models::M_PANTO, inst(pm, [0.0, 0.0, 0.0, seed], [0.0, 0.0, 0.0, 1.0])));
                    }
                }
            }
            if any {
                self.drawn.0 += 1;
            }
        }
        // The yards' standing stock.
        for st in &self.yard {
            if out.len() >= cap {
                break;
            }
            let rel = st.pos - cam;
            let dist = rel.length();
            let d = dims(st.t);
            if dist > caps.yard + 300.0 || !visible(rel, d.len as f64 * 0.5 + 2.0) {
                continue;
            }
            let near = dist < caps.near * 0.8;
            let m = Mat4::from_cols(st.right.extend(0.0), st.up.extend(0.0), (-st.fwd).extend(0.0), rel.as_vec3().extend(1.0));
            let seed = ((st.pos.x.abs() * 7.0) % 1.0) as f32 * 0.4;
            out.push((BASE + if near { st.t as u32 } else { models::MID + st.t as u32 }, inst(m, [st.tint[0], st.tint[1], st.tint[2], seed], [st.accent[0], st.accent[1], st.accent[2], 1.0])));
            if near {
                for z in [-d.bog, d.bog] {
                    let bm = m * Mat4::from_translation(Vec3::new(0.0, 0.0, z));
                    out.push((BASE + models::M_BOGIE, inst(bm, [0.0, 0.0, 0.0, seed], [0.0, 0.0, 0.0, 1.0])));
                }
            }
        }
        self.drawn.1 = out.len() - before;
    }
}

/// A train's lamps and lit windows as lights (lights.wgsl units: a car's headlight is 60).
#[allow(clippy::too_many_arguments)]
fn car_lights(c: &Car, ci: usize, last: usize, d: &models::Dims, rel: DVec3, up: DVec3, fwd: DVec3, right: DVec3, dist: f64, near: f64, lit: bool, out: &mut Vec<crate::airfield::Light>) {
    use crate::airfield::{Light, L_WHITE};
    if out.len() + 4 > crate::render::MAX_DYN_LIGHTS - 1100 {
        return;
    }
    let len = (d.len * c.scale[2]) as f64;
    let l = |at: DVec3, col: [u8; 3], dir: DVec3, spread: f32, inten: f64| Light { pos: (rel + at).as_vec3().into(), inten: inten as f32, dir: dir.as_vec3().into(), spread, col: [col[0], col[1], col[2], 0], fx: [0, 0, 0, 0] };
    if ci == 0 {
        // Headlights: a pair low down, one high (a single sprite far off).
        let at = fwd * (len * 0.5 + 0.1) + up * 1.0;
        let aim = (fwd - up * 0.1).normalize();
        if dist > 600.0 {
            out.push(l(at, L_WHITE, aim, -0.3, 160.0));
        } else {
            for s in [-1.0, 1.0] {
                out.push(l(at + right * (s * 0.8), L_WHITE, aim, -0.3, 80.0));
            }
        }
    }
    if ci == last {
        let at = -fwd * (len * 0.5 + 0.1) + up * 0.9;
        out.push(l(at, [255, 24, 14], -fwd, -0.2, if dist > 600.0 { 24.0 } else { 12.0 }));
    }
    // Windows: where the windows are too small to see, a glow a car.
    if lit && dist > near {
        // (Two a car, so the train reads as a line of light.)
        let at = up * (d.h as f64 * 0.6 * c.scale[1] as f64);
        if len > 15.0 {
            for k in [-0.25, 0.25] {
                out.push(l(at + fwd * (len * k), [255, 236, 200], DVec3::ZERO, 0.0, 12.0));
            }
        } else {
            out.push(l(at, [255, 236, 200], DVec3::ZERO, 0.0, 12.0 * len / 13.0));
        }
    }
}

fn inst(m: Mat4, tint: [f32; 4], ext: [f32; 4]) -> Inst {
    let c = m.to_cols_array_2d();
    Inst { m: [[c[0][0], c[1][0], c[2][0], c[3][0]], [c[0][1], c[1][1], c[2][1], c[3][1]], [c[0][2], c[1][2], c[2][2], c[3][2]]], tint, ext }
}

// --------------------------------------------------------------- consists

fn choose_kind(ch: &net::Chain, hour: f64, rng: &mut Rng) -> Kind {
    let night = service(hour, false) < 0.05;
    match ch.line {
        Line::Main => {
            let pf = if night { 0.85 } else { 0.3 };
            let r = rng.next();
            if r < pf {
                Kind::Freight
            } else {
                let q = rng.next();
                if q < 0.55 {
                    Kind::Regional
                } else if q < 0.82 || !ch.electric {
                    Kind::Intercity
                } else {
                    Kind::HighSpeed
                }
            }
        }
        Line::Branch => {
            if rng.next() < if night { 0.8 } else { 0.2 } {
                Kind::Freight
            } else {
                Kind::Regional
            }
        }
        Line::Narrow => Kind::Narrow,
        Line::Heritage => Kind::Heritage,
        Line::Metro => Kind::Metro,
        Line::Tram => Kind::Tram,
        Line::Light => Kind::Light,
    }
}

/// A train of a kind for a line: its cars, head first, and its liveries
/// (an operator's colours by the line, the wagons each their own).
fn consist(kind: Kind, ch: &net::Chain, seed: u64) -> Train {
    let mut rng = Rng(hash(seed));
    let line_liv = PAX[(hash(ch.seed ^ kind as u64) % PAX.len() as u64) as usize];
    let loco_liv = LOCOS[rng.pick(LOCOS.len())];
    let mut cars: Vec<(u8, bool, [f32; 3], [f32; 3], bool)> = Vec::new();
    let mut scale = [1.0f32; 3];
    let el = ch.electric;
    match kind {
        Kind::Regional | Kind::Narrow => {
            let units = if kind == Kind::Regional && rng.next() < 0.25 { 2 } else { 1 };
            for _ in 0..units {
                let mids = if kind == Kind::Narrow { rng.pick(2) } else { rng.pick(4) };
                cars.push((EMU_CAB, false, line_liv.0, line_liv.1, el && mids == 0));
                for k in 0..mids {
                    cars.push((EMU_MID, false, line_liv.0, line_liv.1, el && k == 0));
                }
                cars.push((EMU_CAB, true, line_liv.0, line_liv.1, false));
            }
            if kind == Kind::Narrow {
                scale = [0.8, 0.85, 0.62];
            }
        }
        Kind::Intercity | Kind::Heritage => {
            let liv = if kind == Kind::Heritage { [([0.18, 0.03, 0.03], [0.5, 0.4, 0.15]), ([0.03, 0.12, 0.05], [0.5, 0.4, 0.15])][rng.pick(2)] } else { line_liv };
            let loco = if el && kind == Kind::Intercity { LOCO_E } else { LOCO_D };
            cars.push((loco, false, liv.0, liv.1, loco == LOCO_E));
            let n = if kind == Kind::Heritage { 3 + rng.pick(3) } else { 6 + rng.pick(5) };
            for _ in 0..n {
                cars.push((COACH, false, liv.0, liv.1, false));
            }
            if kind == Kind::Intercity && rng.next() < 0.4 {
                cars.push((EMU_CAB, true, liv.0, liv.1, false));
            }
        }
        Kind::HighSpeed => {
            let liv = ([0.68, 0.68, 0.67], line_liv.1);
            cars.push((HS_END, false, liv.0, liv.1, true));
            for _ in 0..8 {
                cars.push((HS_MID, false, liv.0, liv.1, false));
            }
            cars.push((HS_END, true, liv.0, liv.1, false));
        }
        Kind::Freight => {
            let locos = 1 + (rng.next() < 0.3) as usize + if ch.electric { 0 } else { (rng.next() < 0.5) as usize };
            let lt = if el && rng.next() < 0.65 { LOCO_E } else { LOCO_D };
            for _ in 0..locos {
                cars.push((lt, false, loco_liv.0, loco_liv.1, lt == LOCO_E));
            }
            let block = rng.next() < 0.4;
            let bt = [FLAT_2, FLAT_1, TANK, HOPPER, VAN][rng.pick(5)];
            let bcol = WAGONS[rng.pick(WAGONS.len())];
            let n = 12 + rng.pick(if ch.electric { 14 } else { 20 });
            for _ in 0..n {
                let t = if block { bt } else { [FLAT_2, FLAT_1, TANK, HOPPER, VAN, FLAT_2][rng.pick(6)] };
                let col = if block { bcol } else { WAGONS[rng.pick(WAGONS.len())] };
                cars.push((t, false, col, [0.3, 0.3, 0.3], false));
            }
        }
        Kind::Metro => {
            let n = 4 + 2 * rng.pick(3);
            for k in 0..n {
                cars.push((METRO, k == n - 1, line_liv.0, line_liv.1, false));
            }
        }
        Kind::Tram | Kind::Light => {
            let mids = if kind == Kind::Tram { [1, 1, 3][rng.pick(3)] } else { 1 };
            let units = if kind == Kind::Light && rng.next() < 0.4 { 2 } else { 1 };
            for _ in 0..units {
                cars.push((TRAM_END, false, line_liv.0, line_liv.1, false));
                for k in 0..mids {
                    cars.push((TRAM_MID, false, line_liv.0, line_liv.1, k == mids / 2));
                }
                cars.push((TRAM_END, true, line_liv.0, line_liv.1, false));
            }
            if kind == Kind::Light {
                scale = [1.08, 1.06, 1.25];
            }
        }
    }
    // Lay them out head to tail: couplings between, none at the joints.
    let mut out = Vec::with_capacity(cars.len());
    let mut at = 0.0f32;
    for (k, &(t, flip, tint, accent, panto)) in cars.iter().enumerate() {
        let d = dims(t);
        if k > 0 {
            let prev = dims(cars[k - 1].0);
            at += if d.joint && prev.joint && cars[k - 1].0 != HS_END || t == TRAM_MID || cars[k - 1].0 == TRAM_MID { 0.0 } else if t == TRAM_END && cars[k - 1].0 == TRAM_END { 0.9 } else { 0.9 };
        }
        let l = d.len * scale[2];
        out.push(Car { t, mid: at + l * 0.5, flip, tint, accent, panto, scale });
        at += l;
    }
    let (vmax, acc, dec, _) = perf(kind);
    let vmax = if kind == Kind::Regional && !el { 33.0 } else { vmax };
    Train { kind, cars: out, len: at as f64, spans: [Span::default(); SPANS], ns: 1, v: 0.0, vmax, acc, dec, target: 0.0, dwell: 0.0, reverse: false, served: (u32::MAX, 0.0), next: None, turn: None, turns_to: 0.0, wait: 0.0, facing: false, ctl: 0.0, rng, seed, dist: 0.0, gone: false }
}

// --------------------------------------------------------------- running

/// Looks ahead: the speed to make for (curves, stops, the end of the line,
/// the train ahead), and where to go on.
fn control(t: &mut Train, net: &Net, occ: &[Occ], me: u32, dt: f64) {
    let sp = t.cur();
    let ch = &net.chains[sp.chain as usize];
    let (s, dir) = (sp.b, sp.dir);
    let df = dir as f64;
    if t.dwell > 0.0 {
        t.dwell -= dt;
        t.target = 0.0;
        t.wait = 0.0;
        if t.dwell <= 0.0 && t.reverse {
            reverse(t);
        }
        return;
    }
    let look = t.v * t.v / (2.0 * t.dec) + 60.0 + t.v * 3.0;
    let dec = t.dec;
    let brake = |dist: f64, v_at: f64| (v_at * v_at + 2.0 * dec * dist.max(0.0)).sqrt();
    let mut target = t.vmax;
    // Curves: ahead, and those the train is in (the whole of it).
    {
        let (i, _) = ch.seg_at(s);
        let n = ch.pts.len();
        let mut k = if dir > 0 { i + 1 } else { i };
        let mut steps = 0;
        loop {
            if k >= n || steps > 400 {
                break;
            }
            let ahead = (ch.cum[k] - s) * df;
            let ahead = if ch.closed { ahead.rem_euclid(ch.len) } else { ahead };
            if ahead > look {
                break;
            }
            target = target.min(brake(ahead, ch.vlim[k] as f64));
            steps += 1;
            if dir > 0 {
                k += 1;
                if k == n && ch.closed {
                    k = 1;
                }
            } else {
                if k == 0 {
                    if ch.closed { k = n - 2 } else { break }
                } else {
                    k -= 1;
                }
            }
        }
        let mut d = 0.0;
        while d < t.len {
            let (c2, s2) = t.behind(d);
            let o = &net.chains[c2 as usize];
            if (0.0..=o.len).contains(&s2) || o.closed {
                target = target.min(o.vlim[o.seg_at(s2).0] as f64);
            }
            d += 25.0;
        }
    }
    // The end of this chain: on along a link, or a buffer stop, or out of what was read.
    let to_end = ch.to_end(s, dir);
    let e = if dir > 0 { 1 } else { 0 };
    let mut free = f64::INFINITY;
    if to_end < look + 100.0 && !ch.closed {
        if t.next.is_none() && ch.end[e] != END_OPEN {
            t.next = pick_link(t, net, occ, me, &ch.links[e]);
        }
        match t.next {
            Some(_) => {}
            None if ch.end[e] == END_OPEN => {}
            None => {
                // A buffer stop (or the way on blocked): stop short of it.
                let room = to_end - if ch.end[e] == END_BUFFER { 6.0 } else { 2.0 };
                target = target.min(brake(room, 0.0).min(if room < 1.0 { 0.0 } else { f64::INFINITY }));
                if room < 1.5 && t.v < 0.3 && ch.end[e] == END_BUFFER {
                    t.dwell = t.rng.range(60.0, 200.0);
                    t.reverse = true;
                    t.v = 0.0;
                }
                free = room;
            }
        }
    }
    // Switches ahead: turn off now and then.
    if t.turn.is_none() {
        for tn in ch.turns.iter().filter(|tn| tn.dir == dir) {
            let ahead = (tn.s - s) * df;
            if ahead < 5.0 || (tn.s - t.turns_to) * df <= 0.0 {
                continue;
            }
            if ahead > look + 100.0 {
                break;
            }
            t.turns_to = tn.s;
            let to = &net.chains[tn.to.chain as usize];
            let p = if t.passenger() && (!to.stops.is_empty() || to.end.contains(&END_BUFFER)) { 0.35 } else { 0.1 };
            if t.rng.next() < p && enter_ok(net, occ, me, tn.to, t.kind) {
                t.turn = Some((tn.s, tn.to));
                break;
            }
        }
    }
    if let Some((ts, _)) = t.turn {
        target = target.min(brake((ts - s) * df, 11.0));
    }
    // A stop to call at.
    if t.kind != Kind::Freight {
        let half = t.len * 0.5;
        let mut best: Option<(f64, f64)> = None;
        for st in &ch.stops {
            if !calls(t.kind, st) || (t.served.0 == sp.chain && (t.served.1 - st.s).abs() < 1.0) {
                continue;
            }
            let mut head = st.s + df * half;
            if !ch.closed {
                head = head.clamp(8.0, ch.len - 8.0);
            }
            let ahead = (head - s) * df;
            if ahead > -3.0 && ahead < look + 200.0 && best.is_none_or(|b| ahead < b.0) {
                best = Some((ahead, st.s));
            }
        }
        if let Some((ahead, at)) = best {
            target = target.min(brake(ahead, 0.0));
            if ahead < 2.0 && t.v < 0.5 {
                t.dwell = perf(t.kind).3 * t.rng.range(0.7, 1.3);
                t.served = (sp.chain, at);
                t.v = 0.0;
                t.target = 0.0;
                return;
            }
        }
    }
    // The train ahead (or coming), on this chain and where it goes on.
    let margin = match t.kind {
        Kind::Tram | Kind::Light => 15.0,
        Kind::Metro => 25.0,
        _ => 45.0,
    };
    let mut gap = f64::INFINITY;
    t.facing = false;
    for o in occ.iter().filter(|o| o.train != me) {
        let ahead = if o.chain == sp.chain {
            let a = if dir > 0 { o.lo - s } else { s - o.hi };
            if ch.closed { a.rem_euclid(ch.len) } else if a < -1.0 && (o.lo - 1.0..=o.hi + 1.0).contains(&s) { 0.0 } else { a }
        } else if let Some(l) = t.next.filter(|l| l.chain == o.chain) {
            let a = if l.dir > 0 { o.lo - l.s } else { l.s - o.hi };
            if a < -1.0 { continue } else { to_end + a.max(0.0) }
        } else if let Some((ts, l)) = t.turn.filter(|x| x.1.chain == o.chain) {
            let a = if l.dir > 0 { o.lo - l.s } else { l.s - o.hi };
            if a < -1.0 { continue } else { (ts - s) * df + a.max(0.0) }
        } else {
            continue;
        };
        if ahead < -1.0 || ahead > look + 400.0 {
            continue;
        }
        if ahead < gap {
            gap = ahead;
            t.facing = o.chain == sp.chain && o.dir != dir;
        }
    }
    if gap.is_finite() {
        target = target.min(brake(gap - margin, 0.0)).min(if gap < margin { 0.0 } else { f64::INFINITY });
    }
    let _ = free;
    t.target = target.max(0.0);
    if t.v < 0.2 && t.target < 0.2 {
        t.wait += dt;
    } else {
        t.wait = 0.0;
    }
}

/// May a train go onto a chain there, that way? Not against a double
/// line's way, not onto a single line with a train coming, not into an
/// occupied stub.
fn enter_ok(net: &Net, occ: &[Occ], me: u32, l: net::Link, _kind: Kind) -> bool {
    let to = &net.chains[l.chain as usize];
    if to.dir != 0 && to.dir != l.dir {
        return false;
    }
    let stub = to.end[if l.dir > 0 { 1 } else { 0 }] == END_BUFFER;
    !occ.iter().any(|o| o.train != me && o.chain == l.chain && (o.dir != l.dir || stub || (o.lo - 60.0..=o.hi + 60.0).contains(&l.s)))
}

fn pick_link(t: &mut Train, net: &Net, occ: &[Occ], me: u32, links: &[net::Link]) -> Option<net::Link> {
    let kind = t.kind;
    let ok = |l: &&net::Link| enter_ok(net, occ, me, **l, kind);
    let n = links.iter().filter(ok).count();
    if n > 0 {
        // The straightest mostly.
        let k = if n > 1 && t.rng.next() < 0.3 { 1 + t.rng.pick(n - 1) } else { 0 };
        return links.iter().filter(ok).nth(k).copied();
    }
    // Wrong way on a double line if it is clear (a single track joining one, say).
    links.iter().copied().find(|l| !occ.iter().any(|o| o.train != me && o.chain == l.chain && o.dir != l.dir))
}

/// Moves a train on along the line.
fn run(t: &mut Train, net: &Net, dt: f64) {
    let dv = t.target - t.v;
    t.v += dv.clamp(-t.dec * 1.6 * dt, t.acc * dt);
    t.v = t.v.max(0.0);
    let ds = t.v * dt;
    if ds <= 0.0 {
        return;
    }
    let sp = t.cur();
    let ch = &net.chains[sp.chain as usize];
    let old = sp.b;
    let mut s = sp.b + sp.dir as f64 * ds;
    // Turning off at a switch passed.
    if let Some((ts, l)) = t.turn {
        if (ts - old) * sp.dir as f64 >= -0.01 && (s - ts) * sp.dir as f64 >= 0.0 {
            let over = (s - ts).abs();
            let k = t.ns - 1;
            t.spans[k].b = ts;
            t.spans[k].run += (ts - old).abs();
            t.push(Span { chain: l.chain, b: l.s + l.dir as f64 * over, dir: l.dir, run: over });
            t.turn = None;
            t.next = None;
            t.turns_to = l.s;
            return;
        }
    }
    if ch.closed {
        s = s.rem_euclid(ch.len);
    } else if s < 0.0 || s > ch.len {
        let over = if s < 0.0 { -s } else { s - ch.len };
        let end = if s < 0.0 { 0.0 } else { ch.len };
        let k = t.ns - 1;
        t.spans[k].run += (end - old).abs();
        t.spans[k].b = end;
        match t.next.take() {
            Some(l) => {
                t.push(Span { chain: l.chain, b: l.s + l.dir as f64 * over, dir: l.dir, run: over });
                t.turn = None;
                t.turns_to = l.s;
            }
            None => {
                t.v = 0.0;
                if ch.end[(s > 0.0) as usize] == END_OPEN {
                    t.gone = true;
                }
            }
        }
        return;
    }
    let k = t.ns - 1;
    t.spans[k].b = s;
    t.spans[k].run += ds;
}

/// Back the way it came: the tail is the head now, the cars turned round.
fn reverse(t: &mut Train) {
    // The stretches the train stands on, head first, each turned about: run
    // the other way, each now ends (`b`) where its tail side was.
    let mut cover = [Span::default(); SPANS];
    let mut n = 0;
    let mut rem = t.len;
    for k in (0..t.ns).rev() {
        let sp = t.spans[k];
        let r = if k == 0 { rem } else { sp.run.min(rem) };
        cover[n] = Span { chain: sp.chain, b: sp.b - sp.dir as f64 * r, dir: -sp.dir, run: r };
        n += 1;
        rem -= r;
        if rem <= 0.0 {
            break;
        }
    }
    // (Oldest first: the old head's stretch is the one behind now.)
    t.spans = cover;
    t.ns = n;
    if let Some(sp) = t.spans[..n].last_mut() {
        sp.run += 5.0;
    }
    t.cars.reverse();
    let len = t.len as f32;
    for c in t.cars.iter_mut() {
        c.flip = !c.flip;
        c.mid = len - c.mid;
    }
    t.reverse = false;
    t.next = None;
    t.turn = None;
    t.turns_to = t.s();
    t.served = (u32::MAX, 0.0);
    t.v = 0.0;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn service_follows_the_day() {
        assert!(service(3.0, false) < 0.01);
        assert!(service(8.0, false) > 0.9);
        assert!(service(12.0, false) > 0.4 && service(12.0, false) < service(8.0, false));
        assert!(service(0.5, false) > 0.0);
        assert!(service(3.0, true) > service(12.0, true));
    }

    use glam::DVec2;
    use net::tests::{net_of, piece};

    #[test]
    fn a_consist_lies_head_to_tail() {
        let n = net_of(vec![piece(DVec2::new(-3000.0, 0.0), DVec2::new(3000.0, 0.0), crate::sources::RS_RAIL, [true, true])]);
        for (k, kind) in KINDS.iter().enumerate() {
            let t = consist(*kind, &n.chains[0], 77 + k as u64);
            assert!(!t.cars.is_empty());
            // Each car behind the last, none overlapping, all within the length.
            let mut end = 0.0f32;
            for c in &t.cars {
                let half = dims(c.t).len * c.scale[2] * 0.5;
                assert!(c.mid - half >= end - 0.01, "{kind:?}");
                end = c.mid + half;
            }
            assert!((end as f64 - t.len).abs() < 0.01);
            // Cabs at both ends face outwards.
            if matches!(kind, Kind::Regional | Kind::Metro | Kind::Tram | Kind::HighSpeed) {
                assert!(!t.cars[0].flip && t.cars.last().unwrap().flip, "{kind:?}");
            }
        }
    }

    /// Runs trains on a network for `secs`, every step checking that no two overlap.
    fn simulate(net: &Net, list: &mut Vec<Train>, secs: f64) {
        let dt = 0.1;
        let mut occ = Vec::new();
        for _ in 0..(secs / dt) as usize {
            occ.clear();
            for (i, t) in list.iter().enumerate() {
                let mut rem = t.len;
                for k in (0..t.ns).rev() {
                    let sp = t.spans[k];
                    let r = if k == 0 { rem } else { sp.run.min(rem) };
                    let a = sp.b - sp.dir as f64 * r;
                    occ.push(Occ { chain: sp.chain, lo: a.min(sp.b), hi: a.max(sp.b), dir: sp.dir, train: i as u32 });
                    rem -= r;
                    if rem <= 0.0 {
                        break;
                    }
                }
            }
            for a in &occ {
                for b in &occ {
                    if a.train < b.train && a.chain == b.chain {
                        assert!(a.hi < b.lo || b.hi < a.lo, "trains {} and {} overlap: {a:?} {b:?}", a.train, b.train);
                    }
                }
            }
            for (i, t) in list.iter_mut().enumerate() {
                t.ctl -= dt;
                if t.ctl <= 0.0 {
                    t.ctl = 0.25;
                    control(t, net, &occ, i as u32, 0.25);
                }
                run(t, net, dt);
            }
        }
    }

    fn place(net: &Net, kind: Kind, chain: u32, s: f64, dir: i8) -> Train {
        let mut t = consist(kind, &net.chains[chain as usize], s as u64);
        t.spans[0] = Span { chain, b: s, dir, run: t.len + 50.0 };
        t.ns = 1;
        t.turns_to = s;
        t
    }

    #[test]
    fn a_fast_train_never_runs_into_a_slow_one() {
        let n = net_of(vec![piece(DVec2::new(-6000.0, 0.0), DVec2::new(6000.0, 0.0), crate::sources::RS_RAIL, [true, true])]);
        let ch = &n.chains[0];
        let west = ch.p2[0].x < ch.p2[ch.p2.len() - 1].x;
        let (a, b) = if west { (3000.0, 2000.0) } else { (ch.len - 3000.0, ch.len - 2000.0) };
        let dir = if west { 1 } else { -1 };
        let mut slow = place(&n, Kind::Freight, 0, a, dir);
        slow.vmax = 12.0;
        let fast = place(&n, Kind::HighSpeed, 0, b, dir);
        let mut list = vec![slow, fast];
        simulate(&n, &mut list, 300.0);
        // The fast one caught up and follows at a distance.
        let gap = (list[0].s() - list[1].s()).abs() - list[0].len;
        assert!(gap > 10.0 && gap < 1500.0, "gap {gap}");
    }

    #[test]
    fn a_train_at_a_buffer_stop_goes_back_the_way_it_came() {
        // A stub off a through line.
        let n = net_of(vec![
            piece(DVec2::new(-3000.0, 0.0), DVec2::new(0.0, 0.0), crate::sources::RS_RAIL, [true, false]),
            piece(DVec2::new(0.0, 0.0), DVec2::new(3000.0, 0.0), crate::sources::RS_RAIL, [false, true]),
            piece(DVec2::new(0.0, 0.0), DVec2::new(800.0, 70.0), crate::sources::RS_RAIL, [false, false]),
        ]);
        let stub = n.chains.iter().position(|c| c.len < 1000.0).unwrap() as u32;
        let ch = &n.chains[stub as usize];
        let dir = ch.dir;
        assert!(dir != 0);
        let s = if dir > 0 { 300.0 } else { ch.len - 300.0 };
        let mut list = vec![place(&n, Kind::Regional, stub, s, dir)];
        list[0].v = 10.0;
        simulate(&n, &mut list, 400.0);
        let t = &list[0];
        // Turned round: running out of the stub again (or out onto the line).
        assert!(t.cur().chain != stub || t.dir() == -dir, "{:?}", t.cur());
    }
}
