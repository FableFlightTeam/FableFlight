//! The H145 D-3's small parts: latches, vents, grips, screws, antennas and
//! fairings on the shapes `exterior.rs` lofts (its coordinates: `d` metres
//! aft of the nose, `h` over the ground).
//!
//! Read from photographs of D-3s on Wikimedia Commons, all five-bladed:
//! - [P1] "Airbus Helicopters H145 D3.jpg" (LX-HSL in flight from its left),
//!   the source of nearly every station here: measured along the fuselage,
//!   scaled between the sliding door's edges and the boom's splice (about
//!   +-4 cm);
//! - [P2] "German Air Ambulance Christoph 11 D-HDST.jpg" and "Christoph 11
//!   D-HDST (German Air Ambulance).jpg" (from its right and behind);
//! - [P3] "Luxembourg Air Rescue (Airbus H145 D3) LX-HSL.jpg" (right side).
//! - [P4] "Airbus Helicopters H145 D3 (55027593755).jpg" (LX-HSL in flight
//!   from its left, sharper than [P1]): the glazing, the doors, the nose;
//! - [P5] "Christoph 80 Airbus Helicopter H145 2021-04-16.jpg" (a D-2, whose
//!   airframe is the same: the nose cap, the windows, the wipers, the steps,
//!   the skids; its four-bladed rotor is NOT followed);
//! - [P6] "2024-05-18 Christoph 80 in Weiden Seitenansicht Vorne.jpeg" (the
//!   skids' legs, a D-2 too);
//! - [P7] "Airbus ACH145 (MBB BK117 D-3).jpg" (from below: the blades' tips,
//!   the cuffs' width), "Airbus Helicopters H145 D3 Polizeihubschrauber
//!   Sachsen.jpg" (the black belt and nose, the tips).
//! All at https://commons.wikimedia.org/wiki/File:<name>.
//! Sizes under about 5 cm, and how far things stand proud, are estimates.
//!
//! The cabin is a riveted metal frame and skin there (rows of flush rivets
//! show round the windows), the cowlings, the boom's cover and the tail
//! composite, held by quarter-turns and screws.

use super::exterior::{self as ext, deck_at, deck_th, pod_at, pod_th, shroud_at, DECK};
use super::{at, by, bz};
use crate::airframe::{lamp, mat, mt, pat, Mat, Mesh, BLACK, RUBBER, SCREW_BLACK, SCREW_PAINT, SCREW_STEEL, SP, WHITE};
use glam::{Mat3, Quat, Vec2, Vec3};
use std::f32::consts::TAU;

const STEEL: Mat = mt(mat::STEEL, 0.55, 0.55, 0.57);
const DARK: Mat = mt(mat::BLACK, 0.012, 0.012, 0.013);
const GRIP: Mat = mt(mat::SATIN, 0.022, 0.022, 0.024);
/// The skids' wear shoes: bare steel, scraped bright.
const WEAR: Mat = mt(mat::STEEL, 0.42, 0.42, 0.43);
/// Bare machined aluminium (fittings).
const ALU_FIT: Mat = mt(mat::STEEL, 0.62, 0.63, 0.65);
const ANTENNA: Mat = mt(mat::SATIN, 0.72, 0.72, 0.70);
const COWL: Mat = WHITE.pat(pat::COWL);
const TAIL: Mat = WHITE.pat(pat::TAIL);

/// A frame on a surface: local Y out along `n`, local Z as near aft as it goes.
pub(super) fn seat(n: Vec3) -> Quat {
    let n = n.normalize();
    let z = (Vec3::Z - n * n.z).normalize();
    Quat::from_mat3(&Mat3::from_cols(n.cross(z), n, z))
}

/// Where the cowling's side meets the cabin roof at `d`: the height there.
fn cowl_foot(d: f32) -> f32 {
    let s = ext::sec(&DECK, d);
    let mut h = s.top - 0.15;
    while h > s.bot + 0.05 && !ext::inside_pod(deck_at(d, h, 1.0).0, 0.0) {
        h -= 0.01;
    }
    h
}

/// A U-shaped hand grip or step `len` long along the fuselage.
fn grip(m: &mut Mesh, p: Vec3, n: Vec3, len: f32, high: f32) {
    let q = seat(n);
    let a = q * Vec3::Z * (len * 0.5);
    m.tube(&GRIP, &[p - a, p - a * 0.96 + n * high * 0.8, p - a * 0.80 + n * high, p + a * 0.80 + n * high, p + a * 0.96 + n * high * 0.8, p + a], &|_| 0.0085, 8, true);
    for s in [-1.0f32, 1.0] {
        m.rbox(&GRIP, p + a * s + n * 0.003, Vec3::new(0.016, 0.004, 0.022), 0.003, q);
        m.screw(&SCREW_STEEL, p + a * s * 1.12 + n * 0.007, n, 0.004, s);
    }
}

