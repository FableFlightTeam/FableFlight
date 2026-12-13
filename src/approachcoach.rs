//! The approach trainer's coach: the plate briefed in the order a pilot
//! briefs it, then the flight talked through, fix by fix, to the landing or
//! round the missed approach and into its hold.
//!
//! Everything said comes from the plan (approachplan.rs: the FAA's CIFP, or
//! the game's generated procedure, labelled as such), the aircraft's
//! schedule (approachfly.rs: its handbook, cited, or derived from the
//! simulator's model, labelled as such) and the pilot's minimums. Nothing is
//! made up: the minimums are not in the data, so the coach asks for them and
//! says so whenever it uses the trainer's default instead.
//!
//! The coach is pure: `Coach::step` takes the flight's progress, its events
//! and the aircraft's state and keeps a short queue of [`Callout`]s, each with
//! a priority and the moment it goes stale; one is shown (and said) at a
//! time, nothing piles up and nothing is said once it no longer applies. Its
//! log of what was shown when, and its chapters, are for the video narration;
//! [`deviations`] is for the hand-flown mode.
//!
//! Text is i18n keys (`coach.*`) with arguments ([`Msg`]): shown in the
//! interface language, spoken from the English with the numbers in words.
//!
//! Sources quoted in what is said:
//! - stabilized approach: Flight Safety Foundation ALAR Briefing Note 7.1,
//!   https://skybrary.aero/sites/default/files/bookshelf/864.pdf : stabilized
//!   by 1000 ft above the airport in instrument conditions, 500 ft in visual;
//!   on the correct flight path, only small changes of heading and pitch,
//!   VREF to VREF + 20 kt, landing configuration, sink no more than 1000
//!   ft/min, within one dot of the glide slope and localizer; an approach not
//!   stabilized at the gate, or unstabilized below it, calls for a go-around.
//! - below the DA or MDA only with the runway environment in sight: 14 CFR
//!   91.175(c). Approach categories: 14 CFR 97.3. Holding entries and speeds:
//!   FAA AIM 5-3-8.

use crate::approachfly::{self as fly, Entry, Event, Figure, GoAroundAt, Logged, Minimums, MinimumsKind, MinimumsSource, Phase, Progress, Schedule, ScheduleSource};
use crate::approachplan::{AltConstraint, AltRule, ApproachPlan, ApproachType, BriefFix, Briefing, Hold, HoldLeg, MissedStep, NavaidKind, PathKind, PilotEntry, Role, Segment, Shape, SpeedLimit, Steer, TchSource, Turn, VerticalGuidance};
use crate::approachhand::{DevCalls, Unstable, DEV_CLEAR};
use crate::i18n;
use std::fmt::Display;

// ---------------------------------------------------------------- messages

/// One argument of a message: a value and how it is written and said.
#[derive(Clone, Debug, PartialEq)]
pub enum Arg {
    /// As it is (a title, a name).
    Text(String),
    /// A fix, navaid or runway: said letter by letter or as a runway.
    Ident(String),
    /// Feet (an altitude or a height).
    Ft(f64),
    Kt(f64),
    Nm(f64),
    /// A course or heading, degrees, written 284° and said "two eight four".
    Course(f64),
    /// An angle with this many decimals.
    Deg(f64, u8),
    Mhz(f64),
    Khz(f64),
    Fpm(f64),
    Min(f64),
    Num(f64),
    /// Another message, inside this one.
    Msg(Box<Msg>),
    /// Messages one after the other, with commas.
    Clauses(Vec<Msg>),
    /// The same, as a sentence: its first letter capitalised.
    Sentence(Vec<Msg>),
}

/// Text to show and say: an i18n key and its named arguments.
#[derive(Clone, Debug, PartialEq)]
pub struct Msg {
    pub key: &'static str,
    pub args: Vec<(&'static str, Arg)>,
}

impl Msg {
    pub fn new(key: &'static str) -> Msg {
        Msg { key, args: Vec::new() }
    }

    pub fn arg(mut self, name: &'static str, a: Arg) -> Msg {
        self.args.push((name, a));
        self
    }

    fn with(self, name: &'static str, m: Msg) -> Msg {
        self.arg(name, Arg::Msg(Box::new(m)))
    }

    /// In the interface language.
    pub fn text(&self) -> String {
        fill(i18n::tr(self.key), self, false)
    }

    /// In English, as it is said: numbers in words, idents spelled.
    pub fn spoken(&self) -> String {
        let s = fill(&speakable(i18n::Lang::EN.text(self.key)), self, true);
        s.replace(['(', ')', '°'], "").replace(['—', ';', ':'], ",").replace(" ,", ",").replace("  ", " ")
    }

    /// Every key it and the messages inside it use.
    #[cfg(test)]
    pub fn keys(&self) -> Vec<&'static str> {
        let mut v = vec![self.key];
        for (_, a) in &self.args {
            match a {
                Arg::Msg(m) => v.extend(m.keys()),
                Arg::Clauses(ms) | Arg::Sentence(ms) => ms.iter().for_each(|m| v.extend(m.keys())),
                _ => {}
            }
        }
        v
    }
}

/// A template as it is said: its citations, a bracket with a number in it like (FSF ALAR 7.1),
/// left to the card; its own numbers in words and its units in full.
fn speakable(tpl: &str) -> String {
    let mut out = String::new();
    let cs: Vec<char> = tpl.chars().collect();
    let mut i = 0;
    while i < cs.len() {
        if cs[i] == '(' {
            let (mut depth, mut j) = (0, i);
            while j < cs.len() {
                depth += match cs[j] {
                    '(' => 1,
                    ')' => -1,
                    _ => 0,
                };
                if depth == 0 {
                    break;
                }
                j += 1;
            }
            if cs[i..j.min(cs.len())].iter().any(|c| c.is_ascii_digit()) {
                out.truncate(out.trim_end().len());
                i = j + 1;
                continue;
            }
        }
        out.push(cs[i]);
        i += 1;
    }
    out.split(' ')
        .map(|w| {
            let core = w.trim_end_matches(['.', ',', ':', ';']);
            let rest = &w[core.len()..];
            let said = match core {
                "ft" => "feet".to_string(),
                "kt" => "knots".to_string(),
                "NM" => "miles".to_string(),
                "m" => "metres".to_string(),
                "ft/min" => "feet per minute".to_string(),
                n if !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()) => words(n.parse().unwrap_or(0)),
                n if !n.is_empty() && n.chars().all(|c| c.is_ascii_digit() || c == '.') && n.parse::<f64>().is_ok() => {
                    let dec = n.split_once('.').map_or(0, |(_, d)| d.len());
                    decimal_words(n.parse().unwrap(), dec)
                }
                _ => return w.to_string(),
            };
            format!("{said}{rest}")
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn fill(tpl: &str, m: &Msg, spoken: bool) -> String {
    let vals: Vec<(&str, String)> = m.args.iter().map(|(n, a)| (*n, if spoken { a.spoken() } else { a.text() })).collect();
    let refs: Vec<(&str, &dyn Display)> = vals.iter().map(|(n, v)| (*n, v as &dyn Display)).collect();
    i18n::format_template(tpl, &refs)
}

fn cap(s: String) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => s,
    }
}

fn trim_num(x: f64, max_dec: usize) -> String {
    let s = format!("{x:.max_dec$}");
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        s
    }
}

impl Arg {
    pub fn text(&self) -> String {
        match self {
            Arg::Text(s) | Arg::Ident(s) => s.clone(),
            Arg::Ft(f) => format!("{:.0} ft", f.round()),
            Arg::Kt(k) => format!("{:.0} kt", k.round()),
            Arg::Nm(d) => format!("{d:.1} NM"),
            Arg::Course(c) => format!("{:03.0}°", course(*c)),
            Arg::Deg(d, n) => format!("{d:.*}°", *n as usize),
            Arg::Mhz(f) => format!("{} MHz", mhz(*f)),
            Arg::Khz(f) => format!("{f:.0} kHz"),
            Arg::Fpm(f) => format!("{:.0} ft/min", f.round()),
            Arg::Min(m) => format!("{} min", trim_num(*m, 1)),
            Arg::Num(n) => trim_num(*n, 1),
            Arg::Msg(m) => m.text(),
            Arg::Clauses(ms) => ms.iter().map(Msg::text).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", "),
            Arg::Sentence(ms) => cap(ms.iter().map(Msg::text).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ")),
        }
    }

    pub fn spoken(&self) -> String {
        match self {
            Arg::Text(s) | Arg::Ident(s) => say_idents(s),
            Arg::Ft(f) => format!("{} feet", words(f.round() as i64)),
            Arg::Kt(k) => format!("{} knots", words(k.round() as i64)),
            Arg::Nm(d) => format!("{} miles", decimal_words(*d, 1)),
            Arg::Course(c) => digit_words(&format!("{:03.0}", course(*c))),
            Arg::Deg(d, n) => format!("{} degrees", decimal_words(*d, *n as usize)),
            Arg::Mhz(f) => digit_words(&mhz(*f)),
            Arg::Khz(f) => digit_words(&format!("{f:.0}")),
            Arg::Fpm(f) => format!("{} feet per minute", words(f.round() as i64)),
            Arg::Min(m) if (*m - 1.0).abs() < 1e-6 => "one minute".into(),
            Arg::Min(m) => format!("{} minutes", decimal_words(*m, 1)),
            Arg::Num(n) => decimal_words(*n, 1),
            Arg::Msg(m) => m.spoken(),
            Arg::Clauses(ms) | Arg::Sentence(ms) => ms.iter().map(Msg::spoken).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", "),
        }
    }
}

/// 0 is 360.
fn course(c: f64) -> f64 {
    let c = c.round().rem_euclid(360.0);
    if c == 0.0 {
        360.0
    } else {
        c
    }
}

fn mhz(f: f64) -> String {
    let s = format!("{f:.3}");
    let t = s.trim_end_matches('0');
    if t.ends_with('.') {
        format!("{t}0")
    } else {
        t.to_string()
    }
}

// ---------------------------------------------------------------- said in words

const ONES: [&str; 20] = [
    "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen",
];
const TENS: [&str; 10] = ["", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];

fn under_100(n: u64) -> String {
    match n {
        0..=19 => ONES[n as usize].into(),
        _ if n % 10 == 0 => TENS[(n / 10) as usize].into(),
        _ => format!("{} {}", TENS[(n / 10) as usize], ONES[(n % 10) as usize]),
    }
}

fn under_1000(n: u64) -> String {
    match (n / 100, n % 100) {
        (0, r) => under_100(r),
        (h, 0) => format!("{} hundred", ONES[h as usize]),
        (h, r) => format!("{} hundred {}", ONES[h as usize], under_100(r)),
    }
}

/// A whole number in words: 3500 "three thousand five hundred".
pub fn words(n: i64) -> String {
    if n < 0 {
        return format!("minus {}", words(-n));
    }
    let n = n as u64;
    let (th, rest) = (n / 1000, n % 1000);
    match (th, rest) {
        (0, r) => under_1000(r),
        (t, 0) => format!("{} thousand", under_1000(t)),
        (t, r) => format!("{} thousand {}", under_1000(t), under_1000(r)),
    }
}

fn decimal_words(x: f64, dec: usize) -> String {
    let s = trim_num(x, dec.max(1));
    match s.split_once('.') {
        Some((a, b)) => format!("{} point {}", words(a.parse().unwrap_or(0)), digit_words(b)),
        None => words(s.parse().unwrap_or(0)),
    }
}

