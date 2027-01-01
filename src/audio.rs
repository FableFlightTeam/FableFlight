//! Procedural sound, synthesised live in stereo, over recordings (generated
//! with ElevenLabs, see assets/audio): the fighters' engines are recordings
//! (`Fighter`); the light singles', the airliners' and the C-130's engines
//! and cockpits, the rain on the windshield, the flap motor, the touchdown,
//! the gear locking and the explosions are recordings under the synthesis,
//! which keeps what has to follow the aircraft exactly (`Beds`); so are the
//! thrust reversers, the spoilers' rumble, the cockpit's switches and the
//! fighters' canopies, which have no synthesised sound at all.
//!
//! The aircraft: a four-cylinder engine (each cylinder's exhaust pulse rung
//! through the pipe's resonances, so it lopes at idle and roars at full
//! power, misfires and knocks when damaged, and pops when the throttle is
//! chopped), the propeller's blade-pass buzz that turns raspy as its tips
//! near the speed of sound, wind, gear and flap motors, tyres, airframe
//! creaks and groans when overstressed, turbulence thumps and rattles, stall
//! buffet and flutter. Its sounds fade and dull with the camera's distance;
//! from the cockpit they are heard through the cabin: the engine as a boom
//! through the firewall, the wind as a muffled roar with a whistle at the
//! door seals, creaks and rattles close by, in a small boxy room.
//!
//! The cockpit warnings: stall horn, terrain / pull-up, nose-dive, too-low
//! and sink-rate beepers, the overspeed clacker and the gear-up horn.
//!
//! And the world: explosions and fire, thunder (a crack and a tearing roar
//! close by, a long low rumble rolling in from far off, arriving at the speed
//! of sound), and rain (a hiss all round; in the cockpit, drops drumming on
//! the windshield and roof, turning into a roar at speed).
//!
//! In the main menu, music (see `music`): recorded chord progressions in a
//! random order, with light aircraft flying over now and then.
use parking_lot::Mutex;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::num::NonZero;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

mod music;
pub(crate) mod radio;
pub(crate) mod rotor;
pub use rotor::Heli;

/// The cockpit warnings that are sounding.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Warn {
    /// stall horn, 0..1 as the wing nears the stall
    pub stall: f32,
    /// terrain dead ahead, or the ground coming up fast
    pub pull_up: bool,
    /// nose well down and going down fast, 0..1 by how steep
    pub dive: f32,
    /// low with the gear up and descending, or terrain a little way ahead
    pub too_low: bool,
    /// descending fast near the ground
    pub sink: bool,
    /// past the never-exceed speed, 0..1
    pub overspeed: f32,
    /// throttle back near the ground with the gear up
    pub gear: bool,
    /// the missile seeker's growl: 0 silent, 0.1 searching, up to 1 locked
    pub seeker: f32,
    /// the autopilot has just let go: its disconnect tone
    pub ap_off: bool,
    /// a helicopter's rotor speed: low (a warbling horn) or high (a steady tone)
    pub nr_low: bool,
    pub nr_high: bool,
}

/// What the sound is made from, set once a frame.
#[derive(Clone, Copy, Default, Debug)]
pub struct Params {
    /// 1 while flying; 0 paused, in the menu or crashed (the aircraft falls silent)
    pub live: f32,
    /// the game's sounds' volume (0 = muted)
    pub master: f32,
    /// the menu music's volume: 0 out of the menu (it fades out and stops)
    pub music: f32,
    /// engine revolutions per minute
    pub rpm: f32,
    /// power being made, 0..1 of rated, and where the throttle is
    pub power: f32,
    pub throttle: f32,
    /// engine and propeller condition, 0 dead .. 1 sound
    pub health: f32,
    pub prop: f32,
    /// m/s through the air, and the speed where the airframe starts to howl (0: a light single's)
    pub airspeed: f32,
    pub vne: f32,
    /// the engine is a turbofan (1) rather than a piston single (0), and its fan speed (fraction of N1)
    pub jet: f32,
    pub n1: f32,
    /// the jet is a fighter's pair of afterburning engines (1), played from recordings, or of
    /// afterburning turbojets (2: lower, rougher, howling at part power); how far the afterburners are lit, 0..1
    pub fighter: f32,
    pub burner: f32,
    /// there are four of those engines, in pods far behind the flight deck (1), not a pair behind the seat (0)
    pub four: f32,
    /// the engines are four turboprops (1, see `Turboprop`; `rpm` is then the propellers' speed)
    pub turboprop: f32,
    /// a rocket's engines (see `Rocket`): how hard they burn, 0..1 of all of them flat out, and
    /// the air's density there as a fraction of sea level's (what carries their sound)
    pub rocket: f32,
    pub air: f32,
    pub g_load: f32,
    /// RMS vertical turbulence, m/s
    pub rough: f32,
    /// sudden change in load just now (g), for the airframe shaking
    pub jolt: f32,
    /// stall buffet 0..1, control-surface flutter 0..
    pub buffet: f32,
    pub flutter: f32,
    /// gear 0 up .. 1 down; whether the gear / flap motors are running
    pub gear: f32,
    pub gear_moving: f32,
    pub flaps: f32,
    pub flaps_moving: f32,
    /// thrust reversers deployed 0..1 (a jet's, on the ground), spoiler panels up 0..1
    pub reverser: f32,
    pub spoilers: f32,
    /// speed over the ground with the wheels on it, m/s; wheel brakes on
    pub rolling: f32,
    pub braking: f32,
    /// metal grinding along the ground 0..1, foliage brushing past 0..1
    pub scrape: f32,
    pub foliage: f32,
    /// windshield cracked (wind whistles in) 0..1
    pub cracked: f32,
    /// 1 in the cockpit, 0 outside
    pub cabin: f32,
    /// camera's distance from the aircraft, m
    pub dist: f32,
    /// fire burning near the camera 0..1
    pub fire: f32,
    /// rain falling where the camera is 0..1, and how much of it is hail 0..1
    pub rain: f32,
    pub hail: f32,
    /// how far the aircraft and the weather drop under a voice on the radio:
    /// 0 not at all (flying), 1 by `DUCK_DB` (a video's narration)
    pub duck: f32,
    pub warn: Warn,
    /// a helicopter (see `rotor`): its sound replaces the engine's
    pub heli: Heli,
}

impl Params {
    fn vne_or(&self) -> f32 {
        if self.vne > 0.0 { self.vne } else { 83.9 }
    }
}

/// One-off sounds.
#[derive(Clone, Copy, Debug)]
pub enum Event {
    /// an explosion (power ~0.2 .. 2)
    Boom(f32),
    /// something on the airframe breaking off
    Snap(f32),
    /// a turbulence jolt through the airframe (strength in g)
    Bump(f32),
    /// tyres meeting the runway (sink rate, m/s)
    Touch(f32),
    /// gear locking up or down
    Clunk(f32),
    /// ploughing through a tree
    Crunch(f32),
    /// something big going into the water (~0.2 .. 2)
    Splash(f32),
    /// lightning struck: the thunder reaches the ear `delay` s from now, from
    /// the nearest bit of its channel `near` m away to the farthest `far` m;
    /// strength ~0.5..2; pan -1 (left) .. 1 (right)
    Thunder { delay: f32, near: f32, far: f32, power: f32, pan: f32 },
    /// a missile leaving its rail (strength ~0.2 .. 2)
    Missile(f32),
    /// a nuclear shockwave reaching the listener (`dist` m, `yield_kt`, stereo `pan`)
    Nuke { dist: f32, yield_kt: f32, pan: f32 },
    /// a rotor blade striking something (~0.2 .. 2): a crack and a thud
    BladeStrike(f32),
    /// composite (glass and carbon fibre) shattering into splinters
    Shatter(f32),
    /// metal tearing: a tail boom, a mast, a gearbox's mounts
    Tear(f32),
    /// pieces raining down and skittering about
    Clatter(f32),
    /// the crew alerting system: a new warning (true: the triple chime) or caution (a single one)
    Chime(bool),
    /// a cockpit control worked by hand (see `Switch`)
    Switch(Switch),
    /// the canopy starting to open (true) or to shut
    Canopy(bool),
}

/// What kind of cockpit control was worked: each has its own recorded click.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Switch {
    /// a toggle or rocker switch
    Toggle,
    /// a knob or wheel turned a detent
    Knob,
    /// a push button
    Button,
    /// a lever into its detent: the gear handle, the speedbrake, the parking brake
    Lever,
}

#[derive(Default)]
struct Shared {
    params: Mutex<Params>,
    events: Mutex<Vec<Event>>,
    /// ATC messages waiting to go out on the radio (see `radio`)
    radio: Mutex<std::collections::VecDeque<radio::Transmission>>,
}

pub struct Audio {
    shared: Arc<Shared>,
    sink: Mutex<Option<rodio::MixerDeviceSink>>,
    /// Set by the stream error callback (or when no device was open) so `set`
    /// retries opening the default output after a short cooldown.
    broken: Arc<AtomicBool>,
    last_try: Mutex<Instant>,
    /// a synth with no sound device, pulled by `take` (for recording videos)
    offline: Option<Mutex<Synth>>,
}

impl Audio {
    fn open_sink(shared: &Arc<Shared>, broken: &Arc<AtomicBool>) -> Option<rodio::MixerDeviceSink> {
        let flag = broken.clone();
        let cb = move |err| {
            log::warn!("audio stream error (will reopen): {err}");
            flag.store(true, Ordering::Relaxed);
        };
        let sink = rodio::DeviceSinkBuilder::from_default_device()
            .and_then(|b| b.with_error_callback(cb).open_sink_or_fallback())
            .or_else(|_| rodio::DeviceSinkBuilder::open_default_sink())
            .map_err(|e| log::warn!("no sound: {e}"))
            .ok()?;
        music::preload();
        sink.mixer().add(Synth::new(shared.clone()));
        Some(sink)
    }

    pub fn new() -> Option<Self> {
        let shared = Arc::new(Shared::default());
        let broken = Arc::new(AtomicBool::new(false));
        let sink = Self::open_sink(&shared, &broken);
        if sink.is_none() {
            broken.store(true, Ordering::Relaxed);
        }
        Some(Self { shared, sink: Mutex::new(sink), broken, last_try: Mutex::new(Instant::now()), offline: None })
    }
    /// No sound device: samples are generated on demand with `take`.
    pub fn offline() -> Self {
        let shared = Arc::new(Shared::default());
        music::preload();
        let synth = Synth::new(shared.clone());
        Self { shared, sink: Mutex::new(None), broken: Arc::new(AtomicBool::new(false)), last_try: Mutex::new(Instant::now()), offline: Some(Mutex::new(synth)) }
    }
    pub const RATE: u32 = RATE;
    /// The next `n` stereo samples of an offline synth (empty with a device).
    pub fn take(&self, n: usize) -> Vec<[f32; 2]> {
        let Some(s) = &self.offline else { return Vec::new() };
        let mut s = s.lock();
        (0..n).map(|_| [s.next().unwrap_or(0.0), s.next().unwrap_or(0.0)]).collect()
    }
    pub fn set(&self, p: Params) {
        *self.shared.params.lock() = p;
        if self.offline.is_none() && self.broken.load(Ordering::Relaxed) {
            let mut last = self.last_try.lock();
            if last.elapsed() >= Duration::from_secs(3) {
                *last = Instant::now();
                drop(last);
                let mut guard = self.sink.lock();
                // Drop the dead stream before opening a fresh one.
                *guard = None;
                self.broken.store(false, Ordering::Relaxed);
                if let Some(s) = Self::open_sink(&self.shared, &self.broken) {
                    log::info!("audio output restored");
                    *guard = Some(s);
                } else {
                    self.broken.store(true, Ordering::Relaxed);
                }
            }
        }
    }
    pub fn event(&self, e: Event) {
        let mut ev = self.shared.events.lock();
        if ev.len() < 64 {
            ev.push(e);
        }
    }
    pub fn boom(&self, power: f32) {
        self.event(Event::Boom(power));
    }
    /// A message on the radio (atc): heard in the headset, whatever the
    /// camera, after any still playing; it holds while the game is paused.
    pub fn radio(&self, t: radio::Transmission) {
        let mut q = self.shared.radio.lock();
        if q.len() < 8 {
            q.push_back(t);
        }
    }
}

/// Never-exceed speed, m/s.
const RATE: u32 = 44100;
const DT: f32 = 1.0 / RATE as f32;
/// Parameters are smoothed and filters retuned every this many samples.
const TICK: u32 = 64;
const TICK_DT: f32 = TICK as f32 * DT;
const MAX_VOICES: usize = 32;
/// The aircraft and the weather under a narrated voice: 9 dB down.
const DUCK: f32 = 0.355;

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// One-pole coefficient for a cutoff (Hz).
fn kf(f: f32) -> f32 {
    1.0 - (-TAU * f * DT).exp()
}
/// Per-tick smoothing coefficient for a time constant (s).
fn kt(tau: f32) -> f32 {
    1.0 - (-TICK_DT / tau).exp()
}
/// Per-sample decay factor for a time constant (s).
fn decay(tau: f32) -> f32 {
    (-DT / tau).exp()
}
fn pan(y: f32, p: f32) -> (f32, f32) {
    (y * ((1.0 - p) * 0.5).sqrt(), y * ((1.0 + p) * 0.5).sqrt())
}

struct Rng(u32);
impl Rng {
    /// -1..1
    fn f(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 as f32 / u32::MAX as f32) * 2.0 - 1.0
    }
    /// 0..1
    fn u(&mut self) -> f32 {
        self.f() * 0.5 + 0.5
    }
    fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.u()
    }
}

/// A biquad filter (RBJ cookbook), transposed direct form II.
#[derive(Clone, Copy, Default)]
struct Bq {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
}

impl Bq {
    fn coefs(&mut self, b: [f32; 3], a: [f32; 3]) {
        let n = 1.0 / a[0];
        (self.b0, self.b1, self.b2, self.a1, self.a2) = (b[0] * n, b[1] * n, b[2] * n, a[1] * n, a[2] * n);
    }
    fn w(f: f32, q: f32) -> (f32, f32) {
        let w = TAU * f.clamp(5.0, RATE as f32 * 0.45) * DT;
        let (s, c) = w.sin_cos();
        (s / (2.0 * q.max(0.05)), c)
    }
    fn lp(&mut self, f: f32, q: f32) {
        let (al, c) = Self::w(f, q);
        self.coefs([(1.0 - c) * 0.5, 1.0 - c, (1.0 - c) * 0.5], [1.0 + al, -2.0 * c, 1.0 - al]);
    }
    fn hp(&mut self, f: f32, q: f32) {
        let (al, c) = Self::w(f, q);
        self.coefs([(1.0 + c) * 0.5, -(1.0 + c), (1.0 + c) * 0.5], [1.0 + al, -2.0 * c, 1.0 - al]);
    }
    /// Band-pass with unity gain at the centre.
    fn bp(&mut self, f: f32, q: f32) {
        let (al, c) = Self::w(f, q);
        self.coefs([al, 0.0, -al], [1.0 + al, -2.0 * c, 1.0 - al]);
    }
    /// Band-pass scaled so a unit impulse rings at about unit amplitude.
    fn ring(&mut self, f: f32, q: f32) {
        let (al, c) = Self::w(f, q);
        self.coefs([0.5, 0.0, -0.5], [1.0 + al, -2.0 * c, 1.0 - al]);
    }
    fn peak(&mut self, f: f32, q: f32, db: f32) {
        let (al, c) = Self::w(f, q);
        let a = 10f32.powf(db / 40.0);
        self.coefs([1.0 + al * a, -2.0 * c, 1.0 - al * a], [1.0 + al / a, -2.0 * c, 1.0 - al / a]);
    }
    fn new(kind: fn(&mut Self, f32, f32), f: f32, q: f32) -> Self {
        let mut b = Self::default();
        kind(&mut b, f, q);
        b
    }
    #[inline]
    fn run(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        y
    }
}

/// Smoothed noise for slow random modulation, roughly unit RMS.
#[derive(Default)]
struct Slow {
    a: f32,
    b: f32,
}
impl Slow {
    fn run(&mut self, n: f32, k: f32) -> f32 {
        self.a += (n - self.a) * k;
        self.b += (self.a - self.b) * k;
        self.b * (1.7 / k.sqrt()).min(60.0)
    }
}

/// Which mix a one-shot sound goes into.
#[derive(Clone, Copy, PartialEq)]
enum Bus {
    /// airframe-borne: heard loud inside, faintly outside
    Struct,
    /// the aircraft's outside noises: full outside, dulled inside
    Mid,
    /// the cockpit's own tones (the crew alerting chimes): as the warnings
    Alarm,
}

/// A one-shot sound: a gliding tone, gliding filtered noise, and pulses
/// (periodic or random) rung through two resonators. Covers thumps,
/// clunks, tyre chirps, creaks, groans, snapping metal and splintering wood.
#[derive(Clone, Copy)]
struct Voice {
    t: f32,
    dur: f32,
    pan: f32,
    bus: Bus,
    tf: [f32; 2],
    tamp: f32,
    tdec: f32,
    tcur: f32,
    ph: f32,
    nf: [f32; 2],
    nq: f32,
    namp: f32,
    ndec: f32,
    nbq: Bq,
    pr: [f32; 2],
    prand: bool,
    pamp: f32,
    pcur: f32,
    pph: f32,
    res: [Bq; 2],
    rg: [f32; 2],
    strike: f32,
}

impl Voice {
    fn new(dur: f32, pan: f32, bus: Bus) -> Self {
        Self { t: 0.0, dur, pan, bus, tf: [50.0; 2], tamp: 0.0, tdec: 0.1, tcur: 50.0, ph: 0.0, nf: [1000.0; 2], nq: 1.0, namp: 0.0, ndec: 0.1, nbq: Bq::default(), pr: [0.0; 2], prand: false, pamp: 0.0, pcur: 0.0, pph: 0.0, res: [Bq::default(); 2], rg: [0.0; 2], strike: 0.0 }
    }
    fn tone(mut self, f0: f32, f1: f32, amp: f32, dec: f32) -> Self {
        (self.tf, self.tamp, self.tdec, self.tcur) = ([f0, f1], amp, dec, f0);
        self
    }
    fn noise(mut self, f0: f32, f1: f32, q: f32, amp: f32, dec: f32) -> Self {
        (self.nf, self.nq, self.namp, self.ndec) = ([f0, f1], q, amp, dec);
        self.nbq.bp(f0, q);
        self
    }
    fn pulses(mut self, r0: f32, r1: f32, random: bool, amp: f32) -> Self {
        (self.pr, self.prand, self.pamp, self.pcur) = ([r0, r1], random, amp, r0);
        self
    }
    fn res(mut self, f: [f32; 2], q: [f32; 2], g: [f32; 2]) -> Self {
        self.res[0].ring(f[0], q[0]);
        self.res[1].ring(f[1], q[1]);
        self.rg = g;
        self
    }
    fn strike(mut self, s: f32) -> Self {
        self.strike = s;
        self
    }
    fn delay(mut self, d: f32) -> Self {
        self.t = -d;
        self
    }
    fn done(&self) -> bool {
        self.t > self.dur
    }
    fn control(&mut self) {
        if self.t < 0.0 {
            return;
        }
        let u = (self.t / self.dur).min(1.0);
        let glide = |f: [f32; 2]| f[0] * (f[1] / f[0]).powf(u);
        self.tcur = glide(self.tf);
        if self.namp > 0.0 {
            self.nbq.bp(glide(self.nf), self.nq);
        }
        self.pcur = self.pr[0] + (self.pr[1] - self.pr[0]) * u;
    }
    fn sample(&mut self, rng: &mut Rng) -> f32 {
        let t = self.t;
        self.t += DT;
        if t < 0.0 {
            return 0.0;
        }
        let att = (t / 0.0015).min(1.0);
        let mut y = 0.0;
        if self.tamp > 0.0 {
            self.ph = (self.ph + self.tcur * DT).fract();
            y += (TAU * self.ph).sin() * self.tamp * att * (-t / self.tdec).exp();
        }
        if self.namp > 0.0 {
            y += self.nbq.run(rng.f()) * self.namp * att * (-t / self.ndec).exp();
        }
        if self.rg[0] > 0.0 {
            let mut x = if t < DT { self.strike } else { 0.0 };
            if self.pamp > 0.0 && t < self.dur {
                let fire = if self.prand {
                    rng.u() < self.pcur * DT
                } else {
                    self.pph += self.pcur * DT;
                    let f = self.pph >= 1.0;
                    self.pph = self.pph.fract();
                    f
                };
                if fire {
                    x += self.pamp * (PI * t / self.dur).sin() * rng.range(0.5, 1.0);
                }
            }
            y += self.res[0].run(x) * self.rg[0] + self.res[1].run(x) * self.rg[1];
        }
        y
    }
}

/// Firing strength of each cylinder (no two are quite alike: the lope at idle).
const CYL: [f32; 4] = [1.0, 0.84, 1.1, 0.93];

struct Engine {
    /// 0..1 through the four-stroke cycle (two turns of the crank)
    cyc: f32,
    pulse: f32,
    res: [Bq; 4],
    body: Bq,
    hp: Bq,
    tick: f32,
    mech: Bq,
    knock: Bq,
    acc_ph: f32,
    prop_ph: f32,
    prop_gain: [f32; 7],
    prop_bright: f32,
    prop_nz: Bq,
    wob_ph: f32,
    pulse_k: f32,
    tick_k: f32,
}

