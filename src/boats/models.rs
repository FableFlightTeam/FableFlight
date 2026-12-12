//! The boats' and ships' models, built here from their dimensions: a lofted
//! hull (antifouling below the boot-top, the instance's paint above, a deck
//! on top) and the boxes, cylinders and sails of what stands on it. Each type
//! has a near model and a light far one (a dozen hull stations instead of
//! some forty, no small fittings). Materials are inst.wgsl's `boat_surface`
//! codes (`mat`); the paint colours given here are the fixed ones (decks,
//! deckhouses, antifouling), the hull's and the funnel's come per instance.
//!
//! Body frame as everywhere in the game: x to starboard, y up from the
//! waterline, z aft; the origin amidships on the waterline (for the sails,
//! at their pivot).
//!
//! Dimensions are those of common types, rounded: a Panamax-size container
//! ship (about 200 x 32 m, 11 m draught, four tiers on deck), a product
//! tanker (about 183 x 32 m, the "MR" size), a Supramax bulk carrier (about
//! 190 x 32 m, four deck cranes), a ro-pax ferry (about 175 x 28 m), a
//! double-ended car ferry (about 60 x 15 m, scaled per route), an 11 m
//! cruising sloop (mast some 15 m above the water, a fin keel drawing about
//! 1.9 m), a 10 m flybridge motor cruiser and a 6 m centre-console runabout
//! with an outboard. The small craft have open cockpits sunk into their
//! decks, raked stems and glossy gelcoat hulls. They are generic, after no
//! particular boat or ship.

use crate::render::MeshVertex;
use glam::Vec3;

/// inst.wgsl `boat_surface` materials (vertex colour alpha).
pub mod mat {
    pub const HULL: f32 = 2.50;
    /// a small craft's glossy gelcoat (the hull's colour per instance)
    pub const GRP: f32 = 2.52;
    pub const BOTTOM: f32 = 2.55;
    pub const PAINT: f32 = 2.60;
    pub const WINDOWS: f32 = 2.62;
    pub const GLAZING: f32 = 2.63;
    pub const DECK: f32 = 2.65;
    pub const TEAK: f32 = 2.67;
    pub const GLASS: f32 = 2.70;
    pub const BOXES: f32 = 2.75;
    pub const SAIL: f32 = 2.80;
    pub const METAL: f32 = 2.85;
    pub const BLACK: f32 = 2.90;
    pub const FUNNEL: f32 = 2.95;
}

pub type MeshData = (Vec<MeshVertex>, Vec<u32>);

/// Linear colours.
const WHITE: [f32; 3] = [0.62, 0.62, 0.6];
const ANTIFOUL: [f32; 3] = [0.22, 0.03, 0.02];
const BOOT: [f32; 3] = [0.02, 0.02, 0.02];
const GREEN_DECK: [f32; 3] = [0.05, 0.12, 0.06];
const RED_DECK: [f32; 3] = [0.16, 0.035, 0.025];
const GREY_DECK: [f32; 3] = [0.12, 0.12, 0.11];
const ORANGE: [f32; 3] = [0.75, 0.2, 0.02];
const YELLOW: [f32; 3] = [0.6, 0.42, 0.03];
const TEAK: [f32; 3] = [0.32, 0.17, 0.07];
/// A cockpit's insides: off-white gelcoat whatever the hull's colour.
const GELCOAT: [f32; 3] = [0.58, 0.58, 0.55];
/// A yacht's moulded non-skid deck.
const NONSKID: [f32; 3] = [0.5, 0.5, 0.47];
const METAL: [f32; 3] = [0.6, 0.6, 0.62];

fn c(rgb: [f32; 3], m: f32) -> [f32; 4] {
    [rgb[0], rgb[1], rgb[2], m]
}

#[derive(Default)]
pub struct Mb {
    pub v: Vec<MeshVertex>,
    pub i: Vec<u32>,
}

impl Mb {
    fn vert(&mut self, p: Vec3, n: Vec3, col: [f32; 4]) -> u32 {
        self.v.push(MeshVertex { pos: p.into(), nrm: n.into(), col });
        self.v.len() as u32 - 1
    }

    /// A flat polygon (convex, in order).
    pub fn poly(&mut self, p: &[Vec3], col: [f32; 4]) {
        let mut n = Vec3::ZERO;
        for k in 1..p.len() - 1 {
            n += (p[k] - p[0]).cross(p[k + 1] - p[0]);
        }
        let n = n.normalize_or_zero();
        let b = self.v.len() as u32;
        for q in p {
            self.vert(*q, n, col);
        }
        for k in 1..p.len() as u32 - 1 {
            self.i.extend([b, b + k, b + k + 1]);
        }
    }

    /// An axis-aligned box.
    pub fn cuboid(&mut self, lo: Vec3, hi: Vec3, col: [f32; 4]) {
        self.block(lo, hi, 0.0, 0.0, col);
    }

    /// A box whose top is `inset_x`, `inset_z` smaller on each side (a
    /// tapered funnel, a deckhouse with sloping fronts). No bottom face.
    pub fn block(&mut self, lo: Vec3, hi: Vec3, inset_x: f32, inset_z: f32, col: [f32; 4]) {
        let b = |x: bool, z: bool| Vec3::new(if x { hi.x } else { lo.x }, lo.y, if z { hi.z } else { lo.z });
        let t = |x: bool, z: bool| Vec3::new(if x { hi.x - inset_x } else { lo.x + inset_x }, hi.y, if z { hi.z - inset_z } else { lo.z + inset_z });
        self.poly(&[b(false, true), b(true, true), t(true, true), t(false, true)], col);
        self.poly(&[b(true, false), b(false, false), t(false, false), t(true, false)], col);
        self.poly(&[b(true, true), b(true, false), t(true, false), t(true, true)], col);
        self.poly(&[b(false, false), b(false, true), t(false, true), t(false, false)], col);
        self.poly(&[t(false, true), t(true, true), t(true, false), t(false, false)], col);
    }

    /// A box from `a` to `b` (its middle line), `w` wide and `h` high (a
    /// boom, a crane's jib, a stay).
    pub fn beam(&mut self, a: Vec3, b: Vec3, w: f32, h: f32, col: [f32; 4]) {
        let d = (b - a).normalize_or_zero();
        let s = if d.y.abs() > 0.95 { Vec3::X } else { d.cross(Vec3::Y).normalize() };
        let u = s.cross(d).normalize();
        let (s, u) = (s * 0.5 * w, u * 0.5 * h);
        let q = [a - s - u, a + s - u, a + s + u, a - s + u];
        let r = [b - s - u, b + s - u, b + s + u, b - s + u];
        for k in 0..4 {
            let k1 = (k + 1) % 4;
            self.poly(&[q[k], q[k1], r[k1], r[k]], col);
        }
        self.poly(&[q[3], q[2], q[1], q[0]], col);
        self.poly(&[r[0], r[1], r[2], r[3]], col);
    }

    /// An upright cylinder (a mast, a funnel, a crane's post), `n` sides.
    pub fn cylinder(&mut self, base: Vec3, r0: f32, r1: f32, h: f32, n: usize, col: [f32; 4]) {
        let ring = |k: usize, r: f32, y: f32| {
            let a = k as f32 / n as f32 * std::f32::consts::TAU;
            base + Vec3::new(a.cos() * r, y, a.sin() * r)
        };
        let b = self.v.len() as u32;
        for k in 0..=n {
            let a = k as f32 / n as f32 * std::f32::consts::TAU;
            let nrm = Vec3::new(a.cos(), (r0 - r1) / h.max(1e-3), a.sin()).normalize();
            self.vert(ring(k, r0, 0.0), nrm, col);
            self.vert(ring(k, r1, h), nrm, col);
        }
        for k in 0..n as u32 {
            let (p, q) = (b + 2 * k, b + 2 * k + 2);
            self.i.extend([p, q, q + 1, p, q + 1, p + 1]);
        }
        let top: Vec<Vec3> = (0..n).map(|k| ring(n - 1 - k, r1, h)).collect();
        self.poly(&top, col);
    }

