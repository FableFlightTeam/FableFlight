//! The automatic flight control system, a part of the H145's 4-axis AFCS
//! at a game's fidelity:
//!
//! - SAS: rate damping in pitch, roll and yaw through series actuators of
//!   limited authority (`Afcs::authority`), always on while the system is
//!   engaged and the aircraft is light on its skids;
//! - attitude hold (the Helionix ATT mode): the pitch and roll held when the
//!   pilot lets go of the cyclic, re-captured each time the pilot flies
//!   through it or uses the trim release (within 10° nose down, 11° up and
//!   30° of bank: a game's simplification, the real one goes back to the
//!   attitude it was trimmed to); beep trim moves the held attitude;
//! - heading hold at low speed with the pedals free (the turn stopped first),
//!   the collective's torque fed forward to the pedals (`heli_inner`), turn coordination
//!   (sideslip toward zero) above about 40 kt;
//! - the trim actuators follow the series actuators (auto-trim), so a held
//!   attitude does not run the series actuators out of travel;
//! - the upper modes, set by the game's autopilot (`game/ap.rs`): HDG (bank
//!   toward the heading, 20° at most), IAS (pitch for the speed), ALT and VS
//!   through the collective (the fourth axis).
//!
//! A helicopter without an autopilot (the UH-1H) uses the same parts in two
//! other ways:
//!
//! - its stabiliser bar (`Afcs::bar`): a gyroscopic bar over the rotor
//!   mixed into the cyclic's linkage, which resists pitch and roll rates and
//!   forgets a steady one over some three seconds. It is always at work.
//! - the "steady hand": the weak attitude and heading hold that stands in for
//!   the small corrections a pilot makes without thinking, which a game's
//!   keys and sticks cannot. It is an aid, not a system of the real
//!   aircraft, and the SAS key turns it off. The game's autopilot flies it
//!   through the same upper modes, as it flies every type.
//!
//! Not modelled (documented for later segments): the hover and
//! ground-speed modes (GTC, GTC.H, hover hold), NAV and approach coupling
//! (NAV/APR fly the heading bug for now), go-around, CRHT (radio height),
//! the dual-duplex redundancy and its failure modes, the envelope
//! protections, and the stick force feel.

use crate::aircraft::rotorcraft::Afcs;
use glam::DVec3;

/// What the upper modes ask for (None: that mode is off).
#[derive(Clone, Copy, Debug, Default)]
pub struct Upper {
    /// heading or track to fly (rad, true)
    pub hdg: Option<f64>,
    /// altitude to hold (m) or vertical speed (m/s)
    pub alt: Option<f64>,
    pub vs: Option<f64>,
    /// indicated airspeed to hold (m/s)
    pub ias: Option<f64>,
}

/// What the AFCS senses.
#[derive(Clone, Copy, Debug)]
pub struct Sense {
    /// pitch (+ up), roll (+ right), heading (rad)
    pub pitch: f64,
    pub roll: f64,
    pub hdg: f64,
    /// body rates (rad/s, the body frame's)
    pub rates: DVec3,
    /// indicated airspeed (m/s), true airspeed (m/s), sideways airspeed (+ the air from the right, m/s)
    pub ias: f64,
    pub tas: f64,
    pub side: f64,
    /// vertical speed (m/s) and altitude (m)
    pub vs: f64,
    pub alt: f64,
    pub on_ground: bool,
}

#[derive(Clone, Debug)]
pub struct AfcsState {
    /// the SAS and attitude hold engaged
    pub sas: bool,
    /// the attitude held (pitch, roll; rad), the heading held (rad)
    pub att: Option<[f64; 2]>,
    pub hdg: Option<f64>,
    pub upper: Upper,
    /// what the series actuators add (stick units: pitch + aft, yaw + right, roll + right)
    pub series: DVec3,
    /// how fast it moves the collective (lever per second) and the trim (stick units per second)
    pub coll_rate: f64,
    pub trim_rate: DVec3,
    /// what a stabiliser bar adds (stick units), and the steady rates it has forgotten
    pub bar: DVec3,
    bar_lag: [f64; 2],
    i_ias: f64,
}

impl Default for AfcsState {
    fn default() -> Self {
        AfcsState { sas: true, att: None, hdg: None, upper: Upper::default(), series: DVec3::ZERO, coll_rate: 0.0, trim_rate: DVec3::ZERO, bar: DVec3::ZERO, bar_lag: [0.0; 2], i_ias: 0.0 }
    }
}

