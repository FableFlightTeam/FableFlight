//! A helicopter's sound, made from its state (`plane::heli::HeliState`, put
//! into `Heli` by game/sound.rs): any rotorcraft, the numbers that set it
//! (blade counts, rotor speeds, the turbines') coming from its `Rotorcraft`.
//!
//! - **The main rotor**: the blades' passing (the rotor's speed times the
//!   number of blades: about 32 Hz on the H145) as a harmonic series, a
//!   deep thump that grows with the rotor's thrust. Its harmonics fall off
//!   steeply when the loading is smooth and slowly when it is impulsive.
//!   That alone is nearly a pure 32 Hz tone, which is a hum (and nothing at
//!   all on small speakers); what makes it a helicopter is the next three:
//! - **The whop**: what the ear takes for a helicopter. Each blade throws a
//!   short, hard burst of air (low and mid noise, about 100 Hz to 1.5 kHz)
//!   that snaps on as it passes and is gone within a third of the spacing.
//!   It carries the beat on speakers too small for the thump, and it grows
//!   with the load, the forward speed and blade slap.
//! - **The chop**: each blade's passage is also a knock (a short burst at
//!   some 90 and 210 Hz that dies away before the next blade comes) and a
//!   rush of air (broadband noise that swells and fades with each blade:
//!   the blade-wake noise of NASA's BO-105 measurements). No two blades are
//!   quite alike, in strength or in place (`BLADES`), so the pattern comes
//!   round once a revolution, and it drifts slowly as the air between does.
//! - **Blade slap** (blade-vortex interaction: each blade meeting the tip
//!   vortex of the one before; descents, decelerating, turns, the vortex
//!   ring state): a short crack of noise on every passage, sharpening the
//!   thump. It is heard most in front of and below the disc.
//! - **High-speed impulsive noise**, as the advancing tip nears Mach 0.9: a
//!   harder, sharper bang per blade, ahead of the aircraft in the disc's plane.
//! - **The Fenestron's whine**: its blades are unevenly spaced so that the
//!   tone spreads over several neighbouring harmonics of the fan's shaft
//!   rather than one loud note at its blade-passing frequency. The spacing
//!   is taken from `FAN_SPREAD` and each harmonic's share is worked out from
//!   it. There is also its broadband rush. An open tail rotor (`fenestron:
//!   false`) has evenly spaced blades: one tone.
//! - **The turbines**: each one's whine follows its gas generator speed,
//!   plus the starter's hum and the igniters' ticking while it is cranked,
//!   the whoosh as it lights off, and its exhaust's roar with its power.
//! - **The main gearbox**: two gear-mesh tones on the rotor's speed, stronger
//!   with the torque. They are loud in the cabin, which sits under the gearbox.
//! - **Damage**: a rotor out of balance beats once a revolution, with rattles,
//!   and a grinding as it winds down against something.
//!
//! - **A heavy two-blader** (`heavy`: the Huey's): few, wide, slow blades a
//!   long way apart. Each passage is then heard as a blow of its own rather
//!   than as part of a beat: a hard-edged low "wop" some 20 to 30 ms long
//!   with near silence after it, its loading noise impulsive enough to be
//!   loudest well above the blade passing's own 11 Hz, with a fainter
//!   second blow from the retreating side between. NASA's and the Army's
//!   UH-1 measurements (NASA TN D-6671 / 19720011376, 19770018136,
//!   20020043032; DTIC ADA123499) describe it: pulses a few ms wide, from
//!   blade-vortex interaction in descent and from the advancing tip's
//!   shocks, which at cruise passes Mach 0.88, heard ahead in the disc's
//!   plane. The lengths and levels here are est., set by ear's measures and
//!   the tests in audio.rs, not fitted to those records.
//!
//! Outside, the rotor's speeds are Doppler-shifted (`closing`), and each part
//! is louder where it radiates (`elev`, `front`). Inside, the thump comes
//! through the structure, the whop through the roof with the panels buzzing
//! in time with it, and the gearbox's and the turbines' whine from just
//! overhead (a turbine helicopter's cabin is loud, mostly in those); blade
//! slap and the fan are faint.
//!
//! The frequencies of the turbines and the gearbox are estimates chosen to
//! sound right. No acoustic data was used; see docs/helicopters.md.

