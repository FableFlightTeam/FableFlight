//! Flying a coded approach by itself: the approach trainer's watch mode.
//!
//! A [`Flyer`] takes an [`ApproachPlan`] (approachplan.rs, built from the
//! CIFP) and flies it with the game's own autopilot (autopilot.rs): it does
//! not fly the stick itself while airborne, it sets the autopilot's track
//! (GPS mode), its altitude and vertical speed (VS with ALT* capture), its
//! autothrottle speed, and arms APR where the game has the approach's ILS.
//! Around that it works what the crew would: the flaps and gear on a
//! schedule ([`Schedule`]), the go-around power, and, ending with a
//! landing, the flare, the touchdown and the rollout (stick, rudder and
//! brakes, where the autopilot has let go on the ground).
//!
//! Laterally it follows each leg's drawn path (fly-by fixes turned short by
//! the turn's lead, fly-over ones crossed first, coded turn directions kept,
//! arcs followed), flies course and heading legs as tracks, goes direct
//! where the leg says so, and works holds itself: the entry (direct,
//! teardrop or parallel, from the track it arrives on) and then the
//! racetrack, sized for the speed and the autopilot's bank. Vertically it
//! keeps every altitude restriction, never going below a segment's floor
//! before the fix that allows it, and comes down the final on the
//! localizer's glide slope (APR) or on the plate's vertical path.
//!
//! Minimums are not in the CIFP, so they are never guessed: the pilot's
//! [`Setup::minimums_ft`], else a trainer default of 200 ft above the
//! threshold, labelled as such ([`MinimumsSource::TrainerDefault`]).
//!
//! It reports what it is doing as a [`Progress`] and an event log
//! ([`Event`]), for the coach, the profile strip and video chapters.
//!
//! Hands off: a firm stick input, any autopilot disconnect or a throttle
//! key ends it ([`Stop`]) and the pilot has the aircraft. From then on, or
//! from the start when the pilot chose to fly it ([`Mode::Hand`]), it does not
//! fly: it follows the pilot along the procedure all the same (the legs
//! sequenced, the phases, the minimums, the go-around and the hold, from
//! where the aircraft is), works out what the pilot should be flying (the
//! track, altitude, speed, flaps and gear: [`Progress`]) and logs the same
//! events, so the coach can prompt and the debrief can score
//! (approachhand.rs, approachdebrief.rs).

use crate::aircraft::Spec;
use crate::approachdebrief::Recorder;
use crate::approachhand::{Faults, Instructor, Order, Student, Surprise, Unstable};
use crate::approachplan::{self, AltRule, ApproachPlan, Hold, HoldKind, Segment, Shape, Turn, VerticalGuidance, Window};
use crate::autopilot::{self, Autopilot, Lat, Off, State, Vert};
use crate::geo;
use crate::plane::{Controls, Plane};
use glam::DVec2;

const NM: f64 = 1852.0;
const FT: f64 = 0.3048;
/// m/s in a knot
const KT: f64 = 1852.0 / 3600.0;
const G: f64 = 9.80665;
/// The bank the guidance plans its turns and holds for: inside the 20° the autopilot banks to in GPS mode.
const BANK_PLAN: f64 = 18.0;
/// A missed approach ending on a heading or course flown until ATC vectors (VM, FM) is
/// taken as flown once this long on it at the missed approach altitude (s), or
/// [`MISSED_OPEN_MAX_S`] on it whatever the altitude: the trainer's, not a published figure.
pub const MISSED_OPEN_S: f64 = 60.0;
pub const MISSED_OPEN_MAX_S: f64 = 180.0;
/// Without minimums from the pilot: this far above the threshold (ft). Not a published minimum.
pub const TRAINER_DEFAULT_FT: f64 = 200.0;

fn wrap(a: f64) -> f64 {
    (a + 540.0).rem_euclid(360.0) - 180.0
}

/// Unit vector of a true course on the flat plane.
fn dir(c: f64) -> DVec2 {
    let r = c.to_radians();
    DVec2::new(r.sin(), r.cos())
}

fn bearing(v: DVec2) -> f64 {
    v.x.atan2(v.y).to_degrees().rem_euclid(360.0)
}

fn side(t: Turn) -> f64 {
    if t == Turn::Left { -1.0 } else { 1.0 }
}

/// The radius the guidance turns on at a ground speed (m/s), metres.
fn turn_radius(v: f64) -> f64 {
    v * v / (G * BANK_PLAN.to_radians().tan())
}

/// True airspeed (m/s) for an indicated one at a height (m): plenty for planning.
fn tas(ias: f64, h: f64) -> f64 {
    ias * (crate::plane::RHO0 / crate::plane::density(h.max(0.0))).sqrt()
}

// ---------------------------------------------------------------- the schedule

/// Where a schedule's speeds and flap settings come from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScheduleSource {
    /// Worked out from the aircraft's `Spec` (its approach speed and flaps,
    /// its stall speeds at its weight): an estimate, not the handbook's.
    Derived,
    /// From the type's handbook, as cited; the figures it does not give are
    /// listed in `Handbook::estimates` and come from `Schedule::derive`.
    Handbook(&'static Handbook),
}

/// A handbook a schedule's figures were read from.
#[derive(Debug, PartialEq, Eq)]
pub struct Handbook {
    /// Like "Cessna 172RG Pilot's Operating Handbook (1981), section 4".
    pub title: &'static str,
    pub url: &'static str,
    /// The schedule's figures the handbook does not give: estimates, said so.
    pub estimates: &'static [Figure],
}

/// One of a schedule's figures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Figure {
    /// The clean initial approach speed.
    Clean,
    /// The intermediate segment's speed and flaps.
    Approach,
    /// VREF.
    Vref,
    /// The holding speed (always within the FAA's limits, `Schedule::hold_at`).
    Hold,
}

/// How the aircraft is configured and how fast it flies on each part of the
/// approach and the missed approach. Speeds are knots indicated.
#[derive(Clone, Debug, PartialEq)]
pub struct Schedule {
    pub source: ScheduleSource,
    /// Clean, on the initial approach.
    pub clean_kt: f64,
    /// The approach flaps (lever notch) and the speed with them, from the intermediate segment.
    pub approach_flaps: u8,
    pub approach_kt: f64,
    /// The landing flaps, set before the final approach fix, and the final approach speed.
    pub landing_flaps: u8,
    pub final_kt: f64,
    /// VREF, for the approach category (14 CFR 97.3) and the stabilized approach's speed band.
    pub vref_kt: f64,
    /// Flaps the go-around brings them up to, and the speed it climbs away at.
    pub go_around_flaps: u8,
    pub ga_kt: f64,
    /// The missed approach climb, flaps up.
    pub climb_kt: f64,
    /// The speed it would hold at, clean; `hold_at` keeps it within the limits.
    pub hold_kt: f64,
    /// Whether the gear goes up and down.
    pub retractable_gear: bool,
    /// How fast it climbs and the most it descends, ft/min.
    pub climb_fpm: f64,
    pub max_descent_fpm: f64,
    /// The slowest each notch may be brought in at (index: the notch it leaves), kt.
    pub retract_kt: Vec<f64>,
    /// Each lever notch's flap angle (the `Spec`'s), degrees, for what is said.
    pub flap_deg: Vec<f64>,
}

/// The FAA's maximum holding airspeeds (AIM 5-3-8 j 2): 200 kt up to 6,000 ft
/// MSL, 230 kt from 6,001 to 14,000 ft, 265 kt above. The trainer keeps to
/// them on every procedure, the game's generated ones included (ICAO's PANS-OPS
/// limits differ: 230 kt up to 14,000 ft, 170 kt for categories A and B).
pub fn max_holding_kt(alt_ft: f64) -> f64 {
    if alt_ft <= 6000.0 {
        200.0
    } else if alt_ft <= 14000.0 {
        230.0
    } else {
        265.0
    }
}

/// The approach category for a VREF (14 CFR 97.3: A less than 91 kt, B 91 or
/// more but less than 121, C less than 141, D less than 166, E 166 and over),
/// the speed compared as it is: 90.6 kt is under 91, category A.
pub fn category(vref_kt: f64) -> char {
    if vref_kt < 91.0 {
        'A'
    } else if vref_kt < 121.0 {
        'B'
    } else if vref_kt < 141.0 {
        'C'
    } else if vref_kt < 166.0 {
        'D'
    } else {
        'E'
    }
}

fn round5(kt: f64) -> f64 {
    (kt / 5.0).round() * 5.0
}

fn vfe_kt(spec: &Spec, notch: u8) -> f64 {
    spec.vfe.get(notch as usize).copied().unwrap_or(1e9) / KT
}

/// The Cessna 172RG Cutlass's figures, from its 1981 Pilot's Operating Handbook
/// (Cessna D1194-13-CPS-1758-12/82), section 4, read for this from the scan at
/// https://blueskyaviation.cz/wp-content/uploads/2023/12/Cessna_172RG_C172RG_Cutlass_1981_POH.pdf
/// (the one the aircraft's own spec cites). At its 2650 lb maximum weight:
/// - "Speeds for normal operation" (p. 4-3): normal approach 65-75 KIAS flaps up,
///   60-70 KIAS flaps 30 deg; short field approach 63 KIAS flaps 30; balked landing
///   55 KIAS at maximum power, flaps 20; best rate of climb 84 KIAS at sea level.
/// - "Balked landing" (p. 4-11): full throttle and 2700 rpm, carburettor heat cold,
///   flaps up to 20 deg, climb at 55 KIAS, the flaps up slowly after 65 KIAS.
/// - "Before landing" (p. 4-10): gear down below 140 KIAS; flaps 0-10 deg below
///   130 KIAS, 10-30 deg below 100 KIAS, "as desired" on the approach.
///
/// The POH has no instrument approach or holding speeds and no VREF: the initial
/// and intermediate speeds, the holding speed and VREF are the derived schedule's
/// estimates (VREF taken as the bottom of the 60-70 KIAS flaps-30 band, for the
/// stabilized approach's VREF to VREF + 20 kt).
static C172RG_POH: Handbook = Handbook {
    title: "Cessna 172RG Pilot's Operating Handbook (1981), section 4",
    url: "https://blueskyaviation.cz/wp-content/uploads/2023/12/Cessna_172RG_C172RG_Cutlass_1981_POH.pdf",
    estimates: &[Figure::Clean, Figure::Approach, Figure::Vref, Figure::Hold],
};

impl Schedule {
    /// From the aircraft as it is (its weight now): the `Spec`'s approach
    /// speed and landing flaps, and stall speed margins for the rest. An
    /// estimate for any aircraft, labelled [`ScheduleSource::Derived`].
    pub fn derive(p: &Plane) -> Schedule {
        let s = p.spec;
        let final_kt = round5(s.approach.0 / KT);
        let landing_flaps = s.approach.1.min(s.max_notch());
        let approach_flaps = if landing_flaps == 0 { 0 } else { ((landing_flaps as f64 * 2.0 / 3.0).round() as u8).clamp(1, landing_flaps) };
        let vs = |n: u8| p.stall_ias_at(s.flap_frac(n)) / KT;
        let vne = s.vne / KT;
        let clean_kt = round5((1.4 * final_kt).max(1.45 * vs(0))).min(round5(0.8 * vne)).min(250.0);
        let approach_kt = round5((final_kt + clean_kt) / 2.0).min(round5(vfe_kt(s, approach_flaps) - 12.0)).max(round5(1.3 * vs(approach_flaps)) + 5.0).max(final_kt);
        let climb_kt = round5((1.2 * final_kt).max(1.35 * vs(0))).min(clean_kt);
        let retract_kt = (0..=s.max_notch()).map(|n| if n == 0 { 0.0 } else { 1.25 * vs(n - 1) }).collect();
        Schedule {
            source: ScheduleSource::Derived,
            clean_kt,
            approach_flaps,
            approach_kt,
            landing_flaps,
            final_kt,
            // (most handbooks fly the final at VREF plus 5 kt or more)
            vref_kt: final_kt - 5.0,
            go_around_flaps: approach_flaps,
            ga_kt: final_kt,
            climb_kt,
            hold_kt: clean_kt,
            retractable_gear: !s.fixed_gear(),
            climb_fpm: autopilot::level_rate(s) * 196.85,
            max_descent_fpm: if s.is_jet() { 1500.0 } else { 1000.0 },
            retract_kt,
            flap_deg: s.flaps.to_vec(),
        }
    }

    /// The type's handbook schedule, where one has been sourced (see the
    /// handbooks above); the figures it does not give from `derive`.
    pub fn handbook(p: &Plane) -> Option<Schedule> {
        let mut s = Schedule::derive(p);
        match p.spec.keys.first().copied() {
            Some("c172") if p.spec.name == "Cessna 172RG" => {
                s.source = ScheduleSource::Handbook(&C172RG_POH);
                // flaps 10 "as desired" from the intermediate segment (an estimate's speed), 30 to land.
                s.approach_flaps = 1;
                s.landing_flaps = 3;
                s.final_kt = 65.0;
                s.vref_kt = 60.0;
                s.go_around_flaps = 2;
                s.ga_kt = 55.0;
                s.climb_kt = 84.0;
                // the flaps come up from 20 slowly once at 65 KIAS.
                s.retract_kt = vec![0.0, 65.0, 65.0, 65.0];
                Some(s)
            }
            _ => None,
        }
    }

    /// The handbook's schedule where there is one, else the derived one.
    pub fn for_aircraft(p: &Plane) -> Schedule {
        Schedule::handbook(p).unwrap_or_else(|| Schedule::derive(p))
    }

    /// Whether a figure is the handbook's (false for a derived schedule and for a handbook's estimates).
    pub fn from_handbook(&self, f: Figure) -> bool {
        matches!(self.source, ScheduleSource::Handbook(h) if !h.estimates.contains(&f))
    }

    /// The approach category (14 CFR 97.3) for this schedule's VREF.
    pub fn category(&self) -> char {
        category(self.vref_kt)
    }

    /// The speed and flaps to hold at an altitude: the holding speed, no faster than
    /// the FAA's limit there (`max_holding_kt`), with the flaps it takes to fly that
    /// slowly (the notch whose slowest speed, `retract_kt` of the next, is 5 kt under it).
    pub fn hold_at(&self, alt_ft: f64) -> (f64, u8) {
        let kt = self.hold_kt.min(max_holding_kt(alt_ft));
        let max = self.retract_kt.len().saturating_sub(1) as u8;
        let flaps = (0..=self.approach_flaps.min(max)).find(|n| self.retract_kt.get(*n as usize + 1).is_none_or(|slow| *slow + 5.0 <= kt)).unwrap_or(self.approach_flaps);
        (kt, flaps)
    }
}

// ---------------------------------------------------------------- what it reports

/// How the flight ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Ending {
    /// To a full stop on the runway.
    Land,
    /// A go-around at the minimums or the missed approach point, the missed approach and its hold.
    Missed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum MinimumsSource {
    /// The pilot's, from the plate.
    Entered,
    /// [`TRAINER_DEFAULT_FT`] above the threshold: the trainer's, not the published minimum.
    TrainerDefault,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum MinimumsKind {
    /// A decision altitude: on a glidepath, decided on the way down.
    Decision,
    /// A minimum descent altitude: down to it, level to the missed approach point.
    Descent,
}

/// The minimums flown to, feet MSL.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Minimums {
    pub ft: f64,
    pub kind: MinimumsKind,
    pub source: MinimumsSource,
}

/// What the flight is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub enum Phase {
    /// The transition, the initial and intermediate segments, up to the final approach fix.
    Inbound,
    /// From the final approach fix to the minimums.
    Final,
    /// From the minimums, visual, down to the runway.
    Landing,
    /// On the wheels.
    Rollout,
    /// Power up, climbing away.
    GoAround,
    /// Flying the missed approach.
    Missed,
    /// In the missed approach hold.
    Holding,
    /// Stopped on the runway.
    Done,
}

/// How a hold was entered.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Entry {
    Direct,
    Teardrop,
    Parallel,
}

/// Where the go-around started.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum GoAroundAt {
    Minimums,
    MissedApproachPoint,
    /// A landing the trainer does not fly (circling, or no runway to land on).
    NoLanding,
    /// The surprise: the runway not in sight at the minimums (or the missed approach point).
    NotInSight,
    /// The surprise: the coach calls it on the final, above the minimums.
    Instructor,
    /// Not stabilized at a gate, the pilot flying (FSF ALAR Briefing Note 7.1).
    Unstable,
    /// The pilot went around on their own.
    Pilot,
}

/// Why procedure flight stopped before its end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// A firm stick or rudder input, the brakes or a throttle key: the pilot has it.
    Pilot,
    /// The autopilot let go (stall, unusual attitude).
    Autopilot(Off),
}

