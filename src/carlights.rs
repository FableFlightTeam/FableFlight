//! The cars' lights at night, as the air sees them: white headlights and
//! red tail lights moving along the roads in two streams.
//!
//! Near the camera, the cars the traffic simulation drives (cars.rs) carry
//! their own lights: a pair of sprites each end close by, one beyond a few
//! hundred metres where the pair is a single point. Further out, where no
//! cars are simulated, the main roads (motorways, trunk roads, primary and
//! secondary roads) of the scenery tiles get streams of lights instead: as
//! many cars as the road's traffic density and the hour's activity give,
//! spaced along each lane and moving at the road's speed by the clock, with
//! nothing simulated behind them; far off only some of them are drawn,
//! each brighter by as much, so a stream keeps its brightness as it thins.
//! Each light is aimed along the road, so the headlights show from ahead
//! and above, the tail lights from behind and above.

use crate::airfield::Light;
use crate::cars::{self, Car, CAR_LEN};
use crate::graphics::Level;
use crate::roads::RoadNet;
use crate::sources::{RC_SECONDARY, RC_TRUNK};
use glam::{DVec3, Vec3};

/// Head and tail lights (Globals units, as world.rs's cars under the 3D tiles).
pub const HEAD: f32 = 60.0;
pub const TAIL: f32 = 12.0;
const WHITE: [u8; 4] = [255, 236, 200, 0];
const RED: [u8; 4] = [255, 20, 12, 0];

/// What the setting allows: how far out the streams on the main roads are
/// drawn (m, 0: only the simulated cars' lights), and how many sprites the
/// cars' lights may take in all.
pub fn caps(level: Level) -> (f64, usize) {
    match level {
        Level::Off => (0.0, 0),
        Level::Low => (0.0, 1500),
        Level::Medium => (5_000.0, 3000),
        Level::High | Level::Ultra => (7_500.0, 4500),
    }
}

/// Room kept in the lights list for the aircraft and everything else.
const KEEP: usize = 1200;

fn full(out: &[Light], budget: usize) -> bool {
    out.len() + 4 > budget.min(crate::render::MAX_DYN_LIGHTS - KEEP)
}

/// One car end's light(s): a pair `half_w` apart close by, one twice as
/// bright beyond `pair_d`.
#[allow(clippy::too_many_arguments)]
fn lamp(out: &mut Vec<Light>, at: Vec3, right: Vec3, aim: Vec3, half_w: f32, d: f64, inten: f32, col: [u8; 4]) {
    let l = |p: Vec3, i: f32| Light { pos: p.into(), inten: i, dir: aim.into(), spread: -0.4, col, fx: [0, 0, 255, 0] };
    if d > 350.0 {
        out.push(l(at, inten * 2.0));
    } else {
        out.push(l(at - right * half_w, inten));
        out.push(l(at + right * half_w, inten));
    }
}

/// The lights of the simulated cars of one tile (`center` its centre, `up`
/// there), those out under `activity` and within `far` of the camera,
/// fading out over the last quarter.
#[allow(clippy::too_many_arguments)]
pub fn near(net: &RoadNet, cars: &[Car], center: DVec3, up: Vec3, cam: DVec3, activity: f32, far: f64, budget: usize, out: &mut Vec<Light>) {
    let base = (center - cam).as_vec3();
    let fade = (far * 0.25).max(1.0);
    for c in cars {
        if c.rank > activity || net.paths[c.path as usize].hidden {
            continue;
        }
        if full(out, budget) {
            return;
        }
        let (p, dir) = cars::pose(net, c, up);
        let rel = base + p + c.shift;
        let d = rel.as_dvec3().length();
        if d > far {
            continue;
        }
        let k = ((far - d) / fade).clamp(0.0, 1.0) as f32;
        let f = if c.dir == Vec3::ZERO { dir } else { c.dir };
        let f = (f - up * f.dot(up)).normalize_or_zero();
        let r = f.cross(up);
        let len = CAR_LEN[c.model as usize];
        let half_w = if len > 7.0 { 1.0 } else { 0.62 };
        lamp(out, rel + f * (len * 0.5 - 0.1) + up * 0.7, r, (f - up * 0.15).normalize(), half_w, d, HEAD * k, WHITE);
        lamp(out, rel - f * (len * 0.5 - 0.1) + up * 0.85, r, (-f - up * 0.15).normalize(), half_w, d, TAIL * k, RED);
    }
}

fn hash(a: u32, b: u32) -> f32 {
    let mut h = a.wrapping_mul(0x9E37_79B9) ^ b.wrapping_mul(0x85EB_CA6B);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    (h & 0xFFFF) as f32 / 65536.0
}

/// The streams of lights on the main roads of one tile with no simulated
/// cars: `activity` the hour's traffic, `time` the clock (s), `d_tile` how
/// far the tile is (m: far tiles draw only some of their cars, brighter).
#[allow(clippy::too_many_arguments)]
pub fn streams(net: &RoadNet, center: DVec3, up: Vec3, cam: DVec3, activity: f32, time: f64, d_tile: f64, budget: usize, out: &mut Vec<Light>) {
    let base = (center - cam).as_vec3();
    // One car drawn in `every`, each as bright as all of them.
    let every = (d_tile / 1800.0).ceil().max(1.0) as usize;
    let gain = every as f32;
    for (pi, p) in net.paths.iter().enumerate() {
        if p.class > RC_SECONDARY || p.hidden || p.len < 30.0 {
            continue;
        }
        // (The trunk roads and motorways carry more of the night's traffic.)
        let dens = cars::density(p.class) * activity * if p.class <= RC_TRUNK { 1.0 } else { 0.75 };
        if dens <= 0.0 {
            continue;
        }
        let spacing = 1.0 / dens;
        let v = p.speed * 0.95;
        for fwd in [true, false] {
            if !fwd && p.oneway {
                continue;
            }
            for lane in 0..p.lanes {
                let seed = (pi as u32) << 8 | (lane as u32) << 1 | fwd as u32;
                // Slots `step` apart moving along at the road's speed; a
                // slot keeps its car (or its gap) as it moves.
                let step = spacing * every as f32;
                let shift = (time * v as f64 + hash(seed, 1) as f64 * step as f64) / step as f64;
                let (whole, frac) = (shift.floor() as i64, shift.fract() as f32);
                let n = (p.len / step) as usize + 1;
                let off = if p.oneway { (lane as f32 + 0.5 - p.lanes as f32 * 0.5) * p.lane_w } else { (lane as f32 + 0.5) * p.lane_w * if net.left { -1.0 } else { 1.0 } };
                for k in 0..n {
                    // (Gaps in the traffic: not every slot has a car.)
                    let s = (k as f32 + frac) * step;
                    let id = (k as i64 - whole) as u32;
                    if s >= p.len || hash(seed ^ id.wrapping_mul(7919), 2) < 0.25 {
                        continue;
                    }
                    if full(out, budget) {
                        return;
                    }
                    let s = if fwd { s } else { p.len - s };
                    let (pos, d) = p.sample(s);
                    let mut f = (d - up * d.dot(up)).normalize_or_zero();
                    if !fwd {
                        f = -f;
                    }
                    let r = f.cross(up);
                    let at = base + pos + r * off;
                    let dist = at.as_dvec3().length();
                    lamp(out, at + f * 2.2 + up * 0.7, r, (f - up * 0.15).normalize(), 0.62, dist, HEAD * gain, WHITE);
                    lamp(out, at - f * 2.2 + up * 0.85, r, (-f - up * 0.15).normalize(), 0.62, dist, TAIL * gain, RED);
                }
            }
        }
    }
}
