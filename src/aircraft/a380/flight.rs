//! The A380-841's `Spec` (Trent 970-84, weight variant WV008): mass,
//! engines, aerodynamics, limits and handling, tuned against published
//! performance. The tests `performance_is_an_a380`, `an_a380_stands_on_its_gear`,
//! `an_a380_takes_off_and_climbs`, `an_a380_approaches_and_lands` and
//! `an_a380_cannot_overstress_in_normal_law` in plane.rs check it (`cargo test a380`). Geometry (contacts, gear, eye, tail
//! break points) comes from `dims`, which lists the airframe's sources.
//!
//! Tags: [pub] published by Airbus or the authorities, [der] derived from a
//! published chart or table, [sec] secondary source, [anec] anecdotal (a
//! pilot's forum post), [est] my estimate from the physics or a design rule.
//!
//! # Sources
//!
//! - [AC] Airbus, *A380 Aircraft Characteristics - Airport and Maintenance
//!   Planning*, rev. Dec 01/25 (URL in dims.rs), PDF pages:
//!   - p30: WV008 MRW 577 t, MTOW 575 t, MLW 394 t, MZFW 369 t [pub]; p31:
//!     usable fuel 323,546 L = 253,983 kg at 0.785 kg/L [pub].
//!   - p132, payload/range, Trent 900, ISA, no wind, typical international
//!     profile (5% trip fuel, 30 min hold, 200 nm diversion): maximum
//!     structural payload 84 t to about 6,550 nm; maximum passenger payload
//!     about 52 t at about 7,950 nm; 35 t at about 8,780 nm with full tanks;
//!     about 9,500 nm with none [der, read off the chart]. 84 t is MZFW less
//!     the operating empty weight: OEW 285 t [der] (Airbus's early material
//!     said 277 t; 285 t is also what [WP] quotes now).
//!   - p135, take-off field length, ISA, Trent 900: at sea level about
//!     2,600 m at 550 t, 2,900 m at 575 t, 3,450 m at 600 t [der].
//!   - p142, landing field length, dry: at sea level about 1,580 m at
//!     300 t, 1,925 m at 394 t, 2,140 m at 450 t [der]. A dry-runway field
//!     length is the demonstrated distance from 50 ft (full manual braking,
//!     no reversers) divided by 0.6: about 1,155 m at 394 t.
//!   - p143: final approach speed 138 kt at MLW 395 t, approach category C
//!     [pub] (the threshold speed in CONF FULL, 1.23 VS1g).
//!   - p291, maximum pavement loads, WV008 at MRW: nose gear 40,190 kg
//!     static at the forward CG (37.8% MAC); per strut, at the aft CG (41%),
//!     wing gear 108,850 kg and body gear 163,270 kg [pub].
//!   - p72: brakes on every wing gear wheel and on the body gears' front
//!     and centre axles [pub]; p101-102: thrust reversers on the inboard
//!     engines only [pub]; p149: nose wheel steering ±70° [pub].
//! - [E012] EASA TCDS E.012 (Trent 900): Trent 970-84 take-off thrust
//!   334.29 kN (75,152 lbf), 5 min, flat rated to ISA+15 °C [pub].
//! - [ICAO] ICAO aircraft engine emissions databank (EASA,
//!   https://www.easa.europa.eu/en/downloads/131424/en ), UID 01P18RR103,
//!   Trent 970-84: rated 338.7 kN, bypass ratio 8.45; fuel flow per engine
//!   2.605 kg/s at take-off, 2.157 climbing out (85%), 0.720 on approach
//!   (30%), 0.255 idling (7%) [pub].
//! - [QF] Capt. R. de Crespigny, QF32 back story p345, "A380 (route)
//!   specifications",
//!   https://qf32.aero/2012/10/24/back-story-qf32-p-345-a380-route-specifications/ :
//!   Qantas Los Angeles-Sydney, 6,957 air nm in 14.4 h at Mach 0.84 (cost
//!   index 60), take-off at 568.6 t, trip fuel 195.6 t (1 t of it taxi);
//!   London-Singapore 5,689 air nm at Mach 0.845 from 537.3 t on 158.1 t;
//!   "about" 3,000 kg/h an engine in the cruise and 10,000 kg/h at take-off
//!   power; 550 KTAS "at ~35,000 ft" [sec, an A380 captain's figures].
//! - [FC] pilot study cards of the A380 limitations,
//!   https://www.brainscape.com/flashcards/a380-limitations-recalls-and-memory-item-13782817/packs/21497323 :
//!   VMO 340 kt / MMO 0.89; VFE CONF 1 263, 1+F 222 (back to CONF 1 by
//!   itself at 212), 2 220, 3 196, FULL 182 kt; VLO/VLE 250 kt / M0.55
//!   (220 kt / M0.48 gravity extension); tyres 204 kt over the ground;
//!   43,100 ft; load factor -1 to +2.5 g clean, 0 to +2 g otherwise [sec].
//! - [AFC] Airbus, *A380 Flight Controls* (2007, URL in dims.rs): normal law
//!   asks for load factor in pitch and roll rate in roll, with turn
//!   coordination, yaw damping and protections (stall, attitudes, overspeed)
//!   [pub]. The 15°/s top roll rate is the Airbus normal-law figure common
//!   to the family [sec].
//! - [PPR] "A380 speeds", PPRuNe Tech Log,
//!   https://www.pprune.org/tech-log/505580-a380-speeds.html : at 500 t
//!   V1 130, VR 140, V2 150, "clean" 235 kt; landing at 350 t, VAPP 135,
//!   "clean" 200 kt [anec]. ("Clean" is read as green dot, the best
//!   lift-over-drag speed.)
//! - [SKY] SKYbrary, A388, https://skybrary.aero/aircraft/a388 : indicative
//!   V2 150 kt, take-off 2,950 m, Vapp 138 kt, climb 2,500 fpm to FL150 and
//!   1,300 fpm to FL240 (at 240 kt), Mach 0.83 at 1,000 fpm above, cruise
//!   M0.85, ceiling FL430 [sec, unsourced and only indicative].
//! - [WP] https://en.wikipedia.org/wiki/Airbus_A380 : M0.85 cruise, 8,000 nm
//!   range, wing 845 m² [sec].
//! - [FBW] the FlyByWire A380X community model's flight_model.cfg
//!   (https://github.com/flybywiresim/aircraft): the flap angles (8/17/26/32°),
//!   and its inertias as a cross-check only.
//!
//! Not found in any public source: the FCOM's stall speeds (VS1g) and lift
//! curves, the drag polar, the thrust lapse, the TSFC in the cruise, the
//! inertias, the oleo characteristics. Everything below that is not tagged
//! [pub]/[der] is an estimate fitted to the published performance.
//!
//! # Mass, fuel and balance
//!
//! `Spec::mass` (tanks half full) is 448 t: OEW 285 t [der], 36 t aboard
//! (crew, some 300 passengers and their bags [est]) and half the fuel, 127 t;
//! with full tanks it weighs exactly its MTOW, 575 t. Payload up to 84 t
//! (MZFW 369 t less OEW). CG 37% MAC at the reference (`dims::CG_MAC`),
//! limits 29-44% [pub range at 300 t, est reference]. Inertia [est]: Roskam's nondimensional radii of gyration for a four-engine
//! transport (Rx 0.27, Ry 0.34, Rz 0.45, Airplane Design part V, as on the
//! C-130) at 448 t: Ixx = (b/2)² m Rx², Iyy = (L/2)² m Ry², Izz =
//! ((b + L)/4)² m Rz²: roll 52, pitch 68.6, yaw 132 x 10⁶ kg m². The same rule gives
//! the 747's published Heffley & Jewell inertias within 12%; the FBW model's
//! empty-weight figures are roll 73, pitch 82, yaw 120 x 10⁶ (here only the ground
//! reactions and the gyroscopic coupling use them: the aerodynamic moments
//! are angular accelerations, `Handling`).
//!
//! The landing gear carries the reference mass by wheel count: each wing
//! gear (4 wheels) two thirds of what each body gear (6) carries, which is
//! exactly the AC's per-strut ratio (108,850 / 163,270 kg, p291); the CG
//! 33.42 m from the nose then puts 7.2% on the nose gear (AC: 7.0% at
//! 37.8% MAC, 5.7% at 41%). Each oleo is set to compress `dims`' squat
//! (0.15 m nose, 0.20 m mains) under that load; at MTOW they take 0.20 and
//! 0.26 m of their 0.45 and 0.55 m. Brakes: all four wing gear wheels and
//! four of each body gear's six [pub], a tyre friction limit of 0.45 [est]
//! scaled by the braked wheels' share of the leg's load.
//!
//! # Engines (four Rolls-Royce Trent 970-84)
//!
//! 334.29 kN each [E012], 1,337 kN in all, 0.237 of MTOW. Thrust lapse
//! (the shared law: sigma^0.8 times 1 - a M + b M²): `mach_lapse`
//! [0.898, 0.392] puts it at 0.80 of static at lift-off (M0.25) and gives at
//! FL350, M0.85 about 0.20 of static, a high-bypass engine's maximum climb
//! thrust there [est]; fitted with the drag to the ceilings and the climb
//! below. Idle 22% N1 at 3.5% thrust [est]; idle to 90% thrust in about
//! 6.4 s (CS 25.119 allows 8). Reverse: only the inboard pair reverses
//! [pub], the outboard pair stays at idle; `reverse` 0.15 makes the net
//! reverse thrust about 140 kN [est: the two inboards at about a quarter of
//! their static thrust in reverse, less the outboards' idle].
//!
//! Fuel flow: the shared law makes it linear in thrust from `fuel_flow[0]`
//! to `[1]` whatever the height or Mach number, where a real engine's
//! specific consumption nearly doubles from the take-off to the cruise. The
//! cruise sets the range, so `[0, 1]` are fitted to it: 1.0 and 14.3 kg/s
//! give 12.0 t/h at FL350, M0.85, 450 t ([QF] "about 3,000 kg/h" an engine;
//! forums quote 12 t/h at 450 t [anec]). The price: the take-off flow,
//! 14.3 kg/s, is 37% over the ICAO databank's 10.42 kg/s (and [QF]'s
//! 11.1), and the approach's (about 14 t/h on a 3° glide at 394 t, at
//! 22% of static thrust) is well over the 8 t/h the ICAO flows give at that
//! thrust (between its 7% and 30% points); ground idle 1.47 kg/s against
//! ICAO's 1.02 at its 7% point.
//!
//! # Aerodynamics [est, fitted to the figures]
//!
//! Wing 845 m² [sec], span 79.75 m [pub]: aspect ratio 7.53. Lift slope
//! 5.0 a radian (the wing alone 4.2 by Helmbold's formula at 30° half-chord
//! sweep; plus the body and the tailplane), CL 0.215 at zero (body) angle of
//! attack: 2.5° in the cruise at 450 t (CL 0.43). CLmax [est, linear in
//! the flaps as the shared model is]: clean 1.40 (stall at 13.6°), CONF 1
//! (slats and droop noses) 1.72, 1+F 1.85, 2 2.00, 3 2.15, FULL 2.25 (14.2°),
//! the last from [AC p143]'s 138 kt = 1.23 VS1g at 395 t. That makes VS1g
//! 142 kt clean at MLW and 172 at MTOW (S speed 1.23 VS1g, 211 kt), 134 kt
//! in CONF 2 at 500 t (V2 at least 151: [PPR]'s 150) and 144 at MTOW (VR
//! 1.10 VS1g = 158 kt). Drag: CD0 0.0140 (about 4,000 m² wetted at a
//! skin-friction coefficient near 0.003 [est]), induced factor 0.046
//! (Oswald 0.92 with the tip fences and the well-loaded span [est]): best
//! L/D 19.7 at CL 0.55, i.e. green dot 255 kt at 500 t ([PPR] 235); L/D
//! 18.7 in the cruise. Lock's drag rise from Mach 0.78, adding 5 counts at
//! M0.85 and 30 at MMO. Gear 0.012; flaps 0.025 f + 0.035 f² (0.06 at
//! FULL): L/D 7.9 on the approach. Spoilers as the 747's. All of it fitted
//! together with the thrust to the cruise burn, ceilings, take-off and
//! landing distances below.
//!
//! # Handling
//!
//! The 747's response model (`Handling`) with its roll authority set for
//! [AFC]'s normal law: full sidestick gives about 15°/s. `fbw_g` 2.5 makes
//! the stick ask for load, +2.5 g to -1 g (the shared clamp's lower limit is
//! -0.4 times the upper) [FC]. Auto-trim holds the speed hands off.
//!
//! The shared clamp limits the angle of attack the stick asks for, not the
//! load, and the pitch damping (which falls with the true airspeed's rise at
//! height) and the stick's direct pitch moment move what it gets: with the
//! 747's damping a full pull at 7,000 m, 320 KIAS, light, overshot to 3.2 g
//! (3.5 after a full push) and broke a wing. The pitch damping is raised
//! (`pitch_d` 7.5, `ad_min` 0.6 [est]) so that full back stick, from any
//! speed, height and weight the test `an_a380_cannot_overstress_in_normal_law`
//! tries, peaks under 2.7 g, under the 2.8 g where the shared damage model
//! starts to fatigue the spar (`g_limit` + 0.2); the price is a held load
//! some 10-15% short of 2.5 g low down (2.3 g at 300 KIAS, 10,000 ft;
//! about 2.0 g at 250 KIAS) and of -1 g pushing (-0.75 g), and a pitch
//! response more damped on the approach than the 747's. `roll_ctl` 0.8
//! puts the roll rate back at 15°/s under the higher damping floor.
//!
//! # Reference targets and measured results
//!
//! (ISA, still air, sea level unless stated; KIAS indicated, KTAS true;
//! `cargo test a380 -- --nocapture` prints them)
//!
//! | Item | Conditions | Target (source) | Measured |
//! |---|---|---|---|
//! | VLS = 1.23 VS1g, CONF FULL | 395 t | 138 kt (AC p143) | 138 kt |
//! | VS1g clean | 394 t / 575 t | ~140-150 / ~170 [est] | 142 / 172 kt (S 211) |
//! | V2 >= 1.13 VS1g, CONF 2 | 500 t | ~150 kt (PPR) | 151 kt |
//! | Best L/D, green dot | 500 t | ~20; ~235 kt (PPR) | 19.7 at 255 kt EAS |
//! | Static thrust | 4 engines | 4 x 334.29 kN (E012) | 1,337 kN, 0.237 of MTOW |
//! | Ground standing | 448 / 575 t | nose 5.7-7.0%, wing/body per strut 0.667 (AC p291) | nose 7.2 / 7.1%, 0.67 / 0.66; level |
//! | Take-off, CONF 2, TOGA | 575 t | field 2,900 m (AC p135) = 1.15 x distance to 35 ft | VR 158; off after 2,212 m at 166 KIAS (166 kt GS < 204 tyre limit); 35 ft at 2,565 m: x 1.15 = 2,950 m; 8.6° most on the runway |
//! | Climb | 575 t, 1,000 to 10,000 ft at 250 KIAS | ~1,500-2,500 fpm (SKY) [est] | 1,906 fpm average |
//! | Time to initial cruise level | 575 t, brake release to FL300 (250 KIAS, 300 KIAS, M0.84) | ~20-30 min [est] | 30.1 min, 11.4 t |
//! | Cruise | 450 t, FL350, M0.85 | 12 t/h (QF, forums); alpha ~2-3° | 12.0 t/h, 490 KTAS, 291 KIAS, alpha 2.5°, L/D 18.7, N1 93% |
//! | Range at that burn (Breguet, cruise only) | MTOW, 52 t payload, 21 t reserves | 7,950 nm with climb and descent (AC p132) | 8,675 nm |
//! | The same | 568.6 t to 373 t (QF LAX-SYD) | 6,957 air nm flown at M0.84 | 7,719 nm |
//! | Climb left at M0.85 | 450 t FL350 / 350 t FL430 / 575 t FL300 / 575 t FL430 | ceiling: ~300 fpm left near the optimum; 43,100 ft limit (FC) | 417 / 342 / 152 / -949 fpm |
//! | Flat out | 448 t, FL350 | past MMO 0.89, short of MD 0.96 | M0.887 (just under MMO), intact |
//! | Spool | flight idle to 90% thrust | <= 8 s (CS 25.119) | 6.4 s |
//! | Roll | full sidestick, 250 KIAS | 15°/s (AFC, normal law) | 15.0°/s |
//! | Pitch | full sidestick, 300 KIAS, 10,000 ft | +2.5 / -1 g (FC) | 2.31 / -0.74 g held (2.37 / -0.77 peak) |
//! | Pitch, worst case | full back stick (and full forward then back) at 200-340 KIAS, 600-12,000 m, 330-575 t, clean, CONF 2 and FULL | no fatigue: under 2.8 g | 2.66 g at most (330 t, 7,000 m, 320 KIAS, after a full push); no fatigue |
//! | Trim | hands off, 250 KIAS, 10,000 ft, 3 min | holds the speed | 250-253 KIAS, +18 m, wings level |
//! | Approach | 394 t, CONF FULL, gear, 3°, VLS + 5 | ~2-3° nose up [est] | 141 kt, alpha 5.2°, pitch 2.3°, N1 56%, L/D 7.9 |
//! | Landing, brakes and spoilers | 394 t, from 50 ft at VLS 138 kt | 1,155 m: the 1,925 m field length x 0.6 (AC p142) | 322 m air + 823 m roll = 1,145 m; touch-down 134 KIAS at 543 fpm |
//! | Landing, + inboard reversers | same | shorter | 322 + 749 = 1,071 m |
//! | The game's final | 448 t, CONF FULL, 3° hands off | above VLS (147 kt here) | 149 kt, alpha 5.4°, throttle 0.47 |
//! | `--fly-check a380` | 448 t; CONF 1 take-off, rotating at 133 kt to 10° | (generic check) | off after 1,593 m at 165 kt, 106 m up 20 s later |
//! | `--fly-check`, power off | 448 t, 1,500 m, slowing to the stall | VS1g clean 152 kt [est above] | stalls at 152 KIAS, 13.3° |
//! | `--fly-check`, TOGA held level | 448 t, 1,500 m | (no high-speed protection modelled) | runs past VMO to ~400 KIAS and flutters apart (the 747: ~440 KIAS, the same) |
//!
//! # Simulator limitations and remaining discrepancies
//!
//! - One throttle and one N1 for all four engines, one engine health: no
//!   engine-out, asymmetric thrust or VMCG/VMCA, so no balanced field: the
//!   take-off check is the all-engine distance to 35 ft x 1.15 against the
//!   AC's field length (which may be engine-out limited instead).
//! - Reversers: the shared model spools all four engines to the reverse N1
//!   and scales their total; `reverse` is sized for the inboard pair's net
//!   effect, but the gauges and the sound show four engines spooling up.
//! - Fuel flow is linear in thrust (see "Engines"): cruise matched, take-off
//!   flow 37% high and the approach's higher still; Breguet ranges come out about 9-11%
//!   long against the AC's chart and Qantas's route (cruise only, at the
//!   optimum height, no step climbs, winds or ageing).
//! - No thrust ratings (TOGA / FLX / MCT / CL): full throttle is TOGA at any
//!   height, so the climb has a little more thrust than the real one's
//!   climb rating, and nothing derates the take-off.
//! - Fly-by-wire: only the load-factor clamp exists (`fbw_g`), the same
//!   +2.5 / -1 g with the flaps out where the real one has 0 / +2 g; no
//!   alpha protection or alpha floor, no bank (67°) or pitch (+30 / -15°)
//!   limits, no high-speed protection: the stall is the shared model's, at
//!   CLmax as above. Normal law's flight-path stability is the shared
//!   auto-trim. The clamp is on the angle of attack asked for, not on g:
//!   the held load varies with speed and height, 2.0-2.6 g for full back
//!   stick (see "Handling"), never into the fatigue range.
//! - At full thrust held level low down nothing stops it running past VMO
//!   (340 kt) to the shared flutter speed (VMO + 50 kt): at 1,500 m TOGA
//!   gives some 690 kN against 350 kN of drag at 400 KIAS, so a real one
//!   would overspeed too, its high-speed protection and the crew pulling
//!   the power back where this one has neither. The 747 does the same in
//!   the same check: a shared limitation, left alone.
//! - The flap lever's CONF 1 is the slats (and droop noses) alone; CONF
//!   1+F's automatic retraction at 212 kt is not modelled; the slats run
//!   at the shared rate and add no drag of their own. VFE CONF 1 (263 kt)
//!   and VLE (250 kt / M0.55) show on the PFD's VMAX but are not enforced
//!   (no flap or gear damage for them), nor the 204 kt tyre limit.
//! - No Mach effect on the lift curve or CLmax (no buffet boundary but the
//!   Mach buffet the shared code shakes near MMO); flat out at FL350 it
//!   settles just under MMO (M0.887) where the real one can be driven past
//!   it toward MD.
//! - Brakes: one pedal pressure, no autobrake (LO / 2 / 3 / HI / RTO), no
//!   brake-to-vacate, no anti-skid modelling beyond the friction limit.
//! - Body gear steering is not modelled (the nose wheel alone steers, ±70°).
use super::dims::*;
use crate::aircraft::{Engine, Fan, Handling, Hole, Hull, Leg, Part, Sound, Spec, Tail};
use glam::DVec3;

