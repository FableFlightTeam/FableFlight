//! Airbus A350-941 (the A350-900 with Rolls-Royce Trent XWB-84 engines,
//! weight variant WV000, the standard winglet): the long-range twin-aisle
//! airliner, a CFRP fuselage and wing, fly-by-wire with side-sticks.
//!
//! Like the G650, the airframe is modelled in Blender
//! (`assets/blender/a350.py`, which also saves `a350.blend`) and exported to
//! `assets/a350.bin.gz`: one mesh per piece, with the hinge each one turns
//! about. How the pieces move, what they belong to and what they are to the
//! damage model is set here, by name. Rebuild the asset with
//!
//!   blender -b --factory-startup --python assets/blender/a350.py -- assets
//!
//! and its paint (a FICTIONAL scheme, see `assets/blender/a350_paint.py`) with
//!
//!   blender -b assets/blender/a350.blend --python assets/blender/a350.py -- <scratch> --export-only --guides assets/blender/a350_paint
//!   python assets/blender/a350_paint.py
//!
//! and its start-screen picture (`assets/aircraft/a350.png`, painted) from the
//! saved model with
//!
//!   blender -b assets/blender/a350.blend --python assets/blender/a350_still.py -- assets/aircraft/a350.png
//!
//! The flight deck inside is built here in Rust (`deck.rs`; for now a
//! placeholder, whose doc comment records the room it has to fit in).
//!
//! # Sources and figures
//!
//! - Airbus, A350 Aircraft Characteristics - Airport and Maintenance Planning,
//!   Rev. 16 (Feb 2026), https://mediaassets.airbus.com/pm_38_787_787482-4sir0n2x4f.pdf :
//!   length 66.80 m (65.26 m to the tail cone), span 64.75 m, fuselage 5.96 m
//!   wide x 6.09 m high, wheelbase 28.665 m (nose gear 4.63 m aft of the nose),
//!   main track 10.600 m, bogie 1.735 x 2.040 m, nose wheels 0.748 m apart,
//!   tailplane span 18.79 m, engines 10.50 m out, inlet lip 21.97 m aft of the
//!   nose; heights at MRW fwd CG: fuselage 2.40-8.50 m, belly fairing 1.96 m,
//!   fin tip 17.26 m, winglet top 9.45 m, nacelle bottom 0.76 m, door sills
//!   5.04-5.28 m, the flight deck's window sill 5.82 m; doors at 6.82 / 18.86
//!   / 37.93 / 52.55 m; pilot eye 3.04 m aft of the nose, 0.53 m out, 20 deg
//!   down over the nose; WV000: MTOW 268 t, MLW 205 t, MZFW 192 t; approach
//!   140 kt at 207 t; nose and main gear-load cases at given CGs (whence the MAC).
//! - EASA TCDS EASA.A.151 issue 33, https://www.easa.europa.eu/downloads/17736/en :
//!   Trent XWB-84; usable fuel 140,795 l / 110,523 kg (0.785 kg/l); max 43,100 ft;
//!   tyres nose 2 x 1050x395R16, main 8 x 1400x530R23; APU HGT1700; MTOW up to 283 t.
//! - EASA TCDS EASA.E.111 issue 20, https://www.easa.europa.eu/en/downloads/7635/en :
//!   374.5 kN (84,200 lbf) take-off, 317.6 kN max continuous; fan 3.00 m;
//!   100% N1 2,700 rpm.
//! - ICAO engine emissions databank 32B, https://www.easa.europa.eu/en/downloads/131424/en ,
//!   UID 01P18RR124: BPR 9.01; fuel flow per engine 2.819 kg/s take-off,
//!   2.306 climb-out, 0.801 approach, 0.291 idle.
//! - High-lift system: C. Lulla, DLRK 2011,
//!   https://www.fzt.haw-hamburg.de/pers/Scholz/dglr/dlrk2011/Papers/241431.pdf ;
//!   H. Strüber, ICAS 2014, https://www.icas.org/icas_archive/ICAS2014/data/papers/2014_0298_paper.pdf :
//!   a droop nose device inboard (25 deg), six slats a side outboard, two
//!   adaptive dropped-hinge flaps, a droop panel and seven spoilers, two
//!   ailerons; lever 0/1/2/3/FULL.
//! - Estimates (see docs/a350-airframe.md): MAC 9.1 m with its leading edge
//!   28.47 m aft of the nose (from the AC gear-load tables); wing area 442 m²,
//!   31.9 deg quarter-chord sweep (secondary); planform, tail, nacelle and
//!   cockpit-window outlines measured off the AC drawings; the wing's
//!   sections, twist (2.5 deg root to -1.5 deg tip) and dihedral (7.7 deg
//!   inboard, 5 deg outboard); the gear's pivots and leg lengths; CG range,
//!   inertia, flap/slat angles, VFE, VLE and stall speeds.
//!
//! The overall 66.80 m runs from the radome to the tailplane's tips, whose
//! trailing edges are its aftmost point. The wing's planform is the AC's
//! kinked one (the big inboard chord extension: an unswept trailing edge
//! inboard of 10.2 m), 448 m² gross to the winglets' roots against the 442 m²
//! reference. The reference centre of gravity, the origin, is put at 27% of
//! the 9.1 m MAC: 30.93 m behind the radome's tip, 5.00 m above the ground at
//! rest.
//!
//! # The flight model
//!
//! Tuned to the figures in docs/a350-airframe.md sections 2-5 (sources
//! above, besides):
//! - Rolls-Royce Trent XWB cruise TSFC about 0.478 lb/lbf/h (secondary,
//!   https://en.wikipedia.org/wiki/Thrust-specific_fuel_consumption);
//!   cruise burn 5.7 t/h average (secondary,
//!   https://aviatorinsider.com/airplane-brands/airbus-a350/).
//! - The AC's take-off chart (about 2,500 m at 268 t, ISA, sea level) and
//!   landing chart (about 1,970 m at 205 t, dry: factored; the distance
//!   from 50 ft about 0.6 of it, some 1,190 m).
//! - VFE 255/220/212/195/186 KCAS for CONF 1/1+F/2/3/FULL, 1+F retracting
//!   at 210 kt, VMO/MMO 340 kt / M 0.89 (unofficial, see the doc).
//! - Airbus normal law (the A320/A330 family's, as far as public sources
//!   go; see `LAW`).
//!
//! Estimates (no public figures): the CG range, inertia, the drag polar
//! (CD0 0.016, induced drag from AR 9.49 with e 0.85: L/D about 20 at best,
//! 18.6 in the cruise below), the lift curve (fitted to VS1g 140 kt clean
//! and 110 kt FULL at 207 t, 137 kt 1+F at 268 t, a cruise attitude of about
//! 2 degrees, about 2.5 on the approach and a lift-off under the tail-strike
//! attitude), the flaps' effect, idle, spool rates, the reverser, the thrust
//! lapse (fitted to the climb and the 43,100 ft ceiling), oleos and brakes.
//!
//! The flap lever (CONF 0/1/1+F/2/3/FULL on its five notches): notch 1 is
//! CONF 1, slats only; selected on the ground (or back from 2 slower than
//! 210 kt) it is CONF 1+F, the flaps out too, until 210 kt (`LAW`'s
//! `AutoFlap`; `Plane::airbus_conf` names the configuration). The slats'
//! sealed and unsealed settings are not told apart. The flight model's
//! flaps are linear in their travel, so the `flaps` notches are set by the
//! lift each configuration gives (1+F 41%, 2 54%, 3 71% of FULL's), not by
//! their real angles (unpublished; perhaps 10/15/22/35 degrees): drawn, the
//! flaps run out further at 1+F, 2 and 3 than the real ones may.
//!
//! It flies on the surface-element model (aero.rs, `RIG`), the normal law
//! commanding the flight control system's dynamic inversion
//! (`Plane::airbus_law`, docs/aero.md); the lift curve and polar above are
//! what the rig was fitted to.
//!
//! How it flies (`cargo test a350` in plane.rs, `modes::` for its handling;
//! ISA, still air):
//! - FL370, Mach 0.85, 220 t: alpha 1.9 deg, N1 86%, 5,770 kg/h, L/D 18.4.
//!   Flat out at FL370 it reaches M 0.911 and the high-speed protection
//!   pitches it up; flat out low down, the nose held down, 353 kt at most
//!   (VMO + 13). Climb left at Mach 0.85 and full thrust: 640 fpm at FL350
//!   at MTOW, none at FL431 at MTOW, 960 fpm at FL431 at 180 t.
//! - 1 g stall on the strips (CLmax, sea level): at 207 t 140 kt clean, 130
//!   CONF 1, 118 CONF 2, 115 CONF 3, 110 FULL (VLS 135, Vapp 140 kt: the AC's
//!   140); 1+F at MTOW 142 kt (estimated 137; V2 155 kt).
//! - Take-off at MTOW, CONF 1+F, TOGA, rotating at VR 149 kt: off after
//!   1,510 m at 157 kt (8.3 deg nose up at most on the runway), 35 ft after
//!   1,860 m at 166 kt (x 1.15: 2,140 m against the chart's 2,500); 1+F
//!   retracts at 210 kt; FL350 (250 kt, 300 kt, M 0.85) after 23 min.
//! - Approach at 205 t, CONF FULL, Vapp 140 kt, the stick let go: alpha 5.8
//!   deg, 2.8 deg nose up, N1 55%, L/D 7.6. From 50 ft: 616 m to touch down
//!   (at 270 fpm), 428 m to a stop with brakes and reversers (1,044 m
//!   against about 1,190 m).
//! - Idle to 90% thrust 6.4 s (CS 25.119: 8 s). Roll rate 16 deg/s at full
//!   stick. Full back stick power off: never stalls (the angle of attack
//!   held 2-4 deg short of the strips' stall at α-max). Full forward stick
//!   and TOGA: 353 kt at most. Full roll stick: 67 deg; let go, back to 33.
//!   Throttle to idle with the stick let go: the path held, the speed
//!   falling (22 kt in 30 s). MIL-F-8785C Level 1 (class III) in the cruise
//!   and on the approach; the Dutch roll (2.9 s, ζ 0.41 at FL370) is the
//!   sideslip law's, closed loop.
//!
//! Not modelled, or simplified (the shared flight model's limits):
//! α-floor (TOGA by itself at high angle of attack), autothrust, the flare
//! law's pitch-attitude memory and nose-down bias (the flare is flown on
//! angle of attack, `Fcs::flare_alpha`), the stabiliser's auto-trim rate
//! (an estimate, 0.5 deg/s), load alleviation, the speedbrakes retracting
//! by themselves, the slats' sealed/unsealed settings, the slotted flaps
//! (a plain flap's lift with an effective travel, see `RIG`), wave drag
//! growing with lift, a separate climb or cruise thrust
//! rating, the engines spooling slower at height, one engine failing alone
//! and the law's engine-out compensation. Fuel flow follows thrust
//! linearly: its full-thrust figure (7.1 kg/s for both, against the ICAO
//! 5.64 at sea level) is set so that the cruise burns as the Trent XWB does
//! (its TSFC 1.8 times the sea-level figure up there), so the take-off and
//! approach burn about a quarter too much. Lift-off comes about 5-8 kt later
//! than the estimated V-speeds would have it (the linear flaps).
//!
//! Body frame as everywhere: +X right, +Y up, -Z forward, origin at the
//! centre of gravity. Drawing positions are given as `d` (m behind the radome's
//! tip) and `h` (m above the ground, at rest): `bz(d)`, `by(h)`.
use super::*;
use crate::airframe::*;
use glam::Vec2;
use std::collections::HashMap;

