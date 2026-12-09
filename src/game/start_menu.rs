//! The start screen's interface (the globe, the hangar, the menus).

use crate::*;

impl Game {
    /// The start screen drawn over the globe: labels, the chosen spot, and the panel.
    pub(crate) fn menu_ui(&mut self, vp: Mat4, cam: DVec3, cam_up: DVec3, cam_right: DVec3, w: f32, h: f32) -> ((Vec<egui::ClippedPrimitive>, egui::TexturesDelta, f32), vr::VrGlobeLabels) {
        let raw = self.egui_input();
        let mut go: Option<String> = None;
        let mut start = false;
        let mut jump: Option<(f64, f64, &'static str)> = None;
        let mut airport: Option<u32> = None;
        let mut vr_raw_labels = Vec::new();
        let vr_globe_mode = self.r.xr_active();
        let alt = self.menu.alt;
        self.src.google.update_attribution(self.menu.lat, self.menu.lon, alt);
        let out = self.egui_ctx.clone().run_ui(raw, |root| {
            let ctx = &root.ctx().clone();
            self.pad_pass(ctx);
            self.toasts_ui(ctx);
            self.shader_compile_badge(ctx, false);
            // a fade between screens and their tabs.
            let tab = match self.menu.screen {
                menu::Screen::Career => self.career.view.tab as u64,
                menu::Screen::Logbook => self.pilot_tab as u64,
                menu::Screen::Activities => self.activity_tab as u64,
                menu::Screen::Settings => self.settings_sec as u64,
                _ => 0,
            };
            menu::transition(ctx, 1 + ((self.menu.screen as u64) << 8 | tab), &[egui::Order::Middle, egui::Order::Foreground]);
            // The main menu, the aircraft and the settings screens each take
            // the whole window; the rest of this draws the globe's.
            match self.menu.screen {
                menu::Screen::Main => {
                    self.main_menu(ctx);
                    padui::focus_ring(ctx, menu::ACCENT);
                    self.vr_ui_finish(ctx);
                    return;
                }
                menu::Screen::Settings => {
                    if settings_ui::show(ctx, self, false) {
                        self.menu.screen = self.menu.set_back;
                        self.pad_home = true;
                    }
                    padui::focus_ring(ctx, menu::ACCENT);
                    self.vr_ui_finish(ctx);
                    return;
                }
                menu::Screen::Aircraft => {
                    self.aircraft_screen(ctx);
                    padui::focus_ring(ctx, menu::ACCENT);
                    self.vr_ui_finish(ctx);
                    return;
                }
                menu::Screen::Logbook => {
                    self.logbook_screen(ctx);
                    padui::focus_ring(ctx, menu::ACCENT);
                    self.vr_ui_finish(ctx);
                    return;
                }
                menu::Screen::Career => {
                    self.career_screen(ctx);
                    padui::focus_ring(ctx, menu::ACCENT);
                    self.vr_ui_finish(ctx);
                    return;
                }
                menu::Screen::Activities => {
                    self.activities_screen(ctx);
                    padui::focus_ring(ctx, menu::ACCENT);
                    self.vr_ui_finish(ctx);
                    return;
                }
                menu::Screen::Fly => {}
            }
            use egui::{Align2, Color32, RichText};
            let ppp = ctx.pixels_per_point();
            // With a gamepad, X starts at the crosshair in the middle of the screen.
            let aim = padui::active().then(|| egui::pos2(w * self.view_cx as f32 / ppp, h * 0.5 / ppp));
            // Screen position of a place, if it is on the near side of the planet.
            let project = |lat: f64, lon: f64| -> Option<egui::Pos2> {
                let p = geo::lla_to_pos(lat.to_radians(), lon.to_radians(), 0.0);
                if p.normalize().dot((cam - p).normalize()) < 0.05 {
                    return None;
                }
                let c = vp * (p - cam).as_vec3().extend(1.0);
                if c.w <= 0.0 {
                    return None;
                }
                let (x, y) = ((c.x / c.w * 0.5 + 0.5) * w, (0.5 - c.y / c.w * 0.5) * h);
                (x > -50.0 && y > -50.0 && x < w + 50.0 && y < h + 50.0).then(|| egui::pos2(x / ppp, y / ppp))
            };
            let painter = ctx.layer_painter(egui::LayerId::background());
            let near_side_pos = |lat: f64, lon: f64| -> Option<(Vec3, Vec3, Vec3, f32)> {
                let p = geo::lla_to_pos(lat.to_radians(), lon.to_radians(), 0.0);
                if p.normalize().dot((cam - p).normalize()) < 0.05 {
                    return None;
                }
                let rel = (p - cam).as_vec3();
                let (right, up, scale) = vr::globe_label_basis(rel, cam_up.as_vec3(), cam_right.as_vec3())?;
                Some((rel, right, up, scale))
            };
            let push_vr_text = |at: egui::Pos2, text: &str, size: f32, color: Color32, shapes: &mut Vec<egui::Shape>| {
                let galley = painter.layout_no_wrap(text.to_string(), menu::medium(size), color);
                let pos = Align2::LEFT_CENTER.anchor_size(at, galley.size()).min;
                shapes.push(egui::Shape::galley(pos, galley, color));
            };
            let label = |p: egui::Pos2, text: &str, size: f32, col: Color32| {
                painter.text(p + egui::vec2(1.0, 1.0), Align2::LEFT_CENTER, text, menu::medium(size), Color32::from_black_alpha(200));
                painter.text(p, Align2::LEFT_CENTER, text, menu::medium(size), col);
            };
            // (where the other players are on screen: city names give way to theirs)
            let mp_at: Vec<egui::Pos2> = self.mp_world.iter().filter_map(|sp| project(sp.lat_deg(), sp.lon_deg())).collect();
            if alt > 25_000.0 {
                // cities next to the start marker give way to its label.
                let pick_at = self.menu.pick.and_then(|(la, lo)| project(la, lo));
                // and to the flight plan's destination.
                let dest_at = self.plan.destination().and_then(|w| project(w.lat, w.lon));
                for (name, lat, lon, tier) in menu::CITIES {
                    if *tier > 1 && alt > 7.0e6 {
                        continue;
                    }
                    let clear = |p: &egui::Pos2| pick_at.is_none_or(|k| (*p - k).length() > 70.0) && dest_at.is_none_or(|k| (*p - k).length() > 70.0) && mp_at.iter().all(|m| (m.y - p.y).abs() > 16.0 || (m.x - p.x).abs() > 90.0);
                    if let Some(p) = project(*lat, *lon).filter(clear) {
                        if !vr_globe_mode {
                            painter.circle_filled(p, 2.5, Color32::from_rgba_unmultiplied(255, 255, 255, 220));
                            label(p + egui::vec2(7.0, 0.0), tr_en(name), if *tier == 1 { 14.0 } else { 12.5 }, Color32::from_rgba_unmultiplied(255, 255, 255, 225));
                        }
                    }
                    if vr_globe_mode {
                        if let Some((rel, right, up, scale)) = near_side_pos(*lat, *lon) {
                            let col = Color32::from_rgba_unmultiplied(255, 255, 255, 225);
                            let mut shapes = vec![egui::Shape::circle_filled(egui::Pos2::ZERO, 2.5, col)];
                            push_vr_text(egui::pos2(7.0, 0.0), tr_en(name), if *tier == 1 { 14.0 } else { 12.5 }, col, &mut shapes);
                            vr_raw_labels.push((rel, right, up, scale, shapes));
                        }
                    }
                }
            }
            // Airports, once zoomed in far enough to tell them apart. Each one can be clicked.
            self.menu.markers.clear();
            if alt < 450_000.0 {
                let db = airports::Db::get();
                let mut n = 0;
                for (i, _) in db.near(self.menu.lat, self.menu.lon, (alt * 1.6).min(600_000.0)) {
                    let a = &db.apts[i as usize];
                    if a.kind < 1 && alt > 60_000.0 || a.kind < 2 && alt > 200_000.0 || !a.any_paved() || n >= 80 {
                        continue;
                    }
                    if let Some(p) = project(a.lat, a.lon) {
                        n += 1;
                        self.menu.markers.push((i, p.x * ppp, p.y * ppp));
                        let chosen = self.menu.airport == Some(i);
                        let hover = ctx.pointer_hover_pos().is_some_and(|h| (h - p).length() < 14.0 / ppp) || aim.is_some_and(|c| (c - p).length() < 28.0);
                        let col = if chosen || hover { menu::ACCENT } else if a.kind == 2 { Color32::from_rgb(120, 200, 255) } else { Color32::from_rgb(170, 200, 220) };
                        if hover && !vr_globe_mode {
                            painter.circle_stroke(p, 8.0, egui::Stroke::new(1.5, col));
                            label(p + egui::vec2(if chosen { 18.0 } else { 6.0 }, 16.0), &a.name.chars().take(40).collect::<String>(), 13.0, col);
                        }
                        if !vr_globe_mode {
                            painter.rect_filled(egui::Rect::from_center_size(p, egui::vec2(5.0, 5.0)), 1.0, col);
                        }
                        // the chosen airport is named by the start marker.
                        if !chosen && !vr_globe_mode {
                            label(p + egui::vec2(6.0, 0.0), &a.ident, if a.kind == 2 { 13.0 } else { 12.0 }, col);
                        }
                        if vr_globe_mode {
                            if let Some((rel, right, up, scale)) = near_side_pos(a.lat, a.lon) {
                                let mut shapes = vec![egui::Shape::rect_filled(egui::Rect::from_center_size(egui::Pos2::ZERO, egui::vec2(5.0, 5.0)), 1.0, col)];
                                if hover {
                                    push_vr_text(egui::pos2(7.0, 15.0), &a.name.chars().take(40).collect::<String>(), 13.0, col, &mut shapes);
                                }
                                if !chosen {
                                    push_vr_text(egui::pos2(6.0, 0.0), &a.ident, if a.kind == 2 { 13.0 } else { 12.0 }, col, &mut shapes);
                                }
                                vr_raw_labels.push((rel, right, up, scale, shapes));
                            }
                        }
                    }
                }
            }
            // The other players (multiplayer, connected): an arrow each, the
            // way they fly, with their name; more about them under the mouse.
            if !self.mp_world.is_empty() {
                let col = MP_COLOUR;
                let shade = Color32::from_black_alpha(170);
                let d = (alt / 111_000.0 * 0.03).clamp(0.002, 0.6);
                let crowd = self.mp_world.len() > 24 && alt > 3.0e6;
                // (a name that would overlap one already written is left to the mouse)
                let mut named: Vec<egui::Rect> = Vec::new();
                for sp in &self.mp_world {
                    let (la, lo) = (sp.lat_deg(), sp.lon_deg());
                    let Some(p) = project(la, lo) else { continue };
                    let h = sp.heading_deg().to_radians();
                    let ahead = project(la + d * h.cos(), lo + d * h.sin() / la.to_radians().cos().max(0.05));
                    let dir = ahead.map(|a| a - p).filter(|v| v.length() > 0.05).map(|v| v.normalized()).unwrap_or(egui::vec2(0.0, -1.0));
                    let side = egui::vec2(-dir.y, dir.x);
                    let arrow = |k: f32| vec![p + dir * 8.0 * k, p - dir * 5.0 * k + side * 5.5 * k, p - dir * 2.0 * k, p - dir * 5.0 * k - side * 5.5 * k];
                    let hover = ctx.pointer_hover_pos().is_some_and(|m| (m - p).length() < 12.0) || aim.is_some_and(|c| (c - p).length() < 20.0);
                    let k = if hover { 1.35 } else { 1.0 };
                    let at = p + egui::vec2(11.0, 0.0);
                    let room = egui::Rect::from_min_size(at - egui::vec2(0.0, 9.0), egui::vec2(9.0 * sp.name.chars().count() as f32 + 8.0, 18.0));
                    if !vr_globe_mode {
                        painter.add(egui::Shape::closed_line(arrow(k), egui::Stroke::new(3.0, shade)));
                        // (two triangles: the arrowhead's notch makes it concave)
                        let a = arrow(k);
                        painter.add(egui::Shape::convex_polygon(vec![a[0], a[1], a[2]], col, egui::Stroke::NONE));
                        painter.add(egui::Shape::convex_polygon(vec![a[0], a[2], a[3]], col, egui::Stroke::NONE));
                    }
                    if !vr_globe_mode && (hover || (!crowd && named.iter().all(|r| !r.intersects(room)))) {
                        label(at, &sp.name, 13.0, col);
                        named.push(room);
                    }
                    if hover && !vr_globe_mode {
                        let ac = mp_proto::AIRCRAFT.get(sp.aircraft as usize).copied().unwrap_or("?");
                        let how = if sp.flags & mp_proto::F_GROUND != 0 { t!("game.on_the_ground").to_string() } else { format!("{:.0} ft  ·  {} kt  ·  {:03.0}°", sp.alt_m() * 3.28084, sp.speed, sp.heading_deg()) };
                        label(p + egui::vec2(11.0, 15.0), &format!("{ac}  ·  {how}"), 11.5, Color32::from_rgba_unmultiplied(255, 255, 255, 220));
                    }
                    if vr_globe_mode {
                        if let Some((rel, right, up, scale)) = near_side_pos(la, lo) {
                            let mut shapes = vec![egui::Shape::circle_filled(egui::Pos2::ZERO, 3.0, col)];
                            if hover || !crowd {
                                push_vr_text(egui::pos2(8.0, 0.0), &sp.name, 13.0, col, &mut shapes);
                            }
                            if hover {
                                let ac = mp_proto::AIRCRAFT.get(sp.aircraft as usize).copied().unwrap_or("?");
                                let how = if sp.flags & mp_proto::F_GROUND != 0 { t!("game.on_the_ground").to_string() } else { format!("{:.0} ft  ·  {} kt  ·  {:03.0}°", sp.alt_m() * 3.28084, sp.speed, sp.heading_deg()) };
                                push_vr_text(egui::pos2(8.0, 15.0), &format!("{ac}  ·  {how}"), 11.5, Color32::from_rgba_unmultiplied(255, 255, 255, 220), &mut shapes);
                            }
                            vr_raw_labels.push((rel, right, up, scale, shapes));
                        }
                    }
                }
            }
            // flight plan route.
            // runways of the departure and arrival, the chosen ends lit, once close enough to see.
            if alt < 600_000.0 {
                let db = airports::Db::get();
                let ends = [(self.menu.airport, self.menu.runway.clone()), (self.planner.to.or_else(|| self.plan.destination().and_then(|w| db.find(&w.ident))), self.planner.arr_rwy.clone())];
                for (apt, chosen) in ends {
                    let Some(i) = apt else { continue };
                    for r in &db.apts[i as usize].rwys {
                        let (Some(a), Some(b)) = (r.pos[0], r.pos[1]) else { continue };
                        let (Some(pa), Some(pb)) = (project(a.0, a.1), project(b.0, b.1)) else { continue };
                        painter.line_segment([pa, pb], egui::Stroke::new(5.0, Color32::from_black_alpha(160)));
                        painter.line_segment([pa, pb], egui::Stroke::new(3.0, Color32::from_gray(150)));
                        for (e, (p0, p1)) in [(0, (pa, pb)), (1, (pb, pa))] {
                            if chosen.as_deref() != Some(r.ident[e].trim()) {
                                continue;
                            }
                            // lit from its threshold, an arrow the way it is flown.
                            painter.line_segment([p0, p1], egui::Stroke::new(3.0, menu::ACCENT));
                            let dir = (p1 - p0).normalized();
                            let side = egui::vec2(-dir.y, dir.x);
                            let tip = p0 - dir * 10.0;
                            painter.add(egui::Shape::convex_polygon(vec![tip, tip - dir * 12.0 + side * 6.0, tip - dir * 12.0 - side * 6.0], menu::ACCENT, egui::Stroke::NONE));
                            if alt < 150_000.0 {
                                label(p0 - dir * 28.0 + side * 10.0, &format!("RWY {}", r.ident[e].trim()), 13.0, menu::ACCENT);
                            }
                        }
                    }
                }
            }
            // flight plan route: legs coloured by procedure, chart symbols, labels that do not overlap.
            if !self.plan.is_empty() {
                let shade = egui::Stroke::new(4.5, Color32::from_black_alpha(120));
                let legs = self.plan.legs(self.menu.pick);
                let first = usize::from(self.menu.pick.is_none());
                for (k, (a, b, d, _)) in legs.iter().enumerate() {
                    let col = self.plan.wps.get(k + first).map(planner::wp_colour).unwrap_or(ROUTE_COLOUR);
                    let n = (d / 40_000.0).clamp(2.0, 96.0) as usize;
                    let pts: Vec<Option<egui::Pos2>> = (0..=n)
                        .map(|j| {
                            let (la, lo) = flightplan::between(*a, *b, j as f64 / n as f64);
                            project(la, lo)
                        })
                        .collect();
                    for st in [shade, egui::Stroke::new(2.5, col)] {
                        for w in pts.windows(2) {
                            if let (Some(p0), Some(p1)) = (w[0], w[1]) {
                                painter.line_segment([p0, p1], st);
                            }
                        }
                    }
                }
                // the two airports' labels come first; the rest give way to them and to each other.
                let mut named: Vec<egui::Rect> = self.menu.pick.into_iter().chain(self.plan.destination().map(|w| w.at())).filter_map(|(la, lo)| project(la, lo)).map(|p| egui::Rect::from_min_size(p - egui::vec2(10.0, 12.0), egui::vec2(90.0, 24.0))).collect();
                let n = self.plan.wps.len();
                for (i, wp) in self.plan.wps.iter().enumerate() {
                    let Some(p) = project(wp.lat, wp.lon) else { continue };
                    let col = planner::wp_colour(wp);
                    // a runway threshold sits on its airport: the airport speaks for it.
                    if wp.ident.starts_with("RW") && wp.kind == flightplan::Kind::Airport && alt > 150_000.0 {
                        continue;
                    }
                    let ends = i + 1 == n || wp.kind == flightplan::Kind::Airport;
                    planner::symbol(&painter, p, wp.kind, col, ends);
                    let hover = ctx.pointer_hover_pos().is_some_and(|m| (m - p).length() < 10.0);
                    let text = if ends && i + 1 == n { wp.ident.clone() } else { match wp.alt { Some(a) if hover || alt < 300_000.0 => format!("{} {}", wp.ident, a.text()), _ => wp.ident.clone() } };
                    let size = if ends { 15.0 } else { 12.5 };
                    let room = egui::Rect::from_min_size(p + egui::vec2(9.0, -9.0), egui::vec2(7.5 * text.chars().count() as f32 + 6.0, 18.0));
                    if hover || i + 1 == n || named.iter().all(|r| !r.intersects(room)) {
                        label(p + egui::vec2(10.0, 0.0), &text, size, if ends { Color32::WHITE } else { col });
                        named.push(room);
                    }
                    if hover {
                        let via = wp.phase.as_ref().map(|(ph, nm)| format!("{} {nm}", ph.tag())).or(wp.via.clone()).unwrap_or_else(|| "DCT".into());
                        label(p + egui::vec2(10.0, 16.0), &format!("{}  ·  {}  ·  {via}", wp.kind.tag(), wp.name), 11.5, Color32::from_white_alpha(220));
                    }
                }
            }
            if let Some((lat, lon)) = self.menu.pick {
                if let Some(p) = project(lat, lon) {
                    if !vr_globe_mode {
                        let accent = menu::ACCENT;
                        let pulse = 11.0 + 3.0 * (self.real * 3.0).sin() as f32;
                        painter.circle_stroke(p, pulse, egui::Stroke::new(2.0, accent));
                        painter.circle_filled(p, 3.5, accent);
                        let name = self.menu.airport.map(|i| airports::Db::get().apts[i as usize].ident.clone());
                        label(p + egui::vec2(18.0, 0.0), &name.unwrap_or_else(|| t!("game.start_here").to_string()), 16.0, accent);
                    }
                }
                if vr_globe_mode {
                    if let Some((rel, right, up, scale)) = near_side_pos(lat, lon) {
                        let accent = menu::ACCENT;
                        let mut shapes = vec![egui::Shape::circle_filled(egui::Pos2::ZERO, 3.5, accent)];
                        let name = self.menu.airport.map(|i| airports::Db::get().apts[i as usize].ident.clone());
                        push_vr_text(egui::pos2(18.0, 0.0), &name.unwrap_or_else(|| t!("game.start_here").to_string()), 16.0, accent, &mut shapes);
                        vr_raw_labels.push((rel, right, up, scale, shapes));
                    }
                }
            }
            if let Some(c) = aim {
                let st = egui::Stroke::new(1.5, Color32::from_white_alpha(200));
                let sh = egui::Stroke::new(3.0, Color32::from_black_alpha(110));
                for s in [sh, st] {
                    painter.circle_stroke(c, 9.0, s);
                    for d in [egui::vec2(1.0, 0.0), egui::vec2(-1.0, 0.0), egui::vec2(0.0, 1.0), egui::vec2(0.0, -1.0)] {
                        painter.line_segment([c + d * 13.0, c + d * 20.0], s);
                    }
                }
            }
            use menu::{ACCENT, DIM, TEXT};
            const W: f32 = 340.0;
            const M: f32 = 22.0;
            let screen = ctx.content_rect();
            // Top left: back to the main menu, then the aircraft card (hangar_ui.rs).
            let mut back = false;
            egui::Area::new(egui::Id::unique("menu_back")).fixed_pos(egui::pos2(M, M)).show(ctx, |ui| {
                let (r, resp) = ui.allocate_exact_size(egui::vec2(132.0, 34.0), egui::Sense::click());
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, t!("game.menu")));
                let lit = menu::ease(ctx, resp.id, resp.hovered() || resp.has_focus());
                let p = ui.painter();
                p.rect_filled(r, menu::R_WIDGET, menu::mix(menu::PANEL, Color32::from_rgba_premultiplied(40, 47, 58, 238), lit));
                p.rect_stroke(r, menu::R_WIDGET, egui::Stroke::new(1.0, menu::mix(menu::LINE_HI, Color32::from_white_alpha(70), lit)), egui::StrokeKind::Inside);
                menu::chevron(p, r.left_center() + egui::vec2(16.0 - 3.0 * lit, 0.0), 5.5, 2.0, menu::mix(TEXT, ACCENT, lit));
                p.text(r.left_center() + egui::vec2(30.0, 0.0), Align2::LEFT_CENTER, t!("game.menu"), menu::label(), menu::mix(TEXT, Color32::WHITE, lit));
                match Hint::of("Esc", "B") {
                    Hint::Text(h) => {
                        let w = menu::cap_width(p, h);
                        menu::paint_cap(p, egui::Rect::from_min_size(egui::pos2(r.right() - 8.0 - w, r.center().y - 11.0), egui::vec2(w, 22.0)), h, 0.8);
                    }
                    Hint::Pad(spec) => {
                        let x = r.right() - 10.0 - padui::spec_width(p, spec, 18.0);
                        padui::paint_spec(p, x, r.center().y, spec, 18.0, DIM);
                    }
                    Hint::None => {}
                }
                if resp.clicked() {
                    back = true;
                }
                if self.menu.pick.is_none() {
                    self.pad_home_focus(&resp);
                }
            });
            if back {
                self.menu_back();
            }
            // Top middle, while multiplayer is on: how many fly (they are on
            // the globe), or how the connection stands; it opens its settings.
            if self.mp_on {
                let (col, line) = self.mp_line();
                let (title, sub) = match self.mp_flying() {
                    Some(n) => (n, line),
                    None => (line, String::new()),
                };
                let mut open = false;
                egui::Area::new(egui::Id::unique("menu_mp")).anchor(Align2::CENTER_TOP, [0.0, M]).show(ctx, |ui| {
                    let tg = ui.painter().layout_no_wrap(title.clone(), menu::label(), TEXT);
                    let sg = ui.painter().layout_no_wrap(sub.clone(), menu::caption(), DIM);
                    let w = (tg.size().x.max(sg.size().x) + 52.0).clamp(160.0, (screen.width() - 2.0 * (W + 2.0 * M)).max(160.0));
                    let h = if sub.is_empty() { 34.0 } else { 46.0 };
                    let (r, resp) = ui.allocate_exact_size(egui::vec2(w, h), egui::Sense::click());
                    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, t!("game.multiplayer")));
                    let lit = menu::ease(ctx, resp.id, resp.hovered() || resp.has_focus());
                    let p = ui.painter().with_clip_rect(r);
                    p.rect_filled(r, menu::R_WIDGET, menu::mix(menu::PANEL, Color32::from_rgba_premultiplied(40, 47, 58, 238), lit));
                    p.rect_stroke(r, menu::R_WIDGET, egui::Stroke::new(1.0, menu::mix(menu::LINE_HI, Color32::from_white_alpha(70), lit)), egui::StrokeKind::Inside);
                    p.circle_filled(egui::pos2(r.left() + 18.0, r.center().y), 4.0, col);
                    if sub.is_empty() {
                        p.galley(egui::pos2(r.left() + 32.0, r.center().y - tg.size().y * 0.5), tg, menu::mix(TEXT, Color32::WHITE, lit));
                    } else {
                        p.galley(egui::pos2(r.left() + 32.0, r.top() + 6.0), tg, menu::mix(TEXT, Color32::WHITE, lit));
                        p.galley(egui::pos2(r.left() + 32.0, r.bottom() - 6.0 - sg.size().y), sg, DIM);
                    }
                    if resp.clicked() {
                        open = true;
                    }
                });
                if open {
                    self.open_settings(settings_ui::Section::Multiplayer, menu::Screen::Fly);
                }
            }
            if self.planner.open {
                self.planner_ui(ctx, &mut start);
            } else {
                let r = self.aircraft_window(ctx, W, egui::pos2(M, M + 34.0 + 10.0));

                // Below it: where to start. Search, places and airports fold away;
                // the chosen spot and take-off stay in view.
                let top = r.bottom() + 12.0;
                // room for the pinned start point and take off, as last frame.
                let foot_h = ctx.data(|d| d.get_temp::<f32>(egui::Id::unique("globe_pinned_h"))).unwrap_or(150.0);
                // the list gives up height first so the panel never overlaps the aircraft card.
                // (the title, the search, its hint and the tabs above the list)
                let body_h = (screen.bottom() - M - top - 40.0 - 28.0 - 104.0 - foot_h).max(80.0);
                // whole rows of buttons only (40 each, the last without its gap).
                let body_h = ((body_h + 8.0) / 40.0).floor().max(2.0) * 40.0 - 8.0;
                egui::Area::new(egui::Id::unique("menu")).anchor(Align2::LEFT_TOP, [M, top]).show(ctx, |ui| {
                    ui.set_max_height(screen.bottom() - M - top);
                    menu::panel().inner_margin(16.0).show(ui, |ui| {
                        ui.set_width(W - 32.0);
                        menu::window_title(ui, t!("game.start_location"));
                        // the search: a field and its button on one line.
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            let bw = 76.0;
                            let resp = ui.add(egui::TextEdit::singleline(&mut self.menu.search).desired_width(ui.available_width() - bw - 6.0).hint_text(t!("game.city_address_or_airport_sfo")).font(menu::label()).margin(egui::vec2(10.0, 8.0)));
                            let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                            if (menu::choice(ui, t!("game.go"), false, bw).clicked() || enter) && !self.menu.search.trim().is_empty() {
                                go = Some(self.menu.search.trim().to_string());
                            }
                        });
                        ui.add_space(10.0);
                        // what is typed, else the places or the airports to pick from.
                        let hits = airports::Db::get().search(&self.menu.search, 6);
                        let tab_id = egui::Id::unique("start_tab_airports");
                        let mut airports_tab = ctx.data(|d| d.get_temp::<bool>(tab_id)).unwrap_or(false);
                        if hits.is_empty() {
                            menu::segments(ui, |ui| {
                                menu::seg(ui, &mut airports_tab, false, t!("game.places"));
                                menu::seg(ui, &mut airports_tab, true, t!("game.airports"));
                            });
                            ctx.data_mut(|d| d.insert_temp(tab_id, airports_tab));
                            ui.add_space(8.0);
                        }
                        egui::ScrollArea::vertical().max_height(body_h).auto_shrink([false, true]).scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible).show(ui, |ui| {
                            ui.set_width(ui.available_width() - 10.0);
                            let db = airports::Db::get();
                            if !hits.is_empty() {
                                // full width rows: the code, then the name.
                                for i in hits {
                                    let a = &db.apts[i as usize];
                                    let on = self.menu.airport == Some(i);
                                    let (r, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 40.0), egui::Sense::click());
                                    let lit = menu::ease(ctx, resp.id, resp.hovered() || resp.has_focus());
                                    let p = ui.painter();
                                    p.rect_filled(r, menu::R_WIDGET, if on { menu::CHOSEN } else { menu::mix(menu::RAISED, menu::RAISED_HI, lit) });
                                    p.rect_stroke(r, menu::R_WIDGET, egui::Stroke::new(1.0, if on { ACCENT } else { menu::LINE_HI }), egui::StrokeKind::Inside);
                                    let code = p.layout_no_wrap(a.ident.clone(), menu::semibold(15.0), Color32::WHITE);
                                    let cw = code.size().x;
                                    p.galley(egui::pos2(r.left() + 12.0, r.center().y - code.size().y * 0.5), code, Color32::WHITE);
                                    let name = menu::one_line(p, &a.name, menu::caption(), DIM, r.width() - cw - 36.0);
                                    p.galley(egui::pos2(r.left() + 24.0 + cw, r.center().y - name.size().y * 0.5), name, DIM);
                                    if resp.clicked() {
                                        airport = Some(i);
                                    }
                                    ui.add_space(2.0);
                                }
                            } else if airports_tab {
                                let codes: Vec<(&str, Option<u32>)> = menu::AIRPORTS.iter().map(|(c, _)| (*c, db.find(c))).filter(|(_, i)| i.is_some()).collect();
                                let items: Vec<(&str, bool)> = codes.iter().map(|(c, i)| (*c, self.menu.airport == *i)).collect();
                                if let Some(k) = menu::choice_grid(ui, 4, &items) {
                                    airport = codes[k].1;
                                }
                                ui.add_space(2.0);
                                menu::hint(ui, if padui::active() { t!("game.or_put_an_airport_square") } else { t!("game.or_click_an_airport_square") });
                            } else {
                                let items: Vec<(&str, bool)> = menu::QUICK.iter().map(|(name, lat, lon)| (tr_en(name), self.menu.pick == Some((*lat, *lon)))).collect();
                                if let Some(k) = menu::choice_grid(ui, 2, &items) {
                                    let (name, lat, lon) = menu::QUICK[k];
                                    jump = Some((lat, lon, name));
                                }
                            }
                            padui::follow_focus(ui);
                        });
                        // pinned under the list: the start point, a summary and take off.
                        let pin_top = ui.cursor().top();
                        let db = airports::Db::get();
                        menu::rule(ui);
                        menu::heading(ui, t!("game.start_point"));
                        ui.add_space(4.0);
                        match self.menu.pick {
                            Some((lat, lon)) => {
                                let name = if self.menu.pick_name.is_empty() { menu::latlon(lat, lon) } else { self.menu.pick_name.chars().take(90).collect() };
                                ui.add(egui::Label::new(RichText::new(name).font(menu::item_title()).color(Color32::WHITE)).wrap());
                                ui.add_space(8.0);
                                match self.menu.airport {
                                    Some(i) => {
                                        let a = &db.apts[i as usize];
                                        let items = [(tr_en("Stand"), self.menu.start == menu::Start::Stand), (t!("game.runway"), self.menu.start == menu::Start::Runway), (t!("game.final"), self.menu.start == menu::Start::Approach), (t!("game.overhead"), self.menu.start == menu::Start::Overhead)];
                                        if let Some(k) = menu::choice_grid(ui, 4, &items) {
                                            self.menu.start = [menu::Start::Stand, menu::Start::Runway, menu::Start::Approach, menu::Start::Overhead][k];
                                        }
                                        if !matches!(self.menu.start, menu::Start::Overhead | menu::Start::Stand) && !a.rwys.is_empty() {
                                            let into_wind = t!("game.into_the_wind");
                                            menu::form_row(ui, t!("game.runway"), "", |ui| {
                                                egui::ComboBox::from_id_salt("start_runway").width(150.0).selected_text(RichText::new(self.menu.runway.clone().unwrap_or_else(|| into_wind.to_string())).font(menu::label())).show_ui(ui, |ui| {
                                                    ui.selectable_value(&mut self.menu.runway, None, into_wind);
                                                    for r in &a.rwys {
                                                        for id in r.ident.iter().filter(|id| !id.is_empty()) {
                                                            let what = format!("{id}   {:.0} m{}", r.len, if r.paved { "" } else { t!("game.unpaved") });
                                                            ui.selectable_value(&mut self.menu.runway, Some(id.clone()), what);
                                                        }
                                                    }
                                                });
                                            });
                                        }
                                    }
                                    None => {
                                        // offer the nearest airfield.
                                        let near = db.near(lat, lon, 60_000.0).into_iter().find(|(i, _)| db.apts[*i as usize].any_paved());
                                        if let Some((i, d)) = near {
                                            let a = &db.apts[i as usize];
                                            menu::form_row(ui, &t!("game.nearest_airport_km", a.ident, d / 1000.0), "", |ui| {
                                                if menu::button(ui, t!("game.start_there")).clicked() {
                                                    airport = Some(i);
                                                }
                                            });
                                        }
                                    }
                                }
                            }
                            None => {
                                menu::hint(ui, t!("game.pick_a_place_or_click"));
                            }
                        }
                        menu::rule(ui);
                        let text = if self.menu.starting { t!("game.preparing_2") } else { t!("game.take_off") };
                        let ready = self.menu.pick.is_some() && !self.menu.starting;
                        let take_off = menu::wide_button(ui, text, if ready { Hint::of("Enter", "Menu") } else { Hint::None }, true, ready);
                        if take_off.clicked() {
                            start = true;
                        }
                        if ready {
                            self.pad_home_focus(&take_off);
                        }
                        ctx.data_mut(|d| d.insert_temp(egui::Id::unique("globe_pinned_h"), ui.cursor().top() - pin_top));
                    });
                });

                // On the right: how the flight starts, the weather, the time.
                let right_h = (screen.height() - M - 64.0 - 28.0).max(200.0);
                egui::Area::new(egui::Id::unique("menu_setup")).anchor(Align2::RIGHT_TOP, [-M, M]).show(ctx, |ui| {
                    // (an area lays out in last frame's size: let it grow as sections open)
                    ui.set_max_height(right_h);
                    menu::panel().inner_margin(16.0).show(ui, |ui| {
                        ui.set_width(320.0);
                        menu::window_title(ui, t!("game.conditions"));
                        egui::ScrollArea::vertical().max_height(right_h - 40.0).auto_shrink([false, true]).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            let ground = self.menu.airport.is_some() && self.menu.start != menu::Start::Overhead;
                            let flight = if ground {
                                (match self.menu.start { menu::Start::Runway => t!("game.on_the_runway"), menu::Start::Stand => tr_en("Parked at a stand"), _ => t!("game.final_approach") }).to_string()
                            } else {
                                format!("{:.0} ft · {:03.0}°", (self.menu.start_agl * 3.28084 / 50.0).round() * 50.0, self.heading.to_degrees().rem_euclid(360.0))
                            };
                            self.plan_section(ui);
                            menu::section(ui, "flight", t!("game.flight"), &flight, false, |ui| {
                                let kg = self.spec.fuel_kg;
                                menu::slider(ui, t!("game.fuel"), "", &mut self.menu.fuel, menu::Scale::new(0.05, 1.0).step(0.01), |v| format!("{} kg", menu::thousands(v * kg as f64)));
                                let [usual, most, _] = self.spec.payload;
                                if most > usual {
                                    let mut f = self.menu.payload.unwrap_or(usual / most);
                                    if menu::slider(ui, t!("game.payload"), "", &mut f, menu::Scale::new(0.15, 1.0).step(0.01), |v| format!("{} kg", menu::thousands(v * most as f64))).changed() {
                                        self.menu.payload = Some(f);
                                    }
                                }
                                {
                                    // Mass and balance as it will be loaded.
                                    let mut probe = Plane::spawn(self.spec, 0.0, 0.0, 1000.0, 0.0, 50.0);
                                    probe.fuel = self.spec.fuel_kg * self.menu.fuel;
                                    probe.payload = self.start_payload();
                                    let s = self.spec;
                                    let out = probe.cg_excess() != 0.0;
                                    // the take-off mass and balance as one row; the limits only once it is outside them.
                                    let cg = if out { format!("CG {:.0}% MAC  ·  {:.0} to {:.0}%", probe.cg() * 100.0, s.cg[1] * 100.0, s.cg[2] * 100.0) } else { format!("CG {:.0}% MAC", probe.cg() * 100.0) };
                                    menu::form_row(ui, t!("game.mass"), "", |ui| {
                                        ui.label(RichText::new(format!("{} kg  ·  {cg}", menu::thousands(probe.mass()))).font(menu::label()).color(if out { menu::BAD } else { menu::TEXT }));
                                    });
                                }
                                if ground {
                                    ui.add_space(4.0);
                                    menu::toggle_row(ui, t!("game.cold_start"), t!("game.engine_off_cold_start_f4"), &mut self.menu.cold);
                                } else {
                                    ui.add_space(6.0);
                                    let mut ft = self.menu.start_agl * 3.28084;
                                    if menu::slider(ui, t!("game.height"), t!("game.above_the_ground"), &mut ft, menu::Scale::new(100.0, 60000.0).log().step(50.0), |v| format!("{:.0} ft", (v / 50.0).round() * 50.0)).changed() {
                                        self.menu.start_agl = ft / 3.28084;
                                    }
                                    let mut hd = self.heading.to_degrees().rem_euclid(360.0);
                                    if menu::slider(ui, t!("game.heading"), "", &mut hd, menu::Scale::new(0.0, 359.0).step(1.0), |v| format!("{v:03.0}°")).changed() {
                                        self.heading = hd.to_radians();
                                    }
                                    ui.vertical_centered(|ui| menu::heading_compass(ui, &mut self.heading));
                                }
                            });
                            let wx = self.wx.summary();
                            menu::section(ui, "weather", t!("game.weather"), &wx, false, |ui| {
                                self.wx.start_weather(ui);
                            });
                            let when = format!("{} · {}", menu::hhmm(self.menu.hour), weather::date_label(self.doy));
                            menu::section(ui, "time", t!("game.time"), &when, false, |ui| {
                                weather::Weather::start_time(ui, &mut self.menu.hour, &mut self.doy, &mut self.wx.real_time);
                            });
                            padui::follow_focus(ui);
                        });
                    });
                });
            }
            self.credits(ctx, Credits::Label);
            padui::focus_ring(ctx, ACCENT);
            self.vr_ui_finish(ctx);
        });
        self.egui_state.handle_platform_output(&self.window, out.platform_output);
        if self.mouse_captured { self.window.set_cursor_visible(false); }
        if let Some((lat, lon, name)) = jump {
            self.menu.look_at(lat, lon, 30_000.0);
            self.menu.pick = Some((lat, lon));
            self.menu.pick_name = tr_en(name).to_string();
            self.menu.airport = None;
            self.menu.runway = None;
        }
        if let Some(i) = airport {
            self.choose_airport(i);
        }
        let want = aircraft::nth(self.menu.aircraft);
        if !std::ptr::eq(want, self.spec) {
            self.want_aircraft(want);
        }
        if let Some(i) = go.as_deref().and_then(|q| airports::Db::get().find(q)) {
            self.choose_airport(i);
            go = None;
        }
        if let Some(q) = go {
            self.menu.pick_name = t!("game.searching_for", q);
            let (tx, rx) = std::sync::mpsc::channel();
            let src = self.src.clone();
            std::thread::spawn(move || {
                let _ = tx.send(geocode(&src.fetch, &q).map(|(la, lo, name)| (la, lo, 0.0, name)));
            });
            self.goto_rx = Some(rx);
        }
        if start {
            self.begin();
        }
        let jobs = self.egui_ctx.tessellate(out.shapes, out.pixels_per_point);
        let labels = super::vr::tessellate_vr_labels(&self.egui_ctx, vr_raw_labels, out.pixels_per_point);
        ((jobs, out.textures_delta, out.pixels_per_point), labels)
    }
}