fn wrap(a: f64) -> f64 {
    (a + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI
}

impl AfcsState {
    /// Forget what it holds: it captures afresh (trim release, a new flight).
    pub fn sync(&mut self) {
        self.att = None;
        self.hdg = None;
        self.i_ias = 0.0;
    }

    /// One step. `dev` is how far the pilot holds the controls from their
    /// trim (stick units, as `series`); `ftr` the trim release held; `beep`
    /// the beep trim this step (pitch, roll: stick units per second).
    pub fn step(&mut self, g: &Afcs, s: &Sense, dev: DVec3, ftr: bool, beep: [f64; 2], dt: f64) {
        self.trim_rate = DVec3::ZERO;
        self.coll_rate = 0.0;
        // The stabiliser bar: mechanical, so there whatever is switched off. It
        // resists a rate at once and follows it round over its lag.
        if let Some([kp, kr, lag]) = g.bar {
            let w = [s.rates.x, -s.rates.z];
            for k in 0..2 {
                self.bar_lag[k] += (w[k] - self.bar_lag[k]) * (dt / lag).min(1.0);
            }
            let on = if s.on_ground { 0.0 } else { 1.0 };
            self.bar = DVec3::new(-kp * (w[0] - self.bar_lag[0]), 0.0, -kr * (w[1] - self.bar_lag[1])).clamp(DVec3::splat(-0.3), DVec3::splat(0.3)) * on;
        }
        if !self.sas || g.axes == 0 || s.on_ground {
            self.series *= (1.0 - 4.0 * dt).max(0.0);
            self.sync();
            return;
        }
        let hands = |d: f64| d.abs() > 0.04 || ftr;
        // ---- the upper modes set what attitude to hold
        let mut want = self.att.unwrap_or([s.pitch, s.roll]);
        if let Some(h) = self.upper.hdg {
            want[1] = (wrap(h - s.hdg) * 1.2).clamp(-0.35, 0.35);
        }
        if let Some(v) = self.upper.ias {
            // slow: nose down; the integrator finds the attitude that holds it
            let e = v - s.ias;
            self.i_ias = (self.i_ias - 0.004 * e * dt).clamp(-0.3, 0.3);
            want[0] = (self.i_ias - 0.012 * e).clamp(-0.3, 0.25);
        }
        // ---- pitch and roll: fly-through, capture when let go, beep moves the hold
        let mut att = [want[0], want[1]];
        for (k, d) in [dev.x, dev.z].into_iter().enumerate() {
            let now = if k == 0 { s.pitch } else { s.roll };
            if hands(d) {
                // (what is held when the pilot lets go: where it is, but no steeper
                // than one would leave it, and near enough level, level)
                att[k] = match k {
                    0 => now.clamp(-0.17, 0.20),
                    _ if now.abs() < 0.07 && s.ias > 15.0 => 0.0,
                    _ => now.clamp(-0.52, 0.52),
                };
            }
        }
        // (with the heading mode the roll is its; the pilot's stick overrides it while held)
        if self.upper.hdg.is_some() && !hands(dev.z) {
            att[1] = want[1];
        }
        att[0] += beep[0] * 0.12 * dt;
        att[1] += beep[1] * 0.12 * dt;
        att[1] = att[1].clamp(-0.6, 0.6);
        att[0] = att[0].clamp(-0.4, 0.35);
        self.att = Some(att);
        let q = s.rates.x;
        let p = -s.rates.z;
        let r = -s.rates.y;
        let mut out = DVec3::ZERO;
        out.x = -g.rate[0] * q - g.attitude[0] * (s.pitch - att[0]) * (!hands(dev.x)) as u8 as f64;
        out.z = -g.rate[1] * p - g.attitude[1] * wrap(s.roll - att[1]) * (!hands(dev.z)) as u8 as f64;
        // ---- yaw: damping; heading hold slow with the pedals free; coordination fast
        out.y = -g.rate[2] * r;
        if g.axes >= 3 {
            let fast = s.ias > 20.0;
            if fast || hands(dev.y) {
                self.hdg = None;
            } else if self.hdg.is_none() && r.abs() > 0.06 {
                // (still turning as the feet come off: stopped first, then held where it stops)
            } else {
                let h = *self.hdg.get_or_insert(s.hdg);
                out.y -= g.attitude[2] * wrap(s.hdg - h);
            }
            if fast {
                out.y += 1.5 * (s.side / s.tas.max(10.0));
            }
        }
        let a = g.authority;
        self.series = out.clamp(DVec3::splat(-a), DVec3::splat(a));
        // the trim actuators wash the series actuators out
        // (not while the pilot holds a control off its trim: the trim stays put under the hand)
        let free = |d: f64| (!hands(d)) as u8 as f64;
        self.trim_rate = DVec3::new(self.series.x * free(dev.x), self.series.y * free(dev.y), self.series.z * free(dev.z)) * g.wash;
        // ---- the collective: altitude and vertical speed
        if g.axes >= 4 {
            let vs_want = match (self.upper.alt, self.upper.vs) {
                (Some(h), _) => Some((0.2 * (h - s.alt)).clamp(-4.0, 4.0)),
                (None, Some(v)) => Some(v),
                _ => None,
            };
            if let Some(v) = vs_want {
                self.coll_rate = (0.035 * (v - s.vs)).clamp(-0.15, 0.15);
            }
        }
    }
}
