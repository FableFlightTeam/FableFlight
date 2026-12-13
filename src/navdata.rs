//! us fixes, airways and procedures from the faa cifp, built by assets/mkcifp.py.
//! the faa marks the cifp not for real world navigation, it is for the sim only.
//! airports without real procedures get generated ones for every runway.
//! approaches keep what the plate is drawn from: fix roles, missed approaches with
//! their holds, vertical angles, arcs, localizers and runway thresholds (approachplan.rs
//! builds on these). field meanings are arinc 424-18's, as the faa cifp readme says.

use std::collections::HashMap;
use std::io::Read;
use std::sync::{Arc, Mutex, OnceLock};

/// one coded leg as the file has it.
#[derive(Clone, Debug, PartialEq)]
pub struct RawLeg {
    /// empty for heading legs.
    pub fix: String,
    pub lat: f64,
    pub lon: f64,
    /// arinc path terminator, like tf or va.
    pub pt: String,
    /// true course, if the leg has one.
    pub course: Option<f64>,
    /// altitude constraint: +, -, b, @ (blank) and so on, with its two altitudes in feet.
    pub alt_desc: char,
    pub alt1: Option<f64>,
    pub alt2: Option<f64>,
    /// speed limit in knots.
    pub speed: Option<f64>,
}

/// what the file adds to an approach leg, past the raw leg.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Coded {
    /// the four waypoint description columns (arinc 5.17), blanks as spaces:
    /// fix type, fly over, then the fix's role on the procedure.
    pub desc: [u8; 4],
    /// l, r or e for either.
    pub turn: Option<char>,
    /// the recommended navaid, like igwq or sfo.
    pub navaid: String,
    /// the true radial a cr or vr leg ends on.
    pub theta: Option<f64>,
    /// the route distance in nm, or a hold's leg length.
    pub dist_nm: Option<f64>,
    /// a hold's leg time in minutes.
    pub minutes: Option<f64>,
    /// the vertical angle in degrees, negative going down. 0 is coded where there is none.
    pub vangle: Option<f64>,
    /// an rf leg's arc radius or an af leg's dme distance, nm.
    pub radius_nm: Option<f64>,
    /// the rf leg's arc centre, or the navaid an af, cd, vd, fd, cr or vr leg is flown from.
    pub reference: Option<(f64, f64)>,
    /// the speed limit's +, - or @.
    pub speed_desc: Option<char>,
    /// the variation (east +) the course was made true with where it is not the
    /// airport's: a vor's station declination, for a leg on one of its radials.
    pub var: Option<f64>,
}

impl Coded {
    /// description column 40 to 43, as a letter or a space.
    pub fn col(&self, c: usize) -> char {
        self.desc.get(c.wrapping_sub(40)).map(|b| *b as char).unwrap_or(' ')
    }
}

/// one route of a procedure, a transition or its common part.
#[derive(Clone, Debug)]
pub struct Route {
    /// d sid, e star, f approach.
    pub kind: char,
    pub name: String,
    /// rw10l, rw10b, all, a fix name, or empty for an approach's final.
    pub trans: String,
    pub legs: Vec<RawLeg>,
    /// the approach columns of each leg, one each; empty for sids, stars and generated routes.
    pub coded: Vec<Coded>,
}

/// the cifp cycle the file was made from, and the dates it is effective.
#[derive(Clone, Debug, PartialEq)]
pub struct Cycle {
    /// like 2612.
    pub ident: String,
    /// iso dates, from the first day to the day the next cycle starts.
    pub from: String,
    pub to: String,
}

/// the fas data block's path point: an lpv's glide path.
#[derive(Clone, Debug, PartialEq)]
pub struct PathPoint {
    /// glide path angle, degrees.
    pub gpa: f64,
    /// threshold crossing height, ft.
    pub tch_ft: f64,
    /// the landing threshold point.
    pub ltp: (f64, f64),
    /// the reference path ident and the sbas channel the plate prints, like w28a and 61237.
    pub ref_path: String,
    pub channel: String,
}

/// what the file knows of an approach beyond its routes.
#[derive(Clone, Debug)]
pub struct Approach {
    pub name: String,
    /// the final's arinc route type: i ils, l loc, b loc back course, r rnav, h rnp, s vor with dme,
    /// v vor, d vor/dme, n ndb, q ndb/dme, p gps, x lda, u sdf, g igs.
    pub rtype: char,
    /// route qualifiers 1 and 2.
    pub quals: String,
    /// the magnetic variation the courses were made true with, east positive.
    pub var: f64,
    /// the authorized levels of service, like lpv, lnav/vnav, lnav. empty for non rnav.
    pub service: Vec<String>,
    pub path: Option<PathPoint>,
    /// the missed approach from its first leg, with its approach columns.
    pub missed: Vec<RawLeg>,
    pub missed_coded: Vec<Coded>,
}

