//! Heat-seeking air-to-air missiles, and a bomber's bombs.
//!
//! The player's missile system lives here: master arm, the seeker and its
//! lock, the two wingtip Sidewinders, and the missiles themselves once they
//! have left the rails. The flight model and the rest of the aircraft know
//! nothing about them; `main.rs` feeds in the target list each frame and turns
//! the events into sound, particles and damage.
//!
//! A missile is a simple boost-and-coast body: it leaves the wingtip with the
//! aircraft's velocity, burns for a couple of seconds, then drags down while
//! its seeker follows the target's heat. Guidance is lead pursuit with a
//! finite turn rate, so a hard break can defeat it; a proximity fuse ends the
//! flight when it gets close enough.
//!
//! A bomber (`Spec::bay`) carries its bombs on rotary launchers in its bays:
//! each drop takes the weapon at the bottom of a launcher, the bays taking
//! turns, and the launcher turns the next one down. A bomb falls unguided,
//! with the drag of its body and its fins keeping it pointed along its path,
//! and goes off where it meets the ground.

use crate::aircraft::{Bay, MissileStation, Spec};
use crate::airframe::Piece;
use crate::geo;
use crate::world::World;
use glam::{DQuat, DVec3};
use std::f64::consts::FRAC_PI_4;

/// The seeker's cone, off the aircraft's nose (rad).
const LOCK_CONE: f64 = FRAC_PI_4;
/// How long a lock takes to build (s), and how quickly it falls away when the
/// target leaves the cone or range.
const LOCK_TIME: f64 = 1.1;
const LOCK_DECAY: f64 = 2.5;
/// Lock range: a base distance plus a little for each size class of target.
const LOCK_BASE: f64 = 10_000.0;
const LOCK_SIZE: f64 = 1_500.0;
/// The closest a target can be and still be locked (m).
const MIN_RANGE: f64 = 150.0;
/// How long a missile flies before it gives up (s).
const MISSILE_LIFE: f64 = 32.0;
/// The motor (s), its acceleration (m/s²), and the drag coefficient at speed
/// (a = k v²).  The latter is tuned so a missile burns out around Mach 1.5 and
/// then coasts down towards the target.
const BOOST_TIME: f64 = 2.8;
const BOOST_ACC: f64 = 170.0;
const DRAG_K: f64 = 0.00006;
/// The most lateral acceleration the fins can make (g), and the seeker's
/// gimbal limit (rad).  Past the limit the lock is lost.
const MAX_G: f64 = 32.0;
const SEEKER_GIMBAL: f64 = 65.0f64.to_radians();
/// How close a missile must pass to the target's centre to detonate (m).
const FUSE_MARGIN: f64 = 12.0;
const G0: f64 = 9.80665;
/// How long a bomb may fall before it is given up (s): from 50,000 ft it takes about 70.
const BOMB_LIFE: f64 = 240.0;
/// How quickly a bomb's fins turn it to its flight path (1/s), and how much
/// quicker its parachute's risers swing its tail up behind it.
const BOMB_WEATHERVANE: f64 = 1.6;
const CHUTE_WEATHERVANE: f64 = 4.0;
/// A retarding parachute: its lines run out for `CHUTE_STRETCH` s with next to
/// no drag (the pilot chutes), then the canopy fills over `CHUTE_FILL` s, its
/// drag area growing with the square of the time (estimates; with the B83's
/// 44 m² that takes a bomb from Mach 0.93 to 20 m/s in about 3 s, the
/// reference's "few seconds", pulling ~45 g at its peak from supersonic).
pub const CHUTE_STRETCH: f64 = 0.4;
pub const CHUTE_FILL: f64 = 1.6;

/// What an aircraft is, as far as a missile is concerned.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum TargetKey {
    /// A live ADS-B aircraft, by its ICAO address.
    Live(String),
    /// A moving aircraft at an airport: which airfield, and the mover's id.
    Airport { apt: u32, mover: u32 },
}

/// One target a seeker may lock onto.
#[derive(Clone, Debug)]
pub struct Target {
    pub key: TargetKey,
    pub pos: DVec3,
    pub vel: DVec3,
    /// Its size class (0 light single .. 4 wide-body), which sets how hot it
    /// looks to the seeker and how big a fuse circle it needs.
    pub size: u8,
    pub label: String,
}

/// The locked target as the HUD wants it.
#[derive(Clone, Debug)]
pub struct TargetView {
    pub pos: DVec3,
    pub label: String,
    pub range: f64,
    pub closure: f64,
}

/// Why a weapon request was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    NotArmed,
    NoPower,
    NoLock,
    NoMissiles,
    NoWeapons,
    NoTarget,
    /// a bomber's bay doors are not open
    BayShut,
    /// no bombs left (or none at the bottom of a launcher yet)
    NoBombs,
}

/// Something the weapon system did, for `main.rs` to turn into a flash, a
/// sound or particles.
#[derive(Clone, Debug)]
pub enum Event {
    /// The seeker has finished building a lock.
    Locked,
    /// The target went out of the seeker's cone/range, or disappeared.
    Lost,
    /// A missile left a wingtip.
    Fired { station: usize },
    /// A bomb left its launcher.
    Released,
    /// A request could not be carried out.
    Refused(Refusal),
    /// A missile or conventional bomb detonated.  `target` is set when it was
    /// the target that ended the flight (a hit), not the ground or a timeout.
    Blast {
        pos: DVec3,
        power: f32,
        size: f32,
        target: Option<TargetKey>,
    },
    /// A thermonuclear weapon detonated: `pos` is the burst point, `ground` is
    /// ground zero directly beneath it, `water` is true over sea/lake, and
    /// `yield_kt` is the yield in kilotons TNT.
    Nuke {
        pos: DVec3,
        ground: DVec3,
        water: bool,
        yield_kt: f32,
    },
}