pub mod deck;

const KT: f64 = 1.0 / 1.94384;

// ---------------------------------------------------------------- the frame (in step with a350.py)

/// The reference centre of gravity behind the radome's tip, and its height
/// above the ground with the aircraft at rest (m).
pub const CG_D: f32 = 30.93;
pub const CG_H: f32 = 5.00;
/// Body z and y of a drawing station `d` (m behind the radome's tip) and height `h` (m above the ground).
pub const fn bz(d: f32) -> f32 {
    d - CG_D
}
pub const fn by(h: f32) -> f32 {
    h - CG_H
}

// ---------------------------------------------------------------- the nose and the flight deck (for deck.rs)

/// The radome's tip (body z).
#[allow(dead_code)] // (for the flight deck, deck.rs)
pub const NOSE_Z: f32 = bz(0.0);
/// The radome's joint and the forward pressure bulkhead (body z).
#[allow(dead_code)]
pub const RADOME_Z: f32 = bz(1.40);
/// The flight deck's aft bulkhead (with the cockpit door), where the nose
/// section ends and the cabin begins: door 1 is 1.25 m behind it (body z).
pub const DECK_Z: f32 = bz(5.00);
/// The flight deck's floor (body y): level with the cabin's (door 1's sill,
/// 5.04 m at MRW), 0.6 m above the nose gear well's roof (h 4.45).
pub const FLOOR_Y: f32 = by(5.05);
/// The captain's design eye: 0.53 m left of the centreline, 3.04 m behind
/// the radome's tip (both the AC's), 6.27 m above the ground (derived from
/// the AC's 20 degrees down over the nose to 14.20 m ahead of it), 1.22 m
/// above the floor.
pub const EYE: Vec3 = Vec3::new(-0.53, by(6.27), bz(3.04));

/// The fuselage's sections (a350.py `FUSE_DH`): station d, half width, top,
/// height of the widest point, bottom (h), superellipse exponents of the
/// upper and lower half. A smooth curve (`hermite`) runs through them.
#[rustfmt::skip]
const FUSE: [[f32; 7]; 45] = [
    [0.00, 0.000, 4.020, 4.020, 4.020, 2.0, 2.0],
    [0.03, 0.130, 4.110, 4.020, 3.920, 2.0, 2.0],
    [0.10, 0.290, 4.270, 4.030, 3.770, 2.0, 2.0],
    [0.25, 0.470, 4.510, 4.050, 3.580, 2.0, 2.0],
    [0.50, 0.660, 4.790, 4.080, 3.380, 2.0, 2.0],
    [0.75, 0.810, 5.010, 4.110, 3.240, 2.05, 2.0],
    [1.00, 0.940, 5.210, 4.150, 3.130, 2.1, 2.0],
    [1.40, 1.150, 5.550, 4.220, 3.000, 2.2, 2.0],
    [2.00, 1.380, 6.060, 4.350, 2.820, 2.25, 2.0],
    [2.50, 1.550, 6.550, 4.460, 2.710, 2.25, 2.0],
    [3.00, 1.710, 7.000, 4.580, 2.610, 2.25, 2.0],
    [3.50, 1.860, 7.300, 4.690, 2.550, 2.25, 2.0],
    [4.00, 2.000, 7.550, 4.800, 2.500, 2.25, 2.0],
    [5.00, 2.250, 7.890, 4.980, 2.440, 2.2, 2.0],
    [6.00, 2.470, 8.150, 5.120, 2.400, 2.15, 2.0],
    [7.00, 2.650, 8.300, 5.220, 2.400, 2.1, 2.0],
    [8.00, 2.800, 8.400, 5.300, 2.400, 2.05, 2.0],
    [9.00, 2.900, 8.460, 5.350, 2.400, 2.0, 2.0],
    [10.00, 2.960, 8.490, 5.380, 2.400, 2.0, 2.0],
    [11.00, 2.980, 8.490, 5.390, 2.400, 2.0, 2.0],
    [19.00, 2.980, 8.490, 5.390, 2.400, 2.0, 2.0],
    [21.00, 2.980, 8.490, 5.390, 2.360, 2.0, 2.2],
    [23.00, 2.980, 8.490, 5.390, 2.230, 2.0, 2.8],
    [25.00, 2.980, 8.490, 5.390, 2.090, 2.0, 3.8],
    [27.00, 2.980, 8.490, 5.390, 2.000, 2.0, 4.8],
    [29.00, 2.980, 8.490, 5.390, 1.965, 2.0, 5.4],
    [34.50, 2.980, 8.490, 5.390, 1.960, 2.0, 5.4],
    [36.50, 2.980, 8.490, 5.390, 1.990, 2.0, 4.8],
    [38.50, 2.980, 8.490, 5.390, 2.080, 2.0, 3.8],
    [40.50, 2.980, 8.490, 5.390, 2.230, 2.0, 2.8],
    [42.50, 2.980, 8.490, 5.390, 2.360, 2.0, 2.2],
    [44.00, 2.980, 8.490, 5.390, 2.400, 2.0, 2.0],
    [46.00, 2.970, 8.490, 5.400, 2.450, 2.0, 2.0],
    [48.00, 2.950, 8.490, 5.460, 2.600, 2.0, 2.0],
    [50.00, 2.910, 8.490, 5.600, 2.870, 2.0, 2.0],
    [52.00, 2.720, 8.400, 5.800, 3.290, 2.0, 2.0],
    [54.00, 2.430, 8.280, 6.000, 3.720, 2.0, 2.0],
    [56.00, 2.040, 8.150, 6.170, 4.190, 2.0, 2.0],
    [58.00, 1.540, 7.990, 6.330, 4.660, 2.0, 2.0],
    [60.00, 1.200, 7.760, 6.450, 5.170, 2.0, 2.0],
    [62.00, 0.920, 7.390, 6.520, 5.640, 2.0, 2.0],
    [63.50, 0.680, 7.080, 6.570, 6.020, 2.0, 2.0],
    [64.50, 0.480, 6.950, 6.620, 6.280, 2.0, 2.0],
    [65.00, 0.340, 6.900, 6.660, 6.420, 2.0, 2.0],
    [65.26, 0.260, 6.880, 6.700, 6.520, 2.0, 2.0],
];
/// The tail cone's end (the APU's exhaust), m behind the radome's tip.
const D_TAIL: f32 = 65.26;

/// Column `col` of a station table at x: a cubic through the stations with
/// finite-difference slopes (a350.py `hermite`, which shapes the skin).
pub(crate) fn hermite<const N: usize, const C: usize>(t: &[[f32; C]; N], x: f32, col: usize) -> f32 {
    let x = x.clamp(t[0][0], t[N - 1][0]);
    for i in 0..N - 1 {
        let (x0, x1) = (t[i][0], t[i + 1][0]);
        if x0 <= x && x <= x1 {
            let (v0, v1) = (t[i][col], t[i + 1][col]);
            let (a, d) = (t[i.saturating_sub(1)], t[(i + 2).min(N - 1)]);
            let m0 = (v1 - a[col]) / (x1 - a[0]);
            let m1 = (d[col] - v0) / (d[0] - x0);
            let h = x1 - x0;
            let u = (x - x0) / h;
            let (u2, u3) = (u * u, u * u * u);
            return (2.0 * u3 - 3.0 * u2 + 1.0) * v0 + (u3 - 2.0 * u2 + u) * h * m0 + (-2.0 * u3 + 3.0 * u2) * v1 + (u3 - u2) * h * m1;
        }
    }
    t[N - 1][col]
}

