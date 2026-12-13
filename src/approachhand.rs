//! The approach trainer with the pilot flying: what an instructor in the
//! right seat would watch for and call, worked out without a `Game`.
//!
//! - [`Instructor`]: the stabilized approach gates (both modes, for the coach
//!   and the debrief), and, when the pilot flies, the go-around called for an
//!   approach not stabilized, a go-around the pilot starts on their own, a
//!   descent below the minimums, and the climb after a go-around. It also
//!   plays the [`Surprise`]: a go-around somewhere between the final approach
//!   fix and the minimums that the pilot cannot see coming.
//! - [`DevCalls`]: when a deviation is worth saying, with hysteresis and a
//!   rate limit, so the coach does not nag.
//! - [`classify_entry`]: which hold entry the pilot actually flew.
//! - [`Student`]: a scripted pilot flying through the autopilot from the
//!   trainer's prompts, with faults on purpose: for the tests, and for the
//!   command line's pictures of a debrief with something wrong in it.
//!
//! Sources: the stabilized approach criteria are the Flight Safety
//! Foundation's (ALAR Briefing Note 7.1, cited in approachcoach.rs); the
//! hold entries the FAA's (AIM 5-3-8). The thresholds marked "the trainer's"
//! are this trainer's own choices, not published figures.

use crate::approachcoach::{self as coach, Aircraft, DevKind, Deviation};
use crate::approachfly::{Entry, Event, GoAroundAt, MinimumsKind, Phase, Progress, Schedule};
use crate::approachplan::{ApproachPlan, Segment, Turn};
use crate::autopilot::{self, Autopilot, Lat, State, Vert};
use crate::plane::{Controls, Plane};
use glam::DVec2;
use serde::{Deserialize, Serialize};

const NM: f64 = 1852.0;
const FT: f64 = 0.3048;
const KT: f64 = 1852.0 / 3600.0;

fn wrap(a: f64) -> f64 {
    (a + 540.0).rem_euclid(360.0) - 180.0
}

fn side(t: Turn) -> f64 {
    if t == Turn::Left { -1.0 } else { 1.0 }
}

// ---------------------------------------------------------------- stabilized

/// What makes an approach not stabilized at a gate (FSF ALAR Briefing Note 7.1).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Unstable {
    /// Over a dot above the path, feet.
    High(f64),
    Low(f64),
    /// Over a dot off the final course, nm.
    Course(f64),
    /// Faster than VREF + 20 kt: the speed and that limit.
    Fast(f64, f64),
    /// Slower than VREF: the speed and VREF.
    Slow(f64, f64),
    /// Not in the landing configuration.
    Config,
    /// Sinking faster than 1000 ft/min: the rate.
    Sink(f64),
}

/// Why the approach is not stabilized now; empty if it is. One dot as the
/// coach measures it (approachcoach.rs), VREF to VREF + 20 kt, landing flaps
/// and gear, no more than 1000 ft/min down. The dot above or below the path only
/// where there is a real glidepath (`coach::guided_path`): ALAR 7.1's glide slope
/// criterion is for a precision approach, and a non-precision one may be flown
/// down by its step-downs (the floors and the MDA are watched on their own).
pub fn unstable_reasons(plan: &ApproachPlan, s: &Schedule, p: &Progress, ac: &Aircraft) -> Vec<Unstable> {
    let mut bad = Vec::new();
    if let Some((dev, dots)) = coach::vertical_dots(plan, p, ac).filter(|_| coach::guided_path(plan)) {
        if dots.abs() > 1.0 {
            bad.push(if dev > 0.0 { Unstable::High(dev) } else { Unstable::Low(-dev) });
        }
    }
    if coach::lateral_dots(plan, p).is_some_and(|d| d > 1.0) {
        bad.push(Unstable::Course(p.cross_nm.abs()));
    }
    if ac.ias_kt > s.vref_kt + 20.0 {
        bad.push(Unstable::Fast(ac.ias_kt, s.vref_kt + 20.0));
    } else if ac.ias_kt < s.vref_kt {
        bad.push(Unstable::Slow(ac.ias_kt, s.vref_kt));
    }
    if ac.flaps < s.landing_flaps || s.retractable_gear && !ac.gear_down {
        bad.push(Unstable::Config);
    }
    if ac.vs_fpm < -1000.0 {
        bad.push(Unstable::Sink(-ac.vs_fpm));
    }
    bad
}

