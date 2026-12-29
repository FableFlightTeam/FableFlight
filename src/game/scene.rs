//! What the renderer is handed about the aircraft and the sky: instruments, its own lights, the sun and moon, the cockpit's (the A350's too) and the NAV receivers' uniforms.

use crate::*;

impl Game {
    /// Readings for the cockpit instruments and the state of the lights (see plane.wgsl).
    pub(crate) fn instruments(&self, agl: f64) -> [[f32; 4]; 6] {
        let p = &self.plane;
        let (_, lon, _) = geo::pos_to_lla(p.pos);
        let local = (self.utc + lon.to_degrees() / 15.0).rem_euclid(24.0) * 3600.0;
        let t = self.time;
        let strobe = { let s = t.rem_euclid(1.3); if s < 0.045 || (s > 0.16 && s < 0.2) { 1.0 } else { 0.0 } };
        let beacon = (1.0 - ((t * 1.1).rem_euclid(1.0) - 0.15).abs() * 7.0).max(0.0);
        let (mut g, card) = self.gauges.readings(p);
        // (The navigation lights, beacon and strobes run off the bus.)
        let (lit, pw) = if p.sys.powered() { (1000.0, 1.0) } else { (0.0, 0.0) };
        // (The Archer's NAV LIGHT and STROB LIGHT rockers switch its own:
        // `Plane::switches`; and its landing lights have a switch too.)
        // (The H145's POS and ACOL switches likewise: the same bits.)
        let archer = matches!(p.spec.id, 17 | 18 | 19);
        let lit = if archer && p.switches & 2 == 0 { 0.0 } else { lit };
        let strobe = if archer && p.switches & 4 == 0 { 0.0 } else { strobe };
        g[0][1] += self.radios.alt_error_ft(self.wx.qnh) as f32;
        if matches!(p.spec.id, 9 | 12 | 13 | 15 | 18 | 19) && p.sys.powered() {
            // The G650's (and the A350's, the A320's, the A380's and the H145's AHRS) attitude and heading come from its inertial reference
            // units, not the vacuum gyro and DG the gauges model: the aircraft's
            // own, as soon as the bus is powered (the IRS alignment is not simulated).
            let (e, n, u) = geo::enu(p.pos);
            let (f, r, up) = (p.forward(), p.right(), p.up());
            g[1][0] = f.dot(u).clamp(-1.0, 1.0).asin().to_degrees() as f32;
            g[1][1] = (-r.dot(u)).atan2(up.dot(u)).to_degrees() as f32;
            g[0][3] = f.dot(e).atan2(f.dot(n)).to_degrees().rem_euclid(360.0) as f32;
        }
        if self.spec.is_jet() {
            // The glass cockpit's engine and air data (b747/deck747.wgsl).
            let (_, _, h) = geo::pos_to_lla(p.pos);
            let mach = p.mach();
            let oat = plane::atmosphere(h).0 - 273.15;
            let tat = oat + (oat + 273.15) * 0.2 * mach * mach;
            let x = ((p.n1 - 0.2) / 0.82).clamp(0.0, 1.2);
            let running = if p.running { (p.n1 / 0.15).clamp(0.0, 1.0) } else { 0.0 };
            // (The Hornet's two F404s: hotter and thirstier for their size, 4.9 t of fuel inside.
            // The Phantom's J79 turbojets: about 250 C idling, 650 C at military power.
            // The Raptor's F119s are taken to run like the Hornet's.
            // Concorde's Olympus 593 turbojets: about 350 C idling, 750 C flat out.
            // The Blackbird's J58s: about 400 C idling, 795 C at military power and in afterburner.
            // The B-2's F118s are taken to run like the G650's BR725s (an estimate).
            // The G650's BR725s show ITT: taken as about 440 C idling and 870 C at take-off
            // power, an estimate (no published figures found).
            // The A350's Trent XWB-84s: taken as about 420 C idling and 850 C
            // at take-off power, an estimate (the EWD shows EGT without a scale);
            // the A320neo's LEAP-1A26s as about 450 C and 870 C, likewise.
            // The A380's Trent 970s show trimmed TGT, red line 900 C (take-off, 5 min; 850 C
            // maximum continuous: EASA TCDS E.012): taken as about 480 C idling and 820 C at
            // TOGA at sea level, ISA [est: no published running figures found].)
            let (idle_t, rise) = match self.spec.id { 2 | 4 => (400.0, 380.0), 3 => (250.0, 330.0), 6 => (350.0, 400.0), 7 => (80.0, 740.0), 9 | 14 => (440.0, 430.0), 12 => (420.0, 430.0), 13 => (450.0, 420.0), 15 => (480.0, 350.0), _ => (440.0, 200.0) };
            let egt = oat + (idle_t - oat + rise * x.powf(1.4)) * running;
            // (The C-130's T56s show turbine inlet temperature: taken as about 560 C at
            // low-speed ground idle rising to about 1,010 C at take-off power, the
            // T56-A-15's commonly quoted normal limit (TO 1C-130H-1 not seen) [est].)
            let egt = match &self.spec.engine {
                aircraft::Engine::Fan(f) if self.spec.turboprop_shp().is_some() => oat + (560.0 - oat + 450.0 * ((p.n1 - f.idle) / (1.0 - f.idle)).clamp(0.0, 1.1)) * running,
                // (The X-15's XLR99 has no turbine to measure: its slot carries
                // the chamber pressure, psi, 600 at full thrust and in step
                // with it, as its panel's CHAMBER PRESSURE dial shows.)
                aircraft::Engine::Motor(_) => 600.0 * p.power * p.burner,
                _ => egt,
            };
            // Fuel flow per engine (kg/h) and the fuel on board (kg), from the engines' burn.
            let n_eng = match &self.spec.engine { aircraft::Engine::Fan(f) => f.n as f64, _ => 1.0 };
            let ff = p.fuel_flow * 3600.0 / n_eng;
            let fuel = p.fuel;
            let _ = x;
            let u = p.pos.normalize();
            let gs = (p.vel - u * p.vel.dot(u)).length() * 1.94384;
            // (The Phantom shows neither: its accelerometer and angle of attack
            // indicator read the load factor and AOA units there instead; units
            // = 5.5 + 0.95 x alpha in degrees, an estimate putting 19.2 units
            // on-speed near 14 degrees and 30 at the stall.)
            let (gs, tat) = if self.spec.id == 3 { (p.g_load, 5.5 + 0.95 * p.alpha.to_degrees()) } else { (gs, tat) };
            return [
                g[0],
                g[1],
                [p.n1 as f32, egt as f32, ff as f32, fuel as f32],
                // (The C-130 has no Machmeter: its elevator trim tab indicator reads the pitch trim from that slot.)
                [if self.spec.id == 11 { p.trim as f32 } else { mach as f32 }, gs as f32, (agl * 3.28084) as f32, tat as f32],
                [p.throttle as f32, local as f32, p.gear as f32, p.flap_deg() as f32],
                [lit + card.rem_euclid(360.0), strobe * pw, beacon as f32 * pw, if (if matches!(self.spec.id, 0 | 9 | 10 | 15) { p.landing_lights } else { p.gear_down }) && p.sys.powered() { 1.0 } else { 0.0 }],
            ];
        }
        // Row 5's first slot carries the nav lights (on above 1000) and the compass card.
        [
            g[0],
            g[1],
            g[2],
            g[3],
            [g[4][0], local as f32, p.gear as f32, p.flap_deg() as f32],
            [lit + card.rem_euclid(360.0), strobe * pw, beacon as f32 * pw, if (if matches!(self.spec.id, 0 | 10 | 17 | 18 | 19) { p.landing_lights } else { p.gear_down }) && p.sys.powered() { 1.0 } else { 0.0 }],
        ]
    }

