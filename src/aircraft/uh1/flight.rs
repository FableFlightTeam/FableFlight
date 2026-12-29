//! The UH-1H's rotors, engine, limits and flight controls for the
//! rotorcraft model (`plane/heli/`), as `Rotorcraft` data.
//!
//! Sources (see `mod.rs` for the full list):
//! - [TM] TM 55-1520-210-10, Operator's Manual, UH-1H/V
//!   (https://milviz.com/Online_products/Manuals/UH-1H_Flight_Manual.pdf):
//!   the limits (chapter 5), the hover and cruise charts (chapter 7), the
//!   dimensions (figure 2-2), the weights (chapter 6).
//! - [HJ] Heffley, Jewell, Lehman, Van Winkle, "A Compilation and Analysis of
//!   Helicopter Handling Qualities Data", NASA CR-3144 (1979), section V, the
//!   UH-1H (https://ntrs.nasa.gov/api/citations/19800002851/downloads/19800002851.pdf):
//!   the rotors' geometry, the flapping inertia, where the surfaces are, the
//!   stabiliser bar, the trims and the stability derivatives.
//! - [TC] Talbot and Corliss, "A Mathematical Force and Moment Model of a
//!   UH-1H Helicopter for Flight Dynamics Simulations", NASA TM-73254 (1977)
//!   (https://ntrs.nasa.gov/api/citations/19770024231/downloads/19770024231.pdf):
//!   the control ranges, the flat plate area, the surfaces.
//!
//! The performance this is held to (`--fly-check uh1`), read off [TM]'s
//! charts (figures 7-2, 7-3; about +-1 psi and +-200 ft): hovering out of
//! ground effect at 9,500 lb at sea level, 15 °C takes 45.5 psi of the 50 psi
//! torque limit, 35.7 psi with the skids 2 ft up; the hover ceilings there
//! (ISA) are about 4,100 ft out of and 10,700 ft in ground effect (2 ft).
//!
//! Everything else is an estimate, marked "est." below.

use super::exterior as ext;
use super::{CG_D, CG_H};
use crate::aircraft::rotorcraft::*;
use glam::DVec3;

const DEG: f64 = std::f64::consts::PI / 180.0;
const KT: f64 = 1.0 / 1.943_844;
const FT: f64 = 0.3048;
/// Pounds an hour to kg/s.
const LBH: f64 = 0.453_592 / 3600.0;

/// NACA 0012 ([HJ]), in a worn metal blade's finish: the lift slope and the
/// stall from the section's usual data (est.); the drag set with the hover's torque.
const NACA_0012: Airfoil = Airfoil { lift_slope: 5.9, cd0: 0.0098, cd2: 0.5, stall: [14.0 * DEG, 8.0 * DEG], mdd: 0.80 };
/// The tail rotor's blades (the same family of sections, est.).
const TAIL_AIRFOIL: Airfoil = Airfoil { lift_slope: 5.7, cd0: 0.011, cd2: 0.5, stall: [14.0 * DEG, 9.0 * DEG], mdd: 0.80 };

/// The airspeed limits with the roof-mounted pitot ([TM] figure 5-2: 124
/// kt at 7,500 lb, 119 at 8,500 and 114 at 9,500 up to 2,000 ft density
/// altitude; 98 kt at 10,000 ft light, 89 at 9,500 lb): the line for about
/// 8,500 lb, as the model has no weight in it.
const VNE: [(f64, f64); 5] = [(0.0, 119.0 * KT), (2_000.0 * FT, 119.0 * KT), (10_000.0 * FT, 94.0 * KT), (12_000.0 * FT, 88.0 * KT), (16_000.0 * FT, 74.0 * KT)];

const fn rating(tq: f64, ng: f64, tot: f64, time: f64) -> Rating {
    Rating { tq, ng, tot, time }
}

