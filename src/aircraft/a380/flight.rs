//! The A380-841's `Spec` (Trent 970-84, weight variant WV008): mass,
//! engines, aerodynamics, limits and handling, tuned against published
//! performance. The tests `performance_is_an_a380`, `an_a380_stands_on_its_gear`,
//! `an_a380_takes_off_and_climbs`, `an_a380_approaches_and_lands`,
//! `an_a380_breaks_its_gear_landing_hard`,
//! `an_a380_cannot_overstress_in_normal_law` and `an_a380_is_protected` in
//! plane.rs and `handling_of_an_a380*` in plane/modes.rs check it (`cargo test a380`);
//! `an_a380_lands_braking_from_touchdown` and
//! `an_a380_stays_on_its_nose_wheel_until_rotated` hold the targets the two
//! known problems below still miss (`cargo test a380 -- --ignored`). Geometry (contacts, gear, eye, tail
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
//! empty-weight figures are roll 73, pitch 82, yaw 120 x 10⁶. Fuel sits
//! 0.6 m aft of the reference CG on average [est: the wing tanks behind the
//! swept wing's root and the trim tank in the tailplane], so full tanks put
//! the CG at about 38% MAC at MTOW.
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
//! It flies on the surface-element model (aero.rs, docs/aero.md): `RIG`,
//! its geometry from `dims`, its sections, flaps and slats fitted so that
//! the strips stall where the polar above says (the 1 g stall on the
//! strips at sea level comes within 2% of it in every configuration: 142 /
//! 170 kt clean at 395 / 575 t, 133 kt CONF 2 at 500 t, 149 / 142 / 139 kt
//! CONF 1+F / 2 / 3 at MTOW, 112-114 kt FULL at 395 t) and the approach is
//! flown near 5 degrees angle of attack. `LAW`, the Airbus normal law the
//! A350 and the A320 fly (`Plane::airbus_law`), commands the strips through
//! the flight control system's dynamic inversion: the sidestick asks for
//! load (+2.5 / -1 g clean, +2 / 0 g with slats or flaps) and roll rate (15
//! deg/s), let go it holds the flight path and the bank, and its
//! protections keep it inside the angle of attack, speed, attitude and
//! bank limits; it trims the stabiliser itself. The `Handling` gains below
//! are the older whole-aircraft model's, left for reference: with a rig
//! they no longer fly it.
//!
//! What is estimated in the rig: the wing's section (lift slope, zero-lift
//! angle, cl_max, cm0 -0.08 for an aft-loaded supercritical section), the
//! tailplane's rigging (4 degrees leading edge up against the stabiliser's
//! trim, which then reads about 3 degrees nose up in the cruise), the
//! stabiliser's range (3.5 nose down to 14 nose up), the share of the
//! lifting-line downwash at the tail (0.8: its tailplane sits some 4 m
//! above the wing's plane), the fuselage's coefficients (the A350's) and
//! the control travel.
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
//! | Ground standing | 448 / 575 t | nose 5.7-7.0%, wing/body per strut 0.667 (AC p291) | nose 7.2 / 6.7%, 0.67 / 0.66; level |
//! | Strips' 1 g stall against the polar | sea level, every configuration | the polar's (above) | within 2%: clean 142 / 170 kt at 395 / 575 t; CONF 2 133 kt at 500 t; 1+F / 2 / 3 149 / 142 / 139 kt at MTOW; FULL 112-114 kt at 395 t |
//! | Take-off, CONF 2, TOGA | 575 t | field 2,900 m (AC p135) = 1.15 x distance to 35 ft | VR 158; off after 2,045 m at 159 KIAS (159 kt GS < 204 tyre limit); 35 ft at 2,393 m: x 1.15 = 2,752 m; 9.9° most on the runway |
//! | Climb | 575 t, 1,000 to 10,000 ft at 250 KIAS | ~1,500-2,500 fpm (SKY) [est] | 1,889 fpm average |
//! | Time to initial cruise level | 575 t, brake release to FL300 (250 KIAS, 300 KIAS, M0.84) | ~20-30 min [est] | 31.8 min, 11.9 t |
//! | Cruise | 450 t, FL350, M0.85 | 12 t/h (QF, forums); alpha ~2-3° | 12.2 t/h, 490 KTAS, 291 KIAS, alpha 2.3°, L/D 18.3, N1 94% |
//! | Range at that burn (Breguet, cruise only) | MTOW, 52 t payload, 21 t reserves | 7,950 nm with climb and descent (AC p132) | 8,535 nm |
//! | The same | 568.6 t to 373 t (QF LAX-SYD) | 6,957 air nm flown at M0.84 | 7,594 nm |
//! | Climb left at M0.85 | 450 t FL350 / 350 t FL430 / 575 t FL300 / 575 t FL430 | ceiling: ~300 fpm left near the optimum; 43,100 ft limit (FC) | 355 / 290 / 88 / -982 fpm |
//! | Flat out | 448 t, FL350 | past MMO 0.89, short of MD 0.96 | M0.884 (just under MMO), intact |
//! | Spool | flight idle to 90% thrust | <= 8 s (CS 25.119) | 6.3 s |
//! | Roll | full sidestick, 250 KIAS | 15°/s (AFC, normal law) | 16.3°/s; the bank stops at 66.9° (67) |
//! | Pitch | full sidestick, 300 KIAS, 10,000 ft | +2.5 / -1 g (FC), pitch +30 / -15° | 2.34 g at most back (20° nose up); forward, the attitude protection holds it to 0.18 g (9° nose down) |
//! | Pitch, worst case | full back stick (and full forward then back) at 200-340 KIAS, 600-12,000 m, 330-575 t, clean, CONF 2 and FULL | no fatigue (from 2.85 g) | 2.80 g at most (330 t, 1,500 m, 340 KIAS, after a full push); no fatigue |
//! | Protections | power off, full back stick, clean and FULL; TOGA, full forward stick | cannot be stalled; under VMO + 16 kt (the A350's law) | never stalls (alpha 1.3-1.7° short of the strips' stall); 353 KIAS at most |
//! | Hands off | 250 KIAS, 10,000 ft, 3 min | holds the path and the speed | 252 KIAS, +0 m, wings level |
//! | Approach | 394 t, CONF FULL, gear, 3°, VLS + 5 | ~2-3° nose up [est] | 144 kt, alpha 4.7°, pitch 1.7°, N1 61%, L/D 7.1 |
//! | Landing, brakes and spoilers | 394 t, from 50 ft at VLS 138 kt, flared on the sink rate | 1,155 m: the 1,925 m field length x 0.6 (AC p142) | 535 m air + 621 m roll = 1,156 m; touch-down 130 KIAS at 138 fpm |
//! | Landing, + inboard reversers | same | shorter | 535 + 580 = 1,115 m |
//! | The game's final | 448 t, CONF FULL, 3° hands off | above VLS (147 kt here) | 150 kt, alpha 5.3°, throttle 0.54 |
//! | Handling (modes.rs) | M0.85 FL350; 150 kt CONF FULL | MIL-F-8785C Level 1, class III | short period and phugoid without overshoot (the law's), Dutch roll 2.9 / 3.7 s at ζ 0.43 / 0.41 |
//! | Take-off roll, hands off (`an_a380_stays_on_its_nose_wheel_until_rotated`, NOT MET) | 350 / 448 / 575 t, CONF 1+F, 2, 3, TOGA, the trim `spawn_ground` sets | nose wheel loaded to VR + 15 kt; ~3°/s pulled at VR | nose wheel under 10% of its static load from 117 / 129 / 141 kt (1+F, VR 128 / 145 / 164), 110 / 119 / 128 kt (2, VR 123 / 139 / 158), 98 / 105 / 115 kt (3, VR 119 / 134 / 152); it rotates and lifts off by itself (CONF 3 at 575 t: off at 143 kt, before VR); pulled at VR, 8-10°/s |
//! | Landing, full brakes from main-gear touch-down (`an_a380_lands_braking_from_touchdown`, NOT MET) | 394 / 448 t, CONF FULL, VLS to VLS + 8, touching down at 0.7-1.8 m/s, stick 0 to -0.2 | gear whole, the nose wheel well under its leg's 3.8 m/s | the nose wheel closes at about 1 m/s per degree of pitch at touch-down: 1.5-1.9 m/s from 1.5-2.4°, 3.0-3.7 from 3.0-3.4° (whole), 3.4-3.8 from 4.8° at 394 t (whole only up to stick -0.1), 3.9-5.5 from 4.2-5.7° at 448 t (nose gear torn off); brakes held until the nose wheel is down, 3.9 m/s from 5.7° at 448 t (still torn off) |
//! | `--fly-check a380` | 448 t; CONF 1 take-off, rotating at 133 kt to 10° | (generic check) | off after 1,672 m at 168 kt, 76 m up 20 s later |
//! | `--fly-check`, power off | 448 t, 1,500 m, slowing to the stall | (normal law: α-prot) | "stalls" at 168 KIAS, 11.2°: the law's α protection holding it, as the A350's (166 kt, 10.7°) |
//! | `--fly-check`, TOGA held level | 448 t, 1,500 m | the high-speed protection | 353 KIAS at most (VMO 340 + 13), intact |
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
//!   flow 37% high and the approach's higher still; Breguet ranges come out about 7-9%
//!   long against the AC's chart and Qantas's route (cruise only, at the
//!   optimum height, no step climbs, winds or ageing).
//! - No thrust ratings (TOGA / FLX / MCT / CL): full throttle is TOGA at any
//!   height, so the climb has a little more thrust than the real one's
//!   climb rating, and nothing derates the take-off.
//! - Fly-by-wire: the shared normal law (`LAW`), with the A350's α-prot,
//!   α-max and high-speed protection margins, not A380 figures; no α-floor
//!   and no autothrust. The strips model plain flaps: the Fowler flaps are
//!   an effective 57 degrees on 30% of the chord. Two known problems
//!   follow from the strips, and neither can be fixed with this aircraft's
//!   data alone (each needs a change to the shared aero in aero.rs; the two
//!   ignored tests named at the top hold the targets):
//!   - It rotates itself on the take-off roll. The strips put a flap's lift
//!     where a plain flap's acts (`aero::flap_cm`: 0.155 of the chord behind
//!     the quarter chord for this 30% flap, half the chord at most for any),
//!     which on the A380's deep inboard wing (16 m of chord where the
//!     flaps start, the MAC 12.3 m) is 32% MAC, 0.6 m ahead of the CG, where
//!     the A350, A320 and 747 rigs' flaps add theirs at 40-48% MAC, behind
//!     theirs. With the downwash the flaps' lift sends to the tail, CONF 2
//!     pitches it up by ΔCm +0.10 at a given angle of attack (the A350's
//!     CONF 2 +0.02). Rolling at the angle the gear holds it at, trimmed as
//!     `spawn_ground` trims every rigged aircraft (1 g clean at 1.25 times
//!     `approach`'s 150 kt, at 448 t: the stabiliser 0.435 of its nose-up
//!     travel), the strips' Cm is +0.23 out of ground effect and +0.26 in
//!     it (+0.12 of it its static stability, trimmed for 8° and rolling at
//!     0.3°, +0.10 the flaps), and the nose wheel goes light 25-40 kt before
//!     VR (table). A Fowler flap's lift acts well aft, about the middle of
//!     its extended chord (some 60% of the wing's chord) [est]: there the
//!     same lift would act 1.8 m behind the CG and CONF 2's ΔCm would be
//!     about +0.01, the A350's. (The A380 sets its take-off trim from the
//!     CG by itself [Airbus Safety First, "Incorrect pitch trim setting at
//!     take-off",
//!     https://safetyfirst.airbus.com/app/themes/mh_newsdesk/documents/archives/incorrect-pitch-trim-setting-at-takeoff.pdf ];
//!     the game has no such setting.) No flap chord or travel moves the
//!     strips' flap lift far enough aft (a 10% flap would put it 0.8 m
//!     further back for 1.7 times the travel),
//!     and the CG (AC: 37.8-41% MAC at MRW), the downwash share and the
//!     fuselage's moment would each have to leave what the references say
//!     to hide it. Needed in aero.rs: a rig field for where a slotted or
//!     Fowler flap's lift acts (as a fraction of the chord, past the
//!     quarter-chord-to-mid-chord range `flap_cm` allows), or a
//!     configuration-aware take-off trim in `spawn_ground` (in trim at about
//!     V2 + 10 kt in the take-off flap setting, as an Airbus's CG-based
//!     trim is). The strips' ground effect also raises the downwash at the
//!     tail with the wing's lift (+0.03 in Cm here), where the ground
//!     really reduces it. The A350 shows the same at a smaller scale: hands
//!     off at MTOW, its nose wheel is light by VR and it rotates itself
//!     some 10-20 kt past it.
//!   - Landing, the nose gear breaks if the brakes go on as the mains
//!     touch. It touches down on its body gear, 3.4 m behind the CG, and
//!     the ground spoilers dump the lift: the strips take the lift a
//!     spoiler spoils off at each strip's quarter chord (75% of it, at full
//!     travel), which on this deep inboard wing is 3.3 m ahead of the CG
//!     (ΔCm -0.16 in CONF FULL), so the dump pitches it nose down, and the
//!     weight it puts on the body gear pitches it down again; the brakes,
//!     at the CG's 5.6 m height, add to it. A real spoiler, hinged at the
//!     rear spar, spoils mostly the lift behind it, well aft of the quarter
//!     chord.
//!     Measured (table): the nose wheel meets the runway at about 1 m/s
//!     for each degree of pitch at touch-down, so a landing at the 448 t
//!     reference mass flared to 4-6° breaks the nose leg (3.9-5.5 m/s
//!     against its 3.8), with the brakes held until the nose wheel is down
//!     too (3.9 m/s); at MLW from 4.8° it is whole with the stick let go
//!     (3.4-3.7 m/s) and breaks with a push of -0.2. With the spoilers'
//!     aerodynamic effect taken out (a trial, not kept) the 448 t landing
//!     from 5.7° closes at 3.1 m/s instead of 5.1. The A350 does the same
//!     at the same pitch (5.1 m/s from 5.6°, 4.3 from 5.0°); its own landing
//!     test touches down at 3°. Needed in aero.rs: the spoiled lift taken
//!     off behind the quarter chord (as a negative flap of the chord behind
//!     the spoiler's hinge, `flap_cm`), which would move the A350's and the
//!     A320's too; the flight control system's hand-over on the ground
//!     (`fcs_hold`) also carries the flare's nose-down elevator onto the
//!     runway (the law holds -0.12 with the stick 0.2 back, the elevator
//!     then reads -0.3 with the stick at -0.1). The nose leg's 3.8 m/s
//!     (`fold_vn`, the 747's; just over CS 25.723(b)'s 12 ft/s reserve
//!     energy descent) is left alone: a derotation drives the nose wheel
//!     with some 87 t of effective mass, nearly three times its 32 t share
//!     in a level three-point landing, so a real leg takes less closing speed here,
//!     not more.
//! - The flap lever's CONF 1 is the slats (and droop noses) alone; CONF
//!   1+F's automatic retraction at 212 kt is not modelled; the slats run
//!   at the shared rate and add no drag of their own. VFE CONF 1 (263 kt)
//!   and VLE (250 kt / M0.55) show on the PFD's VMAX; VFE tears the flaps
//!   off past it as for every type, VLE and the 204 kt tyre limit are not
//!   enforced.
//! - Brakes: one pedal pressure, no autobrake (LO / 2 / 3 / HI / RTO), no
//!   brake-to-vacate; anti-skid as the shared ground model has it.
//! - Body wheel steering: the body gears turn whole against the nose wheel
//!   (`main_leg`), where only their aft axles steer on the real aircraft;
//!   the angle is an estimate.
use super::dims::*;
use crate::aircraft::{Engine, Fan, Handling, Hole, Hull, Law, Leg, Part, Sound, Spec, Tail, Tyre};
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
        // body wheel steering: the body gears' aft axles turn against the
        // nose wheel, taxiing slowly [pub AC p72: NWS and BWS; the angle (AMM
        // 32-54) is not public: about 15° against the nose wheel's 70°, est]
        steer: if wheels > 4.0 { -0.21 } else { 0.0 },
        brakes: true,
        mu: 0.8,
        roll_mu: 0.015,
        // the braked wheels' share of the leg's load at the tyres' friction limit
        brake_mu: 0.45 * braked / wheels,
        fold_vn: 5.0,
        fold_kick: DVec3::new(0.3, 0.0, kick),
        name,
        // 1400x530R23 at 1.5 MPa (218 psi) on WV008 [pub AC p302, the ACR
        // table's tyre pressure]; anti-skid on every braked wheel [pub AC p72]
        tyre: Tyre { wheels: wheels as u8, pressure: 1500.0, caster: 0.0, oleo: true, antiskid: true },
    }
}

