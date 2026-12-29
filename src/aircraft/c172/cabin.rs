//! The cabin: lining and carpet, the instrument panel with its gauges, radios,
//! switches and breakers, the moving controls, seats and belts, and the glass.
use super::*;
use crate::aircraft::Hotspot;
use crate::airframe::*;
use glam::{Mat3, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const PANEL_Z: f32 = -1.30;
/// The gear lever's pivot in its slot, right of the pilot's control wheel hub (Figure 7-2).
pub const GEAR_PIVOT: Vec3 = Vec3::new(-0.125, -0.185, PANEL_Z);
const FLOOR_Y: f32 = -0.585;

/// Instrument ids (vertex `mat.w` on GAUGE); keep in step with plane.wgsl.
pub mod gauge {
    pub const ASI: f32 = 0.0;
    pub const AI: f32 = 1.0;
    pub const ALT: f32 = 2.0;
    pub const TC: f32 = 3.0;
    pub const HI: f32 = 4.0;
    pub const VSI: f32 = 5.0;
    pub const TACH: f32 = 6.0;
    pub const MP: f32 = 7.0;
    pub const FUEL_L: f32 = 8.0;
    pub const FUEL_R: f32 = 9.0;
    pub const OIL_T: f32 = 10.0;
    pub const OIL_P: f32 = 11.0;
    pub const AMPS: f32 = 12.0;
    pub const SUCTION: f32 = 13.0;
    pub const CLOCK: f32 = 14.0;
    pub const CDI: f32 = 15.0;
    pub const EGT: f32 = 16.0;
    pub const COMPASS: f32 = 17.0;
    pub const CHT: f32 = 18.0;
    pub const ADF: f32 = 30.0;
    pub const TRIM_SCALE: f32 = 31.0;
    pub const FLAP_SCALE: f32 = 32.0;
    pub const FUEL_SEL: f32 = 19.0;
    pub const FUEL_SEL_MAIN: f32 = 33.0;
    pub const OAT: f32 = 20.0;
    /// (21 is the Hornet's brake accumulator pressure.) A jet fighter's engine
    /// instruments (the Phantom's): engine speed in percent, exhaust gas
    /// temperature, fuel flow, nozzle position, fuel on board, Mach number.
    pub const JET_RPM: f32 = 22.0;
    pub const JET_EGT: f32 = 23.0;
    pub const JET_FF: f32 = 24.0;
    pub const NOZZLE: f32 = 25.0;
    pub const JET_FUEL: f32 = 26.0;
    pub const MACH: f32 = 27.0;
    /// The Blackbird's: an inlet spike's position, the compressor inlet temperature.
    pub const SPIKE: f32 = 28.0;
    pub const CIT: f32 = 29.0;
}

const PANEL_COL: Mat = mt(mat::PLASTIC, 0.035, 0.036, 0.038);
const TRIM: Mat = mt(mat::PLASTIC, 0.30, 0.29, 0.27);
const UPHOLSTERY: Mat = mt(mat::FABRIC, 0.085, 0.09, 0.105);
const STRAP: Mat = mt(mat::FABRIC, 0.05, 0.055, 0.065);
const KNOB: Mat = mt(mat::PLASTIC, 0.02, 0.02, 0.022);

pub fn build(b: &mut Builder) {
    let mut m = Mesh::default();
    lining(&mut m);
    window_trim(&mut m);
    door_trim(&mut m);
    panel(&mut m);
    seats(&mut m);
    fittings(&mut m);
    extras(&mut m);
    b.fixed("cabin", G_FUSE, m);
    controls(b);
    switches(b);
    glass(b);
}

/// Quad with a [-1, 1] local frame, facing ax x ay.
pub fn rect(m: &mut Mesh, mm: &Mat, c: Vec3, ax: Vec3, ay: Vec3, hx: f32, hy: f32) {
    let n = ax.cross(ay).normalize();
    let base = m.v.len() as u32;
    for (u, v) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        m.push(c + ax * (u * hx) + ay * (v * hy), n, [u, v], mm, 0.0);
    }
    m.i.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
}
fn circle(c: Vec2, r: f32, n: usize) -> Vec<Vec2> {
    (0..n).map(|k| { let a = -(k as f32) / n as f32 * TAU; c + Vec2::new(a.cos(), a.sin()) * r }).collect()
}
/// A frame square to `axis`: (u, w), u as near `hint` as it goes, w = axis × u.
fn frame(axis: Vec3, hint: Vec3) -> (Vec3, Vec3) {
    let a = axis.normalize();
    let u = (hint - a * hint.dot(a)).try_normalize().unwrap_or_else(|| a.any_orthonormal_vector());
    (u, a.cross(u))
}
/// A knob turned on a lathe whose rim is not round: `prof` is (radius,
/// height along `axis` from `c`, how much of the rim's shape shows) up the
/// outside; `edge(angle)` scales the radius round the circumference
/// (crenellations, ribs, knurling, teeth). Capped flat where it ends open.
fn fluted(m: &mut Mesh, mm: &Mat, c: Vec3, axis: Vec3, prof: &[[f32; 3]], segs: usize, edge: &dyn Fn(f32) -> f32) {
    let a = axis.normalize();
    let (u, w) = frame(a, Vec3::Y);
    let rows: Vec<Vec<SP>> = prof
        .iter()
        .map(|p| {
            (0..=segs)
                .map(|k| {
                    let t = k as f32 / segs as f32 * TAU;
                    let s = 1.0 + (edge(t) - 1.0) * p[2];
                    (c + a * p[1] + (u * t.cos() + w * t.sin()) * (p[0] * s), [t * p[0], p[1]], 0.0)
                })
                .collect()
        })
        .collect();
    m.grid(mm, &rows, true, true);
    let top = prof[prof.len() - 1];
    if top[0] > 0.0 {
        let ring: Vec<Vec3> = rows[rows.len() - 1][..segs].iter().map(|s| s.0).collect();
        m.fan(mm, c + a * top[1], &ring, a);
    }
}
/// Square-topped teeth round a rim: `n` of them, cut `depth` deep (a
/// fraction of the radius), `soft` rounding their corners.
fn teeth(n: f32, depth: f32, soft: f32) -> impl Fn(f32) -> f32 {
    move |t: f32| 1.0 - depth * smoothstep(-soft, soft, (t * n).sin())
}
/// A tube along `pts` with an elliptical section: radius `r(t).0` toward
/// `side` (made square to the path), `r(t).1` across it.
fn sweep(m: &mut Mesh, mm: &Mat, pts: &[Vec3], side: Vec3, r: &dyn Fn(f32) -> (f32, f32), wear: &dyn Fn(f32) -> f32, segs: usize) {
    let n = pts.len();
    let mut len = vec![0.0f32; n];
    for i in 1..n {
        len[i] = len[i - 1] + (pts[i] - pts[i - 1]).length();
    }
    let total = len[n - 1].max(1e-6);
    let rows: Vec<Vec<SP>> = (0..n)
        .map(|i| {
            let tg = (pts[(i + 1).min(n - 1)] - pts[i.saturating_sub(1)]).normalize();
            let (s, x) = frame(tg, side);
            let t = len[i] / total;
            let (rs, rx) = r(t);
            (0..=segs).map(|k| {
                let a = k as f32 / segs as f32 * TAU;
                (pts[i] + s * (a.cos() * rs) + x * (a.sin() * rx), [a * rx, len[i]], wear(t))
            }).collect()
        })
        .collect();
    m.grid(mm, &rows, true, true);
}
/// Strap or bar between two points, `w` wide, lying flat against `n`.
pub fn strap(m: &mut Mesh, mm: &Mat, a: Vec3, c: Vec3, n: Vec3, w: f32, t: f32) {
    let d = (c - a).normalize();
    let x = n.cross(d).normalize();
    let rot = Quat::from_mat3(&Mat3::from_cols(x, d, x.cross(d)));
    m.rbox(mm, (a + c) * 0.5, Vec3::new(w * 0.5, (c - a).length() * 0.5, t * 0.5), t * 0.45, rot);
}

// ---------------------------------------------------------------- shell

fn inner(z: f32) -> Sec {
    let mut s = sec(z);
    s.w -= 0.035;
    s.top -= 0.045;
    s
}
/// Half width of the cabin lining at station z, height y.
fn inner_x(z: f32, y: f32) -> f32 {
    let s = inner(z);
    let (mut a, mut c) = (0.0f32, PI);
    for _ in 0..30 {
        let mid = (a + c) * 0.5;
        if sec_pt(&s, mid).y > y { a = mid } else { c = mid }
    }
    sec_pt(&s, (a + c) * 0.5).x
}

/// Height of the cabin lining's roof at station z, lateral position x.
fn inner_top_y(z: f32, x: f32) -> f32 {
    let s = inner(z);
    let x = x.abs();
    let (mut a, mut c) = (0.0f32, FRAC_PI_2);
    for _ in 0..30 {
        let mid = (a + c) * 0.5;
        if sec_pt(&s, mid).x < x { a = mid } else { c = mid }
    }
    sec_pt(&s, (a + c) * 0.5).y
}

fn lining(m: &mut Mesh) {
    // Side walls and headliner, one side then its mirror; the windows are cut
    // out of it in the shader, as they are out of the skin.
    let (z0, z1) = (-2.03f32, 1.55f32);
    let nz = 110;
    let nt = 60;
    let mut side = Mesh::default();
    let rows: Vec<Vec<_>> = (0..=nz)
        .map(|i| {
            let z = z0 + (z1 - z0) * i as f32 / nz as f32;
            let s = inner(z);
            let (mut a, mut c) = (0.0f32, PI);
            // (A little below the carpet, so no light shows along the seam.)
            for _ in 0..30 {
                let mid = (a + c) * 0.5;
                if sec_pt(&s, mid).y > FLOOR_Y - 0.015 { a = mid } else { c = mid }
            }
            let thf = a;
            let mut arc = 0.0;
            let mut prev = sec_pt(&s, 0.0);
            (0..=nt)
                .map(|k| {
                    let p = sec_pt(&s, k as f32 / nt as f32 * thf);
                    arc += (p - prev).length();
                    prev = p;
                    (Vec3::new(p.x, p.y, z), [z, arc], 0.0)
                })
                .collect()
        })
        .collect();
    side.grid(&TRIM.pat(pat::LINING), &rows, false, true);
    for v in &mut side.v {
        let y = v.pos[1];
        let c = if y > 0.47 {
            Vec3::new(0.50, 0.49, 0.46)
        } else if y < -0.36 {
            Vec3::new(0.10, 0.10, 0.10)
        } else {
            Vec3::new(0.30, 0.29, 0.27)
        };
        v.col = [c.x, c.y, c.z, 1.0];
        if y > 0.47 {
            v.mat[0] = mat::FABRIC;
        }
    }
    let l = side.mirror_x();
    m.append(&side);
    m.append(&l);
    // Baggage bulkhead.
    let s = inner(z1);
    let ring: Vec<Vec3> = (0..48).map(|k| { let p = sec_pt(&s, k as f32 / 48.0 * TAU); Vec3::new(p.x, p.y.max(FLOOR_Y), z1) }).collect();
    m.fan(&TRIM, Vec3::new(0.0, 0.0, z1), &ring, Vec3::NEG_Z);
    // Carpet, rising toward the firewall in the footwells, with the nose wheel hump.
    let floor_y = |z: f32| if z > -1.62 { FLOOR_Y } else { FLOOR_Y + (-1.62 - z) * 0.28 };
    let carpet = mt(mat::FABRIC, 0.045, 0.048, 0.055).pat(pat::CARPET);
    m.patch(&carpet, 80, 16, false, |a, c| {
        let z = z0 + (z1 - z0) * a;
        // Wall to wall: tucked a little under the lining where it meets the floor.
        let x = (c - 0.5) * 2.0 * (inner_x(z, floor_y(z)) + 0.008);
        (Vec3::new(x, floor_y(z), z), [z, x], 0.0)
    });
    // The nose wheel stows under the hump, through a notch in the firewall.
    let hump = [(-2.07f32, -0.17f32), (-1.86, -0.17), (-1.86, 0.17), (-2.07, 0.17)];
    cover(m, &carpet, &hump, -0.29, &[true, true, true, false]);
    // The main gear legs fold into troughs under the rear floor, the wheels
    // into tubs in the baggage area.
    let mut tubs = Mesh::default();
    cover(&mut tubs, &carpet, &[(0.20, 0.355), (1.13, 0.17), (1.13, 0.46), (0.20, 0.46)], -0.455, &[true, false, true, true]);
    cover(&mut tubs, &carpet, &[(1.13, 0.0), (1.549, 0.0), (1.549, 0.46), (1.13, 0.46)], -0.235, &[false, true, true, true]);
    m.append(&tubs.mirror_x());
    m.append(&tubs);
    // Firewall.
    for (x0, x1, y0) in [(-0.55f32, -0.145f32, -0.47f32), (-0.145, 0.145, -0.30), (0.145, 0.55, -0.47)] {
        // Inside the lining at its front edge: its top corners would
        // otherwise stand up through the cowl deck in front of the windshield.
        m.patch(&GREY, 6, 6, false, |a, c| {
            let x = x0 + (x1 - x0) * a;
            let top = 0.30f32.min(inner_top_y(-2.03, x) - 0.005);
            let y = y0 + (top - y0) * c;
            let x = x.signum() * x.abs().min(inner_x(-2.03, y) - 0.005);
            (Vec3::new(x, y, -2.03), [x, y], 0.0)
        });
    }
    // Seat rails.
    for xs in [-0.27f32, 0.27] {
        for dx in [-0.15f32, 0.15] {
            m.rbox(&ALU.pat(pat::KNURL), Vec3::new(xs + dx, FLOOR_Y + 0.008, -0.62), Vec3::new(0.012, 0.009, 0.42), 0.003, Quat::IDENTITY);
        }
    }
    // Door armrests, handles and window latches.
    for sx in [-1.0f32, 1.0] {
        m.rbox(&mt(mat::PLASTIC, 0.22, 0.21, 0.2), Vec3::new(sx * 0.515, -0.07, -0.95), Vec3::new(0.035, 0.028, 0.2), 0.02, Quat::IDENTITY);
        // Inside door handle in its recessed escutcheon, aft of the armrest.
        let hx = inner_x(-0.62, -0.01);
        m.rbox(&BLACK, Vec3::new(sx * (hx - 0.004), -0.01, -0.62), Vec3::new(0.004, 0.025, 0.06), 0.004, Quat::IDENTITY);
        m.rbox(&CHROME, Vec3::new(sx * (hx - 0.016), -0.01, -0.62), Vec3::new(0.008, 0.008, 0.05), 0.006, Quat::from_rotation_x(0.3));
        // Air vents at the top corners of the windshield.
        let c = Vec3::new(sx * 0.47, 0.545, -0.93);
        m.lathe(&KNOB, c, Vec3::new(-sx * 0.3, -1.0, 0.5), &[[0.03, -0.004], [0.03, 0.0], [0.024, 0.006], [0.02, 0.006]], 20, false);
        m.dome(&mt(mat::PLASTIC, 0.12, 0.12, 0.12), c, Vec3::new(-sx * 0.3, -1.0, 0.5), 0.02, 0.012, 14, 0.0);
        // Sun visors, folded up.
        m.rbox(&mt(mat::PLASTIC, 0.06, 0.07, 0.06), Vec3::new(sx * 0.27, 0.565, -0.93), Vec3::new(0.16, 0.004, 0.065), 0.004, Quat::from_rotation_x(0.12));
        m.tube(&CHROME, &[Vec3::new(sx * 0.10, 0.575, -0.995), Vec3::new(sx * 0.44, 0.575, -0.995)], &|_| 0.004, 6, true);
    }
    // Dome light: its frosted lens (lit with the switch beside it: `switches`).
    m.lathe(&mt(mat::LAMP, 0.93, 0.92, 0.86).x(lamp::DOME), dome_light(), Vec3::NEG_Y, &[[0.04, 0.0], [0.04, 0.006], [0.032, 0.012], [0.0, 0.014]], 20, true);
    m.rbox(&mt(mat::PLASTIC, 0.06, 0.06, 0.06), dome_light() + Vec3::new(0.056, -0.004, 0.0), Vec3::new(0.012, 0.004, 0.009), 0.003, Quat::IDENTITY);
}

