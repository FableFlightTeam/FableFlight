//! The X-15's cockpit: a narrow tub in the round nose under a metal canopy
//! with a window either side of its nose. The layout is the flight manual's
//! panel and console figures (NASA's X-15 flight manual as reproduced at
//! x-15.sierrafoot.org: "panel", "panel labels", "cockpit left", "cockpit
//! right" and "controls"); positions are read off those figures by eye and
//! scaled to this fuselage, so treat them as estimates to a few centimetres.
//!
//! - The main panel, its top arched under the canopy: airspeed and Mach on the
//!   left over the altimeter, the accelerometer and angle of attack inboard of
//!   them, the heading (azimuth) on top in the middle over the attitude
//!   indicator, the Mach number (for its inertial speed) and vertical speed to
//!   the right, the clock and hydraulic pressure at the right edge. A column
//!   of the engine's warning lights at the left edge.
//! - Lower left, the engine's panel: ENGINE MASTER, the igniter (IGNITER
//!   IDLE) and the button that primes the turbopump and runs it up to idle
//!   (TURBOPUMP IDLE), with the chamber pressure, propellant and turbopump
//!   speed dials. Outboard of it the landing gear's T-handle and the
//!   ventral's jettison handle.
//! - The left console: the throttle quadrant (the throttle outboard, the
//!   upper and lower speed brake handles inboard of it, the flap switch on
//!   top at its front) and ahead of it the ballistic control stick (the
//!   reaction controls: it moves as the rockets fire, commanded by the game's
//!   one stick).
//! - The right console: the side stick for high g (moves with the centre
//!   stick: the game has one set of controls), the stability augmentation
//!   and radio panels.
//! - The centre stick (trim on its top), the pedals (no brakes: it lands on
//!   skids), the ejection seat, and the canopy's handle on the right wall.
//!
//! The dials are plane.wgsl's `gauge` faces fed by game/scene.rs
//! `instruments`: for this aircraft (kind 14) the jet engine's slots read the
//! turbopump's speed, the chamber pressure (psi) in place of exhaust
//! temperature, the propellant on board, and a Mach meter to 7.
//! Decorative: the side stick's own authority, the
//! radios, the made-up switches on the console panels.
use super::*;
use crate::aircraft::b747::deck::{legend_mat, rect, sid, style, Face};
use crate::aircraft::c172::cabin::gauge;
use crate::aircraft::fa18::pit as hp;
use crate::aircraft::Hotspot;
use glam::{Mat3, Quat, Vec2, Vec3};
use hp::{BEZEL, BLK, GLARE, RED_LENS};

// The tub and consoles: a mid grey, the panels black (photographs of the
// X-15s in the National Air and Space Museum and the Air Force Museum; the
// exact paint is an estimate).
const GREY: Mat = mt(mat::SATIN, 0.085, 0.088, 0.095).pat(pat::PIT);
/// The tub's walls, a shade darker than the consoles (photographs of the
/// cockpit: dark grey sides, the consoles lighter against them).
const WALL: Mat = mt(mat::SATIN, 0.048, 0.050, 0.054).pat(pat::PIT);
const GREY_DK: Mat = mt(mat::SATIN, 0.040, 0.042, 0.046).pat(pat::PIT);
const SEAT_M: Mat = mt(mat::SATIN, 0.060, 0.062, 0.066).pat(pat::PIT);
const CUSHION: Mat = mt(mat::FABRIC, 0.050, 0.046, 0.040);
const HARNESS: Mat = mt(mat::FABRIC, 0.20, 0.17, 0.10);
const YELLOW: Mat = mt(mat::PAINT, 0.62, 0.42, 0.02);
const GRIP: Mat = mt(mat::PLASTIC, 0.016, 0.016, 0.018);
const AMBER_LENS: Mat = mt(mat::LAMP, 1.0, 0.50, 0.04).x(lamp::ANNUNC);

// ---------------------------------------------------------------- where things are

const FT: f32 = 0.3048;
/// A station (ft from the nose, as the drawings give it) in the body frame.
const fn zf(ft: f32) -> f32 {
    (ft - 29.6) * FT
}
/// The body's centre line's height (x15.py ZC).
const ZC: f32 = -0.25 * FT;
/// The pilot's eye: ft 10.8, upright in the seat under the canopy's crown.
pub const EYE: Vec3 = Vec3::new(0.0, 0.48, zf(10.8));
/// The tub's front (behind the instrument panel) and back (behind the seat's headrest).
pub const Z0: f32 = zf(7.2);
pub const Z1: f32 = zf(13.4);
/// The canopy over its opening (x15.py CANOPY_FT).
const OPEN: [f32; 2] = [zf(6.9), zf(16.8)];
/// Each window's outline (x15.py WINDOW): station (ft), distance out (m).
const WINDOW: [[f32; 2]; 4] = [[7.45, 0.046], [9.95, 0.046], [10.50, 0.300], [8.55, 0.330]];
/// The canopy's section (x15.py CANOPY_P, POST, VEE_FT): how its facets
/// crowd toward the ridge, the centre post's half width, and where its
/// front's V gives way to the rounded section.
const CANOPY_P: f32 = 0.85;
const POST: f32 = 0.03;
const VEE_FT: [f32; 2] = [10.0, 11.4];
/// Half the angle round the top of the body the opening takes (x15.py CANOPY_OPEN).
const SILL_A: f32 = 38.0 * std::f32::consts::PI / 180.0;
/// The canopy's crown (x15.py CANOPY): station (ft), height.
const CROWN: [[f32; 2]; 7] = [[7.6, 0.58], [8.6, 0.67], [9.8, 0.712], [11.5, 0.716], [13.5, 0.714], [15.3, 0.70], [16.8, 0.668]];
/// The canopy's lining stands this far inside it (x15.py `canopy`).
const LINING: f32 = 0.025;

