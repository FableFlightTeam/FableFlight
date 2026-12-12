//! Which small airfields are which, and what lies round them: read on a
//! thread of their own (the map tiles may have to be fetched).
//!
//! What a field does comes from the airport database (OurAirports) as far
//! as it can: gliding sites and parachute drop zones are often named for it
//! ("... Gliderport", "Segelfluggelände ...", "Vol à voile ...", "Skydive
//! ..."), and the names are matched here. Most are not, and neither
//! OurAirports nor the OpenStreetMap vector tiles the game reads say what
//! a field is used for, so the rest are made up: a share of the grass
//! strips (more of them in the European countries where gliding clubs are
//! everywhere) are taken to be gliding sites, and a few of the longer GA
//! runways drop zones, chosen by the airport's own number so that it is the
//! same field each time. The launch method too is a guess by country
//! (winches in Britain and central Europe, aerotows elsewhere).
//!
//! Round each field the map's buildings, woods and water are rasterised
//! (20 m cells), so that aircraft are parked, gliders lined up and
//! parachutists land on open ground; farmland is found the same way for the
//! crop dusters.

use crate::airports::{in_poly, Apt, Db, Geo, Runway};
use crate::geo::{self, TileId};
use crate::sources::{Sources, DATA_ZOOM, LC_FARM, LC_GRASS, LC_WOOD};
use glam::{DVec3, Vec2};
use std::sync::{mpsc, Arc};

/// How gliders are launched at a gliding site.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Launch {
    Winch,
    Aerotow,
}

/// What a field is used for, besides its circuits.
#[derive(Clone, Copy, Debug)]
pub struct Roles {
    /// how busy its circuit is on a good day (light aircraft at once)
    pub circuit: f32,
    pub gliding: Option<Launch>,
    pub dropzone: bool,
    /// whether those came from the name (else made up)
    pub named: bool,
}

const GLIDING: [&str; 17] = ["glider", "gliding", "soaring", "segelflug", "vol a voile", "vol à voile", "zweefvlieg", "szybowisk", "planeur", "veleggiat", "volo a vela", "segelflyg", "svæveflyv", "svaeveflyv", "purjelento", "vitorláz", "plachtař"];
const DROPZONE: [&str; 9] = ["skydiv", "parachut", "fallschirm", "paracaid", "spadochron", "freefall", "drop zone", "para club", "paraclub"];
/// Where gliding clubs are thick on the ground (and launch on winches).
const GLIDING_COUNTRIES: [&str; 16] = ["DE", "GB", "NL", "PL", "CZ", "AT", "CH", "DK", "BE", "HU", "SK", "FR", "SE", "FI", "LT", "SI"];
const WINCH_COUNTRIES: [&str; 11] = ["DE", "GB", "NL", "PL", "CZ", "AT", "CH", "DK", "BE", "HU", "SK"];

pub fn hash(mut h: u64) -> u64 {
    h ^= h >> 33;
    h = h.wrapping_mul(0xff51_afd7_ed55_8ccd);
    h ^= h >> 33;
    h = h.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    h ^ (h >> 33)
}
pub fn unit(h: u64) -> f32 {
    (h >> 40) as f32 / (1u64 << 24) as f32
}

/// The roles of an airfield of the database (None: not one for light aircraft).
pub fn roles(idx: u32, a: &Apt) -> Option<Roles> {
    if a.kind >= 2 || a.rwys.is_empty() {
        return None;
    }
    let longest = a.longest();
    if longest < 280.0 {
        return None;
    }
    let name = a.name.to_lowercase();
    let named_glide = GLIDING.iter().any(|k| name.contains(k));
    let named_dz = DROPZONE.iter().any(|k| name.contains(k));
    let paved = a.any_paved();
    let h = hash(idx as u64 ^ 0x6c62_272e_07bb_0142);
    let europe = GLIDING_COUNTRIES.contains(&a.country.as_str());
    // Made up: a share of the grass strips are gliding sites, a few longer runways drop zones.
    let glide = named_glide || (a.kind == 0 && !paved && longest >= 450.0 && unit(h) < if europe { 0.28 } else { 0.05 });
    let dz = named_dz || (!glide && longest >= 750.0 && unit(hash(h)) < 0.05);
    let gliding = glide.then(|| {
        let winch = WINCH_COUNTRIES.contains(&a.country.as_str()) && unit(hash(h ^ 7)) < 0.7 && longest >= 450.0;
        if winch { Launch::Winch } else { Launch::Aerotow }
    });
    let circuit = match (a.kind, paved) {
        (1, _) => 3.0,
        (_, true) => 2.2,
        _ => 1.5,
    } * if glide { 0.35 } else { 1.0 };
    Some(Roles { circuit, gliding, dropzone: dz, named: named_glide || named_dz })
}

