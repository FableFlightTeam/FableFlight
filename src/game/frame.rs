//! One frame: the simulation stepped, the world updated, the scene drawn.

use crate::*;

impl Game {
    pub(crate) fn frame(&mut self) {
        self.sync_mouse_capture();
        self.keep_settings(false);
        self.random_failures();
        if let Some(err) = self.r.take_gpu_error() {
            eprintln!("GPU error: {err}");
            self.status = format!("GPU error: {err}");
            self.status_until = self.real + 15.0;
        }
        if self.r.is_device_lost() {
            eprintln!("GPU device lost; exiting cleanly.");
            self.quit_why = "gpu device lost";
            self.quit = true;
            return;
        }
        // In VR the headset sets the pace: wait for its next frame here, before
        // the simulation, and step to the time that frame will be shown.
        self.r.set_vr_prefs(&self.vr.prefs);
        let xr_dt = self.r.xr_wait();
        self.vr_focus_pause();
        let now = Instant::now();
        crate::gputime::cpu_begin();
        let raw_dt = (now - self.last).as_secs_f64();
        let mut dt_real = xr_dt.unwrap_or(raw_dt).min(0.25);
        if self.fps_log.0 {
            let l = &mut self.fps_log;
            l.2 += 1;
            l.3 = l.3.max(raw_dt);
            let el = (now - l.1).as_secs_f64();
            if el >= 1.0 {
                let n = l.2 as f64;
                let st = std::mem::take(&mut self.r.stats);
                // frames shown, generated ones too, while frame generation runs.
                let shown = self.r.fg.as_ref().map(|f| f.presents()).map(|p| {
                    let d = p.saturating_sub(self.shown_at);
                    self.shown_at = p;
                    format!(" | shown {:.1} fps", d as f64 / el)
                });
                let gpu = self.r.frame_gpu_ms().unwrap_or(0.0);
                let (rw, rh) = self.r.render_size();
                let vram = self.r.vram().map(|(u, b)| format!(" | vram {} / {} MB", u >> 20, b >> 20)).unwrap_or_default();
                log::info!("{:.1} fps avg ({:.1} ms), slowest frame {:.1} ms | game {:.1}  wait-gpu {:.1}  encode {:.1}  submit {:.1} ms | gpu {gpu:.1} ms at {rw}x{rh}{}{vram}", n / el, el / n * 1000.0, l.3 * 1000.0, st[0] / n * 1000.0, st[1] / n * 1000.0, st[2] / n * 1000.0, st[3] / n * 1000.0, shown.unwrap_or_default());
                static VRAM_REPORT: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var("FABLE_VRAM_REPORT").is_ok_and(|v| v == "1"));
                if *VRAM_REPORT {
                    if let Some(r) = self.r.vram_report() {
                        log::info!("vram: {r}");
                    }
                }
                (l.1, l.2, l.3) = (now, 0, 0.0);
                // GPU memory in use (cargo build --features mem-stats).
                #[cfg(feature = "mem-stats")]
                {
                    let c = self.r.device.get_internal_counters().hal;
                    let mb = |v: isize| v as f64 / (1 << 20) as f64;
                    let ((nt, bt), (nb, bb)) = self.world.gpu_usage();
                    log::info!("gpu memory: buffers {:.0} MB ({}), textures {:.0} MB ({}) | terrain {nt} tiles {:.0} MB, buildings {nb} tiles {:.0} MB", mb(c.buffer_memory.read()), c.buffers.read(), mb(c.texture_memory.read()), c.textures.read(), mb(bt as isize), mb(bb as isize));
                }
            }
        }
        if self.record.is_some() {
            // Frozen for a few wall-clock seconds so the city streams in first.
            dt_real = if self.rec_t0.elapsed().as_secs_f64() < 8.0 { 0.0 } else { 1.0 / REC_FPS };
        }
        // a video of a trainer flight: fixed steps, held while the scenery comes in (approachvideo.rs)
        if let Some(d) = self.video_dt(raw_dt) {
            dt_real = d;
        }
        self.last = now;
        self.real += dt_real;
        self.frame += 1;
        if self.frame > 1 && let Some(b) = &mut self.bench {
            let size = (self.r.config.width, self.r.config.height);
            if b.frame(raw_dt, &self.r.gpu.name, size, &self.gfx) {
                self.quit_why = "graphics test done";
                self.quit = true;
            }
        }
        self.pump_mcp();
        if self.record.is_none() {
            self.fps += (1.0 / raw_dt.max(1e-4) - self.fps) * 0.05;
        }
        // dynamic quality: judged on flying frames only (not menus, pauses or recordings)
        if self.gfx.dynamic && self.mode == Mode::Fly && !self.paused && self.record.is_none() && (self.bench.is_none() || self.dyn_cli) {
            let hz = self.window.current_monitor().and_then(|m| m.refresh_rate_millihertz()).map(|m| m as f32 / 1000.0);
            let target = dynamic::target_ms(&self.gfx, if self.gfx.vsync || self.gfx.dyn_fps == 0 { hz } else { None });
            // (vsync or a frame limit at the target holds frames back, hiding any room)
            let paced = self.gfx.vsync || (self.gfx.fps_cap > 0 && (1000.0 / self.gfx.fps_cap as f32 - target).abs() < 0.01);
            // In VR the headset's frame time is the budget and its runtime holds the frames
            // back; the GPU clock times the first eye's work, a little over half of both.
            let (target, paced) = match self.r.xr_period().filter(|_| self.r.xr_active()) {
                Some(p) => ((p * 1000.0 * 0.5) as f32, true),
                None => (target, paced),
            };
            // frame generation shows each drawn frame twice, so half as many are drawn.
            let target = if self.r.fg.is_some() { target * 2.0 } else { target };
            self.dynq.update(raw_dt as f32, self.r.frame_gpu_ms(), target, paced);
        }

        // Results of background lookups.
        if let Some(rx) = &self.goto_rx {
            if let Ok(res) = rx.try_recv() {
                self.goto_rx = None;
                match res {
                    Some((lat, lon, elev, name)) if self.mode == Mode::Menu => {
                        self.menu.look_at(lat, lon, 45_000.0);
                        self.menu.pick = Some((lat, lon));
                        self.menu.pick_name = name;
                        let _ = elev;
                    }
                    Some((lat, lon, elev, name)) => {
                        let local = (self.utc + geo::pos_to_lla(self.plane.pos).1.to_degrees() / 15.0).rem_euclid(24.0);
                        self.utc = (local - lon / 15.0).rem_euclid(24.0);
                        self.respawn(lat.to_radians(), lon.to_radians(), elev + 450.0, 0.0);
                        self.status = name;
                    }
                    None => {
                        self.status = t!("game.place_not_found").into();
                        self.menu.pick_name = t!("game.place_not_found").into();
                    }
                }
                self.status_until = self.real + 8.0;
            }
        }
        if let Some(rx) = &self.name_rx {
            if let Ok(name) = rx.try_recv() {
                self.menu.pick_name = name;
                self.name_rx = None;
            }
        }
        if let Some(rx) = &self.start_rx {
            if let Ok((lat, lon, elev)) = rx.try_recv() {
                self.start_rx = None;
                self.utc = (self.menu.hour - lon / 15.0).rem_euclid(24.0);
                self.respawn(lat.to_radians(), lon.to_radians(), elev + self.menu.start_agl, self.heading);
                self.status = self.menu.pick_name.clone();
                self.status_until = self.real + 10.0;
                self.loading = Some(Loading::new(self.real));
                self.mode = Mode::Fly;
                self.menu.starting = false;
            }
        }
        if let Some(rx) = &self.airport_rx {
            if let Ok((idx, g, rw, appr, keep)) = rx.try_recv() {
                self.airport_rx = None;
                self.airport_ready(idx, g, rw, appr, keep);
            }
        }
        if let Some((idx, rw, appr)) = self.pending_airport.take() {
            self.start_airport(idx, rw, appr, false);
        }
        if let Some(i) = self.pending_challenge.take() {
            self.start_challenge(i);
        }
        if let Some(m) = self.pending_mission.take() {
            self.start_mission(m);
        }
        if let Some(s) = self.pending_trainer.take() {
            self.start_approach(s);
        }
        self.recon_starts();
        // Released once the ground under the wheels is there in full detail.
        if let Some((lat, lon, until)) = self.hold_spot {
            let fine = self.world.ground_zoom(lat, lon).is_some_and(|z| z >= self.world.max_zoom.min(16));
            let ground = self.world.ground(lat, lon).map(|g| g.h);
            // (or on the roof it was saved on, once that building is there)
            let on = ground.and_then(|g| crate::flightsave::stand_on(self.hold_roof, g, self.world.building(lat, lon).map(|b| b.top)));
            if (fine && self.real > until - 28.0 && (on.is_some() || self.hold_roof.is_none())) || self.real > until {
                if let Some(h) = on.or(ground) {
                    let up = self.plane.pos.normalize();
                    self.plane.pos = up * (geo::R + h + self.plane.stand_height());
                }
                self.hold_roof = None;
                self.plane.hold = false;
                self.plane.t = 2.0;
                self.hold_spot = None;
            }
        }
        if let Some(t) = self.menu_go {
            if self.real > t && self.mode == Mode::Menu && !self.menu.starting {
                // a start already chosen, by --airport or --planner, is kept.
                if self.menu.pick.is_none() {
                    self.pick(self.menu.lat, self.menu.lon);
                }
                self.begin();
                self.menu_go = None;
            }
        }
        let in_menu = self.mode == Mode::Menu;

        if self.radial_at.is_some_and(|t| self.real >= t && self.mode == Mode::Fly) {
            self.flight_menu_key();
            self.radial_at = None;
        }
        if let Some((page, sec, t)) = self.pause_at {
            if self.real >= t && self.mode == Mode::Fly {
                if page.is_info() {
                    (self.info_open, self.info_page) = (true, page);
                } else {
                    self.set_pause_menu(true);
                    self.pause_page = page;
                    if let Some(s) = sec {
                        self.settings_sec = s;
                    }
                }
                self.pause_at = None;
            }
        }
        if !in_menu {
            self.update_loading();
        }
        let loading = self.loading.as_ref().is_some_and(|l| l.done.is_none());
        // the approach trainer's briefing, paused, once its flight is loaded.
        if !loading && !in_menu && self.trainer.as_ref().is_some_and(|s| s.brief_pending) {
            if let Some(s) = self.trainer.as_mut() {
                s.brief_pending = false;
            }
            self.set_pause_menu(true);
            self.pause_page = menu::Page::Briefing;
        }
        let scale = if self.paused || in_menu || self.pause_open || self.real < self.hold || loading { 0.0 } else { 1.0 };
        // time acceleration under the autopilot: the whole sim moves on faster, the physics in the same steps.
        let rate = self.sim_rate();
        let dt = dt_real * scale * rate;
        self.time += dt;
        if !in_menu && dt > 0.0 && self.replay.is_none() {
            self.mission_step(dt);
            self.career_step(dt);
            self.coach_frame();
            self.trainer_trail();
            self.trainer_end_check();
            let (la, lo, _) = geo::pos_to_lla(self.plane.pos);
            self.ai.step(dt, (la.to_degrees(), lo.to_degrees()), &mut self.live);
            if !self.crashed {
                self.ground_step(dt);
            }
        }
        if !in_menu && !self.crashed && dt > 0.0 && self.replay.is_none() {
            self.rec.push(self.time, &self.plane);
            self.pilot_tick();
            self.atc_step(dt);
            self.ice_notes();
        }
        let mut glass_rain = 0.0f32;
        if !in_menu {
            // The clock runs at the panel's rate; past midnight the date turns over.
            let t = self.utc + dt * self.wx.time_rate / 3600.0;
            self.doy = (self.doy + (t / 24.0).floor()).rem_euclid(365.0);
            self.utc = t.rem_euclid(24.0);
            if self.wx.real_time {
                (self.utc, self.doy) = weather::real_clock();
                self.wx.time_rate = 1.0;
            }
            // The air the aircraft flies through, gusts and all.
            let (la, lo, h) = geo::pos_to_lla(self.plane.pos);
            let g = self.world.ground(la, lo);
            let gh = g.as_ref().map(|g| g.h);
            let agl = h - gh.unwrap_or(0.0);
            let water = g.map(|g| g.water).unwrap_or(false);
            self.wx.sun = self.sun_dir().dot(self.plane.pos.normalize());
            // Turbulence, thermals and storm drafts ride on top of the gusting wind.
            let mut air = self.wx.air(self.plane.pos, agl, self.time, water);
            // The ground's shape: ridge lift, lee waves, and the rotor under them.
            let world = &self.world;
            self.oro.update(&self.wx, self.plane.pos, self.time, |la, lo| world.ground(la, lo).map(|g| g.h));
            let oro = self.oro.at(&self.wx, self.plane.pos, agl);
            if oro.rotor > 0.0 {
                air.sigma_w = air.sigma_w.hypot(oro.rotor);
                air.sigma_h = air.sigma_h.hypot(oro.rotor);
                // (A rotor's eddies are a few hundred metres across.)
                let k = (oro.rotor / 2.0).min(1.0);
                air.len_w += (air.len_w.min(250.0) - air.len_w) * k;
                air.len_h += (air.len_h.min(250.0) - air.len_h) * k;
            }
            air.draft += oro.w;
            self.plane.air = air;
            self.plane.auto_trim = self.auto_trim;
            self.plane.wind = self.wx.at(self.plane.pos, agl, self.time) + self.plane.pos.normalize() * air.draft + air.gust;
            // The blast wind, the fireball's updraft and the afterwinds (nuke.rs).
            if !self.nukes.is_empty() {
                self.plane.wind += self.nukes.wind_at(self.plane.pos, self.time);
            }
            // The ground under it: rain (above the freezing level it falls as
            // snow, which lies rather than wets) and lying snow, for the tyres.
            if gh.is_some() && agl < 300.0 {
                let gp = self.plane.pos - self.plane.pos.normalize() * agl;
                let fz = match (self.snow, self.wx.freezing) {
                    (snow::Mode::Always, _) | (_, None) => snow::freezing_guess(self.snow, la.to_degrees(), self.doy),
                    (_, Some(f)) => f,
                };
                let falling = self.wx.rain_at(gp, 0.0, self.time);
                let lying = if self.snowy_at(gp) { 1.0 } else { 0.0 };
                let snowing = if self.snow == snow::Mode::Off { 0.0 } else { snow::snow_share(gh.unwrap_or(0.0), fz) };
                self.plane.ground_wx = gear::Cond { rain: falling * (1.0 - snowing), snow: lying };
                if self.plane.t < 0.5 {
                    // (starting out in the rain, the runway is already wet)
                    self.plane.water = gear::water_eq(self.plane.ground_wx.rain);
                }
            }
            // The rain on the windows: only under (or in) a cloud that rains, the
            // rain deck the slider sets or a storm cell.
            self.wx.step_deck(dt, self.plane.pos, gh);
            // The cloud layer keeps its height over the land round the aircraft.
            let regional = self.world.regional_ground(self.plane.pos);
            self.wx.step_ground(dt, self.plane.pos, regional);
            self.wx.rain = self.wx.rain_at(self.plane.pos, agl, self.time) as f32;
            self.wx.advance(dt, self.plane.pos);
            plane::set_air(self.wx.qnh, self.wx.isa_dev);
            // The wakes of the other aircraft about: airport traffic, live traffic and other players.
            if dt > 0.0 {
                let mut targets = self.live.targets();
                targets.extend(self.world.air_targets(self.plane.pos));
                let sources: Vec<wake::Source> = targets
                    .iter()
                    .filter(|t| t.pos.distance(self.plane.pos) < 20_000.0)
                    .map(|t| {
                        use std::hash::{Hash, Hasher};
                        let mut hsh = std::collections::hash_map::DefaultHasher::new();
                        t.key.hash(&mut hsh);
                        let ty = &airmodels::TYPES[(t.size as usize).min(airmodels::TYPES.len() - 1)];
                        wake::Source { id: hsh.finish(), pos: t.pos, vel: t.vel, span: ty.span as f64, mass: ty.mass as f64 }
                    })
                    .chain(self.mp_players.iter().filter(|r| r.pos.distance(self.plane.pos) < 20_000.0).map(|r| {
                        // Other players: their own aircraft's span and mass.
                        let spec = aircraft::nth(r.aircraft as usize);
                        wake::Source { id: 0x6d70_0000_0000_0000 ^ r.id as u64, pos: r.pos, vel: r.vel, span: spec.b, mass: spec.mass }
                    }))
                    .collect();
                let (wx, world) = (&self.wx, &self.world);
                self.wakes.sigma = air.sigma_w;
                // (Each node reads the ground under it once, as it is laid.)
                let ground_at = |p: DVec3| {
                    let (la, lo, _) = geo::pos_to_lla(p);
                    world.ground(la, lo).map(|g| g.h)
                };
                self.wakes.step(dt, self.time, &sources, |p, agl| wx.steady(p, agl), ground_at, h - agl, self.plane.pos);
                self.plane.wake = self.wakes.near(self.plane.pos, 150.0 + self.plane.spec.b, self.time);
            }
            // (Snow does not wet the glass or streak across it: only the liquid rain share does.)
            let fz = match (self.snow, self.wx.freezing) {
                (snow::Mode::Always, _) | (_, None) => snow::freezing_guess(self.snow, la.to_degrees(), self.doy),
                (_, Some(f)) => f,
            };
            glass_rain = self.wx.rain * (1.0 - snow::snow_share(h, fz) as f32);
            // the air as icing goes: in the cloud layer, in rain, and how cold.
            let (base, top) = (self.wx.layer_base() as f64, (self.wx.layer_base() + self.wx.cloud_depth) as f64);
            let layer = smoothstep(base - 120.0, base + 60.0, h) * (1.0 - smoothstep(top - 60.0, top + 120.0, h));
            let wet = (layer * (self.wx.clouds as f64).powf(1.5) + self.wx.rain as f64).min(1.0);
            self.plane.ice_env = icing::Env { oat_c: icing::oat_at(h, fz), wet, humidity: self.wx.humidity.map(f64::from).unwrap_or(0.45 + 0.5 * wet) };
            self.glass.step(dt, glass_rain, self.plane.ias() * 1.94384);
        }

