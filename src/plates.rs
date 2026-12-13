//! The FAA's approach plates: which chart in the digital Terminal Procedures
//! Publication (d-TPP) is the plate of a coded approach, and a copy of it in the
//! cache to open.
//!
//! The d-TPP is published every 28 days with the CIFP and on the same cycle
//! (2612 runs 26 Nov to 24 Dec 2026 for both). Its index is one XML file,
//! `https://aeronav.faa.gov/d-tpp/<cycle>/xml_data/d-TPP_Metafile.xml` (about
//! 16 MB), listing every chart by airport with its title and PDF name; each plate
//! is a PDF at `https://aeronav.faa.gov/d-tpp/<cycle>/<pdf_name>`. The index
//! gives charts no CIFP identifier for approaches (its faanfd18 field is only
//! filled for departures and arrivals), so a plate is found by its title: the
//! approach type, variant letter and runway the CIFP identifier encodes, as in
//! "ILS OR LOC RWY 28R" for I28R. On cycle 2612 that finds one plate for 9650
//! of the 9654 coded approaches, and a near match for the other 4.
//!
//! The FAA publishes plates as PDF only. They open in the system's viewer;
//! drawing them in the game needs a PDF rasteriser, which is not linked.

// the approach trainer is its user; until it lands only the tests are.
#![cfg_attr(not(test), allow(dead_code))]

use std::collections::HashMap;
use std::path::PathBuf;

const BASE: &str = "https://aeronav.faa.gov/d-tpp";

/// The URL of a cycle's index, like 2612's.
pub fn index_url(cycle: &str) -> String {
    format!("{BASE}/{cycle}/xml_data/d-TPP_Metafile.xml")
}

/// The URL of a chart's PDF.
pub fn pdf_url(cycle: &str, pdf: &str) -> String {
    format!("{BASE}/{cycle}/{pdf}")
}

/// One approach chart in the index.
#[derive(Clone, Debug, PartialEq)]
pub struct Chart {
    /// The plate's title, like ILS OR LOC RWY 28R.
    pub name: String,
    /// Like 00375IL28R.PDF.
    pub pdf: String,
    /// The amendment, like 15B, and its date, like 05/19/2022.
    pub amendment: String,
    pub amendment_date: String,
}

/// A cycle's approach charts by airport.
#[derive(Clone, Debug, Default)]
pub struct Index {
    pub cycle: String,
    /// The effective dates as the index gives them, like "0901Z  11/26/26".
    pub from: String,
    pub to: String,
    charts: HashMap<String, Vec<Chart>>,
}

impl Index {
    /// Reads a d-TPP metafile, keeping its approach charts (chart code IAP).
    pub fn parse(xml: &str) -> Result<Index, String> {
        let doc = roxmltree::Document::parse(xml.trim_start_matches('\u{feff}')).map_err(|e| e.to_string())?;
        let root = doc.root_element();
        if root.tag_name().name() != "digital_tpp" {
            return Err("not a d-TPP metafile".into());
        }
        let attr = |k: &str| root.attribute(k).unwrap_or("").to_string();
        let mut idx = Index { cycle: attr("cycle"), from: attr("from_edate"), to: attr("to_edate"), charts: HashMap::new() };
        for apt in root.descendants().filter(|n| n.has_tag_name("airport_name")) {
            let mut list = Vec::new();
            for r in apt.children().filter(|n| n.has_tag_name("record")) {
                let text = |k: &str| r.children().find(|c| c.has_tag_name(k)).and_then(|c| c.text()).unwrap_or("").trim().to_string();
                if text("chart_code") != "IAP" || text("useraction") == "D" {
                    continue;
                }
                list.push(Chart { name: text("chart_name"), pdf: text("pdf_name"), amendment: text("amdtnum"), amendment_date: text("amdtdate") });
            }
            if list.is_empty() {
                continue;
            }
            for key in [apt.attribute("icao_ident"), apt.attribute("apt_ident")].into_iter().flatten().filter(|k| !k.is_empty()) {
                idx.charts.entry(key.to_string()).or_default().extend(list.iter().cloned());
            }
        }
        Ok(idx)
    }

    /// An airport's approach charts, by ICAO or FAA identifier.
    pub fn charts(&self, apt: &str) -> &[Chart] {
        let faa = apt.strip_prefix('K').filter(|_| apt.len() == 4);
        self.charts.get(apt).or_else(|| faa.and_then(|f| self.charts.get(f))).map(|v| &v[..]).unwrap_or(&[])
    }

    /// The plate of a coded approach: its CIFP identifier (I28R) and route type (I).
    pub fn find(&self, apt: &str, ident: &str, rtype: char) -> Option<Found<'_>> {
        find(self.charts(apt), ident, rtype)
    }
}

