//! The A380-841's dimensional contract: every position, outline and
//! envelope the exterior, the flight deck, the flight model and the paint
//! share. The other files build to these numbers; change one here only
//! knowing that the others were built to it (the tests at the bottom check
//! the facts that keep them consistent).
//!
//! # Frame
//!
//! Body frame: +X right, +Y up, -Z forward. The origin is the reference
//! centre of gravity: at `CG_MAC` (37%) of the mean aerodynamic chord, `ZN`
//! behind the nose tip, and `YG` above the ground with the aircraft at rest
//! on its gear. Drawings are read as `d`, the distance back from the nose
//! tip, and `h`, the height above the ground: `bz(d)` and `by(h)` turn them
//! into body z and y. Heights are Airbus's at the maximum ramp weight with
//! the forward CG (AC p37), the one loading for which the AC gives the full
//! set; the static attitude at lighter weights sits 0.1-0.4 m higher.
//!
//! # Sources (fetched 2026-11; [pub] published, [der] derived by scaling a
//! published drawing, [sec] secondary source, [est] estimate)
//!
//! - [AC] Airbus, *A380 Aircraft Characteristics - Airport and Maintenance
//!   Planning*, rev. Dec 01/25,
//!   https://www.aircraft.airbus.com/sites/default/files/2025-12/AC_A380_20251201.pdf
//!   (PDF page numbers): general dimensions p34-35, ground clearances p37
//!   (MRW forward CG / 300 t), doors p56-61, gear p71, gear footprint
//!   p287-288, cockpit visibility p151, nacelle p112, weights p30-31,
//!   high-lift numbering p38-43.
//! - [TCDS] EASA.A.110 issue 17 (A380),
//!   https://www.easa.europa.eu/en/downloads/7309/en ; [E012] EASA.E.012
//!   issue 12 (Trent 900), https://www.easa.europa.eu/en/downloads/7779/en .
//! - [ICAS] van den Bossche, *The A380 Flight Control EHAs*, ICAS 2006,
//!   https://icas.org/ICAS_ARCHIVE/ICAS2006/PAPERS/048.PDF ; [AFC] Airbus,
//!   *A380 Flight Controls* (2007),
//!   https://www.fzt.haw-hamburg.de/pers/Scholz/dglr/hh/text_2007_09_27_A380_Flight_Controls.pdf ;
//!   [ALG] Airbus UK, *A380 Landing Gear* (2008),
//!   https://www.fzt.haw-hamburg.de/pers/Scholz/dglr/hh/text_2008_06_05_LandingGear.pdf
//! - [WP] https://en.wikipedia.org/wiki/Airbus_A380 ; [FBW] the FlyByWire
//!   A380X community model's flight_model.cfg (https://github.com/flybywiresim/aircraft),
//!   used only where nothing better was found.
//!
//! Figures:
//! - Length 72.73 m (side view; 72.57 m in plan, to the tailplane tips),
//!   span 79.75 m, fuselage 7.14 m wide, 8.41 m high forward (8.56 m with
//!   the belly fairing) [pub AC p34]. Height 24.17 m at MRW forward CG
//!   (24.27 m at 300 t) [pub AC p37]; the often-quoted 24.09 m is not in the
//!   current AC.
//! - Wing: gross area 845 m² [sec WP; not in AC or TCDS], 1/4-chord sweep
//!   33.5° [sec WP], MAC 12.30 m [sec, Flightglobal via
//!   https://www.fzt.haw-hamburg.de/pers/Scholz/arbeiten/TextMcDavid.pdf ].
//!   Chord 17.67 m at the side of the body (y 3.57 m), its leading edge
//!   19.21 m from the nose [pub chord, der LE]; tip chord 3.98 m, tip LE
//!   46.97 m [pub AC p35]; the trailing-edge kink at y 14.5 m [der], LE
//!   there 28.5 m [der]. The kink chord, 11.70 m, is the one that gives
//!   exactly 845 m² with a constant chord across the body (the drawing
//!   reads 11.6 ± 0.15 m): its MAC is 12.28 m, LEMAC 28.86 m (published
//!   12.30 m; the LEMAC is not published) [der]. Dihedral: a gull, steep at
//!   the root and nearly flat outboard as the wing stands at MRW, fitted to
//!   the AC's ground clearances of the high-lift devices and controls
//!   (p37-43) [der] (the FBW model's 5.6° straight dihedral is not used);
//!   thickness, twist and incidence are NOT published [est].
//! - High lift and controls: per side 3 flaps, 3 ailerons, 8 spoilers
//!   (1 inboard), 2 droop noses inboard and 6 slats [pub ICAS, AFC, AC p38].
//!   Their span stations are not given as numbers: they are read off the
//!   vector lines of the AC plan view (p35) [der, ±0.1 m]; flap-track
//!   fairings at y 9.36, 13.49, 17.65, 21.87, 25.97 m [pub AC p35]. Flap
//!   32° and slat 23° at FULL [FBW].
//! - Engines: inlet lips at y ±14.80 m, 22.23 m from the nose, and ±25.70 m,
//!   29.94 m [pub AC p34-35]; nacelle 3.88 m wide, 3.90 m high, 8.39 m from
//!   the lip to the plug's tip (1.63 + 2.18 + 2.39 + 2.19 m) [pub AC p112];
//!   ground clearance 1.05 m inboard, 1.90 m outboard at MRW [pub AC p37].
//!   Trent 970-84 fan 2.95 m, 334.29 kN take-off [pub E012]. Reversers on
//!   the inboard engines only [pub AC p112].
//! - Tail: tailplane span 30.37 m, tip chord 3.72 m (LE 68.85 m), root LE
//!   57.28 m [pub/der AC p34-35]; root TE (67.06 m) set for about 205 m²
//!   [est: 205.6 m² is quoted but unverified]. Fin: root chord 14.08 m
//!   (LE 53.94 m) and tip chord 4.4 m (LE 66.00 m) 14.59 m apart [pub/der
//!   AC p34-35]. Two rudders (upper, lower), two elevators a side [pub ICAS].
//! - Gear [pub AC p71, p287-288]: nose axle 4.97 m from the nose, wing gear
//!   bogie centre 33.58 m (wheelbase 28.605 m), body gear middle axle 36.85 m;
//!   track 12.456 m (wing gear centres; 14.34 m over the tyres) and 5.264 m
//!   (body); axles 1.70 m apart; wheels 1.05 m (nose), 1.35 m (wing), 1.53 m
//!   (body) apart; tyres 1270x455R22 (nose) and 1400x530R23. Retraction: nose
//!   forward, wing gear sideways inboard, body gear aft [pub AC p71]. Pivots,
//!   stowed positions, wells and oleo squat are estimates.
//! - Doors [pub AC p56]: M1 6.32, M2 16.50, M3 32.68, M4 44.74, M5 53.63 m;
//!   U1 20.94, U2 40.30, U3 49.19 m (taken as the door centres); openings
//!   1.07 x 1.90 m. Sills: main deck 5.10-5.20 m, upper deck 7.87-7.94 m at
//!   MRW [pub AC p37]. Cargo doors (right): forward 11.73, aft 48.07, bulk
//!   51.09 m (reference point on the door unclear: taken as centres) [pub];
//!   forward 3.11 x 1.75 m [pub], aft 2.79 m wide [der], bulk [est].
//! - Flight deck: the pilot's eye 7.17 m above the ground, 2.92 m aft of the
//!   nose tip, 0.53 m either side of the centreline; 19.5° down over the
//!   nose [pub AC p151]. The flight deck is on its own level between the
//!   main and upper decks [sec]; its floor height, the panel, glareshield,
//!   pedestal and overhead envelope are ESTIMATES built round that eye. Six
//!   windows: two windshields and two side windows a side, their outlines
//!   read off the AC's side and plan views (p34-35) and photographs and
//!   fitted to the published sight lines [der/est, see `WINDOWS`]; which
//!   open was not verified.
//! - Nose and tail profiles: radome tip 4.74 m, fuselage bottom 2.34 m at
//!   the nose, top 10.75 m forward and 10.83 m aft, belly fairing 1.66 m
//!   [pub AC p37]; the nose's half widths and its crown aft of the flight
//!   deck from the AC's plan and side views (p34-35) [der]; the crown over
//!   the flight deck, the nose's bottom and the tail cone are estimates from
//!   the AC's side view and photographs (see `FUSE`).
#![allow(clippy::excessive_precision)]
use crate::airframe::{sd_poly, Foil, Sect};
use glam::{Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI};

// ---------------------------------------------------------------- frame

/// Where the reference CG sits on the MAC: 37%, inside the AC's ranges
/// (37.8-41% at MRW, 29-44% at 300 t) [est: a mid-weight cruise CG].
pub const CG_MAC: f32 = 0.37;
/// Nose tip to the reference centre of gravity (LEMAC + 37% of the MAC),
/// and the ground to it [est: a loaded double-deck airliner's CG, between
/// the main deck floor (5.15 m) and the wing box].
pub const ZN: f32 = 33.415;
pub const YG: f32 = 5.60;
/// Body z and y from drawing distance-from-nose and height-above-ground.
pub const fn bz(d: f32) -> f32 {
    d - ZN
}
pub const fn by(h: f32) -> f32 {
    h - YG
}

/// Headline dimensions (m): length nose to tail cone [pub], span [pub],
/// height to the fin tip at MRW [pub].
#[cfg_attr(not(test), allow(dead_code))] // (a sourced figure the tests check the drawing against)
pub const LENGTH: f32 = 72.73;
pub const B: f32 = 79.75;
pub const HEIGHT: f32 = 24.17;
/// Gross wing area (m²) [sec], mean aerodynamic chord (m) [sec], quarter-chord sweep [sec].
pub const WING_AREA: f32 = 845.0;
pub const MAC: f32 = 12.30;
#[cfg_attr(not(test), allow(dead_code))] // (a sourced figure the tests check the planform against)
pub const SWEEP_QC_DEG: f32 = 33.5;

// ---------------------------------------------------------------- fuselage