        crate::gputime::cpu("sim.weather+controls");
        // Physics at a fixed step (none while the replay plays: it poses the aircraft instead).
        if self.replay.is_some() && !in_menu && !self.pause_open {
            self.replay_step(dt_real);
        }
        let c = self.controls(dt_real);
        let mut emit = Vec::new();
        let mut femit: Vec<(DVec3, render::Particle)> = Vec::new();
        let (mut scrape_n, mut steps) = (0usize, 0usize);
        if !self.crashed && !in_menu && self.replay.is_none() {
            // A flight starts with the first step of a new aircraft, and ends parked after landing.
            if self.flight.as_ref().is_some_and(|f| f.parked()) {
                self.end_flight(false);
            }
            if self.flight.is_none() {
                self.flight = Some(flightlog::Tracker::new(self.spec.name).case(self.recon_case()));
            }
            if let Some(a) = self.challenge.as_mut().filter(|a| !a.briefed && !self.menu.starting && self.airport_rx.is_none()) {
                a.briefed = true;
                let c = &challenge::ALL[a.idx];
                self.status = t!("challenge.brief", c.name(), c.airport, c.runway, c.conditions());
                self.status_until = self.real + 12.0;
            }
            let weapon_targets = if !self.missiles_ok() {
                Vec::new()
            } else {
                let mut t = self.live.targets();
                t.extend(self.world.air_targets(self.plane.pos));
                t
            };
            let h = 1.0 / 180.0;
            // (more steps a frame when time runs faster, never a longer step)
            let max_substeps = 45 * rate as usize;
            self.acc = (self.acc + dt).min(h * max_substeps as f64);
            // faster than real time the autopilot flies as it does at 1x: once every 60th of a second of
            // sim time, its controls held between, so it is as steady at 16x as at 1x.
            const AP_DT: f64 = 1.0 / 60.0;
            // (the approach trainer flies this way at any rate: a slow frame does not make it a slow pilot.
            // Its wait and held controls carry over from the last frame: starting each frame at zero
            // stepped it once too often a frame, 1.5 times too fast at 30 frames a second.)
            let trainer_ap = self.trainer_flying();
            let (mut cs, mut ap_due) = if trainer_ap { self.trainer_held(c) } else { (c, 0.0f64) };
            let stepped_ap = rate > 1.0 || trainer_ap;
            // (the pilot flying a trainer flight: it follows along, the same way)
            let following = self.trainer_following();
            while self.acc >= h && steps < max_substeps {
                self.acc -= h;
                if following {
                    self.approach_follow(h);
                }
                let mut imp = if stepped_ap {
                    ap_due -= h;
                    if ap_due <= 0.0 {
                        cs = c;
                        self.ap_drive(AP_DT, &mut cs);
                        ap_due += AP_DT;
                    }
                    self.plane.step(h, &cs, &self.world)
                } else {
                    self.plane.step(h, &c, &self.world)
                };
                // Into a wind turbine's tower or through its rotor: a crash,
                // as into a building.
                if imp.is_none() && self.mode == Mode::Fly && !self.crashed && (self.turbines.count() > 0 || self.power.counts().1 > 0) {
                    let p = self.plane.pos;
                    let wind = self.turbine_wind(p);
                    let from = p - self.plane.vel * h;
                    let r = (self.spec.span as f64 * 0.4).max(3.0);
                    if let Some(at) = self.turbines.hit(from, p, r, &wind).or_else(|| self.power.hit(from, p, r)) {
                        log::info!("flew into a wind turbine or a power line");
                        imp = Some(plane::Impact { pos: at, vel: self.plane.vel, water: false, ground_h: geo::pos_to_lla(at).2, building: None });
                    }
                }
                // Into one of FlightGear's models, the same way. (Not when taxiing:
                // a stand of ours may lie under a terminal of theirs.)
                if imp.is_none() && self.mode == Mode::Fly && !self.crashed && self.plane.vel.length() > 15.0
                    && let Some(at) = fgscenery::set().and_then(|s| s.hit(self.plane.pos, self.plane.rot, self.plane.vel * h, &self.spec.hard, &self.world))
                {
                    imp = Some(plane::Impact { pos: at, vel: self.plane.vel, water: false, ground_h: geo::pos_to_lla(at).2, building: None });
                }
                if self.flight.is_some() {
                    let s = self.log_sample();
                    let events = self.flight.as_mut().map(|f| f.step(s, h)).unwrap_or_default();
                    for ev in events {
                        self.flight_event(ev);
                    }
                }
                let powered = self.plane.sys.powered();
                // A bomber's bays: full in arcade mode, where its weapons work, else empty.
                if self.weapons.has_bombs() && self.weapons.stocked != Some(self.arcade) {
                    self.weapons.stock_bays(self.arcade);
                }
                if self.drop_at.is_some_and(|t| self.time >= t) {
                    self.drop_at = None;
                    if self.weapons.has_bombs() {
                        self.arcade = true;
                        self.weapons.stock_bays(true);
                        self.plane.canopy_open = true;
                        self.plane.canopy = 1.0;
                        self.weapons.armed = true;
                        self.weapons.request_fire();
                    }
                }
                if self.bomb_cam_at.is_some_and(|t| self.time >= t) && !self.weapons.bombs.is_empty() {
                    self.bomb_cam_at = None;
                    if self.bomb_cam.is_none() {
                        self.toggle_bomb_cam();
                    }
                }
                if !self.nuke_at.is_empty() {
                    let mut i = 0;
                    while i < self.nuke_at.len() {
                        if self.time >= self.nuke_at[i].0 {
                            let (_, km, brg_deg) = self.nuke_at.remove(i);
                            let (e, n, _) = geo::enu(self.plane.pos);
                            let brg = brg_deg.to_radians();
                            let horiz = e * brg.sin() + n * brg.cos();
                            let at_p = self.plane.pos + horiz * (km * 1000.0);
                            let (la, lo, _) = geo::pos_to_lla(at_p);
                            let (gh, water) = self.world.ground(la, lo).map_or((0.0, true), |g| (g.h, g.water));
                            let ground = geo::lla_to_pos(la, lo, gh);
                            let burst = geo::lla_to_pos(la, lo, gh + 160.0);
                            self.trigger_nuke(burst, ground, water, 1200.0, &mut femit);
                        } else {
                            i += 1;
                        }
                    }
                }
                for ev in self.weapons.step(h, &self.plane, &weapon_targets, &self.world, powered) {
                    self.weapon_event(ev, &mut femit);
                }
                // A bomber's launchers turn the model, its bombs weigh on it.
                self.plane.launcher = self.weapons.launcher_angles();
                self.plane.master_arm = self.weapons.armed;
                (self.plane.stores, self.plane.stores_at) = self.weapons.stores();
                self.gauges.update(h, &self.plane, self.time);
                steps += 1;
                scrape_n += self.plane.sparks.len();
                // Anything the aircraft ploughed through goes over in its direction of travel.
                if !self.plane.tree_hits.is_empty() {
                    let hits: Vec<_> = self.plane.tree_hits.drain(..).collect();
                    self.anchor_fx(hits[0].pos);
                    for t in hits {
                        self.destr.knock(&mut self.world, &self.r.queue, &t, self.plane.vel, 1.3, 0.0, 0.0);
                    }
                    if let Some(a) = &self.audio {
                        a.event(audio::Event::Crunch((self.plane.vel.length() / 50.0).clamp(0.4, 1.6) as f32));
                    }
                    self.vr_impact_shock = self.vr_impact_shock.max(0.75);
                }
                // Parts that came off: let go of them where the aircraft is now.
                if !self.plane.shed.is_empty() {
                    self.vr_impact_shock = self.vr_impact_shock.max(0.85);
                    self.anchor_fx(self.plane.pos);
                    let pose = self.plane.pose(&self.model.pieces);
                    let reqs: Vec<_> = self.plane.shed.drain(..).collect();
                    for req in &reqs {
                        self.sheds.spawn(req, &self.plane.dmg_prev, &self.model.pieces, &self.piece_mesh, &self.piece_cut, &pose, self.plane.model_pos(), self.plane.rot, self.plane.vel, &mut self.rng, &mut femit);
                    }
                }
                for n in self.plane.notes.drain(..) {
                    self.flash.push((n, self.real));
                    if let Some(a) = &self.audio {
                        a.event(audio::Event::Snap(1.0));
                    }
                }
                if !self.plane.splashes.is_empty() {
                    self.anchor_fx(self.plane.pos);
                    for (p, v) in self.plane.splashes.drain(..) {
                        if self.rng.f() < 0.25 {
                            let r = &mut self.rng;
                            femit.push((p, render::Particle { vel: (v.as_vec3() + r.dir() * 2.0).into(), life: r.range(1.0, 2.5), size0: r.range(0.15, 0.35), size1: r.range(0.5, 1.2), kind: crash::DROPS, drag: r.range(0.2, 0.8), seed: r.f(), alpha: r.range(0.3, 0.55), ..Default::default() }));
                        }
                    }
                }
                if !self.plane.snow_marks.is_empty() {
                    if self.snow != snow::Mode::Off {
                        for m in self.plane.snow_marks.drain(..) {
                            self.snowtrack.stamp(m);
                        }
                    } else {
                        self.plane.snow_marks.clear();
                    }
                }
                if !self.plane.dirt.is_empty() {
                    self.anchor_fx(self.plane.pos);
                    let up = self.plane.pos.normalize().as_vec3();
                    let field = self.world.airfield_near(self.plane.pos, 3_000.0);
                    let snowy = self.snowy_at(self.plane.pos);
                    for (p, v, amt) in self.plane.dirt.drain(..) {
                        // Paved runways throw up nothing; dirt, grass and fields do.
                        if field.is_some_and(|f| f.geo.on_runway(f.geo.local(p), 2.0).is_some_and(|ri| f.geo.runways[ri].paved)) {
                            continue;
                        }
                        let speed = v.length() as f32;
                        let n = amt * (speed / 8.0).clamp(0.3, 1.5) * 0.2;
                        let r = &mut self.rng;
                        let mut k = n;
                        while k > 0.0 && r.f() < k {
                            k -= 1.0;
                            let big = amt > 1.5;
                            let vel = v.as_vec3() * r.range(0.6, 1.2) + r.dir() * (1.0 + speed * 0.15) + up * r.range(0.5, 2.5);
                            let kind = if snowy && (!big || r.f() < 0.7) { crash::MIST } else { crash::DUST };
                            femit.push((p, render::Particle { vel: vel.into(), life: r.range(1.5, 4.0) * if big { 1.5 } else { 1.0 }, size0: r.range(0.3, 0.7), size1: r.range(2.0, 4.0) * if big { 1.6 } else { 1.0 }, kind, drag: 1.4, buoy: 0.15, seed: r.f(), alpha: r.range(0.45, 0.75), ..Default::default() }));
                        }
                    }
                }
                if !self.plane.smoke.is_empty() {
                    // Rubber smoke off sliding tyres, spray off a wet runway.
                    self.anchor_fx(self.plane.pos);
                    let up = self.plane.pos.normalize().as_vec3();
                    for (p, v, amt) in self.plane.smoke.drain(..) {
                        let r = &mut self.rng;
                        if r.f() < amt * 0.35 {
                            let vel = v.as_vec3() + r.dir() * 0.8 + up * r.range(0.2, 1.0);
                            femit.push((p, render::Particle { vel: vel.into(), life: r.range(1.2, 3.0), size0: r.range(0.2, 0.5), size1: r.range(1.5, 3.5), kind: crash::MIST, drag: 1.6, buoy: 0.1, seed: r.f(), alpha: r.range(0.3, 0.6), ..Default::default() }));
                        }
                    }
                }
                if !self.plane.sparks.is_empty() {
                    self.anchor_fx(self.plane.pos);
                    let up = self.plane.pos.normalize().as_vec3();
                    for (p, v) in self.plane.sparks.drain(..) {
                        if self.rng.f() < 0.3 {
                            let r = &mut self.rng;
                            femit.push((p, render::Particle { vel: (v.as_vec3() + r.dir() * 3.0 + up * 1.5).into(), life: r.range(0.3, 0.9), size0: 0.05, size1: 0.02, kind: crash::SPARK, drag: 0.6, seed: r.f(), alpha: 0.9, ..Default::default() }));
                        }
                    }
                }
                // The rotor's wash along the ground.
                self.rotor_wash(dt, &mut femit);
                // What breaking rotor blades, fans and engines throw about.
                if let Some(fx) = self.plane.heli_mut().map(|h| std::mem::take(&mut h.harm.fx)).filter(|f| !f.is_empty()) {
                    self.anchor_fx(self.plane.pos);
                    self.heli_fx(fx, &mut femit);
                }
                if let Some(mut imp) = imp {
                    self.r.clear_particles();
                    self.plane.heli_crash_rotor();
                    let tears = self.wreck_meshes();
                    // A house is no match for an airliner: it goes through
                    // it and on, slowed about as much as the house weighs.
                    let size = (self.spec.span / 5.5).max(1.0);
                    let heavy = size > 2.0;
                    // What it brings to a building: its kinetic energy.
                    let e_hit = 0.5 * self.spec.mass * imp.vel.length_squared();
                    let mut through = 0.0f32;
                    if let Some((tile, idx)) = imp.building.filter(|_| heavy) {
                        if let Some((base, top, area)) = self.world.footprint(tile, idx) {
                            let mb = area.max(25.0) as f64 * (top - base).max(3.0) * 120.0 * 0.3;
                            let keep = self.spec.mass / (self.spec.mass + mb);
                            if keep > 0.55 {
                                through = keep as f32;
                                // (the blast stays where the aircraft went up, up the
                                // side of the house; only a low hit is at street level)
                                let (la, lo, alt) = geo::pos_to_lla(imp.pos);
                                let g = self.world.ground(la, lo).map(|g| g.h).unwrap_or(base);
                                if alt - g < 6.0 {
                                    imp.ground_h = g;
                                }
                            }
                        }
                    }
                    let mut crash = Crash::new(&imp, &self.plane, &self.group_mesh, &self.model.groups, &self.group_pivots, &tears, through, self.rng.0 ^ self.frame, self.wx.steady(imp.pos, 40.0));
                    self.r.fluid.latest = None;
                    let (site, power) = (crash.site, crash.power);
                    self.fx_anchor = site;
                    let mut gone = 0.0;
                    // How far the blast reaches beyond a light aircraft's.
                    let reach = if heavy { size.powf(0.6) } else { 1.0 };
                    if let Some((tile, idx)) = imp.building {
                        // The building that was hit comes down, and any shed or small house right beside it.
                        let (la, lo, alt) = geo::pos_to_lla(site);
                        if let Some(g) = self.world.ground(la, lo) {
                            crash.set_lift(alt - g.h);
                        }
                        let d = &self.plane.dmg;
                        let hit = destruct::Hitter { right: self.plane.right(), up: self.plane.up(), span: d.wing, shape: &self.spec.hole, full: self.spec.span, stab: d.stab, fin: d.fin };
                        self.bring_down(tile, idx, imp.pos, imp.vel, e_hit, Some(hit), &mut femit);
                        // (next door only gets the blast and the flying pieces: a hundredth of it)
                        for (t, i) in self.world.buildings_near(site, 9.0 * (power * reach) as f64, if heavy { 700.0 } else { 160.0 }) {
                            self.bring_down(t, i, imp.pos, imp.vel * 0.3, e_hit * 0.01, None, &mut femit);
                        }
                    } else if !imp.water && !crash.gentle {
                        // Open ground: a bite is taken out of it (a big one
                        // where an airliner came down steeply).
                        let steep = (-imp.vel.dot(site.normalize()) / imp.vel.length().max(1.0)).clamp(0.0, 1.0) as f32;
                        let r = (3.0 + 5.0 * power) * (1.0 + (size.sqrt() - 1.0) * steep);
                        self.world.add_crater(site, r);
                        if self.snow != snow::Mode::Off {
                            let upw = site.normalize();
                            let tang = imp.vel - upw * imp.vel.dot(upw);
                            let along = tang.normalize_or_zero();
                            let skid_len = (r as f64 * (1.8 - 1.1 * steep as f64)).max(0.0);
                            self.snowtrack.stamp(snowtrack::Mark {
                                a: site - along * (r as f64 * 0.5),
                                b: site + along * skid_len,
                                radius: r * 1.35,
                                clear: 1.0,
                                berm: 1.0,
                                rough: 1.0,
                            });
                        }
                        self.destr.eject(site, r, imp.vel, &mut femit);
                        gone = r as f64;
                        for (t, i) in self.world.buildings_near(site, r as f64 + 4.0 * reach as f64, if heavy { 900.0 } else { 400.0 }) {
                            self.bring_down(t, i, imp.pos, imp.vel * 0.3, e_hit * 0.01, None, &mut femit);
                        }
                    }
                    if !imp.water && !crash.gentle {
                        // A fireball flattens the trees around; without one only those
                        // the wreck itself ploughs into go down.
                        let blast = if crash.ignited { 26.0 + 30.0 * power as f64 } else { 6.0 + 4.0 * power as f64 };
                        self.destr.blast_trees(&mut self.world, &self.r.queue, site, blast * reach as f64, gone, &mut femit);
                    }
                    self.crash = Some(crash);
                    self.crashed = true;
                    self.vr_cockpit.cancel_grabs();
                    self.vr_impact_shock = 1.0;
                    self.end_flight(true);
                    self.crash_real = self.real;
                    self.orbit = 0.0;
                    // Watch from back along the way it came in: that air is
                    // clear (it just flew through it), so the camera never
                    // starts inside the building or behind it.
                    {
                        let (e, n, u) = geo::enu(site);
                        let v = imp.vel - u * imp.vel.dot(u);
                        let back = if v.length() > 1.0 { -v.normalize() } else { -self.plane.forward() };
                        let a = back.dot(n).atan2(back.dot(e));
                        self.cam_ang = Some(a);
                        let dist = (70.0 + 34.0 * power as f64) * (self.crash.as_ref().map_or(1.0, |c| c.size) as f64).sqrt() + self.cam_dist;
                        let horiz = e * a.cos() + n * a.sin();
                        self.cam_pos = site + horiz * dist * 0.6 + u * (12.0 + dist * 0.15);
                        self.cam_look = site;
                    }
                    self.cam_clear_t = 0.0;
                    self.cam_rise = 0.0;
                    self.acc = 0.0;
                    break;
                }
            }
            if trainer_ap {
                self.trainer_hold(cs, ap_due);
            }
        }
        self.recon_watch(dt);
        crate::gputime::cpu("sim.flight_physics+weapons");
        if self.r.xr_active() && !in_menu {
            let shock = std::mem::take(&mut self.vr_impact_shock);
            let up_dir = self.plane.pos.normalize();
            let sink_rate = (-self.plane.vel.dot(up_dir)).max(0.0) as f32;
            let ground_speed = (self.plane.vel - up_dir * self.plane.vel.dot(up_dir)).length() as f32;
            let stall_a = self.plane.stall_alpha().max(0.08);
            let braking = if c.brake { 1.0 } else { c.brake_left.max(c.brake_right) as f32 };
            let fb = vr_cockpit::FlightFeedback {
                dt: dt_real,
                gust_speed: self.plane.gust.length() as f32,
                gust_rot: self.plane.gust_rot.length() as f32,
                sigma_w: self.plane.air.sigma_w as f32,
                sf: self.plane.sf.as_vec3(),
                stalled: self.plane.stalled,
                alpha_frac: (self.plane.alpha.abs() / stall_a) as f32,
                g_load: self.plane.g_load as f32,
                overspeed: self.plane.overspeed() as f32,
                ias: self.plane.ias() as f32,
                on_ground: self.plane.on_ground,
                ground_speed,
                sink_rate,
                burner: self.plane.burner as f32,
                running: self.plane.running,
                power: self.plane.power as f32,
                braking,
                damage_vibe: self.plane.dmg.vibe,
                impact_shock: shock,
            };
            for cmd in self.vr_cockpit.step_flight_haptics(fb).into_iter().flatten() {
                if cmd.amplitude <= 0.005 {
                    self.r.xr_stop_haptic(cmd.hand);
                } else {
                    self.r.xr_apply_haptic(cmd.hand, cmd.amplitude, cmd.frequency, cmd.duration_ns);
                }
            }
        }
        if dt > 0.0 && !self.kills.is_empty() {
            self.step_kills(dt, &mut femit);
        }
        if dt > 0.0 {
            self.destr.update(dt as f32, &self.world, &mut femit);
            // Buildings next door that heavy falling pieces went through.
            let hits: Vec<_> = self.destr.crush.drain(..).collect();
            for (t, i, p, v, e) in hits {
                self.bring_down(t, i, p, v * 0.4, e, None, &mut femit);
                self.destr.booms.push(0.5);
            }
            self.sheds.update(dt as f32, &self.world);
            if !self.sheds.snow_marks.is_empty() {
                if self.snow != snow::Mode::Off {
                    for m in self.sheds.snow_marks.drain(..) {
                        self.snowtrack.stamp(m);
                    }
                } else {
                    self.sheds.snow_marks.clear();
                }
            }
            // Birds (birds.rs): fly, dive out of the way, now and then strike.
            if !in_menu {
                crate::gputime::cpu("sim.destruction+birds");
                for s in self.step_birds(dt) {
                    self.bird_strike(s, &mut femit);
                }
                crate::gputime::cpu("birds.step");
                self.step_balloons(dt);
                self.step_turbines(dt);
            }
        }
        // (Paused too: the ferries keep to the clock, and the boats are placed.)
        if !in_menu {
            crate::gputime::cpu("sim.destruction+birds");
            self.step_boats(dt);
            crate::gputime::cpu("boats.step");
            self.step_trains(dt);
            crate::gputime::cpu("trains.step");
            self.step_airlife(dt, in_menu);
            crate::gputime::cpu("airlife.step");
            self.step_helis(dt, in_menu);
            crate::gputime::cpu("helis.step");
            self.step_details(dt_real);
            self.step_harvest(dt);
            crate::gputime::cpu("harvest.step");
        }
        crate::gputime::cpu("sim.destruction+birds");
        let booms: Vec<f32> = self.destr.booms.drain(..).collect();
        if !booms.is_empty() {
            let near = self.crash.as_ref().map(|cr| 1.0 / (1.0 + ((self.cam_pos - cr.site).length() as f32 / 400.0).powi(2))).unwrap_or(0.5);
            for b in booms {
                if let Some(a) = &self.audio {
                    a.boom(b * (0.4 + 0.6 * near));
                }
            }
        }
        // Smoke from a damaged engine: oil-white while it still runs, black once it has seized.
        let sm = self.plane.dmg.smoke;
        if sm > 0.0 && dt > 0.0 && !self.crashed && !in_menu {
            self.anchor_fx(self.plane.pos);
            self.smoke_acc += sm * 22.0 * dt as f32;
            let exhaust = self.plane.pos + self.plane.rot * self.plane.smoke_at();
            let up = self.plane.pos.normalize().as_vec3();
            let fwd = self.plane.forward().as_vec3();
            let pv = self.plane.vel.as_vec3();
            let black = self.plane.dmg.smoke_black;
            while self.smoke_acc >= 1.0 {
                self.smoke_acc -= 1.0;
                let r = &mut self.rng;
                femit.push((exhaust, render::Particle { vel: (pv * 0.3 - fwd * 2.0 + r.dir() * 1.5 + up * 0.5).into(), life: r.range(2.0, 4.5), size0: r.range(0.25, 0.5), size1: r.range(2.5, 5.0), temp: 0.05, kind: if black { crash::GAS } else { crash::MIST }, drag: 1.2, buoy: 0.8, seed: r.f(), alpha: r.range(0.25, 0.45) * sm.clamp(0.4, 1.0), ..Default::default() }));
            }
        }
        let mut fire = 0.0f32;
        let crash_snowy = self.crash.as_ref().is_some_and(|cr| !cr.water && self.snowy_at(cr.site));
        if let Some(cr) = self.crash.as_mut() {
            if dt > 0.0 {
                // Smoke leaving the top of the fire simulation carries on as particles.
                cr.top_out = match (&cr.domain, self.r.fluid.latest) {
                    (Some(dm), Some(st)) if st.out > 1e-3 => {
                        // Just outside the face it leaves through.
                        let f = st.out_c;
                        let edge = |v: f32| if v < 0.08 { -0.01 } else if v > 0.92 { 1.01 } else { v };
                        let fr = Vec3::new(edge(f.x), edge(f.y), if f.z > 0.92 { 1.01 } else { f.z });
                        let at = dm.at_frac(fr) - cr.site;
                        Some((at.as_vec3(), st.out * 1.8 / 110.0, 5.0))
                    }
                    _ => None,
                };
                cr.update(dt, &self.world, crash_snowy, &mut emit);
            }
            if !cr.snow_marks.is_empty() {
                if self.snow != snow::Mode::Off {
                    for m in cr.snow_marks.drain(..) {
                        self.snowtrack.stamp(m);
                    }
                } else {
                    cr.snow_marks.clear();
                }
            }
        }
        // What the wreckage ploughed through on its way comes down.
        let crushed: Vec<_> = self.crash.as_mut().map(|cr| cr.crush.drain(..).collect()).unwrap_or_default();
        for (t, i, p, v, e) in crushed {
            self.bring_down(t, i, p, v * 0.5, e, None, &mut femit);
            self.destr.booms.push(0.6);
            if let Some(a) = &self.audio {
                a.event(audio::Event::Crunch(1.4));
            }
        }
        if let Some(cr) = self.crash.as_mut() {
            if let Some(a) = &self.audio {
                let near = 1.0 / (1.0 + ((self.cam_pos - cr.site).length() as f32 / 250.0).powi(2));
                for p in &cr.booms {
                    a.boom(p * (0.35 + 0.65 * near));
                }
                for p in &cr.splashes {
                    a.event(audio::Event::Splash(p * (0.35 + 0.65 * near)));
                }
                let f = if cr.water { 0.0 } else { (cr.light().min(12.0) / 12.0) * near };
                fire = (f + self.destr.rumble.min(1.0) * near) * scale as f32;
            }
            cr.booms.clear();
            cr.splashes.clear();
        }
        for (pos, mut p) in femit {
            p.pos = (pos - self.fx_anchor).as_vec3().into();
            emit.push(p);
        }
        // Smoke and dust that would start inside the fire simulation's grid go
        // into the grid instead, where they can mix and flow with the rest.
        if let Some(cr) = self.crash.as_mut().filter(|_| dt > 0.0) {
            if let Some(dm) = &cr.domain {
                let off = (self.fx_anchor - cr.site).as_vec3();
                let mut conv = Vec::new();
                emit.retain(|p| {
                    let k = p.kind as i32;
                    let pos = Vec3::from(p.pos) + off;
                    if matches!(k, 0 | 2 | 7) && dm.contains(pos, 2.0) {
                        conv.push((pos, *p));
                        false
                    } else {
                        true
                    }
                });
                let keep = 48usize;
                let scale = (conv.len() as f32 / keep as f32).max(1.0);
                let step = scale.ceil() as usize;
                for (pos, p) in conv.iter().step_by(step.max(1)) {
                    let r = (p.size1 * 0.55).clamp(1.5, 7.0);
                    let amt = p.alpha * 1.2 / r * scale / dt as f32;
                    let k = p.kind as i32;
                    cr.fluid.push(fluid::FluidSrc {
                        pos: *pos,
                        radius: r,
                        vel: Vec3::from(p.vel),
                        radial: 1.0,
                        soot: if k == 0 { amt * 0.5 } else { 0.0 },
                        dust: if k == 0 { 0.0 } else { amt },
                        temp: if k == 0 { p.temp.min(1.2) } else { 0.0 },
                        vel_k: 2.5,
                        temp_k: 4.0,
                        ..Default::default()
                    });
                }
            }
        }
        if !emit.is_empty() {
            self.r.emit(&emit);
        }
        // Missiles leave a trail of smoke (and a little flame on the boost).
        if !in_menu && !self.weapons.missiles.is_empty() {
            let mut trail = Vec::new();
            for m in &self.weapons.missiles {
                let pos = (m.pos - self.fx_anchor).as_vec3();
                let back = (m.rot * DVec3::Z).as_vec3();
                let n = if m.burn > 0.0 { 2 } else { 1 };
                for _ in 0..n {
                    let r = &mut self.rng;
                    let drift = r.dir() * r.range(0.4, 1.6);
                    trail.push(render::Particle {
                        pos: pos.into(),
                        vel: (back * r.range(3.0, 8.0) + drift).into(),
                        life: r.range(1.2, 3.0),
                        size0: if m.burn > 0.0 { 0.18 } else { 0.28 },
                        size1: r.range(1.2, 3.2),
                        temp: if m.burn > 0.0 { 0.15 } else { 0.0 },
                        kind: crash::MIST,
                        drag: 1.0,
                        buoy: 0.4,
                        seed: r.f(),
                        alpha: 0.4,
                        ..Default::default()
                    });
                }
            }
            self.r.emit(&trail);
        }