/// Something that happened, for the coach and for video chapters.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Started,
    /// A leg's fix passed (or turned at, for a fly-by fix), and how it was crossed.
    FixCrossed { leg: usize, fix: String, alt_ft: f64, ias_kt: f64 },
    SegmentStarted(Segment),
    /// APR armed on the game's ILS for the runway.
    ApproachArmed,
    LocalizerCaptured,
    GlideslopeCaptured,
    /// The coded vertical path (no glide slope) taken up after the final approach fix.
    GlidepathIntercepted,
    Flaps { notch: u8, deg: f64 },
    Gear { down: bool },
    Speedbrake { out: bool },
    MinimumsReached { alt_ft: f64, minimums: Minimums },
    /// Continuing visually to land.
    Visual,
    GoAround { alt_ft: f64, at: GoAroundAt },
    /// The missed approach altitude reached.
    MissedAltitude { alt_ft: f64 },
    HoldEntered { fix: String, entry: Entry },
    /// A circuit of the hold flown, back at its fix.
    HoldCircuit { fix: String, n: u32 },
    /// A missed approach with no hold flown to its end: its last leg done (a heading or
    /// course to fly until vectored: [`MISSED_OPEN_S`] on it at the missed approach altitude).
    MissedComplete,
    Flare { height_ft: f64 },
    /// From the game's runway threshold along its centreline, and off it (right +), metres.
    Touchdown { sink_fpm: f64, ias_kt: f64, from_threshold_m: f64, off_centreline_m: f64 },
    Stopped { from_threshold_m: f64 },
    HandedOver(Stop),
    /// A stabilized approach gate, feet above the threshold, and what was not stabilized there.
    Gate { height_ft: u32, ias_kt: f64, vs_fpm: f64, unstable: Vec<Unstable> },
    /// The pilot flying: under the MDA before the missed approach point, or sinking well under the minimums after a go-around.
    BelowMinimums { alt_ft: f64 },
    /// The pilot flying: climbing after the go-around.
    PositiveRate { alt_ft: f64 },
    /// The pilot flying: the hold's entry as flown (none: not recognised), and the one the arrival called for.
    HoldEntryFlown { fix: String, expected: Entry, flown: Option<Entry> },
}

/// An event and when it happened: seconds since the start.
#[derive(Clone, Debug, PartialEq)]
pub struct Logged {
    pub t: f64,
    pub event: Event,
}

/// Where the flight is on the procedure, for displays.
#[derive(Clone, Debug, PartialEq)]
pub struct Progress {
    pub phase: Phase,
    pub leg: usize,
    pub segment: Segment,
    /// The active leg's fix and the distance left to it along the leg, nm.
    pub fix: Option<String>,
    pub to_fix_nm: Option<f64>,
    /// Along the procedure (approachplan's measure) and across it (right +), nm.
    pub along_nm: f64,
    pub cross_nm: f64,
    /// The published altitude window here.
    pub window: Window,
    /// What it is flying to: the altitude (ft) and indicated airspeed (kt).
    pub target_ft: f64,
    pub target_kt: f64,
    /// The glidepath's altitude here, on the final (ft).
    pub path_ft: Option<f64>,
    pub minimums: Minimums,
    pub hold_circuits: u32,
    /// The track the procedure wants now, degrees true, and a coded turn direction to keep to it.
    pub want_trk: Option<f64>,
    pub turn: Option<Turn>,
    /// The flaps and gear the schedule wants here.
    pub want_flaps: u8,
    pub want_gear: bool,
    /// The speed to be flying now (kt): the target, slowed to at about a knot a second.
    pub speed_kt: f64,
    /// The pilot flies; the trainer follows.
    pub hand: bool,
}

/// Who flies a trainer flight.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Mode {
    /// The autopilot flies and the coach explains: the pilot may take over.
    #[default]
    Watch,
    /// The pilot flies from the start; the trainer never touches the controls.
    Hand,
}

// ---------------------------------------------------------------- the flat plane

/// A flat east/north plane in metres around a point (equirectangular, as approachplan's own).
#[derive(Clone, Copy, Debug)]
struct Flat {
    o: (f64, f64),
    k: f64,
}

impl Flat {
    fn new(o: (f64, f64)) -> Self {
        Flat { o, k: o.0.to_radians().cos().max(0.01) }
    }
    fn xy(&self, p: (f64, f64)) -> DVec2 {
        let dlon = (p.1 - self.o.1 + 540.0).rem_euclid(360.0) - 180.0;
        DVec2::new(dlon * 60.0 * NM * self.k, (p.0 - self.o.0) * 60.0 * NM)
    }
    fn ll(&self, v: DVec2) -> (f64, f64) {
        (self.o.0 + v.y / (60.0 * NM), (self.o.1 + v.x / (60.0 * NM * self.k) + 540.0).rem_euclid(360.0) - 180.0)
    }
}

/// A polyline, measured along.
#[derive(Clone, Debug)]
struct Line {
    pts: Vec<DVec2>,
    cum: Vec<f64>,
}

impl Line {
    fn new(raw: Vec<DVec2>) -> Line {
        let mut pts: Vec<DVec2> = Vec::with_capacity(raw.len());
        for p in raw {
            if pts.last().is_none_or(|q| (*q - p).length() > 0.5) {
                pts.push(p);
            }
        }
        let mut cum = vec![0.0];
        for w in pts.windows(2) {
            cum.push(cum.last().unwrap() + (w[1] - w[0]).length());
        }
        Line { pts, cum }
    }
    fn len(&self) -> f64 {
        *self.cum.last().unwrap_or(&0.0)
    }
    fn ok(&self) -> bool {
        self.pts.len() >= 2
    }
    fn seg_dir(&self, k: usize) -> DVec2 {
        (self.pts[k + 1] - self.pts[k]).normalize_or_zero()
    }
    /// The point at a distance along, carried on straight past either end.
    fn at(&self, s: f64) -> DVec2 {
        let n = self.pts.len();
        if s <= 0.0 {
            return self.pts[0] + self.seg_dir(0) * s;
        }
        if s >= self.len() {
            return self.pts[n - 1] + self.seg_dir(n - 2) * (s - self.len());
        }
        let k = self.cum.partition_point(|c| *c <= s).clamp(1, n - 1) - 1;
        self.pts[k] + self.seg_dir(k) * (s - self.cum[k])
    }
    fn course_at(&self, s: f64) -> f64 {
        let n = self.pts.len();
        let k = if s <= 0.0 { 0 } else if s >= self.len() { n - 2 } else { self.cum.partition_point(|c| *c <= s).clamp(1, n - 1) - 1 };
        bearing(self.seg_dir(k))
    }
    /// The nearest point from segment `from` on, looking `ahead` segments:
    /// (segment, distance along, cross track right +). Before the start and
    /// past the end it measures along the first and last segments carried on.
    fn nearest(&self, p: DVec2, from: usize, ahead: usize) -> (usize, f64, f64) {
        let n = self.pts.len();
        let mut best = (f64::INFINITY, from, 0.0, 0.0);
        for k in from.min(n - 2)..(from + ahead).min(n - 1) {
            let (a, b) = (self.pts[k], self.pts[k + 1]);
            let d = b - a;
            let len = d.length().max(1e-9);
            let mut t = (p - a).dot(d) / (len * len);
            if !(k == 0 && t < 0.0) && !(k == n - 2 && t > 1.0) {
                t = t.clamp(0.0, 1.0);
            }
            let q = a + d * t;
            let off = (p - q).length();
            if off < best.0 - 1e-6 {
                best = (off, k, self.cum[k] + t * len, (p - a).perp_dot(d) / len);
            }
        }
        (best.1, best.2, best.3)
    }
}

/// Following a line: where along it the aircraft is, and the track to fly.
#[derive(Clone, Debug)]
struct Follow {
    line: Line,
    seg: usize,
    s: f64,
    cross: f64,
}

impl Follow {
    fn new(line: Line, p: DVec2, ahead: usize) -> Follow {
        let (seg, s, cross) = line.nearest(p, 0, ahead);
        Follow { line, seg, s, cross }
    }
    fn update(&mut self, p: DVec2) {
        (self.seg, self.s, self.cross) = self.line.nearest(p, self.seg, 12);
    }
    /// The track to a point `look` metres on (pure pursuit), no more than 60° off the line.
    fn track(&self, p: DVec2, look: f64) -> f64 {
        let ahead = self.line.at(self.s + look);
        let chord = bearing(ahead - self.line.at(self.s));
        let to = bearing(ahead - p);
        chord + wrap(to - chord).clamp(-60.0, 60.0)
    }
}

// ---------------------------------------------------------------- the legs as flown

/// How a leg is flown.
#[derive(Clone, Debug)]
enum Steer {
    /// Along the drawn path.
    Path(Line),
    /// A course (or heading, flown as a track) until the leg ends.
    Course(f64),
    /// Straight to the fix from wherever the aircraft is.
    Direct(DVec2),
    Hold(Hold),
    /// Nothing to fly (a fix the path is already at): passed at once.
    Point,
}

/// How a leg ends.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ends {
    Fix { over: bool },
    /// Once at or above this altitude (ft).
    Altitude(f64),
    Never,
    /// A hold in lieu of a procedure turn: once round (or its entry), back at the fix.
    HoldOnce,
}

#[derive(Clone, Debug)]
struct Track {
    steer: Steer,
    ends: Ends,
}

/// Flying a hold: its geometry and how far into it.
#[derive(Clone, Debug)]
struct HoldRun {
    fix: DVec2,
    /// inbound unit vector, +1 for right turns
    u: DVec2,
    side: f64,
    l: f64,
    r: f64,
    entry: Entry,
    stage: HoldStage,
    circuits: u32,
    name: String,
    /// the pilot flying: when it began (the flight's s), where the aircraft went until
    /// back over the fix, the last look along the inbound course, the entry done
    since: f64,
    trace: Vec<(DVec2, f64)>,
    prev_a: Option<f64>,
    entry_done: bool,
}

#[derive(Clone, Debug)]
enum HoldStage {
    /// Out on a course from where it started, for the leg's length.
    Out { from: DVec2, course: f64 },
    /// Back on the inbound course to the fix (teardrop).
    Return(Follow),
    /// Direct back to the fix (parallel).
    Back,
    /// Round the racetrack: two circuits of it, measured along.
    Loop(Follow),
}

impl HoldRun {
    fn racetrack(&self) -> Vec<DVec2> {
        let (f, u, r, l) = (self.fix, self.u, self.r, self.l);
        let n = DVec2::new(u.y, -u.x) * self.side;
        let cw = self.side > 0.0;
        let mut pts = arc(f + n * r, r, f, f + n * 2.0 * r, cw);
        let b = f + n * 2.0 * r - u * l;
        pts.push(b);
        pts.extend(arc(f + n * r - u * l, r, b, f - u * l, cw).into_iter().skip(1));
        pts.push(f);
        pts
    }
    /// Two circuits back to back, so following one runs smoothly on into the next.
    fn loop_line(&self) -> Line {
        let one = self.racetrack();
        let mut two = one.clone();
        two.extend(one.into_iter().skip(1));
        Line::new(two)
    }
}

/// Points on an arc round a centre from a to b, clockwise or not.
fn arc(c: DVec2, r: f64, a: DVec2, b: DVec2, cw: bool) -> Vec<DVec2> {
    let (ba, bb) = (bearing(a - c), bearing(b - c));
    let mut sweep = if cw { (bb - ba).rem_euclid(360.0) } else { -(ba - bb).rem_euclid(360.0) };
    if sweep.abs() < 1e-6 {
        sweep = if cw { 360.0 } else { -360.0 };
    }
    let n = ((sweep.abs() / 5.0).ceil() as usize).max(2);
    (0..=n).map(|i| c + dir(ba + sweep * i as f64 / n as f64) * r).collect()
}

/// The hold entry for a track arriving at the fix (FAA AIM 5-3-8: 70° and 110° sectors).
pub fn hold_entry(track: f64, inbound: f64, turn: Turn) -> Entry {
    let t = wrap(track - inbound) * side(turn);
    if (-70.0..=110.0).contains(&t) {
        Entry::Direct
    } else if t > 110.0 {
        Entry::Teardrop
    } else {
        Entry::Parallel
    }
}

// ---------------------------------------------------------------- the flyer

/// The runway it lands on: the game's (rendered) one.
#[derive(Clone, Copy, Debug)]
struct Strip {
    thr: DVec2,
    u: DVec2,
    course: f64,
    len: f64,
    aim: f64,
}

/// Flies a plan. Pure: give it the aircraft, the autopilot and NAV 1 each step.
pub struct Flyer {
    pub plan: ApproachPlan,
    pub schedule: Schedule,
    pub ending: Ending,
    pub minimums: Minimums,
    flat: Flat,
    tracks: Vec<Track>,
    leg: usize,
    follow: Option<Follow>,
    /// a coded turn direction being held to (the short way round is the other one)
    commit: Option<Turn>,
    hold: Option<HoldRun>,
    /// after a fly-by fix: the floor of the leg before still holds until the turn's
    /// midpoint (past the fix, its bisector): the floor, the fix, the bisector
    held_floor: Option<(f64, DVec2, DVec2)>,
    phase: Phase,
    t: f64,
    events: Vec<Logged>,
    cfg_t: f64,
    /// APR: the game's ILS lines up with the final; armed
    apr_ok: bool,
    apr_armed: bool,
    path_on: bool,
    minimums_called: bool,
    ga_alt: f64,
    missed_ft: f64,
    missed_reached: bool,
    /// the missed approach (one with no hold) flown to its end
    missed_done: bool,
    /// when the active leg was taken up (s)
    leg_since: f64,
    flare: bool,
    /// the centreline's offset, integrated (m s)
    land_i: f64,
    /// the power through the flare: what it was as the flare began, eased off to idle
    flare_power: (f64, f64),
    td: Option<f64>,
    strip: Option<Strip>,
    target_ft: f64,
    target_kt: f64,
    /// the speed the autothrottle is given: down to the target a knot or so a second
    spd_cmd: f64,
    path_ft: Option<f64>,
    last_vs: f64,
    seg_now: Option<Segment>,
    along_nm: f64,
    stopped: bool,
    /// where it was at the last step (the flat frame, m)
    at: Option<DVec2>,
    /// the pilot flies: it only follows
    hand: bool,
    /// the gates, the surprise, and what it calls when the pilot flies (approachhand.rs)
    ins: Instructor,
    /// the flight as flown, for the debrief (approachdebrief.rs)
    rec: Recorder,
    want_trk: Option<f64>,
    want_flaps: u8,
    want_gear: bool,
    /// the surprise: the runway will not be in sight at the minimums
    not_in_sight: bool,
    /// where the active leg was taken up (for the distance off a course or direct leg)
    leg_origin: DVec2,
    /// the flaps and gear last seen, for the pilot's changes
    cfg_seen: Option<(u8, bool)>,
}

/// Where and how a flight starts: some way before the first fix, on course to it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Start {
    pub lat: f64,
    pub lon: f64,
    pub alt_ft: f64,
    /// true course to the first fix, degrees
    pub course: f64,
    pub ias_kt: f64,
    pub to_fix_nm: f64,
}

/// The minimums a plan is flown to: the pilot's DA or MDA (feet MSL, from the
/// plate) if entered, else [`TRAINER_DEFAULT_FT`] above the threshold, labelled so.
pub fn minimums_for(plan: &ApproachPlan, entered_ft: Option<f64>) -> Minimums {
    let thr_ft = plan.final_app.runway.as_ref().map(|r| r.elev_ft);
    let kind = if plan.vertical != VerticalGuidance::None { MinimumsKind::Decision } else { MinimumsKind::Descent };
    match entered_ft {
        Some(ft) => Minimums { ft, kind, source: MinimumsSource::Entered },
        None => Minimums { ft: thr_ft.unwrap_or(0.0) + TRAINER_DEFAULT_FT, kind, source: MinimumsSource::TrainerDefault },
    }
}

impl Flyer {
    /// A flyer for a plan, an aircraft schedule and an ending. `minimums_ft`:
    /// the pilot's DA or MDA (feet MSL, as the plate prints it), if any.
    pub fn new(plan: ApproachPlan, schedule: Schedule, ending: Ending, minimums_ft: Option<f64>, start: &Start) -> Flyer {
        let thr_ft = plan.final_app.runway.as_ref().map(|r| r.elev_ft);
        let origin = plan.final_app.runway.as_ref().map(|r| r.threshold).or_else(|| plan.legs.first().map(|l| l.end)).unwrap_or((start.lat, start.lon));
        let flat = Flat::new(origin);
        let minimums = minimums_for(&plan, minimums_ft);
        let start_xy = flat.xy((start.lat, start.lon));
        let tracks = tracks(&plan, &flat, start_xy);
        let strip = plan.final_app.runway.as_ref().map(|rw| {
            let thr = flat.xy(rw.game_threshold.unwrap_or(rw.threshold));
            let course = match rw.game_far {
                Some(f) => bearing(flat.xy(f) - thr),
                None => plan.final_app.course_true.unwrap_or(0.0),
            };
            let len = rw.length_m.unwrap_or(2000.0);
            Strip { thr, u: dir(course), course, len, aim: crate::traffic::aim_dist(len as f32) as f64 }
        });
        let missed_ft = plan.legs.iter().filter(|l| matches!(l.segment, Segment::Missed | Segment::Hold)).filter_map(|l| l.alt.map(|a| a.rule.target())).fold(f64::NAN, f64::max);
        let missed_ft = if missed_ft.is_nan() { thr_ft.unwrap_or(0.0) + 1500.0 } else { missed_ft };
        Flyer {
            plan,
            schedule,
            ending,
            minimums,
            flat,
            tracks,
            leg: 0,
            follow: None,
            commit: None,
            hold: None,
            held_floor: None,
            phase: Phase::Inbound,
            t: 0.0,
            events: Vec::new(),
            cfg_t: -10.0,
            apr_ok: false,
            apr_armed: false,
            path_on: false,
            minimums_called: false,
            ga_alt: 0.0,
            missed_ft,
            missed_reached: false,
            missed_done: false,
            leg_since: 0.0,
            flare: false,
            land_i: 0.0,
            flare_power: (0.0, 0.0),
            td: None,
            strip,
            target_ft: start.alt_ft,
            target_kt: start.ias_kt,
            spd_cmd: start.ias_kt,
            path_ft: None,
            last_vs: 0.0,
            seg_now: None,
            along_nm: 0.0,
            stopped: false,
            at: None,
            hand: false,
            ins: Instructor::default(),
            rec: Recorder::default(),
            want_trk: None,
            want_flaps: 0,
            want_gear: false,
            not_in_sight: false,
            leg_origin: start_xy,
            cfg_seen: None,
        }
    }