/// How sure a match is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Confidence {
    /// The title's type, variant and runway are the identifier's.
    Exact,
    /// The runway matches but the type or variant only nearly does (an RNAV (RNP)
    /// plate for an approach the CIFP codes as RNAV (GPS), a variant letter the
    /// coding lacks, or a plate only for special authorisation). Show it as possibly not the one.
    Probable,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Found<'a> {
    pub chart: &'a Chart,
    pub confidence: Confidence,
}

/// The parts of a plate title that matter for matching.
#[derive(Debug, PartialEq)]
struct Title {
    /// Each "TYPE [variant]" of a title like ILS Z OR LOC Z.
    alts: Vec<(String, Option<char>)>,
    rwy: Option<String>,
    circling: Option<char>,
    /// A plate for special authorisation, a helicopter, a visual or a converging approach.
    special: bool,
}

fn parse_title(n: &str) -> Option<Title> {
    let special = ["(CAT", "(SA CAT", "PRM", "COPTER", "VISUAL", "CONVERGING", "HI-"].iter().any(|k| n.contains(k));
    let mut s = n.trim();
    if s.ends_with(')') {
        if let Some(i) = s.rfind(" (") {
            s = s[..i].trim_end();
        }
    }
    for p in ["COPTER ", "HI-"] {
        s = s.strip_prefix(p).unwrap_or(s).trim_start();
    }
    let (left, rwy, circling) = if let Some((l, r)) = s.split_once(" RWY ").filter(|(_, r)| !r.contains(' ')) {
        (l, Some(r.to_string()), None)
    } else if let Some((l, c)) = s.rsplit_once(' ').filter(|(_, c)| c.len() == 3 && c.bytes().all(|b| b.is_ascii_digit())) {
        // a helicopter approach to a course, like COPTER RNAV (GPS) 285.
        (l, Some(c.to_string()), None)
    } else {
        let (l, c) = s.rsplit_once('-')?;
        let c = c.chars().next().filter(|c| c.is_ascii_uppercase() && s.len() - l.len() == 2)?;
        (l, None, Some(c))
    };
    let alts = left
        .split(" OR ")
        .map(|p| {
            let p = p.trim();
            match p.rsplit_once(' ') {
                Some((t, v)) if v.len() == 1 && v.as_bytes()[0].is_ascii_uppercase() => (t.to_string(), v.chars().next()),
                _ => (p.to_string(), None),
            }
        })
        .collect();
    Some(Title { alts, rwy, circling, special })
}

/// The plate title words for each ARINC route type, best first.
fn family(rtype: char) -> &'static [&'static str] {
    match rtype {
        'I' => &["ILS"],
        'L' => &["LOC", "LOC/DME"],
        'B' => &["LOC BC", "LOC/DME BC"],
        'R' => &["RNAV (GPS)"],
        'H' => &["RNAV (RNP)"],
        'P' => &["GPS"],
        'S' | 'V' => &["VOR", "VOR/DME"],
        'D' => &["VOR/DME", "VOR"],
        'N' => &["NDB", "NDB/DME"],
        'Q' => &["NDB/DME", "NDB"],
        'X' => &["LDA", "LDA/DME"],
        'U' => &["SDF"],
        'G' => &["IGS"],
        'T' => &["TACAN"],
        'J' => &["GLS"],
        _ => &[],
    }
}

/// Titles a plate of another type may carry for the same procedure.
fn neighbours(rtype: char) -> &'static [&'static str] {
    match rtype {
        'R' => &["RNAV (RNP)", "GPS"],
        'H' => &["RNAV (GPS)"],
        'L' => &["ILS", "LDA"],
        'P' => &["RNAV (GPS)"],
        'I' => &["LOC"],
        _ => &[],
    }
}

fn norm_rwy(r: &str) -> &str {
    r.trim_start_matches('0')
}

/// How well a plate title fits a coded approach: 0 not at all, 5 and up exactly.
fn score(ident: &str, rtype: char, t: &Title) -> i32 {
    let (rwy, var, circling) = crate::approachplan::parse_ident(ident);
    let circ_letter = if circling { var } else { None };
    let var = if circling { None } else { var };
    if rwy.is_none() != t.rwy.is_none() {
        return 0;
    }
    if let (Some(c), Some(h)) = (&rwy, &t.rwy) {
        let (c, h) = (norm_rwy(c), norm_rwy(h));
        // 13L/R names both runways of a pair.
        let pair = h.split_once('/').is_some_and(|(a, b)| {
            let num = a.trim_end_matches(['L', 'R', 'C']);
            c == a || c == format!("{num}{b}")
        });
        if c != h && !pair {
            return 0;
        }
    }
    if circ_letter.is_some() && circ_letter != t.circling {
        return 0;
    }
    let fam = family(rtype);
    let mut best = 0;
    for (typ, v) in &t.alts {
        let pos = fam.iter().position(|f| f == typ);
        if let Some(i) = pos.filter(|_| *v == var) {
            best = best.max(10 - i as i32);
        } else if pos.is_some() && var.is_none() {
            best = best.max(3);
        } else if neighbours(rtype).contains(&typ.as_str()) && *v == var {
            best = best.max(2);
        }
    }
    if best > 0 && t.special {
        best -= 5;
    }
    best
}

