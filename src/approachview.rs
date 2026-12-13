//! What the approach trainer draws over the flight: the procedure's fixes
//! as gates in the world, at their positions and published altitudes, with
//! the path between them (the missed approach and its hold dashed), and a
//! strip of the plate's profile view, live: the fixes along the distance to
//! the threshold with their altitude restrictions written the plate's way,
//! the glidepath, the minimums, the missed approach point, and where the
//! aircraft is and has been.
//!
//! The shapes are worked out by pure functions ([`gates`], [`path_points`],
//! [`strip`]) from the plan (approachplan.rs) and the flight's progress
//! (approachfly.rs); the drawing only projects and paints them. Both are
//! toggled by the trainer's settings (`Prefs::gates`, `Prefs::profile`) and
//! the F9 key, so a picture can be had without them.

use crate::approachfly::{Minimums, MinimumsKind, MinimumsSource, Phase, Progress};
use crate::approachplan::{AltRule, ApproachPlan, Segment, Shape};
use crate::{geo, menu};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Stroke};
use glam::{DVec3, Mat4};

const FT: f64 = 0.3048;

/// A restriction the way a coded procedure writes it: 1800A at or above, 5000B at or below, 7000 at.
pub fn alt_label(r: AltRule) -> String {
    match r {
        AltRule::At(a) => format!("{a:.0}"),
        AltRule::AtOrAbove(a) => format!("{a:.0}A"),
        AltRule::AtOrBelow(a) => format!("{a:.0}B"),
        AltRule::Between { above, below } => format!("{below:.0}B {above:.0}A"),
    }
}

/// The altitude drawn at each leg's end (ft): its published restriction, the glidepath on
/// the final, else the one before it carried on (the next one, for the first legs).
pub fn leg_alts(plan: &ApproachPlan) -> Vec<f64> {
    let n = plan.legs.len();
    let mut out: Vec<Option<f64>> = vec![None; n];
    let faf = plan.final_app.faf.unwrap_or(usize::MAX);
    let map = plan.final_app.map.unwrap_or(usize::MAX);
    for (i, l) in plan.legs.iter().enumerate() {
        out[i] = l.alt.map(|a| a.rule.target());
        if out[i].is_none() && i > faf && i <= map {
            if let Some(g) = plan.final_app.glidepath {
                out[i] = Some(g.alt_at(l.along_end_nm));
            }
        }
    }
    // the missed approach starts at the minimums or the runway's height, not at the last fix's altitude.
    let thr = plan.final_app.runway.as_ref().map(|r| r.elev_ft);
    let first = out.iter().flatten().next().copied().or(thr).unwrap_or(0.0);
    let mut last = first;
    for o in out.iter_mut() {
        last = o.unwrap_or(last);
        *o = Some(last);
    }
    out.into_iter().map(|o| o.unwrap_or(first)).collect()
}

/// One fix drawn in the world.
#[derive(Clone, Debug, PartialEq)]
pub struct Gate {
    pub leg: usize,
    pub fix: String,
    /// degrees
    pub pos: (f64, f64),
    pub alt_ft: f64,
    /// "AXMUL 1800A"
    pub label: String,
    /// the true course into it
    pub course: f64,
    pub missed: bool,
    /// the fix being flown to
    pub next: bool,
    /// named on screen (only the next few are)
    pub labelled: bool,
}

/// The fixes ahead, from the one being flown to; the first `labelled` of them named.
pub fn gates(plan: &ApproachPlan, prog: &Progress, labelled: usize) -> Vec<Gate> {
    let alts = leg_alts(plan);
    let mut out: Vec<Gate> = Vec::new();
    // in the missed approach only its fixes are ahead; on the approach both.
    let from = prog.leg.min(plan.legs.len());
    for (i, l) in plan.legs.iter().enumerate().skip(from) {
        let (Some(fix), Some(pos)) = (&l.fix, l.fix_pos) else { continue };
        if out.iter().any(|g| g.fix == *fix) {
            continue;
        }
        let course = l.path.len().checked_sub(2).map(|k| bearing(l.path[k], l.path[k + 1])).or(l.course_true).unwrap_or(0.0);
        let label = match l.alt.filter(|a| a.charted) {
            Some(a) => format!("{fix} {}", alt_label(a.rule)),
            None => fix.clone(),
        };
        out.push(Gate { leg: i, fix: fix.clone(), pos, alt_ft: alts[i], label, course, missed: matches!(l.segment, Segment::Missed | Segment::Hold), next: out.is_empty(), labelled: out.len() < labelled });
    }
    out
}

fn bearing(a: (f64, f64), b: (f64, f64)) -> f64 {
    let k = a.0.to_radians().cos();
    let (dx, dy) = ((b.1 - a.1) * k, b.0 - a.0);
    dx.atan2(dy).to_degrees().rem_euclid(360.0)
}