    /// The pilot flies it from the start: the trainer only follows.
    pub fn hand_flown(mut self) -> Flyer {
        self.hand = true;
        self
    }

    /// The surprise go-around, decided beforehand and kept from the pilot.
    pub fn with_surprise(mut self, s: Option<Surprise>) -> Flyer {
        self.ins.surprise = s;
        self
    }

    /// Whether the pilot flies (from the start, or since taking over).
    pub fn is_hand(&self) -> bool {
        self.hand
    }

    /// The surprise, if there is one (for the debrief, once the flight is over).
    pub fn surprise(&self) -> Option<Surprise> {
        self.ins.surprise
    }

    /// The flight as recorded, for the debrief.
    pub fn recorder(&self) -> &Recorder {
        &self.rec
    }

    /// The pilot has the aircraft: from here it only follows. (The autopilot is the pilot's.)
    pub fn take_over(&mut self, why: Stop) {
        if !self.hand {
            self.hand = true;
            self.flare = false;
            self.log(Event::HandedOver(why));
        }
    }

    /// The pilot flies from here, with nothing logged: after a skip flown by the autopilot.
    pub fn hand_from_here(&mut self) {
        self.hand = true;
        self.flare = false;
    }

    /// Engaged for the pilot to fly: nothing of the autopilot's touched, the flight started.
    pub fn start_hand(&mut self, p: &Plane) {
        self.hand = true;
        let s = State::of(p);
        self.log(Event::Started);
        let pos = self.pos(p);
        self.activate(0, &s, pos);
    }

    /// Where to start a plan's flight: on course to its first fix, `secs`
    /// of flight (at least 2 nm) before it, at the first altitude it
    /// publishes, clean at the schedule's speed.
    pub fn start_of(plan: &ApproachPlan, schedule: &Schedule, secs: f64) -> Option<Start> {
        let first = plan.legs.first()?;
        let fix = first.fix_pos.unwrap_or(first.end);
        let flat = Flat::new(fix);
        // the course into the first fix: the next leg's, carried back.
        let next = plan.legs.iter().skip(1).find(|l| l.path.len() >= 2)?;
        let a = flat.xy(next.path[0]);
        let b = flat.xy(next.path[1.min(next.path.len() - 1)]);
        let course = next.course_true.unwrap_or_else(|| bearing(b - a));
        let alt_ft = plan.legs.iter().find_map(|l| l.alt.map(|a| a.rule.target())).unwrap_or(3000.0);
        let v = tas(schedule.clean_kt * KT, alt_ft * FT);
        let d = (v * secs).max(2.0 * NM);
        let p = flat.ll(flat.xy(fix) - dir(course) * d);
        Some(Start { lat: p.0, lon: p.1, alt_ft, course, ias_kt: schedule.clean_kt, to_fix_nm: d / NM })
    }