// ---------------------------------------------------------------- the surprise

/// Where the surprise go-around comes.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum SurpriseAt {
    /// At the minimums (or the missed approach point): the runway not in sight.
    NotInSight,
    /// Called by the coach on the final, this far above the minimums (ft).
    Called { above_ft: f64 },
}

/// The trainer's hidden decision for an approach flown with "maybe": go around or not, and where.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Surprise {
    pub go: bool,
    pub at: SurpriseAt,
    pub seed: u64,
}

/// SplitMix64: a small, well mixed generator, enough for a coin and a height.
fn splitmix(x: u64) -> u64 {
    let mut z = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

fn unit(x: u64) -> f64 {
    (x >> 11) as f64 / (1u64 << 53) as f64
}

impl Surprise {
    /// Decided from a seed (the same seed, the same decision): half the time a
    /// go-around, half of those with the runway not in sight at the minimums,
    /// the others called somewhere between 150 ft above the minimums and 150 ft
    /// under the final approach fix's altitude (at the minimums when the final
    /// is too short for that).
    pub fn decide(seed: u64, plan: &ApproachPlan, minimums_ft: f64) -> Surprise {
        let a = splitmix(seed);
        let b = splitmix(a);
        let c = splitmix(b);
        let go = unit(a) < 0.5;
        let faf_ft = plan.final_app.faf.and_then(|f| plan.legs[f].alt.map(|a| a.rule.target())).unwrap_or(minimums_ft + 1000.0);
        let (lo, hi) = (150.0, faf_ft - minimums_ft - 150.0);
        let at = if unit(b) < 0.5 || hi <= lo { SurpriseAt::NotInSight } else { SurpriseAt::Called { above_ft: ((lo + unit(c) * (hi - lo)) / 10.0).floor() * 10.0 } };
        Surprise { go, at, seed }
    }
}

/// A seed from the clock, for a surprise nobody chose.
pub fn clock_seed() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |d| d.as_nanos() as u64)
}

// ---------------------------------------------------------------- the instructor

/// One look at the flight for the instructor.
pub struct Look<'a> {
    pub plan: &'a ApproachPlan,
    pub schedule: &'a Schedule,
    pub progress: &'a Progress,
    pub ac: Aircraft,
    /// The pilot flies (else the autopilot, which needs no calls).
    pub hand: bool,
}

/// What the instructor wants done.
#[derive(Clone, Debug, PartialEq)]
pub enum Order {
    /// Go around now, for this reason.
    GoAround(GoAroundAt),
    /// The runway will not be in sight at the minimums (the surprise): fly the missed approach there.
    NotInSight,
    /// Put this in the flight's log.
    Log(Event),
}

/// Below the minimums by more than this before the missed approach point, an
/// MDA is busted (ft). The ACS allows -0 ft; this is the trainer's allowance
/// for a hand-flown level-off measured twice a second.
pub const MDA_ALLOWANCE_FT: f64 = 50.0;
/// After a go-around begins, sinking more than this under the minimums is a bust (ft): the trainer's.
pub const GA_SINK_ALLOWANCE_FT: f64 = 100.0;

#[derive(Clone, Debug, Default)]
pub struct Instructor {
    pub surprise: Option<Surprise>,
    last_h: Option<f64>,
    gates: Vec<u32>,
    lowest_final: Option<f64>,
    ga_alt: Option<f64>,
    below_called: bool,
    positive: bool,
    surprise_done: bool,
}