/// The dome light's lens, in the roof over the front seats, and the panel
/// light dimmer's knob, low on the panel left of the throttle.
fn dome_light() -> Vec3 {
    Vec3::new(0.0, inner(-0.2).top, -0.2)
}
const PANEL_DIMMER: Vec3 = Vec3::new(-0.088, -0.226, PANEL_Z + 0.0005);

// ---------------------------------------------------------------- window trim

/// Moulded window surrounds, slightly lighter than the walls they sit on.
const SURROUND: Mat = mt(mat::PLASTIC, 0.34, 0.33, 0.31);
/// Scale on the polar angle so the (z, angle) plane is roughly isotropic.
const POLAR_R: f32 = 0.55;

/// Where a ray from the waist centre of section `s` at polar angle `phi`
/// (0 straight up, positive toward the right) meets it.
fn ray_hit(s: &Sec, phi: f32) -> Vec2 {
    let a = phi.abs().min(PI);
    let (mut lo, mut hi) = (0.0f32, PI);
    for _ in 0..24 {
        let mid = (lo + hi) * 0.5;
        let p = sec_pt(s, mid);
        if p.x.atan2(p.y - s.mid) < a { lo = mid } else { hi = mid }
    }
    let p = sec_pt(s, (lo + hi) * 0.5);
    Vec2::new(if phi < 0.0 { -p.x } else { p.x }, p.y)
}
/// The skin and the lining over a (station, scaled polar angle) plane, so a
/// point of one has the other radially inside or outside it.
fn skin_at(q: Vec2) -> Vec3 {
    let p = ray_hit(&sec(q.x), q.y / POLAR_R);
    Vec3::new(p.x, p.y, q.x)
}
fn lin_at(q: Vec2) -> Vec3 {
    let p = ray_hit(&inner(q.x), q.y / POLAR_R);
    Vec3::new(p.x, p.y, q.x)
}
/// Outward normal of either surface at q.
fn surf_n(f: fn(Vec2) -> Vec3, q: Vec2) -> Vec3 {
    let e = 0.002;
    let dz = f(q + Vec2::X * e) - f(q - Vec2::X * e);
    let dp = f(q + Vec2::Y * e) - f(q - Vec2::Y * e);
    dz.cross(dp).normalize()
}
fn skin_window(q: Vec2) -> f32 {
    window(skin_at(q))
}
/// Unit direction in the plane away from the opening (up the distance field).
fn away(q: Vec2) -> Vec2 {
    let e = 0.002;
    let g = Vec2::new(skin_window(q + Vec2::X * e) - skin_window(q - Vec2::X * e), skin_window(q + Vec2::Y * e) - skin_window(q - Vec2::Y * e));
    g.normalize_or_zero()
}

/// The edge of the skin's opening round centre `c`, every ~8 mm, closed.
fn trace_opening(c: Vec2) -> Vec<Vec2> {
    let n = 720;
    let raw: Vec<Vec2> = (0..n)
        .map(|k| {
            let a = k as f32 / n as f32 * TAU;
            let d = Vec2::new(a.cos(), a.sin());
            let step = 0.008;
            let mut t = 0.0;
            while t < 1.6 && skin_window(c + d * (t + step)) < 0.0 {
                t += step;
            }
            let (mut lo, mut hi) = (t, t + step);
            for _ in 0..18 {
                let m = (lo + hi) * 0.5;
                if skin_window(c + d * m) < 0.0 { lo = m } else { hi = m }
            }
            c + d * ((lo + hi) * 0.5)
        })
        .collect();
    // Even spacing along the skin.
    let pts: Vec<Vec3> = raw.iter().map(|&q| skin_at(q)).collect();
    let mut acc = vec![0.0f32];
    for k in 0..n {
        acc.push(acc[k] + (pts[(k + 1) % n] - pts[k]).length());
    }
    let total = acc[n];
    let m = (total / 0.008).round() as usize;
    let mut out = Vec::with_capacity(m);
    let mut j = 0;
    for i in 0..m {
        let s = total * i as f32 / m as f32;
        while acc[j + 1] < s {
            j += 1;
        }
        let t = (s - acc[j]) / (acc[j + 1] - acc[j]).max(1e-9);
        out.push(raw[j].lerp(raw[(j + 1) % n], t));
    }
    out
}

/// One window's frame from inside: a rubber gasket where the glass meets the
/// skin, a reveal straight in to the lining, and a moulded surround with a
/// rounded lip that laps over the lining's own cut edge. Returns points along
/// the middle of the surround (with its normal) for screws.
fn frame_window(m: &mut Mesh, c: Vec2, flange: f32, cut: &dyn Fn(Vec3) -> bool) -> Vec<(Vec3, Vec3, f32)> {
    let loop_q = trace_opening(c);
    struct Pt {
        q: Vec2,
        g: Vec2,
        s: Vec3,
        ns: Vec3,
        u: Vec3,
        nl: Vec3,
        k: f32, // plane units per metre along the lining, toward g
    }
    let pts: Vec<Pt> = loop_q
        .iter()
        .map(|&q| {
            let g = away(q);
            let s = skin_at(q);
            let ns = surf_n(skin_at, q);
            let u = (skin_at(q + g * 0.003) - s).normalize();
            let l = lin_at(q);
            let nl = surf_n(lin_at, q);
            let k = 0.003 / (lin_at(q + g * 0.003) - l).length().max(1e-6);
            Pt { q, g, s, ns, u, nl, k }
        })
        .collect();
    // How far out the surround has to reach to cover the lining's cut
    // (the lining is cut where its own point lies over an opening).
    let mut need = flange;
    for p in &pts {
        let mut a = 0.0;
        while a < 0.08 && window(lin_at(p.q + p.g * (a * p.k))) < 0.006 {
            a += 0.002;
        }
        need = need.max(a + 0.008);
    }
    let w = need.min(0.075);
    // Lining point `a` metres out from the reveal, lifted `h` into the cabin.
    let on_lin = |p: &Pt, a: f32, h: f32| lin_at(p.q + p.g * (a * p.k)) - p.nl * h;
    let flange_prof: [(f32, f32); 9] = [(-0.004, 0.0065), (-0.001, 0.0105), (0.004, 0.0125), (0.010, 0.0118), (0.30, 0.0085), (0.55, 0.0055), (0.78, 0.003), (0.93, 0.0015), (1.0, 0.0006)];

    let mut gasket: Vec<Vec<SP>> = Vec::new();
    let mut trim: Vec<Vec<SP>> = Vec::new();
    let mut arc = 0.0;
    let mut screws = Vec::new();
    let mut runs: Vec<(Vec<Vec<SP>>, Vec<Vec<SP>>)> = Vec::new();
    let n = pts.len();
    for i in 0..=n {
        let p = &pts[i % n];
        if i > 0 {
            arc += (p.s - pts[i - 1].s).length();
        }
        if cut(p.s) {
            // Hidden (under the glareshield): end this run here.
            if gasket.len() > 1 {
                runs.push((std::mem::take(&mut gasket), std::mem::take(&mut trim)));
            }
            gasket.clear();
            trim.clear();
            continue;
        }
        let (s, ns, u) = (p.s, p.ns, p.u);
        gasket.push(vec![
            (s - u * 0.009 - ns * 0.0012, [arc, 0.0], 0.0),
            (s - u * 0.007 - ns * 0.0040, [arc, 0.003], 0.0),
            (s - u * 0.0035 - ns * 0.0062, [arc, 0.007], 0.0),
            (s + u * 0.002 - ns * 0.0072, [arc, 0.012], 0.0),
        ]);
        let mut row: Vec<SP> = vec![(s + u * 0.0005 - ns * 0.0055, [arc, 0.0], 0.0)];
        // The reveal: straight in from the skin to the lip.
        let lip = on_lin(p, -0.004, 0.0065);
        for t in [0.33f32, 0.66] {
            row.push((s.lerp(lip, t), [arc, 0.045 * t], 0.0));
        }
        for &(a, h) in &flange_prof {
            let a = if a <= 0.02 { a } else { a * w };
            row.push((on_lin(p, a, h), [arc, 0.05 + a], 0.0));
        }
        trim.push(row);
        if (arc / 0.23).fract() < (0.008 / 0.23) && arc > 0.05 {
            let at = on_lin(p, 0.55 * w, 0.0055 + 0.0006);
            screws.push((at, -p.nl, arc));
        }
    }
    if gasket.len() > 1 {
        runs.push((gasket, trim));
    }
    for (g, t) in runs {
        for (rows, mat, probe) in [(g, RUBBER, 1usize), (t, SURROUND, 5usize)] {
            let start = m.v.len();
            let nc = rows[0].len();
            m.grid(&mat, &rows, false, false);
            // Face the cabin (probe a point on the lip / the gasket's crown).
            let mid = rows.len() / 2;
            let v = &m.v[start + mid * nc + probe];
            let pv = Vec3::from(v.pos);
            // Inward is toward the cabin's centre line at that height.
            let inward = Vec3::new(-pv.x, (0.1 - pv.y) * 0.5, 0.0);
            let inward = if inward.length() < 0.05 { Vec3::NEG_Y } else { inward };
            if Vec3::from(v.nrm).dot(inward) < 0.0 {
                for v in &mut m.v[start..] {
                    v.nrm = (-Vec3::from(v.nrm)).into();
                }
            }
        }
    }
    screws
}

fn window_trim(m: &mut Mesh) {
    let mut side = Mesh::default();
    let mut screws = Vec::new();
    // Door window and rear side window, right side (mirrored below).
    let phi = |z: f32, y: f32| {
        let s = sec(z);
        let th = fuse_th(z, y);
        let p = sec_pt(&s, th);
        p.x.atan2(p.y - s.mid) * POLAR_R
    };
    let never = |_: Vec3| false;
    screws.extend(frame_window(&mut side, Vec2::new(-0.90, phi(-0.90, 0.30)), 0.030, &never));
    screws.extend(frame_window(&mut side, Vec2::new(0.05, phi(0.05, 0.30)), 0.030, &never));
    for (p, n, seed) in screws.drain(..) {
        trim_screw(&mut side, p, n, seed);
    }
    m.append(&side.mirror_x());
    m.append(&side);
    // Windshield (both sides at once) and the rear window in the roof.
    // Ahead of the panel the windshield's lower edge runs under the glareshield.
    let under_gs = |p: Vec3| p.z < PANEL_Z - 0.02 && p.y < 0.30 && p.x.abs() < 0.47;
    let mut s = frame_window(m, Vec2::new(-1.40, 0.0), 0.034, &under_gs);
    s.extend(frame_window(m, Vec2::new(1.16, 0.0), 0.030, &never));
    for (p, n, seed) in s {
        trim_screw(m, p, n, seed);
    }
}

/// A Phillips screw in a cup washer, painted over with the trim.
fn trim_screw(m: &mut Mesh, p: Vec3, n: Vec3, seed: f32) {
    m.lathe(&mt(mat::PLASTIC, 0.30, 0.29, 0.275), p, n, &[[0.0046, 0.0], [0.0046, 0.0005], [0.0034, 0.0013], [0.0, 0.0013]], 16, false);
    m.screw(&mt(mat::SCREW, 0.32, 0.31, 0.29).x(1.0), p + n * 0.001, n, 0.0026, seed);
}

