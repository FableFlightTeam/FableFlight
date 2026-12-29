//! A helicopter's description: everything the rotorcraft flight model
//! (`plane/heli/`) needs, as data, so that a new helicopter only supplies
//! numbers. A type with `Spec::rotor` set flies on that model instead of the
//! wing; its `Spec::engine` is then `Engine::Rotor`, the engines being
//! described here (`Rotorcraft::power`).
//!
//! Units: metres, kilograms, seconds, radians, watts and newton-metres
//! unless a field says otherwise. Positions are in the body frame (+X right,
//! +Y up, -Z forward, origin at the reference centre of gravity).
//!
//! What it covers:
//! - the main rotor: radius, blades, chord, twist, root cut-out, governed
//!   speed, blade and rotor inertia, the head (teetering, articulated,
//!   hingeless or bearingless, with its hinge offset or equivalent
//!   stiffness), the turning direction, the shaft tilt and the hub;
//! - the anti-torque: a conventional tail rotor, a Fenestron or a NOTAR,
//!   with its position, size, gearing and the fin's side force;
//! - the engines: count, piston or turboshaft, ratings (take-off, maximum
//!   continuous, one engine inoperative 30 s, 2 min and continuous),
//!   FADEC governing, the gas generator and turbine temperature dynamics,
//!   the start sequence and the fuel flow;
//! - the transmission's torque limits;
//! - the fuselage, stabiliser and fin aerodynamics;
//! - skids or wheels (the contact points are `Spec::gear`);
//! - the limits: VNE (and how it falls with height), rotor speed, mast
//!   moment and blade stress, retreating blade stall;
//! - how it breaks (`Structure`): the blades' material, the skids' sink
//!   speeds, the mast's and the gearbox's strength, the tail boom's line
//!   under the blades, the engines' intakes and exhausts (the damage model,
//!   `plane/heli/damage.rs`).

/// How the blades are held at the hub.
#[allow(dead_code)] // (the heads no type has yet)
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Head {
    /// two blades on a see-saw hinge (Robinson, Bell 206): no hub moment
    Teetering,
    /// flapping hinges at `hinge_offset` (fraction of the radius)
    Articulated,
    /// flexible blade roots, no flapping hinge: an equivalent hinge offset
    Hingeless,
    /// flexbeams for flap, lag and pitch: an equivalent hinge offset
    Bearingless,
}

/// The main rotor.
#[derive(Clone, Debug)]
pub struct MainRotor {
    /// radius (m), blade count, blade chord (m)
    pub radius: f64,
    pub blades: usize,
    pub chord: f64,
    /// linear twist from root to tip (rad, negative: washout), and the root
    /// cut-out (fraction of the radius with no lifting blade)
    pub twist: f64,
    pub root: f64,
    /// 100 % rotor speed (rpm)
    pub rpm: f64,
    /// one blade's mass (kg): its flapping inertia about the hub is m R²/3
    pub blade_mass: f64,
    /// the whole rotating system's polar inertia (rotor, hub, the
    /// transmission and the power turbines as the rotor feels them, kg m²)
    pub inertia: f64,
    pub head: Head,
    /// hinge offset, or the bearingless/hingeless rotor's equivalent offset
    /// (fraction of the radius): the flapping stiffness, which sets the hub
    /// moment (control power and mast moment)
    pub hinge_offset: f64,
    /// +1: counter-clockwise seen from above (the advancing blade on the
    /// right, the fuselage pushed nose right); -1: clockwise
    pub direction: f64,
    /// the shaft's forward tilt (rad)
    pub shaft_tilt: f64,
    /// the hub (body frame)
    pub hub: glam::DVec3,
    /// the blade section: lift slope (per rad), zero-lift drag, drag rise
    /// with angle of attack (per rad²), stall angle at low Mach and at
    /// Mach 0.75 (rad), drag divergence Mach number at zero lift
    pub airfoil: Airfoil,
    /// collective pitch at 0.75 R: bottom and top of the lever (rad)
    pub collective: [f64; 2],
    /// cyclic pitch at full stick: longitudinal and lateral (rad)
    pub cyclic: [f64; 2],
    /// how far a blade's tip sags at rest (m; drawn only)
    pub sag: f64,
}

