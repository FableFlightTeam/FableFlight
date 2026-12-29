//! A Piper PA-28-181 Archer III: the 1999 airframe N343MM (serial 2843266),
//! the last of the tapered-wing Cherokee line before glass cockpits, with the
//! 180 hp Lycoming O-360-A4M, a 76 in two-blade fixed-pitch Sensenich
//! propeller, fixed tricycle gear in wheel fairings, the round-inlet
//! glassfibre cowling of the Archer III and its overhead switch panel.
//! Built in Rust like the Cessna, the Robin and the Bonanza (see `c172`,
//! `dr400`, `bonanza`): a lofted superellipse fuselage, the semi-tapered
//! wing, an all-moving stabilator with its anti-servo tab. The cockpit and
//! cabin are in `cabin.rs`.
//!
//! # References (read these before changing the shape or the numbers)
//!
//! - [P] Piper PA-28-181 Archer III Pilot's Operating Handbook, VB-1611
//!   (three-view, limitations, weight and balance, performance, section 7's
//!   panel and overhead switch panel figures).
//!   <https://independentaviation.training/wp-content/uploads/2025/03/Piper-PA-28-181-Archer-III-POH.pdf>
//! - [T] FAA Type Certificate Data Sheet 2A13, revision 48 (PA-28-181:
//!   engine and propeller limits, static rpm, control surface travel,
//!   weights, datum). <https://touringmachine.com/Cherokee/PDFs/Cherokee%20Type%20Certificate%20Data%20Sheet%202A13.pdf>
//! - [A94] AOPA Pilot, November 1994, "Piper Archer III".
//!   <https://www.aopa.org/news-and-media/all-news/1994/november/pilot/piper-archer-iii>
//! - [A98] AOPA Pilot, November 1998, "The New Pipers: Archer III".
//!   <https://www.aopa.org/news-and-media/all-news/1998/november/pilot/the-new-pipers-archer-iii>
//! - [K] Type data sheet for the PA-28-181 Archer III (Korean aviation portal).
//!   <https://www.airportal.go.kr/file/htmlOpen/upload/aircraft/PA-28-181%20Archer%20III.pdf>
//! - [N] Photographs of N343MM itself (paint, antennas, wheel fairings).
//!   <https://airport-data.com/aircraft/N343MM.html>
//! - [W] Photographs of other Archer IIIs on Wikimedia Commons, used for the
//!   shapes the drawing does not give (cowling, inlets, spinner, windows,
//!   wheel fairings, leg fairings, louvres, beads, rivet rows): D-ECFT,
//!   D-ETIV, D-ETPA, PH-AEE, OH-PLL (side views), SE-MHT (from below,
//!   landing, main fairings off), VH-NRP (from ahead).
//!   For example
//!   <https://commons.wikimedia.org/wiki/File:Piper_PA-28-181_Archer_III_(D-ECFT)_01.jpg>;
//!   the others are named "Piper PA-28-181 Archer III" with their
//!   registration there. None of them is N343MM.
//!
//! # The figures used (units as published; metres in the code)
//!
//! | item | value | source |
//! |---|---|---|
//! | span | 35 ft 6 in (10.82 m) | [P] |
//! | length | 24 ft 0 in (7.32 m) | [P] |
//! | height | 7 ft 3.6 in (2.225 m) | [P] |
//! | wing area, aspect ratio | 170 sq ft (15.8 m²); 7.4 (computed) | [P] |
//! | wing | constant 63 in (1.600 m) chord inboard, tapering to 42.2 in (1.072 m) at the tip; NACA 65(2)-415 | [P], [T] |
//! | stabilator span | 12 ft 10.5 in (3.924 m) | [P] |
//! | wheel track, wheelbase | 10 ft 0 in (3.048 m), 6 ft 6.9 in (2.004 m) | [P] |
//! | gear stations | nose 31.0 in, mains 109.7 in aft of the datum | [P] |
//! | datum | 78.4 in ahead of the wing's leading edge (constant section) | [P], [T] |
//! | tyres | 6.00-6 all round; nose 18 psi, mains 24 psi | [P] |
//! | strut extension, static | nose 3.25 in, mains 4.50 in | [P] |
//! | nose wheel steering | 20° each way | [P] |
//! | propeller | 76 in, fixed pitch; static 2240-2340 rpm | [T] |
//! | engine | Lycoming O-360-A4M, 180 bhp at 2700 rpm | [P], [T] |
//! | control travel | ailerons 25° up, 12.5° down; stabilator 14° up, 2° down; its tab 3° up, 12° down; rudder 28° each way; flaps 0, 10, 25, 40° | [T] |
//! | weights | ramp 2558 lb, take-off and landing 2550 lb; empty 1683 lb as equipped ([A98]; 1639 lb in [A94], 1688 lb in [K]) | |
//! | CG range | 88.6-93.0 in at 2550 lb, 82.0-93.0 in at 2050 lb and under | [P] |
//! | arms | front seats 80.5 in, rear seats 118.1, fuel 95.0, baggage 142.8 (200 lb at most) | [P] |
//! | fuel | 50 US gal in two wing tanks, 48 usable | [P] |
//! | speeds (KIAS) | VNE 154, VNO 125, VA 113 at 2550 lb, VFE 102; stall 50 clean, 45 with full flaps | [P] |
//! | load factor | +3.8 g, normal category | [P] |
//!
//! # The book against the simulator
//!
//! Standard day, 2550 lb unless noted; measured by the tests in plane.rs
//! (`performance_is_an_archer`, `an_archer_takes_off_and_lands`,
//! `an_archer_starts_from_cold`), plane/modes.rs (`handling_of_an_archer`)
//! and `--fly-check pa28`. Book figures are [P] section 5 unless marked.
//!
//! | item | book | simulator |
//! |---|---|---|
//! | maximum level speed, sea level | 133 KTAS | 133.4 KTAS at 500 ft, 2699 rpm |
//! | cruise, 75 % at 5000 ft | 125.5 KTAS | 124.8 KTAS |
//! | cruise, 75 % at 7000 ft | 128 KTAS | 126.3 KTAS (full throttle gives 74 % there) |
//! | cruise, 65 % at 7000 ft | 118 KTAS | 119.3 KTAS |
//! | cruise, 55 % at 7000 ft | 107 KTAS | 110.0 KTAS |
//! | fuel flow leaned, 75 / 65 / 55 % | 11.0 / 9.5 / 8.2 gal/h | 10.8 / 9.6 / 8.4 gal/h |
//! | rate of climb, sea level, 76 KIAS | 667 ft/min | 673 ft/min (but 698 at 90 KIAS and 549 at 64: the simulator's best rate is faster than the book's 76) |
//! | service ceiling (100 ft/min) | 14,085 ft | 101 ft/min at 14,085 ft |
//! | glide, 76 KIAS, flaps up | 18.7 nm from 10,000 ft, about 11.4:1 (figure 5-33, read from the chart, at 2250 lb) | 11.4:1 at 2550 lb, propeller windmilling |
//! | stall, flaps up / 40° | 50 / 45 KIAS | flown power off 49.5 / 43.9 KIAS (50.7 / 46.1 by the coefficients) |
//! | static rpm, full throttle | 2240-2340 ([T]) | 2290 rpm; idle 663 rpm |
//! | take-off ground roll, flaps 25° | 1135 ft | 863 ft (about a quarter short) |
//! | take-off over 50 ft, flaps 25° | about 1600 ft | 1908 ft (about a fifth long) |
//! | landing ground roll, flaps 40° | 920 ft | 300 ft from 45 KIAS with full braking |
//! | cold start | left magneto, starter, then the right | fires after about 2 s of the starter; idles at 660-850 rpm |
//!
//! `--fly-check pa28` (at `Spec::mass`, 998 kg): lift-off after 18 s and
//! 252 m at 60 kt; level at full power 122 KIAS at 1500 m; power-off stall
//! at 48 kt.
//!
//! Known discrepancies, left as they are rather than bent to fit:
//! - The take-off roll is short and the climb to 50 ft long. The shared
//!   ground model's rolling resistance (0.025, the project's value for
//!   every type) and the fitted propeller's static thrust decide the roll;
//!   matching both distances would need a propeller map the model does
//!   not have. ([A94] printed 870 ft and 1210 ft; the handbook's 1998
//!   charts and [A98] give the 1135 and 1600 used here.)
//! - The landing roll is a third of the book's (which is also with maximum
//!   braking), even with `brake_mu` 0.35 where the other light types use
//!   0.55. The test touches down at 45 KIAS and brakes at once with the
//!   full weight on the wheels; the real aircraft touches down faster and
//!   brakes poorly while the wing still lifts. Not tuned further: a lower
//!   figure would stop the brakes holding the run-up.
//! - The best rate of climb comes at about 90 KIAS, not 76 (the rate at 76
//!   matches the book).
//! - 75 % power is not quite reached at 7000 ft, so that cruise is 1.7 kt
//!   slow; 55 % cruise is 3 kt fast.
//! - Roll rate (85°/s at 120 kt) and the inertias are estimates: no
//!   measured figures for the type were found.
//!
//! # How the drawing became the model
//!
//! The POH's three-view is a small line drawing and not to one scale: its
//! side view, scaled to the published length, stands 2.52 m to the fin
//! against the published 2.225 m, while the same scale puts the propeller
//! hub and the cabin where photographs have them. So lengths and the
//! fuselage's depth follow the drawing at the length's scale, the fin's
//! height above the tail cone is squeezed (x0.83) to the published height,
//! and everything was then checked against the published span, length,
//! height, track and wheelbase (`tests::dimensions_are_the_archers`).
//! Read from the drawing: the taper begins 2.68 m out (half the half span);
//! the root glove carries the leading edge 0.27 m forward between 1.24 m out
//! and the fuselage side; the outer panel's leading edge sweeps back 0.25 m
//! and its trailing edge forward 0.28 m; flaps from the fuselage to the
//! taper break, ailerons from there to the tip rib (about 16 % chord); the
//! stabilator a plain rectangle about 0.76 m in chord with the tab across
//! most of its trailing edge; fin leading edge swept about 41°, the rudder's
//! hinge and trailing edge raked aft; three windows a side.
//!
//! Estimates (no source to hand; do not read them as data): dihedral 7°
//! (the figure commonly quoted for the Cherokee wing; the front view reads
//! about 6.7°); incidence 2° at the root washing out to -1° at the tip; the
//! stabilator's chord and pivot (25 % of the chord); the spinner 12 in
//! across with its tip 6 in ahead of the datum (that puts the gear, the wing
//! and the tail where the published stations and the 24 ft length need
//! them); the thrust line 1.14 m above the ground at rest, the propeller
//! clearing it by about 0.17 m; the fuselage's width outside (1.12 m); door,
//! baggage door and window outlines (from the drawing and photographs);
//! panel seam and rivet positions (typical of the type, not from drawings);
//! the antennas' places (from photographs of N343MM); the cowling's cheeks,
//! inlets and the two ports on its left, the wheel and leg fairings and the
//! wing tip's rake (all scaled from [W], good to 2-3 cm); inertias.
//!
//! The cowling ahead of the firewall and the wing's tip are drawn with
//! shapes of their own (`skin_pt`, `wing_drawn`); `sec` and `wing_sect`,
//! which the physics, bird strikes and damage use, are not changed by them.
//!
//! Not reproduced: the Piper emblem and the "Archer III" script on the
//! cowling and fin are trademarks and are left off.
//!
//! # Frames
//!
//! Body frame as everywhere: +X right, +Y up, -Z forward, metres, the origin
//! at the reference CG: datum +91 in (between the limits at gross weight,
//! 18 % MAC), 0.93 m above the ground at rest and 0.21 m below the thrust
//! line. `st(s)` turns a station (inches aft of the datum) into body z.
//!
//! # For the agents that come next
//!
//! - Cockpit: `cabin.rs` (`cabin::build`, `PANEL_Z`, `FLOOR_Y`, `EYE`,
//!   `sees_inside`): the 1999 panel with the overhead switch panel, every
//!   primary control clickable (its notes list what is decorative). The
//!   windows are cut by `window()` here (and `window_pa28` in plane.wgsl);
//!   the glass is `glass()` here.
//! - Liveries: `LIVERIES`, drawn by `livery_pa28` in plane.wgsl, gated with
//!   `livery_style()`; pictures from assets/aircraft/liveries/stills.sh.
//! - Flight: `RIG` and `SPEC` below, tuned against the table above. The
//!   keyless start (overhead BATT MASTR, MAG LEFT / MAG RIGHT rockers and the
//!   START button) uses the shared piston model: see `cabin.rs`.
pub mod cabin;

