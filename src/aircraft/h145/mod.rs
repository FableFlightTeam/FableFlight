//! The Airbus Helicopters H145 (EASA type MBB-BK117 D-3, 2020-): a light
//! twin-engine utility helicopter with a five-bladed bearingless main rotor,
//! a ten-bladed Fenestron, two Safran Arriel 2E turboshafts under FADEC, a
//! Helionix cockpit with a 4-axis autopilot, and skids.
//!
//! The variant: the D-3 (the five-bladed H145, MTOW 3,800 kg), not the
//! four-bladed D-2 (EC145 T2): it is the H145 in production and in the
//! certificate's current issue. The pilot flies from the right seat ([T]).
//!
//! Sources:
//! - [T] EASA TCDS EASA.R.010 MBB-BK117, issue 22, 22 June 2026, section 11
//!   (D-3): https://www.easa.europa.eu/en/downloads/7941/en. Fuselage length
//!   11.69 m, width (hull) 2.73 m, height 3.98 m, main rotor 10.80 m, tail
//!   rotor (Fenestron) 1.15 m; MTOW 3,800 kg; usable fuel 903.8 l; VNE 150
//!   KIAS AEO, 110 OEI, 90 power off; NR limits; the engine limits table;
//!   the CG envelope (forward 4,347 mm aft of datum at 2,400 kg and 4,383
//!   mm at 3,800 kg; aft 4,700 mm at 2,000 kg and 4,550 mm at 3,800 kg;
//!   datum 3,950 mm ahead of the levelling point in the aft door frame);
//!   one pilot (right seat) and nine passengers; 20,000 ft maximum.
//! - [A] Airbus, H145 technical information:
//!   https://www.airbus.com/en/products-services/helicopters/civil-helicopters/h145/h145-technical-information.
//!   Empty 1,895 kg, useful load 1,905 kg, fuel 723 kg; HOGE 2,729 m
//!   (8,955 ft) and HIGE 3,807 m at MTOW ISA; recommended cruise 241 km/h
//!   (130 kt); range 650 km; endurance 3 h 35; take-off power 667 kW per engine.
//! - [AW] Aviation Week, Airbus H145 aircraft overview: VNE 150 KIAS, cruise 129 kt, 351 nm, 3 h 34.
//! - [V] Vertical Magazine, "What it's like to fly the new five-bladed H145":
//!   the hinge offset (7 %), the D-3's handling and autopilot.
//!
//! - [R] Airbus Helicopters, Ground Rescue Booklet / SIN 3061-S-00 rev 1
//!   (H145 D-3 three-view with dimensions):
//!   https://www.airbus.com/sites/g/files/jlcbta136/files/2021-10/3061-S-00-rev1%20%282%29.pdf.
//!   Overall length (rotors turning) 13.54 m, fuselage 11.69 m, main rotor
//!   10.80 m, Fenestron 1.15 m, hull width 1.73 m, stabiliser span 2.71 m
//!  , skid track 2.40 m. The exterior's sections
//!   (`exterior.rs`) were digitised from its side, front and top views on a
//!   grid (about +-2 cm at the drawing's scale; finer shapes estimated).
//! - [P] Photographs of D-3s on Wikimedia Commons (an air rescue and a
//!   police D-3 among them), for the doors, windows, cowlings, intakes,
//!   exhausts, antennas, lights and the Fenestron's stators; their
//!   operators' colours and markings are NOT reproduced.
//!
//! The flight model's data is in `flight.rs`; the exterior in `exterior.rs`
//! (built here in Rust, no Blender asset: `cargo build` rebuilds it); the
//! main rotor and the Fenestron's fan in `rotor.rs` (shared rotor pieces in
//! `aircraft::rotorcraft`). Simplifications: every door opens together on
//! the canopy control (`Input::Canopy`); the blades' lead-lag and bending
//! are drawn by the vertex shader (plane.wgsl `blade_bend`), not hinges;
//! the pitch links ride the blade roots rather than the swashplate.
//!
//! The cockpit and the cabin are `cockpit.rs` (the Helionix panel with
//! three displays, the overhead console, the controls, the clickable
//! cockpit; its displays are drawn by shaders/deck145.wgsl).

pub mod cockpit;
pub mod details;
pub mod exterior;
pub mod flight;
pub mod rotor;

use crate::aircraft::{Engine, Handling, Hole, Hull, Leg, Livery, Part, Sound, Spec, Tail, Tyre};
use crate::airframe::{Builder, Model, Sect};
use glam::{DVec3, Vec3};

const KT: f64 = 1.0 / 1.943_844;

// ---- the frame. [R]'s three-view gives every shape in metres aft of the
// nose (d) and over the ground on the low standard skids (h); the body
// frame's origin, the reference CG, is 3.50 m aft of the nose (under the
// mast, 3.55 m aft) and 1.55 m up (the cabin floor's level, est.).

