//! The approach trainer's start screen: an airport, a runway, one of its
//! published approaches (approachplan.rs, from the FAA's CIFP) and its
//! transition, the aircraft, how the flight ends, the pilot's minimums from
//! the plate, the time and the weather; a small map of the procedure and its
//! key facts beside them; and Start. It is the Activities screen's last tab.
//!
//! The choices are remembered between runs (settings.json, `approach_trainer`),
//! the minimums by approach: they come off that approach's plate.
//!
//! [`resolve`] turns "a city or airport name and maybe a runway" into an
//! approach with the same defaults the screen picks, or the choices when the
//! words fit several airports: for the headless command and the AI copilot.

use crate::approachfly::{Ending, Mode, Setup};
use crate::approachplan::{self, ApproachPlan, RunwayGroup, Segment, Shape, Summary, VerticalGuidance};
use crate::i18n::{t, tr};
use crate::menu::{self, ACCENT, DIM, FAINT, TEXT};
use crate::{airports, Game};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense, Stroke};

/// The weather the trainer offers: the game's own presets (weather.rs).
pub const WEATHER: [&str; 6] = ["Clear", "Fair", "Hazy", "Overcast", "Windy", "Storms"];

/// How many approaches' minimums are remembered.
const MINIMUMS_KEPT: usize = 40;

// ---------------------------------------------------------------- remembered

/// The last choices, kept in settings.json.
#[derive(Clone, Debug, PartialEq)]
pub struct Prefs {
    pub airport: Option<String>,
    pub approach: Option<String>,
    /// with the approach: its transition (none: from the intermediate fix)
    pub transition: Option<String>,
    pub aircraft: Option<String>,
    pub missed: bool,
    /// "maybe": the trainer decides whether there is a go-around
    pub maybe: bool,
    /// the pilot flies (else the autopilot, and the pilot watches)
    pub hand: bool,
    /// the local hour
    pub hour: f64,
    pub weather: String,
    /// the pilot's minimums by approach ("KSFO I28R"), feet MSL, the latest last
    pub minimums: Vec<(String, f64)>,
    /// the fix gates in the world and the profile strip, in flight
    pub gates: bool,
    pub profile: bool,
}

impl Default for Prefs {
    fn default() -> Self {
        Prefs { airport: None, approach: None, transition: None, aircraft: None, missed: false, maybe: false, hand: false, hour: 12.0, weather: "Clear".into(), minimums: Vec::new(), gates: true, profile: true }
    }
}

fn min_key(apt: &str, app: &str) -> String {
    format!("{apt} {app}")
}

impl Prefs {
    pub fn from_json(j: &serde_json::Value) -> Prefs {
        let d = Prefs::default();
        let s = |k: &str| j[k].as_str().map(|s| s.trim().chars().take(16).collect::<String>()).filter(|s| !s.is_empty());
        let minimums = j["minimums"]
            .as_object()
            .map(|m| m.iter().filter_map(|(k, v)| Some((k.chars().take(24).collect(), v.as_f64().filter(|x| x.is_finite() && (-1000.0..=20000.0).contains(x))?))).collect())
            .unwrap_or_default();
        Prefs {
            airport: s("airport"),
            approach: s("approach"),
            transition: s("transition"),
            aircraft: j["aircraft"].as_str().map(|s| s.chars().take(64).collect()),
            missed: j["missed"].as_bool().unwrap_or(d.missed),
            maybe: j["maybe"].as_bool().unwrap_or(d.maybe),
            hand: j["hand"].as_bool().unwrap_or(d.hand),
            hour: j["hour"].as_f64().filter(|h| (0.0..24.0).contains(h)).unwrap_or(d.hour),
            weather: j["weather"].as_str().and_then(|w| WEATHER.iter().find(|p| p.eq_ignore_ascii_case(w))).map_or(d.weather, |w| w.to_string()),
            minimums,
            gates: j["gates"].as_bool().unwrap_or(d.gates),
            profile: j["profile"].as_bool().unwrap_or(d.profile),
        }
    }

    pub fn to_json(&self) -> serde_json::Value {
        let m: serde_json::Map<String, serde_json::Value> = self.minimums.iter().map(|(k, v)| (k.clone(), serde_json::json!(v))).collect();
        serde_json::json!({
            "airport": self.airport, "approach": self.approach, "transition": self.transition, "aircraft": self.aircraft,
            "missed": self.missed, "maybe": self.maybe, "hand": self.hand, "hour": self.hour, "weather": self.weather, "minimums": m, "gates": self.gates, "profile": self.profile,
        })
    }

    /// The minimums last entered for an approach.
    pub fn minimums_for(&self, apt: &str, app: &str) -> Option<f64> {
        let k = min_key(apt, app);
        self.minimums.iter().rev().find(|(m, _)| *m == k).map(|m| m.1)
    }

    /// Keeps a flight's choices.
    pub fn remember(&mut self, s: &Setup, aircraft: &str, weather: &str) {
        self.airport = Some(s.airport.clone());
        self.approach = Some(s.approach.clone());
        self.transition = s.transition.clone();
        self.aircraft = Some(aircraft.to_string());
        self.missed = s.ending == Ending::Missed;
        self.maybe = s.surprise.is_some();
        self.hand = s.mode == Mode::Hand;
        self.hour = s.hour.unwrap_or(self.hour);
        self.weather = weather.to_string();
        let k = min_key(&s.airport, &s.approach);
        self.minimums.retain(|(m, _)| *m != k);
        if let Some(ft) = s.minimums_ft {
            self.minimums.push((k, ft));
        }
        let n = self.minimums.len();
        if n > MINIMUMS_KEPT {
            self.minimums.drain(..n - MINIMUMS_KEPT);
        }
    }
}

// ---------------------------------------------------------------- choosing

/// How much an approach is worth picking by default: vertical guidance first, published before generated.
fn rank(s: &Summary) -> u8 {
    if s.generated {
        return 9;
    }
    match s.vertical {
        VerticalGuidance::Glideslope | VerticalGuidance::Gls => 0,
        VerticalGuidance::Lpv => 1,
        VerticalGuidance::BaroVnav => 2,
        VerticalGuidance::None => 3,
    }
}

/// The approach a group starts on: the remembered one if it is there, else the best guided.
pub fn pick_approach<'a>(group: &'a RunwayGroup, remembered: Option<&str>) -> Option<&'a Summary> {
    group.approaches.iter().find(|s| Some(s.name.as_str()) == remembered).or_else(|| group.approaches.iter().min_by_key(|s| rank(s)))
}

/// The runway group to start on: the remembered approach's, else the one with the best guided approach.
pub fn pick_group(groups: &[RunwayGroup], remembered: Option<&str>) -> Option<usize> {
    if let Some(i) = groups.iter().position(|g| g.approaches.iter().any(|s| Some(s.name.as_str()) == remembered)) {
        return Some(i);
    }
    (0..groups.len()).min_by_key(|i| groups[*i].approaches.iter().map(rank).min().unwrap_or(99))
}

/// The transition to start with: the remembered one (none included) for the remembered
/// approach, else the first initial approach fix's; none when it has none.
pub fn pick_transition(s: &Summary, remembered: Option<(&str, Option<&str>)>) -> Option<String> {
    if let Some((_, tr)) = remembered.filter(|r| r.0 == s.name) {
        match tr {
            None => return None,
            Some(t) if s.transitions.iter().any(|x| x == t) => return Some(t.to_string()),
            _ => {}
        }
    }
    s.transitions.first().cloned()
}

/// An approach found from words.
#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    pub airport: String,
    pub approach: String,
    pub transition: Option<String>,
    pub title: String,
    pub runway: Option<String>,
    pub generated: bool,
}

/// An airport the words could mean.
#[derive(Clone, Debug, PartialEq)]
pub struct AirportHit {
    pub ident: String,
    pub name: String,
    pub city: String,
    /// it has published approaches (else only the game's generated ones)
    pub published: bool,
}

/// One of an airport's approaches, as a choice to offer.
#[derive(Clone, Debug, PartialEq)]
pub struct ApproachHit {
    pub name: String,
    pub title: String,
    pub runway: Option<String>,
}

