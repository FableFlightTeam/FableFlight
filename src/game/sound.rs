//! The sound: the cockpit warnings and the parameters handed to the synth each frame.

use crate::*;

impl Game {
    /// The cockpit warnings: stall, terrain ahead, nose dive, too low, sink
    /// rate, overspeed and gear up.
    pub(crate) fn warnings(&mut self) -> audio::Warn {
        let p = &self.plane;
        let mut w = audio::Warn::default();
        // (Nobody is aboard a rocket to be warned.)
        if self.crashed || self.mode == Mode::Menu || p.on_ground || p.spec.rocket().is_some() {
            return w;
        }
        // A helicopter's rotor speed horns sound on the ground too (the
        // low one only once it is flying: `HeliState::warn`).
        if let Some(h) = p.heli() {
            (w.nr_low, w.nr_high) = (h.warn.low_nr, h.warn.high_nr && p.sys.powered());
        }
        let rotor = p.spec.rotor.is_some();
        let up = p.pos.normalize();
        let (la, lo, h) = geo::pos_to_lla(p.pos);
        let Some(g) = self.world.ground(la, lo) else { return w };
        let agl = h - g.h;
        if agl < 3.0 {
            return w;
        }
        let vs = p.vel.dot(up);
        let air = p.ias();
        let pitch = p.forward().dot(up).clamp(-1.0, 1.0).asin().to_degrees();
        // (a helicopter's fuselage has no stall to warn of)
        if air > 8.0 && !rotor {
            let sa = p.stall_alpha();
            w.stall = smoothstep(sa - 0.07, sa - 0.01, p.alpha.abs()) as f32;
        }
        let over = p.overspeed();
        if over > 0.0 {
            w.overspeed = (over / 13.0).clamp(0.1, 1.0) as f32;
        }
        // Going down nose first, steeply and fast.
        if vs < -10.0 {
            w.dive = smoothstep(-20.0, -55.0, pitch) as f32;
            if pitch < -22.0 || vs < -40.0 {
                w.dive = w.dive.max(0.2);
            }
        }
        // What is along the flight path in the next few seconds: ground, and
        // any building standing on it.
        let (mut tti, mut tower) = (f64::INFINITY, false);
        if p.vel.length() > 15.0 && agl < 1500.0 {
            for t in [0.5, 1.0, 1.5, 2.0, 2.5, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 10.0, 12.0] {
                let (la, lo, h) = geo::pos_to_lla(p.pos + p.vel * t);
                let Some(g) = self.world.ground(la, lo) else { continue };
                let b = if h - g.h < 400.0 { self.world.building(la, lo).filter(|b| !b.bridge && h < b.top + 3.0 && h > b.base - 3.0) } else { None };
                if b.is_some() || h < g.h + 3.0 {
                    (tti, tower) = (t, b.is_some());
                    break;
                }
            }
        }
        // A gentle descent with the gear down is a landing, not a warning
        // (unless it is into a building).
        let landing = p.gear >= 1.0 && vs > -5.0 && !tower;
        let closing = if vs < -1.0 { agl / -vs } else { f64::INFINITY };
        let now = self.real;
        let trip = [
            !landing && (tti <= 5.0 || closing < 5.0),
            !landing && (tti <= 10.0 || (agl < 46.0 && vs < -1.5 && p.gear < 1.0)),
            !landing && agl < 600.0 && vs < -12.0,
            p.sys.powered() && p.gear < 1.0 && (agl < 150.0 && p.throttle < 0.35 || p.spec.id == 0 && p.flap_deg() > 20.0),
        ];
        for (t, on) in self.warn_t.iter_mut().zip(trip) {
            if on {
                *t = now;
            }
        }
        let held = |i: usize| now - self.warn_t[i] < 0.6;
        (w.pull_up, w.too_low, w.sink, w.gear) = (held(0), held(1), held(2), held(3));
        w
    }