    /// The cockpit's lights for plane.wgsl (`DrawObj::cabin` and `dome`): the
    /// panel and instrument lighting and the dome light, each 0..1 as switched
    /// and powered by the bus, and whether the sunlight bounces round the
    /// cockpit (with the ambient occlusion setting); the dome light's place in
    /// the body frame, under its lens where the cockpit has one, else a little
    /// under the roof on the centreline, behind the pilots' heads, with its reach;
    /// and where the panel ahead glows from.
    pub(crate) fn cabin_lights(&self) -> ([f32; 4], [f32; 4], [f32; 4]) {
        let p = &self.plane;
        let pw = if p.sys.powered() { 1.0 } else { 0.0 };
        let eye = self.spec.eye;
        let big = self.spec.span > 30.0;
        let back = if big { 0.55 } else { 0.22 };
        let (top, _, _) = (self.spec.fuse)(eye.z + back);
        let y = (top - if big { 0.12 } else { 0.07 }).clamp(eye.y + 0.12, eye.y + 0.9);
        // (from its lens, where the cockpit has one: a little under it)
        let at = self.lamps.iter().find(|l| l.id == airframe::lamp::DOME as u32).map_or(glam::Vec3::new(0.0, y, eye.z + back), |l| l.at - glam::Vec3::Y * 0.03);
        let reach = if big { 5.0 } else { 2.6 };
        // The panel in front of the pilot, whose displays light them: more of
        // it screens in the jets' glass cockpits than in the dials of the light aircraft.
        let (ahead, below) = if big { (0.85, 0.32) } else { (0.66, 0.24) };
        let screens = if self.spec.is_jet() || self.spec.rotor.is_some() { 1.0 } else { 0.45 };
        ([p.panel_lights as u8 as f32 * pw, p.dome_light as u8 as f32 * pw, 1.0, self.gfx_eff.ao as u8 as f32], [at.x, at.y, at.z, reach], [eye.x, eye.y - below, eye.z - ahead, screens * pw])
    }