    /// Takes the autopilot: GPS steering, holding the altitude, the autothrottle at the schedule's speed.
    pub fn engage(&mut self, ap: &mut Autopilot, p: &Plane) {
        let s = State::of(p);
        ap.disengage();
        ap.gps_trk = Some(s.trk);
        ap.alt = s.alt;
        ap.vs = 0.0;
        ap.hdg = s.hdg.round();
        ap.spd = self.target_kt * KT;
        ap.at = true;
        ap.lat = Lat::Gps;
        ap.vert = Vert::Alt;
        ap.engage(&s);
        ap.set_lat(Lat::Gps, &s);
        ap.set_vert(Vert::Alt, &s);
        ap.at = true;
        self.log(Event::Started);
        let pos = self.pos(p);
        self.activate(0, &s, pos);
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    /// Whether the flight has come to its end: stopped on the runway, once round the
    /// missed approach's hold, or (a missed approach with no hold) its last leg flown.
    pub fn flown_to_end(&self) -> bool {
        let ga = self.events.iter().position(|e| matches!(e.event, Event::GoAround { .. }));
        let held = ga.is_some_and(|g| self.events[g..].iter().any(|e| matches!(e.event, Event::HoldCircuit { n, .. } if n >= 1)));
        self.phase == Phase::Done || held || self.missed_done
    }

    /// Whether the minimums have been reached (they can no longer be changed).
    pub fn minimums_called(&self) -> bool {
        self.minimums_called
    }

    /// The pilot's minimums from the plate (feet MSL), or none for the trainer's
    /// default; false, unchanged, once the minimums have been reached.
    pub fn set_minimums(&mut self, entered_ft: Option<f64>) -> bool {
        if self.minimums_called {
            return false;
        }
        self.minimums = minimums_for(&self.plan, entered_ft);
        true
    }

    /// Everything that happened, in order.
    pub fn events(&self) -> &[Logged] {
        &self.events
    }

    /// Seconds since it started.
    pub fn time(&self) -> f64 {
        self.t
    }

    /// Where it is on the procedure, for the coach and the displays.
    pub fn progress(&self) -> Progress {
        let leg = &self.plan.legs[self.leg.min(self.plan.legs.len() - 1)];
        let to_fix = match (&self.tracks[self.leg].steer, &self.follow) {
            (Steer::Path(_), Some(f)) => Some((f.line.len() - f.s).max(0.0) / NM),
            (Steer::Direct(fx), _) => self.at.map(|a| (*fx - a).length() / NM),
            _ => None,
        };
        Progress {
            phase: self.phase,
            leg: self.leg,
            segment: leg.segment,
            fix: leg.fix.clone(),
            to_fix_nm: to_fix,
            along_nm: self.along_nm,
            cross_nm: self.cross_nm(),
            window: self.plan.window(self.along_nm),
            target_ft: self.target_ft,
            target_kt: self.target_kt,
            path_ft: self.path_ft,
            minimums: self.minimums,
            hold_circuits: self.hold.as_ref().map_or(0, |h| h.circuits),
            want_trk: self.want_trk,
            turn: self.commit,
            want_flaps: self.want_flaps,
            want_gear: self.want_gear,
            speed_kt: self.spd_cmd,
            hand: self.hand,
        }
    }

    /// Across the active leg (right +), nm: the drawn path, the course or the
    /// line direct to the fix from where the leg was taken up, the racetrack.
    fn cross_nm(&self) -> f64 {
        let Some(at) = self.at else { return 0.0 };
        if let Some(f) = &self.follow {
            return f.cross / NM;
        }
        match &self.tracks[self.leg].steer {
            Steer::Course(c) => (at - self.leg_origin).perp_dot(dir(*c)) / NM,
            Steer::Direct(fx) => {
                let d = (*fx - self.leg_origin).normalize_or_zero();
                (at - self.leg_origin).perp_dot(d) / NM
            }
            Steer::Hold(_) => match self.hold.as_ref().map(|h| &h.stage) {
                Some(HoldStage::Loop(f)) if self.hold.as_ref().is_some_and(|h| h.entry_done || !self.hand) => f.cross / NM,
                _ => 0.0,
            },
            _ => 0.0,
        }
    }

// (for the coach: step 3)
#[allow(dead_code)]
    /// Whether the game's ILS is flown (APR) on the final.
    pub fn uses_ils(&self) -> bool {
        self.apr_ok
    }

    /// Lets it fly the localizer and glide slope of `ils` (the game's, for this runway) where they match the plate.
    pub fn use_ils(&mut self, ils: Option<&crate::nav::Station>) {
        let f = &self.plan.final_app;
        self.apr_ok = match (ils, f.course_true, f.glidepath) {
            (Some(st), Some(c), Some(gp)) => self.plan.vertical == VerticalGuidance::Glideslope && f.localizer.is_some() && wrap(st.course - c).abs() < 5.0 && (gp.angle_deg - 3.0).abs() < 0.11,
            _ => false,
        };
    }

    fn log(&mut self, e: Event) {
        log::info!("approach: {:.0} s {e:?}", self.t);
        self.events.push(Logged { t: self.t, event: e });
    }

    fn pos(&self, p: &Plane) -> DVec2 {
        let (la, lo, _) = geo::pos_to_lla(p.pos);
        self.flat.xy((la.to_degrees(), lo.to_degrees()))
    }

    /// The pursuit look-ahead at a ground speed (m/s): long enough for the
    /// autopilot's track loop not to weave, short enough to hold the path.
    fn look(v: f64) -> f64 {
        (v * v / 4.5).max(300.0)
    }

    /// One step. `c` comes in with the pilot's controls and goes out with
    /// what to fly; `ground_h` is the ground's height under the aircraft (m),
    /// if known. Err: it has stopped, the pilot has the aircraft.
    pub fn step(&mut self, p: &mut Plane, ap: &mut Autopilot, nav: Option<&autopilot::Nav>, ground_h: Option<f64>, c: &mut Controls, dt: f64) -> Result<(), Stop> {
        if self.hand {
            self.monitor(p, ground_h, dt);
            return Ok(());
        }
        self.t += dt;
        if c.throttle != 0.0 || c.brake {
            return self.stop(ap, Stop::Pilot);
        }
        let s = State::of(p);
        let pos = self.pos(p);
        self.at = Some(pos);
        let alt_ft = s.alt / FT;
        let thr_ft = self.plan.final_app.runway.as_ref().map_or(0.0, |r| r.elev_ft);
        let ground = ground_h.unwrap_or(thr_ft * FT);

        if matches!(self.phase, Phase::Rollout | Phase::Done) || p.on_ground {
            if (c.pitch.abs() > 0.5 || c.roll.abs() > 0.5 || c.yaw.abs() > 0.5) && self.phase != Phase::Done {
                return self.stop(ap, Stop::Pilot);
            }
            if self.phase != Phase::Rollout && self.phase != Phase::Done {
                self.touchdown(p, ap, &s, pos);
            }
            self.rollout(p, &s, pos, c, dt);
            self.record(p);
            return Ok(());
        }

        // ---- sequencing and the lateral steering
        if self.phase != Phase::Landing {
            self.sequence(p, &s, pos, alt_ft);
        }
        let trk = self.steer(&s, pos, dt);
        ap.gps_trk = Some(trk);
        self.want_trk = Some(self.desired(&s, pos));

        // ---- the phase, the minimums
        let faf = self.plan.final_app.faf;
        if self.phase == Phase::Inbound && faf.is_some_and(|f| self.leg > f) {
            self.phase = Phase::Final;
        }
        // at a decision altitude on the way down through it; at a descent
        // altitude once levelled off there (the autopilot's capture holds it
        // within some 50 ft).
        let at_minimums = alt_ft <= self.minimums.ft + 5.0
            || (self.minimums.kind == MinimumsKind::Descent && alt_ft <= self.minimums.ft + 60.0 && s.vs.abs() < 1.0);
        if self.phase == Phase::Final && at_minimums && !self.minimums_called {
            self.minimums_called = true;
            self.log(Event::MinimumsReached { alt_ft, minimums: self.minimums });
            if self.minimums.kind == MinimumsKind::Decision || self.ending == Ending::Land {
                self.decide(ap, &s, alt_ft, GoAroundAt::Minimums);
            }
        }
        self.after_go_around(alt_ft);

        // ---- APR
        if self.apr_ok && !self.apr_armed && matches!(self.phase, Phase::Inbound | Phase::Final) {
            let f = faf.unwrap_or(self.leg);
            let on_course = self.plan.legs[self.leg].course_true.zip(self.plan.final_app.course_true).is_some_and(|(a, b)| wrap(a - b).abs() < 30.0);
            if self.leg + 1 >= f && on_course {
                // the localizer first (NAV on the ILS): APR, which takes the glide slope
                // at once from below and noses down to it, once the slope is down to the
                // aircraft, so it does not dip under the intercept altitude.
                ap.set_lat(Lat::Nav, &s);
                self.apr_armed = true;
                self.log(Event::ApproachArmed);
            }
        }
        if self.apr_armed && ap.lat == Lat::Nav && ap.nav_cap && matches!(self.phase, Phase::Inbound | Phase::Final) {
            if nav.and_then(|n| n.reading.gs).is_some_and(|g| g < 0.05) {
                ap.set_lat(Lat::Apr, &s);
            }
        }
        if self.apr_armed && matches!(ap.lat, Lat::Apr | Lat::Nav) {
            if ap.nav_cap && !self.events.iter().any(|e| e.event == Event::LocalizerCaptured) {
                self.log(Event::LocalizerCaptured);
            }
            if ap.gs_cap && !self.events.iter().any(|e| e.event == Event::GlideslopeCaptured) {
                self.log(Event::GlideslopeCaptured);
            }
        }

        // On the game's ILS the glide slope takes it down, not the plate's coded path: past the
        // final approach fix the intercept altitude is kept while the slope is still above (its
        // needle up) and until APR has it, for a mile at most. (The game's beam is straight, its
        // angle taken from the localizer's vertical: some 40 ft over the coded path at a 5 nm
        // fix, down that path its needle would only centre a couple of miles out.)
        let gs_wait = self.apr_armed && self.phase == Phase::Final
            && faf.is_some_and(|f| self.along_nm < self.plan.legs[f].along_end_nm + 1.0)
            && match ap.lat {
                Lat::Nav => ap.nav_cap && nav.and_then(|n| n.reading.gs).is_some_and(|g| g >= 0.05),
                Lat::Apr => !ap.gs_cap,
                _ => false,
            };

        // ---- vertical, speed and configuration
        self.vertical(p, ap, &s, pos, alt_ft, ground, gs_wait);
        let (want_flaps, want_gear) = self.speed_and_config(p, ap, &s, alt_ft, dt);
        (self.want_flaps, self.want_gear) = (want_flaps, want_gear);
        self.configure(p, &s, want_flaps, want_gear);

        // ---- the gates and the surprise (approachhand.rs)
        for o in self.instruct(p) {
            match o {
                Order::Log(e) => self.log(e),
                Order::NotInSight => {
                    self.ending = Ending::Missed;
                    self.not_in_sight = true;
                }
                Order::GoAround(at) => {
                    if matches!(self.phase, Phase::Inbound | Phase::Final | Phase::Landing) && !self.flare {
                        self.ending = Ending::Missed;
                        self.go_around(ap, &s, alt_ft, at);
                    }
                }
            }
        }

        // ---- the autopilot flies
        match ap.step(&s, p, nav, (c.pitch, c.roll), dt) {
            Ok(o) => {
                c.pitch = o.pitch;
                c.roll = o.roll;
                c.throttle_set = o.throttle_set;
            }
            Err(Off::Ground) => {
                self.touchdown(p, ap, &s, pos);
                self.rollout(p, &s, pos, c, dt);
                return Ok(());
            }
            Err(Off::Pilot) => return self.stop(ap, Stop::Pilot),
            Err(why) => return self.stop(ap, Stop::Autopilot(why)),
        }
        // power: the go-around's, the flare's idle.
        if self.phase == Phase::GoAround {
            c.throttle_set = Some(1.0);
        }
        if self.flare {
            c.throttle_set = Some(self.flare_power.1);
        }
        self.last_vs = s.vs;
        self.record(p);
        Ok(())
    }

    fn stop(&mut self, ap: &mut Autopilot, why: Stop) -> Result<(), Stop> {
        ap.disengage();
        self.log(Event::HandedOver(why));
        // (from here on it follows the pilot)
        self.hand = true;
        self.flare = false;
        Err(why)
    }

    /// After a go-around: the missed approach once climbing, its altitude, the hold.
    fn after_go_around(&mut self, alt_ft: f64) {
        if self.phase == Phase::GoAround && (alt_ft > self.ga_alt + 400.0 || alt_ft > self.missed_ft - 50.0) {
            self.phase = Phase::Missed;
        }
        if matches!(self.phase, Phase::GoAround | Phase::Missed | Phase::Holding) && !self.missed_reached && alt_ft > self.missed_ft - 60.0 {
            self.missed_reached = true;
            self.log(Event::MissedAltitude { alt_ft });
        }
        if matches!(self.phase, Phase::Missed) && matches!(self.tracks[self.leg].ends, Ends::Never) && matches!(self.tracks[self.leg].steer, Steer::Hold(_)) {
            self.phase = Phase::Holding;
        }
        // the last leg a heading or course until vectored: once settled on it.
        let open = self.leg + 1 >= self.tracks.len() && self.tracks[self.leg].ends == Ends::Never && !matches!(self.tracks[self.leg].steer, Steer::Hold(_));
        let on = self.t - self.leg_since;
        if open && (on >= MISSED_OPEN_S && self.missed_reached || on >= MISSED_OPEN_MAX_S) {
            self.missed_end();
        }
    }

    /// The last leg of a missed approach flown (after a go-around): the end of the procedure, once.
    fn missed_end(&mut self) {
        if !self.missed_done && matches!(self.phase, Phase::GoAround | Phase::Missed) && self.plan.legs[self.leg].segment == Segment::Missed {
            self.missed_done = true;
            self.log(Event::MissedComplete);
        }
    }

    /// Why a go-around is flown, the surprise's "not in sight" in place of the minimums or the missed approach point.
    fn ga_reason(&self, at: GoAroundAt) -> GoAroundAt {
        if self.not_in_sight && matches!(at, GoAroundAt::Minimums | GoAroundAt::MissedApproachPoint) {
            GoAroundAt::NotInSight
        } else {
            at
        }
    }

    /// The instructor's look at the flight (approachhand.rs).
    fn instruct(&mut self, p: &Plane) -> Vec<Order> {
        let prog = self.progress();
        let ac = crate::approachcoach::aircraft_of(p);
        self.ins.step(&crate::approachhand::Look { plan: &self.plan, schedule: &self.schedule, progress: &prog, ac, hand: self.hand })
    }

    /// Notes the flight for the debrief, twice a second.
    fn record(&mut self, p: &Plane) {
        if self.rec.due(self.t) {
            let prog = self.progress();
            let ac = crate::approachcoach::aircraft_of(p);
            self.rec.note(self.t, &self.plan, &prog, &ac);
        }
    }

    // ---------------------------------------------------------------- the pilot flying

    /// One step with the pilot flying: where the flight is on the procedure, what
    /// it should be doing, and what happened; nothing of the aircraft's touched.
    fn monitor(&mut self, p: &Plane, ground_h: Option<f64>, dt: f64) {
        self.t += dt;
        let s = State::of(p);
        let pos = self.pos(p);
        self.at = Some(pos);
        let alt_ft = s.alt / FT;
        let thr_ft = self.plan.final_app.runway.as_ref().map_or(0.0, |r| r.elev_ft);
        let ground = ground_h.unwrap_or(thr_ft * FT);
        // the pilot's flaps and gear.
        let cfg = (p.flap_set, p.gear_down);
        if let Some((f, g)) = self.cfg_seen {
            if f != cfg.0 {
                self.log(Event::Flaps { notch: cfg.0, deg: p.spec.flaps.get(cfg.0 as usize).copied().unwrap_or(0.0) });
            }
            if g != cfg.1 && self.schedule.retractable_gear {
                self.log(Event::Gear { down: cfg.1 });
            }
        }
        self.cfg_seen = Some(cfg);
        if p.on_ground {
            if !matches!(self.phase, Phase::Rollout | Phase::Done) {
                self.phase = Phase::Rollout;
                self.td = Some(self.t);
                let (along, cross) = self.on_strip(pos);
                let sink = -self.last_vs.min(s.vs) * 196.85;
                self.log(Event::Touchdown { sink_fpm: sink, ias_kt: s.ias / KT, from_threshold_m: along, off_centreline_m: cross });
            }
            let since = self.td.map_or(10.0, |t| self.t - t);
            if self.phase == Phase::Rollout && s.gs < 0.5 && since > 3.0 {
                self.phase = Phase::Done;
                let along = self.on_strip(pos).0;
                self.log(Event::Stopped { from_threshold_m: along });
            }
            self.last_vs = s.vs;
            self.record(p);
            return;
        }
        if self.phase != Phase::Landing {
            self.sequence(p, &s, pos, alt_ft);
        }
        let _ = self.steer(&s, pos, dt);
        self.want_trk = Some(self.desired(&s, pos));
        let faf = self.plan.final_app.faf;
        if self.phase == Phase::Inbound && faf.is_some_and(|f| self.leg > f) {
            self.phase = Phase::Final;
        }
        let at_minimums = alt_ft <= self.minimums.ft + 5.0 || (self.minimums.kind == MinimumsKind::Descent && alt_ft <= self.minimums.ft + 60.0 && s.vs.abs() < 1.0);
        if self.phase == Phase::Final && at_minimums && !self.minimums_called {
            self.minimums_called = true;
            self.log(Event::MinimumsReached { alt_ft, minimums: self.minimums });
            if self.minimums.kind == MinimumsKind::Decision || self.ending == Ending::Land {
                if self.ending == Ending::Land && self.can_land() {
                    self.phase = Phase::Landing;
                    self.log(Event::Visual);
                } else {
                    let at = if self.ending == Ending::Land { GoAroundAt::NoLanding } else { GoAroundAt::Minimums };
                    self.call_go_around(alt_ft, at);
                }
            }
        }
        self.after_go_around(alt_ft);
        self.hand_targets(p, &s, pos, alt_ft, ground);
        let (kt, flaps, gear) = self.plan_config(p, &s, alt_ft);
        (self.target_kt, self.want_flaps, self.want_gear) = (kt, flaps, gear);
        let decel = if p.spec.is_jet() { 1.0 } else { 0.7 };
        self.spd_cmd = if matches!(self.phase, Phase::Inbound | Phase::Final | Phase::Landing) && kt < self.spd_cmd { (self.spd_cmd - decel * dt).max(kt) } else { kt };
        for o in self.instruct(p) {
            match o {
                Order::Log(e) => self.log(e),
                Order::NotInSight => {
                    self.ending = Ending::Missed;
                    self.not_in_sight = true;
                }
                Order::GoAround(at) => {
                    if matches!(self.phase, Phase::Inbound | Phase::Final | Phase::Landing) {
                        self.ending = Ending::Missed;
                        self.call_go_around(alt_ft, at);
                    }
                }
            }
        }
        self.last_vs = s.vs;
        self.record(p);
    }

    /// The pilot flying: the go-around is called (and the missed approach coached from here).
    fn call_go_around(&mut self, alt_ft: f64, at: GoAroundAt) {
        self.phase = Phase::GoAround;
        self.ga_alt = alt_ft;
        let at = self.ga_reason(at);
        self.log(Event::GoAround { alt_ft, at });
    }

    /// The pilot flying: the altitude to fly to and the path, as the autopilot would be given them.
    fn hand_targets(&mut self, p: &Plane, s: &State, pos: DVec2, alt_ft: f64, ground: f64) {
        self.path_ft = None;
        match self.phase {
            Phase::GoAround | Phase::Missed | Phase::Holding => {
                self.target_ft = self.missed_ft.max(self.ga_alt);
                return;
            }
            Phase::Landing => {
                if let Some(st) = self.strip {
                    let angle = self.plan.final_app.glidepath.map_or(3.0, |g| g.angle_deg).clamp(2.5, 4.0);
                    let to_aim = (st.thr + st.u * st.aim - pos).dot(st.u);
                    self.path_ft = Some((ground + to_aim.max(0.0) * angle.to_radians().tan() + p.wheel_height()) / FT);
                }
                self.target_ft = ground / FT;
                return;
            }
            _ => {}
        }
        let floor_min = (self.phase == Phase::Final).then_some(self.minimums.ft);
        let mut target = match self.next_rule() {
            Some((_, AltRule::AtOrBelow(x))) if alt_ft <= x => alt_ft,
            Some((_, r)) => r.target(),
            None => floor_min.unwrap_or(alt_ft),
        };
        if let Some((f, ..)) = self.held_floor {
            target = target.max(f);
        }
        let on_final = self.plan.final_app.faf.is_some_and(|f| self.leg > f) && self.phase == Phase::Final;
        if let (Some(g), true) = (self.plan.final_app.glidepath, on_final) {
            let path = g.alt_at(self.along_nm);
            self.path_ft = Some(path);
            if !self.path_on && (alt_ft - path).abs() < 60.0 {
                self.path_on = true;
                self.log(Event::GlidepathIntercepted);
            }
        }
        if let Some(m) = floor_min {
            target = target.max(m);
        }
        let _ = s;
        self.target_ft = target;
    }

    /// The pilot flying a hold: the entry and the circuits counted each time the aircraft
    /// comes back over the fix on the inbound course; true once the hold is to be left.
    fn hand_hold_step(&mut self, s: &State, pos: DVec2, alt_ft: f64, ends: Ends) -> bool {
        let leg_alt = self.plan.legs[self.leg].alt.map(|a| a.rule.target());
        let t = self.t;
        let Some(h) = self.hold.as_mut() else { return true };
        // the guidance's own stages, as the autopilot would fly them: out, then back.
        if let HoldStage::Out { from, .. } = &h.stage {
            if (pos - *from).length() >= h.l {
                let teardrop = h.entry == Entry::Teardrop;
                h.stage = if teardrop { HoldStage::Return(Follow::new(Line::new(vec![h.fix - h.u * (h.l + 4.0 * h.r), h.fix]), pos, 2)) } else { HoldStage::Back };
                let right = (h.side > 0.0) == teardrop;
                self.commit = Some(if right { Turn::Right } else { Turn::Left });
            }
        }
        let Some(h) = self.hold.as_mut() else { return true };
        let rel = pos - h.fix;
        if !h.entry_done && t - h.since >= h.trace.len() as f64 {
            h.trace.push((rel, s.trk));
        }
        let a = rel.dot(h.u);
        let x = rel.perp_dot(h.u);
        let crossed = h.prev_a.is_some_and(|pa| pa < 0.0 && a >= 0.0) && dir(s.trk).dot(h.u) > 0.5 && x.abs() < 1.5 * NM && t - h.since > 45.0;
        h.prev_a = Some(a);
        if !crossed {
            return false;
        }
        // back over the fix: round the racetrack from here.
        let line = h.loop_line();
        h.stage = HoldStage::Loop(Follow { line, seg: 0, s: 0.0, cross: 0.0 });
        let mut log = Vec::new();
        if !h.entry_done {
            h.entry_done = true;
            let turn = if h.side > 0.0 { Turn::Right } else { Turn::Left };
            let flown = crate::approachhand::classify_entry(&h.trace, bearing(h.u), turn);
            log.push(Event::HoldEntryFlown { fix: h.name.clone(), expected: h.entry, flown });
            if flown.unwrap_or(h.entry) == Entry::Direct {
                h.circuits = 1;
                log.push(Event::HoldCircuit { fix: h.name.clone(), n: 1 });
            }
        } else {
            h.circuits += 1;
            log.push(Event::HoldCircuit { fix: h.name.clone(), n: h.circuits });
        }
        self.commit = None;
        for e in log {
            self.log(e);
        }
        match ends {
            Ends::HoldOnce => true,
            Ends::Altitude(ft) => alt_ft >= ft - 50.0 || leg_alt.is_some_and(|a| alt_ft >= a - 50.0),
            _ => false,
        }
    }

    // ---------------------------------------------------------------- lateral

    fn activate(&mut self, k: usize, s: &State, pos: DVec2) {
        self.leg = k;
        self.leg_since = self.t;
        self.leg_origin = pos;
        self.commit = None;
        self.follow = None;
        self.hold = None;
        let seg = self.plan.legs[k].segment;
        if self.seg_now != Some(seg) {
            self.seg_now = Some(seg);
            self.log(Event::SegmentStarted(seg));
        }
        match &self.tracks[k].steer {
            Steer::Path(line) => self.follow = Some(Follow::new(line.clone(), pos, 24)),
            Steer::Hold(h) => {
                let v = s.gs.max(tas(self.schedule.hold_at(s.alt / FT).0.max(self.target_kt) * KT, s.alt)) * 1.05;
                let r = turn_radius(v);
                let l = h.leg_nm(v / KT) * NM;
                let u = dir(h.inbound_true);
                let entry = hold_entry(s.trk, h.inbound_true, h.turn);
                let sd = side(h.turn);
                let mut run = HoldRun { fix: self.flat.xy(h.pos), u, side: sd, l, r, entry, stage: HoldStage::Back, circuits: 0, name: h.fix.clone(), since: self.t, trace: Vec::new(), prev_a: None, entry_done: false };
                run.stage = match entry {
                    Entry::Direct => {
                        let line = run.loop_line();
                        // (joining where it is: on the turn outbound, mostly)
                        let n_first = (line.pts.len() / 4).max(2);
                        let (seg, sa, cross) = line.nearest(pos, 0, n_first);
                        HoldStage::Loop(Follow { line, seg, s: sa, cross })
                    }
                    Entry::Teardrop => HoldStage::Out { from: pos, course: (h.inbound_true + 180.0 - sd * 30.0).rem_euclid(360.0) },
                    Entry::Parallel => HoldStage::Out { from: pos, course: (h.inbound_true + 180.0).rem_euclid(360.0) },
                };
                self.log(Event::HoldEntered { fix: h.fix.clone(), entry });
                self.hold = Some(run);
            }
            _ => {}
        }
        // a coded turn direction the short way round would not keep: held to. (A procedure
        // turn's, a hold's and an arc's are their own shape's, drawn into their paths.)
        let own = matches!(self.plan.legs[k].pt.as_str(), "PI" | "HF" | "HA" | "HM" | "RF" | "AF");
        if let (Some(t @ (Turn::Left | Turn::Right)), false) = (self.plan.legs[k].turn, own) {
            let want = self.desired(s, pos);
            if side(t) * wrap(want - s.trk) < -10.0 {
                self.commit = Some(t);
            }
        }
    }

    /// The track the leg wants, before any coded turn direction.
    fn desired(&self, s: &State, pos: DVec2) -> f64 {
        let look = Self::look(s.gs.max(30.0));
        match &self.tracks[self.leg].steer {
            Steer::Path(_) => self.follow.as_ref().map_or(s.trk, |f| f.track(pos, look)),
            Steer::Course(c) => *c,
            Steer::Direct(f) => bearing(*f - pos),
            Steer::Point => s.trk,
            Steer::Hold(_) => {
                let Some(h) = &self.hold else { return s.trk };
                match &h.stage {
                    HoldStage::Out { course, .. } => *course,
                    HoldStage::Return(f) | HoldStage::Loop(f) => f.track(pos, look.min(h.r * 0.9)),
                    HoldStage::Back => bearing(h.fix - pos),
                }
            }
        }
    }

    /// The track to fly now.
    fn steer(&mut self, s: &State, pos: DVec2, dt: f64) -> f64 {
        if self.phase == Phase::Landing {
            if let Some(st) = self.strip {
                let line = Line::new(vec![st.thr - st.u * 30_000.0, st.thr + st.u * st.len]);
                let f = Follow::new(line, pos, 2);
                // and the offset that the autopilot's track loop leaves (a propeller's
                // swirl, a crosswind) taken out over some seconds: 0.02° a metre-second, at most 5°.
                let off = self.on_strip(pos).1;
                self.land_i = (self.land_i + off * dt).clamp(-250.0, 250.0);
                return (f.track(pos, Self::look(s.gs.max(30.0))) - 0.02 * self.land_i).rem_euclid(360.0);
            }
        }
        if let Some(f) = self.follow.as_mut() {
            f.update(pos);
        }
        if let Some(h) = self.hold.as_mut() {
            if let HoldStage::Return(f) | HoldStage::Loop(f) = &mut h.stage {
                f.update(pos);
            }
        }
        let want = self.desired(s, pos);
        if let Some(t) = self.commit {
            let err = wrap(want - s.trk) * side(t);
            if err > 0.0 && err < 150.0 {
                self.commit = None;
            } else {
                return (s.trk + side(t) * 60.0).rem_euclid(360.0);
            }
        }
        want
    }

    /// Passes legs that are done, in turn.
    fn sequence(&mut self, p: &Plane, s: &State, pos: DVec2, alt_ft: f64) {
        for _ in 0..4 {
            let k = self.leg;
            if let Some(f) = &self.follow {
                let l = &self.plan.legs[k];
                let frac = if f.line.len() > 1.0 { f.s / f.line.len() } else { 0.0 };
                self.along_nm = l.along_start_nm + frac * l.length_nm;
            } else {
                self.along_nm = self.plan.legs[k].along_start_nm;
            }
            if self.held_floor.is_some_and(|(_, fix, b)| (pos - fix).dot(b) >= 0.0) {
                self.held_floor = None;
            }
            if !self.leg_done(s, pos, alt_ft) {
                break;
            }
            let (fix, floor) = (self.plan.legs[k].fix.clone(), self.plan.legs[k].alt.and_then(|a| a.rule.floor()));
            if let Some(fix) = fix {
                if !matches!(self.tracks[k].steer, Steer::Hold(_)) {
                    self.log(Event::FixCrossed { leg: k, fix, alt_ft, ias_kt: s.ias / KT });
                }
            }
            // the missed approach point: a landing goes on visually, else the go-around.
            if Some(k) == self.plan.final_app.map && matches!(self.phase, Phase::Inbound | Phase::Final) {
                let at = if self.ending == Ending::Land && self.can_land() { None } else if self.ending == Ending::Land { Some(GoAroundAt::NoLanding) } else { Some(GoAroundAt::MissedApproachPoint) };
                match at {
                    None => {
                        self.phase = Phase::Landing;
                        self.log(Event::Visual);
                        return;
                    }
                    Some(at) => {
                        self.phase = Phase::GoAround;
                        self.ga_alt = alt_ft;
                        let at = self.ga_reason(at);
                        self.log(Event::GoAround { alt_ft, at });
                    }
                }
            }
            if k + 1 >= self.tracks.len() {
                self.missed_end();
                break;
            }
            // a fly-by fix is left before it is reached: the floor of the way to it holds until the turn is half done.
            let turn_from = self.end_course(k).zip(self.end_point(k));
            let _ = p;
            self.activate(k + 1, s, pos);
            if let (Ends::Fix { over: false }, Some(fl), Some((c_in, fix))) = (self.tracks[k].ends, floor, turn_from) {
                let c_out = self.desired(s, pos);
                let b = (dir(c_in) + dir(c_out)).normalize_or(dir(c_out));
                if (pos - fix).dot(b) < 0.0 {
                    self.held_floor = Some((fl.max(self.held_floor.map_or(f64::MIN, |h| h.0)), fix, b));
                }
            }
        }
    }

    /// Whether the trainer lands from this approach: a straight-in to a runway it knows.
    fn can_land(&self) -> bool {
        self.strip.is_some() && !self.plan.circling
    }

    /// Whether the active leg is done.
    fn leg_done(&mut self, s: &State, pos: DVec2, alt_ft: f64) -> bool {
        let k = self.leg;
        let v = s.gs.max(30.0);
        match (&self.tracks[k].steer, self.tracks[k].ends) {
            (Steer::Point, _) => true,
            (_, Ends::Never) if !matches!(self.tracks[k].steer, Steer::Hold(_)) => false,
            (_, Ends::Altitude(ft)) if !matches!(self.tracks[k].steer, Steer::Hold(_)) => alt_ft >= ft - 30.0,
            (Steer::Path(_), Ends::Fix { over }) => {
                let Some(f) = &self.follow else { return true };
                let lead = if over { 0.0 } else { self.lead(k, v) };
                f.s >= f.line.len() - lead
            }
            (Steer::Course(_), Ends::Fix { .. }) => false,
            (Steer::Direct(fx), Ends::Fix { over }) => {
                let to = *fx - pos;
                let lead = if over { 0.0 } else { self.lead(k, v) };
                let ahead = to.dot(dir(s.trk));
                to.length() < lead.max(v * 2.0) || (ahead < 0.0 && to.length() < 3.0 * NM)
            }
            (Steer::Hold(_), ends) if self.hand => self.hand_hold_step(s, pos, alt_ft, ends),
            (Steer::Hold(_), ends) => self.hold_step(pos, alt_ft, ends),
            _ => false,
        }
    }

    /// Moves through a hold's stages; true once it is to be left (at its fix).
    fn hold_step(&mut self, pos: DVec2, alt_ft: f64, ends: Ends) -> bool {
        let leg_alt = self.plan.legs[self.leg].alt.map(|a| a.rule.target());
        let Some(h) = self.hold.as_mut() else { return true };
        let mut at_fix = false;
        let mut circuit = None;
        match &mut h.stage {
            HoldStage::Out { from, .. } => {
                if (pos - *from).length() >= h.l {
                    h.stage = match h.entry {
                        Entry::Teardrop => {
                            let line = Line::new(vec![h.fix - h.u * (h.l + 4.0 * h.r), h.fix]);
                            HoldStage::Return(Follow::new(line, pos, 2))
                        }
                        _ => HoldStage::Back,
                    };
                    if h.entry == Entry::Teardrop {
                        self.commit = Some(if h.side > 0.0 { Turn::Right } else { Turn::Left });
                    } else {
                        self.commit = Some(if h.side > 0.0 { Turn::Left } else { Turn::Right });
                    }
                }
            }
            HoldStage::Return(f) => {
                if f.s >= f.line.len() {
                    at_fix = true;
                }
            }
            HoldStage::Back => {
                let to = h.fix - pos;
                if to.length() < 0.25 * NM.min(h.r) || to.length() < 150.0 {
                    at_fix = true;
                }
            }
            HoldStage::Loop(f) => {
                let per = f.line.len() / 2.0;
                if f.s >= per {
                    // round once: back to the first circuit's measure.
                    let n = f.line.pts.len() / 2;
                    f.s -= per;
                    f.seg = f.seg.saturating_sub(n);
                    h.circuits += 1;
                    circuit = Some(h.circuits);
                    at_fix = true;
                }
            }
        }
        if at_fix && !matches!(h.stage, HoldStage::Loop(_)) {
            // the entry done: round the racetrack from the fix.
            let line = h.loop_line();
            h.stage = HoldStage::Loop(Follow { line, seg: 0, s: 0.0, cross: 0.0 });
        }
        let (name, entry, circuits) = (h.name.clone(), h.entry, h.circuits);
        if let Some(n) = circuit {
            self.log(Event::HoldCircuit { fix: name, n });
        }
        if !at_fix {
            return false;
        }
        match ends {
            // in lieu of a procedure turn: the entry is the reversal, or once round after a direct one.
            Ends::HoldOnce => entry != Entry::Direct || circuits >= 1,
            Ends::Altitude(ft) => alt_ft >= ft - 50.0 || leg_alt.is_some_and(|a| alt_ft >= a - 50.0),
            _ => false,
        }
    }

    /// How far before a fly-by fix to start the turn onto the next leg (m).
    fn lead(&self, k: usize, v: f64) -> f64 {
        let Some(out) = self.end_course(k) else { return 0.0 };
        let Some(next) = (k + 1..self.tracks.len()).find(|&j| !matches!(self.tracks[j].steer, Steer::Point)) else { return 0.0 };
        let end = match &self.tracks[k].steer {
            Steer::Path(l) => *l.pts.last().unwrap(),
            Steer::Direct(f) => *f,
            _ => return 0.0,
        };
        let inc = match &self.tracks[next].steer {
            Steer::Path(l) => l.course_at(0.0),
            Steer::Course(c) => *c,
            Steer::Direct(f) => bearing(*f - end),
            _ => return 0.0,
        };
        let turn = wrap(inc - out);
        if let Some(t @ (Turn::Left | Turn::Right)) = self.plan.legs[next].turn {
            if side(t) * turn < -5.0 {
                return 0.0;
            }
        }
        if turn.abs() > 120.0 {
            return 0.0;
        }
        (turn_radius(v) * (turn.abs() / 2.0).to_radians().tan()).min(3.0 * NM)
    }

    fn end_point(&self, k: usize) -> Option<DVec2> {
        match &self.tracks[k].steer {
            Steer::Path(l) => l.pts.last().copied(),
            Steer::Direct(f) => Some(*f),
            _ => None,
        }
    }

    fn end_course(&self, k: usize) -> Option<f64> {
        match &self.tracks[k].steer {
            Steer::Path(l) => Some(l.course_at(l.len())),
            Steer::Direct(f) => Some(bearing(*f - self.follow.as_ref().map_or(*f - DVec2::Y, |x| x.line.pts[0]))),
            Steer::Course(c) => Some(*c),
            _ => None,
        }
    }

    // ---------------------------------------------------------------- vertical

    /// The next altitude restriction from the active leg on, up to the missed approach point.
    fn next_rule(&self) -> Option<(usize, AltRule)> {
        let end = if matches!(self.phase, Phase::Inbound | Phase::Final | Phase::Landing) { self.plan.final_app.map.unwrap_or(self.plan.legs.len() - 1) } else { self.plan.legs.len() - 1 };
        (self.leg..=end.max(self.leg)).find_map(|j| self.plan.legs.get(j).and_then(|l| l.alt.map(|a| (j, a.rule))))
    }

    /// `gs_wait`: on the game's ILS past the final approach fix, the glide slope not yet captured, waited for level.
    fn vertical(&mut self, p: &Plane, ap: &mut Autopilot, s: &State, pos: DVec2, alt_ft: f64, ground: f64, gs_wait: bool) {
        let gs = s.gs.max(20.0);
        let nominal = gs * 3f64.to_radians().tan();
        let max_down = self.schedule.max_descent_fpm / 196.85;
        let climb = self.schedule.climb_fpm / 196.85;
        self.path_ft = None;
        match self.phase {
            Phase::GoAround | Phase::Missed | Phase::Holding => {
                // up to the missed approach altitude, never back down below where the go-around started.
                let target = self.missed_ft.max(self.ga_alt);
                // the power comes up first: the climb as the speed allows (the go-around's
                // speed, then the climb's: slower than it, the climb gives way for the
                // speed to build and the flaps to come up, as the handbooks have it).
                let want = if self.phase == Phase::GoAround { self.schedule.ga_kt } else { self.target_kt };
                let short = (want - 5.0 - s.ias / KT).max(0.0);
                let rate = (climb * (1.0 - short / 15.0)).max(1.0);
                self.set_alt(ap, s, target * FT, rate);
                return;
            }
            Phase::Landing => {
                self.landing_vertical(p, ap, s, pos, ground, nominal);
                return;
            }
            _ => {}
        }
        if ap.vert == Vert::Gs {
            self.target_ft = self.minimums.ft;
            return;
        }
        // a decision altitude is decided on the way through it (with a margin
        // under it, for the decision to be taken); a descent altitude is flown level.
        let floor_min = match (self.phase, self.minimums.kind) {
            (Phase::Final, MinimumsKind::Decision) => Some(self.minimums.ft - 50.0),
            (Phase::Final, MinimumsKind::Descent) => Some(self.minimums.ft),
            _ => None,
        };
        let next = self.next_rule();
        // the restriction ahead: down (or up) to its lower edge, at a 3° descent or what it takes.
        let mut target = match next {
            Some((_, AltRule::AtOrBelow(x))) if alt_ft <= x => alt_ft.min(self.target_ft.max(alt_ft - 1.0)),
            Some((_, r)) => r.target(),
            None => floor_min.unwrap_or(alt_ft),
        };
        if let Some((f, ..)) = self.held_floor {
            target = target.max(f);
        }
        let gp = self.plan.final_app.glidepath;
        let faf = self.plan.final_app.faf;
        let on_final = faf.is_some_and(|f| self.leg > f) && self.phase == Phase::Final;
        if let (Some(g), true) = (gp, on_final) {
            // down the plate's vertical path, never below the step-downs or the minimums, never climbing to it.
            let path = g.alt_at(self.along_nm);
            self.path_ft = Some(path);
            if gs_wait {
                // level at the intercept altitude (the final approach fix's) for the slope to come down.
                let hold = faf.and_then(|f| self.plan.legs[f].alt).map_or(alt_ft, |a| a.rule.target()).max(target);
                self.set_alt(ap, s, hold * FT, nominal);
                return;
            }
            let floor = target.max(floor_min.unwrap_or(f64::MIN));
            let vs = (-gs * g.angle_deg.to_radians().tan() + 0.15 * (path - alt_ft) * FT).clamp(-max_down * 1.3, 0.0);
            if !self.path_on && (alt_ft - path).abs() < 60.0 {
                self.path_on = true;
                self.log(Event::GlidepathIntercepted);
            }
            self.target_ft = floor;
            self.fly_vs(ap, s, floor * FT, vs);
            return;
        }
        if let Some(m) = floor_min {
            target = target.max(m);
        }
        let dist = next.map(|(j, _)| (self.plan.legs[j].along_end_nm - self.along_nm).max(0.0) * NM).unwrap_or(f64::INFINITY);
        let to_go = (alt_ft - target) * FT;
        let need = if dist.is_finite() { to_go / (dist / gs).max(1.0) } else { 0.0 };
        let rate = if to_go > 0.0 { nominal.max(need * 1.15).min(max_down) } else { climb };
        self.set_alt(ap, s, target * FT, rate);
    }

    /// To an altitude (m) at a rate (m/s), captured: the autopilot's VS and ALT.
    fn set_alt(&mut self, ap: &mut Autopilot, s: &State, alt: f64, rate: f64) {
        self.target_ft = alt / FT;
        if ap.vert == Vert::Gs {
            return;
        }
        let near = (s.alt - alt).abs() < 15.0;
        if ap.vert == Vert::Alt && (ap.holding() - alt).abs() < 3.0 {
            ap.alt = alt;
            return;
        }
        if near && ap.vert == Vert::Alt {
            ap.alt = alt;
            ap.set_vert(Vert::Alt, s);
            return;
        }
        let vs = if alt > s.alt { rate.abs() } else { -rate.abs() };
        self.fly_vs(ap, s, alt, vs);
    }

    fn fly_vs(&mut self, ap: &mut Autopilot, s: &State, alt: f64, vs: f64) {
        if ap.vert == Vert::Gs {
            return;
        }
        if (ap.alt - alt).abs() > 25.0 {
            ap.alt_cap = false;
        }
        ap.alt = alt;
        if ap.vert != Vert::Vs {
            if ap.vert == Vert::Alt && (ap.holding() - alt).abs() < 3.0 {
                return;
            }
            ap.vs = vs;
            ap.set_vert(Vert::Vs, s);
        }
        ap.vs = vs;
    }

    /// Down to the runway: the visual path to the aim point, then the flare.
    fn landing_vertical(&mut self, p: &Plane, ap: &mut Autopilot, s: &State, pos: DVec2, ground: f64, nominal: f64) {
        let Some(st) = self.strip else { return };
        let wheels = s.alt - ground - p.wheel_height();
        let jet = p.spec.is_jet();
        // (a jet's flare starts higher and slower, its autopilot's pitch lagging the
        // heavier aircraft: from some 50 ft for an airliner at 750 fpm, 25 ft for a light aircraft)
        let tau = if jet { 4.0 } else { 2.2 };
        let vs_app = nominal.max(1.5);
        let h_flare = (vs_app * tau).clamp(4.0, 18.0);
        // (and not on a ground height far from the runway's published one)
        let near_runway = s.alt - st_elev(&self.plan) - p.wheel_height() < h_flare + 30.0;
        if !self.flare && wheels < h_flare && near_runway {
            self.flare = true;
            self.flare_power = (p.throttle, p.throttle);
            self.log(Event::Flare { height_ft: wheels / FT });
            if ap.vert == Vert::Gs || ap.lat == Lat::Apr {
                ap.set_lat(Lat::Gps, s);
            }
            ap.at = false;
        }
        if self.flare {
            // the power: a jet's held to some 12 ft and then closed, a light aircraft's eased off all the way down.
            let ease = if jet { (wheels / 4.0).clamp(0.0, 1.0) } else { (wheels / h_flare).clamp(0.0, 1.0) };
            self.flare_power.1 = self.flare_power.0 * ease;
            let vs_td = if jet { 0.7 } else { 0.35 };
            let vs = -(vs_td + wheels.max(0.0) / tau);
            self.target_ft = ground / FT;
            self.fly_vs(ap, s, ground - 100.0, vs.min(-0.1));
            return;
        }
        if ap.vert == Vert::Gs {
            return;
        }
        let angle = self.plan.final_app.glidepath.map_or(3.0, |g| g.angle_deg).clamp(2.5, 4.0);
        let to_aim = (st.thr + st.u * st.aim - pos).dot(st.u);
        let path = ground + to_aim.max(0.0) * angle.to_radians().tan() + p.wheel_height();
        self.path_ft = Some(path / FT);
        let vs = (-s.gs * angle.to_radians().tan() + 0.15 * (path - s.alt)).clamp(-2.0 * nominal - 1.0, 0.5);
        self.target_ft = ground / FT;
        self.fly_vs(ap, s, ground - 100.0, vs);
    }

    /// At the minimums: on to land, or the go-around.
    fn decide(&mut self, ap: &mut Autopilot, s: &State, alt_ft: f64, at: GoAroundAt) {
        if self.ending == Ending::Land && self.can_land() {
            self.phase = Phase::Landing;
            self.log(Event::Visual);
            return;
        }
        let at = if self.ending == Ending::Land { GoAroundAt::NoLanding } else { at };
        self.go_around(ap, s, alt_ft, at);
    }

    fn go_around(&mut self, ap: &mut Autopilot, s: &State, alt_ft: f64, at: GoAroundAt) {
        self.phase = Phase::GoAround;
        self.ga_alt = alt_ft;
        let at = self.ga_reason(at);
        self.log(Event::GoAround { alt_ft, at });
        if matches!(ap.lat, Lat::Apr | Lat::Nav) {
            ap.set_lat(Lat::Gps, s);
        }
        ap.at = false;
        ap.alt_cap = false;
        ap.vs = 1.0;
        ap.set_vert(Vert::Vs, s);
    }

    // ---------------------------------------------------------------- speed and configuration

    /// The speed to fly and the flaps and gear wanted, by where it is.
    fn speed_and_config(&mut self, p: &mut Plane, ap: &mut Autopilot, s: &State, alt_ft: f64, dt: f64) -> (u8, bool) {
        let (kt, flaps, gear) = self.plan_config(p, s, alt_ft);
        self.target_kt = kt;
        // slowing down a knot a second (a light aircraft's 0.7), not all at once: the
        // power stays on, the nose does not come up into the slow side of the curve.
        let decel = if p.spec.is_jet() { 1.0 } else { 0.7 };
        self.spd_cmd = if matches!(self.phase, Phase::Inbound | Phase::Final | Phase::Landing) && kt < self.spd_cmd { (self.spd_cmd - decel * dt).max(kt) } else { kt };
        match self.phase {
            Phase::GoAround => ap.at = false,
            Phase::Landing if self.flare => ap.at = false,
            _ => {
                ap.at = true;
                ap.spd = self.spd_cmd * KT;
            }
        }
        // the speedbrake to slow a fast jet coming down.
        let has_sb = p.spec.spoiler_cd > 0.0 && p.spec.chute.is_none() && p.spec.is_jet();
        if has_sb {
            let over = s.ias / KT - self.spd_cmd;
            let want = matches!(self.phase, Phase::Inbound | Phase::Final) && over > 12.0 && s.vs < -1.0 && alt_ft > self.minimums.ft + 1000.0;
            let out = p.speedbrake > 0.0;
            if want && !out {
                p.speedbrake = 0.5;
                self.log(Event::Speedbrake { out: true });
            } else if out && (!want && over < 4.0 || !matches!(self.phase, Phase::Inbound | Phase::Final) || alt_ft < self.minimums.ft + 1000.0) {
                p.speedbrake = 0.0;
                self.log(Event::Speedbrake { out: false });
            }
        }
        (flaps, gear)
    }

    /// The speed to fly and the flaps and gear the schedule wants, by where the flight is.
    fn plan_config(&self, p: &Plane, s: &State, alt_ft: f64) -> (f64, u8, bool) {
        let sc = &self.schedule;
        let thr_along = self.plan.final_app.threshold_along_nm;
        let faf = self.plan.final_app.faf;
        let faf_along = faf.map(|f| self.plan.legs[f].along_end_nm);
        let d_thr = thr_along.map(|t| t - self.along_nm).unwrap_or(f64::INFINITY);
        let faf_d = match (thr_along, faf_along) {
            (Some(t), Some(f)) => (t - f).max(0.0),
            _ => 5.0,
        };
        let seg = self.plan.legs[self.leg].segment;
        let past_reversal = faf.is_none_or(|f| self.leg >= f);
        let (mut kt, flaps, gear) = match self.phase {
            Phase::Inbound | Phase::Final => {
                if past_reversal && (d_thr <= faf_d + 1.0 || self.phase == Phase::Final || self.apr_armed && self.events.iter().any(|e| e.event == Event::GlideslopeCaptured)) {
                    (sc.final_kt, sc.landing_flaps, true)
                } else if past_reversal && d_thr <= faf_d + 2.5 {
                    (sc.approach_kt, sc.approach_flaps, true)
                } else if seg != Segment::Initial || d_thr < 15.0 {
                    (sc.approach_kt, sc.approach_flaps, false)
                } else {
                    (sc.clean_kt, 0, false)
                }
            }
            Phase::Landing => (sc.final_kt, sc.landing_flaps, true),
            Phase::GoAround => (sc.ga_kt, sc.go_around_flaps.min(p.flap_set), p.gear_down && !(s.vs > 1.0 && alt_ft > self.ga_alt + 30.0)),
            Phase::Missed => (sc.climb_kt, 0, false),
            // (within the FAA's holding speeds at the missed approach altitude, with flaps where that is slow)
            Phase::Holding => {
                let (kt, flaps) = sc.hold_at(self.missed_ft);
                (kt, flaps, false)
            }
            Phase::Rollout | Phase::Done => (0.0, p.flap_set, true),
        };
        if let Some(approachplan::SpeedLimit::AtOrBelow(x) | approachplan::SpeedLimit::At(x)) = self.plan.legs[self.leg].speed {
            if matches!(self.phase, Phase::Inbound) {
                kt = kt.min(x);
            }
        }
        // slower first where the next notch is not out yet.
        if p.flap_set < flaps {
            kt = kt.min(vfe_kt(p.spec, p.flap_set + 1) - 10.0);
        }
        (kt, flaps, gear)
    }

    /// Flaps a notch at a time inside their speeds, and the gear.
    fn configure(&mut self, p: &mut Plane, s: &State, want_flaps: u8, want_gear: bool) {
        let ias = s.ias / KT;
        let gap = if self.phase == Phase::GoAround { 1.0 } else { 2.5 };
        if self.t - self.cfg_t > gap {
            let n = p.flap_set;
            if n < want_flaps && ias < vfe_kt(p.spec, n + 1) - 4.0 {
                p.set_flaps(1);
            } else if n > want_flaps {
                let retracting = matches!(self.phase, Phase::GoAround | Phase::Missed | Phase::Holding);
                let slow_ok = !retracting || ias >= self.schedule.retract_kt.get(n as usize).copied().unwrap_or(0.0) || self.phase == Phase::GoAround && n > self.schedule.go_around_flaps;
                if slow_ok {
                    p.set_flaps(-1);
                }
            }
            if p.flap_set != n {
                self.cfg_t = self.t;
                let deg = p.spec.flaps.get(p.flap_set as usize).copied().unwrap_or(0.0);
                self.log(Event::Flaps { notch: p.flap_set, deg });
            }
        }
        if self.schedule.retractable_gear && p.gear_down != want_gear {
            p.toggle_gear();
            if p.gear_down == want_gear {
                self.log(Event::Gear { down: want_gear });
            }
        }
    }

    // ---------------------------------------------------------------- on the runway

    fn touchdown(&mut self, p: &mut Plane, ap: &mut Autopilot, s: &State, pos: DVec2) {
        ap.disengage();
        ap.lat = Lat::Roll;
        ap.vert = Vert::Pitch;
        self.phase = Phase::Rollout;
        self.flare = false;
        self.td = Some(self.t);
        let (along, cross) = self.on_strip(pos);
        let sink = -self.last_vs.min(s.vs) * 196.85;
        self.log(Event::Touchdown { sink_fpm: sink, ias_kt: s.ias / KT, from_threshold_m: along, off_centreline_m: cross });
        p.speedbrake = 0.0;
    }

    /// Along the runway from its threshold and off its centreline (right +), m.
    fn on_strip(&self, pos: DVec2) -> (f64, f64) {
        match self.strip {
            Some(st) => {
                let d = pos - st.thr;
                (d.dot(st.u), d.perp_dot(st.u))
            }
            None => (0.0, 0.0),
        }
    }

    /// Straight down the centreline, nose down, the brakes on, to a stop.
    fn rollout(&mut self, p: &mut Plane, s: &State, pos: DVec2, c: &mut Controls, _dt: f64) {
        let since = self.td.map_or(10.0, |t| self.t - t);
        let (along, cross) = self.on_strip(pos);
        let course = self.strip.map_or(s.hdg, |st| st.course);
        // wings level, the nose wheel down, steering for the centreline.
        c.roll = (-s.bank * 3.0 - s.roll_rate * 0.8).clamp(-1.0, 1.0);
        c.pitch = if since < 1.5 { 0.0 } else { -0.4 };
        let yaw_rate = -p.omega.y;
        let speed = s.gs;
        let k = (20.0 / speed.max(8.0)).clamp(0.3, 2.0);
        c.yaw = ((wrap(course - s.hdg) * 0.06 - cross * 0.03) * k - yaw_rate * 1.5).clamp(-1.0, 1.0);
        c.throttle_set = Some(0.0);
        c.throttle = 0.0;
        let braking = since > 2.0 && speed > 0.3;
        let b = if p.spec.is_jet() { 0.55 } else { 0.7 };
        c.brake_left = if braking || self.stopped { b } else { 0.0 };
        c.brake_right = c.brake_left;
        let fan_reverse = matches!(&p.spec.engine, crate::aircraft::Engine::Fan(f) if f.reverse > 0.0);
        c.reverse = fan_reverse && speed > 30.0 && since > 1.0;
        if speed < 0.5 && !self.stopped && since > 3.0 {
            self.stopped = true;
            self.phase = Phase::Done;
            self.log(Event::Stopped { from_threshold_m: along });
            p.parking_brake = true;
        }
    }
}

/// The runway threshold's published elevation (m).
fn st_elev(plan: &ApproachPlan) -> f64 {
    plan.final_app.runway.as_ref().map_or(0.0, |r| r.elev_ft) * FT
}

/// How each leg of a plan is flown.
fn tracks(plan: &ApproachPlan, flat: &Flat, start: DVec2) -> Vec<Track> {
    let n = plan.legs.len();
    let mut out: Vec<Track> = Vec::with_capacity(n);
    for (i, l) in plan.legs.iter().enumerate() {
        let pts: Vec<DVec2> = l.path.iter().map(|q| flat.xy(*q)).collect();
        let fix = l.fix_pos.map(|q| flat.xy(q));
        let next_hold = plan.legs.get(i + 1).is_some_and(|m| matches!(m.shape, Shape::Hold(_)));
        let over = l.fly_over || next_hold;
        let alt_end = l.alt.map(|a| a.rule.target());
        let course = l.course_true.or_else(|| (pts.len() >= 2).then(|| bearing(pts[pts.len() - 1] - pts[0])));
        let t = match (l.pt.as_str(), &l.shape) {
            (_, Shape::Hold(h)) => Track {
                steer: Steer::Hold(h.clone()),
                ends: match h.kind {
                    HoldKind::UntilCleared => Ends::Never,
                    HoldKind::UntilAltitude => Ends::Altitude(alt_end.unwrap_or(0.0)),
                    HoldKind::InLieuOfProcedureTurn => Ends::HoldOnce,
                },
            },
            _ if i == 0 => {
                let f = fix.unwrap_or_else(|| flat.xy(l.end));
                Track { steer: Steer::Path(Line::new(vec![start, f])), ends: Ends::Fix { over } }
            }
            ("DF", _) => match fix {
                Some(f) => Track { steer: Steer::Direct(f), ends: Ends::Fix { over } },
                None => Track { steer: Steer::Point, ends: Ends::Fix { over } },
            },
            ("CA" | "FA" | "VA", _) => match (course, alt_end) {
                (Some(c), Some(a)) => Track { steer: Steer::Course(c), ends: Ends::Altitude(a) },
                (Some(c), None) => Track { steer: Steer::Course(c), ends: Ends::Altitude(0.0) },
                _ => Track { steer: Steer::Point, ends: Ends::Fix { over } },
            },
            ("FM" | "VM", _) => match course {
                Some(c) => Track { steer: Steer::Course(c), ends: Ends::Never },
                None => Track { steer: Steer::Point, ends: Ends::Never },
            },
            // An IF in mid-procedure (after a procedure turn) carries the
            // path from the turn's end to its fix, and is flown like a TF.
            _ => {
                let line = Line::new(pts);
                if line.ok() {
                    Track { steer: Steer::Path(line), ends: Ends::Fix { over } }
                } else {
                    Track { steer: Steer::Point, ends: Ends::Fix { over } }
                }
            }
        };
        out.push(t);
    }
    out
}

// ---------------------------------------------------------------- in the game

/// A trainer flight as the command line asks for it (--fly-approach and its options).
#[derive(Clone, Debug, PartialEq)]
pub struct Setup {
    pub airport: String,
    /// The approach's CIFP ident (I28R, R28LY, S19R) or a generated one (G25L).
    pub approach: String,
    pub transition: Option<String>,
    pub ending: Ending,
    /// The pilot's DA or MDA from the plate, feet MSL; never guessed.
    pub minimums_ft: Option<f64>,
    /// Seconds of the procedure flown before the picture starts (stopping short of the landing);
    /// infinite: up to the final approach fix (`--approach-skip final`, a video's start).
    pub skip_secs: f64,
    /// The local hour (--time), else noon.
    pub hour: Option<f64>,
    /// The weather was given (--weather): else clear skies.
    pub weather_given: bool,
    /// The briefing opens, paused, once the flight is loaded (not for scripted shots and recordings).
    pub brief: bool,
    /// The briefing page it opens on (`--pause-menu briefing:N`, for scripted shots).
    pub brief_page: usize,
    /// Who flies: the autopilot (watch) or the pilot.
    pub mode: Mode,
    /// "Maybe": the trainer decides from this seed whether there is a go-around, and does not say.
    pub surprise: Option<u64>,
    /// The pilot flying: a scripted student in the pilot's seat (`--approach-student`, for pictures and checks).
    pub student: Option<Faults>,
}

impl Setup {
    /// `AIRPORT,APPROACH[,TRANSITION]`.
    pub fn parse(arg: &str) -> Result<Setup, String> {
        let parts: Vec<&str> = arg.split(',').map(str::trim).collect();
        if parts.len() < 2 || parts.len() > 3 || parts.iter().any(|p| p.is_empty()) {
            return Err(format!("--fly-approach: expected AIRPORT,APPROACH[,TRANSITION], got '{arg}'"));
        }
        Ok(Setup {
            airport: parts[0].to_uppercase(),
            approach: parts[1].to_uppercase(),
            transition: parts.get(2).map(|t| t.to_uppercase()),
            ending: Ending::Land,
            minimums_ft: None,
            skip_secs: 0.0,
            hour: None,
            weather_given: false,
            brief: true,
            brief_page: 0,
            mode: Mode::Watch,
            surprise: None,
            student: None,
        })
    }
}

/// A trainer flight in the game: the flyer, its coach, and whether it still has the aircraft.
pub struct Session {
    pub flyer: Flyer,
    /// Flying; false once it has stopped or handed over (the flight's log is kept).
    pub active: bool,
    /// the game runway's threshold (radians)
    thr: Option<(f64, f64)>,
    pub coach: crate::approachcoach::Coach,
    /// The briefing page shown, and whether the briefing still opens by itself once loaded.
    pub brief_page: usize,
    pub brief_pending: bool,
    /// The minimums being typed in the briefing, feet MSL.
    pub min_edit: f64,
    /// When it stopped flying (game seconds): the coach's clock runs on from there.
    pub stopped_at: Option<f64>,
    /// The coach's words on their way from the voice.
    pub(crate) speech: Option<crate::approachcoach::Speaking>,
    /// How it was started, to fly it again.
    pub setup: Setup,
    /// The scripted student flying it (`--approach-student`), if any.
    pub student: Option<Student>,
    /// The debrief, once the flight has ended; and whether it opens by itself then.
    pub debrief: Option<crate::approachdebrief::Debrief>,
    pub debrief_auto: bool,
    /// The flight has ended (landed and stopped, the missed approach flown to its end or round its hold, or left): its debrief is final.
    pub ended: bool,
    /// the pilot flying: when the flyer next follows (s of physics)
    follow_due: f64,
    /// Flying it: the time to the autopilot's next step and the controls it holds until then,
    /// kept from one frame to the next so its steps keep to simulated time at any frame rate.
    drive: (f64, Option<Controls>),
}

impl Flyer {
    /// Along the game's runway from its threshold, and off its centreline (right +), metres.
    pub fn strip_position(&self, p: &Plane) -> Option<(f64, f64)> {
        self.strip.map(|_| self.on_strip(self.pos(p)))
    }
}

impl crate::Game {
    /// Starts a trainer flight: the aircraft some way before the procedure's
    /// first fix, at its altitude and speed, engines running, in daylight and
    /// clear skies unless the command line set them, the autopilot flying it.
    pub(crate) fn start_approach(&mut self, setup: Setup) {
        use crate::i18n::t;
        let probe = Plane::spawn(self.spec, 0.6, -2.1, 1000.0, 0.0, self.spec.approach.0 * 1.6);
        let schedule = Schedule::for_aircraft(&probe);
        // the plan's holds and procedure turns timed at this aircraft's speed, with some wind.
        let opt = approachplan::Options { ground_speed_kt: tas(schedule.approach_kt * KT, 1500.0) / KT * 1.2, ..Default::default() };
        let plan = match approachplan::build_with(&setup.airport, &setup.approach, setup.transition.as_deref(), opt) {
            Ok(p) => p,
            Err(e) => {
                log::warn!("--fly-approach {} {}: {e:?}", setup.airport, setup.approach);
                self.status = t!("trainer.no_approach", setup.approach.as_str(), setup.airport.as_str());
                self.status_until = self.real + 10.0;
                return;
            }
        };
        let Some(start) = Flyer::start_of(&plan, &schedule, 90.0) else {
            self.status = t!("trainer.no_approach", setup.approach.as_str(), setup.airport.as_str());
            self.status_until = self.real + 10.0;
            return;
        };
        let hour = setup.hour.unwrap_or(12.0);
        if !setup.weather_given {
            self.wx.live = false;
            self.wx.preset("clear");
        }
        self.wx.real_time = false;
        self.menu.hour = hour;
        self.utc = (hour - start.lon / 15.0).rem_euclid(24.0);
        self.set_pause_menu(false);
        self.info_open = false;
        self.atc.reset_airborne();
        self.plan.clear();
        self.mode = crate::Mode::Fly;
        self.respawn_at(start.lat.to_radians(), start.lon.to_radians(), start.alt_ft * FT, start.course.to_radians(), tas(start.ias_kt * KT, start.alt_ft * FT));
        let thr = plan.final_app.runway.as_ref().map(|r| {
            let t = r.game_threshold.unwrap_or(r.threshold);
            (t.0.to_radians(), t.1.to_radians())
        });
        let mins = minimums_for(&plan, setup.minimums_ft).ft;
        let surprise = setup.surprise.map(|seed| Surprise::decide(seed, &plan, mins));
        let mut flyer = Flyer::new(plan, schedule, setup.ending, setup.minimums_ft, &start).with_surprise(surprise);
        let ils = flyer.plan.game_ils();
        flyer.use_ils(ils.as_ref());
        if let Some(st) = ils {
            self.radios.tune_nav(st, self.plane.pos);
        }
        let hand = setup.mode == Mode::Hand;
        // the pilot flying, a skip with no student: the autopilot flies the skip, then hands over quietly.
        let ap_skip = hand && setup.student.is_none() && setup.skip_secs > 0.0;
        if hand && !ap_skip {
            self.ap.disengage();
            flyer = flyer.hand_flown();
            flyer.start_hand(&self.plane);
        } else {
            flyer.engage(&mut self.ap, &self.plane);
        }
        let mut coach = crate::approachcoach::Coach::new(&flyer.plan, &flyer.schedule, flyer.minimums);
        if hand {
            coach = coach.hand();
        }
        let min_edit = flyer.minimums.ft;
        let student = setup.student.filter(|_| hand).map(Student::new);
        let debrief_auto = setup.brief;
        self.trainer = Some(Session { flyer, active: true, thr, coach, brief_page: setup.brief_page, brief_pending: setup.brief, min_edit, stopped_at: None, speech: None, setup: setup.clone(), student, debrief: None, debrief_auto, ended: false, follow_due: 0.0, drive: (0.0, None) });
        if setup.skip_secs > 0.0 {
            self.approach_skip(setup.skip_secs);
        }
        if ap_skip {
            self.ap.disengage();
            if let Some(ses) = self.trainer.as_mut() {
                ses.flyer.hand_from_here();
            }
        }
        self.loading = Some(crate::Loading::new(self.real));
    }

