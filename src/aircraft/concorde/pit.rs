//! Concorde's flight deck, for its crew of three: narrow, low under the
//! crown and walled with instruments. The two pilots sit either side of the
//! pedestal with its four throttles and the reheat switches behind them, each
//! behind a ram's-horn yoke and a panel of round dials in the classic T
//! (airspeed, attitude, altitude; Mach, heading, vertical speed); between
//! them the centre panel with the engines' instruments in four columns (rpm,
//! exhaust temperature, fuel flow, nozzle area), the landing gear lever and,
//! on its right, the lever for the nose and visor; the autopilot's controls
//! along the glare shield, an overhead panel between the pilots' heads. Behind
//! the first officer the flight engineer's station: a seat turned to face the
//! great panel of gauges and switches on the right wall (fuel, engines,
//! electrics, hydraulics, air), a circuit breaker panel on the wall opposite,
//! and the door to the cabin.
//!
//! The dials are faces of plane.wgsl's `gauge`, from the instrument readings
//! (one reading for all four engines); the switches, knobs, plates and
//! legends are the Hornet's (`fa18::pit`). The lining follows the skin of the
//! model (concorde.py, mirrored by `fuse_at`), with the windscreen's and the
//! side windows' openings left in it. Everything here is body frame (+X
//! right, +Y up, -Z forward).
use crate::aircraft::Hotspot;
use super::*;
use crate::aircraft::b747::deck::{legend_mat, rect, sid, style, Face};
use crate::aircraft::c172::cabin::gauge;
use crate::aircraft::fa18::pit as hp;
use glam::{Mat4, Quat, Vec2, Vec3};
use hp::{BEZEL, BLK, GLARE, GREEN_LENS, RED_LENS};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

// ---------------------------------------------------------------- materials

// (Photographs of G-BOAG, G-BOAD and G-BOAA, see docs/cockpit-audits/concorde.md:
// the walls and roof a pale blue-grey, every panel the same mid grey with
// white legends, the instruments in black cases; the glare shield's top a
// pale moulding; the seats dark grey leather with a grey check cloth.)
const LINER: Mat = mt(mat::SATIN, 0.30, 0.31, 0.32).pat(pat::PIT);
const LINER_DK: Mat = mt(mat::SATIN, 0.12, 0.125, 0.13).pat(pat::PIT);
const CARPET: Mat = mt(mat::FABRIC, 0.035, 0.038, 0.045).pat(pat::CARPET);
const CHECK_CLOTH: Mat = mt(mat::FABRIC, 0.075, 0.075, 0.078).pat(pat::SEAT);
const SEAT_SIDE: Mat = mt(mat::PLASTIC, 0.045, 0.045, 0.048).pat(pat::SEAT);
const SEAT_SHELL: Mat = mt(mat::PLASTIC, 0.09, 0.09, 0.095);
const COLUMN: Mat = mt(mat::SATIN, 0.030, 0.030, 0.032);
const AMBER_LENS: Mat = mt(mat::LAMP, 1.0, 0.55, 0.05).x(lamp::ANNUNC);
const GREEN_LAMP: Mat = mt(mat::LAMP, 0.2, 1.0, 0.25).x(lamp::ANNUNC);
const BLUE_LAMP: Mat = mt(mat::LAMP, 0.25, 0.45, 1.0).x(lamp::ANNUNC);
/// The panels' grey (an estimate from photographs), and the colour its legends are printed on.
const PANEL_RGB: Vec3 = Vec3::new(0.155, 0.165, 0.178);
const PANEL: Mat = mt(mat::PLASTIC, 0.155, 0.165, 0.178).pat(pat::PANEL);
const PANEL_DK: Mat = mt(mat::PLASTIC, 0.085, 0.09, 0.098).pat(pat::PANEL);
/// An instrument's case.
const CASE: Mat = mt(mat::PLASTIC, 0.040, 0.041, 0.045).pat(pat::PANEL);
const GLARE_TOP: Mat = mt(mat::SATIN, 0.40, 0.39, 0.36).pat(pat::PIT);
/// The thrust levers' grey paint, and their grips (worn a little lighter where held).
const LEVER: Mat = mt(mat::SATIN, 0.17, 0.175, 0.18).pat(pat::PIT);
const GRIP: Mat = mt(mat::PLASTIC, 0.19, 0.195, 0.20);
const YOKE_GRIP: Mat = mt(mat::RUBBER, 0.030, 0.030, 0.033).pat(pat::KNURL);
const SWITCH_TIP: Mat = mt(mat::PLASTIC, 0.70, 0.69, 0.64);

// ---------------------------------------------------------------- where things are

/// The pilots' seats, either side of the centreline (the captain's is the eye's).
const SEAT_X: f32 = 0.42;
/// The floor: a seated pilot's eye is 1.30 m above it.
pub const FLOOR: f32 = EYE.y - 1.30;
/// The wall in front of the pedals, and the bulkhead with the cabin door.
const Z0: f32 = -25.22;
const Z1: f32 = -20.90;
/// How far the lining stands inside the skin.
const INSET: f32 = 0.045;
/// The openings in the skin (concorde.py): the windscreen's, over the crown
/// from this angle round the section to its mirror image between these
/// stations; two side windows each side, between these angles.
const WS_A: f32 = FRAC_PI_4;
const WS_Z: [f32; 2] = [-25.3, -23.7];
const SW_A: [f32; 2] = [std::f32::consts::FRAC_PI_8, 0.8836];
const SW_Z: [[f32; 2]; 2] = [[-23.45, -23.02], [-22.94, -22.5]];

/// A point `inset` inside the skin at station z, at angle a round the section
/// (0 on the right at its widest, a quarter turn at the crown).
fn shell(z: f32, a: f32, inset: f32) -> Vec3 {
    let [_, hw, top, mid, bot] = fuse_at(-z);
    let (c, s) = (a.cos(), a.sin());
    let h = if s >= 0.0 { top - mid } else { mid - bot };
    Vec3::new((hw - inset) * c, mid + (h - inset) * s, z)
}
/// The angle at which the lining is at height y.
fn ang_at(z: f32, y: f32) -> f32 {
    let [_, _, top, mid, bot] = fuse_at(-z);
    let h = if y >= mid { top - mid } else { mid - bot };
    ((y - mid) / (h - INSET)).clamp(-1.0, 1.0).asin()
}
/// Half width of the lining at station z, height y; its height x out.
fn lin_x(z: f32, y: f32) -> f32 {
    shell(z, ang_at(z, y), INSET).x
}
fn lin_top(z: f32, x: f32) -> f32 {
    let [_, hw, top, mid, _] = fuse_at(-z);
    let c = (x.abs() / (hw - INSET)).min(1.0);
    mid + (top - mid - INSET) * (1.0 - c * c).sqrt()
}
/// How far outside the skin a point is, as a fraction of the section (negative: inside).
fn outside(p: Vec3) -> f32 {
    let [_, hw, top, mid, bot] = fuse_at(-p.z);
    let h = if p.y >= mid { top - mid } else { mid - bot };
    ((p.x / hw).powi(2) + ((p.y - mid) / h).powi(2)).sqrt() - 1.0
}

// ---------------------------------------------------------------- what sits on a panel

/// A legend printed white on the grey panel.
fn word(m: &mut Mesh, f: &Face, u: f32, v: f32, h: f32, s: &str) {
    let n = s.chars().count().max(1) as f32;
    let hw = (n * 1.45 - 0.45) * h * 0.25 + h * 0.3;
    rect(m, &legend_mat(style::TEXT, sid(s), PANEL_RGB), f.at_h(u, v, 0.0004), f.ax, f.ay, hw, h * 0.72);
}
/// Made-up lettering on the grey panel.
fn fake(m: &mut Mesh, f: &Face, u: f32, v: f32, hw: f32, hh: f32) {
    rect(m, &legend_mat(style::TEXT, 0, PANEL_RGB), f.at_h(u, v, 0.0004), f.ax, f.ay, hw, hh);
}

/// A round instrument in its black case, its face under the bezel's lip.
fn dial(m: &mut Mesh, f: &Face, u: f32, v: f32, r: f32, id: f32, seed: f32) {
    // (The small ones, of which there are a hundred, are cut plainer.)
    let big = r > 0.03;
    let segs = if big { 32 } else { 18 };
    m.rbox(&CASE, f.at_h(u, v, 0.005), Vec3::new(r + 0.007, r + 0.007, 0.005), if big { 0.004 } else { 0.0015 }, f.rot());
    let c = f.at_h(u, v, 0.0105);
    m.disc(&mt(mat::GAUGE, 0.02, 0.02, 0.02).x(id), c, f.n(), f.ay, r, segs);
    m.lathe(&BLK, c, f.n(), &[[r, 0.0], [r, 0.005], [r + 0.003, 0.0065], [r + 0.006, 0.006], [r + 0.006, -0.0005]], segs, !big);
    if big {
        for (k, (du, dv)) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].iter().enumerate() {
            m.screw(&SCREW_BLACK, f.at_h(u + du * (r + 0.004), v + dv * (r + 0.004), 0.010), f.n(), 0.0018, seed + k as f32);
        }
    }
}
/// A panel's plate, standing proud with a screw in each corner (the Hornet's
/// `plate`, cut plainer: there are sixty of them here).
fn plate(m: &mut Mesh, f: &Face, u0: f32, v0: f32, u1: f32, v1: f32, seed: f32) {
    let (cu, cv) = ((u0 + u1) * 0.5, (v0 + v1) * 0.5);
    let (hu, hv) = ((u1 - u0) * 0.5 - 0.0007, (v1 - v0) * 0.5 - 0.0007);
    m.rbox(&PANEL, f.at_h(cu, cv, 0.0015), Vec3::new(hu, hv, 0.0028), 0.0006, f.rot());
    for (k, (du, dv)) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].iter().enumerate() {
        m.screw(&SCREW_BLACK, f.at_h(cu + du * (hu - 0.0055), cv + dv * (hv - 0.0055), 0.0044), f.n(), 0.0030, seed + k as f32);
    }
}
/// A row of n toggle switches on a plate, each with its legend above it; a
/// few under a red guard. (Concorde's have cream tips.)
fn switches(m: &mut Mesh, f: &Face, u0: f32, u1: f32, v: f32, n: usize, seed: f32) {
    let g = f.sub(0.0, 0.0, 0.0043);
    let nrm = g.n();
    for i in 0..n {
        let u = u0 + (u1 - u0) * (i as f32 + 0.5) / n as f32;
        let h = hash(seed + i as f32 * 1.7);
        let c = g.at(u, v);
        m.lathe(&CHROME, c, nrm, &[[0.0046, 0.0], [0.0038, 0.0034], [0.0, 0.0038]], 6, true);
        let tip = c + nrm * 0.0140 + g.ay * if h > 0.4 { 0.0052 } else { -0.0052 };
        m.tube(&CHROME, &[c + nrm * 0.003, tip], &|t| 0.0013 + 0.0005 * t, 5, false);
        m.lathe(&SWITCH_TIP, tip - (tip - c).normalize() * 0.002, (tip - c).normalize(), &[[0.0, 0.0], [0.0024, 0.0], [0.0026, 0.003], [0.0, 0.0042]], 6, true);
        if h > 0.965 {
            m.rbox(&mt(mat::PAINT, 0.26, 0.025, 0.018), g.at_h(u, v - 0.002, 0.010), Vec3::new(0.0065, 0.012, 0.0070), 0.0, g.rot() * Quat::from_rotation_x(-0.12));
        }
        fake(m, &g, u, v + 0.0125, 0.009, 0.0026);
    }
}
/// A row of n rotary knobs on a plate, each with its pointer and legend.
fn knobs(m: &mut Mesh, f: &Face, u0: f32, u1: f32, v: f32, n: usize, seed: f32) {
    let g = f.sub(0.0, 0.0, 0.0043);
    let nrm = g.n();
    for i in 0..n {
        let u = u0 + (u1 - u0) * (i as f32 + 0.5) / n as f32;
        let r = 0.0075;
        let c = g.at(u, v);
        m.lathe(&hp::KNOB, c, nrm, &[[r * 1.3, 0.0], [r * 1.3, r * 0.3], [r, r * 0.45], [r * 0.92, r * 1.5], [0.0, r * 1.6]], 12, true);
        let rot = g.rot() * Quat::from_rotation_z((hash(seed + i as f32 * 2.3) - 0.5) * 2.6);
        m.rbox(&hp::INK, c + nrm * (r * 1.6) + rot * Vec3::new(0.0, r * 0.45, 0.0), Vec3::new(r * 0.12, r * 0.45, 0.0003), 0.0, rot);
        fake(m, &g, u, v + 0.0165, 0.011, 0.0026);
    }
}
/// A plate of knobs and switches in alternate rows, under its title.
fn mixed_panel(m: &mut Mesh, f: &Face, u0: f32, v0: f32, u1: f32, v1: f32, rows: usize, cols: usize, seed: f32, title: &str) {
    plate(m, f, u0, v0, u1, v1, seed);
    word(m, &f.sub(0.0, 0.0, 0.0043), (u0 + u1) * 0.5, v1 - 0.008, 0.0034, title);
    let h = (v1 - 0.016 - v0) / rows as f32;
    for r in 0..rows {
        let v = v0 + h * (r as f32 + 0.42);
        if r % 2 == 0 {
            knobs(m, f, u0 + 0.008, u1 - 0.008, v, (cols * 2).div_ceil(3), seed + r as f32 * 11.0);
        } else {
            switches(m, f, u0 + 0.008, u1 - 0.008, v, cols, seed + r as f32 * 11.0);
        }
    }
}
/// A plate of switches in rows, under its title.
fn switch_panel(m: &mut Mesh, f: &Face, u0: f32, v0: f32, u1: f32, v1: f32, rows: usize, cols: usize, seed: f32, title: &str) {
    plate(m, f, u0, v0, u1, v1, seed);
    word(m, &f.sub(0.0, 0.0, 0.0043), (u0 + u1) * 0.5, v1 - 0.008, 0.0034, title);
    let h = (v1 - 0.016 - v0) / rows as f32;
    for r in 0..rows {
        switches(m, f, u0 + 0.008, u1 - 0.008, v0 + h * (r as f32 + 0.42), cols, seed + r as f32 * 11.0);
    }
}

