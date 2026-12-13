//! One published instrument approach, assembled from the FAA's coded procedure
//! data (`navdata.rs`, built from the CIFP by `assets/mkcifp.py`) into what a
//! trainer needs to fly it and coach it the way the plate reads: the legs with
//! their geometry and fix roles, split into the initial, intermediate, final and
//! missed approach segments; the final approach course, glidepath and runway;
//! the altitude window at any distance along the procedure; and a briefing in
//! plate order. Airports with no published approach get the game's generated
//! one (`navdata::generated`), in the same shape but flagged as generated.
//!
//! Everything here comes from the data. What the data does not have (minimums,
//! a published descent angle on many non-precision approaches, the size of a
//! hold flown at a given speed) is either left for the pilot, marked absent, or
//! marked as computed. Leg types this module cannot draw faithfully say so on the
//! leg (`Flown`), so nothing is drawn wrong silently.
//!
//! Courses: the CIFP codes them magnetic; the file has them true, made from the
//! airport's magnetic variation (or, for a leg on a VOR's radial, that VOR's
//! station declination, as the plate charts it), which is kept here so the
//! charted number can be shown. The game's world has no magnetic variation (see gauges.rs), so every
//! course the sim flies is the true one.
//!
//! Like the CIFP itself, this is for familiarisation in the sim, not for real
//! world navigation.

use crate::flightplan::{course, dist};
use crate::navdata::{self, Coded, RawLeg};
use glam::DVec2;

const NM: f64 = 1852.0;
const FT_PER_NM: f64 = 6076.12;

/// Assumptions used where the coding leaves the size of a leg to the aircraft.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Options {
    /// Ground speed that times holds and procedure turns, knots.
    pub ground_speed_kt: f64,
    /// Climb gradient that ends course-to-altitude legs, feet per nm.
    pub climb_ft_per_nm: f64,
}

impl Default for Options {
    /// ARINC 424-18 Attachment 5's figures for drawing coded procedures: 210 kt
    /// ground speed (3.5 nm a minute) and a 500 ft/nm climb from the missed
    /// approach point. A caller that knows the aircraft should pass its own.
    fn default() -> Self {
        Options { ground_speed_kt: 210.0, climb_ft_per_nm: 500.0 }
    }
}

/// The kind of approach, as the plate's title names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ApproachType {
    Ils,
    Loc,
    LocBackCourse,
    Lda,
    Sdf,
    Igs,
    Gls,
    RnavGps,
    RnavRnp,
    Gps,
    Vor,
    VorDme,
    Ndb,
    NdbDme,
    Tacan,
    /// The game's own approach for an airport without a published one.
    Generated,
}

impl ApproachType {
    /// From the final approach's ARINC route type (5.7).
    pub fn from_route_type(c: char) -> Option<Self> {
        Some(match c {
            'I' => Self::Ils,
            'L' => Self::Loc,
            'B' => Self::LocBackCourse,
            'X' => Self::Lda,
            'U' => Self::Sdf,
            'G' => Self::Igs,
            'J' => Self::Gls,
            'R' => Self::RnavGps,
            'H' => Self::RnavRnp,
            'P' => Self::Gps,
            // s is a vor approach flown with the vor's dme; the faa titles them vor.
            'V' | 'S' => Self::Vor,
            'D' => Self::VorDme,
            'N' => Self::Ndb,
            'Q' => Self::NdbDme,
            'T' => Self::Tacan,
            _ => return None,
        })
    }

    /// The words the FAA uses for it in a plate title.
    pub fn chart_name(self) -> &'static str {
        match self {
            Self::Ils => "ILS",
            Self::Loc => "LOC",
            Self::LocBackCourse => "LOC BC",
            Self::Lda => "LDA",
            Self::Sdf => "SDF",
            Self::Igs => "IGS",
            Self::Gls => "GLS",
            Self::RnavGps => "RNAV (GPS)",
            Self::RnavRnp => "RNAV (RNP)",
            Self::Gps => "GPS",
            Self::Vor => "VOR",
            Self::VorDme => "VOR/DME",
            Self::Ndb => "NDB",
            Self::NdbDme => "NDB/DME",
            Self::Tacan => "TACAN",
            Self::Generated => "RNAV",
        }
    }

    /// Flown on a localizer course.
    pub fn is_localizer(self) -> bool {
        matches!(self, Self::Ils | Self::Loc | Self::LocBackCourse | Self::Lda | Self::Sdf | Self::Igs)
    }
}

/// What gives the pilot vertical guidance on the final approach.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VerticalGuidance {
    /// An ILS (or IGS) glide slope.
    Glideslope,
    /// A GLS glide path.
    Gls,
    /// An RNAV (GPS) approach with LPV minimums.
    Lpv,
    /// Barometric VNAV: LNAV/VNAV minimums, or an RNAV (RNP) approach.
    BaroVnav,
    /// None: a non-precision approach. A coded descent angle may still be advisory.
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turn {
    Left,
    Right,
    Either,
}

impl Turn {
    fn from_code(c: Option<char>) -> Option<Turn> {
        match c? {
            'L' => Some(Turn::Left),
            'R' => Some(Turn::Right),
            'E' => Some(Turn::Either),
            _ => None,
        }
    }
}

/// What a fix is on the procedure, from its waypoint description code (ARINC 5.17).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// Initial approach fix.
    Iaf,
    /// An initial approach fix with a hold (in lieu of a procedure turn).
    IafHold,
    /// Intermediate fix.
    If,
    /// Final approach course fix: where the final course begins.
    Facf,
    /// Final approach fix.
    Faf,
    /// A named step-down fix.
    StepDown,
    /// An unnamed step-down fix (a DME or along-track distance).
    UnnamedStepDown,
    /// A fix where the final course turns.
    CourseChange,
    /// Missed approach point.
    Map,
    /// Final end point (vertical coding of a non-precision approach).
    FinalEndPoint,
    /// The fix the missed approach holds at.
    MissedHolding,
    /// A holding fix elsewhere.
    Holding,
    /// The runway threshold.
    Runway,
}

/// Which part of the approach a leg is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Segment {
    /// From the initial approach fix: the chosen transition, course reversals included.
    Initial,
    /// From the intermediate fix (or final approach course fix) to the final approach fix.
    Intermediate,
    /// From the final approach fix to the missed approach point.
    Final,
    /// From the missed approach point to the missed approach holding fix.
    Missed,
    /// The missed approach hold.
    Hold,
}

/// An altitude restriction as the plate publishes it, feet MSL.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AltRule {
    At(f64),
    AtOrAbove(f64),
    AtOrBelow(f64),
    Between { above: f64, below: f64 },
}

impl AltRule {
    /// The lowest altitude it allows.
    pub fn floor(self) -> Option<f64> {
        match self {
            AltRule::At(a) | AltRule::AtOrAbove(a) => Some(a),
            AltRule::Between { above, .. } => Some(above),
            AltRule::AtOrBelow(_) => None,
        }
    }

// (for the coach, the briefing, the picker and the profile strip: steps 3-5)
#[allow(dead_code)]
    /// The highest altitude it allows.
    pub fn ceiling(self) -> Option<f64> {
        match self {
            AltRule::At(a) | AltRule::AtOrBelow(a) => Some(a),
            AltRule::Between { below, .. } => Some(below),
            AltRule::AtOrAbove(_) => None,
        }
    }

    /// The altitude to aim for: the restriction itself, or its lower edge.
    pub fn target(self) -> f64 {
        match self {
            AltRule::At(a) | AltRule::AtOrAbove(a) | AltRule::AtOrBelow(a) => a,
            AltRule::Between { above, .. } => above,
        }
    }
}

/// A fix's altitude restriction and what else the coding says about altitude there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AltConstraint {
    pub rule: AltRule,
    /// The ARINC altitude description code (5.29) it came from.
    pub code: char,
    /// The glide slope intercept altitude (codes I and J on the final approach course fix).
    pub gs_intercept_ft: Option<f64>,
    /// Whether the plate prints it. False for the CIFP's own initial climb on a missed
    /// approach that publishes none (see `missed_climb_charted`).
    pub charted: bool,
}

/// A speed limit, knots indicated.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SpeedLimit {
    AtOrBelow(f64),
    AtOrAbove(f64),
    At(f64),
}

/// How a hold ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HoldKind {
    /// HF: one circuit, in lieu of a procedure turn.
    InLieuOfProcedureTurn,
    /// HA: until an altitude is reached.
    UntilAltitude,
    /// HM: until cleared (the missed approach hold).
    UntilCleared,
}

/// A hold's inbound leg length.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HoldLeg {
    Minutes(f64),
    Nm(f64),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Hold {
    pub fix: String,
    pub pos: (f64, f64),
    pub kind: HoldKind,
    pub inbound_true: f64,
    /// The charted inbound course; none for generated procedures.
    pub inbound_mag: Option<f64>,
    pub turn: Turn,
    pub leg: HoldLeg,
}

impl Hold {
    /// The inbound leg's length at a ground speed, nm.
    pub fn leg_nm(&self, ground_speed_kt: f64) -> f64 {
        match self.leg {
            HoldLeg::Nm(d) => d,
            HoldLeg::Minutes(m) => m * ground_speed_kt / 60.0,
        }
    }

    /// One circuit from the fix: the turn outbound, the outbound leg, the turn
    /// inbound and the inbound leg back to the fix, at a ground speed.
    pub fn racetrack(&self, ground_speed_kt: f64) -> Vec<(f64, f64)> {
        let local = Local::new(self.pos);
        let r = turn_radius_nm(ground_speed_kt);
        let l = self.leg_nm(ground_speed_kt);
        let u = dir(self.inbound_true);
        let side = if self.turn == Turn::Left { -1.0 } else { 1.0 };
        let n = DVec2::new(u.y, -u.x) * side;
        let f = DVec2::ZERO;
        let cw = side > 0.0;
        let mut pts = arc_pts(f + n * r, r, f, f + n * 2.0 * r, cw);
        let b = f + n * 2.0 * r - u * l;
        pts.push(b);
        pts.extend(arc_pts(f + n * r - u * l, r, b, f - u * l, cw).into_iter().skip(1));
        pts.push(f);
        pts.into_iter().map(|p| local.ll(p)).collect()
    }
}

/// Why a leg is drawn other than exactly as coded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Approx {
    /// Ends where an assumed climb gradient reaches the altitude (CA, FA, VA, HA).
    ClimbGradient,
    /// Its size depends on the speed flown (holds).
    SpeedDependent,
    /// A procedure turn drawn to standard dimensions within its limit.
    ProcedureTurnShape,
    /// Starts off the published course and is drawn straight to the fix.
    JoinsCourse,
    /// Ends by ATC vectors or the pilot (FM, VM): drawn a few miles out.
    ManualTermination,
    /// The intercept it ends on could not be found: drawn a short way along.
    NoIntercept,
    /// The fix is passed on the way into the leg before it (after a course reversal).
    Joined,
}

/// Whether the drawn and flown leg is the published one.
#[derive(Clone, Debug, PartialEq)]
pub enum Flown {
    AsCoded,
    Approximated(Approx),
    /// Not drawn or flown as published: the UI must say so.
    NotAsPublished(String),
}

/// The leg's drawn shape.
#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    /// The start of a route: a fix with no path.
    Point,
    Line,
    /// A constant radius arc (RF) or DME arc (AF).
    Arc { centre: (f64, f64), radius_nm: f64, turn: Turn },
    Hold(Hold),
    /// A 45/180 procedure turn (PI): outbound course and turn direction as coded.
    ProcedureTurn { outbound_true: f64, turn: Turn, limit_nm: Option<f64> },
}

/// One leg, resolved.
#[derive(Clone, Debug, PartialEq)]
pub struct PlanLeg {
    /// The ARINC path terminator (IF, TF, CF, DF, RF, AF, CA, HM...).
    pub pt: String,
    pub fix: Option<String>,
    /// Where the fix is; a procedure turn and a joined fix do not end there.
    pub fix_pos: Option<(f64, f64)>,
    pub segment: Segment,
    pub roles: Vec<Role>,
    pub fly_over: bool,
    pub start: (f64, f64),
    pub end: (f64, f64),
    /// What to draw, start to end; one circuit for a hold.
    pub path: Vec<(f64, f64)>,
    /// The published course or heading made true, else the track flown.
    pub course_true: Option<f64>,
    /// The charted magnetic number for it; none for generated procedures.
    pub course_mag: Option<f64>,
    /// Whether the course is coded (a CF course, a heading) rather than worked out from the fixes.
    pub course_coded: bool,
    /// A heading to fly (V legs) rather than a track.
    pub heading: bool,
    pub turn: Option<Turn>,
    pub shape: Shape,
    pub length_nm: f64,
    /// Distance along the drawn procedure where the leg starts and ends, nm.
    pub along_start_nm: f64,
    pub along_end_nm: f64,
    pub alt: Option<AltConstraint>,
    /// The altitude on the coded vertical path at the fix, if the coding gives it.
    pub path_alt_ft: Option<f64>,
    pub speed: Option<SpeedLimit>,
    /// The coded vertical angle, degrees, negative going down.
    pub vangle: Option<f64>,
    /// The recommended navaid, like i-gwq's igwq.
    pub navaid: Option<String>,
    /// The coded route distance, nm.
    pub coded_nm: Option<f64>,
    pub flown: Flown,
}