/// a localizer an approach flies, with its glide slope.
#[derive(Clone, Debug, PartialEq)]
pub struct Localizer {
    /// like igwq.
    pub ident: String,
    pub mhz: f64,
    pub rwy: String,
    /// the antenna.
    pub pos: (f64, f64),
    /// the localizer course, true.
    pub course: Option<f64>,
    pub gs_angle: Option<f64>,
    pub gs_pos: Option<(f64, f64)>,
    /// the glide slope's height over the threshold, ft.
    pub gs_tch_ft: Option<f64>,
    /// station declination, east positive: the charted course is course - decl.
    pub decl: f64,
    /// ils category, 0 for a localizer only.
    pub cat: char,
}

/// a runway threshold as the cifp has it (the landing threshold point).
#[derive(Clone, Debug, PartialEq)]
pub struct RunwayEnd {
    /// like 28r.
    pub rwy: String,
    pub ltp: (f64, f64),
    pub elev_ft: f64,
    /// the runway's threshold crossing height, ft, and where it comes from: i ils, r rnav,
    /// v visual glide slope, d the 50 ft default. not any one procedure's.
    pub tch_ft: Option<f64>,
    pub tch_src: char,
    pub displaced_ft: f64,
    pub len_ft: f64,
    /// magnetic bearing.
    pub bearing: Option<f64>,
    pub width_ft: f64,
}

pub struct Db {
    pub fixes: HashMap<String, Vec<(f64, f64)>>,
    /// airway name to its segments, each a list of fixes in order.
    pub airways: HashMap<String, Vec<Vec<(String, f64, f64)>>>,
    /// airport to its procedure routes.
    pub procs: HashMap<String, Vec<Route>>,
    pub cycle: Option<Cycle>,
    /// airport to its approaches.
    pub approaches: HashMap<String, Vec<Approach>>,
    /// airport to the localizers its approaches use.
    pub localizers: HashMap<String, Vec<Localizer>>,
    /// airport to its runway thresholds, at airports with approaches.
    pub runways: HashMap<String, Vec<RunwayEnd>>,
}

fn num(s: &str) -> Option<f64> {
    s.parse().ok()
}

fn pos(a: &str, b: &str) -> Option<(f64, f64)> {
    Some((num(a)?, num(b)?))
}

/// the approach columns after a leg's first nine.
fn coded(s: &str) -> Coded {
    let f: Vec<&str> = s.split(',').collect();
    let g = |i: usize| f.get(i).copied().unwrap_or("");
    let mut desc = [b' '; 4];
    for (d, b) in desc.iter_mut().zip(g(9).bytes()) {
        *d = b;
    }
    let ch = |i: usize| g(i).chars().next();
    Coded {
        desc,
        turn: ch(10),
        navaid: g(11).to_string(),
        theta: num(g(12)),
        dist_nm: num(g(13)),
        minutes: g(13).strip_prefix('T').and_then(num),
        vangle: num(g(14)),
        radius_nm: num(g(15)),
        reference: pos(g(16), g(17)),
        speed_desc: ch(18),
        var: num(g(19)),
    }
}

/// legs and their approach columns.
fn legs_coded(s: &str) -> (Vec<RawLeg>, Vec<Coded>) {
    s.split(';').filter_map(|l| Some((leg(l)?, coded(l)))).unzip()
}

fn leg(s: &str) -> Option<RawLeg> {
    let f: Vec<&str> = s.split(',').collect();
    if f.len() < 9 {
        return None;
    }
    Some(RawLeg {
        fix: f[0].to_string(),
        lat: num(f[1]).unwrap_or(0.0),
        lon: num(f[2]).unwrap_or(0.0),
        pt: f[3].to_string(),
        course: num(f[4]),
        alt_desc: f[5].chars().next().unwrap_or(' '),
        alt1: num(f[6]),
        alt2: num(f[7]),
        speed: num(f[8]),
    })
}