impl Engine {
    fn new() -> Self {
        Self {
            cyc: 0.0,
            pulse: 0.0,
            // The exhaust stack's resonances, and the bark of the open pipe.
            res: [Bq::new(Bq::bp, 95.0, 1.4), Bq::new(Bq::bp, 230.0, 2.2), Bq::new(Bq::bp, 520.0, 3.0), Bq::new(Bq::bp, 1350.0, 2.0)],
            body: Bq::new(Bq::lp, 2400.0, 0.7),
            hp: Bq::new(Bq::hp, 28.0, 0.7),
            tick: 0.0,
            mech: Bq::new(Bq::bp, 3200.0, 1.3),
            knock: Bq::new(Bq::ring, 1750.0, 9.0),
            acc_ph: 0.0,
            prop_ph: 0.0,
            prop_gain: [0.0; 7],
            prop_bright: 0.0,
            prop_nz: Bq::new(Bq::bp, 1100.0, 0.7),
            wob_ph: 0.0,
            pulse_k: decay(0.0018),
            tick_k: decay(0.004),
        }
    }
    fn control(&mut self, p: &Params) {
        // Tip speed: 0.95 m radius. Near Mach 0.8 the blades rasp.
        let mach = p.rpm * TAU / 60.0 * 0.95 / 340.0;
        self.prop_bright = smooth(0.42, 0.8, mach);
        let ex = 2.1 - 1.3 * self.prop_bright;
        for (h, g) in self.prop_gain.iter_mut().enumerate() {
            *g = ((h + 1) as f32).powf(-ex);
        }
    }
    /// Exhaust, propeller, mechanical.
    fn sample(&mut self, p: &Params, rng: &mut Rng) -> (f32, f32, f32) {
        let crank = p.rpm / 60.0;
        let before = (self.cyc * 4.0) as u32;
        self.cyc += crank * 0.5 * DT;
        if self.cyc >= 1.0 {
            self.cyc -= 1.0;
        }
        let after = (self.cyc * 4.0) as u32;
        let firing = p.health > 0.0;
        let mut kin = 0.0;
        if after != before && crank > 1.0 {
            let k = after as usize & 3;
            // A windmilling engine still pushes air through: faint compression chuffs.
            let load = if firing { 0.3 + 0.7 * p.power } else { 0.1 };
            let miss = if firing { 0.003 + 0.35 * (1.0 - p.health) } else { 0.0 };
            // Fewer, fuller pulses at low revs: the idle's distinct thud.
            let mut a = load * CYL[k] * (1.0 + 0.1 * rng.f()) * (1.0 + 1.5 * (1.0 - crank / 40.0).max(0.0));
            if rng.u() < miss {
                a *= 0.12;
            }
            // Throttle chopped at high revs: unburnt mixture pops in the exhaust.
            let decel = (p.power - p.throttle).max(0.0);
            if firing && decel > 0.12 && crank > 25.0 && rng.u() < decel * 0.3 {
                a *= rng.range(2.5, 4.5);
            }
            self.pulse += a;
            self.tick = 1.0;
            if firing && rng.u() < (1.0 - p.health) * 0.6 {
                kin = rng.range(0.5, 1.0);
            }
        }
        let x = self.pulse * rng.range(0.6, 1.4);
        self.pulse *= self.pulse_k;
        let ex = self.res[0].run(x) * 1.0 + self.res[1].run(x) * 0.75 + self.res[2].run(x) * 0.5 + self.res[3].run(x) * 0.3 * (0.4 + p.power) + self.body.run(x) * 0.35;
        let ex = self.hp.run(ex) * 0.55;

        // Valve train clatter and the accessory drive's whine.
        self.tick *= self.tick_k;
        let rev = (crank / 45.0).min(1.3);
        let mut mech = self.mech.run(rng.f()) * (0.2 + self.tick) * rev * 0.1;
        self.acc_ph = (self.acc_ph + crank * 16.0 * DT).fract();
        mech += (TAU * self.acc_ph).sin() * 0.01 * rev;
        mech += self.knock.run(kin) * 0.2;

        // Propeller: two blades, so its tone sits at twice the crank speed.
        self.prop_ph = (self.prop_ph + crank * 2.0 * DT).fract();
        let mut tone = 0.0;
        for (h, g) in self.prop_gain.iter().enumerate() {
            let h = (h + 1) as f32;
            tone += g * (TAU * h * self.prop_ph + h * 1.3).sin();
        }
        let blade = 0.5 + 0.5 * (TAU * self.prop_ph).cos();
        let whop = self.prop_nz.run(rng.f()) * blade * blade;
        let load = if firing { 0.3 + 0.7 * p.power } else { 0.15 };
        let level = (crank / 40.0).powi(2).min(1.6) * load;
        // An out-of-balance propeller beats once a turn.
        self.wob_ph = (self.wob_ph + crank * DT).fract();
        let wob = 1.0 + (1.0 - p.prop).clamp(0.0, 1.0) * 1.4 * (TAU * self.wob_ph).sin();
        let prop = (tone * 0.1 + whop * (0.28 + 0.6 * self.prop_bright)) * level * wob;
        (ex, prop, mech)
    }
}

/// How far each of the four propellers runs from the governed speed: the
/// synchrophaser holds them close but not together, so their drones beat
/// (a few tenths of a hertz apart at 68 Hz) [est].
const TP_DETUNE: [f32; 4] = [-0.0042, 0.0013, -0.0011, 0.0038];
/// The T56: turbine revolutions per propeller revolution (13,820 rpm through
/// a 13.54:1 reduction gearbox to the propeller's 1,020 rpm), and the
/// compressor's and the gearbox's tones as multiples of the turbine's speed
/// [est: picked to sit near 4.6 kHz and 2.1 kHz at 100%, no published
/// figures found].
const T56_RATIO: f32 = 13.54;
const T56_WHINE: [f32; 2] = [20.0, 9.3];

/// Four turboprops (the C-130's T56s, `Params::turboprop`): the propellers'
/// heavy drone at their blade-passing frequency (four blades: 68 Hz at the
/// governed 1,020 rpm) and its harmonics, more of them as the blades take up
/// power, the four engines beating against each other; the broadband
/// "whop" of the blades through the air; the turbines' whine (strong on the
/// ground at idle, where little else is), the gearboxes' tone and the
/// exhaust's rush.
struct Turboprop {
    /// each propeller's blade-passing phase
    ph: [f32; 4],
    drift: [Slow; 4],
    /// the drone's harmonics
    gain: [f32; 8],
    bright: f32,
    whine_ph: [f32; 2],
    whop: Bq,
    roar: Bq,
    hiss: Bq,
}

impl Turboprop {
    fn new() -> Self {
        Self { ph: [0.0, 0.31, 0.57, 0.83], drift: Default::default(), gain: [0.0; 8], bright: 0.0, whine_ph: [0.0; 2], whop: Bq::new(Bq::bp, 420.0, 0.8), roar: Bq::new(Bq::lp, 300.0, 0.7), hiss: Bq::new(Bq::bp, 3000.0, 1.0) }
    }
    fn control(&mut self, p: &Params) {
        // The blade tips (6 ft 9 in out) near Mach 0.65 at 1,020 rpm; loaded, the pulses sharpen.
        let mach = p.rpm * TAU / 60.0 * 2.057 / 340.0;
        self.bright = (0.2 + 0.6 * smooth(0.05, 1.0, p.power) + 0.25 * smooth(0.5, 0.7, mach)).min(1.0);
        let ex = 1.9 - 1.1 * self.bright;
        for (h, g) in self.gain.iter_mut().enumerate() {
            *g = ((h + 1) as f32).powf(-ex);
        }
        self.hiss.bp(2400.0 + 1600.0 * p.n1, 1.0);
    }
    /// The turbines and exhaust, the propellers, the gearboxes.
    fn sample(&mut self, p: &Params, rng: &mut Rng) -> (f32, f32, f32) {
        let rev = p.rpm.max(0.0) / 60.0;
        let bpf = rev * 4.0;
        let run = if p.health > 0.0 { 1.0 } else { 0.25 };
        let load = if p.health > 0.0 { 0.3 + 0.7 * p.power.clamp(0.0, 1.2) } else { 0.12 };
        let mut tone = 0.0;
        for k in 0..4 {
            let drift = self.drift[k].run(rng.f(), 0.002) * 0.0004;
            self.ph[k] = (self.ph[k] + bpf * (1.0 + TP_DETUNE[k] + drift) * DT).fract();
            // The harmonics by recurrence: sin((h + 1) t) = 2 cos t sin(h t) - sin((h - 1) t).
            let (s1, c1) = (TAU * self.ph[k] + 1.3 * k as f32).sin_cos();
            let (mut s0, mut s) = (0.0f32, s1);
            for g in &self.gain {
                tone += g * s;
                let n = 2.0 * c1 * s - s0;
                (s0, s) = (s, n);
            }
        }
        let blade = 0.5 + 0.5 * (TAU * self.ph[0]).cos();
        let whop = self.whop.run(rng.f()) * blade * blade;
        // (Spinning up from a standstill, then at the governed speed whatever the power.)
        let level = (rev / 17.0).powi(2).min(1.3);
        let prop = (tone * 0.075 + whop * (0.25 + 0.6 * self.bright)) * level * load;
        let shaft = rev * T56_RATIO;
        let mut whine = 0.0;
        for (k, m) in T56_WHINE.iter().enumerate() {
            self.whine_ph[k] = (self.whine_ph[k] + shaft * m * DT).fract();
            whine += (TAU * self.whine_ph[k]).sin() * if k == 0 { 0.014 } else { 0.007 };
        }
        let nz = rng.f();
        let thrust = p.power.clamp(0.0, 1.2);
        let roar = self.roar.run(nz) * (0.06 + 0.5 * thrust.powf(1.3));
        let hiss = self.hiss.run(nz) * (0.03 + 0.08 * p.n1);
        let spool = smooth(0.5, 6.0, rev);
        ((whine * level + roar + hiss) * run * spool, prop * run, whine * 0.4 * level * run)
    }
}

/// A turbofan (all four together): the fan's tone at its blade-passing
/// frequency (38 blades), the buzz-saw of shock waves off the blade tips near
/// full power (a rasping chord on the shaft's harmonics), the exhaust's roar,
/// and the core's high whine.
struct Jet {
    shaft_ph: f32,
    core_ph: f32,
    roar: [Bq; 2],
    hiss: Bq,
    saw: [f32; 20],
    saw_gain: f32,
}

impl Jet {
    fn new() -> Self {
        // Each harmonic of the buzz-saw starts at its own phase (no two blades are alike).
        let mut saw = [0.0; 20];
        for (h, s) in saw.iter_mut().enumerate() {
            *s = (h as f32 * 2.399).fract() * TAU;
        }
        Self { shaft_ph: 0.0, core_ph: 0.0, roar: [Bq::new(Bq::lp, 240.0, 0.7), Bq::new(Bq::bp, 650.0, 0.7)], hiss: Bq::new(Bq::bp, 3000.0, 0.9), saw, saw_gain: 0.0 }
    }
    fn control(&mut self, p: &Params) {
        self.saw_gain = smooth(0.80, 0.97, p.n1);
        self.hiss.bp(1200.0 + 3400.0 * p.n1, 0.9);
    }
    fn sample(&mut self, p: &Params, rng: &mut Rng) -> f32 {
        let n1 = p.n1.max(0.0);
        // 3600 rpm at 100% N1.
        let shaft = n1 * 60.0;
        self.shaft_ph = (self.shaft_ph + shaft * DT).fract();
        let fan = TAU * (self.shaft_ph * 38.0).fract();
        let tone = fan.sin() * 0.6 + (2.0 * fan + 0.7).sin() * 0.25;
        self.core_ph = (self.core_ph + (4200.0 + 3600.0 * n1) * DT).fract();
        let whine = (TAU * self.core_ph).sin();
        let mut saw = 0.0;
        if self.saw_gain > 0.0 {
            for (h, ph) in self.saw.iter().enumerate() {
                let k = (h + 4) as f32;
                saw += (TAU * (self.shaft_ph * k).fract() + ph).sin() / k.sqrt();
            }
        }
        let nz = rng.f();
        let thrust = p.power.max(0.0);
        let roar = self.roar[0].run(nz) * 1.3 + self.roar[1].run(nz) * 0.8;
        let hiss = self.hiss.run(nz);
        let run = if p.health > 0.0 { 1.0 } else { 0.25 };
        (tone * (0.03 + 0.10 * n1) + whine * 0.012 * n1 + saw * 0.018 * self.saw_gain + hiss * (0.05 + 0.25 * n1) + roar * (0.10 + 1.6 * thrust.powf(1.3))) * run * smooth(0.02, 0.2, n1)
    }
}

/// A recorded sound (assets/audio): stereo, at its own sample rate.
struct Clip {
    l: Vec<f32>,
    r: Vec<f32>,
    /// samples of the clip per sample of output
    step: f64,
}

impl Clip {
    /// A 16-bit PCM WAV file. A loop has its end cross-faded into its start,
    /// so it comes round without a seam, and is held to one loudness, an RMS
    /// of 1; a one-off is faded in and out and levelled to a peak of 1.
    fn wav(b: &[u8], looped: bool) -> Clip {
        let u16_at = |i: usize| u16::from_le_bytes([b[i], b[i + 1]]) as usize;
        let u32_at = |i: usize| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]) as usize;
        assert!(b.len() > 12 && &b[..4] == b"RIFF" && &b[8..12] == b"WAVE", "not a WAV file");
        let (mut ch, mut rate, mut data) = (2, RATE as usize, &b[..0]);
        let mut at = 12;
        while at + 8 <= b.len() {
            let n = u32_at(at + 4).min(b.len() - at - 8);
            match &b[at..at + 4] {
                b"fmt " => {
                    assert!(u16_at(at + 8) == 1 && u16_at(at + 22) == 16, "WAV must be 16-bit PCM");
                    (ch, rate) = (u16_at(at + 10).max(1), u32_at(at + 12));
                }
                b"data" => data = &b[at + 8..at + 8 + n],
                _ => {}
            }
            at += 8 + n + (n & 1);
        }
        let s = |i: usize| i16::from_le_bytes([data[i * 2], data[i * 2 + 1]]) as f32 / 32768.0;
        let frames = data.len() / 2 / ch;
        let mut l: Vec<f32> = (0..frames).map(|i| s(i * ch)).collect();
        let mut r: Vec<f32> = if ch > 1 { (0..frames).map(|i| s(i * ch + 1)).collect() } else { l.clone() };
        if looped {
            // A tenth of a second of the end under the start, at equal power (the two are unrelated noise).
            let n = (rate / 10).min(frames / 4);
            for v in [&mut l, &mut r] {
                let len = v.len() - n;
                for i in 0..n {
                    let t = i as f32 / n as f32 * FRAC_PI_2;
                    v[i] = v[i] * t.sin() + v[len + i] * t.cos();
                }
                v.truncate(len);
            }
            // Held to one loudness all the way round: a recording that swells and
            // fades (as generated ones do) is turned up and down against its own
            // envelope, half a second wide, by up to 12 dB.
            let len = l.len();
            let mut sum = vec![0.0f64; len + 1];
            for i in 0..len {
                sum[i + 1] = sum[i] + (l[i] * l[i] + r[i] * r[i]) as f64 * 0.5;
            }
            let mean = (sum[len] / len.max(1) as f64).max(1e-12);
            let half = (rate / 4).clamp(1, len.max(2) / 2);
            for i in 0..len {
                let (a, b) = ((i + len - half) % len, (i + half) % len);
                let around = if a < b { sum[b] - sum[a] } else { sum[len] - sum[a] + sum[b] } / (2 * half) as f64;
                let g = ((mean / around.max(1e-12)).sqrt() as f32).clamp(0.25, 4.0);
                l[i] *= g;
                r[i] *= g;
            }
            let rms = (l.iter().chain(&r).map(|x| x * x).sum::<f32>() / (2 * l.len()).max(1) as f32).sqrt().max(1e-6);
            l.iter_mut().chain(r.iter_mut()).for_each(|x| *x /= rms);
        } else {
            let (rise, fall) = ((rate / 400).max(1) as f32, (rate * 2 / 5).max(1) as f32);
            let peak = l.iter().chain(&r).fold(1e-6f32, |m, x| m.max(x.abs()));
            let len = l.len();
            for v in [&mut l, &mut r] {
                for (i, x) in v.iter_mut().enumerate() {
                    *x *= (i as f32 / rise).min((len - i) as f32 / fall).min(1.0) / peak;
                }
            }
        }
        Clip { l, r, step: rate as f64 / RATE as f64 }
    }
    fn len(&self) -> f64 {
        self.l.len() as f64
    }
    /// The clip at `pos` (in its samples), coming round again past its end.
    fn at(&self, pos: f64) -> (f32, f32) {
        let n = self.l.len();
        if n == 0 {
            return (0.0, 0.0);
        }
        let i = pos as usize % n;
        let j = if i + 1 == n { 0 } else { i + 1 };
        let f = pos.fract() as f32;
        (self.l[i] + (self.l[j] - self.l[i]) * f, self.r[i] + (self.r[j] - self.r[i]) * f)
    }
}

/// The fighter's recordings (generated with ElevenLabs, see assets/audio).
struct Clips {
    idle: Clip,
    mil: Clip,
    /// the afterburner: its tearing crackle, and the rumble under it
    burn: Clip,
    rumble: Clip,
    light: Clip,
    cabin: Clip,
}

fn clips() -> &'static Clips {
    static CLIPS: OnceLock<Clips> = OnceLock::new();
    CLIPS.get_or_init(|| Clips {
        idle: Clip::wav(include_bytes!("../assets/audio/fa18_idle_loop.wav"), true),
        mil: Clip::wav(include_bytes!("../assets/audio/fa18_mil_loop.wav"), true),
        burn: Clip::wav(include_bytes!("../assets/audio/fa18_afterburner_loop.wav"), true),
        rumble: Clip::wav(include_bytes!("../assets/audio/fa18_afterburner_rumble_loop.wav"), true),
        light: Clip::wav(include_bytes!("../assets/audio/fa18_afterburner_ignite.wav"), false),
        cabin: Clip::wav(include_bytes!("../assets/audio/fa18_cockpit_loop.wav"), true),
    })
}

/// One kind of engine's recordings (generated with ElevenLabs, see
/// assets/audio): loops heard outside at a few settings, low to high, and
/// one heard in the cockpit.
struct Bed {
    out: Vec<Clip>,
    cabin: Clip,
}

/// The recordings under the synthesised sound of everything but the fighters
/// (theirs are `Clips`), the helicopter and the rockets.
struct Recordings {
    piston: Bed,
    fan: Bed,
    tprop: Bed,
    /// in the cockpit: rain drumming on the windshield, the flap motor running
    rain: Clip,
    flaps: Clip,
    /// one-offs: the tyres touching down, the gear locking, an explosion
    touch: Clip,
    clunk: Clip,
    boom: Clip,
    /// a jet's thrust reversers roaring, outside; the spoilers' rumble
    reverser: Clip,
    spoilers: Clip,
    /// the cockpit's controls (in `Switch` order), and the canopy opening and shutting
    switches: [Clip; 4],
    canopy: [Clip; 2],
}

static REC: OnceLock<Recordings> = OnceLock::new();

/// The recordings, decoded on first use (`Synth::new` starts that off the
/// audio thread; until they are ready the synthesis plays alone).
fn recordings() -> &'static Recordings {
    REC.get_or_init(|| {
        let looped = |b: &[u8]| Clip::wav(b, true);
        Recordings {
            piston: Bed {
                out: vec![
                    looped(include_bytes!("../assets/audio/piston_idle_loop.wav")),
                    looped(include_bytes!("../assets/audio/piston_cruise_loop.wav")),
                    looped(include_bytes!("../assets/audio/piston_full_loop.wav")),
                ],
                cabin: looped(include_bytes!("../assets/audio/piston_cabin_loop.wav")),
            },
            fan: Bed {
                out: vec![looped(include_bytes!("../assets/audio/turbofan_idle_loop.wav")), looped(include_bytes!("../assets/audio/turbofan_takeoff_loop.wav"))],
                cabin: looped(include_bytes!("../assets/audio/turbofan_flightdeck_loop.wav")),
            },
            tprop: Bed {
                out: vec![looped(include_bytes!("../assets/audio/turboprop_idle_loop.wav")), looped(include_bytes!("../assets/audio/turboprop_full_loop.wav"))],
                cabin: looped(include_bytes!("../assets/audio/turboprop_cockpit_loop.wav")),
            },
            rain: looped(include_bytes!("../assets/audio/rain_windshield_loop.wav")),
            flaps: looped(include_bytes!("../assets/audio/flap_motor_loop.wav")),
            touch: Clip::wav(include_bytes!("../assets/audio/touchdown.wav"), false),
            clunk: Clip::wav(include_bytes!("../assets/audio/gear_clunk.wav"), false),
            boom: Clip::wav(include_bytes!("../assets/audio/explosion.wav"), false),
            reverser: looped(include_bytes!("../assets/audio/reverser_loop.wav")),
            spoilers: looped(include_bytes!("../assets/audio/spoilers_loop.wav")),
            switches: [
                Clip::wav(include_bytes!("../assets/audio/switch_toggle.wav"), false),
                Clip::wav(include_bytes!("../assets/audio/switch_knob.wav"), false),
                Clip::wav(include_bytes!("../assets/audio/switch_button.wav"), false),
                Clip::wav(include_bytes!("../assets/audio/switch_lever.wav"), false),
            ],
            canopy: [Clip::wav(include_bytes!("../assets/audio/canopy_open.wav"), false), Clip::wav(include_bytes!("../assets/audio/canopy_close.wav"), false)],
        }
    })
}

/// Which recordings an aircraft's engines are heard through.
#[derive(Clone, Copy, PartialEq, Debug)]
enum BedKind {
    None,
    Piston,
    Fan,
    Turboprop,
}

/// Where a one-off recording is heard: like the synthesised voices on the
/// same bus (`Mid` through the air, `Struct` through the airframe), or as
/// part of the world (an explosion, heard the same inside and out).
#[derive(Clone, Copy, PartialEq)]
enum ShotBus {
    Mid,
    Struct,
    World,
}

struct Shot {
    clip: &'static Clip,
    pos: f64,
    rate: f64,
    gain: [f32; 2],
    bus: ShotBus,
}

/// The recorded engines, rain, flap motor and one-offs, laid under the
/// synthesis: the recordings carry the body of the sound (a real engine's
/// roar, a real cockpit), the synthesis what has to follow the aircraft
/// exactly (the propeller's and the fan's tones, the misfires and pops of a
/// damaged or throttled engine), turned down under them. Each engine loop
/// follows the revs in pitch, and they cross-fade from idle to full power.
struct Beds {
    r: Option<&'static Recordings>,
    kind: BedKind,
    /// where each loop has got to: up to three outside, the cockpit's, the rain's, the flap motor's
    pos: [f64; 6],
    gain: [f32; 6],
    pitch: [f64; 4],
    /// how much of the synthesised engine stays under the recordings
    synth: f32,
    /// how much of the synthesised rain in the cockpit stays under the recording
    rain_synth: f32,
    /// the reversers' and the spoilers' loops: where each has got to, and their levels outside and in the cockpit
    drag_pos: [f64; 2],
    drag: [[f32; 2]; 2],
    shots: Vec<Shot>,
    /// (for tuning the levels in the tests: 1 the synthesis alone, 2 the recordings alone)
    #[cfg(test)]
    solo: u8,
}

/// The loops' levels against the synthesis (each loop is levelled to an RMS
/// of 1; set by ear and by measuring them against the synthesised engines
/// they sit under, see the tests).
const BED_PISTON: [f32; 4] = [0.06, 0.15, 0.18, 0.17];
const BED_FAN: [f32; 3] = [0.12, 0.85, 0.035];
const BED_TPROP: [f32; 3] = [0.08, 0.24, 0.05];
const BED_RAIN: f32 = 0.12;
const BED_FLAPS: f32 = 0.03;
/// How much of the synthesised engine is kept under the recordings, with the
/// engine healthy (more of it as it fails: the misfires are synthesised); the
/// C-130's more, its propellers' drone being what it sounds of.
const BED_KEEP: f32 = 0.45;
const BED_KEEP_TPROP: f32 = 0.75;
/// The one-offs' levels (each levelled to a peak of 1).
const SHOT_TOUCH: f32 = 0.8;
const SHOT_CLUNK: f32 = 0.4;
const SHOT_BOOM: f32 = 0.8;
/// The reversers' loop outside and in the cockpit, at reverse thrust; the
/// spoilers' rumble outside and in, fully up at speed.
const BED_REVERSER: [f32; 2] = [0.65, 0.05];
const BED_SPOILERS: [f32; 2] = [0.06, 0.07];
/// The cockpit's controls (in `Switch` order) and the canopy, each levelled to a peak of 1.
const SHOT_SWITCH: [f32; 4] = [0.22, 0.4, 0.14, 0.3];
const SHOT_CANOPY: f32 = 0.35;