use super::{kf, kt, smooth, Bq, Rng, DT, RATE, TAU};

/// What the synth is told about the helicopter, once a frame.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Heli {
    /// a helicopter is the aircraft (its sound replaces the engine's)
    pub on: bool,
    /// main rotor: revolutions per second, blades, its thrust over the
    /// weight, blade slap (0..1), the advancing tip's Mach number
    pub rev: f32,
    pub blades: f32,
    pub thrust: f32,
    pub slap: f32,
    pub tip_mach: f32,
    /// the anti-torque fan's revolutions per second, its blades, how hard
    /// it is working (0..1), and whether it is a Fenestron (unevenly spaced
    /// blades in a duct) rather than an open rotor; 0 rev: it is gone
    pub fan_rev: f32,
    pub fan_blades: f32,
    pub fan_load: f32,
    pub fenestron: bool,
    /// each turbine's gas generator speed (fraction of 100 %), burning,
    /// cranked by its starter, its power (0..1 of its rating)
    pub ng: [f32; 2],
    pub lit: [bool; 2],
    pub starter: [bool; 2],
    pub eng_power: [f32; 2],
    /// the gas generator's shaft frequency at 100 % (Hz) and the rotor's (Hz) at 100 %
    pub ng_hz: f32,
    pub rev_100: f32,
    /// the fan's (or tail rotor's) revolutions per second at 100 %
    pub fan_100: f32,
    /// how much of a heavy two-blader it is (0: many light blades .. 1: the Huey)
    pub heavy: f32,
    /// the drivetrain's torque (0..1 of its rating)
    pub torque: f32,
    /// damage: the rotor out of balance (0..1+), something grinding (0..1)
    pub unbalance: f32,
    pub grind: f32,
    /// where the listener is from the aircraft: above (+1) or below (-1) the
    /// disc's plane, ahead (+1) or behind (-1); how fast the two are closing (m/s)
    pub elev: f32,
    pub front: f32,
    pub closing: f32,
}

/// Harmonics of the main rotor's blade passing synthesised.
const NH: usize = 28;
/// Harmonics of the fan's shaft rate synthesised (its blade passing is the 10th or so).
const NF: usize = 40;
/// The fan's blades' spacing: each one this far (fraction of the even
/// spacing) off its even place, alternating with a slow wave round the fan.
/// (Est.: the H145's Fenestron's blades are unevenly spaced, a phase
/// modulation of the kind Eurocopter patented to spread its tone; the
/// real angles were not found.)
const FAN_SPREAD: f32 = 0.16;

/// Each blade's strength, and how far it comes off its even place (share of
/// the spacing). (Est.: blades in track differ by a few per cent; more here,
/// as the ear needs it to hear blades rather than a tone.)
const BLADES: [(f32, f32); 8] = [(1.30, 0.0), (0.86, 0.030), (1.06, -0.022), (0.80, 0.016), (0.98, -0.034), (1.12, 0.02), (0.84, -0.015), (1.0, 0.01)];

/// The mix (est.: measured against the other aircraft rather than taken
/// from acoustic data; audio.rs `a_helicopter_is_loud_and_audible` holds it). Outside: the thump (the
/// blade passing's harmonics, mostly too low for small speakers), each
/// blade's knock, its whop, the rush behind it, and the whole.
const T_THUMP: f32 = 0.16;
const T_KNOCK: f32 = 1.0;
const T_WOP: f32 = 2.0;
const T_CHUFF: f32 = 0.7;
const T_OUT: f32 = 0.85;
/// Inside: the low-passed thump, the whop through the roof, the panels'
/// buzz, the turbines' whine, the gearbox's, and the whole.
const I_THUMP: f32 = 0.5;
const I_WOP: f32 = 0.9;
const I_BUZZ: f32 = 0.6;
const I_WHINE: f32 = 0.5;
const I_GEAR: f32 = 3.0;
const I_OUT: f32 = 0.95;

