//! A helicopter's engines: free-turbine turboshafts under a FADEC (or a
//! governed piston engine), driving the rotor through freewheels.
//!
//! Each engine's main switch has three positions, as the H145's: OFF, IDLE
//! and FLT. From OFF to IDLE the FADEC starts it: the starter cranks the gas
//! generator (Ng), the fuel lights at `start[1]` with the turbine outlet
//! temperature (TOT) jumping to its light-off peak, the starter drops out at
//! `start[2]` and the engine settles at ground idle. At FLT the FADEC governs
//! the power turbine, and with it the rotor, at 100 %: a proportional and
//! integral governor on the rotor speed with the collective's position as
//! anticipation, shared by the engines in FLT (torque matched), each held
//! to its rating's limits (torque, Ng, TOT): all engines operating, the
//! take-off rating; one engine inoperative, the 30 s rating for 30 s, then
//! the 2 min rating to 2.5 min, then the continuous one. The gas generator
//! answers with a lag (`tau_up`, `tau_down`), so the rotor droops when the
//! collective is raised quickly and overshoots when it is dropped. The
//! freewheel lets go when the rotor turns faster than the engine drives it
//! (an autorotation): the needles split.
//!
//! Power against Ng: P = p_100 ((Ng - ng_0) / (1 - ng_0))^ng_exp, falling
//! with the air as σ^lapse and with heat; TOT rises with Ng and the outside
//! temperature. The first limit indicator (FLI) shows how near the nearest
//! limit (torque, Ng or TOT) is on one scale: 10 is the take-off rating.
//!
//! A piston engine (`EngineKind::Piston`) has no FADEC start: IDLE is
//! running at idle, FLT governed (the R22/R44's correlator and governor);
//! its Ng is the crankshaft's speed and its TOT the cylinder head's.

use super::rotor::smooth;
use crate::aircraft::rotorcraft::{Powerplant, Rating, Transmission};

/// The engine main switch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Switch {
    Off,
    Idle,
    Flight,
}

impl Switch {
    pub fn up(self) -> Self {
        match self {
            Switch::Off => Switch::Idle,
            _ => Switch::Flight,
        }
    }
    pub fn down(self) -> Self {
        match self {
            Switch::Flight => Switch::Idle,
            _ => Switch::Off,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Switch::Off => "OFF",
            Switch::Idle => "IDLE",
            Switch::Flight => "FLT",
        }
    }
}

/// Where an engine is in its life.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// still, or running down after being shut off
    Off,
    /// the starter turning the gas generator, no fuel yet
    Cranking,
    /// lit, accelerating to idle (the starter helping until it drops out)
    Starting,
    /// at ground idle
    Idle,
    /// governing the rotor
    Flight,
}

/// Which limit is nearest (the FLI's needle).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Limiter {
    Torque,
    Ng,
    Tot,
}

/// Which rating the FADEC holds the engine to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RatingMode {
    Aeo,
    Oei30s,
    Oei2min,
    OeiCont,
}

#[derive(Clone, Debug)]
pub struct EngineState {
    pub switch: Switch,
    pub phase: Phase,
    /// gas generator speed and power turbine speed (fractions of 100 %)
    pub ng: f64,
    pub n2: f64,
    /// turbine outlet temperature (deg C)
    pub tot: f64,
    /// the power it gives the gearbox (W), its torque (percent of `tq_100`)
    pub power: f64,
    pub tq: f64,
    pub fuel_flow: f64,
    /// the first limit indicator (10 = take-off rating) and what sets it
    pub fli: f64,
    pub limiter: Limiter,
    /// the rating it is held to and what that allows (W)
    pub rating: RatingMode,
    pub limit: f64,
    /// failed: it will not run (fuel gone, damage, a failure set)
    pub failed: bool,
    /// the starter is engaged
    pub starter: bool,
    /// seconds spent above the OEI continuous rating (the 30 s and 2 min ratings' clock)
    pub oei_time: f64,
    /// accumulated exceedances (s, weighted by how far): torque, Ng, TOT
    pub over: [f64; 3],
    /// how sound it is (1; less after debris through it or running too hot:
    /// less power, a hotter turbine; 0 dead), and whether it is on fire
    /// (`heli/damage.rs`)
    pub health: f64,
    pub fire: bool,
}

impl EngineState {
    pub fn new() -> Self {
        EngineState {
            switch: Switch::Off,
            phase: Phase::Off,
            ng: 0.0,
            n2: 0.0,
            tot: 15.0,
            power: 0.0,
            tq: 0.0,
            fuel_flow: 0.0,
            fli: 0.0,
            limiter: Limiter::Ng,
            rating: RatingMode::Aeo,
            limit: 0.0,
            failed: false,
            starter: false,
            oei_time: 0.0,
            over: [0.0; 3],
            health: 1.0,
            fire: false,
        }
    }

    /// Burning fuel.
    pub fn lit(&self) -> bool {
        matches!(self.phase, Phase::Starting | Phase::Idle | Phase::Flight)
    }
}