/// The doors from inside: the opening window's hinge and latch, a map
/// pocket, a pull strap, the seal round the frame.
fn door_trim(m: &mut Mesh) {
    let mut d = Mesh::default();
    // The door window opens: a piano hinge along its top, a latch at the bottom.
    let (z0, z1) = (-1.02f32, -0.60f32);
    let hinge: Vec<Vec3> = (0..=12).map(|k| on_side(z0 + (z1 - z0) * k as f32 / 12.0, 0.507, 1.0, -0.010).0).collect();
    d.tube(&mt(mat::ALU, 0.5, 0.5, 0.52), &hinge, &|_| 0.0042, 10, true);
    for k in 0..7 {
        let z = z0 + 0.02 + k as f32 * 0.063;
        let (p, _) = on_side(z, 0.507, 1.0, -0.010);
        d.lathe(&mt(mat::ALU, 0.42, 0.42, 0.44), p - Vec3::Z * 0.004, Vec3::Z, &[[0.0049, 0.0], [0.0049, 0.008], [0.0, 0.008]], 10, true);
    }
    // Latch: a cast body on the window frame, a lever, and its catch on the sill.
    let (lp, ln) = on_side(-0.95, 0.098, 1.0, -0.012);
    let rot = Quat::from_rotation_arc(Vec3::X, -ln);
    d.rbox(&BLACK, lp, Vec3::new(0.006, 0.010, 0.022), 0.004, rot);
    let lever: Vec<Vec3> = [(0.004, 0.004, 0.0), (0.016, 0.010, 0.018), (0.022, 0.012, 0.045)].iter().map(|&(a, b, c)| lp - ln * a + Vec3::Y * b + Vec3::Z * c).collect();
    d.tube(&BLACK, &lever, &|t| 0.0042 - 0.001 * t, 8, true);
    d.dome(&BLACK, *lever.last().unwrap(), Vec3::Z, 0.0055, 0.006, 10, 0.0);
    let (cp, cn) = on_side(-0.95, 0.058, 1.0, -0.042);
    d.rbox(&CHROME, cp, Vec3::new(0.004, 0.008, 0.018), 0.002, Quat::from_rotation_arc(Vec3::X, -cn));
    // The placard under it: the window stays shut above 163 KIAS.
    let (pp, pn) = on_side(-0.88, 0.054, 1.0, -0.0505);
    d.rbox(&PAINT_WHITE.pat(pat::PLACARD), pp, Vec3::new(0.0004, 0.0055, 0.03), 0.0002, Quat::from_rotation_arc(Vec3::X, -pn));

    // Map pocket low on the door: a moulded tray with a stiff lip.
    let pocket = mt(mat::PLASTIC, 0.20, 0.195, 0.185);
    let (zp0, zp1) = (-1.30f32, -0.72f32);
    let rows: Vec<Vec<SP>> = (0..=16)
        .map(|i| {
            let z = zp0 + (zp1 - zp0) * i as f32 / 16.0;
            // (sin(PI) is a hair below zero in f32, and a negative to the 0.3 is NaN)
            let ends = (((z - zp0) / (zp1 - zp0) * PI).sin()).max(0.0).powf(0.3);
            let bulge = 0.032 * ends;
            let x = |y: f32| inner_x(z, y);
            let prof = [(-0.40, 0.0015), (-0.385, bulge * 0.6), (-0.36, bulge), (-0.30, bulge), (-0.255, bulge * 0.95), (-0.25, bulge * 0.9), (-0.252, 0.004)];
            prof.iter().enumerate().map(|(j, &(y, o))| (Vec3::new(x(y) - o, y, z), [z, j as f32 * 0.02], 0.0)).collect()
        })
        .collect();
    let start = d.v.len();
    d.grid(&pocket, &rows, false, false);
    if d.v[start + 8 * 7 + 3].nrm[0] > 0.0 {
        for v in &mut d.v[start..] {
            v.nrm = (-Vec3::from(v.nrm)).into();
        }
    }
    // Pull strap on the door just under the window, for closing it.
    let (a, an) = on_side(-0.82, 0.03, 1.0, -0.043);
    let (b, _) = on_side(-0.68, 0.03, 1.0, -0.043);
    let sag = (a + b) * 0.5 - an * 0.012 - Vec3::Y * 0.012;
    let pts: Vec<Vec3> = (0..=8).map(|k| { let t = k as f32 / 8.0; a.lerp(b, t) + (sag - (a + b) * 0.5) * (4.0 * t * (1.0 - t)) }).collect();
    for w in pts.windows(2) {
        strap(&mut d, &STRAP, w[0], w[1], -an, 0.022, 0.003);
    }
    for p in [a, b] {
        trim_screw(&mut d, p - an * 0.002, -an, p.z * 9.0);
    }

    m.append(&d.mirror_x());
    m.append(&d);
}

// ---------------------------------------------------------------- instrument panel

/// (instrument, x, y, face radius)
///
/// The 1981 172RG's panel (POH Figure 7-2, and the photograph of PT-OMF in
/// docs/cockpit-audits/c172.md): the flight group of three rows in front of
/// the pilot, the nav indicators in its fourth column; the manifold pressure
/// gauge low on the left of the control column and the tachometer low on its
/// right ("The manifold pressure gage is located on the lower left side of
/// the pilot's control column", POH 7-18); the clock, suction, fuel quantity,
/// oil, cylinder head temperature and ammeter in a column at the far left;
/// the economy mixture (EGT) indicator on the right panel. (The real engine
/// cluster is three rectangular twin-pointer gauges; here round small dials.)
const GAUGES: [(f32, f32, f32, f32); 19] = [
    (gauge::ASI, -0.365, 0.090, 0.040),
    (gauge::AI, -0.270, 0.090, 0.040),
    (gauge::ALT, -0.175, 0.090, 0.040),
    (gauge::TC, -0.365, -0.005, 0.040),
    (gauge::HI, -0.270, -0.005, 0.040),
    (gauge::VSI, -0.175, -0.005, 0.040),
    (gauge::MP, -0.368, -0.104, 0.034),
    (gauge::TACH, -0.172, -0.104, 0.034),
    (gauge::EGT, 0.255, 0.085, 0.030),
    (gauge::CDI, -0.075, 0.090, 0.040),
    (gauge::ADF, -0.075, -0.005, 0.040),
    (gauge::CLOCK, -0.447, 0.105, 0.022),
    (gauge::SUCTION, -0.507, 0.105, 0.022),
    (gauge::AMPS, -0.447, -0.075, 0.022),
    (gauge::FUEL_L, -0.507, 0.045, 0.022),
    (gauge::FUEL_R, -0.447, 0.045, 0.022),
    (gauge::OIL_T, -0.507, -0.015, 0.022),
    (gauge::OIL_P, -0.447, -0.015, 0.022),
    (gauge::CHT, -0.507, -0.075, 0.022),
];
const STACK: [f32; 4] = [-0.022, 0.162, -0.128, 0.152]; // x0, x1, y0, y1