impl Beds {
    fn new() -> Self {
        // (The loops start apart, so two of them never beat against each other from the same place.)
        Self {
            r: None,
            kind: BedKind::None,
            pos: [0.0, 41_000.0, 113_000.0, 7_000.0, 59_000.0, 0.0],
            gain: [0.0; 6],
            pitch: [1.0; 4],
            synth: 1.0,
            rain_synth: 1.0,
            drag_pos: [23_000.0, 71_000.0],
            drag: [[0.0; 2]; 2],
            shots: Vec::new(),
            #[cfg(test)]
            solo: 0,
        }
    }
    fn control(&mut self, p: &Params) {
        self.kind = if p.heli.on || p.fighter > 0.5 || p.rocket > 0.0 {
            BedKind::None
        } else if p.turboprop > 0.5 {
            BedKind::Turboprop
        } else if p.jet > 0.5 {
            BedKind::Fan
        } else {
            BedKind::Piston
        };
        #[cfg(test)]
        if self.solo == 1 {
            self.kind = BedKind::None;
        }
        if self.r.is_none() {
            self.r = REC.get();
        }
        if self.r.is_none() {
            self.kind = BedKind::None;
        }
        // A running engine's recordings, less of them as it fails; none at all
        // when it has stopped (a windmilling engine is synthesised).
        let health = p.health.clamp(0.0, 1.0);
        let run = if p.health > 0.0 { (0.3 + 0.7 * health) * p.live } else { 0.0 };
        let mut g = [0.0f32; 4];
        let mut pitch = [1.0f64; 4];
        let on = match self.kind {
            BedKind::Piston => {
                let (rpm, pw) = (p.rpm.max(0.0), p.power.clamp(0.0, 1.0));
                let idle = 1.0 - smooth(900.0, 2000.0, rpm);
                let full = smooth(0.65, 0.95, pw) * smooth(1800.0, 2300.0, rpm) * (1.0 - idle);
                let cruise = (1.0 - idle - full).max(0.0);
                let loud = smooth(150.0, 500.0, rpm) * run * (0.75 + 0.35 * pw);
                for (k, w) in [idle, cruise, full].into_iter().enumerate() {
                    g[k] = w.sqrt() * BED_PISTON[k] * loud;
                }
                // (In the cockpit the firewall lets the power through more than the revs.)
                g[3] = BED_PISTON[3] * loud * (0.5 + 0.5 * smooth(700.0, 2400.0, rpm)) * (0.6 + 0.8 * pw * pw);
                let f = rpm as f64;
                pitch = [(f / 850.0).clamp(0.5, 1.6), (f / 2400.0).clamp(0.5, 1.4), (f / 2600.0).clamp(0.5, 1.3), (f / 2400.0).clamp(0.45, 1.4)];
                smooth(150.0, 500.0, rpm) * run
            }
            BedKind::Fan => {
                let n1 = p.n1.max(0.0);
                let x = smooth(0.3, 0.85, n1);
                let spool = smooth(0.03, 0.2, n1) * run;
                // (Four engines: 3 dB more outside.)
                let four = if p.four > 0.5 { 1.41 } else { 1.0 };
                g[0] = (1.0 - x).sqrt() * BED_FAN[0] * spool * four;
                g[1] = x.sqrt() * BED_FAN[1] * spool * four * (0.6 + 0.4 * p.power.clamp(0.0, 1.0));
                g[3] = BED_FAN[2] * (0.6 + 0.4 * x) * spool;
                let idle = (1.0 + 0.9 * (n1 as f64 - 0.25)).clamp(0.4, 1.5);
                pitch = [idle, 0.86 + 0.14 * x as f64, 1.0, 0.9 + 0.15 * x as f64];
                spool
            }
            BedKind::Turboprop => {
                let rpm = p.rpm.max(0.0);
                let x = smooth(0.1, 0.8, p.power.clamp(0.0, 1.2));
                let spin = smooth(60.0, 700.0, rpm) * run;
                g[0] = (1.0 - x).sqrt() * BED_TPROP[0] * spin;
                g[1] = x.sqrt() * BED_TPROP[1] * spin;
                g[3] = BED_TPROP[2] * (0.35 + 0.65 * x) * spin;
                // (The idle loop is at low-speed ground idle, 72%; the rest at the governed 1,020 rpm.)
                let f = rpm as f64;
                pitch = [(f / 734.0).clamp(0.5, 1.45), (f / 1020.0).clamp(0.5, 1.25), 1.0, (f / 1020.0).clamp(0.6, 1.25)];
                spin
            }
            BedKind::None => 0.0,
        };
        // (Inside, only the cockpit's loop; outside, only the engines'.)
        let cab = p.cabin;
        for k in 0..3 {
            g[k] *= 1.0 - cab;
        }
        g[3] *= cab;
        self.gain[..4].copy_from_slice(&g);
        self.pitch = pitch;
        // The synthesised engine under them: all of it without recordings, and as the engine fails.
        let keep = if self.kind == BedKind::Turboprop { BED_KEEP_TPROP } else { BED_KEEP };
        let keep = keep + (1.0 - keep) * (1.0 - health);
        self.synth = 1.0 - (1.0 - keep) * on.clamp(0.0, 1.0);
        // Rain on the glass, and the flap motor, in the cockpit.
        let rain = p.rain.clamp(0.0, 1.0);
        self.gain[4] = if p.live > 0.0 { BED_RAIN * rain.sqrt() * (0.7 + 0.3 * smooth(15.0, 90.0, p.airspeed)) * cab } else { 0.0 };
        self.rain_synth = 1.0 - 0.5 * cab * smooth(0.0, 0.05, rain);
        self.gain[5] = BED_FLAPS * p.flaps_moving * (0.15 + 0.85 * cab) * p.live;
        // The reversers roar as the fans spool up behind them (a jet's only;
        // a fighter has none); the spoilers rumble with the air over them.
        let rev = if p.jet > 0.5 && !p.heli.on { p.reverser.clamp(0.0, 1.0) * smooth(0.15, 0.6, p.n1) * run } else { 0.0 };
        let sp = p.spoilers.clamp(0.0, 1.0) * smooth(12.0, 60.0, p.airspeed) * p.live;
        self.drag = [
            [BED_REVERSER[0] * rev * (1.0 - cab), BED_REVERSER[1] * rev * cab],
            [BED_SPOILERS[0] * sp * (1.0 - cab), BED_SPOILERS[1] * sp * cab],
        ];
        #[cfg(test)]
        if self.solo == 1 {
            self.gain = [0.0; 6];
            self.drag = [[0.0; 2]; 2];
            self.rain_synth = 1.0;
        } else if self.solo == 2 {
            self.synth = 0.0;
            self.rain_synth = 0.0;
        }
    }
    /// Start a one-off: `gain` its level, `pan` -1..1, `rate` its speed (1: as recorded).
    fn shot(&mut self, clip: fn(&'static Recordings) -> &'static Clip, gain: f32, pan: f32, rate: f64, bus: ShotBus) {
        #[cfg(test)]
        if self.solo == 1 {
            return;
        }
        let Some(r) = self.r else { return };
        if self.shots.len() >= 8 {
            self.shots.remove(0);
        }
        let pan = pan.clamp(-1.0, 1.0);
        let gain = [gain * (1.0 - pan).min(1.0), gain * (1.0 + pan).min(1.0)];
        self.shots.push(Shot { clip: clip(r), pos: 0.0, rate, gain, bus });
    }
    /// How much of a synthesised one-off is kept under its recording.
    fn shot_keep(&self) -> f32 {
        if self.r.is_none() {
            return 1.0;
        }
        #[cfg(test)]
        if self.solo == 1 {
            return 1.0;
        } else if self.solo == 2 {
            return 0.0;
        }
        0.5
    }
    /// The engines outside, and in the cockpit (with the rain and the flap
    /// motor); the one-offs on the air, the airframe and the world.
    fn sample(&mut self) -> ([f32; 2], [f32; 2], [[f32; 2]; 3]) {
        let mut shots = [[0.0f32; 2]; 3];
        let Some(r) = self.r else { return ([0.0; 2], [0.0; 2], shots) };
        let mut out = [0.0f32; 2];
        let mut cab = [0.0f32; 2];
        let bed = match self.kind {
            BedKind::Piston => Some(&r.piston),
            BedKind::Fan => Some(&r.fan),
            BedKind::Turboprop => Some(&r.tprop),
            BedKind::None => None,
        };
        if let Some(bed) = bed {
            for (k, clip) in bed.out.iter().enumerate() {
                self.pos[k] = (self.pos[k] + clip.step * self.pitch[k]) % clip.len().max(1.0);
                let g = self.gain[k];
                if g > 1e-5 {
                    let (l, r) = clip.at(self.pos[k]);
                    out[0] += l * g;
                    out[1] += r * g;
                }
            }
            self.pos[3] = (self.pos[3] + bed.cabin.step * self.pitch[3]) % bed.cabin.len().max(1.0);
            if self.gain[3] > 1e-5 {
                let (l, r) = bed.cabin.at(self.pos[3]);
                cab = [l * self.gain[3], r * self.gain[3]];
            }
        }
        for (k, clip) in [(4, &r.rain), (5, &r.flaps)] {
            if self.gain[k] > 1e-5 {
                self.pos[k] = (self.pos[k] + clip.step) % clip.len().max(1.0);
                let (l, r) = clip.at(self.pos[k]);
                cab[0] += l * self.gain[k];
                cab[1] += r * self.gain[k];
            }
        }
        for (k, clip) in [&r.reverser, &r.spoilers].into_iter().enumerate() {
            let [go, gi] = self.drag[k];
            if go > 1e-5 || gi > 1e-5 {
                self.drag_pos[k] = (self.drag_pos[k] + clip.step) % clip.len().max(1.0);
                let (l, r) = clip.at(self.drag_pos[k]);
                out[0] += l * go;
                out[1] += r * go;
                cab[0] += l * gi;
                cab[1] += r * gi;
            }
        }
        let mut i = 0;
        while i < self.shots.len() {
            let s = &mut self.shots[i];
            let (l, r) = s.clip.at(s.pos);
            let o = &mut shots[s.bus as usize];
            o[0] += l * s.gain[0];
            o[1] += r * s.gain[1];
            s.pos += s.clip.step * s.rate;
            if s.pos >= s.clip.len() - 1.0 {
                self.shots.swap_remove(i);
            } else {
                i += 1;
            }
        }
        (out, cab, shots)
    }
}

/// A fighter's pair of afterburning turbofans, from recordings: the whine at
/// idle gives way to the roar of military power as the engines spool up (each
/// loop following the fan speed in pitch), the afterburners light with a
/// thump and tear and crackle over the top, and in the cockpit all of it is a
/// rumble under the hiss of the air conditioning. `Jet` adds the tones that
/// follow the fan exactly.
///
/// A pair of turbojets (`Params::fighter` 2, the Phantom's J79s) is the same
/// recordings played lower with less of the whine and more of the roar, a
/// heavier afterburner, and the J79's howl: a hollow moan at part power
/// (strongest around 80% on an approach, gone at idle and flat out), here two
/// narrow resonances in noise that follow the revs.
struct Fighter {
    c: Option<&'static Clips>,
    /// where each loop has got to: idle, military power, the afterburner's crackle and rumble, cockpit
    pos: [f64; 5],
    /// the afterburners lighting: how far through the thump
    light: Option<f64>,
    lit: bool,
    /// set each control tick: the loops' levels, and the idle and military loops' pitch
    gain: [f32; 5],
    pitch: [f64; 2],
    /// the afterburner loops' pitch, and how hard they light
    low: f64,
    thump: f32,
    howl: [Bq; 2],
    howl_gain: f32,
}

impl Fighter {
    fn new() -> Self {
        // (The loops start apart, so two of them never beat against each other from the same place.)
        Self { c: None, pos: [0.0, 31_000.0, 97_000.0, 203_000.0, 11_000.0], light: None, lit: false, gain: [0.0; 5], pitch: [1.0; 2], low: 1.0, thump: 0.9, howl: [Bq::default(); 2], howl_gain: 0.0 }
    }
    fn control(&mut self, p: &Params, lit: bool) {
        if p.fighter < 0.5 {
            self.gain = [0.0; 5];
            self.howl_gain = 0.0;
            self.lit = false;
            return;
        }
        self.c.get_or_insert_with(clips);
        let n1 = p.n1.max(0.0);
        // 0 at flight idle .. 1 flat out
        let x = ((n1 - 0.6) / 0.4).clamp(0.0, 1.0);
        let run = smooth(0.02, 0.3, n1) * if p.health > 0.0 { 1.0 } else { 0.2 } * p.live;
        // (The loops are levelled to an RMS of 1: these set them against the rest of the mix,
        // the afterburner well into the master limiter, which is how loud it is.)
        self.gain = [0.07 * (1.0 - smooth(0.3, 0.95, x)) * run, (0.05 + 0.95 * x.powf(1.6)) * 0.31 * run, 0.42 * p.burner * run, 0.50 * p.burner * run, (0.3 + 0.7 * x + 0.5 * p.burner) * 0.13 * run];
        self.pitch = [(1.0 + 0.9 * (n1 - 0.62)).clamp(0.4, 1.5) as f64, 0.86 + 0.14 * x as f64];
        if p.fighter > 1.5 {
            for (g, k) in self.gain.iter_mut().zip([0.55, 1.3, 1.25, 1.4, 1.15]) {
                *g *= k;
            }
            self.pitch = [self.pitch[0] * 0.80, self.pitch[1] * 0.84];
            (self.low, self.thump) = (0.88, 1.25);
            // The howl: about 330 Hz at 80%, and a fainter fifth above it.
            let f = 330.0 * (1.0 + 1.1 * (n1 - 0.8));
            self.howl[0].bp(f, 28.0);
            self.howl[1].bp(f * 1.5, 34.0);
            self.howl_gain = smooth(0.64, 0.76, n1) * (1.0 - smooth(0.86, 0.96, n1)) * run;
        } else {
            (self.low, self.thump, self.howl_gain) = (1.0, 0.9, 0.0);
        }
        if lit && !self.lit && run > 0.5 {
            self.light = Some(0.0);
        }
        self.lit = lit;
    }
    /// Left and right as heard outside, and in the cockpit. `nz`: white noise (the howl is made from it).
    fn sample(&mut self, nz: f32) -> ([f32; 2], [f32; 2]) {
        let Some(c) = self.c else { return ([0.0; 2], [0.0; 2]) };
        let mut out = [0.0f32; 2];
        for (k, clip) in [&c.idle, &c.mil, &c.burn, &c.rumble].into_iter().enumerate() {
            self.pos[k] = (self.pos[k] + clip.step * if k < 2 { self.pitch[k] } else { self.low }) % clip.len().max(1.0);
            let g = self.gain[k];
            if g > 1e-4 {
                let (l, r) = clip.at(self.pos[k]);
                out[0] += l * g;
                out[1] += r * g;
            }
        }
        if let Some(t) = self.light {
            // A thump that dies away into the roar it started.
            let (l, r) = c.light.at(t);
            let g = self.thump * (-(t / c.light.step.max(1e-9) / RATE as f64) as f32 / 0.5).exp();
            out[0] += l * g;
            out[1] += r * g;
            self.light = (t + c.light.step < c.light.len() - 1.0).then_some(t + c.light.step);
        }
        self.pos[4] = (self.pos[4] + c.cabin.step) % c.cabin.len().max(1.0);
        let (l, r) = c.cabin.at(self.pos[4]);
        let mut cab = [l * self.gain[4], r * self.gain[4]];
        if self.howl_gain > 1e-4 {
            let h = (self.howl[0].run(nz) + self.howl[1].run(nz) * 0.45) * 5.0 * self.howl_gain;
            out = [out[0] + h, out[1] + h];
            cab = [cab[0] + h * 0.12, cab[1] + h * 0.12];
        }
        (out, cab)
    }
}

/// A cluster of rocket engines, synthesised: no tone in it at all, a huge low
/// roar that crackles (the jets' shock cells tearing at the air), swelling
/// with the engines lit; a thump as they light and a cough as they cut. The
/// air carries it: thinning toward space it fades to nothing outside, while
/// what comes up through the structure stays.
struct Rocket {
    roar: [Bq; 2],
    sub: Bq,
    hull: Bq,
    tear: Slow,
    /// the level it is at, the level a moment ago, and the thump of lighting or cutting
    lvl: f32,
    was: f32,
    thump: f32,
}

impl Rocket {
    fn new() -> Self {
        Self { roar: [Bq::new(Bq::lp, 420.0, 0.6), Bq::new(Bq::lp, 520.0, 0.6)], sub: Bq::new(Bq::lp, 65.0, 0.9), hull: Bq::new(Bq::lp, 95.0, 1.2), tear: Slow::default(), lvl: 0.0, was: 0.0, thump: 0.0 }
    }
    fn control(&mut self, p: &Params) {
        let lvl = p.rocket * p.live;
        // (Called every CTRL samples: a sudden change is an engine lighting or cutting.)
        self.thump = (self.thump * 0.985 + (lvl - self.was).abs() * 6.0).min(2.5);
        self.was = lvl;
        self.lvl += (lvl - self.lvl) * 0.2;
    }
    /// Left and right as heard outside, and what comes through the structure.
    fn sample(&mut self, p: &Params, rng: &mut Rng) -> ([f32; 2], f32) {
        let (a, b) = (rng.range(-1.0, 1.0), rng.range(-1.0, 1.0));
        // The crackle: the roar torn into bursts, sharper the harder it burns.
        let tear = self.tear.run(rng.range(-1.0, 1.0), 0.004).abs().min(2.5);
        let g = (self.lvl.sqrt() * (0.55 + 0.9 * tear * self.lvl) + self.thump * 0.5) * 2.2;
        let sub = self.sub.run(a + b) * 3.0;
        let out = [(self.roar[0].run(a) * 1.6 + sub) * g, (self.roar[1].run(b) * 1.6 + sub) * g];
        let carry = p.air.clamp(0.0, 1.0).sqrt();
        ([out[0] * carry, out[1] * carry], self.hull.run(sub) * (self.lvl.sqrt() + self.thump * 0.5) * 0.9)
    }
}

/// Air rushing past: outside, and as heard through the cabin.
struct Wind {
    ext: [Bq; 4],
    hiss: [Bq; 2],
    roar: Bq,
    cab: [Bq; 2],
    seal: [Bq; 2],
    crack: Bq,
    howl: [Bq; 2],
    gust: Slow,
    gust_v: f32,
}

impl Wind {
    fn new() -> Self {
        Self { ext: [Bq::default(); 4], hiss: [Bq::new(Bq::hp, 4500.0, 0.7); 2], roar: Bq::new(Bq::bp, 180.0, 0.8), cab: [Bq::default(); 2], seal: [Bq::default(); 2], crack: Bq::new(Bq::hp, 2500.0, 0.7), howl: [Bq::default(); 2], gust: Slow::default(), gust_v: 0.0 }
    }
    fn control(&mut self, p: &Params) {
        let v = p.airspeed;
        let fc = 220.0 + 28.0 * v;
        for b in &mut self.ext {
            b.lp(fc, 0.6);
        }
        let cab = (280.0 + 6.0 * v).min(900.0);
        for b in &mut self.cab {
            b.lp(cab, 0.7);
        }
        self.seal[0].bp(1850.0 + 9.0 * v, 9.0);
        self.seal[1].bp(2900.0 + 11.0 * v, 12.0);
        self.howl[0].bp(520.0 + 8.0 * v, 16.0);
        self.howl[1].bp(780.0 + 10.0 * v, 20.0);
    }
    /// Outside (l, r), cabin (l, r).
    fn sample(&mut self, p: &Params, rng: &mut Rng) -> [f32; 4] {
        let v = p.airspeed;
        let (nc, nl, nr) = (rng.f(), rng.f(), rng.f());
        let (l, r) = (nc * 0.6 + nl * 0.4, nc * 0.6 + nr * 0.4);
        // Gusts swell and fade the rush.
        self.gust_v = self.gust.run(rng.f(), 0.0004);
        let gust = 1.0 + self.gust_v * (0.06 + 0.25 * smooth(0.2, 3.0, p.rough));
        let q = (v / 60.0).powi(2).min(2.6) * gust.max(0.2);
        let a = self.ext[0].run(l);
        let mut ext_l = self.ext[1].run(a) * q * 0.48;
        let a = self.ext[2].run(r);
        let mut ext_r = self.ext[3].run(a) * q * 0.48;
        let hiss = (v / 80.0).powi(3).min(3.0) * 0.09;
        ext_l += self.hiss[0].run(nl) * hiss;
        ext_r += self.hiss[1].run(nr) * hiss;
        // Gear legs and flaps hanging in the airflow.
        let roar = self.roar.run(nc) * (p.gear * 0.8 + p.flaps * 0.6) * (v / 50.0).powi(2).min(2.5) * 0.5;
        ext_l += roar;
        ext_r += roar;
        // Inside: a muffled roar, a whistle at the door seals, and in through a cracked windshield.
        let a = self.cab[0].run(nc);
        let cab = self.cab[1].run(a) * q * 0.4;
        let s = smooth(25.0, 95.0, v).powi(2) * gust.max(0.0);
        let seal = (self.seal[0].run(nl) * 0.7 + self.seal[1].run(nr) * 0.45) * s * (1.0 + 4.0 * p.cracked);
        let crack = self.crack.run(nr) * q * 0.12 * p.cracked;
        // Past the never-exceed speed the airframe howls.
        let vne = p.vne_or();
        let over = smooth(0.85 * vne, vne + 15.0, v).powi(2);
        let howl = (self.howl[0].run(nl) + self.howl[1].run(nr) * 0.7) * over * 2.0;
        [ext_l + howl * 0.5, ext_r + howl * 0.5, cab + seal + crack + howl, cab + seal * 0.8 + crack + howl * 0.9]
    }
}

/// Airframe and ground noises that run continuously (not one-shots).
struct Body {
    rumble: [Bq; 2],
    buffet: Bq,
    buffet_mid: Bq,
    buffet_mod: Slow,
    flutter_ph: f32,
    flutter_bp: Bq,
    rat: [Bq; 2],
    roll: Bq,
    roll_mod: Slow,
    squeal: Bq,
    scrape: [Bq; 2],
    scrape_mod: Slow,
    rustle: Bq,
    rustle_mod: Slow,
    gear_ph: f32,
    flap_ph: f32,
    motor: Bq,
}

impl Body {
    fn new() -> Self {
        Self {
            rumble: [Bq::new(Bq::lp, 65.0, 0.8); 2],
            buffet: Bq::new(Bq::lp, 45.0, 0.9),
            buffet_mid: Bq::new(Bq::bp, 160.0, 1.2),
            buffet_mod: Slow::default(),
            flutter_ph: 0.0,
            flutter_bp: Bq::new(Bq::bp, 420.0, 1.5),
            rat: [Bq::new(Bq::ring, 2300.0, 7.0), Bq::new(Bq::ring, 1150.0, 6.0)],
            roll: Bq::default(),
            roll_mod: Slow::default(),
            squeal: Bq::new(Bq::bp, 2450.0, 30.0),
            scrape: [Bq::new(Bq::bp, 1200.0, 1.5), Bq::new(Bq::bp, 3600.0, 4.0)],
            scrape_mod: Slow::default(),
            rustle: Bq::new(Bq::hp, 1600.0, 0.7),
            rustle_mod: Slow::default(),
            gear_ph: 0.0,
            flap_ph: 0.0,
            motor: Bq::new(Bq::bp, 900.0, 3.0),
        }
    }
    fn control(&mut self, p: &Params) {
        self.roll.lp(70.0 + 5.0 * p.rolling, 0.8);
    }
    /// Structure-borne (l, r) and outside noises (l, r).
    fn sample(&mut self, p: &Params, rng: &mut Rng) -> [f32; 4] {
        let (mut sl, mut sr, mut ml, mut mr) = (0.0, 0.0, 0.0, 0.0);
        // Rough air: a low rumble through the airframe, and things rattling in the panel and doors.
        let rough = smooth(0.25, 3.0, p.rough) * smooth(10.0, 50.0, p.airspeed) + p.jolt.min(2.0) * 0.5;
        if rough > 0.001 {
            sl += self.rumble[0].run(rng.f()) * rough * 0.9;
            sr += self.rumble[1].run(rng.f()) * rough * 0.9;
        }
        let rate = rough * 25.0 + p.buffet * 40.0 + p.flutter.min(1.0) * 60.0 + smooth(2.0, 20.0, p.rolling) * 6.0;
        let mut c = [0.0; 2];
        for (i, ci) in c.iter_mut().enumerate() {
            if rng.u() < rate * DT {
                *ci = rng.range(0.2, 1.0);
            }
            let y = self.rat[i].run(*ci) * 0.05;
            *ci = y;
        }
        sl += c[0] + c[1] * 0.4;
        sr += c[1] + c[0] * 0.4;
        // Stall buffet: the wing shaking in its own wake.
        if p.buffet > 0.001 {
            let m = (0.5 + 0.5 * self.buffet_mod.run(rng.f(), 0.004)).max(0.0);
            let b = (self.buffet.run(rng.f()) * 2.5 + self.buffet_mid.run(rng.f()) * 0.5) * p.buffet * m;
            sl += b;
            sr += b;
        }
        // Flutter: a control surface buzzing on its hinges.
        if p.flutter > 0.001 {
            self.flutter_ph = (self.flutter_ph + 21.0 * DT).fract();
            let saw = 1.0 - self.flutter_ph;
            let f = (self.flutter_bp.run(rng.f()) * saw * saw * saw * 3.0 + (TAU * self.flutter_ph).sin() * 0.4) * p.flutter.min(1.5) * 0.7;
            ml += f;
            mr += f;
        }
        // Tyres on the runway, brakes, belly scraping, branches.
        if p.rolling > 0.3 {
            let m = 1.0 + 0.4 * self.roll_mod.run(rng.f(), 0.002);
            let r = self.roll.run(rng.f()) * (p.rolling / 30.0).min(1.2) * 0.5 * m;
            ml += r;
            mr += r;
            let sq = self.squeal.run(rng.f()) * p.braking * smooth(3.0, 25.0, p.rolling) * 1.2;
            ml += sq;
            mr += sq;
        }
        if p.scrape > 0.001 {
            let m = (0.6 + 0.5 * self.scrape_mod.run(rng.f(), 0.02)).max(0.0);
            let s = (self.scrape[0].run(rng.f()) * 1.4 + self.scrape[1].run(rng.f()) * 1.0) * p.scrape * m;
            ml += s;
            mr += s;
        }
        if p.foliage > 0.001 {
            let m = (self.rustle_mod.run(rng.f(), 0.03)).max(0.0);
            let s = self.rustle.run(rng.f()) * p.foliage * m * 0.25;
            ml += s;
            mr += s;
        }
        // The gear's hydraulic pump and the flaps' electric motor.
        if p.gear_moving > 0.001 {
            self.gear_ph = (self.gear_ph + 370.0 * DT).fract();
            let w = ((TAU * self.gear_ph).sin() + 0.5 * (2.0 * TAU * self.gear_ph).sin()) * 0.03 + self.motor.run(rng.f()) * 0.08;
            sl += w * p.gear_moving;
            sr += w * p.gear_moving;
        }
        if p.flaps_moving > 0.001 {
            self.flap_ph = (self.flap_ph + 610.0 * (1.0 + 0.01 * rng.f()) * DT).fract();
            let w = ((TAU * self.flap_ph).sin() + 0.3 * (3.0 * TAU * self.flap_ph).sin()) * 0.025 * p.flaps_moving;
            sl += w * 0.6;
            sr += w;
        }
        [sl, sr, ml, mr]
    }
}

/// The cockpit's warning sounds.
struct Alarms {
    t: f32,
    beep_ph: f32,
    beep_f: f32,
    beep_env: f32,
    horn_ph: f32,
    horn_env: f32,
    vib: f32,
    clack_ph: f32,
    clack: [Bq; 2],
    gear_ph: f32,
    gear_env: f32,
    seek_ph: f32,
    seek_env: f32,
    ap_ph: f32,
    ap_env: f32,
    nr_ph: f32,
    nr_env: f32,
    env_k: f32,
}

impl Alarms {
    fn new() -> Self {
        Self { t: 0.0, beep_ph: 0.0, beep_f: 1000.0, beep_env: 0.0, horn_ph: 0.0, horn_env: 0.0, vib: 0.0, clack_ph: 0.0, clack: [Bq::new(Bq::ring, 2400.0, 22.0), Bq::new(Bq::ring, 950.0, 14.0)], gear_ph: 0.0, gear_env: 0.0, seek_ph: 0.0, seek_env: 0.0, ap_ph: 0.0, ap_env: 0.0, nr_ph: 0.0, nr_env: 0.0, env_k: kf(80.0) }
    }
    fn sample(&mut self, w: &Warn) -> f32 {
        self.t = (self.t + DT) % 240.0;
        let t = self.t;
        // One beeper, the most urgent warning wins.
        let (f, on) = if w.pull_up {
            let c = t % 0.24;
            if c < 0.09 { (1450.0, true) } else { (1050.0, (0.12..0.21).contains(&c)) }
        } else if w.dive > 0.0 {
            let rate = 3.0 + 5.0 * w.dive.min(1.0);
            (1250.0 + 250.0 * w.dive.min(1.0), (t * rate).fract() < 0.5)
        } else if w.too_low {
            let c = t % 0.6;
            (900.0, c < 0.13 || (0.2..0.33).contains(&c))
        } else if w.sink {
            (760.0, t % 0.8 < 0.25)
        } else {
            (self.beep_f, false)
        };
        self.beep_f = f;
        self.beep_env += (on as u8 as f32 - self.beep_env) * self.env_k;
        let mut out = 0.0;
        if self.beep_env > 1e-4 {
            self.beep_ph = (self.beep_ph + f * DT).fract();
            let x = TAU * self.beep_ph;
            out += (x.sin() + 0.3 * (3.0 * x).sin()) * self.beep_env * 0.5;
        }
        // Stall horn: a reedy note that comes in a few knots above the stall.
        let target = if w.stall > 0.02 { 0.45 + 0.55 * w.stall.min(1.0) } else { 0.0 };
        self.horn_env += (target - self.horn_env) * self.env_k * 0.5;
        if self.horn_env > 1e-4 {
            self.vib = (self.vib + 5.5 * DT).fract();
            self.horn_ph = (self.horn_ph + 1150.0 * (1.0 + 0.012 * (TAU * self.vib).sin()) * DT).fract();
            let x = TAU * self.horn_ph;
            out += (x.sin() + 0.5 * (2.0 * x).sin() + 0.33 * (3.0 * x).sin() + 0.2 * (4.0 * x).sin()) * self.horn_env * 0.32;
        }
        // Overspeed clacker.
        let mut x = 0.0;
        if w.overspeed > 0.0 {
            self.clack_ph += 13.0 * DT;
            if self.clack_ph >= 1.0 {
                self.clack_ph -= 1.0;
                x = 0.6 + 0.4 * w.overspeed.min(1.0);
            }
        }
        out += (self.clack[0].run(x) + self.clack[1].run(x) * 0.6) * 0.9;
        // Gear-up horn: on and off, twice a second.
        let g = w.gear && t % 0.5 < 0.3;
        self.gear_env += (g as u8 as f32 - self.gear_env) * self.env_k;
        if self.gear_env > 1e-4 {
            self.gear_ph = (self.gear_ph + 480.0 * DT).fract();
            let x = TAU * self.gear_ph;
            out += (x.sin() + 0.33 * (3.0 * x).sin() + 0.2 * (5.0 * x).sin()) * self.gear_env * 0.3;
        }
        // Autopilot disconnect: three falling notes over and over, while it sounds.
        self.ap_env += (w.ap_off as u8 as f32 - self.ap_env) * self.env_k;
        if self.ap_env > 1e-4 {
            let f = [1320.0, 1100.0, 880.0][((t * 9.0) as usize) % 3];
            self.ap_ph = (self.ap_ph + f * DT).fract();
            let x = TAU * self.ap_ph;
            out += (x.sin() + 0.25 * (2.0 * x).sin()) * self.ap_env * 0.28;
        }
        // A helicopter's rotor speed: low, a horn warbling between two notes
        // (the low rotor horn); high, a steady higher tone. (Generic: the
        // H145's Helionix speaks and gongs; its recordings are not used.)
        let nr_on = w.nr_low || w.nr_high;
        self.nr_env += (nr_on as u8 as f32 - self.nr_env) * self.env_k;
        if self.nr_env > 1e-4 {
            let f = if w.nr_low { if (t * 4.0).fract() < 0.5 { 600.0 } else { 820.0 } } else { 1500.0 };
            self.nr_ph = (self.nr_ph + f * DT).fract();
            let x = TAU * self.nr_ph;
            out += (x.sin() + 0.4 * (3.0 * x).sin() + 0.2 * (5.0 * x).sin()) * self.nr_env * 0.3;
        }
        // Missile seeker: a low growl that gate-flickers while searching and
        // turns into a steady higher note once the target is locked.
        if w.seeker > 0.01 {
            let locked = w.seeker >= 0.99;
            let gate = locked || (t * 3.2).fract() < 0.58;
            let amp = if gate { 0.18 + 0.2 * w.seeker.min(1.0) } else { 0.0 };
            self.seek_env += (amp - self.seek_env) * self.env_k * 0.7;
            if self.seek_env > 1e-4 {
                let f = if locked { 980.0 } else { 620.0 + 240.0 * w.seeker };
                self.seek_ph = (self.seek_ph + f * DT).fract();
                let x = TAU * self.seek_ph;
                out += (x.sin() + 0.25 * (3.0 * x).sin()) * self.seek_env * 0.55;
            }
        } else {
            self.seek_env += (0.0 - self.seek_env) * self.env_k * 0.7;
        }
        out
    }
}

/// Explosions and fire.
struct World {
    lp_boom: f32,
    lp_boom2: f32,
    lp_wind: f32,
    booms: Vec<(f32, f32)>,
    crackle: f32,
    thunder: Vec<Thunder>,
    nukes: Vec<NukeBlast>,
    /// the land and the cloud base throwing the thunder back: a long, dark echo
    echo: Vec<f32>,
    echo_pos: usize,
    echo_lp: f32,
}

struct NukeBlast {
    t: f32,
    dur: f32,
    gain: f32,
    near: f32,
    pan: f32,
    /// second reflected Mach-stem slam time (s)
    refl_t: f32,
    ph_sub: f32,
    lp: [f32; 4],
    tear: Bq,
}

impl NukeBlast {
    fn new(dist: f32, yield_kt: f32, pan: f32) -> Self {
        let s = (yield_kt / 500.0).clamp(0.1, 10.0).powf(0.33);
        // Audible across tens of kilometres; closer = sharper N-wave crack + louder shock.
        let near = (1.0 / (1.0 + (dist / (3_500.0 * s)).powi(2))).clamp(0.08, 1.0);
        let gain = (2.6 * s.powf(0.35) / (1.0 + dist / (14_000.0 * s))).clamp(0.25, 2.8);
        let mut tear = Bq::default();
        tear.bp(420.0 + 900.0 * near, 0.75);
        Self {
            t: 0.0,
            dur: (22.0 + 8.0 * s).min(32.0),
            gain,
            near,
            pan: pan.clamp(-1.0, 1.0),
            refl_t: 0.35 + (dist / 8_000.0).clamp(0.0, 0.85),
            ph_sub: 0.0,
            lp: [0.0; 4],
            tear,
        }
    }

