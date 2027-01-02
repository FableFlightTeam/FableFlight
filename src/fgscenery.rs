//! FlightGear's scenery objects: the one-off models (landmarks, terminals,
//! towers) of its TerraSync `Objects` tiles, stood in the world. Off by
//! default (Settings, Graphics). On, a thread of its own downloads the tiles
//! round the aircraft (fgsync.rs), reads them and puts them on the GPU; `step`
//! takes the finished set, and world.rs makes the building tiles under it
//! again. `--fg-scenery DIR` reads one folder instead, for tests.
//!
//! A folder holds a tile as FlightGear serves it, for example
//! <https://flightgear.sourceforge.net/scenery/Objects/e000n40/e002n41/>:
//! `.stg` files saying what stands where, the AC3D models and their textures.
//! FlightGear's scenery is under the GNU GPL v2 or later, the game under MIT:
//! the models are the player's own download and never part of the repository.
//!
//! Frames: a model is x, y, z with z up (fgmodel.rs `AC_TO_FG`); an `.stg`
//! heading H turns it anticlockwise from x south, y east, so its x axis points
//! to the true bearing 180 - H and its y axis to 90 - H.
//!
//! OpenStreetMap's building gives way where a model stands over it
//! (`masked`), and the aircraft can fly into it (`Set::hit`). Of the shared
//! models (`OBJECT_SHARED`) only tanks, airport buildings and equipment, and
//! ships are taken (`shared`): the game has trees, cars, lamps and the like of
//! its own. The models' lights become the game's own (`Lamp`), and what they
//! light up at night glows (`Glow`); radars turn (`Turn`), and funnels feed the
//! game's smoke (smoke.rs). FlightGear's light and smoke effects are known by
//! name (`effect`), not downloaded.

use crate::airfield::{Light, L_BLUE, L_GREEN, L_RED, L_WHITE, L_YELLOW};
use crate::fgmodel::{num, offsets, txt, parse_ac, read_texture, srgb_to_linear, AC_TO_FG};
use crate::render::{Inst, Renderer, SceneryGpu};
use crate::scenery::{Pack, PackMesh, SceneryMat, SceneryVertex};
use crate::fgsync::{self, Tile};
use glam::{DVec3, Mat4, Vec3};
use parking_lot::{Condvar, Mutex, RwLock};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};

/// `--fg-scenery`: the folder to read.
pub static DIR: OnceLock<PathBuf> = OnceLock::new();

/// `--fg-scenery` was given.
pub static ASKED: AtomicBool = AtomicBool::new(false);
pub fn asked() -> bool {
    ASKED.load(Ordering::Relaxed)
}

/// Side of a texture layer (px).
const TEX: u32 = 512;
/// How bright a lit window is (shares of the sun's light).
const GLOW: f32 = 0.02;
/// How far away the models are drawn (m).
const REACH: f64 = 20_000.0;
/// A model whose stated height is this close to our ground stands on our
/// ground (the two terrains differ a little); farther off, its height was
/// meant (a model sunk into the ground, or on something) and is kept (m).
const SNAP: f64 = 15.0;
/// The mask's cells (m), what counts as standing over a place (m above the
/// ground), and the share of a footprint covered for its building to go.
const CELL: f32 = 2.0;
const MASK_H: f32 = 3.0;
const MASK_SHARE: f32 = 0.4;

/// Shared models are small and many: each is drawn out to this many times its
/// radius (and never beyond `REACH`).
const SHARED_REACH: f64 = 400.0;
/// A model this tall (m) has OSM's double looked for up to so far away (m).
const TALL: f32 = 100.0;
const ASTRAY: f32 = 150.0;
/// The picture of a light's halo is no paint for a part this large (m).
const HALO: f32 = 20.0;
/// The cells the faces are sorted into for collisions (m).
const HIT_CELL: f32 = 16.0;

/// One `OBJECT_STATIC` line, or an `OBJECT_SHARED` one we take.
#[derive(Clone, Debug, PartialEq)]
struct Line {
    file: String,
    /// `file` is a path under `Models/`, not in the tile's own folder
    shared: bool,
    lon: f64,
    lat: f64,
    elev: f64,
    heading: f64,
}

/// The path under `Models/` of a shared model that we draw: fuel and other
/// tanks, airports' buildings and equipment, ships. Not what the game already
/// puts there itself: lamps, runway lights, jetways, ramp vehicles.
fn shared(path: &str) -> Option<&str> {
    let p = path.strip_prefix("Models/")?;
    if p.contains(['\\', ':']) || p.split('/').any(|s| s.is_empty() || s.starts_with('.')) {
        return None;
    }
    let low = p.to_ascii_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| low.contains(w));
    let ours = match low.split('/').next()? {
        "industrial" => has(&["tank", "pressurevessel"]),
        "airport" => !has(&["light", "lamp", "papi", "/jetway/", "/vehicle/", "/pushback/"]),
        "maritime" => has(&["/civilian/", "/military/"]) && !has(&["lighthouse"]),
        _ => false,
    };
    (ours && p.contains('/')).then_some(p)
}

/// One of FlightGear's light or smoke effects, by its file's name: its files stay on the server.
enum Effect {
    Lamp([u8; 3], f32, [u8; 4]),
    Smoke,
}

fn effect(path: &str) -> Option<Effect> {
    let low = path.to_ascii_lowercase();
    let name = low.rsplit_once("effects/")?.1;
    let has = |words: &[&str]| words.iter().any(|w| name.contains(w));
    let col = named_colour(name).unwrap_or(L_WHITE);
    if has(&["smoke"]) {
        Some(Effect::Smoke)
    } else if has(&["strobe", "flash"]) {
        // (a mast's: seen by day too)
        Some(Effect::Lamp(col, 300.0, [15, 0, 20, 1]))
    } else if !has(&["light", "beacon"]) {
        None
    } else if has(&["helipad"]) {
        Some(Effect::Lamp(col, 10.0, STEADY))
    } else {
        Some(Effect::Lamp(col, 60.0, if has(&["blink"]) { BLINKING } else { STEADY }))
    }
}

/// The mesh that a model's XML names.
fn mesh_of(doc: &roxmltree::Document) -> Option<String> {
    Some(doc.root_element().children().find(|c| c.has_tag_name("path"))?.text()?.trim().to_string())
}

/// What a model's XML says of its lights. FlightGear hangs it on object names.
#[derive(Default)]
struct Lit {
    /// pictures turned to the viewer
    billboard: HashSet<String>,
    /// shown by turns
    timed: HashSet<String>,
    /// there at night only
    night: HashSet<String>,
    /// not there: of another year (`holds`), or a plainer version for far away
    hidden: HashSet<String>,
    /// moved from where the mesh has them (m, model frame)
    moved: HashMap<String, Vec3>,
    /// what glows at night
    glow: HashMap<String, Glow>,
    /// the lights it hangs on itself as models of their own
    lamps: Vec<Lamp>,
    /// what turns
    turns: HashMap<String, Turn>,
    /// where it smokes
    smokes: Vec<Vec3>,
}

/// Today's year, month, day and seconds of the day (UTC).
fn today() -> [f64; 4] {
    let s = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
    let (y, m, d) = crate::approachvideo::civil(s.div_euclid(86_400));
    [y as f64, m as f64, d as f64, s.rem_euclid(86_400) as f64]
}

/// Whether a condition on the date holds (New York's twin towers stand until
/// 2001); `None` if it turns on anything else.
fn holds(c: roxmltree::Node, now: [f64; 4]) -> Option<bool> {
    let all = |any: bool| {
        let each: Vec<Option<bool>> = c.children().filter(|k| k.is_element()).map(|k| holds(k, now)).collect();
        if each.contains(&Some(any)) {
            Some(any)
        } else if each.contains(&None) {
            None
        } else {
            Some(!any)
        }
    };
    match c.tag_name().name() {
        "condition" | "and" => all(false),
        "or" => all(true),
        "not" => all(false).map(|h| !h),
        op => {
            let unit = txt(c, "property")?.split_once("time/utc/")?.1;
            let have = now[["year", "month", "day", "day-seconds"].iter().position(|u| *u == unit)?];
            let want: f64 = txt(c, "value")?.parse().ok()?;
            match op {
                "less-than" => Some(have < want),
                "less-than-equals" => Some(have <= want),
                "greater-than" => Some(have > want),
                "greater-than-equals" => Some(have >= want),
                "equals" => Some(have == want),
                "not-equals" => Some(have != want),
                _ => None,
            }
        }
    }
}

/// A part that turns all the time, as a radar: about what (model frame), and how fast (rad/s).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Turn {
    at: Vec3,
    axis: Vec3,
    rate: f32,
}

/// A model as read: what stands still, and the parts that turn.
struct Model {
    mesh: PackMesh,
    turning: Vec<(Turn, PackMesh)>,
    lamps: Vec<Lamp>,
    smokes: Vec<Vec3>,
}

/// How a surface glows at night: its light, how far its night picture lies from
/// the day's on the same file, and that picture's file if it has its own.
#[derive(Clone, Debug, Default, PartialEq)]
struct Glow {
    light: Vec3,
    shift: [f32; 2],
    file: Option<String>,
}

/// A light: where on its model, its colour, brightness and `Light::fx` (but the phase).
#[derive(Clone, Debug, PartialEq)]
struct Lamp {
    at: Vec3,
    col: [u8; 3],
    inten: f32,
    fx: [u8; 4],
}

/// At most so many lights are drawn, the nearest, and none farther off (m).
const MAX_LAMPS: usize = 256;
const LAMPS_TO: f32 = 15_000.0;
const STEADY: [u8; 4] = [0, 0, 255, 0];
/// On and off for some two seconds each, by day too (the `timed` lights).
const BY_TURNS: [u8; 4] = [40, 0, 128, 1];
/// An obstruction light, as on the wind turbines.
const BLINKING: [u8; 4] = [20, 0, 128, 0];
/// A lamp is no bigger than this (m), and two this near are one.
const LAMP: f32 = 2.5;