fn panel(m: &mut Mesh) {
    let z = PANEL_Z;
    let outline: Vec<Vec2> = [(-0.545, -0.245), (0.545, -0.245), (0.545, 0.150), (0.30, 0.166), (0.0, 0.171), (-0.30, 0.166), (-0.545, 0.150)].iter().map(|&(x, y)| Vec2::new(x, y)).collect();
    let mut holes: Vec<Vec<Vec2>> = GAUGES.iter().map(|g| circle(Vec2::new(g.1, g.2), g.3 + 0.001, 32)).collect();
    holes.push(vec![Vec2::new(STACK[0], STACK[2]), Vec2::new(STACK[0], STACK[3]), Vec2::new(STACK[1], STACK[3]), Vec2::new(STACK[1], STACK[2])]);
    m.slab(&PANEL_COL.pat(pat::PANEL), &outline, &holes, Vec3::new(0.0, 0.0, z), Vec3::X, Vec3::Y, 0.012);
    // The glareshield: a padded shelf from the panel lip to the windshield.
    let gs = mt(mat::FABRIC, 0.03, 0.03, 0.032);
    m.patch(&gs, 24, 10, false, |a, c| {
        let x = (a - 0.5) * 1.09;
        let t = c;
        let zz = z + 0.025 - t * 0.46;
        let arch = 0.008 * (1.0 - (x / 0.55).powi(2));
        let y = 0.166 + arch + 0.022 * (t * PI).sin() * (1.0 - t).max(0.0).sqrt() + 0.12 * t * t * t;
        // Tucked under the cowl deck and the windshield at the sides.
        let y = y.min(fuse_top_y(zz, x) - 0.025);
        // ...and inside the side walls, which close in as they rise toward
        // the windshield (else the corners poke out through the skin).
        let xc = x.signum() * x.abs().min(inner_x(zz, y) - 0.012);
        let y = y.min(fuse_top_y(zz, xc) - 0.025);
        let xc = xc.signum() * xc.abs().min(inner_x(zz, y) - 0.012);
        (Vec3::new(xc, y, zz), [x, t], 0.0)
    });
    m.tube(&gs, &[Vec3::new(-0.545, 0.172, z + 0.022), Vec3::new(0.0, 0.180, z + 0.022), Vec3::new(0.545, 0.172, z + 0.022)], &|_| 0.012, 10, true);

    // Instruments: recessed face, bezel, four mounting screws.
    for (k, &(id, x, y, r)) in GAUGES.iter().enumerate() {
        let c = Vec3::new(x, y, z - 0.010);
        m.disc(&mt(mat::GAUGE, 0.02, 0.02, 0.02).x(id), c, Vec3::Z, Vec3::Y, r, 40);
        m.lathe(&BLACK, c, Vec3::Z, &[[r, 0.0], [r, 0.0095], [r + 0.0035, 0.0125], [r + 0.0065, 0.0112], [r + 0.0068, 0.0098]], 40, false);
        let q = r * 1.06;
        for (dx, dy) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            m.screw(&SCREW_BLACK, Vec3::new(x + dx * q, y + dy * q, z + 0.0005), Vec3::Z, 0.0028, k as f32 * 4.0 + dx + dy * 2.0);
        }
    }
    // Radio stack: audio panel, GPS-com, nav-com, transponder, autopilot.
    let units: [(f32, f32, f32); 5] = [(0.152, 0.120, -1.0), (0.118, 0.045, 3.0), (0.043, -0.003, 0.0), (-0.005, -0.050, 2.0), (-0.052, -0.126, 1.0)];
    for (k, &(y1, y0, disp)) in units.iter().enumerate() {
        let (cx, cy) = ((STACK[0] + STACK[1]) * 0.5, (y0 + y1) * 0.5);
        let (hx, hy) = ((STACK[1] - STACK[0]) * 0.5 - 0.001, (y1 - y0) * 0.5 - 0.0012);
        m.rbox(&mt(mat::PLASTIC, 0.045, 0.046, 0.05), Vec3::new(cx, cy, z - 0.003), Vec3::new(hx, hy, 0.008), 0.0025, Quat::IDENTITY);
        let fz = z + 0.0051;
        if disp >= 0.0 {
            let (dw, dh) = if disp == 3.0 { (0.052, 0.027) } else { (0.048, 0.0085) };
            let dx = if disp == 3.0 { cx - 0.012 } else { cx - 0.01 };
            m.rbox(&BLACK, Vec3::new(dx, cy, fz - 0.0005), Vec3::new(dw + 0.003, dh + 0.003, 0.001), 0.001, Quat::IDENTITY);
            rect(m, &mt(mat::DISPLAY, 0.0, 0.0, 0.0).x(disp), Vec3::new(dx, cy, fz + 0.0007), Vec3::X, Vec3::Y, dw, dh);
        }
        // Concentric knobs on the right, buttons along the bottom.
        let kn = Vec3::new(STACK[1] - 0.016, cy - hy * 0.25, fz);
        if disp != -1.0 {
            m.lathe(&KNOB.pat(pat::KNURL), kn, Vec3::Z, &[[0.011, 0.0], [0.011, 0.009], [0.0095, 0.010], [0.0, 0.010]], 20, false);
            m.lathe(&KNOB.pat(pat::KNURL), kn + Vec3::Z * 0.01, Vec3::Z, &[[0.0065, 0.0], [0.0065, 0.009], [0.0055, 0.010], [0.0, 0.010]], 16, false);
            m.lathe(&KNOB, Vec3::new(STACK[0] + 0.011, cy - hy * 0.3, fz), Vec3::Z, &[[0.006, 0.0], [0.006, 0.006], [0.0, 0.007]], 14, false);
        }
        let nb = if disp == -1.0 { 10 } else { 4 };
        for i in 0..nb {
            let bx = if disp == -1.0 { STACK[0] + 0.012 + i as f32 * 0.0155 } else { cx - 0.04 + i as f32 * 0.02 };
            let by = if disp == -1.0 { cy } else { y0 + 0.0065 };
            m.rbox(&mt(mat::PLASTIC, 0.09, 0.09, 0.095).pat(pat::PLACARD), Vec3::new(bx, by, fz + 0.002), Vec3::new(0.0055, 0.0035, 0.0025), 0.0012, Quat::IDENTITY);
            if disp == -1.0 && i % 3 == 0 {
                m.disc(&mt(mat::LAMP, 0.2, 0.9, 0.3).x(lamp::ANNUNC), Vec3::new(bx, by + 0.0062, fz + 0.0005), Vec3::Z, Vec3::Y, 0.0012, 8);
            }
        }
        for (dx, dy) in [(-1.0f32, -1.0f32), (1.0, 1.0)] {
            m.screw(&SCREW_BLACK, Vec3::new(cx + dx * (hx - 0.004), cy + dy * (hy - 0.003), fz), Vec3::Z, 0.0018, k as f32 * 3.0 + dx);
        }
    }
    // The switch and control panel along the bottom (POH 7-7, Figure 7-2;
    // the PT-OMF photograph), left to right: the auxiliary fuel pump rocker
    // and the split red master, the primer under them, the key switch, two
    // rows of push-to-reset breakers, the white rockers for the lights and
    // pitot heat, the gear lever with its lights, carburettor heat, throttle,
    // propeller, mixture, the flap lever, then the lighter and the cabin
    // heat and air knobs. (The moving ones are pieces: see `switches`.)
    let f = z + 0.0005;
    // The auxiliary fuel pump (not simulated: it stays off) and the master's bezel.
    rocker_bezel(m, Vec3::new(AUX_PUMP_X, SW_Y, f), 1);
    m.rbox(&ROCKER_WHITE, Vec3::new(AUX_PUMP_X, SW_Y, f + 0.006), Vec3::new(0.0058, 0.0105, 0.004), 0.002, Quat::from_rotation_x(-0.18));
    label(m, Vec3::new(AUX_PUMP_X, SW_Y - 0.0185, f + 0.001), 0.0105, 0.003, "AUX PUMP");
    rocker_bezel(m, Vec3::new(MASTER.x, SW_Y, f), 2);
    label(m, Vec3::new(MASTER.x - 0.0065, SW_Y + 0.0165, f + 0.001), 0.005, 0.0028, "ALT");
    label(m, Vec3::new(MASTER.x + 0.0065, SW_Y + 0.0165, f + 0.001), 0.005, 0.0028, "BAT");
    label(m, Vec3::new(MASTER.x, SW_Y - 0.0185, f + 0.001), 0.011, 0.003, "MASTER");
    // The primer (not simulated): a knurled black plunger with a white end, its locking collar.
    let pr = Vec3::new(-0.516, -0.226, f);
    m.lathe(&CHROME, pr, Vec3::Z, &[[0.0075, 0.0], [0.0075, 0.003], [0.0045, 0.004], [0.0035, 0.004]], 18, false);
    m.tube(&CHROME, &[pr, pr + Vec3::Z * 0.008], &|_| 0.0026, 10, false);
    fluted(m, &KNOB, pr + Vec3::Z * 0.008, Vec3::Z, &[[0.004, 0.0, 0.0], [0.0085, 0.0015, 0.5], [0.0092, 0.003, 1.0], [0.0092, 0.012, 1.0], [0.0085, 0.0135, 0.4], [0.0062, 0.0142, 0.0]], 60, &teeth(20.0, 0.07, 0.5));
    m.lathe(&mt(mat::PLASTIC, 0.7, 0.7, 0.67), pr + Vec3::Z * 0.0222, Vec3::Z, &[[0.0062, 0.0], [0.0058, 0.0006], [0.0, 0.0008]], 16, true);
    // The key switch: a chrome escutcheon round the lock, its positions printed round it.
    m.lathe(&CHROME, KEY - Vec3::Z * 0.0005, Vec3::Z, &[[0.0155, 0.0], [0.0155, 0.0012], [0.0135, 0.0032], [0.0095, 0.0036], [0.0085, 0.0028], [0.0085, 0.0018]], 32, false);
    m.lathe(&STEEL, KEY, Vec3::Z, &[[0.0085, 0.0018], [0.0078, 0.0026], [0.0, 0.0028]], 24, false);
    m.rbox(&BLACK, KEY + Vec3::Z * 0.0029, Vec3::new(0.0009, 0.0048, 0.0003), 0.0002, Quat::IDENTITY);
    for (a, text, hx) in [(-60.0f32, "OFF", 0.0055), (-30.0, "R", 0.0022), (0.0, "L", 0.0022), (30.0, "BOTH", 0.0068), (62.0, "START", 0.0082)] {
        let a = a.to_radians();
        label(m, KEY + Vec3::new(a.sin() * 0.0235, a.cos() * 0.0235, 0.001), hx, 0.0026, text);
    }
    // Breakers: two rows of push-to-reset buttons, white tops, legends under them.
    let cb = [["ALT", "FLAP", "LDG GEAR", "INT LT", "MAP LT", "NAV", "BCN"], ["STROBE", "LAND", "TAXI", "PITOT HT", "RADIO", "AUDIO", "TURN"]];
    for (row, names) in cb.iter().enumerate() {
        for (i, text) in names.iter().enumerate() {
            let p = Vec3::new(-0.412 + i as f32 * 0.0215, -0.181 - row as f32 * 0.034, f);
            m.lathe(&BLACK, p, Vec3::Z, &[[0.0062, 0.0], [0.0062, 0.0015], [0.0052, 0.0022], [0.0044, 0.0024], [0.0044, 0.0085], [0.0040, 0.0095], [0.0, 0.0095]], 14, false);
            m.disc(&mt(mat::PLASTIC, 0.62, 0.62, 0.6), p + Vec3::Z * 0.0096, Vec3::Z, Vec3::Y, 0.0026, 10);
            label(m, p + Vec3::new(0.0, -0.0105, 0.001), 0.0095, 0.0026, text);
        }
    }
    // The light and pitot heat rockers (two of them move: see `switches`).
    rocker_bezel(m, Vec3::new(ROCKER_X0 + 2.5 * ROCKER_DX, SW_Y, f), 6);
    for (i, text) in ROCKERS.iter().enumerate() {
        let x = ROCKER_X0 + i as f32 * ROCKER_DX;
        if i != LANDING_ROCKER && i != PITOT_ROCKER {
            m.rbox(&ROCKER_WHITE, Vec3::new(x, SW_Y, f + 0.006), Vec3::new(0.0058, 0.0105, 0.004), 0.002, Quat::from_rotation_x(-0.18));
        }
        label(m, Vec3::new(x, SW_Y - 0.0185, f + 0.001), 0.0085, 0.0028, text);
    }
    // The gear lever's slot, GEAR UP over GEAR DOWN, the lights beside it.
    m.rbox(&BLACK, GEAR_PIVOT + Vec3::Z * 0.0012, Vec3::new(0.0055, 0.032, 0.0015), 0.0015, Quat::IDENTITY);
    m.rbox(&mt(mat::PLASTIC, 0.012, 0.012, 0.013), GEAR_PIVOT + Vec3::Z * 0.0025, Vec3::new(0.0022, 0.027, 0.0006), 0.0005, Quat::IDENTITY);
    label(m, Vec3::new(GEAR_PIVOT.x - 0.019, GEAR_PIVOT.y + 0.026, f + 0.001), 0.009, 0.0028, "GEAR");
    label(m, Vec3::new(GEAR_PIVOT.x - 0.019, GEAR_PIVOT.y + 0.019, f + 0.001), 0.005, 0.0028, "UP");
    label(m, Vec3::new(GEAR_PIVOT.x - 0.019, GEAR_PIVOT.y - 0.019, f + 0.001), 0.009, 0.0028, "GEAR");
    label(m, Vec3::new(GEAR_PIVOT.x - 0.019, GEAR_PIVOT.y - 0.026, f + 0.001), 0.009, 0.0028, "DOWN");
    // Press-to-test lights with dimming shutters: amber gear up over green gear down (POH 7-11).
    for (k, (y, l)) in [(GEAR_PIVOT.y + 0.016, lamp::GEAR_UP), (GEAR_PIVOT.y - 0.016, lamp::GEAR_DOWN)].iter().enumerate() {
        let col = if k == 1 { mt(mat::LAMP, 0.1, 0.9, 0.15) } else { mt(mat::LAMP, 0.95, 0.5, 0.05) };
        let p = Vec3::new(GEAR_PIVOT.x + 0.022, *y, f);
        m.lathe(&CHROME, p, Vec3::Z, &[[0.0085, 0.0], [0.0085, 0.003], [0.0078, 0.0042], [0.0068, 0.0052], [0.0066, 0.0062]], 20, false);
        m.dome(&col.x(*l), p + Vec3::Z * 0.0058, Vec3::Z, 0.0062, 0.0042, 16, 0.0);
    }
    // Hex bushings where the engine controls come through, the throttle's knurled friction lock.
    for x in [CARB.x, 0.048, MIXTURE.x] {
        m.lathe(&STEEL, Vec3::new(x, -0.195, f), Vec3::Z, &[[0.0085, 0.0], [0.0085, 0.0035], [0.007, 0.0045], [0.0048, 0.0045]], 6, false);
    }
    m.lathe(&STEEL, Vec3::new(0.0, -0.195, f), Vec3::Z, &[[0.0105, 0.0], [0.0105, 0.003], [0.009, 0.004]], 6, false);
    fluted(m, &CHROME, Vec3::new(0.0, -0.195, f + 0.004), Vec3::Z, &[[0.012, 0.0, 0.0], [0.0128, 0.001, 1.0], [0.0128, 0.0075, 1.0], [0.0118, 0.0088, 0.3], [0.0052, 0.0092, 0.0]], 96, &teeth(32.0, 0.06, 0.35));
    for (x, text, hx) in [(CARB.x, "HOT", 0.0055), (0.0, "THROTTLE", 0.0135), (0.048, "RPM", 0.0055), (MIXTURE.x, "MIXTURE", 0.012)] {
        label(m, Vec3::new(x, -0.2195, f + 0.001), hx, 0.003, text);
    }
    label(m, Vec3::new(CARB.x, -0.1715, f + 0.001), 0.009, 0.003, "PULL");
    // Panel light dimmer (a piece: see `switches`) and the alternate static source.
    for (p, text) in [(PANEL_DIMMER, "PANEL"), (Vec3::new(-0.040, -0.231, f), "ALTN")] {
        if text == "ALTN" {
            m.lathe(&KNOB, p, Vec3::Z, &[[0.0075, 0.0], [0.0075, 0.006], [0.0068, 0.0075], [0.0, 0.0078]], 18, false);
            m.disc(&ALU, p + Vec3::Z * 0.0079, Vec3::Z, Vec3::Y, 0.0042, 14);
        }
        label(m, p + Vec3::new(0.0, 0.0115, 0.001), 0.009, 0.0026, text);
    }
    // The flap lever's slot with the stops at 10° and 20°, its scale on the left.
    m.rbox(&BLACK, Vec3::new(0.15, -0.195, f + 0.001), Vec3::new(0.012, 0.04, 0.002), 0.002, Quat::IDENTITY);
    m.rbox(&mt(mat::PLASTIC, 0.012, 0.012, 0.013), Vec3::new(0.15, -0.195, f + 0.0032), Vec3::new(0.0028, 0.034, 0.0006), 0.0005, Quat::IDENTITY);
    rect(m, &mt(mat::GAUGE, 0.02, 0.02, 0.02).x(gauge::FLAP_SCALE), Vec3::new(0.128, -0.195, f + 0.001), Vec3::X, Vec3::Y, 0.008, 0.04);
    label(m, Vec3::new(0.128, -0.1495, f + 0.001), 0.011, 0.003, "FLAPS");
    // Lighter, cabin heat and cabin air: push-pull knobs (not simulated).
    let lt = Vec3::new(0.205, -0.192, f);
    m.lathe(&CHROME, lt, Vec3::Z, &[[0.0105, 0.0], [0.0105, 0.002], [0.0088, 0.003], [0.0082, 0.0012]], 24, false);
    m.lathe(&KNOB, lt + Vec3::Z * 0.001, Vec3::Z, &[[0.0078, 0.0], [0.0078, 0.006], [0.0068, 0.0072], [0.0, 0.0074]], 20, false);
    for (x, text) in [(0.25f32, "HOT"), (0.295, "AIR")] {
        let p = Vec3::new(x, -0.192, f);
        m.lathe(&STEEL, p, Vec3::Z, &[[0.0065, 0.0], [0.0065, 0.003], [0.0035, 0.004]], 6, false);
        m.tube(&CHROME, &[p, p + Vec3::Z * 0.006], &|_| 0.0025, 8, false);
        m.lathe(&KNOB, p + Vec3::Z * 0.006, Vec3::Z, &[[0.004, 0.0], [0.0088, 0.002], [0.0092, 0.009], [0.0084, 0.0105], [0.0, 0.011]], 20, true);
        m.disc(&ALU, p + Vec3::Z * 0.0172, Vec3::Z, Vec3::Y, 0.0048, 14);
        label(m, p + Vec3::new(0.0, -0.0175, 0.001), 0.009, 0.0028, "CABIN");
        label(m, p + Vec3::new(0.0, -0.0235, 0.001), 0.0065, 0.0028, text);
    }
    // Phone and microphone jacks.
    for (k, x) in [0.335f32, 0.352].iter().enumerate() {
        let p = Vec3::new(*x, -0.224, f);
        m.lathe(&CHROME, p, Vec3::Z, &[[0.0055, 0.0], [0.0055, 0.0015], [0.0032, 0.0022], [0.0026, 0.0005]], 16, false);
        m.disc(&BLACK, p + Vec3::Z * 0.0006, Vec3::Z, Vec3::Y, 0.0026, 10);
        label(m, p + Vec3::new(0.0, 0.0095, 0.001), 0.0055, 0.0026, ["MIC", "AUDIO"][k]);
    }
    // The low-voltage light under the engine gauges, legends for the left column.
    m.lathe(&CHROME, Vec3::new(-0.477, -0.117, f), Vec3::Z, &[[0.0058, 0.0], [0.0058, 0.0025], [0.0046, 0.0035]], 16, false);
    m.dome(&mt(mat::PLASTIC, 0.32, 0.025, 0.02), Vec3::new(-0.477, -0.117, f + 0.0032), Vec3::Z, 0.0045, 0.003, 14, 0.0);
    label(m, Vec3::new(-0.477, -0.128, f + 0.001), 0.011, 0.0026, "WARN");
    for &(x, y, w, h, text) in &[(-0.477f32, 0.1345f32, 0.011f32, 0.003f32, "SUCTION"), (-0.477, 0.0745, 0.008, 0.003, "FUEL"), (-0.507, 0.0155, 0.0075, 0.0028, "LEFT"), (-0.447, 0.0155, 0.0085, 0.0028, "RIGHT"), (-0.507, -0.0445, 0.0075, 0.0028, "OIL T"), (-0.447, -0.0445, 0.0075, 0.0028, "OIL P"), (-0.507, -0.1045, 0.0075, 0.0028, "TEMP"), (-0.447, -0.1045, 0.0075, 0.0028, "AMP")] {
        label(m, Vec3::new(x, y, f + 0.001), w, h, text);
    }
    // The auxiliary instrument space on the right panel: a blank cover.
    m.rbox(&PANEL_COL.pat(pat::PANEL), Vec3::new(0.33, 0.085, f + 0.0015), Vec3::new(0.036, 0.036, 0.0015), 0.006, Quat::IDENTITY);
    for (dx, dy) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        m.screw(&SCREW_BLACK, Vec3::new(0.33 + dx * 0.029, 0.085 + dy * 0.029, f + 0.003), Vec3::Z, 0.0024, dx * 3.0 + dy);
    }
    // Glovebox door and latch, hour meter.
    m.rbox(&PANEL_COL.pat(pat::PANEL), Vec3::new(0.39, -0.068, f + 0.003), Vec3::new(0.13, 0.045, 0.004), 0.003, Quat::IDENTITY);
    m.rbox(&CHROME, Vec3::new(0.39, -0.035, f + 0.008), Vec3::new(0.02, 0.004, 0.003), 0.002, Quat::IDENTITY);
    m.rbox(&BLACK, Vec3::new(0.45, 0.034, f + 0.002), Vec3::new(0.026, 0.01, 0.003), 0.002, Quat::IDENTITY);
    rect(m, &mt(mat::DISPLAY, 0.0, 0.0, 0.0).x(5.0), Vec3::new(0.45, 0.034, f + 0.0055), Vec3::X, Vec3::Y, 0.021, 0.0065);
    // Screws holding the panel's removable centre section.
    for (x, y) in [(-0.53f32, 0.135f32), (0.53, 0.135), (-0.53, -0.236), (0.53, -0.236), (-0.03, 0.158), (0.17, 0.158), (-0.03, -0.165), (0.17, -0.165)] {
        m.screw(&SCREW_BLACK, Vec3::new(x, y, f), Vec3::Z, 0.0028, x * 11.0 + y);
    }

    // The pedestal from the switch panel to the floor (POH 7-8): the rudder
    // trim wheel across its top, the elevator trim wheel down its left side
    // with the indicator beside it, the microphone on its hook, the cowl flap
    // lever low down; the fuel selector on the floor behind it.
    let ped = mt(mat::PLASTIC, 0.04, 0.041, 0.044).pat(pat::PANEL);
    m.rbox(&ped, PED_C, Vec3::new(0.072, 0.17, 0.05), 0.015, PED_ROT);
    let face = |x: f32, ly: f32, lz: f32| PED_C + PED_ROT * Vec3::new(x, ly, 0.05 + lz);
    let (fx, fy) = (Vec3::X, PED_ROT * Vec3::Y);
    // Elevator trim: the wheel's slot, its indicator and legends.
    m.rbox(&BLACK, face(TRIM_X, 0.0, 0.0), Vec3::new(0.012, 0.072, 0.004), 0.003, PED_ROT);
    rect(m, &mt(mat::GAUGE, 0.02, 0.02, 0.02).x(gauge::TRIM_SCALE), face(0.022, 0.0, 0.0012), fx, fy, 0.010, 0.055);
    label_on(m, face(0.0, 0.083, 0.0008), fx, fy, 0.016, 0.0032, "NOSE DN");
    label_on(m, face(0.0, -0.083, 0.0008), fx, fy, 0.016, 0.0032, "NOSE UP");
    label_on(m, face(0.05, 0.0, 0.0008), fx, fy, 0.014, 0.0028, "TAKEOFF");
    // Rudder trim (not simulated): a ribbed wheel lying across the top, its pointer and legends.
    m.rbox(&BLACK, face(0.0, 0.125, 0.0), Vec3::new(0.047, 0.0065, 0.004), 0.003, PED_ROT);
    fluted(m, &KNOB, face(0.0, 0.125, -0.024) - fy * 0.005, fy, &[[0.0, 0.0, 0.0], [0.038, 0.0, 0.0], [0.042, 0.002, 1.0], [0.042, 0.008, 1.0], [0.038, 0.010, 0.0], [0.0, 0.010, 0.0]], 120, &teeth(36.0, 0.045, 0.4));
    m.rbox(&PAINT_WHITE, face(0.0, 0.135, 0.0008), Vec3::new(0.0012, 0.004, 0.0006), 0.0004, PED_ROT);
    label_on(m, face(-0.035, 0.145, 0.0008), fx, fy, 0.011, 0.003, "LEFT");
    label_on(m, face(0.035, 0.145, 0.0008), fx, fy, 0.012, 0.003, "RIGHT");
    label_on(m, face(0.0, 0.106, 0.0008), fx, fy, 0.016, 0.003, "RUD TRIM");
    // The hand microphone on its hook: a cream body, black grille, the PTT on its side.
    let mic = face(0.045, -0.07, 0.014);
    m.rbox(&mt(mat::PLASTIC, 0.035, 0.035, 0.037), face(0.045, -0.025, 0.004), Vec3::new(0.006, 0.006, 0.004), 0.002, PED_ROT);
    m.rbox(&mt(mat::PLASTIC, 0.55, 0.53, 0.47), mic, Vec3::new(0.018, 0.036, 0.011), 0.009, PED_ROT);
    m.rbox(&BLACK.pat(pat::KNURL), mic + PED_ROT * Vec3::new(0.0, 0.006, 0.0105), Vec3::new(0.012, 0.016, 0.0015), 0.0012, PED_ROT);
    m.rbox(&BLACK, mic + PED_ROT * Vec3::new(-0.018, 0.004, 0.0), Vec3::new(0.002, 0.012, 0.005), 0.0015, PED_ROT);
    // A low floor console from the pedestal's foot back to the fuel selector.
    m.rbox(&ped, Vec3::new(0.0, FLOOR_Y + 0.011, -1.155), Vec3::new(0.068, 0.014, 0.11), 0.008, Quat::IDENTITY);
    let fs = FUEL_SEL;
    m.disc(&mt(mat::GAUGE, 0.02, 0.02, 0.02).x(gauge::FUEL_SEL), fs + Vec3::Y * 0.0055, Vec3::Y, Vec3::NEG_Z, 0.06, 32);
    m.lathe(&CHROME, fs, Vec3::Y, &[[0.062, 0.0], [0.062, 0.004], [0.06, 0.005]], 32, false);
    // (The fuel selector's handle is a moving piece, see `switches`.)
}