    /// Flies the first `secs` of the trainer flight at once, before the
    /// picture starts, stopping short of the landing. Over flat ground at the
    /// runway's height: the scenery there is not in yet, and its coarse
    /// far tiles can stand hundreds of feet above the real ground.
    fn approach_skip(&mut self, secs: f64) {
        let dt = 1.0 / 120.0;
        let Some(mut ses) = self.trainer.take() else { return };
        let elev = st_elev(&ses.flyer.plan);
        let mut flat = crate::world::World::new(crate::sources::Loader::new(self.src.clone(), 0), 14);
        flat.flat = Some(elev);
        let t0 = ses.flyer.time();
        // (to the final approach fix: an infinite skip, kept to four hours of flight)
        let to_faf = secs.is_infinite();
        let secs = secs.min(4.0 * 3600.0);
        while ses.flyer.time() - t0 < secs && !matches!(ses.flyer.phase(), Phase::Landing | Phase::Rollout | Phase::Done) && !(to_faf && ses.flyer.phase() != Phase::Inbound) {
            let mut c = Controls::default();
            let nav = self.radios.nav.as_ref().map(|st| autopilot::Nav { st, reading: crate::nav::nav_reading(st, self.radios.obs, self.plane.pos), obs: self.radios.obs });
            if let Some(st) = ses.student.as_mut().filter(|_| ses.flyer.is_hand()) {
                let prog = ses.flyer.progress();
                st.step(&prog, &ses.flyer.schedule, &mut self.plane, &mut self.ap, nav.as_ref(), &mut c, dt);
            }
            if ses.flyer.step(&mut self.plane, &mut self.ap, nav.as_ref(), Some(elev), &mut c, dt).is_err() {
                break;
            }
            if self.plane.step(dt, &c, &flat).is_some() {
                // (into the ground: left for the flight to show)
                break;
            }
            self.plane.notes.clear();
            self.plane.shed.clear();
        }
        self.trainer = Some(ses);
        // the camera comes along.
        self.cam_pos = self.plane.pos - self.plane.forward() * self.spec.cam_dist;
        self.cam_dir = -self.plane.forward();
        self.prev_cam = self.cam_pos;
        self.gauges = crate::gauges::Gauges::new(&self.plane, self.frame ^ 0x9e37);
    }