impl ApproachHit {
    fn of(s: &Summary) -> ApproachHit {
        ApproachHit { name: s.name.clone(), title: s.title.clone(), runway: s.runway.clone() }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Resolved {
    Found(Choice),
    /// Several airports fit as well as each other: one has to be chosen.
    Airports(Vec<AirportHit>),
    /// The airport has no approach to that runway: these runways have one.
    Runway { airport: String, asked: String, runways: Vec<String> },
    /// The kind of approach asked for ("RNAV") is flown to several runways: one has to be chosen.
    Approaches { airport: String, asked: String, approaches: Vec<ApproachHit> },
    /// No approach of the kind asked for (or with that ident): the airport's approaches.
    NoApproach { airport: String, asked: String, approaches: Vec<ApproachHit> },
    /// Several runways named ("KSFO 28R 28L"): one has to be chosen; the best approach to each that has one.
    Runways { airport: String, asked: Vec<String>, approaches: Vec<ApproachHit> },
    /// The words name a runway or a kind of approach but no airport ("runway 28R").
    NoPlace,
    NoAirport,
}

/// Words split into the place and what is asked of it: "San Francisco, runway 28R",
/// "KMRY RNAV 28L", "ILS 28R at SFO", "KSFO I28R".
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ask {
    /// A city, an airport's name or its code.
    pub place: String,
    /// A runway, as typed (28R, 01, 1).
    pub runway: Option<String>,
    /// More runways named after it, as typed: the words fit no one approach.
    pub more_runways: Vec<String>,
    /// The kind of approach: words its title must have (ILS, LOC, RNAV, GPS, RNP, VOR, NDB ...), and LPV.
    pub kinds: Vec<String>,
    /// The letter of RNAV (GPS) Y RWY 28L.
    pub variant: Option<char>,
    /// An approach's own ident (I28R, R28LY), checked against the airport's.
    pub ident: Option<String>,
    /// The runway part as it was typed, to say back ("RNAV 28L").
    pub said: String,
}

/// The kinds of approach that can be named, as the plates' titles write them.
const KINDS: [&str; 15] = ["ILS", "LOC", "LOCALIZER", "RNAV", "GPS", "RNP", "VOR", "DME", "NDB", "LDA", "SDF", "GLS", "TACAN", "IGS", "LPV"];
/// Words between the place and the runway that say nothing.
const FILLER: [&str; 10] = [",", "-", "APPROACH", "APP", "APCH", "AT", "TO", "INTO", "FOR", "ON"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tok {
    Rwy,
    Kind,
    Desig,
    Letter,
    Ident,
    Filler,
    Place,
}

/// "28R", "01", "9": written like a runway, one or two digits and maybe a side, whatever the number ("99"):
/// read as the runway asked for, so that a wrong one is said to be the runway, not the place.
fn runway_shaped(u: &str) -> bool {
    let d: String = u.chars().take_while(|c| c.is_ascii_digit()).collect();
    (1..=2).contains(&d.len()) && matches!(&u[d.len()..], "" | "L" | "R" | "C")
}

/// An approach's ident as the CIFP writes it: a letter, the runway's two digits, maybe its side and a letter (I28R, R28LY).
fn ident_like(u: &str) -> bool {
    let b = u.as_bytes();
    b.len() >= 3 && b[0].is_ascii_uppercase() && b[1].is_ascii_digit() && b[2].is_ascii_digit() && {
        let r = &u[3..];
        r.len() <= 2 && r.chars().all(|c| c.is_ascii_uppercase()) && (r.is_empty() || "LRC".contains(&r[..1]) || r.len() == 1)
    }
}

fn kind_word(u: &str) -> Option<&'static str> {
    let u = u.trim_matches(|c| c == '(' || c == ')');
    KINDS.iter().find(|k| **k == u).map(|k| if *k == "LOCALIZER" { "LOC" } else { k })
}

/// What each word is, the one before it read first (a letter is a variant only after a kind).
fn classify(words: &[String]) -> Vec<Tok> {
    let mut out: Vec<Tok> = Vec::new();
    for w in words {
        let u = w.to_ascii_uppercase();
        let u = u.trim_matches(|c| c == '(' || c == ')');
        let rwy_glued = ["RWY", "RW"].iter().any(|p| u.strip_prefix(p).is_some_and(runway_shaped));
        let t = if matches!(u, "RWY" | "RUNWAY" | "RW" | "RNWY") {
            Tok::Rwy
        } else if kind_word(u).is_some() {
            Tok::Kind
        } else if runway_shaped(u) || rwy_glued {
            Tok::Desig
        } else if u.len() == 1 && "WXYZ".contains(u) && out.last() == Some(&Tok::Kind) {
            Tok::Letter
        } else if ident_like(u) {
            Tok::Ident
        } else if FILLER.contains(&u) {
            Tok::Filler
        } else {
            Tok::Place
        };
        out.push(t);
    }
    out
}

/// Free words as a place and what is asked of it. The runway part is at the end
/// ("Monterey ILS 10R") or the start ("ILS 28R at San Francisco"); never the first
/// word alone, which is always the place (an airport code can look like an ident).
pub fn parse_query(text: &str) -> Ask {
    let words: Vec<String> = text.replace(',', " , ").split_whitespace().map(str::to_string).collect();
    let toks = classify(&words);
    let n = words.len();
    let telling = |r: std::ops::Range<usize>| toks[r].iter().any(|t| matches!(t, Tok::Desig | Tok::Kind | Tok::Ident));
    let mut i = n;
    while i > 1 && toks[i - 1] != Tok::Place {
        i -= 1;
    }
    let (place, part) = if i < n && telling(i..n) {
        (0..i, i..n)
    } else {
        let mut j = 0;
        while j + 1 < n && toks[j] != Tok::Place {
            j += 1;
        }
        if j > 0 && telling(0..j) { (j..n, 0..j) } else { (0..n, n..n) }
    };
    // nothing in the place that could name one ("runway 28R", "ILS"): no place, all of it asked.
    let (place, part) = if toks[place.clone()].iter().any(|t| matches!(t, Tok::Place | Tok::Ident)) { (place, part) } else { (0..0, 0..n) };
    let mut ask = ask_from(&words[part.clone()], &toks[part]);
    // the place's words, without the filler at its ends.
    let (mut a, mut b) = (place.start, place.end);
    while a < b && toks[a] == Tok::Filler {
        a += 1;
    }
    while b > a && toks[b - 1] == Tok::Filler {
        b -= 1;
    }
    ask.place = words[a..b].join(" ").replace(" ,", ",");
    ask
}

fn ask_from(words: &[String], toks: &[Tok]) -> Ask {
    let mut ask = Ask { said: words.iter().filter(|w| w.as_str() != ",").cloned().collect::<Vec<_>>().join(" "), ..Ask::default() };
    for (w, t) in words.iter().zip(toks) {
        let u = w.to_ascii_uppercase();
        let u = u.trim_matches(|c| c == '(' || c == ')');
        match t {
            Tok::Desig => {
                let r = ["RWY", "RW"].iter().find_map(|p| u.strip_prefix(p).filter(|r| runway_shaped(r))).unwrap_or(u).to_string();
                match &ask.runway {
                    None => ask.runway = Some(r),
                    Some(first) if airports::norm_ident(first) != airports::norm_ident(&r) && !ask.more_runways.contains(&r) => ask.more_runways.push(r),
                    _ => {}
                }
            }
            Tok::Kind => {
                let k = kind_word(u).unwrap_or(u).to_string();
                if !ask.kinds.contains(&k) {
                    ask.kinds.push(k);
                }
            }
            Tok::Letter => ask.variant = u.chars().next(),
            Tok::Ident => ask.ident = Some(u.to_string()),
            _ => {}
        }
    }
    ask
}

/// Whether an approach is of the kinds asked for: each a word of its title (LPV: its glidepath).
fn of_kinds(s: &Summary, kinds: &[String]) -> bool {
    let title: Vec<String> = s.title.to_ascii_uppercase().replace(['(', ')', '/', '-'], " ").split_whitespace().map(str::to_string).collect();
    kinds.iter().all(|k| if k == "LPV" { s.vertical == VerticalGuidance::Lpv } else { title.contains(k) })
}

/// How well an airport fits typed words: 0 its code, 1 the start of a code, 2 the start of its city,
/// 3 in its name or city (airports.rs `Db::search`'s order).
fn tier(a: &airports::Apt, q: &str) -> Option<u8> {
    let up = q.to_ascii_uppercase();
    if a.ident == up || (!a.iata.is_empty() && a.iata == up) {
        Some(0)
    } else if q.len() >= 3 && (a.ident.starts_with(&up) || (!a.iata.is_empty() && a.iata.starts_with(&up))) {
        Some(1)
    } else if q.len() >= 3 && a.city.to_lowercase().starts_with(q) {
        Some(2)
    } else if q.len() >= 3 && (a.name.to_lowercase().contains(q) || a.city.to_lowercase().contains(q)) {
        Some(3)
    } else {
        None
    }
}

fn published(apt: &str) -> bool {
    crate::navdata::Db::get().names(apt, 'F').iter().any(|n| !crate::navdata::is_generated(n))
}

/// The airports the words mean, best first: one when they are clear.
pub fn airports_for(query: &str) -> Vec<AirportHit> {
    let q = query.trim().to_lowercase();
    let db = airports::Db::get();
    let hit = |i: u32| {
        let a = &db.apts[i as usize];
        AirportHit { ident: a.ident.clone(), name: a.name.clone(), city: a.city.clone(), published: published(&a.ident) }
    };
    if let Some(i) = db.find(&q) {
        if tier(&db.apts[i as usize], &q) == Some(0) {
            return vec![hit(i)];
        }
    }
    let hits = db.search(&q, 12);
    let Some(best) = hits.iter().filter_map(|i| tier(&db.apts[*i as usize], &q)).min() else { return Vec::new() };
    let mut top: Vec<u32> = hits.iter().copied().filter(|i| tier(&db.apts[*i as usize], &q) == Some(best) && !db.apts[*i as usize].rwys.is_empty()).collect();
    // with a published approach before the game's generated ones; the biggest of those. A
    // bigger airport that fits as well is offered too, published or not: Paris is not only
    // Cox Field, Texas (the US airports have the FAA's procedures, the others do not).
    let kind_of = |v: &[u32]| v.iter().map(|i| db.apts[*i as usize].kind).max();
    let with: Vec<u32> = top.iter().copied().filter(|i| published(&db.apts[*i as usize].ident)).collect();
    let (kw, kall) = (kind_of(&with), kind_of(&top).unwrap_or(0));
    top.retain(|i| {
        let a = &db.apts[*i as usize];
        match kw {
            Some(k) if kall > k => a.kind == kall || a.kind == k && with.contains(i),
            Some(k) => a.kind == k && with.contains(i),
            None => a.kind == kall,
        }
    });
    top.into_iter().map(hit).collect()
}

/// "28R", "RWY 28R", "runway 28r", "ILS 28R" or an approach's own ident ("I28R"), on their own.
fn runway_words(s: &str) -> Ask {
    let words: Vec<String> = s.replace(',', " ").split_whitespace().map(str::to_string).collect();
    let toks = classify(&words);
    let ask = ask_from(&words, &toks);
    if ask.runway.is_some() || ask.ident.is_some() || !ask.kinds.is_empty() {
        return ask;
    }
    // words that are none of those: asked for as they are, and not found.
    let u = s.trim().to_ascii_uppercase();
    let u = u.strip_prefix("RUNWAY").or_else(|| u.strip_prefix("RWY")).unwrap_or(&u).trim().to_string();
    Ask { runway: Some(u.clone()).filter(|u| !u.is_empty()), said: u, ..Ask::default() }
}

/// An approach from words: a city, an airport's name or code, and maybe a runway (or an
/// approach's ident, like I28R or R28LY, or its kind, like ILS or RNAV), with the start
/// screen's defaults. The runway may come in the words themselves ("KSFO 28R") or apart.
pub fn resolve(query: &str, runway: Option<&str>) -> Resolved {
    let mut ask = parse_query(query);
    if let Some(r) = runway.filter(|r| !r.trim().is_empty()) {
        let place = std::mem::take(&mut ask.place);
        ask = Ask { place, ..runway_words(r) };
    }
    resolve_ask(&ask)
}

/// An approach from words already split ([`parse_query`]).
pub fn resolve_ask(ask: &Ask) -> Resolved {
    if ask.place.trim().is_empty() {
        return Resolved::NoPlace;
    }
    let mut hits = airports_for(&ask.place);
    // "San Francisco, CA": the city alone.
    if hits.is_empty() {
        if let Some((first, _)) = ask.place.split_once(',').filter(|f| !f.0.trim().is_empty()) {
            hits = airports_for(first);
        }
    }
    let apt = match hits.len() {
        0 => return Resolved::NoAirport,
        1 => hits[0].ident.clone(),
        _ => return Resolved::Airports(hits),
    };
    let groups = approachplan::list(&apt);
    let runways = || groups.iter().filter_map(|g| g.runway.clone()).collect::<Vec<_>>();
    let all = || groups.iter().flat_map(|g| &g.approaches);
    let hits_of = |v: Vec<&Summary>| v.into_iter().map(ApproachHit::of).collect::<Vec<_>>();
    let found = |s: &Summary| Resolved::Found(Choice { airport: apt.clone(), approach: s.name.clone(), transition: pick_transition(s, None), title: s.title.clone(), runway: s.runway.clone(), generated: s.generated });
    if groups.is_empty() {
        return Resolved::Runway { airport: apt, asked: String::new(), runways: Vec::new() };
    }
    // by its own ident.
    if let Some(id) = &ask.ident {
        return match all().find(|s| s.name == *id) {
            Some(s) => found(s),
            None => Resolved::NoApproach { airport: apt.clone(), asked: id.clone(), approaches: hits_of(all().collect()) },
        };
    }
    // several runways named: which one (the best approach to each that has one).
    if let (Some(first), false) = (&ask.runway, ask.more_runways.is_empty()) {
        let asked: Vec<String> = std::iter::once(first).chain(&ask.more_runways).cloned().collect();
        let best: Vec<&Summary> = asked.iter().filter_map(|r| groups.iter().find(|g| g.runway.as_deref().is_some_and(|x| airports::norm_ident(x) == airports::norm_ident(r)))).filter_map(|g| pick_approach(g, None)).collect();
        return match best.is_empty() {
            true => Resolved::Runway { airport: apt, asked: asked.join(", "), runways: runways() },
            false => Resolved::Runways { airport: apt.clone(), asked, approaches: hits_of(best) },
        };
    }
    // the runway's group, if one was named.
    let group = match &ask.runway {
        Some(r) => match groups.iter().find(|g| g.runway.as_deref().is_some_and(|x| airports::norm_ident(x) == airports::norm_ident(r))) {
            Some(g) => Some(g),
            None => return Resolved::Runway { airport: apt, asked: r.clone(), runways: runways() },
        },
        None => None,
    };
    if ask.kinds.is_empty() && ask.variant.is_none() {
        let s = match group {
            Some(g) => pick_approach(g, None),
            None => pick_group(&groups, None).and_then(|g| pick_approach(&groups[g], None)),
        };
        return match s {
            Some(s) => found(s),
            None => Resolved::Runway { airport: apt, asked: String::new(), runways: runways() },
        };
    }
    // a kind of approach (and maybe its letter): the best guided of those; to one runway only.
    let pool: Vec<&Summary> = match group {
        Some(g) => g.approaches.iter().collect(),
        None => all().collect(),
    };
    let fit: Vec<&Summary> = pool.iter().copied().filter(|s| of_kinds(s, &ask.kinds) && ask.variant.is_none_or(|v| s.variant == Some(v))).collect();
    if fit.is_empty() {
        return Resolved::NoApproach { airport: apt.clone(), asked: ask.said.clone(), approaches: hits_of(pool) };
    }
    let mut rwys: Vec<&Option<String>> = fit.iter().map(|s| &s.runway).collect();
    rwys.sort();
    rwys.dedup();
    if rwys.len() > 1 {
        return Resolved::Approaches { airport: apt.clone(), asked: ask.said.clone(), approaches: hits_of(fit) };
    }
    found(fit.iter().copied().min_by_key(|s| rank(s)).expect("one at least"))
}

/// The minimums as typed: none when empty, else feet MSL in a sane range.
pub fn parse_minimums(s: &str) -> Result<Option<f64>, ()> {
    let s = s.trim();
    let low = s.to_ascii_lowercase();
    let s = ["feet", "ft"].iter().find_map(|u| low.strip_suffix(u)).map_or(s, |r| s[..r.len()].trim_end());
    if s.is_empty() {
        return Ok(None);
    }
    s.replace(',', "").parse::<f64>().ok().filter(|v| v.is_finite() && (-1000.0..=20000.0).contains(v)).map(|v| Some(v.round())).ok_or(())
}

/// The types the trainer can fly: every aircraft but the rocket.
pub fn aircraft() -> Vec<&'static crate::aircraft::Spec> {
    crate::aircraft::list().into_iter().filter(|s| s.rocket().is_none()).collect()
}

// ---------------------------------------------------------------- the screen's state

/// The trainer's screens in the game: the start screen's choices, what is
/// remembered, the plate panel and the profile strip's trail.
#[derive(Default)]
pub struct TrainerUi {
    pub pick: Picker,
    pub prefs: Prefs,
    pub plate: crate::plateview::Panel,
    pub strip: crate::approachview::Trail,
    /// the plate panel opens once there is an approach to show (`--trainer-overlays plate`)
    pub open_plate: bool,
    /// every overlay hidden, the coach's card too: a clean picture for video (`--trainer-overlays bare`, step 6)
    pub bare: bool,
    /// "Save as video": its choices and the job it started (approachvideo.rs)
    pub video: crate::approachvideo::Panel,
}

/// The choices on the screen.
pub struct Picker {
    pub query: String,
    pub airport: Option<String>,
    /// the runway group shown (by its runway; none: circling)
    pub runway: Option<Option<String>>,
    pub approach: Option<String>,
    pub transition: Option<String>,
    pub aircraft: String,
    pub ending: Ending,
    /// "maybe" chosen in place of an ending
    pub maybe: bool,
    pub mode: Mode,
    pub minimums: String,
    pub hour: f64,
    pub weather: &'static str,
    /// the airport's approaches, as listed
    groups: Option<(String, Vec<RunwayGroup>)>,
    /// the chosen approach, assembled for the preview: the choice and the plan
    preview: Option<((String, String, Option<String>), Option<ApproachPlan>)>,
    pub seeded: bool,
}

impl Default for Picker {
    fn default() -> Self {
        Picker { query: String::new(), airport: None, runway: None, approach: None, transition: None, aircraft: String::new(), ending: Ending::Land, maybe: false, mode: Mode::Watch, minimums: String::new(), hour: 12.0, weather: "Clear", groups: None, preview: None, seeded: false }
    }
}

impl Picker {
    /// The airport's approaches by runway.
    pub fn groups(&mut self) -> &[RunwayGroup] {
        let apt = self.airport.clone().unwrap_or_default();
        if self.groups.as_ref().is_none_or(|g| g.0 != apt) {
            let list = if apt.is_empty() { Vec::new() } else { approachplan::list(&apt) };
            self.groups = Some((apt, list));
        }
        &self.groups.as_ref().unwrap().1
    }

