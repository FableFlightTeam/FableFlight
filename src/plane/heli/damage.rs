//! What breaks on a helicopter, how, and what that does to the way it flies
//! (any `Rotorcraft`; the numbers that differ by type are its `Structure`).
//!
//! **Blade strikes.** Each step, while the rotor is near the ground, a
//! building, a tree or water, every blade is followed from its root out at a
//! few span stations, as it flaps and bends (the same bend the shader draws).
//! The innermost station inside something is where it struck. A composite
//! blade (`Structure::composite`) shatters back from there: the farther in
//! and the faster it was going, the more of it goes, in two or three
//! pieces, outer sections first; a metal one bends and snaps near the
//! strike. A grazing blow, or one from a rotor already slowed, folds the blade
//! instead (`Blade::kink`): it keeps a crease, its outer part bent up and
//! back, lifts less, shakes the aircraft, and bends further or breaks if it
//! strikes again. Each broken piece leaves as debris (`damage::Sheds`, cut along the same
//! tears the stump keeps), thrown off along the blade's path at the speed
//! its centre had (Ω r, a little less for what the ground or the water held
//! back) and spinning on about the rotor's axis, to tumble and come to rest
//! on the ground. The strike's impulse (a share of the piece's momentum, at
//! most what the blade can carry before it breaks) pushes the blade back:
//! about the shaft it brakes the rotor, and through the hub it shoves and
//! rolls the fuselage. The same goes for a blade flapping down over the tail
//! boom (excessive flapping: large cyclic, low rotor speed, negative g),
//! which may cut the boom through. A sudden stoppage can seize the
//! transmission, and then what is left of the rotor's spin is dumped into the
//! fuselage, which yaws violently the way the rotor turned.
//!
//! **The out-of-balance rotor.** Whatever is left of each blade (its mass and
//! where its centre is, and any lasting lag of a warped blade) adds up to a
//! static moment that turns with the rotor: a 1/rev force Ω² S at the hub
//! that shakes the fuselage (and the camera, through `Damage::vibe`). Blades
//! out of track (lost span, warped) lift unequally: a 1/rev hub moment. Past
//! the mounts' strength (`Structure::mount`) for long enough the mast shears
//! and the rotor head leaves with whatever blades it still had.
//!
//! **Overstress in the air.** Faster than VNE, an overspeeding rotor, a load
//! factor past the limit, a mast moment past its limit, deep retreating
//! blade stall and blade root loads past their limit all strain the blades
//! (each a little stronger or weaker than the others), slowly when a little
//! past and fast when far past (the square of how far). Past a yield point
//! the blades take a lasting bend (`Blade::warp`: the tip up or down, swept
//! back, the leading edge twisted down), which costs them lift (fed into the
//! rotor's thrust through `Blade::integrity`), puts them out of track and
//! out of balance (the vibration grows), until the weakest one lets go,
//! at its root's flexbeam or part way out: the imbalance then tears the
//! rotor off within a second or so.
//!
//! **The rest.** A Fenestron or tail rotor striking the ground is destroyed,
//! and with it the anti-torque: the fuselage spins. The tail boom breaks
//! off on a hard tail strike or a blade through it (it falls away, and the
//! nose drops with its weight gone). Skids spread past their limit drop
//! sink speed and collapse past their reserve energy (they absorb some of
//! it: the cabin's underside then takes the rest). Debris thrown into an
//! intake, or an engine run too hot, damages the engine (less power, a hotter
//! turbine, smoke) and may set it on fire. Once on its side, or with the
//! rotor gone on the ground, it is a wreck: when it has come to rest it
//! ends as a crash that leaves the pieces where they lie (`crash::Crash`).
//!
//! Estimates throughout (the strengths, the impulse shares, the strain
//! rates): chosen so the sequences look and unfold plausibly, not from
//! test data, which is not public.

use super::rotor::{smooth, RotorState};
use super::HeliState;
use crate::aircraft::rotorcraft::{AntiTorqueKind, Rotorcraft};
use crate::airframe::Role;
use crate::damage::{Sel, ShedReq, Tear, SKID_COLLAPSED};
use crate::geo;
use crate::plane::Plane;
use crate::world::{TreeRef, World};
use glam::{DVec3, Vec3};

/// The strain past which a blade keeps a bend (1: it lets go).
pub const YIELD: f64 = 0.25;

/// A sound for something that broke (`audio::Event`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Noise {
    /// a blade striking something (how hard, ~0.2..2)
    Strike(f32),
    /// composite splintering, glass fibre shattering
    Shatter(f32),
    /// metal tearing: the boom, the mast, the gearbox's mounts
    Tear(f32),
    /// pieces raining down and skittering
    Clatter(f32),
}

/// What a break throws about (particles: `Game` turns them into smoke and bits).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fx {
    /// composite dust and splinters
    Splinters,
    /// earth thrown up
    Dirt,
    /// water thrown up
    Spray,
    /// metal on concrete
    Sparks,
    /// branches and leaves
    Leaves,
    /// a burning engine's flames
    Fire,
}

/// What a blade struck.
#[derive(Clone, Copy, Debug, PartialEq)]
enum What {
    Ground,
    Water,
    Building,
    /// a tree: through its foliage (false) or its trunk and limbs (true)
    Tree(usize, bool),
    /// the tail boom or the cowlings under the disc, at body z
    Boom(f64),
}

/// Everything about a helicopter's damage that lasts from step to step.
#[derive(Clone, Debug)]
pub struct Harm {
    /// each blade's lasting strain: 0 sound, past `YIELD` bent for good, 1 it lets go
    pub strain: Vec<f64>,
    /// how strong each blade is against the others, and which way it warps
    /// (flap sign, how much it sweeps back, how much it twists)
    strength: Vec<f64>,
    bias: Vec<[f64; 3]>,
    /// how far past their limits the blades are worked now (0 within them),
    /// and each blade's (held over some tenths of a second)
    pub stress: f64,
    drive: Vec<f64>,
    /// the 1/rev out-of-balance force at the hub (N) and the 1/rev moment
    /// from the blades lifting out of track (N m)
    pub unbalance: f64,
    pub track: f64,
    /// the rotor's polar inertia gone with pieces of blade (kg m²)
    pub inertia_lost: f64,
    /// the mounts' fatigue under the 1/rev load so far (they let go at 1)
    pub mount: f64,
    /// the transmission has seized
    pub seized: bool,
    /// what has gone (body point, kg): its weight no longer pulls on the fuselage
    pub lost: Vec<(DVec3, f64)>,
    /// seconds before each blade can strike again (one break per pass)
    cool: Vec<f64>,
    /// trees near the disc (looked for now and then), and the ones already cut
    trees: Near,
    scan: u32,
    cut: Vec<(geo::TileId, usize)>,
    /// what just broke, for the sound
    pub sounds: Vec<Noise>,
    /// the rotor (what is left of it) grinding: blades in the ground, a
    /// seized gearbox, an unbalanced head (0..1)
    pub grind: f64,
    /// particles to throw: where, how fast, what
    pub fx: Vec<(DVec3, DVec3, Fx)>,
    /// wrecked on the ground (on its side, the rotor gone): seconds since,
    /// and whether it went over on its side
    pub wrecked: Option<f64>,
    pub wrecked_side: bool,
    /// a rotor strike has been noted
    struck: bool,
    /// the airframe has been shoved off a building's wall this step
    pub(super) walled: bool,
    /// `Damage::engine` as last set here (a change from outside, a `--damage`
    /// spec or a hit, is shared out to the engines)
    engine_seen: f32,
    /// how long each burning engine has been off (the fire goes out)
    fire_off: Vec<f64>,
    seed: u64,
}

