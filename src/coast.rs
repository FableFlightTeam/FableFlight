//! Fitting the coastline to the photo.
//!
//! The water comes from the vector tiles' polygons (OpenStreetMap), the ground
//! from a satellite photo, and the two rarely agree to the metre: our waves
//! then roll up the photographed beach, or the photo's own sea (still, with
//! its boats and sun glints) shows as a band beside ours. So near the line the
//! mask is moved to where the photo shows water.
//!
//! Per tile, on the mask's grid: texels well out at sea and well inland
//! (beyond the band, not too far either) train a Gaussian model of colour and
//! texture for each side. Texels in the band are classified by the log
//! likelihood ratio, smoothed over their neighbours, and pulled back toward the
//! polygons the further they are from the line. Each side must stay connected
//! to its main body, so a boat does not become an island and a dark car park
//! does not become a pond. Rivers, and bodies of water or land too small to
//! learn from (islets, ponds), keep their polygons. A tile whose two sides the
//! model cannot tell apart (a green lake between green fields, fog, a seam
//! between photos) keeps its polygons too.
use crate::sources::MASK;
use glam::{Mat4, Vec4};
use std::collections::VecDeque;

/// How far the line may move (m).
const BAND_M: f64 = 40.0;
/// ... and at most this many texels (fine tiles).
const MAX_BAND: usize = 12;
/// Training texels lie this many texels beyond the band, at most.
const TRAIN: f32 = 24.0;
/// Fewest training texels per side.
const MIN_SAMPLES: usize = 150;
/// The model must sort at least this share of each side's training texels.
const MIN_ACC: f32 = 0.92;
/// Log likelihood ratios are kept within this.
const LLR_MAX: f32 = 4.0;

/// Water classes (sources.rs `water_mask`, G = class * 80).
const OCEAN: u8 = 1;
const LAKE: u8 = 2;
const RIVER: u8 = 3;

/// Harbour basins, marinas and lagoons open to the sea are mapped as plain
/// water ("lake" in the vector tiles' classes) beside the ocean's polygon, and
/// would be coloured and stirred as a lake with a hard edge where they meet
/// the sea. In `cls` (n x n water classes, 0 dry), any lake joined to the
/// ocean becomes ocean. The grid should reach past the tile being built
/// (sources.rs `open_to_sea`): a basin often meets the sea in the next tile.
/// Returns whether anything changed.
pub fn harbours(cls: &mut [u8], n: usize) -> bool {
    if cls.len() != n * n {
        return false;
    }
    let mut seen: Vec<bool> = cls.iter().map(|&c| c == OCEAN).collect();
    let mut q: VecDeque<usize> = (0..n * n).filter(|&i| seen[i]).collect();
    if q.is_empty() {
        return false;
    }
    let lake: Vec<bool> = cls.iter().map(|&c| c == LAKE).collect();
    let mut moved = false;
    flood(&mut q, &mut seen, n, |j| lake[j], |_, j| {
        cls[j] = OCEAN;
        moved = true;
    });
    moved
}

