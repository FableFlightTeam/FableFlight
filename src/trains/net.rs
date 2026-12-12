//! The railway network the trains run on, read and joined up on a thread of
//! its own from the same OpenMapTiles vector tiles the scenery is made of
//! (data © OpenStreetMap contributors, ODbL):
//!
//! - the track: the zoom-14 tiles' `transportation` lines of class `rail`
//!   (subclasses rail, narrow_gauge, preserved) and `transit` (light_rail,
//!   subway, tram), with their bridges and tunnels (`brunnel`) and service
//!   tracks (`service`: yard, siding, spur, crossover), laid on the ground
//!   exactly as roads.rs lays the drawn ribbons (`roads::lay`: the same
//!   resampling, graded profile and bridge decks, from the same elevation),
//!   so the wheels run on the rails that are drawn;
//! - main lines: the tiles carry no OSM `usage`, but the zoom-9 tiles keep
//!   only the main lines (OpenMapTiles drops branch lines and sidings at low
//!   zoom), so a line that the zoom-9 tiles also have is a main line;
//! - stations: the `poi` layer's class `railway` points (subclass station,
//!   halt, tram_stop, subway), put on the tracks beside them.
//!
//! The lines are cut into pieces by the tiles and by OSM's ways; pieces whose
//! ends meet are joined into `Chain`s, running straight on through each
//! junction (the two legs most nearly in line), the other legs ending there
//! and linked to the place on the chain they meet (`Link`): a train leaving
//! a chain's end goes on along a link, and one passing a switch may turn off
//! onto the leg (`Turn`). Double track (another chain of the same kind a few
//! metres to one side, along most of its length) is worked one way a track,
//! on the side the country's railways run (left in Britain, France,
//! Belgium, Switzerland, Italy, Sweden, Portugal and where the roads keep
//! left; right elsewhere; the metros and trams keep to the road's side);
//! single track either way, one train at a time.
//!
//! Everything here depends only on the tiles, never on when they were asked
//! for, so the same place always has the same railway.

use crate::buildings::Ctx;
use crate::geo::{self, TileId};
use crate::roads;
use crate::sources::*;
use glam::{DVec2, DVec3};
use std::collections::HashMap;
use std::sync::{mpsc, Arc};

/// Zoom of the track tiles.
pub const Z: u8 = DATA_ZOOM;
/// Within this of the camera the track's heights are those the scenery's
/// ribbons are drawn at (the levelled elevation the detail tiles use); beyond
/// it, from the coarser elevation (no ribbons are drawn that far off).
const EXACT_R: f64 = 7000.0;
/// Zoom whose tiles keep only the main lines.
const ZMAIN: u8 = 9;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Line {
    Main,
    Branch,
    Narrow,
    Heritage,
    Light,
    Metro,
    Tram,
}
impl Line {
    /// Lines of one family join up; trains keep to their family's.
    pub fn family(self) -> u8 {
        match self {
            Line::Main | Line::Branch | Line::Narrow | Line::Heritage => 0,
            Line::Light | Line::Tram => 1,
            Line::Metro => 2,
        }
    }
    fn of(kind: u8) -> Line {
        match kind {
            RS_NARROW => Line::Narrow,
            RS_HERITAGE => Line::Heritage,
            RS_LIGHT => Line::Light,
            RS_SUBWAY => Line::Metro,
            RS_TRAM => Line::Tram,
            _ => Line::Branch,
        }
    }
}

/// A piece of track in one tile, laid (planet frame, on the rails).
pub(crate) struct Piece {
    pts: Vec<DVec3>,
    kind: u8,
    service: u8,
    hidden: bool,
    bridge: bool,
    /// each end on the tile's edge
    edge: [bool; 2],
}

/// A railway station, halt, tram stop or metro station (`Stop::kind`).
struct Station {
    at: DVec3,
    kind: u8,
}
pub const ST_STATION: u8 = 0;
pub const ST_HALT: u8 = 1;
pub const ST_TRAM: u8 = 2;
pub const ST_METRO: u8 = 3;

pub struct TileTracks {
    pieces: Vec<Piece>,
    stations: Vec<Station>,
}

/// Where a train goes on: onto `chain` at `s`, running `dir` (+1 up the chain).
#[derive(Clone, Copy, Debug)]
pub struct Link {
    pub chain: u32,
    pub s: f64,
    pub dir: i8,
}

/// A switch along a chain: a train passing `s` running `dir` may turn off `to`.
#[derive(Clone, Copy, Debug)]
pub struct Turn {
    pub s: f64,
    pub dir: i8,
    pub to: Link,
}

/// A place to stop along a chain: the platform's middle.
#[derive(Clone, Copy, Debug)]
pub struct Stop {
    pub s: f64,
    pub kind: u8,
    /// a big station (four or more tracks by it): the expresses stop too
    pub major: bool,
}

pub const END_JOINED: u8 = 0;
pub const END_BUFFER: u8 = 1;
pub const END_OPEN: u8 = 2;

pub struct Chain {
    /// on the rails, planet frame
    pub pts: Vec<DVec3>,
    /// the region's plane (m east, north of its origin)
    pub p2: Vec<DVec2>,
    pub cum: Vec<f64>,
    pub len: f64,
    /// each segment: 1 in a tunnel, 2 on a bridge
    pub seg: Vec<u8>,
    /// each point: how fast its curve may be taken (m/s)
    pub vlim: Vec<f32>,
    pub line: Line,
    pub closed: bool,
    /// the way the trains run: +1 up the chain, -1 down it, 0 either (single track)
    pub dir: i8,
    /// each end: END_JOINED (links), END_BUFFER (a dead end), END_OPEN (beyond what was read)
    pub end: [u8; 2],
    pub links: [Vec<Link>; 2],
    pub turns: Vec<Turn>,
    pub stops: Vec<Stop>,
    pub seed: u64,
    pub electric: bool,
}