impl Default for EngineState {
    fn default() -> Self {
        Self::new()
    }
}

/// The air the engines breathe.
#[derive(Clone, Copy, Debug)]
pub struct Ambient {
    /// density ratio, outside temperature (deg C) and its deviation from ISA
    pub sigma: f64,
    pub oat: f64,
    pub isa_dev: f64,
}

/// One engine's power at gas generator speed `ng` (fraction), in this air.
/// Below `ng_0` the gas generator still gives the free turbine a little,
/// so the rotor starts to turn during the start.
pub fn power_at(pp: &Powerplant, ng: f64, amb: &Ambient) -> f64 {
    let k = ((ng - pp.ng_0) / (1.0 - pp.ng_0)).max(0.0).powf(pp.ng_exp) + 0.03 * smooth(0.3, pp.ng_0, ng);
    pp.p_100 * k * lapse(pp, amb)
}

fn lapse(pp: &Powerplant, amb: &Ambient) -> f64 {
    (amb.sigma.max(0.05).powf(pp.lapse) * (1.0 - pp.hot * amb.isa_dev.max(0.0))).max(0.05)
}

/// The gas generator speed that gives `p` (W) in this air (the inverse of `power_at` above idle).
fn ng_for(pp: &Powerplant, p: f64, amb: &Ambient) -> f64 {
    let k = (p / (pp.p_100 * lapse(pp, amb)) - 0.03).max(0.0);
    pp.ng_0 + (1.0 - pp.ng_0) * k.powf(1.0 / pp.ng_exp)
}

/// TOT at gas generator speed `ng`, steady.
pub fn tot_at(pp: &Powerplant, ng: f64, amb: &Ambient) -> f64 {
    pp.tot_idle + pp.tot_slope * 100.0 * (ng - pp.ng_idle) + 0.9 * (amb.oat - 15.0)
}

/// What one engine may give under a rating (W) at 100 % NR in this air:
/// the least of its torque, Ng and TOT limits.
pub fn available(pp: &Powerplant, xm: &Transmission, r: &Rating, amb: &Ambient) -> f64 {
    EngineState::new().allowed(pp, xm, r, 1.0, amb)
}

impl EngineState {
    /// The rating in force and the most power it allows (W) at power turbine
    /// speed `n2`: the least of the torque, Ng and TOT limits.
    fn allowed(&self, pp: &Powerplant, xm: &Transmission, r: &Rating, n2: f64, amb: &Ambient) -> f64 {
        let tq = r.tq / 100.0 * xm.tq_100 * n2.max(0.5);
        let ng_tot = pp.ng_idle + (r.tot - pp.tot_idle - 0.9 * (amb.oat - 15.0)) / (100.0 * pp.tot_slope);
        let ng = (r.ng / 100.0).min(ng_tot);
        tq.min(power_at(pp, ng, amb))
    }

