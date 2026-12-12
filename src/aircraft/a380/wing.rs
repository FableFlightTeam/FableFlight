//! The wings: the gull-shaped supercritical wing as `dims` lays it out,
//! its fixed leading and trailing edges, the two droop noses and six slats,
//! the three flaps a side on their tracks with the flap-track fairings'
//! moving tails, the three ailerons, the eight spoilers, the tip fence with
//! its lights, fuel tank access panels, vents, the jettison outlet, static
//! dischargers, the wing gear's bay in the lower skin and the spars and ribs
//! a torn wing shows.
//!
//! # References
//!
//! - Planform, control and high-lift stations: the AC's plan view (p35),
//!   read from its vector lines (see `dims`); the dihedral and the devices'
//!   travel checked against the AC's ground clearances of the extended
//!   slats, flaps, spoilers, ailerons and flap tracks (p38-43; the tests
//!   below print them side by side).
//! - Arrangement and actuation (droop noses on hinged arms, slats on
//!   curved tracks, six outboard spoiler pairs doing roll, three ailerons):
//!   Airbus, *A380 Flight Controls* (2007), and van den Bossche, ICAS 2006
//!   (see `dims`).
//! - Shapes not dimensioned anywhere found (the section, the fence's
//!   outline, the flap-track fairings' depth, the access panels, vents and
//!   lights) are ESTIMATES from photographs, e.g.
//!   https://commons.wikimedia.org/wiki/File:Airbus_A380_blue_sky.jpg (the
//!   underside: flap-track fairings, pylons),
//!   https://commons.wikimedia.org/wiki/File:A380_wingtip.jpg (the fence),
//!   https://commons.wikimedia.org/wiki/File:Emirates_A380_wing.jpg (the
//!   upper surface, spoilers and flaps), and are marked [est] where set.
//!
//! # The section
//!
//! An aft-loaded supercritical section [est: the A380's is not published]:
//! its thickness peaks at 38% of the chord and stays full aft, the nose is
//! blunter than a NACA four-digit's, and the camber line is loaded aft
//! (highest at 68%, the lower surface cusped toward the trailing edge). The
//! thickness is `dims::wing_tc` (13.5% at the side of the body, 10.5% at
//! the kink, 8.5% at the tip [est]); the camber `CAMBER` falls from 2.6% at
//! the root to 1.2% at the tip [est], the incidence (washout) is
//! `dims::wing_inc`.
//!
//! # Simplifications
//!
//! - No flex: the wing is rigid in its static MRW shape (the gull in `dims`);
//!   in flight the real one bends up by metres.
//! - One spoiler input moves all sixteen panels (speedbrake, ground spoilers
//!   and roll): on the real aircraft spoilers 1 and 2 do not do roll.
//! - The slats run to 20° with `Input::Slats` and on to 23° with the flaps
//!   from CONF 3; the droop noses to 20° [est].
use super::*;
use glam::Quat;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

// ---------------------------------------------------------------- the section

/// Camber of the section at the side of the body, the kink and the tip [est].
const CAMBER: [f32; 3] = [0.026, 0.018, 0.012];

/// A value at the side of the body, the kink and the tip, linear between.
fn rkt(x: f32, v: [f32; 3]) -> f32 {
    let x = x.abs();
    if x <= Y_SOB {
        v[0]
    } else if x <= Y_KINK {
        v[0] + (v[1] - v[0]) * (x - Y_SOB) / (Y_KINK - Y_SOB)
    } else {
        v[1] + (v[2] - v[1]) * ((x - Y_KINK) / (SPAN - Y_KINK)).min(1.0)
    }
}

/// The supercritical section at span station s: (camber line, half
/// thickness) as fractions of the chord at chord fraction x. The thickness
/// polynomial is solved for 0.5 t at x 0.38 (its maximum), 0.29 t at 0.8 and
/// a 1.2% t trailing edge, with a blunt nose (1.60 √x against NACA's
/// 1.48); the camber line x (1 - x) (1 + 3x²) peaks at 0.68.
fn sc(s: f32, x: f32) -> (f32, f32) {
    let x = x.clamp(0.0, 1.0);
    let f = 1.60 * x.sqrt() - 1.361_26 * x + 0.471_175 * x * x - 0.661_733 * x * x * x - 0.036_182 * x * x * x * x;
    let g = x * (1.0 - x) * (1.0 + 3.0 * x * x) / 0.519_517;
    (rkt(s, CAMBER) * g, wing_tc(s) * f.max(0.0))
}

/// A point on the wing (right side): span station s, chord fraction xc,
/// side +1 upper, -1 lower, 0 the camber line. `nose` >= 0 rounds the
/// section off to start at that chord fraction (a control surface behind
/// its hinge, as `Foil::pt`).
pub(super) fn wptn(s: f32, xc: f32, side: f32, nose: f32) -> Vec3 {
    let k = wing_sect(s);
    let (yc, mut yt) = sc(s, xc);
    if nose >= 0.0 {
        yt *= 0.88 * ((xc - nose).max(0.0) / 0.07).min(1.0).sqrt();
    }
    k.le + k.cdir * (xc * k.c) + k.up * (k.c * (yc + side * yt))
}
pub(super) fn wpt(s: f32, xc: f32, side: f32) -> Vec3 {
    wptn(s, xc, side, -1.0)
}
/// The fixed leading edge behind a slat: the section from chord fraction
/// `x0` rounded into a nose that reaches the full section at `XF_SLAT`.
fn wpt_fixed_nose(s: f32, xc: f32, side: f32, x0: f32) -> Vec3 {
    if x0 <= 0.0 || xc >= XF_SLAT {
        return wpt(s, xc, side);
    }
    let k = wing_sect(s);
    let (yc, yt) = sc(s, xc);
    let u = ((xc - x0) / (XF_SLAT - x0)).clamp(0.0, 1.0);
    k.le + k.cdir * (xc * k.c) + k.up * (k.c * (yc + side * yt * u.sqrt() * (0.94 + 0.06 * u)))
}
/// Point and outward normal on the wing's skin.
pub(super) fn wframe(s: f32, xc: f32, side: f32) -> (Vec3, Vec3) {
    let p = wpt(s, xc, side);
    let ds = wpt(s + 0.01, xc, side) - wpt(s - 0.01, xc, side);
    let dx = wpt(s, (xc + 0.002).min(1.0), side) - wpt(s, (xc - 0.002).max(0.0), side);
    (p, (dx.cross(ds) * side).normalize_or_zero())
}
/// Chord fraction at body station z on the section at span station s.
pub(super) fn xc_at(s: f32, z: f32) -> f32 {
    let k = wing_sect(s);
    (z - k.le.z) / (k.c * k.cdir.z)
}
/// Height of the wing's lower skin over body point (x, z), if it is there.
pub(super) fn wing_lower_y(x: f32, z: f32) -> Option<f32> {
    let s = x.abs();
    if s > SPAN || s < WING_ROOT_X {
        return None;
    }
    let xc = xc_at(s, z);
    (0.0..=1.0).contains(&xc).then(|| wpt(s, xc, -1.0).y)
}

// ---------------------------------------------------------------- the trailing edge's layout

/// The fixed leading edge behind each slat starts here (a rounded nose
/// inside the slat's cove).
const SLAT_NOSE: f32 = XF_SLAT * 0.45;
/// The gaps between neighbouring movables and the wing (m).
const GAP: f32 = 0.015;