fn ft_of(z: f32) -> f32 {
    29.6 + z / FT
}
fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// The round body's radius at station z (the side fairings and the dorsal lie outside it).
fn radius(z: f32) -> f32 {
    let r = super::fuse_at(-z);
    ((r[1] - r[3]) * 0.5).min(0.686)
}
/// The canopy's edge on the skin: half width and height.
fn sill(z: f32) -> (f32, f32) {
    let r = radius(z);
    (r * SILL_A.sin(), ZC + r * SILL_A.cos())
}
fn crown(z: f32) -> f32 {
    let ft = ft_of(z).max(6.91);
    if ft < CROWN[0][0] {
        let z0 = sill(zf(6.9)).1 + 0.02;
        return z0 + (CROWN[0][1] - z0) * (ft - 6.9) / (CROWN[0][0] - 6.9);
    }
    for w in CROWN.windows(2) {
        if ft <= w[1][0] {
            return w[0][1] + (w[1][1] - w[0][1]) * (ft - w[0][0]) / (w[1][0] - w[0][0]);
        }
    }
    CROWN[CROWN.len() - 1][1]
}
/// The height of the canopy's lining at station z, x out (x15.py `canopy_z`
/// grown by -LINING): ahead its front is a V, two flat faces meeting at the
/// centre post; behind them the section rounds out. None outside it.
fn lining_y(z: f32, x: f32) -> Option<f32> {
    let (sx, sy) = sill(z);
    let w = sx - LINING;
    let ax = x.abs();
    if ax >= w {
        return None;
    }
    let zt = crown(z) - LINING;
    let v = 1.0 - smooth(VEE_FT[0], VEE_FT[1], ft_of(z));
    let c = (ax / w).powf(1.0 / CANOPY_P);
    let sn = (1.0 - c * c).max(0.0).sqrt();
    let round = sy + (zt - sy) * sn.powf(0.45);
    let vee = sy + (zt - sy) * ((w - ax) / (w - POST)).min(1.0);
    Some(round + (vee - round) * v)
}
/// Inside a window's outline (x15.py `in_window`), at station z, x out.
fn in_window(z: f32, x: f32) -> bool {
    let (ft, ax) = (ft_of(z), x.abs());
    let mut inside = false;
    for k in 0..4 {
        let ([f0, x0], [f1, x1]) = (WINDOW[k], WINDOW[(k + 1) % 4]);
        if (f0 > ft) != (f1 > ft) && ax < x0 + (x1 - x0) * (ft - f0) / (f1 - f0) {
            inside = !inside;
        }
    }
    inside
}
/// Under the canopy: how high things may stand at station z, x out.
fn glass_y(z: f32, x: f32) -> f32 {
    lining_y(z, x).unwrap_or(sill(z).1) - 0.006
}
/// The tub's side walls, inside the skin below the sill.
fn wall_x(z: f32, y: f32) -> f32 {
    let r = radius(z);
    let dy = y.min(sill(z).1) - ZC;
    (r * r - dy * dy).max(0.0).sqrt() - 0.03
}
/// How far out the inside reaches at station z, height y.
fn reach(z: f32, y: f32) -> f32 {
    let (sx, sy) = sill(z);
    if y <= sy {
        return wall_x(z, y);
    }
    let (mut lo, mut hi) = (0.0, sx - LINING);
    if glass_y(z, 0.0) < y {
        return 0.0;
    }
    for _ in 0..20 {
        let m = (lo + hi) * 0.5;
        if glass_y(z, m) >= y { lo = m } else { hi = m }
    }
    (lo - 0.01).max(0.0)
}
/// The floor: over the nose wheel's well at the pedals, stepping down a ramp to the seat's.
fn floor_y(z: f32) -> f32 {
    let t = smooth(-6.30, -5.95, z);
    -0.17 + (-0.50 + 0.17) * t
}

// ---------------------------------------------------------------- the cockpit

pub fn build(b: &mut Builder) {
    let mut tub = Mesh::default();
    walls(&mut tub);
    bulkheads(&mut tub);
    b.fixed("cockpit tub", G_ENGINE, tub);

    let f = panel_face();
    let mut p = Mesh::default();
    panel(&mut p, &f);
    hood(&mut p);
    pedestal(&mut p);
    b.fixed("instrument panel", G_ENGINE, p);

    let mut c = Mesh::default();
    consoles(&mut c);
    b.fixed("consoles", G_ENGINE, c);

    let mut s = Mesh::default();
    seat(&mut s);
    b.fixed("ejection seat", G_ENGINE, s);

    panel_controls(b, &f);
    throttle_quadrant(b);
    sticks(b);
    pedals(b);
    canopy_handle(b);
}

// ---------------------------------------------------------------- walls, floor, bulkheads

fn walls(m: &mut Mesh) {
    for s in [-1.0f32, 1.0] {
        m.patch(&WALL, 64, 10, s < 0.0, |u, v| {
            let z = Z0 + (Z1 - Z0) * u;
            let (_, sy) = sill(z);
            let y = floor_y(z) - 0.02 + (sy + 0.004 - floor_y(z) + 0.02) * v;
            (Vec3::new(s * wall_x(z, y), y, z), [z, y], 0.0)
        });
        // The sill's rounded lip, with the canopy's lock hooks along it.
        let lip: Vec<Vec3> = (0..=48).map(|i| {
            let z = Z0 + 0.03 + (Z1 - Z0 - 0.06) * i as f32 / 48.0;
            let (sx, sy) = sill(z);
            Vec3::new(s * (sx - 0.034), sy - 0.004, z)
        }).collect();
        m.tube(&GREY, &lip, &|_| 0.008, 10, true);
        for k in 0..6 {
            let z = Z0 + 0.25 + k as f32 * 0.30;
            let (sx, sy) = sill(z);
            let p = Vec3::new(s * (sx - 0.046), sy - 0.014, z);
            m.rbox(&GREY_DK, p, Vec3::new(0.007, 0.011, 0.015), 0.003, Quat::IDENTITY);
            m.bolt(&STEEL, p + Vec3::new(-s * 0.007, 0.0, 0.0), Vec3::X * -s, 0.0032);
        }
        // A row of screws along the wall's panel joint, above the consoles.
        for k in 0..18 {
            let z = Z0 + 0.12 + (Z1 - Z0 - 0.24) * k as f32 / 17.0;
            let y = CON_Y + 0.07;
            m.screw(&SCREW_PAINT, Vec3::new(s * (wall_x(z, y) - 0.0005), y, z), Vec3::X * -s, 0.0022, k as f32 + s);
        }
    }
    // The floor, gritty where the boots go.
    m.patch(&hp::FLOOR_M, 6, 32, true, |u, v| {
        let z = Z0 + (Z1 - Z0) * v;
        let y = floor_y(z);
        let x = (u * 2.0 - 1.0) * (wall_x(z, y) + 0.01);
        (Vec3::new(x, y, z), [x, z], 0.0)
    });
}