    fn done(&self) -> bool {
        self.t >= self.dur
    }

    fn sample(&mut self, rng: &mut Rng) -> f32 {
        let t = self.t;
        self.t += DT;
        let nz = rng.f();
        // 1. Supersonic N-wave shock crack at t = 0 (high-energy snap, softer with distance).
        let crack_tau = 0.04 + 0.14 * (1.0 - self.near);
        let crack = self.tear.run(nz) * (-t / crack_tau).exp() * (0.45 + 1.45 * self.near);
        // 2. Secondary Mach-stem / ground reflection double-boom!
        let dt2 = (t - self.refl_t).max(0.0);
        let refl = if t >= self.refl_t {
            nz * (-dt2 / 0.18).exp() * 0.55 * (0.35 + 0.65 * self.near)
        } else {
            0.0
        };
        // 3. Tectonic sweeping infrasonic/sub-bass pressure wave (48 Hz -> 16 Hz).
        let f_sub = 16.0 + 32.0 * (-t * 1.4).exp();
        self.ph_sub = (self.ph_sub + f_sub * DT) % 1.0;
        let sub_env = (1.0 - (-t * 40.0).exp()) * (-t / 2.8).exp();
        let sub2 = if t >= self.refl_t {
            (TAU * (24.0 * dt2)).sin() * (-dt2 / 1.4).exp() * 0.45
        } else {
            0.0
        };
        let sub = (TAU * self.ph_sub).sin() * sub_env * 1.65 + sub2;
        // 4. Colossal 24-second rolling, tearing atmospheric rumble with slow billowing surges.
        let cutoff = kf(42.0 + 380.0 * self.near * (-t * 0.38).exp() + 65.0 * (-t * 0.11).exp());
        self.lp[0] += (nz - self.lp[0]) * cutoff;
        self.lp[1] += (self.lp[0] - self.lp[1]) * cutoff;
        self.lp[2] += (self.lp[1] - self.lp[2]) * kf(180.0);
        self.lp[3] += (self.lp[2] - self.lp[3]) * kf(95.0);
        let surge = 0.72 + 0.28 * (t * 1.7).sin() * (t * 0.63 + 1.1).cos();
        let roar_env = (1.0 - (-t * 12.0).exp()) * (-t / (6.5 + 3.0 * (1.0 - self.near))).exp();
        let deep_env = (1.0 - (-t * 5.0).exp()) * (-t / 11.5).exp();
        let roar = (self.lp[1] * 3.8 * roar_env + self.lp[3] * 6.5 * deep_env) * surge;

        (crack + refl + sub + roar) * self.gain * 0.55
    }
}

/// One thunderclap rolling in. Every bit of the channel sends out its own
/// clap; the nearest arrives first, the farthest seconds later, and the air
/// soaks up the highs the further each has come. So close by it is a crack, a
/// tearing roar and a boom; far off a long, low rumble.
struct Thunder {
    /// seconds since the first sound arrived (negative: still on its way)
    t: f32,
    /// arrival time, strength, one-pole cutoff coefficient (brightness)
    claps: Vec<(f32, f32, f32)>,
    next: usize,
    /// the claps arriving now, and the rumble they leave
    env: f32,
    roll: f32,
    k: f32,
    lp: [f32; 4],
    /// the crack and tearing of a strike close by
    crack: f32,
    tear: Bq,
    tear_env: f32,
    boom_ph: f32,
    pan: f32,
    gain: f32,
    dur: f32,
}

impl Thunder {
    fn new(delay: f32, near: f32, far: f32, power: f32, pan: f32, rng: &mut Rng) -> Self {
        let near = near.max(30.0);
        let far = far.max(near + 50.0);
        let span = (far - near) / 343.0;
        let bright = |d: f32| kf(9000.0 / (1.0 + d / 350.0));
        let n = (25.0 + span * 14.0).min(300.0) as usize;
        let mut claps = vec![(0.0, 1.6, bright(near))];
        for _ in 0..n {
            let d = near + (far - near) * rng.u().powf(1.6);
            let u = rng.u();
            claps.push(((d - near) / 343.0, (near / d).powf(0.7) * (0.2 + 1.5 * u * u * u), bright(d)));
        }
        claps.sort_by(|a, b| a.0.total_cmp(&b.0));
        let close = 1.0 - smooth(400.0, 3500.0, near);
        Self {
            t: -delay,
            claps,
            next: 0,
            env: 0.0,
            roll: 0.0,
            k: bright(near),
            lp: [0.0; 4],
            crack: close * power.min(2.0),
            tear: Bq::new(Bq::hp, 1800.0, 0.7),
            tear_env: 0.0,
            boom_ph: 0.0,
            pan: pan.clamp(-1.0, 1.0) * 0.7,
            // Not the physical fall-off: far thunder is all lows, which the ear
            // barely weighs, so it is held up enough to rumble under the engine.
            gain: power.min(2.0) * (4000.0 / (near + 1500.0)).powf(0.45).min(1.6),
            dur: span + 6.0 + near / 2500.0,
        }
    }

    fn sample(&mut self, rng: &mut Rng) -> f32 {
        let t = self.t;
        self.t += DT;
        if t < 0.0 {
            return 0.0;
        }
        while self.next < self.claps.len() && self.claps[self.next].0 <= t {
            let (_, a, k) = self.claps[self.next];
            self.env += a;
            // Brighter claps brighten the sound for a moment.
            self.k = self.k.max(k * (0.4 + 0.6 * (a / 1.6).min(1.0)));
            self.next += 1;
        }
        self.env *= decay(0.13);
        self.roll += (self.env - self.roll) * kf(0.6);
        self.k += (kf(110.0) - self.k) * kf(0.8);
        let x = rng.f() * (self.env + self.roll * 2.0);
        let k = self.k;
        self.lp[0] += (x - self.lp[0]) * k;
        self.lp[1] += (self.lp[0] - self.lp[1]) * k;
        self.lp[2] += (self.lp[1] - self.lp[2]) * k;
        self.lp[3] += (self.lp[2] - self.lp[3]) * k;
        // The low-passed noise loses level as it darkens: give some back.
        let mut y = self.lp[3] * (1.0 + 0.15 / k.sqrt()).min(14.0);
        // A deep boom under the first claps.
        self.boom_ph = (self.boom_ph + (38.0 + 25.0 * (-t * 3.0).exp()) * DT).fract();
        y += (TAU * self.boom_ph).sin() * self.env.min(2.0) * 0.35 * (-t * 0.8).exp();
        if self.crack > 0.0 {
            // The shock: a sharp N-wave, then the channel's segments tearing in
            // a quick burst of cracks.
            if t < 0.0025 {
                y += self.crack * 1.8;
            } else if t < 0.005 {
                y -= self.crack * 1.8;
            }
            if t < 0.7 && rng.u() < (900.0 * (-t * 5.0).exp()) * DT {
                self.tear_env += self.crack * rng.range(0.3, 1.0);
            }
            self.tear_env *= decay(0.012);
            y += self.tear.run(rng.f() * self.tear_env) * 2.2;
        }
        y * self.gain
    }

    fn done(&self) -> bool {
        self.t > self.dur
    }
}

/// Rain: a hiss falling all round; in the cockpit drops drumming on the glass
/// and roof (more of them the faster the aircraft sweeps through the rain),
/// running into a roar at speed.
struct Rain {
    hiss: Bq,
    hiss2: Bq,
    roar: Bq,
    panel: [Bq; 2],
    drum: Bq,
    knock: Bq,
}

impl Rain {
    fn new() -> Self {
        Self { hiss: Bq::new(Bq::hp, 1500.0, 0.6), hiss2: Bq::new(Bq::lp, 9000.0, 0.6), roar: Bq::new(Bq::bp, 900.0, 0.5), panel: [Bq::new(Bq::ring, 2300.0, 6.0), Bq::new(Bq::ring, 4100.0, 5.0)], drum: Bq::new(Bq::ring, 420.0, 3.0), knock: Bq::new(Bq::ring, 3100.0, 4.0) }
    }
    /// (outside, inside)
    fn sample(&mut self, p: &Params, rng: &mut Rng) -> (f32, f32) {
        let r = p.rain;
        if r < 0.002 {
            return (0.0, 0.0);
        }
        let v = p.airspeed.max(0.0);
        let n = rng.f();
        let hiss = self.hiss2.run(self.hiss.run(n));
        // Hail: hard stones clattering on the ground and the airframe, sparse
        // sharp knocks over the hiss (louder and denser in the cabin, on the skin).
        let hl = p.hail.clamp(0.0, 1.0);
        let mut knock = 0.0;
        if hl > 0.002 && rng.u() < (hl * (90.0 + 25.0 * v) * DT).min(1.0) {
            knock = rng.range(0.4, 1.0) * if rng.u() < 0.15 { 2.5 } else { 1.0 };
        }
        let clack = self.knock.run(knock * (1.0 - p.cabin)) * 0.5 * hl.sqrt();
        let out = hiss * 0.09 * r.sqrt() + clack;
        if p.cabin < 0.001 {
            return (out, 0.0);
        }
        // Drops striking: a few hundred a second at rest, thousands at speed.
        let rate = r * (250.0 + 60.0 * v);
        let mut hit = 0.0;
        if rng.u() < (rate * DT).min(1.0) {
            hit = rng.range(0.2, 1.0) * if rng.u() < 0.1 { 2.0 } else { 1.0 };
        }
        let hit = hit + knock * 3.0 * p.cabin;
        let tick = self.panel[0].run(hit) * 0.16 + self.panel[1].run(hit) * 0.1 + self.drum.run(hit) * 0.12;
        let roar = self.roar.run(n) * r * 0.05 * smooth(15.0, 90.0, v);
        (out, tick * r.sqrt() + roar + hiss * 0.05 * r)
    }
}

impl World {
    /// The thunder (left, right: panned, through its echo), and the rest.
    fn thunder(&mut self, rng: &mut Rng) -> (f32, f32) {
        if self.thunder.is_empty() && self.nukes.is_empty() && self.echo_lp.abs() < 1e-5 {
            return (0.0, 0.0);
        }
        let (mut l, mut r) = (0.0, 0.0);
        let mut i = 0;
        while i < self.thunder.len() {
            let th = &mut self.thunder[i];
            let y = th.sample(rng);
            let (a, b) = pan(y, th.pan);
            l += a;
            r += b;
            if th.done() {
                self.thunder.swap_remove(i);
            } else {
                i += 1;
            }
        }
        let mut j = 0;
        while j < self.nukes.len() {
            let nk = &mut self.nukes[j];
            let y = nk.sample(rng);
            let (a, b) = pan(y, nk.pan);
            l += a;
            r += b;
            if nk.done() {
                self.nukes.swap_remove(j);
            } else {
                j += 1;
            }
        }
        // Echoes off the ground and the cloud base, 0.4..1.7 s later, darker.
        let n = self.echo.len();
        let tap = |d: f32| (self.echo_pos + n - (d * RATE as f32) as usize) % n;
        let e = self.echo[tap(0.43)] * 0.3 + self.echo[tap(0.97)] * 0.22 + self.echo[tap(1.71)] * 0.2;
        self.echo_lp += ((l + r) * 0.5 + e * 0.45 - self.echo_lp) * kf(500.0);
        self.echo[self.echo_pos] = self.echo_lp;
        self.echo_pos = (self.echo_pos + 1) % n;
        (l + e, r + e)
    }