use crate::aircraft::{Engine, Handling, Hole, Hull, Leg, Livery, Part, Piston, Sound, Spec, Tail, Tyre};
use crate::aero::{Ctrl, Foil2d, Fuse, Planform, Rig};
use crate::airframe::*;
use glam::{DVec3, Mat4, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Paint schemes for the aircraft picker, drawn by `livery_pa28` in
/// plane.wgsl.
///
/// The first reproduces N343MM as photographed ([N]): metallic silver over
/// the upper fuselage, cowling, wings and stabilator, a medium-dark metallic
/// blue below, a band of thin dark pinstripes between them from the nose to
/// the tail under the windows, the fin's upper half blue over silver with
/// the pinstripes sloping across it, blue wing tips, the wheel fairings blue
/// below and silver above, and the registration in large slanted light block
/// letters on the blue of the aft fuselage. The colours are matched by eye
/// to the photographs, not to paint codes. The manufacturer's emblem and
/// model script are left off (trademarks).
///
/// The others are fictional, generic schemes of the kind club and private
/// Cherokees wear, not copied from any aircraft; their registrations
/// (N181FB, N428FF) are made up and any match with a real aircraft is
/// unintended. No operator's branding.
///
/// colours: [0] the lower colour or the stripe (w: style, 1 two-tone with
/// pinstripes, 2 white with a cheat line), [1] the upper colour, [2] the
/// pinstripes or the second stripe (w: how metallic the paint is, 0-1),
/// [3] the registration's letters. Linear RGB. `title` is the registration.
pub const LIVERIES: &[Livery] = &[
    Livery {
        name: "N343MM silver & blue",
        colours: [[0.020, 0.075, 0.26, 1.0], [0.52, 0.54, 0.56, 0.0], [0.012, 0.016, 0.035, 0.85], [0.70, 0.73, 0.76, 0.0]],
        title: "N343MM",
        paint: None,
        swatch: [[0.52, 0.54, 0.56], [0.020, 0.075, 0.26]],
        still: include_bytes!("../../../assets/aircraft/liveries/pa28_n343mm.png"),
    },
    Livery {
        name: "Club red",
        colours: [[0.42, 0.012, 0.012, 2.0], [0.80, 0.80, 0.78, 0.0], [0.015, 0.015, 0.018, 0.0], [0.42, 0.012, 0.012, 0.0]],
        title: "N181FB",
        paint: None,
        swatch: [[0.80, 0.80, 0.78], [0.42, 0.012, 0.012]],
        still: include_bytes!("../../../assets/aircraft/liveries/pa28_red.png"),
    },
    Livery {
        name: "Green & cream",
        colours: [[0.012, 0.085, 0.040, 1.0], [0.78, 0.74, 0.60, 0.0], [0.50, 0.36, 0.06, 0.0], [0.78, 0.74, 0.60, 0.0]],
        title: "N428FF",
        paint: None,
        swatch: [[0.78, 0.74, 0.60], [0.012, 0.085, 0.040]],
        still: include_bytes!("../../../assets/aircraft/liveries/pa28_green.png"),
    },
    Livery { name: "None", colours: [[0.0; 4]; 4], title: "", paint: None, swatch: [[0.80, 0.80, 0.78], [0.60, 0.60, 0.60]], still: include_bytes!("../../../assets/aircraft/liveries/pa28_white.png") },
];

pub fn build() -> Model {
    let mut b = Builder::default();
    fuselage(&mut b);
    wings(&mut b);
    tail(&mut b);
    engine(&mut b);
    gear(&mut b);
    glass(&mut b);
    cabin::build(&mut b);
    bake_ao(&mut b.pieces, &AoBake { vox: 0.025, reach: 2.6, rays: 28, open: &|q, pat| cut_by(pat) && window(q) < 0.0 });
    Model::finish(b.pieces)
}

const IN: f32 = 0.0254;
/// The reference CG's station (inches aft of the datum): the body origin.
pub const CG_STA: f32 = 91.0;
/// Body z of station `s` (inches aft of the datum, [P]).
pub const fn st(s: f32) -> f32 {
    (s - CG_STA) * IN
}
/// The thrust line's height (body y) and the ground's with the aircraft at
/// rest on its wheels (both estimates, see the module notes).
pub const THRUST_Y: f32 = 0.21;
pub const GROUND_Y: f32 = -0.93;

const KT: f64 = 1.0 / 1.94384;
const V_NONE: f64 = 1e9;
const LB: f64 = 0.453_592;

/// The Archer's tyres ([P]): 6.00-6 all round, the nose at 18 psi (124 kPa),
/// the mains at 24 psi (165 kPa), all three on air-oil struts; no anti-skid.
/// `brake_mu` 0.35 (the other light types have 0.55) is the small single-disc
/// brakes of the type: an estimate, set so the landing roll is not
/// absurdly short while the brakes still hold a run-up.
const fn tyre(steer: f64) -> Tyre {
    Tyre { wheels: 1, pressure: if steer != 0.0 { 124.0 } else { 165.0 }, caster: 0.0, oleo: true, antiskid: false }
}

const fn leg(at: DVec3, r: f32, travel: f64, k: f64, steer: f64, fold_vn: f64, fold_kick: DVec3, name: &'static str) -> Leg {
    Leg { at, wheel_r: r as f64, travel, k, c: k * 0.1, nf_max: 110_000.0, steer, brakes: at.x != 0.0, mu: 0.9, roll_mu: 0.025, brake_mu: 0.35, fold_vn, fold_kick, name, tyre: tyre(steer) }
}

/// The surface-element rig (aero.rs). Geometry is this model's own: the wing
/// from `wing_sect`, the stabilator and fin from `tail()`'s outlines. The rest:
///
/// - wing section NACA 65(2)-415 ([T]; Abbott & von Doenhoff, Theory of Wing
///   Sections: a ≈ 0.105/deg, α0 ≈ -2.6°, cm ≈ -0.07 for the smooth section;
///   a riveted wing in service has no laminar bucket, hence the plain cd0).
///   `cl_max` and the flaps' extra lift are set to give the handbook's
///   indicated stalling speeds (50 and 45 KIAS), which are higher lift
///   coefficients than the section's own because the airspeed system
///   under-reads at those angles and the simulator's does not: the figures
///   in the cockpit match the book, the true lift does not claim to;
/// - control travel from [T]: ailerons 25° up / 12.5° down, stabilator 14°
///   trailing edge up / 2° down, rudder 28° each way, flaps to 40°;
/// - the stabilator's trim range, the fuselage's coefficients and the
///   downwash are estimates for a low-wing single of this size (Roskam,
///   Airplane Flight Dynamics I, Appendix B as the guide), tuned to the
///   handling harness (plane/modes.rs) and the book's figures.
pub static RIG: Rig = Rig {
    wing_foil: Foil2d { cl_a: 6.0, a0: -0.045, cl_max: 1.72, cd0: 0.0068, cm0: -0.05 },
    wing_strips: 12,
    oswald: 0.82,
    flap: Ctrl { span: [FLAP[0] as f64, FLAP[1] as f64], chord: 0.17, travel: [0.0, 0.6981] },
    flap_dcl_max: 0.50,
    aileron_chord: 0.16,
    aileron_travel: [0.4363, 0.2182],
    elevons: false,
    // The stabilator: a rectangle 3.924 m across and 0.762 m in chord,
    // all-moving (chord 1), its quarter chord at the pivot.
    htail: Planform { root: DVec3::new(0.0, STAB_Y as f64, STAB_PIVOT_Z as f64), tip: DVec3::new(STAB_HALF as f64, STAB_Y as f64, STAB_PIVOT_Z as f64), chord: [STAB_C as f64, STAB_C as f64], incidence: [0.0, 0.0] },
    htail_foil: Foil2d::SYMMETRIC,
    elevator: Ctrl { span: [0.0, STAB_HALF as f64], chord: 1.0, travel: [0.2443, 0.0349] },
    // The anti-servo tab is the trim: it holds the stabilator where the
    // stick force is nil (range an estimate).
    trim: [0.03, 0.14],
    trim_stab: true,
    // The fin and rudder as one surface from the tail cone's top: quarter
    // chords of a 1.10 m root and a 0.44 m tip; the rudder about 38 % of it.
    fin: Planform { root: DVec3::new(0.0, FIN_ROOT_Y as f64, 3.65), tip: DVec3::new(0.0, FIN_TIP_Y as f64, 4.54), chord: [1.10, 0.44], incidence: [0.0, 0.0] },
    fin_foil: Foil2d::SYMMETRIC,
    rudder: Ctrl { span: [0.0, (FIN_TIP_Y - FIN_ROOT_Y) as f64], chord: 0.38, travel: [0.4887, 0.4887] },
    fuse: Fuse { cm_a: 0.22, cn_b: -0.04, cl_b: 0.0, cy_b: -0.25, cl_a: 0.0 },
    // The stabilator sits 4.1 m behind the wing's quarter chord, level with
    // the wake.
    downwash: 0.9,
    eta_tail: 0.9,
    prop_hub: DVec3::new(PROP_HUB.x as f64, PROP_HUB.y as f64, PROP_HUB.z as f64),
    swirl: 0.25,
    ..Rig::BASE
};

pub static SPEC: Spec = Spec {
    rig: Some(&RIG),
    id: 17,
    name: "Piper PA-28-181 Archer III",
    keys: &["pa28", "archer", "pa28-181", "p28a"],
    blurb: "Four-seat low-wing tourer and trainer, 180 hp, fixed gear, overhead switch panel. Docile and honest: 128 kt cruise.",
    origin: None,
    ext: None,
    still: include_bytes!("../../../assets/aircraft/pa28.png"),
    paint: None,
    build,
    // 1683 lb empty as equipped (763 kg, [A98]).
    groups: [("fuselage", 300.0), ("tail", 38.0), ("left wing", 105.0), ("right wing", 105.0), ("engine", 145.0), ("propeller", 17.0), ("gear", 53.0)],
    span: SPAN,
    wing_sect,
    fuse: |z| {
        let s = sec(z);
        (s.top, s.mid, s.bot)
    },
    aileron: AILERON,
    tank: TANK,
    tail: Tail {
        fin_y0: FIN_ROOT_Y,
        fin_h: FIN_TIP_Y - FIN_ROOT_Y,
        rudder_y0: FIN_ROOT_Y,
        rudder_h: FIN_TIP_Y - FIN_ROOT_Y,
        stab_root: 0.12,
        elev_root: 0.12,
        break_z: [2.2, 3.5],
        fin_base: DVec3::new(0.0, FIN_ROOT_Y as f64, 4.0),
        fin_tip: DVec3::new(0.0, FIN_TIP_Y as f64, 4.6),
        stab_tip: DVec3::new(STAB_HALF as f64, STAB_Y as f64, 4.38),
    },
    eye: cabin::EYE,
    eye2: None,
    sees_inside: cabin::sees_inside,
    hotspots: &[],
    contacts: &[
        ([0.0, 0.21, -2.46], Part::Nose),
        ([0.0, -0.30, -1.7], Part::Nose),
        ([0.0, 0.43, -1.6], Part::Nose),
        ([-0.42, 0.10, -1.7], Part::Nose),
        ([0.42, 0.10, -1.7], Part::Nose),
        ([0.0, -0.45, -0.6], Part::Belly),
        ([0.0, -0.46, 0.5], Part::Belly),
        ([0.0, -0.45, 1.5], Part::Belly),
        ([-0.56, 0.10, -0.4], Part::Side),
        ([0.56, 0.10, -0.4], Part::Side),
        ([-0.54, 0.10, 1.0], Part::Side),
        ([0.54, 0.10, 1.0], Part::Side),
        ([0.0, 0.81, 0.1], Part::Roof),
        ([0.0, 0.58, 1.9], Part::Roof),
    ],
    tail_pts: &[[0.0, -0.40, 2.2], [0.0, -0.28, 3.6], [0.0, -0.21, 4.5], [0.0, 0.40, 3.4]],
    wing_st: [0.7 / SPAN, 1.7 / SPAN, 2.7 / SPAN, 3.8 / SPAN, 4.9 / SPAN],
    hard: [
        DVec3::new(0.0, 0.21, -2.464),
        DVec3::new(-5.41, 0.26, 0.40),
        DVec3::new(5.41, 0.26, 0.40),
        DVec3::new(0.0, -0.21, 4.52),
        DVec3::new(0.0, FIN_TIP_Y as f64, 4.70),
        DVec3::new(0.0, -0.46, 0.5),
        DVec3::new(0.0, (THRUST_Y - PROP_R) as f64, PROP_HUB.z as f64),
    ],
    // Fixed gear on air-oil struts. The spring rates are set so the struts
    // sit compressed at rest by about what leaves the handbook's extension
    // showing (an estimate: no strut curves to hand): 0.08 m at the nose,
    // 0.06 m at the mains at a mid weight.
    gear: &[
        leg(DVec3::new(0.0, NOSE_GROUND as f64, NOSE_AXLE.z as f64), NOSE_R, 0.15, 30_000.0, 1.0, 4.0, DVec3::new(-0.6, 0.0, 0.0), "NOSE GEAR"),
        leg(DVec3::new(-MAIN_AXLE.x as f64, MAIN_GROUND as f64, MAIN_AXLE.z as f64), MAIN_R, 0.14, 62_000.0, 0.0, 6.0, DVec3::new(0.4, 0.0, 0.5), "LEFT MAIN GEAR"),
        leg(DVec3::new(MAIN_AXLE.x as f64, MAIN_GROUND as f64, MAIN_AXLE.z as f64), MAIN_R, 0.14, 62_000.0, 0.0, 6.0, DVec3::new(0.4, 0.0, -0.5), "RIGHT MAIN GEAR"),
    ],
    hull: Hull { k: 55_000.0, c: 8_000.0, nf_max: 110_000.0, drag: 2800.0 },
    hole: Hole { fus: [0.56, 0.62, 0.17, 0.45], wing: [-0.30, 0.10, 0.16, 0.07], stab: [STAB_Y, 0.04, STAB_HALF], fin: [FIN_ROOT_Y, FIN_TIP_Y - FIN_ROOT_Y, 0.06, 0.035], pods: [[0.0; 3]; 2] },
    // 1683 lb empty ([A98]'s figure for a 1998-99 Archer III as equipped;
    // [A94] gives 1639 lb standard, [K] 1688 lb), two aboard (170 kg) and
    // half the usable fuel (65 kg): 2200 lb. The book's figures are at
    // 2550 lb, so the tests in plane.rs load it to that.
    mass: 1683.0 * LB + 170.0 + 65.0,
    // 48 US gal usable of avgas (2.72 kg/gal). The flow grows with the
    // power and with the mixture (plane.rs: x0.7 at the lean end, x1 full
    // rich): 16.5 gal/h at full rich take-off power (an estimate), 2.2 at
    // idle. Leaned, that gives 10.8 gal/h at 75 %, 9.6 at 65 % and 8.4 at
    // 55 %, against the handbook's 11.0, 9.5 and 8.2 ([P]); full rich at
    // 75 % it burns 12.9.
    fuel_kg: 48.0 * 2.72,
    fuel_flow: [2.2 * 2.72 / 3600.0, 16.5 * 2.72 / 3600.0, 19.0 * 2.72 / 3600.0],
    // Two up front included (at 80.5 in); the rear seats are at 118.1 in
    // and the baggage at 142.8 in ([P]): about 0.8 m aft of the reference
    // CG between them. The most it may carry with full fuel: 2550 lb less
    // the empty weight and 288 lb of fuel.
    payload: [170.0, (2550.0 - 1683.0 - 288.0) * LB, 0.8],
    // MAC 58.5 in (1.487 m, from the planform), its leading edge at 80.5 in:
    // the reference CG 91 in is 18 % of it, the limits 82.0 in (2.5 %, at
    // 2050 lb and under; 88.6 in, 14 %, at 2550 lb) and 93.0 in (21 %). The
    // fuel at 95.0 in sits 0.10 m behind.
    mac: 1.487,
    cg: [0.18, 0.025, 0.214],
    fuel_arm: 0.10,
    // (pitch, yaw, roll) kg m²: the Cherokee 180's figures as quoted in the
    // textbooks (Ixx 1070, Iyy 1249, Izz 2312 slug ft², after McCormick;
    // recalled, not re-read for this model: treat as estimates).
    inertia: DVec3::new(1693.0, 3135.0, 1451.0),
    wing_area: 15.79,
    b: 10.82,
    // Aspect ratio 7.4, Oswald about 0.80 (k = 1/(pi e A) = 0.0538; the
    // rig below uses 0.82); lift slope by
    // Helmbold for A 7.4. CD0 from the handbook's 133 KTAS at sea level on
    // 180 hp with the propeller below at about 80 %: 0.031 on the
    // coefficients; the rig (`RIG`) adds the wing's own profile drag as the
    // lift rises, so the figure here was then set by the cruise and maximum
    // speed tests. Fixed gear: its drag is part of CD0. The flaps' drag
    // (`cd_flap`) is set by the full-flap glide and the flaps-25 take-off,
    // not by data.
    cl0: 0.33,
    cl_a: 4.65,
    cd0: 0.0300,
    k_ind: 0.0538,
    cd_gear: 0.0,
    cd_flap: [0.008, 0.030],
    flap_cl: 0.50,
    stall_alpha: 0.30,
    stall_flap: 0.03,
    stall_slat: 0.0,
    alpha_trim: 0.26,
    mcrit: 0.0,
    cd_wave: 0.0,
    spoiler_cd: 0.0,
    spoiler_cl: 0.0,
    chute: None,
    canopy_q: None,
    // The manual flap lever between the seats: 0, 10, 25, 40° ([T]); as
    // quick as the pilot's arm. VFE 102 KIAS for any extension ([P]).
    flaps: &[0.0, 10.0, 25.0, 40.0],
    vfe: &[V_NONE, 102.0 * KT, 102.0 * KT, 102.0 * KT],
    flap_rate: 1.0 / 2.0,
    slats_at: 0,
    lever: None,
    gear_rate: 0.0,
    electric_actuators: false,
    // VNE 154 KIAS ([P]); flutter is left a margin past it.
    vne: 154.0 * KT,
    mmo: 0.0,
    flutter_v: 175.0 * KT,
    inlet_mach: 0.0,
    dry_mach: 0.0,
    // Normal category: +3.8 g ([P]); failure at 1.5 times that.
    g_limit: 3.9,
    g_break: 5.8,
    fbw_g: 0.0,
    // The rudder pedals steer the nose wheel 20° each way ([P]).
    steer_max: 0.349,
    steer_fade: 0.0,
    // 180 hp at 2700 rpm on the 76 in fixed-pitch Sensenich. The blade
    // curves are fitted, not Sensenich data: static about 2290 rpm at full
    // throttle ([T]: 2240-2340), 2700 rpm at the handbook's 133 KTAS top
    // speed at sea level (efficiency about 0.82 there and roughly 0.7 in
    // the climb at 76 kt, worked from these curves, not from measurements),
    // about 2310 N (520 lbf) static.
    engine: Engine::Piston(Piston {
        power: 134_226.0,
        w_rated: 2700.0 * std::f64::consts::TAU / 60.0,
        prop_d: 1.930,
        ct0: 0.0933,
        cp0: 0.0637,
        j_t: 1.1017,
        j_p: 1.45,
        prop_i: 2.6,
        static_thrust: 2310.0,
        fric0: 15.0,
        fric1: 35.0,
        blade_break_y: PROP_HUB.y + 0.42,
        governor: None,
    }),
    // The Robin's as a start (the same engine in a lighter airframe):
    // steadier in pitch and heavier in roll, as the Cherokees are.
    handling: Handling {
        q_ref: 2300.0,
        a_max: 2.6,
        damp_v: 68.0,
        ad_min: 0.3,
        ad_max: 2.6,
        pitch_k: 7.5,
        pitch_k_lost: 2.0,
        pitch_ctl: 0.60,
        alpha_ctl: 0.26,
        pitch_d: 3.2,
        roll_ctl: 4.4,
        roll_d: 4.2,
        roll_beta: 0.9,
        roll_clean: 1.0,
        yaw_ctl: 1.3,
        yaw_beta: 4.4,
        yaw_d: 2.4,
        dihedral: 0.45,
        adverse: 0.3,
        stall_pitch: 0.8,
        stall_drop: 1.2,
        stall_yaw: 2.0,
    },
    // About 125 kt in the cruise; a 66 kt final with full flaps ([P]).
    cruise: 64.0,
    approach: (34.0, 3),
    cam_dist: 15.0,
    shadow_r: 6.8,
    rotor: None,
    floats: false,
    sound: Sound::Piston,
};

// ---------------------------------------------------------------- fuselage

/// Fuselage cross-section keys: station z, half width, top, waist height,
/// bottom, squareness of the upper and the lower half (read from [P]'s
/// three-view as the module notes describe; widths from its plan view and
/// the published 41.5 in cabin).
const FUSE: [[f32; 7]; 32] = [
    [-2.150, 0.285, 0.375, 0.200, 0.030, 2.2, 2.2], // nose bowl lip
    [-2.130, 0.335, 0.395, 0.195, -0.015, 2.2, 2.2], // nose face
    [-2.090, 0.360, 0.405, 0.190, -0.060, 2.3, 2.3],
    [-2.000, 0.390, 0.415, 0.180, -0.125, 2.4, 2.4],
    [-1.850, 0.422, 0.425, 0.160, -0.215, 2.5, 2.5],
    [-1.650, 0.455, 0.435, 0.130, -0.310, 2.6, 2.6],
    [-1.450, 0.485, 0.445, 0.105, -0.375, 2.7, 2.7],
    [-1.250, 0.505, 0.455, 0.090, -0.415, 2.8, 2.8],
    [-1.050, 0.520, 0.465, 0.085, -0.435, 2.9, 2.9], // firewall
    [-0.930, 0.528, 0.478, 0.088, -0.440, 3.0, 3.0], // windshield base
    [-0.760, 0.540, 0.560, 0.092, -0.445, 3.1, 3.0],
    [-0.600, 0.548, 0.650, 0.096, -0.447, 3.2, 3.0],
    [-0.440, 0.555, 0.725, 0.100, -0.449, 3.3, 3.0],
    [-0.280, 0.560, 0.780, 0.100, -0.450, 3.4, 3.0],
    [-0.100, 0.562, 0.808, 0.100, -0.450, 3.4, 3.0],
    [0.080, 0.562, 0.815, 0.100, -0.450, 3.4, 3.0], // cabin top
    [0.350, 0.560, 0.795, 0.100, -0.452, 3.4, 3.0],
    [0.700, 0.552, 0.733, 0.100, -0.458, 3.4, 3.0],
    [1.000, 0.540, 0.693, 0.100, -0.465, 3.3, 3.0],
    [1.280, 0.520, 0.656, 0.100, -0.470, 3.2, 2.9], // wing trailing edge
    [1.600, 0.485, 0.614, 0.091, -0.445, 3.1, 2.8],
    [1.900, 0.440, 0.574, 0.083, -0.420, 2.9, 2.7],
    [2.200, 0.390, 0.534, 0.075, -0.396, 2.8, 2.6],
    [2.500, 0.340, 0.494, 0.066, -0.372, 2.7, 2.6],
    [2.800, 0.290, 0.455, 0.058, -0.348, 2.6, 2.5],
    [3.100, 0.240, 0.415, 0.050, -0.324, 2.5, 2.5],
    [3.400, 0.195, 0.375, 0.041, -0.300, 2.4, 2.4],
    [3.700, 0.155, 0.335, 0.033, -0.276, 2.4, 2.4],
    [4.000, 0.120, 0.296, 0.025, -0.252, 2.3, 2.3],
    [4.250, 0.092, 0.262, 0.018, -0.232, 2.3, 2.3],
    [4.400, 0.072, 0.243, 0.012, -0.220, 2.2, 2.2],
    [4.524, 0.040, 0.226, 0.008, -0.210, 2.0, 2.0], // tail cone end
];
pub const TAIL_Z: f32 = 4.524;
/// The firewall and the cowling's aft edge.
pub const FIREWALL_Z: f32 = -1.050;
/// Where the tail cone joins the cabin section, behind the baggage bulkhead.
pub const TAILCONE_Z: f32 = 1.750;
/// The spinner's tip: 6 in ahead of the datum (see the module notes).
pub const SPINNER_TIP_Z: f32 = st(-6.0);

#[derive(Clone, Copy, Debug)]
pub struct Sec {
    pub w: f32,
    pub top: f32,
    pub mid: f32,
    pub bot: f32,
    pub nt: f32,
    pub nb: f32,
}

/// Monotone cubic through the fuselage's keys (no overshoot between stations).
fn pchip(col: usize, z: f32) -> f32 {
    keyed(&FUSE, col, z)
}
/// Monotone cubic through column `col` of a table of keys at `k[i][0]`.
fn keyed<const N: usize>(k: &[[f32; N]], col: usize, z: f32) -> f32 {
    let n = k.len();
    if z <= k[0][0] {
        return k[0][col];
    }
    if z >= k[n - 1][0] {
        return k[n - 1][col];
    }
    let i = (0..n - 1).find(|&i| z < k[i + 1][0]).unwrap_or(n - 2);
    let h = |i: usize| k[i + 1][0] - k[i][0];
    let d = |i: usize| (k[i + 1][col] - k[i][col]) / h(i);
    let slope = |i: usize| -> f32 {
        if i == 0 || i == n - 1 {
            return if i == 0 { d(0) } else { d(n - 2) };
        }
        let (a, b) = (d(i - 1), d(i));
        if a * b <= 0.0 {
            0.0
        } else {
            let (w1, w2) = (2.0 * h(i) + h(i - 1), h(i) + 2.0 * h(i - 1));
            (w1 + w2) / (w1 / a + w2 / b)
        }
    };
    let t = (z - k[i][0]) / h(i);
    let (y0, y1, m0, m1) = (k[i][col], k[i + 1][col], slope(i) * h(i), slope(i + 1) * h(i));
    let (t2, t3) = (t * t, t * t * t);
    (2.0 * t3 - 3.0 * t2 + 1.0) * y0 + (t3 - 2.0 * t2 + t) * m0 + (-2.0 * t3 + 3.0 * t2) * y1 + (t3 - t2) * m1
}
pub fn sec(z: f32) -> Sec {
    Sec { w: pchip(1, z), top: pchip(2, z), mid: pchip(3, z), bot: pchip(4, z), nt: pchip(5, z), nb: pchip(6, z) }
}
/// Where the cowling's front face stands, and where its shape has run out
/// into the plain sections (`skin_pt`).
pub const COWL_FACE_Z: f32 = -2.085;
const COWL_AFT_Z: f32 = -1.35;
/// The rounding of the face's outer edge.
const COWL_LIP: f32 = 0.018;

/// The skin's outline at station z, as `sec_pt`, with the cowling's own
/// shape ahead of `COWL_AFT_Z`: from photographs of the type ([W]) the
/// round inlets stand at the front of two cheeks either side of the
/// spinner, with a shallow valley between them on top, which run out into
/// the plain section ahead of the firewall. Only what is drawn: `sec` (the
/// drag, bird strikes, contacts) is unchanged.
pub fn skin_pt(z: f32, th: f32) -> Vec2 {
    let plain = sec(z);
    let p = sec_pt(&plain, th);
    if z >= COWL_AFT_Z {
        return p;
    }
    let z = z.max(COWL_FACE_Z);
    // (the face stands behind the drawing's nose: its outline is drawn back with it)
    let s = sec(z - 0.045 * (1.0 - smoothstep(COWL_FACE_Z, -1.80, z)));
    let c = Vec2::new(0.0, plain.mid);
    let d = p - c;
    let r0 = d.length();
    if r0 < 1e-5 {
        return p;
    }
    let u = d / r0;
    // The core round the spinner, widening quickly into the section.
    let t = ((z - COWL_FACE_Z) / 0.50).clamp(0.0, 1.0);
    let w = 0.20 + (s.w - 0.20) * (1.0 - (1.0 - t) * (1.0 - t)).sqrt();
    let (h, n) = if u.y > 0.0 { (s.top - c.y, s.nt) } else { (c.y - s.bot, s.nb) };
    let core = ((u.x.abs() / w).powf(n) + (u.y.abs() / h).powf(n)).powf(-1.0 / n);
    // The cheek: a round tube at the inlet, growing taller going aft.
    let k = smoothstep(COWL_FACE_Z, -1.60, z);
    let mix = |a: f32, b: f32| a + (b - a) * k;
    let (cx, cy) = (mix(INLET[0], s.w * 0.62), mix(INLET[1], s.mid + 0.05));
    let rx = mix(CHEEK_R, s.w - cx).max(s.w - cx);
    let ry = mix(CHEEK_R, 0.85 * (s.top - cy));
    let f = |r: f32| {
        let q = c + u * r;
        let a = r - core;
        let b = (Vec2::new((q.x.abs() - cx) / rx, (q.y - cy) / ry).length() - 1.0) * rx.min(ry);
        let kk = 0.07;
        let m = (kk - (a - b).abs()).max(0.0) / kk;
        a.min(b) - m * m * kk * 0.25
    };
    let mut hi = 0.80;
    while hi > 0.02 && f(hi - 0.01) > 0.0 {
        hi -= 0.01;
    }
    let mut lo = hi - 0.01;
    for _ in 0..16 {
        let m = (lo + hi) * 0.5;
        if f(m) > 0.0 { hi = m } else { lo = m }
    }
    let e = smoothstep(-1.78, COWL_AFT_Z, z);
    let mut r = lo * (1.0 - e) + r0 * e;
    let q = 1.0 - (z - COWL_FACE_Z) / COWL_LIP;
    if q > 0.0 {
        r -= COWL_LIP * (1.0 - (1.0 - q * q).max(0.0).sqrt());
    }
    c + u * r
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
    let p = skin_pt(z, th);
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
    let (mut a, mut b) = (0.0f32, PI);
    for _ in 0..30 {
        let m = (a + b) * 0.5;
        if skin_pt(z, m).y > y { a = m } else { b = m }
    }
    (a + b) * 0.5
}
/// Point on the skin at station z, height y, on side sx (+1 right), lifted by `off`.
pub fn on_side(z: f32, y: f32, sx: f32, off: f32) -> (Vec3, Vec3) {
    let th = fuse_th(z, y);
    let (mut p, mut n) = (fuse_pt(z, th), fuse_n(z, th));
    p.x *= sx;
    n.x *= sx;
    (p + n * off, n)
}
/// Height of the lower skin at station z, lateral position x.
pub fn fuse_bottom_y(z: f32, x: f32) -> f32 {
    let s = sec(z);
    let x = x.abs().min(s.w * 0.999);
    let (mut a, mut b) = (FRAC_PI_2, PI);
    for _ in 0..30 {
        let m = (a + b) * 0.5;
        if sec_pt(&s, m).x > x { a = m } else { b = m }
    }
    sec_pt(&s, (a + b) * 0.5).y
}
/// Half width of the fuselage at station z, height y (0 above or below it).
pub fn fuse_half(z: f32, y: f32) -> f32 {
    let s = sec(z);
    if y > s.top || y < s.bot {
        return 0.0;
    }
    let (h, n) = if y > s.mid { (s.top - s.mid, s.nt) } else { (s.mid - s.bot, s.nb) };
    s.w * (1.0 - ((y - s.mid).abs() / h).powf(n)).max(0.0).powf(1.0 / n)
}


/// Signed distance to the nearest window opening (negative inside), body
/// frame: the one-piece windshield and three windows a side (the same on
/// both sides; on the right the first is in the cabin door). Keep in step
/// with `window_pa28` in plane.wgsl.
pub fn window(p: Vec3) -> f32 {
    let zy = Vec2::new(p.z, p.y);
    let ws = [Vec2::new(WS[0][0], WS[0][1]), Vec2::new(WS[1][0], WS[1][1]), Vec2::new(WS[2][0], WS[2][1]), Vec2::new(WS[3][0], WS[3][1]), Vec2::new(WS[4][0], WS[4][1])];
    let mut d = sd_poly(zy, &ws) + 0.01;
    // The header: the glass ends where the roof begins, further forward on
    // the centre line than at the posts.
    d = d.max(p.z - (HEADER_Z + HEADER_K * p.x * p.x));
    if p.x.abs() > 0.30 && p.y < 0.76 {
        // The first window's forward edge runs parallel to the windshield's
        // aft edge, a slim post between them.
        let w1 = [Vec2::new(W1[0][0], W1[0][1]), Vec2::new(W1[1][0], W1[1][1]), Vec2::new(W1[2][0], W1[2][1]), Vec2::new(W1[3][0], W1[3][1]), Vec2::new(W1[4][0], W1[4][1])];
        d = d.min(sd_poly(zy, &w1) - WIN_R);
        for w in WINDOWS {
            d = d.min(sd_rect(zy, Vec2::new(w[0], w[1]), Vec2::new(w[2], w[3])) - WIN_R);
        }
    }
    d
}
/// The windshield in side view (z, y): its lower forward corner on the
/// cowl's top, the foot of the post, the post's top, and up past the roof
/// (the glass runs over the top between the posts).
pub const WS: [[f32; 2]; 5] = [[-0.93, 0.44], [-0.55, 0.30], [-0.235, 0.72], [-0.20, 0.86], [-0.97, 0.86]];
/// The first side window (z, y): the straight edges of its rounded outline.
pub const W1: [[f32; 2]; 5] = [[-0.27, 0.36], [0.41, 0.36], [0.41, 0.625], [-0.115, 0.625], [-0.285, 0.385]];
/// The second and third windows, each side: z0, y0, z1, y1 of the rounded
/// rectangle's straight edges (the corners round off by `WIN_R` beyond them).
pub const WINDOWS: [[f32; 4]; 2] = [[0.615, 0.30, 1.06, 0.545], [1.27, 0.265, 1.60, 0.41]];
/// (Sizes scaled from side views of three Archer IIIs, [W], averaging a view
/// from ahead of the beam with one from behind it: 0.74 x 0.34 m, 0.53 x
/// 0.32 and 0.41 x 0.23, good to some 3 cm.)
pub const WIN_R: f32 = 0.05;
/// The windshield's top edge: its station on the centre line, and how far
/// aft it runs per square metre out (an estimate from photographs).
pub const HEADER_Z: f32 = -0.42;
pub const HEADER_K: f32 = 0.60;
/// Signed distance to a rectangle from `lo` to `hi`.
pub fn sd_rect(p: Vec2, lo: Vec2, hi: Vec2) -> f32 {
    let c = (lo + hi) * 0.5;
    let h = (hi - lo) * 0.5;
    let q = (p - c).abs() - h;
    q.max(Vec2::ZERO).length() + q.x.max(q.y).min(0.0)
}

/// The cabin door, the only one, on the right (z, y outline), hinged on its
/// forward edge; it opens onto the wing walk.
pub const DOOR: [[f32; 2]; 5] = [[-0.50, -0.17], [0.52, -0.17], [0.52, 0.77], [-0.16, 0.77], [-0.52, 0.30]];
/// The baggage door on the right, behind the wing: z from, z to; y from, y to
/// (20 in by 22 in in [P]; its place from photographs).
pub const BAGGAGE: [f32; 4] = [1.18, 1.69, -0.37, 0.17];

// Landing gear geometry (body frame; right side for the mains).
pub const NOSE_R: f32 = 0.222;
pub const MAIN_R: f32 = 0.222;
/// Where the tyres touch the ground with the struts fully out: a little
/// below `GROUND_Y`, where they rest compressed under the aircraft's weight.
pub const NOSE_GROUND: f32 = -1.00;
pub const MAIN_GROUND: f32 = -0.99;
/// The axles at the published stations ([P]: 31.0 and 109.7 in) and track.
pub const NOSE_AXLE: Vec3 = Vec3::new(0.0, NOSE_GROUND + NOSE_R, st(31.0));
pub const MAIN_AXLE: Vec3 = Vec3::new(1.524, MAIN_GROUND + MAIN_R, st(109.7));
/// The propeller's plane, 76 in across, and the 12 in spinner (estimate).
pub const PROP_HUB: Vec3 = Vec3::new(0.0, THRUST_Y, -2.19);
pub const PROP_R: f32 = 0.965;
pub const SPINNER_R: f32 = 0.152;

/// The seam between the cowling's upper and lower halves (drawn in the
/// shader; fasteners here).
pub const COWL_SPLIT_Y: f32 = 0.10;

fn fuselage(b: &mut Builder) {
    // Stations: finer round the nose bowl, the windshield and the tail cap.
    let mut zs = Vec::new();
    let mut z = COWL_FACE_Z;
    while z < TAIL_Z - 0.005 {
        zs.push(z);
        z += if z < COWL_FACE_Z + COWL_LIP { 0.0030 } else if z < -1.95 { 0.010 } else if z < COWL_AFT_Z { 0.020 } else if z < -0.1 && z > -1.0 { 0.025 } else if z > 4.3 { 0.015 } else { 0.035 };
    }
    zs.push(TAIL_Z);
    for split in [FIREWALL_Z, TAILCONE_Z] {
        let k = zs.iter().position(|&z| z > split).unwrap();
        zs[k - 1] = split;
    }
    const NT: usize = 112; // round one side, top to keel
    let rows: Vec<Vec<SP>> = zs
        .iter()
        .map(|&z| {
            let mut arc = 0.0;
            let mut prev = skin_pt(z, 0.0);
            (0..=NT)
                .map(|k| {
                    let th = k as f32 / NT as f32 * PI;
                    let p = skin_pt(z, th);
                    arc += (p - prev).length();
                    prev = p;
                    (Vec3::new(p.x, p.y, z), [z, arc], 0.0)
                })
                .collect()
        })
        .collect();
    let mut full = Mesh::default();
    full.grid(&WHITE, &rows, false, false);
    let nc = NT + 1;
    let row_of = |z: f32| zs.iter().position(|&q| (q - z).abs() < 1e-6).unwrap();
    let sub = |r0: usize, r1: usize, pattern: f32| -> Mesh {
        let mut m = Mesh::default();
        m.v = full.v[r0 * nc..(r1 + 1) * nc].to_vec();
        for v in &mut m.v {
            v.mat[1] = pattern;
        }
        for i in r0..r1 {
            for j in 0..nc - 1 {
                let a = ((i - r0) * nc + j) as u32;
                let c = a + nc as u32;
                m.i.extend([a, c, a + 1, a + 1, c, c + 1]);
            }
        }
        // The left half is the mirror image, its surface coordinate negative.
        let mut l = m.mirror_x();
        for v in &mut l.v {
            v.uv[1] = -v.uv[1];
        }
        m.append(&l);
        m
    };
    let (rf, rt) = (row_of(FIREWALL_Z), row_of(TAILCONE_Z));
    let mut cowl = sub(0, rf, pat::COWL);
    nose_face(&mut cowl);
    let mut cabin = sub(rf, rt, pat::FUSE);
    let mut tailcone = sub(rt, zs.len() - 1, pat::FUSE);
    let s = sec(TAIL_Z);
    // Its moulded end cap, rounded off.
    let from = tailcone.v.len();
    tailcone.patch(&WHITE.pat(pat::FUSE), 8, 48, false, |a, t| {
        let (sn, cs) = (a * FRAC_PI_2).sin_cos();
        let p = sec_pt(&s, t * TAU);
        (Vec3::new(p.x * cs, s.mid + (p.y - s.mid) * cs, TAIL_Z + 0.055 * sn), [TAIL_Z + 0.055 * sn, 0.3], 0.0)
    });
    face_out(&mut tailcone, from, |_| Vec3::new(0.0, s.mid, TAIL_Z - 0.03));

    // Cowling: the glassfibre upper and lower halves meet along each side
    // (quarter-turn fasteners on the seam) and are screwed to the firewall's
    // flange; the oil filler door on top, right of the centre line.
    for sx in [-1.0f32, 1.0] {
        let mut z = -1.98;
        while z < FIREWALL_Z - 0.04 {
            let (p, n) = on_side(z, COWL_SPLIT_Y + 0.016, sx, 0.0005);
            cowl.screw(&SCREW_STEEL, p, n, 0.0065, z * 13.0 + sx);
            z += 0.14;
        }
        for k in 0..9 {
            let y = 0.40 - k as f32 * 0.095;
            let (p, n) = on_side(FIREWALL_Z - 0.02, y, sx, 0.0005);
            cowl.screw(&SCREW_PAINT, p, n, 0.0055, y * 7.0 + sx);
        }
    }
    for z in [-1.60f32, -1.42] {
        let x = 0.20;
        let p = Vec3::new(x, fuse_top(z, x) + 0.0005, z);
        cowl.screw(&SCREW_STEEL, p, Vec3::Y, 0.008, z * 3.0);
    }
    // The cooling air's way out: the open gap under the cowl at the firewall.
    let gap = mt(mat::BLACK, 0.012, 0.012, 0.012);
    cowl.patch(&gap, 12, 2, true, |a, c| {
        let x = -0.30 + 0.60 * a;
        let z = FIREWALL_Z - 0.20 + 0.19 * c;
        (Vec3::new(x, fuse_bottom_y(z, x) - 0.0025, z), [a, c], 0.0)
    });

    // The wing-root fairings: a narrow concave strip between the fuselage
    // side and the wing's upper skin from the glove to the trailing edge.
    let f = wing_foil();
    for sx in [-1.0f32, 1.0] {
        let mut fl = Mesh::default();
        let k0 = wing_sect(0.58);
        let (za, zb) = (k0.le.z + 0.03, k0.le.z + k0.c - 0.02);
        let at = |a: f32, t: f32| -> SP {
            let z = za + (zb - za) * a;
            let r = 0.02 + 0.03 * (a * PI).sin().max(0.0).powf(0.6);
            let x0 = 0.56;
            let up = wing_top(&f, x0, z);
            let hw = fuse_half(z, up.y + r).max(0.2);
            let pa = Vec3::new(hw, up.y + r, z);
            let pb = wing_top(&f, hw + r, z);
            let c = Vec3::new(hw, pb.y, z);
            let p = pa * (1.0 - t) * (1.0 - t) + c * 2.0 * t * (1.0 - t) + pb * t * t;
            (Vec3::new(p.x * sx, p.y + 0.002, p.z), [z, t], 0.0)
        };
        fl.patch(&WHITE.pat(pat::FUSE), 40, 6, sx < 0.0, at);
        for k in 1..20 {
            let (p, _, _) = at(k as f32 / 20.0, 0.97);
            fl.screw(&SCREW_PAINT, p + Vec3::Y * 0.001, Vec3::Y, 0.0035, p.z * 9.0 + sx);
        }
        cabin.append(&fl);
    }

    // Belly and tail cone inspection plates.
    for &(z, r) in &[(-0.55f32, 0.06f32), (1.55, 0.06), (2.45, 0.055), (3.35, 0.05)] {
        let p = Vec3::new(0.0, sec(z).bot - 0.0012, z);
        inspection_plate(if z > TAILCONE_Z { &mut tailcone } else { &mut cabin }, p, Vec3::NEG_Y, Vec3::Z, r, 6);
    }
    for sx in [-1.0f32, 1.0] {
        let (p, n) = on_side(3.75, 0.06, sx, 0.0012);
        inspection_plate(&mut tailcone, p, n, Vec3::Y, 0.05, 6);
    }

    // The cabin door (right): its handle by the aft edge, the second latch
    // at the top, two hinges on the forward edge.
    let (p, n) = on_side(0.44, 0.16, 1.0, 0.004);
    let rot = Quat::from_rotation_arc(Vec3::X, n);
    cabin.rbox(&CHROME, p, Vec3::new(0.004, 0.012, 0.055), 0.004, rot);
    cabin.rbox(&BLACK, p - n * 0.003, Vec3::new(0.002, 0.022, 0.07), 0.002, rot);
    let (p, n) = on_side(0.20, 0.735, 1.0, 0.003);
    cabin.rbox(&CHROME, p, Vec3::new(0.003, 0.010, 0.028), 0.003, Quat::from_rotation_arc(Vec3::X, n));
    for y in [-0.05f32, 0.22] {
        let z = DOOR[0][0] + (DOOR[4][0] - DOOR[0][0]) * (y - DOOR[0][1]) / (DOOR[4][1] - DOOR[0][1]) - 0.012;
        let (p, n) = on_side(z, y, 1.0, 0.005);
        cabin.rbox(&STEEL, p, Vec3::new(0.005, 0.03, 0.012), 0.004, Quat::from_rotation_arc(Vec3::X, n));
        cabin.bolt(&STEEL, p + n * 0.005, n, 0.003);
    }
    // The baggage door: its lock by the aft edge, the hinges along the top.
    let (p, n) = on_side(BAGGAGE[1] - 0.06, -0.10, 1.0, 0.003);
    cabin.lathe(&CHROME, p, n, &[[0.016, 0.0], [0.016, 0.003], [0.006, 0.004], [0.0, 0.004]], 14, false);
    for z in [BAGGAGE[0] + 0.10, BAGGAGE[1] - 0.10] {
        let (p, n) = on_side(z, BAGGAGE[3] + 0.012, 1.0, 0.004);
        cabin.rbox(&STEEL, p, Vec3::new(0.004, 0.01, 0.028), 0.003, Quat::from_rotation_arc(Vec3::X, n));
    }
    // Screws round the door frame.
    for k in 0..DOOR.len() {
        let (a, c) = (DOOR[k], DOOR[(k + 1) % DOOR.len()]);
        let len = Vec2::new(c[0] - a[0], c[1] - a[1]).length();
        let n = (len / 0.09).round().max(1.0) as usize;
        for i in 0..n {
            let t = (i as f32 + 0.5) / n as f32;
            let (z, y) = (a[0] + (c[0] - a[0]) * t, a[1] + (c[1] - a[1]) * t);
            let mid = Vec2::new(0.0, 0.30);
            let q = Vec2::new(z, y) + (Vec2::new(z, y) - mid).normalize() * 0.022;
            let (p, nn) = on_side(q.x, q.y, 1.0, 0.0004);
            if window(p) > 0.02 && fuse_half(q.x, q.y) > 0.3 && q.y > -0.14 {
                cabin.screw(&SCREW_PAINT, p, nn, 0.004, q.y * 31.0 + q.x);
            }
        }
    }

    // The windshield is in two halves: the strip down its middle, and the
    // screws of the retainers along its lower and aft edges ([W]).
    // (Against the 12 in spinner the strip on VH-NRP scales to 4-5 cm, at
    // some 7 pixels in the photograph; drawn narrower, at 2.6 cm outside.)
    for (off, w, m) in [(0.0035f32, 0.013f32, WHITE), (-0.010, 0.015, mt(mat::SATIN, 0.30, 0.29, 0.28))] {
        cabin.patch(&m, 40, 4, off < 0.0, |a, t| {
            let z = -1.0 + 0.60 * a;
            let x = w * (2.0 * t - 1.0);
            let crown = if off > 0.0 { 0.0015 * (1.0 - (2.0 * t - 1.0).powi(2)) } else { 0.0 };
            (Vec3::new(x, fuse_top(z, x) + off + crown, z), [z, x], 0.0)
        });
    }
    for sx in [-1.0f32, 1.0] {
        for (a, c, n) in [(WS[0], WS[1], 8), (WS[1], WS[2], 11)] {
            let (a, c) = (Vec2::from(a), Vec2::from(c));
            let out = Vec2::new((c - a).y, -(c - a).x).normalize() * 0.013;
            for i in 0..n {
                let q = a.lerp(c, (i as f32 + 0.5) / n as f32) + if out.y < 0.0 { out } else { -out };
                let (p, nn) = on_side(q.x, q.y, sx, 0.0004);
                cabin.screw(&SCREW_PAINT, p, nn, 0.0042, q.x * 17.0 + sx);
            }
        }
    }

    // The boarding step behind the right wing's trailing edge.
    let (p, n) = on_side(1.42, -0.36, 1.0, 0.0);
    let foot = Vec3::new(0.64, -0.60, 1.44);
    cabin.lathe(&PAINT_WHITE, p, n, &[[0.03, -0.004], [0.03, 0.004], [0.022, 0.008], [0.0, 0.008]], 14, false);
    cabin.tube(&WHITE.pat(pat::COWL), &[p, p + n * 0.04 + Vec3::new(0.0, -0.05, 0.0), foot], &|_| 0.013, 12, true);
    cabin.rbox(&mt(mat::BLACK, 0.03, 0.03, 0.03).pat(pat::NONSLIP), foot + Vec3::new(0.0, -0.004, 0.0), Vec3::new(0.065, 0.008, 0.05), 0.004, Quat::IDENTITY);

    // The cabin air's exhaust louvres on the left of the aft fuselage, a
    // row of upright slats behind the third window (on the left in four side
    // views of the type, [W], and absent on the right in the fifth).
    {
        let (z0, z1, y0, y1) = (2.10f32, 2.28f32, 0.205f32, 0.315f32);
        for k in 0..7 {
            let z = z0 + (k as f32 + 0.5) / 7.0 * (z1 - z0);
            let ym = (y0 + y1) * 0.5;
            let (p, n) = on_side(z, ym, -1.0, 0.0);
            let (q, _) = on_side(z, ym + 0.01, -1.0, 0.0);
            let up = (q - p).normalize();
            let rot = Quat::from_mat3(&glam::Mat3::from_cols(up, n, up.cross(n)));
            let lean = Quat::from_axis_angle(n, 0.12);
            tailcone.rbox(&mt(mat::BLACK, 0.012, 0.012, 0.012), p - n * 0.0010, Vec3::new((y1 - y0) * 0.47, 0.0015, 0.0055), 0.001, lean * rot);
            tailcone.rbox(&WHITE.pat(0.0), p + n * 0.0022 - Vec3::Z * 0.0085, Vec3::new((y1 - y0) * 0.48, 0.0025, 0.0050), 0.002, lean * rot);
        }
    }

    // Antennas, as on photographs of N343MM: a raked com whip on the cabin
    // roof and another on the aft fuselage's top, the GPS antenna's low dome
    // above the windshield, the transponder's blade under the belly.
    for (z, tall) in [(0.75f32, 0.55f32), (2.55, 0.50)] {
        let s = sec(z);
        let p = Vec3::new(0.0, s.top, z);
        let m = if z > TAILCONE_Z { &mut tailcone } else { &mut cabin };
        m.rbox(&mt(mat::PLASTIC, 0.75, 0.75, 0.73), p + Vec3::Y * 0.006, Vec3::new(0.02, 0.008, 0.04), 0.004, Quat::IDENTITY);
        let tip = p + Vec3::new(0.0, tall, tall * 0.55);
        m.tube(&mt(mat::PLASTIC, 0.75, 0.75, 0.73), &[p + Vec3::Y * 0.01, tip], &|t| 0.007 - t * 0.004, 6, true);
        m.dome(&mt(mat::PLASTIC, 0.75, 0.75, 0.73), tip, tip - p, 0.004, 0.004, 6, 0.0);
    }
    let s = sec(-0.05);
    cabin.lathe(&mt(mat::PLASTIC, 0.72, 0.72, 0.70), Vec3::new(0.0, s.top, -0.05), Vec3::Y, &[[0.05, 0.0], [0.05, 0.006], [0.042, 0.014], [0.02, 0.019], [0.0, 0.02]], 20, true);
    let s = sec(0.95);
    let p = Vec3::new(0.0, s.bot, 0.95);
    let blade = [Vec2::new(-0.03, 0.0), Vec2::new(0.035, 0.0), Vec2::new(0.02, -0.085), Vec2::new(0.0, -0.09)];
    cabin.slab(&mt(mat::PLASTIC, 0.75, 0.75, 0.73), &blade, &[], p + Vec3::X * 0.003, Vec3::Z, Vec3::Y, 0.006);
    // The tail tie-down ring and skid.
    let s = sec(4.20);
    let p = Vec3::new(0.0, s.bot - 0.005, 4.20);
    let ring: Vec<Vec3> = (0..=16).map(|k| { let a = k as f32 / 16.0 * TAU; p + Vec3::new(0.0, -0.03 - 0.03 * a.cos(), 0.03 * a.sin()) }).collect();
    tailcone.tube(&STEEL, &ring, &|_| 0.005, 6, false);

    b.fixed("cowling", G_ENGINE, cowl);
    b.fixed("cabin skin", G_FUSE, cabin);
    let t = b.fixed("tail cone", G_TAIL, tailcone);
    b.role(t, Role::TailCone);
}

/// Height of the upper skin at station z, lateral position x.
pub fn fuse_top(z: f32, x: f32) -> f32 {
    let s = sec(z);
    let x = x.abs().min(s.w * 0.999);
    let (mut a, mut b) = (0.0, FRAC_PI_2);
    for _ in 0..30 {
        let m = (a + b) * 0.5;
        if skin_pt(z, m).x < x { a = m } else { b = m }
    }
    skin_pt(z, (a + b) * 0.5).y
}

/// The Archer III's round cooling-air inlets either side of the spinner:
/// centre (x, y) and radius (estimated from photographs against the
/// spinner).
const INLET: [f32; 3] = [0.262, THRUST_Y, 0.079];
/// The outside radius of the cheek at the inlet, before its edge rounds off.
const CHEEK_R: f32 = 0.113;
/// The two small round openings low on the left of the nose bowl (height
/// and radius; from a photograph of VH-NRP, [W]).
const PORTS: [[f32; 2]; 2] = [[0.015, 0.021], [-0.050, 0.021]];

/// Turns the normals of the vertices from `from` on to point away from the
/// core `c(p)` gives for each.
fn face_out(m: &mut Mesh, from: usize, c: impl Fn(Vec3) -> Vec3) {
    for v in &mut m.v[from..] {
        let (p, n) = (Vec3::from(v.pos), Vec3::from(v.nrm));
        if n.dot(p - c(p)) < 0.0 {
            v.nrm = (-n).into();
        }
    }
}

/// Where a closed outline crosses the line at height y: its leftmost and rightmost x.
fn span_at(ring: &[Vec2], y: f32) -> Option<(f32, f32)> {
    let mut xs = Vec::new();
    for (k, a) in ring.iter().enumerate() {
        let b = ring[(k + 1) % ring.len()];
        if (a.y - y) * (b.y - y) < 0.0 {
            xs.push(a.x + (b.x - a.x) * (y - a.y) / (b.y - a.y));
        }
    }
    let lo = xs.iter().copied().fold(f32::MAX, f32::min);
    let hi = xs.iter().copied().fold(f32::MIN, f32::max);
    (xs.len() >= 2).then_some((lo, hi))
}

/// The face of the nose bowl behind the spinner, the two round cooling
/// inlets with their rolled lips, the ducts and the finned cylinder heads
/// behind them. (The landing lights are in the wing tips.)
fn nose_face(m: &mut Mesh) {
    // (u, v) on the face: x = -u (the slab's first axis points left so it faces ahead).
    let outline: Vec<Vec2> = (0..160).map(|k| {
        let a = -(k as f32) / 160.0 * TAU;
        let p = skin_pt(COWL_FACE_Z, if a < -PI { TAU + a } else { -a });
        Vec2::new(if a < -PI { p.x } else { -p.x }, p.y)
    }).collect();
    // (the outline runs clockwise from the top in (u, v); either way round will do for `slab`'s triangles)
    let circle = |sx: f32, r: f32| -> Vec<Vec2> { (0..48).map(|k| { let a = -(k as f32) / 48.0 * TAU; Vec2::new(-sx * INLET[0] + r * a.cos(), INLET[1] + r * a.sin()) }).collect() };
    let lip_r = CHEEK_R - COWL_LIP;
    let holes: Vec<Vec<Vec2>> = [-1.0f32, 1.0].iter().map(|&sx| circle(sx, lip_r - 0.004)).collect();
    let z0 = COWL_FACE_Z;
    m.slab(&WHITE.pat(pat::COWL), &outline, &holes, Vec3::new(0.0, 0.0, z0), Vec3::NEG_X, Vec3::Y, 0.0);

    // Inside: a near-black duct and baffles, the finned cylinder heads behind.
    let duct = mt(mat::SATIN, 0.022, 0.022, 0.021);
    let fins = mt(mat::SATIN, 0.115, 0.113, 0.108);
    for sx in [-1.0f32, 1.0] {
        let c = Vec3::new(sx * INLET[0], INLET[1], z0);
        let r = INLET[2];
        // The lip: rolled over from the cheek's outside into the duct.
        m.lathe(&WHITE.pat(pat::COWL), c, Vec3::NEG_Z, &[[lip_r + 0.007, -0.010], [lip_r + 0.0015, 0.0005], [lip_r - 0.004, 0.0055], [lip_r - 0.0095, 0.0075], [r + 0.0022, 0.0050], [r + 0.0002, -0.0005], [r, -0.012]], 56, true);
        m.lathe(&duct, c, Vec3::NEG_Z, &[[r, -0.012], [r * 0.98, -0.06], [r * 0.92, -0.14], [r * 0.90, -0.21]], 40, true);
        m.disc(&mt(mat::BLACK, 0.012, 0.012, 0.012), c + Vec3::Z * 0.21, Vec3::NEG_Z, Vec3::Y, r * 0.92, 32);
        // The heads' fins across the opening, and the rocker cover's rim above them.
        let ring = circle(sx, r * 0.90);
        for j in -6..=6 {
            let y = INLET[1] + j as f32 * 0.0105;
            if let Some((a, b)) = span_at(&ring, y) {
                m.rbox(&fins, Vec3::new(-(a + b) * 0.5, y, z0 + 0.15), Vec3::new((b - a) * 0.5 * 0.96, 0.0013, 0.022), 0.0008, Quat::IDENTITY);
            }
        }
    }
    // The two ports low on the left: a rim and a dark throat.
    for [y, r] in PORTS {
        let (p, n) = on_side(-1.965, y, -1.0, 0.0);
        m.lathe(&WHITE.pat(pat::COWL), p, n, &[[r + 0.006, -0.002], [r + 0.004, 0.002], [r + 0.001, 0.002], [r, -0.001]], 28, true);
        m.disc(&mt(mat::BLACK, 0.010, 0.010, 0.010), p + n * 0.0008, n, Vec3::Y, r + 0.001, 28);
    }
}

// ---------------------------------------------------------------- wings

/// The tip station (half the span), the outer rib where the glassfibre tip
/// begins, and the wing skin's root (inside the cabin: the carry-through).
pub const SPAN: f32 = 5.41;
pub const TIP_RIB: f32 = 5.22;
pub const ROOT: f32 = 0.45;
/// Where the constant-chord inner panel ends and the taper begins, and
/// where the root glove's swept leading edge meets the straight one (both
/// read from [P]'s plan view).
pub const BREAK: f32 = 2.68;
pub const GLOVE: f32 = 1.24;
pub const FLAP: [f32; 2] = [0.58, 2.66];
pub const AILERON: [f32; 2] = [2.70, 5.19];
/// The span the fuel tanks fill: the removable leading-edge tanks inboard.
pub const TANK: [f32; 2] = [0.95, 2.20];
/// Hinge lines (chord fractions) of the flaps and ailerons.
const FLAP_H: f32 = 0.83;
const AIL_H: f32 = 0.84;
/// How far the upper skin overhangs the hinge lines (chord fraction).
const SHROUD: f32 = 0.03;
/// 7° of dihedral (estimate, see the module notes).
const DIH: f32 = 0.12217;
/// The inner panel's chord (63 in) and its leading edge (78.4 in aft of the
/// datum, [P]); the leading edge's sweep per metre in the glove (forward,
/// going inboard) and on the outer panel (aft), and the outer trailing
/// edge's (forward), which bring the chord to 42.2 in at the tip; the chord
/// plane's height at the centreline.
pub const CHORD: f32 = 1.600;
const LE_Z: f32 = st(78.4);
const GLOVE_SWEEP: f32 = 0.391;
const LE_SWEEP: f32 = 0.0916;
const TE_SWEEP: f32 = 0.1018;
const WING_Y0: f32 = -0.40;

/// Right wing section at span station xs (metres out, horizontal).
pub fn wing_sect(xs: f32) -> Sect {
    let out = (xs - BREAK).max(0.0);
    let glove = (GLOVE - xs).max(0.0);
    let mut le = LE_Z + LE_SWEEP * out - GLOVE_SWEEP * glove;
    let te = LE_Z + CHORD - TE_SWEEP * out;
    let mut c = te - le;
    // NACA 65(2)-415 throughout; the glove keeps the inner panel's depth.
    let mut tf = if glove > 0.0 { CHORD / c } else { 1.0 };
    if xs > TIP_RIB {
        let u = ((xs - TIP_RIB) / (SPAN - TIP_RIB)).min(1.0);
        let k = 1.0 - (1.0 - u * u).max(0.0).sqrt();
        le += c * 0.30 * k;
        c -= c * 0.50 * k;
        tf *= (1.0 - u * u).max(0.0).sqrt();
    }
    let y = WING_Y0 + xs * DIH.tan();
    let inc = (2.0 - 3.0 * (xs / SPAN).min(1.0)).to_radians();
    let up = Vec3::new(-DIH.sin(), DIH.cos() * inc.cos(), inc.sin()).normalize();
    Sect { le: Vec3::new(xs, y, le), c, cdir: Vec3::new(0.0, -inc.sin(), inc.cos()), up, tf }
}
/// The section as it is drawn: `wing_sect`, but the glassfibre tip's edge is
/// raked, its leading edge curving back into it and its trailing edge
/// running straight on to the corner, as photographs show ([W]). (The
/// aerodynamics keep `wing_sect`.)
fn wing_drawn(xs: f32) -> Sect {
    let mut k = wing_sect(xs);
    if xs > TIP_RIB {
        let te = LE_Z + CHORD - TE_SWEEP * (xs - BREAK);
        let le = LE_Z + LE_SWEEP * (xs - BREAK);
        let u = ((xs - TIP_RIB) / (SPAN - TIP_RIB)).min(1.0);
        let q = 1.0 - (1.0 - u * u).max(0.0).sqrt();
        let c = te - le;
        k.le.z = le + c * 0.46 * (0.75 * q + 0.25 * u * u);
        k.c = te - c * 0.05 * q * q - k.le.z;
        k.tf = (1.0 - u.powf(2.4)).max(0.0).sqrt();
    }
    k
}
pub fn wing_foil() -> Foil {
    Foil { at: Box::new(wing_drawn), t: 0.15, camber: 0.022 }
}
/// Point and outward normal on a foil.
pub fn foil_frame(f: &Foil, s: f32, xc: f32, side: f32) -> (Vec3, Vec3) {
    let p = f.pt(s, xc, side, -1.0);
    let ds = f.pt(s + 0.002, xc, side, -1.0) - f.pt(s - 0.002, xc, side, -1.0);
    let dx = f.pt(s, xc + 0.002, side, -1.0) - f.pt(s, (xc - 0.002).max(0.0), side, -1.0);
    let n = (ds.cross(dx) * side).normalize();
    (p, n)
}
/// The wing's upper (side 1) or lower (-1) skin over (x, z).
pub fn wing_at(f: &Foil, x: f32, z: f32, side: f32) -> Vec3 {
    let k = wing_sect(x);
    let xc = ((z - k.le.z) / k.c).clamp(0.0, 1.0);
    f.pt(x, xc, side, -1.0)
}
fn wing_top(f: &Foil, x: f32, z: f32) -> Vec3 {
    wing_at(f, x, z, 1.0)
}

/// One side of a foil's skin (1 upper, -1 lower) between chord fractions x0 and x1.
fn half_skin(f: &Foil, mesh: &mut Mesh, m: &Mat, s0: f32, s1: f32, ns: usize, x0: f32, x1: f32, nx: usize, side: f32) {
    let k = (f.at)((s0 + s1) * 0.5);
    let ds = (f.at)(s1).le - (f.at)(s0).le;
    let flip = ds.cross(-k.cdir).dot(k.up) < 0.0;
    let rows: Vec<Vec<SP>> = (0..=ns)
        .map(|i| {
            let s = s0 + (s1 - s0) * i as f32 / ns as f32;
            let c = (f.at)(s).c;
            (0..=nx)
                .map(|j| {
                    let w = if side > 0.0 { 1.0 - j as f32 / nx as f32 } else { j as f32 / nx as f32 };
                    let xc = x0 + (x1 - x0) * (1.0 - (w * FRAC_PI_2).cos());
                    let wear = 1.0 - smoothstep(0.0, 0.1, xc);
                    (f.pt(s, xc, side, -1.0), [s, side * xc * c], wear)
                })
                .collect()
        })
        .collect();
    mesh.grid(m, &rows, false, flip);
}

/// Down in the gaps between the control surfaces and what carries them: all
/// but black, whatever the paint, for the little light that gets there.
const GAP: Mat = mt(mat::BLACK, 0.030, 0.030, 0.031);

fn wings(b: &mut Builder) {
    let f = wing_foil();
    let skin = WHITE.pat(pat::WING);
    let ctrl = WHITE.pat(pat::CTRL);
    let mut w = Mesh::default();
    // Upper skin, then lower: full chord where nothing hinges, to the hinge
    // lines along the flaps and ailerons. (Rows fall on the glove's end and
    // on the taper break, so both kinks stay sharp.)
    for side in [1.0f32, -1.0] {
        half_skin(&f, &mut w, &skin, ROOT, FLAP[0], 6, 0.0, 1.0, 28, side);
        // (The upper skin runs on past the hinge as a shroud over the
        // flaps' and ailerons' noses: only a narrow gap shows from above.)
        let shroud = if side > 0.0 { SHROUD } else { 0.0 };
        half_skin(&f, &mut w, &skin, FLAP[0], GLOVE, 8, 0.0, FLAP_H + shroud, 28, side);
        half_skin(&f, &mut w, &skin, GLOVE, FLAP[1], 16, 0.0, FLAP_H + shroud, 28, side);
        half_skin(&f, &mut w, &skin, FLAP[1], AILERON[0], 2, 0.0, 1.0, 28, side);
        half_skin(&f, &mut w, &skin, AILERON[0], AILERON[1], 24, 0.0, AIL_H + shroud, 28, side);
        half_skin(&f, &mut w, &skin, AILERON[1], TIP_RIB, 2, 0.0, 1.0, 28, side);
        half_skin(&f, &mut w, &skin, TIP_RIB, SPAN, 18, 0.0, 1.0, 28, side);
    }
    // (Each web is divided as the skins it closes are, or the sky shows
    // through the slivers between their edges.)
    f.web(&mut w, &GAP, FLAP[0], GLOVE, 8, &|_| FLAP_H);
    f.web(&mut w, &GAP, GLOVE, FLAP[1], 16, &|_| FLAP_H);
    f.web(&mut w, &GAP, AILERON[0], AILERON[1], 24, &|_| AIL_H);
    for (s, a) in [(FLAP[0], FLAP_H), (FLAP[1], FLAP_H), (AILERON[0], AIL_H), (AILERON[1], AIL_H)] {
        f.cap(&mut w, &GAP, s, a, 1.0, false);
    }
    f.cap(&mut w, &PRIMER, ROOT, 0.0, 1.0, false);

    // The fuel filler on top of the tank, its quick drain underneath, the
    // inspection plates under the wing, the tie-down ring, the tank vent.
    let (p, n) = foil_frame(&f, 1.62, 0.20, 1.0);
    w.lathe(&ALU, p, n, &[[0.045, -0.002], [0.045, 0.002], [0.038, 0.004], [0.0, 0.004]], 28, false);
    w.lathe(&mt(mat::ALU, 0.5, 0.5, 0.52), p + n * 0.004, n, &[[0.032, 0.0], [0.032, 0.006], [0.026, 0.009], [0.0, 0.009]], 24, false);
    let tab = n.any_orthonormal_vector();
    w.rbox(&mt(mat::PAINT, 0.5, 0.04, 0.03), p + n * 0.015, Vec3::new(0.022, 0.006, 0.003), 0.0025, Quat::from_mat3(&glam::Mat3::from_cols(tab, n, tab.cross(n))));
    let (p, n) = foil_frame(&f, 1.05, 0.42, -1.0);
    w.lathe(&ALU, p, n, &[[0.008, -0.002], [0.008, 0.006], [0.004, 0.009], [0.004, 0.016], [0.0, 0.016]], 10, false);
    for &(s, xc) in &[(2.35f32, 0.42f32), (3.40, 0.40), (4.45, 0.38)] {
        let (p, n) = foil_frame(&f, s, xc, -1.0);
        inspection_plate(&mut w, p + n * 0.0012, n, Vec3::Z, 0.055, 6);
    }
    let (p, _) = foil_frame(&f, 2.95, 0.30, -1.0);
    let ring: Vec<Vec3> = (0..=16).map(|k| { let a = k as f32 / 16.0 * TAU; p + Vec3::new(0.0, -0.03 + 0.03 * a.cos(), 0.03 * a.sin()) }).collect();
    w.tube(&STEEL, &ring, &|_| 0.005, 6, false);
    let (p, n) = foil_frame(&f, 2.25, 0.34, -1.0);
    w.tube(&ALU, &[p, p + n * 0.04, p + n * 0.05 - Vec3::Z * 0.05], &|_| 0.005, 8, true);
    // Hinge brackets under the flaps and ailerons.
    let bracket = |w: &mut Mesh, s: f32, xc: f32| {
        let (p, n) = foil_frame(&f, s, xc, -1.0);
        let rot = Quat::from_rotation_arc(Vec3::Y, n);
        w.rbox(&PAINT_WHITE, p + n * 0.012, Vec3::new(0.0035, 0.016, 0.034), 0.002, rot);
        w.bolt(&STEEL, p + n * 0.02 + rot * Vec3::X * 0.0035, rot * Vec3::X, 0.003);
    };
    for s in [0.80f32, 1.62, 2.45] {
        bracket(&mut w, s, FLAP_H - 0.02);
    }
    for s in [2.95f32, 3.95, 4.95] {
        bracket(&mut w, s, AIL_H - 0.02);
    }
    // The glassfibre tip: the landing light's lens in its leading edge, the
    // navigation light (green on this side) and the strobe on its corner.
    let k = wing_drawn(TIP_RIB + 0.07);
    let lp = k.le + k.cdir * 0.012;
    w.lathe(&CHROME, lp + k.cdir * 0.05, -k.cdir, &[[0.0, 0.0], [0.02, 0.006], [0.038, 0.03], [0.045, 0.05]], 20, true);
    w.lathe(&mt(mat::LAMP, 0.95, 0.92, 0.85).x(lamp::LANDING), lp + k.cdir * 0.03, -k.cdir, &[[0.044, 0.0], [0.044, 0.012], [0.034, 0.026], [0.0, 0.034]], 20, true);
    let q = wing_drawn(SPAN - 0.022);
    let p = q.le + q.cdir * 0.06;
    w.lathe(&mt(mat::LAMP, 0.9, 0.9, 0.9).x(lamp::STROBE), p + Vec3::new(0.0, 0.0, 0.09), Vec3::X, &[[0.015, 0.0], [0.015, 0.014], [0.011, 0.028], [0.0, 0.032]], 14, true);
    w.lathe(&mt(mat::LAMP, 0.1, 0.9, 0.2).x(lamp::NAV_GREEN), p + Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.6, 0.0, -0.8), &[[0.02, 0.0], [0.02, 0.012], [0.013, 0.027], [0.0, 0.031]], 16, true);
    // Screws round the tip fairing.
    for k in 0..14 {
        let xc = 0.03 + k as f32 * 0.068;
        for side in [-1.0f32, 1.0] {
            let (p, n) = foil_frame(&f, TIP_RIB - 0.012, xc, side);
            w.screw(&SCREW_PAINT, p + n * 0.0003, n, 0.0035, xc * 17.0 + side);
        }
    }

    // The left wing gets the pitot and static mast (a blade under it) and
    // the stall warning vane in the leading edge.
    let mut left_extra = Mesh::default();
    let (p, n) = foil_frame(&f, 2.30, 0.26, -1.0);
    left_extra.slab(&WHITE, &[Vec2::new(-0.05, 0.0), Vec2::new(0.06, 0.0), Vec2::new(0.05, -0.105), Vec2::new(-0.075, -0.105), Vec2::new(-0.085, -0.085)], &[], p + Vec3::X * 0.009, Vec3::Z, Vec3::Y, 0.018);
    left_extra.rbox(&STEEL, p + n * 0.095 - Vec3::Z * 0.082, Vec3::new(0.006, 0.006, 0.004), 0.002, Quat::IDENTITY);
    let (p, n) = foil_frame(&f, 3.05, 0.012, -1.0);
    let fwd = (Vec3::NEG_Z - n * Vec3::NEG_Z.dot(n)).normalize();
    let rot = Quat::from_mat3(&glam::Mat3::from_cols(Vec3::X, n, -fwd));
    left_extra.rbox(&ALU, p + n * 0.0008, Vec3::new(0.024, 0.0008, 0.017), 0.0006, rot);
    left_extra.rbox(&ALU, p + n * 0.003 + fwd * 0.012, Vec3::new(0.008, 0.0006, 0.009), 0.0004, rot);
    let mut lw = w.mirror_x();
    lw.append(&left_extra.mirror_x());
    for v in &mut lw.v {
        if v.mat[0] == mat::LAMP && v.mat[3] == lamp::NAV_GREEN {
            v.mat[3] = lamp::NAV_RED;
            v.col = [0.95, 0.1, 0.05, v.col[3]];
        }
    }
    b.fixed("left wing", G_LWING, lw);
    b.fixed("right wing", G_RWING, w);
    let mut ws = Mesh::default();
    let mut ribs = Vec::new();
    let mut s = 0.70;
    while s < TIP_RIB {
        let to = if (FLAP[0]..FLAP[1]).contains(&s) { FLAP_H - 0.03 } else if (AILERON[0]..AILERON[1]).contains(&s) { AIL_H - 0.03 } else { 0.97 };
        ribs.push((s, 0.03, to));
        s += 0.30;
    }
    structure(&f, &mut ws, 0.6, TIP_RIB, &[0.30, 0.62], &ribs);
    let l = b.fixed("left wing structure", G_LWING, ws.mirror_x());
    let r = b.fixed("right wing structure", G_RWING, ws);
    b.role(l, Role::WingStructure(0)).role(r, Role::WingStructure(1));

    // Flaps: slotted, hinged under their noses, down to 40° ([T]).
    let mut fl = Mesh::default();
    f.skin(&mut fl, &ctrl, FLAP[0] + 0.01, FLAP[1] - 0.01, 22, &|_| FLAP_H + 0.005, &|_| 1.0, 14, true);
    f.cap(&mut fl, &ctrl, FLAP[0] + 0.01, FLAP_H + 0.005, 1.0, true);
    f.cap(&mut fl, &ctrl, FLAP[1] - 0.01, FLAP_H + 0.005, 1.0, true);
    let axis = (f.pt(FLAP[1], FLAP_H + 0.01, -0.6, -1.0) - f.pt(FLAP[0], FLAP_H + 0.01, -0.6, -1.0)).normalize();
    let pivot = f.pt((FLAP[0] + FLAP[1]) * 0.5, FLAP_H + 0.01, -0.6, -1.0);
    let (l, r) = b.pair(["left flap", "right flap"], [G_LWING, G_RWING], fl, |_| Anim::hinge(Drive::new(Input::Flaps, 40f32.to_radians())), pivot, axis, [None, None]);
    b.role(l, Role::Flap(0)).role(r, Role::Flap(1));

    // Ailerons: 25° up, 12.5° down ([T]), a drive for each way.
    let mut al = Mesh::default();
    f.skin(&mut al, &ctrl, AILERON[0] + 0.01, AILERON[1] - 0.01, 24, &|_| AIL_H + 0.005, &|_| 1.0, 14, true);
    f.cap(&mut al, &ctrl, AILERON[0] + 0.01, AIL_H + 0.005, 1.0, true);
    f.cap(&mut al, &ctrl, AILERON[1] - 0.01, AIL_H + 0.005, 1.0, true);
    let axis = (f.pt(AILERON[1], AIL_H + 0.01, 0.0, -1.0) - f.pt(AILERON[0], AIL_H + 0.01, 0.0, -1.0)).normalize();
    let pivot = f.pt((AILERON[0] + AILERON[1]) * 0.5, AIL_H + 0.01, 0.0, -1.0);
    let (l, r) = b.pair(
        ["left aileron", "right aileron"],
        [G_LWING, G_RWING],
        al,
        |s| Anim::hinge2(Drive::new(Input::Aileron(s), AIL_UP).ramp(-1.0, 0.0).offset(-AIL_UP), Drive::new(Input::Aileron(s), AIL_DOWN).ramp(0.0, 1.0)),
        pivot,
        axis,
        [None, None],
    );
    b.role(l, Role::Aileron(0)).role(r, Role::Aileron(1));
}
/// The ailerons' travel ([T]): 25° up, 12.5° down.
const AIL_UP: f32 = 0.4363;
const AIL_DOWN: f32 = 0.2182;

