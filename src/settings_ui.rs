//! The settings screen: one full-window page shared by the start screen and
//! the pause menu. A sidebar of sections on the left (painted icons, no
//! glyphs the bundled font might not have), the chosen section's cards on
//! the right in a column of at most `MAX_W` points.
//!
//! Entry point: [`show`] (or `Game::settings_screen`). It draws the screen
//! over everything and returns true when it is closed with its Back button;
//! Esc and the gamepad's B are handled by the caller's key handling (they
//! close it the same way). The section shown is `Game::settings_sec`.
//!
//! Every setting lives here except the ones that only make sense in flight
//! (failures, in the pause menu). The values themselves are saved where
//! they always were: settings.json (settings.rs, compared each frame by
//! `keep_settings`), graphics.json (graphics.rs), bindings (bind.rs) and the
//! Google key (gmaps.rs).
use crate::menu::{self, ACCENT, DIM, TEXT};
use crate::padui::{self, Hint};
use crate::bind::Grab;
use crate::response::{self, Curve, Measure, Response};
use crate::{bind, geo, gmaps, i18n, mp, mp_proto, padmap, t, tiles3d, Game};
use egui::{pos2, vec2, Align, Align2, Color32, Layout, Painter, Pos2, Rect, RichText, Sense, Stroke, Ui};

/// The widest the content column gets, however wide the window.
pub const MAX_W: f32 = 860.0;

/// A section of the settings screen.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Section {
    General,
    Graphics,
    Sound,
    Camera,
    Vr,
    Controls,
    Map,
    Multiplayer,
    Network,
}

impl Section {
    pub const ALL: [Section; 9] = [Section::General, Section::Graphics, Section::Sound, Section::Camera, Section::Vr, Section::Controls, Section::Map, Section::Multiplayer, Section::Network];

    /// The name the command line goes by (`--settings graphics`, `--pause-menu settings:graphics`).
    pub fn name(self) -> &'static str {
        match self {
            Section::General => "general",
            Section::Graphics => "graphics",
            Section::Sound => "sound",
            Section::Camera => "camera",
            Section::Vr => "vr",
            Section::Controls => "controls",
            Section::Map => "map",
            Section::Multiplayer => "multiplayer",
            Section::Network => "network",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Section::General => t!("settings.general"),
            Section::Graphics => t!("settings.graphics"),
            Section::Sound => t!("settings.sound"),
            Section::Camera => t!("settings.camera_and_view"),
            Section::Vr => t!("settings.vr"),
            Section::Controls => t!("settings.controls"),
            Section::Map => t!("settings.map_and_data"),
            Section::Multiplayer => t!("settings.multiplayer"),
            Section::Network => t!("settings.network"),
        }
    }

    pub fn parse(s: &str) -> Option<Section> {
        Some(match s.trim().to_lowercase().as_str() {
            "general" | "game" | "hud" | "language" => Section::General,
            "graphics" | "gfx" | "video" => Section::Graphics,
            "sound" | "audio" => Section::Sound,
            "camera" | "view" | "cam" => Section::Camera,
            "vr" | "xr" | "headset" | "openxr" => Section::Vr,
            "controls" | "bindings" | "input" | "keys" => Section::Controls,
            "map" | "data" | "imagery" | "google" => Section::Map,
            "multiplayer" | "mp" | "online" => Section::Multiplayer,
            "network" | "net" | "udp" => Section::Network,
            _ => return None,
        })
    }

    /// The section before or after this one, round and round.
    pub fn cycle(self, next: bool) -> Section {
        let n = Section::ALL.len();
        let i = Section::ALL.iter().position(|s| *s == self).unwrap_or(0);
        Section::ALL[(i + if next { 1 } else { n - 1 }) % n]
    }

    /// A small line icon for the sidebar, `s` points across, centred on `c`.
    pub(crate) fn icon(self, p: &Painter, c: Pos2, s: f32, col: Color32) {
        let st = Stroke::new(1.6, col);
        let u = s / 2.0;
        match self {
            // three sliders
            Section::General => {
                for (i, k) in [(-1.0, 0.3), (0.0, -0.4), (1.0, 0.15)] {
                    let y = c.y + i * u * 0.65;
                    p.line_segment([pos2(c.x - u, y), pos2(c.x + u, y)], st);
                    p.circle_filled(pos2(c.x + k * u, y), u * 0.22, col);
                }
            }
            // a monitor on its stand
            Section::Graphics => {
                let r = Rect::from_center_size(c - vec2(0.0, u * 0.15), vec2(s, s * 0.66));
                p.rect_stroke(r, 1.5, st, egui::StrokeKind::Middle);
                p.line_segment([pos2(c.x, r.bottom()), pos2(c.x, r.bottom() + u * 0.3)], st);
                p.line_segment([pos2(c.x - u * 0.45, r.bottom() + u * 0.32), pos2(c.x + u * 0.45, r.bottom() + u * 0.32)], st);
            }
            // a speaker and two waves
            Section::Sound => {
                let x0 = c.x - u;
                let body = vec![pos2(x0, c.y - u * 0.3), pos2(x0 + u * 0.4, c.y - u * 0.3), pos2(x0 + u * 0.95, c.y - u * 0.8), pos2(x0 + u * 0.95, c.y + u * 0.8), pos2(x0 + u * 0.4, c.y + u * 0.3), pos2(x0, c.y + u * 0.3)];
                p.add(egui::Shape::closed_line(body, st));
                for r in [0.45, 0.85] {
                    let pts: Vec<Pos2> = (0..=8).map(|i| {
                        let a = (i as f32 / 8.0 - 0.5) * 1.6;
                        pos2(c.x + u * 0.05 + a.cos() * r * u, c.y + a.sin() * r * u)
                    }).collect();
                    p.line(pts, st);
                }
            }
            // one computer joined to two others
            Section::Network => {
                let (top, l, r) = (c - vec2(0.0, u * 0.62), c + vec2(-u * 0.68, u * 0.62), c + vec2(u * 0.68, u * 0.62));
                for b in [l, r] {
                    p.line_segment([pos2(b.x, c.y), pos2(b.x, b.y - u * 0.3)], st);
                }
                p.line_segment([pos2(c.x, top.y + u * 0.3), c], st);
                p.line_segment([pos2(l.x, c.y), pos2(r.x, c.y)], st);
                for b in [top, l, r] {
                    p.rect_stroke(Rect::from_center_size(b, vec2(u * 0.6, u * 0.6)), 1.0, st, egui::StrokeKind::Middle);
                }
            }
            // a camera body and its lens
            Section::Camera => {
                let r = Rect::from_center_size(c + vec2(0.0, u * 0.1), vec2(s, s * 0.68));
                p.rect_stroke(r, 2.0, st, egui::StrokeKind::Middle);
                p.line_segment([pos2(c.x - u * 0.35, r.top() - u * 0.2), pos2(c.x + u * 0.35, r.top() - u * 0.2)], st);
                p.circle_stroke(r.center(), u * 0.38, st);
            }
            // a headset: the visor, its two lenses and the strap
            Section::Vr => {
                let r = Rect::from_center_size(c, vec2(s * 1.05, s * 0.58));
                p.rect_stroke(r, u * 0.28, st, egui::StrokeKind::Middle);
                for dx in [-0.42, 0.42] {
                    p.circle_stroke(c + vec2(dx * u, u * 0.02), u * 0.24, st);
                }
                p.line_segment([pos2(r.left(), c.y - u * 0.05), pos2(r.left() - u * 0.22, c.y - u * 0.05)], st);
                p.line_segment([pos2(r.right(), c.y - u * 0.05), pos2(r.right() + u * 0.22, c.y - u * 0.05)], st);
            }
            // a gamepad: its outline, a cross and two buttons
            Section::Controls => {
                let r = Rect::from_center_size(c, vec2(s * 1.05, s * 0.62));
                p.rect_stroke(r, u * 0.3, st, egui::StrokeKind::Middle);
                let d = c - vec2(u * 0.48, 0.0);
                p.line_segment([d - vec2(u * 0.22, 0.0), d + vec2(u * 0.22, 0.0)], st);
                p.line_segment([d - vec2(0.0, u * 0.22), d + vec2(0.0, u * 0.22)], st);
                p.circle_filled(c + vec2(u * 0.38, u * 0.1), u * 0.11, col);
                p.circle_filled(c + vec2(u * 0.6, -u * 0.12), u * 0.11, col);
            }
            // a globe: its rim, a meridian and the equator
            Section::Map => {
                p.circle_stroke(c, u * 0.95, st);
                p.line_segment([c - vec2(u * 0.95, 0.0), c + vec2(u * 0.95, 0.0)], st);
                let pts: Vec<Pos2> = (0..=16).map(|i| {
                    let a = (i as f32 / 16.0) * std::f32::consts::TAU;
                    c + vec2(a.cos() * u * 0.4, a.sin() * u * 0.95)
                }).collect();
                p.line(pts, st);
            }
            // two people, one a step behind the other
            Section::Multiplayer => {
                for (dx, k) in [(u * 0.42, 0.82), (-u * 0.22, 1.0)] {
                    let h = c + vec2(dx, -u * 0.38 * k);
                    p.circle_stroke(h, u * 0.3 * k, st);
                    let pts: Vec<Pos2> = (0..=10).map(|i| {
                        let a = std::f32::consts::PI * (1.0 + i as f32 / 10.0);
                        pos2(c.x + dx + a.cos() * u * 0.62 * k, c.y + u * 0.88 + a.sin() * u * 0.7 * k)
                    }).collect();
                    p.line(pts, st);
                }
            }
        }
    }
}

// ---- building blocks for the sections (graphics.rs uses them too)

thread_local! {
    /// the search, lowercased (empty: no search).
    static FIND: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
    /// rows that matched in the card being drawn.
    static HITS: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    /// the card's own title matched: all of it shows.
    static WHOLE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// rows drawn so far in the card, for the lines between them.
    static ROWS: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    /// cards shown in the section being drawn.
    static CARDS: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// the search being shown, lowercased.
fn find() -> String {
    FIND.with(|f| f.borrow().clone())
}

fn hit(s: &str, q: &str) -> bool {
    !q.is_empty() && s.to_lowercase().contains(q)
}

/// whether `body` would show anything under the search: drawn unseen and counted.
fn any_hits(ui: &mut Ui, salt: &str, body: &mut dyn FnMut(&mut Ui)) -> bool {
    HITS.with(|h| h.set(0));
    let mut probe = ui.new_child(egui::UiBuilder::new().id_salt(("probe", salt)).invisible());
    body(&mut probe);
    HITS.with(|h| h.get()) > 0
}

/// A titled group of settings: a faint card with a small accent title. under a
/// search only the rows that match show, and the card not at all without one.
pub fn card(ui: &mut Ui, title: &str, mut body: impl FnMut(&mut Ui)) {
    let q = find();
    let whole = q.is_empty() || hit(title, &q);
    if !whole && !any_hits(ui, title, &mut body) {
        return;
    }
    CARDS.with(|c| c.set(c.get() + 1));
    if !ui.is_visible() {
        return;
    }
    WHOLE.with(|w| w.set(whole));
    ROWS.with(|r| r.set(0));
    // a section of the page under a hairline, as the other menus: no box of its own.
    let top = ui.cursor().top();
    ui.painter().hline(ui.available_rect_before_wrap().x_range(), top, Stroke::new(1.0, Color32::from_white_alpha(26)));
    egui::Frame::new()
        .inner_margin(egui::Margin { left: 0, right: 0, top: 16, bottom: 12 })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(menu::section_text(title).color(DIM));
            ui.add_space(8.0);
            ui.spacing_mut().item_spacing.y = 6.0;
            body(ui);
        });
    // outside a card only what matches shows.
    WHOLE.with(|w| w.set(q.is_empty()));
    ui.add_space(14.0);
}

/// one `label | control` row: the label on the left, the control against the
/// right edge, a faint line between rows. the hint is only searched, not shown.
pub fn row(ui: &mut Ui, label: &str, hint: &str, add: impl FnOnce(&mut Ui)) {
    row_in(ui, label, hint, false, add);
}

/// a `row` whose label has a "?" with the hint on hover, for a setting that needs explaining.
pub fn row_help(ui: &mut Ui, label: &str, hint: &str, add: impl FnOnce(&mut Ui)) {
    row_in(ui, label, hint, true, add);
}

