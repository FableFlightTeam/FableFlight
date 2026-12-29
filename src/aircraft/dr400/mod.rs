//! A Robin DR 400/180 Régent: the French four-seat wooden tourer and glider
//! tug (180 hp Lycoming O-360, 1100 kg at most, 8.72 m span, 6.96 m long,
//! 2.23 m tall). Built here in Rust like the Cessna (see `c172`): a lofted
//! superellipse fuselage, a perspex canopy with a painted roof that slides
//! forward whole, a fixed cabin roof with the rear windows behind it, the
//! Jodel "cranked" wing (a flat centre section, outer panels at 14 degrees
//! of dihedral), an all-moving tailplane, fixed tricycle gear in wheel
//! fairings, a two-blade fixed-pitch propeller. The cockpit lives in `cabin.rs`.
//!
//! The figures: 13.6 m² of wing, flaps at 15° (take-off) and 60° (landing),
//! VFE 170 km/h, VNE 308 km/h, 190 l of fuel (110 l in the main tank behind
//! the engine, 2 × 40 l in the wings).
//!
//! The paint (white; the cowl's top, the canopy's apron, two stripes along
//! the sides and up the fin and the wing's leading edge in colour, after the
//! maker's schemes of the photographs below in outline only, no registration;
//! black walkways on the wing roots), the skin's relief and its finish are in
//! src/shaders/skindr400.wgsl: wood and fabric, no rivets; rib tapes and the
//! fabric's sag between the ribs behind the spars, the glass-fibre cowling's
//! seams and oil door. The two cooling openings in the nose bowl are cut out
//! of the skin there too (`inlet_dr400`), onto ducts built here.
//!
//! The shape was checked in Blender against these, overlaid in orthographic
//! side, top and front views:
//! - a three-view line drawing, "Dreiseitenansicht Robin DR 400.svg" by
//!   Frank Murmann, CC BY 3.0,
//!   <https://commons.wikimedia.org/wiki/File:Dreiseitenansicht_Robin_DR_400.svg>.
//!   Its views are not drawn to one scale: the side view was scaled to the
//!   6.96 m length (187.5 px/m at 2400 px wide), the top and front views to
//!   the 8.72 m span (about 174 px/m). Read from it: the centre section out
//!   to 2.63 m, tip chord about 0.93 m, the root glove 0.42 m ahead of the
//!   leading edge, flap chord about 0.25 m, the canopy line from 0.60 m over
//!   the windscreen frame to 0.15 m at the fin fillet, the belly from 0.74 m
//!   under the cabin to 0.45 m under the rudder (heights from the hub).
//! - side photographs of F-GNNE, "Robin DR400 F-GNNE at Blois in 2015" by
//!   Mike Illien, CC BY 2.0, <https://commons.wikimedia.org/wiki/File:Robin_DR400_F-GNNE_at_Blois_in_2015.jpg>
//!   (taken a little from ahead, so lengths there were not measured; it
//!   settled the glazing ending behind the rear seats, the deep tail cone and
//!   the gear's height), and a head-on photograph,
//!   <https://commons.wikimedia.org/wiki/File:Robin_DR400-140B_Dauphin_-_front_view.jpg>,
//!   showing the flat centre section running well past the main wheels.
//! The canopy's divisions, the wheel and leg fairings, the silencer, the
//! nose's openings, the lamps and the paint were laid out from photographs of
//! /180s, all on Wikimedia Commons (<https://commons.wikimedia.org/wiki/File:...>):
//! - [F-GGJL] Robin_DR400-180_at_Toussus_le_Noble_Airport.jpg, CC BY-SA 4.0;
//! - [F-GTPH] Robin_DR400-180_Régent,_F-GTPH.jpg, CC BY-SA 4.0;
//! - [G-BHLH] Robin_DR400_180_Regent_‘G-BHLH’_(51484174513).jpg, CC BY-SA 2.0;
//! - [G-PAYD] Robin_DR.400-180_Regent_Private,_GRQ_Groningen_(Eelde),_Netherlands_PP1151410513.jpg,
//!   GFDL, from the side (135 px/m, scaled to the 6.96 m length);
//! - [F-BXJB] Robin_DR.400-180_Regent_Private,_LFOI_Abbeville,_France_PP1320770368.jpg, GFDL;
//! - [F-GNNE] Robin_DR400_F-GNNE_at_Angers_in_2018.jpg, CC BY 2.0, from the side (162.5 px/m).
//! Lengths read off them are good to about 2-4 cm; what lies inside the
//! fairings, and how far the canopy slides, are estimates. The nose wheel's
//! place and the wheels' radii are the flight model's.
//! Where the drawing and the 2.23 m height disagree (it puts the fin 0.1 m
//! higher), the height was kept.
//!
//! Body frame as everywhere: +X right, +Y up, -Z forward; the geometry is
//! laid out in a design frame `DZ` ahead of it (see `DZ`).
pub mod cabin;