/// "109.55" as "one zero nine point five five".
fn digit_words(s: &str) -> String {
    s.chars()
        .filter_map(|c| match c {
            '.' => Some("point".to_string()),
            _ => c.to_digit(10).map(|d| ONES[d as usize].to_string()),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// A runway number with its letter: "28R" as "two eight right".
fn runway_words(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'L' => "left".to_string(),
            'R' => "right".to_string(),
            'C' => "center".to_string(),
            _ => c.to_digit(10).map(|d| ONES[d as usize].to_string()).unwrap_or_else(|| c.to_ascii_lowercase().to_string()),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Text with idents in it, as said: "ILS RWY 28R" as "I L S runway two eight right".
fn say_idents(s: &str) -> String {
    s.split_whitespace()
        .flat_map(|t| t.split(['-', '/']))
        .filter(|t| !t.is_empty())
        .map(|t| {
            let t = t.trim_matches(|c: char| !c.is_alphanumeric());
            if t == "RWY" {
                "runway".to_string()
            } else if let Some(r) = t.strip_prefix("RW").filter(|r| r.starts_with(|c: char| c.is_ascii_digit())) {
                format!("runway {}", runway_words(r))
            } else if t.chars().any(|c| c.is_ascii_digit()) {
                runway_words(t)
            } else if t.len() <= 4 && t.chars().all(|c| c.is_ascii_uppercase()) {
                t.chars().map(|c| c.to_ascii_lowercase().to_string()).collect::<Vec<_>>().join(" ")
            } else if t.chars().all(|c| c.is_ascii_uppercase()) {
                cap(t.to_lowercase())
            } else {
                t.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

// ---------------------------------------------------------------- pieces of text

fn ft(a: f64) -> Arg {
    Arg::Ft(a)
}

fn ident(s: &str) -> Arg {
    Arg::Ident(s.to_string())
}

fn dir(t: Turn) -> Msg {
    Msg::new(match t {
        Turn::Left => "coach.dir_left",
        Turn::Right => "coach.dir_right",
        Turn::Either => "coach.dir_either",
    })
}

/// "at or above 3000 ft".
fn alt_msg(r: AltRule) -> Msg {
    match r {
        AltRule::At(a) => Msg::new("coach.alt_at").arg("alt", ft(a)),
        AltRule::AtOrAbove(a) => Msg::new("coach.alt_above").arg("alt", ft(a)),
        AltRule::AtOrBelow(a) => Msg::new("coach.alt_below").arg("alt", ft(a)),
        AltRule::Between { above, below } => Msg::new("coach.alt_between").arg("lo", ft(above)).arg("hi", ft(below)),
    }
}

/// An altitude restriction, with a note when the plate does not print it.
fn constraint_msg(a: &AltConstraint) -> Msg {
    if a.charted {
        alt_msg(a.rule)
    } else {
        Msg::new("coach.alt_uncharted").with("alt", alt_msg(a.rule))
    }
}

/// The course shown: the charted magnetic one, or true for a generated procedure.
fn shown_course(mag: Option<f64>, tru: Option<f64>) -> Option<f64> {
    mag.or(tru)
}

fn flaps_msg(s: &Schedule, notch: u8) -> Msg {
    let deg = s.flap_deg.get(notch as usize).copied().unwrap_or(0.0);
    if notch == 0 || deg <= 0.0 {
        Msg::new("coach.flaps_up")
    } else {
        Msg::new("coach.flaps").arg("deg", Arg::Deg(deg, 0))
    }
}

fn role_text(r: Role) -> &'static str {
    match r {
        Role::Iaf => "coach.role_iaf",
        Role::IafHold => "coach.role_iaf",
        Role::If => "coach.role_if",
        Role::Facf => "coach.role_facf",
        Role::Faf => "coach.role_faf",
        Role::StepDown | Role::UnnamedStepDown => "coach.role_stepdown",
        Role::CourseChange => "coach.role_course_change",
        Role::Map => "coach.role_map",
        Role::FinalEndPoint => "coach.role_fep",
        Role::MissedHolding | Role::Holding => "coach.role_hold",
        Role::Runway => "coach.role_runway",
    }
}

/// " (IAF/IF)", or nothing.
fn roles_msg(roles: &[Role]) -> Msg {
    let mut keys: Vec<&'static str> = Vec::new();
    for r in roles {
        let k = role_text(*r);
        if !keys.contains(&k) {
            keys.push(k);
        }
    }
    if keys.is_empty() {
        return Msg::new("coach.empty");
    }
    Msg::new("coach.roles").arg("roles", Arg::Text(keys.iter().map(|k| i18n::tr(k)).collect::<Vec<_>>().join("/")))
}

/// A hold in words: "hold at VIKYU: inbound 298°, right turns, 1 min legs".
fn hold_msg(h: &Hold) -> Msg {
    let leg = match h.leg {
        HoldLeg::Minutes(m) => Arg::Min(m),
        HoldLeg::Nm(d) => Arg::Nm(d),
    };
    Msg::new("coach.hold")
        .arg("fix", ident(&h.fix))
        .arg("crs", Arg::Course(shown_course(h.inbound_mag, Some(h.inbound_true)).unwrap_or(h.inbound_true)))
        .with("dir", dir(h.turn))
        .arg("leg", leg)
}

fn entry_name(e: Entry) -> Msg {
    Msg::new(match e {
        Entry::Direct => "coach.entry_direct",
        Entry::Teardrop => "coach.entry_teardrop",
        Entry::Parallel => "coach.entry_parallel",
    })
}

fn other(t: Turn) -> Turn {
    match t {
        Turn::Left => Turn::Right,
        Turn::Right => Turn::Left,
        Turn::Either => Turn::Either,
    }
}

/// What a hold entry is flown like.
fn entry_how(e: Entry, h: &Hold) -> Msg {
    match e {
        Entry::Direct => Msg::new("coach.entry_direct_how").with("dir", dir(h.turn)),
        Entry::Teardrop => Msg::new("coach.entry_teardrop_how").with("dir", dir(h.turn)),
        Entry::Parallel => Msg::new("coach.entry_parallel_how").with("dir", dir(other(h.turn))),
    }
}

/// Bearing from one point to another, degrees true (equirectangular: short legs).
fn bearing(a: (f64, f64), b: (f64, f64)) -> f64 {
    let k = a.0.to_radians().cos();
    let (e, n) = ((b.1 - a.1) * k, b.0 - a.0);
    e.atan2(n).to_degrees().rem_euclid(360.0)
}

/// The track a leg ends on, degrees true.
fn end_track(plan: &ApproachPlan, i: usize) -> Option<f64> {
    let l = plan.legs.get(i)?;
    let p = &l.path;
    if p.len() >= 2 {
        let (a, b) = (p[p.len() - 2], p[p.len() - 1]);
        if a != b {
            return Some(bearing(a, b));
        }
    }
    l.course_true
}

/// The hold's leg index and the entry it is expected with, arriving on the leg before it.
fn predicted_entry(plan: &ApproachPlan) -> Option<(usize, &Hold, Entry, f64)> {
    let (i, h) = plan.legs.iter().enumerate().filter(|(_, l)| l.segment == Segment::Hold).find_map(|(i, l)| match &l.shape {
        Shape::Hold(h) => Some((i, h)),
        _ => None,
    })?;
    let trk = end_track(plan, i.checked_sub(1)?)?;
    Some((i, h, fly::hold_entry(trk, h.inbound_true, h.turn), trk))
}

/// The missed approach's hold: its leg and pattern.
fn missed_hold_leg(plan: &ApproachPlan) -> Option<(usize, &Hold)> {
    plan.legs.iter().enumerate().filter(|(_, l)| l.segment == Segment::Hold).find_map(|(i, l)| match &l.shape {
        Shape::Hold(h) => Some((i, h)),
        _ => None,
    })
}

/// The hold at this fix the flight is in or coming to: its leg and pattern.
fn hold_leg_at<'a>(plan: &'a ApproachPlan, fix: &str, leg: usize) -> Option<(usize, &'a Hold)> {
    plan.legs.iter().enumerate().skip(leg.saturating_sub(1)).find_map(|(i, l)| match &l.shape {
        Shape::Hold(h) if l.fix.as_deref() == Some(fix) => Some((i, h)),
        _ => None,
    })
}

/// One step of the missed approach in words.
pub fn missed_step_msg(step: &MissedStep) -> Msg {
    let steer_via = |s: &Steer, via: &Option<String>| match (s, via) {
        (Steer::Course { true_deg, mag }, Some(n)) => Some(Msg::new("coach.cl_course_via").arg("crs", Arg::Course(mag.unwrap_or(*true_deg))).arg("navaid", ident(n))),
        (s, _) => match s {
            Steer::Course { true_deg, mag } => Some(Msg::new("coach.cl_course").arg("crs", Arg::Course(mag.unwrap_or(*true_deg)))),
            Steer::Heading { true_deg, mag } => Some(Msg::new("coach.cl_heading").arg("crs", Arg::Course(mag.unwrap_or(*true_deg)))),
            Steer::Direct => None,
        },
    };
    let steer = |s: &Steer| match s {
        Steer::Course { true_deg, mag } => Some(Msg::new("coach.cl_course").arg("crs", Arg::Course(mag.unwrap_or(*true_deg)))),
        Steer::Heading { true_deg, mag } => Some(Msg::new("coach.cl_heading").arg("crs", Arg::Course(mag.unwrap_or(*true_deg)))),
        Steer::Direct => None,
    };
    let turn = |t: &Option<Turn>| t.filter(|t| *t != Turn::Either).map(|t| Msg::new("coach.cl_turn").with("dir", dir(t)));
    let climb = |a: &Option<AltConstraint>| a.as_ref().map(|a| Msg::new(if a.charted { "coach.cl_climb" } else { "coach.cl_climb_uncharted" }).arg("alt", ft(a.rule.target())));
    let mut c: Vec<Msg> = Vec::new();
    match step {
        MissedStep::Climb { steer: s, alt } => {
            c.extend(climb(alt).or_else(|| Some(Msg::new("coach.cl_climb_only"))));
            c.extend(steer(s));
        }
        MissedStep::Direct { fix, turn: t, alt } => {
            c.extend(turn(t));
            c.push(Msg::new("coach.cl_direct").arg("fix", ident(fix)));
            c.extend(climb(alt));
        }
        MissedStep::ToFix { fix, steer: s, navaid, turn: t, alt } => {
            c.extend(turn(t));
            c.extend(climb(alt));
            c.extend(steer_via(s, navaid));
            c.push(Msg::new("coach.cl_to").arg("fix", ident(fix)));
        }
        MissedStep::Intercept { steer: s, turn: t } => {
            c.extend(turn(t));
            c.extend(steer(s));
            c.push(Msg::new("coach.cl_intercept"));
        }
        MissedStep::UntilDme { steer: s, navaid, dme_nm, alt } => {
            c.extend(steer(s));
            c.push(Msg::new("coach.cl_until_dme").arg("dme", Arg::Nm(*dme_nm)).arg("navaid", ident(navaid.as_deref().unwrap_or("?"))));
            c.extend(climb(alt));
        }
        MissedStep::UntilRadial { steer: s, navaid, radial_true, alt } => {
            c.extend(steer(s));
            c.push(Msg::new("coach.cl_until_radial").arg("navaid", ident(navaid.as_deref().unwrap_or("?"))).arg("radial", Arg::Course(*radial_true)));
            c.extend(climb(alt));
        }
        MissedStep::Arc { fix, turn: t, alt } => {
            c.push(Msg::new("coach.cl_arc").with("dir", dir(*t)).arg("fix", ident(fix)));
            c.extend(climb(alt));
        }
        MissedStep::Hold { hold, alt } => {
            c.push(hold_msg(hold));
            c.extend(alt.as_ref().map(constraint_msg));
        }
        MissedStep::Vectors { steer: s } => {
            c.extend(steer(s));
            c.push(Msg::new("coach.cl_vectors"));
        }
        MissedStep::Other { pt, fix } => {
            c.push(Msg::new("coach.cl_other").arg("pt", Arg::Text(pt.clone())).arg("fix", ident(fix.as_deref().unwrap_or(""))));
        }
    }
    Msg::new("coach.clauses").arg("what", Arg::Sentence(c))
}

/// The go-around as the aircraft flies it: power, pitch, flaps, gear, the climb.
fn go_around_msg(s: &Schedule) -> Msg {
    let mut c = vec![Msg::new("coach.ga_power"), Msg::new("coach.ga_pitch").arg("kt", Arg::Kt(s.ga_kt))];
    if s.landing_flaps != s.go_around_flaps {
        c.push(Msg::new("coach.ga_flaps").with("flaps", flaps_msg(s, s.go_around_flaps)));
    }
    if s.retractable_gear {
        c.push(Msg::new("coach.ga_gear"));
    }
    c.push(Msg::new("coach.ga_clean").arg("kt", Arg::Kt(s.retract_kt.get(s.go_around_flaps as usize).copied().unwrap_or(s.climb_kt).max(s.ga_kt))).arg("climb", Arg::Kt(s.climb_kt)));
    Msg::new("coach.clauses").arg("what", Arg::Clauses(c))
}

/// "Minimums 213 ft: a trainer default, not the published minimum — read the plate."
/// (a generated procedure has no plate, so no published minimum to read.)
fn default_note(m: &Minimums, generated: bool) -> Option<Msg> {
    (m.source == MinimumsSource::TrainerDefault).then(|| Msg::new(if generated { "coach.default_note_generated" } else { "coach.default_note" }).arg("ft", ft(m.ft)))
}

fn minimums_name(m: &Minimums) -> Msg {
    Msg::new(match m.kind {
        MinimumsKind::Decision => "coach.da",
        MinimumsKind::Descent => "coach.mda",
    })
}

/// The highest altitude the missed approach publishes, if any.
fn missed_altitude(plan: &ApproachPlan) -> Option<f64> {
    plan.legs.iter().filter(|l| matches!(l.segment, Segment::Missed | Segment::Hold)).filter_map(|l| l.alt.map(|a| a.rule.target())).reduce(f64::max)
}

/// About how fast to descend on a path at a ground speed, ft/min.
fn descent_fpm(angle_deg: f64, gs_kt: f64) -> f64 {
    gs_kt * 6076.12 / 60.0 * angle_deg.to_radians().tan()
}

// ---------------------------------------------------------------- the briefing

/// How a briefing line is set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineKind {
    Item,
    /// Smaller, dimmer: where a figure comes from.
    Note,
    /// Stands out: what the data does not have, what is not real.
    Warning,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BriefLine {
    pub msg: Msg,
    pub kind: LineKind,
}

/// The briefing's pages, in plate order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageId {
    Procedure,
    Navaid,
    PlanView,
    Final,
    Minimums,
    Missed,
    Aircraft,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BriefPage {
    pub id: PageId,
    pub title: Msg,
    pub lines: Vec<BriefLine>,
}

struct Lines(Vec<BriefLine>);

impl Lines {
    fn item(&mut self, m: Msg) {
        self.0.push(BriefLine { msg: m, kind: LineKind::Item });
    }
    fn note(&mut self, m: Msg) {
        self.0.push(BriefLine { msg: m, kind: LineKind::Note });
    }
    fn warn(&mut self, m: Msg) {
        self.0.push(BriefLine { msg: m, kind: LineKind::Warning });
    }
}

/// The plate briefed top to bottom: the procedure and its source, the
/// navaid and final course, the plan view, the final approach, the
/// minimums, the missed approach and hold, and the aircraft's speeds.
/// `hand`: for the pilot flying (else the autopilot flies).
pub fn briefing_pages(plan: &ApproachPlan, s: &Schedule, m: &Minimums, hand: bool) -> Vec<BriefPage> {
    let b = plan.briefing();
    let page = |id: PageId, key: &'static str, l: Lines| BriefPage { id, title: Msg::new(key), lines: l.0 };
    vec![
        page(PageId::Procedure, "coach.page_procedure", procedure_page(plan, &b, hand)),
        page(PageId::Navaid, "coach.page_navaid", navaid_page(plan, &b)),
        page(PageId::PlanView, "coach.page_plan_view", plan_view_page(plan, &b)),
        page(PageId::Final, "coach.page_final", final_page(plan, &b, s, m)),
        page(PageId::Minimums, "coach.page_minimums", minimums_page(plan, &b, s, m)),
        page(PageId::Missed, "coach.page_missed", missed_page(plan, &b, s)),
        page(PageId::Aircraft, "coach.page_aircraft", aircraft_page(plan, s)),
    ]
}

fn procedure_page(plan: &ApproachPlan, b: &Briefing, hand: bool) -> Lines {
    let mut l = Lines(Vec::new());
    let apt = if b.airport_name.is_empty() { b.airport.clone() } else { format!("{} ({})", b.airport_name, b.airport) };
    l.item(Msg::new("coach.title").arg("title", Arg::Text(b.title.clone())).arg("airport", Arg::Text(apt)));
    match &plan.transition {
        Some(t) => l.item(Msg::new("coach.transition").arg("fix", ident(t))),
        None => l.item(Msg::new("coach.no_transition")),
    }
    if b.generated {
        l.warn(Msg::new("coach.generated"));
    } else if let Some(c) = &b.cycle {
        l.item(Msg::new("coach.cycle").arg("cycle", Arg::Text(c.ident.clone())).arg("from", Arg::Text(c.from.clone())).arg("to", Arg::Text(c.to.clone())));
        l.note(Msg::new("coach.cycle_note"));
    } else {
        l.warn(Msg::new("coach.no_cycle"));
    }
    l.warn(Msg::new("coach.not_for_navigation"));
    l.warn(Msg::new("coach.no_atc"));
    l.note(Msg::new(if hand { "coach.pilot_flies" } else { "coach.autopilot_flies" }));
    l
}

fn navaid_page(plan: &ApproachPlan, b: &Briefing) -> Lines {
    let mut l = Lines(Vec::new());
    if let Some(n) = &b.navaid {
        let m = match (n.kind, n.freq) {
            (NavaidKind::Gps, _) => Msg::new("coach.navaid_gps"),
            (NavaidKind::Localizer, Some(f)) => Msg::new("coach.navaid_loc").arg("id", ident(&n.ident)).arg("freq", Arg::Mhz(f)),
            (NavaidKind::Vor, Some(f)) => Msg::new("coach.navaid_vor").arg("id", ident(&n.ident)).arg("freq", Arg::Mhz(f)),
            (NavaidKind::Ndb, Some(f)) => Msg::new("coach.navaid_ndb").arg("id", ident(&n.ident)).arg("freq", Arg::Khz(f)),
            (_, None) => Msg::new("coach.navaid_nofreq").arg("id", ident(&n.ident)),
        };
        l.item(m);
        if n.kind == NavaidKind::Localizer {
            l.note(Msg::new(if n.in_game { "coach.loc_in_game" } else { "coach.loc_not_in_game" }));
        } else if n.kind != NavaidKind::Gps && n.freq.is_some() {
            l.note(Msg::new("coach.navaid_freq_note"));
        }
    }
    if let Some((ch, path)) = &b.waas {
        l.item(Msg::new("coach.waas").arg("ch", Arg::Text(ch.clone())).arg("path", Arg::Text(path.clone())));
    }
    match (b.final_course_mag, b.final_course_true) {
        (Some(c), _) => l.item(Msg::new("coach.final_course_mag").arg("crs", Arg::Course(c))),
        (None, Some(t)) => l.item(Msg::new("coach.final_course_true").arg("crs", Arg::Course(t))),
        _ => {}
    }
    if let Some(r) = &b.runway_info {
        l.item(Msg::new("coach.runway").arg("rwy", ident(&r.ident)).arg("elev", ft(r.elev_ft)));
        l.note(Msg::new(if b.generated { "coach.tdze_note_generated" } else { "coach.tdze_note" }));
    }
    if plan.circling {
        l.warn(Msg::new("coach.circling"));
    }
    if !b.frequencies.is_empty() {
        for (k, f) in &b.frequencies {
            let name = match k {
                crate::atc::Kind::Atis => "coach.freq_atis",
                crate::atc::Kind::App => "coach.freq_app",
                crate::atc::Kind::Twr => "coach.freq_twr",
                _ => "coach.freq_ctaf",
            };
            l.item(Msg::new("coach.freq").with("name", Msg::new(name)).arg("freq", Arg::Mhz(*f as f64)));
        }
        l.warn(Msg::new(if b.generated { "coach.freq_note_generated" } else { "coach.freq_note" }));
    }
    l
}

/// A procedure turn's outbound course as charted: the leg's coded magnetic
/// course (made with a VOR's own declination where it is flown on one).
fn pt_outbound(plan: &ApproachPlan, leg: usize, outbound_true: f64) -> f64 {
    let l = &plan.legs[leg];
    match (l.course_mag, l.course_true) {
        (Some(m), Some(t)) if (t - outbound_true).abs() < 0.5 => m,
        _ => plan.var.map(|v| (outbound_true - v).rem_euclid(360.0)).unwrap_or(outbound_true),
    }
}

/// What a plan view line says about the leg into a fix.
fn leg_into(plan: &ApproachPlan, f: &BriefFix) -> Option<Msg> {
    let leg = &plan.legs[f.leg];
    match &leg.shape {
        Shape::ProcedureTurn { outbound_true, turn, limit_nm } => {
            let out = pt_outbound(plan, f.leg, *outbound_true);
            let m = Msg::new("coach.pv_pt").arg("crs", Arg::Course(out)).with("dir", dir(*turn));
            Some(match limit_nm {
                Some(n) => Msg::new("coach.pv_pt_limit").with("pt", m).arg("nm", Arg::Nm(*n)),
                None => m,
            })
        }
        Shape::Hold(h) => Some(Msg::new("coach.pv_hold_in_lieu").with("hold", hold_msg(h))),
        Shape::Arc { radius_nm, turn, .. } => Some(Msg::new("coach.pv_arc").with("dir", dir(*turn)).arg("r", Arg::Nm(*radius_nm)).arg("dist", Arg::Nm(f.dist_nm))),
        Shape::Point => None,
        // (the coded distance where there is one: the plate's figure)
        Shape::Line => shown_course(f.course_mag, f.course_true).filter(|_| f.dist_nm > 0.05).map(|c| Msg::new("coach.pv_leg").arg("crs", Arg::Course(c)).arg("dist", Arg::Nm(leg.coded_nm.filter(|d| *d > 0.0).unwrap_or(f.dist_nm)))),
    }
}

fn fix_line(plan: &ApproachPlan, f: &BriefFix) -> Msg {
    let mut parts: Vec<Msg> = Vec::new();
    parts.extend(leg_into(plan, f));
    if let Some(a) = &f.alt {
        parts.push(constraint_msg(a));
        if let Some(gs) = a.gs_intercept_ft {
            parts.push(Msg::new("coach.pv_gs_intercept").arg("alt", ft(gs)));
        }
    }
    match f.speed {
        Some(SpeedLimit::AtOrBelow(k)) => parts.push(Msg::new("coach.pv_speed_max").arg("kt", Arg::Kt(k))),
        Some(SpeedLimit::At(k)) => parts.push(Msg::new("coach.pv_speed_at").arg("kt", Arg::Kt(k))),
        Some(SpeedLimit::AtOrAbove(k)) => parts.push(Msg::new("coach.pv_speed_min").arg("kt", Arg::Kt(k))),
        None => {}
    }
    if let Some(d) = f.to_threshold_nm {
        parts.push(Msg::new("coach.pv_to_threshold").arg("dist", Arg::Nm(d)));
    }
    Msg::new("coach.pv_fix").arg("fix", ident(&f.fix)).with("roles", roles_msg(&f.roles)).arg("what", Arg::Clauses(parts))
}

fn plan_view_page(plan: &ApproachPlan, b: &Briefing) -> Lines {
    let mut l = Lines(Vec::new());
    l.note(Msg::new(if plan.var.is_some() { "coach.courses_mag" } else { "coach.courses_true" }));
    for f in &b.plan_view {
        l.item(fix_line(plan, f));
    }
    l
}

fn final_page(plan: &ApproachPlan, b: &Briefing, s: &Schedule, m: &Minimums) -> Lines {
    let mut l = Lines(Vec::new());
    if let Some(f) = &b.faf {
        let mut parts = Vec::new();
        if let Some(a) = &f.alt {
            parts.push(constraint_msg(a));
        }
        if let Some(d) = f.to_threshold_nm {
            parts.push(Msg::new("coach.pv_to_threshold").arg("dist", Arg::Nm(d)));
        }
        l.item(Msg::new("coach.faf").arg("fix", ident(&f.fix)).arg("what", Arg::Clauses(parts)));
    } else {
        l.warn(Msg::new("coach.no_faf"));
    }
    if let Some(g) = &b.glidepath {
        let key = match (g.kind, b.vertical) {
            (PathKind::Electronic, VerticalGuidance::Glideslope) => "coach.gp_glideslope",
            (PathKind::Electronic, _) => "coach.gp_lpv",
            (PathKind::Vnav, _) => "coach.gp_vnav",
            (PathKind::Advisory, _) => "coach.gp_advisory",
            (PathKind::Derived, _) => "coach.gp_derived",
            (PathKind::Generated, _) => "coach.gp_generated",
        };
        l.item(Msg::new(key).arg("angle", Arg::Deg(g.angle_deg, 2)));
        if let Some(t) = g.tch_ft {
            let src = match g.tch_source {
                Some(TchSource::PathPoint) => "coach.tch_pathpoint",
                Some(TchSource::Glideslope) => "coach.tch_glideslope",
                Some(TchSource::RunwayFix) => "coach.tch_runwayfix",
                _ => "coach.tch_generated",
            };
            l.item(Msg::new("coach.tch").arg("tch", ft(t)).with("src", Msg::new(src)));
        }
        let gs = s.final_kt;
        l.note(Msg::new("coach.descent_rate").arg("gs", Arg::Kt(gs)).arg("fpm", Arg::Fpm((descent_fpm(g.angle_deg, gs) / 10.0).round() * 10.0)));
        if matches!(g.kind, PathKind::Advisory | PathKind::Derived) {
            l.warn(Msg::new("coach.np_no_lower"));
        }
    }
    // the fixes inside the final: step-downs and the missed approach point.
    if let (Some(f), Some(map)) = (plan.final_app.faf, plan.final_app.map) {
        for i in f + 1..=map.min(plan.legs.len() - 1) {
            let lg = &plan.legs[i];
            let Some(fix) = &lg.fix else { continue };
            let to = plan.fix_along_nm(i).and_then(|a| plan.to_threshold(a));
            let mut parts = Vec::new();
            if let Some(a) = &lg.alt {
                if i != map || b.vertical == VerticalGuidance::None {
                    parts.push(constraint_msg(a));
                }
            }
            if let Some(d) = to.filter(|d| *d > 0.05) {
                parts.push(Msg::new("coach.pv_to_threshold").arg("dist", Arg::Nm(d)));
            }
            if i == map && b.vertical != VerticalGuidance::None {
                // (with a DA the decision is made on the way down, not at a point)
                continue;
            }
            let key = match (i == map, parts.is_empty()) {
                (true, true) => "coach.map_only",
                (true, false) => "coach.map",
                (false, _) => "coach.stepdown",
            };
            let msg = Msg::new(key).arg("fix", ident(fix));
            l.item(if parts.is_empty() { msg } else { msg.arg("what", Arg::Clauses(parts)) });
        }
    }
    l.item(match m.kind {
        MinimumsKind::Decision => Msg::new("coach.final_da"),
        MinimumsKind::Descent => Msg::new("coach.final_mda"),
    });
    l
}

fn minimums_page(plan: &ApproachPlan, b: &Briefing, s: &Schedule, m: &Minimums) -> Lines {
    let mut l = Lines(Vec::new());
    // a generated procedure has no plate: nothing published to read and enter.
    let entries: &[PilotEntry] = if plan.generated { &[] } else { &b.pilot_entries };
    l.warn(Msg::new(if plan.generated { "coach.min_generated" } else { "coach.min_not_in_data" }));
    let line = if plan.service.is_empty() { Arg::Text(plan.kind.chart_name().to_string()) } else { Arg::Text(plan.service.join(", ")) };
    for e in entries {
        l.item(match e {
            PilotEntry::DecisionAltitude => Msg::new("coach.min_entry_da").arg("lines", line.clone()),
            PilotEntry::MinimumDescentAltitude => Msg::new("coach.min_entry_mda"),
            PilotEntry::Visibility => Msg::new("coach.min_entry_vis").arg("cat", Arg::Text(s.category().to_string())),
        });
    }
    let thr = plan.final_app.runway.as_ref().map(|r| r.elev_ft);
    match m.source {
        MinimumsSource::Entered => {
            let hat = thr.map(|t| m.ft - t);
            l.item(match hat {
                Some(h) => Msg::new("coach.min_entered").with("kind", minimums_name(m)).arg("ft", ft(m.ft)).arg("hat", ft(h)),
                None => Msg::new("coach.min_entered_no_thr").with("kind", minimums_name(m)).arg("ft", ft(m.ft)),
            });
        }
        MinimumsSource::TrainerDefault => l.warn(Msg::new(if plan.generated { "coach.min_default_generated" } else { "coach.min_default" }).with("kind", minimums_name(m)).arg("ft", ft(m.ft)).arg("above", ft(fly::TRAINER_DEFAULT_FT))),
    }
    let est = if s.from_handbook(Figure::Vref) { Msg::new("coach.empty") } else { Msg::new("coach.estimate") };
    l.item(Msg::new("coach.category").arg("cat", Arg::Text(s.category().to_string())).arg("vref", Arg::Kt(s.vref_kt)).with("est", est));
    l.note(Msg::new("coach.category_note"));
    l.note(Msg::new("coach.min_how"));
    l.note(Msg::new("coach.min_vis_note"));
    l
}

fn missed_page(plan: &ApproachPlan, b: &Briefing, s: &Schedule) -> Lines {
    let mut l = Lines(Vec::new());
    if b.missed.is_empty() {
        l.warn(Msg::new("coach.ma_none"));
        return l;
    }
    if b.generated {
        l.warn(Msg::new("coach.ma_generated"));
    }
    l.item(Msg::new("coach.ma_starts").with("at", if plan.vertical == VerticalGuidance::None { Msg::new("coach.ma_at_map") } else { Msg::new("coach.ma_at_da") }));
    for (i, st) in b.missed.iter().enumerate() {
        l.item(Msg::new("coach.ma_step").arg("n", Arg::Num((i + 1) as f64)).with("what", missed_step_msg(st)));
    }
    if let Some(a) = missed_altitude(plan) {
        l.item(Msg::new("coach.ma_alt").arg("alt", ft(a)));
    }
    if let Some((hi, h, e, trk)) = predicted_entry(plan) {
        // (the course of the leg into the hold as charted, where it has one)
        let prev = &plan.legs[hi - 1];
        let arr = match (prev.course_mag, prev.course_true) {
            (Some(m), Some(t)) if (t - trk).abs() < 3.0 => m,
            _ => plan.var.map(|v| (trk - v).rem_euclid(360.0)).unwrap_or(trk),
        };
        l.item(Msg::new("coach.entry_predicted").arg("trk", Arg::Course(arr)).with("entry", entry_name(e)).with("how", entry_how(e, h)));
        l.note(Msg::new("coach.entry_why"));
        let alt = missed_altitude(plan).unwrap_or(0.0);
        l.item(hold_speed_msg(s, alt));
    }
    l.item(Msg::new("coach.ga").with("how", go_around_msg(s)));
    l
}

fn hold_speed_msg(s: &Schedule, alt: f64) -> Msg {
    let (kt, flaps) = s.hold_at(alt);
    let mut m = Msg::new("coach.hold_speed").arg("kt", Arg::Kt(kt)).arg("max", Arg::Kt(fly::max_holding_kt(alt))).arg("alt", ft(alt));
    m = if flaps > 0 { m.with("flaps", Msg::new("coach.hold_with_flaps").with("flaps", flaps_msg(s, flaps))) } else { m.with("flaps", Msg::new("coach.empty")) };
    m
}

fn aircraft_page(plan: &ApproachPlan, s: &Schedule) -> Lines {
    let mut l = Lines(Vec::new());
    match s.source {
        ScheduleSource::Handbook(h) => {
            l.item(Msg::new("coach.ac_handbook").arg("title", Arg::Text(h.title.to_string())));
            l.note(Msg::new("coach.ac_url").arg("url", Arg::Text(h.url.to_string())));
            if !h.estimates.is_empty() {
                let names: Vec<Msg> = h.estimates.iter().map(|f| Msg::new(figure_key(*f))).collect();
                l.warn(Msg::new("coach.ac_estimates").arg("what", Arg::Clauses(names)));
            }
        }
        ScheduleSource::Derived => l.warn(Msg::new("coach.ac_derived")),
    }
    l.item(Msg::new("coach.ac_initial").arg("kt", Arg::Kt(s.clean_kt)));
    l.item(Msg::new("coach.ac_intermediate").with("flaps", flaps_msg(s, s.approach_flaps)).arg("kt", Arg::Kt(s.approach_kt)));
    l.item(Msg::new("coach.ac_final").with("flaps", flaps_msg(s, s.landing_flaps)).arg("kt", Arg::Kt(s.final_kt)).arg("vref", Arg::Kt(s.vref_kt)));
    if s.retractable_gear {
        l.item(Msg::new("coach.ac_gear"));
    }
    l.item(Msg::new("coach.ac_ga").with("how", go_around_msg(s)));
    l.item(hold_speed_msg(s, missed_altitude(plan).unwrap_or(0.0)));
    l.note(Msg::new("coach.ac_faa_holding"));
    l.item(Msg::new("coach.ac_stable").arg("vref", Arg::Kt(s.vref_kt)).arg("max", Arg::Kt(s.vref_kt + 20.0)));
    l.note(Msg::new("coach.ac_stable_source"));
    l
}

fn figure_key(f: Figure) -> &'static str {
    match f {
        Figure::Clean => "coach.fig_clean",
        Figure::Approach => "coach.fig_approach",
        Figure::Vref => "coach.fig_vref",
        Figure::Hold => "coach.fig_hold",
    }
}

// ---------------------------------------------------------------- live coaching

/// How much a callout matters: a higher one is shown first, an urgent one at once.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Priority {
    Info,
    Normal,
    High,
    Urgent,
}

/// What a callout is about: a newer one with the same id replaces it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Id {
    Start,
    /// The fix of this leg, coming up.
    FixAhead(usize),
    /// This leg's fix, just crossed: what to do now.
    AtFix(usize),
    /// Flaps, gear and speedbrake, merged.
    Config,
    /// The localizer, glide slope or path.
    Guidance,
    /// A stabilized approach gate, feet above the runway.
    Gate(u32),
    HundredAbove,
    Minimums,
    /// Continuing to land.
    Landing,
    GoAround,
    /// The missed approach's leg, as it starts.
    MissedStep(usize),
    MissedAltitude,
    /// The missed approach's hold, coming up.
    HoldAhead,
    /// The hold of this leg (a hold in lieu of a procedure turn, or the missed approach's), entered.
    HoldEntered(usize),
    /// Once round the hold of this leg.
    HoldCircuit(usize),
    /// A missed approach with no hold, flown to its end.
    MissedComplete,
    Touchdown,
    Stopped,
    Handover,
    Deviation(DevKind),
    /// The pilot flying: descend, slow down and configure, turn.
    Prompt,
    Turn,
    /// The pilot flying: below the minimums, climbing after the go-around, the hold's entry as flown.
    BelowMinimums,
    Climbing,
    EntryFlown,
}

/// One thing to show and say.
#[derive(Clone, Debug, PartialEq)]
pub struct Callout {
    pub id: Id,
    pub msg: Msg,
    /// Why, briefly: shown under it and said after it.
    pub why: Vec<Msg>,
    pub priority: Priority,
    /// When it was raised (the flight's seconds).
    pub t: f64,
    /// Not shown or said after this.
    pub stale_at: f64,
    /// Not shown or said once the flight is past this leg.
    pub until_leg: Option<usize>,
    /// Not shown or said once a go-around has begun.
    pub before_ga: bool,
    /// Seconds on screen before anything but an urgent callout replaces it.
    pub min_show: f64,
}

impl Callout {
    fn new(id: Id, msg: Msg, priority: Priority, t: f64, life: f64) -> Callout {
        Callout { id, msg, why: Vec::new(), priority, t, stale_at: t + life, until_leg: None, before_ga: false, min_show: 3.0 }
    }

    fn why(mut self, m: Msg) -> Callout {
        self.why.push(m);
        self
    }

    fn why_opt(mut self, m: Option<Msg>) -> Callout {
        self.why.extend(m);
        self
    }

    fn leg(mut self, l: usize) -> Callout {
        self.until_leg = Some(l);
        self
    }

    fn approach(mut self) -> Callout {
        self.before_ga = true;
        self
    }

    fn show(mut self, s: f64) -> Callout {
        self.min_show = s;
        self
    }

    /// The headline in the interface language.
    pub fn text(&self) -> String {
        self.msg.text()
    }

    /// The reasons, in the interface language.
    pub fn why_text(&self) -> Vec<String> {
        self.why.iter().map(Msg::text).collect()
    }

    /// All of it as said, in English.
    pub fn spoken(&self) -> String {
        std::iter::once(&self.msg).chain(&self.why).map(Msg::spoken).map(|s| {
            let s = s.trim().to_string();
            if s.ends_with(['.', '!', '?']) {
                s
            } else {
                format!("{s}.")
            }
        }).collect::<Vec<_>>().join(" ")
    }
}

/// The aircraft as the coach sees it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Aircraft {
    pub alt_ft: f64,
    pub ias_kt: f64,
    pub gs_kt: f64,
    pub vs_fpm: f64,
    /// Track over the ground, degrees true.
    pub trk_deg: f64,
    pub flaps: u8,
    pub gear_down: bool,
    pub on_ground: bool,
}

/// One look at the flight.
pub struct Tick<'a> {
    /// The flight's seconds (the flyer's clock).
    pub t: f64,
    pub progress: &'a Progress,
    /// Everything logged so far; the coach reads what is new.
    pub events: &'a [Logged],
    pub ac: Aircraft,
}

/// A callout as it was shown: for the video narration and the debrief.
#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    /// What was shown (its `t`: when it was raised).
    pub callout: Callout,
    pub shown_t: f64,
    /// The leg flown when it was shown.
    pub leg: usize,
    /// As it was shown and said.
    pub text: String,
    pub spoken: String,
}