/// A blade section's aerodynamics.
#[derive(Clone, Copy, Debug)]
pub struct Airfoil {
    pub lift_slope: f64,
    pub cd0: f64,
    pub cd2: f64,
    pub stall: [f64; 2],
    pub mdd: f64,
}

/// What keeps the fuselage from turning against the main rotor's torque.
#[allow(dead_code)] // (NOTAR: no type has it yet)
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AntiTorqueKind {
    /// an open tail rotor
    TailRotor,
    /// a ducted fan in the fin (Fenestron): the shroud adds about as much
    /// thrust as the fan in the hover and less as the air comes through faster
    Fenestron,
    /// a blown tail boom and a direct jet thruster (no blades)
    Notar,
}

/// The anti-torque system.
#[derive(Clone, Debug)]
pub struct AntiTorque {
    pub kind: AntiTorqueKind,
    /// the fan or rotor's centre (body frame)
    pub at: glam::DVec3,
    /// radius (m), blades, chord (m), root cut-out (fraction)
    pub radius: f64,
    pub blades: usize,
    pub chord: f64,
    pub root: f64,
    /// how unevenly the blades are spaced (rad: blade angle a stands at a +
    /// `uneven` sin 2a; 0 for an open tail rotor)
    pub uneven: f64,
    /// its speed over the main rotor's
    pub gearing: f64,
    /// blade pitch at full left and full right pedal, in the sense that
    /// gives anti-torque thrust (rad; for a CCW main rotor full left pedal is
    /// the larger)
    pub pitch: [f64; 2],
    pub airfoil: Airfoil,
}

/// A fixed aerodynamic surface: the fin or the horizontal stabiliser.
#[derive(Clone, Copy, Debug)]
pub struct Surface {
    /// its aerodynamic centre (body frame)
    pub at: glam::DVec3,
    /// area (m²), lift slope (per rad), the lift coefficient at zero angle
    /// (camber and rigging incidence), stall angle (rad)
    pub area: f64,
    pub lift_slope: f64,
    pub cl0: f64,
    pub stall: f64,
}

/// The fuselage and its surfaces.
#[derive(Clone, Debug)]
pub struct Airframe {
    /// drag areas (m², drag coefficient times area) seen from ahead, from the
    /// side and from above (the last also the download under the rotor wash)
    pub drag: [f64; 3],
    /// the volume that gives the fuselage its unstable pitching and yawing
    /// moments (Munk; m³)
    pub volume: f64,
    /// the horizontal stabiliser, its endplates (both together), the fin
    pub stab: Surface,
    pub endplates: Surface,
    pub fin: Surface,
}

/// Piston or turbine.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EngineKind {
    Piston,
    Turboshaft,
}

/// A rating: how much each engine may give and for how long. Torque in
/// percent of `Transmission::tq_100`, gas generator speed in percent, the
/// turbine outlet temperature in degrees C, the time it may be held (s;
/// infinite for continuous ratings).
#[derive(Clone, Copy, Debug)]
pub struct Rating {
    pub tq: f64,
    pub ng: f64,
    pub tot: f64,
    pub time: f64,
}

/// The engines and their control.
#[derive(Clone, Debug)]
pub struct Powerplant {
    pub kind: EngineKind,
    pub count: usize,
    /// one engine's power at 100 % gas generator speed at sea level ISA
    /// (W), and how it grows with Ng: P = p_100 ((Ng - ng_0) / (1 - ng_0))^ng_exp
    pub p_100: f64,
    pub ng_0: f64,
    pub ng_exp: f64,
    /// how the power available falls with the air: P ∝ σ^lapse (ISA), and
    /// by this fraction per degree above ISA
    pub lapse: f64,
    pub hot: f64,
    /// ground idle gas generator speed (fraction)
    pub ng_idle: f64,
    /// the gas generator's time constants accelerating and decelerating (s)
    pub tau_up: f64,
    pub tau_down: f64,
    /// TOT at ground idle, and how it rises with Ng (deg C per % Ng)
    pub tot_idle: f64,
    pub tot_slope: f64,
    /// ratings, all engines operating: maximum continuous and take-off
    pub aeo_mcp: Rating,
    pub aeo_top: Rating,
    /// one engine inoperative: continuous, 2 minutes, 30 seconds
    pub oei_mcp: Rating,
    pub oei_2min: Rating,
    pub oei_30s: Rating,
    /// a FADEC governs the power turbine (rotor) speed; without one the
    /// pilot's throttle (the collective's twist grip) sets the power
    pub fadec: bool,
    /// the pilot holds the starter's trigger through the start, with the main
    /// fuel switch on (`bits::PUMP_1`), where a FADEC does it all by itself
    pub trigger: bool,
    /// the governor: proportional gain (fraction of total rated power per
    /// fraction of Nr error), integral gain (per second), and the collective
    /// anticipation (fraction of total rated power per unit of lever)
    pub gov: [f64; 3],
    /// the start: how fast the starter cranks Ng (fraction/s), the Ng the
    /// fuel lights at, the Ng the starter drops out at, the TOT peak at light-off
    pub start: [f64; 4],
    /// fuel flow per engine (kg/s): at zero power, and per watt
    pub fuel: [f64; 2],
    /// the gas generator's speed at 100 % Ng (rpm): the pitch of its whine
    pub ng_rpm: f64,
}