/// Fuselage sections: distance from the nose, half width, top, height of the
/// widest point, bottom (heights above the ground), squareness of the upper
/// and the lower half (2 an ellipse, more squarer). The ovoid double-deck
/// section: 7.14 m wide, 2.34 to 10.75 m forward (8.41 m) [pub], widest
/// 6.45 m up (about a metre over the main deck floor) [est], the upper lobe
/// squarer (2.5) than the lower (2.2) [est] so the upper deck keeps its
/// 5.8 m cabin. The nose: the radome's tip at 4.74 m [pub]. Its half
/// width (the plan view's outline) and its crown (the side view's) from
/// 4.8 m aft are read off the AC's general drawings (p34-35: their vector
/// outlines measured at 10.60 px/m, the side view's heights scaled to the
/// published 8.41 m depth and levelled to the published radome tip) [der,
/// ±0.05 m]: the nose is slender in plan (1.93 m half width 2.2 m back,
/// 2.68 m at 4.8 m) and its forehead rises in one smooth curve to the
/// crown. Over the flight deck (1.3-3.8 m) the crown is
/// [est]: the drawing's line, which is schematic there, puts the overhead
/// panel outside the skin and the windshield's foot ahead of the published
/// 19.5° sight line, so it is lowered under the windshield and raised over
/// it, the windshield rising more steeply than the radome ahead of it and
/// the forehead above it (as photographs show). The upper lobe is rounder
/// towards the nose (squareness 2.0 at the radome to the cabin's 2.5), so
/// the side windows sit on the nose's shoulder rather than on a flat wall
/// under a flat roof. Height of the widest point, the bottom and the lower
/// lobe [est]. The constant section runs 15 to 48 m, the crown rising from
/// 10.75 to 10.83 m (the static attitude at MRW [pub]). The tail cone
/// sweeps up to the APU's exhaust at 72.73 m [est].
#[rustfmt::skip]
const FUSE: [[f32; 7]; 34] = [
    [0.00, 0.05, 4.80, 4.74, 4.68, 2.0, 2.0],
    [0.15, 0.56, 5.24, 4.76, 4.25, 2.0, 2.0],
    [0.40, 0.88, 5.62, 4.82, 3.85, 2.05, 2.0],
    [0.80, 1.22, 6.05, 4.95, 3.42, 2.1, 2.0],
    [1.30, 1.53, 6.43, 5.10, 3.07, 2.15, 2.0],
    [1.70, 1.73, 6.70, 5.22, 2.90, 2.2, 2.0],
    [1.90, 1.81, 6.88, 5.30, 2.82, 2.2, 2.0],
    [2.20, 1.93, 7.28, 5.38, 2.73, 2.25, 2.0],
    [2.50, 2.04, 7.70, 5.47, 2.66, 2.25, 2.05],
    [2.80, 2.15, 7.98, 5.56, 2.60, 2.3, 2.05],
    [3.20, 2.27, 8.26, 5.68, 2.54, 2.3, 2.1],
    [3.80, 2.44, 8.60, 5.85, 2.47, 2.35, 2.1],
    [4.80, 2.68, 9.12, 6.05, 2.41, 2.4, 2.15],
    [6.20, 2.95, 9.66, 6.24, 2.37, 2.45, 2.2],
    [8.00, 3.21, 10.10, 6.37, 2.35, 2.5, 2.2],
    [10.00, 3.41, 10.44, 6.43, 2.34, 2.5, 2.2],
    [12.00, 3.53, 10.66, 6.45, 2.34, 2.5, 2.2],
    [14.00, 3.57, 10.74, 6.45, 2.34, 2.5, 2.2],
    [15.00, 3.57, 10.75, 6.45, 2.34, 2.5, 2.2],
    [48.00, 3.57, 10.83, 6.53, 2.42, 2.5, 2.2],
    [51.00, 3.52, 10.83, 6.65, 2.70, 2.5, 2.2],
    [54.00, 3.40, 10.80, 6.85, 3.20, 2.45, 2.2],
    [57.00, 3.18, 10.72, 7.10, 3.85, 2.4, 2.2],
    [60.00, 2.88, 10.58, 7.40, 4.55, 2.35, 2.15],
    [63.00, 2.50, 10.36, 7.70, 5.30, 2.3, 2.1],
    [66.00, 2.05, 10.05, 7.95, 6.05, 2.2, 2.1],
    [68.00, 1.70, 9.80, 8.10, 6.55, 2.2, 2.05],
    [70.00, 1.25, 9.45, 8.20, 7.10, 2.1, 2.0],
    [71.00, 1.00, 9.24, 8.23, 7.38, 2.05, 2.0],
    [71.80, 0.74, 9.02, 8.26, 7.62, 2.0, 2.0],
    [72.30, 0.52, 8.82, 8.27, 7.82, 2.0, 2.0],
    [72.55, 0.38, 8.66, 8.28, 7.94, 2.0, 2.0],
    [72.68, 0.32, 8.60, 8.28, 7.98, 2.0, 2.0],
    [72.73, 0.30, 8.58, 8.28, 8.00, 2.0, 2.0],
];
/// Where the fuselage's parts join (drawing distances): the radome's joint,
/// the flight deck section's aft end (the exterior's G_ENGINE "flight deck
/// section"), the tail cone's break (the aft pressure
/// bulkhead), the tail.
pub const D_NOSE: f32 = 0.0;
pub const D_RADOME: f32 = 1.55;
pub const D_DECK: f32 = 6.50;
pub const D_CONE: f32 = 56.0;
pub const D_TAIL: f32 = 72.73;
/// The glazed part of the nose the window glass sheet covers (past every
/// opening's outline).
pub const D_GLASS: [f32; 2] = [1.56, 3.95];
/// The constant section at its forward end: half width, top, widest, bottom (heights) [pub width/top/bottom].
pub const FUSE_HALF_W: f32 = 3.57;
pub const FUSE_TOP_H: f32 = 10.75;
pub const FUSE_MID_H: f32 = 6.45;
pub const FUSE_BOT_H: f32 = 2.34;
/// The decks' floors (heights at rest): main and upper from the door sills
/// [pub, MRW].
pub const MAIN_DECK_H: f32 = 5.15;
pub const UPPER_DECK_H: f32 = 7.90;

#[derive(Clone, Copy, Debug)]
pub struct Sec {
    pub w: f32,
    pub top: f32,
    pub mid: f32,
    pub bot: f32,
    pub nt: f32,
    pub nb: f32,
}

/// Monotone cubic through the table (no overshoot between stations).
fn pchip(col: usize, d: f32) -> f32 {
    let k = &FUSE;
    let n = k.len();
    if d <= k[0][0] {
        return k[0][col];
    }
    if d >= k[n - 1][0] {
        return k[n - 1][col];
    }
    let i = (0..n - 1).find(|&i| d < k[i + 1][0]).unwrap_or(n - 2);
    let h = |i: usize| k[i + 1][0] - k[i][0];
    let dd = |i: usize| (k[i + 1][col] - k[i][col]) / h(i);
    let slope = |i: usize| -> f32 {
        if i == 0 || i == n - 1 {
            return if i == 0 { dd(0) } else { dd(n - 2) };
        }
        let (a, b) = (dd(i - 1), dd(i));
        if a * b <= 0.0 {
            0.0
        } else {
            let (w1, w2) = (2.0 * h(i) + h(i - 1), h(i) + 2.0 * h(i - 1));
            (w1 + w2) / (w1 / a + w2 / b)
        }
    };
    let t = (d - k[i][0]) / h(i);
    let (y0, y1, m0, m1) = (k[i][col], k[i + 1][col], slope(i) * h(i), slope(i + 1) * h(i));
    let (t2, t3) = (t * t, t * t * t);
    (2.0 * t3 - 3.0 * t2 + 1.0) * y0 + (t3 - 2.0 * t2 + t) * m0 + (-2.0 * t3 + 3.0 * t2) * y1 + (t3 - t2) * m1
}
/// The fuselage section at body station z (body frame heights). Not the
/// belly fairing: that is a body of its own, `fair_pt`.
pub fn sec(z: f32) -> Sec {
    let d = z + ZN;
    Sec { w: pchip(1, d), top: by(pchip(2, d)), mid: by(pchip(3, d)), bot: by(pchip(4, d)), nt: pchip(5, d), nb: pchip(6, d) }
}
/// Point on a section at angle th (0 = top, pi/2 = right side, pi = bottom).
pub fn sec_pt(s: &Sec, th: f32) -> Vec2 {
    let (sn, cs) = th.sin_cos();
    let n = if cs > 0.0 { s.nt } else { s.nb };
    let e = |v: f32| v.signum() * v.abs().powf(2.0 / n);
    let h = if cs > 0.0 { s.top - s.mid } else { s.mid - s.bot };
    Vec2::new(s.w * e(sn), s.mid + h * e(cs))
}
pub fn fuse_pt(z: f32, th: f32) -> Vec3 {
    let p = sec_pt(&sec(z), th);
    Vec3::new(p.x, p.y, z)
}
/// Outward normal of the fuselage skin at (z, th).
pub fn fuse_n(z: f32, th: f32) -> Vec3 {
    let e = 1e-3;
    let du = fuse_pt(z + e, th) - fuse_pt(z - e, th);
    let dv = fuse_pt(z, th + e) - fuse_pt(z, th - e);
    du.cross(dv).normalize()
}
/// Angle on the section at z whose point is at height y on the right side.
pub fn fuse_th(z: f32, y: f32) -> f32 {
    let s = sec(z);
    let (mut a, mut b) = (0.0f32, PI);
    for _ in 0..30 {
        let m = (a + b) * 0.5;
        if sec_pt(&s, m).y > y {
            a = m
        } else {
            b = m
        }
    }
    (a + b) * 0.5
}
/// The fuselage's half width at station z and height y (None above or below it).
pub fn half_width_at(z: f32, y: f32) -> Option<f32> {
    let s = sec(z);
    if y >= s.top || y <= s.bot {
        return None;
    }
    Some(sec_pt(&s, fuse_th(z, y)).x)
}
/// Point and outward normal on the skin at station z, height y, on side sx (+1 right), lifted by `off`.
pub fn on_side(z: f32, y: f32, sx: f32, off: f32) -> (Vec3, Vec3) {
    let th = fuse_th(z, y);
    let (mut p, mut n) = (fuse_pt(z, th), fuse_n(z, th));
    p.x *= sx;
    n.x *= sx;
    (p + n * off, n)
}
/// Height of the fuselage's lower skin at station z, lateral position x (None outside it).
pub fn fuse_bottom_y(z: f32, x: f32) -> Option<f32> {
    let s = sec(z);
    if x.abs() >= s.w * 0.999 {
        return None;
    }
    let x = x.abs();
    let (mut a, mut b) = (FRAC_PI_2, PI);
    for _ in 0..30 {
        let m = (a + b) * 0.5;
        if sec_pt(&s, m).x > x {
            a = m
        } else {
            b = m
        }
    }
    Some(sec_pt(&s, (a + b) * 0.5).y)
}

// ---------------------------------------------------------------- belly fairing

/// The wing-body ("belly") fairing round the wing roots, the centre wing box
/// and the main gear bays: from `FAIRING_D[0]` to `FAIRING_D[1]`, each
/// section a superellipse quadrant (squareness `FAIRING_N`) from its upper
/// edge, at `FAIRING_TOP_H` and `FAIRING_HALF_W` out (buried in the wing
/// root, whose mean plane is at that height), round to its flat bottom at
/// `FAIRING_BOT_H` (1.66 m [pub AC p37 BF1]); its ends blend into the
/// fuselage over the first and last fifth. The upper edge's blend into the
/// fuselage side fore and aft of the wing is the exterior's to shape.
/// [est, except the bottom]
pub const FAIRING_D: [f32; 2] = [18.0, 47.0];
pub const FAIRING_HALF_W: f32 = 4.30;
pub const FAIRING_TOP_H: f32 = 3.90;
pub const FAIRING_BOT_H: f32 = 1.66;
pub const FAIRING_N: f32 = 3.0;

