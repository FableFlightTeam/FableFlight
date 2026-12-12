//! The ramp's vehicles at the big airports round the camera (ramp.rs):
//! moved on with the airport traffic they serve (world.rs keeps them with
//! each airfield), drawn with their beacons, and the camera helper for
//! --ramp-view.

use crate::*;

impl Game {
    /// As the airfield life is set, unless --ramp says otherwise.
    pub(crate) fn ramp_level(&self) -> graphics::Level {
        self.ramp_level.unwrap_or_else(|| self.airlife_level())
    }

    /// Moves the ramp's vehicles on (and brings them out, or puts them away).
    pub(crate) fn step_ramps(&mut self, dt: f32, focus: DVec3, in_menu: bool) {
        let cap = ramp::caps(self.ramp_level());
        // Clear of the player's aircraft by its half span and a margin.
        let player = (!self.crashed && !in_menu).then(|| (self.plane.pos, (self.spec.span * 0.5) as f32 + 10.0));
        self.world.update_ramps(dt, &cap, player, focus);
    }

    pub(crate) fn ramp_instances(&self, cam: DVec3, night: bool, insts: &mut Vec<(u32, render::Inst)>, lights: &mut Vec<airfield::Light>) {
        let cap = ramp::caps(self.ramp_level());
        if cap.fields > 0 {
            self.world.ramp_instances(cam, self.time, night, &cap, insts, lights);
        }
    }

    /// --ramp-view: the camera on the nearest vehicle of a kind.
    pub(crate) fn ramp_view_target(&self) -> Option<(DVec3, DVec3, DVec3)> {
        let [kind, yaw, pitch, dist] = self.ramp_view?;
        let (p, f, size) = self.world.ramp_view_target(kind as i32, self.plane.pos)?;
        let u = p.normalize();
        let f = (f - u * f.dot(u)).normalize_or(f);
        let r = f.cross(u).normalize();
        let (y, pt) = (yaw.to_radians(), pitch.to_radians());
        let at = p + u * (0.2 * size);
        let cam = at + (f * y.cos() * pt.cos() + r * y.sin() * pt.cos() + u * pt.sin()) * dist;
        Some((cam, (at - cam).normalize(), u))
    }
}
