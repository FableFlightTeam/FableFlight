//! The UH-1H's airframe outside: the cabin with its windscreens, chin
//! bubbles and doors, the transmission fairing and engine cowling on its
//! roof, the tail boom and the swept fin, the synchronised elevator, the tail
//! skid and the skid gear. The small parts are `details.rs`, the rotors `rotor.rs`.
//!
//! Coordinates as [D] and [TM]'s figure 2-2 were measured (see `mod.rs`):
//! `d` metres aft of the nose, `h` metres over the ground, `x` out to the
//! right; `at` takes them to the body frame. The side outline, the doors and
//! the windows ahead of the mast are [D]'s as drawn; aft of it [D] is 11 %
//! short, and is stretched to [TM]'s dimensions. The widths are [D]'s front
//! and plan views. The cross-sections between them are estimates from
//! photographs (a near flat-sided cabin with a round belly).
//!
//! The windows and the doors' gaps are also drawn by the shader (plane.wgsl
//! `window_uh1`, `door_uh1`): keep the two in step.
//!
//! Construction: an aluminium semimonocoque: rows of rivets along every frame
//! and stringer, lapped skins, honeycomb panels in the floor and the doors (`seams_uh1`).

use super::{at, bz, by, details};
pub use crate::aircraft::h145::exterior::{sd_poly, sd_rect, sec, sec_pt, Key, Sec};
use crate::aircraft::h145::exterior::{mirrored, sort_tris, stations};
use crate::airframe::{mat, mt, pat, Anim, Builder, Curve, Drive, Input, Mat, Mesh, Role, G_ENGINE, G_FUSE, G_GEAR, G_TAIL, RUBBER, SP, WHITE};
use glam::{Quat, Vec2, Vec3};
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

// ---------------------------------------------------------------- sections

/// The cabin, from the nose to the boom's joint: `d`, half width, top, the
/// height it is widest at, bottom, and the squareness of its upper and lower halves.
pub const POD: [Key; 28] = [
    [0.000, 0.100, 1.160, 1.080, 1.000, 2.0, 2.0],
    [0.020, 0.230, 1.240, 1.080, 0.925, 2.0, 2.0],
    [0.050, 0.350, 1.300, 1.080, 0.865, 2.0, 2.0],
    [0.100, 0.470, 1.365, 1.080, 0.800, 2.0, 2.1],
    [0.200, 0.630, 1.450, 1.085, 0.720, 2.1, 2.2],
    [0.300, 0.740, 1.510, 1.095, 0.665, 2.1, 2.3],
    [0.420, 0.835, 1.565, 1.110, 0.615, 2.2, 2.4],
    [0.530, 0.900, 1.605, 1.130, 0.580, 2.3, 2.5],
    [0.565, 0.917, 1.645, 1.135, 0.570, 2.35, 2.5],
    [0.620, 0.940, 1.710, 1.145, 0.558, 2.5, 2.5],
    [0.800, 0.995, 1.910, 1.170, 0.522, 2.9, 2.6],
    [1.000, 1.040, 2.125, 1.200, 0.492, 3.4, 2.6],
    [1.080, 1.055, 2.205, 1.210, 0.482, 3.6, 2.6],
    [1.140, 1.065, 2.262, 1.220, 0.475, 3.8, 2.6],
    [1.230, 1.080, 2.295, 1.230, 0.466, 4.0, 2.7],
    [1.700, 1.140, 2.308, 1.250, 0.432, 4.6, 2.7],
    [2.100, 1.170, 2.312, 1.250, 0.415, 5.0, 2.7],
    [2.600, 1.187, 2.312, 1.250, 0.405, 5.0, 2.7],
    [3.600, 1.190, 2.310, 1.250, 0.405, 5.0, 2.7],
    [4.200, 1.180, 2.300, 1.250, 0.420, 4.8, 2.7],
    [4.500, 1.150, 2.262, 1.255, 0.450, 4.5, 2.6],
    [4.850, 1.065, 2.190, 1.265, 0.515, 4.0, 2.5],
    [5.200, 0.935, 2.110, 1.280, 0.595, 3.6, 2.4],
    [5.500, 0.800, 2.040, 1.300, 0.670, 3.3, 2.3],
    [5.800, 0.645, 1.975, 1.325, 0.742, 3.0, 2.2],
    [6.050, 0.505, 1.920, 1.345, 0.800, 2.8, 2.2],
    [6.200, 0.420, 1.888, 1.357, 0.832, 2.7, 2.2],
    [6.290, 0.378, 1.870, 1.362, 0.850, 2.6, 2.2],
];
/// Where the tail boom is bolted on (four bolts), and where it runs out inside the fin.
pub const JOINT_D: f32 = 6.290;
pub const BOOM_END_D: f32 = 11.60;
/// The boom, tapering to the fin's root.
pub const BOOM: [Key; 6] = [
    [6.290, 0.378, 1.870, 1.362, 0.850, 2.6, 2.2],
    [7.500, 0.312, 1.918, 1.465, 1.028, 2.5, 2.2],
    [9.000, 0.232, 1.977, 1.595, 1.250, 2.5, 2.2],
    [10.500, 0.152, 2.036, 1.722, 1.472, 2.4, 2.2],
    [11.200, 0.110, 2.040, 1.790, 1.575, 2.3, 2.2],
    [11.600, 0.070, 1.960, 1.800, 1.640, 2.2, 2.2],
];
/// The transmission fairing and the engine cowling on the roof; its bottom is buried in the cabin's top.
pub const COWL: [Key; 14] = [
    [2.480, 0.130, 2.330, 2.290, 2.200, 2.2, 3.0],
    [2.520, 0.230, 2.385, 2.300, 2.180, 2.4, 3.0],
    [2.600, 0.320, 2.450, 2.320, 2.150, 2.6, 3.0],
    [2.760, 0.385, 2.525, 2.350, 2.150, 3.0, 3.0],
    [3.000, 0.420, 2.585, 2.380, 2.150, 3.4, 3.0],
    [3.300, 0.435, 2.622, 2.400, 2.150, 3.8, 3.0],
    [3.700, 0.440, 2.655, 2.410, 2.150, 4.0, 3.0],
    [4.200, 0.445, 2.662, 2.410, 2.130, 4.0, 3.0],
    [4.800, 0.455, 2.662, 2.390, 2.080, 3.8, 3.0],
    [5.250, 0.455, 2.655, 2.360, 1.990, 3.6, 3.0],
    [5.500, 0.445, 2.625, 2.330, 1.930, 3.4, 3.0],
    [5.750, 0.420, 2.590, 2.300, 1.880, 3.2, 3.0],
    [5.900, 0.395, 2.560, 2.280, 1.850, 3.0, 2.8],
    [5.940, 0.380, 2.545, 2.270, 1.850, 3.0, 2.8],
];
pub const COWL_END_D: f32 = 5.94;