    /// The ground's height under the aircraft for the trainer (m), where the
    /// scenery there is in at full detail (a far, coarse tile can be a hundred
    /// metres out; without it the flyer takes the runway's published elevation).
    /// Short of the runway, for the landing, the runway's own height is taken,
    /// not the ground under the approach lights.
    fn approach_ground(&self, ses: &Session) -> Option<f64> {
        let fine = |lat: f64, lon: f64| self.world.ground_zoom(lat, lon).is_some_and(|z| z >= self.world.max_zoom.min(14));
        let at = |lat: f64, lon: f64| if fine(lat, lon) { self.world.ground(lat, lon).map(|g| g.h) } else { None };
        let short = ses.flyer.strip_position(&self.plane).is_some_and(|(along, _)| along < 0.0);
        if short && ses.flyer.phase() == Phase::Landing {
            return ses.thr.and_then(|(a, b)| at(a, b));
        }
        let (la, lo, _) = geo::pos_to_lla(self.plane.pos);
        at(la, lo)
    }

    /// Whether the trainer (or its scripted student) is flying the aircraft.
    pub(crate) fn trainer_flying(&self) -> bool {
        self.trainer.as_ref().is_some_and(|s| s.active && (!s.flyer.is_hand() || s.student.is_some()))
    }

    /// Whether the trainer follows the pilot flying.
    pub(crate) fn trainer_following(&self) -> bool {
        self.trainer.as_ref().is_some_and(|s| s.active && s.flyer.is_hand() && s.student.is_none())
    }