pub static ROTOR: Rotorcraft = Rotorcraft {
    main: MainRotor {
        // 48 ft 3.2 in over the tips ([TM] figure 2-2; [HJ] has the nominal 48 ft).
        radius: 7.356,
        blades: 2,
        // 1 ft 9 in ([TM], [HJ]).
        chord: 0.533,
        twist: -10.9 * DEG,
        root: 0.15,
        // 324 rpm at 6,600 engine rpm ([TM]): a 250 m/s tip speed.
        rpm: 324.0,
        // [HJ]'s flapping inertia of 1,641.2 kg m² a blade as m R²/3.
        blade_mass: 91.0,
        // the two blades and est. 700 kg m² of hub, stabiliser bar and drive train.
        inertia: 3_980.0,
        head: Head::Teetering,
        hinge_offset: 0.0,
        // counter-clockwise seen from above, as all of Bell's
        direction: 1.0,
        // 5° forward ([HJ])
        shaft_tilt: 5.0 * DEG,
        // [HJ]: FS 133.5, WL 136.5, against the reference CG's FS 138, WL 55.
        hub: DVec3::new(0.0, 2.07, -0.114),
        // est.: how far a blade at rest hangs at its tip: [TM] figure 2-2 has the
        // tips from 7 ft 9 in (tied down) to 13 ft up.
        sag: 0.35,
        airfoil: NACA_0012,
        // est.: set so that the lever's bottom autorotates in the power-off
        // range (294 to 339 rpm) and its top is past the torque limit.
        collective: [1.6 * DEG, 18.0 * DEG],
        // ±12° fore and aft; 9° one way and 11° the other across ([TC]), evened out
        cyclic: [12.0 * DEG, 10.0 * DEG],
    },
    anti: AntiTorque {
        kind: AntiTorqueKind::TailRotor,
        // [HJ] FS 479.4, BL -15.16 (on the left of the fin); the height from
        // [TM]'s figure 2-2 (4.48 m to the tips), [HJ]'s WL 137.6 being 0.5 m more.
        at: DVec3::new(-0.385, 1.60, 8.62),
        radius: 1.295,
        blades: 2,
        chord: 0.213,
        root: 0.18,
        uneven: 0.0,
        gearing: 5.123,
        // [TC]: 18° to the left .. -10° to the right
        pitch: [18.0 * DEG, -10.0 * DEG],
        airfoil: TAIL_AIRFOIL,
    },
    airframe: Airframe {
        // the flat plate area ahead, 19.2 ft² ([TC]); est.: from the side and from above
        // (the last with the hover's download).
        drag: [1.78, 14.0, 7.5],
        volume: 9.0,
        // The synchronised elevator ([HJ]: two halves of 1.016 m² at FS 363,
        // aspect ratio 2 each). Its incidence is geared to the cyclic on the
        // real one; here it stands at what the cruise trims near (est.).
        stab: Surface { at: DVec3::new(0.0, 0.10, 5.72), area: 2.03, lift_slope: 3.3, cl0: -0.10, stall: 0.28 },
        // (no endplates: the boom's side area behind the CG, est.)
        endplates: Surface { at: DVec3::new(0.0, 0.05, 5.0), area: 0.8, lift_slope: 1.5, cl0: 0.0, stall: 0.35 },
        // [HJ]: 1.036 m², FS 450.3, WL 104.7; cambered to unload the tail rotor (est.).
        fin: Surface { at: DVec3::new(0.0, 1.26, 7.93), area: 1.036, lift_slope: 2.6, cl0: 0.25, stall: 0.35 },
    },
    power: Powerplant {
        // one Lycoming T53-L-13B, 1,400 shp at sea level uninstalled.
        kind: EngineKind::Turboshaft,
        count: 1,
        // est.: installed (inlet, particle separator and bleed losses), about
        // 1,090 shp at the top of the N1 range: what [TM]'s hover ceilings need.
        p_100: 766_000.0,
        ng_0: 0.65,
        ng_exp: 1.5,
        lapse: 1.0,
        // est.: set with the hover ceilings in and out of ground effect.
        hot: 0.008,
        // [TM]: flight idle 68 to 72 %
        ng_idle: 0.70,
        // est.: an older, slower gas generator than a FADEC engine's
        tau_up: 1.3,
        tau_down: 0.9,
        // est.: EGT 430 °C at idle, 620 at the top of the range (the limits:
        // 610 continuous, 625 for 30 minutes, [TM] figure 5-1)
        tot_idle: 430.0,
        tot_slope: 6.0,
        // 100 % torque is 50 psi: the transmission's 1,100 shp, for both
        // ratings; N1 101.5 % at most ([TM] figure 5-1). One engine: the OEI ratings are the same.
        aeo_mcp: rating(100.0, 99.5, 610.0, f64::INFINITY),
        aeo_top: rating(100.0, 101.5, 625.0, 1_800.0),
        oei_mcp: rating(100.0, 101.5, 625.0, f64::INFINITY),
        oei_2min: rating(100.0, 101.5, 625.0, 120.0),
        oei_30s: rating(100.0, 101.5, 625.0, 30.0),
        // not a FADEC: the hydromechanical fuel control's N2 governor (GOV AUTO),
        // which the model flies the same way; the emergency mode is not modelled.
        fadec: true,
        // the starter's trigger on the collective, held to 40 % N1 ([TM] chapter 8)
        trigger: true,
        // est.: softer than a FADEC: it droops a little as the lever comes up
        gov: [3.0, 1.2, 0.5],
        // est.: cranking at 2.2 % a second, light-off at 10 %, the starter out
        // at 40 % ([TM]: released there), a 680 °C peak (760 the starting limit).
        start: [0.022, 0.10, 0.40, 680.0],
        // est.: 254 lb/h at flat pitch, 554 lb/h at 41 psi ([TM] chapter 7's examples)
        fuel: [200.0 * LBH, 0.40 * LBH / 745.7],
        // 25,150 rpm at 100 % N1
        ng_rpm: 25_150.0,
    },
    xmsn: Transmission {
        // 1,100 shp at 6,600 rpm: 50 psi on the torquemeter
        tq_100: 820_300.0,
        // est.: 2.5 % and 12 kW (the generator, the hydraulics, the fans).
        loss: [0.025, 12_000.0],
    },
    limits: Limits {
        vne: &VNE,
        // power off ([TM]: no separate limit above 1,000 lb of torque; est.: the same line less 20 kt)
        vne_oei: 99.0 * KT,
        vne_off: 99.0 * KT,
        // 294 to 324 rpm, 339 at most ([TM] figure 5-1); the low rpm warning comes at 300 to 310.
        nr_on: [0.94, 1.047],
        nr_off: [0.907, 0.907, 1.047],
        nr_off_mass: 3_000.0,
        // est.
        nr_burst: 1.20,
        // (a teetering rotor bends no mast: what is limited is its flapping, `Limits::flap`)
        mast: 14_000.0,
        blade_moment: 16_000.0,
        flap: Some(11.0 * DEG),
    },
    afcs: Afcs {
        // No autopilot: the stabiliser bar (`bar`), and the "steady hand" that
        // stands in for a pilot's small corrections (see afcs.rs).
        // (Four axes, so that the game's autopilot can fly it, as it does every type.)
        axes: 4,
        // (a hand, not a series actuator: it may move the stick this far)
        authority: 0.30,
        wash: 0.5,
        // est.: from the rotor's control power (a teetering hub turns the
        // fuselage only by tilting its thrust: some 1.3 rad/s² a stick in pitch
        // with 0.4/s of damping, 4.2 and 1.6 in roll), for a well damped hold.
        rate: [1.20, 0.30, 0.30],
        attitude: [1.10, 0.60, 0.5],
        beep: 0.12,
        // [HJ]: the bar feeds the rates back over a three second lag
        // (est.: as stick per rad/s: 16 % of a radian of cyclic per radian per second)
        bar: Some([0.55, 0.55, 3.0]),
        collective_yaw: 1.1,
    },
    // (the UH-1H has no rotor brake)
    rotor_brake: None,
    skids: Some(Skids {
        mu: [0.30, 0.60],
        toe: [(ext::SKID_D[0] - CG_D) as f64, ext::TOE_R as f64, ext::TOE_SWEEP as f64],
        root: [ext::ROOT_X as f64, (ext::ROOT_H - CG_H) as f64],
        cross_z: [(ext::CROSS_D[0] - CG_D) as f64, (ext::CROSS_D[1] - CG_D) as f64],
        // est., as the H145's
        tear: [6.0, 6.0],
    }),
    structure: Structure {
        // bonded aluminium blades ([TM]): they bend, then snap.
        composite: false,
        // est.: as the civil skids' drop tests (CFR 27.725, 27.727) have it.
        sink: [2.55, 3.12, 3.8],
        // est.: a plain honeycomb floor, no energy absorption.
        hull_sink: 5.5,
        // est.: 2.5 times the maximum weight, the transmission three times its torque.
        mount: 105_000.0,
        seize: 72_000.0,
        // the cowlings' top, then the boom's, then the fin, going aft ([TM] figure 2-2).
        boom: &[(0.10, 1.08, 0.45), (1.80, 1.06, 0.45), (2.25, 0.98, 0.42), (2.60, 0.30, 0.38), (7.10, 0.47, 0.14)],
        boom_from: 2.60,
        // est.: the boom, the fin, the elevator and the gearboxes.
        tail_cg: DVec3::new(0.0, 0.35, 5.6),
        intakes: &[DVec3::new(0.0, 0.90, 0.46)],
        exhausts: &[DVec3::new(0.0, 0.76, 2.45)],
    },
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plane::heli::{engine, trim, Switch};
    use crate::plane::{atmosphere, density, sound_speed, Controls, Plane, RHO0};

    const LB: f64 = 0.453_592;
    fn case(mass: f64, speed: f64, h: f64, hub_agl: Option<f64>) -> trim::Case {
        trim::Case { mass, cg: DVec3::ZERO, speed, climb: 0.0, rho: density(h), sound: sound_speed(h), hub_agl, nr: 1.0 }
    }
    fn psi(w: f64) -> f64 {
        50.0 * w / ROTOR.xmsn.tq_100
    }

    /// The hover and the cruise against [TM]'s charts (chapter 7).
    #[test]
    fn performance_matches_the_manual() {
        let mtow = 9_500.0 * LB;
        let skid = CG_H as f64;
        let oge = psi(trim::solve(&ROTOR, &case(mtow, 0.0, 0.0, None)).unwrap().power);
        let ige = psi(trim::solve(&ROTOR, &case(mtow, 0.0, 0.0, Some(ROTOR.main.hub.y + skid + 2.0 * FT))).unwrap().power);
        // figure 7-3's example: 8,500 lb, 8,000 ft, -30 °C, 105 KTAS
        let rho = 75_262.0 / (287.05 * 243.15);
        let cruise = trim::Case { rho, sound: (1.4f64 * 287.05 * 243.15).sqrt(), ..case(8_500.0 * LB, 105.0 * KT, 0.0, None) };
        let cr = trim::solve(&ROTOR, &cruise).unwrap().power;
        let flow = (ROTOR.power.fuel[0] + ROTOR.power.fuel[1] * cr) / LBH;
        let spare = |h: f64, agl: Option<f64>| {
            let amb = engine::Ambient { sigma: density(h) / RHO0, oat: atmosphere(h).0 - 273.15, isa_dev: 0.0 };
            engine::available(&ROTOR.power, &ROTOR.xmsn, &ROTOR.power.aeo_top, &amb) - trim::solve(&ROTOR, &case(mtow, 0.0, h, agl)).map_or(1e9, |t| t.power)
        };
        let ceiling = |agl: Option<f64>| (0..400).map(|k| k as f64 * 15.0).take_while(|&h| spare(h, agl) > 0.0).last().unwrap_or(0.0) / FT;
        let (co, ci) = (ceiling(None), ceiling(Some(ROTOR.main.hub.y + skid + 2.0 * FT)));
        println!("UH-1H: hover OGE {oge:.1} psi (TM 45.5), skids 2 ft up {ige:.1} (35.7); ceilings {co:.0} ft (about 4,100), {ci:.0} ft (about 10,700); cruise at 105 kt {:.1} psi (41.2), {flow:.0} lb/h (554)", psi(cr));
        assert!((oge - 45.5).abs() < 2.0 && (ige - 35.7).abs() < 2.5);
        assert!((co - 4_100.0).abs() < 500.0 && (ci - 10_700.0).abs() < 1_000.0);
        assert!((flow - 554.0).abs() < 60.0);
    }

    /// Flown hard but properly (full stick for a second in the hover and at 90
    /// kt, to the bank and pitch it gives), the hub stays off its stops; and the
    /// stabiliser bar alone, the steady hand off, keeps it flyable for a while.
    #[test]
    fn it_flies_without_bumping_its_mast() {
        let w = crate::plane::heli::tests::flat_world();
        for (kt, sas) in [(0.0, true), (90.0, true), (90.0, false)] {
            for (pitch, roll) in [(0.0, 0.0), (1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                let mut p = Plane::spawn(&super::super::SPEC, 0.6, -2.1, 900.0, 0.0, kt * KT);
                p.heli_mut().unwrap().afcs.sas = sas;
                let (mut top, mut bank) = (0.0f64, 0.0f64);
                for i in 0..(8 * 180) {
                    let on = (180..360).contains(&i) as u8 as f64;
                    let c = Controls { pitch: pitch * on, roll: roll * on, ..Default::default() };
                    assert!(p.step(1.0 / 180.0, &c, &w).is_none());
                    top = top.max(p.heli().unwrap().mast_frac);
                    bank = bank.max((p.rot * DVec3::X).dot(p.pos.normalize()).abs().asin() / DEG);
                }
                println!("{kt:.0} kt, steady hand {sas}, stick {pitch} {roll}: flapping {:.0} % of the stops, bank {bank:.0}°, NR {:.2}", top * 100.0, p.heli().unwrap().nr(&ROTOR));
                assert!(top < 0.95, "mast bumping in ordinary flight");
                if !sas && pitch == 0.0 && roll == 0.0 {
                    assert!(bank < 25.0, "it rolls off by itself: {bank:.0}°");
                }
            }
        }
    }

    /// Power off at 70 kt with the collective down, it comes down under control.
    #[test]
    fn it_autorotates() {
        let w = crate::plane::heli::tests::flat_world();
        let mut p = Plane::spawn(&super::super::SPEC, 0.6, -2.1, 1_500.0, 0.0, 70.0 * KT);
        p.payload += 8_500.0 * LB - p.mass();
        p.heli_mut().unwrap().engines[0].switch = Switch::Off;
        let c = Controls { throttle_set: Some(0.0), ..Default::default() };
        let (mut nr, mut vs, mut n) = ([9.0f64, 0.0], 0.0, 0.0);
        for i in 0..(25 * 180) {
            assert!(p.step(1.0 / 180.0, &c, &w).is_none());
            if i > 12 * 180 {
                let r = p.heli().unwrap().nr(&ROTOR);
                nr = [nr[0].min(r), nr[1].max(r)];
                vs += p.vel.dot(p.pos.normalize());
                n += 1.0;
            }
        }
        println!("autorotation at 8,500 lb: rotor {:.0} to {:.0} rpm (294 to 339), {:.0} ft/min", nr[0] * 324.0, nr[1] * 324.0, -vs / n * 196.85);
        assert!(nr[0] > 0.88 && nr[1] < 1.10 && (-13.0..-6.0).contains(&(vs / n)));
    }
}