// ---------------------------------------------------------------- the flight deck

pub fn build(b: &mut Builder) {
    let mut l = Mesh::default();
    lining(&mut l);
    floor_and_walls(&mut l);
    b.fixed("flight deck lining", G_ENGINE, l);

    let mut p = Mesh::default();
    let f = panel_face();
    main_panel(&mut p, &f);
    glare_shield(&mut p);
    b.fixed("instrument panel", G_ENGINE, p);

    let mut c = Mesh::default();
    pedestal(&mut c);
    side_consoles(&mut c);
    b.fixed("pedestal", G_ENGINE, c);

    let mut o = Mesh::default();
    overhead(&mut o);
    b.fixed("overhead panel", G_ENGINE, o);

    let mut e = Mesh::default();
    engineer(&mut e);
    breakers(&mut e);
    b.fixed("engineer's panel", G_ENGINE, e);

    let mut s = Mesh::default();
    seat(&mut s, Vec3::new(-SEAT_X, FLOOR, EYE.z), 0.0, -1.0);
    seat(&mut s, Vec3::new(SEAT_X, FLOOR, EYE.z), 0.0, 1.0);
    // The engineer's, turned to face his panel.
    seat(&mut s, Vec3::new(ENG_SEAT.x, FLOOR, ENG_SEAT.z), -FRAC_PI_2, 0.0);
    b.fixed("crew seats", G_ENGINE, s);

    controls(b, &f);
}

// ---------------------------------------------------------------- lining, floor, walls

