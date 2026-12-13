//! The debrief after a trainer flight: what was flown against what the
//! procedure asked, segment by segment, graded against stated tolerances.
//!
//! [`Recorder`] notes the flight twice a second while it is flown (inside the
//! flyer, in both modes); [`build`] turns that and the flight's events into a
//! [`Debrief`], plain data that serialises with serde (for the headless runs of
//! step 7). Nothing in it names the person flying, and nothing is stored.
//!
//! The tolerances, and where each comes from, are in [`tolerances`]: the FAA's
//! Instrument Rating – Airplane Airman Certification Standards (FAA-S-ACS-8C,
//! November 2023) where it gives one, otherwise the trainer's own figure, said
//! so. This is a practice measure, not a checkride.

use crate::approachcoach::{self as coach, Aircraft};
use crate::approachfly::{Entry, Event, GoAroundAt, Logged, Minimums, Phase, Progress, Stop};
use crate::approachhand::{Surprise, Unstable};
use crate::approachplan::{ApproachPlan, Segment};
use serde::{Deserialize, Serialize};

/// How often the flight is noted (s).
pub const SAMPLE_S: f64 = 0.5;

// ---------------------------------------------------------------- tolerances

/// Off a course before the final, or on the missed approach and in the hold:
/// three quarters of full scale (ACS "¾-scale deflection"), taking full scale
/// as 1 nm, a GPS's terminal scale (the trainer's assumption of the display).
pub const LATERAL_NM: f64 = 0.75;
/// Off the final course or the glidepath: three quarters of a two-dot-a-side
/// display's full scale (ACS IR.VI.A.S12, IR.VI.B.S12), the dots as the coach measures them.
pub const DOTS: f64 = 1.5;
/// Off the speed being flown (ACS ±10 kt) ...
pub const SPEED_KT: f64 = 10.0;
/// ... for longer than this (s): the trainer's, so a moment's excursion while configuring is not counted.
pub const SPEED_GRACE_S: f64 = 10.0;
/// A new speed to fly (a step of more than the tolerance) is not graded while the speed closes on
/// it at this rate or better (kt/s), for up to NEW_SPEED_S: the trainer's.
pub const CLOSING_KT_S: f64 = 0.2;
pub const NEW_SPEED_S: f64 = 90.0;
/// Off an altitude being held, the missed approach's or the hold's (ACS ±100 ft).
pub const ALT_FT: f64 = 100.0;
/// Under a published minimum altitude by more than this is a bust (ft): the trainer's
/// allowance for measuring a hand-flown level-off twice a second; the published figure allows none.
pub const FLOOR_ALLOWANCE_FT: f64 = 50.0;
/// The touchdown zone: the first 3000 ft of the runway (FAA Pilot/Controller Glossary), m.
pub const TDZ_M: f64 = 914.4;
/// A firm touchdown, ft/min, and off the centreline, m: the trainer's.
pub const SINK_FPM: f64 = 600.0;
pub const CENTRE_M: f64 = 10.0;
/// After a part begins (the turn onto it), lateral not graded for this long (s): the trainer's.
pub const SETTLE_S: f64 = 15.0;

/// One tolerance as the debrief shows it: what (a locale key), the figure, and where it comes from.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tolerance {
    pub what: String,
    pub limit: String,
    /// The document and its element ("FAA-S-ACS-8C IR.VI.A.S12"), or empty for the trainer's own.
    pub source: String,
}

/// The tolerances, with their sources.
pub fn tolerances() -> Vec<Tolerance> {
    let t = |what: &str, limit: String, source: &str| Tolerance { what: what.into(), limit, source: source.into() };
    vec![
        t("debrief.tol_course", format!("{LATERAL_NM} nm"), "FAA-S-ACS-8C IR.VI.A.S9, IR.III.B.S4"),
        t("debrief.tol_final", format!("{DOTS} dots"), "FAA-S-ACS-8C IR.VI.A.S12"),
        t("debrief.tol_path", format!("{DOTS} dots"), "FAA-S-ACS-8C IR.VI.B.S12"),
        t("debrief.tol_speed", format!("±{SPEED_KT} kt"), "FAA-S-ACS-8C IR.VI.A.S12, IR.VI.B.S12"),
        t("debrief.tol_speed_grace", format!("{SPEED_GRACE_S} s"), ""),
        t("debrief.tol_speed_new", format!("{CLOSING_KT_S} kt/s, {NEW_SPEED_S} s"), ""),
        t("debrief.tol_settle", format!("{SETTLE_S} s"), ""),
        t("debrief.tol_floor", format!("{FLOOR_ALLOWANCE_FT} ft"), ""),
        t("debrief.tol_mda", "+100/-0 ft".into(), "FAA-S-ACS-8C IR.VI.A.S12"),
        t("debrief.tol_da", String::new(), "FAA-S-ACS-8C IR.VI.B.S13"),
        t("debrief.tol_missed", format!("±{ALT_FT} ft, ±10 kt"), "FAA-S-ACS-8C IR.VI.C.S7"),
        t("debrief.tol_hold", format!("±{ALT_FT} ft, ±10 kt"), "FAA-S-ACS-8C IR.III.B.S4"),
        t("debrief.tol_entry", String::new(), "FAA-S-ACS-8C IR.III.B.S1; AIM 5-3-8"),
        t("debrief.tol_gates", "1000 ft / 500 ft".into(), "FSF ALAR Briefing Note 7.1"),
        t("debrief.tol_tdz", "3000 ft".into(), "FAA Pilot/Controller Glossary"),
        t("debrief.tol_touchdown", format!("{SINK_FPM} ft/min, {CENTRE_M} m"), ""),
    ]
}

// ---------------------------------------------------------------- the recording

/// The flight at one moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    pub t: f64,
    pub leg: usize,
    pub segment: Segment,
    pub phase: Phase,
    pub along_nm: f64,
    pub cross_nm: f64,
    pub alt_ft: f64,
    pub ias_kt: f64,
    pub vs_fpm: f64,
    /// The speed to be flying (kt) and the altitude flown to (ft).
    pub speed_kt: f64,
    pub target_ft: f64,
    pub floor_ft: Option<f64>,
    /// On the missed approach's part of the procedure (its restrictions are climbs).
    pub missed_window: bool,
    pub path_ft: Option<f64>,
    /// On the final: dots off the course, and off the path (+ above).
    pub lat_dots: Option<f64>,
    pub vert_dots: Option<f64>,
    pub on_ground: bool,
    pub hand: bool,
}

/// The flight as flown, noted every [`SAMPLE_S`].
#[derive(Clone, Debug, Default)]
pub struct Recorder {
    samples: Vec<Sample>,
    next_t: f64,
}

/// Enough for well over two hours.
const MAX_SAMPLES: usize = 20_000;

impl Recorder {
    pub fn due(&self, t: f64) -> bool {
        self.samples.is_empty() || t >= self.next_t
    }

    pub fn note(&mut self, t: f64, plan: &ApproachPlan, p: &Progress, ac: &Aircraft) {
        if self.samples.len() >= MAX_SAMPLES {
            return;
        }
        let final_seg = p.segment == Segment::Final;
        self.samples.push(Sample {
            t,
            leg: p.leg,
            segment: p.segment,
            phase: p.phase,
            along_nm: p.along_nm,
            cross_nm: p.cross_nm,
            alt_ft: ac.alt_ft,
            ias_kt: ac.ias_kt,
            vs_fpm: ac.vs_fpm,
            speed_kt: p.speed_kt,
            target_ft: p.target_ft,
            floor_ft: p.window.floor_ft,
            missed_window: p.window.missed,
            path_ft: p.path_ft,
            lat_dots: if final_seg { coach::lateral_dots(plan, p) } else { None },
            vert_dots: coach::vertical_dots(plan, p, ac).map(|v| v.1),
            on_ground: ac.on_ground,
            hand: p.hand,
        });
        self.next_t = t + SAMPLE_S;
    }