#[derive(Clone, Copy, PartialEq)]
enum Le {
    Fixed,
    Droop,
    Slat,
}
#[derive(Clone, Copy, PartialEq)]
enum Te {
    Plain,
    Flap(usize),
    Aileron,
}
fn le_kind(s: f32) -> Le {
    if DROOP.iter().any(|d| s > d[0] && s < d[1]) {
        Le::Droop
    } else if SLATS.iter().any(|d| s > d[0] && s < d[1]) {
        Le::Slat
    } else {
        Le::Fixed
    }
}
fn te_kind(s: f32) -> Te {
    if let Some(k) = FLAPS.iter().position(|f| s > f[0] && s < f[1]) {
        Te::Flap(k)
    } else if AILERONS.iter().any(|a| s > a[0] && s < a[1]) {
        Te::Aileron
    } else {
        Te::Plain
    }
}
fn under_spoiler(s: f32) -> bool {
    SPOILERS.iter().any(|p| s > p[0] && s < p[1])
}
/// Where the fixed upper skin ends aft: the trailing edge, the aileron's
/// hinge, the spoilers' hinge line, or (with no spoiler over the flap) the
/// shroud reaching back over the flap's nose.
fn upper_end(te: Te, spoiler: bool, s: f32) -> f32 {
    match te {
        Te::Plain => 1.0,
        Te::Aileron => XF_AIL,
        Te::Flap(_) if spoiler => spoiler_hinge_xc(s),
        Te::Flap(k) => spoiler_hinge_xc(s).max(XF_FLAP[k] + 0.025),
    }
}
/// Where the fixed lower skin ends aft: the trailing edge, the aileron's hinge, the lip of the flap's cove.
fn lower_end(te: Te, _s: f32) -> f32 {
    match te {
        Te::Plain => 1.0,
        Te::Aileron => XF_AIL,
        Te::Flap(k) => XF_FLAP[k] - 0.01,
    }
}
/// Where the wing's skins end: the fence's middle plane, which the skins
/// reach into (the fence's outer face is the published span).
const TIP: f32 = SPAN - 0.12;

// ---------------------------------------------------------------- skin builders

/// One surface (`side` +1 upper, -1 lower) between span stations s0..s1
/// and chord fractions a(s)..b(s), clustered toward both ends; uv = (span
/// station, ± chord position m).
#[allow(clippy::too_many_arguments)]
fn surf(m: &mut Mesh, mat: &Mat, s0: f32, s1: f32, side: f32, a: &dyn Fn(f32) -> f32, b: &dyn Fn(f32) -> f32, nx: usize, nose: f32, lift: f32) {
    let ns = ((s1 - s0) * 2.0).ceil().max(1.0) as usize;
    let rows: Vec<Vec<SP>> = (0..=ns)
        .map(|i| {
            let s = s0 + (s1 - s0) * i as f32 / ns as f32;
            let (xa, xb) = (a(s), b(s));
            let c = chord(s);
            (0..=nx)
                .map(|j| {
                    let u = j as f32 / nx as f32;
                    let xc = xa + (xb - xa) * (0.5 - 0.5 * (PI * u).cos());
                    let mut p = wptn(s, xc, side, nose);
                    if lift != 0.0 {
                        p += wframe(s, xc, side).1 * lift;
                    }
                    let wear = if nose >= 0.0 { 0.2 * (1.0 - smoothstep(0.0, 0.08, xc - nose)) } else { 1.0 - smoothstep(0.0, 0.1, xc) };
                    (p, [s, side * xc * c], wear)
                })
                .collect()
        })
        .collect();
    m.grid(mat, &rows, false, side > 0.0);
}

/// The skin round the leading edge: the upper surface from `xu(s)` forward
/// round the nose at `x0` (0, or the fixed nose behind a slat) to the lower
/// surface at `xl(s)`, as one grid so the nose's normals are smooth.
#[allow(clippy::too_many_arguments)]
fn wrap(m: &mut Mesh, mat: &Mat, s0: f32, s1: f32, x0: f32, xu: &dyn Fn(f32) -> f32, xl: &dyn Fn(f32) -> f32, nx: usize) {
    let ns = ((s1 - s0) * 2.0).ceil().max(1.0) as usize;
    let rows: Vec<Vec<SP>> = (0..=ns)
        .map(|i| {
            let s = s0 + (s1 - s0) * i as f32 / ns as f32;
            let c = chord(s);
            let mut row = Vec::with_capacity(2 * nx + 1);
            for j in 0..=2 * nx {
                let (side, w, xe) = if j <= nx { (1.0, 1.0 - j as f32 / nx as f32, xu(s)) } else { (-1.0, (j - nx) as f32 / nx as f32, xl(s)) };
                let xc = x0 + (xe - x0) * (1.0 - (w * FRAC_PI_2).cos());
                let wear = 1.0 - smoothstep(x0, x0 + 0.1, xc);
                row.push((wpt_fixed_nose(s, xc, side, x0), [s, side * xc * c], wear));
            }
            row
        })
        .collect();
    m.grid(mat, &rows, false, false);
}

/// A flat web across the section at chord fraction x(s), between the
/// upper and lower surfaces (or from the lower surface up to `top` m under
/// the upper one).
fn web(m: &mut Mesh, mat: &Mat, s0: f32, s1: f32, x: &dyn Fn(f32) -> f32, nose: f32) {
    let ns = ((s1 - s0) * 2.0).ceil().max(1.0) as usize;
    m.patch(mat, ns, 2, false, |a, b| {
        let s = s0 + (s1 - s0) * a;
        let p = wptn(s, x(s), 1.0, nose).lerp(wptn(s, x(s), -1.0, nose), b);
        (p, [s, b], 0.0)
    });
}

/// The section at span station s closed by a flat end, between chord
/// fractions a and b (upper and lower), `nose` as `wptn`.
fn cap(m: &mut Mesh, mat: &Mat, s: f32, a: f32, b: f32, nose: f32) {
    let k = wing_sect(s);
    let n = 16;
    let mut pts = Vec::new();
    for j in 0..=2 * n {
        let (side, w) = if j <= n { (1.0, 1.0 - j as f32 / n as f32) } else { (-1.0, (j - n) as f32 / n as f32) };
        let xc = a + (b - a) * (1.0 - (w * FRAC_PI_2).cos());
        pts.push(wptn(s, xc, side, nose));
    }
    pts.pop();
    outline_face(m, mat, &pts, k.le, k.cdir, k.up);
}

/// A flat face over a closed outline lying (near enough) in the plane of `ax`, `ay` through `o`.
fn outline_face(m: &mut Mesh, mat: &Mat, pts: &[Vec3], o: Vec3, ax: Vec3, ay: Vec3) {
    let ay = (ay - ax * ay.dot(ax)).normalize();
    let mut flat: Vec<f64> = Vec::with_capacity(pts.len() * 2);
    for p in pts {
        let d = *p - o;
        flat.extend([d.dot(ax) as f64, d.dot(ay) as f64]);
    }
    let tris = earcutr::earcut(&flat, &[], 2).unwrap_or_default();
    let n = ax.cross(ay).normalize();
    let b = m.v.len() as u32;
    for (k, p) in pts.iter().enumerate() {
        m.push(*p, n, [flat[2 * k] as f32, flat[2 * k + 1] as f32], mat, 0.0);
    }
    m.i.extend(tris.iter().map(|&t| b + t as u32));
}

// ---------------------------------------------------------------- small parts

/// A static discharger: a thin rod trailing aft from a trailing edge, its brush tip at the end.
pub(super) fn wick(m: &mut Mesh, at: Vec3, dir: Vec3) {
    let d = dir.normalize();
    m.rbox(&mt(mat::SATIN, 0.5, 0.5, 0.5), at + d * 0.012, Vec3::new(0.014, 0.007, 0.035), 0.004, Quat::from_rotation_arc(Vec3::Z, d));
    m.tube(&DARK, &[at - d * 0.02, at + d * 0.20], &|t| 0.007 * (1.0 - 0.45 * t), 6, true);
    m.tube(&mt(mat::SATIN, 0.35, 0.35, 0.36), &[at + d * 0.20, at + d * 0.24], &|_| 0.0024, 4, true);
}
/// Painted-over fastener heads (the scheme's paint, `mat::LIVERY`): small domes.
const PAINTED_SCREW: Mat = mt(mat::LIVERY, 0.80, 0.80, 0.78);
pub(super) fn screw_row(m: &mut Mesh, pts: &[(Vec3, Vec3)], r: f32, seed: f32) {
    for (k, (p, n)) in pts.iter().enumerate() {
        m.screw(&PAINTED_SCREW, *p + *n * 0.0008, *n, r, seed + k as f32 * 1.37);
    }
}
/// An oval access panel on the skin: a thin raised plate with its screws.
fn access_panel(m: &mut Mesh, p: Vec3, n: Vec3, along: Vec3, a: f32, b: f32, screws: usize) {
    let along = (along - n * along.dot(n)).normalize();
    let across = n.cross(along);
    let ring: Vec<Vec3> = (0..28).map(|k| { let t = k as f32 / 28.0 * TAU; p + n * 0.003 + along * (a * t.cos()) + across * (b * t.sin()) }).collect();
    m.fan(&SKIN, p + n * 0.003, &ring, n);
    for k in 0..screws {
        let t = (k as f32 + 0.5) / screws as f32 * TAU;
        m.screw(&SCREW_PAINT, p + n * 0.0033 + along * ((a - 0.018) * t.cos()) + across * ((b - 0.018) * t.sin()), n, 0.005, p.x * 7.0 + p.z * 3.0 + k as f32);
    }
}