/// The main gearbox.
#[derive(Clone, Debug)]
pub struct Transmission {
    /// one engine's 100 % torque, as power at 100 % turbine speed (W)
    pub tq_100: f64,
    /// what the gearbox, the accessories and the anti-torque drive lose: a
    /// fraction of the power and a constant (W)
    pub loss: [f64; 2],
}

/// The limits, for the warnings and for damage (segment 4 uses the
/// accumulators that `plane/heli` keeps against them).
#[derive(Clone, Debug)]
pub struct Limits {
    /// VNE, all engines operating (m/s indicated) by pressure altitude (m)
    pub vne: &'static [(f64, f64)],
    /// VNE with one engine inoperative and power off (m/s indicated)
    pub vne_oei: f64,
    pub vne_off: f64,
    /// rotor speed, power on: minimum, maximum (fraction of 100 %)
    pub nr_on: [f64; 2],
    /// power off: minimum (light, heavy), maximum
    pub nr_off: [f64; 3],
    /// the weight that splits the two power-off minimums (kg)
    pub nr_off_mass: f64,
    /// the rotor speed past which the blades and the hub are overstressed (fraction)
    pub nr_burst: f64,
    /// the mast moment limit (N m)
    pub mast: f64,
    /// a blade's flap bending load past which it is overstressed: the root
    /// flap moment (N m)
    pub blade_moment: f64,
    /// a teetering hub's static stops: the flapping angle (rad) at which the
    /// hub's yoke strikes the mast (mast bumping). It takes the mast moment
    /// limit's place (`HeliState::mast_frac`), as such a hub has no moment.
    pub flap: Option<f64>,
}

/// The flight control system: the stability augmentation and the
/// autopilot's gains (the H145's 4-axis AFCS is modelled in part, see
/// `plane/heli/afcs.rs`).
#[derive(Clone, Debug)]
pub struct Afcs {
    /// how many axes it works (0: none; 3: pitch, roll, yaw; 4: and the collective)
    pub axes: u8,
    /// the series actuators' authority (fraction of the stick's travel)
    pub authority: f64,
    /// how fast the trim takes over what the series actuators add (a second)
    pub wash: f64,
    /// rate damping: pitch, roll, yaw (stick per rad/s)
    pub rate: [f64; 3],
    /// attitude hold: pitch, roll (stick per rad), heading hold (pedal per rad)
    pub attitude: [f64; 3],
    /// the trim's beep speed (fraction of the travel per second)
    pub beep: f64,
    /// a stabiliser bar (Bell's two-bladed rotors): a mechanical rate damping
    /// in the control linkage, always at work: pitch and roll (stick per
    /// rad/s), and the lag it forgets a steady rate over (s)
    pub bar: Option<[f64; 3]>,
    /// pedal fed in with the collective, at low speed (pedal per lever travel)
    pub collective_yaw: f64,
}