impl Lit {
    fn of(doc: &roxmltree::Document) -> Lit {
        let mut l = Lit::default();
        let root = doc.root_element();
        let anims: Vec<_> = root.children().filter(|c| c.has_tag_name("animation")).collect();
        let listed = |a: roxmltree::Node| -> Vec<String> { a.children().filter(|c| c.has_tag_name("object-name")).filter_map(|c| Some(c.text()?.trim().to_string())).collect() };
        // (an animation without a type only gives some objects a name together)
        let groups: HashMap<&str, Vec<String>> = anims.iter().filter(|a| txt(**a, "type").is_none()).filter_map(|a| Some((txt(*a, "name")?, listed(*a)))).collect();
        let sun = |s: Option<&str>| s.is_some_and(|s| s.ends_with("sun-angle-rad"));
        let mut shifts: HashMap<String, [f32; 2]> = HashMap::new();
        for &a in &anims {
            let names: Vec<String> = listed(a).into_iter().flat_map(|n| groups.get(n.as_str()).cloned().unwrap_or_else(|| vec![n])).collect();
            let child = |k: &str| a.children().find(|c| c.has_tag_name(k));
            let axis = || child("axis").map_or(Vec3::ZERO, |x| Vec3::new(num(x, "x").unwrap_or(0.0), num(x, "y").unwrap_or(0.0), num(x, "z").unwrap_or(0.0)).normalize_or_zero());
            // after sunset, and not the other way about
            let night = child("condition").and_then(|c| c.children().find(|c| c.has_tag_name("greater-than"))).is_some_and(|g| sun(txt(g, "property")));
            match txt(a, "type").unwrap_or("") {
                "billboard" => l.billboard.extend(names),
                "timed" => l.timed.extend(names),
                "select" if child("condition").and_then(|c| holds(c, today())) == Some(false) => l.hidden.extend(names),
                "range" if num(a, "min-m").is_some_and(|m| m > 0.0) || txt(a, "min-property").is_some() => l.hidden.extend(names),
                "select" if night => l.night.extend(names),
                "translate" if txt(a, "property").is_none() => {
                    let d = axis() * num(a, "offset-m").unwrap_or(0.0);
                    names.into_iter().for_each(|n| *l.moved.entry(n).or_default() += d);
                }
                "rotate" if txt(a, "property").is_some_and(|p| p.ends_with("elapsed-sec")) && child("interpolation").is_none() => {
                    let at = child("center").map_or(Vec3::ZERO, |c| Vec3::new(num(c, "x-m").unwrap_or(0.0), num(c, "y-m").unwrap_or(0.0), num(c, "z-m").unwrap_or(0.0)));
                    let t = Turn { at, axis: axis(), rate: num(a, "factor").unwrap_or(1.0).to_radians() };
                    if t.axis != Vec3::ZERO && t.rate != 0.0 {
                        l.turns.extend(names.into_iter().map(|n| (n, t)));
                    }
                }
                "textranslate" if sun(txt(a, "property")) => {
                    let d = axis() * num(a, "factor").unwrap_or(0.0) * num(a, "step").unwrap_or(0.0);
                    // (our v runs down)
                    shifts.extend(names.into_iter().map(|n| (n, [d.x, -d.y])));
                }
                "material" if night => {
                    let Some(e) = child("emission") else { continue };
                    let light = Vec3::new(num(e, "red").unwrap_or(0.0), num(e, "green").unwrap_or(0.0), num(e, "blue").unwrap_or(0.0)).clamp(Vec3::ZERO, Vec3::ONE);
                    let file = txt(a, "texture").map(str::to_string);
                    l.glow.extend(names.into_iter().map(|n| (n, Glow { light, shift: [0.0; 2], file: file.clone() })));
                }
                _ => {}
            }
        }
        for (n, g) in &mut l.glow {
            g.shift = shifts.get(n).copied().unwrap_or_default();
        }
        // (the light effects are FlightGear's own files, which stay on the server)
        for m in root.children().filter(|c| c.has_tag_name("model")) {
            let at = offsets(m.children().find(|c| c.has_tag_name("offsets"))).transform_point3(Vec3::ZERO);
            match effect(txt(m, "path").unwrap_or("")) {
                Some(Effect::Lamp(col, inten, fx)) => l.lamps.push(Lamp { at, col, inten, fx }),
                Some(Effect::Smoke) => l.smokes.push(at),
                None => {}
            }
        }
        for p in root.children().filter(|c| c.has_tag_name("particlesystem")) {
            let named = [txt(p, "name"), txt(p, "texture")].into_iter().flatten().any(|s| s.contains("smoke") || s.contains("stack"));
            if named {
                l.smokes.push(offsets(p.children().find(|c| c.has_tag_name("offsets"))).transform_point3(Vec3::ZERO));
            }
        }
        l
    }
}

/// Whether an object is called a light: not a lighthouse, nor something light grey.
fn light_name(name: &str) -> bool {
    let low = name.to_ascii_lowercase();
    if ["skylight", "daylight", "highlight"].iter().any(|k| low.contains(k)) {
        return false;
    }
    low.match_indices("light").any(|(i, _)| {
        let rest = name[i + 5..].strip_prefix(['s', 'S']).unwrap_or(&name[i + 5..]);
        !rest.starts_with(|c: char| c.is_ascii_lowercase())
    })
}

fn named_colour(low: &str) -> Option<[u8; 3]> {
    [("red", L_RED), ("green", L_GREEN), ("blue", L_BLUE), ("yellow", L_YELLOW), ("white", L_WHITE)].into_iter().find(|(k, _)| low.contains(k)).map(|(_, c)| c)
}

/// The lamp colour nearest a colour; white if it has none.
fn lamp_colour(c: Vec3) -> [u8; 3] {
    let (hi, lo) = (c.max_element(), c.min_element());
    if hi <= 0.0 || (hi - lo) / hi < 0.35 {
        L_WHITE
    } else if c.x == hi {
        if c.y > 0.55 * hi && c.z < c.y { L_YELLOW } else { L_RED }
    } else if c.y == hi {
        L_GREEN
    } else {
        L_BLUE
    }
}

/// An object's separate pieces: their middles and sizes.
fn pieces(o: &crate::fgmodel::AcObj, pts: &[Vec3]) -> Vec<(Vec3, f32)> {
    let mut boxes: Vec<(Vec3, Vec3)> = Vec::new();
    for (_, _, refs) in &o.surfs {
        let at = || refs.iter().filter_map(|r| pts.get(r.0));
        let Some(&p) = at().next() else { continue };
        let (mut lo, mut hi) = at().fold((p, p), |(a, b), q| (a.min(*q), b.max(*q)));
        // (joined with all it touches)
        boxes.retain(|(a, b)| {
            let near = a.cmple(hi + 0.05).all() && b.cmpge(lo - 0.05).all();
            if near {
                (lo, hi) = (lo.min(*a), hi.max(*b));
            }
            !near
        });
        boxes.push((lo, hi));
    }
    boxes.into_iter().map(|(a, b)| ((a + b) * 0.5, (b - a).max_element())).collect()
}

/// The files that a model's file names: an XML's mesh and night pictures, a mesh's textures.
fn parts(name: &str, data: &[u8]) -> Vec<String> {
    let text = String::from_utf8_lossy(data);
    let low = name.to_ascii_lowercase();
    if low.ends_with(".xml") {
        roxmltree::Document::parse(&text).map_or(Vec::new(), |d| mesh_of(&d).into_iter().chain(Lit::of(&d).glow.into_values().filter_map(|g| g.file)).collect())
    } else if low.ends_with(".ac") {
        text.lines().filter_map(|l| Some(l.trim().strip_prefix("texture ")?.trim().trim_matches('"').to_string())).collect()
    } else {
        Vec::new()
    }
}

fn parse_stg(text: &str) -> Vec<Line> {
    let line = |l: &str| {
        let w: Vec<&str> = l.split_whitespace().collect();
        let (file, shared) = match *w.first()? {
            "OBJECT_STATIC" => (*w.get(1)?, false),
            "OBJECT_SHARED" => {
                let path = w.get(1)?;
                (shared(path).or_else(|| path.strip_prefix("Models/").filter(|p| p.starts_with("Effects/") && effect(p).is_some()))?, true)
            }
            _ => return None,
        };
        let n = |i: usize| w.get(i).and_then(|s| s.parse::<f64>().ok()).filter(|v| v.is_finite());
        Some(Line { file: file.into(), shared, lon: n(2)?, lat: n(3)?, elev: n(4)?, heading: n(5)? })
    };
    text.lines().filter_map(line).collect()
}

/// A file of the folder by its bare name: a model cannot point out of it.
fn within(dir: &Path, name: &str) -> Option<PathBuf> {
    let name = name.trim();
    let bare = Path::new(name).file_name()?.to_str()? == name;
    let p = dir.join(name);
    (bare && p.is_file()).then_some(p)
}

struct Placed {
    /// the model's folder and file, to tell one set's objects from another's
    file: PathBuf,
    mesh: u32,
    lat: f64,
    lon: f64,
    elev: f64,
    /// where that is (at `elev`)
    at: DVec3,
    /// how far off it is drawn (m)
    reach: f64,
    /// true bearings of the model's x and y axes (rad)
    ax: f64,
    ay: f64,
}

impl Placed {
    /// The height it stands at (m): on our ground, if that was meant.
    fn height(&self, world: &crate::world::World) -> f64 {
        world.terrain_ground(self.lat.to_radians(), self.lon.to_radians()).map(|g| g.h).filter(|h| (h - self.elev).abs() < SNAP).unwrap_or(self.elev)
    }

    /// Its x, y and z axes in the world.
    fn axes(&self) -> [DVec3; 3] {
        let (e, n, u) = crate::geo::enu(self.at);
        let along = |a: f64| e * a.sin() + n * a.cos();
        [along(self.ax), along(self.ay), u]
    }