/// A body's skin at (d, h) on side `sx`, and its outward normal.
fn on_body(k: &[Key], d: f32, h: f32, sx: f32) -> (Vec3, Vec3) {
    let s = sec(k, d);
    let (mut a, mut b) = (0.0f32, PI);
    for _ in 0..30 {
        let m = (a + b) * 0.5;
        if sec_pt(&s, m).y > h { a = m } else { b = m }
    }
    round_body(k, d, (a + b) * 0.5, sx)
}
/// The point at angle `th` (0 the top) round a body at `d`, and its normal.
fn round_body(k: &[Key], d: f32, th: f32, sx: f32) -> (Vec3, Vec3) {
    let pt = |d: f32, th: f32| {
        let p = sec_pt(&sec(k, d), th);
        at(p.x, d, p.y)
    };
    let p = pt(d, th);
    let e = 2e-3;
    let a = th.clamp(0.02, PI - 0.02);
    let mut n = (pt(d + e, a) - pt(d - e, a)).cross(pt(d, a + e) - pt(d, a - e)).normalize_or_zero();
    if a != th {
        n.x = 0.0;
        n = n.normalize_or_zero();
    }
    (Vec3::new(p.x * sx, p.y, p.z), Vec3::new(n.x * sx, n.y, n.z))
}
pub fn pod_at(d: f32, h: f32, sx: f32) -> (Vec3, Vec3) {
    on_body(&POD, d, h, sx)
}
pub fn pod_th(d: f32, th: f32, sx: f32) -> (Vec3, Vec3) {
    round_body(&POD, d, th, sx)
}
pub fn cowl_at(d: f32, h: f32, sx: f32) -> (Vec3, Vec3) {
    on_body(&COWL, d, h, sx)
}
pub fn cowl_th(d: f32, th: f32, sx: f32) -> (Vec3, Vec3) {
    round_body(&COWL, d, th, sx)
}
pub fn boom_at(d: f32, h: f32, sx: f32) -> (Vec3, Vec3) {
    on_body(&BOOM, d, h, sx)
}
pub fn boom_th(d: f32, th: f32, sx: f32) -> (Vec3, Vec3) {
    round_body(&BOOM, d, th, sx)
}
/// The angle round the cabin's section at `d` where its upper half is `x` out.
pub fn th_at_x(d: f32, x: f32) -> f32 {
    let s = sec(&POD, d);
    (x / s.w).clamp(0.0, 1.0).powf(s.nt * 0.5).asin()
}
/// The cabin's roof height `x` out at `d`.
pub fn roof_h(d: f32, x: f32) -> f32 {
    sec_pt(&sec(&POD, d), th_at_x(d, x)).y
}

// ---------------------------------------------------------------- openings

/// The front edge of the crew doors: upright to 1.43 m up, then leaning back with the windscreen.
pub fn pillar(h: f32) -> f32 {
    0.76 + (h - 1.43).max(0.0) * 0.667
}
/// The windscreens' lower edge at the middle and how it drops going out (per m²), their top edge.
pub const SCREEN_BASE: [f32; 2] = [1.635, 0.24];
pub const SCREEN_TOP: f32 = 1.085;
/// The crew doors' windows: the fixed quarter light in front, and the sliding pane behind it.
pub const DOOR_TRI: [[f32; 2]; 4] = [[0.885, 1.35], [1.215, 1.35], [1.215, 1.93], [0.905, 1.46]];
pub const DOOR_WIN: [f32; 5] = [1.320, 1.350, 1.640, 2.030, 0.025];
/// The hinged panel's and the sliding door's windows, their straight edges and corner radius.
pub const PANEL_WIN: [f32; 5] = [2.125, 1.400, 2.395, 1.930, 0.040];
pub const SLIDE_WIN: [[f32; 5]; 2] = [[2.715, 1.405, 3.265, 1.925, 0.055], [3.565, 1.405, 4.195, 1.925, 0.055]];
/// The tinted windows in the roof over the crew, and the chin bubbles: d0, d1, x0, x1 (or the chin's top).
/// (Inboard edges est. from photographs: the ram air scoops stand between the
/// roof windows, the nose's middle panel is about half a metre wide.)
/// They end above the crew doors' tops.
pub const ROOF_WIN: [f32; 4] = [1.215, 1.640, 0.300, 0.820];
pub const CHIN_WIN: [f32; 4] = [0.040, 0.700, 0.250, 1.060];
/// The chin bubbles' rounded corners.
pub const CHIN_R: f32 = 0.070;