/// A chapter of the flight, for video: where a part of it starts.
#[derive(Clone, Debug, PartialEq)]
pub struct Chapter {
    pub t: f64,
    pub title: Msg,
}

/// Something off with the flight, for the hand-flown mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DevKind {
    OffCourse,
    BelowFloor,
    AbovePath,
    BelowPath,
    Fast,
    Slow,
    NotConfigured,
    /// Off the altitude being held (the missed approach's, the hold's): feet, + above.
    OffAltitude,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Deviation {
    pub kind: DevKind,
    /// By how much: nm off course, feet off the floor or path, knots off the speed.
    pub by: f64,
}

/// One dot, as a two-dot-a-side display shows it (an assumption of the
/// trainer's, like a G1000's HSI): glide slope 0.35°, localizer 1.25°, VOR
/// 5°, RNAV approach 0.15 nm (of 0.3 nm full scale). Angles are measured
/// from the threshold, plus a mile for a localizer's antenna past the far end.
const DOT_GS_DEG: f64 = 0.35;
const DOT_LOC_DEG: f64 = 1.25;
const DOT_VOR_DEG: f64 = 5.0;
const DOT_RNAV_NM: f64 = 0.15;

pub(crate) fn lateral_dots(plan: &ApproachPlan, p: &Progress) -> Option<f64> {
    let to = plan.to_threshold(p.along_nm)?.max(0.1);
    let x = p.cross_nm.abs();
    if plan.final_app.localizer.is_some() {
        Some((x / (to + 1.0)).atan().to_degrees() / DOT_LOC_DEG)
    } else if matches!(plan.kind, ApproachType::Vor | ApproachType::VorDme | ApproachType::Ndb | ApproachType::NdbDme) {
        Some((x / to).atan().to_degrees() / DOT_VOR_DEG)
    } else {
        Some(x / DOT_RNAV_NM)
    }
}

/// Whether the final has a real glidepath to hold to a dot: an ILS glide slope, an LPV
/// or GLS glide path, or a coded VNAV path. An advisory angle on a non-precision
/// approach, the trainer's derived one and the generated procedure's are not: those
/// are flown down to an MDA, by the step-downs if the pilot likes.
pub(crate) fn guided_path(plan: &ApproachPlan) -> bool {
    plan.final_app.glidepath.is_some_and(|g| matches!(g.kind, PathKind::Electronic | PathKind::Vnav))
}