    /// Picks an airport, its runway and approach and their transition with the
    /// remembered choices where they fit.
    pub fn set_airport(&mut self, apt: &str, prefs: &Prefs) {
        self.airport = Some(apt.to_string());
        let remembered = prefs.approach.as_deref().filter(|_| prefs.airport.as_deref() == Some(apt));
        let groups = self.groups().to_vec();
        let g = pick_group(&groups, remembered);
        self.runway = g.map(|g| groups[g].runway.clone());
        self.approach = None;
        if let Some(s) = g.and_then(|g| pick_approach(&groups[g], remembered)) {
            self.set_approach(s, prefs);
        }
    }

    pub fn set_runway(&mut self, rwy: Option<String>, prefs: &Prefs) {
        let groups = self.groups().to_vec();
        self.runway = Some(rwy.clone());
        let remembered = prefs.approach.as_deref().filter(|_| prefs.airport == self.airport);
        if let Some(s) = groups.iter().find(|g| g.runway == rwy).and_then(|g| pick_approach(g, remembered)) {
            self.set_approach(s, prefs);
        }
    }

    pub fn set_approach(&mut self, s: &Summary, prefs: &Prefs) {
        self.approach = Some(s.name.clone());
        let remembered = (prefs.airport == self.airport).then_some(()).and(prefs.approach.as_deref()).map(|a| (a, prefs.transition.as_deref()));
        self.transition = pick_transition(s, remembered);
        let apt = self.airport.clone().unwrap_or_default();
        self.minimums = prefs.minimums_for(&apt, &s.name).map(|f| format!("{f:.0}")).unwrap_or_default();
    }