/// How full the fairing's section is at station z (1 in the middle, 0 at its ends).
pub fn fair_fill(z: f32) -> f32 {
    let d = z + ZN;
    if d <= FAIRING_D[0] || d >= FAIRING_D[1] {
        return 0.0;
    }
    let u = (2.0 * d - FAIRING_D[0] - FAIRING_D[1]) / (FAIRING_D[1] - FAIRING_D[0]);
    (1.0 - u.abs().powi(5)).max(0.0).sqrt()
}
/// The fairing's half width and bottom (body y) at station z: the
/// fuselage's at its ends.
fn fair_shape(z: f32) -> (f32, f32) {
    let f = fair_fill(z);
    let s = sec(z);
    let wf = half_width_at(z, by(FAIRING_TOP_H)).unwrap_or(s.w);
    (wf + (FAIRING_HALF_W - wf) * f, s.bot + (by(FAIRING_BOT_H) - s.bot) * f)
}
/// Point on the right half of the fairing at station z, t from 0 (its upper
/// edge, `FAIRING_TOP_H`) round the outside to 1 (the keel).
pub fn fair_pt(z: f32, t: f32) -> Vec3 {
    let (a, bot) = fair_shape(z);
    let yc = by(FAIRING_TOP_H);
    let ph = t.clamp(0.0, 1.0) * FRAC_PI_2;
    let e = |v: f32| v.max(0.0).powf(2.0 / FAIRING_N);
    Vec3::new(a * e(ph.cos()), yc - (yc - bot) * e(ph.sin()), z)
}
/// Height of the fairing's underside at (z, |x|), if it is there.
pub fn fairing_bottom_y(z: f32, x: f32) -> Option<f32> {
    if fair_fill(z) <= 0.0 {
        return None;
    }
    let (a, bot) = fair_shape(z);
    let x = x.abs();
    if x >= a {
        return None;
    }
    let yc = by(FAIRING_TOP_H);
    Some(yc - (yc - bot) * (1.0 - (x / a).powf(FAIRING_N)).max(0.0).powf(1.0 / FAIRING_N))
}
/// The lowest skin at (z, x): the fuselage's or the fairing's.
pub fn skin_bottom(z: f32, x: f32) -> f32 {
    match (fuse_bottom_y(z, x), fairing_bottom_y(z, x)) {
        (Some(a), Some(b)) => a.min(b),
        (Some(a), None) => a,
        (None, Some(b)) => b,
        _ => sec(z).bot,
    }
}

// ---------------------------------------------------------------- wing

/// Span station of the wing tip (m out from the centreline).
pub const SPAN: f32 = B * 0.5;
/// The planform, right wing: span station, leading edge (distance from the
/// nose), chord. Inside the body (y < 3.57 m) the chord stays the side of
/// body's; then straight edges to the trailing-edge kink and to the tip
/// (see the sources: 17.67 m and 3.98 m [pub], LE 19.21 m [der], 46.97 m
/// [pub], the kink [der/est]).
pub const PLAN: [[f32; 3]; 4] = [[0.0, 19.21, 17.67], [3.57, 19.21, 17.67], [14.5, 28.50, 11.70], [SPAN, 46.97, 3.98]];
/// The side of the body: the planform's root station.
pub const Y_SOB: f32 = 3.57;
/// The trailing-edge kink's span station.
pub const Y_KINK: f32 = 14.5;
fn plan_at(x: f32, col: usize) -> f32 {
    let x = x.abs().min(SPAN);
    let i = (0..PLAN.len() - 1).find(|&i| x <= PLAN[i + 1][0]).unwrap_or(PLAN.len() - 2);
    let t = (x - PLAN[i][0]) / (PLAN[i + 1][0] - PLAN[i][0]);
    PLAN[i][col] + (PLAN[i + 1][col] - PLAN[i][col]) * t
}
/// Chord, leading and trailing edges (distances from the nose) at span station x.
pub fn chord(x: f32) -> f32 {
    plan_at(x, 2)
}
pub fn le_d(x: f32) -> f32 {
    plan_at(x, 1)
}
#[cfg_attr(not(test), allow(dead_code))] // (the tests check the contract with it)
pub fn te_d(x: f32) -> f32 {
    le_d(x) + chord(x)
}
/// Where the MAC lies: its span station and the area-weighted leading edge
/// (LEMAC) [der from `PLAN`; the tests integrate them].
#[cfg_attr(not(test), allow(dead_code))]
pub const MAC_X: f32 = 15.38;
#[cfg_attr(not(test), allow(dead_code))] // (the tests check the contract with it)
pub const LEMAC_D: f32 = 28.864;
/// Where the wing's skins start (span station): inside the fuselage and
/// the belly fairing everywhere along the root.
pub const WING_ROOT_X: f32 = 2.80;
/// The wing's mean plane at the side of the body (height) [est: the wing
/// box under the main deck floor, 5.15 m].
pub const WING_ROOT_H: f32 = 3.85;
/// The gull: outboard of the side of the body the mean plane rises
/// `GULL_RISE * (1 - exp(-((y - Y_SOB) / GULL_L)^GULL_P))`: level at the
/// side of the body, about 10° of dihedral 5-10 m out, easing to under 1°
/// outboard of 30 m. This is the wing as it stands on the ground at MRW,
/// bent down by its fuel: fitted [der] to the AC's heights of the extended
/// droop noses and slats (p38), flaps (p39), spoilers (p40), ailerons up
/// and down (p41-42) and flap tracks (p43) at MRW forward CG, with the
/// incidence below and wing.rs's estimated travel of each device (its tests
/// print every one beside the AC's), and to W1, 7.55 m (p37), taken as the
/// top of the tip fence. (The FBW model's straight 5.6° put the tip a metre
/// higher than these.) The front view (p34) shows the same gull.
pub const GULL_RISE: f32 = 2.49;
pub const GULL_L: f32 = 10.9;
pub const GULL_P: f32 = 1.55;
/// The mean dihedral, side of body to tip (tan; the flight model's hole
/// test takes it) [der from the gull; the test checks it].
pub const DIHEDRAL: f32 = 0.0685;
/// Thickness to chord at the root, the kink and the tip [est: supercritical
/// sections; not published]; incidence (deg) likewise [est].
pub const WING_TC: [f32; 3] = [0.135, 0.105, 0.085];
pub const WING_INC_DEG: [f32; 3] = [4.5, 2.0, -1.0];

/// A value at the side of the body, the kink and the tip, linear between.
fn root_kink_tip(x: f32, v: [f32; 3]) -> f32 {
    let x = x.abs();
    if x <= Y_SOB {
        v[0]
    } else if x <= Y_KINK {
        v[0] + (v[1] - v[0]) * (x - Y_SOB) / (Y_KINK - Y_SOB)
    } else {
        v[1] + (v[2] - v[1]) * ((x - Y_KINK) / (SPAN - Y_KINK)).min(1.0)
    }
}
/// Height of the wing's mean plane at span station x (flat across the body).
pub fn wing_mid_h(x: f32) -> f32 {
    let u = (x.abs() - Y_SOB).max(0.0) / GULL_L;
    WING_ROOT_H + GULL_RISE * (1.0 - (-u.powf(GULL_P)).exp())
}
/// The mean plane's slope (dihedral, tan) at span station x.
pub fn wing_dihedral(x: f32) -> f32 {
    let u = (x.abs() - Y_SOB).max(0.0) / GULL_L;
    if u <= 0.0 {
        0.0
    } else {
        GULL_RISE * (-u.powf(GULL_P)).exp() * GULL_P / GULL_L * u.powf(GULL_P - 1.0)
    }
}
pub fn wing_tc(x: f32) -> f32 {
    root_kink_tip(x, WING_TC)
}
/// Incidence (rad).
pub fn wing_inc(x: f32) -> f32 {
    root_kink_tip(x, WING_INC_DEG).to_radians()
}
/// Right wing section at span station x.
pub fn wing_sect(x: f32) -> Sect {
    let x = x.max(0.0);
    let le = bz(le_d(x));
    let c = chord(x);
    let inc = wing_inc(x);
    let dih = wing_dihedral(x);
    let ym = by(wing_mid_h(x));
    Sect { le: Vec3::new(x, ym + inc.sin() * c * 0.5, le), c, cdir: Vec3::new(0.0, -inc.sin(), inc.cos()), up: Vec3::new(-dih, inc.cos(), inc.sin()).normalize(), tf: wing_tc(x) / WING_TC[0] }
}
#[cfg_attr(not(test), allow(dead_code))] // (the tests check the contract with it)
pub fn wing_foil() -> Foil {
    Foil { at: Box::new(wing_sect), t: WING_TC[0], camber: 0.015 }
}

/// The wingtip fence: its height above and below the tip and its chord
/// [sec: about 2.4 m tall overall; split and chord est].
pub const FENCE: [f32; 3] = [1.25, 1.15, 3.20];