impl Chain {
    /// Index of the segment `s` is on (and `s` wrapped round a loop).
    pub fn seg_at(&self, s: f64) -> (usize, f64) {
        let s = if self.closed { s.rem_euclid(self.len) } else { s.clamp(0.0, self.len) };
        let i = self.cum.partition_point(|&c| c <= s).clamp(1, self.pts.len() - 1) - 1;
        (i, s)
    }
    /// The point `s` along, and the way on (unit).
    pub fn at(&self, s: f64) -> (DVec3, DVec3) {
        let (i, s) = self.seg_at(s);
        let (a, b) = (self.pts[i], self.pts[i + 1]);
        let l = (self.cum[i + 1] - self.cum[i]).max(1e-6);
        let t = ((s - self.cum[i]) / l).clamp(0.0, 1.0);
        (a + (b - a) * t, (b - a) / l)
    }
    pub fn p2_at(&self, s: f64) -> (DVec2, DVec2) {
        let (i, s) = self.seg_at(s);
        let (a, b) = (self.p2[i], self.p2[i + 1]);
        let l = (self.cum[i + 1] - self.cum[i]).max(1e-6);
        let t = ((s - self.cum[i]) / l).clamp(0.0, 1.0);
        (a + (b - a) * t, (b - a).normalize_or_zero())
    }
    /// Is the track at `s` in a tunnel?
    pub fn hidden(&self, s: f64) -> bool {
        self.seg[self.seg_at(s).0] & 1 != 0
    }
    /// Distance from `s` to the end a train running `dir` comes to (infinite round a loop).
    pub fn to_end(&self, s: f64, dir: i8) -> f64 {
        if self.closed {
            f64::INFINITY
        } else if dir > 0 {
            self.len - s
        } else {
            s
        }
    }
}

/// A service track (yard, siding, spur) where rolling stock stands.
pub struct Siding {
    pub pts: Vec<DVec3>,
    pub cum: Vec<f64>,
    pub len: f64,
    pub seed: u64,
}
impl Siding {
    pub fn at(&self, s: f64) -> (DVec3, DVec3) {
        let s = s.clamp(0.0, self.len);
        let i = self.cum.partition_point(|&c| c <= s).clamp(1, self.pts.len() - 1) - 1;
        let (a, b) = (self.pts[i], self.pts[i + 1]);
        let l = (self.cum[i + 1] - self.cum[i]).max(1e-6);
        (a + (b - a) * ((s - self.cum[i]) / l).clamp(0.0, 1.0), (b - a) / l)
    }
}

pub struct Net {
    pub centre: (u32, u32),
    pub origin: DVec3,
    east: DVec3,
    north: DVec3,
    pub chains: Vec<Chain>,
    pub sidings: Vec<Siding>,
    /// segments by 100 m cell: (chain, segment)
    grid: HashMap<(i32, i32), Vec<(u32, u32)>>,
}

const CELL: f64 = 100.0;

pub fn hash(mut h: u64) -> u64 {
    h = h.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    h ^= h >> 31;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    (h ^ (h >> 29)) | 1
}
fn unit(h: u64) -> f64 {
    (hash(h) >> 11) as f64 / (1u64 << 53) as f64
}

fn seg_dist(p: DVec2, a: DVec2, b: DVec2) -> (f64, f64) {
    let d = b - a;
    let t = ((p - a).dot(d) / d.length_squared().max(1e-12)).clamp(0.0, 1.0);
    ((a + d * t - p).length(), t)
}

impl Net {
    pub fn to2(&self, p: DVec3) -> DVec2 {
        let d = p - self.origin;
        DVec2::new(d.dot(self.east), d.dot(self.north))
    }

    /// The nearest track of a family (any if None) within `r` of `p`:
    /// (chain, distance along, how far off, the way on).
    pub fn nearest(&self, p: DVec2, r: f64, family: Option<u8>, skip: Option<u32>) -> Option<(u32, f64, f64, DVec2)> {
        let mut best: Option<(u32, f64, f64, DVec2)> = None;
        let (cx, cy) = ((p.x / CELL).floor() as i32, (p.y / CELL).floor() as i32);
        let k = (r / CELL).ceil() as i32;
        for dy in -k..=k {
            for dx in -k..=k {
                let Some(list) = self.grid.get(&(cx + dx, cy + dy)) else { continue };
                for &(c, i) in list {
                    if Some(c) == skip {
                        continue;
                    }
                    let ch = &self.chains[c as usize];
                    if family.is_some_and(|f| ch.line.family() != f) {
                        continue;
                    }
                    let (a, b) = (ch.p2[i as usize], ch.p2[i as usize + 1]);
                    let (d, t) = seg_dist(p, a, b);
                    if d < r && best.is_none_or(|x| d < x.2) {
                        let s = ch.cum[i as usize] + (ch.cum[i as usize + 1] - ch.cum[i as usize]) * t;
                        best = Some((c, s, d, (b - a).normalize_or_zero()));
                    }
                }
            }
        }
        best
    }