    /// The chosen approach's summary.
    pub fn summary(&mut self) -> Option<Summary> {
        let want = self.approach.clone()?;
        self.groups().iter().flat_map(|g| &g.approaches).find(|s| s.name == want).cloned()
    }

    /// The chosen approach's plan, for the preview (ARINC's drawing assumptions).
    pub fn plan(&mut self) -> Option<&ApproachPlan> {
        let key = (self.airport.clone()?, self.approach.clone()?, self.transition.clone());
        if self.preview.as_ref().is_none_or(|p| p.0 != key) {
            let plan = approachplan::build(&key.0, &key.1, key.2.as_deref()).ok();
            self.preview = Some((key, plan));
        }
        self.preview.as_ref().and_then(|p| p.1.as_ref())
    }

    /// Everything the trainer needs to start, when the choices are complete and the minimums read.
    pub fn setup(&self) -> Option<Setup> {
        let minimums_ft = parse_minimums(&self.minimums).ok()?;
        Some(Setup {
            airport: self.airport.clone()?,
            approach: self.approach.clone()?,
            transition: self.transition.clone(),
            ending: if self.maybe { Ending::Land } else { self.ending },
            minimums_ft,
            skip_secs: 0.0,
            hour: Some(self.hour),
            weather_given: true,
            brief: true,
            brief_page: 0,
            mode: self.mode,
            surprise: self.maybe.then(crate::approachhand::clock_seed),
            student: None,
        })
    }
}

// ---------------------------------------------------------------- the preview map

/// What a drawn path is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ink {
    Approach,
    Missed,
    Hold,
}

/// The procedure drawn north up in a box: its paths, its fixes and the runway.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlanView {
    pub paths: Vec<(Ink, Vec<Pos2>)>,
    /// each named fix once: where, its name, and whether it is the final approach fix
    pub fixes: Vec<(Pos2, String, bool)>,
    pub runway: Option<(Pos2, Pos2)>,
}

/// The plan fitted into a `w` by `h` box with `pad` around it (pixels, y down).
pub fn plan_view(plan: &ApproachPlan, w: f32, h: f32, pad: f32) -> PlanView {
    let ink = |s: Segment| match s {
        Segment::Missed => Ink::Missed,
        Segment::Hold => Ink::Hold,
        _ => Ink::Approach,
    };
    let rw = plan.final_app.runway.as_ref().map(|r| (r.game_threshold.unwrap_or(r.threshold), r.game_far));
    let mut pts: Vec<(f64, f64)> = plan.legs.iter().flat_map(|l| l.path.iter().copied()).collect();
    if let Some((t, f)) = rw {
        pts.push(t);
        pts.extend(f);
    }
    if pts.is_empty() {
        return PlanView::default();
    }
    let lat0 = pts.iter().map(|p| p.0).sum::<f64>() / pts.len() as f64;
    let k = lat0.to_radians().cos().max(0.05);
    let lon0 = pts[0].1;
    let xy = |p: (f64, f64)| (((p.1 - lon0 + 540.0).rem_euclid(360.0) - 180.0) * k, p.0);
    let (mut x0, mut x1, mut y0, mut y1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    for p in &pts {
        let (x, y) = xy(*p);
        (x0, x1, y0, y1) = (x0.min(x), x1.max(x), y0.min(y), y1.max(y));
    }
    let span = ((x1 - x0) / (w - 2.0 * pad).max(1.0) as f64).max((y1 - y0) / (h - 2.0 * pad).max(1.0) as f64).max(1e-6);
    let (cx, cy) = ((x0 + x1) * 0.5, (y0 + y1) * 0.5);
    let to = |p: (f64, f64)| {
        let (x, y) = xy(p);
        pos2(w * 0.5 + ((x - cx) / span) as f32, h * 0.5 - ((y - cy) / span) as f32)
    };
    let mut v = PlanView::default();
    for l in &plan.legs {
        let path: Vec<Pos2> = match &l.shape {
            // the racetrack as it is flown at the plan's speed.
            Shape::Hold(hd) => hd.racetrack(plan.options.ground_speed_kt).into_iter().map(to).collect(),
            _ => l.path.iter().copied().map(to).collect(),
        };
        if path.len() >= 2 {
            v.paths.push((ink(l.segment), path));
        }
        if let (Some(f), Some(p)) = (&l.fix, l.fix_pos) {
            if !v.fixes.iter().any(|x| x.1 == *f) && !f.starts_with("RW") {
                v.fixes.push((to(p), f.clone(), l.roles.contains(&approachplan::Role::Faf)));
            }
        }
    }
    v.runway = rw.and_then(|(t, f)| Some((to(t), to(f?))));
    v
}

/// Draws a plan view in a rect.
pub fn draw_plan_view(p: &egui::Painter, r: Rect, v: &PlanView) {
    let at = |q: Pos2| r.min + q.to_vec2();
    p.rect_filled(r, menu::R_PANEL, menu::SURFACE);
    p.rect_stroke(r, menu::R_PANEL, Stroke::new(1.0, menu::LINE_HI), egui::StrokeKind::Inside);
    for (ink, path) in &v.paths {
        let pts: Vec<Pos2> = path.iter().map(|q| at(*q)).collect();
        match ink {
            Ink::Approach => {
                p.add(egui::Shape::line(pts, Stroke::new(2.0, TEXT)));
            }
            Ink::Missed | Ink::Hold => {
                p.extend(egui::Shape::dashed_line(&pts, Stroke::new(1.5, menu::LINK), 6.0, 4.0));
            }
        }
    }
    if let Some((a, b)) = v.runway {
        p.line_segment([at(a), at(b)], Stroke::new(5.0, Color32::from_gray(200)));
    }
    let mut taken: Vec<Rect> = Vec::new();
    for (q, name, faf) in &v.fixes {
        let c = at(*q);
        let s = 4.0;
        let tri = vec![c + vec2(0.0, -s), c + vec2(s, s * 0.8), c + vec2(-s, s * 0.8)];
        p.add(egui::Shape::convex_polygon(tri, if *faf { ACCENT } else { menu::SURFACE }, Stroke::new(1.2, if *faf { ACCENT } else { TEXT })));
        let g = p.layout_no_wrap(name.clone(), menu::semibold(11.5), TEXT);
        let mut lr = Rect::from_min_size(c + vec2(7.0, -g.size().y - 1.0), g.size());
        if taken.iter().any(|t| t.intersects(lr)) {
            lr = Rect::from_min_size(c + vec2(7.0, 3.0), g.size());
        }
        if taken.iter().any(|t| t.intersects(lr)) || !r.contains_rect(lr) {
            continue;
        }
        taken.push(lr);
        p.galley(lr.min, g, TEXT);
    }
}

// ---------------------------------------------------------------- facts

/// The key facts of a plan, as (name, value) lines.
pub fn facts(plan: &ApproachPlan) -> Vec<(&'static str, String)> {
    let mut out = Vec::new();
    let fa = &plan.final_app;
    let course = match (fa.course_mag, fa.course_true) {
        (Some(m), _) if !plan.generated => t!("trainer.course_mag", (m.round() as i64 + 359) % 360 + 1).to_string(),
        (_, Some(c)) => t!("trainer.course_true", (c.round() as i64 + 359) % 360 + 1).to_string(),
        _ => "—".into(),
    };
    out.push((tr("trainer.fact_course"), course));
    let path = match fa.glidepath {
        Some(g) => match plan.vertical {
            VerticalGuidance::Glideslope | VerticalGuidance::Gls => t!("trainer.path_gs", format!("{:.2}", g.angle_deg)),
            VerticalGuidance::Lpv | VerticalGuidance::BaroVnav => t!("trainer.path_vertical", format!("{:.2}", g.angle_deg)),
            VerticalGuidance::None => t!("trainer.path_advisory", format!("{:.2}", g.angle_deg)),
        },
        None => tr("trainer.path_none").to_string(),
    };
    out.push((tr("trainer.fact_path"), path));
    if let (Some(t), Some(first)) = (fa.threshold_along_nm, plan.legs.iter().find_map(|l| l.fix.clone())) {
        out.push((tr("trainer.fact_distance"), t!("trainer.dist", format!("{t:.1}"), first)));
    }
    let missed = match (plan.has_missed(), plan.missed_hold()) {
        (true, Some(h)) => t!("trainer.missed_hold_at", h.fix.as_str()),
        (true, None) => tr("trainer.missed_only").to_string(),
        _ => tr("trainer.no_missed").to_string(),
    };
    out.push((tr("trainer.fact_missed"), missed));
    let data = match (&plan.cycle, plan.generated) {
        (_, true) => tr("trainer.generated").to_string(),
        (Some(c), _) => t!("trainer.cycle", c.ident.as_str(), c.from.as_str(), c.to.as_str()),
        (None, _) => "FAA CIFP".to_string(),
    };
    out.push((tr("trainer.fact_data"), data));
    out
}

/// What gives the final its vertical guidance, in a few words.
fn guidance_words(s: &Summary) -> &'static str {
    if s.generated {
        return tr("trainer.generated");
    }
    match s.vertical {
        VerticalGuidance::Glideslope => tr("trainer.vg_glideslope"),
        VerticalGuidance::Gls => tr("trainer.vg_gls"),
        VerticalGuidance::Lpv => tr("trainer.vg_lpv"),
        VerticalGuidance::BaroVnav => tr("trainer.vg_baro"),
        VerticalGuidance::None => tr("trainer.vg_none"),
    }
}