// ---------------------------------------------------------------- tail

/// The stabilator: half its 12 ft 10.5 in span ([P]), its height, chord
/// (30 in, an estimate), leading edge and pivot (a quarter of the chord
/// back, an estimate).
pub const STAB_HALF: f32 = 1.962;
pub const STAB_Y: f32 = 0.02;
pub const STAB_C: f32 = 0.762;
pub const STAB_LE_Z: f32 = 4.000;
pub const STAB_PIVOT_Z: f32 = STAB_LE_Z + 0.25 * STAB_C;
/// The anti-servo tab: its hinge (chord fraction) and how far out it runs.
const TAB_H: f32 = 0.83;
const TAB_OUT: f32 = 1.68;
/// The stabilator's travel ([T]): 14° trailing edge up, 2° down.
const STAB_UP: f32 = 0.2443;
const STAB_DOWN: f32 = 0.0349;
/// The fin's root (inside the tail cone's top) and its tip: 2.225 m above
/// the ground at rest ([P]).
pub const FIN_ROOT_Y: f32 = 0.25;
pub const FIN_TIP_Y: f32 = GROUND_Y + 2.225;
/// The rudder's foot, on the tail cone's end.
const RUDDER_Y0: f32 = 0.235;
/// The fin's leading edge, the rudder's hinge and its trailing edge at
/// height y (from [P]'s side view, the heights squeezed as the module notes
/// say): the rudder's top is the aircraft's aft end, 24 ft from the spinner.
fn fin_le(y: f32) -> f32 {
    3.709 + 1.034 * (y - 0.596)
}
fn fin_hinge(y: f32) -> f32 {
    4.227 + 0.30 * (y - 0.185)
}
fn rudder_te(y: f32) -> f32 {
    4.524 + (SPINNER_TIP_Z + 7.32 - 4.524) * (y - 0.136) / (FIN_TIP_Y - 0.136)
}