    /// A place in the model's own x, y (m), taking the ground as flat around it.
    fn local(&self, lat: f64, lon: f64) -> [f32; 2] {
        let north = (lat - self.lat).to_radians() * crate::geo::R;
        let east = (lon - self.lon).to_radians() * crate::geo::R * self.lat.to_radians().cos();
        [(east * self.ax.sin() + north * self.ax.cos()) as f32, (east * self.ay.sin() + north * self.ay.cos()) as f32]
    }
}

pub struct Set {
    pub pack: Pack,
    placed: Vec<Placed>,
    /// per mesh: its lights
    lamps: Vec<Vec<Lamp>>,
    /// per mesh: its turning parts, each a mesh too
    turning: Vec<Vec<(Turn, u32)>>,
    /// per mesh: where it smokes
    smokes: Vec<Vec<Vec3>>,
    /// per mesh: the cells it stands over
    cover: Vec<HashSet<(i32, i32)>>,
    /// per mesh: the faces (by their first index) over each cell of `HIT_CELL`
    faces: Vec<HashMap<(i32, i32), Vec<u32>>>,
}

/// Whether a picture is a light's halo: as bright as can be, solid in the middle and gone at the corners and edges.
fn halo(img: &image::RgbaImage) -> bool {
    let (w, h) = (img.width() - 1, img.height() - 1);
    let edge = [(0, 0), (w, 0), (0, h), (w, h), (w / 2, 0), (w / 2, h), (0, h / 2), (w, h / 2)];
    img.get_pixel(w / 2, h / 2)[3] > 200
        && edge.iter().all(|&(x, y)| img.get_pixel(x, y)[3] < 128)
        && img.pixels().filter(|p| p[3] > 200).all(|p| p[0].max(p[1]).max(p[2]) > 240)
}

/// Collects the models' materials and textures as they are read.
#[derive(Default)]
struct Builder {
    /// how many layers the GPU takes
    max_layers: usize,
    layers: Vec<(Vec<u8>, Vec<u8>)>,
    mats: Vec<SceneryMat>,
    tex: HashMap<PathBuf, Option<(usize, bool)>>,
    /// the layers that are a light's halo (`halo`)
    halos: HashSet<usize>,
    mat_ids: HashMap<[u32; 12], u32>,
    warn: Vec<String>,
}

impl Builder {
    /// A texture's layer, and whether it has holes.
    fn texture(&mut self, dir: &Path, name: &str) -> Option<(usize, bool)> {
        let key = dir.join(name);
        if let Some(t) = self.tex.get(&key) {
            return *t;
        }
        let img = within(dir, name).and_then(|p| read_texture(&p));
        let got = match img {
            Some(img) if self.layers.len() < self.max_layers => {
                let img = image::imageops::resize(&img, TEX, TEX, image::imageops::FilterType::Triangle);
                let holes = img.pixels().filter(|p| p[3] < 128).count() > (TEX * TEX / 200) as usize;
                if halo(&img) {
                    self.halos.insert(self.layers.len());
                }
                self.layers.push((img.into_raw(), Vec::new()));
                Some((self.layers.len() - 1, holes))
            }
            Some(_) => {
                self.warn.push(format!("{name}: no room for more textures"));
                None
            }
            None => {
                self.warn.push(format!("{name}: texture missing or unreadable"));
                None
            }
        };
        self.tex.insert(key, got);
        got
    }

    /// `glow`: what it shines with at night, and its night picture (layer, how
    /// far from the day's). `night`: it is there at night only.
    fn material(&mut self, rgb: Vec3, tex: Option<(usize, bool)>, glow: Option<(Vec3, usize, [f32; 2])>, night: bool, glass: bool) -> u32 {
        let layer = tex.map_or(-1.0, |t| t.0 as f32);
        // (a texture is drawn as it is: one material each)
        let c = if tex.is_some() { Vec3::ONE } else { rgb };
        let flags = (glass as u32 + 2 * tex.is_some_and(|t| t.1) as u32 + 16 * glow.is_some() as u32 + 32 * night as u32) as f32;
        let (light, at, shift) = glow.unwrap_or_default();
        let emit = [light.x, light.y, light.z, if glow.is_some() { GLOW } else { 0.0 }];
        let q = [at as f32, flags, shift[0], shift[1]];
        let key = [c.x, c.y, c.z, layer, emit[0], emit[1], emit[2], emit[3], q[0], q[1], q[2], q[3]].map(f32::to_bits);
        if let Some(m) = self.mat_ids.get(&key) {
            return *m;
        }
        if self.mats.len() >= crate::render::SC_MATS {
            return 0;
        }
        let lin = |v: f32| srgb_to_linear(v.clamp(0.0, 1.0));
        self.mats.push(SceneryMat { base: [lin(c.x), lin(c.y), lin(c.z), 1.0], p: [if glass { 0.08 } else { 0.8 }, 0.0, 1.0, layer], emit, q });
        self.mat_ids.insert(key, self.mats.len() as u32 - 1);
        self.mats.len() as u32 - 1
    }

    /// A model file: the AC3D mesh, or the XML that names one.
    fn model(&mut self, dir: &Path, file: &str) -> Result<Model, String> {
        let path = within(dir, file).ok_or("not in the folder")?;
        let (ac_path, off, lit) = if file.to_ascii_lowercase().ends_with(".xml") {
            let text = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
            let doc = roxmltree::Document::parse(&text).map_err(|e| e.to_string())?;
            let ac = mesh_of(&doc).ok_or("names no mesh")?;
            let off = doc.root_element().children().find(|c| c.has_tag_name("offsets"));
            (within(dir, &ac).ok_or_else(|| format!("{ac} is not in the folder"))?, offsets(off), Lit::of(&doc))
        } else {
            (path, Mat4::IDENTITY, Lit::default())
        };
        let bytes = std::fs::read(&ac_path).map_err(|e| e.to_string())?;
        let ac = parse_ac(&String::from_utf8_lossy(&bytes))?;
        let xf = off * AC_TO_FG;
        // (what stands still comes first)
        let mut pieces_of: Vec<(Option<Turn>, Vec<SceneryVertex>, Vec<u32>)> = vec![(None, Vec::new(), Vec::new())];
        let mut lamps: Vec<Lamp> = lit.lamps.iter().map(|l| Lamp { at: off.transform_point3(l.at), ..l.clone() }).collect();
        let mut pictures: HashMap<&str, Option<image::RgbaImage>> = HashMap::new();
        // Where the pictures of lights lie in the mesh. Several on one spot, or one at
        // the origin, wait for an XML to put them in their places.
        let middle = |v: &[Vec3]| v.iter().sum::<Vec3>() / v.len().max(1) as f32;
        let flat = |v: &[Vec3]| v.iter().fold(Vec3::MIN, |m, p| m.max(*p)).cmplt(v.iter().fold(Vec3::MAX, |m, p| m.min(*p)) + 0.01).any();
        let pictured: Vec<Vec3> = ac.objs.iter().filter(|o| light_name(&o.name) && o.texture.is_some() && !o.verts.is_empty() && (o.surfs.len() == 1 || flat(&o.verts))).map(|o| middle(&o.verts)).collect();
        for o in &ac.objs {
            let pts: Vec<Vec3> = o.verts.iter().map(|v| xf.transform_point3(*v)).collect();
            if pts.is_empty() {
                continue;
            }
            // Its own name and those of the groups it is in: an animation of a group is its too.
            let names: Vec<&str> = std::iter::successors(Some(o), |o| o.parent.map(|p| &ac.objs[p])).map(|o| o.name.as_str()).collect();
            let any = |set: &HashSet<String>| names.iter().any(|n| set.contains(*n));
            if any(&lit.hidden) {
                continue;
            }
            let (called, timed, night) = (light_name(&o.name), any(&lit.timed), any(&lit.night));
            let parts = if called { pieces(o, &pts) } else { Vec::new() };
            let small = !parts.is_empty() && parts.iter().all(|p| p.1 < LAMP);
            // A picture of a light's glow: the light itself takes its place.
            let turns = any(&lit.billboard) && (timed || night || called);
            let picture = turns || small && o.texture.is_some() && (o.surfs.len() == 1 || flat(&o.verts));
            let mut glow = names.iter().find_map(|n| lit.glow.get(*n)).cloned();
            if picture || small {
                let mat = o.surfs.first().and_then(|s| ac.mats.get(s.0));
                let emis = mat.map_or(Vec3::ZERO, |m| m.emis);
                let col = named_colour(&o.name.to_ascii_lowercase()).unwrap_or_else(|| {
                    if lamp_colour(emis) != L_WHITE {
                        return lamp_colour(emis);
                    }
                    let seen = o.texture.as_deref().and_then(|t| pictures.entry(t).or_insert_with(|| within(dir, t).and_then(|p| read_texture(&p))).as_ref()).map(|i| mean(i, o));
                    lamp_colour(seen.unwrap_or(mat.map_or(Vec3::ONE, |m| m.rgb)))
                });
                let fx = if timed { BY_TURNS } else { STEADY };
                let mut add = |at: Vec3| {
                    // (FlightGear's ships draw one light as three pictures)
                    if !lamps.iter().any(|l| l.col == col && l.at.distance(at) < LAMP) {
                        lamps.push(Lamp { at, col, inten: if timed { 110.0 } else { 60.0 }, fx });
                    }
                };
                if picture {
                    let by: Vec<Vec3> = names.iter().filter_map(|n| lit.moved.get(*n)).copied().collect();
                    let m = middle(&o.verts);
                    let left = m.length() < 0.6 || pictured.iter().filter(|p| p.distance(m) < 0.1).count() > 1;
                    if !by.is_empty() || turns || !left {
                        add(middle(&pts) + off.transform_vector3(by.iter().sum()));
                    }
                    continue;
                }
                parts.iter().for_each(|p| add(p.0));
                let light = Vec3::from(col.map(|c| srgb_to_linear(c as f32 / 255.0)));
                glow.get_or_insert(Glow { light, ..Default::default() });
            }
            let tex = o.texture.as_deref().filter(|t| !t.is_empty()).and_then(|t| self.texture(dir, t));
            // (the tanker's deck wears its starboard light's picture, which
            // leaves most of it see-through: its own colour instead)
            let size = pts.iter().fold(Vec3::MIN, |m, p| m.max(*p)) - pts.iter().fold(Vec3::MAX, |m, p| m.min(*p));
            let tex = tex.filter(|t| size.max_element() < HALO || !self.halos.contains(&t.0));
            let turn = names.iter().find_map(|n| lit.turns.get(*n)).copied();
            let k = pieces_of.iter().position(|p| p.0 == turn).unwrap_or_else(|| {
                pieces_of.push((turn, Vec::new(), Vec::new()));
                pieces_of.len() - 1
            });
            let (_, verts, idx) = &mut pieces_of[k];
            let by_night = glow.as_ref().and_then(|g| g.file.as_deref()).and_then(|t| self.texture(dir, t));
            let usable = |s: &&(usize, u32, Vec<(usize, f32, f32)>)| s.1 & 0xf == 0 && s.2.len() >= 3 && s.2.iter().all(|r| r.0 < pts.len());
            let mut smooth = vec![Vec3::ZERO; pts.len()];
            for (_, flags, refs) in o.surfs.iter().filter(usable) {
                if flags & 0x10 != 0 {
                    let n = normal(&pts, refs);
                    refs.iter().for_each(|r| smooth[r.0] += n);
                }
            }
            let cos_crease = o.crease.clamp(0.0, 180.0).to_radians().cos();
            for (mi, flags, refs) in o.surfs.iter().filter(usable) {
                let face = normal(&pts, refs);
                if face == Vec3::ZERO {
                    continue;
                }
                let m = ac.mats.get(*mi);
                // (what is there at night only shines by its material)
                let own = m.map(|m| m.emis).filter(|e| night && *e != Vec3::ZERO);
                // (its night picture missing, it stays dark rather than shine as by day)
                let shine = glow.as_ref().filter(|g| g.file.is_none() || by_night.is_some()).map(|g| (g.light, by_night.or(tex).map_or(0, |t| t.0), g.shift)).or(own.map(|e| (e, tex.map_or(0, |t| t.0), [0.0; 2])));
                // (nothing is seen through: windows, in the scenery's own glass; not
                // what lies flat, as a helipad's markings)
                let glass = m.is_some_and(|m| m.trans >= 0.1) && shine.is_none() && !night && !tex.is_some_and(|t| t.1) && face.z < 0.95;
                let mat = self.material(m.map_or(Vec3::ONE, |m| m.rgb), tex, shine, night, glass);
                let base = verts.len() as u32;
                for r in refs {
                    let s = smooth[r.0].normalize_or_zero();
                    let n = if flags & 0x10 != 0 && s.dot(face) >= cos_crease { s } else { face };
                    let b = |v: f32| (v * 127.0).round() as i8;
                    let uv = [r.1 * o.texrep[0] + o.texoff[0], 1.0 - (r.2 * o.texrep[1] + o.texoff[1])];
                    // (no tangent: the shader then keeps the vertex normal)
                    verts.push(SceneryVertex { pos: pts[r.0].into(), nrm: [b(n.x), b(n.y), b(n.z), 127], tan: [0; 4], uv, mat });
                }
                idx.extend(triangles(&pts, refs, face).into_iter().map(|i| base + i as u32));
            }
        }
        if pieces_of.iter().all(|p| p.2.is_empty()) {
            return Err("has nothing in it".into());
        }
        let mut made = pieces_of.into_iter().map(|(turn, verts, idx)| {
            let radius = verts.iter().map(|v| Vec3::from(v.pos).length()).fold(0.0, f32::max);
            (turn, PackMesh { name: file.into(), radius, verts, idx })
        });
        let mut mesh = made.next().expect("the still part").1;
        let turning: Vec<(Turn, PackMesh)> = made.filter_map(|(t, m)| Some((t?, m))).map(|(t, m)| (Turn { at: off.transform_point3(t.at), axis: off.transform_vector3(t.axis).normalize(), ..t }, m)).collect();
        mesh.radius = turning.iter().fold(mesh.radius, |r, t| r.max(t.1.radius));
        let smokes = lit.smokes.iter().map(|p| off.transform_point3(*p)).collect();
        Ok(Model { mesh, turning, lamps, smokes })
    }
}