impl Instructor {
    pub fn step(&mut self, k: &Look) -> Vec<Order> {
        let (p, ac) = (k.progress, k.ac);
        let mut out = Vec::new();
        let went = matches!(p.phase, Phase::GoAround | Phase::Missed | Phase::Holding);
        if went && self.ga_alt.is_none() {
            self.ga_alt = Some(ac.alt_ft);
        }
        let approach = matches!(p.phase, Phase::Final | Phase::Landing) && !went;
        // the stabilized approach gates: 1000 ft above the threshold in cloud, 500 ft in sight of it.
        let thr = k.plan.final_app.runway.as_ref().map(|r| r.elev_ft);
        if let (Some(thr), Some(last)) = (thr, self.last_h) {
            let h = ac.alt_ft - thr;
            for gate in [1000u32, 500] {
                let g = gate as f64;
                if approach && last > g && h <= g && !self.gates.contains(&gate) {
                    self.gates.push(gate);
                    let unstable = unstable_reasons(k.plan, k.schedule, p, &ac);
                    let bad = !unstable.is_empty();
                    out.push(Order::Log(Event::Gate { height_ft: gate, ias_kt: ac.ias_kt, vs_fpm: ac.vs_fpm, unstable }));
                    // (the autopilot flies on regardless, as it always has: the coach says what a crew would do)
                    if bad && k.hand {
                        out.push(Order::GoAround(GoAroundAt::Unstable));
                        return self.done(out, ac, thr);
                    }
                }
            }
        }
        // the surprise.
        if let Some(sp) = self.surprise.filter(|s| s.go && !self.surprise_done) {
            if p.phase == Phase::Final && !went {
                match sp.at {
                    SurpriseAt::NotInSight => {
                        self.surprise_done = true;
                        out.push(Order::NotInSight);
                    }
                    SurpriseAt::Called { above_ft } if ac.alt_ft <= p.minimums.ft + above_ft => {
                        self.surprise_done = true;
                        out.push(Order::GoAround(GoAroundAt::Instructor));
                        return self.done(out, ac, thr.unwrap_or(0.0));
                    }
                    _ => {}
                }
            }
        }
        if k.hand {
            // a go-around of the pilot's own: climbing away from the lowest point of the final.
            if approach {
                let low = self.lowest_final.map_or(ac.alt_ft, |l| l.min(ac.alt_ft));
                self.lowest_final = Some(low);
                if ac.vs_fpm > 300.0 && ac.alt_ft > low + 150.0 {
                    out.push(Order::GoAround(GoAroundAt::Pilot));
                    return self.done(out, ac, thr.unwrap_or(0.0));
                }
            }
            // below the minimums with no runway in sight.
            let m = p.minimums;
            let below = match p.phase {
                Phase::Final => m.kind == MinimumsKind::Descent && ac.alt_ft < m.ft - MDA_ALLOWANCE_FT,
                Phase::GoAround => ac.alt_ft < m.ft - GA_SINK_ALLOWANCE_FT && ac.vs_fpm < 0.0,
                _ => false,
            };
            if below && !self.below_called && !ac.on_ground {
                self.below_called = true;
                out.push(Order::Log(Event::BelowMinimums { alt_ft: ac.alt_ft }));
            }
            // climbing after the go-around: the gear comes up.
            if went && !self.positive && ac.vs_fpm > 200.0 && self.ga_alt.is_some_and(|g| ac.alt_ft > g + 30.0) {
                self.positive = true;
                out.push(Order::Log(Event::PositiveRate { alt_ft: ac.alt_ft }));
            }
        }
        self.done(out, ac, thr.unwrap_or(0.0))
    }

    fn done(&mut self, out: Vec<Order>, ac: Aircraft, thr: f64) -> Vec<Order> {
        self.last_h = Some(ac.alt_ft - thr);
        out
    }
}

// ---------------------------------------------------------------- deviation calls

/// A deviation is called once it has lasted this long (s)...
pub const DEV_HOLD_S: f64 = 2.0;
/// ... a speed deviation this long, as speeds change slowly (the debrief's grace) ...
pub const DEV_HOLD_SPEED_S: f64 = crate::approachdebrief::SPEED_GRACE_S;
/// ... said again if it is still there after this long (s)...
pub const DEV_REPEAT_S: f64 = 30.0;
/// ... with at least this long between any two deviation calls (s)...
pub const DEV_GAP_S: f64 = 8.0;
/// ... and over only once back inside this fraction of its threshold. The trainer's figures.
pub const DEV_CLEAR: f64 = 0.6;

#[derive(Clone, Copy, Debug, PartialEq)]
enum DevState {
    Pending(f64),
    On { said: f64 },
}