fn tail(b: &mut Builder) {
    let stab = Foil {
        at: Box::new(|s: f32| {
            let mut le = STAB_LE_Z;
            let mut c = STAB_C;
            let mut tf = 1.0;
            if s.abs() > STAB_HALF - 0.10 {
                let u = ((s.abs() - (STAB_HALF - 0.10)) / 0.10).min(1.0);
                let k = 1.0 - (1.0 - u * u).max(0.0).sqrt();
                le += c * 0.12 * k;
                c -= c * 0.24 * k;
                tf = (1.0 - u * u).max(0.0).sqrt();
            }
            Sect { le: Vec3::new(s, STAB_Y, le), c, cdir: Vec3::Z, up: Vec3::Y, tf }
        }),
        t: 0.11,
        camber: 0.0,
    };
    let tailc = WHITE.pat(pat::TAIL);
    let ctrl = WHITE.pat(pat::CTRL);
    // The stabilator: the whole surface turns about its pivot, with the
    // anti-servo tab across most of its trailing edge. Its skins are beaded
    // (the control-surface pattern), as the rudder's are.
    let mut st = Mesh::default();
    let tab_x = |_: f32| TAB_H;
    let one = |_: f32| 1.0;
    stab.skin(&mut st, &ctrl, -STAB_HALF, -TAB_OUT, 8, &|_| 0.0, &one, 22, true);
    stab.skin(&mut st, &ctrl, -TAB_OUT, TAB_OUT, 56, &|_| 0.0, &tab_x, 22, false);
    stab.skin(&mut st, &ctrl, TAB_OUT, STAB_HALF, 8, &|_| 0.0, &one, 22, true);
    stab.web(&mut st, &GAP, -TAB_OUT, TAB_OUT, 56, &tab_x);
    for s in [-TAB_OUT, TAB_OUT] {
        stab.cap(&mut st, &ctrl, s, TAB_H, 1.0, false);
    }
    for s in [-1.0f32, 1.0] {
        let p = stab.pt(s * 0.95, 0.4, -1.0, -1.0);
        inspection_plate(&mut st, p - Vec3::Y * 0.0012, Vec3::NEG_Y, Vec3::Z, 0.04, 4);
    }
    // Its torque tube through the tail cone, and the balance arm's fitting.
    st.tube(&STEEL, &[Vec3::new(-0.2, STAB_Y, STAB_PIVOT_Z), Vec3::new(0.2, STAB_Y, STAB_PIVOT_Z)], &|_| 0.02, 12, true);
    // The tab moves the same way as the trailing edge, further (so the
    // stick gets heavier with deflection), and the trim sets it.
    let mut tab = Mesh::default();
    let tx = |_: f32| TAB_H + 0.006;
    stab.skin(&mut tab, &ctrl, -TAB_OUT + 0.006, TAB_OUT - 0.006, 56, &tx, &one, 10, true);
    for s in [-TAB_OUT + 0.006, TAB_OUT - 0.006] {
        stab.cap(&mut tab, &ctrl, s, TAB_H + 0.006, 1.0, true);
    }
    // Its control horn and push rod under the middle.
    let h = stab.pt(0.0, TAB_H + 0.03, -1.0, -1.0);
    tab.rbox(&PAINT_WHITE, h + Vec3::new(0.0, -0.018, -0.005), Vec3::new(0.003, 0.02, 0.018), 0.002, Quat::IDENTITY);

    let fin = Foil {
        at: Box::new(move |s: f32| {
            let y = FIN_ROOT_Y + s;
            let mut le = fin_le(y).min(fin_hinge(y) - 0.08);
            let te = rudder_te(y);
            let mut c = te - le;
            let top = FIN_TIP_Y - FIN_ROOT_Y;
            let mut tf = 1.0 - 0.15 * (s / top).clamp(0.0, 1.0);
            if s > top - 0.07 {
                let v = ((s - (top - 0.07)) / 0.07).min(1.0);
                let k = 1.0 - (1.0 - v * v).max(0.0).sqrt();
                le += c * 0.14 * k;
                c -= c * 0.20 * k;
                tf *= (1.0 - v * v).max(0.05).sqrt();
            }
            Sect { le: Vec3::new(0.0, y, le), c, cdir: Vec3::Z, up: Vec3::X, tf }
        }),
        t: 0.10,
        camber: 0.0,
    };
    let fh = |s: f32| {
        let k = (fin.at)(s);
        ((fin_hinge(FIN_ROOT_Y + s) - k.le.z) / k.c).clamp(0.05, 0.95)
    };
    let top = FIN_TIP_Y - FIN_ROOT_Y;
    let mut m = Mesh::default();
    fin.skin(&mut m, &tailc, -0.04, top, 44, &|_| 0.0, &|s| fh(s) - 0.004, 24, false);
    fin.web(&mut m, &GAP, -0.04, top, 44, &|s| fh(s) - 0.004);
    // The dorsal fairing along the tail cone's top, curving up into the fin.
    dorsal(&mut m);
    // The VOR antenna's two rods on the fin's top (the usual place on the
    // type; their fit on N343MM is not confirmed from the photographs).
    for sx in [-1.0f32, 1.0] {
        let p = fin.pt(top - 0.10, 0.12, 0.0, -1.0);
        m.tube(&mt(mat::PLASTIC, 0.75, 0.75, 0.73), &[p, p + Vec3::new(sx * 0.36, 0.05, 0.20)], &|t| 0.005 - 0.002 * t, 6, true);
    }

    let mut ru = Mesh::default();
    let r0 = RUDDER_Y0 - FIN_ROOT_Y;
    fin.skin(&mut ru, &ctrl, r0, top - 0.005, 44, &|s| fh(s) + 0.004, &|_| 1.0, 12, true);
    fin.cap(&mut ru, &ctrl, r0, fh(r0) + 0.004, 1.0, true);
    // The white tail light on the rudder's trailing edge, near the top.
    let ly = FIN_TIP_Y - 0.16;
    ru.lathe(&mt(mat::LAMP, 0.95, 0.95, 0.95).x(lamp::TAIL), Vec3::new(0.0, ly, rudder_te(ly) - 0.004), Vec3::Z, &[[0.012, 0.0], [0.012, 0.01], [0.0, 0.016]], 12, true);
    // The rudder's horn and its cable bolts at the foot.
    let hp = Vec3::new(0.0, RUDDER_Y0 + 0.03, fin_hinge(RUDDER_Y0 + 0.03) + 0.02);
    ru.rbox(&GREY, hp, Vec3::new(0.07, 0.010, 0.02), 0.004, Quat::IDENTITY);
    for sx in [-1.0f32, 1.0] {
        ru.bolt(&STEEL, hp + Vec3::new(sx * 0.062, 0.010, 0.0), Vec3::Y, 0.004);
    }
    let rax = Vec3::new(0.0, 1.0, 0.30).normalize();

    let mut ts = Mesh::default();
    structure(&stab, &mut ts, -1.85, 1.85, &[0.25, 0.60], &[(-1.5, 0.03, 0.80), (-1.0, 0.03, 0.80), (-0.5, 0.03, 0.80), (0.5, 0.03, 0.80), (1.0, 0.03, 0.80), (1.5, 0.03, 0.80)]);
    structure(&fin, &mut ts, 0.08, top - 0.08, &[0.20, 0.42], &[(0.35, 0.03, 0.45), (0.70, 0.03, 0.40)]);
    let k = b.fixed("tail structure", G_TAIL, ts);
    b.role(k, Role::TailStructure);
    let k = b.fixed("fin", G_TAIL, m);
    b.role(k, Role::Stab);
    // 14° up, 2° down ([T]): a drive for each way.
    let e = b.add(
        "stabilator",
        G_TAIL,
        st,
        Anim::hinge2(Drive::new(Input::Elevator, -STAB_UP).ramp(0.0, 1.0), Drive::new(Input::Elevator, -STAB_DOWN).ramp(-1.0, 0.0).offset(STAB_DOWN)),
        Vec3::new(0.0, STAB_Y, STAB_PIVOT_Z),
        Vec3::X,
        None,
    );
    b.role(e, Role::Elevator);
    // The tab: 3° up to 12° down over the trim wheel's range ([T]), and
    // with the stabilator (the ratio an estimate).
    let tz = STAB_LE_Z + STAB_C * TAB_H;
    let t = b.add("anti-servo tab", G_TAIL, tab, Anim::hinge2(Drive::new(Input::Elevator, -0.12), Drive::new(Input::Trim, 0.131).offset(0.079)), Vec3::new(0.0, STAB_Y, tz), Vec3::X, Some(e));
    b.role(t, Role::Elevator);
    let k = b.add("rudder", G_TAIL, ru, Anim::hinge(Drive::new(Input::Rudder, 0.4887)), Vec3::new(0.0, 0.185, fin_hinge(0.185)), rax, None);
    b.role(k, Role::Rudder);
}