/// Signed distance to the nearest window opening (negative inside), body
/// frame; plane.wgsl `window_uh1` is the same.
pub fn window(p: Vec3) -> f32 {
    let d = p.z + super::CG_D;
    let h = p.y + super::CG_H;
    let ax = p.x.abs();
    let q = Vec2::new(d, h);
    // the windscreens, either side of the centre post
    let mut w = (SCREEN_BASE[0] - SCREEN_BASE[1] * ax * ax - h).max(d - SCREEN_TOP).max(d - (pillar(h) - 0.055)).max(0.045 - ax);
    // the chin bubbles
    let [d0, d1, x0, ht] = CHIN_WIN;
    let q3 = Vec3::new((d0 - d).max(d - d1), x0 - ax, h - ht) + CHIN_R;
    w = w.min(q3.max(Vec3::ZERO).length() + q3.max_element().min(0.0) - CHIN_R);
    // the roof windows
    let [d0, d1, x0, x1] = ROOF_WIN;
    w = w.min((d0 - d).max(d - d1).max(x0 - ax).max(ax - x1).max(2.18 - h));
    if ax > 0.62 {
        let rect = |r: &[f32; 5]| sd_rect(q, Vec2::new(r[0], r[1]), Vec2::new(r[2], r[3])) - r[4];
        w = w.min(sd_poly(q, &DOOR_TRI.map(|p| Vec2::new(p[0], p[1]))) - 0.018);
        w = w.min(rect(&DOOR_WIN)).min(rect(&PANEL_WIN)).min(rect(&SLIDE_WIN[0])).min(rect(&SLIDE_WIN[1]));
    }
    w
}

/// Which door a point of the cabin's skin is on (body frame).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Door {
    None,
    /// the crew's hinged doors, the narrow hinged panels behind them, the big sliding doors
    Crew,
    Panel,
    Slide,
}
/// The crew doors' aft edge, sill and top; the panel's and the sliding door's
/// edges, which meet (no post stands between them). skinuh1.wgsl `door_uh1` draws the same lines.
pub const CREW_DOOR: [f32; 3] = [1.740, 0.85, 2.150];
pub const PANEL_DOOR: [f32; 4] = [1.980, 2.510, 0.83, 2.130];
pub const SLIDE_DOOR: [f32; 4] = [2.510, 4.480, 0.83, 2.130];
pub fn door_at(p: Vec3) -> Door {
    let d = p.z + super::CG_D;
    let h = p.y + super::CG_H;
    if p.x.abs() < 0.62 {
        return Door::None;
    }
    let inside = |r: &[f32; 4]| d > r[0] && d < r[1] && h > r[2] && h < r[3];
    if h > CREW_DOOR[1] && h < CREW_DOOR[2] && d < CREW_DOOR[0] && d > pillar(h) {
        Door::Crew
    } else if inside(&PANEL_DOOR) {
        Door::Panel
    } else if inside(&SLIDE_DOOR) {
        Door::Slide
    } else {
        Door::None
    }
}

/// `m` with its triangles cut along the doors' edges, so that each lies on one
/// side of every edge and `door_at` at its middle sorts it cleanly. (The cuts
/// run right round the cabin: neighbours are cut alike, and no crack opens.)
pub fn cut_at_doors(m: &Mesh) -> Mesh {
    let mut out = m.clone();
    for d in [CREW_DOOR[0], PANEL_DOOR[0], PANEL_DOOR[1], SLIDE_DOOR[1]] {
        out = cut(&out, &|p| p.z - bz(d));
    }
    // (1.43: where the pillar's line bends, see `pillar`)
    for h in [CREW_DOOR[1], CREW_DOOR[2], PANEL_DOOR[2], PANEL_DOOR[3], 1.43] {
        out = cut(&out, &|p| p.y - by(h));
    }
    cut(&out, &|p| p.z + super::CG_D - pillar(p.y + super::CG_H))
}
/// `m` with its triangles cut where `f` is zero.
fn cut(m: &Mesh, f: &dyn Fn(Vec3) -> f32) -> Mesh {
    let mut out = Mesh { v: m.v.clone(), i: Vec::with_capacity(m.i.len()) };
    let s: Vec<f32> = m.v.iter().map(|v| { let s = f(Vec3::from(v.pos)); if s.abs() < 2e-5 { 0.0 } else { s } }).collect();
    let mut made: HashMap<(u32, u32), u32> = HashMap::new();
    for t in m.i.chunks(3) {
        let side = |sign: f32| t.iter().any(|&i| s[i as usize] * sign > 0.0);
        if !(side(1.0) && side(-1.0)) {
            out.i.extend(t);
            continue;
        }
        for sign in [1.0f32, -1.0] {
            let mut poly = Vec::with_capacity(4);
            for k in 0..3 {
                let (a, b) = (t[k], t[(k + 1) % 3]);
                let (sa, sb) = (s[a as usize] * sign, s[b as usize] * sign);
                if sa >= 0.0 {
                    poly.push(a);
                }
                if sa * sb < 0.0 {
                    let (lo, hi) = (a.min(b), a.max(b));
                    poly.push(*made.entry((lo, hi)).or_insert_with(|| {
                        let (p, q) = (m.v[lo as usize], m.v[hi as usize]);
                        let k = s[lo as usize] / (s[lo as usize] - s[hi as usize]);
                        let mut v = p;
                        for i in 0..3 {
                            v.pos[i] += (q.pos[i] - p.pos[i]) * k;
                            v.nrm[i] += (q.nrm[i] - p.nrm[i]) * k;
                        }
                        for i in 0..2 {
                            v.uv[i] += (q.uv[i] - p.uv[i]) * k;
                        }
                        out.v.push(v);
                        out.v.len() as u32 - 1
                    }));
                }
            }
            for k in 2..poly.len() {
                out.i.extend([poly[0], poly[k - 1], poly[k]]);
            }
        }
    }
    out
}