/// The engine deck's fittings, both sides.
pub fn cowlings(m: &mut Mesh) {
    for sx in [-1.0f32, 1.0] {
        intake(m, sx);
        // the gearbox bay's vent, its slats upright ([P1], 3.75 to 3.94 m)
        slats(m, sx, [3.75, 3.94, 2.60, 2.82]);
        // the latches along the cowling's foot: four let into dark pans, one of bare steel
        for (d, bare) in [(3.37f32, false), (3.53, true), (3.85, false), (4.09 + 0.05, false), (4.77, false)] {
            let (p, n) = deck_at(d, cowl_foot(d) + 0.085, sx);
            let q = seat(n);
            let up = q * Vec3::X * sx;
            m.rbox(if bare { &STEEL } else { &DARK }, p + n * 0.0005, Vec3::new(0.058, 0.0035, 0.026), 0.003, q);
            m.rbox(if bare { &STEEL } else { &GRIP }, p + n * 0.006 - up * 0.006, Vec3::new(0.036, 0.005, 0.011), 0.004, q);
            m.lathe(&STEEL, p + n * 0.006 + up * 0.040, n, &[[0.008, 0.0], [0.008, 0.005], [0.0, 0.006]], 10, false);
            for s in [-1.0f32, 1.0] {
                m.screw(&SCREW_STEEL, p + up * 0.050 * s + q * Vec3::Z * 0.018 + n * 0.004, n, 0.0035, d + s);
            }
        }
        // two vents facing aft, high on the engine cowling
        for (d, th) in [(4.21f32, 0.62f32), (4.68, 0.80)] {
            vent(m, d, th, sx);
        }
        // the tabs that pin the aft cowling: up its front joint, and along its foot over the clamshells
        for k in 0..5 {
            let f = cowl_foot(4.99);
            let h = f + 0.05 + k as f32 * 0.125;
            tab(m, deck_at(5.015, h, sx), true);
        }
        for d in [5.16f32, 5.36, 5.56, 5.76, 5.94, 6.08] {
            tab(m, deck_at(d, cowl_foot(d) + 0.035, sx), false);
        }
        // the aft cowling's access panel under the exhaust (its outline is the shader's)
        for (d, h) in [(5.48f32, 2.15f32), (5.48, 2.33), (5.77, 2.15), (5.77, 2.31)] {
            let (p, n) = deck_at(d, h, sx);
            m.screw(&SCREW_STEEL, p + n * 0.0005, n, 0.0055, d * 7.0 + h);
        }
        // grips: on the engine cowling's shoulder, and on the cabin roof beside the deck
        let (p, n) = deck_th(4.48, 0.42, sx);
        grip(m, p, n, 0.15, 0.040);
        for d in [2.87f32, 4.02] {
            let (p, n) = pod_th(d, 0.86, sx);
            grip(m, p, n, 0.20, 0.038);
        }
        // the fasteners of the fairing ahead of the gearbox
        for (d, th) in [(1.80f32, 0.9f32), (2.10, 0.95), (2.40, 1.0), (2.75, 0.5), (2.75, 0.9), (2.75, 1.15)] {
            let (p, n) = deck_th(d, th, sx);
            m.lathe(&STEEL, p, n, &[[0.011, 0.0], [0.011, 0.0012], [0.008, 0.0018], [0.0, 0.0018]], 12, false);
        }
        // the white VHF blade on the roof's shoulder behind the windscreen
        let (p, n) = pod_th(1.80, 0.62, sx);
        blade(m, &ANTENNA, p, n, 0.095, 0.11);
    }
    // navigation receivers' pucks along the top of the forward fairing
    for d in [2.02f32, 2.40] {
        let p = deck_th(d, 0.0, 1.0).0;
        m.lathe(&ANTENNA, p, Vec3::Y, &[[0.055, -0.004], [0.052, 0.012], [0.036, 0.020], [0.0, 0.022]], 20, true);
    }
}