/// Moves the water's edge in `mask` (RGBA, MASK x MASK: R coverage, G class * 80)
/// to the water in `img` (RGBA, `img_size` square, the same footprint).
/// `texel_m`: size of a mask texel (m). Returns whether anything moved.
pub fn fit(mask: &mut [u8], img: &[u8], img_size: usize, texel_m: f64) -> bool {
    let n = MASK;
    if mask.len() != n * n * 4 || img.len() != img_size * img_size * 4 || img_size == 0 {
        return false;
    }
    let band = ((BAND_M / texel_m).floor() as usize).min(MAX_BAND);
    if band < 2 {
        return false;
    }
    let class = |i: usize| ((mask[i * 4 + 1] as f32 / 80.0).round() as u8).min(3);
    let wet = |i: usize| mask[i * 4] > 127;
    let river: Vec<bool> = (0..n * n).map(|i| wet(i) && class(i) == RIVER).collect();
    let sea: Vec<bool> = (0..n * n).map(|i| wet(i) && !river[i]).collect();
    let land: Vec<bool> = (0..n * n).map(|i| !wet(i)).collect();
    if !sea.contains(&true) || !land.contains(&true) {
        return false;
    }
    let d_sea = distance_to(&sea, n);
    let d_land = distance_to(&land, n);
    // How far a texel is from the line, on its own side.
    let depth = |i: usize| if sea[i] { d_land[i] } else { d_sea[i] };
    let bandf = band as f32;

    let feat = features(img, img_size, n);

    // Training: each side beyond the band.
    let pick = |side: &[bool]| -> Vec<Vec4> {
        (0..n * n).filter(|&i| side[i] && depth(i) > bandf + 1.0 && depth(i) <= bandf + 1.0 + TRAIN).map(|i| feat[i]).collect()
    };
    let (ws, ls) = (pick(&sea), pick(&land));
    if ws.len() < MIN_SAMPLES || ls.len() < MIN_SAMPLES {
        return false;
    }
    let (Some(gw), Some(gl)) = (Gauss::fit(&ws), Gauss::fit(&ls)) else { return false };
    let llr = |f: Vec4| (gw.log_p(f) - gl.log_p(f)).clamp(-LLR_MAX, LLR_MAX);
    let acc = |s: &[Vec4], want: bool| s.iter().filter(|f| (llr(**f) > 0.0) == want).count() as f32 / s.len() as f32;
    if acc(&ws, true) < MIN_ACC || acc(&ls, false) < MIN_ACC {
        return false;
    }

    // Bodies with nothing beyond the band (islets, ponds, piers) stay as drawn.
    let deep_sea = has_deep(&sea, &|i| depth(i) > bandf, n);
    let deep_land = has_deep(&land, &|i| depth(i) > bandf, n);
    let movable = |i: usize| !river[i] && depth(i) <= bandf && if sea[i] { deep_sea[i] } else { deep_land[i] };

    // Score: the photo's verdict, smoothed over 5 x 5 texels (a lone texel never
    // moves the line), plus a pull toward the polygons.
    let raw: Vec<f32> = (0..n * n)
        .map(|i| {
            if movable(i) {
                llr(feat[i])
            } else if sea[i] {
                LLR_MAX
            } else if land[i] {
                -LLR_MAX
            } else {
                0.0
            }
        })
        .collect();
    let mut score = vec![0f32; n * n];
    for y in 0..n {
        for x in 0..n {
            let i = y * n + x;
            if !movable(i) {
                continue;
            }
            let (mut s, mut c) = (0.0, 0.0);
            for dy in -2i32..=2 {
                for dx in -2i32..=2 {
                    let (xx, yy) = (x as i32 + dx, y as i32 + dy);
                    if xx < 0 || yy < 0 || xx >= n as i32 || yy >= n as i32 {
                        continue;
                    }
                    let w = [1.0, 2.0, 3.0][2 - dx.abs().max(dy.abs()) as usize];
                    s += raw[yy as usize * n + xx as usize] * w;
                    c += w;
                }
            }
            let side = if sea[i] { 1.0 } else { -1.0 };
            score[i] = s / c + side * (0.4 + 2.5 * (depth(i) - 1.0).max(0.0) / bandf);
        }
    }
    let want_wet = |i: usize| if movable(i) { score[i] > 0.0 } else { sea[i] };

    // Water spreads from the sea's own texels through texels that want to be
    // wet, carrying its class; land likewise through texels that want to be dry.
    let mut new_class = vec![0u8; n * n];
    let mut reached = vec![false; n * n];
    let mut q = VecDeque::new();
    for i in 0..n * n {
        if sea[i] && want_wet(i) {
            reached[i] = true;
            new_class[i] = class(i);
            q.push_back(i);
        }
    }
    flood(&mut q, &mut reached, n, |i| movable(i) && !sea[i] && want_wet(i), |from, to| new_class[to] = new_class[from]);
    let wet_now: Vec<bool> = (0..n * n).map(|i| reached[i]).collect();
    let mut dry = vec![false; n * n];
    for i in 0..n * n {
        if land[i] && !river[i] && !wet_now[i] {
            dry[i] = true;
            q.push_back(i);
        }
    }
    flood(&mut q, &mut dry, n, |i| movable(i) && sea[i] && !want_wet(i), |_, _| {});

    let mut moved = false;
    for i in 0..n * n {
        if !movable(i) {
            continue;
        }
        // Dry only where land reached it; a wet patch cut off from the sea dries back.
        let w = if sea[i] { !dry[i] } else { wet_now[i] };
        let soft = 1.0 / (1.0 + (-score[i]).exp());
        let r = if w { soft.max(0.55) } else { soft.min(0.45) };
        mask[i * 4] = (r * 255.0).round() as u8;
        if w && !sea[i] {
            mask[i * 4 + 1] = new_class[i] * 80;
        } else if !w && sea[i] {
            mask[i * 4 + 1] = 0;
        }
        moved |= w != sea[i];
    }
    moved
}