/// The CG's distance aft of the nose and height over the ground (m).
pub const CG_D: f32 = 3.50;
pub const CG_H: f32 = 1.55;
/// Body z of a point `d` aft of the nose, body y of a height `h` over the ground.
pub const fn bz(d: f32) -> f32 {
    d - CG_D
}
pub const fn by(h: f32) -> f32 {
    h - CG_H
}
/// The body-frame point `x` out, `d` aft of the nose, `h` up.
pub fn at(x: f32, d: f32, h: f32) -> Vec3 {
    Vec3::new(x, by(h), bz(d))
}

/// The nose and the end of the fuselage (the Fenestron's shroud): [T]'s and [R]'s 11.69 m.
const NOSE_Z: f32 = -CG_D;
const TAIL_Z: f32 = 11.69 - CG_D;
/// The skids' bottoms on the ground, their tubes' centres, their half track
/// (2.40 m over the outsides, [R]) and the contact points at their ends.
const SKID_Y: f32 = -CG_H;
const SKID_X: f32 = exterior::SKID_X;
/// The main rotor's hub and the Fenestron's centre (as in `flight::ROTOR`).
pub const HUB: Vec3 = Vec3::new(0.0, 1.85, 0.05);
pub const FAN: Vec3 = Vec3::new(0.0, 0.50, 7.02);
/// The pilot's eye, in the right seat (`cockpit::EYE`, est.).
const EYE: Vec3 = cockpit::EYE;


/// The fuselage's top, middle and bottom at body station z (the pod, then the boom).
fn fuse_at(z: f32) -> (f32, f32, f32) {
    let d = z + CG_D;
    let s = if d < 6.0 { exterior::sec(&exterior::POD, d.max(0.0)) } else { exterior::sec(&exterior::DECK, d.min(exterior::BOOM_END_D)) };
    (by(s.top), by(s.mid), by(s.bot))
}

/// The paint schemes, all fictional (no real operator's colours, names or
/// emblems; plane.wgsl `livery_h145` draws them): an air rescue scheme, red
/// under a yellow band, white above; a police scheme, dark blue over
/// silver with a yellow and blue check along the break (the word POLICE
/// is generic); an executive scheme, graphite under silver with champagne
/// pinstripes; and plain factory white. `colours`: [0] the lower colour
/// (the upper for the police scheme; w the style: 1 rescue, 2 police, 3
/// executive), [1] the other, [2] the band, check or pinstripes, [3] the
/// title's ink. Linear RGB. `title`: the words along the tail boom. The
/// black nose cap, window frames and window belt are on every scheme, as on
/// the D-3s photographed (`belt_h145`).
pub const LIVERIES: &[Livery] = &[
    Livery {
        name: "Air rescue",
        colours: [[0.33, 0.012, 0.010, 1.0], [0.80, 0.80, 0.78, 0.0], [0.85, 0.60, 0.02, 0.0], [0.33, 0.012, 0.010, 0.0]],
        title: "AIR RESCUE",
        paint: None,
        swatch: [[0.80, 0.80, 0.78], [0.33, 0.012, 0.010]],
        still: include_bytes!("../../../assets/aircraft/liveries/h145_rescue.png"),
    },
    Livery {
        name: "Police",
        colours: [[0.010, 0.028, 0.115, 2.0], [0.55, 0.56, 0.58, 0.0], [0.80, 0.60, 0.02, 0.0], [0.80, 0.80, 0.78, 0.0]],
        title: "POLICE",
        paint: None,
        swatch: [[0.010, 0.028, 0.115], [0.55, 0.56, 0.58]],
        still: include_bytes!("../../../assets/aircraft/liveries/h145_police.png"),
    },
    Livery {
        name: "Executive",
        colours: [[0.032, 0.034, 0.038, 3.0], [0.50, 0.51, 0.53, 0.0], [0.42, 0.30, 0.11, 0.0], [0.0, 0.0, 0.0, 0.0]],
        title: "",
        paint: None,
        swatch: [[0.50, 0.51, 0.53], [0.032, 0.034, 0.038]],
        still: include_bytes!("../../../assets/aircraft/liveries/h145_executive.png"),
    },
    Livery { name: "Factory white", colours: [[0.0; 4]; 4], title: "", paint: None, swatch: [[0.80, 0.80, 0.78], [0.60, 0.60, 0.60]], still: include_bytes!("../../../assets/aircraft/liveries/h145_white.png") },
];

fn build() -> Model {
    let mut b = Builder::default();
    exterior::build(&mut b);
    rotor::main_rotor(&mut b);
    rotor::fan(&mut b);
    cockpit::build(&mut b);
    Model::finish(b.pieces)
}

