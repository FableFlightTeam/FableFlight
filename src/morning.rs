//! Cold mornings: hoar frost whitening the grass and the fields, and mist
//! lying in the valleys, both from the ground cooling under a clear, calm
//! night sky; the morning sun takes them off again.
//!
//! Worked out, not measured. With hand-set weather the air temperature comes
//! from a small climatology by latitude and day of the year (`clim_temp`, a
//! rough fit to mean monthly temperatures: about 3 °C in January and 19 °C in
//! July at 48° N, -10 / 15 °C at 62° N), lowered by the standard lapse rate
//! with the ground's height; with live weather it is the reported one. The
//! day's swing around that mean is wider under a clear, calm sky (half range
//! 1.5 K overcast and windy to 6 K clear and calm, about what the WMO station
//! normals show between maritime and continental days), with its low at
//! sunrise and its high at 14:30 solar time. Grass on a clear, calm night is a
//! few degrees colder than the air two metres up (the "grass minimum", 2 to 5
//! K below the screen minimum in UK Met Office records); hoar frost needs it
//! below freezing.
//!
//! Frost (`Morning::frost_sun`, `frost_shade`): it forms in the hours after
//! sunset, lies white by dawn, and goes in the sun once the sun has climbed a
//! few degrees (later on a colder morning); in shade it stays till the air
//! has warmed to a few degrees above freezing, all day on a day that stays
//! below freezing. terrain.wgsl `frost_ground` lays it on grass and fields,
//! less on bare soil, little in towns and under trees; buildings.wgsl on the
//! roofs.
//!
//! Mist (`Morning::mist`, `MistMap`): radiation fog forms in the cold air
//! that drains into the valleys and basins on a calm, clear night, mostly in
//! autumn and winter when the nights are long and damp; it is thickest about
//! sunrise and burns off by mid-morning (later in winter, when the sun stays
//! low). Its top is flat: it fills each valley to a level a little above its
//! floor (deeper in deep valleys and near rivers and lakes), so the hills
//! stand out of it, and over the plains it is only a thin ground mist, a
//! few kilometres' visibility in a layer six metres deep, so the
//! airfields in the open stay usable. `MistMap` finds the valley floors
//! around the camera from the terrain; common.wgsl `mist_along` puts the
//! layer between the camera and each pixel in one closed-form step (no march).
//! Not over the open sea (sea fog is another matter); none in rain.

use crate::geo;
use glam::DVec3;

fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Latitude (degrees from the equator), the year's mean temperature at sea
/// level (°C) and half the difference between the warmest and the coldest
/// month (K).
const CLIMATE: [(f64, f64, f64); 9] = [
    (0.0, 26.5, 1.0),
    (20.0, 25.0, 4.0),
    (30.0, 19.5, 7.0),
    (40.0, 14.5, 9.0),
    (50.0, 10.0, 8.5),
    (60.0, 3.0, 12.0),
    (70.0, -6.0, 15.0),
    (80.0, -16.0, 17.0),
    (90.0, -25.0, 18.0),
];
/// The warmest day of the year in the north's calendar (a month after the
/// solstice), the coldest half a year on.
const WARMEST: f64 = 200.0;
/// Standard lapse rate (K/m).
const LAPSE: f64 = 0.0065;

/// The day's mean air temperature (°C) at sea level, latitude `lat`
/// (degrees, + north), day of the year `doy` (the south's half a year on).
pub fn clim_temp(lat: f64, doy: f64) -> f64 {
    let a = lat.abs().min(90.0);
    let mut row = (CLIMATE[8].1, CLIMATE[8].2);
    for w in CLIMATE.windows(2) {
        let ((l0, m0, s0), (l1, m1, s1)) = (w[0], w[1]);
        if a <= l1 {
            let t = (a - l0) / (l1 - l0);
            row = (m0 + (m1 - m0) * t, s0 + (s1 - s0) * t);
            break;
        }
    }
    let d = if lat < 0.0 { doy + 182.5 } else { doy };
    row.0 + row.1 * (std::f64::consts::TAU * (d - WARMEST) / 365.25).cos()
}