const KT: f64 = 1.0 / 1.94384;

// ---------------------------------------------------------------- limits
// (The flight deck's displays read these: keep them `pub` and their meaning stable.)

/// VMO 340 KIAS and MMO 0.89 [sec FC].
pub const VMO_KT: f64 = 340.0;
pub const MMO: f64 = 0.89;
/// Landing gear: extension (VLO ext.), retraction and extended (VLE) 250 KIAS
/// or Mach 0.55; 220 kt / M0.48 for a gravity extension [sec FC].
#[cfg_attr(not(test), allow(dead_code))] // (the tests and the shader's copies check against them)
pub const VLO_KT: f64 = 250.0;
#[cfg_attr(not(test), allow(dead_code))] // (the tests and the shader's copies check against them)
pub const VLE_KT: f64 = 250.0;
#[cfg_attr(not(test), allow(dead_code))] // (the tests and the shader's copies check against them)
pub const VLE_MACH: f64 = 0.55;
/// The flap lever's detents, as the pilot calls them, and for each the flap
/// angle (deg) and VFE (KIAS) [sec FC; flap angles FBW]. CONF 1 is the slats
/// alone. CONF 1+F retracts to CONF 1 by itself at 212 kt after take-off on
/// the real aircraft (not modelled). Clean, VFE_KT is VMO.
pub const CONF_NAMES: [&str; 6] = ["0", "1", "1+F", "2", "3", "FULL"];
pub const FLAP_DEG: [f64; 6] = [0.0, 0.0, 8.0, 17.0, 26.0, 32.0];
pub const VFE_KT: [f64; 6] = [VMO_KT, 263.0, 222.0, 220.0, 196.0, 182.0];
/// The highest tyre speed, knots over the ground [sec FC] (not enforced by the model).
#[cfg_attr(not(test), allow(dead_code))] // (the tests and the shader's copies check against them)
pub const TYRE_KT: f64 = 204.0;
/// Weights (kg) of the variant flown, WV008 [pub AC p30]; the operating
/// empty weight [der AC p132, see the module docs].
#[cfg_attr(not(test), allow(dead_code))] // (the tests and the shader's copies check against them)
pub const MTOW: f64 = 575_000.0;
#[cfg_attr(not(test), allow(dead_code))] // (the tests and the shader's copies check against them)
pub const MLW: f64 = 394_000.0;
pub const MZFW: f64 = 369_000.0;
pub const OEW: f64 = 285_000.0;