/// The colour of the part of a picture that an object shows, by how solid it is there.
fn mean(img: &image::RgbaImage, o: &crate::fgmodel::AcObj) -> Vec3 {
    let (mut lo, mut hi) = (glam::Vec2::MAX, glam::Vec2::MIN);
    for r in o.surfs.iter().flat_map(|s| &s.2) {
        let uv = glam::Vec2::new(r.1 * o.texrep[0] + o.texoff[0], 1.0 - (r.2 * o.texrep[1] + o.texoff[1]));
        (lo, hi) = (lo.min(uv), hi.max(uv));
    }
    const N: u32 = 16;
    let (mut sum, mut all) = (Vec3::ZERO, 0.0);
    for k in 0..N * N {
        let uv = lo + (hi - lo) * glam::Vec2::new((k % N) as f32 + 0.5, (k / N) as f32 + 0.5) / N as f32;
        let at = |v: f32, n: u32| ((v.rem_euclid(1.0) * n as f32) as u32).min(n - 1);
        let p = img.get_pixel(at(uv.x, img.width()), at(uv.y, img.height()));
        sum += Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32) * p[3] as f32;
        all += p[3] as f32;
    }
    sum / all.max(1.0) / 255.0
}

/// A polygon's normal (Newell).
fn normal(pts: &[Vec3], refs: &[(usize, f32, f32)]) -> Vec3 {
    let n = (0..refs.len()).fold(Vec3::ZERO, |n, i| {
        let (p, q) = (pts[refs[i].0], pts[refs[(i + 1) % refs.len()].0]);
        n + Vec3::new((p.y - q.y) * (p.z + q.z), (p.z - q.z) * (p.x + q.x), (p.x - q.x) * (p.y + q.y))
    });
    n.normalize_or_zero()
}

/// A polygon's triangles, as places in `refs`; it need not be convex.
fn triangles(pts: &[Vec3], refs: &[(usize, f32, f32)], n: Vec3) -> Vec<usize> {
    if refs.len() > 3 {
        let (u, v) = n.any_orthonormal_pair();
        let flat: Vec<f32> = refs.iter().flat_map(|r| [pts[r.0].dot(u), pts[r.0].dot(v)]).collect();
        if let Ok(t) = earcutr::earcut(&flat, &[], 2)
            && !t.is_empty()
        {
            return t;
        }
    }
    (1..refs.len() - 1).flat_map(|k| [0, k, k + 1]).collect()
}

fn cell(p: [f32; 2]) -> (i32, i32) {
    ((p[0] / CELL).floor() as i32, (p[1] / CELL).floor() as i32)
}

/// The cells under a mesh's faces that stand clear of the ground.
fn cover(m: &PackMesh) -> HashSet<(i32, i32)> {
    let mut out = HashSet::new();
    for t in m.idx.chunks_exact(3) {
        let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(m.verts[t[k] as usize].pos));
        if a.z.max(b.z).max(c.z) < MASK_H {
            continue;
        }
        let area = (b - a).truncate().perp_dot((c - a).truncate());
        let (lo, hi) = (a.min(b).min(c), a.max(b).max(c));
        // (upright, or absurdly large: a wall, a backdrop)
        if area.abs() < 1e-3 || (hi - lo).truncate().max_element() > 2_000.0 {
            continue;
        }
        let ((x0, y0), (x1, y1)) = (cell([lo.x, lo.y]), cell([hi.x, hi.y]));
        for y in y0..=y1 {
            for x in x0..=x1 {
                let p = glam::Vec2::new(x as f32 + 0.5, y as f32 + 0.5) * CELL;
                let w = |q: Vec3, r: Vec3| (r - q).truncate().perp_dot(p - q.truncate()) / area;
                if w(a, b) >= 0.0 && w(b, c) >= 0.0 && w(c, a) >= 0.0 {
                    out.insert((x, y));
                }
            }
        }
    }
    out
}

/// The faces over each cell, but for those down on the ground (aprons, kerbs).
fn faces(m: &PackMesh) -> HashMap<(i32, i32), Vec<u32>> {
    let mut out: HashMap<_, Vec<u32>> = HashMap::new();
    for (k, t) in m.idx.chunks_exact(3).enumerate() {
        let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(m.verts[t[k] as usize].pos));
        let (lo, hi) = (a.min(b).min(c), a.max(b).max(c));
        if hi.z < MASK_H || (hi - lo).truncate().max_element() > 2_000.0 {
            continue;
        }
        for y in hit_cell(lo.y)..=hit_cell(hi.y) {
            for x in hit_cell(lo.x)..=hit_cell(hi.x) {
                out.entry((x, y)).or_default().push(k as u32 * 3);
            }
        }
    }
    out
}

fn hit_cell(v: f32) -> i32 {
    (v / HIT_CELL).floor() as i32
}

/// Where along a to b (0..1) a line goes through a triangle (Moller, Trumbore).
fn through(a: Vec3, b: Vec3, t: [Vec3; 3]) -> Option<f32> {
    let (d, e1, e2) = (b - a, t[1] - t[0], t[2] - t[0]);
    let p = d.cross(e2);
    let det = e1.dot(p);
    if det.abs() < 1e-9 {
        return None;
    }
    let s = a - t[0];
    let u = s.dot(p) / det;
    let q = s.cross(e1);
    let (v, k) = (d.dot(q) / det, e2.dot(q) / det);
    (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && (0.0..=1.0).contains(&k)).then_some(k)
}

