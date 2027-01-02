//! The pause and flight menus' pages: flight, places, radio, autopilot, route, failures, credits.

use crate::*;

impl Game {
    /// The pause menu's failures: each one by hand, or one now and then at random.
    pub(crate) fn failures_page(&mut self, ui: &mut egui::Ui) {
        // the same switches and slider as the settings, a repair only when something is broken.
        menu::heading(ui, t!("game.failures"));
        for i in 0..systems::Failures::N {
            let mut on = self.plane.sys.fail.get(i);
            if menu::toggle_row(ui, systems::Failures::label(i), "", &mut on).changed() {
                self.plane.sys.fail.set(i, on);
            }
        }
        if self.plane.sys.fail.any() && menu::button(ui, t!("game.repair_everything")).clicked() {
            self.plane.sys.fail = systems::Failures::default();
        }
        ui.add_space(16.0);
        menu::heading(ui, t!("game.at_random"));
        if menu::toggle_row(ui, t!("game.a_failure_now_and_then"), "", &mut self.fail_random).changed() {
            self.fail_next = None;
        }
        if self.fail_random {
            menu::slider(ui, t!("game.about_every"), "", &mut self.fail_mean, menu::Scale::new(5.0, 120.0).log().step(1.0), |v| format!("{v:.0} min"));
        }
    }

    /// Random failures: one at a time, at intervals drawn around the mean.
    pub(crate) fn random_failures(&mut self) {
        if !self.fail_random || self.mode != Mode::Fly || self.crashed || self.pause_open {
            if !self.fail_random {
                self.fail_next = None;
            }
            return;
        }
        let mean = self.fail_mean * 60.0;
        let next = *self.fail_next.get_or_insert_with(|| self.real + -(1.0 - self.rng.f() as f64).max(1e-6).ln() * mean);
        if self.real < next {
            return;
        }
        self.fail_next = None;
        let free: Vec<usize> = (0..systems::Failures::N).filter(|&i| !self.plane.sys.fail.get(i)).collect();
        if free.is_empty() {
            return;
        }
        let i = free[((self.rng.f() * free.len() as f32) as usize).min(free.len() - 1)];
        self.plane.sys.fail.set(i, true);
        self.flash.push((t!("game.failure", systems::Failures::label(i).to_uppercase()), self.real));
    }