    pub fn samples(&self) -> &[Sample] {
        &self.samples
    }
}

// ---------------------------------------------------------------- the debrief

/// How a result sits against its tolerance.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Grade {
    Within,
    Outside,
    /// A bust that matters for safety: under a published minimum altitude, below the minimums, landing short.
    Serious,
}

/// What the pilot chose before the flight.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Choice {
    Land,
    Missed,
    /// The trainer decides, and does not say.
    Maybe,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum FlownBy {
    Autopilot,
    Pilot,
    /// The autopilot, then the pilot from this time (s).
    TakenOver { t: f64 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {
    Landed,
    /// The missed approach flown and a circuit of its hold.
    MissedAndHold,
    /// A missed approach with no hold flown to its end.
    MissedFlown,
    /// Gone around, the missed approach not flown to its end (its hold not flown round).
    Missed,
    /// Ended early: a crash, or the pilot left the flight.
    Abandoned,
    InProgress,
}

/// A part of the procedure as flown.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PartKind {
    /// A leg to a fix before the final approach fix.
    Leg,
    Final,
    Missed,
    Hold,
}

/// Something outside a tolerance.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Finding {
    /// Off the course, nm (most).
    OffCourse { nm: f64 },
    /// Off the final course, dots.
    OffCourseDots { dots: f64 },
    /// Off the glidepath, dots (+ above).
    OffPath { dots: f64 },
    /// Under a published minimum altitude.
    BelowFloor { by_ft: f64, floor_ft: f64 },
    /// Over a published maximum at its fix.
    AboveCeiling { fix: String, by_ft: f64, ceiling_ft: f64 },
    /// Under a published minimum at its fix (on the missed approach: the climb fell short).
    CrossedLow { fix: String, by_ft: f64, floor_ft: f64 },
    /// Off the speed (+ fast), and for how long at most, s.
    Speed { by_kt: f64, secs: f64 },
    /// Off the altitude being held (+ above).
    OffAltitude { by_ft: f64 },
}

impl Finding {
    pub fn grade(&self, missed: bool) -> Grade {
        match self {
            Finding::BelowFloor { .. } => Grade::Serious,
            Finding::CrossedLow { .. } if !missed => Grade::Serious,
            _ => Grade::Outside,
        }
    }
}

