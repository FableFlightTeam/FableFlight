//! The approach plate inside the game: the FAA's PDF (plates.rs finds and
//! downloads it) drawn to a texture with hayro, a pure Rust PDF rasteriser,
//! and shown in a panel to read beside the flight or on the start screen,
//! zoomed and moved with the mouse.
//!
//! Finding, downloading and drawing the plate all happen on a thread of
//! their own: the frame only ever looks at what has come back ([`Panel::poll`]).
//! What can come back is a [`State`]: the plate (with how sure the match
//! is), nothing to show for a generated procedure, none found in the cycle,
//! offline, or a failure, each said plainly.
//!
//! Built without the `plates` feature, the panel says where the plate is
//! and the button opens it in the system's PDF viewer, as before.

use crate::plates::{self, Chart, Confidence, Index};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// The height plates are drawn at, pixels: about 230 dots to the inch on the FAA's 8.5 inch page.
#[cfg(feature = "plates")]
const DRAW_H: f32 = 2000.0;

/// A drawn page, RGBA (opaque).
#[derive(Clone, PartialEq)]
pub struct Raster {
    pub w: usize,
    pub h: usize,
    pub rgba: Vec<u8>,
}

impl std::fmt::Debug for Raster {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Raster({}x{})", self.w, self.h)
    }
}