/// The black bezel round a row of `n` rocker switches centred on `c`.
fn rocker_bezel(m: &mut Mesh, c: Vec3, n: usize) {
    let w = ROCKER_DX * n as f32 * 0.5 + 0.0015;
    m.rbox(&BLACK, c + Vec3::Z * 0.0018, Vec3::new(w, 0.0135, 0.0018), 0.0015, Quat::IDENTITY);
    m.rbox(&mt(mat::PLASTIC, 0.008, 0.008, 0.009), c + Vec3::Z * 0.0037, Vec3::new(w - 0.0015, 0.012, 0.0004), 0.0004, Quat::IDENTITY);
}

/// A carpeted box rising from the floor over an outline in (z, x): a flat top
/// and the side walls whose edges are flagged (the rest stay open). Where it
/// reaches the lining it is trimmed to lean against it.
fn cover(m: &mut Mesh, mat: &Mat, outline: &[(f32, f32)], top: f32, walls: &[bool]) {
    let base = FLOOR_Y - 0.01;
    let at = |z: f32, x: f32, y: f32| Vec3::new(x.signum() * x.abs().min(inner_x(z, y) - 0.008), y, z);
    let mut ring = Vec::new();
    for k in 0..outline.len() {
        let (a, b) = (outline[k], outline[(k + 1) % outline.len()]);
        let rows: Vec<Vec<_>> = (0..=8)
            .map(|i| {
                let t = i as f32 / 8.0;
                let (z, x) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
                if i < 8 {
                    ring.push(at(z, x, top));
                }
                let (p, q) = (at(z, x, base), at(z, x, top));
                vec![(p, [z + x, p.y], 0.0), (q, [z + x, q.y], 0.0)]
            })
            .collect();
        if walls[k] {
            m.grid(mat, &rows, false, false);
        }
    }
    let c = ring.iter().copied().sum::<Vec3>() / ring.len() as f32;
    m.fan(mat, c, &ring, Vec3::Y);
}

// ---------------------------------------------------------------- seats

fn seats(m: &mut Mesh) {
    let up = UPHOLSTERY.pat(pat::SEAT);
    let side = mt(mat::FABRIC, 0.05, 0.052, 0.06).pat(pat::SEAT);
    for xs in [-0.27f32, 0.27] {
        m.rbox(&up, Vec3::new(xs, -0.36, -0.68), Vec3::new(0.19, 0.045, 0.22), 0.035, Quat::from_rotation_x(-0.06));
        for dx in [-0.205f32, 0.205] {
            m.rbox(&side, Vec3::new(xs + dx, -0.35, -0.66), Vec3::new(0.025, 0.06, 0.22), 0.022, Quat::from_rotation_x(-0.06));
        }
        let tilt = Quat::from_rotation_x(0.26);
        m.rbox(&up, Vec3::new(xs, 0.0, -0.34), Vec3::new(0.2, 0.3, 0.05), 0.04, tilt);
        m.rbox(&side, Vec3::new(xs, 0.0, -0.31), Vec3::new(0.215, 0.29, 0.035), 0.03, tilt);
        m.rbox(&up, Vec3::new(xs, 0.40, -0.21), Vec3::new(0.11, 0.07, 0.04), 0.035, tilt);
        for dx in [-0.07f32, 0.07] {
            // The twin adjustment rails bury into both cushions, so the
            // padded headrest cannot look detached from the seat back.
            m.tube(&CHROME, &[Vec3::new(xs + dx, 0.24, -0.285), Vec3::new(xs + dx, 0.34, -0.22)], &|_| 0.006, 8, true);
        }
        // Frame and adjuster under the cushion.
        for (dx, dz) in [(-0.15f32, -0.88f32), (0.15, -0.88), (-0.15, -0.46), (0.15, -0.46)] {
            m.tube(&ALU, &[Vec3::new(xs + dx, FLOOR_Y + 0.015, dz), Vec3::new(xs + dx, -0.40, dz + 0.02)], &|_| 0.011, 8, false);
        }
        m.tube(&ALU, &[Vec3::new(xs - 0.15, -0.41, -0.88), Vec3::new(xs + 0.15, -0.41, -0.88)], &|_| 0.01, 8, false);
        m.tube(&CHROME, &[Vec3::new(xs - 0.05, -0.43, -0.88), Vec3::new(xs - 0.05, -0.44, -0.93), Vec3::new(xs + 0.05, -0.44, -0.93), Vec3::new(xs + 0.05, -0.43, -0.88)], &|_| 0.0045, 6, false);
        // Lap belt halves lying on the cushion, and the shoulder harness stowed on the wall.
        let sx = xs.signum();
        strap(m, &STRAP, Vec3::new(xs - 0.21, -0.32, -0.50), Vec3::new(xs - 0.03, -0.312, -0.62), Vec3::Y, 0.045, 0.003);
        strap(m, &STRAP, Vec3::new(xs + 0.21, -0.32, -0.50), Vec3::new(xs + 0.04, -0.312, -0.60), Vec3::Y, 0.045, 0.003);
        m.rbox(&CHROME, Vec3::new(xs + 0.01, -0.307, -0.61), Vec3::new(0.03, 0.004, 0.022), 0.003, Quat::from_rotation_y(0.4));
        strap(m, &STRAP, Vec3::new(sx * 0.535, 0.56, -0.25), Vec3::new(sx * 0.52, -0.25, -0.43), Vec3::X, 0.045, 0.003);
        m.rbox(&CHROME, Vec3::new(sx * 0.522, -0.20, -0.42), Vec3::new(0.004, 0.025, 0.018), 0.003, Quat::IDENTITY);
    }
    // Rear bench.
    m.rbox(&up, Vec3::new(0.0, -0.37, 0.42), Vec3::new(0.46, 0.05, 0.22), 0.04, Quat::IDENTITY);
    m.rbox(&up, Vec3::new(0.0, 0.0, 0.72), Vec3::new(0.46, 0.30, 0.05), 0.045, Quat::from_rotation_x(0.2));
    m.rbox(&TRIM, Vec3::new(0.0, -0.48, 0.42), Vec3::new(0.47, 0.06, 0.2), 0.02, Quat::IDENTITY);
    for xs in [-0.24f32, 0.24] {
        strap(m, &STRAP, Vec3::new(xs - 0.18, -0.315, 0.58), Vec3::new(xs, -0.315, 0.42), Vec3::Y, 0.045, 0.003);
    }
}

// ---------------------------------------------------------------- compass, extinguisher

fn fittings(m: &mut Mesh) {
    let c = Vec3::new(0.0, 0.555, -0.965);
    m.rbox(&BLACK, c, Vec3::new(0.036, 0.03, 0.032), 0.012, Quat::IDENTITY);
    rect(m, &mt(mat::GAUGE, 0.02, 0.02, 0.02).x(gauge::COMPASS), c + Vec3::new(0.0, 0.0, 0.0322), Vec3::X, Vec3::Y, 0.026, 0.017);
    m.tube(&BLACK, &[c + Vec3::Y * 0.025, c + Vec3::new(0.0, 0.06, -0.01)], &|_| 0.006, 8, false);
    m.screw(&SCREW_BLACK, c + Vec3::new(0.026, -0.022, 0.0322), Vec3::Z, 0.0022, 1.0);
    m.screw(&SCREW_BLACK, c + Vec3::new(-0.026, -0.022, 0.0322), Vec3::Z, 0.0022, 2.0);
    // The emergency gear hand pump between the front seats (POH 7-11: the
    // handle is pulled forward, then pumped up and down; not simulated): a
    // grey pump body on the floor, its handle stowed aft along it.
    let hp = Vec3::new(0.0, FLOOR_Y, -0.70);
    m.rbox(&GREY, hp + Vec3::new(0.0, 0.03, 0.0), Vec3::new(0.035, 0.03, 0.06), 0.008, Quat::IDENTITY);
    m.lathe(&STEEL, hp + Vec3::new(0.0, 0.06, -0.035), Vec3::Y, &[[0.012, 0.0], [0.012, 0.012], [0.008, 0.016], [0.0, 0.016]], 14, false);
    m.tube(&CHROME, &[hp + Vec3::new(0.0, 0.074, -0.035), hp + Vec3::new(0.0, 0.074, 0.05), hp + Vec3::new(0.0, 0.07, 0.10)], &|_| 0.006, 10, true);
    m.tube(&mt(mat::PLASTIC, 0.03, 0.03, 0.032), &[hp + Vec3::new(-0.035, 0.07, 0.10), hp + Vec3::new(0.035, 0.07, 0.10)], &|_| 0.011, 14, true);
    // Fire extinguisher in its bracket between the front seats.
    let (a, e) = (Vec3::new(0.0, -0.535, -0.56), Vec3::new(0.0, -0.535, -0.28));
    m.tube(&mt(mat::PAINT, 0.45, 0.03, 0.02), &[a, e], &|t| if t < 0.05 || t > 0.95 { 0.03 } else { 0.034 }, 18, true);
    m.lathe(&BLACK, e, Vec3::Z, &[[0.02, 0.0], [0.015, 0.03], [0.008, 0.034]], 12, true);
    m.rbox(&BLACK, e + Vec3::new(0.0, 0.03, 0.025), Vec3::new(0.006, 0.006, 0.035), 0.003, Quat::from_rotation_x(-0.3));
    m.rbox(&mt(mat::PAINT, 0.7, 0.68, 0.6).pat(pat::PLACARD), a.lerp(e, 0.45) + Vec3::Y * 0.0342, Vec3::new(0.018, 0.0004, 0.05), 0.0002, Quat::IDENTITY);
    for t in [0.2f32, 0.8] {
        strap(m, &ALU, a.lerp(e, t) + Vec3::new(-0.04, -0.035, 0.0), a.lerp(e, t) + Vec3::new(0.04, -0.035, 0.0), Vec3::Y, 0.02, 0.002);
    }
}

// ---------------------------------------------------------------- odds and ends

/// Cabin fittings: an outside air thermometer, overhead console, and the
/// parking brake and cowl flap handles. Keep loose flight gear off the seats.
fn extras(m: &mut Mesh) {
    // Outside air thermometer: a dial on a stem through the top left of the windshield.
    let gp = Vec3::new(-0.36, fuse_top_y(-1.2, -0.36), -1.2);
    let n_in = Vec3::new(0.0, -0.89, 0.455).normalize();
    let face = (EYE - (gp + n_in * 0.03)).normalize();
    let c = gp + n_in * 0.03;
    let up = (Vec3::Y - face * face.y).normalize();
    m.tube(&CHROME, &[gp - n_in * 0.05, c - face * 0.006], &|_| 0.0035, 8, true);
    m.lathe(&CHROME, gp, n_in, &[[0.009, -0.002], [0.009, 0.004], [0.0, 0.004]], 14, false);
    m.lathe(&BLACK, c - face * 0.012, face, &[[0.004, 0.0], [0.025, 0.002], [0.026, 0.011], [0.0255, 0.0125], [0.022, 0.013]], 28, false);
    m.disc(&mt(mat::GAUGE, 0.02, 0.02, 0.02).x(gauge::OAT), c + face * 0.0005, face, up, 0.0215, 32);

    // Overhead console: speaker grille, map light, two switches, a placard.
    let (z0, z1) = (-0.88f32, -0.60f32);
    let top = inner(-0.75).top;
    let con = mt(mat::PLASTIC, 0.28, 0.27, 0.255).pat(pat::PANEL);
    m.rbox(&con, Vec3::new(0.0, top - 0.012, (z0 + z1) * 0.5), Vec3::new(0.085, 0.016, (z1 - z0) * 0.5), 0.008, Quat::IDENTITY);
    let fy = top - 0.0285;
    for i in 0..7 {
        for j in 0..5 {
            let p = Vec3::new(-0.045 + j as f32 * 0.0125 + (i % 2) as f32 * 0.006, fy, -0.70 + i as f32 * 0.011);
            m.disc(&BLACK, p, Vec3::NEG_Y, Vec3::Z, 0.0035, 8);
        }
    }
    m.lathe(&mt(mat::PLASTIC, 0.6, 0.6, 0.57), Vec3::new(0.045, fy, -0.82), Vec3::NEG_Y, &[[0.016, 0.0], [0.016, 0.004], [0.012, 0.008], [0.0, 0.009]], 18, true);
    m.lathe(&CHROME, Vec3::new(0.045, fy - 0.009, -0.82), Vec3::NEG_Y, &[[0.006, 0.0], [0.006, 0.004], [0.0, 0.005]], 10, true);
    for (k, x) in [-0.055f32, -0.03].iter().enumerate() {
        let p = Vec3::new(*x, fy, -0.82);
        m.lathe(&CHROME, p, Vec3::NEG_Y, &[[0.006, 0.0], [0.006, 0.002], [0.004, 0.003], [0.0, 0.003]], 12, false);
        let lean = if k == 0 { 0.35 } else { -0.35 };
        let d = Quat::from_rotation_x(lean) * Vec3::NEG_Y;
        m.tube(&CHROME, &[p, p + d * 0.014], &|t| 0.0022 - 0.0007 * t, 8, true);
    }
    m.rbox(&PAINT_WHITE.pat(pat::PLACARD), Vec3::new(-0.0425, fy - 0.0002, -0.795), Vec3::new(0.022, 0.0003, 0.006), 0.0002, Quat::IDENTITY);

    // The parking brake handle (a piece: see `switches`) comes out of a
    // bracket under the panel's lower edge.
    let pb = PARK_BRAKE;
    m.rbox(&BLACK, pb + Vec3::new(0.0, 0.006, -0.012), Vec3::new(0.014, 0.008, 0.012), 0.003, Quat::IDENTITY);
    m.lathe(&STEEL, pb, Vec3::Z, &[[0.0075, 0.0], [0.0075, 0.003], [0.0045, 0.0045]], 6, false);

    let cf = Vec3::new(0.0,-0.53,PANEL_Z+0.01);
    m.rbox(&BLACK,cf,Vec3::new(0.008,0.035,0.003),0.002,Quat::from_rotation_x(0.12));
    label(m,cf+Vec3::new(0.035,0.0,0.006),0.022,0.007,"COWL FLAPS");

}