        // ---- camera
        self.step_vr_menu(dt_real);
        self.apply_graphics();
        self.dyn_res();
        let size = self.window.inner_size();
        let (w, h) = (size.width.max(1) as f32, size.height.max(1) as f32);
        // the size the scene is drawn at (graphics settings: render resolution)
        let (rw, rh) = { let (a, b) = self.r.render_size(); (a as f32, b as f32) };
        // The nuclear shock's rumble shakes the view for a few seconds after it passes.
        if self.nukes.shake > 0.01 && !in_menu {
            self.plane.dmg.vibe = self.plane.dmg.vibe.max(self.nukes.shake);
        }
        let mut fov = 60f32.to_radians();
        let (mut cam, mut dir, mut upv);
        let mut xr_base: Option<vr::XrViewBase> = None;
        // a 360° video's view of the cube, from the pilot's eye (approachvideo.rs, video360.rs)
        // (kept in a crash too: the six views must come from the one place)
        let face_view = self.video_face().filter(|_| self.cam_mode == 1 && !in_menu);
        if !(self.cam_mode == 1 && !self.crashed && !in_menu) {
            self.head_live = false;
        }
        if in_menu {
            (cam, dir, upv) = if self.menu.screen.globe() {
                self.menu.update(dt_real);
                self.menu.camera()
            } else {
                // Off the globe (the main menu, the aircraft and settings
                // screens) the camera turns from the planet to space: level,
                // square to the sun, so neither the planet nor the sun is in
                // view and little but the stars is drawn.
                let (cam, down, _) = self.menu.camera();
                let up = -down;
                let side = up.cross(self.sun_dir());
                let dir = if side.length() > 0.2 { side.normalize() } else { geo::enu(cam).1 };
                (cam, dir, up)
            };
            // The globe's sun is where it is now (the terminator, the night
            // side's lights), unless the start time has been set by hand: then
            // that time at the chosen spot (or under the camera).
            let lon = self.menu.pick.map(|p| p.1).unwrap_or(self.menu.lon);
            if self.wx.real_time {
                // Real time: the start time is the time now at the chosen spot.
                let (utc, doy) = weather::real_clock();
                self.menu.hour = (utc + lon / 15.0).rem_euclid(24.0);
                (self.utc, self.doy) = (utc, doy);
            } else {
                if self.menu_time_seen.0.is_finite() && (self.menu.hour, self.doy) != self.menu_time_seen {
                    self.menu_time_set = true;
                }
                if self.menu_time_set {
                    self.utc = (self.menu.hour - lon / 15.0).rem_euclid(24.0);
                } else {
                    (self.utc, self.doy) = weather::real_clock();
                }
            }
            self.menu_time_seen = (self.menu.hour, self.doy);
            self.cam_pos = cam;
        } else if self.crashed && self.bomb_cam.is_none() && face_view.is_none() {
            let cr = self.crash.as_ref().unwrap();
            // After an impact up the side of a building, the wreck ends up in the street below.
            // While the fire burns up at the hole (6 s, see `Crash::set_lift`),
            // watch it there; then follow the wreck down to the street.
            let down = { let x = ((cr.time - 5.0) / 4.0).clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) };
            let street = cr.site - cr.up * (cr.lift * down as f64);
            let mut target = cr.debris.first().filter(|d| !d.sunk).map(|d| d.pos).unwrap_or(street) * 0.5 + street * 0.5 + cr.up * 6.0;
            // (an airliner's fireball is a few hundred metres across: further back)
            let mut dist = (70.0 + 34.0 * cr.power as f64) * (cr.size as f64).sqrt() + self.cam_dist;
            // (into the water there is no fireball to take in: once the
            // spray has come down, closer, to see the wreck afloat)
            if cr.water {
                let settle = ((cr.time - 4.0) / 8.0).clamp(0.0, 1.0);
                let k = settle * settle * (3.0 - 2.0 * settle);
                dist = (38.0 + 14.0 * cr.power as f64) * (cr.size as f64).sqrt() * (1.0 - 0.7 * k) + self.cam_dist * (1.0 - 0.5 * k);
            }
            let (mut centre, mut rise) = (street, 18.0 + dist * 0.24);
            // An airliner's wreck slides a long way: watch the middle of the
            // trail it leaves, and the fireball over it.
            if let Some(w) = cr.wreck_centre() {
                let w = w - cr.up * (w - street).dot(cr.up);
                if cr.water {
                    // Afloat: watch the wreck from low over the water as it
                    // drifts off from the splash.
                    target = w * 0.85 + street * 0.15 + cr.up * (1.5 * (cr.size as f64).sqrt());
                    centre = w * 0.8 + street * 0.2;
                    rise = (6.0 + dist * 0.18) * (cr.size as f64).sqrt().min(2.0);
                } else {
                    target = w * 0.6 + street * 0.4 + cr.up * (6.0 * (cr.size as f64).sqrt());
                    centre = w * 0.5 + street * 0.5;
                }
            }
            // A tower coming down: back off and watch all of it from the side.
            if let Some((mid, hgt)) = self.destr.focus().filter(|f| (f.0 - cr.site).length() < 800.0) {
                target = target * 0.25 + mid * 0.75;
                dist = dist.max(hgt * 1.2 + 60.0 + self.cam_dist);
                centre = mid;
                rise = dist * 0.1;
            }
            self.cam_look += (target - self.cam_look) * (dt_real * 3.0).min(1.0);
            self.orbit += dt_real * 0.1;
            let (e, n, u) = geo::enu(cr.site);
            let back = (self.cam_pos - centre).normalize_or_zero();
            // (an accident reconstruction's crash is watched from where the camera is, not circled)
            let orbit_rate = if self.r.xr_active() || self.recon.flight.is_some() { 0.0 } else { 0.12 };
            let mut a = self.cam_ang.unwrap_or_else(|| back.dot(n).atan2(back.dot(e))) + dt_real * orbit_rate;
            let horiz = |a: f64| e * a.cos() + n * a.sin();
            // Keep a clear view: swing round, or rise a little, to see past
            // whatever building stands in the way.
            if self.real - self.cam_clear_t > 0.25 {
                self.cam_clear_t = self.real;
                let look = centre + u * 6.0;
                let clear = |from: DVec3| {
                    !(0..18).any(|k| {
                        let p = from + (look - from) * (k as f64 / 20.0);
                        let (la, lo, h) = geo::pos_to_lla(p);
                        self.world.building(la, lo).is_some_and(|b| h < b.top + 3.0 && h > b.base - 2.0)
                            // (under the 3D tiles the buildings are the mesh, the ground's top)
                            || (self.world.photo().zone_r > 0.0 && self.world.ground(la, lo).is_some_and(|g| h < g.h + 2.0))
                    })
                };
                // Only move when the view is blocked, and then stay a while.
                if !clear(centre + horiz(a) * dist + u * (rise + dist * self.cam_rise)) && self.real > self.cam_hold {
                    let mut best = (0.0, 0.4);
                    'search: for off in [0.0, 0.35, -0.35, 0.7, -0.7, 1.05, -1.05, 1.4, -1.4, 1.75, -1.75, 2.1, -2.1] {
                        for k in [0.0, 0.15, 0.3] {
                            if clear(centre + horiz(a + off) * dist + u * (rise + dist * k)) {
                                best = (off, k);
                                break 'search;
                            }
                        }
                    }
                    a += best.0;
                    self.cam_rise = best.1;
                    self.cam_hold = self.real + 1.5;
                }
            }
            self.cam_ang = Some(a);
            let want = centre + horiz(a) * dist + u * (rise + dist * self.cam_rise);
            self.cam_pos += (want - self.cam_pos) * (dt_real * 1.2).min(1.0);
            cam = self.cam_pos;
            dir = (self.cam_look - cam).normalize();
            upv = u;
        } else if self.cam_mode == 1 {
            if !self.head_live {
                self.head.reset(self.cam_yaw, self.cam_pitch);
                self.head_live = true;
            }
            let up = self.plane.pos.normalize();
            let day = ((up.dot(self.sun_dir()) as f32 + 0.2) / 0.4).clamp(0.0, 1.0);
            // A rough engine or damage shakes the whole cabin.
            let vibe = self.plane.dmg.vibe.min(2.0) as f64;
            let mut jit = || self.rng.range(-1.0, 1.0) as f64 * vibe;
            let shake = DVec3::new(jit() * 0.006, jit() * 0.006, 0.0);
            let wob = DQuat::from_rotation_y(jit() * 0.004) * DQuat::from_rotation_x(jit() * 0.004);
            if self.r.xr_active() {
                // A shaking view in a headset is a quick way to feel sick: unless asked
                // for (Settings › VR), the roughness goes to the controllers only.
                let (shake, wob) = if self.vr.prefs.cockpit_shake { (shake, wob) } else { (DVec3::ZERO, DQuat::IDENTITY) };
                let (xr_pos, xr_rot) = self.r.xr_head_pose().unwrap_or((Vec3::ZERO, glam::Quat::IDENTITY));
                self.head.update_adapt(self.spec, dt_real, xr_rot.as_dquat(), self.vr.fov_v.to_radians(), 1.0, day);
                fov = self.vr.fov_v.to_radians();
                let seat_eye = self.vr_seat_eye().as_dvec3();
                let cockpit_rot = self.plane.rot * wob;
                let r = cockpit_rot * xr_rot.as_dquat();
                cam = self.plane.model_pos() + self.plane.rot * (seat_eye + shake + xr_pos.as_dvec3());
                dir = r * DVec3::NEG_Z;
                upv = r * DVec3::Y;
                xr_base = Some(vr::XrViewBase { cockpit_rot: cockpit_rot.as_quat(), head_pos: xr_pos });
            } else if let Some((face, face_fov)) = face_view {
                // A 360° video: a camera bolted to the airframe at the pilot's eye,
                // turned to one of the six views; no head movement, lean or shake
                // (the viewer turns their own head). The eye adapts as it would
                // looking ahead, the same for all six, so that they match.
                self.head.update_adapt(self.spec, dt_real, glam::DQuat::IDENTITY, face_fov, 1.0, day);
                fov = face_fov;
                cam = self.plane.model_pos() + self.plane.rot * self.spec.eye.as_dvec3();
                (dir, upv) = video360::view(self.plane.rot, face);
            } else {
                // a head tracker turns and moves the head on top of the look (headtrack.rs).
                let tr = headtrack::pose().unwrap_or_default();
                self.head.track = DVec3::new(tr.x.clamp(-0.3, 0.3), tr.y.clamp(-0.2, 0.2), tr.z.clamp(-0.3, 0.3));
                self.head.track_roll = tr.roll.clamp(-0.6, 0.6);
                if self.vr.enabled {
                    self.vr.update((self.cam_yaw, self.cam_pitch), dt_real);
                }
                let view = self.head.update(self.spec, dt_real, (self.cam_yaw + tr.yaw, (self.cam_pitch - tr.pitch).clamp(-1.4, 1.4)), self.cockpit_fov, self.plane.head, self.plane.rot, up, w / h, day);
                fov = if self.vr.enabled { self.vr.fov_v.to_radians() } else { view.fov.to_radians() };
                let r = self.plane.rot * wob * view.rot;
                cam = self.plane.model_pos() + self.plane.rot * (view.eye + shake);
                dir = r * DVec3::NEG_Z;
                upv = r * DVec3::Y;
            }
            self.cam_pos = cam;
        } else if self.cam_mode == settings::TAIL_VIEW {
            let at = self.plane.centre();
            let dist = self.cam_dist * if self.plane.stage > 0 { 0.5 } else { 1.0 };
            upv = self.plane.up();
            cam = at - self.plane.forward() * dist + upv * (0.25 * dist);
            dir = (at + self.plane.forward() * (0.25 * dist) - cam).normalize();
            self.cam_pos = cam;
            self.cam_dir = -self.plane.forward();
            self.cam_look = at;
        } else {
            let u = self.plane.pos.normalize();
            // (A rocket points at the sky: its chase camera stays level with it, on the side its back is to, and closes in on the ship once that flies alone.)
            let rocket = self.spec.rocket().is_some();
            let back = if rocket { self.plane.right().cross(u).normalize_or_zero() } else { -self.plane.forward() };
            self.cam_dir = (self.cam_dir + (back - self.cam_dir) * (dt_real * 3.5).min(1.0)).normalize();
            let flat = (self.cam_dir - u * self.cam_dir.dot(u)).normalize_or_zero();
            let tilt = self.cam_dir.dot(u).asin() * 0.6 + self.cam_pitch;
            let d = DQuat::from_axis_angle(u, self.cam_yaw) * (flat * tilt.cos() + u * tilt.sin());
            let vibe = self.plane.dmg.vibe.min(2.0) as f64;
            // (Offsets scale with the aircraft: the camera sits as far back for its size.)
            let sz = self.spec.cam_dist / 16.0;
            let at = self.plane.centre();
            let dist = self.cam_dist * if self.plane.stage > 0 { 0.5 } else { 1.0 };
            if still_mode() {
                // Aircraft-picker stills: fixed to the airframe, aimed at its
                // middle (yaw 0 behind it; pitch in radians, positive above it).
                let (sy, cy) = self.cam_yaw.sin_cos();
                let (sp, cp) = self.cam_pitch.sin_cos();
                cam = at + self.plane.rot * DVec3::new(sy * cp, sp, cy * cp) * self.cam_dist * sz;
                dir = (at - cam).normalize();
                upv = self.plane.up();
            } else {
                cam = at + d * dist + u * (1.5 * sz) + (self.plane.right() * self.rng.range(-1.0, 1.0) as f64 + u * self.rng.range(-1.0, 1.0) as f64) * (vibe * 0.03);
                dir = if rocket { (at - cam).normalize() } else { (self.plane.pos + u * (1.2 * sz) + self.plane.forward() * (6.0 * sz) - cam).normalize() };
                upv = if rocket { u } else { (u + self.plane.up() * 0.25).normalize() };
            }
            // (--cam-fixed: a camera standing by the aircraft's path.)
            if let Some(k) = self.cam_fixed.iter().position(|c| self.real >= c.t0 && self.real < c.t1) {
                if self.cam_fixed_at.is_none_or(|(i, _)| i != k) {
                    let c = self.cam_fixed[k];
                    let ahead = (self.plane.forward() - u * self.plane.forward().dot(u)).normalize_or_zero();
                    let right = ahead.cross(u);
                    self.cam_fixed_at = Some((k, self.plane.centre() + ahead * c.at[0] + right * c.at[1] + u * c.at[2]));
                }
                if let Some((_, p)) = self.cam_fixed_at {
                    cam = p;
                    dir = (self.plane.centre() - cam).normalize();
                    upv = cam.normalize();
                }
            }
            // (--balloon-view: looking at the nearest balloon instead.)
            if let Some([yaw, pitch, dist, h]) = self.balloon_view {
                if let Some(b) = self.balloons.list.iter().min_by(|a, b| a.p.distance(self.plane.pos).total_cmp(&b.p.distance(self.plane.pos))) {
                    let (e, n, u) = geo::enu(b.p);
                    let (y, p) = (yaw.to_radians(), pitch.to_radians());
                    let at = b.p + u * h;
                    cam = at + (e * y.sin() * p.cos() + n * y.cos() * p.cos() + u * p.sin()) * dist;
                    dir = (at - cam).normalize();
                    upv = u;
                }
            }
            // (--boat-view: looking at the nearest boat of a kind.)
            if let Some([kind, yaw, pitch, dist]) = self.boat_view {
                if let Some((p, f, len)) = self.boats.view_target(kind as i32, self.plane.pos) {
                    let u = p.normalize();
                    let r = f.cross(u).normalize();
                    let (y, pt) = (yaw.to_radians(), pitch.to_radians());
                    let at = p + u * (0.08 * len);
                    cam = at + (-f * y.cos() * pt.cos() + r * y.sin() * pt.cos() + u * pt.sin()) * dist;
                    dir = (at - cam).normalize();
                    upv = u;
                }
            }
            // (--airlife-view: looking at the nearest of a kind at the small airfields.)
            if let Some([kind, yaw, pitch, dist]) = self.airlife_view {
                if let Some((p, f, size)) = self.airlife.view_target(kind as i32, self.plane.pos) {
                    let u = p.normalize();
                    let f = (f - u * f.dot(u)).normalize_or(f);
                    let r = f.cross(u).normalize();
                    let (y, pt) = (yaw.to_radians(), pitch.to_radians());
                    let at = p + u * (0.15 * size);
                    cam = at + (f * y.cos() * pt.cos() + r * y.sin() * pt.cos() + u * pt.sin()) * dist;
                    dir = (at - cam).normalize();
                    upv = u;
                }
            }
            // (--heli-view: looking at the nearest emergency helicopter of a kind.)
            if let Some([kind, yaw, pitch, dist]) = self.heli_view {
                if let Some((p, f)) = self.helis.view_target(kind as i32, self.plane.pos) {
                    let u = p.normalize();
                    let f = (f - u * f.dot(u)).normalize_or(f);
                    let r = f.cross(u).normalize();
                    let (y, pt) = (yaw.to_radians(), pitch.to_radians());
                    cam = p + (f * y.cos() * pt.cos() + r * y.sin() * pt.cos() + u * pt.sin()) * dist;
                    dir = (p - cam).normalize();
                    upv = u;
                }
            }
            // (--train-view: looking at the nearest moving train of a kind.)
            if let Some([kind, yaw, pitch, dist]) = self.train_view {
                if let Some((p, f, _)) = self.trains.view_target(kind as i32, self.plane.pos) {
                    let u = p.normalize();
                    let r = f.cross(u).normalize();
                    let (y, pt) = (yaw.to_radians(), pitch.to_radians());
                    let at = p + u * 2.0;
                    cam = at + (f * y.cos() * pt.cos() + r * y.sin() * pt.cos() + u * pt.sin()) * dist;
                    dir = (at - cam).normalize();
                    upv = u;
                }
            }
            // (--bird-view: looking at the nearest flock doing something.)
            if let Some([kind, yaw, pitch, dist]) = self.bird_view {
                if let Some((p, f)) = self.birds.view_target(kind as i32, self.plane.pos) {
                    let u = p.normalize();
                    let f = (f - u * f.dot(u)).normalize_or(u.any_orthonormal_vector());
                    let r = f.cross(u).normalize();
                    let (y, pt) = (yaw.to_radians(), pitch.to_radians());
                    cam = p + (-f * y.cos() * pt.cos() + r * y.sin() * pt.cos() + u * pt.sin()) * dist;
                    dir = (p - cam).normalize();
                    upv = u;
                }
            }
            // (--detail-view: looking at the nearest lighthouse, stadium, signalled junction.)
            if let Some((c, d, u)) = self.detail_view_target() {
                (cam, dir, upv) = (c, d, u);
            }
            // (--ramp-view: looking at the nearest ramp vehicle of a kind.)
            if let Some((c, d, u)) = self.ramp_view_target() {
                (cam, dir, upv) = (c, d, u);
            }
            // (C while a bomb falls: following it down, then watching it go off.)
            if let Some((c, d, u)) = self.bomb_camera(dt_real) {
                (cam, dir, upv) = (c, d, u);
            }
            self.cam_pos = cam;
            self.cam_look = self.plane.pos;
        }
        if self.r.xr_active() && xr_base.is_none() {
            // Outside views keep the horizon level and follow the heading only
            // (Settings › VR): a view pitched and rolled by the camera rather
            // than the head is the surest way to motion sickness. (Not the globe.)
            let level = (self.crashed || self.vr.prefs.level_outside) && !in_menu;
            let upw = if level { cam.normalize() } else { upv };
            let f = if level {
                let horiz = dir - upw * dir.dot(upw);
                if horiz.length_squared() > 1e-6 { horiz.normalize().as_vec3() } else { dir.as_vec3().normalize_or_zero() }
            } else {
                dir.as_vec3().normalize_or_zero()
            };
            let right = f.cross(upw.as_vec3()).normalize_or_zero();
            let up_o = right.cross(f).normalize_or_zero();
            let cockpit_rot = glam::Quat::from_mat3(&glam::Mat3::from_cols(right, up_o, -f));
            xr_base = Some(vr::XrViewBase { cockpit_rot, head_pos: Vec3::ZERO });
        }
        // The comfort vignette closes in while the view turns without the head turning it.
        let vr_vignette = match xr_base {
            Some(b) if self.r.xr_active() && !in_menu => self.vr.vignette_step(b.cockpit_rot, dt_real),
            _ => self.vr.vignette_step(glam::Quat::IDENTITY, 0.0),
        };
        crate::gputime::cpu("audio+camera+misc");
        // Never let the camera sink into the ground.
        let (clat, clon, calt) = geo::pos_to_lla(cam);
        let ground = self.world.ground(clat, clon).map(|g| g.h);
        let cam = match ground {
            Some(g) if calt < g + 1.5 => cam + cam.normalize() * (g + 1.5 - calt),
            _ => cam,
        };
        let calt = geo::pos_to_lla(cam).2;
        let agl = calt - ground.unwrap_or(0.0);
        // Storms around the camera: the rain falling there, the lightning.
        let mut cam_fz = 1.0e6f32;
        if in_menu {
            self.cam_rain = 0.0;
            self.cam_hail = 0.0;
            (self.cam_snow, self.cam_blow) = (0.0, 0.0);
        } else {
            self.cam_rain = self.wx.rain_at(cam, agl, self.time) as f32;
            self.cam_hail = if self.cam_rain > 0.0 { storm::local(&self.wx, cam, agl, self.time).hail as f32 } else { 0.0 };
            let world = &self.world;
            let gnd = |p: DVec3| {
                let (la, lo, _) = geo::pos_to_lla(p);
                world.ground(la, lo).map(|g| g.h).unwrap_or(0.0)
            };
            self.lightning.step(dt, self.time, &self.wx, self.plane.pos, cam, &gnd);
            self.rain_field.step(dt, cam, self.wx.at(cam, agl, self.time));
            self.snow_field.step_fall(dt, cam, self.wx.at(cam, agl, self.time), storm::FLAKE_FALL);
            // Snow (snow.rs): what falls is snow above the melting layer under
            // the freezing level (from the real weather, else the season's);
            // where it reaches the ground fresh snow settles; the wind lifts
            // lying snow into a blizzard.
            let (lat_d, gh) = (clat.to_degrees(), ground.unwrap_or(0.0));
            let fz = match (self.snow, self.wx.freezing) {
                (snow::Mode::Always, _) | (_, None) => snow::freezing_guess(self.snow, lat_d, self.doy),
                (_, Some(f)) => f,
            };
            cam_fz = if self.snow == snow::Mode::Off { 1.0e6 } else { fz as f32 };
            self.cam_snow = if self.snow == snow::Mode::Off { 0.0 } else { snow::snow_share(calt, fz) as f32 };
            let at_ground = self.wx.rain_at(geo::lla_to_pos(clat, clon, gh), 0.0, self.time) * snow::snow_share(gh, fz);
            if self.snow == snow::Mode::Off {
                self.fresh = snow::Fresh::default();
            } else {
                self.fresh.step(dt, at_ground);
            }
            self.fresh_line = snow::Fresh::line(gh) as f32;
            let white = snow::snow_line(self.snow, lat_d, self.doy, self.wx.freezing).map_or(0.0, |l| {
                let l = l + (l.min(snow::Fresh::line(gh)) - l) * self.fresh.k;
                snow::cover(gh, 1.0, 0.0, l)
            });
            // (Blown snow fills the lowest hundred metres or so.)
            let low = 1.0 - snow::smoothstep(60.0, 400.0, agl);
            self.cam_blow = (snow::blowing(white, at_ground.min(1.0), self.wx.wind, self.wx.blowing as f64) * low) as f32;
        }
        let scrape = if steps > 0 { (scrape_n as f32 / steps as f32 * 0.5).min(1.0) } else { 0.0 };
        self.update_audio(cam, fire, in_menu, &c, dt, scrape);

        let near = if in_menu { (calt * 0.02).clamp(0.4, 20_000.0) as f32 } else if self.cam_mode == 1 && !self.crashed { 0.03f32 } else { 0.25f32 };
        let proj = perspective_rev(fov, w / h, near);
        let view = look_to(Vec3::ZERO, dir.as_vec3(), upv.as_vec3());
        let vp = proj * view;
        // Temporal anti-aliasing: each frame is drawn a different fraction of
        // a pixel off centre (a Halton sequence), and the renderer blends the
        // frames back together. Everything else works from the centred `vp`.
        // (FSR 3.1/4.1 jitter whether or not the AA is on, through as many
        // phases as AMD asks for the upscale ratio: upscale.rs.)
        let jitter = if self.r.xr_active() || face_view.is_some() {
            Vec2::ZERO
        } else if self.r.up.active().temporal() {
            let [jx, jy] = fsr3::jitter_offset(self.frame, fsr3::jitter_phases(rw as u32, w as u32));
            // AMD's offsets are in pixels, y down
            Vec2::new(jx * 2.0 / rw, -jy * 2.0 / rh)
        } else if self.gfx.taa {
            let halton = |mut i: u64, b: u64| { let (mut f, mut r) = (1.0f32, 0.0f32); while i > 0 { f /= b as f32; r += f * (i % b) as f32; i /= b; } r };
            let k = self.frame % 8 + 1;
            Vec2::new(halton(k, 2) - 0.5, halton(k, 3) - 0.5) * 2.0 / Vec2::new(rw, rh)
        } else {
            Vec2::ZERO
        };
        let vp_jit = Mat4::from_translation(jitter.extend(0.0)) * vp;
        let frustum = world::Frustum::new(DMat4::from_cols_array(&vp.to_cols_array().map(|v| v as f64)));
        crate::gputime::cpu("weather.lightning+rain");
        self.world.set_all_round(face_view.is_some());
        // FlightGear's landmarks, if the player wants them.
        let fg_on = (self.gfx.fg_scenery || fgscenery::asked()) && !in_menu;
        if fg_on && self.fg_stream.is_none() {
            self.fg_stream = Some(fgscenery::Stream::new(&self.r, fetch::Fetcher::new(self.src.fetch.root.clone(), self.src.fetch.offline)));
        }
        if let Some(s) = &mut self.fg_stream {
            let changed = s.step(&mut self.r, fg_on.then_some(cam));
            self.world.remake_buildings(&changed);
        }
        self.world.update(&self.r, cam, &frustum);
        crate::gputime::cpu("world.stream_terrain+buildings");
        let focus_abs = if in_menu { cam } else if self.crashed { self.crash.as_ref().unwrap().site } else { self.plane.pos };
        {
            // Photorealistic 3D tiles in flight, day and night (after dusk the
            // mesh takes our street lamps and lit windows, photo.wgsl).
            let day = if in_menu { 0.0 } else { 1.0 };
            let px = h as f64 / (2.0 * (fov as f64 * 0.5).tan());
            self.world.update_photo(&self.r, cam, focus_abs, &frustum, px, day, dt_real);
        }
        crate::gputime::cpu("world.photo3d_stream");
        if dt > 0.0 {
            self.world.update_traffic(dt as f32, focus_abs, self.time as f32);
            let (weekday, local) = calendar::weekday(self.doy, self.utc, geo::pos_to_lla(focus_abs).1.to_degrees());
            let player = (!self.crashed && !in_menu).then_some(self.plane.pos);
            self.world.update_airports(dt as f32, self.wx.wind_from as f32, (self.wx.wind * 1.94384) as f32, (cars::activity(local as f32, weekday) * 1.2).clamp(0.25, 1.0), player, focus_abs);
            crate::gputime::cpu("world.traffic+airports_sim");
            self.step_ramps(dt as f32, focus_abs, in_menu);
            crate::gputime::cpu("ramp.step");
        }

        crate::gputime::cpu("world.traffic+airports_sim");
        // ---- frame constants
        let (east, north, up) = geo::enu(cam);
        let delta = cam - self.prev_cam;
        self.prev_cam = cam;
        if delta.length() < 5000.0 {
            self.wave_off += DVec2::new(delta.dot(east), delta.dot(north));
            self.wave_off = DVec2::new(self.wave_off.x.rem_euclid(65536.0), self.wave_off.y.rem_euclid(65536.0));
            self.ocean_off += DVec2::new(delta.dot(east), delta.dot(north));
            self.ocean_off = DVec2::new(self.ocean_off.x.rem_euclid(ocean::WRAP), self.ocean_off.y.rem_euclid(ocean::WRAP));
        }
        // The sea follows the weather's wind (and the clock).
        let sinlat = cam.normalize().z;
        self.world.ocean.update(dt, self.time, self.wx.wind, self.wx.wind_from, sinlat, cam, east, north, self.ocean_off);
        let sun = self.sun_dir();
        let (moon, moon_lit) = self.moon_dir();
        // City light in the air: the lights come on as the sun sets.
        let glow_px = if in_menu { None } else { self.skyglow.update(cam) };
        // Today's real snow cover, when the snow follows the real world.
        let snow_px = self.snowmap.update(&self.src, cam, !in_menu && self.snow == snow::Mode::Auto);
        let snow_map = if in_menu || self.snow != snow::Mode::Auto { [[0.0; 4]; 3] } else { self.snowmap.globals(cam, self.doy) };
        let snow_tr_uploads = if in_menu || self.snow == snow::Mode::Off { Vec::new() } else { self.snowtrack.take_uploads() };
        let snow_tr = if in_menu || self.snow == snow::Mode::Off { [[0.0; 4]; 3] } else { self.snowtrack.globals(cam) };
        let glow = {
            let (la, lo, _) = geo::pos_to_lla(cam);
            let gh = self.world.ground(la, lo).map(|g| g.h).unwrap_or(0.0);
            let on = 1.0 - ((up.dot(sun) as f32 + 0.2) / 0.25).clamp(0.0, 1.0);
            if in_menu { [[0.0; 4]; 3] } else { self.skyglow.globals(cam, gh, on * on * (3.0 - 2.0 * on)) }
        };
        let mu = up.dot(sun) as f32;
        let day = ((mu + 0.2) / 0.4).clamp(0.0, 1.0);
        let day = day * day * (3.0 - 2.0 * day);
        // From the cockpit the eye adapts a little to the cabin.
        // Exposure moves in stops through twilight (a straight blend opens up
        // far too early, washing the city out while the sky still glows).
        // Night stays a night photograph: dark walls, bright windows.
        // Under a storm (in daylight) the eye opens up a stop or so to the gloom.
        let shade = if in_menu { 0.0 } else { storm::shade(&self.wx, cam).max(self.wx.deck_shade(cam)) as f32 };
        self.storm_adapt += (shade * day - self.storm_adapt) * (dt_real as f32 * 0.4).min(1.0);
        // The start screen's globe from orbit is exposed for its day side
        // (common.wgsl `globe_k`), wherever the night falls on it.
        let globe = if in_menu { let k = ((calt as f32 - 150e3) / 650e3).clamp(0.0, 1.0); k * k * (3.0 - 2.0 * k) } else { 0.0 };
        // Over a city at night the eye (or a camera) sets itself by the lights,
        // not the moonlit dark: the walls, the haze and the sky above drop
        // away while the windows and streets stay bright (the facades give
        // their lights back most of it, facade.wgsl). Over open country it
        // stays opened up to the moon and stars.
        if in_menu {
            self.city_probe = None;
        } else if self.city_probe.is_none_or(|(p, _)| p.distance(cam) > 400.0) {
            let (la, lo, alt) = geo::pos_to_lla(cam);
            let gh = self.world.ground(la, lo).map(|g| g.h).unwrap_or(0.0);
            self.city_probe = Some((cam, city_light(la.to_degrees(), lo.to_degrees(), (alt - gh).max(0.0))));
        }
        let lit = self.city_probe.map_or(0.0, |(_, v)| v);
        let city_target = if in_menu { 0.0 } else { lit.sqrt() * (1.0 - day) };
        self.city_adapt += (city_target - self.city_adapt) * (dt_real as f32 * 0.3).min(1.0);
        let exposure = (NIGHT_EXPOSURE.ln() + (GLOBE_EXPOSURE.ln() - NIGHT_EXPOSURE.ln()) * globe + (0.5f32.ln() - NIGHT_EXPOSURE.ln()) * day * (1.0 - globe)).exp() * if self.cam_mode == 1 && !self.crashed && !in_menu { 2f32.powf(self.head.adapt) } else { 1.0 } * 2f32.powf(1.3 * self.storm_adapt - CITY_STOPS * self.city_adapt);
        let v4 = |v: DVec3, w: f64| [v.x as f32, v.y as f32, v.z as f32, w as f32];
        let cam_right = dir.cross(upv).normalize();
        let cam_up = cam_right.cross(dir);
        if !in_menu && !self.nukes.is_empty() {
            let out = self.nukes.step(dt, self.plane.pos, cam, dir, |p, agl| self.wx.steady(p, agl));
            let live = !self.crashed && self.replay.is_none();
            // The heat, while the pulse lasts: scorched paint at a few
            // cal/cm², a burning airframe past ~40, and in the fireball or
            // past ~75 the structure fails (nuke.rs HEAT_STAGES).
            for h in out.plane_heat {
                if live {
                    self.plane.thermal_flash(h.stage, h.engulfed);
                    log::info!("nuclear heat on the aircraft: {:.0} cal/cm2, stage {}{}", h.cal, h.stage, if h.engulfed { " (in the fireball)" } else { "" });
                }
            }
            // The shock front: the jump in pressure hits the airframe now (the
            // wind behind it is flown through, Nukes::wind_at).
            for h in out.plane_shock {
                if live {
                    let sev = (h.severity as f64).min(2.5);
                    let r_kick = DVec3::new(self.rng.range(-0.16, 0.16) as f64, self.rng.range(-0.10, 0.10) as f64, self.rng.range(-0.24, 0.24) as f64);
                    self.plane.omega += r_kick * sev;
                    self.plane.blast_wave(h.psi);
                    self.plane.dmg.vibe = self.plane.dmg.vibe.max((h.severity * 1.9).min(3.0));
                    log::info!("nuclear blast wave at the aircraft: {:.1} km, {:.2} psi", h.dist / 1000.0, h.psi);
                    if h.psi >= 5.0 {
                        self.flash.push(("AIRFRAME DESTROYED BY BLAST WAVE".into(), self.real));
                    } else if h.psi >= 1.0 {
                        self.flash.push((format!("BLAST WAVE  {:.1} psi", h.psi), self.real));
                    }
                }
            }
            for h in out.cam_shock {
                if let Some(a) = &self.audio {
                    a.event(audio::Event::Nuke { dist: h.dist as f32, yield_kt: h.yield_kt, pan: (-h.dir).dot(cam_right) as f32 });
                    if h.severity > 0.35 {
                        a.event(audio::Event::Bump((h.severity * 1.4).min(3.0)));
                    }
                }
                self.nukes.shake = self.nukes.shake.max((h.severity * 1.6).min(3.0));
            }
        }
        let exposure = exposure * self.nukes.exposure_mul();
        // Thunder from the lightning just set off, panned to where it struck.
        for th in self.lightning.thunder.drain(..) {
            if let Some(a) = &self.audio {
                a.event(audio::Event::Thunder { delay: th.delay as f32, near: th.near as f32, far: th.far as f32, power: th.power as f32, pan: th.from.dot(cam_right) as f32 });
            }
        }
        // Shadow cascades: three nested boxes around the aircraft, each snapped
        // to its own texel grid so shadows do not shimmer as it moves.
        let shadow_on = mu > 0.04 && !in_menu && self.gfx_eff.shadows != graphics::Level::Off;
        // The aircraft's own shadow is kept while the sun gives any light (from
        // up high it still shines below the horizon), and from the seat even
        // with shadows off: without it the sun shines through the cockpit's walls.
        let seat_view = self.cam_mode == 1 && !in_menu && !self.crashed && !no_aircraft();
        let own_shadow = mu > -0.12 && !in_menu && !self.crashed && (self.gfx_eff.shadows != graphics::Level::Off || seat_view);
        // From the seat the cockpit takes a shadow map of its own, in the
        // top-right quarter of the aircraft's layer (render.rs PIT_SLOT).
        let pit_on = own_shadow && seat_view;
        let sres = self.r.shadow_res() as f32;
        // (the aircraft's layer may use only part of it: Renderer::plane_shadow_res,
        // half of its side when the cockpit's map shares it)
        let pres = if pit_on { sres * 0.5 } else { self.r.plane_shadow_res() as f32 };
        const CASC: [f32; 3] = [260.0, 1500.0, 8500.0];
        let mut casc_vp = [[[0f32; 4]; 4]; render::CASC_SLOTS];
        let mut pit = [0.0f32; 4];
        {
            let right = { let r = DVec3::Z.cross(sun); if r.length_squared() < 1e-6 { DVec3::X } else { r.normalize() } };
            let upl = sun.cross(right);
            for (i, r) in CASC.iter().enumerate() {
                let texel = (2.0 * r / sres) as f64;
                let snap = |v: f64| (v / texel).floor() * texel - v;
                let centre = focus_abs - cam + right * snap(focus_abs.dot(right)) + upl * snap(focus_abs.dot(upl));
                let d = r + 3500.0;
                let lview = look_to(centre.as_vec3() + sun.as_vec3() * d, -sun.as_vec3(), upl.as_vec3());
                casc_vp[i] = (ortho(-r, *r, -r, *r, 0.0, 2.0 * d) * lview).to_cols_array_2d();
            }
            // The aircraft's own shadow map: a few metres across, deep enough
            // to reach the ground below it.
            let centre = (self.plane.pos - cam).as_vec3();
            let (pr, pb) = (self.plane.shadow_r(), PSHADOW_BACK * self.plane.shadow_r() / PSHADOW_R);
            let lview = look_to(centre + sun.as_vec3() * pb, -sun.as_vec3(), upl.as_vec3());
            casc_vp[3] = (ortho(-pr, pr, -pr, pr, 0.0, PSHADOW_DEPTH) * lview).to_cols_array_2d();
            if pit_on {
                // The cockpit's: a box round the cabin about the pilot's eye
                // (an airliner's flight deck reaching further back), deep
                // enough sunwards for the whole airframe to cast into it.
                let big = self.spec.span > 30.0;
                let r = if big { 3.6 } else { 1.8 };
                let e = self.spec.eye;
                let c = glam::Vec3::new(0.0, e.y - 0.1, e.z + r * 0.3);
                let centre = (self.plane.model_pos() - cam).as_vec3() + self.plane.rot.as_quat() * c;
                let back = self.plane.shadow_r() * 2.2;
                let texel = 2.0 * r / pres;
                let snap = |v: f32| (v / texel).floor() * texel - v;
                let (rt, ut) = (right.as_vec3(), upl.as_vec3());
                let centre = centre + rt * snap(centre.dot(rt)) + ut * snap(centre.dot(ut));
                let lview = look_to(centre + sun.as_vec3() * back, -sun.as_vec3(), ut);
                let depth = back + r * 2.0;
                casc_vp[render::PIT_SLOT] = (ortho(-r, r, -r, r, 0.0, depth) * lview).to_cols_array_2d();
                pit = [texel, 0.0015 / depth, 0.5, 1.0];
            }
        }
        // The two outer cascades take turns: the one skipped keeps last
        // frame's map, its matrix moved by how far the camera has moved since.
        let mut casc_skip = 0u8;
        let sres_now = self.r.shadow_res();
        if !shadow_on || sres_now != self.casc_res {
            self.casc_ok = 0;
            self.casc_res = sres_now;
        }
        let turn = 1 + (self.frame % 2) as usize;
        for i in 1..3 {
            let (vp, at) = self.casc_keep[i - 1];
            // (Never in a 360° video's view: the last frame was another view,
            // and its map, fitted to that view, made shadows jump between them.)
            if i != turn && face_view.is_none() && self.casc_ok & (1 << i) != 0 && (cam - at).length() < 300.0 {
                casc_vp[i] = (Mat4::from_cols_array_2d(&vp) * Mat4::from_translation((cam - at).as_vec3())).to_cols_array_2d();
                casc_skip |= 1 << i;
            } else if shadow_on {
                self.casc_keep[i - 1] = (casc_vp[i], cam);
                self.casc_ok |= 1 << i;
            }
        }
        let mut shadow_vp = [[[0f32; 4]; 4]; 3];
        shadow_vp.copy_from_slice(&casc_vp[..3]);
        let mut g = Globals {
            view_proj: vp_jit.to_cols_array_2d(),
            inv_view_proj: vp_jit.inverse().to_cols_array_2d(),
            shadow_vp,
            planet: v4(-cam, geo::R),
            sun_dir: v4(sun, SUN_E as f64),
            east: v4(east, self.wave_off.x),
            north: v4(north, self.wave_off.y),
            up: v4(up, calt),
            screen: [rw, rh, 1.0 / rw, 1.0 / rh],
            time: [self.time as f32, dt as f32, exposure, self.frame as f32],
            cloud: [if in_menu { 0.0 } else { self.wx.clouds }, self.wx.base(), self.wx.depth(), self.wx.cloud_ceiling()],
            light_pos: [0.0; 4],
            light_col: [0.0; 4],
            vol_o: [0.0; 4],
            vol_u: [0.0; 4],
            // screen space reflections on water and glass, off on low.
            misc: [near, CITY_STOPS * self.city_adapt, if self.gfx_eff.ssr() { 1.0 } else { 0.0 }, 2.0 * (fov * 0.5).tan() / rh],
            csm: [CASC[0] * 2.0 / sres, CASC[1] * 2.0 / sres, CASC[2] * 2.0 / sres, if shadow_on { 1.0 } else { 0.0 }],
            scorch: [[0.0; 4]; 8],
            crater: [[0.0; 4]; 8],
            prev_vp: self.prev_vp,
            // A jump (teleport, camera switch) invalidates the cloud history.
            cam_delta: v4(delta, if delta.length() < 500.0 { 1.0 } else { 0.0 }),
            moon: v4(moon, (MOON_E as f64) * moon_lit.powf(1.5)),
            vol_e: [0.0; 4],
            vol_n: [0.0; 4],
            pshadow_vp: casc_vp[3],
            pshadow: [self.plane.shadow_r() * 2.0 / pres, 0.0012 / PSHADOW_DEPTH, pres / sres, if own_shadow { 1.0 } else { 0.0 }],
            taa: [jitter.x * 0.5, -jitter.y * 0.5, if self.gfx.taa { 1.0 } else { 0.0 }, 0.0],
            plane_inv: [[0.0; 4]; 4],
            plane_prev: [[0.0; 4]; 4],
            plane_box: self.plane_box,
            weather: { let o = self.wx.cloud_off; [o.x as f32, o.y as f32, o.z as f32, if in_menu { 1.0 } else { self.wx.haze }] },
            storm: { let w = self.wx.cloud_drift(cam); let d = if w.length() > 0.1 { w.normalize() } else { east }; v4(d, 0.0) },
            storm_cells: [[0.0; 4]; 2 * weather::MAX_STORMS],
            det: [[0.0; 4]; 16],
            photo_vp: [[0.0; 4]; 4],
            photo: [0.0; 4],
            photo_c: [0.0; 4],
            photo_sun: [0.0, 0.0, 0.0, -1.0],
            cut: [[0.0; 4]; 3 * tiles3d::MAX_CUTS],
            cut_v: [[0.0; 4]; tiles3d::MAX_CUT_V / 2],
            cs: [[0.0; 4]; 2 * render::CS_MAP],
            alto: {
                let (turn, dorm) = if in_menu { (0.0, 0.0) } else { season::at(geo::pos_to_lla(self.cam_pos).0.to_degrees(), self.doy) };
                [if in_menu { 0.0 } else { self.wx.alto }, 4800f32.max(self.wx.base() + 0.4 * self.wx.depth() + 800.0), turn, dorm]
            },
            ocean: self.world.ocean.globals(),
            shore_vp: [[0.0; 4]; 4],
            shore: [0.0; 4],
            foam: [[0.0; 4]; 16],
            // (yzw: the liquid rain, how wet the windows are, and the airspeed over them in kt; plane.wgsl rain_water)
            start: [if in_menu { 1.0 } else { 0.0 }, glass_rain, self.glass.wet, (self.plane.ias() * 1.94384) as f32],
            stormfx: [0.0; 4],
            flash: [[0.0; 4]; 2 * storm::MAX_FLASHES],
            rain: [[0.0; 4]; 2],
            quality: [0.0; 4],
            // (w: storm tier, negated for aircraft-picker stills, `still_mode`)
            detail: [self.gfx_eff.city_k(), self.gfx_eff.tree_imp_k(), self.gfx_eff.tree_far(), if still_mode() { -self.gfx_eff.storm_tier() } else { self.gfx_eff.storm_tier() }],
            nimbo: if in_menu { [[0.0; 4]; 4] } else { self.wx.deck_globals() },
            glow_c: glow[0],
            glow_e: glow[1],
            glow_n: glow[2],
            spot: [[0.0; 4]; 3],
            nav: self.nav_globals(),
            cockpit: self.cockpit_globals(agl),
            snow: if in_menu { [0.0; 4] } else { snow::globals(self.snow, clat.to_degrees(), self.doy, self.wx.freezing) },
            snow_c: snow_map[0],
            snow_e: snow_map[1],
            snow_n: snow_map[2],
            flakes: [0.0; 4],
            flakes_v: [0.0; 4],
            fresh: [0.0; 4],
            snow_tr_c: snow_tr[0],
            snow_tr_e: snow_tr[1],
            snow_tr_n: snow_tr[2],
            storm_bounds: [[0.0; 4]; weather::MAX_STORMS],
            storm_turrets: [[0.0; 4]; 8 * weather::MAX_STORMS],
            lite: [self.gfx_eff.water_detail(), if self.gfx_eff.clouds_on() { 1.0 } else { 0.0 }, 0.0, 0.0],
            det_mean: [[1.0 / 0.35, 1.0 / 0.35, 1.0 / 0.35, 1.0]; 16],
            det_hmean: [[0.5; 4]; 4],
            flood: [[0.0; 4]; 16],
            wake: [[0.0; 4]; 4],
            gust: self.gust_globals(in_menu, cam, delta, dt),
            fields: if in_menu { [0.0; 4] } else { self.field_year(self.cam_pos) },
            life: if in_menu {
                [0.0; 4]
            } else {
                let (wd, local) = calendar::weekday(self.doy, self.utc, clon.to_degrees());
                [local as f32, wd as f32, 1.0, 0.0]
            },
            harvest: harvest::EMPTY,
            // (a 360° video's six views all adapt as if looking ahead, so that they match)
            pit_adapt: { let gaze = if face_view.is_some() { self.plane.forward() } else { dir }; [gaze.x as f32, gaze.y as f32, gaze.z as f32, if self.cam_mode == 1 && !self.crashed && !in_menu { self.head.adapt } else { 0.0 }] },
            morning: [0.0; 4],
            mist_c: [0.0; 4],
            mist_e: [0.0; 4],
            mist_n: [0.0; 4],
            mist_r: [0.0; 4],
            mist: [[0; 4]; morning::MIST_V4],
            ctr: [[0.0; 4]; 2 * contrails::MAX_SHADOWS],
            ctr_n: [0.0; 4],
            pit_vp: casc_vp[render::PIT_SLOT],
            pit,
            nuke: [[0.0; 4]; nuke::G_ROWS * nuke::MAX_NUKES],
            nuke_n: [0.0; 4],
        };
        if !in_menu && !self.nukes.is_empty() {
            g.nuke_n[0] = self.nukes.globals(cam, self.wx.cloud_off, &mut g.nuke) as f32;
        }
        if self.gfx.contrails && !in_menu {
            // (Last frame's trails: they are stepped further on, with the world.)
            g.ctr_n[0] = self.contrails.shadow_globals(cam, &mut g.ctr) as f32;
        }
        crate::gputime::cpu("globals");
        self.morning_globals(&mut g, cam, agl, in_menu);
        crate::gputime::cpu("morning.frost+mist");
        if !in_menu {
            let cells = self.wx.storm_cells(cam);
            let storm_w = DVec3::new(g.storm[0] as f64, g.storm[1] as f64, g.storm[2] as f64);
            let storm_base = self.wx.base();
            let render_n = cells.len().min(self.gfx_eff.storm_max_cells());
            g.storm[3] = render_n as f32;
            self.storms_seen = render_n > 0 && self.gfx_eff.clouds_on();
            for (i, c) in cells.iter().take(render_n).enumerate() {
                g.storm_cells[2 * i] = c[0];
                g.storm_cells[2 * i + 1] = c[1];
                g.storm_bounds[i] = storm::bound(c, self.wx.cloud_off, storm_w, storm_base);
                let tur = storm::turrets(c, storm_base);
                g.storm_turrets[8 * i..8 * i + 8].copy_from_slice(&tur);
            }
            // The flight model flies through the same cells.
            self.wx.cells = cells;
            // The storms close to the camera (they darken the ground under them),
            // the lightning lighting the scene, and the rain falling around the camera.
            g.stormfx = [storm::near_mask(&self.wx, cam) as f32, self.cam_rain, self.lightning.globals(cam, dt, &mut g.flash) as f32, shade];
            let o = self.rain_field.off;
            let v = self.rain_field.rel;
            // Drops closer than this are inside the cockpit (or the camera's lens).
            let near_cut = if self.cam_mode == 1 && !self.crashed { 2.5 } else { 0.3 };
            // (Hail rides along in the intensity's whole part, in sixteenths: precip.wgsl.)
            let rain_w = self.cam_rain.min(0.999) + (self.cam_hail.clamp(0.0, 1.0) * 15.0).round();
            g.rain = [[o.x as f32, o.y as f32, o.z as f32, rain_w], [v.x as f32, v.y as f32, v.z as f32, near_cut as f32]];
            let (o, v) = (self.snow_field.off, self.snow_field.rel);
            g.flakes = [o.x as f32, o.y as f32, o.z as f32, self.cam_snow];
            g.flakes_v = [v.x as f32, v.y as f32, v.z as f32, self.cam_blow];
            g.fresh = [self.fresh_line, self.fresh.k as f32, cam_fz, 0.0];
        }
        if !self.crashed && !in_menu {
            // The aircraft keeps pace with the camera, so its pixels are found
            // in last frame's image through where it was then, not through
            // where the ground under them was.
            let base = Mat4::from_rotation_translation(self.plane.rot.as_quat(), (self.plane.model_pos() - cam).as_vec3());
            g.taa[3] = 1.0;
            g.plane_inv = base.inverse().to_cols_array_2d();
            g.plane_prev = (Mat4::from_cols_array_2d(&self.prev_vp) * self.prev_plane).to_cols_array_2d();
            self.prev_plane = base;
        }
        self.prev_vp = vp.to_cols_array_2d();
        for (i, (p, r)) in self.world.craters.iter().take(8).enumerate() {
            g.crater[i] = v4(*p - cam, *r as f64);
        }
        let mut psim = PSim { anchor: v4(self.fx_anchor - cam, 0.0), upv: v4(self.fx_anchor.normalize(), dt), cam_r: v4(cam_right, self.time), cam_u: v4(cam_up, 0.0), wind: v4(self.wx.steady(self.fx_anchor, 10.0), 0.0), shift: v4(self.fx_shift, 0.0), ..Default::default() };
        if dt > 0.0 {
            // The simulation runs this frame and applies the shift.
            self.fx_shift = DVec3::ZERO;
        }
        let mut objs = Vec::new();
        if let Some(cr) = &self.crash {
            // The ground under an impact up the side of a building is further down.
            psim.anchor = v4(cr.site - cam, -cr.lift);
            psim.upv = v4(cr.up, dt);
            g.light_pos = v4(cr.site + cr.up * 8.0 * cr.size as f64 - cam, (12.0 + 8.0 * cr.power as f64) * cr.size as f64);
            let l = cr.light();
            g.light_col = [1.0 * l, 0.5 * l, 0.2 * l, 0.0];
            let grow = (cr.time as f32 / 1.2).min(1.0);
            for (i, (p, rad)) in cr.scorch.iter().take(8).enumerate() {
                g.scorch[i] = v4(cr.site + p.as_dvec3() - cam, (*rad * grow) as f64);
            }
            for (i, (p, rad, k, age, seed)) in cr.foam().into_iter().take(8).enumerate() {
                g.foam[2 * i] = v4(cr.site + p.as_dvec3() - cam, rad as f64);
                g.foam[2 * i + 1] = [k, age, seed, 0.0];
            }
            if self.crashed || cr.time < 240.0 {
                // (the airframe's dent stays on the pieces it breaks into: their meshes are in the body frame)
                let dent = (self.plane.dmg.crumple, self.plane.dmg.crumple_dir);
                for (i, d) in cr.debris.iter().enumerate() {
                    if d.sunk {
                        continue;
                    }
                    let m = Mat4::from_scale_rotation_translation(Vec3::splat(d.scale), d.rot.as_quat(), (d.pos - cam).as_vec3()) * Mat4::from_translation(-d.origin);
                    objs.push(DrawObj { mesh: d.mesh, model: m, tint: [1.0, 1.0, 1.0, d.char], glow: [if d.burn > 0.0 { if d.rigid { 0.35 } else { 1.0 } } else if cr.water { 0.0 } else { 0.25 }, self.spec.id as f32, 0.0, i as f32 * 0.37], cast: 0b11, cut: true, tear: [d.tear[0].gpu(), d.tear[1].gpu()], dmg: [d.tear[0].mode, d.tear[1].mode, 0.6, d.jag], crumple: if d.group.is_some() { dent.0 } else { [0.0; 4] }, crumple_dir: if d.group.is_some() { dent.1 } else { [0.0; 4] }, ..DrawObj::DEFAULT });
                }
            }
        }
        // The fire simulation: this frame's sources, and the light it gives off.
        let mut fluid = None;
        if let Some(cr) = self.crash.as_mut() {
            let wind = self.wx.steady(cr.site, 10.0);
            // Once the fire is out and its smoke has gone, the grid rests.
            let spent = cr.fluid.is_empty() && cr.time > 8.0 && self.r.fluid.latest.is_some_and(|st| st.soot < 2.0 && st.emit < 1.0);
            if let Some(dm) = cr.domain.as_mut().filter(|_| !spent) {
                fluid = Some(dm.frame(dt, cam, wind, sun, &cr.fluid, &self.world));
                if let Some(st) = self.r.fluid.latest {
                    // A ball about as big as the burning gas, as bright as flame.
                    let (t, p, _) = cr.last_blast;
                    let flash = p * 6.0 * (-(t as f32) / 0.25).exp();
                    let rad = (0.75 * st.emit.max(0.0).cbrt()).clamp(3.0, 25.0 * cr.size);
                    let l = flash + 2.5 * (st.emit / 300.0).min(1.0);
                    g.light_pos = v4(dm.at_frac(st.emit_c) - cam, rad as f64);
                    g.light_col = [1.0 * l, 0.48 * l, 0.17 * l, 0.0];
                }
            }
        }
        if !in_menu && !self.nukes.is_empty() {
            // Ground-zero thermal scorch on land, and huge expanding white-water churn on water.
            let mut si = g.scorch.iter().position(|s| s[3] <= 0.0).unwrap_or(8);
            let mut fi = (0..8).find(|&i| g.foam[2 * i][3] <= 0.0).unwrap_or(8);
            for n in &self.nukes.active {
                if !n.water && si < 8 {
                    let sr = n.scorch_radius();
                    if sr > 1.0 {
                        g.scorch[si] = v4(n.ground - cam, sr as f64);
                        si += 1;
                    }
                } else if n.water && fi < 8 {
                    let fr = (n.skirt_radius() * 1.15).min(3_200.0);
                    let k = (1.0 - (n.age as f32 / 140.0).clamp(0.0, 1.0)) * n.life_fade();
                    if fr > 1.0 && k > 0.01 {
                        g.foam[2 * fi] = v4(n.ground - cam, fr);
                        g.foam[2 * fi + 1] = [k, n.age as f32, n.seed, 0.0];
                        fi += 1;
                    }
                }
            }
        }
        let params = self.instruments(agl);
        let mut own_lights = Vec::new();
        if !self.crashed && !in_menu {
            let base = Mat4::from_rotation_translation(self.plane.rot.as_quat(), (self.plane.model_pos() - cam).as_vec3());
            self.plane.rotor_show(dt_real * scale);
            let pose = self.plane.pose(&self.model.pieces);
            // Blades while they can be followed by eye, a blur once they cannot.
            let blur = self.spec.prop_blur(self.plane.prop_rate);
            let dm = self.plane.dmg;
            let kind = self.spec.id as f32;
            let rain_ph = self.glass.phases();
            let bend = self.plane.wing_bend();
            // What the exhaust shows (plane.wgsl, the plume and the nozzles): how far the
            // afterburners are lit, and how hard the engines are running dry (0 idle .. 1).
            let (burner, dry, nozzle_z) = match &self.spec.engine {
                aircraft::Engine::Fan(fe) => (self.plane.burner as f32, (((self.plane.n1 - fe.idle) / (1.0 - fe.idle)).clamp(0.0, 1.0) * if dm.engine > 0.0 { 1.0 } else { 0.0 }) as f32, fe.nozzle_z),
                // (A rocket: how hard the lit engines burn, and which stage's they are with how many of them, see plane.wgsl `rocket_plume`.)
                aircraft::Engine::Rocket(rk) => (self.plane.burner as f32, self.plane.plume_code(), rk.stages[self.plane.stage].z[1]),
                // (A rocket motor: the chamber lit, and how hard it burns, see plane.wgsl `x15_plume`.)
                aircraft::Engine::Motor(m) => (self.plane.burner as f32, self.plane.power as f32, m.nozzle[1]),
                _ => (0.0, 0.0, 0.0),
            };
            // (A rocket's plume also wants to know how thin the air is: 0 at the sea, a half by 20 km, 1 in space; and its tiles how hot.)
            let rocket = self.spec.rocket().is_some();
            let thin = if rocket || self.spec.motor().is_some() { 1.0 - (plane::density(geo::pos_to_lla(self.plane.pos).2) / plane::RHO0).min(1.0).powf(0.25) as f32 } else { 0.0 };
            let heat = if rocket { self.plane.heat() } else { 0.0 };
            if burner > 0.01 && self.crash.is_none() {
                // The flames light the tail from behind (turned down at night, as they are, for the eye that has opened up).
                let k = burner * (0.12 + 0.88 * day) * 2.2;
                g.light_pos = v4(self.plane.model_pos() + self.plane.rot * DVec3::new(0.0, 0.0, nozzle_z + 2.0) - cam, 1.3);
                g.light_col = [k, 0.5 * k, 0.2 * k, 0.0];
            }
            if let Some((at, power, t0)) = self.weapon_flash {
                let age = self.real - t0;
                if age < 0.45 {
                    let k = (1.0 - age / 0.45) as f32 * power * (0.25 + 0.75 * day);
                    g.light_pos = v4(at - cam, (6.0 * power as f64).max(2.0));
                    g.light_col = [2.8 * k, 1.1 * k, 0.35 * k, 0.0];
                } else {
                    self.weapon_flash = None;
                }
            }
            // from far outside the cabin interior cannot be seen, skip its vertices.
            // (Far from both the model's origin, which keeps a cabin or cargo hold aft of
            // the CG drawn as before, and the pilot's eye: an airliner's flight deck is
            // 25-30 m ahead of its centre and shows through its windows from nearby.)
            let model_at = self.plane.model_pos();
            let far_out = self.cam_mode != 1
                && (cam - model_at).length() > 40.0
                && (cam - (model_at + self.plane.rot * self.spec.eye.as_dvec3())).length() > 40.0;
            // occluders first so hidden pixels are never shaded, the cockpit from the seat, the skin from outside.
            let seat = self.cam_mode == 1;
            let n = self.model.pieces.len();
            let (cabin, dome, panel) = self.cabin_lights();
            let order: Vec<usize> = (0..n).filter(|&i| self.piece_inner[i] == seat).chain((0..n).filter(|&i| self.piece_inner[i] != seat)).collect();
            for (i, p) in order.into_iter().map(|i| (i, &self.model.pieces[i])) {
                if (far_out && self.piece_inner[i]) || no_aircraft() {
                    continue;
                }
                if self.r.xr_active() && seat && !self.crashed && !in_menu && self.piece_cockpit_glass[i] {
                    continue;
                }
                let hide = match p.vis {
                    airframe::Vis::Always => false,
                    airframe::Vis::SlowProp => blur >= 1.0,
                    airframe::Vis::FastProp => blur <= 0.0,
                    airframe::Vis::Chute => self.plane.spoilers < 0.02,
                };
                if hide || dm.hidden(p) || self.weapons.hides_piece(p.name) {
                    continue;
                }
                // Settings › VR: the yoke or stick out of the way of a physical one.
                if self.r.xr_active() && seat && !self.vr.prefs.show_yoke && vr_cockpit::on_flight_control(&self.model.pieces, i) {
                    continue;
                }
                let tears = dm.tears_for(p);
                let torn = tears[0].is_some() || tears[1].is_some();
                objs.push(DrawObj {
                    mesh: self.piece_mesh[i],
                    model: base * pose[i],
                    // (Windows: the phases of the water on them, rain.rs Glass::phases; a
                    // rocket's parts: how thin the air is and how hot its tiles. A rocket
                    // has no windows: its "glass" is the exhaust plumes, which spread by
                    // that thinness; given the rain's ever-growing flow phase instead,
                    // they swelled into a white sheet across the whole view.)
                    // (A rocket motor turns no propeller: its plume, which spreads as the air thins, has that in tint.x.)
                    tint: [if self.spec.motor().is_some() { thin } else { blur }, burner, dry, if p.glass && !rocket { rain_ph[2] } else { thin }],
                    glow: if p.glass && !rocket { [0.0, kind, rain_ph[0], rain_ph[1]] } else { [0.0, kind, heat, 0.0] },
                    params,
                    // (From the seat a rotor at speed throws no blade shadows into the
                    // cabin: a dozen hard flashes a second across the panel would be
                    // hard on the eyes, and dangerous to photosensitive ones.)
                    cast: if seat && blur > 0.0 && matches!(p.role, airframe::Role::Blade(_)) { 0 } else { 1 << render::PLANE_LAYER },
                    glass: p.glass,
                    cut: self.piece_cut[i] || torn,
                    tear: [tears[0].gpu(), tears[1].gpu()],
                    dmg: [tears[0].mode, tears[1].mode, dm.scuff[p.group], dm.jag_for(p)],
                    dmg2: [dm.oil, dm.crack[0], dm.crack[1], dm.crack[2]],
                    crumple: dm.crumple,
                    crumple_dir: dm.crumple_dir,
                    pose: pose_rows(&pose[i]),
                    flex: match p.group {
                        airframe::G_LWING => bend[0],
                        airframe::G_RWING => bend[1],
                        _ => 0.0,
                    },
                    cabin,
                    dome,
                    panel,
                    rotor: if matches!(p.role, airframe::Role::Blade(_) | airframe::Role::RotorDisc | airframe::Role::TailRotor) { self.plane.rotor_draw(p.role) } else { [[0.0; 4]; 3] },
                    ..DrawObj::DEFAULT
                });
            }
            // A buckled wing: the same pieces again past the break, swung about
            // the torn skin they hang from.
            for (side, f) in dm.fold.iter().enumerate() {
                if !f.on {
                    continue;
                }
                let g = if side == 0 { airframe::G_LWING } else { airframe::G_RWING };
                let swing = base * f.mat();
                for (i, p) in self.model.pieces.iter().enumerate() {
                    let structure = matches!(p.role, airframe::Role::WingStructure(_) | airframe::Role::TailStructure);
                    if p.group != g || p.glass || (dm.hidden(p) && !structure) {
                        continue;
                    }
                    let stick = if structure { 0.12 * self.spec.span / 5.5 } else { 0.0 };
                    let tears = [f.tear.flip().grow(stick), f.outer.grow(stick)];
                    objs.push(DrawObj {
                        mesh: self.piece_mesh[i],
                        model: swing * pose[i],
                        glow: [0.0, kind, 0.0, 0.0],
                        params,
                        cast: 1 << render::PLANE_LAYER,
                        cut: true,
                        tear: [tears[0].gpu(), tears[1].gpu()],
                        dmg: [tears[0].mode, tears[1].mode, dm.scuff[p.group].max(0.5), f.tear.jag.max(0.03)],
                        ..DrawObj::DEFAULT
                    });
                }
            }
            // Missiles in flight: the same wingtip piece, now on its own.
            for m in &self.weapons.missiles {
                let Some(st) = self.weapons.station(m.station) else { continue };
                let Some(pi) = st.piece else { continue };
                let local = self.model.pieces[pi].pivot.as_dvec3();
                let model = Mat4::from_rotation_translation(m.rot.as_quat(), (m.pos - cam).as_vec3()) * Mat4::from_translation((-local).as_vec3());
                objs.push(DrawObj { mesh: self.piece_mesh[pi], model, tint: [0.0; 4], glow: [0.0, kind, 0.0, 0.0], params, cast: 0, ..DrawObj::DEFAULT });
            }
            self.own_lights(&base, &pose, params[5], &mut g, &mut own_lights);
        }
        // Bombs falling (still, after the bomber is gone): each its piece
        // from the bay, and its parachute once that is out.
        if !in_menu && !self.weapons.bombs.is_empty() {
            let kind = self.spec.id as f32;
            if self.chute_mesh.is_none() && self.weapons.bombs.iter().any(|b| b.chute.is_some()) {
                let m = aircraft::b2::chute_mesh();
                self.chute_mesh = Some(self.r.add_mesh(&m.v, &m.i));
            }
            for b in &self.weapons.bombs {
                let pi = self.weapons.slots[b.slot].piece;
                let local = self.weapons.slots[b.slot].rest;
                let model = Mat4::from_rotation_translation(b.rot.as_quat(), (b.pos - cam).as_vec3()) * Mat4::from_translation((-local).as_vec3());
                objs.push(DrawObj { mesh: self.piece_mesh[pi], model, tint: [0.0; 4], glow: [0.0, kind, 0.0, 0.0], params, cast: 0, ..DrawObj::DEFAULT });
                if let (Some(t0), Some(mesh)) = (b.chute, self.chute_mesh) {
                    // The lines run out behind it, then the canopy fills and
                    // breathes, swinging a little as it hangs.
                    let t = b.age - t0;
                    let run = (t / (weapons::CHUTE_STRETCH + 0.15)).clamp(0.0, 1.0);
                    let fill = b.chute_fill();
                    let breathe = 1.0 + 0.035 * fill * (5.3 * t + b.slot as f64).sin();
                    let rad = (0.07 + 0.93 * fill) * breathe;
                    let len = 0.12 + 0.88 * run * run * (3.0 - 2.0 * run);
                    let trail = if b.vel.length() > 1.0 { -b.vel.normalize() } else { b.pos.normalize() };
                    let sway = (b.rot * DVec3::X) * (0.04 * (0.83 * b.age).sin()) + (b.rot * DVec3::Y) * (0.04 * (0.61 * b.age + 1.0).cos());
                    let axis = (trail + sway * fill).normalize();
                    let tail = b.pos + b.rot * DVec3::new(0.0, 0.0, 1.8);
                    let model = Mat4::from_scale_rotation_translation(Vec3::new(rad as f32, rad as f32, len as f32), DQuat::from_rotation_arc(DVec3::Z, axis).as_quat(), (tail - cam).as_vec3());
                    objs.push(DrawObj { mesh, model, tint: [0.0; 4], glow: [0.0, kind, 0.0, 0.0], params, cast: 0, ..DrawObj::DEFAULT });
                }
            }
        }
        if !in_menu && !self.nukes.is_empty() {
            if let Some((lp, lc)) = self.nukes.world_light(cam, day) {
                g.light_pos = lp;
                g.light_col = lc;
            }
        }
        if !in_menu {
            self.sheds.draw(cam, params, &mut objs);
            // A booster just let go: its centre engines' flame dying away behind it.
            let ix = |n: &str| self.model.pieces.iter().position(|p| p.name == n);
            if let (true, Some(body), Some(plume)) = (self.plane.stage > 0, ix("booster body"), ix("booster plume")) {
                if let Some((model, age)) = self.sheds.find(self.piece_mesh[body], cam).filter(|s| s.1 < 2.5) {
                    let thin = 1.0 - (plane::density(geo::pos_to_lla(self.plane.pos).2) / plane::RHO0).min(1.0).powf(0.25) as f32;
                    objs.push(DrawObj { mesh: self.piece_mesh[plume], model, tint: [0.0, 0.7 * (1.0 - age / 2.5), 0.9 * 3.0 / 33.0, thin], glow: [0.0, self.spec.id as f32, 0.0, 0.0], params, glass: true, ..DrawObj::DEFAULT });
                }
            }
        }
        crate::gputime::cpu("frame_constants+aircraft_objects");
        let mut insts = Vec::new();
        let mut scenery = Vec::new();
        let mut people = Vec::new();
        let mut fg = Vec::new();
        let mut wires = Vec::new();
        let mut fall = Vec::new();
        let mut air_lights = if no_aircraft() { Vec::new() } else { own_lights };
        if !in_menu {
            let (weekday, local) = calendar::weekday(self.doy, self.utc, clon.to_degrees());
            let sun_up = geo::enu(cam).2.dot(self.sun_dir());
            self.world.car_instances(cam, cars::activity(local as f32, weekday), sun_up, &mut insts, &mut air_lights);
            self.night_cars = 0;
            crate::gputime::cpu("cars.instances");
            if sun_up < 0.06 {
                let before = air_lights.len();
                self.world.car_lights(cam, cars::activity(local as f32, weekday), self.time, self.details_level(), &mut air_lights);
                self.night_cars = air_lights.len() - before;
                crate::gputime::cpu("cars.lights");
            }
            self.n_cars = insts.len();
            self.destr.instances(cam, &mut insts, &mut fall);
            self.destr.skin_frame(cam);
            self.destr.upload_skins(&self.r);
            self.world.hide_bridge = self.ground.gate.filter(|_| self.ground.bridge > 0.0);
            self.world.airport_instances(cam, (self.wx.wind_from as f32, (self.wx.wind * 1.94384) as f32), self.time, &mut insts, &mut scenery, &mut air_lights);
            self.ground_instances(cam, &mut insts);
            let world = &self.world;
            let before = insts.len();
            crate::gputime::cpu("instances(cars,airport,birds)");
            self.birds.instances(cam, 2.0 * (fov as f64 * 0.5).tan() / h as f64, &|rel, r| world.in_view(rel, r), &mut insts);
            self.bird_insts = insts.len() - before;
            crate::gputime::cpu("birds.instances");
            self.balloons.instances(cam, self.time, &|rel, r| world.in_view(rel, r), &mut insts, &mut people);
            let wind = self.turbine_wind(cam);
            let before = insts.len();
            self.turbines.instances(cam, self.time, self.turbines_level.unwrap_or(self.gfx_eff.turbines), &wind, sun_up < -0.04, &|rel, r| world.in_view(rel, r), &mut insts, &mut air_lights);
            self.turbine_insts = insts.len() - before;
            let before = insts.len();
            self.power.instances(cam, self.power_level.unwrap_or(self.gfx_eff.power), &|rel, r| world.in_view(rel, r), &mut insts, &mut wires);
            self.power_drawn = (insts.len() - before, wires.len());
            crate::gputime::cpu("instances(cars,airport,birds)");
            g.wake = self.boat_instances(cam, dt, sun_up < -0.02, &mut insts, &mut air_lights);
            crate::gputime::cpu("boats.instances");
            self.train_instances(cam, sun_up < 0.02, &mut insts, &mut air_lights);
            crate::gputime::cpu("trains.instances");
            self.airlife_instances(cam, dt, sun_up < 0.08, &mut insts, &mut air_lights, &mut people, &mut objs);
            crate::gputime::cpu("airlife.instances");
            self.detail_instances(cam, sun_up, dt, 2.0 * (fov as f64 * 0.5).tan() / h as f64, &mut insts, &mut air_lights);
            self.ramp_instances(cam, sun_up < 0.08, &mut insts, &mut air_lights);
            crate::gputime::cpu("ramp.instances");
            self.heli_instances(cam, sun_up < 0.08, &mut insts, &mut air_lights);
            crate::gputime::cpu("helis.instances");
            self.harvest_instances(cam, sun_up, &mut insts, &mut air_lights, &mut g.harvest);
            crate::gputime::cpu("harvest.instances");
            self.n_scenery = scenery.len();
            fgscenery::instances(cam, self.time, &self.world, &mut fg, &mut air_lights);
            // The apron floodlights are on from dusk to dawn.
            let on = 1.0 - ((sun_up as f32 + 0.08) / 0.18).clamp(0.0, 1.0);
            if on > 0.0 || !self.stadium_floods.is_empty() {
                self.world.flood_globals(cam, on, &self.stadium_floods, &mut g.flood);
            }
            self.world.photo_beacons(cam, &mut air_lights);
        }
        crate::gputime::cpu("instances(cars,airport,birds)");
        self.live.step(&self.src, (!in_menu).then_some(self.plane.pos));
        if !in_menu {
            // A downed aircraft that has reached the ground is gone (see
            // `step_kills`); one that outlived its kill entry goes here.
            let mut gone = Vec::new();
            for p in self.live.planes.iter().filter(|p| p.downed > 0.0) {
                let (la, lo, h) = geo::pos_to_lla(p.pos);
                let tracked = self.kills.iter().any(|k| matches!(&k.key, weapons::TargetKey::Live(x) if *x == p.hex));
                if !tracked && (h < 0.0 || self.world.ground(la, lo).is_some_and(|g| h < g.h + 2.0)) {
                    gone.push(p.hex.clone());
                }
            }
            for hex in gone {
                self.live.remove(&hex);
            }
        }
        let wx_at = if in_menu {
            self.menu.pick
        } else {
            let (la, lo, _) = geo::pos_to_lla(self.plane.pos);
            Some((la.to_degrees(), lo.to_degrees()))
        };
        self.livewx.step(&self.src, &mut self.wx, wx_at, if in_menu { 0.0 } else { dt_real });
        if let Some(px) = self.gclouds.step(&self.src, in_menu) {
            self.r.upload_globe_clouds(&px);
        }
        if !in_menu {
            self.live.instances(cam, &mut insts, &mut air_lights);
        }
        self.update_mp(in_menu);
        if !in_menu {
            let full = self.draw_mp_planes(cam, dt_real, &mut objs);
            mp::instances(&self.mp_players, &full, cam, &mut insts, &mut air_lights);
        }
        self.live_view = Some((vp, cam));

        // The globe's labels are placed in the window's pixels, not the (maybe smaller) 3D scene's.
        let (ww, wh) = (self.r.config.width as f32, self.r.config.height as f32);
        crate::gputime::cpu("live_traffic+weather_fetch");
        let (ui, vr_globe) = if in_menu {
            self.menu_ui(vp, cam, upv, dir.cross(upv).normalize_or_zero(), ww, wh)
        } else {
            self.ui(agl, cam, xr_base)
        };
        crate::gputime::cpu("ui.build(egui)");
        // The smoke volume: a grid around the effects anchor, on its local east/north/up axes.
        {
            let site = cam + DVec3::new(psim.anchor[0] as f64, psim.anchor[1] as f64, psim.anchor[2] as f64);
            let (ve, vn, vu) = geo::enu(site);
            // (coarser round a big fire, as its grid is: see fluid.rs `coarse`)
            let vs = self.crash.as_ref().and_then(|c| c.domain.as_ref()).map(|d| d.sc as f64).unwrap_or(1.0);
            let (cs, zmin) = (render::VOL_CELL as f64 * vs, render::VOL_ZMIN as f64 * vs);
            let lift = self.crash.as_ref().map(|c| c.lift).unwrap_or(0.0);
            let corner = site - ve * (cs * render::VOL_N[0] as f64 * 0.5) - vn * (cs * render::VOL_N[1] as f64 * 0.5) + vu * (zmin - lift);
            g.vol_o = v4(corner - cam, cs);
            g.vol_u = v4(vu, 0.0);
            g.vol_e = v4(ve, 0.0);
            g.vol_n = v4(vn, 0.0);
            psim.ve = v4(ve, cs);
            psim.vn = v4(vn, zmin - lift);
        }
        if face_view.is_some() {
            // A 360° video's view (video360.rs): nothing taken from the last frame,
            // which was another view (the clouds' history; the anti-aliasing is off
            // for the run), no reflections found on screen (each view would find
            // different ones either side of a seam), and no vignette (post.wgsl).
            g.cam_delta[3] = 0.0;
            g.misc[2] = 0.0;
            g.vol_n[3] = 1.0;
            // With no history to average it out, a dither that moves every frame
            // (clouds, sky, the photo tiles' fades: all keyed to time.w) flickers
            // in the video. Held still it is a fixed fine grain instead.
            g.time[3] = 0.0;
        }
        // (a video's frame is kept once the scenery asked for above has come in)
        let grab = self.video.is_some() && self.video_grab();
        let grass = self.grass_frame(cam, dt, in_menu);
        crate::gputime::cpu("grass");
        let pf = self.world.photo_frame(cam);
        let photo = self.world.photo_draws(cam);
        g.photo_vp = pf.mask_vp.to_cols_array_2d();
        g.photo = pf.zone;
        g.photo_c = pf.centre;
        g.photo_sun = pf.sun;
        g.cut = pf.cut;
        g.cut_v = pf.cut_v;
        casc_vp[render::MASK_SLOT] = g.photo_vp;
        crate::gputime::cpu("photo3d.draw_lists");
        let (tiles, tess, details, near) = self.world.draw_lists(cam, focus_abs, CASC, &shadow_vp);
        crate::gputime::cpu("world.draw_lists(culling)");
        let cover = self.world.light_cover(cam);
        // The shore distance field: a step of its rebuild this frame.
        let sf = self.shore.frame(cam);
        casc_vp[render::SHORE_SLOT] = sf.build_vp;
        casc_vp[render::SHORE_WIDE_SLOT] = sf.build_vp_wide;
        g.shore_vp = sf.vp;
        g.shore = [if sf.on { 1.0 } else { 0.0 }, shore::TEXEL as f32, shore::MAX_D, 2.0 * shore::HALF as f32];
        let shore_tiles = if matches!(sf.step, Some(shore::Step::Raster)) { self.world.shore_tiles(cam, sf.build_c) } else { Vec::new() };
        let shore_c = sf.build_c.as_vec3().to_array();
        let fields = if in_menu { Vec::new() } else { self.world.field_draws(cam) };
        let mut shot = match self.shots.first() {
            Some((t, _, _)) if self.real >= *t => {
                // Logged with each scripted shot, for comparing builds.
                log::info!("fps {:.1}  rain {:.2} (glass {:.2}, wet {:.2}, hail {:.2})  sigma {:.2} draft {:.1}  birds {} in {} flocks ({} drawn, nearest {:.0} m)  scenery {}", self.fps, self.cam_rain, self.wx.rain, self.glass.wet, self.cam_hail, self.plane.air.sigma_w, self.plane.air.draft, self.birds.count(), self.birds.flocks.len(), self.bird_insts, self.birds.nearest(self.prev_cam), scenery.len());
                if self.balloons.count() > 0 {
                    log::info!("balloons {} (nearest {:.0} m, {} burners lit near)", self.balloons.count(), self.balloons.nearest(self.prev_cam), self.balloons.jets(self.prev_cam).len());
                }
                if self.power.counts().0 > 0 {
                    let (w, s, st) = self.power.counts();
                    log::info!("power lines {w} near ({s} supports, {st} standing; {} drawn, {} spans of wire)", self.power_drawn.0, self.power_drawn.1);
                }
                if self.birds.count() > 0 {
                    log::info!("birds: {}", self.birds.census());
                }
                let (als, alc, alj) = self.airlife.count();
                if als > 0 {
                    log::info!("airfield life: {als} fields, {alc} aircraft, {alj} parachutists ({} drawn in {} pieces, {} as full models, nearest {:.0} m)", self.airlife.drawn.0, self.airlife.drawn.1, self.airlife_full.len(), self.airlife.nearest);
                    log::info!("airfield life: {}", self.airlife.summary(cam));
                }
                if self.trains.count() > 0 {
                    let (near, moving, held) = self.trains.census();
                    log::info!("trains {} ({} drawn in {} pieces, nearest {:.0} m; {near} within 3 km, {moving} running, {held} held up)", self.trains.count(), self.trains.drawn.0, self.trains.drawn.1, self.trains.nearest);
                }
                if self.boats.count() > 0 {
                    log::info!("boats {} ({} drawn in {} pieces, nearest {:.0} m)", self.boats.count(), self.boats.drawn.0, self.boats.drawn.1, self.boats.nearest);
                }
                self.log_details();
                let rs = self.world.ramp_summary();
                if !rs.is_empty() {
                    log::info!("ramp: {rs}");
                }
                self.log_helis();
                if self.turbines.count() > 0 {
                    let (d, h) = self.turbines.nearest(self.prev_cam);
                    log::info!("wind turbines {} near ({} standing, {} pieces drawn, nearest {:.0} m, its foot at {:.0} m)", self.turbines.count(), self.turbines.standing(), self.turbine_insts, d, h);
                }
                Some(self.shots.remove(0).1)
            }
            _ => None,
        };
        let mut rec_done = false;
        if let Some((dir, start, secs)) = &self.record {
            // The synth runs every frame so it is settled when recording starts.
            let n = (audio::Audio::RATE as f64 / REC_FPS).round() as usize;
            let samples = self.audio.as_ref().map(|a| a.take(n)).unwrap_or_default();
            if self.real >= *start {
                if shot.is_none() {
                    let _ = std::fs::create_dir_all(dir);
                    shot = Some(dir.join(format!("f{:05}.png", self.rec_n)));
                    self.rec_n += 1;
                }
                self.rec_audio.extend(samples);
                if self.real >= start + secs {
                    write_wav(&dir.join("audio.wav"), &self.rec_audio, audio::Audio::RATE);
                    rec_done = true;
                }
            }
        }
        // Scripted shots can pre-position the chase camera for the next capture.
        if let Some((_, _, Some((y, p, d)))) = self.shots.first() {
            (self.cam_yaw, self.cam_pitch, self.cam_dist) = (y.to_radians(), *p, *d);
        }
        // ... and scripted moves glide it (the latest begun holds where it ended).
        if let Some(m) = self.cam_moves.iter().rev().find(|m| self.real >= m.t0) {
            let (y, p, d) = m.at(self.real);
            (self.cam_yaw, self.cam_pitch, self.cam_dist) = (y.to_radians(), p, d);
        }
        let had_shots = shot.is_some() && self.shots.is_empty();
        let (skin_slots, skins) = if in_menu { (Vec::new(), Vec::new()) } else { self.destr.skin_draws() };
        self.r.stats[0] += now.elapsed().as_secs_f64();
        let mut bolts = Vec::new();
        if !in_menu {
            self.lightning.segments(cam, dt, &mut bolts);
        }
        if !in_menu && self.gfx.contrails {
            let apt_air: Vec<(u32, u32, u8, DVec3, DVec3)> = self
                .world
                .air_targets(cam)
                .into_iter()
                .filter_map(|t| match t.key {
                    weapons::TargetKey::Airport { apt, mover } => Some((apt, mover, t.size, t.pos, t.vel)),
                    _ => None,
                })
                .collect();
            self.contrails.step(dt, cam, &self.wx, self.doy, Some((&self.plane, !self.crashed)), &self.live.planes, &apt_air, &self.mp_players, &self.airlife.spray, &self.harvest.dust);
            self.contrails.build_draw(cam, vp, &mut self.contrail_draw);
        } else {
            if !self.gfx.contrails && self.contrails.trail_count() > 0 {
                self.contrails.clear();
            }
            self.contrail_draw.nodes.clear();
            self.contrail_draw.segs.clear();
        }
        crate::gputime::cpu("sim.contrails");
        let mut vr_orbs = Vec::new();
        if self.r.xr_active() && self.cam_mode == 1 && !self.crashed && !in_menu && self.vr.prefs.hands == vr::HandStyle::Orbs {
            let plane_base = Mat4::from_rotation_translation(self.plane.rot.as_quat(), (self.plane.model_pos() - cam).as_vec3());
            for info in self.vr_hand_orbs.into_iter().flatten() {
                let p = plane_base.transform_point3(info.body_pos);
                vr_orbs.push(vr::VrOrb {
                    pos_r: [p.x, p.y, p.z, info.radius],
                    state: [info.mode.as_shader_mode(), info.pulse, info.grip, 0.0],
                });
            }
        }
        let vr_overlay = if let (Some(out), Some(base)) = (&self.vr_menu_out, xr_base) {
            out.to_world_overlay(base, self.real as f32)
        } else {
            vr::VrOverlay::default()
        };
        let rain_drops = if in_menu || (self.cam_rain < 0.002 && self.cam_blow < 0.01) { 0 } else { render::RAIN_DROPS };
        crate::gputime::cpu("shore+fields+misc");
        let nuke_u = if in_menu { nuke::NukeUniform::default() } else { self.nukes.uniform(cam) };
        self.r.render(Frame { rain_drops, bolts, contrails: &self.contrail_draw, smoke: &self.smoke_draw, nuke: nuke_u, wake: if in_menu { None } else { self.boats.wake.frame() }, g, tiles, tess, details, photo, skins, skin_slots, fields, lights: air_lights, objs, insts, scenery, people, fg, wires, fall, near, casc_vp, casc_skip, shore: sf.step, shore_c, shore_tiles, grass, psim, sim_steps: dt > 0.0, fluid, ocean: self.world.water_in_view().then(|| self.world.ocean.uniform()), egui: Some(ui), shot, grab, cover, glow: glow_px, snow: snow_px, snow_tracks: snow_tr_uploads, xr_base, vr_orbs, vr_overlay, vr_globe, vr_vignette });
        self.finish_mcp_shots();
        if self.video.is_some() {
            self.video_after();
        }
        if (had_shots && std::env::args().any(|a| a == "--shot") && self.record.is_none()) || rec_done {
            self.quit_why = "shots or recording done";
            self.quit = true;
        }
    }
}