/// Trailing edge, right side (span stations, inboard first): the three
/// flaps, then the three ailerons, the last 5 m of the trailing edge fixed.
/// The stations are the breaks drawn on the AC's plan view (p35, its
/// vector lines read off at 5.08 pt/m; [der], ±0.1 m), the ends of the
/// flaps where the drawing slants taken at their middle. `XF_FLAP` is the
/// chord fraction of each flap's nose, tucked under the spoilers' trailing
/// edges (the drawing shows the flap from 0.80-0.88 of the chord aft; the
/// nose under the spoiler is [est]); `XF_AIL` the ailerons' hinge line [der
/// p35: 0.767-0.779].
pub const FLAPS: [[f32; 2]; 3] = [[4.44, 11.50], [11.50, 19.46], [19.46, 25.70]];
pub const XF_FLAP: [f32; 3] = [0.80, 0.79, 0.785];
pub const AILERONS: [[f32; 2]; 3] = [[26.30, 28.40], [28.40, 31.05], [31.05, 34.75]];
pub const XF_AIL: f32 = 0.77;
/// Flap travel: full angle (FULL, 32° [FBW]) and the Fowler run aft as a
/// fraction of the flap's chord [est].
pub const FLAP_MAX_DEG: f32 = 32.0;
pub const FLAP_TRAVEL: f32 = 0.60;
/// Aileron travel either way [est].
pub const AIL_MAX_DEG: f32 = 30.0;
/// The flap track fairings' span stations: the five the AC dimensions [pub
/// AC p35], the innermost track hidden in the belly fairing.
pub const FLAP_TRACKS: [f32; 5] = [9.36, 13.49, 17.65, 21.87, 25.97];
/// Spoilers, 1 (inboard) to 8, on the upper skin over the flaps' noses:
/// their span stations [der AC p35, the panels' breaks at the middle of
/// their slant], the chord fraction of their hinge line and of their
/// trailing edge, which laps over the flap [der p35: hinge 0.75 (0.80-0.82
/// inboard of 9 m), trailing edge 0.80-0.885; wing.rs follows the drawn
/// lines]; their full travel [est].
pub const SPOILERS: [[f32; 2]; 8] = [[6.86, 9.22], [9.22, 11.50], [11.50, 13.29], [13.29, 15.25], [15.25, 17.14], [17.14, 19.66], [19.66, 21.96], [21.96, 25.10]];
/// The spoilers' hinge line (inboard of them, the flap shroud's trailing
/// edge) and the spoilers' trailing edge as drawn: (span station, chord
/// fraction), linear between [der: the lines of the AC's plan view p35,
/// converted with `PLAN`]. The hinge runs 0.74-0.82 of the chord, the
/// trailing edge 0.80-0.885, lapping over the flaps' noses (`XF_FLAP`).
pub const SPOILER_HINGE: [(f32, f32); 8] = [(4.44, 0.819), (7.03, 0.797), (9.38, 0.773), (11.5, 0.751), (13.51, 0.755), (17.35, 0.756), (22.10, 0.748), (25.30, 0.742)];
pub const SPOILER_TE: [(f32, f32); 10] = [(6.69, 0.885), (9.07, 0.865), (11.51, 0.845), (13.07, 0.850), (14.98, 0.857), (16.93, 0.850), (19.46, 0.840), (21.81, 0.827), (24.89, 0.808), (25.30, 0.805)];
pub const SPOILER_MAX_DEG: f32 = 50.0;
/// Piecewise-linear lookup in a (span station, value) table.
fn table(t: &[(f32, f32)], s: f32) -> f32 {
    if s <= t[0].0 {
        return t[0].1;
    }
    for w in t.windows(2) {
        if s <= w[1].0 {
            return w[0].1 + (w[1].1 - w[0].1) * (s - w[0].0) / (w[1].0 - w[0].0);
        }
    }
    t[t.len() - 1].1
}
/// The spoilers' hinge line (the shroud's trailing edge inboard of them) at span station s.
pub fn spoiler_hinge_xc(s: f32) -> f32 {
    table(&SPOILER_HINGE, s)
}
/// The spoilers' trailing edge at span station s.
pub fn spoiler_te_xc(s: f32) -> f32 {
    table(&SPOILER_TE, s)
}
/// Leading edge, right side: the two droop noses inboard of the inboard
/// pylon, three slats between the pylons and three outboard [der AC p35],
/// fixed leading edge inboard of 7.2 m and outboard of 38.1 m; their chord
/// fractions [der p35: 0.08 and 0.11-0.12] and full travel (slats 23°
/// [FBW], droop est).
pub const DROOP: [[f32; 2]; 2] = [[7.22, 10.35], [10.35, 13.95]];
pub const SLATS: [[f32; 2]; 6] = [[15.60, 18.45], [18.45, 21.50], [21.50, 24.65], [26.50, 30.20], [30.20, 33.87], [33.87, 38.10]];
pub const XF_DROOP: f32 = 0.085;
pub const XF_SLAT: f32 = 0.12;
pub const DROOP_MAX_DEG: f32 = 20.0;
pub const SLAT_MAX_DEG: f32 = 23.0;
/// The fuel tanks' span (the wing's integral tanks) [est].
pub const TANK: [f32; 2] = [Y_SOB, 36.0];

/// The movables' piece names (the contract: see mod.rs).
pub const FLAP_NAMES: [[&str; 2]; 3] = [["left inboard flap", "right inboard flap"], ["left mid flap", "right mid flap"], ["left outboard flap", "right outboard flap"]];
pub const AILERON_NAMES: [[&str; 2]; 3] = [["left inboard aileron", "right inboard aileron"], ["left mid aileron", "right mid aileron"], ["left outboard aileron", "right outboard aileron"]];
pub const SPOILER_NAMES: [[&str; 8]; 2] = [
    ["left spoiler 1", "left spoiler 2", "left spoiler 3", "left spoiler 4", "left spoiler 5", "left spoiler 6", "left spoiler 7", "left spoiler 8"],
    ["right spoiler 1", "right spoiler 2", "right spoiler 3", "right spoiler 4", "right spoiler 5", "right spoiler 6", "right spoiler 7", "right spoiler 8"],
];
pub const DROOP_NAMES: [[&str; 2]; 2] = [["left droop nose 1", "left droop nose 2"], ["right droop nose 1", "right droop nose 2"]];
pub const SLAT_NAMES: [[&str; 6]; 2] = [
    ["left slat 1", "left slat 2", "left slat 3", "left slat 4", "left slat 5", "left slat 6"],
    ["right slat 1", "right slat 2", "right slat 3", "right slat 4", "right slat 5", "right slat 6"],
];

// ---------------------------------------------------------------- engines

/// The engines, right side (index 0 inboard, 1 outboard): span station of
/// the axis, its height, the inlet lip's distance from the nose [pub: y and
/// lip; height = clearance + half the nacelle's height]. The axes are taken
/// level and straight ahead [est].
pub const ENG: [[f32; 3]; 2] = [[14.80, 3.00, 22.23], [25.70, 3.85, 29.94]];
/// Nacelle: largest radius (3.88 x 3.90 m [pub]), length lip to plug tip
/// [pub sum]; the fan's radius (2.95 m [pub]); from the lip: the fan face
/// [est: just behind the 1.63 m nose cowl, on whose aft flange the fan case
/// starts], the fan nozzle's exit (1.63 + 2.18 + 2.39 m [pub segments]) and
/// the core nozzle's exit, its radius and the plug's there [der AC p112's
/// side view].
pub const NAC_R: f32 = 1.95;
pub const NAC_L: f32 = 8.39;
pub const FAN_R: f32 = 1.475;
pub const FAN_FACE: f32 = 1.70;
#[cfg_attr(not(test), allow(dead_code))] // (a sourced figure the tests check the drawing against)
pub const FAN_EXIT: f32 = 6.20;
pub const CORE_EXIT: f32 = 6.93;
pub const CORE_R: f32 = 0.84;
pub const PLUG_R: f32 = 0.60;
/// Thrust reversers: inboard engines only [pub AC p112].
pub const HAS_REVERSER: [bool; 2] = [true, false];
pub const NACELLE_NAMES: [[&str; 2]; 2] = [["left inboard nacelle", "right inboard nacelle"], ["left outboard nacelle", "right outboard nacelle"]];
pub const FAN_NAMES: [[&str; 2]; 2] = [["left inboard fan", "right inboard fan"], ["left outboard fan", "right outboard fan"]];
/// The centre of engine e's inlet lip, right side, body frame.
#[cfg_attr(not(test), allow(dead_code))] // (the tests check the contract with it)
pub const fn inlet(e: usize) -> Vec3 {
    Vec3::new(ENG[e][0], by(ENG[e][1]), bz(ENG[e][2]))
}
/// The lowest point of each nacelle at rest (height above the ground).
pub const NAC_LOW_H: [f32; 2] = [ENG[0][1] - NAC_R, ENG[1][1] - NAC_R];

// ---------------------------------------------------------------- tail

/// The tailplane: half span (30.37 m [pub]), leading and trailing edge on
/// the centreline and at the tip (distances from the nose), the mean
/// plane's height on the centreline [est] and its dihedral [est: the tip at
/// about 9.15 m, the AC's 9.20 m at MRW]. Its section's t/c [est].
pub const STAB_SPAN: f32 = 15.185;
pub const STAB_LE: [f32; 2] = [57.28, 68.85];
pub const STAB_TE: [f32; 2] = [67.06, 72.57];
pub const STAB_ROOT_H: f32 = 7.75;
pub const STAB_DIHEDRAL: f32 = 0.0922;
pub const STAB_TC: f32 = 0.11;
/// The elevators, two a side (span stations), their hinge's chord fraction,
/// full travel [est]; how far out a stabiliser half and an elevator break off.
pub const ELEVATORS: [[f32; 2]; 2] = [[2.10, 8.60], [8.60, 14.95]];
pub const ELEV_HINGE: f32 = 0.72;
pub const ELEV_MAX_DEG: f32 = 30.0;
pub const STAB_ROOT: f32 = 2.6;
pub const ELEV_ROOT: f32 = 2.1;
pub const ELEVATOR_NAMES: [[&str; 2]; 2] = [["left inboard elevator", "right inboard elevator"], ["left outboard elevator", "right outboard elevator"]];
pub fn stab_sect(s: f32) -> Sect {
    let u = (s.abs() / STAB_SPAN).min(1.0);
    let le = STAB_LE[0] + (STAB_LE[1] - STAB_LE[0]) * u;
    let te = STAB_TE[0] + (STAB_TE[1] - STAB_TE[0]) * u;
    let up = Vec3::new(-s.signum() * STAB_DIHEDRAL, 1.0, 0.0).normalize();
    Sect { le: Vec3::new(s, by(STAB_ROOT_H) + STAB_DIHEDRAL * s.abs(), bz(le)), c: te - le, cdir: Vec3::Z, up, tf: 1.0 - 0.2 * u }
}
pub fn stab_foil() -> Foil {
    Foil { at: Box::new(stab_sect), t: STAB_TC, camber: 0.0 }
}
/// The fin: the height of its root chord (14.59 m below the tip [pub], so
/// inside the tail cone's crown), its height, leading and trailing edges at
/// the root and the tip [pub/der]; the rudders, lower and upper (span along
/// the fin from the root), their hinge's chord fraction, full travel [est].
pub const FIN_ROOT_H: f32 = HEIGHT - 14.59;
pub const FIN_H: f32 = 14.59;
pub const FIN_LE: [f32; 2] = [53.94, 66.00];
pub const FIN_TE: [f32; 2] = [68.02, 70.40];
pub const FIN_TC: f32 = 0.11;
pub const RUDDERS: [[f32; 2]; 2] = [[0.60, 7.30], [7.30, 14.10]];
pub const RUDDER_HINGE: f32 = 0.68;
pub const RUDDER_MAX_DEG: f32 = 30.0;
pub const RUDDER_NAMES: [&str; 2] = ["lower rudder", "upper rudder"];
pub fn fin_sect(s: f32) -> Sect {
    let u = (s / FIN_H).clamp(0.0, 1.0);
    let le = FIN_LE[0] + (FIN_LE[1] - FIN_LE[0]) * u;
    let te = FIN_TE[0] + (FIN_TE[1] - FIN_TE[0]) * u;
    Sect { le: Vec3::new(0.0, by(FIN_ROOT_H) + s, bz(le)), c: te - le, cdir: Vec3::Z, up: Vec3::X, tf: 1.0 - 0.25 * u }
}
pub fn fin_foil() -> Foil {
    Foil { at: Box::new(fin_sect), t: FIN_TC, camber: 0.0 }
}

// ---------------------------------------------------------------- landing gear