/// A fix crossed, and its restriction.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Crossing {
    pub fix: String,
    pub alt_ft: f64,
    pub ias_kt: f64,
    pub floor_ft: Option<f64>,
    pub ceiling_ft: Option<f64>,
    pub grade: Grade,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Part {
    pub kind: PartKind,
    /// The fix flown to (a leg), else empty.
    pub name: String,
    pub segment: Segment,
    pub t0: f64,
    pub t1: f64,
    pub hand: bool,
    pub xte_max_nm: f64,
    pub xte_rms_nm: f64,
    /// On the final: the most dots off the course, and off the path (signed).
    pub dots_max: Option<f64>,
    pub path_dots: Option<f64>,
    /// The least margin over a published minimum altitude (ft), if there was one.
    pub floor_margin_ft: Option<f64>,
    /// The worst speed off what was to be flown (kt, + fast).
    pub speed_dev_kt: f64,
    pub crossings: Vec<Crossing>,
    pub findings: Vec<Finding>,
    pub grade: Grade,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GateResult {
    pub height_ft: u32,
    pub ias_kt: f64,
    pub vs_fpm: f64,
    pub unstable: Vec<Unstable>,
    /// Not stabilized, and landed all the same.
    pub continued: bool,
    pub grade: Grade,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MinimumsResult {
    pub minimums: Minimums,
    pub reached: bool,
    /// The lowest on the final before the go-around or the landing (ft MSL).
    pub lowest_ft: Option<f64>,
    /// Under the MDA, or sinking well under the minimums after the go-around (the pilot flying).
    pub busted: bool,
    pub grade: Grade,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct GoAroundInfo {
    pub t: f64,
    pub alt_ft: f64,
    pub at: GoAroundAt,
    /// The lowest in the minute after it began (ft MSL).
    pub lowest_ft: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TouchdownResult {
    pub from_threshold_m: f64,
    pub off_centreline_m: f64,
    pub sink_fpm: f64,
    pub ias_kt: f64,
    pub short: bool,
    pub long: bool,
    pub firm: bool,
    pub off_centre: bool,
    pub grade: Grade,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HoldEntryResult {
    pub fix: String,
    pub expected: Entry,
    /// None: not recognised.
    pub flown: Option<Entry>,
    pub grade: Grade,
}

/// A point to mark on the profile.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mark {
    pub along_nm: f64,
    pub alt_ft: f64,
    pub grade: Grade,
}

/// The debrief: plain data.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Debrief {
    pub airport: String,
    pub approach: String,
    pub title: String,
    pub aircraft: String,
    pub choice: Choice,
    /// The surprise, told now.
    pub surprise: Option<Surprise>,
    pub flown_by: FlownBy,
    pub outcome: Outcome,
    pub duration_s: f64,
    pub minimums: MinimumsResult,
    pub go_around: Option<GoAroundInfo>,
    pub parts: Vec<Part>,
    pub gates: Vec<GateResult>,
    pub touchdown: Option<TouchdownResult>,
    pub hold_entry: Option<HoldEntryResult>,
    /// The profile flown: (along nm, ft), a point a second.
    pub profile: Vec<(f64, f64)>,
    pub marks: Vec<Mark>,
    /// The worst grade, and how many results were outside the tolerances, and serious.
    pub grade: Grade,
    pub outside: usize,
    pub serious: usize,
    pub tolerances: Vec<Tolerance>,
}

/// What the debrief is built from besides the recording.
pub struct Meta {
    pub aircraft: String,
    pub choice: Choice,
    pub surprise: Option<Surprise>,
    /// The flight was left before its end (a crash, or back to the menu).
    pub abandoned: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Key {
    Leg(usize),
    Final,
    Missed,
    Hold,
}

fn key(s: &Sample) -> Key {
    if matches!(s.phase, Phase::GoAround | Phase::Missed) || s.segment == Segment::Missed {
        Key::Missed
    } else if s.phase == Phase::Holding || s.segment == Segment::Hold {
        Key::Hold
    } else if s.segment == Segment::Final || s.phase == Phase::Landing {
        Key::Final
    } else {
        Key::Leg(s.leg)
    }
}

/// The debrief of a flight from its recording and its events.
pub fn build(plan: &ApproachPlan, minimums: Minimums, samples: &[Sample], events: &[Logged], meta: Meta) -> Debrief {
    let ev = |f: &dyn Fn(&Event) -> bool| events.iter().find(|e| f(&e.event));
    let air: Vec<&Sample> = samples.iter().filter(|s| !s.on_ground && !matches!(s.phase, Phase::Rollout | Phase::Done)).collect();
    // ---- the parts, in order
    let mut groups: Vec<(Key, Vec<&Sample>)> = Vec::new();
    for s in &air {
        let k = key(s);
        match groups.last_mut() {
            Some((g, v)) if *g == k => v.push(s),
            _ => groups.push((k, vec![s])),
        }
    }
    let ga_t = ev(&|e| matches!(e, Event::GoAround { .. })).map(|e| e.t);
    let missed_alt_t = ev(&|e| matches!(e, Event::MissedAltitude { .. })).map(|e| e.t);
    let mut marks = Vec::new();
    let mut parts: Vec<Part> = Vec::new();
    for (k, v) in &groups {
        let (t0, t1) = (v[0].t, v[v.len() - 1].t);
        let kind = match k {
            Key::Leg(_) => PartKind::Leg,
            Key::Final => PartKind::Final,
            Key::Missed => PartKind::Missed,
            Key::Hold => PartKind::Hold,
        };
        let name = match k {
            Key::Leg(l) => plan.legs.get(*l).and_then(|l| l.fix.clone()).unwrap_or_default(),
            _ => String::new(),
        };
        let missed = matches!(kind, PartKind::Missed | PartKind::Hold);
        let hand = v.iter().filter(|s| s.hand).count() * 2 >= v.len();
        let mut findings = Vec::new();
        // across: off the course once settled on it (the final by its dots, above the minimums).
        let settled: Vec<&&Sample> = v.iter().filter(|s| s.t - t0 >= SETTLE_S || kind == PartKind::Final).collect();
        let xte_max = settled.iter().map(|s| s.cross_nm.abs()).fold(0.0, f64::max);
        let xte_rms = if settled.is_empty() { 0.0 } else { (settled.iter().map(|s| s.cross_nm * s.cross_nm).sum::<f64>() / settled.len() as f64).sqrt() };
        let on_final: Vec<&&Sample> = v.iter().filter(|s| s.phase == Phase::Final && s.alt_ft > minimums.ft).collect();
        let dots_max = on_final.iter().filter_map(|s| s.lat_dots).reduce(f64::max);
        let path_dots = on_final.iter().filter_map(|s| s.vert_dots).reduce(|a, b| if b.abs() > a.abs() { b } else { a });
        if kind == PartKind::Final {
            if let Some(d) = dots_max.filter(|d| *d > DOTS) {
                findings.push(Finding::OffCourseDots { dots: d });
            }
        } else if xte_max > LATERAL_NM {
            findings.push(Finding::OffCourse { nm: xte_max });
        }
        // (graded on a real glidepath only: an advisory or derived angle is a guide down to an MDA)
        if let Some(d) = path_dots.filter(|d| d.abs() > DOTS && coach::guided_path(plan)) {
            findings.push(Finding::OffPath { dots: d });
            if let Some(s) = on_final.iter().find(|s| s.vert_dots == Some(d)) {
                marks.push(Mark { along_nm: s.along_nm, alt_ft: s.alt_ft, grade: Grade::Outside });
            }
        }
        // the published minimum altitudes.
        let floors = v.iter().filter(|s| !s.missed_window && matches!(s.phase, Phase::Inbound | Phase::Final)).filter_map(|s| s.floor_ft.map(|f| (s, s.alt_ft - f, f)));
        let worst = floors.min_by(|a, b| a.1.total_cmp(&b.1));
        let floor_margin = worst.map(|w| w.1);
        if let Some((s, m, f)) = worst.filter(|w| w.1 < -FLOOR_ALLOWANCE_FT) {
            findings.push(Finding::BelowFloor { by_ft: -m, floor_ft: f });
            marks.push(Mark { along_nm: s.along_nm, alt_ft: s.alt_ft, grade: Grade::Serious });
        }
        // the speed: off by more than the tolerance for longer than the grace.
        // (not while it is being changed to a new speed: off it, and closing on it at CLOSING_KT_S or better)
        let (mut run, mut longest, mut worst_kt, mut since) = (0.0f64, 0.0f64, 0.0f64, None::<f64>);
        let (mut prev, mut new_at): (Option<&Sample>, f64) = (None, f64::NEG_INFINITY);
        for s in v.iter().copied().filter(|s| matches!(s.phase, Phase::Inbound | Phase::Final | Phase::Missed | Phase::Holding)) {
            let dev = s.ias_kt - s.speed_kt;
            if prev.is_none_or(|q| (s.speed_kt - q.speed_kt).abs() > SPEED_KT) {
                new_at = s.t;
            }
            let closing = s.t - new_at < NEW_SPEED_S && prev.filter(|q| s.t > q.t).is_some_and(|q| -(s.ias_kt - q.ias_kt) / (s.t - q.t) * dev.signum() >= CLOSING_KT_S);
            prev = Some(s);
            let after_ga = ga_t.is_some_and(|g| s.t >= g && s.t - g < 30.0);
            if dev.abs() > SPEED_KT && !closing && !after_ga && !(s.phase == Phase::Final && s.alt_ft <= minimums.ft) {
                let start = *since.get_or_insert(s.t);
                run = s.t - start;
                longest = longest.max(run);
                if dev.abs() > worst_kt.abs() {
                    worst_kt = dev;
                }
            } else {
                since = None;
                run = 0.0;
            }
        }
        let _ = run;
        if longest > SPEED_GRACE_S {
            findings.push(Finding::Speed { by_kt: worst_kt, secs: longest });
        }
        // the missed approach's altitude, and the hold's, once there.
        if missed {
            let from = missed_alt_t.unwrap_or(f64::INFINITY);
            let off = v.iter().filter(|s| s.t >= from).map(|s| s.alt_ft - s.target_ft).reduce(|a, b| if b.abs() > a.abs() { b } else { a });
            if let Some(o) = off.filter(|o| o.abs() > ALT_FT) {
                findings.push(Finding::OffAltitude { by_ft: o });
            }
        }
        // the fixes crossed in this part, against their restrictions.
        let legs: Vec<usize> = {
            let mut l: Vec<usize> = v.iter().map(|s| s.leg).collect();
            l.dedup();
            l
        };
        let mut crossings = Vec::new();
        for e in events.iter().filter(|e| e.t >= t0 - 1.0 && e.t <= t1 + 1.0) {
            let Event::FixCrossed { leg, fix, alt_ft, ias_kt } = &e.event else { continue };
            if !legs.contains(leg) || parts.iter().any(|p| p.crossings.iter().any(|c| c.fix == *fix && (c.alt_ft - alt_ft).abs() < 1e-6)) {
                continue;
            }
            let rule = plan.legs.get(*leg).and_then(|l| l.alt).map(|a| a.rule);
            let (floor, ceiling) = (rule.and_then(|r| r.floor()), rule.and_then(|r| r.ceiling()));
            let mut grade = Grade::Within;
            // (on the missed approach the altitude is the one to climb to, not a crossing
            // restriction: shown against the crossing, not graded)
            if let Some(f) = floor.filter(|f| !missed && alt_ft < &(f - FLOOR_ALLOWANCE_FT)) {
                let fd = Finding::CrossedLow { fix: fix.clone(), by_ft: f - alt_ft, floor_ft: f };
                grade = fd.grade(missed);
                findings.push(fd);
                if !missed {
                    marks.push(Mark { along_nm: plan.fix_along_nm(*leg).unwrap_or(0.0), alt_ft: *alt_ft, grade });
                }
            }
            if let Some(c) = ceiling.filter(|c| alt_ft > &(c + ALT_FT)) {
                findings.push(Finding::AboveCeiling { fix: fix.clone(), by_ft: alt_ft - c, ceiling_ft: c });
                grade = grade.max(Grade::Outside);
                marks.push(Mark { along_nm: plan.fix_along_nm(*leg).unwrap_or(0.0), alt_ft: *alt_ft, grade: Grade::Outside });
            }
            crossings.push(Crossing { fix: fix.clone(), alt_ft: *alt_ft, ias_kt: *ias_kt, floor_ft: floor, ceiling_ft: ceiling, grade });
        }
        let grade = findings.iter().map(|f| f.grade(missed)).max().unwrap_or(Grade::Within);
        let segment = v[0].segment;
        parts.push(Part {
            kind,
            name,
            segment,
            t0,
            t1,
            hand,
            xte_max_nm: xte_max,
            xte_rms_nm: xte_rms,
            dots_max,
            path_dots,
            floor_margin_ft: floor_margin,
            speed_dev_kt: worst_kt,
            crossings,
            findings,
            grade,
        });
    }
    // ---- the gates
    let landed = events.iter().any(|e| matches!(e.event, Event::Touchdown { .. }));
    let gates: Vec<GateResult> = events.iter().filter_map(|e| match &e.event {
        Event::Gate { height_ft, ias_kt, vs_fpm, unstable } => {
            let went = ga_t.is_some_and(|g| g >= e.t);
            let continued = !unstable.is_empty() && landed && !went;
            let grade = if continued { Grade::Serious } else if unstable.is_empty() { Grade::Within } else { Grade::Outside };
            Some(GateResult { height_ft: *height_ft, ias_kt: *ias_kt, vs_fpm: *vs_fpm, unstable: unstable.clone(), continued, grade })
        }
        _ => None,
    }).collect();
    // ---- the minimums
    let busted = events.iter().any(|e| matches!(e.event, Event::BelowMinimums { .. }));
    let lowest = air.iter().filter(|s| s.phase == Phase::Final).map(|s| s.alt_ft).reduce(f64::min);
    if busted {
        if let Some(s) = air.iter().filter(|s| matches!(s.phase, Phase::Final | Phase::GoAround)).min_by(|a, b| a.alt_ft.total_cmp(&b.alt_ft)) {
            marks.push(Mark { along_nm: s.along_nm, alt_ft: s.alt_ft, grade: Grade::Serious });
        }
    }
    let mins = MinimumsResult {
        minimums,
        reached: events.iter().any(|e| matches!(e.event, Event::MinimumsReached { .. })),
        lowest_ft: lowest,
        busted,
        grade: if busted { Grade::Serious } else { Grade::Within },
    };
    let go_around = events.iter().find_map(|e| match e.event {
        Event::GoAround { alt_ft, at } => {
            let low = air.iter().filter(|s| s.t >= e.t && s.t < e.t + 60.0).map(|s| s.alt_ft).fold(alt_ft, f64::min);
            Some(GoAroundInfo { t: e.t, alt_ft, at, lowest_ft: low })
        }
        _ => None,
    });
    // ---- the touchdown
    let touchdown = events.iter().find_map(|e| match e.event {
        Event::Touchdown { sink_fpm, ias_kt, from_threshold_m, off_centreline_m } => {
            let short = from_threshold_m < 0.0;
            let long = from_threshold_m > TDZ_M;
            let firm = sink_fpm > SINK_FPM;
            let off_centre = off_centreline_m.abs() > CENTRE_M;
            let grade = if short { Grade::Serious } else if long || firm || off_centre { Grade::Outside } else { Grade::Within };
            Some(TouchdownResult { from_threshold_m, off_centreline_m, sink_fpm, ias_kt, short, long, firm, off_centre, grade })
        }
        _ => None,
    });
    // ---- the hold's entry: as the pilot flew it, or as the autopilot did (the one called for).
    let hold_entry = events.iter().find_map(|e| match &e.event {
        Event::HoldEntryFlown { fix, expected, flown } => Some(HoldEntryResult { fix: fix.clone(), expected: *expected, flown: *flown, grade: if *flown == Some(*expected) { Grade::Within } else { Grade::Outside } }),
        _ => None,
    }).or_else(|| {
        let hand_hold = air.iter().any(|s| s.phase == Phase::Holding && s.hand);
        events.iter().find_map(|e| match &e.event {
            Event::HoldEntered { fix, entry } if !hand_hold && ga_t.is_some_and(|g| e.t >= g) => Some(HoldEntryResult { fix: fix.clone(), expected: *entry, flown: Some(*entry), grade: Grade::Within }),
            _ => None,
        })
    });
    // ---- who flew, how it ended
    let taken = events.iter().find(|e| matches!(e.event, Event::HandedOver(Stop::Pilot) | Event::HandedOver(Stop::Autopilot(_))));
    let flown_by = match (air.first().is_some_and(|s| s.hand), taken) {
        (true, _) => FlownBy::Pilot,
        (false, Some(e)) => FlownBy::TakenOver { t: e.t },
        (false, None) => FlownBy::Autopilot,
    };
    let held = ga_t.is_some_and(|g| events.iter().any(|e| e.t > g && matches!(e.event, Event::HoldCircuit { n, .. } if n >= 1)));
    let outcome = if landed {
        Outcome::Landed
    } else if held {
        Outcome::MissedAndHold
    } else if ga_t.is_some_and(|g| events.iter().any(|e| e.t >= g && e.event == Event::MissedComplete)) {
        Outcome::MissedFlown
    } else if meta.abandoned {
        Outcome::Abandoned
    } else if ga_t.is_some() {
        Outcome::Missed
    } else {
        Outcome::InProgress
    };
    // ---- the profile, a point a second
    let profile: Vec<(f64, f64)> = air.iter().step_by((1.0 / SAMPLE_S) as usize).map(|s| (s.along_nm, s.alt_ft)).collect();
    // ---- the overall result
    let grades: Vec<Grade> = parts.iter().flat_map(|p| p.findings.iter().map(move |f| f.grade(matches!(p.kind, PartKind::Missed | PartKind::Hold))))
        .chain(gates.iter().map(|g| g.grade))
        .chain(std::iter::once(mins.grade))
        .chain(touchdown.iter().map(|t| t.grade))
        .chain(hold_entry.iter().map(|h| h.grade))
        .collect();
    let outside = grades.iter().filter(|g| **g == Grade::Outside).count();
    let serious = grades.iter().filter(|g| **g == Grade::Serious).count();
    let grade = grades.iter().copied().max().unwrap_or(Grade::Within);
    Debrief {
        airport: plan.airport.clone(),
        approach: plan.name.clone(),
        title: plan.title.clone(),
        aircraft: meta.aircraft,
        choice: meta.choice,
        surprise: meta.surprise,
        flown_by,
        outcome,
        duration_s: samples.last().map_or(0.0, |s| s.t),
        minimums: mins,
        go_around,
        parts,
        gates,
        touchdown,
        hold_entry,
        profile,
        marks,
        grade,
        outside,
        serious,
        tolerances: tolerances(),
    }
}

// ---------------------------------------------------------------- shown

use crate::i18n::{t, tr};

fn ft(x: f64) -> String {
    format!("{:.0} ft", x)
}

fn kt(x: f64) -> String {
    format!("{:.0} kt", x)
}

/// Signed, and never "-0" or "+0".
fn signed(x: f64, unit: &str) -> String {
    let r = x.round();
    if r == 0.0 { format!("0 {unit}") } else { format!("{r:+.0} {unit}") }
}

fn grade_colour(g: Grade) -> egui::Color32 {
    match g {
        Grade::Within => crate::menu::OK,
        Grade::Outside => crate::menu::ACCENT,
        Grade::Serious => crate::menu::BAD,
    }
}

fn grade_word(g: Grade) -> &'static str {
    match g {
        Grade::Within => tr("debrief.grade_within"),
        Grade::Outside => tr("debrief.grade_outside"),
        Grade::Serious => tr("debrief.grade_serious"),
    }
}

fn entry_word(e: Entry) -> &'static str {
    match e {
        Entry::Direct => tr("debrief.entry_direct"),
        Entry::Teardrop => tr("debrief.entry_teardrop"),
        Entry::Parallel => tr("debrief.entry_parallel"),
    }
}

fn why_word(at: GoAroundAt) -> &'static str {
    match at {
        GoAroundAt::Minimums => tr("debrief.why_minimums"),
        GoAroundAt::MissedApproachPoint => tr("debrief.why_map"),
        GoAroundAt::NoLanding => tr("debrief.why_no_landing"),
        GoAroundAt::NotInSight => tr("debrief.why_not_in_sight"),
        GoAroundAt::Instructor => tr("debrief.why_instructor"),
        GoAroundAt::Unstable => tr("debrief.why_unstable"),
        GoAroundAt::Pilot => tr("debrief.why_pilot"),
    }
}

fn unstable_text(u: &Unstable) -> String {
    match *u {
        Unstable::High(f) => t!("debrief.unst_high", ft = ft(f)),
        Unstable::Low(f) => t!("debrief.unst_low", ft = ft(f)),
        Unstable::Course(nm) => t!("debrief.unst_course", nm = format!("{nm:.2} nm")),
        Unstable::Fast(k, max) => t!("debrief.unst_fast", kt = kt(k), max = kt(max)),
        Unstable::Slow(k, vref) => t!("debrief.unst_slow", kt = kt(k), vref = kt(vref)),
        Unstable::Config => tr("debrief.unst_config").to_string(),
        Unstable::Sink(fpm) => t!("debrief.unst_sink", fpm = format!("{fpm:.0}")),
    }
}

/// A finding, as the debrief says it.
pub fn finding_text(f: &Finding) -> String {
    match f {
        Finding::OffCourse { nm } => t!("debrief.f_off_course", nm = format!("{nm:.2} nm"), tol = format!("{LATERAL_NM} nm")),
        Finding::OffCourseDots { dots } => t!("debrief.f_off_dots", dots = format!("{dots:.1}"), tol = format!("{DOTS}")),
        Finding::OffPath { dots } => {
            let side = if *dots > 0.0 { tr("debrief.above") } else { tr("debrief.below") };
            t!("debrief.f_off_path", dots = format!("{:.1}", dots.abs()), side = side, tol = format!("{DOTS}"))
        }
        Finding::BelowFloor { by_ft, floor_ft } => t!("debrief.f_below_floor", ft = ft(*by_ft), floor = ft(*floor_ft)),
        Finding::AboveCeiling { fix, by_ft, ceiling_ft } => t!("debrief.f_above_ceiling", fix = fix.as_str(), ft = ft(*by_ft), alt = ft(*ceiling_ft)),
        Finding::CrossedLow { fix, by_ft, floor_ft } => t!("debrief.f_crossed_low", fix = fix.as_str(), ft = ft(*by_ft), alt = ft(*floor_ft)),
        Finding::Speed { by_kt, secs } => {
            let side = if *by_kt > 0.0 { tr("debrief.fast") } else { tr("debrief.slow") };
            t!("debrief.f_speed", kt = kt(by_kt.abs()), side = side, s = format!("{secs:.0}"), tol = kt(SPEED_KT))
        }
        Finding::OffAltitude { by_ft } => {
            let side = if *by_ft > 0.0 { tr("debrief.above") } else { tr("debrief.below") };
            t!("debrief.f_off_alt", ft = ft(by_ft.abs()), side = side, tol = ft(ALT_FT))
        }
    }
}

fn part_title(p: &Part) -> String {
    match p.kind {
        PartKind::Leg if p.name.is_empty() => tr("debrief.part_leg_unnamed").to_string(),
        PartKind::Leg => t!("debrief.part_leg", fix = p.name.as_str()),
        PartKind::Final => tr("debrief.part_final").to_string(),
        PartKind::Missed => tr("debrief.part_missed").to_string(),
        PartKind::Hold => tr("debrief.part_hold").to_string(),
    }
}

/// The overall result in a line.
pub fn overall_text(d: &Debrief) -> String {
    match d.grade {
        Grade::Within => tr("debrief.overall_within").to_string(),
        Grade::Outside => t!("debrief.overall_outside", n = d.outside),
        Grade::Serious => t!("debrief.overall_serious", n = d.serious, m = d.outside),
    }
}

/// What the debrief page asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    FlyAgain,
    Back,
    /// "Save as video" (approachvideo.rs)
    Video,
}