/// Where a threshold crossing height comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TchSource {
    /// The LPV's final approach segment data block.
    PathPoint,
    /// The ILS glide slope's height over the threshold.
    Glideslope,
    /// The altitude coded at the runway on this procedure, less the threshold elevation.
    RunwayFix,
    /// The game's generated procedure (50 ft).
    Generated,
}

/// How the glidepath angle is known.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathKind {
    /// An electronic glide slope (ILS) or LPV glide path.
    Electronic,
    /// A coded vertical path flown with VNAV (LNAV/VNAV, RNP).
    Vnav,
    /// A coded descent angle on a non-precision approach: advisory, to a minimum descent altitude.
    Advisory,
    /// Not published: worked out here from the final approach fix's altitude to 50 ft over the threshold.
    Derived,
    /// The game's generated procedure.
    Generated,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glidepath {
    pub angle_deg: f64,
    pub kind: PathKind,
    pub tch_ft: Option<f64>,
    pub tch_source: Option<TchSource>,
    /// Where the path is anchored: the altitude it crosses `anchor_along_nm` at.
    pub anchor_ft: f64,
    pub anchor_along_nm: f64,
}

impl Glidepath {
    /// The path's altitude at a distance along the procedure, on its straight line.
    pub fn alt_at(&self, along_nm: f64) -> f64 {
        self.anchor_ft + (self.anchor_along_nm - along_nm) * FT_PER_NM * self.angle_deg.to_radians().tan()
    }
}

/// The runway the final leads to.
#[derive(Clone, Debug, PartialEq)]
pub struct RunwayInfo {
    /// Like 28R.
    pub ident: String,
    /// The landing threshold point: the CIFP's where it has the runway, else the game's.
    pub threshold: (f64, f64),
    pub elev_ft: f64,
    pub length_m: Option<f64>,
    pub displaced_m: f64,
    /// The game's own threshold for that end (airports.rs), where it has one,
    /// and how far it lies from the CIFP's, metres.
    pub game_threshold: Option<(f64, f64)>,
    pub game_offset_m: Option<f64>,
    /// The game's threshold at the far end of the same runway: with `game_threshold`,
    /// the centreline an aircraft lands and rolls out on in the game.
    pub game_far: Option<(f64, f64)>,
}

/// A localizer the approach flies.
#[derive(Clone, Debug, PartialEq)]
pub struct LocalizerInfo {
    /// Like I-GWQ.
    pub ident: String,
    pub mhz: f64,
    pub course_true: Option<f64>,
    pub course_mag: Option<f64>,
    pub gs_angle: Option<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FinalApproach {
    /// Leg index of the final approach fix and of the missed approach point.
    pub faf: Option<usize>,
    pub map: Option<usize>,
    /// The published final approach course.
    pub course_true: Option<f64>,
    pub course_mag: Option<f64>,
    pub glidepath: Option<Glidepath>,
    pub runway: Option<RunwayInfo>,
    /// Distance along the procedure of the threshold, where there is a runway.
    pub threshold_along_nm: Option<f64>,
    pub localizer: Option<LocalizerInfo>,
    /// The navaid the final is flown from (the recommended navaid on the final).
    pub navaid: Option<String>,
}

/// One approach, ready to fly, draw and brief.
#[derive(Clone, Debug, PartialEq)]
pub struct ApproachPlan {
    pub airport: String,
    /// The CIFP identifier, like I28R or R28RZ, or G28R for a generated one.
    pub name: String,
    pub transition: Option<String>,
    pub kind: ApproachType,
    /// The variant letter, like Z in RNAV (GPS) Z RWY 28R, or the letter of a circling approach.
    pub variant: Option<char>,
    pub runway: Option<String>,
    /// A circling-only approach (no runway in its name).
    pub circling: bool,
    /// A title in the plate's words, like ILS RWY 28R. The plate itself may add "OR LOC".
    pub title: String,
    pub generated: bool,
    /// The magnetic variation the charted courses use, east positive. None for generated.
    pub var: Option<f64>,
    pub vertical: VerticalGuidance,
    /// Authorized RNAV levels of service, like LPV, LNAV/VNAV, LNAV.
    pub service: Vec<String>,
    /// The WAAS channel and reference path the plate prints, where coded.
    pub waas: Option<(String, String)>,
    pub legs: Vec<PlanLeg>,
    /// Index of the first missed approach leg; none if the data has no missed approach.
    pub missed_start: Option<usize>,
    pub final_app: FinalApproach,
    pub cycle: Option<navdata::Cycle>,
    pub options: Options,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlanError {
    UnknownApproach,
    UnknownTransition,
    NoLegs,
}

/// The altitude window at a point along the procedure.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Window {
    /// The published minimum altitude here, from the restriction at the next fix.
    pub floor_ft: Option<f64>,
    /// The published maximum, from the next fix's at or at-or-below restriction.
    pub ceiling_ft: Option<f64>,
    /// The altitude on the glidepath or vertical path, between the final approach fix and the threshold.
    pub path_ft: Option<f64>,
    pub path_kind: Option<PathKind>,
    /// The next restriction ahead: "descend to 3000 by CEPIN".
    pub next: Option<NextConstraint>,
    /// Past the last published altitude on the final: the floor is the pilot's
    /// decision altitude or minimum descent altitude, which the data does not have.
    pub needs_minimums: bool,
    /// On the missed approach: restrictions are climbs.
    pub missed: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct NextConstraint {
    pub leg: usize,
    pub fix: String,
    pub along_nm: f64,
    pub dist_nm: f64,
    pub rule: AltRule,
}

/// Where a position lies on the drawn procedure.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Located {
    pub leg: usize,
    pub along_nm: f64,
    /// Cross track, nm, right of the path positive.
    pub cross_nm: f64,
}

// ---------------------------------------------------------------- local plane

/// A flat east/north plane in nm around a point: plenty for an approach's few tens of miles.
#[derive(Clone, Copy)]
struct Local {
    o: (f64, f64),
    k: f64,
}

impl Local {
    fn new(o: (f64, f64)) -> Self {
        Local { o, k: o.0.to_radians().cos().max(0.01) }
    }

    fn xy(&self, p: (f64, f64)) -> DVec2 {
        let dlon = (p.1 - self.o.1 + 540.0).rem_euclid(360.0) - 180.0;
        DVec2::new(dlon * 60.0 * self.k, (p.0 - self.o.0) * 60.0)
    }