fn row_in(ui: &mut Ui, label: &str, hint: &str, show_help: bool, add: impl FnOnce(&mut Ui)) {
    let q = find();
    if !q.is_empty() && !WHOLE.with(|w| w.get()) && !hit(label, &q) && !hit(hint, &q) {
        return;
    }
    HITS.with(|h| h.set(h.get() + 1));
    if !ui.is_visible() {
        return;
    }
    let w = ui.available_width();
    if ROWS.with(|r| { let n = r.get(); r.set(n + 1); n }) > 0 {
        let y = ui.cursor().top() - 2.0;
        ui.painter().hline(ui.cursor().left()..=ui.cursor().left() + w, y, Stroke::new(1.0, Color32::from_white_alpha(10)));
        ui.add_space(6.0);
    }
    let lw = (w * 0.42).clamp(170.0, 320.0);
    // the control's size last frame: its width pushes it right, its height centres the label on its first line.
    let id = egui::Id::unique(("settings row size", label));
    let last = ui.ctx().data(|d| d.get_temp::<egui::Vec2>(id)).unwrap_or(vec2(f32::INFINITY, 32.0));
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(vec2(lw, 0.0), Layout::top_down(Align::Min), |ui| {
            ui.set_width(lw - 16.0);
            let lh = ui.painter().layout_no_wrap("Ag".into(), menu::label(), TEXT).size().y.max(if show_help { 18.0 } else { 0.0 });
            // (a row is as tall as the interact height, which would push the name down)
            ui.spacing_mut().interact_size.y = lh;
            ui.add_space(((last.y.min(32.0) - lh) * 0.5).max(0.0));
            menu::field_name(ui, label, if show_help { hint } else { "" });
        });
        let cw = (ui.available_width()).max(100.0);
        ui.allocate_ui_with_layout(vec2(cw, 0.0), Layout::top_down(Align::Min), |ui| {
            ui.set_width(cw);
            // laid out left to right so it reads in order.
            let right = ui.max_rect().right();
            let at = Rect::from_min_size(pos2(right - last.x.min(cw), ui.cursor().top()), vec2(cw, f32::INFINITY));
            let size = ui.scope_builder(egui::UiBuilder::new().max_rect(at).layout(Layout::top_down(Align::Min)), |ui| add(ui)).response.rect.size();
            if (size - last).abs().max_elem() > 0.5 {
                ui.ctx().data_mut(|d| d.insert_temp(id, size));
                ui.ctx().request_discard("settings row size");
            }
        });
    });
    ui.add_space(6.0);
}

/// The first cell of a grid row, as wide as a `row`'s label column so
/// grids line up with the rows around them.
fn grid_label(ui: &mut Ui, text: &str, card_w: f32) {
    let lw = (card_w * 0.34).clamp(150.0, 250.0) - 16.0;
    ui.horizontal(|ui| {
        ui.set_min_width(lw);
        ui.label(RichText::new(text).font(menu::label()).color(TEXT));
    });
}

/// A dim explanatory line across the card (left out of a search unless it matches).
pub fn note(ui: &mut Ui, text: &str) {
    let q = find();
    if !q.is_empty() && !WHOLE.with(|w| w.get()) && !hit(text, &q) {
        return;
    }
    if !ui.is_visible() {
        return;
    }
    ui.add(egui::Label::new(RichText::new(text).font(menu::caption()).color(DIM)).wrap());
}

/// Draws the settings screen for `game` (see the module docs); true when
/// its Back button was pressed. `in_flight`: over the paused game (dimmed)
/// rather than the start screen.
pub fn show(ctx: &egui::Context, game: &mut Game, in_flight: bool) -> bool {
    game.settings_screen(ctx, in_flight)
}