/// A NACA flush intake on the skin, its throat facing aft: a dark ramp outline with a lip.
fn naca_vent(m: &mut Mesh, p: Vec3, n: Vec3, aft: Vec3, len: f32, w: f32) {
    let aft = (aft - n * aft.dot(n)).normalize();
    let across = n.cross(aft);
    // The ramp: narrow at the front, curving out to its full width at the throat.
    let mut pts = Vec::new();
    for k in 0..=8 {
        let u = k as f32 / 8.0;
        pts.push(Vec2::new(len * u, 0.5 * w * (0.12 + 0.88 * u.powf(1.6))));
    }
    for k in (0..=8).rev() {
        let u = k as f32 / 8.0;
        pts.push(Vec2::new(len * u, -0.5 * w * (0.12 + 0.88 * u.powf(1.6))));
    }
    m.slab(&DARK, &pts, &[], p + n * 0.002, aft, across, 0.0);
    // the lip over the throat
    m.rbox(&SKIN, p + aft * (len + 0.01) + n * 0.012, Vec3::new(0.5 * w + 0.02, 0.012, 0.02), 0.008, Quat::from_mat3(&glam::Mat3::from_cols(across, n, aft)));
}

// ---------------------------------------------------------------- the wing

pub(super) fn wings(b: &mut Builder) {
    let skin = SKIN.pat(pat::WING);
    let ctrl = SKIN.pat(pat::CTRL);
    let mut w = Mesh::default();

    // ---- the skins, strip by strip between every break along the span
    let mut cuts: Vec<f32> = vec![WING_ROOT_X, Y_SOB, TIP, WING_WELL[3]];
    for s in FLAPS.iter().chain(AILERONS.iter()).chain(DROOP.iter()).chain(SLATS.iter()).chain(SPOILERS.iter()) {
        cuts.extend_from_slice(s);
    }
    cuts.retain(|&c| (WING_ROOT_X..=TIP).contains(&c));
    cuts.sort_by(|a, b| a.partial_cmp(b).unwrap());
    cuts.dedup_by(|a, b| (*a - *b).abs() < 1e-3);
    // The wing gear's bay through the lower skin [dims WING_WELL].
    let well_front = |s: f32| xc_at(s, WING_WELL[0]);
    let well_back = |s: f32| xc_at(s, WING_WELL[1]);
    for pair in cuts.windows(2) {
        let (s0, s1) = (pair[0], pair[1]);
        let mid = 0.5 * (s0 + s1);
        let (le, te) = (le_kind(mid), te_kind(mid));
        let sp = under_spoiler(mid);
        // Where the upper and lower skins end aft.
        let xu = move |s: f32| upper_end(te, sp, s);
        let xl = move |s: f32| lower_end(te, s);
        let web_at = match te {
            Te::Plain => None,
            Te::Aileron => Some(XF_AIL),
            Te::Flap(k) => Some(XF_FLAP[k] - 0.01),
        };
        let in_well = mid < WING_WELL[3];
        let xl_wrap = move |s: f32| if in_well { well_front(s).min(xl(s)) } else { xl(s) };
        match le {
            Le::Fixed => wrap(&mut w, &skin, s0, s1, 0.0, &xu, &xl_wrap, 26),
            Le::Slat => wrap(&mut w, &skin, s0, s1, SLAT_NOSE, &xu, &xl_wrap, 26),
            Le::Droop => {
                let x0 = |_: f32| XF_DROOP;
                surf(&mut w, &skin, s0, s1, 1.0, &x0, &xu, 24, -1.0, 0.0);
                surf(&mut w, &skin, s0, s1, -1.0, &x0, &xl_wrap, 24, -1.0, 0.0);
                web(&mut w, &WELL_MAT, s0, s1, &x0, -1.0);
            }
        }
        if in_well {
            // the lower skin behind the bay, where there is any
            if well_back(mid) < xl(mid) - 0.01 {
                surf(&mut w, &skin, s0, s1, -1.0, &well_back, &xl, 8, -1.0, 0.0);
            }
        }
        if let Some(x) = web_at {
            web(&mut w, &WELL_MAT, s0, s1, &|_| x, -1.0);
            if sp {
                // The spoiler's bay: its floor 0.14 m under the skin and the wall under its hinge.
                let xf = x;
                let floor = |s: f32, xc: f32| wpt(s, xc, 1.0) - wing_sect(s).up * 0.14;
                let ns = ((s1 - s0) * 2.0).ceil().max(1.0) as usize;
                w.patch(&WELL_MAT, ns, 3, true, |a, c| {
                    let s = s0 + (s1 - s0) * a;
                    let xc = spoiler_hinge_xc(s) + (xf - spoiler_hinge_xc(s)) * c;
                    (floor(s, xc), [s, c], 0.0)
                });
                w.patch(&WELL_MAT, ns, 1, false, |a, c| {
                    let s = s0 + (s1 - s0) * a;
                    let xc = spoiler_hinge_xc(s);
                    (wpt(s, xc, 1.0).lerp(floor(s, xc), c), [s, c], 0.0)
                });
            }
        } else {
            web(&mut w, &WELL_MAT, s0, s1, &|_| 1.0, -1.0);
        }
    }
    // The ends where the trailing-edge devices stop, closed by ribs.
    for (k, f) in FLAPS.iter().enumerate() {
        for s in *f {
            if te_kind(s - 0.05) == Te::Plain || te_kind(s + 0.05) == Te::Plain {
                cap(&mut w, &WELL_MAT, s, XF_FLAP[k] - 0.01, 1.0, -1.0);
            }
        }
    }
    for a in AILERONS {
        for s in a {
            cap(&mut w, &WELL_MAT, s, XF_AIL, 1.0, -1.0);
        }
    }
    for d in DROOP {
        for s in d {
            cap(&mut w, &WELL_MAT, s, 0.0, XF_DROOP, -1.0);
        }
    }
    for d in SLATS {
        for s in d {
            if le_kind(s - 0.05) == Le::Fixed || le_kind(s + 0.05) == Le::Fixed {
                cap(&mut w, &WELL_MAT, s, 0.0, XF_SLAT, -1.0);
            }
        }
    }
    cap(&mut w, &skin, TIP, 0.0, 1.0, -1.0);

    // ---- the wing gear's bay inside the wing (outboard of the belly
    // fairing, which has its own): fore and aft walls, the outer wall, the roof.
    {
        let (x0, x1) = (FAIRING_HALF_W - 0.05, WING_WELL[3]);
        let roof = |s: f32, z: f32| wpt(s, xc_at(s, z), 1.0).y - 0.35;
        let low = |s: f32, z: f32| wpt(s, xc_at(s, z).min(XF_FLAP[0] - 0.012), -1.0).y;
        for z in [WING_WELL[0] + 0.01, WING_WELL[1] - 0.01] {
            w.patch(&WELL_MAT, 8, 2, false, |a, c| {
                let s = x0 + (x1 - x0) * a;
                let y = low(s, z) + (roof(s, z) - low(s, z)) * c;
                (Vec3::new(s, y, z), [s, c], 0.0)
            });
        }
        w.patch(&WELL_MAT, 8, 6, false, |a, c| {
            let s = x0 + (x1 - x0) * a;
            let z = WING_WELL[0] + (WING_WELL[1] - WING_WELL[0]) * c;
            (Vec3::new(s, roof(s, z), z), [s, z], 0.0)
        });
        w.patch(&WELL_MAT, 2, 6, false, |a, c| {
            let z = WING_WELL[0] + (WING_WELL[1] - WING_WELL[0]) * c;
            let s = x1 - 0.01;
            (Vec3::new(s, low(s, z) + (roof(s, z) - low(s, z)) * a, z), [z, a], 0.0)
        });
    }

    // ---- fasteners: the front and rear spars' rows above and below, the
    // fixed leading edge's joints.
    for (xc, side, pitch) in [(0.14f32, 1.0f32, 0.30f32), (0.64, 1.0, 0.30), (0.14, -1.0, 0.36), (0.64, -1.0, 0.36)] {
        let mut row = Vec::new();
        let mut s = Y_SOB + 0.2;
        while s < TIP - 0.3 {
            // (not through the wing gear's bay)
            let (p, n) = wframe(s, xc, side);
            if side > 0.0 || s > WING_WELL[3] + 0.1 || p.z < WING_WELL[0] - 0.05 || p.z > WING_WELL[1] + 0.05 {
                row.push((p, n));
            }
            s += pitch;
        }
        screw_row(&mut w, &row, 0.0055, xc * 31.0 + side);
    }

    // ---- fuel tank access panels under the wing, between the spars, clear
    // of the pylons [est: the A380's manholes, about one a rib bay pair].
    let mut s = 5.2f32;
    while s < 37.0 {
        if (s - ENG[0][0]).abs() > 1.0 && (s - ENG[1][0]).abs() > 1.0 && (s > WING_WELL[3] + 0.5) {
            let (p, n) = wframe(s, 0.42, -1.0);
            let k = wing_sect(s);
            let sz = (0.30 * k.c / 12.0).clamp(0.18, 0.30);
            access_panel(&mut w, p, n, k.cdir, sz, sz * 0.62, 12);
        }
        s += if s < 20.0 { 1.85 } else { 1.55 };
    }
    // The surge tanks' NACA vent intakes under the outer wing [est].
    let (p, n) = wframe(36.4, 0.30, -1.0);
    naca_vent(&mut w, p, n, wing_sect(36.4).cdir, 0.55, 0.22);
    // The overwing refuel/defuel and gravity filler caps' small round panels [est].
    for s in [23.5f32, 33.0] {
        let (p, n) = wframe(s, 0.36, 1.0);
        access_panel(&mut w, p, n, wing_sect(s).cdir, 0.09, 0.09, 6);
    }
    // The aileron actuators' fairings under the wing, two to an aileron [est].
    for a in AILERONS {
        for u in [0.25f32, 0.75] {
            let s = a[0] + (a[1] - a[0]) * u;
            let (p, n) = wframe(s, XF_AIL - 0.05, -1.0);
            let k = wing_sect(s);
            let rot = Quat::from_mat3(&glam::Mat3::from_cols(n.cross(k.cdir).normalize(), n, k.cdir));
            w.rbox(&SKIN, p + n * 0.035 + k.cdir * 0.18, Vec3::new(0.07, 0.06, 0.42), 0.05, rot);
        }
    }
    // The fuel jettison outlet under the fixed trailing edge outboard of the
    // ailerons [est: position not verified].
    {
        let s = AILERONS[2][1] + 0.6;
        let k = wing_sect(s);
        let (p, n) = wframe(s, 0.93, -1.0);
        let a = p + n * 0.02;
        let e = a + k.cdir * (0.07 * k.c + 0.25) + n * 0.06;
        w.tube(&ALU, &[a - k.cdir * 0.25, a, e], &|t| 0.045 - 0.01 * t, 12, true);
        w.disc(&DARK, e + k.cdir * 0.002, k.cdir, Vec3::Y, 0.032, 12);
    }
    // Static dischargers on the fixed trailing edge outboard of the ailerons.
    for s in [35.6f32, 37.0, 38.4] {
        wick(&mut w, wpt(s, 1.0, 0.0), wing_sect(s).cdir);
    }

    // ---- the fixed fore-bodies of the flap-track fairings under the wing
    let mut canoe_tails: [Mesh; 3] = Default::default();
    for (t, &ts) in FLAP_TRACKS.iter().enumerate() {
        let k = FLAPS.iter().position(|f| ts > f[0] - 0.5 && ts < f[1] + 0.5).unwrap_or(2);
        canoe(&mut w, &mut canoe_tails[k], ts, XF_FLAP[k], t);
    }

    // ---- the tip fence, its lights and dischargers
    fence(&mut w);

    // The left wing is the mirror image, its tip light red.
    let mut lw = mirrored(&w);
    for v in &mut lw.v {
        if v.mat[0] == mat::LAMP && v.mat[3] == lamp::NAV_GREEN {
            v.mat[3] = lamp::NAV_RED;
            v.col = [0.95, 0.1, 0.05, v.col[3]];
        }
    }
    b.fixed("left wing", G_LWING, lw);
    b.fixed("right wing", G_RWING, w);

    // ---- flaps
    for (k, f) in FLAPS.iter().enumerate() {
        let (s0, s1) = (f[0] + GAP, f[1] - GAP);
        let xf = XF_FLAP[k];
        let mut fl = Mesh::default();
        surf(&mut fl, &ctrl, s0, s1, 1.0, &|_| xf + 0.006, &|_| 1.0, 22, xf + 0.006, 0.0);
        surf(&mut fl, &ctrl, s0, s1, -1.0, &|_| xf + 0.006, &|_| 1.0, 22, xf + 0.006, 0.0);
        web(&mut fl, &ctrl, s0, s1, &|_| 1.0, xf + 0.006);
        cap(&mut fl, &ctrl, s0, xf + 0.006, 1.0, xf + 0.006);
        cap(&mut fl, &ctrl, s1, xf + 0.006, 1.0, xf + 0.006);
        fl.append(&canoe_tails[k]);
        let (pivot, axis, dir, travel) = flap_hinge(s0, s1, xf);
        let s_at0 = smoothstep(FLAP_SLIDE.0, FLAP_SLIDE.1, 0.0);
        let (l, r) = b.pair(
            FLAP_NAMES[k],
            [G_LWING, G_RWING],
            fl,
            |sd| {
                let g = travel / (1.0 - s_at0);
                Anim::turn_slide(Drive::new(Input::Flaps, FLAP_MAX_DEG.to_radians()), Drive::new(Input::Flaps, g).smooth(FLAP_SLIDE.0, FLAP_SLIDE.1).offset(-g * s_at0), dir * Vec3::new(sd, 1.0, 1.0))
            },
            pivot,
            axis,
            [None, None],
        );
        b.role(l, Role::Flap(0)).role(r, Role::Flap(1));
    }

    // ---- ailerons, three a side, each with its dischargers
    for (k, a) in AILERONS.iter().enumerate() {
        let (s0, s1) = (a[0] + GAP, a[1] - GAP);
        let xa = XF_AIL + 0.006;
        let mut al = Mesh::default();
        surf(&mut al, &ctrl, s0, s1, 1.0, &|_| xa, &|_| 1.0, 14, xa, 0.0);
        surf(&mut al, &ctrl, s0, s1, -1.0, &|_| xa, &|_| 1.0, 14, xa, 0.0);
        web(&mut al, &ctrl, s0, s1, &|_| 1.0, xa);
        cap(&mut al, &ctrl, s0, xa, 1.0, xa);
        cap(&mut al, &ctrl, s1, xa, 1.0, xa);
        for u in [0.3f32, 0.75] {
            let s = s0 + (s1 - s0) * u;
            wick(&mut al, wpt(s, 1.0, 0.0), wing_sect(s).cdir);
        }
        let p0 = wpt(s0, XF_AIL + 0.025, 0.0);
        let p1 = wpt(s1, XF_AIL + 0.025, 0.0);
        let (l, r) = b.pair(AILERON_NAMES[k], [G_LWING, G_RWING], al, |sd| Anim::hinge(Drive::new(Input::Aileron(sd), AIL_MAX_DEG.to_radians())), (p0 + p1) * 0.5, p1 - p0, [None, None]);
        b.role(l, Role::Aileron(0)).role(r, Role::Aileron(1));
    }

    // ---- spoilers: panels over the flaps' noses, hinged at their front edge
    for k in 0..8 {
        let (s0, s1) = (SPOILERS[k][0] + GAP, SPOILERS[k][1] - GAP);
        let mut m = Mesh::default();
        let at = |s: f32, v: f32, off: f32| -> SP {
            let xc = spoiler_hinge_xc(s) + (spoiler_te_xc(s) - spoiler_hinge_xc(s)) * v;
            let (p, n) = wframe(s, xc, 1.0);
            (p + n * off, [s, xc * chord(s)], 0.0)
        };
        let ns = ((s1 - s0) * 2.0).ceil() as usize;
        // the top, 1 cm proud; the underside, the panel thinning to its trailing edge
        m.patch(&ctrl, ns, 6, true, |a, v| at(s0 + (s1 - s0) * a, v, 0.008));
        m.patch(&WELL_MAT, ns, 6, false, |a, v| at(s0 + (s1 - s0) * a, v, 0.008 - 0.055 * (1.0 - v)));
        // the front edge and the ends
        m.patch(&WELL_MAT, ns, 1, false, |a, v| at(s0 + (s1 - s0) * a, 0.0, 0.008 - 0.055 * v));
        for s in [s0, s1] {
            m.patch(&ctrl, 6, 1, s == s1, |v, c| at(s, v, 0.008 - 0.055 * (1.0 - v) * c));
        }
        let p0 = wpt(s0, spoiler_hinge_xc(s0), 1.0);
        let p1 = wpt(s1, spoiler_hinge_xc(s1), 1.0);
        b.pair(SPOILER_NAMES.map(|n| n[k]), [G_LWING, G_RWING], m, |sd| Anim::hinge(Drive::new(Input::Spoiler(sd), -SPOILER_MAX_DEG.to_radians())), (p0 + p1) * 0.5, p1 - p0, [None, None]);
    }

    // ---- droop noses: the leading edge ahead of `XF_DROOP`, turning nose
    // down about a hinge on the upper skin (sealed: no slot)
    for (k, d) in DROOP.iter().enumerate() {
        let (s0, s1) = (d[0] + GAP, d[1] - GAP);
        let xd = XF_DROOP - 0.004;
        let mut m = Mesh::default();
        wrap(&mut m, &ctrl, s0, s1, 0.0, &|_| xd, &|_| xd, 14);
        web(&mut m, &WELL_MAT, s0, s1, &|_| xd, -1.0);
        cap(&mut m, &ctrl, s0, 0.0, xd, -1.0);
        cap(&mut m, &ctrl, s1, 0.0, xd, -1.0);
        let p0 = wpt(s0, XF_DROOP, 1.0);
        let p1 = wpt(s1, XF_DROOP, 1.0);
        b.pair([DROOP_NAMES[0][k], DROOP_NAMES[1][k]], [G_LWING, G_RWING], m, |_| Anim::hinge(Drive::new(Input::Slats, -DROOP_MAX_DEG.to_radians())), (p0 + p1) * 0.5, p1 - p0, [None, None]);
    }

    // ---- slats: the leading edge ahead of `XF_SLAT` with its cove round the
    // fixed nose; they turn nose down and run forward and down on their
    // curved tracks, opening the slot
    for (k, d) in SLATS.iter().enumerate() {
        let (s0, s1) = (d[0] + GAP, d[1] - GAP);
        let m = slat(s0, s1, &ctrl);
        let (pivot, axis, dir, travel) = slat_hinge(s0, s1);
        b.pair(
            [SLAT_NAMES[0][k], SLAT_NAMES[1][k]],
            [G_LWING, G_RWING],
            m,
            |sd| Anim::Move(Motion { turn: [Drive::new(Input::Slats, -SLAT_DEG[0].to_radians()), Drive::new(Input::Flaps, -(SLAT_DEG[1] - SLAT_DEG[0]).to_radians()).smooth(0.70, 0.81)], slide: Drive::new(Input::Slats, travel), dir: dir * Vec3::new(sd, 1.0, 1.0) }),
            pivot,
            axis,
            [None, None],
        );
    }

    // ---- spars and ribs for the stump when a wing breaks
    let mut ws = Mesh::default();
    wing_structure(&mut ws);
    let l = b.fixed("left wing structure", G_LWING, mirrored(&ws));
    let r = b.fixed("right wing structure", G_RWING, ws);
    b.role(l, Role::WingStructure(0)).role(r, Role::WingStructure(1));
}