    fn ll(&self, v: DVec2) -> (f64, f64) {
        (self.o.0 + v.y / 60.0, (self.o.1 + v.x / (60.0 * self.k) + 540.0).rem_euclid(360.0) - 180.0)
    }
}

/// Unit vector of a true course on the local plane.
fn dir(c: f64) -> DVec2 {
    let r = c.to_radians();
    DVec2::new(r.sin(), r.cos())
}

fn bearing(v: DVec2) -> f64 {
    v.x.atan2(v.y).to_degrees().rem_euclid(360.0)
}

/// The radius of a rate one turn, or of a 25 degree bank turn where that is wider (ARINC's bank limit), nm.
pub fn turn_radius_nm(ground_speed_kt: f64) -> f64 {
    let v = ground_speed_kt * NM / 3600.0;
    let rate_one = v / 3f64.to_radians() / NM;
    let bank = v * v / (9.80665 * 25f64.to_radians().tan()) / NM;
    rate_one.max(bank)
}

/// Points on an arc round a centre from a to b, clockwise or not, every few degrees.
fn arc_pts(c: DVec2, r: f64, a: DVec2, b: DVec2, cw: bool) -> Vec<DVec2> {
    let (ba, bb) = (bearing(a - c), bearing(b - c));
    let mut sweep = if cw { (bb - ba).rem_euclid(360.0) } else { -(ba - bb).rem_euclid(360.0) };
    if sweep.abs() < 1e-6 {
        sweep = if cw { 360.0 } else { -360.0 };
    }
    let n = ((sweep.abs() / 5.0).ceil() as usize).max(2);
    (0..=n).map(|i| c + dir(ba + sweep * i as f64 / n as f64) * r).collect()
}

fn arc_len(c: DVec2, r: f64, a: DVec2, b: DVec2, cw: bool) -> f64 {
    let (ba, bb) = (bearing(a - c), bearing(b - c));
    let sweep = if cw { (bb - ba).rem_euclid(360.0) } else { (ba - bb).rem_euclid(360.0) };
    r * sweep.to_radians()
}

/// Where a ray from p along d first meets the line through q along e, if ahead.
fn ray_line(p: DVec2, d: DVec2, q: DVec2, e: DVec2) -> Option<DVec2> {
    let den = d.perp_dot(e);
    if den.abs() < 1e-9 {
        return None;
    }
    let t = (q - p).perp_dot(e) / den;
    (t > 1e-6).then(|| p + d * t)
}

/// Where a ray from p along d crosses the circle round c of radius r, the first crossing ahead.
fn ray_circle(p: DVec2, d: DVec2, c: DVec2, r: f64) -> Option<DVec2> {
    let f = p - c;
    let b = f.dot(d);
    let disc = b * b - (f.length_squared() - r * r);
    if disc < 0.0 {
        return None;
    }
    let s = disc.sqrt();
    [-b - s, -b + s].into_iter().find(|t| *t > 1e-6).map(|t| p + d * t)
}

// ---------------------------------------------------------------- reading the coding

fn roles_of(c: &Coded, pt: &str, fix: &str) -> Vec<Role> {
    let mut v = Vec::new();
    match c.col(43) {
        'A' => v.push(Role::Iaf),
        'B' => v.push(Role::If),
        'C' => v.push(Role::IafHold),
        'D' => v.extend([Role::Iaf, Role::Facf]),
        'E' => v.push(Role::FinalEndPoint),
        'F' => v.push(Role::Faf),
        'H' => v.push(Role::Holding),
        'I' => v.push(Role::Facf),
        'M' => v.push(Role::Map),
        _ => {}
    }
    match c.col(42) {
        'S' => v.push(Role::StepDown),
        'A' | 'B' => v.push(Role::UnnamedStepDown),
        'R' => v.push(Role::CourseChange),
        _ => {}
    }
    if c.col(40) == 'G' || fix.starts_with("RW") {
        v.push(Role::Runway);
    }
    if pt == "HF" && c.col(43) == 'A' {
        v.retain(|r| *r != Role::Iaf);
        v.push(Role::IafHold);
    }
    v
}

/// Roles of a generated procedure's fixes, by the names `navdata::generated` gives them.
fn generated_roles(fix: &str) -> Vec<Role> {
    match fix.get(..2) {
        Some("IA" | "IL" | "IR") => vec![Role::Iaf],
        Some("IF") => vec![Role::If],
        Some("FF") => vec![Role::Faf],
        Some("RW") => vec![Role::Map, Role::Runway],
        Some("MH") => vec![Role::MissedHolding],
        _ => Vec::new(),
    }
}

fn constraint(l: &RawLeg) -> Option<AltConstraint> {
    let a1 = l.alt1?;
    let a2 = l.alt2;
    let (rule, gs) = match l.alt_desc {
        '+' => (AltRule::AtOrAbove(a1), None),
        '-' => (AltRule::AtOrBelow(a1), None),
        // b: the higher altitude comes first.
        'B' => (AltRule::Between { above: a2.unwrap_or(a1).min(a1), below: a2.unwrap_or(a1).max(a1) }, None),
        'C' => (AltRule::AtOrAbove(a2.unwrap_or(a1)), None),
        'G' | 'X' => (AltRule::At(a1), None),
        'H' | 'V' => (AltRule::AtOrAbove(a1), None),
        'Y' => (AltRule::AtOrBelow(a1), None),
        'I' => (AltRule::At(a1), a2),
        'J' => (AltRule::AtOrAbove(a1), a2),
        _ => (AltRule::At(a1), None),
    };
    Some(AltConstraint { rule, code: l.alt_desc, gs_intercept_ft: gs, charted: true })
}

/// The altitude on the coded vertical path at the fix: the second altitude of codes G, H, V, X and Y.
fn coded_path_alt(l: &RawLeg) -> Option<f64> {
    matches!(l.alt_desc, 'G' | 'H' | 'V' | 'X' | 'Y').then_some(l.alt2).flatten()
}

fn speed_of(l: &RawLeg, c: &Coded) -> Option<SpeedLimit> {
    let s = l.speed?;
    Some(match c.speed_desc {
        Some('+') => SpeedLimit::AtOrAbove(s),
        Some('@') | None => SpeedLimit::At(s),
        _ => SpeedLimit::AtOrBelow(s),
    })
}

/// The kind, runway, variant and circling letter in a CIFP approach identifier.
/// I28R, R28RZ, R21-Y, H03-Z, VOR-A, VDM-B, R029 (a helicopter course).
pub fn parse_ident(name: &str) -> (Option<String>, Option<char>, bool) {
    let b = name.as_bytes();
    let digits: String = name.chars().skip(1).take_while(|c| c.is_ascii_digit()).collect();
    if digits.len() == 2 {
        let mut rest = name[1 + 2..].chars().peekable();
        let mut rwy = digits;
        if let Some(&c) = rest.peek() {
            if matches!(c, 'L' | 'R' | 'C') {
                rwy.push(c);
                rest.next();
            }
        }
        let var = rest.filter(|c| *c != '-').next();
        // a lone l, r or c after the number is the runway, never a variant.
        return (Some(rwy), var, false);
    }
    if digits.len() == 3 {
        return (Some(digits), None, false);
    }
    // circling: three letters, an optional dash, the letter.
    let var = (b.len() >= 4).then(|| *b.last().unwrap() as char).filter(|c| c.is_ascii_alphabetic());
    (None, var, true)
}

fn title_of(kind: ApproachType, runway: Option<&str>, variant: Option<char>, circling: bool) -> String {
    let t = kind.chart_name();
    match (runway, variant, circling) {
        (_, Some(v), true) => format!("{t}-{v}"),
        (Some(r), Some(v), false) => format!("{t} {v} RWY {r}"),
        (Some(r), None, _) => format!("{t} RWY {r}"),
        _ => t.to_string(),
    }
}

fn vertical_of(kind: ApproachType, service: &[String]) -> VerticalGuidance {
    match kind {
        ApproachType::Ils | ApproachType::Igs => VerticalGuidance::Glideslope,
        ApproachType::Gls => VerticalGuidance::Gls,
        ApproachType::RnavRnp => VerticalGuidance::BaroVnav,
        ApproachType::RnavGps if service.iter().any(|s| s == "LPV") => VerticalGuidance::Lpv,
        ApproachType::RnavGps if service.iter().any(|s| s == "LNAV/VNAV") => VerticalGuidance::BaroVnav,
        _ => VerticalGuidance::None,
    }
}

// ---------------------------------------------------------------- building

/// One coded leg with where it came from.
struct Src {
    raw: RawLeg,
    coded: Coded,
    seg: Segment,
    roles: Vec<Role>,
}

/// The legs of an approach in flying order: the transition, the final, the missed approach.
fn sources(apt: &str, name: &str, trans: Option<&str>) -> Result<(Vec<Src>, Option<&'static navdata::Approach>), PlanError> {
    let db = navdata::Db::get();
    let routes = db.approach_routes(apt, name);
    let fin = routes.iter().find(|r| r.trans.is_empty()).ok_or(PlanError::UnknownApproach)?;
    let tr = match trans {
        Some(t) => Some(routes.iter().find(|r| r.trans == t).ok_or(PlanError::UnknownTransition)?),
        None => None,
    };
    let pair = |r: &navdata::Route, seg: Segment| -> Vec<Src> {
        r.legs.iter().enumerate().map(|(i, l)| Src { raw: l.clone(), coded: r.coded.get(i).cloned().unwrap_or_default(), seg, roles: Vec::new() }).collect()
    };
    let mut out = tr.map(|r| pair(r, Segment::Initial)).unwrap_or_default();
    out.extend(pair(fin, Segment::Intermediate));
    let info = db.approach(apt, name);
    if let Some(a) = info {
        out.extend(a.missed.iter().zip(a.missed_coded.iter().chain(std::iter::repeat(&Coded::default()))).map(|(l, c)| Src { raw: l.clone(), coded: c.clone(), seg: Segment::Missed, roles: Vec::new() }));
    } else if navdata::is_generated(name) {
        out.extend(generated_missed(&fin.legs));
    }
    if out.is_empty() {
        return Err(PlanError::NoLegs);
    }
    Ok((out, info))
}

/// A generated approach's missed approach: straight ahead to the intermediate fix's
/// altitude, then direct to the intermediate fix and hold there on the final course,
/// right turns, one minute. The game's own design, like the rest of `navdata::generated`.
fn generated_missed(fin: &[RawLeg]) -> Vec<Src> {
    let (Some(iff), Some(rw)) = (fin.first(), fin.last()) else { return Vec::new() };
    let Some(c) = rw.course else { return Vec::new() };
    let alt = iff.alt1;
    let ca = RawLeg { fix: String::new(), lat: 0.0, lon: 0.0, pt: "CA".into(), course: Some(c), alt_desc: '+', alt1: alt, alt2: None, speed: None };
    let df = RawLeg { pt: "DF".into(), alt_desc: '+', ..iff.clone() };
    let hm = RawLeg { pt: "HM".into(), alt_desc: '+', course: Some(c), ..iff.clone() };
    let coded = |turn: Option<char>, minutes: Option<f64>| Coded { turn, minutes, ..Coded::default() };
    vec![
        Src { raw: ca, coded: coded(None, None), seg: Segment::Missed, roles: Vec::new() },
        Src { raw: df, coded: coded(Some('R'), None), seg: Segment::Missed, roles: Vec::new() },
        Src { raw: hm, coded: coded(Some('R'), Some(1.0)), seg: Segment::Missed, roles: Vec::new() },
    ]
}

// (for the coach, the briefing, the picker and the profile strip: steps 3-5)
#[allow(dead_code)]
/// Assembles an approach with ARINC's drawing assumptions (see `Options`).
pub fn build(apt: &str, name: &str, trans: Option<&str>) -> Result<ApproachPlan, PlanError> {
    build_with(apt, name, trans, Options::default())
}

/// Assembles an approach at an airport, through a transition (an IAF's route, as
/// `Db::other_trans` lists them) or from the intermediate fix when none is given.
pub fn build_with(apt: &str, name: &str, trans: Option<&str>, opt: Options) -> Result<ApproachPlan, PlanError> {
    let db = navdata::Db::get();
    let generated = navdata::is_generated(name);
    let (mut src, info) = sources(apt, name, trans)?;
    let var = if generated { None } else { Some(info.map(|a| a.var).unwrap_or(0.0)) };
    let kind = if generated { ApproachType::Generated } else { info.and_then(|a| ApproachType::from_route_type(a.rtype)).unwrap_or(ApproachType::RnavGps) };
    let (id_rwy, variant, circling) = if generated { (Some(navdata::approach_runway(name)), None, false) } else { parse_ident(name) };
    let service = info.map(|a| a.service.clone()).unwrap_or_default();
    let vertical = if generated { VerticalGuidance::None } else { vertical_of(kind, &service) };

    for x in src.iter_mut() {
        x.roles = if generated { generated_roles(&x.raw.fix) } else { roles_of(&x.coded, &x.raw.pt, &x.raw.fix) };
        if matches!(x.seg, Segment::Missed) && matches!(x.raw.pt.as_str(), "HM" | "HA") {
            x.roles.push(Role::MissedHolding);
        }
    }
    // the final starts where the transition ends: one leg for the shared fix, with the roles of both.
    if let Some(k) = src.iter().position(|s| s.seg == Segment::Intermediate) {
        if k > 0 && src[k].raw.pt == "IF" && src[k - 1].raw.fix == src[k].raw.fix && !src[k].raw.fix.is_empty() {
            let f = src.remove(k);
            let p = &mut src[k - 1];
            // keep the final's altitude coding (it carries the glide slope intercept), the transition's path.
            if f.raw.alt1.is_some() {
                p.raw.alt_desc = f.raw.alt_desc;
                p.raw.alt1 = f.raw.alt1;
                p.raw.alt2 = f.raw.alt2;
            }
            p.raw.speed = p.raw.speed.or(f.raw.speed);
            for r in f.roles {
                if !p.roles.contains(&r) {
                    p.roles.push(r);
                }
            }
            p.seg = Segment::Intermediate;
        }
    }

    // where the final segment starts: after the final approach fix.
    let mut seen_faf = false;
    for s in src.iter_mut() {
        if s.seg == Segment::Intermediate && seen_faf {
            s.seg = Segment::Final;
        }
        if s.seg == Segment::Intermediate && s.roles.contains(&Role::Faf) {
            seen_faf = true;
        }
        if s.seg == Segment::Missed && matches!(s.raw.pt.as_str(), "HM" | "HA") {
            s.seg = Segment::Hold;
        }
    }
    // no coded final approach fix (some circling procedures): the final is the leg into the map.
    if !seen_faf {
        if let Some(m) = src.iter().rposition(|s| s.seg == Segment::Intermediate) {
            src[m].seg = Segment::Final;
        }
    }

    let origin = src.iter().find(|s| !s.raw.fix.is_empty()).map(|s| (s.raw.lat, s.raw.lon)).unwrap_or_default();
    let local = Local::new(origin);
    let mut legs: Vec<PlanLeg> = Vec::new();
    let mut at = origin;
    let mut along = 0.0;
    let mut alt_now: Option<f64> = None;
    // airports.rs keeps elevations in metres.
    let elev = crate::airports::Db::get().find(apt).map(|i| (crate::airports::Db::get().apts[i as usize].elev / crate::airports::FT) as f64);
    for i in 0..src.len() {
        let s = &src[i];
        let next = src.get(i + 1);
        let mut leg = resolve(s, next, at, alt_now, &local, var, opt);
        leg.along_start_nm = along;
        along += leg.length_nm;
        leg.along_end_nm = along;
        at = leg.end;
        if let Some(a) = leg.alt.map(|a| a.rule.target()).or(leg.path_alt_ft) {
            alt_now = Some(a);
        }
        legs.push(leg);
    }
    let missed_start = legs.iter().position(|l| l.segment == Segment::Missed || l.segment == Segment::Hold);
    if let (Some(m), Some(e)) = (missed_start, elev) {
        missed_climb_charted(&mut legs[m], e);
    }

    let runway_ident = legs.iter().rev().find(|l| l.fix.as_deref().is_some_and(|f| f.starts_with("RW")) && l.segment != Segment::Missed).and_then(|l| l.fix.as_ref()).map(|f| f[2..].to_string()).or(id_rwy.filter(|r| r.len() < 4));
    let mut plan = ApproachPlan {
        airport: apt.to_string(),
        name: name.to_string(),
        transition: trans.map(String::from),
        kind,
        variant,
        runway: runway_ident.clone(),
        circling,
        title: title_of(kind, runway_ident.as_deref().or(if generated { Some(&name[1..]) } else { None }), variant, circling),
        generated,
        var,
        vertical,
        service,
        waas: info.and_then(|a| a.path.as_ref()).filter(|p| !p.channel.is_empty()).map(|p| (p.channel.clone(), p.ref_path.clone())),
        legs,
        missed_start,
        final_app: FinalApproach { faf: None, map: None, course_true: None, course_mag: None, glidepath: None, runway: None, threshold_along_nm: None, localizer: None, navaid: None },
        cycle: if generated { None } else { db.cycle.clone() },
        options: opt,
    };
    plan.final_app = final_approach(&plan, info);
    Ok(plan)
}

/// The CIFP codes a missed approach that publishes no first altitude as a climb to the
/// lowest of the DA, the MDA or 400 ft above the airport (CIFP readme, "Missed Approach").
/// That number is not on the plate: a first CA leg to under 500 ft above the airport is marked uncharted.
fn missed_climb_charted(l: &mut PlanLeg, elev_ft: f64) {
    if l.pt == "CA" {
        if let Some(a) = l.alt.as_mut() {
            if a.rule.target() <= elev_ft + 500.0 {
                a.charted = false;
            }
        }
    }
}

fn resolve(s: &Src, next: Option<&Src>, at: (f64, f64), alt_now: Option<f64>, local: &Local, var: Option<f64>, opt: Options) -> PlanLeg {
    let l = &s.raw;
    let c = &s.coded;
    let pt = l.pt.as_str();
    let has_fix = !l.fix.is_empty() && (l.lat != 0.0 || l.lon != 0.0);
    let fixp = (l.lat, l.lon);
    let turn = Turn::from_code(c.turn);
    // (a leg on a vor's radial is charted by that vor's declination: navdata's per-leg variation)
    let lvar = var.map(|v| c.var.unwrap_or(v));
    let mag = |t: f64| lvar.map(|v| (t - v).rem_euclid(360.0));
    let p = local.xy(at);
    let mut leg = PlanLeg {
        pt: l.pt.clone(),
        fix: has_fix.then(|| l.fix.clone()),
        fix_pos: has_fix.then_some(fixp),
        segment: s.seg,
        roles: s.roles.clone(),
        fly_over: matches!(c.col(41), 'Y' | 'B'),
        start: at,
        end: at,
        path: vec![at],
        course_true: l.course,
        course_mag: l.course.and_then(mag),
        course_coded: l.course.is_some(),
        heading: pt.starts_with('V'),
        turn,
        shape: Shape::Line,
        length_nm: 0.0,
        along_start_nm: 0.0,
        along_end_nm: 0.0,
        alt: constraint(l),
        path_alt_ft: coded_path_alt(l),
        speed: speed_of(l, c),
        vangle: c.vangle.filter(|v| *v != 0.0),
        navaid: (!c.navaid.is_empty()).then(|| c.navaid.clone()),
        coded_nm: c.dist_nm,
        flown: Flown::AsCoded,
    };
    // the missed approach point's coded altitude is where the vertical path crosses it, not a restriction.
    if s.seg != Segment::Missed && s.seg != Segment::Hold && s.roles.contains(&Role::Map) {
        leg.path_alt_ft = l.alt1;
        leg.alt = None;
    }
    let line_to = |leg: &mut PlanLeg, e: DVec2| {
        leg.end = local.ll(e);
        leg.path = vec![at, leg.end];
        leg.length_nm = (e - p).length();
    };
    let course_dir = l.course.map(dir);
    match pt {
        "IF" if !has_fix => leg.flown = Flown::NotAsPublished("IF without a fix".into()),
        "IF" => {
            let e = local.xy(fixp);
            // after a course reversal the next route's first fix may lie behind: joined, not flown to.
            let behind = next.and_then(|n| n.raw.course.or_else(|| (!n.raw.fix.is_empty()).then(|| course(fixp, (n.raw.lat, n.raw.lon))))).is_some_and(|c| (e - p).length() > 0.05 && (e - p).dot(dir(c)) < 0.0);
            if at == fixp || (e - p).length() < 0.01 {
                leg.shape = Shape::Point;
                leg.end = fixp;
                leg.path = vec![fixp];
                leg.start = fixp;
            } else if behind {
                leg.shape = Shape::Point;
                leg.end = at;
                leg.path = vec![at];
                leg.flown = Flown::Approximated(Approx::Joined);
            } else {
                line_to(&mut leg, e);
                leg.course_true = Some(course(at, fixp));
                leg.course_mag = leg.course_true.and_then(mag);
            }
        }
        "TF" | "DF" | "CF" if has_fix => {
            let e = local.xy(fixp);
            line_to(&mut leg, e);
            let trk = if (e - p).length() > 0.01 { course(at, fixp) } else { l.course.unwrap_or(0.0) };
            if pt != "CF" {
                leg.course_true = Some(trk);
                leg.course_mag = mag(trk);
                leg.course_coded = false;
            } else if let Some(cd) = course_dir {
                // off the published course by more than a little: drawn straight to the fix.
                let xt = (p - e).perp_dot(cd).abs();
                if xt > 0.3 && (e - p).length() > 0.05 {
                    leg.flown = Flown::Approximated(Approx::JoinsCourse);
                }
            }
        }
        "RF" | "AF" if has_fix => {
            let e = local.xy(fixp);
            match (c.reference, c.radius_nm, turn) {
                (Some(cen), Some(r), Some(t)) if t != Turn::Either => {
                    let cc = local.xy(cen);
                    let cw = t == Turn::Right;
                    let pts = arc_pts(cc, r, p, e, cw);
                    leg.length_nm = arc_len(cc, r, p, e, cw);
                    leg.path = pts.into_iter().map(|q| local.ll(q)).collect();
                    leg.end = fixp;
                    leg.shape = Shape::Arc { centre: cen, radius_nm: r, turn: t };
                    if pt == "AF" {
                        // the arc's course is not a straight track.
                        leg.course_true = None;
                        leg.course_mag = None;
                    }
                    // the start should lie on the arc.
                    if ((p - cc).length() - r).abs() > 0.3 {
                        leg.flown = Flown::Approximated(Approx::JoinsCourse);
                    }
                }
                _ => {
                    line_to(&mut leg, e);
                    leg.flown = Flown::NotAsPublished(format!("{pt} arc without its centre"));
                }
            }
        }
        "CA" | "FA" | "VA" => {
            let Some(d) = course_dir else {
                leg.flown = Flown::NotAsPublished(format!("{pt} without a course"));
                return leg;
            };
            let start_alt = alt_now.unwrap_or(0.0);
            let to = l.alt1.unwrap_or(start_alt);
            let len = ((to - start_alt) / opt.climb_ft_per_nm).max(0.5);
            line_to(&mut leg, p + d * len);
            leg.flown = Flown::Approximated(Approx::ClimbGradient);
        }
        "CI" | "VI" => {
            let Some(d) = course_dir else {
                leg.flown = Flown::NotAsPublished(format!("{pt} without a course"));
                return leg;
            };
            let hit = next.and_then(|n| intercept(p, d, n, local));
            match hit {
                Some(e) => line_to(&mut leg, e),
                None => {
                    line_to(&mut leg, p + d * 2.0);
                    leg.flown = Flown::Approximated(Approx::NoIntercept);
                }
            }
        }
        "CD" | "VD" | "FD" => {
            let (Some(d), Some(nav), Some(r)) = (course_dir, c.reference, c.dist_nm) else {
                leg.flown = Flown::NotAsPublished(format!("{pt} without its dme"));
                return leg;
            };
            let from = if pt == "FD" && has_fix { local.xy(fixp) } else { p };
            match ray_circle(from, d, local.xy(nav), r) {
                Some(e) => line_to(&mut leg, e),
                None => {
                    line_to(&mut leg, from + d * 2.0);
                    leg.flown = Flown::Approximated(Approx::NoIntercept);
                }
            }
        }
        "CR" | "VR" => {
            let (Some(d), Some(nav), Some(th)) = (course_dir, c.reference, c.theta) else {
                leg.flown = Flown::NotAsPublished(format!("{pt} without its radial"));
                return leg;
            };
            let n = local.xy(nav);
            match ray_line(p, d, n, dir(th)).filter(|q| (*q - n).dot(dir(th)) > 0.0) {
                Some(e) => line_to(&mut leg, e),
                None => {
                    line_to(&mut leg, p + d * 2.0);
                    leg.flown = Flown::Approximated(Approx::NoIntercept);
                }
            }
        }
        "FC" => {
            let (Some(d), Some(len)) = (course_dir, c.dist_nm) else {
                leg.flown = Flown::NotAsPublished("FC without its distance".into());
                return leg;
            };
            let from = if has_fix { local.xy(fixp) } else { p };
            line_to(&mut leg, from + d * len);
        }
        "FM" | "VM" => {
            let Some(d) = course_dir else {
                leg.flown = Flown::NotAsPublished(format!("{pt} without a course"));
                return leg;
            };
            line_to(&mut leg, p + d * 5.0);
            leg.flown = Flown::Approximated(Approx::ManualTermination);
        }
        "HM" | "HF" | "HA" if has_fix => {
            let (Some(inb), Some(t)) = (l.course, turn) else {
                leg.flown = Flown::NotAsPublished("hold without its course or turn".into());
                return leg;
            };
            let hold = Hold {
                fix: l.fix.clone(),
                pos: fixp,
                kind: match pt {
                    "HF" => HoldKind::InLieuOfProcedureTurn,
                    "HA" => HoldKind::UntilAltitude,
                    _ => HoldKind::UntilCleared,
                },
                inbound_true: inb,
                inbound_mag: mag(inb),
                turn: t,
                leg: match (c.minutes, c.dist_nm) {
                    (Some(m), _) => HoldLeg::Minutes(m),
                    (None, Some(d)) => HoldLeg::Nm(d),
                    // arinc attachment 5: at least 4.3 nm before turning inbound where neither is coded.
                    _ => HoldLeg::Nm(4.3),
                },
            };
            // getting to the fix first, if not there already.
            let mut path = Vec::new();
            if (local.xy(fixp) - p).length() > 0.05 {
                path.push(at);
            }
            let track = hold.racetrack(opt.ground_speed_kt);
            leg.length_nm = (local.xy(fixp) - p).length();
            if pt == "HF" {
                // the circuit is part of the way: it counts along the procedure.
                leg.length_nm += track.windows(2).map(|w| dist(w[0], w[1]) / NM).sum::<f64>();
            }
            path.extend(track);
            leg.path = path;
            leg.end = fixp;
            leg.shape = Shape::Hold(hold);
            leg.flown = Flown::Approximated(Approx::SpeedDependent);
        }
        "PI" if has_fix => {
            let (Some(out45), Some(t)) = (l.course, turn) else {
                leg.flown = Flown::NotAsPublished("procedure turn without its course or turn".into());
                return leg;
            };
            // arinc attachment 5: the coded course is the 45 degree leg off the outbound
            // course (the inbound's reciprocal), and the turn is the 180 degree one back.
            let inb = (out45 + 180.0 + if t == Turn::Left { -45.0 } else { 45.0 }).rem_euclid(360.0);
            let f = local.xy(fixp);
            let limit = c.dist_nm;
            let r = turn_radius_nm(opt.ground_speed_kt).min(1.5);
            // a minute outbound and a minute on the 45 degree leg (as arinc 424 describes the pi leg), shrunk
            // to stay inside the limit, but long enough that the turn back stays on its side.
            let minute = opt.ground_speed_kt / 60.0;
            let room = limit.map(|l| ((l - 2.0 * r) / (minute * (1.0 + 0.71))).clamp(0.3, 1.0)).unwrap_or(1.0);
            let leg45 = (minute * room).max(2.0 * r + 0.5);
            let side = if t == Turn::Right { 1.0 } else { -1.0 };
            let u = dir(out45);
            let n = DVec2::new(u.y, -u.x) * side;
            let back = dir(out45 + 180.0);
            let shape = |out: f64| {
                let a = f - dir(inb) * out;
                let b = a + dir(out45) * leg45;
                let b2 = b + n * 2.0 * r;
                (a, b, b2, ray_line(b2, back, f, dir(inb)))
            };
            let mut out = minute * room;
            // the turn back comes onto the inbound course outside the next fix on it (a mile,
            // or what the limit leaves: KCCR VOR 19R's FAWNE is 8.5 nm out, inside its 10),
            // so that fix is flown over rather than joined inside it: outbound for longer.
            let next_out = next.filter(|n| !n.raw.fix.is_empty() && (n.raw.lat != 0.0 || n.raw.lon != 0.0)).map(|n| (local.xy((n.raw.lat, n.raw.lon)) - f).dot(-dir(inb)));
            if let (Some(d), (_, _, _, Some(q))) = (next_out.filter(|d| *d > 0.0), shape(out)) {
                let more = d + 1.0 - (q - f).dot(-dir(inb));
                let far = |m: f64| {
                    let (_, b, _, _) = shape(out + m);
                    (b + n * r - f).length() + r
                };
                let over = limit.map_or(0.0, |l| far(more) - l + 0.05).max(0.0);
                if more > 0.0 && more - over > more - 0.8 {
                    out += more - over;
                }
            }
            let (a, b, b2, hit) = shape(out);
            let q = hit.unwrap_or(b2 + back * 2.0);
            let mut pts = vec![p, f, a, b];
            pts.extend(arc_pts(b + n * r, r, b, b2, t == Turn::Right).into_iter().skip(1));
            pts.push(q);
            leg.path = pts.iter().map(|v| local.ll(*v)).collect();
            leg.length_nm = pts.windows(2).map(|w| (w[1] - w[0]).length()).sum();
            leg.end = local.ll(q);
            leg.shape = Shape::ProcedureTurn { outbound_true: out45, turn: t, limit_nm: limit };
            leg.flown = Flown::Approximated(if hit.is_some() { Approx::ProcedureTurnShape } else { Approx::NoIntercept });
        }
        _ => {
            // a leg type this module does not draw: say so, and go on from its fix if it has one.
            if has_fix {
                line_to(&mut leg, local.xy(fixp));
            }
            leg.flown = Flown::NotAsPublished(format!("{pt} legs are not drawn"));
        }
    }
    leg
}

/// Where a heading or course from p meets the leg after it.
fn intercept(p: DVec2, d: DVec2, n: &Src, local: &Local) -> Option<DVec2> {
    let nl = &n.raw;
    let nf = local.xy((nl.lat, nl.lon));
    match nl.pt.as_str() {
        "AF" => ray_circle(p, d, local.xy(n.coded.reference?), n.coded.radius_nm?),
        _ => ray_line(p, d, nf, dir(nl.course?)),
    }
}

fn final_approach(plan: &ApproachPlan, info: Option<&navdata::Approach>) -> FinalApproach {
    let db = navdata::Db::get();
    let legs = &plan.legs;
    let in_app = |l: &PlanLeg| !matches!(l.segment, Segment::Missed | Segment::Hold);
    let faf = legs.iter().position(|l| in_app(l) && l.roles.contains(&Role::Faf));
    let map = legs.iter().rposition(|l| in_app(l) && l.roles.contains(&Role::Map)).or_else(|| legs.iter().rposition(|l| in_app(l)));
    let map_leg = map.map(|i| &legs[i]);
    let navaid = map_leg.and_then(|l| l.navaid.clone()).or_else(|| faf.and_then(|i| legs[i].navaid.clone()));
    let loc = navaid.as_deref().and_then(|n| db.localizer(&plan.airport, n)).filter(|_| plan.kind.is_localizer());
    let localizer = loc.map(|l| LocalizerInfo {
        ident: if l.ident.starts_with('I') && l.ident.len() == 4 { format!("I-{}", &l.ident[1..]) } else { l.ident.clone() },
        mhz: l.mhz,
        course_true: l.course,
        course_mag: l.course.map(|c| (c - l.decl).rem_euclid(360.0)),
        gs_angle: l.gs_angle,
    });
    let (course_true, course_mag) = match (&localizer, map_leg) {
        (Some(li), _) if li.course_true.is_some() => (li.course_true, li.course_mag),
        (_, Some(m)) => (m.course_true, m.course_mag),
        _ => (None, None),
    };

    let runway = plan.runway.as_ref().map(|r| runway_info(&plan.airport, r)).flatten();
    let threshold_along_nm = match (&runway, map_leg) {
        (Some(rw), Some(m)) => Some(m.along_end_nm + dist(m.end, rw.threshold) / NM),
        _ => None,
    };

    // the glidepath: an ils's glide slope, an lpv's path point, else the coded vertical angle.
    let gp = (|| {
        let m = map_leg?;
        let thr_elev = runway.as_ref().map(|r| r.elev_ft);
        if plan.generated {
            let t = threshold_along_nm?;
            return Some(Glidepath { angle_deg: 3.0, kind: PathKind::Generated, tch_ft: Some(50.0), tch_source: Some(TchSource::Generated), anchor_ft: thr_elev? + 50.0, anchor_along_nm: t });
        }
        let gs_tch = loc.and_then(|l| l.gs_tch_ft);
        let pp = info.and_then(|a| a.path.as_ref());
        let coded = m.vangle.map(|v| v.abs());
        let kind = match plan.vertical {
            VerticalGuidance::Glideslope | VerticalGuidance::Gls | VerticalGuidance::Lpv => PathKind::Electronic,
            VerticalGuidance::BaroVnav => PathKind::Vnav,
            VerticalGuidance::None => PathKind::Advisory,
        };
        let angle = match plan.vertical {
            VerticalGuidance::Glideslope => loc.and_then(|l| l.gs_angle).or(coded),
            VerticalGuidance::Lpv => pp.map(|p| p.gpa).or(coded),
            _ => coded,
        };
        let is_rw = m.roles.contains(&Role::Runway);
        let rw_tch = if is_rw { m.path_alt_ft.zip(thr_elev).map(|(a, e)| a - e) } else { None };
        let (tch, src) = match (plan.vertical, pp, gs_tch) {
            (VerticalGuidance::Glideslope, _, Some(t)) => (Some(t), Some(TchSource::Glideslope)),
            (_, Some(p), _) if plan.kind == ApproachType::RnavGps => (Some(p.tch_ft), Some(TchSource::PathPoint)),
            _ => (rw_tch, rw_tch.map(|_| TchSource::RunwayFix)),
        };
        if let Some(a) = angle.filter(|a| *a > 0.0) {
            // anchored where the coding puts it: the map's crossing altitude, else the threshold.
            let (anchor_ft, anchor_along_nm) = match (m.path_alt_ft, tch, thr_elev, threshold_along_nm) {
                (_, Some(t), Some(e), Some(ta)) if is_rw || plan.vertical == VerticalGuidance::Glideslope => (e + t, ta),
                (Some(pa), _, _, _) => (pa, m.along_end_nm),
                (_, Some(t), Some(e), Some(ta)) => (e + t, ta),
                _ => return None,
            };
            return Some(Glidepath { angle_deg: a, kind, tch_ft: tch, tch_source: src, anchor_ft, anchor_along_nm });
        }
        // no published angle: derived from the faf's altitude to 50 ft over the threshold, for straight-in approaches only.
        let straight_in = info.is_some_and(|a| a.quals.ends_with('S')) && !plan.circling;
        let f = &legs[faf?];
        let faf_alt = f.alt?.rule.target();
        let (e, ta) = (thr_elev?, threshold_along_nm?);
        let d = ta - f.along_end_nm;
        if !straight_in || d <= 0.5 {
            return None;
        }
        let a = ((faf_alt - e - 50.0) / (d * FT_PER_NM)).atan().to_degrees();
        Some(Glidepath { angle_deg: a, kind: PathKind::Derived, tch_ft: Some(50.0), tch_source: None, anchor_ft: e + 50.0, anchor_along_nm: ta })
    })();

    FinalApproach { faf, map, course_true, course_mag, glidepath: gp, runway, threshold_along_nm, localizer, navaid }
}

/// The runway end an approach lands on, from the CIFP's threshold, joined to the game's runway.
pub fn runway_info(apt: &str, rwy: &str) -> Option<RunwayInfo> {
    let adb = crate::airports::Db::get();
    let ndb = navdata::Db::get();
    let want = crate::airports::norm_ident(rwy);
    let game = adb.find(apt).and_then(|i| {
        let a = &adb.apts[i as usize];
        a.rwys.iter().find_map(|r| {
            (0..2).find(|e| crate::airports::norm_ident(&r.ident[*e]) == want).map(|e| ((a.elev / crate::airports::FT) as f64, r.pos[e], r.len as f64, r.disp[e] as f64, r.pos[1 - e]))
        })
    });
    let cifp = ndb.runway_end(apt, rwy);
    let threshold = cifp.map(|c| c.ltp).or(game.and_then(|g| g.1))?;
    let game_threshold = game.and_then(|g| g.1);
    Some(RunwayInfo {
        ident: rwy.to_string(),
        threshold,
        elev_ft: cifp.map(|c| c.elev_ft).or(game.map(|g| g.0)).unwrap_or(0.0),
        length_m: game.map(|g| g.2).filter(|l| *l > 0.0).or(cifp.map(|c| c.len_ft * 0.3048)),
        displaced_m: cifp.map(|c| c.displaced_ft * 0.3048).or(game.map(|g| g.3)).unwrap_or(0.0),
        game_offset_m: game_threshold.map(|g| dist(g, threshold)),
        game_threshold,
        game_far: game.and_then(|g| g.4),
    })
}

/// Where along the procedure a leg's fix is crossed. A procedure turn starts at its
/// fix and ends back on the inbound course; a fix joined after a course reversal lies
/// on the course behind the next leg, and gets the distance it would have there.
fn fix_along(legs: &[PlanLeg], i: usize) -> Option<f64> {
    let l = legs.get(i)?;
    let fp = l.fix_pos?;
    match l.shape {
        Shape::ProcedureTurn { .. } => Some(l.along_start_nm + dist(l.start, fp) / NM),
        _ if matches!(l.flown, Flown::Approximated(Approx::Joined)) => {
            let n = legs.get(i + 1)?;
            Some(n.along_end_nm - dist(fp, n.end) / NM)
        }
        _ => Some(l.along_end_nm),
    }
}

impl ApproachPlan {
// (for the coach, the briefing, the picker and the profile strip: steps 3-5)
#[allow(dead_code)]
    /// The legs of one segment, by index.
    pub fn segment(&self, s: Segment) -> std::ops::Range<usize> {
        let a = self.legs.iter().position(|l| l.segment == s).unwrap_or(0);
        let b = self.legs.iter().rposition(|l| l.segment == s).map(|i| i + 1).unwrap_or(0);
        a..b.max(a)
    }

// (for the coach, the briefing, the picker and the profile strip: steps 3-5)
#[allow(dead_code)]
    /// Whether the data has a missed approach.
    pub fn has_missed(&self) -> bool {
        self.missed_start.is_some()
    }

// (for the coach, the briefing, the picker and the profile strip: steps 3-5)
#[allow(dead_code)]
    /// The missed approach hold, if there is one.
    pub fn missed_hold(&self) -> Option<&Hold> {
        self.legs.iter().filter(|l| l.segment == Segment::Hold).find_map(|l| match &l.shape {
            Shape::Hold(h) => Some(h),
            _ => None,
        })
    }

// (for the coach, the briefing, the picker and the profile strip: steps 3-5)
#[allow(dead_code)]
    /// Distance to the threshold from a point along the procedure, nm.
    pub fn to_threshold(&self, along_nm: f64) -> Option<f64> {
        Some(self.final_app.threshold_along_nm? - along_nm)
    }

// (for the coach, the briefing, the picker and the profile strip: steps 3-5)
#[allow(dead_code)]
    /// Each named fix of the approach (not the missed) with its distance to the threshold
    /// along the procedure, nm; a fix flown more than once (a hold or procedure turn at
    /// it) is given where it is last crossed.
    pub fn fixes_to_threshold(&self) -> Vec<(String, f64)> {
        let Some(t) = self.final_app.threshold_along_nm else { return Vec::new() };
        let mut out: Vec<(String, f64)> = Vec::new();
        for (i, l) in self.legs.iter().enumerate().filter(|(_, l)| !matches!(l.segment, Segment::Missed | Segment::Hold)) {
            let (Some(f), Some(a)) = (l.fix.clone(), fix_along(&self.legs, i)) else { continue };
            out.retain(|(g, _)| *g != f);
            out.push((f, t - a));
        }
        out
    }

// (for the coach, the briefing, the picker and the profile strip: steps 3-5)
#[allow(dead_code)]
    /// Where along the procedure a leg's fix is crossed.
    pub fn fix_along_nm(&self, leg: usize) -> Option<f64> {
        fix_along(&self.legs, leg)
    }