/// A band of the lining between two stations, from angle a0(z) round to a1(z).
fn band(m: &mut Mesh, z0: f32, z1: f32, a0: &dyn Fn(f32) -> f32, a1: &dyn Fn(f32) -> f32, nz: usize, na: usize) {
    m.patch(&LINER, nz, na, false, |u, v| {
        let z = z0 + (z1 - z0) * u;
        let a = a0(z) + (a1(z) - a0(z)) * v;
        (shell(z, a, INSET), [z, a], 0.0)
    });
}
/// The edge of an opening: from the lining out to the skin, along (station, angle) points.
fn reveal(m: &mut Mesh, pts: &[(f32, f32)], toward: Vec3) {
    for w in pts.windows(2) {
        let (a, b) = (w[0], w[1]);
        hp::quad_to(m, &LINER_DK, [shell(a.0, a.1, INSET), shell(b.0, b.1, INSET), shell(b.0, b.1, 0.004), shell(a.0, a.1, 0.004)], toward);
    }
}
fn run(a: (f32, f32), b: (f32, f32), n: usize) -> Vec<(f32, f32)> {
    (0..=n).map(|i| {
        let t = i as f32 / n as f32;
        (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
    }).collect()
}

fn lining(m: &mut Mesh) {
    // Where it meets the floor (a little under it), each side.
    let lo = |z: f32| ang_at(z, FLOOR - 0.03);
    let hi = |z: f32| PI - ang_at(z, FLOOR - 0.03);
    // Under the windscreen: the side walls up to its sill.
    // (Cut at the same angles as the lining behind, which it meets edge to edge.)
    band(m, Z0, WS_Z[1], &lo, &|_| SW_A[0], 22, 6);
    band(m, Z0, WS_Z[1], &|_| SW_A[0], &|_| WS_A, 22, 4);
    band(m, Z0, WS_Z[1], &|_| PI - WS_A, &|_| PI - SW_A[0], 22, 4);
    band(m, Z0, WS_Z[1], &|_| PI - SW_A[0], &hi, 22, 6);
    // Behind it, all the way over the crown, but for the side windows. (Cut round
    // the section where the windows' bands are, so that no crack opens between them.)
    let full = |m: &mut Mesh, z0: f32, z1: f32, nz: usize| {
        band(m, z0, z1, &lo, &|_| SW_A[0], nz, 6);
        band(m, z0, z1, &|_| SW_A[0], &|_| WS_A, nz, 4);
        band(m, z0, z1, &|_| WS_A, &|_| SW_A[1], nz, 1);
        band(m, z0, z1, &|_| SW_A[1], &|_| PI - SW_A[1], nz, 22);
        band(m, z0, z1, &|_| PI - SW_A[1], &|_| PI - WS_A, nz, 1);
        band(m, z0, z1, &|_| PI - WS_A, &|_| PI - SW_A[0], nz, 4);
        band(m, z0, z1, &|_| PI - SW_A[0], &hi, nz, 6);
    };
    let mut z = WS_Z[1];
    for w in SW_Z {
        full(m, z, w[0], 3);
        band(m, w[0], w[1], &lo, &|_| SW_A[0], 4, 6);
        band(m, w[0], w[1], &|_| SW_A[1], &|_| PI - SW_A[1], 4, 22);
        band(m, w[0], w[1], &|_| PI - SW_A[0], &hi, 4, 6);
        z = w[1];
    }
    full(m, z, Z1, 16);
    // The openings' edges.
    let mid = Vec3::new(0.0, 0.55, -24.5);
    for s in [0.0f32, 1.0] {
        let a = |x: f32| if s > 0.5 { PI - x } else { x };
        reveal(m, &run((Z0, a(WS_A)), (WS_Z[1], a(WS_A)), 12), mid);
        for w in SW_Z {
            let c = shell((w[0] + w[1]) * 0.5, a((SW_A[0] + SW_A[1]) * 0.5), INSET * 0.5);
            reveal(m, &run((w[0], a(SW_A[0])), (w[1], a(SW_A[0])), 3), c);
            reveal(m, &run((w[0], a(SW_A[1])), (w[1], a(SW_A[1])), 3), c);
            reveal(m, &run((w[0], a(SW_A[0])), (w[0], a(SW_A[1])), 5), c);
            reveal(m, &run((w[1], a(SW_A[0])), (w[1], a(SW_A[1])), 5), c);
            // A grab handle over each window.
            let (p, q) = (shell(w[0] + 0.08, a(SW_A[1] + 0.12), INSET), shell(w[1] - 0.08, a(SW_A[1] + 0.12), INSET));
            let inw = (Vec3::new(0.0, 0.3, p.z) - p).normalize() * 0.035;
            m.tube(&LINER_DK, &[p, p + inw, q + inw, q], &|_| 0.008, 8, true);
        }
    }
    reveal(m, &run((WS_Z[1], WS_A), (WS_Z[1], PI - WS_A), 24), mid);
}

fn floor_and_walls(m: &mut Mesh) {
    m.patch(&CARPET, 8, 30, true, |u, v| {
        let z = Z0 + (Z1 - Z0) * v;
        let x = (u * 2.0 - 1.0) * (lin_x(z, FLOOR) + 0.02);
        (Vec3::new(x, FLOOR, z), [x, z], 0.0)
    });
    // The wall ahead of the pedals, up under the glare shield.
    m.patch(&LINER_DK, 10, 6, false, |u, v| {
        let y = FLOOR - 0.02 + (0.36 - FLOOR) * v;
        (Vec3::new((u * 2.0 - 1.0) * (lin_x(Z0, y) + 0.02), y, Z0), [u, y], 0.0)
    });
    // The bulkhead behind, with the door to the cabin.
    m.patch(&LINER, 16, 10, true, |u, v| {
        let y = FLOOR - 0.02 + (lin_top(Z1, 0.0) + 0.03 - FLOOR) * v;
        let x = (u * 2.0 - 1.0) * (lin_x(Z1, y) + 0.02);
        (Vec3::new(x, y, Z1), [x, y], 0.0)
    });
    let d = Face::new(Vec3::new(-0.10, FLOOR + 0.92, Z1 - 0.004), -Vec3::X, Vec3::Y);
    let frame = [d.at(-0.31, -0.90), d.at(-0.31, 0.86), d.at(0.31, 0.86), d.at(0.31, -0.90)];
    m.tube(&LINER_DK, &frame, &|_| 0.012, 8, true);
    m.rbox(&LINER_DK, d.at_h(0.0, -0.02, 0.003), Vec3::new(0.30, 0.87, 0.003), 0.002, d.rot());
    m.rbox(&CHROME, d.at_h(0.24, 0.0, 0.03), Vec3::new(0.012, 0.05, 0.012), 0.006, d.rot());
    rect(m, &legend_mat(style::RED_PLACARD, sid("LOCK OVRD"), LINER_DK.col), d.at_h(0.0, 0.55, 0.0065), d.ax, d.ay, 0.05, 0.014);
}

// ---------------------------------------------------------------- the pilots' panel

/// The main panel across the flight deck, its top leaning away 12 degrees.
fn panel_face() -> Face {
    let t = 12f32.to_radians();
    Face::new(Vec3::new(0.0, 0.13, -24.05), Vec3::X, Vec3::new(0.0, t.cos(), -t.sin()))
}

/// The first officer's inboard column, which only his side has (Heritage
/// Concorde, first officer's instruments 8, 11, 17, 18, 26): the nose and
/// visor selector at the top in its gate, the landing gear's lights under
/// it, then the Icovol and the landing gear selector.
const GEAR_U: f32 = 0.228;
const GEAR_V: f32 = -0.078;
const NOSE_V: f32 = 0.162;
/// The nose lever's top detent (nose and visor up), and the drop to each next one.
const NOSE_TOP: f32 = NOSE_V + 0.031;
const NOSE_STEP: f32 = 0.022;
/// The captain's inboard column: standby horizon, standby airspeed, CG indicator.
const STBY_U: f32 = -0.228;

/// A dark window with made-up white figures (DME, counters).
fn counter(m: &mut Mesh, f: &Face, u: f32, v: f32, hw: f32, hh: f32) {
    m.rbox(&CASE, f.at_h(u, v, 0.003), Vec3::new(hw + 0.002, hh + 0.002, 0.003), 0.001, f.rot());
    m.rbox(&mt(mat::GLASS, 0.01, 0.01, 0.012), f.at_h(u, v, 0.0062), Vec3::new(hw, hh, 0.0003), 0.0002, f.rot());
    hp::fake(m, &f.sub(0.0, 0.0, 0.0066), u, v, hw * 0.8, hh * 0.6);
}
/// A vertical strip instrument (angle of attack and g, the CG indicator, the
/// Icovol): black window, white graduations, an index or two.
fn tape(m: &mut Mesh, f: &Face, u: f32, v: f32, hw: f32, hh: f32, idx: &[(f32, &Mat)]) {
    m.rbox(&CASE, f.at_h(u, v, 0.004), Vec3::new(hw + 0.004, hh + 0.004, 0.004), 0.0012, f.rot());
    m.rbox(&BLK, f.at_h(u, v, 0.0082), Vec3::new(hw, hh, 0.0003), 0.0002, f.rot());
    let g = f.sub(0.0, 0.0, 0.0086);
    for k in 0..=10 {
        let y = v - hh * 0.9 + hh * 1.8 * k as f32 / 10.0;
        let long = k % 5 == 0;
        m.rbox(&hp::INK, g.at(u - hw * 0.35, y), Vec3::new(hw * if long { 0.4 } else { 0.22 }, 0.0004, 0.0002), 0.0, g.rot());
    }
    for (t, mm) in idx {
        m.rbox(mm, g.at_h(u + hw * 0.35, v - hh * 0.9 + hh * 1.8 * t, 0.0004), Vec3::new(hw * 0.45, 0.0011, 0.0004), 0.0002, g.rot());
    }
}

/// One pilot's instruments around the attitude indicator at u (the
/// production panel as photographed in G-BOAG and G-BOAA): airspeed,
/// attitude, the angle of attack and g strip, the radio altimeter across
/// the top; Machmeter, HSI and altimeter in the middle; the radio compass,
/// the DME and the vertical speed under them.
fn flight_instruments(m: &mut Mesh, f: &Face, cu: f32, seed: f32) {
    let g = f.sub(0.0, 0.0, 0.0004);
    let yellow = mt(mat::PLASTIC, 0.75, 0.55, 0.03);
    dial(m, f, cu - 0.125, 0.165, 0.040, gauge::ASI, seed);
    dial(m, f, cu, 0.165, 0.050, gauge::AI, seed + 1.0);
    tape(m, f, cu + 0.075, 0.165, 0.0065, 0.040, &[(0.35, &yellow), (0.55, &RED_LENS)]);
    dial(m, f, cu + 0.140, 0.165, 0.032, 49.0, seed + 2.0);
    dial(m, f, cu - 0.125, 0.048, 0.038, gauge::MACH, seed + 3.0);
    dial(m, f, cu, 0.045, 0.050, gauge::HI, seed + 4.0);
    dial(m, f, cu + 0.140, 0.048, 0.040, gauge::ALT, seed + 5.0);
    dial(m, f, cu - 0.125, -0.072, 0.034, gauge::ADF, seed + 6.0);
    counter(m, f, cu, -0.062, 0.030, 0.008);
    word(m, &g, cu, -0.084, 0.0026, "DME");
    dial(m, f, cu + 0.140, -0.070, 0.034, gauge::VSI, seed + 8.0);
    // Outboard: the clock (where the TCAS went in later, the clock moving
    // down into the temperature indicator's place) and the air temperature.
    let out = if cu < 0.0 { cu - 0.235 } else { cu + 0.235 };
    dial(m, f, out, 0.052, 0.028, gauge::CLOCK, seed + 9.0);
    dial(m, f, out, -0.040, 0.026, gauge::OAT, seed + 10.0);
    word(m, &g, out, 0.000, 0.0026, "TAT");
    // Over the attitude indicator: the warning and caution lights, the
    // decision height light; the autoland light outboard on the glare shield's panel.
    hp::light(m, f, cu - 0.030, 0.230, 0.020, 0.007, sid("WARNING"), &RED_LENS);
    hp::light(m, f, cu + 0.030, 0.230, 0.020, 0.007, sid("CAUTION"), &AMBER_LENS);
    hp::light(m, f, cu + 0.075, 0.230, 0.010, 0.007, sid("DH"), &AMBER_LENS);
    // Under them: the flight director's and the instruments' transfer switches.
    switch_panel(m, f, cu - 0.17, -0.262, cu + 0.17, -0.168, 1, 8, seed + 20.0, if cu < 0.0 { "CAPT" } else { "F/O" });
}

fn main_panel(m: &mut Mesh, f: &Face) {
    // The panel: narrower toward the top with the fuselage, taller in the
    // middle where the autopilot's controls sit under the glare shield.
    let outline = vec![
        Vec2::new(0.93, -0.28), Vec2::new(-0.93, -0.28), Vec2::new(-0.89, -0.10), Vec2::new(-0.82, 0.05), Vec2::new(-0.73, 0.18), Vec2::new(-0.67, 0.25),
        Vec2::new(-0.36, 0.25), Vec2::new(-0.36, 0.30), Vec2::new(0.36, 0.30), Vec2::new(0.36, 0.25), Vec2::new(0.67, 0.25), Vec2::new(0.73, 0.18), Vec2::new(0.82, 0.05), Vec2::new(0.89, -0.10),
    ];
    m.slab(&PANEL, &hp::wind(outline, false), &[], f.o, f.ax, f.ay, 0.03);
    // The seams between the captain's, the centre and the first officer's panels.
    for u in [-0.268f32, -0.178, 0.178, 0.268] {
        m.rbox(&PANEL_DK, f.at_h(u, -0.03, 0.0004), Vec3::new(0.0007, 0.24, 0.0003), 0.0, f.rot());
    }
    flight_instruments(m, f, -0.47, 100.0);
    flight_instruments(m, f, 0.47, 200.0);
    let g = f.sub(0.0, 0.0, 0.0004);

    // The engines (Heritage Concorde, centre panel 5 to 10): five rows of
    // four, N2, N1, fuel flow, exhaust temperature and the primary nozzles'
    // area; over them each engine's power management lights (green clear to
    // go, amber configuration, blue reverse), and along the top the brake
    // pressure, the brake lights, the take-off monitor's control and the fuel
    // on board.
    let cols = [-0.111f32, -0.037, 0.037, 0.111];
    let rows = [(gauge::JET_RPM, "N2"), (gauge::JET_RPM, "N1"), (gauge::JET_FF, "FF"), (gauge::JET_EGT, "EGT"), (gauge::NOZZLE, "AREA")];
    for (r, (id, name)) in rows.iter().enumerate() {
        let v = 0.118 - r as f32 * 0.072;
        for (k, u) in cols.iter().enumerate() {
            dial(m, f, *u, v, 0.028, *id, 300.0 + (r * 4 + k) as f32);
        }
        word(m, &g, -0.158, v, 0.0024, name);
    }
    for u in cols {
        for (du, lens) in [(-0.014f32, &GREEN_LAMP), (0.0, &AMBER_LENS), (0.014, &BLUE_LAMP)] {
            m.rbox(&BEZEL, f.at_h(u + du, 0.160, 0.002), Vec3::new(0.0058, 0.0048, 0.002), 0.0008, f.rot());
            m.rbox(lens, f.at_h(u + du, 0.160, 0.0042), Vec3::new(0.0046, 0.0036, 0.0004), 0.0003, f.rot());
        }
    }
    dial(m, f, -0.100, 0.192, 0.016, 21.0, 320.0);
    hp::light(m, f, -0.064, 0.199, 0.009, 0.0055, sid("BRAKES"), &RED_LENS);
    hp::light(m, f, -0.064, 0.184, 0.009, 0.0055, sid("BRAKES"), &AMBER_LENS);
    hp::knob(m, &f.sub(0.0, 0.0, 0.0), -0.026, 0.190, 0.0055, 321.0, false);
    hp::rbutton(m, f, -0.008, 0.190, 0.0045);
    word(m, &g, -0.018, 0.206, 0.0022, "TO MON");
    dial(m, f, 0.040, 0.192, 0.016, gauge::JET_FUEL, 322.0);
    counter(m, f, 0.100, 0.192, 0.026, 0.008);
    // Under them a blank strip to the pedestal, with the engines' numbers.
    for (k, u) in cols.iter().enumerate() {
        word(m, &g, *u, -0.222, 0.0040, ["1", "2", "3", "4"][k]);
    }

    // The captain's inboard column: the standby horizon and standby
    // airspeed, the centre of gravity indicator (percent of the root chord,
    // its forward and aft limits as two red indices).
    dial(m, f, STBY_U, 0.163, 0.026, gauge::AI, 330.0);
    dial(m, f, STBY_U, 0.093, 0.024, gauge::ASI, 331.0);
    tape(m, f, STBY_U, -0.050, 0.008, 0.058, &[(0.25, &RED_LENS), (0.85, &RED_LENS), (0.55, &hp::INK)]);
    word(m, &g, STBY_U, 0.020, 0.0024, "CG %");

    // The first officer's inboard column. The nose and visor selector: a
    // grey box, the lever's knob in a slot with a baulk at each detent (UP,
    // visor down, 5 degrees, down to 12.5), labelled both sides.
    m.rbox(&PANEL, f.at_h(GEAR_U, NOSE_V, 0.004), Vec3::new(0.031, 0.043, 0.004), 0.002, f.rot());
    m.rbox(&BLK, f.at_h(GEAR_U, NOSE_V, 0.0082), Vec3::new(0.027, 0.038, 0.0003), 0.0002, f.rot());
    let slot = mt(mat::BLACK, 0.004, 0.004, 0.004);
    let gb = f.sub(0.0, 0.0, 0.0086);
    m.rbox(&slot, gb.at(GEAR_U, NOSE_TOP - 1.5 * NOSE_STEP), Vec3::new(0.0032, 1.5 * NOSE_STEP + 0.004, 0.0004), 0.0, gb.rot());
    let ink = mt(mat::PLASTIC, 0.72, 0.72, 0.69);
    for (i, s) in ["UP", "VISOR", "5°", "DOWN"].iter().enumerate() {
        let v = NOSE_TOP - i as f32 * NOSE_STEP;
        // The gate's jog at each detent, alternately left and right.
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        m.rbox(&slot, gb.at(GEAR_U + side * 0.0045, v), Vec3::new(0.0035, 0.0032, 0.0004), 0.0, gb.rot());
        // Its outline in white, and the legends either side.
        m.rbox(&ink, gb.at(GEAR_U + side * 0.0085, v), Vec3::new(0.0004, 0.0042, 0.0003), 0.0, gb.rot());
        for su in [-1.0f32, 1.0] {
            hp::word(m, &gb, GEAR_U + su * 0.019, v, 0.0019, s);
        }
    }
    for (k, du) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].iter().enumerate() {
        m.screw(&SCREW_BLACK, f.at_h(GEAR_U + du.0 * 0.0275, NOSE_V + du.1 * 0.0395, 0.0082), f.n(), 0.0017, 350.0 + k as f32);
    }
    rect(m, &legend_mat(style::PLACARD, sid("VISOR/NOSE"), Vec3::new(0.75, 0.74, 0.70)), f.at_h(GEAR_U, NOSE_V - 0.0485, 0.0006), f.ax, f.ay, 0.022, 0.0042);
    // Beside it, the nose's position lights and the wiper override.
    hp::light(m, f, GEAR_U + 0.048, NOSE_V + 0.025, 0.006, 0.0045, sid("NOSE"), &RED_LENS);
    hp::light(m, f, GEAR_U + 0.048, NOSE_V + 0.013, 0.006, 0.0045, sid("NOSE"), &AMBER_LENS);
    hp::light(m, f, GEAR_U + 0.048, NOSE_V + 0.001, 0.006, 0.0045, sid("NOSE"), &GREEN_LAMP);
    // The landing gear's lights: nose, left, right and the tail bumper, a
    // red light over a green arrow each (lit with the gear down and locked).
    for (k, s) in ["NOSE", "LEFT", "RIGHT", "TAIL"].iter().enumerate() {
        let u = GEAR_U - 0.0225 + k as f32 * 0.015;
        hp::light(m, f, u, 0.104, 0.0052, 0.0045, sid(s), &RED_LENS);
        hp::light(m, f, u, 0.089, 0.0052, 0.0045, sid(s), &GREEN_LENS);
    }
    word(m, &g, GEAR_U, 0.116, 0.0022, "GEAR");
    // The Icovol: fuel and centre of gravity strips.
    for k in 0..3 {
        tape(m, f, GEAR_U - 0.018 + k as f32 * 0.018, 0.035, 0.0055, 0.030, &[(0.6 - k as f32 * 0.15, &RED_LENS)]);
    }
    word(m, &g, GEAR_U, 0.073, 0.0022, "ICOVOL");
    // The landing gear selector's slot and plate.
    m.rbox(&PANEL_DK, f.at_h(GEAR_U, GEAR_V, 0.002), Vec3::new(0.022, 0.044, 0.002), 0.002, f.rot());
    m.rbox(&slot, f.at_h(GEAR_U, GEAR_V, 0.0042), Vec3::new(0.0045, 0.036, 0.0004), 0.002, f.rot());
    let gg = f.sub(0.0, 0.0, 0.0046);
    word(m, &gg, GEAR_U - 0.014, GEAR_V + 0.030, 0.0022, "UP");
    word(m, &gg, GEAR_U - 0.014, GEAR_V - 0.030, 0.0022, "DOWN");

    afcs(m, f);
}