    /// One step. `demand` is the power the governor asks of this engine (W);
    /// `nr` the rotor speed and `nr_ref` the speed it governs to (fractions); `oei` that it is the only engine
    /// governing; `fuel` that there is fuel to burn; `elec` that the starter
    /// has power; `crank` that the starter is asked for (its trigger held, or a FADEC's start). Returns the power it puts into the gearbox (W).
    #[allow(clippy::too_many_arguments)]
    pub fn step(&mut self, pp: &Powerplant, xm: &Transmission, dt: f64, demand: f64, nr: f64, nr_ref: f64, oei: bool, fuel: bool, elec: bool, crank: bool, amb: &Ambient) -> f64 {
        let can_run = !self.failed && fuel;
        // the switch and the start sequence
        match (self.switch, self.phase) {
            (Switch::Off, _) => {
                self.phase = Phase::Off;
                self.starter = false;
            }
            (_, Phase::Off) if can_run && elec && crank => {
                if pp.kind == crate::aircraft::rotorcraft::EngineKind::Piston {
                    // (a piston engine catches as soon as the starter turns it)
                    self.phase = Phase::Starting;
                } else if self.ng < 0.25 {
                    self.phase = Phase::Cranking;
                }
                self.starter = true;
            }
            // (the trigger let go before it lights: it runs down again)
            (_, Phase::Cranking) if !crank => self.phase = Phase::Off,
            (_, Phase::Cranking) if self.ng >= pp.start[1] => self.phase = Phase::Starting,
            (_, Phase::Starting) if self.ng >= pp.ng_idle - 0.005 => self.phase = Phase::Idle,
            (Switch::Flight, Phase::Idle) => self.phase = Phase::Flight,
            (Switch::Idle, Phase::Flight) => self.phase = Phase::Idle,
            _ => {}
        }
        if !can_run && self.lit() {
            self.phase = Phase::Off;
        }
        if self.ng >= pp.start[2] || !elec || self.phase == Phase::Off {
            self.starter = false;
        }
        // the rating
        let lim_rating = if oei {
            if self.oei_time < pp.oei_30s.time {
                (RatingMode::Oei30s, pp.oei_30s)
            } else if self.oei_time < pp.oei_30s.time + pp.oei_2min.time {
                (RatingMode::Oei2min, pp.oei_2min)
            } else {
                (RatingMode::OeiCont, pp.oei_mcp)
            }
        } else {
            (RatingMode::Aeo, pp.aeo_top)
        };
        self.rating = lim_rating.0;
        let n2_now = nr.max(0.05);
        self.limit = self.allowed(pp, xm, &lim_rating.1, n2_now, amb);
        // where the gas generator is going
        let target = match self.phase {
            Phase::Off => 0.0,
            Phase::Cranking => pp.start[1] + 0.02,
            Phase::Starting => pp.ng_idle,
            Phase::Idle => pp.ng_idle,
            Phase::Flight => ng_for(pp, demand.clamp(0.0, self.limit), amb).max(pp.ng_idle),
        };
        let rate = match self.phase {
            // the starter alone turns it slowly; once lit it accelerates on its own, more and more slowly to idle
            Phase::Cranking => pp.start[0],
            Phase::Starting => pp.start[0] * 1.6 * (1.0 - 0.6 * smooth(pp.start[2], pp.ng_idle, self.ng)),
            Phase::Off => self.ng / 6.0 + 0.004,
            _ => 1.0,
        };
        if matches!(self.phase, Phase::Cranking | Phase::Starting | Phase::Off) {
            self.ng += (target - self.ng).clamp(-rate * dt, rate * dt);
        } else {
            let tau = if target > self.ng { pp.tau_up } else { pp.tau_down };
            self.ng += (target - self.ng) * (1.0 - (-dt / tau).exp());
        }
        self.ng = self.ng.max(0.0);
        // the power turbine: driving the rotor through the freewheel, or
        // overrun by it (its free speed grows with the gas flow)
        // (a damaged engine makes less of it)
        let p_gg = if self.lit() { power_at(pp, self.ng, amb) * self.health.clamp(0.0, 1.0) } else { 0.0 };
        let n2_free = match self.phase {
            // governing: the turbine is held at the reference speed and lets
            // go of a rotor driven faster by the air
            Phase::Flight => nr_ref,
            // at ground idle, unloaded, it would spin at about 80 % (an estimate)
            Phase::Idle => 0.8,
            Phase::Starting => 0.8 * self.ng / pp.ng_idle,
            _ => 0.0,
        };
        let engaged = 1.0 - smooth(n2_free + 0.005, n2_free + 0.03, nr);
        self.power = p_gg * engaged;
        let want_n2 = if engaged > 0.5 { nr } else { n2_free.min(nr) };
        self.n2 += (want_n2 - self.n2) * (1.0 - (-dt / 0.3).exp());
        self.tq = 100.0 * self.power / (xm.tq_100 * nr.max(0.3));
        // TOT: light-off peak, then with Ng; cooling slowly when off
        let tot_ss = if self.lit() {
            let base = tot_at(pp, self.ng, amb);
            let peak = if self.phase == Phase::Starting { pp.start[3] * (1.0 - smooth(pp.start[1], pp.ng_idle, self.ng)) } else { 0.0 };
            // (a damaged one runs hotter for the same gas generator speed)
            base.max(peak) + 250.0 * (1.0 - self.health.clamp(0.0, 1.0))
        } else {
            amb.oat + 60.0 * self.ng
        };
        let tau_t = if tot_ss > self.tot { 1.2 } else { 6.0 };
        self.tot += (tot_ss - self.tot) * (1.0 - (-dt / tau_t).exp());
        // fuel
        self.fuel_flow = if self.lit() { pp.fuel[0] * (self.ng / pp.ng_idle).min(1.0) + pp.fuel[1] * p_gg } else { 0.0 };
        // the first limit indicator, against the take-off rating
        let top = &pp.aeo_top;
        let parts = [
            (Limiter::Torque, self.tq / top.tq),
            (Limiter::Ng, (self.ng - pp.ng_idle) / (top.ng / 100.0 - pp.ng_idle)),
            (Limiter::Tot, (self.tot - pp.tot_idle) / (top.tot - pp.tot_idle)),
        ];
        let (lim, v) = parts.iter().copied().fold((Limiter::Ng, f64::MIN), |a, b| if b.1 > a.1 { b } else { a });
        self.fli = (10.0 * v).max(0.0);
        self.limiter = lim;
        // the clocks: above OEI continuous, and past the rating in force
        if oei && self.tq > pp.oei_mcp.tq {
            self.oei_time += dt;
        }
        let r = lim_rating.1;
        self.over[0] += (self.tq / r.tq - 1.0).max(0.0) * dt;
        self.over[1] += (self.ng * 100.0 / r.ng - 1.0).max(0.0) * dt;
        self.over[2] += (self.tot / r.tot - 1.0).max(0.0) * dt;
        self.power
    }
}