/// One hardpoint: what it is, the model piece that is the loaded missile, and
/// where that piece's middle is in the body frame.
pub struct Station {
    pub spec: MissileStation,
    pub piece: Option<usize>,
    pub point: DVec3,
    pub loaded: bool,
}

/// A missile in flight.  Body frame is the aircraft's: the nose is -Z.
pub struct Missile {
    pub station: usize,
    pub pos: DVec3,
    pub vel: DVec3,
    pub rot: DQuat,
    pub age: f64,
    /// How hard the motor is burning, 0 after burnout (for the smoke trail).
    pub burn: f32,
    target: Option<TargetKey>,
    alive: bool,
}

/// A bomb in a bay: its piece, the launcher it hangs on, where its middle is
/// with the launcher at rest (body frame).
pub struct Slot {
    pub piece: usize,
    pub name: &'static str,
    pub launcher: usize,
    pub rest: DVec3,
    pub loaded: bool,
}

/// A rotary launcher: the point and axis it turns about (body frame), how far
/// it has turned (rad) and how far it is turning to.
pub struct Launcher {
    pub pivot: DVec3,
    pub axis: DVec3,
    pub angle: f64,
    pub target: f64,
}

/// A bomb falling. `rot` turns the bomb's piece as modelled (at rest in the
/// bay) to where it is now.
pub struct Bomb {
    pub slot: usize,
    pub pos: DVec3,
    pub vel: DVec3,
    pub rot: DQuat,
    pub age: f64,
    /// when (its `age`) its parachute was let out, if it has one and has
    pub chute: Option<f64>,
    alive: bool,
}

pub struct Weapons {
    pub stations: Vec<Station>,
    pub bay: Option<&'static Bay>,
    pub slots: Vec<Slot>,
    pub launchers: Vec<Launcher>,
    pub bombs: Vec<Bomb>,
    /// which launcher drops next
    next_bay: usize,
    /// whether the bays have been stocked since the last reset, and with bombs or empty
    pub stocked: Option<bool>,
    pub armed: bool,
    /// How complete the lock is, 0..1.
    pub lock: f64,
    pub target: Option<TargetKey>,
    pub target_view: Option<TargetView>,
    pub missiles: Vec<Missile>,
    /// The seeker's tone: 0 silent, 0.1 searching, up to 1 locked.
    pub seeker_tone: f32,
    cycle: bool,
    fire: bool,
    /// A lock event has been sent for the current target.
    locked: bool,
}

impl Weapons {
    pub fn new(spec: &'static Spec, pieces: &[Piece]) -> Self {
        let mut w = Self {
            stations: Vec::new(),
            bay: None,
            slots: Vec::new(),
            launchers: Vec::new(),
            bombs: Vec::new(),
            next_bay: 0,
            stocked: None,
            armed: false,
            lock: 0.0,
            target: None,
            target_view: None,
            missiles: Vec::new(),
            seeker_tone: 0.0,
            cycle: false,
            fire: false,
            locked: false,
        };
        w.reset(spec, pieces);
        w
    }

    /// Back to a fresh aircraft: two missiles, master arm off, no lock.
    pub fn reset(&mut self, spec: &'static Spec, pieces: &[Piece]) {
        self.stations.clear();
        for st in spec.missiles() {
            let piece = pieces.iter().position(|p| p.name == st.piece);
            let point = piece
                .map(|i| pieces[i].pivot.as_dvec3())
                .unwrap_or(DVec3::ZERO);
            self.stations.push(Station {
                spec: *st,
                piece,
                point,
                loaded: true,
            });
        }
        // The bays: every launcher at rest, every bomb aboard.
        self.bay = spec.bay();
        self.slots.clear();
        self.launchers.clear();
        self.bombs.clear();
        self.next_bay = 0;
        self.stocked = None;
        if let Some(bay) = self.bay {
            let found: Vec<Option<usize>> = bay.launchers.iter().map(|n| pieces.iter().position(|p| p.name == *n)).collect();
            if found.iter().all(|f| f.is_some()) {
                for i in found.into_iter().flatten() {
                    self.launchers.push(Launcher { pivot: pieces[i].pivot.as_dvec3(), axis: pieces[i].axis.as_dvec3().normalize(), angle: 0.0, target: 0.0 });
                }
                for &(name, launcher) in bay.weapons {
                    if let Some(i) = pieces.iter().position(|p| p.name == name) {
                        self.slots.push(Slot { piece: i, name, launcher, rest: pieces[i].pivot.as_dvec3(), loaded: true });
                    }
                }
            }
        }
        self.armed = false;
        self.lock = 0.0;
        self.target = None;
        self.target_view = None;
        self.missiles.clear();
        self.seeker_tone = 0.0;
        self.cycle = false;
        self.fire = false;
        self.locked = false;
    }

    pub fn has_weapons(&self) -> bool {
        !self.stations.is_empty() || !self.slots.is_empty()
    }