/// The flaps' Fowler run: a share of it by the drive's curve (`Curve::Smooth`
/// from FLAP_SLIDE.0 to .1, rebased to start at 0): most of the run by
/// CONF 2, the turn growing with the flap angle [est].
const FLAP_SLIDE: (f32, f32) = (-0.6, 0.8);
/// A flap's hinge (right side): a point on it and its axis, the direction
/// it runs on its tracks (aft and down) and how far [est: 0.6 of its chord].
fn flap_hinge(s0: f32, s1: f32, xf: f32) -> (Vec3, Vec3, Vec3, f32) {
    let sm = 0.5 * (s0 + s1);
    let k = wing_sect(sm);
    let p0 = wpt(s0, xf + 0.03, 0.0);
    let p1 = wpt(s1, xf + 0.03, 0.0);
    let dir = (k.cdir - k.up * 0.22).normalize();
    ((p0 + p1) * 0.5, (p1 - p0).normalize(), dir, FLAP_TRAVEL * (1.0 - xf) * k.c)
}

/// Slat travel: the turn with `Input::Slats` (CONF 1 and 2) and at CONF 3
/// and FULL (23° [FBW]) [est: 20° for the first].
const SLAT_DEG: [f32; 2] = [20.0, SLAT_MAX_DEG];
/// A slat's hinge: its trailing edge on the upper skin, the direction its
/// curved tracks carry it (forward and down) and how far [est: half its chord].
fn slat_hinge(s0: f32, s1: f32) -> (Vec3, Vec3, Vec3, f32) {
    let sm = 0.5 * (s0 + s1);
    let k = wing_sect(sm);
    let p0 = wpt(s0, XF_SLAT, 1.0);
    let p1 = wpt(s1, XF_SLAT, 1.0);
    let dir = (-k.cdir - k.up * 0.22).normalize();
    ((p0 + p1) * 0.5, (p1 - p0).normalize(), dir, 0.50 * XF_SLAT * k.c)
}