    /// the flight plan on the start screen: what it is, and the planner.
    pub(crate) fn plan_section(&mut self, ui: &mut egui::Ui) {
        use egui::{Color32, RichText};
        use menu::TEXT;
        let dep = self.menu.pick;
        let db = airports::Db::get();
        let from = self.menu.airport.map(|i| db.apts[i as usize].ident.clone());
        // the plan is something to do, not a condition: a button above the list, and the route once there is one.
        if !self.plan.is_empty() {
            let summary = match (self.plan.destination(), &from) {
                (Some(d), Some(f)) => format!("{f} → {}", d.ident),
                (Some(d), None) => format!("→ {}", d.ident),
                _ => format!("{} wpt", self.plan.wps.len()),
            };
            let total = self.plan.total(dep);
            let gs = self.spec.cruise.max(20.0);
            let fl = self.plan.cruise_ft;
            let lvl = if fl >= 18_000.0 { format!("FL{:03.0}", fl / 100.0) } else { format!("{fl:.0} ft") };
            ui.label(RichText::new(summary).font(menu::item_title()).color(Color32::WHITE));
            ui.label(RichText::new(format!("{:.0} nm  ·  {}  ·  {lvl}", total / 1852.0, flightplan::hm(total / gs))).font(menu::label()).color(TEXT));
            ui.add(egui::Label::new(RichText::new(self.plan.route_text()).font(menu::caption()).color(menu::DIM)).wrap());
            ui.add_space(4.0);
        }
        let word = if self.plan.is_empty() { t!("plan.plan_a_flight") } else { t!("plan.open_planner") };
        // (take off is the one yellow button on this screen)
        let mut clear = false;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let cw = if self.plan.is_empty() { 0.0 } else { 84.0 };
            if menu::choice(ui, word, false, ui.available_width() - if cw > 0.0 { cw + 8.0 } else { 0.0 }).clicked() {
                self.open_planner();
            }
            if cw > 0.0 && menu::choice(ui, t!("game.clear"), false, cw).clicked() {
                clear = true;
            }
        });
        if clear {
            self.plan.clear();
            self.planner.to = None;
            self.planner.ofp = None;
        }
        ui.add_space(8.0);
    }

    /// the autopilot page: its modes as keys, then the four settings it flies to.
    pub(crate) fn autopilot_page(&mut self, ui: &mut egui::Ui) {
        use flightui::{inst_row, inst_rule, SOFT};
        // what it flies and what waits, then the panel itself.
        let (on, armed) = self.ap.annunciation();
        let w = ui.available_width();
        if self.ap.on {
            inst_row(ui, w, tr_en("Flying"), &on.join("  ·  "), menu::OK, "", 0.0);
            if !armed.is_empty() {
                inst_row(ui, w, tr_en("Armed"), &armed.join("  ·  "), egui::Color32::WHITE, "", 0.0);
            }
        } else {
            inst_row(ui, w, tr_en("Flying"), t!("game.off_3"), SOFT, "", 0.0);
        }
        inst_rule(ui);
        ui.add_space(4.0);
        self.ap_page_panel(ui);
        ui.add_space(4.0);
        inst_rule(ui);
        menu::toggle_row(ui, t!("ap.show_panel"), "", &mut self.ap_bar_on);
        self.route_tile(ui);
    }

    /// in flight route tile.
    pub(crate) fn route_tile(&mut self, ui: &mut egui::Ui) {
        use egui::{Color32, RichText};
        use flightui::{key, tag, wide_tile, GAP, LIT, SOFT};
        if self.plan.is_empty() {
            return;
        }
        let (lat, lon, _) = geo::pos_to_lla(self.plane.pos);
        let at = (lat.to_degrees(), lon.to_degrees());
        let up = self.plane.pos.normalize();
        let gs = (self.plane.vel - up * self.plane.vel.dot(up)).length();
        let mut direct = None;
        let mut restart = false;
        wide_tile(ui, |ui| {
            ui.horizontal(|ui| {
                tag(ui, t!("game.flight_plan"));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let line = match (self.plan.steer(at), self.plan.ete(at, gs)) {
                        (Some(st), Some((_, all))) => t!("game.xtk_1_nm_to_the_end", st.xtk.abs() / 1852.0, if st.xtk >= 0.0 { "R" } else { "L" }, flightplan::hm(all)),
                        (Some(st), None) => format!("XTK {:.1} nm {}", st.xtk.abs() / 1852.0, if st.xtk >= 0.0 { "R" } else { "L" }),
                        _ => t!("game.all_waypoints_passed").to_string(),
                    };
                    ui.label(RichText::new(line).font(menu::caption()).color(SOFT));
                });
            });
            ui.add_space(2.0);
            for (i, wp) in self.plan.wps.iter().enumerate() {
                let active = i == self.plan.active;
                let passed = i < self.plan.active;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = GAP;
                    let col = if active { ROUTE_COLOUR } else if passed { SOFT } else { Color32::WHITE };
                    ui.label(RichText::new(format!("{}{:>2}  {:<6}", if active { "▶" } else { " " }, i + 1, wp.ident)).font(menu::data()).color(col));
                    let d = flightplan::dist(at, wp.at()) / 1852.0;
                    let brg = flightplan::course(at, wp.at());
                    ui.label(RichText::new(format!("{:03.0}°  {:>6.1} nm", brg, d)).font(menu::data()).color(if passed { SOFT } else { LIT }));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if key(ui, t!("game.direct"), active, 70.0, 24.0).on_hover_text(t!("game.fly_straight_to_it_from_here")).clicked() {
                            direct = Some(i);
                        }
                    });
                });
            }
            if self.plan.done() {
                ui.add_space(4.0);
                restart = key(ui, t!("game.fly_it_again_from_the_first"), false, ui.available_width(), 28.0).clicked();
            }
        });
        if let Some(i) = direct {
            self.plan.direct(i, at);
            self.status = t!("game.direct_to", self.plan.wps[i].ident);
            self.status_until = self.real + 3.0;
        }
        if restart {
            self.plan.direct(0, at);
        }
    }

    /// the radio page: the two receivers, the stations near, and the altimeter.
    pub(crate) fn radio_page(&mut self, ui: &mut egui::Ui) {
        use egui::{Color32, RichText};
        use flightui::{big, cells, key, note, pick_row, tag, wide_tile, LIT, SOFT};
        use nav::Kind;
        let pos = self.plane.pos;
        let (la, lo, _) = geo::pos_to_lla(pos);
        let (lat, lon) = (la.to_degrees(), lo.to_degrees());
        let nav = self.radios.nav.clone();
        let adf = self.radios.adf.clone();
        let reading = nav.as_ref().map(|st| nav::nav_reading(st, self.radios.obs, pos));
        let hdg = { let (e, n, _) = geo::enu(pos); let f = self.plane.forward(); f.dot(e).atan2(f.dot(n)).to_degrees() };
        let adf_brg = adf.as_ref().and_then(|st| nav::adf_bearing(st, pos, hdg));
        let mut nav_off = false;
        let mut adf_off = false;
        let mut obs_step = 0.0;
        let mut direct = false;
        cells(ui, 2, 112.0, |ui, i| {
            let off = |ui: &mut egui::Ui| {
                let mut hit = false;
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    hit = key(ui, t!("game.off"), false, 64.0, 22.0).clicked();
                });
                hit
            };
            if i == 0 {
                let mut hit = false;
                ui.horizontal(|ui| {
                    tag(ui, "NAV 1  ·  VOR / ILS");
                    if nav.is_some() {
                        hit = off(ui);
                    }
                });
                nav_off = hit;
                match (&nav, &reading) {
                    (Some(st), Some(r)) => {
                        // an ils without a frequency goes by its runway.
                        let f = st.freq_text();
                        let has_freq = f.starts_with(|c: char| c.is_ascii_digit());
                        if has_freq {
                            big(ui, &f, "MHz", LIT);
                        } else {
                            big(ui, &st.label(), "", LIT);
                        }
                        let mut state = if !r.live {
                            t!("game.no_signal").to_string()
                        } else {
                            match r.to { Some(true) => "TO".into(), Some(false) => "FROM".into(), None => "LOC".to_string() }
                        };
                        if r.live && r.gs.is_some() {
                            state += "  ·  G/S";
                        }
                        if let Some(d) = r.dme.filter(|_| r.live) {
                            state += &format!("  ·  DME {d:.1}");
                        }
                        note(ui, &if has_freq { format!("{}  ·  {state}", st.label()) } else { format!("{f}  ·  {state}") });
                        ui.add_space(2.0);
                        if st.kind == Kind::Ils {
                            note(ui, &t!("game.course_03_0_2", st.course));
                        } else {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 4.0;
                                for (txt, d) in [("−10", -10.0), ("−1", -1.0)] {
                                    if key(ui, txt, false, 36.0, 24.0).clicked() {
                                        obs_step = d;
                                    }
                                }
                                ui.label(RichText::new(format!("OBS {:03.0}°", self.radios.obs)).font(menu::semibold(14.0)).color(Color32::WHITE));
                                for (txt, d) in [("+1", 1.0), ("+10", 10.0)] {
                                    if key(ui, txt, false, 36.0, 24.0).clicked() {
                                        obs_step = d;
                                    }
                                }
                                direct = key(ui, t!("game.direct"), false, ui.available_width(), 24.0).clicked();
                            });
                        }
                    }
                    _ => big(ui, t!("game.off_6"), "", SOFT),
                }
            } else {
                let mut hit = false;
                ui.horizontal(|ui| {
                    tag(ui, "ADF  ·  NDB");
                    if adf.is_some() {
                        hit = off(ui);
                    }
                });
                adf_off = hit;
                match &adf {
                    Some(st) => {
                        big(ui, &st.freq_text(), "kHz", LIT);
                        note(ui, &st.label());
                        match adf_brg {
                            Some(b) => note(ui, &t!("game.needle_03_0_relative", b.rem_euclid(360.0))),
                            None => note(ui, t!("game.no_signal")),
                        }
                    }
                    None => big(ui, t!("game.off_6"), "", SOFT),
                }
            }
        });
        if nav_off {
            self.radios.nav = None;
        }
        if adf_off {
            self.radios.adf = None;
        }
        if let Some(st) = &nav {
            if obs_step != 0.0 {
                self.radios.obs = (self.radios.obs.round() + obs_step).rem_euclid(360.0);
            }
            if direct {
                self.radios.obs = nav::bearing(pos, st.pos()).round();
            }
        }
        // the stations near, a row to tune each.
        let mut vors = nav::near(lat, lon, 200_000.0, Kind::Vor);
        vors.truncate(8);
        let mut ils = nav::near(lat, lon, 40_000.0, Kind::Ils);
        ils.truncate(8);
        vors.extend(ils);
        vors.sort_by(|a, b| a.1.total_cmp(&b.1));
        vors.truncate(7);
        let mut ndbs = nav::near(lat, lon, 150_000.0, Kind::Ndb);
        ndbs.truncate(7);
        let rows = vors.len().max(ndbs.len()).max(1) as f32;
        let mut tune_nav = None;
        let mut tune_adf = None;
        cells(ui, 2, 30.0 + rows * 32.0, |ui, i| {
            ui.spacing_mut().item_spacing.y = 2.0;
            let (list, now, empty) = if i == 0 { (&vors, &self.radios.nav, t!("game.no_vor_or_ils_in")) } else { (&ndbs, &self.radios.adf, t!("game.no_beacon_in_range")) };
            tag(ui, if i == 0 { t!("game.stations_near") } else { t!("game.beacons_near") });
            if list.is_empty() {
                note(ui, empty);
            }
            for (st, d) in list {
                let on = now.as_ref() == Some(st);
                if pick_row(ui, &st.freq_text(), &st.label(), &format!("{:.0} km", d / 1000.0), on).clicked() && !on {
                    if i == 0 { tune_nav = Some(st.clone()) } else { tune_adf = Some(st.clone()) }
                }
            }
        });
        if let Some(st) = tune_nav {
            self.radios.tune_nav(st, pos);
        }
        if let Some(st) = tune_adf {
            self.radios.tune_adf(st);
        }
        // the altimeter: its setting large, the keys to change it at the right.
        let qnh = self.wx.qnh;
        let set = self.radios.setting(qnh);
        let src = if self.wx.live && !self.wx.live_station.is_empty() { self.wx.live_station.clone() } else { t!("game.standard").into() };
        let mut baro = self.radios.baro;
        wide_tile(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    tag(ui, t!("game.altimeter"));
                    big(ui, &format!("{set:.0}"), "hPa", Color32::WHITE);
                    note(ui, &format!("QNH {qnh:.0} hPa  ·  {src}"));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    if key(ui, "STD", baro == Some(1013.25), 56.0, 32.0).on_hover_text("1013 hPa").clicked() {
                        baro = Some(1013.25);
                    }
                    if key(ui, "QNH", baro.is_none(), 56.0, 32.0).on_hover_text("X").clicked() {
                        baro = None;
                    }
                    if key(ui, "+1", false, 44.0, 32.0).clicked() {
                        baro = Some(set.round() + 1.0);
                    }
                    if key(ui, "−1", false, 44.0, 32.0).clicked() {
                        baro = Some(set.round() - 1.0);
                    }
                });
            });
        });
        self.radios.baro = baro;
    }

    /// The data credits for the corner of the screen (the Google Maps logo
    /// goes before them while Google's data is shown, see `credits`).
    pub(crate) fn attribution(&self) -> String {
        let g = &self.src.google;
        let p = self.world.photo();
        let photo = if p.zone_r > 0.0 && p.stats.0 > 0 { format!("3D: {}  ·  ", if p.credits.is_empty() { "Google" } else { &p.credits }) } else { String::new() };
        let mut live = if self.live.enabled() && !self.live.planes.is_empty() { format!("  ·  {}", t!("game.traffic_adsb_lol_odbl")) } else { String::new() };
        if self.wx.live && (!self.wx.live_cells.is_empty() || self.wx.deck_goal.is_some()) {
            live += t!("game.weather_radar_rainviewer");
        }
        if self.mode != Mode::Menu && self.snow == snow::Mode::Auto && self.snowmap.shown().is_some() {
            live += t!("game.snow_cover_ims_u_s");
        }
        // The hand-made Antwerp scenery is built on Flemish open data (Modellicentie
        // voor gratis hergebruik: GRB footprints, DHMV II heights, the 2025 orthophoto).
        if self.mode != Mode::Menu && self.n_scenery > 0 {
            live += "  ·  EBAW: Bron: GRB, DHMV II, Luchtopnamen Digitaal Vlaanderen";
        }
        if self.mode != Mode::Menu && fgscenery::set().is_some() {
            live += "  ·  ";
            live += t!("game.fg_scenery_credit");
        }
        if self.mode == Mode::Menu && self.gclouds.shown {
            live += t!("game.clouds_live_cloud_maps_matt");
        }
        photo + &if g.enabled() {
            let c = g.attribution.lock();
            let c = if c.is_empty() { t!("game.imagery_google").to_string() } else { c.clone() };
            format!("{c}  ·  {}", attribution_rest())
        } else {
            format!("{}  ·  {}", attribution_default(), attribution_rest())
        } + &live
    }

    /// The bottom-right credits: Google's logo (its official outlined
    /// artwork, unaltered, 22 px with its outline, clear space round it) while
    /// their imagery or 3D tiles are on screen, then the data credits.
    /// the data credits: in full (the pause menu), behind a small label (the globe),
    /// or only google's logo while its imagery shows (flying).
    pub(crate) fn credits(&mut self, ctx: &egui::Context, how: Credits) {
        use egui::{Align2, Color32, RichText};
        // (Aircraft-picker stills show the aircraft alone.)
        if still_mode() { return; }
        let logo = self.google_shown().then(|| {
            self.gm_logo
                .get_or_insert_with(|| {
                    let img = image::load_from_memory(include_bytes!("../../assets/google_maps_logo.png")).expect("logo").to_rgba8();
                    let size = [img.width() as usize, img.height() as usize];
                    ctx.load_texture("google maps logo", egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw()), egui::TextureOptions::LINEAR)
                })
                .clone()
        });
        let text = self.attribution();
        // The logo on a line of its own at the right, above the credits (which
        // can run long), so nothing else on screen comes near it.
        if how == Credits::Logo && logo.is_none() {
            return;
        }
        let order = if how == Credits::Full { egui::Order::Foreground } else { egui::Order::Middle };
        egui::Area::new(egui::Id::unique("attr")).order(order).anchor(Align2::RIGHT_BOTTOM, [-12.0, -8.0]).show(ctx, |ui| {
            ui.with_layout(egui::Layout::bottom_up(egui::Align::Max), |ui| {
                let faint = Color32::from_rgba_unmultiplied(255, 255, 255, 110);
                let mut top = f32::INFINITY;
                match how {
                    Credits::Full => {
                        ui.set_max_width(ctx.content_rect().width() * 0.5);
                        top = ui.add(egui::Label::new(RichText::new(text).size(11.0).color(faint)).wrap()).rect.top();
                    }
                    Credits::Label => {
                        top = ui.label(RichText::new(tr_en("Map data")).size(11.5).color(faint)).on_hover_text(text).rect.top();
                    }
                    Credits::Logo => {}
                }
                if let Some(t) = logo {
                    let s = t.size_vec2();
                    ui.add_space(4.0);
                    top = top.min(ui.add(egui::Image::new(&t).fit_to_exact_size(egui::vec2(s.x * 22.0 / s.y, 22.0)).alt_text("Google Maps")).rect.top());
                }
                // (the pass read first: the context is locked inside `data_mut`)
                let pass = ctx.cumulative_pass_nr();
                ctx.data_mut(|d| d.insert_temp(egui::Id::unique("attr top"), (pass, top)));
            });
        });
    }

    /// The top of the data credits in the bottom-right corner, if they were
    /// drawn this frame or the last (`credits`), for what goes above them.
    pub(crate) fn credits_top(ctx: &egui::Context) -> Option<f32> {
        let (pass, top) = ctx.data(|d| d.get_temp::<(u64, f32)>(egui::Id::unique("attr top")))?;
        (pass + 1 >= ctx.cumulative_pass_nr() && top.is_finite()).then_some(top)
    }

    /// Whether Google's data is on screen (its credit is shown, HUD or not).
    pub(crate) fn google_shown(&self) -> bool {
        self.src.google.enabled() || self.world.photo().stats.0 > 0
    }

    /// The pause menu (Esc): full screen over the dimmed, stopped game. A
    /// column of big buttons on the left; the key list and the failures open
    /// in a panel beside it; Settings opens the settings screen (settings_ui.rs).
    pub(crate) fn pause_menu(&mut self, ctx: &egui::Context, act: &mut Option<PauseAct>, local: f64) {
        use egui::{Align2, Color32, RichText};
        use menu::{Page, ACCENT, DIM, TEXT};
        if self.pause_page.is_info() {
            self.pause_page = Page::Game;
        }
        if self.pause_page == Page::Settings {
            if settings_ui::show(ctx, self, true) {
                self.pause_page = Page::Game;
                self.pad_home = true;
            }
            return;
        }
        // The backdrop dims the scene (darkest behind the buttons) and keeps the mouse from the camera behind it.
        let screen = ctx.content_rect();
        egui::Area::new(egui::Id::unique("pause_dim")).order(egui::Order::Middle).fixed_pos(screen.min).show(ctx, |ui| {
            ui.allocate_response(screen.size(), egui::Sense::click());
            let p = ui.painter();
            p.rect_filled(screen, 0.0, Color32::from_black_alpha(150));
            let mut mesh = egui::Mesh::default();
            let (l, r) = (Color32::from_black_alpha(130), Color32::TRANSPARENT);
            let mid = screen.left() + screen.width() * 0.6;
            mesh.colored_vertex(screen.left_top(), l);
            mesh.colored_vertex(egui::pos2(mid, screen.top()), r);
            mesh.colored_vertex(egui::pos2(mid, screen.bottom()), r);
            mesh.colored_vertex(screen.left_bottom(), l);
            mesh.add_triangle(0, 1, 2);
            mesh.add_triangle(0, 2, 3);
            p.add(mesh);
        });
        let pad = padui::active();
        let margin = if screen.width() < 1100.0 { 40.0 } else { 72.0 };
        let col_w = 380.0f32.min(screen.width() * 0.4);
        egui::Area::new(egui::Id::unique("pause")).order(egui::Order::Foreground).anchor(Align2::LEFT_CENTER, [margin, 0.0]).show(ctx, |ui| {
            ui.set_width(col_w);
            menu::screen_heading(ui, t!("game.paused"));
            ui.add_space(22.0);
            ui.spacing_mut().item_spacing.y = 8.0;
            let page = self.pause_page;
            let resume = menu::big_button(ui, t!("game.resume"), Hint::of("Esc", "B"), true, false);
            if resume.clicked() {
                *act = Some(PauseAct::Resume);
            }
            if page == Page::Game {
                self.pad_home_focus(&resume);
            }
            ui.add_space(8.0);
            // the approach trainer's briefing, while there is a trainer flight.
            if self.trainer.is_some() {
                let b = menu::big_button(ui, t!("coach.ui_briefing"), Hint::None, false, page == Page::Briefing);
                if b.clicked() {
                    self.pause_page = if page == Page::Briefing { Page::Game } else { Page::Briefing };
                }
                if page == Page::Briefing {
                    self.pad_home_focus(&b);
                }
                // and its debrief: final once the flight has ended, else as it stands.
                let d = menu::big_button(ui, t!("debrief.title"), Hint::None, false, page == Page::Debrief);
                if d.clicked() {
                    if page == Page::Debrief {
                        self.pause_page = Page::Game;
                    } else {
                        if self.trainer.as_ref().is_some_and(|s| !s.ended) {
                            self.trainer_debrief(false);
                        }
                        self.pause_page = Page::Debrief;
                    }
                }
                if page == Page::Debrief {
                    self.pad_home_focus(&d);
                }
            } else if matches!(page, Page::Briefing | Page::Debrief) {
                self.pause_page = Page::Game;
            }
            for (p, text) in [(Page::Settings, t!("game.settings")), (Page::Logbook, t!("log.logbook")), (Page::Flights, tr_en("Flights and replay")), (Page::Controls, t!("game.controls_reference")), (Page::Failures, t!("game.failures_2"))] {
                let b = menu::big_button(ui, text, Hint::None, false, page == p);
                if b.clicked() {
                    self.pause_page = if page == p && p != Page::Settings { Page::Game } else { p };
                    self.pad_home = p == Page::Settings;
                }
                if page == p {
                    self.pad_home_focus(&b);
                }
            }
            ui.add_space(14.0);
            if menu::big_button(ui, t!("game.respawn_in_the_air"), Hint::of("R", ""), false, false).clicked() {
                *act = Some(PauseAct::Respawn);
            }
            // Leaving: back to the globe for a new start (its Menu button goes on to the main menu).
            if menu::big_button(ui, t!("game.end_flight"), Hint::None, false, false).clicked() {
                *act = Some(PauseAct::Globe);
            }
            if self.recon_live() && menu::big_button(ui, t!("recon.pause_end"), Hint::of("F9", ""), false, false).clicked() {
                *act = Some(PauseAct::EndCase);
            }
            ui.add_space(14.0);
            // Quit, quieter: a plain line rather than a big button.
            let q = ui.add(egui::Button::new(RichText::new(t!("game.quit_to_desktop")).font(menu::label()).color(DIM)).frame(false));
            if q.clicked() {
                *act = Some(PauseAct::Quit);
            }
            ui.add_space(18.0);
            if pad {
                padui::prompts(ui, &[("Dpad", tr_en("move")), ("A", tr_en("press")), ("B", tr_en("back"))], 20.0, 12.0, DIM);
            }
        });

        // Where and when, small in the top right corner.
        egui::Area::new(egui::Id::unique("pause_where")).order(egui::Order::Foreground).anchor(Align2::RIGHT_TOP, [-margin * 0.5, margin * 0.5]).show(ctx, |ui| {
            ui.with_layout(egui::Layout::top_down(egui::Align::Max), |ui| {
                ui.spacing_mut().item_spacing.y = 3.0;
                ui.label(RichText::new(self.spec.name).font(menu::item_title()).color(TEXT));
                ui.label(RichText::new(t!("game.local_2", menu::hhmm(local))).font(menu::caption()).color(DIM));
            });
        });

        // The key list or the failures, beside the buttons.
        // --trainer-overlays plate opens it here too.
        if self.pause_page == Page::Briefing && self.trainer.is_some() && std::mem::take(&mut self.trainer_ui.open_plate) {
            self.plate_open_chosen();
        }
        if self.pause_page == Page::Briefing && self.trainer.is_some() && self.trainer_ui.plate.open {
            // the plate, in the briefing's place, until it is closed.
            let x = margin + col_w + 48.0;
            let w = (screen.width() - x - margin).clamp(300.0, 820.0);
            let top = margin.max(64.0);
            self.plate_panel(ctx, egui::Rect::from_min_size(egui::pos2(x, top), egui::vec2(w, screen.height() - 2.0 * top)));
        } else if self.pause_page == Page::Briefing && self.trainer.is_some() {
            let x = margin + col_w + 48.0;
            let w = (screen.width() - x - margin).clamp(300.0, 820.0);
            let h = screen.height() - 2.0 * margin.max(64.0);
            egui::Area::new(egui::Id::unique("pause_page")).order(egui::Order::Foreground).fixed_pos(egui::pos2(x, margin.max(64.0))).show(ctx, |ui| {
                menu::panel().inner_margin(24.0).show(ui, |ui| {
                    ui.set_width(w - 48.0);
                    ui.set_max_height(h - 48.0);
                    if self.briefing_panel(ui) {
                        *act = Some(PauseAct::Resume);
                    }
                });
            });
        }
        if self.pause_page == Page::Debrief && self.trainer.is_some() {
            let x = margin + col_w + 48.0;
            let w = (screen.width() - x - margin).clamp(300.0, 820.0);
            let top = (margin * 0.5).max(40.0);
            let h = screen.height() - 2.0 * top;
            egui::Area::new(egui::Id::unique("pause_page")).order(egui::Order::Foreground).fixed_pos(egui::pos2(x, top)).show(ctx, |ui| {
                menu::panel().inner_margin(20.0).show(ui, |ui| {
                    ui.set_width(w - 40.0);
                    ui.set_max_height(h - 40.0);
                    self.debrief_panel(ui);
                });
            });
        }
        if matches!(self.pause_page, Page::Controls | Page::Failures | Page::Flights | Page::Logbook) {
            let x = margin + col_w + 48.0;
            let w = (screen.width() - x - margin).clamp(300.0, 820.0);
            let h = screen.height() - 2.0 * margin.max(64.0);
            egui::Area::new(egui::Id::unique("pause_page")).order(egui::Order::Foreground).fixed_pos(egui::pos2(x, margin.max(64.0))).show(ctx, |ui| {
                menu::panel().inner_margin(24.0).show(ui, |ui| {
                    ui.set_width(w - 48.0);
                    ui.set_max_height(h - 48.0);
                    let title = match self.pause_page { Page::Controls => t!("game.controls_reference"), Page::Flights => tr_en("Flights and replay"), Page::Logbook => t!("log.logbook"), _ => t!("game.failures_2") };
                    ui.label(RichText::new(title).font(menu::page_title()).color(Color32::WHITE));
                    ui.add_space(10.0);
                    egui::ScrollArea::vertical().auto_shrink([false, true]).show(ui, |ui| {
                        if self.pause_page == Page::Flights {
                            if self.flights_page(ui) {
                                *act = Some(PauseAct::Resume);
                            }
                        } else if self.pause_page == Page::Controls {
                            if !self.binds.keys.is_empty() {
                                ui.label(RichText::new(t!("game.some_keys_have_been_moved")).font(menu::caption()).color(ACCENT));
                            }
                            menu::controls_list(ui);
                        } else if self.pause_page == Page::Logbook {
                            self.logbook_compact(ui);
                        } else {
                            self.failures_page(ui);
                        }
                        padui::follow_focus(ui);
                    });
                });
            });
        }
    }

    /// The flight panel (Tab): a see-through column on the right, over the
    /// game that keeps running: instruments, places to go and the weather.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn info_panel(&mut self, ctx: &egui::Context, act: &mut Option<PauseAct>, lon: f64) {
        use egui::Align2;
        use menu::Page;
        if !self.info_page.is_info() {
            self.info_page = Page::Flight;
        }
        // in the middle, under the heading strip, clear of the alerts at the foot.
        let y = if self.hud_on() { flightui::HEADING_TOP + flightui::HEADING_H + 10.0 } else { 24.0 };
        let max_h = (ctx.content_rect().height() - y - 84.0 - 36.0 - 48.0).max(160.0);
        egui::Area::new(egui::Id::unique("info_panel")).anchor(Align2::CENTER_TOP, [0.0, y]).show(ctx, |ui| {
            // an area only offers last frame's height; a longer page needs the room up front.
            ui.set_max_height(max_h + 120.0);
            flightui::panel(ui, flightui::glass().inner_margin(16.0), |ui| {
                ui.set_width(flightui::CARD_W);
                let (to, close, x) = flightui::card_header(ui, self.info_page);
                self.pad_home_focus(&x);
                if let Some(p) = to {
                    self.info_page = p;
                }
                if close {
                    self.info_open = false;
                }
                ui.add_space(12.0);
                egui::ScrollArea::vertical().max_height(max_h).auto_shrink([false, true]).show(ui, |ui| {
                    ui.set_width(flightui::CARD_W);
                    ui.spacing_mut().item_spacing.y = 4.0;
                    match self.info_page {
                        Page::Places => self.places_page(ui, act),
                        Page::Radio => self.radio_page(ui),
                        Page::Autopilot => self.autopilot_page(ui),
                        Page::Weather => self.wx.card(ui, &mut self.utc, &mut self.doy, lon),
                        Page::Checklist => self.checklist_page(ui),
                        Page::Atc => self.atc_page(ui),
                        Page::Ground => self.ground_page(ui),
                        _ => self.flight_page(ui),
                    }
                    padui::follow_focus(ui);
                });
            });
        });
    }

    /// the flight page: an instrument list of the engine, fuel and power, how the aircraft is set up,
    /// what is wrong, and who else is flying.
    pub(crate) fn flight_page(&mut self, ui: &mut egui::Ui) {
        use egui::{Color32, RichText};
        use flightui::{inst_meter, inst_row, inst_rule, key, AMBER, LIT, SOFT};
        let bad = menu::BAD;
        let white = Color32::WHITE;
        let mut engine_btn: Option<bool> = None;
        let p = &self.plane;
        let w = ui.available_width();
        let rpm = p.prop_rate * 60.0 / std::f64::consts::TAU;
        let starting = p.starter_on || (p.prop_rate > 5.0 && !p.spec.is_jet() && p.ignition);
        // the engine, with its start or shut down button at the right.
        let (state, col) = if p.running { (t!("game.running_2"), white) } else if starting { (t!("game.starting_2"), AMBER) } else { (t!("game.off_3"), SOFT) };
        let detail = if let (Some(h), Some(rc)) = (p.heli(), p.spec.rotor) {
            // (A helicopter: NR, each engine's torque, and the collective lever.)
            let tq: Vec<String> = h.engines.iter().map(|e| format!("{:.0}", e.tq)).collect();
            format!("NR {:.0}%  ·  TQ {}%  ·  {} {:.0}%", h.nr(rc) * 100.0, tq.join("/"), t!("game.collective"), p.throttle * 100.0)
        } else if let Some((_, lit, n)) = p.engines() {
            t!("game.of_lit_0", lit, n, p.throttle * 100.0)
        } else if p.spec.motor().is_some() {
            // (A rocket motor: its turbopump, and the chamber's pressure as a share of full.)
            format!("PUMP {:.0}%  ·  PC {:.0}%  ·  {} {:.0}%", p.n1 * 100.0, p.power * 100.0, t!("game.thrust_2"), p.throttle * 100.0)
        } else if p.spec.is_jet() && p.reheat > 0.0 {
            format!("N1 {:.0}%  ·  {} {:.0}%", p.n1 * 100.0, t!("game.reheat"), p.reheat * 100.0)
        } else if p.spec.turboprop_shp().is_some() {
            // (A turboprop: the propellers' speed, and the power levers.)
            format!("{rpm:.0} rpm  ·  {} {:.0}%", t!("game.throttle_2"), p.throttle * 100.0)
        } else if p.spec.is_jet() {
            format!("N1 {:.0}%  ·  {} {:.0}%", p.n1 * 100.0, t!("game.thrust_2"), p.throttle * 100.0)
        } else {
            format!("{rpm:.0} rpm  ·  {} {:.0}%", t!("game.throttle_2"), p.throttle * 100.0)
        };
        let right = inst_row(ui, w, t!("game.engine"), state, col, &detail, 112.0);
        let on = p.running || p.starter_on;
        let mut b = ui.new_child(egui::UiBuilder::new().max_rect(egui::Rect::from_center_size(right.center(), egui::vec2(right.width(), 28.0))));
        if key(&mut b, if on { t!("game.shut_down") } else { t!("game.start") }, false, right.width(), 28.0).on_hover_text("F4").clicked() {
            engine_btn = Some(!on);
        }
        // fuel and power, each with a bar at the right.
        let low = p.fuel_frac() < 0.1;
        let left = match p.endurance() {
            Some(e) => t!("game.0_kg_h_h_02", p.fuel_flow * 3600.0, (e / 3600.0) as u32, (e / 60.0) as u32 % 60),
            None => t!("game.0_full", p.fuel_frac() * 100.0),
        };
        let right = inst_row(ui, w, t!("game.fuel"), &format!("{:.0} kg", p.fuel), if low { AMBER } else { white }, &left, 112.0);
        inst_meter(ui.painter(), right, p.fuel_frac() as f32, if low { AMBER } else { LIT });
        let el = &p.sys.elec;
        if !el.master {
            inst_row(ui, w, t!("game.electrics"), t!("game.off_4"), SOFT, t!("game.ins_turns_the_master_on"), 0.0);
        } else {
            let right = inst_row(ui, w, t!("game.electrics"), &format!("{:.1} V", el.volts), if p.sys.powered() { white } else { AMBER }, &t!("game.battery_0_0_a", el.charge * 100.0, el.amps), 112.0);
            inst_meter(ui.painter(), right, el.charge as f32, if el.charge < 0.2 { AMBER } else { LIT });
        }
        inst_rule(ui);
        // how it is set up, in two columns.
        let mut set: Vec<(&str, String, Color32)> = Vec::new();
        let gear = if p.gear >= 1.0 { t!("game.down_3") } else if p.gear <= 0.0 { t!("game.up_2") } else { t!("game.moving_2") };
        if let Some(h) = p.heli() {
            // (A helicopter: skids, no flaps; its AFCS and rotor brake instead.)
            set.push(("AFCS", if h.afcs.sas { "SAS ATT".into() } else { "OFF".into() }, if h.afcs.sas { white } else { AMBER }));
            set.push((t!("action.rotor_brake"), if h.rotor_brake { t!("game.set").into() } else { t!("game.off_5").into() }, if h.rotor_brake { AMBER } else { white }));
        } else {
            set.push((t!("game.gear"), gear.into(), if p.gear > 0.0 && p.gear < 1.0 { AMBER } else { white }));
            match &p.spec.lever {
                Some(l) => set.push((l.label(), l.notch(p.flap_set).to_string(), white)),
                None => set.push((t!("game.flaps"), format!("{:.0}°", p.flap_notch_deg()), white)),
            }
        }
        if p.spec.spoiler_cd > 0.0 {
            let sb = if p.spoilers > 0.6 { t!("game.ground") } else if p.speedbrake > 0.0 { t!("game.out_2") } else { t!("game.in") };
            set.push((t!("game.speedbrake"), sb.into(), white));
        }
        set.push((t!("game.brake"), if p.parking_brake { t!("game.set").into() } else { t!("game.off_5").into() }, if p.parking_brake { AMBER } else { white }));
        if !p.spec.is_jet() {
            set.push((t!("game.mixture"), format!("{:.0}%", p.mixture * 100.0), white));
        }
        if p.spec.chute.is_some() {
            let c = if p.spoilers > 0.0 { t!("game.out_3") } else if p.chute_spent { t!("game.gone_2") } else { t!("game.packed_2") };
            set.push((t!("game.drag_chute_2"), c.into(), white));
        }
        set.push((t!("game.mass"), format!("{:.0} kg", p.mass()), if p.cg_excess() != 0.0 { bad } else { white }));
        let half = ((w - 24.0) * 0.5).floor();
        for pair in set.chunks(2) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 24.0;
                for (k, v, col) in pair {
                    inst_row(ui, half, k, v, *col, "", 0.0);
                }
            });
        }
        // what is wrong, only when something is.
        let mut wrong: Vec<(String, Color32)> = Vec::new();
        if self.crashed {
            wrong.push((t!("game.crashed_r_to_respawn").into(), bad));
        }
        if p.sys.fail.any() {
            for i in (0..systems::Failures::N).filter(|&i| p.sys.fail.get(i)) {
                wrong.push((systems::Failures::label(i).to_string(), bad));
            }
        }
        for l in p.dmg.report() {
            wrong.push((l, AMBER));
        }
        if p.cg_excess() != 0.0 {
            wrong.push((t!("game.out_of_balance").into(), bad));
        }
        if !wrong.is_empty() {
            inst_rule(ui);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                let (r, _) = ui.allocate_exact_size(egui::vec2(112.0, 28.0), egui::Sense::hover());
                ui.painter().text(egui::pos2(r.left(), r.center().y), egui::Align2::LEFT_CENTER, t!("game.needs_attention"), menu::label(), menu::DIM);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(8.0, 4.0);
                    for (text, col) in &wrong {
                        egui::Frame::new().fill(col.gamma_multiply(0.18)).corner_radius(flightui::R_IN).inner_margin(egui::Margin::symmetric(8, 4)).show(ui, |ui| {
                            ui.label(RichText::new(text).font(menu::medium(13.5)).color(*col));
                        });
                    }
                });
            });
        }
        // who else is flying.
        inst_rule(ui);
        let me = p.pos;
        let nearest_live = self.live.planes.iter().min_by(|a, b| (a.pos - me).length().total_cmp(&(b.pos - me).length()));
        if !self.live.enabled() {
            inst_row(ui, w, t!("game.live_traffic"), t!("game.off_6"), SOFT, t!("game.settings_general"), 0.0);
        } else {
            let near = match nearest_live {
                Some(lp) => t!("game.nearest_1_km", lp.call, (lp.pos - me).length() / 1000.0),
                None => t!("game.waiting_for_data").to_string(),
            };
            inst_row(ui, w, t!("game.live_traffic"), &format!("{} {}", self.live.planes.len(), t!("game.aircraft_3")), white, &near, 0.0);
        }
        let server = self.mp.as_ref().map(|m| self.mp_server_name(&m.server)).unwrap_or_default();
        let (v, col, d) = match self.mp.as_ref().map(|m| m.status()) {
            Some(mp::Status::Connected) => (format!("{} {}", self.mp_players.len(), t!("game.pilots_nearby")), white, server),
            Some(mp::Status::Connecting) => (t!("game.connecting").to_string(), AMBER, server),
            Some(mp::Status::Error(e)) => (t!("game.no_connection_2").to_string(), bad, e),
            None if self.mp_on => (t!("game.searching").to_string(), AMBER, t!("game.for_the_fastest_server").to_string()),
            None => (t!("game.off_6").to_string(), SOFT, t!("game.esc_settings_multiplayer").to_string()),
        };
        inst_row(ui, w, t!("game.multiplayer"), &v, col, &d, 0.0);
        match engine_btn {
            Some(true) => self.plane.start_engine(),
            Some(false) => self.plane.stop_engine(),
            None => {}
        }
    }

    /// the go to page: start again here, find a place, the airports near and far.
    pub(crate) fn places_page(&mut self, ui: &mut egui::Ui, act: &mut Option<PauseAct>) {
        use flightui::{cells, chip, key, note, tag, GAP};
        let w = (ui.available_width() - GAP) * 0.5;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            if key(ui, t!("game.respawn_here"), false, w, 40.0).on_hover_text("R").clicked() {
                *act = Some(PauseAct::Respawn);
            }
            if key(ui, t!("game.search_a_place"), false, w, 40.0).on_hover_text("G").clicked() {
                *act = Some(PauseAct::GoTo);
            }
        });
        ui.add_space(10.0);
        tag(ui, t!("game.nearest_airports"));
        let db = airports::Db::get();
        let (la, lo, _) = geo::pos_to_lla(self.plane.pos);
        let near: Vec<(u32, f64)> = db.near(la.to_degrees(), lo.to_degrees(), 120_000.0).into_iter().filter(|(i, _)| { let a = &db.apts[*i as usize]; a.any_paved() || a.kind > 0 }).take(6).collect();
        if near.is_empty() {
            note(ui, t!("game.no_airfield_within_120_km"));
        }
        let here = geo::enu(self.plane.pos);
        for row in near.chunks(3) {
            cells(ui, 3, 96.0, |ui, k| {
                let Some(&(i, d)) = row.get(k) else { return };
                let a = &db.apts[i as usize];
                let to = geo::lla_to_pos(a.lat.to_radians(), a.lon.to_radians(), 0.0) - self.plane.pos;
                let brg = to.dot(here.0).atan2(to.dot(here.1)).to_degrees().rem_euclid(360.0);
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(&a.ident).font(menu::semibold(17.0)).color(egui::Color32::WHITE));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(egui::RichText::new(format!("{:.0} km  {brg:03.0}°", d / 1000.0)).font(menu::caption()).color(flightui::SOFT));
                    });
                });
                note(ui, &a.name);
                ui.add_space(2.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    let bw = (ui.available_width() - 6.0) * 0.5;
                    if key(ui, t!("game.runway"), false, bw, 26.0).on_hover_text(t!("game.line_up_on_the_runway")).clicked() {
                        *act = Some(PauseAct::Airport(i, false));
                    }
                    if key(ui, t!("game.final"), false, bw, 26.0).on_hover_text(t!("game.start_on_a_final_approach")).clicked() {
                        *act = Some(PauseAct::Airport(i, true));
                    }
                });
            });
        }
        ui.add_space(8.0);
        // Real accidents round about, from the NTSB's records.
        tag(ui, t!("recon.near_title"));
        let adb = accidents::Db::get();
        let near = adb.near(la.to_degrees(), lo.to_degrees(), 25_000.0);
        if near.is_empty() {
            note(ui, t!("recon.near_none"));
        }
        for &(i, d) in near.iter().take(4) {
            let r = &adb.recs[i as usize];
            let [cr, cg, cb] = r.cause.colour();
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("●").color(egui::Color32::from_rgb(cr, cg, cb)));
                let line = format!("{}  {}  {:.0} km", r.date_str(), r.aircraft().chars().take(22).collect::<String>(), d / 1000.0);
                if ui.add(egui::Button::new(egui::RichText::new(line).font(menu::caption()).color(flightui::SOFT)).frame(false)).on_hover_text(t!("recon.near_tip", ntsb = r.ntsb, cause = r.cause.name())).clicked() {
                    *act = Some(PauseAct::Case(i));
                }
            });
        }
        if near.len() > 4 {
            note(ui, &i18n::plural((near.len() - 4) as u64, "recon.near_more"));
        }
        ui.add_space(8.0);
        tag(ui, t!("game.airports_around_the_world"));
        let hint = if padui::active() { "" } else { t!("game.shift_click_for_a_final") };
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
            for (code, name) in menu::AIRPORTS {
                if let Some(i) = db.find(code) {
                    if chip(ui, code, true, false).on_hover_text(format!("{}{hint}", tr_en(name))).clicked() {
                        *act = Some(PauseAct::Airport(i, ui.input(|inp| inp.modifiers.shift)));
                    }
                }
            }
        });
        ui.add_space(10.0);
        tag(ui, t!("game.fly_to"));
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
            for (name, la, lo) in menu::QUICK {
                if chip(ui, tr_en(name), false, false).clicked() {
                    *act = Some(PauseAct::FlyTo(*la, *lo, name));
                }
            }
        });
    }
}