impl Game {
    pub(crate) fn settings_screen(&mut self, ctx: &egui::Context, in_flight: bool) -> bool {
        let screen = ctx.content_rect();
        if !in_flight && !self.binds.waiting() {
            match menu::page_turn(ctx) {
                0 => {}
                d => self.settings_sec = self.settings_sec.cycle(d > 0),
            }
        }
        let mut closed = false;
        egui::Area::new(egui::Id::unique("settings_screen")).order(egui::Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
            // The backdrop takes every click; the game (or globe) behind is all but hidden.
            ui.interact(screen, ui.scope_id().with("backdrop"), Sense::click());
            let p = ui.painter().clone();
            p.rect_filled(screen, 0.0, if in_flight { Color32::from_rgba_premultiplied(4, 6, 9, 226) } else { menu::BG });
            let side_w = if screen.width() < 1000.0 { 220.0 } else { 264.0 };
            let side = Rect::from_min_size(screen.min, vec2(side_w, screen.height()));
            p.rect_filled(side, 0.0, Color32::from_black_alpha(110));
            p.vline(side.right(), side.y_range(), Stroke::new(1.0, menu::LINE_HI));

            // The sidebar: title, the sections, Back at the foot.
            let mut s = ui.new_child(egui::UiBuilder::new().max_rect(side.shrink2(vec2(16.0, 28.0))).layout(Layout::top_down(Align::Min)));
            s.add_space(10.0);
            menu::screen_heading(&mut s, t!("settings.settings"));
            s.add_space(18.0);
            // one box that searches every section.
            egui::Frame::new().fill(menu::SURFACE).stroke(Stroke::new(1.0, menu::LINE_HI)).corner_radius(menu::R_WIDGET).inner_margin(egui::Margin { left: 17, right: 12, top: 12, bottom: 12 }).show(&mut s, |ui| {
                ui.add(egui::TextEdit::singleline(&mut self.settings_find).hint_text(t!("settings.search")).frame(egui::Frame::NONE).desired_width(f32::INFINITY).font(menu::label()));
            });
            s.add_space(14.0);
            s.spacing_mut().item_spacing.y = 2.0;
            // the chosen tab's marker slides to it.
            let marker = s.painter().add(egui::Shape::Noop);
            let mut on_rect = None;
            for sec in Section::ALL {
                let r = self.settings_tab(&mut s, sec);
                if self.settings_sec == sec {
                    on_rect = Some(r.rect);
                }
                if r.clicked() {
                    self.settings_sec = sec;
                    self.settings_find.clear();
                }
            }
            let searching = !self.settings_find.trim().is_empty();
            if let (Some(r), false) = (on_rect, searching) {
                let y = ctx.animate_value_with_time(s.scope_id().with("tab_marker"), r.top(), 0.2);
                let m = Rect::from_min_size(pos2(r.left(), y), r.size());
                s.painter().set(marker, egui::Shape::rect_filled(m, menu::R_WIDGET, Color32::from_white_alpha(14)));
                s.painter().add(egui::Shape::rect_stroke(m, menu::R_WIDGET, egui::Stroke::new(1.0, ACCENT.gamma_multiply(0.7)), egui::StrokeKind::Inside));
            }
            let foot = Rect::from_min_max(pos2(side.left() + 16.0, side.bottom() - 100.0), pos2(side.right() - 16.0, side.bottom() - 24.0));
            let mut f = ui.new_child(egui::UiBuilder::new().max_rect(foot).layout(Layout::bottom_up(Align::Min)));
            if padui::active() {
                padui::prompts(&mut f, &[("LB / RB", crate::tr_en("section")), ("B", crate::tr_en("back"))], 18.0, 12.0, DIM);
            }
            f.add_space(6.0);
            let back = if in_flight { t!("settings.back_to_the_pause_menu") } else { t!("settings.back") };
            if menu::wide_button(&mut f, back, Hint::of("Esc", "B"), false, true).clicked() {
                closed = true;
            }

            // The content: the section's title and its cards, in a centred column.
            let area = Rect::from_min_max(pos2(side.right() + 1.0, screen.top()), screen.max);
            let mut c = ui.new_child(egui::UiBuilder::new().max_rect(area).layout(Layout::top_down(Align::Min)));
            let col_w = (area.width() - 96.0).clamp(320.0, MAX_W);
            // beside the sidebar, not adrift in the middle of a wide window.
            let left = 48.0f32.min(((area.width() - col_w) * 0.5).max(24.0));
            let q = self.settings_find.trim().to_lowercase();
            FIND.with(|f| *f.borrow_mut() = q.clone());
            WHOLE.with(|w| w.set(q.is_empty()));
            egui::ScrollArea::vertical().id_salt(("settings_scroll", self.settings_sec.name())).auto_shrink([false, false]).show(&mut c, |ui| {
                ui.horizontal_top(|ui| {
                    ui.add_space(left);
                    ui.vertical(|ui| {
                        ui.set_width(col_w);
                        ui.add_space(44.0);
                        ui.spacing_mut().slider_width = (col_w * 0.32).clamp(160.0, 280.0);
                        if q.is_empty() {
                            let sec = self.settings_sec;
                            menu::page_heading(ui, sec.label(), "");
                            ui.add_space(24.0);
                            self.settings_section(ui, sec, in_flight);
                        } else {
                            menu::page_heading(ui, t!("settings.search_results"), "");
                            ui.add_space(20.0);
                            let mut any = false;
                            for sec in Section::ALL {
                                // drawn unseen first: a section with nothing that matches is left out.
                                CARDS.with(|c| c.set(0));
                                let mut probe = ui.new_child(egui::UiBuilder::new().id_salt(("section_probe", sec.name())).invisible());
                                self.settings_section(&mut probe, sec, in_flight);
                                if CARDS.with(|c| c.get()) == 0 {
                                    continue;
                                }
                                any = true;
                                let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
                                sec.icon(ui.painter(), pos2(r.left() + 10.0, r.center().y), 16.0, ACCENT);
                                ui.painter().text(pos2(r.left() + 30.0, r.center().y), Align2::LEFT_CENTER, sec.label(), menu::label(), Color32::WHITE);
                                ui.add_space(6.0);
                                self.settings_section(ui, sec, in_flight);
                            }
                            if !any {
                                ui.label(RichText::new(t!("settings.search_none")).font(menu::body()).color(DIM));
                            }
                        }
                        ui.add_space(40.0);
                    });
                });
                padui::follow_focus(ui);
                menu::page_keys(ui);
            });
            ui.expand_to_include_rect(screen);
        });
        FIND.with(|f| f.borrow_mut().clear());
        self.binds_window(ctx);
        closed
    }

    /// one section's cards.
    fn settings_section(&mut self, ui: &mut Ui, sec: Section, in_flight: bool) {
        match sec {
            Section::General => self.set_general(ui),
            Section::Graphics => self.set_graphics(ui),
            Section::Sound => self.set_sound(ui),
            Section::Camera => self.set_camera(ui, in_flight),
            Section::Vr => self.set_vr(ui),
            Section::Controls => self.set_controls(ui),
            Section::Map => self.set_map(ui),
            Section::Multiplayer => self.set_multiplayer(ui, in_flight),
            Section::Network => card(ui, t!("settings.udp"), |ui| self.set_udp(ui)),
        }
    }

    /// One sidebar tab: its icon and name, the chosen one marked in the accent colour.
    fn settings_tab(&mut self, ui: &mut Ui, sec: Section) -> egui::Response {
        let on = self.settings_sec == sec;
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 44.0), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, sec.label()));
        if on {
            self.pad_home_focus(&resp);
        }
        let lit = menu::ease(ui.ctx(), resp.id, (resp.hovered() || resp.has_focus()) && !on);
        let pick = ui.ctx().animate_bool_with_time(resp.id.with("on"), on, 0.2);
        let p = ui.painter();
        if lit > 0.0 {
            p.rect_filled(rect, menu::R_WIDGET, Color32::from_white_alpha((7.0 * lit) as u8));
        }
        let col = menu::mix(menu::mix(DIM, TEXT, lit), Color32::WHITE, pick);
        sec.icon(p, pos2(rect.left() + 26.0, rect.center().y), 18.0, menu::mix(col, ACCENT, pick));
        p.text(pos2(rect.left() + 50.0, rect.center().y), Align2::LEFT_CENTER, sec.label(), menu::label(), col);
        resp
    }

    fn set_general(&mut self, ui: &mut Ui) {
        card(ui, t!("settings.language"), |ui| {
            row(ui, t!("settings.interface_language"), "", |ui| self.language_picker(ui));
        });
        card(ui, t!("settings.display"), |ui| {
            row(ui, t!("settings.full_screen"), t!("settings.f11_or_alt_enter_switches_at"), |ui| {
                let mut on = self.window.fullscreen().is_some();
                if menu::switch(ui, &mut on).changed() {
                    self.set_fullscreen(on);
                }
            });
        });
        card(ui, t!("settings.hud_and_minimap"), |ui| {
            row(ui, "HUD", t!("settings.key_h_in_flight"), |ui| {
                menu::switch(ui, &mut self.show_hud);
            });
            row(ui, t!("settings.hud_in_the_cockpit"), t!("settings.off_the_cockpits_own_instruments"), |ui| {
                ui.add_enabled_ui(self.show_hud, |ui| menu::switch(ui, &mut self.hud_cockpit));
            });
            row_help(ui, t!("settings.flight_path_marker"), t!("settings.a_ring_on_the_hud"), |ui| {
                ui.add_enabled_ui(self.show_hud, |ui| menu::switch(ui, &mut self.path_marker));
            });
            row(ui, t!("settings.show_cockpit_controls"), t!("settings.show_cockpit_controls_hint"), |ui| {
                menu::switch(ui, &mut self.show_controls);
            });
            row(ui, t!("settings.minimap"), t!("settings.key_left_of_1_in"), |ui| {
                menu::switch(ui, &mut self.minimap.visible);
            });
            row(ui, t!("settings.minimap_size"), t!("settings.it_fits_the_window_and"), |ui| {
                if ui.add(egui::Slider::new(&mut self.minimap.size.x, 240.0..=640.0).step_by(10.0).custom_formatter(|v, _| format!("{v:.0} px"))).changed() {
                    self.minimap.size.y = self.minimap.size.x;
                }
            });
            row(ui, t!("settings.minimap_style"), "", |ui| {
                menu::segments(ui, |ui| {
                    menu::seg(ui, &mut self.minimap.plan, false, t!("settings.satellite"));
                    menu::seg(ui, &mut self.minimap.plan, true, t!("settings.plan"));
                });
            });
            row(ui, t!("settings.minimap_orientation"), "", |ui| {
                menu::segments(ui, |ui| {
                    menu::seg(ui, &mut self.minimap.heading_up, false, t!("settings.north_up"));
                    menu::seg(ui, &mut self.minimap.heading_up, true, t!("settings.heading_up"));
                });
            });
            row_help(ui, t!("settings.landing_guidance"), t!("settings.approach_arrows_and_tunnel"), |ui| {
                menu::switch(ui, &mut self.minimap.landing_guidance);
            });
        });
        card(ui, t!("settings.mode"), |ui| {
            row_help(ui, t!("settings.arcade_mode"), t!("settings.missiles_boost_on_any_aircraft"), |ui| {
                menu::switch(ui, &mut self.arcade);
            });
            row(ui, t!("settings.topple_buildings"), t!("settings.a_building_you_crash_into"), |ui| {
                menu::switch(ui, &mut self.topple_buildings);
            });
            row(ui, t!("settings.auto_trim"), t!("settings.winds_the_trim_for_you"), |ui| {
                menu::switch(ui, &mut self.auto_trim);
            });
        });
        card(ui, t!("settings.air_traffic"), |ui| {
            row(ui, t!("settings.live_air_traffic"), t!("settings.real_aircraft_around_you_from"), |ui| {
                let mut on = self.live.enabled();
                if menu::switch(ui, &mut on).changed() {
                    self.live.set_enabled(on);
                }
            });
        });
    }

    fn set_graphics(&mut self, ui: &mut Ui) {
        let before = self.gfx;
        let size = self.window.inner_size();
        card(ui, t!("settings.preset"), |ui| self.gfx.preset_ui(ui));
        let fg_note = match (&self.r.fg, &self.r.fg_err) {
            (Some(fg), _) => Some(format!("AMD {}", fg.provider)),
            (None, Some(e)) => Some(e.clone()),
            _ => None,
        };
        let fps = self.fps;
        card(ui, t!("settings.display"), |ui| self.gfx.display_ui(ui, (size.width, size.height), fps, fg_note.clone()));
        let cx = crate::graphics::UpscaleCx { gpu: &self.r.gpu, window: (size.width, size.height), active: self.r.up.active(), fsr4_blocked: crate::fsr4::blocked(&self.r.gpu, self.r.up.fsr4_error()), fsr4_provider: self.r.up.fsr4_provider().map(str::to_owned) };
        card(ui, t!("settings.upscaling"), |ui| self.gfx.upscaler_ui(ui, &cx));
        card(ui, t!("settings.quality"), |ui| self.gfx.quality_ui(ui));
        card(ui, t!("settings.scenery"), |ui| {
            use crate::snow::Mode;
            row(ui, t!("settings.snow_on_the_ground"), t!("settings.automatic_from_the_date_the"), |ui| {
                menu::segments(ui, |ui| {
                    menu::seg(ui, &mut self.snow, Mode::Auto, t!("settings.automatic"));
                    menu::seg(ui, &mut self.snow, Mode::Off, t!("settings.off"));
                    menu::seg(ui, &mut self.snow, Mode::Always, t!("settings.always"));
                });
            });
        });
        if self.gfx != before {
            self.gfx.save();
        }
    }

    fn set_sound(&mut self, ui: &mut Ui) {
        card(ui, t!("settings.sound"), |ui| {
            row(ui, t!("settings.sound"), t!("settings.key_u_in_flight"), |ui| {
                menu::switch(ui, &mut self.sound_on);
            });
            row(ui, t!("settings.volume"), "", |ui| {
                ui.add_enabled(self.sound_on, egui::Slider::new(&mut self.volume, 0.0..=1.0).custom_formatter(|v, _| format!("{:.0}%", v * 100.0)));
            });
            row(ui, t!("settings.effects_volume"), t!("settings.effects_volume_hint"), |ui| {
                ui.add_enabled(self.sound_on, egui::Slider::new(&mut self.effects_volume, 0.0..=1.0).custom_formatter(|v, _| format!("{:.0}%", v * 100.0)));
            });
            row(ui, t!("settings.music_volume"), t!("settings.music_volume_hint"), |ui| {
                ui.add_enabled(self.sound_on, egui::Slider::new(&mut self.music_volume, 0.0..=1.0).custom_formatter(|v, _| format!("{:.0}%", v * 100.0)));
            });
        });
        // the controllers heard on the radio, with the voice pack downloaded on request (atc/install.rs).
        card(ui, t!("settings.atc"), |ui| {
            row(ui, t!("settings.atc_voices"), t!("settings.atc_voices_hint"), |ui| {
                menu::switch(ui, &mut self.atc_voices);
            });
            // the controllers call the flight through on their own (atc/controller.rs).
            row(ui, t!("settings.atc_auto"), t!("settings.atc_auto_hint"), |ui| {
                menu::switch(ui, &mut self.atc.auto);
            });
            // a bluetooth headset drops to call quality while its own mic is open: another mic keeps it in music mode.
            row_help(ui, t!("settings.atc_microphone"), t!("settings.atc_microphone_hint"), |ui| {
                let mics = crate::atc::listen::microphones();
                let default = t!("settings.atc_microphone_default").to_string();
                let shown = if self.atc_mic.is_empty() { default.clone() } else { self.atc_mic.clone() };
                let before = self.atc_mic.clone();
                egui::ComboBox::from_id_salt("atc_mic").width(260.0).selected_text(egui::RichText::new(shown).font(menu::label())).show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.atc_mic, String::new(), default);
                    for m in &mics {
                        ui.selectable_value(&mut self.atc_mic, m.clone(), m);
                    }
                });
                if self.atc_mic != before {
                    crate::atc::listen::set_microphone(&self.atc_mic);
                }
            });
            row_help(ui, t!("settings.atc_voice_pack"), t!("settings.atc_voices_about"), |ui| {
                use crate::atc::install::{self, State};
                let caption = |ui: &mut Ui, s: &str| {
                    ui.label(RichText::new(s).font(menu::caption()).color(DIM));
                };
                match install::state() {
                    State::Unsupported => caption(ui, t!("settings.atc_voices_unsupported")),
                    State::NotInstalled | State::Failed(_) => {
                        if menu::button(ui, &t!("settings.atc_voices_download", crate::bytes(install::download_size()))).clicked() {
                            install::install();
                        }
                        if let State::Failed(e) = install::state() {
                            caption(ui, &t!("settings.atc_voices_failed", e));
                        }
                    }
                    State::Downloading(a, b) => {
                        ui.add(egui::ProgressBar::new(a as f32 / b.max(1) as f32).desired_width(200.0).text(format!("{} / {}", crate::bytes(a), crate::bytes(b))));
                    }
                    State::Installed => {
                        if menu::button(ui, t!("settings.atc_voices_remove")).clicked() {
                            install::remove();
                        }
                    }
                }
            });
        });
    }

    fn set_camera(&mut self, ui: &mut Ui, in_flight: bool) {
        card(ui, t!("settings.camera"), |ui| {
            let hint = if in_flight { t!("settings.c_switches_it_in_flight") } else { t!("settings.the_view_you_start_in") };
            row(ui, t!("settings.camera"), hint, |ui| {
                let previous = self.cam_mode;
                menu::segments(ui, |ui| {
                    menu::seg(ui, &mut self.cam_mode, 0, t!("settings.chase"));
                    menu::seg(ui, &mut self.cam_mode, crate::settings::TAIL_VIEW, t!("settings.fixed_rear"));
                    menu::seg(ui, &mut self.cam_mode, 1, "Cockpit");
                });
                if self.cam_mode == crate::settings::TAIL_VIEW && previous != self.cam_mode {
                    self.view_before_tail = previous;
                    self.cancel_cockpit_input();
                }
            });
            row(ui, t!("settings.cockpit_field_of_view"), t!("settings.the_mouse_wheel_zooms_for"), |ui| {
                ui.add(egui::Slider::new(&mut self.cockpit_fov, 35.0..=85.0).custom_formatter(|v, _| format!("{v:.0}° vertical")));
            });
            row(ui, t!("settings.invert_cockpit_view"), t!("settings.invert_view_hint"), |ui| {
                menu::switch(ui, &mut self.invert_look_cockpit);
            });
            row(ui, t!("settings.invert_outside_horizontal"), t!("settings.invert_view_hint"), |ui| {
                menu::switch(ui, &mut self.invert_look_outside_x);
            });
            row(ui, t!("settings.invert_outside_vertical"), t!("settings.invert_view_hint"), |ui| {
                menu::switch(ui, &mut self.invert_look_outside_y);
            });
            // a webcam (or trackir, or a phone) through opentrack: what it says is live.
            let port = crate::headtrack::port();
            row_help(ui, t!("settings.head_tracking"), &t!("settings.head_tracking_how", port), |ui| {
                let on = crate::headtrack::pose().is_some();
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    let (dot, text) = if on { (menu::OK, t!("settings.head_tracking_on").to_string()) } else { (menu::DIM, t!("settings.head_tracking_waiting", port).to_string()) };
                    let (r, _) = ui.allocate_exact_size(vec2(8.0, 8.0), egui::Sense::hover());
                    ui.painter().circle_filled(r.center(), 3.5, dot);
                    ui.label(egui::RichText::new(text).font(menu::label()).color(if on { egui::Color32::WHITE } else { menu::DIM }));
                    if menu::button(ui, t!("settings.get_opentrack")).clicked() {
                        ui.ctx().open_url(egui::OpenUrl::new_tab("https://github.com/opentrack/opentrack/releases"));
                    }
                });
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(500));
            });
        });
    }

    /// Settings › VR: the headset, the hands, comfort and how the image reaches the headset.
    fn set_vr(&mut self, ui: &mut Ui) {
        use crate::vr::HandStyle;
        let live = self.r.xr_active();
        card(ui, t!("settings.vr_headset"), |ui| {
            row(ui, t!("settings.vr_mode"), t!("settings.vr_mode_hint"), |ui| {
                if menu::switch(ui, &mut self.vr.enabled).changed() && self.vr.enabled {
                    self.cam_mode = 1;
                }
            });
            if self.vr.enabled || self.r.vr_status().is_some() {
                let status = self.r.vr_status().unwrap_or_else(|| {
                    if self.vr.runtime_detected {
                        t!("settings.vr_restart_detected", self.vr.runtime_name).to_string()
                    } else {
                        t!("settings.vr_restart").to_string()
                    }
                });
                row(ui, t!("settings.vr_status"), &status, |ui| {
                    ui.horizontal(|ui| {
                        if live && menu::button(ui, t!("settings.vr_recenter")).clicked() {
                            self.r.recenter_vr();
                        }
                        if self.vr.seat_offset != glam::Vec3::ZERO && menu::button(ui, t!("settings.vr_reset_seat")).clicked() {
                            self.reset_vr_seat();
                        }
                    });
                });
                let cm = |v: f32, plus: &str, minus: &str| {
                    let n = v.round() as i32;
                    if n > 0 { format!("+{n} cm {plus}") } else if n < 0 { format!("{} cm {minus}", -n) } else { "0 cm".into() }
                };
                let mut fwd_cm = -self.vr.seat_offset.z * 100.0;
                row(ui, t!("settings.vr_seat_fore_aft"), t!("settings.vr_seat_fore_aft_hint"), |ui| {
                    if ui.add(egui::Slider::new(&mut fwd_cm, -35.0..=35.0).step_by(1.0).custom_formatter(|v, _| cm(v as f32, t!("settings.vr_fwd"), t!("settings.vr_back")))).changed() {
                        self.vr.seat_offset.z = -fwd_cm / 100.0;
                        self.vr.seat_offset = crate::vr::clamp_seat_offset(self.vr.seat_offset);
                    }
                });
                let mut up_cm = self.vr.seat_offset.y * 100.0;
                row(ui, t!("settings.vr_seat_height"), t!("settings.vr_seat_height_hint"), |ui| {
                    if ui.add(egui::Slider::new(&mut up_cm, -25.0..=25.0).step_by(1.0).custom_formatter(|v, _| cm(v as f32, t!("settings.vr_up"), t!("settings.vr_down")))).changed() {
                        self.vr.seat_offset.y = up_cm / 100.0;
                        self.vr.seat_offset = crate::vr::clamp_seat_offset(self.vr.seat_offset);
                    }
                });
                let mut right_cm = self.vr.seat_offset.x * 100.0;
                row(ui, t!("settings.vr_seat_side"), t!("settings.vr_seat_side_hint"), |ui| {
                    if ui.add(egui::Slider::new(&mut right_cm, -25.0..=25.0).step_by(1.0).custom_formatter(|v, _| cm(v as f32, t!("settings.vr_right"), t!("settings.vr_left")))).changed() {
                        self.vr.seat_offset.x = right_cm / 100.0;
                        self.vr.seat_offset = crate::vr::clamp_seat_offset(self.vr.seat_offset);
                    }
                });
            }
            // the rates the headset offers, once a session is running and the runtime can change them
            let rates = self.r.xr_refresh_rates();
            row_help(ui, t!("settings.vr_refresh"), t!("settings.vr_refresh_hint"), |ui| {
                if rates.is_empty() {
                    ui.label(RichText::new(if live { t!("settings.vr_refresh_runtime") } else { t!("settings.vr_refresh_later") }).font(menu::caption()).color(DIM));
                    return;
                }
                let mut hz = crate::vr::nearest_rate(&rates, self.vr.prefs.refresh_hz).filter(|_| self.vr.prefs.refresh_hz > 0.0).unwrap_or(0.0);
                menu::segments(ui, |ui| {
                    menu::seg(ui, &mut hz, 0.0, t!("settings.vr_auto"));
                    for r in &rates {
                        menu::seg(ui, &mut hz, *r, &format!("{r:.0} Hz"));
                    }
                });
                self.vr.prefs.refresh_hz = hz;
            });
        });
        card(ui, t!("settings.vr_hands"), |ui| {
            row(ui, t!("settings.vr_hand_orbs"), t!("settings.vr_hand_orbs_hint"), |ui| {
                let mut on = self.vr.prefs.hands == HandStyle::Orbs;
                if menu::switch(ui, &mut on).changed() {
                    self.vr.prefs.hands = if on { HandStyle::Orbs } else { HandStyle::Hidden };
                }
            });
            row_help(ui, t!("settings.vr_grab"), t!("settings.vr_grab_hint"), |ui| {
                menu::switch(ui, &mut self.vr.prefs.grab_flight_controls);
            });
            row(ui, t!("settings.vr_show_yoke"), t!("settings.vr_show_yoke_hint"), |ui| {
                menu::switch(ui, &mut self.vr.prefs.show_yoke);
            });
            row(ui, t!("settings.vr_haptics"), t!("settings.vr_haptics_hint"), |ui| {
                ui.add(egui::Slider::new(&mut self.vr.prefs.haptics, 0.0..=1.0).custom_formatter(|v, _| if v <= 0.0 { t!("settings.off").to_string() } else { format!("{:.0}%", v * 100.0) }));
            });
        });
        card(ui, t!("settings.vr_comfort"), |ui| {
            row_help(ui, t!("settings.vr_shake"), t!("settings.vr_shake_hint"), |ui| {
                menu::switch(ui, &mut self.vr.prefs.cockpit_shake);
            });
            row_help(ui, t!("settings.vr_level"), t!("settings.vr_level_hint"), |ui| {
                menu::switch(ui, &mut self.vr.prefs.level_outside);
            });
            row_help(ui, t!("settings.vr_vignette"), t!("settings.vr_vignette_hint"), |ui| {
                menu::segments(ui, |ui| {
                    for (v, label) in [(0u8, t!("settings.off")), (1, t!("settings.vr_low")), (2, t!("settings.vr_medium")), (3, t!("settings.vr_high"))] {
                        menu::seg(ui, &mut self.vr.prefs.vignette, v, label);
                    }
                });
            });
            row(ui, t!("settings.vr_auto_pause"), t!("settings.vr_auto_pause_hint"), |ui| {
                menu::switch(ui, &mut self.vr.prefs.auto_pause);
            });
        });
        card(ui, t!("settings.vr_image"), |ui| {
            row_help(ui, t!("settings.vr_menu_layer"), t!("settings.vr_menu_layer_hint"), |ui| {
                menu::switch(ui, &mut self.vr.prefs.menu_layer);
            });
            let depth_hint = if live && !self.r.xr_has_depth_layer() { t!("settings.vr_depth_unsupported") } else { t!("settings.vr_depth_hint") };
            row_help(ui, t!("settings.vr_depth"), depth_hint, |ui| {
                menu::switch(ui, &mut self.vr.prefs.depth_layer);
            });
        });
    }

    fn set_controls(&mut self, ui: &mut Ui) {
        card(ui, t!("settings.mouse"), |ui| {
            row(ui, t!("settings.mouse_look_speed"), t!("settings.dragging_to_look_around"), |ui| {
                ui.add(egui::Slider::new(&mut self.look_sens, 0.25..=3.0).logarithmic(true).custom_formatter(|v, _| format!("{v:.2}×")));
            });
        });
        card(ui, t!("menu.keyboard"), |ui| {
            row_help(ui, t!("settings.keyboard_sensitivity"), t!("settings.keyboard_sensitivity_hint"), |ui| {
                ui.add(egui::Slider::new(&mut self.key_sens, 0.25..=1.0).custom_formatter(|v, _| format!("{v:.2}×")));
            });
        });
        card(ui, t!("settings.connected_devices"), |ui| self.binds_devices(ui));
        // One search over every bindings table below (and the key reference).
        let words = menu::search_box(ui, "bindings", t!("menu.search_bindings"), ui.available_width().min(460.0));
        ui.add_space(6.0);
        card(ui, t!("settings.axes"), |ui| self.binds_axes(ui, &words));
        card(ui, t!("settings.gamepad_buttons"), |ui| self.binds_pad(ui, &words));
        card(ui, t!("settings.buttons_joystick_throttle_wheel"), |ui| self.binds_buttons(ui, &words));
        card(ui, t!("settings.keyboard"), |ui| self.binds_keys(ui, &words));
        if ui.add_enabled_ui(self.binds.capture.is_none(), |ui| menu::button(ui, t!("settings.reset_all_bindings"))).inner.clicked() {
            self.binds = bind::Bindings::default();
            self.keys.clear();
        }
        ui.add_space(14.0);
        card(ui, t!("settings.key_reference"), |ui| {
            let t = if crate::vr::active() {
                t!("settings.in_flight_vr_menu_shows")
            } else if padui::active() {
                t!("settings.in_flight_y_view_shows")
            } else {
                t!("settings.in_flight_tab_shows_the")
            };
            note(ui, t);
            ui.add_space(6.0);
            menu::controls_list(ui);
        });
    }

    /// Control from other programs over UDP (remote.rs). A change here is
    /// saved, also over what the command line asked for.
    fn set_udp(&mut self, ui: &mut Ui) {
        let mut u = self.udp.clone();
        row_help(ui, t!("settings.udp_on"), t!("settings.udp_on_hint"), |ui| {
            menu::switch(ui, &mut u.on);
        });
        row_help(ui, t!("settings.udp_lan"), t!("settings.udp_lan_hint"), |ui| {
            menu::switch(ui, &mut u.lan);
        });
        row_help(ui, t!("settings.udp_key"), t!("settings.udp_key_hint"), |ui| {
            ui.add_enabled(u.lan, egui::TextEdit::singleline(&mut u.key).char_limit(64).hint_text(t!("settings.udp_key_none")).font(menu::label()).margin(vec2(10.0, 7.0)).desired_width(200.0));
        });
        // (only while it is off: a port half typed is not one to open)
        row_help(ui, t!("settings.udp_port"), t!("settings.udp_port_hint"), |ui| {
            ui.add_enabled(!self.udp.on, egui::DragValue::new(&mut u.port).range(1024..=65535).custom_formatter(|v, _| format!("{v:.0}")));
        });
        if u != self.udp {
            // (the key is looked at with each packet)
            let reopen = (u.on, u.lan, u.port) != (self.udp.on, self.udp.lan, self.udp.port);
            (self.udp, self.udp_saved) = (u.clone(), u);
            if reopen {
                self.open_remote();
            }
        }
        if self.udp.on {
            let (dot, text) = match &self.remote_err {
                Some(e) => (Color32::from_rgb(255, 150, 70), t!("settings.udp_failed", self.udp.port, e)),
                None if self.remote_active() => (menu::OK, t!("settings.udp_heard", self.udp.port)),
                None => (DIM, t!("settings.udp_waiting", self.udp.port)),
            };
            row(ui, t!("settings.udp_status"), "", |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    let (r, _) = ui.allocate_exact_size(vec2(8.0, 8.0), Sense::hover());
                    ui.painter().circle_filled(r.center(), 3.5, dot);
                    ui.label(RichText::new(text).font(menu::label()).color(TEXT));
                });
            });
        }
    }

    fn set_map(&mut self, ui: &mut Ui) {
        let g = self.src.google.clone();
        let has_key = !self.gkey.trim().is_empty();
        let need_key = t!("settings.enter_a_google_maps_platform");
        card(ui, t!("settings.map_imagery"), |ui| {
            row_help(ui, t!("settings.google_api_key"), t!("settings.map_tiles_api_billed_to"), |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    let r = ui.add(egui::TextEdit::singleline(&mut self.gkey).password(!self.gkey_show).hint_text(t!("settings.google_maps_platform_key")).font(menu::label()).margin(vec2(10.0, 7.0)).desired_width(260.0));
                    if r.lost_focus() || (r.changed() && self.gkey.trim().is_empty()) {
                        g.set_key(&self.gkey);
                    }
                    if menu::choice(ui, if self.gkey_show { t!("settings.hide") } else { t!("settings.show") }, false, 70.0).clicked() {
                        self.gkey_show = !self.gkey_show;
                    }
                    if menu::choice(ui, t!("settings.how_to_get_a_key"), false, 0.0).clicked() {
                        ui.ctx().open_url(egui::OpenUrl::new_tab("https://developers.google.com/maps/documentation/tile/get-api-key"));
                    }
                });
            });
            let about = format!("{} {}", menu::sentence(if has_key { t!("settings.google_maps") } else { need_key }), if g.enabled() { t!("settings.terrain_and_roofs_take_googles") } else { t!("settings.off_the_free_default_imagery") });
            row_help(ui, t!("settings.satellite_imagery"), &about, |ui| {
                let mut on = g.enabled();
                if ui.add_enabled_ui(has_key, |ui| menu::switch(ui, &mut on)).inner.changed() {
                    g.set_key(&self.gkey);
                    g.set_enabled(on);
                }
            });
            let status = g.status.lock().clone();
            if !status.is_empty() {
                ui.label(RichText::new(status.chars().take(160).collect::<String>()).font(menu::caption()).color(Color32::from_rgb(255, 150, 70)));
            }
        });
        card(ui, t!("settings.photorealistic_3d_cities"), |ui| {
            let mut photo = g.photoreal();
            let detail = g.detail();
            let zone_km = tiles3d::Params::of(detail).zone_r / 1000.0;
            let about = format!("{} {}", menu::sentence(if has_key { t!("settings.beta") } else { need_key }), if photo { t!("settings.googles_photogrammetry_meshes_replace_th", zone_km = zone_km) } else { t!("settings.off_our_own_3d_world").to_string() });
            row_help(ui, t!("settings.google_3d_tiles"), &about, |ui| {
                if ui.add_enabled_ui(has_key, |ui| menu::switch(ui, &mut photo)).inner.changed() {
                    g.set_key(&self.gkey);
                    g.set_photoreal(photo);
                }
            });
            row_help(ui, t!("settings.3d_detail"), &t!("settings.one_billed_session_per_flight", crate::detail_hint(detail)), |ui| {
                ui.add_enabled_ui(photo, |ui| {
                    let mut d = detail;
                    menu::segments(ui, |ui| {
                        for c in gmaps::Detail::ALL {
                            let name = match c {
                                gmaps::Detail::Low => t!("settings.low"),
                                gmaps::Detail::Medium => t!("settings.medium"),
                                gmaps::Detail::High => t!("settings.high"),
                                gmaps::Detail::Ultra => "Ultra",
                            };
                            menu::seg(ui, &mut d, c, name);
                        }
                    });
                    if d != detail {
                        g.set_detail(d);
                    }
                });
            });
        });
        card(ui, t!("settings.google_usage"), |ui| {
            let u = g.usage.lock().clone();
            let req = |n: u64| i18n::plural(n, "settings.requests");
            let line = |ui: &mut Ui, k: &str, v: String| row(ui, k, "", |ui| {
                ui.label(RichText::new(v).font(menu::caption()).color(TEXT));
            });
            line(ui, t!("settings.this_session"), format!("{} · {}", req(u.session_requests as u64), crate::bytes(u.session_bytes)));
            line(ui, t!("settings.imagery"), t!("settings.tiles_downloaded_from_disk", u.session_tiles, u.session_cached));
            if u.session_roots > 0 || u.total_roots > 0 {
                let ses = i18n::plural(u.session_roots as u64, "settings.sessions");
                line(ui, "   3D", t!("settings.billed_tiles_from_disk", ses, u.session_3d, u.session_3d_cached));
            }
            if u.session_errors > 0 {
                line(ui, t!("settings.failed"), format!("{}", u.session_errors));
            }
            line(ui, &t!("settings.month", u.month), format!("{} · {}", req(u.month_requests as u64), crate::bytes(u.month_bytes)));
            line(ui, t!("settings.all_time"), format!("{} · {}", req(u.total_requests as u64), crate::bytes(u.total_bytes)));
            if u.total_roots > 0 {
                line(ui, t!("settings.3d_sessions"), t!("settings.this_month_all_time", u.month_roots, u.total_roots));
            }
        });
        card(ui, t!("settings.real_world_data"), |ui| {
            row(ui, t!("settings.real_weather"), t!("settings.metar_else_open_meteo_radar"), |ui| {
                menu::switch(ui, &mut self.wx.live);
            });
            row(ui, t!("settings.real_time"), t!("settings.the_sun_where_you_are"), |ui| {
                menu::switch(ui, &mut self.wx.real_time);
            });
            row(ui, t!("settings.live_air_traffic"), t!("settings.real_aircraft_around_you_from"), |ui| {
                let mut on = self.live.enabled();
                if menu::switch(ui, &mut on).changed() {
                    self.live.set_enabled(on);
                }
            });
        });
    }

    // ---- multiplayer (mp.rs)

    /// Opens the settings screen at `sec`; its Back button (and Esc) return to `back`.
    pub(crate) fn open_settings(&mut self, sec: Section, back: crate::menu::Screen) {
        self.settings_sec = sec;
        self.menu.set_back = back;
        self.menu.screen = crate::menu::Screen::Settings;
        self.pad_home = true;
    }

    /// Where multiplayer stands in a few words, and its colour (the
    /// settings, the main menu's Multiplayer bar and the globe use it).
    pub(crate) fn mp_line(&self) -> (Color32, String) {
        if !self.mp_on {
            return (DIM, t!("settings.not_connected").to_string());
        }
        let server = self.mp.as_ref().map(|m| self.mp_server_name(&m.server)).unwrap_or_default();
        match self.mp.as_ref().map(|m| m.status()) {
            None => (ACCENT, t!("settings.looking_for_the_fastest_server").to_string()),
            Some(mp::Status::Connecting) => (ACCENT, t!("settings.connecting_to", server)),
            Some(mp::Status::Error(e)) => (menu::BAD, t!("settings.no_connection", e.chars().take(60).collect::<String>())),
            Some(mp::Status::Connected) => (menu::OK, t!("settings.connected_to", server)),
        }
    }

    /// The same in a word or two, for the main menu's Multiplayer bar.
    pub(crate) fn mp_short(&self) -> (Color32, String) {
        let (col, _) = self.mp_line();
        let text = if let Some(n) = self.mp_flying() {
            n
        } else {
            match (self.mp_on, self.mp.as_ref().map(|m| m.status())) {
                (false, _) => t!("settings.off_3").to_string(),
                (true, Some(mp::Status::Connected)) => t!("settings.connected").to_string(),
                (true, Some(mp::Status::Error(_))) => t!("settings.no_connection_2").to_string(),
                (true, _) => t!("settings.connecting").to_string(),
            }
        };
        (col, text)
    }

    /// How many fly, as the menus show it ("12 pilots flying"), once the relay has said.
    pub(crate) fn mp_flying(&self) -> Option<String> {
        let connected = self.mp.as_ref().is_some_and(|m| m.status() == mp::Status::Connected);
        (connected && self.mp_world_known).then(|| i18n::plural(self.mp_world_total as u64, "mp.pilots_flying"))
    }

    fn set_multiplayer(&mut self, ui: &mut Ui, in_flight: bool) {
        card(ui, t!("settings.discord"), |ui| {
            row(ui, t!("settings.discord_status"), t!("settings.discord_status_hint"), |ui| {
                menu::switch(ui, &mut self.discord_on);
            });
        });
        card(ui, t!("settings.connection"), |ui| {
            // Where it stands, and the one button that changes it.
            let (col, line) = self.mp_line();
            // how many fly, if the relay says, else what connecting does.
            let about = if !self.mp_on {
                t!("settings.connect_to_see_the_other").to_string()
            } else if in_flight {
                i18n::plural(self.mp_players.len() as u64, "mp.pilots_nearby")
            } else if let Some(n) = self.mp_flying() {
                t!("settings.on_the_network_they_are", n)
            } else if self.mp.as_ref().is_some_and(|m| m.status() == mp::Status::Connected) {
                t!("settings.this_server_does_not_send").to_string()
            } else {
                String::new()
            };
            let mut flip = false;
            row_help(ui, t!("settings.multiplayer_status"), &about, |ui| {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(10.0, 18.0), Sense::hover());
                    ui.painter().circle_filled(r.center(), 4.5, col);
                    ui.label(RichText::new(line).font(menu::label()).color(TEXT));
                    ui.add_space(8.0);
                    let text = if self.mp_on { t!("settings.disconnect") } else { t!("settings.connect") };
                    flip = menu::choice(ui, text, false, 120.0).clicked();
                });
            });
            if flip {
                self.mp_on = !self.mp_on;
                self.mp_held = false;
            }
            row(ui, t!("settings.your_name"), t!("settings.shown_to_the_others_left"), |ui| {
                ui.add(egui::TextEdit::singleline(&mut self.mp_name).desired_width(240.0).font(menu::label()).margin(vec2(10.0, 7.0)).char_limit(mp_proto::NAME_MAX).hint_text(t!("settings.your_name")));
            });
        });
        if !in_flight && self.mp_on && !self.mp_world.is_empty() {
            card(ui, t!("settings.flying_now"), |ui| self.mp_pilots(ui));
        }
        if in_flight && !self.mp_players.is_empty() {
            card(ui, t!("settings.nearby"), |ui| {
                let me = self.plane.pos;
                for p in self.mp_players.iter().take(12) {
                    let ac = mp_proto::AIRCRAFT.get(p.aircraft as usize).copied().unwrap_or("?");
                    let alt = geo::pos_to_lla(p.pos).2 * 3.28084;
                    row(ui, &format!("{}  ·  {ac}", p.name), "", |ui| {
                        ui.label(RichText::new(format!("{:.1} km  ·  {:.0} ft  ·  {:.0} kt", (p.pos - me).length() / 1000.0, alt, p.vel.length() * 1.94384)).font(menu::label()).color(TEXT));
                    });
                }
            });
        }
    }

    /// The pilots flying on the network (start screen): name, aircraft,
    /// where and how high; Show turns the globe to them.
    fn mp_pilots(&mut self, ui: &mut Ui) {
        let mut look: Option<(f64, f64)> = None;
        let shown = 16;
        for s in self.mp_world.iter().take(shown) {
            let ac = mp_proto::AIRCRAFT.get(s.aircraft as usize).copied().unwrap_or("?");
            let (lat, lon) = (s.lat_deg(), s.lon_deg());
            let place = match crate::menu::Menu::near_city(lat, lon) {
                Some((c, d)) if d < 120_000.0 => t!("settings.near", crate::tr_en(c)),
                // (to a tenth of a degree: the world map is no finer than that)
                _ => format!("{:.1}°{}  {:.1}°{}", lat.abs(), if lat >= 0.0 { "N" } else { "S" }, lon.abs(), if lon >= 0.0 { "E" } else { "W" }),
            };
            let how = if s.flags & mp_proto::F_GROUND != 0 { t!("settings.on_the_ground").to_string() } else { format!("{:.0} ft  ·  {} kt", s.alt_m() * 3.28084, s.speed) };
            ui.horizontal(|ui| {
                let w = ui.available_width();
                ui.allocate_ui_with_layout(vec2((w - 96.0).max(100.0), 40.0), Layout::top_down(Align::Min), |ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.add(egui::Label::new(RichText::new(format!("{}  ·  {ac}", s.name)).font(menu::label()).color(TEXT)).truncate());
                    ui.add(egui::Label::new(RichText::new(format!("{place}  ·  {how}")).font(menu::caption()).color(DIM)).truncate());
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if menu::choice(ui, t!("settings.show_2"), false, 70.0).on_hover_text(t!("settings.turn_the_globe_to_them")).clicked() {
                        look = Some((lat, lon));
                    }
                });
            });
            ui.add_space(4.0);
        }
        let more = (self.mp_world_total as usize).saturating_sub(self.mp_world.len().min(shown));
        if more > 0 {
            note(ui, &i18n::plural(more as u64, "settings.more"));
        }
        if let Some((lat, lon)) = look {
            self.menu.look_at(lat, lon, 400_000.0);
            self.menu.screen = crate::menu::Screen::Fly;
            self.pad_home = true;
        }
    }

    // ---- joysticks, pedals and keys (bind.rs)

    /// The window over the settings while an axis, button or key is being
    /// bound or an axis adjusted: what to do, how it is going, and Cancel.
    /// Nothing under it can be worked meanwhile.
    fn binds_window(&mut self, ctx: &egui::Context) {
        use bind::{Capture, ACTIONS};
        if let Some(t) = self.binds.tuning.as_mut() {
            t.shown = self.real;
        }
        if !self.binds.waiting() {
            return;
        }
        let w = (ctx.content_rect().width() - 80.0).clamp(240.0, 440.0);
        let id = egui::Id::unique("binds_window");
        let frame = egui::Frame::new().fill(menu::SURFACE).stroke(Stroke::new(1.0, ACCENT)).corner_radius(menu::R_PANEL).inner_margin(22.0);
        // (above the settings' own area, whichever was touched last)
        let modal = egui::Modal::new(id).area(egui::Modal::default_area(id).order(egui::Order::Tooltip)).backdrop_color(Color32::from_black_alpha(170)).frame(frame);
        modal.show(ctx, |ui| {
            ui.set_width(w);
            let title = |ui: &mut Ui, verb: &str, what: &str| {
                ui.label(RichText::new(format!("{verb}: {what}")).font(menu::body()).color(Color32::WHITE));
                ui.add_space(10.0);
            };
            let say = |ui: &mut Ui, text: &str| {
                ui.add(egui::Label::new(RichText::new(text).font(menu::label()).color(TEXT)).wrap());
                ui.add_space(10.0);
            };
            if let Some(t) = self.binds.tuning.clone() {
                title(ui, t!("settings.adjust"), t.what.label());
                self.tuning_panel(ui, t, w);
                return;
            }
            let Some(c) = self.binds.capture.clone() else { return };
            let label = |id: &str| ACTIONS.iter().find(|a| a.id == id).map(|a| a.label()).unwrap_or("?");
            match &c {
                Capture::Axis(a) => {
                    title(ui, t!("settings.assign"), a.label());
                    say(ui, a.how());
                    // Fills as the axis goes: it is taken at the end.
                    ui.add(egui::ProgressBar::new(self.binds.capture_progress()).desired_height(8.0));
                    ui.add_space(12.0);
                }
                Capture::Button(id) => say(ui, &t!("settings.press_the_button_for", label(id))),
                Capture::Key(id) => say(ui, &t!("settings.press_the_key_for_esc", label(id))),
                Capture::Pad(id) => say(ui, &t!("settings.press_a_button_for_or", padmap::label(id))),
                Capture::PadAxis(a) => {
                    title(ui, t!("settings.assign"), a.label());
                    say(ui, a.how());
                }
            }
            if let Some(name) = self.binds.pad_tried.as_ref().filter(|_| matches!(c, Capture::Axis(_) | Capture::Button(_))) {
                let why = if matches!(c, Capture::Axis(_)) { t!("settings.that_is_another_device", name) } else { t!("settings.that_is_a_gamepad", name) };
                ui.add(egui::Label::new(RichText::new(why).font(menu::label()).color(ACCENT)).wrap());
                ui.add_space(10.0);
            }
            ui.horizontal(|ui| {
                if ui.button(t!("settings.cancel")).clicked() {
                    self.binds.capture = None;
                }
                // From the pad: B held calls it off (a tap of B binds B), and how far through that is.
                if c.from_pad() {
                    padui::glyphs(ui, "B", 20.0);
                    ui.label(RichText::new(t!("settings.hold_to_cancel")).font(menu::caption()).color(DIM));
                }
            });
            let cancelling = self.binds.pad_catch.cancelling(self.real);
            if c.from_pad() && cancelling > 0.0 {
                ui.add(egui::ProgressBar::new(cancelling).desired_height(4.0));
            }
        });
        // Something moves in it all the time.
        ctx.request_repaint();
    }

    /// An axis's response, in its window: its curve and dead zone on one
    /// graph, to be dragged into shape, and its calibration.
    fn tuning_panel(&mut self, ui: &mut Ui, mut t: bind::Tuning, w: f32) {
        let Some((mut r, sign)) = self.binds.response(t.what) else {
            // (its binding has gone)
            self.binds.tuning = None;
            return;
        };
        let centred = t.what.centred();
        let raw = self.binds.reading(t.what, self.pad_live);
        let size = vec2(w, (w * 0.7).min(ui.ctx().content_rect().height() - 370.0).max(150.0));
        let say = |ui: &mut Ui, text: &str| {
            ui.add(egui::Label::new(RichText::new(text).font(menu::label()).color(TEXT)).wrap());
            ui.add_space(8.0);
        };
        let pct = |v: f64| format!("{:.0}%", v * 100.0 + 0.0);
        let key = |ui: &mut Ui, k: &str| {
            if padui::active() {
                padui::glyphs(ui, k, 20.0);
            }
        };
        if let Some(m) = &t.measure {
            say(ui, if centred { t!("settings.calibrate_centred") } else { t!("settings.calibrate_ends") });
            measure_graph(ui, vec2(w, 90.0), m, sign, raw);
            ui.add_space(8.0);
            if centred {
                say(ui, &t!("settings.calibrate_releases", m.releases.min(Measure::RELEASES), Measure::RELEASES));
            }
            let found = self.binds.measured().is_some();
            ui.horizontal(|ui| {
                key(ui, "A");
                if ui.add_enabled(found, egui::Button::new(t!("settings.calibrate_done"))).clicked() {
                    self.binds.tuning_done();
                }
                key(ui, "B");
                if ui.button(t!("settings.cancel")).clicked() {
                    self.binds.tuning_back();
                }
            });
            return;
        }
        let was = r.clone();
        response_graph(ui, size, centred, sign, &mut r, raw, &mut t.grab);
        // The readings, under the graph: they name its two axes as well.
        let (l, _) = ui.allocate_exact_size(vec2(w, 20.0), Sense::hover());
        let of = |v: Option<f64>| v.map(pct).unwrap_or_else(|| "-".into());
        let p = ui.painter();
        p.text(l.left_center(), Align2::LEFT_CENTER, t!("settings.axis_position", of(raw.map(|v| r.travel(centred, sign, v)))), menu::caption(), DIM);
        p.text(l.center(), Align2::CENTER_CENTER, t!("settings.dead_zone", pct(r.dead as f64)), menu::caption(), DIM);
        p.text(l.right_center(), Align2::RIGHT_CENTER, t!("settings.axis_response", of(raw.map(|v| r.value(centred, sign, v)))), menu::caption(), DIM);
        ui.add_space(4.0);
        ui.add(egui::Label::new(RichText::new(t!("settings.graph_hint")).font(menu::caption()).color(DIM)).wrap());
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            for (name, soft) in [(t!("settings.shape_straight"), 0.0), (t!("settings.shape_soft"), 0.35), (t!("settings.shape_softer"), 0.7)] {
                let shape = Curve::shaped(soft);
                if ui.add(egui::Button::new(name).selected(r.curve == shape)).clicked() {
                    r.curve = shape;
                }
            }
        });
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            let mut inv = self.binds.inverted(t.what);
            if menu::toggle(ui, &mut inv, t!("settings.invert")).changed() {
                self.binds.flip(t.what);
            }
            if centred {
                let mut split = r.curve.is_split();
                if menu::toggle(ui, &mut split, t!("settings.split_sides")).changed() {
                    r.curve.split(split);
                }
            }
        });
        ui.add_space(8.0);
        if r != was {
            self.binds.set_response(t.what, r);
        }
        let grab = t.grab;
        if let Some(t) = self.binds.tuning.as_mut() {
            t.grab = grab;
        }
        ui.horizontal_wrapped(|ui| {
            key(ui, "A");
            if ui.button(t!("settings.calibrate_done")).clicked() {
                self.binds.tuning_done();
            }
            key(ui, "B");
            if ui.button(t!("settings.cancel")).clicked() {
                self.binds.tuning_back();
            }
            ui.add_space(16.0);
            key(ui, "X");
            if ui.add_enabled(raw.is_some(), egui::Button::new(t!("settings.calibrate"))).on_disabled_hover_text(t!("settings.move_it_first")).clicked() {
                self.binds.start_measuring(self.real);
            }
            if ui.button(t!("settings.default")).clicked() {
                self.binds.set_response(t.what, self.binds.default_response(t.what));
            }
        });
    }

    fn binds_devices(&mut self, ui: &mut Ui) {
        let devices: Vec<(bind::Uuid, String, bool)> = self.gilrs.as_ref().map(|g| g.gamepads().map(|(_, p)| (p.uuid(), p.name().to_string(), self.binds.uses(&p.uuid()))).collect()).unwrap_or_default();
        if devices.is_empty() {
            note(ui, t!("settings.no_joystick_pedals_or_gamepad"));
        }
        for (k, (uuid, name, bound)) in devices.into_iter().enumerate() {
            let role = if bound { t!("settings.bound") } else { t!("settings.gamepad_layout") };
            row(ui, &name, role, |ui| {
                ui.horizontal(|ui| {
                    egui::ComboBox::from_id_salt(("preset", k)).selected_text(t!("settings.apply_a_preset")).width(260.0).show_ui(ui, |ui| {
                        for p in bind::PRESETS {
                            if ui.selectable_label(false, p.label()).clicked() {
                                self.binds.apply_preset(p, uuid, &name, true);
                            }
                        }
                    });
                    if bound && menu::button(ui, t!("settings.remove_its_bindings")).clicked() {
                        self.binds.clear_device(&uuid);
                    }
                });
            });
        }
    }

    /// The gamepad's buttons (padmap.rs): every action, each bound from the pad itself.
    fn binds_pad(&mut self, ui: &mut Ui, words: &[String]) {
        use bind::Capture;
        let busy = self.binds.waiting();
        self.pad_notice(ui);
        ui.add_space(8.0);
        let cw = ui.available_width();
        let mut lost = Vec::new();
        bind_grid(ui, "pad_binds", |ui| {
            for &(id, _) in padmap::actions() {
                let moved = self.binds.pad.is_moved(id);
                let chord = self.binds.pad.chord(id);
                if !menu::matches(words, &[padmap::label(id), id, &chord.map(|c| c.spec()).unwrap_or_default()]) {
                    continue;
                }
                grid_label(ui, padmap::label(id), cw);
                pad_cell(ui, chord.map(|c| if c == padmap::Y_ALONE { t!("settings.y_let_go").to_string() } else { c.spec() }), moved);
                ui.horizontal(|ui| {
                    if ui.add_enabled(!busy, egui::Button::new(t!("settings.change"))).clicked() {
                        self.binds.start_capture(Capture::Pad(id));
                    }
                    if chord.is_some() && ui.add_enabled(!busy, egui::Button::new(t!("settings.clear"))).clicked() {
                        self.binds.pad.clear(id);
                    }
                    if moved && ui.add_enabled(!busy, egui::Button::new(t!("settings.default"))).clicked() {
                        lost = self.binds.pad.reset(id);
                    }
                });
                ui.end_row();
            }
        });
        if !lost.is_empty() {
            self.pad_note = (t!("settings.no_longer_bound", lost.join(", ")), self.real + 8.0);
        }
        ui.add_space(8.0);
        if ui.add_enabled(!busy && !self.binds.pad.is_default(), egui::Button::new(t!("settings.back_to_the_flight_simulator"))).clicked() {
            self.binds.pad = padmap::PadMap::default();
            self.pad_note = (String::new(), 0.0);
        }
    }

    /// What a gamepad's action or axis has just lost to another.
    fn pad_notice(&self, ui: &mut Ui) {
        if self.pad_note.1 > self.real {
            ui.add_space(4.0);
            ui.label(RichText::new(&self.pad_note.0).font(menu::caption()).color(ACCENT));
        }
    }

    /// The devices with axes: (which, name, whether it is a gamepad with a
    /// layout of its own, whether it is plugged in). A joystick that has
    /// axes bound is there unplugged too.
    fn axis_devices(&self) -> Vec<(bind::Uuid, String, bool, bool)> {
        let mut all: Vec<(bind::Uuid, String, bool, bool)> = Vec::new();
        for (_, p) in self.gilrs.iter().flat_map(|g| g.gamepads()) {
            if all.iter().all(|d| d.0 != p.uuid()) {
                // (one with a joystick's bindings no longer works as a gamepad)
                let pad = !self.binds.uses(&p.uuid()) && is_pad(p.mapping_source() == gilrs::MappingSource::SdlMappings, p.vendor_id(), p.name());
                all.push((p.uuid(), p.name().to_string(), pad, true));
            }
        }
        for a in bind::AxisAct::ALL {
            if let Some(b) = self.binds.axes.get(&a).filter(|b| all.iter().all(|d| d.0 != b.dev)) {
                all.push((b.dev, b.name.clone(), false, false));
            }
        }
        all
    }

    /// What each axis of a device flies: the device is chosen on top, and
    /// the table is the same for a joystick and a gamepad.
    fn binds_axes(&mut self, ui: &mut Ui, words: &[String]) {
        let devices = self.axis_devices();
        let key = egui::Id::unique("axes_device");
        let chosen: Option<bind::Uuid> = ui.data(|d| d.get_temp(key));
        let Some((dev, _, pad, here)) = devices.iter().find(|d| Some(d.0) == chosen).or(devices.first()).cloned() else {
            note(ui, t!("settings.no_joystick_pedals_or_gamepad"));
            return;
        };
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            for (uuid, name, _, here) in &devices {
                let name = if *here { name.clone() } else { t!("settings.unplugged", name) };
                if menu::choice(ui, &name, *uuid == dev, 0.0).clicked() {
                    ui.data_mut(|d| d.insert_temp(key, *uuid));
                }
            }
        });
        if pad {
            self.pad_notice(ui);
        }
        ui.add_space(8.0);
        let cw = ui.available_width();
        bind_grid(ui, "bind_axes", |ui| {
            if pad {
                self.pad_axes(ui, words, cw);
            } else {
                self.stick_axes(ui, words, cw, dev, here);
            }
        });
        if !pad && self.binds.axes.values().all(|b| b.dev != dev) {
            // Nothing to adjust yet: say how to get there.
            ui.add_space(12.0);
            note(ui, t!("settings.axis_graph_none"));
        }
    }

    /// The rows of a gamepad's axes.
    fn pad_axes(&mut self, ui: &mut Ui, words: &[String], cw: f32) {
        let busy = self.binds.waiting();
        let mut lost = Vec::new();
        for a in padmap::PadAxis::ALL {
            let spec = self.binds.pad.axis(a).map(|s| s.stick.spec());
            let moved = self.binds.pad.axis_moved(a);
            if !menu::matches(words, &[a.label(), spec.as_deref().unwrap_or_default()]) {
                continue;
            }
            grid_label(ui, a.label(), cw);
            pad_cell(ui, spec.clone(), moved);
            ui.horizontal(|ui| {
                if ui.add_enabled(!busy, egui::Button::new(t!("settings.assign"))).clicked() {
                    self.binds.start_capture(bind::Capture::PadAxis(a));
                }
                // (one or the other, for the row to fit: from its default it can be cleared again)
                if moved {
                    if ui.add_enabled(!busy, egui::Button::new(t!("settings.default"))).clicked() {
                        lost = self.binds.pad.reset_axis(a);
                    }
                } else if spec.is_some() && ui.add_enabled(!busy, egui::Button::new(t!("settings.clear"))).clicked() {
                    lost = self.binds.pad.set_axis(a, None);
                }
                if spec.is_some() && ui.add_enabled(!busy, egui::Button::new(t!("settings.adjust"))).clicked() {
                    self.binds.start_tuning(bind::Tuned::Pad(a), self.real);
                }
            });
            ui.end_row();
        }
        if !lost.is_empty() {
            self.pad_note = (t!("settings.no_longer_bound", lost.join(", ")), self.real + 8.0);
        }
    }

    /// The rows of a joystick's axes (pedals', a throttle's). What is on
    /// another device shows dim, and can be taken over.
    fn stick_axes(&mut self, ui: &mut Ui, words: &[String], cw: f32, dev: bind::Uuid, here: bool) {
        let busy = self.binds.waiting();
        for a in bind::AxisAct::ALL {
            let what = self.binds.describe_axis(a);
            if !menu::matches(words, &[a.label(), what.as_deref().unwrap_or_default()]) {
                continue;
            }
            let own = self.binds.axes.get(&a).is_some_and(|b| b.dev == dev);
            grid_label(ui, a.label(), cw);
            ui.scope(|ui| {
                if !own && what.is_some() {
                    ui.multiply_opacity(0.45);
                }
                binding_cell(ui, what, false);
            });
            ui.horizontal(|ui| {
                if ui.add_enabled(!busy && here, egui::Button::new(t!("settings.assign"))).clicked() {
                    self.binds.start_axis_capture(a, dev);
                }
                if own && ui.add_enabled(!busy, egui::Button::new(t!("settings.clear"))).clicked() {
                    self.binds.axes.remove(&a);
                }
                if own && ui.add_enabled(!busy, egui::Button::new(t!("settings.adjust"))).clicked() {
                    self.binds.start_tuning(bind::Tuned::Joy(a), self.real);
                }
            });
            ui.end_row();
        }
    }

    fn binds_buttons(&mut self, ui: &mut Ui, words: &[String]) {
        use bind::{Capture, ACTIONS};
        let busy = self.binds.capture.is_some();
        let cw = ui.available_width();
        bind_grid(ui, "bind_buttons", |ui| {
            let shown: Vec<_> = ACTIONS.iter().filter(|a| menu::matches(words, &[a.label(), a.id, &self.binds.describe_button(a.id).unwrap_or_default()])).collect();
            for a in shown {
                grid_label(ui, a.label(), cw);
                binding_cell(ui, self.binds.describe_button(a.id), false);
                ui.horizontal(|ui| {
                    if ui.add_enabled(!busy, egui::Button::new(t!("settings.assign"))).clicked() {
                        self.binds.start_capture(Capture::Button(a.id));
                    }
                    if self.binds.buttons.contains_key(a.id) && ui.button(t!("settings.clear")).clicked() {
                        self.binds.buttons.remove(a.id);
                    }
                });
                ui.label("");
                ui.end_row();
            }
        });
    }

    fn binds_keys(&mut self, ui: &mut Ui, words: &[String]) {
        use bind::{Capture, ACTIONS};
        let busy = self.binds.capture.is_some();
        let cw = ui.available_width();
        bind_grid(ui, "bind_keys", |ui| {
            for a in ACTIONS.iter().filter(|a| a.keyboard) {
                let moved = self.binds.keys.contains_key(a.id);
                let keys = if a.id == "tail_view" && !moved && self.binds.map_key(winit::keyboard::KeyCode::IntlBackslash) == Some(a.key) {
                    Some(i18n::tr("text.controls.f6_iso_key").to_string())
                } else {
                    self.binds.key_of(a).map(bind::key_name)
                };
                if !menu::matches(words, &[a.label(), a.id, keys.as_deref().unwrap_or_default()]) {
                    continue;
                }
                grid_label(ui, a.label(), cw);
                binding_cell(ui, keys, moved);
                ui.horizontal(|ui| {
                    if ui.add_enabled(!busy, egui::Button::new(t!("settings.change"))).clicked() {
                        self.binds.start_capture(Capture::Key(a.id));
                        self.keys.clear();
                    }
                    if moved && ui.button(t!("settings.default")).clicked() {
                        self.binds.reset_key(a.id);
                        self.keys.clear();
                    }
                });
                ui.label("");
                ui.end_row();
            }
        });
    }
}