    /// A smooth surface over a grid of points (rows of equal length), its
    /// normals averaged over the grid; `bands` colours the rows (j) between
    /// two indices, the rows on a boundary kept twice so the colours (and
    /// materials) do not blend.
    pub fn grid(&mut self, rows: &[Vec<Vec3>], bands: &[(usize, usize, [f32; 4])], flip: bool) {
        let (ni, nj) = (rows.len(), rows[0].len());
        let mut nrm = vec![Vec3::ZERO; ni * nj];
        for i in 0..ni - 1 {
            for j in 0..nj - 1 {
                let (a, b, cc, d) = (rows[i][j], rows[i + 1][j], rows[i + 1][j + 1], rows[i][j + 1]);
                let mut n = (b - a).cross(d - a) + (d - cc).cross(b - cc);
                if flip {
                    n = -n;
                }
                for (ii, jj) in [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)] {
                    nrm[ii * nj + jj] += n;
                }
            }
        }
        for &(j0, j1, col) in bands {
            let b = self.v.len() as u32;
            let w = (j1 - j0 + 1) as u32;
            for row in rows.iter().enumerate() {
                for j in j0..=j1 {
                    self.vert(row.1[j], nrm[row.0 * nj + j].normalize_or_zero(), col);
                }
            }
            for i in 0..ni as u32 - 1 {
                for j in 0..w - 1 {
                    let (a, bb) = (b + i * w + j, b + (i + 1) * w + j);
                    if flip {
                        self.i.extend([a, a + 1, bb + 1, a, bb + 1, bb]);
                    } else {
                        self.i.extend([a, bb, bb + 1, a, bb + 1, a + 1]);
                    }
                }
            }
        }
    }

    /// A triangular sail from `tack` (luff foot), `head` and `clew`, bellied
    /// `camber` (share of the chord) to +x; double-sided by the shader.
    pub fn sail(&mut self, tack: Vec3, head: Vec3, clew: Vec3, camber: f32, n: usize, col: [f32; 4]) {
        let mut rows = Vec::new();
        for i in 0..=n {
            let v = i as f32 / n as f32;
            // Luff and leech points at this height, the chord between.
            let luff = tack.lerp(head, v);
            let leech = clew.lerp(head, v);
            let chord = (leech - luff).length();
            let row: Vec<Vec3> = (0..=4)
                .map(|j| {
                    let u = j as f32 / 4.0;
                    let p = luff.lerp(leech, u);
                    p + Vec3::X * (camber * chord * (std::f32::consts::PI * u).sin() * (1.0 - 0.4 * u))
                })
                .collect();
            rows.push(row);
        }
        self.grid(&rows, &[(0, 4, col)], false);
    }

    /// A thin fin (a keel, a rudder) on the centreline: its root chord
    /// `root` long from `a` aft, its tip chord `tip` from `b`, `t` thick.
    pub fn fin(&mut self, a: Vec3, root: f32, b: Vec3, tip: f32, t: f32, col: [f32; 4]) {
        let h = 0.5 * t;
        let (r0, r1, t0, t1) = (a, a + Vec3::Z * root, b, b + Vec3::Z * tip);
        // (Sides tapered to a blade at the leading and trailing edges.)
        for s in [-1.0f32, 1.0] {
            let o = Vec3::X * s * h;
            let (rm, tm) = ((r0 + r1) * 0.5 + o, (t0 + t1) * 0.5 + o * 0.6);
            let q = [[r0, rm, tm, t0], [rm, r1, t1, tm]];
            for f in q {
                if s > 0.0 { self.poly(&f, col) } else { self.poly(&[f[0], f[3], f[2], f[1]], col) }
            }
        }
    }

    /// A ring (a wheel) upright across the boat, round `ctr`.
    pub fn ring(&mut self, ctr: Vec3, r: f32, n: usize, t: f32, col: [f32; 4]) {
        let p = |k: usize| {
            let a = k as f32 / n as f32 * std::f32::consts::TAU;
            ctr + Vec3::new(a.cos() * r, a.sin() * r, 0.0)
        };
        for k in 0..n {
            self.beam(p(k), p(k + 1), t, t, col);
        }
        self.beam(p(0), p(n / 2), t * 0.7, t * 0.7, col);
    }

    /// Stanchions at the points and a rail along their tops, `h` high.
    pub fn rail(&mut self, pts: &[Vec3], h: f32, t: f32, col: [f32; 4]) {
        for (k, p) in pts.iter().enumerate() {
            self.beam(*p, *p + Vec3::Y * h, t, t, col);
            if k > 0 {
                self.beam(pts[k - 1] + Vec3::Y * h, *p + Vec3::Y * h, t, t, col);
                self.beam(pts[k - 1] + Vec3::Y * 0.5 * h, *p + Vec3::Y * 0.5 * h, t * 0.6, t * 0.6, col);
            }
        }
    }

    pub fn finish(self) -> MeshData {
        (self.v, self.i)
    }
}

/// A hull's shape, along its length (u 0 at the bow, 1 at the stern).
pub struct Hull {
    pub len: f32,
    pub beam: f32,
    pub draft: f32,
    /// freeboard amidships, and the sheer: extra height at the bow and stern
    pub free: f32,
    pub sheer: (f32, f32),
    /// how far aft the bow's taper runs, and from where the stern's starts
    pub bow: f32,
    pub stern: f32,
    /// the transom's half breadth, a share of the beam's
    pub transom: f32,
    /// deadrise: the bottom's rise to the bilge, a share of the draught (0 flat, ~0.6 a V hull)
    pub vee: f32,
    /// flare: the deck edge beyond the waterline at the bow (share of half beam)
    pub flare: f32,
    /// a bow at both ends (double-ended ferry)
    pub double: bool,
    pub deck: [f32; 4],
    pub bottom: [f32; 3],
    /// the deck's plan at the bow: the taper's exponent (2.2 a full ship's
    /// bow, 1.4 a yacht's fine one)
    pub entry: f32,
    /// the stem's overhang, a share of the length: the waterline starts
    /// this far aft of the stem head (0 a plumb stem)
    pub rake: f32,
    /// an open cockpit sunk into the deck (small craft)
    pub well: Option<Well>,
}

#[derive(Clone, Copy)]
/// A cockpit well from `u0` to `u1` (shares of the length from the bow), its
/// coamings `rim` wide inside the deck edge, its sole `depth` under the
/// deck's lowest point over it.
pub struct Well {
    pub u0: f32,
    pub u1: f32,
    pub rim: f32,
    pub depth: f32,
    pub sole: [f32; 4],
}

/// A small craft's deckhouse (a coachroof, a saloon, a console): its side
/// profile a trapezoid (the front raked from `zf0` at the foot to `zf1` at
/// the top, the back from `za0` to `za1`), its sides falling in from `hw0`
/// to `hw1`.
pub struct Cabin {
    pub hw0: f32,
    pub hw1: f32,
    pub y0: f32,
    pub y1: f32,
    pub zf0: f32,
    pub zf1: f32,
    pub za0: f32,
    pub za1: f32,
}

impl Cabin {
    pub fn build(&self, m: &mut Mb, sides: [f32; 4], front: [f32; 4], top: [f32; 4]) {
        let (fl, fr) = (Vec3::new(-self.hw0, self.y0, self.zf0), Vec3::new(self.hw0, self.y0, self.zf0));
        let (al, ar) = (Vec3::new(-self.hw0, self.y0, self.za0), Vec3::new(self.hw0, self.y0, self.za0));
        let (tfl, tfr) = (Vec3::new(-self.hw1, self.y1, self.zf1), Vec3::new(self.hw1, self.y1, self.zf1));
        let (tal, tar) = (Vec3::new(-self.hw1, self.y1, self.za1), Vec3::new(self.hw1, self.y1, self.za1));
        m.poly(&[fr, fl, tfl, tfr], front);
        m.poly(&[al, ar, tar, tal], sides);
        m.poly(&[tfl, tal, tar, tfr], top);
        m.poly(&[fr, tfr, tar, ar], sides);
        m.poly(&[fl, al, tal, tfl], sides);
    }

    /// A window on the side `s` (+1 starboard), between two heights and
    /// two stations, just proud of the wall.
    #[allow(clippy::too_many_arguments)]
    pub fn window(&self, m: &mut Mb, s: f32, y0: f32, y1: f32, z0: f32, z1: f32, col: [f32; 4]) {
        let x = |y: f32| s * (self.hw0 + (self.hw1 - self.hw0) * (y - self.y0) / (self.y1 - self.y0) + 0.012);
        let p = [Vec3::new(x(y0), y0, z0), Vec3::new(x(y1), y1, z0), Vec3::new(x(y1), y1, z1), Vec3::new(x(y0), y0, z1)];
        if s > 0.0 { m.poly(&p, col) } else { m.poly(&[p[3], p[2], p[1], p[0]], col) }
    }
}

/// A ship's hull, its defaults.
const SHIP: Hull = Hull { len: 0.0, beam: 0.0, draft: 0.0, free: 0.0, sheer: (0.0, 0.0), bow: 0.2, stern: 0.88, transom: 0.85, vee: 0.0, flare: 0.2, double: false, deck: [0.0; 4], bottom: ANTIFOUL, entry: 2.2, rake: 0.0, well: None };