/// The outer skin's section at body station z: half width, top, the height
/// of its widest point and bottom (body y), and the superellipse exponents of
/// its upper and lower halves (2: an ellipse). Outside the fuselage (ahead of
/// the radome, behind the tail cone) it is the end section.
#[derive(Clone, Copy, Debug)]
pub struct Section {
    pub hw: f32,
    pub top: f32,
    pub mid: f32,
    pub bot: f32,
    pub p_up: f32,
    pub p_lo: f32,
}

pub fn section(z: f32) -> Section {
    let d = z + CG_D;
    let c = |k| hermite(&FUSE, d, k);
    Section { hw: c(1).max(0.0), top: by(c(2)), mid: by(c(3)), bot: by(c(4)), p_up: c(5), p_lo: c(6) }
}

/// A point of the skin at station z, at angle `a` round the section (0 on the
/// right at its widest, a quarter turn at the crown, as a350.py's rings),
/// moved `inset` metres in from it (roughly along its normal): the inner
/// face of the skin for a lining is `skin_point(z, a, 0.08)` or so.
#[allow(dead_code)] // (for the flight deck, deck.rs)
pub fn skin_point(z: f32, a: f32, inset: f32) -> Vec3 {
    let s = section(z);
    let (c, sn) = (a.cos(), a.sin());
    let p = if sn >= 0.0 { s.p_up } else { s.p_lo };
    let h = if sn >= 0.0 { s.top - s.mid } else { s.mid - s.bot };
    let e = 2.0 / p;
    Vec3::new((s.hw - inset).max(0.0) * c.signum() * c.abs().powf(e), s.mid + (h - inset).max(0.0) * sn.signum() * sn.abs().powf(e), z)
}

/// Half width of the skin at station z, height y (0 above or below it).
pub fn skin_half_width(z: f32, y: f32) -> f32 {
    let s = section(z);
    let (h, p) = if y >= s.mid { (s.top - s.mid, s.p_up) } else { (s.mid - s.bot, s.p_lo) };
    let f = ((y - s.mid).abs() / h.max(1e-6)).min(1.0);
    s.hw * (1.0 - f.powf(p)).max(0.0).powf(1.0 / p)
}

/// Height of the skin's upper (or lower) surface at station z, x out.
pub fn skin_height(z: f32, x: f32, upper: bool) -> f32 {
    let s = section(z);
    let p = if upper { s.p_up } else { s.p_lo };
    let f = (1.0 - (x.abs().min(s.hw) / s.hw.max(1e-6)).powf(p)).max(0.0).powf(1.0 / p);
    if upper { s.mid + (s.top - s.mid) * f } else { s.mid - (s.mid - s.bot) * f }
}

/// How far inside the skin p is (m, about; negative outside, and anywhere ahead of or behind the fuselage).
pub fn skin_depth(p: Vec3) -> f32 {
    let d = p.z + CG_D;
    if !(0.0..D_TAIL).contains(&d) {
        return -1.0;
    }
    (p.y - skin_height(p.z, p.x, false)).min(skin_height(p.z, p.x, true) - p.y).min(skin_half_width(p.z, p.y) - p.x.abs())
}

/// The point of the skin straight out from the fuselage's axis through p (a350.py `to_skin`).
pub fn to_skin(p: Vec3) -> Vec3 {
    let c = Vec3::new(0.0, section(p.z).mid, p.z);
    let r = Vec3::new(p.x, p.y - c.y, 0.0).try_normalize().unwrap_or(Vec3::Y);
    let (mut lo, mut hi) = (0.0f32, 4.0f32);
    for _ in 0..44 {
        let m = 0.5 * (lo + hi);
        if skin_depth(c + r * m) > 0.0 { lo = m } else { hi = m }
    }
    c + r * lo
}

// ---------------------------------------------------------------- the flight deck's six windows (in step with a350.py)

/// The right windshield pane's corners (x out, h) on the nose's upper skin:
/// inner bottom (by the 13 cm centre post), outer bottom, outer top (the
/// A-post's top), inner top; each rounded off to its radius in `WS_R`. The
/// left pane is its mirror image.
pub const WINDSHIELD: [[f32; 2]; 4] = [[0.065, 5.80], [0.94, 5.86], [0.98, 6.68], [0.065, 6.71]];
pub const WS_R: [f32; 4] = [0.05, 0.10, 0.10, 0.05];
/// The right side's lateral window and aft lateral window: corners (d, h)
/// on the side skin (forward bottom, aft bottom, aft top, forward top), each
/// rounded off to its radius in `SW_R`. The left ones are their mirror images.
pub const SIDE_WINDOWS: [[[f32; 2]; 4]; 2] = [[[2.26, 5.88], [3.16, 6.02], [3.40, 6.86], [3.14, 6.70]], [[3.30, 6.04], [3.82, 6.12], [3.98, 6.98], [3.56, 6.89]]];
pub const SW_R: [[f32; 4]; 2] = [[0.06, 0.08, 0.08, 0.08], [0.06, 0.08, 0.08, 0.08]];