    /// Does it carry bombs (rather than missiles)?
    pub fn has_bombs(&self) -> bool {
        !self.slots.is_empty()
    }

    /// Every bay full (`on`), or every bay empty, the launchers at rest. The
    /// game stocks them for arcade mode, where the weapons can be used, and
    /// flies with them empty otherwise.
    pub fn stock_bays(&mut self, on: bool) {
        self.stocked = Some(on);
        for s in &mut self.slots {
            s.loaded = on;
        }
        for l in &mut self.launchers {
            (l.angle, l.target) = (0.0, 0.0);
        }
        self.next_bay = 0;
    }

    /// The bombs still aboard: on each launcher.
    pub fn bombs_left(&self) -> Vec<usize> {
        let mut n = vec![0; self.launchers.len()];
        for s in self.slots.iter().filter(|s| s.loaded) {
            n[s.launcher] += 1;
        }
        n
    }

    /// The launchers' angles, for the model (`Plane::launcher`).
    pub fn launcher_angles(&self) -> [f64; 2] {
        let a = |k: usize| self.launchers.get(k).map_or(0.0, |l| l.angle);
        [a(0), a(1)]
    }

    /// The bombs aboard: their mass (kg) and the station of their middle (m
    /// aft of the datum), for `Plane::stores` and `Plane::stores_at`.
    pub fn stores(&self) -> (f64, f64) {
        let Some(bay) = self.bay else { return (0.0, 0.0) };
        let n = self.slots.iter().filter(|s| s.loaded).count();
        (bay.mass * n as f64, if n > 0 { bay.at } else { 0.0 })
    }

    /// Where a bomb is now (body frame), and how its launcher has turned it.
    fn slot_now(&self, i: usize) -> (DVec3, DQuat) {
        let s = &self.slots[i];
        let l = &self.launchers[s.launcher];
        let q = DQuat::from_axis_angle(l.axis, l.angle);
        (l.pivot + q * (s.rest - l.pivot), q)
    }

    /// The loaded bomb at the bottom of a launcher that has stopped turning, if there is one.
    fn ready(&self, launcher: usize) -> Option<usize> {
        let l = self.launchers.get(launcher)?;
        if (l.angle - l.target).abs() > 1e-6 {
            return None;
        }
        self.slots.iter().enumerate().filter(|(i, s)| s.launcher == launcher && s.loaded && {
            let (p, _) = self.slot_now(*i);
            let r = s.rest - l.pivot;
            // (straight below the launcher's axis, to within a few degrees)
            (p - l.pivot).y < -0.98 * r.length()
        }).map(|(i, _)| i).next()
    }

    pub fn station(&self, i: usize) -> Option<&Station> {
        self.stations.get(i)
    }

    pub fn loaded(&self, i: usize) -> bool {
        self.stations.get(i).is_some_and(|s| s.loaded)
    }

    pub fn toggle_arm(&mut self) -> bool {
        self.armed = !self.armed;
        if !self.armed {
            self.clear_lock();
        }
        self.armed
    }

    pub fn request_cycle(&mut self) {
        self.cycle = true;
    }

    pub fn request_fire(&mut self) {
        self.fire = true;
    }

    /// Is the loaded missile of this model piece gone (and so hidden)?
    pub fn hides_piece(&self, name: &str) -> bool {
        self.stations
            .iter()
            .any(|s| s.piece.is_some() && s.spec.piece == name && !s.loaded)
            || self.slots.iter().any(|s| !s.loaded && s.name == name)
    }

    /// Fly the seeker and every missile on.  `dt` is the fixed physics step;
    /// `powered` is the aircraft's electrical bus.
    pub fn step(
        &mut self,
        dt: f64,
        plane: &crate::plane::Plane,
        targets: &[Target],
        world: &World,
        powered: bool,
    ) -> Vec<Event> {
        let mut events = Vec::new();
        let can_seek = self.armed && powered && !self.stations.is_empty();
        if !can_seek {
            self.clear_lock();
            self.seeker_tone = 0.0;
        }

        if std::mem::take(&mut self.cycle) {
            if !self.armed {
                events.push(Event::Refused(Refusal::NotArmed));
            } else if !powered {
                events.push(Event::Refused(Refusal::NoPower));
            } else if self.stations.is_empty() {
                events.push(Event::Refused(Refusal::NoWeapons));
            } else if !self.cycle_target(plane, targets) {
                events.push(Event::Refused(Refusal::NoTarget));
            }
        }

        if can_seek {
            if let Some(key) = self.target.clone() {
                if let Some(t) = targets.iter().find(|t| t.key == key) {
                    let (range, angle) = Self::aim(plane, t);
                    if range >= MIN_RANGE && range <= Self::lock_range(t.size) && angle <= LOCK_CONE
                    {
                        self.lock = (self.lock + dt / LOCK_TIME).min(1.0);
                        self.set_view(t, plane);
                        if self.lock >= 1.0 && !self.locked {
                            self.locked = true;
                            events.push(Event::Locked);
                        }
                    } else {
                        self.lock = (self.lock - dt * LOCK_DECAY).max(0.0);
                        self.set_view(t, plane);
                        if self.lock <= 0.0 {
                            self.target = None;
                            self.target_view = None;
                            self.locked = false;
                            events.push(Event::Lost);
                        }
                    }
                } else {
                    self.target = None;
                    self.lock = 0.0;
                    self.target_view = None;
                    self.locked = false;
                    events.push(Event::Lost);
                }
            } else {
                self.lock = 0.0;
                self.target_view = None;
                self.locked = false;
            }
        }

        if std::mem::take(&mut self.fire) {
            events.extend(self.try_fire(plane, powered));
        }

        for m in &mut self.missiles {
            m.step(dt, targets, world, &mut events);
        }
        self.missiles.retain(|m| m.alive);

        // The launchers turn the next bomb down; the bombs fall.
        if let Some(bay) = self.bay {
            for l in &mut self.launchers {
                let d = l.target - l.angle;
                l.angle += d.clamp(-bay.rate * dt, bay.rate * dt);
            }
            for b in &mut self.bombs {
                b.step(dt, bay, world, &mut events);
            }
            self.bombs.retain(|b| b.alive);
        }

        self.seeker_tone = if can_seek {
            if self.target_view.is_some() {
                (0.25 + 0.75 * self.lock) as f32
            } else {
                0.1
            }
        } else {
            0.0
        };
        events
    }