    /// Every track segment of a family within `r` of `p`, each (chain, distance along, off, the way on).
    fn near_all(&self, p: DVec2, r: f64, family: u8, out: &mut Vec<(u32, f64, f64, DVec2)>) {
        out.clear();
        let (cx, cy) = ((p.x / CELL).floor() as i32, (p.y / CELL).floor() as i32);
        let k = (r / CELL).ceil() as i32;
        for dy in -k..=k {
            for dx in -k..=k {
                let Some(list) = self.grid.get(&(cx + dx, cy + dy)) else { continue };
                for &(c, i) in list {
                    let ch = &self.chains[c as usize];
                    if ch.line.family() != family {
                        continue;
                    }
                    let (a, b) = (ch.p2[i as usize], ch.p2[i as usize + 1]);
                    let (d, t) = seg_dist(p, a, b);
                    if d < r {
                        let s = ch.cum[i as usize] + (ch.cum[i as usize + 1] - ch.cum[i as usize]) * t;
                        // (One a chain: its nearest segment.)
                        if let Some(e) = out.iter_mut().find(|e| e.0 == c) {
                            if d < e.2 {
                                *e = (c, s, d, (b - a).normalize_or_zero());
                            }
                        } else {
                            out.push((c, s, d, (b - a).normalize_or_zero()));
                        }
                    }
                }
            }
        }
    }
}

// --------------------------------------------------------------- reading

fn ctx(src: &Sources, id: TileId, ext: f32, exact: bool) -> Ctx {
    let (clat, clon) = id.lat_lon(0.5, 0.5);
    let elev = if exact {
        src.elev(id).ok()
    } else {
        // From the zoom-12 tile it lies in, resampled (no new downloads).
        let (a, ox, oy, sc) = id.ancestor(12);
        src.elev_raw(a).ok().map(|t| {
            const N: usize = 48;
            let mut h = Vec::with_capacity(N * N);
            for y in 0..N {
                for x in 0..N {
                    h.push(t.sample(ox + (x as f64 + 0.5) / N as f64 * sc, oy + (y as f64 + 0.5) / N as f64 * sc));
                }
            }
            Arc::new(ElevTile { h, n: N, pad: 0 })
        })
    };
    Ctx {
        id,
        ext,
        unit_m: (id.width_m() / ext as f64) as f32,
        center: geo::lla_to_pos(clat, clon, 0.0),
        elev,
        atlas: Vec::new(),
        lat: clat.to_degrees(),
        lon: clon.to_degrees(),
        region: crate::buildings::region(clat.to_degrees(), clon.to_degrees()),
    }
}

/// One tile's track, laid, and its stations.
fn read_tile(src: &Sources, id: TileId, exact: bool) -> TileTracks {
    let mut out = TileTracks { pieces: Vec::new(), stations: Vec::new() };
    let Ok((vt, poi)) = src.vector_lines(id) else { return out };
    let ext = vt.extent;
    if !vt.roads.iter().any(|l| l.class == RC_RAIL) {
        return out;
    }
    let cx = ctx(src, id, ext, exact);
    let um = cx.unit_m;
    let bridges = [roads::bridge_pieces(&vt, false), roads::bridge_pieces(&vt, true)];
    let on_edge = |p: [f32; 2]| p[0] <= 0.01 || p[1] <= 0.01 || p[0] >= ext - 0.01 || p[1] >= ext - 0.01;
    for line in vt.roads.iter().filter(|l| l.class == RC_RAIL && l.sub & 7 != RS_OTHER && l.sub >> 3 != RSV_CROSSOVER) {
        let own = &bridges[rail_transit(line.sub) as usize];
        for piece in roads::clip(&line.pts, ext) {
            let edge = [on_edge(piece[0]), on_edge(piece[piece.len() - 1])];
            for (piece, auto) in roads::spans(line, piece, &vt, um) {
                let Some(l) = roads::lay(&cx, src, own, line, &piece, auto) else { continue };
                let lift = l.ribbon();
                let pts = l.pts.iter().zip(&l.zs).map(|(p, z)| cx.center + cx.pos(*p, z + lift).as_dvec3()).collect();
                // (A water span inside the piece starts and ends off the tile's edge.)
                let e = [edge[0] && on_edge(piece[0]), edge[1] && on_edge(piece[piece.len() - 1])];
                out.pieces.push(Piece { pts, kind: line.sub & 7, service: line.sub >> 3, hidden: line.brunnel == 2, bridge: l.bridge, edge: e });
            }
        }
    }
    if let Some(l) = poi {
        for f in &l.features {
            if f.props.get("class").and_then(|v| v.str()) != Some("railway") {
                continue;
            }
            let kind = match f.props.get("subclass").and_then(|v| v.str()) {
                Some("station") => ST_STATION,
                Some("halt") => ST_HALT,
                Some("tram_stop") => ST_TRAM,
                Some("subway") => ST_METRO,
                _ => continue,
            };
            if let Some(p) = f.rings.first().and_then(|r| r.first()) {
                if (0.0..=l.extent).contains(&p[0]) && (0.0..=l.extent).contains(&p[1]) {
                    let (la, lo) = id.lat_lon(p[0] as f64 / l.extent as f64, p[1] as f64 / l.extent as f64);
                    out.stations.push(Station { at: geo::lla_to_pos(la, lo, 0.0), kind });
                }
            }
        }
    }
    out
}

/// The main lines of a zoom-9 tile, as (lon, lat) degree polylines.
fn read_main(src: &Sources, id: TileId) -> Vec<Vec<DVec2>> {
    let Ok(layers) = src.vector_layers(id, &["transportation"]) else { return Vec::new() };
    let Some(l) = layers.get("transportation") else { return Vec::new() };
    let mut out = Vec::new();
    for f in &l.features {
        let p = |k: &str| f.props.get(k).and_then(|v| v.str());
        if f.kind != 2 || p("class") != Some("rail") || p("subclass") != Some("rail") {
            continue;
        }
        for r in &f.rings {
            out.push(
                r.iter()
                    .map(|q| {
                        let (la, lo) = id.lat_lon(q[0] as f64 / l.extent as f64, q[1] as f64 / l.extent as f64);
                        DVec2::new(lo.to_degrees(), la.to_degrees())
                    })
                    .collect(),
            );
        }
    }
    out
}

