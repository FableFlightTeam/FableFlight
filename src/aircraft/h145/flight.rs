//! The H145's rotors, engines, limits and flight controls for the
//! rotorcraft model (`plane/heli/`), as `Rotorcraft` data.
//!
//! Sources (see `mod.rs` for the full list):
//! - [T] EASA Type Certificate Data Sheet EASA.R.010 (MBB-BK117), issue 22,
//!   section 11 "MBB-BK117 D-3" (https://www.easa.europa.eu/en/downloads/7941/en):
//!   the engine limits table, NR limits, VNE, masses, CG envelope, the rotors.
//! - [A] Airbus, H145 technical information
//!   (https://www.airbus.com/en/products-services/helicopters/civil-helicopters/h145/h145-technical-information):
//!   rotor diameter, HOGE and HIGE, cruise, range, endurance, take-off power.
//! - [V] Vertical Magazine, "What it's like to fly the new five-bladed H145"
//!   (https://verticalmag.com/features/what-its-like-to-fly-the-new-five-bladed-h145/):
//!   the D-3's hinge offset (7 %, down from the four-bladed rotor's 12 %).
//! - [E] the EC145 T2 brochure as quoted in search results (not read in
//!   full): Arriel 2E OEI 30 s 800 kW, OEI 2 min 775 kW.
//! - [R] Airbus Helicopters, Safety Information Notice 3061-S-00 rev. 1,
//!   "Ground Rescue Booklet H145/H145M" (2021), its dimensioned three-view
//!   of the D-3: where the hub, the Fenestron and the tail surfaces are
//!   (https://www.airbus.com/sites/g/files/jlcbta136/files/2021-10/3061-S-00-rev1%20%282%29.pdf).
//!
//! - [CFR] 14 CFR 27.725 and 27.727 (the same in EASA CS-27): the skids'
//!   limit drop of 13 in (2.55 m/s at contact) and the reserve energy drop
//!   of 1.5 times that (19.5 in, 3.12 m/s)
//!   (https://www.law.cornell.edu/cfr/text/14/27.725,
//!   https://www.law.cornell.edu/cfr/text/14/27.727).
//!
//! Everything else is an estimate, marked "est." below, chosen for
//! consistency with the published performance (the fly-check compares them).

use crate::aircraft::rotorcraft::*;
use super::exterior as ext;
use super::{CG_D, CG_H};
use glam::DVec3;

const DEG: f64 = std::f64::consts::PI / 180.0;
const KT: f64 = 1.0 / 1.943_844;
const FT: f64 = 0.3048;

/// The NACA-like section of a modern rotor blade (est.: the H145's
/// blade sections are Airbus's own and not published; a lift slope of 5.9
/// per rad with the Mach correction in `rotor::section`, cd0 0.0095,
/// stall 15° at low Mach falling to 8° by Mach 0.75, drag divergence 0.80;
/// the drag set with the hover power: a figure of merit about 0.7).
const MAIN_AIRFOIL: Airfoil = Airfoil { lift_slope: 5.9, cd0: 0.0095, cd2: 0.5, stall: [15.0 * DEG, 8.0 * DEG], mdd: 0.80 };
/// The Fenestron's blades (est.).
const FAN_AIRFOIL: Airfoil = Airfoil { lift_slope: 5.7, cd0: 0.010, cd2: 0.5, stall: [16.0 * DEG, 10.0 * DEG], mdd: 0.80 };

/// VNE all engines operating by pressure altitude: 150 KIAS at low level
/// ([T]); the flight manual reduces it with altitude, weight and temperature
/// (its chart is not public): the reduction here is an estimate.
const VNE: [(f64, f64); 6] = [(0.0, 150.0 * KT), (2_000.0 * FT, 150.0 * KT), (6_000.0 * FT, 138.0 * KT), (10_000.0 * FT, 126.0 * KT), (14_000.0 * FT, 112.0 * KT), (20_000.0 * FT, 94.0 * KT)];