/// The trees near the rotor (no `Debug` of their own).
#[derive(Clone, Default)]
struct Near(Vec<TreeRef>);
impl std::fmt::Debug for Near {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} trees", self.0.len())
    }
}

/// A pseudo-random 0..1 from an integer (fixed: each blade's own character).
fn hash01(k: u64) -> f64 {
    let mut x = k.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0x2545_f491_4f6c_dd1d;
    x ^= x >> 31;
    x = x.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x ^= x >> 29;
    (x >> 11) as f64 / (1u64 << 53) as f64
}

impl Harm {
    pub fn new(rc: &Rotorcraft) -> Self {
        let n = rc.main.blades;
        let ne = rc.power.count;
        Harm {
            strain: vec![0.0; n],
            // (no two blades alike: the weakest is a quarter weaker than the strongest)
            strength: (0..n).map(|k| 0.88 + 0.24 * hash01(k as u64 + 11)).collect(),
            bias: (0..n).map(|k| [if hash01(k as u64 + 101) < 0.65 { 1.0 } else { -1.0 }, hash01(k as u64 + 202), hash01(k as u64 + 303)]).collect(),
            stress: 0.0,
            drive: vec![0.0; n],
            unbalance: 0.0,
            track: 0.0,
            inertia_lost: 0.0,
            mount: 0.0,
            seized: false,
            lost: Vec::new(),
            cool: vec![0.0; n],
            trees: Near(Vec::new()),
            scan: 0,
            cut: Vec::new(),
            sounds: Vec::new(),
            grind: 0.0,
            fx: Vec::new(),
            wrecked: None,
            wrecked_side: false,
            struck: false,
            walled: false,
            engine_seen: 1.0,
            fire_off: vec![0.0; ne],
            seed: 0x51_7cc1_b727_220a,
        }
    }

    fn rand(&mut self) -> f64 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        (self.seed >> 11) as f64 / (1u64 << 53) as f64
    }
    fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.rand()
    }
    fn sound(&mut self, n: Noise) {
        if self.sounds.len() < 32 {
            self.sounds.push(n);
        }
    }
    fn emit(&mut self, at: DVec3, v: DVec3, f: Fx) {
        if self.fx.len() < 256 {
            self.fx.push((at, v, f));
        }
    }
    /// How much of the lasting bend a blade has taken (0..1).
    pub fn warp(&self, k: usize) -> f64 {
        smooth(YIELD, 1.0, self.strain.get(k).copied().unwrap_or(0.0))
    }
}

/// The share of a whole blade's lift left on one that ends at span `left`
/// (the lift grows as r², from the root cut-out).
fn lift_left(root: f64, left: f64) -> f64 {
    if left <= root {
        return 0.0;
    }
    ((left.powi(3) - root.powi(3)) / (1.0 - root.powi(3))).clamp(0.0, 1.0)
}

/// Every role a main rotor's head and blades have (what the mast takes with it).
const ROTOR_ROLES: [Role; 9] = [Role::RotorHead, Role::Blade(0), Role::Blade(1), Role::Blade(2), Role::Blade(3), Role::Blade(4), Role::Blade(5), Role::Blade(6), Role::Blade(7)];

impl Plane {
    /// The tip's flap as drawn (m, up +): the sag at rest that the rotor's
    /// speed straightens, the bending under overload, any lasting warp
    /// (`rotor_draw` draws the same).
    pub(super) fn blade_droop(&self, hs: &HeliState, rc: &Rotorcraft, k: usize) -> f64 {
        let mr = &rc.main;
        let w = hs.rotor.omega.max(0.0);
        let wc = 0.25 * mr.omega();
        let sag = -mr.sag / (1.0 + (w / wc).powi(2));
        let Some(b) = hs.rotor.blades.get(k) else { return sag };
        let sign = if b.flap >= 0.04 { 1.0 } else { -1.0 };
        let over = 0.20 * (b.bend - 0.6).clamp(0.0, 3.0) * sign * mr.radius / 5.4;
        sag + over + b.warp[0]
    }

    /// Blade `k`'s point at span fraction `x` (body frame at rest's origin,
    /// as `Spec` positions), as it flaps and bends.
    fn blade_point(&self, hs: &HeliState, rc: &Rotorcraft, k: usize, x: f64) -> DVec3 {
        let mr = &rc.main;
        let b = &hs.rotor.blades[k];
        let (k_ax, _, _) = RotorState::axes(mr);
        let (r, _) = RotorState::radial(mr, b.azimuth);
        let (_, lead) = RotorState::radial(mr, b.azimuth);
        let kink = b.kinked(x, mr.radius);
        mr.hub + (r * b.flap.cos() + k_ax * b.flap.sin()) * (mr.radius * x) + k_ax * (self.blade_droop(hs, rc, k) * x * x + kink.x) + lead * kink.y + r * kink.z
    }

    /// The forces from what is broken, before the step's motion: the rotor
    /// out of balance and out of track, and the weight of what has gone
    /// (body frame, about the CG `cg`). `g_body` is gravity in the body frame.
    pub(super) fn heli_harm_loads(&mut self, hs: &mut HeliState, rc: &Rotorcraft, cg: DVec3, g_body: DVec3, force: &mut DVec3, moment: &mut DVec3) {
        let mr = &rc.main;
        let n = hs.rotor.blades.len();
        let w = hs.rotor.omega.max(0.0);
        let (k_ax, _, _) = RotorState::axes(mr);
        let r_hub = mr.hub - cg;
        let mut s = DVec3::ZERO;
        let mut lift = DVec3::ZERO;
        hs.harm.unbalance = 0.0;
        hs.harm.track = 0.0;
        if !self.dmg.mast && n > 0 {
            let integ: f64 = hs.rotor.blades.iter().map(|b| b.integrity).sum();
            let t = hs.rotor.thrust.max(0.0);
            for k in 0..n {
                let left = self.dmg.blades[k.min(7)] as f64;
                let b = &hs.rotor.blades[k];
                let (r, lead) = RotorState::radial(mr, b.azimuth);
                // the blade's static moment (mass uniform along it), and a warped one's lag
                s += r * (mr.blade_mass * left * left * 0.5 * mr.radius) + lead * (mr.blade_mass * left * b.warp[1] * 0.5);
                // (a creased one's outer part lies closer in, and behind)
                if b.kink[0] > 0.0 && left > b.kink[0] {
                    let d = b.kinked(0.5 * (b.kink[0] + left), mr.radius);
                    s += (r * d.z + lead * d.y) * (mr.blade_mass * (left - b.kink[0]));
                }
                if integ > 1e-6 {
                    lift += r * (0.75 * mr.radius * t * (b.integrity / integ - 1.0 / n as f64));
                }
            }
            let f_unb = s * (w * w);
            let m_track = lift.cross(k_ax);
            hs.harm.unbalance = f_unb.length();
            hs.harm.track = m_track.length();
            *force += f_unb;
            *moment += r_hub.cross(f_unb) + m_track;
        }
        for &(p, m) in &hs.harm.lost {
            let f = -g_body * m;
            *force += f;
            *moment += (p - cg).cross(f);
        }
    }