/// Do the railways run on the left here (double track: each train on the left-hand line)?
pub fn rail_left(lat: f64, lon: f64) -> bool {
    let b = |la0: f64, la1: f64, lo0: f64, lo1: f64| lat >= la0 && lat <= la1 && lon >= lo0 && lon <= lo1;
    roads::drives_left(lat, lon)
        // (Rough boxes.) France but Alsace-Moselle, Belgium, Switzerland,
        // Italy, Sweden, Portugal.
        || (b(42.3, 49.6, -5.0, 7.7) && !(lon > 6.8 && lat > 47.4)) || b(49.6, 51.1, -2.0, 4.3)
        || b(49.5, 51.5, 2.5, 6.4)
        || b(45.8, 47.6, 6.0, 10.5)
        || b(36.6, 47.1, 6.6, 13.8) || b(37.0, 41.8, 13.8, 18.6)
        || b(55.3, 63.0, 11.0, 19.5) || b(63.0, 69.1, 12.0, 23.5)
        || b(36.9, 42.2, -9.6, -6.2)
}

// --------------------------------------------------------------- joining up

/// Builds the network from the tiles round `centre` and the main lines.
pub fn build(centre: (u32, u32), tiles: &[Arc<TileTracks>], main: &[Arc<Vec<Vec<DVec2>>>]) -> Net {
    let c = TileId::new(Z, centre.0, centre.1);
    let (clat, clon) = c.lat_lon(0.5, 0.5);
    let origin = geo::lla_to_pos(clat, clon, 0.0);
    let (east, north, _) = geo::enu(origin);
    let mut net = Net { centre, origin, east, north, chains: Vec::new(), sidings: Vec::new(), grid: HashMap::new() };
    let left_rail = rail_left(clat.to_degrees(), clon.to_degrees());
    let left_road = roads::drives_left(clat.to_degrees(), clon.to_degrees());
    let americas = clon.to_degrees() < -30.0;

    // The running lines' pieces, and the service tracks' (as sidings).
    let mut pieces: Vec<&Piece> = Vec::new();
    for t in tiles {
        for p in &t.pieces {
            if p.pts.len() < 2 {
                continue;
            }
            if p.service == 0 {
                pieces.push(p);
            } else if p.kind <= RS_NARROW && !p.hidden {
                let mut cum = vec![0.0];
                for w in p.pts.windows(2) {
                    cum.push(cum.last().unwrap() + (w[1] - w[0]).length());
                }
                let len = *cum.last().unwrap();
                if len > 60.0 {
                    let (la, lo, _) = geo::pos_to_lla(p.pts[p.pts.len() / 2]);
                    let seed = hash(((la.to_degrees() * 1e4).round() as i64 as u64) << 24 ^ (lo.to_degrees() * 1e4).round() as i64 as u64);
                    net.sidings.push(Siding { pts: p.pts.clone(), cum, len, seed });
                }
            }
        }
    }
    let p2: Vec<Vec<DVec2>> = pieces.iter().map(|p| p.pts.iter().map(|q| net.to2(*q)).collect()).collect();

    // Piece ends meeting at nodes (within 2 m).
    struct End {
        piece: usize,
        end: usize,
        p: DVec2,
        out: DVec2,
    }
    let mut ends: Vec<End> = Vec::new();
    for (i, pts) in p2.iter().enumerate() {
        for end in 0..2 {
            let (p, mut q) = if end == 0 { (pts[0], pts[1]) } else { (pts[pts.len() - 1], pts[pts.len() - 2]) };
            // (The way out of the node into the piece, some 8 m in.)
            let it: Box<dyn Iterator<Item = &DVec2>> = if end == 0 { Box::new(pts.iter()) } else { Box::new(pts.iter().rev()) };
            for r in it {
                q = *r;
                if (q - p).length() > 8.0 {
                    break;
                }
            }
            ends.push(End { piece: i, end, p, out: (q - p).normalize_or_zero() });
        }
    }
    let mut node_of = vec![usize::MAX; ends.len()];
    let mut nodes: Vec<Vec<usize>> = Vec::new();
    {
        let mut g: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
        for (k, e) in ends.iter().enumerate() {
            let (gx, gy) = ((e.p.x / 2.0).floor() as i64, (e.p.y / 2.0).floor() as i64);
            let mut found = None;
            'f: for dy in -1..=1 {
                for dx in -1..=1 {
                    if let Some(l) = g.get(&(gx + dx, gy + dy)) {
                        for &n in l {
                            if (ends[nodes[n][0]].p - e.p).length() < 2.0 {
                                found = Some(n);
                                break 'f;
                            }
                        }
                    }
                }
            }
            let n = found.unwrap_or_else(|| {
                nodes.push(Vec::new());
                g.entry((gx, gy)).or_default().push(nodes.len() - 1);
                nodes.len() - 1
            });
            nodes[n].push(k);
            node_of[k] = n;
        }
    }
    // Through each node, the two legs most nearly in line run on.
    let mut pair = vec![usize::MAX; ends.len()];
    for legs in &nodes {
        let mut cand: Vec<(f64, usize, usize)> = Vec::new();
        for (x, &a) in legs.iter().enumerate() {
            for &b in &legs[x + 1..] {
                if ends[a].piece == ends[b].piece || pieces[ends[a].piece].kind != pieces[ends[b].piece].kind {
                    continue;
                }
                let d = ends[a].out.dot(ends[b].out);
                if d < -0.8 {
                    cand.push((d, a, b));
                }
            }
        }
        cand.sort_by(|x, y| x.0.total_cmp(&y.0));
        for (_, a, b) in cand {
            if pair[a] == usize::MAX && pair[b] == usize::MAX {
                pair[a] = b;
                pair[b] = a;
            }
        }
    }
    // Walk the pieces into chains.
    let mut used = vec![false; pieces.len()];
    let mut raw: Vec<(Vec<usize>, Vec<bool>, bool, [usize; 2])> = Vec::new();
    let walk = |start: usize, used: &mut Vec<bool>| -> (Vec<usize>, Vec<bool>, bool, usize) {
        // From piece-end `start` (an end with nothing paired, or any on a loop).
        let (mut seq, mut rev) = (Vec::new(), Vec::new());
        let mut e = start;
        let closed = loop {
            let pi = ends[e].piece;
            if used[pi] {
                break true;
            }
            used[pi] = true;
            seq.push(pi);
            rev.push(ends[e].end == 1);
            let other = pi * 2 + (1 - ends[e].end);
            if pair[other] == usize::MAX {
                return (seq, rev, false, other);
            }
            e = pair[other];
        };
        (seq, rev, closed, e)
    };
    for k in 0..ends.len() {
        if pair[k] == usize::MAX && !used[ends[k].piece] {
            let (seq, rev, closed, last) = walk(k, &mut used);
            raw.push((seq, rev, closed, [k, last]));
        }
    }
    for k in 0..ends.len() {
        if !used[ends[k].piece] {
            let (seq, rev, _, last) = walk(k, &mut used);
            raw.push((seq, rev, true, [k, last]));
        }
    }
    // The chains' points.
    for (seq, rev, closed, ends_at) in &raw {
        let mut pts: Vec<DVec3> = Vec::new();
        let mut q2: Vec<DVec2> = Vec::new();
        let mut seg: Vec<u8> = Vec::new();
        for (&pi, &r) in seq.iter().zip(rev) {
            let p = pieces[pi];
            let f = (p.hidden as u8) | (p.bridge as u8) << 1;
            let n = p.pts.len();
            for j in 0..n {
                let k = if r { n - 1 - j } else { j };
                let (a, b) = (p.pts[k], p2[pi][k]);
                if let Some(l) = q2.last() {
                    if (*l - b).length() < 0.3 {
                        continue;
                    }
                    seg.push(if j == 0 { seg.last().copied().unwrap_or(f) } else { f });
                }
                pts.push(a);
                q2.push(b);
            }
        }
        if *closed && pts.len() > 2 {
            let (a, b) = (pts[0], q2[0]);
            if (q2[q2.len() - 1] - b).length() > 0.3 {
                pts.push(a);
                q2.push(b);
                seg.push(*seg.last().unwrap());
            } else {
                let l = pts.len() - 1;
                pts[l] = a;
                q2[l] = b;
            }
        }
        if pts.len() < 2 {
            continue;
        }
        let mut cum = vec![0.0];
        for w in pts.windows(2) {
            cum.push(cum.last().unwrap() + (w[1] - w[0]).length());
        }
        let len = *cum.last().unwrap();
        if len < 15.0 {
            continue;
        }
        let kind = pieces[seq[0]].kind;
        let line = Line::of(kind);
        let mid = geo::pos_to_lla(pts[pts.len() / 2]);
        let seed = hash(((mid.0.to_degrees() * 200.0).round() as i64 as u64) << 20 ^ ((mid.1.to_degrees() * 200.0).round() as i64 as u64) ^ (kind as u64) << 50);
        // (Ends: on a tile edge with nothing there is the edge of what was read.)
        let end_kind = |e: usize| {
            let en = &ends[e];
            let p = pieces[en.piece];
            if nodes[node_of[e]].len() > 1 {
                END_JOINED
            } else if p.edge[en.end] {
                END_OPEN
            } else {
                END_BUFFER
            }
        };
        let end = if *closed { [END_JOINED; 2] } else { [end_kind(ends_at[0]), end_kind(ends_at[1])] };
        net.chains.push(Chain { pts, p2: q2, cum, len, seg, vlim: Vec::new(), line, closed: *closed, dir: 0, end, links: [Vec::new(), Vec::new()], turns: Vec::new(), stops: Vec::new(), seed, electric: false });
    }
    // The grid of segments.
    for (ci, ch) in net.chains.iter().enumerate() {
        for i in 0..ch.p2.len() - 1 {
            let (a, b) = (ch.p2[i], ch.p2[i + 1]);
            let (x0, x1) = (((a.x.min(b.x) - 3.0) / CELL).floor() as i32, ((a.x.max(b.x) + 3.0) / CELL).floor() as i32);
            let (y0, y1) = (((a.y.min(b.y) - 3.0) / CELL).floor() as i32, ((a.y.max(b.y) + 3.0) / CELL).floor() as i32);
            for y in y0..=y1 {
                for x in x0..=x1 {
                    net.grid.entry((x, y)).or_default().push((ci as u32, i as u32));
                }
            }
        }
    }
    // Main lines: what the zoom-9 tiles have too (they draw them coarsely).
    let mains: Vec<Vec<DVec2>> = main.iter().flat_map(|m| m.iter()).map(|l| l.iter().map(|q| net.to2(geo::lla_to_pos(q.y.to_radians(), q.x.to_radians(), 0.0))).collect()).collect();
    let mut mgrid: HashMap<(i32, i32), Vec<(usize, usize)>> = HashMap::new();
    for (li, l) in mains.iter().enumerate() {
        for i in 0..l.len().saturating_sub(1) {
            let (a, b) = (l[i], l[i + 1]);
            if a.length() > 60_000.0 && b.length() > 60_000.0 {
                continue;
            }
            let (x0, x1) = ((a.x.min(b.x) / 500.0).floor() as i32 - 1, (a.x.max(b.x) / 500.0).floor() as i32 + 1);
            let (y0, y1) = ((a.y.min(b.y) / 500.0).floor() as i32 - 1, (a.y.max(b.y) / 500.0).floor() as i32 + 1);
            if (x1 - x0) * (y1 - y0) > 4000 {
                continue;
            }
            for y in y0..=y1 {
                for x in x0..=x1 {
                    mgrid.entry((x, y)).or_default().push((li, i));
                }
            }
        }
    }
    let near_main = |p: DVec2| {
        mgrid.get(&((p.x / 500.0).floor() as i32, (p.y / 500.0).floor() as i32)).is_some_and(|l| l.iter().any(|&(li, i)| seg_dist(p, mains[li][i], mains[li][i + 1]).0 < 150.0))
    };
    for ch in net.chains.iter_mut() {
        if ch.line == Line::Branch {
            let n = (ch.len / 100.0).ceil().max(1.0) as usize;
            let hits = (0..n).filter(|k| near_main(ch.p2_at((*k as f64 + 0.5) / n as f64 * ch.len).0)).count();
            if hits as f64 >= 0.6 * n as f64 {
                ch.line = Line::Main;
            }
        }
        ch.electric = match ch.line {
            Line::Main => !americas,
            Line::Branch => !americas && unit(ch.seed ^ 0xe1) < 0.55,
            Line::Narrow | Line::Heritage => false,
            _ => true,
        };
    }
    // Curves' speed limits: the radius over some 25 m either side.
    for ch in net.chains.iter_mut() {
        let n = ch.pts.len();
        let mut v = vec![0f32; n];
        let a_lat = match ch.line {
            Line::Tram | Line::Light => 1.0,
            _ => 1.1,
        };
        let (mut j, mut k) = (0usize, 0usize);
        for i in 0..n {
            while j + 1 < i && ch.cum[i] - ch.cum[j + 1] > 25.0 {
                j += 1;
            }
            k = k.max(i);
            while k + 1 < n && ch.cum[k] - ch.cum[i] < 25.0 {
                k += 1;
            }
            let (a, b) = (ch.p2[i] - ch.p2[j], ch.p2[k] - ch.p2[i]);
            let ang = if a.length() > 1.0 && b.length() > 1.0 { a.normalize().angle_to(b.normalize()).abs() } else { 0.0 };
            // (The chords either side turn through half the arc's angle each.)
            let r = if ang > 1e-4 { (ch.cum[k] - ch.cum[j]) / (2.0 * ang) } else { 1e6 };
            v[i] = (a_lat * r).sqrt().clamp(6.0, 90.0) as f32;
        }
        ch.vlim = v;
    }
    // Links at the chains' ends, and the switches they make along the chains they meet.
    let mut near = Vec::new();
    let mut turns: Vec<(u32, Turn)> = Vec::new();
    for ci in 0..net.chains.len() {
        let (closed, len, fam) = (net.chains[ci].closed, net.chains[ci].len, net.chains[ci].line.family());
        if closed {
            continue;
        }
        for e in 0..2 {
            let (p, out) = if e == 0 {
                let (p, t) = net.chains[ci].p2_at(0.0);
                (p, -t)
            } else {
                let (p, t) = net.chains[ci].p2_at(len);
                (p, t)
            };
            net.near_all(p, 2.5, fam, &mut near);
            let mut links = Vec::new();
            for &(c, s, _, t) in &near {
                let other = &net.chains[c as usize];
                // (Not itself, unless far along it: a loop's other end, a balloon.)
                if c as usize == ci && (s - if e == 0 { 0.0 } else { len }).abs() < 50.0 {
                    continue;
                }
                let d = out.dot(t);
                if d.abs() < 0.8 {
                    continue;
                }
                let s = s.clamp(0.0, other.len);
                // (Not straight off the other's end: two legs of one switch.)
                if !other.closed && (s < 1.0 && d < 0.0 || s > other.len - 1.0 && d > 0.0) {
                    continue;
                }
                links.push(Link { chain: c, s, dir: if d > 0.0 { 1 } else { -1 } });
                let into = Link { chain: ci as u32, s: if e == 0 { 0.0 } else { len }, dir: if e == 0 { 1 } else { -1 } };
                if s > 1.0 && s < other.len - 1.0 || other.closed {
                    turns.push((c, Turn { s, dir: if d > 0.0 { -1 } else { 1 }, to: into }));
                }
            }
            // (Straightest first.)
            links.sort_by(|a, b| {
                let ta = net.chains[a.chain as usize].p2_at(a.s).1.dot(out).abs();
                let tb = net.chains[b.chain as usize].p2_at(b.s).1.dot(out).abs();
                tb.total_cmp(&ta)
            });
            let ch = &mut net.chains[ci];
            if !links.is_empty() {
                ch.end[e] = END_JOINED;
            } else if ch.end[e] == END_JOINED {
                ch.end[e] = END_BUFFER;
            }
            ch.links[e] = links;
        }
    }
    for (c, t) in turns {
        net.chains[c as usize].turns.push(t);
    }
    for ch in net.chains.iter_mut() {
        ch.turns.sort_by(|a, b| a.s.total_cmp(&b.s));
    }
    // Double track: worked one way a line, on the country's side.
    let mut dirs = vec![0i8; net.chains.len()];
    for (ci, ch) in net.chains.iter().enumerate() {
        let n = (ch.len / 40.0).ceil().max(2.0) as usize;
        let (mut l, mut r) = (0usize, 0usize);
        for k in 0..n {
            let (p, t) = ch.p2_at((k as f64 + 0.5) / n as f64 * ch.len);
            net.near_all(p, 7.0, ch.line.family(), &mut near);
            for &(c, sc, d, tc) in &near {
                if c as usize == ci || d < 2.8 || t.dot(tc).abs() < 0.97 {
                    continue;
                }
                // Which side the other line is on, against our way on.
                if t.perp_dot(net.chains[c as usize].p2_at(sc).0 - p) > 0.0 {
                    l += 1;
                } else {
                    r += 1;
                }
                break;
            }
        }
        let keep_left = if ch.line.family() == 0 { left_rail } else { left_road };
        dirs[ci] = if l.max(r) as f64 >= 0.5 * n as f64 {
            // Keeping right, the other way's line is to the left.
            let twin_left = l > r;
            if twin_left != keep_left { 1 } else { -1 }
        } else if ch.end[0] == END_BUFFER && ch.end[1] != END_BUFFER {
            // A stub: in towards the buffer stop (and back out again).
            -1
        } else if ch.end[1] == END_BUFFER && ch.end[0] != END_BUFFER {
            1
        } else {
            0
        };
    }
    for (ch, d) in net.chains.iter_mut().zip(dirs) {
        ch.dir = d;
    }
    // Stations onto the tracks beside them.
    let stations: Vec<&Station> = tiles.iter().flat_map(|t| t.stations.iter()).collect();
    let mut stops: Vec<(u32, Stop)> = Vec::new();
    for st in stations {
        let p = net.to2(st.at);
        let (reach, fams): (f64, &[u8]) = match st.kind {
            ST_STATION => (120.0, &[0, 1]),
            ST_HALT => (60.0, &[0, 1]),
            ST_TRAM => (40.0, &[1]),
            _ => (90.0, &[2, 1]),
        };
        net.near_all(p, 150.0, 0, &mut near);
        let major = near.len() >= 4;
        for &f in fams {
            net.near_all(p, reach, f, &mut near);
            for &(c, s, _, _) in &near {
                stops.push((c, Stop { s, kind: st.kind, major }));
            }
        }
    }
    for (c, s) in stops {
        let ch = &mut net.chains[c as usize];
        if ch.stops.iter().all(|o| (o.s - s.s).abs() > 150.0) {
            ch.stops.push(s);
        }
    }
    for ch in net.chains.iter_mut() {
        ch.stops.sort_by(|a, b| a.s.total_cmp(&b.s));
    }
    net
}