    /// The flown aircraft's outside lights: a glow sprite on each lens
    /// (lights.wgsl, as the traffic has), and the landing lights' beams
    /// (Globals `spot`, common.wgsl `spot_light`). `p5` is the lights' state
    /// (instruments row 5: nav on, strobe, beacon, landing).
    pub(crate) fn own_lights(&self, base: &Mat4, pose: &[Mat4], p5: [f32; 4], g: &mut render::Globals, out: &mut Vec<airfield::Light>) {
        use airfield::{L_GREEN, L_RED, L_STROBE, L_WHITE};
        use airframe::lamp;
        let dm = &self.plane.dmg;
        let big = self.spec.span > 30.0;
        let nav = if p5[0] >= 999.0 { 1.0 } else { 0.0 };
        let mut beam: [(Vec3, f32); 2] = [(Vec3::ZERO, 0.0); 2];
        let mut beam_dir = Vec3::ZERO;
        let bend = self.plane.wing_bend();
        // (the 172RG's landing lights are in its nose cap, not out on a wing)
        let off = if self.spec.id == 0 { -1.0 } else { 0.5 };
        let mid = {
            let xs: Vec<f32> = self.lamps.iter().filter(|l| l.id == lamp::LANDING as u32 && l.at.x.abs() > off).map(|l| l.at.x).collect();
            xs.iter().sum::<f32>() / xs.len().max(1) as f32
        };
        for l in &self.lamps {
            // (the dome light shines inside: cabin_lights)
            if l.id == lamp::DOME as u32 {
                continue;
            }
            let p = &self.model.pieces[l.piece];
            if dm.hidden(p) || !dm.tears_for(p).iter().all(|t| t.keeps(l.at)) {
                continue;
            }
            let m = *base * pose[l.piece];
            // (a wingtip light rides on the bent wing, as plane.wgsl bends it)
            let mut b = pose[l.piece].transform_point3(l.at);
            b.y += b.x * b.x * match p.group {
                airframe::G_LWING => bend[0],
                airframe::G_RWING => bend[1],
                _ => 0.0,
            };
            let at = base.transform_point3(b);
            let fwd = m.transform_vector3(Vec3::NEG_Z).normalize();
            let right = m.transform_vector3(Vec3::X).normalize();
            // The navigation lights show only in their sectors: red ahead and
            // out to the left, green to the right, white behind; each fades
            // out a little past 90 degrees from the middle of its sector, so
            // all show from above and below (lights.wgsl).
            let (inten, col, dir, spread) = match l.id as f32 {
                lamp::NAV_RED => (40.0 * nav, L_RED, (fwd - right).normalize(), -0.35),
                lamp::NAV_GREEN => (40.0 * nav, L_GREEN, (fwd + right).normalize(), -0.35),
                lamp::TAIL => (25.0 * nav, L_WHITE, -fwd, -0.35),
                lamp::STROBE => (1600.0 * p5[1], L_STROBE, Vec3::ZERO, 0.0),
                lamp::BEACON => (160.0 * p5[2], L_RED, Vec3::ZERO, 0.0),
                _ => (if big { 6000.0 } else { 3000.0 } * p5[3], L_WHITE, fwd, 0.86),
            };
            if l.id == lamp::LANDING as u32 && p5[3] > 0.0 && l.at.x.abs() > off {
                let k = (l.at.x > mid) as usize;
                beam[k].0 += at;
                beam[k].1 += 1.0;
                beam_dir = fwd;
            }
            if inten > 0.0 && out.len() < render::MAX_DYN_LIGHTS {
                out.push(airfield::Light { pos: at.into(), inten, dir: dir.into(), spread, col: [col[0], col[1], col[2], 3], fx: [0, 0, 255, 1] });
            }
        }
        // The beams: aimed a little below the aircraft's axis, as they are
        // set to light the runway ahead in the flare; per side about 3e5 cd
        // on an airliner, 1e5 on a light aircraft (Globals units: cd / 1e4 /
        // pi), times 60: MOON_E is far brighter than the real moon, and the
        // beams graze the runway, so true-to-life ones would hardly show
        // against moonlit pavement.
        if beam_dir != Vec3::ZERO {
            let up = (*base * pose[0]).transform_vector3(Vec3::Y).normalize();
            let dir = (beam_dir - up * 0.11).normalize();
            let per_side = if big { 3.0e5 } else { 1.0e5 } / 1.0e4 / std::f32::consts::PI * 60.0;
            let n = beam.iter().filter(|b| b.1 > 0.0).count() as f32;
            for (i, b) in beam.iter().enumerate() {
                if b.1 > 0.0 {
                    let at = b.0 / b.1;
                    g.spot[i] = [at.x, at.y, at.z, per_side * 2.0 / n];
                }
            }
            g.spot[2] = [dir.x, dir.y, dir.z, 14f32.to_radians().cos()];
        }
    }