/// The best plate among an airport's charts; none when nothing fits or two plates fit equally.
pub fn find<'a>(charts: &'a [Chart], ident: &str, rtype: char) -> Option<Found<'a>> {
    let scored: Vec<(i32, &Chart)> = charts.iter().filter_map(|c| Some((score(ident, rtype, &parse_title(&c.name)?), c))).collect();
    let top = scored.iter().map(|s| s.0).max().filter(|t| *t > 0)?;
    let best: Vec<&Chart> = scored.iter().filter(|s| s.0 == top).map(|s| s.1).collect();
    if best.iter().any(|c| c.pdf != best[0].pdf) {
        return None;
    }
    Some(Found { chart: best[0], confidence: if top >= 5 { Confidence::Exact } else { Confidence::Probable } })
}

/// Where plates are kept: the game's cache, by cycle.
pub fn cache_dir() -> PathBuf {
    dirs::cache_dir().unwrap_or_else(|| PathBuf::from(".")).join("fablegame")
}

fn key(cycle: &str, file: &str) -> String {
    format!("plates/{cycle}/{file}")
}

/// A cycle's index, from the cache or downloaded into it. Blocks: call it off the frame loop.
pub fn load_index(fetch: &crate::fetch::Fetcher, cycle: &str) -> anyhow::Result<Index> {
    let data = fetch.get_cached(&key(cycle, "d-TPP_Metafile.xml"), &index_url(cycle))?;
    let idx = Index::parse(&String::from_utf8_lossy(&data)).map_err(anyhow::Error::msg)?;
    if idx.cycle != cycle {
        anyhow::bail!("the index is for cycle {}, not {cycle}", idx.cycle);
    }
    Ok(idx)
}

/// A plate's PDF, from the cache or downloaded into it, as a file to open. Blocks.
pub fn fetch_plate(fetch: &crate::fetch::Fetcher, cycle: &str, chart: &Chart) -> anyhow::Result<PathBuf> {
    // the name comes from the downloaded index: keep it to a plain file name.
    if chart.pdf.is_empty() || !chart.pdf.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'.') || chart.pdf.starts_with('.') {
        anyhow::bail!("odd plate file name {:?}", chart.pdf);
    }
    let k = key(cycle, &chart.pdf);
    let data = fetch.get_cached(&k, &pdf_url(cycle, &chart.pdf))?;
    if !data.starts_with(b"%PDF") {
        let _ = std::fs::remove_file(fetch.root.join(&k));
        anyhow::bail!("{} is not a PDF", chart.pdf);
    }
    Ok(fetch.root.join(k))
}

/// Opens a plate in the system's PDF viewer.
pub fn open(path: &std::path::Path) {
    crate::simbrief::open_in_browser(&path.to_string_lossy());
}

#[cfg(test)]
mod tests {
    use super::*;

    /// assets/testdata/dtpp_fixture.xml: eight airports' approach charts (and one other chart
    /// each) cut from the cycle 2612 d-TPP_Metafile.xml.
    fn index() -> Index {
        Index::parse(include_str!("../assets/testdata/dtpp_fixture.xml")).unwrap()
    }

    #[test]
    fn index_reads_windows_line_endings() {
        // a windows checkout of the fixture can have \r\n: the index is the same.
        let crlf = include_str!("../assets/testdata/dtpp_fixture.xml").replace('\r', "").replace('\n', "\r\n");
        let (a, b) = (index(), Index::parse(&crlf).unwrap());
        assert_eq!((a.cycle.clone(), a.from.clone(), a.to.clone()), (b.cycle.clone(), b.from.clone(), b.to.clone()));
        for (apt, charts) in &a.charts {
            let names = |c: &[Chart]| c.iter().map(|c| (c.name.clone(), c.pdf.clone(), c.amendment.clone())).collect::<Vec<_>>();
            assert_eq!(names(charts), names(&b.charts[apt]), "{apt}");
        }
        assert_eq!(a.charts.len(), b.charts.len());
    }

    fn pdf(idx: &Index, apt: &str, ident: &str, rtype: char) -> Option<(String, Confidence)> {
        idx.find(apt, ident, rtype).map(|f| (f.chart.pdf.clone(), f.confidence))
    }