    /// The published altitude window at a distance along the procedure.
    pub fn window(&self, along_nm: f64) -> Window {
        let missed_at = self.missed_start.map(|m| self.legs[m].along_start_nm).unwrap_or(f64::INFINITY);
        let missed = along_nm > missed_at + 1e-6;
        let mut w = Window { missed, ..Window::default() };
        let ahead = self.legs.iter().enumerate().filter(|(_, l)| l.along_end_nm >= along_nm - 1e-6).filter(|(_, l)| missed == matches!(l.segment, Segment::Missed | Segment::Hold));
        if let Some((i, l, a)) = ahead.filter_map(|(i, l)| Some((i, l, l.alt?))).next() {
            w.next = Some(NextConstraint { leg: i, fix: l.fix.clone().unwrap_or_default(), along_nm: l.along_end_nm, dist_nm: l.along_end_nm - along_nm, rule: a.rule });
            if !missed {
                // the altitude at a fix is the lowest for the way to it (its segment altitude).
                w.floor_ft = a.rule.floor();
                w.ceiling_ft = a.rule.ceiling();
            }
        }
        if !missed {
            let faf_along = self.final_app.faf.map(|i| self.legs[i].along_end_nm);
            let map_along = self.final_app.map.map(|i| self.legs[i].along_end_nm);
            // inside the final with no published altitude left: down to the pilot's minimums.
            if let (Some(f), Some(m)) = (faf_along, map_along) {
                let last_alt = self.legs.iter().filter(|l| l.alt.is_some() && l.along_end_nm <= m + 1e-6 && !matches!(l.segment, Segment::Missed | Segment::Hold)).map(|l| l.along_end_nm).fold(f, f64::max);
                if along_nm > last_alt + 1e-6 && along_nm <= m + 1e-6 {
                    w.needs_minimums = true;
                    w.floor_ft = None;
                    w.ceiling_ft = None;
                }
            }
            if let (Some(g), Some(f)) = (self.final_app.glidepath, faf_along) {
                let end = self.final_app.threshold_along_nm.unwrap_or(g.anchor_along_nm);
                if along_nm >= f - 1e-6 && along_nm <= end + 1e-6 {
                    w.path_ft = Some(g.alt_at(along_nm));
                    w.path_kind = Some(g.kind);
                }
            }
        }
        w
    }

// (for the coach, the briefing, the picker and the profile strip: steps 3-5)
#[allow(dead_code)]
    /// Where a position lies on the drawn procedure, looking from a leg onwards
    /// (pass the last known leg so a hold or a crossing leg is not mistaken for another).
    pub fn locate(&self, pos: (f64, f64), from_leg: usize) -> Option<Located> {
        let local = Local::new(pos);
        let p = DVec2::ZERO;
        let mut best: Option<(f64, Located)> = None;
        for (i, l) in self.legs.iter().enumerate().skip(from_leg) {
            if matches!(l.shape, Shape::Hold(_)) && l.pt != "HF" {
                continue;
            }
            let mut along = l.along_start_nm;
            let pts: Vec<DVec2> = l.path.iter().map(|q| local.xy(*q)).collect();
            let total: f64 = pts.windows(2).map(|w| (w[1] - w[0]).length()).sum();
            let scale = if total > 1e-9 { l.length_nm / total } else { 0.0 };
            for w in pts.windows(2) {
                let d = w[1] - w[0];
                let len = d.length();
                if len < 1e-9 {
                    continue;
                }
                let t = ((p - w[0]).dot(d) / (len * len)).clamp(0.0, 1.0);
                let q = w[0] + d * t;
                let off = (p - q).length();
                let cross = (p - w[0]).perp_dot(d) / len;
                if best.as_ref().is_none_or(|b| off < b.0 - 1e-9) {
                    best = Some((off, Located { leg: i, along_nm: along + t * len * scale, cross_nm: cross }));
                }
                along += len * scale;
            }
        }
        best.map(|b| b.1)
    }