    /// Flying it: the controls held and the time to the autopilot's next step, as the last frame
    /// left them (the pilot's own `c` and no wait on the first frame of a flight).
    pub(crate) fn trainer_held(&self, c: Controls) -> (Controls, f64) {
        self.trainer.as_ref().map_or((c, 0.0), |s| (s.drive.1.unwrap_or(c), s.drive.0))
    }

    /// Keeps them for the next frame.
    pub(crate) fn trainer_hold(&mut self, c: Controls, due: f64) {
        if let Some(s) = self.trainer.as_mut() {
            s.drive = (due, Some(c));
        }
    }

    /// The pilot flying: the trainer follows, every 60th of a second of the physics' `h` steps.
    pub(crate) fn approach_follow(&mut self, h: f64) {
        const DT: f64 = 1.0 / 60.0;
        let Some(mut ses) = self.trainer.take() else { return };
        ses.follow_due -= h;
        if ses.follow_due <= 0.0 && ses.active {
            ses.follow_due += DT;
            let ground = self.approach_ground(&ses);
            let mut c = Controls::default();
            let _ = ses.flyer.step(&mut self.plane, &mut self.ap, None, ground, &mut c, DT);
            if ses.flyer.phase() == Phase::Done {
                ses.active = false;
            }
        }
        self.trainer = Some(ses);
    }

    /// One step of the trainer's flying (in place of the autopilot's own).
    pub(crate) fn approach_drive(&mut self, dt: f64, c: &mut Controls) {
        let Some(mut ses) = self.trainer.take() else { return };
        if !ses.active {
            self.trainer = Some(ses);
            return;
        }
        let ground = self.approach_ground(&ses);
        let r = {
            let nav = self.radios.nav.as_ref().map(|st| autopilot::Nav { st, reading: crate::nav::nav_reading(st, self.radios.obs, self.plane.pos), obs: self.radios.obs });
            if let Some(st) = ses.student.as_mut().filter(|_| ses.flyer.is_hand()) {
                let prog = ses.flyer.progress();
                st.step(&prog, &ses.flyer.schedule, &mut self.plane, &mut self.ap, nav.as_ref(), c, dt);
            }
            ses.flyer.step(&mut self.plane, &mut self.ap, nav.as_ref(), ground, c, dt)
        };
        let phase = ses.flyer.phase();
        // (handed over: it carries on, following the pilot)
        if phase == Phase::Done {
            ses.active = false;
        }
        self.trainer = Some(ses);
        // time back to real time for the landing, and with the pilot's hands.
        if matches!(phase, Phase::Landing | Phase::Rollout | Phase::Done) || r.is_err() {
            self.warp = 1;
        }
        if let Err(Stop::Autopilot(why)) = r {
            self.ap_disconnect(Some(why));
        }
    }

    /// The pilot has taken the aircraft (the autopilot disconnected, a mode changed):
    /// the trainer stops flying, and from here follows and coaches the pilot flying.
    pub(crate) fn approach_handover(&mut self) {
        let Some(ses) = self.trainer.as_mut().filter(|s| s.active) else { return };
        ses.student = None;
        ses.flyer.take_over(Stop::Pilot);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::approachplan::Options;
    use crate::nav::{nav_reading, Station};
    use crate::world::World;
    use std::sync::Arc;

    fn flat(h: f64) -> World {
        let dir = std::env::temp_dir().join("fablegame-test-cache");
        let src = Arc::new(crate::sources::Sources::new(crate::fetch::Fetcher::new(dir, true), String::new()));
        let mut w = World::new(crate::sources::Loader::new(src, 0), 14);
        w.flat = Some(h);
        w
    }

    #[derive(Clone, Debug)]
    struct Sample {
        t: f64,
        phase: Phase,
        leg: usize,
        pos: (f64, f64),
        alt_ft: f64,
        along: f64,
        ias_kt: f64,
        trk: f64,
        ground: bool,
        /// round the racetrack, the entry done
        looping: bool,
    }

    pub(crate) struct Run {
        pub(crate) fl: Flyer,
        samples: Vec<Sample>,
        pub(crate) name: String,
    }

    /// How a test flight is set up.
    pub(crate) struct Case<'a> {
        pub(crate) apt: &'a str,
        pub(crate) app: &'a str,
        pub(crate) trans: Option<&'a str>,
        pub(crate) key: &'a str,
        pub(crate) ending: Ending,
        pub(crate) minimums: Option<f64>,
        /// wind from (degrees true), knots
        pub(crate) wind: Option<(f64, f64)>,
    }

    /// The plan built for an aircraft: holds and turns timed at its approach speed with the autopilot's bank.
    fn plan_for(apt: &str, app: &str, trans: Option<&str>, sched: &Schedule) -> ApproachPlan {
        let gs = tas(sched.approach_kt * KT, 1500.0) / KT * 1.2;
        approachplan::build_with(apt, app, trans, Options { ground_speed_kt: gs, ..Options::default() }).unwrap()
    }

    fn fly(c: Case, secs: f64) -> Run {
        fly_with(c, secs, |_, _| {})
    }

    /// A flight, with a look at it every tenth of a second (for the coach).
    pub(crate) fn fly_with(c: Case, secs: f64, each: impl FnMut(&Flyer, &Plane)) -> Run {
        fly_as(c, secs, None, None, each)
    }

    /// A flight flown by the autopilot, or (`student`) by the scripted student with
    /// the trainer following; with the "maybe" surprise, if any.
    pub(crate) fn fly_as(c: Case, secs: f64, student: Option<Faults>, surprise: Option<u64>, mut each: impl FnMut(&Flyer, &Plane)) -> Run {
        let spec = crate::aircraft::by_key(c.key).unwrap();
        let probe = Plane::spawn(spec, 0.6, -2.1, 1000.0, 0.0, spec.approach.0 * 1.6);
        let sched = Schedule::for_aircraft(&probe);
        let plan = plan_for(c.apt, c.app, c.trans, &sched);
        let start = Flyer::start_of(&plan, &sched, 60.0).unwrap();
        let mut p = Plane::spawn(spec, start.lat.to_radians(), start.lon.to_radians(), start.alt_ft * FT, start.course.to_radians(), tas(start.ias_kt * KT, start.alt_ft * FT));
        if let Some((from, kt)) = c.wind {
            let (e, n, _) = geo::enu(p.pos);
            let to = dir(from + 180.0);
            p.wind = (e * to.x + n * to.y) * kt * KT;
            p.vel += p.wind;
        }
        let elev = plan.final_app.runway.as_ref().map_or(0.0, |r| r.elev_ft) * FT;
        let name = format!("{} {}{} {}", c.apt, c.app, c.trans.map(|t| format!(" ({t})")).unwrap_or_default(), spec.name);
        let mins = minimums_for(&plan, c.minimums).ft;
        let surprise = surprise.map(|seed| Surprise::decide(seed, &plan, mins));
        let mut fl = Flyer::new(plan, sched, c.ending, c.minimums, &start).with_surprise(surprise);
        let ils: Option<Station> = fl.plan.game_ils();
        fl.use_ils(ils.as_ref());
        let w = flat(elev);
        let mut ap = Autopilot::default();
        let mut student = student.map(Student::new);
        if student.is_some() {
            fl = fl.hand_flown();
            fl.start_hand(&p);
        } else {
            fl.engage(&mut ap, &p);
        }
        let dt = 1.0 / 120.0;
        let mut samples = Vec::new();
        let mut done_t = None;
        for k in 0..(secs / dt) as usize {
            let mut ctl = Controls::default();
            let nav = ils.as_ref().map(|st| autopilot::Nav { st, reading: nav_reading(st, st.course, p.pos), obs: st.course });
            if let Some(st) = student.as_mut() {
                let prog = fl.progress();
                st.step(&prog, &fl.schedule, &mut p, &mut ap, nav.as_ref(), &mut ctl, dt);
            }
            if let Err(e) = fl.step(&mut p, &mut ap, nav.as_ref(), Some(elev), &mut ctl, dt) {
                panic!("{name}: stopped ({e:?}) at {:.0} s in {:?}, leg {}", fl.t, fl.phase, fl.leg);
            }
            if p.step(dt, &ctl, &w).is_some() {
                panic!("{name}: crashed at {:.0} s in {:?}, leg {}: {:?}", fl.t, fl.phase, fl.leg, p.notes);
            }
            p.notes.clear();
            p.shed.clear();
            if k % 12 == 0 {
                each(&fl, &p);
            }
            if (k % 240 == 0 || (k % 30 == 0 && fl.phase == Phase::Landing)) && std::env::var("FLY_TRACE").is_ok() {
                let s = State::of(&p);
                println!("{:6.0} {:?} leg {} alt {:.0} vs {:.0} ias {:.0} tgt {:.0}/{:.0} ap {:?}/{:?} alt {:.0} vs {:.0} cap {} flaps {} gear {} trk {:.0} gps {:.0} along {:.2} path {:?} pitch {:.1} alpha {:.1} thr {:.2}", fl.t, fl.phase, fl.leg, s.alt / FT, s.vs * 196.85, s.ias / KT, fl.target_ft, fl.target_kt, ap.lat, ap.vert, ap.alt / FT, ap.vs * 196.85, ap.alt_cap, p.flap_set, p.gear_down, s.trk, ap.gps_trk.unwrap_or(0.0), fl.along_nm, fl.path_ft.map(|x| x.round()), s.pitch.to_degrees(), p.alpha.to_degrees(), p.throttle);
                if fl.strip.is_some() && matches!(fl.phase, Phase::Landing | Phase::Rollout) {
                    let (la, lo, _) = geo::pos_to_lla(p.pos);
                    let (along, off) = fl.on_strip(fl.flat.xy((la.to_degrees(), lo.to_degrees())));
                    println!("        strip {along:.0} m, off {off:+.1} m, hdg {:.1} bank {:.1}", s.hdg, s.bank.to_degrees());
                }
            }
            if k % 30 == 0 {
                let s = State::of(&p);
                let (la, lo, _) = geo::pos_to_lla(p.pos);
                samples.push(Sample { t: fl.t, phase: fl.phase, leg: fl.leg, pos: (la.to_degrees(), lo.to_degrees()), alt_ft: s.alt / FT, along: fl.along_nm, ias_kt: s.ias / KT, trk: s.trk, ground: p.on_ground, looping: fl.hold.as_ref().is_some_and(|h| matches!(h.stage, HoldStage::Loop(_))) });
            }
            // landed and stopped, or round the missed approach's hold (twice, the autopilot; once, the student)
            let rounds = if fl.hand { 1 } else { 2 };
            let finished = fl.phase == Phase::Done || fl.phase == Phase::Holding && fl.hold.as_ref().is_some_and(|h| h.circuits >= rounds) || fl.missed_done;
            if finished && done_t.is_none() {
                done_t = Some(fl.t);
            }
            if done_t.is_some_and(|d| fl.t > d + 3.0) {
                break;
            }
        }
        if done_t.is_none() {
            for e in &fl.events {
                println!("  {:6.0} {:?}", e.t, e.event);
            }
            panic!("{name}: not done after {secs} s: {:?}, leg {}", fl.phase, fl.leg);
        }
        Run { fl, samples, name }
    }