    #[test]
    fn index_and_urls() {
        let idx = index();
        assert_eq!((idx.cycle.as_str(), idx.from.as_str(), idx.to.as_str()), ("2612", "0901Z  11/26/26", "0901Z  12/24/26"));
        // only approach charts, by either identifier.
        assert!(idx.charts("KSFO").iter().all(|c| c.name != "TAKEOFF MINIMUMS"));
        assert_eq!(idx.charts("KSFO").len(), idx.charts("SFO").len());
        assert_eq!(idx.charts("0H1").len(), 2);
        let ils = idx.charts("KSFO").iter().find(|c| c.pdf == "00375IL28R.PDF").unwrap();
        assert_eq!((ils.name.as_str(), ils.amendment.as_str()), ("ILS OR LOC RWY 28R", "15B"));
        assert_eq!(index_url("2612"), "https://aeronav.faa.gov/d-tpp/2612/xml_data/d-TPP_Metafile.xml");
        assert_eq!(pdf_url("2612", &ils.pdf), "https://aeronav.faa.gov/d-tpp/2612/00375IL28R.PDF");
        assert!(Index::parse("<x/>").is_err());
    }

    #[test]
    fn titles() {
        let t = parse_title("ILS Z OR LOC Z RWY 01L").unwrap();
        assert_eq!(t.alts, [("ILS".to_string(), Some('Z')), ("LOC".to_string(), Some('Z'))]);
        assert_eq!((t.rwy.as_deref(), t.circling, t.special), (Some("01L"), None, false));
        let t = parse_title("ILS RWY 28R (CAT II - III)").unwrap();
        assert_eq!((t.alts.len(), t.rwy.as_deref(), t.special), (1, Some("28R"), true));
        let t = parse_title("RNAV (GPS)-A").unwrap();
        assert_eq!((t.alts[0].0.as_str(), t.rwy, t.circling), ("RNAV (GPS)", None, Some('A')));
        let t = parse_title("COPTER RNAV (GPS) 285").unwrap();
        assert_eq!((t.alts[0].0.as_str(), t.rwy.as_deref(), t.special), ("RNAV (GPS)", Some("285"), true));
        assert_eq!(parse_title("TIPP TOE VISUAL RWY 28L/R").unwrap().rwy.as_deref(), Some("28L/R"));
    }

    #[test]
    fn matching() {
        let idx = index();
        let exact = |f: &str| Some((f.to_string(), Confidence::Exact));
        // the plain plate, not its special authorisation sisters.
        assert_eq!(pdf(&idx, "KSFO", "I28R", 'I'), exact("00375IL28R.PDF"));
        assert_eq!(pdf(&idx, "KSFO", "L28R", 'L'), exact("00375IL28R.PDF"));
        assert_eq!(pdf(&idx, "KSFO", "R28RZ", 'R'), exact("00375RZ28R.PDF"));
        assert_eq!(pdf(&idx, "KSFO", "H28RY", 'H'), exact("00375RRY28R.PDF"));
        assert_eq!(pdf(&idx, "KMRY", "R28LY", 'R'), exact("00271RY28L.PDF"));
        assert_eq!(pdf(&idx, "KMRY", "L28L", 'L'), exact("00271L28L.PDF"));
        assert_eq!(pdf(&idx, "KCCR", "S19R", 'S'), exact("05320V19R.PDF"));
        assert_eq!(pdf(&idx, "KCCR", "X19R", 'X'), exact("05320LDA19R.PDF"));
        assert_eq!(pdf(&idx, "0H1", "RNV-B", 'R'), exact("10685RB.PDF"));
        // the four approaches on cycle 2612 whose plate is only a near match.
        assert_eq!(pdf(&idx, "KAPC", "I01L", 'I').map(|p| p.1), Some(Confidence::Probable));
        assert_eq!(pdf(&idx, "KCNM", "L03", 'L').map(|p| p.1), Some(Confidence::Probable));
        assert_eq!(pdf(&idx, "KGUC", "R07", 'R').map(|p| p.1), Some(Confidence::Probable));
        assert_eq!(pdf(&idx, "KGUC", "R25", 'R').map(|p| p.1), Some(Confidence::Probable));
        // no plate for a runway or airport it does not list.
        assert_eq!(pdf(&idx, "KSFO", "I10L", 'I'), None);
        assert_eq!(pdf(&idx, "KLAX", "I24R", 'I'), None);
    }

    /// Every plate the index names for an approach in the bundled data at the fixture's airports.
    #[test]
    fn fixture_airports_all_match() {
        let idx = index();
        let db = crate::navdata::Db::get();
        for apt in ["KSFO", "KMRY", "KCCR", "KOAK", "0H1"] {
            for a in &db.approaches[apt] {
                let f = idx.find(apt, &a.name, a.rtype);
                assert_eq!(f.map(|f| f.confidence), Some(Confidence::Exact), "{apt} {}", a.name);
            }
        }
    }
}
