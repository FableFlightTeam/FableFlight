//! The Bell UH-1H Iroquois, the "Huey" (Bell model 205, 1967-): the long
//! cabin utility helicopter with its two-bladed teetering rotor under a
//! stabiliser bar, a two-bladed tail rotor on the left of the fin, one
//! Lycoming T53-L-13B turboshaft, and skids.
//!
//! The variant: the UH-1H with the 48 ft rotor and metal blades. The pilot
//! flies from the right seat ([TM]: pilot right, copilot left).
//!
//! Sources:
//! - [TM] US Army TM 55-1520-210-10, Operator's Manual, UH-1H/V:
//!   https://milviz.com/Online_products/Manuals/UH-1H_Flight_Manual.pdf.
//!   Figure 2-2, principal dimensions: rotor 48 ft 3.2 in (14.71 m), 57 ft
//!   0.67 in over all (17.39 m), the fuselage 41 ft 5 in to the tail skid
//!   (12.62 m), the skids 8 ft 6.6 in across (2.61 m), elevator span 9 ft
//!   4.3 in (2.85 m), stabiliser bar 9 ft 0.5 in (2.76 m), 13.4 ft to the
//!   hub's top, 14 ft 8.2 in to the tail rotor's tips. Maximum gross weight
//!   9,500 lb (4,309 kg), CG stations 130 to 144; the instruments' markings
//!   (figure 5-1), the cockpit's layout (figures 2-3 to 2-8).
//! - [HJ] NASA CR-3144 and [TC] NASA TM-73254: see `flight.rs`.
//! - [D] The three-view "Bell UH-1 Iroquois Drawing" on Wikimedia Commons, for
//!   the outlines, the doors and the windows: measured on a metric grid
//!   (about ±3 cm), its length aft of the mast corrected (by 11 %) to [TM]'s.
//!
//! The flight model's data is in `flight.rs`, the exterior in
//! `exterior.rs` (its small parts in `details.rs`), the rotors in
//! `rotor.rs`, the cockpit and cabin in `cockpit.rs` (its instruments drawn
//! by shaders/deckuh1.wgsl). All built here in Rust, no Blender asset.
//!
//! Simplifications: all doors move together on the canopy control
//! (`Input::Canopy`); the stabiliser bar is fixed to the mast's head rather than
//! tilting as a gyroscope; the elevator is drawn moving with the cyclic but
//! flown at a fixed incidence; the governor's EMER mode, the hydraulics-off
//! case, guns, and the particle separator's bleed are not modelled.

#[cfg(test)]
mod audit;
pub mod cockpit;
pub mod details;
pub mod exterior;
pub mod flight;
pub mod rotor;

use crate::aircraft::{Engine, Handling, Hole, Hull, Leg, Livery, Part, Sound, Spec, Tail, Tyre};
use crate::airframe::{Builder, Model, Sect};
use glam::{DVec3, Vec3};

const KT: f64 = 1.0 / 1.943_844;

// ---- the frame: shapes are given in metres aft of the nose (d) and over
// the ground on the skids (h). The body frame's origin, the reference CG, is at
// fuselage station 138 in, water line 55 in.

/// The CG's distance aft of the nose and height over the ground (m): the
/// mast is 3.573 m aft of the nose ([TM]) at FS 133.5 ([HJ]).
pub const CG_D: f32 = 3.687;
pub const CG_H: f32 = 1.58;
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

/// The main rotor's hub and the tail rotor's (as in `flight::ROTOR`).
pub const HUB: Vec3 = Vec3::new(0.0, 2.07, -0.114);
pub const TAIL_HUB: Vec3 = Vec3::new(-0.385, 1.60, 8.62);
const SKID_Y: f32 = -CG_H;
const SKID_X: f32 = exterior::SKID_X;

/// The fuselage's top, middle and bottom at body station z (the cabin, then the boom).
fn fuse_at(z: f32) -> (f32, f32, f32) {
    let d = z + CG_D;
    let s = if d < exterior::JOINT_D { exterior::sec(&exterior::POD, d.max(0.0)) } else { exterior::sec(&exterior::BOOM, d.min(exterior::BOOM_END_D)) };
    (by(s.top), by(s.mid), by(s.bot))
}