/// Torque in percent of one engine's 100 % (`Transmission::tq_100`), N1
/// (Ng) in percent and TOT in °C, from [T]'s limits table (the TOT without
/// the TU225 modification).
const fn rating(tq: f64, ng: f64, tot: f64, time: f64) -> Rating {
    Rating { tq, ng, tot, time }
}

pub static ROTOR: Rotorcraft = Rotorcraft {
    main: MainRotor {
        // 10.80 m across ([T], [A]), five bearingless blades ([T]).
        radius: 5.40,
        blades: 5,
        // est.: about 0.30 m (solidity 0.088), from photographs against the
        // known diameter; the BK117's four blades were 0.32 m.
        chord: 0.30,
        twist: -10.0 * DEG,
        root: 0.22,
        // 383 rpm at 100 % NR: the BK117/EC145 family's figure (not
        // confirmed for the D-3, est.); a 217 m/s tip speed.
        rpm: 383.0,
        // est.: a 33 kg composite blade (Lock number about 5.8).
        blade_mass: 33.0,
        // est.: the blades (5 x 321 kg m²), the hub and the drive train as the rotor feels it.
        inertia: 1_800.0,
        head: Head::Bearingless,
        // 7 % equivalent hinge offset ([V]).
        hinge_offset: 0.07,
        // counter-clockwise seen from above, as all of Airbus Helicopters' types
        direction: 1.0,
        // est.: the mast tilted forward 5° (no published figure found). [R]'s
        // side view, the blade roots 3.40 m over the ground and a blade straight
        // ahead at "approx. 3.10 m", allows 3 to 5° with the blades' unknown
        // droop at rest; 3° was tried and left the trim short of forward
        // cyclic past 130 kt, so the flight model keeps 5°.
        shaft_tilt: 5.0 * DEG,
        // the hub: the blades' root plane 3.40 m over the ground on the low
        // standard skids, the mast 3.55 m aft of the nose ([R]'s side view;
        // the reference CG is 3.50 m aft of the nose and 1.55 m up).
        hub: DVec3::new(0.0, 1.85, 0.05),
        airfoil: MAIN_AIRFOIL,
        // est.: collective 2.2° .. 20.2° at 0.75 R (the bottom set so that full
        // down autorotates at about 108 % NR at 3,800 kg and about 80 %, the
        // light-weight minimum, at 2,200 kg: NR grows as the root of the weight); cyclic ±14° fore and aft, ±7° sideways.
        collective: [2.2 * DEG, 20.2 * DEG],
        cyclic: [14.0 * DEG, 7.0 * DEG],
        // est.
        sag: 0.06,
    },
    anti: AntiTorque {
        // the Fenestron: 1.15 m across with ten composite blades ([T]),
        // unevenly spaced on the real fan (to spread its noise; even here).
        kind: AntiTorqueKind::Fenestron,
        // its centre 10.52 m aft of the nose and 2.05 m over the ground ([R]'s side view)
        at: DVec3::new(0.0, 0.50, 7.02),
        radius: 0.575,
        blades: 10,
        chord: 0.075,
        root: 0.40,
        // est.: how far the blades stand off their even places (rad).
        uneven: 0.11,
        // est.: about 3,200 rpm (a 190 m/s tip speed).
        gearing: 8.3,
        // est.: pitch at full left and full right pedal.
        pitch: [35.0 * DEG, -15.0 * DEG],
        airfoil: FAN_AIRFOIL,
    },
    airframe: Airframe {
        // est.: the drag areas (CD x area, m²) ahead (with the skids), from
        // the side and from above; the frontal one set so that the
        // maximum continuous power gives about the published fast cruise.
        drag: [2.2, 9.0, 6.0],
        volume: 7.0,
        // est.: the stabiliser (about 1.7 m², its incidence giving
        // downforce in the cruise), its endplates and the fin above the
        // Fenestron, cambered to unload the fan in the cruise.
        // Where they are from [R]'s side and plan views: the stabiliser 8.70
        // to 9.24 m aft of the nose and 2.0 m up, 2.71 m across;
        // the fin over the Fenestron, its area's middle about 10.75 m aft and 3.1 m up.
        stab: Surface { at: DVec3::new(0.0, 0.45, 5.40), area: 1.7, lift_slope: 3.5, cl0: -0.12, stall: 0.30 },
        // (The D-3 has no endplates in photographs, and none are drawn: this surface
        // is kept as the tail's extra yaw stiffness, which the handling was tuned with.)
        endplates: Surface { at: DVec3::new(0.0, 0.55, 5.45), area: 0.7, lift_slope: 2.0, cl0: 0.0, stall: 0.35 },
        fin: Surface { at: DVec3::new(0.0, 1.55, 7.25), area: 1.3, lift_slope: 3.0, cl0: 0.30, stall: 0.35 },
    },
    power: Powerplant {
        // two Safran Arriel 2E under dual-channel FADEC ([T]).
        kind: EngineKind::Turboshaft,
        count: 2,
        // est.: power against Ng fitted to [A]'s 667 kW take-off (here 664
        // at the take-off N1 100.6 %), [E]'s 800 kW OEI 30 s (N1 105.7 %)
        // and 775 kW OEI 2 min (here 762 at 104.3 %); 611 kW at the
        // continuous 98.5 %.
        p_100: 650_000.0,
        ng_0: 0.62,
        ng_exp: 1.5,
        // est.: the lapse with density, set so that the take-off N1 limit
        // gives [A]'s HOGE of 2,729 m (8,955 ft) at 3,800 kg, ISA.
        lapse: 1.7,
        hot: 0.006,
        // est.: ground idle 68 % Ng, TOT 480 °C there and 12 °C per % Ng above.
        ng_idle: 0.68,
        tau_up: 0.8,
        tau_down: 0.6,
        tot_idle: 480.0,
        tot_slope: 12.0,
        // [T]'s limits table, torque per engine in percent of 100 %:
        // AEO MCP 2 x 74 %, AEO TOP (30 min) 2 x 95 %, OEI MCP 100 %, OEI 2 min 143 %, OEI 30 s 150 %.
        aeo_mcp: rating(74.0, 98.5, 901.0, f64::INFINITY),
        aeo_top: rating(95.0, 100.6, 918.0, 1_800.0),
        oei_mcp: rating(100.0, 101.7, 945.0, f64::INFINITY),
        oei_2min: rating(143.0, 104.3, 987.0, 120.0),
        oei_30s: rating(150.0, 105.7, 1_006.0, 30.0),
        fadec: true,
        trigger: false,
        // est.: the governor's gains.
        gov: [4.0, 2.0, 0.6],
        // est.: cranking at 2 % Ng a second, light-off at 15 %, the starter
        // out at 50 %, a 750 °C peak at light-off: about 30 s to idle.
        start: [0.02, 0.15, 0.50, 750.0],
        // est.: fitted to [A]'s range (650 km at the 130 kt cruise: about 270
        // kg/h both engines) and endurance (3 h 35 min: about 200 kg/h)
        // with the 723 kg of fuel: 35 kg/h each at no load and 0.264 kg/kWh.
        fuel: [35.0 / 3600.0, 0.264 / 3.6e6],
        // est.: the Arriel family's gas generator turns about 52,000 rpm at
        // 100 % (the Arriel 1's published 52,110 rpm; the 2E's not found)
        ng_rpm: 52_000.0,
    },
    xmsn: Transmission {
        // 100 % torque: [E]'s 800 kW OEI 30 s is [T]'s 150 % (est. from the two).
        tq_100: 533_000.0,
        // est.: 3 % of the power and 15 kW (accessories, the Fenestron's drive).
        loss: [0.03, 15_000.0],
    },
    limits: Limits {
        vne: &VNE,
        // [T]: OEI 110 KIAS, power off 90 KIAS.
        vne_oei: 110.0 * KT,
        vne_off: 90.0 * KT,
        // [T]: NR power on 94 .. 107.5 %; power off 80 % (to 2,250 kg) or 85 % (above) .. 109 %.
        nr_on: [0.94, 1.075],
        nr_off: [0.80, 0.85, 1.09],
        nr_off_mass: 2_250.0,
        // est.: where the hub and blades are overstressed.
        nr_burst: 1.20,
        // est.: the mast moment limit (the flight manual's MMI is not public).
        mast: 14_000.0,
        blade_moment: 6_000.0,
        flap: None,
    },
    afcs: Afcs {
        // the 4-axis dual duplex autopilot ([T]), in part (see afcs.rs); est. gains.
        axes: 4,
        authority: 0.15,
        wash: 1.5,
        rate: [0.25, 0.15, 0.6],
        attitude: [0.6, 0.5, 0.8],
        beep: 0.12,
        bar: None,
        // the slope from the hover trims, where the fan's pedal goes 1.3 left for the lever's whole travel
        collective_yaw: 1.3,
    },
    // est.: the rotor brake's torque.
    rotor_brake: Some(3_500.0),
    skids: Some(Skids {
        mu: [0.30, 0.60],
        // (exterior.rs: the toe turns up from 1.62 m aft of the nose, the
        // cross tubes leave the cabin 0.55 m out and stand at 2.08 and
        // 3.97 m)
        toe: [(ext::SKID_D[0] - CG_D) as f64, ext::TOE_R as f64, ext::TOE_SWEEP as f64],
        root: [ext::ROOT_X as f64, (ext::ROOT_H - CG_H) as f64],
        cross_z: [(ext::CROSS_D[0] - CG_D) as f64, (ext::CROSS_D[1] - CG_D) as f64],
        // est.: down at 6 m/s (well past the collapse, sink[2]; as hard as
        // the cabin's floor takes, hull_sink) the cross tubes break at the
        // saddles; sideways, a skid that digs in at 6 m/s with weight on it
        // is wrenched off its tubes.
        tear: [6.0, 6.0],
    }),
    structure: Structure {
        // composite blades and a composite Fenestron ([T]: glass and carbon fibre).
        composite: true,
        // [CFR]: the limit drop 2.55 m/s, the reserve energy drop 3.12 m/s;
        // est.: the cross tubes collapse past 3.8 m/s.
        sink: [2.55, 3.12, 3.8],
        // est.: the cabin's energy-absorbing floor and seats take a belly
        // landing up to about 6 m/s before it is a crash.
        hull_sink: 6.0,
        // est.: the mounts take 2.5 times the maximum weight as a 1/rev
        // force (a whole blade lost is about 4 times); the transmission
        // seizes past three times its take-off torque.
        mount: 93_000.0,
        seize: 40_000.0,
        // [R]'s side and plan views: the cowlings' top, then the boom's, going aft.
        boom: &[(0.85, 1.40, 0.57), (1.50, 1.26, 0.52), (2.00, 1.14, 0.44), (2.40, 1.02, 0.32), (2.70, 0.88, 0.22), (4.00, 0.81, 0.18), (5.50, 0.72, 0.17)],
        boom_from: 2.70,
        // est.: the boom, the Fenestron and the stabiliser's mass about 5.5 m aft.
        tail_cg: DVec3::new(0.0, 0.55, 5.50),
        // the intakes over the gearbox, the exhausts aft of them on each flank (exterior.rs)
        intakes: &[DVec3::new(-0.60, 1.10, -0.45), DVec3::new(0.60, 1.10, -0.45)],
        exhausts: &[DVec3::new(-0.66, 1.02, 1.90), DVec3::new(0.66, 1.02, 1.90)],
    },
};