    /// Tell the sound what the aircraft and the camera are doing.
    pub(crate) fn update_audio(&mut self, cam: DVec3, fire: f32, in_menu: bool, c: &Controls, dt: f64, scrape: f32) {
        // A video's frame drawn again with time held still (a 360° video's
        // views after the first): the sound keeps what it was told at the moment's
        // first view. Told again here, with no time passing, it would go quiet as
        // in a pause, and the frame's sound is taken after its last view: a 360°
        // video came out silent.
        if self.video_still() {
            return;
        }
        self.warn = if dt > 0.0 { self.warnings() } else { audio::Warn::default() };
        let live = !self.crashed && !in_menu && dt > 0.0;
        if live {
            self.warn.seeker = self.weapons.seeker_tone;
            self.warn.ap_off = self.real - self.ap_off_t < 1.5;
        }
        let p = &self.plane;
        let up = p.pos.normalize();
        let vs = p.vel.dot(up);
        let air = p.airspeed().length();
        // Jolts: quick changes in load stand out from a slow-following copy.
        let dg = p.g_load - self.g_slow;
        self.g_slow += dg * (dt * 8.0).min(1.0);
        let jolt = if live && !p.on_ground { dg.abs() } else { 0.0 };
        let mut events = Vec::new();
        if live {
            if jolt > 0.35 && self.real - self.last_bump > 0.15 {
                self.last_bump = self.real;
                events.push(audio::Event::Bump(((jolt - 0.2) * 1.5) as f32));
            }
            if p.on_ground && !self.was_ground {
                events.push(audio::Event::Touch((-self.prev_vs).max(0.5) as f32));
            }
            if (p.gear - self.prev_gear).abs() < 0.1 {
                if p.gear >= 1.0 && self.prev_gear < 1.0 {
                    events.push(audio::Event::Clunk(1.0));
                } else if p.gear <= 0.0 && self.prev_gear > 0.0 {
                    events.push(audio::Event::Clunk(0.8));
                } else if (self.prev_gear >= 1.0 || self.prev_gear <= 0.0) && p.gear > 0.0 && p.gear < 1.0 {
                    events.push(audio::Event::Clunk(0.4));
                }
            }
        }
        // A fighter's canopy (one the pilot can click), heard from where it
        // starts to move: its actuator, and the latch as it shuts.
        let canopy = matches!(p.spec.sound, aircraft::Sound::Fighter | aircraft::Sound::Turbojet | aircraft::Sound::Rocket) && self.cockpit_controls.iter().any(|(h, _)| h.click == Some("canopy"));
        if live && canopy && p.canopy != self.prev_canopy && (p.canopy - self.prev_canopy).abs() < 0.2 && (self.prev_canopy <= 0.0 || self.prev_canopy >= 1.0) {
            events.push(audio::Event::Canopy(p.canopy > self.prev_canopy));
        }
        self.prev_canopy = p.canopy;
        let gear_moving = live && p.gear > 0.0 && p.gear < 1.0 && p.gear != self.prev_gear;
        let flaps_moving = live && p.flaps != self.prev_flaps;
        (self.was_ground, self.prev_vs, self.prev_gear, self.prev_flaps) = (p.on_ground, vs, p.gear, p.flaps);
        let sa = p.stall_alpha();
        let ground_speed = (p.vel - up * vs).length();
        // The sound was tuned on the light single: a jet's airflow is scaled to match.
        // (A helicopter flies at a light single's speeds.)
        let jet = !matches!(p.spec.sound, aircraft::Sound::Piston | aircraft::Sound::Rocket | aircraft::Sound::Rotor);
        // (A rocket-powered aeroplane's airflow is a jet's: it is as fast.)
        let sk = if jet || p.spec.motor().is_some() { 0.45 } else { 1.0 };
        let params = audio::Params {
            live: if live { 1.0 } else { 0.0 },
            master: if self.sound_on { self.volume * self.effects_volume } else { 0.0 },
            music: if self.sound_on && in_menu { self.volume * self.music_volume } else { 0.0 },
            rpm: (p.prop_rate * 60.0 / std::f64::consts::TAU) as f32,
            power: p.power as f32,
            throttle: p.throttle as f32,
            health: p.dmg.engine,
            prop: p.dmg.prop,
            airspeed: (if jet || p.spec.motor().is_some() { p.ias() } else { air } * sk) as f32,
            vne: (p.spec.vne * sk) as f32,
            jet: if jet { 1.0 } else { 0.0 },
            n1: p.n1 as f32,
            fighter: match p.spec.sound { aircraft::Sound::Fighter => 1.0, aircraft::Sound::Turbojet => 2.0, _ => 0.0 },
            burner: p.burner as f32,
            four: if matches!(&p.spec.engine, aircraft::Engine::Fan(f) if f.n >= 4) { 1.0 } else { 0.0 },
            turboprop: if matches!(p.spec.sound, aircraft::Sound::Turboprop) { 1.0 } else { 0.0 },
            // (One rocket motor in an aeroplane, the X-15's: about a third as
            // loud as the cluster the synth was made for, as hard as its chamber burns.)
            rocket: match (&p.spec.sound, p.spec.motor()) {
                (aircraft::Sound::Rocket, Some(_)) => (0.3 * p.burner * p.power) as f32,
                (aircraft::Sound::Rocket, None) => p.n1 as f32,
                _ => 0.0,
            },
            air: (plane::density(geo::pos_to_lla(p.pos).2) / plane::RHO0) as f32,
            g_load: p.g_load as f32,
            rough: p.air.sigma_w as f32,
            jolt: jolt as f32,
            buffet: if p.on_ground { 0.0 } else { (smoothstep(sa - 0.07, sa + 0.03, p.alpha.abs()) * smoothstep(10.0, 35.0, air)) as f32 },
            flutter: p.dmg.flutter,
            gear: p.gear as f32,
            gear_moving: if gear_moving { 1.0 } else { 0.0 },
            flaps: p.flaps as f32,
            flaps_moving: if flaps_moving { 1.0 } else { 0.0 },
            reverser: p.reverser as f32,
            spoilers: p.spoilers as f32,
            rolling: if p.on_ground { ground_speed as f32 } else { 0.0 },
            braking: if c.brake && p.on_ground { 1.0 } else { 0.0 },
            scrape,
            foliage: p.brushes.min(1.0) as f32,
            cracked: if p.dmg.crack[2] > 0.0 { 1.0 } else { 0.0 },
            cabin: if self.cam_mode == 1 && !self.crashed && !in_menu { 1.0 } else { 0.0 },
            dist: (cam - p.pos).length() as f32,
            fire,
            rain: if in_menu { 0.0 } else { self.cam_rain },
            hail: if in_menu { 0.0 } else { self.cam_hail },
            // a video: the coach's narration stands clear of the engine and the rain
            duck: if self.video.is_some() { 1.0 } else { 0.0 },
            warn: self.warn,
            heli: audio::Heli::default(),
        };
        let mut params = params;
        if live {
            self.heli_sound(cam, dt, &mut params, &mut events);
        }
        if let Some(a) = &self.audio {
            for e in events {
                a.event(e);
            }
            a.set(params);
        }
    }