/// The paint schemes, drawn by plane.wgsl `livery_uh1`. The olive drab one is
/// the generic finish of the type's service years, with no unit's, nation's or
/// service's markings (a made-up serial on the boom); the other three and
/// every name and number are fictional. `colours`: [0] the main colour (w
/// the style: 1 olive drab, 2 fire and rescue, 3 charter, 4 a warbird), [1] the
/// second, [2] the trim, [3] the title's ink. Linear RGB.
pub const LIVERIES: &[Livery] = &[
    Livery {
        name: "Olive drab",
        colours: [[0.030, 0.031, 0.016, 1.0], [0.012, 0.012, 0.012, 0.0], [0.45, 0.30, 0.02, 0.0], [0.012, 0.012, 0.011, 0.0]],
        title: "66-0148",
        paint: None,
        swatch: [[0.045, 0.047, 0.024], [0.012, 0.012, 0.012]],
        still: include_bytes!("../../../assets/aircraft/liveries/uh1_olive.png"),
    },
    Livery {
        name: "Fire and rescue",
        colours: [[0.78, 0.78, 0.76, 2.0], [0.42, 0.018, 0.012, 0.0], [0.012, 0.014, 0.018, 0.0], [0.42, 0.018, 0.012, 0.0]],
        title: "FIRE RESCUE",
        paint: None,
        swatch: [[0.78, 0.78, 0.76], [0.42, 0.018, 0.012]],
        still: include_bytes!("../../../assets/aircraft/liveries/uh1_fire.png"),
    },
    Livery {
        name: "Highline charter",
        colours: [[0.016, 0.075, 0.16, 3.0], [0.72, 0.70, 0.64, 0.0], [0.62, 0.22, 0.02, 0.0], [0.72, 0.70, 0.64, 0.0]],
        title: "HIGHLINE",
        paint: None,
        swatch: [[0.016, 0.075, 0.16], [0.62, 0.22, 0.02]],
        still: include_bytes!("../../../assets/aircraft/liveries/uh1_highline.png"),
    },
    Livery {
        name: "Warbird gloss",
        colours: [[0.040, 0.050, 0.018, 4.0], [0.70, 0.70, 0.67, 0.0], [0.60, 0.42, 0.02, 0.0], [0.70, 0.70, 0.67, 0.0]],
        title: "HUEY 205",
        paint: None,
        swatch: [[0.050, 0.062, 0.023], [0.70, 0.70, 0.67]],
        still: include_bytes!("../../../assets/aircraft/liveries/uh1_gloss.png"),
    },
];

fn build() -> Model {
    let mut b = Builder::default();
    exterior::build(&mut b);
    rotor::main_rotor(&mut b);
    rotor::tail_rotor(&mut b);
    cockpit::build(&mut b);
    Model::finish(b.pieces)
}

/// Does a look from the eye along `d` see the cabin rather than out of a window?
fn sees_inside(e: Vec3, d: Vec3) -> bool {
    cockpit::sees_inside(e, d)
}

/// No wing: a stub inside the cabin, for the wing-only code that asks.
fn wing_sect(_xs: f32) -> Sect {
    Sect { le: Vec3::new(0.0, -0.2, -0.3), c: 0.6, cdir: Vec3::Z, up: Vec3::Y, tf: 1.0 }
}