/// Does a look from the eye along `d` see the cabin rather than out of a window?
fn sees_inside(e: Vec3, d: Vec3) -> bool {
    cockpit::sees_inside(e, d)
}

/// No wing: a stub inside the pod, for the wing-only code that asks.
fn wing_sect(_xs: f32) -> Sect {
    Sect { le: Vec3::new(0.0, -0.2, -0.3), c: 0.6, cdir: Vec3::Z, up: Vec3::Y, tf: 1.0 }
}

const fn skid(x: f64, z: f64, name: &'static str) -> Leg {
    // est.: the cross tubes' spring (about 6 cm at 3.8 t on all four ends) and damping
    Leg {
        at: DVec3::new(x, (SKID_Y + exterior::SKID_R) as f64, z),
        wheel_r: exterior::SKID_R as f64,
        travel: 0.12,
        k: 155_000.0,
        c: 7_000.0,
        nf_max: 120_000.0,
        steer: 0.0,
        brakes: false,
        mu: 0.3,
        roll_mu: 0.3,
        brake_mu: 0.3,
        fold_vn: 4.5,
        fold_kick: DVec3::new(0.5, 0.0, 0.0),
        name,
        tyre: Tyre { wheels: 1, pressure: 1000.0, caster: 0.0, oleo: false, antiskid: false },
    }
}