/// The lists of objects in a tile's folder.
fn lists(dir: &Path) -> Vec<Line> {
    // (a tile of open sea has no folder)
    let Ok(rd) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut stgs: Vec<PathBuf> = rd.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("stg"))).collect();
    stgs.sort();
    stgs.iter().filter_map(|p| std::fs::read(p).ok()).flat_map(|b| parse_stg(&String::from_utf8_lossy(&b))).collect()
}

/// Read the folders' models, the landmarks before the shared ones (`models`
/// is their folder), and the ones nearest `near` (lat, lon in degrees) first:
/// they get the texture layers if there are too few for all.
fn load(dirs: &[PathBuf], models: &Path, near: (f64, f64), max_layers: usize) -> Result<Set, String> {
    let t0 = std::time::Instant::now();
    let mut lines: Vec<(PathBuf, Line)> = Vec::new();
    for dir in dirs {
        for mut l in lists(dir) {
            let dir = match l.file.rsplit_once('/').filter(|_| l.shared) {
                Some((folder, name)) => {
                    let d = models.join(folder);
                    l.file = name.to_string();
                    d
                }
                None => dir.clone(),
            };
            // (the same model listed twice on the same spot would flicker)
            if !lines.iter().any(|(_, k)| k.file == l.file && (k.lat - l.lat).abs() < 1e-5 && (k.lon - l.lon).abs() < 1e-5) {
                lines.push((dir, l));
            }
        }
    }
    let off = |l: &Line| (l.lat - near.0).hypot((l.lon - near.1) * near.0.to_radians().cos());
    lines.sort_by(|a, b| a.1.shared.cmp(&b.1.shared).then(off(&a.1).total_cmp(&off(&b.1))));
    let mut b = Builder { max_layers, ..Default::default() };
    let mut ids: HashMap<PathBuf, Option<u32>> = HashMap::new();
    let (mut meshes, mut lamps, mut turning, mut smokes, mut placed) = (Vec::<PackMesh>::new(), Vec::new(), Vec::<Vec<(Turn, u32)>>::new(), Vec::new(), Vec::new());
    for (dir, l) in &lines {
        let fx = if l.shared && dir.ends_with("Effects") { effect(&format!("Effects/{}", l.file)) } else { None };
        let bare = fx.is_some();
        let id = *ids.entry(dir.join(&l.file)).or_insert_with(|| {
            let made = match fx {
                Some(e) => {
                    let (at, mesh) = (Vec3::ZERO, PackMesh { name: l.file.clone(), radius: 0.0, verts: Vec::new(), idx: Vec::new() });
                    let (lamps, smokes) = match e {
                        Effect::Lamp(col, inten, fx) => (vec![Lamp { at, col, inten, fx }], vec![]),
                        Effect::Smoke => (vec![], vec![at]),
                    };
                    Ok(Model { mesh, turning: Vec::new(), lamps, smokes })
                }
                None => b.model(dir, &l.file),
            };
            match made {
                Ok(m) => {
                    let id = meshes.len() as u32;
                    meshes.push(m.mesh);
                    lamps.push(m.lamps);
                    smokes.push(m.smokes);
                    turning.push(Vec::new());
                    for (t, part) in m.turning {
                        turning[id as usize].push((t, meshes.len() as u32));
                        meshes.push(part);
                        lamps.push(Vec::new());
                        smokes.push(Vec::new());
                        turning.push(Vec::new());
                    }
                    Some(id)
                }
                Err(e) => {
                    b.warn.push(format!("{}: {e}", l.file));
                    None
                }
            }
        });
        if let Some(mesh) = id {
            let at = crate::geo::lla_to_pos(l.lat.to_radians(), l.lon.to_radians(), l.elev);
            let reach = if bare { LAMPS_TO as f64 } else if l.shared { (meshes[mesh as usize].radius as f64 * SHARED_REACH).min(REACH) } else { REACH };
            placed.push(Placed { at, reach, file: dir.join(&l.file), mesh, lat: l.lat, lon: l.lon, elev: l.elev, ax: (180.0 - l.heading).to_radians(), ay: (90.0 - l.heading).to_radians() });
        }
    }
    for w in &b.warn {
        log::warn!("FlightGear scenery: {w}");
    }
    if meshes.iter().all(|m| m.idx.is_empty()) {
        return Err("no models found".into());
    }
    let tris: usize = meshes.iter().map(|m| m.idx.len() / 3).sum();
    log::info!("FlightGear scenery: {} objects of {} models, {tris} triangles, {} textures, {} materials, {} lights, read in {:.0} ms", placed.len(), meshes.len(), b.layers.len(), b.mats.len(), placed.iter().map(|p| lamps[p.mesh as usize].len()).sum::<usize>(), t0.elapsed().as_secs_f64() * 1000.0);
    let cover = meshes.iter().map(cover).collect();
    let faces = meshes.iter().map(faces).collect();
    let pack = Pack { icao: "fg", lat: 0.0, lon: 0.0, elev: 0.0, flags: 0, tex_size: TEX, layers: b.layers, mats: b.mats, meshes, insts: Vec::new(), floods: Vec::new(), masks: Vec::new(), ground: Vec::new(), mesh_base: 0 };
    Ok(Set { pack, placed, lamps, turning, smokes, cover, faces })
}

/// The models standing in the world now (the renderer holds the same set).
static SET: RwLock<Option<Arc<Set>>> = RwLock::new(None);

pub fn set() -> Option<Arc<Set>> {
    SET.read().clone()
}

/// Tiles this near the aircraft are read in (m); those read stay until they
/// are `LEAVE` away, so that turning about on a border does not swap them.
const COME: f64 = 30_000.0;
const LEAVE: f64 = 50_000.0;
/// How long until files that did not come are asked for again (s).
const AGAIN: u64 = 60;

/// The tiles within `r` metres of a place, its own first.
fn tiles_near(lat: f64, lon: f64, r: f64) -> Vec<Tile> {
    let dlat = (r / crate::geo::R).to_degrees();
    let dlon = (dlat / lat.to_radians().cos().max(0.05)).min(2.0);
    let mut out = vec![Tile::at(lat, lon)];
    for i in -2..=2 {
        for j in -2..=2 {
            let t = Tile::at((lat + dlat * i as f64 / 2.0).clamp(-89.9, 89.9), lon + dlon * j as f64 / 2.0);
            if !out.contains(&t) {
                out.push(t);
            }
        }
    }
    out
}

#[derive(Default)]
struct Want {
    /// counts the changes, so that work begun for an older wish is dropped
    n: u64,
    tiles: Vec<Tile>,
    near: (f64, f64),
}

type Made = Option<(Set, SceneryGpu)>;

/// Asks a thread for the models round the aircraft and hands over what it made.
pub struct Stream {
    want: Arc<(Mutex<Want>, Condvar)>,
    rx: crossbeam_channel::Receiver<(u64, Made)>,
    asked: Vec<Tile>,
    n: u64,
}

impl Stream {
    pub fn new(r: &Renderer, net: crate::fetch::Fetcher) -> Stream {
        let want: Arc<(Mutex<Want>, Condvar)> = Default::default();
        let (tx, rx) = crossbeam_channel::unbounded();
        let (w, maker) = (want.clone(), r.scenery_maker());
        let spawned = std::thread::Builder::new().name("fg scenery".into()).spawn(move || work(&w, &net, &tx, maker.max_layers(), |s| maker.make(&[&s.pack])));
        if let Err(e) = spawned {
            log::error!("FlightGear scenery: {e}");
        }
        Stream { want, rx, asked: Vec::new(), n: 0 }
    }

    /// Once a frame: ask for the tiles round `pos` (`None`: switched off), and
    /// take a finished set. Returns the places (position, radius in m) where a
    /// model came or went: the buildings there are to be made again.
    pub fn step(&mut self, r: &mut Renderer, pos: Option<DVec3>) -> Vec<(DVec3, f64)> {
        let (mut tiles, mut near) = (Vec::new(), (0.0, 0.0));
        if let Some(p) = pos {
            let (lat, lon, _) = crate::geo::pos_to_lla(p);
            near = (lat.to_degrees(), lon.to_degrees());
            tiles = tiles_near(near.0, near.1, COME);
            let keep = tiles_near(near.0, near.1, LEAVE);
            tiles.extend(self.asked.iter().filter(|t| keep.contains(t)).filter(|t| !tiles.contains(t)).copied().collect::<Vec<_>>());
        }
        let same = tiles.len() == self.asked.len() && tiles.iter().all(|t| self.asked.contains(t));
        if !same {
            self.n += 1;
            self.asked = tiles.clone();
            *self.want.0.lock() = Want { n: self.n, tiles, near };
            self.want.1.notify_all();
        }
        let mut changed = Vec::new();
        while let Ok((n, made)) = self.rx.try_recv() {
            // (made for a wish since changed: the next is on its way)
            if n != self.n {
                continue;
            }
            let old = set();
            let (new, gpu) = match made {
                Some((s, g)) => (Some(Arc::new(s)), Some(g)),
                None => (None, None),
            };
            changed.extend(differences(old.as_deref(), new.as_deref()));
            r.set_fg(gpu);
            *SET.write() = new;
        }
        changed
    }
}

/// Where the objects of only one of two sets stand, and their radii (m).
fn differences(a: Option<&Set>, b: Option<&Set>) -> Vec<(DVec3, f64)> {
    let spots = |s: Option<&Set>| -> HashMap<(PathBuf, u64, u64), (DVec3, f64)> {
        s.iter().flat_map(|s| s.placed.iter().filter(|p| s.pack.meshes[p.mesh as usize].radius > 0.0).map(|p| {
            ((p.file.clone(), p.lat.to_bits(), p.lon.to_bits()), (p.at, s.pack.meshes[p.mesh as usize].radius as f64))
        })).collect()
    };
    let (a, b) = (spots(a), spots(b));
    a.iter().filter(|(k, _)| !b.contains_key(*k)).chain(b.iter().filter(|(k, _)| !a.contains_key(*k))).map(|(_, v)| *v).collect()
}