    fn ev<'a>(r: &'a Run, f: impl Fn(&Event) -> bool) -> Option<&'a Logged> {
        r.fl.events.iter().find(|e| f(&e.event))
    }

    /// The checks every flight passes: on the drawn path, every restriction kept, never under a segment's floor.
    fn check_approach(r: &Run, xte_final_nm: f64, xte_nm: f64) {
        let plan = &r.fl.plan;
        let mut worst = [0.0f64; 5];
        let mut under = (0.0f64, String::new());
        for s in r.samples.iter().filter(|s| matches!(s.phase, Phase::Inbound | Phase::Final)) {
            if matches!(r.fl.tracks[s.leg].steer, Steer::Hold(_)) {
                continue;
            }
            // across the drawn path: to the nearest of the legs either side.
            let xte = (s.leg.saturating_sub(1)..=(s.leg + 1).min(plan.legs.len() - 1))
                .filter(|&j| !matches!(plan.legs[j].shape, Shape::Hold(_)))
                .filter_map(|j| plan.locate(s.pos, j).filter(|l| l.leg <= s.leg + 1).map(|l| l.cross_nm.abs()))
                .fold(f64::INFINITY, f64::min);
            let i = plan.legs[s.leg].segment as usize;
            if xte.is_finite() {
                worst[i] = worst[i].max(xte);
            }
            if let Some(fl) = plan.window(s.along).floor_ft {
                if fl - s.alt_ft > under.0 {
                    under = (fl - s.alt_ft, format!("{:.0} ft at {:.1} nm (floor {fl:.0}), leg {}", s.alt_ft, s.along, s.leg));
                }
            }
        }
        println!("{}: across the path, nm: initial {:.2} intermediate {:.2} final {:.2}; most under a floor {:.0} ft {}", r.name, worst[0], worst[1], worst[2], under.0, under.1);
        assert!(worst[2] < xte_final_nm, "{}: {:.2} nm off the final", r.name, worst[2]);
        assert!(worst[0] < xte_nm && worst[1] < xte_nm, "{}: {:.2}/{:.2} nm off the initial/intermediate", r.name, worst[0], worst[1]);
        assert!(under.0 < 60.0, "{}: under a segment floor: {}", r.name, under.1);
        // every restriction kept at its fix (the altitude where it passed closest).
        let map = plan.final_app.map.unwrap_or(plan.legs.len());
        for (k, l) in plan.legs.iter().enumerate().take(map + 1) {
            let (Some(a), Some(fx)) = (l.alt, l.fix_pos) else { continue };
            if matches!(l.shape, Shape::Hold(_)) || r.fl.tracks[k].ends == Ends::HoldOnce {
                continue;
            }
            let near = r.samples.iter().filter(|s| (s.leg == k || s.leg == k + 1) && matches!(s.phase, Phase::Inbound | Phase::Final | Phase::Landing)).min_by(|x, y| crate::flightplan::dist(x.pos, fx).total_cmp(&crate::flightplan::dist(y.pos, fx)));
            let Some(s) = near else { continue };
            // (a missed approach ending passes the map at the minimums, not on the path)
            let lo = a.rule.floor().map_or(true, |f| s.alt_ft > f - 60.0);
            let hi = a.rule.ceiling().map_or(true, |c| s.alt_ft < c + 100.0) || k == map;
            println!("  {:>6} {:?} crossed {:.0} ft {:.0} kt", l.fix.as_deref().unwrap_or("-"), a.rule, s.alt_ft, s.ias_kt);
            assert!(lo && hi, "{}: {} crossed at {:.0} ft for {:?}", r.name, l.fix.as_deref().unwrap_or("-"), s.alt_ft, a.rule);
        }
    }

    /// On the glidepath down the final, to the minimums.
    fn check_glidepath(r: &Run, tol_ft: f64) {
        let plan = &r.fl.plan;
        let gp = plan.final_app.glidepath.unwrap();
        let faf = plan.legs[plan.final_app.faf.unwrap()].along_end_nm;
        let mut worst = 0.0f64;
        for s in r.samples.iter().filter(|s| s.phase == Phase::Final && s.along > faf + 0.5 && s.alt_ft > r.fl.minimums.ft + 50.0) {
            worst = worst.max((s.alt_ft - gp.alt_at(s.along)).abs());
        }
        println!("{}: off the glidepath at most {worst:.0} ft", r.name);
        assert!(worst < tol_ft, "{}: {worst:.0} ft off the glidepath", r.name);
    }

    /// On the game's ILS: the glide slope captured at the final approach fix, near its altitude, as
    /// on a real ILS, and not the coded path flown down in its place with the needle up.
    fn check_glideslope_capture(r: &Run) {
        let plan = &r.fl.plan;
        assert!(r.fl.uses_ils(), "{}: the game's ILS not flown", r.name);
        let faf = plan.final_app.faf.unwrap();
        let faf_ft = plan.legs[faf].alt.unwrap().rule.target();
        let Some(cap) = ev(r, |e| *e == Event::GlideslopeCaptured) else { panic!("{}: the glide slope never captured", r.name) };
        let s = r.samples.iter().find(|s| s.t >= cap.t).unwrap();
        let past = s.along - plan.legs[faf].along_end_nm;
        println!("{}: glide slope captured {past:.2} nm past the final approach fix at {:.0} ft (its altitude {faf_ft:.0})", r.name, s.alt_ft);
        assert!(past < 0.5 && s.alt_ft > faf_ft - 100.0, "{}: the glide slope captured {past:.2} nm past the final approach fix, at {:.0} ft", r.name, s.alt_ft);
        assert!(ev(r, |e| *e == Event::GlidepathIntercepted).is_none(), "{}: down the coded path, not the glide slope", r.name);
    }

    fn check_landing(r: &Run) {
        let Some(Logged { event: Event::Touchdown { sink_fpm, ias_kt, from_threshold_m, off_centreline_m }, .. }) = ev(r, |e| matches!(e, Event::Touchdown { .. })) else { panic!("{}: no touchdown", r.name) };
        let Some(Logged { event: Event::Stopped { from_threshold_m: stop }, .. }) = ev(r, |e| matches!(e, Event::Stopped { .. })) else { panic!("{}: never stopped", r.name) };
        let st = r.fl.strip.unwrap();
        let wander = r.samples.iter().filter(|s| s.ground).map(|s| r.fl.on_strip(r.fl.flat.xy(s.pos)).1.abs()).fold(0.0, f64::max);
        println!("{}: touchdown {from_threshold_m:.0} m in, {off_centreline_m:+.1} m off, {sink_fpm:.0} fpm at {ias_kt:.0} kt; stopped {stop:.0} m in (of {:.0}); most off the centreline on the ground {wander:.1} m", r.name, st.len);
        assert!(*from_threshold_m > 0.0 && *from_threshold_m < st.len * 0.5, "{}: touched down {from_threshold_m:.0} m in", r.name);
        assert!(off_centreline_m.abs() < 8.0 && wander < 12.0, "{}: {off_centreline_m:.1} m off the centreline", r.name);
        assert!(*sink_fpm > 0.0 && *sink_fpm < 600.0, "{}: {sink_fpm:.0} fpm", r.name);
        assert!(*stop < st.len, "{}: stopped {stop:.0} m in", r.name);
    }

    /// The go-around climbs, the missed approach altitude is taken, and the hold is flown round in its direction.
    fn check_missed(r: &Run, at: GoAroundAt) {
        let Some(&Logged { t: t0, event: Event::GoAround { alt_ft: a0, at: why } }) = ev(r, |e| matches!(e, Event::GoAround { .. })) else { panic!("{}: no go-around", r.name) };
        assert_eq!(why, at, "{}", r.name);
        let lowest = r.samples.iter().filter(|s| s.t >= t0).map(|s| s.alt_ft).fold(f64::INFINITY, f64::min);
        let missed = r.fl.missed_ft;
        let hold: Vec<&Sample> = r.samples.iter().filter(|s| s.phase == Phase::Holding).collect();
        // (a slow climber is still on its way up as it gets there: held once up)
        let up = ev(r, |e| matches!(e, Event::MissedAltitude { .. })).map_or(f64::INFINITY, |e| e.t);
        let (lo, hi) = hold.iter().filter(|s| s.t > up + 20.0).fold((f64::INFINITY, f64::NEG_INFINITY), |a, s| (a.0.min(s.alt_ft), a.1.max(s.alt_ft)));
        let h = r.fl.plan.missed_hold().unwrap();
        // (an entry may turn the other way: counted once round the racetrack,
        // every 2 s so that the track's jitter on the straights does not add up)
        let looping: Vec<&Sample> = hold.iter().copied().filter(|s| s.looping).step_by(8).collect();
        let mut turned = (0.0, 0.0);
        for w in looping.windows(2) {
            let d = wrap(w[1].trk - w[0].trk) * side(h.turn);
            if d > 0.0 { turned.0 += d } else { turned.1 -= d }
        }
        let entry = r.fl.events.iter().find_map(|e| if let Event::HoldEntered { entry, .. } = e.event { Some(entry) } else { None });
        println!("{}: go-around at {a0:.0} ft ({why:?}), lowest after {lowest:.0} ft; missed altitude {missed:.0}, in the hold {lo:.0}-{hi:.0} ft; {entry:?} entry, turned {:.0}° its way and {:.0}° the other", r.name, turned.0, turned.1);
        assert!(lowest > a0 - 50.0, "{}: sank to {lowest:.0} ft after going around at {a0:.0}", r.name);
        assert!(ev(r, |e| matches!(e, Event::MissedAltitude { .. })).is_some(), "{}: never reached {missed:.0} ft", r.name);
        assert!(lo > missed - 100.0 && hi < missed + 100.0, "{}: {lo:.0}-{hi:.0} ft in the hold at {missed:.0}", r.name);
        assert!(ev(r, |e| matches!(e, Event::HoldCircuit { .. })).is_some(), "{}: never round the hold", r.name);
        assert!(turned.0 > 330.0 && turned.1 < 45.0, "{}: turned {:.0}/{:.0}", r.name, turned.0, turned.1);
    }

    #[test]
    fn schedules() {
        for spec in crate::aircraft::BUILTIN.iter().filter(|s| s.rocket().is_none()) {
            let p = Plane::spawn(spec, 0.6, -2.1, 1000.0, 0.0, spec.approach.0 * 1.6);
            let s = Schedule::for_aircraft(&p);
            let vs = |n: u8| p.stall_ias_at(spec.flap_frac(n)) / KT;
            let (h6, f6) = s.hold_at(5000.0);
            let (h14, f14) = s.hold_at(10000.0);
            println!(
                "{:16} {} cat {}  clean {:.0}  flaps {} {:.0}  flaps {} {:.0} vref {:.0}  ga flaps {} {:.0}  climb {:.0}  hold {:.0}/{} {:.0}/{}  {:?}  vs {:.0}/{:.0}",
                spec.name,
                if matches!(s.source, ScheduleSource::Handbook(_)) { "handbook" } else { "derived " },
                s.category(),
                s.clean_kt,
                s.approach_flaps,
                s.approach_kt,
                s.landing_flaps,
                s.final_kt,
                s.vref_kt,
                s.go_around_flaps,
                s.ga_kt,
                s.climb_kt,
                h6,
                f6,
                h14,
                f14,
                s.retract_kt.iter().map(|k| k.round()).collect::<Vec<_>>(),
                vs(s.go_around_flaps),
                vs(s.landing_flaps)
            );
            assert!(s.final_kt <= s.approach_kt && s.approach_kt <= s.clean_kt, "{}", spec.name);
            assert!(s.approach_kt < vfe_kt(spec, s.approach_flaps) && s.final_kt < vfe_kt(spec, s.landing_flaps), "{}", spec.name);
            assert!(s.vref_kt <= s.final_kt && s.ga_kt > vs(s.go_around_flaps), "{}", spec.name);
            // AIM 5-3-8: 200 kt to 6,000 ft, 230 kt to 14,000 ft; with the flaps that makes flyable.
            assert!(h6 <= 200.0 && h14 <= 230.0, "{}", spec.name);
            for (kt, f) in [(h6, f6), (h14, f14)] {
                assert!(kt > 1.15 * vs(f) && kt < vfe_kt(spec, f), "{} holds at {kt} with flaps {f}", spec.name);
            }
        }
        assert_eq!(max_holding_kt(6000.0), 200.0);
        assert_eq!(max_holding_kt(6001.0), 230.0);
        assert_eq!(max_holding_kt(14001.0), 265.0);
        assert_eq!((category(90.0), category(91.0), category(121.0), category(141.0), category(166.0)), ('A', 'B', 'C', 'D', 'E'));
        // "less than 91 knots" and so on: not rounded first.
        assert_eq!((category(90.6), category(120.6), category(140.9), category(165.5)), ('A', 'B', 'C', 'D'));
    }

    #[test]
    fn hold_entries() {
        // a right hand hold, inbound 360: the three sectors.
        assert_eq!(hold_entry(0.0, 0.0, Turn::Right), Entry::Direct);
        assert_eq!(hold_entry(100.0, 0.0, Turn::Right), Entry::Direct);
        assert_eq!(hold_entry(160.0, 0.0, Turn::Right), Entry::Teardrop);
        assert_eq!(hold_entry(200.0, 0.0, Turn::Right), Entry::Parallel);
        assert_eq!(hold_entry(270.0, 0.0, Turn::Right), Entry::Parallel);
        assert_eq!(hold_entry(300.0, 0.0, Turn::Right), Entry::Direct);
        // left hand: mirrored.
        assert_eq!(hold_entry(200.0, 0.0, Turn::Left), Entry::Teardrop);
        assert_eq!(hold_entry(160.0, 0.0, Turn::Left), Entry::Parallel);
        assert_eq!(hold_entry(90.0, 0.0, Turn::Left), Entry::Parallel);
        assert_eq!(hold_entry(260.0, 0.0, Turn::Left), Entry::Direct);
    }

    fn show(r: &Run) {
        for e in &r.fl.events {
            println!("  {:6.0} {:?}", e.t, e.event);
        }
    }

    /// The ILS with a transition: the localizer and glide slope (the game's) to a landing.
    #[test]
    fn ksfo_ils_28r_c172_lands() {
        let r = fly(Case { apt: "KSFO", app: "I28R", trans: Some("ARCHI"), key: "c172", ending: Ending::Land, minimums: None, wind: None }, 3600.0);
        show(&r);
        check_approach(&r, 0.15, 0.6);
        check_glideslope_capture(&r);
        check_glidepath(&r, 120.0);
        check_landing(&r);
    }

    #[test]
    fn ksfo_ils_28r_747_lands() {
        let r = fly(Case { apt: "KSFO", app: "I28R", trans: Some("ARCHI"), key: "b747", ending: Ending::Land, minimums: None, wind: Some((250.0, 12.0)) }, 3600.0);
        show(&r);
        check_approach(&r, 0.15, 0.8);
        check_glideslope_capture(&r);
        check_glidepath(&r, 120.0);
        check_landing(&r);
    }

    /// Minimums entered: the go-around at that decision altitude, the missed approach and its hold.
    #[test]
    fn ksfo_ils_28r_hornet_goes_around() {
        let r = fly(Case { apt: "KSFO", app: "I28R", trans: Some("ARCHI"), key: "fa18", ending: Ending::Missed, minimums: Some(213.0), wind: None }, 3600.0);
        show(&r);
        check_approach(&r, 0.15, 0.8);
        check_glideslope_capture(&r);
        check_missed(&r, GoAroundAt::Minimums);
    }

    /// RNAV with a hold in lieu of a procedure turn and step-downs on the final: the go-around at the missed approach point.
    #[test]
    fn kmry_rnav_28l_c172_goes_around() {
        let r = fly(Case { apt: "KMRY", app: "R28LY", trans: Some("SNS"), key: "c172", ending: Ending::Missed, minimums: None, wind: None }, 4000.0);
        show(&r);
        check_approach(&r, 0.15, 0.6);
        check_missed(&r, GoAroundAt::MissedApproachPoint);
    }

    /// VOR with a procedure turn and a missed approach turning back to a hold.
    #[test]
    fn kccr_vor_19r_c172_goes_around() {
        let r = fly(Case { apt: "KCCR", app: "S19R", trans: Some("COLLI"), key: "c172", ending: Ending::Missed, minimums: None, wind: None }, 4000.0);
        show(&r);
        check_approach(&r, 0.15, 0.6);
        check_missed(&r, GoAroundAt::MissedApproachPoint);
    }

    /// A DME arc onto an ILS the game has no glide slope for: the coded path down, in a crosswind.
    #[test]
    fn ksns_ils_31_arc_bonanza_lands() {
        let r = fly(Case { apt: "KSNS", app: "I31", trans: Some("SNS2"), key: "bonanza", ending: Ending::Land, minimums: None, wind: Some((270.0, 10.0)) }, 4000.0);
        show(&r);
        check_approach(&r, 0.15, 0.6);
        check_glidepath(&r, 80.0);
        check_landing(&r);
    }

    /// RNP with radius-to-fix legs on the final.
    #[test]
    fn ksfo_rnp_28r_g650_lands() {
        let r = fly(Case { apt: "KSFO", app: "H28RY", trans: None, key: "g650", ending: Ending::Land, minimums: None, wind: None }, 3000.0);
        show(&r);
        check_approach(&r, 0.15, 0.6);
        check_glidepath(&r, 80.0);
        check_landing(&r);
    }

    /// A generated approach (no published procedure): the 747 lands, the Cessna goes around.
    #[test]
    fn ebbr_generated_25l() {
        let r = fly(Case { apt: "EBBR", app: "G25L", trans: None, key: "b747", ending: Ending::Land, minimums: None, wind: None }, 3000.0);
        show(&r);
        assert!(r.fl.plan.generated);
        check_approach(&r, 0.15, 0.6);
        check_landing(&r);
        let r = fly(Case { apt: "EBBR", app: "G25L", trans: None, key: "c172", ending: Ending::Missed, minimums: None, wind: None }, 3000.0);
        show(&r);
        check_approach(&r, 0.15, 0.6);
        // (a generated approach is a non-precision one: level at the trainer's
        // descent altitude, round at the runway threshold)
        check_missed(&r, GoAroundAt::MissedApproachPoint);
    }
}