/// The rubber closing a right-hand door's edge from the skin to the lining 30 mm
/// in, `inset` inside the door's outline (negative: the frame's, round the opening).
fn door_seal(m: &mut Mesh, which: Door, inset: f32) {
    let rect = |r: &[f32; 4]| vec![Vec2::new(r[0], r[2]), Vec2::new(r[1], r[2]), Vec2::new(r[1], r[3]), Vec2::new(r[0], r[3])];
    let [aft, sill, top] = CREW_DOOR;
    let o = match which {
        Door::Crew => vec![Vec2::new(pillar(sill), sill), Vec2::new(aft, sill), Vec2::new(aft, top), Vec2::new(pillar(top), top), Vec2::new(pillar(1.43), 1.43)],
        Door::Panel => rect(&PANEL_DOOR),
        Door::Slide => rect(&SLIDE_DOOR),
        Door::None => return,
    };
    for k in 0..o.len() {
        let (a, b) = (o[k], o[(k + 1) % o.len()]);
        // (the opening runs on through from the panel to the sliding door)
        if inset < 0.0 && a.x == PANEL_DOOR[1] && b.x == PANEL_DOOR[1] {
            continue;
        }
        let e = (b - a).normalize();
        let within = Vec2::new(-e.y, e.x) * inset;
        let (a, b) = (a + within + e * inset, b + within - e * inset);
        let n = ((b - a).length() / 0.03).ceil() as usize;
        let rows: Vec<Vec<SP>> = (0..=n)
            .map(|i| {
                let q = a.lerp(b, i as f32 / n as f32);
                let (p, nr) = pod_at(q.x, q.y, 1.0);
                let run = i as f32 * 0.03;
                vec![(p - nr * 0.001, [run, 0.0], 0.0), (at(super::cockpit::wall_x(q.x, q.y, 0.030), q.x, q.y), [run, 0.03], 0.0)]
            })
            .collect();
        m.grid(&RUBBER, &rows, false, false);
    }
}

// ---------------------------------------------------------------- materials

pub const SKIN: Mat = WHITE;
const SKIN_FUSE: Mat = WHITE.pat(pat::FUSE);
pub const SKIN_COWL: Mat = WHITE.pat(pat::COWL);
pub const SKIN_TAIL: Mat = WHITE.pat(pat::TAIL);
const GLASS: Mat = mt(mat::GLASS, 0.0, 0.0, 0.0);
const SOOT: Mat = mt(mat::EXHAUST, 0.030, 0.026, 0.023);
/// The tailpipe: stainless steel browned by the heat.
const PIPE: Mat = mt(mat::STEEL, 0.26, 0.205, 0.16);
const DARK: Mat = mt(mat::BLACK, 0.010, 0.010, 0.011);

// ---------------------------------------------------------------- the cabin

/// The right half of a lofted body as rows of points from the top round to the keel.
fn half_rows(k: &[Key], ds: &[f32], nt: usize) -> Vec<Vec<SP>> {
    ds.iter()
        .map(|&d| {
            let s = sec(k, d);
            let mut arc = 0.0;
            let mut prev = sec_pt(&s, 0.0);
            (0..=nt)
                .map(|i| {
                    let u = i as f32 / nt as f32;
                    let p = sec_pt(&s, (u - 0.08 * (TAU * u).sin() / TAU * 2.0) * PI);
                    arc += (p - prev).length();
                    prev = p;
                    (at(p.x, d, p.y), [bz(d), arc], 0.0)
                })
                .collect()
        })
        .collect()
}

fn cap(m: &mut Mesh, mt_: &Mat, k: &[Key], d: f32, n: f32) {
    let s = sec(k, d);
    let ring: Vec<Vec3> = (0..96)
        .map(|i| {
            let a = i as f32 / 48.0 * PI;
            let (th, sx) = if a > PI { (TAU - a, -1.0) } else { (a, 1.0) };
            let p = sec_pt(&s, th);
            at(p.x * sx, d, p.y)
        })
        .collect();
    m.fan(mt_, at(0.0, d + n * 0.004, s.mid), &ring, Vec3::new(0.0, 0.0, n));
}