/// An axis's response: across, where it is along its travel; up, what the
/// aircraft gets. The points and the edges of the dead zone (shaded) are
/// dragged, a click puts a point on, a right click takes it off. The dot is
/// the axis now.
fn response_graph(ui: &mut Ui, size: egui::Vec2, centred: bool, sign: f32, r: &mut Response, raw: Option<f32>, grab: &mut Option<Grab>) {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click_and_drag());
    // Room for the points at the ends.
    let g = rect.shrink(9.0);
    let lo = if centred { -1.0 } else { 0.0 };
    let at = |x: f32, y: f32| pos2(egui::lerp(g.x_range(), (x - lo) / (1.0 - lo)), egui::lerp(g.bottom()..=g.top(), (y - lo) / (1.0 - lo)));
    let back = |p: Pos2| (lo + (p.x - g.left()) / g.width() * (1.0 - lo), lo + (g.bottom() - p.y) / g.height() * (1.0 - lo));
    // The curve's points are on the travel past the dead zone.
    let place = |d: f32, less: bool, q: [f32; 2]| {
        let (x, y) = (d + q[0] * (1.0 - d), q[1]);
        if less { at(-x, -y) } else { at(x, y) }
    };
    let on_curve = |d: f32, p: Pos2| {
        let (x, y) = back(p);
        let less = centred && x < 0.0;
        let k = if less { -1.0 } else { 1.0 };
        (less, [(x * k - d) / (1.0 - d), (y * k).clamp(0.0, 1.0)])
    };
    let sides: &[bool] = if centred { &[false, true] } else { &[false] };
    // What there is to take hold of at a place: a point first, then the dead zone's edge.
    let hit = |r: &Response, p: Pos2| {
        let points = sides.iter().flat_map(|&less| r.curve.side(less).iter().enumerate().map(move |(i, q)| (Grab::Point(less, i), place(r.dead, less, *q).distance(p))));
        let nearest = points.filter(|(_, d)| *d < 12.0).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(g, _)| g);
        nearest.or_else(|| sides.iter().any(|&less| (at(if less { -r.dead } else { r.dead }, 0.0).x - p.x).abs() < 7.0).then_some(Grab::Dead))
    };
    if resp.drag_started_by(egui::PointerButton::Primary) {
        *grab = ui.input(|i| i.pointer.press_origin()).and_then(|p| hit(r, p));
    }
    if let (Some(h), Some(p), true) = (*grab, resp.interact_pointer_pos(), resp.dragged_by(egui::PointerButton::Primary)) {
        match h {
            Grab::Dead => r.dead = ((back(p).0.abs() * 100.0).round() / 100.0).clamp(0.0, response::DEAD_MAX),
            Grab::Point(less, i) => {
                // (kept on its own side, wherever the pointer goes)
                let (x, y) = back(p);
                let k = if less { -1.0 } else { 1.0 };
                r.curve.drag(less, i, [(x * k - r.dead) / (1.0 - r.dead), (y * k).clamp(0.0, 1.0)]);
            }
        }
    }
    if resp.drag_stopped() {
        *grab = None;
    }
    if let Some(p) = resp.interact_pointer_pos() {
        if resp.clicked() && !matches!(hit(r, p), Some(Grab::Point(..))) {
            let (less, q) = on_curve(r.dead, p);
            r.curve.add(less, q);
        } else if resp.secondary_clicked() {
            if let Some(Grab::Point(less, i)) = hit(r, p) {
                r.curve.remove(less, i);
            }
        }
    }
    let over = grab.or_else(|| resp.hover_pos().and_then(|p| hit(r, p)));
    match over {
        Some(Grab::Dead) => ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal),
        Some(Grab::Point(..)) => ui.ctx().set_cursor_icon(egui::CursorIcon::Grab),
        None if resp.hovered() => ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair),
        None => {}
    }

    let p = ui.painter();
    p.rect_filled(rect, 3.0, Color32::from_black_alpha(90));
    let faint = Stroke::new(1.0, DIM.gamma_multiply(0.35));
    p.hline(rect.x_range(), at(0.0, 0.0).y, faint);
    p.vline(at(0.0, 0.0).x, rect.y_range(), faint);
    p.line_segment([at(lo, lo), at(1.0, 1.0)], faint);
    let edge = Stroke::new(if over == Some(Grab::Dead) { 2.0 } else { 1.0 }, ACCENT.gamma_multiply(0.7));
    let from = if centred { -r.dead } else { 0.0 };
    p.rect_filled(Rect::from_x_y_ranges(at(from, 0.0).x..=at(r.dead, 0.0).x, rect.y_range()), 0.0, ACCENT.gamma_multiply(0.22));
    for &less in sides {
        let x = at(if less { -r.dead } else { r.dead }, 0.0).x;
        p.vline(x, rect.y_range(), edge);
        // (its grip)
        p.rect_filled(Rect::from_center_size(pos2(x, rect.bottom() - 14.0), vec2(6.0, 18.0)), 2.0, ACCENT);
    }
    // As it is worked out for the aircraft, on an axis read just as it is drawn.
    let shown = Response { cal: None, ..r.clone() };
    const N: usize = 160;
    let line = (0..=N).map(|i| egui::lerp(lo..=1.0, i as f32 / N as f32)).map(|x| at(x, shown.curve.at(if x.abs() <= r.dead { 0.0 } else { (x.signum() * (x.abs() - r.dead) / (1.0 - r.dead)) as f64 }) as f32)).collect();
    p.add(egui::Shape::line(line, Stroke::new(2.0, ACCENT)));
    for &less in sides {
        // (the mirrored side's points fainter: they move with the others)
        let own = !less || r.curve.is_split();
        for (i, q) in r.curve.side(less).iter().enumerate() {
            let c = place(r.dead, less, *q);
            let big = over == Some(Grab::Point(less, i));
            p.circle_filled(c, if big { 7.0 } else { 5.5 }, menu::SURFACE);
            p.circle_stroke(c, if big { 7.0 } else { 5.5 }, Stroke::new(2.0, if own { ACCENT } else { ACCENT.gamma_multiply(0.5) }));
        }
    }
    if let Some(v) = raw {
        let c = at(r.travel(centred, sign, v) as f32, r.value(centred, sign, v) as f32);
        p.circle_filled(c, 5.0, menu::SURFACE);
        p.circle_filled(c, 3.5, Color32::WHITE);
    }
    p.rect_stroke(rect, 3.0, Stroke::new(1.0, DIM), egui::StrokeKind::Inside);
}