// ------------------------------------------------------------------- raster

/// What is on the ground round a place, cell by cell.
pub const R_BUILDING: u8 = 1;
pub const R_WOOD: u8 = 2;
pub const R_WATER: u8 = 4;
pub const R_PAVED: u8 = 8;
pub const R_FARM: u8 = 16;
pub const R_GRASS: u8 = 32;
pub const R_TOWN: u8 = 64;

pub struct Raster {
    /// local position of the first cell's corner, cell size, cells a side
    pub lo: Vec2,
    pub cell: f32,
    pub n: usize,
    pub f: Vec<u8>,
}

impl Raster {
    pub fn at(&self, p: Vec2) -> u8 {
        let q = (p - self.lo) / self.cell;
        if q.x < 0.0 || q.y < 0.0 || q.x >= self.n as f32 || q.y >= self.n as f32 {
            return R_BUILDING;
        }
        self.f[q.y as usize * self.n + q.x as usize]
    }
    /// Nothing in the way within `r` of `p` (any of `mask`).
    pub fn clear(&self, p: Vec2, r: f32, mask: u8) -> bool {
        let k = (r / self.cell).ceil() as i32;
        for j in -k..=k {
            for i in -k..=k {
                let q = p + Vec2::new(i as f32, j as f32) * self.cell;
                if (q - p).length() <= r + self.cell * 0.5 && self.at(q) & mask != 0 {
                    return false;
                }
            }
        }
        true
    }
    fn mark(&mut self, rings: &[Vec<Vec2>], flag: u8) {
        let Some(outer) = rings.first() else { return };
        let (lo, hi) = outer.iter().fold((Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)), |(a, b), p| (a.min(*p), b.max(*p)));
        let i0 = (((lo.x - self.lo.x) / self.cell).floor().max(0.0)) as usize;
        let j0 = (((lo.y - self.lo.y) / self.cell).floor().max(0.0)) as usize;
        let i1 = (((hi.x - self.lo.x) / self.cell).ceil() as i64).clamp(0, self.n as i64) as usize;
        let j1 = (((hi.y - self.lo.y) / self.cell).ceil() as i64).clamp(0, self.n as i64) as usize;
        for j in j0..j1 {
            for i in i0..i1 {
                let c = self.lo + (Vec2::new(i as f32, j as f32) + 0.5) * self.cell;
                // (Small polygons, buildings: any overlap of the cell counts.)
                if in_poly(c, rings) || (flag == R_BUILDING && outer.iter().any(|p| (*p - c).abs().max_element() < self.cell * 0.5)) {
                    self.f[j * self.n + i] |= flag;
                }
            }
        }
    }
    /// The buildings, woods, water (and farmland, grass) of the map round
    /// `origin` (a local frame as `Frame`), `half` metres each way.
    pub fn build(src: &Sources, origin: DVec3, half: f32, cell: f32) -> Raster {
        let (e, n, u) = geo::enu(origin);
        let to_local = |lat: f64, lon: f64| {
            let w = geo::lla_to_pos(lat, lon, 0.0);
            let v = w * (geo::R / w.dot(u).max(1.0)) - origin;
            Vec2::new(v.dot(e) as f32, v.dot(n) as f32)
        };
        let cells = (2.0 * half / cell).ceil() as usize;
        let mut r = Raster { lo: Vec2::splat(-half), cell, n: cells, f: vec![0; cells * cells] };
        let (lat0, lon0, _) = geo::pos_to_lla(origin);
        let dlat = half as f64 / geo::R;
        let dlon = dlat / lat0.cos().max(0.05);
        let (t0, t1) = (TileId::at(lat0 + dlat, lon0 - dlon, DATA_ZOOM), TileId::at(lat0 - dlat, lon0 + dlon, DATA_ZOOM));
        let size = 1u32 << DATA_ZOOM;
        let mut x = t0.x;
        let mut guard = 0;
        loop {
            for y in t0.y..=t1.y {
                let id = TileId::new(DATA_ZOOM, x, y);
                let Ok(vt) = src.vector(id) else { continue };
                let ext = vt.extent;
                let loc = |p: &[f32; 2]| {
                    let (la, lo) = id.lat_lon((p[0] / ext) as f64, (p[1] / ext) as f64);
                    to_local(la, lo)
                };
                let conv = |rings: &Vec<Vec<[f32; 2]>>| -> Vec<Vec<Vec2>> { rings.iter().map(|r| r.iter().map(loc).collect()).collect() };
                for (class, rings) in &vt.landcover {
                    let flag = match *class {
                        LC_WOOD => R_WOOD,
                        LC_FARM => R_FARM,
                        LC_GRASS => R_GRASS,
                        _ => continue,
                    };
                    r.mark(&conv(rings), flag);
                }
                for (class, rings) in &vt.landuse {
                    if matches!(*class, crate::sources::LU_RESIDENTIAL | crate::sources::LU_COMMERCIAL | crate::sources::LU_INDUSTRIAL) {
                        r.mark(&conv(rings), R_TOWN);
                    }
                }
                for (_, rings) in &vt.water {
                    r.mark(&conv(rings), R_WATER);
                }
                for b in &vt.buildings {
                    r.mark(&conv(&b.rings), R_BUILDING);
                }
            }
            guard += 1;
            if x == t1.x || guard > 8 {
                break;
            }
            x = (x + 1) % size;
        }
        r
    }

    /// Marks as woods what the satellite image shows as trees (where the
    /// game grows its trees, trees.rs, though the map draws no wood there):
    /// dark, green and rough-textured.
    pub fn trees_from_imagery(&mut self, src: &Sources, origin: DVec3) {
        let (e, n, _) = geo::enu(origin);
        let mut imgs: Vec<(TileId, Option<image::RgbaImage>)> = Vec::new();
        for j in 0..self.n {
            for i in 0..self.n {
                let c = self.lo + (Vec2::new(i as f32, j as f32) + 0.5) * self.cell;
                let (la, lo, _) = geo::pos_to_lla(origin + e * c.x as f64 + n * c.y as f64);
                let id = TileId::at(la, lo, DATA_ZOOM);
                let k = match imgs.iter().position(|t| t.0 == id) {
                    Some(k) => k,
                    None => {
                        imgs.push((id, src.imagery(id).ok()));
                        imgs.len() - 1
                    }
                };
                let Some(img) = &imgs[k].1 else { continue };
                let (u, v) = id.frac(la, lo);
                let (w, h) = (img.width() as i64, img.height() as i64);
                let (px, py) = ((u * w as f64) as i64, (v * h as f64) as i64);
                let (mut g, mut l, mut l2) = (0.0, 0.0, 0.0);
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        let p = img.get_pixel((px + dx).clamp(0, w - 1) as u32, (py + dy).clamp(0, h - 1) as u32);
                        g += crate::buildings::greenness([p[0], p[1], p[2]]);
                        let lum = (p[0] as f32 + p[1] as f32 + p[2] as f32) / 3.0;
                        l += lum;
                        l2 += lum * lum;
                    }
                }
                let (g, l) = (g / 9.0, l / 9.0);
                let rough = (l2 / 9.0 - l * l).max(0.0).sqrt();
                if g > 0.3 && l < 78.0 && rough > 5.0 {
                    self.f[j * self.n + i] |= R_WOOD;
                }
            }
        }
    }
}