/// The debrief, drawn: the result, the profile, segment by segment, the tolerances.
pub fn panel(ui: &mut egui::Ui, d: &Debrief, plan: &ApproachPlan) -> Option<Act> {
    use crate::menu;
    use egui::{Color32, RichText};
    let mut act = None;
    let label = |ui: &mut egui::Ui, s: String, font: egui::FontId, c: Color32| {
        ui.add(egui::Label::new(RichText::new(s).font(font).color(c)).wrap());
    };
    ui.label(RichText::new(tr("debrief.title")).font(menu::page_title()).color(Color32::WHITE));
    let who = match d.flown_by {
        FlownBy::Autopilot => tr("debrief.flown_autopilot").to_string(),
        FlownBy::Pilot => tr("debrief.flown_pilot").to_string(),
        FlownBy::TakenOver { t } => t!("debrief.flown_taken", t = format!("{}:{:02}", (t / 60.0) as u32, (t % 60.0) as u32)),
    };
    let outcome = match d.outcome {
        Outcome::Landed => tr("debrief.out_landed"),
        Outcome::MissedAndHold => tr("debrief.out_held"),
        Outcome::MissedFlown => tr("debrief.out_missed_flown"),
        Outcome::Missed => tr("debrief.out_missed"),
        Outcome::Abandoned => tr("debrief.out_abandoned"),
        Outcome::InProgress => tr("debrief.out_progress"),
    };
    label(ui, format!("{} · {} · {} · {} · {}", d.title, d.airport, d.aircraft, who, outcome), menu::caption(), menu::DIM);
    ui.add_space(6.0);
    label(ui, overall_text(d), menu::medium(18.0), grade_colour(d.grade));
    label(ui, tr("debrief.not_checkride").to_string(), menu::caption(), menu::DIM);
    if let Some(s) = d.surprise.filter(|_| d.choice == Choice::Maybe) {
        let line = match (s.go, s.at) {
            (false, _) => tr("debrief.surprise_none").to_string(),
            (true, crate::approachhand::SurpriseAt::NotInSight) => tr("debrief.surprise_sight").to_string(),
            (true, crate::approachhand::SurpriseAt::Called { above_ft }) => t!("debrief.surprise_called", ft = ft(above_ft)),
        };
        label(ui, line, menu::caption(), menu::LINK);
    }
    ui.add_space(6.0);
    // the profile flown over the plate's, the busts marked.
    let (w, h) = (ui.available_width(), 120.0f32);
    let (r, _) = ui.allocate_exact_size(egui::vec2(w, h), egui::Sense::hover());
    let mut v = crate::approachview::strip(plan, None, &d.profile, &d.minimums.minimums, w, h);
    v.marks = d.marks.iter().map(|m| (v.at(m.along_nm, m.alt_ft), m.grade == Grade::Serious)).collect();
    ui.painter().rect_filled(r, 6.0, Color32::from_black_alpha(90));
    crate::approachview::draw_strip(ui.painter(), r, &v);
    ui.add_space(4.0);
    let foot = 56.0;
    egui::ScrollArea::vertical().id_salt("debrief_scroll").auto_shrink([false, true]).max_height((ui.available_height() - foot).max(80.0)).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 3.0;
        for p in &d.parts {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(part_title(p)).font(menu::semibold(14.0)).color(menu::TEXT));
                if !p.hand {
                    ui.label(RichText::new(tr("debrief.by_autopilot")).font(menu::caption()).color(menu::DIM));
                }
                menu::at_right(ui, ("debrief_grade", p.t0 as i64), |ui| {
                    ui.label(RichText::new(grade_word(p.grade)).font(menu::semibold(12.0)).color(grade_colour(p.grade)));
                });
            });
            let mut facts: Vec<String> = Vec::new();
            match (p.kind, p.dots_max) {
                (PartKind::Final, Some(dm)) => facts.push(t!("debrief.m_dots", dots = format!("{dm:.1}"))),
                _ => facts.push(t!("debrief.m_course", max = format!("{:.2} nm", p.xte_max_nm), rms = format!("{:.2} nm", p.xte_rms_nm))),
            }
            if let Some(pd) = p.path_dots {
                facts.push(t!("debrief.m_path", dots = format!("{:.1}", pd.abs()), side = if pd > 0.0 { tr("debrief.above") } else { tr("debrief.below") }));
            }
            if let Some(m) = p.floor_margin_ft {
                facts.push(t!("debrief.m_floor", ft = signed(m, "ft")));
            }
            facts.push(t!("debrief.m_speed", kt = signed(p.speed_dev_kt, "kt")));
            label(ui, facts.join(" · "), menu::caption(), menu::DIM);
            for c in &p.crossings {
                let rule = match (c.floor_ft, c.ceiling_ft) {
                    (Some(a), Some(b)) if (a - b).abs() < 1.0 => t!("debrief.rule_at", ft = ft(a)),
                    (Some(a), Some(b)) => t!("debrief.rule_between", lo = ft(a), hi = ft(b)),
                    (Some(a), None) => t!("debrief.rule_above", ft = ft(a)),
                    (None, Some(b)) => t!("debrief.rule_below", ft = ft(b)),
                    (None, None) => String::new(),
                };
                let line = if rule.is_empty() { t!("debrief.crossing", fix = c.fix.as_str(), alt = ft(c.alt_ft), kt = kt(c.ias_kt)) } else { t!("debrief.crossing_rule", fix = c.fix.as_str(), alt = ft(c.alt_ft), kt = kt(c.ias_kt), rule = rule) };
                label(ui, line, menu::caption(), if c.grade == Grade::Within { menu::DIM } else { grade_colour(c.grade) });
            }
            let missed = matches!(p.kind, PartKind::Missed | PartKind::Hold);
            for f in &p.findings {
                if matches!(f, Finding::CrossedLow { .. } | Finding::AboveCeiling { .. }) {
                    continue;
                }
                label(ui, finding_text(f), menu::label(), grade_colour(f.grade(missed)));
            }
        }
        // the gates, the minimums, the go-around, the touchdown, the hold's entry.
        if !d.gates.is_empty() {
            ui.add_space(6.0);
            ui.label(RichText::new(tr("debrief.gates")).font(menu::semibold(14.0)).color(menu::TEXT));
            for g in &d.gates {
                let line = if g.unstable.is_empty() {
                    t!("debrief.gate_ok", h = g.height_ft, kt = kt(g.ias_kt), fpm = format!("{:.0}", (-g.vs_fpm).max(0.0)))
                } else {
                    t!("debrief.gate_bad", h = g.height_ft, what = g.unstable.iter().map(unstable_text).collect::<Vec<_>>().join(", "))
                };
                label(ui, line, menu::label(), grade_colour(g.grade));
                if g.continued {
                    label(ui, tr("debrief.gate_continued").to_string(), menu::caption(), grade_colour(g.grade));
                }
            }
        }
        ui.add_space(6.0);
        ui.label(RichText::new(tr("debrief.minimums")).font(menu::semibold(14.0)).color(menu::TEXT));
        let m = &d.minimums;
        let kind = if m.minimums.kind == crate::approachfly::MinimumsKind::Decision { "DA" } else { "MDA" };
        let mut line = format!("{kind} {}", ft(m.minimums.ft));
        if m.minimums.source == crate::approachfly::MinimumsSource::TrainerDefault {
            line = t!("debrief.mins_default", mins = line);
        }
        if let Some(l) = m.lowest_ft {
            line += " · ";
            line += &t!("debrief.mins_lowest", ft = ft(l));
        }
        label(ui, line, menu::label(), menu::TEXT);
        if m.busted {
            label(ui, tr("debrief.mins_bust").to_string(), menu::label(), grade_colour(Grade::Serious));
        } else if m.reached {
            label(ui, tr("debrief.mins_ok").to_string(), menu::caption(), menu::OK);
        }
        if let Some(g) = d.go_around {
            label(ui, t!("debrief.ga", ft = ft(g.alt_ft), why = why_word(g.at), low = ft(g.lowest_ft)), menu::label(), menu::TEXT);
        }
        if let Some(td) = &d.touchdown {
            ui.add_space(6.0);
            ui.label(RichText::new(tr("debrief.touchdown")).font(menu::semibold(14.0)).color(menu::TEXT));
            let side = if td.off_centreline_m > 0.0 { tr("debrief.right") } else { tr("debrief.left") };
            label(ui, t!("debrief.td_line", m = format!("{:.0}", td.from_threshold_m), off = format!("{:.1}", td.off_centreline_m.abs()), side = side, fpm = format!("{:.0}", td.sink_fpm), kt = kt(td.ias_kt)), menu::label(), grade_colour(td.grade));
            let mut notes = Vec::new();
            if td.short {
                notes.push(tr("debrief.td_short").to_string());
            }
            if td.long {
                notes.push(tr("debrief.td_long").to_string());
            }
            if td.firm {
                notes.push(t!("debrief.td_firm", fpm = SINK_FPM));
            }
            if td.off_centre {
                notes.push(t!("debrief.td_off", m = CENTRE_M));
            }
            for n in notes {
                label(ui, n, menu::caption(), grade_colour(td.grade));
            }
        }
        if let Some(e) = &d.hold_entry {
            ui.add_space(6.0);
            let line = match e.flown {
                Some(f) if f == e.expected => t!("debrief.entry_ok", fix = e.fix.as_str(), entry = entry_word(f)),
                Some(f) => t!("debrief.entry_other", fix = e.fix.as_str(), flown = entry_word(f), entry = entry_word(e.expected)),
                None => t!("debrief.entry_unknown", fix = e.fix.as_str(), entry = entry_word(e.expected)),
            };
            label(ui, line, menu::label(), grade_colour(e.grade));
        }
        // the tolerances and where they come from.
        ui.add_space(8.0);
        egui::CollapsingHeader::new(RichText::new(tr("debrief.tolerances")).font(menu::semibold(13.0)).color(menu::TEXT)).id_salt("debrief_tol").show(ui, |ui| {
            for tl in &d.tolerances {
                let src = if tl.source.is_empty() { tr("debrief.src_trainer").to_string() } else { tl.source.clone() };
                let lim = if tl.limit.is_empty() { String::new() } else { format!(" {}", tl.limit) };
                label(ui, format!("{}{lim} — {src}", tr(&tl.what)), menu::caption(), menu::DIM);
            }
        });
    });
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        if menu::button(ui, tr("debrief.fly_again")).clicked() {
            act = Some(Act::FlyAgain);
        }
        if menu::button(ui, tr("debrief.back")).clicked() {
            act = Some(Act::Back);
        }
        if menu::button(ui, tr("video.save")).clicked() {
            act = Some(Act::Video);
        }
    });
    act
}