fn missed_words(s: &Summary) -> &'static str {
    match (s.has_missed, s.has_hold) {
        (true, true) => tr("trainer.missed_and_hold"),
        (true, false) => tr("trainer.missed_only"),
        _ => tr("trainer.no_missed"),
    }
}

// ---------------------------------------------------------------- in the game

impl Game {
    /// Fills the screen's choices the first time it is shown: the airport the
    /// aircraft is at (in flight), else the last one trained at, else the one
    /// last flown from, else San Francisco.
    fn approach_picker_seed(&mut self) {
        let ui = &mut self.trainer_ui;
        if ui.pick.seeded {
            return;
        }
        ui.pick.seeded = true;
        let db = airports::Db::get();
        let here = (self.mode == crate::Mode::Fly).then(|| {
            let (la, lo, _) = crate::geo::pos_to_lla(self.plane.pos);
            db.near(la.to_degrees(), lo.to_degrees(), 30_000.0).into_iter().min_by(|a, b| a.1.total_cmp(&b.1)).map(|h| db.apts[h.0 as usize].ident.clone())
        });
        let apt = here.flatten().or(ui.prefs.airport.clone()).or_else(|| self.last_start.as_ref().and_then(|l| l.airport.clone())).unwrap_or_else(|| "KSFO".into());
        let prefs = ui.prefs.clone();
        ui.pick.aircraft = prefs.aircraft.clone().filter(|k| crate::aircraft::by_key(k).is_some()).unwrap_or_else(|| self.spec.keys.first().unwrap_or(&"c172").to_string());
        ui.pick.ending = if prefs.missed { Ending::Missed } else { Ending::Land };
        ui.pick.maybe = prefs.maybe;
        ui.pick.mode = if prefs.hand { Mode::Hand } else { Mode::Watch };
        ui.pick.hour = prefs.hour;
        ui.pick.weather = WEATHER.iter().find(|w| **w == prefs.weather).copied().unwrap_or("Clear");
        if db.find(&apt).is_some() {
            ui.pick.set_airport(&apt, &prefs);
        }
    }

    /// Takes the screen to an approach found from words (`--pick-approach`, or step 7's command).
    pub(crate) fn approach_picker_choose(&mut self, query: &str, runway: Option<&str>, transition: Option<&str>) -> Resolved {
        self.approach_picker_seed();
        let r = resolve(query, runway);
        let prefs = self.trainer_ui.prefs.clone();
        let pk = &mut self.trainer_ui.pick;
        match &r {
            Resolved::Found(c) => {
                pk.query.clear();
                pk.set_airport(&c.airport, &prefs);
                let groups = pk.groups().to_vec();
                pk.runway = Some(c.runway.clone());
                if let Some(s) = groups.iter().flat_map(|g| &g.approaches).find(|s| s.name == c.approach) {
                    pk.set_approach(s, &prefs);
                }
                if let Some(t) = transition {
                    let t = t.to_ascii_uppercase();
                    pk.transition = if t == "NONE" || t == "-" { None } else { Some(t) };
                }
            }
            Resolved::Runway { airport, .. } => pk.set_airport(airport, &prefs),
            _ => pk.query = query.to_string(),
        }
        r
    }

    /// Starts the chosen approach: the aircraft, the weather and time, then the trainer.
    fn approach_picker_start(&mut self) {
        let Some(setup) = self.trainer_ui.pick.setup() else { return };
        let key = self.trainer_ui.pick.aircraft.clone();
        let weather = self.trainer_ui.pick.weather;
        self.trainer_ui.prefs.remember(&setup, &key, weather);
        if let Some(spec) = crate::aircraft::by_key(&key) {
            self.set_aircraft(spec);
            self.menu.aircraft = crate::aircraft::index_of(spec);
        }
        self.end_mission();
        self.leave_challenge();
        self.career_flight = None;
        self.wx.live = false;
        self.wx.real_time = false;
        self.wx.preset(weather);
        self.trainer_ui.plate.reset();
        self.trainer_ui.strip.clear();
        self.start_approach(setup);
    }

