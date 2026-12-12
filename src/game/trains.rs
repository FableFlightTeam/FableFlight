//! The trains on the railways near the camera (trains.rs): run on the
//! track, drawn with their lights.

use crate::*;

impl Game {
    pub(crate) fn trains_level(&self) -> graphics::Level {
        self.trains_level.unwrap_or(self.gfx_eff.trains)
    }

    /// Moves the trains on (and sends new ones out where they are not seen).
    pub(crate) fn step_trains(&mut self, dt: f64) {
        let level = self.trains_level();
        let world = &self.world;
        self.trains.step(dt, self.prev_cam, level, &self.src, self.utc, self.doy, &|rel, r| world.in_view(rel, r));
    }

    /// The trains in view, and their lights at night.
    pub(crate) fn train_instances(&mut self, cam: DVec3, night: bool, insts: &mut Vec<(u32, render::Inst)>, lights: &mut Vec<airfield::Light>) {
        if self.trains_level() == graphics::Level::Off {
            return;
        }
        let world = &self.world;
        self.trains.instances(cam, night, &|rel, r| world.in_view(rel, r), insts, lights);
    }
}