    /// The game's synthesised ILS (nav.rs) on the runway end this approach lands on, if it has one.
    pub fn game_ils(&self) -> Option<crate::nav::Station> {
        let rw = self.final_app.runway.as_ref()?;
        let want = crate::airports::norm_ident(&rw.ident);
        crate::nav::near(rw.threshold.0, rw.threshold.1, 8000.0, crate::nav::Kind::Ils)
            .into_iter()
            .map(|s| s.0)
            .find(|s| s.name == self.airport && crate::airports::norm_ident(&s.ident) == want)
    }

    // (the plate's briefing, for the coach: step 3)
    #[allow(dead_code)]
    /// The briefing, in the order a pilot briefs the plate.
    pub fn briefing(&self) -> Briefing {
        briefing(self)
    }
}

// ---------------------------------------------------------------- briefing

/// The navaid the final is flown on, with its frequency where the game knows it.
#[derive(Clone, Debug, PartialEq)]
pub struct BriefNavaid {
    pub ident: String,
    pub kind: NavaidKind,
    /// MHz for a localizer or VOR, kHz for an NDB.
    pub freq: Option<f64>,
    /// Whether the game's radios can tune it (nav.rs has a station of that ident nearby).
    pub in_game: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NavaidKind {
    Localizer,
    Vor,
    Ndb,
    Gps,
}

/// One fix in the plan view, with what the plate prints at it.
#[derive(Clone, Debug, PartialEq)]
pub struct BriefFix {
    pub leg: usize,
    /// The path terminator: a PI here is the procedure turn, an HF the hold in lieu of one.
    pub pt: String,
    pub fix: String,
    pub roles: Vec<Role>,
    pub alt: Option<AltConstraint>,
    pub speed: Option<SpeedLimit>,
    /// The course and distance of the leg to it.
    pub course_mag: Option<f64>,
    pub course_true: Option<f64>,
    pub dist_nm: f64,
    pub to_threshold_nm: Option<f64>,
}

/// How to steer one step of the missed approach.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Steer {
    Course { true_deg: f64, mag: Option<f64> },
    Heading { true_deg: f64, mag: Option<f64> },
    Direct,
}

/// The missed approach, one instruction at a time, as data.
#[derive(Clone, Debug, PartialEq)]
pub enum MissedStep {
    /// Climb on a course or heading to an altitude.
    Climb { steer: Steer, alt: Option<AltConstraint> },
    /// Turn (or go) direct to a fix.
    Direct { fix: String, turn: Option<Turn>, alt: Option<AltConstraint> },
    /// Fly a course to a fix (on a radial of `navaid` when it is a VOR).
    ToFix { fix: String, steer: Steer, navaid: Option<String>, turn: Option<Turn>, alt: Option<AltConstraint> },
    /// Fly a heading or course until meeting the next step's course.
    Intercept { steer: Steer, turn: Option<Turn> },
    /// Until a DME distance or a radial of a navaid.
    UntilDme { steer: Steer, navaid: Option<String>, dme_nm: f64, alt: Option<AltConstraint> },
    UntilRadial { steer: Steer, navaid: Option<String>, radial_true: f64, alt: Option<AltConstraint> },
    /// Along an arc to a fix.
    Arc { fix: String, turn: Turn, alt: Option<AltConstraint> },
    Hold { hold: Hold, alt: Option<AltConstraint> },
    /// On a heading until vectored.
    Vectors { steer: Steer },
    /// A leg this module does not turn into an instruction.
    Other { pt: String, fix: Option<String> },
}

/// What the briefing needs from the pilot because the data does not have it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PilotEntry {
    /// The decision altitude (precision and APV minimums).
    DecisionAltitude,
    /// The minimum descent altitude (non-precision and circling minimums).
    MinimumDescentAltitude,
    /// The required visibility.
    Visibility,
}