/// When to say a deviation: after it has lasted [`DEV_HOLD_S`], again after
/// [`DEV_REPEAT_S`] if still there, never two within [`DEV_GAP_S`], and over
/// once back inside [`DEV_CLEAR`] of the threshold (hysteresis).
#[derive(Clone, Debug, Default)]
pub struct DevCalls {
    st: Vec<(DevKind, DevState)>,
    last_call: Option<f64>,
}

/// Which deviation matters most, when two wait together.
fn rank(k: DevKind) -> u8 {
    match k {
        DevKind::BelowFloor => 0,
        DevKind::BelowPath => 1,
        DevKind::OffCourse => 2,
        DevKind::AbovePath => 3,
        DevKind::Slow => 4,
        DevKind::NotConfigured => 5,
        DevKind::Fast => 6,
        DevKind::OffAltitude => 7,
    }
}

impl DevCalls {
    /// `on`: the deviations at their thresholds; `still`: at [`DEV_CLEAR`] of
    /// them. The one to say now, if any, and whether it is said again.
    pub fn update(&mut self, t: f64, on: &[Deviation], still: &[Deviation]) -> Option<(Deviation, bool)> {
        // over: no longer out even by the relaxed thresholds.
        self.st.retain(|(k, _)| still.iter().any(|d| d.kind == *k));
        // a pending one that dropped back under its threshold before it was said: forgotten.
        self.st.retain(|(k, s)| !matches!(s, DevState::Pending(_)) || on.iter().any(|d| d.kind == *k));
        for d in on {
            if !self.st.iter().any(|(k, _)| *k == d.kind) {
                self.st.push((d.kind, DevState::Pending(t)));
            }
        }
        if self.last_call.is_some_and(|l| t - l < DEV_GAP_S) {
            return None;
        }
        let due = |k: DevKind, s: &DevState| match *s {
            DevState::Pending(since) => t - since >= if matches!(k, DevKind::Fast | DevKind::Slow) { DEV_HOLD_SPEED_S } else { DEV_HOLD_S },
            DevState::On { said } => t - said >= DEV_REPEAT_S,
        };
        let i = (0..self.st.len()).filter(|&i| due(self.st[i].0, &self.st[i].1)).min_by_key(|&i| rank(self.st[i].0))?;
        let (kind, state) = self.st[i];
        let d = on.iter().chain(still).find(|d| d.kind == kind).copied()?;
        self.st[i].1 = DevState::On { said: t };
        self.last_call = Some(t);
        Some((d, matches!(state, DevState::On { .. })))
    }

    /// The deviations being called now (said, not yet over).
    #[cfg(test)]
    pub fn active(&self) -> Vec<DevKind> {
        self.st.iter().filter(|(_, s)| matches!(s, DevState::On { .. })).map(|(k, _)| *k).collect()
    }
}

// ---------------------------------------------------------------- hold entries

/// Which entry a flown track into a hold was, from where the aircraft went
/// after the fix: points relative to the fix (east, north metres) with the
/// track over the ground there, from crossing the fix to coming back to it.
///
/// The trainer's reading, not a published test: out on the non-holding side
/// (more than 0.2 NM) is a parallel entry; out on the holding side, a track on
/// average more than 15° off the outbound course towards the inbound one is a
/// teardrop, else a direct entry. None if it never went 0.3 NM out.
pub fn classify_entry(track: &[(DVec2, f64)], inbound_true: f64, turn: Turn) -> Option<Entry> {
    let r = inbound_true.to_radians();
    let u = DVec2::new(r.sin(), r.cos());
    let sd = side(turn);
    // along the inbound course (past the fix +) and across it (towards the holding side +).
    let frame = |p: DVec2| (p.dot(u), p.perp_dot(u) * sd);
    let out: Vec<(f64, f64, f64)> = track.iter().map(|(p, trk)| {
        let (a, x) = frame(*p);
        (a, x, *trk)
    }).collect();
    let far = out.iter().copied().min_by(|a, b| a.0.total_cmp(&b.0))?;
    if far.0 > -0.3 * NM {
        return None;
    }
    // out past the fix on the non-holding side.
    if out.iter().filter(|p| p.0 < -0.3 * NM).any(|p| p.1 < -0.2 * NM) {
        return Some(Entry::Parallel);
    }
    let outbound = (inbound_true + 180.0).rem_euclid(360.0);
    let legs: Vec<f64> = out.iter().filter(|(a, _, trk)| *a < -0.2 * NM && wrap(*trk - outbound).abs() < 90.0).map(|(_, _, trk)| wrap(*trk - outbound) * sd).collect();
    if legs.is_empty() {
        return Some(Entry::Direct);
    }
    let mean = legs.iter().sum::<f64>() / legs.len() as f64;
    Some(if mean < -15.0 { Entry::Teardrop } else { Entry::Direct })
}