/// Tyres: nose 1270x455R22, mains 1400x530R23 (radius, width, m) [pub].
pub const NOSE_TYRE_R: f32 = 0.635;
pub const NOSE_TYRE_W: f32 = 0.455;
pub const MAIN_TYRE_R: f32 = 0.70;
pub const MAIN_TYRE_W: f32 = 0.53;
/// Static compression of the oleos at rest (m) [est]. The axles below are
/// FULLY EXTENDED (in the air): at rest each rides its squat higher, the
/// tyres then touching the ground (h 0). `Spec::gear`'s `Leg::at` is the
/// tyre's contact point fully extended, `by(-squat)`.
pub const NOSE_SQUAT: f32 = 0.15;
pub const MAIN_SQUAT: f32 = 0.20;
/// Stations [pub]: the nose axle, the wing gear's bogie centre, the body
/// gear's middle axle; the wheelbase (nose to wing gear) and the tracks
/// (gear centres).
pub const NOSE_D: f32 = 4.97;
pub const WING_GEAR_D: f32 = 33.58;
pub const BODY_GEAR_D: f32 = 36.85;
#[cfg_attr(not(test), allow(dead_code))] // (a sourced figure the tests check the drawing against)
pub const WHEELBASE: f32 = WING_GEAR_D - NOSE_D;
pub const WING_TRACK: f32 = 12.456;
pub const BODY_TRACK: f32 = 5.264;
/// Half the lateral spacing of the wheels on an axle [pub], and each
/// bogie's axles' offsets from its centre along it (1.70 m apart [pub]).
pub const NOSE_WHEEL_X: f32 = 0.525;
pub const WING_WHEEL_X: f32 = 0.675;
pub const BODY_WHEEL_X: f32 = 0.765;
pub const WING_AXLES_DZ: [f32; 2] = [-0.85, 0.85];
pub const BODY_AXLES_DZ: [f32; 3] = [-1.70, 0.0, 1.70];
/// Axles (the bogies' centres), fully extended, right side.
pub const NOSE_AXLE: Vec3 = Vec3::new(0.0, by(NOSE_TYRE_R - NOSE_SQUAT), bz(NOSE_D));
pub const WING_AXLE: Vec3 = Vec3::new(WING_TRACK * 0.5, by(MAIN_TYRE_R - MAIN_SQUAT), bz(WING_GEAR_D));
pub const BODY_AXLE: Vec3 = Vec3::new(BODY_TRACK * 0.5, by(MAIN_TYRE_R - MAIN_SQUAT), bz(BODY_GEAR_D));
/// The legs' pivots and where the axle lies stowed [est]: the nose leg
/// swings forward into its bay under the flight deck floor; the wing gear
/// sideways inboard from its pivot in the wing behind the rear spar into
/// the belly (the pivot inboard of the axle, the leg splayed out 6°, so the
/// stowed bogie, its wheels lying flat, fits under the wing root and inside
/// the fairing); the body gear aft from its trunnion into the belly behind it.
/// Each stowed axle is as far from its pivot as the extended one (rigid
/// legs; the test checks).
pub const NOSE_PIVOT: Vec3 = Vec3::new(0.0, by(3.45), bz(5.55));
pub const NOSE_STOWED: Vec3 = Vec3::new(0.0, by(3.80), bz(2.549));
pub const WING_PIVOT: Vec3 = Vec3::new(5.90, by(3.78), bz(33.40));
pub const WING_STOWED: Vec3 = Vec3::new(2.634, by(3.30), bz(33.40));
pub const BODY_PIVOT: Vec3 = Vec3::new(BODY_TRACK * 0.5, by(3.85), bz(35.20));
pub const BODY_STOWED: Vec3 = Vec3::new(BODY_TRACK * 0.5, by(3.40), bz(38.907));
pub const WING_GEAR_NAMES: [[&str; 2]; 4] = [["left wing gear leg", "right wing gear leg"], ["left wing gear oleo", "right wing gear oleo"], ["left wing gear bogie", "right wing gear bogie"], ["left wing gear wheels", "right wing gear wheels"]];
pub const BODY_GEAR_NAMES: [[&str; 2]; 4] = [["left body gear leg", "right body gear leg"], ["left body gear oleo", "right body gear oleo"], ["left body gear bogie", "right body gear bogie"], ["left body gear wheels", "right body gear wheels"]];

/// Gear wells in plan (body z0, z1, then x0, x1; the nose well straddles
/// the centreline, the main wells are |x|) and the height below which the
/// skin is cut for them [est]. The wing gear's well also opens the wing's
/// lower skin where the leg swings through it.
pub const NOSE_WELL: [f32; 4] = [bz(1.85), bz(5.95), -0.75, 0.75];
pub const NOSE_WELL_CUT: f32 = by(3.20);
pub const WING_WELL: [f32; 4] = [bz(31.85), bz(35.20), 1.25, 7.30];
pub const WING_WELL_CUT: f32 = by(3.40);
pub const BODY_WELL: [f32; 4] = [bz(34.90), bz(41.40), 1.55, 3.70];
pub const BODY_WELL_CUT: f32 = by(2.80);

fn sd_box(p: Vec2, b: [f32; 4]) -> f32 {
    let c = Vec2::new((b[0] + b[1]) * 0.5, (b[2] + b[3]) * 0.5);
    let h = Vec2::new((b[1] - b[0]) * 0.5, (b[3] - b[2]) * 0.5);
    let q = (p - c).abs() - h;
    q.max(Vec2::ZERO).length() + q.x.max(q.y).min(0.0)
}
/// Signed distance to the gear wells' openings (negative inside, 5 mm inside
/// their walls), body frame. Keep in step with `well_a380` in skin380.wgsl.
pub fn well(p: Vec3) -> f32 {
    let mut d = 1.0f32;
    if p.y < NOSE_WELL_CUT {
        d = d.min(sd_box(Vec2::new(p.z, p.x), NOSE_WELL));
    }
    if p.y < WING_WELL_CUT {
        d = d.min(sd_box(Vec2::new(p.z, p.x.abs()), WING_WELL));
    }
    if p.y < BODY_WELL_CUT {
        d = d.min(sd_box(Vec2::new(p.z, p.x.abs()), BODY_WELL));
    }
    d + 0.005
}

// ---------------------------------------------------------------- doors and windows

/// Passenger doors (both sides): main deck M1-M5 and upper deck U1-U3,
/// their centres' distances from the nose [pub], the opening's width and
/// height [pub], the sills (the decks' floors).
pub const MAIN_DOORS: [f32; 5] = [6.32, 16.50, 32.68, 44.74, 53.63];
pub const UPPER_DOORS: [f32; 3] = [20.94, 40.30, 49.19];
pub const DOOR_W: f32 = 1.07;
pub const DOOR_H: f32 = 1.90;
/// Cargo doors on the right side: (d0, d1, h0, h1) on the side view
/// [pub stations and forward size; aft width der; heights and bulk est].
pub const FWD_CARGO_DOOR: [f32; 4] = [10.175, 13.285, 3.00, 4.75];
pub const AFT_CARGO_DOOR: [f32; 4] = [46.675, 49.465, 3.10, 4.85];
pub const BULK_CARGO_DOOR: [f32; 4] = [50.64, 51.54, 3.35, 4.55];
/// Cabin windows (painted or cut by the paint pass): the window line's
/// centre height on each deck, the first and last window's centre, the
/// pitch, the window's width and height [est: Airbus's 21 in pitch].
pub const MAIN_WIN_H: f32 = 6.25;
pub const UPPER_WIN_H: f32 = 8.95;
pub const MAIN_WIN_D: [f32; 2] = [7.70, 55.00];
pub const UPPER_WIN_D: [f32; 2] = [12.40, 52.40];
pub const WIN_PITCH: f32 = 0.533;
pub const WIN_SIZE: [f32; 2] = [0.26, 0.38];

/// A window opening on the flight deck: its outline (corner radius added
/// round it) in one of three projections, and the gate that picks out the
/// part of the skin it is on (as on the C-130).
///
/// - `FRONT`: seen from ahead, (|x|, h); only on the skin between the two
///   stations of `gate` (the windshield's d range).
/// - `SIDE`: seen from the side, (d, h); only where |x| > `gate[0]`.
/// - `TOP`: seen from above, (d, |x|); only where h > `gate[0]`.
#[derive(Clone, Copy, Debug)]
pub struct Win {
    pub view: u8,
    pub pts: [[f32; 2]; 4],
    pub gate: [f32; 2],
}
pub const FRONT: u8 = 0;
pub const SIDE: u8 = 1;
pub const TOP: u8 = 2;
/// The windows' corner radius (m).
pub const WIN_R: f32 = 0.05;
/// The flight deck's windows, each side: the windshield (front pane), the
/// forward side window, the aft side window. Each is drawn in the
/// projection that looks squarely at it, so its outline lies on a part of
/// the skin facing that way (the test `windows_sit_on_the_skin_they_face`
/// checks): the windshield from ahead, the side windows from the side.
///
/// Sources: the AC's side view (p34, measured as the nose: [der] ±0.05 m)
/// draws the windshield's lower and upper frames (1.94-2.28 m back at
/// 6.87-6.91 m up, 2.39-2.67 m at 7.33-7.39 m), the slanting post between
/// it and the forward side window (2.43 m, 6.97 m up to 2.79 m, 7.44 m),
/// that window's level top at 7.44 m and its foot 6.76-6.95 m up, the post
/// at 3.07-3.22 m and the aft side window to 3.75 m, its sill 6.70-6.80 m,
/// its top aft corner well rounded; its plan view (p35) draws the
/// windshields' V meeting at the centre post 2.05 m back and the side
/// windows' order. Photographs (Wikimedia Commons, fetched 2026-11):
/// head-on, the two front panes wide and shallow, level-topped, meeting at
/// a narrow post on the nose's ridge, the side windows raked over the
/// nose's shoulder
/// (https://commons.wikimedia.org/wiki/File:Nose_of_Singapore_Airlines_A380-841_(9V-SKA).jpg);
/// from the side, the windshield's outer post slanting forward at its foot,
/// the forward side window's level top and sill, the aft one's aft edge
/// leaning forward
/// (https://commons.wikimedia.org/wiki/File:Nose_Lufthansa_D-AIML_A380-841_(29324827394).jpg,
/// https://commons.wikimedia.org/wiki/File:A6-EDU_A380-800_Emirates_CU_nose_(8069887725).jpg).
/// The two disagree by 0.1-0.25 m in places, and the drawing's three views
/// with each other (its front view sets every window nearer the centreline
/// than its side view allows on this skin): the side view is followed,
/// fitted [est] to the published eye's 19.5° over the glareshield's lip
/// (the windshield's foot under that line, 6.69 m up on the centre post)
/// and 31° up over its top frame (its top 7.51 m up there, 7.46 m at its
/// outer post), the posts between the openings 0.1-0.16 m wide [est].
/// Openings: the polygons grown by `WIN_R`.
pub const WINDOWS: [Win; 3] = [
    Win { view: FRONT, pts: [[0.10, 6.74], [1.22, 6.81], [1.26, 7.41], [0.10, 7.46]], gate: [1.56, 2.85] },
    Win { view: SIDE, pts: [[2.30, 6.80], [3.00, 6.83], [3.00, 7.41], [2.80, 7.41]], gate: [1.0, 0.0] },
    Win { view: SIDE, pts: [[3.24, 6.81], [3.71, 6.85], [3.51, 7.39], [3.24, 7.41]], gate: [1.0, 0.0] },
];
/// Signed distance to the nearest window opening (negative inside), body
/// frame. Keep in step with `window_a380` in skin380.wgsl.
pub fn window(p: Vec3) -> f32 {
    let (d, h, ax) = (p.z + ZN, p.y + YG, p.x.abs());
    if !(1.5..=4.4).contains(&d) || h < 6.5 {
        return 1.0;
    }
    WINDOWS.iter().map(|w| window_one(w, d, h, ax)).fold(1.0, f32::min)
}
/// One window's opening at drawing distance d, height h, |x| ax (1 where its gate leaves it out).
fn window_one(w: &Win, d: f32, h: f32, ax: f32) -> f32 {
    let (q, on) = match w.view {
        FRONT => (Vec2::new(ax, h), d >= w.gate[0] && d <= w.gate[1]),
        SIDE => (Vec2::new(d, h), ax > w.gate[0]),
        TOP => (Vec2::new(d, ax), h > w.gate[0]),
        _ => return 1.0,
    };
    if on {
        sd_poly(q, &w.pts.map(|v| Vec2::new(v[0], v[1]))) - WIN_R
    } else {
        1.0
    }
}
/// The skin point (right side) at a place q in a window's projection, and
/// the skin's outward normal there: the windshield's (|x|, h) found along
/// the station (None where the nose is too slender to reach it), the side
/// windows' (d, h) on the side.
pub fn window_skin_pt(w: &Win, q: Vec2) -> Option<(Vec3, Vec3)> {
    match w.view {
        FRONT => {
            let (x, y) = (q.x.max(0.004), by(q.y));
            let (mut a, mut c) = (bz(w.gate[0] - 0.4), bz(w.gate[1] + 0.6));
            if half_width_at(c, y).unwrap_or(0.0) < x {
                return None;
            }
            for _ in 0..32 {
                let m = (a + c) * 0.5;
                if half_width_at(m, y).unwrap_or(0.0) < x {
                    a = m
                } else {
                    c = m
                }
            }
            let z = (a + c) * 0.5;
            let th = fuse_th(z, y);
            Some((fuse_pt(z, th), fuse_n(z, th.max(0.01))))
        }
        _ => Some(on_side(bz(q.x), by(q.y), 1.0, 0.0)),
    }
}