// --------------------------------------------------------------- the thread

/// The tiles within `reach` of `cam`, around its tile `centre`.
fn region_tiles(centre: (u32, u32), cam: DVec3, reach: f64) -> Vec<(TileId, f64)> {
    let c = TileId::new(Z, centre.0, centre.1);
    let w = c.width_m();
    let k = (reach / w).ceil() as i64 + 1;
    let n = 1i64 << Z;
    let mut out = Vec::new();
    for dy in -k..=k {
        for dx in -k..=k {
            let (x, y) = ((c.x as i64 + dx).rem_euclid(n) as u32, c.y as i64 + dy);
            if y < 0 || y >= n {
                continue;
            }
            let id = TileId::new(Z, x, y as u32);
            let (la, lo) = id.lat_lon(0.5, 0.5);
            let d = (geo::lla_to_pos(la, lo, 0.0) - cam).length();
            if d < reach + 0.75 * w {
                out.push((id, d));
            }
        }
    }
    out
}

pub struct Ask {
    pub centre: (u32, u32),
    pub cam: DVec3,
    pub reach: f64,
}

pub struct Loader {
    ask: mpsc::Sender<Ask>,
    pub got: mpsc::Receiver<Box<Net>>,
}

impl Loader {
    pub fn start(src: Arc<Sources>) -> Self {
        let (ask, rx) = mpsc::channel::<Ask>();
        let (tx, got) = mpsc::channel();
        std::thread::Builder::new()
            .name("trains".into())
            .spawn(move || {
                let mut cache: HashMap<TileId, (bool, Arc<TileTracks>)> = HashMap::new();
                let mut mains: HashMap<TileId, Arc<Vec<Vec<DVec2>>>> = HashMap::new();
                while let Ok(first) = rx.recv() {
                    // Only the latest request matters.
                    let a = rx.try_iter().last().unwrap_or(first);
                    let t0 = std::time::Instant::now();
                    let want = region_tiles(a.centre, a.cam, a.reach);
                    let mut tiles = Vec::with_capacity(want.len());
                    let mut read = 0;
                    for &(id, d) in &want {
                        let exact = d < EXACT_R;
                        let t = match cache.get(&id) {
                            Some((e, t)) if *e || !exact => t.clone(),
                            _ => {
                                read += 1;
                                let t = Arc::new(read_tile(&src, id, exact));
                                cache.insert(id, (exact, t.clone()));
                                t
                            }
                        };
                        tiles.push(t);
                    }
                    // The zoom-9 tiles over the region.
                    let mut zm = Vec::new();
                    for &(id, _) in &want {
                        let (m, ..) = id.ancestor(ZMAIN);
                        if !zm.contains(&m) {
                            zm.push(m);
                        }
                    }
                    let main: Vec<Arc<Vec<Vec<DVec2>>>> = zm.iter().map(|m| mains.entry(*m).or_insert_with(|| Arc::new(read_main(&src, *m))).clone()).collect();
                    let net = build(a.centre, &tiles, &main);
                    // (Tiles well out of reach are forgotten.)
                    let keep: std::collections::HashSet<TileId> = region_tiles(a.centre, a.cam, a.reach * 1.6 + 3000.0).into_iter().map(|x| x.0).collect();
                    cache.retain(|id, _| keep.contains(id));
                    if mains.len() > 16 {
                        mains.retain(|id, _| zm.contains(id));
                    }
                    log::info!(
                        "trains: {} tiles ({} read) round {:?}: {} lines ({:.0} km; {} main), {} stops, {} sidings ({:.0} ms)",
                        want.len(),
                        read,
                        a.centre,
                        net.chains.len(),
                        net.chains.iter().map(|c| c.len).sum::<f64>() / 1000.0,
                        net.chains.iter().filter(|c| c.line == Line::Main).count(),
                        net.chains.iter().map(|c| c.stops.len()).sum::<usize>(),
                        net.sidings.len(),
                        t0.elapsed().as_secs_f64() * 1000.0
                    );
                    if tx.send(Box::new(net)).is_err() {
                        return;
                    }
                }
            })
            .expect("trains thread");
        Loader { ask, got }
    }