    /// After the step's motion: the blades' strain and warp, their lift,
    /// a blade letting go, the mast shearing, the transmission, the engines.
    pub(super) fn heli_harm_after(&mut self, hs: &mut HeliState, rc: &'static Rotorcraft, dt: f64, ias: f64) {
        let spec = self.spec;
        let mr = &rc.main;
        let w0 = mr.omega();
        let nr = hs.rotor.omega / w0;
        let n = hs.rotor.blades.len();
        // ---- engines: a change from outside is shared out; their health, fires, overtemperature
        if (self.dmg.engine - hs.harm.engine_seen).abs() > 1e-4 {
            let k = if hs.harm.engine_seen > 1e-3 { (self.dmg.engine / hs.harm.engine_seen).clamp(0.0, 1.0) } else { 1.0 } as f64;
            for e in hs.engines.iter_mut() {
                e.health = if self.dmg.engine <= 0.0 { 0.0 } else { e.health * k };
            }
        }
        let tot_max = rc.power.oei_30s.tot + 40.0;
        let mut smoke = 0.0f32;
        let mut black = false;
        let mut notes = Vec::new();
        for (i, e) in hs.engines.iter_mut().enumerate() {
            // hotter than its shortest rating allows, it cooks itself
            if e.lit() && e.tot > tot_max {
                let before = e.health;
                e.health -= (e.tot - tot_max) / 150.0 * 0.2 * dt;
                if before >= 0.7 && e.health < 0.7 {
                    notes.push(format!("ENGINE OVERTEMP DAMAGE {}", i + 1));
                }
            }
            if e.fire {
                e.health -= 0.03 * dt;
                // fuel off: it goes out after some seconds
                if e.switch == super::Switch::Off || !e.lit() {
                    hs.harm.fire_off[i] += dt;
                    if hs.harm.fire_off[i] > 6.0 {
                        e.fire = false;
                        notes.push(format!("ENGINE FIRE OUT {}", i + 1));
                    }
                } else {
                    hs.harm.fire_off[i] = 0.0;
                }
            }
            e.health = e.health.clamp(0.0, 1.0);
            if e.health <= 0.0 && !e.failed {
                e.failed = true;
                notes.push(format!("ENGINE FAILED {}", i + 1));
            }
            let sm = if e.fire { 1.0 } else { ((1.0 - e.health) * (0.3 + 0.7 * e.ng)) as f32 };
            smoke = smoke.max(sm);
            black |= e.fire || (e.health < 0.35 && e.lit());
        }
        for nt in notes {
            self.note(nt);
        }
        let ne = hs.engines.len().max(1) as f32;
        self.dmg.engine = hs.engines.iter().map(|e| e.health as f32).sum::<f32>() / ne;
        hs.harm.engine_seen = self.dmg.engine;
        self.dmg.smoke = smoke;
        self.dmg.smoke_black = black;
        let fires: Vec<usize> = (0..hs.engines.len()).filter(|&i| hs.engines[i].fire).collect();
        for i in fires {
            if hs.harm.rand() < 30.0 * dt {
                if let Some(&x) = rc.structure.exhausts.get(i) {
                    let p = self.pos + self.rot * x;
                    let v = self.vel + self.rot * DVec3::new(x.x.signum() * 1.5, 1.0, 2.0);
                    hs.harm.emit(p, v, Fx::Fire);
                }
            }
        }

        if self.dmg.mast || n == 0 {
            hs.harm.stress = 0.0;
            for b in hs.rotor.blades.iter_mut() {
                (b.integrity, b.mass) = (0.0, 0.0);
            }
            hs.harm.grind = (hs.harm.grind - dt).max(0.0);
            return;
        }

        // ---- the blades' strain: how far past the limits, squared
        let lim = &rc.limits;
        let vne = hs.vne.max(1.0);
        let d_v = ((ias / vne - 1.05) / 0.15).max(0.0);
        let d_nr = ((nr - (lim.nr_burst - 0.08)) / 0.08).max(0.0);
        let g = self.g_load;
        let (gl, gb) = (spec.g_limit as f64, spec.g_break as f64);
        let d_g = ((g - gl) / (gb - gl).max(0.1)).max(0.0) + ((-g - 0.5) / 1.5).max(0.0);
        let d_m = ((hs.mast_frac - 1.5) / 1.5).max(0.0);
        let d_s = ((hs.rotor.stall - 0.25) / 0.25).max(0.0) * smooth(0.5, 0.8, nr);
        let common = d_v + 1.2 * d_nr + d_g + 0.8 * d_m + 0.6 * d_s;
        let mut worst = 0.0f64;
        let mut departed: Vec<usize> = Vec::new();
        for k in 0..n {
            let b = &hs.rotor.blades[k];
            let d_b = ((b.bend - 2.5) / 1.5).max(0.0);
            // (held, not a passing spike: a numerical transient breaks nothing)
            let f = &mut hs.harm.drive[k];
            *f += (common + 0.5 * d_b - *f) * (dt / 0.4).min(1.0);
            let drive = *f;
            worst = worst.max(drive);
            let rate = 0.01 * drive * drive / hs.harm.strength[k];
            let before = hs.harm.strain[k];
            hs.harm.strain[k] += rate * dt;
            let st = hs.harm.strain[k];
            if before < YIELD && st >= YIELD {
                self.note(format!("BLADE OVERSTRESSED {}", k + 1));
                hs.harm.sound(Noise::Tear(0.3));
            }
            if before < 1.0 && st >= 1.0 && self.dmg.blades[k.min(7)] > 0.08 {
                departed.push(k);
            }
            // the lasting bend, as drawn and as it flies
            let wp = hs.harm.warp(k);
            let bias = hs.harm.bias[k];
            let sc = mr.radius / 5.4;
            let b = &mut hs.rotor.blades[k];
            b.warp = [bias[0] * 0.30 * wp * sc, -(0.10 + 0.15 * bias[1]) * wp * sc, -(0.06 + 0.06 * bias[2]) * wp];
            // the live flex while it is overworked (drawn: `blade_droop`)
            b.bend += drive.min(3.0);
            let left = self.dmg.blades[k.min(7)] as f64;
            b.mass = left;
            b.integrity = lift_left(mr.root, left) * (1.0 - 0.30 * wp);
            // (creased, the part outboard of the crease lifts little and the wrong way)
            if b.kink[0] > 0.0 && b.kink[0] < left {
                let outer = b.integrity - lift_left(mr.root, b.kink[0]) * (1.0 - 0.30 * wp);
                b.integrity -= outer.max(0.0) * (1.6 * (b.kink[1].abs() + b.kink[2].abs())).min(1.0);
            }
        }
        hs.harm.stress = worst;
        for k in departed {
            // A bearingless blade most often goes at its flexbeam, else part way out.
            let at = if hs.harm.rand() < 0.5 { hs.harm.range(0.10, 0.18) } else { hs.harm.range(0.35, 0.7) };
            self.note(format!("BLADE DEPARTED {}", k + 1));
            self.break_blade(hs, rc, k, at, 1.0, None);
            hs.harm.sound(Noise::Shatter(1.6));
            hs.harm.sound(Noise::Tear(1.2));
        }

        // ---- the mounts and the mast under the imbalance
        // (fatigue, steeply: about 3 s at the mounts' rating, a few seconds
        // more at four fifths of it, an hour at a third: a tip lost to a strike
        // shakes it hard but it can be landed)
        let over = hs.harm.unbalance / rc.structure.mount;
        hs.harm.mount += over.powi(6) * dt / 3.0;
        if hs.harm.mount >= 1.0 || over > 3.0 {
            self.shear_mast(hs, rc, "IMBALANCE");
            return;
        }
        // vibration: the shaking the crew and the camera feel
        let mass = self.mass();
        let shake = hs.harm.unbalance / (mass * 9.81) * 1.6 + hs.harm.track / (mass * 9.81 * mr.radius) * 2.0 + 0.6 * worst.min(2.0);
        self.dmg.vibe += shake.min(2.5) as f32;
        let unb = (hs.harm.unbalance / rc.structure.mount).min(1.5);
        hs.harm.grind = (hs.harm.grind - 1.5 * dt).max(unb * smooth(0.05, 0.3, nr)).min(1.0);
    }

