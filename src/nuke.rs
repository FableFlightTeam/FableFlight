//! Atmospheric thermonuclear detonation physics, kinematics, lighting, and GPU
//! state for the volumetric nuclear cloud shader (`src/shaders/nuke.wgsl`), the
//! weather clouds it blows away (common.wgsl `nuke_cloud`), the fires its heat
//! starts on the ground (common.wgsl `nuke_ground`), and what its light, heat,
//! blast and winds do to the aircraft (game/frame.rs, plane.rs `blast_wave`).
//!
//! Built at true scale from Glasstone & Dolan, *The Effects of Nuclear
//! Weapons* (3rd ed., 1977, "G&D" below), with historical US atmospheric test
//! footage (Ivy, Castle, Redwing, Hardtack) for the look. For the B83-1's
//! 1.2 Mt near-surface burst this gives:
//!
//! | quantity                          | here           | reference                                    |
//! |-----------------------------------|----------------|----------------------------------------------|
//! | max fireball radius               | ~1.2 km        | G&D 2.12: 1 Mt air burst ~5,700 ft dia. at ~10 s, x W^0.4; x2^0.4 for a surface burst |
//! | second thermal maximum            | ~0.94 s        | G&D eq. 7.86: t_max = 0.0417 W^0.44 s        |
//! | thermal pulse                     | 80% by ~10 s   | G&D 7.88: ~20% by t_max, ~80% by 10 t_max    |
//! | shock front at 10 s / 50 s        | ~5.0 / ~20 km  | G&D 3.?: 1 Mt, ~3 mi at 10 s, ~12 mi at 50 s |
//! | 5 psi / 2 psi (sea level)         | ~5.3 / ~8.5 km | Kinney-Graham fit, 50% blast yield, doubled by the surface |
//! | cloud top at 1 / 4 / 10 min       | ~6 / ~14 / ~19 km | G&D table 2.15 (1 Mt: 4.5 mi at 1 min, 7.7 mi at 4 min) and fig. 2.16 |
//! | stabilised cloud radius           | ~10 km         | G&D fig. 2.16 (estimate read off the figure) |
//! | fires started (>~10 cal/cm²)      | ~11 km         | G&D table 7.40 / eq. 7.93, 20% thermal partition for a surface burst |
//!
//! The rise, spread and stem are smooth fits through those points, not a
//! cloud-physics model: expect them to be within ~15-25%, and less sure for
//! yields far from a megaton. Visual phenomenology: double light flash,
//! fireball expanding then lifting into a rolling toroidal cap, suction stem,
//! Mach-stem dust skirt (or base surge over water), shock shell, Wilson
//! condensation dome, condensation collars and the ice cap (pileus) the rising
//! cloud pushes up ahead of it.
//!
//! Effects on the aircraft (game/frame.rs): the thermal pulse is integrated
//! over its real duration while the aircraft moves; the shock arrives after
//! its real travel time with the Kinney-Graham peak overpressure (Sachs
//! scaled for altitude), followed by the blast wind (Rankine-Hugoniot
//! particle velocity, Friedlander decay with its reverse negative phase);
//! the fireball's updraft, the turbulence inside the cloud and the afterwinds
//! drawn in along the ground act through `Nukes::wind_at`. Flying into the
//! fireball, a dose of heat past ~75 cal/cm² or overpressure past ~5 psi
//! breaks the aircraft up (plane.rs `blast_wave`, `thermal_flash`).

use crate::geo;
use bytemuck::{Pod, Zeroable};
use glam::{DVec3, Vec3};

/// Maximum simultaneous nuclear detonations rendered on the GPU.
pub const MAX_NUKES: usize = 4;

/// How long a mushroom cloud lingers before fading out completely (s). A real
/// one stays visible for an hour or more, drifting off as a sheared sheet; it
/// is kept for twenty minutes, which covers the stabilised cloud.
pub const MAX_AGE: f64 = 1200.0;

/// vec4s per detonation in Globals.nuke (common.wgsl `nuke_cloud`, `nuke_ground`).
pub const G_ROWS: usize = 5;

/// Heat doses (cal/cm²) at which the airframe suffers a new stage of thermal
/// damage (plane.rs `thermal_flash`): paint scorched, canopy crazed and
/// sealant / composite skin charring, skin buckling and fires, structural
/// failure. After G&D table 7.35 / 12.? for thin aluminium and paint, with
/// the B-2's composite skin taken as comparable (an estimate).
pub const HEAT_STAGES: [f64; 4] = [8.0, 20.0, 40.0, 75.0];

/// GPU buffer layout for one nuclear detonation (matches `nuke.wgsl` `Nuke`).
#[repr(C)]
#[derive(Copy, Clone, Default, Pod, Zeroable)]
pub struct GpuNuke {
    /// xyz ground zero relative to camera (m), w age (s, < 0 = inactive)
    pub pos: [f32; 4],
    /// xyz local planet up unit vector, w yield (kt)
    pub up: [f32; 4],
    /// xyz local east unit vector, w initial burst height AGL (m)
    pub east: [f32; 4],
    /// xyz local north unit vector, w water flag (0 land, 1 water)
    pub north: [f32; 4],
    /// x cap centre height AGL (m), y cap outer radius (m), z cap vertical half-thickness (m), w fireball radius (m)
    pub cap: [f32; 4],
    /// x shockwave sphere radius (m), y Wilson dome radius (m), z Wilson dome opacity 0..1, w ground skirt radius (m)
    pub wave: [f32; 4],
    /// x double-flash intensity (0..1.5), y core temperature (kelvin), z stem waist radius (m), w random seed
    pub glow: [f32; 4],
    /// xy horizontal wind drift of cap (east, north, m), z fade 0..1 (end of life), w bounding sphere radius (m)
    pub wind: [f32; 4],
    /// x morphology time scale (time to the fireball's maximum / 2.4 s), y its
    /// square root, z ice cap (pileus) opacity 0..1, w how much the fireball
    /// touches the surface (0 high air burst .. 1 surface burst)
    pub ext: [f32; 4],
    /// x ground firestorm radius (m), y ground firestorm intensity (0..1),
    /// z maximum fireball radius (m), w 5-psi heavy blast radius (m, 0 water)
    pub fire: [f32; 4],
}

/// Uniform block uploaded every frame (matches `nuke.wgsl` `NukeUniform`).
#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
pub struct NukeUniform {
    /// x active count (0..=MAX_NUKES), y count with visible volumetric cloud, zw unused
    pub head: [f32; 4],
    pub nukes: [GpuNuke; MAX_NUKES],
}

impl Default for NukeUniform {
    fn default() -> Self {
        let mut nukes = [GpuNuke::default(); MAX_NUKES];
        for n in &mut nukes {
            n.pos[3] = -1.0;
        }
        Self { head: [0.0; 4], nukes }
    }
}

/// Shockwave arrival event on the player aircraft or camera.
#[derive(Clone, Copy, Debug)]
pub struct ShockHit {
    /// Unit vector from detonation toward the receiver (planet frame).
    pub dir: DVec3,
    /// Distance from burst centre (m).
    pub dist: f64,
    /// Yield (kt).
    pub yield_kt: f32,
    /// Peak side-on overpressure at the receiver (psi).
    pub psi: f32,
    /// Scaled severity for shaking and sound (0.05..3; 1 = violent jolt).
    pub severity: f32,
}

/// The aircraft's heat dose crossed one of `HEAT_STAGES` (or it flew into the fireball).
#[derive(Clone, Copy, Debug)]
pub struct HeatHit {
    /// 1..=4: the stage reached (4 = the structure fails).
    pub stage: u8,
    /// Dose received so far from this detonation (cal/cm²).
    pub cal: f32,
    /// Flew into the fireball itself.
    pub engulfed: bool,
}