/// The dorsal fairing: a thin fin on the tail cone's top from behind the
/// cabin back to the fin's leading edge, rising into it.
fn dorsal(m: &mut Mesh) {
    let y_end = FIN_ROOT_Y + 0.40;
    let (z0, z1) = (2.62, fin_le(y_end));
    let base1 = sec(z1).top - 0.01;
    m.patch(&WHITE.pat(pat::TAIL), 30, 16, true, |a, t| {
        let z = z0 + (z1 - z0) * a;
        let base = sec(z).top - 0.01;
        // Its top: rising slowly, then curving up into the fin's leading edge.
        let h = 0.012 + 0.05 * a + (y_end - base1 - 0.062) * a.powf(3.5);
        let w = 0.032 * (1.0 - 0.4 * a) * (a * 12.0).min(1.0);
        let th = -FRAC_PI_2 + TAU * t;
        let p = Vec3::new(w * th.cos(), base + h * (th.sin() * 0.5 + 0.5), z);
        (p, [z, t], 0.0)
    });
}

// ---------------------------------------------------------------- engine, propeller

fn engine(b: &mut Builder) {
    let mut m = Mesh::default();
    // The exhaust stack out of the bottom of the cowl, ahead of the firewall.
    let x = 0.12;
    let y0 = fuse_bottom_y(-1.22, x);
    let pts = [Vec3::new(x, y0 + 0.06, -1.30), Vec3::new(x, y0 - 0.02, -1.23), Vec3::new(x, y0 - 0.07, -1.15), Vec3::new(x, y0 - 0.09, -1.09)];
    m.tube(&mt(mat::EXHAUST, 0.3, 0.28, 0.26), &pts, &|t| 0.027 + 0.003 * smoothstep(0.85, 1.0, t), 16, false);
    let d = (pts[3] - pts[2]).normalize();
    m.tube(&mt(mat::BLACK, 0.01, 0.01, 0.01), &[pts[3] - d * 0.05, pts[3] + d * 0.001], &|_| 0.026, 16, true);
    b.fixed("exhaust", G_ENGINE, m);

    // The polished spinner and the two-blade fixed-pitch propeller (Sensenich
    // 76EM8S14-0-62: 76 in across, 62 in pitch).
    let mut sp = Mesh::default();
    // (its base a centimetre ahead of the cowling's face; the outline read off
    // side views of the type, [W]: nearly a cone with a slight belly)
    let len = COWL_FACE_Z - 0.013 - SPINNER_TIP_Z;
    let base = Vec3::new(0.0, THRUST_Y, SPINNER_TIP_Z + len);
    let prof: Vec<[f32; 2]> = (0..=26).map(|k| { let u = (k as f32 / 26.0 * FRAC_PI_2).sin(); [SPINNER_R * (1.0 - u.powf(1.35)).max(0.0).powf(0.8), u * len] }).collect();
    sp.lathe(&CHROME, base, Vec3::NEG_Z, &prof, 64, true);
    sp.lathe(&GREY, base, Vec3::NEG_Z, &[[SPINNER_R + 0.0015, -0.006], [SPINNER_R + 0.0015, 0.0], [0.0, 0.0]], 64, false);
    for k in 0..8 {
        let a = k as f32 / 8.0 * TAU + 0.2;
        let p = base + Vec3::new(a.cos(), a.sin(), 0.0) * (SPINNER_R * 0.985) - Vec3::Z * 0.02;
        sp.screw(&SCREW_STEEL, p, Vec3::new(a.cos(), a.sin(), -0.15), 0.0045, k as f32);
    }
    let blade_m = mt(mat::PROP, 0.5, 0.5, 0.5);
    let mut blades = Mesh::default();
    let kr = PROP_R / 0.975;
    for k in 0..2 {
        let mut bl = Mesh::default();
        let blade = Foil {
            at: Box::new(move |r: f32| {
                let rr = r / kr;
                let beta = (1.575 / (TAU * r.max(0.1))).atan() + 0.03;
                let shank = smoothstep(0.24, 0.12, rr);
                let mut c = (0.15 - 0.09 * ((rr - 0.55) / 0.45).powi(2)) * kr;
                c = c * (1.0 - shank) + 0.07 * shank;
                let mut tf = (0.18 - 0.11 * (rr - 0.22) / 0.75) / 0.10;
                tf = tf * (1.0 - shank) + 7.0 * shank;
                if rr > 0.93 {
                    let u = ((rr - 0.93) / 0.035).min(1.0);
                    let q = (1.0 - u * u).max(0.0).sqrt();
                    c *= 0.55 + 0.45 * q;
                    tf *= q.max(0.05);
                }
                let t = Vec3::X;
                let cdir = -t * beta.cos() + Vec3::Z * beta.sin();
                let up = Vec3::NEG_Z * beta.cos() - t * beta.sin();
                Sect { le: PROP_HUB + Vec3::Y * r - cdir * (0.35 * c) - up * (0.03 * c), c, cdir, up, tf }
            }),
            t: 0.10,
            camber: 0.035,
        };
        blade.skin(&mut bl, &blade_m, 0.08 * kr, 0.965 * kr, 36, &|_| 0.0, &|_| 1.0, 14, false);
        bl.transform(0, Mat4::from_translation(PROP_HUB) * Mat4::from_rotation_z(k as f32 * PI) * Mat4::from_translation(-PROP_HUB));
        blades.append(&bl);
    }
    let spin = Anim::hinge(Drive::new(Input::Prop, -1.0));
    let k = b.add("spinner", G_PROP, sp, spin, PROP_HUB, Vec3::Z, None);
    b.role(k, Role::Prop);
    let prop = b.add("blades", G_PROP, blades, spin, PROP_HUB, Vec3::Z, None);
    b.role(prop, Role::Prop);
    b.pieces[prop].vis = Vis::SlowProp;
    b.pieces[prop].occluder = false;
    let mut disc = Mesh::default();
    disc.disc(&mt(mat::PROPDISC, 0.1, 0.1, 0.1), PROP_HUB + Vec3::Z * 0.005, Vec3::Z, Vec3::Y, PROP_R, 64);
    let d = b.add("prop disc", G_PROP, disc, spin, PROP_HUB, Vec3::Z, None);
    b.role(d, Role::Prop);
    b.pieces[d].vis = Vis::FastProp;
    b.pieces[d].glass = true;
    b.pieces[d].occluder = false;
}