/// The bulkhead ahead of the pedals, the one behind the seat, and the deck over
/// the equipment bay under the canopy's back half.
fn bulkheads(m: &mut Mesh) {
    let top0 = sill(Z0).1;
    m.patch(&GREY_DK, 10, 5, false, |u, v| {
        let y = floor_y(Z0) - 0.02 + (top0 - floor_y(Z0) + 0.02) * v;
        let x = (u * 2.0 - 1.0) * (reach(Z0, y) + 0.008);
        (Vec3::new(x, y, Z0 + 0.005), [x, y], 0.0)
    });
    const DECK: f32 = 0.42;
    m.patch(&GREY, 12, 8, true, |u, v| {
        let y = floor_y(Z1) - 0.02 + (DECK - floor_y(Z1) + 0.02) * v;
        let x = (u * 2.0 - 1.0) * (reach(Z1, y) + 0.008);
        (Vec3::new(x, y, Z1 - 0.004), [x, y], 0.0)
    });
    let z_end = OPEN[1] - 0.04;
    m.patch(&GREY, 6, 16, true, |u, v| {
        let z = Z1 + (z_end - Z1) * v;
        let x = (u * 2.0 - 1.0) * (reach(z, DECK) + 0.008);
        (Vec3::new(x, DECK, z), [x, z], 0.0)
    });
    // Its access panels, screwed down, and a red placard.
    for (k, z) in [Z1 + 0.25, Z1 + 0.65].iter().enumerate() {
        m.rbox(&GREY_DK, Vec3::new(0.0, DECK + 0.002, *z), Vec3::new(0.16, 0.002, 0.15), 0.002, Quat::IDENTITY);
        for (du, dv) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            m.screw(&SCREW_BLACK, Vec3::new(du * 0.15, DECK + 0.004, z + dv * 0.14), Vec3::Y, 0.0022, k as f32 * 4.0 + du + dv);
        }
    }
    let pl = Face::new(Vec3::new(-0.16, 0.30, Z1 - 0.005), -Vec3::X, Vec3::Y);
    rect(m, &legend_mat(style::RED_PLACARD, sid("DANGER"), GREY.col), pl.o, pl.ax, pl.ay, 0.035, 0.012);
}

// ---------------------------------------------------------------- the instrument panel

/// The main panel, leaning back 12 degrees, 0.68 m ahead of the eye.
fn panel_face() -> Face {
    let t = 12f32.to_radians();
    Face::new(Vec3::new(0.0, 0.17, -6.42), Vec3::X, Vec3::new(0.0, t.cos(), -t.sin()))
}
/// Its outline: straight sides, the top arched under the canopy.
const PANEL_W: f32 = 0.33;
const PANEL_B: f32 = -0.20;
const PANEL_S: f32 = 0.09;
const PANEL_T: f32 = 0.235;
fn panel_outline() -> Vec<Vec2> {
    let mut v = vec![Vec2::new(-PANEL_W, PANEL_B), Vec2::new(PANEL_W, PANEL_B)];
    for k in 0..=16 {
        let a = k as f32 / 16.0 * std::f32::consts::PI;
        v.push(Vec2::new(PANEL_W * a.cos(), PANEL_S + (PANEL_T - PANEL_S) * a.sin()));
    }
    v
}

fn panel(m: &mut Mesh, f: &Face) {
    m.slab(&BLK, &hp::wind(panel_outline(), false), &[], f.o, f.ax, f.ay, 0.03);
    // the frame round its edge
    let rim: Vec<Vec3> = panel_outline().iter().map(|p| f.at_h(p.x * 0.995, p.y, 0.002)).collect();
    m.tube(&GREY_DK, &rim, &|_| 0.005, 8, true);
    // Flight instruments.
    let sr = |m: &mut Mesh, u, v, r, id, seed| hp::instrument(m, f, u, v, r, id, seed);
    sr(m, -0.215, 0.120, 0.042, G_MACH_IAS, 1.0);
    sr(m, -0.215, 0.018, 0.042, gauge::ALT, 2.0);
    sr(m, -0.105, 0.150, 0.030, G_ACCEL, 3.0);
    sr(m, 0.0, 0.168, 0.033, gauge::HI, 5.0);
    sr(m, 0.115, 0.140, 0.033, gauge::MACH, 6.0);
    sr(m, 0.115, 0.040, 0.033, gauge::VSI, 7.0);
    sr(m, 0.225, 0.120, 0.027, gauge::CLOCK, 8.0);
    sr(m, 0.225, 0.040, 0.027, G_HYD, 9.0);
    // The angle of attack: a vertical scale in a tall window.
    window(m, f, -0.105, 0.050, 0.020, 0.040, G_AOA, 10.0);
    // The attitude indicator in its square case.
    m.rbox(&BLK, f.at_h(0.0, 0.058, 0.006), Vec3::new(0.066, 0.066, 0.006), 0.004, f.rot());
    let c = f.at_h(0.0, 0.058, 0.0125);
    m.disc(&mt(mat::GAUGE, 0.02, 0.02, 0.02).x(gauge::AI), c, f.n(), f.ay, 0.056, 40);
    m.lathe(&BLK, c, f.n(), &[[0.056, 0.0], [0.056, 0.005], [0.059, 0.0065], [0.062, 0.006]], 40, false);
    for (k, (du, dv)) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].iter().enumerate() {
        m.screw(&SCREW_BLACK, f.at_h(du * 0.060, 0.058 + dv * 0.060, 0.012), f.n(), 0.0019, 20.0 + k as f32);
    }
    // The engine's warning lights down the left edge.
    let lamps = ["FIRE", "ENG", "READY", "IDLE", "VALVE", "IGN", "PUMPS", "VIB"];
    for (k, s) in lamps.iter().enumerate() {
        let lens = if *s == "FIRE" { &RED_LENS } else { &AMBER_LENS };
        hp::light(m, f, -0.298, 0.170 - k as f32 * 0.021, 0.014, 0.0075, sid(s), lens);
    }
    // The engine's dials along the bottom: chamber pressure, propellant, the
    // turbopump's speed; the hydraulic pressure's twin.
    sr(m, -0.040, -0.130, 0.032, gauge::JET_EGT, 11.0);
    sr(m, 0.045, -0.130, 0.030, gauge::JET_FUEL, 12.0);
    sr(m, 0.125, -0.130, 0.027, gauge::JET_RPM, 13.0);
    sr(m, 0.200, -0.130, 0.024, G_HYD, 14.0);
    // Lower right: a blank plate and the oxygen's panel, made-up switches.
    hp::plate(m, f, 0.235, -0.190, 0.325, -0.070, 15.0);
    hp::populate(m, f, 0.239, -0.186, 0.321, -0.074, 15.0, Some("OXY"));
    // The engine's switch plate (its switches are pieces: `panel_controls`).
    hp::plate(m, f, -0.270, -0.190, -0.100, -0.072, 16.0);
    let g = f.sub(0.0, 0.0, 0.0043);
    hp::word(m, &g, -0.235, -0.085, 0.0042, "MASTER");
    hp::word(m, &g, -0.180, -0.085, 0.0042, "IGN");
    hp::word(m, &g, -0.128, -0.085, 0.0042, "PUMPS");
    hp::word(m, &g, -0.128, -0.145, 0.0042, "IDLE");
    hp::word(m, &g, -0.235, -0.178, 0.0040, "RESET");
    hp::toggle(m, &g, -0.200, -0.168, false);
    hp::toggle(m, &g, -0.160, -0.168, false);
    hp::word(m, &g, -0.305, -0.022, 0.0036, "LDG GEAR");
    hp::word(m, &g, -0.305, -0.122, 0.0040, "JETT");
}