/// The plate, briefed top to bottom, as data. Prose is for the coach to make.
#[derive(Clone, Debug, PartialEq)]
pub struct Briefing {
    pub title: String,
    pub airport: String,
    pub airport_name: String,
    pub runway: Option<String>,
    pub kind: ApproachType,
    pub vertical: VerticalGuidance,
    pub generated: bool,
    pub navaid: Option<BriefNavaid>,
    /// The WAAS channel and reference path, for an RNAV with LPV or LP.
    pub waas: Option<(String, String)>,
    /// The airport's approach, tower and ATIS frequencies the game knows (MHz).
    pub frequencies: Vec<(crate::atc::Kind, f32)>,
    pub final_course_mag: Option<f64>,
    pub final_course_true: Option<f64>,
    /// From the chosen initial fix to the final approach fix (or the map when none).
    pub plan_view: Vec<BriefFix>,
    pub faf: Option<BriefFix>,
    pub glidepath: Option<Glidepath>,
    pub runway_info: Option<RunwayInfo>,
    pub missed: Vec<MissedStep>,
    /// Always asked of the pilot: minimums are not in the CIFP.
    pub pilot_entries: Vec<PilotEntry>,
    /// The data's cycle and effective dates; none for generated procedures.
    pub cycle: Option<navdata::Cycle>,
}

fn briefing(p: &ApproachPlan) -> Briefing {
    let adb = crate::airports::Db::get();
    let apt_i = adb.find(&p.airport);
    let airport_name = apt_i.map(|i| adb.apts[i as usize].name.clone()).unwrap_or_default();
    let to_thr = |i: usize| p.to_threshold(fix_along(&p.legs, i)?);
    let brief_fix = |i: usize| {
        let l = &p.legs[i];
        BriefFix {
            leg: i,
            pt: l.pt.clone(),
            fix: l.fix.clone().unwrap_or_default(),
            roles: l.roles.clone(),
            alt: l.alt,
            speed: l.speed,
            course_mag: l.course_mag,
            course_true: l.course_true,
            dist_nm: l.length_nm,
            to_threshold_nm: to_thr(i),
        }
    };
    let end = p.final_app.faf.or(p.final_app.map).unwrap_or(0);
    let plan_view: Vec<BriefFix> = (0..=end.min(p.legs.len().saturating_sub(1))).filter(|i| p.legs[*i].fix.is_some()).map(brief_fix).collect();

    let navaid = p.final_app.navaid.as_ref().map(|n| {
        if let Some(l) = &p.final_app.localizer {
            return BriefNavaid { ident: l.ident.clone(), kind: NavaidKind::Localizer, freq: Some(l.mhz), in_game: p.game_ils().is_some() };
        }
        let at = p.final_app.runway.as_ref().map(|r| r.threshold).or_else(|| p.legs.first().map(|l| l.end)).unwrap_or_default();
        let st = [crate::nav::Kind::Vor, crate::nav::Kind::Ndb].into_iter().flat_map(|k| crate::nav::near(at.0, at.1, 60.0 * NM, k)).find(|s| s.0.ident == *n);
        let kind = match st.as_ref().map(|s| s.0.kind) {
            Some(crate::nav::Kind::Ndb) => NavaidKind::Ndb,
            _ => NavaidKind::Vor,
        };
        let freq = st.as_ref().map(|s| if s.0.kind == crate::nav::Kind::Ndb { s.0.freq_khz as f64 } else { s.0.freq_khz as f64 / 1000.0 });
        BriefNavaid { ident: n.clone(), kind, freq, in_game: st.is_some() }
    });
    let navaid = navaid.or_else(|| matches!(p.kind, ApproachType::RnavGps | ApproachType::RnavRnp | ApproachType::Gps).then(|| BriefNavaid { ident: "GPS".into(), kind: NavaidKind::Gps, freq: None, in_game: true }));

    let frequencies = apt_i
        .map(|i| crate::atc::stations(i).into_iter().filter(|f| matches!(f.kind, crate::atc::Kind::Atis | crate::atc::Kind::App | crate::atc::Kind::Twr | crate::atc::Kind::Ctaf)).map(|f| (f.kind, f.mhz)).collect())
        .unwrap_or_default();

    let missed = p.missed_start.map(|m| p.legs[m..].iter().map(missed_step).collect()).unwrap_or_default();
    let mut pilot_entries = match p.vertical {
        VerticalGuidance::None => vec![PilotEntry::MinimumDescentAltitude],
        _ => vec![PilotEntry::DecisionAltitude, PilotEntry::MinimumDescentAltitude],
    };
    pilot_entries.push(PilotEntry::Visibility);
    Briefing {
        title: p.title.clone(),
        airport: p.airport.clone(),
        airport_name,
        runway: p.runway.clone(),
        kind: p.kind,
        vertical: p.vertical,
        generated: p.generated,
        navaid,
        waas: p.waas.clone(),
        frequencies,
        final_course_mag: p.final_app.course_mag,
        final_course_true: p.final_app.course_true,
        plan_view,
        faf: p.final_app.faf.map(brief_fix),
        glidepath: p.final_app.glidepath,
        runway_info: p.final_app.runway.clone(),
        missed,
        pilot_entries,
        cycle: p.cycle.clone(),
    }
}

fn missed_step(l: &PlanLeg) -> MissedStep {
    let steer = || match (l.course_true, l.heading) {
        (Some(c), true) => Steer::Heading { true_deg: c, mag: l.course_mag },
        (Some(c), false) => Steer::Course { true_deg: c, mag: l.course_mag },
        (None, _) => Steer::Direct,
    };
    let fix = || l.fix.clone().unwrap_or_default();
    match (l.pt.as_str(), &l.shape) {
        ("CA" | "FA" | "VA", _) => MissedStep::Climb { steer: steer(), alt: l.alt },
        ("DF", _) => MissedStep::Direct { fix: fix(), turn: l.turn, alt: l.alt },
        ("CF" | "TF" | "IF", _) => MissedStep::ToFix { fix: fix(), steer: steer(), navaid: l.navaid.clone(), turn: l.turn, alt: l.alt },
        ("CI" | "VI", _) => MissedStep::Intercept { steer: steer(), turn: l.turn },
        ("CD" | "VD" | "FD", _) => MissedStep::UntilDme { steer: steer(), navaid: l.navaid.clone(), dme_nm: l.coded_nm.unwrap_or(0.0), alt: l.alt },
        ("CR" | "VR", _) => MissedStep::UntilRadial { steer: steer(), navaid: l.navaid.clone(), radial_true: l.course_true.unwrap_or(0.0), alt: l.alt },
        ("RF" | "AF", Shape::Arc { turn, .. }) => MissedStep::Arc { fix: fix(), turn: *turn, alt: l.alt },
        (_, Shape::Hold(h)) => MissedStep::Hold { hold: h.clone(), alt: l.alt },
        ("FM" | "VM", _) => MissedStep::Vectors { steer: steer() },
        _ => MissedStep::Other { pt: l.pt.clone(), fix: l.fix.clone() },
    }
}

// ---------------------------------------------------------------- the picker

/// One approach as the picker lists it.
#[derive(Clone, Debug, PartialEq)]
pub struct Summary {
    pub name: String,
    pub title: String,
    pub kind: ApproachType,
    pub variant: Option<char>,
    pub runway: Option<String>,
    pub generated: bool,
    pub has_missed: bool,
    /// The missed approach ends in a hold.
    pub has_hold: bool,
    pub vertical: VerticalGuidance,
    /// Its transitions (from the initial approach fixes).
    pub transitions: Vec<String>,
}

/// The approaches to one runway; `runway` is none for circling approaches.
#[derive(Clone, Debug, PartialEq)]
pub struct RunwayGroup {
    pub runway: Option<String>,
    pub approaches: Vec<Summary>,
}