    fn sample(&mut self, fire: f32, rng: &mut Rng) -> f32 {
        let mut out = 0.0;
        // A sub thump, a long low roar, and a crack at the front.
        let mut i = 0;
        while i < self.booms.len() {
            let (t, p) = self.booms[i];
            let nz = rng.f();
            let cutoff = 0.004 + 0.07 * (-t * 2.2).exp();
            self.lp_boom += (nz - self.lp_boom) * cutoff;
            self.lp_boom2 += (self.lp_boom - self.lp_boom2) * 0.2;
            let roar = self.lp_boom2 * 9.0 * (-t * 1.1).exp();
            let thump = (TAU * (30.0 * t + 22.0 * (1.0 - (-t * 6.0).exp()) / 6.0)).sin() * (-t * 3.5).exp() * 1.3;
            let crack = nz * (-t * 38.0).exp() * 0.9;
            out += (roar + thump + crack) * p.min(2.0) * 0.55;
            self.booms[i].0 += DT;
            if t > 6.0 {
                self.booms.swap_remove(i);
            } else {
                i += 1;
            }
        }
        // Fire: a soft roar and random pops.
        if fire > 0.01 {
            let w = rng.f();
            self.lp_wind += (w - self.lp_wind) * 0.02;
            if rng.u() > 0.99965 {
                self.crackle = 1.0;
            }
            self.crackle *= 0.995;
            out += (rng.f() * self.crackle * 0.25 + self.lp_wind * 0.5) * fire;
        }
        out
    }
}

/// How the aircraft's sound reaches the ear: outside through the air, or inside the cabin.
struct Cabin {
    /// outside: air absorption, two poles per channel
    abs: [f32; 4],
    abs_k: f32,
    /// inside: the engine through the firewall, and the cabin's boom
    eng_lp: [Bq; 2],
    eng_boom: Bq,
    mid_lp: [f32; 2],
    mid_k: f32,
    /// a small, boxy room: a few early reflections
    buf: Vec<f32>,
    pos: usize,
}

const ROOM: usize = 1024;
const TAPS: [(usize, f32, f32); 6] = [(97, 0.22, -0.7), (131, 0.2, 0.7), (241, 0.15, -0.4), (283, 0.14, 0.5), (389, 0.1, -0.2), (433, 0.09, 0.3)];

impl Cabin {
    fn new() -> Self {
        let mut eng_lp = [Bq::default(); 2];
        eng_lp[0].lp(650.0, 0.7);
        eng_lp[1].lp(900.0, 0.6);
        let mut eng_boom = Bq::default();
        eng_boom.peak(105.0, 1.3, 5.0);
        Self { abs: [0.0; 4], abs_k: 1.0, eng_lp, eng_boom, mid_lp: [0.0; 2], mid_k: kf(1800.0), buf: vec![0.0; ROOM], pos: 0 }
    }
}

struct Synth {
    s: Arc<Shared>,
    n: u32,
    rng: Rng,
    /// what the game asked for, and the smoothed values the sound follows
    t: Params,
    p: Params,
    eng: Engine,
    jet: Jet,
    tprop: Turboprop,
    rotor: rotor::Rotor,
    fighter: Fighter,
    beds: Beds,
    rocket: Rocket,
    wind: Wind,
    body: Body,
    voices: Vec<Voice>,
    alarms: Alarms,
    world: World,
    rain: Rain,
    /// the thunder heard through the cabin's walls
    thunder_lp: [f32; 2],
    /// the aircraft's and the weather's level under a voice on the radio (1: not ducked), and how fast it goes down and comes back
    duck: f32,
    duck_k: [f32; 2],
    cab: Cabin,
    dist_gain: f32,
    lim: f32,
    lim_k: f32,
    dc: [Bq; 2],
    right: Option<f32>,
    /// the radio message playing
    radio: Option<radio::Transmission>,
    music: music::Music,
    /// sums of squares of each part of the mix, for tuning the levels in the tests
    #[cfg(test)]
    meter: [f64; 10],
}

impl Synth {
    fn new(s: Arc<Shared>) -> Self {
        // (Decoding the recordings takes a moment: not on the audio thread.)
        #[cfg(not(test))]
        std::thread::spawn(|| {
            recordings();
        });
        #[cfg(test)]
        recordings();
        Self {
            s,
            n: 0,
            rng: Rng(0x1234567),
            t: Params::default(),
            p: Params::default(),
            eng: Engine::new(),
            jet: Jet::new(),
            tprop: Turboprop::new(),
            rotor: rotor::Rotor::new(),
            fighter: Fighter::new(),
            beds: Beds::new(),
            rocket: Rocket::new(),
            wind: Wind::new(),
            body: Body::new(),
            voices: Vec::with_capacity(MAX_VOICES),
            alarms: Alarms::new(),
            world: World { lp_boom: 0.0, lp_boom2: 0.0, lp_wind: 0.0, booms: Vec::new(), crackle: 0.0, thunder: Vec::new(), nukes: Vec::new(), echo: vec![0.0; RATE as usize * 2], echo_pos: 0, echo_lp: 0.0 },
            rain: Rain::new(),
            thunder_lp: [0.0; 2],
            duck: 1.0,
            duck_k: [1.0 - decay(0.12), 1.0 - decay(0.5)],
            cab: Cabin::new(),
            dist_gain: 1.0,
            lim: 0.0,
            lim_k: decay(0.15),
            dc: [Bq::new(Bq::hp, 18.0, 0.7); 2],
            right: None,
            radio: None,
            music: music::Music::new(0x9e37_79b9 ^ std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.subsec_nanos())),
            #[cfg(test)]
            meter: [0.0; 10],
        }
    }

    fn push(&mut self, v: Voice) {
        if self.voices.len() >= MAX_VOICES {
            // The one furthest through goes.
            if let Some(i) = (0..self.voices.len()).max_by(|&a, &b| (self.voices[a].t / self.voices[a].dur).total_cmp(&(self.voices[b].t / self.voices[b].dur))) {
                self.voices.swap_remove(i);
            }
        }
        self.voices.push(v);
    }

    fn event(&mut self, e: Event) {
        let r = &mut self.rng;
        match e {
            Event::Boom(p) => {
                // The recording's blast and fireball, over the synthesised thump and roar.
                let keep = self.beds.shot_keep();
                let rate = r.range(0.88, 1.05) as f64;
                self.beds.shot(|r| &r.boom, SHOT_BOOM * p.min(2.0), 0.0, rate, ShotBus::World);
                self.world.booms.push((0.0, p * keep));
            }
            Event::Snap(s) => {
                let s = s.min(2.0);
                let pn = r.range(-0.6, 0.6);
                let f = [r.range(500.0, 900.0), r.range(1300.0, 2600.0)];
                let v = Voice::new(0.45, pn, Bus::Mid).strike(0.9 * s).res(f, [35.0, 45.0], [0.35, 0.25]).pulses(300.0, 30.0, true, 0.35 * s).noise(2800.0, 1100.0, 0.8, 1.6 * s, 0.1).tone(55.0, 38.0, 0.7 * s, 0.12);
                self.push(v);
            }
            Event::Bump(s) => {
                let s = s.min(3.0);
                let v = Voice::new(0.3, r.range(-0.3, 0.3), Bus::Struct).tone(r.range(50.0, 70.0), 40.0, 0.35 * s, 0.07).noise(260.0, 180.0, 1.0, 0.9 * s, 0.03).pulses(70.0, 10.0, true, 0.6 * s.min(1.5)).res([r.range(1900.0, 2600.0), r.range(3000.0, 3800.0)], [7.0, 8.0], [0.05, 0.035]);
                self.push(v);
            }
            Event::Touch(s) => {
                let s = (s / 2.5).clamp(0.15, 2.0);
                // The recorded chirp and thump, a little different each time, over the synthesised squeal.
                let rate = r.range(0.92, 1.08) as f64;
                self.beds.shot(|r| &r.touch, SHOT_TOUCH * s.sqrt(), 0.0, rate, ShotBus::Mid);
                let s = s * self.beds.shot_keep();
                let r = &mut self.rng;
                for (k, pn) in [(0.0, -0.4), (r.range(0.01, 0.06), 0.4)] {
                    let f0 = self.rng.range(2200.0, 2700.0);
                    let v = Voice::new(0.28, pn, Bus::Mid).delay(k).noise(f0, f0 * 0.6, 3.5, 2.5 * s, 0.08).tone(62.0, 42.0, 0.45 * s, 0.09);
                    self.push(v);
                }
            }
            Event::Clunk(s) => {
                let rate = r.range(0.95, 1.05) as f64;
                let pn = r.range(-0.2, 0.2);
                self.beds.shot(|r| &r.clunk, SHOT_CLUNK * s, pn, rate, ShotBus::Struct);
                let s = s * self.beds.shot_keep();
                let r = &mut self.rng;
                let v = Voice::new(0.2, r.range(-0.2, 0.2), Bus::Struct).tone(88.0, 70.0, 0.4 * s, 0.05).noise(900.0, 700.0, 1.2, 1.0 * s, 0.012).strike(0.5 * s).res([r.range(600.0, 700.0), r.range(1350.0, 1500.0)], [10.0, 12.0], [0.08, 0.05]);
                self.push(v);
            }
            Event::Crunch(s) => {
                let s = s.min(2.0);
                let v = Voice::new(0.6, r.range(-0.5, 0.5), Bus::Mid).pulses(160.0, 15.0, true, 0.9 * s).res([r.range(800.0, 1100.0), r.range(2200.0, 3000.0)], [3.0, 4.0], [0.4, 0.25]).noise(4200.0, 3000.0, 0.7, 0.8 * s, 0.25).tone(70.0, 45.0, 0.5 * s, 0.06);
                self.push(v);
            }
            Event::Missile(s) => {
                let s = s.clamp(0.2, 2.0);
                let v = Voice::new(1.6, r.range(-0.25, 0.25), Bus::Mid).noise(2600.0, 700.0, 0.9, 1.3 * s, 0.32).tone(95.0, 55.0, 0.7 * s, 0.18).pulses(170.0, 40.0, false, 0.35 * s);
                self.push(v);
            }
            Event::Splash(s) => {
                let s = s.min(2.0);
                let pn = r.range(-0.3, 0.3);
                // The slap: a dull thump with a burst of torn water.
                let slap = Voice::new(1.4, pn, Bus::Mid).tone(r.range(42.0, 55.0), 28.0, 0.9 * s, 0.2).noise(1100.0, 240.0, 0.6, 2.4 * s, 0.3);
                // The sheet thrown up roaring as it breaks into spray.
                let sheet = Voice::new(2.6, -pn, Bus::Mid).noise(2400.0, 650.0, 0.5, 1.3 * s, 0.8);
                // Then it rains back down: a hiss and a patter of drops.
                let rain = Voice::new(3.6, pn * 0.5, Bus::Mid).delay(r.range(0.7, 1.1) * s.sqrt()).noise(5200.0, 2600.0, 0.6, 0.55 * s, 1.6).pulses(900.0, 60.0, true, 0.5 * s).res([r.range(2600.0, 3400.0), r.range(5000.0, 6500.0)], [2.5, 3.0], [0.12, 0.08]);
                for v in [slap, sheet, rain] {
                    self.push(v);
                }
            }
            Event::Thunder { delay, near, far, power, pan } => {
                if self.world.thunder.len() >= 12 {
                    self.world.thunder.remove(0);
                }
                let th = Thunder::new(delay, near, far, power, pan, &mut self.rng);
                self.world.thunder.push(th);
            }
            Event::Nuke { dist, yield_kt, pan } => {
                if self.world.nukes.len() >= 4 {
                    self.world.nukes.remove(0);
                }
                self.world.nukes.push(NukeBlast::new(dist, yield_kt, pan));
            }
            Event::BladeStrike(s) => {
                // A whip-crack of the blade hitting, the thud through the hub, the spray of what it hit.
                // (as loud as anything an aircraft does: over a rotor at full power)
                let s = s.clamp(0.2, 2.0) * 3.0;
                let pn = r.range(-0.5, 0.5);
                let crack = Voice::new(0.35, pn, Bus::Mid).strike(1.2 * s).noise(3200.0, 900.0, 0.7, 2.2 * s, 0.05).tone(70.0, 32.0, 0.9 * s, 0.14);
                let thud = Voice::new(0.5, -pn * 0.5, Bus::Struct).tone(r.range(45.0, 60.0), 30.0, 0.8 * s, 0.12).pulses(90.0, 20.0, true, 0.6 * s);
                self.push(crack);
                self.push(thud);
            }
            Event::Shatter(s) => {
                // Glass and carbon fibre: a burst of dry snaps and fizz, high and splintery.
                let s = s.clamp(0.2, 2.0) * 3.0;
                let pn = r.range(-0.6, 0.6);
                let f = [r.range(2600.0, 3600.0), r.range(5200.0, 7000.0)];
                let v = Voice::new(0.7, pn, Bus::Mid).pulses(900.0, 120.0, true, 0.9 * s).res(f, [9.0, 11.0], [0.25, 0.15]).noise(6500.0, 3200.0, 0.8, 1.1 * s, 0.18);
                self.push(v);
            }
            Event::Tear(s) => {
                // Metal tearing: a rasping, falling shriek over a groan.
                let s = s.clamp(0.2, 2.0) * 2.5;
                let pn = r.range(-0.4, 0.4);
                let f0 = r.range(160.0, 260.0);
                let v = Voice::new(1.1, pn, Bus::Mid).pulses(f0, f0 * 0.35, false, 0.9 * s).res([r.range(700.0, 1100.0), r.range(1800.0, 2600.0)], [14.0, 18.0], [0.3, 0.18]).noise(1800.0, 500.0, 1.2, 0.9 * s, 0.4).tone(58.0, 34.0, 0.6 * s, 0.3);
                self.push(v);
            }
            Event::Clatter(s) => {
                // Bits coming down: a handful of clacks spread over a second or two.
                let n = (3.0 + 4.0 * s.clamp(0.2, 2.0)) as usize;
                // (over a rotor that is still turning, loud: it has to carry over it)
                let s = s.clamp(0.2, 2.0) * 4.0;
                for _ in 0..n {
                    let r = &mut self.rng;
                    let f = [r.range(900.0, 2200.0), r.range(2500.0, 4800.0)];
                    let v = Voice::new(0.18, r.range(-0.8, 0.8), Bus::Mid).delay(r.range(0.1, 1.8) * s.sqrt()).strike(r.range(0.6, 1.5) * s).res(f, [16.0, 20.0], [0.3, 0.18]).noise(3000.0, 2000.0, 1.0, 0.8 * s, 0.03);
                    self.push(v);
                }
            }
            Event::Switch(k) => {
                // (the controls are by the pilot's hands: a little either side)
                let (rate, pn) = (r.range(0.94, 1.06) as f64, r.range(-0.25, 0.25));
                let clip: fn(&'static Recordings) -> &'static Clip = match k {
                    Switch::Toggle => |r| &r.switches[0],
                    Switch::Knob => |r| &r.switches[1],
                    Switch::Button => |r| &r.switches[2],
                    Switch::Lever => |r| &r.switches[3],
                };
                self.beds.shot(clip, SHOT_SWITCH[k as usize], pn, rate, ShotBus::Struct);
            }
            Event::Canopy(open) => {
                let rate = r.range(0.97, 1.03) as f64;
                let clip: fn(&'static Recordings) -> &'static Clip = if open { |r| &r.canopy[0] } else { |r| &r.canopy[1] };
                self.beds.shot(clip, SHOT_CANOPY, 0.0, rate, ShotBus::Struct);
            }
            Event::Chime(warning) => {
                // The crew alerting system: three gongs for a warning, one chime for a caution.
                let n = if warning { 3 } else { 1 };
                for k in 0..n {
                    let (f, g) = if warning { (562.0, 1.0) } else { (1046.5, 0.8) };
                    let v = Voice::new(0.9, 0.0, Bus::Alarm).delay(k as f32 * 0.32).tone(f, f, g, 0.35).strike(0.3 * g).res([f * 2.76, f * 5.4], [60.0, 80.0], [0.2, 0.08]);
                    self.push(v);
                }
            }
        }
    }

    /// The airframe creaks and groans under load.
    fn creak(&mut self, intensity: f32) {
        let r = &mut self.rng;
        let pn = r.range(-0.8, 0.8);
        let v = if r.u() < 0.6 {
            let f0 = r.range(40.0, 180.0);
            Voice::new(r.range(0.12, 0.6), pn, Bus::Struct).pulses(f0, f0 * r.range(0.6, 1.6), false, intensity).res([r.range(450.0, 1500.0), r.range(1600.0, 2600.0)], [r.range(10.0, 15.0), 12.0], [0.09, 0.04])
        } else {
            let f0 = r.range(12.0, 35.0);
            let fr = r.range(150.0, 420.0);
            Voice::new(r.range(0.4, 1.2), pn, Bus::Struct).pulses(f0, f0 * r.range(0.7, 1.4), false, intensity * 1.3).res([fr, fr * 2.4], [7.0, 9.0], [0.16, 0.07])
        };
        self.push(v);
    }

    fn control(&mut self) {
        if let Some(p) = self.s.params.try_lock() {
            self.t = *p;
        }
        let events: Vec<Event> = match self.s.events.try_lock() {
            Some(mut e) => e.drain(..).collect(),
            None => Vec::new(),
        };
        for e in events {
            self.event(e);
        }
        let (t, p) = (&self.t, &mut self.p);
        let sm = |a: &mut f32, b: f32, tau: f32| *a += (b - *a) * kt(tau);
        sm(&mut p.live, t.live, 0.12);
        sm(&mut p.master, t.master, 0.05);
        sm(&mut p.rpm, t.rpm, 0.04);
        sm(&mut p.power, t.power, 0.05);
        sm(&mut p.throttle, t.throttle, 0.05);
        sm(&mut p.health, t.health, 0.1);
        sm(&mut p.prop, t.prop, 0.1);
        sm(&mut p.airspeed, t.airspeed, 0.08);
        sm(&mut p.g_load, t.g_load, 0.05);
        sm(&mut p.rough, t.rough, 0.3);
        sm(&mut p.jolt, t.jolt, 0.04);
        sm(&mut p.buffet, t.buffet, 0.06);
        sm(&mut p.flutter, t.flutter, 0.06);
        sm(&mut p.gear, t.gear, 0.05);
        sm(&mut p.gear_moving, t.gear_moving, 0.08);
        sm(&mut p.flaps, t.flaps, 0.05);
        sm(&mut p.flaps_moving, t.flaps_moving, 0.06);
        sm(&mut p.rolling, t.rolling, 0.05);
        sm(&mut p.braking, t.braking, 0.08);
        sm(&mut p.scrape, t.scrape, 0.06);
        sm(&mut p.foliage, t.foliage, 0.08);
        sm(&mut p.cracked, t.cracked, 0.2);
        sm(&mut p.cabin, t.cabin, 0.05);
        sm(&mut p.dist, t.dist, 0.08);
        sm(&mut p.fire, t.fire, 0.3);
        sm(&mut p.rain, t.rain, 0.6);
        sm(&mut p.hail, t.hail, 0.6);
        p.duck = t.duck;
        sm(&mut p.n1, t.n1, 0.12);
        sm(&mut p.burner, t.burner, 0.05);
        (p.jet, p.fighter, p.vne) = (t.jet, t.fighter, t.vne);
        p.four = t.four;
        p.turboprop = t.turboprop;
        (p.rocket, p.air) = (t.rocket, t.air);
        p.health = if t.health <= 0.0 { 0.0 } else { p.health };
        p.warn = t.warn;
        // (the rotor smooths its own state from `self.t.heli`; this only says whether there is one)
        p.heli = t.heli;
        if p.live < 0.01 {
            p.warn = Warn::default();
        }
        let p = self.p;

        self.eng.control(&p);
        self.jet.control(&p);
        self.tprop.control(&p);
        self.rotor.control(&self.t.heli, p.cabin);
        self.fighter.control(&p, self.t.burner > 0.5);
        self.beds.control(&p);
        self.rocket.control(&p);
        self.wind.control(&p);
        self.body.control(&p);
        for v in &mut self.voices {
            v.control();
        }
        // Distance: about -6 dB per doubling past the chase camera's usual
        // spot, and the air soaks up the highs.
        let d = p.dist.max(1.0);
        self.dist_gain = (24.0 / (d + 8.0)).min(1.25);
        self.cab.abs_k = kf(20000.0 / (1.0 + d / 70.0));

        // Creaks: more the harder the airframe is worked.
        if p.live > 0.5 {
            let v = p.airspeed;
            let vne = p.vne_or();
            let over = smooth(0.82 * vne, vne + 15.0, v);
            let g = smooth(2.8, 5.5, p.g_load.abs()) + smooth(-0.5, -2.5, p.g_load);
            let rough = smooth(0.5, 4.0, p.rough) * smooth(20.0, 60.0, v);
            let stress = over * 2.5 + g * 2.5 + rough * 0.5 + p.jolt.min(2.0) * 2.0 + p.buffet * 0.8 + p.flutter.min(1.0) * 2.0;
            if self.rng.u() < stress * 1.6 * TICK_DT {
                let k = self.rng.range(0.5, 1.0);
                self.creak((0.3 + 0.35 * stress).min(1.2) * k);
            }
        }
    }
}

impl Iterator for Synth {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        if let Some(r) = self.right.take() {
            return Some(r);
        }
        if self.n % TICK == 0 {
            self.control();
        }
        self.n = self.n.wrapping_add(1);
        let p = self.p;
        let rng = &mut self.rng;

        // The aircraft's own sources.
        let jet = p.jet > 0.5;
        let fighter = p.fighter > 0.5;
        let tp = p.turboprop > 0.5;
        let heli = p.heli.on;
        let (hx, hi) = if heli && p.live > 0.001 { self.rotor.sample(p.cabin, rng) } else { (0.0, 0.0) };
        let (ex, prop, mech) = if p.live > 0.001 && p.rpm > 1.0 && !heli {
            if fighter {
                // The recordings carry the roar: of the synthesised engine only the fan's tones are wanted.
                // (A turbojet has no fan to sing: less of them still.)
                (self.jet.sample(&Params { power: p.power.min(1.0) * 0.12, ..p }, rng) * if p.fighter > 1.5 { 0.12 } else { 0.3 }, 0.0, 0.0)
            } else if tp {
                self.tprop.sample(&p, rng)
            } else if jet {
                (self.jet.sample(&p, rng), 0.0, 0.0)
            } else {
                self.eng.sample(&p, rng)
            }
        } else {
            (0.0, 0.0, 0.0)
        };
        // The recordings under it (see `Beds`).
        let k = self.beds.synth;
        let (ex, prop, mech) = (ex * k, prop * k, mech * k);
        let (bx, bc, shots) = self.beds.sample();
        let (fx, fc) = if fighter && p.live > 0.001 { self.fighter.sample(if p.fighter > 1.5 { rng.f() } else { 0.0 }) } else { ([0.0; 2], [0.0; 2]) };
        // (Four of them rather than two: 3 dB more outside; and far behind the flight deck: much less of them aboard.)
        let (fx, fc, f_in) = if p.four > 0.5 { ([fx[0] * 1.41, fx[1] * 1.41], [fc[0] * 0.35, fc[1] * 0.35], 0.025) } else { (fx, fc, 0.10) };
        // (A rocket is heard from far further off than the chase camera sits.)
        let (rx, rc) = if self.rocket.lvl > 1e-4 || self.rocket.thump > 1e-3 { self.rocket.sample(&p, rng) } else { ([0.0; 2], 0.0) };
        let rg = (150.0 / (p.dist + 60.0)).min(1.5);
        let mut w = self.wind.sample(&p, rng);
        if heli {
            // A helicopter's airstream is heard through its rotor: the wake
            // beats on the cabin and chops the rush, which is also less than
            // an aeroplane's at the same speed next to the rotor (est.: left
            // steady and as loud, it drowned the blades in cruise). Past VNE
            // it comes up again as the warning it is.
            let over = smooth(p.vne_or(), p.vne_or() + 12.0, p.airspeed);
            let k = 0.30 + 0.35 * over + 0.55 * self.rotor.wash;
            w = w.map(|x| x * k);
        }
        let b = self.body.sample(&p, rng);
        let (mut sl, mut sr, mut ml, mut mr) = (b[0] + shots[1][0], b[1] + shots[1][1], b[2] + shots[0][0], b[3] + shots[0][1]);
        let mut i = 0;
        let mut chimes = 0.0;
        while i < self.voices.len() {
            let v = &mut self.voices[i];
            let y = v.sample(rng);
            let (l, r) = pan(y, v.pan);
            if v.bus == Bus::Alarm {
                chimes += y;
            } else if v.bus == Bus::Struct {
                sl += l;
                sr += r;
            } else {
                ml += l;
                mr += r;
            }
            if v.done() {
                self.voices.swap_remove(i);
            } else {
                i += 1;
            }
        }

        // Outside: everything, fading and dulling with distance; the
        // airframe's creaks barely carry.
        let c = &mut self.cab;
        let dg = self.dist_gain;
        let wg = dg.sqrt().min(1.0);
        // (Four turboprops: the propellers' drone carries well, the turbines less than a turbofan's roar.)
        let eng = (ex + prop * 1.1 + mech * 0.6) * if tp { 2.6 } else if jet { 3.2 } else { 1.0 };
        // (A helicopter's rotor: its thump carries further than the rest.)
        let hg = dg * (1.0 + 0.35 * (1.0 - dg).max(0.0));
        let mut el = (eng + bx[0] + fx[0] + ml + sl * 0.3) * dg + hx * hg + w[0] * wg + rx[0] * rg;
        let mut er = (eng + bx[1] + fx[1] + mr + sr * 0.3) * dg + hx * hg + w[1] * wg + rx[1] * rg;
        let k = c.abs_k;
        c.abs[0] += (el - c.abs[0]) * k;
        c.abs[1] += (c.abs[0] - c.abs[1]) * k;
        c.abs[2] += (er - c.abs[2]) * k;
        c.abs[3] += (c.abs[2] - c.abs[3]) * k;
        (el, er) = (c.abs[1], c.abs[3]);

        // Inside: the engine through the firewall with the cabin booming
        // along, the propeller's beat strong, the outside noises dulled,
        // the airframe right there.
        let (mut il, mut ir) = (0.0, 0.0);
        if p.cabin > 0.001 {
            // (An airliner's flight deck is far ahead of its engines, and well insulated.)
            // (A fighter's engines are right behind the seat: more of them comes through the airframe.)
            // (A turboprop's flight deck has the propellers' tips a metre or so outside it: their drone comes through loud.)
            let ie = (ex * 1.0 + prop * 1.5 + mech * 0.3) * if tp { 0.55 } else if jet { 0.18 } else { 1.0 } + (fx[0] + fx[1]) * f_in;
            let ie = c.eng_lp[0].run(ie);
            let ie = c.eng_lp[1].run(ie);
            let ie = c.eng_boom.run(ie) * 0.75 + ex * 0.03;
            c.mid_lp[0] += (ml - c.mid_lp[0]) * c.mid_k;
            c.mid_lp[1] += (mr - c.mid_lp[1]) * c.mid_k;
            il = ie + hi + w[2] + c.mid_lp[0] * 0.8 + sl + fc[0] + bc[0] + rc;
            ir = ie + hi + w[3] + c.mid_lp[1] * 0.8 + sr + fc[1] + bc[1] + rc;
            let m = (il + ir) * 0.5;
            c.buf[c.pos] = m;
            for (d, g, side) in TAPS {
                let e = c.buf[(c.pos + ROOM - d) % ROOM] * g;
                il += e * (1.0 - side) * 0.5;
                ir += e * (1.0 + side) * 0.5;
            }
            c.pos = (c.pos + 1) % ROOM;
        }
        let x = p.cabin;
        let mut l = (el * (1.0 - x) + il * x) * p.live;
        let mut r = (er * (1.0 - x) + ir * x) * p.live;

        // The world, and the warnings (louder in the cockpit, where the speaker is).
        let world = self.world.sample(p.fire, rng);
        l += world + shots[2][0];
        r += world + shots[2][1];
        // Thunder: in the cockpit heard through the airframe, muffled.
        let (tl, tr) = self.world.thunder(rng);
        let kc = kf(700.0);
        self.thunder_lp[0] += (tl - self.thunder_lp[0]) * kc;
        self.thunder_lp[1] += (tr - self.thunder_lp[1]) * kc;
        l += tl * (1.0 - x) + self.thunder_lp[0] * x * 0.9;
        r += tr * (1.0 - x) + self.thunder_lp[1] * x * 0.9;
        // Rain: all round outside; on the glass and roof inside.
        let (ro, ri) = self.rain.sample(&p, rng);
        let rn = ro * (1.0 - x) + ri * x * self.beds.rain_synth;
        l += rn;
        r += rn * 0.9 + ro * 0.1 * (1.0 - x);
        // Under a voice on the radio the aircraft and the weather step back
        // (where asked: a video's narration), and come up again after it;
        // the warnings do not.
        let under = if self.radio.is_some() && p.live > 0.5 { 1.0 - p.duck.clamp(0.0, 1.0) * (1.0 - DUCK) } else { 1.0 };
        self.duck += (under - self.duck) * if under < self.duck { self.duck_k[0] } else { self.duck_k[1] };
        l *= self.duck;
        r *= self.duck;
        let alarm = (self.alarms.sample(&p.warn) + chimes) * (0.55 + 0.45 * x) * 0.32;
        l += alarm;
        r += alarm;
        // The radio: in the headset, both ears, the same inside and out; held while paused.
        if self.radio.is_none() && self.n % TICK == 1 {
            self.radio = self.s.radio.lock().pop_front();
        }
        if let Some(t) = self.radio.as_mut().filter(|_| p.live > 0.5) {
            // (loud enough to stand clear of a piston engine at cruise power,
            // as a headset's would: measured in a recorded approach)
            let v = t.sample() * 0.8;
            l += v;
            r += v;
            if t.done() {
                self.radio = None;
            }
        }

        #[cfg(test)]
        for (m, v) in self.meter.iter_mut().zip([ex + hx, prop, mech + hi, w[0], w[2], sl, ml, il - w[2] - sl, alarm, l]) {
            *m += (v * v) as f64;
        }
        // The menu music, at its own volume.
        let (ml, mr) = self.music.sample(self.t.music);
        // Master: a gentle limiter, then a soft clip.
        let (l, r) = ((self.dc[0].run(l) * p.master + ml) * 0.8, (self.dc[1].run(r) * p.master + mr) * 0.8);
        let pk = l.abs().max(r.abs());
        self.lim = if pk > self.lim { pk } else { self.lim * self.lim_k };
        let g = if self.lim > 0.8 { 0.8 / self.lim } else { 1.0 };
        let (l, r) = ((l * g).tanh(), (r * g).tanh());
        self.right = Some(r);
        Some(l)
    }
}

impl rodio::Source for Synth {
    fn current_span_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> rodio::ChannelCount {
        NonZero::new(2).unwrap()
    }
    fn sample_rate(&self) -> rodio::SampleRate {
        NonZero::new(RATE).unwrap()
    }
    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flying() -> Params {
        Params { live: 1.0, master: 1.0, rpm: 2300.0, power: 0.65, throttle: 0.65, health: 1.0, prop: 1.0, airspeed: 60.0, g_load: 1.0, rough: 0.15, dist: 16.0, ..Default::default() }
    }