impl Db {
    fn parse(text: &str) -> Db {
        let mut db = Db { fixes: HashMap::new(), airways: HashMap::new(), procs: HashMap::new(), cycle: None, approaches: HashMap::new(), localizers: HashMap::new(), runways: HashMap::new() };
        let mut missed: HashMap<(String, String), (Vec<RawLeg>, Vec<Coded>)> = HashMap::new();
        for l in text.lines() {
            let f: Vec<&str> = l.split('\t').collect();
            match (f.first().copied(), f.len()) {
                (Some("F"), 4) => {
                    if let (Some(a), Some(b)) = (num(f[2]), num(f[3])) {
                        db.fixes.entry(f[1].to_string()).or_default().push((a, b));
                    }
                }
                (Some("W"), 3) => {
                    let seg: Vec<(String, f64, f64)> = f[2]
                        .split(';')
                        .filter_map(|p| {
                            let q: Vec<&str> = p.split(',').collect();
                            Some((q.first()?.to_string(), num(q.get(1)?)?, num(q.get(2)?)?))
                        })
                        .collect();
                    db.airways.entry(f[1].to_string()).or_default().push(seg);
                }
                (Some("P"), 7) => {
                    let kind = f[2].chars().next().unwrap_or('?');
                    let (legs, coded) = if kind == 'F' { legs_coded(f[6]) } else { (f[6].split(';').filter_map(leg).collect(), Vec::new()) };
                    let r = Route { kind, name: f[3].to_string(), trans: f[4].to_string(), legs, coded };
                    db.procs.entry(f[1].to_string()).or_default().push(r);
                }
                (Some("C"), 4) => db.cycle = Some(Cycle { ident: f[1].to_string(), from: f[2].to_string(), to: f[3].to_string() }),
                (Some("M"), 4) => {
                    missed.insert((f[1].to_string(), f[2].to_string()), legs_coded(f[3]));
                }
                (Some("A"), 8) => {
                    let p: Vec<&str> = f[7].split(',').collect();
                    let path = match p.as_slice() {
                        [a, t, la, lo, rest @ ..] => Some(PathPoint {
                            gpa: num(a).unwrap_or(0.0),
                            tch_ft: num(t).unwrap_or(0.0),
                            ltp: pos(la, lo).unwrap_or_default(),
                            ref_path: rest.first().unwrap_or(&"").to_string(),
                            channel: rest.get(1).unwrap_or(&"").to_string(),
                        }),
                        _ => None,
                    };
                    db.approaches.entry(f[1].to_string()).or_default().push(Approach {
                        name: f[2].to_string(),
                        rtype: f[3].chars().next().unwrap_or('?'),
                        quals: f[4].to_string(),
                        var: num(f[5]).unwrap_or(0.0),
                        service: f[6].split(';').filter(|s| !s.is_empty()).map(String::from).collect(),
                        path,
                        missed: Vec::new(),
                        missed_coded: Vec::new(),
                    });
                }
                (Some("L"), 15) => {
                    let l = Localizer {
                        ident: f[2].to_string(),
                        mhz: num(f[3]).unwrap_or(0.0),
                        rwy: f[4].to_string(),
                        pos: pos(f[5], f[6]).unwrap_or_default(),
                        course: num(f[7]),
                        gs_angle: num(f[8]),
                        gs_pos: pos(f[9], f[10]),
                        gs_tch_ft: num(f[11]),
                        decl: num(f[13]).unwrap_or(0.0),
                        cat: f[14].chars().next().unwrap_or('0'),
                    };
                    db.localizers.entry(f[1].to_string()).or_default().push(l);
                }
                (Some("R"), 12) => {
                    let Some(ltp) = pos(f[3], f[4]) else { continue };
                    let r = RunwayEnd {
                        rwy: f[2].to_string(),
                        ltp,
                        elev_ft: num(f[5]).unwrap_or(0.0),
                        tch_ft: num(f[6]),
                        tch_src: f[7].chars().next().unwrap_or(' '),
                        displaced_ft: num(f[8]).unwrap_or(0.0),
                        len_ft: num(f[9]).unwrap_or(0.0),
                        bearing: num(f[10]),
                        width_ft: num(f[11]).unwrap_or(0.0),
                    };
                    db.runways.entry(f[1].to_string()).or_default().push(r);
                }
                _ => {}
            }
        }
        for (apt, apps) in db.approaches.iter_mut() {
            for a in apps.iter_mut() {
                if let Some((l, c)) = missed.remove(&(apt.clone(), a.name.clone())) {
                    a.missed = l;
                    a.missed_coded = c;
                }
            }
        }
        db
    }