/// The thread: waits for a wish, brings its tiles up to date, reads them all.
fn work(want: &(Mutex<Want>, Condvar), net: &crate::fetch::Fetcher, tx: &crossbeam_channel::Sender<(u64, Made)>, max_layers: usize, gpu: impl Fn(&Set) -> Option<SceneryGpu>) {
    let mut done = 0;
    let mut synced: HashSet<Tile> = HashSet::new();
    let mut servers: Vec<String> = Vec::new();
    let mut common = fgsync::Shared::default();
    // the tiles whose files did not all come
    let mut retry = false;
    loop {
        let (n, tiles, near) = {
            let mut w = want.0.lock();
            while w.n == done {
                if !retry {
                    want.1.wait(&mut w);
                } else if want.1.wait_for(&mut w, std::time::Duration::from_secs(AGAIN)).timed_out() {
                    break;
                }
            }
            (w.n, w.tiles.clone(), w.near)
        };
        let again = n == done;
        done = n;
        retry = false;
        let current = || want.0.lock().n == n;
        let make = |dirs: &[PathBuf], models: &Path| -> Made {
            let mut s = load(dirs, models, near, max_layers).map_err(|e| log::info!("FlightGear scenery: {e}")).ok()?;
            let g = gpu(&s)?;
            // (on the GPU now: hundreds of MB not to hold twice)
            s.pack.layers = Vec::new();
            Some((s, g))
        };
        if tiles.is_empty() {
            if tx.send((n, None)).is_err() {
                return;
            }
            continue;
        }
        if let Some(dir) = DIR.get() {
            if tx.send((n, make(std::slice::from_ref(dir), &dir.join("Models")))).is_err() {
                return;
            }
            continue;
        }
        let mut news = !again;
        for t in &tiles {
            if synced.contains(t) || !current() {
                continue;
            }
            // (asked for until the domain answers: the reserve alone is one)
            if servers.len() < 2 && !net.offline {
                servers = fgsync::servers();
            }
            match fgsync::sync(net, &servers, *t, &current) {
                Ok(true) => {
                    synced.insert(*t);
                    news = true;
                }
                Ok(false) => retry = true,
                Err(e) => {
                    // (what an earlier flight downloaded is used as it is)
                    log::warn!("FlightGear scenery {}: {e}", t.path());
                    retry = true;
                }
            }
        }
        let dirs: Vec<PathBuf> = tiles.iter().map(|t| fgsync::folder(&net.root, *t)).collect();
        if !net.offline && current() {
            let mut files: Vec<String> = dirs.iter().flat_map(|d| lists(d)).filter(|l| l.shared && !l.file.starts_with("Effects/")).map(|l| l.file).collect();
            files.sort();
            files.dedup();
            let (new, whole) = common.sync(net, &servers, &files, &current, &parts);
            news |= new;
            retry |= !whole;
        }
        retry &= !net.offline;
        if !news || !current() {
            continue;
        }
        if tx.send((n, make(&dirs, &fgsync::models(&net.root)))).is_err() {
            return;
        }
    }
}

impl Set {
    /// The share of an outline (lat, lon in degrees) that the models stand over.
    fn covered(&self, ring: &[(f64, f64)]) -> f32 {
        let lo = ring.iter().fold((f64::MAX, f64::MAX), |a, p| (a.0.min(p.0), a.1.min(p.1)));
        let hi = ring.iter().fold((f64::MIN, f64::MIN), |a, p| (a.0.max(p.0), a.1.max(p.1)));
        let mid = ((lo.0 + hi.0) * 0.5, (lo.1 + hi.1) * 0.5);
        let half = (hi.0 - lo.0).max(hi.1 - lo.1).to_radians() * crate::geo::R;
        let near: Vec<&Placed> = self.placed.iter().filter(|p| {
            // (thousands of them: most are ruled out by latitude alone)
            if (mid.0 - p.lat).abs().to_radians() * crate::geo::R > self.pack.meshes[p.mesh as usize].radius as f64 + half {
                return false;
            }
            let [x, y] = p.local(mid.0, mid.1);
            (x.hypot(y) as f64) < self.pack.meshes[p.mesh as usize].radius as f64 + half
        }).collect();
        if near.is_empty() {
            return 0.0;
        }
        let flat: Vec<[f32; 2]> = ring.iter().map(|p| [((p.1 - lo.1) / (hi.1 - lo.1).max(1e-12)) as f32, ((p.0 - lo.0) / (hi.0 - lo.0).max(1e-12)) as f32]).collect();
        const N: usize = 16;
        let (mut all, mut hit) = (0, 0);
        for k in 0..N * N {
            let (u, v) = (((k % N) as f32 + 0.5) / N as f32, ((k / N) as f32 + 0.5) / N as f32);
            if !crate::buildings::point_in_ring([u, v], &flat) {
                continue;
            }
            all += 1;
            let (la, lo) = (lo.0 + (hi.0 - lo.0) * v as f64, lo.1 + (hi.1 - lo.1) * u as f64);
            hit += near.iter().any(|p| self.cover[p.mesh as usize].contains(&cell(p.local(la, lo)))) as usize;
        }
        hit as f32 / all.max(1) as f32
    }

    /// Which of a tile's buildings (outlines in lat, lon, degrees; heights, m) give
    /// way to a model: those under one, and the double of a landmark put beside its
    /// true place. Collserola's tower stands some way from OSM's, in a wood.
    pub fn mask(&self, rings: &[Vec<(f64, f64)>], tops: &[f32]) -> Vec<bool> {
        let mut out: Vec<bool> = rings.iter().map(|r| self.masked(r)).collect();
        // (only among the tall: few places have two towers of a height so near)
        let tall: Vec<(usize, (f64, f64))> = (0..rings.len()).filter(|&i| tops[i] >= TALL * 0.6 && !rings[i].is_empty()).map(|i| {
            let n = rings[i].len() as f64;
            (i, rings[i].iter().fold((0.0, 0.0), |a, p| (a.0 + p.0 / n, a.1 + p.1 / n)))
        }).collect();
        if tall.is_empty() {
            return out;
        }
        for p in &self.placed {
            let off = |c: (f64, f64)| { let [x, y] = p.local(c.0, c.1); x.hypot(y) };
            if !tall.iter().any(|(_, c)| off(*c) < ASTRAY) {
                continue;
            }
            let top = self.pack.meshes[p.mesh as usize].verts.iter().fold(0.0f32, |h, v| h.max(v.pos[2]));
            if top < TALL {
                continue;
            }
            let near: Vec<_> = tall.iter().filter(|(i, c)| off(*c) < ASTRAY && (0.6..1.6).contains(&(tops[*i] / top))).collect();
            // (it stands over its own building: a neighbour is another)
            if near.iter().any(|(i, _)| out[*i]) {
                continue;
            }
            if let Some((_, c)) = near.iter().min_by(|a, b| off(a.1).total_cmp(&off(b.1))) {
                // all the parts the map draws it in
                let at = p.local(c.0, c.1);
                for (i, c) in &tall {
                    let q = p.local(c.0, c.1);
                    out[*i] |= (q[0] - at[0]).hypot(q[1] - at[1]) < 15.0;
                }
            }
        }
        out
    }

    /// Whether OSM's building with this outline (lat, lon in degrees) gives way to a model.
    fn masked(&self, ring: &[(f64, f64)]) -> bool {
        self.covered(ring) > MASK_SHARE
    }

    /// Where any of these lines goes through a model. `height`: what a model
    /// stands at (`Placed::height` in the game).
    fn hit_at(&self, lines: &[(DVec3, DVec3)], height: impl Fn(&Placed) -> f64) -> Option<(DVec3, &str)> {
        let c = lines.first()?.0;
        let size = lines.iter().map(|l| (l.0 - c).length().max((l.1 - c).length())).fold(0.0, f64::max);
        for p in &self.placed {
            let m = &self.pack.meshes[p.mesh as usize];
            if (p.at - c).length() > m.radius as f64 + size + SNAP {
                continue;
            }
            let ax = p.axes();
            let foot = p.at + ax[2] * (height(p) - p.elev);
            let local = |q: DVec3| Vec3::from(ax.map(|a| (q - foot).dot(a) as f32));
            for &(from, to) in lines {
                let (a, b) = (local(from), local(to));
                let (lo, hi) = (a.min(b), a.max(b));
                for y in hit_cell(lo.y)..=hit_cell(hi.y) {
                    for x in hit_cell(lo.x)..=hit_cell(hi.x) {
                        for &f in self.faces[p.mesh as usize].get(&(x, y)).into_iter().flatten() {
                            let t = [0, 1, 2].map(|k| Vec3::from(m.verts[m.idx[f as usize + k] as usize].pos));
                            if let Some(k) = through(a, b, t) {
                                return Some((from + (to - from) * k as f64, &m.name));
                            }
                        }
                    }
                }
            }
        }
        None
    }

    /// Where an aircraft at `pos` has flown into a model: along its fuselage,
    /// its wing or its fin, or on the way its ends took since the last step
    /// (`moved`). `hard`: its ends in the body frame (`Spec::hard`).
    pub fn hit(&self, pos: DVec3, rot: glam::DQuat, moved: DVec3, hard: &[DVec3; 7], world: &crate::world::World) -> Option<DVec3> {
        let [nose, left, right, tail, fin, belly, _] = hard.map(|p| pos + rot * p);
        let (p, name) = self.hit_at(&[(pos - moved, pos), (nose, tail), (left, pos), (pos, right), (tail, fin), (nose - moved, nose), (left - moved, left), (right - moved, right), (fin - moved, fin), (belly - moved, belly)], |p| p.height(world))?;
        log::info!("flew into FlightGear's {name}");
        Some(p)
    }
}

