//! A helicopter's flight (`Spec::rotor`): none of the wing's model applies,
//! so it has its own step, driven by the type's `Rotorcraft` data.
//!
//! - `rotor.rs`: the main rotor by blade elements over the disc, its inflow
//!   (momentum theory, translational lift, the transverse flow effect,
//!   ground effect, the vortex ring state), flapping (the disc's tilt and
//!   coning, the hub moment) and the blades;
//! - `loads.rs`: the anti-torque system, the fuselage, stabiliser and fin, the
//!   rotor's wake on them;
//! - `engine.rs`: turboshafts under a FADEC (or a governed piston), the start,
//!   the ratings and the first limit indicator, the freewheels;
//! - `afcs.rs`: stability augmentation, attitude and heading hold, the
//!   autopilot's upper modes;
//! - `trim.rs`: the trimmed state for a speed and climb (air starts, checks).
//!
//! Here: the controls (collective, cyclic with its trim, force trim release
//! and beep, pedals), the drivetrain (the rotor's speed from the engines'
//! torque against the rotors', with the energy stored in it, which is what
//! carries an autorotation's flare), the torque reaction, the skids on the
//! ground (sliding, running landings, rolling over on one skid), the six
//! degrees of freedom, and what the instruments and the damage model read.
//!
//! The body frame is the model's: +X right, +Y up, -Z forward; the origin is
//! the reference CG, and the loads are taken about the CG as the fuel and
//! payload put it (`Plane::cg`, the `Spec::cg` stations in metres).

pub mod afcs;
pub mod damage;
pub mod engine;
pub mod loads;
pub mod rotor;
pub mod trim;
#[cfg(test)]
pub(crate) mod tests;
#[cfg(test)]
mod damage_tests;

pub use afcs::{AfcsState, Upper};
pub use engine::{EngineState, Limiter, Phase, RatingMode, Switch};
pub use loads::{Pitches, TailState};
pub use rotor::RotorState;

use super::{density, sound_speed, Controls, Impact, Plane};
use crate::aircraft::rotorcraft::Rotorcraft;
use crate::geo;
use crate::world::World;
use glam::{DMat3, DQuat, DVec3};
use rotor::smooth;

/// What has gone past a limit, accumulated (s, weighted by how far past),
/// for the damage model (segment 4) and the exceedance log.
#[derive(Clone, Copy, Debug, Default)]
pub struct Over {
    /// rotor speed above its maximum (power on or off), below its minimum in flight
    pub nr_high: f64,
    pub nr_low: f64,
    /// the rotor has been past `Limits::nr_burst`
    pub nr_burst: bool,
    /// mast moment past its limit
    pub mast: f64,
    /// faster than VNE
    pub vne: f64,
    /// the hardest the skids have met the ground (m/s)
    pub touchdown: f64,
}

/// What the warnings say now.
#[derive(Clone, Copy, Debug, Default)]
pub struct Warn {
    pub low_nr: bool,
    pub high_nr: bool,
    pub vrs: bool,
    pub rbs: bool,
    pub mast: bool,
    pub tail: bool,
    pub vne: bool,
    /// an engine out of flight while the others are (or all out, airborne)
    pub eng_out: bool,
    /// an engine past its rating in force (torque, N1 or TOT)
    pub over_power: bool,
}

/// Everything a helicopter keeps from one step to the next.
#[derive(Clone, Debug)]
pub struct HeliState {
    pub rotor: RotorState,
    pub tail: TailState,
    pub engines: Vec<EngineState>,
    pub afcs: AfcsState,
    /// the controls as they stand (stick units, as `Plane::stick`: pitch + aft,
    /// yaw + right pedal, roll + right): the trim, the pilot's hand off it, the AFCS
    pub controls: DVec3,
    pub trim: DVec3,
    /// the pilot's hand off the trim (smoothed)
    pub dev: DVec3,
    /// the trim release's latch: where the stick was let go of
    hold: DVec3,
    ftr_prev: bool,
    /// the blade pitches the controls set
    pub pitches: Pitches,
    /// the rotor brake applied
    pub rotor_brake: bool,
    /// starting automatically (F4): the switches go to FLT once at idle
    pub auto: bool,
    /// the rotor speed the FADEC governs to (fraction)
    pub nr_ref: f64,
    gov_i: f64,
    /// the torque the main rotor shaft carries (N m), the mast moment (N m)
    /// and as a fraction of its limit
    pub shaft_torque: f64,
    pub mast_moment: f64,
    pub mast_frac: f64,
    /// effective translational lift: 0 in the hover .. 1 through it
    pub etl: f64,
    /// the VNE in force (m/s indicated: altitude, an engine out, power off)
    pub vne: f64,
    /// the stabiliser's and the fin's lift (N)
    pub stab_lift: f64,
    pub fin_lift: f64,
    /// how much of the weight is on the skids (0..1)
    pub skid_load: f64,
    /// how far the cross tubes are bent up by the ground, each side's front
    /// and aft (m, besides the lasting sag of `Damage::skid`)
    pub skid_flex: [[f64; 2]; 2],
    pub over: Over,
    pub warn: Warn,
    /// what is broken and what is straining (`damage.rs`)
    pub harm: damage::Harm,
    /// the engines that were lit last step (for flameout notes)
    lit_prev: Vec<bool>,
    /// blade 0's azimuth as it is drawn (rad; `Plane::rotor_show`)
    pub show_az: f64,
    /// the tail fan's angle as it is drawn (rad; `Plane::rotor_show`)
    pub show_fan: f64,
}

impl HeliState {
    pub fn new(rc: &Rotorcraft) -> Self {
        HeliState {
            rotor: RotorState::new(&rc.main),
            tail: TailState::default(),
            engines: vec![EngineState::new(); rc.power.count],
            afcs: AfcsState::default(),
            controls: DVec3::ZERO,
            trim: DVec3::ZERO,
            dev: DVec3::ZERO,
            hold: DVec3::ZERO,
            ftr_prev: false,
            pitches: Pitches::default(),
            rotor_brake: false,
            auto: false,
            nr_ref: 1.0,
            gov_i: 0.0,
            shaft_torque: 0.0,
            mast_moment: 0.0,
            mast_frac: 0.0,
            etl: 0.0,
            vne: rc.limits.vne_at(0.0),
            stab_lift: 0.0,
            fin_lift: 0.0,
            skid_load: 0.0,
            skid_flex: [[0.0; 2]; 2],
            over: Over::default(),
            warn: Warn::default(),
            harm: damage::Harm::new(rc),
            lit_prev: vec![false; rc.power.count],
            show_az: 0.0,
            show_fan: 0.0,
        }
    }

    /// Rotor speed (fraction of 100 %).
    pub fn nr(&self, rc: &Rotorcraft) -> f64 {
        self.rotor.omega / rc.main.omega()
    }

    pub fn is_finite(&self) -> bool {
        let r = &self.rotor;
        [r.omega, r.beta0, r.beta1c, r.beta1s, r.vi, r.thrust, self.tail.vi, self.tail.thrust, self.gov_i].iter().all(|x| x.is_finite())
            && r.force.is_finite()
            && r.hub_moment.is_finite()
            && self.controls.is_finite()
            && self.trim.is_finite()
            && self.engines.iter().all(|e| e.ng.is_finite() && e.tot.is_finite() && e.power.is_finite() && e.health.is_finite())
            && r.blades.iter().all(|b| [b.flap, b.lag, b.bend, b.integrity].iter().chain(b.warp.iter()).all(|x| x.is_finite()))
            && [self.harm.unbalance, self.harm.track, self.harm.inertia_lost, self.harm.stress].iter().all(|x| x.is_finite())
    }
}

/// How much of the cyclic's and the pedals' real travel (pitch, yaw, roll)
/// the pilot's hand can add to the trim with the game's stick hard over. A
/// real cyclic's whole throw, half a metre of it, is never used in flight:
/// put on the few centimetres of a joystick, or a key, it pitched the
/// aircraft at 120°/s. At these it rolls at about 60°/s and pitches at about
/// 50°/s, what a light twin is flown at (est.); the trim still has it all.
const HAND: DVec3 = DVec3::new(0.50, 0.65, 0.70);
/// The collective's speed under the keys (of its travel a second), going up.
const LEVER_RATE: f64 = 0.22;

