//! The autopilot's controls: engaging it, its modes and steps, flying the aircraft, the time warp, and following the flight plan and its ILS.

use crate::*;

impl Game {
    /// The flight panel's radios: NAV 1 (VOR or ILS) and the ADF tuned from
    /// the stations around, the OBS, and the altimeter setting.
    /// The autopilot flies, if engaged: its stick and throttle replace the
    /// pilot's (whose small inputs add to them; a firm one disconnects it).
    pub(crate) fn autopilot(&mut self, dt: f64, c: &mut Controls) {
        // (Scripted presses: --ap.)
        while let Some(k) = self.ap_script.iter().position(|(t, _)| self.real >= *t) {
            let (_, m) = self.ap_script.remove(k);
            match m.as_str() {
                "ap" => {
                    self.ap_toggle();
                    // (no panel popping up in clean scripted shots: --no-hud)
                    if !self.show_hud {
                        self.ap_bar_on = false;
                    }
                }
                "hdg" => self.ap_lat(autopilot::Lat::Hdg),
                "nav" => self.ap_lat(autopilot::Lat::Nav),
                "gps" => self.ap_lat(autopilot::Lat::Gps),
                "apr" => self.ap_lat(autopilot::Lat::Apr),
                "alt" => self.ap_vert(autopilot::Vert::Alt),
                "vs" => self.ap_vert(autopilot::Vert::Vs),
                "at" => self.ap.at = !self.ap.at,
                // (targets: vs=FT_PER_MIN, alt=FT)
                m if m.starts_with("vs=") => self.ap.vs = m[3..].parse::<f64>().unwrap_or(0.0) / 196.85,
                m if m.starts_with("alt=") => self.ap.alt = m[4..].parse::<f64>().unwrap_or(0.0) / 3.28084,
                _ => {}
            }
        }
        // the approach trainer flies the autopilot itself (approachfly.rs), faster than real time in the physics steps.
        if self.trainer_flying() {
            if self.mode != Mode::Fly || dt <= 0.0 || self.pause_open {
                return;
            }
            if self.crashed {
                self.approach_handover();
                self.ap_disconnect(None);
            } else if self.sim_rate() <= 1.0 {
                self.approach_drive(dt, c);
            }
            return;
        }
        if self.mode == Mode::Fly && dt > 0.0 {
            self.follow_plan();
        }
        if !self.ap.on || dt <= 0.0 || self.mode != Mode::Fly || self.pause_open {
            return;
        }
        if self.crashed {
            self.ap_disconnect(None);
            return;
        }
        // faster than real time it flies in the physics steps instead (ap_drive).
        if self.sim_rate() > 1.0 {
            return;
        }
        self.ap_drive(dt, c);
    }

    /// how many times real time the sim runs: the panel's rate while the autopilot flies, else 1.
    pub(crate) fn sim_rate(&self) -> f64 {
        if self.ap.on && !self.plane.on_ground && !self.crashed { self.warp.max(1) as f64 } else { 1.0 }
    }

    /// one step of the autopilot's flying: its controls over the pilot's.
    pub(crate) fn ap_drive(&mut self, dt: f64, c: &mut Controls) {
        if self.trainer_flying() {
            self.approach_drive(dt, c);
            return;
        }
        if !self.ap.on {
            return;
        }
        let s = autopilot::State::of(&self.plane);
        self.ap_auto_level(&s);
        let r = {
            let nav = self.radios.nav.as_ref().map(|st| autopilot::Nav { st, reading: nav::nav_reading(st, self.radios.obs, self.plane.pos), obs: self.radios.obs });
            self.ap.step(&s, &self.plane, nav.as_ref(), (c.pitch, c.roll), dt)
        };
        match r {
            Ok(o) => {
                c.pitch = o.pitch;
                c.roll = o.roll;
                if let Some(t) = o.throttle_set {
                    // The throttle keys take the power back from the autothrottle.
                    if c.throttle != 0.0 {
                        self.ap.at = false;
                    } else {
                        c.throttle_set = Some(t);
                    }
                }
            }
            Err(why) => self.ap_disconnect(Some(why)),
        }
    }