/// This aircraft's dials that are the Blackbird's faces (plane.wgsl `sr71_gauge`).
const G_AOA: f32 = 83.0;
const G_ACCEL: f32 = 85.0;
const G_HYD: f32 = 87.0;
const G_MACH_IAS: f32 = 93.0;

/// A rectangular instrument face sunk into its case.
fn window(m: &mut Mesh, f: &Face, u: f32, v: f32, hx: f32, hy: f32, id: f32, seed: f32) {
    m.rbox(&BLK, f.at_h(u, v, 0.006), Vec3::new(hx + 0.007, hy + 0.007, 0.006), 0.003, f.rot());
    rect(m, &mt(mat::GAUGE, 0.02, 0.02, 0.02).x(id), f.at_h(u, v, 0.0125), f.ax, f.ay, hx, hy);
    for (k, (du, dv)) in [(-1.0f32, -1.0f32), (1.0, 1.0)].iter().enumerate() {
        m.screw(&SCREW_BLACK, f.at_h(u + du * (hx + 0.0045), v + dv * (hy + 0.0045), 0.012), f.n(), 0.0016, seed + k as f32);
    }
}

/// The glare shield over the panel, running forward to the canopy's nose.
/// How far forward the glareshield reaches over the panel.
const HOOD_D: f32 = 0.11;

fn hood(m: &mut Mesh) {
    let f = panel_face();
    let top: Vec<Vec3> = panel_outline().iter().skip(2).map(|p| f.at_h(p.x * 1.02, p.y + 0.004, 0.01)).collect();
    let nz = 8;
    let rows: Vec<Vec<SP>> = (0..=nz).map(|i| {
        let t = i as f32 / nz as f32;
        // (A short cowl straight forward over the panel's arch, tapering a
        // little, kept under the canopy and inside the walls.)
        top.iter().map(|p| {
            let z = p.z - HOOD_D * t;
            let y = (p.y + 0.012 * t).min(glass_y(z, p.x * (1.0 - 0.12 * t)) - 0.02);
            let lim = (reach(z, y) - 0.006).max(0.02);
            (Vec3::new((p.x * (1.0 - 0.12 * t)).clamp(-lim, lim), y, z), [p.x, z], 0.0)
        }).collect()
    }).collect();
    m.grid(&GLARE.pat(pat::PIT), &rows, false, false);
    let lip: Vec<Vec3> = top.iter().map(|p| *p + Vec3::new(0.0, -0.004, 0.004)).collect();
    m.tube(&GLARE, &lip, &|_| 0.007, 8, true);
}

/// Between the knees under the panel: the stability augmentation's panel.
fn pedestal(m: &mut Mesh) {
    let z = -6.33;
    let (y0, y1) = (floor_y(z) + 0.002, -0.02);
    m.rbox(&GREY_DK, Vec3::new(0.0, (y0 + y1) * 0.5, z), Vec3::new(0.085, (y1 - y0) * 0.5, 0.05), 0.006, Quat::IDENTITY);
    let f = Face::new(Vec3::new(0.0, (y0 + y1) * 0.5, z + 0.05), Vec3::X, Vec3::Y);
    hp::plate(m, &f, -0.078, -0.055, 0.078, 0.055, 30.0);
    hp::populate(m, &f, -0.074, -0.051, 0.074, 0.051, 30.0, Some("STAB AUG"));
}

// ---------------------------------------------------------------- the consoles

/// The consoles' tops (elbow height) and their inner edges.
const CON_Y: f32 = 0.0;
const CON_X: f32 = 0.25;
const CON_Z: [f32; 2] = [-6.25, -5.08];

fn consoles(m: &mut Mesh) {
    let [z0, z1] = CON_Z;
    for s in [-1.0f32, 1.0] {
        let fl = |z: f32| floor_y(z) - 0.01;
        m.patch(&GREY, 12, 2, s > 0.0, |u, v| {
            let z = z0 + (z1 - z0) * u;
            let y = fl(z) + (CON_Y - fl(z)) * v;
            (Vec3::new(s * CON_X, y, z), [z, y], 0.0)
        });
        let xo = |z: f32| s * (wall_x(z, CON_Y) + 0.004);
        hp::quad_to(m, &GREY, [Vec3::new(s * CON_X, fl(z0), z0), Vec3::new(xo(z0), fl(z0), z0), Vec3::new(xo(z0), CON_Y, z0), Vec3::new(s * CON_X, CON_Y, z0)], Vec3::new(0.0, 0.3, z0 - 1.0));
        m.patch(&GREY, 2, 16, s > 0.0, |u, v| {
            let z = z0 + (z1 - z0) * v;
            let x = s * CON_X + (xo(z) - s * CON_X) * u;
            (Vec3::new(x, CON_Y, z), [x, z], 0.0)
        });
        m.tube(&GREY, &[Vec3::new(s * CON_X, CON_Y - 0.004, z0), Vec3::new(s * CON_X, CON_Y - 0.004, z1)], &|_| 0.006, 10, true);
    }
    // Panels on them, looking down: u is x, v forward.
    let f = Face::new(Vec3::new(0.0, CON_Y, 0.0), Vec3::X, -Vec3::Z);
    let fill = |m: &mut Mesh, s: f32, za: f32, zb: f32, seed: f32, title: Option<&str>| {
        let xo = wall_x((za + zb) * 0.5, CON_Y).min(wall_x(za, CON_Y)).min(wall_x(zb, CON_Y)) - 0.006;
        let (ua, ub) = if s < 0.0 { (-xo, -CON_X - 0.003) } else { (CON_X + 0.003, xo) };
        hp::plate(m, &f, ua, -zb, ub, -za, seed);
        hp::populate(m, &f, ua + 0.004, -zb + 0.004, ub - 0.004, -za - 0.004, seed, title);
    };
    // Left: behind the throttle, the radio and lights; ahead of it the reaction controls' panel.
    hp::plate(m, &f, -wall_x(-6.15, CON_Y) + 0.006, 6.05, -CON_X - 0.003, 6.25, 40.0);
    fill(m, -1.0, -5.62, -5.36, 41.0, Some("UHF"));
    fill(m, -1.0, -5.36, -5.08, 42.0, Some("LIGHTS"));
    // Right: the stability augmentation's gains, the electrics, the oxygen.
    fill(m, 1.0, -6.25, -6.02, 43.0, Some("SAS"));
    fill(m, 1.0, -5.70, -5.40, 44.0, Some("ELEC"));
    fill(m, 1.0, -5.40, -5.08, 45.0, Some("OXY"));
    // The horizontal stabilizer's position: a scale beside the side stick.
    let fs = f.sub(0.0, 0.0, 0.0043);
    hp::plate(m, &f, 0.44, 5.72, 0.52, 6.00, 46.0);
    rect(m, &mt(mat::GAUGE, 0.02, 0.02, 0.02).x(gauge::TRIM_SCALE), fs.at_h(0.48, 5.86, 0.001), fs.ax, fs.ay, 0.018, 0.10);
}