    pub(crate) fn sun_dir(&self) -> DVec3 {
        let decl = (-23.44f64).to_radians() * (std::f64::consts::TAU * (self.doy + 10.0) / 365.25).cos();
        let lon = (-15.0 * (self.utc - 12.0)).to_radians();
        DVec3::new(decl.cos() * lon.cos(), decl.cos() * lon.sin(), decl.sin())
    }

    /// Frost and the valley mist (morning.rs) for the shaders: Globals
    /// `morning`, and the map of the valleys round the camera while there is
    /// mist. Off with the World details setting, like the farming year.
    pub(crate) fn morning_globals(&mut self, g: &mut render::Globals, cam: DVec3, agl: f64, in_menu: bool) {
        let on = !in_menu && self.details_level() != graphics::Level::Off;
        let m = if on {
            let (lat, lon, alt) = geo::pos_to_lla(cam);
            let ground = alt - agl;
            let env = morning::Env {
                lat: lat.to_degrees(),
                lon: lon.to_degrees(),
                doy: self.doy,
                utc: self.utc,
                ground,
                wind: self.wx.wind,
                clouds: self.wx.clouds as f64,
                alto: self.wx.alto as f64,
                deck: self.wx.deck as f64,
                rain: self.wx.rain as f64,
                // (the live weather's surface temperature, carried in its freezing level)
                temp: self.wx.freezing.map(|f| (f - ground) * snow::LAPSE),
                humidity: self.wx.humidity.map(|h| h as f64),
            };
            morning::morning(&env)
        } else {
            morning::Morning::default()
        };
        let misty = m.mist > 0.001;
        let world = &self.world;
        let ground = |la: f64, lo: f64| world.terrain_ground(la, lo).map(|g| (g.h, g.water));
        self.mist_map.step(cam, agl, misty, &ground);
        g.morning = [m.frost_sun as f32, m.frost_shade as f32, (m.mist * morning::SIGMA) as f32, m.mist_depth as f32];
        if misty {
            self.mist_map.globals(cam, g);
        }
    }

    /// Whether snow lies on flat ground at `p` (for snow spray vs dirt dust).
    pub(crate) fn snowy_at(&self, p: DVec3) -> bool {
        match self.snow {
            snow::Mode::Off => false,
            snow::Mode::Always => true,
            snow::Mode::Auto => {
                let (la, _, alt) = geo::pos_to_lla(p);
                let Some(base) = snow::snow_line(self.snow, la.to_degrees(), self.doy, self.wx.freezing) else { return false };
                let line = self.snowmap.snow_line_at(p, base, self.doy);
                snow::cover(alt, 1.0, 0.0, line) > 0.35
            }
        }
    }

    /// Direction to the moon: the sun's ecliptic longitude advanced by the
    /// moon's elongation, carried into the same Earth-fixed frame as the sun.
    pub(crate) fn moon_dir(&self) -> (DVec3, f64) {
        use std::f64::consts::{FRAC_PI_2, TAU};
        let eps = 23.44f64.to_radians();
        let radec = |lam: f64| ((eps.cos() * lam.sin()).atan2(lam.cos()), (eps.sin() * lam.sin()).asin());
        let lam_s = TAU * (self.doy + 10.0) / 365.25 - FRAC_PI_2;
        let elong = TAU * self.wx.moon_age / 29.530588;
        let (ra_s, _) = radec(lam_s);
        let (ra_m, dec_m) = radec(lam_s + elong);
        let lon = (-15.0 * (self.utc - 12.0)).to_radians() + ra_m - ra_s;
        let lit = 0.5 * (1.0 - elong.cos());
        (DVec3::new(dec_m.cos() * lon.cos(), dec_m.cos() * lon.sin(), dec_m.sin()), lit)
    }