/// Where the sun is: its declination (radians) on day `doy`, as the game's
/// sun (game/scene.rs `sun_dir`).
fn declination(doy: f64) -> f64 {
    (-23.44f64).to_radians() * (std::f64::consts::TAU * (doy + 10.0) / 365.25).cos()
}

/// The sun's elevation (degrees) at latitude `lat` (degrees) on day `doy` at
/// solar hour `h`.
pub fn sun_elevation(lat: f64, doy: f64, h: f64) -> f64 {
    let (p, d) = (lat.to_radians(), declination(doy));
    let s = p.sin() * d.sin() + p.cos() * d.cos() * (15.0 * (h - 12.0)).to_radians().cos();
    s.clamp(-1.0, 1.0).asin().to_degrees()
}

/// Solar hour of sunrise (sunset is 24 minus it), kept between 2 and 10 so
/// the polar day and night still have a morning.
pub fn sunrise(lat: f64, doy: f64) -> f64 {
    let (p, d) = (lat.to_radians(), declination(doy));
    let c = ((-0.833f64).to_radians().sin() - p.sin() * d.sin()) / (p.cos() * d.cos()).max(1e-6);
    let h0 = c.clamp(-1.0, 1.0).acos().to_degrees() / 15.0;
    (12.0 - h0).clamp(2.0, 10.0)
}

/// What makes a cold morning, where the camera is.
#[derive(Clone, Copy, Debug)]
pub struct Env {
    /// degrees, + north and east
    pub lat: f64,
    pub lon: f64,
    /// day of the year (0 = January 1st) and the hour (UTC)
    pub doy: f64,
    pub utc: f64,
    /// the ground's height (m)
    pub ground: f64,
    /// wind 10 m above the ground (m/s)
    pub wind: f64,
    /// the low cloud's cover, the mid-level cloud's, the rain deck's (0..1)
    pub clouds: f64,
    pub alto: f64,
    pub deck: f64,
    /// rain falling (0..1)
    pub rain: f64,
    /// the live weather's air temperature at the ground now (°C), if any
    pub temp: Option<f64>,
    /// the live weather's relative humidity (0..1), if any
    pub humidity: Option<f64>,
}

/// Frost and mist now (Globals `morning`, common.wgsl).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Morning {
    /// how white the frost lies, 0..1, on sunlit ground and in shade
    pub frost_sun: f64,
    pub frost_shade: f64,
    /// how thick the valley mist is, 0..1, and how deep (share of its full depth)
    pub mist: f64,
    pub mist_depth: f64,
}