    /// Blade `k` breaks at span fraction `at`: what is outboard leaves in
    /// one piece or several (`pieces`: their speed's share kept, 1 in the air),
    /// thrown along its path. `struck`: what it hit and where (body point),
    /// for the impulse.
    fn break_blade(&mut self, hs: &mut HeliState, rc: &Rotorcraft, k: usize, at: f64, keep: f64, struck: Option<(DVec3, What)>) {
        let mr = &rc.main;
        let ki = k.min(7);
        let left = self.dmg.blades[ki] as f64;
        let at = at.clamp(0.0, left);
        if left - at < 0.02 {
            return;
        }
        let omega = hs.rotor.omega.max(0.0);
        let composite = rc.structure.composite;
        let v_c = omega * mr.radius * 0.5 * (at + left);
        // Composite: in pieces (more of them the faster); metal: one piece, bent.
        let n_pieces = if composite { 1 + (v_c > 60.0) as usize + (v_c > 140.0) as usize } else { 1 };
        let mut cuts = vec![at];
        for i in 1..n_pieces {
            let f = i as f64 / n_pieces as f64 + hs.harm.range(-0.08, 0.08);
            cuts.push(at + (left - at) * f.clamp(0.1, 0.9));
        }
        cuts.push(left);
        let (r, lead, up) = mr.blade_axes(k);
        let hub = mr.hub.as_vec3();
        let d = |x: f64| r.dot(hub) + (x * mr.radius) as f32;
        let jag = if composite { 0.09 } else { 0.03 };
        let axis = mr.shaft() * mr.direction as f32;
        for w in cuts.windows(2) {
            let (a, b) = (w[0], w[1]);
            let xc = 0.5 * (a + b);
            let inner = Tear { jag, ..Tear::new(r, d(a), -1.0) };
            let outer = if b >= 0.999 { Tear::NONE } else { Tear { jag, ..Tear::new(r, d(b), 1.0) } };
            let v = omega * mr.radius * xc * keep * hs.harm.range(0.85, 1.0);
            let kick = lead * v as f32 + up * hs.harm.range(1.0, 6.0) as f32 + r * hs.harm.range(0.0, 3.0) as f32;
            let mut req = ShedReq::new(Sel::Role(Role::Blade(ki as u8)), inner, kick, (omega * hs.harm.range(0.5, 1.0)) as f32);
            req.tear2 = outer;
            req.own2 = true;
            req.local = true;
            req.axis = Some(axis);
            self.shed.push(req);
        }
        // the splinters and the dust of it, flung along the blade's path
        let (rr, tt) = RotorState::radial(mr, hs.rotor.blades.get(k).map_or(0.0, |b| b.azimuth));
        let p_b = mr.hub + rr * (mr.radius * at);
        let pw = self.pos + self.rot * p_b;
        let n_fx = if composite { 14 } else { 5 };
        for _ in 0..n_fx {
            let s = hs.harm.range(0.2, 0.9) * omega * mr.radius * at.max(0.3);
            let v = self.vel + self.rot * (tt * s + rr * hs.harm.range(-5.0, 15.0) + DVec3::Y * hs.harm.range(0.0, 8.0));
            hs.harm.emit(pw, v, if composite { Fx::Splinters } else { Fx::Sparks });
        }
        // what it was: mass, inertia
        let m = mr.blade_mass * (left - at);
        hs.harm.inertia_lost += mr.blade_mass * mr.radius * mr.radius * (left.powi(3) - at.powi(3)) / 3.0;
        hs.harm.lost.push((mr.hub + rr * (mr.radius * 0.5 * (at + left)), m));
        let gone = at <= 0.10;
        self.dmg.blades[ki] = if gone { 0.0 } else { at as f32 };
        if let Some(b) = hs.rotor.blades.get_mut(k) {
            b.mass = if gone { 0.0 } else { at };
            if b.kink[0] >= at - 0.01 {
                b.kink = [0.0; 3];
            }
            b.integrity = if gone { 0.0 } else { lift_left(mr.root, at) * b.integrity.min(1.0) };
        }
        hs.harm.sound(Noise::Clatter((0.4 + 0.6 * (v_c / 150.0)).min(1.5) as f32));
        // the strike's impulse: the blade pushed back along its path, the rotor braked
        if let Some((p, what)) = struck {
            let v_hit = omega * mr.radius * (p - mr.hub).length() / mr.radius;
            let share = match what {
                What::Water => 0.25,
                What::Tree(_, false) => 0.08,
                What::Tree(_, true) => 0.25,
                _ => 0.35,
            };
            let up_share = if matches!(what, What::Ground | What::Building | What::Water) { 0.25 } else { 0.0 };
            self.blade_impulse(hs, rc, tt, p, (share * m * v_hit).min(1_500.0), up_share);
        }
    }

    /// A blade struck at body point `p` is pushed back along its path (`tt`
    /// the way it moves) with the impulse `j` (N s), `up_share` of it up the
    /// shaft too: it brakes the rotor, shoves the fuselage, may seize the gearbox.
    fn blade_impulse(&mut self, hs: &mut HeliState, rc: &Rotorcraft, tt: DVec3, p: DVec3, j: f64, up_share: f64) {
        let mr = &rc.main;
        {
            let (k_ax, _, _) = RotorState::axes(mr);
            let jv = -tt * j + k_ax * (j * up_share);
            let cg = DVec3::new(0.0, 0.0, (self.cg() - self.spec.cg[0]) * self.spec.mac);
            let mass = self.mass();
            self.vel += self.rot * (jv / mass);
            let dl = (mr.hub - cg).cross(jv);
            self.omega += dl / self.spec.inertia;
            let i_eff = (mr.inertia - hs.harm.inertia_lost).max(0.12 * mr.inertia);
            let dl_rotor = (p - mr.hub).cross(jv).dot(k_ax * mr.direction);
            hs.rotor.omega = (hs.rotor.omega + dl_rotor / i_eff).max(0.0);
            // what the drivetrain feels of a sudden stop (its share of the
            // rotor's deceleration, over a strike of some hundredths of a second)
            let spike = 0.12 * dl_rotor.abs() / 0.02;
            if spike > rc.structure.seize && !hs.harm.seized {
                hs.harm.seized = true;
                self.note("TRANSMISSION SEIZED");
                hs.harm.sound(Noise::Tear(1.4));
            }
        }
    }

    /// Blade `k` folds where it struck (body point `p`, span fraction `x`,
    /// at `v` m/s) instead of breaking: it takes a crease inboard of there,
    /// its outer part bent up off what it hit and swept back, and keeps it.
    /// Each further strike bends it more at the same crease.
    fn bend_blade(&mut self, hs: &mut HeliState, rc: &Rotorcraft, k: usize, x: f64, p: DVec3, v: f64) {
        let mr = &rc.main;
        let hard = (v / 200.0).min(1.0);
        let span = (x - hs.harm.range(0.08, 0.34)).clamp(0.28, 0.90);
        let up = hs.harm.range(0.14, 0.34) * (0.6 + 0.6 * hard);
        let back = hs.harm.range(0.05, 0.22) * (0.5 + hard);
        let left = self.dmg.blades[k.min(7)] as f64;
        let Some(b) = hs.rotor.blades.get_mut(k) else { return };
        let first = b.kink[0] <= 0.0;
        if first {
            b.kink[0] = span.min(left - 0.04).max(0.15);
        }
        // (the more it is folded the stiffer it is to fold further)
        let give = 1.0 / (1.0 + 1.5 * (b.kink[1] + b.kink[2]));
        b.kink[1] += up * give;
        b.kink[2] += back * give;
        let m = mr.blade_mass * (left - b.kink[0]).max(0.02);
        let (_, tt) = RotorState::radial(mr, b.azimuth);
        if first && left > 0.9 {
            self.note(format!("BLADE BENT {}", k + 1));
        }
        self.blade_impulse(hs, rc, tt, p, (0.12 * m * v).min(500.0), 0.5);
        hs.harm.sound(Noise::Tear((0.3 + 0.5 * hard) as f32));
    }