/// The automatic flight control system's panel along the glare shield
/// (Concorde's AFCS as photographed in G-BOAG): two rows of square mode
/// buttons, the autothrottle's on the left (MACH HOLD, IAS HOLD, IAS ACQ),
/// the lateral modes, the vertical modes on the right; under them the
/// engage levers (AT 1 and 2, FD 1, AP 1 and 2, FD 2), the speed, heading,
/// course and altitude selectors and their counters. Either side, each
/// pilot's navigation control box and his AUTO LAND light. The mode buttons
/// that the autopilot simulates are pieces of their own (`afcs_controls`).
const AFCS_V: [f32; 4] = [0.284, 0.263, 0.245, 0.226];
/// Where things are along it, as u: from the photograph, 0.48 m wide.
fn afcs_u(px: f32) -> f32 {
    -0.24 + (px - 30.0) * 0.000_4465
}
const AFCS_TOP: [(f32, &str); 11] = [(65.0, "MACH HOLD"), (130.0, "IAS HOLD"), (320.0, "INS"), (395.0, "TRK HDG"), (480.0, "HDG HOLD"), (553.0, "TURB"), (627.0, "PITCH HOLD"), (712.0, "MACH HOLD"), (786.0, "MAX CLIMB"), (857.0, "IAS HOLD"), (932.0, "ALT HOLD")];
const AFCS_LOW: [(f32, &str); 9] = [(130.0, "IAS ACQ"), (320.0, "BACK BEAM"), (395.0, "VOR LOC"), (478.0, "AUTOLAND"), (627.0, "LAND"), (712.0, "GLIDE"), (786.0, "MAX CRUISE"), (857.0, "VERT SPEED"), (932.0, "ALT ACQ")];
/// The buttons the simulated autopilot answers to, and their actions.
const AFCS_LIVE: [(&str, &str); 5] = [("HDG HOLD", "ap_hdg"), ("VOR LOC", "ap_nav"), ("LAND", "ap_apr"), ("ALT HOLD", "ap_alt"), ("VERT SPEED", "ap_vs")];
const AFCS_BTN: Vec2 = Vec2::new(0.0105, 0.0075);

fn afcs_button(m: &mut Mesh, f: &Face, u: f32, v: f32, s: &str) {
    hp::pbutton(m, f, u, v, AFCS_BTN.x, AFCS_BTN.y, style::BUTTON, sid(s));
}

fn afcs(m: &mut Mesh, f: &Face) {
    // Its frame, standing proud of the panel, a shade darker.
    m.rbox(&PANEL_DK, f.at_h(0.0, 0.256, 0.003), Vec3::new(0.248, 0.043, 0.003), 0.002, f.rot());
    let g = f.sub(0.0, 0.0, 0.006);
    m.rbox(&PANEL, g.at_h(0.0, 0.256, 0.0005), Vec3::new(0.244, 0.040, 0.0006), 0.001, g.rot());
    let g = g.sub(0.0, 0.0, 0.0011);
    // The dividers between its sections.
    for px in [285.0f32, 440.0, 667.0, 820.0] {
        m.rbox(&PANEL_DK, g.at_h(afcs_u(px), 0.256, 0.001), Vec3::new(0.0008, 0.038, 0.001), 0.0, g.rot());
    }
    for (px, s) in AFCS_TOP {
        if !AFCS_LIVE.iter().any(|(l, _)| *l == s) {
            afcs_button(m, &g, afcs_u(px), AFCS_V[0], s);
        }
    }
    for (px, s) in AFCS_LOW {
        if s == "AUTOLAND" {
            hp::light(m, &g, afcs_u(px), AFCS_V[1], AFCS_BTN.x, AFCS_BTN.y, sid(s), &GREEN_LAMP);
        } else if !AFCS_LIVE.iter().any(|(l, _)| *l == s) {
            afcs_button(m, &g, afcs_u(px), AFCS_V[1], s);
        }
    }
    word(m, &g, afcs_u(210.0), AFCS_V[1] + 0.006, 0.0022, "AUTOTHROTTLE");
    counter(m, &g, afcs_u(210.0), AFCS_V[1] - 0.004, 0.010, 0.0045);
    counter(m, &g, afcs_u(1020.0), AFCS_V[1], 0.017, 0.0050);
    word(m, &g, afcs_u(1020.0), AFCS_V[1] - 0.0095, 0.0020, "FEET");
    // The counters over their selectors: heading, course, and the second
    // pilot's pair; the selector knobs themselves are pieces.
    for px in [398.0f32, 513.0, 745.0, 858.0] {
        counter(m, &g, afcs_u(px), AFCS_V[2], 0.0125, 0.0050);
    }
    word(m, &g, afcs_u(222.0), AFCS_V[3] - 0.0105, 0.0019, "SPEED SELECT");
    word(m, &g, afcs_u(1030.0), AFCS_V[3] - 0.0105, 0.0019, "ALTITUDE SELECT");
    // The engage levers' wells; FD 1 and 2 here, the others pieces.
    for (px, s) in [(65.0f32, "AT1"), (130.0, "AT2"), (310.0, "FD1"), (598.0, "AP1"), (660.0, "AP2"), (935.0, "FD2")] {
        let u = afcs_u(px);
        m.rbox(&BLK, g.at_h(u, AFCS_V[3] + 0.004, 0.0004), Vec3::new(0.0105, 0.0135, 0.0004), 0.001, g.rot());
        rect(m, &legend_mat(style::PLACARD, sid(s), Vec3::new(0.75, 0.74, 0.70)), g.at_h(u, AFCS_V[3] - 0.0115, 0.0006), g.ax, g.ay, 0.0075, 0.0022);
        if s.starts_with("FD") {
            engage_paddle(m, &g, u, AFCS_V[3] + 0.004);
        }
    }
    // The green AP engaged lights over AP 1 and 2.
    for px in [598.0f32, 660.0] {
        m.rbox(&GREEN_LAMP, g.at_h(afcs_u(px), AFCS_V[2] + 0.002, 0.0012), Vec3::new(0.012, 0.0028, 0.0008), 0.0005, g.rot());
    }
    // Each pilot's navigation control box (frequency counter, two knobs) and his AUTO LAND light.
    for s in [-1.0f32, 1.0] {
        let u = s * 0.302;
        m.rbox(&PANEL_DK, f.at_h(u, 0.255, 0.003), Vec3::new(0.040, 0.037, 0.003), 0.002, f.rot());
        let n = f.sub(0.0, 0.0, 0.006);
        counter(m, &n, u, 0.272, 0.022, 0.007);
        word(m, &n, u, 0.285, 0.0022, "NAV");
        hp::knob(m, &n, u - 0.016, 0.240, 0.0055, 360.0 + s, false);
        hp::knob(m, &n, u + 0.016, 0.240, 0.0055, 362.0 + s, false);
        hp::light(m, f, s * 0.395, 0.232, 0.013, 0.0075, sid("AUTO LAND"), &RED_LENS);
    }
}

/// An engage lever: a flat black paddle in its well, its tip up (engaged up, off down).
fn engage_paddle(m: &mut Mesh, f: &Face, u: f32, v: f32) {
    let rot = f.rot() * Quat::from_rotation_x(-0.5);
    m.rbox(&hp::KNOB, f.at_h(u, v + 0.003, 0.007), Vec3::new(0.0075, 0.0085, 0.0022), 0.0015, rot);
}

/// The glare shield: from its padded lip over the panel forward to the foot
/// of the windscreen's glass, under which it stays. Its top is a pale
/// moulding, fanned with stiffening ribs toward each end.
fn glare_shield(m: &mut Mesh) {
    let hw = 0.70;
    let lip = |x: f32| Vec3::new(x, 0.458 - 0.088 * (x / hw).powi(2), -24.055);
    // (concorde.py: the glass stands on a curve 0.30 m further forward on the centreline than at its ends)
    let foot = |x: f32| {
        let k = 1.0 - (x * 0.964 / 0.682).powi(2);
        Vec3::new(x * 0.964, 0.244 + 0.06 * k, -(24.72 + 0.30 * k))
    };
    let at = |x: f32, v: f32| {
        let (a, b) = (lip(x), foot(x));
        a + (b - a) * v
    };
    m.patch(&GLARE_TOP, 28, 10, false, |u, v| {
        let x = (u * 2.0 - 1.0) * hw;
        (at(x, v), [x, v], 0.0)
    });
    // The ribs, fanning out from a point near the lip toward the glass.
    for s in [-1.0f32, 1.0] {
        for k in 0..7 {
            let (x0, x1) = (s * 0.52, s * (0.30 + k as f32 * 0.062));
            let pts: Vec<Vec3> = (0..=6).map(|i| {
                let t = i as f32 / 6.0;
                let (x, v) = (x0 + (x1 - x0) * t, 0.08 + 0.80 * t);
                // (a little proud of the ruled surface between lip and foot)
                at(x, v) + Vec3::Y * 0.006
            }).collect();
            m.tube(&GLARE_TOP, &pts, &|_| 0.0045, 5, true);
        }
    }
    // Its rolled edge, and the face under it down to the panel: dark.
    let edge: Vec<Vec3> = (0..=28).map(|i| lip((i as f32 / 14.0 - 1.0) * hw) + Vec3::new(0.0, -0.008, 0.004)).collect();
    m.tube(&GLARE, &edge, &|_| 0.0095, 10, true);
    m.patch(&GLARE, 28, 2, true, |u, v| {
        let x = (u * 2.0 - 1.0) * hw;
        (lip(x) + Vec3::new(0.0, -0.014 - 0.03 * v, -0.075 * v), [x, v], 0.0)
    });
}

// ---------------------------------------------------------------- pedestal and side consoles

/// The pedestal's half width; its top by the throttles, and behind them.
const PED_X: f32 = 0.135;
const PED_Y: f32 = -0.15;
const PED_Y1: f32 = -0.21;
/// Where it starts under the panel, steps down, and ends.
const PED_Z: [f32; 3] = [-23.99, -23.20, -22.76];
/// The four throttles (x), and their pivot inside the pedestal: the
/// quadrant at the pedestal's front, right under the engine instruments.
const THR_X: [f32; 4] = [-0.066, -0.022, 0.022, 0.066];
const THR_PIVOT: Vec3 = Vec3::new(0.0, PED_Y - 0.15, -23.80);
/// The quadrant's middle (station, forward as v on the pedestal's top) and half length.
const QUAD_V: f32 = 23.80;
const QUAD_L: f32 = 0.125;
/// The trim knobs: pitch (a piece of its own) and roll on the left, yaw on the right.
const PITCH_TRIM: Vec3 = Vec3::new(-0.094, PED_Y, -23.535);

