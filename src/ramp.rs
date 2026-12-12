//! The ramp at the big airports: the vehicles that turn an airliner round
//! at its stand. Fuel bowsers park under the right wing's leading edge,
//! baggage tugs draw their trains of carts up beside the belt loaders at the
//! holds (fore and aft on the wide-bodies), catering high-loaders drive in
//! square to the front right door and scissor their box up to the sill, and
//! a pushback tug comes to the nose shortly before departure: the airport
//! traffic (traffic.rs) waits for it, it pushes the aircraft back and drives
//! off clear before the aircraft taxis. Follow-me and operations vans drive
//! about the aprons. Everything moving shows an amber beacon, turning, and
//! headlights at night.
//!
//! The vehicles keep to the aprons' service roads from the map (ways tagged
//! `highway=service` lying on or beside an apron), and the taxi lanes where
//! no road goes (`Net`), never into a runway's strip, never under a parked
//! aircraft; at the stand they leave the network for the last few metres
//! on the line the real vehicles take (fuel diagonally under the wing, the
//! tug trains from behind along the holds, catering square in). Between jobs
//! they wait at spots along the roads (`Net::spots`). They give way to the
//! aircraft taxiing and being pushed, and to the player's, whose stand is
//! left alone.
//!
//! Each turn-round at a stand is timed from the aircraft's arrival to its
//! departure as the airport traffic has them, the services in the order
//! they come (baggage, fuel, catering, then the tug), each to a share of the
//! stay; which of them an aircraft gets is chosen from the stand and its
//! arrival, so a given turn-round looks the same each time. Times on the
//! ramp are compressed as the airport traffic's are (a stay of 5 to 20 min).
//!
//! Cost: only the airports nearest the camera (`Caps::fields`) have their
//! vehicles out, within a few km; the network is built with the airport in
//! the loader thread; routes are found one per frame per airport, into
//! buffers the vehicles keep; the stands are looked at once a second; the
//! vehicles are drawn instanced to a couple of km, their lights a little
//! further. None of it allocates once running.
//!
//! The vehicles' paint is generic and made up. As the airport traffic they
//! are not solid.

use crate::airfield::{Light, L_RED, L_WHITE, L_YELLOW};
use crate::airmodels::{self as am, TYPES};
use crate::airports::{hold_dist, in_poly, join_lines, right_of, taxi_width, Geo, Stand};
use crate::graphics::Level;
use crate::render::Inst;
use crate::traffic::{Phase, Traffic};
use glam::{DVec3, Vec2, Vec3};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

// ------------------------------------------------------------------ the network

/// Kinds of way in the network.
const ROAD: u16 = 0;
const TAXI: u16 = 1;
const LINK: u16 = 2;
/// Cost per metre along a taxi lane and a link, against 1 on a service road.
const COST: [f32; 3] = [1.0, 2.6, 1.6];
/// How far right of the line the vehicles drive (m).
const KEEP_RIGHT: [f32; 3] = [1.0, 7.0, 1.0];
const CELL: f32 = 50.0;
const NONE: u32 = u32::MAX;

fn cell(p: Vec2) -> (i32, i32) {
    ((p.x / CELL).floor() as i32, (p.y / CELL).floor() as i32)
}

fn hash(x: u64) -> u64 {
    let mut z = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}
fn unit(h: u64) -> f32 {
    (h >> 40) as f32 / (1u64 << 24) as f32
}

/// A place to wait between jobs, beside a road.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub p: Vec2,
    pub face: Vec2,
    node: u32,
}

/// Where the ramp's vehicles can drive: the aprons' service roads and the
/// taxi lanes, joined, out of the runways' strips and the stands.
#[derive(Default)]
pub struct Net {
    pub nodes: Vec<Vec2>,
    /// neighbours of node i: adj[first[i]..first[i + 1]], (node, cost, kind)
    first: Vec<u32>,
    adj: Vec<(u32, f32, u16)>,
    /// connected part of the network each node is in
    comp: Vec<u32>,
    grid: HashMap<(i32, i32), Vec<u32>>,
    pub spots: Vec<Spot>,
    /// stands the vehicles serve
    serve: Vec<bool>,
    /// metres of service road and of taxi lane in the network
    pub road_m: f32,
    pub taxi_m: f32,
}

/// Is a point in a stand's box: where an aircraft parked there stands (from
/// the stop line back past its tail, across most of its span).
fn in_stand(g: &Geo, si: usize, p: Vec2, grow: f32) -> bool {
    let s = &g.stands[si];
    let ty = &TYPES[s.size as usize];
    let d = p - s.pos;
    let a = d.dot(s.dir);
    let x = d.dot(right_of(s.dir)).abs();
    a > -ty.len - 3.0 - grow && a < 3.0 + grow && x < ty.span * 0.46 + grow
}