// ---------------------------------------------------------------- landing gear

/// The wheel fairings, read off side views of the type ([W]) against the
/// tyre and good to 2-3 cm: metres back from the nose, then the top's and
/// the bottom's heights above the axle, half the width. A round nose, a
/// long flat back, the underside swept up to a tail cut off square.
const MAIN_PANT: [[f32; 4]; 11] = [
    [0.000, 0.055, 0.055, 0.002],
    [0.012, 0.096, 0.016, 0.046],
    [0.050, 0.143, -0.029, 0.083],
    [0.120, 0.192, -0.068, 0.114],
    [0.240, 0.229, -0.094, 0.136],
    [0.400, 0.240, -0.102, 0.142],
    [0.560, 0.231, -0.094, 0.138],
    [0.740, 0.208, -0.063, 0.118],
    [0.900, 0.181, -0.024, 0.090],
    [1.020, 0.160, 0.008, 0.066],
    [1.080, 0.150, 0.024, 0.054],
];
const NOSE_PANT: [[f32; 4]; 10] = [
    [0.000, 0.045, 0.045, 0.002],
    [0.012, 0.085, 0.008, 0.044],
    [0.050, 0.136, -0.034, 0.080],
    [0.120, 0.192, -0.070, 0.110],
    [0.220, 0.228, -0.092, 0.128],
    [0.330, 0.238, -0.096, 0.131],
    [0.480, 0.228, -0.082, 0.124],
    [0.680, 0.203, -0.040, 0.099],
    [0.860, 0.176, 0.008, 0.068],
    [0.960, 0.160, 0.034, 0.050],
];
/// How far ahead of the axle each fairing's nose is.
const MAIN_PANT_NOSE: f32 = 0.40;
const NOSE_PANT_NOSE: f32 = 0.31;