/// How it breaks (`plane/heli/damage.rs`): what strikes what, what gives way
/// and where the debris and the smoke come from.
#[derive(Clone, Debug)]
pub struct Structure {
    /// composite blades (glass and carbon fibre: they splinter and shatter
    /// where they strike, outer sections first) rather than metal ones (they
    /// bend, then snap)
    pub composite: bool,
    /// the skids' (or the gear's) sink speeds (m/s): the limit drop they
    /// spring back from, the reserve-energy drop they absorb by yielding
    /// (spread for good), and past which they collapse
    pub sink: [f64; 3],
    /// the cabin's underside on the ground faster than this (m/s): a crash
    pub hull_sink: f64,
    /// the 1/rev out-of-balance force the mast and the gearbox's mounts take
    /// before they let go (N), and the torque past which the transmission
    /// seizes (N m at the rotor)
    pub mount: f64,
    pub seize: f64,
    /// the top of what is under the blades aft of the mast (the cowlings,
    /// the tail boom), as (z, y, half width) going aft (body frame): what a
    /// blade flapping down over the tail strikes
    pub boom: &'static [(f64, f64, f64)],
    /// where the tail boom proper starts, aft of the cabin and cowlings (body z, m): aft
    /// of it a strike takes the boom off, forward of it the cabin or the engines take it.
    pub boom_from: f64,
    /// where the tail's mass is (body frame): what the fuselage loses with the boom
    pub tail_cg: glam::DVec3,
    /// each engine's air intake and exhaust (body frame)
    pub intakes: &'static [glam::DVec3],
    pub exhausts: &'static [glam::DVec3],
}

/// A skid gear's shape and strength (the skids' ends are `Spec::gear`'s
/// legs, front and rear on each side; each side's skid is drawn as the
/// pieces whose role is its front leg's `Role::Gear`).
#[derive(Clone, Debug)]
pub struct Skids {
    /// friction on the ground: along the skids and across them
    pub mu: [f64; 2],
    /// the upturned toe: where it starts (body z), its bend's radius (m)
    /// and how far it turns (rad)
    pub toe: [f64; 3],
    /// where the cross tubes come out of the cabin (body x out, y): a
    /// skid pushed up swings up and out about here as the tubes bend
    pub root: [f64; 2],
    /// the cross tubes' stations (body z, front and aft): where the
    /// deflection is drawn (`Input::Rotor(11..=14)`)
    pub cross_z: [f64; 2],
    /// a skid is torn off meeting the ground faster than this (m/s down),
    /// or with the skid moving across itself faster than this while it
    /// carries weight (m/s: it digs in sideways)
    pub tear: [f64; 2],
}

/// Everything about a helicopter that is not in the rest of `Spec`.
#[derive(Clone, Debug)]
pub struct Rotorcraft {
    pub main: MainRotor,
    pub anti: AntiTorque,
    pub airframe: Airframe,
    pub power: Powerplant,
    pub xmsn: Transmission,
    pub limits: Limits,
    pub afcs: Afcs,
    /// the rotor brake's torque (N m at the main rotor), if it has one
    pub rotor_brake: Option<f64>,
    /// skids (on them it slides), or None: wheels (it rolls)
    pub skids: Option<Skids>,
    /// how it breaks
    pub structure: Structure,
}

impl MainRotor {
    /// The flapping inertia of one blade about the hub (kg m²).
    pub fn i_beta(&self) -> f64 {
        self.blade_mass * self.radius * self.radius / 3.0
    }
    /// Solidity: blade area over disc area.
    pub fn solidity(&self) -> f64 {
        self.blades as f64 * self.chord / (std::f64::consts::PI * self.radius)
    }
    /// 100 % rotor speed (rad/s).
    pub fn omega(&self) -> f64 {
        self.rpm * std::f64::consts::TAU / 60.0
    }
    /// The non-rotating flap frequency squared, less one (the centre-spring
    /// model of an offset hinge, Padfield: λβ² = 1 + 3e / 2(1 - e)). A
    /// teetering rotor has none.
    pub fn stiffness(&self) -> f64 {
        match self.head {
            Head::Teetering => 0.0,
            _ => 1.5 * self.hinge_offset / (1.0 - self.hinge_offset),
        }
    }
    /// The Lock number at sea level: the blades' air forces against their inertia.
    pub fn lock(&self) -> f64 {
        crate::plane::RHO0 * self.airfoil.lift_slope * self.chord * self.radius.powi(4) / self.i_beta()
    }
}

impl Limits {
    /// VNE, all engines operating, at a pressure altitude (m/s indicated).
    pub fn vne_at(&self, h: f64) -> f64 {
        let t = self.vne;
        if t.is_empty() {
            return 0.0;
        }
        if h <= t[0].0 {
            return t[0].1;
        }
        for w in t.windows(2) {
            if h <= w[1].0 {
                let k = (h - w[0].0) / (w[1].0 - w[0].0);
                return w[0].1 + (w[1].1 - w[0].1) * k;
            }
        }
        t[t.len() - 1].1
    }
}