/// The reference mass's weight and the share of it on the nose gear (the
/// mains' wheels weighted by their count: 8 wing, 12 body; see the module docs).
const W_REF: f64 = 448_000.0 * 9.81;
const MAIN_D: f64 = (8.0 * WING_GEAR_D as f64 + 12.0 * BODY_GEAR_D as f64) / 20.0;
const NOSE_SHARE: f64 = (MAIN_D - ZN as f64) / (MAIN_D - NOSE_D as f64);

/// VFE as the `Spec` takes it (m/s; none clean).
const VFE: [f64; 6] = [1e9, VFE_KT[1] * KT, VFE_KT[2] * KT, VFE_KT[3] * KT, VFE_KT[4] * KT, VFE_KT[5] * KT];

/// A main gear leg: `wheels` on its bogie, `braked` of them with brakes
/// (the body gear's aft axle has none [pub AC p72]).
const fn main_leg(x: f32, z: f32, wheels: f64, braked: f64, name: &'static str, kick: f64) -> Leg {
    Leg {
        at: DVec3::new(x as f64, by(-MAIN_SQUAT) as f64, z as f64),
        wheel_r: MAIN_TYRE_R as f64,
        travel: 0.55,
        // compressed MAIN_SQUAT at rest under this leg's wheels' share of what the nose does not carry
        k: W_REF * (1.0 - NOSE_SHARE) * wheels / 20.0 / MAIN_SQUAT as f64,
        c: 6.0e5 * wheels / 4.0,
        nf_max: 1.2e7 * wheels / 4.0,
        steer: 0.0,
        brakes: true,
        side_k: 1.0e6 * wheels / 4.0,
        side_mu: 0.8,
        roll_k: 2.0e4 * wheels / 4.0,
        roll_mu: 0.015,
        brake_k: 5.0e5 * braked / 4.0,
        // the braked wheels' share of the leg's load at the tyres' friction limit
        brake_mu: 0.45 * braked / wheels,
        fold_vn: 5.0,
        fold_kick: DVec3::new(0.3, 0.0, kick),
        name,
    }
}