// ---------------------------------------------------------------- a scripted student

/// What the scripted student gets wrong on purpose.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Faults {
    /// On this segment, down to this far under the published floor (ft).
    pub low: Option<(Segment, f64)>,
    /// On this segment, a track this far off the wanted one (degrees, right +) for so many seconds.
    pub drift: Option<(Segment, f64, f64)>,
    /// On the final, this much faster than the schedule (kt).
    pub fast_final_kt: f64,
}

impl Faults {
    /// `clean`, or any of `low`, `drift`, `fast` with commas: the faults the debrief pictures show.
    pub fn parse(s: &str) -> Result<Faults, String> {
        let mut f = Faults::default();
        for w in s.split(',').map(str::trim).filter(|w| !w.is_empty()) {
            match w {
                "clean" | "none" => {}
                "low" => f.low = Some((Segment::Intermediate, 300.0)),
                "drift" => f.drift = Some((Segment::Initial, 30.0, 75.0)),
                "fast" => f.fast_final_kt = 25.0,
                _ => return Err(format!("--approach-student: expected clean, low, drift or fast, got '{w}'")),
            }
        }
        Ok(f)
    }
}

/// A pilot flying the trainer's prompts through the autopilot (its track,
/// vertical speed and autothrottle), the flaps and gear as the schedule asks,
/// full power for a go-around. It flies approaches that end in the missed
/// approach; it does not land.
#[derive(Clone, Debug, Default)]
pub struct Student {
    pub faults: Faults,
    t: f64,
    drift_from: Option<(f64, f64)>,
    cfg_t: f64,
    engaged: bool,
}

impl Student {
    pub fn new(faults: Faults) -> Student {
        Student { faults, cfg_t: -10.0, ..Default::default() }
    }