/// The air intake: the gearbox cowling's front edge stands out of the
/// fairing ahead of it, a tall mouth each side facing forward ([P2], [P3]).
fn intake(m: &mut Mesh, sx: f32) {
    let (d0, d1, ht, hb) = (3.00f32, 3.50f32, 2.86f32, 2.43f32);
    let (nu, nv) = (14usize, 16usize);
    let out = |u: f32, v: f32| 0.115 * (1.0 - u * u * (3.0 - 2.0 * u)) * (std::f32::consts::PI * v).sin().max(0.0).powf(0.45);
    let pt = |u: f32, v: f32, k: f32| -> Vec3 {
        let (p, n) = deck_at(d0 + (d1 - d0) * u, ht + (hb - ht) * v, sx);
        p + n * (out(u, v) * k + 0.001)
    };
    let hood: Vec<Vec<SP>> = (0..=nu).map(|i| (0..=nv).map(|j| { let (u, v) = (i as f32 / nu as f32, j as f32 / nv as f32); let p = pt(u, v, 1.0); (p, [p.z, p.y], 0.0) }).collect()).collect();
    m.grid(&COWL, &hood, false, sx < 0.0);
    // the mouth, dark, set back a little behind the lip, with its debris screen's bars
    let mouth: Vec<Vec<SP>> = (0..=1).map(|i| (0..=nv).map(|j| { let v = j as f32 / nv as f32; let p = pt(0.03, v, i as f32 * 0.96); (p, [v, i as f32], 0.0) }).collect()).collect();
    m.grid(&DARK, &mouth, false, sx < 0.0);
    m.grid(&DARK, &mouth, false, sx > 0.0);
    for k in 1..8 {
        let v = k as f32 / 8.0;
        m.tube(&GRIP, &[pt(0.015, v, 0.02), pt(0.015, v, 0.95)], &|_| 0.003, 6, false);
    }
    let lip: Vec<Vec3> = (0..=nv).map(|j| pt(0.0, j as f32 / nv as f32, 1.0)).collect();
    m.tube(&COWL, &lip, &|_| 0.008, 8, true);
}

/// A vent of upright slats let into the cowling, d0..d1 by h0..h1.
fn slats(m: &mut Mesh, sx: f32, [d0, d1, h0, h1]: [f32; 4]) {
    m.patch(&DARK, 6, 8, sx > 0.0, |u, v| {
        let (p, n) = deck_at(d0 + (d1 - d0) * u, h0 + (h1 - h0) * v, sx);
        (p + n * 0.0015, [u, v], 0.0)
    });
    for k in 0..10 {
        let d = d0 + (d1 - d0) * (k as f32 + 0.5) / 10.0;
        let pts: Vec<Vec3> = (0..=6).map(|i| { let (p, n) = deck_at(d, h0 + (h1 - h0) * i as f32 / 6.0, sx); p + n * 0.003 }).collect();
        m.tube(&COWL, &pts, &|_| 0.0055, 6, true);
    }
    let c = [(d0, h0), (d1, h0), (d1, h1), (d0, h1)];
    for (k, (d, h)) in c.iter().enumerate() {
        let (p, n) = deck_at(d + if k == 0 || k == 3 { -0.014 } else { 0.014 }, *h, sx);
        m.screw(&SCREW_PAINT, p + n * 0.0005, n, 0.0045, k as f32);
    }
}

/// A small teardrop vent on the cowling, its mouth facing aft.
fn vent(m: &mut Mesh, d: f32, th: f32, sx: f32) {
    let (p, n) = deck_th(d, th, sx);
    let q = seat(n);
    let pt = |u: f32, v: f32, k: f32| {
        let a = (v - 0.5) * std::f32::consts::PI;
        let w = 0.052 * (u * (2.0 - u)).sqrt();
        p + q * Vec3::new(a.sin() * w * k, a.cos() * 0.040 * u.powf(0.7) * k - 0.002, (u - 0.6) * 0.17)
    };
    let rows: Vec<Vec<SP>> = (0..=10).map(|i| (0..=14).map(|j| { let x = pt(i as f32 / 10.0, j as f32 / 14.0, 1.0); (x, [x.z, x.y], 0.0) }).collect()).collect();
    m.grid(&COWL, &rows, false, true);
    let ring: Vec<Vec3> = (0..=14).map(|j| pt(0.97, j as f32 / 14.0, 0.93)).collect();
    m.fan(&DARK, p + q * Vec3::new(0.0, 0.004, 0.37 * 0.17), &ring, q * Vec3::Z);
}

/// A steel tab with its screw, holding a cowling's edge.
fn tab(m: &mut Mesh, (p, n): (Vec3, Vec3), upright: bool) {
    let h = if upright { Vec3::new(0.017, 0.0022, 0.010) } else { Vec3::new(0.010, 0.0022, 0.019) };
    m.rbox(&STEEL, p + n * 0.0015, h, 0.0018, seat(n));
    m.screw(&SCREW_STEEL, p + n * 0.0037, n, 0.0050, p.z * 9.0);
}