    /// sequences the plan and feeds gps.
    pub(crate) fn follow_plan(&mut self) {
        let (lat, lon, _) = geo::pos_to_lla(self.plane.pos);
        let at = (lat.to_degrees(), lon.to_degrees());
        let up = self.plane.pos.normalize();
        let gs = (self.plane.vel - up * self.plane.vel.dot(up)).length();
        if !self.plane.on_ground {
            let alt_ft = geo::pos_to_lla(self.plane.pos).2 * 3.28084;
            if let Some(i) = self.plan.sequence(at, gs, alt_ft) {
                let w = &self.plan.wps[i];
                self.status = match self.plan.target() {
                    Some(n) => match n.leg {
                        flightplan::Leg::Vectors { course } => t!("game.vectors_heading_03_0_go_direct", course),
                        _ => {
                            let cons = n.alt.map(|a| format!("  ·  {}", a.text())).unwrap_or_default();
                            t!("game.passed_next", w.ident, n.ident, cons)
                        }
                    },
                    None => t!("game.reached_end_of_the_flight_plan", w.ident),
                };
                self.status_until = self.real + 5.0;
            }
        }
        self.ap.gps_trk = self.plan.steer(at).map(|s| s.track);
        self.plan_ils();
    }

    /// on the approach of a plan with an ils, nav 1 is tuned to it, and an
    /// autopilot flying gps arms apr to take the localizer and glide slope.
    pub(crate) fn plan_ils(&mut self) {
        let Some(app) = self.plan.app.clone() else { return };
        if !app.name.starts_with(['I', 'L']) {
            return;
        }
        let on_app = self.plan.target().is_some_and(|w| matches!(w.phase, Some((flightplan::Phase::App, _))));
        if !on_app {
            return;
        }
        let rwy = navdata::approach_runway(&app.name);
        let key = format!("{} {rwy}", app.apt);
        if self.ils_auto.as_deref() == Some(key.as_str()) {
            return;
        }
        let Some(st) = nav::db().iter().find(|s| s.kind == nav::Kind::Ils && s.name == app.apt && s.ident == rwy) else { return };
        self.radios.nav = Some(st.clone());
        self.radios.obs = st.course;
        self.ils_auto = Some(key);
        let armed = self.ap.on && self.ap.lat == autopilot::Lat::Gps;
        if armed {
            let s = autopilot::State::of(&self.plane);
            self.ap.set_lat(autopilot::Lat::Apr, &s);
        }
        self.status = if armed { t!("ap.ils_tuned_apr", rwy = rwy) } else { t!("ap.ils_tuned", rwy = rwy) };
        self.status_until = self.real + 6.0;
    }

    pub(crate) fn ap_disconnect(&mut self, why: Option<autopilot::Off>) {
        use autopilot::Off;
        // (the approach trainer stops flying too: the pilot has the aircraft)
        self.approach_handover();
        self.ap.disengage();
        // time comes back to real time with the pilot's hands.
        self.warp = 1;
        self.ap_off_t = self.real;
        log::info!("autopilot off: {why:?}");
        self.status = match why {
            Some(Off::Pilot) | None => t!("game.autopilot_off").into(),
            Some(Off::Ground) => t!("game.autopilot_off_on_the_ground").into(),
            Some(Off::Stall) => t!("game.autopilot_off_stall").into(),
            Some(Off::Attitude) => t!("game.autopilot_off_unusual_attitude").into(),
        };
        self.status_until = self.real + 4.0;
    }

    /// F5: the autopilot on (holding the heading and altitude of the
    /// moment, unless modes were picked beforehand) or off.
    pub(crate) fn ap_toggle(&mut self) {
        if self.ap.on {
            self.ap_disconnect(None);
            return;
        }
        if self.plane.on_ground || self.crashed || self.spec.rocket().is_some() {
            self.status = t!("game.the_autopilot_works_in_flight").into();
            self.status_until = self.real + 3.0;
            return;
        }
        let s = autopilot::State::of(&self.plane);
        let plan_live = !self.plan.is_empty() && !self.plan.done();
        let cruise = self.plan.cruise_ft / 3.28084;
        if self.ap.alt == 0.0 {
            self.ap.sync(&s);
        }
        // with a plan and no other altitude set, it climbs on to the cruise level.
        if plan_live && cruise > s.alt + 60.0 && (self.ap.alt - s.alt).abs() < 60.0 {
            self.ap.alt = cruise;
        }
        if self.ap.lat == autopilot::Lat::Roll {
            // a flight plan is followed, else the heading of the moment is held.
            if plan_live {
                self.ap.set_lat(autopilot::Lat::Gps, &s);
            } else {
                self.ap.set_lat(autopilot::Lat::Hdg, &s);
                self.ap.hdg = s.hdg.round();
            }
        }
        if self.ap.vert == autopilot::Vert::Pitch {
            let fpm = s.vs * 196.85;
            if fpm.abs() > 300.0 {
                // climbing or descending: it carries on at that rate to the altitude set,
                // or the next thousand feet that way, rather than levelling off at once.
                self.ap.set_vert(autopilot::Vert::Vs, &s);
                self.ap.vs = (fpm / 100.0).round() * 100.0 / 196.85;
                if (self.ap.alt - s.alt) * fpm <= 0.0 || (self.ap.alt - s.alt).abs() < 30.0 {
                    let ft = s.alt * 3.28084;
                    let next = if fpm > 0.0 { (ft / 1000.0).floor() + 1.0 } else { (ft / 1000.0).ceil() - 1.0 };
                    self.ap.alt = (next * 1000.0).max(0.0) / 3.28084;
                }
            } else {
                self.ap.set_vert(autopilot::Vert::Alt, &s);
            }
        }
        self.ap.engage(&s);
        // engaging brings its panel up.
        self.ap_bar_on = true;
        self.ap_alt_seen = (self.ap.alt, self.real);
        log::info!("autopilot on: {:?} {:?}", self.ap.lat, self.ap.vert);
        self.status = t!("game.autopilot_on").into();
        self.status_until = self.real + 2.0;
    }