/// The path ahead as (lat, lon, ft) runs of points: the approach, then the missed approach and the hold.
pub fn path_points(plan: &ApproachPlan, from_leg: usize) -> Vec<(bool, Vec<(f64, f64, f64)>)> {
    let alts = leg_alts(plan);
    let mut runs: Vec<(bool, Vec<(f64, f64, f64)>)> = Vec::new();
    for (i, l) in plan.legs.iter().enumerate().skip(from_leg) {
        let missed = matches!(l.segment, Segment::Missed | Segment::Hold);
        let a0 = if i > 0 { alts[i - 1] } else { alts[i] };
        let a1 = alts[i];
        let pts: Vec<(f64, f64)> = match &l.shape {
            Shape::Hold(h) => h.racetrack(plan.options.ground_speed_kt),
            _ => l.path.clone(),
        };
        if pts.len() < 2 {
            continue;
        }
        let n = pts.len() - 1;
        let hold = matches!(l.shape, Shape::Hold(_));
        let on_path = plan.final_app.glidepath.filter(|_| l.segment == Segment::Final);
        let run: Vec<(f64, f64, f64)> = pts
            .iter()
            .enumerate()
            .map(|(k, p)| {
                let f = k as f64 / n as f64;
                let alt = match on_path {
                    Some(g) => g.alt_at(l.along_start_nm + f * (l.along_end_nm - l.along_start_nm)),
                    None if hold => a1,
                    None => a0 + (a1 - a0) * f,
                };
                (p.0, p.1, alt)
            })
            .collect();
        match runs.last_mut() {
            Some(r) if r.0 == missed && !hold => r.1.extend(run),
            _ => runs.push((missed, run)),
        }
    }
    runs
}

// ---------------------------------------------------------------- the profile strip

/// How a line in the strip is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ink {
    /// the published altitudes, segment by segment
    Steps,
    Glidepath,
    Missed,
    Trail,
    Minimums,
}

/// A fix in the strip: where, its name, and its restriction.
#[derive(Clone, Debug, PartialEq)]
pub struct StripFix {
    pub x: f32,
    pub name: String,
    pub rule: Option<AltRule>,
    /// the restriction's altitudes on the strip: (y of its number, y of the bound line)
    pub y: f32,
    pub missed: bool,
}

/// The profile view, in pixels of a `w` by `h` box (y down).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StripView {
    pub lines: Vec<(Ink, Vec<Pos2>)>,
    pub fixes: Vec<StripFix>,
    /// the minimums' line and its label
    pub minimums: Option<(f32, f32, f32, String)>,
    pub map_x: Option<f32>,
    /// the threshold: x and y
    pub threshold: Option<Pos2>,
    pub aircraft: Option<Pos2>,
    /// distance marks along the foot: x and nm to the threshold
    pub ticks: Vec<(f32, f64)>,
    /// the strip's scale: along nm from and to, feet from and to, and the box
    pub frame: [f64; 6],
    /// points marked on it (the debrief's busts): where, and serious or not
    pub marks: Vec<(Pos2, bool)>,
}

impl StripView {
    /// Where a point (along nm, ft) sits on the strip.
    pub fn at(&self, along: f64, ft: f64) -> Pos2 {
        let [a0, a1, lo, hi, w, h] = self.frame;
        let (top, foot, left, right) = (16.0, 18.0, 6.0, 6.0);
        pos2((left + (along.clamp(a0, a1) - a0) / (a1 - a0) * (w - left - right)) as f32, (top + (hi - ft.clamp(lo, hi)) / (hi - lo) * (h - top - foot)) as f32)
    }
}