// ---------------------------------------------------------------- in the game

impl crate::Game {
    /// The trainer flight's debrief as it stands, built now.
    pub(crate) fn trainer_debrief(&mut self, abandoned: bool) {
        let name = self.spec.name.to_string();
        let Some(ses) = self.trainer.as_mut() else { return };
        let f = &ses.flyer;
        let choice = if ses.setup.surprise.is_some() {
            Choice::Maybe
        } else if ses.setup.ending == crate::approachfly::Ending::Missed {
            Choice::Missed
        } else {
            Choice::Land
        };
        let meta = Meta { aircraft: name, choice, surprise: f.surprise(), abandoned };
        let d = build(&f.plan, f.minimums, f.recorder().samples(), f.events(), meta);
        log::info!("approach debrief: {} ({:?}, {} outside, {} serious)", overall_text(&d), d.outcome, d.outside, d.serious);
        ses.debrief = Some(d);
    }

    /// Whether the trainer flight has come to its end: stopped on the runway, once
    /// round the missed approach's hold, the missed approach flown to its end where
    /// it has no hold, or crashed. Its debrief then, opened (paused) unless the
    /// flight is a scripted one.
    pub(crate) fn trainer_end_check(&mut self) {
        let crashed = self.crashed;
        let Some(ses) = self.trainer.as_ref() else { return };
        if ses.ended {
            return;
        }
        if !(ses.flyer.flown_to_end() || crashed) {
            return;
        }
        let auto = ses.debrief_auto && !crashed;
        self.trainer_debrief(crashed);
        if let Some(ses) = self.trainer.as_mut() {
            ses.ended = true;
        }
        if auto {
            self.set_pause_menu(true);
            self.pause_page = crate::menu::Page::Debrief;
        }
    }