/// The blade pitches for a collective lever position (0..1) and the cyclic
/// and pedals (stick units). The cyclic is phased so a fore-and-aft stick
/// tilts the disc fore and aft (a stiff rotor responds less than 90° after
/// the pitch input: the swashplate leads by the difference).
pub fn pitches(rc: &Rotorcraft, lever: f64, stick: DVec3) -> Pitches {
    let mr = &rc.main;
    let theta0 = mr.collective[0] + (mr.collective[1] - mr.collective[0]) * lever.clamp(0.0, 1.0);
    let fwd = -stick.x.clamp(-1.0, 1.0) * mr.cyclic[0];
    let right = stick.z.clamp(-1.0, 1.0) * mr.cyclic[1];
    let a = fwd.hypot(right);
    let (theta1c, theta1s) = if a > 1e-9 {
        // the disc's low point, then the pitch's least a quarter turn (less the stiffness's lead) before it
        let psi_low = (mr.direction * right).atan2(-fwd);
        let g = mr.lock() / 8.0;
        let phase = std::f64::consts::FRAC_PI_2 - mr.stiffness().atan2(g);
        let psi_min = psi_low - phase;
        (-a * psi_min.cos(), -a * psi_min.sin())
    } else {
        (0.0, 0.0)
    };
    Pitches { theta0, theta1c, theta1s, pedal: stick.y.clamp(-1.0, 1.0) }
}

impl Plane {
    /// The rotorcraft state, if this is a helicopter.
    pub fn heli(&self) -> Option<&HeliState> {
        self.heli.as_deref()
    }
    pub fn heli_mut(&mut self) -> Option<&mut HeliState> {
        self.heli.as_deref_mut()
    }

    /// The pitch and the bank (rad) and the heading (rad, true).
    fn heli_attitude(&self) -> (f64, f64, f64) {
        let (e, n, u) = geo::enu(self.pos);
        let f = self.forward();
        let pitch = f.dot(u).clamp(-1.0, 1.0).asin();
        let roll = (-self.right().dot(u)).clamp(-1.0, 1.0).asin();
        let hdg = f.dot(e).atan2(f.dot(n));
        (pitch, roll, hdg)
    }

    /// Advances the rotor as it is drawn, once a frame `dt` (s) long.
    ///
    /// At 383 rpm a five-bladed rotor turns 38° in a sixtieth of a second,
    /// over half the 72° between its blades: drawn where they are, the blades
    /// would strobe between two sets of places. So they turn as they really do
    /// only while a frame moves them less than `SHOW_STEP` of their spacing,
    /// and no faster than that beyond it, which the eye follows as five blades
    /// going round the right way (as a film of a rotor does when its shutter
    /// nearly keeps step). Only the picture: the flight model, the strikes
    /// and the sound keep the true azimuth, and with the rotor slow the two
    /// are the same.
    ///
    /// The Fenestron's fan (or the tail rotor) turns eight times as fast
    /// again, and is shown the same way (`show_fan`, at most `SHOW_FAN` of its
    /// blades' spacing a frame), with its blur over it.
    pub fn rotor_show(&mut self, dt: f64) {
        const SHOW_STEP: f64 = 0.24;
        const SHOW_FAN: f64 = 0.36;
        if dt <= 0.0 {
            return;
        }
        let Some(rc) = self.spec.rotor else { return };
        let Some(h) = self.heli_mut() else { return };
        let spacing = std::f64::consts::TAU / rc.main.blades.max(1) as f64;
        let step = h.rotor.omega.max(0.0) * dt;
        let most = SHOW_STEP * spacing;
        if step <= most {
            // close the gap to the true azimuth (the blades are alike: the nearest
            // one will do, unless some are broken), no faster than `most`
            let whole = self.dmg.blades.iter().take(rc.main.blades).all(|b| *b > 0.99);
            let turn = if whole { spacing } else { std::f64::consts::TAU };
            let h = self.heli_mut().unwrap();
            let gap = (h.rotor.azimuth - h.show_az - step + turn * 0.5).rem_euclid(turn) - turn * 0.5;
            h.show_az += step + gap.clamp(-0.5 * step, most - step);
        } else {
            h.show_az += most;
        }
        let h = self.heli_mut().unwrap();
        h.show_az = h.show_az.rem_euclid(std::f64::consts::TAU);
        let fan = std::f64::consts::TAU / rc.anti.blades.max(1) as f64 * SHOW_FAN;
        h.show_fan = (h.show_fan + (step * rc.anti.gearing).min(fan)).rem_euclid(std::f64::consts::TAU);
    }

    /// Blade `k`'s flap and feathering (rad) where it is drawn (`rotor_show`).
    pub(super) fn blade_shown(&self, k: usize) -> (f64, f64) {
        let Some(h) = self.heli() else { return (0.0, 0.0) };
        let n = h.rotor.blades.len().max(1) as f64;
        let (sp, cp) = (h.show_az + std::f64::consts::TAU * k as f64 / n).sin_cos();
        let (r, p) = (&h.rotor, &h.pitches);
        (r.beta0 + r.beta1c * cp + r.beta1s * sp, p.theta0 + p.theta1c * cp + p.theta1s * sp)
    }

    /// What the shader needs to draw a main rotor piece (`DrawObj::rotor`,
    /// plane.wgsl `blade_bend` and `rotor_disc`), the frame `dt` (s) long:
    /// - a blade (`Role::Blade(k)`): its shaft axis and the way it moves,
    ///   both at rest (mesh frame), with its bending: the tip's flap (m: the
    ///   sag at rest, which the rotor's speed straightens, the bending when
    ///   it is overloaded, any lasting `Blade::warp`), its lag (m) and the
    ///   twist at its tip (rad);
    /// - the blur disc (`Role::RotorDisc`): the shaft axis and the tips'
    ///   sag; blade 0's azimuth as drawn (`rotor_show`), how far the blades
    ///   swept while the frame was exposed (rad: a shutter of 1/180 s), how
    ///   strong that streak is over the even haze of the whole turning disc
    ///   (it comes in as the rotor speeds up), and which are broken
    ///   (`Damage::blades`: base 3 per blade, 0 whole, 1 its outer half
    ///   gone, 2 gone); and the flapping (coning, the disc's tilts);
    /// - the tail fan's blur (`Role::TailRotor`): the fan's angle as drawn,
    ///   how far round its streaks reach, how strong they are, and how
    ///   unevenly its blades are spaced (`AntiTorque::uneven`).
    ///
    /// A blade's last row also carries the crease where it struck something
    /// (`Blade::kink`).
    pub fn rotor_draw(&self, role: crate::airframe::Role) -> [[f32; 4]; 3] {
        use crate::airframe::Role;
        let (Some(rc), Some(h)) = (self.spec.rotor, self.heli()) else { return [[0.0; 4]; 3] };
        let mr = &rc.main;
        let w = h.rotor.omega.max(0.0);
        // The sag at rest (`MainRotor::sag`),
        // straightened as the blades spin up (centrifugal stiffening).
        let wc = 0.25 * mr.omega();
        let sag = -mr.sag / (1.0 + (w / wc).powi(2));
        match role {
            Role::Blade(k) => {
                let Some(b) = h.rotor.blades.get(k as usize) else { return [[0.0; 4]; 3] };
                let (_, lead, up) = mr.blade_axes(k as usize);
                let sign = if b.flap >= 0.04 { 1.0 } else { -1.0 };
                let over = 0.20 * (b.bend - 0.6).clamp(0.0, 3.0) * sign * mr.radius / 5.4;
                let flap = sag + over + b.warp[0];
                let lag = b.lag * mr.radius * 0.6 + b.warp[1];
                [[up.x, up.y, up.z, flap as f32], [lead.x, lead.y, lead.z, lag as f32], [b.warp[2] as f32, b.kink[0] as f32, b.kink[1] as f32, b.kink[2] as f32]]
            }
            Role::RotorDisc => {
                let up = mr.shaft();
                let n = mr.blades.max(1);
                let sweep = w / 180.0;
                let streak = smooth(0.15, 0.6, w / mr.omega());
                let mut code = 0u32;
                for k in (0..n.min(8)).rev() {
                    let left = self.dmg.blades[k];
                    code = code * 3 + if left <= 0.08 { 2 } else if left < 0.75 { 1 } else { 0 };
                }
                let r = &h.rotor;
                [[up.x, up.y, up.z, sag as f32], [h.show_az as f32, sweep as f32, streak as f32, code as f32], [r.beta0 as f32, r.beta1c as f32, r.beta1s as f32, 0.0]]
            }
            Role::TailRotor => {
                let wf = w * rc.anti.gearing;
                let sweep = (wf / 180.0).min(0.9 * std::f64::consts::TAU / rc.anti.blades.max(1) as f64);
                let streak = smooth(0.15, 0.6, w / mr.omega());
                [[0.0; 4], [h.show_fan as f32, sweep as f32, streak as f32, 0.0], [0.0, 0.0, 0.0, rc.anti.uneven as f32]]
            }
            _ => [[0.0; 4]; 3],
        }
    }