/// What one step of the detonations did to the aircraft and the camera.
#[derive(Default)]
pub struct StepOut {
    pub plane_shock: Vec<ShockHit>,
    pub cam_shock: Vec<ShockHit>,
    pub plane_heat: Vec<HeatHit>,
}

/// One active nuclear detonation in the world.
#[derive(Clone, Debug)]
pub struct Detonation {
    /// Burst centre in planet-centred coordinates (m).
    pub pos: DVec3,
    /// Ground zero directly beneath `pos` (m).
    pub ground: DVec3,
    /// Local ENU basis at ground zero.
    pub east: DVec3,
    pub north: DVec3,
    pub up: DVec3,
    /// Burst height above ground zero (m).
    pub burst_h: f64,
    /// True over sea / lake (water plume & mist surge instead of earth dust).
    pub water: bool,
    /// Yield in kilotons TNT (e.g. 1200.0 for B83-1).
    pub yield_kt: f32,
    /// Elapsed simulation time since detonation (s).
    pub age: f64,
    /// Accumulated horizontal wind drift of the high-altitude cap (east, north, m).
    pub drift: [f64; 2],
    /// Random seed for noise variation across multiple detonations.
    pub seed: f32,
    /// Whether the expanding shockwave has already hit the aircraft / camera.
    pub shock_hit_plane: bool,
    pub shock_hit_cam: bool,
    /// Heat dose the aircraft has taken from this detonation (cal/cm²), and
    /// the last of `HEAT_STAGES` it passed.
    pub heat_plane: f64,
    pub heat_stage: u8,
    /// The weather clouds' drift (weather.rs `cloud_off`) when it went off:
    /// the hole blown in them drifts on with them (None until first seen).
    pub cloud_off0: Option<DVec3>,
    /// Cached ground firestorm radius (m, ~10 cal/cm²; 0 over water).
    pub fire_r_max: f64,
    /// Cached sea-level 5-psi severe blast devastation radius (m; 0 over water).
    pub r5_blast: f64,
}

impl Detonation {
    pub fn new(pos: DVec3, ground: DVec3, water: bool, yield_kt: f32, seed: f32) -> Self {
        let (east, north, up) = geo::enu(ground);
        let burst_h = (pos - ground).dot(up).max(2.0);
        let mut d = Self {
            pos,
            ground,
            east,
            north,
            up,
            burst_h,
            water,
            yield_kt: yield_kt.max(0.01),
            age: 0.0,
            drift: [0.0, 0.0],
            seed,
            shock_hit_plane: false,
            shock_hit_cam: false,
            heat_plane: 0.0,
            heat_stage: 0,
            cloud_off0: None,
            fire_r_max: 0.0,
            r5_blast: 0.0,
        };
        if !water {
            d.fire_r_max = d.compute_fire_radius();
            d.r5_blast = d.compute_blast_5psi_radius();
        }
        d
    }

    /// Yield in megatons.
    fn mt(&self) -> f64 {
        self.yield_kt as f64 / 1000.0
    }
    /// Yield relative to the B83-1's 1.2 Mt (what the cloud fits were set for).
    fn ry(&self) -> f64 {
        (self.yield_kt as f64 / 1200.0).clamp(1e-4, 50.0)
    }

    /// Linear length scale factor relative to a 500 kt reference burst
    /// (crater and spark sizes, combat.rs). 1200 kt -> ~1.37.
    pub fn scale(&self) -> f64 {
        ((self.yield_kt as f64) / 500.0).clamp(0.05, 10.0).powf(0.36)
    }

    /// Maximum fireball radius of a free air burst (m): G&D 2.12, 1 Mt ~870 m, scaling W^0.4.
    fn fb_air(&self) -> f64 {
        870.0 * self.mt().powf(0.4)
    }

    /// How much the fireball touches the surface: 0 for a high air burst, 1
    /// for a surface burst (the B83's 160 m burst is effectively one).
    pub fn touch(&self) -> f64 {
        smoothstep_f64(1.0, 0.3, self.burst_h / self.fb_air())
    }

    /// Maximum fireball radius (m). A surface burst's hemisphere holds the
    /// energy of a sphere twice the yield: x2^0.4 (~1.2 km for 1.2 Mt).
    pub fn fb_max(&self) -> f64 {
        self.fb_air() * (1.0 + 0.32 * self.touch())
    }

    /// Time the fireball takes to reach its maximum size (s): ~10 s for 1 Mt
    /// (G&D 2.12), scaling like the thermal maximum, W^0.44.
    pub fn t_fb(&self) -> f64 {
        10.0 * self.mt().powf(0.44)
    }

    /// Time of the second thermal maximum (s), G&D eq. 7.86: 0.0417 W^0.44.
    pub fn t_max(&self) -> f64 {
        0.0417 * (self.yield_kt as f64).powf(0.44)
    }

    /// Time scale of the cloud's morphology relative to the one the shader's
    /// shapes were tuned at (fireball maximum at 2.4 s).
    pub fn morph_k(&self) -> f64 {
        (self.t_fb() / 2.4).max(0.2)
    }

    /// Instantaneous fireball radius (m). G&D: 1 Mt ~67 m at 1 ms, ~530 m at
    /// the thermal maximum (~1 s), full size at ~10 s; then it keeps swelling
    /// slowly as it cools and lifts into the cap.
    pub fn fb_radius(&self) -> f64 {
        let t = self.age.max(0.0);
        let tf = self.t_fb();
        let u = (t / tf).min(1.0);
        let grow = 0.04 + 0.96 * u.powf(0.25);
        let tail = 1.0 + 0.12 * (1.0 - (-((t - tf).max(0.0)) / 20.0).exp());
        self.fb_max() * grow * tail
    }

    /// Double-flash light curve (0..~1.35): prompt blue-white X-ray spike,
    /// brief shock-opacity minimum, then the sustained second thermal maximum
    /// at t_max, cooling over ~10 t_max. Times scale with t_max.
    pub fn flash_intensity(&self) -> f32 {
        let st = (self.t_max() / 0.8) as f32;
        let t = self.age as f32 / st.max(0.01);
        if t < 0.0 {
            return 0.0;
        }
        // Pulse 1: instantaneous blinding spike.
        let p1 = 1.20 * (-((t - 0.025) / 0.065).powi(2)).exp() * (1.0 - (-t * 180.0).exp());
        // Pulse 2: breakaway thermal maximum, cooling smoothly.
        let rise2 = smoothstep_f32(0.10, 0.55, t);
        let decay2 = if t < 0.85 {
            1.0
        } else {
            (-(t - 0.85) / 3.4).exp() * 0.82 + (-(t - 0.85) / 14.0).exp() * 0.18
        };
        let p2 = 1.30 * rise2 * decay2;
        // The dip between the two.
        let dip = 1.0 - 0.55 * (-((t - 0.14) / 0.06).powi(2)).exp();
        ((p1 + p2) * dip).max(0.0)
    }

    /// Share of the thermal energy radiated by now (0..1), G&D 7.88: ~20% by
    /// t_max and ~80% by 10 t_max: 1 - exp(-(t / 5.75 t_max)^0.858).
    pub fn thermal_frac(&self, t: f64) -> f64 {
        if t <= 0.0 {
            return 0.0;
        }
        1.0 - (-(t / (5.75 * self.t_max())).powf(0.858)).exp()
    }

    /// Thermal energy radiated in all (cal): 35% of the yield for an air
    /// burst, ~20% for a surface burst whose fireball the ground cools (G&D 7.?).
    fn thermal_cal(&self) -> f64 {
        (0.35 - 0.15 * self.touch()) * self.yield_kt as f64 * 1e12
    }