// ---------------------------------------------------------------- the seat

/// The seat: a bucket and back with a padded headrest, the armrests with the
/// ejection grips at their fronts, the harness. (The real seat's folding
/// stabilisation booms are not modelled.)
fn seat(m: &mut Mesh) {
    let lean = 10f32.to_radians();
    let up = Vec3::new(0.0, lean.cos(), lean.sin());
    let tilt = Quat::from_rotation_x(lean);
    let pan_y = -0.30;
    let back_z = -5.60;
    let base = Vec3::new(0.0, pan_y, back_z);
    // The bucket's pan and its cushion.
    m.rbox(&SEAT_M, Vec3::new(0.0, pan_y - 0.04, -5.82), Vec3::new(0.21, 0.03, 0.21), 0.012, Quat::IDENTITY);
    m.rbox(&CUSHION, Vec3::new(0.0, pan_y - 0.004, -5.83), Vec3::new(0.18, 0.012, 0.18), 0.010, Quat::from_rotation_x(0.05));
    // Its frame down to the floor.
    m.rbox(&GREY_DK, Vec3::new(0.0, (pan_y - 0.07 + floor_y(-5.8)) * 0.5, -5.78), Vec3::new(0.16, ((pan_y - 0.07) - floor_y(-5.8)) * 0.5, 0.16), 0.01, Quat::IDENTITY);
    // The back, its cushion and the headrest.
    m.rbox(&SEAT_M, base + up * 0.40 + Vec3::new(0.0, 0.0, 0.03), Vec3::new(0.21, 0.40, 0.025), 0.012, tilt);
    m.rbox(&CUSHION, base + up * 0.36 + Vec3::new(0.0, 0.0, -0.002), Vec3::new(0.17, 0.30, 0.012), 0.010, tilt);
    let head = base + up * 0.86 + Vec3::new(0.0, 0.0, -0.03);
    m.rbox(&SEAT_M, head + Vec3::new(0.0, 0.0, 0.03), Vec3::new(0.14, 0.09, 0.04), 0.02, tilt);
    m.rbox(&CUSHION, head - Vec3::new(0.0, 0.0, 0.02), Vec3::new(0.11, 0.07, 0.014), 0.012, tilt);
    // The side walls of the bucket and the armrests, the grips at their fronts.
    for s in [-1.0f32, 1.0] {
        m.rbox(&SEAT_M, Vec3::new(s * 0.215, pan_y + 0.05, -5.78), Vec3::new(0.012, 0.10, 0.20), 0.006, Quat::IDENTITY);
        m.rbox(&SEAT_M, Vec3::new(s * 0.225, pan_y + 0.17, -5.80), Vec3::new(0.028, 0.016, 0.18), 0.008, Quat::IDENTITY);
        let g = Vec3::new(s * 0.225, pan_y + 0.20, -5.95);
        m.tube(&stripes_mat(), &[g, g + Vec3::new(0.0, 0.03, -0.03)], &|_| 0.011, 10, true);
        // the shoulder strap over the cushion
        m.rbox(&HARNESS, base + up * 0.45 + Vec3::new(s * 0.09, 0.0, -0.018), Vec3::new(0.022, 0.30, 0.003), 0.002, tilt);
    }
    // the lap belt and its buckle
    m.rbox(&HARNESS, Vec3::new(0.0, pan_y + 0.02, -5.70), Vec3::new(0.19, 0.022, 0.004), 0.002, Quat::IDENTITY);
    m.rbox(&STEEL, Vec3::new(0.0, pan_y + 0.02, -5.704), Vec3::new(0.03, 0.026, 0.006), 0.003, Quat::IDENTITY);
}
fn stripes_mat() -> Mat {
    hp::stripes(0.008, true)
}

// ---------------------------------------------------------------- what the pilot works

/// A T handle on a stalk out of the panel face, `words` on its bar.
fn t_handle(m: &mut Mesh, f: &Face, u: f32, v: f32, out: f32, mat: &Mat, word: &str) -> Vec3 {
    let c = f.at(u, v);
    let n = f.n();
    m.lathe(&STEEL, c - n * 0.004, n, &[[0.0050, 0.0], [0.0050, 0.004], [0.0032, 0.005], [0.0032, out], [0.0, out]], 10, false);
    let rot = Quat::from_mat3(&Mat3::from_cols(f.ax, f.ay, n));
    let bc = c + n * (out + 0.006);
    m.rbox(mat, bc, Vec3::new(0.022, 0.0075, 0.0065), 0.004, rot);
    rect(m, &legend_mat(style::RED_PLACARD, sid(word), mat.col), bc + n * 0.0066, f.ax, f.ay, 0.016, 0.0045);
    bc
}

/// A lever-lock toggle on its own piece, hinged about the panel's x axis.
fn piece_toggle(b: &mut Builder, f: &Face, u: f32, v: f32, name: &'static str, input: Input, id: &'static str) {
    let c = f.at_h(u, v, 0.0043);
    let n = f.n();
    let mut t = Mesh::default();
    t.lathe(&CHROME, c, n, &[[0.0055, 0.0], [0.0055, 0.0018], [0.0040, 0.0022], [0.0040, 0.0046], [0.0, 0.0048]], 10, false);
    let tip = c + n * 0.016;
    t.tube(&CHROME, &[c + n * 0.004, tip], &|k| 0.0019 - 0.0004 * k, 8, false);
    t.dome(&CHROME, tip, n, 0.0026, 0.0020, 10, 0.0);
    // off down, on up: the lever leans 25 degrees either way
    let k = b.add(name, G_ENGINE, t, Anim::hinge(Drive::new(input, -0.87).offset(0.44)), c, f.ax, None);
    b.pieces[k].hotspot = Some(Hotspot::click(n * 0.016, 0.012, id));
}