pub(super) struct Rotor {
    /// what the game asked for, and the smoothed values the sound follows
    t: Heli,
    c: Heli,
    /// main rotor shaft phase (revolutions), the fan's, the turbines', the gearbox's
    ph: f32,
    fan_ph: f32,
    ng_ph: [[f32; 2]; 2],
    st_ph: [f32; 2],
    gear_ph: [f32; 2],
    /// the main rotor's harmonics' gains, and the fan's (cos, sin) weights
    g: [f32; NH],
    fan_w: [(f32, f32); NF],
    /// (the blade count and kind the weights were worked out for)
    fan_w_for: (f32, bool),
    /// the air each blade rushes through: two bands, and the slow drift of it all
    chuff_bp: [Bq; 2],
    /// each blade's whop: the burst of air it throws as it passes, in three bands
    wop_bp: [Bq; 3],
    /// the cabin's panels buzzing with the blades' beat
    buzz_bp: Bq,
    drift: [f32; 2],
    /// how strongly the passing blade's wake is blowing just now, about 0..1.3 (`Synth` chops the airstream's noise with it)
    pub(super) wash: f32,
    slap_bp: Bq,
    hsi_bp: Bq,
    fan_bp: Bq,
    roar: [Bq; 2],
    intake: Bq,
    whoosh_bp: [Bq; 2],
    whoosh: [f32; 2],
    lit_prev: [bool; 2],
    tick: [f32; 2],
    grind_bp: [Bq; 2],
    grind_slow: f32,
    rattle_bp: Bq,
    /// the cabin's low-pass on the turbines and the thump's body
    in_lp: [f32; 4],
    k_in: [f32; 3],
}

impl Rotor {
    pub(super) fn new() -> Self {
        Self {
            t: Heli::default(),
            c: Heli::default(),
            ph: 0.0,
            fan_ph: 0.0,
            ng_ph: [[0.0; 2]; 2],
            st_ph: [0.0; 2],
            gear_ph: [0.0; 2],
            g: [0.0; NH],
            fan_w: [(0.0, 0.0); NF],
            fan_w_for: (-1.0, false),
            chuff_bp: [Bq::new(Bq::bp, 380.0, 0.7), Bq::new(Bq::bp, 1150.0, 0.6)],
            wop_bp: [Bq::new(Bq::bp, 170.0, 0.8), Bq::new(Bq::bp, 480.0, 0.9), Bq::new(Bq::bp, 1300.0, 0.8)],
            buzz_bp: Bq::new(Bq::bp, 300.0, 1.6),
            drift: [0.0; 2],
            wash: 0.0,
            slap_bp: Bq::new(Bq::bp, 650.0, 0.8),
            hsi_bp: Bq::new(Bq::bp, 1600.0, 0.7),
            fan_bp: Bq::new(Bq::bp, 900.0, 1.2),
            roar: [Bq::new(Bq::lp, 380.0, 0.7), Bq::new(Bq::lp, 380.0, 0.7)],
            intake: Bq::new(Bq::bp, 5200.0, 1.4),
            whoosh_bp: [Bq::new(Bq::bp, 400.0, 0.9), Bq::new(Bq::bp, 400.0, 0.9)],
            whoosh: [0.0; 2],
            lit_prev: [false; 2],
            tick: [0.0; 2],
            grind_bp: [Bq::new(Bq::bp, 1400.0, 3.0), Bq::new(Bq::ring, 2900.0, 18.0)],
            grind_slow: 0.0,
            rattle_bp: Bq::new(Bq::bp, 1100.0, 1.5),
            in_lp: [0.0; 4],
            k_in: [kf(260.0), kf(900.0), kf(120.0)],
        }
    }