impl Hull {
    fn half(&self, u: f32) -> f32 {
        let hb = 0.5 * self.beam;
        if u < self.bow {
            let t = u / self.bow;
            hb * (1.0 - (1.0 - t).powf(self.entry)).max(if self.double { 0.45 } else { 0.015 })
        } else if u > self.stern {
            let t = (u - self.stern) / (1.0 - self.stern);
            if self.double {
                hb * (1.0 - t.powf(2.2)).max(0.45)
            } else {
                hb * (1.0 - (1.0 - self.transom) * t * t)
            }
        } else {
            hb
        }
    }
    fn height(&self, u: f32) -> f32 {
        let f = self.free;
        let a = (1.0 - u / 0.35).max(0.0);
        let b = ((u - 0.7) / 0.3).max(0.0);
        f + self.sheer.0 * a * a + self.sheer.1 * b * b
    }
    fn z(&self, u: f32) -> f32 {
        (u - 0.5) * self.len
    }
    /// The deck's edge at u (starboard).
    pub fn edge(&self, u: f32) -> Vec3 {
        Vec3::new(self.half(u), self.height(u), self.z(u))
    }
    /// The deck height at a length along (from the bow, m).
    pub fn deck_at(&self, z: f32) -> f32 {
        self.height((z / self.len + 0.5).clamp(0.0, 1.0))
    }

    /// The hull's starboard side: a section per station, keel to deck edge.
    fn section(&self, u: f32) -> Vec<Vec3> {
        let hb = self.half(u);
        let end = if self.double { u.min(1.0 - u) } else { u };
        // The waterline is finer than the deck at the ends (flare).
        let fl = self.flare * (1.0 - (end / self.bow.max(0.01)).min(1.0));
        let hw = hb * (1.0 - fl);
        // The stem and the stern rise from the keel (the forefoot rounded
        // up to where the stem's overhang meets the water).
        let fore = ((end - self.rake) / 0.06).max(0.0).min(1.0).powf(0.5);
        let t = self.draft * fore * if !self.double && u > 0.92 { 1.0 - (u - 0.92) / 0.08 * 0.75 } else { 1.0 };
        let t = t.max(0.05);
        let z = self.z(u);
        let top = self.height(u);
        let boot = (0.06 * self.free).clamp(0.12, 0.6);
        let mut pts = vec![
            Vec3::new(0.0, -t, z),
            Vec3::new(hw * 0.55, -t + t * self.vee * 0.55, z),
            Vec3::new(hw * 0.97, -t * (0.42 - 0.25 * self.vee).max(0.12), z),
            Vec3::new(hw, -0.02, z),
            Vec3::new(hw + (hb - hw) * 0.12, boot, z),
            Vec3::new(hw + (hb - hw) * 0.12, boot, z),
            Vec3::new(hb, top, z),
        ];
        if !self.double && self.rake > 0.0 && end < self.rake {
            // The raked stem: under its line from the stem head down to the
            // waterline, the section closes onto the centreline (the bow
            // flares out from the stem above it).
            let k = end / self.rake;
            let ys = top * (1.0 - k).powf(1.3) + (-0.05) * k;
            for p in pts.iter_mut().take(6) {
                if p.y < ys {
                    *p = Vec3::new(0.0, ys, z);
                }
            }
        }
        pts
    }

    /// A band along both sides, `d0` to `d1` under the deck edge from `u0`
    /// to `u1` (a boot stripe, a row of hull windows), just proud of the hull.
    #[allow(clippy::too_many_arguments)]
    pub fn stripe(&self, m: &mut Mb, u0: f32, u1: f32, d0: f32, d1: f32, col: [f32; 4]) {
        let n = 24;
        let mut rows = Vec::new();
        for k in 0..=n {
            let u = u0 + (u1 - u0) * k as f32 / n as f32;
            let sec = self.section(u);
            let (lo, hi) = (sec[5], sec[6]);
            let at = |d: f32| {
                let t = ((hi.y - d - lo.y) / (hi.y - lo.y).max(1e-3)).clamp(0.0, 1.0);
                let p = lo.lerp(hi, t);
                Vec3::new(p.x + 0.012, p.y, p.z)
            };
            rows.push(vec![at(d0), at(d1)]);
        }
        m.grid(&rows, &[(0, 1, col)], false);
        let port: Vec<Vec<Vec3>> = rows.iter().map(|r| r.iter().rev().map(|p| Vec3::new(-p.x, p.y, p.z)).collect()).collect();
        m.grid(&port, &[(0, 1, col)], false);
    }

    /// Lofts the hull: both sides, the transom, the deck (and the cockpit
    /// well sunk into it).
    pub fn build(&self, m: &mut Mb, stations: usize, hull_col: [f32; 4]) {
        let mut us: Vec<f32> = (0..=stations)
            .map(|i| {
                let t = i as f32 / stations as f32;
                // (More stations at the ends, where the shape changes.)
                0.5 - 0.5 * (std::f32::consts::PI * t).cos()
            })
            .collect();
        if let Some(w) = &self.well {
            // (Stations at the well's ends, so its walls fall on them.)
            for e in [w.u0, w.u1] {
                if !us.iter().any(|&u| (u - e).abs() < 1e-4) {
                    us.push(e);
                }
            }
            us.sort_by(f32::total_cmp);
        }
        let rows: Vec<Vec<Vec3>> = us.iter().map(|&u| self.section(u)).collect();
        let bands = [(0usize, 3usize, c(self.bottom, mat::BOTTOM)), (3, 4, c(BOOT, mat::BOTTOM)), (5, 6, hull_col)];
        // (Rows run aft, points up the section: flipped, the normals face out.)
        m.grid(&rows, &bands, true);
        let mirror: Vec<Vec<Vec3>> = rows.iter().map(|r| r.iter().map(|p| Vec3::new(-p.x, p.y, p.z)).collect()).collect();
        m.grid(&mirror, &bands, false);
        // Deck: between the two deck edges (ahead of and abaft the well).
        let camber = 0.004 * self.beam;
        let deck_rows = |sel: &dyn Fn(f32) -> bool| -> Vec<Vec<Vec3>> {
            us.iter().filter(|&&u| sel(u)).map(|&u| {
                let e = self.edge(u);
                vec![Vec3::new(-e.x, e.y, e.z), Vec3::new(0.0, e.y + camber, e.z), e]
            }).collect()
        };
        match &self.well {
            None => m.grid(&deck_rows(&|_| true), &[(0, 2, self.deck)], false),
            Some(w) => {
                let fore = deck_rows(&|u| u <= w.u0 + 1e-4);
                let aft = deck_rows(&|u| u >= w.u1 - 1e-4);
                for part in [fore, aft] {
                    if part.len() > 1 {
                        m.grid(&part, &[(0, 2, self.deck)], false);
                    }
                }
                let inside: Vec<f32> = us.iter().copied().filter(|&u| u >= w.u0 - 1e-4 && u <= w.u1 + 1e-4).collect();
                let low = inside.iter().map(|&u| self.height(u)).fold(f32::MAX, f32::min);
                let ys = low - w.depth;
                let inner = |u: f32| (self.half(u) - w.rim).max(0.05);
                // Side decks and coamings, each side; the well's sides; its sole.
                let mut side_deck = Vec::new();
                let mut wall = Vec::new();
                let mut sole = Vec::new();
                for &u in &inside {
                    let e = self.edge(u);
                    let xi = inner(u);
                    side_deck.push(vec![Vec3::new(xi, e.y, e.z), e]);
                    wall.push(vec![Vec3::new(xi, ys, e.z), Vec3::new(xi, e.y, e.z)]);
                    sole.push(vec![Vec3::new(-xi, ys, e.z), Vec3::new(xi, ys, e.z)]);
                }
                let flip = |rows: &[Vec<Vec3>]| -> Vec<Vec<Vec3>> { rows.iter().map(|r| r.iter().rev().map(|p| Vec3::new(-p.x, p.y, p.z)).collect()).collect() };
                m.grid(&side_deck, &[(0, 1, self.deck)], false);
                m.grid(&flip(&side_deck), &[(0, 1, self.deck)], false);
                m.grid(&wall, &[(0, 1, c(GELCOAT, mat::PAINT))], false);
                m.grid(&flip(&wall), &[(0, 1, c(GELCOAT, mat::PAINT))], false);
                m.grid(&sole, &[(0, 1, w.sole)], false);
                // The well's fore and aft ends.
                let (a, b) = (w.u0, w.u1);
                let (xa, xb) = (inner(a), inner(b));
                let (za, zb) = (self.z(a), self.z(b));
                let (ha, hb) = (self.height(a), self.height(b));
                let col = c(GELCOAT, mat::PAINT);
                m.poly(&[Vec3::new(-xa, ys, za), Vec3::new(xa, ys, za), Vec3::new(xa, ha, za), Vec3::new(-xa, ha, za)], col);
                m.poly(&[Vec3::new(xb, ys, zb), Vec3::new(-xb, ys, zb), Vec3::new(-xb, hb, zb), Vec3::new(xb, hb, zb)], col);
            }
        }
        // The transom (the blunt ends of a double-ender).
        let ends: &[(usize, f32)] = if self.double { &[(0, -1.0), (rows.len() - 1, 1.0)] } else { &[(rows.len() - 1, 1.0)] };
        for &(r, dir) in ends {
            let s = &rows[r];
            let mut ring: Vec<Vec3> = s.iter().rev().copied().collect();
            ring.extend(s.iter().skip(1).map(|p| Vec3::new(-p.x, p.y, p.z)));
            let z = s[0].z;
            // (Fanned from the middle at the boot-top: the outline is not convex.)
            let ctr = Vec3::new(0.0, 0.3 * self.free, z);
            let b = m.v.len() as u32;
            m.vert(ctr, Vec3::Z * dir, hull_col);
            for p in &ring {
                m.vert(*p, Vec3::Z * dir, hull_col);
            }
            let n = ring.len() as u32;
            for k in 0..n {
                if dir > 0.0 {
                    m.i.extend([b, b + 1 + (k + 1) % n, b + 1 + k]);
                } else {
                    m.i.extend([b, b + 1 + k, b + 1 + (k + 1) % n]);
                }
            }
        }
    }
}