/// The plate's profile view of a plan: fixes along the distance (the threshold
/// to the right), the published altitudes, the glidepath, the minimums and the
/// missed approach; the aircraft at `now` (along nm, ft) and its `trail`.
pub fn strip(plan: &ApproachPlan, now: Option<(f64, f64)>, trail: &[(f64, f64)], m: &Minimums, w: f32, h: f32) -> StripView {
    let mut v = StripView::default();
    let legs = &plan.legs;
    if legs.is_empty() {
        return v;
    }
    let alts = leg_alts(plan);
    let fa = &plan.final_app;
    let thr_along = fa.threshold_along_nm;
    let map_along = fa.map.map(|i| legs[i].along_end_nm);
    // from the first fix to the end of the missed approach, not round its hold.
    let a0 = legs[0].along_end_nm.min(legs[0].along_start_nm) - 0.6;
    let end = legs.iter().filter(|l| l.segment != Segment::Hold).map(|l| l.along_end_nm).fold(a0 + 1.0, f64::max);
    let a1 = end + 0.6;
    let thr_ft = fa.runway.as_ref().map(|r| r.elev_ft);
    let lo = thr_ft.unwrap_or_else(|| alts.iter().copied().fold(f64::MAX, f64::min)).min(m.ft) - 150.0;
    let hi_data = alts.iter().copied().chain(now.map(|n| n.1)).fold(lo + 500.0, f64::max);
    let hi = hi_data + (hi_data - lo) * 0.25;
    // room for the names along the foot and the numbers over the top.
    let (top, foot, left, right) = (16.0f32, 18.0f32, 6.0f32, 6.0f32);
    v.frame = [a0, a1, lo, hi, w as f64, h as f64];
    let x = |a: f64| left + ((a.clamp(a0, a1) - a0) / (a1 - a0)) as f32 * (w - left - right);
    let y = |ft: f64| top + ((hi - ft.clamp(lo, hi)) / (hi - lo)) as f32 * (h - top - foot);
    // the published altitudes: level at each segment's altitude to its fix (the plate's steps).
    let mut steps: Vec<Pos2> = Vec::new();
    let mut missed: Vec<Pos2> = Vec::new();
    for (i, l) in legs.iter().enumerate() {
        if l.segment == Segment::Hold {
            continue;
        }
        let along = plan.fix_along_nm(i).unwrap_or(l.along_end_nm);
        let is_missed = l.segment == Segment::Missed;
        if is_missed {
            if missed.is_empty() {
                let start = map_along.unwrap_or(l.along_start_nm);
                missed.push(pos2(x(start), y(m.ft)));
            }
            missed.push(pos2(x(along), y(alts[i])));
        } else if l.segment != Segment::Final || fa.glidepath.is_none() {
            let prev = steps.last().copied();
            if let Some(p) = prev {
                steps.push(pos2(x(along), p.y));
            }
            steps.push(pos2(x(along), y(alts[i])));
        }
        if let Some(f) = &l.fix {
            if !f.starts_with("RW") && !v.fixes.iter().any(|g| g.name == *f && g.missed == is_missed) {
                v.fixes.push(StripFix { x: x(along), name: f.clone(), rule: l.alt.filter(|a| a.charted).map(|a| a.rule), y: y(alts[i]), missed: is_missed });
            }
        }
    }
    if steps.len() >= 2 {
        v.lines.push((Ink::Steps, steps));
    }
    if let (Some(g), Some(f)) = (fa.glidepath, fa.faf) {
        let (s, e) = (legs[f].along_end_nm, thr_along.unwrap_or(g.anchor_along_nm));
        let pts = (0..=12).map(|k| s + (e - s) * k as f64 / 12.0).map(|a| pos2(x(a), y(g.alt_at(a)))).collect();
        v.lines.push((Ink::Glidepath, pts));
    }
    if missed.len() >= 2 {
        v.lines.push((Ink::Missed, missed));
    }
    if let (Some(f), Some(mp)) = (fa.faf, map_along) {
        let kind = match m.kind {
            MinimumsKind::Decision => "DA",
            MinimumsKind::Descent => "MDA",
        };
        let mut label = format!("{kind} {:.0}", m.ft);
        if m.source == MinimumsSource::TrainerDefault {
            label = crate::i18n::t!("trainer.strip_default", label);
        }
        v.minimums = Some((y(m.ft), x(legs[f].along_end_nm), x(mp), label));
        v.lines.push((Ink::Minimums, vec![pos2(x(legs[f].along_end_nm), y(m.ft)), pos2(x(mp), y(m.ft))]));
    }
    v.map_x = map_along.map(x);
    v.threshold = thr_along.zip(thr_ft).map(|(a, e)| pos2(x(a), y(e)));
    if trail.len() >= 2 {
        v.lines.push((Ink::Trail, trail.iter().map(|(a, f)| pos2(x(*a), y(*f))).collect()));
    }
    v.aircraft = now.map(|(a, f)| pos2(x(a), y(f)));
    if let Some(t) = thr_along {
        let mut d = ((t - a0) / 5.0).floor() * 5.0;
        while d >= 0.0 {
            v.ticks.push((x(t - d), d));
            d -= 5.0;
        }
    }
    v
}

/// The aircraft's trail along the procedure: (along nm, ft), a point a second.
#[derive(Default)]
pub struct Trail {
    pub pts: Vec<(f64, f64)>,
    last_t: f64,
}

impl Trail {
    pub fn clear(&mut self) {
        *self = Trail::default();
    }

    pub fn note(&mut self, t: f64, along: f64, ft: f64) {
        if t < self.last_t {
            self.clear();
        }
        if self.pts.is_empty() || t - self.last_t >= 1.0 {
            self.pts.push((along, ft));
            self.last_t = t;
            if self.pts.len() > 3600 {
                self.pts.drain(..600);
            }
        }
    }
}