/// Its normal law (`Law`, `Plane::airbus_law`): the Airbus family's, which
/// [AFC] describes for the A380 (load factor in pitch, roll rate in roll,
/// protections). The limits are [FC]'s: +2.5 / -1 g clean, +2 / 0 g with
/// slats or flaps out; pitch +30 / -15 degrees; bank 67 degrees at most (45
/// with a protection engaged), held to 33 with the stick let go; 15 deg/s at
/// full stick. α-prot and α-max at 1.12 and 1.04 times the 1 g stall speed
/// and the high-speed protection's margins (VMO + 6 kt / MMO + 0.01, the
/// stick's nose-down authority gone 16 kt past) are the A350's estimates
/// (`a350::LAW`), not A380 figures. No `auto_flap`: this lever has its own
/// notches for CONF 1 and 1+F (`CONF_NAMES`), and 1+F's retraction by itself
/// at 212 kt is not modelled.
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
    auto_flap: None,
};

/// The surface-element rig (aero.rs, docs/aero.md), flown through the
/// normal law (`LAW`) by the flight control system's dynamic inversion. The
/// geometry is `dims`': the wing from `wing_sect` (the `Spec`); the flaps
/// (`FLAPS`, 4.44-25.70 m out) and ailerons (`AILERONS`, 26.30-34.75 m, 23%
/// of the chord) and the eight spoilers (`SPOILERS`, 6.86-25.10 m, 50
/// degrees); the tailplane's quarter-chord line from its leading and
/// trailing edges (`STAB_LE`, `STAB_TE`: 9.78 m chord on the centreline,
/// 3.72 m at the 15.19 m tip, 205 m² against the published 205.6 m²) and its
/// dihedral, the elevators 2.10-14.95 m out at 28% of the chord; the fin's
/// (`FIN_LE`, `FIN_TE`, `FIN_H`: 14.08 m and 4.40 m chords, 135 m² to the
/// root line inside the tail cone against the published 122.3 m²), the
/// rudders 0.60-14.10 m up at 32%. Estimates, fitted to the polar the
/// `Spec` gives (see "Aerodynamics", which the tests hold the rig to): the
/// sections, the flaps' effective chord and travel (the strips model a plain
/// flap; the A380's are single-slotted Fowler flaps, whose lift the extra
/// travel and the flap lift increment stand in for), the slats' and droop
/// noses' extra lift, the surfaces' travel (elevators 30 up / 20 down,
/// rudder and ailerons 30, the stabiliser 2 nose down to 14 nose up, as
/// the A350's), the fuselage's share.
pub static RIG: crate::aero::Rig = crate::aero::Rig {
    // a supercritical section: aft-loaded (nose-down cm0)
    wing_foil: crate::aero::Foil2d { cl_a: 6.0, a0: 0.0, cl_max: 1.25, cd0: 0.0055, cm0: -0.08 },
    wing_strips: 14,
    oswald: 0.92,
    flap: crate::aero::Ctrl { span: [FLAPS[0][0] as f64, FLAPS[2][1] as f64], chord: 0.30, travel: [0.0, 1.0] },
    flap_dcl_max: 1.05,
    aileron_chord: 1.0 - XF_AIL as f64,
    aileron_travel: [0.5236, 0.5236],
    spoiler: crate::aero::Ctrl { span: [SPOILERS[0][0] as f64, SPOILERS[7][1] as f64], chord: 0.12, travel: [0.0, 0.8727] },
    roll_spoiler: 0.6,
    slat_dcl_max: 0.32,
    htail: crate::aero::Planform {
        root: DVec3::new(0.0, by(STAB_ROOT_H) as f64, bz(STAB_LE[0] + 0.25 * (STAB_TE[0] - STAB_LE[0])) as f64),
        tip: DVec3::new(STAB_SPAN as f64, by(STAB_ROOT_H + STAB_DIHEDRAL * STAB_SPAN) as f64, bz(STAB_LE[1] + 0.25 * (STAB_TE[1] - STAB_LE[1])) as f64),
        chord: [(STAB_TE[0] - STAB_LE[0]) as f64, (STAB_TE[1] - STAB_LE[1]) as f64],
        incidence: [0.0698, 0.0698],
    },
    elevator: crate::aero::Ctrl { span: [ELEVATORS[0][0] as f64, ELEVATORS[1][1] as f64], chord: 1.0 - ELEV_HINGE as f64, travel: [0.5236, 0.3491] },
    trim: [0.0611, 0.2443],
    trim_stab: true,
    fin: crate::aero::Planform {
        root: DVec3::new(0.0, by(FIN_ROOT_H) as f64, bz(FIN_LE[0] + 0.25 * (FIN_TE[0] - FIN_LE[0])) as f64),
        tip: DVec3::new(0.0, by(FIN_ROOT_H + FIN_H) as f64, bz(FIN_LE[1] + 0.25 * (FIN_TE[1] - FIN_LE[1])) as f64),
        chord: [(FIN_TE[0] - FIN_LE[0]) as f64, (FIN_TE[1] - FIN_LE[1]) as f64],
        incidence: [0.0, 0.0],
    },
    rudder: crate::aero::Ctrl { span: [RUDDERS[0][0] as f64, RUDDERS[1][1] as f64], chord: 1.0 - RUDDER_HINGE as f64, travel: [0.5236, 0.5236] },
    fuse: crate::aero::Fuse { cm_a: 0.6, cn_b: -0.10, cl_b: 0.0, cy_b: -0.3, cl_a: 0.0 },
    downwash: 0.8,
    // The normal law (`LAW`) commands the load and the roll rate (taking
    // over from the stick after lift-off); the pedals command sideslip with
    // the yaw damped (turn coordination); the flare is flown on angle of
    // attack, from what it was at 50 ft (`flare_alpha` at full stick, an
    // estimate), as the A350's. `alpha_max` is only the floor's reference:
    // `LAW` sets the ceiling.
    fcs: crate::aero::Fcs { g_law: true, alpha_max: 0.22, roll_rate: 0.2618, beta_cmd: 0.1396, flare_alpha: 0.12, ..crate::aero::Fcs::NONE },
    ..crate::aero::Rig::BASE
};