    /// What an impact with the ground does to a rotor that was still turning
    /// (the crash itself is `crash.rs`'s): whole blades snap or fold, so that
    /// the wreck lies with a wrecked rotor. Called as the wreck is made.
    pub fn heli_crash_rotor(&mut self) {
        let Some(rc) = self.spec.rotor else { return };
        let Some(mut hs) = self.heli.take() else { return };
        if !self.dmg.mast && hs.rotor.omega > 0.05 * rc.main.omega() {
            let fast = smooth(0.2, 0.9, hs.rotor.omega / rc.main.omega());
            for k in 0..hs.rotor.blades.len().min(8) {
                if self.dmg.blades[k] < 0.95 || hs.rotor.blades[k].kink[0] > 0.0 {
                    continue;
                }
                if hs.harm.rand() < 0.25 + 0.4 * fast {
                    self.dmg.blades[k] = hs.harm.range(0.25, 0.8) as f32;
                } else {
                    hs.rotor.blades[k].kink = [hs.harm.range(0.3, 0.75), hs.harm.range(-0.5, 0.6), hs.harm.range(0.1, 0.5)];
                }
            }
        }
        self.heli = Some(hs);
    }

    /// The mast shears: the rotor head leaves, with whatever is left of the blades.
    fn shear_mast(&mut self, hs: &mut HeliState, rc: &Rotorcraft, why: &str) {
        if self.dmg.mast {
            return;
        }
        let mr = &rc.main;
        let omega = hs.rotor.omega.max(0.0);
        let mut req = ShedReq::new(Sel::Roles(&ROTOR_ROLES), Tear::NONE, Vec3::new(0.0, 6.0, 0.0) + mr.shaft() * 2.0, (omega * 0.7) as f32);
        req.rigid = true;
        req.axis = Some(mr.shaft() * mr.direction as f32);
        self.shed.push(req);
        // what turned goes: the blades and the head; the fuselage is jerked round the way it turned
        let left: f64 = self.dmg.blades.iter().take(mr.blades).map(|b| *b as f64).sum();
        let m = mr.blade_mass * left + 0.25 * self.spec.groups[crate::airframe::G_PROP].1 as f64;
        hs.harm.lost.push((mr.hub, m));
        let (k_ax, _, _) = RotorState::axes(mr);
        let i_eff = (mr.inertia - hs.harm.inertia_lost).max(0.12 * mr.inertia);
        self.omega += (k_ax * (mr.direction * 0.12 * i_eff * omega)) / self.spec.inertia;
        hs.harm.inertia_lost = 0.88 * mr.inertia;
        self.dmg.mast = true;
        for b in self.dmg.blades.iter_mut() {
            *b = 0.0;
        }
        for b in hs.rotor.blades.iter_mut() {
            (b.integrity, b.mass) = (0.0, 0.0);
        }
        // unloaded, the power turbines overspeed and the engines trip
        for e in hs.engines.iter_mut() {
            if e.lit() {
                e.failed = true;
            }
        }
        self.note(format!("MAIN ROTOR SEPARATED ({why})"));
        hs.harm.sound(Noise::Tear(2.0));
        hs.harm.sound(Noise::Shatter(1.2));
        hs.harm.grind = 1.0;
    }

    /// The tail boom breaks off at body z, with the anti-torque system and the tail surfaces.
    pub(super) fn lose_boom(&mut self, hs: &mut HeliState, rc: &Rotorcraft, z: f64, why: &str) {
        if self.dmg.tail.is_some() {
            return;
        }
        let [a, b] = self.spec.tail.break_z;
        self.snap_tail((z as f32).clamp(a, b), why);
        self.dmg.tail_rotor = 0.0;
        hs.harm.lost.push((rc.structure.tail_cg, self.spec.groups[crate::airframe::G_TAIL].1 as f64));
        hs.harm.sound(Noise::Tear(1.6));
    }

    /// The Fenestron's fan or the tail rotor is destroyed: no more anti-torque.
    pub(super) fn lose_fan(&mut self, hs: &mut HeliState, rc: &Rotorcraft, why: &str) {
        if self.dmg.tail_rotor <= 0.0 || self.dmg.tail.is_some() {
            return;
        }
        self.dmg.tail_rotor = 0.0;
        let name = if rc.anti.kind == AntiTorqueKind::Fenestron { "FENESTRON" } else { "TAIL ROTOR" };
        self.note(format!("{name} DESTROYED ({why})"));
        let at = self.pos + self.rot * rc.anti.at;
        let w = hs.rotor.omega * rc.anti.gearing * rc.anti.radius;
        for _ in 0..16 {
            let d = DVec3::new(hs.harm.range(-1.0, 1.0), hs.harm.range(-1.0, 1.0), hs.harm.range(-0.3, 0.3)).normalize_or_zero();
            let v = self.vel + self.rot * (d * w * hs.harm.range(0.2, 0.6) + DVec3::X * hs.harm.range(-20.0, 20.0));
            hs.harm.emit(at, v, if rc.structure.composite { Fx::Splinters } else { Fx::Sparks });
        }
        hs.harm.sound(Noise::Shatter(0.9));
        hs.harm.sound(Noise::Strike(0.7));
    }

    /// Engine `i` takes damage (`how` of its health), from debris or a blow.
    fn heli_engine_hit(&mut self, hs: &mut HeliState, i: usize, how: f64, why: &str) {
        let fire = hs.harm.rand() < 0.35 * how;
        let Some(e) = hs.engines.get_mut(i) else { return };
        if e.health <= 0.0 {
            return;
        }
        e.health = (e.health - how).max(0.0);
        let burn = fire && e.lit() && !e.fire;
        if burn {
            e.fire = true;
        }
        self.note(format!("ENGINE DAMAGED {} ({why})", i + 1));
        if burn {
            self.note(format!("ENGINE FIRE {}", i + 1));
        }
    }