// ---------------------------------------------------------------- controls

/// The control wheel's hub moulding and horns: grained black plastic, the
/// horns smoother where the hands go.
const WHEEL_SHELL: Mat = mt(mat::PLASTIC, 0.026, 0.026, 0.028);
const WHEEL_GRIP: Mat = mt(mat::PAINT, 0.022, 0.022, 0.024);
/// The rudder pedals: black-painted castings with raised treads.
const PEDAL: Mat = mt(mat::SATIN, 0.028, 0.028, 0.03);
const TREAD: Mat = mt(mat::SATIN, 0.07, 0.07, 0.072);
/// Push-pull control knobs: the throttle smooth black, the propeller blue
/// and crenellated, the mixture red with raised points round its rim
/// (POH 7-18: "red knob with raised points around the circumference").
const THROTTLE_KNOB: Mat = mt(mat::PAINT, 0.016, 0.016, 0.018);
const PROP_KNOB: Mat = mt(mat::PAINT, 0.02, 0.065, 0.30);
const MIXTURE_KNOB: Mat = mt(mat::PAINT, 0.36, 0.022, 0.018);
const ROCKER_WHITE: Mat = mt(mat::PLASTIC, 0.62, 0.62, 0.58);
const MASTER_RED: Mat = mt(mat::PLASTIC, 0.40, 0.025, 0.02);

/// The pedestal: centre, and its lean (the top further aft than the foot).
const PED_C: Vec3 = Vec3::new(0.0, -0.40, PANEL_Z - 0.03);
const PED_ROT: Quat = Quat::from_xyzw(0.059964, 0.0, 0.0, 0.9982); // about X by 0.12 rad
/// The elevator trim wheel's centre line across the pedestal.
const TRIM_X: f32 = -0.026;
/// The fuel selector on the floor.
const FUEL_SEL: Vec3 = Vec3::new(0.0, FLOOR_Y + 0.004, -0.98);

/// The 1970s-80s Cessna control wheel, as on the 172RG of Figure 7-2 and
/// the PT-OMF photograph: a round steel column from the panel into the top
/// of a wide hub moulding with a sunk name plate (left plain here: the real
/// one carries the maker's emblem), and two horns that leave the hub low,
/// run outboard and turn up into grips taller than the hub, their tops
/// rounded and leaning in a little. Sizes are estimates from the photograph
/// against the 3 1/8 in instruments: about 0.33 m across the horns, the hub
/// 0.17 m wide. The pilot's wheel carries the optional push-to-talk and
/// electric trim switches on its left horn and the map light under the hub.
fn wheel(b: &mut Builder, xs: f32) {
    let mut y = Mesh::default();
    let c = Vec3::new(xs, YOKE_Y, -1.06);
    let hc = c + HUB;
    let tilt = Quat::from_rotation_x(-0.12);
    // The column, from just behind the panel face into the hub, with its clamp.
    y.tube(&CHROME, &[Vec3::new(xs, YOKE_Y, PANEL_Z - 0.014), c + Vec3::Z * 0.004], &|_| 0.0125, 20, false);
    y.lathe(&BLACK, c - Vec3::Z * 0.034, Vec3::Z, &[[0.0124, 0.0], [0.0165, 0.002], [0.0165, 0.012], [0.0124, 0.014]], 22, true);
    // The hub: a moulded cover, its front face framed by a raised lip.
    y.rbox(&WHEEL_SHELL, hc, Vec3::new(0.083, 0.041, 0.033), 0.016, tilt);
    y.rbox(&WHEEL_SHELL, hc + tilt * Vec3::new(0.0, 0.0, 0.0035), Vec3::new(0.077, 0.035, 0.0325), 0.012, tilt);
    let on = |p: Vec3| hc + tilt * p;
    // The name plate in its recess, low on the right of the face.
    y.rbox(&BLACK, on(Vec3::new(0.030, -0.020, 0.0352)), Vec3::new(0.034, 0.009, 0.0012), 0.0012, tilt);
    y.rbox(&mt(mat::ALU, 0.60, 0.59, 0.55), on(Vec3::new(0.030, -0.020, 0.0362)), Vec3::new(0.031, 0.0068, 0.0007), 0.0006, tilt);
    // The horns: an elliptical section, deeper fore and aft than across.
    let horn: [(f32, f32, f32); 11] = [(0.050, -0.020, -0.004), (0.078, -0.031, 0.0), (0.104, -0.036, 0.004), (0.126, -0.033, 0.007), (0.142, -0.022, 0.009), (0.151, -0.004, 0.010), (0.154, 0.022, 0.009), (0.154, 0.050, 0.008), (0.152, 0.076, 0.005), (0.148, 0.096, 0.001), (0.143, 0.108, -0.003)];
    for sx in [-1.0f32, 1.0] {
        let pts: Vec<Vec3> = horn.iter().map(|&(x, yy, z)| hc + Vec3::new(sx * x, yy, z)).collect();
        let r = |t: f32| {
            let (g, e) = (smoothstep(0.25, 0.5, t), smoothstep(0.85, 1.0, t));
            (0.0145 + 0.0015 * g - 0.0025 * e, 0.0150 - 0.0018 * g + 0.0003 * e)
        };
        sweep(&mut y, &WHEEL_SHELL, &pts[..5], Vec3::Z, &|t| r(t * 0.4), &|_| 0.0, 20);
        sweep(&mut y, &WHEEL_GRIP, &pts[4..], Vec3::Z, &|t| r(0.4 + t * 0.6), &|_| 0.0, 20);
        y.dome(&WHEEL_GRIP, pts[10], (pts[10] - pts[9]).normalize(), 0.0135, 0.010, 20, 0.0);
    }
    let piece_trim = if xs < 0.0 {
        // Push-to-talk on top of the left horn, under the thumb.
        let p = hc + Vec3::new(-0.149, 0.094, 0.012);
        let n = Vec3::new(0.25, 0.35, 0.9).normalize();
        y.lathe(&BLACK, p, n, &[[0.0062, -0.004], [0.0062, 0.0045], [0.0052, 0.0056], [0.0, 0.0056]], 16, false);
        y.dome(&mt(mat::PLASTIC, 0.30, 0.03, 0.025), p + n * 0.0056, n, 0.0042, 0.0024, 14, 0.0);
        // Electric trim: a split rocker on the horn's aft face (both halves together trim).
        let q = hc + Vec3::new(-0.153, 0.058, 0.0245);
        y.rbox(&BLACK, q, Vec3::new(0.0066, 0.0115, 0.003), 0.002, Quat::IDENTITY);
        for dx in [-0.0029f32, 0.0029] {
            y.rbox(&mt(mat::PLASTIC, 0.075, 0.075, 0.08), q + Vec3::new(dx, 0.0, 0.0034), Vec3::new(0.0022, 0.0088, 0.0022), 0.0012, Quat::IDENTITY);
        }
        // The map light under the hub: its lens facing down, the knurled dimmer at the back.
        let ml = hc + Vec3::new(0.012, -0.046, 0.004);
        y.rbox(&BLACK, ml, Vec3::new(0.024, 0.007, 0.018), 0.004, Quat::IDENTITY);
        y.disc(&mt(mat::PLASTIC, 0.55, 0.52, 0.42), ml - Vec3::Y * 0.0072, Vec3::NEG_Y, Vec3::Z, 0.009, 16);
        fluted(&mut y, &BLACK, ml + Vec3::new(0.012, 0.0, 0.018), Vec3::Z, &[[0.0065, 0.0, 0.0], [0.0068, 0.0006, 1.0], [0.0068, 0.0072, 1.0], [0.006, 0.0085, 0.0], [0.0, 0.0086, 0.0]], 48, &teeth(24.0, 0.07, 0.4));
        Some(q - c)
    } else {
        None
    };
    let piece = b.add("yoke", G_FUSE, y, Anim::turn_slide(Drive::new(Input::Roll, -0.6), Drive::new(Input::Pitch, 0.06), Vec3::Z), c, Vec3::Z, None);
    if let Some(at) = piece_trim {
        b.pieces[piece].hotspot = Some(Hotspot::wheel(at, 0.010, "trim_down", "trim_up"));
    }
    // The column's boss where it comes through the panel, its bushing.
    let mut col = Mesh::default();
    let at = Vec3::new(xs, YOKE_Y, PANEL_Z);
    col.lathe(&BLACK, at, Vec3::Z, &[[0.0195, 0.0], [0.0195, 0.0025], [0.017, 0.0055], [0.0145, 0.0062], [0.0132, 0.0045]], 28, false);
    col.lathe(&mt(mat::PLASTIC, 0.06, 0.06, 0.062), at, Vec3::Z, &[[0.0132, 0.0045], [0.0128, 0.001]], 28, false);
    b.fixed("yoke collar", G_FUSE, col);
}

/// A Cessna rudder pedal: a black casting wider at the toe than at the heel,
/// raised treads across it, hanging on its arm from the rudder bar; the whole
/// pedal tips forward for the toe brake.
fn pedal(b: &mut Builder, x: f32, side: f32) {
    let mut p = Mesh::default();
    let pv = Vec3::new(x, -0.27, -1.36);
    let pc = Vec3::new(x, -0.47, -1.15);
    let tilt = Quat::from_rotation_x(-0.45);
    let (fx, fy, fz) = (tilt * Vec3::X, tilt * Vec3::Y, tilt * Vec3::Z);
    // The arm from the rudder bar, bent to come in behind the pedal.
    p.tube(&GREY, &[pv, pv.lerp(pc, 0.6) + Vec3::new(0.0, 0.0, -0.025), pc - fz * 0.002 + fy * 0.03], &|_| 0.0085, 10, true);
    p.lathe(&STEEL, pv - Vec3::X * 0.014, Vec3::X, &[[0.012, 0.0], [0.012, 0.028], [0.0, 0.028]], 14, false);
    // The casting: a chamfered trapezoid.
    let outline: Vec<Vec2> = [(-0.026, -0.064), (0.026, -0.064), (0.031, -0.059), (0.037, 0.052), (0.033, 0.062), (0.026, 0.066), (-0.026, 0.066), (-0.033, 0.062), (-0.037, 0.052), (-0.031, -0.059)].iter().map(|&(a, b)| Vec2::new(a, b)).collect();
    p.slab(&PEDAL, &outline, &[], pc + fz * 0.010, fx, fy, 0.009);
    // A rim round the edge and treads across, worn lighter on their tops.
    for k in 0..8 {
        let v = -0.052 + k as f32 * 0.0148;
        let w = 0.027 + 0.008 * (v + 0.064) / 0.12;
        p.rbox(&TREAD, pc + fz * 0.0112 + fy * v, Vec3::new(w, 0.0024, 0.0016), 0.0011, tilt);
    }
    p.rbox(&PEDAL, pc + fz * 0.0108 + fy * 0.061, Vec3::new(0.03, 0.004, 0.0022), 0.0018, tilt);
    p.rbox(&PEDAL, pc + fz * 0.0108 - fy * 0.061, Vec3::new(0.024, 0.0035, 0.0022), 0.0016, tilt);
    // The toe brake's master cylinder rod from the top of the pedal.
    p.tube(&CHROME, &[pc + fy * 0.05 - fz * 0.004, pc + Vec3::new(0.0, 0.10, -0.08)], &|_| 0.0045, 8, true);
    p.lathe(&GREY, pc + Vec3::new(0.0, 0.10, -0.08), (pc + Vec3::new(0.0, 0.10, -0.08) - (pc + fy * 0.05)).normalize(), &[[0.009, 0.0], [0.009, 0.05], [0.0, 0.05]], 12, false);
    b.add("pedal", G_FUSE, p, Anim::hinge2(Drive::new(Input::Yaw, side * 0.2), Drive::new(Input::Brake(side), 0.14)), pv, Vec3::X, None);
}

/// A push-pull knob whose rim is shaped (`edge`, see `fluted`) on a chrome
/// shaft that runs back through the panel.
fn push_pull(m: &mut Mesh, mm: &Mat, at: Vec3, prof: &[[f32; 3]], segs: usize, edge: &dyn Fn(f32) -> f32) {
    m.tube(&CHROME, &[at - Vec3::Z * 0.09, at + Vec3::Z * 0.021], &|_| 0.0034, 12, false);
    fluted(m, mm, at + Vec3::Z * 0.02, Vec3::Z, prof, segs, edge);
}