fn panel_controls(b: &mut Builder, f: &Face) {
    let g = f.sub(0.0, 0.0, 0.0);
    piece_toggle(b, &g, -0.235, -0.115, "engine master switch", Input::Master, "master");
    piece_toggle(b, &g, -0.180, -0.115, "igniter idle switch", Input::Ignition, "ignition");
    // Prime and turbopump idle: a square button, pressed and held while the pump runs up.
    let c = f.at_h(-0.128, -0.115, 0.0043);
    let mut bt = Mesh::default();
    bt.rbox(&BEZEL, c + f.n() * 0.004, Vec3::new(0.012, 0.012, 0.004), 0.002, f.rot());
    bt.rbox(&mt(mat::PLASTIC, 0.55, 0.53, 0.48), c + f.n() * 0.010, Vec3::new(0.009, 0.009, 0.003), 0.002, f.rot());
    let k = b.add("turbopump idle button", G_ENGINE, bt, Anim::Fixed, c, f.ax, None);
    b.pieces[k].hotspot = Some(Hotspot::hold(f.n() * 0.012, 0.012, "starter"));
    // The landing gear's T-handle, pulled out to drop the gear (and it stays out).
    let mut gh = Mesh::default();
    let bc = t_handle(&mut gh, f, -0.305, -0.045, 0.022, &mt(mat::PAINT, 0.04, 0.04, 0.045), "LDG GEAR");
    let o = f.at(-0.305, -0.045);
    let k = b.add("gear handle", G_ENGINE, gh, Anim::slide(Drive::new(Input::GearHandle, 0.035), f.n()), o, Vec3::X, None);
    b.pieces[k].hotspot = Some(Hotspot::click(bc - o, 0.018, "gear"));
    // The ventral's jettison handle, yellow, pulled out once it has gone.
    let mut jh = Mesh::default();
    let bc = t_handle(&mut jh, f, -0.305, -0.150, 0.022, &YELLOW, "JETT");
    let o = f.at(-0.305, -0.150);
    let k = b.add("ventral jettison handle", G_ENGINE, jh, Anim::slide(Drive::new(Input::Ventral, 0.035), f.n()), o, Vec3::X, None);
    b.pieces[k].hotspot = Some(Hotspot::click(bc - o, 0.018, "stage"));
}

/// The throttle quadrant on the left console: a grey housing with the
/// throttle in a slot along its outboard side, the two speed brake handles
/// inboard, and the flap switch on top at its front.
const QX: f32 = -0.40;
const QZ: [f32; 2] = [-6.02, -5.64];
const QY: f32 = 0.085;

fn throttle_quadrant(b: &mut Builder) {
    let mut h = Mesh::default();
    let zc = (QZ[0] + QZ[1]) * 0.5;
    let hz = (QZ[1] - QZ[0]) * 0.5;
    h.rbox(&GREY, Vec3::new(QX, (CON_Y + QY) * 0.5, zc), Vec3::new(0.065, (QY - CON_Y) * 0.5, hz), 0.012, Quat::IDENTITY);
    // the slots, black
    for x in [QX - 0.028, QX + 0.028, QX + 0.050] {
        h.rbox(&BLK, Vec3::new(x, QY + 0.0005, zc), Vec3::new(0.004, 0.001, hz - 0.03), 0.001, Quat::IDENTITY);
    }
    // its legend and the detents' marks
    let top = Face::new(Vec3::new(QX - 0.004, QY + 0.0015, 0.0), Vec3::X, -Vec3::Z);
    hp::word(&mut h, &top, 0.0, -zc + 0.13, 0.005, "THROTTLE");
    for (k, w) in ["OFF", "MAX"].iter().enumerate() {
        hp::word(&mut h, &top, -0.050, -(QZ[1] - 0.04) + k as f32 * 0.30, 0.0045, w);
    }
    hp::word(&mut h, &top, 0.022, -QZ[0] - 0.035, 0.0040, "FLAPS");
    b.fixed("consoles", G_ENGINE, h);
    // The throttle: an arm out of its slot to a grip leaning inboard, OFF
    // right back, then 50% to 100% forward (plane.rs `Engine::Motor`).
    let piv = Vec3::new(QX - 0.028, QY - 0.04, zc);
    let mut t = Mesh::default();
    let arm_top = piv + Vec3::new(0.0, 0.15, 0.0);
    t.tube(&mt(mat::STEEL, 0.28, 0.28, 0.29), &[piv + Vec3::Y * 0.03, arm_top], &|_| 0.0055, 10, false);
    let grip0 = arm_top;
    let grip1 = arm_top + Vec3::new(0.012, 0.075, 0.0);
    t.tube(&GRIP, &[grip0, grip1], &|k| 0.016 + 0.004 * (k * std::f32::consts::PI).sin(), 16, true);
    t.lathe(&mt(mat::RUBBER, 0.03, 0.03, 0.032), grip1, (grip1 - grip0).normalize(), &[[0.012, 0.0], [0.012, 0.004], [0.0, 0.006]], 12, false);
    let anim = Anim::hinge(Drive::new(Input::Throttle, -0.80).offset(0.40));
    let k = b.add("throttle", G_ENGINE, t, anim, piv, Vec3::X, None);
    b.pieces[k].hotspot = Some(Hotspot::wheel((grip0 + grip1) * 0.5 - piv, 0.022, "throttle_up", "throttle_down"));
    // The speed brake handles: both open all four brakes here (the game has one speed brake).
    for (x, dz) in [(QX + 0.028, -0.06f32), (QX + 0.050, 0.06)] {
        let piv = Vec3::new(x, QY - 0.03, zc + dz);
        let mut s = Mesh::default();
        let top = piv + Vec3::new(0.0, 0.085, 0.0);
        s.tube(&mt(mat::STEEL, 0.30, 0.30, 0.31), &[piv + Vec3::Y * 0.02, top], &|_| 0.004, 8, false);
        s.rbox(&mt(mat::PLASTIC, 0.10, 0.10, 0.11), top + Vec3::Y * 0.010, Vec3::new(0.008, 0.012, 0.014), 0.005, Quat::IDENTITY);
        let k = b.add("speed brake handle", G_ENGINE, s, Anim::hinge(Drive::new(Input::Speedbrake, 0.5).offset(-0.25)), piv, Vec3::X, None);
        b.pieces[k].hotspot = Some(Hotspot::click(top + Vec3::Y * 0.012 - piv, 0.013, "speedbrake"));
    }
    // The flap switch: a toggle on top at the front, forward for down.
    let c = Vec3::new(QX - 0.012, QY + 0.002, QZ[0] + 0.035);
    let mut fs = Mesh::default();
    fs.lathe(&CHROME, c, Vec3::Y, &[[0.0060, 0.0], [0.0060, 0.0020], [0.0044, 0.0025], [0.0044, 0.0050], [0.0, 0.0052]], 10, false);
    let tip = c + Vec3::Y * 0.018;
    fs.tube(&CHROME, &[c + Vec3::Y * 0.004, tip], &|k| 0.0021 - 0.0004 * k, 8, false);
    fs.dome(&mt(mat::PLASTIC, 0.60, 0.59, 0.55), tip, Vec3::Y, 0.0034, 0.0030, 10, 0.0);
    let k = b.add("flap switch", G_ENGINE, fs, Anim::hinge(Drive::new(Input::Flaps, -0.80).offset(0.40)), c, Vec3::X, None);
    b.pieces[k].hotspot = Some(Hotspot::wheel(Vec3::Y * 0.018, 0.012, "flaps_down", "flaps_up"));
}