/// A swept blade antenna standing on a surface.
fn blade(m: &mut Mesh, mt_: &Mat, p: Vec3, n: Vec3, chord: f32, high: f32) {
    let q = seat(n);
    let (ay, az) = (q * Vec3::Y, q * Vec3::Z);
    let o = [Vec2::new(-0.5 * chord, -0.004), Vec2::new(0.5 * chord, -0.004), Vec2::new(0.42 * chord, high), Vec2::new(-0.02 * chord, high)];
    m.slab(mt_, &o, &[], p + q * Vec3::X * 0.005, az, ay, 0.010);
    m.rbox(mt_, p + ay * 0.002, Vec3::new(0.020, 0.004, 0.62 * chord), 0.004, q);
    for s in [-1.0f32, 1.0] {
        m.screw(&SCREW_STEEL, p + ay * 0.006 + az * (0.55 * chord * s), n, 0.0035, s);
    }
}

/// Along the boom: the drive shaft's cover down its top with its screws,
/// the plates under it, the antennas. It breaks off with the boom.
pub fn boom(m: &mut Mesh) {
    // The cover: the boom's own section again, a centimetre proud, a third of the way round.
    let half = 0.92f32;
    let rows: Vec<Vec<SP>> = (0..=40)
        .map(|i| {
            let d = 6.27 + (9.34 - 6.27) * i as f32 / 40.0;
            let end = ((i.min(40 - i)) as f32 / 1.0).min(1.0);
            (0..=24)
                .map(|j| {
                    let t = j as f32 / 24.0 * 2.0 - 1.0;
                    let (p, n) = deck_th(d, (t * half).abs(), if t < 0.0 { -1.0 } else { 1.0 });
                    let proud = 0.010 * ((1.0 - t.abs()) / 0.06).min(1.0) * end - 0.0005;
                    (p + n * proud, [bz(d), t * half * 0.19], 0.0)
                })
                .collect()
        })
        .collect();
    m.grid(&TAIL, &rows, false, false);
    for sx in [-1.0f32, 1.0] {
        for k in 0..16 {
            let d = 6.36 + k as f32 * 0.195;
            let (p, n) = deck_th(d, half - 0.11, sx);
            m.lathe(&STEEL, p + n * 0.0095, n, &[[0.0085, 0.0], [0.0085, 0.0010], [0.006, 0.0018], [0.0, 0.0018]], 10, false);
        }
        // the cover's hinge straps at its three joints
        for d in [7.22f32, 8.20] {
            let (p, n) = deck_th(d, half + 0.04, sx);
            m.rbox(&TAIL, p + n * 0.004, Vec3::new(0.022, 0.005, 0.030), 0.003, seat(n));
        }
        // the plates low on its side, each with its four screws
        for d in [6.60f32, 7.26] {
            let (p, n) = deck_th(d, 2.45, sx);
            let q = seat(n);
            m.rbox(&ANTENNA, p + n * 0.0006, Vec3::new(0.018, 0.0012, 0.045), 0.001, q);
            for (a, b) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                m.screw(&SCREW_STEEL, p + q * Vec3::new(a * 0.026, 0.0004, b * 0.055), n, 0.0035, a + b + d);
            }
        }
        // the rod antenna between its two round mounts (about 0.6 m aft of here
        // on [P1]'s aircraft: moved clear of the schemes' titles)
        let end = |d: f32| deck_at(d, 2.15, sx);
        let ((a, na), (b, nb)) = (end(6.50), end(6.84));
        for (p, n) in [(a, na), (b, nb)] {
            m.lathe(&STEEL, p, n, &[[0.030, 0.0], [0.030, 0.006], [0.014, 0.012], [0.012, 0.034], [0.0, 0.036]], 18, false);
        }
        m.tube(&STEEL, &[a + na * 0.028, a.lerp(b, 0.12) + na * 0.044 + Vec3::Y * 0.02, a.lerp(b, 0.88) + nb * 0.044 + Vec3::Y * 0.02, b + nb * 0.028], &|_| 0.006, 8, true);
    }
    // the whips: one raked back on top, a long one hanging below, a short white mast behind it
    let whip = |m: &mut Mesh, mt_: &Mat, a: Vec3, b: Vec3, r: f32| {
        let n = (b - a).normalize();
        m.lathe(&GRIP, a - n * 0.004, n, &[[0.022, 0.0], [0.020, 0.010], [0.010, 0.030], [r, 0.070]], 12, true);
        m.tube(mt_, &[a, b], &|t| r * (1.0 - 0.6 * t), 6, true);
    };
    let top = |d: f32| deck_th(d, 0.0, 1.0).0 + Vec3::Y * 0.009;
    let low = |d: f32| deck_th(d, std::f32::consts::PI, 1.0).0;
    whip(m, &BLACK, top(7.36), top(7.36) + Vec3::new(0.0, 0.46, 0.19), 0.004);
    whip(m, &BLACK, low(7.82), low(7.82) + Vec3::new(0.0, -0.80, 0.03), 0.005);
    whip(m, &ANTENNA, low(8.64), low(8.64) + Vec3::new(0.0, -0.13, 0.01), 0.006);
    // the VHF blade on the cover
    blade(m, &BLACK, top(6.95), Vec3::Y, 0.16, 0.20);
}