    /// Lock range for a target's size class (m).
    fn lock_range(size: u8) -> f64 {
        LOCK_BASE + LOCK_SIZE * size.min(4) as f64
    }

    /// Range and angle off the nose to a target.
    fn aim(plane: &crate::plane::Plane, t: &Target) -> (f64, f64) {
        let d = t.pos - plane.pos;
        (
            d.length(),
            plane.forward().angle_between(d.normalize_or_zero()),
        )
    }

    fn set_view(&mut self, t: &Target, plane: &crate::plane::Plane) {
        let d = t.pos - plane.pos;
        let range = d.length();
        let los = d.normalize_or_zero();
        self.target_view = Some(TargetView {
            pos: t.pos,
            label: t.label.clone(),
            range,
            closure: (t.vel - plane.vel).dot(los),
        });
    }

    fn clear_lock(&mut self) {
        self.target = None;
        self.target_view = None;
        self.lock = 0.0;
        self.locked = false;
    }

    fn cycle_target(&mut self, plane: &crate::plane::Plane, targets: &[Target]) -> bool {
        let mut cand: Vec<(f64, f64, usize)> = Vec::new();
        for (i, t) in targets.iter().enumerate() {
            let (range, angle) = Self::aim(plane, t);
            if range >= MIN_RANGE && range <= Self::lock_range(t.size) && angle <= LOCK_CONE {
                cand.push((angle, range, i));
            }
        }
        if cand.is_empty() {
            self.clear_lock();
            return false;
        }
        cand.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
        let current = self
            .target
            .as_ref()
            .and_then(|k| cand.iter().position(|(_, _, i)| &targets[*i].key == k));
        let pick = current.map_or(0, |i| if cand.len() > 1 { (i + 1) % cand.len() } else { i });
        let t = &targets[cand[pick].2];
        let key = t.key.clone();
        if self.target.as_ref() != Some(&key) {
            self.lock = 0.0;
            self.locked = false;
        }
        self.target = Some(key);
        self.set_view(t, plane);
        true
    }

    fn station_ok(&self, plane: &crate::plane::Plane, i: usize) -> bool {
        let Some(s) = self.stations.get(i) else {
            return false;
        };
        // A wingtip that has been torn away takes its missile with it.
        s.loaded && s.piece.is_some() && plane.dmg.wing[s.spec.side] as f64 + 0.5 >= s.point.x.abs()
    }

    /// Drops the bomb at the bottom of the next launcher, the bays taking turns.
    fn try_release(&mut self, plane: &crate::plane::Plane, bay: &'static Bay) -> Vec<Event> {
        if plane.canopy < 0.98 {
            return vec![Event::Refused(Refusal::BayShut)];
        }
        let n = self.launchers.len();
        let Some((k, i)) = (0..n).map(|d| (self.next_bay + d) % n).find_map(|k| self.ready(k).map(|i| (k, i))) else {
            return vec![Event::Refused(Refusal::NoBombs)];
        };
        let (at, turned) = self.slot_now(i);
        let pos = plane.model_pos() + plane.rot * at;
        let vel = plane.vel + plane.rot * DVec3::NEG_Y * bay.eject;
        self.bombs.push(Bomb { slot: i, pos, vel, rot: plane.rot * turned, age: 0.0, chute: None, alive: true });
        self.slots[i].loaded = false;
        // That launcher turns its next bomb down; the other bay drops next.
        if self.slots.iter().any(|s| s.launcher == k && s.loaded) {
            self.launchers[k].target += bay.step;
        }
        self.next_bay = (k + 1) % n;
        vec![Event::Released]
    }