    /// The blades, the hub and the tail boom against the ground, water,
    /// buildings and trees (each step, from the ground model).
    pub(super) fn heli_strikes(&mut self, hs: &mut HeliState, rc: &'static Rotorcraft, world: &World, cg: DVec3, dt: f64) {
        let mr = &rc.main;
        for c in hs.harm.cool.iter_mut() {
            *c -= dt;
        }
        if self.dmg.mast {
            return;
        }
        let w0 = mr.omega();
        let omega = hs.rotor.omega.max(0.0);
        let (pos0, rot0) = (self.pos, self.rot);
        let world_at = move |p: DVec3| pos0 + rot0 * (p - cg);
        let hub_w = world_at(mr.hub);
        let (hla, hlo, hh) = geo::pos_to_lla(hub_w);
        let Some(gnd) = world.ground(hla, hlo) else { return };
        let hub_agl = hh - gnd.h;
        // The hub itself into the ground or a building: the mast goes.
        let into_bld = world.building(hla, hlo).is_some_and(|b| hh < b.top && hh > b.base);
        if (hub_agl < 0.0 || into_bld) && omega > 0.05 * w0 {
            self.note(format!("ROTOR HEAD STRUCK ({})", if into_bld { "BUILDING" } else { "GROUND" }));
            self.shear_mast(hs, rc, "STRIKE");
            return;
        }
        let low = hub_agl < mr.radius + 2.0;
        // trees near enough to reach (looked for every twelfth step, while low)
        if hub_agl < 45.0 {
            if hs.harm.scan == 0 {
                hs.harm.trees.0.clear();
                world.trees_near(hub_w, mr.radius + 25.0, &mut hs.harm.trees.0);
            }
            hs.harm.scan = (hs.harm.scan + 1) % 12;
        } else if !hs.harm.trees.0.is_empty() {
            hs.harm.trees.0.clear();
        }
        let up_w = hub_w.normalize();
        let (e, nn, _) = geo::enu(hub_w);
        let near_bld = [DVec3::ZERO, e, -e, nn, -nn].iter().any(|d| {
            let (la, lo, _) = geo::pos_to_lla(hub_w + *d * mr.radius);
            world.building(la, lo).is_some_and(|b| b.top > hh - mr.radius - 1.5 && b.base < hh + 1.5)
        });
        let trees = !hs.harm.trees.0.is_empty();
        let spinning = omega > 0.08 * w0;
        if !spinning {
            return;
        }
        let n = hs.rotor.blades.len();
        for k in 0..n {
            let left = self.dmg.blades[k.min(7)] as f64;
            if left <= 0.08 || hs.harm.cool[k] > 0.0 {
                continue;
            }
            let x0 = 0.12;
            let mut hit: Option<(f64, What, DVec3)> = None;
            for i in 0..8 {
                let x = x0 + (left - x0) * i as f64 / 7.0;
                let pb = self.blade_point(hs, rc, k, x);
                // over the tail: the cowlings and the boom under the disc
                if let Some(z) = boom_under(rc, pb) {
                    hit = Some((x, What::Boom(z), pb));
                    break;
                }
                if !(low || trees || near_bld) {
                    continue;
                }
                let pw = world_at(pb);
                let (la, lo, ph) = geo::pos_to_lla(pw);
                if low {
                    if let Some(g) = world.ground(la, lo) {
                        if ph < g.h {
                            hit = Some((x, if g.water { What::Water } else { What::Ground }, pb));
                            break;
                        }
                    }
                }
                if near_bld {
                    if let Some(b) = world.building(la, lo) {
                        if ph < b.top && ph > b.base - 1.0 {
                            hit = Some((x, What::Building, pb));
                            break;
                        }
                    }
                }
                if trees {
                    for (ti, t) in hs.harm.trees.0.iter().enumerate() {
                        if hs.harm.cut.contains(&(t.tile, t.idx)) {
                            continue;
                        }
                        let tu = t.pos.normalize();
                        let d = pw - t.pos;
                        let hgt = d.dot(tu);
                        if hgt < 0.0 || hgt > t.height {
                            continue;
                        }
                        let rad = (d - tu * hgt).length();
                        let (cc, ch) = ((t.crown_base + t.height) * 0.5, ((t.height - t.crown_base) * 0.5).max(0.5));
                        let core = ((rad / t.crown_r.max(0.5)).powi(2) + ((hgt - cc) / ch).powi(2)).sqrt();
                        let trunk = rad < t.trunk_r + 0.15 || core < 0.35;
                        if trunk || core < 0.85 {
                            hit = Some((x, What::Tree(ti, trunk), pb));
                            break;
                        }
                    }
                    if hit.is_some() {
                        break;
                    }
                }
            }
            let Some((x, what, pb)) = hit else { continue };
            hs.harm.cool[k] = 0.04;
            let v_rel = omega * mr.radius * x;
            if v_rel < 8.0 {
                // turning slowly: it only flexes against it, and drags
                hs.rotor.omega *= 0.995;
                hs.harm.grind = hs.harm.grind.max(0.3);
                continue;
            }
            let why = match what {
                What::Ground => "GROUND",
                What::Water => "WATER",
                What::Building => "BUILDING",
                What::Tree(..) => "TREE",
                What::Boom(_) => "TAIL BOOM",
            };
            if !hs.harm.struck {
                hs.harm.struck = true;
                self.note(format!("ROTOR STRIKE ({why})"));
            }
            let composite = rc.structure.composite;
            let fast = smooth(20.0, 160.0, v_rel);
            // Grazing it, or with the rotor already slowed, the blade folds
            // rather than breaks (composite ones too: the skins crease and the
            // glass fibre spar holds it on); deep in and fast, or bent past
            // what it can take, it goes. Water and the tail boom break it.
            let bent = hs.rotor.blades[k].kink;
            let blow = v_rel / 170.0 * (0.75 + 2.0 * (left - x)) * hs.harm.range(0.6, 1.3);
            if matches!(what, What::Ground | What::Building | What::Tree(_, true)) && blow < if composite { 0.95 } else { 1.3 } && bent[1] + bent[2] < 1.8 - 0.8 * fast && left > 0.35 {
                self.bend_blade(hs, rc, k, x, pb, v_rel);
                let pw = world_at(pb);
                hs.harm.sound(Noise::Strike((v_rel / 180.0).clamp(0.15, 1.2) as f32));
                let (_, tt) = RotorState::radial(mr, hs.rotor.blades[k].azimuth);
                for _ in 0..5 {
                    let v = self.rot * (tt * (v_rel * hs.harm.range(0.05, 0.2))) + up_w * hs.harm.range(1.0, 6.0);
                    let soil = matches!(what, What::Ground);
                    if soil {
                        self.dirt.push((pw, v, 2.0));
                    }
                    hs.harm.emit(pw, v, if soil { Fx::Dirt } else { Fx::Sparks });
                }
                continue;
            }
            // where it gives: back from the strike (shattering further the faster), or near it
            let at = match what {
                What::Tree(_, false) => (x + hs.harm.range(0.0, 0.08)).max(left - hs.harm.range(0.04, 0.15)),
                _ if composite => x - hs.harm.range(0.02, 0.10) - hs.harm.range(0.0, 0.25) * fast,
                _ => x - 0.02,
            }
            .max(0.06)
            .min(left - 0.02);
            let keep = match what {
                What::Water => 0.35,
                What::Ground => hs.harm.range(0.45, 0.85),
                What::Building => hs.harm.range(0.4, 0.7),
                _ => hs.harm.range(0.7, 0.95),
            };
            let was = left;
            self.break_blade(hs, rc, k, at, keep, Some((pb, what)));
            if self.dmg.blades[k.min(7)] as f64 <= 0.08 || was - at > 0.3 {
                self.note(format!("BLADE {} {}", if composite { "SHATTERED" } else { "BROKEN" }, k + 1));
            }
            let pw = world_at(pb);
            let s = (v_rel / 150.0).clamp(0.2, 2.0) as f32;
            hs.harm.sound(Noise::Strike(s));
            if composite {
                hs.harm.sound(Noise::Shatter(s));
            }
            let (_, tt) = RotorState::radial(mr, hs.rotor.blades[k].azimuth);
            match what {
                What::Ground => {
                    for _ in 0..6 {
                        let v = self.rot * (tt * (v_rel * hs.harm.range(0.05, 0.25))) + up_w * hs.harm.range(2.0, 9.0);
                        self.dirt.push((pw, v, 3.0));
                        hs.harm.emit(pw, v, Fx::Dirt);
                    }
                }
                What::Water => {
                    for _ in 0..10 {
                        let v = self.rot * (tt * (v_rel * hs.harm.range(0.05, 0.3))) + up_w * hs.harm.range(3.0, 12.0);
                        hs.harm.emit(pw, v, Fx::Spray);
                    }
                }
                What::Building => {
                    for _ in 0..8 {
                        let v = self.rot * (tt * (v_rel * hs.harm.range(0.05, 0.3))) + up_w * hs.harm.range(0.0, 5.0);
                        hs.harm.emit(pw, v, Fx::Sparks);
                    }
                    hs.harm.sound(Noise::Tear(0.6));
                }
                What::Tree(ti, trunk) => {
                    for _ in 0..12 {
                        let v = self.rot * (tt * (v_rel * hs.harm.range(0.05, 0.2))) + up_w * hs.harm.range(0.0, 4.0);
                        hs.harm.emit(pw, v, Fx::Leaves);
                    }
                    if let Some(t) = hs.harm.trees.0.get(ti).cloned() {
                        // cut through: the tree goes over (the game knocks it down)
                        if trunk || hs.harm.rand() < 0.3 {
                            hs.harm.cut.push((t.tile, t.idx));
                            self.tree_hits.push(t);
                        }
                    }
                }
                What::Boom(z) => {
                    hs.harm.sound(Noise::Tear(0.9));
                    for _ in 0..8 {
                        let v = self.vel + self.rot * (tt * (v_rel * hs.harm.range(0.05, 0.3)));
                        hs.harm.emit(pw, v, Fx::Sparks);
                    }
                    // the boom (thin, aft of the cowlings) is cut through; over the cowlings the engines take it
                    let boom_from = rc.structure.boom.iter().find(|b| b.2 < 0.3).map_or(2.6, |b| b.0);
                    if z >= boom_from && (fast > 0.3 || hs.harm.rand() < 0.5) {
                        self.lose_boom(hs, rc, z, "BLADE STRIKE");
                    } else if z < boom_from {
                        // (the engine whose intake is nearest the strike: the debris goes in there)
                        let ins = rc.structure.intakes;
                        let i = (0..ins.len()).min_by(|&a, &b| (ins[a] - pb).length().total_cmp(&(ins[b] - pb).length())).unwrap_or(0).min(hs.engines.len().saturating_sub(1));
                        let how = hs.harm.range(0.2, 0.6);
                        self.heli_engine_hit(hs, i, how, "BLADE STRIKE");
                    }
                }
            }
            // debris into an intake (they are just under the disc)
            if omega > 0.5 * w0 && hs.harm.rand() < 0.12 {
                let i = (hs.harm.rand() * hs.engines.len() as f64) as usize;
                let how = hs.harm.range(0.15, 0.6);
                self.heli_engine_hit(hs, i.min(hs.engines.len().saturating_sub(1)), how, "FOD");
            }
        }
    }