    /// The debrief page in the pause menu. Its own: fly again, or back to the approaches.
    pub(crate) fn debrief_panel(&mut self, ui: &mut egui::Ui) {
        let Some(ses) = self.trainer.as_ref() else { return };
        if ses.debrief.is_none() {
            self.trainer_debrief(false);
        }
        let Some(ses) = self.trainer.as_ref() else { return };
        let Some(d) = ses.debrief.as_ref() else { return };
        match panel(ui, d, &ses.flyer.plan) {
            Some(Act::FlyAgain) => self.trainer_fly_again(),
            Some(Act::Video) => self.trainer_ui.video.open = true,
            Some(Act::Back) => {
                self.to_globe();
                self.menu.screen = crate::menu::Screen::Activities;
                self.activity_tab = 3;
                self.pad_home = true;
            }
            None => {}
        }
        self.video_window(ui.ctx(), crate::approachvideo::From::Flight);
    }

    /// The same flight again, from the start (a "maybe" decided afresh).
    pub(crate) fn trainer_fly_again(&mut self) {
        let Some(ses) = self.trainer.take() else { return };
        let mut setup = ses.setup.clone();
        if setup.surprise.is_some() {
            setup.surprise = Some(crate::approachhand::clock_seed());
        }
        setup.skip_secs = 0.0;
        setup.brief_page = 0;
        self.set_pause_menu(false);
        self.pending_trainer = Some(setup);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::approachcoach::{aircraft_of, Coach, Id, Tick};
    use crate::approachfly::tests::{fly_as, Case};
    use crate::approachfly::{Ending, Flyer};
    use crate::approachhand::{Faults, SurpriseAt};

    struct Flown {
        fl: Flyer,
        coach: Coach,
        d: Debrief,
    }

    /// A flight with the coach along, by the autopilot or a scripted student, and its debrief.
    fn flown(c: Case, secs: f64, student: Option<&str>, surprise: Option<u64>) -> Flown {
        let mut coach: Option<Coach> = None;
        let hand = student.is_some();
        let choice = if surprise.is_some() { Choice::Maybe } else if c.ending == Ending::Missed { Choice::Missed } else { Choice::Land };
        let run = fly_as(c, secs, student.map(|f| Faults::parse(f).unwrap()), surprise, |fl, p| {
            let co = coach.get_or_insert_with(|| {
                let c = Coach::new(&fl.plan, &fl.schedule, fl.minimums);
                if hand { c.hand() } else { c }
            });
            let prog = fl.progress();
            co.step(&Tick { t: fl.time(), progress: &prog, events: fl.events(), ac: aircraft_of(p) });
        });
        let fl = run.fl;
        let d = build(&fl.plan, fl.minimums, fl.recorder().samples(), fl.events(), Meta { aircraft: "test".into(), choice, surprise: fl.surprise(), abandoned: false });
        let coach = coach.unwrap();
        println!("######## {} ({:?}): {}", run.name, d.outcome, overall_text(&d));
        for s in coach.log() {
            println!("  {:6.1} {:?}: {}", s.shown_t, s.callout.id, s.text);
        }
        for p in &d.parts {
            println!("  part {:?} {} {:.0}-{:.0} hand {} xte {:.2}/{:.2} dots {:?} path {:?} floor {:?} speed {:+.0} {:?}", p.kind, p.name, p.t0, p.t1, p.hand, p.xte_max_nm, p.xte_rms_nm, p.dots_max, p.path_dots, p.floor_margin_ft, p.speed_dev_kt, p.grade);
            for f in &p.findings {
                println!("      {:?}: {}", f.grade(matches!(p.kind, PartKind::Missed | PartKind::Hold)), finding_text(f));
            }
        }
        if std::env::var("DEBRIEF_TRACE").is_ok() { for s in fl.recorder().samples().iter().step_by(20) { println!("    s {:.0} {:?} {:?} ias {:.0} want {:.0} alt {:.0} cross {:.2} path {:?} dots {:?} along {:.2}", s.t, s.segment, s.phase, s.ias_kt, s.speed_kt, s.alt_ft, s.cross_nm, s.path_ft, s.vert_dots, s.along_nm); } }
        println!("  gates {:?}\n  minimums {:?}\n  go-around {:?}\n  touchdown {:?}\n  hold entry {:?}", d.gates, d.minimums, d.go_around, d.touchdown, d.hold_entry);
        Flown { fl, coach, d }
    }

    fn shown(f: &Flown, id: Id) -> bool {
        f.coach.log().iter().any(|s| s.callout.id == id)
    }

    /// The autopilot's flights come out clean: within every tolerance, landing and missed approach alike.
    #[test]
    fn autopilot_flights_debrief_clean() {
        let f = flown(Case { apt: "KSFO", app: "I28R", trans: Some("ARCHI"), key: "c172", ending: Ending::Land, minimums: None, wind: None }, 3600.0, None, None);
        assert_eq!((f.d.grade, f.d.outcome, f.d.flown_by), (Grade::Within, Outcome::Landed, FlownBy::Autopilot), "{}", overall_text(&f.d));
        assert!(f.d.touchdown.as_ref().is_some_and(|t| t.grade == Grade::Within));
        assert!(f.d.gates.len() == 2 && f.d.gates.iter().all(|g| g.unstable.is_empty()));
        assert!(f.d.parts.iter().any(|p| p.kind == PartKind::Final) && f.d.parts.iter().filter(|p| p.kind == PartKind::Leg).count() >= 3);
        let f = flown(Case { apt: "KMRY", app: "R28LY", trans: Some("SNS"), key: "c172", ending: Ending::Missed, minimums: None, wind: None }, 4000.0, None, None);
        assert_eq!((f.d.grade, f.d.outcome), (Grade::Within, Outcome::MissedAndHold), "{}", overall_text(&f.d));
        assert!(f.d.hold_entry.as_ref().is_some_and(|h| h.grade == Grade::Within));
        // (an MDA flown level to the missed approach point)
        assert!(f.d.go_around.is_some_and(|g| g.at == GoAroundAt::MissedApproachPoint), "{:?}", f.d.go_around);
        // plain data, for the headless runs: the same after a trip through JSON.
        // (serde_json reads a float back to within a unit in the last place)
        let j = serde_json::to_string(&f.d).unwrap();
        let back = serde_json::from_str::<Debrief>(&j).unwrap();
        assert_eq!((back.grade, back.outcome, back.parts.len(), back.gates.len(), back.profile.len(), back.tolerances.len()), (f.d.grade, f.d.outcome, f.d.parts.len(), f.d.gates.len(), f.d.profile.len(), f.d.tolerances.len()));
        assert!(back.parts.iter().zip(&f.d.parts).all(|(a, b)| a.kind == b.kind && a.name == b.name && a.findings.len() == b.findings.len() && (a.xte_max_nm - b.xte_max_nm).abs() < 1e-9));
        assert!((back.duration_s - f.d.duration_s).abs() < 1e-9 && back.hold_entry == f.d.hold_entry);
    }

    /// A student flying it by hand, wrong on purpose: off the course on the initial segment, 300 ft
    /// under the intermediate segment's minimum altitude, fast and unconfigured on the final. The
    /// coach calls each, the gate calls the go-around, and the debrief finds them.
    #[test]
    fn student_with_faults_is_called_and_scored() {
        let f = flown(Case { apt: "KSFO", app: "I28R", trans: Some("ARCHI"), key: "c172", ending: Ending::Missed, minimums: None, wind: None }, 4000.0, Some("low,drift,fast"), None);
        // the calls.
        assert!(shown(&f, Id::Deviation(crate::approachcoach::DevKind::OffCourse)), "off course never called");
        assert!(shown(&f, Id::Deviation(crate::approachcoach::DevKind::BelowFloor)), "below the floor never called");
        assert!(shown(&f, Id::Prompt), "no prompts");
        let ga = f.coach.log().iter().find(|s| s.callout.id == Id::GoAround).expect("no go-around called");
        assert!(ga.callout.why.iter().any(|w| w.key == "coach.ga_why_unstable"), "{}", ga.text);
        assert!(f.fl.events().iter().any(|e| matches!(e.event, Event::GoAround { at: GoAroundAt::Unstable, .. })));
        assert!(shown(&f, Id::Climbing), "the climb after the go-around never called");
        // the score.
        assert_eq!((f.d.grade, f.d.flown_by), (Grade::Serious, FlownBy::Pilot));
        let found = |want: fn(&Finding) -> bool| f.d.parts.iter().any(|p| p.findings.iter().any(want));
        assert!(found(|x| matches!(x, Finding::BelowFloor { .. })), "the floor bust not found");
        assert!(found(|x| matches!(x, Finding::OffCourse { .. })), "off course not found");
        let bust = f.d.parts.iter().find(|p| p.findings.iter().any(|x| matches!(x, Finding::BelowFloor { .. }))).unwrap();
        assert_eq!((bust.segment, bust.grade), (Segment::Intermediate, Grade::Serious));
        assert!(f.d.gates.first().is_some_and(|g| !g.unstable.is_empty() && !g.continued && g.grade == Grade::Outside));
        assert!(f.d.go_around.is_some_and(|g| g.at == GoAroundAt::Unstable));
        assert!(f.d.marks.iter().any(|m| m.grade == Grade::Serious));
        assert!(f.d.serious >= 1 && f.d.outside >= 2, "{} serious, {} outside", f.d.serious, f.d.outside);
    }

    /// The same student flying it well: nothing serious, the missed approach at the DA, the hold's entry recognised.
    #[test]
    fn student_clean() {
        let f = flown(Case { apt: "KSFO", app: "I28R", trans: Some("ARCHI"), key: "c172", ending: Ending::Missed, minimums: None, wind: None }, 4000.0, Some("clean"), None);
        assert_ne!(f.d.grade, Grade::Serious, "{}", overall_text(&f.d));
        assert!(f.d.go_around.is_some_and(|g| g.at == GoAroundAt::Minimums));
        assert!(f.d.gates.iter().all(|g| g.unstable.is_empty()), "{:?}", f.d.gates);
        assert!(f.d.hold_entry.as_ref().is_some_and(|h| h.flown.is_some()), "{:?}", f.d.hold_entry);
        assert!(!shown(&f, Id::Deviation(crate::approachcoach::DevKind::BelowFloor)));
        assert_eq!(f.d.outcome, Outcome::MissedAndHold);
    }

    /// "Maybe": a seed for a go-around the coach calls on the final, the autopilot flying: it goes
    /// around there, the debrief tells the surprise, and the flight is still clean.
    #[test]
    fn surprise_go_around() {
        let plan = crate::approachplan::build("KSFO", "I28R", Some("ARCHI")).unwrap();
        let mins = crate::approachfly::minimums_for(&plan, None).ft;
        let seed = (0..200u64).find(|s| matches!(Surprise::decide(*s, &plan, mins), Surprise { go: true, at: SurpriseAt::Called { above_ft }, .. } if above_ft > 300.0)).unwrap();
        println!("surprise seed {seed}");
        let f = flown(Case { apt: "KSFO", app: "I28R", trans: Some("ARCHI"), key: "c172", ending: Ending::Land, minimums: None, wind: None }, 4000.0, None, Some(seed));
        let ga = f.fl.events().iter().find_map(|e| match e.event { Event::GoAround { alt_ft, at } => Some((alt_ft, at)), _ => None }).unwrap();
        assert_eq!(ga.1, GoAroundAt::Instructor);
        let SurpriseAt::Called { above_ft } = f.d.surprise.unwrap().at else { panic!() };
        assert!((ga.0 - (mins + above_ft)).abs() < 60.0, "went around at {:.0}, called {above_ft} above {mins}", ga.0);
        assert_eq!((f.d.choice, f.d.outcome, f.d.grade), (Choice::Maybe, Outcome::MissedAndHold, Grade::Within), "{}", overall_text(&f.d));
        let card = f.coach.log().iter().find(|s| s.callout.id == Id::GoAround).unwrap();
        assert!(card.callout.why.iter().any(|w| w.key == "coach.ga_why_instructor"));
        // and one that does not go around: it lands.
        let seed = (0..200u64).find(|s| !Surprise::decide(*s, &plan, mins).go).unwrap();
        let f = flown(Case { apt: "KSFO", app: "I28R", trans: Some("ARCHI"), key: "c172", ending: Ending::Land, minimums: None, wind: None }, 3600.0, None, Some(seed));
        assert_eq!(f.d.outcome, Outcome::Landed);
    }

    /// A missed approach with no hold (KHOU ILS 13R: a climb, then direct to a fix; KRFD ILS 07:
    /// a climb, then a heading to fly until vectored): the flight ends once its last leg is
    /// flown, and the debrief says the missed approach was flown to its end.
    #[test]
    fn missed_approach_without_hold_ends() {
        for (apt, app, end_fix) in [("KHOU", "I13R", true), ("KRFD", "I07", false)] {
            let f = flown(Case { apt, app, trans: None, key: "c172", ending: Ending::Missed, minimums: None, wind: None }, 4000.0, None, None);
            assert!(f.fl.plan.missed_hold().is_none(), "{apt} {app}");
            assert!(f.fl.flown_to_end(), "{apt} {app}: not ended");
            let done = f.fl.events().iter().find(|e| e.event == Event::MissedComplete).expect("no end of the missed approach");
            let ga = f.fl.events().iter().find(|e| matches!(e.event, Event::GoAround { .. })).unwrap();
            // (a heading to fly: a minute on it at the missed approach altitude)
            assert!(end_fix || done.t > ga.t + 60.0, "{apt} {app}: ended {:.0} s after the go-around", done.t - ga.t);
            assert_eq!(f.d.outcome, Outcome::MissedFlown, "{apt} {app}: {}", overall_text(&f.d));
            assert!(f.d.parts.iter().filter(|p| p.kind == PartKind::Missed).all(|p| p.grade == Grade::Within), "{apt} {app}");
            assert!(shown(&f, Id::MissedComplete), "{apt} {app}: the coach never said so");
        }
    }

    #[test]
    fn debrief_locale_keys() {
        let lang = |src: &str| -> std::collections::HashMap<String, String> {
            let (keys, errs) = crate::i18n::parse_lng(src);
            assert!(errs.is_empty(), "{errs:?}");
            keys.into_iter().collect()
        };
        let (en, fr) = (lang(include_str!("../assets/locales/eng.lng")), lang(include_str!("../assets/locales/fr.lng")));
        let holes = |t: &str| {
            let mut v: Vec<String> = t.split('{').skip(1).filter_map(|p| p.split_once('}').map(|x| x.0.to_string())).collect();
            v.sort();
            v
        };
        let mut named: Vec<String> = Vec::new();
        for src in [include_str!("approachdebrief.rs"), include_str!("game/pages.rs"), include_str!("menu.rs")] {
            let mut rest = src;
            while let Some(i) = rest.find("\"debrief.") {
                let tail = &rest[i + 1..];
                let e = tail.find('"').unwrap();
                let key = &tail[..e];
                if key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'.') && !key.ends_with('.') {
                    named.push(key.to_string());
                }
                rest = &tail[e..];
            }
        }
        named.sort();
        named.dedup();
        assert!(named.len() > 80, "{}", named.len());
        for k in &named {
            let e = en.get(k).unwrap_or_else(|| panic!("{k} not in eng.lng"));
            let f = fr.get(k).unwrap_or_else(|| panic!("{k} not in fr.lng"));
            assert_eq!(holes(e), holes(f), "{k}");
        }
        let unused: Vec<&String> = en.keys().filter(|k| k.starts_with("debrief.") && !named.contains(k)).collect();
        assert!(unused.is_empty(), "debrief keys nothing names: {unused:?}");
        // every tolerance says where it comes from, or that it is the trainer's.
        for t in tolerances() {
            assert!(en.contains_key(&t.what), "{}", t.what);
            assert!(t.source.is_empty() || t.source.starts_with("FAA") || t.source.starts_with("FSF"), "{}", t.source);
        }
    }
}