    /// Heat dose at distance `d` (m) from the fireball for the whole pulse (cal/cm²):
    /// spread over the sphere, dimmed by the air (~30 km visibility, an estimate).
    pub fn fluence_at(&self, d: f64) -> f64 {
        let d = d.max(self.fb_max() * 0.5);
        let cm = d * 100.0;
        self.thermal_cal() * (-d / 30_000.0).exp() / (4.0 * std::f64::consts::PI * cm * cm)
    }

    /// Radiating colour of the world-illumination light (linear RGB), evolving
    /// from blue-white plasma -> solar yellow-white -> fierce orange -> deep ember.
    pub fn light_color(&self) -> [f32; 3] {
        let st = (self.t_max() / 0.8) as f32;
        let sk = self.morph_k().sqrt() as f32;
        let t = self.age as f32;
        let blue_white = Vec3::new(0.86, 0.93, 1.0);
        let solar = Vec3::new(1.0, 0.90, 0.72);
        let gold = Vec3::new(1.0, 0.56, 0.18);
        let ember = Vec3::new(1.0, 0.28, 0.06);
        let c = if t < 0.25 * st {
            blue_white.lerp(solar, smoothstep_f32(0.06 * st, 0.25 * st, t))
        } else if t < 5.0 * sk {
            solar.lerp(gold, smoothstep_f32(0.8 * st, 5.0 * sk, t))
        } else {
            gold.lerp(ember, smoothstep_f32(5.0 * sk, 24.0 * sk, t))
        };
        c.into()
    }

    /// Core fireball plasma / incandescent temperature (kelvin). A megaton
    /// fireball stays visibly incandescent inside the rolling torus for most
    /// of a minute.
    pub fn core_temp(&self) -> f32 {
        let st = (self.t_max() / 0.8) as f32;
        let sk = self.morph_k().sqrt() as f32;
        let t = self.age as f32;
        if t < 0.2 * st {
            12_000.0 - 25_000.0 * t / st
        } else if t < 2.2 * sk {
            let x = ((t - 0.2 * st) / (2.2 * sk - 0.2 * st).max(0.1)).clamp(0.0, 1.0);
            7_000.0 * (-x * 0.48).exp()
        } else {
            let t2 = t - 2.2 * sk;
            // Deep incandescent convective throat in a megaton burst stays visibly
            // molten-orange for well over a minute and smolders crimson past 2 min.
            (4_500.0 * (-t2 / (16.0 * sk)).exp() + 1_450.0 * (-t2 / (78.0 * sk)).exp()).max(300.0)
        }
    }

    /// Mushroom cap centre altitude above ground zero (m). The fireball rises
    /// at ~90 m/s as it lifts off (G&D: 250-350 ft/s), slowing towards the
    /// tropopause and stratosphere: top ~6 km at 1 min, ~14 km at 4 min,
    /// ~19 km stabilised at ~10 min for 1.2 Mt.
    pub fn cap_height(&self) -> f64 {
        let t = self.age.max(0.0);
        let t0 = 0.3 * self.t_fb();
        // Smooth lift-off: it hardly rises while it is still growing.
        let te = t - t0 * (1.0 - (-t / t0).exp());
        let h_f = 14_800.0 * self.ry().powf(0.22);
        let tau = 160.0 * self.ry().powf(0.15);
        self.burst_h + h_f * (1.0 - (-te / tau).exp())
    }

    /// How fast the cap is rising (m/s).
    pub fn rise_rate(&self) -> f64 {
        let mut a = self.clone();
        a.age = (self.age - 0.5).max(0.0);
        let h0 = a.cap_height();
        a.age = self.age + 0.5;
        a.cap_height() - h0
    }

    /// Mushroom cap outer horizontal radius and vertical half-thickness (m).
    pub fn cap_dims(&self) -> (f64, f64) {
        let t = self.age.max(0.0);
        let tf = self.t_fb();
        let ry = self.ry();
        let fb = self.fb_radius();
        let spread = (1.0 - (-t / 300.0).exp()).powf(0.85);
        let cap_r = fb + 10_500.0 * ry.powf(0.33) * spread;
        let thick = fb * (1.0 - 0.35 * smoothstep_f64(tf, 4.0 * tf, t)) + 3_400.0 * ry.powf(0.3) * (1.0 - (-t / 200.0).exp());
        (cap_r, thick)
    }

    /// Suction stem waist radius (m): a quarter of the fireball's, widening as
    /// the cap spreads and it entrains air (~1.4 km for the stabilised 1.2 Mt cloud).
    pub fn stem_radius(&self) -> f64 {
        let (cap_r, _) = self.cap_dims();
        0.26 * self.fb_max() + 0.09 * (cap_r - self.fb_radius()).max(0.0)
    }