impl Net {
    pub fn serves(&self, stand: usize) -> bool {
        self.serve.get(stand).copied().unwrap_or(false)
    }
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }
    /// The nearest node within `r` metres.
    fn nearest(&self, p: Vec2, r: f32) -> Option<u32> {
        let c = cell(p);
        let k = (r / CELL).ceil() as i32;
        let mut best = None;
        let mut bd = r;
        for dy in -k..=k {
            for dx in -k..=k {
                if let Some(v) = self.grid.get(&(c.0 + dx, c.1 + dy)) {
                    for &n in v {
                        let d = (self.nodes[n as usize] - p).length();
                        if d < bd {
                            bd = d;
                            best = Some(n);
                        }
                    }
                }
            }
        }
        best
    }
    fn kind(&self, a: u32, b: u32) -> u16 {
        let (i, j) = (self.first[a as usize] as usize, self.first[a as usize + 1] as usize);
        self.adj[i..j].iter().find(|e| e.0 == b).map_or(LINK, |e| e.2)
    }

    /// Built with the airport (in the loader thread): `service` are the map's
    /// service roads round it.
    pub fn build(g: &Geo, service: &[Vec<Vec2>]) -> Net {
        let t0 = std::time::Instant::now();
        let big: Vec<usize> = (0..g.stands.len()).filter(|i| g.stands[*i].size >= 2).collect();
        if big.is_empty() {
            return Net::default();
        }
        // On or beside an apron: a mask in 20 m cells, grown by 40 m.
        const M: f32 = 20.0;
        let (mut lo, mut hi) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
        for a in &g.aprons {
            for p in &a[0] {
                lo = lo.min(*p);
                hi = hi.max(*p);
            }
        }
        lo -= 80.0;
        hi += 80.0;
        let (mw, mh) = if lo.x < hi.x { (((hi.x - lo.x) / M) as usize + 1, ((hi.y - lo.y) / M) as usize + 1) } else { (0, 0) };
        let mut mask = vec![false; mw * mh];
        for a in &g.aprons {
            let (alo, ahi) = a[0].iter().fold((Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)), |(l, h), p| (l.min(*p), h.max(*p)));
            let (i0, j0) = (((alo.x - lo.x) / M) as usize, ((alo.y - lo.y) / M) as usize);
            let (i1, j1) = ((((ahi.x - lo.x) / M) as usize).min(mw - 1), (((ahi.y - lo.y) / M) as usize).min(mh - 1));
            for j in j0..=j1 {
                for i in i0..=i1 {
                    if !mask[j * mw + i] && in_poly(lo + Vec2::new(i as f32 + 0.5, j as f32 + 0.5) * M, a) {
                        mask[j * mw + i] = true;
                    }
                }
            }
        }
        for _ in 0..2 {
            let m0 = mask.clone();
            for j in 0..mh {
                for i in 0..mw {
                    if !m0[j * mw + i] && ((i > 0 && m0[j * mw + i - 1]) || (i + 1 < mw && m0[j * mw + i + 1]) || (j > 0 && m0[(j - 1) * mw + i]) || (j + 1 < mh && m0[(j + 1) * mw + i])) {
                        mask[j * mw + i] = true;
                    }
                }
            }
        }
        let on_apron = |p: Vec2| {
            let q = (p - lo) / M;
            q.x >= 0.0 && q.y >= 0.0 && (q.x as usize) < mw && (q.y as usize) < mh && mask[q.y as usize * mw + q.x as usize]
        };
        // On the pavement itself (where the vehicles wait).
        let boxes: Vec<(Vec2, Vec2)> = g.aprons.iter().map(|a| a[0].iter().fold((Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)), |(l, h), p| (l.min(*p), h.max(*p)))).collect();
        let paved = |p: Vec2| g.aprons.iter().zip(&boxes).any(|(a, b)| p.cmpge(b.0).all() && p.cmple(b.1).all() && in_poly(p, a));
        // The stands' boxes by 100 m cell.
        let mut sgrid: HashMap<(i32, i32), Vec<u32>> = HashMap::new();
        for (si, s) in g.stands.iter().enumerate() {
            let ty = &TYPES[s.size as usize];
            let r = (ty.len + 10.0).max(ty.span);
            let c = s.pos - s.dir * ty.len * 0.5;
            for cy in ((c.y - r) / 100.0).floor() as i32..=((c.y + r) / 100.0).floor() as i32 {
                for cx in ((c.x - r) / 100.0).floor() as i32..=((c.x + r) / 100.0).floor() as i32 {
                    sgrid.entry((cx, cy)).or_default().push(si as u32);
                }
            }
        }
        let in_strip = |p: Vec2, grow: f32| {
            g.runways.iter().any(|r| {
                let (s, x) = r.local(p);
                s > -120.0 - grow && s < r.len + 120.0 + grow && x.abs() < hold_dist(r) + 8.0 + grow
            })
        };
        let stand_at = |p: Vec2, grow: f32| {
            let c = ((p.x / 100.0).floor() as i32, (p.y / 100.0).floor() as i32);
            sgrid.get(&c).is_some_and(|v| v.iter().any(|si| in_stand(g, *si as usize, p, grow)))
        };
        let blocked = |p: Vec2| in_strip(p, 0.0) || stand_at(p, 0.0);
        // The lines: runs of each way that are clear, kept with their own vertices.
        let mut lines: Vec<(Vec<Vec2>, Option<u16>)> = Vec::new();
        let runs = |pts: &[Vec2], ok: &dyn Fn(Vec2) -> bool, kind: u16, lines: &mut Vec<(Vec<Vec2>, Option<u16>)>| {
            let mut cur: Vec<Vec2> = Vec::new();
            let mut last_ok = None;
            let mut flush = |cur: &mut Vec<Vec2>| {
                let len: f32 = cur.windows(2).map(|w| (w[1] - w[0]).length()).sum();
                if cur.len() >= 2 && len > 10.0 {
                    lines.push((std::mem::take(cur), Some(kind)));
                }
                cur.clear();
            };
            for (wi, w) in pts.windows(2).enumerate() {
                let n = ((w[1] - w[0]).length() / 4.0).ceil().max(1.0) as usize;
                for k in usize::from(wi > 0)..=n {
                    let q = w[0] + (w[1] - w[0]) * (k as f32 / n as f32);
                    let vertex = k == 0 || k == n;
                    if ok(q) {
                        if cur.is_empty() || vertex {
                            cur.push(q);
                        }
                        last_ok = Some(q);
                    } else if !cur.is_empty() {
                        if let Some(l) = last_ok {
                            if (cur[cur.len() - 1] - l).length() > 0.5 {
                                cur.push(l);
                            }
                        }
                        flush(&mut cur);
                    }
                }
            }
            flush(&mut cur);
        };
        for s in service {
            runs(s, &|p| on_apron(p) && !blocked(p), ROAD, &mut lines);
        }
        for (t, _) in &g.taxiways {
            runs(t, &|p| !blocked(p), TAXI, &mut lines);
        }
        if lines.is_empty() {
            return Net::default();
        }
        let gr = join_lines(lines);
        // To compact adjacency, with links from dead ends to whatever is near.
        let nodes: Vec<Vec2> = gr.nodes.iter().map(|n| n.p).collect();
        let mut grid: HashMap<(i32, i32), Vec<u32>> = HashMap::new();
        for (i, p) in nodes.iter().enumerate() {
            grid.entry(cell(*p)).or_default().push(i as u32);
        }
        let mut lists: Vec<Vec<(u32, f32, u16)>> = vec![Vec::new(); nodes.len()];
        let (mut road_m, mut taxi_m) = (0.0, 0.0);
        for e in &gr.edges {
            let k = e.rwy.unwrap_or(TAXI);
            lists[e.a as usize].push((e.b, e.len * COST[k as usize], k));
            lists[e.b as usize].push((e.a, e.len * COST[k as usize], k));
            if k == ROAD {
                road_m += e.len;
            } else {
                taxi_m += e.len;
            }
        }
        for i in 0..nodes.len() {
            if lists[i].len() != 1 {
                continue;
            }
            let p = nodes[i];
            let c = cell(p);
            let mut best: Option<(f32, u32)> = None;
            for dy in -1..=1 {
                for dx in -1..=1 {
                    for &j in grid.get(&(c.0 + dx, c.1 + dy)).map(|v| &v[..]).unwrap_or(&[]) {
                        let d = (nodes[j as usize] - p).length();
                        if j as usize != i && d < 30.0 && !lists[i].iter().any(|e| e.0 == j) && best.is_none_or(|b| d < b.0) && !blocked((p + nodes[j as usize]) * 0.5) {
                            best = Some((d, j));
                        }
                    }
                }
            }
            if let Some((d, j)) = best {
                lists[i].push((j, d * COST[LINK as usize], LINK));
                lists[j as usize].push((i as u32, d * COST[LINK as usize], LINK));
            }
        }
        // The map's service roads come in pieces (and the taxi lanes are cut
        // at the runways and stands): each part is joined to the nearest node
        // of another within 150 m over clear ground, until no more can be.
        let clear_line = |a: Vec2, b: Vec2| {
            let n = ((b - a).length() / 5.0).ceil().max(1.0) as usize;
            (0..=n).all(|k| {
                let q = a + (b - a) * (k as f32 / n as f32);
                !in_strip(q, 0.0) && !stand_at(q, -2.0)
            })
        };
        for _ in 0..8 {
            let mut label = vec![NONE; nodes.len()];
            let mut parts: Vec<Vec<u32>> = Vec::new();
            for s in 0..nodes.len() {
                if label[s] != NONE {
                    continue;
                }
                let c = parts.len() as u32;
                let mut members = vec![s as u32];
                label[s] = c;
                let mut k = 0;
                while k < members.len() {
                    let n = members[k];
                    k += 1;
                    for e in &lists[n as usize] {
                        if label[e.0 as usize] == NONE {
                            label[e.0 as usize] = c;
                            members.push(e.0);
                        }
                    }
                }
                parts.push(members);
            }
            if parts.len() <= 1 {
                break;
            }
            let biggest = (0..parts.len()).max_by_key(|c| parts[*c].len()).unwrap_or(0);
            let mut joined = 0;
            for (c, members) in parts.iter().enumerate() {
                if c == biggest {
                    continue;
                }
                let mut cands: Vec<(f32, u32, u32)> = Vec::new();
                for &i in members {
                    let p = nodes[i as usize];
                    let cc = cell(p);
                    for dy in -3..=3 {
                        for dx in -3..=3 {
                            for &j in grid.get(&(cc.0 + dx, cc.1 + dy)).map(|v| &v[..]).unwrap_or(&[]) {
                                let d = (nodes[j as usize] - p).length();
                                if d < 150.0 && label[j as usize] != c as u32 {
                                    cands.push((d, i, j));
                                }
                            }
                        }
                    }
                }
                cands.sort_by(|a, b| a.0.total_cmp(&b.0));
                if let Some(&(d, i, j)) = cands.iter().take(40).find(|(_, i, j)| clear_line(nodes[*i as usize], nodes[*j as usize])) {
                    if !lists[i as usize].iter().any(|e| e.0 == j) {
                        lists[i as usize].push((j, d * COST[LINK as usize], LINK));
                        lists[j as usize].push((i, d * COST[LINK as usize], LINK));
                        joined += 1;
                    }
                }
            }
            if joined == 0 {
                break;
            }
        }
        let mut first = Vec::with_capacity(nodes.len() + 1);
        let mut adj = Vec::new();
        for l in &lists {
            first.push(adj.len() as u32);
            adj.extend_from_slice(l);
        }
        first.push(adj.len() as u32);
        // Connected parts.
        let mut comp = vec![NONE; nodes.len()];
        let mut stack = Vec::new();
        for s in 0..nodes.len() {
            if comp[s] != NONE {
                continue;
            }
            comp[s] = s as u32;
            stack.push(s as u32);
            while let Some(n) = stack.pop() {
                for e in &adj[first[n as usize] as usize..first[n as usize + 1] as usize] {
                    if comp[e.0 as usize] == NONE {
                        comp[e.0 as usize] = s as u32;
                        stack.push(e.0);
                    }
                }
            }
        }
        let mut net = Net { nodes, first, adj, comp, grid, spots: Vec::new(), serve: vec![false; g.stands.len()], road_m, taxi_m };
        // The stands served: an airliner stand with the network near its nose.
        for &si in &big {
            let s = &g.stands[si];
            net.serve[si] = net.nearest(s.pos + s.dir * 8.0, 140.0).is_some();
        }
        // Spots to wait at: beside the roads (or, with too few, the taxi
        // lanes), clear of the ways, the stands and each other, near stands.
        let tw = taxi_width(g.apt().kind);
        let use_roads = road_m > 1500.0;
        let mut segs: HashMap<(i32, i32), Vec<(Vec2, Vec2, u16)>> = HashMap::new();
        for (a, l) in lists.iter().enumerate() {
            for e in l {
                if (e.0 as usize) > a {
                    let (p, q) = (net.nodes[a], net.nodes[e.0 as usize]);
                    let (sl, sh) = (p.min(q) - 25.0, p.max(q) + 25.0);
                    for cy in (sl.y / CELL).floor() as i32..=(sh.y / CELL).floor() as i32 {
                        for cx in (sl.x / CELL).floor() as i32..=(sh.x / CELL).floor() as i32 {
                            segs.entry((cx, cy)).or_default().push((p, q, e.2));
                        }
                    }
                }
            }
        }
        let clear_of_ways = |p: Vec2| {
            segs.get(&cell(p)).is_none_or(|v| {
                v.iter().all(|(a, b, k)| {
                    let need = if *k == TAXI { tw * 0.5 + 7.0 } else { 3.9 };
                    crate::airports::seg_dist(p, *a, *b) > need
                })
            })
        };
        let mut sgrid2: HashMap<(i32, i32), Vec<Vec2>> = HashMap::new();
        let mut cands: Vec<(f32, Spot)> = Vec::new();
        let near_stand = |p: Vec2| big.iter().filter(|si| net.serve[**si]).map(|si| (g.stands[*si].pos - p).length()).fold(f32::MAX, f32::min);
        for (a, l) in lists.iter().enumerate() {
            for e in l {
                let want = if use_roads { ROAD } else { TAXI };
                if (e.0 as usize) <= a || e.2 != want {
                    continue;
                }
                let (p, q) = (net.nodes[a], net.nodes[e.0 as usize]);
                let len = (q - p).length();
                let d = (q - p) / len.max(1e-3);
                let off = if want == ROAD { 4.2 } else { tw * 0.5 + 9.0 };
                let mut t = 9.0;
                while t < len - 9.0 {
                    for side in [1.0f32, -1.0] {
                        let sp = p + d * t + right_of(d) * side * off;
                        if in_strip(sp, 30.0) || stand_at(sp, 6.0) || !clear_of_ways(sp) || !paved(sp + d * 4.5) || !paved(sp - d * 4.5) {
                            continue;
                        }
                        let c = ((sp.x / 12.0).floor() as i32, (sp.y / 12.0).floor() as i32);
                        let crowded = (-1..=1).any(|dy| (-1..=1).any(|dx| sgrid2.get(&(c.0 + dx, c.1 + dy)).is_some_and(|v| v.iter().any(|o| (*o - sp).length() < 12.0))));
                        let ns = near_stand(sp);
                        if crowded || ns > 350.0 {
                            continue;
                        }
                        let Some(node) = net.nearest(sp, 40.0) else { continue };
                        sgrid2.entry(c).or_default().push(sp);
                        cands.push((ns, Spot { p: sp, face: d * side, node }));
                    }
                    t += 14.0;
                }
            }
        }
        cands.sort_by(|a, b| a.0.total_cmp(&b.0));
        net.spots = cands.into_iter().take(700).map(|c| c.1).collect();
        log::info!(
            "ramp network at {}: {:.1} km of service roads, {:.1} km of taxi lanes, {} nodes, {} waiting spots, {} of {} airliner stands served ({:.0} ms)",
            g.apt().ident,
            road_m / 1000.0,
            taxi_m / 1000.0,
            net.nodes.len(),
            net.spots.len(),
            net.serve.iter().filter(|s| **s).count(),
            big.len(),
            t0.elapsed().as_secs_f64() * 1000.0
        );
        net
    }
}