    /// The skids met the ground at `vn` (m/s, down +) on `side` (0 left, 1
    /// right): past the limit drop they spread, past the reserve energy they
    /// collapse. Returns the share of the sink speed they took out.
    pub(super) fn skid_sink(&mut self, rc: &Rotorcraft, side: usize, vn: f64) -> f64 {
        let [lim, reserve, collapse] = rc.structure.sink;
        if vn <= lim {
            return 0.0;
        }
        let s = side.min(1);
        let before = self.dmg.skid[s];
        let add = 0.18 * smooth(lim, reserve, vn) + 0.12 * smooth(reserve, collapse, vn);
        let sag = if vn >= collapse { SKID_COLLAPSED } else { (before + add as f32).min(SKID_COLLAPSED * 0.8) };
        self.dmg.skid[s] = sag.max(before);
        let lr = if s == 0 { "LEFT" } else { "RIGHT" };
        if sag >= SKID_COLLAPSED && before < SKID_COLLAPSED {
            self.note(format!("{lr} SKID COLLAPSED (HARD LANDING)"));
        } else if before <= 0.01 {
            self.note(format!("{lr} SKID SPREAD (HARD LANDING)"));
        }
        self.dmg.vibe += 1.0;
        // what the yielding tubes soak up
        (0.25 + 0.25 * smooth(reserve, collapse, vn)).min(0.5)
    }
}

impl Plane {
    /// The skid on `side` (0 left, 1 right; its legs `front` and `rear`) is
    /// torn off at `at` (world): its cross tubes snap at the cabin and it
    /// goes with their outer halves, and that side comes down on the belly.
    pub(super) fn tear_skid(&mut self, hs: &mut HeliState, side: usize, front: usize, rear: usize, at: DVec3, why: &str) {
        self.dmg.gear[front] = false;
        self.dmg.gear[rear] = false;
        self.dmg.skid[side] = SKID_COLLAPSED;
        let sx = if side == 0 { -1.0f32 } else { 1.0 };
        // (flung out and back, tumbling)
        let mut req = ShedReq::new(Sel::Role(Role::Gear(front as u8)), Tear::NONE, Vec3::new(sx * 1.6, -0.4, 1.8), 3.5);
        req.rigid = true;
        self.shed.push(req);
        let lr = if side == 0 { "LEFT" } else { "RIGHT" };
        self.note(format!("{lr} SKID TORN OFF ({why})"));
        let up = self.pos.normalize();
        for k in 0..10 {
            let d = DVec3::new(hs.harm.range(-1.0, 1.0), hs.harm.range(0.2, 1.0), hs.harm.range(-1.0, 1.0));
            hs.harm.emit(at, self.vel * 0.5 + self.rot * d * 3.0 + up, if k % 2 == 0 { Fx::Sparks } else { Fx::Dirt });
        }
        hs.harm.sound(Noise::Tear(1.2));
        hs.harm.sound(Noise::Clatter(0.8));
        self.dmg.vibe += 1.5;
    }
}

/// The lowest straight line over a stiff tube's points, `(z, depth)` (m;
/// depth < 0 is clear of the ground), read at `at` (two body stations):
/// how far the ground pushes the tube up there. (The line through two of
/// them, or level through one, that no point stands above and that is
/// lowest midway between the stations.)
pub(super) fn support(pts: &[(f64, f64)], at: [f64; 2]) -> [f64; 2] {
    if pts.is_empty() {
        return [0.0; 2];
    }
    let mid = 0.5 * (at[0] + at[1]);
    let over = |a: f64, b: f64| pts.iter().all(|&(z, d)| a + b * (z - mid) >= d - 1e-9);
    let mut best: Option<(f64, f64)> = None;
    let mut take = |a: f64, b: f64| {
        // (of lines as low midway, the flattest: a tube balanced on one bump lies level)
        if over(a, b) && best.is_none_or(|(ba, bb)| a < ba - 1e-9 || (a < ba + 1e-9 && b.abs() < bb.abs())) {
            best = Some((a, b));
        }
    };
    for (i, &(z0, d0)) in pts.iter().enumerate() {
        take(d0, 0.0);
        for &(z1, d1) in &pts[i + 1..] {
            if (z1 - z0).abs() > 0.05 {
                let b = (d1 - d0) / (z1 - z0);
                take(d0 + b * (mid - z0), b);
            }
        }
    }
    let (a, b) = best.unwrap_or((pts.iter().map(|p| p.1).fold(f64::MIN, f64::max), 0.0));
    [a + b * (at[0] - mid), a + b * (at[1] - mid)]
}

/// The cowlings' or the boom's top under body point `p`, if `p` is in it:
/// its station z.
fn boom_under(rc: &Rotorcraft, p: DVec3) -> Option<f64> {
    let b = rc.structure.boom;
    if b.len() < 2 || p.z < b[0].0 || p.z > b[b.len() - 1].0 {
        return None;
    }
    let i = b.windows(2).position(|w| p.z >= w[0].0 && p.z <= w[1].0)?;
    let (a, c) = (b[i], b[i + 1]);
    let t = (p.z - a.0) / (c.0 - a.0).max(1e-6);
    let top = a.1 + (c.1 - a.1) * t;
    let half = a.2 + (c.2 - a.2) * t;
    (p.y < top && p.x.abs() < half && p.y > top - 1.2).then_some(p.z)
}

impl Plane {
    /// A helicopter on its side or without its rotor: a wreck waiting to come
    /// to rest (its touchdowns are not landings).
    pub fn heli_wrecked(&self) -> bool {
        self.heli().is_some_and(|h| h.harm.wrecked.is_some()) || (self.spec.rotor.is_some() && self.dmg.mast)
    }