    /// The approach trainer's screen, `w` wide and `h` high: the choices on the left, the procedure on the right.
    pub(crate) fn approach_picker(&mut self, ui: &mut egui::Ui, w: f32, h: f32) {
        self.approach_picker_seed();
        let gap = 24.0;
        let right_w = (w * 0.42).clamp(320.0, 520.0);
        let left_w = w - right_w - gap;
        let mut start = false;
        let mut plate = false;
        // the choices down to the bottom of the right column's buttons (which go 16 px
        // past `h`): at 1280x720 a line cut in half there was the note under "Who flies".
        let left_h = h + 16.0;
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            ui.allocate_ui_with_layout(vec2(left_w, left_h), egui::Layout::top_down(egui::Align::Min), |ui| {
                egui::ScrollArea::vertical().id_salt("trainer_choices").max_height(left_h).auto_shrink([false, false]).show(ui, |ui| {
                    ui.set_width(left_w - 14.0);
                    self.approach_choices(ui);
                    crate::padui::follow_focus(ui);
                });
            });
            ui.allocate_ui_with_layout(vec2(right_w, h), egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.set_width(right_w);
                (start, plate) = self.approach_preview(ui, right_w, h);
            });
        });
        if plate || std::mem::take(&mut self.trainer_ui.open_plate) {
            self.plate_open_chosen();
        }
        if start {
            self.approach_picker_start();
        }
        self.video_window(ui.ctx(), crate::approachvideo::From::Picker);
    }

    /// The left column: airport, runway, approach, transition, aircraft, ending, minimums, conditions.
    fn approach_choices(&mut self, ui: &mut egui::Ui) {
        let prefs = self.trainer_ui.prefs.clone();
        let pk = &mut self.trainer_ui.pick;
        ui.spacing_mut().item_spacing.y = 6.0;

        // the airport: its name, or the search.
        menu::heading(ui, tr("trainer.airport"));
        let resp = ui.add(egui::TextEdit::singleline(&mut pk.query).desired_width(ui.available_width()).hint_text(tr("trainer.search_hint")).font(menu::label()).margin(vec2(10.0, 8.0)));
        let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        let db = airports::Db::get();
        let mut chosen: Option<String> = None;
        if pk.query.trim().len() >= 2 {
            let hits = db.search(&pk.query, 6);
            if hits.is_empty() {
                ui.label(egui::RichText::new(tr("trainer.no_airport")).font(menu::caption()).color(DIM));
            }
            for (k, i) in hits.iter().enumerate() {
                let a = &db.apts[*i as usize];
                if row(ui, &a.ident, &format!("{} · {}", a.name, a.city), false).clicked() || (enter && k == 0) {
                    chosen = Some(a.ident.clone());
                }
            }
        } else if let Some(i) = pk.airport.as_deref().and_then(|a| db.find(a)) {
            let a = &db.apts[i as usize];
            ui.label(egui::RichText::new(format!("{} · {}", a.code(), a.name)).font(menu::item_title()).color(Color32::WHITE));
            if !a.city.is_empty() {
                ui.label(egui::RichText::new(&a.city).font(menu::caption()).color(DIM));
            }
        }
        if let Some(a) = chosen {
            pk.query.clear();
            pk.set_airport(&a, &prefs);
        }
        let groups = pk.groups().to_vec();
        if pk.airport.is_some() && groups.is_empty() {
            ui.label(egui::RichText::new(tr("trainer.no_approaches")).font(menu::body()).color(DIM));
            return;
        }
        if groups.is_empty() {
            return;
        }

        // the runway.
        menu::heading(ui, tr("trainer.runway"));
        let names: Vec<String> = groups.iter().map(|g| g.runway.as_ref().map_or_else(|| tr("trainer.circling").to_string(), |r| t!("trainer.rwy", r.as_str()))).collect();
        let items: Vec<(&str, bool)> = groups.iter().zip(&names).map(|(g, n)| (n.as_str(), pk.runway.as_ref() == Some(&g.runway))).collect();
        if let Some(k) = menu::choice_grid(ui, 4, &items) {
            pk.set_runway(groups[k].runway.clone(), &prefs);
        }

        // its approaches.
        let Some(group) = groups.iter().find(|g| Some(&g.runway) == pk.runway.as_ref()) else { return };
        menu::heading(ui, tr("trainer.approach"));
        let mut take: Option<Summary> = None;
        for s in &group.approaches {
            let on = pk.approach.as_deref() == Some(s.name.as_str());
            let sub = format!("{} · {}", guidance_words(s), missed_words(s));
            if row(ui, &s.title, &sub, on).clicked() {
                take = Some(s.clone());
            }
        }
        if let Some(s) = take {
            pk.set_approach(&s, &prefs);
        }
        let Some(sum) = pk.summary() else { return };
        if sum.generated {
            ui.label(egui::RichText::new(tr("trainer.generated_note")).font(menu::caption()).color(ACCENT));
        }

        // the transition.
        if !sum.transitions.is_empty() {
            menu::heading(ui, tr("trainer.transition"));
            let none = tr("trainer.no_transition");
            let mut items: Vec<(&str, bool)> = vec![(none, pk.transition.is_none())];
            items.extend(sum.transitions.iter().map(|t| (t.as_str(), pk.transition.as_deref() == Some(t.as_str()))));
            if let Some(k) = menu::choice_grid(ui, 3, &items) {
                pk.transition = if k == 0 { None } else { Some(sum.transitions[k - 1].clone()) };
            }
        }

        // the aircraft.
        menu::heading(ui, tr("trainer.aircraft"));
        let specs = aircraft();
        let cur = crate::aircraft::by_key(&pk.aircraft).map_or("", |s| s.name);
        egui::ComboBox::from_id_salt("trainer_aircraft").width(ui.available_width().min(320.0)).selected_text(egui::RichText::new(cur).font(menu::label())).show_ui(ui, |ui| {
            for s in &specs {
                let key = s.keys.first().copied().unwrap_or("");
                if ui.selectable_label(pk.aircraft == key, s.name).clicked() {
                    pk.aircraft = key.to_string();
                }
            }
        });

        // how it ends.
        // who flies.
        menu::heading(ui, tr("trainer.who_flies"));
        let items = [(tr("trainer.mode_watch"), pk.mode == Mode::Watch), (tr("trainer.mode_hand"), pk.mode == Mode::Hand)];
        if let Some(k) = menu::choice_grid(ui, 2, &items) {
            pk.mode = [Mode::Watch, Mode::Hand][k];
        }
        let note = if pk.mode == Mode::Hand { tr("trainer.mode_hand_note") } else { tr("trainer.mode_watch_note") };
        ui.add(egui::Label::new(egui::RichText::new(note).font(menu::caption()).color(DIM)).wrap());

        // how it ends: or the trainer decides, and does not say.
        menu::heading(ui, tr("trainer.ending"));
        let items = [(tr("trainer.end_land"), pk.ending == Ending::Land && !pk.maybe), (tr("trainer.end_missed"), pk.ending == Ending::Missed && !pk.maybe), (tr("trainer.end_maybe"), pk.maybe)];
        if let Some(k) = menu::choice_grid(ui, 3, &items) {
            pk.maybe = k == 2;
            if k < 2 {
                pk.ending = [Ending::Land, Ending::Missed][k];
            }
        }
        if pk.maybe {
            ui.add(egui::Label::new(egui::RichText::new(tr("trainer.end_maybe_note")).font(menu::caption()).color(DIM)).wrap());
        }

        // the minimums, from the plate.
        menu::heading(ui, tr("trainer.minimums"));
        let thr = self.trainer_ui.pick.plan().and_then(|p| p.final_app.runway.as_ref().map(|r| r.elev_ft));
        let pk = &mut self.trainer_ui.pick;
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut pk.minimums).desired_width(110.0).hint_text("—").font(menu::label()).margin(vec2(10.0, 8.0)));
            ui.label(egui::RichText::new(tr("trainer.ft_msl")).font(menu::label()).color(DIM));
        });
        let note = match parse_minimums(&pk.minimums) {
            Err(()) => (tr("trainer.min_bad").to_string(), crate::menu::BAD),
            Ok(Some(_)) => (tr("trainer.min_hint").to_string(), DIM),
            Ok(None) if sum.generated => (t!("trainer.min_default_generated", thr.map_or("—".into(), |t| format!("{:.0}", t + crate::approachfly::TRAINER_DEFAULT_FT))), ACCENT),
            Ok(None) => (t!("trainer.min_default", thr.map_or("—".into(), |t| format!("{:.0}", t + crate::approachfly::TRAINER_DEFAULT_FT))), ACCENT),
        };
        ui.add(egui::Label::new(egui::RichText::new(note.0).font(menu::caption()).color(note.1)).wrap());

        // the time and the weather.
        menu::heading(ui, tr("trainer.conditions"));
        menu::slider(ui, tr("trainer.time"), "", &mut pk.hour, menu::Scale::new(0.0, 23.75).step(0.25), menu::hhmm);
        let items: Vec<(&str, bool)> = WEATHER.iter().map(|w| (crate::tr_en(w), pk.weather == *w)).collect();
        if let Some(k) = menu::choice_grid(ui, 3, &items) {
            pk.weather = WEATHER[k];
        }

        // what is drawn in flight.
        menu::heading(ui, tr("trainer.overlays"));
        let ov = &mut self.trainer_ui.prefs;
        menu::toggle_row(ui, tr("trainer.overlay_gates"), "", &mut ov.gates);
        menu::toggle_row(ui, tr("trainer.overlay_profile"), "", &mut ov.profile);
        ui.add_space(12.0);
    }

    /// The right column: the procedure's map and facts, the plate, and start. (start, plate)
    fn approach_preview(&mut self, ui: &mut egui::Ui, w: f32, h: f32) -> (bool, bool) {
        let (mut start, mut plate) = (false, false);
        let ready = self.trainer_ui.pick.setup().is_some();
        let generated = self.trainer_ui.pick.summary().is_some_and(|s| s.generated);
        let map_h = (h - 330.0).clamp(180.0, w * 0.9);
        let Some(plan) = self.trainer_ui.pick.plan().cloned() else {
            let (r, _) = ui.allocate_exact_size(vec2(w, map_h), Sense::hover());
            ui.painter().rect_filled(r, menu::R_PANEL, menu::SURFACE);
            ui.add_space(12.0);
            widget_note(ui, tr("trainer.choose"));
            return (false, false);
        };
        ui.label(egui::RichText::new(&plan.title).font(menu::page_title()).color(Color32::WHITE));
        ui.label(egui::RichText::new(match &plan.transition {
            Some(t) => format!("{} · {}", plan.airport, t!("trainer.via", t.as_str())),
            None => plan.airport.clone(),
        }).font(menu::caption()).color(DIM));
        ui.add_space(6.0);
        let (r, _) = ui.allocate_exact_size(vec2(w, map_h), Sense::hover());
        let v = plan_view(&plan, r.width(), r.height(), 24.0);
        draw_plan_view(ui.painter(), r, &v);
        // a key: the missed approach dashed.
        let key_at = r.left_bottom() + vec2(10.0, -10.0);
        ui.painter().extend(egui::Shape::dashed_line(&[key_at, key_at + vec2(22.0, 0.0)], Stroke::new(1.5, menu::LINK), 6.0, 4.0));
        ui.painter().text(key_at + vec2(28.0, 0.0), Align2::LEFT_CENTER, tr("trainer.key_missed"), menu::caption(), DIM);
        ui.add_space(10.0);
        egui::Grid::new("trainer_facts").num_columns(2).spacing(vec2(14.0, 5.0)).show(ui, |ui| {
            for (k, v) in facts(&plan) {
                ui.label(egui::RichText::new(k).font(menu::caption()).color(DIM));
                ui.add(egui::Label::new(egui::RichText::new(v).font(menu::label()).color(TEXT)).wrap());
                ui.end_row();
            }
        });
        ui.add_space(8.0);
        ui.add(egui::Label::new(egui::RichText::new(tr("trainer.not_nav")).font(menu::caption()).color(FAINT)).wrap());
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            if !generated && crate::widgets::action(ui, tr("trainer.plate"), false, true, 110.0, 46.0).clicked() {
                plate = true;
            }
            if crate::widgets::action(ui, tr("video.save"), false, ready, 150.0, 46.0).clicked() {
                self.trainer_ui.video.open = true;
            }
            let bw = ui.available_width();
            if crate::widgets::action(ui, tr("trainer.start"), true, ready, bw, 46.0).clicked() {
                start = true;
            }
        });
        (start, plate)
    }
}