/// A deckhouse: stacked tiers, each `deck` high, set back `step` on every
/// side, `win` its walls' material (windows or glazing), a flat roof.
#[allow(clippy::too_many_arguments)]
fn deckhouse(m: &mut Mb, x: f32, z0: f32, z1: f32, y0: f32, tiers: usize, deck: f32, step: f32, col: [f32; 3], win: f32) {
    for k in 0..tiers {
        let s = step * k as f32;
        let (lo, hi) = (Vec3::new(-x + s, y0 + deck * k as f32, z0 + s), Vec3::new(x - s, y0 + deck * (k + 1) as f32, z1 - s * 0.3));
        m.cuboid(lo, hi, c(col, win));
    }
}

/// Lifeboats in their davits along a deck, `n` a side.
fn lifeboats(m: &mut Mb, x: f32, y: f32, z0: f32, z1: f32, n: usize, len: f32) {
    for k in 0..n {
        let z = z0 + (z1 - z0) * (k as f32 + 0.5) / n as f32;
        for s in [-1.0f32, 1.0] {
            m.block(Vec3::new(s * x - 1.4, y, z - 0.5 * len), Vec3::new(s * x + 1.4, y + 2.4, z + 0.5 * len), 0.5, 0.8, c(ORANGE, mat::PAINT));
        }
    }
}

/// A funnel: tapered, in the company's colours, sooty at the top.
fn funnel(m: &mut Mb, z: f32, y0: f32, h: f32, w: f32, l: f32) {
    m.block(Vec3::new(-0.5 * w, y0, z - 0.5 * l), Vec3::new(0.5 * w, y0 + h * 0.85, z + 0.5 * l), 0.05 * w, 0.08 * l, c([1.0; 3], mat::FUNNEL));
    m.block(Vec3::new(-0.45 * w, y0 + h * 0.85, z - 0.42 * l), Vec3::new(0.45 * w, y0 + h, z + 0.42 * l), 0.02, 0.02, c([0.02; 3], mat::BLACK));
}

/// A ship's bridge (a deck on the deckhouse, `house` half wide), glazed
/// across the front and out to its wings, and a radar mast on its top.
#[allow(clippy::too_many_arguments)]
fn bridge_top(m: &mut Mb, house: f32, half: f32, z0: f32, z1: f32, y: f32, mast: f32) {
    m.cuboid(Vec3::new(-house, y - 2.8, z0 + 2.9), Vec3::new(house, y - 0.2, z1), c(WHITE, mat::WINDOWS));
    m.cuboid(Vec3::new(-half, y - 2.6, z0), Vec3::new(half, y - 0.2, z0 + 3.0), c(WHITE, mat::GLAZING));
    m.cuboid(Vec3::new(-half, y - 0.2, z0), Vec3::new(half, y, z1), c(WHITE, mat::PAINT));
    let zm = 0.5 * (z0 + z1);
    m.beam(Vec3::new(0.0, y, zm), Vec3::new(0.0, y + mast, zm), 0.5, 0.5, c(WHITE, mat::PAINT));
    m.beam(Vec3::new(-3.0, y + 0.6 * mast, zm), Vec3::new(3.0, y + 0.6 * mast, zm), 0.3, 0.2, c(WHITE, mat::PAINT));
}

// -------------------------------------------------------------- the types

fn container_ship(far: bool) -> MeshData {
    let h = Hull { len: 200.0, beam: 32.2, draft: 11.0, free: 8.0, sheer: (3.5, 1.0), bow: 0.22, stern: 0.86, transom: 0.85, vee: 0.0, flare: 0.25, double: false, deck: c(GREY_DECK, mat::DECK), bottom: ANTIFOUL, rake: 0.03, ..SHIP };
    let mut m = Mb::default();
    h.build(&mut m, if far { 12 } else { 40 }, c([1.0; 3], mat::HULL));
    // Accommodation aft (a fifth of the way from the stern), bridge on top.
    let (za, zb) = (55.0, 68.0);
    let y0 = h.deck_at(za);
    deckhouse(&mut m, 12.0, za, zb, y0, 7, 2.8, 0.0, WHITE, mat::WINDOWS);
    let top = y0 + 7.0 * 2.8;
    bridge_top(&mut m, 12.0, 16.1, za, zb, top + 2.8, 9.0);
    funnel(&mut m, zb + 2.5, y0, 22.0, 6.0, 5.0);
    // Containers: bays of 40-foot boxes, 12 across, ahead of the deckhouse
    // (two bays aft of it), stacked from the hatch covers (the 4th tier up).
    let mut k = -7i32;
    while (k as f32) * 12.5 < za - 13.0 {
        let z0 = k as f32 * 12.5;
        // (Four to six tiers, fewer up the bow where the deck is narrower.)
        let tiers = if k < -5 { 3 } else { 4 + ((k * 7 + 3).rem_euclid(3)) as i32 };
        // (As many rows across as the deck takes at the bay's forward end.)
        let room = h.half((z0 / h.len + 0.5).max(0.0)) - 0.8;
        let rows = ((room / 2.44) as i32 * 2).clamp(2, 12);
        let w = rows as f32 * 2.44 * 0.5;
        let y = 4.0 * 2.59;
        m.cuboid(Vec3::new(-w - 0.3, y - 1.8, z0 - 0.2), Vec3::new(w + 0.3, y, z0 + 12.4), c(GREY_DECK, mat::PAINT));
        m.cuboid(Vec3::new(-w, y, z0), Vec3::new(w, y + tiers as f32 * 2.59, z0 + 12.19), c([1.0; 3], mat::BOXES));
        if !far && k % 2 == 0 {
            // Lashing bridges between the bays.
            m.cuboid(Vec3::new(-w, y, z0 - 0.3), Vec3::new(w, y + 2.0 * 2.59, z0 - 0.1), c(YELLOW, mat::PAINT));
        }
        k += 1;
    }
    for k in 6..8 {
        let z0 = k as f32 * 12.5;
        let y = 4.0 * 2.59;
        // (Narrower over the stern's run aft.)
        let room = h.half(((z0 + 12.19) / h.len + 0.5).min(1.0)) - 0.3;
        let w = ((room / 2.44) as i32 * 2).clamp(2, 12) as f32 * 1.22;
        m.cuboid(Vec3::new(-w, y, z0), Vec3::new(w, y + 3.0 * 2.59, z0 + 12.19), c([1.0; 3], mat::BOXES));
    }
    if !far {
        // Forecastle breakwater and the anchors' hawse pipes.
        m.block(Vec3::new(-12.0, h.deck_at(-80.0), -82.0), Vec3::new(12.0, h.deck_at(-80.0) + 2.5, -80.5), 0.0, 0.6, c(WHITE, mat::PAINT));
        for s in [-1.0f32, 1.0] {
            m.cuboid(Vec3::new(s * 6.0 - 0.8, h.deck_at(-90.0) - 4.0, -91.5), Vec3::new(s * 6.0 + 0.8, h.deck_at(-90.0) - 2.2, -89.5), c(BOOT, mat::BLACK));
        }
        lifeboats(&mut m, 13.0, y0 + 2.8, zb - 6.0, zb - 1.0, 1, 8.0);
    }
    m.finish()
}

