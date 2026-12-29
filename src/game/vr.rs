//! OpenXR hand controls, floating labels, and controller-driven menus.

use crate::*;

pub(crate) fn tessellate_vr_labels(
    ctx: &egui::Context,
    labels: Vec<(Vec3, Vec3, Vec3, f32, Vec<egui::Shape>)>,
    pixels_per_point: f32,
) -> vr::VrGlobeLabels {
    let labels = labels
        .into_iter()
        .map(|(rel_pos, right, up, scale, shapes)| {
            let clipped = shapes
                .into_iter()
                .map(|shape| egui::epaint::ClippedShape {
                    clip_rect: egui::Rect::EVERYTHING,
                    shape,
                    transform_after_tessellation: egui::emath::TSTransform::IDENTITY,
                })
                .collect();
            let primitives = ctx.tessellate(clipped, pixels_per_point);
            vr::VrGlobeLabel {
                rel_pos,
                right,
                up,
                scale,
                primitives,
            }
        })
        .collect();
    vr::VrGlobeLabels {
        labels,
        pixels_per_point,
    }
}

impl Game {
    fn vr_action_label<'a>(&self, id: &'a str) -> &'a str {
        match id {
            "flaps_up" if self.spec.lever.is_some() => t!("game.raise_nose_visor"),
            "flaps_down" if self.spec.lever.is_some() => t!("game.lower_nose_visor"),
            "speedbrake" if self.spec.chute.is_some() => t!("game.drag_chute"),
            "ignition" if self.spec.id == 11 => t!("game.condition_levers"),
            "canopy" if self.spec.id == 11 => t!("game.cargo_ramp_door"),
            "master" if self.spec.motor().is_some() => t!("game.engine_master"),
            "ignition" if self.spec.motor().is_some() => t!("game.igniter_idle"),
            "starter" if self.spec.motor().is_some() => t!("game.turbopump_idle"),
            "stage" if self.spec.motor().is_some() => t!("game.ventral_jettison"),
            // (The Huey's: what its switches are called.)
            "eng1_up" | "eng1_down" if self.spec.id == 19 => t!("game.uh1_throttle"),
            "gen_1" if self.spec.id == 19 => t!("game.uh1_main_gen"),
            "gen_2" if self.spec.id == 19 => t!("game.uh1_stby_gen"),
            "sas" if self.spec.id == 19 => t!("game.uh1_force_trim"),
            "starter" if self.spec.id == 19 => t!("game.uh1_start_trigger"),
            "ignition" if self.spec.id == 15 => t!("game.engine_masters"),
            "starter" if self.spec.id == 15 => t!("game.eng_start_selector"),
            "battery_l" if self.spec.id == 15 => t!("game.a380_bat1"),
            "battery_r" if self.spec.id == 15 => t!("game.a380_bat2"),
            _ => bind::ACTIONS
                .iter()
                .find(|a| a.id == id)
                .map(|a| a.label())
                .unwrap_or_else(|| aircraft::c172::cabin::action_label(id)),
        }
    }

    fn vr_target_label(
        &self,
        target: vr_cockpit::VrHandTarget,
    ) -> Option<(String, Option<String>)> {
        match target {
            vr_cockpit::VrHandTarget::Yoke => Some((t!("game.vr_yoke").into(), None)),
            vr_cockpit::VrHandTarget::Stick => Some((t!("game.vr_stick").into(), None)),
            vr_cockpit::VrHandTarget::Hotspot(i) => {
                let h = self.cockpit_controls.get(i)?.0;
                let title = if let Some((up, _)) = h.wheel {
                    match up {
                        "throttle_up" => t!("game.vr_throttle"),
                        "mixture_rich" => t!("game.vr_mixture"),
                        "prop_up" => t!("game.vr_propeller"),
                        "cowl_open" => t!("game.vr_cowl_flaps"),
                        "flaps_up" if self.spec.lever.is_some() => t!("game.vr_nose_visor"),
                        "flaps_up" => t!("game.vr_flaps"),
                        "trim_down" => t!("game.vr_pitch_trim"),
                        "obs_right" => t!("game.vr_obs"),
                        "ap_hdg_right" => t!("game.vr_heading_bug"),
                        "ap_alt_up" => t!("game.vr_altitude_preselect"),
                        "ap_vs_up" => t!("game.vr_vertical_speed"),
                        "ap_spd_up" => t!("game.vr_speed_target"),
                        "nav_next" => t!("game.vr_nav_radio"),
                        "adf_next" => t!("game.vr_adf_radio"),
                        "fuel_next" => t!("game.vr_fuel_selector"),
                        _ => self.vr_action_label(up),
                    }
                    .to_string()
                } else if let Some(id) = h.click {
                    if id == "ignition" && self.spec.is_jet() {
                        t!("game.vr_fuel_control").to_string()
                    } else if id == "ignition" && h.hold == Some("starter") {
                        t!("game.vr_magnetos_starter").to_string()
                    } else {
                        self.vr_action_label(id).to_string()
                    }
                } else if let Some(id) = h.hold {
                    self.vr_action_label(id).to_string()
                } else {
                    return None;
                };
                let state = h
                    .click
                    .or(h.wheel.map(|w| w.0))
                    .or(h.hold)
                    .and_then(|id| self.hot_state(id));
                Some((title, state))
            }
        }
    }

    pub(super) fn vr_cockpit_labels(
        &self,
        ctx: &egui::Context,
        cam: DVec3,
    ) -> Vec<(Vec3, Vec3, Vec3, f32, Vec<egui::Shape>)> {
        use egui::{Align2, Color32, CornerRadius, Stroke};
        if !self.r.xr_active()
            || self.cam_mode != 1
            || self.crashed
            || self.vr_menu_kind().is_some()
        {
            return Vec::new();
        }
        let mut items: Vec<(vr_cockpit::VrHandTarget, vr_cockpit::HandMode, Vec3, u32)> =
            Vec::new();
        for orb in self.vr_hand_orbs.into_iter().flatten() {
            let Some(target) = orb.target else { continue };
            if orb.mode == vr_cockpit::HandMode::Idle {
                continue;
            }
            if matches!(
                target,
                vr_cockpit::VrHandTarget::Yoke | vr_cockpit::VrHandTarget::Stick
            ) && orb.mode == vr_cockpit::HandMode::Active
            {
                continue;
            }
            let base = orb.target_pos.unwrap_or(orb.body_pos);
            let anchor_body = Vec3::new(base.x, base.y.max(orb.body_pos.y) + 0.052, base.z);
            if let Some(existing) = items.iter_mut().find(|e| e.0 == target) {
                existing.2 =
                    (existing.2 * existing.3 as f32 + anchor_body) / (existing.3 + 1) as f32;
                existing.3 += 1;
                if orb.mode == vr_cockpit::HandMode::Active {
                    existing.1 = vr_cockpit::HandMode::Active;
                }
            } else {
                items.push((target, orb.mode, anchor_body, 1));
            }
        }
        if items.is_empty() {
            return Vec::new();
        }
        let plane_base = Mat4::from_rotation_translation(
            self.plane.rot.as_quat(),
            (self.plane.model_pos() - cam).as_vec3(),
        );
        let world_up = self.plane.up().as_vec3();
        let fallback_right = self.plane.right().as_vec3();
        let painter = ctx.layer_painter(egui::LayerId::background());
        let mut out = Vec::with_capacity(items.len());
        for (target, mode, anchor_body, _) in items {
            let Some((title, state)) = self.vr_target_label(target) else {
                continue;
            };
            let rel_pos = plane_base.transform_point3(anchor_body);
            let Some((right, up, scale)) =
                vr::cockpit_label_basis(rel_pos, world_up, fallback_right)
            else {
                continue;
            };
            let active = mode == vr_cockpit::HandMode::Active;
            let accent = if active {
                Color32::from_rgba_unmultiplied(45, 225, 255, 240)
            } else {
                Color32::from_rgba_unmultiplied(255, 212, 82, 235)
            };
            let bg = Color32::from_rgba_unmultiplied(12, 16, 22, 222);
            let title_g = painter.layout_no_wrap(title, menu::semibold(15.0), Color32::WHITE);
            let state_g = state.map(|s| painter.layout_no_wrap(s, menu::medium(13.5), accent));
            let pad_x = 10.0f32;
            let pad_y = 6.0f32;
            let line_gap = 2.0f32;
            let stem_h = 7.0f32;
            let content_w = title_g
                .size()
                .x
                .max(state_g.as_ref().map_or(0.0, |g| g.size().x));
            let content_h =
                title_g.size().y + state_g.as_ref().map_or(0.0, |g| line_gap + g.size().y);
            let box_w = content_w + pad_x * 2.0;
            let box_h = content_h + pad_y * 2.0;
            let rect = egui::Rect::from_min_max(
                egui::pos2(-box_w * 0.5, -(stem_h + box_h)),
                egui::pos2(box_w * 0.5, -stem_h),
            );
            let mut shapes = Vec::with_capacity(5);
            shapes.push(egui::Shape::rect_filled(rect, CornerRadius::same(6), bg));
            shapes.push(egui::Shape::rect_stroke(
                rect,
                CornerRadius::same(6),
                Stroke::new(1.3, accent),
                egui::StrokeKind::Inside,
            ));
            shapes.push(egui::Shape::convex_polygon(
                vec![
                    egui::pos2(-5.5, -stem_h),
                    egui::pos2(5.5, -stem_h),
                    egui::pos2(0.0, 0.0),
                ],
                accent,
                Stroke::NONE,
            ));
            let title_pos = Align2::CENTER_TOP
                .anchor_size(egui::pos2(0.0, rect.top() + pad_y), title_g.size())
                .min;
            let title_h = title_g.size().y;
            shapes.push(egui::Shape::galley(title_pos, title_g, Color32::WHITE));
            if let Some(sg) = state_g {
                let state_pos = Align2::CENTER_TOP
                    .anchor_size(
                        egui::pos2(0.0, rect.top() + pad_y + title_h + line_gap),
                        sg.size(),
                    )
                    .min;
                shapes.push(egui::Shape::galley(state_pos, sg, accent));
            }
            out.push((rel_pos, right, up, scale, shapes));
        }
        out
    }

    pub(super) fn vr_menu_kind(&self) -> Option<vr_menu::MenuKind> {
        if !self.r.xr_active() {
            return None;
        }
        if self.mode == Mode::Menu {
            Some(if self.menu.screen.globe() {
                vr_menu::MenuKind::Globe
            } else {
                vr_menu::MenuKind::FullScreen
            })
        } else if self.pause_open
            || self.info_open
            || self.goto_open
            || self.loading.is_some()
            || self.radial.open
            || self.show_help
            || self.minimap.full
            || self.crashed
            || self.wreck_t > 2.0
        {
            Some(vr_menu::MenuKind::InFlight)
        } else {
            None
        }
    }

    pub(super) fn step_vr_menu(&mut self, dt: f64) {
        let hands = self.r.xr_hands();
        let Some(kind) = self.vr_menu_kind() else {
            self.vr_menu.reset(hands);
            self.vr_menu_events.clear();
            self.vr_menu_pointer = None;
            self.vr_menu_out = None;
            return;
        };
        let w = self.r.config.width.max(1) as f32;
        let h = self.r.config.height.max(1) as f32;
        let ppp = self.egui_ctx.pixels_per_point().max(0.5);
        let head_pos = self.r.xr_head_pose().map(|(p, _)| p).unwrap_or(Vec3::ZERO);
        let globe = (kind == vr_menu::MenuKind::Globe).then(|| vr_menu::GlobeView {
            lat: self.menu.lat,
            lon: self.menu.lon,
            alt: self.menu.alt,
            picked: self.menu.pick,
            head_pos,
        });
        let egui_ctx = &self.egui_ctx;
        let is_over_ui = |pos: egui::Pos2| -> bool {
            if egui_ctx.egui_is_using_pointer() {
                return true;
            }
            egui_ctx
                .layer_id_at(pos)
                .is_some_and(|l| l.order != egui::Order::Background)
        };
        let mut out = self
            .vr_menu
            .step(dt, kind, hands, w, h, ppp, globe, is_over_ui);
        self.vr_menu_events.append(&mut out.egui_events);
        self.vr_menu_pointer = out.pointer_logical.map(|p| (p, out.trigger_down));
        for cmd in &out.haptics {
            self.r
                .xr_apply_haptic(cmd.hand, cmd.amplitude, cmd.frequency, cmd.duration_ns);
        }
        if self.mode == Mode::Menu && self.menu.screen.globe() {
            if let Some((dx, dy)) = out.globe_drag {
                self.menu.drag(dx, dy, h as f64, 60f64.to_radians());
            }
            if out.globe_zoom.abs() > 1e-6 {
                self.menu.zoom(out.globe_zoom);
            }
            if let Some((lat, lon)) = out.globe_pick {
                let snapped_airport = if self.menu.alt < 450_000.0 {
                    let db = airports::Db::get();
                    let snap_m = (self.menu.alt * 0.025).clamp(1_500.0, 28_000.0);
                    db.near(lat, lon, snap_m)
                        .into_iter()
                        .find(|&(i, _)| {
                            let a = &db.apts[i as usize];
                            a.any_paved()
                                && !(a.kind < 1 && self.menu.alt > 60_000.0)
                                && !(a.kind < 2 && self.menu.alt > 200_000.0)
                        })
                        .map(|(i, _)| i)
                } else {
                    None
                };
                if let Some(i) = snapped_airport {
                    let double = self.real - self.last_click < 0.55;
                    self.last_click = self.real;
                    if double && self.menu.airport == Some(i) {
                        self.begin();
                    } else {
                        self.choose_airport(i);
                    }
                } else {
                    let double = self.real - self.last_click < 0.55;
                    self.last_click = self.real;
                    let same_spot = self.menu.pick.is_some_and(|(plat, plon)| {
                        let tol = (self.menu.alt / 200_000.0).clamp(0.05, 6.0);
                        (lat - plat).hypot(lon - plon) < tol
                    });
                    if double && same_spot {
                        self.begin();
                    } else {
                        self.pick(lat, lon);
                    }
                }
            }
        }
        if out.menu {
            if self.mode == Mode::Menu {
                self.menu_back();
            } else if self.loading.is_some() {
                self.finish_loading();
            } else if self.pause_open {
                if self.pause_page != menu::Page::Game {
                    self.pause_page = menu::Page::Game;
                    self.pad_home = true;
                } else {
                    self.set_pause_menu(false);
                }
            } else {
                self.set_pause_menu(true);
            }
        } else if out.back {
            if self.mode == Mode::Menu {
                self.menu_back();
            } else if self.loading.is_some() {
                self.finish_loading();
            } else if self.goto_open {
                self.goto_open = false;
            } else if self.show_help {
                self.show_help = false;
            } else if self.minimap.full {
                self.minimap.full = false;
            } else if self.radial.open {
                self.radial.open = false;
            } else if self.info_open {
                self.info_open = false;
            } else if self.pause_open {
                if self.pause_page != menu::Page::Game {
                    self.pause_page = menu::Page::Game;
                    self.pad_home = true;
                } else {
                    self.set_pause_menu(false);
                }
            } else if self.crashed || self.wreck_t > 2.0 {
                self.set_pause_menu(true);
            }
        }
        if out.recenter {
            self.r.recenter_vr();
            self.status = "VR view recentered".into();
            self.status_until = self.real + 3.0;
        }
        self.vr_menu_out = Some(out);
    }

    pub(super) fn vr_ui_finish(&mut self, ctx: &egui::Context) {
        if !self.r.xr_active() {
            return;
        }
        self.vr_menu.draw_vr_keyboard(ctx);
        if let Some((pos, down)) = self.vr_menu_pointer {
            vr_menu::VrMenu::draw_mirror_dot(ctx, Some(pos), down);
        }
    }

    pub(crate) fn vr_seat_eye(&self) -> Vec3 {
        let base = self
            .spec
            .eye2
            .filter(|_| self.head.rear)
            .unwrap_or(self.spec.eye);
        base + self.vr.seat_offset
    }

    pub(crate) fn nudge_vr_seat(&mut self, delta: Vec3) {
        self.vr.nudge_seat(delta);
        self.show_vr_seat_status();
    }

    pub(crate) fn reset_vr_seat(&mut self) {
        self.vr.reset_seat();
        self.status = "VR seat reset".into();
        self.status_until = self.real + 3.0;
    }

    fn show_vr_seat_status(&mut self) {
        let o = self.vr.seat_offset;
        let fwd_cm = (-o.z * 100.0).round() as i32;
        let up_cm = (o.y * 100.0).round() as i32;
        let right_cm = (o.x * 100.0).round() as i32;
        let mut parts = Vec::new();
        if fwd_cm != 0 {
            parts.push(if fwd_cm > 0 {
                format!("{} cm fwd", fwd_cm)
            } else {
                format!("{} cm back", -fwd_cm)
            });
        }
        if up_cm != 0 {
            parts.push(if up_cm > 0 {
                format!("{} cm up", up_cm)
            } else {
                format!("{} cm down", -up_cm)
            });
        }
        if right_cm != 0 {
            parts.push(if right_cm > 0 {
                format!("{} cm right", right_cm)
            } else {
                format!("{} cm left", -right_cm)
            });
        }
        self.status = if parts.is_empty() {
            "VR seat: default".into()
        } else {
            format!("VR seat: {}", parts.join(", "))
        };
        self.status_until = self.real + 3.0;
    }

    /// Pauses the flight when the headset loses focus: taken off, or its
    /// system menu opened (Settings › VR).
    pub(crate) fn vr_focus_pause(&mut self) {
        let focused = self.r.xr_focused();
        if self.vr.was_focused && !focused && self.vr.prefs.auto_pause && self.mode == Mode::Fly && !self.crashed && !self.pause_open {
            self.set_pause_menu(true);
            self.status = t!("vr.paused_headset").into();
            self.status_until = self.real + 5.0;
        }
        self.vr.was_focused = focused;
    }

    pub(super) fn vr_controls(&mut self, dt: f64, c: &mut Controls) {
        if self.vr_cockpit.grab_flight_controls != self.vr.prefs.grab_flight_controls {
            self.vr_cockpit.grab_flight_controls = self.vr.prefs.grab_flight_controls;
            self.vr_cockpit.cancel_grabs();
        }
        if !self.r.xr_active() {
            self.vr_hand_orbs = [None; 2];
            return;
        }
        let raw_hands = self.r.xr_hands();
        if self.vr_menu_kind().is_some() {
            self.vr_cockpit.cancel_grabs();
            self.vr_cockpit.sync_buttons(raw_hands);
            self.vr_hand_orbs = [None; 2];
            return;
        }
        let seat_eye = self.vr_seat_eye();
        let pose = self.plane.pose(&self.model.pieces);
        let hs = self.cockpit_hotspots(&pose);
        let can_interact =
            self.mode == Mode::Fly && self.cam_mode == 1 && !self.pause_open && !self.crashed;
        let snap = vr_cockpit::AircraftSnapshot {
            pitch: self.plane.stick.x,
            roll: self.plane.stick.z,
            throttle: self.plane.throttle,
            mixture: self.plane.mixture,
            propeller: self.plane.propeller,
            cowl_flaps: self.plane.cowl_flaps,
            flap_set: self.plane.flap_set,
            max_flap_notch: self.spec.max_notch(),
            real_boost: self.spec.real_boost(),
        };
        let out = self.vr_cockpit.step(
            dt,
            seat_eye,
            raw_hands,
            &self.model.pieces,
            &pose,
            &self.cockpit_controls,
            &hs,
            snap,
            can_interact,
        );
        self.vr_hand_orbs = out.orbs;
        if let Some(p) = out.pitch {
            c.pitch = p;
        }
        if let Some(r) = out.roll {
            c.roll = r;
        }
        if let Some(y) = out.yaw {
            if c.yaw == 0.0 {
                c.yaw = y;
            }
        }
        if let Some(t) = out.throttle_set {
            c.throttle_set = Some(t);
            self.ap.at = false;
        }
        if out.boost && (self.arcade || self.spec.real_boost()) {
            c.boost = true;
        }
        if out.brake {
            c.brake = true;
        }
        if out.brake_left > 0.0 {
            c.brake_left = c.brake_left.max(out.brake_left);
        }
        if out.brake_right > 0.0 {
            c.brake_right = c.brake_right.max(out.brake_right);
        }
        if out.starter {
            c.starter = true;
        }
        if out.reverse {
            c.reverse = true;
        }
        if let Some(m) = out.mixture_set {
            if !self.spec.is_jet() {
                self.plane.mixture = m;
            }
        }
        if let Some(p) = out.prop_set {
            self.plane.propeller = p;
        }
        if let Some(cf) = out.cowl_set {
            self.plane.cowl_flaps = cf;
        }
        if out.trim_delta != 0.0 && can_interact {
            self.plane.trim = (self.plane.trim + out.trim_delta).clamp(-0.05, 0.24);
        }
        for ev in out.events {
            match ev {
                vr_cockpit::VrCockpitEvent::TriggerAction("obs_right") => {
                    self.radios.obs = (self.radios.obs + 2.0).rem_euclid(360.0);
                }
                vr_cockpit::VrCockpitEvent::TriggerAction("obs_left") => {
                    self.radios.obs = (self.radios.obs - 2.0).rem_euclid(360.0);
                }
                vr_cockpit::VrCockpitEvent::TriggerAction(id) => {
                    if let Some(k) = Self::action_key(id) {
                        self.key(k);
                    } else {
                        self.cockpit_action(id);
                    }
                }
                vr_cockpit::VrCockpitEvent::RecenterVr => {
                    self.r.recenter_vr();
                    self.status = "VR view recentered".into();
                    self.status_until = self.real + 3.0;
                }
                vr_cockpit::VrCockpitEvent::FlightMenu => self.flight_menu_key(),
                vr_cockpit::VrCockpitEvent::PauseMenu => self.key(KeyCode::Escape),
            }
        }
    }
}