pub static SPEC: Spec = Spec {
    rig: None,
    id: 18,
    name: "Airbus H145",
    keys: &["h145", "ec145", "bk117d3", "helicopter", "heli"],
    blurb: "Light twin-engine helicopter: five-bladed bearingless rotor, Fenestron, two Arriel 2E under FADEC, 4-axis autopilot. The throttle is the collective.",
    origin: None,
    ext: None,
    still: include_bytes!("../../../assets/aircraft/h145.png"),
    paint: None,
    build,
    // est.: the empty 1,895 kg ([A]) shared out.
    groups: [("fuselage", 820.0), ("tail", 150.0), ("left wing", 0.0), ("right wing", 0.0), ("engines", 420.0), ("rotors", 330.0), ("skids", 70.0)],
    span: 0.9,
    wing_sect,
    fuse: fuse_at,
    aileron: [0.0, 0.0],
    tank: [0.0, 0.5],
    // ([R]: the fin from the boom's top, 2.27 m up, to 3.88 m; the
    // stabiliser 2.71 m across, 2.0 m up; the boom between the
    // cowlings' splice and the shroud, 6.2 to 9.3 m aft of the nose.)
    tail: Tail {
        fin_y0: 0.72,
        fin_h: 1.61,
        rudder_y0: 0.72,
        rudder_h: 0.0,
        stab_root: 0.30,
        elev_root: 0.30,
        break_z: [2.9, 5.6],
        fin_base: DVec3::new(0.0, 1.05, 7.40),
        fin_tip: DVec3::new(0.0, 2.33, 7.60),
        stab_tip: DVec3::new(1.355, 0.45, 5.47),
    },
    eye: EYE,
    eye2: None,
    sees_inside,
    hotspots: &[],
    // (on [R]'s outlines: the nose's tip, the belly, the clamshells' slope,
    // the cabin's sides, the cowlings' top and the rotor's dome)
    contacts: &[
        ([0.0, -0.25, -3.48], Part::Nose),
        ([0.0, -0.80, -2.70], Part::Belly),
        ([0.0, -1.02, -1.00], Part::Belly),
        ([0.0, -1.08, 0.50], Part::Belly),
        ([0.0, -0.80, 1.70], Part::Belly),
        ([-0.86, -0.10, -1.0], Part::Side),
        ([0.86, -0.10, -1.0], Part::Side),
        ([-0.86, -0.10, 0.6], Part::Side),
        ([0.86, -0.10, 0.6], Part::Side),
        ([0.0, 1.40, 0.30], Part::Roof),
        ([0.0, 2.07, 0.05], Part::Roof),
    ],
    // the boom's underside, the ventral fin's foot, the shroud's aft end
    tail_pts: &[[0.0, 0.33, 4.0], [0.0, -0.55, 7.12], [0.0, 0.47, 8.16]],
    wing_st: [0.2, 0.4, 0.6, 0.8, 1.0],
    hard: [DVec3::new(0.0, -0.25, NOSE_Z as f64), DVec3::new(-SKID_X as f64, SKID_Y as f64, -0.5), DVec3::new(SKID_X as f64, SKID_Y as f64, -0.5), DVec3::new(0.0, 0.47, TAIL_Z as f64), DVec3::new(0.0, 2.33, 7.60), DVec3::new(0.0, -1.08, 0.0), DVec3::new(0.0, -0.55, 7.12)],
    // the skids' ends where they sit flat ([R]: 1.62 to 4.40 m aft of the nose)
    gear: &[skid(-SKID_X as f64, -1.80, "LEFT SKID"), skid(SKID_X as f64, -1.80, "RIGHT SKID"), skid(-SKID_X as f64, 0.85, "LEFT SKID AFT"), skid(SKID_X as f64, 0.85, "RIGHT SKID AFT")],
    hull: Hull { k: 120_000.0, c: 15_000.0, nf_max: 200_000.0, drag: 6000.0 },
    hole: Hole { fus: [0.86, 0.94, -0.15, 0.3], wing: [-0.2, 0.0, 0.05, 0.05], stab: [0.45, 0.04, 1.27], fin: [0.72, 1.61, 0.085, 0.045], pods: [[0.0; 3]; 2] },
    // 1,895 kg empty ([A]), the pilot (85 kg) and half the fuel (361 kg).
    mass: 1_895.0 + 85.0 + 361.5,
    // 723 kg ([A]; [T]'s 903.8 l of Jet A-1 at 0.80 kg/l).
    fuel_kg: 723.0,
    // (the rotorcraft model works out its own: `flight::ROTOR.power.fuel`)
    fuel_flow: [70.0 / 3600.0, 330.0 / 3600.0, 330.0 / 3600.0],
    // the pilot; up to MTOW with half fuel (3,800 - 2,341.5); passengers sit aft of the CG (est. 0.3 m).
    payload: [85.0, 3_800.0 - (1_895.0 + 85.0 + 361.5), 0.3],
    // Balance in metres of station ([T]'s datum) with `mac` 1 m: the
    // reference CG at 4.45 m; the limits at 4.35 m forward and 4.62 m aft
    // (est. between [T]'s weight-dependent envelope at mid and full weight).
    mac: 1.0,
    cg: [4.45, 4.35, 4.62],
    fuel_arm: 0.1,
    // (pitch, yaw, roll) kg m², est.: the BO105's (Padfield, Helicopter
    // Flight Dynamics: Ixx 1,433, Iyy 4,973, Izz 4,099 at 2,200 kg, recalled)
    // scaled to the H145 at 3,000 kg (x 1.36) and its length (x 1.85 for
    // pitch and yaw, x 1.2 for roll).
    inertia: DVec3::new(12_500.0, 10_300.0, 2_400.0),
    // ---- the wing's coefficients: unused by the rotorcraft model, kept finite
    wing_area: 1.0,
    b: 1.8,
    cl0: 0.0,
    cl_a: 1.0,
    cd0: 0.5,
    k_ind: 0.1,
    cd_gear: 0.0,
    cd_flap: [0.0, 0.0],
    flap_cl: 0.0,
    stall_alpha: 0.3,
    stall_flap: 0.0,
    stall_slat: 0.0,
    alpha_trim: 0.2,
    mcrit: 0.0,
    cd_wave: 0.0,
    spoiler_cd: 0.0,
    spoiler_cl: 0.0,
    chute: None,
    canopy_q: None,
    flaps: &[0.0],
    vfe: &[1e9],
    flap_rate: 1.0,
    slats_at: 0,
    lever: None,
    gear_rate: 0.0,
    electric_actuators: false,
    // 150 KIAS ([T]); `flight::ROTOR.limits` has how it falls with height.
    vne: 150.0 * KT,
    mmo: 0.0,
    flutter_v: 175.0 * KT,
    inlet_mach: 0.0,
    dry_mach: 0.0,
    // est.: the load factor limits (normal category rotorcraft: +3.5 g design, failure at 1.5 times).
    g_limit: 3.5,
    g_break: 5.2,
    fbw_g: 0.0,
    steer_max: 0.0,
    steer_fade: 0.0,
    engine: Engine::Rotor,
    // (unused: the rotorcraft model flies it)
    handling: Handling {
        q_ref: 2200.0,
        a_max: 2.6,
        damp_v: 68.0,
        ad_min: 0.3,
        ad_max: 2.6,
        pitch_k: 7.0,
        pitch_k_lost: 2.0,
        pitch_ctl: 0.6,
        alpha_ctl: 0.26,
        pitch_d: 3.2,
        roll_ctl: 4.0,
        roll_d: 4.0,
        roll_beta: 0.8,
        roll_clean: 1.0,
        yaw_ctl: 1.3,
        yaw_beta: 4.5,
        yaw_d: 2.4,
        dihedral: 0.3,
        adverse: 0.35,
        stall_pitch: 0.9,
        stall_drop: 1.8,
        stall_yaw: 2.5,
    },
    // the cruise air start at 120 kt; an approach at 60 kt
    cruise: 120.0 * KT,
    approach: (60.0 * KT, 0),
    cam_dist: 20.0,
    shadow_r: 8.0,
    rotor: Some(&flight::ROTOR),
    floats: false,
    // (the rotor, the Fenestron, the two Arriels and the gearbox: audio/rotor.rs)
    sound: Sound::Rotor,
};