fn pedestal(m: &mut Mesh) {
    let c = Vec3::new(0.0, 0.0, -23.5);
    for (za, zb, y) in [(PED_Z[0], PED_Z[1], PED_Y), (PED_Z[1], PED_Z[2], PED_Y1)] {
        for s in [-1.0f32, 1.0] {
            let x = s * PED_X;
            hp::quad_to(m, &PANEL_DK, [Vec3::new(x, FLOOR, za), Vec3::new(x, FLOOR, zb), Vec3::new(x, y, zb), Vec3::new(x, y, za)], c + Vec3::X * (s * 2.0));
        }
        hp::quad_to(m, &PANEL, [Vec3::new(-PED_X, y, za), Vec3::new(PED_X, y, za), Vec3::new(PED_X, y, zb), Vec3::new(-PED_X, y, zb)], c + Vec3::Y * 3.0);
        hp::quad_to(m, &PANEL_DK, [Vec3::new(-PED_X, FLOOR, zb), Vec3::new(PED_X, FLOOR, zb), Vec3::new(PED_X, y, zb), Vec3::new(-PED_X, y, zb)], Vec3::new(0.0, 0.0, zb + 3.0));
    }
    // Its edges, rounded.
    for s in [-1.0f32, 1.0] {
        m.tube(&PANEL_DK, &[Vec3::new(s * PED_X, PED_Y - 0.004, PED_Z[0]), Vec3::new(s * PED_X, PED_Y - 0.004, PED_Z[1])], &|_| 0.005, 6, true);
    }
    // Looking down on it: u is x, v forward.
    let f = Face::new(Vec3::new(0.0, PED_Y, 0.0), Vec3::X, -Vec3::Z);
    let g = f.sub(0.0, 0.0, 0.0043);
    // The throttle quadrant: a grey housing with a slot for each lever, its
    // forward stops, the numbers; behind it the reheat switches, four white paddles.
    m.rbox(&PANEL, f.at_h(0.0, QUAD_V, 0.012), Vec3::new(0.092, QUAD_L, 0.012), 0.006, f.rot());
    let q = f.sub(0.0, 0.0, 0.024);
    for (k, x) in THR_X.iter().enumerate() {
        m.rbox(&mt(mat::BLACK, 0.004, 0.004, 0.004), q.at_h(*x, QUAD_V, 0.0003), Vec3::new(0.0048, 0.100, 0.0004), 0.0003, q.rot());
        // The idle and full-throttle stops either side of the slot.
        for dv in [-0.078f32, 0.078] {
            m.rbox(&PANEL_DK, q.at_h(*x + 0.010, QUAD_V + dv, 0.0015), Vec3::new(0.0035, 0.0025, 0.0015), 0.0008, q.rot());
        }
        // Reheat, behind each lever.
        let rv = QUAD_V - QUAD_L - 0.030;
        m.rbox(&BLK, f.at_h(*x, rv, 0.003), Vec3::new(0.016, 0.018, 0.003), 0.0015, f.rot());
        m.rbox(&mt(mat::PLASTIC, 0.72, 0.71, 0.67), f.at_h(*x, rv + 0.004, 0.009), Vec3::new(0.012, 0.004, 0.006), 0.0025, f.rot() * Quat::from_rotation_x(0.35));
        hp::word(m, &f.sub(0.0, 0.0, 0.0062), *x, rv - 0.012, 0.0022, ["1", "2", "3", "4"][k]);
    }
    word(m, &q, -0.075, QUAD_V + 0.090, 0.0024, "THROT");
    word(m, &g, -0.103, QUAD_V - QUAD_L - 0.030, 0.0024, "REHEAT");
    // The trim knobs: roll (a big knurled black knob, engraved), yaw.
    for (p, r, s) in [(Vec3::new(-0.094, PED_Y, -23.445), 0.029f32, "ROLL TRIM"), (Vec3::new(0.094, PED_Y, -23.49), 0.024, "YAW TRIM")] {
        trim_knob(m, p, r);
        let top = Face::new(p + Vec3::Y * (r * 1.02 + 0.0005), Vec3::X, -Vec3::Z);
        rect(m, &legend_mat(style::TEXT, sid(s), Vec3::splat(0.02)), top.o, top.ax, top.ay, r * 0.62, r * 0.16);
    }
    word(m, &g, PITCH_TRIM.x, -PITCH_TRIM.z + 0.038, 0.0024, "PITCH TRIM");
    // Between them: the standby nose and gear selectors (decorative), the wiper.
    plate(m, &f, -0.058, 23.40, 0.058, 23.58, 405.0);
    for (k, (u, s)) in [(-0.028f32, "STBY NOSE"), (0.028, "STBY GEAR")].iter().enumerate() {
        hp::guarded(m, &g, *u, 23.47, k == 1);
        word(m, &g, *u, 23.505, 0.0022, s);
    }
    hp::knob(m, &g, 0.0, 23.545, 0.0055, 406.0, true);

    // The upper level aft: the VHF and HF radio selection, weather radar.
    hp::plate(m, &f, -PED_X + 0.004, 23.21, -0.003, 23.39, 407.0);
    hp::populate(m, &f, -PED_X + 0.008, 23.214, -0.007, 23.386, 408.0, Some("VHF L"));
    hp::plate(m, &f, 0.003, 23.21, PED_X - 0.004, 23.42, 409.0);
    hp::populate(m, &f, 0.007, 23.214, PED_X - 0.008, 23.416, 410.0, Some("WXR"));
    // Behind, a step down: the INS (number 3) keypad, ATC/TCAS and ADF, the parking brake.
    let f1 = Face::new(Vec3::new(0.0, PED_Y1, 0.0), Vec3::X, -Vec3::Z);
    let g1 = f1.sub(0.0, 0.0, 0.0043);
    let (ua, ub) = (0.003, PED_X - 0.004);
    hp::plate(m, &f1, ua, 22.95, ub, 23.19, 400.0);
    hp::word(m, &g1, (ua + ub) * 0.5, 23.177, 0.0030, "INS");
    m.rbox(&BEZEL, g1.at_h((ua + ub) * 0.5, 23.150, 0.002), Vec3::new(0.050, 0.014, 0.002), 0.001, g1.rot());
    m.rbox(&mt(mat::GLASS, 0.02, 0.05, 0.03), g1.at_h((ua + ub) * 0.5, 23.150, 0.0042), Vec3::new(0.046, 0.011, 0.0003), 0.0002, g1.rot());
    for i in 0..12 {
        let (cx, cy) = (i % 3, i / 3);
        hp::pbutton(m, &g1, (ua + ub) * 0.5 - 0.030 + cx as f32 * 0.030, 23.118 - cy as f32 * 0.040 * 0.5, 0.010, 0.0075, style::KEY, sid(["1", "2", "3", "4", "5", "6", "7", "8", "9", "CLR", "0", "ENT"][i]));
    }
    hp::plate(m, &f1, ua, 22.78, ub, 22.94, 401.0);
    hp::populate(m, &f1, ua + 0.004, 22.784, ub - 0.004, 22.936, 402.0, Some("ATC"));
    hp::plate(m, &f1, -PED_X + 0.004, 23.03, -0.003, 23.19, 403.0);
    hp::populate(m, &f1, -PED_X + 0.008, 23.034, -0.007, 23.186, 404.0, Some("ADF"));
    // The parking brake's quadrant plate and placard.
    m.rbox(&PANEL, f1.at_h(-0.09, 22.94, 0.003), Vec3::new(0.030, 0.075, 0.003), 0.002, f1.rot());
    m.rbox(&mt(mat::BLACK, 0.004, 0.004, 0.004), f1.at_h(-0.09, 22.95, 0.0062), Vec3::new(0.005, 0.052, 0.0004), 0.0, f1.rot());
    rect(m, &legend_mat(style::RED_PLACARD, sid("PARK BRAKE"), PANEL_RGB), f1.at_h(-0.09, 22.882, 0.0064), f1.ax, f1.ay, 0.022, 0.005);
}

/// A trim knob, big and black, knurled round its skirt, on the pedestal's top at p.
fn trim_knob(m: &mut Mesh, p: Vec3, r: f32) {
    m.lathe(&mt(mat::PLASTIC, 0.03, 0.03, 0.033).pat(pat::KNURL), p, Vec3::Y, &[[r * 1.08, 0.0], [r * 1.08, r * 0.10], [r, r * 0.16], [r * 1.02, r * 0.55], [r * 0.98, r * 0.92], [r * 0.90, r * 1.0], [0.0, r * 1.02]], 28, false);
    // The ribs round its rim.
    for k in 0..16 {
        let a = k as f32 / 16.0 * std::f32::consts::TAU;
        let d = Vec3::new(a.cos(), 0.0, a.sin());
        m.rbox(&mt(mat::PLASTIC, 0.03, 0.03, 0.033), p + d * (r * 1.0) + Vec3::Y * (r * 0.52), Vec3::new(0.0022, r * 0.34, 0.0022), 0.001, Quat::from_rotation_y(-a));
    }
}

/// A shelf along the wall outboard of each pilot: the nose wheel's tiller on
/// the captain's (a piece of its own), switches, an oxygen mask's box.
const SIDE_Y: f32 = FLOOR + 0.58;
const SIDE_X: f32 = 0.74;

fn side_consoles(m: &mut Mesh) {
    let (z0, z1) = (EYE.z - 0.62, EYE.z + 0.40);
    for s in [-1.0f32, 1.0] {
        m.patch(&PANEL_DK, 2, 12, s > 0.0, |u, v| {
            let z = z0 + (z1 - z0) * v;
            let x = SIDE_X + (lin_x(z, SIDE_Y) + 0.01 - SIDE_X) * u;
            (Vec3::new(s * x, SIDE_Y, z), [x, z], 0.0)
        });
        let x = s * SIDE_X;
        hp::quad_to(m, &LINER_DK, [Vec3::new(x, FLOOR, z0), Vec3::new(x, FLOOR, z1), Vec3::new(x, SIDE_Y, z1), Vec3::new(x, SIDE_Y, z0)], Vec3::new(0.0, 0.0, EYE.z));
        for z in [z0, z1] {
            let (xb, xt) = (s * (lin_x(z, FLOOR) + 0.02), s * (lin_x(z, SIDE_Y) + 0.01));
            hp::quad_to(m, &LINER_DK, [Vec3::new(x, FLOOR, z), Vec3::new(xb, FLOOR, z), Vec3::new(xt, SIDE_Y, z), Vec3::new(x, SIDE_Y, z)], Vec3::new(0.0, 0.0, z + (z - EYE.z) * 4.0));
        }
        m.tube(&LINER_DK, &[Vec3::new(x, SIDE_Y - 0.004, z0), Vec3::new(x, SIDE_Y - 0.004, z1)], &|_| 0.008, 8, true);
        let f = Face::new(Vec3::new(0.0, SIDE_Y, 0.0), Vec3::X, -Vec3::Z);
        let (ua, ub) = if s < 0.0 { (-lin_x(z1 - 0.3, SIDE_Y) + 0.03, -SIDE_X - 0.012) } else { (SIDE_X + 0.012, lin_x(z1 - 0.3, SIDE_Y) - 0.03) };
        switch_panel(m, &f, ua, -z1 + 0.06, ub, -z1 + 0.30, 2, 4, 500.0 + s, "INTERPHONE");
        m.rbox(&mt(mat::PLASTIC, 0.12, 0.11, 0.10), f.at_h((ua + ub) * 0.5, -z1 + 0.44, 0.03), Vec3::new((ub - ua) * 0.5, 0.09, 0.03), 0.008, f.rot());
        rect(m, &legend_mat(style::RED_PLACARD, sid("PULL"), Vec3::new(0.12, 0.11, 0.10)), f.at_h((ua + ub) * 0.5, -z1 + 0.44, 0.0604), f.ax, f.ay, 0.04, 0.012);
    }
}

// ---------------------------------------------------------------- overhead panel