use crate::aircraft::{Engine, Handling, Hole, Hull, Leg, Livery, Part, Piston, Sound, Spec, Tail, Tyre};
use crate::airframe::*;
use glam::{DVec3, Mat4, Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

pub fn build() -> Model {
    let mut b = Builder::default();
    fuselage(&mut b);
    wings(&mut b);
    tail(&mut b);
    engine(&mut b);
    gear(&mut b);
    cabin::build(&mut b);
    // Built about the wing's leading edge; the body frame's origin is the CG.
    for p in &mut b.pieces {
        p.mesh.transform(0, Mat4::from_translation(Vec3::Z * DZ));
        p.pivot.z += DZ;
    }
    bake_ao(&mut b.pieces, &AoBake { vox: 0.025, reach: 2.4, rays: 28, open: &|_, _| false });
    // The bake is too coarse for what lies just inside the nose's openings (its
    // cells are a quarter of their height): let the daylight in there.
    for p in b.pieces.iter_mut().filter(|p| p.name == "cowling") {
        for v in &mut p.mesh.v {
            let (x, y, z) = (v.pos[0].abs(), v.pos[1], v.pos[2] - DZ);
            if (v.mat[0] == mat::SATIN || v.mat[0] == mat::ALU || v.mat[0] == mat::PLASTIC) && x > 0.13 && x < 0.40 && y > -0.18 && y < 0.07 && z < -2.0 {
                v.col[3] = v.col[3].max(0.75 - 1.6 * (z + 2.30).max(0.0));
            }
        }
    }
    Model::finish(b.pieces)
}

/// Paint schemes for the aircraft picker (`aircraft::liveries`), linear RGB:
/// the main colour (`colours[0]`, w 1: cowl top, canopy apron, lower stripe,
/// fin band, wing leading edge), the upper stripe, the wing tips and spinner,
/// and the airframe. `livery_dr400` (skindr400.wgsl) paints them. All are made
/// up: "Classic" is a typical Robin white with blue trim and red tips; the others are fictional club and private schemes.
pub const LIVERIES: &[Livery] = &[
    scheme("Classic", [0.012, 0.045, 0.20], [0.42, 0.02, 0.015], [0.42, 0.02, 0.015], [0.80, 0.80, 0.78], include_bytes!("../../../assets/aircraft/liveries/dr400_classic.png")),
    scheme("Sunburst", [0.70, 0.13, 0.01], [0.85, 0.55, 0.03], [0.70, 0.13, 0.01], [0.80, 0.75, 0.60], include_bytes!("../../../assets/aircraft/liveries/dr400_sunburst.png")),
    scheme("Aéroclub", [0.018, 0.018, 0.022], [0.55, 0.025, 0.02], [0.55, 0.025, 0.02], [0.80, 0.80, 0.78], include_bytes!("../../../assets/aircraft/liveries/dr400_aeroclub.png")),
    scheme("Racing green", [0.008, 0.09, 0.035], [0.62, 0.44, 0.10], [0.008, 0.09, 0.035], [0.78, 0.76, 0.68], include_bytes!("../../../assets/aircraft/liveries/dr400_green.png")),
];
const fn scheme(name: &'static str, line: [f32; 3], pin: [f32; 3], tips: [f32; 3], body: [f32; 3], still: &'static [u8]) -> Livery {
    Livery { name, colours: [[line[0], line[1], line[2], 1.0], [pin[0], pin[1], pin[2], 0.0], [tips[0], tips[1], tips[2], 0.0], [body[0], body[1], body[2], 0.0]], title: "", paint: None, swatch: [line, pin], still }
}

/// The model is laid out in a design frame with the wing's root leading edge
/// at z = -1.00; the CG (the body frame's origin) is at about 26% of the
/// root chord, 0.55 m behind that frame's origin. Body z = design z + DZ.
pub const DZ: f32 = 0.55;
const DZ64: f64 = DZ as f64;

const KT: f64 = 1.0 / 1.94384;
const V_NONE: f64 = 1e9;

/// The tyres touch the ground here (body y), the gear at rest.
pub const GROUND_Y: f32 = -1.27;

/// 380x150 tyres on oleo-pneumatic legs, about 1.8 bar (an estimate).
const TYRE: Tyre = Tyre { pressure: 180.0, ..Tyre::LIGHT };

const fn leg(at: DVec3, r: f32, travel: f64, k: f64, steer: f64, name: &'static str) -> Leg {
    // (Fixed gear: it never folds, so no fold speed or kick.)
    Leg { at, wheel_r: r as f64, travel, k, c: k * 0.1, nf_max: 110_000.0, steer, brakes: steer == 0.0, mu: 0.9, roll_mu: 0.025, brake_mu: 0.55, fold_vn: 1e9, fold_kick: DVec3::ZERO, name, tyre: TYRE }
}

/// The surface-element rig (aero.rs). Sources and estimates:
///
/// - Robin DR 400/180 flight manual (Manuel de Vol), §1: wing 14.2 m² (the
///   `Spec` keeps the 13.6 m² outside the fuselage), the all-moving tailplane
///   2.88 m² with an anti-servo tab that the trim wheel sets, rudder 0.63 m²,
///   ailerons 1.15 m² both, flaps 0/15/60°; §5: stalls 105 / 99 / 95 km/h
///   (57 / 53 / 51 KIAS) clean / take-off / landing flaps at 1100 kg;
/// - planforms from this model's `tail()` (the tailplane's chords scaled to
///   the manual's area); wing section NACA 23013.5 (Jodel/Robin wing, Abbott
///   & von Doenhoff: α0 -1.2°, cm -0.01);
/// - control travel is not in the parts of the manual read: the
///   stabilator's, aileron and rudder travel are estimates for the type;
/// - fuselage coefficients from Raymer, Aircraft Design, eq. 16.25 and 16.26
///   (6.96 m long, 1.1 m wide), the low wing's junction as for the C172's.
pub static RIG: crate::aero::Rig = crate::aero::Rig {
    wing_foil: crate::aero::Foil2d { cl_a: 6.0, a0: -0.021, cl_max: 1.55, cd0: 0.0065, cm0: -0.01 },
    wing_strips: 12,
    oswald: 0.78,
    // The flaps: 0.27 m deep along their span (`FLAP_C`), about 18 % of the
    // chord there.
    flap: crate::aero::Ctrl { span: [FLAP[0] as f64, FLAP[1] as f64], chord: 0.18, travel: [0.0, 1.047] },
    flap_dcl_max: 1.0,
    aileron_chord: 0.24,
    aileron_travel: [0.3142, 0.2094],
    // The tailplane as `tail()` draws it (leading edge 2.90-2.96 m, 1.60 m a
    // side), its chords scaled to the manual's 2.88 m².
    htail: crate::aero::Planform { root: DVec3::new(0.0, 0.0, 3.135 + DZ64), tip: DVec3::new(1.60, 0.0, 3.175 + DZ64), chord: [0.94, 0.86], incidence: [0.0, 0.0] },
    // The stabilator (estimated travel: 13° trailing edge up, 4° down); its
    // trim, the anti-servo tab, holds it where the stick force is nil.
    elevator: crate::aero::Ctrl { span: [0.0, 1.60], chord: 1.0, travel: [0.2269, 0.0698] },
    trim: [0.0524, 0.1047],
    trim_stab: true,
    // The fin and the rudder that runs on below the tail cone to 0.45 m
    // under the thrust line, as one surface: about 1.0 m², the rudder half
    // of it (the manual's 0.63 m² rudder).
    fin: crate::aero::Planform { root: DVec3::new(0.0, -0.45, 3.45 + DZ64), tip: DVec3::new(0.0, 1.00, 3.841 + DZ64), chord: [0.90, 0.46], incidence: [0.0, 0.0] },
    rudder: crate::aero::Ctrl { span: [0.0, 1.45], chord: 0.50, travel: [0.4363, 0.4363] },
    fuse: crate::aero::Fuse { cm_a: 0.17, cn_b: -0.03, cl_b: 0.0, cy_b: -0.25, cl_a: 0.0 },
    // The tailplane sits 3.7 m behind the wing's quarter chord, where a
    // horseshoe vortex gives 87 % of the far wake's downwash.
    downwash: 0.87,
    prop_hub: DVec3::new(0.0, -0.05, -2.46),
    swirl: 0.25,
    ..crate::aero::Rig::BASE
};

pub static SPEC: Spec = Spec {
    id: 8,
    name: "Robin DR 400/180",
    keys: &["dr400", "robin", "regent"],
    blurb: "French four-seat wooden tourer and glider tug, 180 hp, fixed gear. Light on the controls; 60° flaps for steep, short landings.",
    origin: None,
    ext: None,
    still: include_bytes!("../../../assets/aircraft/dr400.png"),
    paint: None,
    build,
    groups: [("fuselage", 230.0), ("tail", 45.0), ("left wing", 105.0), ("right wing", 105.0), ("engine", 160.0), ("propeller", 22.0), ("gear", 45.0)],
    span: SPAN,
    wing_sect: |s| {
        let mut k = wing_sect(s);
        k.le.z += DZ;
        k
    },
    fuse: |z| {
        let s = sec_low(z - DZ);
        (s.top, s.mid, s.bot)
    },
    aileron: AILERON,
    tank: TANK,
    tail: Tail {
        fin_y0: 0.06,
        fin_h: 0.97,
        rudder_y0: 0.0,
        rudder_h: 1.0,
        stab_root: 0.80,
        elev_root: 0.80,
        break_z: [1.3 + DZ, 2.5 + DZ],
        fin_base: DVec3::new(0.0, 0.06, 3.85 + DZ64),
        fin_tip: DVec3::new(0.0, 1.03, 4.05 + DZ64),
        stab_tip: DVec3::new(1.60, 0.06, 3.95 + DZ64),
    },
    eye: Vec3::new(EYE.x, EYE.y, EYE.z + DZ),
    // (The cockpit's targets are on its pieces: cabin.rs.)
    hotspots: &[],
    eye2: None,
    sees_inside: |eye, d| cabin::sees_inside(eye - Vec3::Z * DZ, d),
    // (Body frame: the design frame's z + 0.55.)
    contacts: &[
        ([0.0, -0.05, -2.11], Part::Nose),
        ([0.0, -0.55, -1.55], Part::Nose),
        ([0.0, 0.28, -1.05], Part::Nose),
        ([-0.48, -0.15, -1.25], Part::Nose),
        ([0.48, -0.15, -1.25], Part::Nose),
        ([0.0, -0.74, -0.45], Part::Belly),
        ([0.0, -0.74, 0.55], Part::Belly),
        ([0.0, -0.68, 1.55], Part::Belly),
        ([-0.55, -0.20, -0.35], Part::Side),
        ([0.55, -0.20, -0.35], Part::Side),
        ([-0.55, -0.20, 1.05], Part::Side),
        ([0.55, -0.20, 1.05], Part::Side),
        ([0.0, 0.58, 0.35], Part::Roof),
        ([0.0, 0.30, 1.60], Part::Roof),
    ],
    tail_pts: &[[0.0, -0.50, 2.35], [0.0, -0.20, 3.55], [0.0, 0.04, 4.90], [0.0, 0.17, 2.95]],
    wing_st: [0.45 / SPAN, 1.3 / SPAN, 2.2 / SPAN, 3.2 / SPAN, 4.1 / SPAN],
    hard: [
        DVec3::new(0.0, -0.05, -2.11),
        DVec3::new(-4.36, -0.06, 0.0),
        DVec3::new(4.36, -0.06, 0.0),
        DVec3::new(0.0, -0.46, 4.40),
        DVec3::new(0.0, 1.00, 4.55),
        DVec3::new(0.0, -0.74, 0.55),
        DVec3::new(0.0, -0.965, NOSE_AXLE.z as f64 + DZ64),
    ],
    gear: &[
        leg(DVec3::new(0.0, -1.27, NOSE_AXLE.z as f64 + DZ64), NOSE_R, 0.10, 45_000.0, 1.0, "NOSE GEAR"),
        leg(DVec3::new(-1.30, -1.27, MAIN_AXLE.z as f64 + DZ64), MAIN_R, 0.08, 120_000.0, 0.0, "LEFT MAIN GEAR"),
        leg(DVec3::new(1.30, -1.27, MAIN_AXLE.z as f64 + DZ64), MAIN_R, 0.08, 120_000.0, 0.0, "RIGHT MAIN GEAR"),
    ],
    hull: Hull { k: 50_000.0, c: 7_500.0, nf_max: 100_000.0, drag: 2600.0 },
    hole: Hole { fus: [0.59, 0.62, -0.30, 0.45], wing: [-0.66, 0.14, 0.13, 0.08], stab: [0.0, 0.05, 1.60], fin: [0.06, 0.94, 0.12, 0.06], pods: [[0.0; 3]; 2] },
    // Two aboard and half the fuel: about 600 kg empty, 160 kg of people, 68 kg of fuel.
    mass: 900.0,
    // 190 l of avgas usable: 110 l in the main tank behind the firewall, 40 l in each wing.
    fuel_kg: 137.0,
    // The same O-360 as the Cessna: about 2 US gal/h idling, 14 at full power.
    fuel_flow: [0.0015, 0.0105, 0.0135],
    // Two up front included; the back seats and the baggage behind them are aft.
    payload: [160.0, 400.0, 0.75],
    // The centre section's chord; CG 14-33% of it. The main tank is well
    // ahead of the CG, so the fuel burnt moves it aft.
    mac: 1.71,
    cg: [0.25, 0.14, 0.33],
    fuel_arm: -0.45,
    // Smaller and lighter than the Cessna's (pitch, yaw, roll).
    inertia: DVec3::new(1150.0, 1750.0, 950.0),
    wing_area: 13.6,
    b: 8.72,
    // Aspect ratio 5.6: less lift slope and more induced drag than the Cessna;
    // a clean wooden airframe with the wheels in fairings.
    cl0: 0.30,
    cl_a: 5.0,
    cd0: 0.0225,
    k_ind: 0.073,
    // (Fixed gear: always out, its drag always on.)
    cd_gear: 0.006,
    // Plain flaps: 60° is mostly drag, the steep approach the type is known for.
    cd_flap: [0.03, 0.07],
    flap_cl: 0.55,
    stall_alpha: 0.27,
    stall_flap: 0.03,
    stall_slat: 0.0,
    alpha_trim: 0.24,
    mcrit: 0.0,
    cd_wave: 0.0,
    spoiler_cd: 0.0,
    spoiler_cl: 0.0,
    chute: None,
    canopy_q: None,
    flaps: &[0.0, 15.0, 60.0],
    // VFE 170 km/h for both notches.
    vfe: &[V_NONE, 92.0 * KT, 92.0 * KT],
    flap_rate: 1.0 / 3.0,
    slats_at: 0,
    lever: None,
    // Fixed gear: it never moves (see `Spec::fixed_gear`).
    gear_rate: 0.0,
    electric_actuators: false,
    // VNE 308 km/h; flutter past about 185 kt.
    vne: 85.6,
    mmo: 0.0,
    flutter_v: 95.0,
    inlet_mach: 0.0,
    dry_mach: 0.0,
    // Normal category: +3.8 g limit; the spar lets go a good way past it.
    g_limit: 3.9,
    g_break: 5.8,
    fbw_g: 0.0,
    steer_max: 0.45,
    steer_fade: 0.0,
    // 180 hp at 2700 rpm turning a 72 in two-blade fixed-pitch propeller.
    engine: Engine::Piston(Piston {
        power: 134_000.0,
        w_rated: 2700.0 * std::f64::consts::TAU / 60.0,
        prop_d: 1.83,
        // Pitched for the cruise (the 76EM8 of the /180): about 2350 rpm
        // static, 2700 flat out and level.
        ct0: 0.109,
        cp0: 0.072,
        j_t: 1.25,
        j_p: 1.97,
        prop_i: 2.6,
        static_thrust: 2400.0,
        fric0: 15.0,
        fric1: 35.0,
        blade_break_y: PROP_HUB.y + 0.40,
        governor: None,
    }),
    // The Cessna's, quicker in roll (shorter span, a stick, light ailerons).
    handling: Handling {
        q_ref: 2200.0,
        a_max: 2.6,
        damp_v: 68.0,
        ad_min: 0.3,
        ad_max: 2.6,
        pitch_k: 7.5,
        pitch_k_lost: 2.0,
        pitch_ctl: 0.65,
        alpha_ctl: 0.27,
        pitch_d: 3.0,
        roll_ctl: 5.2,
        roll_d: 4.0,
        roll_beta: 0.9,
        roll_clean: 1.0,
        yaw_ctl: 1.4,
        yaw_beta: 4.2,
        yaw_d: 2.3,
        dihedral: 0.45,
        adverse: 0.3,
        stall_pitch: 0.9,
        stall_drop: 1.5,
        stall_yaw: 2.4,
    },
    // About 120 kt in the cruise; a 65 kt final with full flaps.
    rig: Some(&RIG),
    cruise: 62.0,
    approach: (34.0, 2),
    cam_dist: 13.0,
    shadow_r: 5.2,
    rotor: None,
    floats: false,
    sound: Sound::Piston,
};

// ---------------------------------------------------------------- fuselage

/// Fuselage cross-section keys: station z, half width, top, waist height,
/// bottom, squareness of the upper and the lower half. Under the canopy
/// (`CANOPY`) the top is the sill the glass sits on; the skin there is open.
const FUSE: [[f32; 7]; 19] = [
    [-2.40, 0.20, 0.08, -0.05, -0.20, 2.0, 2.0],
    [-2.36, 0.30, 0.13, -0.06, -0.31, 2.3, 2.3],
    [-2.28, 0.38, 0.17, -0.08, -0.42, 2.6, 2.6],
    [-2.10, 0.45, 0.20, -0.10, -0.52, 2.9, 3.0],
    [-1.80, 0.52, 0.22, -0.12, -0.60, 3.2, 3.4],
    [-1.50, 0.56, 0.235, -0.14, -0.65, 3.6, 3.8],
    [-1.25, 0.58, 0.238, -0.17, -0.69, 4.5, 4.0],
    // (The sill: the glass comes down to the elbows, and rises again
    // behind the rear seats into the spine.)
    [-0.92, 0.59, -0.06, -0.22, -0.72, 7.0, 4.0],
    [0.10, 0.59, -0.06, -0.22, -0.735, 7.0, 4.0],
    [0.32, 0.58, 0.12, -0.21, -0.728, 5.5, 4.0],
    [0.54, 0.565, 0.46, -0.20, -0.715, 3.5, 3.8],
    // A deep tail cone: the belly runs nearly straight back to the rudder
    // post, the spine down from the canopy into the fin's fillet.
    [1.30, 0.46, 0.37, -0.18, -0.665, 3.0, 3.4],
    [2.00, 0.32, 0.25, -0.17, -0.60, 2.8, 3.2],
    [2.70, 0.20, 0.15, -0.16, -0.535, 2.6, 3.0],
    [3.20, 0.11, 0.12, -0.15, -0.50, 2.4, 2.8],
    [3.48, 0.05, 0.10, -0.15, -0.475, 2.2, 2.4],
    [3.56, 0.025, 0.09, -0.15, -0.468, 2.0, 2.0],
    [3.58, 0.012, 0.09, -0.15, -0.465, 2.0, 2.0],
    [3.581, 0.005, 0.09, -0.15, -0.465, 2.0, 2.0],
];
pub const NOSE_Z: f32 = -2.40;
pub const TAIL_Z: f32 = 3.58;
pub const FIREWALL_Z: f32 = -1.50;
/// The opening under the canopy: windscreen base, rear of the canopy.
pub const CANOPY: [f32; 2] = [-1.24, 0.72];
/// The canopy's sill: the skin stops here under the glass.
pub const SILL_Y: f32 = -0.06;
/// The outline over the cabin, as drawn: station z, top, squareness of the
/// upper half. One smooth shape from the cowl's deck over the windscreen, the
/// canopy's roof and the rear windows into the spine, scaled from side views
/// ([G-PAYD], [F-GNNE], ±2 cm) and a head-on photograph for the section. It
/// joins `FUSE` at both ends; `FUSE` keeps the sill's height there for the
/// collision and damage code (`Spec::fuse`).
const UPPER: [[f32; 3]; 16] = [
    [-2.10, 0.20, 2.9],
    [-1.80, 0.22, 3.2],
    [-1.50, 0.235, 3.3],
    [-1.25, 0.243, 3.1],
    [-1.21, 0.262, 3.0],
    [-1.05, 0.370, 2.8],
    [-0.85, 0.487, 2.7],
    [-0.62, 0.568, 2.7],
    [-0.40, 0.600, 2.7],
    [-0.26, 0.603, 2.7],
    [0.00, 0.578, 2.7],
    [0.40, 0.518, 2.8],
    [0.72, 0.462, 2.9],
    [1.30, 0.37, 3.0],
    [2.00, 0.25, 2.8],
    [2.70, 0.15, 2.6],
];

#[derive(Clone, Copy, Debug)]
pub struct Sec {
    pub w: f32,
    pub top: f32,
    pub mid: f32,
    pub bot: f32,
    pub nt: f32,
    pub nb: f32,
}

/// Monotone cubic through the keys (no overshoot between stations).
fn pchip<const N: usize>(k: &[[f32; N]], col: usize, z: f32) -> f32 {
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
/// The section below the canopy's sill (closed over it only outside the cabin).
fn sec_low(z: f32) -> Sec {
    let k = &FUSE;
    Sec { w: pchip(k, 1, z), top: pchip(k, 2, z), mid: pchip(k, 3, z), bot: pchip(k, 4, z), nt: pchip(k, 5, z), nb: pchip(k, 6, z) }
}
/// The section as drawn, canopy and all.
pub fn sec(z: f32) -> Sec {
    let mut s = sec_low(z);
    if z > -1.80 && z < 2.00 {
        s.top = pchip(&UPPER, 1, z);
        s.nt = pchip(&UPPER, 2, z);
    }
    s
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
        if sec_pt(&s, m).y > y { a = m } else { b = m }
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
// Landing gear geometry (body frame, right side for the mains).
pub const NOSE_AXLE: Vec3 = Vec3::new(0.0, GROUND_Y + NOSE_R, -1.98);
pub const NOSE_R: f32 = 0.165;
pub const MAIN_AXLE: Vec3 = Vec3::new(1.30, GROUND_Y + MAIN_R, -0.40);
pub const MAIN_R: f32 = 0.19;
pub const PROP_HUB: Vec3 = Vec3::new(0.0, -0.05, -2.46);
/// the pilot's eye (left front seat)
pub const EYE: Vec3 = Vec3::new(-0.27, 0.30, -0.36);

/// How far outside the fuselage skin (x, y) is at station z: < 0 inside.
pub fn sec_f(z: f32, x: f32, y: f32) -> f32 {
    let s = sec(z);
    let (h, n) = if y > s.mid { (s.top - s.mid, s.nt) } else { (s.mid - s.bot, s.nb) };
    (x.abs() / s.w).powf(n) + ((y - s.mid).abs() / h).powf(n) - 1.0
}
/// Where a line along z through (x, y) first meets the skin, coming from the nose.
fn skin_z(x: f32, y: f32, z0: f32, z1: f32) -> f32 {
    let (mut a, mut b) = (z0, z1);
    if sec_f(a, x, y) < 0.0 {
        return a;
    }
    for _ in 0..32 {
        let m = (a + b) * 0.5;
        if sec_f(m, x, y) > 0.0 { a = m } else { b = m }
    }
    (a + b) * 0.5
}

/// The two cooling-air openings in the nose bowl, close either side of the
/// spinner (the right one: centre x and y, half width, half height; a rounded
/// rectangle, |x|^4 + |y|^4 = 1). The skin is cut away inside them
/// (`inlet_dr400` in skindr400.wgsl: keep in step).
pub const INLET: [f32; 4] = [0.262, -0.055, 0.105, 0.095];

fn intakes(m: &mut Mesh) {
    let duct = mt(mat::SATIN, 0.030, 0.029, 0.028);
    let back_z = -2.04;
    for sx in [-1.0f32, 1.0] {
        let c = Vec2::new(sx * INLET[0], INLET[1]);
        let e = |v: f32| v.signum() * v.abs().sqrt();
        let ring = |a: f32, g: f32| c + Vec2::new(e(a.cos()) * (INLET[2] + g), e(a.sin()) * (INLET[3] + g));
        // The duct: from the lip back to the cylinder baffles.
        m.patch(&duct, 48, 8, true, |u, v| {
            let a = u * TAU;
            let q = ring(a, 0.002);
            let z0 = skin_z(q.x, q.y, NOSE_Z, -2.0) - 0.004;
            let q = ring(a, 0.002 - 0.012 * v);
            (Vec3::new(q.x, q.y, z0 + (back_z - z0) * v), [u * TAU * 0.1, v], 0.0)
        });
        // The lip rolled round the opening, following the curve of the nose bowl.
        let lip: Vec<Vec3> = (0..=64).map(|k| {
            let q = ring(k as f32 / 64.0 * TAU, 0.004);
            Vec3::new(q.x, q.y, skin_z(q.x, q.y, NOSE_Z, -2.0) - 0.001)
        }).collect();
        m.tube(&WHITE, &lip, &|_| 0.0055, 8, false);
        // The front cylinder seen through it: cooling fins round the barrel and
        // head, the rocker cover, a push rod tube and an ignition lead.
        let bc = Vec3::new(c.x, c.y, back_z);
        m.rbox(&mt(mat::BLACK, 0.02, 0.02, 0.02), bc + Vec3::Z * 0.01, Vec3::new(INLET[2], INLET[3], 0.004), 0.0, Quat::IDENTITY);
        let fins = mt(mat::SATIN, 0.30, 0.295, 0.28);
        for k in 0..13 {
            let x = c.x - sx * 0.085 + sx * k as f32 * 0.0105;
            let r = if k < 7 { 0.062 } else { 0.074 };
            m.lathe(&fins, Vec3::new(x, c.y - 0.004, back_z - 0.03), Vec3::X, &[[r - 0.02, -0.0011], [r, -0.0011], [r, 0.0011], [r - 0.02, 0.0011]], 24, false);
        }
        m.tube(&mt(mat::SATIN, 0.09, 0.09, 0.09), &[Vec3::new(c.x - sx * 0.09, c.y - 0.004, back_z - 0.03), Vec3::new(c.x + sx * 0.055, c.y - 0.004, back_z - 0.03)], &|_| 0.046, 20, true);
        m.rbox(&mt(mat::SATIN, 0.20, 0.20, 0.20), Vec3::new(c.x + sx * 0.075, c.y - 0.01, back_z - 0.045), Vec3::new(0.016, 0.05, 0.034), 0.010, Quat::IDENTITY);
        m.tube(&ALU, &[Vec3::new(c.x - sx * 0.09, c.y - 0.075, back_z - 0.07), Vec3::new(c.x + sx * 0.06, c.y - 0.055, back_z - 0.07)], &|_| 0.009, 10, true);
        m.tube(&mt(mat::PLASTIC, 0.20, 0.05, 0.02), &[Vec3::new(c.x - sx * 0.09, c.y + 0.07, back_z - 0.09), Vec3::new(c.x, c.y + 0.055, back_z - 0.105), Vec3::new(c.x + sx * 0.05, c.y + 0.02, back_z - 0.10)], &|_| 0.0045, 8, true);
    }
}

/// The air scoop moulded into the chin of the lower cowl: a round-mouthed
/// duct on the centreline that fades back into the belly.
fn chin_scoop(m: &mut Mesh) {
    // (station, height of its middle, half width, half height)
    const K: [[f32; 4]; 7] = [
        [-2.305, -0.435, 0.060, 0.056],
        [-2.290, -0.436, 0.071, 0.067],
        [-2.255, -0.438, 0.079, 0.075],
        [-2.150, -0.452, 0.089, 0.082],
        [-2.000, -0.482, 0.100, 0.083],
        [-1.850, -0.520, 0.108, 0.074],
        [-1.700, -0.560, 0.110, 0.050],
    ];
    let at = |z: f32, a: f32| Vec3::new(a.sin() * pchip(&K, 2, z), pchip(&K, 1, z) - a.cos() * pchip(&K, 3, z), z);
    let (z0, z1) = (K[0][0], K[6][0]);
    m.patch(&WHITE.pat(pat::COWL), 40, 36, true, |u, v| {
        let z = z0 + (z1 - z0) * u.powf(1.5);
        (at(z, (v - 0.5) * TAU), [z, v], 0.0)
    });
    // The rolled lip, and the throat behind it with the air filter's mesh.
    let ring: Vec<Vec3> = (0..=40).map(|k| at(z0, k as f32 / 40.0 * TAU).lerp(Vec3::new(0.0, K[0][1], z0), 0.10)).collect();
    m.tube(&WHITE.pat(pat::COWL), &ring, &|_| 0.0062, 10, false);
    let c = Vec3::new(0.0, K[0][1], z0);
    m.lathe(&mt(mat::SATIN, 0.03, 0.03, 0.03), c, Vec3::Z, &[[0.050, 0.0], [0.045, 0.03], [0.043, 0.12], [0.0, 0.12]], 32, false);
}

/// The cooling air leaves under the cowl just ahead of the firewall, below a
/// flared lip.
fn cooling_exit(m: &mut Mesh) {
    let (z0, z1) = (-1.70, -1.535);
    let th0 = PI - 0.62;
    let lip = |z: f32, th: f32| -> Vec3 {
        let k = ((z - z0) / (z1 - z0)).clamp(0.0, 1.0);
        let fade = smoothstep(th0, th0 + 0.15, th);
        fuse_pt(z, th) + fuse_n(z, th) * (0.003 + 0.032 * k.powf(1.6) * fade)
    };
    let mut half = Mesh::default();
    half.patch(&WHITE.pat(pat::COWL), 10, 12, false, |u, v| {
        let z = z0 + (z1 - z0) * u;
        let th = th0 + (PI - th0) * v;
        (lip(z, th), [z, th], 0.0)
    });
    // The dark gap under its trailing edge.
    half.patch(&mt(mat::BLACK, 0.012, 0.012, 0.012), 1, 12, true, |u, v| {
        let th = th0 + (PI - th0) * v;
        let p = fuse_pt(z1, th).lerp(lip(z1, th), u);
        (p, [u, v], 0.0)
    });
    m.append(&half.mirror_x());
    m.append(&half);
}

fn fuselage(b: &mut Builder) {
    let mut zs = Vec::new();
    let mut z = NOSE_Z;
    while z < TAIL_Z - 0.005 {
        zs.push(z);
        z += if z < -2.25 { 0.012 } else if z > 4.1 { 0.02 } else { 0.03 };
    }
    zs.push(TAIL_Z);
    for split in [FIREWALL_Z, CANOPY[0], CANOPY[1], CANOPY[1] + 0.1] {
        let k = zs.iter().position(|&z| z > split).unwrap();
        zs[k - 1] = split;
    }
    // Under the canopy the skin stops at the sill: a second row of points at
    // either end of the opening starts there instead of at the top.
    let mut st: Vec<(f32, bool)> = Vec::new();
    for &z in &zs {
        if z == CANOPY[0] {
            st.extend([(z, false), (z, true)]);
        } else if z == CANOPY[1] {
            st.extend([(z, true), (z, false)]);
        } else {
            st.push((z, z > CANOPY[0] && z < CANOPY[1]));
        }
    }
    const NT: usize = 72; // round one side, from the top (or the sill) to the keel
    let mut nrm = Vec::new();
    let rows: Vec<Vec<SP>> = st
        .iter()
        .map(|&(z, open)| {
            let s = sec(z);
            let th0 = if open { fuse_th(z, SILL_Y) } else { 0.0 };
            let mut arc = 0.0;
            let mut prev = sec_pt(&s, th0);
            (0..=NT)
                .map(|k| {
                    let th = th0 + (PI - th0) * k as f32 / NT as f32;
                    let p = sec_pt(&s, th);
                    arc += (p - prev).length();
                    prev = p;
                    nrm.push(fuse_n(z, th));
                    (Vec3::new(p.x, p.y, z), [z, arc], 0.0)
                })
                .collect()
        })
        .collect();
    let mut full = Mesh::default();
    full.grid(&WHITE, &rows, false, false);
    // (The exact normals, but at the blunt ends, where the grid's are better.)
    for (v, n) in full.v.iter_mut().zip(&nrm) {
        if v.pos[2] > -2.33 && v.pos[2] < 3.45 {
            v.nrm = (*n).into();
        }
    }
    let nc = NT + 1;
    let row_of = |z: f32| st.iter().position(|&(q, _)| (q - z).abs() < 1e-6).unwrap();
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
        let mut l = m.mirror_x();
        for v in &mut l.v {
            v.uv[1] = -v.uv[1];
        }
        m.append(&l);
        m
    };
    let (rf, rt) = (row_of(FIREWALL_Z), row_of(CANOPY[1] + 0.1));
    let mut cowl = sub(0, rf, pat::COWL);
    // The engine face behind the spinner, and the two intakes either side of it.
    // (Filling the open front of the cowl, just inside it.)
    let s0 = sec(NOSE_Z + 0.02);
    let face: Vec<Vec3> = (0..48).map(|k| { let p = sec_pt(&s0, -(k as f32) / 48.0 * TAU); Vec3::new((p.x * 0.97).clamp(-0.150, 0.150), s0.mid + (p.y - s0.mid) * 0.97, NOSE_Z + 0.02) }).collect();
    cowl.fan(&mt(mat::BLACK, 0.03, 0.03, 0.03), Vec3::new(0.0, s0.mid, NOSE_Z + 0.02), &face, Vec3::NEG_Z);
    intakes(&mut cowl);
    chin_scoop(&mut cowl);
    cooling_exit(&mut cowl);
    let (ca, cb) = (row_of(CANOPY[0]), row_of(CANOPY[1]));
    let mut cabin = sub(rf, ca, pat::FUSE);
    cabin.append(&sub(ca + 1, cb, pat::FUSE));
    cabin.append(&sub(cb + 1, rt, pat::FUSE));
    let mut tailcone = sub(rt, st.len() - 1, pat::FUSE);
    let s = sec(TAIL_Z);
    let ring: Vec<Vec3> = (0..48).map(|k| { let p = sec_pt(&s, k as f32 / 48.0 * TAU); Vec3::new(p.x, p.y, TAIL_Z) }).collect();
    tailcone.fan(&WHITE.pat(pat::FUSE), Vec3::new(0.0, s.mid, TAIL_Z + 0.004), &ring, Vec3::Z);

    // Cowling fasteners along the split line.
    for sx in [-1.0f32, 1.0] {
        let mut z = -2.25;
        while z < FIREWALL_Z - 0.05 {
            let (p, n) = on_side(z, -0.12, sx, 0.0005);
            cowl.screw(&SCREW_STEEL, p, n, 0.006, z * 13.0 + sx);
            z += 0.11;
        }
    }
    wing_fillets(&mut cabin);
    // The main tank's filler on the left side, in its scupper, with its placard.
    let (p, n) = on_side(0.16, -0.27, -1.0, 0.0);
    cabin.lathe(&PAINT_WHITE, p, n, &[[0.044, -0.002], [0.044, 0.003], [0.036, 0.005], [0.034, 0.010], [0.028, 0.013], [0.0, 0.014]], 28, false);
    cabin.rbox(&PAINT_WHITE, p + n * 0.016, Vec3::new(0.004, 0.004, 0.026), 0.002, Quat::IDENTITY);
    let (p, _) = on_side(0.16, -0.345, -1.0, 0.0008);
    cabin.rbox(&mt(mat::PAINT, 0.42, 0.02, 0.015), p, Vec3::new(0.0008, 0.009, 0.034), 0.0004, Quat::IDENTITY);
    // The boarding step behind each wing root's trailing edge.
    for sx in [-1.0f32, 1.0] {
        let (p, n) = on_side(0.86, -0.52, sx, 0.0);
        let foot = Vec3::new(sx * 0.66, -0.78, 0.90);
        cabin.lathe(&PAINT_WHITE, p, n, &[[0.032, -0.004], [0.032, 0.004], [0.024, 0.008], [0.0, 0.008]], 14, false);
        cabin.tube(&PAINT_WHITE, &[p, p + n * 0.05 + Vec3::new(0.0, -0.04, 0.0), foot], &|_| 0.011, 10, true);
        cabin.rbox(&mt(mat::BLACK, 0.03, 0.03, 0.03).pat(pat::NONSLIP), foot + Vec3::new(sx * 0.02, 0.008, 0.0), Vec3::new(0.055, 0.007, 0.045), 0.004, Quat::IDENTITY);
    }
    // The tow release under the tail cone (it tows gliders).
    let s = sec(3.0);
    let p = Vec3::new(0.0, s.bot - 0.004, 3.0);
    tailcone.rbox(&mt(mat::SATIN, 0.05, 0.05, 0.055), p + Vec3::new(0.0, -0.016, 0.0), Vec3::new(0.018, 0.016, 0.045), 0.005, Quat::IDENTITY);
    let ring: Vec<Vec3> = (0..=16).map(|k| { let a = k as f32 / 16.0 * TAU; p + Vec3::new(0.0, -0.045 - 0.016 * a.cos(), 0.05 + 0.016 * a.sin()) }).collect();
    tailcone.tube(&STEEL, &ring, &|_| 0.004, 6, false);
    // Tie-down ring under the tail, the beacon on the spine behind the canopy.
    let s = sec(3.35);
    let p = Vec3::new(0.0, s.bot - 0.005, 3.35);
    let ring: Vec<Vec3> = (0..=16).map(|k| { let a = k as f32 / 16.0 * TAU; p + Vec3::new(0.0, -0.03 - 0.03 * a.cos(), 0.03 * a.sin()) }).collect();
    tailcone.tube(&STEEL, &ring, &|_| 0.005, 6, false);
    // The cabin air extractor on the spine, the beacon behind it.
    let hump = |z: f32, a: f32| -> Vec3 {
        let k = (z - 0.98) / 0.36;
        let h = 0.040 * (1.0 - (1.0 - (k / 0.35).min(1.0)).powi(2)).max(0.0).sqrt() * (1.0 - 0.25 * smoothstep(0.35, 1.0, k));
        let w = 0.075 * (0.35 + 0.65 * smoothstep(0.0, 0.4, k));
        let (th, y) = (a * 0.5 * PI, sec(z).top);
        Vec3::new(w * th.sin(), y - 0.006 + (h + 0.004) * th.cos().max(0.0).powf(0.7), z)
    };
    tailcone.patch(&WHITE.pat(pat::FUSE), 20, 18, false, |u, v| (hump(0.98 + 0.36 * u, v * 2.0 - 1.0), [0.9, v], 0.0));
    let mouth: Vec<Vec3> = (0..=18).map(|k| hump(1.34, k as f32 / 9.0 - 1.0) - Vec3::Z * 0.002).collect();
    tailcone.fan(&mt(mat::BLACK, 0.012, 0.012, 0.012), Vec3::new(0.0, sec(1.34).top, 1.338), &mouth, Vec3::Z);
    let s = sec(1.46);
    let top = Vec3::new(0.0, s.top - 0.002, 1.46);
    tailcone.lathe(&BLACK, top, Vec3::Y, &[[0.022, 0.0], [0.022, 0.01], [0.0, 0.01]], 16, false);
    tailcone.lathe(&mt(mat::LAMP, 0.9, 0.06, 0.03).x(lamp::BEACON), top + Vec3::Y * 0.01, Vec3::Y, &[[0.018, 0.0], [0.018, 0.012], [0.013, 0.026], [0.0, 0.03]], 16, true);
    // The com aerial, a white swept glass-fibre blade on the spine, on its
    // foot; the transponder's under the belly.
    let foil = Foil {
        at: Box::new(|h: f32| {
            let t = h / 0.36;
            let mut c = 0.115 - 0.065 * t;
            let mut tf = 1.0;
            if t > 0.94 {
                let u = ((t - 0.94) / 0.06).min(1.0);
                tf = (1.0 - u * u).max(0.03).sqrt();
                c *= 0.7 + 0.3 * tf;
            }
            Sect { le: Vec3::new(0.0, sec(1.86).top - 0.012 + h, 1.80 + 0.62 * h), c, cdir: Vec3::Z, up: Vec3::X, tf }
        }),
        t: 0.16,
        camber: 0.0,
    };
    foil.skin(&mut tailcone, &PAINT_WHITE, 0.0, 0.36, 24, &|_| 0.0, &|_| 1.0, 10, false);
    let ft = Vec3::new(0.0, sec(1.86).top + 0.001, 1.86);
    tailcone.rbox(&PAINT_WHITE, ft, Vec3::new(0.019, 0.005, 0.082), 0.004, Quat::from_rotation_x(0.17));
    // The outside air thermometer's stem on the canopy's roof is in cabin.rs.
    let s = sec(0.3);
    let p = Vec3::new(0.0, s.bot, 0.3);
    let blade = [Vec2::new(-0.03, 0.0), Vec2::new(0.035, 0.0), Vec2::new(0.02, -0.085), Vec2::new(0.0, -0.09)];
    cabin.slab(&BLACK, &blade, &[], p + Vec3::X * 0.003, Vec3::Z, Vec3::Y, 0.006);

    b.fixed("cowling", G_ENGINE, cowl);
    b.fixed("cabin skin", G_FUSE, cabin);
    let t = b.fixed("tail cone", G_TAIL, tailcone);
    b.role(t, Role::TailCone);
}

// ---------------------------------------------------------------- wings

/// Half span, and where the flat centre section ends and the outer panels'
/// dihedral begins.
/// (Measured along the panels: the tip is 4.36 m out, the span 8.72 m.)
pub const SPAN: f32 = 4.41;
/// The flat centre section's half span: the outer panels start outboard of the main wheels.
pub const KINK: f32 = 2.63;
/// 14 degrees of dihedral on the outer panels.
const DIH: f32 = 0.2493;
pub const FLAP: [f32; 2] = [0.60, 2.55];
pub const AILERON: [f32; 2] = [2.72, 4.22];
/// The flaps' chord: narrow plain flaps along the centre section's trailing edge.
const FLAP_C: f32 = 0.27;
/// The span the wing tank in each wing fills (the main tank is in the fuselage).
pub const TANK: [f32; 2] = [0.60, 1.60];
/// Leading edge and chord at the root, height of the chord plane.
const ROOT_LE: f32 = -1.00;
const ROOT_C: f32 = 1.71;
const ROOT_Y: f32 = -0.66;

/// Right wing section at span station xs (the outer panel's stations run
/// along its own dihedral, as the planform is laid out).
pub fn wing_sect(xs: f32) -> Sect {
    let out = (xs - KINK).max(0.0);
    let t = out / (SPAN - KINK);
    // The outer panels taper at both edges. Inboard, the leading edge runs
    // forward into the root fillet beside the cowl (as thick as the wing:
    // the fillet is a flat glove, not a deeper wing).
    let glove = 0.42 * (1.0 - ((xs - 0.56) / 0.78).clamp(0.0, 1.0)).powf(1.15);
    let mut le = ROOT_LE + 0.29 * t - glove;
    let mut c = ROOT_C - 0.78 * t + glove;
    let mut tf = (1.0 - 0.10 * t) * (ROOT_C - 0.78 * t) / c;
    if xs > SPAN - 0.18 {
        let u = ((xs - (SPAN - 0.18)) / 0.18).min(1.0);
        let k = 1.0 - (1.0 - u * u).max(0.0).sqrt();
        le += c * 0.35 * k;
        c -= c * 0.45 * k;
        tf *= (1.0 - u * u).max(0.0).sqrt();
    }
    let y = ROOT_Y + out * DIH.sin();
    let x = KINK.min(xs) + out * DIH.cos();
    let inc = (3.0 - 2.0 * t).to_radians();
    let d = if xs > KINK { DIH } else { 0.0 };
    let up = Vec3::new(-d.sin(), d.cos() * inc.cos(), inc.sin()).normalize();
    Sect { le: Vec3::new(x, y, le), c, cdir: Vec3::new(0.0, -inc.sin(), inc.cos()), up, tf }
}
/// The flap hinge as a fraction of the chord at span station s.
fn flap_x(s: f32) -> f32 {
    1.0 - FLAP_C / wing_sect(s).c
}
/// The section as drawn: `wing_sect` (which the flight code reads) but for the
/// tip, which is cut nearly square, only its leading corner rounded.
fn drawn_sect(xs: f32) -> Sect {
    let mut k = wing_sect(xs.min(SPAN - 0.181));
    if xs > SPAN - 0.181 {
        let a = wing_sect(SPAN - 0.30);
        let b = wing_sect(SPAN - 0.20);
        let f = (xs - (SPAN - 0.30)) / 0.10;
        k = Sect { le: a.le + (b.le - a.le) * f, c: a.c + (b.c - a.c) * f, cdir: b.cdir, up: b.up, tf: a.tf + (b.tf - a.tf) * f };
        let round = |w: f32| { let u = ((xs - (SPAN - w)) / w).clamp(0.0, 1.0); (1.0 - u * u).max(0.0).sqrt() };
        let d = 0.10 * (1.0 - round(0.18));
        let e = 0.018 * (1.0 - round(0.04));
        k.le.z += d;
        k.c -= d + e;
        k.tf *= round(0.045);
    }
    k
}
pub fn wing_foil() -> Foil {
    Foil { at: Box::new(drawn_sect), t: 0.15, camber: 0.02 }
}
/// The fillets where the wing meets the fuselage's sides: a rolled strip
/// round the leading edge and back along the top, screwed to the fuselage.
fn wing_fillets(m: &mut Mesh) {
    let f = wing_foil();
    let at = |t: f32| -> (f32, f32) {
        // t from the top's trailing edge round the nose to a little way underneath.
        let a = 1.0 - t * 1.28;
        if a >= 0.0 { (1.0, 0.95 * a * a) } else { (-1.0, a * a) }
    };
    let row = |t: f32| -> (Vec3, Vec3, Vec3) {
        let (side, xc) = at(t);
        // (Running out to nothing at the trailing edge and under the nose.)
        let r = 0.058 * smoothstep(0.96, 0.55, xc).max(0.12) * smoothstep(1.0, 0.74, t).max(0.03);
        let (p0, n) = foil_frame(&f, 0.60, xc.max(0.0006), side);
        let q = p0 + n * r;
        let y = q.y.max(-0.61);
        let x = on_side(q.z, y, 1.0, 0.0).0.x;
        let k = f.pt(x.max(0.56), xc, side, -1.0);
        let (w, wn) = foil_frame(&f, x + r, xc.max(0.0006), side);
        (Vec3::new(x + 0.001, q.y, q.z), k, w + wn * 0.0012)
    };
    let mut h = Mesh::default();
    h.patch(&WHITE.pat(pat::FUSE), 90, 8, false, |u, v| {
        let (a, k, b) = row(u);
        (a * ((1.0 - v) * (1.0 - v)) + k * (2.0 * v * (1.0 - v)) + b * (v * v), [-0.5, 0.3], 0.0)
    });
    // (Which way round the grid's normals came out: they face out and up.)
    if h.v[9 * 30 + 4].nrm[1] < 0.0 {
        for v in &mut h.v {
            v.nrm = v.nrm.map(|n| -n);
        }
        for t in h.i.chunks_mut(3) {
            t.swap(1, 2);
        }
    }
    for k in 0..26 {
        let (a, _, _) = row(0.06 + 0.90 * k as f32 / 25.0);
        h.screw(&SCREW_PAINT, a + Vec3::X * 0.0015, Vec3::X, 0.0045, k as f32);
    }
    m.append(&h.mirror_x());
    m.append(&h);
}
/// Point and outward normal on a foil.
pub fn foil_frame(f: &Foil, s: f32, xc: f32, side: f32) -> (Vec3, Vec3) {
    let p = f.pt(s, xc, side, -1.0);
    let ds = f.pt(s + 0.002, xc, side, -1.0) - f.pt(s - 0.002, xc, side, -1.0);
    let dx = f.pt(s, xc + 0.002, side, -1.0) - f.pt(s, (xc - 0.002).max(0.0), side, -1.0);
    let n = (dx.cross(ds) * side).normalize();
    (p, n)
}

fn wings(b: &mut Builder) {
    let f = wing_foil();
    let skin = WHITE.pat(pat::WING);
    let ctrl = WHITE.pat(pat::CTRL);
    let mut w = Mesh::default();
    let one = |_: f32| 1.0;
    let zero = |_: f32| 0.0;
    // Hinge lines: flaps at 75% of the chord, ailerons at 76%.
    let fh = |s: f32| flap_x(s);
    let ah = |_: f32| 0.76;
    f.skin(&mut w, &skin, 0.0, FLAP[0], 6, &zero, &one, 28, false);
    f.skin(&mut w, &skin, FLAP[0], FLAP[1], 16, &zero, &fh, 28, false);
    f.skin(&mut w, &skin, FLAP[1], AILERON[0], 8, &zero, &one, 28, false);
    f.skin(&mut w, &skin, AILERON[0], AILERON[1], 22, &zero, &ah, 28, false);
    f.skin(&mut w, &skin, AILERON[1], SPAN - 0.05, 6, &zero, &one, 28, false);
    f.skin(&mut w, &skin, SPAN - 0.05, SPAN, 14, &zero, &one, 28, false);
    // Behind the hinge lines the wing is closed with painted ply; its skins run
    // on over the noses of the flap and aileron, leaving a narrow gap.
    let shut = mt(mat::PAINT, 0.50, 0.50, 0.48);
    for (s0, s1, flap) in [(FLAP[0], FLAP[1], true), (AILERON[0], AILERON[1], false)] {
        for (side, reach) in [(1.0f32, 0.030f32), (-1.0, 0.012)] {
            w.patch(&skin, 20, 3, side < 0.0, |u, v| {
                let s = s0 + (s1 - s0) * u;
                let c = drawn_sect(s).c;
                let xc = if flap { flap_x(s) } else { 0.76 } + reach * v / c;
                (f.pt(s, xc, side, -1.0), [s, side * xc * c], 0.0)
            });
        }
    }
    f.web(&mut w, &shut, FLAP[0], FLAP[1], 10, &fh);
    f.web(&mut w, &shut, AILERON[0], AILERON[1], 12, &ah);
    f.cap(&mut w, &shut, FLAP[0], flap_x(FLAP[0]), 1.0, false);
    f.cap(&mut w, &shut, FLAP[1], flap_x(FLAP[1]), 1.0, false);
    f.cap(&mut w, &shut, AILERON[0], 0.76, 1.0, false);
    f.cap(&mut w, &shut, AILERON[1], 0.76, 1.0, false);
    // Fuel filler on the centre section, inspection plates under the wing.
    let (p, n) = foil_frame(&f, 1.2, 0.30, 1.0);
    w.lathe(&ALU, p, n, &[[0.045, -0.002], [0.045, 0.002], [0.038, 0.004], [0.0, 0.004]], 24, false);
    for &(s, xc) in &[(0.9f32, 0.40f32), (3.1, 0.40), (3.8, 0.38)] {
        let (p, n) = foil_frame(&f, s, xc, -1.0);
        inspection_plate(&mut w, p + n * 0.0012, n, Vec3::Z, 0.05, 6);
    }
    // Hinge brackets under the flaps and ailerons.
    let bracket = |w: &mut Mesh, s: f32, xc: f32| {
        let (p, n) = foil_frame(&f, s, xc, -1.0);
        let rot = Quat::from_rotation_arc(Vec3::Y, n);
        w.rbox(&PAINT_WHITE, p + n * 0.012, Vec3::new(0.0035, 0.016, 0.03), 0.002, rot);
        w.bolt(&STEEL, p + n * 0.02 + rot * Vec3::X * 0.0035, rot * Vec3::X, 0.003);
    };
    for s in [0.9f32, 1.6, 2.3] {
        bracket(&mut w, s, flap_x(s));
    }
    for s in [2.95f32, 3.55, 4.1] {
        bracket(&mut w, s, 0.76);
    }
    // The fairing strip over the joint where the outer panel meets the centre section.
    {
        let strip = WHITE.pat(pat::WING);
        let mut ring = Vec::new();
        for k in 0..=40 {
            let t = k as f32 / 40.0;
            let (side, xc) = if t < 0.5 { (1.0, 0.97 * (1.0 - 2.0 * t).powi(2)) } else { (-1.0, 0.97 * (2.0 * t - 1.0).powi(2)) };
            let (p, n) = foil_frame(&f, KINK, xc.max(0.002), side);
            ring.push(p + n * 0.0015);
        }
        w.tube(&strip, &ring, &|_| 0.004, 6, true);
    }
    // Fuel drain under the wing tank.
    let (p, n) = foil_frame(&f, 1.1, 0.45, -1.0);
    w.lathe(&ALU, p, n, &[[0.008, -0.002], [0.008, 0.006], [0.004, 0.009], [0.004, 0.016], [0.0, 0.016]], 10, false);
    // Nav light and strobe on the tip.
    let (p, _) = foil_frame(&f, SPAN - 0.006, 0.06, 0.0);
    w.lathe(&mt(mat::LAMP, 0.9, 0.9, 0.9).x(lamp::STROBE), p + Vec3::new(0.0, 0.0, 0.05), Vec3::X, &[[0.015, 0.0], [0.015, 0.014], [0.011, 0.028], [0.0, 0.032]], 14, true);
    w.lathe(&mt(mat::LAMP, 0.1, 0.9, 0.2).x(lamp::NAV_GREEN), p + Vec3::new(0.0, 0.0, -0.01), Vec3::new(0.6, 0.0, -0.8), &[[0.019, 0.0], [0.019, 0.011], [0.012, 0.026], [0.0, 0.03]], 16, true);
    // The landing light and the pitot, under the left wing (built on the right, moved).
    let mut left_extra = Mesh::default();
    // The two landing and taxi lamps side by side in the leading edge, a
    // little inboard of the dihedral break, under one clear cover: here the
    // bright housing following the nose, the lamps' faces in it, its frame.
    let nose = |s: f32, a: f32, off: f32| -> Vec3 {
        let c = drawn_sect(s).c;
        let xc = (a.abs() / (0.2227 * c)).powi(2).max(1e-5);
        let (p, n) = foil_frame(&f, s, xc, if a < 0.0 { -1.0 } else { 1.0 });
        p + n * off
    };
    let (s0, s1, ah) = (2.17f32, 2.45f32, 0.054f32);
    left_extra.patch(&mt(mat::STEEL, 0.30, 0.31, 0.33).x(1.0), 16, 16, false, |u, v| (nose(s0 + (s1 - s0) * u, ah * (1.0 - 2.0 * v), 0.0014), [u, v], 0.0));
    for sc in [2.245f32, 2.375] {
        left_extra.patch(&mt(mat::LAMP, 0.95, 0.92, 0.85).x(lamp::LANDING), 28, 6, false, |u, v| {
            let a = u * TAU;
            (nose(sc + 0.046 * v * a.cos(), 0.046 * v * a.sin(), 0.0026), [v * a.cos(), v * a.sin()], 0.0)
        });
        let ring: Vec<Vec3> = (0..=28).map(|k| { let a = k as f32 / 28.0 * TAU; nose(sc + 0.049 * a.cos(), 0.049 * a.sin(), 0.002) }).collect();
        left_extra.tube(&CHROME, &ring, &|_| 0.0026, 6, false);
    }
    let mut frame: Vec<Vec3> = Vec::new();
    for k in 0..=12 { frame.push(nose(s0, ah - 2.0 * ah * k as f32 / 12.0, 0.001)); }
    for k in 1..=8 { frame.push(nose(s0 + (s1 - s0) * k as f32 / 8.0, -ah, 0.001)); }
    for k in 1..=12 { frame.push(nose(s1, -ah + 2.0 * ah * k as f32 / 12.0, 0.001)); }
    for k in 1..=8 { frame.push(nose(s1 + (s0 - s1) * k as f32 / 8.0, ah, 0.001)); }
    left_extra.tube(&BLACK, &frame, &|_| 0.0026, 6, false);
    // The stall warning vane in the leading edge.
    let (p, n) = foil_frame(&f, 0.95, 0.012, -1.0);
    let fwd = (Vec3::NEG_Z - n * Vec3::NEG_Z.dot(n)).normalize();
    let rot = Quat::from_mat3(&glam::Mat3::from_cols(Vec3::X, n, -fwd));
    left_extra.rbox(&ALU, p + n * 0.0008, Vec3::new(0.022, 0.0008, 0.016), 0.0006, rot);
    left_extra.rbox(&ALU, p + n * 0.003 + fwd * 0.012, Vec3::new(0.008, 0.0006, 0.009), 0.0004, rot);
    let (p, n) = foil_frame(&f, 3.2, 0.2, -1.0);
    let bend = p + n * 0.09;
    left_extra.tube(&STEEL, &[p, bend, bend - Vec3::Z * 0.17], &|t| if t > 0.9 { 0.006 } else { 0.0075 }, 10, true);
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
    let mut s = 0.45;
    while s < SPAN - 0.15 {
        let to = if (FLAP[0]..FLAP[1]).contains(&s) { flap_x(s) - 0.02 } else if (AILERON[0]..AILERON[1]).contains(&s) { 0.74 } else { 0.97 };
        ribs.push((s, 0.03, to));
        s += 0.29;
    }
    structure(&f, &mut ws, 0.4, SPAN - 0.1, &[0.25, 0.62], &ribs);
    let l = b.fixed("left wing structure", G_LWING, ws.mirror_x());
    let r = b.fixed("right wing structure", G_RWING, ws);
    b.role(l, Role::WingStructure(0)).role(r, Role::WingStructure(1));

    // Flaps: plain flaps on the centre section, hinged at their nose, down to 60°.
    let mut fl = Mesh::default();
    let fx = |s: f32| flap_x(s) + 0.005;
    f.skin(&mut fl, &ctrl, FLAP[0] + 0.01, FLAP[1] - 0.01, 24, &fx, &one, 14, true);
    f.cap(&mut fl, &ctrl, FLAP[0] + 0.01, fx(FLAP[0] + 0.01), 1.0, true);
    f.cap(&mut fl, &ctrl, FLAP[1] - 0.01, fx(FLAP[1] - 0.01), 1.0, true);
    let axis = (f.pt(FLAP[1], fx(FLAP[1]) + 0.005, 0.0, -1.0) - f.pt(FLAP[0], fx(FLAP[0]) + 0.005, 0.0, -1.0)).normalize();
    let mid = (FLAP[0] + FLAP[1]) * 0.5;
    let pivot = f.pt(mid, fx(mid) + 0.005, 0.0, -1.0);
    let (l, r) = b.pair(["left flap", "right flap"], [G_LWING, G_RWING], fl, |_| Anim::hinge(Drive::new(Input::Flaps, 60f32.to_radians())), pivot, axis, [None, None]);
    b.role(l, Role::Flap(0)).role(r, Role::Flap(1));

    // Ailerons, on the outer panels (their hinge follows the dihedral).
    let mut al = Mesh::default();
    f.skin(&mut al, &ctrl, AILERON[0] + 0.01, AILERON[1] - 0.01, 20, &|_| 0.765, &one, 14, true);
    f.cap(&mut al, &ctrl, AILERON[0] + 0.01, 0.765, 1.0, true);
    f.cap(&mut al, &ctrl, AILERON[1] - 0.01, 0.765, 1.0, true);
    let axis = (f.pt(AILERON[1], 0.77, 0.0, -1.0) - f.pt(AILERON[0], 0.77, 0.0, -1.0)).normalize();
    let pivot = f.pt((AILERON[0] + AILERON[1]) * 0.5, 0.77, 0.0, -1.0);
    let (l, r) = b.pair(["left aileron", "right aileron"], [G_LWING, G_RWING], al, |s| Anim::hinge(Drive::new(Input::Aileron(s), 0.35)), pivot, axis, [None, None]);
    b.role(l, Role::Aileron(0)).role(r, Role::Aileron(1));
}

// ---------------------------------------------------------------- tail

/// The all-moving tailplane: half span, root and tip chords, its pivot.
const STAB_HALF: f32 = 1.60;
const STAB_Y: f32 = 0.0;
const STAB_PIVOT_Z: f32 = 3.10;
/// The anti-servo tab's hinge line, and where it stops either side of the fuselage.
const TAB_Z: f32 = 3.62;
const TAB_IN: f32 = 0.12;

/// The fin's root (inside the spine) and its height above it; the rudder's
/// bottom edge, level with the bottom of the tail cone.
const FIN_ROOT: f32 = 0.05;
const FIN_H: f32 = 0.95;
const RUDDER_BOT: f32 = -0.45;
/// The rudder's hinge line at height y: the tail cone's end post, leaning back.
fn rudder_hinge(y: f32) -> f32 {
    3.56 + (y + 0.57) * 0.144
}

fn tail(b: &mut Builder) {
    let stab = Foil {
        at: Box::new(|s: f32| {
            let a = s.abs();
            let mut le = 2.90 + a / STAB_HALF * 0.06;
            let te = 3.78 - a / STAB_HALF * 0.04;
            let mut c = te - le;
            let mut tf = 1.0;
            if a > STAB_HALF - 0.1 {
                let u = ((a - (STAB_HALF - 0.1)) / 0.1).min(1.0);
                let k = 1.0 - (1.0 - u * u).max(0.0).sqrt();
                le += c * 0.25 * k;
                c -= c * 0.25 * k;
                tf = (1.0 - u * u).max(0.0).sqrt();
            }
            Sect { le: Vec3::new(s, STAB_Y, le), c, cdir: Vec3::Z, up: Vec3::Y, tf }
        }),
        t: 0.10,
        camber: 0.0,
    };
    let tailc = WHITE.pat(pat::TAIL);
    let ctrl = WHITE.pat(pat::CTRL);
    // The stabilator: the whole surface turns about its pivot, with the
    // anti-servo tab across its trailing edge.
    let mut st = Mesh::default();
    // The tab's hinge runs straight across (the trailing edge is swept forward).
    let tab_x = |s: f32| {
        let k = (stab.at)(s);
        ((TAB_Z - k.le.z) / k.c).clamp(0.0, 0.95)
    };
    let one = |_: f32| 1.0;
    stab.skin(&mut st, &ctrl, -STAB_HALF, -TAB_IN, 26, &|_| 0.0, &tab_x, 22, false);
    // (Between the tabs it stops short of the rudder's hinge.)
    stab.skin(&mut st, &ctrl, -TAB_IN, TAB_IN, 6, &|_| 0.0, &tab_x, 22, false);
    stab.skin(&mut st, &ctrl, TAB_IN, STAB_HALF, 26, &|_| 0.0, &tab_x, 22, false);
    for (a, b) in [(-STAB_HALF + 0.12, -TAB_IN), (-TAB_IN, TAB_IN), (TAB_IN, STAB_HALF - 0.12)] {
        stab.web(&mut st, &PRIMER, a, b, 10, &tab_x);
    }
    for s in [-STAB_HALF, STAB_HALF] {
        stab.cap(&mut st, &ctrl, s, 0.0, 1.0, false);
    }
    // (Outboard of the tab the stabilator runs on to its trailing edge.)
    stab.skin(&mut st, &ctrl, -STAB_HALF, -STAB_HALF + 0.12, 4, &tab_x, &one, 8, true);
    stab.skin(&mut st, &ctrl, STAB_HALF - 0.12, STAB_HALF, 4, &tab_x, &one, 8, true);
    for s in [-TAB_IN, TAB_IN] {
        stab.cap(&mut st, &ctrl, s, tab_x(s), 1.0, false);
    }
    // The anti-servo tab: it moves the same way as the trailing edge, and the
    // trim sets it.
    let mut tab = Mesh::default();
    let tx = |s: f32| tab_x(s) + 0.006;
    for (a, b) in [(-STAB_HALF + 0.125, -TAB_IN - 0.005), (TAB_IN + 0.005, STAB_HALF - 0.125)] {
        stab.skin(&mut tab, &ctrl, a, b, 18, &tx, &one, 10, true);
        stab.cap(&mut tab, &ctrl, a, tx(a), 1.0, true);
        stab.cap(&mut tab, &ctrl, b, tx(b), 1.0, true);
        // Its control horn and push rod fitting, under the inboard end.
        let s = if a < 0.0 { b - 0.06 } else { a + 0.06 };
        let p = stab.pt(s, tx(s) + 0.03, -1.0, -1.0);
        tab.rbox(&PAINT_WHITE, p + Vec3::new(0.0, -0.018, -0.005), Vec3::new(0.003, 0.02, 0.018), 0.002, Quat::IDENTITY);
    }
    // Its torque tube through the fuselage, and the hinge fittings.
    st.tube(&STEEL, &[Vec3::new(-0.2, STAB_Y, STAB_PIVOT_Z), Vec3::new(0.2, STAB_Y, STAB_PIVOT_Z)], &|_| 0.02, 12, true);
    let k = b.add("stabilator", G_TAIL, st, Anim::hinge2(Drive::new(Input::Elevator, -0.30), Drive::new(Input::Trim, -0.4).offset(0.02)), Vec3::new(0.0, STAB_Y, STAB_PIVOT_Z), Vec3::X, None);
    b.role(k, Role::Elevator);
    b.add("anti-servo tab", G_TAIL, tab, Anim::hinge2(Drive::new(Input::Elevator, -0.25), Drive::new(Input::Trim, 0.35)), Vec3::new(0.0, STAB_Y, TAB_Z), Vec3::X, Some(k));

    // Fin, swept back out of a long fillet in the spine, and the rudder
    // behind it, from the fin's top right down to the bottom of the tail cone.
    let fin = Foil {
        at: Box::new(|s: f32| {
            let y = FIN_ROOT + s;
            let fillet = 0.42 * (1.0 - smoothstep(0.0, 0.28, s.max(0.0))).powi(2);
            let mut le = (2.82 + (y - 0.11) * 1.118).min(rudder_hinge(y) - 0.06) - fillet;
            let te = 4.00 + (y + 0.57) * 0.118;
            let mut c = te - le;
            let mut tf = 1.0;
            if s > FIN_H - 0.06 {
                let v = ((s - (FIN_H - 0.06)) / 0.06).min(1.0);
                let k = 1.0 - (1.0 - v * v).max(0.0).sqrt();
                le += c * 0.06 * k;
                c -= c * 0.06 * k;
                tf = (1.0 - v * v).max(0.05).sqrt();
            }
            Sect { le: Vec3::new(0.0, y, le), c, cdir: Vec3::Z, up: Vec3::X, tf }
        }),
        t: 0.10,
        camber: 0.0,
    };
    let rh = |s: f32| {
        let k = (fin.at)(s);
        (rudder_hinge(FIN_ROOT + s) - k.le.z) / k.c
    };
    let mut m = Mesh::default();
    fin.skin(&mut m, &tailc, 0.0, FIN_H, 30, &|_| 0.0, &|s| rh(s) - 0.004, 22, false);
    fin.web(&mut m, &PRIMER, 0.0, FIN_H, 16, &|s| rh(s) - 0.004);
    let bot = RUDDER_BOT - FIN_ROOT;
    let mut ru = Mesh::default();
    fin.skin(&mut ru, &ctrl, bot, FIN_H - 0.01, 40, &|s| rh(s) + 0.004, &|_| 1.0, 12, true);
    fin.cap(&mut ru, &ctrl, bot, rh(bot) + 0.004, 1.0, true);
    // The white tail light on the rudder's trailing edge, low down.
    let ly = -0.36;
    let lz = (fin.at)(ly - FIN_ROOT);
    ru.lathe(&mt(mat::LAMP, 0.95, 0.95, 0.95).x(lamp::TAIL), Vec3::new(0.0, ly, lz.le.z + lz.c + 0.002), Vec3::Z, &[[0.012, 0.0], [0.012, 0.01], [0.0, 0.016]], 12, true);
    let rax = Vec3::new(0.0, 1.53, 0.22).normalize();
    let mut ts = Mesh::default();
    structure(&stab, &mut ts, -1.5, 1.5, &[0.22, 0.6], &[(-1.1, 0.03, 0.9), (-0.6, 0.03, 0.9), (0.6, 0.03, 0.9), (1.1, 0.03, 0.9)]);
    structure(&fin, &mut ts, 0.05, FIN_H - 0.05, &[0.3, 0.55], &[(0.3, 0.03, 0.62), (0.6, 0.03, 0.62)]);
    let k = b.fixed("tail structure", G_TAIL, ts);
    b.role(k, Role::TailStructure);
    let k = b.fixed("fin", G_TAIL, m);
    b.role(k, Role::Stab);
    let k = b.add("rudder", G_TAIL, ru, Anim::hinge(Drive::new(Input::Rudder, 0.45)), Vec3::new(0.0, FIN_ROOT, rudder_hinge(FIN_ROOT)), rax, None);
    b.role(k, Role::Rudder);
}

// ---------------------------------------------------------------- engine, propeller

/// A polyline rounded into a curve through its points (Catmull-Rom), `n` steps a segment.
fn smooth_path(p: &[Vec3], n: usize) -> Vec<Vec3> {
    let at = |i: isize| p[i.clamp(0, p.len() as isize - 1) as usize];
    let mut out = vec![p[0]];
    for i in 0..p.len() as isize - 1 {
        let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        for k in 1..=n {
            let t = k as f32 / n as f32;
            out.push((b * 2.0 + (c - a) * t + (a * 2.0 - b * 5.0 + c * 4.0 - d) * t * t + (b * 3.0 - a - c * 3.0 + d) * t * t * t) * 0.5);
        }
    }
    out
}

fn engine(b: &mut Builder) {
    let mut m = Mesh::default();
    // The exhaust: a pipe from either side of the engine out of the cowl's
    // outlet into the silencer slung lengthways under the belly, and its bent
    // tail pipe. (Scaled from photographs of /180s, ±3 cm.)
    let pipe = mt(mat::EXHAUST, 0.10, 0.07, 0.055);
    let clamp = mt(mat::STEEL, 0.30, 0.27, 0.24).x(2.0);
    let ax = -0.05f32;
    let (ya, yb) = (-0.825f32, -0.815f32);
    for sx in [-1.0f32, 1.0] {
        let pts = [Vec3::new(0.17 * sx, -0.50, -1.74), Vec3::new(0.17 * sx, -0.60, -1.66), Vec3::new(0.165 * sx, -0.68, -1.585), Vec3::new(ax + 0.10 * (sx - ax), -0.755, -1.51), Vec3::new(ax + 0.04 * sx, -0.805, -1.455), Vec3::new(ax + 0.02 * sx, ya, -1.36)];
        m.tube(&pipe, &smooth_path(&pts, 6), &|_| 0.0235, 16, false);
        let d = (pts[3] - pts[2]).normalize();
        m.lathe(&clamp, pts[2].lerp(pts[3], 0.5) - d * 0.012, d, &[[0.024, 0.0], [0.031, 0.002], [0.031, 0.022], [0.024, 0.024]], 18, false);
    }
    let (za, zb) = (-1.37f32, -0.70f32);
    let dir = Vec3::new(0.0, yb - ya, zb - za).normalize();
    let l = zb - za;
    m.lathe(&pipe, Vec3::new(ax, ya, za), dir, &[[0.030, -0.03], [0.034, 0.0], [0.050, 0.018], [0.064, 0.038], [0.068, 0.045], [0.0665, 0.052], [0.0665, l * 0.5 - 0.006], [0.0685, l * 0.5], [0.0665, l * 0.5 + 0.006], [0.0665, l - 0.052], [0.068, l - 0.045], [0.064, l - 0.038], [0.045, l - 0.012], [0.029, l]], 40, true);
    for t in [0.17f32, 0.80] {
        // Its straps and the hangers up to the belly.
        let c = Vec3::new(ax, ya + (yb - ya) * t, za + l * t);
        m.lathe(&clamp, c, dir, &[[0.066, 0.0], [0.070, 0.0], [0.070, 0.020], [0.066, 0.020]], 40, false);
        for sx in [-1.0f32, 1.0] {
            m.rbox(&clamp, c + Vec3::new(sx * 0.045, 0.085, 0.010), Vec3::new(0.0015, 0.040, 0.010), 0.001, Quat::from_rotation_z(sx * 0.25));
        }
        m.bolt(&STEEL, c + Vec3::new(0.071, 0.0, 0.010), Vec3::X, 0.004);
    }
    let end = smooth_path(&[Vec3::new(ax, yb, zb - 0.01), Vec3::new(ax, yb - 0.002, zb + 0.06), Vec3::new(ax - 0.01, yb - 0.022, zb + 0.13), Vec3::new(ax - 0.02, yb - 0.065, zb + 0.215)], 6);
    m.tube(&pipe, &end, &|_| 0.0285, 18, false);
    let (e1, e0) = (end[end.len() - 1], end[end.len() - 4]);
    m.tube(&mt(mat::BLACK, 0.008, 0.008, 0.008), &[e0, e1 - (e1 - e0) * 0.05], &|_| 0.0270, 18, true);
    b.fixed("exhaust", G_ENGINE, m);

    // Spinner and two blades.
    let mut sp = Mesh::default();
    // A long pointed spinner (a tangent ogive, the point just rounded off).
    let (sr, sl) = (0.165f32, 0.34f32);
    let rho = (sr * sr + sl * sl) / (2.0 * sr);
    let mut prof: Vec<[f32; 2]> = (0..=30).map(|k| { let h = sl * (1.0 - (1.0 - k as f32 / 30.0).powf(1.4)); [((rho * rho - h * h).max(0.0).sqrt() + sr - rho).max(0.0), h] }).collect();
    let n = prof.len();
    prof[n - 2][0] = prof[n - 2][0].max(0.006);
    prof[n - 1] = [0.0, sl + 0.002];
    let base = Vec3::new(0.0, PROP_HUB.y, NOSE_Z - 0.01);
    sp.lathe(&WHITE, base, Vec3::NEG_Z, &prof, 64, true);
    sp.lathe(&GREY, base, Vec3::NEG_Z, &[[0.172, -0.014], [0.172, 0.0], [0.0, 0.0]], 40, false);
    // The screws holding the dome to its back plate.
    for k in 0..6 {
        let a = (k as f32 + 0.5) / 6.0 * TAU;
        let r = 0.157;
        let h = 0.035;
        let p = base + Vec3::new(a.cos() * r, a.sin() * r, -h);
        let nrm = Vec3::new(a.cos(), a.sin(), -0.45).normalize();
        sp.screw(&SCREW_PAINT, p, nrm, 0.0045, k as f32);
    }
    let blade_m = mt(mat::PROP, 0.5, 0.5, 0.5);
    let r_tip = 0.915;
    let mut blades = Mesh::default();
    for k in 0..2 {
        let mut bl = Mesh::default();
        let blade = Foil {
            at: Box::new(move |r: f32| {
                let beta = (1.50 / (TAU * r.max(0.1))).atan() + 0.035;
                let shank = smoothstep(0.22, 0.11, r);
                let mut c = 0.15 - 0.10 * ((r - 0.52) / 0.40).powi(2);
                c = c * (1.0 - shank) + 0.05 * shank;
                let mut tf = (0.18 - 0.11 * (r - 0.20) / 0.72) / 0.10;
                tf = tf * (1.0 - shank) + 9.0 * shank;
                if r > r_tip - 0.035 {
                    let u = ((r - (r_tip - 0.035)) / 0.035).min(1.0);
                    let q = (1.0 - u * u).max(0.0).sqrt();
                    c *= 0.4 + 0.6 * q;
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
        blade.skin(&mut bl, &blade_m, 0.10, r_tip, 34, &|_| 0.0, &|_| 1.0, 14, false);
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
    disc.disc(&mt(mat::PROPDISC, 0.1, 0.1, 0.1), PROP_HUB + Vec3::Z * 0.005, Vec3::Z, Vec3::Y, r_tip, 64);
    let d = b.add("prop disc", G_PROP, disc, spin, PROP_HUB, Vec3::Z, None);
    b.role(d, Role::Prop);
    b.pieces[d].vis = Vis::FastProp;
    b.pieces[d].glass = true;
    b.pieces[d].occluder = false;
}

// ---------------------------------------------------------------- landing gear

/// A wheel fairing (spat): blunt and round ahead, its belly flat, drawn out
/// behind into a long tail at the height of the axle, open underneath for the
/// tyre. `w` wide; `top` how high it stands over the axle. Its outline is
/// scaled from a close side view of F-GGJL's nose gear (0.95 m long there,
/// taken for the main wheels' too; ±2 cm).
const SPAT_FRONT: f32 = -0.345;
const SPAT_BACK: f32 = 0.605;
fn spat_sect(zt: f32, w: f32, top: f32) -> (f32, f32, f32) {
    // (half width, upper edge, lower edge about the axle)
    const T: [[f32; 4]; 10] = [
        [-0.345, 0.045, 0.045, 0.00],
        [-0.150, 0.910, -0.080, 0.93],
        [-0.050, 0.995, -0.088, 1.00],
        [0.050, 1.000, -0.088, 1.00],
        [0.170, 0.860, -0.084, 0.93],
        [0.290, 0.610, -0.074, 0.76],
        [0.400, 0.390, -0.060, 0.55],
        [0.500, 0.225, -0.043, 0.33],
        [0.590, 0.105, -0.026, 0.13],
        [0.605, 0.080, -0.022, 0.10],
    ];
    if zt < -0.150 {
        // The rounded nose, an ellipse in plan and in side view.
        let u = ((-0.150 - zt) / 0.195).min(1.0);
        let k = (1.0 - u.powf(2.2)).max(0.0).powf(1.0 / 2.2);
        return (w * 0.5 * 0.93 * k, 0.040 + (0.910 * top - 0.040) * k, 0.040 + (-0.080 - 0.040) * k);
    }
    (w * 0.5 * pchip(&T, 3, zt), top * pchip(&T, 1, zt), pchip(&T, 2, zt))
}
fn spat(m: &mut Mesh, axle: Vec3, w: f32, top: f32, slot: f32) {
    let mat = WHITE.pat(pat::COWL);
    // The slot the tyre comes through: from z0 to z1, `slot` half a width.
    let (z0, z1) = (-0.185f32, 0.175f32);
    let pt = |zt: f32, a: f32| -> Vec3 {
        // a: 0 underneath, round the outside to TAU.
        let (hw, yt, yb) = spat_sect(zt, w, top);
        let (sn, cs) = a.sin_cos();
        let e = |v: f32, n: f32| v.signum() * v.abs().powf(2.0 / n);
        let ym = yb + (yt - yb) * 0.36;
        let y = if cs > 0.0 { ym - (ym - yb) * e(cs, 3.0) } else { ym + (yt - ym) * e(-cs, 2.15) };
        axle + Vec3::new(hw * e(sn, if cs > 0.0 { 3.0 } else { 2.15 }), y, zt)
    };
    let nrm = |zt: f32, a: f32| -> Vec3 {
        let z = zt.clamp(SPAT_FRONT + 0.004, SPAT_BACK - 0.003);
        let (dz, da) = (pt(z + 0.002, a) - pt(z - 0.002, a), pt(z, a + 0.004) - pt(z, a - 0.004));
        let n = da.cross(dz).normalize_or_zero();
        let out = pt(z, a) - (axle + Vec3::new(0.0, 0.04, z));
        if n.dot(Vec3::new(out.x, out.y, 0.0)) < 0.0 { -n } else { n }
    };
    let mut part = |zs: &[f32], open: bool| {
        let from = m.v.len();
        let na = 64;
        let edge = |zt: f32| -> f32 {
            if !open {
                return 0.0;
            }
            let (mut a, mut b) = (0.0f32, 1.2f32);
            for _ in 0..24 {
                let k = (a + b) * 0.5;
                if (pt(zt, k).x - axle.x).abs() < slot { a = k } else { b = k }
            }
            a
        };
        let mut ns = Vec::new();
        let rows: Vec<Vec<SP>> = zs.iter().map(|&zt| {
            let a0 = edge(zt);
            (0..=na).map(|k| {
                let a = a0 + (TAU - 2.0 * a0) * k as f32 / na as f32;
                ns.push(nrm(zt, a));
                (pt(zt, a), [zt, a], 0.6 * smoothstep(-0.20, -0.33, zt))
            }).collect()
        }).collect();
        m.grid(&mat, &rows, false, true);
        for (v, n) in m.v[from..].iter_mut().zip(ns) {
            v.nrm = n.into();
        }
    };
    let steps = |a: f32, b: f32, n: usize| -> Vec<f32> { (0..=n).map(|k| a + (b - a) * k as f32 / n as f32).collect() };
    let front: Vec<f32> = (0..=20).map(|k| SPAT_FRONT + (z0 - SPAT_FRONT) * (1.0 - (k as f32 / 20.0 * PI * 0.5).cos())).collect();
    part(&front, false);
    part(&steps(z0, z1, 16), true);
    part(&steps(z1, SPAT_BACK, 28), false);
    // The blunt end of the tail, the return edge round the slot.
    let ring: Vec<Vec3> = (0..32).map(|k| pt(SPAT_BACK, k as f32 / 32.0 * TAU)).collect();
    let c = ring.iter().sum::<Vec3>() / 32.0;
    m.fan(&mat, c, &ring, Vec3::Z);
    let dark = mt(mat::SATIN, 0.05, 0.05, 0.05);
    for sx in [-1.0f32, 1.0] {
        let e: Vec<Vec3> = (0..=12).map(|k| { let zt = z0 + (z1 - z0) * k as f32 / 12.0; Vec3::new(axle.x + sx * slot, axle.y + spat_sect(zt, w, top).2 + 0.001, axle.z + zt) }).collect();
        m.tube(&WHITE.pat(pat::COWL), &e, &|_| 0.003, 6, true);
        m.patch(&dark, 12, 2, sx > 0.0, |u, v| { let p = e[(u * 12.0).round() as usize]; (p + Vec3::Y * 0.05 * v, [u, v], 0.0) });
    }
    // The hole over the axle nut on either side, a bolt either side of it.
    for sx in [-1.0f32, 1.0] {
        for (dz, r) in [(0.0f32, 0.015f32), (-0.055, 0.0085), (0.055, 0.0085)] {
            let (mut lo, mut hi) = (0.3f32, 1.8f32);
            for _ in 0..24 {
                let k = (lo + hi) * 0.5;
                if pt(dz, k).y < axle.y - 0.030 { lo = k } else { hi = k }
            }
            let (p, n) = (pt(dz, lo), nrm(dz, lo));
            let (p, n) = (Vec3::new(axle.x + sx * (p.x - axle.x), p.y, p.z), Vec3::new(sx * n.x, n.y, n.z));
            if dz == 0.0 {
                m.disc(&mt(mat::BLACK, 0.010, 0.010, 0.010), p + n * 0.0012, n, Vec3::Y, r, 24);
                m.disc(&STEEL, p + n * 0.0018, n, Vec3::Y, r * 0.45, 6);
            } else {
                m.bolt(&STEEL, p, n, r * 0.7);
            }
        }
    }
}

/// A streamlined fairing round a gear leg from `top` to `bot` (its section's
/// thickest part on that line), `c` long and `t` thick, flaring over its last
/// quarter into the wheel fairing under it; a separate cuff there overlaps
/// the leg, which slides in it as the oleo works.
fn leg_fairing(m: &mut Mesh, top: Vec3, bot: Vec3, c: f32, t: f32) {
    let mat = WHITE.pat(pat::COWL);
    let at = |u: f32, v: f32, grow: f32| -> Vec3 {
        // u round the section from the trailing edge over the outside, back by the inside.
        let side = if u < 0.5 { 1.0 } else { -1.0 };
        let w = if u < 0.5 { 1.0 - 2.0 * u } else { 2.0 * u - 1.0 };
        let x = 1.0 - (w * PI * 0.5).cos();
        let yt = 5.0 * (0.2969 * x.sqrt() - 0.126 * x - 0.3516 * x * x + 0.2843 * x.powi(3) - 0.1036 * x.powi(4));
        let k = smoothstep(0.62, 1.0, v).powi(2);
        let (cc, tt) = (c * (1.0 + 0.55 * k) + 2.0 * grow, t * (1.0 + 1.1 * k) + 2.0 * grow);
        top.lerp(bot, v) + Vec3::new(side * yt * tt, 0.0, (x - 0.33) * cc)
    };
    m.patch(&mat, 44, 8, true, |u, v| (at(u, v * 0.72, 0.0), [u, v], 0.0));
    m.patch(&mat, 44, 16, true, |u, v| (at(u, 0.56 + 0.44 * v, 0.0035), [u, v], 0.0));
    m.patch(&mat, 44, 1, true, |u, v| (at(u, 0.56, 0.0035 * v), [u, v], 0.0));
    let lip: Vec<Vec3> = (0..=44).map(|k| at(k as f32 / 44.0, 0.56, 0.0030)).collect();
    m.tube(&mat, &lip, &|_| 0.0022, 6, false);
}

fn gear(b: &mut Builder) {
    // Main legs: straight down from the wing's spar under one long fairing,
    // which hides the oleo and the fork (it slides up into the wing).
    let mut leg = Mesh::default();
    let foot = MAIN_AXLE + Vec3::new(0.0, 0.150, -0.015);
    leg_fairing(&mut leg, Vec3::new(MAIN_AXLE.x, -0.66, MAIN_AXLE.z + 0.005), foot, 0.235, 0.076);
    // The brake line down its back.
    leg.tube(&BLACK, &[MAIN_AXLE + Vec3::new(0.012, 0.40, 0.166), MAIN_AXLE + Vec3::new(0.012, 0.27, 0.160), MAIN_AXLE + Vec3::new(0.012, 0.20, 0.185)], &|_| 0.0040, 6, false);
    let (ll, lr) = b.pair(["left main leg", "right main leg"], [G_GEAR, G_GEAR], leg, |s| Anim::slide(Drive::new(Input::Compress(if s < 0.0 { 1 } else { 2 }), 1.0), Vec3::Y), MAIN_AXLE, Vec3::Y, [None, None]);
    b.role(ll, Role::Gear(1)).role(lr, Role::Gear(2));
    let mut wh = Mesh::default();
    wheel(&mut wh, MAIN_AXLE, Vec3::X, MAIN_R, 0.065, 0.075, true);
    let (l, r) = b.pair(["left main wheel", "right main wheel"], [G_GEAR, G_GEAR], wh, |s| Anim::hinge(Drive::new(Input::Wheel(if s < 0.0 { 1 } else { 2 }), -1.0)), MAIN_AXLE, Vec3::X, [Some(ll), Some(lr)]);
    b.role(l, Role::Gear(1)).role(r, Role::Gear(2));
    let mut sp = Mesh::default();
    spat(&mut sp, MAIN_AXLE, 0.245, 0.245, 0.082);
    let (l, r) = b.pair(["left wheel fairing", "right wheel fairing"], [G_GEAR, G_GEAR], sp, |_| Anim::Fixed, MAIN_AXLE, Vec3::X, [Some(ll), Some(lr)]);
    b.role(l, Role::Gear(1)).role(r, Role::Gear(2));

    // Nose leg: an oleo that steers, leaning back up into the cowl, the same
    // fairing round it.
    let mut nl = Mesh::default();
    leg_fairing(&mut nl, Vec3::new(0.0, -0.53, -1.845), NOSE_AXLE + Vec3::new(0.0, 0.165, -0.005), 0.235, 0.082);
    let fork = b.add("nose leg", G_GEAR, nl, Anim::turn_slide(Drive::new(Input::Steer, 1.0), Drive::new(Input::Compress(0), 1.0), Vec3::Y), Vec3::new(0.0, NOSE_AXLE.y, NOSE_AXLE.z), Vec3::Y, None);
    b.role(fork, Role::Gear(0));
    let mut nw = Mesh::default();
    wheel(&mut nw, NOSE_AXLE, Vec3::X, NOSE_R, 0.055, 0.06, false);
    let k = b.add("nose wheel", G_GEAR, nw, Anim::hinge(Drive::new(Input::Wheel(0), -1.0)), NOSE_AXLE, Vec3::X, Some(fork));
    b.role(k, Role::Gear(0));
    let mut ns = Mesh::default();
    spat(&mut ns, NOSE_AXLE, 0.225, 0.245, 0.070);
    let k = b.add("nose fairing", G_GEAR, ns, Anim::Fixed, NOSE_AXLE, Vec3::X, Some(fork));
    b.role(k, Role::Gear(0));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dimensions_are_the_dr400s() {
        let m = build();
        let names: Vec<&str> = m.pieces.iter().map(|p| p.name).collect();
        for n in ["cowling", "cabin skin", "tail cone", "left wing", "right wing", "left flap", "right flap", "left aileron", "right aileron", "stabilator", "fin", "rudder", "spinner", "blades", "nose leg", "nose wheel", "left main wheel", "right main wheel", "canopy"] {
            assert!(names.contains(&n), "no {n}");
        }
        let (c, h) = m.bounds();
        let (len, span, tall) = (2.0 * h.z, 2.0 * h.x, c.y + h.y - GROUND_Y);
        println!("DR 400: {len:.2} m long, {span:.2} m across, {tall:.2} m tall");
        assert!((len - 6.96).abs() < 0.12, "length {len}");
        assert!((span - 8.72).abs() < 0.12, "span {span}");
        assert!((tall - 2.23).abs() < 0.12, "height {tall}");
        // The propeller clears the ground, and the tyres are on it.
        assert!(PROP_HUB.y - 0.915 > GROUND_Y + 0.2);
        assert!((MAIN_AXLE.y - MAIN_R - GROUND_Y).abs() < 1e-6);
    }
}