// ------------------------------------------------------------------- sites

/// An airfield as the life there needs it.
pub struct SiteData {
    pub geo: Arc<Geo>,
    /// its runways (the map's, else the database's where it knows the ends)
    pub runways: Vec<Runway>,
    pub raster: Raster,
}

/// A farm field for a crop duster: its middle (lat, lon degrees), the way
/// the passes run (east, north), length and width (m).
#[derive(Clone, Copy, Debug)]
pub struct Farm {
    pub at: (f64, f64),
    pub dir: Vec2,
    pub len: f32,
    pub width: f32,
}

fn site(src: &Sources, idx: u32) -> Option<SiteData> {
    let geo = crate::airports::geo_for(src, idx).ok()?;
    let mut runways: Vec<Runway> = geo.runways.iter().map(|r| Runway { a: r.a, b: r.b, dir: r.dir, len: r.len, width: r.width, ident: r.ident.clone(), thr: r.thr, paved: r.paved, concrete: r.concrete, lighted: r.lighted, class: r.class }).collect();
    if runways.is_empty() {
        // (A strip the map does not draw: the database's ends, where it has them.)
        let a = geo.apt();
        let to_local = |lat: f64, lon: f64| geo.local(geo::lla_to_pos(lat.to_radians(), lon.to_radians(), 0.0));
        for r in &a.rwys {
            if let [Some(p), Some(q)] = r.pos {
                let (pa, pb) = (to_local(p.0, p.1), to_local(q.0, q.1));
                let len = (pb - pa).length();
                if len < 200.0 {
                    continue;
                }
                runways.push(Runway { a: pa, b: pb, dir: (pb - pa) / len, len, width: r.width, ident: r.ident.clone(), thr: [0.0; 2], paved: r.paved, concrete: r.concrete, lighted: r.lighted, class: 0 });
            }
        }
    }
    if runways.is_empty() {
        return None;
    }
    let mut raster = Raster::build(src, geo.origin, 1800.0, 20.0);
    raster.trees_from_imagery(src, geo.origin);
    // The runways, taxiways and aprons are paved (or mown) ground to keep off.
    for r in &runways {
        let side = crate::airports::right_of(r.dir) * (r.width * 0.5 + 6.0);
        let (a, b) = (r.a - r.dir * 30.0, r.b + r.dir * 30.0);
        raster.mark(&[vec![a - side, b - side, b + side, a + side]], R_PAVED);
    }
    for (pts, w) in &geo.taxiways {
        for s in pts.windows(2) {
            let d = (s[1] - s[0]).normalize_or_zero();
            let side = crate::airports::right_of(d) * (w * 0.5 + 4.0);
            raster.mark(&[vec![s[0] - side, s[1] - side, s[1] + side, s[0] + side]], R_PAVED);
        }
    }
    for rings in &geo.aprons {
        raster.mark(rings, R_PAVED);
    }
    Some(SiteData { geo, runways, raster })
}