// ---------------------------------------------------------------- lights

/// Anticollision beacons on the crown over the wing and under the belly
/// fairing, the white tail light and the APU exhaust at the tail cone's
/// tip; navigation lights and strobes on the wingtip fences; the landing
/// lights in the belly fairing's leading edge either side [est].
pub const BEACON_TOP: Vec3 = Vec3::new(0.0, by(10.80), bz(30.0));
pub const BEACON_BOTTOM: Vec3 = Vec3::new(0.0, by(FAIRING_BOT_H), bz(30.0));
pub const TAIL_LIGHT: Vec3 = Vec3::new(0.0, by(8.65), bz(72.62));
pub const APU_EXHAUST: Vec3 = Vec3::new(0.0, by(8.28), bz(D_TAIL));
pub const LANDING_LIGHT: Vec3 = Vec3::new(2.7, by(3.3), bz(18.9));
/// The logo lights on the tailplane's upper surface, shining on the fin [est].
pub const LOGO_LIGHT_X: f32 = 6.0;

// ---------------------------------------------------------------- flight deck envelope

/// The flight deck: its floor's height [est: 1.17 m under the published
/// eye], its forward limit (the rudder pedals under the panel) and its aft
/// bulkhead, as drawing distances. Everything the cockpit builds stays
/// inside: above the floor, between the stations, under `deck_ceiling` and
/// within `deck_half_w`. The exterior keeps its shell (skin, frames,
/// insulation) outside the same surfaces.
pub const DECK_FLOOR_H: f32 = 6.00;
pub const DECK_FLOOR_Y: f32 = by(DECK_FLOOR_H);
pub const DECK_FWD_Z: f32 = bz(1.70);
pub const DECK_AFT_Z: f32 = bz(5.80);
/// How far inside the outer skin the deck's lining runs (skin, frames and lining), m.
pub const LINING: f32 = 0.10;
/// The lining's ceiling (body y) at station z.
pub fn deck_ceiling(z: f32) -> f32 {
    sec(z).top - LINING - 0.02
}
/// The lining's half width at station z and height y (0 where the section
/// does not reach that height).
pub fn deck_half_w(z: f32, y: f32) -> f32 {
    half_width_at(z, y).map_or(0.0, |w| (w - LINING).max(0.0))
}
/// Whether a point is inside the deck's envelope.
#[cfg_attr(not(test), allow(dead_code))] // (the tests check the contract with it)
pub fn in_deck(p: Vec3) -> bool {
    p.z >= DECK_FWD_Z && p.z <= DECK_AFT_Z && p.y >= DECK_FLOOR_Y && p.y <= deck_ceiling(p.z) && p.x.abs() <= deck_half_w(p.z, p.y)
}
/// The captain's eye (the first officer's is its mirror image): 7.17 m up,
/// 2.92 m behind the nose tip, 0.53 m left [pub AC p151].
pub const EYE_H: f32 = 7.17;
pub const EYE_D: f32 = 2.92;
pub const EYE: Vec3 = Vec3::new(-0.53, by(EYE_H), bz(EYE_D));
/// The seats' reference points: the middle of the cushion's top, 0.75 m
/// below the eye and 0.10 m behind it [est].
pub const SEAT_L: Vec3 = Vec3::new(-0.53, by(EYE_H - 0.75), bz(EYE_D + 0.10));
pub const SEAT_R: Vec3 = Vec3::new(0.53, by(EYE_H - 0.75), bz(EYE_D + 0.10));
/// The main instrument panel (its six displays): its face's station (0.80 m
/// ahead of the eye), top (under the glareshield's lip), bottom (body y),
/// half width [est].
pub const PANEL_Z: f32 = bz(2.12);
pub const PANEL_TOP_Y: f32 = by(6.84);
pub const PANEL_BOT_Y: f32 = by(6.38);
#[cfg_attr(not(test), allow(dead_code))] // (the tests check the contract with it)
pub const PANEL_HALF_W: f32 = 1.05;
/// The glareshield: its aft lip (body y and z), the top edge of its face
/// (the AFS and EFIS control panels), overhanging the main panel; deck.rs
/// builds the face down and forward from it and the padded top forward
/// under the windshield. The pilot looks over the lip 20.4° down, the
/// published 19.5° view over the nose within a degree (the test checks;
/// nothing ahead of the eye stands above the 19.5° line).
pub const GLARE_Y: f32 = by(6.91);
pub const GLARE_Z: f32 = bz(2.22);
/// The centre pedestal between the seats: half width, top (body y), aft
/// end, and the station of the thrust levers' pivots [est].
pub const PED_HALF_W: f32 = 0.24;
pub const PED_TOP_Y: f32 = by(6.62);
pub const PED_AFT_Z: f32 = bz(3.40);
pub const PED_LEVER_Z: f32 = bz(2.56);
/// The overhead panel: its forward and aft stations, its lowest face (body y), half width [est].
pub const OVHD_FWD_Z: f32 = bz(2.70);
#[cfg_attr(not(test), allow(dead_code))] // (the tests check the contract with it)
pub const OVHD_AFT_Z: f32 = bz(4.00);
pub const OVHD_LOW_Y: f32 = by(7.72);
pub const OVHD_HALF_W: f32 = 0.50;
/// The side consoles' tops and the side-sticks' grips (left; the right one
/// mirrored) [est].
pub const CONSOLE_TOP_Y: f32 = by(6.55);
pub const SIDESTICK: Vec3 = Vec3::new(-0.98, by(6.68), bz(2.95));

#[cfg(test)]
// (The contract's facts are checked as tests, constant or not, so a changed number fails loudly.)
#[allow(clippy::assertions_on_constants)]
mod tests {
    use super::*;

    fn inside_skin(p: Vec3, clear: f32) -> bool {
        let s = sec(p.z);
        p.y < s.top - clear && p.y > s.bot + clear && half_width_at(p.z, p.y).is_some_and(|w| p.x.abs() < w - clear)
    }
    /// Where a ray from inside first leaves the fuselage skin.
    fn exit(o: Vec3, d: Vec3) -> Vec3 {
        let mut t = 0.0;
        while inside_skin(o + d * t, 0.0) && t < 30.0 {
            t += 0.004;
        }
        o + d * t
    }
    fn dir(yaw_deg: f32, pitch_deg: f32) -> Vec3 {
        let (y, p) = (yaw_deg.to_radians(), pitch_deg.to_radians());
        Vec3::new(y.sin() * p.cos(), p.sin(), -y.cos() * p.cos())
    }
    /// Area, MAC, its span station and LEMAC of the planform, integrated.
    fn planform() -> (f32, f32, f32, f32) {
        let n = 20000;
        let (mut a, mut m, mut ym, mut lm) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
        let dy = SPAN as f64 / n as f64;
        for i in 0..n {
            let y = (i as f64 + 0.5) * dy;
            let c = chord(y as f32) as f64;
            a += c * dy;
            m += c * c * dy;
            ym += c * y * dy;
            lm += c * le_d(y as f32) as f64 * dy;
        }
        ((2.0 * a) as f32, (m / a) as f32, (ym / a) as f32, (lm / a) as f32)
    }

    #[test]
    fn headline_dimensions() {
        assert!((D_TAIL - D_NOSE - LENGTH).abs() < 1e-4);
        assert!((2.0 * SPAN - B).abs() < 1e-4);
        assert!((fin_sect(FIN_H).le.y - by(HEIGHT)).abs() < 1e-4);
        // The planform has the published area and (within 0.2%) MAC; the
        // constants are what it integrates to.
        let (area, mac, ymac, lemac) = planform();
        println!("wing: {area:.1} m², MAC {mac:.3} m at y {ymac:.2}, LEMAC {lemac:.3} m; AR {:.2}", B * B / area);
        assert!((area - WING_AREA).abs() < 1.0, "{area}");
        assert!((mac - MAC).abs() < 0.03, "{mac}");
        assert!((ymac - MAC_X).abs() < 0.02 && (lemac - LEMAC_D).abs() < 0.01, "{ymac} {lemac}");
        assert!((ZN - (LEMAC_D + CG_MAC * MAC)).abs() < 0.01);
        // Quarter-chord sweep outboard of the kink: 33.5° quoted.
        let qc = |x: f32| le_d(x) + 0.25 * chord(x);
        let sweep = ((qc(SPAN) - qc(Y_KINK)) / (SPAN - Y_KINK)).atan().to_degrees();
        println!("quarter-chord sweep {sweep:.2}°");
        assert!((sweep - SWEEP_QC_DEG).abs() < 1.0);
        // Published chords and leading edges.
        assert!((chord(Y_SOB) - 17.67).abs() < 1e-3 && (chord(SPAN) - 3.98).abs() < 1e-3 && (le_d(SPAN) - 46.97).abs() < 1e-3);
        // The tailplane: 30.37 m span, tip chord 3.72 m; the fuselage 7.14 x 8.41 m forward.
        assert!((2.0 * STAB_SPAN - 30.37).abs() < 1e-3 && (STAB_TE[1] - STAB_LE[1] - 3.72).abs() < 1e-3);
        let s = sec(bz(20.0));
        assert!((2.0 * s.w - 7.14).abs() < 0.01 && (s.top - s.bot - 8.41).abs() < 0.03, "{s:?}");
        // Fin: 14.08 m root chord, 4.40 m at the tip.
        assert!((FIN_TE[0] - FIN_LE[0] - 14.08).abs() < 1e-3 && (FIN_TE[1] - FIN_LE[1] - 4.40).abs() < 1e-3);
    }