    /// Render `secs` of sound with these parameters (after a second to settle).
    fn render(p: Params, events: &[Event], secs: f32) -> Vec<[f32; 2]> {
        let shared = Arc::new(Shared::default());
        *shared.params.lock() = p;
        let mut s = Synth::new(shared.clone());
        s.p = p;
        // (AUDIO_SOLO=1: the synthesis alone, to hear what the recordings add; 2: the recordings alone)
        s.beds.solo = std::env::var("AUDIO_SOLO").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
        for _ in 0..RATE * 2 {
            s.next();
        }
        shared.events.lock().extend_from_slice(events);
        s.meter = [0.0; 10];
        let x: Vec<[f32; 2]> = (0..(secs * RATE as f32) as usize).map(|_| [s.next().unwrap(), s.next().unwrap()]).collect();
        if std::env::var("AUDIO_METER").is_ok() {
            let n = x.len() as f64;
            let names = ["exh", "prop", "mech", "windX", "windI", "struct", "mid", "intEng", "alarm", "pre"];
            println!("    {}", names.iter().zip(s.meter).map(|(k, m)| format!("{k} {:.3}", (m / n).sqrt())).collect::<Vec<_>>().join("  "));
        }
        x
    }
    /// As `render`, with the synthesis alone (`solo` 1) or the recordings alone (2).
    fn render_solo(p: Params, events: &[Event], secs: f32, solo: u8) -> Vec<[f32; 2]> {
        let shared = Arc::new(Shared::default());
        *shared.params.lock() = p;
        let mut s = Synth::new(shared.clone());
        s.p = p;
        s.beds.solo = solo;
        for _ in 0..RATE * 2 {
            s.next();
        }
        shared.events.lock().extend_from_slice(events);
        (0..(secs * RATE as f32) as usize).map(|_| [s.next().unwrap(), s.next().unwrap()]).collect()
    }
    fn rms(x: &[[f32; 2]]) -> f32 {
        (x.iter().map(|s| s[0] * s[0] + s[1] * s[1]).sum::<f32>() / (2 * x.len()) as f32).sqrt()
    }
    /// RMS of the first difference: a rough measure of how much treble there is.
    fn bright(x: &[[f32; 2]]) -> f32 {
        (x.windows(2).map(|w| (w[1][0] - w[0][0]).powi(2)).sum::<f32>() / x.len() as f32).sqrt() / rms(x).max(1e-6)
    }
    fn db(a: f32, b: f32) -> f32 {
        20.0 * (a / b).log10()
    }

    #[test]
    fn radio_plays_and_holds_while_paused() {
        // a second of a 1 kHz tone as a voice at 24 kHz, on the radio
        let tone: Vec<f32> = (0..24_000).map(|i| (TAU * 1000.0 * i as f32 / 24_000.0).sin() * 0.5).collect();
        let shared = Arc::new(Shared::default());
        let mut p = Params { master: 1.0, ..Default::default() };
        *shared.params.lock() = p;
        shared.radio.lock().push_back(radio::Transmission::new(tone, 24_000, radio::Station::TOWER, 1.0, 1));
        let mut s = Synth::new(shared.clone());
        s.p = p;
        let level = |s: &mut Synth, secs: f32| (0..(secs * RATE as f32) as usize).map(|_| { let l = s.next().unwrap(); s.next(); l * l }).sum::<f32>() / (secs * RATE as f32);
        // paused (not live): nothing comes out and the message waits
        assert!(level(&mut s, 0.5) < 1e-6);
        p.live = 1.0;
        *shared.params.lock() = p;
        s.t = p;
        s.p = p;
        let on = level(&mut s, 0.8);
        assert!(on > 1e-3, "the radio is silent: {on}");
        // and it ends
        level(&mut s, 1.0);
        assert!(s.radio.is_none() && shared.radio.lock().is_empty());
    }

    #[test]
    fn narration_ducks_the_aircraft_only_where_asked() {
        let tone: Vec<f32> = (0..24_000).map(|i| (TAU * 1000.0 * i as f32 / 24_000.0).sin() * 0.5).collect();
        let run = |duck: f32| {
            let shared = Arc::new(Shared::default());
            let p = Params { master: 1.0, live: 1.0, duck, ..Default::default() };
            *shared.params.lock() = p;
            shared.radio.lock().push_back(radio::Transmission::new(tone.clone(), 24_000, radio::Station::INTERCOM, 1.0, 1));
            let mut s = Synth::new(shared);
            (s.t, s.p) = (p, p);
            let mut go = |s: &mut Synth, secs: f32| (0..(secs * RATE as f32) as usize * 2).for_each(|_| { s.next(); });
            go(&mut s, 0.7);
            let (said, under) = (s.radio.is_some(), s.duck);
            go(&mut s, 3.0);
            (said, under, s.radio.is_none(), s.duck)
        };
        // a video's narration: 9 dB down under the voice, and back up after it
        let (said, under, over, after) = run(1.0);
        assert!(said && over, "the voice: {said} {over}");
        assert!((20.0 * under.log10() + 9.0).abs() < 0.6, "under the voice {:.1} dB", 20.0 * under.log10());
        assert!(after > 0.97, "after it {after}");
        // flying: the radio leaves the aircraft's sound alone
        let (_, under, _, after) = run(0.0);
        assert_eq!((under, after), (1.0, 1.0));
    }

    #[test]
    fn stays_finite_and_in_range() {
        let mut p = flying();
        p.airspeed = 120.0;
        p.rough = 6.0;
        p.jolt = 3.0;
        p.buffet = 1.0;
        p.flutter = 2.0;
        p.scrape = 1.0;
        p.rolling = 40.0;
        p.braking = 1.0;
        p.fire = 1.0;
        p.cracked = 1.0;
        p.warn = Warn { stall: 1.0, pull_up: true, overspeed: 1.0, gear: true, ..Default::default() };
        for cabin in [0.0, 1.0] {
            p.cabin = cabin;
            let ev = [Event::Boom(2.0), Event::Snap(2.0), Event::Bump(3.0), Event::Touch(8.0), Event::Clunk(1.0), Event::Crunch(2.0), Event::Splash(2.0), Event::Thunder { delay: 0.0, near: 100.0, far: 4000.0, power: 2.0, pan: 1.0 }];
            let x = render(p, &ev, 1.5);
            assert!(x.iter().all(|s| s[0].is_finite() && s[1].is_finite() && s[0].abs() <= 1.0 && s[1].abs() <= 1.0));
        }
    }

    #[test]
    fn quieter_and_duller_far_away() {
        let near = render(flying(), &[], 1.0);
        let far = render(Params { dist: 400.0, ..flying() }, &[], 1.0);
        let d = db(rms(&far), rms(&near));
        assert!(d < -14.0, "400 m is only {d:.1} dB down");
        assert!(bright(&far) < bright(&near) * 0.8);
    }

    #[test]
    fn cabin_is_muffled() {
        let out = render(flying(), &[], 1.0);
        let inside = render(Params { cabin: 1.0, ..flying() }, &[], 1.0);
        assert!(bright(&inside) < bright(&out) * 0.75, "inside {} outside {}", bright(&inside), bright(&out));
        let d = db(rms(&inside), rms(&out));
        assert!(d.abs() < 8.0, "cabin level off by {d:.1} dB");
    }

    #[test]
    fn engine_follows_the_throttle() {
        let idle = render(Params { rpm: 700.0, power: 0.0, throttle: 0.0, airspeed: 0.0, ..flying() }, &[], 1.0);
        let full = render(Params { rpm: 2400.0, power: 1.0, throttle: 1.0, airspeed: 0.0, ..flying() }, &[], 1.0);
        let d = db(rms(&full), rms(&idle));
        assert!(d > 6.0, "full power only {d:.1} dB over idle");
    }

    #[test]
    fn jet_spools_up_louder_than_the_single() {
        let jet = |n1: f32, power: f32, dist: f32, cabin: f32| Params { jet: 1.0, n1, rpm: n1 * 3600.0, power, throttle: power, airspeed: 0.0, dist, cabin, vne: 85.0, ..flying() };
        let idle = rms(&render(jet(0.25, 0.035, 85.0, 0.0), &[], 1.0));
        let full = rms(&render(jet(1.0, 1.0, 85.0, 0.0), &[], 1.0));
        let deck = rms(&render(jet(1.0, 1.0, 85.0, 1.0), &[], 1.0));
        let single = rms(&render(Params { rpm: 2400.0, power: 1.0, throttle: 1.0, airspeed: 0.0, ..flying() }, &[], 1.0));
        println!("jet idle {:.1} dB, full {:.1} dB, on the flight deck {:.1} dB, the single flat out {:.1} dB (rms re 1)", db(idle, 1.0), db(full, 1.0), db(deck, 1.0), db(single, 1.0));
        assert!(db(full, idle) > 8.0);
        assert!(full > single * 0.8);
        assert!(deck < full);
    }

    #[test]
    fn fighter_roars_and_lights_its_burners() {
        let f18 = |n1: f32, power: f32, burner: f32, cabin: f32| Params { jet: 1.0, fighter: 1.0, burner, n1, rpm: n1 * 13_200.0, power, throttle: power, airspeed: 0.0, dist: 26.0, cabin, vne: 170.0, ..flying() };
        let airliner = rms(&render(Params { jet: 1.0, n1: 1.0, rpm: 3600.0, power: 1.0, throttle: 1.0, airspeed: 0.0, dist: 26.0, vne: 85.0, ..flying() }, &[], 1.0));
        let idle = rms(&render(f18(0.62, 0.06, 0.0, 0.0), &[], 1.0));
        let mil = rms(&render(f18(1.0, 1.0, 0.0, 0.0), &[], 1.0));
        let wet = rms(&render(f18(1.0, 1.8, 1.0, 0.0), &[], 1.0));
        let seat = rms(&render(f18(1.0, 1.0, 0.0, 1.0), &[], 1.0));
        let seat_wet = rms(&render(f18(1.0, 1.8, 1.0, 1.0), &[], 1.0));
        println!("fighter idle {:.1} dB, military {:.1} dB, afterburner {:.1} dB, in the seat {:.1} / {:.1} dB; an airliner flat out at the same distance {:.1} dB (rms re 1)", db(idle, 1.0), db(mil, 1.0), db(wet, 1.0), db(seat, 1.0), db(seat_wet, 1.0), db(airliner, 1.0));
        assert!(db(mil, idle) > 8.0, "military power only {:.1} dB over idle", db(mil, idle));
        assert!(db(wet, mil) > 2.0, "the afterburner adds only {:.1} dB", db(wet, mil));
        assert!(seat < mil && seat_wet > seat);
        // The thump as they light: louder than the settled roar for a moment.
        let shared = Arc::new(Shared::default());
        *shared.params.lock() = f18(1.0, 1.0, 0.0, 0.0);
        let mut s = Synth::new(shared.clone());
        s.p = f18(1.0, 1.0, 0.0, 0.0);
        let take = |s: &mut Synth, secs: f32| -> Vec<[f32; 2]> { (0..(secs * RATE as f32) as usize).map(|_| [s.next().unwrap(), s.next().unwrap()]).collect() };
        take(&mut s, 1.0);
        *shared.params.lock() = f18(1.0, 1.8, 1.0, 0.0);
        let x = take(&mut s, 2.5);
        assert!(x.iter().all(|v| v[0].is_finite() && v[1].is_finite() && v[0].abs() <= 1.0 && v[1].abs() <= 1.0));
        assert!(s.fighter.light.is_none() && s.fighter.lit, "the light-off thump plays once and ends");
    }

    #[test]
    fn turbojets_howl_at_part_power() {
        let jet = |fighter: f32, n1: f32, power: f32, burner: f32| Params { jet: 1.0, fighter, burner, n1, rpm: n1 * 7_460.0, power, throttle: power, airspeed: 0.0, dist: 26.0, vne: 170.0, ..flying() };
        // How much of the sound is in the howl's band (about 330 Hz at 80%).
        let band = |x: &[[f32; 2]], f: f32| {
            let mut b = Bq::new(Bq::bp, f, 12.0);
            let y: Vec<[f32; 2]> = x.iter().map(|s| { let v = b.run(s[0]); [v, v] }).collect();
            rms(&y) / rms(x)
        };
        let part = render(jet(2.0, 0.8, 0.35, 0.0), &[], 1.0);
        let (howl, plain) = (band(&part, 330.0), band(&render(jet(1.0, 0.8, 0.35, 0.0), &[], 1.0), 330.0));
        let (j79, f404) = (rms(&render(jet(2.0, 1.0, 1.0, 0.0), &[], 1.0)), rms(&render(jet(1.0, 1.0, 1.0, 0.0), &[], 1.0)));
        let (wet, dry) = (rms(&render(jet(2.0, 1.0, 1.8, 1.0), &[], 1.0)), j79);
        println!("turbojets: the howl's band holds {:.2} of the sound at 80% (the turbofans' {:.2}); military power {:.1} dB over the turbofans', afterburner {:.1} dB more", howl, plain, db(j79, f404), db(wet, dry));
        assert!(howl > 2.0 * plain, "no howl at 80%: {howl:.3} against {plain:.3}");
        assert!(j79 >= f404 && wet > dry);
        // Four of them under an airliner's wing: louder outside, and much quieter on a flight deck far ahead of them.
        let quad = |cabin: f32, four: f32| rms(&render(Params { cabin, four, ..jet(2.0, 1.0, 1.0, 0.0) }, &[], 1.0));
        println!("four turbojets: {:.1} dB over a pair outside, {:.1} dB under it aboard", db(quad(0.0, 1.0), quad(0.0, 0.0)), db(quad(1.0, 0.0), quad(1.0, 1.0)));
        assert!(quad(0.0, 1.0) > 1.2 * quad(0.0, 0.0) && quad(1.0, 1.0) < 0.6 * quad(1.0, 0.0));
        // It is there on an approach only: not at idle, not flat out.
        for (n1, there) in [(0.62, false), (0.8, true), (1.0, false)] {
            let shared = Arc::new(Shared::default());
            *shared.params.lock() = jet(2.0, n1, 0.3, 0.0);
            let mut s = Synth::new(shared);
            s.p = jet(2.0, n1, 0.3, 0.0);
            for _ in 0..RATE {
                s.next();
            }
            assert_eq!(s.fighter.howl_gain > 0.5, there, "howl at {n1}: {}", s.fighter.howl_gain);
            assert!(there || s.fighter.howl_gain < 0.01);
        }
    }

    #[test]
    fn turboprops_drone_at_the_blade_passing_frequency() {
        // The C-130 as main.rs sends it: a "jet" (its airflow scaling) with four turboprops; rpm the propellers'.
        let tp = |rpm: f32, power: f32, cabin: f32| Params { jet: 1.0, turboprop: 1.0, four: 1.0, n1: rpm / 1020.0, rpm, power, throttle: power, airspeed: 0.0, dist: 30.0, cabin, vne: 120.0, ..flying() };
        let band = |x: &[[f32; 2]], f: f32| {
            let mut b = Bq::new(Bq::bp, f, 10.0);
            let y: Vec<[f32; 2]> = x.iter().map(|s| { let v = b.run(s[0]); [v, v] }).collect();
            rms(&y) / rms(x)
        };
        let full = render(tp(1020.0, 1.0, 0.0), &[], 3.0);
        assert!(full.iter().all(|s| s[0].is_finite() && s[0].abs() <= 1.0 && s[1].abs() <= 1.0));
        // Four blades at 1,020 rpm: 68 Hz, with its harmonics, not the frequencies between.
        let (f1, f2, gap) = (band(&full, 68.0), band(&full, 136.0), band(&full, 98.0));
        // At low-speed ground idle (72%: 49 Hz) the drone follows the propellers down.
        let idle = render(tp(734.4, 0.05, 0.0), &[], 3.0);
        let (i1, i_gap) = (band(&idle, 49.0), band(&idle, 68.0));
        let (loud, quiet) = (rms(&full), rms(&idle));
        // The four drift against each other: the 68 Hz band swells and fades.
        let mut b = Bq::new(Bq::bp, 68.0, 10.0);
        let env: Vec<f32> = full.chunks(RATE as usize / 10).map(|c| (c.iter().map(|s| b.run(s[0]).powi(2)).sum::<f32>() / c.len() as f32).sqrt()).collect();
        let beat = env[2..].iter().cloned().fold(0.0, f32::max) / env[2..].iter().cloned().fold(f32::MAX, f32::min).max(1e-6);
        // Aboard: duller, and more of it the drone.
        let deck = render(tp(1020.0, 1.0, 1.0), &[], 3.0);
        let jet = rms(&render(Params { jet: 1.0, n1: 1.0, rpm: 3600.0, power: 1.0, throttle: 1.0, airspeed: 0.0, dist: 30.0, vne: 85.0, ..flying() }, &[], 1.0));
        println!(
            "turboprops: 68 Hz band {f1:.2}, 136 Hz {f2:.2}, between (98 Hz) {gap:.2}; at idle 49 Hz {i1:.2} vs 68 Hz {i_gap:.2}; take-off {:.1} dB over idle; beating {beat:.2}x; flight deck {:.1} dB re outside, its 68 Hz band {:.2}; an airliner flat out {:.1} dB re the turboprops",
            db(loud, quiet), db(rms(&deck), loud), band(&deck, 68.0), db(jet, loud)
        );
        assert!(f1 > 2.0 * gap && f2 > 1.5 * gap, "no drone at the blade-passing frequency: {f1:.3} {f2:.3} against {gap:.3}");
        assert!(i1 > 1.5 * i_gap, "the drone does not follow the propellers' speed: {i1:.3} against {i_gap:.3}");
        assert!(db(loud, quiet) > 6.0, "take-off power only {:.1} dB over idle", db(loud, quiet));
        assert!(beat > 1.3, "the four propellers do not beat: {beat:.2}");
        assert!(bright(&deck) < bright(&full) * 0.8 && band(&deck, 68.0) > f1, "the flight deck is not muffled to the drone");
    }