/// Per mask texel: mean colour (sRGB, 0..1) and the spread of brightness
/// around it (water is smooth, land textured).
fn features(img: &[u8], s: usize, n: usize) -> Vec<Vec4> {
    let mut col = vec![[0f32; 3]; n * n];
    let mut luma = vec![0f32; n * n];
    for y in 0..n {
        let (y0, y1) = (y * s / n, ((y + 1) * s / n).max(y * s / n + 1).min(s));
        for x in 0..n {
            let (x0, x1) = (x * s / n, ((x + 1) * s / n).max(x * s / n + 1).min(s));
            let mut c = [0f32; 3];
            for py in y0..y1 {
                for px in x0..x1 {
                    let p = &img[(py * s + px) * 4..];
                    for k in 0..3 {
                        c[k] += p[k] as f32;
                    }
                }
            }
            let k = 1.0 / (255.0 * ((y1 - y0) * (x1 - x0)) as f32);
            let c = [c[0] * k, c[1] * k, c[2] * k];
            col[y * n + x] = c;
            luma[y * n + x] = 0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2];
        }
    }
    // The least spread over the four 2 x 2 windows holding the texel: next to
    // the shore one of them still lies on the texel's own side.
    let at = |x: i32, y: i32| luma[(y.clamp(0, n as i32 - 1) as usize) * n + x.clamp(0, n as i32 - 1) as usize];
    let mut out = Vec::with_capacity(n * n);
    for y in 0..n as i32 {
        for x in 0..n as i32 {
            let mut var = f32::MAX;
            for (ox, oy) in [(-1, -1), (0, -1), (-1, 0), (0, 0)] {
                let l = [at(x + ox, y + oy), at(x + ox + 1, y + oy), at(x + ox, y + oy + 1), at(x + ox + 1, y + oy + 1)];
                let m = l.iter().sum::<f32>() * 0.25;
                var = var.min(l.iter().map(|v| (v - m) * (v - m)).sum::<f32>() * 0.25);
            }
            let [r, g, b] = col[y as usize * n + x as usize];
            out.push(Vec4::new(r, g, b, var.sqrt() * 4.0));
        }
    }
    out
}

/// Chamfer distance (texels) to the nearest texel in `set` (0 inside it).
fn distance_to(set: &[bool], n: usize) -> Vec<f32> {
    const D: f32 = std::f32::consts::SQRT_2;
    let mut d: Vec<f32> = set.iter().map(|s| if *s { 0.0 } else { f32::MAX }).collect();
    for y in 0..n {
        for x in 0..n {
            let i = y * n + x;
            let mut v = d[i];
            if x > 0 {
                v = v.min(d[i - 1] + 1.0);
            }
            if y > 0 {
                v = v.min(d[i - n] + 1.0);
                if x > 0 {
                    v = v.min(d[i - n - 1] + D);
                }
                if x + 1 < n {
                    v = v.min(d[i - n + 1] + D);
                }
            }
            d[i] = v;
        }
    }
    for y in (0..n).rev() {
        for x in (0..n).rev() {
            let i = y * n + x;
            let mut v = d[i];
            if x + 1 < n {
                v = v.min(d[i + 1] + 1.0);
            }
            if y + 1 < n {
                v = v.min(d[i + n] + 1.0);
                if x + 1 < n {
                    v = v.min(d[i + n + 1] + D);
                }
                if x > 0 {
                    v = v.min(d[i + n - 1] + D);
                }
            }
            d[i] = v;
        }
    }
    d
}

