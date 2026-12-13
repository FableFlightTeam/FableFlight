//! The world's smaller touches with real data behind them: the
//! lighthouses (lighthouses.rs), the floodlit stadiums and pitches
//! (stadiums.rs), the smoke and steam over chimneys, cooling towers and
//! bonfires (smoke.rs) and the harvest on the fields (harvest.rs) round the
//! camera, their census, and the camera helper for looking at them
//! (--detail-view).

use crate::*;

impl Game {
    pub(crate) fn details_level(&self) -> graphics::Level {
        self.details_level.unwrap_or(self.gfx_eff.details)
    }

    /// Gathers the lighthouses and the stadiums round the camera and stands
    /// them on the ground (`dt`: wall-clock seconds, as the terrain streams
    /// in while the game is held or paused).
    pub(crate) fn step_details(&mut self, dt: f64) {
        let level = self.details_level();
        let world = &self.world;
        let ground = |la: f64, lo: f64| world.terrain_ground(la, lo).map(|g| (g.h, g.water));
        self.lighthouses.step(dt, self.prev_cam, level, &ground);
        let ground_h = |la: f64, lo: f64| world.terrain_ground(la, lo).map(|g| g.h);
        let dark = geo::enu(self.prev_cam).2.dot(self.sun_dir()) < 0.02;
        self.stadiums.step(dt, self.prev_cam, level, &self.src, dark, self.doy, self.utc, &ground_h);
        crate::gputime::cpu("details.step");
        let env = self.smoke_env();
        self.smoke_env = Some(env);
        self.smoke.step(dt, self.prev_cam, level, &env, &self.world);
        crate::gputime::cpu("smoke.step");
    }

    /// The weather the smoke and steam are made for, round the camera: the
    /// air's temperature near the ground (from the real weather's freezing
    /// level, else the season's, with the day's swing when it is not
    /// measured), its humidity, the rain, how stable the air is, and the
    /// steady wind at a few heights.
    fn smoke_env(&self) -> smoke::Env {
        let cam = self.prev_cam;
        let (la, lo, _) = geo::pos_to_lla(cam);
        let gh = self.world.terrain_ground(la, lo).map_or(0.0, |g| g.h.max(0.0));
        let (_, local) = calendar::local_day(self.doy, self.utc, lo.to_degrees());
        // Coldest about dawn, warmest mid-afternoon: less of a swing under cloud.
        let day_swing = (std::f64::consts::TAU * (local - 15.0) / 24.0).cos() * 4.5 * (1.0 - 0.6 * self.wx.clouds as f64);
        let temp = match (self.snow, self.wx.freezing) {
            (snow::Mode::Always, _) | (_, None) => icing::oat_at(gh, snow::freezing_guess(self.snow, la.to_degrees(), self.doy)) + day_swing,
            (_, Some(f)) => icing::oat_at(gh, f),
        };
        // Dampest before dawn, driest in the afternoon (as the temperature swings), damper under cloud and in rain.
        let humid = self.wx.humidity.map(|h| h as f64).unwrap_or_else(|| {
            (0.66 - 0.2 * (std::f64::consts::TAU * (local - 15.0) / 24.0).cos() + 0.12 * self.wx.clouds as f64 + 0.3 * self.cam_rain as f64).clamp(0.3, 1.0)
        });
        let foot = geo::lla_to_pos(la, lo, gh);
        let wind = smoke::WIND_H.map(|h| self.wx.steady(foot, h));
        smoke::Env { time: self.time, doy: self.doy, utc: self.utc, temp, humid, rain: self.cam_rain as f64, stability: self.wx.stability(), wind }
    }

    /// The farming year at `p` as the terrain shader has it (season.rs `fields`).
    pub(crate) fn field_year(&self, p: DVec3) -> [f32; 4] {
        let (la, lo, _) = geo::pos_to_lla(p);
        season::fields(la.to_degrees(), lo.to_degrees(), self.doy, self.utc, self.details_level() != graphics::Level::Off)
    }