    /// Bends blade piece vertices as plane.wgsl `blade_bend` draws them (the
    /// lasting bends, for the wreck, whose meshes the shader does not bend).
    pub fn bend_blade_mesh(&self, role: crate::airframe::Role, v: &mut [crate::render::PartVertex]) {
        use glam::{Quat, Vec3};
        let crate::airframe::Role::Blade(k) = role else { return };
        let (Some(rc), Some(h)) = (self.spec.rotor, self.heli()) else { return };
        let Some(b) = h.rotor.blades.get(k as usize) else { return };
        let (r, lead, up) = rc.main.blade_axes(k as usize);
        for q in v.iter_mut().filter(|q| q.mat[1] == crate::airframe::pat::BLADE) {
            let (s, c) = (q.uv[0], q.uv[1]);
            let d = b.kinked(s as f64, rc.main.radius).as_vec3();
            let flap = b.warp[0] as f32 * s * s + b.warp[2] as f32 * s * c;
            q.pos = (Vec3::from(q.pos) + up * (flap + d.x) + lead * (b.warp[1] as f32 * s * s + d.y) + r * d.z).into();
            if b.kink[0] > 0.0 && s as f64 > b.kink[0] {
                let turn = Quat::from_axis_angle(r.cross(up).normalize(), b.kink[1] as f32);
                q.nrm = (turn * Vec3::from(q.nrm)).into();
            }
        }
    }

    /// An aircraft drawn rather than flown (another player's, traffic, a
    /// replay): its rotor turns at `prop_rate` and stands at `prop`, the
    /// blades spaced round it, so the head, the blades and the disc's blur
    /// all agree. With `governed`, at the rotor's 100 % speed first (what
    /// another player's helicopter is shown doing: the network does not
    /// carry its rotor speed), advancing `prop` by `dt`.
    pub fn heli_follow_prop(&mut self, governed: bool, dt: f64) {
        let Some(rc) = self.spec.rotor else { return };
        if governed {
            self.prop_rate = rc.main.omega();
            self.prop = (self.prop + self.prop_rate * dt).rem_euclid(std::f64::consts::TAU * 1000.0);
        }
        let (rate, az) = (self.prop_rate, self.prop);
        let Some(h) = self.heli_mut() else { return };
        h.rotor.omega = rate;
        h.rotor.azimuth = az;
        let n = h.rotor.blades.len().max(1) as f64;
        for (k, b) in h.rotor.blades.iter_mut().enumerate() {
            b.azimuth = (az + std::f64::consts::TAU * k as f64 / n).rem_euclid(std::f64::consts::TAU);
        }
        self.rotor_show(dt);
    }

    /// `airframe::Input::Rotor(k)`'s value (see there).
    pub(super) fn heli_input(&self, k: u8) -> f32 {
        let Some(h) = self.heli() else { return 0.0 };
        let sw = |i: usize| h.engines.get(i).map_or(0.0, |e| match e.switch {
            Switch::Off => 0.0,
            Switch::Idle => 0.5,
            Switch::Flight => 1.0,
        });
        (match k {
            0 => self.throttle,
            1 => h.controls.x,
            2 => h.controls.z,
            3 => h.controls.y,
            4 => h.rotor.beta1c,
            5 => h.rotor.beta1s,
            6 => h.rotor.beta0,
            7 => h.rotor_brake as u8 as f64,
            8 => sw(0),
            9 => sw(1),
            10 => h.show_fan,
            15 => h.afcs.sas as u8 as f64,
            16 => h.engines.iter().any(|e| e.starter) as u8 as f64,
            17 => self.anti_ice as u8 as f64,
            // how far each cross tube's end is pushed up (m): left front,
            // right front, left aft, right aft, the lasting sag and the bend
            11..=14 => {
                let (side, aft) = (((k - 11) % 2) as usize, ((k - 11) / 2) as usize);
                self.dmg.skid[side] as f64 + h.skid_flex[side][aft]
            }
            _ => 0.0,
        }) as f32
    }

    /// The engine main switches: one up or down (OFF, IDLE, FLT), or all of them (`which` None).
    pub fn heli_switch(&mut self, which: Option<usize>, up: bool) {
        let master = self.sys.elec.master;
        let Some(h) = self.heli_mut() else { return };
        for (i, e) in h.engines.iter_mut().enumerate() {
            if which.is_none_or(|w| w == i) {
                e.switch = if up { e.switch.up() } else { e.switch.down() };
            }
        }
        if !up {
            h.auto = false;
        }
        let _ = master;
    }

    /// The rotor brake on or off (only with the rotor slow, or it wears: segment 4).
    pub fn toggle_rotor_brake(&mut self) -> Option<bool> {
        let rc = self.spec.rotor?;
        rc.rotor_brake?;
        let h = self.heli_mut()?;
        h.rotor_brake = !h.rotor_brake;
        Some(h.rotor_brake)
    }

    /// Air start: in level flight at `speed` (m/s), trimmed, engines governing.
    pub(crate) fn heli_air_start(&mut self, rc: &'static Rotorcraft, f: DVec3, u: DVec3, speed: f64) {
        let (_, _, h) = geo::pos_to_lla(self.pos);
        let mut hs = self.heli.take().unwrap_or_else(|| Box::new(HeliState::new(rc)));
        hs.rotor.omega = rc.main.omega();
        let amb = self.heli_ambient(h);
        for e in hs.engines.iter_mut() {
            (e.switch, e.phase, e.n2, e.ng) = (Switch::Flight, Phase::Flight, 1.0, 0.8);
            e.tot = engine::tot_at(&rc.power, e.ng, &amb);
        }
        self.heli = Some(hs);
        let t = self.heli_trim(speed, 0.0, density(h), sound_speed(h));
        let base = DQuat::from_mat3(&DMat3::from_cols(f.cross(u), u, -f));
        if let Some(t) = t {
            self.rot = base * DQuat::from_rotation_x(t.pitch) * DQuat::from_rotation_z(-t.roll);
            self.throttle = t.lever;
            if let Some(hs) = self.heli.as_deref_mut() {
                hs.trim = t.stick;
                hs.controls = t.stick;
                let per = t.power / rc.power.count as f64;
                for e in hs.engines.iter_mut() {
                    e.power = per;
                    e.ng = engine_ng(rc, per, &amb);
                    e.tot = engine::tot_at(&rc.power, e.ng, &amb);
                }
                hs.gov_i = t.power - rc.power.gov[2] * t.lever * rc.power.count as f64 * rc.power.p_100;
            }
            self.stick = t.stick;
        } else {
            self.rot = base;
            self.throttle = 0.5;
        }
        (self.running, self.ignition, self.mixture) = (true, true, 1.0);
        self.prop_rate = rc.main.omega();
        self.power = 0.6;
        self.charge = self.throttle;
        self.sys.elec.master = true;
        // (the H145's generators, prime pumps and outside lights on: aircraft::h145::cockpit::bits)
        self.switches = crate::aircraft::rotorcraft::bits::ALL;
        let _ = u;
    }