/// An axis being calibrated: the travel found so far shaded, where it has
/// come to rest as upright lines, and a dot for where it is now.
fn measure_graph(ui: &mut Ui, size: egui::Vec2, m: &Measure, sign: f32, raw: Option<f32>) {
    let (r, _) = ui.allocate_exact_size(size, Sense::hover());
    let p = ui.painter();
    p.rect_filled(r, 3.0, Color32::from_black_alpha(90));
    let g = r.shrink(9.0);
    let x = |v: f32| egui::lerp(g.x_range(), (v.clamp(-1.0, 1.0) * sign + 1.0) * 0.5);
    if let Some((lo, hi)) = m.range {
        p.rect_filled(Rect::from_two_pos(pos2(x(lo), r.top()), pos2(x(hi), r.bottom())), 0.0, ACCENT.gamma_multiply(0.22));
    }
    p.hline(g.x_range(), g.center().y, Stroke::new(1.0, DIM.gamma_multiply(0.35)));
    if m.centred {
        for v in &m.rests {
            p.vline(x(*v), r.y_range(), Stroke::new(1.5, ACCENT));
        }
    }
    if let Some(v) = raw {
        p.circle_filled(pos2(x(v), g.center().y), 7.0, menu::SURFACE);
        p.circle_filled(pos2(x(v), g.center().y), 5.0, Color32::WHITE);
    }
    p.rect_stroke(r, 3.0, Stroke::new(1.0, ACCENT), egui::StrokeKind::Inside);
}