    #[test]
    fn decks_fit_the_section() {
        // The main deck's cabin (6.5 m wide at the armrests, ~0.6 m over the
        // floor) and the upper deck's (5.8 m) fit inside the skin with 0.12 m
        // of wall; the decks' headroom.
        let z = bz(30.0);
        let w = |h: f32| half_width_at(z, by(h)).unwrap();
        println!("half widths: main deck +0.6 {:.2}, upper deck +0.6 {:.2}, upper deck +1.7 {:.2}", w(MAIN_DECK_H + 0.6), w(UPPER_DECK_H + 0.6), w(UPPER_DECK_H + 1.7));
        assert!(w(MAIN_DECK_H + 0.6) > 3.25 + 0.12);
        assert!(w(UPPER_DECK_H + 0.6) > 2.90 + 0.12);
        assert!(UPPER_DECK_H - MAIN_DECK_H > 2.6 && FUSE_TOP_H - UPPER_DECK_H > 2.5);
        // The doors' openings are on the skin: the upper doors' tops under
        // the crown's curve, and every door between the decks it serves.
        for d in UPPER_DOORS {
            assert!(half_width_at(bz(d), by(UPPER_DECK_H + DOOR_H)).is_some_and(|w| w > 2.0), "U door at {d}");
        }
        for d in MAIN_DOORS {
            assert!(half_width_at(bz(d), by(MAIN_DECK_H)).is_some_and(|w| w > 2.5), "M door at {d}");
            assert!(sec(bz(d)).bot < by(MAIN_DECK_H) - 1.0);
        }
    }

    #[test]
    fn wing_and_fairing_meet_the_fuselage() {
        let f = wing_foil();
        // The wing's root is inside the fuselage or the belly fairing along its whole chord.
        for k in 1..20 {
            let xc = k as f32 / 20.0;
            for side in [1.0f32, -1.0] {
                let p = f.pt(WING_ROOT_X, xc, side, -1.0);
                let in_fuse = half_width_at(p.z, p.y).is_some_and(|w| p.x < w);
                let in_fair = fair_fill(p.z) > 0.0 && fairing_bottom_y(p.z, p.x).is_some_and(|b| p.y > b) && p.y <= by(FAIRING_TOP_H) + 0.01;
                assert!(in_fuse || in_fair, "wing root at {xc} chord, side {side}: {p:?} (d {:.2} h {:.2}) is outside the skin", p.z + ZN, p.y + YG);
            }
        }
        // The fairing's bottom is the published 1.66 m in its middle; it reaches past the wing root.
        let mid = bz(0.5 * (FAIRING_D[0] + FAIRING_D[1]));
        assert!((skin_bottom(mid, 0.0) - by(FAIRING_BOT_H)).abs() < 0.02);
        assert!(FAIRING_D[0] < le_d(WING_ROOT_X) && FAIRING_D[1] > te_d(WING_ROOT_X));
        // Control surfaces: in order, inside the span, the right counts.
        let runs: [&[[f32; 2]]; 5] = [&FLAPS, &AILERONS, &SPOILERS, &DROOP, &SLATS];
        for r in runs {
            for s in r {
                assert!(s[0] < s[1] && s[0] >= WING_ROOT_X && s[1] <= SPAN);
            }
            for p in r.windows(2) {
                assert!(p[0][1] <= p[1][0] + 1e-4);
            }
        }
        // (the spoilers hinge ahead of the flaps' noses; their trailing edges lap over them)
        assert!(FLAPS[2][1] <= AILERONS[0][0] && SPOILERS[7][1] <= FLAPS[2][1]);
        for sp in SPOILERS {
            for k in 0..=10 {
                let s = sp[0] + (sp[1] - sp[0]) * k as f32 / 10.0;
                let f = FLAPS.iter().position(|f| s >= f[0] && s <= f[1]).expect("a spoiler over no flap");
                assert!(spoiler_hinge_xc(s) < XF_FLAP[f] && spoiler_te_xc(s) > XF_FLAP[f] + 0.01, "spoiler at {s}: hinge {} te {} flap nose {}", spoiler_hinge_xc(s), spoiler_te_xc(s), XF_FLAP[f]);
            }
        }
        // The mean dihedral is the gull's, side of body to tip.
        assert!(((wing_mid_h(SPAN) - WING_ROOT_H) / (SPAN - Y_SOB) - DIHEDRAL).abs() < 5e-4, "{}", (wing_mid_h(SPAN) - WING_ROOT_H) / (SPAN - Y_SOB));
        // The pylons sit in the leading-edge devices' gaps.
        let e0 = ENG[0][0];
        let e1 = ENG[1][0];
        assert!(DROOP[1][1] < e0 - 0.5 && SLATS[0][0] > e0 + 0.5);
        assert!(SLATS[2][1] < e1 - 0.5 && SLATS[3][0] > e1 + 0.5);
    }

    #[test]
    fn engines_hang_where_published() {
        let f = wing_foil();
        // Ground clearances 1.05 m and 1.90 m at MRW [AC p37].
        assert!((NAC_LOW_H[0] - 1.05).abs() < 0.01 && (NAC_LOW_H[1] - 1.90).abs() < 0.01);
        for e in 0..2 {
            let lip = inlet(e);
            let x = lip.x;
            let le = bz(le_d(x));
            // The fan cowl ends ahead of the leading edge; the core cowl,
            // behind it, stays under the wing's lower skin.
            assert!(lip.z + FAN_EXIT < le + 0.6, "engine {e}: fan cowl reaches past the leading edge");
            let lower = f.pt(x, ((lip.z + NAC_L * 0.85 - le) / chord(x)).max(0.01), -1.0, -1.0).y;
            assert!(lip.y + NAC_R * 0.55 < lower, "engine {e}: core cowl hits the wing");
            println!("engine {e}: lip {lip:.2}, LE at {:.2}, {:.2} m of fan cowl ahead of it", le, le - (lip.z + FAN_EXIT));
        }
        // The inboard nacelle clears the fuselage and the fairing; the two nacelles clear each other.
        assert!(ENG[0][0] - NAC_R > FAIRING_HALF_W + 4.0);
        assert!(ENG[1][0] - ENG[0][0] > 2.0 * NAC_R + 3.0);
        // The wing gear stands between the fuselage and the inboard engine.
        assert!(WING_TRACK * 0.5 + WING_WHEEL_X + MAIN_TYRE_W < ENG[0][0] - NAC_R);
    }

    #[test]
    fn gear_geometry() {
        // Wheelbase, tracks, the tyres' outer faces 14.34 m apart [pub].
        assert!((WHEELBASE - 28.61).abs() < 0.01);
        assert!((2.0 * WING_AXLE.x - WING_TRACK).abs() < 1e-4 && (2.0 * BODY_AXLE.x - BODY_TRACK).abs() < 1e-4);
        assert!((WING_TRACK + 2.0 * WING_WHEEL_X + MAIN_TYRE_W - 14.34).abs() < 0.02);
        // At rest (squatted) the tyres touch the ground.
        assert!((NOSE_AXLE.y + NOSE_SQUAT - NOSE_TYRE_R - by(0.0)).abs() < 1e-4);
        assert!((WING_AXLE.y + MAIN_SQUAT - MAIN_TYRE_R - by(0.0)).abs() < 1e-4);
        // The weight on the nose gear: 5-12% (the mains' wheels weighted by their count).
        let main = (8.0 * WING_GEAR_D + 12.0 * BODY_GEAR_D) / 20.0;
        let share = (main - ZN) / (main - NOSE_D);
        println!("nose gear share {:.1}%", share * 100.0);
        assert!(share > 0.05 && share < 0.12, "{share}");
        // Rigid legs: each stowed axle as far from its pivot as the extended one.
        for (p, a, s) in [(NOSE_PIVOT, NOSE_AXLE, NOSE_STOWED), (WING_PIVOT, WING_AXLE, WING_STOWED), (BODY_PIVOT, BODY_AXLE, BODY_STOWED)] {
            assert!(((s - p).length() - (a - p).length()).abs() < 0.01, "{p} {a} {s}: {} vs {}", (s - p).length(), (a - p).length());
            // Stowed: inside the skin (above the belly, below the deck it is under), over its well.
            assert!(s.y - MAIN_TYRE_R.max(NOSE_TYRE_R) > skin_bottom(s.z, s.x) - 0.3, "stowed {s} below the skin {}", skin_bottom(s.z, s.x));
            assert!(well(Vec3::new(s.x, skin_bottom(s.z, s.x) + 0.01, s.z)) < 0.0, "no well under stowed {s}");
            assert!(well(Vec3::new(a.x, skin_bottom(a.z, a.x) + 0.01, a.z)) < 0.0 || a.x > 6.0, "no well over extended {a}");
        }
        assert!(NOSE_STOWED.y + NOSE_TYRE_R < DECK_FLOOR_Y - 0.5);
        assert!(BODY_STOWED.y + MAIN_TYRE_R < by(MAIN_DECK_H) - 0.3 && WING_STOWED.y + MAIN_TYRE_R < by(MAIN_DECK_H) - 0.3);
        // Retracting: the nose gear forward, the wing gear inboard, the body gear aft [pub AC p71].
        assert!(NOSE_STOWED.z < NOSE_AXLE.z - 1.0 && WING_STOWED.x < WING_AXLE.x - 2.0 && BODY_STOWED.z > BODY_AXLE.z + 1.0);
    }

    #[test]
    fn the_tail_fits_the_tail_cone() {
        // The tailplane's root and the fin's root chord are inside the tail cone.
        for d in [STAB_LE[0], 0.5 * (STAB_LE[0] + STAB_TE[0]), STAB_TE[0] - 0.2] {
            let s = sec(bz(d));
            assert!(by(STAB_ROOT_H) < s.top - 0.5 && by(STAB_ROOT_H) > s.bot + 0.5, "tailplane root at {d}");
        }
        for d in [FIN_LE[0] + 0.1, FIN_TE[0] - 0.1] {
            assert!(by(FIN_ROOT_H) < sec(bz(d)).top, "fin root at {d}");
        }
        // The tailplane's tip stands about 9.20 m up [pub]; the elevators start outside the cone.
        let tip = stab_sect(STAB_SPAN).le.y;
        assert!((tip - by(9.15)).abs() < 0.1);
        assert!(half_width_at(bz(STAB_TE[0] - 1.0), by(STAB_ROOT_H)).unwrap() < ELEVATORS[0][0] + 0.3);
        assert!(bz(STAB_TE[1]) < bz(D_TAIL) && bz(FIN_TE[1]) < bz(D_TAIL));
    }