fn overhead(m: &mut Mesh) {
    // Under the crown between the pilots, rising aft with the roof; read looking up.
    // (Photographs: a compact panel at the front of the roof, just aft of
    // the windscreen, the four engines' red fire handles along its front
    // edge; behind it the roof is bare but for a strip light.)
    let f = Face::new(Vec3::new(0.0, 0.775, -23.40), Vec3::X, Vec3::new(0.0, 0.247, 0.969));
    m.slab(&PANEL, &hp::wind(hp::rrect(0.215, 0.215, 0.015), false), &[], f.o, f.ax, f.ay, 0.03);
    let titles = [["LANDING", "ANTI-ICE", "WIPER"], ["EMER LIGHTS", "IGN", "WINDOW HEAT"]];
    for (r, row) in titles.iter().enumerate() {
        let v1 = 0.205 - r as f32 * 0.135;
        for (c, t) in row.iter().enumerate() {
            let u0 = -0.205 + c as f32 * 0.137;
            switch_panel(m, &f, u0, v1 - 0.128, u0 + 0.133, v1, 2, 4, 600.0 + (r * 3 + c) as f32 * 17.0, t);
        }
    }
    // The fire handles: a red T on a stem each, their numbers, the extinguisher buttons.
    word(m, &f.sub(0.0, 0.0, 0.0004), 0.0, -0.105, 0.0040, "ENG FIRE");
    for k in 0..4 {
        let u = -0.135 + k as f32 * 0.09;
        let p = f.at_h(u, -0.165, 0.0);
        m.lathe(&PANEL_DK, p, f.n(), &[[0.012, 0.0], [0.012, 0.004], [0.0, 0.005]], 12, false);
        m.tube(&CHROME, &[p, p + f.n() * 0.016], &|_| 0.0030, 8, false);
        m.rbox(&mt(mat::PLASTIC, 0.42, 0.03, 0.02), p + f.n() * 0.021, Vec3::new(0.022, 0.006, 0.0055), 0.004, f.rot());
        rect(m, &legend_mat(style::TEXT, sid(["1", "2", "3", "4"][k]), Vec3::new(0.42, 0.03, 0.02)), p + f.n() * 0.0267, f.ax, f.ay, 0.005, 0.005);
        hp::light(m, &f, u + 0.034, -0.140, 0.008, 0.006, sid("DISCH"), &AMBER_LENS);
    }
    // The strip light down the roof's middle, aft of the side windows.
    let z = -21.95;
    let y = lin_top(z - 0.25, 0.09) - 0.018;
    m.rbox(&mt(mat::PLASTIC, 0.85, 0.85, 0.82), Vec3::new(0.0, y, z), Vec3::new(0.08, 0.008, 0.25), 0.006, Quat::IDENTITY);
}

// ---------------------------------------------------------------- the flight engineer's station

/// His seat, facing the right wall.
const ENG_SEAT: Vec3 = Vec3::new(0.30, 0.0, -21.62);

/// The panel on the right wall: leaning in at the top and turned a little
/// toward the front, as the fuselage narrows.
fn engineer_face() -> Face {
    Face::new(Vec3::new(0.895, 0.45, -21.60), Vec3::new(0.166, 0.0, 0.986), Vec3::new(-0.41, 0.912, 0.0))
}

fn engineer(m: &mut Mesh) {
    let f = engineer_face();
    m.slab(&PANEL, &hp::wind(hp::rrect(0.60, 0.50, 0.015), false), &[], f.o, f.ax, f.ay, 0.03);
    let g = f.sub(0.0, 0.0, 0.0004);
    // Along the top: electrics, hydraulics, the air conditioning and the intakes.
    for (k, t) in ["ELEC", "HYD", "BLEED", "PACKS"].iter().enumerate() {
        let u0 = -0.59 + k as f32 * 0.297;
        switch_panel(m, &f, u0, 0.345, u0 + 0.290, 0.490, 2, 8, 700.0 + k as f32 * 23.0, t);
    }
    // The engines' secondary instruments, a column each: oil, vibration, intake.
    for r in 0..3 {
        let v = 0.285 - r as f32 * 0.066;
        for k in 0..4 {
            dial(m, &f, -0.545 + k as f32 * 0.064, v, 0.025, [gauge::JET_EGT, 21.0, gauge::JET_RPM][r], 720.0 + (r * 4 + k) as f32);
        }
        word(m, &g, -0.305, v, 0.0028, ["OIL T", "OIL P", "N1"][r]);
    }
    // The fuel: the tanks' contents in three rows, the flow to each engine under them.
    for r in 0..3 {
        let v = 0.285 - r as f32 * 0.066;
        for k in 0..5 {
            dial(m, &f, -0.215 + k as f32 * 0.064, v, 0.025, if r < 2 { gauge::JET_FUEL } else { gauge::JET_FF }, 740.0 + (r * 5 + k) as f32);
        }
    }
    word(m, &g, -0.087, 0.327, 0.0030, "FUEL");
    // The cabin: its altitude and rate of climb, the temperatures.
    dial(m, &f, 0.235, 0.255, 0.042, gauge::ALT, 760.0);
    dial(m, &f, 0.345, 0.255, 0.042, gauge::VSI, 761.0);
    word(m, &g, 0.235, 0.309, 0.0028, "CAB ALT");
    word(m, &g, 0.345, 0.309, 0.0028, "RATE");
    for k in 0..3 {
        dial(m, &f, 0.455 + (k % 2) as f32 * 0.075, 0.275 - (k / 2) as f32 * 0.07 - (k % 2) as f32 * 0.035, 0.028, gauge::OAT, 762.0 + k as f32);
    }
    for k in 0..4 {
        dial(m, &f, 0.215 + k as f32 * 0.066, 0.150, 0.026, 21.0, 766.0 + k as f32);
    }
    // The fuel panel: pumps and valves for thirteen tanks, the trim transfer.
    mixed_panel(m, &f, -0.59, -0.130, -0.10, 0.075, 4, 13, 770.0, "PUMPS");
    switch_panel(m, &f, -0.095, -0.130, 0.205, 0.075, 3, 9, 771.0, "X FEED");
    mixed_panel(m, &f, 0.21, -0.130, 0.59, 0.075, 4, 10, 772.0, "TRIM AIR");
    // Below: engine starting and the intakes' ramps, generators, the clock.
    switch_panel(m, &f, -0.59, -0.300, -0.20, -0.137, 3, 10, 780.0, "ENG START");
    switch_panel(m, &f, -0.195, -0.300, 0.195, -0.137, 3, 10, 781.0, "GEN CONT");
    switch_panel(m, &f, 0.20, -0.300, 0.59, -0.137, 3, 10, 782.0, "ANTI-ICE");
    for k in 0..8 {
        dial(m, &f, -0.525 + k as f32 * 0.15, -0.355, 0.030, [gauge::JET_RPM, gauge::NOZZLE, gauge::JET_EGT, gauge::CLOCK, gauge::MACH, 21.0, gauge::OAT, gauge::JET_FUEL][k], 790.0 + k as f32);
    }
    switch_panel(m, &f, -0.59, -0.490, 0.59, -0.398, 1, 30, 795.0, "TEST");
    // His table under it, and a lamp on a stalk over it.
    let t = f.at(0.0, -0.50);
    m.rbox(&LINER_DK, Vec3::new(t.x - 0.21, t.y - 0.02, t.z), Vec3::new(0.15, 0.012, 0.54), 0.008, Quat::from_rotation_y(-0.167));
    rect(m, &legend_mat(style::PLACARD, 0, Vec3::new(0.75, 0.74, 0.68)), Vec3::new(t.x - 0.21, t.y - 0.0075, t.z + 0.05), Vec3::Z, -Vec3::X, 0.15, 0.10);
    let l = f.at_h(-0.45, 0.50, 0.0);
    let pts = hp::catmull(&[l, l + f.n() * 0.10 + Vec3::Y * 0.02, l + f.n() * 0.20 - Vec3::Y * 0.03], 5);
    m.tube(&CHROME, &pts, &|_| 0.005, 8, false);
    m.lathe(&BLK, pts[pts.len() - 1], -Vec3::Y, &[[0.012, 0.0], [0.022, 0.03], [0.020, 0.03], [0.0, 0.004]], 14, false);
}

/// The circuit breakers, on the wall behind the captain.
fn breakers(m: &mut Mesh) {
    let f = Face::new(Vec3::new(-0.905, 0.45, -21.55), Vec3::new(0.166, 0.0, -0.986), Vec3::new(0.41, 0.912, 0.0));
    m.slab(&BLK, &hp::wind(hp::rrect(0.50, 0.44, 0.015), false), &[], f.o, f.ax, f.ay, 0.03);
    let g = f.sub(0.0, 0.0, 0.0004);
    for r in 0..11 {
        let v = 0.385 - r as f32 * 0.075;
        hp::fake(m, &g, 0.0, v + 0.026, 0.46, 0.0030);
        for k in 0..24 {
            let u = -0.46 + k as f32 * 0.04;
            let pulled = hash(r as f32 * 31.0 + k as f32 * 7.3) > 0.96;
            let h = if pulled { 0.014 } else { 0.007 };
            m.lathe(&hp::KNOB, f.at(u, v), f.n(), &[[0.0075, 0.0], [0.0075, h], [0.0055, h + 0.002], [0.0, h + 0.002]], 6, true);
            if pulled {
                m.lathe(&hp::INK, f.at(u, v), f.n(), &[[0.0050, 0.0], [0.0050, 0.006]], 6, true);
            }
        }
    }
}

// ---------------------------------------------------------------- seats

/// A crew seat on its tracks at `at` (its floor point under the occupant's
/// eye), turned by `yaw`; an armrest on side `arm` (0: both).
fn seat(m: &mut Mesh, at: Vec3, yaw: f32, arm: f32) {
    let mut s = Mesh::default();
    // Pedestal on the tracks, the pan, the cushion with its sheepskin.
    s.rbox(&SEAT_SHELL, Vec3::new(0.0, 0.13, 0.05), Vec3::new(0.17, 0.12, 0.22), 0.03, Quat::IDENTITY);
    s.rbox(&SEAT_SHELL, Vec3::new(0.0, 0.30, 0.02), Vec3::new(0.24, 0.05, 0.25), 0.03, Quat::IDENTITY);
    s.rbox(&CHECK_CLOTH, Vec3::new(0.0, 0.415, -0.02), Vec3::new(0.23, 0.06, 0.24), 0.05, Quat::from_rotation_x(-0.06));
    for x in [-0.14f32, 0.14] {
        s.rbox(&mt(mat::STEEL, 0.30, 0.30, 0.31), Vec3::new(x, 0.012, 0.10), Vec3::new(0.02, 0.012, 0.42), 0.004, Quat::IDENTITY);
    }
    // The back, leaning a little, and the headrest.
    let lean = Quat::from_rotation_x(0.14);
    let bc = Vec3::new(0.0, 0.82, 0.29);
    s.rbox(&SEAT_SHELL, bc + Vec3::new(0.0, 0.0, 0.055), Vec3::new(0.24, 0.37, 0.04), 0.035, lean);
    s.rbox(&CHECK_CLOTH, bc, Vec3::new(0.225, 0.35, 0.05), 0.045, lean);
    s.rbox(&SEAT_SIDE, Vec3::new(0.0, 1.26, 0.345), Vec3::new(0.13, 0.085, 0.045), 0.04, lean);
    for ax in [-1.0f32, 1.0] {
        if arm == 0.0 || arm == ax {
            let p = Vec3::new(ax * 0.265, 0.62, 0.02);
            s.rbox(&SEAT_SIDE, p, Vec3::new(0.033, 0.033, 0.17), 0.03, Quat::IDENTITY);
            s.rbox(&SEAT_SHELL, p + Vec3::new(0.0, -0.08, 0.14), Vec3::new(0.024, 0.08, 0.03), 0.015, Quat::IDENTITY);
        }
    }
    // The harness: shoulder straps over the back, the buckle on the cushion.
    for dx in [-0.09f32, 0.09] {
        let a = bc + Vec3::new(dx, 0.36, -0.02);
        let lap = Vec3::new(dx * 1.6, 0.478, 0.0);
        s.tube(&mt(mat::FABRIC, 0.08, 0.07, 0.05), &[a, a + Vec3::new(0.0, -0.015, -0.062), bc + lean * Vec3::new(dx, -0.30, -0.058), Vec3::new(dx * 1.2, 0.485, 0.17), lap, lap + Vec3::new(0.0, 0.0, -0.08)], &|_| 0.011, 6, true);
    }
    s.rbox(&CHROME, Vec3::new(0.0, 0.48, -0.10), Vec3::new(0.05, 0.008, 0.04), 0.008, Quat::IDENTITY);
    s.transform(0, Mat4::from_translation(at) * Mat4::from_rotation_y(yaw));
    m.append(&s);
}