/// the grid every bindings table shares, so their columns line up.
/// Whether a device is a gamepad, which has a layout of its own, and not a
/// joystick, pedals or a throttle: one gilrs has a layout for, or that says so.
fn is_pad(known: bool, vendor: Option<u16>, name: &str) -> bool {
    let n = name.to_lowercase();
    known || vendor == Some(0x045e) || ["xbox", "x-box", "gamepad"].iter().any(|w| n.contains(w))
}

fn bind_grid(ui: &mut Ui, id: &str, body: impl FnOnce(&mut Ui)) {
    egui::Grid::new(id).num_columns(4).spacing([16.0, 6.0]).min_row_height(30.0).show(ui, body);
}

/// what an action is bound to, as a key cap.
fn binding_cell(ui: &mut Ui, what: Option<String>, moved: bool) {
    ui.allocate_ui_with_layout(vec2(180.0, 26.0), Layout::left_to_right(Align::Center), |ui| {
        ui.set_min_width(180.0);
        match what {
            Some(w) => {
                let r = menu::key_cap(ui, &w);
                if moved {
                    ui.painter().rect_stroke(r.rect, menu::R_WIDGET, Stroke::new(1.0, ACCENT), egui::StrokeKind::Outside);
                }
            }
            None => {
                ui.label(RichText::new(t!("settings.not_bound")).font(menu::caption()).color(menu::FAINT));
            }
        }
    });
}