/// Feet above (+) the path, and that in dots.
pub(crate) fn vertical_dots(plan: &ApproachPlan, p: &Progress, ac: &Aircraft) -> Option<(f64, f64)> {
    let path = p.path_ft?;
    let to = plan.to_threshold(p.along_nm)?.max(0.1);
    let dev = ac.alt_ft - path;
    Some((dev, (dev / (to * 6076.12)).atan().to_degrees() / DOT_GS_DEG))
}

/// What is off with the flight now, by the trainer's thresholds: more than
/// a dot off the final course (half a mile before it, on the missed approach
/// and in the hold), 30 ft under a segment's floor, a dot off the glidepath,
/// 15 kt fast or 10 kt slow of the speed being flown (or under VREF on the
/// final), not in landing configuration below 1000 ft over the runway, and,
/// in the hold, 100 ft off its altitude. These are the coach's early calls,
/// inside the debrief's tolerances (approachdebrief.rs), so there is time to
/// correct. Every threshold is times `scale`: 1, or under 1 for the relaxed
/// ones a deviation must come back inside to be over (hysteresis).
pub fn deviations(plan: &ApproachPlan, s: &Schedule, p: &Progress, ac: &Aircraft, scale: f64) -> Vec<Deviation> {
    let mut out = Vec::new();
    let flying = matches!(p.phase, Phase::Inbound | Phase::Final | Phase::Missed | Phase::Holding);
    if !flying || ac.on_ground {
        return out;
    }
    let approach = matches!(p.phase, Phase::Inbound | Phase::Final);
    let final_seg = p.segment == Segment::Final && approach;
    let thr = plan.final_app.runway.as_ref().map(|r| r.elev_ft);
    let off = if final_seg { lateral_dots(plan, p).map(|d| d > 1.0 * scale) } else { Some(p.cross_nm.abs() > 0.5 * scale) };
    if off == Some(true) {
        out.push(Deviation { kind: DevKind::OffCourse, by: p.cross_nm });
    }
    if let Some(f) = p.window.floor_ft.filter(|_| approach && !p.window.missed) {
        if ac.alt_ft < f - 30.0 * scale {
            out.push(Deviation { kind: DevKind::BelowFloor, by: f - ac.alt_ft });
        }
    }
    if final_seg && ac.alt_ft > p.minimums.ft {
        if let Some((dev, dots)) = vertical_dots(plan, p, ac) {
            if dots > 1.0 * scale {
                out.push(Deviation { kind: DevKind::AbovePath, by: dev });
            } else if dots < -1.0 * scale {
                out.push(Deviation { kind: DevKind::BelowPath, by: -dev });
            }
        }
    }
    if p.phase == Phase::Holding && (ac.alt_ft - p.target_ft).abs() > 100.0 * scale {
        out.push(Deviation { kind: DevKind::OffAltitude, by: ac.alt_ft - p.target_ft });
    }
    let kt = p.speed_kt;
    if ac.ias_kt > kt + 15.0 * scale {
        out.push(Deviation { kind: DevKind::Fast, by: ac.ias_kt - kt });
    } else if ac.ias_kt < kt - 10.0 * scale || final_seg && ac.ias_kt < s.vref_kt - 5.0 * scale {
        out.push(Deviation { kind: DevKind::Slow, by: kt.min(s.vref_kt) - ac.ias_kt });
    }
    if final_seg && thr.is_some_and(|t| ac.alt_ft - t < 1000.0) && (ac.flaps < s.landing_flaps || s.retractable_gear && !ac.gear_down) {
        out.push(Deviation { kind: DevKind::NotConfigured, by: 0.0 });
    }
    out
}

/// What makes an approach not stabilized, as the coach says it.
fn unstable_msg(u: &Unstable) -> Msg {
    match *u {
        Unstable::High(f) => Msg::new("coach.unst_high").arg("ft", ft(f)),
        Unstable::Low(f) => Msg::new("coach.unst_low").arg("ft", ft(f)),
        Unstable::Course(nm) => Msg::new("coach.unst_course").arg("nm", Arg::Nm(nm)),
        Unstable::Fast(kt, max) => Msg::new("coach.unst_fast").arg("kt", Arg::Kt(kt)).arg("max", Arg::Kt(max)),
        Unstable::Slow(kt, vref) => Msg::new("coach.unst_slow").arg("kt", Arg::Kt(kt)).arg("vref", Arg::Kt(vref)),
        Unstable::Config => Msg::new("coach.unst_config"),
        Unstable::Sink(fpm) => Msg::new("coach.unst_sink").arg("fpm", Arg::Fpm(fpm)),
    }
}

fn deviation_msg(d: &Deviation) -> Msg {
    match d.kind {
        DevKind::OffCourse => Msg::new("coach.dev_off_course").arg("nm", Arg::Nm(d.by.abs())).with("side", dir(if d.by > 0.0 { Turn::Right } else { Turn::Left })),
        DevKind::BelowFloor => Msg::new("coach.dev_below_floor").arg("ft", ft(d.by)),
        DevKind::AbovePath => Msg::new("coach.dev_above_path").arg("ft", ft(d.by)),
        DevKind::BelowPath => Msg::new("coach.dev_below_path").arg("ft", ft(d.by)),
        DevKind::Fast => Msg::new("coach.dev_fast").arg("kt", Arg::Kt(d.by)),
        DevKind::Slow => Msg::new("coach.dev_slow").arg("kt", Arg::Kt(d.by.abs())),
        DevKind::NotConfigured => Msg::new("coach.dev_not_configured"),
        DevKind::OffAltitude => Msg::new(if d.by > 0.0 { "coach.dev_high" } else { "coach.dev_low" }).arg("ft", ft(d.by.abs())),
    }
}

/// The most callouts waiting at once; past it the least important goes.
const QUEUE_MAX: usize = 4;
/// How long a fix is called before it is reached, seconds at the ground speed.
const AHEAD_SECS: f64 = 45.0;

/// How long a card stays up with nothing after it (s): long enough to read.
pub fn linger(c: &Callout) -> f64 {
    let words = c.text().split_whitespace().count() + c.why_text().iter().map(|w| w.split_whitespace().count()).sum::<usize>();
    (4.0 + 0.35 * words as f64).clamp(6.0, 16.0).max(c.min_show)
}

/// The coach: what to say, when, and what was said.
pub struct Coach {
    plan: ApproachPlan,
    schedule: Schedule,
    minimums: Minimums,
    thr_ft: Option<f64>,
    missed_alt: Option<f64>,
    /// events read
    seen: usize,
    queue: Vec<Callout>,
    shown: Option<(Callout, f64)>,
    /// newly shown, to be said
    fresh: Option<Callout>,
    log: Vec<Shown>,
    chapters: Vec<Chapter>,
    done: Vec<Id>,
    went_around: bool,
    last_leg: Option<usize>,
    last_alt: Option<f64>,
    t: f64,
    /// the pilot flies: the prompts and the deviations too
    pub hand_flown: bool,
    devs: DevCalls,
    /// what the pilot was last prompted: an altitude, a speed, the flaps and gear, a track
    said_alt: Option<f64>,
    said_kt: Option<f64>,
    said_cfg: (Option<u8>, Option<bool>),
    said_trk: Option<(f64, f64)>,
    /// the last gate's reasons, for the go-around it calls
    gate_bad: Option<(u32, Vec<Unstable>)>,
}

impl Coach {
    pub fn new(plan: &ApproachPlan, schedule: &Schedule, minimums: Minimums) -> Coach {
        Coach {
            thr_ft: plan.final_app.runway.as_ref().map(|r| r.elev_ft),
            missed_alt: missed_altitude(plan),
            plan: plan.clone(),
            schedule: schedule.clone(),
            minimums,
            seen: 0,
            queue: Vec::new(),
            shown: None,
            fresh: None,
            log: Vec::new(),
            chapters: Vec::new(),
            done: Vec::new(),
            went_around: false,
            last_leg: None,
            last_alt: None,
            t: 0.0,
            hand_flown: false,
            devs: DevCalls::default(),
            said_alt: None,
            said_kt: None,
            said_cfg: (None, None),
            said_trk: None,
            gate_bad: None,
        }
    }

    /// For the pilot flying from the start.
    pub fn hand(mut self) -> Coach {
        self.hand_flown = true;
        self
    }

    // (the picker and the profile strip, the debrief and the video: steps 4-6)
    #[allow(dead_code)]
    pub fn minimums(&self) -> Minimums {
        self.minimums
    }

    /// The minimums changed (entered from the plate, or cleared to the trainer's default).
    pub fn set_minimums(&mut self, m: Minimums) {
        self.minimums = m;
    }

    /// The briefing for this flight, with its minimums as they are now.
    pub fn briefing(&self) -> Vec<BriefPage> {
        briefing_pages(&self.plan, &self.schedule, &self.minimums, self.hand_flown)
    }

    /// The callout on screen now, and how long it has been up (s).
    pub fn current(&self) -> Option<(&Callout, f64)> {
        self.shown.as_ref().map(|(c, at)| (c, self.t - at))
    }

    /// The callout just put on screen, once: to be said.
    pub fn take_fresh(&mut self) -> Option<Callout> {
        self.fresh.take()
    }

    /// Everything shown, in order.
    pub fn log(&self) -> &[Shown] {
        &self.log
    }

    pub fn chapters(&self) -> &[Chapter] {
        &self.chapters
    }

    /// Waiting to be shown.
    #[allow(dead_code)]
    pub fn queued(&self) -> &[Callout] {
        &self.queue
    }

    fn once(&mut self, id: Id) -> bool {
        if self.done.contains(&id) {
            return false;
        }
        self.done.push(id);
        true
    }

    fn chapter(&mut self, t: f64, key: &'static str) {
        if self.chapters.last().is_none_or(|c| c.title.key != key) {
            self.chapters.push(Chapter { t, title: Msg::new(key) });
        }
    }

    fn raise(&mut self, c: Callout) {
        self.queue.retain(|q| q.id != c.id);
        self.queue.push(c);
        while self.queue.len() > QUEUE_MAX {
            // the least important, the oldest of those.
            let i = (0..self.queue.len()).min_by(|&a, &b| self.queue[a].priority.cmp(&self.queue[b].priority).then(self.queue[a].t.total_cmp(&self.queue[b].t))).unwrap();
            self.queue.remove(i);
        }
    }

    fn stale(&self, c: &Callout, leg: usize) -> bool {
        self.t > c.stale_at || c.until_leg.is_some_and(|l| leg > l) || c.before_ga && self.went_around
    }

    /// One look at the flight: what is new is queued, what no longer applies dropped, and the next shown.
    pub fn step(&mut self, k: &Tick) {
        self.t = k.t;
        let p = k.progress;
        let new: Vec<Logged> = k.events.get(self.seen..).unwrap_or(&[]).to_vec();
        self.seen = k.events.len();
        self.on_events(&new, k);
        self.on_progress(k);
        self.last_leg = Some(p.leg);
        self.last_alt = Some(k.ac.alt_ft);

        // nothing said once it no longer applies.
        let leg = p.leg;
        let keep: Vec<bool> = self.queue.iter().map(|c| !self.stale(c, leg)).collect();
        let mut it = keep.iter();
        self.queue.retain(|_| *it.next().unwrap());
        if self.shown.as_ref().is_some_and(|(c, _)| self.stale(c, leg)) {
            self.shown = None;
        }
        // the next: the most important waiting, the oldest of those.
        let best = (0..self.queue.len()).min_by(|&a, &b| self.queue[b].priority.cmp(&self.queue[a].priority).then(self.queue[a].t.total_cmp(&self.queue[b].t)));
        if let Some(i) = best {
            let next = &self.queue[i];
            let go = match &self.shown {
                None => true,
                Some((c, at)) => self.t - at >= c.min_show || next.priority == Priority::Urgent && c.priority < Priority::Urgent,
            };
            if go {
                let c = self.queue.remove(i);
                self.log.push(Shown { callout: c.clone(), shown_t: self.t, leg, text: std::iter::once(c.text()).chain(c.why_text()).collect::<Vec<_>>().join(" "), spoken: c.spoken() });
                self.fresh = Some(c.clone());
                self.shown = Some((c, self.t));
            }
        }
        // a card stays up long enough to read, then goes.
        if let Some((c, at)) = &self.shown {
            if self.t - at > linger(c) && self.queue.is_empty() {
                self.shown = None;
            }
        }
    }