    /// Every `TICK` samples: follow the game's values, retune.
    pub(super) fn control(&mut self, h: &Heli, cabin: f32) {
        self.t = *h;
        let (t, c) = (&self.t, &mut self.c);
        let sm = |a: &mut f32, b: f32, tau: f32| *a += (b - *a) * kt(tau);
        sm(&mut c.rev, t.rev, 0.03);
        sm(&mut c.thrust, t.thrust, 0.06);
        sm(&mut c.slap, t.slap, 0.12);
        sm(&mut c.tip_mach, t.tip_mach, 0.1);
        sm(&mut c.fan_rev, t.fan_rev, 0.03);
        sm(&mut c.fan_load, t.fan_load, 0.06);
        sm(&mut c.torque, t.torque, 0.08);
        sm(&mut c.unbalance, t.unbalance, 0.05);
        sm(&mut c.grind, t.grind, 0.05);
        sm(&mut c.elev, t.elev, 0.08);
        sm(&mut c.front, t.front, 0.08);
        sm(&mut c.closing, t.closing, 0.1);
        for e in 0..2 {
            sm(&mut c.ng[e], t.ng[e], 0.05);
            sm(&mut c.eng_power[e], t.eng_power[e], 0.08);
        }
        (c.on, c.blades, c.fan_blades, c.fenestron, c.lit, c.starter, c.ng_hz, c.rev_100, c.fan_100, c.heavy) = (t.on, t.blades, t.fan_blades, t.fenestron, t.lit, t.starter, t.ng_hz, t.rev_100, t.fan_100, t.heavy);
        // The thump: smooth loading falls off steeply (h^-1.8), slap and the
        // advancing tip's shocks keep the upper harmonics up (to h^-1.2).
        let hsi = smooth(0.80, 0.92, c.tip_mach);
        let imp = (c.slap + hsi).min(1.0);
        let ex = 1.8 - 0.6 * imp;
        let bpf = c.rev * c.blades.max(1.0);
        for (h, g) in self.g.iter_mut().enumerate() {
            let f = (h + 1) as f32 * bpf;
            *g = ((h + 1) as f32).powf(-ex) * (1.0 - smooth(0.38 * RATE as f32, 0.45 * RATE as f32, f));
            if c.heavy > 0.0 {
                // (a pulse some 12 ms wide, 8 when it slaps: flat through the low
                // harmonics, the first few, felt more than heard, held back)
                let w = f * (0.012 - 0.004 * imp);
                let p = 0.30 * (-(w * w)).exp() * (0.25 + 0.75 * smooth(8.0, 45.0, f));
                *g += (p - *g) * c.heavy;
            }
        }
        // The fan's harmonics: each one's share from where its blades are.
        let nb = c.fan_blades.round().max(1.0);
        if self.fan_w_for != (nb, c.fenestron) {
            self.fan_w_for = (nb, c.fenestron);
            let n = nb as usize;
            let spread = if c.fenestron { FAN_SPREAD } else { 0.0 };
            let ang: Vec<f32> = (0..n).map(|k| TAU / nb * (k as f32 + spread * (TAU * k as f32 * 2.0 / nb).sin())).collect();
            for (h, w) in self.fan_w.iter_mut().enumerate() {
                let hh = (h + 1) as f32;
                // (each blade's pulse: most of it within twice the blade passing)
                // (a two-bladed tail rotor's is narrow against its spacing: a buzz, not a hum)
                let env = (-(hh / (if nb < 3.0 { 5.0 } else { 1.7 } * nb)).powi(2)).exp();
                let (cs, sn) = ang.iter().fold((0.0, 0.0), |(a, b), &x| (a + (hh * x).cos(), b + (hh * x).sin()));
                *w = (env * cs / nb, env * sn / nb);
            }
        }
        let fan_bpf = c.fan_rev * nb;
        self.fan_bp.bp((fan_bpf * 1.4).clamp(200.0, 9000.0), 1.0);
        self.slap_bp.bp(450.0 + 450.0 * c.slap, 0.8);
        // (the slower the blades the duller their rush: a swish as the rotor winds up)
        let nr = (c.rev / c.rev_100.max(0.1)).clamp(0.1, 1.2);
        self.chuff_bp[0].bp(120.0 + 260.0 * nr, 0.7);
        self.chuff_bp[1].bp(300.0 + 850.0 * nr, 0.6);
        self.wop_bp[0].bp(70.0 + 110.0 * nr, 0.8);
        self.wop_bp[1].bp(200.0 + 300.0 * nr + 250.0 * c.slap, 0.9);
        self.wop_bp[2].bp(700.0 + 700.0 * nr + 900.0 * c.slap, 0.8);
        if c.heavy > 0.0 {
            // (a wide chord's blow is lower: 85, 230 and 750 Hz)
            let k = c.heavy;
            self.wop_bp[0].bp((70.0 + 110.0 * nr) * (1.0 - 0.53 * k), 0.8);
            self.wop_bp[1].bp((200.0 + 300.0 * nr) * (1.0 - 0.54 * k) + 250.0 * c.slap, 0.8);
            self.wop_bp[2].bp((700.0 + 700.0 * nr) * (1.0 - 0.46 * k) + 900.0 * c.slap, 0.7);
        }
        let dop = 1.0 + (340.0 / (340.0 - c.closing.clamp(-120.0, 120.0)) - 1.0) * (1.0 - cabin);
        // (the whoosh rises in pitch as it dies away)
        for (bq, w) in self.whoosh_bp.iter_mut().zip(self.whoosh) {
            bq.bp(260.0 + (1.0 - w) * 1500.0, 0.9);
        }
        self.grind_bp[0].bp((600.0 + 1400.0 * (c.rev / c.rev_100.max(1.0)).min(1.2)) * dop, 3.0);
        self.k_in = [kf(260.0), kf(900.0), kf(120.0)];
    }