// ---------------------------------------------------------------- drawing

/// The colours: the fix flown to in the accent, the rest in nav blue, the missed approach lighter and dashed.
const NEXT: Color32 = menu::ACCENT;
const AHEAD: Color32 = menu::LINK;

fn shade(c: Color32, a: f32) -> Color32 {
    c.gamma_multiply(a)
}

/// Draws the gates and the path in the world (`vp` and `cam` the 3D view's).
pub fn draw_world(ctx: &egui::Context, vp: Mat4, cam: DVec3, plan: &ApproachPlan, prog: &Progress) {
    let screen = ctx.content_rect();
    let painter = ctx.layer_painter(egui::LayerId::background());
    let project = |p: DVec3| -> Option<Pos2> {
        let c = vp * (p - cam).as_vec3().extend(1.0);
        if c.w < 1.0 {
            return None;
        }
        Some(pos2(screen.left() + (c.x / c.w * 0.5 + 0.5) * screen.width(), screen.top() + (0.5 - c.y / c.w * 0.5) * screen.height()))
    };
    let world = |lat: f64, lon: f64, ft: f64| geo::lla_to_pos(lat.to_radians(), lon.to_radians(), ft * FT);
    // the path: thin, a run of segments wherever both ends are in front.
    let from = prog.leg.min(plan.legs.len().saturating_sub(1));
    let in_missed = matches!(prog.phase, Phase::GoAround | Phase::Missed | Phase::Holding);
    for (missed, run) in path_points(plan, from) {
        if in_missed && !missed {
            continue;
        }
        let col = if missed { shade(Color32::WHITE, 0.55) } else { shade(AHEAD, 0.8) };
        let pts: Vec<Option<Pos2>> = run.iter().map(|p| project(world(p.0, p.1, p.2))).collect();
        for w in pts.windows(2) {
            if let [Some(a), Some(b)] = w {
                if !screen.expand(400.0).contains(*a) && !screen.expand(400.0).contains(*b) {
                    continue;
                }
                if missed {
                    painter.extend(egui::Shape::dashed_line(&[*a, *b], Stroke::new(1.5, col), 9.0, 7.0));
                } else {
                    painter.line_segment([*a, *b], Stroke::new(2.0, col));
                }
            }
        }
    }
    // the gates: laid out nearest first, so a far label never sits on a nearer gate,
    // then drawn far ones first.
    let mut gs = gates(plan, prog, 3);
    gs.retain(|g| !in_missed || g.missed);
    let mut placed: Vec<(&Gate, [Pos2; 4], Option<(Pos2, f32)>)> = Vec::new();
    let mut taken: Vec<Rect> = Vec::new();
    for g in &gs {
        let centre = world(g.pos.0, g.pos.1, g.alt_ft);
        let d = (centre - cam).length();
        if d > 60_000.0 {
            continue;
        }
        let (e, n, u) = geo::enu(centre);
        let c = g.course.to_radians();
        let right = e * c.cos() - n * c.sin();
        let (hw, hh) = (90.0 + d * 0.008, 45.0 + d * 0.004);
        let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(x, y)| project(centre + right * (x * hw) + u * (y * hh)));
        let [Some(a), Some(b), Some(cc), Some(dd)] = corners else { continue };
        let bx = Rect::from_points(&[a, b, cc, dd]);
        let size = if g.next { 14.0 } else { 12.5 };
        let at = pos2((cc.x + dd.x) * 0.5, cc.y.min(dd.y) - 6.0);
        // about the label's size: a semibold character is near 0.55 of its height wide.
        let lr = Rect::from_min_max(pos2(at.x - g.label.len() as f32 * size * 0.29, at.y - size * 1.2), pos2(at.x + g.label.len() as f32 * size * 0.29, at.y));
        let label = (g.labelled && screen.contains(at) && !taken.iter().any(|t| t.intersects(lr))).then_some((at, size));
        taken.push(bx);
        if label.is_some() {
            taken.push(lr);
        }
        placed.push((g, [a, b, cc, dd], label));
    }
    for (g, [a, b, cc, dd], label) in placed.into_iter().rev() {
        let col = if g.next { NEXT } else if g.missed { shade(Color32::WHITE, 0.7) } else { AHEAD };
        let width = if g.next { 2.2 } else { 1.4 };
        if g.missed {
            painter.extend(egui::Shape::dashed_line(&[a, b, cc, dd, a], Stroke::new(width, col), 8.0, 6.0));
        } else {
            painter.add(egui::Shape::closed_line(vec![a, b, cc, dd], Stroke::new(width, col)));
        }
        if let Some((at, size)) = label {
            let font = menu::semibold(size);
            painter.text(at + vec2(1.0, 1.0), Align2::CENTER_BOTTOM, &g.label, font.clone(), Color32::from_black_alpha(210));
            painter.text(at, Align2::CENTER_BOTTOM, &g.label, font, col);
        }
    }
}