/// Where the models near `cam` smoke.
pub fn funnels(cam: DVec3, reach: f64, world: &crate::world::World) -> Vec<DVec3> {
    let Some(s) = set() else { return Vec::new() };
    let near = s.placed.iter().filter(|p| !s.smokes[p.mesh as usize].is_empty() && p.at.distance(cam) < reach);
    near.flat_map(|p| {
        let ax = p.axes();
        let foot = p.at + ax[2] * (p.height(world) - p.elev);
        s.smokes[p.mesh as usize].iter().map(move |q| foot + ax[0] * q.x as f64 + ax[1] * q.y as f64 + ax[2] * q.z as f64)
    }).collect()
}

/// The models in view, for `Frame::fg`, and their lights. `time`: seconds of flight.
pub fn instances(cam: DVec3, time: f64, world: &crate::world::World, out: &mut Vec<(u32, Inst)>, lights: &mut Vec<Light>) {
    let Some(s) = set() else { return };
    let mut lit = Vec::new();
    for (k, p) in s.placed.iter().enumerate() {
        let r = s.pack.meshes[p.mesh as usize].radius as f64;
        if (p.at - cam).length() > p.reach + r || !world.in_view(p.at - cam, r + SNAP) {
            continue;
        }
        let ax = p.axes();
        let o = (p.at + ax[2] * (p.height(world) - p.elev) - cam).as_vec3();
        let [x, y, z] = ax.map(|a| a.as_vec3());
        let rnd = ((k as u32).wrapping_mul(2_654_435_761) >> 8) as f32 / 16_777_216.0;
        for l in &s.lamps[p.mesh as usize] {
            let at = o + x * l.at.x + y * l.at.y + z * l.at.z;
            if at.length() < LAMPS_TO {
                // (the blinking ones not all together)
                let fx = [l.fx[0], (rnd * 255.0) as u8, l.fx[2], l.fx[3]];
                lit.push((at.length(), Light { pos: at.into(), inten: l.inten, dir: [0.0; 3], spread: 0.0, col: [l.col[0], l.col[1], l.col[2], 0], fx }));
            }
        }
        let inst = |x: Vec3, y: Vec3, z: Vec3, o: Vec3| Inst { m: [[x.x, y.x, z.x, o.x], [x.y, y.y, z.y, o.y], [x.z, y.z, z.z, o.z]], tint: [1.0, 1.0, 1.0, 0.0], ext: [0.0, rnd, 0.0, 1.0] };
        if !s.pack.meshes[p.mesh as usize].idx.is_empty() {
            out.push((p.mesh, inst(x, y, z, o)));
        }
        for (t, mesh) in &s.turning[p.mesh as usize] {
            let r = Mat4::from_translation(t.at) * Mat4::from_axis_angle(t.axis, (time * t.rate as f64).rem_euclid(std::f64::consts::TAU) as f32) * Mat4::from_translation(-t.at);
            let m = Mat4::from_cols(x.extend(0.0), y.extend(0.0), z.extend(0.0), o.extend(1.0)) * r;
            out.push((*mesh, inst(m.x_axis.truncate(), m.y_axis.truncate(), m.z_axis.truncate(), m.w_axis.truncate())));
        }
    }
    nearest(&mut lit, MAX_LAMPS);
    lights.extend(lit.into_iter().map(|l| l.1));
}