/// A number 0..1 for each day, the same every time (how damp the night was).
fn day_hash(day: f64) -> f64 {
    let mut h = (day.floor() as i64 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    h ^= h >> 29;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 32;
    (h & 0xFFFF) as f64 / 65535.0
}

/// Frost and mist at the camera's place and time.
pub fn morning(e: &Env) -> Morning {
    let h = (e.utc + e.lon / 15.0).rem_euclid(24.0);
    let rise = sunrise(e.lat, e.doy);
    let set = 24.0 - rise;
    let el = sun_elevation(e.lat, e.doy, h);
    let noon_el = sun_elevation(e.lat, e.doy, 12.0);
    // A clear, calm sky lets the ground cool: the low cloud counts for less
    // (the fair-weather cumulus dies away at night), a closed mid-level or
    // rain deck stops it.
    let clear = (1.0 - 0.5 * e.clouds.clamp(0.0, 1.0)) * (1.0 - 0.8 * e.alto.clamp(0.0, 1.0)) * (1.0 - e.deck.clamp(0.0, 1.0));
    let calm = 1.0 - smooth(1.5, 5.5, e.wind);
    let cc = clear * calm;
    // The day's swing: low at sunrise, high at 14:30.
    let amp = 1.5 + 4.5 * cc;
    let peak = 14.5;
    let shape = |t: f64| {
        let t = t.rem_euclid(24.0);
        let since = (t - rise).rem_euclid(24.0);
        if since <= peak - rise {
            -(std::f64::consts::PI * since / (peak - rise)).cos()
        } else {
            (std::f64::consts::PI * (since - (peak - rise)) / (24.0 - (peak - rise))).cos()
        }
    };
    let mean = match e.temp {
        Some(t) => t - amp * shape(h),
        None => clim_temp(e.lat, e.doy) - LAPSE * e.ground.max(0.0),
    };
    let (t_now, t_min, t_max) = (mean + amp * shape(h), mean - amp, mean + amp);
    let grass_min = t_min - 3.0 * cc;
    let wet = 1.0 - smooth(0.05, 0.4, e.rain);
    // Hours since sunset (at night) and since sunrise.
    let night = !(rise..set).contains(&h);
    let since_set = (h - set).rem_euclid(24.0);
    let since_rise = h - rise;

    // ---- frost
    let frost = smooth(1.0, -3.0, grass_min).max(smooth(0.0, -4.0, t_min)) * wet;
    // A day that stays below freezing keeps its frost, in the sun too.
    let ice_day = smooth(0.0, -4.0, t_max);
    let (frost_sun, frost_shade) = if night {
        let form = smooth(0.5, 4.0, since_set);
        (frost * form, frost * form)
    } else {
        // In the sun it goes once the sun is a few degrees up (later when
        // colder), and does not come back in the afternoon.
        let cold = smooth(-1.0, -8.0, grass_min);
        let sun_melt = smooth(1.0, 8.0 + 14.0 * cold, el).max(smooth(11.0, 13.0, h));
        let shade_melt = smooth(1.0, 5.0, t_now);
        (frost * (1.0 - sun_melt).max(0.7 * ice_day), frost * (1.0 - shade_melt).max(ice_day))
    };

    // ---- mist
    // Mostly in autumn and winter (the north's calendar, peaking in late November).
    let d = if e.lat < 0.0 { e.doy + 182.5 } else { e.doy };
    let season = 0.3 + 0.7 * (0.5 + 0.5 * (std::f64::consts::TAU * (d - 330.0) / 365.25).cos());
    // How damp: the live weather's humidity, else each night its own.
    let damp = match e.humidity {
        Some(rh) => smooth(0.55, 0.9, rh),
        None => 0.65 + 0.35 * day_hash(e.doy),
    };
    // It gathers from a few hours after sunset, is thickest about sunrise,
    // and burns off over the morning: by mid-morning, nearer midday in winter.
    let burn_end = (2.0 + 3.5 * (1.0 - noon_el.to_radians().sin().max(0.0))).clamp(2.5, 5.5);
    let (when, depth) = if night {
        let g = smooth(1.5, 7.0, since_set);
        (g, 0.5 + 0.5 * g)
    } else {
        let b = smooth(0.3, burn_end, since_rise);
        ((1.0 - b) * (1.0 - b), 1.0 - 0.5 * b)
    };
    let mist = (cc * season * damp * when * wet).clamp(0.0, 1.0);
    Morning { frost_sun, frost_shade, mist, mist_depth: if mist > 0.0 { depth } else { 0.0 } }
}

// ------------------------------------------------------------ the valleys

/// Cells across the mist map (common.wgsl MIST_N).
pub const MIST_N: usize = 48;
/// vec4<u32>s of Globals.mist: one cell in each u32.
pub const MIST_V4: usize = MIST_N * MIST_N / 4;
/// Height samples across a cell, a side.
const SUB: usize = 3;
/// Cells of terrain read around the map, for the valleys at its edges.
const MARGIN: usize = 2;
/// Cells across all that is read.
const ALL: usize = MIST_N + 2 * MARGIN;
/// Rows of height samples read a frame while a new map is being made.
const ROWS_PER_FRAME: usize = 12;
/// Depth of the mist (m): over flat ground, and how much more in a valley
/// (v = 1); common.wgsl MIST_D0, MIST_DV.
pub const D0: f64 = 6.0;
pub const DV: f64 = 100.0;
/// Mist's extinction at full strength (1/m) in a deep valley: 3 / 450 m,
/// visibility under 500 m; the plains get an eighth of it, about 3.5 km
/// (common.wgsl `mist_along`).
pub const SIGMA: f64 = 3.0 / 450.0;

/// How valley-like a cell is (v): -1 open water (no mist), 0 a plain, 1 a
/// deep valley or a basin with a river or lake in it.
fn valley(relief: f64, near_water: f64, open_water: f64) -> f64 {
    if open_water > 0.75 {
        return -1.0;
    }
    (smooth(15.0, 150.0, relief) + 0.35 * smooth(0.02, 0.15, near_water)).min(1.0)
}

#[derive(Clone, Copy, Default)]
struct Stat {
    min: f32,
    sum: f32,
    n: u16,
    wet: u16,
    seen: u16,
}

struct Build {
    centre: DVec3,
    cell: f64,
    row: usize,
    stats: Vec<Stat>,
    /// time spent reading the terrain (s), frames it took
    spent: f64,
    frames: u32,
}

/// The valleys around the camera: for each cell of a square grid on the
/// ground, the level of the valley floor near it (the lowest ground within
/// two cells, smoothed) and how valley-like it is (`valley`). Made a few rows
/// of height samples a frame, again when the camera has moved on or climbed.
#[derive(Default)]
pub struct MistMap {
    /// the map in use: its centre (on the sphere), cell side (m), cells
    /// packed for the shaders, the lowest floor (the cells' floors are kept
    /// above it), the highest floor
    centre: DVec3,
    cell: f64,
    packed: Vec<[u32; 4]>,
    base: f32,
    top: f32,
    /// beyond the map: the region's floor (a low quartile of the cells') and
    /// its mean valley-likeness
    region: (f32, f32),
    /// samples that found no terrain when it was made (re-read when many)
    missing: f32,
    /// when it was made (wall clock: the game's clock stops when held or paused)
    made: Option<std::time::Instant>,
    build: Option<Build>,
}

/// The cell side (m) for a camera `agl` metres up: finer low down (the map
/// then about 29 km across), coarser and so wider high up, in steps of 1.5.
fn cell_for(agl: f64) -> f64 {
    let want = (agl * 0.3).clamp(600.0, 3000.0);
    let k = (want / 600.0).ln() / 1.5f64.ln();
    600.0 * 1.5f64.powf(k.round())
}

/// f32 to IEEE half (round to nearest, flushes tiny values, clamps huge ones).
fn f16_bits(x: f32) -> u16 {
    let b = x.to_bits();
    let sign = ((b >> 16) & 0x8000) as u32;
    let exp = ((b >> 23) & 0xff) as i32 - 127 + 15;
    let man = b & 0x7f_ffff;
    if exp <= 0 {
        return sign as u16;
    }
    if exp >= 31 {
        return (sign | 0x7bff) as u16;
    }
    let mut h = sign | ((exp as u32) << 10) | (man >> 13);
    if man & 0x1000 != 0 {
        h += 1;
    }
    h as u16
}

impl MistMap {
    /// Moves the map on: `want` when there is mist to draw; `ground` gives
    /// the terrain's height and whether it is water at (lat, lon) (radians).
    pub fn step(&mut self, cam: DVec3, agl: f64, want: bool, ground: &dyn Fn(f64, f64) -> Option<(f64, bool)>) {
        if !want {
            self.build = None;
            return;
        }
        let age = self.made.map_or(f64::INFINITY, |t| t.elapsed().as_secs_f64());
        let cell = cell_for(agl);
        let at = cam.normalize() * geo::R;
        if self.build.is_none() {
            let moved = if self.packed.is_empty() { f64::INFINITY } else { (at - self.centre).length() / self.cell };
            let resize = self.packed.is_empty() || (cell / self.cell).ln().abs() > 0.2;
            let stale = age > 60.0 || (self.missing > 0.05 && age > 2.0);
            if moved > 4.0 || resize || stale {
                // Centred on a whole cell of a grid of latitude and
                // longitude, so the same place gives the same map.
                let (la, lo, _) = geo::pos_to_lla(at);
                let step = cell / geo::R;
                let la = (la / step).round() * step;
                let lstep = step / la.cos().max(0.05);
                let c = geo::lla_to_pos(la, (lo / lstep).round() * lstep, 0.0);
                self.build = Some(Build { centre: c, cell, row: 0, stats: vec![Stat { min: f32::INFINITY, ..Default::default() }; ALL * ALL], spent: 0.0, frames: 0 });
            }
        }
        // The first map at once; later ones a few rows a frame.
        let rows = if self.packed.is_empty() { ALL * SUB } else { ROWS_PER_FRAME };
        if let Some(b) = self.build.as_mut() {
            let t0 = std::time::Instant::now();
            b.frames += 1;
            let (e, n, _) = geo::enu(b.centre);
            let fine = b.cell / SUB as f64;
            let half = (ALL * SUB) as f64 * 0.5;
            for _ in 0..rows {
                if b.row >= ALL * SUB {
                    break;
                }
                let j = b.row;
                let y = (j as f64 + 0.5 - half) * fine;
                for i in 0..ALL * SUB {
                    let x = (i as f64 + 0.5 - half) * fine;
                    let (la, lo, _) = geo::pos_to_lla(b.centre + e * x + n * y);
                    let s = &mut b.stats[(j / SUB) * ALL + i / SUB];
                    s.n += 1;
                    if let Some((h, w)) = ground(la, lo) {
                        let h = h as f32;
                        s.min = s.min.min(h);
                        s.sum += h;
                        s.seen += 1;
                        s.wet += w as u16;
                    }
                }
                b.row += 1;
            }
            b.spent += t0.elapsed().as_secs_f64();
            if b.row >= ALL * SUB {
                let b = self.build.take().unwrap();
                self.finish(b);
            }
        }
    }

    fn finish(&mut self, b: Build) {
        let t0 = std::time::Instant::now();
        let st = &b.stats;
        let at = |i: usize, j: usize| &st[j * ALL + i];
        let seen: usize = st.iter().map(|s| s.seen as usize).sum();
        let total: usize = st.iter().map(|s| s.n as usize).sum();
        self.missing = 1.0 - seen as f32 / total.max(1) as f32;
        // Each cell's floor (the lowest ground within two cells), relief (the
        // ground's mean height around it above that floor) and water.
        let mut floor = vec![f32::NAN; MIST_N * MIST_N];
        let mut v = vec![-1.0f32; MIST_N * MIST_N];
        for j in 0..MIST_N {
            for i in 0..MIST_N {
                let (ci, cj) = (i + MARGIN, j + MARGIN);
                let (mut lo, mut sum, mut cnt) = (f32::INFINITY, 0.0f32, 0u32);
                let (mut wet3, mut n3, mut wet5, mut n5) = (0u32, 0u32, 0u32, 0u32);
                for dj in 0..=2 * MARGIN {
                    for di in 0..=2 * MARGIN {
                        let s = at(ci + di - MARGIN, cj + dj - MARGIN);
                        if s.seen == 0 {
                            continue;
                        }
                        lo = lo.min(s.min);
                        sum += s.sum / s.seen as f32;
                        cnt += 1;
                        wet5 += s.wet as u32;
                        n5 += s.seen as u32;
                        if di.abs_diff(MARGIN) <= 1 && dj.abs_diff(MARGIN) <= 1 {
                            wet3 += s.wet as u32;
                            n3 += s.seen as u32;
                        }
                    }
                }
                if cnt == 0 {
                    continue;
                }
                let k = j * MIST_N + i;
                floor[k] = lo;
                let relief = (sum / cnt as f32 - lo) as f64;
                v[k] = valley(relief, wet3 as f64 / n3.max(1) as f64, wet5 as f64 / n5.max(1) as f64) as f32;
            }
        }
        // Smooth the floors (the minimum steps from cell to cell); cells the
        // terrain had not reached take their neighbours'.
        let mut sm = vec![0.0f32; MIST_N * MIST_N];
        for j in 0..MIST_N {
            for i in 0..MIST_N {
                let (mut s, mut w) = (0.0f32, 0.0f32);
                for dj in -1i32..=1 {
                    for di in -1i32..=1 {
                        let (x, y) = (i as i32 + di, j as i32 + dj);
                        if x < 0 || y < 0 || x >= MIST_N as i32 || y >= MIST_N as i32 {
                            continue;
                        }
                        let f = floor[y as usize * MIST_N + x as usize];
                        if f.is_nan() {
                            continue;
                        }
                        let k = if di == 0 && dj == 0 { 2.0 } else { 1.0 };
                        s += f * k;
                        w += k;
                    }
                }
                sm[j * MIST_N + i] = if w > 0.0 { s / w } else { 0.0 };
            }
        }
        // Beyond the map: the lower quartile of the floors, the mean valley-likeness.
        let mut sorted: Vec<f32> = (0..MIST_N * MIST_N).filter(|&k| !floor[k].is_nan()).map(|k| sm[k]).collect();
        sorted.sort_by(f32::total_cmp);
        let land: Vec<f32> = v.iter().cloned().filter(|&x| x >= 0.0).collect();
        self.region = (
            sorted.get(sorted.len() / 4).cloned().unwrap_or(0.0),
            if land.len() * 2 > v.len() { land.iter().sum::<f32>() / land.len() as f32 } else { -1.0 },
        );
        let base = sm.iter().cloned().fold(f32::INFINITY, f32::min);
        let base = if base.is_finite() { base } else { 0.0 };
        let top = sm.iter().cloned().fold(f32::NEG_INFINITY, f32::max).max(base);
        let mut packed = vec![[0u32; 4]; MIST_V4];
        for k in 0..MIST_N * MIST_N {
            let lo = f16_bits(sm[k] - base) as u32;
            let hi = f16_bits(v[k]) as u32;
            packed[k / 4][k % 4] = lo | (hi << 16);
        }
        self.centre = b.centre;
        self.cell = b.cell;
        self.packed = packed;
        self.base = base;
        self.top = top;
        self.made = Some(std::time::Instant::now());
        log::info!(
            "mist map: {MIST_N}x{MIST_N} cells of {:.0} m, terrain read in {:.1} ms over {} frames, made in {:.1} ms; {:.0}% unseen, floors {:.0}..{:.0} m",
            self.cell,
            b.spent * 1e3,
            b.frames,
            t0.elapsed().as_secs_f64() * 1e3,
            self.missing * 100.0,
            self.base,
            self.top
        );
    }

    /// Globals `mist_c`, `mist_e`, `mist_n`, `mist_r` and `mist` (common.wgsl
    /// `mist_along`): the map's centre from the camera (m) + its cell side
    /// (0: no map); its east axis + the lowest floor (m); its north axis + the
    /// highest top the mist can reach (m); beyond the map, the region's floor
    /// (m) and valley-likeness, and where the mist ends (m from the map's
    /// centre); the cells.
    pub fn globals(&self, cam: DVec3, g: &mut crate::render::Globals) {
        if self.packed.is_empty() {
            g.mist_c = [0.0; 4];
            return;
        }
        let (e, n, _) = geo::enu(self.centre);
        let c = self.centre - cam;
        let half = (MIST_N as f64 * 0.5 * self.cell) as f32;
        g.mist_c = [c.x as f32, c.y as f32, c.z as f32, self.cell as f32];
        g.mist_e = [e.x as f32, e.y as f32, e.z as f32, self.base];
        g.mist_n = [n.x as f32, n.y as f32, n.z as f32, self.top + (D0 + DV) as f32 * 1.4 + 10.0];
        g.mist_r = [self.region.0, self.region.1, half * 2.5, 0.0];
        g.mist.copy_from_slice(&self.packed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(lat: f64, lon: f64, doy: f64, solar: f64) -> Env {
        Env { lat, lon, doy, utc: (solar - lon / 15.0).rem_euclid(24.0), ground: 100.0, wind: 1.0, clouds: 0.0, alto: 0.0, deck: 0.0, rain: 0.0, temp: None, humidity: None }
    }

    #[test]
    fn climatology_is_plausible() {
        // Paris-ish: about 3 °C in mid January, 18-20 °C in July.
        let jan = clim_temp(48.9, 15.0);
        let jul = clim_temp(48.9, 200.0);
        assert!((1.0..5.0).contains(&jan), "{jan}");
        assert!((17.0..21.0).contains(&jul), "{jul}");
        // The south's January is its summer; the tropics barely change.
        assert!(clim_temp(-35.0, 15.0) > clim_temp(-35.0, 200.0) + 8.0);
        assert!((clim_temp(5.0, 15.0) - clim_temp(5.0, 200.0)).abs() < 4.0);
    }

    #[test]
    fn sunrise_and_elevation() {
        // Equinox: sunrise near 6, the sun up 41° at noon at 49° N.
        assert!((sunrise(49.0, 79.0) - 6.0).abs() < 0.2, "{}", sunrise(49.0, 79.0));
        assert!((sun_elevation(49.0, 79.0, 12.0) - 41.0).abs() < 1.0);
        // Long winter nights in the north.
        assert!(sunrise(49.0, 355.0) > 7.8);
        assert!(sun_elevation(49.0, 355.0, 12.0) < 19.0);
    }

    #[test]
    fn frost_on_a_clear_january_dawn_and_not_in_july() {
        let m = morning(&env(48.0, 2.0, 15.0, 8.0));
        assert!(m.frost_shade > 0.8 && m.frost_sun > 0.5, "{m:?}");
        // Gone from the sun by early afternoon, kept a while longer in shade.
        let noon = morning(&env(48.0, 2.0, 15.0, 13.5));
        assert!(noon.frost_sun < 0.05, "{noon:?}");
        assert_eq!(morning(&env(48.0, 2.0, 195.0, 6.0)).frost_shade, 0.0);
        // Cloud and wind keep the grass from cooling: no frost on a mild grey morning.
        let mut grey = env(48.0, 2.0, 300.0, 7.5);
        grey.clouds = 1.0;
        grey.alto = 1.0;
        grey.wind = 8.0;
        assert!(morning(&grey).frost_shade < 0.05);
        // A cold live report brings it whatever the climatology says.
        let mut live = env(48.0, 2.0, 120.0, 6.0);
        live.temp = Some(-2.0);
        assert!(morning(&live).frost_shade > 0.8);
    }

    #[test]
    fn mist_on_calm_autumn_mornings_burning_off() {
        let dawn = morning(&env(47.0, 1.0, 300.0, 7.0));
        assert!(dawn.mist > 0.4, "{dawn:?}");
        let mid = morning(&env(47.0, 1.0, 300.0, 11.0));
        assert!(mid.mist < 0.05, "{mid:?}");
        let pm = morning(&env(47.0, 1.0, 300.0, 15.0));
        assert_eq!(pm.mist, 0.0);
        // Wind or rain: none.
        let mut windy = env(47.0, 1.0, 300.0, 7.0);
        windy.wind = 9.0;
        assert!(morning(&windy).mist < 0.01);
        let mut wet = env(47.0, 1.0, 300.0, 7.0);
        wet.rain = 0.8;
        assert!(morning(&wet).mist < 0.01);
        // Less in midsummer than in autumn.
        assert!(morning(&env(47.0, 1.0, 170.0, 5.0)).mist < dawn.mist);
    }

    #[test]
    fn valleys_and_water() {
        assert_eq!(valley(5.0, 0.0, 0.0), 0.0);
        assert!(valley(200.0, 0.0, 0.0) > 0.99);
        assert!(valley(5.0, 0.1, 0.1) > 0.2);
        assert_eq!(valley(0.0, 1.0, 0.9), -1.0);
    }

    fn f16_value(h: u16) -> f32 {
        let s = if h & 0x8000 != 0 { -1.0 } else { 1.0 };
        let e = ((h >> 10) & 0x1f) as i32;
        let m = (h & 0x3ff) as f32;
        if e == 0 {
            return s * m * 2f32.powi(-24);
        }
        s * (1.0 + m / 1024.0) * 2f32.powi(e - 15)
    }

    #[test]
    fn shaders_use_the_same_constants() {
        let wgsl = include_str!("shaders/common.wgsl");
        let get = |name: &str| -> f64 {
            let line = wgsl.lines().find(|l| l.starts_with(&format!("const {name} ="))).unwrap_or_else(|| panic!("{name} missing"));
            line.split('=').nth(1).unwrap().split(';').next().unwrap().trim().trim_end_matches('u').parse().unwrap()
        };
        assert_eq!(get("MIST_N"), MIST_N as f64);
        assert_eq!(get("MIST_D0"), D0);
        assert_eq!(get("MIST_DV"), DV);
        assert!(wgsl.contains(&format!("mist: array<vec4u, {MIST_V4}>")));
        // The globals still fit a uniform buffer.
        let size = std::mem::size_of::<crate::render::Globals>();
        assert!(size <= 65536, "{size}");
    }

    #[test]
    fn halves_round_trip() {
        for x in [0.0f32, 1.0, -1.0, 0.35, 12.5, 431.7, 2047.0, 3999.0, -380.0] {
            let y = f16_value(f16_bits(x));
            assert!((y - x).abs() <= x.abs() * 1e-3 + 1e-3, "{x} {y}");
        }
    }

    #[test]
    fn a_valley_fills_and_the_hills_stand_out() {
        // A V-shaped valley running north-south through the map's middle,
        // 300 m deep, its floor at 100 m, a river along it.
        let mut m = MistMap::default();
        let centre = geo::lla_to_pos(45f64.to_radians(), 5f64.to_radians(), 0.0);
        let (e, _, _) = geo::enu(centre);
        let ground = move |la: f64, lo: f64| {
            let p = geo::lla_to_pos(la, lo, 0.0);
            let x = (p - centre).dot(e);
            Some((100.0 + (x.abs() * 0.3).min(300.0), x.abs() < 60.0))
        };
        m.step(centre, 500.0, true, &ground);
        assert!(!m.packed.is_empty());
        // (the region beyond: mostly the plateau, land)
        assert!(m.region.0 <= 400.5 && m.region.1 >= 0.0, "{:?}", m.region);
        let cell = |i: usize, j: usize| {
            let k = j * MIST_N + i;
            let u = m.packed[k / 4][k % 4];
            (f16_value(u as u16) + m.base, f16_value((u >> 16) as u16))
        };
        let mid = MIST_N / 2;
        let (floor, v) = cell(mid, mid);
        assert!((floor - 100.0).abs() < 30.0 && v > 0.8, "{floor} {v}");
        // Far up the valley side the floor is still the valley's, so the
        // mist's top (floor + a hundred metres at most) is well below the ground there.
        let (far_floor, _) = cell(1, mid);
        assert!(far_floor > 250.0, "{far_floor}");
        // Nothing to do when there is no mist.
        let mut idle = MistMap::default();
        idle.step(centre, 500.0, false, &ground);
        assert!(idle.packed.is_empty());
    }
}