    /// what the file knows of a real approach beyond its routes.
    pub fn approach(&self, apt: &str, name: &str) -> Option<&Approach> {
        self.approaches.get(apt)?.iter().find(|a| a.name == name)
    }

    /// a runway threshold from the cifp, 28r or 28R.
    pub fn runway_end(&self, apt: &str, rwy: &str) -> Option<&RunwayEnd> {
        let want = crate::airports::norm_ident(rwy);
        self.runways.get(apt)?.iter().find(|r| crate::airports::norm_ident(&r.rwy) == want)
    }

    /// a localizer at an airport by its ident.
    pub fn localizer(&self, apt: &str, ident: &str) -> Option<&Localizer> {
        self.localizers.get(apt)?.iter().find(|l| l.ident == ident)
    }

    /// the routes of one approach, real or generated: its transitions and its final (trans empty).
    pub fn approach_routes(&self, apt: &str, name: &str) -> Vec<Route> {
        self.routes(apt, 'F', name)
    }

    pub fn get() -> &'static Db {
        static DB: OnceLock<Db> = OnceLock::new();
        DB.get_or_init(|| {
            let mut text = String::new();
            let _ = flate2::read::GzDecoder::new(&include_bytes!("../assets/cifp.tsv.gz")[..]).read_to_string(&mut text);
            Db::parse(&text)
        })
    }

    /// the fix of that name nearest a point.
    pub fn fix(&self, ident: &str, near: Option<(f64, f64)>) -> Option<(f64, f64)> {
        let ps = self.fixes.get(ident)?;
        match near {
            Some(r) => ps.iter().copied().min_by(|a, b| crate::flightplan::dist(r, *a).total_cmp(&crate::flightplan::dist(r, *b))),
            None => ps.first().copied(),
        }
    }

    /// the fixes between two on an airway, both ends left out.
    pub fn airway(&self, name: &str, from: &str, to: &str) -> Option<Vec<(String, f64, f64)>> {
        for seg in self.airways.get(name)? {
            let (Some(a), Some(b)) = (seg.iter().position(|p| p.0 == from), seg.iter().position(|p| p.0 == to)) else { continue };
            return Some(if a < b { seg[a + 1..b].to_vec() } else { seg[b + 1..a].iter().rev().cloned().collect() });
        }
        None
    }

    /// the real routes at an airport, with generated ones for the kinds it has none of.
    pub fn routes_at(&self, apt: &str) -> Arc<Vec<Route>> {
        static CACHE: OnceLock<Mutex<HashMap<String, Arc<Vec<Route>>>>> = OnceLock::new();
        let mut cache = CACHE.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner());
        if let Some(r) = cache.get(apt) {
            return r.clone();
        }
        let mut v: Vec<Route> = self.procs.get(apt).cloned().unwrap_or_default();
        let made = generated(apt);
        for kind in ['D', 'F'] {
            if !v.iter().any(|r| r.kind == kind) {
                v.extend(made.iter().filter(|r| r.kind == kind).cloned());
            }
        }
        let v = Arc::new(v);
        cache.insert(apt.to_string(), v.clone());
        v
    }

    /// the procedure names of a kind at an airport, sorted.
    pub fn names(&self, apt: &str, kind: char) -> Vec<String> {
        let mut v: Vec<String> = self.routes_at(apt).iter().filter(|r| r.kind == kind).map(|r| r.name.clone()).collect();
        v.sort();
        v.dedup();
        v
    }

    fn routes(&self, apt: &str, kind: char, name: &str) -> Vec<Route> {
        self.routes_at(apt).iter().filter(|r| r.kind == kind && r.name == name).cloned().collect()
    }

    /// a procedure's runway transitions, like rw10l.
    pub fn runway_trans(&self, apt: &str, kind: char, name: &str) -> Vec<String> {
        let mut v: Vec<String> = self.routes(apt, kind, name).into_iter().filter(|r| r.trans.starts_with("RW")).map(|r| r.trans).collect();
        v.sort();
        v
    }

    /// its other transitions: enroute ones for a sid or star, approach ones for an approach.
    pub fn other_trans(&self, apt: &str, kind: char, name: &str) -> Vec<String> {
        let mut v: Vec<String> = self.routes(apt, kind, name).into_iter().filter(|r| !r.trans.is_empty() && r.trans != "ALL" && !r.trans.starts_with("RW")).map(|r| r.trans).collect();
        v.sort();
        v
    }

    /// the legs of a whole procedure, in flying order.
    pub fn assemble(&self, apt: &str, kind: char, name: &str, rwy: Option<&str>, trans: Option<&str>) -> Vec<RawLeg> {
        let routes = self.routes(apt, kind, name);
        let pick = |t: &str| routes.iter().find(|r| r.trans == t).map(|r| r.legs.clone()).unwrap_or_default();
        let common = routes.iter().find(|r| r.trans == "ALL" || (kind == 'F' && r.trans.is_empty())).map(|r| r.legs.clone()).unwrap_or_default();
        let rw = rwy.map(pick).unwrap_or_default();
        let tr = trans.map(pick).unwrap_or_default();
        let parts = match kind {
            'D' => [rw, common, tr],
            'E' => [tr, common, rw],
            _ => [tr, common, Vec::new()],
        };
        let mut out: Vec<RawLeg> = Vec::new();
        for l in parts.into_iter().flatten() {
            // one route ends where the next starts.
            if !l.fix.is_empty() && out.last().is_some_and(|p| p.fix == l.fix && p.pt != "FM") && l.pt == "IF" {
                continue;
            }
            out.push(l);
        }
        out
    }
}