    pub(crate) fn cockpit_globals(&self, agl: f64) -> [[f32; 4]; 22] {
        let p = &self.plane;
        let (lat, lon, h) = geo::pos_to_lla(p.pos);
        let (east, north, up) = geo::enu(p.pos);
        let gs = (p.vel - up * p.vel.dot(up)).length() * 1.94384;
        let hdg = p.forward().dot(east).atan2(p.forward().dot(north));
        let mut data = [[0.0; 4]; 22];
        data[0] = [(self.radios.setting(self.wx.qnh) * 0.029529983 * 100.0) as f32,
            (plane::pressure_alt(h) * 3.28084 / 100.0) as f32,
            gs as f32, (p.spec.fuel_kg / 0.72 / 3.785 / 2.0) as f32];
        let adf = self.radios.adf.as_ref().and_then(|s| nav::adf_bearing(s, p.pos, hdg.to_degrees())).filter(|_| p.sys.powered());
        data[1] = [self.radios.nav.as_ref().map(|s| s.freq_khz as f32 / 1000.0).unwrap_or(0.0),
            self.radios.adf.as_ref().map(|s| s.freq_khz as f32).unwrap_or(0.0), adf.unwrap_or(0.0) as f32, if adf.is_some() { 1.0 } else { 0.0 }];
        data[2] = [self.gauges.cylinder_head_f(), p.trim_gauge() as f32, if p.sys.powered() { 1.0 } else { 0.0 }, p.engine_hours as f32];
        let plot = |pos: DVec3| { let v = pos - p.pos; [v.dot(east) as f32 / 18520.0, v.dot(north) as f32 / 18520.0, 1.0, 0.0] };
        if let Some(st) = &self.radios.nav { data[3] = plot(st.pos()); }
        // (row 3's last slot: the fuel flow in US gal/h, for the Bonanza's gauge)
        data[3][3] = (p.fuel_flow * 3600.0 / 0.72 / 3.785) as f32;
        for (dst, (st, _)) in data[4..8].iter_mut().zip(nav::near(lat.to_degrees(), lon.to_degrees(), 18520.0, nav::Kind::Vor).iter().take(4)) { *dst = plot(st.pos()); }
        // Rows 8-11: what the glass cockpits show of the autopilot and the
        // systems (common.wgsl `Globals::cockpit`, deck650.wgsl).
        {
            use autopilot::{Lat, Vert};
            let ap = &self.ap;
            let bit = |b: bool, v: u32| if b { v } else { 0 };
            let bits = bit(ap.on, 1) | bit(ap.at, 2)
                | match ap.lat { Lat::Roll => 0, Lat::Hdg => 4, Lat::Nav | Lat::Gps => 8, Lat::Apr => 16 }
                | match ap.vert { Vert::Pitch => 0, Vert::Alt => 32, Vert::Vs => 64, Vert::Gs => 128 }
                | bit(ap.nav_cap, 256) | bit(ap.gs_cap, 512) | bit(ap.alt_cap, 1024) | bit(ap.slow, 2048) | bit(ap.fast, 4096);
            data[8] = [bits as f32, ap.hdg.rem_euclid(360.0) as f32, (ap.alt * 3.28084) as f32, (ap.spd * 1.943_84) as f32];
            data[9] = [(ap.vs * 196.85) as f32, p.trim.to_degrees() as f32, p.speedbrake as f32, p.spoilers as f32];
            let flags = bit(p.running, 1) | bit(p.starter_on, 2) | bit(p.ignition, 4) | bit(p.sys.powered(), 8) | bit(p.on_ground, 16) | bit(p.parking_brake, 32);
            data[10] = [p.reverser as f32, flags as f32, p.toe_brake[0].max(p.toe_brake[1]) as f32, (p.alpha / p.stall_alpha().max(0.01)) as f32];
            // The cabin: held near the field's height on the ground and low,
            // scheduled to about 4,850 ft at 51,000 ft (an estimate, not the
            // real pressurisation schedule). The speed trend: the along-path
            // acceleration (the accelerometers' specific force less gravity)
            // carried 6 s ahead.
            let alt_ft = h * 3.28084;
            let agl_ft = agl * 3.28084;
            let k = ((agl_ft - 500.0) / 3000.0).clamp(0.0, 1.0);
            let cabin = alt_ft + (alt_ft * 0.095 - alt_ft).min(0.0) * k;
            let air = p.vel - p.wind;
            let acc = p.rot * p.sf - up * 9.81;
            let trend = if air.length() > 1.0 { acc.dot(air.normalize()) * 6.0 * 1.943_84 } else { 0.0 };
            data[11] = [p.sys.elec.volts as f32, p.sys.elec.amps as f32, cabin as f32, trend as f32];
        }
        if matches!(p.spec.id, 12 | 13) {
            self.a350_globals(&mut data, agl);
        }
        if p.spec.id == 15 {
            // (The A380's VLS and flap lever / slats, in slots only the piston gauges read.)
            aircraft::a380::deck::globals(p, &mut data);
        }
        if p.spec.id == 18 {
            // The H145's Helionix displays (deck145.wgsl): rows 12-21.
            aircraft::h145::cockpit::globals(p, agl, &mut data);
        }
        if p.spec.id == 19 {
            // The Huey's instruments (deckuh1.wgsl): rows 12-16.
            let local = (self.utc + lon.to_degrees() / 15.0).rem_euclid(24.0) * 3600.0;
            aircraft::uh1::cockpit::globals(p, self.gauges.readings(p).0[3][0], local, &mut data);
        }
        if p.spec.id == 17 {
            // The Archer's fuel pressure gauge (psi): the engine-driven pump
            // while the engine turns, the electric one with FUEL PUMP on and
            // the bus alive (nominal figures: the handbook gives only the
            // gauge's 0.5 to 8 psi green arc).
            let pump = p.switches & 1 != 0 && p.sys.powered();
            let none = p.fuel <= 0.0 || p.fuel_selector == plane::FuelSelector::Off;
            data[12][0] = if none { 0.0 } else if p.running { if pump { 5.5 } else { 4.5 } } else if pump { 4.0 } else { 0.0 };
        }
        data
    }