    /// On the ground: engines in flight, the rotor at 100 %, collective down, ready to lift.
    pub(super) fn heli_ground_start(&mut self, rc: &'static Rotorcraft) {
        let (_, _, h) = geo::pos_to_lla(self.pos);
        let amb = self.heli_ambient(h);
        let mut hs = Box::new(HeliState::new(rc));
        hs.rotor.omega = rc.main.omega();
        for e in hs.engines.iter_mut() {
            (e.switch, e.phase, e.n2) = (Switch::Flight, Phase::Flight, 1.0);
            e.ng = engine_ng(rc, 90_000.0, &amb);
            e.tot = engine::tot_at(&rc.power, e.ng, &amb);
        }
        hs.gov_i = rc.power.count as f64 * 90_000.0;
        self.heli = Some(hs);
        (self.throttle, self.charge, self.power) = (0.0, 0.0, 0.1);
        (self.running, self.ignition, self.mixture) = (true, true, 1.0);
        self.prop_rate = rc.main.omega();
        self.stick = DVec3::ZERO;
        self.sys.elec.master = true;
        self.switches = crate::aircraft::rotorcraft::bits::ALL;
    }

    /// Cold and dark: switches OFF, rotor still.
    pub(super) fn heli_cold(&mut self) {
        let amb_t = super::air_now();
        let rc_brake = self.spec.rotor.is_some_and(|rc| rc.rotor_brake.is_some());
        if let Some(h) = self.heli_mut() {
            for e in h.engines.iter_mut() {
                (e.switch, e.phase, e.ng, e.n2, e.power, e.tq, e.fuel_flow, e.starter) = (Switch::Off, Phase::Off, 0.0, 0.0, 0.0, 0.0, 0.0, false);
                e.tot = 15.0 + amb_t.1;
            }
            h.rotor.omega = 0.0;
            h.auto = false;
            h.gov_i = 0.0;
            // (every switch off, the rotor brake on: parked)
            h.rotor_brake = rc_brake;
        }
        if self.heli.is_some() {
            self.switches = 0;
        }
    }

    /// F4: the start a pilot would make (battery on, both switches to IDLE,
    /// then FLT once they idle).
    pub(super) fn heli_start(&mut self) {
        self.sys.elec.master = true;
        if self.heli.is_some() {
            self.switches |= crate::aircraft::rotorcraft::bits::START;
        }
        if let Some(h) = self.heli_mut() {
            // (the rotor brake off before the engines turn it)
            h.rotor_brake = false;
            for e in h.engines.iter_mut() {
                if e.switch == Switch::Off {
                    e.switch = Switch::Idle;
                }
            }
            h.auto = true;
        }
    }

    pub(super) fn heli_stop(&mut self) {
        if let Some(h) = self.heli_mut() {
            for e in h.engines.iter_mut() {
                e.switch = Switch::Off;
            }
            h.auto = false;
        }
    }

    /// Set up for flight at the present airspeed, descending at `descent` (m/s): re-trimmed.
    pub(super) fn heli_configure(&mut self, descent: f64) {
        let (_, _, h) = geo::pos_to_lla(self.pos);
        let v = self.airspeed().length();
        if let Some(t) = self.heli_trim(v, -descent, density(h), sound_speed(h)) {
            self.throttle = t.lever;
            if let Some(hs) = self.heli_mut() {
                hs.trim = t.stick;
                hs.afcs.sync();
            }
        }
    }

    /// The trim at true airspeed `speed` (m/s) and climb rate `climb` (m/s) where it is, at its mass and CG.
    pub fn heli_trim(&self, speed: f64, climb: f64, rho: f64, sound: f64) -> Option<trim::Trim> {
        let rc = self.spec.rotor?;
        let cg = DVec3::new(0.0, 0.0, (self.cg() - self.spec.cg[0]) * self.spec.mac);
        trim::solve(rc, &trim::Case { mass: self.mass(), cg, speed, climb, rho, sound, hub_agl: None, nr: 1.0 })
    }

    fn heli_ambient(&self, h: f64) -> engine::Ambient {
        let (_, dev) = super::air_now();
        let (t, _) = super::atmosphere(h);
        engine::Ambient { sigma: density(h) / super::RHO0, oat: t - 273.15, isa_dev: dev }
    }

    pub(super) fn step_rotor(&mut self, dt: f64, c: &Controls, world: &World, rc: &'static Rotorcraft) -> Option<Impact> {
        self.dmg_prev = self.dmg;
        self.dmg.vibe = 0.0;
        let mut hs = self.heli.take().unwrap_or_else(|| Box::new(HeliState::new(rc)));
        let imp = self.heli_inner(&mut hs, dt, c, world, rc);
        self.heli = Some(hs);
        imp
    }