// (for the coach, the briefing, the picker and the profile strip: steps 3-5)
#[allow(dead_code)]
/// An airport's approaches grouped by runway: published ones, or the game's generated
/// ones where the FAA data has none.
pub fn list(apt: &str) -> Vec<RunwayGroup> {
    let db = navdata::Db::get();
    let mut groups: Vec<RunwayGroup> = Vec::new();
    for name in db.names(apt, 'F') {
        let generated = navdata::is_generated(&name);
        let info = db.approach(apt, &name);
        let kind = if generated { ApproachType::Generated } else { info.and_then(|a| ApproachType::from_route_type(a.rtype)).unwrap_or(ApproachType::RnavGps) };
        let (rwy, variant, circling) = if generated { (Some(navdata::approach_runway(&name)), None, false) } else { parse_ident(&name) };
        // a helicopter course (three digits) is not a runway.
        let rwy = rwy.filter(|r| r.len() < 3 || !r.chars().all(|c| c.is_ascii_digit()));
        let service = info.map(|a| a.service.clone()).unwrap_or_default();
        let missed_legs: &[RawLeg] = info.map(|a| &a.missed[..]).unwrap_or(&[]);
        let s = Summary {
            title: title_of(kind, rwy.as_deref(), variant, circling),
            kind,
            variant,
            runway: rwy.clone(),
            generated,
            has_missed: generated || !missed_legs.is_empty(),
            has_hold: generated || missed_legs.iter().any(|l| matches!(l.pt.as_str(), "HM" | "HA" | "HF")),
            vertical: if generated { VerticalGuidance::None } else { vertical_of(kind, &service) },
            transitions: db.other_trans(apt, 'F', &name),
            name,
        };
        match groups.iter_mut().find(|g| g.runway == rwy) {
            Some(g) => g.approaches.push(s),
            None => groups.push(RunwayGroup { runway: rwy, approaches: vec![s] }),
        }
    }
    groups.sort_by(|a, b| match (&a.runway, &b.runway) {
        (Some(x), Some(y)) => crate::airports::norm_ident(x).cmp(&crate::airports::norm_ident(y)),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        _ => std::cmp::Ordering::Equal,
    });
    groups
}

#[cfg(test)]
mod tests {
    use super::*;