/// On the shroud and the fin: the fin cap's and the ventral fin's screws,
/// the cooling slots, the static wicks, and the lights: the beacon on top
/// and the white light at the back, which go with the tail.
pub fn fin(m: &mut Mesh) {
    for sx in [-1.0f32, 1.0] {
        // the fin's cap, held by a row of screws under its edge
        for k in 0..10 {
            let d = 10.52 + k as f32 * 0.112;
            let (p, n) = shroud_at(d, 3.775, sx);
            m.screw(&SCREW_STEEL, p + n * 0.0004, n, 0.0060, d * 5.0);
        }
        // the joint of the shroud with the ventral fin: screws along the rim
        for k in 0..13 {
            let a = -2.06 + k as f32 * 0.094;
            let r = ext::outline_r(a) - 0.055;
            let (p, n) = shroud_at(ext::FAN_DH[0] + a.cos() * r, ext::FAN_DH[1] + a.sin() * r, sx);
            m.screw(&SCREW_STEEL, p + n * 0.0004, n, 0.0060, a * 11.0);
        }
        // the gearbox bay's two outlet slots in the rim, low at the back
        for a in [-0.60f32, -0.80] {
            let at_ = |u: f32, v: f32| {
                let t = a + (u - 0.5) * 0.15;
                let r = ext::outline_r(t) - 0.030 - v * 0.050;
                shroud_at(ext::FAN_DH[0] + t.cos() * r, ext::FAN_DH[1] + t.sin() * r, sx)
            };
            for flip in [false, true] {
                m.patch(&DARK, 8, 4, flip, |u, v| { let (p, n) = at_(u, v); (p + n * 0.002, [u, v], 0.0) });
            }
            for v in [0.0f32, 0.5, 1.0] {
                let pts: Vec<Vec3> = (0..=8).map(|i| { let (p, n) = at_(i as f32 / 8.0, v); p + n * 0.003 }).collect();
                m.tube(&TAIL, &pts, &|_| 0.004, 6, true);
            }
        }
    }
    // the static wicks: at the fin cap's aft corner and the ventral fin's
    for (a, b) in [((11.60f32, 3.83f32), (11.86f32, 3.82f32)), ((11.10, 1.28), (11.36, 1.30))] {
        m.tube(&BLACK, &[at(0.0, a.0, a.1), at(0.0, b.0, b.1)], &|t| 0.0035 - 0.002 * t, 6, true);
    }
    // the beacon on its base, and two GPS/radio domes beside it on the cap
    m.lathe(&ANTENNA, at(0.0, 10.95, 3.862), Vec3::Y, &[[0.046, 0.0], [0.046, 0.012], [0.038, 0.016], [0.0, 0.016]], 20, false);
    m.dome(&mt(mat::LAMP, 0.9, 0.08, 0.05).x(lamp::BEACON), at(0.0, 10.95, 3.878), Vec3::Y, 0.035, 0.06, 16, 0.0);
    for d in [10.70f32, 11.26] {
        m.lathe(&ANTENNA, at(0.0, d, 3.866), Vec3::Y, &[[0.034, -0.004], [0.032, 0.008], [0.020, 0.014], [0.0, 0.015]], 16, true);
    }
    // the white light in its housing
    m.lathe(&ANTENNA, at(0.0, 11.640, 2.02), Vec3::Z, &[[0.030, -0.02], [0.028, 0.012], [0.019, 0.020], [0.0, 0.020]], 16, true);
    m.dome(&mt(mat::LAMP, 0.9, 0.9, 0.85).x(lamp::TAIL), at(0.0, 11.660, 2.02), Vec3::Z, 0.018, 0.024, 12, 0.0);
}

