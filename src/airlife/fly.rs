//! How the airfield life flies: kinematic, not simulated, but flown the way
//! a pilot flies a circuit. Each craft holds a heading, a bank, a speed and
//! a climb; a leg names a line over the ground to follow (aiming at a point
//! some way ahead on it, so that it turns onto a new line smoothly, banking
//! as the turn needs: tan(bank) = v * turn rate / g), a height and a speed.
//! The legs of the circuit are the standard rectangle round the runway in
//! use (left-hand: neither OurAirports nor the map says which fields fly
//! right-hand circuits): take-off, climb out on the upwind leg, crosswind,
//! downwind at circuit height (300 m, about 1000 ft above the field),
//! power back abeam the threshold, base, final on a 3.5 degree slope, a
//! touch-and-go or a full stop and taxi back. Gliders fly their own
//! smaller circuit lower down, with airbrakes.

use super::sites::Raster;
use glam::{DVec3, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

pub const G: f32 = 9.81;

pub fn dirv(h: f32) -> Vec2 {
    Vec2::new(h.sin(), h.cos())
}
pub fn ang(v: Vec2) -> f32 {
    v.x.atan2(v.y)
}
pub fn wrap(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}
pub fn ss(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A local east/north frame on the sphere (as airports::Geo's).
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub origin: DVec3,
    pub e: DVec3,
    pub n: DVec3,
    pub u: DVec3,
}

impl Frame {
    pub fn at(lat: f64, lon: f64) -> Self {
        let origin = crate::geo::lla_to_pos(lat, lon, 0.0);
        let (e, n, u) = crate::geo::enu(origin);
        Frame { origin, e, n, u }
    }
    pub fn world(&self, p: Vec2, h: f64) -> DVec3 {
        (self.origin + self.e * p.x as f64 + self.n * p.y as f64).normalize() * (crate::geo::R + h)
    }
    pub fn local(&self, w: DVec3) -> Vec2 {
        let s = crate::geo::R / w.dot(self.u).max(1.0);
        let v = w * s - self.origin;
        Vec2::new(v.dot(self.e) as f32, v.dot(self.n) as f32)
    }
    pub fn dir3(&self, d: Vec3) -> DVec3 {
        self.e * d.x as f64 + self.n * d.y as f64 + self.u * d.z as f64
    }
}

/// The aircraft types (models.rs, in that order).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ty {
    /// after the Cessna 172
    High,
    /// after the Robin DR400
    Low,
    /// after the Piper Pawnee
    Ag,
    /// after the Cessna Caravan
    Jump,
    Glider,
}

/// Speeds by type (m/s): rotate, climb, cruise in the circuit, base, final
/// (light singles' figures from the handbooks: C172S Vy 74 kt, final 65 kt;
/// DR400 final 65 kt; the Caravan climbs at 110 kt and comes in at 80; a
/// glider flies its circuit at 50 to 55 kt).
pub struct Speeds {
    pub vr: f32,
    pub climb: f32,
    pub cruise: f32,
    pub base: f32,
    pub fin: f32,
    pub accel: f32,
    pub vs_up: f32,
}
impl Ty {
    pub fn speeds(self) -> Speeds {
        match self {
            Ty::High => Speeds { vr: 28.0, climb: 38.0, cruise: 46.0, base: 37.0, fin: 33.5, accel: 2.0, vs_up: 3.5 },
            Ty::Low => Speeds { vr: 29.0, climb: 40.0, cruise: 50.0, base: 38.0, fin: 34.0, accel: 2.3, vs_up: 4.0 },
            Ty::Ag => Speeds { vr: 28.0, climb: 38.0, cruise: 46.0, base: 38.0, fin: 34.0, accel: 2.3, vs_up: 4.0 },
            Ty::Jump => Speeds { vr: 36.0, climb: 52.0, cruise: 60.0, base: 46.0, fin: 41.0, accel: 2.4, vs_up: 5.0 },
            Ty::Glider => Speeds { vr: 20.0, climb: 30.0, cruise: 28.0, base: 27.0, fin: 27.0, accel: 0.0, vs_up: 0.0 },
        }
    }
    pub fn index(self) -> usize {
        self as usize
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    Circuit,
    Glider,
    Tug,
    Jump,
    Duster,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Leg {
    /// standing still (parked, in the launch queue, loading)
    Park,
    /// along `path` on the ground, then `Hold` (out) or `Park` (in)
    TaxiOut,
    TaxiIn,
    /// short of the runway, waiting for it to be clear
    Hold,
    /// onto the runway along `path`
    LineUp,
    Roll,
    Upwind,
    Crosswind,
    Downwind,
    Base,
    Final,
    Flare,
    Rollout,
    /// a 360 on the downwind leg for spacing
    Orbit,
    /// joining the circuit from outside, 45 degrees to the downwind leg
    Join,
    /// leaving the circuit for good
    Depart,
    /// gliders: on the winch, on tow, free, circling in a thermal, heading home
    Winch,
    Tow,
    Free,
    Thermal,
    Home,
    /// tugs and jump ships: the climb, the jump run, the way down
    Climb,
    Run,
    Descend,
    /// crop dusters: a pass over the field, the turn at its end, flying away
    Pass,
    Turn,
    Ferry,
}

impl Leg {
    pub fn airborne(self) -> bool {
        !matches!(self, Leg::Park | Leg::TaxiOut | Leg::TaxiIn | Leg::Hold | Leg::LineUp | Leg::Roll | Leg::Rollout)
    }
    /// On the runway or about to be: the runway is not free.
    pub fn on_runway(self) -> bool {
        matches!(self, Leg::LineUp | Leg::Roll | Leg::Rollout | Leg::Flare)
    }
}

/// The circuit round the runway in use, in its own terms: `a` along the
/// landing direction from the threshold, `c` out toward the circuit's side.
#[derive(Clone, Copy, Debug)]
pub struct Pattern {
    /// runway and end in use (as airports::Geo::active)
    pub rwy: (usize, usize),
    pub thr: Vec2,
    pub u: Vec2,
    pub s: Vec2,
    /// threshold to the far end, width (m)
    pub len: f32,
    pub width: f32,
    /// where take-offs start (`a`): the pavement's end behind the threshold
    pub start: f32,
    /// the threshold's ground height
    pub ref_h: f32,
    /// circuit height above it, downwind leg's distance out, base leg's behind the threshold (m)
    pub alt: f32,
    pub d: f32,
    pub b: f32,
    /// touchdown point (`a`)
    pub aim: f32,
    /// runway axis: its `a` end, direction, and which side the parking and taxi lane are (+1 right of `dir`)
    pub ra: Vec2,
    pub rdir: Vec2,
    pub side: f32,
}

impl Pattern {
    pub fn ac(&self, p: Vec2) -> (f32, f32) {
        let v = p - self.thr;
        (v.dot(self.u), v.dot(self.s))
    }
    pub fn pt(&self, a: f32, c: f32) -> Vec2 {
        self.thr + self.u * a + self.s * c
    }
    /// Along the runway axis from its `a` end to `a` (along the landing direction from the threshold).
    pub fn axis_x(&self, a: f32) -> f32 {
        (self.thr + self.u * a - self.ra).dot(self.rdir)
    }
    /// A point by the runway axis (x along from its `a` end, y to the right of it).
    pub fn axis(&self, x: f32, y: f32) -> Vec2 {
        self.ra + self.rdir * x + Vec2::new(self.rdir.y, -self.rdir.x) * y
    }
    /// The taxi lane beside the runway (its offset to the right of the axis).
    pub fn lane(&self) -> f32 {
        self.side * (self.width * 0.5 + 22.0)
    }
    /// Whether a point is on the runway (with a margin).
    pub fn on(&self, p: Vec2, margin: f32) -> bool {
        let (a, c) = self.ac(p);
        a > self.start - margin && a < self.len + margin && c.abs() < self.width * 0.5 + margin
    }
    /// Gliders' circuit: lower and tighter.
    pub fn glider(&self) -> Pattern {
        Pattern { alt: 200.0, d: 420.0, b: 300.0, aim: (self.len * 0.25).min(200.0), ..*self }
    }
}

/// One aircraft of the airfield life.
#[derive(Clone, Debug)]
pub struct Craft {
    pub id: u32,
    pub ty: Ty,
    pub role: Role,
    /// its airfield (the database's index), or u32::MAX (crop dusters)
    pub site: u32,
    pub fr: Frame,
    pub p: Vec2,
    /// height above the sphere (m)
    pub h: f32,
    /// heading (rad clockwise from north), speed, climb (m/s), bank and pitch (rad)
    pub hdg: f32,
    pub v: f32,
    pub vs: f32,
    pub bank: f32,
    pub pitch: f32,
    /// a glider at rest on one wing (rad)
    pub rest: f32,
    pub flaps: f32,
    pub throttle: f32,
    pub prop: f32,
    pub airbrake: f32,
    pub leg: Leg,
    pub t: f32,
    /// the leg's own number (the line it follows, how far it has turned)
    pub mark: f32,
    pub path: Vec<Vec2>,
    pub path_i: usize,
    /// circuits still to fly; then a full stop or away
    pub laps: u8,
    pub depart: bool,
    /// its parking or queue place
    pub slot: usize,
    /// collision avoidance: time left, bank, climb
    pub avoid: (f32, f32, f32),
    /// tug and glider on tow (each other's id)
    pub link: Option<u32>,
    /// a tug's track, for the glider behind it: (place, height, heading)
    pub hist: Vec<(Vec2, f32, f32)>,
    pub hist_t: f32,
    pub thermal: Option<Vec2>,
    pub look_t: f32,
    pub flown: f32,
    pub endurance: f32,
    /// ground height under it (looked up now and then away from the airfield)
    pub gh: f32,
    pub gh_t: f32,
    /// crop dusters: the field (frame of the field's middle, pass direction, length, width) and the pass
    pub farm: Option<(Vec2, f32, f32)>,
    pub pass: i32,
    pub spraying: bool,
    /// jump ships: jumpers due out of the door
    pub door: u8,
    pub livery: u8,
    pub seed: u64,
    /// steps saved up for a far craft stepped less often
    pub acc: f32,
    pub dist: f64,
    pub gone: bool,
}

impl Craft {
    pub fn new(id: u32, ty: Ty, role: Role, site: u32, fr: Frame, p: Vec2, h: f32, hdg: f32, seed: u64) -> Self {
        Craft { id, ty, role, site, fr, p, h, hdg, v: 0.0, vs: 0.0, bank: 0.0, pitch: 0.0, rest: 0.0, flaps: 0.0, throttle: 0.0, prop: (seed % 628) as f32 / 100.0, airbrake: 0.0, leg: Leg::Park, t: 0.0, mark: 0.0, path: Vec::new(), path_i: 0, laps: 3, depart: false, slot: usize::MAX, avoid: (0.0, 0.0, 0.0), link: None, hist: Vec::new(), hist_t: 0.0, thermal: None, look_t: 0.0, flown: 0.0, endurance: 1200.0, gh: h, gh_t: 0.0, farm: None, pass: 0, spraying: false, door: 0, livery: (seed >> 13) as u8, seed, acc: 0.0, dist: 0.0, gone: false }
    }

    pub fn set(&mut self, leg: Leg) {
        self.leg = leg;
        self.t = 0.0;
    }

    pub fn sp(&self) -> Speeds {
        self.ty.speeds()
    }

    pub fn world(&self) -> DVec3 {
        self.fr.world(self.p, self.h as f64)
    }

    /// The bank that turns toward heading `want`.
    pub fn heading(&self, want: f32, max: f32) -> f32 {
        let err = wrap(want - self.hdg);
        let w = (err * 0.45).clamp(-0.5, 0.5);
        (w * self.v.max(8.0) / G).atan().clamp(-max, max)
    }
    pub fn toward(&self, q: Vec2, max: f32) -> f32 {
        self.heading(ang(q - self.p), max)
    }
    /// The bank that brings it onto the line through `p0` along `d`, aiming `look` ahead.
    pub fn line(&self, p0: Vec2, d: Vec2, look: f32, max: f32) -> f32 {
        let along = (self.p - p0).dot(d);
        self.toward(p0 + d * (along + look), max)
    }
    fn look(&self) -> f32 {
        (self.v * 5.0).max(120.0)
    }

    /// Flying: rolls toward `bank`, turns as the bank makes it, climbs or
    /// descends toward `h_to` (at most `up`, `down` m/s), toward speed `v_to`.
    pub fn fly(&mut self, dt: f32, bank: f32, h_to: f32, up: f32, down: f32, v_to: f32) {
        let (bank, h_to, up, down) = if self.avoid.0 > 0.0 {
            self.avoid.0 -= dt;
            (self.avoid.1, self.h + self.avoid.2 * 30.0, up.max(2.0), down.max(2.0))
        } else {
            (bank, h_to, up, down)
        };
        let rr = if self.ty == Ty::Glider { 0.45 } else { 0.6 };
        self.bank += (bank - self.bank).clamp(-rr * dt, rr * dt);
        self.hdg = wrap(self.hdg + G * self.bank.tan() / self.v.max(8.0) * dt);
        let want = ((h_to - self.h) * 0.2).clamp(-down, up);
        self.vs += (want - self.vs) * (dt * 1.0).min(1.0);
        self.v += (v_to - self.v).clamp(-1.0 * dt, 1.5 * dt);
        self.h += self.vs * dt;
        self.p += dirv(self.hdg) * self.v * dt;
        let gamma = (self.vs / self.v.max(8.0)).atan();
        let aoa = match self.ty {
            Ty::Glider => 3.0 + 2.0 * self.airbrake,
            _ => 4.5 * (self.sp().fin / self.v.max(15.0)).powi(2) * 0.9 - 1.5 * self.flaps,
        }
        .clamp(-1.0, 10.0)
        .to_radians();
        self.pitch += (gamma + aoa - self.pitch) * (dt * 1.5).min(1.0);
        self.flown += dt;
    }

    /// On the ground: follows `path` at up to `v_max`, its nose toward the
    /// point some metres ahead; true at the end.
    pub fn taxi(&mut self, dt: f32, v_max: f32, ground: f32) -> bool {
        self.bank *= 1.0 - (dt * 3.0).min(1.0);
        self.vs = 0.0;
        self.h = ground;
        while self.path_i < self.path.len() && (self.path[self.path_i] - self.p).length() < 3.0 {
            self.path_i += 1;
        }
        let Some(&next) = self.path.get(self.path_i) else {
            self.v = 0.0;
            return true;
        };
        let to = next - self.p;
        let want = ang(to);
        let err = wrap(want - self.hdg);
        // (Slowly round the corners, and to a stop at the end.)
        let left: f32 = to.length() + self.path[self.path_i..].windows(2).map(|w| (w[1] - w[0]).length()).sum::<f32>();
        // (Slowing nearly to a stop to swing round a sharp corner, so it never circles a point it cannot reach.)
        let vt = v_max.min((left * 0.6).max(1.0)) * (1.0 - 0.85 * ss(0.25, 0.9, err.abs()));
        self.v += (vt - self.v).clamp(-2.0 * dt, 1.0 * dt);
        self.hdg = wrap(self.hdg + err.clamp(-0.7 * dt, 0.7 * dt));
        self.p += dirv(self.hdg) * self.v * dt;
        self.throttle = 0.25;
        false
    }

    /// Takes the path along the ground.
    pub fn go(&mut self, leg: Leg, path: Vec<Vec2>) {
        self.path = path;
        self.path_i = 0;
        self.set(leg);
    }

    /// The circuit and the landing, for the powered types and the gliders.
    /// `clear`: (whether it may turn base now, whether the runway is free
    /// to land on). Returns true when it has stopped after landing (full stop).
    pub fn circuit(&mut self, dt: f32, pat: &Pattern, ground: f32, clear: (bool, bool)) -> bool {
        let sp = self.sp();
        let glider = self.ty == Ty::Glider;
        let pat = if glider { pat.glider() } else { *pat };
        let (a, c) = pat.ac(self.p);
        let up = pat.u;
        let look = self.look();
        let max = if glider { 0.6 } else { 0.45 };
        let alt = pat.ref_h + pat.alt;
        self.t += dt;
        match self.leg {
            Leg::Upwind => {
                let b = self.line(pat.thr, up, look, max);
                self.flaps = (self.flaps - dt * 0.2).max(0.0);
                self.throttle = 1.0;
                self.fly(dt, b, alt, sp.vs_up, 2.0, sp.climb);
                if self.h - pat.ref_h > 140.0 && a > pat.len * 0.85 {
                    if self.depart {
                        self.mark = self.hdg + if self.seed % 2 == 0 { 0.6 } else { -0.6 };
                        self.set(Leg::Depart);
                    } else {
                        self.mark = a + 250.0;
                        self.set(Leg::Crosswind);
                    }
                }
            }
            Leg::Crosswind => {
                let b = self.line(pat.pt(self.mark, 0.0), pat.s, look, max);
                self.fly(dt, b, alt, sp.vs_up, 2.0, sp.climb);
                if c > pat.d - look * 0.8 {
                    self.set(Leg::Downwind);
                }
            }
            Leg::Join => {
                // Onto the downwind leg at its middle, 45 degrees to it.
                let mid = pat.pt(pat.len * 0.5, pat.d);
                let b = if c > pat.d + 300.0 { self.toward(mid + (-up - pat.s).normalize() * 50.0, max) } else { self.line(pat.pt(0.0, pat.d), -up, look, max) };
                self.throttle = 0.6;
                self.fly(dt, b, alt, 2.0, 3.0, sp.cruise);
                if c < pat.d + 250.0 && self.t > 5.0 {
                    self.set(Leg::Downwind);
                }
            }
            Leg::Downwind => {
                let b = self.line(pat.pt(0.0, pat.d), -up, look, max);
                // Power back abeam the threshold, the first stage of flap.
                let abeam = a < 0.0;
                let v = if abeam { sp.base } else { sp.cruise };
                if abeam {
                    self.flaps = (self.flaps + dt * 0.1).min(0.33);
                    self.throttle = 0.35;
                    self.airbrake = if glider { 0.3 } else { 0.0 };
                } else {
                    self.throttle = 0.6;
                }
                self.fly(dt, b, if abeam { alt - 60.0 } else { alt }, 2.0, 2.5, v);
                if a < -pat.b && clear.0 {
                    self.mark = a;
                    self.set(Leg::Base);
                } else if a < -pat.b - 2200.0 || (a < -pat.b && !clear.0 && self.t > 200.0) {
                    // Extended as far as it goes: a 360 for spacing.
                    self.mark = 0.0;
                    self.set(Leg::Orbit);
                }
            }
            Leg::Orbit => {
                let b = -0.44;
                let before = self.hdg;
                self.fly(dt, b, alt - 30.0, 2.0, 2.0, sp.base);
                self.mark += wrap(self.hdg - before).abs();
                if self.mark > TAU - 0.3 {
                    self.set(Leg::Downwind);
                }
            }
            Leg::Base => {
                let b = self.line(pat.pt(self.mark, 0.0), -pat.s, look, max);
                self.flaps = (self.flaps + dt * 0.1).min(0.66);
                self.throttle = 0.3;
                if glider {
                    self.airbrake = 0.5;
                }
                let fin_h = pat.ref_h + (pat.aim - a).max(0.0) * 3.5f32.to_radians().tan() * if glider { 1.3 } else { 1.0 };
                self.fly(dt, b, fin_h.max(pat.ref_h + 90.0), 1.0, 3.0, sp.base);
                // Turn final with the turn's radius to spare.
                let r = self.v * self.v / (G * 0.42);
                if c < r * 1.1 {
                    self.set(Leg::Final);
                }
            }
            Leg::Final => {
                let b = self.line(pat.thr, up, look.min(500.0), max);
                self.flaps = (self.flaps + dt * 0.15).min(1.0);
                let slope = if glider { 4.5f32 } else { 3.5 };
                let gp = pat.ref_h + (pat.aim - a) * slope.to_radians().tan();
                self.throttle = 0.25 + 0.4 * ss(-15.0, 15.0, gp - self.h);
                if glider {
                    self.airbrake = (0.5 + (self.h - gp) * 0.03).clamp(0.1, 1.0);
                }
                let fin = if a < -1500.0 { sp.base } else { sp.fin };
                self.fly(dt, b, gp, 1.5, 5.0, fin);
                if a > -500.0 && !clear.1 {
                    // Going round: the runway is not free.
                    self.airbrake = 0.0;
                    self.set(Leg::Upwind);
                } else if self.h - ground < 9.0 && a > -200.0 {
                    self.set(Leg::Flare);
                }
            }
            Leg::Flare => {
                let b = self.line(pat.thr, up, 80.0, 0.15);
                self.throttle = 0.0;
                let k = ss(0.0, 9.0, self.h - ground);
                let v0 = sp.fin;
                self.fly(dt, b, ground - 1.0, 0.0, 0.4 + 2.6 * k, v0 * 0.82);
                self.pitch = self.pitch.max(if glider { 0.05 } else { 0.1 } * (1.0 - k));
                if self.h <= ground + 0.02 {
                    self.h = ground;
                    self.vs = 0.0;
                    self.set(Leg::Rollout);
                } else if a > pat.len * 0.6 && !glider {
                    // Floated too far down a short strip: go round.
                    self.set(Leg::Upwind);
                }
            }
            Leg::Rollout => {
                self.h = ground;
                self.vs = 0.0;
                self.bank *= 1.0 - (dt * 3.0).min(1.0);
                self.hdg = wrap(self.hdg + wrap(ang(up) - self.hdg).clamp(-0.1 * dt, 0.1 * dt) + (pat.ac(self.p).1 * 0.002 * dt));
                let tail = if self.ty == Ty::Ag { super::models::AG_TAIL_DOWN } else if glider { super::models::GLIDER_TAIL_DOWN } else { 0.0 };
                let touch_go = self.laps > 0 && !glider && pat.len - a > 380.0;
                if touch_go && self.t > 4.0 {
                    // Flaps up, full power, and off again.
                    self.flaps = (self.flaps - dt * 0.3).max(0.0);
                    self.throttle = 1.0;
                    self.v += sp.accel * dt;
                    self.pitch += (0.0 - self.pitch) * (dt * 2.0).min(1.0);
                    if self.v > sp.vr {
                        self.laps -= 1;
                        self.set(Leg::Upwind);
                    }
                } else {
                    self.throttle = if touch_go { 0.3 } else { 0.1 };
                    let stop = if touch_go { sp.fin * 0.75 } else { 0.0 };
                    // (Harder on the brakes when the strip is short.)
                    let left = (pat.len - a - 15.0).max(5.0);
                    let decel = if glider { 1.8f32 } else { 2.2 }.max(self.v * self.v / (2.0 * left)).min(5.0);
                    self.v = (self.v - decel * dt).max(stop);
                    self.pitch += ((if self.v < 18.0 { tail } else { 0.04 }) - self.pitch) * (dt * 1.5).min(1.0);
                    if glider {
                        self.airbrake = 1.0;
                    }
                }
                self.p += dirv(self.hdg) * self.v * dt;
                if !touch_go && self.v < if glider { 0.1 } else { 7.0 } {
                    return true;
                }
            }
            _ => {}
        }
        false
    }

    /// Ground attitude: a tailwheel type sits tail down, a glider at rest on a wing.
    pub fn ground_attitude(&mut self, dt: f32) {
        let tail = match self.ty {
            Ty::Ag => super::models::AG_TAIL_DOWN,
            Ty::Glider => super::models::GLIDER_TAIL_DOWN,
            _ => 0.0,
        };
        let k = 1.0 - ss(12.0, 22.0, self.v);
        self.pitch += (tail * k - self.pitch) * (dt * 2.0).min(1.0);
        self.bank *= 1.0 - (dt * 3.0).min(1.0);
        if self.ty == Ty::Glider {
            let want = if self.v < 3.0 && self.leg != Leg::Winch && self.leg != Leg::Tow { if self.seed & 4 == 0 { 0.15 } else { -0.15 } } else { 0.0 };
            self.rest += (want - self.rest) * (dt * 1.5).min(1.0);
        }
    }

    /// The craft's axes in its frame (east, north, up): forward, right, up.
    pub fn axes(&self) -> (Vec3, Vec3, Vec3) {
        let (sh, ch) = self.hdg.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        let fwd = Vec3::new(sh * cp, ch * cp, sp);
        let right0 = Vec3::new(ch, -sh, 0.0);
        let up0 = right0.cross(fwd);
        let bank = self.bank + self.rest;
        let (sb, cb) = bank.sin_cos();
        (fwd, right0 * cb - up0 * sb, up0 * cb + right0 * sb)
    }
}

/// Parking places beside the runway, on open grass: (place, heading), up
/// to `n`, from `x0` to `x1` along the runway's axis, `off` out on its `side`.
pub fn places(pat: &Pattern, r: &Raster, x0: f32, x1: f32, off: f32, step: f32, n: usize) -> Vec<(Vec2, f32)> {
    let mut out = Vec::new();
    let face = ang(Vec2::new(pat.rdir.y, -pat.rdir.x) * -pat.side);
    let mut x = x0;
    let block = super::sites::R_BUILDING | super::sites::R_WOOD | super::sites::R_WATER | super::sites::R_PAVED;
    while x <= x1 && out.len() < n {
        let p = pat.axis(x, pat.side * off);
        if r.clear(p, 8.0, block) {
            out.push((p, face));
            x += step;
        } else {
            x += step * 0.5;
        }
    }
    out
}