// ---------------------------------------------------------------- the model's rotor

// The moving pieces every helicopter's main rotor is drawn with, driven by
// the flight model's rotor state (`plane::heli::RotorState`):
// - the head, turning with the rotor about the shaft (`Input::Prop`: the
//   rotor's azimuth) and carrying everything that turns;
// - per blade k, its root (the flexbeam, the hinge or the grip) flapping
//   about an axis across the blade at the equivalent hinge offset
//   (`Input::Blade(k)`, up +), and the blade itself feathering about its
//   span on that (`Input::BladePitch(k)`, leading edge up +). Each blade's
//   vertices carry `pat::BLADE`, and the shader bends it (plane.wgsl
//   `blade_bend`) by the piece's `DrawObj::rotor`: `Plane::rotor_draw`;
// - the blur disc, over the blades once they turn fast (`Vis::FastProp`): each
//   blade's streak and the faint haze of the disc. The blades themselves are
//   always drawn, turning as `Plane::rotor_show` has them.
// The blades are `Role::Blade(k)` (damage.rs: lost whole, or cut across
// their span), the disc `Role::RotorDisc`. A type supplies the meshes, each
// in the body frame at rest with blade k at its rest azimuth (`blade_frame`).

use crate::airframe::{mat, pat, Anim, Builder, Drive, Input, Mat, Mesh, Role, Vis};
use glam::{Mat4, Vec3};

/// The blades' piece names: their roots, and the blades.
pub const ROOT_NAMES: [&str; 8] = ["blade 1 root", "blade 2 root", "blade 3 root", "blade 4 root", "blade 5 root", "blade 6 root", "blade 7 root", "blade 8 root"];
pub const BLADE_NAMES: [&str; 8] = ["blade 1", "blade 2", "blade 3", "blade 4", "blade 5", "blade 6", "blade 7", "blade 8"];

impl MainRotor {
    /// The shaft's axis (body frame, up).
    pub fn shaft(&self) -> Vec3 {
        let (s, c) = (self.shaft_tilt as f32).sin_cos();
        Vec3::new(0.0, c, -s)
    }
    /// Blade `k`'s directions at rest (body frame, the rotor's azimuth 0):
    /// out along it, the way it moves (toward its leading edge), and the
    /// shaft's axis. Blade 0 lies over the tail; the azimuth grows the way
    /// the rotor turns (`RotorState::radial`).
    pub fn blade_axes(&self, k: usize) -> (Vec3, Vec3, Vec3) {
        let up = self.shaft();
        let (s, c) = (self.shaft_tilt as f32).sin_cos();
        let aft = Vec3::new(0.0, s, c);
        let psi = std::f32::consts::TAU * k as f32 / self.blades.max(1) as f32;
        let d = self.direction as f32;
        let (sp, cp) = psi.sin_cos();
        (aft * cp + Vec3::X * (d * sp), -aft * sp + Vec3::X * (d * cp), up)
    }
    /// Blade `k`'s frame at rest: from a blade drawn along +X from the hub,
    /// +Y up the shaft and its leading edge toward -Z (a counter-clockwise
    /// rotor; +Z for a clockwise one: `lead_z`), to the body frame.
    pub fn blade_frame(&self, k: usize) -> Mat4 {
        let (r, _, up) = self.blade_axes(k);
        let z = r.cross(up);
        Mat4::from_cols(r.extend(0.0), up.extend(0.0), z.extend(0.0), self.hub.as_vec3().extend(1.0))
    }
    /// Which way a blade's leading edge lies along `blade_frame`'s Z.
    pub fn lead_z(&self) -> f32 {
        -(self.direction as f32).signum()
    }
}

/// The main rotor's pieces (indices into the builder's), for a type that
/// adds to them (and the damage model's shedding, segment 4).
#[allow(dead_code)]
pub struct RotorModel {
    pub head: usize,
    pub roots: Vec<usize>,
    pub blades: Vec<usize>,
    pub disc: usize,
}