    /// Where smoke from a damaged engine comes out (body frame): a
    /// helicopter's worst engine's exhaust, else the light single's.
    pub fn smoke_at(&self) -> DVec3 {
        if let (Some(rc), Some(h)) = (self.spec.rotor, self.heli()) {
            let worst = (0..h.engines.len()).min_by(|&a, &b| {
                let k = |i: usize| h.engines[i].health - if h.engines[i].fire { 2.0 } else { 0.0 };
                k(a).total_cmp(&k(b))
            });
            if let Some(&x) = worst.and_then(|i| rc.structure.exhausts.get(i)) {
                return x;
            }
        }
        DVec3::new(0.335, -0.75, -2.10)
    }
}

impl Plane {
    /// `Damage::apply_spec` (`--damage`), and for a helicopter also
    /// (comma-separated): `warp=S` every blade strained to S (0..1: bent past
    /// 0.25, about to go near 1), `warpK=S` blade K alone; `bend=A`/`bendK=A`
    /// creased by a strike and bent up A rad; `fire1`/`fire2` an
    /// engine burning; `eng1=H`/`eng2=H` an engine's health; `seized` the
    /// transmission; `crash=NAME` (`--heli-crash`) a crash scenario from
    /// where it starts: `rotor-strike` (hovering, rolled 40° right: the disc
    /// meets the ground; start 3 m up), `hard-landing` (sinking 3.6 m/s, the
    /// collective lowered: the skids spread), `collapse` (5.2 m/s: they collapse),
    /// `tail-strike` (35° nose up, backing into the ground), `skid-tear`
    /// (sliding sideways at 8 m/s onto the ground: the leading skid digs in
    /// and is torn off), `rollover`
    /// (rolled 12° and sliding sideways on the skids: a dynamic rollover),
    /// `overspeed` (diving at 1.3 VNE: the blades warp, then go).
    pub fn apply_damage(&mut self, spec: &str) {
        self.dmg.apply_spec(spec);
        let Some(rc) = self.spec.rotor else { return };
        let mut hs = self.heli.take().unwrap_or_else(|| Box::new(HeliState::new(rc)));
        let mr = &rc.main;
        // blades already short: their mass and inertia gone
        hs.harm.inertia_lost = 0.0;
        hs.harm.lost.clear();
        for k in 0..mr.blades.min(8) {
            let left = if self.dmg.mast { 0.0 } else { self.dmg.blades[k] as f64 };
            hs.harm.inertia_lost += mr.blade_mass * mr.radius * mr.radius * (1.0 - left.powi(3)) / 3.0;
            if let Some(b) = hs.rotor.blades.get_mut(k) {
                b.mass = left;
                b.integrity = lift_left(mr.root, left);
            }
        }
        let mut scenario = None;
        for item in spec.split(',') {
            let (k, v) = item.split_once('=').unwrap_or((item, "1"));
            let (k, v) = (k.trim(), v.trim());
            let x: f64 = v.parse().unwrap_or(1.0);
            match k {
                "warp" => hs.harm.strain.iter_mut().for_each(|s| *s = x.clamp(0.0, 0.99)),
                w if w.starts_with("warp") => {
                    // (blades counted from 1, as the engines are)
                    if let Some(s) = w[4..].parse::<usize>().ok().and_then(|i| hs.harm.strain.get_mut(i.saturating_sub(1))) {
                        *s = x.clamp(0.0, 0.99);
                    }
                }
                // (a creased blade, for pictures: `bend3=0.6` blade 3 bent up that far, rad)
                w if w.starts_with("bend") => {
                    let one = w[4..].parse::<usize>().ok();
                    for (i, b) in hs.rotor.blades.iter_mut().enumerate() {
                        if one.is_none_or(|o| o == i + 1) {
                            b.kink = [0.45 + 0.07 * (i % 4) as f64, x.clamp(-1.2, 1.2), 0.5 * x.abs().min(1.2)];
                        }
                    }
                }
                f if f.starts_with("fire") => {
                    if let Some(e) = f[4..].parse::<usize>().ok().and_then(|i| hs.engines.get_mut(i.saturating_sub(1))) {
                        e.fire = true;
                        e.health = e.health.min(0.5);
                    }
                }
                e if e.starts_with("eng") && e.len() > 3 => {
                    if let Some(e) = e[3..].parse::<usize>().ok().and_then(|i| hs.engines.get_mut(i.saturating_sub(1))) {
                        e.health = x.clamp(0.0, 1.0);
                    }
                }
                "seized" => hs.harm.seized = true,
                "crash" => scenario = Some(v.to_string()),
                _ => {}
            }
        }
        hs.harm.engine_seen = hs.engines.iter().map(|e| e.health as f32).sum::<f32>() / hs.engines.len().max(1) as f32;
        self.dmg.engine = hs.harm.engine_seen;
        self.heli = Some(hs);
        if let Some(s) = scenario {
            self.heli_scenario(rc, &s);
        }
    }

    /// Set up crash scenario `name` (see `apply_damage`) from where it is.
    fn heli_scenario(&mut self, rc: &'static Rotorcraft, name: &str) {
        let up = self.pos.normalize();
        let fwd = self.rot * DVec3::NEG_Z;
        let f = (fwd - up * fwd.dot(up)).normalize_or_zero();
        let f = if f.length_squared() < 0.5 { up.any_orthonormal_vector() } else { f };
        let vne = rc.limits.vne_at(0.0);
        let speed = if name == "overspeed" { vne * 1.3 } else { 0.0 };
        self.heli_air_start(rc, f, up, speed);
        let right = f.cross(up);
        let roll = |deg: f64| glam::DQuat::from_axis_angle(-f, deg.to_radians());
        let pitch = |deg: f64| glam::DQuat::from_axis_angle(right, deg.to_radians());
        self.omega = DVec3::ZERO;
        match name {
            "rotor-strike" => {
                self.rot = roll(40.0) * self.rot;
                self.vel = right * 2.0 - up * 0.5;
            }
            // (the collective lowered: it stays down; ground effect takes a little off the sink)
            "hard-landing" => {
                self.vel = -up * 3.6;
                self.throttle *= 0.7;
            }
            "collapse" => {
                self.vel = -up * 5.2;
                self.throttle *= 0.7;
            }
            // (upright, the collective lowered, drifting left fast: the left skid leads)
            "skid-tear" => {
                self.vel = -right * 8.0 - up * 2.0;
                self.throttle *= 0.5;
            }
            "tail-strike" => {
                self.rot = pitch(35.0) * self.rot;
                self.vel = -f * 3.0 - up * 2.5;
            }
            "rollover" => {
                // (the left skid on the ground where the skids were, leaning
                // 10° onto it, drifting that way, light on the skids with the
                // cyclic held left: the left one catches and the rotor's
                // thrust rolls it over it)
                let low = |p: &Plane| self.spec.gear.iter().map(|l| (p.rot * (l.at - self.spec.gear[0].at * 0.0)).dot(up)).fold(f64::MAX, f64::min);
                let before = low(self);
                self.rot = roll(10.0) * self.rot;
                self.pos += up * (before - low(self));
                self.vel = -right * 3.0;
                self.throttle *= 0.9;
                // (the pilot's error: the SAS off, the cyclic held over to the left)
                if let Some(h) = self.heli.as_deref_mut() {
                    h.afcs.sas = false;
                    h.afcs.att = None;
                    h.trim.z -= 0.35;
                }
            }
            "overspeed" => {
                self.rot = pitch(-8.0) * self.rot;
                self.vel = f * speed;
            }
            _ => {}
        }
    }
}