    /// The combines and ploughs at work on the fields round the camera (`dt` game seconds).
    pub(crate) fn step_harvest(&mut self, dt: f64) {
        let level = self.details_level();
        let fields = self.field_year(self.prev_cam);
        let (world, wx, time) = (&self.world, &self.wx, self.time);
        let rain = |p: DVec3| wx.rain_at(p, 0.0, time);
        let ground = |la: f64, lo: f64| world.terrain_ground(la, lo).map(|g| g.h);
        self.harvest.step(dt, self.prev_cam, level, &self.src, fields, &rain, &ground);
    }

    /// The farm machines in view, their lamps at dusk, and the fields' work
    /// done for the terrain (Globals `harvest`).
    pub(crate) fn harvest_instances(&mut self, cam: DVec3, sun_up: f64, insts: &mut Vec<(u32, render::Inst)>, lights: &mut Vec<airfield::Light>, globals: &mut [[f32; 4]; 3 * harvest::SLOTS]) {
        let level = self.details_level();
        if level == graphics::Level::Off {
            return;
        }
        // (Dust off a dry field: no rain about, and none lately.)
        let dry = self.wx.rain_at(cam, 0.0, self.time) < 0.01 && self.wx.deck < 0.05;
        let world = &self.world;
        let ground = |la: f64, lo: f64| world.terrain_ground(la, lo).map(|g| g.h);
        self.harvest.instances(cam, level, sun_up < 0.1, dry, &|rel, r| world.in_view(rel, r), &ground, insts, lights);
        self.harvest.globals(cam, globals);
    }

    /// The towers and masts in view and their lights (`sun_up`: sine of the
    /// sun's elevation at the camera); the stadiums' floodlights that light
    /// the ground go to `stadium_floods`.
    /// Then the smoke and steam plumes in view (`dt`: game seconds since the
    /// last frame; `px_angle`: a pixel's angle, rad) into `smoke_draw`, and the
    /// stacks and cooling towers drawn as solids.
    pub(crate) fn detail_instances(&mut self, cam: DVec3, sun_up: f64, dt: f64, px_angle: f64, insts: &mut Vec<(u32, render::Inst)>, lights: &mut Vec<airfield::Light>) {
        let level = self.details_level();
        let mut floods = std::mem::take(&mut self.stadium_floods);
        floods.clear();
        if level != graphics::Level::Off {
            let world = &self.world;
            self.lighthouses.instances(cam, self.time, level, sun_up < 0.05, &|rel, r| world.in_view(rel, r), insts, lights);
            self.stadiums.instances(cam, level, &|rel, r| world.in_view(rel, r), insts, lights, &mut floods);
        }
        self.stadium_floods = floods;
        crate::gputime::cpu("details.instances");
        match self.smoke_env {
            Some(mut env) if level != graphics::Level::Off => {
                env.time = self.time;
                let world = &self.world;
                self.smoke.draw(dt, cam, level, &env, px_angle, sun_up < 0.05, &|rel, r| world.in_view(rel, r), &mut self.smoke_draw, insts, lights);
            }
            _ => {
                self.smoke_draw.plumes.clear();
                self.smoke_draw.groups = [0; 3];
            }
        }
        if !self.nukes.is_empty() {
            let world = &self.world;
            let wx = &self.wx;
            self.nukes.smoke_plumes(
                cam,
                self.time,
                |p, agl| wx.steady(p, agl),
                |la, lo| world.ground(la, lo).map(|g| (g.h, g.water)),
                |rel, r| world.in_view(rel, r),
                &mut self.smoke_draw,
            );
        }
        crate::gputime::cpu("smoke.draw");
    }