/// The centre stick, the side stick on the right console (moving with it),
/// and the ballistic control stick on the left (it moves with the reaction controls' commands).
fn sticks(b: &mut Builder) {
    let base = Vec3::new(0.0, floor_y(-6.02) + 0.01, -6.02);
    let mut boot = Mesh::default();
    boot.lathe(&mt(mat::RUBBER, 0.025, 0.025, 0.027), base, Vec3::Y, &[[0.065, -0.01], [0.065, 0.0], [0.045, 0.012], [0.022, 0.030], [0.0, 0.032]], 22, false);
    let gimbal = b.add("stick gimbal", G_ENGINE, boot, Anim::hinge(Drive::new(Input::Pitch, 0.22)), base, Vec3::X, None);
    let mut m = Mesh::default();
    let black = mt(mat::PAINT, 0.018, 0.018, 0.020);
    let g0 = base + Vec3::new(0.0, 0.36, 0.01);
    m.tube(&black, &[base + Vec3::Y * 0.01, base + Vec3::new(0.0, 0.20, 0.03), g0], &|_| 0.013, 12, false);
    // the grip, swelling for the hand, its head with the trim button
    let g1 = g0 + Vec3::new(0.0, 0.12, -0.012);
    m.tube(&GRIP, &[g0, g1], &|k| 0.016 + 0.006 * (k * std::f32::consts::PI).sin(), 16, true);
    let hc = g1 + Vec3::new(0.0, 0.010, -0.004);
    m.rbox(&GRIP, hc, Vec3::new(0.022, 0.012, 0.020), 0.010, Quat::from_rotation_x(-0.25));
    let tr = hc + Vec3::new(0.004, 0.013, 0.004);
    m.lathe(&mt(mat::STEEL, 0.20, 0.20, 0.21), tr, Vec3::Y, &[[0.0085, 0.0], [0.0085, 0.0018], [0.0060, 0.0030], [0.0030, 0.0052], [0.0, 0.0056]], 18, false);
    let tg = g1 + Vec3::new(0.0, -0.02, -0.022);
    m.tube(&BLK, &[tg + Vec3::new(0.0, 0.012, 0.006), tg + Vec3::new(0.0, -0.008, -0.004)], &|_| 0.0040, 8, true);
    let k = b.add("stick", G_ENGINE, m, Anim::hinge(Drive::new(Input::Roll, -0.20)), base, Vec3::Z, Some(gimbal));
    b.pieces[k].hotspot = Some(Hotspot::wheel(tr + Vec3::Y * 0.006 - base, 0.012, "trim_up", "trim_down"));

    // The side stick: a short grip on a pivot in the right console, for the
    // pilot's arm braced on the armrest under high g.
    let sb = Vec3::new(0.40, CON_Y + 0.01, -5.88);
    let mut sboot = Mesh::default();
    sboot.lathe(&mt(mat::RUBBER, 0.025, 0.025, 0.027), sb, Vec3::Y, &[[0.032, 0.0], [0.030, 0.012], [0.012, 0.022], [0.0, 0.024]], 16, false);
    let mut ss = Mesh::default();
    let sg = sb + Vec3::new(0.0, 0.10, -0.01);
    ss.tube(&black, &[sb + Vec3::Y * 0.015, sb + Vec3::Y * 0.04], &|_| 0.008, 10, false);
    ss.tube(&GRIP, &[sb + Vec3::Y * 0.04, sg], &|k| 0.014 + 0.003 * (k * std::f32::consts::PI).sin(), 14, true);
    let sgim = b.add("side stick gimbal", G_ENGINE, sboot, Anim::hinge(Drive::new(Input::Pitch, 0.18)), sb, Vec3::X, None);
    b.add("side stick", G_ENGINE, ss, Anim::hinge(Drive::new(Input::Roll, -0.18)), sb, Vec3::Z, Some(sgim));

    // The ballistic control stick: the reaction controls' small three-axis
    // grip, ahead of the throttle, worked by the left hand: up and down for
    // pitch, left and right for yaw, twisted for roll (TN D-2864). It moves
    // as the rockets fire (`Input::Rcs`): the game's one stick commands them.
    let bb = Vec3::new(-0.40, CON_Y + 0.01, -6.15);
    let mut boot = Mesh::default();
    boot.lathe(&mt(mat::RUBBER, 0.025, 0.025, 0.027), bb, Vec3::Y, &[[0.028, 0.0], [0.026, 0.010], [0.010, 0.018], [0.0, 0.020]], 14, false);
    // (its mounting plate, with the RCS legend)
    boot.rbox(&GREY_DK, bb - Vec3::Y * 0.004, Vec3::new(0.040, 0.004, 0.045), 0.003, Quat::IDENTITY);
    let bgim = b.add("ballistic stick gimbal", G_ENGINE, boot, Anim::hinge(Drive::new(Input::Rcs(0), 0.20)), bb, Vec3::X, None);
    let mut yaw = Mesh::default();
    yaw.tube(&mt(mat::STEEL, 0.20, 0.20, 0.21), &[bb + Vec3::Y * 0.012, bb + Vec3::Y * 0.030], &|_| 0.006, 10, false);
    let byaw = b.add("ballistic stick yoke", G_ENGINE, yaw, Anim::hinge(Drive::new(Input::Rcs(1), -0.25)), bb, Vec3::Z, Some(bgim));
    let mut bc = Mesh::default();
    let top = bb + Vec3::new(0.0, 0.088, 0.0);
    bc.tube(&GRIP, &[bb + Vec3::Y * 0.028, top], &|k| 0.012 + 0.003 * (k * std::f32::consts::PI).sin(), 12, true);
    bc.lathe(&GRIP, top, Vec3::Y, &[[0.013, -0.006], [0.014, 0.0], [0.010, 0.008], [0.0, 0.010]], 12, false);
    b.add("ballistic control stick", G_ENGINE, bc, Anim::hinge(Drive::new(Input::Rcs(2), -0.35)), bb, Vec3::Y, Some(byaw));
}