/// Section of a wheel fairing `s` back from its nose: (centre height,
/// half width, half height up and down), about the axle.
fn pant_sec<const N: usize>(k: &[[f32; 4]; N], s: f32) -> (f32, f32, f32, f32) {
    let (t, b, w) = (keyed(k, 1, s), keyed(k, 2, s), keyed(k, 3, s));
    let mid = b + 0.45 * (t - b);
    (mid, w, t - mid, mid - b)
}
/// Height of a wheel fairing's back, `x` out and `s` back.
fn pant_top<const N: usize>(k: &[[f32; 4]; N], x: f32, s: f32) -> f32 {
    let (mid, w, up, _) = pant_sec(k, s);
    mid + up * (1.0 - (x.abs() / w).min(1.0).powf(2.5)).powf(1.0 / 2.5)
}
/// A wheel fairing's shell round the wheel at `axle` (plane.wgsl splits its
/// colours at the axle's height and darkens the slot the tyre comes out of).
fn spat<const N: usize>(m: &mut Mesh, axle: Vec3, k: &[[f32; 4]; N], ahead: f32) {
    let from = m.v.len();
    let l = k[N - 1][0];
    let ring = |s: f32, scale: f32, a: f32, dz: f32| -> SP {
        let (mid, w, up, down) = pant_sec(k, s);
        let (sn, cs) = (a * TAU).sin_cos();
        let e = |v: f32| v.signum() * v.abs().powf(2.0 / 2.5);
        let p = Vec3::new(w * e(sn) * scale, mid + (if cs > 0.0 { up } else { down }) * e(cs) * scale, s - ahead + dz);
        (axle + p, [s, a], 0.0)
    };
    // (rows closer together round the nose; the tail's edge rolled over)
    let mut rows: Vec<Vec<SP>> = (0..=52).map(|i| { let t = i as f32 / 52.0; (0..=56).map(|j| ring(l * t * t, 1.0, j as f32 / 56.0, 0.0)).collect() }).collect();
    for i in 1..=6 {
        let (sn, cs) = (i as f32 / 6.0 * FRAC_PI_2).sin_cos();
        rows.push((0..=56).map(|j| ring(l, 0.80 * cs.max(0.0).powf(0.35) + 0.20 * cs, j as f32 / 56.0, 0.014 * sn)).collect());
    }
    m.grid(&WHITE.pat(pat::COWL), &rows, true, false);
    face_out(m, from, |p| {
        let s = (p.z - axle.z + ahead).clamp(0.10, l - 0.10);
        axle + Vec3::new(0.0, pant_sec(k, s).0, s - ahead)
    });
}

/// The outline of the main leg's fairing (x out, z back from its leading
/// edge), `c` long and `t` thick: a round nose, flat sides, a blunt trailing
/// edge. Closed: the last point is the first.
fn leg_outline(c: f32, t: f32) -> Vec<Vec2> {
    let mut v: Vec<Vec2> = (0..=48)
        .map(|i| {
            let a = i as f32 / 48.0 * TAU;
            let x = 0.5 * (1.0 + a.cos());
            let h = if x < 0.30 { (1.0 - ((0.30 - x) / 0.30).powi(2)).max(0.0).sqrt() } else { 1.0 - 0.62 * ((x - 0.30) / 0.70).powf(1.7) };
            Vec2::new(if i <= 24 { 0.5 } else { -0.5 } * t * h, x * c)
        })
        .collect();
    v.push(v[0]);
    v
}

/// The main strut's line: inboard of the wheel, which sits on a stub axle.
pub const MAIN_STRUT_X: f32 = MAIN_AXLE.x - 0.080;
/// The main leg's fairing: its middle, how far ahead of the axle it starts,
/// its length and thickness (from the photographs, [W]; estimates).
const LEG_FAIR: [f32; 4] = [MAIN_AXLE.x - 0.058, 0.080, 0.47, 0.124];