/// The stabiliser's root boot and what is at its tips: the caps' screws, the
/// navigation light and the strobe in one housing, the static wicks.
/// `skin(x, u, upper)` is the stabiliser's surface.
pub fn stabiliser(m: &mut Mesh, sx: f32, half: f32, skin: &dyn Fn(f32, f32, bool) -> Vec3) {
    // the rubber boot where it enters the boom
    m.patch(&RUBBER, 2, 28, sx < 0.0, |s, v| {
        let (u, upper) = if v < 0.5 { (1.0 - v * 2.0, true) } else { ((v - 0.5) * 2.0, false) };
        let p = skin(sx * (0.165 + 0.035 * s), u * u, upper);
        let c = skin(sx * 0.18, 0.35, true);
        (p + (p - c).normalize_or_zero() * (0.007 * (1.0 - s * s)) + Vec3::Y * if upper { 0.002 } else { -0.002 }, [s, v], 0.0)
    });
    for upper in [true, false] {
        let n = if upper { Vec3::Y } else { Vec3::NEG_Y };
        for (row, list) in [(half - 0.030, &[0.08f32, 0.22, 0.38, 0.55, 0.72, 0.88][..]), (0.235, &[0.10, 0.30, 0.50, 0.70, 0.90][..])] {
            for &u in list {
                m.screw(&SCREW_STEEL, skin(sx * row, u, upper) + n * 0.0004, n, 0.0050, u * 23.0 + row);
            }
        }
    }
    let tip = skin(sx * half, 0.22, true).lerp(skin(sx * half, 0.22, false), 0.5) + Vec3::X * sx * 0.026;
    m.rbox(&GRIP, tip, Vec3::new(0.014, 0.014, 0.060), 0.012, Quat::IDENTITY);
    let (id, c) = if sx < 0.0 { (lamp::NAV_RED, [0.9, 0.1, 0.1]) } else { (lamp::NAV_GREEN, [0.1, 0.9, 0.1]) };
    m.dome(&mt(mat::LAMP, c[0], c[1], c[2]).x(id), tip + Vec3::new(sx * 0.012, 0.0, -0.024), Vec3::X * sx, 0.016, 0.024, 12, 0.0);
    m.dome(&mt(mat::LAMP, 0.9, 0.9, 0.9).x(lamp::STROBE), tip + Vec3::new(sx * 0.012, 0.0, 0.024), Vec3::X * sx, 0.016, 0.020, 12, 0.0);
    for x in [half - 0.05, half - 0.40] {
        let a = skin(sx * x, 0.99, true);
        m.tube(&BLACK, &[a, a + Vec3::new(0.0, 0.0, 0.13)], &|t| 0.003 - 0.0015 * t, 6, true);
    }
}

/// On the cabin's fixed skin, right side (the left is its mirror): the
/// panels' catches, the round receptacle, the windscreen frame's screws.
pub fn cabin(m: &mut Mesh) {
    for (d, h) in [(3.15f32, 1.235f32), (3.385, 1.235), (3.385, 1.09), (4.22, 1.185), (4.44, 1.185)] {
        let (p, n) = pod_at(d, h, 1.0);
        m.lathe(&STEEL, p, n, &[[0.0095, 0.0], [0.0095, 0.0010], [0.0, 0.0012]], 12, false);
        m.rbox(&DARK, p + n * 0.0013, Vec3::new(0.0012, 0.0004, 0.006), 0.0002, seat(n));
    }
    let (p, n) = pod_at(4.46, 1.345, 1.0);
    m.lathe(&STEEL, p, n, &[[0.034, 0.0], [0.034, 0.004], [0.024, 0.006], [0.022, 0.002], [0.0, 0.002]], 22, false);
    m.disc(&DARK, p + n * 0.0026, n, Vec3::Y, 0.012, 12);
    // the windscreen's and the chin windows' frame, down the pillar and over the top
    for k in 0..15 {
        let h = 1.04 + k as f32 * 0.086;
        if h < ext::CHIN_FRAME[0] + 0.06 { continue; }
        let (p, n) = pod_at(ext::pillar(h) - 0.030, h, 1.0);
        m.screw(&SCREW_BLACK, p + n * 0.0004, n, 0.0048, k as f32);
    }
    for k in 0..6 {
        let x = 0.06 + k as f32 * 0.11;
        let d = ext::SCREEN_TOP[0] - ext::SCREEN_TOP[1] * x * x + 0.028;
        let s = ext::sec(&ext::POD, d);
        let th = (x / s.w).clamp(0.0, 1.0).powf(s.nt * 0.5).asin();
        let (p, n) = pod_th(d, th, 1.0);
        m.screw(&SCREW_BLACK, p + n * 0.0004, n, 0.0048, k as f32);
    }
}

/// The screws that hold a window's frame, round the outline `q` (d, h)
/// rounded by `r`, about `pitch` apart, on the right side.
pub fn window_screws(m: &mut Mesh, q: &[Vec2], r: f32, pitch: f32) {
    let c = q.iter().copied().sum::<Vec2>() / q.len() as f32;
    for i in 0..q.len() {
        let (a, b) = (q[i], q[(i + 1) % q.len()]);
        let e = (b - a).normalize();
        let mut out = Vec2::new(e.y, -e.x);
        if out.dot(a - c) < 0.0 {
            out = -out;
        }
        let n = ((b - a).length() / pitch).round().max(1.0) as usize;
        for k in 0..n {
            let x = a.lerp(b, (k as f32 + 0.5) / n as f32) + out * (r + 0.016);
            let (p, nn) = pod_at(x.x, x.y, 1.0);
            m.screw(&SCREW_BLACK, p + nn * 0.0004, nn, 0.0042, x.x * 13.0 + x.y);
        }
    }
}