    /// A helicopter's sound (audio.rs `rotor`): the rotor, the fan, the
    /// turbines and the gearbox from its state, where the camera is, what
    /// just broke, the crew alerting chimes, the rotor brake's clunk.
    fn heli_sound(&mut self, cam: DVec3, dt: f64, params: &mut audio::Params, events: &mut Vec<audio::Event>) {
        let p = &self.plane;
        let (Some(rc), Some(h)) = (p.spec.rotor, p.heli()) else {
            self.heli_cas = (0, false);
            return;
        };
        let mr = &rc.main;
        let g = 9.81 * p.mass();
        let to_cam = cam - p.pos;
        let dist = to_cam.length().max(0.1);
        let d_b = p.rot.inverse() * (to_cam / dist);
        let cam_v = if dt > 0.0 { (cam - self.prev_cam) / dt } else { DVec3::ZERO };
        let closing = (p.vel - cam_v).dot(to_cam / dist);
        // Blade slap: the blades meeting the vortices shed before them, where
        // the wake stays in the disc's plane (descending at moderate speed:
        // little flow through the disc), in the vortex ring state, and pulling g.
        let r = &h.rotor;
        let bvi = (-(r.lambda / 0.012).powi(2)).exp() * smoothstep(0.05, 0.12, r.mu) * (1.0 - smoothstep(0.25, 0.35, r.mu));
        let slap = (bvi + 0.8 * r.vrs + 0.5 * smoothstep(1.3, 2.0, p.g_load)).clamp(0.0, 1.0);
        let fan_ok = p.dmg.tail_rotor > 0.0 && !p.dmg.tail.is_some();
        let n2 = |i: usize| h.engines.get(i);
        let eng = |i: usize, f: &dyn Fn(&plane::heli::engine::EngineState) -> f32| n2(i).map_or(0.0, f);
        let rotor_gone = p.dmg.mast;
        params.heli = audio::Heli {
            on: true,
            rev: (r.omega / std::f64::consts::TAU) as f32,
            blades: if rotor_gone { 0.0 } else { mr.blades as f32 },
            thrust: if rotor_gone { 0.0 } else { (r.thrust / g) as f32 },
            slap: slap as f32,
            tip_mach: r.tip_mach as f32,
            fan_rev: if fan_ok { (r.omega * rc.anti.gearing / std::f64::consts::TAU) as f32 } else { 0.0 },
            fan_blades: rc.anti.blades as f32,
            fan_load: (h.tail.thrust.abs() / (0.12 * g)).min(1.3) as f32,
            fenestron: rc.anti.kind == aircraft::rotorcraft::AntiTorqueKind::Fenestron,
            ng: [eng(0, &|e| e.ng as f32), eng(1, &|e| e.ng as f32)],
            lit: [n2(0).is_some_and(|e| e.lit()), n2(1).is_some_and(|e| e.lit())],
            starter: [n2(0).is_some_and(|e| e.starter), n2(1).is_some_and(|e| e.starter)],
            eng_power: [eng(0, &|e| (e.power / rc.power.p_100) as f32), eng(1, &|e| (e.power / rc.power.p_100) as f32)],
            ng_hz: (rc.power.ng_rpm / 60.0) as f32,
            rev_100: (mr.omega() / std::f64::consts::TAU) as f32,
            // (the H145's mix was set against nine times the rotor's speed)
            fan_100: (mr.omega() / std::f64::consts::TAU * if rc.anti.kind == aircraft::rotorcraft::AntiTorqueKind::Fenestron { 9.0 } else { rc.anti.gearing }) as f32,
            // (blades passing slower than some 14 a second are heard one by one)
            heavy: 1.0 - smoothstep(14.0, 20.0, mr.omega() / std::f64::consts::TAU * mr.blades as f64) as f32,
            torque: p.power as f32,
            unbalance: (h.harm.unbalance / rc.structure.mount).min(1.5) as f32 * if rotor_gone { 0.0 } else { 1.0 },
            grind: h.harm.grind as f32,
            elev: d_b.dot(mr.shaft().as_dvec3()) as f32,
            front: (-d_b.z) as f32,
            closing: closing.clamp(-150.0, 150.0) as f32,
        };
        // (the engine sources are off: the rotor's model carries it all)
        params.rpm = 0.0;
        // What broke, as it broke.
        let noises: Vec<_> = self.plane.heli_mut().map(|h| std::mem::take(&mut h.harm.sounds)).unwrap_or_default();
        for n in noises {
            use plane::heli::damage::Noise;
            events.push(match n {
                Noise::Strike(s) => audio::Event::BladeStrike(s),
                Noise::Shatter(s) => audio::Event::Shatter(s),
                Noise::Tear(s) => audio::Event::Tear(s),
                Noise::Clatter(s) => audio::Event::Clatter(s),
            });
        }
        // The crew alerting system: a chime as each new warning or caution comes up.
        let p = &self.plane;
        let Some(h) = p.heli() else { return };
        let bits = if std::ptr::eq(p.spec, &aircraft::h145::SPEC) {
            aircraft::h145::cockpit::cas_bits(p)
        } else if std::ptr::eq(p.spec, &aircraft::uh1::SPEC) {
            // (the Huey has lights and the low rotor speed horn, no chimes)
            0
        } else {
            // (another helicopter: its warnings from the rotorcraft model's own)
            let w = &h.warn;
            (w.low_nr as u32) | (w.high_nr as u32) << 1 | (w.mast as u32) << 2 | (w.eng_out as u32) << 8 | (w.over_power as u32) << 9
        };
        let (prev, brake) = self.heli_cas;
        let new = bits & !prev;
        if new & 0xff != 0 {
            events.push(audio::Event::Chime(true));
        } else if new & 0xff00 != 0 {
            events.push(audio::Event::Chime(false));
        }
        if h.rotor_brake != brake {
            events.push(audio::Event::Clunk(if h.rotor_brake { 0.7 } else { 0.5 }));
        }
        self.heli_cas = (bits, h.rotor_brake);
    }
}