fn tanker(far: bool) -> MeshData {
    let h = Hull { len: 183.0, beam: 32.2, draft: 11.5, free: 6.5, sheer: (3.0, 0.8), bow: 0.18, stern: 0.88, transom: 0.85, vee: 0.0, flare: 0.2, double: false, deck: c(GREEN_DECK, mat::DECK), bottom: ANTIFOUL, rake: 0.02, ..SHIP };
    let mut m = Mb::default();
    h.build(&mut m, if far { 12 } else { 40 }, c([1.0; 3], mat::HULL));
    let (za, zb) = (64.0, 78.0);
    let y0 = h.deck_at(za);
    deckhouse(&mut m, 12.0, za, zb, y0, 6, 2.8, 0.0, WHITE, mat::WINDOWS);
    bridge_top(&mut m, 12.0, 16.1, za, zb, y0 + 6.0 * 2.8 + 2.8, 8.0);
    funnel(&mut m, zb + 5.0, y0, 19.0, 5.5, 6.0);
    // The catwalk down the middle, the pipes along it, the manifold amidships.
    let yd = h.deck_at(0.0);
    if !far {
        m.cuboid(Vec3::new(-0.8, yd + 2.0, -78.0), Vec3::new(0.8, yd + 2.3, za), c(WHITE, mat::PAINT));
        for x in [-3.0f32, -2.0, 2.0, 3.0] {
            m.beam(Vec3::new(x, yd + 0.6, -80.0), Vec3::new(x, yd + 0.6, za - 2.0), 0.6, 0.6, c(GREEN_DECK, mat::PAINT));
        }
        m.cuboid(Vec3::new(-14.0, yd, -4.0), Vec3::new(14.0, yd + 1.6, 4.0), c(RED_DECK, mat::PAINT));
        m.cylinder(Vec3::new(0.0, yd, -5.0), 0.4, 0.3, 9.0, 8, c(WHITE, mat::PAINT));
        m.beam(Vec3::new(0.0, yd + 8.0, -5.0), Vec3::new(10.0, yd + 4.0, -2.0), 0.5, 0.5, c(WHITE, mat::PAINT));
        m.cylinder(Vec3::new(0.0, h.deck_at(-82.0), -82.0), 0.6, 0.4, 10.0, 8, c(WHITE, mat::PAINT));
        lifeboats(&mut m, 13.0, y0 + 2.8, zb - 6.0, zb - 1.0, 1, 8.0);
        // Hatches and vents in a row each side.
        for k in 0..12 {
            let z = -72.0 + k as f32 * 11.0;
            for s in [-1.0f32, 1.0] {
                m.cuboid(Vec3::new(s * 8.0 - 0.6, yd, z - 0.6), Vec3::new(s * 8.0 + 0.6, yd + 1.0, z + 0.6), c(GREEN_DECK, mat::PAINT));
            }
        }
    } else {
        m.cuboid(Vec3::new(-14.0, yd, -4.0), Vec3::new(14.0, yd + 1.6, 4.0), c(RED_DECK, mat::PAINT));
    }
    m.finish()
}

fn bulker(far: bool) -> MeshData {
    let h = Hull { len: 190.0, beam: 32.2, draft: 12.0, free: 6.5, sheer: (3.5, 0.8), bow: 0.18, stern: 0.88, transom: 0.85, vee: 0.0, flare: 0.2, double: false, deck: c(RED_DECK, mat::DECK), bottom: ANTIFOUL, rake: 0.02, ..SHIP };
    let mut m = Mb::default();
    h.build(&mut m, if far { 12 } else { 40 }, c([1.0; 3], mat::HULL));
    let (za, zb) = (66.0, 80.0);
    let y0 = h.deck_at(za);
    deckhouse(&mut m, 12.0, za, zb, y0, 6, 2.8, 0.0, WHITE, mat::WINDOWS);
    bridge_top(&mut m, 12.0, 16.1, za, zb, y0 + 6.0 * 2.8 + 2.8, 8.0);
    funnel(&mut m, zb + 5.0, y0, 19.0, 5.5, 6.0);
    // Five holds under their hatch covers; four cranes between them.
    let yd = h.deck_at(0.0);
    for k in 0..5 {
        let z = -68.0 + k as f32 * 26.5;
        m.block(Vec3::new(-10.5, yd, z), Vec3::new(10.5, yd + 2.4, z + 19.0), 0.8, 0.0, c(RED_DECK, mat::PAINT));
    }
    for k in 0..4 {
        let z = -68.0 + 19.0 + 3.75 + k as f32 * 26.5;
        let s = if k % 2 == 0 { 1.0f32 } else { -1.0 };
        m.cylinder(Vec3::new(s * 3.0, yd, z), 1.6, 1.4, 10.0, if far { 6 } else { 10 }, c(YELLOW, mat::PAINT));
        m.cuboid(Vec3::new(s * 3.0 - 1.8, yd + 10.0, z - 2.2), Vec3::new(s * 3.0 + 1.8, yd + 13.0, z + 2.2), c(YELLOW, mat::PAINT));
        // (The jib stowed, lying along the deck over the next hatch.)
        m.beam(Vec3::new(s * 3.0, yd + 11.0, z), Vec3::new(s * 2.0, yd + 6.0, z + 25.0), 1.0, 1.4, c(YELLOW, mat::PAINT));
    }
    if !far {
        lifeboats(&mut m, 13.0, y0 + 2.8, zb - 6.0, zb - 1.0, 1, 8.0);
        m.cylinder(Vec3::new(0.0, h.deck_at(-85.0), -85.0), 0.5, 0.35, 9.0, 8, c(WHITE, mat::PAINT));
    }
    m.finish()
}

fn ropax(far: bool) -> MeshData {
    let h = Hull { len: 175.0, beam: 28.0, draft: 6.5, free: 9.5, sheer: (2.5, 0.0), bow: 0.22, stern: 0.9, transom: 0.95, vee: 0.1, flare: 0.25, double: false, deck: c(GREY_DECK, mat::DECK), bottom: ANTIFOUL, rake: 0.035, ..SHIP };
    let mut m = Mb::default();
    h.build(&mut m, if far { 12 } else { 40 }, c([1.0; 3], mat::HULL));
    // Superstructure: the vehicle decks closed in (painted like the hull
    // above, white here), then passenger decks with long window bands and
    // cabins above, the bridge forward, stepped back aft.
    let y0 = h.free;
    let hx = 13.6;
    m.block(Vec3::new(-hx, y0, -60.0), Vec3::new(hx, y0 + 5.6, 82.0), 0.0, 0.0, c(WHITE, mat::WINDOWS));
    m.block(Vec3::new(-hx, y0 + 5.6, -54.0), Vec3::new(hx, y0 + 11.2, 76.0), 0.0, 0.0, c(WHITE, mat::GLAZING));
    m.block(Vec3::new(-hx + 0.6, y0 + 11.2, -50.0), Vec3::new(hx - 0.6, y0 + 16.8, 66.0), 0.0, 0.0, c(WHITE, mat::WINDOWS));
    m.block(Vec3::new(-hx + 1.2, y0 + 16.8, -47.0), Vec3::new(hx - 1.2, y0 + 19.6, 40.0), 0.0, 0.0, c(WHITE, mat::WINDOWS));
    // The bridge with its wings, glazed round the front.
    m.cuboid(Vec3::new(-hx - 0.8, y0 + 19.6, -47.0), Vec3::new(hx + 0.8, y0 + 22.4, -38.0), c(WHITE, mat::GLAZING));
    m.cuboid(Vec3::new(-hx - 0.8, y0 + 22.4, -47.0), Vec3::new(hx + 0.8, y0 + 22.8, -38.0), c(WHITE, mat::PAINT));
    m.beam(Vec3::new(0.0, y0 + 22.8, -42.0), Vec3::new(0.0, y0 + 30.0, -40.0), 0.6, 0.6, c(WHITE, mat::PAINT));
    // Twin funnels aft.
    for s in [-1.0f32, 1.0] {
        m.block(Vec3::new(s * 6.0 - 2.2, y0 + 16.8, 46.0), Vec3::new(s * 6.0 + 2.2, y0 + 26.0, 56.0), 0.3, 1.5, c([1.0; 3], mat::FUNNEL));
        m.cuboid(Vec3::new(s * 6.0 - 1.6, y0 + 26.0, 48.0), Vec3::new(s * 6.0 + 1.6, y0 + 26.8, 54.0), c([0.02; 3], mat::BLACK));
    }
    if !far {
        lifeboats(&mut m, hx + 0.6, y0 + 9.0, -40.0, 50.0, 6, 9.0);
        // The bow visor's line and the stern door, darker.
        m.cuboid(Vec3::new(-9.0, 0.8, 87.0), Vec3::new(9.0, y0 - 0.5, 87.6), c([0.08, 0.08, 0.09], mat::PAINT));
        // Sun deck rails.
        for s in [-1.0f32, 1.0] {
            m.cuboid(Vec3::new(s * (hx - 1.2) - 0.05, y0 + 19.6, -36.0), Vec3::new(s * (hx - 1.2) + 0.05, y0 + 20.6, 40.0), c(WHITE, mat::PAINT));
        }
    }
    m.finish()
}

