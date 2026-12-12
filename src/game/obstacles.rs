//! The hot-air balloons and wind turbines near the camera: flown, turned in the wind, and torn by the aircraft.

use crate::*;

impl Game {
    /// Flies the hot-air balloons (balloons.rs) of the sites near the camera,
    /// and tears the envelope of any the aircraft goes through.
    /// The wind turbines near the camera: gathered, stood on their ground.
    pub(crate) fn step_turbines(&mut self, dt: f64) {
        let world = &self.world;
        let ground = |lat: f64, lon: f64| world.ground(lat, lon).map(|g| (g.h, g.water));
        self.turbines.step(dt, self.prev_cam, self.turbines_level.unwrap_or(self.gfx_eff.turbines), &ground);
        let ground_h = |lat: f64, lon: f64| world.ground(lat, lon).map(|g| g.h);
        self.power.step(dt, self.prev_cam, self.power_level.unwrap_or(self.gfx_eff.power), &ground_h);
    }

    /// The wind the turbines turn in: at 100 m over the camera.
    pub(crate) fn turbine_wind(&self, at: DVec3) -> turbines::Wind {
        let w = self.wx.steady(at, 100.0);
        turbines::Wind { dir: w, speed: w.length() }
    }

    pub(crate) fn step_balloons(&mut self, dt: f64) {
        let level = self.balloons_level.unwrap_or(self.gfx_eff.balloons);
        let world = &self.world;
        let wx = &self.wx;
        let ground = |p: DVec3| {
            let (la, lo, _) = geo::pos_to_lla(p);
            world.ground(la, lo).map(|g| g.h)
        };
        let wind = |p: DVec3, agl: f64| wx.steady(p, agl);
        // Balloons go up in calm, dry air only: under about 5 m/s at the ground, no rain.
        let calm = |p: DVec3| wx.steady(p, 10.0).length() < 5.0 && wx.rain < 0.05 && wx.storms < 0.2;
        let env = balloons::Env { ground: &ground, wind: &wind, calm: &calm };
        // (Odd years for the festivals that are held every other year.)
        let year = 1970 + std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() / 31_556_952);
        self.balloons.step(dt, self.prev_cam, level, self.utc, self.doy, year % 2 == 1, &env);
        if !self.crashed && self.mode == Mode::Fly {
            let p = self.plane.pos;
            if let Some(at) = self.balloons.hit(p - self.plane.vel * dt, p, 4.0) {
                log::info!("balloon struck at {:.0} m", (at - p).length());
                if let Some(a) = self.audio.as_mut() {
                    a.event(audio::Event::Bump(0.6));
                }
                self.flash.push((t!("game.balloon_strike").to_string(), self.real));
            }
        }

    }
}