    fn on_events(&mut self, new: &[Logged], k: &Tick) {
        let p = k.progress;
        let s = self.schedule.clone();
        let mut config: Vec<Msg> = Vec::new();
        for l in new {
            let t = l.t;
            match &l.event {
                Event::Started => {
                    self.chapter(t, "coach.ch_start");
                    let c = Callout::new(Id::Start, Msg::new("coach.start").arg("title", Arg::Text(self.plan.title.clone())).arg("airport", ident(&self.plan.airport)), Priority::Normal, t, 20.0)
                        .why(Msg::new(if self.hand_flown { "coach.start_why_hand" } else { "coach.start_why" }))
                        .why_opt(default_note(&self.minimums, self.plan.generated))
                        .show(5.0);
                    self.raise(c);
                }
                Event::FixCrossed { leg, fix, .. } => self.at_fix(t, *leg, fix, k),
                Event::SegmentStarted(sg) => {
                    let key = match sg {
                        Segment::Initial => "coach.ch_initial",
                        Segment::Intermediate => "coach.ch_intermediate",
                        Segment::Final => "coach.ch_final",
                        Segment::Missed => "coach.ch_missed",
                        Segment::Hold => "coach.ch_hold",
                    };
                    self.chapter(t, key);
                }
                Event::ApproachArmed => {
                    let id = self.plan.final_app.localizer.as_ref().map(|l| l.ident.clone()).unwrap_or_default();
                    self.raise(Callout::new(Id::Guidance, Msg::new("coach.apr_armed").arg("loc", ident(&id)), Priority::Normal, t, 25.0).why(Msg::new("coach.apr_armed_why")).approach());
                }
                Event::LocalizerCaptured => {
                    let crs = shown_course(self.plan.final_app.course_mag, self.plan.final_app.course_true).unwrap_or(0.0);
                    self.raise(Callout::new(Id::Guidance, Msg::new("coach.loc_captured").arg("crs", Arg::Course(crs)), Priority::Normal, t, 20.0).approach());
                }
                Event::GlideslopeCaptured | Event::GlidepathIntercepted => {
                    let Some(g) = self.plan.final_app.glidepath else { continue };
                    let key = match (&l.event, g.kind) {
                        (Event::GlideslopeCaptured, _) => "coach.gs_captured",
                        (_, PathKind::Electronic) if self.plan.vertical == VerticalGuidance::Glideslope => "coach.path_ils",
                        (_, PathKind::Electronic) => "coach.path_lpv",
                        (_, PathKind::Vnav) => "coach.path_vnav",
                        (_, PathKind::Advisory) => "coach.path_advisory",
                        (_, PathKind::Derived) => "coach.path_derived",
                        (_, PathKind::Generated) => "coach.path_generated",
                    };
                    let fpm = (descent_fpm(g.angle_deg, k.ac.gs_kt.max(40.0)) / 10.0).round() * 10.0;
                    let mut c = Callout::new(Id::Guidance, Msg::new(key).arg("angle", Arg::Deg(g.angle_deg, 1)), Priority::Normal, t, 20.0)
                        .why(Msg::new("coach.path_rate").arg("fpm", Arg::Fpm(fpm)).arg("gs", Arg::Kt(k.ac.gs_kt)))
                        .approach();
                    if matches!(g.kind, PathKind::Advisory | PathKind::Derived) {
                        c = c.why(Msg::new("coach.np_no_lower"));
                    }
                    // (an ILS's path without its glide slope: the game has none here, or it never centred)
                    if key == "coach.path_ils" && !self.hand_flown {
                        c = c.why(Msg::new("coach.path_ils_vs"));
                    }
                    self.raise(c);
                }
                Event::Flaps { .. } | Event::Gear { .. } | Event::Speedbrake { .. } if self.hand_flown => {}
                Event::Flaps { notch, .. } => config.push(flaps_msg(&s, *notch)),
                Event::Gear { down } => config.push(Msg::new(if *down { "coach.gear_down" } else { "coach.gear_up" })),
                Event::Speedbrake { out } => config.push(Msg::new(if *out { "coach.speedbrake_out" } else { "coach.speedbrake_in" })),
                Event::MinimumsReached { minimums, .. } => {
                    let c = match minimums.kind {
                        MinimumsKind::Decision => Callout::new(Id::Minimums, Msg::new("coach.minimums"), Priority::Urgent, t, 8.0).why(Msg::new("coach.decide_da")),
                        MinimumsKind::Descent => {
                            let map = self.plan.final_app.map.and_then(|m| self.plan.legs[m].fix.clone()).unwrap_or_default();
                            Callout::new(Id::Minimums, Msg::new("coach.at_mda").arg("ft", ft(minimums.ft)), Priority::Urgent, t, 20.0).why(Msg::new("coach.decide_mda").arg("map", ident(&map)))
                        }
                    };
                    let generated = self.plan.generated;
                    self.raise(c.why_opt(default_note(minimums, generated)).approach());
                    self.done.push(Id::HundredAbove);
                }
                Event::Visual => {
                    self.chapter(t, "coach.ch_landing");
                    self.raise(Callout::new(Id::Landing, Msg::new("coach.visual"), Priority::High, t, 12.0).why(Msg::new("coach.visual_why")).show(4.0));
                }
                Event::GoAround { at, .. } => {
                    self.went_around = true;
                    self.chapter(t, "coach.ch_go_around");
                    let why = match at {
                        GoAroundAt::Minimums => Msg::new("coach.ga_why_minimums"),
                        GoAroundAt::MissedApproachPoint => Msg::new("coach.ga_why_map"),
                        GoAroundAt::NoLanding => Msg::new("coach.ga_why_no_landing"),
                        GoAroundAt::NotInSight => Msg::new("coach.ga_why_not_in_sight"),
                        GoAroundAt::Instructor => Msg::new("coach.ga_why_instructor"),
                        GoAroundAt::Pilot => Msg::new("coach.ga_why_pilot"),
                        GoAroundAt::Unstable => {
                            let (h, bad) = self.gate_bad.clone().unwrap_or((1000, Vec::new()));
                            Msg::new("coach.ga_why_unstable").arg("h", Arg::Ft(h as f64)).arg("what", Arg::Sentence(bad.iter().map(unstable_msg).collect()))
                        }
                    };
                    // (with the missed approach's first step: it can be over before this card is)
                    let first = self.plan.missed_start.and_then(|m| self.plan.briefing().missed.first().map(|st| (m, missed_step_msg(st))));
                    // at the DA in the same moment: one card, minimums and go around, not one hiding the other.
                    let with_mins = matches!(at, GoAroundAt::Minimums | GoAroundAt::NotInSight) && self.queue.iter().any(|c| c.id == Id::Minimums);
                    if with_mins {
                        self.queue.retain(|c| c.id != Id::Minimums);
                    }
                    let key = if with_mins { "coach.minimums_go_around" } else { "coach.go_around" };
                    let mut c = Callout::new(Id::GoAround, Msg::new(key).with("how", go_around_msg(&s)), Priority::Urgent, t, 14.0).why(why).show(5.0);
                    if let Some((m, st)) = first {
                        self.done.push(Id::MissedStep(m));
                        c = c.why(Msg::new("coach.ma_now").arg("n", Arg::Num(1.0)).with("what", st));
                    }
                    self.raise(c);
                }
                Event::MissedAltitude { alt_ft } => {
                    self.raise(Callout::new(Id::MissedAltitude, Msg::new("coach.missed_alt").arg("alt", ft(self.missed_alt.unwrap_or(*alt_ft))), Priority::Normal, t, 15.0));
                }
                Event::HoldEntered { fix, entry } => {
                    if let Some((i, h)) = hold_leg_at(&self.plan, fix, p.leg).map(|(i, h)| (i, h.clone())) {
                        let (kt, _) = s.hold_at(k.ac.alt_ft);
                        self.raise(
                            Callout::new(Id::HoldEntered(i), Msg::new("coach.hold_entered").arg("fix", ident(fix)).with("entry", entry_name(*entry)), Priority::High, t, 30.0)
                                .why(entry_how(*entry, &h))
                                .why(Msg::new("coach.hold_speed_now").arg("kt", Arg::Kt(kt)).arg("max", Arg::Kt(fly::max_holding_kt(k.ac.alt_ft))))
                                .show(5.0),
                        );
                    }
                }
                Event::HoldCircuit { fix, n } => {
                    if let Some((i, _)) = hold_leg_at(&self.plan, fix, p.leg).filter(|_| *n == 1) {
                        // a hold in lieu of a procedure turn is once round, then on with the approach.
                        let why = if self.plan.legs[i].segment == Segment::Hold { "coach.hold_circuit_why" } else { "coach.hold_circuit_hilpt_why" };
                        self.raise(Callout::new(Id::HoldCircuit(i), Msg::new("coach.hold_circuit").arg("fix", ident(fix)), Priority::Info, t, 30.0).why(Msg::new(why)));
                    }
                }
                Event::MissedComplete => self.raise(Callout::new(Id::MissedComplete, Msg::new("coach.missed_done"), Priority::Normal, t, 30.0).why(Msg::new("coach.missed_done_why"))),
                Event::Flare { .. } => {}
                Event::Touchdown { sink_fpm, from_threshold_m, off_centreline_m, .. } => {
                    self.chapter(t, "coach.ch_touchdown");
                    self.raise(
                        Callout::new(Id::Touchdown, Msg::new("coach.touchdown").arg("sink", Arg::Fpm(*sink_fpm)).arg("dist", Arg::Num(from_threshold_m.round())).arg("off", Arg::Num((off_centreline_m.abs() * 10.0).round() / 10.0)), Priority::Normal, t, 20.0)
                            .show(4.0),
                    );
                }
                Event::Stopped { .. } => self.raise(Callout::new(Id::Stopped, Msg::new("coach.stopped"), Priority::Normal, t, 30.0)),
                Event::HandedOver(_) => {
                    // from here the pilot flies: the coaching carries on for the pilot flying.
                    self.hand_flown = true;
                    self.chapter(t, "coach.ch_handover");
                    self.queue.clear();
                    self.shown = None;
                    self.raise(Callout::new(Id::Handover, Msg::new("coach.handover"), Priority::Urgent, t, 15.0).why(Msg::new("coach.handover_why")));
                }
                Event::Gate { height_ft, ias_kt, vs_fpm, unstable } => {
                    if !unstable.is_empty() {
                        self.gate_bad = Some((*height_ft, unstable.clone()));
                    }
                    // the pilot flying and not stabilized: the go-around that follows says why.
                    if self.hand_flown && !unstable.is_empty() {
                        continue;
                    }
                    if self.once(Id::Gate(*height_ft)) {
                        let c = self.gate(*height_ft, *ias_kt, *vs_fpm, unstable, t);
                        self.raise(c);
                    }
                }
                Event::BelowMinimums { .. } => {
                    let c = if p.phase == Phase::Final {
                        Msg::new("coach.below_mda").arg("ft", ft(self.minimums.ft))
                    } else {
                        Msg::new("coach.below_minimums_ga")
                    };
                    self.raise(Callout::new(Id::BelowMinimums, c, Priority::Urgent, t, 10.0).show(3.0));
                }
                Event::PositiveRate { .. } => {
                    let mut what = Vec::new();
                    if s.retractable_gear {
                        what.push(Msg::new("coach.gear_up"));
                    }
                    what.push(flaps_msg(&s, s.approach_flaps.min(k.ac.flaps)));
                    self.raise(Callout::new(Id::Climbing, Msg::new("coach.climbing").arg("what", Arg::Clauses(what)), Priority::High, t, 12.0).show(3.0));
                }
                Event::HoldEntryFlown { expected, flown, .. } => {
                    let m = match flown {
                        Some(f) if f == expected => Msg::new("coach.entry_flown_ok").with("entry", entry_name(*f)),
                        Some(f) => Msg::new("coach.entry_flown_other").with("flown", entry_name(*f)).with("entry", entry_name(*expected)),
                        None => Msg::new("coach.entry_flown_unknown"),
                    };
                    self.raise(Callout::new(Id::EntryFlown, m, Priority::Info, t, 20.0));
                }
            }
        }
        if !config.is_empty() {
            // one card for what changes together, added to one not yet shown.
            let t = new.last().map_or(k.t, |l| l.t);
            let mut what = match self.queue.iter().position(|c| c.id == Id::Config) {
                Some(i) => match self.queue.remove(i).msg.args.into_iter().next() {
                    Some((_, Arg::Sentence(v))) => v,
                    _ => Vec::new(),
                },
                None => Vec::new(),
            };
            what.extend(config);
            let _ = p;
            self.raise(Callout::new(Id::Config, Msg::new("coach.clauses").arg("what", Arg::Sentence(what)), Priority::Info, t, 10.0).show(2.0));
        }
    }

    /// A fix crossed: what to do now, on the leg after it.
    fn at_fix(&mut self, t: f64, leg: usize, fix: &str, k: &Tick) {
        if self.went_around || !self.once(Id::AtFix(leg)) {
            return;
        }
        let plan = &self.plan;
        let Some(next) = plan.legs.get(leg + 1) else { return };
        let this = &plan.legs[leg];
        if matches!(next.segment, Segment::Missed | Segment::Hold) || matches!(this.segment, Segment::Missed | Segment::Hold) {
            return;
        }
        let mut now: Vec<Msg> = Vec::new();
        match &next.shape {
            Shape::ProcedureTurn { outbound_true, turn, .. } => {
                let out = pt_outbound(plan, leg + 1, *outbound_true);
                now.push(Msg::new("coach.now_pt").arg("crs", Arg::Course(out)).with("dir", dir(*turn)));
            }
            Shape::Hold(h) => now.push(Msg::new("coach.now_hold_in_lieu").with("hold", hold_msg(h))),
            Shape::Arc { turn, .. } => now.push(Msg::new("coach.now_arc").with("dir", dir(*turn)).arg("fix", ident(next.fix.as_deref().unwrap_or("")))),
            _ => {
                if let Some(t) = next.turn.filter(|t| *t != Turn::Either) {
                    now.push(Msg::new("coach.cl_turn").with("dir", dir(t)));
                }
                if let Some(c) = shown_course(next.course_mag, next.course_true) {
                    now.push(Msg::new(if next.heading { "coach.cl_heading" } else { "coach.cl_course" }).arg("crs", Arg::Course(c)));
                }
                if let Some(f) = &next.fix {
                    now.push(Msg::new("coach.cl_to").arg("fix", ident(f)));
                }
            }
        }
        // the next altitude restriction: down to it, or hold what it is.
        let after = plan.fix_along_nm(leg).unwrap_or(k.progress.along_nm) + 0.01;
        if let Some(n) = plan.window(after).next.filter(|n| !matches!(plan.legs[n.leg].segment, Segment::Missed | Segment::Hold)) {
            let target = n.rule.target();
            if target < k.ac.alt_ft - 150.0 {
                now.push(Msg::new("coach.now_descend").with("alt", alt_msg(n.rule)).arg("fix", ident(&n.fix)));
                if self.hand_flown {
                    self.said_alt = Some(k.progress.target_ft);
                }
            } else {
                now.push(Msg::new("coach.now_maintain").arg("alt", ft(k.ac.alt_ft.max(target).round_to(100.0))));
            }
        }
        let mut c = Callout::new(Id::AtFix(leg), Msg::new("coach.at_fix").arg("fix", ident(fix)).arg("now", Arg::Clauses(now)), Priority::Normal, t, 25.0).leg(leg + 1).approach();
        // a course reversal starts here: said before its entry is.
        if matches!(next.shape, Shape::Hold(_) | Shape::ProcedureTurn { .. }) {
            c.priority = Priority::High;
        }
        let s = &self.schedule;
        if next.segment != this.segment {
            c = c.why(match next.segment {
                Segment::Intermediate => Msg::new("coach.seg_intermediate").arg("kt", Arg::Kt(s.approach_kt)).with("flaps", flaps_msg(s, s.approach_flaps)),
                Segment::Final => self.final_segment_msg(),
                _ => Msg::new("coach.seg_initial"),
            });
        }
        if this.roles.contains(&Role::Faf) {
            c.priority = Priority::High;
            let mut chk = vec![flaps_msg(s, s.landing_flaps), Msg::new("coach.chk_speed").arg("kt", Arg::Kt(s.final_kt))];
            if s.retractable_gear {
                chk.insert(0, Msg::new("coach.gear_down"));
            }
            c = c.why(Msg::new("coach.faf_check").arg("what", Arg::Clauses(chk)));
        }
        self.raise(c);
    }

    fn final_segment_msg(&self) -> Msg {
        let m = &self.minimums;
        match (self.plan.final_app.glidepath.map(|g| g.kind), m.kind) {
            (_, MinimumsKind::Descent) => Msg::new("coach.seg_final_mda").arg("ft", ft(m.ft)),
            (Some(PathKind::Electronic), _) if self.plan.vertical == VerticalGuidance::Glideslope => Msg::new("coach.seg_final_gs").arg("ft", ft(m.ft)),
            _ => Msg::new("coach.seg_final_path").arg("ft", ft(m.ft)),
        }
    }

    fn on_progress(&mut self, k: &Tick) {
        let p = k.progress;
        let ac = k.ac;
        let t = k.t;
        let plan_len = self.plan.legs.len();
        let leg = p.leg.min(plan_len.saturating_sub(1));
        let lg = self.plan.legs[leg].clone();
        let approach = matches!(p.phase, Phase::Inbound | Phase::Final);

        // the fix ahead, about AHEAD_SECS before it.
        if approach && !self.went_around && !matches!(lg.segment, Segment::Missed | Segment::Hold) && !matches!(lg.shape, Shape::Hold(_) | Shape::ProcedureTurn { .. }) {
            let lead = (ac.gs_kt * AHEAD_SECS / 3600.0).clamp(1.0, 4.0);
            let is_runway = lg.roles.contains(&Role::Runway) || Some(leg) == self.plan.final_app.map && self.plan.vertical != VerticalGuidance::None;
            if let (Some(fix), Some(d)) = (lg.fix.clone(), p.to_fix_nm) {
                if d < lead && d > 0.2 && !is_runway && self.once(Id::FixAhead(leg)) {
                    let mut what = vec![Msg::new("coach.cl_in").arg("dist", Arg::Nm(d))];
                    if let Some(a) = &lg.alt {
                        what.push(Msg::new("coach.cl_cross").with("alt", constraint_msg(a)));
                    }
                    let mut c = Callout::new(Id::FixAhead(leg), Msg::new("coach.ahead").arg("fix", ident(&fix)).with("roles", roles_msg(&lg.roles)).arg("what", Arg::Sentence(what)), Priority::Normal, t, 60.0).leg(leg).approach();
                    let why = if lg.roles.contains(&Role::Faf) {
                        Some(Msg::new(if self.plan.vertical == VerticalGuidance::None { "coach.why_faf_np" } else { "coach.why_faf" }))
                    } else if lg.roles.contains(&Role::If) || lg.roles.contains(&Role::Facf) {
                        Some(Msg::new("coach.why_if"))
                    } else if lg.roles.iter().any(|r| matches!(r, Role::StepDown | Role::UnnamedStepDown)) {
                        lg.alt.and_then(|a| a.rule.floor()).map(|f| Msg::new("coach.why_stepdown").arg("alt", ft(f)))
                    } else if Some(leg) == self.plan.final_app.map {
                        Some(Msg::new("coach.why_map"))
                    } else {
                        None
                    };
                    c = c.why_opt(why);
                    self.raise(c);
                }
            }
        }

        // the missed approach, a leg at a time.
        if let Some(ms) = self.plan.missed_start {
            if self.went_around && leg >= ms && lg.segment == Segment::Missed && self.last_leg != Some(leg) && self.once(Id::MissedStep(leg)) {
                let b = self.plan.briefing();
                if let Some(st) = b.missed.get(leg - ms) {
                    let n = leg - ms + 1;
                    let mut c = Callout::new(Id::MissedStep(leg), Msg::new("coach.ma_now").arg("n", Arg::Num(n as f64)).with("what", missed_step_msg(st)), Priority::High, t, 45.0).leg(leg).show(4.0);
                    if let Some(next) = b.missed.get(n) {
                        c = c.why(Msg::new("coach.ma_then").with("what", missed_step_msg(next)));
                    }
                    self.raise(c);
                }
            }
        }

        // the hold ahead: the entry for the way in.
        if self.went_around {
            if let Some((hi, h)) = missed_hold_leg(&self.plan) {
                let h = h.clone();
                let near = leg + 1 == hi && p.to_fix_nm.is_some_and(|d| d < (ac.gs_kt * 60.0 / 3600.0).clamp(1.5, 5.0)) || leg == hi;
                if near && p.phase != Phase::Holding && self.once(Id::HoldAhead) {
                    let e = fly::hold_entry(ac.trk_deg, h.inbound_true, h.turn);
                    let arr = self.plan.var.map(|v| (ac.trk_deg - v).rem_euclid(360.0)).unwrap_or(ac.trk_deg);
                    self.raise(
                        Callout::new(Id::HoldAhead, Msg::new("coach.hold_ahead").with("hold", hold_msg(&h)), Priority::High, t, 60.0)
                            .why(Msg::new("coach.entry_live").arg("trk", Arg::Course(arr)).with("entry", entry_name(e)).with("how", entry_how(e, &h)))
                            .why(Msg::new("coach.entry_why"))
                            .leg(hi)
                            .show(6.0),
                    );
                }
            }
        }

        // 100 above the minimums (the stabilized approach gates come as events: approachhand.rs).
        if let (Some(_), Some(last)) = (self.thr_ft, self.last_alt) {
            if p.phase == Phase::Final && !self.went_around {
                let m = self.minimums;
                let at = m.ft + 100.0;
                if last > at && ac.alt_ft <= at && self.once(Id::HundredAbove) {
                    let c = Callout::new(Id::HundredAbove, Msg::new("coach.hundred_above").with("kind", minimums_name(&m)).arg("ft", ft(m.ft)), Priority::High, t, 6.0).why_opt(default_note(&m, self.plan.generated)).approach().show(2.0);
                    self.raise(c);
                }
            }
        }

        if self.hand_flown {
            self.prompts(k);
            let on = deviations(&self.plan, &self.schedule, p, &ac, 1.0);
            let still = deviations(&self.plan, &self.schedule, p, &ac, DEV_CLEAR);
            if let Some((d, _again)) = self.devs.update(t, &on, &still) {
                let urgent = matches!(d.kind, DevKind::BelowFloor | DevKind::BelowPath);
                let pr = if urgent { Priority::Urgent } else { Priority::High };
                self.raise(Callout::new(Id::Deviation(d.kind), deviation_msg(&d), pr, t, 8.0).show(2.5));
            }
        }
    }