    fn heli_inner(&mut self, hs: &mut HeliState, dt: f64, c: &Controls, world: &World, rc: &'static Rotorcraft) -> Option<Impact> {
        let spec = self.spec;
        let mr = &rc.main;
        let w0 = mr.omega();
        let s = mr.direction;

        // ---- the controls: the collective stays where it is put; the AFCS's fourth axis moves it
        // (by the keys it goes up at a pilot's pace, and only creeps once the
        // engines are at their take-off rating, where a pilot watching the first
        // limit indicator stops: held on, the rotor would droop and the tail with it)
        let lever0 = self.throttle;
        self.throttle = match c.throttle_set {
            Some(t) => t,
            None => {
                let top = &rc.power.aeo_top;
                let full = hs.engines.iter().any(|e| e.phase == Phase::Flight && (e.tq > 0.95 * top.tq || e.power >= 0.97 * e.limit));
                let rate = if c.throttle > 0.0 && full { LEVER_RATE * 0.08 } else if c.throttle > 0.0 { LEVER_RATE } else { LEVER_RATE * 1.5 };
                self.throttle + c.throttle * dt * rate
            }
        };
        self.throttle = (self.throttle + hs.afcs.coll_rate * dt).clamp(0.0, 1.0);
        // the cyclic and pedals: the pilot's hand off the trim; the trim release
        // (let go) leaves the trim where the hand was, and the stick's way back
        // to its centre afterwards moves nothing (a sprung joystick)
        let input = DVec3::new(c.pitch, c.yaw, c.roll) * HAND;
        if hs.ftr_prev && !c.trim_release {
            hs.trim = (hs.trim + hs.dev).clamp(DVec3::splat(-1.0), DVec3::splat(1.0));
            hs.hold = input;
            hs.dev = DVec3::ZERO;
            hs.afcs.sync();
        }
        hs.ftr_prev = c.trim_release;
        for k in 0..3 {
            let (i, h) = (input[k], &mut hs.hold[k]);
            if *h * i <= 0.0 {
                *h = 0.0;
            } else if i.abs() < h.abs() {
                *h = i;
            }
        }
        let dev = input - hs.hold;
        hs.dev += (dev - hs.dev) * (dt * 8.0).min(1.0);
        let (pitch, roll, hdg) = self.heli_attitude();
        let (lat, lon, h) = geo::pos_to_lla(self.pos);
        let upw = self.pos.normalize();
        let air_v = self.vel - self.wind;
        self.turbulence(dt, air_v.length(), upw);
        let air_v = air_v - self.gust;
        let inv = self.rot.inverse();
        let v_b = inv * air_v;
        let tas = v_b.length();
        let ias = super::cas_from(tas, h);
        let sense = afcs::Sense { pitch, roll, hdg, rates: self.omega, ias, tas, side: v_b.x, vs: self.vel.dot(upw), alt: h, on_ground: self.on_ground && hs.skid_load > 0.3 };
        let att = hs.afcs.sas && hs.afcs.att.is_some();
        let beep = if att { c.beep } else { [0.0; 2] };
        hs.afcs.step(&rc.afcs, &sense, hs.dev, c.trim_release, beep, dt);
        if !att {
            // without attitude hold the beep moves the trim itself
            hs.trim.x += c.beep[0] * rc.afcs.beep * dt;
            hs.trim.z += c.beep[1] * rc.afcs.beep * dt;
        }
        // The collective's torque taken by the pedals with it, while the feet are
        // off them (the AFCS's yaw axis: `Afcs::collective_yaw`)
        if hs.afcs.sas && rc.afcs.axes >= 3 && !sense.on_ground && hs.dev.y.abs() < 0.04 {
            let slow = 1.0 - smooth(20.0, 40.0, ias);
            hs.trim.y -= rc.afcs.collective_yaw * mr.direction * (0.4 + 0.6 * slow) * (self.throttle - lever0);
        }
        hs.trim = (hs.trim + hs.afcs.trim_rate * dt).clamp(DVec3::splat(-1.0), DVec3::splat(1.0));
        hs.controls = (hs.trim + hs.dev + hs.afcs.series + hs.afcs.bar).clamp(DVec3::splat(-1.0), DVec3::splat(1.0));
        self.stick = hs.controls;
        hs.pitches = pitches(rc, self.throttle, hs.controls);

        // ---- the air: the turbulence across the disc and at the tail, the ground under the hub
        let rho = density(h);
        let sound = sound_speed(h);
        let cg = DVec3::new(0.0, 0.0, (self.cg() - spec.cg[0]) * spec.mac);
        let world_at = |p: DVec3| self.pos + self.rot * (p - cg);
        let calm = self.gusts.calm() && self.wake.is_empty();
        let gust_at = |p: DVec3| if calm { DVec3::ZERO } else { inv * (self.gusts.at(world_at(p), upw) + crate::wake::induced(&self.wake, world_at(p)) - self.gust) };
        let (k_ax, a_ax, x_ax) = RotorState::axes(mr);
        let half = 0.5 * mr.radius;
        let gust_hub = gust_at(mr.hub);
        let grad = if calm { [DVec3::ZERO; 2] } else { [(gust_at(mr.hub + a_ax * half) - gust_at(mr.hub - a_ax * half)) / (2.0 * half), (gust_at(mr.hub + x_ax * half) - gust_at(mr.hub - x_ax * half)) / (2.0 * half)] };
        let gust_tail = gust_at(rc.anti.at);
        let hub_w = world_at(mr.hub);
        let hub_agl = {
            let (la, lo, hh) = geo::pos_to_lla(hub_w);
            world.ground(la, lo).map(|g| hh - g.h).filter(|z| *z < 4.0 * mr.radius)
        };
        let fan = if self.dmg.tail.is_some() { 0.0 } else { (self.dmg.tail_rotor as f64).clamp(0.0, 1.0) };
        let env = loads::Env { v: v_b, omega: self.omega, gust_hub, gust_tail, grad, g_body: inv * (-upw * 9.81), rho, sound, hub_agl, cg, fan, boom: !self.dmg.tail.is_some() };
        let mut ld = loads::air_loads(rc, &mut hs.rotor, &mut hs.tail, &hs.pitches, &env, dt);
        // what is broken: the rotor out of balance and out of track, the weight of what has gone
        self.heli_harm_loads(hs, rc, cg, env.g_body, &mut ld.force, &mut ld.moment);
        hs.stab_lift = ld.stab;
        hs.fin_lift = ld.fin;

        // ---- the engines and the drivetrain
        let omega = hs.rotor.omega;
        let nr = omega / w0;
        let amb = self.heli_ambient(h);
        let pp = &rc.power;
        let elec = self.sys.powered();
        // (a type started by hand: its main fuel switch, and the starter's trigger)
        let fuel_ok = self.fuel > 0.0 && (!pp.trigger || self.switches >> crate::aircraft::rotorcraft::bits::PUMP_1 & 1 != 0);
        let crank = !pp.trigger || c.starter || hs.auto;
        let dead = self.dmg.engine <= 0.0;
        if dead {
            for e in hs.engines.iter_mut() {
                e.failed = true;
            }
        }
        if hs.harm.seized || self.dmg.mast {
            // (a seized gearbox holds the power turbines; with the rotor gone they overspeed and trip)
            for e in hs.engines.iter_mut() {
                e.failed |= e.lit();
            }
        }
        if self.sys.fail.engine {
            if let Some(e) = hs.engines.first_mut() {
                e.failed = true;
            }
        }
        let flying: Vec<usize> = (0..hs.engines.len()).filter(|&i| hs.engines[i].phase == Phase::Flight).collect();
        let n_fly = flying.len();
        let p_rated = pp.count as f64 * pp.p_100;
        let err = hs.nr_ref - nr;
        let limited = flying.iter().all(|&i| hs.engines[i].power >= 0.98 * hs.engines[i].limit);
        let ff = pp.gov[2] * self.throttle * p_rated;
        if n_fly > 0 && pp.fadec {
            if !(limited && err > 0.0) {
                hs.gov_i += pp.gov[1] * err * p_rated * dt;
            }
            // (the integrator never asks for more than all of them can give, or wildly less)
            hs.gov_i = hs.gov_i.clamp(-0.5 * p_rated, 1.3 * p_rated);
        } else {
            hs.gov_i = 0.0;
        }
        let demand = if pp.fadec { (ff + pp.gov[0] * err * p_rated + hs.gov_i).max(0.0) } else { self.throttle * p_rated };
        let per = demand / n_fly.max(1) as f64;
        let oei = pp.count > 1 && n_fly == 1;
        let mut p_eng = 0.0;
        let mut ffl = 0.0;
        for e in hs.engines.iter_mut() {
            p_eng += e.step(pp, &rc.xmsn, dt, per, nr, hs.nr_ref, oei, fuel_ok, elec, crank, &amb);
            ffl += e.fuel_flow;
        }
        let w_eff = omega.max(0.08 * w0);
        let q_eng = p_eng / w_eff;
        let q_tail = hs.tail.power / w_eff;
        let q_loss = rc.xmsn.loss[0] * p_eng / w_eff + rc.xmsn.loss[1] / w0 * nr;
        let q_brake = match (hs.rotor_brake, rc.rotor_brake) {
            (true, Some(b)) => b * omega / (omega + 0.3),
            _ => 0.0,
        };
        // what is left of the rotor to turn (blades gone, the rotor head gone with the mast)
        let i_rot = (mr.inertia - hs.harm.inertia_lost).max(0.12 * mr.inertia);
        // a seized transmission stops it as hard as the gearbox holds, the fuselage taking the rest
        let q_seize = if hs.harm.seized { (i_rot * omega / dt).min(rc.structure.seize) } else { 0.0 };
        // (the blades dragging through the ground while it turns slowly)
        let q_grind = hs.harm.grind * 0.02 * mr.inertia * w0 * smooth(0.0, 0.05 * w0, omega) * (self.on_ground as u8 as f64);
        let q_shaft = q_eng - q_tail - q_loss - q_brake - q_seize - q_grind;
        hs.shaft_torque = q_shaft;
        hs.rotor.omega = (omega + (q_shaft + hs.rotor.torque) / i_rot * dt).clamp(0.0, 1.4 * w0);
        // the fuselage feels the shaft's torque the other way
        ld.moment -= k_ax * (s * q_shaft);
        if hs.auto && hs.engines.iter().all(|e| matches!(e.phase, Phase::Idle | Phase::Flight)) {
            for e in hs.engines.iter_mut() {
                e.switch = Switch::Flight;
            }
            hs.auto = false;
        }
        let mut flameouts = Vec::new();
        for (i, e) in hs.engines.iter().enumerate() {
            if hs.lit_prev[i] && !e.lit() && e.switch != Switch::Off {
                flameouts.push(i);
            }
            hs.lit_prev[i] = e.lit();
        }
        for i in flameouts {
            self.note(format!("ENGINE FLAMEOUT {}", i + 1));
        }
        self.fuel = (self.fuel - ffl * dt).max(0.0);
        self.fuel_flow = ffl;
        let lit = hs.engines.iter().any(|e| e.lit());
        self.running = lit;
        self.ignition = hs.engines.iter().any(|e| e.switch != Switch::Off);
        self.starter_on = hs.engines.iter().any(|e| e.starter);
        self.cranking = self.starter_on;
        self.n1 = hs.engines.iter().map(|e| e.ng).sum::<f64>() / hs.engines.len().max(1) as f64;
        self.power = p_eng / (pp.count as f64 * rc.xmsn.tq_100);
        let charging = hs.engines.iter().any(|e| matches!(e.phase, Phase::Idle | Phase::Flight));
        self.sys.update(dt, charging, self.cranking, true);
        if lit {
            self.engine_hours += dt / 3600.0;
        }

        // ---- the forces, the ground, the motion
        let mass = self.mass();
        let g = 9.81;
        let mut force_w = self.rot * ld.force - upw * (mass * g);
        let mut torque_b = ld.moment;
        match self.heli_ground(hs, rc, world, cg, mass, &mut force_w, &mut torque_b, c) {
            Ok(()) => {}
            Err((imp, cause)) => return self.impact(imp, cause),
        }
        let acc = force_w / mass;
        self.sf = inv * (acc + upw * g);
        self.g_load = self.sf.y / g;
        self.vel += acc * dt;
        self.pos += self.vel * dt;
        let inertia = spec.inertia;
        self.omega += (torque_b - self.omega.cross(inertia * self.omega)) / inertia * dt;
        self.omega = self.omega.clamp_length_max(4.0);
        self.rot = (self.rot * DQuat::from_scaled_axis(self.omega * dt)).normalize();
        self.alpha = (-v_b.y).atan2(-v_b.z.min(-0.1));
        self.stalled = false;
        self.prop_rate = hs.rotor.omega;
        self.prop = hs.rotor.azimuth;

        // ---- the limits and the warnings
        let nr = hs.rotor.omega / w0;
        let lim = &rc.limits;
        let powered = hs.engines.iter().any(|e| e.phase == Phase::Flight);
        let airborne = !self.on_ground;
        let nr_min = if powered { lim.nr_on[0] } else if mass > lim.nr_off_mass { lim.nr_off[1] } else { lim.nr_off[0] };
        let nr_max = if powered { lim.nr_on[1] } else { lim.nr_off[2] };
        let w = &mut hs.warn;
        w.low_nr = airborne && nr < nr_min;
        w.high_nr = nr > nr_max;
        hs.over.nr_high += (nr - nr_max).max(0.0) * dt;
        if w.low_nr {
            hs.over.nr_low += (nr_min - nr) * dt;
        }
        if nr > lim.nr_burst && !hs.over.nr_burst {
            hs.over.nr_burst = true;
            self.notes.push("ROTOR OVERSPEED".to_string());
        }
        hs.mast_moment = hs.rotor.hub_moment.length();
        // (a teetering hub: how near its flapping is to the stops)
        hs.mast_frac = match lim.flap {
            Some(stop) if nr > 0.3 => hs.rotor.beta1c.hypot(hs.rotor.beta1s) / stop,
            Some(_) => 0.0,
            None => hs.mast_moment / lim.mast,
        };
        w.mast = hs.mast_frac > 1.0;
        hs.over.mast += (hs.mast_frac - 1.0).max(0.0) * dt;
        for b in hs.rotor.blades.iter_mut() {
            b.bend = b.load / lim.blade_moment;
            b.over += (b.bend - 1.0).max(0.0) * dt;
        }
        let pa = super::pressure_alt(h);
        let n_ok = hs.engines.iter().filter(|e| e.phase == Phase::Flight).count();
        let vne = if n_ok == 0 { lim.vne_off } else if n_ok < hs.engines.len() { lim.vne_oei.min(lim.vne_at(pa)) } else { lim.vne_at(pa) };
        w.vne = ias > vne;
        hs.vne = vne;
        w.over_power = hs.engines.iter().any(|e| {
            let r = match e.rating {
                RatingMode::Aeo => &rc.power.aeo_top,
                RatingMode::Oei30s => &rc.power.oei_30s,
                RatingMode::Oei2min => &rc.power.oei_2min,
                RatingMode::OeiCont => &rc.power.oei_mcp,
            };
            e.phase == Phase::Flight && (e.tq > r.tq + 0.5 || e.ng * 100.0 > r.ng + 0.2 || e.tot > r.tot + 2.0)
        });
        hs.over.vne += (ias - vne).max(0.0) / vne * dt;
        w.vrs = hs.rotor.vrs > 0.35 && airborne;
        // (only a rotor at speed has a retreating blade to stall: stopped in a breeze it reads "stalled")
        w.rbs = hs.rotor.stall > 0.12 && nr > 0.5;
        w.tail = hs.tail.vrs > 0.35 && airborne;
        w.eng_out = (airborne || powered) && hs.engines.iter().any(|e| e.phase != Phase::Flight) && (n_ok > 0 || airborne);
        // the blades' strain and warp, a blade letting go, the mast, the engines
        self.heli_harm_after(hs, rc, dt, ias);
        let vip = hs.rotor.mu * hs.rotor.omega * mr.radius;
        hs.etl = smooth(5.0, 11.0, vip);
        // the shudder through translational lift, the ring state's buffet, the stall's, the rotor off speed
        let shudder = smooth(3.0, 7.0, vip) * (1.0 - smooth(9.0, 14.0, vip));
        // (the buffets are the turning blades' doing: a rotor stopped or barely
        // turning in a breeze reads "stalled" and its advance ratio runs off to
        // infinity, and neither shakes anything)
        let turning = smooth(0.15, 0.45, nr);
        let buffet = 0.8 * hs.rotor.vrs + 1.5 * hs.rotor.stall + 0.5 * hs.tail.vrs + 0.6 * smooth(0.30, 0.40, hs.rotor.mu);
        let vibe = 0.35 * shudder * smooth(0.3, 0.7, nr) + buffet * turning + (1.0 - nr).abs().min(0.5) * smooth(0.2, 0.5, nr);
        self.dmg.vibe += vibe as f32;
        self.dmg.vibe = self.dmg.vibe.min(4.0);
        let _ = (lat, lon);
        // a wreck on the ground ends the flight once it has come to rest
        if let Some(t) = hs.harm.wrecked.as_mut() {
            *t += dt;
            let still = self.vel.length() < 0.6 && self.omega.length() < 0.25 && hs.rotor.omega < 0.35 * w0;
            if (still && *t > 2.5) || *t > 14.0 {
                let (la, lo, _) = geo::pos_to_lla(self.pos);
                let gh = world.ground(la, lo).map_or(h, |g| g.h);
                let cause = if self.dmg.mast { "main rotor separated" } else if hs.harm.wrecked_side { "rolled over" } else { "rotor strike" };
                return self.impact(Impact { pos: self.pos, vel: self.vel, water: false, ground_h: gh, building: None }, cause);
            }
        }
        None
    }