/// A clamshell door's handle in its pan and its lower latch (right side).
pub fn clamshell(m: &mut Mesh) {
    let (p, n) = pod_at(5.30, 1.02, 1.0);
    let q = seat(n);
    m.rbox(&DARK, p + n * 0.0008, Vec3::new(0.030, 0.003, 0.085), 0.0025, q);
    m.tube(&STEEL, &[p - q * Vec3::Z * 0.065 + n * 0.004, p - q * Vec3::Z * 0.05 + n * 0.016, p + q * Vec3::Z * 0.05 + n * 0.016, p + q * Vec3::Z * 0.065 + n * 0.004], &|_| 0.007, 8, true);
    for d in [4.72f32, 4.90] {
        let (p, n) = pod_at(d, 0.80, 1.0);
        m.rbox(&STEEL, p + n * 0.002, Vec3::new(0.012, 0.003, 0.022), 0.002, seat(n));
        m.screw(&SCREW_STEEL, p + n * 0.005, n, 0.0045, d);
    }
}

/// One skid's clamps, bolts and fittings (`sx` -1 left, +1 right): the
/// saddles' bands at the cross tubes, the step's clamps and tread screws,
/// the wear shoes under the tube and their screws, the ground handling
/// wheel's fitting, and the plugs at both ends.
pub fn skid(m: &mut Mesh, sx: f32) {
    let (x0, r) = (ext::SKID_X, ext::SKID_R);
    for d in ext::CROSS_D {
        for dz in [-0.085f32, 0.085] {
            // a band round the skid tube and the saddle on it (riding high:
            // under the tube it is a thin strap, flush with the wear shoe),
            // its bolts on the outside and on top
            let c = r + 0.017;
            m.lathe(&GRIP, at(sx * x0, d + dz, c), Vec3::Z, &[[0.0535, -0.014], [0.057, -0.012], [0.057, 0.012], [0.0535, 0.014]], 18, false);
            m.bolt(&STEEL, at(sx * (x0 + 0.057), d + dz, c), Vec3::X * sx, 0.0075);
            m.bolt(&STEEL, at(sx * x0, d + dz, c + 0.057), Vec3::Y, 0.0075);
        }
        // the step's clamps either side of the cross tube, and the block that holds them to its leg
        for dz in [-0.075f32, 0.075] {
            m.lathe(&GRIP, at(sx * ext::STEP_X, d + dz, ext::STEP_H), Vec3::Z, &[[ext::STEP_R, -0.016], [ext::STEP_R + 0.008, -0.014], [ext::STEP_R + 0.008, 0.014], [ext::STEP_R, 0.016]], 18, false);
            m.bolt(&STEEL, at(sx * (ext::STEP_X + ext::STEP_R + 0.007), d + dz, ext::STEP_H), Vec3::X * sx, 0.0070);
        }
        m.rbox(&GRIP, at(sx * (ext::STEP_X - 0.045), d, ext::STEP_H - 0.045), Vec3::new(0.040, 0.030, 0.090), 0.012, Quat::from_rotation_z(-sx * 0.45));
    }
    // The wear shoes: replaceable steel strips under the tube, worn bright
    // where they scrape (est. from photographs: three a side, clear of the
    // saddles), each screwed through the tube's sides.
    for (d0, d1) in [(1.66f32, 2.00), (2.16, 3.89), (4.05, 4.36)] {
        let c = 0.5 * (d0 + d1);
        m.rbox(&WEAR, at(sx * x0, c, 0.007), Vec3::new(0.026, 0.007, 0.5 * (d1 - d0)), 0.004, Quat::IDENTITY);
        let n = ((d1 - d0) / 0.16).round().max(1.0) as usize;
        for k in 0..=n {
            let d = d0 + 0.03 + (d1 - d0 - 0.06) * k as f32 / n as f32;
            for side in [-1.0f32, 1.0] {
                m.bolt(&STEEL, at(sx * x0 + side * r * 0.98, d, r * 0.55), Vec3::X * side, 0.0050);
            }
        }
    }
    // the tread's screws
    for k in 0..9 {
        let d = 1.62 + k as f32 * 0.300;
        m.screw(&SCREW_STEEL, at(sx * ext::STEP_X, d, ext::STEP_H + ext::STEP_R + 0.0035), Vec3::Y, 0.0045, k as f32);
    }
    // The ground handling wheel's fitting, outboard just ahead of the aft
    // cross tube (est.): a clamped block with the socket the wheel's
    // axle goes into, and its locking pin's ring.
    let f = at(sx * x0, 3.70, r + 0.016);
    m.lathe(&GRIP, f, Vec3::Z, &[[0.0525, -0.045], [0.056, -0.042], [0.056, 0.042], [0.0525, 0.045]], 18, false);
    m.rbox(&ALU_FIT, f + Vec3::X * sx * 0.062, Vec3::new(0.016, 0.034, 0.040), 0.006, Quat::IDENTITY);
    m.lathe(&ALU_FIT, f + Vec3::X * sx * 0.078, Vec3::X * sx, &[[0.026, 0.0], [0.026, 0.024], [0.016, 0.026], [0.016, 0.004], [0.0, 0.004]], 18, false);
    m.tube(&STEEL, &[f + Vec3::new(sx * 0.09, 0.03, -0.03), f + Vec3::new(sx * 0.09, 0.045, -0.03)], &|_| 0.004, 6, true);
    m.lathe(&STEEL, f + Vec3::new(sx * 0.09, 0.052, -0.03), Vec3::Z, &[[0.009, -0.002], [0.012, 0.0], [0.009, 0.002]], 10, false);
    // the step's end plugs
    for (d, z) in [(ext::STEP_D[0], -1.0f32), (ext::STEP_D[1], 1.0)] {
        let r = ext::STEP_R;
        m.lathe(&RUBBER, at(sx * ext::STEP_X, d, ext::STEP_H), Vec3::Z * z, &[[r * 1.04, -0.02], [r * 1.04, 0.006], [r * 0.7, 0.016], [0.0, 0.018]], 18, true);
    }
    // the aft end's plug, and the toe's cap where the tube turns up
    m.lathe(&RUBBER, at(sx * x0, ext::SKID_D[1], r), Vec3::Z, &[[r * 1.04, -0.02], [r * 1.04, 0.010], [r * 0.7, 0.022], [0.0, 0.024]], 18, true);
    m.lathe(&RUBBER, ext::toe(sx, 0.150), Vec3::new(0.0, 1.0, -1.0), &[[r * 1.04, -0.02], [r * 1.04, 0.010], [r * 0.7, 0.022], [0.0, 0.024]], 18, true);
}