    /// The pilot flying: what to do next, as the flight comes to it: down to
    /// the next altitude, slower and configured as the schedule asks, the turns
    /// on the missed approach and round the hold.
    fn prompts(&mut self, k: &Tick) {
        let (p, ac, t) = (k.progress, k.ac, k.t);
        let s = self.schedule.clone();
        let approach = matches!(p.phase, Phase::Inbound | Phase::Final);
        let mut now: Vec<Msg> = Vec::new();
        // down: the target dropped (said once per altitude).
        if approach && p.target_ft < ac.alt_ft - 200.0 && self.said_alt.is_none_or(|a| (a - p.target_ft).abs() > 50.0) {
            self.said_alt = Some(p.target_ft);
            let fix = p.window.next.as_ref().map(|n| n.fix.clone());
            now.push(match (fix, p.window.next.as_ref()) {
                (Some(f), Some(n)) if (n.rule.target() - p.target_ft).abs() < 1.0 => Msg::new("coach.now_descend").with("alt", alt_msg(n.rule)).arg("fix", ident(&f)),
                _ => Msg::new("coach.cl_descend").arg("alt", ft(p.target_ft)),
            });
        }
        if approach && (p.target_ft - ac.alt_ft).abs() < 100.0 {
            self.said_alt = Some(p.target_ft);
        }
        // slower: the speed to fly dropped by 10 kt or more since last said.
        let went = matches!(p.phase, Phase::GoAround | Phase::Missed | Phase::Holding);
        if p.phase != Phase::GoAround {
            match self.said_kt {
                Some(kt) if p.target_kt < kt - 9.0 && ac.ias_kt > p.target_kt + 5.0 => {
                    self.said_kt = Some(p.target_kt);
                    now.push(Msg::new("coach.cl_slow").arg("kt", Arg::Kt(p.target_kt)));
                }
                Some(kt) if p.target_kt > kt + 9.0 => self.said_kt = Some(p.target_kt),
                None => self.said_kt = Some(p.target_kt),
                _ => {}
            }
        }
        // the flaps and gear the schedule wants, once each change (after the go-around: the climb card first).
        if !(went && p.phase == Phase::GoAround) {
            if p.want_flaps != ac.flaps && self.said_cfg.0 != Some(p.want_flaps) {
                self.said_cfg.0 = Some(p.want_flaps);
                now.push(flaps_msg(&s, p.want_flaps));
            }
            if s.retractable_gear && p.want_gear != ac.gear_down && self.said_cfg.1 != Some(p.want_gear) {
                self.said_cfg.1 = Some(p.want_gear);
                now.push(Msg::new(if p.want_gear { "coach.gear_down" } else { "coach.gear_up" }));
            }
        }
        if p.want_flaps == ac.flaps {
            self.said_cfg.0 = Some(ac.flaps);
        }
        if p.want_gear == ac.gear_down {
            self.said_cfg.1 = Some(ac.gear_down);
        }
        if !now.is_empty() {
            self.raise(Callout::new(Id::Prompt, Msg::new("coach.clauses").arg("what", Arg::Sentence(now)), Priority::High, t, 12.0).show(3.0));
        }
        // the turns on the missed approach and round the hold, where no fix card says them.
        if went && p.phase != Phase::GoAround {
            if let Some(want) = p.want_trk {
                let off = (want - ac.trk_deg + 540.0).rem_euclid(360.0) - 180.0;
                let new_turn = self.said_trk.is_none_or(|(w, at)| ((want - w + 540.0).rem_euclid(360.0) - 180.0).abs() > 45.0 && t - at > 15.0);
                if off.abs() > 30.0 && new_turn {
                    self.said_trk = Some((want, t));
                    let turn = p.turn.filter(|t| *t != Turn::Either).unwrap_or(if off > 0.0 { Turn::Right } else { Turn::Left });
                    let crs = self.plan.var.map(|v| (want - v).rem_euclid(360.0)).unwrap_or(want);
                    let what = vec![Msg::new("coach.cl_turn").with("dir", dir(turn)), Msg::new("coach.cl_heading").arg("crs", Arg::Course(crs.round()))];
                    self.raise(Callout::new(Id::Turn, Msg::new("coach.clauses").arg("what", Arg::Sentence(what)), Priority::High, t, 10.0).show(2.5));
                }
            }
        }
    }

    /// A stabilized approach gate (FSF ALAR Briefing Note 7.1): what the instructor found there.
    fn gate(&self, gate: u32, ias_kt: f64, vs_fpm: f64, unstable: &[Unstable], t: f64) -> Callout {
        let bad: Vec<Msg> = unstable.iter().map(unstable_msg).collect();
        let h = Arg::Ft(gate as f64);
        let c = if bad.is_empty() {
            // ("on the path" only where there is one to be held to: `guided_path`)
            let path = guided_path(&self.plan).then(|| Msg::new("coach.st_path"));
            let ok: Vec<Msg> = path.into_iter().chain([Msg::new("coach.st_speed").arg("kt", Arg::Kt(ias_kt)), Msg::new("coach.st_config"), Msg::new("coach.st_sink").arg("fpm", Arg::Fpm((-vs_fpm).max(0.0)))]).collect();
            Callout::new(Id::Gate(gate), Msg::new("coach.gate_ok").arg("h", h).arg("what", Arg::Sentence(ok)), Priority::High, t, 12.0)
        } else {
            Callout::new(Id::Gate(gate), Msg::new("coach.gate_bad").arg("h", h).arg("what", Arg::Sentence(bad)), Priority::High, t, 12.0).why(Msg::new("coach.gate_bad_why"))
        };
        c.why(Msg::new(if gate == 1000 { "coach.gate_why_1000" } else { "coach.gate_why_500" })).approach().show(4.0)
    }
}

trait RoundTo {
    fn round_to(self, step: f64) -> f64;
}

impl RoundTo for f64 {
    fn round_to(self, step: f64) -> f64 {
        (self / step).round() * step
    }
}

// ---------------------------------------------------------------- in the game

const KT: f64 = 1852.0 / 3600.0;

/// The aircraft as the coach sees it.
pub fn aircraft_of(p: &crate::plane::Plane) -> Aircraft {
    let s = crate::autopilot::State::of(p);
    Aircraft { alt_ft: s.alt / 0.3048, ias_kt: s.ias / KT, gs_kt: s.gs / KT, vs_fpm: s.vs * 196.85, trk_deg: s.trk, flaps: p.flap_set, gear_down: p.gear_down, on_ground: p.on_ground }
}

/// A callout on its way from the voice: dropped if it comes late or once its card has gone.
pub(crate) struct Speaking {
    rx: crossbeam_channel::Receiver<Result<crate::atc::tts::Speech, String>>,
    since: std::time::Instant,
    id: Id,
    t: f64,
}

/// Later than this, a voice is dropped: the card says it.
const VOICE_LATE: std::time::Duration = std::time::Duration::from_secs(6);

impl crate::Game {
    /// One frame of the coach: what the flight did, the card for it, and its voice.
    pub(crate) fn coach_frame(&mut self) {
        use crate::atc::tts::{Tts, COACH_VOICE};
        let speak = self.sound_on && self.atc_voices && self.audio.is_some() && i18n::locale() == "en" && Tts::available();
        let Some(ses) = self.trainer.as_mut() else { return };
        if !ses.active && ses.stopped_at.is_none() {
            ses.stopped_at = Some(self.time);
        }
        // (its clock runs on once it has stopped flying, for the cards to go)
        let t = ses.flyer.time() + ses.stopped_at.map_or(0.0, |at| (self.time - at).max(0.0));
        let ac = aircraft_of(&self.plane);
        let progress = ses.flyer.progress();
        ses.coach.step(&Tick { t, progress: &progress, events: ses.flyer.events(), ac });
        // (a video being made: the voice waited for, to land on its frame: approachvideo.rs)
        if self.video.is_some() {
            if let Some(c) = ses.coach.take_fresh() {
                self.video_speak(&c);
            }
            return;
        }
        if let Some(c) = ses.coach.take_fresh() {
            // (said in English only: the voices are English ones)
            ses.speech = speak.then(|| Speaking { rx: Tts::get().say(&c.spoken(), COACH_VOICE, 1.0), since: std::time::Instant::now(), id: c.id, t: c.t });
        }
        let Some(sp) = &ses.speech else { return };
        match sp.rx.try_recv() {
            Ok(Ok(s)) => {
                let current = ses.coach.current().is_some_and(|(c, _)| c.id == sp.id && c.t == sp.t);
                if let (true, Some(a)) = (current, self.audio.as_ref()) {
                    a.radio(crate::audio::radio::Transmission::intercom(s.samples.to_vec(), s.rate, 7));
                }
                ses.speech = None;
            }
            Ok(Err(_)) | Err(crossbeam_channel::TryRecvError::Disconnected) => ses.speech = None,
            Err(crossbeam_channel::TryRecvError::Empty) if sp.since.elapsed() > VOICE_LATE => ses.speech = None,
            Err(crossbeam_channel::TryRecvError::Empty) => {}
        }
    }

    /// The pilot's minimums from the plate (feet MSL), or none for the trainer's default.
    /// False once the minimums have been reached: they stay as they were.
    pub(crate) fn trainer_set_minimums(&mut self, ft: Option<f64>) -> bool {
        let Some(ses) = self.trainer.as_mut() else { return false };
        if !ses.flyer.set_minimums(ft) {
            return false;
        }
        ses.coach.set_minimums(ses.flyer.minimums);
        ses.min_edit = ses.flyer.minimums.ft;
        true
    }

    /// The coach's card, top right: what to do now and why.
    pub(crate) fn coach_card(&mut self, ctx: &egui::Context) {
        use crate::{flightui, menu};
        use egui::{Color32, RichText};
        let Some(ses) = self.trainer.as_ref() else { return };
        let Some((c, age)) = ses.coach.current() else { return };
        let top = if self.hud_on() { flightui::right_top(ctx) } else { 24.0 };
        let (head, why) = (c.text(), c.why_text());
        let col = match c.priority {
            Priority::Urgent => menu::ACCENT,
            Priority::High => Color32::WHITE,
            _ => menu::TEXT,
        };
        let fade = (age / 0.3).clamp(0.0, 1.0) as f32;
        egui::Area::new(egui::Id::unique("coach_card")).anchor(egui::Align2::RIGHT_TOP, [-14.0, top]).interactable(false).show(ctx, |ui| {
            ui.multiply_opacity(fade);
            flightui::panel(ui, flightui::glass().inner_margin(egui::Margin::symmetric(16, 12)), |ui| {
                ui.set_width(340.0);
                ui.spacing_mut().item_spacing.y = 4.0;
                ui.label(RichText::new(crate::i18n::tr("coach.ui_coach")).font(menu::semibold(12.0)).color(flightui::SOFT));
                ui.add(egui::Label::new(RichText::new(head).font(menu::medium(16.0)).color(col)).wrap());
                for w in why {
                    ui.add(egui::Label::new(RichText::new(w).font(menu::caption()).color(menu::DIM)).wrap());
                }
            });
        });
        ctx.request_repaint();
    }

    /// The briefing in the pause menu, a page at a time, with the minimums to
    /// enter on its minimums page. True: fly (back to the flight).
    pub(crate) fn briefing_panel(&mut self, ui: &mut egui::Ui) -> bool {
        use crate::menu;
        use egui::{Color32, RichText};
        let mut fly = false;
        let mut plate = false;
        let mut set: Option<Option<f64>> = None;
        let Some(ses) = self.trainer.as_mut() else { return false };
        let pages = ses.coach.briefing();
        let n = pages.len();
        ses.brief_page = ses.brief_page.min(n.saturating_sub(1));
        let page = &pages[ses.brief_page];
        ui.horizontal(|ui| {
            ui.label(RichText::new(page.title.text()).font(menu::page_title()).color(Color32::WHITE));
            menu::at_right(ui, "brief_page_n", |ui| {
                ui.label(RichText::new(crate::i18n::tr_args("coach.ui_page", &[("n", &(ses.brief_page + 1)), ("of", &n)])).font(menu::label()).color(menu::DIM));
            });
        });
        ui.label(RichText::new(ses.flyer.plan.title.clone() + " · " + &ses.flyer.plan.airport).font(menu::caption()).color(menu::DIM));
        ui.add_space(10.0);
        let foot = 120.0;
        egui::ScrollArea::vertical().auto_shrink([false, true]).max_height((ui.available_height() - foot).max(120.0)).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 7.0;
            for l in &page.lines {
                let (font, col) = match l.kind {
                    LineKind::Item => (menu::body(), menu::TEXT),
                    LineKind::Note => (menu::caption(), menu::DIM),
                    LineKind::Warning => (menu::body(), menu::ACCENT),
                };
                ui.add(egui::Label::new(RichText::new(l.msg.text()).font(font).color(col)).wrap());
            }
            if page.id == PageId::Minimums {
                ui.add_space(8.0);
                if ses.flyer.minimums_called() {
                    ui.label(RichText::new(crate::i18n::tr("coach.ui_locked")).font(menu::caption()).color(menu::DIM));
                } else {
                    ui.label(RichText::new(crate::i18n::tr("coach.ui_minimums")).font(menu::label()).color(menu::TEXT));
                    ui.horizontal(|ui| {
                        ui.add(egui::DragValue::new(&mut ses.min_edit).range(-1000.0..=20000.0).speed(10.0).suffix(" ft"));
                        if menu::button(ui, crate::i18n::tr("coach.ui_apply")).clicked() {
                            set = Some(Some(ses.min_edit.round()));
                        }
                        if menu::button(ui, crate::i18n::tr("coach.ui_clear")).clicked() {
                            set = Some(None);
                        }
                    });
                }
            }
        });
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            if ses.brief_page > 0 && menu::button(ui, crate::i18n::tr("coach.ui_back")).clicked() {
                ses.brief_page -= 1;
            }
            if ses.brief_page + 1 < n && menu::button(ui, crate::i18n::tr("coach.ui_next")).clicked() {
                ses.brief_page += 1;
            }
            if menu::button(ui, crate::i18n::tr("coach.ui_fly")).clicked() {
                fly = true;
            }
            // the plate itself, where there is one.
            if !ses.flyer.plan.generated && menu::button(ui, crate::i18n::tr("trainer.plate")).clicked() {
                plate = true;
            }
        });
        if plate {
            self.plate_open_chosen();
        }
        if let Some(m) = set {
            self.trainer_set_minimums(m);
        }
        fly
    }
}

// ---------------------------------------------------------------- tests

#[cfg(test)]
mod tests {
    use super::*;
    use crate::approachfly::tests::{fly_with, Case};
    use crate::approachfly::{Ending, Flyer};
    use crate::plane::Plane;

    fn schedule(key: &str) -> Schedule {
        let spec = crate::aircraft::by_key(key).unwrap();
        Schedule::for_aircraft(&Plane::spawn(spec, 0.6, -2.1, 1000.0, 0.0, spec.approach.0 * 1.6))
    }

    fn plan(apt: &str, app: &str, trans: Option<&str>, s: &Schedule) -> ApproachPlan {
        let gs = s.approach_kt * 1.25;
        crate::approachplan::build_with(apt, app, trans, crate::approachplan::Options { ground_speed_kt: gs, ..Default::default() }).unwrap()
    }

    /// The briefing as text, a line per line, pages headed.
    fn brief_text(p: &ApproachPlan, s: &Schedule, entered: Option<f64>) -> (Vec<BriefPage>, String) {
        let m = fly::minimums_for(p, entered);
        let pages = briefing_pages(p, s, &m, false);
        let mut out = String::new();
        for pg in &pages {
            out += &format!("== {}\n", pg.title.text());
            for l in &pg.lines {
                out += &format!("{} {}\n", match l.kind { LineKind::Item => " ", LineKind::Note => "~", LineKind::Warning => "!" }, l.msg.text());
            }
        }
        (pages, out)
    }

    /// Every line asked for is in the briefing, on its page, in the order given.
    fn has_in_order(t: &str, page: &str, want: &[&str]) {
        let body = t.split("== ").find(|p| p.starts_with(page)).unwrap_or_else(|| panic!("no page {page} in\n{t}"));
        let mut from = 0;
        for w in want {
            let at = body[from..].find(w).unwrap_or_else(|| panic!("{page}: no {w:?} after {from} in\n{body}"));
            from += at + w.len();
        }
    }