/// A* over the network, with buffers kept between searches.
#[derive(Default)]
struct Search {
    g: Vec<f32>,
    prev: Vec<u32>,
    touched: Vec<u32>,
    heap: BinaryHeap<Reverse<(u32, u32)>>,
}

impl Search {
    /// The nodes from `a` to `b` into `out` (empty when there is no way).
    fn run(&mut self, net: &Net, a: u32, b: u32, out: &mut Vec<u32>) -> bool {
        out.clear();
        if self.g.len() != net.nodes.len() {
            self.g = vec![f32::MAX; net.nodes.len()];
            self.prev = vec![NONE; net.nodes.len()];
        }
        for &t in &self.touched {
            self.g[t as usize] = f32::MAX;
            self.prev[t as usize] = NONE;
        }
        self.touched.clear();
        self.heap.clear();
        let goal = net.nodes[b as usize];
        let h = |n: u32| (net.nodes[n as usize] - goal).length();
        self.g[a as usize] = 0.0;
        self.touched.push(a);
        self.heap.push(Reverse((h(a).to_bits(), a)));
        let mut expanded = 0;
        while let Some(Reverse((_, n))) = self.heap.pop() {
            if n == b {
                let mut k = b;
                while k != NONE {
                    out.push(k);
                    k = self.prev[k as usize];
                }
                out.reverse();
                return true;
            }
            expanded += 1;
            if expanded > 30_000 {
                break;
            }
            let gn = self.g[n as usize];
            for e in &net.adj[net.first[n as usize] as usize..net.first[n as usize + 1] as usize] {
                let ng = gn + e.1;
                if ng < self.g[e.0 as usize] {
                    if self.g[e.0 as usize] == f32::MAX {
                        self.touched.push(e.0);
                    }
                    self.g[e.0 as usize] = ng;
                    self.prev[e.0 as usize] = n;
                    self.heap.push(Reverse(((ng + h(e.0)).to_bits(), e.0)));
                }
            }
        }
        false
    }
}

// ----------------------------------------------------------------- the vehicles

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Fuel,
    Bags,
    Cater,
    Push,
    Ops,
}

/// The services at a stand, in `Turn::veh` order.
const S_FUEL: usize = 0;
const S_AFT: usize = 1;
const S_FWD: usize = 2;
const S_CATER: usize = 3;
const S_PUSH: usize = 4;
const SERVICES: usize = 5;
const SVC_KIND: [Kind; SERVICES] = [Kind::Fuel, Kind::Bags, Kind::Bags, Kind::Cater, Kind::Push];

/// What the setting allows: vehicles at an airport, how many airports, how
/// far they are drawn and their lights seen.
#[derive(Clone, Copy, Debug)]
pub struct Caps {
    pub vehicles: usize,
    pub fields: usize,
    pub draw: f64,
    pub lights: f64,
}