    fn leg<'a>(p: &'a ApproachPlan, fix: &str, seg: Segment) -> &'a PlanLeg {
        p.legs.iter().find(|l| l.fix.as_deref() == Some(fix) && l.segment == seg).unwrap_or_else(|| panic!("{fix} in {seg:?}"))
    }

    fn near(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol
    }

    fn mag(l: &PlanLeg) -> f64 {
        l.course_mag.unwrap().round()
    }

    /// ILS OR LOC RWY 28R at KSFO, Amdt 15B, d-TPP 2612 (00375IL28R.PDF).
    #[test]
    fn ksfo_ils_28r() {
        let p = build("KSFO", "I28R", Some("ARCHI")).unwrap();
        assert_eq!(p.title, "ILS RWY 28R");
        assert_eq!((p.kind, p.vertical, p.runway.as_deref(), p.var), (ApproachType::Ils, VerticalGuidance::Glideslope, Some("28R"), Some(14.0)));
        let fixes: Vec<&str> = p.legs.iter().filter_map(|l| l.fix.as_deref()).collect();
        assert_eq!(fixes, ["ARCHI", "ZILED", "GIRRR", "DUMBA", "CEPIN", "AXMUL", "RW28R", "VIKYU", "VIKYU"]);
        // the plate: archi 7000 (mandatory), ziled 6000, girrr 5000, dumba 4000, cepin 3000, axmul 1800 (gs intercept).
        assert_eq!(leg(&p, "ARCHI", Segment::Initial).alt.unwrap().rule, AltRule::At(7000.0));
        for (f, a) in [("ZILED", 6000.0), ("GIRRR", 5000.0), ("DUMBA", 4000.0)] {
            assert_eq!(leg(&p, f, Segment::Initial).alt.unwrap().rule, AltRule::AtOrAbove(a), "{f}");
        }
        let cepin = leg(&p, "CEPIN", Segment::Intermediate);
        assert_eq!(cepin.roles, [Role::If, Role::Facf]);
        assert_eq!((cepin.alt.unwrap().rule, cepin.alt.unwrap().gs_intercept_ft), (AltRule::AtOrAbove(3000.0), Some(1800.0)));
        let axmul = leg(&p, "AXMUL", Segment::Intermediate);
        assert_eq!(axmul.roles, [Role::Faf]);
        assert_eq!(axmul.alt.unwrap().rule.target(), 1800.0);
        assert_eq!(mag(leg(&p, "GIRRR", Segment::Initial)), 260.0);
        // 4.6 nm cepin to axmul and 5.4 nm axmul to the threshold, as charted.
        assert!(near(axmul.length_nm, 4.6, 0.1), "{}", axmul.length_nm);
        let to: std::collections::HashMap<String, f64> = p.fixes_to_threshold().into_iter().collect();
        assert!(near(to["AXMUL"], 5.4, 0.05), "{}", to["AXMUL"]);
        assert!(near(to["CEPIN"], 10.0, 0.1));

        let f = &p.final_app;
        assert_eq!(f.faf.map(|i| p.legs[i].fix.as_deref()), Some(Some("AXMUL")));
        assert_eq!(f.map.map(|i| p.legs[i].fix.as_deref()), Some(Some("RW28R")));
        assert_eq!(f.course_mag.map(f64::round), Some(284.0));
        let loc = f.localizer.as_ref().unwrap();
        assert_eq!((loc.ident.as_str(), loc.mhz), ("I-GWQ", 111.7));
        let gp = f.glidepath.unwrap();
        assert_eq!((gp.angle_deg, gp.kind, gp.tch_ft, gp.tch_source), (3.0, PathKind::Electronic, Some(55.0), Some(TchSource::Glideslope)));
        // the glide slope crosses axmul at its 1800 ft intercept altitude, give or take the chart's rounding.
        assert!(near(gp.alt_at(axmul.along_end_nm), 1800.0, 30.0));
        let rw = f.runway.as_ref().unwrap();
        assert_eq!((rw.ident.as_str(), rw.elev_ft), ("28R", 13.0));
        assert!(rw.game_offset_m.unwrap() < 150.0);
        // (the game's centreline runs on to its 10L end, the runway's true course)
        let far = rw.game_far.unwrap();
        assert!(near(course(rw.game_threshold.unwrap(), far), 298.0, 1.0));

        // missed: climb to 3000 on sfo r-281 to vikyu and hold, right turns, 281 inbound.
        let m = &p.legs[p.missed_start.unwrap()];
        assert_eq!((m.pt.as_str(), m.fix.as_deref(), mag(m), m.navaid.as_deref()), ("CF", Some("VIKYU"), 281.0, Some("SFO")));
        // (on the sfo vor's radial: true by its 17e declination, through the vor and vikyu)
        let sfo = crate::nav::near(37.62, -122.37, 5000.0, crate::nav::Kind::Vor).into_iter().find(|s| s.0.ident == "SFO").map(|s| (s.0.lat, s.0.lon));
        if let Some(sfo) = sfo {
            assert!(near(m.course_true.unwrap(), course(sfo, m.fix_pos.unwrap()), 0.5), "{:?}", m.course_true);
        }
        assert_eq!(m.alt.unwrap().rule, AltRule::AtOrAbove(3000.0));
        let h = p.missed_hold().unwrap();
        assert_eq!((h.fix.as_str(), h.turn, h.leg, h.kind), ("VIKYU", Turn::Right, HoldLeg::Minutes(1.0), HoldKind::UntilCleared));
        assert_eq!(h.inbound_mag.map(f64::round), Some(281.0));

        let b = p.briefing();
        assert_eq!(b.navaid.as_ref().map(|n| (n.ident.as_str(), n.freq)), Some(("I-GWQ", Some(111.7))));
        assert_eq!(b.plan_view.first().map(|f| f.fix.as_str()), Some("ARCHI"));
        assert_eq!(b.faf.as_ref().map(|f| f.fix.as_str()), Some("AXMUL"));
        assert!(matches!(&b.missed[..], [MissedStep::ToFix { .. }, MissedStep::Hold { .. }]));
        assert!(b.pilot_entries.contains(&PilotEntry::DecisionAltitude));
        assert_eq!(b.cycle.as_ref().map(|c| c.ident.as_str()), Some("2612"));
        assert!(p.has_missed());
        assert_eq!(p.segment(Segment::Initial), 0..4);
        assert_eq!(p.segment(Segment::Final), 6..7);
        assert_eq!(p.segment(Segment::Hold), 8..9);
    }

    /// RNAV (GPS) Y RWY 28L at KMRY (00271RY28L.PDF): a hold in lieu of a procedure turn
    /// at HIXAR, step-down fixes, LP and LNAV minimums, an advisory 3.60 degree path.
    #[test]
    fn kmry_rnav_y_28l() {
        let p = build("KMRY", "R28LY", Some("SNS")).unwrap();
        assert_eq!(p.title, "RNAV (GPS) Y RWY 28L");
        assert_eq!(p.vertical, VerticalGuidance::None);
        assert_eq!(p.service, ["LP", "LNAV"]);
        assert_eq!(p.waas, Some(("61237".into(), "W28A".into())));
        let hilpt = p.legs.iter().find(|l| l.pt == "HF").unwrap();
        let Shape::Hold(h) = &hilpt.shape else { panic!() };
        assert_eq!((h.fix.as_str(), h.turn, h.leg, h.kind), ("HIXAR", Turn::Left, HoldLeg::Nm(5.0), HoldKind::InLieuOfProcedureTurn));
        assert_eq!(h.inbound_mag.map(f64::round), Some(235.0));
        assert_eq!(hilpt.alt.unwrap().rule, AltRule::AtOrAbove(5100.0));
        assert_eq!(leg(&p, "IGEYO", Segment::Intermediate).alt.unwrap().rule.target(), 4100.0);
        for (f, a, path) in [("HUGON", 3200.0, 3201.0), ("INICU", 1740.0, 1746.0)] {
            let l = leg(&p, f, Segment::Final);
            assert_eq!((l.roles.as_slice(), l.alt.unwrap().rule, l.path_alt_ft), ([Role::StepDown].as_slice(), AltRule::AtOrAbove(a), Some(path)), "{f}");
        }
        let gp = p.final_app.glidepath.unwrap();
        assert_eq!((gp.angle_deg, gp.kind, gp.tch_ft), (3.6, PathKind::Advisory, Some(47.0)));
        assert_eq!(p.final_app.map.map(|i| p.legs[i].fix.as_deref()), Some(Some("UTUYA")));
        // the window: past inicu, nothing published but the pilot's mda.
        let inicu = leg(&p, "INICU", Segment::Final).along_end_nm;
        let w = p.window(inicu + 1.0);
        assert!(w.needs_minimums && w.floor_ft.is_none());
        assert_eq!(w.path_kind, Some(PathKind::Advisory));
        let w = p.window(inicu - 1.0);
        assert_eq!((w.floor_ft, w.next.as_ref().map(|n| n.fix.as_str())), (Some(1740.0), Some("INICU")));
        assert_eq!(p.briefing().pilot_entries, [PilotEntry::MinimumDescentAltitude, PilotEntry::Visibility]);
        // missed: climbing right turn to 6000 direct sns and hold, 084 inbound, left turns, 5 nm legs.
        // the cifp's first climb to 657 (the airport plus 400 ft) is not on the plate.
        let m = &p.legs[p.missed_start.unwrap()];
        assert_eq!(m.pt, "CA");
        assert!(!m.alt.unwrap().charted);
        let df = &p.legs[p.missed_start.unwrap() + 1];
        assert_eq!((df.pt.as_str(), df.fix.as_deref(), df.turn, df.alt.unwrap().rule), ("DF", Some("SNS"), Some(Turn::Right), AltRule::AtOrAbove(6000.0)));
        let h = p.missed_hold().unwrap();
        assert_eq!((h.fix.as_str(), h.turn, h.leg, h.inbound_mag.map(f64::round)), ("SNS", Turn::Left, HoldLeg::Nm(5.0), Some(84.0)));
    }

    /// VOR RWY 19R at KCCR (05320V19R.PDF): a procedure turn, a VOR on the field as the
    /// final approach fix, a missed approach to a hold.
    #[test]
    fn kccr_vor_19r() {
        let p = build("KCCR", "S19R", Some("COLLI")).unwrap();
        assert_eq!((p.kind, p.title.as_str()), (ApproachType::Vor, "VOR RWY 19R"));
        let pt = p.legs.iter().find(|l| l.pt == "PI").unwrap();
        assert_eq!((pt.fix.as_deref(), mag(pt), pt.turn, pt.coded_nm, pt.alt.unwrap().rule), (Some("CCR"), 56.0, Some(Turn::Left), Some(10.0), AltRule::AtOrAbove(2600.0)));
        assert_eq!(pt.flown, Flown::Approximated(Approx::ProcedureTurnShape));
        let pi = p.legs.iter().position(|l| l.pt == "PI").unwrap();
        assert!(near(p.fix_along_nm(pi).unwrap(), pt.along_start_nm, 0.01));
        // the turn comes back onto the inbound course (011 radial, 191 inbound) outside
        // FAWNE, 8.5 nm out, and inside the 10 nm limit: FAWNE is flown, then HUKVI.
        let fawne = &p.legs[pi + 1];
        assert_eq!((fawne.fix.as_deref(), &fawne.flown), (Some("FAWNE"), &Flown::AsCoded));
        assert!(dist(pt.end, pt.fix_pos.unwrap()) / NM > dist(fawne.end, pt.fix_pos.unwrap()) / NM && dist(pt.end, pt.fix_pos.unwrap()) / NM < 10.0);
        let back = &p.legs[pi + 2];
        assert_eq!((back.fix.as_deref(), mag(back)), (Some("HUKVI"), 191.0));
        // colli to ccr, a track to the vor: the plate's 352, by ccr's declination (17e), not 356 by the airport's (13e).
        let to_ccr = p.legs.iter().find(|l| l.pt == "TF" && l.fix.as_deref() == Some("CCR")).unwrap();
        assert_eq!(mag(to_ccr), 352.0);
        assert_eq!(leg(&p, "HUKVI", Segment::Intermediate).alt.unwrap().rule.target(), 1500.0);
        let faf = &p.legs[p.final_app.faf.unwrap()];
        assert_eq!((faf.fix.as_deref(), faf.alt.unwrap().rule.target()), (Some("CCR"), 1100.0));
        assert_eq!(p.final_app.course_mag.map(f64::round), Some(172.0));
        // the plate's 3.10 degree descent angle, tch 40: an advisory angle, its tch from the runway fix.
        let gp = p.final_app.glidepath.unwrap();
        assert_eq!((gp.angle_deg, gp.kind, gp.tch_source), (3.1, PathKind::Advisory, Some(TchSource::RunwayFix)));
        assert!(near(gp.tch_ft.unwrap(), 40.0, 0.5));
        let b = p.briefing();
        assert_eq!(b.navaid.as_ref().map(|n| (n.ident.as_str(), n.kind, n.freq)), Some(("CCR", NavaidKind::Vor, Some(117.0))));
        // the joined fawne still has its distance from the threshold.
        let to: std::collections::HashMap<String, f64> = p.fixes_to_threshold().into_iter().collect();
        assert!(to["FAWNE"] > to["HUKVI"] + 3.0);
        // missed: climbing right turn to 3000 direct ccr, then the 044 radial to rejoy and hold.
        let steps = &b.missed;
        assert!(matches!(&steps[0], MissedStep::Climb { alt: Some(AltConstraint { charted: false, .. }), .. }));
        assert!(matches!(&steps[1], MissedStep::Direct { fix, turn: Some(Turn::Right), .. } if fix == "CCR"));
        let MissedStep::ToFix { fix, steer: Steer::Course { mag: Some(m), .. }, navaid, .. } = &steps[2] else { panic!("{:?}", steps[2]) };
        assert_eq!((fix.as_str(), m.round(), navaid.as_deref()), ("REJOY", 44.0, Some("CCR")));
        let MissedStep::Hold { hold, alt } = &steps[3] else { panic!() };
        assert_eq!((hold.turn, hold.leg, hold.inbound_mag.map(f64::round), alt.unwrap().rule), (Turn::Right, HoldLeg::Minutes(1.0), Some(224.0), AltRule::AtOrAbove(3000.0)));
        // the radials are the ccr vor's, made true with its declination (17e, kccr's variation
        // is 13e): the coded courses run along the line through the vor and their fixes.
        let ccr = pt.fix_pos.unwrap();
        let rejoy = leg(&p, "REJOY", Segment::Missed);
        assert!(near(rejoy.course_true.unwrap(), course(ccr, rejoy.fix_pos.unwrap()), 0.3), "{:?}", rejoy.course_true);
        assert!(near(hold.inbound_true, course(rejoy.fix_pos.unwrap(), ccr), 0.3), "{}", hold.inbound_true);
        let hukvi = leg(&p, "HUKVI", Segment::Intermediate);
        assert!(near(hukvi.course_true.unwrap(), course(hukvi.fix_pos.unwrap(), ccr), 0.3));
        assert!(near(p.final_app.course_true.unwrap(), course(ccr, p.final_app.runway.as_ref().unwrap().threshold), 0.3));
        assert_eq!(mag(hukvi), 191.0);
    }

    #[test]
    fn generated_procedures() {
        let groups = list("EBBR");
        assert!(!groups.is_empty());
        assert!(groups.iter().flat_map(|g| &g.approaches).all(|s| s.generated && s.kind == ApproachType::Generated && s.has_hold));
        let p = build("EBBR", "G25L", None).unwrap();
        assert!(p.generated && p.var.is_none() && p.cycle.is_none() && p.waas.is_none());
        assert_eq!(p.title, "RNAV RWY 25L");
        assert!(p.legs.iter().all(|l| l.course_mag.is_none()));
        assert_eq!(p.final_app.course_mag, None);
        let gp = p.final_app.glidepath.unwrap();
        assert_eq!((gp.angle_deg, gp.kind, gp.tch_ft), (3.0, PathKind::Generated, Some(50.0)));
        let faf = &p.legs[p.final_app.faf.unwrap()];
        assert!(near(p.to_threshold(faf.along_end_nm).unwrap(), 5.0, 0.05));
        let b = p.briefing();
        assert!(b.generated && b.cycle.is_none());
        assert!(matches!(&b.missed[..], [MissedStep::Climb { .. }, MissedStep::Direct { .. }, MissedStep::Hold { .. }]));
        let h = p.missed_hold().unwrap();
        assert_eq!((h.fix.as_str(), h.turn, h.inbound_mag), ("IF25L", Turn::Right, None));
        assert!(near(h.inbound_true, p.final_app.course_true.unwrap(), 0.01));
        // a real airport keeps its real approaches only.
        assert!(list("KSFO").iter().flat_map(|g| &g.approaches).all(|s| !s.generated));
    }

    #[test]
    fn picker_lists_by_runway() {
        let groups = list("KSFO");
        let g = groups.iter().find(|g| g.runway.as_deref() == Some("28R")).unwrap();
        let ils = g.approaches.iter().find(|s| s.name == "I28R").unwrap();
        assert_eq!((ils.title.as_str(), ils.vertical, ils.has_missed, ils.has_hold), ("ILS RWY 28R", VerticalGuidance::Glideslope, true, true));
        assert!(ils.transitions.contains(&"ARCHI".to_string()));
        let z = g.approaches.iter().find(|s| s.name == "R28RZ").unwrap();
        assert_eq!((z.variant, z.vertical), (Some('Z'), VerticalGuidance::Lpv));
        // circling approaches come last, under no runway.
        let groups = list("0H1");
        let c = groups.last().unwrap();
        assert_eq!(c.runway, None);
        assert_eq!(c.approaches.iter().map(|s| s.title.as_str()).collect::<Vec<_>>(), ["RNAV (GPS)-A", "RNAV (GPS)-B"]);
    }

    #[test]
    fn idents() {
        assert_eq!(parse_ident("I28R"), (Some("28R".into()), None, false));
        assert_eq!(parse_ident("R28RZ"), (Some("28R".into()), Some('Z'), false));
        assert_eq!(parse_ident("R21-Y"), (Some("21".into()), Some('Y'), false));
        assert_eq!(parse_ident("R28LY"), (Some("28L".into()), Some('Y'), false));
        assert_eq!(parse_ident("VOR-A"), (None, Some('A'), true));
        assert_eq!(parse_ident("VDMB"), (None, Some('B'), true));
        assert_eq!(title_of(ApproachType::RnavGps, Some("28L"), Some('Y'), false), "RNAV (GPS) Y RWY 28L");
        assert_eq!(title_of(ApproachType::Vor, None, Some('A'), true), "VOR-A");
    }

    #[test]
    fn geometry() {
        // 25 degrees of bank at 210 kt is wider than a rate one turn.
        assert!(near(turn_radius_nm(210.0), 1.38, 0.02), "{}", turn_radius_nm(210.0));
        assert!(near(turn_radius_nm(90.0), 0.48, 0.01));
        let c = DVec2::ZERO;
        let (a, b) = (DVec2::new(0.0, 2.0), DVec2::new(2.0, 0.0));
        assert!(near(arc_len(c, 2.0, a, b, true), std::f64::consts::PI, 1e-9));
        assert!(near(arc_len(c, 2.0, a, b, false), 3.0 * std::f64::consts::PI, 1e-9));
        assert!(arc_pts(c, 2.0, a, b, true).iter().all(|p| near(p.length(), 2.0, 1e-9) && p.x >= -1e-9 && p.y >= -1e-9));
        assert_eq!(ray_circle(DVec2::new(-5.0, 0.0), dir(90.0), c, 1.0).map(|p| (p.x * 1e6).round() / 1e6), Some(-1.0));
        assert_eq!(ray_line(DVec2::ZERO, dir(0.0), DVec2::new(1.0, 3.0), dir(90.0)).map(|p| (p.y * 1e6).round() / 1e6), Some(3.0));
        assert_eq!(ray_line(DVec2::ZERO, dir(180.0), DVec2::new(1.0, 3.0), dir(90.0)), None);
        // a one minute hold at 210 kt: 3.5 nm legs, starting and ending at the fix, on the turn's
        // side, reaching a turn radius past the end of the outbound leg.
        let h = Hold { fix: "X".into(), pos: (37.0, -122.0), kind: HoldKind::UntilCleared, inbound_true: 0.0, inbound_mag: None, turn: Turn::Right, leg: HoldLeg::Minutes(1.0) };
        let r = h.racetrack(210.0);
        assert_eq!((r.first(), r.last()), (Some(&(37.0, -122.0)), Some(&(37.0, -122.0))));
        let south = r.iter().map(|p| p.0).fold(f64::MAX, f64::min);
        assert!(near((37.0 - south) * 60.0, 3.5 + turn_radius_nm(210.0), 0.05));
        assert!(r.iter().all(|p| p.1 >= -122.0 - 1e-9));

        // an rf leg is an arc about its centre: kpsp's rnav (rnp) z rwy 31 is one of the 111 finals with one.
        let mut checked = 0;
        // (in a fixed order, so the same approaches are checked every run)
        let mut apts: Vec<_> = navdata::Db::get().approaches.iter().collect();
        apts.sort_by(|a, b| a.0.cmp(b.0));
        for (apt, list) in apts {
            for a in list.iter().take(3) {
                let Ok(p) = build(apt, &a.name, None) else { continue };
                for l in &p.legs {
                    let Shape::Arc { centre, radius_nm, .. } = l.shape else { continue };
                    if l.flown != Flown::AsCoded {
                        continue;
                    }
                    // the coded radius against the fix: within the data's rounding (a tenth
                    // of a mile on the distance, plus the fix's own: KFXY VOR-A's HAYOR is
                    // 19.95 nm from MCW on its 20 nm arc).
                    assert!(near(dist(centre, l.end) / NM, radius_nm, 0.06), "{apt} {}", a.name);
                    assert!(near(dist(centre, l.start) / NM, radius_nm, 0.3), "{apt} {}", a.name);
                    assert!(l.length_nm > 0.0 && l.length_nm <= 2.0 * std::f64::consts::PI * radius_nm);
                    checked += 1;
                }
            }
            if checked > 20 {
                break;
            }
        }
        assert!(checked > 20);
    }

    #[test]
    fn locate_on_the_final() {
        let p = build("KSFO", "I28R", None).unwrap();
        let i = p.legs.iter().position(|l| l.fix.as_deref() == Some("AXMUL")).unwrap();
        let l = &p.legs[i];
        let mid = ((l.start.0 + l.end.0) / 2.0, (l.start.1 + l.end.1) / 2.0);
        let at = p.locate(mid, 0).unwrap();
        assert_eq!(at.leg, i);
        assert!(near(at.along_nm, (l.along_start_nm + l.along_end_nm) / 2.0, 0.05));
        assert!(at.cross_nm.abs() < 0.05);
        // a mile right of the course (north of a westbound final).
        let off = crate::flightplan::ahead(mid, l.course_true.unwrap() + 90.0, NM);
        assert!(near(p.locate(off, 0).unwrap().cross_nm, 1.0, 0.05));
    }

    /// Every approach in the data builds, and every leg it draws is either as coded or says why not.
    #[test]
    fn every_approach_builds() {
        let db = navdata::Db::get();
        let mut n = 0;
        let mut bad = Vec::new();
        for (apt, list) in &db.approaches {
            for a in list {
                let trans = db.other_trans(apt, 'F', &a.name);
                for t in std::iter::once(None).chain(trans.iter().map(|t| Some(t.as_str()))) {
                    let p = build(apt, &a.name, t).unwrap_or_else(|e| panic!("{apt} {} {t:?} {e:?}", a.name));
                    n += 1;
                    assert!(p.legs.iter().all(|l| l.length_nm.is_finite() && l.along_end_nm >= l.along_start_nm), "{apt} {}", a.name);
                    bad.extend(p.legs.iter().filter(|l| matches!(l.flown, Flown::NotAsPublished(_))).map(|l| format!("{apt} {} {t:?} {} {:?}", a.name, l.pt, l.flown)));
                }
            }
        }
        assert!(n > 20000, "{n}");
        assert!(bad.is_empty(), "{bad:?}");
    }
}