/// A slat between span stations s0..s1: its upper skin to `XF_SLAT`, its
/// lower skin to the lip, and the cove that wraps the fixed nose 2% of the
/// local chord off it, closed at the ends.
fn slat(s0: f32, s1: f32, mat: &Mat) -> Mesh {
    let mut m = Mesh::default();
    let lip = SLAT_NOSE + 0.25 * (XF_SLAT - SLAT_NOSE);
    // The section's outline: the outer skin from the trailing edge forward
    // round the nose to the lip, then the cove back up to the trailing edge.
    let outline = |s: f32| -> Vec<(Vec3, [f32; 2])> {
        let c = chord(s);
        let k = wing_sect(s);
        let mut v = Vec::new();
        let n = 16;
        for j in 0..=n {
            let w = 1.0 - j as f32 / n as f32;
            let xc = XF_SLAT * (1.0 - (w * FRAC_PI_2).cos());
            v.push((wpt(s, xc, 1.0), [s, xc * c]));
        }
        for j in 1..=8 {
            let w = j as f32 / 8.0;
            let xc = lip * (1.0 - (w * FRAC_PI_2).cos());
            v.push((wpt(s, xc, -1.0), [s, -xc * c]));
        }
        // the cove: the fixed nose offset outward, from under the lip round to the trailing edge
        let gap = 0.02 * c;
        let fixed = |xc: f32, side: f32| wpt_fixed_nose(s, xc.max(SLAT_NOSE), side, SLAT_NOSE);
        let nrm = |xc: f32, side: f32| {
            let a = fixed(xc + 0.003, side) - fixed((xc - 0.003).max(SLAT_NOSE), side);
            let n = (k.cdir.cross(k.up)).cross(a).normalize_or_zero() * side;
            if n.dot(k.up) * side < 0.0 { -n } else { n }
        };
        let nc = 14;
        for j in 0..=nc {
            let u = j as f32 / nc as f32;
            // lower side from the lip forward to the nose, then the upper side back to the trailing edge
            let (xc, side) = if u < 0.35 { (lip - (lip - SLAT_NOSE) * (u / 0.35), -1.0) } else { (SLAT_NOSE + (XF_SLAT - SLAT_NOSE) * ((u - 0.35) / 0.65).powf(0.8), 1.0) };
            let taper = (1.0 - ((xc - SLAT_NOSE) / (XF_SLAT - SLAT_NOSE)).clamp(0.0, 1.0).powi(2) * if side > 0.0 { 1.0 } else { 0.0 }).max(0.0);
            // (never nearer the slat's own skin than half the room between)
            let room = (wpt(s, xc + 0.004, side) - fixed(xc + 0.004, side)).dot(k.up) * side;
            let p = fixed(xc + 0.004, side) + nrm(xc + 0.004, side) * (gap * taper).min(0.5 * room.max(0.0));
            v.push((p, [s, -xc * c]));
        }
        v
    };
    let ns = ((s1 - s0) * 2.0).ceil().max(2.0) as usize;
    let rows: Vec<Vec<SP>> = (0..=ns)
        .map(|i| {
            let s = s0 + (s1 - s0) * i as f32 / ns as f32;
            outline(s).into_iter().map(|(p, uv)| (p, uv, 0.15)).collect()
        })
        .collect();
    m.grid(mat, &rows, false, false);
    for s in [s0, s1] {
        let k = wing_sect(s);
        let pts: Vec<Vec3> = outline(s).into_iter().map(|(p, _)| p).collect();
        outline_face(&mut m, &WELL_MAT, &pts[..pts.len() - 1], k.le, k.cdir, k.up);
    }
    m
}