fn cabin(b: &mut Builder) {
    let ds = stations(0.0, JOINT_D, &|d| if d < 0.12 { 0.010 } else if d < 1.8 { 0.022 } else { 0.035 });
    let rows = half_rows(&POD, &ds, 92);
    let mut right = Mesh::default();
    right.grid(&SKIN_FUSE, &rows, false, false);
    let which = |c: Vec3| match door_at(c) {
        Door::None => 0,
        Door::Crew => 1,
        Door::Panel => 2,
        Door::Slide => 3,
    };
    let mut parts = sort_tris(&cut_at_doors(&right), 4, which);
    let glass_from = parts.clone();
    details::door_fittings(&mut parts[1], Door::Crew);
    details::door_fittings(&mut parts[2], Door::Panel);
    details::door_fittings(&mut parts[3], Door::Slide);
    let mut skin = parts[0].clone();
    details::door_fittings(&mut skin, Door::None);
    for (k, door) in [Door::Crew, Door::Panel, Door::Slide].into_iter().enumerate() {
        door_seal(&mut parts[k + 1], door, 0.003);
        door_seal(&mut skin, door, -0.001);
    }
    let l = mirrored(&skin);
    skin.append(&l);
    cap(&mut skin, &SKIN_FUSE, &POD, 0.0, -1.0);
    details::one_sided(&mut skin);
    b.fixed("cabin", G_FUSE, skin);

    // ---- the doors (all opened together by the canopy key: Input::Canopy).
    // The crew's, hinged on their upright front edge, swinging out 70°.
    let (pa, pb) = (pod_at(0.765, 0.89, 1.0).0, pod_at(0.765, 1.37, 1.0).0);
    let (l, r) = b.pair(["left crew door", "right crew door"], [G_FUSE, G_FUSE], parts[1].clone(), |_| Anim::hinge(Drive::new(Input::Canopy, 1.22).smooth(0.0, 0.7)), (pa + pb) * 0.5, (pb - pa).normalize(), [None, None]);
    door_glass(b, &glass_from[1], [l, r], ["left crew door glass", "right crew door glass"]);
    // The narrow panels, hinged at the front too, folding forward against the skin.
    let (pa, pb) = (pod_at(1.985, 1.15, 1.0).0, pod_at(1.985, 2.02, 1.0).0);
    let (l, r) = b.pair(["left door panel", "right door panel"], [G_FUSE, G_FUSE], parts[2].clone(), |_| Anim::hinge(Drive::new(Input::Canopy, 1.45).smooth(0.45, 1.0)), (pa + pb) * 0.5 + Vec3::X * 0.012, (pb - pa).normalize(), [None, None]);
    door_glass(b, &glass_from[2], [l, r], ["left door panel glass", "right door panel glass"]);
    // The sliding doors: out of their frames on the rollers, then 1.75 m aft along the rails.
    let (cl, cr) = b.pair(["left door carrier", "right door carrier"], [G_FUSE, G_FUSE], Mesh::default(), |s| Anim::slide(Drive { input: Input::Canopy, curve: Curve::Ramp(0.0, 0.12), gain: 0.050, offset: 0.0 }, Vec3::new(s, 0.0, 0.0)), Vec3::ZERO, Vec3::Y, [None, None]);
    let (sl, sr) = b.pair(["left sliding door", "right sliding door"], [G_FUSE, G_FUSE], parts[3].clone(), |_| Anim::slide(Drive { input: Input::Canopy, curve: Curve::Smooth(0.12, 1.0), gain: 1.75, offset: 0.0 }, Vec3::Z), Vec3::ZERO, Vec3::Y, [Some(cl), Some(cr)]);
    door_glass(b, &glass_from[3], [sl, sr], ["left sliding door glass", "right sliding door glass"]);

    // ---- the fixed glass: the windscreens, the chin bubbles, the roof windows
    let mut g = Mesh::default();
    g.grid(&GLASS, &rows, false, false);
    let mut g = cut_at_doors(&g);
    let keep: Vec<bool> = g.v.iter().map(|v| window(Vec3::from(v.pos)) < 0.025).collect();
    let mid = |t: &[u32]| t.iter().map(|&i| Vec3::from(g.v[i as usize].pos)).sum::<Vec3>() / 3.0;
    g.i = g.i.chunks(3).filter(|t| t.iter().any(|&i| keep[i as usize]) && door_at(mid(t)) == Door::None).flatten().copied().collect();
    let l = g.mirror_x();
    g.append(&l);
    let k = b.fixed("windscreen", G_FUSE, g);
    b.pieces[k].glass = true;
    b.pieces[k].occluder = false;
}

