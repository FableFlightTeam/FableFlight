//! The boats and ships on the water near the camera (boats.rs): sailed and
//! timetabled, drawn with their lights, their wakes put on the water.

use crate::*;

impl Game {
    pub(crate) fn boats_level(&self) -> graphics::Level {
        self.boats_level.unwrap_or(self.gfx_eff.boats)
    }

    /// What the boats need from the world, at the camera.
    fn boat_env<'a>(world: &'a world::World, wx: &weather::Weather, cam: DVec3, utc: f64, doy: f64, ground: &'a dyn Fn(f64, f64) -> Option<(f64, bool)>) -> boats::Env<'a> {
        let w = wx.steady(cam, 10.0);
        let (e, n, _) = geo::enu(cam);
        let _ = world;
        boats::Env { ground, wind: DVec2::new(w.dot(e), w.dot(n)), rain: wx.rain as f64, storms: wx.storms as f64, utc, doy }
    }

    /// Moves the boats on (ferries and ships by the clock, small craft sailed).
    pub(crate) fn step_boats(&mut self, dt: f64) {
        let level = self.boats_level();
        let world = &self.world;
        let ground = |la: f64, lo: f64| world.terrain_ground(la, lo).map(|g| (g.h, g.water));
        let env = Self::boat_env(world, &self.wx, self.prev_cam, self.utc, self.doy, &ground);
        self.boats.step(dt, self.prev_cam, level, &self.src, &env);
    }

    /// The boats in view, their lights, and their wakes for this frame;
    /// returns the wake field's globals.
    pub(crate) fn boat_instances(&mut self, cam: DVec3, dt: f64, night: bool, insts: &mut Vec<(u32, render::Inst)>, lights: &mut Vec<airfield::Light>) -> [[f32; 4]; 4] {
        if self.boats_level() == graphics::Level::Off {
            return self.boats.wake.off();
        }
        let world = &self.world;
        let ground = |la: f64, lo: f64| world.terrain_ground(la, lo).map(|g| (g.h, g.water));
        let env = Self::boat_env(world, &self.wx, cam, self.utc, self.doy, &ground);
        self.boats.instances(cam, dt, night, &env, &|rel, r| world.in_view(rel, r), insts, lights);
        self.boats.wake.finish(dt)
    }
}