/// The rudder pedals, hanging under the panel over the nose wheel's well.
fn pedals(b: &mut Builder) {
    for s in [-1.0f32, 1.0] {
        let mut p = Mesh::default();
        let pv = Vec3::new(s * 0.12, 0.02, -6.60);
        let pc = Vec3::new(s * 0.12, -0.085, -6.56);
        p.tube(&GREY_DK, &[pv, pc + Vec3::new(0.0, 0.03, 0.0)], &|_| 0.009, 10, true);
        let tilt = Quat::from_rotation_x(-0.45);
        p.rbox(&GREY_DK, pc, Vec3::new(0.045, 0.065, 0.007), 0.005, tilt);
        for k in 0..7 {
            let y = -0.050 + k as f32 * 0.0165;
            p.rbox(&mt(mat::RUBBER, 0.03, 0.03, 0.032), pc + tilt * Vec3::new(0.0, y, 0.008), Vec3::new(0.038, 0.0035, 0.0025), 0.0015, tilt);
        }
        // the heel guard and the toe strap
        p.rbox(&GREY_DK, pc + tilt * Vec3::new(0.0, -0.068, 0.012), Vec3::new(0.047, 0.005, 0.013), 0.003, tilt);
        p.rbox(&HARNESS, pc + tilt * Vec3::new(0.0, 0.040, 0.016), Vec3::new(0.046, 0.010, 0.003), 0.002, tilt);
        b.add("pedal", G_ENGINE, p, Anim::hinge(Drive::new(Input::Yaw, s * 0.15)), pv, Vec3::X, None);
    }
    let mut pb = Mesh::default();
    pb.tube(&GREY_DK, &[Vec3::new(-0.18, 0.02, -6.60), Vec3::new(0.18, 0.02, -6.60)], &|_| 0.012, 12, true);
    b.fixed("pedal box", G_ENGINE, pb);
}

/// The canopy's handle on the right wall: a lever, forward to lock, aft and up to open.
fn canopy_handle(b: &mut Builder) {
    let z = -6.05;
    let y = 0.24;
    let x = wall_x(z, y) - 0.004;
    let piv = Vec3::new(x, y, z);
    let mut h = Mesh::default();
    h.rbox(&GREY_DK, piv + Vec3::new(-0.008, 0.0, 0.0), Vec3::new(0.008, 0.025, 0.025), 0.004, Quat::IDENTITY);
    let end = piv + Vec3::new(-0.04, 0.0, 0.07);
    h.tube(&STEEL, &[piv + Vec3::new(-0.014, 0.0, 0.0), end], &|_| 0.0055, 10, false);
    h.tube(&YELLOW, &[end, end + Vec3::new(-0.004, 0.0, 0.035)], &|_| 0.010, 12, true);
    let tf = Face::new(piv + Vec3::new(-0.0005, 0.045, 0.02), Vec3::Z, Vec3::Y);
    rect(&mut h, &legend_mat(style::RED_PLACARD, sid("CANOPY"), GREY.col), tf.o, tf.ax, tf.ay, 0.03, 0.007);
    let k = b.add("canopy handle", G_ENGINE, h, Anim::hinge(Drive::new(Input::Canopy, 0.9)), piv, Vec3::X, None);
    b.pieces[k].hotspot = Some(Hotspot::click(end + Vec3::new(-0.004, 0.0, 0.018) - piv, 0.016, "canopy"));
}

// ---------------------------------------------------------------- what is seen from the seat

/// Looking anywhere but out of the two windows, the view is of the cockpit
/// or the canopy's metal: march along the look until it leaves the canopy
/// and ask where it left.
pub fn sees_inside(eye: Vec3, d: Vec3) -> bool {
    let d = d.normalize_or_zero();
    let mut p = eye;
    for _ in 0..200 {
        p += d * 0.01;
        if p.z < OPEN[0] || p.z > OPEN[1] {
            return true;
        }
        let (sx, sy) = sill(p.z);
        if p.y <= sy {
            // into the tub, the panel or under the sill
            if p.y < floor_y(p.z) || p.x.abs() > wall_x(p.z, p.y) || p.z < Z0 {
                return true;
            }
            continue;
        }
        let out = match lining_y(p.z, p.x) {
            Some(y) => p.y > y,
            None => true,
        };
        if out {
            // (out through the lining: a window, or the canopy's metal)
            return !in_window(p.z, p.x * (sx / (sx - LINING)));
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nothing in the cockpit pokes out through the canopy or the skin.
    #[test]
    fn cockpit_fits_under_the_canopy() {
        let mut b = Builder::default();
        build(&mut b);
        let (mut n, mut bad) = (0, Vec::new());
        for p in &b.pieces {
            for v in &p.mesh.v {
                let [x, y, z] = v.pos;
                let (sx, sy) = sill(z);
                let ok = if y > sy {
                    x.abs() < sx && y < glass_y(z, (x.abs() - 0.01).max(0.0)) + 0.012
                } else {
                    x.abs() < wall_x(z, y) + 0.035
                };
                if !(ok && y > floor_y(z) - 0.08 && z > Z0 - 0.02 && z < OPEN[1]) {
                    bad.push(format!("{} at {:?}", p.name, v.pos));
                }
                n += 1;
            }
        }
        assert!(bad.is_empty(), "{} vertices outside the cockpit, the first: {:?}", bad.len(), &bad[..bad.len().min(12)]);
        println!("{} cockpit pieces, {n} vertices, all inside", b.pieces.len());
    }

    #[test]
    fn the_windows_are_where_the_view_is() {
        let dir = |yaw: f32, pitch: f32| Vec3::new(yaw.sin() * pitch.cos(), -pitch.sin(), -yaw.cos() * pitch.cos());
        assert!(sees_inside(EYE, dir(0.0, 0.5)), "down ahead: the panel");
        assert!(sees_inside(EYE, dir(0.0, -1.3)), "up: the canopy");
        assert!(sees_inside(EYE, dir(3.0, 0.0)), "behind: the seat");
        let out = (0..24).filter(|&k| {
            let yaw = -0.9 + 1.8 * k as f32 / 23.0;
            !sees_inside(EYE, dir(yaw, 0.0))
        }).count();
        println!("{out} of 24 looks across the front, level, go out of a window");
        assert!(out > 4, "{out}");
    }
}