    /// The four briefings against their plates (KSFO ILS 28R, KMRY RNAV (GPS) Y 28L, KCCR VOR
    /// 19R, all cycle 2612) and the generated EBBR one: what each says, in the plate's order.
    #[test]
    fn briefings_follow_the_plates() {
        let s = schedule("c172");
        let pages = ["The procedure", "Navaid, course and runway", "Plan view", "Final approach", "Minimums", "Missed approach", "Aircraft speeds"];
        let text = |apt: &str, app: &str, tr: Option<&str>, entered: Option<f64>| {
            let p = plan(apt, app, tr, &s);
            let (pg, t) = brief_text(&p, &s, entered);
            println!("######## {apt} {app} {entered:?}\n{t}");
            assert_eq!(pg.iter().map(|p| p.title.text()).collect::<Vec<_>>(), pages, "{apt} {app}: pages in the plate's order");
            assert!(!t.contains('{'), "{apt} {app}: unfilled\n{t}");
            t
        };
        // what every one says: not for navigation, no ATC, the speeds' source, the FSF gates.
        let common = |t: &str| {
            has_in_order(t, "The procedure", &["For simulation training only, not for navigation.", "ATC is not simulated during the trainer"]);
            has_in_order(t, "Aircraft speeds", &["Cessna 172RG Pilot's Operating Handbook (1981)", "blueskyaviation.cz", "Not in the handbook, so estimated", "Final approach: flaps 30°, 65 kt (VREF 60 kt)", "Holding speed 100 kt", "Flight Safety Foundation, ALAR Briefing Note 7.1."]);
            has_in_order(t, "Minimums", &["Approach category A: VREF 60 kt (an estimate)", "14 CFR 97.3"]);
        };

        let t = text("KSFO", "I28R", Some("ARCHI"), None);
        common(&t);
        has_in_order(&t, "The procedure", &["ILS RWY 28R, San Francisco International Airport (KSFO)", "Transition: ARCHI", "From the FAA CIFP, cycle 2612: effective 2026-11-26 to 2026-12-24"]);
        has_in_order(&t, "Navaid", &["Localizer I-GWQ, 111.7 MHz", "Final approach course 284° magnetic, as charted", "Runway 28R, threshold elevation 13 ft", "Approach: 128.325 MHz", "Frequencies from the simulator's table, not the plate's: check the plate."]);
        has_in_order(&t, "Plan view", &["Courses are magnetic, as charted", "ARCHI (IAF): at 7000 ft", "ZILED: 260°, 3.9 NM, at or above 6000 ft", "GIRRR: 260°, 3.3 NM, at or above 5000 ft", "DUMBA: 260°, 3.3 NM, at or above 4000 ft", "CEPIN (IF/FACF): 284°, 4.2 NM, at or above 3000 ft, glide slope intercept altitude 1800 ft", "AXMUL (FAF): 284°, 4.6 NM, at or above 1800 ft"]);
        has_in_order(&t, "Final approach", &["Final approach fix AXMUL: at or above 1800 ft", "ILS glide slope 3.00°", "Threshold crossing height 55 ft"]);
        has_in_order(&t, "Minimums", &["Minimums are not in the navigation data", "the DA from the", "None entered: the trainer uses DA 213 ft, 200 ft above the threshold. That is a trainer default, not the published minimum: read the plate."]);
        has_in_order(&t, "Missed approach", &["starts at the decision altitude", "1. Climb to 3000 ft, on course 281° (SFO), to VIKYU", "2. Hold at VIKYU, inbound 281°, right turns, 1 min legs, at or above 3000 ft", "Missed approach altitude: 3000 ft", "Arriving at the hold on 281°: a direct entry.", "AIM 5-3-8", "Go-around: full power, pitch up for 55 kt, flaps 20°"]);

        let t = text("KMRY", "R28LY", Some("SNS"), None);
        common(&t);
        has_in_order(&t, "The procedure", &["RNAV (GPS) Y RWY 28L, Monterey Regional Airport (KMRY)", "Transition: SNS", "cycle 2612"]);
        has_in_order(&t, "Navaid", &["GPS (RNAV)", "WAAS channel 61237, reference path W28A", "Final approach course 261° magnetic, as charted", "Runway 28L, threshold elevation 255 ft"]);
        has_in_order(&t, "Plan view", &["SNS:", "HIXAR: 146°, 5.2 NM, at or above 5100 ft", "HIXAR (IAF/FACF): hold in lieu of a procedure turn: hold at HIXAR, inbound 235°, left turns, 5.0 NM legs, at or above 5100 ft", "IGEYO (FAF): 235°, 3.1 NM, at or above 4100 ft"]);
        has_in_order(&t, "Final approach", &["Final approach fix IGEYO: at or above 4100 ft", "Advisory descent angle 3.60°", "Threshold crossing height 47 ft", "No lower than the MDA", "Step-down fix HUGON: at or above 3200 ft", "Step-down fix INICU: at or above 1740 ft", "Missed approach point UTUYA"]);
        has_in_order(&t, "Minimums", &["the MDA, if you fly", "None entered: the trainer uses MDA 455 ft"]);
        assert!(!t.contains("the DA from the"), "an LP and LNAV approach has no DA");
        has_in_order(&t, "Missed approach", &["starts at the missed approach point", "1. Climb to 657 ft (the data's own climb, not printed on the plate), on course 261°", "2. Turn right, direct SNS, climb to 6000 ft", "3. Hold at SNS, inbound 084°, left turns, 5.0 NM legs, at or above 6000 ft", "Missed approach altitude: 6000 ft"]);

        let t = text("KCCR", "S19R", Some("COLLI"), None);
        common(&t);
        has_in_order(&t, "The procedure", &["VOR RWY 19R, Buchanan Field (KCCR)", "Transition: COLLI", "cycle 2612"]);
        has_in_order(&t, "Navaid", &["VOR CCR, 117.0 MHz", "Frequency from the simulator's table; check the plate.", "Final approach course 172° magnetic, as charted", "Runway 19R, threshold elevation 22 ft"]);
        has_in_order(&t, "Plan view", &["COLLI:", "CCR: 352°, 11.1 NM, at or above 4000 ft", "CCR (IAF): procedure turn, outbound 056°, turning left, within 10.0 NM, at or above 2600 ft", "FAWNE (FACF):", "at or above 2500 ft", "HUKVI: 191°, 4.5 NM, at or above 1500 ft", "CCR (FAF): 191°, 4.0 NM, at or above 1100 ft"]);
        has_in_order(&t, "Final approach", &["Final approach fix CCR: at or above 1100 ft", "Advisory descent angle 3.10°", "Threshold crossing height 40 ft", "Missed approach point: RW19R"]);
        has_in_order(&t, "Missed approach", &["1. Climb to 426 ft (the data's own climb, not printed on the plate), on course 172°", "2. Turn right, direct CCR", "3. Climb to 3000 ft, on course 044° (CCR), to REJOY", "4. Hold at REJOY, inbound 224°, right turns, 1 min legs, at or above 3000 ft", "Arriving at the hold on 044°: a parallel entry."]);

        let t = text("EBBR", "G25L", None, None);
        common(&t);
        has_in_order(&t, "The procedure", &["RNAV RWY 25L, Brussels Airport (EBBR)", "Generated by the simulator: not a published procedure. There is no plate for it."]);
        has_in_order(&t, "Navaid", &["Final approach course 250° true: a generated procedure has no charted magnetic course", "from the simulator's airport data", "not from a chart: check the published charts."]);
        has_in_order(&t, "Plan view", &["Courses are true", "IF25L (IF): at or above 3200 ft", "FF25L (FAF): 250°, 5.0 NM, at 1800 ft"]);
        has_in_order(&t, "Final approach", &["The generated procedure's path, 3.00°", "Threshold crossing height 50 ft (the generated procedure's)"]);
        has_in_order(&t, "Minimums", &["A generated procedure has no published minimums", "None entered: the trainer uses MDA 375 ft, 200 ft above the threshold, its own default."]);
        has_in_order(&t, "Missed approach", &["A generated missed approach: the simulator's, not a published one."]);
        for never in ["CIFP, cycle", "as charted", "° magnetic", "read the plate", "check the plate"] {
            assert!(!t.contains(never), "generated, yet {never:?}:\n{t}");
        }

        // entered from the plate: no default, the height above the threshold.
        let t = text("KSFO", "I28R", Some("ARCHI"), Some(213.0));
        has_in_order(&t, "Minimums", &["Entered: DA 213 ft, 200 ft above the threshold"]);
        assert!(!t.contains("None entered") && !t.contains("trainer default"));
    }

    /// The placeholders of a template, sorted, once each.
    fn placeholders(tpl: &str) -> Vec<String> {
        let mut v: Vec<String> = Vec::new();
        let mut rest = tpl;
        while let Some(i) = rest.find('{') {
            if rest[i + 1..].starts_with('{') {
                rest = &rest[i + 2..];
                continue;
            }
            let Some(e) = rest[i..].find('}') else { break };
            v.push(rest[i + 1..i + e].split(':').next().unwrap().to_string());
            rest = &rest[i + e + 1..];
        }
        v.sort();
        v.dedup();
        v
    }

    fn catalogue(src: &str) -> std::collections::HashMap<String, String> {
        let (keys, errs) = crate::i18n::parse_lng(src);
        assert!(errs.is_empty(), "{errs:?}");
        keys.into_iter().collect()
    }

    fn english() -> std::collections::HashMap<String, String> {
        catalogue(include_str!("../assets/locales/eng.lng"))
    }

    /// A message and every message inside it give exactly the arguments their english templates ask for.
    fn check_args(m: &Msg, en: &std::collections::HashMap<String, String>, what: &str) {
        let tpl = en.get(m.key).unwrap_or_else(|| panic!("{what}: no {} in eng.lng", m.key));
        let mut given: Vec<String> = m.args.iter().map(|(k, _)| k.to_string()).collect();
        given.sort();
        assert_eq!(given, placeholders(tpl), "{what}: {} ({tpl:?}) given {:?}", m.key, given);
        for (_, a) in &m.args {
            match a {
                Arg::Msg(m) => check_args(m, en, what),
                Arg::Clauses(v) | Arg::Sentence(v) => v.iter().for_each(|m| check_args(m, en, what)),
                _ => {}
            }
        }
    }

    /// The words of a spoken line the voices would spell out letter by letter for want of them
    /// in the lexicon (assets/mkatclex.py), split as the lexicon splits them. Numbers, lone
    /// letters and words in capitals (MDA, ATC: meant to be spelled) are not wanted there.
    fn unknown_words(text: &str) -> Vec<String> {
        let lex = crate::atc::lexicon::Lexicon::get();
        let mut out = Vec::new();
        for w in text.split(|c: char| !(c.is_alphanumeric() || c == '\'')) {
            let w = w.trim_matches('\'');
            if w.chars().count() < 2 || w.chars().any(|c| c.is_ascii_digit()) || w.chars().all(|c| c.is_uppercase()) {
                continue;
            }
            if !lex.knows(w) {
                out.push(w.to_string());
            }
        }
        out
    }

    /// Every coach key the code names is in english and french with the same placeholders, and
    /// every briefing gives each template exactly its arguments (the coached flights check theirs).
    #[test]
    fn locale_keys_and_arguments() {
        let en = english();
        let fr = catalogue(include_str!("../assets/locales/fr.lng"));
        let sources = [include_str!("approachcoach.rs"), include_str!("game/pages.rs"), include_str!("menu.rs")];
        let mut named: Vec<&str> = Vec::new();
        for src in sources {
            let mut rest = src;
            while let Some(i) = rest.find("\"coach.") {
                let tail = &rest[i + 1..];
                let e = tail.find('"').unwrap();
                let key = &tail[..e];
                // (a key named in this test's own text, or a prefix, ends in a dot)
                if !key.ends_with('.') && key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'.') {
                    named.push(key);
                }
                rest = &tail[e..];
            }
        }
        named.sort();
        named.dedup();
        assert!(named.len() > 200, "{}", named.len());
        for k in &named {
            let e = en.get(*k).unwrap_or_else(|| panic!("{k} not in eng.lng"));
            let f = fr.get(*k).unwrap_or_else(|| panic!("{k} not in fr.lng"));
            assert_eq!(placeholders(e), placeholders(f), "{k}: eng {e:?}, fr {f:?}");
        }
        // every word of every english coach line is in the voices' lexicon: none spelled out.
        let mut unknown: Vec<String> = en.iter().filter(|(k, _)| k.starts_with("coach.")).flat_map(|(_, v)| unknown_words(&v.split('{').map(|p| p.split_once('}').map_or(p, |(_, r)| r)).collect::<Vec<_>>().join(" "))).collect();
        unknown.sort();
        unknown.dedup();
        assert!(unknown.is_empty(), "not in assets/atc_lexicon.tsv.gz (run assets/mkatclex.py): {unknown:?}");
        // and no coach key is left in the files that the code never names.
        let unused: Vec<&String> = en.keys().filter(|k| k.starts_with("coach.") && !named.contains(&k.as_str())).collect();
        assert!(unused.is_empty(), "coach keys nothing names: {unused:?}");