/// Farmland round (lat, lon) degrees for a crop duster: a rectangle of
/// open farmland, if there is one (searched from `seed`).
fn farm(src: &Sources, lat: f64, lon: f64, seed: u64) -> Option<Farm> {
    let origin = geo::lla_to_pos(lat.to_radians(), lon.to_radians(), 0.0);
    let mut r = Raster::build(src, origin, 1500.0, 25.0);
    r.trees_from_imagery(src, origin);
    let mut h = hash(seed);
    let block = R_BUILDING | R_WOOD | R_WATER | R_PAVED | R_TOWN;
    // (Where the map draws little farmland, as over much of North America,
    // open country away from towns, woods and water is taken to be fields:
    // made up, but that is what most of it is.)
    for mapped in [true, false] {
        let field = |f: u8| if mapped { f & R_FARM != 0 && f & block == 0 } else { f & (block | R_GRASS) == 0 };
        for k in 0..80 {
            h = hash(h ^ k);
            let p = Vec2::new(unit(h) - 0.5, unit(hash(h)) - 0.5) * 2400.0;
            if !field(r.at(p)) {
                continue;
            }
            let ang = unit(hash(h ^ 3)) * std::f32::consts::PI;
            let d = Vec2::new(ang.sin(), ang.cos());
            let s = Vec2::new(d.y, -d.x);
            for (len, width) in [(650.0, 260.0), (480.0, 200.0), (350.0, 160.0)] {
                // (A few odd samples are let through: a tree line, a farmyard's
                // shade, the image's noise; never a building, water or a town.)
                let mut ok = true;
                let mut odd = 0;
                'f: for i in 0..=8 {
                    for j in 0..=4 {
                        let q = p + d * (len * (i as f32 / 8.0 - 0.5)) + s * (width * (j as f32 / 4.0 - 0.5));
                        let f = r.at(q);
                        if f & (R_BUILDING | R_WATER | R_PAVED | R_TOWN) != 0 {
                            ok = false;
                            break 'f;
                        }
                        if !field(f) {
                            odd += 1;
                            if odd > 4 {
                                ok = false;
                                break 'f;
                            }
                        }
                    }
                }
                // (And room at the ends to pull up and turn: no buildings close by.)
                if ok && r.clear(p + d * (len * 0.5 + 60.0), 50.0, R_BUILDING) && r.clear(p - d * (len * 0.5 + 60.0), 50.0, R_BUILDING) {
                    let (e, n, _) = geo::enu(origin);
                    let (la, lo, _) = geo::pos_to_lla(origin + e * p.x as f64 + n * p.y as f64);
                    return Some(Farm { at: (la.to_degrees(), lo.to_degrees()), dir: d, len, width });
                }
            }
        }
    }
    None
}