    pub fn ask(&self, a: Ask) {
        let _ = self.ask.send(a);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A straight piece from `a` to `b` (m east, north of lat 50, lon 8), every 9 m.
    pub fn piece(a: DVec2, b: DVec2, kind: u8, edge: [bool; 2]) -> Piece {
        let o = geo::lla_to_pos(50f64.to_radians(), 8f64.to_radians(), 0.0);
        let (e, n, _) = geo::enu(o);
        let k = ((b - a).length() / 9.0).ceil().max(1.0) as usize;
        let pts = (0..=k).map(|j| {
            let p = a + (b - a) * (j as f64 / k as f64);
            o + e * p.x + n * p.y
        }).collect();
        Piece { pts, kind, service: 0, hidden: false, bridge: false, edge }
    }

    pub fn net_of(pieces: Vec<Piece>) -> Net {
        let c = TileId::at(50f64.to_radians(), 8f64.to_radians(), Z);
        build((c.x, c.y), &[Arc::new(TileTracks { pieces, stations: Vec::new() })], &[])
    }

    #[test]
    fn pieces_join_straight_through_a_junction() {
        // A line in two pieces, and a branch leaving where they meet.
        let net = net_of(vec![
            piece(DVec2::new(-500.0, 0.0), DVec2::new(0.0, 0.0), RS_RAIL, [true, false]),
            piece(DVec2::new(0.0, 0.0), DVec2::new(500.0, 0.0), RS_RAIL, [false, true]),
            piece(DVec2::new(0.0, 0.0), DVec2::new(300.0, 60.0), RS_RAIL, [false, false]),
        ]);
        assert_eq!(net.chains.len(), 2);
        let main = net.chains.iter().find(|c| c.len > 900.0).expect("the through line");
        assert!((main.len - 1000.0).abs() < 2.0, "{}", main.len);
        assert_eq!(main.end, [END_OPEN, END_OPEN]);
        let branch = net.chains.iter().find(|c| c.len < 400.0).unwrap();
        // The branch's junction end links onto the through line, where they meet.
        let e = if branch.end[0] == END_JOINED { 0 } else { 1 };
        assert_eq!(branch.end[1 - e], END_BUFFER);
        let l = branch.links[e][0];
        let j = net.to2(geo::lla_to_pos(50f64.to_radians(), 8f64.to_radians(), 0.0));
        assert!((net.chains[l.chain as usize].p2_at(l.s).0 - j).length() < 3.0);
        assert!(!main.turns.is_empty());
        // A stub is worked in towards its buffer stop.
        assert_eq!(branch.dir, if e == 0 { 1 } else { -1 });
    }

    #[test]
    fn double_track_runs_one_way_a_line() {
        let net = net_of(vec![
            piece(DVec2::new(-800.0, 0.0), DVec2::new(800.0, 0.0), RS_RAIL, [true, true]),
            piece(DVec2::new(-800.0, 4.2), DVec2::new(800.0, 4.2), RS_RAIL, [true, true]),
        ]);
        assert_eq!(net.chains.len(), 2);
        let (a, b) = (&net.chains[0], &net.chains[1]);
        assert!(a.dir != 0 && b.dir != 0);
        // (The two run opposite ways on the ground.)
        let wa = a.p2_at(10.0).1 * a.dir as f64;
        let wb = b.p2_at(10.0).1 * b.dir as f64;
        assert!(wa.dot(wb) < -0.9);
        // Germany runs on the right: the line to the north (y 4.2) goes west.
        let j = net.to2(geo::lla_to_pos(50f64.to_radians(), 8f64.to_radians(), 0.0));
        let north = if a.p2[0].y > j.y + 2.0 { a } else { b };
        assert!((north.p2_at(10.0).1 * north.dir as f64).x < 0.0);
    }

    #[test]
    fn curves_slow_the_trains() {
        // A quarter circle of 400 m radius after a straight.
        let mut pts = vec![DVec2::new(-1000.0, 0.0)];
        for k in 0..=40 {
            let a = k as f64 / 40.0 * std::f64::consts::FRAC_PI_2;
            pts.push(DVec2::new(400.0 * a.sin(), 400.0 * (1.0 - a.cos())));
        }
        let pieces = pts.windows(2).enumerate().map(|(i, w)| piece(w[0], w[1], RS_RAIL, [i == 0, i == pts.len() - 2])).collect();
        let net = net_of(pieces);
        assert_eq!(net.chains.len(), 1);
        let ch = &net.chains[0];
        let v = |s: f64| ch.vlim[ch.seg_at(s).0];
        let j = net.to2(geo::lla_to_pos(50f64.to_radians(), 8f64.to_radians(), 0.0));
        let (straight, curve) = if ch.p2[0].x < j.x { (v(300.0), v(ch.len - 200.0)) } else { (v(ch.len - 300.0), v(200.0)) };
        // sqrt(1.1 * 400) = 21 m/s
        assert!(straight > 60.0, "{straight}");
        assert!((curve - 21.0).abs() < 3.0, "{curve}");
    }
}