    /// The pitch shift of the outside sound as the aircraft comes and goes.
    fn doppler(&self, cabin: f32) -> f32 {
        let d = 340.0 / (340.0 - self.c.closing.clamp(-120.0, 120.0));
        1.0 + (d - 1.0) * (1.0 - cabin)
    }

    /// One sample: outside, and as heard in the cabin.
    pub(super) fn sample(&mut self, cabin: f32, rng: &mut Rng) -> (f32, f32) {
        let c = self.c;
        if !c.on {
            return (0.0, 0.0);
        }
        let dop = self.doppler(cabin);
        let nz = rng.f();
        // ---- the main rotor
        let nr = (c.rev / c.rev_100.max(0.1)).max(0.0);
        let level = nr.min(1.3).powi(2);
        self.ph = (self.ph + c.rev * dop * DT).fract();
        let b = (self.ph * c.blades.max(1.0)).fract();
        let c1 = (TAU * b).cos();
        // the pulse train by recurrence: cos((h+1)x) = 2 cos x cos(hx) - cos((h-1)x)
        let (mut cm, mut ch) = (1.0f32, c1);
        let mut thump = 0.0;
        for g in &self.g {
            thump += g * ch;
            let n = 2.0 * c1 * ch - cm;
            (cm, ch) = (ch, n);
        }
        // a rotor out of balance: louder one blade in five, and its beat
        let rev1 = (TAU * self.ph).cos();
        let unb = c.unbalance.min(1.5);
        let load = 0.35 + 0.65 * c.thrust.clamp(0.0, 1.5);
        // (slap and the shocks add their own impulsive part to the thump too)
        let thump = thump * level * load * (1.0 + 0.5 * unb * rev1) * T_THUMP * (1.0 + 0.6 * c.slap.min(1.0));
        // the chop: this blade's knock and its rush of air
        let nb = c.blades.max(1.0);
        let bi = (self.ph * nb) as usize % BLADES.len();
        let (amp, off) = BLADES[bi];
        // (two blades tracked alike: a long-short-long limp otherwise)
        let heavy = c.heavy;
        let (amp, off) = (amp + (1.0 + (amp - 1.0) * 0.35 - amp) * heavy, off * (1.0 - 0.7 * heavy));
        // how long since it passed (share of the spacing, and seconds)
        let since = b - 0.05 - off;
        let t = since / (c.rev * nb * dop).max(0.5);
        // (the air between stirs: up and down by a fifth or so, over a second)
        self.drift[0] += (rng.f() * 110.0 - self.drift[0]) * (DT * 2.5);
        self.drift[1] += (self.drift[0] - self.drift[1]) * (DT * 6.0);
        let drift = 1.0 + self.drift[1].clamp(-0.3, 0.3);
        let hard = 0.55 + 0.45 * smooth(0.60, 0.82, c.tip_mach) + 0.8 * c.slap.min(1.0);
        let knock = if t > 0.0 && c.blades > 0.5 {
            let env = (1.0 - (-t / 0.0012).exp()) * (1.0 - smooth(0.75, 0.93, since));
            ((TAU * 88.0 * dop * t).sin() * (-t / 0.0085).exp() + 0.65 * (TAU * 212.0 * dop * t).sin() * (-t / 0.0048).exp()) * env
        } else {
            0.0
        };
        let knock = if heavy > 0.0 && t > 0.0 && c.blades > 0.5 {
            // the wop's body: a blow that falls in pitch, 78 Hz to 52 Hz, gone in some 30 ms
            let env = (1.0 - (-t / 0.0016).exp()) * (1.0 - smooth(0.80, 0.95, since));
            let fall = TAU * dop * (52.0 * t + 26.0 * 0.018 * (1.0 - (-t / 0.018).exp()));
            let blow = (fall.sin() * (-t / 0.020).exp() * 1.25 + 0.7 * (2.6 * fall).sin() * (-t / 0.0095).exp()) * env;
            knock + (blow - knock) * heavy
        } else {
            knock
        };
        let knock = knock * amp * level * load * hard * drift * T_KNOCK;
        // (its rush comes up quickly as the blade arrives and trails off behind it)
        let puff = {
            let x = (b - off).rem_euclid(1.0);
            let up = smooth(0.0, 0.14, x);
            up * (-(x - 0.14).max(0.0) * (4.2 + 3.0 * heavy)).exp() * (1.0 - smooth(0.90, 1.0, x))
        };
        self.wash = if c.blades > 0.5 { puff * amp * nr.min(1.0) } else { 0.0 };
        // (in forward flight the advancing blades meet the air faster, and bite harder)
        let fast = smooth(0.66, 0.84, c.tip_mach);
        let bite = 1.0 + 1.1 * fast;
        let air = self.chuff_bp[0].run(nz) * 1.5 + self.chuff_bp[1].run(nz) * 0.85;
        let chuff = if c.blades > 0.5 { air * puff * amp * nr.min(1.3).powf(1.5) * (0.5 + 0.5 * load) * drift * bite * T_CHUFF } else { 0.0 };
        // the whop: what the ear takes for a helicopter. Each blade throws a
        // short, hard burst of air, low and mid, that snaps on as it passes
        // (a millisecond or so) and is gone within a third of the spacing;
        // harder with the load, in forward flight and when the blades slap.
        let wop = if c.blades > 0.5 {
            let x = (b - off).rem_euclid(1.0);
            let hit = smooth(0.0, 0.03, x) * (-(x - 0.03).max(0.0) / 0.13).exp() * (1.0 - smooth(0.85, 1.0, x));
            let hit = if heavy > 0.0 {
                // in seconds: up in 1.5 ms, gone in some 25, and the retreating
                // blade's fainter one half way to the next
                let s = 1.0 / (c.rev * nb * dop).max(0.5);
                let pulse = |x: f32| { let t = x * s; smooth(0.0, 0.0022, t) * (-(t - 0.0022).max(0.0) / 0.0115).exp() };
                let two = pulse(x) + 0.16 * pulse((x + 0.52).fract());
                hit + (two * 1.35 * (1.0 - smooth(0.93, 1.0, x)) - hit) * heavy
            } else {
                hit
            };
            let n = self.wop_bp[0].run(nz) * 1.5 + self.wop_bp[1].run(nz) * 1.0 + self.wop_bp[2].run(nz) * (0.25 + 0.6 * c.slap.min(1.0) + 0.35 * fast);
            n * hit * amp * level * (0.3 + 0.7 * load) * drift * bite * T_WOP
        } else {
            0.0
        };
        // the cabin's panels buzzing with each blade's beat
        let pulse = (0.5 + 0.5 * c1).powi(6);
        let buzz = self.buzz_bp.run(nz) * pulse * level * (0.4 + 0.6 * load);
        // blade slap: a crack of noise as each blade passes
        let w = 0.5 + 0.5 * c1;
        // (as long in time for a slow rotor's blades: some 10 ms)
        let gate = if heavy > 0.0 { w.powf(4.0 + 26.0 * heavy) } else { (w * w) * (w * w) };
        // (wider than the thump's peak and not so tall: it is the blades'
        // crack that is heard, and a sharper spike only drives the limiter)
        let slap = self.slap_bp.run(nz) * gate * c.slap * level * 4.0;
        // the advancing tip's shocks
        let hsi_k = smooth(0.80, 0.92, c.tip_mach);
        let hsi = if hsi_k > 0.0 { (self.hsi_bp.run(nz) * 1.5 + 0.6) * gate.powi(if heavy > 0.5 { 6 } else { 12 }) * hsi_k * (1.0 + 0.8 * heavy) * level * 1.2 } else { 0.0 };
        // ---- the fan
        let mut fan = 0.0;
        if c.fan_rev > 0.05 {
            self.fan_ph = (self.fan_ph + c.fan_rev * dop * DT).fract();
            let (fs, fc) = (TAU * self.fan_ph).sin_cos();
            let (mut zs, mut zc) = (fs, fc);
            let f1 = c.fan_rev * dop;
            for (h, (wc, ws)) in self.fan_w.iter().enumerate() {
                let f = (h + 1) as f32 * f1;
                if f > 0.42 * RATE as f32 {
                    break;
                }
                fan += wc * zc + ws * zs;
                (zc, zs) = (zc * fc - zs * fs, zs * fc + zc * fs);
            }
            let fl = (c.fan_rev / c.fan_100.max(0.1)).min(1.3).powi(2).min(1.5);
            let fan_level = fl * (0.3 + 0.7 * c.fan_load.clamp(0.0, 1.2));
            // (it breathes with the main rotor's wake, blade by blade)
            fan = (fan * 0.085 + self.fan_bp.run(nz) * 0.05) * fan_level * (0.75 + 0.5 * puff);
        }
        // ---- the turbines
        let mut turb = 0.0;
        let mut roar = 0.0;
        let mut start = 0.0;
        for e in 0..2 {
            let ng = c.ng[e].max(0.0);
            if ng < 0.005 && self.whoosh[e] < 1e-3 {
                self.lit_prev[e] = c.lit[e];
                continue;
            }
            let f0 = c.ng_hz * ng * dop;
            let mut wv = 0.0;
            for (k, (m, a)) in [(3.4f32, 0.012f32), (5.1, 0.007)].iter().enumerate() {
                let ph = &mut self.ng_ph[e][k];
                *ph = (*ph + f0 * m * (1.0 + 0.0021 * e as f32) * DT).fract();
                wv += (TAU * *ph).sin() * a;
            }
            turb += wv * smooth(0.04, 0.5, ng) * (0.5 + 0.5 * ng) * (1.0 + 0.8 * heavy);
            // the starter's hum and the igniters' ticking while it is cranked, unlit
            if c.starter[e] {
                self.st_ph[e] = (self.st_ph[e] + (90.0 + 900.0 * ng.min(0.3)) * DT).fract();
                let x = TAU * self.st_ph[e];
                start += (x.sin() + 0.4 * (2.0 * x).sin() + 0.2 * (3.0 * x).sin()) * 0.012;
                if !c.lit[e] {
                    self.tick[e] -= DT;
                    if self.tick[e] <= 0.0 {
                        self.tick[e] = 0.16;
                    }
                    if self.tick[e] > 0.155 {
                        start += rng.f() * 0.12;
                    }
                }
            }
            // light-off: a whoosh as the flame catches
            if c.lit[e] && !self.lit_prev[e] {
                self.whoosh[e] = 1.0;
            }
            self.lit_prev[e] = c.lit[e];
            if self.whoosh[e] > 1e-3 {
                start += self.whoosh_bp[e].run(rng.f()) * self.whoosh[e] * 0.5;
                self.whoosh[e] *= 1.0 - DT / 1.1;
            }
            if c.lit[e] {
                roar += self.roar[e].run(rng.f()) * (0.02 + 0.12 * c.eng_power[e].clamp(0.0, 1.2)) * smooth(0.3, 0.8, ng);
            }
        }
        let hiss = self.intake.run(nz) * 0.02 * (c.ng[0] + c.ng[1]).min(2.0) * 0.5;
        // ---- the main gearbox
        let mut gear = 0.0;
        if c.rev > 0.1 {
            for (k, (m, a)) in [(293.0f32, 0.010f32), (476.0, 0.006)].iter().enumerate() {
                let ph = &mut self.gear_ph[k];
                *ph = (*ph + c.rev * m * dop * DT).fract();
                gear += (TAU * *ph).sin() * a;
            }
            gear *= level.min(1.2) * (0.4 + 0.6 * c.torque.clamp(0.0, 1.3));
        }
        // ---- damage: rattles once a revolution, grinding
        let mut harm = 0.0;
        if unb > 0.01 {
            let r = 0.5 + 0.5 * rev1;
            let r4 = (r * r) * (r * r);
            harm += self.rattle_bp.run(rng.f()) * r4 * r4 * unb * level.max(0.2) * 0.6;
        }
        if c.grind > 0.01 {
            self.grind_slow += (rng.f() - self.grind_slow) * 0.002;
            let scrape = 0.5 + 0.5 * self.grind_slow.abs().min(1.0) * 2.0;
            let g = self.grind_bp[0].run(rng.f()) * scrape;
            harm += (g + self.grind_bp[1].run(g * 0.15)) * c.grind * 0.45;
        }

        // ---- outside: each where it radiates
        let below = (-c.elev).max(0.0);
        let ahead = c.front.max(0.0);
        let in_plane = 1.0 - c.elev.abs().min(1.0);
        let ext = thump * (1.0 + 0.5 * below)
            + knock * (1.0 + 0.4 * below + 0.2 * ahead)
            + wop * (1.0 + 0.5 * below + 0.2 * ahead)
            + chuff * (1.0 + 0.4 * below)
            + slap * (1.0 + 0.9 * ahead + 0.6 * below)
            + hsi * ahead * in_plane * 1.5
            + fan * (1.0 + 0.4 * (-c.front).max(0.0))
            + (turb + hiss) * 0.5
            + roar * 1.2
            + start
            + gear * 0.10
            + harm;
        // (the mix's headroom: blade slap's peaks stand well above the thump)
        // (a heavy two-blader's blows stand alone: its level leaves them their peaks, and slap room over them)
        let room = 1.0 - 0.42 * heavy;
        let ext = ext * T_OUT * room;
        // ---- inside: the thump through the structure, the gearbox through the roof, the rest muffled
        let [k0, k1, k2] = self.k_in;
        self.in_lp[0] += (thump + knock - self.in_lp[0]) * k0;
        self.in_lp[3] += (chuff + wop - self.in_lp[3]) * k1;
        self.in_lp[1] += ((turb + hiss + roar + start) - self.in_lp[1]) * k1;
        self.in_lp[2] += (rev1 * unb * level - self.in_lp[2]) * k2;
        // (the blades' beat comes through loud: the whop through the roof and
        // the panels buzzing with it; the turbines' whine and the gearbox's,
        // just over the head, are what a turbine helicopter's cabin is loudest in)
        let int = (self.in_lp[0] * I_THUMP
            + thump * 0.06
            + knock * 0.30
            + self.in_lp[3] * I_WOP
            + wop * 0.12
            + buzz * I_BUZZ
            + slap * 0.35
            + fan * 0.15
            + self.in_lp[1] * 0.45
            + (turb + hiss) * I_WHINE
            + gear * I_GEAR
            + harm * 1.2
            + self.in_lp[2] * 0.25)
            * I_OUT
            * room;
        (ext, int)
    }
}