    /// The H145 hovering (as game/sound.rs sends it), the camera `dist` m off, below the disc and to the side.
    fn h145(cabin: f32) -> Params {
        let rc = &crate::aircraft::h145::flight::ROTOR;
        let rev = (rc.main.omega() / std::f64::consts::TAU) as f32;
        let heli = Heli {
            on: true,
            rev,
            blades: rc.main.blades as f32,
            thrust: 1.0,
            slap: 0.0,
            tip_mach: 0.65,
            fan_rev: rev * rc.anti.gearing as f32,
            fan_blades: rc.anti.blades as f32,
            fan_load: 0.5,
            fenestron: true,
            ng: [0.95; 2],
            lit: [true; 2],
            starter: [false; 2],
            eng_power: [0.75; 2],
            ng_hz: (rc.power.ng_rpm / 60.0) as f32,
            rev_100: rev,
            fan_100: rev * 9.0,
            heavy: 0.0,
            torque: 0.75,
            unbalance: 0.0,
            grind: 0.0,
            elev: -0.3,
            front: 0.2,
            closing: 0.0,
        };
        Params { rpm: 0.0, power: 0.75, airspeed: 0.0, dist: 30.0, cabin, heli, ..flying() }
    }
    /// The UH-1H the same way: two blades, 10.8 passages a second.
    fn uh1(cabin: f32) -> Params {
        let rc = &crate::aircraft::uh1::flight::ROTOR;
        let rev = (rc.main.omega() / std::f64::consts::TAU) as f32;
        let fan = rev * rc.anti.gearing as f32;
        let h = h145(cabin);
        Params { heli: Heli { rev, blades: 2.0, tip_mach: 0.73, fan_rev: fan, fan_blades: 2.0, fenestron: false, ng: [0.95, 0.0], lit: [true, false], eng_power: [0.8, 0.0], ng_hz: (rc.power.ng_rpm / 60.0) as f32, rev_100: rev, fan_100: fan, heavy: 1.0, ..h.heli }, ..h }
    }
    /// Its beat: how deep the sound over 60 Hz swells at `f` Hz, and how much
    /// louder the loudest tenth of each spacing is than the quietest half (dB).
    fn beat_of(x: &[[f32; 2]], f: f32) -> (f32, f32) {
        let mut hp = [Bq::new(Bq::hp, 60.0, 0.7); 2];
        let env: Vec<f32> = x.iter().map(|s| { let y = hp[0].run(s[0]); hp[1].run(y).abs() }).skip(RATE as usize / 2).collect();
        let (mut re, mut im, mut dc) = (0.0f64, 0.0f64, 0.0f64);
        let n = env.len() as f64;
        let mut bins = [0.0f64; 20];
        for (i, e) in env.iter().enumerate() {
            let w = 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / n).cos();
            let a = std::f64::consts::TAU * f as f64 * i as f64 / RATE as f64;
            re += *e as f64 * w * a.cos();
            im += *e as f64 * w * a.sin();
            dc += *e as f64 * w;
            bins[((i as f64 / RATE as f64 * f as f64).fract() * 20.0) as usize % 20] += (*e as f64).powi(2);
        }
        let mut b = bins;
        b.sort_by(|p, q| p.total_cmp(q));
        let (lo, hi) = (b[..10].iter().sum::<f64>() / 10.0, b[18..].iter().sum::<f64>() / 2.0);
        ((2.0 * re.hypot(im) / dc) as f32, (10.0 * (hi / lo.max(1e-12)).log10()) as f32)
    }

    /// The Huey's wop: one blow a blade at 10.8 a second, with a lull between,
    /// loud where speakers play, and no louder than they can give.
    #[test]
    fn the_huey_wops() {
        let c172 = rms(&render(Params { rpm: 2400.0, power: 1.0, throttle: 1.0, airspeed: 25.0, rolling: 25.0, gear: 1.0, ..flying() }, &[], 3.0));
        let fast = |p: Params, e: f32, f: f32| Params { heli: Heli { tip_mach: 0.88, elev: e, front: f, ..p.heli }, airspeed: 50.0, ..p };
        let mut wops = Vec::new();
        for (name, p, depth, lull) in [
            ("hover", uh1(0.0), 0.8, 9.0),
            ("hover, cabin", uh1(1.0), 0.45, 4.0),
            ("cruise, chase camera", fast(Params { dist: 20.0, ..uh1(0.0) }, 0.3, -0.92), 0.5, 5.0),
            ("cruise, cabin", fast(uh1(1.0), 0.3, -0.9), 0.3, 3.0),
            ("cruise, heard from ahead", fast(Params { dist: 60.0, ..uh1(0.0) }, 0.0, 0.95), 0.6, 6.0),
        ] {
            let bpf = p.heli.rev * 2.0;
            assert!((bpf - 10.8).abs() < 0.01);
            let x = render(p, &[], 5.0);
            let (d, l) = beat_of(&x, bpf);
            let mut lp = [Bq::new(Bq::lp, 60.0, 0.7); 2];
            let lo: Vec<[f32; 2]> = x.iter().map(|s| { let y = lp[0].run(s[0]); let y = lp[1].run(y); [y, y] }).collect();
            let low = (rms(&lo) / rms(&x)).powi(2);
            let top = x.iter().flatten().fold(0.0f32, |a, b| a.max(b.abs()));
            println!("Huey {name}: chopped {d:.2} deep, the blow {l:.1} dB over the lull, {:+.1} dB re a light single, {:.0} % under 60 Hz, peak {top:.2}, steps {:.2}", db(rms(&x), c172), low * 100.0, jumps(&x));
            wops.push((name, d > depth, l > lull, db(rms(&x), c172) > if p.dist > 40.0 { -10.0 } else { -5.0 }, low < 0.45, jumps(&x) < 0.5));
        }
        // a descending turn slaps: louder and brighter
        let (a, b) = (render(uh1(0.0), &[], 3.0), render(Params { heli: Heli { slap: 0.9, front: 0.7, elev: -0.5, ..uh1(0.0).heli }, ..uh1(0.0) }, &[], 3.0));
        println!("Huey slapping: {:+.1} dB, bright {:.3} -> {:.3}", db(rms(&b), rms(&a)), bright(&a), bright(&b));
        assert!(db(rms(&b), rms(&a)) > 1.5 && bright(&b) > 1.1 * bright(&a));
        assert!(wops.iter().all(|w| w.1 && w.2 && w.3 && w.4 && w.5), "{wops:?}");
    }

    /// The strongest frequency between `lo` and `hi` Hz (0.1 Hz steps), by a DFT of the left channel.
    fn peak(x: &[[f32; 2]], lo: f32, hi: f32) -> f32 {
        let n = x.len();
        let mut best = (0.0, lo);
        let mut f = lo;
        while f <= hi {
            let w = TAU * f / RATE as f32;
            let (mut re, mut im) = (0.0f64, 0.0f64);
            // (Goertzel would do; a plain DFT with a Hann window is clearer)
            for (k, s) in x.iter().enumerate() {
                let h = 0.5 - 0.5 * (TAU * k as f32 / n as f32).cos();
                let (sn, cs) = (w * k as f32).sin_cos();
                re += (s[0] * h * cs) as f64;
                im += (s[0] * h * sn) as f64;
            }
            let m = re * re + im * im;
            if m > best.0 {
                best = (m, f);
            }
            f += 0.1;
        }
        best.1
    }
    /// The biggest step between neighbouring samples, over the RMS.
    fn jumps(x: &[[f32; 2]]) -> f32 {
        x.windows(2).map(|w| (w[1][0] - w[0][0]).abs().max((w[1][1] - w[0][1]).abs())).fold(0.0, f32::max)
    }
    /// Render a sequence of states, each held for its seconds (changes reach the synth as in the game, once a frame).
    fn render_seq(steps: &[(Params, f32)]) -> Vec<[f32; 2]> {
        let shared = Arc::new(Shared::default());
        *shared.params.lock() = steps[0].0;
        let mut s = Synth::new(shared.clone());
        s.p = steps[0].0;
        for _ in 0..RATE {
            s.next();
        }
        let mut out = Vec::new();
        for (p, secs) in steps {
            *shared.params.lock() = *p;
            for _ in 0..(secs * RATE as f32) as usize {
                out.push([s.next().unwrap(), s.next().unwrap()]);
            }
        }
        out
    }

    /// A helicopter chops, it does not hum: above the thump itself the sound
    /// swells and fades with each blade, hovering and (through the airstream's
    /// noise) in cruise, outside and in the cabin.
    #[test]
    fn a_helicopter_chops_rather_than_hums() {
        for (name, cabin, v, tip, least) in [("hover", 0.0, 0.0, 0.65, 0.4), ("hover, cabin", 1.0, 0.0, 0.65, 0.3), ("cruise", 0.0, 65.0, 0.82, 0.35), ("cruise, cabin", 1.0, 65.0, 0.82, 0.2)] {
            let p = h145(cabin);
            let bpf = p.heli.rev * p.heli.blades;
            let x = render(Params { heli: Heli { tip_mach: tip, ..p.heli }, airspeed: v, ..p }, &[], 4.0);
            let mut hp = [Bq::new(Bq::hp, 130.0, 0.7); 2];
            let env: Vec<f32> = x.iter().map(|s| { let y = hp[0].run(s[0]); hp[1].run(y).abs() }).skip(RATE as usize).collect();
            let n = env.len() as f32;
            let (mut re, mut im, mut dc) = (0.0f32, 0.0f32, 0.0f32);
            for (i, e) in env.iter().enumerate() {
                let w = 0.5 - 0.5 * (TAU * i as f32 / n).cos();
                let a = (TAU as f64 * bpf as f64 * i as f64 / RATE as f64) as f32;
                re += e * w * a.cos();
                im += e * w * a.sin();
                dc += e * w;
            }
            let depth = 2.0 * re.hypot(im) / dc;
            println!("{name}: chopped {depth:.2} deep at {bpf:.1} Hz");
            assert!(depth > least, "{name}: a steady hum ({depth:.2})");
        }
    }

    /// A helicopter is loud, and loud where speakers play: close by, outside
    /// and in its cabin, about as loud as a light single at take-off power,
    /// and not mostly the blade passing's ~30 Hz, which small speakers and
    /// headphones barely give out.
    /// The game hands the synth its parameters through `Shared` only: the
    /// rotor must be heard from a synth that starts silent, as the game's does
    /// (`render` seeds `Synth::p` directly, which hid a rotor never switched on).
    #[test]
    fn a_helicopter_is_heard_from_a_cold_synth() {
        let shared = Arc::new(Shared::default());
        *shared.params.lock() = h145(0.0);
        let mut s = Synth::new(shared);
        for _ in 0..RATE * 2 {
            s.next();
        }
        let x: Vec<[f32; 2]> = (0..RATE).map(|_| [s.next().unwrap(), s.next().unwrap()]).collect();
        let r = rms(&x);
        assert!(r > 0.5 * rms(&render(h145(0.0), &[], 1.0)), "the rotor is silent ({r:.4})");
    }

    #[test]
    fn a_helicopter_is_loud_and_audible() {
        let low_share = |x: &[[f32; 2]]| {
            let mut lp = [Bq::new(Bq::lp, 60.0, 0.7); 2];
            let lo: Vec<[f32; 2]> = x.iter().map(|s| { let y = lp[0].run(s[0]); let y = lp[1].run(y); [y, y] }).collect();
            (rms(&lo) / rms(x)).powi(2)
        };
        let c172 = rms(&render(Params { rpm: 2400.0, power: 1.0, throttle: 1.0, airspeed: 25.0, rolling: 25.0, gear: 1.0, ..flying() }, &[], 3.0));
        let chase = |cabin: f32, tip: f32, v: f32| Params { heli: Heli { tip_mach: tip, elev: 0.3, front: -0.92, ..h145(cabin).heli }, airspeed: v, dist: 20.0, ..h145(cabin) };
        for (name, p) in [("hover, chase camera", chase(0.0, 0.65, 0.0)), ("cruise, chase camera", chase(0.0, 0.82, 65.0)), ("hover, cabin", h145(1.0)), ("cruise, cabin", chase(1.0, 0.82, 65.0))] {
            let x = render(p, &[], 3.0);
            let (r, low) = (rms(&x), low_share(&x));
            println!("{name}: {:+.1} dB re a light single's take-off roll, {:.0} % of it under 60 Hz", db(r, c172), low * 100.0);
            assert!(db(r, c172) > -3.0, "{name}: too quiet ({:.1} dB)", db(r, c172));
            assert!(low < 0.45, "{name}: mostly sub-bass ({low:.2})");
        }
    }

    #[test]
    fn a_helicopter_thumps_at_its_blade_passing_frequency() {
        let rc = &crate::aircraft::h145::flight::ROTOR;
        let nr_rpm = (rc.main.omega() * 60.0 / std::f64::consts::TAU) as f32;
        let bpf = nr_rpm * rc.main.blades as f32 / 60.0;
        let hover = render(h145(0.0), &[], 4.0);
        assert!(hover.iter().all(|s| s[0].is_finite() && s[0].abs() <= 1.0 && s[1].abs() <= 1.0));
        let f = peak(&hover, 10.0, 80.0);
        // the rotor at 95 %: the thump follows it down
        let slow = Params { heli: Heli { rev: h145(0.0).heli.rev * 0.95, ..h145(0.0).heli }, ..h145(0.0) };
        let f95 = peak(&render(slow, &[], 4.0), 10.0, 80.0);
        println!("rotor {nr_rpm:.0} rpm x {} blades: expected {bpf:.2} Hz, the strongest below 80 Hz {f:.2} Hz; at 95 % {f95:.2} Hz (expected {:.2})", rc.main.blades, 0.95 * bpf);
        assert!((f - bpf).abs() < 0.3, "{f} Hz, not the blade passing's {bpf} Hz");
        assert!((f95 - 0.95 * bpf).abs() < 0.3, "{f95} Hz at 95 %");
    }

    #[test]
    fn a_helicopter_sounds_right_and_never_clicks() {
        let h = h145(0.0);
        let x = render(h, &[], 3.0);
        let r = rms(&x);
        // Blade slap: louder and brighter; a descent seen from ahead and below.
        let slap = render(Params { heli: Heli { slap: 1.0, front: 0.8, elev: -0.6, ..h.heli }, ..h }, &[], 3.0);
        // The cabin: duller.
        let cab = render(h145(1.0), &[], 3.0);
        // Far off: quieter.
        let far = render(Params { dist: 400.0, ..h }, &[], 3.0);
        // Doppler: coming at 60 m/s, the thump is higher by 340/280.
        let fast = render(Params { heli: Heli { closing: 60.0, ..h.heli }, ..h }, &[], 4.0);
        let bpf = h.heli.rev * h.heli.blades;
        let fd = peak(&fast, 10.0, 80.0);
        println!(
            "hover {:.3} rms ({:.1} dB re the turboprops' take-off), slap {:+.1} dB, bright {:.3} -> {:.3}; cabin {:+.1} dB bright {:.3}; 400 m {:+.1} dB; approaching at 60 m/s {fd:.2} Hz (expected {:.2})",
            r,
            db(r, rms(&render(Params { jet: 1.0, turboprop: 1.0, four: 1.0, n1: 1.0, rpm: 1020.0, power: 1.0, throttle: 1.0, airspeed: 0.0, dist: 30.0, ..flying() }, &[], 2.0))),
            db(rms(&slap), r),
            bright(&x),
            bright(&slap),
            db(rms(&cab), r),
            bright(&cab),
            db(rms(&far), r),
            bpf * 340.0 / 280.0
        );
        assert!((0.03..0.6).contains(&r), "hover level {r}");
        assert!(db(rms(&slap), r) > 1.5 && bright(&slap) > 1.2 * bright(&x), "no slap");
        assert!(bright(&cab) < bright(&x), "the cabin is not duller");
        assert!(db(rms(&far), r) < -12.0);
        assert!((fd - bpf * 340.0 / 280.0).abs() < 0.4, "Doppler: {fd}");
        // No clicks: a cold start, light-off, spool-up, a damaged rotor winding down; every change as the game makes it.
        let cold = Heli { ng: [0.0; 2], lit: [false; 2], eng_power: [0.0; 2], rev: 0.0, fan_rev: 0.0, thrust: 0.0, torque: 0.0, ..h.heli };
        let crank = Heli { ng: [0.16, 0.0], starter: [true, false], ..cold };
        let light = Heli { ng: [0.2, 0.0], starter: [true, false], lit: [true, false], ..cold };
        let idle = Heli { ng: [0.68, 0.0], lit: [true, false], rev: h.heli.rev * 0.6, fan_rev: h.heli.fan_rev * 0.6, ..cold };
        let fly = h.heli;
        let broken = Heli { unbalance: 1.2, grind: 0.8, rev: h.heli.rev * 0.5, fan_rev: 0.0, ..h.heli };
        let seq: Vec<(Params, f32)> = [cold, crank, light, idle, fly, broken]
            .iter()
            .flat_map(|hh| (0..20).map(move |k| (Params { heli: *hh, ..h }, 0.0166 + 0.0 * k as f32)))
            .collect();
        let x = render_seq(&seq);
        assert!(x.iter().all(|s| s[0].is_finite() && s[0].abs() <= 1.0 && s[1].abs() <= 1.0));
        let j = jumps(&x);
        println!("start to wreck: the biggest sample step {j:.3} (rms {:.3})", rms(&x));
        assert!(j < 0.5, "a click: {j}");
        // The light-off is heard: louder in the half second after it than cranking.
        let crank_x = render(Params { heli: crank, ..h }, &[], 0.5);
        let lit_x = render_seq(&[(Params { heli: crank, ..h }, 0.3), (Params { heli: light, ..h }, 0.6)]);
        let lit_x = &lit_x[(0.3 * RATE as f32) as usize..];
        println!("cranking {:.4}, lighting off {:.4}", rms(&crank_x), rms(lit_x));
        assert!(rms(lit_x) > 1.5 * rms(&crank_x), "no light-off whoosh");
    }

    #[test]
    fn the_fenestron_spreads_its_tone() {
        let h = h145(0.0);
        let quiet = |fen: bool| Params { heli: Heli { fenestron: fen, thrust: 0.0, ng: [0.0; 2], lit: [false; 2], eng_power: [0.0; 2], torque: 0.0, fan_load: 1.0, ..h.heli }, dist: 8.0, ..h };
        let bpf = h.heli.fan_rev * h.heli.fan_blades;
        let band = |x: &[[f32; 2]], f: f32| {
            let mut b = Bq::new(Bq::bp, f, 40.0);
            let y: Vec<[f32; 2]> = x.iter().map(|s| { let v = b.run(s[0]); [v, v] }).collect();
            rms(&y)
        };
        let (fen, open) = (render(quiet(true), &[], 2.0), render(quiet(false), &[], 2.0));
        // (the spacing's wave goes twice round the fan: the tone moves two shaft harmonics either side)
        let fr2 = 2.0 * h.heli.fan_rev;
        let share = |x: &[[f32; 2]]| band(x, bpf) / (band(x, bpf - fr2) + band(x, bpf + fr2) + band(x, bpf)).max(1e-9);
        println!("fan blade passing {bpf:.0} Hz: its share of its neighbourhood, Fenestron {:.2}, evenly spaced {:.2}", share(&fen), share(&open));
        assert!(share(&fen) < 0.8 * share(&open), "the uneven blades do not spread the tone");
    }

    #[test]
    fn rotor_crash_sounds_and_chimes() {
        let h = h145(0.0);
        // (how loud its loudest twentieth of a second is)
        let loudest = |x: &[[f32; 2]]| x.chunks(RATE as usize / 20).map(rms).fold(0.0, f32::max);
        let q = loudest(&render(h, &[], 2.0));
        for e in [Event::BladeStrike(1.5), Event::Shatter(1.2), Event::Tear(1.4), Event::Clatter(1.0)] {
            let x = render(h, &[e], 2.0);
            assert!(x.iter().all(|s| s[0].is_finite() && s[0].abs() <= 1.0));
            println!("{e:?}: loudest {:+.1} dB over the rotor's", db(loudest(&x), q));
            assert!(loudest(&x) > q * 1.25, "{e:?} not heard");
        }
        let cab = h145(1.0);
        let base = rms(&render(cab, &[], 1.0));
        let qc = loudest(&render(cab, &[], 1.0));
        for e in [Event::Chime(true), Event::Chime(false)] {
            let x = render(cab, &[e], 1.0);
            println!("{e:?}: loudest {:+.1} dB over the cabin's", db(loudest(&x), qc));
            assert!(loudest(&x) > qc * 1.25);
        }
        let horn = render(Params { warn: Warn { nr_low: true, ..Default::default() }, ..cab }, &[], 1.0);
        assert!(rms(&horn) > base * 1.1, "no low rotor horn");
    }

    #[test]
    fn rockets_roar_and_fall_silent_in_space() {
        let burn = |rocket: f32, air: f32, cabin: f32| Params { rocket, air, cabin, rpm: 0.0, airspeed: 0.0, dist: 230.0, ..flying() };
        let (pad, part, quiet) = (rms(&render(burn(1.0, 1.0, 0.0), &[], 1.0)), rms(&render(burn(0.09, 1.0, 0.0), &[], 1.0)), rms(&render(burn(0.0, 1.0, 0.0), &[], 1.0)));
        let (space, aboard) = (rms(&render(burn(1.0, 0.0, 0.0), &[], 1.0)), rms(&render(burn(1.0, 0.0, 1.0), &[], 1.0)));
        println!("rocket: all engines {:.1} dB over three of 33, {:.1} dB over silence; in a vacuum {:.1} dB down outside, {:.1} dB aboard (re all engines at sea level)", db(pad, part), db(pad, quiet.max(1e-6)), db(space.max(1e-6), pad), db(aboard, pad));
        assert!(pad > 3.0 * part && part > 3.0 * quiet, "{pad} {part} {quiet}");
        assert!(space < 0.05 * pad, "heard in a vacuum: {space} against {pad}");
        assert!(aboard > 5.0 * space.max(1e-6), "nothing through the structure: {aboard}");
        // Low and toneless: most of it under a few hundred hertz.
        assert!(bright(&render(burn(1.0, 1.0, 0.0), &[], 1.0)) < 0.25);
    }