    fn try_fire(&mut self, plane: &crate::plane::Plane, powered: bool) -> Vec<Event> {
        if !self.armed {
            return vec![Event::Refused(Refusal::NotArmed)];
        }
        if !powered {
            return vec![Event::Refused(Refusal::NoPower)];
        }
        if let (Some(bay), true) = (self.bay, self.has_bombs()) {
            return self.try_release(plane, bay);
        }
        if self.stations.is_empty() {
            return vec![Event::Refused(Refusal::NoWeapons)];
        }
        if self.lock < 1.0 || self.target.is_none() {
            return vec![Event::Refused(Refusal::NoLock)];
        }
        let Some(i) = (0..self.stations.len()).find(|i| self.station_ok(plane, *i)) else {
            return vec![Event::Refused(Refusal::NoMissiles)];
        };
        let st = &self.stations[i];
        let pos = plane.model_pos() + plane.rot * st.point;
        let vel = plane.vel + plane.forward() * 12.0;
        let rot = plane.rot;
        let target = self.target.clone();
        self.missiles.push(Missile {
            station: i,
            pos,
            vel,
            rot,
            age: 0.0,
            burn: 0.0,
            target,
            alive: true,
        });
        self.stations[i].loaded = false;
        vec![Event::Fired { station: i }]
    }
}

impl Missile {
    fn step(&mut self, dt: f64, targets: &[Target], world: &World, events: &mut Vec<Event>) {
        self.age += dt;
        self.burn = if self.age < BOOST_TIME {
            (1.0 - self.age / BOOST_TIME) as f32
        } else {
            0.0
        };
        if self.age >= MISSILE_LIFE {
            events.push(Event::Blast {
                pos: self.pos,
                power: 0.4,
                size: 0.5,
                target: None,
            });
            self.alive = false;
            return;
        }

        let tgt = self
            .target
            .as_ref()
            .and_then(|k| targets.iter().find(|t| &t.key == k));
        self.fly(dt, tgt);

        if let Some(t) = tgt {
            let d = (t.pos - self.pos).length();
            let radius = target_radius(t.size);
            if d <= radius + FUSE_MARGIN {
                events.push(Event::Blast {
                    pos: self.pos,
                    power: blast_power(t.size),
                    size: t.size as f32,
                    target: Some(t.key.clone()),
                });
                self.alive = false;
                return;
            }
        }

        // The ground (or the sea) ends it, too.
        let (lat, lon, alt) = geo::pos_to_lla(self.pos);
        if let Some(g) = world.ground(lat, lon) {
            if alt <= g.h + 0.6 {
                events.push(Event::Blast {
                    pos: geo::lla_to_pos(lat, lon, g.h),
                    power: 0.8,
                    size: 0.6,
                    target: None,
                });
                self.alive = false;
            }
        } else if alt < 0.0 {
            events.push(Event::Blast {
                pos: self.pos,
                power: 0.6,
                size: 0.5,
                target: None,
            });
            self.alive = false;
        }
    }

    /// One step of guidance and motion, without the hit and ground checks.
    fn fly(&mut self, dt: f64, tgt: Option<&Target>) {
        if let Some(t) = tgt {
            if !self.steer(dt, t) {
                // The target has slid out of the seeker's gimbal: the missile
                // flies on, but it is no longer guiding. (The fuse still gets
                // its chance this step.)
                self.target = None;
            }
        }

        let speed = self.vel.length();
        let mut acc = self.vel.normalize_or_zero()
            * if self.age < BOOST_TIME {
                BOOST_ACC
            } else {
                0.0
            };
        if speed > 1.0 {
            acc -= self.vel / speed * (DRAG_K * speed * speed);
        }
        acc -= self.pos.normalize() * G0;
        self.vel += acc * dt;
        let s = self.vel.length();
        if s > 1_000.0 {
            self.vel *= 1_000.0 / s;
        }
        self.pos += self.vel * dt;
        // The model follows the flight path (the missile is symmetric, so its
        // roll does not matter).
        if self.vel.length_squared() > 1.0 {
            self.rot = DQuat::from_rotation_arc(DVec3::NEG_Z, self.vel.normalize());
        }
    }

    /// Turn the flight path towards the target's lead point. The fins bend
    /// the velocity itself, not just the model, so this works after burnout
    /// too. Returns false when the target is outside the seeker's gimbal.
    fn steer(&mut self, dt: f64, t: &Target) -> bool {
        let los = t.pos - self.pos;
        let dist = los.length();
        let los_hat = los.normalize_or_zero();
        let speed = self.vel.length();
        let angle = self.vel.normalize_or_zero().angle_between(los_hat);
        if angle > SEEKER_GIMBAL || dist <= 1.0 || speed <= 1.0 {
            return false;
        }
        // Lead the target: where it will be when the missile can get there,
        // solved a few times because the range changes too.
        let closing = (speed + t.vel.dot(los_hat)).max(150.0);
        let mut t_go = dist / closing;
        for _ in 0..3 {
            t_go = (t.pos + t.vel * t_go - self.pos).length() / closing;
        }
        let aim = t.pos + t.vel * t_go.clamp(0.0, 15.0);
        let desired = (aim - self.pos).normalize_or_zero();
        let cur = self.vel / speed;
        let max_rate = MAX_G * G0 / speed.max(100.0);
        let turn = (max_rate * dt).min(cur.angle_between(desired));
        let axis = cur.cross(desired).normalize_or_zero();
        if axis != DVec3::ZERO && turn > 0.0 {
            self.vel = DQuat::from_axis_angle(axis, turn) * self.vel;
        }
        true
    }
}