/// A full width row: a name over a dim line, chosen or not.
fn row(ui: &mut egui::Ui, title: &str, sub: &str, on: bool) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 48.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, title));
    let lit = menu::ease(ui.ctx(), resp.id, resp.hovered() || resp.has_focus());
    let p = ui.painter();
    p.rect_filled(r, menu::R_WIDGET, if on { menu::CHOSEN } else { menu::mix(menu::RAISED, menu::RAISED_HI, lit) });
    p.rect_stroke(r, menu::R_WIDGET, Stroke::new(1.0, if on { ACCENT } else { menu::LINE_HI }), egui::StrokeKind::Inside);
    let tg = menu::one_line(p, title, menu::semibold(15.0), Color32::WHITE, r.width() - 24.0);
    p.galley(pos2(r.left() + 12.0, r.top() + 6.0), tg, Color32::WHITE);
    let sg = menu::one_line(p, sub, menu::caption(), DIM, r.width() - 24.0);
    p.galley(pos2(r.left() + 12.0, r.bottom() - 6.0 - sg.size().y), sg, DIM);
    resp
}

fn widget_note(ui: &mut egui::Ui, s: &str) {
    ui.add(egui::Label::new(egui::RichText::new(s).font(menu::body()).color(DIM)).wrap());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn summary<'a>(groups: &'a [RunwayGroup], name: &str) -> &'a Summary {
        groups.iter().flat_map(|g| &g.approaches).find(|s| s.name == name).unwrap_or_else(|| panic!("no {name}"))
    }

    /// KSFO's approaches: the ILS first on its runway, the remembered one kept, the transitions in order.
    #[test]
    fn defaults_and_remembered() {
        let groups = approachplan::list("KSFO");
        let g28r = groups.iter().find(|g| g.runway.as_deref() == Some("28R")).unwrap();
        assert_eq!(pick_approach(g28r, None).unwrap().name, "I28R");
        assert_eq!(pick_approach(g28r, Some("R28RZ")).unwrap().name, "R28RZ");
        // a remembered approach elsewhere does not move it.
        assert_eq!(pick_approach(g28r, Some("I19L")).unwrap().name, "I28R");
        // the group the remembered approach is in.
        let at = pick_group(&groups, Some("R28RZ")).unwrap();
        assert_eq!(groups[at].runway.as_deref(), Some("28R"));
        // the default group has a glide slope.
        let d = pick_group(&groups, None).unwrap();
        assert_eq!(pick_approach(&groups[d], None).unwrap().vertical, VerticalGuidance::Glideslope);

        let ils = summary(&groups, "I28R");
        assert!(ils.transitions.contains(&"ARCHI".to_string()), "{:?}", ils.transitions);
        assert_eq!(pick_transition(ils, None), ils.transitions.first().cloned());
        assert_eq!(pick_transition(ils, Some(("I28R", Some("ARCHI")))).as_deref(), Some("ARCHI"));
        // none was the choice: none it stays.
        assert_eq!(pick_transition(ils, Some(("I28R", None))), None);
        // for another approach, or a transition it no longer has: the default.
        assert_eq!(pick_transition(ils, Some(("I28L", Some("ARCHI")))), ils.transitions.first().cloned());
        assert_eq!(pick_transition(ils, Some(("I28R", Some("NOPE")))), ils.transitions.first().cloned());
    }

    /// A generated airport's approaches (no CIFP: Brussels) are listed and labelled generated.
    #[test]
    fn generated_listing() {
        let groups = approachplan::list("EBBR");
        assert!(!groups.is_empty());
        assert!(groups.iter().flat_map(|g| &g.approaches).all(|s| s.generated));
        let g = pick_group(&groups, None).unwrap();
        let s = pick_approach(&groups[g], None).unwrap();
        assert_eq!(guidance_words(s), tr("trainer.generated"));
    }

    #[test]
    fn picker_state() {
        let prefs = Prefs { airport: Some("KMRY".into()), approach: Some("R28LY".into()), transition: Some("SNS".into()), minimums: vec![("KMRY R28LY".into(), 455.0)], ..Prefs::default() };
        let mut p = Picker { aircraft: "c172".into(), ..Picker::default() };
        p.set_airport("KMRY", &prefs);
        assert_eq!((p.approach.as_deref(), p.transition.as_deref(), p.minimums.as_str()), (Some("R28LY"), Some("SNS"), "455"));
        assert_eq!(p.runway, Some(Some("28L".to_string())));
        let s = p.setup().unwrap();
        assert_eq!((s.airport.as_str(), s.approach.as_str(), s.transition.as_deref(), s.minimums_ft, s.ending), ("KMRY", "R28LY", Some("SNS"), Some(455.0), Ending::Land));
        assert!(s.brief && s.weather_given && s.hour == Some(12.0) && s.skip_secs == 0.0);
        assert!(s.mode == Mode::Watch && s.surprise.is_none() && s.student.is_none());
        // flown by hand, "maybe": the trainer's seed, landing unless it decides otherwise.
        (p.mode, p.maybe, p.ending) = (Mode::Hand, true, Ending::Missed);
        let s = p.setup().unwrap();
        assert!(s.mode == Mode::Hand && s.surprise.is_some() && s.ending == Ending::Land);
        (p.mode, p.maybe, p.ending) = (Mode::Watch, false, Ending::Land);
        // a plan for the preview, with its facts.
        let plan = p.plan().unwrap().clone();
        assert_eq!(plan.title, "RNAV (GPS) Y RWY 28L");
        let f = facts(&plan);
        assert!(f.iter().any(|(_, v)| v.contains("261")), "{f:?}");
        assert!(f.iter().any(|(_, v)| v.contains("2612")), "{f:?}");
        // the minimums unreadable: no start.
        p.minimums = "low".into();
        assert!(p.setup().is_none());
        p.minimums = " ".into();
        assert_eq!(p.setup().unwrap().minimums_ft, None);
        // another airport: its own defaults, the remembered ones not carried over.
        p.set_airport("KSFO", &prefs);
        assert_eq!(p.approach.as_deref().map(|a| a.starts_with('I')), Some(true));
        assert!(p.minimums.is_empty());
    }

    #[test]
    fn minimums_typed() {
        assert_eq!(parse_minimums(""), Ok(None));
        assert_eq!(parse_minimums("  213 "), Ok(Some(213.0)));
        assert_eq!(parse_minimums("1,240 ft"), Ok(Some(1240.0)));
        assert_eq!(parse_minimums("455.4"), Ok(Some(455.0)));
        assert_eq!(parse_minimums("abc"), Err(()));
        assert_eq!(parse_minimums("low"), Err(()));
        assert_eq!(parse_minimums("455 FEET"), Ok(Some(455.0)));
        assert_eq!(parse_minimums("99999"), Err(()));
    }

    #[test]
    fn prefs_round_trip() {
        let mut p = Prefs { airport: Some("KSFO".into()), approach: Some("I28R".into()), transition: None, aircraft: Some("b747".into()), missed: true, maybe: true, hand: true, hour: 18.5, weather: "Overcast".into(), minimums: vec![("KSFO I28R".into(), 213.0)], gates: false, profile: true };
        assert_eq!(Prefs::from_json(&p.to_json()), p);
        assert_eq!(Prefs::from_json(&serde_json::json!({})), Prefs::default());
        let odd = Prefs::from_json(&serde_json::json!({"hour": 99.0, "weather": "Tornado", "minimums": {"X": "high", "Y": 1e9}}));
        assert_eq!((odd.hour, odd.weather.as_str(), odd.minimums.len()), (12.0, "Clear", 0));
        // remembering a flight: its minimums by approach, the cleared ones forgotten.
        let mut s = Setup::parse("KMRY,R28LY,SNS").unwrap();
        s.minimums_ft = Some(455.0);
        s.hour = Some(9.0);
        p.remember(&s, "c172", "Hazy");
        assert_eq!((p.airport.as_deref(), p.transition.as_deref(), p.minimums_for("KMRY", "R28LY"), p.minimums_for("KSFO", "I28R"), p.hour, p.missed), (Some("KMRY"), Some("SNS"), Some(455.0), Some(213.0), 9.0, false));
        s.minimums_ft = None;
        p.remember(&s, "c172", "Hazy");
        assert_eq!(p.minimums_for("KMRY", "R28LY"), None);
        for k in 0..60 {
            s.approach = format!("X{k}");
            s.minimums_ft = Some(k as f64);
            p.remember(&s, "c172", "Clear");
        }
        assert_eq!(p.minimums.len(), MINIMUMS_KEPT);
        assert_eq!(p.minimums_for("KMRY", "X59"), Some(59.0));
    }

    /// Words to an approach: codes, cities and names, runways and idents, and the ambiguous cases.
    #[test]
    fn resolving_words() {
        let found = |q: &str, r: Option<&str>| match resolve(q, r) {
            Resolved::Found(c) => c,
            other => panic!("{q} {r:?}: {other:?}"),
        };
        let c = found("KSFO", Some("28R"));
        assert_eq!((c.airport.as_str(), c.approach.as_str(), c.runway.as_deref(), c.generated), ("KSFO", "I28R", Some("28R"), false));
        assert_eq!(c.transition, approachplan::list("KSFO").iter().flat_map(|g| g.approaches.clone()).find(|s| s.name == "I28R").unwrap().transitions.first().cloned());
        assert_eq!(found("sfo", Some("runway 28r")).approach, "I28R");
        assert_eq!(found("San Francisco", Some("RWY 28R")).airport, "KSFO");
        // by the approach's own ident.
        assert_eq!(found("Monterey", Some("R28LY")).approach, "R28LY");
        assert_eq!(found("KMRY", Some("R28LY")).title, "RNAV (GPS) Y RWY 28L");
        // no runway: one with a glide slope.
        let c = found("KSFO", None);
        assert!(c.approach.starts_with('I'), "{c:?}");
        // a runway it has no approach to: the runways that have one.
        match resolve("KSFO", Some("33")) {
            Resolved::Runway { airport, asked, runways } => {
                assert_eq!((airport.as_str(), asked.as_str()), ("KSFO", "33"));
                assert!(runways.contains(&"28R".to_string()), "{runways:?}");
            }
            r => panic!("{r:?}"),
        }
        // generated where the FAA has none.
        let c = found("EBBR", None);
        assert!(c.generated && crate::navdata::is_generated(&c.approach), "{c:?}");
        // several big airports in one city: the choices, not a guess.
        match resolve("New York", None) {
            Resolved::Airports(v) => {
                let ids: Vec<&str> = v.iter().map(|a| a.ident.as_str()).collect();
                assert!(ids.contains(&"KJFK") && ids.contains(&"KLGA"), "{ids:?}");
                assert!(v.iter().all(|a| a.published));
            }
            r => panic!("{r:?}"),
        }
        assert_eq!(resolve("zzzzqqq", None), Resolved::NoAirport);
    }

    /// A city whose name a bigger airport abroad shares, with no published procedure there:
    /// both offered, never the small one alone (Paris is not Cox Field, Texas).
    #[test]
    fn cities_with_a_bigger_airport_elsewhere() {
        for (q, small, big) in [("Paris", "KPRX", "LFPG"), ("London", "KLOZ", "EGLL"), ("Melbourne", "KMLB", "YMML"), ("Vancouver", "KVUO", "CYVR"), ("Rome", "KRME", "LIRF"), ("Dublin", "KDBN", "EIDW"), ("Frankfurt", "EDFH", "EDDF"), ("Sydney", "YSSY", "YSSY")] {
            match resolve(q, None) {
                Resolved::Airports(v) => {
                    let ids: Vec<&str> = v.iter().map(|a| a.ident.as_str()).collect();
                    assert!(ids.contains(&small) && ids.contains(&big), "{q}: {ids:?}");
                }
                r => panic!("{q}: {r:?}"),
            }
        }
        // the clear ones stay clear, and a city of several big airports stays a choice.
        assert!(matches!(resolve("Monterey", None), Resolved::Found(c) if c.airport == "KMRY"));
        assert!(matches!(resolve("San Francisco", None), Resolved::Found(c) if c.airport == "KSFO"));
        assert!(matches!(resolve("Houston", None), Resolved::Airports(v) if v.iter().any(|a| a.ident == "KHOU") && v.iter().any(|a| a.ident == "KIAH")));
    }

    /// Every trainer key the code names is in english and french with the same placeholders,
    /// and no trainer key is left in the files that nothing names (as the coach's keys).
    #[test]
    fn trainer_locale_keys() {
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
        let sources = [include_str!("approachpick.rs"), include_str!("approachview.rs"), include_str!("plateview.rs"), include_str!("approachfly.rs"), include_str!("approachcoach.rs"), include_str!("activities.rs")];
        let mut named: Vec<String> = Vec::new();
        for src in sources {
            let mut rest = src;
            while let Some(i) = rest.find("\"trainer.") {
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
        assert!(named.len() > 60, "{}", named.len());
        for k in &named {
            let e = en.get(k).unwrap_or_else(|| panic!("{k} not in eng.lng"));
            let f = fr.get(k).unwrap_or_else(|| panic!("{k} not in fr.lng"));
            assert_eq!(holes(e), holes(f), "{k}");
        }
        let unused: Vec<&String> = en.keys().filter(|k| k.starts_with("trainer.") && !named.contains(k)).collect();
        assert!(unused.is_empty(), "trainer keys nothing names: {unused:?}");
        for a in ["action.trainer_guides", "action.plate"] {
            assert!(en.contains_key(a) && fr.contains_key(a), "{a}");
        }
    }

    #[test]
    fn preview_fits_its_box() {
        let plan = approachplan::build("KSFO", "I28R", Some("ARCHI")).unwrap();
        let v = plan_view(&plan, 400.0, 300.0, 20.0);
        let all: Vec<Pos2> = v.paths.iter().flat_map(|p| p.1.clone()).chain(v.fixes.iter().map(|f| f.0)).collect();
        assert!(all.iter().all(|p| p.x >= 19.0 && p.x <= 381.0 && p.y >= 19.0 && p.y <= 281.0), "{all:?}");
        assert!(v.paths.iter().any(|p| p.0 == Ink::Missed) && v.paths.iter().any(|p| p.0 == Ink::Hold));
        let names: Vec<&str> = v.fixes.iter().map(|f| f.1.as_str()).collect();
        for f in ["ARCHI", "CEPIN", "AXMUL", "VIKYU"] {
            assert!(names.contains(&f), "{names:?}");
        }
        assert!(v.fixes.iter().any(|f| f.1 == "AXMUL" && f.2), "the final approach fix is marked");
        // the runway westward, north up: its far end left of its threshold.
        let (t, f) = v.runway.unwrap();
        assert!(f.x < t.x);
    }
}