// ------------------------------------------------------------------ thread

pub enum Ask {
    Site(u32),
    /// a crop duster's area: its key, where, and the search's seed
    Farm(u64, f64, f64),
}
pub enum Got {
    Site(u32, Option<Box<SiteData>>),
    Farm(u64, Option<Farm>),
}

pub struct Loader {
    ask: mpsc::Sender<Ask>,
    pub got: mpsc::Receiver<Got>,
}

impl Loader {
    pub fn start(src: Arc<Sources>) -> Self {
        let (ask, rx) = mpsc::channel::<Ask>();
        let (tx, got) = mpsc::channel();
        std::thread::Builder::new()
            .name("airlife".into())
            .spawn(move || {
                while let Ok(a) = rx.recv() {
                    let t = std::time::Instant::now();
                    let g = match a {
                        Ask::Site(i) => {
                            let s = site(&src, i);
                            let a = &Db::get().apts[i as usize];
                            log::info!("airfield life: {} {} ({} runways, {:.0} ms)", a.ident, a.name, s.as_ref().map_or(0, |s| s.runways.len()), t.elapsed().as_secs_f64() * 1000.0);
                            Got::Site(i, s.map(Box::new))
                        }
                        Ask::Farm(k, la, lo) => {
                            let f = farm(&src, la, lo, k);
                            log::info!("airfield life: farmland near {la:.3},{lo:.3}: {} ({:.0} ms)", if f.is_some() { "a field" } else { "none" }, t.elapsed().as_secs_f64() * 1000.0);
                            Got::Farm(k, f)
                        }
                    };
                    if tx.send(g).is_err() {
                        return;
                    }
                }
            })
            .expect("airlife thread");
        Loader { ask, got }
    }

    pub fn ask(&self, a: Ask) {
        let _ = self.ask.send(a);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `FARM=41.42,-88.76 cargo test --release farm_probe -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn farm_probe() {
        let cache = dirs::cache_dir().unwrap().join("fablegame");
        let src = Sources::new(crate::fetch::Fetcher::new(cache, false), String::new());
        let v: Vec<f64> = std::env::var("FARM").unwrap_or("41.42,-88.76".into()).split(',').filter_map(|x| x.parse().ok()).collect();
        let origin = geo::lla_to_pos(v[0].to_radians(), v[1].to_radians(), 0.0);
        let mut r = Raster::build(&src, origin, 1500.0, 25.0);
        r.trees_from_imagery(&src, origin);
        let mut hist = [0usize; 8];
        for f in &r.f {
            for (b, h) in hist.iter_mut().enumerate() {
                if f & (1 << b) != 0 {
                    *h += 1;
                }
            }
        }
        println!("{} cells; building wood water paved farm grass town: {:?}; empty {}", r.f.len(), hist, r.f.iter().filter(|f| **f == 0).count());
        println!("{:?}", farm(&src, v[0], v[1], 7));
    }

    #[test]
    fn gliding_sites_and_drop_zones_are_found_by_name() {
        let db = Db::get();
        let find = |code: &str| db.find(code).map(|i| (i, &db.apts[i as usize]));
        // Harris Hill Gliderport (Elmira, New York).
        let (i, a) = find("4NY8").expect("4NY8");
        let r = roles(i, a).expect("roles");
        assert!(r.gliding.is_some() && r.named, "{r:?}");
        // The big airports have none of this.
        let (i, a) = find("KSFO").unwrap();
        assert!(roles(i, a).is_none());
        let n_glide = db.apts.iter().enumerate().filter(|(i, a)| roles(*i as u32, a).is_some_and(|r| r.gliding.is_some())).count();
        let n_dz = db.apts.iter().enumerate().filter(|(i, a)| roles(*i as u32, a).is_some_and(|r| r.dropzone)).count();
        assert!(n_glide > 300 && n_dz > 100, "{n_glide} gliding sites, {n_dz} drop zones");
    }
}