pub(crate) fn lerpf(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// A closed outline through these 2D corners, each rounded off to its
/// radius (a350.py `fillet`).
pub(crate) fn fillet(corners: &[[f32; 2]; 4], r: &[f32; 4], n: usize) -> Vec<Vec2> {
    let mut out = Vec::new();
    for i in 0..4 {
        let (p, a, b) = (Vec2::from(corners[i]), Vec2::from(corners[(i + 3) % 4]), Vec2::from(corners[(i + 1) % 4]));
        let (u, w) = ((a - p).normalize(), (b - p).normalize());
        let th = u.angle_to(w).abs() * 0.5;
        let t = (r[i] / th.tan()).min((a - p).length() * 0.45).min((b - p).length() * 0.45);
        let rr = t * th.tan();
        let c = p + (u + w).normalize() * (rr / th.sin());
        let (t1, t2) = (p + u * t, p + w * t);
        let (a1, a2) = ((t1.y - c.y).atan2(t1.x - c.x), (t2.y - c.y).atan2(t2.x - c.x));
        let da = (a2 - a1 + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        for k in 0..=n {
            let ang = a1 + da * k as f32 / n as f32;
            out.push(Vec2::new(c.x + rr * ang.cos(), c.y + rr * ang.sin()));
        }
    }
    out
}

pub(crate) fn densify(p: &[Vec2], step: f32) -> Vec<Vec2> {
    let mut out = Vec::new();
    for (i, &a) in p.iter().enumerate() {
        let b = p[(i + 1) % p.len()];
        let n = ((b - a).length() / step).round().max(1.0) as usize;
        out.extend((0..n).map(|k| a.lerp(b, k as f32 / n as f32)));
    }
    out
}

/// The station on the nose's rising crown where the upper skin, x out, is h high.
fn top_d(x: f32, h: f32) -> f32 {
    let (mut lo, mut hi) = (0.2f32, 9.0f32);
    for _ in 0..50 {
        let m = 0.5 * (lo + hi);
        if skin_height(bz(m), x, true) < by(h) { lo = m } else { hi = m }
    }
    0.5 * (lo + hi)
}

/// The opening of the windshield pane on side `s` (+1 right, -1 left): a
/// closed outline on the skin, body frame, a point every 3 cm. Its glass (the
/// "windshield" piece) lies 8 mm inside it.
pub fn windshield_outline(s: f32) -> Vec<Vec3> {
    densify(&fillet(&WINDSHIELD, &WS_R, 4), 0.03).iter().map(|q| {
        let z = bz(top_d(q.x, q.y));
        Vec3::new(s * q.x, skin_height(z, q.x, true), z)
    }).collect()
}

/// The opening of lateral window `k` (0 the forward, 1 the aft one) on side `s`, as `windshield_outline`.
#[allow(dead_code)] // (for the flight deck, deck.rs)
pub fn side_window_outline(s: f32, k: usize) -> Vec<Vec3> {
    densify(&fillet(&SIDE_WINDOWS[k], &SW_R[k], 4), 0.03).iter().map(|q| {
        let (z, y) = (bz(q.x), by(q.y));
        Vec3::new(s * skin_half_width(z, y), y, z)
    }).collect()
}

/// Is this point of the skin (or near it) in one of the flight deck's window
/// openings? The lateral windows are told in side view (d, h), the
/// windshield panes in plan view (d, |x|), above the nose's lower half.
#[allow(dead_code)] // (the flight deck's tests check its openings against it)
pub fn in_glazing(p: Vec3) -> bool {
    let (d, h) = (p.z + CG_D, p.y + CG_H);
    for k in 0..2 {
        let side = densify(&fillet(&SIDE_WINDOWS[k], &SW_R[k], 4), 0.05);
        if sd_poly(Vec2::new(d, h), &side) < 0.0 {
            return true;
        }
    }
    let ws: Vec<Vec2> = windshield_outline(1.0).iter().map(|q| Vec2::new(q.z + CG_D, q.x)).collect();
    h > 5.5 && sd_poly(Vec2::new(d, p.x.abs()), &ws) < 0.0
}

// ---------------------------------------------------------------- the wing (in step with a350.py)

/// The wing's tip, where the winglet takes over (span station, m); the
/// winglet's top is 32.375 m out.
pub const W_X1: f32 = 29.5;
const W_ROOT: f32 = 2.98;
/// The leading and trailing edges (station d) at span stations (the AC's plan view).
const WING_LE: [[f32; 2]; 5] = [[0.0, 20.1], [2.98, 22.4], [7.75, 26.0], [10.2, 27.7], [29.5, 41.4]];
const WING_TE: [[f32; 2]; 3] = [[0.0, 35.9], [10.2, 35.9], [29.5, 43.8]];
/// The chord plane's height (at 40% of the chord) on the centreline, its
/// rise per metre out inboard and outboard (tan 7.7 and 5 degrees), blended
/// between 8 and 12 m out; incidence at the root and the tip (degrees).
const W_H0: f32 = 3.957;
const W_DIH_IN: f32 = 0.13521;
const W_DIH_OUT: f32 = 0.087489;
const W_BLEND: [f32; 2] = [8.0, 12.0];
const W_INC: [f32; 2] = [2.5, -1.5];

pub(crate) fn pl<const N: usize>(t: &[[f32; 2]; N], x: f32) -> f32 {
    if x <= t[0][0] {
        return t[0][1];
    }
    for i in 0..N - 1 {
        if x <= t[i + 1][0] {
            return lerpf(t[i][1], t[i + 1][1], (x - t[i][0]) / (t[i + 1][0] - t[i][0]));
        }
    }
    t[N - 1][1]
}

fn wing_h(x: f32) -> f32 {
    let [a, b] = W_BLEND;
    if x <= a {
        return W_H0 + W_DIH_IN * x;
    }
    let t = x.min(b) - a;
    W_H0 + W_DIH_IN * a + W_DIH_IN * t - (W_DIH_IN - W_DIH_OUT) * t * t / (2.0 * (b - a)) + W_DIH_OUT * (x - b).max(0.0)
}

fn wing_slope(x: f32) -> f32 {
    let [a, b] = W_BLEND;
    if x <= a { W_DIH_IN } else if x >= b { W_DIH_OUT } else { lerpf(W_DIH_IN, W_DIH_OUT, (x - a) / (b - a)) }
}

/// The right wing's section at span station x (a350.py `wing_sect`).
pub fn wing_sect(x: f32) -> Sect {
    let x = x.clamp(0.0, W_X1);
    let i = lerpf(W_INC[0], W_INC[1], ((x - W_ROOT) / (W_X1 - W_ROOT)).clamp(0.0, 1.0)).to_radians();
    let c = pl(&WING_TE, x) - pl(&WING_LE, x);
    Sect {
        le: Vec3::new(x, by(wing_h(x) + 0.4 * c * i.sin()), bz(pl(&WING_LE, x))),
        c,
        cdir: Vec3::new(0.0, -i.sin(), i.cos()),
        up: Vec3::new(-wing_slope(x), i.cos(), i.sin()).normalize(),
        tf: 1.0,
    }
}

fn fuse(z: f32) -> (f32, f32, f32) {
    let s = section(z);
    (s.top, s.mid, s.bot)
}

// ---------------------------------------------------------------- the model

/// Every piece: name (as in the .blend), breakable group, what it is to the
/// damage model, and the piece it hangs from (listed before it). The engines
/// hang from the wings: they go with them.
#[rustfmt::skip]
const PIECES: &[(&str, usize, Role, Option<&str>)] = &[
    ("radome", G_PROP, Role::Other, None),
    ("nose section", G_ENGINE, Role::Other, None),
    ("windshield", G_ENGINE, Role::Other, None),
    ("windshield frame", G_ENGINE, Role::Other, None),
    ("fuselage", G_FUSE, Role::Other, None),
    ("door 1L", G_FUSE, Role::Other, None),
    ("cabin windows", G_FUSE, Role::Other, None),
    ("tail cone", G_TAIL, Role::TailCone, None),
    ("tail light", G_TAIL, Role::Other, None),
    ("fin", G_TAIL, Role::Stab, None),
    ("rudder", G_TAIL, Role::Rudder, None),
    ("stabiliser", G_TAIL, Role::Stab, None),
    ("left elevator", G_TAIL, Role::Elevator, None),
    ("right elevator", G_TAIL, Role::Elevator, None),
    ("left wing", G_LWING, Role::Other, None),
    ("right wing", G_RWING, Role::Other, None),
    ("left droop nose", G_LWING, Role::Other, None),
    ("right droop nose", G_RWING, Role::Other, None),
    ("left slat 1", G_LWING, Role::Other, None),
    ("right slat 1", G_RWING, Role::Other, None),
    ("left slat 2", G_LWING, Role::Other, None),
    ("right slat 2", G_RWING, Role::Other, None),
    ("left slat 3", G_LWING, Role::Other, None),
    ("right slat 3", G_RWING, Role::Other, None),
    ("left slat 4", G_LWING, Role::Other, None),
    ("right slat 4", G_RWING, Role::Other, None),
    ("left slat 5", G_LWING, Role::Other, None),
    ("right slat 5", G_RWING, Role::Other, None),
    ("left slat 6", G_LWING, Role::Other, None),
    ("right slat 6", G_RWING, Role::Other, None),
    ("left inboard flap", G_LWING, Role::Flap(0), None),
    ("right inboard flap", G_RWING, Role::Flap(1), None),
    ("left outboard flap", G_LWING, Role::Flap(0), None),
    ("right outboard flap", G_RWING, Role::Flap(1), None),
    ("left inboard aileron", G_LWING, Role::Aileron(0), None),
    ("right inboard aileron", G_RWING, Role::Aileron(1), None),
    ("left outboard aileron", G_LWING, Role::Aileron(0), None),
    ("right outboard aileron", G_RWING, Role::Aileron(1), None),
    ("left droop panel", G_LWING, Role::Other, None),
    ("right droop panel", G_RWING, Role::Other, None),
    ("left spoiler 1", G_LWING, Role::Other, None),
    ("right spoiler 1", G_RWING, Role::Other, None),
    ("left spoiler 2", G_LWING, Role::Other, None),
    ("right spoiler 2", G_RWING, Role::Other, None),
    ("left spoiler 3", G_LWING, Role::Other, None),
    ("right spoiler 3", G_RWING, Role::Other, None),
    ("left spoiler 4", G_LWING, Role::Other, None),
    ("right spoiler 4", G_RWING, Role::Other, None),
    ("left spoiler 5", G_LWING, Role::Other, None),
    ("right spoiler 5", G_RWING, Role::Other, None),
    ("left spoiler 6", G_LWING, Role::Other, None),
    ("right spoiler 6", G_RWING, Role::Other, None),
    ("left spoiler 7", G_LWING, Role::Other, None),
    ("right spoiler 7", G_RWING, Role::Other, None),
    ("left nav light", G_LWING, Role::Other, None),
    ("right nav light", G_RWING, Role::Other, None),
    ("left landing light", G_LWING, Role::Other, None),
    ("right landing light", G_RWING, Role::Other, None),
    ("left nacelle", G_LWING, Role::Other, None),
    ("right nacelle", G_RWING, Role::Other, None),
    ("left fan", G_LWING, Role::Other, Some("left nacelle")),
    ("right fan", G_RWING, Role::Other, Some("right nacelle")),
    ("left reverser", G_LWING, Role::Other, Some("left nacelle")),
    ("right reverser", G_RWING, Role::Other, Some("right nacelle")),
    ("nose leg", G_GEAR, Role::Gear(0), None),
    ("nose fork", G_GEAR, Role::Gear(0), Some("nose leg")),
    ("nose wheel", G_GEAR, Role::Gear(0), Some("nose fork")),
    ("left main leg", G_GEAR, Role::Gear(1), None),
    ("left main oleo", G_GEAR, Role::Gear(1), Some("left main leg")),
    ("left main bogie", G_GEAR, Role::Gear(1), Some("left main oleo")),
    ("left main front wheels", G_GEAR, Role::Gear(1), Some("left main bogie")),
    ("left main rear wheels", G_GEAR, Role::Gear(1), Some("left main bogie")),
    ("right main leg", G_GEAR, Role::Gear(2), None),
    ("right main oleo", G_GEAR, Role::Gear(2), Some("right main leg")),
    ("right main bogie", G_GEAR, Role::Gear(2), Some("right main oleo")),
    ("right main front wheels", G_GEAR, Role::Gear(2), Some("right main bogie")),
    ("right main rear wheels", G_GEAR, Role::Gear(2), Some("right main bogie")),
    ("left nose gear door", G_ENGINE, Role::Other, None),
    ("right nose gear door", G_ENGINE, Role::Other, None),
    ("left aft nose gear door", G_ENGINE, Role::Other, None),
    ("right aft nose gear door", G_ENGINE, Role::Other, None),
    ("left main gear door", G_FUSE, Role::Other, None),
    ("right main gear door", G_FUSE, Role::Other, None),
];

/// How a piece moves. Hinges point so that a positive angle puts a trailing
/// edge down (the rudder: to the right; the spoilers: up; the slats and the
/// droop nose: their leading edges down); the gear is modelled down and
/// locked with its oleos extended, its bogies level and its doors open; the
/// flaps, slats, spoilers and reversers stowed, door 1L shut. A piece's
/// `angle` (from the .blend) is how far it turns to stow (the legs, the
/// doors), to full flap (35 degrees: the lever's notches are fractions of
/// it), to full slat (24) or droop (25), to full spoiler (50), how far a bogie
/// tilts in the air (12 degrees, rear axle down), or how far it slides (the
/// reversers' sleeves, 0.62 m aft; door 1L, 1.34 m out and forward).
fn anim(name: &str, stow: f32, axis: Vec3) -> Anim {
    let left = name.starts_with("left");
    let s = if left { -1.0 } else { 1.0 };
    let leg = if name.starts_with("nose") { 0 } else if left { 1 } else { 2 };
    if name == "door 1L" {
        // the forward passenger door: worked by the canopy key
        Anim::slide(Drive::new(Input::Canopy, stow), axis)
    } else if name.ends_with(" flap") {
        Anim::hinge(Drive::new(Input::Flaps, stow))
    } else if name.ends_with("droop nose") || name.contains(" slat ") {
        Anim::hinge(Drive::new(Input::Slats, stow))
    } else if name.ends_with("aileron") {
        // about 25 degrees either way, drooping 5 with the flaps (estimates)
        Anim::hinge2(Drive::new(Input::Aileron(s), 0.44), Drive::new(Input::Flaps, 0.09))
    } else if name.ends_with("droop panel") {
        // it only droops (12 degrees at full flap) to close the gap over the flap
        Anim::hinge(Drive::new(Input::Flaps, -0.21))
    } else if name.contains("spoiler") {
        Anim::hinge2(Drive::new(Input::Spoiler(s), stow), Drive::new(Input::Flaps, -0.21))
    } else if name.ends_with("elevator") {
        Anim::hinge(Drive::new(Input::Elevator, 0.45))
    } else if name == "rudder" {
        Anim::hinge(Drive::new(Input::Rudder, 0.52))
    } else if name.ends_with("reverser") {
        Anim::slide(Drive::new(Input::Reverser, stow), axis)
    } else if name.ends_with(" fan") {
        Anim::hinge(Drive::new(Input::Prop, -1.0))
    } else if name.ends_with(" leg") {
        Anim::hinge(Drive::new(Input::Gear, -stow).smooth(0.15, 0.85).offset(stow))
    } else if name.ends_with("main gear door") {
        // open for the wheels to pass, shut again behind them either way
        Anim::hinge(Drive::new(Input::Gear, -stow).pulse(0.0, 0.15, 0.88, 1.0).offset(stow))
    } else if name.ends_with("aft nose gear door") {
        // either side of the strut where it leaves the well: open before the
        // leg comes down, and open as long as it is down; shut once it is up
        Anim::hinge(Drive::new(Input::Gear, -stow).smooth(0.0, 0.15).offset(stow))
    } else if name.ends_with("nose gear door") {
        // the well's forward doors: open for the wheels to pass, shut again behind them
        Anim::hinge(Drive::new(Input::Gear, -stow).pulse(0.0, 0.15, 0.88, 1.0).offset(stow))
    } else if name == "nose fork" {
        // Compression is vertical wheel travel. Slide along the inclined oleo
        // while preserving that vertical displacement at the contact point.
        Anim::turn_slide(Drive::new(Input::Steer, 1.0), Drive::new(Input::Compress(0), 1.0), axis / axis.y)
    } else if name == "nose wheel" {
        Anim::hinge(Drive::new(Input::Wheel(0), -1.0))
    } else if name.ends_with("main oleo") {
        // up the leg as it takes the weight
        Anim::slide(Drive::new(Input::Compress(leg), 1.0), axis)
    } else if name.ends_with("main bogie") {
        // tilted rear axle down while the oleo is extended, level on the
        // ground; levelled by its pitch trimmer before the leg folds
        Anim::hinge2(Drive::new(Input::Compress(leg), -stow).smooth(0.0, 0.05).offset(stow), Drive::new(Input::Gear, stow).smooth(0.86, 0.98).offset(-stow))
    } else if name.ends_with("wheels") {
        Anim::hinge(Drive::new(Input::Wheel(leg), -1.0))
    } else {
        Anim::Fixed
    }
}

pub fn build() -> Model {
    let objs = fa18::load(include_bytes!("../../../assets/a350.bin.gz"), "a350");
    let mut b = Builder::default();
    let mut at: HashMap<&str, usize> = HashMap::new();
    for &(name, group, role, parent) in PIECES {
        let o = objs.get(name).unwrap_or_else(|| panic!("a350 model has no piece called {name:?}"));
        let k = b.add(name, group, o.mesh.clone(), anim(name, o.angle, o.axis), o.pivot, o.axis, parent.map(|p| at[p]));
        b.role(k, role);
        if name == "windshield" || name == "cabin windows" {
            b.pieces[k].glass = true;
        }
        at.insert(name, k);
    }
    bake_ao(&mut b.pieces, &AoBake { vox: 0.14, reach: 5.0, rays: 24, open: &|_, _| false });
    // The flight deck gets its own, finer bake, shut in by the nose section's
    // skin; the light comes in through the openings.
    let mut c = Builder::default();
    deck::build(&mut c);
    let n_deck = c.pieces.len();
    if n_deck > 0 {
        for name in ["nose section", "windshield frame"] {
            if let Some(k) = b.pieces.iter().position(|p| p.name == name) {
                let mut skin = b.pieces[k].mesh.clone();
                skin.i = skin.i.chunks(3).filter(|t| t.iter().all(|&i| { let z = skin.v[i as usize].pos[2]; z > RADOME_Z && z < DECK_Z + 0.05 })).flatten().copied().collect();
                c.fixed("skin (occluder)", G_ENGINE, skin);
            }
        }
        bake_ao(&mut c.pieces, &AoBake { vox: 0.02, reach: 1.6, rays: 32, open: &|_, _| false });
    }
    let off = b.pieces.len();
    for mut p in c.pieces.into_iter().take(n_deck) {
        p.parent = p.parent.map(|i| i + off);
        b.pieces.push(p);
    }
    Model::finish(b.pieces)
}

// ---------------------------------------------------------------- the gear (in step with a350.py)

/// The tyres meet the ground with the oleos fully extended 25 cm below it:
/// they settle that far under the aircraft's weight at rest (an estimate:
/// the AC's jacking figures give about 0.4 m (nose) and 0.7 m (main, with the
/// bogie's tilt) from static to unloaded).
const GROUND_Y: f64 = (-0.25 - CG_H) as f64;
/// Radii of the 1050x395R16 and 1400x530R23 tyres (m).
const NOSE_R: f64 = 0.525;
const MAIN_R: f64 = 0.70;
/// The nose axle 4.63 m behind the radome's tip; the main bogies' middles
/// 33.295 m, 5.30 m either side (the AC).
const NOSE_AXLE_Z: f64 = (4.63 - CG_D) as f64;
const MAIN_AXLE_Z: f64 = (33.295 - CG_D) as f64;
const MAIN_X: f64 = 5.30;

// The legs' springs, dampers, tyres and brakes (estimates: no oleo
// data is public). The mains sit 2.37 m behind the centre of gravity and the
// nose wheels 26.30 m ahead of it, so at the 220 t of `mass` the nose leg
// carries 8.3% of the weight (179 kN) and each main leg 0.99 MN: the springs
// give them the 25 cm of static compression the model is drawn with, damped
// at about 0.55 of critical. The design sink rate is 10 ft/s (3.05 m/s) at
// the landing weight (CS 25.473); a leg folds at about one and a half times
// that. Carbon brakes with anti-skid on all eight main wheels. (Linear
// springs: at MTOW they sit 0.30 m down, well inside the 0.55 m of travel;
// plane.rs checks it settles level at rest and lands from a flare without
// folding a leg.)
const fn main_leg(x: f64, name: &'static str, kick: f64) -> Leg {
    Leg {
        at: DVec3::new(x, GROUND_Y, MAIN_AXLE_Z),
        wheel_r: MAIN_R,
        travel: 0.55,
        k: 3.96e6,
        c: 6.9e5,
        nf_max: 9.0e6,
        steer: 0.0,
        brakes: true,
        mu: 0.8,
        roll_mu: 0.012,
        brake_mu: 0.5,
        fold_vn: 5.0,
        fold_kick: DVec3::new(0.3, 0.0, kick),
        name,
        // a four-wheel bogie of 1400x530R23 at 16.6 bar (241 psi, WV000;
        // docs/a350-airframe.md); anti-skid
        tyre: Tyre { wheels: 4, pressure: 1660.0, caster: 0.0, oleo: true, antiskid: true },
    }
}

/// Orivante and five fictional airline liveries. The artwork and UV layout live in assets/blender/a350_art.
pub const LIVERIES: &[Livery] = &[
    Livery { name: "Orivante", colours: [[0.0; 4]; 4], title: "", paint: None, swatch: [[0.004, 0.10, 0.11], [0.80, 0.24, 0.10]], still: include_bytes!("../../../assets/aircraft/liveries/a350_orivante.png") },
    Livery { name: "Borealis", colours: [[0.0; 4]; 4], title: "", paint: Some(&Paint { jpg: include_bytes!("../../../assets/a350_borealis.jpg"), views: 1, ..PAINT }), swatch: [[0.009, 0.048, 0.067], [0.178, 0.610, 0.474]], still: include_bytes!("../../../assets/aircraft/liveries/a350_borealis.png") },
    Livery { name: "Caldera", colours: [[0.0; 4]; 4], title: "", paint: Some(&Paint { jpg: include_bytes!("../../../assets/a350_caldera.jpg"), views: 1, ..PAINT }), swatch: [[0.296, 0.047, 0.026], [0.738, 0.296, 0.098]], still: include_bytes!("../../../assets/aircraft/liveries/a350_caldera.png") },
    Livery { name: "Pelagic", colours: [[0.0; 4]; 4], title: "", paint: Some(&Paint { jpg: include_bytes!("../../../assets/a350_pelagic.jpg"), views: 1, ..PAINT }), swatch: [[0.008, 0.054, 0.144], [0.051, 0.413, 0.503]], still: include_bytes!("../../../assets/aircraft/liveries/a350_pelagic.png") },
    Livery { name: "Sunbird", colours: [[0.0; 4]; 4], title: "", paint: Some(&Paint { jpg: include_bytes!("../../../assets/a350_sunbird.jpg"), views: 1, ..PAINT }), swatch: [[0.117, 0.012, 0.054], [0.855, 0.429, 0.053]], still: include_bytes!("../../../assets/aircraft/liveries/a350_sunbird.png") },
    Livery { name: "Glacier", colours: [[0.0; 4]; 4], title: "", paint: Some(&Paint { jpg: include_bytes!("../../../assets/a350_glacier.jpg"), views: 1, ..PAINT }), swatch: [[0.034, 0.076, 0.138], [0.309, 0.539, 0.708]], still: include_bytes!("../../../assets/aircraft/liveries/a350_glacier.png") },
];
const PAINT: Paint = Paint { jpg: include_bytes!("../../../assets/a350_paint.jpg"), views: 6, span: 66.0, length: 68.4, centre: [(CG_D - 33.4) as f64, (8.6 - CG_H) as f64], relief: 1.0, sheen: 0.0 };

/// Its normal law (see `Law`). Airbus fly-by-wire figures (the A320/A330
/// family's, shared by the A350 as far as public sources say; unverified
/// for the A350 itself): +2.5/-1 g clean, +2/0 g with slats or flaps out
/// (CS 25.337); α-prot and α-max at about 1.12 and 1.04 times the 1 g stall
/// speed (estimates: VLS is 1.23 times it); high-speed protection from VMO
/// + 6 kt / MMO + 0.01, full forward stick holding it under about VMO + 16
/// kt / MMO + 0.04; pitch +30/-15 degrees; roll rate 15 deg/s at full
/// stick, the bank held to 33 degrees, 67 at most (45 with a protection
/// engaged). CONF 1+F: lever 1 on the ground, the flaps retracting by
/// themselves at 210 kt, VFE 220 kt (unofficial: docs/a350-airframe.md 4).
pub static LAW: Law = Law {
    g_min: [-1.0, 0.0],
    g_flaps: 2.0,
    v_prot: 1.12,
    v_max: 1.04,
    hsp: [6.0 * KT, 16.0 * KT],
    hsp_g: 0.1,
    pitch_max: [0.5236, 0.2618],
    roll_rate: 0.2618,
    bank_hold: 0.5760,
    bank_max: [1.1694, 0.7854],
    auto_flap: Some(AutoFlap { notch: 1, flaps: ONE_F, retract: 210.0 * KT, vfe: 220.0 * KT }),
};
/// CONF 1+F's flaps, a fraction of full travel (see `flaps`).
const ONE_F: f64 = 0.41;

/// The surface-element rig (aero.rs), flown through the normal law (`LAW`,
/// `Plane::airbus_law`) by the flight control system's dynamic inversion.
/// Tail geometry from docs/a350-airframe.md 2 ([AC] 2-2-0): the tailplane
/// spans 18.79 m, 6.21 m chord on the centreline and 2.46 m at the tip,
/// its apex 9.62 m ahead of the tip's trailing edge (66.80 m from the nose):
/// a quarter-chord line from d = 58.73 m to 64.96 m, about 81.5 m², the
/// root at the tail cone's 6.76 m (by `hole`) rising to 7.75 m at the tip.
/// The fin stands 9.42 m above its root line (7.84 m up), 7.79 m chord at
/// the root and 3.04 m at the tip, its leading edge 9.09 m further aft at
/// the tip, the tip's trailing edge 66.61 m from the nose: a quarter-chord
/// line from d = 56.43 m to 64.33 m, about 51 m². Elevators about 30% of
/// the chord and the rudder 29%, full span; flaps (the ADHF inner and
/// outer) from the body's side to 20 m out, ailerons 20.1-29 m, seven
/// spoilers 3.2-19.5 m, about 0.9 m of chord (docs 2). Estimates: the
/// sections, the surfaces' travel (the A330's: elevators 30 up / 20 down,
/// rudder 30, ailerons 25, stabiliser 2 nose down to 14 nose up), the
/// aileron droop with the flaps (17 degrees), the slats' and flaps' extra
/// lift and the flaps' effective chord (fitted to the stall speeds and the
/// approach attitude in "The flight model") and the fuselage's share. The
/// flaps' travel is an effective 43 degrees for the real 35: the strips
/// model a plain flap, whose lift falls off past some 30 degrees, and the
/// ADHF are slotted; the flaps are drawn at `SPEC.flaps`' angles.
pub static RIG: crate::aero::Rig = crate::aero::Rig {
    // a supercritical section: aft-loaded (nose-down cm0)
    wing_foil: crate::aero::Foil2d { cl_a: 6.0, a0: -0.023, cl_max: 1.33, cd0: 0.0055, cm0: -0.04 },
    wing_strips: 14,
    // k_ind 0.0395, e 0.85 at the real aspect ratio of 9.49 (see `SPEC`):
    // the strips run only to the winglets' blend (`span`, 59 m in all
    // against 64.75), an aspect ratio of 7.88, so the winglets' share comes
    // in as an efficiency on that span past 1
    oswald: 1.02,
    flap: crate::aero::Ctrl { span: [3.1, 20.0], chord: 0.33, travel: [0.0, 0.7505] },
    flap_dcl_max: 1.1,
    aileron_chord: 0.23,
    aileron_travel: [0.4363, 0.4363],
    aileron_droop: 0.2967,
    spoiler: crate::aero::Ctrl { span: [3.2, 19.5], chord: 0.13, travel: [0.0, 0.8727] },
    roll_spoiler: 0.6,
    slat_dcl_max: 0.25,
    htail: crate::aero::Planform { root: DVec3::new(0.0, by(6.76) as f64, bz(58.73) as f64), tip: DVec3::new(9.395, by(7.75) as f64, bz(64.96) as f64), chord: [6.21, 2.46], incidence: [0.0, 0.0] },
    elevator: crate::aero::Ctrl { span: [1.3, 9.2], chord: 0.30, travel: [0.5236, 0.3491] },
    trim: [0.0349, 0.2443],
    trim_stab: true,
    fin: crate::aero::Planform { root: DVec3::new(0.0, by(7.84) as f64, bz(56.43) as f64), tip: DVec3::new(0.0, by(17.26) as f64, bz(64.33) as f64), chord: [7.79, 3.04], incidence: [0.0, 0.0] },
    rudder: crate::aero::Ctrl { span: [0.26, 9.11], chord: 0.29, travel: [0.5236, 0.5236] },
    fuse: crate::aero::Fuse { cm_a: 0.6, cn_b: -0.10, cl_b: 0.0, cy_b: -0.3, cl_a: 0.0 },
    // The normal law (`LAW`) commands the load and the roll rate (taking
    // over from the stick after lift-off); the pedals command sideslip with
    // the yaw damped (turn coordination); the flare is flown on angle of
    // attack, from what it was at 50 ft (`flare_alpha` at full stick, an
    // estimate), in place of the real flare law's pitch attitude. `alpha_max`
    // is only the floor's reference: `LAW` sets the ceiling.
    fcs: crate::aero::Fcs { g_law: true, alpha_max: 0.22, roll_rate: 0.2618, beta_cmd: 0.1396, flare_alpha: 0.12, ..crate::aero::Fcs::NONE },
    ..crate::aero::Rig::BASE
};

pub static SPEC: Spec = Spec {
    id: 12,
    rig: Some(&RIG),
    name: "Airbus A350-900",
    keys: &["a350", "a359", "a350-900", "airbus"],
    blurb: "Long-range twin-aisle airliner, 220 t. Mach 0.85 cruise at 35-43,000 ft; fly-by-wire, slats and flaps 1/2/3/FULL, about 140 kt approach. / speedbrake, Z reversers, canopy key: door 1L.",
    origin: None,
    ext: None,
    still: include_bytes!("../../../assets/aircraft/a350.png"),
    // (GUIDE_SPAN, GUIDE_LEN, GUIDE_Y, GUIDE_Z in a350.py)
    paint: Some(PAINT),
    build,
    // Estimates of how its empty mass (about 140 t) divides; each wing with its engine (7.3 t bare) and nacelle.
    groups: [("fuselage", 56_000.0), ("tail", 6_000.0), ("left wing", 31_500.0), ("right wing", 31_500.0), ("flight deck", 4_000.0), ("radome", 250.0), ("gear", 11_000.0)],
    span: W_X1,
    wing_sect,
    fuse,
    aileron: [20.10, 29.00],
    tank: [3.0, 27.0],
    tail: Tail {
        fin_y0: by(7.84),
        fin_h: 17.26 - 7.84,
        rudder_y0: by(8.10),
        rudder_h: 16.95 - 8.10,
        stab_root: 1.30,
        elev_root: 1.30,
        break_z: [bz(55.0), bz(58.0)],
        fin_base: DVec3::new(0.0, by(7.84) as f64, bz(58.4) as f64),
        fin_tip: DVec3::new(0.0, by(17.26) as f64, bz(65.1) as f64),
        stab_tip: DVec3::new(9.395, by(7.75) as f64, bz(65.6) as f64),
    },
    eye: EYE,
    eye2: None,
    sees_inside: deck::sees_inside,
    hotspots: &[],
    contacts: &[
        ([0.0, by(4.02) as f64, bz(0.0) as f64], Part::Nose),
        ([0.0, by(3.13) as f64, bz(1.0) as f64], Part::Nose),
        ([0.0, by(6.06) as f64, bz(2.0) as f64], Part::Nose),
        ([-1.38, by(4.35) as f64, bz(2.0) as f64], Part::Nose),
        ([1.38, by(4.35) as f64, bz(2.0) as f64], Part::Nose),
        ([0.0, by(2.44) as f64, bz(5.0) as f64], Part::Belly),
        ([0.0, by(2.40) as f64, bz(15.0) as f64], Part::Belly),
        ([0.0, by(1.96) as f64, bz(31.0) as f64], Part::Belly),
        ([0.0, by(2.40) as f64, bz(44.0) as f64], Part::Belly),
        ([-2.98, by(5.39) as f64, bz(10.0) as f64], Part::Side),
        ([2.98, by(5.39) as f64, bz(10.0) as f64], Part::Side),
        ([-2.98, by(5.39) as f64, bz(30.0) as f64], Part::Side),
        ([2.98, by(5.39) as f64, bz(30.0) as f64], Part::Side),
        ([-2.91, by(5.60) as f64, bz(50.0) as f64], Part::Side),
        ([2.91, by(5.60) as f64, bz(50.0) as f64], Part::Side),
        ([0.0, by(8.49) as f64, bz(10.0) as f64], Part::Roof),
        ([0.0, by(8.49) as f64, bz(30.0) as f64], Part::Roof),
        ([0.0, by(8.49) as f64, bz(50.0) as f64], Part::Roof),
        // the nacelles: under their intakes, and under their bypass exits
        ([-10.50, by(0.76) as f64, bz(23.0) as f64], Part::Pod(0)),
        ([10.50, by(0.76) as f64, bz(23.0) as f64], Part::Pod(1)),
        ([-10.50, by(1.10) as f64, bz(27.9) as f64], Part::Pod(0)),
        ([10.50, by(1.10) as f64, bz(27.9) as f64], Part::Pod(1)),
    ],
    // under the tail cone, back to the APU's exhaust: with the oleos
    // extended it meets the runway at about 10 degrees nose up
    tail_pts: &[[0.0, by(2.45) as f64, bz(46.0) as f64], [0.0, by(2.87) as f64, bz(50.0) as f64], [0.0, by(3.72) as f64, bz(54.0) as f64], [0.0, by(4.66) as f64, bz(58.0) as f64], [0.0, by(6.14) as f64, bz(64.0) as f64]],
    wing_st: [4.0 / W_X1, 10.0 / W_X1, 16.0 / W_X1, 22.0 / W_X1, 28.5 / W_X1],
    hard: [
        DVec3::new(0.0, by(4.02) as f64, bz(0.0) as f64),
        DVec3::new(-32.375, by(9.45) as f64, bz(46.0) as f64),
        DVec3::new(32.375, by(9.45) as f64, bz(46.0) as f64),
        DVec3::new(0.0, by(6.70) as f64, bz(65.26) as f64),
        DVec3::new(0.0, by(17.26) as f64, bz(65.0) as f64),
        DVec3::new(0.0, by(1.96) as f64, bz(31.0) as f64),
        DVec3::new(10.50, by(0.76) as f64, bz(24.4) as f64),
    ],
    gear: &[
        // (estimates, as the main legs': see `main_leg`)
        Leg {
            at: DVec3::new(0.0, GROUND_Y, NOSE_AXLE_Z),
            wheel_r: NOSE_R,
            travel: 0.45,
            k: 7.1e5,
            c: 1.24e5,
            nf_max: 1.6e6,
            steer: 1.0,
            brakes: false,
            mu: 0.8,
            roll_mu: 0.013,
            brake_mu: 0.0,
            fold_vn: 4.0,
            fold_kick: DVec3::new(-0.4, 0.0, 0.0),
            name: "NOSE GEAR",
            // twin 1050x395R16 at 12.2 bar (177 psi; docs/a350-airframe.md)
            tyre: Tyre { wheels: 2, pressure: 1220.0, caster: 0.0, oleo: true, antiskid: true },
        },
        main_leg(-MAIN_X, "LEFT MAIN GEAR", 0.3),
        main_leg(MAIN_X, "RIGHT MAIN GEAR", -0.3),
    ],
    // The airframe sliding on the ground: the 747's scaled by mass (an estimate).
    hull: Hull { k: 1.2e7, c: 1.8e6, nf_max: 2.4e7, drag: 6.0e5 },
    hole: Hole { fus: [2.98, 3.05, by(5.45), 2.5], wing: [by(W_H0), 0.12, 0.70, 0.10], stab: [by(6.76), 0.30, 9.40], fin: [by(7.84), 9.42, 0.37, 0.14], pods: [[10.50, by(2.75), 2.0], [0.0; 3]] },
    // ---- mass, balance and aerodynamics (docs/a350-airframe.md; the doc
    // comment's "The flight model" for the targets and results).
    // A typical 140 t operating weight, 25 t of passengers and bags and half
    // its fuel; full, it is at about its 268 t MTOW (WV000).
    mass: 220_262.0,
    // 140,795 l at 0.785 kg/l (TCDS). The two Trent XWB-84s burn 0.291 kg/s
    // each idling (ICAO emissions databank, UID 01P18RR124); the full-thrust
    // figure is 7.1 kg/s for both, not the databank's 5.64 at take-off, so
    // that the burn, linear in thrust here, matches a cruise TSFC of about
    // 0.478 lb/lbf/h (see "The flight model"); the third figure is the
    // game's arcade boost (8% more thrust), not a real rating.
    fuel_kg: 110_523.0,
    fuel_flow: [0.582, 7.1, 7.67],
    // MZFW 192 t less the 140 t operating weight: 52 t at most. Its centroid
    // half a metre aft of the reference CG (estimate).
    payload: [25_000.0, 52_000.0, 0.5],
    // MAC 9.1 m (derived from the AC's gear loads). The CG range: about
    // 17.5-42% at light weights, 23-38% at MRW (the AC's cases); the
    // reference 27%.
    mac: 9.1,
    cg: [0.27, 0.18, 0.40],
    fuel_arm: 0.3,
    // Pitch, yaw, roll: estimates at about 215 t (docs/a350-airframe.md 2).
    inertia: DVec3::new(3.05e7, 4.6e7, 1.8e7),
    wing_area: 442.0,
    b: 64.75,
    // CLα 5.2 per radian (DATCOM-like, with the fuselage); CL 0.26 at no
    // angle of attack (2 deg in the cruise); CD0 0.016; k = 1 / (pi A e)
    // with A 9.49, e 0.85; the flaps' lift fitted to Vapp at 2.5-3 deg nose
    // up and VS1g FULL (estimates).
    cl0: 0.26,
    cl_a: 5.2,
    cd0: 0.0160,
    k_ind: 0.0395,
    cd_gear: 0.015,
    cd_flap: [0.025, 0.040],
    flap_cl: 0.69,
    // CLmax 1.45 clean (VS1g 140 kt at 207 t), 1.67 CONF 1, 1.95 1+F (137
    // kt at 268 t), 2.35 FULL (110 kt at 207 t, from Vapp 140 kt); the drag
    // rise from about Mach 0.88 (estimates).
    stall_alpha: 0.229,
    stall_flap: 0.0,
    stall_slat: 0.042,
    alpha_trim: 0.22,
    mcrit: 0.80,
    cd_wave: 0.0,
    spoiler_cd: 0.06,
    spoiler_cl: 0.45,
    chute: None,
    canopy_q: None,
    // The flap lever: 0, 1 (CONF 1, slats only; CONF 1+F: see `LAW`), 2, 3,
    // FULL, set by the lift each gives (see "The flight model"); VFE
    // 255/212/195/186 KCAS (1+F's 220 in `LAW`), unofficial:
    // docs/a350-airframe.md 4.
    flaps: &[0.0, 0.0, 19.0, 25.0, 35.0],
    vfe: &[1e9, 255.0 * KT, 212.0 * KT, 195.0 * KT, 186.0 * KT],
    flap_rate: 1.0 / 25.0,
    slats_at: 1,
    lever: None,
    gear_rate: 1.0 / 10.0,
    // (hydraulic: the engine-driven pumps and the electric ones off the generators)
    electric_actuators: false,
    // VMO 340 KCAS, MMO 0.89 (consistent secondary sources). Flutter 15% past
    // a dive speed of about VMO + 50 kt (an estimate).
    vne: 340.0 * KT,
    mmo: 0.89,
    flutter_v: 450.0 * KT,
    inlet_mach: 0.0,
    dry_mach: 0.0,
    // Limit load 2.5 g, ultimate 3.75 g (CS 25.337).
    g_limit: 2.6,
    g_break: 3.8,
    // Fly-by-wire normal law: the side-stick asks for no more than 2.5 g
    // clean (its other protections: `LAW`).
    fbw_g: 2.5,
    steer_max: 1.2,
    steer_fade: 12.0,
    // Two Trent XWB-84s, 374.5 kN (84,200 lbf) each (EASA TCDS E.111); 100% N1
    // is 2,700 rpm. Idle (21% N1, 3.5% thrust), spool rates (CS 25.119:
    // go-around thrust within 8 s; 6.4 s), reverser effect (30%) and the
    // thrust lapse (fitted to the climb and the ceiling) are estimates. Their bypass
    // exits are 27.9 m behind the radome's tip, the core nozzles 29.3 m.
    engine: Engine::Fan(Fan { n: 2, thrust: 374_500.0, idle: 0.21, idle_thrust: 0.035, n1_rpm: 2_700.0, spool_up: 0.55, spool_down: 0.5, reverse: 0.30, reverser_time: 2.5, boost: 1.08, mach_lapse: [0.74, 0.30], nozzle_z: bz(29.3) as f64 }),
    // The 747's, a little crisper in roll (no outboard-aileron lockout),
    // little adverse yaw (the fly-by-wire coordinates the turn); in the air
    // the normal law (`LAW`) flies pitch and roll on top of these.
    handling: Handling {
        q_ref: 11_000.0,
        a_max: 1.6,
        damp_v: 68.0,
        ad_min: 0.3,
        ad_max: 1.6,
        pitch_k: 3.0,
        pitch_k_lost: 1.0,
        pitch_ctl: 0.28,
        alpha_ctl: 0.2,
        pitch_d: 5.5,
        roll_ctl: 0.65,
        roll_d: 2.75,
        roll_beta: 0.25,
        roll_clean: 0.8,
        yaw_ctl: 0.18,
        yaw_beta: 1.2,
        yaw_d: 2.5,
        dihedral: 0.08,
        adverse: 0.05,
        stall_pitch: 0.3,
        stall_drop: 0.5,
        stall_yaw: 0.8,
    },
    cruise: 128.6,
    // Vapp at `mass` with FULL: 140 kt at 207 t (the AC), 144 kt at 220 t.
    approach: (74.0, 4),
    cam_dist: 85.0,
    shadow_r: 38.0,
    rotor: None,
    floats: false,
    // (The 747's turbofans' voice for now.)
    sound: Sound::Jet,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_builds_whole() {
        let m = build();
        let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        for p in &m.pieces {
            assert!(p.mesh.v.iter().all(|v| v.pos.iter().chain(v.nrm.iter()).all(|x| x.is_finite())), "{} has NaNs", p.name);
            assert!(!p.mesh.i.is_empty(), "{} is empty", p.name);
            for v in &p.mesh.v {
                lo = lo.min(Vec3::from(v.pos));
                hi = hi.max(Vec3::from(v.pos));
            }
        }
        // 66.80 m long (to the tailplane's tips; their static wicks reach a
        // little further), 64.75 m across the winglets, 17.26 m tall at rest.
        let (len, span, top) = (hi.z - lo.z, hi.x - lo.x, hi.y + CG_H);
        println!("{} pieces, length {len:.2} m, span {span:.2} m, height {top:.2} m", m.pieces.len());
        assert!((len - 66.80).abs() < 0.25, "{len}");
        assert!((span - 64.75).abs() < 0.15, "{span}");
        assert!((top - 17.26).abs() < 0.1, "{top}");
        // The wing in the flight and damage models is the one drawn: its area
        // to the winglets' roots, with the root's extension, a little over
        // the 442 m² reference.
        let n = 2000;
        let dx = W_X1 / n as f32;
        let (mut area, mut c2) = (0.0, 0.0);
        for i in 0..n {
            let c = wing_sect((i as f32 + 0.5) * dx).c;
            area += 2.0 * c * dx;
            c2 += 2.0 * c * c * dx;
        }
        println!("wing area {area:.1} m², mean chord {:.2} m", c2 / area);
        assert!(area > 440.0 && area < 455.0, "{area}");
    }

    #[test]
    fn fuselage_titles_use_separate_uv_islands() {
        let objs = fa18::load(include_bytes!("../../../assets/a350.bin.gz"), "a350");
        let mut counts = [0; 2];
        for vertex in &objs["fuselage"].mesh.v {
            let [x, y, z] = vertex.pos;
            let station = z + CG_D;
            if x.abs() < 1.0 || !(8.0..18.0).contains(&station) || vertex.mat[1] != 17.0 {
                continue;
            }
            let right = x > 0.0;
            let u = 60.0 + 59.0 * if right { 67.0 - station } else { station };
            let v = if right { 720.0 } else { 64.0 } + (9.0 - y - CG_H) * 59.0;
            assert!((vertex.uv[0] * 4096.0 - u).abs() < 0.01);
            assert!((vertex.uv[1] * 4096.0 - v).abs() < 0.01);
            counts[right as usize] += 1;
        }
        assert!(counts.iter().all(|&count| count > 0));
    }

    #[test]
    fn gear_stows_inside_the_skin() {
        let m = build();
        let mut p = crate::plane::Plane::spawn(&SPEC, 0.6, -2.1, 1000.0, 0.0, 120.0);
        p.gear = 0.0;
        let pose = p.pose(&m.pieces);
        let wheels: Vec<usize> = m.pieces.iter().enumerate().filter(|(_, pc)| matches!(pc.role, Role::Gear(_)) && (pc.name.ends_with(" wheel") || pc.name.ends_with(" wheels"))).map(|(i, _)| i).collect();
        assert_eq!(wheels.len(), 5);
        for (i, pc) in wheels.into_iter().map(|i| (i, &m.pieces[i])) {
            let c = pose[i].transform_point3(pc.pivot);
            println!("{} stowed at {c:?}, {:.2} m inside the skin", pc.name, skin_depth(c));
            assert!(skin_depth(c) > 0.3, "{} sticks out: {c:?}", pc.name);
        }
    }

    #[test]
    fn nose_fork_compresses_along_the_strut() {
        let m = build();
        let i = m.pieces.iter().position(|p| p.name == "nose fork").unwrap();
        let fork = &m.pieces[i];
        let mut p = crate::plane::Plane::spawn(&SPEC, 0.6, -2.1, 1000.0, 0.0, 120.0);
        p.gear = 1.0;
        p.compress[0] = 0.0;
        let unloaded = p.pose(&m.pieces)[i].transform_point3(fork.pivot);
        p.compress[0] = 0.25;
        let travel = p.pose(&m.pieces)[i].transform_point3(fork.pivot) - unloaded;
        assert!((travel.y - 0.25).abs() < 1e-5);
        assert!(travel.cross(fork.axis).length() < 1e-5);
    }

    /// The exterior lips are 26 mm wide. The A-post must still show between
    /// them all the way up to the rounded shoulders of the panes.
    #[test]
    fn windshield_and_side_window_leave_a_continuous_post() {
        let front = windshield_outline(1.0);
        let side = side_window_outline(1.0, 0);
        for cm in 600..=660 {
            let y = by(cm as f32 / 100.0);
            let crossings = |ring: &[Vec3]| -> Vec<f32> {
                ring.iter().zip(ring.iter().cycle().skip(1)).filter_map(|(a, b)| {
                    ((a.y > y) != (b.y > y)).then(|| lerpf(a.x, b.x, (y - a.y) / (b.y - a.y)))
                }).collect()
            };
            let outer = crossings(&front).into_iter().reduce(f32::max).unwrap();
            let inner = crossings(&side).into_iter().reduce(f32::min).unwrap();
            assert!((0.06..0.14).contains(&(inner - outer)), "post at {cm} cm: {} m", inner - outer);
        }
    }

    /// The glazing outlines lie on the skin and are where the pilot looks out.
    #[test]
    fn glazing_is_on_the_skin_and_in_view() {
        for s in [-1.0, 1.0] {
            for q in windshield_outline(s).iter().chain(side_window_outline(s, 0).iter()).chain(side_window_outline(s, 1).iter()) {
                assert!(skin_depth(*q).abs() < 0.01, "{q:?}");
            }
        }
        let hit = |d: Vec3| {
            let d = d.normalize();
            let mut t = 0.0;
            while skin_depth(EYE + d * t) > 0.0 {
                t += 0.005;
            }
            EYE + d * t
        };
        for (what, d, open) in [("ahead, level", Vec3::new(0.0, 0.0, -1.0), true), ("ahead, 15 degrees down", Vec3::new(0.0, -0.27, -1.0), true),
                                ("left", Vec3::new(-1.0, 0.0, 0.0), true), ("left, 30 degrees up", Vec3::new(-1.0, 0.58, 0.0), true), ("left, 12 degrees down", Vec3::new(-1.0, -0.21, 0.0), true),
                                ("right, past the other seat", Vec3::new(1.0, -0.05, -0.6), true), ("up", Vec3::new(0.0, 1.0, 0.0), false), ("down", Vec3::new(0.0, -1.0, -0.2), false)] {
            let q = hit(d);
            println!("{what}: the skin at d {:.2} h {:.2} x {:.2}", q.z + CG_D, q.y + CG_H, q.x);
            assert_eq!(in_glazing(q), open, "{what}: {q:?}");
        }
        // The windshield's sill seen from the eye, straight ahead: about 20 degrees down (the AC).
        let sill = (0..400).map(|k| k as f32 * 0.1).find(|a| !in_glazing(hit(Vec3::new(0.0, -a.to_radians().tan(), -1.0)))).unwrap();
        println!("the windshield's sill is {sill:.1} degrees below the eye, straight ahead");
        assert!(sill > 19.0 && sill < 24.0, "{sill}");
        assert!(skin_depth(EYE) > 0.4);
    }
}