/// For each texel of `set`: whether its connected body (4-neighbours) holds
/// any texel for which `deep` is true.
fn has_deep(set: &[bool], deep: &dyn Fn(usize) -> bool, n: usize) -> Vec<bool> {
    let mut out = vec![false; n * n];
    let mut seen = vec![false; n * n];
    let mut q = VecDeque::new();
    for i in 0..n * n {
        if set[i] && deep(i) && !seen[i] {
            seen[i] = true;
            q.push_back(i);
        }
    }
    flood(&mut q, &mut seen, n, |i| set[i], |_, _| {});
    for i in 0..n * n {
        out[i] = set[i] && seen[i];
    }
    out
}

/// Breadth-first spread from the queued texels into 4-neighbours that `pass`,
/// marking them in `seen`; `step(from, to)` runs for each one reached.
fn flood(q: &mut VecDeque<usize>, seen: &mut [bool], n: usize, pass: impl Fn(usize) -> bool, mut step: impl FnMut(usize, usize)) {
    while let Some(i) = q.pop_front() {
        let (x, y) = (i % n, i / n);
        let mut go = |j: usize| {
            if !seen[j] && pass(j) {
                seen[j] = true;
                step(i, j);
                q.push_back(j);
            }
        };
        if x > 0 {
            go(i - 1);
        }
        if x + 1 < n {
            go(i + 1);
        }
        if y > 0 {
            go(i - n);
        }
        if y + 1 < n {
            go(i + n);
        }
    }
}

/// A Gaussian over the features, full covariance.
struct Gauss {
    mean: Vec4,
    inv: Mat4,
    log_det: f32,
}

impl Gauss {
    fn fit(s: &[Vec4]) -> Option<Self> {
        let k = 1.0 / s.len() as f32;
        let mean = s.iter().copied().sum::<Vec4>() * k;
        let mut c = [[0f32; 4]; 4];
        for f in s {
            let d = *f - mean;
            for a in 0..4 {
                for b in 0..4 {
                    c[a][b] += d[a] * d[b] * k;
                }
            }
        }
        // A floor under the spread: photos are 8-bit and JPEG-smoothed.
        for (a, row) in c.iter_mut().enumerate() {
            row[a] += 4e-4;
        }
        let m = Mat4::from_cols_array_2d(&c);
        let det = m.determinant();
        if !det.is_finite() || det <= 0.0 {
            return None;
        }
        Some(Gauss { mean, inv: m.inverse(), log_det: det.ln() })
    }