/// generated procedures for each runway end with known thresholds.
/// approach g28l is an rnav t: iaf straight in 16 nm out, iafs 5 nm either side of the if at 10 nm,
/// faf at 5 nm on a 3 degree path, threshold at 50 ft. departure gen28l climbs on the runway
/// heading to 500 ft then goes to a fix 8 nm out. a water lane (04w) gets no approach: an
/// instrument approach is to a runway, and its name would lose the w (approach_runway).
pub fn generated(apt: &str) -> Vec<Route> {
    use crate::flightplan::{ahead, course};
    let db = crate::airports::Db::get();
    let Some(i) = db.find(apt) else { return Vec::new() };
    let a = &db.apts[i as usize];
    // (airports.rs keeps elevations in metres; these heights are in feet)
    let elev = a.elev as f64 / 0.3048;
    let ft = |agl: f64| ((elev + agl) / 100.0).round() * 100.0;
    let nm = 1852.0;
    let fix = |id: String, p: (f64, f64), pt: &str, crs: Option<f64>, desc: char, alt: Option<f64>| RawLeg { fix: id, lat: p.0, lon: p.1, pt: pt.into(), course: crs, alt_desc: desc, alt1: alt, alt2: None, speed: None };
    let mut out = Vec::new();
    for r in a.rwys.iter().filter(|r| r.len >= 500.0) {
        let (Some(p0), Some(p1)) = (r.pos[0], r.pos[1]) else { continue };
        for e in 0..2 {
            let id = r.ident[e].trim().to_string();
            if id.is_empty() || id.len() > 3 {
                continue;
            }
            let water = id.ends_with('W');
            let (thr, far) = if e == 0 { (p0, p1) } else { (p1, p0) };
            let c = course(thr, far);
            let back = c + 180.0;
            let faf = ahead(thr, back, 5.0 * nm);
            let iff = ahead(thr, back, 10.0 * nm);
            let iaf = ahead(thr, back, 16.0 * nm);
            let left = ahead(iff, c - 90.0, 5.0 * nm);
            let right = ahead(iff, c + 90.0, 5.0 * nm);
            let name = format!("G{id}");
            let route = |trans: String, legs: Vec<RawLeg>| Route { kind: 'F', name: name.clone(), trans, legs, coded: Vec::new() };
            for (t, p) in [(format!("IA{id}"), iaf), (format!("IL{id}"), left), (format!("IR{id}"), right)].into_iter().filter(|_| !water) {
                out.push(route(t.clone(), vec![fix(t, p, "IF", None, '+', Some(ft(4000.0))), fix(format!("IF{id}"), iff, "TF", None, '+', Some(ft(3000.0)))]));
            }
            if !water {
                out.push(route(String::new(), vec![
                    fix(format!("IF{id}"), iff, "IF", None, '+', Some(ft(3000.0))),
                    fix(format!("FF{id}"), faf, "CF", Some(c), ' ', Some(ft(1600.0))),
                    fix(format!("RW{id}"), thr, "CF", Some(c), ' ', Some(ft(50.0))),
                ]));
            }
            let dp = ahead(thr, c, (r.len as f64) + 8.0 * nm);
            out.push(Route { kind: 'D', name: format!("GEN{id}"), trans: format!("RW{id}"), coded: Vec::new(), legs: vec![
                RawLeg { fix: String::new(), lat: 0.0, lon: 0.0, pt: "VA".into(), course: Some(c), alt_desc: '+', alt1: Some(ft(500.0)), alt2: None, speed: None },
                fix(format!("DP{id}"), dp, "DF", None, '+', Some(ft(3000.0))),
            ] });
        }
    }
    out
}

