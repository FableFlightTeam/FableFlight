//! The emergency and police helicopters (helis.rs): moved on with what the
//! world tells them (the ground and the roofs to land on, the player to keep
//! clear of), drawn with their lights; their census for the log and the
//! camera on one (--heli-view). They come with the airfield life's setting.

use crate::*;

impl Game {
    pub(crate) fn step_helis(&mut self, dt: f64, in_menu: bool) {
        let level = self.airlife_level();
        let world = &self.world;
        // The height to land on: the ground, or a roof (not a bridge's deck).
        let spot = |la: f64, lo: f64| {
            let g = world.ground(la, lo)?;
            match world.building(la, lo).filter(|b| !b.bridge && b.top > g.h + 1.0) {
                Some(b) => Some((b.top, false, true)),
                None => Some((g.h, g.water, false)),
            }
        };
        let player = (!self.crashed && !in_menu).then_some((self.plane.pos, self.plane.vel, self.plane.on_ground));
        let env = helis::Env { player, spot: &spot };
        self.helis.step(dt, self.prev_cam, level, &self.src, &env);
    }

    /// The helicopters in view and their lights; at night their landing
    /// lights and searchlights on the ground (with the stadiums' floodlights).
    pub(crate) fn heli_instances(&mut self, cam: DVec3, night: bool, insts: &mut Vec<(u32, render::Inst)>, lights: &mut Vec<airfield::Light>) {
        let level = self.airlife_level();
        let world = &self.world;
        self.helis.instances(cam, level, night, &|rel, r| world.in_view(rel, r), insts, lights, &mut self.stadium_floods);
    }

    pub(crate) fn log_helis(&self) {
        if self.helis.count() > 0 || self.heli_view.is_some() {
            log::info!("helicopters {} ({} drawn in {} pieces, nearest {:.0} m): {}", self.helis.count(), self.helis.drawn.0, self.helis.drawn.1, self.helis.nearest, self.helis.summary());
        }
    }
}