fn small_ferry(far: bool) -> MeshData {
    // Double-ended, the same at both ends: blunt ends where the ramps come
    // down, the car deck open fore and aft, passenger rooms along both
    // sides under the upper deck, a lounge on it and the wheelhouse on top.
    let h = Hull { len: 60.0, beam: 15.0, draft: 2.8, free: 2.4, sheer: (0.6, 0.6), bow: 0.2, stern: 0.8, transom: 1.0, vee: 0.1, flare: 0.2, double: true, deck: c(GREY_DECK, mat::DECK), bottom: ANTIFOUL, ..SHIP };
    let mut m = Mb::default();
    h.build(&mut m, if far { 10 } else { 30 }, c([1.0; 3], mat::HULL));
    let y0 = h.free;
    for s in [-1.0f32, 1.0] {
        m.cuboid(Vec3::new(s * 7.4 - if s > 0.0 { 2.6 } else { 0.0 }, y0, -18.0), Vec3::new(s * 7.4 + if s < 0.0 { 2.6 } else { 0.0 }, y0 + 5.2, 18.0), c(WHITE, mat::GLAZING));
    }
    // The upper deck across, the lounge on it, the wheelhouse on top.
    m.cuboid(Vec3::new(-7.6, y0 + 5.2, -16.0), Vec3::new(7.6, y0 + 5.6, 16.0), c(WHITE, mat::PAINT));
    m.block(Vec3::new(-6.2, y0 + 5.6, -11.0), Vec3::new(6.2, y0 + 8.4, 11.0), 0.0, 0.8, c(WHITE, mat::GLAZING));
    m.cuboid(Vec3::new(-6.4, y0 + 8.4, -10.4), Vec3::new(6.4, y0 + 8.7, 10.4), c(WHITE, mat::PAINT));
    m.cuboid(Vec3::new(-4.5, y0 + 8.7, -2.4), Vec3::new(4.5, y0 + 11.1, 2.4), c(WHITE, mat::GLAZING));
    m.cuboid(Vec3::new(-4.7, y0 + 11.1, -2.6), Vec3::new(4.7, y0 + 11.4, 2.6), c(WHITE, mat::PAINT));
    for s in [-1.0f32, 1.0] {
        m.block(Vec3::new(s * 5.0 - 0.7, y0 + 8.7, 3.2), Vec3::new(s * 5.0 + 0.7, y0 + 12.0, 5.2), 0.08, 0.15, c([1.0; 3], mat::FUNNEL));
        m.cuboid(Vec3::new(s * 5.0 - 0.55, y0 + 12.0, 3.4), Vec3::new(s * 5.0 + 0.55, y0 + 12.3, 5.0), c([0.02; 3], mat::BLACK));
    }
    m.beam(Vec3::new(0.0, y0 + 11.4, 0.0), Vec3::new(0.0, y0 + 14.0, 0.0), 0.25, 0.25, c(WHITE, mat::PAINT));
    // The ramps raised at both ends.
    for s in [-1.0f32, 1.0] {
        let z = s * 0.5 * h.len;
        let e = h.edge(0.0);
        m.block(Vec3::new(-e.x + 0.2, e.y, z - 0.3), Vec3::new(e.x - 0.2, e.y + 2.6, z + 0.3), 0.0, 0.0, c(YELLOW, mat::PAINT));
    }
    if !far {
        // Bulwarks along the open car deck, fore and aft.
        for (u0, u1) in [(0.0f32, 0.2f32), (0.8, 1.0)] {
            let pts: Vec<Vec3> = (0..=6).map(|k| h.edge(u0 + (u1 - u0) * k as f32 / 6.0)).collect();
            for s in [-1.0f32, 1.0] {
                for w in pts.windows(2) {
                    let (a, b) = (Vec3::new(s * (w[0].x - 0.15), w[0].y + 0.55, w[0].z), Vec3::new(s * (w[1].x - 0.15), w[1].y + 0.55, w[1].z));
                    m.beam(a, b, 0.25, 1.1, c(WHITE, mat::PAINT));
                }
            }
        }
        // Liferaft canisters along the upper deck, a few cars and a lorry parked.
        for s in [-1.0f32, 1.0] {
            for z in [-14.0f32, -12.6, 12.6, 14.0] {
                m.cylinder(Vec3::new(s * 6.9, y0 + 5.6, z), 0.35, 0.35, 1.2, 8, c(WHITE, mat::PAINT));
            }
        }
        for (x, z, l, w, hh, col) in [(-3.4f32, -14.0f32, 4.6f32, 1.8f32, 1.45f32, [0.3, 0.02, 0.02]), (-3.4, -8.5, 4.4, 1.8, 1.45, [0.5, 0.5, 0.5]), (0.0, -12.0, 10.0, 2.5, 3.4, [0.55, 0.55, 0.52]), (3.4, -14.5, 4.2, 1.8, 1.5, [0.02, 0.05, 0.15]), (3.4, 10.5, 4.6, 1.8, 1.45, [0.04, 0.04, 0.04]), (-3.4, 12.0, 4.4, 1.8, 1.5, [0.6, 0.6, 0.58])] {
            m.block(Vec3::new(x - 0.5 * w, y0, z - 0.5 * l), Vec3::new(x + 0.5 * w, y0 + hh, z + 0.5 * l), 0.1, 0.4, c(col, mat::PAINT));
        }
    }
    m.finish()
}

/// The sloop's hull, deck, coachroof, cockpit, keel, mast and rigging; the
/// sails (and the boom) apart.
pub const SLOOP_MAST: [f32; 2] = [1.55, -1.3]; // the mast's foot (on the coachroof), its z
pub const SLOOP_TACK: [f32; 3] = [0.0, 1.42, -5.2]; // the jib's tack (forestay at the stem head)
fn sloop(far: bool) -> MeshData {
    let navy = [0.03, 0.04, 0.12];
    let well = Well { u0: 0.67, u1: 0.94, rim: 0.42, depth: 0.42, sole: c(TEAK, mat::TEAK) };
    let h = Hull { len: 11.0, beam: 3.7, draft: 0.55, free: 1.15, sheer: (0.3, 0.1), bow: 0.5, stern: 0.72, transom: 0.78, vee: 0.35, flare: 0.12, deck: c(NONSKID, mat::DECK), bottom: navy, entry: 1.45, rake: 0.08, well: Some(well), ..SHIP };
    let mut m = Mb::default();
    h.build(&mut m, if far { 10 } else { 28 }, c([1.0; 3], mat::GRP));
    let [yd, zm] = SLOOP_MAST;
    let zc = h.z(0.67);
    // The coachroof: a raked front, tumbled-in sides, the companionway aft
    // onto the cockpit.
    let y0 = h.free - 0.05;
    let roof = Cabin { hw0: 1.12, hw1: 0.96, y0, y1: yd + 0.02, zf0: -2.9, zf1: -2.35, za0: zc, za1: zc };
    roof.build(&mut m, c(WHITE, mat::PAINT), c(WHITE, mat::PAINT), c(NONSKID, mat::DECK));
    // The keel (a fin and its bulb) and the spade rudder, seen when she heels.
    m.fin(Vec3::new(0.0, -0.35, -0.95), 1.6, Vec3::new(0.0, -1.65, -0.45), 1.0, 0.24, c(navy, mat::BOTTOM));
    m.fin(Vec3::new(0.0, -0.1, 4.05), 0.55, Vec3::new(0.0, -1.35, 4.2), 0.35, 0.08, c(navy, mat::BOTTOM));
    if !far {
        m.beam(Vec3::new(0.0, -1.75, -0.95), Vec3::new(0.0, -1.75, 0.75), 0.36, 0.3, c(navy, mat::BOTTOM));
        // Long ports along the coachroof, the hull's portlights, the
        // companionway's hatch.
        for s in [-1.0f32, 1.0] {
            roof.window(&mut m, s, y0 + 0.2, y0 + 0.36, -1.9, 0.9, c([0.02; 3], mat::GLASS));
        }
        h.stripe(&mut m, 0.36, 0.56, 0.5, 0.62, c([0.02; 3], mat::GLASS));
        h.stripe(&mut m, 0.02, 0.98, 0.1, 0.16, c([1.0; 3], mat::FUNNEL));
        m.poly(&[Vec3::new(-0.35, y0 - 0.3, zc + 0.01), Vec3::new(0.35, y0 - 0.3, zc + 0.01), Vec3::new(0.33, yd, zc + 0.01), Vec3::new(-0.33, yd, zc + 0.01)], c(TEAK, mat::TEAK));
        // The sprayhood over the companionway, in the boat's canvas colour.
        m.block(Vec3::new(-0.85, yd, zc - 1.1), Vec3::new(0.85, yd + 0.55, zc + 0.15), 0.12, 0.45, c([1.0; 3], mat::FUNNEL));
        // Cockpit: the benches either side, the wheel on its pedestal.
        let ys = h.free - well.depth;
        for s in [-1.0f32, 1.0] {
            m.cuboid(Vec3::new(s * 1.15 - 0.25, ys, zc + 0.1), Vec3::new(s * 1.15 + 0.25, ys + 0.42, zc + 2.0), c(TEAK, mat::TEAK));
        }
        m.beam(Vec3::new(0.0, ys, zc + 2.3), Vec3::new(0.0, ys + 0.85, zc + 2.35), 0.14, 0.14, c(WHITE, mat::PAINT));
        m.ring(Vec3::new(0.0, ys + 0.9, zc + 2.45), 0.42, 10, 0.035, c(METAL, mat::METAL));
        // Pulpit, stanchions and lifelines, pushpit.
        let at = |z: f32, inset: f32| {
            let e = h.edge((z / h.len + 0.5).clamp(0.0, 1.0));
            Vec3::new(e.x - inset, e.y, z)
        };
        for s in [-1.0f32, 1.0] {
            let pts: Vec<Vec3> = [-5.2f32, -4.4, -2.6, -0.8, 1.0, 2.8, 4.6].iter().map(|&z| at(z, if z < -5.0 { 0.0 } else { 0.08 })).map(|p| Vec3::new(s * p.x, p.y, p.z)).collect();
            m.rail(&pts, 0.62, 0.025, c(METAL, mat::METAL));
            let p = at(4.6, 0.08);
            m.beam(Vec3::new(s * p.x, p.y + 0.62, p.z), Vec3::new(0.0, p.y + 0.62, p.z + 0.2), 0.025, 0.025, c(METAL, mat::METAL));
        }
        // Rigging: forestay, backstay, shrouds over the spreaders.
        let top = yd + 13.0;
        m.beam(Vec3::from(SLOOP_TACK), Vec3::new(0.0, top, zm), 0.02, 0.02, c(METAL, mat::METAL));
        m.beam(Vec3::new(0.0, yd + 14.0, zm), Vec3::new(0.0, h.free + 0.15, 5.4), 0.02, 0.02, c(METAL, mat::METAL));
        m.beam(Vec3::new(-0.95, yd + 7.0, zm), Vec3::new(0.95, yd + 7.0, zm), 0.05, 0.03, c(METAL, mat::METAL));
        for s in [-1.0f32, 1.0] {
            let foot = Vec3::new(s * 1.72, h.free + 0.05, zm + 0.2);
            let spreader = Vec3::new(s * 0.95, yd + 7.0, zm);
            m.beam(foot, spreader, 0.018, 0.018, c(METAL, mat::METAL));
            m.beam(spreader, Vec3::new(0.0, top, zm), 0.018, 0.018, c(METAL, mat::METAL));
            m.beam(foot, Vec3::new(s * 0.1, yd + 6.9, zm), 0.018, 0.018, c(METAL, mat::METAL));
        }
    }
    m.beam(Vec3::new(0.0, yd, zm), Vec3::new(0.0, yd + 14.0, zm), 0.2, 0.12, c(METAL, mat::METAL));
    m.finish()
}