/// A plate found and fetched.
#[derive(Clone, Debug, PartialEq)]
pub struct Plate {
    pub chart: Chart,
    pub confidence: Confidence,
    pub cycle: String,
    /// the cycle's effective dates as the d-TPP gives them
    pub from: String,
    pub to: String,
    pub path: PathBuf,
    /// drawn (with the `plates` feature); none: open it in the system's viewer
    pub image: Option<Arc<Raster>>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum State {
    Idle,
    Loading,
    Ready(Plate),
    /// A generated procedure: there is no plate.
    Generated,
    /// The d-TPP has no plate (or two equally likely ones) for this approach.
    NotFound { cycle: String },
    /// No network, or the game runs --offline, and the plate is not in the cache.
    Offline,
    Failed(String),
}

/// The state for an error fetching from the FAA: offline when the network is not there.
pub fn fetch_failed(e: &anyhow::Error, offline: bool, cycle: &str) -> State {
    if offline || e.to_string() == "offline" {
        return State::Offline;
    }
    match e.downcast_ref::<ureq::Error>() {
        // the cycle's files are gone from the FAA's server (or not there yet).
        Some(ureq::Error::StatusCode(404 | 410)) => State::NotFound { cycle: cycle.to_string() },
        Some(ureq::Error::StatusCode(_)) => State::Failed(e.to_string()),
        Some(_) => State::Offline,
        None => State::Failed(e.to_string()),
    }
}

/// What to show for an approach, from its pieces: the index, the plate's file
/// and the drawing are given as functions (the network and hayro in the game,
/// fixtures in the tests).
#[allow(clippy::too_many_arguments)]
pub fn resolve_with(
    apt: &str,
    ident: &str,
    rtype: char,
    generated: bool,
    cycle: &str,
    offline: bool,
    index: impl FnOnce() -> anyhow::Result<Arc<Index>>,
    pdf: impl FnOnce(&Chart) -> anyhow::Result<PathBuf>,
    draw: impl FnOnce(&Path) -> Result<Option<Raster>, String>,
) -> State {
    if generated {
        return State::Generated;
    }
    let idx = match index() {
        Ok(i) => i,
        Err(e) => return fetch_failed(&e, offline, cycle),
    };
    let Some(found) = idx.find(apt, ident, rtype) else { return State::NotFound { cycle: idx.cycle.clone() } };
    let chart = found.chart.clone();
    let path = match pdf(&chart) {
        Ok(p) => p,
        Err(e) => return fetch_failed(&e, offline, cycle),
    };
    match draw(&path) {
        Ok(image) => State::Ready(Plate { chart, confidence: found.confidence, cycle: idx.cycle.clone(), from: idx.from.clone(), to: idx.to.clone(), path, image: image.map(Arc::new) }),
        Err(e) => State::Failed(e),
    }
}

/// The cycle's index, read once a run (it is 16 MB of XML).
static INDEX: parking_lot::Mutex<Option<Arc<Index>>> = parking_lot::Mutex::new(None);

fn index(fetch: &crate::fetch::Fetcher, cycle: &str) -> anyhow::Result<Arc<Index>> {
    if let Some(i) = INDEX.lock().as_ref().filter(|i| i.cycle == cycle) {
        return Ok(i.clone());
    }
    let i = Arc::new(plates::load_index(fetch, cycle)?);
    *INDEX.lock() = Some(i.clone());
    Ok(i)
}

/// Draws a plate's first page about [`DRAW_H`] high.
#[cfg(feature = "plates")]
pub fn draw(path: &Path) -> Result<Option<Raster>, String> {
    use hayro::hayro_interpret::InterpreterSettings;
    use hayro::hayro_syntax::Pdf;
    use hayro::vello_cpu::color::palette::css::WHITE;
    use hayro::{PixmapSettings, RenderCache, RenderSettings};
    let data = std::fs::read(path).map_err(|e| e.to_string())?;
    let pdf = Pdf::new(Arc::new(data)).map_err(|e| format!("{e:?}"))?;
    let page = pdf.pages().iter().next().ok_or("no page")?;
    let (_, h) = page.render_dimensions();
    let s = (DRAW_H / h.max(1.0)).clamp(0.5, 6.0);
    let pix = hayro::render(page, &RenderCache::new(), &InterpreterSettings::default(), &RenderSettings::default(), &PixmapSettings { x_scale: s, y_scale: s, bg_color: WHITE });
    Ok(Some(Raster { w: pix.width() as usize, h: pix.height() as usize, rgba: pix.data_as_u8_slice().to_vec() }))
}

/// Without the rasteriser: nothing drawn, the file is opened in the system's viewer.
#[cfg(not(feature = "plates"))]
pub fn draw(_path: &Path) -> Result<Option<Raster>, String> {
    Ok(None)
}

/// Whether plates are drawn in the game (the `plates` feature).
pub const DRAWS: bool = cfg!(feature = "plates");

/// The plate panel: what it shows, its texture and its view.
pub struct Panel {
    pub open: bool,
    /// the approach shown: (airport, approach ident)
    pub key: Option<(String, String)>,
    pub state: State,
    title: String,
    rx: Option<crossbeam_channel::Receiver<State>>,
    tex: Option<egui::TextureHandle>,
    /// how far in (1: the page fits) and where, as a fraction of the page
    pub zoom: f32,
    pub centre: egui::Vec2,
}

impl Default for Panel {
    fn default() -> Self {
        Panel { open: false, key: None, state: State::Idle, title: String::new(), rx: None, tex: None, zoom: 1.0, centre: egui::vec2(0.5, 0.5) }
    }
}

impl Panel {
    pub fn reset(&mut self) {
        let open = self.open;
        *self = Panel { open, ..Panel::default() };
    }

    /// Starts finding an approach's plate (once: the same approach is not looked for again).
    pub fn request(&mut self, src: &Arc<crate::sources::Sources>, plan: &crate::approachplan::ApproachPlan) {
        let key = (plan.airport.clone(), plan.name.clone());
        if self.key.as_ref() == Some(&key) && !matches!(self.state, State::Offline | State::Failed(_)) {
            return;
        }
        self.key = Some(key);
        self.title = plan.title.clone();
        self.tex = None;
        self.zoom = 1.0;
        self.centre = egui::vec2(0.5, 0.5);
        let generated = plan.generated;
        let rtype = crate::navdata::Db::get().approach(&plan.airport, &plan.name).map_or('?', |a| a.rtype);
        let cycle = plan.cycle.as_ref().map(|c| c.ident.clone()).unwrap_or_default();
        if generated || cycle.is_empty() {
            self.state = if generated { State::Generated } else { State::NotFound { cycle } };
            return;
        }
        self.state = State::Loading;
        let (tx, rx) = crossbeam_channel::bounded(1);
        self.rx = Some(rx);
        let (apt, ident, src) = (plan.airport.clone(), plan.name.clone(), src.clone());
        std::thread::spawn(move || {
            let f = &src.fetch;
            let st = resolve_with(&apt, &ident, rtype, false, &cycle, f.offline, || index(f, &cycle), |c| plates::fetch_plate(f, &cycle, c), draw);
            let _ = tx.send(st);
        });
    }