    #[test]
    fn warnings_sound() {
        let base = Params { airspeed: 40.0, rpm: 0.0, ..flying() };
        let quiet = rms(&render(base, &[], 1.0));
        for w in [Warn { stall: 1.0, ..Default::default() }, Warn { pull_up: true, ..Default::default() }, Warn { dive: 0.5, ..Default::default() }, Warn { too_low: true, ..Default::default() }, Warn { sink: true, ..Default::default() }, Warn { overspeed: 1.0, ..Default::default() }, Warn { gear: true, ..Default::default() }] {
            let loud = rms(&render(Params { warn: w, ..base }, &[], 1.0));
            assert!(db(loud, quiet) > 3.0, "{w:?} barely audible: {:.1} dB", db(loud, quiet));
        }
    }

    /// Thunder against the engine at cruise: the loudest second of the thunder
    /// (energy over the engine's) and the whole roll, in dB re the engine alone.
    /// `cargo test thunder_levels -- --nocapture`
    #[test]
    fn thunder_levels() {
        let win = |x: &[[f32; 2]]| -> Vec<f32> { x.chunks(RATE as usize / 2).map(|c| c.iter().map(|s| s[0] * s[0] + s[1] * s[1]).sum::<f32>() / (2 * c.len()) as f32).collect() };
        let mut got = Vec::new();
        for cabin in [0.0, 1.0] {
            let p = Params { cabin, ..flying() };
            let base = render(p, &[], 4.0);
            let e = rms(&base).powi(2);
            for km in [2.0f32, 12.0, 25.0] {
                let near = km * 1000.0;
                let x = render(p, &[Event::Thunder { delay: 0.2, near, far: near + 5000.0, power: 1.0, pan: 0.0 }], 22.0);
                assert!(x.iter().all(|s| s[0].abs() <= 1.0 && s[1].abs() <= 1.0));
                let w = win(&x);
                let peak = w.iter().cloned().fold(0.0f32, f32::max);
                let loud = w.iter().filter(|&&v| v > e * 1.26).count() as f32 * 0.5;
                let th = (peak - e).max(1e-12).sqrt();
                println!("{} {km:>4} km: loudest 0.5 s thunder {:+.1} dB re engine, {:.1} s over +1 dB, max sample {:.2}", if cabin > 0.5 { "cockpit" } else { "outside" }, db(th, e.sqrt()), loud, x.iter().map(|s| s[0].abs().max(s[1].abs())).fold(0.0, f32::max));
                got.push(db(th, e.sqrt()));
            }
        }
        let _ = got;
    }

    /// `AUDIO_DEMO=/path/demo.wav cargo test audio_demo -- --nocapture` writes a tour of the sounds
    /// (`AUDIO_SCENES=turbojets`: only the scenes with that in their name).
    /// The recordings against the synthesis they sit under, setting by setting
    /// (`cargo test --release bed_levels -- --nocapture`): each pair should be
    /// within a few dB, the recordings a little louder.
    #[test]
    fn bed_levels() {
        let piston = |rpm: f32, power: f32| Params { rpm, power, throttle: power, airspeed: 0.0, ..flying() };
        let jet = |n1: f32, power: f32| Params { jet: 1.0, n1, rpm: n1 * 3600.0, power, throttle: power, airspeed: 0.0, dist: 85.0, vne: 85.0, ..flying() };
        let tprop = |rpm: f32, power: f32| Params { jet: 1.0, turboprop: 1.0, four: 1.0, n1: rpm / 1020.0, rpm, power, throttle: power, airspeed: 0.0, dist: 30.0, vne: 120.0, ..flying() };
        let cases = [
            ("piston idle", piston(750.0, 0.05)),
            ("piston cruise", piston(2400.0, 0.65)),
            ("piston full", piston(2650.0, 1.0)),
            ("fan idle", jet(0.25, 0.035)),
            ("fan takeoff", jet(1.0, 1.0)),
            ("tprop idle", tprop(734.4, 0.05)),
            ("tprop full", tprop(1020.0, 1.0)),
        ];
        for (name, p) in cases {
            for cabin in [0.0, 1.0] {
                let p = Params { cabin, ..p };
                let (syn, rec, both) = (rms(&render_solo(p, &[], 1.5, 1)), rms(&render_solo(p, &[], 1.5, 2)), rms(&render_solo(p, &[], 1.5, 0)));
                println!("{name:14} {} synth {syn:.4}  rec {rec:.4} ({:+.1} dB)  both {both:.4}", if cabin > 0.5 { "in " } else { "out" }, db(rec, syn));
                assert!(rec > 1e-4, "{name}: no recording");
            }
        }
        for (name, e, p) in [("touch", Event::Touch(2.5), Params { live: 1.0, master: 1.0, health: 1.0, dist: 16.0, ..Default::default() }), ("clunk", Event::Clunk(1.0), Params { live: 1.0, master: 1.0, health: 1.0, dist: 16.0, cabin: 1.0, ..Default::default() }), ("boom", Event::Boom(1.0), Params { live: 1.0, master: 1.0, health: 1.0, dist: 16.0, ..Default::default() })] {
            let pk = |x: Vec<[f32; 2]>| x.iter().fold(0.0f32, |m, s| m.max(s[0].abs()).max(s[1].abs()));
            let (syn, rec) = (render_solo(p, &[e], 2.0, 1), render_solo(p, &[e], 2.0, 2));
            println!("{name:14} synth rms {:.4} peak {:.3}  rec rms {:.4} peak {:.3}", rms(&syn), pk(syn.clone()), rms(&rec), pk(rec.clone()));
        }
        let rain = Params { rain: 1.0, cabin: 1.0, airspeed: 50.0, live: 1.0, master: 1.0, ..Default::default() };
        println!("rain in        synth {:.4}  rec {:.4}", rms(&render_solo(rain, &[], 1.5, 1)), rms(&render_solo(rain, &[], 1.5, 2)));
        let flaps = Params { flaps_moving: 1.0, cabin: 1.0, live: 1.0, master: 1.0, ..Default::default() };
        println!("flaps in       synth {:.4}  rec {:.4}", rms(&render_solo(flaps, &[], 1.5, 1)), rms(&render_solo(flaps, &[], 1.5, 2)));
        // The reversers and the spoilers have nothing synthesised under them:
        // set against the engines they come with.
        for cabin in [0.0, 1.0] {
            let rolling = Params { airspeed: 25.0, rolling: 55.0, gear: 1.0, cabin, ..jet(0.7, 0.05) };
            let (eng, rev) = (rms(&render_solo(rolling, &[], 1.5, 0)), rms(&render_solo(Params { reverser: 1.0, ..rolling }, &[], 1.5, 0)));
            println!("reversers {}  engines alone {eng:.4}  with the reversers {rev:.4} ({:+.1} dB)", if cabin > 0.5 { "in " } else { "out" }, db(rev, eng));
            assert!(rev > eng * 1.1, "the reversers add nothing");
            let fast = Params { airspeed: 90.0, cabin, ..jet(0.4, 0.1) };
            let (eng, sp) = (rms(&render_solo(fast, &[], 1.5, 0)), rms(&render_solo(Params { spoilers: 1.0, ..fast }, &[], 1.5, 0)));
            println!("spoilers  {}  without {eng:.4}  with {sp:.4} ({:+.1} dB)", if cabin > 0.5 { "in " } else { "out" }, db(sp, eng));
            // (outside, the wind over the airframe all but covers them)
            assert!(cabin < 0.5 || sp > eng * 1.05, "the spoilers add nothing in the cockpit");
        }
        // The cockpit's controls and the canopy, each against the gear's clunk.
        let cockpit = Params { live: 1.0, master: 1.0, health: 1.0, dist: 16.0, cabin: 1.0, ..Default::default() };
        let pk = |x: Vec<[f32; 2]>| x.iter().fold(0.0f32, |m, s| m.max(s[0].abs()).max(s[1].abs()));
        let clunk = pk(render_solo(cockpit, &[Event::Clunk(1.0)], 1.0, 2));
        for (name, e) in [("toggle", Event::Switch(Switch::Toggle)), ("knob", Event::Switch(Switch::Knob)), ("button", Event::Switch(Switch::Button)), ("lever", Event::Switch(Switch::Lever)), ("canopy open", Event::Canopy(true)), ("canopy shut", Event::Canopy(false))] {
            let x = pk(render_solo(cockpit, &[e], 3.0, 2));
            println!("{name:14} peak {x:.3} ({:+.1} dB against the gear's clunk)", db(x, clunk));
            assert!(x > 1e-3 && x < clunk * 2.0, "{name}: {x}");
        }
    }

    #[test]
    fn audio_demo() {
        let Ok(path) = std::env::var("AUDIO_DEMO") else { return };
        let f = flying();
        let scenes: Vec<(&str, Params, Vec<Event>, f32)> = vec![
            ("idle, outside", Params { rpm: 700.0, power: 0.05, throttle: 0.0, airspeed: 0.0, ..f }, vec![], 3.0),
            ("idle, cockpit", Params { rpm: 700.0, power: 0.05, throttle: 0.0, airspeed: 0.0, cabin: 1.0, ..f }, vec![], 3.0),
            ("takeoff roll, outside", Params { rpm: 2400.0, power: 1.0, throttle: 1.0, airspeed: 25.0, rolling: 25.0, gear: 1.0, ..f }, vec![], 3.0),
            ("cruise, outside 16 m", f, vec![], 3.0),
            ("cruise, outside 80 m", Params { dist: 80.0, ..f }, vec![], 3.0),
            ("cruise, outside 400 m", Params { dist: 400.0, ..f }, vec![], 3.0),
            ("cruise, cockpit", Params { cabin: 1.0, ..f }, vec![], 3.0),
            ("throttle chop pops", Params { power: 0.9, throttle: 0.1, ..f }, vec![], 2.0),
            ("rough engine, cockpit", Params { health: 0.4, prop: 0.6, cabin: 1.0, ..f }, vec![], 3.0),
            ("storm turbulence, cockpit", Params { rough: 4.0, jolt: 0.6, cabin: 1.0, ..f }, vec![Event::Bump(1.5), Event::Bump(0.8)], 3.0),
            ("overspeed dive, cockpit", Params { airspeed: 105.0, rpm: 2600.0, cabin: 1.0, g_load: 0.6, warn: Warn { dive: 0.8, overspeed: 0.8, ..Default::default() }, ..f }, vec![], 3.0),
            ("overspeed dive, outside", Params { airspeed: 105.0, rpm: 2600.0, warn: Warn { dive: 0.8, overspeed: 0.8, ..Default::default() }, ..f }, vec![], 3.0),
            ("pull up", Params { warn: Warn { pull_up: true, ..Default::default() }, cabin: 1.0, ..f }, vec![], 2.0),
            ("too low", Params { warn: Warn { too_low: true, ..Default::default() }, cabin: 1.0, ..f }, vec![], 2.0),
            ("stall buffet + horn", Params { airspeed: 28.0, buffet: 0.8, rpm: 1500.0, power: 0.3, cabin: 1.0, warn: Warn { stall: 0.9, ..Default::default() }, ..f }, vec![], 3.0),
            ("flaps running, cockpit", Params { flaps_moving: 1.0, cabin: 1.0, ..f }, vec![], 3.0),
            ("cockpit switch: toggle", Params { cabin: 1.0, ..f }, vec![Event::Switch(Switch::Toggle)], 0.6),
            ("cockpit switch: knob", Params { cabin: 1.0, ..f }, vec![Event::Switch(Switch::Knob)], 0.4),
            ("cockpit switch: button", Params { cabin: 1.0, ..f }, vec![Event::Switch(Switch::Button)], 0.5),
            ("cockpit switch: lever", Params { cabin: 1.0, ..f }, vec![Event::Switch(Switch::Lever)], 1.0),
            ("cockpit canopy opening", Params { cabin: 1.0, ..f }, vec![Event::Canopy(true)], 3.2),
            ("cockpit canopy shutting", Params { cabin: 1.0, ..f }, vec![Event::Canopy(false)], 3.2),
            ("gear down + clunk", Params { gear: 0.6, gear_moving: 1.0, cabin: 1.0, ..f }, vec![Event::Clunk(1.0)], 2.0),
            ("touchdown", Params { rpm: 900.0, power: 0.1, throttle: 0.0, airspeed: 30.0, rolling: 30.0, gear: 1.0, ..f }, vec![Event::Touch(2.0)], 2.5),
            ("structural failure", Params { cabin: 1.0, ..f }, vec![Event::Snap(1.0)], 2.0),
            ("tree strike", f, vec![Event::Crunch(1.0)], 2.0),
            ("crash", Params { live: 0.0, fire: 0.8, ..f }, vec![Event::Boom(1.5)], 5.0),
            ("crash into water", Params { live: 0.0, ..f }, vec![Event::Splash(1.5)], 5.0),
            ("thunder 600 m, outside", Params { rain: 0.6, ..f }, vec![Event::Thunder { delay: 0.3, near: 600.0, far: 5500.0, power: 1.2, pan: 0.4 }], 9.0),
            ("thunder 600 m, cockpit", Params { rain: 0.6, cabin: 1.0, ..f }, vec![Event::Thunder { delay: 0.3, near: 600.0, far: 5500.0, power: 1.2, pan: 0.4 }], 9.0),
            ("thunder 3 km, outside", f, vec![Event::Thunder { delay: 0.3, near: 3000.0, far: 8000.0, power: 1.0, pan: -0.5 }], 10.0),
            ("thunder 12 km, outside", f, vec![Event::Thunder { delay: 0.3, near: 12000.0, far: 17000.0, power: 1.0, pan: 0.0 }], 12.0),
            ("rain, outside", Params { rain: 0.8, ..f }, vec![], 3.0),
            ("rain, cockpit, 60 m/s", Params { rain: 0.8, cabin: 1.0, ..f }, vec![], 3.0),
            ("rain, cockpit, parked", Params { rain: 0.8, cabin: 1.0, rpm: 700.0, power: 0.05, throttle: 0.0, airspeed: 0.0, ..f }, vec![], 3.0),
            ("turbojets idling", Params { jet: 1.0, fighter: 2.0, n1: 0.62, rpm: 4600.0, power: 0.06, throttle: 0.0, airspeed: 0.0, dist: 26.0, ..f }, vec![], 4.0),
            ("turbojets at 80%, howling", Params { jet: 1.0, fighter: 2.0, n1: 0.8, rpm: 6000.0, power: 0.35, throttle: 0.5, airspeed: 30.0, dist: 26.0, ..f }, vec![], 5.0),
            ("turbojets at 80%, cockpit", Params { jet: 1.0, fighter: 2.0, n1: 0.8, rpm: 6000.0, power: 0.35, throttle: 0.5, airspeed: 30.0, cabin: 1.0, ..f }, vec![], 4.0),
            ("turbojets at military power", Params { jet: 1.0, fighter: 2.0, n1: 1.0, rpm: 7460.0, power: 1.0, throttle: 1.0, airspeed: 30.0, dist: 26.0, ..f }, vec![], 4.0),
            ("turbojets in afterburner", Params { jet: 1.0, fighter: 2.0, n1: 1.0, rpm: 7460.0, power: 1.8, throttle: 1.0, burner: 1.0, airspeed: 30.0, dist: 26.0, ..f }, vec![], 5.0),
            ("airliner idling, outside", Params { jet: 1.0, four: 0.0, n1: 0.22, rpm: 790.0, power: 0.03, throttle: 0.0, airspeed: 0.0, dist: 60.0, vne: 85.0, ..f }, vec![], 4.0),
            ("airliner take-off power, outside", Params { jet: 1.0, four: 0.0, n1: 0.95, rpm: 3420.0, power: 1.0, throttle: 1.0, airspeed: 20.0, dist: 60.0, vne: 85.0, ..f }, vec![], 5.0),
            ("airliner climbing, flight deck", Params { jet: 1.0, four: 0.0, n1: 0.9, rpm: 3240.0, power: 0.85, throttle: 0.85, airspeed: 60.0, cabin: 1.0, vne: 85.0, ..f }, vec![], 5.0),
            ("airliner reversers on the rollout, outside", Params { jet: 1.0, four: 0.0, n1: 0.7, rpm: 2520.0, power: 0.05, throttle: 0.0, airspeed: 25.0, rolling: 55.0, gear: 1.0, reverser: 1.0, dist: 60.0, vne: 85.0, ..f }, vec![], 4.0),
            ("airliner reversers on the rollout, flight deck", Params { jet: 1.0, four: 0.0, n1: 0.7, rpm: 2520.0, power: 0.05, throttle: 0.0, airspeed: 25.0, rolling: 55.0, gear: 1.0, reverser: 1.0, cabin: 1.0, vne: 85.0, ..f }, vec![], 4.0),
            ("airliner spoilers up, flight deck", Params { jet: 1.0, four: 0.0, n1: 0.4, rpm: 1440.0, power: 0.1, throttle: 0.1, airspeed: 90.0, spoilers: 1.0, cabin: 1.0, vne: 85.0, ..f }, vec![], 4.0),
            ("airliner touchdown, flight deck", Params { jet: 1.0, four: 0.0, n1: 0.3, rpm: 1080.0, power: 0.05, throttle: 0.0, airspeed: 30.0, rolling: 60.0, gear: 1.0, cabin: 1.0, vne: 85.0, ..f }, vec![Event::Touch(1.5)], 3.0),
            ("turboprops at ground idle", Params { jet: 1.0, turboprop: 1.0, four: 1.0, n1: 0.72, rpm: 734.4, power: 0.05, throttle: 0.0, airspeed: 0.0, dist: 30.0, ..f }, vec![], 4.0),
            ("turboprops at take-off power", Params { jet: 1.0, turboprop: 1.0, four: 1.0, n1: 1.0, rpm: 1020.0, power: 1.0, throttle: 1.0, airspeed: 20.0, dist: 30.0, ..f }, vec![], 5.0),
            ("turboprops cruising, flight deck", Params { jet: 1.0, turboprop: 1.0, four: 1.0, n1: 1.0, rpm: 1020.0, power: 0.75, throttle: 0.75, airspeed: 60.0, cabin: 1.0, ..f }, vec![], 5.0),
            ("helicopter hovering, outside", h145(0.0), vec![], 5.0),
            ("helicopter hovering, cabin", h145(1.0), vec![], 5.0),
            ("helicopter descending, blade slap", Params { heli: Heli { slap: 0.9, front: 0.7, elev: -0.5, ..h145(0.0).heli }, ..h145(0.0) }, vec![], 5.0),
            ("helicopter fast, advancing tip shocks", Params { heli: Heli { tip_mach: 0.9, front: 0.9, elev: 0.0, ..h145(0.0).heli }, airspeed: 75.0, ..h145(0.0) }, vec![], 4.0),
            ("helicopter cruising, outside", Params { heli: Heli { tip_mach: 0.82, ..h145(0.0).heli }, airspeed: 65.0, ..h145(0.0) }, vec![], 5.0),
            ("helicopter cruising, cabin", Params { heli: Heli { tip_mach: 0.82, ..h145(1.0).heli }, airspeed: 65.0, ..h145(1.0) }, vec![], 5.0),
            // (the chase camera: behind the tail and over the disc, some 20 m off)
            ("helicopter hover, chase camera", Params { heli: Heli { elev: 0.35, front: -0.9, ..h145(0.0).heli }, dist: 20.0, ..h145(0.0) }, vec![], 5.0),
            ("helicopter cruising, chase camera", Params { heli: Heli { tip_mach: 0.82, elev: 0.3, front: -0.93, ..h145(0.0).heli }, airspeed: 65.0, dist: 22.0, ..h145(0.0) }, vec![], 5.0),
            ("helicopter flying past at 60 m/s",Params { heli: Heli { closing: 60.0, ..h145(0.0).heli }, ..h145(0.0) }, vec![], 3.0),
            ("huey hovering, outside", uh1(0.0), vec![], 6.0),
            ("huey hovering, cabin", uh1(1.0), vec![], 6.0),
            ("huey cruising, chase camera", Params { heli: Heli { tip_mach: 0.88, elev: 0.3, front: -0.92, ..uh1(0.0).heli }, airspeed: 50.0, dist: 20.0, ..uh1(0.0) }, vec![], 6.0),
            ("huey cruising, cabin", Params { heli: Heli { tip_mach: 0.88, ..uh1(1.0).heli }, airspeed: 50.0, ..uh1(1.0) }, vec![], 6.0),
            ("huey coming in from ahead", Params { heli: Heli { tip_mach: 0.88, elev: 0.0, front: 0.95, closing: 50.0, ..uh1(0.0).heli }, airspeed: 50.0, dist: 60.0, ..uh1(0.0) }, vec![], 6.0),
            ("huey descending, blade slap", Params { heli: Heli { slap: 0.9, front: 0.7, elev: -0.5, ..uh1(0.0).heli }, ..uh1(0.0) }, vec![], 6.0),
            ("helicopter starting, engine 1", Params { heli: Heli { ng: [0.17, 0.0], lit: [false; 2], starter: [true, false], rev: 0.0, fan_rev: 0.0, thrust: 0.0, eng_power: [0.0; 2], torque: 0.0, ..h145(0.0).heli }, ..h145(0.0) }, vec![], 3.0),
            ("helicopter rotor strike", Params { heli: Heli { unbalance: 1.0, grind: 0.7, ..h145(0.0).heli }, ..h145(0.0) }, vec![Event::BladeStrike(1.6), Event::Shatter(1.4), Event::Clatter(1.2), Event::Tear(1.0)], 4.0),
            ("helicopter low rotor horn, cabin", Params { warn: Warn { nr_low: true, ..Default::default() }, ..h145(1.0) }, vec![Event::Chime(true)], 3.0),
        ];
        let scenes: Vec<_> = scenes.into_iter().filter(|s| std::env::var("AUDIO_SCENES").map_or(true, |k| s.0.contains(&k))).collect();
        let mut out: Vec<i16> = Vec::new();
        for (name, p, ev, secs) in scenes {
            let x = render(p, &ev, secs);
            println!("{name:28} rms {:6.3}  peak {:5.3}  bright {:5.3}", rms(&x), x.iter().map(|s| s[0].abs().max(s[1].abs())).fold(0.0, f32::max), bright(&x));
            for (k, s) in x.iter().enumerate() {
                // Short fades so scenes do not click into each other.
                let fade = (k as f32 / 2000.0).min(1.0).min((x.len() - k) as f32 / 2000.0);
                out.push((s[0] * fade * 32767.0) as i16);
                out.push((s[1] * fade * 32767.0) as i16);
            }
            out.extend(std::iter::repeat_n(0i16, RATE as usize));
        }
        let mut w = Vec::new();
        let data = (out.len() * 2) as u32;
        w.extend_from_slice(b"RIFF");
        w.extend_from_slice(&(36 + data).to_le_bytes());
        w.extend_from_slice(b"WAVEfmt ");
        w.extend_from_slice(&16u32.to_le_bytes());
        w.extend_from_slice(&1u16.to_le_bytes());
        w.extend_from_slice(&2u16.to_le_bytes());
        w.extend_from_slice(&RATE.to_le_bytes());
        w.extend_from_slice(&(RATE * 4).to_le_bytes());
        w.extend_from_slice(&4u16.to_le_bytes());
        w.extend_from_slice(&16u16.to_le_bytes());
        w.extend_from_slice(b"data");
        w.extend_from_slice(&data.to_le_bytes());
        for s in out {
            w.extend_from_slice(&s.to_le_bytes());
        }
        std::fs::write(&path, w).unwrap();
    }
}