    /// The census for each scripted shot.
    pub(crate) fn log_details(&self) {
        if self.night_cars > 0 {
            log::info!("car lights at night: {} sprites", self.night_cars);
        }
        let (sn, slit) = self.stadiums.census();
        if sn > 0 {
            log::info!("stadiums and floodlit pitches {sn} near, {slit} lit ({} masts drawn, {} ground floodlights)", self.stadiums.drawn.2, self.stadium_floods.len());
        }
        let (sn, working, houses, fires) = self.smoke.census();
        if sn > 0 || houses > 0 || fires > 0 {
            let d = &self.smoke.drawn;
            let e = self.smoke_env.as_ref();
            log::info!(
                "smoke: {sn} stacks and cooling towers near ({working} working, {} drawn as models), {houses} houses and {fires} bonfires burning; plumes drawn {} (wood {}, boiler {}, stacks {}, towers {}, cells {}, bonfires {}); {:.1} C, humidity {:.2}",
                self.smoke.models,
                self.smoke_draw.plumes.len(),
                d[0],
                d[1],
                d[2],
                d[3],
                d[4],
                d[5],
                e.map_or(0.0, |e| e.temp),
                e.map_or(0.0, |e| e.humid)
            );
        }
        let (fields, worked) = self.harvest.count();
        if fields > 0 {
            let d = self.harvest.drawn;
            let (dh, dp, hr) = self.harvest.due;
            log::info!("harvest: {fields} fields near, {dh} to harvest and {dp} to plough today (from {hr:.1} h), {worked} strips at work ({} combines, {} tractors drawn, nearest {:.0} m)", d.2, d.3, if d.4 < 1e9 { d.4 } else { -1.0 });
        }
        let (n, standing, nearest) = self.lighthouses.census(self.prev_cam);
        if n > 0 {
            log::info!("lighthouses {n} near ({standing} standing, nearest {nearest:.0} m; {} towers and {} lights drawn)", self.lighthouses.drawn.0, self.lighthouses.drawn.1);
        }
    }

    /// --detail-view: where to look from and at, and which way is up, for
    /// the nearest of a kind (0 a lighthouse's lamp, 1 a stadium's or a
    /// floodlit pitch's middle, 2 a stop line at traffic signals, 3 a working
    /// chimney stack or cooling tower's top, 4 a house's smoking chimney, 5 a
    /// bonfire, 6 a combine at work, 7 a tractor ploughing).
    pub(crate) fn detail_view_target(&mut self) -> Option<(DVec3, DVec3, DVec3)> {
        let [kind, yaw, pitch, dist] = self.detail_view?;
        // (The nearest to where the aircraft is when one is first found;
        // then the camera stays on it as the aircraft flies on.)
        let from = self.detail_at.unwrap_or(self.plane.pos);
        let at = match kind as i32 {
            0 => self.lighthouses.view_target(from).map(|(p, _)| p)?,
            1 => self.stadiums.view_target(from, false).map(|(p, _)| p)?,
            2 => self.world.nearest_signal(from).map(|(p, _)| p)?,
            3..=5 => self.smoke.view_target(from, kind as i32).map(|(p, _)| p)?,
            k @ (6 | 7) => {
                let world = &self.world;
                let work = if k == 6 { harvest::Work::Harvest } else { harvest::Work::Plough };
                // (This one follows the machine as it works.)
                let p = self.harvest.view_target(from, work, &|la, lo| world.terrain_ground(la, lo).map(|g| g.h))?;
                let (e, n, u) = geo::enu(p);
                let (y, pt) = (yaw.to_radians(), pitch.to_radians());
                let cam = p + (e * y.sin() * pt.cos() + n * y.cos() * pt.cos() + u * pt.sin()) * dist;
                return Some((cam, (p - cam).normalize(), u));
            }
            _ => return None,
        };
        self.detail_at = Some(at);
        let (e, n, u) = geo::enu(at);
        let (y, p) = (yaw.to_radians(), pitch.to_radians());
        let cam = at + (e * y.sin() * p.cos() + n * y.cos() * p.cos() + u * p.sin()) * dist;
        Some((cam, (at - cam).normalize(), u))
    }
}