/// Draws the profile strip in `r`.
pub fn draw_strip(p: &egui::Painter, r: Rect, v: &StripView) {
    let at = |q: Pos2| r.min + q.to_vec2();
    let dim = menu::DIM;
    for (ink, pts) in &v.lines {
        let pts: Vec<Pos2> = pts.iter().map(|q| at(*q)).collect();
        match ink {
            Ink::Steps => {
                p.add(egui::Shape::line(pts, Stroke::new(1.6, menu::TEXT)));
            }
            Ink::Glidepath => {
                p.add(egui::Shape::line(pts, Stroke::new(1.6, AHEAD)));
            }
            Ink::Missed => p.extend(egui::Shape::dashed_line(&pts, Stroke::new(1.3, shade(Color32::WHITE, 0.6)), 5.0, 4.0)),
            Ink::Minimums => p.extend(egui::Shape::dashed_line(&pts, Stroke::new(1.3, NEXT), 4.0, 3.0)),
            Ink::Trail => {
                p.add(egui::Shape::line(pts, Stroke::new(1.4, shade(NEXT, 0.6))));
            }
        }
    }
    for (q, serious) in &v.marks {
        let c = if *serious { menu::BAD } else { menu::ACCENT };
        p.circle_stroke(at(*q), 5.0, Stroke::new(2.0, c));
    }
    // the ground line and the runway.
    if let Some(t) = v.threshold {
        let t = at(t);
        p.line_segment([t - vec2(4.0, 0.0), t + vec2(22.0, 0.0)], Stroke::new(4.0, Color32::from_gray(200)));
    }
    if let Some(mx) = v.map_x {
        let x = r.left() + mx;
        p.line_segment([pos2(x, r.top() + 13.0), pos2(x, r.bottom() - 16.0)], Stroke::new(1.0, shade(Color32::WHITE, 0.25)));
        p.text(pos2(x, r.top() + 1.0), Align2::CENTER_TOP, "MAP", menu::semibold(10.0), dim);
    }
    if let Some((y, x0, _, label)) = &v.minimums {
        // before the line's start, where the profile is still high and the names are clear.
        p.text(pos2(r.left() + x0 - 4.0, r.top() + y), Align2::RIGHT_CENTER, label, menu::semibold(10.5), NEXT);
    }
    // each fix: a tick, its name along the foot, its restriction the plate's way
    // (a line under: at or above; over: at or below; both: at).
    let mut names: Vec<Rect> = Vec::new();
    let mut nums: Vec<Rect> = Vec::new();
    for f in &v.fixes {
        let x = r.left() + f.x;
        let col = if f.missed { dim } else { menu::TEXT };
        p.line_segment([pos2(x, r.top() + f.y - 3.0), pos2(x, r.bottom() - 16.0)], Stroke::new(1.0, shade(Color32::WHITE, 0.12)));
        let g = p.layout_no_wrap(f.name.clone(), menu::medium(10.5), col);
        // kept inside the strip: the first and last names are pushed in from the edges.
        let mut nr = Rect::from_center_size(pos2(x, r.bottom() - 7.0), g.size());
        nr = nr.translate(vec2((r.left() + 2.0 - nr.left()).max(0.0) + (r.right() - 2.0 - nr.right()).min(0.0), 0.0));
        if !names.iter().any(|o| o.expand(2.0).intersects(nr)) {
            p.galley(nr.min, g, col);
            names.push(nr);
        }
        let Some(rule) = f.rule else { continue };
        let txts: Vec<(String, bool, bool)> = match rule {
            AltRule::At(a) => vec![(format!("{a:.0}"), true, true)],
            AltRule::AtOrAbove(a) => vec![(format!("{a:.0}"), false, true)],
            AltRule::AtOrBelow(a) => vec![(format!("{a:.0}"), true, false)],
            AltRule::Between { above, below } => vec![(format!("{below:.0}"), true, false), (format!("{above:.0}"), false, true)],
        };
        let mut y = r.top() + f.y - 4.0;
        for (t, over, under) in txts.into_iter().rev() {
            let g = p.layout_no_wrap(t, menu::semibold(10.5), col);
            let br = Rect::from_center_size(pos2(x, y - g.size().y * 0.5), g.size());
            if nums.iter().any(|o| o.expand(1.0).intersects(br)) || !r.expand(2.0).contains_rect(br) {
                break;
            }
            nums.push(br);
            let s = Stroke::new(1.0, col);
            if over {
                p.hline(br.x_range(), br.top(), s);
            }
            if under {
                p.hline(br.x_range(), br.bottom(), s);
            }
            p.galley(br.min, g, col);
            y = br.top() - 2.0;
        }
    }
    // a tick every 5 nm from the threshold.
    for (x, _) in &v.ticks {
        let x = r.left() + x;
        p.line_segment([pos2(x, r.bottom() - 16.0), pos2(x, r.bottom() - 12.0)], Stroke::new(1.0, dim));
    }
    if let Some(a) = v.aircraft {
        let c = at(a);
        let tri = vec![c + vec2(6.0, 0.0), c + vec2(-5.0, -4.5), c + vec2(-5.0, 4.5)];
        p.add(egui::Shape::convex_polygon(tri, NEXT, Stroke::new(1.0, Color32::BLACK)));
    }
}