    /// Rows 12-21 of the cockpit globals: what the A350's displays show
    /// past the other glass cockpits (deck350.wgsl's header lists them).
    /// Speeds in knots indicated, angles in degrees.
    pub(crate) fn a350_globals(&self, data: &mut [[f32; 4]; 22], agl: f64) {
        use autopilot::{Lat, Vert};
        let p = &self.plane;
        let s = p.spec;
        let kt = 1.943_84;
        let (_, _, h) = geo::pos_to_lla(p.pos);
        let (east, north, up) = geo::enu(p.pos);
        let ias = p.ias();
        let mach = p.mach().max(0.01);
        // The speed scale's bands (Airbus: VLS 1.23 VS1g; α-prot and α-max
        // where the normal law has them, a350::LAW v_prot, v_max; VMAX the
        // lowest of VMO, MMO, VFE and, gear not up, VLE 250 kt). At 1 g: the
        // real ones come from the angle of attack and rise in a turn.
        let vs1g = p.stall_ias_at(p.flaps);
        let law = s.law();
        let (kp, km) = law.map(|l| (l.v_prot, l.v_max)).unwrap_or((1.12, 1.04));
        let mut vmax = s.vne.min(if s.mmo > 0.0 { ias * s.mmo / mach } else { 1e9 });
        if p.flaps > 0.01 || p.slats > 0.01 {
            vmax = vmax.min(p.vfe());
        }
        if p.gear > 0.01 {
            // (VLE)
            vmax = vmax.min(if s.id == 13 { 280.0 } else { 250.0 } / kt);
        }
        data[12] = [(1.23 * vs1g * kt) as f32, (kp * vs1g * kt) as f32, (km * vs1g * kt) as f32, (vmax * kt) as f32];
        // The flap configuration (0, 1, 1+F, 2, 3, FULL as 0-5; 10 more while
        // the surfaces run), its characteristic speed (estimates: green dot
        // 1.42 VS1g clean, S 1.22 VS1g clean, F 1.20 VS1g in 1+F) and the
        // next configuration's VFE.
        let conf = match p.airbus_conf() { Some("1") => 1, Some("1+F") => 2, Some("2") => 3, Some("3") => 4, Some("FULL") => 5, _ => 0 };
        let moving = (p.flaps - p.flap_target()).abs() > 0.01 || (p.slats - if p.flap_set > 0 { 1.0 } else { 0.0 }).abs() > 0.01;
        let one_f = law.and_then(|l| l.auto_flap.as_ref()).map(|a| a.flaps).unwrap_or(0.4);
        let (cs, ck) = match conf {
            0 => (1.42 * p.stall_ias_at(0.0), 1.0),
            1 | 2 => (1.22 * p.stall_ias_at(0.0), 2.0),
            3 | 4 => (1.20 * p.stall_ias_at(one_f), 3.0),
            _ => (0.0, 0.0),
        };
        let vfe_next = s.vfe.get(p.flap_set as usize + 1).copied().filter(|v| *v < 1e8).unwrap_or(0.0);
        let air = p.airspeed();
        let tas = air.length();
        let fpa = if tas > 5.0 { (p.vel.dot(up) / p.vel.length().max(1.0)).clamp(-1.0, 1.0).asin().to_degrees() } else { 0.0 };
        data[13] = [(cs * kt) as f32, ck, (vfe_next * kt) as f32, fpa as f32];
        // The flight director: what the autopilot asks for, less what it has.
        let st = autopilot::State::of(p);
        let fd_on = self.ap.on && (self.ap.lat != Lat::Roll || self.ap.vert != Vert::Pitch);
        data[14] = [(self.ap.fd[0] - st.pitch).to_degrees() as f32, (self.ap.fd[1] - st.bank).to_degrees() as f32, if fd_on { 1.0 } else { 0.0 }, (tas * kt) as f32];
        // The wind (from, degrees true; knots), NAV 1's DME (NM; -1 none),
        // the flight time (s since lift-off; -1 not yet flown).
        let w = p.wind - up * p.wind.dot(up);
        let wind_from = (-w.dot(east)).atan2(-w.dot(north)).to_degrees().rem_euclid(360.0);
        let navst = self.radios.nav.as_ref().filter(|_| p.sys.powered());
        let dme = navst.map(|st| (st.pos() - p.pos).length() / 1852.0).unwrap_or(-1.0);
        if !p.on_ground && ias * kt > 60.0 && self.flt_t0.get() < 0.0 {
            self.flt_t0.set(self.time);
        } else if p.on_ground && ias * kt < 30.0 {
            self.flt_t0.set(-1.0);
        }
        let flt = if self.flt_t0.get() < 0.0 { -1.0 } else { self.time - self.flt_t0.get() };
        data[15] = [wind_from as f32, (w.length() * kt) as f32, dme as f32, flt as f32];
        // Thrust: THR, the thrust as a percentage of what TOGA gives here
        // (the sim's one engine state for both); the thrust limit (TOGA on
        // the ground and with the levers forward, else CLB, taken as 89 %:
        // an estimate, no FADEC rating model).
        let thr = match &s.engine {
            aircraft::Engine::Fan(fe) => {
                let full = plane::Plane::fan_thrust(fe, 1.0, tas, h).max(1.0);
                plane::Plane::fan_thrust(fe, p.n1, tas, h) / full
            }
            _ => p.throttle,
        };
        let toga = p.on_ground || p.throttle > 0.97;
        let utc = (self.utc * 3600.0).rem_euclid(86400.0);
        data[16] = [utc as f32, (thr * 100.0) as f32, if toga { 100.0 } else { 89.0 }, if toga { 1.0 } else { 2.0 }];
        // The SD's page, chosen by the flight phase as the ECAM does (the ECP
        // keys are decorative): 0 DOOR, 1 ENG, 2 WHEEL, 3 F/CTL, 4 CRUISE.
        let stick = p.stick;
        let page = if p.on_ground {
            if !p.running && !p.starter_on {
                0.0
            } else if p.starter_on || !p.running || p.throttle > 0.7 {
                1.0
            } else if stick.x.abs().max(stick.z.abs()) > 0.3 {
                3.0
            } else {
                2.0
            }
        } else if p.gear > 0.01 {
            2.0
        } else if p.flaps > 0.01 || p.slats > 0.01 || agl * 3.28084 < 1500.0 {
            1.0
        } else {
            4.0
        };
        data[17] = [page, conf as f32 + if moving { 10.0 } else { 0.0 }, p.slats as f32, p.flaps as f32];
        // Fuel used since the engines were started.
        if !p.running || self.fu_ref.get() < 0.0 {
            self.fu_ref.set(p.fuel);
        }
        data[18] = [p.mass() as f32, (p.cg() * 100.0) as f32, (self.fu_ref.get() - p.fuel).max(0.0) as f32, p.canopy as f32];
        let trk = if st.gs > 5.0 { st.trk } else { st.hdg };
        data[19] = [stick.x as f32, stick.z as f32, stick.y as f32, trk as f32];
        // NAV 1: an ILS's course (-1 for a VOR), its frequency (MHz; 0 for a
        // runway's ILS, tuned by name); the ND's range (NM, from the EFIS
        // range selector; ZOOM drawn as 5 NM, the airport map not being modelled).
        let (course, freq) = navst.map(|st| (if st.kind == nav::Kind::Ils { st.course } else { -1.0 }, st.freq_khz as f64 / 1000.0)).unwrap_or((-1.0, 0.0));
        data[20] = [course as f32, freq as f32, if navst.is_some() { 1.0 } else { 0.0 }, ND_RANGES[p.nd_range.min(7) as usize]];
        // N2 and N3 (the Trent XWB is a three-spool engine): not simulated,
        // taken from N1 (an estimate: about 55 % and 66 % at idle, 95 % and
        // 98 % at take-off thrust, spooling with N1 in a start).
        let (n2, n3) = match &s.engine {
            aircraft::Engine::Fan(fe) => {
                let x = ((p.n1 - fe.idle) / (1.0 - fe.idle)).clamp(0.0, 1.1);
                let sp = (p.n1 / fe.idle.max(0.05)).min(1.0);
                ((0.55 + 0.40 * x) * sp, (0.66 + 0.32 * x) * sp)
            }
            _ => (0.0, 0.0),
        };
        data[21] = [(p.throttle * 100.0) as f32, (n2 * 100.0) as f32, (n3 * 100.0) as f32, 0.0];
    }