/// A flap-track fairing ("canoe") under the wing at span station `ts`: the
/// fixed fore-body from under the rear spar to the flap's nose (into the
/// wing), and the tail that rides down with the flap (into `tail`). Its
/// depth and how far it runs past the trailing edge [der: the AC plan view
/// (p35) shows 1.0-2.4 m past it; depth est].
fn canoe(fixed: &mut Mesh, tail: &mut Mesh, ts: f32, xf: f32, t: usize) {
    const PAST_TE: [f32; 5] = [1.05, 1.60, 2.35, 2.40, 1.85];
    const DEPTH: [f32; 5] = [0.60, 0.72, 0.74, 0.72, 0.76];
    let k = wing_sect(ts);
    let x0 = 0.56;
    let x1 = 1.0 + PAST_TE[t] / k.c;
    let depth = DEPTH[t];
    let half_w = 0.20 + 0.06 * depth;
    // Its keel: deepest just behind the flap's nose, rounding up into a pointed tail.
    let keel = |u: f32| -> f32 {
        // u 0 nose .. 1 tail
        let a = (u / 0.30).min(1.0);
        let b = ((u - 0.55) / 0.45).max(0.0);
        depth * (1.0 - (1.0 - a).powi(2)).sqrt() * (1.0 - b.powf(1.6))
    };
    let width = |u: f32| -> f32 {
        let a = (u / 0.18).min(1.0);
        let b = ((u - 0.6) / 0.4).max(0.0);
        half_w * (1.0 - (1.0 - a).powi(2)).sqrt() * (1.0 - b.powf(1.8)).max(0.04)
    };
    // The top line it hangs from: the lower skin, then past the trailing edge a line falling gently.
    let top = |xc: f32| -> Vec3 {
        if xc <= 1.0 {
            wpt(ts, xc, -1.0) + k.up * 0.06
        } else {
            let te = wpt(ts, 1.0, 0.0);
            te + k.cdir * ((xc - 1.0) * k.c) - k.up * (0.20 * (xc - 1.0) * k.c / PAST_TE[t]).min(0.20)
        }
    };
    let side = k.up.cross(k.cdir).normalize() * -1.0; // outboard (+X)
    let ring = |xc: f32| -> Vec<SP> {
        let u = (xc - x0) / (x1 - x0);
        let (d, wd) = (keel(u).max(0.02), width(u).max(0.012));
        let t0 = top(xc);
        let na = 16;
        (0..=na)
            .map(|j| {
                // round from the top on one side, under the keel, up the other side
                let a = j as f32 / na as f32 * PI;
                let (sn, cs) = a.sin_cos();
                let e = |v: f32| v.signum() * v.abs().powf(2.0 / 2.6);
                let p = t0 + side * (wd * e(cs)) - k.up * ((d + 0.06) * e(sn));
                (p, [xc * k.c, a * wd], 0.0)
            })
            .collect()
    };
    let build = |m: &mut Mesh, a: f32, bb: f32, n: usize| {
        let rows: Vec<Vec<SP>> = (0..=n).map(|i| ring(a + (bb - a) * i as f32 / n as f32)).collect();
        m.grid(&SKIN, &rows, false, true);
    };
    let split = xf + 0.02;
    build(fixed, x0, split - 0.004, 10);
    build(tail, split + 0.004, x1, 18);
    // the split's faces, and the track's carriage link showing in the slot
    for (m, xc) in [(&mut *fixed, split - 0.004), (&mut *tail, split + 0.004)] {
        let r = ring(xc);
        let pts: Vec<Vec3> = r.iter().map(|q| q.0).collect();
        let c = pts.iter().fold(Vec3::ZERO, |a, p| a + *p) / pts.len() as f32;
        m.fan(&WELL_MAT, c, &pts, k.cdir);
    }
    let a = top(split) - k.up * 0.25;
    tail.rbox(&mt(mat::STEEL, 0.32, 0.33, 0.34), a + k.cdir * 0.25, Vec3::new(0.045, 0.10, 0.30), 0.02, Quat::from_mat3(&glam::Mat3::from_cols(side, k.up, k.cdir)));
}

/// The tip fence: an arrow-head plate above and below the tip, its leading
/// edges swept back to points `FENCE[2]` behind the tip's leading edge, the
/// trailing edge at the wing's [est from photographs; heights `FENCE`]. Its
/// outer face is the published span. With it the navigation light in the
/// leading edge, the strobe under it and the white position light on the
/// trailing edge, and its static dischargers.
fn fence(w: &mut Mesh) {
    let k = wing_sect(TIP);
    let base = k.le;
    let up = k.up;
    let out = up.cross(k.cdir).normalize();
    let (hu, hl, back) = (FENCE[0], FENCE[1], FENCE[2]);
    let te0 = k.c + 0.02;
    let le_at = move |s: f32| -> f32 {
        let u = if s >= 0.0 { s / hu } else { -s / hl };
        -0.12 + (back + 0.12) * u.powf(1.15)
    };
    let te_at = move |s: f32| -> f32 {
        let u = if s >= 0.0 { s / hu } else { -s / hl };
        te0 - (te0 - back - 0.38) * u
    };
    let f = Foil {
        at: Box::new(move |s: f32| {
            let s = s.clamp(-hl, hu);
            let u = if s >= 0.0 { s / hu } else { -s / hl };
            let (a, bb) = (le_at(s), te_at(s));
            Sect { le: base + up * s + k.cdir * a, c: (bb - a).max(0.05), cdir: k.cdir, up: out, tf: 1.0 - 0.6 * u }
        }),
        t: 0.065,
        camber: 0.0,
    };
    let fm = SKIN.pat(pat::TAIL);
    f.skin(w, &fm, -hl, hu, 20, &|_| 0.0, &|_| 1.0, 16, false);
    f.cap(w, &fm, hu, 0.0, 1.0, false);
    f.cap(w, &fm, -hl, 0.0, 1.0, false);
    // The lights: the green (right) navigation light in a clear fairing at
    // the leading edge, the white strobe under it, the white position light
    // on the trailing edge.
    let le = base + k.cdir * le_at(0.0);
    w.lathe(&mt(mat::LAMP, 0.1, 0.9, 0.2).x(lamp::NAV_GREEN), le + up * 0.06 + k.cdir * 0.02, (-k.cdir + out * 0.35).normalize(), &[[0.075, 0.0], [0.075, 0.05], [0.05, 0.11], [0.0, 0.13]], 16, true);
    w.lathe(&mt(mat::LAMP, 0.9, 0.9, 0.9).x(lamp::STROBE), le - up * 0.16 + k.cdir * 0.10, (-k.cdir * 0.6 + out).normalize(), &[[0.05, 0.0], [0.05, 0.04], [0.0, 0.07]], 12, true);
    let te = base + k.cdir * te_at(0.05) + up * 0.05;
    w.lathe(&mt(mat::LAMP, 0.95, 0.95, 0.95).x(lamp::TAIL), te, k.cdir, &[[0.04, 0.0], [0.04, 0.03], [0.0, 0.05]], 10, true);
    for s in [0.45f32, 0.85, -0.55] {
        wick(w, base + up * s + k.cdir * te_at(s), k.cdir);
    }
}