    /// Expanding blast shockwave sphere radius (m), cube-root scaled: for
    /// 1 Mt ~4.7 km at 10 s and ~19 km at 50 s (G&D 3.?), slowing to sound speed.
    pub fn shock_radius(&self) -> f64 {
        Self::shock_r(self.mt(), self.age)
    }
    fn shock_r(mt: f64, t: f64) -> f64 {
        let t = t.max(0.0);
        let c = mt.max(1e-4).cbrt();
        55.0 * c + 300.0 * c * ((1.0 + 4.8 * t / c).powf(0.42) - 1.0) + 340.0 * t
    }
    /// When the shock front reaches distance `d` from the burst (s).
    pub fn shock_time(&self, d: f64) -> f64 {
        let (mut lo, mut hi) = (0.0, 400.0);
        for _ in 0..32 {
            let mid = 0.5 * (lo + hi);
            if Self::shock_r(self.mt(), mid) < d {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        0.5 * (lo + hi)
    }

    /// Transient Wilson condensation dome radius (m) and opacity (0..1).
    pub fn wilson_dome(&self) -> (f64, f32) {
        let sk = self.morph_k().sqrt() as f32;
        let t = self.age as f32;
        let r = self.shock_radius() * 0.88;
        let appear = smoothstep_f32(0.18 * sk, 0.72 * sk, t);
        let vanish = 1.0 - smoothstep_f32(1.8 * sk, 5.8 * sk, t);
        let humid = if self.water { 1.0 } else { 0.80 };
        (r, appear * vanish * humid)
    }

    /// Expanding ground Mach-stem dust skirt / water base-surge radius (m).
    pub fn skirt_radius(&self) -> f64 {
        let t = self.age.max(0.0);
        let rmax = self.fb_max();
        let r_grow = rmax * (0.65 + 2.65 * (1.0 - (-t / 25.0).exp()) + 1.4 * (1.0 - (-t / 150.0).exp()));
        r_grow.min(self.shock_radius() * 0.94)
    }

    /// Ground scorch radius (m): deep fireball-footprint carbonisation (the
    /// broader multi-zone blast & thermal devastation is computed per-zone from
    /// `r5_blast` and `fire_r_max` in `common.wgsl`).
    pub fn scorch_radius(&self) -> f32 {
        if self.water {
            return 0.0;
        }
        let target = 2.4 * self.fb_max();
        let r = self.shock_radius().min(target) * smoothstep_f64(0.0, 1.8, self.age);
        r as f32
    }

    /// Radius out to which the heat sets the ground alight (m): where the
    /// dose reaches ~10 cal/cm², enough to ignite dry grass, leaves and
    /// fabrics (G&D table 7.40). ~11 km for 1.2 Mt.
    pub fn fire_radius(&self) -> f64 {
        self.fire_r_max
    }

    fn compute_fire_radius(&self) -> f64 {
        if self.water {
            return 0.0;
        }
        let (mut lo, mut hi) = (100.0, 200_000.0);
        for _ in 0..30 {
            let mid = 0.5 * (lo + hi);
            if self.fluence_at(mid) > 10.0 {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        lo
    }

    /// Sea-level 5-psi heavy blast devastation radius (m): complete residential
    /// collapse and mass forest blowdown (G&D ch. 5, ~5.3 km for 1.2 Mt).
    pub fn blast_5psi_radius(&self) -> f64 {
        self.r5_blast
    }

    fn compute_blast_5psi_radius(&self) -> f64 {
        if self.water {
            return 0.0;
        }
        let alt = geo::pos_to_lla(self.ground).2.max(0.0);
        let pr = pressure_ratio(alt);
        let w_kg = self.yield_kt as f64 * 1e6 * 0.5 * (1.0 + self.touch());
        let scale = w_kg.cbrt() / pr.cbrt();
        let (mut lo, mut hi) = (50.0f64, 100_000.0f64);
        for _ in 0..30 {
            let mid = 0.5 * (lo + hi);
            let d = mid.hypot(self.burst_h);
            let psi = kinney_graham(d / scale) * pr * 14.696;
            if psi > 5.0 {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        lo
    }

    /// Intensity of the raging ground conflagration / firestorm (0..1):
    /// ignites rapidly behind the thermal pulse, rages fiercely for ~25 min,
    /// then gradually dies down to smoldering ruins over the next 30 min.
    pub fn fire_intensity(&self) -> f32 {
        if self.water {
            return 0.0;
        }
        let rise = smoothstep_f64(0.4, 16.0, self.age);
        let die = 1.0 - smoothstep_f64(1500.0, 3300.0, self.age);
        (rise * die) as f32
    }

    /// Life fade near MAX_AGE (1 while active, smoothly 0 at MAX_AGE).
    pub fn life_fade(&self) -> f32 {
        (1.0 - smoothstep_f64(MAX_AGE - 150.0, MAX_AGE, self.age)) as f32
    }

    /// Ice cap (pileus) opacity: the cloud rising fast through moist layers
    /// pushes air up ahead of it, which condenses into a smooth white hood
    /// (Castle, Redwing films). Strongest while it rises fastest.
    pub fn pileus(&self) -> f32 {
        let tf = self.t_fb();
        let rate = self.rise_rate();
        let humid = if self.water { 1.0 } else { 0.8 };
        (((rate - 35.0) / 50.0).clamp(0.0, 1.0) * smoothstep_f64(1.2 * tf, 2.5 * tf, self.age) * humid) as f32 * self.life_fade()
    }

    /// World-space bounding radius around ground zero covering cloud + shockwave.
    pub fn bound_radius(&self) -> f64 {
        let h = self.cap_height();
        let (cr, ct) = self.cap_dims();
        let drift_r = (self.drift[0].hypot(self.drift[1])) + cr;
        let cloud_r = (h + ct * 1.4).hypot(drift_r) + 600.0;
        let shock_r = if self.age < 36.0 * self.morph_k().sqrt() { self.shock_radius() + 400.0 } else { 0.0 };
        cloud_r.max(shock_r).max(self.skirt_radius() + 600.0)
    }

    /// Peak side-on overpressure (psi) at `p`. Kinney & Graham's fit for a
    /// TNT free-air burst, with half the yield in the blast wave and the
    /// reflecting ground doubling it for a burst that touches the surface,
    /// Sachs-scaled for the thinner air at the receiver's altitude.
    pub fn overpressure_psi(&self, p: DVec3) -> f64 {
        let d = (p - self.pos).length().max(1.0);
        let alt = geo::pos_to_lla(p).2;
        let pr = pressure_ratio(alt);
        let w_kg = self.yield_kt as f64 * 1e6 * 0.5 * (1.0 + self.touch());
        let z = d * pr.cbrt() / w_kg.cbrt();
        kinney_graham(z) * pr * 14.696
    }

    /// Scaled severity of a blast for shaking and sound.
    pub fn severity(psi: f64) -> f32 {
        ((psi / 1.2).powf(0.6)).clamp(0.05, 3.0) as f32
    }

    /// Wind the detonation drives at `p` (planet frame, m/s): the blast wind
    /// behind the shock (outward, then the weaker reverse of the negative
    /// phase), the fireball's updraft in the stem, turbulence inside the
    /// cloud, and the afterwinds drawn in along the ground.
    pub fn wind_at(&self, p: DVec3, time: f64) -> DVec3 {
        let mut w = DVec3::ZERO;
        let v = p - self.pos;
        let d = v.length().max(1.0);
        let out = v / d;
        // Blast wind (Rankine-Hugoniot particle velocity, Friedlander decay).
        let ta = self.shock_time(d);
        let tau = self.age - ta;
        let alt = geo::pos_to_lla(p).2;
        let pr = pressure_ratio(alt);
        // Positive phase duration: ~0.42 s kt^(1/3) of blast yield (G&D fig. 3.76, ~1-5 psi).
        let w_kt = self.yield_kt as f64 * 0.5 * (1.0 + self.touch());
        let t_pos = (0.42 * w_kt.cbrt() / pr.cbrt()).max(0.05);
        if tau >= 0.0 && d < 120_000.0 {
            let dp = self.overpressure_psi(p) / 14.696 / pr;
            let c = 340.0 - 45.0 * smoothstep_f64(0.0, 11_000.0, alt);
            let u_pk = (5.0 / 7.0) * dp * c / (1.0 + (6.0 / 7.0) * dp).sqrt();
            let x = tau / t_pos;
            if x < 6.0 {
                w += out * (u_pk * (1.0 - x) * (-x).exp());
            }
        }
        // Inside the fireball, stem and cap: the column of hot gas rising.
        let rel = p - self.ground;
        let hz = rel.dot(self.up);
        let off = DVec3::new(self.drift[0], self.drift[1], 0.0);
        let horiz = rel - self.up * hz - (self.east * off.x + self.north * off.y) * (hz / self.cap_height().max(1.0)).clamp(0.0, 1.0).powi(2);
        let rh = horiz.length();
        let cap_h = self.cap_height();
        let (cap_r, cap_t) = self.cap_dims();
        let stem = self.stem_radius() * 1.6;
        let live = (-(self.age / (180.0 * self.morph_k().sqrt()))).exp();
        let in_stem = (-(rh / stem).powi(2)).exp() * smoothstep_f64(cap_h + cap_t, cap_h, hz) * smoothstep_f64(-200.0, 100.0, hz);
        let in_cap = (-((rh / cap_r).powi(2) + ((hz - cap_h) / (cap_t * 1.2)).powi(2))).exp();
        let up_v = self.rise_rate().max(0.0) * 1.4 + 20.0;
        w += self.up * (up_v * in_stem.max(in_cap * 0.6) * live);
        // Turbulence inside the cloud: eddies of a few hundred metres, which
        // the aircraft crosses in a second or two.
        let turb = in_stem.max(in_cap) * (12.0 + 35.0 * live);
        if turb > 0.5 {
            let q = p * (1.0 / 350.0);
            let n = |a: f64, b: f64| ((q.x * 1.3 + a).sin() * (q.y * 0.9 + b).cos() + (q.z * 1.1 + time * 0.7 + a).sin()) * 0.5;
            w += DVec3::new(n(0.0, 1.7), n(2.3, 0.4), n(4.1, 3.3)) * turb;
        }
        // Afterwinds: air drawn in along the ground to feed the rising column
        // (G&D 2.?: up to ~200 mph near ground zero for megaton bursts).
        // (Only once the blast wind and its negative phase have gone by.)
        let after = smoothstep_f64(self.t_fb(), 4.0 * self.t_fb(), self.age) * (-self.age / 240.0).exp() * smoothstep_f64(1.5 * t_pos, 5.0 * t_pos, tau);
        if after > 0.01 && hz < 3_000.0 && rh > 1.0 {
            let x = rh / (2.0 * self.fb_max());
            let k = x * (1.0 - x).exp() * smoothstep_f64(3_000.0, 300.0, hz);
            w -= horiz / rh * (55.0 * self.ry().powf(0.2) * after * k);
        }
        w * self.life_fade() as f64
    }

    /// Pack into GPU struct relative to `cam`.
    pub fn gpu(&self, cam: DVec3) -> GpuNuke {
        let rel = self.ground - cam;
        let (cap_r, cap_thick) = self.cap_dims();
        let (wilson_r, wilson_a) = self.wilson_dome();
        let k = self.morph_k();
        GpuNuke {
            pos: [rel.x as f32, rel.y as f32, rel.z as f32, self.age as f32],
            up: [self.up.x as f32, self.up.y as f32, self.up.z as f32, self.yield_kt],
            east: [self.east.x as f32, self.east.y as f32, self.east.z as f32, self.burst_h as f32],
            north: [self.north.x as f32, self.north.y as f32, self.north.z as f32, if self.water { 1.0 } else { 0.0 }],
            cap: [self.cap_height() as f32, cap_r as f32, cap_thick as f32, self.fb_radius() as f32],
            wave: [self.shock_radius() as f32, wilson_r as f32, wilson_a, self.skirt_radius() as f32],
            glow: [self.flash_intensity(), self.core_temp(), self.stem_radius() as f32, self.seed],
            wind: [self.drift[0] as f32, self.drift[1] as f32, self.life_fade(), self.bound_radius() as f32],
            ext: [k as f32, k.sqrt() as f32, self.pileus(), self.touch() as f32],
            fire: [self.fire_radius() as f32, self.fire_intensity(), self.fb_max() as f32, self.blast_5psi_radius() as f32],
        }
    }

    /// Globals.nuke rows (common.wgsl `nuke_cloud`, `nuke_ground`, `nuke_devastation`):
    /// the weather clouds it evaporates and blows outward, the permanent blast
    /// devastation scar across trees/buildings/terrain, and the ground fires.
    pub fn globals(&self, cam: DVec3, cloud_off: DVec3) -> [[f32; 4]; G_ROWS] {
        let v4 = |v: DVec3, w: f64| [v.x as f32, v.y as f32, v.z as f32, w as f32];
        let fade = self.life_fade() as f64;
        let rs = self.shock_radius();
        // Cloud within reach of ~1.5-2 psi is dried out by the compression
        // and the heat behind the shock, and what is left is shoved outward
        // into a bank; the thermal pulse burns off the nearer cloud even
        // before the shock arrives. Slowly refilling over the next minutes.
        let clear_f = 7_500.0 * self.mt().powf(0.4);
        let refill = 1.0 - 0.35 * smoothstep_f64(300.0, MAX_AGE, self.age);
        let clear = (rs * 0.9).min(clear_f) * refill * fade;
        let rim = 0.45 * clear_f + 1_000.0;
        let evap = 0.6 * clear_f * smoothstep_f64(0.0, 3.0 * self.t_max(), self.age) * refill * fade;
        // The ripple the shock sends through cloud beyond the hole: an outward
        // jolt that fades with the overpressure, and the condensation flash
        // of its negative phase.
        let p_front = self.overpressure_psi(self.pos + self.up * rs);
        let wave = smoothstep_f64(90.0, 40.0, self.age) * fade;
        let amp = (220.0 * p_front.powf(0.8)).min(700.0) * wave;
        let cond = (0.35 + 0.5 * (p_front / 2.0).min(1.0)) * wave;
        let (cap_r, cap_t) = self.cap_dims();
        let col_r = (self.stem_radius() * 2.2).max(self.fb_radius() * 1.1).min(cap_r) * fade;
        let col_top = self.cap_height() + cap_t;
        // The hole drifts on with the clouds (their noise is sampled at
        // position + cloud_off: a fixed feature moves by -cloud_off).
        let shift = self.cloud_off0.map_or(DVec3::ZERO, |o| -(cloud_off - o));
        let shift = shift - self.up * shift.dot(self.up);
        // Crater/fireball molten ground floor stays glowing through the first
        // few minutes before cooling to blackened vitrified crust.
        let glow = if self.water { 0.0 } else { (-(self.age / 95.0)).exp() };
        let fire_r_active = self.fire_r_max * smoothstep_f64(0.0, 0.5, self.age) * (1.0 - smoothstep_f64(1500.0, 3300.0, self.age));
        [
            v4(self.pos - cam, rs),
            [clear as f32, rim as f32, self.age as f32, evap as f32],
            [col_r as f32, col_top as f32, amp as f32, cond as f32],
            v4(shift, self.r5_blast),
            [self.burst_h as f32, self.fb_max() as f32, fire_r_active as f32, glow as f32],
        ]
    }
}

/// Air pressure at altitude over sea-level pressure (ISA).
fn pressure_ratio(alt: f64) -> f64 {
    let h = alt.max(-500.0);
    if h < 11_000.0 {
        (1.0 - 2.25577e-5 * h).powf(5.25588)
    } else {
        0.22336 * (-(h - 11_000.0) / 6_341.6).exp()
    }
}

/// Kinney & Graham (1985) peak overpressure over ambient for a free-air TNT
/// burst at scaled distance `z` (m / kg^(1/3)).
fn kinney_graham(z: f64) -> f64 {
    let z = z.max(0.05);
    808.0 * (1.0 + (z / 4.5).powi(2)) / ((1.0 + (z / 0.048).powi(2)) * (1.0 + (z / 0.32).powi(2)) * (1.0 + (z / 1.35).powi(2))).sqrt()
}

/// Manages all active nuclear detonations in the world.
#[derive(Default)]
pub struct Nukes {
    pub active: Vec<Detonation>,
    /// Smoothed camera auto-exposure suppression (stops, >= 0) from nuclear flashes.
    pub flash_adapt: f32,
    /// How hard the passing shock still shakes the view (dmg.vibe units), decaying.
    pub shake: f32,
    next_seed: u32,
}

impl Nukes {
    pub fn clear(&mut self) {
        self.active.clear();
        self.flash_adapt = 0.0;
        self.shake = 0.0;
    }

    pub fn is_empty(&self) -> bool {
        self.active.is_empty()
    }

    /// Spawn a new nuclear detonation. If `MAX_NUKES` are already active,
    /// replaces the oldest one.
    pub fn detonate(&mut self, pos: DVec3, ground: DVec3, water: bool, yield_kt: f32) -> &Detonation {
        if self.active.len() >= MAX_NUKES {
            self.active.remove(0);
        }
        self.next_seed = self.next_seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let seed = (self.next_seed & 0xFFFF) as f32 / 65535.0;
        self.active.push(Detonation::new(pos, ground, water, yield_kt, seed));
        self.active.last().unwrap()
    }

    /// Wind all the detonations drive at `p` (planet frame, m/s).
    pub fn wind_at(&self, p: DVec3, time: f64) -> DVec3 {
        self.active.iter().map(|n| n.wind_at(p, time)).sum()
    }

    /// Advance all active detonations, wind drift, auto-exposure adaptation,
    /// the aircraft's heat dose, and check for shockwave arrivals at the
    /// aircraft and camera.
    pub fn step(&mut self, dt: f64, plane_pos: DVec3, cam_pos: DVec3, cam_dir: DVec3, wind_at: impl Fn(DVec3, f64) -> DVec3) -> StepOut {
        let mut out = StepOut::default();
        let mut peak_glare: f32 = 0.0;
        self.shake *= (-dt as f32 / 1.8).exp();

        for n in &mut self.active {
            let age0 = n.age;
            n.age += dt;
            // High-altitude wind gently shears and drifts the rising mushroom cap.
            let h = n.cap_height();
            let w = wind_at(n.ground, h.max(200.0));
            let carry = smoothstep_f64(6.0, 25.0, n.age) * 0.55;
            n.drift[0] += w.dot(n.east) * carry * dt;
            n.drift[1] += w.dot(n.north) * carry * dt;

            // The heat reaching the aircraft while the pulse lasts, at the
            // distance it is at now, or the fireball itself if it flew in.
            let fb_c = n.ground + n.up * n.cap_height();
            let d_fb = (plane_pos - fb_c).length();
            let engulfed = d_fb < n.fb_radius() * 0.95 && n.core_temp() > 1_800.0;
            let df = (n.thermal_frac(n.age) - n.thermal_frac(age0)).max(0.0);
            if df > 0.0 {
                n.heat_plane += n.fluence_at(d_fb) * df;
            }
            let stage = if engulfed { 4 } else { HEAT_STAGES.iter().filter(|&&s| n.heat_plane >= s).count() as u8 };
            if stage > n.heat_stage {
                n.heat_stage = stage;
                out.plane_heat.push(HeatHit { stage, cal: n.heat_plane as f32, engulfed });
            }

            let r_shock = n.shock_radius();

            // Check shockwave arrival at the player aircraft.
            if !n.shock_hit_plane {
                let d_vec = plane_pos - n.pos;
                let dist = d_vec.length();
                if r_shock >= dist && dist < 120_000.0 {
                    n.shock_hit_plane = true;
                    let psi = n.overpressure_psi(plane_pos);
                    out.plane_shock.push(ShockHit { dir: d_vec.normalize_or_zero(), dist, yield_kt: n.yield_kt, psi: psi as f32, severity: Detonation::severity(psi) });
                }
            }

            // Check shockwave arrival at the camera (audio + camera shake sync).
            if !n.shock_hit_cam {
                let d_vec = cam_pos - n.pos;
                let dist = d_vec.length();
                if r_shock >= dist && dist < 120_000.0 {
                    n.shock_hit_cam = true;
                    let psi = n.overpressure_psi(cam_pos);
                    out.cam_shock.push(ShockHit { dir: d_vec.normalize_or_zero(), dist, yield_kt: n.yield_kt, psi: psi as f32, severity: Detonation::severity(psi) });
                }
            }

            // Estimate retinal / auto-exposure glare from the blinding flash.
            let fi = n.flash_intensity();
            if fi > 0.01 {
                let to_fb = (n.pos + n.up * (n.cap_height() - n.burst_h).min(1500.0)) - cam_pos;
                let dist = to_fb.length().max(400.0);
                let look = (to_fb / dist).dot(cam_dir).max(-0.2) as f32;
                // Facing the flash triggers stronger auto-exposure clamp, though the
                // sky-filling bounce still stops down the camera even looking away.
                let facing = 0.42 + 0.58 * ((look + 0.2) / 1.2).clamp(0.0, 1.0);
                let dist_k = ((9_000.0 * n.scale() as f32) / (dist as f32 + 4_500.0)).clamp(0.15, 1.0);
                // After the first whiteout, the exposure clamps down hard (up
                // to ~3.4 stops) like the Trinity / Teapot film cameras.
                let st = (n.t_max() / 0.8) as f32;
                let clamp_phase = smoothstep_f32(0.16 * st, 0.65 * st, n.age as f32);
                peak_glare = peak_glare.max(fi * facing * dist_k * clamp_phase * 1.45);
            }
        }

        // Water detonations heal once the cloud dissipates; land detonations
        // stay in `active` as permanent devastation scars for the whole flight.
        self.active.retain(|n| !n.water || n.age < MAX_AGE);

        // Fast attack (iris/auto-exposure stops down rapidly), slow photographic recovery.
        let rate = if peak_glare > self.flash_adapt { 5.0 } else { 0.55 };
        self.flash_adapt += (peak_glare - self.flash_adapt) * (dt as f32 * rate).min(1.0);

        out
    }

    /// Exposure multiplier from nuclear flash auto-exposure adaptation.
    pub fn exposure_mul(&self) -> f32 {
        2.0f32.powf(-self.flash_adapt.clamp(0.0, 1.9))
    }

    /// Strongest world illumination point light from active nuclear fireballs
    /// and burning ground firestorms (camera-relative xyz + radius w, linear HDR RGB).
    /// Calibrated to `SUN_E = 10.0` (and `NIGHT_EXPOSURE = 5.0` at night) so the
    /// flash turns night into blinding day across tens of km, the rising fireball
    /// bathes terrain, clouds and aircraft in incandescent amber-orange, and the
    /// ground firestorm keeps throwing an eerie crimson-orange glow at night.
    pub fn world_light(&self, cam: DVec3, day: f32) -> Option<([f32; 4], [f32; 4])> {
        let mut best: Option<(f32, [f32; 4], [f32; 4])> = None;
        let night = 1.0 - day;
        for n in &self.active {
            let fi = n.flash_intensity();
            let sk = n.morph_k().sqrt() as f32;
            let age = n.age as f32;
            // Lingering incandescent fireball/throat glow illuminates ground & clouds
            // for over a minute after the prompt flash.
            let linger = (0.28 * (-age / (22.0 * sk)).exp() + 0.06 * (-age / (85.0 * sk)).exp()) * n.life_fade();
            let fb_i = (fi + linger) * n.life_fade();
            // Ground firestorm glow on land (dramatic at night, subtle bounce by day).
            let fire_i = n.fire_intensity() * (0.028 * night + 0.015 * day);
            let total_i = fb_i.max(fire_i);
            if total_i < 0.002 {
                continue;
            }
            let s = (n.fb_max() / 650.0) as f32;
            let fb_w = fb_i / (fb_i + fire_i + 1e-4);
            // Light centre rises with the glowing fireball, then settles low over
            // the burning firestorm once the upper cloud cools.
            let fb_h = (n.cap_height() * 0.72).min(5_500.0);
            let light_h = fb_h * fb_w as f64 + 380.0 * (1.0 - fb_w as f64);
            let light_p = n.ground + n.up * light_h;
            let rel = light_p - cam;
            let fb_rad = (1_800.0 + 2_600.0 * fi.min(1.4)) * s;
            let fire_rad = (n.fire_r_max as f32 * 0.48).max(1_400.0);
            let rad = fb_rad * fb_w + fire_rad * (1.0 - fb_w);
            // At night exposure is 10x higher: prompt flash turns midnight into blinding
            // day, while post-flash fireball & firestorm bathe hills/clouds in rich amber-crimson
            // without washing out night contrast.
            let fb_gain = (fi * (2.6 + 15.0 * day) * (0.80 + 1.45 * fi) + linger * (0.38 + 8.5 * day)) * n.life_fade();
            let fire_gain = fire_i * (1.0 + 0.08 * (age * 3.7 + n.seed * 20.0).sin());
            let fb_col = n.light_color();
            let fire_col = [1.0f32, 0.28, 0.055];
            let rgb = [
                fb_col[0] * fb_gain + fire_col[0] * fire_gain,
                fb_col[1] * fb_gain + fire_col[1] * fire_gain,
                fb_col[2] * fb_gain + fire_col[2] * fire_gain,
            ];
            let score = (fb_i + fire_i * 0.6) / (1.0 + (rel.length() as f32 / 22_000.0));
            if best.is_none_or(|(b, _, _)| score > b) {
                best = Some((score, [rel.x as f32, rel.y as f32, rel.z as f32, rad], [rgb[0], rgb[1], rgb[2], 0.0]));
            }
        }
        best.map(|(_, p, c)| (p, c))
    }

    /// Pack all active detonations into the GPU uniform buffer.
    /// `head[0]` is total entries (including lingering firestorm skyglow),
    /// `head[1]` is how many still have a visible volumetric mushroom cloud.
    pub fn uniform(&self, cam: DVec3) -> NukeUniform {
        let mut u = NukeUniform::default();
        let mut count = 0usize;
        let mut clouds = 0usize;
        for n in &self.active {
            let has_cloud = n.age < MAX_AGE && n.life_fade() > 0.001;
            let has_fire_glow = n.fire_intensity() > 0.004;
            if !has_cloud && !has_fire_glow {
                continue;
            }
            if count >= MAX_NUKES {
                break;
            }
            u.nukes[count] = n.gpu(cam);
            if has_cloud {
                clouds += 1;
            }
            count += 1;
        }
        u.head[0] = count as f32;
        u.head[1] = clouds as f32;
        u
    }

    /// Emit rising dark firestorm smoke columns across devastated land blast zones
    /// into the existing GPU instanced smoke pipeline (`smoke.wgsl` `K_FIRE`).
    pub fn smoke_plumes(
        &self,
        cam: DVec3,
        time: f64,
        wind_at: impl Fn(DVec3, f64) -> DVec3,
        ground_at: impl Fn(f64, f64) -> Option<(f64, bool)>,
        in_view: impl Fn(DVec3, f64) -> bool,
        out: &mut crate::smoke::DrawData,
    ) {
        const PLUMES_PER_NUKE: usize = 24;
        const KIND_FIRE: f32 = 5.0; // smoke::Kind::Fire
        for n in &self.active {
            let fi = n.fire_intensity();
            if n.water || fi < 0.02 || n.age < 12.0 || n.fire_r_max < 200.0 {
                continue;
            }
            let dist_gz = (n.ground - cam).length();
            if dist_gz > n.fire_r_max + 35_000.0 {
                continue;
            }
            let emerge = smoothstep_f64(12.0, 55.0, n.age) as f32 * fi;
            let w_lo = wind_at(n.ground, 80.0);
            let w_hi = wind_at(n.ground, 1_100.0);
            let s_base = (n.seed * 65535.0) as u32;
            let r_max = (n.fire_r_max * 0.85).min(n.shock_radius() * 0.9);
            let r_min = n.fb_max() * 0.35;
            if r_max <= r_min + 50.0 {
                continue;
            }
            let mut added = 0u32;
            for k in 0..PLUMES_PER_NUKE {
                if out.plumes.len() >= crate::smoke::MAX_PLUMES {
                    break;
                }
                // Deterministic golden-angle scatter over the burn zone.
                let h1 = ((s_base.wrapping_add(k as u32).wrapping_mul(2654435761)) >> 8) as f64 / 16_777_216.0;
                let h2 = ((s_base.wrapping_add((k as u32) * 17 + 91).wrapping_mul(2246822519)) >> 8) as f64 / 16_777_216.0;
                let h3 = ((s_base.wrapping_add((k as u32) * 31 + 53).wrapping_mul(3266489917)) >> 8) as f64 / 16_777_216.0;
                let frac = (k as f64 + 0.5) / PLUMES_PER_NUKE as f64;
                // Denser clusters inside the heavy burn ring, sparser toward fire_r edge.
                let rad = r_min + (r_max - r_min) * frac.powf(0.72);
                let ang = k as f64 * 2.399963229728653 + h1 * 0.45 + n.seed as f64 * 6.283;
                let p_approx = n.ground + (n.east * ang.cos() + n.north * ang.sin()) * rad;
                let (la, lo, _) = geo::pos_to_lla(p_approx);
                let (gh, is_water) = match ground_at(la, lo) {
                    Some(g) => g,
                    None => (geo::pos_to_lla(n.ground).2, false),
                };
                if is_water {
                    continue;
                }
                let src_pos = geo::lla_to_pos(la, lo, gh + 4.0);
                let rel = src_pos - cam;
                let d = rel.length();
                if d > 38_000.0 || !in_view(rel, 1_400.0) {
                    continue;
                }
                let inner = (1.0 - frac as f32).clamp(0.0, 1.0);
                let r0 = (20.0 + 36.0 * inner) * (0.7 + 0.6 * h2 as f32);
                let rise = (380.0 + 780.0 * inner) * (0.75 + 0.5 * h3 as f32);
                let life = 110.0 + 70.0 * h1 as f32;
                let tr = 24.0 + 18.0 * h2 as f32;
                let spread = 1.6 + 1.8 * h3 as f32;
                let tau = (2.2 + 2.0 * inner) * (0.75 + 0.5 * h1 as f32);
                let rate = crate::smoke::PUFFS as f64 / life as f64;
                let clk = time * rate + h2 * 40.0;
                let count = (clk.floor() as u64 % 4096) as f32;
                let phase = clk.fract() as f32;
                let stride = 2u32; // STRIDES[1] = 2 -> 12 puffs/plume, smooth & super fast
                let flip = if rel.dot(w_lo) < 0.0 { 64.0 } else { 0.0 };
                let fade = emerge * (1.0 - smoothstep_f64(26_000.0, 38_000.0, d) as f32);
                if fade < 0.02 {
                    continue;
                }
                let plume = crate::smoke::GpuPlume {
                    src: [rel.x as f32, rel.y as f32, rel.z as f32, r0],
                    wlo: [w_lo.x as f32, w_lo.y as f32, w_lo.z as f32, rise],
                    whi: [w_hi.x as f32, w_hi.y as f32, w_hi.z as f32, tr],
                    look: [tau, life, spread, h1 as f32],
                    cyc: [KIND_FIRE + (stride as f32) * 8.0 + flip, count, phase, fade],
                };
                // Insert into group 1 (STRIDES[1] = 2) right after groups[0] + groups[1].
                let idx = (out.groups[0] + out.groups[1]) as usize;
                out.plumes.insert(idx, plume);
                out.groups[1] += 1;
                added += 1;
            }
            let _ = added;
        }
    }

    /// Fill Globals.nuke (G_ROWS rows a detonation) and return how many.
    pub fn globals(&mut self, cam: DVec3, cloud_off: DVec3, rows: &mut [[f32; 4]]) -> usize {
        let mut k = 0;
        for n in self.active.iter_mut().take(rows.len() / G_ROWS) {
            n.cloud_off0.get_or_insert(cloud_off);
            rows[k * G_ROWS..(k + 1) * G_ROWS].copy_from_slice(&n.globals(cam, cloud_off));
            k += 1;
        }
        k
    }
}

fn smoothstep_f32(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn smoothstep_f64(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn b83() -> Detonation {
        let g = geo::lla_to_pos(0.0, 0.0, 0.0);
        let p = geo::lla_to_pos(0.0, 0.0, 160.0);
        Detonation::new(p, g, false, 1200.0, 0.42)
    }

    #[test]
    fn double_flash_has_two_pulses_and_minimum() {
        let mut d = b83();
        let st = d.t_max() / 0.8;
        d.age = 0.03 * st;
        let pulse1 = d.flash_intensity();
        d.age = 0.14 * st;
        let min_dip = d.flash_intensity();
        d.age = 0.75 * st;
        let pulse2 = d.flash_intensity();
        d.age = 30.0;
        let late = d.flash_intensity();
        assert!(pulse1 > 0.7, "pulse1={pulse1}");
        assert!(min_dip < pulse1 * 0.75, "dip={min_dip} vs pulse1={pulse1}");
        assert!(pulse2 > min_dip * 1.4, "pulse2={pulse2} vs dip={min_dip}");
        assert!(late < 0.15, "late={late}");
    }

    #[test]
    fn fireball_and_thermal_pulse_at_true_scale() {
        let mut d = b83();
        // G&D: 1 Mt air burst ~870 m radius; 1.2 Mt surface burst ~1.2 km.
        assert!((1_050.0..1_300.0).contains(&d.fb_max()), "fb_max={}", d.fb_max());
        assert!((0.85..1.05).contains(&d.t_max()), "t_max={}", d.t_max());
        d.age = d.t_fb();
        assert!(d.fb_radius() > 0.97 * d.fb_max());
        // ~20% of the heat by t_max, ~80% by 10 t_max.
        assert!((d.thermal_frac(d.t_max()) - 0.2).abs() < 0.02);
        assert!((d.thermal_frac(10.0 * d.t_max()) - 0.8).abs() < 0.02);
        // Fires out to ~10-13 km.
        let fr = d.fire_radius();
        assert!((9_000.0..14_000.0).contains(&fr), "fire radius {fr}");
    }

    #[test]
    fn mushroom_cloud_rises_and_spreads_at_true_scale() {
        let mut d = b83();
        let top = |d: &Detonation| d.cap_height() + d.cap_dims().1;
        d.age = 60.0;
        let (t60, r60) = (top(&d), d.cap_dims().0);
        d.age = 240.0;
        let (t240, r240) = (top(&d), d.cap_dims().0);
        d.age = 600.0;
        let (t600, r600) = (top(&d), d.cap_dims().0);
        // G&D table 2.15 (1 Mt): top 4.5 mi (7.2 km) at 1 min, 7.7 mi (12.4 km)
        // at 4 min; stabilised ~19 km.
        assert!((5_000.0..8_500.0).contains(&t60), "top at 1 min {t60}");
        assert!((11_500.0..16_000.0).contains(&t240), "top at 4 min {t240}");
        assert!((16_500.0..22_000.0).contains(&t600), "top at 10 min {t600}");
        assert!(r60 < r240 && r240 < r600, "radii {r60}, {r240}, {r600}");
        assert!((8_000.0..13_000.0).contains(&r600), "stabilised radius {r600}");
    }

    #[test]
    fn shock_travel_and_overpressure_match_references() {
        let mut d = b83();
        // G&D: 1 Mt, the front ~3 mi out at 10 s and ~12 mi at 50 s.
        d.age = 10.0;
        assert!((4_200.0..5_600.0).contains(&d.shock_radius()), "{}", d.shock_radius());
        d.age = 50.0;
        assert!((18_000.0..22_500.0).contains(&d.shock_radius()), "{}", d.shock_radius());
        assert!((d.shock_time(d.shock_radius()) - 50.0).abs() < 0.01);
        // 1.2 Mt surface burst at sea level: 5 psi at ~5-6 km, 1 psi at ~13-17 km.
        let at = |km: f64| d.overpressure_psi(geo::lla_to_pos(0.0, km / 6371.0, 2.0));
        assert!((3.8..6.5).contains(&at(5.3)), "5.3 km: {} psi", at(5.3));
        assert!((0.7..1.4).contains(&at(15.0)), "15 km: {} psi", at(15.0));
        // A B-2 egressing 12 km up and ~5 km out takes well under a psi.
        let b2 = d.overpressure_psi(geo::lla_to_pos(0.0, 5.0f64 / 6371.0, 12_000.0));
        assert!(b2 < 0.9, "egress {b2} psi");
    }

    #[test]
    fn shockwave_arrives_after_propagation_delay() {
        let g = geo::lla_to_pos(0.0, 0.0, 0.0);
        let p = geo::lla_to_pos(0.0, 0.0, 160.0);
        let mut nukes = Nukes::default();
        nukes.detonate(p, g, false, 1200.0);
        let obs = geo::lla_to_pos(0.0, 0.0, 3500.0);
        let o = nukes.step(0.2, obs, obs, -obs.normalize(), |_, _| DVec3::ZERO);
        assert!(o.plane_shock.is_empty() && o.cam_shock.is_empty(), "shock should not arrive at 3.5 km in 0.2 s");
        let mut hit = None;
        for _ in 0..200 {
            let o = nukes.step(0.05, obs, obs, -obs.normalize(), |_, _| DVec3::ZERO);
            if let Some(h) = o.plane_shock.first() {
                hit = Some(*h);
                break;
            }
        }
        let h = hit.expect("shock should reach 3.5 km within 10 s");
        assert!(h.psi > 5.0, "3.3 km above a 1.2 Mt burst is lethal: {} psi", h.psi);
    }

    #[test]
    fn close_aircraft_is_burned_far_one_is_not() {
        for (km, lethal) in [(4.0, true), (14.0, false)] {
            let mut nukes = Nukes::default();
            let g = geo::lla_to_pos(0.0, 0.0, 0.0);
            nukes.detonate(geo::lla_to_pos(0.0, 0.0, 160.0), g, false, 1200.0);
            let obs = geo::lla_to_pos(0.0, km / 6371.0f64, 1_000.0);
            let mut stage = 0;
            for _ in 0..600 {
                for h in nukes.step(0.05, obs, obs, DVec3::X, |_, _| DVec3::ZERO).plane_heat {
                    stage = stage.max(h.stage);
                }
            }
            assert_eq!(stage == 4, lethal, "{km} km: stage {stage}, {} cal/cm2", nukes.active[0].heat_plane);
        }
    }

    #[test]
    fn blast_wind_blows_outward_then_back() {
        let mut d = b83();
        let p = geo::lla_to_pos(0.0, 8.0f64 / 6371.0, 500.0);
        let out = (p - d.pos).normalize();
        let ta = d.shock_time((p - d.pos).length());
        d.age = ta - 0.5;
        assert!(d.wind_at(p, 0.0).dot(out).abs() < 15.0);
        d.age = ta + 0.05;
        let w = d.wind_at(p, 0.0).dot(out);
        // (G&D: ~70 mph peak wind at 2 psi)
        assert!(w > 25.0, "behind the front {w} m/s");
        d.age = ta + 6.0;
        assert!(d.wind_at(p, 0.0).dot(out) < w * 0.3);
    }

    #[test]
    fn devastation_radii_and_persistent_land_scar() {
        let mut nukes = Nukes::default();
        let g = geo::lla_to_pos(0.0, 0.0, 0.0);
        let p = geo::lla_to_pos(0.0, 0.0, 160.0);
        let d = nukes.detonate(p, g, false, 1200.0);
        // 5-psi heavy blast devastation for 1.2 Mt surface burst: ~5.3 km.
        assert!((4_500.0..6_200.0).contains(&d.blast_5psi_radius()), "r5={}", d.blast_5psi_radius());
        assert!((9_000.0..14_000.0).contains(&d.fire_radius()), "fire_r={}", d.fire_radius());
        // After MAX_AGE, the cloud dissipates but the land devastation scar persists.
        nukes.active[0].age = MAX_AGE + 10.0;
        let obs = geo::lla_to_pos(0.0, 20.0 / 6371.0f64, 3000.0);
        nukes.step(1.0, obs, obs, DVec3::X, |_, _| DVec3::ZERO);
        assert_eq!(nukes.active.len(), 1, "land scar must persist past MAX_AGE");
        let u = nukes.uniform(obs);
        assert_eq!(u.head[1], 0.0, "no volumetric cloud past MAX_AGE");
        assert!(u.head[0] >= 1.0, "firestorm skyglow still active while burning");
        // Night firestorm world light remains active for illuminating terrain & clouds.
        assert!(nukes.world_light(obs, 0.0).is_some(), "night firestorm light should stay active");
    }
}
