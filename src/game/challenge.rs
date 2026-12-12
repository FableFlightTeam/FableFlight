//! The landing challenges: starting one, leaving it, judging the touchdown, and the card that says how it went.

use crate::*;

impl Game {
    /// Starts a landing challenge: its aircraft, weather and hour, then the
    /// approach to its runway.
    pub(crate) fn start_challenge(&mut self, i: usize) {
        self.trainer = None;
        let c = &challenge::ALL[i];
        let Some((idx, _)) = c.runway() else { return };
        self.leave_challenge();
        if let Some(spec) = aircraft::by_key(c.aircraft) {
            self.set_aircraft(spec);
        }
        let kept = (self.wx.live, self.wx.real_time);
        self.wx.live = false;
        self.wx.real_time = false;
        (self.wx.wind, self.wx.wind_from, self.wx.gusts) = (c.wind_kt / 1.94384, c.wind_from(), c.gusts);
        (self.wx.clouds, self.wx.haze) = (c.clouds, c.haze);
        self.wx.rain_set = (c.rain > 0.0).then_some(c.rain);
        self.menu.hour = c.hour;
        self.set_pause_menu(false);
        self.info_open = false;
        self.challenge = Some(challenge::Active { idx: i, briefed: false, result: None, kept, career: false });
        self.start_airport(idx, Some(c.runway.to_string()), true, false);
    }

    /// Out of the challenge: the player's own weather and clock come back.
    pub(crate) fn leave_challenge(&mut self) {
        if let Some(a) = self.challenge.take() {
            (self.wx.live, self.wx.real_time) = a.kept;
        }
    }

    /// A challenge's touchdown: judged, and a passed one kept among the best.
    pub(crate) fn challenge_landed(&mut self, l: &flightlog::Landing) {
        let Some(a) = self.challenge.as_mut().filter(|a| a.briefed && a.result.is_none()) else { return };
        let c = &challenge::ALL[a.idx];
        let mut r = challenge::judge(c, l);
        let mut xp = 0;
        if r.fail.is_none() {
            let first = self.challenge_records.top(c.id).is_none();
            r.best = self.challenge_records.add(c.id, challenge::Record { score: r.score, date: flightlog::now_unix(), aircraft: self.spec.name.into() });
            // flown from the career, it counts there too.
            if a.career {
                let top = self.career.challenges.entry(c.id.to_string()).or_insert(0);
                *top = (*top).max(r.score);
                self.career.save();
            }
            if self.logbook_saves {
                self.challenge_records.save();
            }
            xp = r.score as u64 * 3 + if first { 250 } else if r.best { 100 } else { 0 };
        }
        let name = c.name();
        a.result = Some(r);
        if xp > 0 {
            self.award(&format!("{}: {name}", tr_en("Challenge")), xp);
            self.sweep_badges();
        }
    }

    /// How the challenge went, over the view: the score, why it failed, the
    /// touchdown, and try again / all the challenges / fly on.
    pub(crate) fn challenge_card(&mut self, ctx: &egui::Context, act: &mut Option<PauseAct>) {
        use egui::{Align2, Color32, RichText};
        use menu::{ACCENT, DIM, TEXT};
        let Some(a) = &self.challenge else { return };
        let Some(r) = a.result.clone() else { return };
        let (idx, c) = (a.idx, &challenge::ALL[a.idx]);
        let top = self.challenge_records.top(c.id);
        let mut close = false;
        let mut list = false;
        let y = if self.hud_on() { flightui::HEADING_TOP + flightui::HEADING_H + 10.0 } else { 40.0 };
        egui::Area::new(egui::Id::unique("challenge_card")).order(egui::Order::Foreground).anchor(Align2::CENTER_TOP, [0.0, y]).show(ctx, |ui| {
            menu::panel().inner_margin(24.0).show(ui, |ui| {
                ui.set_width(460.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t!("challenge.challenges").to_uppercase()).font(menu::semibold(12.5)).color(ACCENT));
                    ui.label(RichText::new(c.name()).font(menu::caption()).color(DIM));
                });
                match r.fail {
                    None => {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(r.score.to_string()).font(menu::bold(52.0)).color(ACCENT));
                            ui.vertical(|ui| {
                                ui.add_space(8.0);
                                ui.label(RichText::new(t!("challenge.passed")).font(menu::bold(24.0)).color(Color32::WHITE));
                                if r.best {
                                    widgets::chip_ui(ui, &t!("challenge.new_best").to_uppercase(), ACCENT);
                                } else {
                                    ui.label(RichText::new("/ 100").font(menu::label()).color(DIM));
                                }
                            });
                        });
                    }
                    Some(f) => {
                        ui.label(RichText::new(t!("challenge.failed")).font(menu::bold(30.0)).color(menu::BAD));
                        ui.label(RichText::new(f.text()).font(menu::label()).color(TEXT));
                    }
                }
                ui.add_space(6.0);
                if let Some(l) = &r.landing {
                    ui.label(RichText::new(l.summary()).font(menu::body()).color(TEXT));
                }
                if let Some(d) = r.from_aim {
                    let side = if d >= 0.0 { t!("challenge.long") } else { t!("challenge.short") };
                    ui.label(RichText::new(t!("challenge.from_aim", m = format!("{:.0}", d.abs()), side = side)).font(menu::body()).color(TEXT));
                }
                if let Some(b) = top.filter(|_| !r.best) {
                    ui.label(RichText::new(t!("challenge.best", n = b)).font(menu::caption()).color(DIM));
                }
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    if widgets::action(ui, t!("challenge.try_again"), true, true, 150.0, 38.0).clicked() {
                        *act = Some(PauseAct::Challenge(idx));
                    }
                    if widgets::action(ui, t!("challenge.challenges"), false, true, 170.0, 38.0).clicked() {
                        list = true;
                    }
                    if widgets::action(ui, t!("challenge.fly_on"), false, true, 110.0, 38.0).clicked() {
                        close = true;
                    }
                });
            });
        });
        if close {
            self.leave_challenge();
        }
        if list {
            // the challenges are among the activities, on the menu, not in the flight.
            self.leave_challenge();
            self.to_globe();
            self.menu.screen = menu::Screen::Activities;
            self.activity_tab = 1;
            self.pad_home = true;
        }
    }
}