    /// Takes what the thread found, if it has. Without the rasteriser, a plate found opens in the system's viewer.
    pub fn poll(&mut self) {
        if let Some(rx) = &self.rx {
            if let Ok(st) = rx.try_recv() {
                if let (State::Ready(p), false) = (&st, DRAWS) {
                    plates::open(&p.path);
                }
                self.state = st;
                self.rx = None;
            }
        }
    }

    /// The plate's texture, made once it is drawn.
    fn texture(&mut self, ctx: &egui::Context) -> Option<egui::TextureHandle> {
        let State::Ready(p) = &self.state else { return None };
        let img = p.image.as_ref()?;
        if self.tex.is_none() {
            let ci = egui::ColorImage::from_rgba_unmultiplied([img.w, img.h], &img.rgba);
            self.tex = Some(ctx.load_texture("approach_plate", ci, egui::TextureOptions::LINEAR));
        }
        self.tex.clone()
    }
}

/// The lines under a plate's title: its amendment, the cycle, a doubtful match.
pub fn plate_lines(p: &Plate) -> Vec<(String, bool)> {
    use crate::i18n::t;
    let mut v = vec![(t!("trainer.plate_amdt", p.chart.amendment.as_str(), p.chart.amendment_date.as_str()), false)];
    v.push((t!("trainer.plate_cycle", p.cycle.as_str(), p.from.split_whitespace().last().unwrap_or(""), p.to.split_whitespace().last().unwrap_or("")), false));
    if p.confidence == Confidence::Probable {
        v.push((crate::i18n::tr("trainer.plate_probable").to_string(), true));
    }
    v
}

/// What the panel says instead of a plate.
pub fn state_text(st: &State) -> Option<String> {
    use crate::i18n::{t, tr};
    Some(match st {
        State::Idle | State::Ready(_) => return None,
        State::Loading => tr("trainer.plate_loading").to_string(),
        State::Generated => tr("trainer.plate_generated").to_string(),
        State::NotFound { cycle } => t!("trainer.plate_missing", cycle.as_str()),
        State::Offline => tr("trainer.plate_offline").to_string(),
        State::Failed(e) => t!("trainer.plate_failed", e.chars().take(120).collect::<String>()),
    })
}

impl crate::Game {
    /// Opens the plate panel on the trainer flight's approach, or the start screen's.
    pub(crate) fn plate_open_chosen(&mut self) {
        let plan = match self.trainer.as_ref() {
            Some(s) if self.mode == crate::Mode::Fly => Some(s.flyer.plan.clone()),
            _ => self.trainer_ui.pick.plan().cloned(),
        };
        let Some(plan) = plan else { return };
        self.trainer_ui.plate.request(&self.src, &plan);
        self.trainer_ui.plate.open = true;
    }

    /// The plate key (comma): the panel open or shut.
    pub(crate) fn plate_toggle(&mut self) {
        if self.trainer_ui.plate.open {
            self.trainer_ui.plate.open = false;
        } else if self.trainer.is_some() {
            self.plate_open_chosen();
        }
    }