    /// One step: `prog` is the trainer's (hand-flown) progress; `c` goes out with the controls.
    pub fn step(&mut self, prog: &Progress, sc: &Schedule, p: &mut Plane, ap: &mut Autopilot, nav: Option<&autopilot::Nav>, c: &mut Controls, dt: f64) {
        self.t += dt;
        let s = State::of(p);
        if !self.engaged {
            ap.disengage();
            ap.sync(&s);
            ap.engage(&s);
            ap.set_lat(Lat::Gps, &s);
            ap.set_vert(Vert::Alt, &s);
            self.engaged = true;
        }
        let alt_ft = s.alt / FT;
        let f = self.faults;
        // the track: the trainer's, or off it for a while.
        let mut trk = prog.want_trk.unwrap_or(s.trk);
        if let Some((seg, off, secs)) = f.drift {
            if prog.segment == seg && prog.phase == Phase::Inbound && self.drift_from.is_none() {
                self.drift_from = Some((self.t, trk));
            }
            // (off the track it had then, not the trainer's, which would bring it back)
            if let Some((_, base)) = self.drift_from.filter(|d| self.t - d.0 < secs) {
                trk = base + off;
            }
        }
        ap.gps_trk = Some(trk.rem_euclid(360.0));
        // the altitude: the trainer's target, or under the floor on purpose; down the path on the final.
        let went = matches!(prog.phase, Phase::GoAround | Phase::Missed | Phase::Holding);
        let mut target = prog.target_ft;
        if let Some((seg, under)) = f.low {
            if prog.segment == seg && prog.phase == Phase::Inbound {
                target = prog.window.floor_ft.unwrap_or(target) - under;
            }
        }
        let gs = s.gs.max(20.0);
        let climb = sc.climb_fpm / 196.85;
        let down = sc.max_descent_fpm / 196.85;
        match (prog.path_ft, went) {
            (Some(path), false) if prog.phase == Phase::Final => {
                // down the path through a decision altitude, the decision taken on the way (level at an MDA).
                let floor = match prog.minimums.kind {
                    MinimumsKind::Decision => prog.minimums.ft - 50.0,
                    MinimumsKind::Descent => prog.minimums.ft,
                };
                let vs = (-gs * 3f64.to_radians().tan() + 0.15 * (path - alt_ft) * FT).clamp(-down * 1.3, 0.0);
                to_alt(ap, &s, floor * FT, vs);
            }
            _ => {
                // climbing: as the speed allows (pitch for the speed), the climb giving way when slow.
                let short = (prog.speed_kt - 5.0 - s.ias / KT).max(0.0);
                let up = (climb * (1.0 - short / 15.0)).max(1.0);
                let rate = if target > alt_ft { up } else { (gs * 3f64.to_radians().tan()).max(3.5).min(down) };
                to_alt(ap, &s, target * FT, if target > alt_ft { rate } else { -rate });
            }
        }
        // the speed: the schedule's, too fast on the final if that is the fault; full power to go around.
        let fast = if prog.segment == Segment::Final && !went { f.fast_final_kt } else { 0.0 };
        if prog.phase == Phase::GoAround {
            ap.at = false;
        } else {
            ap.at = true;
            ap.spd = (prog.speed_kt + fast) * KT;
        }
        // the flaps a notch at a time, the gear (not on the final with the speed fault: it forgets them).
        let ias = s.ias / KT;
        let forget = fast > 0.0;
        if self.t - self.cfg_t > 2.5 && !forget {
            let n = p.flap_set;
            let vfe = |k: u8| p.spec.vfe.get(k as usize).copied().unwrap_or(1e9) / KT;
            if n < prog.want_flaps && ias < vfe(n + 1) - 4.0 {
                p.set_flaps(1);
                self.cfg_t = self.t;
            } else if n > prog.want_flaps && ias >= sc.retract_kt.get(n as usize).copied().unwrap_or(0.0) {
                p.set_flaps(-1);
                self.cfg_t = self.t;
            }
        }
        if sc.retractable_gear && p.gear_down != prog.want_gear && !(forget && prog.want_gear) {
            p.toggle_gear();
        }
        if let Ok(o) = ap.step(&s, p, nav, (0.0, 0.0), dt) {
            c.pitch = o.pitch;
            c.roll = o.roll;
            c.throttle_set = o.throttle_set;
        }
        if prog.phase == Phase::GoAround {
            c.throttle_set = Some(1.0);
        }
    }
}

