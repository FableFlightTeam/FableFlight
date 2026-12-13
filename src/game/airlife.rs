//! Life at the small airfields round the camera (airlife.rs): moved on
//! with what the world tells it (the weather, the thermals, the ground, the
//! airport traffic at the same fields, the player), drawn with its lights;
//! the nearest circuit aircraft drawn as the game's own C172 and DR400 when
//! that model is loaded already (the player's own type, or another player's),
//! as the other players are drawn (game/multiplayer.rs).

use crate::*;

impl Game {
    pub(crate) fn airlife_level(&self) -> graphics::Level {
        self.airlife_level.unwrap_or(self.gfx_eff.airlife)
    }

    /// Moves the airfield life on (and sends new aircraft up where they are wanted).
    pub(crate) fn step_airlife(&mut self, dt: f64, in_menu: bool) {
        let level = self.airlife_level();
        let world = &self.world;
        let wx = &self.wx;
        let t = self.time;
        let thermal = |p: DVec3, agl: f64| wx.thermal(p, agl, t);
        let ground = |la: f64, lo: f64| world.ground(la, lo).map(|g| g.h);
        // The airport traffic at the same field: its runway, someone on it, its arrivals on final.
        let others = |idx: u32| {
            let f = world.airfield(idx)?;
            let g = &f.geo;
            let tr = &f.traffic;
            let mut o = airlife::Others { active: tr.active, ..Default::default() };
            for m in &tr.movers {
                match m.phase {
                    traffic::Phase::Roll | traffic::Phase::Rollout => o.on_runway = true,
                    traffic::Phase::Final => {
                        if let Some((ri, re)) = tr.active {
                            let (thr, d) = g.runways[ri].end(re);
                            let out = (thr - m.pos).dot(d);
                            o.final_at = Some(o.final_at.map_or(out, |x: f32| x.min(out)));
                        }
                    }
                    _ => {}
                }
            }
            Some(o)
        };
        let player = (!self.crashed && !in_menu).then_some(airlife::Player { pos: self.plane.pos, vel: self.plane.vel, ground: self.plane.on_ground });
        let env = airlife::Env {
            utc: self.utc,
            doy: self.doy,
            wind_from: wx.wind_from as f32,
            wind: wx.wind as f32,
            rain: wx.rain,
            storms: wx.storms,
            clouds: wx.clouds,
            sun: self.sun_dir(),
            thermal: &thermal,
            ground: &ground,
            player,
            others: &others,
        };
        self.airlife.step(dt, self.prev_cam, level, &self.src, &env);
    }

    /// The airfield life in view, its lights and its people; the nearest
    /// circuit aircraft as the game's own models (into `objs`).
    pub(crate) fn airlife_instances(&mut self, cam: DVec3, dt: f64, night: bool, insts: &mut Vec<(u32, render::Inst)>, lights: &mut Vec<airfield::Light>, people: &mut Vec<(u32, render::Inst)>, objs: &mut Vec<DrawObj>) {
        let level = self.airlife_level();
        if level == graphics::Level::Off {
            return;
        }
        let mut drawn = std::mem::take(&mut self.airlife_full);
        drawn.clear();
        let full = std::mem::take(&mut self.airlife.full);
        for f in &full {
            let spec: &'static aircraft::Spec = aircraft::BUILTIN[f.kind as usize];
            // (Only a model already loaded, the player's own or one the other
            // players brought: loading one would stall a frame for most of a second.)
            if spec.rocket().is_some() || !(std::ptr::eq(spec, self.spec) || self.hangar.iter().any(|l| std::ptr::eq(l.spec, spec))) {
                continue;
            }
            let (model, mesh, cut, inner) = if std::ptr::eq(spec, self.spec) {
                (&self.model, &self.piece_mesh, &self.piece_cut, &self.piece_inner)
            } else {
                let Some(l) = self.hangar.iter().find(|l| std::ptr::eq(l.spec, spec)) else { continue };
                (&l.model, &l.piece_mesh, &l.piece_cut, &l.piece_inner)
            };
            // (The cabin's insides only close up; room for the rest, or it stays the instanced model.)
            let close = f.dist < 25.0;
            let n = model.pieces.iter().enumerate().filter(|(i, _)| close || !inner[*i]).count();
            if objs.len() + n + 48 > render::MAX_OBJS as usize {
                continue;
            }
            let pup = self.airlife_puppets.entry(f.id).or_insert_with(|| Plane::spawn(spec, 0.0, 0.0, 1000.0, 0.0, 50.0));
            if !std::ptr::eq(pup.spec, spec) {
                *pup = Plane::spawn(spec, 0.0, 0.0, 1000.0, 0.0, 50.0);
            }
            // The body frame's origin is above where the wheels touch.
            let below = -spec.gear.iter().map(|l| l.at.y - l.wheel_r).fold(0.0, f64::min);
            pup.rot = f.rot;
            pup.pos = f.pos + f.rot * DVec3::new(0.0, below, 0.0);
            pup.flaps = f.flaps as f64;
            pup.gear = 1.0;
            pup.gear_down = true;
            pup.throttle = f.throttle as f64;
            pup.on_ground = f.ground;
            pup.prop_rate = 75.0 + 200.0 * pup.throttle;
            pup.prop = (pup.prop + pup.prop_rate * dt).rem_euclid(std::f64::consts::TAU * 1000.0);
            pup.t += dt;
            let mut pose = std::mem::take(&mut self.airlife_pose);
            pup.pose_into(&model.pieces, &mut pose);
            let base = Mat4::from_rotation_translation(pup.rot.as_quat(), (pup.pos - cam).as_vec3());
            let blur = ((pup.prop_rate - 30.0) / 25.0).clamp(0.0, 1.0) as f32;
            let tl = self.time + f.id as f64 * 0.37;
            let strobe = { let s = tl.rem_euclid(1.3); if s < 0.045 || (s > 0.16 && s < 0.2) { 1.0 } else { 0.0 } };
            let beacon = (1.0 - ((tl * 1.1).rem_euclid(1.0) - 0.15).abs() * 7.0).max(0.0) as f32;
            let mut params = [[0.0f32; 4]; 6];
            params[5] = [1000.0, if f.ground { 0.0 } else { strobe }, beacon, if night && f.landing_light { 1.0 } else { 0.0 }];
            for (i, p) in model.pieces.iter().enumerate() {
                let hide = match p.vis {
                    airframe::Vis::Always => false,
                    airframe::Vis::SlowProp => blur >= 1.0,
                    airframe::Vis::FastProp => blur <= 0.0,
                    airframe::Vis::Chute => true,
                };
                if hide || (!close && inner[i]) {
                    continue;
                }
                objs.push(DrawObj { mesh: mesh[i], model: base * pose[i], tint: [blur, 0.0, 0.0, 0.0], glow: [0.0, spec.id as f32, 0.0, 0.0], params, cast: 0b11, glass: p.glass, cut: cut[i], cabin: [1.0, 0.0, 0.0, 0.0], ..DrawObj::DEFAULT });
            }
            self.airlife_pose = pose;
            drawn.push(f.id);
        }
        self.airlife.full = full;
        // Puppets of aircraft no longer near are let go.
        if self.airlife_puppets.len() > 4 {
            let keep: Vec<u32> = self.airlife.full.iter().map(|f| f.id).collect();
            self.airlife_puppets.retain(|id, _| keep.contains(id));
        }
        let world = &self.world;
        self.airlife.instances(cam, level, night, &drawn, &|rel, r| world.in_view(rel, r), insts, people, lights);
        self.airlife_full = drawn;
    }
}