fn controls(b: &mut Builder) {
    for xs in [-0.27f32, 0.27] {
        wheel(b, xs);
        for dx in [-0.085f32, 0.085] {
            pedal(b, xs + dx, dx.signum());
        }
    }
    // Throttle: a large smooth black knob, a groove round its waist and a
    // turned aluminium face; pushed in to open.
    let mut t = Mesh::default();
    let tp = Vec3::new(0.0, -0.195, PANEL_Z);
    push_pull(&mut t, &THROTTLE_KNOB, tp, &[[0.0035, 0.0, 0.0], [0.009, 0.002, 0.0], [0.0158, 0.0058, 0.0], [0.0172, 0.0085, 0.0], [0.0175, 0.012, 0.0], [0.0166, 0.0132, 0.0], [0.0166, 0.0148, 0.0], [0.0177, 0.0162, 0.0], [0.0177, 0.0225, 0.0], [0.0168, 0.0255, 0.0], [0.0145, 0.0272, 0.0], [0.0118, 0.0276, 0.0]], 40, &|_| 1.0);
    t.lathe(&mt(mat::ALU, 0.66, 0.66, 0.64), tp + Vec3::Z * 0.0476, Vec3::Z, &[[0.0118, -0.0004], [0.0112, 0.0002], [0.0, 0.0005]], 32, true);
    b.add("throttle", G_FUSE, t, Anim::slide(Drive::new(Input::Throttle, -0.06).offset(0.06), Vec3::Z), Vec3::ZERO, Vec3::Z, None);
    // Gear lever: a short arm out of its slot with a knob shaped like a
    // wheel and tyre; pulled out of a detent, then moved up or down.
    let mut g = Mesh::default();
    let gp = GEAR_PIVOT;
    g.tube(&CHROME, &[gp - Vec3::Z * 0.004, gp + Vec3::Z * 0.044], &|t| 0.0036 + 0.0008 * t, 10, false);
    let kc = gp + Vec3::Z * 0.05;
    // The tyre: a rounded crown with two tread grooves, sidewalls down to the hub.
    let tyre: Vec<[f32; 2]> = vec![[0.0072, -0.0068], [0.0108, -0.0068], [0.0128, -0.0058], [0.0136, -0.0040], [0.0136, -0.0026], [0.0129, -0.0021], [0.0129, -0.0011], [0.0137, -0.0006], [0.0137, 0.0006], [0.0129, 0.0011], [0.0129, 0.0021], [0.0136, 0.0026], [0.0136, 0.0040], [0.0128, 0.0058], [0.0108, 0.0068], [0.0072, 0.0068]];
    g.lathe(&mt(mat::RUBBER, 0.02, 0.02, 0.022), kc, Vec3::X, &tyre, 40, false);
    for s in [-1.0f32, 1.0] {
        g.lathe(&CHROME, kc + Vec3::X * (s * 0.0068), Vec3::X * s, &[[0.0072, 0.0], [0.0066, 0.0008], [0.0035, 0.0012], [0.0025, 0.0018], [0.0, 0.0018]], 24, true);
    }
    b.add("gear handle", G_FUSE, g, Anim::hinge(Drive::new(Input::GearHandle, 0.45)), gp, Vec3::X, None);
    // Flap lever: an arm with a little wing on its end, airfoil in section
    // (its leading edge toward the pilot), reaching out to the right.
    let mut fl = Mesh::default();
    let fp = Vec3::new(0.15, -0.195, PANEL_Z - 0.01);
    fl.tube(&CHROME, &[fp, fp + Vec3::Z * 0.036], &|_| 0.003, 10, false);
    let (chord, th) = (0.026f32, 0.30f32);
    let half = |x: f32| 5.0 * th * chord * (0.2969 * x.sqrt() - 0.126 * x - 0.3516 * x * x + 0.2843 * x.powi(3) - 0.1036 * x.powi(4));
    let n = 14;
    let mut foil: Vec<Vec2> = Vec::new();
    for k in 0..=n {
        let x = 1.0 - (k as f32 / n as f32 * PI).cos() * 0.5 - 0.5; // 0 at the leading edge
        foil.push(Vec2::new(-chord * x, half(x) + 0.0009));
    }
    for k in (1..n).rev() {
        let x = 1.0 - (k as f32 / n as f32 * PI).cos() * 0.5 - 0.5;
        foil.push(Vec2::new(-chord * x, -half(x) * 0.8 + 0.0009));
    }
    foil.reverse();
    // (the outline in (z, y) about the arm's end: z = the leading edge.)
    fl.slab(&mt(mat::PLASTIC, 0.62, 0.62, 0.6), &foil, &[], fp + Vec3::new(-0.004, 0.0, 0.058), Vec3::Z, Vec3::Y, 0.036);
    b.add("flap lever", G_FUSE, fl, Anim::hinge(Drive::new(Input::FlapLever, 0.7).offset(-0.35)), fp, Vec3::X, None);
    // Elevator trim wheel: down the left side of the pedestal, ribbed for
    // the thumb all round its rim; rolled forward for nose down.
    let mut w = Mesh::default();
    let wc = PED_C + PED_ROT * Vec3::new(TRIM_X, 0.0, 0.05 - 0.033);
    fluted(&mut w, &KNOB, wc - Vec3::X * 0.008, Vec3::X, &[[0.0, 0.0, 0.0], [0.055, 0.0, 0.0], [0.0595, 0.0018, 1.0], [0.0595, 0.0142, 1.0], [0.055, 0.016, 0.0], [0.0, 0.016, 0.0]], 176, &teeth(44.0, 0.05, 0.45));
    b.add("trim wheel", G_FUSE, w, Anim::hinge(Drive::new(Input::Trim, 9.0)), wc, Vec3::X, None);
}

// ---------------------------------------------------------------- switches

/// The column's height where it comes out of the panel, the hub's centre from the column's end.
const YOKE_Y: f32 = -0.072;
const HUB: Vec3 = Vec3::new(0.0, -0.032, 0.014);
/// The switch row along the bottom panel: its height, the auxiliary fuel
/// pump's rocker, the white rockers (two of which move).
const SW_Y: f32 = -0.188;
const AUX_PUMP_X: f32 = -0.527;
const ROCKER_X0: f32 = -0.262;
const ROCKER_DX: f32 = 0.0175;
const ROCKERS: [&str; 6] = ["BCN", "LAND", "TAXI", "NAV", "STROBE", "PITOT HT"];
const LANDING_ROCKER: usize = 1;
const PITOT_ROCKER: usize = 5;
/// Where the ignition key, the battery master rocker, the carburettor
/// heat and mixture knobs and the parking brake handle are (body frame);
/// their hotspots are there too.
const KEY: Vec3 = Vec3::new(-0.448, -0.214, PANEL_Z + 0.0005);
const MASTER: Vec3 = Vec3::new(-0.4985, SW_Y, PANEL_Z + 0.0065);
const CARB: Vec3 = Vec3::new(-0.055, -0.195, PANEL_Z);
const MIXTURE: Vec3 = Vec3::new(0.094, -0.195, PANEL_Z);
const PARK_BRAKE: Vec3 = Vec3::new(-0.40, -0.262, PANEL_Z + 0.01);

/// A rocker switch's paddle, its top pressed in when `on` (a piece of its own).
fn rocker(mm: &Mat, at: Vec3, hx: f32) -> Mesh {
    let mut r = Mesh::default();
    r.rbox(mm, at, Vec3::new(hx, 0.0105, 0.004), 0.002, Quat::IDENTITY);
    // The paddle's dished face: a darker groove across its middle.
    r.rbox(&mt(mat::PLASTIC, mm.col.x * 0.6, mm.col.y * 0.6, mm.col.z * 0.6), at + Vec3::Z * 0.0036, Vec3::new(hx * 0.85, 0.0007, 0.0006), 0.0003, Quat::IDENTITY);
    r
}

/// The switches and knobs that show what they are set to, worked by the
/// keys and by the mouse (`HOTSPOTS`).
fn switches(b: &mut Builder) {
    // The key: steel blade into the lock, a flat black head standing out of
    // it, built at OFF (turned 60° left); it turns clockwise through R and L
    // to BOTH, and on to START while the starter runs.
    let mut k = Mesh::default();
    let at_off = Quat::from_rotation_z(60f32.to_radians());
    k.rbox(&mt(mat::STEEL, 0.62, 0.58, 0.42), KEY + Vec3::Z * 0.0075, Vec3::new(0.0011, 0.0042, 0.0055), 0.0006, at_off);
    k.rbox(&mt(mat::STEEL, 0.62, 0.58, 0.42), KEY + Vec3::Z * 0.0135, Vec3::new(0.0014, 0.0068, 0.0012), 0.0006, at_off);
    k.rbox(&mt(mat::PLASTIC, 0.03, 0.03, 0.032), KEY + Vec3::Z * 0.0225, Vec3::new(0.0028, 0.0118, 0.0088), 0.0026, at_off);
    k.rbox(&mt(mat::PLASTIC, 0.05, 0.05, 0.052), KEY + Vec3::Z * 0.0225, Vec3::new(0.0030, 0.0082, 0.0052), 0.0014, at_off);
    b.add("ignition key", G_FUSE, k, Anim::hinge(Drive::new(Input::Ignition, -FRAC_PI_2)), KEY, Vec3::Z, None);
    // The split red master: ALT on the left, BAT on the right; the
    // simulator has one master, so the two halves move together.
    let (alt, bat) = (MASTER - Vec3::X * 0.0063, MASTER + Vec3::X * 0.0063);
    b.add("master switch", G_FUSE, rocker(&MASTER_RED, bat, 0.0057), Anim::hinge(Drive::new(Input::Master, -0.36).offset(0.18)), bat - Vec3::Z * 0.004, Vec3::X, None);
    b.add("alternator switch", G_FUSE, rocker(&MASTER_RED, alt, 0.0057), Anim::hinge(Drive::new(Input::Master, -0.36).offset(0.18)), alt - Vec3::Z * 0.004, Vec3::X, None);
    // The panel light dimmer, turned clockwise from OFF to bright (the
    // simulator's panel lights are on or off), with the line on its face.
    let mut k = Mesh::default();
    let p = PANEL_DIMMER;
    k.lathe(&KNOB, p, Vec3::Z, &[[0.0075, 0.0], [0.0075, 0.006], [0.0068, 0.0075], [0.0, 0.0078]], 18, false);
    k.disc(&ALU, p + Vec3::Z * 0.0079, Vec3::Z, Vec3::Y, 0.0042, 14);
    k.rbox(&PAINT_WHITE, p + Vec3::new(0.0, 0.0058, 0.0072), Vec3::new(0.0006, 0.0016, 0.0005), 0.0002, Quat::IDENTITY);
    let i = b.add("panel light dimmer", G_FUSE, k, Anim::hinge(Drive::new(Input::PanelLights, -2.2)), p, Vec3::Z, None);
    b.pieces[i].hotspot = Some(Hotspot::click(Vec3::Z * 0.007, 0.0085, "panel_lights"));
    // The dome light's slide-toggle, in its block beside the lens: a small
    // black lever, forward for on.
    let mut t = Mesh::default();
    let sw = dome_light() + Vec3::new(0.056, -0.008, 0.0);
    t.rbox(&BLACK, sw + Vec3::new(0.0, -0.005, 0.0), Vec3::new(0.0025, 0.006, 0.002), 0.001, Quat::IDENTITY);
    let i = b.add("dome light switch", G_FUSE, t, Anim::hinge(Drive::new(Input::DomeLight, -0.7).offset(0.35)), sw, Vec3::X, None);
    b.pieces[i].hotspot = Some(Hotspot::click(Vec3::new(0.0, -0.009, 0.0), 0.011, "dome_light"));
    for (i, name, input) in [(LANDING_ROCKER, "landing light switch", Input::LandingLights), (PITOT_ROCKER, "pitot heat switch", Input::PitotHeat)] {
        let at = Vec3::new(ROCKER_X0 + i as f32 * ROCKER_DX, SW_Y, PANEL_Z + 0.0065);
        b.add(name, G_FUSE, rocker(&ROCKER_WHITE, at, 0.0058), Anim::hinge(Drive::new(input, -0.36).offset(0.18)), at - Vec3::Z * 0.004, Vec3::X, None);
    }
    // The fuel selector's handle: a tapered black pointer with a grip ridge
    // and a white line down it, over the placard.
    let mut fuel = Mesh::default();
    let fs = FUEL_SEL;
    let ptr: Vec<Vec2> = [(-0.011, 0.028), (-0.0125, 0.012), (-0.009, -0.035), (-0.003, -0.052), (0.003, -0.052), (0.009, -0.035), (0.0125, 0.012), (0.011, 0.028), (0.0, 0.032)].iter().map(|&(a, b)| Vec2::new(a, b)).collect();
    // (outline in (x, -z): the pointer forward, the grip aft)
    fuel.slab(&mt(mat::PAINT, 0.03, 0.03, 0.032), &ptr, &[], fs + Vec3::Y * 0.016, Vec3::X, Vec3::NEG_Z, 0.010);
    fuel.rbox(&mt(mat::PAINT, 0.03, 0.03, 0.032), fs + Vec3::new(0.0, 0.0215, 0.004), Vec3::new(0.0035, 0.0065, 0.024), 0.003, Quat::IDENTITY);
    fuel.rbox(&PAINT_WHITE, fs + Vec3::new(0.0, 0.0163, -0.036), Vec3::new(0.0012, 0.0004, 0.013), 0.0003, Quat::IDENTITY);
    fuel.lathe(&CHROME, fs, Vec3::Y, &[[0.007, 0.004], [0.007, 0.008], [0.0, 0.0085]], 14, false);
    b.add("fuel selector", G_FUSE, fuel, Anim::hinge(Drive::new(Input::FuelValve, -FRAC_PI_2)), fs, Vec3::Y, None);
    // The propeller control: blue, crenellated all round.
    let mut prop = Mesh::default();
    let pp = Vec3::new(0.048, -0.195, PANEL_Z);
    push_pull(&mut prop, &PROP_KNOB, pp, &[[0.0034, 0.0, 0.0], [0.0085, 0.0025, 0.2], [0.0142, 0.0055, 1.0], [0.0147, 0.0075, 1.0], [0.0147, 0.0185, 1.0], [0.0138, 0.0215, 0.8], [0.0118, 0.0232, 0.0], [0.0, 0.0236, 0.0]], 120, &teeth(10.0, 0.16, 0.25));
    b.add("prop control", G_FUSE, prop, Anim::slide(Drive::new(Input::PropControl, -0.05).offset(0.05), Vec3::Z), pp, Vec3::Z, None);
    // Cowl flaps: a lever in a gated slot low on the pedestal.
    let mut cowl = Mesh::default();
    let rot = PED_ROT;
    let cf = Vec3::new(0.0, -0.53, PANEL_Z + 0.01);
    cowl.tube(&CHROME, &[cf, cf + Vec3::new(0.0, 0.01, 0.04)], &|_| 0.003, 8, false);
    cowl.rbox(&mt(mat::PLASTIC, 0.03, 0.03, 0.03), cf + Vec3::new(0.0, 0.012, 0.045), Vec3::new(0.018, 0.006, 0.01), 0.004, rot);
    b.add("cowl flap lever", G_FUSE, cowl, Anim::slide(Drive::new(Input::CowlFlaps, 0.035), Vec3::Z), cf, Vec3::Z, None);
    // The mixture: red, ribbed round the rim, the lock button in its end.
    let mut x = Mesh::default();
    push_pull(&mut x, &MIXTURE_KNOB, MIXTURE, &[[0.0034, 0.0, 0.0], [0.0085, 0.0025, 0.2], [0.0142, 0.0055, 1.0], [0.0147, 0.0075, 1.0], [0.0147, 0.0185, 1.0], [0.0138, 0.0215, 0.6], [0.0112, 0.0232, 0.0], [0.0062, 0.0234, 0.0]], 144, &teeth(24.0, 0.07, 0.5));
    x.lathe(&CHROME, MIXTURE + Vec3::Z * 0.0434, Vec3::Z, &[[0.0062, -0.0002], [0.0058, 0.0016], [0.0045, 0.0022], [0.0, 0.0023]], 20, true);
    b.add("mixture knob", G_FUSE, x, Anim::slide(Drive::new(Input::Mixture, -0.05).offset(0.05), Vec3::Z), MIXTURE, Vec3::Z, None);
    // Carburettor heat: a plain black knob with an aluminium face, pulled out for heat.
    let mut ch = Mesh::default();
    push_pull(&mut ch, &THROTTLE_KNOB, CARB, &[[0.0034, 0.0, 0.0], [0.008, 0.002, 0.0], [0.0122, 0.0055, 0.0], [0.0126, 0.0085, 0.0], [0.0126, 0.0175, 0.0], [0.0116, 0.0195, 0.0], [0.0085, 0.0202, 0.0]], 32, &|_| 1.0);
    ch.lathe(&mt(mat::ALU, 0.66, 0.66, 0.64), CARB + Vec3::Z * 0.0402, Vec3::Z, &[[0.0085, -0.0004], [0.008, 0.0002], [0.0, 0.0004]], 24, true);
    b.add("carb heat knob", G_FUSE, ch, Anim::slide(Drive::new(Input::CarbHeat, 0.035), Vec3::Z), CARB, Vec3::Z, None);
    // The parking brake: a broad, flat aluminium handle under the panel in
    // front of the pilot, pulled out (and turned) to set.
    let mut p = Mesh::default();
    let pb = PARK_BRAKE;
    p.tube(&CHROME, &[pb - Vec3::Z * 0.04, pb + Vec3::Z * 0.018], &|_| 0.0035, 10, false);
    p.rbox(&ALU, pb + Vec3::new(0.0, 0.0, 0.026), Vec3::new(0.042, 0.0045, 0.013), 0.004, Quat::from_rotation_x(-0.08));
    p.rbox(&ALU, pb + Vec3::new(0.0, 0.0012, 0.0115), Vec3::new(0.0085, 0.0045, 0.006), 0.003, Quat::IDENTITY);
    label_on(&mut p, pb + Vec3::new(0.0, 0.0047, 0.027), Vec3::X, Vec3::NEG_Z, 0.022, 0.0042, "PARK BRAKE");
    b.add("parking brake", G_FUSE, p, Anim::slide(Drive::new(Input::ParkingBrake, 0.04), Vec3::Z), PARK_BRAKE, Vec3::Z, None);
}