/// What a pad action is bound to, drawn as the pad's buttons, in the same
/// column as `binding_cell`. `moved`: changed from the default.
fn pad_cell(ui: &mut Ui, spec: Option<String>, moved: bool) {
    ui.allocate_ui_with_layout(vec2(180.0, 26.0), Layout::left_to_right(Align::Center), |ui| {
        ui.set_min_width(180.0);
        match spec {
            Some(s) => {
                let r = padui::glyphs(ui, &s, 22.0);
                if moved {
                    ui.painter().rect_stroke(r.rect.expand(3.0), menu::R_WIDGET, Stroke::new(1.0, ACCENT), egui::StrokeKind::Outside);
                }
            }
            None => {
                ui.label(RichText::new(t!("settings.not_bound")).font(menu::caption()).color(menu::FAINT));
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sections_parse_and_cycle() {
        for s in Section::ALL {
            assert_eq!(Section::parse(s.name()), Some(s));
            assert_eq!(s.cycle(true).cycle(false), s);
        }
        assert_eq!(Section::parse("bindings"), Some(Section::Controls));
        assert_eq!(Section::parse("Graphics"), Some(Section::Graphics));
        assert_eq!(Section::Map.cycle(true), Section::Multiplayer);
        assert_eq!(Section::Multiplayer.cycle(true), Section::Network);
        assert_eq!(Section::Network.cycle(true), Section::General);
        assert_eq!(Section::parse("network"), Some(Section::Network));
        assert_eq!(Section::parse("mp"), Some(Section::Multiplayer));
        assert_eq!(Section::parse("nope"), None);
        // `--pause-menu controls` is the key list, not the settings section.
        assert_eq!(crate::menu::Page::parse("controls"), Some(crate::menu::Page::Controls));
        assert_eq!(crate::menu::Page::parse("graphics"), None);
    }

    /// The response graph worked with the mouse, a frame per list of events.
    fn work(r: &mut Response, centred: bool, frames: &[Vec<egui::Event>]) -> Option<Grab> {
        let (ctx, mut grab) = (egui::Context::default(), None);
        // (two frames first: egui measures an area in its first and only then lets it be worked)
        for (i, events) in [Vec::new(), Vec::new()].iter().chain(frames).enumerate() {
            let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(600.0, 500.0))), time: Some(i as f64 * 0.05), events: events.clone(), ..Default::default() };
            let mut out = ctx.run_ui(input, |ui| {
                egui::Area::new(egui::Id::unique("graph")).fixed_pos(Pos2::ZERO).show(ui.ctx(), |ui| response_graph(ui, vec2(418.0, 318.0), centred, 1.0, r, Some(0.3), &mut grab));
            });
            out.textures_delta.clear();
        }
        grab
    }

    /// (the graph is 400 x 300 inside its margin)
    fn spot(x: f32, y: f32) -> Pos2 {
        pos2(9.0 + (x + 1.0) * 200.0, 9.0 + (1.0 - y) * 150.0)
    }

    fn press(p: Pos2, button: egui::PointerButton, pressed: bool) -> Vec<egui::Event> {
        vec![egui::Event::PointerMoved(p), egui::Event::PointerButton { pos: p, button, pressed, modifiers: Default::default() }]
    }

    #[test]
    fn the_graph_is_edited_with_the_mouse() {
        use egui::PointerButton::{Primary, Secondary};
        let click = |p, b| [press(p, b, true), press(p, b, false)];
        let drag = |a: Pos2, b: Pos2| vec![press(a, Primary, true), vec![egui::Event::PointerMoved(a.lerp(b, 0.5))], vec![egui::Event::PointerMoved(b)], press(b, Primary, false)];
        let near = |r: &Response, less: bool, want: &[[f32; 2]]| {
            let got = r.curve.side(less);
            assert!(got.len() == want.len() && got.iter().zip(want).all(|(a, b)| (a[0] - b[0]).abs() < 0.02 && (a[1] - b[1]).abs() < 0.02), "{got:?} {want:?}");
        };
        let mut r = Response::new(0.0);
        r.dead = 0.2;
        // A click puts a point on (half way along the travel past the dead zone).
        work(&mut r, true, &click(spot(0.6, 0.2), Primary));
        near(&r, false, &[[0.5, 0.2]]);
        // Dragged, and by its mirror image on the other side.
        assert_eq!(work(&mut r, true, &drag(spot(0.6, 0.2), spot(0.68, 0.4))), None);
        near(&r, false, &[[0.6, 0.4]]);
        work(&mut r, true, &drag(spot(-0.68, -0.4), spot(-0.6, -0.3)));
        near(&r, false, &[[0.5, 0.3]]);
        // The edge of the dead zone: the point keeps its place on the travel past it.
        work(&mut r, true, &drag(spot(0.2, -0.8), spot(0.1, -0.8)));
        assert!((r.dead - 0.1).abs() < 0.011, "{}", r.dead);
        near(&r, false, &[[0.5, 0.3]]);
        // Each side its own.
        r.curve.split(true);
        work(&mut r, true, &click(spot(-0.55, -0.3), Secondary));
        near(&r, true, &[]);
        near(&r, false, &[[0.5, 0.3]]);
        // A throttle: from the corner up.
        let mut r = Response::new(0.0);
        work(&mut r, false, &click(spot(0.0, 0.5), Primary));
        near(&r, false, &[[0.5, 0.75]]);
    }

    #[test]
    fn pads_and_joysticks_are_told_apart() {
        assert!(is_pad(true, Some(0x054c), "PS4 Controller"));
        assert!(is_pad(false, Some(0x045e), "Controller") && is_pad(false, None, "Xbox Wireless"));
        assert!(!is_pad(false, Some(0x044f), "T.Flight Stick X") && !is_pad(false, None, "Rudder Pedals"));
    }

    #[test]
    fn measure_graphs_do_not_panic() {
        let ctx = egui::Context::default();
        let mut m = Measure::new(true, 0.0);
        for raw in [None, Some(0.1), Some(-0.9)] {
            if let Some(v) = raw {
                m.step(v, 1.0);
            }
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| measure_graph(ui, vec2(300.0, 90.0), &m, -1.0, raw));
            out.textures_delta.clear();
        }
    }

    #[test]
    fn controls_ui_does_not_panic() {
        let ctx = egui::Context::default();
        let binds = bind::Bindings::default();
        let mut look_sens = 1.0f32;
        for _ in 0..2 {
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                egui::CentralPanel::default().show(ui, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        card(ui, t!("settings.mouse"), |ui| {
                            row(ui, t!("settings.mouse_look_speed"), t!("settings.dragging_to_look_around"), |ui| {
                                ui.add(egui::Slider::new(&mut look_sens, 0.25..=3.0).logarithmic(true).custom_formatter(|v, _| format!("{v:.2}×")));
                            });
                        });
                        let _words = menu::search_box(ui, "bindings", t!("menu.search_bindings"), ui.available_width().min(460.0));
                        ui.add_space(6.0);
                        card(ui, t!("settings.gamepad_buttons"), |ui| {
                            let cw = ui.available_width();
                            bind_grid(ui, "pad_binds", |ui| {
                                for a in padmap::PadAxis::ALL {
                                    let src = binds.pad.axis(a);
                                    grid_label(ui, a.label(), cw);
                                    pad_cell(ui, src.map(|s| s.stick.spec()), binds.pad.axis_moved(a));
                                    ui.horizontal(|ui| {
                                        let _ = ui.button(t!("settings.change"));
                                    });
                                    ui.end_row();
                                }
                                for _ in 0..3 {
                                    ui.allocate_space(vec2(0.0, 4.0));
                                }
                                ui.end_row();
                                for &(id, _) in padmap::actions() {
                                    let moved = binds.pad.is_moved(id);
                                    let chord = binds.pad.chord(id);
                                    grid_label(ui, padmap::label(id), cw);
                                    pad_cell(ui, chord.map(|c| if c == padmap::Y_ALONE { t!("settings.y_let_go").to_string() } else { c.spec() }), moved);
                                    ui.horizontal(|ui| {
                                        let _ = ui.button(t!("settings.change"));
                                    });
                                    ui.end_row();
                                }
                            });
                        });
                        card(ui, t!("settings.axes"), |ui| {
                            let cw = ui.available_width();
                            bind_grid(ui, "bind_axes", |ui| {
                                for a in bind::AxisAct::ALL {
                                    grid_label(ui, a.label(), cw);
                                    binding_cell(ui, binds.describe_axis(a), false);
                                    ui.horizontal(|ui| {
                                        let _ = ui.button(t!("settings.assign"));
                                    });
                                    ui.horizontal(|_ui| {});
                                    ui.end_row();
                                }
                            });
                        });
                        card(ui, t!("settings.buttons_joystick_throttle_wheel"), |ui| {
                            let cw = ui.available_width();
                            bind_grid(ui, "bind_buttons", |ui| {
                                for a in bind::ACTIONS {
                                    grid_label(ui, a.label(), cw);
                                    binding_cell(ui, binds.describe_button(a.id), false);
                                    ui.horizontal(|ui| {
                                        let _ = ui.button(t!("settings.assign"));
                                    });
                                    ui.label("");
                                    ui.end_row();
                                }
                            });
                        });
                        card(ui, t!("settings.keyboard"), |ui| {
                            let cw = ui.available_width();
                            bind_grid(ui, "bind_keys", |ui| {
                                for a in bind::ACTIONS.iter().filter(|a| a.keyboard) {
                                    grid_label(ui, a.label(), cw);
                                    let keys = binds.key_of(a).map(bind::key_name);
                                    binding_cell(ui, keys, false);
                                    ui.horizontal(|ui| {
                                        let _ = ui.button(t!("settings.change"));
                                    });
                                    ui.label("");
                                    ui.end_row();
                                }
                            });
                        });
                        card(ui, t!("settings.key_reference"), |ui| {
                            menu::controls_list(ui);
                        });
                    });
                });
            });
            out.textures_delta.clear();
        }
    }
}