pub fn caps(level: Level) -> Caps {
    match level {
        Level::Off => Caps { vehicles: 0, fields: 0, draw: 0.0, lights: 0.0 },
        Level::Low => Caps { vehicles: 16, fields: 1, draw: 1500.0, lights: 2500.0 },
        Level::Medium => Caps { vehicles: 32, fields: 1, draw: 2200.0, lights: 3500.0 },
        Level::High | Level::Ultra => Caps { vehicles: 52, fields: 2, draw: 2600.0, lights: 4500.0 },
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Act {
    /// at a spot, engine off (Ops vans: until they go round again)
    Parked,
    /// on the way to a job
    Go,
    /// at the job until `until`
    Work,
    /// backing out of a job (the catering truck)
    Back,
    /// on the way back to a spot
    Away,
    /// a tug at an aircraft's nose
    Hooked,
    /// a tug pushing it back
    Pushing,
}

/// Where a route is wanted to: the way out first (`exit`), then the network,
/// then the way in (`tail`, ending where it stops); or a spot to wait at.
#[derive(Clone, Copy, Debug)]
struct Want {
    exit: [Vec2; 2],
    n_exit: u8,
    tail: [Vec2; 3],
    n_tail: u8,
    spot: u32,
}

/// A polyline with its lengths, its buffers reused.
#[derive(Default)]
struct Track {
    pts: Vec<Vec2>,
    cum: Vec<f32>,
}

impl Track {
    fn redo(&mut self) {
        self.pts.dedup_by(|a, b| (*a - *b).length() < 0.2);
        if self.pts.len() == 1 {
            let p = self.pts[0];
            self.pts.push(p + Vec2::X * 0.1);
        }
        self.cum.clear();
        self.cum.push(0.0);
        for i in 1..self.pts.len() {
            let c = self.cum[i - 1] + (self.pts[i] - self.pts[i - 1]).length();
            self.cum.push(c);
        }
    }
    fn len(&self) -> f32 {
        self.cum.last().copied().unwrap_or(0.0)
    }
    fn at(&self, s: f32) -> Vec2 {
        let s = s.clamp(0.0, self.len());
        let i = match self.cum.binary_search_by(|c| c.total_cmp(&s)) {
            Ok(i) => i,
            Err(i) => i - 1,
        }
        .min(self.pts.len() - 2);
        let l = (self.cum[i + 1] - self.cum[i]).max(1e-4);
        self.pts[i] + (self.pts[i + 1] - self.pts[i]) * ((s - self.cum[i]) / l)
    }
    /// How sharply it turns over the next `ahead` metres (0 straight .. 2 reversing).
    fn bend(&self, s: f32, ahead: f32) -> f32 {
        let d0 = (self.at(s + 1.5) - self.at(s)).normalize_or_zero();
        let mut worst = 0.0f32;
        let mut k = 5.0;
        while k <= ahead {
            let d = (self.at(s + k + 1.5) - self.at(s + k)).normalize_or_zero();
            worst = worst.max(1.0 - d0.dot(d));
            k += 5.0;
        }
        worst
    }
}

struct Veh {
    kind: Kind,
    tint: u8,
    carts: u8,
    act: Act,
    /// stand and service
    job: Option<(u32, u8)>,
    /// the spot it waits at or is going to
    spot: u32,
    track: Track,
    s: f32,
    /// where along the track the stand's last approach begins (slow from there)
    slow_s: f32,
    v: f32,
    rev: bool,
    pos: Vec2,
    hdg: Vec2,
    until: f32,
    /// the catering box: 0 down .. 1 at the sill
    lift: f32,
    lift_to: f32,
    stuck: f32,
    want: Option<Want>,
    /// nearest network node (for the part of the network it is in)
    node: u32,
    /// where it goes back to between jobs (a spot near the camera)
    home: Vec2,
}

impl Veh {
    /// Length of the cart train behind a tug (m).
    fn trail(&self) -> f32 {
        if self.carts > 0 {
            4.6 + 3.6 * self.carts as f32
        } else {
            0.0
        }
    }
    fn moving(&self) -> bool {
        matches!(self.act, Act::Go | Act::Away | Act::Back) || (self.act == Act::Parked && self.want.is_none() && self.s < self.track.len() - 0.5)
    }
    /// Engine running: beacon and lights on.
    fn running(&self) -> bool {
        self.act != Act::Parked || self.s < self.track.len() - 0.5
    }
    /// Stand still at `p` facing `face`, with room behind for the trail.
    fn place(&mut self, p: Vec2, face: Vec2) {
        let back = self.trail() + 2.0;
        self.track.pts.clear();
        self.track.pts.push(p - face * back);
        self.track.pts.push(p);
        self.track.redo();
        self.s = self.track.len();
        self.slow_s = 0.0;
        self.pos = p;
        self.hdg = face;
        self.v = 0.0;
        self.rev = false;
    }
}

/// A stand's turn-round: the aircraft (by its arrival time), the vehicle
/// on each service, and which services it has had.
#[derive(Clone, Copy)]
struct Turn {
    since: f32,
    ty: u8,
    seen: u32,
    veh: [u16; SERVICES],
    done: u8,
}
const NO_VEH: u16 = u16::MAX;

/// Where a service is done at a stand, for an aircraft of type `ty`: where
/// the vehicle stops and faces, how it comes in and how it leaves.
struct Place {
    at: Vec2,
    face: Vec2,
    tail: [Vec2; 3],
    n_tail: u8,
    exit: [Vec2; 2],
    /// the catering truck backs out along these first
    back: [Vec2; 4],
    lift: f32,
}

fn place(st: &Stand, ty: u8, svc: usize, carts: u8) -> Place {
    let t = &TYPES[ty as usize];
    let f = st.dir;
    let r = right_of(f);
    let o = st.pos - f * t.nose;
    let none = [Vec2::ZERO; 4];
    let trail = if carts > 0 { 4.6 + 3.6 * carts as f32 } else { 0.0 };
    match svc {
        S_FUEL => {
            // Under the right wing's leading edge, nosed in diagonally from outboard.
            let along = match ty {
                2 => 7.0,
                3 => 2.0,
                _ => 8.0,
            };
            let at = o + f * along + r * (t.span * 0.33);
            let from = at + r * 16.0 - f * 12.0;
            Place { at, face: (at - from).normalize(), tail: [from, at, at], n_tail: 2, exit: [at + f * 10.0 + r * 6.0, at + f * 18.0 + r * 15.0], back: none, lift: 0.0 }
        }
        S_AFT | S_FWD => {
            // Beside the belt loader at the hold, the carts behind, come up from aft.
            let side = t.rf + if ty >= 4 { 10.0 } else { 9.0 };
            let along = if svc == S_AFT { -((t.len - t.nose) * 0.45 + 3.0) } else { t.door - 7.0 };
            let at = o + f * along + r * side;
            let from = at - f * (trail + 22.0);
            Place { at, face: f, tail: [from, at, at], n_tail: 2, exit: [at + r * 8.0 + f * 6.0, at + r * 20.0 + f * 9.0], back: none, lift: 0.0 }
        }
        S_CATER => {
            // Square in to the front right door, the box up to the sill; it backs
            // out round to face forward, and leaves ahead of the wing.
            let w = (t.rf * t.rf - (t.sill - t.cy).powi(2)).max(0.25).sqrt();
            let at = o + f * t.door + r * (w + 0.3 + 4.6);
            let from = at + r * 20.0;
            let mut back = [Vec2::ZERO; 4];
            for (k, b) in back.iter_mut().enumerate() {
                let th = (k as f32 + 1.0) / 4.0 * std::f32::consts::FRAC_PI_2;
                *b = at + r * (2.5 + 7.0 * th.sin()) - f * (7.0 * (1.0 - th.cos()));
            }
            let end = back[3];
            Place { at, face: -r, tail: [from, at, at], n_tail: 2, exit: [end + f * 12.0, end + f * 26.0], back, lift: t.sill - 0.05 }
        }
        _ => {
            // At the nose, from ahead and to the right; it leaves with the aircraft.
            let at = st.pos + f * 4.5;
            Place { at, face: -f, tail: [st.pos + f * 10.0 + r * 15.0, st.pos + f * 10.0, at], n_tail: 3, exit: [at, at], back: none, lift: 0.0 }
        }
    }
}

/// When a service is done in a stay from `since` to `leave` (traffic time),
/// and whether this aircraft gets it at all.
fn window(svc: usize, ty: u8, stand: usize, since: f32, leave: f32) -> Option<(f32, f32)> {
    let stay = (leave - since).max(240.0);
    let h = unit(hash(stand as u64 * 31 + since.to_bits() as u64 * 7 + svc as u64));
    let (a, b, p) = match svc {
        S_AFT => (0.04, 0.5, 0.92),
        S_FWD => (0.06, 0.52, if ty >= 4 { 0.85 } else { 0.0 }),
        S_FUEL => (0.14, 0.62, if ty >= 4 { 0.85 } else { 0.65 }),
        S_CATER => (0.3, 0.74, if ty >= 3 { 0.7 } else { 0.0 }),
        _ => return Some((leave - 70.0, f32::MAX)),
    };
    (h < p).then(|| (since + stay * a, since + stay * b))
}

pub struct Ramp {
    vehicles: Vec<Veh>,
    turns: Vec<Turn>,
    taken: Vec<bool>,
    search: Search,
    route: Vec<u32>,
    /// the next vehicle whose route is looked for
    next_plan: usize,
    tick: u32,
    since_tick: f32,
    /// the player's stand, left alone
    player_stand: Option<usize>,
    rnd: u64,
    /// jobs given out, and those that found no vehicle of the kind on that
    /// part of the network, none near enough (for the log)
    pub stats: [u32; 3],
    /// the camera (local): the stands far from it are left to themselves
    focus: Vec2,
}

/// Stands served within this far of the camera (m), and the vehicles sent
/// no further than this to a job.
const JOB_REACH: f32 = 3000.0;
const SEND_REACH: f32 = 1600.0;
/// Held up this long (s), a vehicle goes on through.
const GHOST: f32 = 12.0;

/// The player's aircraft for the ramp: where (local), how far round it to
/// keep clear (m), its height above the field.
#[derive(Clone, Copy)]
pub struct Player {
    pub pos: Vec2,
    pub radius: f32,
    pub h: f32,
}

impl Ramp {
    /// The vehicles come out, some already at work at the stands (as the
    /// airport traffic is when the camera comes near).
    pub fn new(g: &Geo, tr: &mut Traffic, cap: &Caps, player: Option<Player>, focus: Vec2) -> Option<Self> {
        let net = &g.ramp;
        if net.is_empty() || net.spots.len() < 4 || cap.vehicles == 0 {
            return None;
        }
        let served = net.serve.iter().filter(|s| **s).count();
        let n = cap.vehicles.min(served * 3 / 2 + 3).min(net.spots.len() * 2 / 3);
        if n < 4 {
            return None;
        }
        let seed = hash(g.idx as u64 ^ 0x5eed);
        let mut fleet = Vec::with_capacity(n);
        let n_ops = (n / 14).clamp(1, 3);
        let rest = n - n_ops;
        let n_push = (rest * 22 / 100).max(1);
        let n_bags = (rest * 32 / 100).max(1);
        let n_fuel = (rest * 25 / 100).max(1);
        let n_cater = rest.saturating_sub(n_push + n_bags + n_fuel);
        for (k, c) in [(Kind::Ops, n_ops), (Kind::Push, n_push), (Kind::Bags, n_bags), (Kind::Fuel, n_fuel), (Kind::Cater, n_cater)] {
            for _ in 0..c {
                fleet.push(k);
            }
        }
        let mut taken = vec![false; net.spots.len()];
        let mut vehicles = Vec::with_capacity(n);
        let player_stand = player.filter(|p| p.h < 10.0).and_then(|p| (0..g.stands.len()).find(|si| in_stand(g, *si, p.pos, 8.0)));
        // Each to a spot of its own, spread round the camera, clear of the player.
        let mut order: Vec<(f32, usize)> = (0..net.spots.len()).map(|i| ((net.spots[i].p - focus).length() * (0.5 + unit(hash(seed ^ i as u64))), i)).collect();
        order.sort_by(|a, b| a.0.total_cmp(&b.0));
        let order: Vec<usize> = order.into_iter().map(|x| x.1).collect();
        let mut oi = 0;
        for (i, kind) in fleet.into_iter().enumerate() {
            let h = hash(seed ^ (i as u64 + 1) * 0x9e37);
            let carts = if kind == Kind::Bags { 2 + (h % 3) as u8 } else { 0 };
            let mut spot = NONE;
            while oi < order.len() {
                let k = order[oi];
                oi += 1;
                if player.is_none_or(|p| (net.spots[k].p - p.pos).length() > p.radius + 40.0) {
                    spot = k as u32;
                    break;
                }
            }
            if spot == NONE {
                break;
            }
            taken[spot as usize] = true;
            let sp = net.spots[spot as usize];
            let mut v = Veh { kind, tint: (h >> 8) as u8, carts, act: Act::Parked, job: None, spot, track: Track::default(), s: 0.0, slow_s: 0.0, v: 0.0, rev: false, pos: sp.p, hdg: sp.face, until: unit(h) * 60.0, lift: 0.0, lift_to: 0.0, stuck: 0.0, want: None, node: sp.node, home: sp.p };
            v.track.pts.reserve(64);
            v.track.cum.reserve(64);
            v.place(sp.p, sp.face);
            vehicles.push(v);
        }
        let turn = Turn { since: f32::NAN, ty: 0, seen: 0, veh: [NO_VEH; SERVICES], done: 0 };
        let mut ramp = Ramp { vehicles, turns: vec![turn; g.stands.len()], taken, search: Search::default(), route: Vec::with_capacity(256), next_plan: 0, tick: 0, since_tick: 1.0, player_stand, rnd: seed, stats: [0; 3], focus };
        tr.ramp = true;
        // Those at work already: straight to their places.
        ramp.dispatch(g, tr, true);
        let mut count = [0usize; 5];
        for v in &ramp.vehicles {
            count[v.kind as usize] += 1;
        }
        log::info!(
            "ramp at {} ({:.1} km of service roads, {:.1} km of taxi lanes): {} vehicles out (fuel {}, baggage {}, catering {}, pushback {}, follow-me {}), {} at work",
            g.apt().ident,
            net.road_m / 1000.0,
            net.taxi_m / 1000.0,
            ramp.vehicles.len(),
            count[0],
            count[1],
            count[2],
            count[3],
            count[4],
            ramp.vehicles.iter().filter(|v| v.act != Act::Parked).count()
        );
        Some(ramp)
    }

    pub fn count(&self) -> usize {
        self.vehicles.len()
    }

    fn rand(&mut self) -> f32 {
        self.rnd = hash(self.rnd);
        unit(self.rnd)
    }

    /// Give the stands what they need, once a second: `warm` puts those
    /// whose service is under way straight in place (when the vehicles come out).
    fn dispatch(&mut self, g: &Geo, tr: &mut Traffic, warm: bool) {
        let net = &g.ramp;
        let t = tr.time();
        self.tick = self.tick.wrapping_add(1);
        let tick = self.tick;
        for pi in 0..tr.parked.len() {
            let (stand, ty, since, leave) = {
                let p = &tr.parked[pi];
                (p.stand, p.ty, p.since, p.leave)
            };
            if ty < 2 || !net.serves(stand) || Some(stand) == self.player_stand {
                continue;
            }
            let turn = &mut self.turns[stand];
            if turn.since.to_bits() != since.to_bits() {
                *turn = Turn { since, ty, seen: tick, veh: [NO_VEH; SERVICES], done: 0 };
            }
            turn.seen = tick;
            let near = (g.stands[stand].pos - self.focus).length() < JOB_REACH;
            for svc in (0..SERVICES).filter(|_| near) {
                let Some((a, b)) = window(svc, ty, stand, since, leave) else { continue };
                let tn = self.turns[stand];
                if t < a || t >= b - 20.0 || tn.veh[svc] != NO_VEH || tn.done & (1 << svc) != 0 {
                    continue;
                }
                let kind = SVC_KIND[svc];
                let goal = place(&g.stands[stand], ty, svc, 3);
                let Some(gnode) = net.nearest(goal.tail[0], 160.0) else {
                    self.turns[stand].done |= 1 << svc;
                    continue;
                };
                // The nearest free one of the kind on the same part of the network.
                let gp = net.nodes[gnode as usize];
                let best = (0..self.vehicles.len()).filter(|i| {
                    let v = &self.vehicles[*i];
                    v.kind == kind && v.act == Act::Parked && v.want.is_none() && net.comp[v.node as usize] == net.comp[gnode as usize]
                })
                .min_by(|x, y| (self.vehicles[*x].pos - gp).length().total_cmp(&(self.vehicles[*y].pos - gp).length()));
                let Some(vi) = best else {
                    self.stats[1] += 1;
                    continue;
                };
                if !warm && (self.vehicles[vi].pos - gp).length() > SEND_REACH {
                    self.stats[2] += 1;
                    continue;
                }
                self.stats[0] += 1;
                self.turns[stand].veh[svc] = vi as u16;
                self.turns[stand].done |= 1 << svc;
                let v = &mut self.vehicles[vi];
                let pl = place(&g.stands[stand], ty, svc, v.carts);
                if v.spot != NONE {
                    self.taken[v.spot as usize] = false;
                    v.spot = NONE;
                }
                v.job = Some((stand as u32, svc as u8));
                v.until = b;
                v.lift_to = pl.lift;
                if warm && (svc != S_PUSH || t > leave - 60.0) {
                    v.place(pl.at, pl.face);
                    v.node = net.nearest(pl.tail[0], 160.0).unwrap_or(v.node);
                    if svc == S_PUSH {
                        v.act = Act::Hooked;
                    } else {
                        v.act = Act::Work;
                        v.lift = 1.0;
                    }
                } else {
                    // Out of its spot ahead, then the network, then the way in.
                    let ahead = v.pos + v.hdg * 7.0;
                    v.want = Some(Want { exit: [ahead, ahead], n_exit: 1, tail: pl.tail, n_tail: pl.n_tail, spot: NONE });
                    v.act = Act::Go;
                }
            }
            // A tug at the nose: ready to push.
            if let Some(vi) = self.turns[stand].veh.get(S_PUSH).copied().filter(|v| *v != NO_VEH) {
                tr.parked[pi].hooked = self.vehicles[vi as usize].act == Act::Hooked;
            }
        }
        // Vehicles whose aircraft has gone (or that came to the player's stand) leave.
        for vi in 0..self.vehicles.len() {
            let Some((stand, _)) = self.vehicles[vi].job else { continue };
            let gone = self.turns[stand as usize].seen != tick || Some(stand as usize) == self.player_stand;
            let v = &self.vehicles[vi];
            if gone && matches!(v.act, Act::Go | Act::Work | Act::Hooked) {
                // (A tug's aircraft being pushed is not gone: see `step`.)
                let pushing = v.kind == Kind::Push && tr.movers.iter().any(|m| m.stand == stand as usize && m.phase == Phase::Push && m.ramp_tug);
                if !pushing {
                    self.leave(g, vi, false);
                }
            }
        }
        // Follow-me vans go round the aprons.
        for vi in 0..self.vehicles.len() {
            let v = &self.vehicles[vi];
            if v.kind != Kind::Ops || v.act != Act::Parked || v.want.is_some() || t < v.until {
                continue;
            }
            let (pos, comp) = (v.pos, net.comp[v.node as usize]);
            let r = self.rand();
            let k0 = (r * net.spots.len() as f32) as usize;
            let pick = (0..net.spots.len()).map(|k| (k0 + k * 7) % net.spots.len()).take(40).find(|k| {
                let d = (net.spots[*k].p - pos).length();
                !self.taken[*k] && (250.0..1800.0).contains(&d) && (net.spots[*k].p - self.focus).length() < JOB_REACH && net.comp[net.spots[*k].node as usize] == comp
            });
            let rr = self.rand();
            let v = &mut self.vehicles[vi];
            v.until = t + 40.0 + rr * 80.0;
            if let Some(k) = pick {
                if v.spot != NONE {
                    self.taken[v.spot as usize] = false;
                }
                self.taken[k] = true;
                v.spot = k as u32;
                let ahead = v.pos + v.hdg * 7.0;
                v.want = Some(Want { exit: [ahead, ahead], n_exit: 1, tail: [Vec2::ZERO; 3], n_tail: 0, spot: k as u32 });
                v.act = Act::Away;
            }
        }
        // One idle vehicle a second whose home the camera has left behind moves
        // to a spot near it, so the vehicles follow the camera round the airport.
        let far = (0..self.vehicles.len()).find(|i| {
            let v = &self.vehicles[*i];
            v.act == Act::Parked && v.want.is_none() && v.job.is_none() && (v.home - self.focus).length() > JOB_REACH - 400.0
        });
        if let Some(vi) = far {
            let comp = net.comp[self.vehicles[vi].node as usize];
            let r = self.rand();
            let aim = self.focus + Vec2::new((r * 40.0).cos(), (r * 40.0).sin()) * (r * 1500.0);
            if let Some(k) = self.free_spot(net, comp, aim) {
                if (net.spots[k].p - self.focus).length() < JOB_REACH - 600.0 {
                    let v = &mut self.vehicles[vi];
                    if v.spot != NONE {
                        self.taken[v.spot as usize] = false;
                    }
                    self.taken[k] = true;
                    v.spot = k as u32;
                    v.home = net.spots[k].p;
                    let ahead = v.pos + v.hdg * 7.0;
                    v.want = Some(Want { exit: [ahead, ahead], n_exit: 1, tail: [Vec2::ZERO; 3], n_tail: 0, spot: k as u32 });
                    v.act = Act::Away;
                }
            }
        }
    }

    /// The free spot nearest `p` on part `comp` of the network.
    fn free_spot(&self, net: &Net, comp: u32, p: Vec2) -> Option<usize> {
        (0..net.spots.len()).filter(|k| !self.taken[*k] && net.comp[net.spots[*k].node as usize] == comp).min_by(|a, b| (net.spots[*a].p - p).length().total_cmp(&(net.spots[*b].p - p).length()))
    }

    /// Done (or called off): out of the stand and back to a spot.
    fn leave(&mut self, g: &Geo, vi: usize, backed: bool) {
        let net = &g.ramp;
        let v = &self.vehicles[vi];
        let (pos, comp) = (v.pos, net.comp[v.node as usize]);
        let mut exit = [v.pos + v.hdg * 7.0; 2];
        let mut n_exit = 1;
        if let Some((stand, svc)) = v.job {
            {
                let ty = self.turns[stand as usize].ty;
                let pl = place(&g.stands[stand as usize], ty, svc as usize, v.carts);
                if svc as usize == S_CATER && !backed && v.act == Act::Work {
                    // Back out round first.
                    let v = &mut self.vehicles[vi];
                    let h = v.hdg;
                    v.track.pts.clear();
                    v.track.pts.push(v.pos - (pl.back[0] - v.pos).normalize_or_zero() * 2.0);
                    v.track.pts.push(v.pos);
                    v.track.pts.extend_from_slice(&pl.back);
                    v.track.redo();
                    v.s = (v.track.cum[1]).min(v.track.len());
                    v.slow_s = 0.0;
                    v.rev = true;
                    v.hdg = h;
                    v.act = Act::Back;
                    return;
                }
                if (pl.at - pos).length() < 6.0 || backed {
                    exit = pl.exit;
                    n_exit = 2;
                }
            }
        }
        // The free spot nearest where it is, on the same part of the network:
        // it waits there for the next job (`dispatch` keeps them near the camera).
        let best = self.free_spot(net, comp, pos);
        let v = &mut self.vehicles[vi];
        if let Some((stand, svc)) = v.job.take() {
            let tn = &mut self.turns[stand as usize];
            if tn.veh[svc as usize] == vi as u16 {
                tn.veh[svc as usize] = NO_VEH;
            }
        }
        v.rev = false;
        match best {
            Some(k) => {
                self.taken[k] = true;
                v.spot = k as u32;
                v.home = net.spots[k].p;
                v.want = Some(Want { exit, n_exit, tail: [Vec2::ZERO; 3], n_tail: 0, spot: k as u32 });
                v.act = Act::Away;
            }
            None => {
                // Nowhere to go: wait where it is.
                let (p, h) = (v.pos, v.hdg);
                v.place(p, h);
                v.act = Act::Parked;
            }
        }
    }

    /// Find the route one vehicle wants (one a frame).
    fn plan(&mut self, g: &Geo) {
        let net = &g.ramp;
        let n = self.vehicles.len();
        for k in 0..n {
            let vi = (self.next_plan + k) % n;
            if self.vehicles[vi].want.is_none() {
                continue;
            }
            self.next_plan = vi + 1;
            let v = &mut self.vehicles[vi];
            let w = v.want.take().unwrap();
            let last_exit = w.exit[w.n_exit as usize - 1];
            let (goal_p, end) = if w.spot != NONE {
                let sp = net.spots[w.spot as usize];
                (sp.p - sp.face * 10.0, Some(sp))
            } else {
                (w.tail[0], None)
            };
            let from = net.nearest(last_exit, 250.0);
            let to = net.nearest(goal_p, 250.0);
            let ok = match (from, to) {
                (Some(a), Some(b)) if net.comp[a as usize] == net.comp[b as usize] => self.search.run(net, a, b, &mut self.route),
                _ => false,
            };
            if !ok {
                // No way there: give the job up and wait where it is.
                let (p, h) = (v.pos, v.hdg);
                v.place(p, h);
                v.act = Act::Parked;
                if let Some((stand, svc)) = v.job.take() {
                    self.turns[stand as usize].veh[svc as usize] = NO_VEH;
                }
                if v.spot != NONE {
                    self.taken[v.spot as usize] = false;
                    v.spot = NONE;
                }
                return;
            }
            // The trail behind (for the carts), where it is, out, along, in.
            let tl = v.trail();
            let mut back = [Vec2::ZERO; 3];
            let nb = if tl > 0.0 { 3 } else { 1 };
            for (j, b) in back.iter_mut().enumerate().take(nb) {
                *b = v.track.at(v.s - (tl + 1.0) * (nb - j) as f32 / nb as f32);
            }
            let pos = v.pos;
            v.track.pts.clear();
            v.track.pts.extend_from_slice(&back[..nb]);
            v.track.pts.push(pos);
            let s0 = {
                let mut s = 0.0;
                let mut prev = v.track.pts[0];
                for p in &v.track.pts[1..] {
                    s += (*p - prev).length();
                    prev = *p;
                }
                s
            };
            v.track.pts.extend_from_slice(&w.exit[..w.n_exit as usize]);
            // The network's line, kept to the right.
            let r = &self.route;
            for j in 0..r.len() {
                let p = net.nodes[r[j] as usize];
                let din = if j > 0 { (p - net.nodes[r[j - 1] as usize]).normalize_or_zero() } else { Vec2::ZERO };
                let dout = if j + 1 < r.len() { (net.nodes[r[j + 1] as usize] - p).normalize_or_zero() } else { Vec2::ZERO };
                let d = (din + dout).normalize_or_zero();
                let kin = if j > 0 { net.kind(r[j - 1], r[j]) } else { ROAD };
                let kout = if j + 1 < r.len() { net.kind(r[j], r[j + 1]) } else { kin };
                let off = KEEP_RIGHT[kin.min(kout) as usize];
                let c = d.dot(if dout == Vec2::ZERO { din } else { dout }).max(0.6);
                v.track.pts.push(p + right_of(d) * (off / c));
            }
            let slow_from = v.track.pts.len();
            match end {
                Some(sp) => {
                    v.track.pts.push(sp.p - sp.face * 9.0);
                    v.track.pts.push(sp.p);
                }
                None => v.track.pts.extend_from_slice(&w.tail[..w.n_tail as usize]),
            }
            v.track.redo();
            v.s = s0.min(v.track.len());
            // (Slow for the last approach: from the point before the way in.)
            v.slow_s = v.track.cum.get(slow_from.saturating_sub(1).min(v.track.cum.len() - 1)).copied().unwrap_or(0.0).max(v.track.len() - 40.0);
            v.rev = false;
            v.node = to.unwrap_or(v.node);
            return;
        }
    }

    /// Move everything on by `dt`.
    pub fn step(&mut self, g: &Geo, tr: &mut Traffic, dt: f32, player: Option<Player>, focus: Vec2) {
        if dt <= 0.0 {
            return;
        }
        self.focus = focus;
        // The player's stand: where they stand still on the ground.
        if let Some(p) = player.filter(|p| p.h < 10.0) {
            if self.player_stand.is_none_or(|si| !in_stand(g, si, p.pos, 8.0)) {
                self.player_stand = (0..g.stands.len()).find(|si| in_stand(g, *si, p.pos, 8.0));
            }
        } else {
            self.player_stand = None;
        }
        self.since_tick += dt;
        if self.since_tick >= 1.0 {
            self.since_tick = 0.0;
            self.dispatch(g, tr, false);
        }
        self.plan(g);
        let t = tr.time();
        for vi in 0..self.vehicles.len() {
            match self.vehicles[vi].act {
                Act::Hooked | Act::Pushing => {
                    let Some((stand, _)) = self.vehicles[vi].job else { continue };
                    let m = tr.movers.iter().find(|m| m.stand == stand as usize && m.phase == Phase::Push && m.ramp_tug);
                    match m {
                        Some(m) if !m.pushed() => {
                            let nose = TYPES[m.ty as usize].nose;
                            let v = &mut self.vehicles[vi];
                            v.act = Act::Pushing;
                            let p = m.pos + m.hdg * (nose + 4.5);
                            v.v = (p - v.pos).length() / dt;
                            v.pos = p;
                            v.hdg = -m.hdg;
                            v.place(p, -m.hdg);
                        }
                        Some(m) => {
                            // Pushed: unhook and drive off to the stand's side, clear of its nose.
                            let side = right_of(m.hdg) * (g.stands[stand as usize].pos - m.pos).dot(right_of(m.hdg)).signum();
                            let (mh, mp) = (m.hdg, m.pos);
                            let v = &mut self.vehicles[vi];
                            v.job = None;
                            let tn = &mut self.turns[stand as usize];
                            if tn.veh[S_PUSH] == vi as u16 {
                                tn.veh[S_PUSH] = NO_VEH;
                            }
                            let _ = mp;
                            let p = v.pos;
                            v.act = Act::Away;
                            self.leave_to_side(g, vi, [p + side * 9.0 - mh * 1.0, p + side * 18.0 + mh * 6.0]);
                        }
                        None => {
                            if self.vehicles[vi].act == Act::Pushing {
                                self.vehicles[vi].job = None;
                                self.leave(g, vi, false);
                            }
                        }
                    }
                    continue;
                }
                Act::Work => {
                    let v = &mut self.vehicles[vi];
                    if t < v.until {
                        v.lift = (v.lift + dt / 14.0).min(1.0);
                    } else {
                        v.lift = (v.lift - dt / 12.0).max(0.0);
                        if v.lift <= 0.0 {
                            self.leave(g, vi, false);
                        }
                    }
                    continue;
                }
                _ => {}
            }
            if self.vehicles[vi].want.is_some() {
                continue;
            }
            self.drive(vi, g, tr, dt, player);
        }
    }

    fn leave_to_side(&mut self, g: &Geo, vi: usize, exit: [Vec2; 2]) {
        let net = &g.ramp;
        let v = &self.vehicles[vi];
        let (pos, comp) = (v.pos, net.comp[v.node as usize]);
        let best = self.free_spot(net, comp, pos);
        let v = &mut self.vehicles[vi];
        if let Some(k) = best {
            self.taken[k] = true;
            v.spot = k as u32;
            v.home = net.spots[k].p;
            v.want = Some(Want { exit, n_exit: 2, tail: [Vec2::ZERO; 3], n_tail: 0, spot: k as u32 });
            v.act = Act::Away;
        } else {
            v.act = Act::Parked;
        }
    }

    /// Along its track, giving way; what it does when it gets there.
    fn drive(&mut self, vi: usize, g: &Geo, tr: &mut Traffic, dt: f32, player: Option<Player>) {
        let v = &self.vehicles[vi];
        let len = v.track.len();
        if v.s >= len - 0.05 {
            if matches!(v.act, Act::Go | Act::Away | Act::Back) {
                self.arrive(vi, g, tr);
            }
            return;
        }
        let ahead_dir = if v.rev { -v.hdg } else { v.hdg };
        // Give way: to aircraft on the ground near ahead, the player, a vehicle just ahead.
        let look = v.pos + ahead_dir * (4.0 + v.v * 1.2);
        let mut blocked = false;
        for m in &tr.movers {
            if m.alt > 1.0 || !matches!(m.phase, Phase::Push | Phase::TaxiIn | Phase::TaxiOut) {
                continue;
            }
            if self.vehicles.get(vi).is_some_and(|v| v.act == Act::Away && v.kind == Kind::Push) && m.phase == Phase::Push {
                continue;
            }
            let ty = &TYPES[m.ty as usize];
            let nose = m.pos + m.hdg * (ty.nose + m.v * 4.0);
            let tail = m.pos - m.hdg * (ty.len - ty.nose);
            let d = crate::airports::seg_dist(look, nose, tail);
            // (One standing still, held in a queue, is driven round, clear of its fuselage.)
            let still = m.v < 0.3 && m.phase != Phase::Push;
            let clear = if still { ty.rf + 4.0 } else { ty.span * 0.5 + 6.0 };
            if v.stuck < GHOST && d < clear && (crate::airports::seg_dist(v.pos, nose, tail) > d || (!still && d < ty.rf + 8.0)) {
                blocked = true;
                break;
            }
        }
        if let Some(p) = player {
            if p.h < 15.0 && (look - p.pos).length() < p.radius + 6.0 && (v.pos - p.pos).length() > (look - p.pos).length() {
                blocked = true;
            }
        }
        if !blocked && v.stuck < GHOST {
            for (j, o) in self.vehicles.iter().enumerate() {
                if j == vi {
                    continue;
                }
                let d = o.pos - v.pos;
                let a = d.dot(ahead_dir);
                if a > 0.0 && a < 7.5 + v.v && d.perp_dot(ahead_dir).abs() < 2.4 && (o.v < v.v + 0.5 || o.hdg.dot(ahead_dir) < 0.3) {
                    blocked = true;
                    break;
                }
            }
        }
        let v = &mut self.vehicles[vi];
        let mut vmax: f32 = match v.kind {
            Kind::Ops => 9.0,
            Kind::Bags | Kind::Push => 6.5,
            _ => 8.0,
        };
        if v.rev {
            vmax = 1.6;
        }
        let bend = v.track.bend(v.s, 25.0);
        vmax = vmax.min(9.0 - bend * 9.0).max(2.0);
        if v.s > v.slow_s {
            vmax = vmax.min(2.8);
        }
        let left = len - v.s;
        vmax = vmax.min((2.0 * 1.2 * left).sqrt() + 0.3);
        if blocked {
            vmax = 0.0;
            v.stuck += dt;
            if v.stuck >= GHOST {
                // Held up too long: it finds its way past (none of it is solid) for a while.
                v.stuck = GHOST + 15.0;
            }
        } else {
            v.stuck = (v.stuck - dt).max(0.0);
        }
        v.v = if v.v < vmax { (v.v + 1.5 * dt).min(vmax) } else { (v.v - 3.5 * dt).max(vmax) };
        v.s = (v.s + v.v * dt).min(len);
        let c = 2.2f32;
        let p = (v.track.at(v.s - c) + v.track.at(v.s + c)) * 0.5;
        let d = v.track.at(v.s + c) - v.track.at(v.s - c);
        v.pos = p;
        if d.length() > 0.3 {
            let want = if v.rev { -d.normalize() } else { d.normalize() };
            // Turned at most so fast.
            let turn = v.hdg.perp_dot(want).atan2(v.hdg.dot(want));
            let max = (1.6 * dt).max(0.0);
            let a = turn.clamp(-max, max);
            let (s, co) = a.sin_cos();
            v.hdg = Vec2::new(v.hdg.x * co - v.hdg.y * s, v.hdg.x * s + v.hdg.y * co).normalize_or(want);
        }
    }

    fn arrive(&mut self, vi: usize, g: &Geo, tr: &mut Traffic) {
        let net = &g.ramp;
        let t = tr.time();
        let v = &mut self.vehicles[vi];
        v.v = 0.0;
        match v.act {
            Act::Go => {
                let Some((stand, svc)) = v.job else {
                    v.act = Act::Parked;
                    return;
                };
                let ty = tr.parked.iter().find(|p| p.stand == stand as usize).map(|p| p.ty);
                let Some(ty) = ty else {
                    self.leave(g, vi, false);
                    return;
                };
                let pl = place(&g.stands[stand as usize], ty, svc as usize, v.carts);
                v.hdg = pl.face;
                v.node = net.nearest(pl.tail[0], 160.0).unwrap_or(v.node);
                if svc as usize == S_PUSH {
                    v.act = Act::Hooked;
                } else {
                    v.act = Act::Work;
                    v.lift = 0.0;
                    v.until = v.until.max(t + 25.0);
                }
            }
            Act::Back => {
                v.rev = false;
                self.leave(g, vi, true);
            }
            Act::Away => {
                if v.spot != NONE {
                    v.hdg = net.spots[v.spot as usize].face;
                }
                v.act = Act::Parked;
            }
            _ => {}
        }
    }

    /// Instances (camera-relative) of the vehicles in view, and their lights.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(&self, g: &Geo, cam: DVec3, t: f64, night: bool, cap: &Caps, visible: &dyn Fn(DVec3, f64) -> bool, out: &mut Vec<(u32, Inst)>, lights: &mut Vec<Light>) {
        let up = g.dir3(Vec3::Z);
        let push = |out: &mut Vec<(u32, Inst)>, mesh: u32, o: Vec3, face: Vec2, tint: [f32; 3]| {
            let f = g.dir3(Vec3::new(face.x, face.y, 0.0));
            let x = f.cross(up);
            let z = -f;
            out.push((mesh, Inst { m: [[x.x, up.x, z.x, o.x], [x.y, up.y, z.y, o.y], [x.z, up.z, z.z, o.z]], tint: [tint[0], tint[1], tint[2], 0.0], ext: [0.0; 4] }));
        };
        const WHITE: [f32; 3] = [0.85, 0.85, 0.82];
        const PAINTS: [[f32; 3]; 4] = [WHITE, WHITE, [0.62, 0.72, 0.58], [0.55, 0.64, 0.75]];
        const TUGS: [[f32; 3]; 3] = [WHITE, [0.85, 0.62, 0.05], [0.72, 0.1, 0.06]];
        for (i, v) in self.vehicles.iter().enumerate() {
            let h = g.h(v.pos);
            let rel = g.world(v.pos, h as f64) - cam;
            let d = rel.length();
            if d > cap.lights {
                continue;
            }
            let o = rel.as_vec3();
            if d < cap.draw && visible(rel, 14.0 + v.trail() as f64) {
                match v.kind {
                    Kind::Fuel => push(out, am::M_FUEL, o, v.hdg, PAINTS[v.tint as usize % 4]),
                    Kind::Bags => {
                        push(out, am::M_TUG, o, v.hdg, TUGS[v.tint as usize % 3]);
                        if d < cap.draw * 0.7 {
                            for k in 0..v.carts {
                                let s = v.s - (4.6 + 3.6 * k as f32) * if v.rev { -1.0 } else { 1.0 };
                                let a = v.track.at(s - 1.4);
                                let b = v.track.at(s + 1.4);
                                let cp = (a + b) * 0.5;
                                let f = (b - a).normalize_or(v.hdg);
                                let co = (g.world(cp, g.h(cp) as f64) - cam).as_vec3();
                                push(out, am::M_CART, co, f, WHITE);
                            }
                        }
                    }
                    Kind::Cater => {
                        push(out, am::M_CATER, o, v.hdg, WHITE);
                        let y = 1.35 + (v.lift_to - 1.35).max(0.0) * smooth(v.lift);
                        push(out, am::M_CATER_BOX, o + up * y, v.hdg, WHITE);
                    }
                    Kind::Push => push(out, am::M_PUSHBACK, o, v.hdg, [1.0; 3]),
                    Kind::Ops => push(out, am::M_VAN, o, v.hdg, [1.0; 3]),
                }
            }
            if !v.running() || lights.len() + 6 > crate::render::MAX_DYN_LIGHTS {
                continue;
            }
            // The beacon: an amber beam turning about 90 times a minute, and its glow.
            let top = match v.kind {
                Kind::Fuel => 2.75,
                Kind::Bags => 1.95,
                Kind::Cater => 2.6,
                Kind::Push => 2.25,
                Kind::Ops => 2.2,
            };
            let fwd = g.dir3(Vec3::new(v.hdg.x, v.hdg.y, 0.0));
            let side = fwd.cross(up);
            let bpos = o + up * top - fwd * if v.kind == Kind::Fuel { -3.6 } else { 0.0 };
            let th = (t * 9.4 + i as f64 * 1.7) as f32;
            let beam = g.dir3(Vec3::new(th.cos(), th.sin(), 0.0));
            let l = |p: Vec3, inten: f32, col: [u8; 3], dir: Vec3, spread: f32, by_day: u8| Light { pos: p.into(), inten, dir: dir.into(), spread, col: [col[0], col[1], col[2], 0], fx: [0, 0, 255, by_day] };
            lights.push(l(bpos, 260.0, L_YELLOW, beam, 0.55, 1));
            lights.push(l(bpos, 22.0, L_YELLOW, Vec3::ZERO, 0.0, 1));
            if night && d < cap.lights * 0.8 {
                let (front, back, hy) = match v.kind {
                    Kind::Fuel => (4.65, 4.4, 0.95),
                    Kind::Bags => (1.3, 1.25, 0.7),
                    Kind::Cater => (4.65, 4.6, 1.0),
                    Kind::Push => (3.45, 3.45, 0.9),
                    Kind::Ops => (2.97, 2.67, 0.85),
                };
                let w = if v.kind == Kind::Bags { 0.5 } else { 0.8 };
                for sx in [-1.0f32, 1.0] {
                    lights.push(l(o + fwd * front + side * (sx * w) + up * hy, 70.0, L_WHITE, fwd, -0.25, 0));
                    lights.push(l(o - fwd * back + side * (sx * w) + up * hy, 10.0, L_RED, -fwd, -0.4, 0));
                }
            }
        }
    }

    /// The nearest vehicle of a kind to `p` (-1 any moving): where, which way it faces, its size.
    pub fn view_target(&self, g: &Geo, kind: i32, p: DVec3) -> Option<(DVec3, DVec3, f64)> {
        let want = |v: &Veh| match kind {
            -1 => v.moving(),
            k => v.kind as i32 == k && (k == Kind::Ops as i32 || v.act != Act::Parked),
        };
        let v = self.vehicles.iter().filter(|v| want(v)).min_by(|a, b| {
            let da = (g.world(a.pos, g.h(a.pos) as f64) - p).length();
            let db = (g.world(b.pos, g.h(b.pos) as f64) - p).length();
            da.total_cmp(&db)
        })?;
        let at = g.world(v.pos, g.h(v.pos) as f64);
        let f = g.dir3(Vec3::new(v.hdg.x, v.hdg.y, 0.0)).as_dvec3();
        Some((at, f, 8.0))
    }

    /// What everyone is doing, for the log.
    pub fn summary(&self) -> String {
        let mut n = [0usize; 7];
        for v in &self.vehicles {
            n[v.act as usize] += 1;
        }
        format!("parked {}, going {}, working {}, backing {}, returning {}, hooked {}, pushing {}", n[0], n[1], n[2], n[3], n[4], n[5], n[6])
    }
}

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Where the services stop at a stand, for each airliner size: on the
    /// right (service) side clear of the fuselage, the tug at the nose,
    /// clear of each other, the catering box up to the sill.
    #[test]
    fn places_are_round_the_aircraft() {
        let dir = Vec2::new(0.6, 0.8);
        let st = Stand { pos: Vec2::new(100.0, -40.0), dir, size: 4, gate: String::new(), node: 0, terminal: true };
        let r = right_of(dir);
        for ty in 2u8..=4 {
            let t = &TYPES[ty as usize];
            let o = st.pos - dir * t.nose;
            let mut seen: Vec<(usize, Vec2)> = Vec::new();
            for svc in 0..SERVICES {
                if svc == S_FWD && ty < 4 || svc == S_CATER && ty < 3 {
                    continue;
                }
                let p = place(&st, ty, svc, 4);
                let (along, side) = ((p.at - o).dot(dir), (p.at - o).dot(r));
                if svc == S_PUSH {
                    assert!((along - t.nose - 4.5).abs() < 0.01 && side.abs() < 0.01, "tug at the nose");
                    assert!(p.face.dot(dir) < -0.99, "tug faces the aircraft");
                } else {
                    assert!(side > t.rf + 4.0, "ty {ty} svc {svc}: on the right, clear of the fuselage ({side:.1} m out)");
                    assert!(along > -(t.len - t.nose) && along < t.nose, "ty {ty} svc {svc}: alongside");
                }
                // The way in ends where it stops, and comes from outside the aircraft's box.
                assert!((p.tail[p.n_tail as usize - 1] - p.at).length() < 0.01);
                assert!((p.tail[0] - p.at).length() > 9.0);
                for (k, q) in &seen {
                    assert!((p.at - *q).length() > 6.0, "ty {ty}: services {k} and {svc} too close");
                }
                seen.push((svc, p.at));
                if svc == S_CATER {
                    assert!((p.lift - t.sill).abs() < 0.2 && p.lift > 2.6, "the box goes up to the sill, above the cab");
                    // Backing out ends facing forward, ahead of where it was.
                    let end = p.back[3];
                    assert!((end - p.at).dot(r) > 8.0);
                }
            }
        }
    }

    /// The A* finds the way round a block, and none to a part not joined.
    #[test]
    fn routes_are_found() {
        let nodes = vec![Vec2::new(0.0, 0.0), Vec2::new(100.0, 0.0), Vec2::new(100.0, 100.0), Vec2::new(0.0, 100.0), Vec2::new(500.0, 500.0)];
        let edges = [(0u32, 1u32), (1, 2), (2, 3), (3, 0)];
        let mut lists: Vec<Vec<(u32, f32, u16)>> = vec![Vec::new(); nodes.len()];
        for (a, b) in edges {
            let d = (nodes[a as usize] - nodes[b as usize]).length();
            lists[a as usize].push((b, d, ROAD));
            lists[b as usize].push((a, d, ROAD));
        }
        let mut first = Vec::new();
        let mut adj = Vec::new();
        for l in &lists {
            first.push(adj.len() as u32);
            adj.extend_from_slice(l);
        }
        first.push(adj.len() as u32);
        let net = Net { nodes, first, adj, comp: vec![0, 0, 0, 0, 4], ..Default::default() };
        let mut s = Search::default();
        let mut out = Vec::new();
        assert!(s.run(&net, 0, 2, &mut out));
        assert_eq!(out.len(), 3);
        assert!(s.run(&net, 1, 3, &mut out) && out.len() == 3);
        assert!(!s.run(&net, 0, 4, &mut out));
        assert!(s.run(&net, 0, 0, &mut out) && out == vec![0]);
    }

    /// `AIRPORT=LFPG cargo test --release ramp_runs -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn ramp_runs() {
        let cache = dirs::cache_dir().unwrap().join("fablegame");
        let src = crate::sources::Sources::new(crate::fetch::Fetcher::new(cache, false), String::new());
        for code in std::env::var("AIRPORT").unwrap_or("LFPG".into()).split(',') {
            let idx = crate::airports::Db::get().find(code).unwrap();
            let t0 = std::time::Instant::now();
            let g = crate::airports::build_geo(&src, idx).unwrap();
            println!("{code}: geo built in {:.0} ms", t0.elapsed().as_secs_f64() * 1000.0);
            let mut tr = Traffic::new(&g, idx.wrapping_mul(2654435761) ^ 0x5bd1e995);
            let cap = caps(Level::High);
            // (The camera over the middle of the stands.)
            let focus = g.stands.iter().map(|s| s.pos).sum::<Vec2>() / g.stands.len().max(1) as f32;
            let mut ramp = Ramp::new(&g, &mut tr, &cap, None, focus).expect("ramp");
            let (mut plans, mut plan_ms, mut plan_worst) = (0, 0.0f64, 0.0f64);
            let net = &g.ramp;
            println!("{code}: network {:.1} km roads, {:.1} km taxi lanes, {} nodes, {} spots, {} stands served; {} vehicles", net.road_m / 1000.0, net.taxi_m / 1000.0, net.nodes.len(), net.spots.len(), net.serve.iter().filter(|s| **s).count(), ramp.vehicles.len());
            // The network drawn, for a look: roads grey, taxi lanes blue, links red, spots green, stands served orange.
            if let Ok(dir) = std::env::var("RAMP_SVG") {
                let mut s = String::new();
                let (lo, hi) = net.nodes.iter().fold((Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)), |(l, h), p| (l.min(*p), h.max(*p)));
                s += &format!("<svg xmlns='http://www.w3.org/2000/svg' viewBox='{} {} {} {}' style='background:#111'>", lo.x - 50.0, -hi.y - 50.0, hi.x - lo.x + 100.0, hi.y - lo.y + 100.0);
                s += &format!("<rect x='{}' y='{}' width='{}' height='{}' fill='#111'/>", lo.x - 50.0, -hi.y - 50.0, hi.x - lo.x + 100.0, hi.y - lo.y + 100.0);
                for a in 0..net.nodes.len() {
                    for e in &net.adj[net.first[a] as usize..net.first[a + 1] as usize] {
                        if (e.0 as usize) > a {
                            let (p, q) = (net.nodes[a], net.nodes[e.0 as usize]);
                            let col = ["#999", "#48f", "#f33"][e.2 as usize];
                            s += &format!("<line x1='{:.1}' y1='{:.1}' x2='{:.1}' y2='{:.1}' stroke='{col}' stroke-width='3'/>", p.x, -p.y, q.x, -q.y);
                        }
                    }
                }
                for r in &g.runways {
                    s += &format!("<line x1='{:.1}' y1='{:.1}' x2='{:.1}' y2='{:.1}' stroke='#fff' stroke-width='{}' opacity='0.3'/>", r.a.x, -r.a.y, r.b.x, -r.b.y, r.width);
                }
                for (si, st) in g.stands.iter().enumerate() {
                    let col = if net.serves(si) { "#f80" } else { "#555" };
                    let b = st.pos - st.dir * 20.0;
                    s += &format!("<line x1='{:.1}' y1='{:.1}' x2='{:.1}' y2='{:.1}' stroke='{col}' stroke-width='6'/>", st.pos.x, -st.pos.y, b.x, -b.y);
                }
                for sp in &net.spots {
                    s += &format!("<circle cx='{:.1}' cy='{:.1}' r='4' fill='#3f3'/>", sp.p.x, -sp.p.y);
                }
                s += "</svg>";
                std::fs::write(format!("{dir}/{code}.svg"), s).unwrap();
                let mut comps: HashMap<u32, (usize, usize)> = HashMap::new();
                for (i, c) in net.comp.iter().enumerate() {
                    comps.entry(*c).or_default().0 += 1;
                    let _ = i;
                }
                for sp in &net.spots {
                    comps.entry(net.comp[sp.node as usize]).or_default().1 += 1;
                }
                let mut cv: Vec<(usize, usize)> = comps.values().copied().collect();
                cv.sort_by(|a, b| b.0.cmp(&a.0));
                println!("{code}: {} parts of the network; the biggest (nodes, spots): {:?}", cv.len(), &cv[..cv.len().min(12)]);
            }
            let dt = 1.0 / 30.0;
            let mut worst = 0.0f64;
            let mut total = 0.0f64;
            let steps = (1500.0 / dt) as usize;
            let mut went = 0.0f32;
            let mut stuck = 0.0f32;
            for k in 0..steps {
                tr.step(&g, dt, 270.0, 8.0, 1.0, None);
                let pending = ramp.vehicles.iter().filter(|v| v.want.is_some()).count();
                if pending > 0 {
                    let t1 = std::time::Instant::now();
                    ramp.plan(&g);
                    let e = t1.elapsed().as_secs_f64() * 1000.0;
                    plans += 1;
                    plan_ms += e;
                    plan_worst = plan_worst.max(e);
                }
                let t1 = std::time::Instant::now();
                ramp.step(&g, &mut tr, dt, None, focus);
                let e = t1.elapsed().as_secs_f64() * 1000.0;
                if e > 1.0 {
                    println!("  slow step {e:.2} ms at t={:.1}s ({pending} routes wanted, tick {})", k as f32 * dt, ramp.since_tick == 0.0);
                }
                worst = worst.max(e);
                total += e;
                for v in &ramp.vehicles {
                    if v.moving() {
                        went += v.v * dt;
                        if v.v < 0.05 {
                            stuck += dt;
                        }
                    }
                }
                if k % (120.0 / dt) as usize == 0 {
                    println!("{code} t={:.0}s: {} | movers {:?}", k as f32 * dt, ramp.summary(), tr.movers.iter().map(|m| m.phase).collect::<Vec<_>>());
                    for v in ramp.vehicles.iter().filter(|v| v.act == Act::Go).take(4) {
                        let crow = (v.track.pts[v.track.pts.len() - 1] - v.track.pts[0]).length();
                        println!("    {:?} going: {:.0}/{:.0} m ({crow:.0} m as the crow flies) at {:.1} m/s, stuck {:.0} s", v.kind, v.s, v.track.len(), v.v, v.stuck);
                    }
                }
            }
            println!("{code}: driven {:.1} km in all, {:.0} vehicle-s standing still while under way", went / 1000.0, stuck);
            println!("{code}: jobs given {}, none of the kind on that part {}, none near {}", ramp.stats[0], ramp.stats[1], ramp.stats[2]);
            println!("{code}: {plans} routes found, {:.3} ms each on average, {:.3} ms at worst", plan_ms / plans.max(1) as f64, plan_worst);
            println!("{code}: ramp step {:.3} ms a frame on average, {:.3} ms at worst", total / steps as f64, worst);
        }
    }
}