    /// The plate panel in `area`: as wide as a plate is for the height, at most the area's width.
    pub(crate) fn plate_panel(&mut self, ctx: &egui::Context, area: egui::Rect) {
        use crate::menu::{self, DIM, TEXT};
        use egui::{vec2, Color32, RichText};
        self.trainer_ui.plate.poll();
        if !self.trainer_ui.plate.open {
            return;
        }
        let (x, top) = (area.left(), area.top());
        let h = area.height().max(240.0);
        let w = (h * 0.72).min(area.width()).max(280.0);
        let tex = self.trainer_ui.plate.texture(ctx);
        let mut close = false;
        let mut viewer: Option<PathBuf> = None;
        let pnl = &mut self.trainer_ui.plate;
        egui::Area::new(egui::Id::unique("plate_panel")).order(egui::Order::Foreground).fixed_pos(egui::pos2(x, top)).show(ctx, |ui| {
            crate::flightui::panel(ui, crate::flightui::glass().inner_margin(egui::Margin::same(12)), |ui| {
                ui.set_width(w - 24.0);
                ui.set_height(h - 24.0);
                ui.spacing_mut().item_spacing.y = 3.0;
                ui.horizontal(|ui| {
                    let title = match &pnl.state {
                        State::Ready(p) => p.chart.name.clone(),
                        _ => pnl.title.clone(),
                    };
                    ui.label(RichText::new(title).font(menu::semibold(16.0)).color(Color32::WHITE));
                    menu::at_right(ui, "plate_close", |ui| {
                        if menu::close_button(ui, 26.0, "").clicked() {
                            close = true;
                        }
                    });
                });
                if let State::Ready(p) = &pnl.state {
                    for (line, warn) in plate_lines(p) {
                        ui.label(RichText::new(line).font(menu::caption()).color(if warn { menu::ACCENT } else { DIM }));
                    }
                }
                ui.add_space(6.0);
                let foot = 40.0;
                let area = vec2(ui.available_width(), (ui.available_height() - foot).max(60.0));
                let (r, resp) = ui.allocate_exact_size(area, egui::Sense::click_and_drag());
                ui.painter().rect_filled(r, menu::R_PANEL, menu::SURFACE);
                if let (Some(t), State::Ready(_)) = (&tex, &pnl.state) {
                    // the page fitted in the box at zoom 1, then zoomed about its centre point.
                    let [tw, th] = t.size().map(|v| v as f32);
                    let fit = (r.width() / tw).min(r.height() / th);
                    if resp.hovered() {
                        let scroll = ui.input(|i| i.smooth_scroll_delta.y);
                        if scroll != 0.0 {
                            pnl.zoom = (pnl.zoom * (scroll * 0.003).exp()).clamp(1.0, 6.0);
                        }
                    }
                    let s = fit * pnl.zoom;
                    if resp.dragged() {
                        let d = resp.drag_delta();
                        pnl.centre -= vec2(d.x / (tw * s), d.y / (th * s));
                    }
                    if resp.double_clicked() {
                        pnl.zoom = if pnl.zoom > 1.5 { 1.0 } else { 2.5 };
                    }
                    // keep the page in the box.
                    let half = vec2((r.width() / (tw * s) * 0.5).min(0.5), (r.height() / (th * s) * 0.5).min(0.5));
                    pnl.centre = vec2(pnl.centre.x.clamp(half.x, 1.0 - half.x), pnl.centre.y.clamp(half.y, 1.0 - half.y));
                    let size = vec2(tw * s, th * s);
                    let min = r.center() - vec2(pnl.centre.x * size.x, pnl.centre.y * size.y);
                    let img = egui::Rect::from_min_size(min, size);
                    ui.painter().with_clip_rect(r).image(t.id(), img, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
                } else {
                    let text = match &pnl.state {
                        State::Ready(p) => t_viewer(p),
                        st => state_text(st).unwrap_or_default(),
                    };
                    let g = ui.painter().layout(text, menu::body(), TEXT, r.width() - 40.0);
                    ui.painter().galley(r.center() - g.size() * 0.5, g, TEXT);
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    if matches!(pnl.state, State::Ready(_)) && tex.is_some() {
                        if menu::button(ui, "−").clicked() {
                            pnl.zoom = (pnl.zoom / 1.4).max(1.0);
                        }
                        if menu::button(ui, "+").clicked() {
                            pnl.zoom = (pnl.zoom * 1.4).min(6.0);
                        }
                        if menu::button(ui, crate::i18n::tr("trainer.plate_fit")).clicked() {
                            pnl.zoom = 1.0;
                        }
                    }
                    if let State::Ready(p) = &pnl.state {
                        if menu::button(ui, crate::i18n::tr("trainer.plate_viewer")).clicked() {
                            viewer = Some(p.path.clone());
                        }
                    }
                });
            });
        });
        if close {
            self.trainer_ui.plate.open = false;
        }
        if let Some(p) = viewer {
            plates::open(&p);
        }
    }
}

/// Without the rasteriser: where the plate is.
fn t_viewer(p: &Plate) -> String {
    crate::i18n::t!("trainer.plate_external", p.path.display().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> anyhow::Result<Arc<Index>> {
        Ok(Arc::new(Index::parse(include_str!("../assets/testdata/dtpp_fixture.xml")).unwrap()))
    }

    fn fake_pdf(c: &Chart) -> anyhow::Result<PathBuf> {
        Ok(PathBuf::from("plates").join("2612").join(&c.pdf))
    }

    fn drawn(_: &Path) -> Result<Option<Raster>, String> {
        Ok(Some(Raster { w: 2, h: 3, rgba: vec![255; 24] }))
    }

    fn run(apt: &str, ident: &str, rtype: char, generated: bool, offline: bool) -> State {
        resolve_with(apt, ident, rtype, generated, "2612", offline, fixture, fake_pdf, drawn)
    }

    /// Each state the panel can be in, without the network.
    #[test]
    fn states() {
        // found exactly: the plate, its amendment and cycle.
        let State::Ready(p) = run("KSFO", "I28R", 'I', false, false) else { panic!() };
        assert_eq!((p.chart.pdf.as_str(), p.confidence, p.cycle.as_str()), ("00375IL28R.PDF", Confidence::Exact, "2612"));
        assert_eq!(p.path, PathBuf::from("plates").join("2612").join("00375IL28R.PDF"));
        let lines = plate_lines(&p);
        assert!(lines[0].0.contains("15B") && lines[1].0.contains("2612") && lines[1].0.contains("12/24/26"), "{lines:?}");
        assert!(!lines.iter().any(|l| l.1), "an exact match is not flagged");
        // a near match: flagged.
        let State::Ready(p) = run("KGUC", "R07", 'R', false, false) else { panic!() };
        assert_eq!(p.confidence, Confidence::Probable);
        assert!(plate_lines(&p).iter().any(|l| l.1 && l.0 == crate::i18n::tr("trainer.plate_probable")));
        // no plate in the cycle for it.
        assert_eq!(run("KSFO", "I10L", 'I', false, false), State::NotFound { cycle: "2612".into() });
        // a generated procedure: nothing is looked for.
        let never = || -> anyhow::Result<Arc<Index>> { panic!("looked up a plate for a generated procedure") };
        assert_eq!(resolve_with("EBBR", "G25L", '?', true, "2612", false, never, fake_pdf, drawn), State::Generated);
        // offline: the index cannot be had.
        let off = || -> anyhow::Result<Arc<Index>> { Err(anyhow::anyhow!("offline")) };
        assert_eq!(resolve_with("KSFO", "I28R", 'I', false, "2612", true, off, fake_pdf, drawn), State::Offline);
        // the plate's download fails with the network down, or the FAA no longer has the cycle.
        let gone = |_: &Chart| -> anyhow::Result<PathBuf> { Err(ureq::Error::StatusCode(404).into()) };
        assert_eq!(resolve_with("KSFO", "I28R", 'I', false, "2612", false, fixture, gone, drawn), State::NotFound { cycle: "2612".into() });
        let down = |_: &Chart| -> anyhow::Result<PathBuf> { Err(ureq::Error::HostNotFound.into()) };
        assert_eq!(resolve_with("KSFO", "I28R", 'I', false, "2612", false, fixture, down, drawn), State::Offline);
        // a page that will not draw.
        let bad = |_: &Path| -> Result<Option<Raster>, String> { Err("broken".into()) };
        assert_eq!(resolve_with("KSFO", "I28R", 'I', false, "2612", false, fixture, fake_pdf, bad), State::Failed("broken".into()));
        // each says something, but a plate.
        for st in [State::Loading, State::Generated, State::Offline, State::NotFound { cycle: "2612".into() }, State::Failed("x".into())] {
            assert!(state_text(&st).is_some_and(|t| !t.is_empty() && !t.contains('{')), "{st:?}");
        }
        assert_eq!(state_text(&State::Idle), None);
    }

    /// Without the feature nothing is drawn: the plate is found, to open in the system's viewer.
    #[test]
    fn feature_off_path() {
        let not_drawn = |_: &Path| -> Result<Option<Raster>, String> { Ok(None) };
        let State::Ready(p) = resolve_with("KMRY", "R28LY", 'R', false, "2612", false, fixture, fake_pdf, not_drawn) else { panic!() };
        assert!(p.image.is_none());
        assert!(t_viewer(&p).contains("00271RY28L.PDF"));
        // the build's own drawing matches its feature.
        #[cfg(not(feature = "plates"))]
        assert_eq!(draw(Path::new("nowhere.pdf")), Ok(None));
        #[cfg(feature = "plates")]
        assert!(draw(Path::new("nowhere.pdf")).is_err());
        assert_eq!(DRAWS, cfg!(feature = "plates"));
    }

    /// hayro draws a plate-sized PDF made here (no network): white page, a black bar where it was filled.
    #[cfg(feature = "plates")]
    #[test]
    fn draws_a_pdf() {
        let dir = std::env::temp_dir().join(format!("fable-plate-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("t.pdf");
        std::fs::write(&path, tiny_pdf()).unwrap();
        let r = draw(&path).unwrap().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(r.rgba.len(), r.w * r.h * 4);
        assert!((r.h as f32 - DRAW_H).abs() <= 2.0, "{r:?}");
        let px = |x: usize, y: usize| &r.rgba[(y * r.w + x) * 4..(y * r.w + x) * 4 + 3];
        assert_eq!(px(2, 2), [255, 255, 255], "the page is white");
        // the filled box: 100..300 by 100..200 points from the bottom left of a
        // 396 by 612 page (a plate's size).
        let k = r.w as f32 / 396.0;
        assert_eq!(px((200.0 * k) as usize, ((612.0 - 150.0) * k) as usize), [0, 0, 0], "the box is black");
        assert_eq!(px((200.0 * k) as usize, ((612.0 - 250.0) * k) as usize), [255, 255, 255], "white above it");
    }

    /// A one page PDF, 100 by 100 points, with a black box on it.
    #[cfg(feature = "plates")]
    fn tiny_pdf() -> Vec<u8> {
        let content = "0 0 0 rg 100 100 200 100 re f";
        let objs = [
            "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
            "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_string(),
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 396 612] /Contents 4 0 R >>".to_string(),
            format!("<< /Length {} >>\nstream\n{content}\nendstream", content.len()),
        ];
        let mut out = b"%PDF-1.4\n".to_vec();
        let mut offs = Vec::new();
        for (i, o) in objs.iter().enumerate() {
            offs.push(out.len());
            out.extend(format!("{} 0 obj\n{o}\nendobj\n", i + 1).bytes());
        }
        let xref = out.len();
        out.extend(format!("xref\n0 {}\n0000000000 65535 f \n", objs.len() + 1).bytes());
        for o in offs {
            out.extend(format!("{o:010} 00000 n \n").bytes());
        }
        out.extend(format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n", objs.len() + 1).bytes());
        out
    }
}