/// To an altitude (m) at a vertical speed (m/s, signed), captured at it.
fn to_alt(ap: &mut Autopilot, s: &State, alt: f64, vs: f64) {
    if ap.vert == Vert::Alt && (ap.holding() - alt).abs() < 3.0 {
        ap.alt = alt;
        return;
    }
    if (s.alt - alt).abs() < 15.0 && ap.vert == Vert::Alt {
        ap.alt = alt;
        ap.set_vert(Vert::Alt, s);
        return;
    }
    if (ap.alt - alt).abs() > 25.0 {
        ap.alt_cap = false;
    }
    ap.alt = alt;
    if ap.vert != Vert::Vs {
        ap.vs = vs;
        ap.set_vert(Vert::Vs, s);
    }
    ap.vs = vs;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The one-dot vertical criterion of a stabilized approach is for a real glidepath (a glide
    /// slope, an LPV or a coded VNAV path): a non-precision approach flown down by its step-downs
    /// under its advisory (or the trainer's derived) angle is not unstable for that alone.
    #[test]
    fn vertical_gate_only_on_a_glidepath() {
        let spec = crate::aircraft::by_key("c172").unwrap();
        let s = Schedule::for_aircraft(&Plane::spawn(spec, 0.6, -2.1, 1000.0, 0.0, spec.approach.0 * 1.6));
        for (apt, app, trans, guided) in [("KSFO", "I28R", Some("ARCHI"), true), ("KCCR", "S19R", Some("COLLI"), false), ("EBBR", "G25L", None, false)] {
            let plan = crate::approachplan::build(apt, app, trans).unwrap();
            let gp = plan.final_app.glidepath.unwrap();
            let faf = plan.final_app.faf.unwrap();
            let along = plan.legs[faf].along_end_nm + 1.0;
            let leg = (faf + 1..plan.legs.len()).find(|&i| plan.legs[i].along_end_nm >= along).unwrap();
            let path = gp.alt_at(along);
            let p = Progress { phase: Phase::Final, leg, segment: Segment::Final, fix: None, to_fix_nm: None, along_nm: along, cross_nm: 0.0, window: plan.window(along), target_ft: path, target_kt: s.final_kt, path_ft: Some(path), minimums: crate::approachfly::minimums_for(&plan, None), hold_circuits: 0, want_trk: None, turn: None, want_flaps: s.landing_flaps, want_gear: true, speed_kt: s.final_kt, hand: true };
            let on = Aircraft { alt_ft: path, ias_kt: s.final_kt, gs_kt: s.final_kt, vs_fpm: -500.0, trk_deg: 0.0, flaps: s.landing_flaps, gear_down: true, on_ground: false };
            assert!(unstable_reasons(&plan, &s, &p, &on).is_empty(), "{apt} {app}");
            let low = unstable_reasons(&plan, &s, &p, &Aircraft { alt_ft: path - 400.0, ..on });
            assert_eq!(low.iter().any(|u| matches!(u, Unstable::Low(_))), guided, "{apt} {app} {:?}: {low:?}", gp.kind);
            // (the other criteria hold on every approach)
            let fast = unstable_reasons(&plan, &s, &p, &Aircraft { alt_ft: path - 400.0, ias_kt: s.vref_kt + 25.0, flaps: 0, vs_fpm: -1200.0, ..on });
            assert!(fast.iter().any(|u| matches!(u, Unstable::Fast(..))) && fast.contains(&Unstable::Config) && fast.iter().any(|u| matches!(u, Unstable::Sink(_))), "{apt} {app}: {fast:?}");
        }
    }

    fn dev(kind: DevKind, by: f64) -> Deviation {
        Deviation { kind, by }
    }

    /// Called after it has lasted, not before; not twice within the gap; again only after the
    /// repeat time; over only once back well inside its threshold; the worst first.
    #[test]
    fn deviation_hysteresis_and_rate() {
        let mut d = DevCalls::default();
        let off = [dev(DevKind::OffCourse, 1.0)];
        assert_eq!(d.update(0.0, &off, &off), None);
        assert_eq!(d.update(1.0, &off, &off), None);
        let (c, again) = d.update(2.0, &off, &off).unwrap();
        assert_eq!((c.kind, again), (DevKind::OffCourse, false));
        // still out: not again for a while.
        for t in [3.0, 10.0, 20.0, 31.0] {
            assert_eq!(d.update(t, &off, &off), None, "{t}");
        }
        assert_eq!(d.update(32.0, &off, &off).map(|x| x.1), Some(true));
        // back under the threshold but not under its relaxed one: still the same deviation, no new call.
        assert_eq!(d.update(33.0, &[], &off), None);
        assert_eq!(d.active(), [DevKind::OffCourse]);
        // past the threshold again at once: no new call (hysteresis), the repeat clock runs on.
        assert_eq!(d.update(34.0, &off, &off), None);
        // well back on: over. Out again later: a new call after the hold time.
        assert_eq!(d.update(40.0, &[], &[]), None);
        assert!(d.active().is_empty());
        assert_eq!(d.update(50.0, &off, &off), None);
        assert_eq!(d.update(52.5, &off, &off).map(|x| x.1), Some(false));
        // a flicker shorter than the hold time is never said.
        let mut d = DevCalls::default();
        let fast = [dev(DevKind::Fast, 12.0)];
        d.update(0.0, &fast, &fast);
        assert_eq!(d.update(9.0, &fast, &fast), None, "a speed is given longer");
        d.update(9.5, &[], &[]);
        assert_eq!(d.update(12.0, &[], &[]), None);
        // two at once: the more serious first, the other after the gap.
        let mut d = DevCalls::default();
        let both = [dev(DevKind::Fast, 12.0), dev(DevKind::BelowFloor, 120.0)];
        d.update(0.0, &both, &both);
        assert_eq!(d.update(2.0, &both, &both).unwrap().0.kind, DevKind::BelowFloor);
        assert_eq!(d.update(5.0, &both, &both), None);
        assert_eq!(d.update(10.0, &both, &both).unwrap().0.kind, DevKind::Fast);
        assert_eq!(d.update(40.0, &both, &both).unwrap().0.kind, DevKind::BelowFloor, "again, the more serious first");
    }

    fn track(pts: &[(f64, f64, f64)]) -> Vec<(DVec2, f64)> {
        pts.iter().map(|(e, n, t)| (DVec2::new(*e, *n) * NM, *t)).collect()
    }

    /// A right-hand hold, inbound 360 to a fix at the origin: the holding side is east.
    #[test]
    fn entries_flown() {
        // direct: over the fix northbound, round to the right, south down the east side.
        let direct = track(&[(0.0, 0.1, 0.0), (0.3, 0.2, 90.0), (0.6, 0.0, 180.0), (0.6, -0.5, 180.0), (0.6, -1.0, 180.0), (0.3, -1.2, 270.0), (0.0, -0.8, 0.0)]);
        assert_eq!(classify_entry(&direct, 0.0, Turn::Right), Some(Entry::Direct));
        // teardrop: from the north, out on 150 (30° off towards the holding side), back round to the right.
        let tear = track(&[(0.0, 0.0, 180.0), (0.25, -0.43, 150.0), (0.5, -0.87, 150.0), (0.7, -1.2, 150.0), (0.5, -1.4, 270.0), (0.1, -0.9, 0.0)]);
        assert_eq!(classify_entry(&tear, 0.0, Turn::Right), Some(Entry::Teardrop));
        // parallel: from the north-east, out south on the west (non-holding) side, back left to the fix.
        let par = track(&[(0.0, 0.0, 200.0), (-0.3, -0.4, 180.0), (-0.4, -1.0, 180.0), (-0.4, -1.3, 180.0), (-0.1, -1.4, 90.0), (0.0, -0.8, 20.0)]);
        assert_eq!(classify_entry(&par, 0.0, Turn::Right), Some(Entry::Parallel));
        // the same parallel track for a left-hand hold is on its holding side: a direct-like entry.
        assert_ne!(classify_entry(&par, 0.0, Turn::Left), Some(Entry::Parallel));
        // never went out: unknown.
        assert_eq!(classify_entry(&track(&[(0.0, 0.0, 0.0), (0.0, 0.1, 0.0)]), 0.0, Turn::Right), None);
    }

    #[test]
    fn surprise_is_seeded() {
        let plan = crate::approachplan::build("KSFO", "I28R", Some("ARCHI")).unwrap();
        let a = Surprise::decide(42, &plan, 213.0);
        assert_eq!(a, Surprise::decide(42, &plan, 213.0));
        let all: Vec<Surprise> = (0..400).map(|s| Surprise::decide(s, &plan, 213.0)).collect();
        let go = all.iter().filter(|s| s.go).count();
        assert!((150..250).contains(&go), "{go} of 400 go around");
        // a called one between 150 ft over the minimums and 150 ft under the FAF's 1800.
        for s in &all {
            if let SurpriseAt::Called { above_ft } = s.at {
                assert!((150.0..=1800.0 - 213.0 - 150.0).contains(&above_ft), "{above_ft}");
            }
        }
        assert!(all.iter().any(|s| s.at == SurpriseAt::NotInSight) && all.iter().any(|s| matches!(s.at, SurpriseAt::Called { .. })));
        // a final too short for a call: at the minimums.
        assert!((0..50).all(|s| Surprise::decide(s, &plan, 1700.0).at == SurpriseAt::NotInSight));
    }

    #[test]
    fn faults_parse() {
        assert_eq!(Faults::parse("clean").unwrap(), Faults::default());
        let f = Faults::parse("low,fast").unwrap();
        assert!(f.low.is_some() && f.fast_final_kt > 0.0 && f.drift.is_none());
        assert!(Faults::parse("sleepy").is_err());
    }
}