pub static SPEC: Spec = Spec {
    id: 11,
    name: "Airbus A380-800",
    keys: &["a380", "a380-800", "a388", "superjumbo"],
    blurb: "Double-deck four-engine airliner, 450 t. Heavy, but fly-by-wire smooth: the sidestick asks for g, 2.5 at most. Mach 0.85 cruise; CONF 2 to take off, rotating at about 140 kt (160 at 575 t); CONF FULL and about 150 kt on final (143 at its 394 t landing weight). / speedbrake, Z reversers (inboard engines only).",
    origin: None,
    ext: None,
    // The house colours, rendered by assets/aircraft/liveries/stills.sh a380.
    still: include_bytes!("../../../assets/aircraft/a380.png"),
    paint: None,
    build: super::build,
    // [est] How the empty mass (285 t) divides; the wings with their two engines each.
    groups: [("fuselage", 130_000.0), ("tail", 15_000.0), ("left wing", 53_500.0), ("right wing", 53_500.0), ("flight deck", 10_000.0), ("radome", 400.0), ("gear", 22_600.0)],
    span: SPAN,
    wing_sect,
    fuse: |z| {
        let s = sec(z);
        (s.top, s.mid, s.bot)
    },
    aileron: [AILERONS[0][0], AILERONS[2][1]],
    tank: TANK,
    tail: Tail {
        fin_y0: by(FIN_ROOT_H),
        fin_h: FIN_H,
        rudder_y0: by(FIN_ROOT_H) + RUDDERS[0][0],
        rudder_h: RUDDERS[1][1] - RUDDERS[0][0],
        stab_root: STAB_ROOT,
        elev_root: ELEV_ROOT,
        break_z: [bz(D_CONE), bz(62.0)],
        fin_base: DVec3::new(0.0, by(10.6) as f64, bz(57.0) as f64),
        fin_tip: DVec3::new(0.0, by(HEIGHT) as f64, bz(68.0) as f64),
        stab_tip: DVec3::new(STAB_SPAN as f64 - 0.1, by(9.15) as f64, bz(70.7) as f64),
    },
    eye: EYE,
    eye2: None,
    sees_inside: super::deck::sees_inside,
    hotspots: &[],
    contacts: &[
        // the radome, under it, over the flight deck, the nose's sides
        ([0.0, by(4.74) as f64, bz(0.0) as f64], Part::Nose),
        ([0.0, by(3.10) as f64, bz(1.30) as f64], Part::Nose),
        ([0.0, by(8.20) as f64, bz(3.20) as f64], Part::Nose),
        ([-2.40, by(5.50) as f64, bz(2.50) as f64], Part::Nose),
        ([2.40, by(5.50) as f64, bz(2.50) as f64], Part::Nose),
        // the belly, the belly fairing, the sides, the crown
        ([0.0, by(FUSE_BOT_H) as f64, bz(8.0) as f64], Part::Belly),
        ([0.0, by(FUSE_BOT_H) as f64, bz(16.0) as f64], Part::Belly),
        ([0.0, by(FAIRING_BOT_H) as f64, bz(32.0) as f64], Part::Belly),
        ([0.0, by(2.45) as f64, bz(48.0) as f64], Part::Belly),
        ([-FUSE_HALF_W as f64, by(FUSE_MID_H) as f64, bz(12.0) as f64], Part::Side),
        ([FUSE_HALF_W as f64, by(FUSE_MID_H) as f64, bz(12.0) as f64], Part::Side),
        ([-FUSE_HALF_W as f64, by(6.5) as f64, bz(45.0) as f64], Part::Side),
        ([FUSE_HALF_W as f64, by(6.5) as f64, bz(45.0) as f64], Part::Side),
        ([-FAIRING_HALF_W as f64, by(3.0) as f64, bz(33.0) as f64], Part::Side),
        ([FAIRING_HALF_W as f64, by(3.0) as f64, bz(33.0) as f64], Part::Side),
        ([0.0, by(10.75) as f64, bz(15.0) as f64], Part::Roof),
        ([0.0, by(10.80) as f64, bz(35.0) as f64], Part::Roof),
        ([0.0, by(10.80) as f64, bz(52.0) as f64], Part::Roof),
        // under the nacelles
        ([-ENG[0][0] as f64, by(NAC_LOW_H[0]) as f64, bz(ENG[0][2] + 2.5) as f64], Part::Pod(0)),
        ([ENG[0][0] as f64, by(NAC_LOW_H[0]) as f64, bz(ENG[0][2] + 2.5) as f64], Part::Pod(1)),
        ([-ENG[1][0] as f64, by(NAC_LOW_H[1]) as f64, bz(ENG[1][2] + 2.5) as f64], Part::Pod(0)),
        ([ENG[1][0] as f64, by(NAC_LOW_H[1]) as f64, bz(ENG[1][2] + 2.5) as f64], Part::Pod(1)),
    ],
    // under the upswept tail cone
    tail_pts: &[[0.0, by(2.70) as f64, bz(51.0) as f64], [0.0, by(3.85) as f64, bz(57.0) as f64], [0.0, by(5.30) as f64, bz(63.0) as f64], [0.0, by(6.55) as f64, bz(68.0) as f64], [0.0, by(8.0) as f64, bz(D_TAIL) as f64]],
    wing_st: [6.0 / SPAN, 13.0 / SPAN, 20.0 / SPAN, 28.0 / SPAN, 36.0 / SPAN],
    hard: [
        DVec3::new(0.0, by(4.74) as f64, bz(0.0) as f64),
        DVec3::new(-SPAN as f64, by(7.45) as f64, bz(48.5) as f64),
        DVec3::new(SPAN as f64, by(7.45) as f64, bz(48.5) as f64),
        DVec3::new(0.0, by(8.28) as f64, bz(D_TAIL) as f64),
        DVec3::new(0.0, by(HEIGHT) as f64, bz(68.0) as f64),
        DVec3::new(0.0, by(FAIRING_BOT_H) as f64, bz(32.0) as f64),
        DVec3::new(ENG[0][0] as f64, by(NAC_LOW_H[0]) as f64, bz(ENG[0][2] + 2.5) as f64),
    ],
    gear: &[
        Leg {
            at: DVec3::new(0.0, by(-NOSE_SQUAT) as f64, bz(NOSE_D) as f64),
            wheel_r: NOSE_TYRE_R as f64,
            travel: 0.45,
            k: W_REF * NOSE_SHARE / NOSE_SQUAT as f64,
            c: 4.0e5,
            nf_max: 6.0e6,
            steer: 1.0,
            brakes: false,
            side_k: 4.0e5,
            side_mu: 0.8,
            roll_k: 1.0e4,
            roll_mu: 0.015,
            brake_k: 0.0,
            brake_mu: 0.0,
            fold_vn: 3.8,
            fold_kick: DVec3::new(-0.4, 0.0, 0.0),
            name: "NOSE GEAR",
        },
        main_leg(-WING_TRACK * 0.5, WING_AXLE.z, 4.0, 4.0, "LEFT WING GEAR", 0.3),
        main_leg(WING_TRACK * 0.5, WING_AXLE.z, 4.0, 4.0, "RIGHT WING GEAR", -0.3),
        main_leg(-BODY_TRACK * 0.5, BODY_AXLE.z, 6.0, 4.0, "LEFT BODY GEAR", 0.2),
        main_leg(BODY_TRACK * 0.5, BODY_AXLE.z, 6.0, 4.0, "RIGHT BODY GEAR", -0.2),
    ],
    hull: Hull { k: 2.5e7, c: 3.8e6, nf_max: 5.0e7, drag: 1.2e6 },
    hole: Hole {
        fus: [FUSE_HALF_W, 0.5 * (FUSE_TOP_H - FUSE_BOT_H), by(0.5 * (FUSE_TOP_H + FUSE_BOT_H)), 2.8],
        wing: [by(WING_ROOT_H), DIHEDRAL, 1.2, 0.17],
        stab: [by(STAB_ROOT_H), 0.45, STAB_SPAN],
        fin: [by(FIN_ROOT_H), FIN_H, 0.75, 0.25],
        pods: [[ENG[0][0], by(ENG[0][1]), NAC_R], [ENG[1][0], by(ENG[1][1]), NAC_R]],
    },
    // Tanks half full: 448 t (OEW 285 t, 36 t aboard, 127 t of fuel); with
    // them full it weighs its MTOW, 575 t.
    mass: 448_000.0,
    fuel_kg: 253_983.0,
    // Idle, full thrust (see "Engines": fitted to the cruise burn).
    fuel_flow: [1.0, 14.3, 15.0],
    payload: [36_000.0, MZFW - OEW, 0.5],
    mac: MAC as f64,
    cg: [CG_MAC as f64, 0.29, 0.44],
    fuel_arm: 1.0,
    // Pitch, yaw, roll [est: Roskam's radii of gyration at 448 t].
    inertia: DVec3::new(68.6e6, 132.0e6, 52.0e6),
    wing_area: WING_AREA as f64,
    b: B as f64,
    cl0: 0.215,
    cl_a: 5.0,
    cd0: 0.0140,
    // 1 / (pi A e), A 7.53, e 0.92
    k_ind: 0.046,
    cd_gear: 0.012,
    cd_flap: [0.025, 0.035],
    flap_cl: 0.80,
    stall_alpha: 0.237,
    stall_flap: 0.053,
    stall_slat: 0.063,
    alpha_trim: 0.20,
    mcrit: 0.78,
    cd_wave: 0.0,
    spoiler_cd: 0.06,
    spoiler_cl: 0.45,
    chute: None,
    // CONF 0, 1 (slats only), 1+F, 2, 3, FULL; the slats from CONF 1.
    flaps: &FLAP_DEG,
    vfe: &VFE,
    flap_rate: 1.0 / 40.0,
    slats_at: 1,
    lever: None,
    gear_rate: 1.0 / 12.0,
    vne: VMO_KT * KT,
    mmo: MMO,
    // [est] flutter sets in 50 kt past VMO, as on the 747.
    flutter_v: (VMO_KT + 50.0) * KT,
    inlet_mach: 0.0,
    dry_mach: 0.0,
    // Limit load 2.5 g clean [sec FC], ultimate 1.5 times it (3.75 g). As
    // the 747's, `g_limit` sits 0.1 g over the limit load: the shared damage
    // model fatigues the spar from 0.2 g past it (2.8 g here), a margin over
    // normal law's peaks (under 2.7 g, see "Handling").
    g_limit: 2.6,
    g_break: 3.8,
    // Normal law: the sidestick asks for load factor, +2.5 g to -1 g (the
    // shared clamp is -0.4 times the top: exactly -1 g).
    fbw_g: 2.5,
    // Nose wheel steering ±70° [pub AC p149].
    steer_max: 1.22,
    steer_fade: 12.0,
    engine: Engine::Fan(Fan {
        n: 4,
        thrust: 334_290.0,
        idle: 0.22,
        idle_thrust: 0.035,
        // [est] the Trent 900's fan at 100% N1
        n1_rpm: 2900.0,
        spool_up: 0.55,
        spool_down: 0.5,
        reverse: 0.15,
        reverser_time: 2.0,
        boost: 1.05,
        mach_lapse: [0.898, 0.392],
        nozzle_z: bz(ENG[0][2] + CORE_EXIT) as f64,
    }),
    handling: Handling {
        q_ref: 11_000.0,
        a_max: 1.5,
        damp_v: 68.0,
        // (raised from the 747's 0.3 with `pitch_d` and `roll_ctl`: see "Handling")
        ad_min: 0.6,
        ad_max: 1.5,
        pitch_k: 3.0,
        pitch_k_lost: 1.0,
        pitch_ctl: 0.25,
        alpha_ctl: 0.2,
        pitch_d: 7.5,
        roll_ctl: 0.8,
        roll_d: 2.75,
        roll_beta: 0.25,
        roll_clean: 0.6,
        yaw_ctl: 0.18,
        yaw_beta: 1.2,
        yaw_d: 2.5,
        dihedral: 0.08,
        adverse: 0.1,
        stall_pitch: 0.3,
        stall_drop: 0.5,
        stall_yaw: 0.8,
    },
    cruise: 130.0,
    approach: (150.0 * KT, 5),
    cam_dist: 95.0,
    shadow_r: 44.0,
    sound: Sound::Jet,
};