    /// (-1, -1) where Settings › Camera turns looking around the other way in this view.
    pub(crate) fn look_signs(&self) -> (f64, f64) {
        let (ix, iy) = if self.cam_mode == 1 {
            (self.invert_look_cockpit, self.invert_look_cockpit)
        } else {
            (self.invert_look_outside_x, self.invert_look_outside_y)
        };
        (if ix { -1.0 } else { 1.0 }, if iy { -1.0 } else { 1.0 })
    }

    /// NAV 1 as the cockpit's course deviation indicators show it (Globals::nav).
    pub(crate) fn nav_globals(&self) -> [f32; 4] {
        let obs = self.radios.obs as f32;
        let Some(st) = self.radios.nav.as_ref().filter(|_| self.plane.sys.powered()) else {
            return [0.0, 0.0, obs, 0.0];
        };
        let r = nav::nav_reading(st, self.radios.obs, self.plane.pos);
        if !r.live {
            return [0.0, 0.0, obs, 0.0];
        }
        let mut flags = 1.0;
        match r.to {
            Some(true) => flags += 2.0,
            Some(false) => flags += 4.0,
            None => {}
        }
        if r.gs.is_some() {
            flags += 8.0;
        }
        [r.cdi as f32, r.gs.unwrap_or(0.0) as f32, obs, flags]
    }