/// whether a procedure is a generated one.
pub fn is_generated(name: &str) -> bool {
    name.starts_with("GEN") || (name.starts_with('G') && name[1..].starts_with(|c: char| c.is_ascii_digit()))
}

/// a readable name for any procedure.
pub fn label(kind: char, name: &str) -> String {
    match (kind, is_generated(name)) {
        ('F', true) => crate::t!("plan.rnav_generated", &name[1..]),
        ('D', true) => crate::t!("plan.departure_generated", &name[3..]),
        ('F', false) => approach_label(name),
        _ => name.to_string(),
    }
}

/// the runway transition that serves a runway: rw28l, or rw28b for both of a pair, or rw28.
pub fn trans_for(list: &[String], rwy: &str) -> Option<String> {
    let num: String = rwy.chars().take_while(|c| c.is_ascii_digit()).collect();
    let want = format!("RW{rwy}");
    list.iter().find(|t| **t == want).or_else(|| list.iter().find(|t| **t == format!("RW{num}B"))).or_else(|| list.iter().find(|t| **t == format!("RW{num}"))).cloned()
}

/// the runway an approach is for: i28l is 28l.
pub fn approach_runway(name: &str) -> String {
    name.chars().skip(1).take_while(|c| c.is_ascii_digit() || matches!(c, 'L' | 'R' | 'C')).collect()
}