    /// The skids (or wheels) on the ground: springs and dampers along the
    /// skids, friction along (low: it slides) and across them (high: it
    /// trips over a skid that catches, the start of a dynamic rollover);
    /// the blade tips, the anti-torque fan and the fuselage's underside
    /// touching. Too hard, over on its side, or the blades in the ground: a crash.
    #[allow(clippy::too_many_arguments)]
    fn heli_ground(&mut self, hs: &mut HeliState, rc: &'static Rotorcraft, world: &World, cg: DVec3, mass: f64, force_w: &mut DVec3, torque_b: &mut DVec3, c: &Controls) -> Result<(), (Impact, &'static str)> {
        let spec = self.spec;
        let (_, _, h) = geo::pos_to_lla(self.pos);
        let upw = self.pos.normalize();
        let was = self.on_ground;
        self.on_ground = false;
        hs.skid_load = 0.0;
        hs.skid_flex = [[0.0; 2]; 2];
        hs.harm.walled = false;
        // The ground further over the CG than it could have flown into it in a
        // step: terrain that has just loaded in finer than the guess it was
        // flying over (or was started on). It is put back over the ground,
        // at the height it stood or a little clear of it, and nothing is struck.
        if hs.harm.wrecked.is_none() {
            let (la, lo, _) = geo::pos_to_lla(self.pos);
            let deep = world.ground(la, lo).map_or(0.0, |g| g.h - h);
            if deep > 1.5 + 2.0 * self.vel.length() / 180.0 {
                let stand = spec.gear.iter().map(|l| -l.at.y + l.wheel_r).fold(0.0, f64::max);
                self.pos += upw * (deep + stand + if was { 0.0 } else { (0.6 * self.vel.length()).clamp(5.0, 25.0) });
                let vs = self.vel.dot(upw);
                self.vel -= upw * vs.min(0.0);
                return Ok(());
            }
        }
        // the blades against the ground, buildings, trees, water and the tail boom
        self.heli_strikes(hs, rc, world, cg, 1.0 / 180.0);
        let reach = 2.0 * rc.main.radius + 10.0;
        let near = {
            let (la, lo, _) = geo::pos_to_lla(self.pos);
            world.ground(la, lo).is_some_and(|g| h - g.h < reach)
        };
        // a building beside it or under it, as far out as the airframe reaches
        // (flown level into a wall, the nose is in it before the CG is over it)
        let near_bld = !near && {
            let span = spec.contacts.iter().map(|c| DVec3::from(c.0)).chain(spec.tail_pts.iter().map(|p| DVec3::from(*p))).map(|p| (p - cg).length()).fold(0.0, f64::max);
            let (e, nn, _) = geo::enu(self.pos);
            [DVec3::ZERO, e, -e, nn, -nn].iter().any(|d| {
                let (la, lo, _) = geo::pos_to_lla(self.pos + *d * span);
                world.building(la, lo).is_some_and(|b| h < b.top + reach && h > b.base - reach)
            })
        };
        if !near && !near_bld {
            return Ok(());
        }
        // How deep a point is in what is under it (m; < 0: clear), whether that
        // is water, the height of its surface, and the building, if it is one:
        // a roof (or a bridge's deck) is stood on as the ground is, and a point
        // more than `WALL` under it is inside the walls (`heli_wall`).
        let height = |p: DVec3| {
            let (la, lo, ph) = geo::pos_to_lla(p);
            let g = world.ground(la, lo)?;
            if let Some(b) = world.building(la, lo) {
                if b.top > g.h && ph < b.top && ph > b.base - if b.bridge { 0.0 } else { 3.0 } {
                    return Some((b.top - ph, false, b.top, Some((b.tile, b.idx))));
                }
            }
            Some((g.h - ph, g.water, g.h, None))
        };
        let world_at = |p: DVec3| self.pos + self.rot * (p - cg);
        let up_b = self.rot.inverse() * upw;
        // the fan, the lowest thing aft: into the ground or the water, it is destroyed
        let fan_low = rc.anti.at - DVec3::Y * rc.anti.radius * 1.15;
        if let Some((pen, water, _, bld)) = height(world_at(fan_low)) {
            let pv = self.vel + self.rot * self.omega.cross(fan_low - cg);
            if pen > 0.0 && (pv.dot(upw) < -2.5 || water || pv.length() > 6.0 || (bld.is_some() && pen > WALL)) {
                self.lose_fan(hs, rc, if water { "WATER" } else if bld.is_some() { "BUILDING" } else { "GROUND STRIKE" });
            }
        }
        let boom_from = rc.structure.boom.iter().find(|b| b.2 < 0.3).map_or(f64::INFINITY, |b| b.0);
        // The skids: points along each tube's flat run, between its front and
        // rear legs, and up its toe, each a share of the cross tubes' spring.
        // What touches is the tube's underside (the leg's `at` is its centre).
        // A skid sagged by a hard landing sits higher on the cabin, swung up
        // and out about the cross tubes' roots; a torn-off skid has none.
        let legs = spec.gear;
        // (point, spring, damper, leg, side: 0 left, 1 right, -1 not a skid)
        let mut pts: Vec<(DVec3, f64, f64, usize, i8)> = Vec::with_capacity(20);
        let mut skid_ends = [None; 2];
        if let (Some(sk), true) = (&rc.skids, legs.len() >= 4) {
            for (si, side) in [(0usize, -1.0f64), (1, 1.0)] {
                let mine: Vec<usize> = (0..legs.len()).filter(|&i| legs[i].at.x * side > 0.0).collect();
                let (Some(&front), Some(&rear)) = (mine.iter().min_by(|a, b| legs[**a].at.z.total_cmp(&legs[**b].at.z)), mine.iter().max_by(|a, b| legs[**a].at.z.total_cmp(&legs[**b].at.z))) else { continue };
                skid_ends[si] = Some((front, rear));
                if !(self.dmg.gear[front] && self.dmg.gear[rear]) {
                    continue;
                }
                let sag = self.dmg.skid[si] as f64;
                let swing = |p: DVec3| -> DVec3 {
                    // (turned about the root, in the side's own sense, by what lifts it `sag`)
                    let (u, v) = (p.x.abs() - sk.root[0], p.y - sk.root[1]);
                    let a = sag / u.max(0.1);
                    let (s, c) = a.sin_cos();
                    DVec3::new(side * (sk.root[0] + u * c - v * s), sk.root[1] + u * s + v * c, p.z)
                };
                let (k, cc) = (legs[front].k + legs[rear].k, legs[front].c + legs[rear].c);
                const FLAT: usize = 7;
                for n in 0..FLAT {
                    let t = n as f64 / (FLAT - 1) as f64;
                    let leg = if t < 0.5 { front } else { rear };
                    pts.push((swing(legs[front].at.lerp(legs[rear].at, t)), k / FLAT as f64, cc / FLAT as f64, leg, si as i8));
                }
                let [z0, r, sweep] = sk.toe;
                let base = legs[front].at;
                for n in 1..=3 {
                    let a = sweep * n as f64 / 3.0;
                    let p = DVec3::new(base.x, base.y + r * (1.0 - a.cos()), z0 - r * a.sin());
                    pts.push((swing(p), k / FLAT as f64, cc / FLAT as f64, front, si as i8));
                }
            }
        } else {
            for (i, l) in legs.iter().enumerate() {
                if self.dmg.gear[i] {
                    pts.push((l.at, l.k, l.c, i, -1));
                }
            }
        }
        let mut sink = [0.0f64; 2];
        // how fast each side's skid is pushed outboard across the ground where
        // it bears (its leading edge digs in), and the weight on it
        let mut across = [0.0f64; 2];
        let mut side_nf = [0.0f64; 2];
        // each skid point's station and how deep its underside is (m; < 0: clear)
        let mut depth: [Vec<(f64, f64)>; 2] = [Vec::new(), Vec::new()];
        let fwd_w = self.rot * DVec3::NEG_Z;
        self.compress = [0.0; crate::aircraft::MAX_GEAR];
        let mut nf_sum = 0.0;
        for (at, k, cc, leg, side) in pts {
            let r = at - cg;
            let p = self.pos + self.rot * r - upw * legs[leg].wheel_r;
            let Some((pen, water, gh, bld)) = height(p) else { continue };
            if let Some(b) = bld.filter(|_| pen > WALL) {
                self.heli_wall(hs, rc, r, at.z, boom_from, p, b)?;
                continue;
            }
            if side >= 0 {
                depth[side as usize].push((at.z, pen));
            }
            if pen <= 0.0 {
                continue;
            }
            let pv = self.vel + self.rot * self.omega.cross(r);
            let vn = pv.dot(upw);
            if water {
                return Err((Impact { pos: p, vel: self.vel, water, ground_h: gh, building: None }, "water"));
            }
            if !was {
                hs.over.touchdown = hs.over.touchdown.max(-vn);
            }
            let si = (at.x > 0.0) as usize;
            sink[si] = sink[si].max(-vn);
            self.on_ground = true;
            if leg < self.compress.len() {
                self.compress[leg] = self.compress[leg].max(pen.min(0.2));
            }
            // (pushed no harder than the cross tubes' full travel: deeper in than
            // that it is the ground that moved, or a wreck, not a spring to ride)
            let nf = (pen.min(0.2) * k - vn * cc).max(0.0);
            nf_sum += nf;
            let tang = pv - upw * vn;
            let along = (fwd_w - upw * fwd_w.dot(upw)).normalize_or_zero();
            let across_w = upw.cross(along);
            let (vl, vc) = (tang.dot(along), tang.dot(across_w));
            if side >= 0 && nf > 0.0 {
                // (`across_w` points left: moving left, the left skid leads)
                let s = side as usize;
                side_nf[s] += nf;
                across[s] = across[s].max(if s == 0 { vc } else { -vc });
            }
            let mu = if let Some(sk) = &rc.skids { sk.mu } else { [0.02 + 0.6 * (c.brake || self.parking_brake) as u8 as f64, 0.8] };
            let speed = tang.length().max(0.08);
            let f = upw * nf - (along * (mu[0] * vl) + across_w * (mu[1] * vc)) * (nf / speed);
            *force_w += f;
            *torque_b += r.cross(self.rot.inverse() * f);
        }
        hs.skid_load = (nf_sum / (mass * 9.81)).min(1.5);
        // How far each cross tube's end is pushed up: the skid is a stiff
        // tube, so it lies along the lowest line over all its points' depths
        // (it rests on the highest of the ground under it, front and aft).
        if let Some(sk) = &rc.skids {
            for s in 0..2 {
                hs.skid_flex[s] = damage::support(&depth[s], sk.cross_z).map(|d| d.clamp(0.0, 0.25));
            }
        }
        // A skid torn off: down too hard, or dug in moving sideways with the
        // weight on it, or a collapsed one taking another blow.
        let mut torn = [false; 2];
        if let Some(sk) = &rc.skids {
            for s in 0..2 {
                let Some((front, rear)) = skid_ends[s] else { continue };
                if !(self.dmg.gear[front] && self.dmg.gear[rear]) {
                    continue;
                }
                let why = if sink[s] >= sk.tear[0] || (self.dmg.skid[s] >= crate::damage::SKID_COLLAPSED && sink[s] > rc.structure.sink[0] && !was) {
                    Some("HARD LANDING")
                } else if across[s] >= sk.tear[1] && side_nf[s] > 0.25 * mass * 9.81 {
                    Some("DUG IN SIDEWAYS")
                } else {
                    None
                };
                if let Some(why) = why {
                    let at = self.pos + self.rot * ((legs[front].at + legs[rear].at) * 0.5 - cg);
                    self.tear_skid(hs, s, front, rear, at, why);
                    // (digging in, it took most of the slide out before it let go)
                    if why == "DUG IN SIDEWAYS" {
                        let left = self.rot * DVec3::NEG_X;
                        let side = left - upw * left.dot(upw);
                        self.vel -= side * (0.6 * self.vel.dot(side));
                    }
                    torn[s] = true;
                }
            }
        }
        // past the limit drop the skids yield, and soak up some of the sink
        for (side, vn) in sink.into_iter().enumerate() {
            if !torn[side] && vn > rc.structure.sink[0] && (!was || vn > rc.structure.sink[1]) {
                let took = self.skid_sink(rc, side, vn);
                let v_dn = -self.vel.dot(upw);
                if v_dn > 0.0 {
                    self.vel += upw * (v_dn * took * 0.5);
                }
            }
        }
        // the belly and the tail boom
        for (at, _) in spec.contacts.iter() {
            let r = DVec3::from(*at) - cg;
            let p = self.pos + self.rot * r;
            let Some((pen, water, gh, bld)) = height(p) else { continue };
            if pen <= 0.0 {
                continue;
            }
            if let Some(b) = bld.filter(|_| pen > WALL) {
                self.heli_wall(hs, rc, r, at[2] as f64, boom_from, p, b)?;
                continue;
            }
            let pv = self.vel + self.rot * self.omega.cross(r);
            let vn = pv.dot(upw);
            if water && vn < -3.0 {
                return Err((Impact { pos: p, vel: self.vel, water, ground_h: gh, building: None }, "water"));
            }
            // (square onto the slope: flown level into a hillside it is the hill it hits)
            let into = if water || bld.is_some() || pv.length() < rc.structure.hull_sink { vn } else {
                let (la, lo, _) = geo::pos_to_lla(p);
                vn.min(pv.dot(world.ground_normal(la, lo)))
            };
            if into < -rc.structure.hull_sink {
                // the tail boom takes it: it breaks off; the cabin: a crash
                if at[2] as f64 > boom_from {
                    let z = at[2];
                    self.lose_boom(hs, rc, z as f64, "TAIL STRIKE");
                    continue;
                }
                return Err((Impact { pos: p, vel: self.vel, water, ground_h: gh, building: None }, "fuselage strike"));
            }
            if vn < -1.5 && self.dmg.hull < 1.0 {
                self.dmg.hull = (self.dmg.hull + ((-vn - 1.5) / rc.structure.hull_sink) as f32 * 0.5).min(1.0);
            }
            self.on_ground = true;
            let nf = (pen.min(0.35) * spec.hull.k - vn * spec.hull.c).max(0.0);
            let tang = pv - upw * vn;
            let f = upw * nf - tang.normalize_or_zero() * (0.5 * nf).min(tang.length() * spec.hull.c);
            *force_w += f;
            *torque_b += r.cross(self.rot.inverse() * f);
        }
        // the tail boom and the fin against a building's walls (a boom already
        // broken off has nothing aft of its break left to strike)
        for at in spec.tail_pts.iter() {
            let at = DVec3::from(*at);
            if self.dmg.tail.is_some() && at.z > boom_from {
                continue;
            }
            let r = at - cg;
            let p = self.pos + self.rot * r;
            if let Some((pen, _, _, Some(b))) = height(p) {
                if pen > WALL {
                    self.heli_wall(hs, rc, r, at.z, boom_from, p, b)?;
                }
            }
        }
        // over on its side, or no rotor left to fly on: a wreck (it plays out, then ends)
        if self.on_ground && hs.harm.wrecked.is_none() {
            let gone: f64 = self.dmg.blades.iter().take(rc.main.blades).map(|b| 1.0 - *b as f64).sum();
            let side = up_b.y < 0.5;
            if side || self.dmg.mast || self.dmg.tail.is_some() || gone > 0.5 {
                hs.harm.wrecked = Some(0.0);
                hs.harm.wrecked_side = side;
                if side {
                    self.note("ROLLED OVER");
                }
            }
        } else if self.on_ground && up_b.y < 0.5 {
            hs.harm.wrecked_side = true;
        }
        if self.on_ground && hs.skid_load > 0.6 && self.vel.length() < 0.3 {
            // resting: the skids' friction holds it (a little damping in place of stiction)
            self.omega *= 1.0 - 3.0 / 180.0;
        }
        Ok(())
    }