    fn log_p(&self, f: Vec4) -> f32 {
        let d = f - self.mean;
        -0.5 * (d.dot(self.inv * d) + self.log_det)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A photo whose sea (blue, smooth) lies left of `edge_px` and sand
    /// (bright, speckled) right of it, plus whatever `extra` paints.
    fn photo(s: usize, edge_px: usize, extra: impl Fn(usize, usize) -> Option<[u8; 3]>) -> Vec<u8> {
        let mut img = vec![0u8; s * s * 4];
        let mut h: u32 = 12345;
        for y in 0..s {
            for x in 0..s {
                h = h.wrapping_mul(1_103_515_245).wrapping_add(12345);
                let r = ((h >> 16) % 40) as u8;
                let c = extra(x, y).unwrap_or(if x < edge_px { [20 + r / 8, 60 + r / 8, 90 + r / 8] } else { [170 + r, 150 + r, 110 + r] });
                img[(y * s + x) * 4..(y * s + x) * 4 + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
            }
        }
        img
    }

    /// Ocean polygons left of `edge` (mask texels).
    fn mask(edge: usize) -> Vec<u8> {
        let mut m = vec![0u8; MASK * MASK * 4];
        for y in 0..MASK {
            for x in 0..edge {
                m[(y * MASK + x) * 4] = 255;
                m[(y * MASK + x) * 4 + 1] = 80;
            }
        }
        m
    }

    fn wet(m: &[u8], x: usize, y: usize) -> bool {
        m[(y * MASK + x) * 4] > 127
    }

    #[test]
    fn moves_the_line_to_the_photo() {
        // The photo's shore at 128, the polygons 6 texels out to sea and 6
        // inland; the pull toward the polygons may leave it a texel short.
        for poly in [122, 134] {
            let img = photo(MASK, 128, |_, _| None);
            let mut m = mask(poly);
            assert!(fit(&mut m, &img, MASK, 4.0));
            for y in [10, 128, 240] {
                assert!(wet(&m, 125, y) && wet(&m, 126, y), "poly {poly}: sea side stays wet");
                assert!(!wet(&m, 129, y) && !wet(&m, 130, y), "poly {poly}: sand side dries");
                assert_eq!(m[(y * MASK + 126) * 4 + 1], 80, "new water takes the ocean class");
            }
        }
    }

    #[test]
    fn finer_photo_too() {
        let img = photo(MASK * 2, 256, |_, _| None);
        let mut m = mask(134);
        assert!(fit(&mut m, &img, MASK * 2, 4.0));
        assert!(wet(&m, 126, 50) && !wet(&m, 129, 50));
    }

    #[test]
    fn keeps_the_polygons_when_the_photo_cannot_tell() {
        let img = photo(MASK, 0, |_, _| None); // all sand
        let mut m = mask(128);
        let before = m.clone();
        assert!(!fit(&mut m, &img, MASK, 4.0));
        assert_eq!(m, before);
    }

    #[test]
    fn coarse_tiles_are_left_alone() {
        let img = photo(MASK, 128, |_, _| None);
        let mut m = mask(134);
        assert!(!fit(&mut m, &img, MASK, 30.0));
    }

    #[test]
    fn a_boat_stays_at_sea_and_a_pond_stays_on_land() {
        // A white boat 3 texels off the shore; a dark pond-coloured car park inland
        // but cut off from the sea by sand.
        let img = photo(MASK, 128, |x, y| {
            if (122..125).contains(&x) && (60..64).contains(&y) {
                Some([235, 235, 230])
            } else if (133..136).contains(&x) && (150..154).contains(&y) {
                Some([22, 62, 92])
            } else {
                None
            }
        });
        let mut m = mask(128);
        fit(&mut m, &img, MASK, 4.0);
        assert!(wet(&m, 123, 62), "the boat is not an island");
        assert!(!wet(&m, 134, 152), "the car park is not a pond");
    }

    #[test]
    fn rivers_are_kept() {
        let img = photo(MASK, 128, |_, _| None);
        let mut m = mask(128);
        // A river across the sand, the photo showing sand under it.
        for y in 0..MASK {
            for x in 160..166 {
                m[(y * MASK + x) * 4] = 255;
                m[(y * MASK + x) * 4 + 1] = 240;
            }
        }
        fit(&mut m, &img, MASK, 4.0);
        assert!(wet(&m, 162, 100));
    }

    #[test]
    fn a_basin_by_the_sea_is_sea_and_a_lake_inland_stays_a_lake() {
        let n = 64;
        let mut c = vec![0u8; n * n];
        let mut put = |x0: usize, x1: usize, y0: usize, y1: usize, v: u8| {
            for y in y0..y1 {
                for x in x0..x1 {
                    c[y * n + x] = v;
                }
            }
        };
        put(0, 20, 0, n, 1); // the sea
        put(20, 30, 5, 15, 2); // a harbour basin against it
        put(40, 50, 40, 50, 2); // a lake well inland
        put(52, 56, 0, n, 3); // a river
        assert!(harbours(&mut c, n));
        assert_eq!(c[10 * n + 25], 1);
        assert_eq!(c[45 * n + 45], 2);
        assert_eq!(c[45 * n + 54], 3);
        assert!(!harbours(&mut c, n));
    }
}