        for key in ["c172", "b747", "fa18"] {
            let s = schedule(key);
            for (apt, app, tr) in [("KSFO", "I28R", Some("ARCHI")), ("KMRY", "R28LY", Some("SNS")), ("KCCR", "S19R", Some("COLLI")), ("EBBR", "G25L", None)] {
                let p = plan(apt, app, tr, &s);
                for entered in [None, Some(500.0)] {
                    let (pages, _) = brief_text(&p, &s, entered);
                    for pg in &pages {
                        check_args(&pg.title, &en, &format!("{key} {apt} {app}"));
                        for l in &pg.lines {
                            check_args(&l.msg, &en, &format!("{key} {apt} {app}"));
                            assert!(!l.msg.spoken().contains('{'), "{key} {apt} {app}: {}", l.msg.spoken());
                        }
                    }
                }
            }
        }
    }

    /// A flight with the coach riding along, looking every tenth of a second.
    struct Coached {
        name: String,
        fl: Flyer,
        coach: Coach,
        max_queue: usize,
        legs: Vec<usize>,
    }

    fn coached(c: Case, secs: f64) -> Coached {
        let mut coach: Option<Coach> = None;
        let mut max_queue = 0;
        let mut legs: Vec<usize> = Vec::new();
        let run = fly_with(c, secs, |fl, p| {
            let co = coach.get_or_insert_with(|| Coach::new(&fl.plan, &fl.schedule, fl.minimums));
            let prog = fl.progress();
            if legs.last() != Some(&prog.leg) {
                legs.push(prog.leg);
            }
            co.step(&Tick { t: fl.time(), progress: &prog, events: fl.events(), ac: aircraft_of(p) });
            max_queue = max_queue.max(co.queued().len());
        });
        let mut coach = coach.unwrap();
        // the last of it: the flight's end read, the queue let run out.
        let prog = run.fl.progress();
        let mut t = run.fl.time();
        for _ in 0..400 {
            t += 0.1;
            coach.step(&Tick { t, progress: &prog, events: run.fl.events(), ac: Aircraft { alt_ft: prog.target_ft, ..Default::default() } });
            max_queue = max_queue.max(coach.queued().len());
        }
        Coached { name: run.name.clone(), fl: run.fl, coach, max_queue, legs }
    }

    fn shown_ids(c: &Coached) -> Vec<Id> {
        c.coach.log().iter().map(|s| s.callout.id).collect()
    }

    fn pos(c: &Coached, f: impl Fn(&Id) -> bool) -> Option<usize> {
        shown_ids(c).iter().position(f)
    }

    /// What every coached flight keeps to: in order, once each, nothing stale, no pile-up.
    fn check_coach(c: &Coached) {
        let log = c.coach.log();
        let en = english();
        println!("{}: {} callouts shown, queue at most {}", c.name, log.len(), c.max_queue);
        for s in log {
            println!("  {:6.1} (raised {:6.1}) leg {:2} {:?} {:?}: {}", s.shown_t, s.callout.t, s.leg, s.callout.priority, s.callout.id, s.text);
            println!("         said: {}", s.spoken);
        }
        for ch in c.coach.chapters() {
            println!("  chapter {:6.1} {}", ch.t, ch.title.text());
        }
        assert!(c.max_queue <= QUEUE_MAX, "{}: the queue grew to {}", c.name, c.max_queue);
        assert_eq!(log.first().map(|s| s.callout.id), Some(Id::Start), "{}: starts with the start", c.name);
        let ga_t = c.fl.events().iter().find(|e| matches!(e.event, Event::GoAround { .. })).map(|e| e.t);
        let stale_by = |s: &Shown, t: f64, leg: usize| t > s.callout.stale_at || s.callout.until_leg.is_some_and(|l| leg > l) || s.callout.before_ga && ga_t.is_some_and(|g| t >= g);
        for (i, s) in log.iter().enumerate() {
            let what = format!("{}: {:?} at {:.1}: {}", c.name, s.callout.id, s.shown_t, s.text);
            // nothing said once it is stale.
            assert!(!stale_by(s, s.shown_t, s.leg), "stale when shown: {what}");
            assert!(s.shown_t >= s.callout.t, "shown before raised: {what}");
            assert!(!s.text.contains('{') && !s.spoken.contains('{') && !s.spoken.trim().is_empty(), "unfilled: {what} / {}", s.spoken);
            check_args(&s.callout.msg, &en, &what);
            // (a five-letter fix's name is said as a word, which only a phonemiser could read: the
            // lexicon spells it out, ARCHI as A R C H I. Those are let be.)
            let idents: Vec<String> = s.text.split(|c: char| !c.is_alphanumeric()).filter(|w| w.len() > 4 && w.chars().all(|c| c.is_ascii_uppercase())).map(str::to_lowercase).collect();
            let unknown: Vec<String> = unknown_words(&s.spoken).into_iter().filter(|w| !idents.contains(&w.to_lowercase())).collect();
            assert!(unknown.is_empty(), "{what}: spelled out for want of {unknown:?} in the lexicon: {}", s.spoken);
            s.callout.why.iter().for_each(|w| check_args(w, &en, &what));
            if i > 0 {
                let p = &log[i - 1];
                assert!(s.shown_t >= p.shown_t, "out of order: {what}");
                // no pile-up: one card up long enough to read, unless it went stale or something urgent came.
                let gap = s.shown_t - p.shown_t;
                assert!(gap >= p.callout.min_show - 0.11 || s.callout.priority == Priority::Urgent || stale_by(p, s.shown_t, s.leg), "{what}: {gap:.1} s after {:?}", p.callout.id);
            }
        }
        // once each (the config card and the guidance card are new news each time).
        let ids = shown_ids(c);
        for id in &ids {
            if !matches!(id, Id::Config | Id::Guidance | Id::Deviation(_)) {
                assert_eq!(ids.iter().filter(|j| *j == id).count(), 1, "{}: {id:?} shown twice", c.name);
            }
        }
        // every fix crossed on the approach called, before it or at it.
        let plan = &c.fl.plan;
        let mut uncalled = Vec::new();
        for e in c.fl.events() {
            let Event::FixCrossed { leg, fix, .. } = &e.event else { continue };
            let l = &plan.legs[*leg];
            if matches!(l.segment, Segment::Missed | Segment::Hold) || Some(*leg) == plan.final_app.map || l.roles.contains(&Role::Runway) || ga_t.is_some_and(|g| e.t >= g) {
                continue;
            }
            if !ids.iter().any(|i| *i == Id::AtFix(*leg) || *i == Id::FixAhead(*leg)) {
                uncalled.push(format!("{fix} (leg {leg})"));
            }
        }
        assert!(uncalled.is_empty(), "{}: never called: {uncalled:?}", c.name);
        // every constraint ahead on the approach was called with its altitude.
        for (i, l) in plan.legs.iter().enumerate() {
            if l.alt.is_some() && c.legs.contains(&i) && !matches!(l.segment, Segment::Missed | Segment::Hold) && !matches!(l.shape, Shape::Hold(_) | Shape::ProcedureTurn { .. }) && Some(i) != plan.final_app.map && i > 0 {
                let said = log.iter().any(|s| s.callout.id == Id::FixAhead(i) || s.callout.id == Id::AtFix(i - 1));
                assert!(said, "{}: the restriction at {:?} (leg {i}) never said", c.name, l.fix);
            }
        }
    }

    /// What the coach says of the vertical guidance on the final: the glide slope captured only
    /// where the autopilot captured it, and no glide slope at all on an approach without one.
    fn guidance(c: &Coached) -> Vec<&'static str> {
        let keys: Vec<&'static str> = c.coach.log().iter().filter(|s| s.callout.id == Id::Guidance).map(|s| s.callout.msg.key).collect();
        let captured = c.fl.events().iter().any(|e| e.event == Event::GlideslopeCaptured);
        assert_eq!(keys.contains(&"coach.gs_captured"), captured, "{}: {keys:?}", c.name);
        if c.fl.plan.vertical != VerticalGuidance::Glideslope {
            assert!(keys.iter().all(|k| !matches!(*k, "coach.apr_armed" | "coach.loc_captured" | "coach.gs_captured" | "coach.path_ils")), "{}: {keys:?}", c.name);
        }
        keys
    }

    fn check_landing(c: &Coached) {
        let order = [pos(c, |i| *i == Id::Gate(1000)), pos(c, |i| *i == Id::Gate(500)), pos(c, |i| *i == Id::HundredAbove), pos(c, |i| *i == Id::Minimums), pos(c, |i| *i == Id::Landing), pos(c, |i| *i == Id::Touchdown), pos(c, |i| *i == Id::Stopped)];
        println!("{}: gates, 100 above, minimums, landing, touchdown, stopped at {order:?}", c.name);
        assert!(order.iter().all(Option::is_some), "{}: missing one of {order:?}", c.name);
        assert!(order.windows(2).all(|w| w[0] < w[1]), "{}: out of order {order:?}", c.name);
        assert!(pos(c, |i| *i == Id::GoAround).is_none());
    }

    fn check_missed(c: &Coached) {
        let plan = &c.fl.plan;
        let ga = pos(c, |i| *i == Id::GoAround).unwrap_or_else(|| panic!("{}: no go-around called", c.name));
        // the minimums, if the flight got down to them: before the go-around, or with it at the DA.
        let ga_key = c.coach.log()[ga].callout.msg.key;
        if c.fl.events().iter().any(|e| matches!(e.event, Event::MinimumsReached { .. })) {
            let mins = pos(c, |i| *i == Id::Minimums);
            assert!(mins.is_some_and(|m| m < ga) || ga_key == "coach.minimums_go_around", "{}: no minimums called before the go-around", c.name);
        } else {
            assert_eq!(ga_key, "coach.go_around", "{}", c.name);
        }
        let ms = plan.missed_start.unwrap();
        // every leg of the missed approach flown, called (the first with the go-around), in order.
        let mut last = ga;
        for &l in c.legs.iter().filter(|&&l| l > ms && plan.legs[l].segment == Segment::Missed) {
            let p = pos(c, |i| *i == Id::MissedStep(l)).unwrap_or_else(|| panic!("{}: missed approach leg {l} never called", c.name));
            assert!(p > last, "{}: missed approach leg {l} out of order", c.name);
            last = p;
        }
        let ahead = pos(c, |i| *i == Id::HoldAhead).unwrap_or_else(|| panic!("{}: the hold never briefed", c.name));
        let hold_leg = missed_hold_leg(plan).unwrap().0;
        let entered = pos(c, |i| *i == Id::HoldEntered(hold_leg)).unwrap_or_else(|| panic!("{}: the hold entry never called", c.name));
        assert!(ga < ahead && ahead < entered, "{}: hold out of order", c.name);
        assert!(pos(c, |i| *i == Id::Landing).is_none() && pos(c, |i| *i == Id::Touchdown).is_none());
    }

    #[test]
    fn coaches_ksfo_ils_28r_c172_landing() {
        let c = coached(Case { apt: "KSFO", app: "I28R", trans: Some("ARCHI"), key: "c172", ending: Ending::Land, minimums: None, wind: None }, 3600.0);
        check_coach(&c);
        check_landing(&c);
        // the game's ILS: the glide slope captured at the final approach fix, said once it is.
        let keys = guidance(&c);
        assert!(keys.last() == Some(&"coach.gs_captured") && !keys.contains(&"coach.path_ils"), "{}: {keys:?}", c.name);
        // the trainer's default minimums, said to be so where they are used.
        let m = c.coach.log().iter().find(|s| s.callout.id == Id::Minimums).unwrap();
        assert!(m.callout.why.iter().any(|w| w.key == "coach.default_note"), "{}", m.text);
        assert!(c.coach.log()[0].callout.why.iter().any(|w| w.key == "coach.default_note"));
        let chapters: Vec<&str> = c.coach.chapters().iter().map(|ch| ch.title.key).collect();
        assert_eq!(chapters, ["coach.ch_start", "coach.ch_initial", "coach.ch_intermediate", "coach.ch_final", "coach.ch_landing", "coach.ch_touchdown"]);
    }

    #[test]
    fn coaches_kmry_rnav_28l_c172_missed() {
        let c = coached(Case { apt: "KMRY", app: "R28LY", trans: Some("SNS"), key: "c172", ending: Ending::Missed, minimums: None, wind: None }, 4000.0);
        check_coach(&c);
        check_missed(&c);
        guidance(&c);
    }

    #[test]
    fn coaches_kccr_vor_19r_c172_missed() {
        let c = coached(Case { apt: "KCCR", app: "S19R", trans: Some("COLLI"), key: "c172", ending: Ending::Missed, minimums: None, wind: None }, 4000.0);
        check_coach(&c);
        check_missed(&c);
        guidance(&c);
        // an MDA: levelled at, with the missed approach point to go around at.
        let m = c.coach.log().iter().find(|s| s.callout.id == Id::Minimums).unwrap();
        assert_eq!(m.callout.msg.key, "coach.at_mda");
    }

    #[test]
    fn coaches_ebbr_generated_747_landing_and_c172_missed() {
        let c = coached(Case { apt: "EBBR", app: "G25L", trans: None, key: "b747", ending: Ending::Land, minimums: None, wind: None }, 3000.0);
        check_coach(&c);
        check_landing(&c);
        let c = coached(Case { apt: "EBBR", app: "G25L", trans: None, key: "c172", ending: Ending::Missed, minimums: None, wind: None }, 3000.0);
        check_coach(&c);
        check_missed(&c);
    }

    /// An ILS the game has no glide slope for: its path flown in vertical speed, and said so.
    #[test]
    fn coaches_ksns_ils_31_without_a_glide_slope() {
        let c = coached(Case { apt: "KSNS", app: "I31", trans: Some("SNS2"), key: "bonanza", ending: Ending::Land, minimums: None, wind: Some((270.0, 10.0)) }, 4000.0);
        check_coach(&c);
        check_landing(&c);
        assert!(!c.fl.uses_ils());
        assert_eq!(guidance(&c), ["coach.path_ils"], "{}", c.name);
        let path = c.coach.log().iter().find(|s| s.callout.msg.key == "coach.path_ils").unwrap();
        assert!(path.callout.why.iter().any(|w| w.key == "coach.path_ils_vs"), "{}", path.text);
    }

    #[test]
    fn coaches_entered_minimums_without_the_default_note() {
        // the Hornet to the plate's DA, 213 ft: no "trainer default" said.
        let c = coached(Case { apt: "KSFO", app: "I28R", trans: Some("ARCHI"), key: "fa18", ending: Ending::Missed, minimums: Some(213.0), wind: None }, 3600.0);
        check_coach(&c);
        check_missed(&c);
        assert!(c.coach.log().iter().all(|s| s.callout.why.iter().all(|w| w.key != "coach.default_note")));
    }

    /// The deviations at their thresholds, the relaxed ones (hysteresis) inside them, and nothing off the approach.
    #[test]
    fn deviation_thresholds() {
        let s = schedule("c172");
        let plan = plan("KSFO", "I28R", Some("ARCHI"), &s);
        let faf = plan.final_app.faf.unwrap();
        let thr = plan.final_app.runway.as_ref().unwrap().elev_ft;
        let kt = s.approach_kt;
        let at = |leg: usize, along: f64, phase: Phase| Progress { phase, leg, segment: plan.legs[leg].segment, fix: None, to_fix_nm: None, along_nm: along, cross_nm: 0.0, window: plan.window(along), target_ft: 3000.0, target_kt: kt, path_ft: None, minimums: fly::minimums_for(&plan, None), hold_circuits: 0, want_trk: None, turn: None, want_flaps: 0, want_gear: false, speed_kt: kt, hand: true };
        let kinds = |p: &Progress, ac: &Aircraft, scale: f64| deviations(&plan, &s, p, ac, scale).iter().map(|d| d.kind).collect::<Vec<_>>();
        // an intermediate leg with a published floor.
        let mid = (0..faf).rev().find(|&i| plan.legs[i].segment == Segment::Intermediate && plan.window(plan.legs[i].along_end_nm - 0.3).floor_ft.is_some()).unwrap();
        let mut p = at(mid, plan.legs[mid].along_end_nm - 0.3, Phase::Inbound);
        let floor = p.window.floor_ft.unwrap();
        let ok = Aircraft { alt_ft: floor + 200.0, ias_kt: kt, gs_kt: kt, vs_fpm: 0.0, trk_deg: 0.0, flaps: 0, gear_down: true, on_ground: false };
        assert!(kinds(&p, &ok, 1.0).is_empty());
        // off the course: half a mile.
        p.cross_nm = -0.6;
        let d = deviations(&plan, &s, &p, &ok, 1.0);
        assert_eq!((d.len(), d[0].kind, d[0].by), (1, DevKind::OffCourse, -0.6));
        p.cross_nm = 0.4;
        assert!(kinds(&p, &ok, 1.0).is_empty());
        assert_eq!(kinds(&p, &ok, DEV_CLEAR), [DevKind::OffCourse]);
        p.cross_nm = 0.0;
        // under the floor: 30 ft.
        let low = |by: f64| Aircraft { alt_ft: floor - by, ..ok };
        assert_eq!(kinds(&p, &low(40.0), 1.0), [DevKind::BelowFloor]);
        assert!(deviations(&plan, &s, &p, &low(40.0), 1.0)[0].by > 39.0);
        assert!(kinds(&p, &low(20.0), 1.0).is_empty());
        assert_eq!(kinds(&p, &low(20.0), DEV_CLEAR), [DevKind::BelowFloor]);
        // the speed being flown: 15 kt fast, 10 kt slow.
        let at_kt = |k: f64| Aircraft { ias_kt: k, ..ok };
        assert_eq!(kinds(&p, &at_kt(kt + 16.0), 1.0), [DevKind::Fast]);
        assert!(kinds(&p, &at_kt(kt + 12.0), 1.0).is_empty());
        assert_eq!(kinds(&p, &at_kt(kt + 12.0), DEV_CLEAR), [DevKind::Fast]);
        assert_eq!(kinds(&p, &at_kt(kt - 11.0), 1.0), [DevKind::Slow]);
        // the final: by the dots, the path, the configuration.
        let gp = plan.final_app.glidepath.unwrap();
        let along = plan.legs[faf].along_end_nm + 1.0;
        let mut f = at(faf + 1, along, Phase::Final);
        assert_eq!(f.segment, Segment::Final);
        let path = gp.alt_at(along);
        f.path_ft = Some(path);
        let on = Aircraft { alt_ft: path, flaps: s.landing_flaps, gear_down: true, ias_kt: kt, ..ok };
        assert!(kinds(&f, &on, 1.0).is_empty());
        assert_eq!(kinds(&f, &Aircraft { alt_ft: path + 400.0, ..on }, 1.0), [DevKind::AbovePath]);
        assert_eq!(kinds(&f, &Aircraft { alt_ft: path - 400.0, ..on }, 1.0), [DevKind::BelowPath]);
        f.cross_nm = 0.5;
        assert_eq!(kinds(&f, &on, 1.0), [DevKind::OffCourse]);
        f.cross_nm = 0.05;
        assert!(kinds(&f, &on, 1.0).is_empty());
        f.cross_nm = 0.0;
        let low_final = Aircraft { alt_ft: thr + 900.0, flaps: 0, ..on };
        f.path_ft = Some(thr + 900.0);
        assert!(kinds(&f, &low_final, 1.0).contains(&DevKind::NotConfigured));
        assert!(!kinds(&f, &Aircraft { flaps: s.landing_flaps, ..low_final }, 1.0).contains(&DevKind::NotConfigured));
        // the hold: off its altitude by 100 ft.
        let hl = missed_hold_leg(&plan).unwrap().0;
        let mut h = at(hl, plan.legs[hl].along_start_nm, Phase::Holding);
        h.target_ft = 3000.0;
        let d = deviations(&plan, &s, &h, &Aircraft { alt_ft: 3150.0, ..ok }, 1.0);
        assert!(d.iter().any(|d| d.kind == DevKind::OffAltitude && d.by > 149.0), "{d:?}");
        assert!(!kinds(&h, &Aircraft { alt_ft: 3050.0, ..ok }, 1.0).contains(&DevKind::OffAltitude));
        // landing, on the ground, going around: nothing.
        assert!(kinds(&at(faf + 1, along, Phase::Landing), &Aircraft { alt_ft: path + 900.0, ..on }, 1.0).is_empty());
        assert!(kinds(&f, &Aircraft { on_ground: true, ias_kt: 0.0, ..on }, 1.0).is_empty());
        assert!(kinds(&at(faf + 1, along, Phase::GoAround), &Aircraft { ias_kt: 20.0, ..on }, 1.0).is_empty());
    }

    #[test]
    fn numbers_in_words() {
        // a template's own numbers and units said, its citations left to the card.
        assert_eq!(speakable("Stabilized by 1000 ft above the runway in cloud (FSF ALAR 7.1)."), "Stabilized by one thousand feet above the runway in cloud.");
        assert_eq!(speakable("Go around now (14 CFR 91.175(c)). Not in sight by {map}: go around."), "Go around now. Not in sight by {map}: go around.");
        assert_eq!(speakable("100 above: {kind} {ft}"), "one hundred above: {kind} {ft}");
        assert_eq!(speakable("{dist} m past, 2.5 NM (the plate's)"), "{dist} metres past, two point five miles (the plate's)");
        assert_eq!(words(3500), "three thousand five hundred");
        assert_eq!(words(213), "two hundred thirteen");
        assert_eq!(words(11000), "eleven thousand");
        assert_eq!(words(65), "sixty five");
        assert_eq!(Arg::Course(284.4).spoken(), "two eight four");
        assert_eq!(Arg::Course(0.2).text(), "360°");
        assert_eq!(Arg::Mhz(109.55).spoken(), "one zero nine point five five");
        assert_eq!(Arg::Mhz(134.5).text(), "134.5 MHz");
        assert_eq!(Arg::Mhz(128.325).text(), "128.325 MHz");
        assert_eq!(Arg::Nm(4.6).spoken(), "four point six miles");
        assert_eq!(Arg::Deg(3.0, 2).spoken(), "three degrees");
        assert_eq!(Arg::Deg(2.85, 2).spoken(), "two point eight five degrees");
        assert_eq!(say_idents("ILS RWY 28R"), "i l s runway two eight right");
        assert_eq!(say_idents("RW19R"), "runway one nine right");
        assert_eq!(say_idents("ARCHI"), "Archi");
    }
}