const fn skid(x: f64, z: f64, name: &'static str) -> Leg {
    // est.: the cross tubes' spring (about 6 cm at 4.3 t on all four ends) and damping
    Leg {
        at: DVec3::new(x, (SKID_Y + exterior::SKID_R) as f64, z),
        wheel_r: exterior::SKID_R as f64,
        travel: 0.13,
        k: 175_000.0,
        c: 7_900.0,
        nf_max: 136_000.0,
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

/// 5,210 lb empty, a 85 kg pilot, half of the 209 US gal of JP-4 at 6.5 lb/gal ([TM]).
const EMPTY: f64 = 2_363.0;
const FUEL: f64 = 616.0;
const MASS: f64 = EMPTY + 85.0 + 0.5 * FUEL;
const MTOW: f64 = 4_309.0;

pub static SPEC: Spec = Spec {
    rig: None,
    id: 19,
    name: "Bell UH-1H Huey",
    keys: &["uh1", "uh1h", "uh-1", "huey", "iroquois"],
    blurb: "The Huey: one T53 turboshaft, a two-bladed teetering rotor with its stabiliser bar and that wop-wop, steam gauges, sliding doors. The throttle is the collective.",
    origin: None,
    ext: None,
    still: include_bytes!("../../../assets/aircraft/uh1.png"),
    paint: None,
    build,
    // est.: the empty weight shared out.
    groups: [("fuselage", 1_060.0), ("tail", 190.0), ("left wing", 0.0), ("right wing", 0.0), ("engine", 520.0), ("rotors", 480.0), ("skids", 113.0)],
    span: 1.2,
    wing_sect,
    fuse: fuse_at,
    aileron: [0.0, 0.0],
    tank: [0.0, 0.9],
    tail: Tail {
        fin_y0: 0.45,
        fin_h: 1.27,
        rudder_y0: 0.45,
        rudder_h: 0.0,
        stab_root: 0.25,
        elev_root: 0.25,
        break_z: [2.62, 6.9],
        fin_base: DVec3::new(0.0, 0.50, 7.20),
        fin_tip: DVec3::new(0.0, 1.72, 8.55),
        stab_tip: DVec3::new(1.425, 0.02, 5.85),
    },
    eye: cockpit::EYE,
    eye2: None,
    sees_inside,
    hotspots: &[],
    // (on the outlines: the nose, the belly, the cabin's sides, the cowlings' top, the rotor's head)
    contacts: &[
        ([0.0, -0.50, -3.66], Part::Nose),
        ([0.0, -0.98, -3.10], Part::Belly),
        ([0.0, -1.14, -1.50], Part::Belly),
        ([0.0, -1.15, 0.50], Part::Belly),
        ([0.0, -0.90, 1.80], Part::Belly),
        ([-1.18, -0.33, -1.4], Part::Side),
        ([1.18, -0.33, -1.4], Part::Side),
        ([-1.17, -0.33, 0.6], Part::Side),
        ([1.17, -0.33, 0.6], Part::Side),
        ([0.0, 1.08, 1.00], Part::Roof),
        ([0.0, 2.50, -0.12], Part::Roof),
    ],
    // the boom's underside, the tail skid, the fin's top
    tail_pts: &[[0.0, -0.40, 4.5], [0.0, -0.126, 8.90], [0.0, 1.72, 8.65]],
    wing_st: [0.2, 0.4, 0.6, 0.8, 1.0],
    hard: [DVec3::new(0.0, -0.50, -CG_D as f64), DVec3::new(-SKID_X as f64, SKID_Y as f64, -0.5), DVec3::new(SKID_X as f64, SKID_Y as f64, -0.5), DVec3::new(0.0, -0.126, 8.90), DVec3::new(0.0, 1.72, 8.55), DVec3::new(0.0, -1.16, 0.0), DVec3::new(0.0, 0.0, 7.8)],
    gear: &[skid(-SKID_X as f64, -1.80, "LEFT SKID"), skid(SKID_X as f64, -1.80, "RIGHT SKID"), skid(-SKID_X as f64, 0.83, "LEFT SKID AFT"), skid(SKID_X as f64, 0.83, "RIGHT SKID AFT")],
    hull: Hull { k: 120_000.0, c: 15_000.0, nf_max: 200_000.0, drag: 6000.0 },
    hole: Hole { fus: [1.18, 0.94, -0.30, 0.4], wing: [-0.2, 0.0, 0.05, 0.05], stab: [0.02, 0.04, 1.40], fin: [0.45, 1.27, 0.07, 0.04], pods: [[0.0; 3]; 2] },
    mass: MASS,
    fuel_kg: FUEL,
    // (the rotorcraft model works out its own: `flight::ROTOR.power.fuel`)
    fuel_flow: [115.0 / 3600.0, 330.0 / 3600.0, 330.0 / 3600.0],
    // the pilot; up to the maximum gross weight; the cabin's load sits a little aft of the CG (est.).
    payload: [85.0, MTOW - MASS, 0.15],
    // Balance in metres of fuselage station ([TM]: 130 to 144 in) with `mac` 1 m, the reference CG at 138 in.
    mac: 1.0,
    cg: [3.505, 3.302, 3.658],
    fuel_arm: 0.2,
    // (pitch, yaw, roll) kg m², worked back from [HJ]'s derivatives at 3,629 kg: the pitch
    // acceleration of 0.0665 rad/s² and roll of 0.222 per cm of cyclic against the thrust's
    // moment for the same blade pitch; the yaw one est. from them.
    inertia: DVec3::new(13_700.0, 11_500.0, 3_500.0),
    // ---- the wing's coefficients: unused by the rotorcraft model, kept finite
    wing_area: 1.0,
    b: 2.4,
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
    // 124 KIAS light ([TM] figure 5-2); `flight::ROTOR.limits` has how it falls with height.
    vne: 124.0 * KT,
    mmo: 0.0,
    flutter_v: 150.0 * KT,
    inlet_mach: 0.0,
    dry_mach: 0.0,
    // est.: utility helicopters of its time: about +3 g design, failure at 1.5 times.
    g_limit: 3.0,
    g_break: 4.5,
    fbw_g: 0.0,
    steer_max: 0.0,
    steer_fade: 0.0,
    engine: Engine::Rotor,
    // (unused: the rotorcraft model flies it)
    handling: Handling {
        q_ref: 2200.0,
        a_max: 2.6,
        damp_v: 60.0,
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
    // the air start at 90 kt; an approach at 60 kt
    cruise: 90.0 * KT,
    approach: (60.0 * KT, 0),
    cam_dist: 24.0,
    shadow_r: 10.0,
    rotor: Some(&flight::ROTOR),
    floats: false,
    // (the rotor, the tail rotor, the T53 and the gearbox: audio/rotor.rs)
    sound: Sound::Rotor,
};