impl crate::Game {
    /// F9: the gates and the profile strip both off, or both on.
    pub(crate) fn trainer_guides_toggle(&mut self) {
        let p = &mut self.trainer_ui.prefs;
        let on = !(p.gates || p.profile);
        (p.gates, p.profile) = (on, on);
    }

    /// Notes where the trainer flight is, for the strip's trail.
    pub(crate) fn trainer_trail(&mut self) {
        let Some(ses) = self.trainer.as_ref() else { return };
        if !ses.active {
            return;
        }
        let p = ses.flyer.progress();
        let ft = geo::pos_to_lla(self.plane.pos).2 / FT;
        self.trainer_ui.strip.note(ses.flyer.time(), p.along_nm, ft);
    }

    /// The trainer's overlays over the flight: the gates in the world, the profile strip and the plate.
    pub(crate) fn trainer_overlays(&mut self, ctx: &egui::Context) {
        let Some(ses) = self.trainer.as_ref() else { return };
        if self.loading.is_some() || self.pause_open {
            return;
        }
        let prog = ses.flyer.progress();
        if std::mem::take(&mut self.trainer_ui.open_plate) {
            self.plate_open_chosen();
        }
        let Some(ses) = self.trainer.as_ref() else { return };
        if self.trainer_ui.prefs.gates {
            if let Some((vp, cam)) = self.live_view {
                draw_world(ctx, vp, cam, &ses.flyer.plan, &prog);
            }
        }
        let mut below = 12.0;
        if self.trainer_ui.prefs.profile {
            let screen = ctx.content_rect();
            let w = (screen.width() * 0.32).clamp(320.0, 480.0);
            let h = (w * 0.34).clamp(116.0, 150.0);
            let top = crate::flightui::shown(ctx, "systems", egui::Order::Middle).map_or(12.0, |r| r.bottom() + 10.0);
            let ft = geo::pos_to_lla(self.plane.pos).2 / FT;
            let now = (ses.active || ses.flyer.phase() != Phase::Done).then_some((prog.along_nm, ft));
            let v = strip(&ses.flyer.plan, now, &self.trainer_ui.strip.pts, &ses.flyer.minimums, w - 16.0, h - 30.0);
            let title = format!("{} · {}", ses.flyer.plan.title, ses.flyer.plan.airport);
            egui::Area::new(egui::Id::unique("trainer_strip")).anchor(Align2::LEFT_TOP, [14.0, top]).interactable(false).show(ctx, |ui| {
                crate::flightui::panel(ui, crate::flightui::glass().inner_margin(egui::Margin::same(8)), |ui| {
                    ui.set_width(w - 16.0);
                    let tg = menu::one_line(ui.painter(), &title, menu::semibold(12.0), crate::flightui::SOFT, w - 16.0);
                    let (tr, _) = ui.allocate_exact_size(vec2(w - 16.0, 14.0), egui::Sense::hover());
                    ui.painter().galley(tr.min, tg, crate::flightui::SOFT);
                    let (r, _) = ui.allocate_exact_size(vec2(w - 16.0, h - 30.0), egui::Sense::hover());
                    draw_strip(ui.painter(), r, &v);
                });
            });
            below = top + h + 10.0;
        }
        let screen = ctx.content_rect();
        self.plate_panel(ctx, egui::Rect::from_min_max(pos2(14.0, below), pos2(screen.width() * 0.46, screen.bottom() - 16.0)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::approachfly::{minimums_for, Phase};
    use crate::approachplan::{self, Window};

    fn prog(plan: &ApproachPlan, leg: usize, phase: Phase) -> Progress {
        let along = plan.legs[leg].along_start_nm;
        Progress { phase, leg, segment: plan.legs[leg].segment, fix: plan.legs[leg].fix.clone(), to_fix_nm: None, along_nm: along, cross_nm: 0.0, window: Window::default(), target_ft: 0.0, target_kt: 0.0, path_ft: None, minimums: minimums_for(plan, None), hold_circuits: 0, want_trk: None, turn: None, want_flaps: 0, want_gear: false, speed_kt: 0.0, hand: false }
    }

    fn leg_of(plan: &ApproachPlan, fix: &str) -> usize {
        plan.legs.iter().position(|l| l.fix.as_deref() == Some(fix)).unwrap()
    }

    #[test]
    fn labels() {
        assert_eq!(alt_label(AltRule::AtOrAbove(1800.0)), "1800A");
        assert_eq!(alt_label(AltRule::AtOrBelow(5000.0)), "5000B");
        assert_eq!(alt_label(AltRule::At(7000.0)), "7000");
        assert_eq!(alt_label(AltRule::Between { above: 3000.0, below: 5000.0 }), "5000B 3000A");
    }

    /// KSFO ILS 28R from ARCHI: the gates ahead, the next three named, at the plate's altitudes.
    #[test]
    fn gate_selection() {
        let plan = approachplan::build("KSFO", "I28R", Some("ARCHI")).unwrap();
        let g = gates(&plan, &prog(&plan, 0, Phase::Inbound), 3);
        let names: Vec<&str> = g.iter().map(|g| g.fix.as_str()).collect();
        assert_eq!(names, ["ARCHI", "ZILED", "GIRRR", "DUMBA", "CEPIN", "AXMUL", "RW28R", "VIKYU"]);
        let labels: Vec<&str> = g.iter().filter(|g| g.labelled).map(|g| g.label.as_str()).collect();
        assert_eq!(labels, ["ARCHI 7000", "ZILED 6000A", "GIRRR 5000A"]);
        assert!(g[0].next && g.iter().skip(1).all(|g| !g.next));
        let axmul = g.iter().find(|g| g.fix == "AXMUL").unwrap();
        assert_eq!((axmul.label.as_str(), axmul.alt_ft, axmul.missed), ("AXMUL 1800A", 1800.0, false));
        // the gate faces the final course (284 magnetic, 298 true with 14 east).
        assert!((axmul.course - 298.0).abs() < 3.0, "{}", axmul.course);
        let vik = g.iter().find(|g| g.fix == "VIKYU").unwrap();
        assert!(vik.missed && vik.alt_ft == 3000.0);
        // further on: the fixes passed are gone, the labels move on.
        let g = gates(&plan, &prog(&plan, leg_of(&plan, "AXMUL"), Phase::Final), 3);
        assert_eq!(g.iter().filter(|g| g.labelled).map(|g| g.fix.as_str()).collect::<Vec<_>>(), ["AXMUL", "RW28R", "VIKYU"]);
        // in the missed approach only its fix.
        let m = plan.missed_start.unwrap();
        let g = gates(&plan, &prog(&plan, m, Phase::Missed), 3);
        assert!(g.iter().all(|g| g.missed) && g[0].fix == "VIKYU", "{g:?}");
    }

    /// KMRY RNAV (GPS) Y 28L from SNS: the step-downs drawn at their altitudes, the hold at HIXAR and SNS.
    #[test]
    fn path_and_holds() {
        let plan = approachplan::build("KMRY", "R28LY", Some("SNS")).unwrap();
        let runs = path_points(&plan, 0);
        assert!(runs.iter().any(|r| r.0) && runs.iter().any(|r| !r.0));
        // every point at or between the plan's altitudes.
        let alts = leg_alts(&plan);
        let (lo, hi) = alts.iter().fold((f64::MAX, f64::MIN), |a, b| (a.0.min(*b), a.1.max(*b)));
        for (_, r) in &runs {
            for p in r {
                assert!(p.2 >= lo - 1.0 && p.2 <= hi + 1.0, "{p:?}");
            }
        }
        let g = gates(&plan, &prog(&plan, 0, Phase::Inbound), 3);
        for (f, a) in [("HUGON", 3200.0), ("INICU", 1740.0), ("IGEYO", 4100.0)] {
            assert_eq!(g.iter().find(|x| x.fix == f).map(|x| x.alt_ft), Some(a), "{f}");
        }
        assert!(g.iter().find(|x| x.fix == "IGEYO").unwrap().label.ends_with("4100A"));
    }

    /// The strip: fixes in order to the threshold at the right, the bounds the plate's way,
    /// the glidepath down to the runway, the minimums between the FAF and the MAP, the
    /// missed approach after it, and the aircraft where it is.
    #[test]
    fn strip_geometry() {
        let plan = approachplan::build("KSFO", "I28R", Some("ARCHI")).unwrap();
        let m = minimums_for(&plan, None);
        let (w, h) = (440.0, 120.0);
        let along = plan.fix_along_nm(leg_of(&plan, "CEPIN")).unwrap();
        let trail = [(along - 2.0, 3500.0), (along - 1.0, 3200.0), (along, 3000.0)];
        let v = strip(&plan, Some((along, 3000.0)), &trail, &m, w, h);
        let inside = |p: Pos2| p.x >= 0.0 && p.x <= w && p.y >= 0.0 && p.y <= h;
        for (_, l) in &v.lines {
            assert!(l.iter().all(|p| inside(*p)), "{l:?}");
        }
        let xs: Vec<(&str, f32)> = v.fixes.iter().filter(|f| !f.missed).map(|f| (f.name.as_str(), f.x)).collect();
        assert_eq!(xs.iter().map(|x| x.0).collect::<Vec<_>>(), ["ARCHI", "ZILED", "GIRRR", "DUMBA", "CEPIN", "AXMUL"]);
        assert!(xs.windows(2).all(|p| p[0].1 < p[1].1), "in order towards the runway: {xs:?}");
        let thr = v.threshold.unwrap();
        assert!(xs.last().unwrap().1 < thr.x && v.map_x.unwrap() <= thr.x + 1.0);
        // higher altitudes higher up.
        let fy = |n: &str| v.fixes.iter().find(|f| f.name == n).unwrap().y;
        assert!(fy("ARCHI") < fy("CEPIN") && fy("CEPIN") < fy("AXMUL") && fy("AXMUL") < thr.y);
        assert_eq!(v.fixes.iter().find(|f| f.name == "ARCHI").unwrap().rule, Some(AltRule::At(7000.0)));
        // the glidepath ends at the runway's threshold crossing height.
        let gp = &v.lines.iter().find(|l| l.0 == Ink::Glidepath).unwrap().1;
        assert!((gp.last().unwrap().x - thr.x).abs() < 1.0 && gp.last().unwrap().y < thr.y);
        assert!((gp[0].y - fy("AXMUL")).abs() < 3.0, "the glidepath starts at the FAF's altitude");
        // the trainer's default minimums, said to be so.
        let (my, x0, x1, label) = v.minimums.clone().unwrap();
        assert!(x0 < x1 && my > fy("AXMUL") && my < thr.y);
        assert!(label.starts_with("DA 213") && label.contains("trainer default"), "{label}");
        // the missed approach climbs from the MAP to VIKYU, dashed, to the right of it.
        let mis = &v.lines.iter().find(|l| l.0 == Ink::Missed).unwrap().1;
        assert!(mis[0].x >= v.map_x.unwrap() - 1.0 && mis.last().unwrap().y < mis[0].y);
        assert!(v.fixes.iter().any(|f| f.missed && f.name == "VIKYU"));
        // the aircraft at CEPIN, at 3000 ft, on the trail's end.
        let a = v.aircraft.unwrap();
        assert!((a.x - xs[4].1).abs() < 1.0 && (a.y - fy("CEPIN")).abs() < 1.0);
        assert_eq!(v.lines.iter().find(|l| l.0 == Ink::Trail).unwrap().1.last().copied(), Some(a));
        // nm marks every 5 to the threshold, the last at it.
        assert_eq!(v.ticks.last().map(|t| t.1), Some(0.0));
        // entered minimums: no default note.
        let v = strip(&plan, None, &[], &minimums_for(&plan, Some(300.0)), w, h);
        assert_eq!(v.minimums.unwrap().3, "DA 300");
        assert!(v.aircraft.is_none());
    }

    /// A non-precision approach with step-downs and no glidepath line on the final in the plan's steps.
    #[test]
    fn strip_step_downs() {
        let plan = approachplan::build("KMRY", "R28LY", Some("SNS")).unwrap();
        let v = strip(&plan, None, &[], &minimums_for(&plan, Some(455.0)), 440.0, 120.0);
        let label = &v.minimums.as_ref().unwrap().3;
        assert_eq!(label, "MDA 455");
        for f in ["IGEYO", "HUGON", "INICU"] {
            assert!(v.fixes.iter().any(|x| x.name == f && x.rule.is_some_and(|r| matches!(r, AltRule::AtOrAbove(_)))), "{f}");
        }
    }

    #[test]
    fn trail_sampling() {
        let mut t = Trail::default();
        for k in 0..50 {
            t.note(k as f64 * 0.25, k as f64 * 0.01, 3000.0);
        }
        assert_eq!(t.pts.len(), 13);
        // a new flight's clock starts again: the trail with it.
        t.note(0.0, 0.0, 1000.0);
        assert_eq!(t.pts, [(0.0, 1000.0)]);
    }
}