impl Bomb {
    fn step(&mut self, dt: f64, bay: &Bay, world: &World, events: &mut Vec<Event>) {
        self.age += dt;
        self.fly(dt, bay);
        let (lat, lon, alt) = geo::pos_to_lla(self.pos);
        let (g_h, water) = match world.ground(lat, lon) {
            Some(g) => (g.h, g.water),
            None => (0.0, true),
        };
        // The parachute comes out low down, or a second after a low release.
        if self.chute.is_none() && bay.chute_area > 0.0 && self.age > 1.0 && alt - g_h < bay.chute_agl {
            self.chute = Some(self.age);
        }
        if bay.yield_kt > 0.0 {
            let v_up = self.vel.dot(self.pos.normalize());
            let airburst = bay.burst_agl > 0.0 && self.age > 1.5 && v_up < -10.0 && alt <= g_h + bay.burst_agl;
            let contact = alt <= g_h + 0.5;
            if airburst || contact {
                let det_alt = if contact { g_h.max(alt) + 2.0 } else { alt.max(g_h + 2.0) };
                events.push(Event::Nuke {
                    pos: geo::lla_to_pos(lat, lon, det_alt),
                    ground: geo::lla_to_pos(lat, lon, g_h),
                    water,
                    yield_kt: bay.yield_kt,
                });
                self.alive = false;
            } else if self.age >= BOMB_LIFE {
                self.alive = false;
            }
            return;
        }
        let gone = match world.ground(lat, lon) {
            Some(g) if alt <= g.h + 0.5 => Some((geo::lla_to_pos(lat, lon, g.h), if g.water { 0.7 } else { 1.0 })),
            None if alt <= 0.0 => Some((geo::lla_to_pos(lat, lon, 0.0), 0.7)),
            _ => None,
        };
        if let Some((pos, k)) = gone {
            events.push(Event::Blast { pos, power: bay.power * k, size: 3.0, target: None });
            self.alive = false;
        } else if self.age >= BOMB_LIFE {
            self.alive = false;
        }
    }

    /// How far its parachute is out: 0 packed or with the lines still
    /// running out, 1 full; the drag area goes as its square.
    pub fn chute_fill(&self) -> f64 {
        self.chute.map_or(0.0, |t0| ((self.age - t0 - CHUTE_STRETCH) / CHUTE_FILL).clamp(0.0, 1.0))
    }

    /// Gravity and the body's drag, and its parachute's once that is out; the
    /// fins (then the risers, pulling its tail up behind it) turn it to point
    /// along its path, so that under the canopy it hangs straight nose-down.
    fn fly(&mut self, dt: f64, bay: &Bay) {
        let alt = geo::pos_to_lla(self.pos).2;
        let speed = self.vel.length();
        let fill = self.chute_fill();
        let drag_area = bay.cd * bay.area + bay.chute_area * fill * fill;
        let k = 0.5 * crate::plane::density(alt.max(0.0)) * drag_area / bay.mass;
        // (exact for the drag over the step, so the canopy's bite cannot overshoot)
        self.vel /= 1.0 + k * speed * dt;
        self.vel -= self.pos.normalize() * (G0 * dt);
        self.pos += self.vel * dt;
        if speed > 1.0 {
            let nose = self.rot * DVec3::NEG_Z;
            let turn = DQuat::from_rotation_arc(nose, self.vel / speed);
            let rate = if self.chute.is_some() { BOMB_WEATHERVANE + (CHUTE_WEATHERVANE - BOMB_WEATHERVANE) * fill } else { BOMB_WEATHERVANE };
            let t = (rate * dt).min(1.0);
            self.rot = (DQuat::IDENTITY.slerp(turn, t) * self.rot).normalize();
        }
    }
}

/// How far from a target's centre its fuse should fire (m): its half span,
/// with a little room to spare.
fn target_radius(size: u8) -> f64 {
    let ty = &crate::airmodels::TYPES[size.min(4) as usize];
    (ty.span as f64 * 0.5).max(5.0)
}