/// The mainsail (pivot at the mast's foot, on deck) with its boom, and the
/// jib (pivot at the tack), both bellied to starboard: the instance mirrors
/// them on the other tack. `reefed`: furled, only the boom.
fn mainsail(far: bool) -> MeshData {
    let mut m = Mb::default();
    m.sail(Vec3::new(0.0, 0.9, 0.05), Vec3::new(0.0, 13.6, 0.1), Vec3::new(0.0, 1.0, 4.4), 0.08, if far { 3 } else { 8 }, c([0.72, 0.71, 0.68], mat::SAIL));
    m.beam(Vec3::new(0.0, 0.85, 0.0), Vec3::new(0.0, 0.85, 4.6), 0.1, 0.14, c(METAL, mat::METAL));
    m.finish()
}
fn jib(far: bool) -> MeshData {
    let mut m = Mb::default();
    let head = Vec3::new(0.0, SLOOP_MAST[0] + 12.6 - SLOOP_TACK[1], SLOOP_MAST[1] - SLOOP_TACK[2] - 0.4);
    m.sail(Vec3::new(0.0, 0.1, 0.1), head, Vec3::new(0.0, 0.5, 5.4), 0.1, if far { 3 } else { 8 }, c([0.72, 0.71, 0.68], mat::SAIL));
    m.finish()
}

/// A flybridge motor cruiser: the saloon with its raked windscreen, the
/// flybridge on its roof under a bimini, the cockpit aft, a bathing platform.
fn cruiser(far: bool) -> MeshData {
    let navy = [0.03, 0.04, 0.12];
    let well = Well { u0: 0.72, u1: 0.965, rim: 0.12, depth: 0.55, sole: c(TEAK, mat::TEAK) };
    let h = Hull { len: 10.0, beam: 3.4, draft: 0.75, free: 1.35, sheer: (0.45, 0.0), bow: 0.5, stern: 0.85, transom: 0.92, vee: 0.6, flare: 0.18, deck: c(NONSKID, mat::DECK), bottom: navy, entry: 1.5, rake: 0.1, well: Some(well), ..SHIP };
    let mut m = Mb::default();
    h.build(&mut m, if far { 10 } else { 26 }, c([1.0; 3], mat::GRP));
    let yd = h.free;
    let zc = h.z(0.72);
    // The saloon, glazed across the front.
    let sal = Cabin { hw0: 1.3, hw1: 1.14, y0: yd - 0.05, y1: yd + 1.15, zf0: -1.7, zf1: -0.6, za0: zc, za1: zc };
    sal.build(&mut m, c(WHITE, mat::PAINT), c(WHITE, mat::PAINT), c(WHITE, mat::PAINT));
    // (The windscreen: the front's upper part, framed.)
    let front = |t: f32, x: f32| Vec3::new(x * (sal.hw0 + (sal.hw1 - sal.hw0) * t), sal.y0 + (sal.y1 - sal.y0) * t, sal.zf0 + (sal.zf1 - sal.zf0) * t - 0.012);
    m.poly(&[front(0.4, 0.92), front(0.4, -0.92), front(0.92, -0.92), front(0.92, 0.92)], c([0.02; 3], mat::GLASS));
    // The flybridge on the saloon's roof: its coaming, the bimini over it.
    let yf = yd + 1.15;
    let fly = Cabin { hw0: 1.12, hw1: 1.06, y0: yf, y1: yf + 0.45, zf0: -0.5, zf1: -0.25, za0: zc + 0.4, za1: zc + 0.4 };
    fly.build(&mut m, c(WHITE, mat::PAINT), c(WHITE, mat::PAINT), c(NONSKID, mat::DECK));
    let yb = yf + 1.35;
    m.block(Vec3::new(-1.05, yb - 0.08, -0.1), Vec3::new(1.05, yb, zc + 0.2), 0.02, 0.1, c([1.0; 3], mat::FUNNEL));
    if !far {
        for s in [-1.0f32, 1.0] {
            sal.window(&mut m, s, yd + 0.45, yd + 0.95, -1.15, zc - 0.35, c([0.02; 3], mat::GLASS));
            m.beam(Vec3::new(s * 1.0, yf + 0.45, 0.0), Vec3::new(s * 1.0, yb - 0.08, -0.05), 0.04, 0.04, c(METAL, mat::METAL));
            m.beam(Vec3::new(s * 1.0, yf + 0.45, zc + 0.35), Vec3::new(s * 1.0, yb - 0.08, zc + 0.15), 0.04, 0.04, c(METAL, mat::METAL));
        }
        // Glass doors from the cockpit into the saloon.
        m.poly(&[Vec3::new(-0.9, yd - 0.05 - well.depth + 0.1, zc + 0.01), Vec3::new(0.9, yd - 0.05 - well.depth + 0.1, zc + 0.01), Vec3::new(0.9, yd + 1.0, zc + 0.01), Vec3::new(-0.9, yd + 1.0, zc + 0.01)], c([0.02; 3], mat::GLASS));
        // The helm on the flybridge, its windscreen and seats.
        m.block(Vec3::new(-0.75, yf + 0.45, -0.2), Vec3::new(0.15, yf + 0.95, 0.35), 0.0, 0.18, c(WHITE, mat::PAINT));
        m.poly(&[Vec3::new(-0.78, yf + 0.95, -0.05), Vec3::new(0.18, yf + 0.95, -0.05), Vec3::new(0.18, yf + 1.2, 0.08), Vec3::new(-0.78, yf + 1.2, 0.08)], c([0.02; 3], mat::GLASS));
        m.block(Vec3::new(-0.95, yf + 0.45, 0.75), Vec3::new(0.95, yf + 0.85, 1.25), 0.0, 0.1, c(GELCOAT, mat::PAINT));
        // Hull windows, a cove stripe, the bathing platform, the bow rail.
        h.stripe(&mut m, 0.3, 0.62, 0.52, 0.68, c([0.02; 3], mat::GLASS));
        h.stripe(&mut m, 0.02, 0.98, 0.14, 0.22, c([1.0; 3], mat::FUNNEL));
        m.cuboid(Vec3::new(-1.45, 0.28, 4.95), Vec3::new(1.45, 0.4, 5.65), c(TEAK, mat::TEAK));
        let at = |z: f32| {
            let e = h.edge((z / h.len + 0.5).clamp(0.0, 1.0));
            Vec3::new(e.x - 0.08, e.y, z)
        };
        for s in [-1.0f32, 1.0] {
            let pts: Vec<Vec3> = [-4.85f32, -4.2, -3.2, -2.2, -1.2, 0.0, 1.2].iter().map(|&z| at(z)).map(|p| Vec3::new(s * p.x.max(0.05), p.y, p.z)).collect();
            m.rail(&pts, 0.6, 0.03, c(METAL, mat::METAL));
        }
        // The anchor on its bow roller, the radar on the bimini's frame.
        m.cuboid(Vec3::new(-0.1, yd + 0.4, -5.15), Vec3::new(0.1, yd + 0.55, -4.6), c(METAL, mat::METAL));
        m.cylinder(Vec3::new(0.0, yb, 0.6), 0.28, 0.28, 0.2, 10, c(WHITE, mat::PAINT));
    }
    m.finish()
}

