//! The in-flight interface: the HUD and its panels, the loading screens.

use crate::*;

impl Game {
    /// the loading screen, all centred: the aircraft, where the flight goes,
    /// one line of facts, then the progress and a tip at the foot. nothing
    /// moves but the progress and a slow fade.
    pub(crate) fn loading_overlay(&mut self, ctx: &egui::Context) {
        use egui::{pos2, vec2, Align2, Color32, Rect};
        use menu::{ACCENT, DIM, TEXT};
        let Some(l) = self.loading.clone() else { return };
        let prep = self.r.aircraft_prep();
        let a = match l.done {
            Some(d) => (1.0 - (self.real - d) / Loading::FADE).clamp(0.0, 1.0) as f32,
            None => 1.0,
        };
        let t = (self.real - l.t0) as f32;
        // a gentle fade in, no slides.
        let shown = |delay: f32| ((t - delay) / 0.6).clamp(0.0, 1.0);
        let screen = ctx.content_rect();
        let spec = self.spec;
        let tex = self.still(ctx, spec);
        let fade = |c: Color32| c.gamma_multiply(a);
        let k = (screen.width() / 1600.0).clamp(0.75, 1.35);
        let margin = 64.0 * k;
        let (lat, lon, _) = geo::pos_to_lla(self.plane.pos);
        let (lat, lon) = (lat.to_degrees(), lon.to_degrees());
        let local = (self.utc + lon / 15.0).rem_euclid(24.0);
        let start = self.last_start.clone();
        let dep = start.as_ref().and_then(|s| s.airport.clone());
        let arr = self.plan.destination().map(|w| w.ident.clone());
        egui::Area::new(egui::Id::unique("loading")).order(egui::Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
            ui.set_min_size(screen.size());
            let p = ui.painter();
            let bg = Color32::from_rgb(7, 9, 13);
            p.rect_filled(screen, 0.0, fade(bg));
            let cx = screen.center().x;
            // the aircraft, centred in the upper half on a pool of light.
            let a0 = a * shown(0.0);
            let w = (screen.width() * 0.5).min(900.0 * k);
            let h = w * 392.0 / 680.0;
            let pic = Rect::from_center_size(pos2(cx, screen.top() + screen.height() * 0.38), vec2(w, h));
            menu::glow(p, pic.center() + vec2(0.0, h * 0.18), vec2(w * 0.55, h * 0.4), Color32::from_white_alpha((12.0 * a0) as u8));
            egui::Image::new(&tex).tint(Color32::WHITE.gamma_multiply(a0)).paint_at(ui, pic);

            // under it, centred: the type, where the flight goes, and one line of facts.
            let a1 = a * shown(0.15);
            let title = match (&dep, &arr) {
                (Some(d), Some(r)) if d != r => format!("{d}  →  {r}"),
                (Some(d), _) => d.clone(),
                _ => start.as_ref().map(|s| s.name.clone()).filter(|n| !n.is_empty()).unwrap_or_else(|| menu::latlon(lat, lon)),
            };
            let mut y = pic.bottom() + 24.0 * k;
            let tg = p.layout(title, menu::bold(56.0 * k), Color32::WHITE.gamma_multiply(a1), screen.width() * 0.8);
            p.galley(pos2(cx - tg.size().x * 0.5, y), tg.clone(), Color32::WHITE);
            y += tg.size().y + 6.0 * k;
            let mut facts: Vec<String> = vec![spec.name.to_string()];
            if let Some(r) = start.as_ref().and_then(|s| s.runway.clone()) {
                facts.push(t!("load.runway", rwy = r));
            }
            if !self.plan.is_empty() {
                let d = self.plan.total(start.as_ref().map(|s| (s.lat, s.lon)));
                facts.push(format!("{:.0} nm", d / 1852.0));
            }
            facts.push(t!("load.local", time = menu::hhmm(local)));
            p.text(pos2(cx, y), Align2::CENTER_TOP, facts.join("   ·   "), menu::medium(17.0 * k), TEXT.gamma_multiply(a1));

            // the foot, centred: the aircraft's shaders while they compile, else the progress, then a tip.
            let bw = (screen.width() * 0.3).clamp(320.0, 520.0);
            let foot = screen.bottom() - margin;
            let a2 = a * shown(0.3);
            if let Some(prep) = prep {
                draw_prep(p, pos2(cx, foot - 124.0), bw, prep, self.real, a2, false);
            } else {
                let what = if l.done.is_some() {
                    t!("game.ready").to_string()
                } else if l.left > 0 {
                    t!("game.loading_the_scenery_tiles_to_go", l.left)
                } else {
                    t!("game.loading_the_scenery_2").to_string()
                };
                let bar = Rect::from_center_size(pos2(cx, foot - 70.0), vec2(bw, 4.0));
                p.text(pos2(bar.left(), bar.top() - 10.0), Align2::LEFT_BOTTOM, what, menu::label(), TEXT.gamma_multiply(a2));
                p.text(pos2(bar.right(), bar.top() - 10.0), Align2::RIGHT_BOTTOM, format!("{:.0}%", l.frac * 100.0), menu::label(), TEXT.gamma_multiply(a2));
                p.rect_filled(bar, 2.0, Color32::from_white_alpha((20.0 * a2) as u8));
                let mut done = bar;
                done.set_width(bar.width() * l.frac as f32);
                p.rect_filled(done, 2.0, ACCENT.gamma_multiply(a2));
            }
            // a tip, quiet, crossfading every eight seconds.
            let per = 8.0;
            let which = l.tip + (t / per) as usize;
            let ph = (t % per) / per;
            let tip_a = a * shown(0.5) * (ph * per / 0.6).min(1.0) * ((1.0 - ph) * per / 0.6).min(1.0);
            let mut job = egui::text::LayoutJob::simple(tr_en(LOADING_TIPS[which % LOADING_TIPS.len()]).to_string(), menu::label(), DIM.gamma_multiply(tip_a), (screen.width() * 0.5).max(bw));
            job.halign = egui::Align::Center;
            let tip = p.layout_job(job);
            p.galley(pos2(cx, foot - 40.0), tip, DIM);
            let skip = if padui::active() { t!("game.a_skip") } else { t!("game.enter_space_or_click_skip") };
            p.text(pos2(cx, foot + 18.0), Align2::CENTER_CENTER, skip, menu::caption(), fade(Color32::from_gray(96)));
        });
        ctx.request_repaint();
        // A click skips it too.
        if l.done.is_none() && ctx.input(|i| i.pointer.any_click()) {
            self.finish_loading();
        }
    }

    /// A panel at the top while the aircraft's shaders are still compiling
    /// (it is not drawn until they are): how far, and that it takes a while.
    pub(crate) fn aircraft_prep_overlay(&self, ctx: &egui::Context) {
        let Some(prep) = self.r.aircraft_prep() else { return };
        let screen = ctx.content_rect();
        let w = (screen.width() - 80.0).clamp(160.0, 460.0);
        // (under the heading tape, when the HUD has it)
        let top = crate::flightui::shown(ctx, "hud_heading", egui::Order::Background).map_or(screen.top(), |r| r.bottom()) + 40.0;
        egui::Area::new(egui::Id::unique("aircraft prep")).order(egui::Order::Foreground).fixed_pos(screen.min).interactable(false).show(ctx, |ui| {
            draw_prep(ui.painter(), egui::pos2(screen.center().x, top), w, prep, self.real, 1.0, true);
        });
    }

    /// The shaders compiling in the background, if long enough to be worth a
    /// word (a warm cache gets through them in a blink): the run's progress, or
    /// while the aircraft waits on them and no run is counted, the aircraft's.
    pub(crate) fn shader_compile(&self) -> Option<render::ShaderProgress> {
        self.r.shader_progress().filter(|p| p.secs >= 0.4).or_else(|| {
            self.r.aircraft_prep().map(|a| render::ShaderProgress { done: a.done, total: a.total, secs: a.secs })
        })
    }

    /// A card in the bottom-right while the aircraft shaders compile in the
    /// background, with their progress and a word on the stutters they cause;
    /// at the foot of the floating panel in VR. Not when `covered`: the
    /// loading screen or `aircraft_prep_overlay` already tell of them.
    pub(crate) fn shader_compile_badge(&self, ctx: &egui::Context, covered: bool) {
        let Some(prog) = self.shader_compile() else { return };
        if covered {
            return;
        }
        let screen = ctx.content_rect();
        let vr = self.r.xr_active();
        // (above the data credits, and the start menu's foot row: mainmenu.rs)
        let mut floor = if vr { screen.bottom() - 24.0 } else { Self::credits_top(ctx).map_or(screen.bottom() - 16.0, |t| t - 10.0) };
        if self.mode == Mode::Menu {
            floor = floor.min(screen.bottom() - 60.0);
        }
        egui::Area::new(egui::Id::unique("shader compile badge")).order(egui::Order::Tooltip).fixed_pos(screen.min).interactable(false).show(ctx, |ui| {
            let p = ui.painter();
            let (size, shapes) = compile_card(p, prog, t!("game.compiling_shaders_note"), self.real);
            let x = if vr { screen.center().x - size.x * 0.5 } else { screen.right() - 16.0 - size.x };
            let at = egui::vec2(x, floor - size.y);
            p.extend(shapes.into_iter().map(|mut s| {
                s.translate(at);
                s
            }));
        });
        ctx.request_repaint();
    }

    /// The compile card in VR when no floating panel is up (in flight, the 2D
    /// interface is not shown in the headset): fixed to the head, a little
    /// below the line of sight, so it is seen wherever the pilot looks. While
    /// the aircraft waits on its shaders, it says why it is not there.
    pub(super) fn vr_shader_card(&self, ctx: &egui::Context, base: Option<vr::XrViewBase>) -> Option<(Vec3, Vec3, Vec3, f32, Vec<egui::Shape>)> {
        if !self.r.xr_active() || self.vr_menu_kind().is_some() {
            return None;
        }
        let prog = self.shader_compile()?;
        let base = base?;
        let (head, rot) = self.r.xr_head_pose()?;
        let note = if self.r.aircraft_prep().is_some() { t!("game.aircraft_shaders_note") } else { t!("game.compiling_shaders_note") };
        let painter = ctx.layer_painter(egui::LayerId::background());
        let (size, shapes) = compile_card(&painter, prog, note, self.real);
        let (rel, right, up, scale) = vr::head_card_basis(base, head, rot);
        // (the card centred on its anchor)
        let half = egui::vec2(-size.x * 0.5, -size.y * 0.5);
        let shapes = shapes
            .into_iter()
            .map(|mut s| {
                s.translate(half);
                s
            })
            .collect();
        Some((rel, right, up, scale, shapes))
    }

    pub(crate) fn ui(&mut self, agl: f64, cam: DVec3, xr_base: Option<vr::XrViewBase>) -> ((Vec<egui::ClippedPrimitive>, egui::TexturesDelta, f32), vr::VrGlobeLabels) {
        let raw = self.egui_input();
        let mut vr_raw_labels = Vec::new();
        let (lat, lon, alt) = geo::pos_to_lla(self.plane.pos);
        let (e, n, u) = geo::enu(self.plane.pos);
        let f = self.plane.forward();
        let hdg = f.dot(e).atan2(f.dot(n)).to_degrees().rem_euclid(360.0);
        // Indicated airspeed: what the wing feels, and what the overspeed warnings are about.
        let speed = self.plane.ias();
        let vs = self.plane.vel.dot(u);
        // (A rocket's height is its engines' above the ground.)
        let base_up = self.world.ground(lat, lon).map_or(alt, |g| alt - g.h) - self.plane.wheel_height();
        let local = (self.utc + lon.to_degrees() / 15.0).rem_euclid(24.0);
        let mut go: Option<String> = None;
        let mut close_goto = false;
        let mut act = None;
        let mut bar: Option<flightui::Bar> = None;
        let landing_guide = if self.minimap.landing_guidance && !self.crashed {
            self.world.airfield_near(self.plane.pos, 18_000.0).and_then(|field| {
                let g = &field.geo;
                field.traffic.active.or_else(|| g.active(self.wx.wind_from as f32, (self.wx.wind * 1.94384) as f32))
                    .map(|(runway, end)| approach::Guide::new(g, runway, end))
            })
        } else { None };
        self.src.google.update_attribution(lat.to_degrees(), lon.to_degrees(), agl);
        self.flash.retain(|(_, t)| self.real - t < FLASH_HOLD + FLASH_FADE);
        let out = self.egui_ctx.clone().run_ui(raw, |root| {
            let ctx = &root.ctx().clone();
            self.pad_pass(ctx);
            self.toasts_ui(ctx);
            // (the loading screen and the aircraft's own panel tell of its
            // shaders, but not over the pause menu)
            self.shader_compile_badge(ctx, !self.pause_open && self.r.aircraft_prep().is_some());
            use egui::{Align2, Color32, FontId, RichText};
            let pad = padui::active();
            let white = Color32::from_rgba_unmultiplied(255, 255, 255, 235);
            // keys to press next, as key caps.
            let keys_line = |ui: &mut egui::Ui, keys: &[(&str, &str)]| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    for (k, (key, what)) in keys.iter().enumerate() {
                        if k > 0 {
                            ui.add_space(12.0);
                        }
                        menu::key_cap(ui, key);
                        ui.label(RichText::new(*what).font(menu::label()).color(menu::TEXT));
                    }
                });
            };
            if self.pause_open {
                let sec = if self.pause_page == menu::Page::Settings { self.settings_sec as u64 } else { 0 };
                menu::transition(ctx, 1 + ((self.pause_page as u64) << 8 | sec), &[egui::Order::Foreground]);
                self.pause_menu(ctx, &mut act, local);
                self.credits(ctx, Credits::Full);
                padui::focus_ring(ctx, menu::ACCENT);
                self.vr_ui_finish(ctx);
                return;
            }
            if self.info_open {
                self.info_panel(ctx, &mut act, lon.to_degrees());
            }
            // the flight menu, over everything but the pause menu.
            if self.mode == Mode::Fly {
                self.radial_menu(ctx, &mut bar);
            }
            // the hud.
            if self.hud_on() {
                self.hud(ctx, &flightui::HudIn { hdg, ias: speed, alt, agl, vs });
                // rocket figures or weapons, for the aircraft that have them.
                self.systems_card(ctx, vs, base_up);
                // the card and a challenge's result take the top centre while they are up.
                if !self.info_open && !self.challenge.as_ref().is_some_and(|a| a.result.is_some()) {
                    self.notices(ctx);
                }
            }
            self.controls_overlay(ctx);
            self.hotspot_overlay(ctx);
            // (clean pictures: none in scripted shots and recordings without the HUD)
            if self.show_hud || (self.shots.is_empty() && self.record.is_none() && self.video.is_none()) {
                self.atc_subtitles(ctx);
            }
            if self.replay.is_some() {
                self.replay_bar(ctx);
            }
            if self.video.is_some() {
                // a video: the trainer's gates, strip and plate as asked, its own captions and title (approachvideo.rs)
                if self.trainer.is_some() && self.loading.is_none() {
                    self.trainer_overlays(ctx);
                    self.video_overlays(ctx);
                }
            } else if self.trainer.is_some() && self.loading.is_none() && !self.trainer_ui.bare {
                self.trainer_overlays(ctx);
                self.coach_card(ctx);
            }
            if self.mission.is_some() && self.loading.is_none() {
                self.mission_card(ctx);
            } else if self.career_flight.is_some() && self.loading.is_none() && !self.pause_open {
                self.job_card(ctx);
            }
            // a ring on each aircraft in range, tags on the nearest that do not overlap.
            if let (true, Some((vp, cam))) = (self.hud_on() && (self.live.enabled() || self.live.ai), self.live_view) {
                let screen = ctx.content_rect();
                let painter = ctx.layer_painter(egui::LayerId::background());
                let mut seen: Vec<(f64, egui::Pos2, &live::Plane)> = Vec::new();
                for p in &self.live.planes {
                    if p.downed > 0.0 {
                        continue;
                    }
                    let rel = p.pos - cam;
                    let d = rel.length();
                    if d > 40_000.0 || d < 30.0 {
                        continue;
                    }
                    let c = vp * rel.as_vec3().extend(1.0);
                    if c.w <= 0.0 {
                        continue;
                    }
                    let at = egui::pos2(screen.left() + (c.x / c.w * 0.5 + 0.5) * screen.width(), screen.top() + (0.5 - c.y / c.w * 0.5) * screen.height());
                    if screen.expand(40.0).contains(at) {
                        seen.push((d, at, p));
                    }
                }
                seen.sort_by(|a, b| a.0.total_cmp(&b.0));
                let mut taken: Vec<egui::Rect> = Vec::new();
                for (d, at, p) in seen {
                    // fainter with distance.
                    let a = (1.0 - d / 40_000.0).clamp(0.45, 1.0) as f32;
                    painter.circle_stroke(at, 5.0, egui::Stroke::new(1.5, flightui::LIT.gamma_multiply(a)));
                    let line2 = format!("{}  ·  {:.0} ft  ·  {:.1} km", if p.ty.is_empty() { "?" } else { p.ty.as_str() }, p.alt_ft, d / 1000.0);
                    // bare text, a dark shadow under it to read against cloud and sky.
                    let lines = [(p.call.as_str(), menu::semibold(11.5), Color32::WHITE.gamma_multiply(a)), (line2.as_str(), menu::medium(10.0), flightui::SOFT.gamma_multiply(a))];
                    let w = lines.iter().map(|(s, f, _)| painter.layout_no_wrap(s.to_string(), f.clone(), Color32::WHITE).size().x).fold(0.0, f32::max);
                    let r = egui::Rect::from_min_size(at + egui::vec2(9.0, -12.0), egui::vec2(w, 26.0));
                    if taken.len() >= 8 || taken.iter().any(|t| t.expand(4.0).intersects(r)) {
                        continue;
                    }
                    taken.push(r);
                    let shade = Color32::from_black_alpha((200.0 * a) as u8);
                    for (k, (s, f, col)) in lines.into_iter().enumerate() {
                        let pos = r.min + egui::vec2(0.0, 13.0 * k as f32);
                        painter.text(pos + egui::vec2(1.0, 1.0), Align2::LEFT_TOP, s, f.clone(), shade);
                        painter.text(pos, Align2::LEFT_TOP, s, f, col);
                    }
                }
            }
            // The other players: a tag beside each.
            if let (true, Some((vp, cam))) = (self.show_hud && !self.mp_players.is_empty(), self.live_view) {
                let screen = ctx.content_rect();
                let painter = ctx.layer_painter(egui::LayerId::background());
                let col = Color32::from_rgb(255, 205, 90);
                for p in &self.mp_players {
                    let rel = p.pos - cam;
                    let d = rel.length();
                    if d > 60_000.0 || d < 15.0 {
                        continue;
                    }
                    let c = vp * rel.as_vec3().extend(1.0);
                    if c.w <= 0.0 {
                        continue;
                    }
                    let at = egui::pos2(screen.left() + (c.x / c.w * 0.5 + 0.5) * screen.width(), screen.top() + (0.5 - c.y / c.w * 0.5) * screen.height());
                    if !screen.expand(40.0).contains(at) {
                        continue;
                    }
                    painter.circle_stroke(at, 6.0, egui::Stroke::new(1.5, col));
                    let line2 = format!("{}  {:.0} ft  {:.0} kt  {:.1} km", mp_proto::AIRCRAFT.get(p.aircraft as usize).copied().unwrap_or("?"), geo::pos_to_lla(p.pos).2 * 3.28084, p.vel.length() * 1.94384, d / 1000.0);
                    for (k, (s, size)) in [(p.name.as_str(), 13.0), (line2.as_str(), 11.0)].into_iter().enumerate() {
                        let pos = at + egui::vec2(10.0, -10.0 + 14.0 * k as f32);
                        painter.text(pos + egui::vec2(1.0, 1.0), Align2::LEFT_TOP, s, FontId::proportional(size), Color32::from_black_alpha(160));
                        painter.text(pos, Align2::LEFT_TOP, s, FontId::proportional(size), col);
                    }
                }
            }
            // The map destination: a diamond and tag in the HUD, like live traffic.
            if let (true, Some((vp, cam)), Some(dest)) = (self.hud_on(), self.live_view, self.minimap.destination()) {
                let screen = ctx.content_rect();
                let dest_pos = geo::lla_to_pos(dest.lat, dest.lon, 0.0);
                let rel = dest_pos - cam;
                let d = rel.length();
                let c = vp * rel.as_vec3().extend(1.0);
                if c.w > 0.0 {
                    let at = egui::pos2(screen.left() + (c.x / c.w * 0.5 + 0.5) * screen.width(), screen.top() + (0.5 - c.y / c.w * 0.5) * screen.height());
                    if screen.expand(40.0).contains(at) {
                        let painter = ctx.layer_painter(egui::LayerId::background());
                        let col = minimap::DEST_COLOR;
                        let r = 6.0;
                        let diamond = vec![at + egui::vec2(0.0, -r), at + egui::vec2(r, 0.0), at + egui::vec2(0.0, r), at + egui::vec2(-r, 0.0)];
                        painter.add(egui::Shape::closed_line(diamond, egui::Stroke::new(1.8, col)));
                        painter.circle_filled(at, 2.0, col);
                        let title = dest.name.as_deref().unwrap_or(t!("minimap.destination"));
                        let brg = rel.dot(e).atan2(rel.dot(n)).to_degrees().rem_euclid(360.0);
                        let line2 = format!("{}  ·  {:03.0}°", minimap::distance_label(d, i18n::lang()), brg);
                        let shade = Color32::from_black_alpha(200);
                        for (k, (s, f, col)) in [(title, menu::semibold(11.5), Color32::WHITE), (line2.as_str(), menu::medium(10.0), flightui::SOFT)].into_iter().enumerate() {
                            let pos = at + egui::vec2(10.0, -12.0 + 13.0 * k as f32);
                            painter.text(pos + egui::vec2(1.0, 1.0), Align2::LEFT_TOP, s, f.clone(), shade);
                            painter.text(pos, Align2::LEFT_TOP, s, f, col);
                        }
                    }
                }
            }
            // The seeker's target: a diamond on the aircraft, and its range.
            if let (true, Some((vp, cam))) = (self.hud_on(), self.live_view) {
                if let Some(t) = &self.weapons.target_view {
                    let screen = ctx.content_rect();
                    let c = vp * (t.pos - cam).as_vec3().extend(1.0);
                    if c.w > 0.0 {
                        let at = egui::pos2(screen.left() + (c.x / c.w * 0.5 + 0.5) * screen.width(), screen.top() + (0.5 - c.y / c.w * 0.5) * screen.height());
                        if screen.expand(100.0).contains(at) {
                            let painter = ctx.layer_painter(egui::LayerId::background());
                            let locked = self.weapons.lock >= 1.0;
                            let col = if locked { Color32::from_rgb(120, 230, 140) } else { Color32::from_rgb(255, 180, 50) };
                            let st = egui::Stroke::new(1.6, col);
                            let r = if locked { 16.0 } else { 12.0 };
                            painter.circle_stroke(at, r + 5.0, egui::Stroke::new(1.0, col));
                            for (a, b) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
                                painter.line_segment([at + egui::vec2(a * r, b * r), at + egui::vec2(a * (r + 8.0), b * (r + 8.0))], st);
                            }
                            let line = format!("{}  {}  {:.1} km  {:+.0} m/s", if locked { "LOCK" } else { "TRACK" }, t.label, t.range / 1000.0, t.closure);
                            let pos = at + egui::vec2(0.0, r + 22.0);
                            painter.text(pos + egui::vec2(1.0, 1.0), Align2::CENTER_TOP, &line, FontId::monospace(12.0), Color32::from_black_alpha(180));
                            painter.text(pos, Align2::CENTER_TOP, &line, FontId::monospace(12.0), col);
                        }
                    }
                }
            }
            if self.hud_on() && !self.pause_open && !self.plane.on_ground {
                if let (Some(guide), Some((vp, camera))) = (&landing_guide, self.live_view) {
                    guide.draw_world(ctx, vp, camera, self.plane.pos);
                }
            }
            // The loading screen, over everything else.
            self.loading_overlay(ctx);
            // After it, the aircraft still waiting for its shaders.
            if self.loading.is_none() {
                self.aircraft_prep_overlay(ctx);
            }
            // Google's imagery has to carry its logo, HUD or not; the rest is in the pause menu.
            self.credits(ctx, Credits::Logo);
            // Damage: warnings while the airframe is being overstressed, what has
            // already broken, and a flash for each new loss.
            let p = &self.plane;
            let mut warn: Vec<(&str, Color32)> = Vec::new();
            let red = menu::BAD;
            let amber = Color32::from_rgb(255, 196, 80);
            if !self.crashed && self.show_hud {
                if p.stalled {
                    warn.push(("STALL", red));
                }
                if p.gear < 1.0 && agl < 150.0 && p.throttle < 0.35 && !p.on_ground {
                    warn.push((if pad { "GEAR UP  (L3)" } else { "GEAR UP  (L)" }, red));
                }
                let w = &self.warn;
                if w.pull_up {
                    warn.push(("PULL UP", red));
                } else if w.dive > 0.0 {
                    warn.push(("NOSE DIVE", red));
                } else if w.too_low {
                    warn.push(("TOO LOW  TERRAIN", amber));
                } else if w.sink {
                    warn.push(("SINK RATE", amber));
                }
                let over = p.overspeed();
                if over > 13.0 {
                    warn.push(("OVERSPEED  AIRFRAME BREAKING UP", red));
                } else if over > 0.0 {
                    warn.push(("OVERSPEED", amber));
                }
                if p.flaps > 0.25 && speed > p.vfe() {
                    warn.push((if p.spec.lever.is_some() { "NOSE OVERSPEED" } else { "FLAPS OVERSPEED" }, if p.dmg.flap_stress > 0.5 { red } else { amber }));
                }
                if p.g_load.abs() > 5.0 {
                    warn.push(("OVER G", if p.dmg.fatigue > 1.2 { red } else { amber }));
                }
                // (a glider has no engine and no fuel to warn of)
                let powered = p.spec.fuel_kg > 0.0;
                if powered && p.fuel <= 0.0 {
                    warn.push(("NO FUEL", red));
                } else if powered && p.fuel_frac() < 0.1 {
                    warn.push(("LOW FUEL", amber));
                }
                if powered && !p.running && !p.on_ground {
                    warn.push(("ENGINE OFF", red));
                }
                let el = &p.sys.elec;
                if el.master && (el.volts < 24.0 || (p.sys.fail.alternator && p.running)) {
                    warn.push(("LOW VOLTS", amber));
                }
                if p.sys.fail.vacuum && !p.spec.is_jet() {
                    warn.push(("VACUUM", amber));
                }
                if p.cg_excess() != 0.0 {
                    warn.push(("CG LIMIT", amber));
                }
            }
            let report = if self.crashed { Vec::new() } else { p.dmg.report() };
            // warnings, damage and the approach line.
            if self.show_hud {
                self.alerts(ctx, &warn, &report);
            }
            if !self.flash.is_empty() && !self.crashed {
                // Each new loss: a small red plate down the left edge (under the systems card,
                // if any), newest on top, fading quickly. A crash sheds many pieces at once, so
                // the stack stops at half the screen height rather than covering the view.
                let top = if self.hud_on() { self.minimap.top } else { 0.0 } + 14.0;
                let floor = ctx.content_rect().height() * 0.5;
                egui::Area::new(egui::Id::unique("flash")).anchor(Align2::LEFT_TOP, [14.0, top]).interactable(false).show(ctx, |ui| {
                    ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                        ui.spacing_mut().item_spacing.y = 3.0;
                        for (s, t0) in self.flash.iter().rev() {
                            // (a plate is about 24 px tall: start one only if it ends above the floor)
                            if ui.cursor().top() + 24.0 > floor {
                                break;
                            }
                            let a = (1.0 - ((self.real - t0 - FLASH_HOLD) / FLASH_FADE).max(0.0)).clamp(0.0, 1.0) as f32;
                            ui.scope(|ui| {
                                ui.multiply_opacity(a);
                                egui::Frame::new().fill(menu::BAD.gamma_multiply(0.2)).stroke(egui::Stroke::new(1.0, menu::BAD)).corner_radius(menu::R_WIDGET).inner_margin(egui::Margin::symmetric(8, 4)).show(ui, |ui| {
                                    ui.label(RichText::new(i18n::caps(s)).font(menu::bold(14.0)).color(menu::BAD).extra_letter_spacing(0.6));
                                });
                            });
                        }
                    });
                });
            }
            // Come to rest in pieces without burning: say so, and how to go on.
            if !self.crashed && self.plane.wrecked() && self.plane.vel.length() < 2.0 && (self.plane.on_hull || self.plane.on_ground) {
                self.wreck_t += self.real - self.wreck_seen;
            } else {
                self.wreck_t = 0.0;
            }
            self.wreck_seen = self.real;
            if !self.crashed && self.wreck_t > 2.0 && self.mode == Mode::Fly {
                egui::Area::new(egui::Id::unique("wreck")).anchor(Align2::CENTER_CENTER, [0.0, 80.0]).show(ctx, |ui| {
                    flightui::panel(ui, flightui::glass().inner_margin(egui::Margin::symmetric(24, 16)), |ui| {
                        ui.vertical_centered(|ui| {
                            ui.label(RichText::new(t!("game.aircraft_wrecked")).font(menu::bold(34.0)).color(Color32::from_rgb(255, 160, 80)).extra_letter_spacing(1.5));
                            ui.add_space(6.0);
                            if pad {
                                let panel = padmap::spec_of("flight_panel");
                                let mut items = vec![(panel.as_str(), tr_en("go somewhere else")), ("Menu", tr_en("menu: respawn, globe"))];
                                items.retain(|i| !i.0.is_empty());
                                padui::prompts(ui, &items, 24.0, 16.0, white);
                            } else {
                                keys_line(ui, &[("R", t!("game.respawn")), ("G", t!("game.go_somewhere_else")), ("Esc", t!("game.menu_2"))]);
                            }
                        });
                    });
                });
            }
            if self.crashed && self.real - self.crash_real > 3.5 {
                egui::Area::new(egui::Id::unique("crash")).anchor(Align2::CENTER_BOTTOM, [0.0, -70.0]).show(ctx, |ui| {
                    flightui::panel(ui, flightui::glass().inner_margin(egui::Margin::symmetric(24, 12)), |ui| {
                        if pad {
                            let panel = padmap::spec_of("flight_panel");
                            let mut items = vec![("A", tr_en("respawn")), (panel.as_str(), tr_en("go somewhere else")), ("Menu", tr_en("menu"))];
                            items.retain(|i| !i.0.is_empty());
                            padui::prompts(ui, &items, 24.0, 16.0, white);
                        } else {
                            keys_line(ui, &[("R", t!("game.respawn")), ("G", t!("game.go_somewhere_else")), ("Esc", t!("game.menu_2"))]);
                        }
                    });
                });
            }
            if self.mode == Mode::Fly && !self.show_help && !self.goto_open {
                self.mouse_yoke_hud(ctx);
            }
            // opened on purpose and hidden with its own button, so not part of the hud.
            if !self.pause_open && !self.show_help && !self.goto_open && self.mode == Mode::Fly {
                self.ap_bar(ctx);
            }
            self.minimap.trail.push(lat.to_degrees(), lon.to_degrees());
            self.minimap.tuned = minimap_tuned(&self.radios);
            if !self.pause_open && !self.show_help && !self.goto_open && (self.minimap.full || (self.hud_on() && self.minimap.visible)) {
                {
                    let horizontal = f.dot(e).hypot(f.dot(n));
                    let up = self.plane.pos.normalize();
                    let gs = (self.plane.vel - up * self.plane.vel.dot(up)).length();
                    let route = (!self.plan.done()).then_some((&self.plan, gs));
                    self.minimap.show(ctx, &self.src, lat, lon, (horizontal > 1e-5).then_some(hdg.to_radians()), self.info_open, landing_guide.as_ref(), &self.world, route);
                }
            }
            if self.challenge.as_ref().is_some_and(|a| a.result.is_some()) && !self.pause_open {
                self.challenge_card(ctx, &mut act);
            }
            if self.show_help {
                egui::Area::new(egui::Id::unique("help")).anchor(Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
                    menu::panel().show(ui, |ui| {
                        ui.set_width((ctx.content_rect().width() - 80.0).clamp(320.0, 820.0));
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(t!("game.controls")).font(menu::page_title()).color(Color32::WHITE));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(RichText::new(t!("game.f1_esc_close")).font(menu::caption()).color(menu::DIM));
                            });
                        });
                        ui.add_space(4.0);
                        egui::ScrollArea::vertical().max_height((ctx.content_rect().height() - 160.0).max(200.0)).auto_shrink([false, true]).show(ui, |ui| {
                            menu::controls_list(ui);
                        });
                    });
                });
            }
            if self.goto_open {
                egui::Window::new(t!("game.go_to")).id(egui::Id::unique("goto_window")).collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, [0.0, -80.0]).show(ctx, |ui| {
                    ui.label(t!("game.city_landmark_street_address_or"));
                    let resp = ui.add(egui::TextEdit::singleline(&mut self.goto_text).desired_width(360.0));
                    resp.request_focus();
                    if ui.input(|i| i.key_pressed(egui::Key::Enter)) && !self.goto_text.trim().is_empty() {
                        go = Some(self.goto_text.trim().to_string());
                    }
                    if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                        close_goto = true;
                    }
                });
            }
            padui::focus_ring(ctx, menu::ACCENT);
            vr_raw_labels = self.vr_cockpit_labels(ctx, cam);
            vr_raw_labels.extend(self.vr_shader_card(ctx, xr_base));
            self.vr_ui_finish(ctx);
        });
        self.egui_state.handle_platform_output(&self.window, out.platform_output);
        if self.mouse_captured { self.window.set_cursor_visible(false); }
        // A button or slider left focused on the flight panel would keep the
        // keys from the aircraft, which goes on flying while the panel is open.
        // (Except where the gamepad works the panel, or a lesson's result.)
        if !self.pause_open && !((self.info_open || self.mission_over()) && padui::active()) && !self.egui_ctx.text_edit_focused() {
            self.egui_ctx.memory_mut(|m| {
                if let Some(id) = m.focused() {
                    m.surrender_focus(id);
                }
            });
        }
        if let Some(i) = go.as_deref().and_then(|q| airports::Db::get().find(q)) {
            self.goto_open = false;
            go = None;
            self.start_airport(i, None, false, true);
        }
        if let Some(q) = go {
            self.goto_open = false;
            self.status = t!("game.searching_for", q);
            self.status_until = self.real + 30.0;
            let (tx, rx) = std::sync::mpsc::channel();
            let src = self.src.clone();
            std::thread::spawn(move || {
                let _ = tx.send(geocode(&src.fetch, &q).map(|(la, lo, name)| (la, lo, ground_elev(&src, la, lo), name)));
            });
            self.goto_rx = Some(rx);
        }
        if close_goto {
            self.goto_open = false;
        }
        if let Some(b) = bar {
            self.toolbar_act(b);
        }
        // Going anywhere else leaves the challenge.
        if !matches!(act, None | Some(PauseAct::Resume)) {
            self.leave_challenge();
        }
        match act {
            Some(PauseAct::Resume) => self.set_pause_menu(false),
            Some(PauseAct::Challenge(i)) => self.start_challenge(i),
            Some(PauseAct::Respawn) => {
                self.set_pause_menu(false);
                self.info_open = false;
                self.respawn_here();
            }
            Some(PauseAct::GoTo) => {
                self.set_pause_menu(false);
                self.goto_open = true;
                self.goto_text.clear();
            }
            Some(PauseAct::FlyTo(lat, lon, name)) => {
                self.set_pause_menu(false);
                self.info_open = false;
                self.fly_to(lat, lon, name);
            }
            Some(PauseAct::Airport(i, appr)) => {
                self.set_pause_menu(false);
                self.info_open = false;
                self.start_airport(i, None, appr, true);
            }
            Some(PauseAct::Globe) => self.to_globe(),
            Some(PauseAct::Quit) => {
                self.quit_why = "quit from the pause menu";
                self.quit = true;
            }
            None => {}
        }
        let jobs = self.egui_ctx.tessellate(out.shapes, out.pixels_per_point);
        let labels = super::vr::tessellate_vr_labels(&self.egui_ctx, vr_raw_labels, out.pixels_per_point);
        ((jobs, out.textures_delta, out.pixels_per_point), labels)
    }
}