pub static SPEC: Spec = Spec {
    id: 15,
    rig: Some(&RIG),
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
            mu: 0.8,
            roll_mu: 0.015,
            brake_mu: 0.0,
            fold_vn: 3.8,
            fold_kick: DVec3::new(-0.4, 0.0, 0.0),
            name: "NOSE GEAR",
            // twin 1270x455R22; the pressure is not in the AC [est: about the
            // A350's nose tyres', 1.2 MPa]
            tyre: Tyre { wheels: 2, pressure: 1200.0, caster: 0.0, oleo: true, antiskid: false },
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
    fuel_arm: 0.6,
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
    // (hydraulic gear and flaps, not electric)
    electric_actuators: false,
    vne: VMO_KT * KT,
    mmo: MMO,
    // [est] flutter sets in 50 kt past VMO, as on the 747.
    flutter_v: (VMO_KT + 50.0) * KT,
    inlet_mach: 0.0,
    dry_mach: 0.0,
    // Limit load 2.5 g clean [sec FC], ultimate 1.5 times it (3.75 g). The
    // shared damage model fatigues the spar from 0.2 g past `g_limit`: 2.85 g
    // here [est, between the limit and the ultimate load], a margin over
    // normal law's peaks, which reach 2.8 g only in the harshest case
    // `an_a380_cannot_overstress_in_normal_law` tries (full forward then
    // full back stick at VMO, light).
    g_limit: 2.65,
    g_break: 3.8,
    // Normal law: the sidestick asks for no more than 2.5 g clean (the rest
    // of its limits: `LAW`).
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
        // (the older whole-aircraft model's gains: with `RIG` they no longer fly it)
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
    rotor: None,
    floats: false,
    sound: Sound::Jet,
};