// ---------------------------------------------------------------- what moves

fn controls(b: &mut Builder, f: &Face) {
    throttles(b);
    yokes(b);
    pedals(b);
    afcs_controls(b, f);

    // The pitch trim knob, left of the quadrant: it turns with the trim.
    let mut t = Mesh::default();
    trim_knob(&mut t, PITCH_TRIM, 0.030);
    // (its pointer: a white line across the top)
    t.rbox(&hp::INK, PITCH_TRIM + Vec3::new(0.0, 0.0312, -0.012), Vec3::new(0.0012, 0.0004, 0.012), 0.0002, Quat::IDENTITY);
    let piece = b.add("pitch trim knob", G_ENGINE, t, Anim::hinge(Drive::new(Input::Trim, -6.0)), PITCH_TRIM, Vec3::Y, None);
    b.pieces[piece].hotspot = Some(Hotspot::wheel(Vec3::new(0.0, 0.031, 0.0), 0.022, "trim_down", "trim_up"));

    // The parking brake lever on the pedestal's aft step, between the seats:
    // lying aft when off, up when set. A steel arm in its slot, a red grip.
    let pb = Vec3::new(-0.09, PED_Y1, -22.95);
    let mut pl = Mesh::default();
    pl.lathe(&BLK, pb, Vec3::Y, &[[0.010, -0.004], [0.010, 0.010], [0.0, 0.012]], 12, false);
    pl.tube(&STEEL, &[pb, pb + Vec3::Y * 0.058], &|t| 0.0045 - 0.001 * t, 8, false);
    pl.lathe(&mt(mat::PLASTIC, 0.40, 0.03, 0.02).pat(pat::KNURL), pb + Vec3::new(-0.018, 0.068, 0.0), Vec3::X, &[[0.0, 0.0], [0.007, 0.0], [0.0095, 0.004], [0.0095, 0.032], [0.007, 0.036], [0.0, 0.036]], 14, true);
    let piece = b.add("parking brake lever", G_ENGINE, pl, Anim::hinge(Drive::new(Input::ParkingBrake, -0.8).offset(0.8)), pb, Vec3::X, None);
    b.pieces[piece].hotspot = Some(Hotspot::click(Vec3::Y * 0.068, 0.02, "parking_brake"));

    // The landing gear selector: a wheel-shaped knob on an arm, up and down its slot.
    let w = f.sub(GEAR_U, GEAR_V, 0.0);
    let mut gh = Mesh::default();
    let arm_top = w.at_h(0.0, 0.0, 0.048);
    gh.rbox(&STEEL, w.at_h(0.0, 0.0, 0.006), Vec3::new(0.0035, 0.006, 0.006), 0.002, w.rot());
    gh.tube(&STEEL, &[w.at_h(0.0, 0.0, -0.01), arm_top], &|t| 0.0048 - 0.001 * t, 10, false);
    let c = arm_top + w.n() * 0.004;
    // (a tyre and its hub: the knob's shape is coded as a wheel)
    gh.lathe(&mt(mat::PLASTIC, 0.70, 0.69, 0.65), c - w.ax * 0.012, w.ax, &[[0.0, 0.0], [0.012, 0.0], [0.0165, 0.0015], [0.019, 0.005], [0.019, 0.019], [0.0165, 0.0225], [0.012, 0.024], [0.0, 0.024]], 24, true);
    for s in [-1.0f32, 1.0] {
        gh.disc(&mt(mat::PLASTIC, 0.05, 0.05, 0.055), c + w.ax * (s * 0.0121), w.ax * s, w.ay, 0.0105, 16);
    }
    let piece = b.add("gear lever", G_ENGINE, gh, Anim::slide(Drive::new(Input::GearHandle, -0.026), w.ay), w.o, Vec3::X, None);
    b.pieces[piece].hotspot = Some(Hotspot::click(c - w.o, 0.021, "gear"));

    // The nose and visor lever: its white knob in the gate, down a detent for
    // each notch (up: nose and visor up; visor down; 5 degrees; 12.5).
    let v = f.sub(GEAR_U, NOSE_TOP, 0.0);
    let mut nl = Mesh::default();
    nl.rbox(&STEEL, v.at_h(0.0, 0.0, 0.010), Vec3::new(0.0024, 0.0024, 0.010), 0.001, v.rot());
    nl.lathe(&mt(mat::PLASTIC, 0.78, 0.77, 0.72), v.at_h(0.0, 0.0, 0.017), v.n(), &[[0.0, 0.0], [0.004, 0.0], [0.0075, 0.003], [0.0085, 0.0065], [0.0075, 0.010], [0.004, 0.0125], [0.0, 0.013]], 16, true);
    let piece = b.add("nose lever", G_ENGINE, nl, Anim::slide(Drive::new(Input::FlapLever, -3.0 * NOSE_STEP), v.ay), v.o, Vec3::X, None);
    b.pieces[piece].hotspot = Some(Hotspot::wheel(v.n() * 0.024, 0.012, "flaps_up", "flaps_down"));

    // The nose wheel's tiller on the captain's side console.
    let mut t = Mesh::default();
    let tc = Vec3::new(-(SIDE_X + 0.10), SIDE_Y, EYE.z - 0.38);
    t.lathe(&COLUMN, tc, Vec3::Y, &[[0.010, 0.0], [0.010, 0.025], [0.055, 0.030], [0.060, 0.038], [0.055, 0.044], [0.0, 0.046]], 20, false);
    t.tube(&COLUMN, &[tc + Vec3::new(0.04, 0.044, 0.0), tc + Vec3::new(0.04, 0.080, 0.0)], &|_| 0.007, 8, true);
    b.add("tiller", G_ENGINE, t, Anim::hinge(Drive::new(Input::Steer, -1.8)), tc, Vec3::Y, None);
}

/// The four thrust levers (photographs of G-BOAG's pedestal): grey flat
/// blades side by side, each topped by a barrel-shaped grip across the
/// lever, so that together the grips make one bar the hand can push as a
/// whole, numbered 1 to 4; the outer two end in rounded caps. On the front
/// of each, under its grip, the reverse lever's finger lift (piggy-back,
/// lifted to select reverse).
fn throttles(b: &mut Builder) {
    for (k, x) in THR_X.iter().enumerate() {
        let piv = Vec3::new(*x, THR_PIVOT.y, THR_PIVOT.z);
        let mut m = Mesh::default();
        // The blade, its lower part upright and the upper part raked a little forward.
        let lo = Quat::IDENTITY;
        let hi = Quat::from_rotation_x(0.10);
        m.rbox(&LEVER, piv + Vec3::new(0.0, 0.200, 0.0), Vec3::new(0.0125, 0.052, 0.0050), 0.0025, lo);
        m.rbox(&LEVER, piv + Vec3::new(0.0, 0.268, -0.0035), Vec3::new(0.0125, 0.022, 0.0050), 0.0025, hi);
        // A lightening groove down its aft face.
        m.rbox(&PANEL_DK, piv + Vec3::new(0.0, 0.205, 0.0052), Vec3::new(0.0055, 0.040, 0.0004), 0.0003, lo);
        // The grip: a barrel across the lever, its ends waisted.
        let kc = piv + Vec3::new(0.0, 0.300, -0.008);
        let half = 0.0205;
        m.lathe(&GRIP, kc - Vec3::X * half, Vec3::X, &[[0.0, 0.0], [0.0110, 0.0], [0.0145, 0.0025], [0.0160, 0.0080], [0.0165, 0.0205], [0.0160, 0.0330], [0.0145, 0.0385], [0.0110, 0.041], [0.0, 0.041]], 20, true);
        // The rounded end caps on 1 and 4.
        if k == 0 || k == 3 {
            let s = if k == 0 { -1.0 } else { 1.0 };
            m.dome(&GRIP, kc + Vec3::X * (s * half), Vec3::X * s, 0.0135, 0.010, 14, 0.0);
        }
        // Its number, engraved on the grip's aft side.
        rect(&mut m, &legend_mat(style::TEXT, sid(["1", "2", "3", "4"][k]), GRIP.col), kc + Vec3::new(0.0, 0.006, 0.0152), Vec3::X, Vec3::new(0.0, 0.93, -0.37), 0.0045, 0.0045);
        let piece = b.add("thrust lever", G_ENGINE, m, Anim::hinge(Drive::new(Input::Throttle, -0.55).offset(0.28)), piv, Vec3::X, None);
        b.pieces[piece].hotspot = Some(Hotspot::wheel(kc - piv, 0.017, "throttle_up", "throttle_down"));

        // The reverse lever: hinged on the blade's front, its finger lift
        // forward of the grip; it rides with the thrust lever and lifts with the reversers.
        let mut r = Mesh::default();
        let rp = piv + Vec3::new(0.0, 0.235, -0.006);
        // (the lift stands up in front of the grip, its top level with the grip's, where the eye sees it)
        let lift = piv + Vec3::new(0.0, 0.312, -0.037);
        r.tube(&LEVER, &[rp, rp + Vec3::new(0.0, 0.035, -0.022), lift + Vec3::new(0.0, -0.008, 0.002)], &|_| 0.0035, 8, true);
        r.rbox(&mt(mat::PLASTIC, 0.05, 0.05, 0.055).pat(pat::KNURL), lift, Vec3::new(0.010, 0.0045, 0.0065), 0.0035, Quat::from_rotation_x(-0.3));
        let piece = b.add("reverse lever", G_ENGINE, r, Anim::hinge2(Drive::new(Input::Throttle, -0.55).offset(0.28), Drive::new(Input::Reverser, 0.35)), piv, Vec3::X, None);
        b.pieces[piece].hotspot = Some(Hotspot::hold(lift - piv, 0.010, "reversers"));
    }
}