/// a readable approach name: i28l is ils 28l.
pub fn approach_label(name: &str) -> String {
    let mut c = name.chars();
    let kind = match c.next() {
        Some('I') => "ILS",
        Some('L') => "LOC",
        Some('B') => "LOC BC",
        Some('H') => "RNP",
        Some('R') => "RNAV",
        Some('P') => "GPS",
        Some('V') => "VOR",
        Some('D') => "VOR/DME",
        Some('S') => "VOR",
        Some('N') => "NDB",
        Some('Q') => "NDB/DME",
        Some('X') => "LDA",
        Some('U') => "SDF",
        _ => return name.to_string(),
    };
    let rest: String = c.collect();
    let rest = rest.trim_end_matches('-');
    // the letter after the runway, like z or y, is the variant.
    let (rwy, var) = match rest.char_indices().find(|(_, ch)| ch.is_ascii_alphabetic() && !matches!(*ch, 'L' | 'R' | 'C')) {
        Some((i, _)) if i > 0 => (&rest[..i], &rest[i..]),
        _ => (rest, ""),
    };
    if var.is_empty() { format!("{kind} {rwy}") } else { format!("{kind} {var} {rwy}") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ksfo() {
        let db = Db::get();
        assert!(db.fix("SAHEY", None).is_some());
        let sids = db.names("KSFO", 'D');
        assert!(!sids.is_empty());
        let apps = db.names("KSFO", 'F');
        assert!(apps.iter().any(|a| a.starts_with('I')), "{apps:?}");
        // every leg with a fix has a position.
        for r in db.procs.get("KSFO").unwrap() {
            for l in &r.legs {
                assert!(l.fix.is_empty() || (l.lat != 0.0 && l.lon != 0.0), "{r:?}");
            }
        }
        let name = &apps.iter().find(|a| a.starts_with('I')).unwrap().clone();
        let legs = db.assemble("KSFO", 'F', name, None, None);
        assert!(legs.last().is_some_and(|l| l.fix.starts_with("RW")), "{legs:?}");
    }

    #[test]
    fn generated_procedures() {
        // london heathrow has no faa data: every runway end gets an approach and a departure.
        let db = Db::get();
        let apps = db.names("EGLL", 'F');
        assert!(apps.iter().any(|a| a == "G27L"), "{apps:?}");
        assert!(db.names("EGLL", 'D').iter().any(|a| a == "GEN27L"));
        let legs = db.assemble("EGLL", 'F', "G27L", None, Some("IL27L"));
        let ids: Vec<&str> = legs.iter().map(|l| l.fix.as_str()).collect();
        assert_eq!(ids, vec!["IL27L", "IF27L", "FF27L", "RW27L"]);
        // the final is flown on the runway course, about 270 true at heathrow.
        assert!((legs[3].course.unwrap() - 270.0).abs() < 5.0, "{:?}", legs[3]);
        // real data stays real.
        assert!(!db.names("KSFO", 'F').iter().any(|a| is_generated(a)));
        assert_eq!(approach_runway("G27L"), "27L");
        assert!(label('F', "G27L").contains("27L"));
        // the heights are feet above the airport: Mexico City is 7316 ft (2230 m) up.
        let mex = generated("MMMX");
        let fin = mex.iter().find(|r| r.kind == 'F' && r.name == "G05R" && r.trans.is_empty()).expect("G05R");
        let alts: Vec<f64> = fin.legs.iter().map(|l| l.alt1.unwrap()).collect();
        assert_eq!(alts, vec![10300.0, 8900.0, 7400.0], "IF, FAF and threshold of G05R at MMMX");
        // no approach to a water lane (Honolulu's 04W/22W, 08W/26W): only to its runways, titled as they are.
        let hnl: Vec<String> = generated("PHNL").iter().filter(|r| r.kind == 'F' && r.trans.is_empty()).map(|r| r.name.clone()).collect();
        assert!(hnl.contains(&"G22L".to_string()) && hnl.contains(&"G08R".to_string()), "{hnl:?}");
        assert!(hnl.iter().all(|n| !n.ends_with('W')), "{hnl:?}");
    }

    /// The FAA's procedures outside the lower 48 are in the bundle (the CIFP's CAN, PAC, LAM and
    /// SPA areas): Anchorage, Honolulu, San Juan, Guam and Pago Pago have their published ILS.
    #[test]
    fn procedures_beyond_the_lower_48() {
        let db = Db::get();
        for (apt, app) in [("PANC", "I15"), ("PHNL", "I04RY"), ("TJSJ", "I10"), ("PGUM", "I06L"), ("NSTU", "I05")] {
            assert!(db.approach(apt, app).is_some(), "{apt} {app}: {:?}", db.names(apt, 'F'));
            assert!(!db.names(apt, 'F').iter().any(|n| is_generated(n)), "{apt}");
            assert!(db.runway_end(apt, &approach_runway(app)).is_some(), "{apt} {app}");
        }
    }

    /// assets/testdata/cifp_fixture.txt is a cut of the cycle 2612 FAACIFP18 (three approaches,
    /// a sid and the records they reference); cifp_fixture.tsv is what mkcifp.py makes of it.
    const FIXTURE: &str = include_str!("../assets/testdata/cifp_fixture.tsv");

    #[test]
    fn converter_round_trip() {
        // the converter still makes the expected file from the records, where python is installed
        // (python3, or python on windows, where python3 can be a stub that only points at the store).
        let dir = env!("CARGO_MANIFEST_DIR");
        let python = ["python3", "python"].into_iter().find(|p| std::process::Command::new(p).arg("--version").output().is_ok_and(|o| o.status.success()));
        match python {
            Some(py) => {
                let o = std::process::Command::new(py).current_dir(dir).args(["-I", "assets/mkcifp.py", "assets/testdata/cifp_fixture.txt", "-"]).output().unwrap();
                assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
                // the converter writes \n; a windows checkout of the fixture can have \r\n.
                assert!(!o.stdout.contains(&b'\r'), "the converter wrote a carriage return");
                assert_eq!(String::from_utf8_lossy(&o.stdout), FIXTURE.replace('\r', ""));
            }
            None => eprintln!("converter_round_trip: no python3 or python, checking the expected output only"),
        }
        // and the bundled file holds every line of it, so it came from the same converter and cycle.
        let mut text = String::new();
        let _ = flate2::read::GzDecoder::new(&include_bytes!("../assets/cifp.tsv.gz")[..]).read_to_string(&mut text);
        let bundled: std::collections::HashSet<&str> = text.lines().collect();
        for l in FIXTURE.lines() {
            assert!(bundled.contains(l), "{l}");
        }
        // what navdata.rs reads from it.
        let db = Db::parse(FIXTURE);
        // (read the same with windows line endings)
        let crlf = Db::parse(&FIXTURE.replace('\r', "").replace('\n', "\r\n"));
        assert_eq!((crlf.cycle.clone(), crlf.procs.values().map(Vec::len).sum::<usize>(), crlf.fixes.len()), (db.cycle.clone(), db.procs.values().map(Vec::len).sum::<usize>(), db.fixes.len()));
        assert_eq!(db.cycle, Some(Cycle { ident: "2612".into(), from: "2026-11-26".into(), to: "2026-12-24".into() }));
        let a = db.approach("KMRY", "R28LY").unwrap();
        assert_eq!((a.rtype, a.var, a.service.clone()), ('R', 15.0, vec!["LP".to_string(), "LNAV".to_string()]));
        let pp = a.path.as_ref().unwrap();
        assert_eq!((pp.gpa, pp.tch_ft, pp.ref_path.as_str(), pp.channel.as_str()), (3.6, 47.0, "W28A", "61237"));
        let fin = db.procs["KMRY"].iter().find(|r| r.name == "R28LY" && r.trans.is_empty()).unwrap();
        assert_eq!(fin.coded.len(), fin.legs.len());
        let hugon = fin.legs.iter().position(|l| l.fix == "HUGON").unwrap();
        assert_eq!((fin.legs[hugon].alt_desc, fin.legs[hugon].alt1, fin.legs[hugon].alt2), ('V', Some(3200.0), Some(3201.0)));
        assert_eq!((fin.coded[hugon].col(42), fin.coded[hugon].vangle), ('S', Some(-3.6)));
        assert_eq!(fin.coded.last().unwrap().col(43), 'M');
        let hf = db.procs["KMRY"].iter().find(|r| r.trans == "SNS").unwrap();
        let c = hf.coded.last().unwrap();
        assert_eq!((hf.legs.last().unwrap().pt.as_str(), c.turn, c.dist_nm, c.minutes, c.col(43)), ("HF", Some('L'), Some(5.0), None, 'A'));
        // ksfo's ils: the missed approach, its hold, the localizer and the runway.
        let i = db.approach("KSFO", "I28R").unwrap();
        assert_eq!(i.missed.iter().map(|l| l.pt.as_str()).collect::<Vec<_>>(), ["CF", "HM"]);
        assert_eq!((i.missed_coded[0].col(42), i.missed_coded[0].navaid.as_str()), ('M', "SFO"));
        assert_eq!((i.missed_coded[1].turn, i.missed_coded[1].minutes), (Some('R'), Some(1.0)));
        let l = db.localizer("KSFO", "IGWQ").unwrap();
        assert_eq!((l.mhz, l.rwy.as_str(), l.course, l.gs_angle, l.gs_tch_ft, l.decl), (111.7, "28R", Some(297.8), Some(3.0), Some(55.0), 14.0));
        let r = db.runway_end("KSFO", "28R").unwrap();
        assert_eq!((r.elev_ft, r.tch_ft, r.tch_src, r.displaced_ft, r.len_ft), (13.0, Some(55.0), 'I', 300.0, 11870.0));
        // the procedure turn at ccr: its navaid and limit.
        let pi = db.procs["KCCR"].iter().find(|r| r.trans == "COLLI").unwrap();
        let c = pi.coded.last().unwrap();
        assert_eq!((c.navaid.as_str(), c.turn, c.dist_nm), ("CCR", Some('L'), Some(10.0)));
        // its course is on the ccr vor's radials: true by the vor's declination (17e), not kccr's 13e.
        assert_eq!((pi.legs.last().unwrap().course, c.var), (Some(72.6), Some(17.0)));
        assert_eq!(db.approach("KCCR", "S19R").unwrap().var, 13.0);
        // so is ksfo's missed approach on the sfo r-281, and the hold on it at vikyu.
        assert_eq!((i.missed[0].course, i.missed_coded[0].var, i.missed[1].course, i.missed_coded[1].var), (Some(298.1), Some(17.0), Some(298.1), Some(17.0)));
        // a localizer's course is the airport's.
        let fin = db.procs["KSFO"].iter().find(|r| r.name == "I28R" && r.trans.is_empty()).unwrap();
        assert_eq!(fin.coded.last().unwrap().var, None);
        // the sid is read as it always was, without approach columns.
        let sid = db.procs["KSFO"].iter().find(|r| r.name == "SSTIK5" && r.trans == "RW01B").unwrap();
        assert!(sid.coded.is_empty());
        assert_eq!(sid.legs[0].pt, "VA");
    }

    #[test]
    fn labels_and_runways() {
        assert_eq!(approach_label("I28L"), "ILS 28L");
        assert_eq!(approach_label("H10RZ"), "RNP Z 10R");
        assert_eq!(approach_label("R28RY"), "RNAV Y 28R");
        let l = vec!["RW10B".to_string(), "RW28L".to_string()];
        assert_eq!(trans_for(&l, "10R").as_deref(), Some("RW10B"));
        assert_eq!(trans_for(&l, "28L").as_deref(), Some("RW28L"));
        assert_eq!(trans_for(&l, "01L"), None);
    }
}