    /// The gusts drawn on the ground and water (Globals::gust, common.wgsl
    /// `gust_band`): the aircraft's own gust field (gust.rs), so a gust seen
    /// rolling across a field or a lake is the one it then flies into. The
    /// field drifts with the wind where the aircraft is; while it is well
    /// above the ground, the drawn field slips back to the surface wind's
    /// pace (`gust_slip`), and once it comes down low that slip eases out over
    /// half a minute, leaving the two the same. `delta` is how far the camera
    /// moved since the last frame, `dt` the simulated time step.
    pub(crate) fn gust_globals(&mut self, in_menu: bool, cam: DVec3, delta: DVec3, dt: f64) -> [[f32; 4]; render::GUST_G] {
        let mut g = [[0f32; 4]; render::GUST_G];
        if in_menu || !self.gfx_eff.gusts {
            return g;
        }
        let up = cam.normalize();
        // The wind over the grass and the water, 10 m up.
        let w = self.wx.steady(cam, 10.0);
        let w = w - up * w.dot(up);
        let speed = w.length();
        let along = if speed > 0.05 {
            w / speed
        } else {
            let (e, _, _) = geo::enu(cam);
            e
        };
        let across = up.cross(along);
        if dt > 0.0 {
            let (la, lo, h) = geo::pos_to_lla(self.plane.pos);
            let agl = h - self.world.ground(la, lo).map_or(0.0, |g| g.h);
            let high = smoothstep(100.0, 400.0, agl);
            self.gust_slip += (w - self.plane.wind) * (dt * high);
            self.gust_slip *= (-dt * (1.0 - high) / 20.0).exp();
            // The crops' small waves ride the air just over them, slower than the wind 10 m up.
            let moved = if delta.length() < 5000.0 { delta } else { DVec3::ZERO } - w * (0.7 * dt);
            let r = self.gust_roll + DVec2::new(moved.dot(along), moved.dot(across));
            self.gust_roll = DVec2::new(r.x.rem_euclid(GUST_WRAP), r.y.rem_euclid(GUST_WRAP));
        }
        // The eddies near the ground are smaller than aloft; within that, the
        // length scale the aircraft is flying in sets which bands show most.
        let len = self.plane.air.len_h.clamp(80.0, 500.0);
        self.plane.gusts.visible(cam, self.gust_slip, along, len, &mut g[3..]);
        g[0] = [along.x as f32, along.y as f32, along.z as f32, 1.0];
        g[1] = [speed as f32, self.wx.gusts as f32, 0.0, 0.0];
        g[2] = [self.gust_roll.x as f32, self.gust_roll.y as f32, 0.0, 0.0];
        g
    }
}

/// Where the crops' small waves wrap (m): a whole number of the noise's
/// periods along and across the wind (terrain.wgsl `gust_ground`, GUST_WRAP).
const GUST_WRAP: f64 = 6144.0;