/// Where the cross tubes come out of their fairings under the cabin: the
/// rubber boot that seals each (it moves with the tube's outer half).
pub fn cross_knee(m: &mut Mesh, sx: f32, d: f32) {
    let x = sx * (ext::ROOT_X + 0.17);
    m.lathe(&RUBBER, at(x, d, ext::cross_h(x)), Vec3::X * sx, &[[0.050, -0.02], [0.056, -0.012], [0.050, 0.0], [0.046, 0.012], [0.043, 0.03]], 18, true);
}

/// The cross tubes' clamps under the cabin, two bolts either side of each.
pub fn cross_mounts(m: &mut Mesh) {
    for sx in [-1.0f32, 1.0] {
        for d in ext::CROSS_D {
            for dx in [-0.10f32, 0.10] {
                m.bolt(&STEEL, at(sx * (ext::ROOT_X + dx * 0.8), d, 0.4935), Vec3::NEG_Y, 0.0085);
            }
        }
    }
}

/// Under the cabin: the mounts' inspection covers and the drains ([P1]).
pub fn belly(m: &mut Mesh) {
    for (x, d) in [(-0.30f32, 2.62f32), (0.30, 2.62), (-0.30, 3.55), (0.30, 3.55)] {
        let h = -by(ext::sec(&ext::POD, d).bot);
        let c = Vec3::new(x, -h - 0.0005, bz(d));
        m.lathe(&mt(mat::LIVERY, 0.8, 0.8, 0.78).pat(pat::FUSE), c, Vec3::NEG_Y, &[[0.095, -0.012], [0.095, 0.002], [0.090, 0.004], [0.0, 0.004]], 28, false);
        for k in 0..8 {
            let a = k as f32 / 8.0 * TAU;
            m.screw(&SCREW_STEEL, c + Vec3::new(a.cos() * 0.080, -0.0042, a.sin() * 0.080), Vec3::NEG_Y, 0.0045, a);
        }
    }
    for (x, d) in [(0.12f32, 2.95f32), (-0.12, 2.95), (0.16, 4.12)] {
        let y = by(ext::sec(&ext::POD, d).bot);
        m.tube(&STEEL, &[Vec3::new(x, y + 0.01, bz(d)), Vec3::new(x, y - 0.035, bz(d) + 0.012)], &|_| 0.007, 8, true);
    }
}