/// A door's windows: the door's own skin again, as glass where it is open, moving with the door.
fn door_glass(b: &mut Builder, right: &Mesh, parent: [usize; 2], names: [&'static str; 2]) {
    let mut g = right.clone();
    for v in &mut g.v {
        v.mat = [mat::GLASS, 0.0, 0.0, 0.0];
        v.col = [0.0, 0.0, 0.0, 1.0];
    }
    let keep: Vec<bool> = g.v.iter().map(|v| window(Vec3::from(v.pos)) < 0.03).collect();
    g.i = g.i.chunks(3).filter(|t| t.iter().any(|&i| keep[i as usize])).flatten().copied().collect();
    let l = g.mirror_x();
    for (side, mesh) in [(0, l), (1, g)] {
        let k = b.add(names[side], G_FUSE, mesh, Anim::Fixed, Vec3::ZERO, Vec3::X, Some(parent[side]));
        b.pieces[k].glass = true;
        b.pieces[k].occluder = false;
    }
}

/// Whether a body-frame point is inside the cabin's skin by `m` or more.
pub fn inside_pod(c: Vec3, m: f32) -> bool {
    let d = c.z + super::CG_D;
    let h = c.y + super::CG_H;
    if !(0.0..=JOINT_D).contains(&d) {
        return false;
    }
    let mut s = sec(&POD, d);
    s.w -= m;
    s.top -= m;
    s.bot += m;
    if h >= s.top || h <= s.bot || s.w <= 0.0 {
        return false;
    }
    let (hh, n) = if h > s.mid { (s.top - s.mid, s.nt) } else { (s.mid - s.bot, s.nb) };
    let v = ((h - s.mid) / hh).abs().min(1.0);
    c.x.abs() < s.w * (1.0 - v.powf(n)).max(0.0).powf(1.0 / n)
}

// ---------------------------------------------------------------- the roof: transmission and engine

fn cowlings(b: &mut Builder) {
    let ds = stations(2.48, COWL_END_D, &|d| if d < 3.0 { 0.02 } else { 0.04 });
    let mut m = Mesh::default();
    m.grid(&SKIN_COWL, &half_rows(&COWL, &ds, 64), false, false);
    let l = mirrored(&m);
    m.append(&l);
    cap(&mut m, &SKIN_COWL, &COWL, 2.48, -1.0);
    cap(&mut m, &SKIN_COWL, &COWL, COWL_END_D, 1.0);
    // (what is buried in the cabin's roof would show inside: lifted onto it, 5 mm out)
    for v in &mut m.v {
        let p = Vec3::from(v.pos);
        if inside_pod(p, -0.005) {
            let y = by(roof_h(p.z + super::CG_D, p.x.abs())) + 0.005;
            if y > p.y {
                v.pos[1] = y;
            }
        }
    }
    tailpipe(&mut m);
    details::cowlings(&mut m);
    b.fixed("engine cowlings", G_ENGINE, m);
}

/// The tailpipe's middle where it leaves the cowling (d, h), its radius, how far it stands out.
pub const PIPE_DH: [f32; 2] = [5.90, 2.315];
pub const PIPE_R: f32 = 0.205;
fn tailpipe(m: &mut Mesh) {
    let dir = Vec3::new(0.0, 0.10, 0.995).normalize();
    let base = at(0.0, PIPE_DH[0] - 0.10, PIPE_DH[1]);
    // the ejector's shroud, the pipe inside it with its rolled lip, the sooty bore, the cone
    m.lathe(&SKIN_COWL, base, dir, &[[PIPE_R + 0.058, 0.08], [PIPE_R + 0.050, 0.18], [PIPE_R + 0.034, 0.20], [PIPE_R + 0.030, 0.12]], 44, true);
    m.lathe(&PIPE, base, dir, &[[PIPE_R, 0.06], [PIPE_R - 0.004, 0.27], [PIPE_R + 0.004, 0.300], [PIPE_R + 0.004, 0.312], [PIPE_R - 0.008, 0.316]], 44, true);
    m.lathe(&SOOT, base, dir, &[[PIPE_R - 0.008, 0.316], [PIPE_R - 0.016, 0.28], [PIPE_R - 0.022, 0.06]], 44, true);
    let up = Vec3::Y;
    m.disc(&DARK, base + dir * 0.07, dir, up, PIPE_R - 0.015, 40);
    m.lathe(&PIPE, base, dir, &[[0.0, 0.205], [0.035, 0.18], [0.080, 0.10], [0.095, 0.07]], 28, true);
    // four struts hold the cone
    for k in 0..4 {
        let a = k as f32 / 4.0 * TAU + 0.4;
        let o = Quat::from_axis_angle(dir, a) * Vec3::X;
        m.tube(&PIPE, &[base + dir * 0.10 + o * 0.08, base + dir * 0.10 + o * (PIPE_R - 0.012)], &|_| 0.009, 6, false);
    }
    // the clamp and its bolt
    m.lathe(&mt(mat::STEEL, 0.40, 0.40, 0.41), base + dir * 0.235, dir, &[[PIPE_R - 0.002, -0.010], [PIPE_R + 0.005, -0.010], [PIPE_R + 0.005, 0.010], [PIPE_R - 0.002, 0.010]], 44, false);
}

// ---------------------------------------------------------------- the boom and the fin

/// The fin's corners (d, h): root leading and trailing edge, tip leading and trailing edge ([TM] figure 2-2).
pub const FIN: [[f32; 2]; 4] = [[10.78, 1.96], [11.62, 1.66], [12.17, 3.27], [12.50, 2.86]];
/// The fin's side at `t` up it (0 root, 1 tip) and `u` back along its chord.
fn fin_pt(t: f32, u: f32, side: f32) -> Vec3 {
    let c = |k: usize| Vec2::new(FIN[k][0], FIN[k][1]);
    let (le, te) = (c(0).lerp(c(2), t), c(1).lerp(c(3), t));
    let q = le.lerp(te, u);
    let chord = (te - le).length();
    let thick = 0.145 + 0.02 * t;
    let y = thick * chord * 5.0 * (0.2969 * u.sqrt() - 0.126 * u - 0.3516 * u * u + 0.2843 * u.powi(3) - 0.1036 * u.powi(4));
    at(side * y, q.x, q.y)
}
/// The fin's surface and its normal, for what is fixed to it.
pub fn fin_at(t: f32, u: f32, sx: f32) -> (Vec3, Vec3) {
    let e = 4e-3;
    let n = (fin_pt(t, u + e, sx) - fin_pt(t, u - e, sx)).cross(fin_pt(t + e, u, sx) - fin_pt(t - e, u, sx)).normalize();
    (fin_pt(t, u, sx), if n.x * sx > 0.0 { n } else { -n })
}

fn boom(b: &mut Builder) {
    let ds = stations(JOINT_D, BOOM_END_D, &|_| 0.07);
    let mut m = Mesh::default();
    m.grid(&SKIN_TAIL, &half_rows(&BOOM, &ds, 56), false, false);
    let l = mirrored(&m);
    m.append(&l);
    cap(&mut m, &SKIN_TAIL, &BOOM, BOOM_END_D, 1.0);
    details::boom(&mut m);
    let k = b.fixed("tail boom", G_TAIL, m);
    b.role(k, Role::TailCone);
    // the fin: each side from the leading edge back, its rounded tip
    let mut f = Mesh::default();
    for sx in [-1.0f32, 1.0] {
        f.patch(&SKIN_TAIL, 28, 22, sx > 0.0, |t, v| {
            let u = v * v;
            (fin_pt(t, u, sx), [bz(0.0) + t * 1.4, u], 0.0)
        });
        f.patch(&SKIN_TAIL, 5, 22, sx > 0.0, |s, v| {
            let u = v * v;
            let a = s * PI * 0.5;
            let (p, c) = (fin_pt(1.0, u, sx), fin_pt(1.0, u, 0.0));
            let up = (fin_pt(1.0, u, 0.0) - fin_pt(0.9, u, 0.0)).normalize();
            (c + (p - c) * a.cos() + up * (a.sin() * (p.x - c.x).abs().min(0.05)), [2.0 + s, u], 0.0)
        });
    }
    details::fin(&mut f);
    let k = b.fixed("fin", G_TAIL, f);
    b.role(k, Role::Stab);
    // the tail skid: a steel tube that keeps the rotor off the ground in a flare
    let mut s = Mesh::default();
    let steel = mt(mat::SATIN, 0.030, 0.030, 0.030);
    s.tube(&steel, &[at(0.0, 11.40, 1.70), at(0.0, 11.66, 1.668), at(0.0, 12.10, 1.585), at(0.0, 12.48, 1.500), at(0.0, 12.60, 1.492)], &|t| 0.021 - 0.005 * t, 12, true);
    s.lathe(&steel, at(0.0, 11.62, 1.675), Vec3::new(0.0, -0.18, 0.98), &[[0.030, -0.04], [0.036, -0.02], [0.034, 0.02], [0.024, 0.05]], 16, true);
    s.dome(&steel, at(0.0, 12.60, 1.492), Vec3::Z, 0.016, 0.02, 12, 0.0);
    let k = b.fixed("tail skid", G_TAIL, s);
    b.role(k, Role::Stab);
}

/// The synchronised elevator: each half outside the boom on a common
/// spar, an inverted aerofoil turned by the cyclic's fore and aft
/// linkage ([TM], [HJ]'s gearing; est. 6° each way here).
/// d of its leading and trailing edges, its height, its half span.
pub const ELEVATOR: [f32; 4] = [9.130, 9.905, 1.600, 1.425];
fn elevator(b: &mut Builder) {
    let [d0, d1, h, half] = ELEVATOR;
    let c = d1 - d0;
    let foil = |u: f32| -> (f32, f32) {
        let t = 0.12 * c * 5.0 * (0.2969 * u.sqrt() - 0.126 * u - 0.3516 * u * u + 0.2843 * u.powi(3) - 0.1036 * u.powi(4));
        let camber = -0.02 * c * 4.0 * u * (1.0 - u);
        (camber + t, camber - t)
    };
    let mut m = Mesh::default();
    for sx in [-1.0f32, 1.0] {
        let pt = |x: f32, v: f32| {
            let (u, upper) = if v < 0.5 { (1.0 - v * 2.0, true) } else { ((v - 0.5) * 2.0, false) };
            let u = u * u;
            let (yu, yl) = foil(u);
            (u, yu, yl, if upper { yu } else { yl }, x)
        };
        m.patch(&SKIN_TAIL, 14, 28, sx < 0.0, |s, v| {
            let (u, _, _, y, x) = pt(sx * (0.245 + (half - 0.02 - 0.245) * s), v);
            (at(x, d0 + c * u, h + y), [x, if v < 0.5 { u * c } else { -u * c }], 0.0)
        });
        // the tip and the root ribs
        for (x0, x1, flip) in [(half - 0.02, half, sx < 0.0), (0.245, 0.237, sx > 0.0)] {
            m.patch(&SKIN_TAIL, 4, 28, flip, |s, v| {
                let a = s * PI * 0.5;
                let (u, yu, yl, y, _) = pt(0.0, v);
                let mid = 0.5 * (yu + yl);
                (at(sx * (x0 + (x1 - x0) * a.sin()), d0 + c * u, h + mid + (y - mid) * a.cos()), [x0, u], 0.0)
            });
        }
        details::elevator(&mut m, sx, &|x, u, upper| { let (yu, yl) = foil(u); at(x, d0 + c * u, h + if upper { yu } else { yl }) });
    }
    // the spar through the boom
    m.tube(&mt(mat::STEEL, 0.35, 0.35, 0.36), &[at(-0.26, d0 + 0.27 * c, h), at(0.26, d0 + 0.27 * c, h)], &|_| 0.030, 14, false);
    let k = b.add("elevator", G_TAIL, m, Anim::hinge(Drive::new(Input::Rotor(1), 0.105)), at(0.0, d0 + 0.27 * c, h), Vec3::X, None);
    b.role(k, Role::Stab);
}

// ---------------------------------------------------------------- skids

/// The skid gear ([TM]: 2.606 m over the skids; [D] for the side view): two
/// aluminium tubes turned up gently at the front, on two arched cross tubes.
pub const SKID_X: f32 = 1.258;
pub const SKID_R: f32 = 0.045;
pub const SKID_D: [f32; 2] = [1.80, 4.56];
pub const CROSS_D: [f32; 2] = [2.03, 4.30];
pub const TOE_R: f32 = 1.07;
pub const TOE_SWEEP: f32 = 0.71;
/// Where each cross tube comes out from under the cabin.
pub const ROOT_X: f32 = 0.62;
pub const ROOT_H: f32 = 0.370;
/// The cross tube's height at `x` across: flat under the belly, then arching down to the skid.
pub fn cross_h(x: f32) -> f32 {
    let ax = ((x.abs() - 0.45) / (SKID_X - 0.45)).clamp(0.0, 1.0);
    0.085 + (0.372 - 0.085) * (1.0 - ax.powf(2.2))
}
fn cross_tube(m: &mut Mesh, d: f32, x0: f32, x1: f32) {
    let pts: Vec<Vec3> = (0..=16).map(|k| { let x = x0 + (x1 - x0) * k as f32 / 16.0; at(x, d, cross_h(x)) }).collect();
    m.tube(&details::SKID_PAINT, &pts, &|_| 0.036, 16, true);
}

/// The skid gear, in the pieces the rotorcraft model moves (as the H145's:
/// see `h145/exterior.rs` `skids`).
fn skids(b: &mut Builder) {
    let lever = SKID_X - ROOT_X;
    let span = CROSS_D[1] - CROSS_D[0];
    let mid = 0.5 * (CROSS_D[0] + CROSS_D[1]);
    let mut fixed = Mesh::default();
    for d in CROSS_D {
        cross_tube(&mut fixed, d, -ROOT_X - 0.04, ROOT_X + 0.04);
    }
    details::cross_mounts(&mut fixed);
    b.fixed("cross tubes", G_GEAR, fixed);
    for (side, sx) in [(0u8, -1.0f32), (1, 1.0)] {
        let x = sx * SKID_X;
        let axis = Vec3::Z * sx;
        let [front, rear] = [Input::Rotor(11 + side), Input::Rotor(13 + side)];
        let mount = b.add(["left skid mount", "right skid mount"][side as usize], G_GEAR, Mesh::default(), Anim::hinge2(Drive::new(front, 0.5 / lever), Drive::new(rear, 0.5 / lever)), at(sx * ROOT_X, mid, ROOT_H), axis, None);
        b.role(mount, Role::Gear(side));
        let mut m = Mesh::default();
        let mut pts = Vec::new();
        for k in (0..=10).rev() {
            let a = k as f32 / 10.0 * TOE_SWEEP;
            pts.push(at(x, SKID_D[0] - a.sin() * TOE_R, SKID_R + (1.0 - a.cos()) * TOE_R));
        }
        pts.extend((1..=6).map(|k| at(x, SKID_D[0] + (SKID_D[1] - SKID_D[0]) * k as f32 / 6.0, SKID_R)));
        // the tail of the skid, turned up a little
        pts.push(at(x, SKID_D[1] + 0.12, SKID_R + 0.018));
        pts.push(at(x, SKID_D[1] + 0.24, SKID_R + 0.055));
        m.tube(&details::SKID_PAINT, &pts, &|_| SKID_R, 16, true);
        details::skid(&mut m, sx);
        let tube = b.add(["left skid", "right skid"][side as usize], G_GEAR, m, Anim::hinge2(Drive::new(rear, 1.0 / span), Drive::new(front, -1.0 / span)), at(x, mid, SKID_R), Vec3::NEG_X, Some(mount));
        b.role(tube, Role::Gear(side));
        for (i, d) in CROSS_D.into_iter().enumerate() {
            let mut c = Mesh::default();
            let (x0, x1) = if sx < 0.0 { (-SKID_X, -ROOT_X + 0.04) } else { (ROOT_X - 0.04, SKID_X) };
            cross_tube(&mut c, d, x0, x1);
            let names = [["left front cross tube", "left aft cross tube"], ["right front cross tube", "right aft cross tube"]];
            let k = b.add(names[side as usize][i], G_GEAR, c, Anim::hinge(Drive::new([front, rear][i], 1.0 / lever)), at(sx * ROOT_X, d, ROOT_H), axis, None);
            b.role(k, Role::Gear(side));
        }
    }
}

/// Everything outside but the rotors.
pub fn build(b: &mut Builder) {
    cabin(b);
    cowlings(b);
    boom(b);
    elevator(b);
    skids(b);
    details::fittings(b);
}