/// Adds a main rotor: `head` (what turns with the rotor but does not
/// flap: hub, mast top, its dome), each blade's `root(k)` and `blade(k)`
/// (body frame, blade k at rest), and the blur disc (`blur_disc`).
pub fn add_main_rotor(b: &mut Builder, mr: &MainRotor, head: Mesh, root: &dyn Fn(usize) -> Mesh, blade: &dyn Fn(usize) -> Mesh, disc: Mesh, group: usize) -> RotorModel {
    let hub = mr.hub.as_vec3();
    let up = mr.shaft();
    let h = b.add("rotor head", group, head, Anim::hinge(Drive::new(Input::Prop, 1.0)), hub, up, None);
    b.role(h, Role::RotorHead);
    let mut roots = Vec::new();
    let mut blades = Vec::new();
    let e = (mr.hinge_offset * mr.radius) as f32;
    for k in 0..mr.blades.min(8) {
        let (r, lead, up) = mr.blade_axes(k);
        // flap: about r x up, so that + lifts the tip
        let flap_axis = r.cross(up);
        let rt = b.add(ROOT_NAMES[k], group, root(k), Anim::hinge(Drive::new(Input::Blade(k as u8), 1.0)), hub + r * e, flap_axis, Some(h));
        b.role(rt, Role::Blade(k as u8));
        // feathering: about the span, + raising the leading edge (lead x up)
        let bl = b.add(BLADE_NAMES[k], group, blade(k), Anim::hinge(Drive::new(Input::BladePitch(k as u8), 1.0)), hub, lead.cross(up), Some(rt));
        b.role(bl, Role::Blade(k as u8));
        roots.push(rt);
        blades.push(bl);
    }
    let d = b.fixed("rotor disc", group, disc);
    b.role(d, Role::RotorDisc);
    b.pieces[d].vis = Vis::FastProp;
    b.pieces[d].glass = true;
    b.pieces[d].occluder = false;
    RotorModel { head: h, roots, blades, disc: d }
}

/// The main rotor's blur disc: rings in the shaft's plane through the hub
/// from `r0` out to the tips (see `pat::BLADE` for what its vertices carry;
/// plane.wgsl `rotor_disc` draws it), `col` the blades' colour and `chord` theirs.
pub fn blur_disc(mr: &MainRotor, r0: f32, col: Vec3, chord: f32) -> Mesh {
    let mut m = Mesh::default();
    let up = mr.shaft();
    let hub = mr.hub.as_vec3();
    let big = mr.radius as f32;
    let (na, nr) = (120usize, 14usize);
    let m_ = Mat { id: mat::PROPDISC, pat: pat::BLADE, col, extra: big };
    for i in 0..=nr {
        let r = r0 + (big - r0) * i as f32 / nr as f32;
        for j in 0..=na {
            let psi = std::f32::consts::TAU * j as f32 / na as f32;
            // azimuth psi from aft, the way the rotor turns (as `blade_axes`)
            let (s, c) = (mr.shaft_tilt as f32).sin_cos();
            let r_dir = Vec3::new(0.0, s, c) * psi.cos() + Vec3::X * (mr.direction as f32 * psi.sin());
            let k = m.push(hub + r_dir * r, up, [r * psi.cos(), r * psi.sin()], &m_, mr.blades as f32);
            m.v[k as usize].col[3] = chord;
        }
    }
    let row = na as u32 + 1;
    for i in 0..nr as u32 {
        for j in 0..na as u32 {
            let a = i * row + j;
            m.i.extend([a, a + row, a + 1, a + 1, a + row, a + row + 1]);
        }
    }
    m
}

/// A twin's overhead switches in `Plane::switches` (bit numbers; the
/// H145's, aircraft/h145/cockpit.rs): the prime pumps, the position and
/// anti-collision lights (the Archer's NAV LIGHT and STROB LIGHT bits, so
/// the outside lights follow them, game/scene.rs), the generators.
pub mod bits {
    /// (with `Powerplant::trigger`, the main fuel switch)
    pub const PUMP_1: u8 = 0;
    pub const POS: u8 = 1;
    pub const ACOL: u8 = 2;
    /// (the Huey's main inverter)
    pub const PUMP_2: u8 = 3;
    pub const GEN_1: u8 = 4;
    pub const GEN_2: u8 = 5;
    /// every one of them on (an engine running start)
    pub const ALL: u8 = 0b11_1111;
    /// pumps and generators (an F4 start)
    pub const START: u8 = 1 << PUMP_1 | 1 << PUMP_2 | 1 << GEN_1 | 1 << GEN_2;
}