fn gear(b: &mut Builder) {
    let f = wing_foil();
    // Main legs: the oleo's cylinder down from the wing in a short fairing
    // (fixed), its chromed piston, the axle block and the torque links (they
    // slide up as the strut takes the weight).
    let root = wing_at(&f, MAIN_STRUT_X, MAIN_AXLE.z, -1.0) + Vec3::Y * 0.02;
    let cyl_bot = Vec3::new(MAIN_STRUT_X, MAIN_AXLE.y + 0.27, MAIN_AXLE.z);
    let mut cyl = Mesh::default();
    cyl.tube(&PAINT_WHITE, &[root, cyl_bot], &|_| 0.030, 16, true);
    // The broad fairing round it, from the wing down into the wheel fairing.
    let [fx, ahead, flen, thick] = LEG_FAIR;
    let line = leg_outline(flen, thick);
    let at = |q: Vec2| Vec3::new(fx + q.x, 0.0, MAIN_AXLE.z - ahead + q.y);
    let foot_y = MAIN_AXLE.y + 0.205;
    let from = cyl.v.len();
    let rows: Vec<Vec<SP>> = (0..=6)
        .map(|i| {
            let t = i as f32 / 6.0;
            line.iter().map(|&q| {
                let p = at(q * Vec2::new(1.0 - 0.05 * t, 1.0));
                let y0 = wing_at(&f, p.x, p.z, -1.0).y + 0.012;
                (Vec3::new(p.x, y0 + (foot_y - y0) * t, p.z), [p.z, t], 0.0)
            }).collect()
        })
        .collect();
    cyl.grid(&WHITE.pat(pat::COWL), &rows, false, false);
    let axis = move |p: Vec3| Vec3::new(fx, p.y, p.z.clamp(MAIN_AXLE.z - ahead + 0.05, MAIN_AXLE.z - ahead + flen - 0.04));
    face_out(&mut cyl, from, axis);
    let (cl, cr) = b.pair(["left main strut", "right main strut"], [G_GEAR, G_GEAR], cyl, |_| Anim::Fixed, root, Vec3::Y, [None, None]);
    b.role(cl, Role::Gear(1)).role(cr, Role::Gear(2));
    let mut leg = Mesh::default();
    let foot = Vec3::new(MAIN_STRUT_X, MAIN_AXLE.y + 0.05, MAIN_AXLE.z);
    leg.tube(&CHROME, &[foot + Vec3::Y * 0.36, foot], &|_| 0.024, 14, true);
    leg.rbox(&PAINT_WHITE, foot + Vec3::new(0.0, -0.035, 0.0), Vec3::new(0.03, 0.05, 0.035), 0.01, Quat::IDENTITY);
    leg.tube(&STEEL, &[Vec3::new(MAIN_STRUT_X, MAIN_AXLE.y, MAIN_AXLE.z), MAIN_AXLE], &|_| 0.018, 10, true);
    // The torque links behind the strut, and the brake line.
    let knee = foot + Vec3::new(0.0, 0.10, 0.10);
    leg.tube(&PAINT_WHITE, &[foot + Vec3::new(0.0, 0.0, 0.03), knee], &|_| 0.008, 6, true);
    leg.tube(&PAINT_WHITE, &[knee, foot + Vec3::new(0.0, 0.21, 0.03)], &|_| 0.008, 6, true);
    leg.tube(&BLACK, &[foot + Vec3::new(0.02, 0.24, -0.03), foot + Vec3::new(0.03, 0.06, -0.035), MAIN_AXLE + Vec3::new(-0.06, 0.03, -0.04)], &|_| 0.0045, 6, false);
    let (ll, lr) = b.pair(["left main leg", "right main leg"], [G_GEAR, G_GEAR], leg, |s| Anim::slide(Drive::new(Input::Compress(if s < 0.0 { 1 } else { 2 }), 1.0), Vec3::Y), MAIN_AXLE, Vec3::Y, [None, None]);
    b.role(ll, Role::Gear(1)).role(lr, Role::Gear(2));
    let mut wh = Mesh::default();
    wheel(&mut wh, MAIN_AXLE, Vec3::X, MAIN_R, 0.075, 0.08, true);
    let (l, r) = b.pair(["left main wheel", "right main wheel"], [G_GEAR, G_GEAR], wh, |s| Anim::hinge(Drive::new(Input::Wheel(if s < 0.0 { 1 } else { 2 }), -1.0)), MAIN_AXLE, Vec3::X, [Some(ll), Some(lr)]);
    b.role(l, Role::Gear(1)).role(r, Role::Gear(2));
    let mut sp = Mesh::default();
    spat(&mut sp, MAIN_AXLE, &MAIN_PANT, MAIN_PANT_NOSE);
    // The cuff on its back that the leg's fairing slides into: a concave
    // skirt out onto the shell.
    let cuff = leg_outline(flen + 0.010, thick + 0.010);
    let n = cuff.len() - 1;
    let from = sp.v.len();
    let rows: Vec<Vec<SP>> = (0..=n)
        .map(|i| {
            let q = cuff[i] - Vec2::Y * 0.005;
            let d = cuff[(i + 1) % n] - cuff[(i + n - 1) % n];
            let mut o = Vec2::new(d.y, -d.x).normalize_or_zero();
            if o.dot(q - Vec2::new(0.0, flen * 0.45)) < 0.0 { o = -o; }
            let g = q + o * 0.050;
            let s = (g.y - ahead + MAIN_PANT_NOSE).clamp(0.02, 1.07);
            let w = pant_sec(&MAIN_PANT, s).1 * 0.96;
            let gx = (fx + g.x - MAIN_AXLE.x).clamp(-w, w);
            let lo = Vec3::new(MAIN_AXLE.x + gx, MAIN_AXLE.y + pant_top(&MAIN_PANT, gx, s) - 0.003, at(g).z);
            let hi = Vec3::new(fx + q.x, MAIN_AXLE.y + 0.312, at(q).z);
            let mid = Vec3::new(hi.x, lo.y.max(MAIN_AXLE.y + 0.215), hi.z);
            (0..=8).map(|j| {
                let t = j as f32 / 8.0;
                (hi * (1.0 - t) * (1.0 - t) + mid * 2.0 * t * (1.0 - t) + lo * t * t, [t, i as f32 / n as f32], 0.0)
            }).collect()
        })
        .collect();
    sp.grid(&WHITE.pat(pat::COWL), &rows, true, false);
    face_out(&mut sp, from, axis);
    let (l, r) = b.pair(["left wheel fairing", "right wheel fairing"], [G_GEAR, G_GEAR], sp, |_| Anim::Fixed, MAIN_AXLE, Vec3::X, [Some(ll), Some(lr)]);
    b.role(l, Role::Gear(1)).role(r, Role::Gear(2));

    // Nose leg: an oleo from the engine mount under the cowl, steered by the
    // rudder pedals; its fork and the wheel in their fairing.
    let top = Vec3::new(0.0, fuse_bottom_y(NOSE_AXLE.z + 0.04, 0.0) + 0.06, NOSE_AXLE.z + 0.04);
    let mid = Vec3::new(0.0, NOSE_AXLE.y + 0.42, NOSE_AXLE.z + 0.02);
    let mut nl = Mesh::default();
    // (no fairing on it: the housing, the chromed piston, the torque links
    // behind them and the shimmy damper stand in the open, [W])
    nl.tube(&PAINT_WHITE, &[top, mid], &|_| 0.033, 20, true);
    let low = Vec3::new(0.0, NOSE_AXLE.y + 0.21, NOSE_AXLE.z + 0.006);
    nl.tube(&CHROME, &[mid, low], &|_| 0.0235, 18, true);
    nl.lathe(&mt(mat::BLACK, 0.02, 0.02, 0.02), mid, low - mid, &[[0.034, -0.012], [0.034, 0.004], [0.026, 0.008], [0.0235, 0.008]], 20, false);
    let dark = mt(mat::SATIN, 0.055, 0.055, 0.058);
    let (hi, lo) = (mid + Vec3::new(0.0, 0.012, 0.034), low + Vec3::new(0.0, 0.035, 0.028));
    let knee = (hi + lo) * 0.5 + Vec3::Z * 0.085;
    for sx in [-1.0f32, 1.0] {
        let o = Vec3::X * sx;
        nl.tube(&dark, &[hi + o * 0.024, knee + o * 0.010], &|_| 0.0075, 8, true);
        nl.tube(&dark, &[lo + o * 0.026, knee + o * 0.013], &|_| 0.0075, 8, true);
    }
    for p in [hi, knee, lo] {
        nl.tube(&STEEL, &[p - Vec3::X * 0.031, p + Vec3::X * 0.031], &|_| 0.0055, 8, true);
    }
    nl.lathe(&dark, low + Vec3::Y * 0.030, Vec3::Y, &[[0.034, -0.030], [0.034, 0.010], [0.027, 0.014], [0.024, 0.014]], 20, false);
    nl.tube(&ALU, &[mid + Vec3::new(-0.075, 0.030, 0.045), mid + Vec3::new(0.050, 0.030, 0.045)], &|_| 0.011, 12, true);
    nl.tube(&CHROME, &[mid + Vec3::new(0.050, 0.030, 0.045), mid + Vec3::new(0.095, 0.030, 0.045)], &|_| 0.005, 8, true);
    nl.rbox(&PAINT_WHITE, Vec3::new(0.0, NOSE_AXLE.y + 0.195, NOSE_AXLE.z + 0.005), Vec3::new(0.095, 0.02, 0.03), 0.01, Quat::IDENTITY);
    for sx in [-1.0f32, 1.0] {
        let a = Vec3::new(sx * 0.09, NOSE_AXLE.y + 0.22, NOSE_AXLE.z);
        nl.rbox(&PAINT_WHITE, (a + NOSE_AXLE + Vec3::X * sx * 0.09) * 0.5, Vec3::new(0.007, 0.115, 0.024), 0.006, Quat::IDENTITY);
    }
    nl.tube(&STEEL, &[NOSE_AXLE - Vec3::X * 0.095, NOSE_AXLE + Vec3::X * 0.095], &|_| 0.012, 8, true);
    let fork = b.add("nose leg", G_GEAR, nl, Anim::turn_slide(Drive::new(Input::Steer, 1.0), Drive::new(Input::Compress(0), 1.0), Vec3::Y), Vec3::new(0.0, NOSE_AXLE.y, NOSE_AXLE.z), Vec3::Y, None);
    b.role(fork, Role::Gear(0));
    let mut nw = Mesh::default();
    wheel(&mut nw, NOSE_AXLE, Vec3::X, NOSE_R, 0.072, 0.08, false);
    let k = b.add("nose wheel", G_GEAR, nw, Anim::hinge(Drive::new(Input::Wheel(0), -1.0)), NOSE_AXLE, Vec3::X, Some(fork));
    b.role(k, Role::Gear(0));
    let mut ns = Mesh::default();
    spat(&mut ns, NOSE_AXLE, &NOSE_PANT, NOSE_PANT_NOSE);
    // The hole in its back that the leg comes through.
    let y = NOSE_AXLE.y + pant_top(&NOSE_PANT, 0.0, NOSE_PANT_NOSE);
    ns.lathe(&mt(mat::BLACK, 0.012, 0.012, 0.012), Vec3::new(0.0, y - 0.004, NOSE_AXLE.z + 0.008), Vec3::Y, &[[0.052, 0.0], [0.050, 0.0065], [0.0, 0.0065]], 28, false);
    let k = b.add("nose fairing", G_GEAR, ns, Anim::Fixed, NOSE_AXLE, Vec3::X, Some(fork));
    b.role(k, Role::Gear(0));
}

// ---------------------------------------------------------------- glass

/// The windshield and the side windows: a sheet over the skin wherever
/// `window` opens it.
fn glass(b: &mut Builder) {
    let (z0, z1) = (-1.00f32, 1.70f32);
    let nz = 150;
    let nt = 70;
    let rows: Vec<Vec<_>> = (0..=nz)
        .map(|i| {
            let z = z0 + (z1 - z0) * i as f32 / nz as f32;
            (0..=nt).map(|k| { let p = fuse_pt(z, k as f32 / nt as f32 * (FRAC_PI_2 + 0.2)); (p, [z, p.y], 0.0) }).collect()
        })
        .collect();
    let mut g = Mesh::default();
    g.grid(&mt(mat::GLASS, 0.0, 0.0, 0.0), &rows, false, false);
    let keep: Vec<bool> = g.v.iter().map(|v| window(Vec3::from(v.pos)) < 0.02).collect();
    let idx: Vec<u32> = g.i.chunks(3).filter(|t| t.iter().any(|&i| keep[i as usize])).flatten().copied().collect();
    g.i = idx;
    let l = g.mirror_x();
    g.append(&l);
    let k = b.fixed("windows", G_FUSE, g);
    b.pieces[k].glass = true;
    b.pieces[k].occluder = false;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The model's size against the published figures ([P]).
    #[test]
    fn dimensions_are_the_archers() {
        let model = build();
        let names: Vec<&str> = model.pieces.iter().map(|p| p.name).collect();
        for n in ["cowling", "cabin skin", "tail cone", "left wing", "right wing", "left flap", "right flap", "left aileron", "right aileron", "stabilator", "anti-servo tab", "fin", "rudder", "spinner", "blades", "nose leg", "nose wheel", "left main wheel", "right main wheel", "left wheel fairing", "nose fairing", "windows", "cabin", "yoke"] {
            assert!(names.contains(&n), "no {n}");
        }
        let (c, h) = model.bounds();
        let (lo, hi) = (c - h, c + h);
        println!("Archer III: {:.3} m long, {:.3} m across, {:.3} m tall", hi.z - lo.z, hi.x - lo.x, hi.y - GROUND_Y);
        // Span 35 ft 6 in.
        assert!((hi.x - lo.x - 10.82).abs() < 0.06, "span {}", hi.x - lo.x);
        // Length 24 ft, spinner tip to the rudder's trailing edge.
        assert!((hi.z - lo.z - 7.32).abs() < 0.06, "length {}", hi.z - lo.z);
        // Height 7 ft 3.6 in, at rest (the fin's top; the com whip stands a little higher).
        let top = model.pieces.iter().filter(|p| p.name == "fin" || p.name == "rudder").flat_map(|p| p.mesh.v.iter()).filter(|v| v.pos[2] > 4.0).map(|v| v.pos[1]).fold(f32::MIN, f32::max);
        assert!((top - GROUND_Y - 2.225).abs() < 0.03, "height {}", top - GROUND_Y);
        // Track 10 ft, wheelbase 6 ft 6.9 in, the stabilator 12 ft 10.5 in across.
        assert!((2.0 * MAIN_AXLE.x - 3.048).abs() < 0.01);
        assert!((MAIN_AXLE.z - NOSE_AXLE.z - 2.004).abs() < 0.02, "wheelbase {}", MAIN_AXLE.z - NOSE_AXLE.z);
        assert!((2.0 * STAB_HALF - 3.924).abs() < 0.01);
        // Wing area 170 sq ft: the planform out to the tip, less the tip's rounding.
        let n = 2000;
        let area: f32 = (0..n).map(|i| wing_sect((i as f32 + 0.5) / n as f32 * SPAN).c.min(CHORD) * SPAN / n as f32).sum::<f32>() * 2.0;
        assert!((area - 15.79).abs() < 0.45, "wing area {area}");
        // The chords: 63 in inboard, 42.2 in at the tip rib (a little more, the taper ending at the tip itself).
        assert!((wing_sect(2.0).c - 1.600).abs() < 1e-4);
        assert!((wing_sect(TIP_RIB).c - 1.09).abs() < 0.02, "tip chord {}", wing_sect(TIP_RIB).c);
        // The propeller clears the ground at rest, and the tyres stand on it with the struts out.
        let clear = PROP_HUB.y - PROP_R - GROUND_Y;
        assert!(clear > 0.14 && clear < 0.26, "prop clearance {clear}");
        assert!((MAIN_AXLE.y - MAIN_R - MAIN_GROUND).abs() < 1e-6);
        // The stabilator's pivot is aft of the tail cone's widest part and the fin stands on the cone.
        assert!(sec(4.0).top > FIN_ROOT_Y && STAB_LE_Z + STAB_C > TAIL_Z);
    }

    #[test]
    fn windows_are_where_the_cabin_is() {
        // Nothing opens in the bottom or the cowl; the windshield and three windows a side do.
        for z in [-2.0f32, -1.5, 0.4] {
            assert!(window(Vec3::new(0.1, -0.4, z)) > 0.0);
        }
        assert!(window(Vec3::new(0.0, 0.6, -0.7)) < 0.0, "windshield");
        assert!(window(Vec3::new(0.5, 0.45, 0.0)) < 0.0, "first window");
        assert!(window(Vec3::new(0.5, 0.42, 0.8)) < 0.0, "second window");
        assert!(window(Vec3::new(0.45, 0.36, 1.4)) < 0.0, "third window");
        assert!(window(Vec3::new(0.5, 0.45, 0.505)) > 0.0, "the post between the first two");
        // The pilot's eye sits behind the windshield's post, by the first window.
        assert!(cabin::EYE.z > WS[2][0] && cabin::EYE.z < W1[1][0]);
    }
}