    #[test]
    fn flight_deck_envelope_is_consistent() {
        assert!(inside_skin(EYE, 0.4), "eye too near the skin");
        assert!(in_deck(EYE) && in_deck(EYE * Vec3::new(-1.0, 1.0, 1.0)));
        assert!(deck_ceiling(EYE.z) - EYE.y > 0.5, "headroom {}", deck_ceiling(EYE.z) - EYE.y);
        // The envelope fits inside the skin with the lining's clearance.
        let mut z = DECK_FWD_Z;
        while z <= DECK_AFT_Z {
            assert!(deck_ceiling(z) < sec(z).top - LINING);
            assert!(DECK_FLOOR_Y > sec(z).bot + 1.5);
            z += 0.1;
        }
        // The floor clears the nose well; the furniture stations lie inside it.
        assert!(DECK_FLOOR_Y > NOSE_STOWED.y + NOSE_TYRE_R + 0.5);
        for p in [SEAT_L, SEAT_R, Vec3::new(0.0, PANEL_TOP_Y, PANEL_Z), Vec3::new(PANEL_HALF_W, PANEL_BOT_Y, PANEL_Z), Vec3::new(PANEL_HALF_W, PANEL_TOP_Y, PANEL_Z), Vec3::new(0.9, GLARE_Y, GLARE_Z), Vec3::new(0.6, GLARE_Y, GLARE_Z),
                  Vec3::new(PED_HALF_W, PED_TOP_Y, PED_AFT_Z), Vec3::new(OVHD_HALF_W, OVHD_LOW_Y, OVHD_FWD_Z), Vec3::new(OVHD_HALF_W, OVHD_LOW_Y + 0.08, OVHD_AFT_Z), SIDESTICK, Vec3::new(SIDESTICK.x - 0.15, CONSOLE_TOP_Y, SIDESTICK.z)] {
            assert!(in_deck(p) || (p.z < DECK_FWD_Z + 0.4 && inside_skin(p, LINING)), "{p:?} (d {:.2} h {:.2}) outside the flight deck", p.z + ZN, p.y + YG);
        }
        assert!(SEAT_L.y > DECK_FLOOR_Y + 0.3 && EYE.y - SEAT_L.y > 0.7);
        // (the glareshield's lip overhangs the panel's top, a little aft of it)
        assert!(PANEL_Z < EYE.z - 0.5 && PED_LEVER_Z > PANEL_Z && GLARE_Z > PANEL_Z && GLARE_Z < PANEL_Z + 0.2);
        assert!(OVHD_LOW_Y > EYE.y + 0.35);
        assert!(PANEL_TOP_Y < GLARE_Y && PANEL_BOT_Y > PED_TOP_Y - 0.3);
    }

    #[test]
    fn the_pilot_sees_out() {
        // Ahead, ahead-and-up, to the sides: through the windshield.
        for (yaw, pitch) in [(0.0, 0.0), (0.0, 5.0), (0.0, 10.0), (0.0, 20.0), (0.0, -10.0), (-20.0, 0.0), (20.0, 0.0), (-40.0, 0.0), (-40.0, -10.0)] {
            let p = exit(EYE, dir(yaw, pitch));
            assert!(window(p) < -0.01, "yaw {yaw} pitch {pitch}: skin at {p:?} (d {:.2} h {:.2}) is not a window", p.z + ZN, p.y + YG);
        }
        // Out to the left, through the side window.
        for yaw in [-70.0f32, -90.0, -110.0] {
            let p = exit(EYE, dir(yaw, 0.0));
            assert!(window(p) < 0.0, "yaw {yaw}: {p:?} (d {:.2} h {:.2})", p.z + ZN, p.y + YG);
        }
        // Over the glareshield's lip (deck.rs builds it there): the published 19.5° (within a degree), out through the windshield.
        let lip = Vec3::new(EYE.x, GLARE_Y + 0.003, GLARE_Z);
        let d = (lip - EYE).normalize();
        let p = exit(EYE, d);
        let deg = (-d.y).asin().to_degrees();
        println!("over-the-nose view {deg:.1}° down, meeting the skin at d {:.2} h {:.2}", p.z + ZN, p.y + YG);
        assert!(window(p) < 0.0 && (deg - 19.5).abs() < 1.0);
        // Behind, up and down: no window.
        assert!(window(exit(EYE, dir(180.0, 0.0))) > 0.0);
        // (31° up over the windshield's top frame [pub AC p151]: 40° meets the brow.)
        assert!(window(exit(EYE, dir(0.0, 40.0))) > 0.0);
        // The window outlines are on the flight deck section, behind the radome's joint.
        for w in &WINDOWS {
            for v in w.pts {
                let d = if w.view == FRONT { w.gate[0] } else { v[0] };
                assert!((D_RADOME..D_DECK).contains(&d));
            }
        }
    }

    /// Every window's outline, out to its seal, lies on skin that faces the
    /// way it is projected (so the outline is not stretched across a part
    /// of the nose seen edge on), inside its gate, where `window` cuts it;
    /// no two openings overlap, and the posts between them are a frame's
    /// width at least.
    #[test]
    fn windows_sit_on_the_skin_they_face() {
        for (k, w) in WINDOWS.iter().enumerate() {
            let poly = w.pts.map(|v| Vec2::new(v[0], v[1]));
            let c = poly.iter().copied().sum::<Vec2>() / 4.0;
            let mut worst = 1.0f32;
            // the outline grown to the seal's outer edge (fuselage.rs `window_seals`), and the middle
            for i in 0..4 {
                let (a, b) = (poly[i], poly[(i + 1) % 4]);
                let e = (b - a).normalize();
                let out = Vec2::new(e.y, -e.x) * if (a - c).perp_dot(b - c) > 0.0 { 1.0 } else { -1.0 };
                for j in 0..=10 {
                    for (grow, at) in [(WIN_R + 0.035, 1.0f32), (0.0, 1.0), (0.0, 0.5)] {
                        let q = c + (a.lerp(b, j as f32 / 10.0) - c) * at + out * grow;
                        let (p, n) = window_skin_pt(w, q).unwrap_or_else(|| panic!("window {k}: {q} is off the skin"));
                        let facing = if w.view == FRONT { -n.z } else { n.x };
                        worst = worst.min(facing);
                        let d = p.z + ZN;
                        if w.view == FRONT {
                            assert!(d > w.gate[0] + 0.02 && d < w.gate[1] - 0.02, "window {k}: {q} at d {d:.2}, outside its gate");
                        } else {
                            assert!(p.x > w.gate[0] + 0.1, "window {k}: {q} at |x| {:.2}, inside its gate", p.x);
                        }
                        if grow == 0.0 {
                            assert!(window(p) < -WIN_R * 0.9, "window {k}: {q} is not cut ({})", window(p));
                        } else {
                            assert!(window(p) > 0.02, "window {k}: its seal at {q} is in an opening ({})", window(p));
                        }
                    }
                }
            }
            println!("window {k}: the skin under it faces its projection's way by at least {worst:.2}");
            assert!(worst > 0.45, "window {k} lies on skin seen edge on ({worst:.2})");
        }
        // No point of the skin is in two openings, nor within 0.08 m (a post) of a second one
        // (measured in the projections, which only shorten distances along the skin).
        let mut d = 1.5;
        while d < 4.4 {
            for i in 0..=200 {
                let p = fuse_pt(bz(d), PI * 0.5 * i as f32 / 200.0);
                let ins: Vec<f32> = WINDOWS.iter().map(|w| window_one(w, d, p.y + YG, p.x)).collect();
                let open = ins.iter().filter(|&&s| s < 0.0).count();
                assert!(open <= 1, "skin at d {d:.2} h {:.2} is in {open} openings", p.y + YG);
                if open == 1 {
                    assert!(ins.iter().filter(|&&s| s < 0.08).count() == 1, "the post at d {d:.2} h {:.2} is under 0.08 m wide: {ins:?}", p.y + YG);
                }
            }
            d += 0.01;
        }
    }

    /// skin380.wgsl's copies (`window_a380`, `well_a380`, the deck box) are these numbers.
    #[test]
    fn shader_matches() {
        let src = include_str!("../../shaders/skin380.wgsl");
        let r = |v: f32| (v * 1000.0).round() / 1000.0;
        let mut want = vec![format!("const A380_ZN = {ZN:?};"), format!("const A380_YG = {YG:?};"), format!("const A380_WIN_R = {WIN_R:?};")];
        for w in &WINDOWS {
            let p = w.pts;
            want.push(format!("vec4f({:?}, {:?}, {:?}, {:?}), vec4f({:?}, {:?}, {:?}, {:?})", p[0][0], p[0][1], p[1][0], p[1][1], p[2][0], p[2][1], p[3][0], p[3][1]));
            want.push(format!("vec4f({:?}, {:?}, {:?}, 0.0)", w.view as f32, w.gate[0], w.gate[1]));
        }
        want.push(format!("if (p.y < {:?}) {{ d = min(d, sd_box2(vec2f(p.z, p.x), vec4f({:?}, {:?}, {:?}, {:?}))); }}", r(NOSE_WELL_CUT), r(NOSE_WELL[0]), r(NOSE_WELL[1]), NOSE_WELL[2], NOSE_WELL[3]));
        for (cut, b) in [(WING_WELL_CUT, WING_WELL), (BODY_WELL_CUT, BODY_WELL)] {
            want.push(format!("if (p.y < {:?}) {{ d = min(d, sd_box2(vec2f(p.z, abs(p.x)), vec4f({:?}, {:?}, {:?}, {:?}))); }}", r(cut), r(b[0]), r(b[1]), b[2], b[3]));
        }
        // The deck box: half width, floor, forward and aft (body), and its top.
        let top = (0..=40).map(|k| deck_ceiling(DECK_FWD_Z + (DECK_AFT_Z - DECK_FWD_Z) * k as f32 / 40.0)).fold(f32::MIN, f32::max);
        want.push(format!("const A380_DECK = vec4f(3.3, {:?}, {:?}, {:?});", r(DECK_FLOOR_Y), r(DECK_FWD_Z), r(DECK_AFT_Z)));
        want.push(format!("const A380_DECK_TOP = {:?};", r(top + 0.05)));
        let missing: Vec<&String> = want.iter().filter(|t| !src.contains(t.as_str())).collect();
        assert!(missing.is_empty(), "skin380.wgsl lacks (keep it in step with a380::dims):\n{}", missing.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("\n"));
        // (the deck box's half width contains the envelope)
        let mut z = DECK_FWD_Z;
        while z < DECK_AFT_Z {
            assert!((0..30).all(|k| deck_half_w(z, DECK_FLOOR_Y + k as f32 * 0.1) < 3.3));
            z += 0.2;
        }
    }
}