    /// A point of the airframe (`r` from the CG, at body station `z`) inside a
    /// building's walls, more than `WALL` under its roof: flown into the side
    /// of it. The tail boom breaks off there; the cabin, at more than
    /// `WALL_CRASH`, is crushed against it (the crash, the building with it);
    /// slower, drifting into it, it is dented and shoved back off the wall.
    #[allow(clippy::too_many_arguments)]
    fn heli_wall(&mut self, hs: &mut HeliState, rc: &'static Rotorcraft, r: DVec3, z: f64, boom_from: f64, p: DVec3, b: (geo::TileId, usize)) -> Result<(), (Impact, &'static str)> {
        let upw = self.pos.normalize();
        let pv = self.vel + self.rot * self.omega.cross(r);
        let sp = pv.length();
        if z > boom_from {
            if !self.dmg.tail.is_some() && sp > 3.0 {
                self.lose_boom(hs, rc, z, "BUILDING");
                self.vel *= 0.9;
                return Ok(());
            }
            if self.dmg.tail.is_some() {
                return Ok(());
            }
        } else if sp > WALL_CRASH {
            let (_, _, ph) = geo::pos_to_lla(p);
            return Err((Impact { pos: p, vel: self.vel, water: false, ground_h: ph, building: Some(b) }, "building"));
        }
        // (once a step, whichever point found the wall first)
        if hs.harm.walled {
            return Ok(());
        }
        hs.harm.walled = true;
        self.dmg.hull = (self.dmg.hull + sp as f32 * 0.03).min(1.0);
        self.dmg.vibe += 2.0;
        let flat = pv - upw * pv.dot(upw);
        let back = flat.normalize_or_zero();
        self.pos -= back * 0.25;
        self.vel -= flat * 1.15;
        self.omega *= 0.4;
        Ok(())
    }
}

/// How far under a building's roof a point is inside its walls (m), not on it.
const WALL: f64 = 1.0;
/// The speed into a wall (m/s) the cabin is crushed at; slower, it bounces off.
const WALL_CRASH: f64 = 6.0;

/// The gas generator speed that gives `p` (W) from one engine (for air starts).
fn engine_ng(rc: &Rotorcraft, p: f64, amb: &engine::Ambient) -> f64 {
    let pp = &rc.power;
    let (mut lo, mut hi) = (0.3, 1.1);
    for _ in 0..40 {
        let m = 0.5 * (lo + hi);
        if engine::power_at(pp, m, amb) < p { lo = m } else { hi = m }
    }
    (0.5 * (lo + hi)).max(pp.ng_idle)
}