/// A centre-console runabout: an open cockpit, the console amidships with
/// its windscreen, a leaning post and a bench aft, an outboard on the transom.
fn runabout(far: bool) -> MeshData {
    let well = Well { u0: 0.2, u1: 0.93, rim: 0.13, depth: 0.48, sole: c(NONSKID, mat::DECK) };
    let h = Hull { len: 6.0, beam: 2.3, draft: 0.4, free: 0.8, sheer: (0.3, 0.0), bow: 0.5, stern: 0.88, transom: 0.92, vee: 0.6, flare: 0.15, deck: c(NONSKID, mat::DECK), bottom: [0.6, 0.6, 0.6], entry: 1.5, rake: 0.1, well: Some(well), ..SHIP };
    let mut m = Mb::default();
    h.build(&mut m, if far { 8 } else { 20 }, c([1.0; 3], mat::GRP));
    let ys = h.deck_at(2.6).min(h.deck_at(-1.8)) - well.depth;
    // The console, its windscreen.
    let con = Cabin { hw0: 0.42, hw1: 0.38, y0: ys, y1: ys + 0.95, zf0: -0.45, zf1: -0.2, za0: 0.35, za1: 0.35 };
    con.build(&mut m, c(WHITE, mat::PAINT), c(WHITE, mat::PAINT), c(GELCOAT, mat::PAINT));
    m.poly(&[Vec3::new(-0.44, ys + 0.95, -0.2), Vec3::new(0.44, ys + 0.95, -0.2), Vec3::new(0.4, ys + 1.22, 0.02), Vec3::new(-0.4, ys + 1.22, 0.02)], c([0.02; 3], mat::GLASS));
    // The outboard: cowling, midsection, the leg down into the water.
    let zt = 0.5 * h.len;
    m.block(Vec3::new(-0.27, h.free - 0.05, zt + 0.08), Vec3::new(0.27, h.free + 0.6, zt + 0.78), 0.05, 0.12, c([0.03; 3], mat::BLACK));
    m.cuboid(Vec3::new(-0.13, -0.15, zt + 0.15), Vec3::new(0.13, h.free - 0.05, zt + 0.5), c([0.03; 3], mat::BLACK));
    if !far {
        m.cuboid(Vec3::new(-0.08, -0.55, zt + 0.18), Vec3::new(0.08, -0.15, zt + 0.55), c([0.03; 3], mat::BLACK));
        m.cuboid(Vec3::new(-0.22, -0.17, zt + 0.12), Vec3::new(0.22, -0.13, zt + 0.62), c([0.03; 3], mat::BLACK));
        // Leaning post with its cushion, the bench aft, a cooler forward of the console.
        m.cuboid(Vec3::new(-0.38, ys, 0.75), Vec3::new(0.38, ys + 0.62, 1.15), c(WHITE, mat::PAINT));
        m.cuboid(Vec3::new(-0.4, ys + 0.62, 0.72), Vec3::new(0.4, ys + 0.75, 1.18), c([1.0; 3], mat::FUNNEL));
        m.cuboid(Vec3::new(-0.4, ys + 0.75, 1.08), Vec3::new(0.4, ys + 1.1, 1.18), c([1.0; 3], mat::FUNNEL));
        let za = h.z(0.93);
        m.cuboid(Vec3::new(-0.85, ys, za - 0.45), Vec3::new(0.85, ys + 0.42, za), c(WHITE, mat::PAINT));
        m.cuboid(Vec3::new(-0.85, ys + 0.42, za - 0.45), Vec3::new(0.85, ys + 0.52, za), c([1.0; 3], mat::FUNNEL));
        m.cuboid(Vec3::new(-0.35, ys, -1.0), Vec3::new(0.35, ys + 0.45, -0.6), c(WHITE, mat::PAINT));
        h.stripe(&mut m, 0.02, 0.98, 0.1, 0.18, c([1.0; 3], mat::FUNNEL));
        // The bow rail.
        let at = |z: f32| {
            let e = h.edge((z / h.len + 0.5).clamp(0.0, 1.0));
            Vec3::new(e.x - 0.06, e.y, z)
        };
        for s in [-1.0f32, 1.0] {
            let pts: Vec<Vec3> = [-2.9f32, -2.5, -2.0, -1.4].iter().map(|&z| at(z)).map(|p| Vec3::new(s * p.x.max(0.04), p.y, p.z)).collect();
            m.rail(&pts, 0.45, 0.025, c(METAL, mat::METAL));
        }
    }
    m.finish()
}

/// A marina's floating pontoon, a metre long and wide (the instance
/// stretches it), its deck 0.45 m out of the water, with cleats near.
fn pontoon(far: bool) -> MeshData {
    let mut m = Mb::default();
    m.cuboid(Vec3::new(-0.5, -0.35, -0.5), Vec3::new(0.5, 0.45, 0.5), c([0.3, 0.28, 0.25], mat::DECK));
    if !far {
        // (Floats under the deck edges, dark.)
        m.cuboid(Vec3::new(-0.52, -0.35, -0.5), Vec3::new(-0.42, 0.25, 0.5), c([0.04, 0.04, 0.04], mat::BLACK));
        m.cuboid(Vec3::new(0.42, -0.35, -0.5), Vec3::new(0.52, 0.25, 0.5), c([0.04, 0.04, 0.04], mat::BLACK));
    }
    m.finish()
}

/// Every model, in the order of `boats::Model`, near then far.
pub fn build() -> Vec<MeshData> {
    let near: [fn(bool) -> MeshData; 11] = [container_ship, tanker, bulker, ropax, small_ferry, sloop, mainsail, jib, cruiser, runabout, pontoon];
    let mut out: Vec<MeshData> = near.iter().map(|f| f(false)).collect();
    out.extend(near.iter().map(|f| f(true)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn models_are_sound_and_the_far_ones_lighter() {
        let all = build();
        assert_eq!(all.len(), super::super::N_MESHES as usize);
        for (k, (v, i)) in all.iter().enumerate() {
            assert!(!v.is_empty() && i.len() % 3 == 0, "model {k}");
            assert!(i.iter().all(|&j| (j as usize) < v.len()), "model {k}: index out of range");
            for t in i.chunks(3) {
                let ms: Vec<f32> = t.iter().map(|&j| v[j as usize].col[3]).collect();
                assert!(ms.iter().all(|m| (m - ms[0]).abs() < 1e-6), "model {k}: a triangle mixes materials");
            }
            assert!(v.iter().all(|x| x.col[3] > 2.45 && x.col[3] < 3.0), "model {k}: not a boat material");
            assert!(v.iter().all(|x| x.pos.iter().all(|c| c.is_finite()) && x.nrm.iter().all(|c| c.is_finite())), "model {k}");
        }
        let n = all.len() / 2;
        for k in 0..n {
            assert!(all[k + n].1.len() <= all[k].1.len(), "far model {k} heavier than near");
        }
    }

    #[test]
    fn hulls_have_their_dimensions() {
        let (v, _) = container_ship(false);
        let lo = v.iter().fold(Vec3::splat(f32::MAX), |a, x| a.min(Vec3::from(x.pos)));
        let hi = v.iter().fold(Vec3::splat(f32::MIN), |a, x| a.max(Vec3::from(x.pos)));
        assert!(((hi.z - lo.z) - 200.0).abs() < 2.0, "length {}", hi.z - lo.z);
        assert!(((hi.x - lo.x) - 32.2).abs() < 1.0, "beam {}", hi.x - lo.x);
        assert!((lo.y + 11.0).abs() < 0.5, "draught {}", lo.y);
        let (v, _) = sloop(false);
        let top = v.iter().map(|x| x.pos[1]).fold(f32::MIN, f32::max);
        assert!((14.5..16.5).contains(&top), "mast top {top}");
    }
}