#[cfg(test)]
pub const MOUSE_ACTIONS: &[&str] = &["prop_up", "prop_down", "cowl_open", "cowl_close", "brake_left", "brake_right", "nav_next", "nav_prev", "adf_next", "adf_prev", "landing_lights", "fuel_valve", "fuel_next", "fuel_prev",
    // (an airliner's or business jet's autoflight panel: the G650's Guidance Panel)
    "ap_vs", "ap_vs_up", "ap_vs_down", "ap_at", "ap_spd_up", "ap_spd_down",
    // (a twin jet's L and R fuel control and battery switches: the G650's)
    "fuel_control_l", "fuel_control_r", "battery_l", "battery_r",
    // (the A350's ENG MASTER 1/2 levers, BAT 1/2 pushbuttons and ENG MODE selector: the same pairs and the starter)
    "eng_master_1", "eng_master_2", "bat_1", "bat_2", "eng_mode",
    // (the A350's EFIS range selector)
    "nd_range_up", "nd_range_down",
    // (a yoke's AP DISC button, the G650's; the A350's sidestick take-over and A/THR instinctive disconnect pushbuttons)
    "ap_disc", "athr_disc",
    // (the Archer's overhead rockers: the fuel pump, the navigation lights, the strobes and the two magnetos)
    "fuel_pump", "nav_lights", "strobes", "mag_left", "mag_right",
    // (a helicopter's engine main switches, each a step up or down: the H145's ENG 1 and ENG 2, OFF, IDLE, FLT)
    "eng1_up", "eng1_down", "eng2_up", "eng2_down",
    // (the H145's overhead: the generators and the fuel prime pumps)
    "gen_1", "gen_2", "prime_pump_1", "prime_pump_2",
    // (the Huey's main fuel switch and main inverter)
    "main_fuel", "inverter"];

pub fn action_label(id: &str) -> &str {
    crate::i18n::try_tr(&format!("action.{id}")).unwrap_or(id)
}

pub fn moving_piece(h: &Hotspot) -> Option<&'static str> {
    match h.click.or(h.wheel.map(|w| w.0)).or(h.hold)? {
        "ignition" => Some("ignition key"), "master" => Some("master switch"),
        "mixture_rich" => Some("mixture knob"), "throttle_up" => Some("throttle"),
        "flaps_up" => Some("flap lever"), "gear" => Some("gear handle"),
        "parking_brake" => Some("parking brake"), "landing_lights" => Some("landing light switch"),
        "brake_left" | "brake_right" => Some("pedal"),
        "fuel_valve" => Some("fuel selector"), "prop_up" => Some("prop control"),
        "cowl_open" => Some("cowl flap lever"),
        "carb_heat" => Some("carb heat knob"), "pitot_heat" => Some("pitot heat switch"), _ => None,
    }
}

fn label(m: &mut Mesh, c: Vec3, hx: f32, hy: f32, text: &str) {
    label_on(m, c, Vec3::X, Vec3::Y, hx, hy, text);
}
/// A printed legend (white on the panel's black) in the plane of `ax`, `ay`;
/// `text` must already be in `b747::deck::STRINGS` (see bonanza::cabin's note:
/// that table is not to grow for these panels).
fn label_on(m: &mut Mesh, c: Vec3, ax: Vec3, ay: Vec3, hx: f32, hy: f32, text: &str) {
    use crate::aircraft::b747::deck;
    let mm = mt(mat::PLASTIC, 0.035, 0.036, 0.038).pat(pat::LEGEND).x((16 * deck::sid(text)) as f32);
    deck::rect(m, &mm, c, ax, ay, hx, hy);
}

/// What the mouse can work in the cockpit (see `aircraft::Hotspot`).
pub static HOTSPOTS: &[Hotspot] = &[
    Hotspot { at: [0.048, -0.195, PANEL_Z + 0.034], r: 0.018, click: None, hold: None, wheel: Some(("prop_up", "prop_down")) },
    Hotspot { at: [0.0, -0.518, PANEL_Z + 0.055], r: 0.023, click: None, hold: None, wheel: Some(("cowl_open", "cowl_close")) },
    Hotspot { at: [-0.355, -0.47, -1.135], r: 0.04, click: None, hold: Some("brake_left"), wheel: None },
    Hotspot { at: [-0.185, -0.47, -1.135], r: 0.04, click: None, hold: Some("brake_right"), wheel: None },
    // Ignition: a click turns the magnetos on or off; hold it to crank.
    Hotspot { at: [KEY.x, KEY.y, KEY.z + 0.02], r: 0.02, click: Some("ignition"), hold: Some("starter"), wheel: None },
    Hotspot { at: [MASTER.x, MASTER.y, MASTER.z], r: 0.014, click: Some("master"), hold: None, wheel: None },
    // (The knob travels 5 cm: the hotspot covers it in and out.)
    Hotspot { at: [MIXTURE.x, MIXTURE.y, MIXTURE.z + 0.034], r: 0.019, click: None, hold: None, wheel: Some(("mixture_rich", "mixture_lean")) },
    Hotspot { at: [0.0, -0.195, PANEL_Z + 0.04], r: 0.022, click: None, hold: None, wheel: Some(("throttle_up", "throttle_down")) },
    // (on the little wing at the end of the lever, out to the right of its slot)
    Hotspot { at: [0.164, -0.195, PANEL_Z + 0.035], r: 0.02, click: None, hold: None, wheel: Some(("flaps_up", "flaps_down")) },
    // Carburettor heat: pulled out for heat.
    Hotspot { at: [CARB.x, CARB.y, CARB.z + 0.032], r: 0.016, click: Some("carb_heat"), hold: None, wheel: None },
    Hotspot { at: [GEAR_PIVOT.x, GEAR_PIVOT.y, GEAR_PIVOT.z + 0.05], r: 0.02, click: Some("gear"), hold: None, wheel: None },
    Hotspot { at: [PARK_BRAKE.x, PARK_BRAKE.y, PARK_BRAKE.z + 0.026], r: 0.025, click: Some("parking_brake"), hold: None, wheel: None },
    // The trim wheel: rolled forward, nose down.
    // (its rim where it stands out of the pedestal: PED_C + PED_ROT * (TRIM_X, 0, 0.07))
    Hotspot { at: [TRIM_X, -0.4084, -1.2605], r: 0.025, click: None, hold: None, wheel: Some(("trim_down", "trim_up")) },
    // The two course deviation indicators: the wheel turns the OBS.
    Hotspot { at: [-0.075, 0.090, PANEL_Z], r: 0.042, click: None, hold: None, wheel: Some(("obs_right", "obs_left")) },
    Hotspot { at: [-0.075, -0.005, PANEL_Z], r: 0.042, click: None, hold: None, wheel: Some(("adf_next", "adf_prev")) },
    // Heading indicator: a click sets it to the compass; altimeter: to the QNH.
    Hotspot { at: [-0.270, -0.005, PANEL_Z], r: 0.042, click: Some("heading_sync"), hold: None, wheel: None },
    Hotspot { at: [-0.175, 0.090, PANEL_Z], r: 0.042, click: Some("baro_qnh"), hold: None, wheel: None },
    // Scroll the navigation receiver to tune a nearby station.
    Hotspot { at: [0.07, 0.01, PANEL_Z], r: 0.07, click: None, hold: None, wheel: Some(("nav_next", "nav_prev")) },
    // The landing light and pitot heat rockers in the white row.
    Hotspot { at: [ROCKER_X0 + LANDING_ROCKER as f32 * ROCKER_DX, SW_Y, PANEL_Z + 0.0065], r: 0.0085, click: Some("landing_lights"), hold: None, wheel: None },
    Hotspot { at: [ROCKER_X0 + PITOT_ROCKER as f32 * ROCKER_DX, SW_Y, PANEL_Z + 0.0065], r: 0.0085, click: Some("pitot_heat"), hold: None, wheel: None },
    Hotspot { at: [FUEL_SEL.x, FUEL_SEL.y + 0.012, FUEL_SEL.z], r: 0.04, click: Some("fuel_valve"), hold: None, wheel: Some(("fuel_next", "fuel_prev")) },
];

// ---------------------------------------------------------------- glass

fn glass(b: &mut Builder) {
    let (z0, z1) = (-1.80f32, 1.56f32);
    let nz = 140;
    let nt = 70;
    let rows: Vec<Vec<_>> = (0..=nz)
        .map(|i| {
            let z = z0 + (z1 - z0) * i as f32 / nz as f32;
            (0..=nt).map(|k| { let p = fuse_pt(z, k as f32 / nt as f32 * (FRAC_PI_2 + 0.4)); (p, [z, p.y], 0.0) }).collect()
        })
        .collect();
    let mut g = Mesh::default();
    g.grid(&mt(mat::GLASS, 0.0, 0.0, 0.0), &rows, false, false);
    // Keep only what lies over an opening.
    let keep: Vec<bool> = g.v.iter().map(|v| window(Vec3::from(v.pos)) < 0.02).collect();
    let idx: Vec<u32> = g.i.chunks(3).filter(|t| t.iter().any(|&i| keep[i as usize])).flatten().copied().collect();
    g.i = idx;
    let l = g.mirror_x();
    g.append(&l);
    let k = b.fixed("windows", G_FUSE, g);
    b.pieces[k].glass = true;
    b.pieces[k].occluder = false;
}

// ---------------------------------------------------------------- what the eye sees

/// The lining's half width on a grid of stations and heights, for quick tests.
struct Shell {
    z0: f32,
    y0: f32,
    nz: usize,
    ny: usize,
    half: Vec<f32>,
}
const SHELL_STEP: f32 = 0.02;
fn shell() -> &'static Shell {
    static S: std::sync::OnceLock<Shell> = std::sync::OnceLock::new();
    S.get_or_init(|| {
        let (z0, y0) = (-2.06f32, FLOOR_Y);
        let nz = ((1.60 - z0) / SHELL_STEP) as usize + 1;
        let ny = ((0.75 - y0) / SHELL_STEP) as usize + 1;
        let mut half = vec![0.0; nz * ny];
        for i in 0..nz {
            let z = z0 + i as f32 * SHELL_STEP;
            let top = inner(z).top;
            for j in 0..ny {
                let y = y0 + j as f32 * SHELL_STEP;
                half[i * ny + j] = if y >= top { -1.0 } else { inner_x(z, y) };
            }
        }
        Shell { z0, y0, nz, ny, half }
    })
}

/// Whether a look from `eye` along `d` (body frame) ends on something in the
/// cabin (true) or goes out through the glass (false).
pub fn sees_inside(eye: Vec3, d: Vec3) -> bool {
    let s = shell();
    let mut t = 0.02;
    while t < 3.5 {
        let p = eye + d * t;
        if p.y < FLOOR_Y + 0.01 {
            return true;
        }
        // The panel, and the glareshield over it.
        if p.z < PANEL_Z + 0.01 {
            let g = ((PANEL_Z + 0.025 - p.z) / 0.46).clamp(0.0, 1.0);
            if p.y < 0.185 + 0.12 * g * g * g {
                return true;
            }
        }
        let i = ((p.z - s.z0) / SHELL_STEP).round();
        let j = ((p.y - s.y0) / SHELL_STEP).round();
        if i < 0.0 || i >= s.nz as f32 || j >= s.ny as f32 {
            return window(p) >= 0.0;
        }
        let half = s.half[i as usize * s.ny + j as usize];
        if p.x.abs() > half || p.z > 1.55 || p.z < -2.03 {
            return window(p) >= 0.0;
        }
        t += 0.015 + t * 0.01;
    }
    true
}

#[cfg(test)]
mod layout_tests {
    use super::*;
    #[test]
    fn cockpit_mesh_counts() {
        let mut b = Builder::default();
        build(&mut b);
        let (v, t) = b.pieces.iter().fold((0, 0), |(v, t), p| (v + p.mesh.v.len(), t + p.mesh.i.len() / 3));
        println!("c172 cockpit: {} pieces, {v} vertices, {t} triangles", b.pieces.len());
    }
    #[test]
    fn instrument_cutouts_do_not_overlap() {
        for (i,&(_,x,y,r)) in GAUGES.iter().enumerate() {
            for &(_,xx,yy,rr) in &GAUGES[i+1..] {
                assert!(Vec2::new(x-xx,y-yy).length() > r+rr+0.002,"overlapping instruments at {x},{y} / {xx},{yy}");
            }
        }
    }
}