/// The control columns and Concorde's ram's-horn yokes: from a hub on the
/// column two straight arms rise outward in a V, each bending up into a
/// grip with finger grooves. On the outboard grip the pitch trim's split
/// switch (thumb) and the red autopilot disconnect, on the inboard the
/// radio's press-to-transmit. (Shape from photographs; the switches'
/// positions are estimates.)
fn yokes(b: &mut Builder) {
    for sx in [-1.0f32, 1.0] {
        let x = sx * SEAT_X;
        // The control column, hinged at the floor.
        let base = Vec3::new(x, FLOOR, EYE.z - 0.64);
        let top = Vec3::new(x, EYE.y - 0.60, EYE.z - 0.52);
        let mut c = Mesh::default();
        c.lathe(&COLUMN, base, Vec3::Y, &[[0.060, 0.0], [0.060, 0.02], [0.046, 0.04], [0.042, 0.06]], 16, false);
        c.tube(&COLUMN, &[base + Vec3::Y * 0.05, top - Vec3::Y * 0.03], &|t| 0.038 - 0.008 * t, 14, false);
        // The rubber boot at its foot.
        c.lathe(&mt(mat::RUBBER, 0.03, 0.03, 0.032), base + Vec3::Y * 0.06, Vec3::Y, &[[0.044, 0.0], [0.048, 0.015], [0.042, 0.03], [0.047, 0.045], [0.041, 0.06], [0.045, 0.075], [0.040, 0.09], [0.036, 0.10]], 16, false);
        c.rbox(&COLUMN, top, Vec3::new(0.035, 0.030, 0.040), 0.018, Quat::IDENTITY);
        let ci = b.add("control column", G_ENGINE, c, Anim::hinge(Drive::new(Input::Pitch, 0.09)), base, Vec3::X, None);

        let hub = top + Vec3::new(0.0, 0.025, 0.035);
        let n = Vec3::new(0.0, 0.25, 1.0).normalize();
        let rot = Quat::from_rotation_arc(Vec3::Z, n);
        let at = |a: f32, c: f32, d: f32| hub + rot * Vec3::new(a, c, d);
        let mut y = Mesh::default();
        let mut ap_btn: Option<(Vec3, Vec3)> = None;
        // The hub: a rounded block, its face plate with four screws.
        y.rbox(&COLUMN, hub, Vec3::new(0.042, 0.032, 0.026), 0.014, rot);
        y.rbox(&mt(mat::SATIN, 0.22, 0.22, 0.23), at(0.0, 0.0, 0.0265), Vec3::new(0.026, 0.018, 0.0015), 0.004, rot);
        for (k, (a, c)) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].iter().enumerate() {
            y.screw(&SCREW_BLACK, at(a * 0.021, c * 0.013, 0.028), n, 0.0018, 600.0 + k as f32 + sx);
        }
        for s in [-1.0f32, 1.0] {
            // The arm: out and up from the hub, then bending up into the grip.
            let arm = hp::catmull(&[at(s * 0.030, -0.004, 0.0), at(s * 0.080, 0.040, 0.0), at(s * 0.135, 0.092, 0.0), at(s * 0.152, 0.112, 0.0)], 4);
            y.tube(&COLUMN, &arm, &|t| 0.0150 - 0.002 * t, 12, false);
            // The grip, along its own axis, with four finger grooves.
            let g0 = at(s * 0.150, 0.110, 0.0);
            let g1 = at(s * 0.178, 0.205, 0.0);
            let ax = (g1 - g0).normalize();
            let len = (g1 - g0).length();
            let prof: Vec<[f32; 2]> = [[0.0135, 0.0], [0.0160, 0.006], [0.0178, 0.015], [0.0160, 0.022], [0.0180, 0.031], [0.0160, 0.039], [0.0180, 0.048], [0.0160, 0.056], [0.0180, 0.065], [0.0175, 0.078], [0.0165, 0.088], [0.0130, 0.0955], [0.0, 0.098]].iter().map(|p| [p[0], p[1] * len / 0.098]).collect();
            y.lathe(&YOKE_GRIP, g0, ax, &prof, 16, true);
            let outboard = s == sx;
            // (across the grip, toward the pilot)
            let aft = n;
            let side = (ax.cross(aft)).normalize() * s;
            if outboard {
                // The pitch trim switch under the thumb at the grip's top: two split rocker halves.
                for d in [-0.0045f32, 0.0045] {
                    y.rbox(&mt(mat::PLASTIC, 0.02, 0.02, 0.022), g1 - ax * 0.010 + aft * 0.0165 + side * d, Vec3::new(0.0032, 0.0055, 0.0030), 0.0012, Quat::from_mat3(&glam::Mat3::from_cols(side, ax, aft)));
                }
                // The autopilot disconnect: red, on the grip's inboard face
                // (its own piece, below, to carry the captain's target).
                ap_btn = Some((g1 - ax * 0.030 - side * 0.0165, -side));
            } else {
                // The press-to-transmit, black, on the grip's top front.
                y.lathe(&mt(mat::PLASTIC, 0.02, 0.02, 0.022), g1 - ax * 0.014 - aft * 0.016, -aft, &[[0.0050, 0.0], [0.0050, 0.003], [0.0, 0.0035]], 10, true);
            }
        }
        let yi = b.add("yoke", G_ENGINE, y, Anim::hinge(Drive::new(Input::Roll, -0.8)), hub, n, Some(ci));
        if let Some((c, out)) = ap_btn {
            let mut d = Mesh::default();
            d.lathe(&mt(mat::PLASTIC, 0.45, 0.03, 0.02), c, out, &[[0.0055, 0.0], [0.0055, 0.002], [0.0045, 0.004], [0.0, 0.0045]], 12, true);
            let di = b.add("ap disc button", G_ENGINE, d, Anim::Fixed, Vec3::ZERO, Vec3::X, Some(yi));
            // The captain's is live: off only (`ap_disc`), as on the G650's yoke.
            if sx < 0.0 {
                b.pieces[di].hotspot = Some(Hotspot::click(c + out * 0.004, 0.0075, "ap_disc"));
            }
        }
    }
}

/// The rudder pedals with their toe brakes, hanging under the panel: an arm
/// to each, the pedal's frame, a ribbed rubber tread.
fn pedals(b: &mut Builder) {
    for sx in [-1.0f32, 1.0] {
        let x = sx * SEAT_X;
        for dx in [-0.10f32, 0.10] {
            let mut p = Mesh::default();
            let pv = Vec3::new(x + dx, FLOOR + 0.42, EYE.z - 1.04);
            let pc = Vec3::new(x + dx, FLOOR + 0.18, EYE.z - 0.97);
            p.tube(&STEEL, &[pv, pv + Vec3::new(0.0, -0.12, 0.02), pc + Vec3::new(0.0, 0.04, -0.012)], &|_| 0.011, 8, true);
            let tilt = Quat::from_rotation_x(-0.35);
            p.rbox(&ALU, pc + tilt * Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.048, 0.088, 0.008), 0.006, tilt);
            p.rbox(&RUBBER, pc + tilt * Vec3::new(0.0, -0.012, 0.009), Vec3::new(0.041, 0.068, 0.0022), 0.002, tilt);
            for k in 0..8 {
                p.rbox(&RUBBER, pc + tilt * Vec3::new(0.0, -0.070 + k as f32 * 0.016, 0.0115), Vec3::new(0.038, 0.0025, 0.0018), 0.0012, tilt);
            }
            // The toe brake's part along the top, a seam under it.
            p.rbox(&mt(mat::ALU, 0.30, 0.30, 0.31), pc + tilt * Vec3::new(0.0, 0.072, 0.010), Vec3::new(0.045, 0.012, 0.004), 0.003, tilt);
            let piece = b.add("rudder pedal", G_ENGINE, p, Anim::hinge2(Drive::new(Input::Yaw, dx.signum() * 0.18), Drive::new(Input::Brake(dx.signum()), 0.14)), pv, Vec3::X, None);
            b.pieces[piece].hotspot = Some(Hotspot::hold(pc - pv, 0.038, if dx < 0.0 { "brake_left" } else { "brake_right" }));
        }
    }
}

/// The AFCS controls the simulated autopilot answers to: the mode buttons,
/// the engage levers (autothrottle, autopilot) and the selector knobs.
fn afcs_controls(b: &mut Builder, f: &Face) {
    let g = f.sub(0.0, 0.0, 0.0071);
    for (s, id) in AFCS_LIVE {
        let (px, v) = AFCS_TOP.iter().map(|t| (t, AFCS_V[0])).chain(AFCS_LOW.iter().map(|t| (t, AFCS_V[1]))).find(|(t, _)| t.1 == s).map(|(t, v)| (t.0, v)).unwrap();
        let u = afcs_u(px);
        let mut k = Mesh::default();
        afcs_button(&mut k, &g, u, v, s);
        let i = b.fixed("afcs button", G_ENGINE, k);
        b.pieces[i].hotspot = Some(Hotspot::click(g.at_h(u, v, 0.007), 0.0095, id));
    }
    for (px, id) in [(65.0f32, "ap_at"), (130.0, "ap_at"), (598.0, "ap"), (660.0, "ap")] {
        let u = afcs_u(px);
        let mut k = Mesh::default();
        engage_paddle(&mut k, &g, u, AFCS_V[3] + 0.004);
        let i = b.fixed("afcs engage lever", G_ENGINE, k);
        b.pieces[i].hotspot = Some(Hotspot::click(g.at_h(u, AFCS_V[3] + 0.007, 0.009), 0.0095, id));
    }
    // The selectors: speed and altitude big and knurled, heading and course
    // small with a white pointer, their counters above them.
    for (px, r, up, dn) in [(222.0f32, 0.0095f32, "ap_spd_up", "ap_spd_down"), (398.0, 0.0068, "ap_hdg_right", "ap_hdg_left"), (513.0, 0.0068, "obs_right", "obs_left"), (1030.0, 0.0095, "ap_alt_up", "ap_alt_down")] {
        let u = afcs_u(px);
        let c = g.at(u, AFCS_V[3]);
        let mut k = Mesh::default();
        let mat = if r > 0.008 { mt(mat::PLASTIC, 0.03, 0.03, 0.032).pat(pat::KNURL) } else { hp::KNOB };
        k.lathe(&mat, c, g.n(), &[[r * 1.15, 0.0], [r * 1.15, r * 0.25], [r, r * 0.35], [r, r * 1.05], [r * 0.88, r * 1.25], [0.0, r * 1.28]], 18, false);
        if r < 0.008 {
            // A white triangle pointer on its face.
            k.rbox(&hp::INK, c + g.n() * (r * 1.29) + g.ay * (r * 0.45), Vec3::new(r * 0.16, r * 0.45, 0.0003), 0.0001, g.rot());
        }
        let i = b.fixed("afcs selector", G_ENGINE, k);
        b.pieces[i].hotspot = Some(Hotspot::wheel(c + g.n() * (r * 1.28), 0.0105, up, dn));
    }
}

// ---------------------------------------------------------------- what the eye sees

/// Does a look from the seat end on the flight deck, rather than out through
/// the windscreen or a side window? Followed out to the skin: it is a window
/// only where the skin has an opening.
pub fn sees_inside(eye: Vec3, d: Vec3) -> bool {
    let d = d.normalize_or_zero();
    let mut t = 0.04;
    while t < 6.0 {
        let p = eye + d * t;
        if p.z > Z1 || p.z < WS_Z[0] || p.y < FLOOR {
            return true;
        }
        if outside(p) >= 0.0 {
            let [_, hw, top, mid, bot] = fuse_at(-p.z);
            let h = if p.y >= mid { top - mid } else { mid - bot };
            let a = ((p.y - mid) / h).atan2((p.x / hw).abs());
            let screen = p.z < WS_Z[1] && a > WS_A;
            let side = SW_Z.iter().any(|w| p.z > w[0] && p.z < w[1]) && a > SW_A[0] && a < SW_A[1];
            return !(screen || side);
        }
        t += 0.02;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nothing on the flight deck pokes out through the skin, or stands in a window's opening.
    #[test]
    fn flight_deck_fits_inside_the_skin() {
        let mut b = Builder::default();
        build(&mut b);
        let mut n = 0;
        let mut worst = ("", Vec3::ZERO, -1.0f32);
        for p in &b.pieces {
            for v in &p.mesh.v {
                let q = Vec3::from(v.pos);
                if !(outside(q) < 0.0 && q.z > -25.3 && q.z < -20.0 && q.y > FLOOR - 0.05) && outside(q) > worst.2 {
                    worst = (p.name, q, outside(q));
                }
                n += 1;
            }
        }
        assert!(worst.0.is_empty(), "{} is outside the skin at {:?} ({:.3})", worst.0, worst.1, worst.2);
        for p in &b.pieces {
            println!("  {}: {} vertices", p.name, p.mesh.v.len());
        }
        println!("{} flight deck pieces, {n} vertices, all inside the skin", b.pieces.len());
    }

    #[test]
    fn the_captain_sees_out_ahead_and_to_his_left() {
        let dir = |yaw: f32, pitch: f32| Vec3::new(yaw.sin() * pitch.cos(), -pitch.sin(), -yaw.cos() * pitch.cos());
        assert!(!sees_inside(EYE, dir(0.0, -0.05)), "ahead, a little up: the windscreen");
        assert!(sees_inside(EYE, dir(0.0, 0.5)), "down ahead: the panel");
        assert!(sees_inside(EYE, dir(0.0, -1.4)), "up: the roof");
        assert!(!sees_inside(EYE, dir(-1.4, 0.3)), "to the left, a little down: a side window");
        assert!(sees_inside(EYE, dir(2.6, 0.1)), "back to the right: the engineer's panel");
    }
}