fn blast_power(size: u8) -> f32 {
    (1.0 + 0.25 * size.min(4) as f32).min(2.2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::airframe::{Anim, Mesh, Piece, Role, Vis};
    use glam::Vec3;

    fn sidewinder(name: &'static str, x: f32) -> Piece {
        Piece {
            hotspot: None,
            name,
            group: crate::airframe::G_LWING,
            mesh: Mesh::default(),
            parent: None,
            pivot: Vec3::new(x, 0.0, 1.4),
            axis: Vec3::X,
            anim: Anim::Fixed,
            role: Role::Other,
            vis: Vis::Always,
            glass: false,
            occluder: false,
        }
    }

    fn hornet_with_missiles() -> (crate::plane::Plane, Vec<Piece>) {
        let pieces = vec![
            sidewinder("left sidewinder", -5.9),
            sidewinder("right sidewinder", 5.9),
        ];
        let plane =
            crate::plane::Plane::spawn(&crate::aircraft::fa18::SPEC, 0.0, 0.0, 1_000.0, 0.0, 200.0);
        (plane, pieces)
    }

    #[test]
    fn a_target_in_front_locks_and_fires() {
        let (plane, pieces) = hornet_with_missiles();
        let mut w = Weapons::new(&crate::aircraft::fa18::SPEC, &pieces);
        w.armed = true;
        let target = Target {
            key: TargetKey::Live("TEST123".into()),
            pos: plane.pos + plane.forward() * 5_000.0,
            vel: plane.vel,
            size: 2,
            label: "TEST123".into(),
        };
        assert!(w.cycle_target(&plane, std::slice::from_ref(&target)));
        w.lock = 1.0;
        let events = w.try_fire(&plane, true);
        assert!(matches!(events.as_slice(), [Event::Fired { station: 0 }]));
        assert!(!w.loaded(0));
        assert_eq!(w.missiles.len(), 1);
    }

    /// The B-2 drops its bombs only with the bays open, the bays taking turns,
    /// each launcher turning its next bomb down before it can drop again.
    #[test]
    fn the_b2_drops_in_turn_with_its_bays_open() {
        let spec = &crate::aircraft::b2::SPEC;
        let model = crate::aircraft::b2::build();
        let mut plane = crate::plane::Plane::spawn(spec, 0.0, 0.0, 3_000.0, 0.0, 200.0);
        let mut w = Weapons::new(spec, &model.pieces);
        assert_eq!(w.slots.len(), 16);
        assert_eq!(w.bombs_left(), vec![8, 8]);
        assert!((w.stores().0 - 16.0 * crate::aircraft::b2::BAY.mass).abs() < 1e-6);
        w.armed = true;
        assert!(matches!(w.try_fire(&plane, true).as_slice(), [Event::Refused(Refusal::BayShut)]));
        plane.canopy = 1.0;
        assert!(matches!(w.try_fire(&plane, true).as_slice(), [Event::Released]));
        assert!(matches!(w.try_fire(&plane, true).as_slice(), [Event::Released]));
        assert_eq!(w.bombs_left(), vec![7, 7]);
        // Both launchers still turning: nothing at the bottom yet.
        assert!(matches!(w.try_fire(&plane, true).as_slice(), [Event::Refused(Refusal::NoBombs)]));
        let bay = w.bay.unwrap();
        for _ in 0..((bay.step / bay.rate / 0.02).ceil() as usize + 1) {
            for l in &mut w.launchers {
                l.angle += (l.target - l.angle).clamp(-bay.rate * 0.02, bay.rate * 0.02);
            }
        }
        for _ in 0..14 {
            assert!(matches!(w.try_fire(&plane, true).as_slice(), [Event::Released]));
            for l in &mut w.launchers {
                l.angle = l.target;
            }
        }
        assert_eq!(w.bombs_left(), vec![0, 0]);
        assert_eq!(w.stores().0, 0.0);
        // Stocked again (a respawn in arcade mode), then emptied (out of it).
        w.stock_bays(true);
        assert_eq!(w.bombs_left(), vec![8, 8]);
        assert!(w.launchers.iter().all(|l| l.angle == 0.0));
        w.stock_bays(false);
        assert_eq!(w.stores(), (0.0, 0.0));
        assert!(matches!(w.try_fire(&plane, true).as_slice(), [Event::Refused(Refusal::NoBombs)]));
        assert!(model.pieces.iter().filter(|p| p.name.contains(" bomb ")).all(|p| w.hides_piece(p.name)));
        // Every bomb left from under its launcher, below the closed doors' line.
        for b in &w.bombs {
            let body = plane.rot.inverse() * (b.pos - plane.model_pos());
            assert!(body.y < -0.4, "a bomb left from {body:?}");
        }
    }

    /// A bomb falls under gravity, slowed by its drag, and turns to point along its path.
    #[test]
    fn a_bomb_falls_nose_along_its_path() {
        let bay = &crate::aircraft::b2::BAY;
        let pos = geo::lla_to_pos(0.0, 0.0, 10_000.0);
        let up = pos.normalize();
        let east = DVec3::Y.cross(up).normalize();
        let rot = DQuat::from_rotation_arc(DVec3::NEG_Z, east);
        let mut b = Bomb { slot: 0, pos, vel: east * 200.0, rot, age: 0.0, chute: None, alive: true };
        for _ in 0..1000 {
            b.fly(0.01, bay);
        }
        let fell = 10_000.0 - geo::pos_to_lla(b.pos).2;
        // 10 s: 0.5 g t² is 490 m; drag takes a little of it.
        assert!(fell > 440.0 && fell < 495.0, "fell {fell} m");
        let along = (b.rot * DVec3::NEG_Z).dot(b.vel.normalize());
        assert!(along > 0.995, "nose {along} off the path");
        assert!(b.vel.dot(east) < 200.0 && b.vel.dot(east) > 180.0);
    }

    /// A B83 dropped from 12 km falls free, nose pitching down along its
    /// path; its parachute opens 1.5 km up, takes it from supersonic to the
    /// reference's 20 m/s in a few seconds, and it hangs straight nose-down,
    /// falling plumb, all the way to its fuze height.
    #[test]
    fn a_bomb_under_its_chute_hangs_nose_down() {
        let bay = &crate::aircraft::b2::BAY;
        let pos = geo::lla_to_pos(0.0, 0.0, 12_000.0);
        let east = DVec3::Y.cross(pos.normalize()).normalize();
        let rot = DQuat::from_rotation_arc(DVec3::NEG_Z, east);
        let mut b = Bomb { slot: 0, pos, vel: east * 240.0, rot, age: 0.0, chute: None, alive: true };
        let dt = 0.01;
        let (mut peak_g, mut slow_at) = (0.0f64, None);
        loop {
            let alt = geo::pos_to_lla(b.pos).2;
            if alt <= bay.burst_agl {
                break;
            }
            b.age += dt;
            if b.chute.is_none() && b.age > 1.0 && alt < bay.chute_agl {
                b.chute = Some(b.age);
            }
            let v0 = b.vel;
            b.fly(dt, bay);
            let up = b.pos.normalize();
            peak_g = peak_g.max(((b.vel - v0) / dt + up * G0).length() / G0);
            if let (Some(t0), None) = (b.chute, slow_at) {
                if b.vel.length() < 25.0 {
                    slow_at = Some(b.age - t0);
                }
            }
            assert!(b.age < 200.0, "still falling at {alt} m");
        }
        let up = b.pos.normalize();
        let nose_down = (b.rot * DVec3::NEG_Z).dot(-up);
        let flat = (b.vel - up * b.vel.dot(up)).length();
        assert!(nose_down > 0.995, "nose {:.1} deg off straight down", nose_down.acos().to_degrees());
        assert!(b.vel.length() > 17.0 && b.vel.length() < 24.0, "{} m/s under the canopy", b.vel.length());
        assert!(flat < 2.0, "still drifting {flat} m/s");
        let slow = slow_at.expect("never slowed");
        assert!(slow < 5.0, "took {slow} s to slow to 25 m/s");
        assert!(peak_g > 15.0 && peak_g < 70.0, "peak {peak_g} g");
        assert!(b.age > 65.0 && b.age < 110.0, "fell for {} s", b.age);
    }

    #[test]
    fn safe_aircraft_refuses_to_fire() {
        let (plane, pieces) = hornet_with_missiles();
        let mut w = Weapons::new(&crate::aircraft::fa18::SPEC, &pieces);
        w.armed = false;
        w.lock = 1.0;
        let events = w.try_fire(&plane, true);
        assert!(matches!(
            events.as_slice(),
            [Event::Refused(Refusal::NotArmed)]
        ));
    }

    #[test]
    fn a_second_shot_uses_the_other_wingtip() {
        let (plane, pieces) = hornet_with_missiles();
        let mut w = Weapons::new(&crate::aircraft::fa18::SPEC, &pieces);
        w.armed = true;
        let target = Target {
            key: TargetKey::Live("TEST123".into()),
            pos: plane.pos + plane.forward() * 5_000.0,
            vel: plane.vel,
            size: 2,
            label: "TEST123".into(),
        };
        w.target = Some(target.key.clone());
        w.lock = 1.0;
        assert!(matches!(
            w.try_fire(&plane, true).as_slice(),
            [Event::Fired { station: 0 }]
        ));
        assert!(matches!(
            w.try_fire(&plane, true).as_slice(),
            [Event::Fired { station: 1 }]
        ));
        assert!(matches!(
            w.try_fire(&plane, true).as_slice(),
            [Event::Refused(Refusal::NoMissiles)]
        ));
    }

    #[test]
    fn guided_missile_closes_on_a_target() {
        let start = geo::lla_to_pos(0.0, 0.0, 1_000.0);
        let mut m = Missile {
            station: 0,
            pos: start,
            vel: DVec3::X * 200.0,
            rot: DQuat::from_rotation_arc(DVec3::NEG_Z, DVec3::X),
            age: 0.0,
            burn: 0.0,
            target: None,
            alive: true,
        };
        let mut t = Target {
            key: TargetKey::Live("LEAD".into()),
            pos: start + DVec3::new(2_000.0, 0.0, -1_000.0),
            vel: DVec3::NEG_Z * 200.0,
            size: 2,
            label: "LEAD".into(),
        };
        let dt = 1.0 / 180.0;
        let mut closest = (t.pos - m.pos).length();
        for _ in 0..(20.0 / dt) as usize {
            m.age += dt;
            m.fly(dt, Some(&t));
            t.pos += t.vel * dt;
            closest = closest.min((t.pos - m.pos).length());
        }
        assert!(closest < target_radius(2) + FUSE_MARGIN, "missed by {closest:.0} m");
    }

    #[test]
    fn guidance_turns_the_flight_path_after_burnout() {
        let mut m = Missile {
            station: 0,
            pos: DVec3::ZERO,
            vel: DVec3::X * 300.0,
            rot: DQuat::IDENTITY,
            age: 10.0,
            burn: 0.0,
            target: None,
            alive: true,
        };
        let target = Target {
            key: TargetKey::Live("TURN".into()),
            pos: DVec3::new(1_000.0, 0.0, -1_000.0),
            vel: DVec3::ZERO,
            size: 2,
            label: "TURN".into(),
        };
        for _ in 0..180 {
            assert!(m.steer(1.0 / 180.0, &target));
        }
        // It started flying +X; a second of 32 g at 300 m/s should have bent
        // the flight path well towards -Z.
        assert!(m.vel.z < -100.0, "{:?}", m.vel);
    }

    #[test]
    fn lock_range_grows_with_the_target() {
        assert!(Weapons::lock_range(4) > Weapons::lock_range(0));
        assert!((Weapons::lock_range(0) - LOCK_BASE).abs() < 1e-9);
    }

    #[test]
    fn a_big_aircraft_needs_a_bigger_fuse() {
        assert!(target_radius(4) > target_radius(0));
        assert!(blast_power(4) > blast_power(0));
    }

    #[test]
    fn the_hornet_has_two_stations() {
        let w = Weapons::new(&crate::aircraft::fa18::SPEC, &[]);
        assert_eq!(w.stations.len(), 2);
        assert!(w.has_weapons());
        assert!(w.stations.iter().all(|s| s.loaded));
    }
}