/// Keeps the `n` nearest of some lights (distance, light).
fn nearest<T>(l: &mut Vec<(f32, T)>, n: usize) {
    if l.len() > n {
        l.select_nth_unstable_by(n, |a, b| a.0.total_cmp(&b.0));
        l.truncate(n);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stg_lines() {
        let l = parse_stg("# x\r\nOBJECT_STATIC a.xml 2.17 41.40 45.81 40\r\nOBJECT_SHARED Models/b.ac 1 2 3 4\nOBJECT_SHARED Models/Industrial/Tank.ac 1 2 3 4\nOBJECT_STATIC bad.ac 1 2\n");
        assert_eq!(l, vec![Line { file: "a.xml".into(), shared: false, lon: 2.17, lat: 41.40, elev: 45.81, heading: 40.0 }, Line { file: "Industrial/Tank.ac".into(), shared: true, lon: 1.0, lat: 2.0, elev: 3.0, heading: 4.0 }]);
    }

    #[test]
    fn only_tanks_airports_and_ships_are_shared() {
        for yes in ["Industrial/KOFF_Tank_10M.xml", "Industrial/GenericPressureVessel20m.xml", "Airport/silo_tank_10m.ac", "Airport/hangar3.ac", "Maritime/Civilian/SuperTanker.xml"] {
            assert_eq!(shared(&format!("Models/{yes}")), Some(yes));
        }
        for no in ["Models/Trees/tilleul.ac", "Models/Industrial/Industrial10x20.ac", "Models/Airport/Jetway/jetway-movable.xml", "Models/Airport/Vehicle/tank1.xml", "Models/Airport/KSFO_light.xml", "Models/Airport/PAPI2.ac", "Models/Maritime/Misc/Buoy-Safe-Water.ac", "Models/Maritime/Civilian/Lighthouse.xml", "Models/Airport/../../x.ac", "Models/Airport/C:x.ac", "Airport/hangar3.ac"] {
            assert_eq!(shared(no), None, "{no}");
        }
    }

    #[test]
    fn a_model_names_its_parts() {
        assert_eq!(parts("a.xml", b"<PropertyList><path> a.ac </path></PropertyList>"), ["a.ac"]);
        assert_eq!(parts("a.AC", b"AC3Db\r\ntexture \"b c.png\"\r\ntexrep 1 1\r\n"), ["b c.png"]);
        assert!(parts("a.png", b"texture \"b.png\"").is_empty());
    }

    #[test]
    fn a_flashing_light_is_no_part_of_the_mesh() {
        let dir = std::env::temp_dir().join(format!("fg-lamp-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let anim = |kind: &str, of: &str| format!("<animation><type>{kind}</type><object-name>{of}</object-name></animation>");
        // (Sign turns to the viewer too, but does not flash: it stays)
        std::fs::write(dir.join("t.xml"), format!("<PropertyList><path>t.ac</path>{}{}{}<animation><type>rotate</type><object-name>Radar</object-name><property>/sim/time/elapsed-sec</property><factor>90</factor><axis><x>0</x><y>0</y><z>1</z></axis></animation></PropertyList>", anim(" timed ", "Lamp"), anim("billboard", "Lamp"), anim("billboard", "Sign"))).unwrap();
        let quad = |name: &str, y: f32| format!("OBJECT poly\nname \"{name}\"\nnumvert 4\n-1 {y} 0\n1 {y} 0\n1 {} 0\n-1 {} 0\nnumsurf 1\nSURF 0x20\nmat 0\nrefs 4\n0 0 0\n1 1 0\n2 1 1\n3 0 1\nkids 0\n", y + 2.0, y + 2.0);
        std::fs::write(dir.join("t.ac"), format!("AC3Db\nMATERIAL \"m\" rgb 1 1 1  amb 1 1 1  emis 0.5 0 0  spec 0 0 0  shi 1  trans 0\nOBJECT world\nkids 3\n{}{}{}", quad("Sign", 0.0), quad("Lamp", 10.0), quad("Radar", 20.0))).unwrap();
        let got = Builder::default().model(&dir, "t.xml");
        std::fs::remove_dir_all(&dir).unwrap();
        let m = got.unwrap();
        assert_eq!((m.turning.len(), m.turning[0].1.verts.len(), m.turning[0].0.rate), (1, 4, 90f32.to_radians()));
        assert_eq!((m.mesh.verts.len(), m.lamps), (4, vec![Lamp { at: Vec3::new(0.0, 0.0, 11.0), col: L_RED, inten: 110.0, fx: BY_TURNS }]));
    }

    #[test]
    fn a_ships_light_is_put_in_its_place() {
        let cond = "<condition><greater-than><property>/sim/time/sun-angle-rad</property><value>1.57</value></greater-than></condition>";
        let x = format!("<PropertyList><path>s.ac</path>
            <model><path>Models/Effects/RedLightBlinking.xml</path><offsets><x-m>1</x-m><y-m>2</y-m><z-m>3</z-m></offsets></model>
            <animation><name>All</name><object-name>mast0</object-name><object-name>mast1</object-name></animation>
            <animation><type>select</type><object-name>All</object-name>{cond}</animation>
            <animation><type>translate</type><object-name>mast0</object-name><offset-m>10</offset-m><axis><x>0</x><y>0</y><z>4</z></axis></animation>
            <animation><type>material</type><object-name>Wall</object-name>{cond}<emission><red>1</red><green>0.5</green><blue>0</blue></emission><texture>n.png</texture></animation>
            <animation><type>textranslate</type><object-name>Wall</object-name><property>/sim/time/sun-angle-rad</property><step> 1.57 </step><factor>0.318471338</factor><axis><x>-1</x><y>0</y></axis></animation>
            </PropertyList>");
        let l = Lit::of(&roxmltree::Document::parse(&x).unwrap());
        assert!(l.night.contains("mast0") && l.night.contains("mast1"));
        assert_eq!(l.moved["mast0"], Vec3::new(0.0, 0.0, 10.0));
        assert_eq!(l.lamps, [Lamp { at: Vec3::new(1.0, 2.0, 3.0), col: L_RED, inten: 60.0, fx: BLINKING }]);
        let g = &l.glow["Wall"];
        assert!((g.light, g.file.as_deref()) == (Vec3::new(1.0, 0.5, 0.0), Some("n.png")) && (g.shift[0] + 0.5).abs() < 1e-3, "{g:?}");
        assert_eq!(parts("s.xml", x.as_bytes()), ["s.ac", "n.png"]);
    }

    #[test]
    fn the_nearest_lights_are_kept() {
        let mut l: Vec<(f32, usize)> = (0..1000).map(|i| ((i * 7 % 1000) as f32, i)).collect();
        nearest(&mut l, 256);
        assert!(l.len() == 256 && l.iter().all(|l| l.0 < 256.0));
    }

    #[test]
    fn effects_are_known_by_name() {
        let l = parse_stg("OBJECT_SHARED Models/Effects/strobe10000.xml 1 2 3 0\nOBJECT_SHARED Models/Effects/helipad_light_green_2st.xml 1 2 3 0\nOBJECT_SHARED Models/Effects/smoke_small_slow5000.xml 1 2 3 0\nOBJECT_SHARED Models/Effects/water.xml 1 2 3 0\n");
        assert_eq!(l.iter().map(|l| l.file.as_str()).collect::<Vec<_>>(), ["Effects/strobe10000.xml", "Effects/helipad_light_green_2st.xml", "Effects/smoke_small_slow5000.xml"]);
        assert!(matches!(effect(&l[1].file), Some(Effect::Lamp(L_GREEN, _, STEADY))));
        assert!(matches!(effect(&l[2].file), Some(Effect::Smoke)));
    }

    #[test]
    fn what_is_called_a_light() {
        for yes in ["Lights", "LightON", "Light1P", "gls_redlight", "TWR.RedLights", "PortLight", "F-light"] {
            assert!(light_name(yes), "{yes}");
        }
        for no in ["Lighthouse", "lightgrey", "Skylight", "Lightning", "Hull"] {
            assert!(!light_name(no), "{no}");
        }
        assert_eq!([Vec3::new(1.0, 0.0, 0.01), Vec3::new(1.0, 0.4, 0.8), Vec3::ONE, Vec3::new(0.1, 1.0, 0.2)].map(lamp_colour), [L_RED, L_RED, L_WHITE, L_GREEN]);
    }

    /// Prints the lights of the models an earlier flight downloaded: FG_DIR.
    #[test]
    #[ignore]
    fn lights_of_a_folder() {
        let root = PathBuf::from(std::env::var("FG_DIR").unwrap());
        let mut dirs = vec![root];
        while let Some(d) = dirs.pop() {
            for p in std::fs::read_dir(&d).unwrap().flatten().map(|e| e.path()) {
                let name = p.file_name().unwrap().to_str().unwrap().to_string();
                if p.is_dir() {
                    dirs.push(p);
                } else if name.ends_with(".xml") || name.ends_with(".ac") {
                    let mut b = Builder { max_layers: 512, ..Default::default() };
                    if let Ok(Model { lamps, .. }) = b.model(&d, &name) {
                        let glow = b.mats.iter().filter(|m| m.emit[3] > 0.0).count();
                        if glow > 0 || !lamps.is_empty() {
                            println!("{name}: {glow} glowing of {}; {} lamps {:?}", b.mats.len(), lamps.len(), lamps.iter().take(8).map(|l| (l.at.round().to_array(), l.col, l.fx[0])).collect::<Vec<_>>());
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn models_stay_in_the_folder() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        assert!(within(dir, "Cargo.toml").is_some());
        assert!(within(dir, "src/main.rs").is_none() && within(dir, "../Cargo.toml").is_none() && within(dir, "nothing.ac").is_none());
    }

    fn slab(heading: f64) -> Set {
        // 40 m along x, 10 m along y, 20 m up
        let v = |x: f32, y: f32| SceneryVertex { pos: [x, y, 20.0], nrm: [0, 0, 127, 127], tan: [0; 4], uv: [0.0; 2], mat: 0 };
        let m = PackMesh { name: "slab".into(), radius: 30.0, verts: vec![v(-20.0, -5.0), v(20.0, -5.0), v(20.0, 5.0), v(-20.0, 5.0)], idx: vec![0, 1, 2, 0, 2, 3] };
        let (cover, faces) = (vec![cover(&m)], vec![faces(&m)]);
        let pack = Pack { icao: "fg", lat: 0.0, lon: 0.0, elev: 0.0, flags: 0, tex_size: TEX, layers: vec![], mats: vec![], meshes: vec![m], insts: vec![], floods: vec![], masks: vec![], ground: vec![], mesh_base: 0 };
        Set { pack, lamps: vec![vec![]], turning: vec![vec![]], smokes: vec![vec![]], placed: vec![Placed { at: crate::geo::lla_to_pos(41.4f64.to_radians(), 2.17f64.to_radians(), 0.0), reach: REACH, file: PathBuf::new(), mesh: 0, lat: 41.4, lon: 2.17, elev: 0.0, ax: (180.0 - heading).to_radians(), ay: (90.0 - heading).to_radians() }], cover, faces }
    }

    #[test]
    fn a_line_through_a_model_hits_it() {
        // (the slab lies 20 m up; heading 90: 40 m east and west, 10 m north and south)
        let s = slab(90.0);
        let (e, n, u) = crate::geo::enu(s.placed[0].at);
        let at = |x: f64, y: f64, z: f64| s.placed[0].at + e * x + n * y + u * z;
        let hit = |a, b, h: f64| s.hit_at(&[(a, b)], |_| h).map(|p| p.0);
        let p = hit(at(18.0, 0.0, 25.0), at(18.0, 0.0, 15.0), 0.0).expect("down through it");
        assert!((p - at(18.0, 0.0, 20.0)).length() < 0.01);
        assert!(hit(at(0.0, 18.0, 25.0), at(0.0, 18.0, 15.0), 0.0).is_none(), "beside it");
        assert!(hit(at(0.0, 0.0, 30.0), at(0.0, 0.0, 21.0), 0.0).is_none(), "over it");
        assert!(hit(at(0.0, 0.0, 30.0), at(0.0, 0.0, 21.0), 5.0).is_some(), "it stands 5 m higher");
    }

    #[test]
    fn a_model_covers_the_building_under_it() {
        // An outline of `e` by `n` metres round the model's place, moved east.
        let ring = |e: f64, n: f64, east: f64| {
            let d = |m: f64| (m / crate::geo::R).to_degrees();
            let k = 41.4f64.to_radians().cos();
            [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(a, b)| (41.4 + d(a * n * 0.5), 2.17 + d(b * e * 0.5 + east) / k))
        };
        // Heading 0: x runs north and south; heading 90: east and west.
        assert!(slab(0.0).covered(&ring(10.0, 40.0, 0.0)) > 0.9);
        assert!(slab(0.0).covered(&ring(40.0, 10.0, 0.0)) < 0.4);
        assert!(slab(90.0).covered(&ring(40.0, 10.0, 0.0)) > 0.9);
        assert_eq!(slab(0.0).covered(&ring(10.0, 40.0, 200.0)), 0.0);
    }

    #[test]
    fn what_stands_by_date() {
        let text = "<condition><or><less-than><property>sim/time/utc/year</property><value>2001</value></less-than><and><equals><property>/sim/time/utc/year</property><value>2001</value></equals><less-than><property>sim/time/utc/month</property><value>9</value></less-than></and></or></condition>";
        let doc = roxmltree::Document::parse(text).unwrap();
        let on = |y, m| holds(doc.root_element(), [y, m, 1.0, 0.0]);
        assert_eq!([on(1999.0, 12.0), on(2001.0, 8.0), on(2001.0, 10.0), on(2027.0, 1.0)], [Some(true), Some(true), Some(false), Some(false)]);
        let sun = roxmltree::Document::parse("<condition><greater-than><property>/sim/time/sun-angle-rad</property><value>1.57</value></greater-than></condition>").unwrap();
        assert_eq!(holds(sun.root_element(), [2027.0, 1.0, 1.0, 0.0]), None, "not a date");
        let far = roxmltree::Document::parse("<PropertyList><animation><type>range</type><object-name>near</object-name><min-m>0</min-m><max-m>900</max-m></animation><animation><type>range</type><object-name>far</object-name><min-property>/lod/detailed</min-property></animation></PropertyList>").unwrap();
        assert_eq!(Lit::of(&far).hidden.into_iter().collect::<Vec<_>>(), ["far"]);
    }

    #[test]
    fn a_halo_is_told_from_paint() {
        let disc = |rgb: [u8; 3]| image::RgbaImage::from_fn(64, 64, |x, y| image::Rgba([rgb[0], rgb[1], rgb[2], if (x as i32 - 32).pow(2) + (y as i32 - 32).pow(2) < 400 { 255 } else { 0 }]));
        assert!(halo(&disc([0, 255, 0])));
        assert!(!halo(&image::RgbaImage::from_pixel(64, 64, image::Rgba([160, 0, 0, 255]))), "plain paint");
        assert!(!halo(&disc([30, 90, 20])), "a tree's picture");
    }

    #[test]
    fn a_tower_beside_its_double_replaces_it() {
        let mut s = slab(0.0);
        s.pack.meshes[0].verts.iter_mut().for_each(|v| v.pos[2] = 200.0);
        let ring = |east: f64| {
            let d = |m: f64| (m / crate::geo::R).to_degrees();
            [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(a, b)| (41.4 + d(a * 8.0), 2.17 + d(b * 8.0 + east) / 41.4f64.to_radians().cos())).to_vec()
        };
        let far = [ring(80.0), ring(120.0), ring(90.0), ring(300.0)];
        assert_eq!(s.mask(&far, &[210.0, 200.0, 12.0, 200.0]), [true, false, false, false], "the nearest as tall");
        assert_eq!(s.mask(&[ring(0.0), ring(80.0)], &[200.0, 200.0]), [true, false], "it stands over its own");
    }

    #[test]
    fn a_hollow_corner_stays_open() {
        let pts = [(0.0, 0.0), (4.0, 0.0), (4.0, 1.0), (1.0, 1.0), (1.0, 4.0), (0.0, 4.0)].map(|(x, y)| Vec3::new(x, y, 0.0));
        let refs: Vec<_> = (0..6).map(|i| (i, 0.0, 0.0)).collect();
        let n = normal(&pts, &refs);
        assert!((n - Vec3::Z).length() < 1e-5);
        let area: f32 = triangles(&pts, &refs, n).chunks(3).map(|t| (pts[t[1]] - pts[t[0]]).cross(pts[t[2]] - pts[t[0]]).length() * 0.5).sum();
        assert!((area - 7.0).abs() < 1e-4);
    }
}