/// The spars (front, rear, and the middle spar inboard) and a rib every
/// 0.9 m: never seen while the skin is whole.
fn wing_structure(m: &mut Mesh) {
    let (s0, s1) = (Y_SOB, TIP - 0.2);
    let inset = |p: Vec3, q: Vec3| p + (q - p).normalize_or_zero() * 0.02;
    for (xc, end) in [(0.14f32, s1), (0.64, s1), (0.40, Y_KINK)] {
        let n = ((end - s0) / 0.3).ceil().max(2.0) as usize;
        m.patch(&PRIMER, n, 1, false, |a, b| {
            let s = s0 + (end - s0) * a;
            let (t, bt) = (wpt(s, xc, 1.0), wpt(s, xc, -1.0));
            (inset(t, bt).lerp(inset(bt, t), b), [s, b], 0.0)
        });
        for side in [1.0f32, -1.0] {
            let pts: Vec<Vec3> = (0..=n).map(|k| { let s = s0 + (end - s0) * k as f32 / n as f32; inset(wpt(s, xc, side), wpt(s, xc, -side)) }).collect();
            m.tube(&ALU, &pts, &|_| 0.016, 6, true);
        }
    }
    let mut s = s0 + 0.5;
    while s < s1 {
        let to = match te_kind(s) {
            Te::Plain => 0.97,
            Te::Aileron => XF_AIL - 0.03,
            Te::Flap(k) => XF_FLAP[k] - 0.04,
        };
        let from = match le_kind(s) {
            Le::Fixed => 0.03,
            Le::Droop => XF_DROOP + 0.02,
            Le::Slat => XF_SLAT + 0.02,
        };
        let n = 14;
        let mut ring = Vec::new();
        for j in 0..=2 * n {
            let (side, w) = if j <= n { (1.0, 1.0 - j as f32 / n as f32) } else { (-1.0, (j - n) as f32 / n as f32) };
            let xc = from + (to - from) * (1.0 - (w * FRAC_PI_2).cos());
            ring.push(inset(wpt(s, xc, side), wpt(s, xc, -side)));
        }
        ring.pop();
        let k = wing_sect(s);
        outline_face(m, &PRIMER, &ring, k.le, k.cdir, k.up);
        s += 0.9;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn posed(m: &Model, flaps: f64, slats: f64, spoil: f64, ail: f64) -> Vec<glam::Mat4> {
        let mut p = crate::plane::Plane::spawn(&SPEC, 0.6, -2.1, 1000.0, 0.0, 120.0);
        p.gear = 1.0;
        p.flaps = flaps;
        p.slats = slats;
        p.spoilers = spoil;
        // (the stick, and the surfaces as the flight control system would set them for it)
        p.stick = glam::DVec3::new(0.0, 0.0, ail);
        p.surf = p.stick;
        p.pose(&m.pieces)
    }
    fn piece(m: &Model, name: &str) -> usize {
        m.pieces.iter().position(|p| p.name == name).unwrap_or_else(|| panic!("no {name}"))
    }
    fn verts<'a>(m: &'a Model, pose: &'a [glam::Mat4], name: &str) -> impl Iterator<Item = Vec3> + 'a {
        let i = piece(m, name);
        m.pieces[i].mesh.v.iter().map(move |v| pose[i].transform_point3(Vec3::from(v.pos)))
    }
    fn bbox(m: &Model, pose: &[glam::Mat4], name: &str) -> (Vec3, Vec3) {
        verts(m, pose, name).fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(lo, hi), q| (lo.min(q), hi.max(q)))
    }
    /// The lowest height above the ground, posed, of a piece's vertices
    /// that are near span station s at rest.
    fn low_near(m: &Model, pose: &[glam::Mat4], name: &str, s: f32) -> f32 {
        let i = piece(m, name);
        m.pieces[i].mesh.v.iter().filter(|v| (v.pos[0] - s).abs() < 0.25).map(|v| pose[i].transform_point3(Vec3::from(v.pos)).y + YG).fold(f32::MAX, f32::min)
    }
    /// The height above the ground, posed, of the piece's vertex nearest to `at` at rest.
    fn h_of(m: &Model, pose: &[glam::Mat4], name: &str, at: Vec3) -> f32 {
        let i = piece(m, name);
        let v = m.pieces[i].mesh.v.iter().min_by(|a, b| Vec3::from(a.pos).distance(at).partial_cmp(&Vec3::from(b.pos).distance(at)).unwrap()).unwrap();
        pose[i].transform_point3(Vec3::from(v.pos)).y + YG
    }

    /// The skin's normals face out (the access panels and fasteners sit on the outside).
    #[test]
    fn frames_face_out() {
        for s in [5.0f32, 20.0, 35.0] {
            for xc in [0.05f32, 0.4, 0.9] {
                assert!(wframe(s, xc, 1.0).1.y > 0.5 && wframe(s, xc, -1.0).1.y < -0.5);
            }
        }
    }

    /// The wing's planform as built has the published span and (with the
    /// part inside the body) area.
    #[test]
    fn wing_is_to_size() {
        let m = build();
        let mine = |n: &str| n.contains("wing") || n.contains("flap") || n.contains("aileron") || n.contains("spoiler") || n.contains("slat") || n.contains("droop") || n.contains("nacelle") || n.contains(" fan") || n.contains("reverser");
        let nv: usize = m.pieces.iter().filter(|p| mine(p.name) && !p.name.contains("gear")).map(|p| p.mesh.v.len()).sum();
        println!("wings and engines: {nv} vertices");
        assert!(nv < 900_000);
        let up = posed(&m, 0.0, 0.0, 0.0, 0.0);
        let (lo, hi) = bbox(&m, &up, "right wing");
        println!("right wing: x {:.2}..{:.2}, y {:.2}..{:.2} (h), z {:.2}..{:.2}", lo.x, hi.x, lo.y + YG, hi.y + YG, lo.z, hi.z);
        assert!((hi.x - SPAN).abs() < 0.03, "{}", hi.x);
        let (llo, _) = bbox(&m, &up, "left wing");
        assert!((llo.x + SPAN).abs() < 0.03);
        // Area: the built sections' chords integrated over the span, with the trapezoid inside the body.
        let mut a = 0.0;
        let n = 400;
        for i in 0..n {
            let s = (i as f32 + 0.5) / n as f32 * SPAN;
            a += (wpt(s, 1.0, 0.0) - wpt(s, 0.0, 0.0)).length() * SPAN / n as f32;
        }
        println!("wing area {:.1} m² (gross, {WING_AREA} published)", 2.0 * a);
        assert!((2.0 * a - WING_AREA).abs() < 6.0);
        // The fence's top: W1, 7.55 m at MRW forward CG [AC p37].
        let top = verts(&m, &up, "right wing").filter(|q| q.x > SPAN - 0.5).map(|q| q.y + YG).fold(f32::MIN, f32::max);
        println!("fence top {top:.2} m (W1 7.55)");
        assert!((top - 7.55).abs() < 0.12);
    }

    /// The high-lift devices and controls stand where the AC's ground
    /// clearances put them, extended (p38-43, MRW forward CG): the droop
    /// noses' and slats' lowest points, the flaps' and flap tracks' trailing
    /// ends, the spoilers' trailing edges and the ailerons up and down.
    #[test]
    fn clearances_match_the_ac() {
        let m = build();
        let full = posed(&m, 1.0, 1.0, 0.0, 0.0);
        let mut worst = 0.0f32;
        let mut bad = Vec::new();
        let mut check = |what: &str, got: f32, want: f32, tol: f32| {
            println!("{what:34} {got:5.2} m (AC {want:.2}, {:+.2})", got - want);
            worst = worst.max((got - want).abs());
            if (got - want).abs() >= tol {
                bad.push(format!("{what}: {got:.2} against {want:.2}"));
            }
        };
        // droop noses and slats extended [p38]
        let le = [("right droop nose 1", DROOP[0][0] + 0.1, 3.95), ("right droop nose 1", DROOP[0][1] - 0.1, 4.60), ("right droop nose 2", DROOP[1][1] - 0.1, 5.12), ("right slat 1", SLATS[0][0] + 0.1, 5.12), ("right slat 1", SLATS[0][1] - 0.1, 5.34), ("right slat 2", SLATS[1][1] - 0.1, 5.53), ("right slat 3", SLATS[2][1] - 0.1, 5.65), ("right slat 4", SLATS[3][0] + 0.1, 5.78), ("right slat 4", SLATS[3][1] - 0.1, 5.89), ("right slat 5", SLATS[4][1] - 0.1, 5.98), ("right slat 6", SLATS[5][1] - 0.1, 6.05)];
        for (n, s, want) in le {
            check(&format!("{n} at {s:.1}"), low_near(&m, &full, n, s), want, 0.35);
        }
        // flaps at FULL [p39]: their trailing edges at the ends
        for (n, s, want) in [("right inboard flap", FLAPS[0][0] + GAP, 1.54), ("right mid flap", FLAPS[1][0] + GAP, 3.43), ("right outboard flap", FLAPS[2][0] + GAP, 4.56), ("right outboard flap", FLAPS[2][1] - GAP, 5.11)] {
            check(&format!("{n} at {s:.1}"), h_of(&m, &full, n, wpt(s, 1.0, 0.0)), want, 0.40);
        }
        // the flap tracks' fairings [p43]: their tails ride with the flaps
        for (t, want) in [2.15f32, 2.85, 3.06, 3.45, 3.82].into_iter().enumerate() {
            let s = FLAP_TRACKS[t];
            let k = FLAPS.iter().position(|f| s > f[0] - 0.5 && s < f[1] + 0.5).unwrap();
            check(&format!("flap track {} at {s:.2}", t + 2), low_near(&m, &full, FLAP_NAMES[k][1], s), want, 0.45);
        }
        // spoilers up [p40]: their trailing edges
        let sp = posed(&m, 0.0, 0.0, 1.0, 0.0);
        // (Spoilers 1 and 2 stand 0.3-0.6 m higher than the AC's: a wing
        // under them that low would leave no room for its own thickness, so
        // the real inboard pair must open less than the 50° all of them get
        // here; printed, not held to it.)
        for (k, end, want) in [(0usize, 0usize, 4.98), (0, 1, 5.62), (1, 1, 6.09), (2, 0, 6.32), (3, 0, 6.56), (4, 0, 6.79), (5, 0, 6.94), (6, 0, 7.02), (7, 0, 7.02), (7, 1, 7.00)] {
            let n = SPOILER_NAMES[1][k];
            let s = SPOILERS[k][end] + if end == 0 { GAP } else { -GAP };
            check(&format!("{n} at {s:.1}"), h_of(&m, &sp, n, wpt(s, spoiler_te_xc(s), 1.0)), want, if k < 2 { 1.0 } else { 0.30 });
        }
        // The ailerons' trailing edges: the AC's up and down positions (p41-42)
        // are about ±9° apart, centred on the trailing edge at rest, which is
        // what is compared (the travel is `AIL_MAX_DEG`; see the module docs).
        let te_h = |pose: &[glam::Mat4], n: &str, s: f32| -> f32 {
            let te: Vec<Vec3> = verts(&m, pose, n).filter(|q| (q.x - s).abs() < 0.2).collect();
            let zmax = te.iter().map(|q| q.z).fold(f32::MIN, f32::max);
            let aft: Vec<&Vec3> = te.iter().filter(|q| q.z > zmax - 0.05).collect();
            aft.iter().map(|q| q.y + YG).sum::<f32>() / aft.len().max(1) as f32
        };
        let rest = posed(&m, 0.0, 0.0, 0.0, 0.0);
        for (n, s, down, up) in [("right inboard aileron", AILERONS[0][0] + 0.15, 5.83f32, 6.38f32), ("right outboard aileron", AILERONS[2][1] - 0.15, 6.12, 6.50)] {
            let (d, u) = (te_h(&posed(&m, 0.0, 0.0, 0.0, -1.0), n, s), te_h(&posed(&m, 0.0, 0.0, 0.0, 1.0), n, s));
            println!("{n} at {s:.1}: down {d:.2} (AC {down:.2}), up {u:.2} (AC {up:.2})");
            check(&format!("{n} at rest"), te_h(&rest, n, s), 0.5 * (down + up), 0.25);
        }
        println!("worst {worst:.2} m");
        assert!(bad.is_empty(), "{bad:#?}");
    }

    /// The flaps run aft and down; full travel leaves a slot and clears
    /// the nacelles and pylons; the slats and droop noses go forward and
    /// down; spoilers rise; ailerons hinge the right way.
    #[test]
    fn movables_move_the_right_way() {
        let m = build();
        let up = posed(&m, 0.0, 0.0, 0.0, 0.0);
        let full = posed(&m, 1.0, 1.0, 0.0, 0.0);
        for n in FLAP_NAMES.iter().map(|n| n[1]) {
            let (a0, a1) = bbox(&m, &up, n);
            let (b0, b1) = bbox(&m, &full, n);
            println!("{n}: up z {:.2}..{:.2} y {:.2}..{:.2}; full z {:.2}..{:.2} y {:.2}..{:.2}", a0.z, a1.z, a0.y, a1.y, b0.z, b1.z, b0.y, b1.y);
            assert!(b1.z > a1.z + 0.5 && b0.y < a0.y - 0.8, "{n}");
            // ...clear of the nacelles (their pieces' boxes).
            for e in NACELLE_NAMES.iter().map(|n| n[1]) {
                let (n0, n1) = bbox(&m, &full, e);
                let hits = verts(&m, &full, n).any(|q| q.x > n0.x && q.x < n1.x && q.y > n0.y && q.y < n1.y && q.z > n0.z && q.z < n1.z);
                assert!(!hits, "{n} at full runs into the {e}");
            }
        }
        // (the leading edge's middle: the droop noses swing it down, the slats run it forward and down)
        for n in DROOP_NAMES[1].iter().chain(SLAT_NAMES[1].iter()) {
            let (a, b) = (verts(&m, &up, n).collect::<Vec<_>>(), verts(&m, &full, n).collect::<Vec<_>>());
            let mid = 0.5 * (a.iter().map(|q| q.x).fold(f32::MAX, f32::min) + a.iter().map(|q| q.x).fold(f32::MIN, f32::max));
            let k = (0..a.len()).filter(|&i| (a[i].x - mid).abs() < 0.3).min_by(|&i, &j| a[i].z.partial_cmp(&a[j].z).unwrap()).unwrap();
            let d = b[k] - a[k];
            println!("{n}: leading edge moves {d:.2}");
            assert!(d.y < -0.15 && if n.contains("slat") { d.z < -0.1 } else { true }, "{n}: {d}");
        }
        let sp = posed(&m, 0.0, 0.0, 1.0, 0.0);
        for n in SPOILER_NAMES[1] {
            assert!(bbox(&m, &sp, n).1.y > bbox(&m, &up, n).1.y + 0.25, "{n}");
        }
        // Right stick: the right ailerons go up, the left ones down.
        let rs = posed(&m, 0.0, 0.0, 0.0, 1.0);
        for [l, r] in AILERON_NAMES {
            assert!(bbox(&m, &rs, r).1.y > bbox(&m, &up, r).1.y + 0.1, "{r}");
            assert!(bbox(&m, &rs, l).0.y < bbox(&m, &up, l).0.y - 0.1, "{l}");
        }
    }

    /// Stowed, the movables sit in the wing's contour: nothing pokes more
    /// than a few centimetres out of the clean wing's skin.
    #[test]
    fn stowed_movables_fit_the_contour() {
        let m = build();
        let up = posed(&m, 0.0, 0.0, 0.0, 0.0);
        let names = FLAP_NAMES.iter().map(|n| n[1]).chain(AILERON_NAMES.iter().map(|n| n[1])).chain(SPOILER_NAMES[1].iter().copied()).chain(DROOP_NAMES[1].iter().copied()).chain(SLAT_NAMES[1].iter().copied());
        for n in names {
            let mut worst = 0.0f32;
            for q in verts(&m, &up, n) {
                let s = q.x;
                let xc = (q - wing_sect(s).le).dot(wing_sect(s).cdir) / chord(s);
                if !(0.02..=1.0).contains(&xc) {
                    continue; // the canoes' tails, past the trailing edge; the nose, where a height off the chord means little
                }
                let (top, bot) = (wpt(s, xc, 1.0), wpt(s, xc, -1.0));
                let k = wing_sect(s);
                let h = (q - k.le).dot(k.up);
                let (ht, hb) = ((top - k.le).dot(k.up), (bot - k.le).dot(k.up));
                if q.y > bot.y - 0.3 {
                    worst = worst.max(h - ht).max(hb - h - if n.contains("flap") { 1.2 } else { 0.0 });
                }
            }
            assert!(worst < 0.035, "{n} stands {worst:.3} m proud of the wing");
        }
    }
}