    /// A lateral mode button: picks it (and engages the autopilot), or, pressed again, back to HDG.
    pub(crate) fn ap_lat(&mut self, m: autopilot::Lat) {
        // (a mode picked by the pilot: the approach trainer hands over)
        self.approach_handover();
        let s = autopilot::State::of(&self.plane);
        let m = if self.ap.on && self.ap.lat == m && m != autopilot::Lat::Hdg { autopilot::Lat::Hdg } else { m };
        // (Off, nothing set yet: the heading and altitude of the moment.)
        if !self.ap.on && self.ap.alt == 0.0 {
            self.ap.sync(&s);
            // gps takes the cruise altitude.
            if m == autopilot::Lat::Gps && !self.plan.done() {
                self.ap.alt = (self.plan.cruise_ft / 100.0).round() * 100.0 / 3.28084;
            }
        }
        // NAV and APR stay armed, flying the heading bug, until NAV 1 has the course.
        if matches!(m, autopilot::Lat::Nav | autopilot::Lat::Apr) && self.radios.nav.is_none() {
            self.status = t!("game.armed_tune_nav_1_radio").into();
            self.status_until = self.real + 3.0;
        }
        // gps needs a plan.
        if m == autopilot::Lat::Gps && self.plan.done() {
            self.status = t!("game.armed_no_flight_plan_make_one").into();
            self.status_until = self.real + 3.0;
        }
        self.ap.set_lat(m, &s);
        if !self.ap.on {
            self.ap_toggle();
        }
    }

    pub(crate) fn ap_vert(&mut self, m: autopilot::Vert) {
        self.approach_handover();
        let s = autopilot::State::of(&self.plane);
        if !self.ap.on && self.ap.alt == 0.0 {
            self.ap.sync(&s);
        }
        if m == autopilot::Vert::Vs && self.ap.vert == autopilot::Vert::Vs {
            self.ap.set_vert(autopilot::Vert::Alt, &s);
        } else {
            self.ap.set_vert(m, &s);
        }
        // ALT pressed holds this altitude: the knob's altitude comes to it, so no climb starts.
        if self.ap.vert == autopilot::Vert::Alt && self.ap.on {
            self.ap.alt = self.ap.holding();
            self.ap_alt_seen = (self.ap.alt, self.real);
        }
        if !self.ap.on {
            self.ap_toggle();
        }
    }

    /// The autothrottle on or off (holding the airspeed of the moment if none is set).
    pub(crate) fn ap_at_toggle(&mut self) {
        self.approach_handover();
        self.ap.at = !self.ap.at;
        if self.ap.at && self.ap.spd <= 0.0 {
            self.ap.spd = autopilot::State::of(&self.plane).ias;
        }
    }

    /// The vertical speed the autopilot flies in VS, up or down 100 ft/min.
    pub(crate) fn ap_vs_step(&mut self, up: bool) {
        self.ap.vs = ((self.ap.vs * 196.85 / 100.0).round() * 100.0 + if up { 100.0 } else { -100.0 }).clamp(-4000.0, 4000.0) / 196.85;
    }

    /// The autothrottle's speed, up or down 5 kt.
    pub(crate) fn ap_spd_step(&mut self, up: bool) {
        self.ap.spd = ((self.ap.spd * 1.943_84).round() + if up { 5.0 } else { -5.0 }).max(40.0) / 1.943_84;
    }
}
