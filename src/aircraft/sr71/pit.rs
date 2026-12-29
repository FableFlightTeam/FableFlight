//! The SR-71A's two cockpits, one behind the other under one teardrop of
//! two canopies with small windows: grey tubs with black panels full of round dials,
//! 1960s instruments throughout (no head-up display, no screens up front).
//! In front, the pilot's panel as the museum's 61-7976 has it (`front`): the
//! flight director's sphere in the middle over the HSI, the Mach and airspeed
//! indicator and the triple display indicator (KEAS, altitude, Mach on
//! counters) to its left with the inlets' gauges (compressor inlet
//! temperature and pressure, spikes, forward bypass doors) and their manual
//! controls, the altimeter, clock and vertical speed to its right with the
//! engines' instruments two by two; the side subpanels folded back with the
//! landing gear handle on the left and the fuel quantity on the right; the
//! angle of attack and the climb and dive indicators up on the windscreen's
//! frame; the yellow drag chute handle top left. The stick, the throttle
//! quadrant on the left console, the pedals and the switches the pilot works
//! are this aircraft's own (`front`). The periscope's housing hangs from the
//! windscreen's bow. Behind a leaning bulkhead, the reconnaissance systems
//! officer's panel: a big viewsight scope under its hood, the map
//! projector's screen, a few flight instruments and the sensors' panels; no
//! stick (decorative).
//!
//! The ejection seats and the consoles' filler panels are the Hornet's
//! (`fa18::pit`), moved to where they sit here. The dials are faces of
//! plane.wgsl's `gauge`, from the instrument readings; the officer's scope
//! and map projector show the Hornet's radar and map pages (pit18.wgsl).
//! Everything here is body frame (+X right, +Y up, -Z forward): stations are
//! the model's, moved forward to the centre of gravity (`st`, `row`).
use crate::aircraft::Hotspot;
use super::*;
use crate::aircraft::b747::deck::{legend_mat, rect, screen_quad, sid, style, Face};
use crate::aircraft::c172::cabin::gauge;
use crate::aircraft::fa18::pit as hp;
use glam::{Mat3, Mat4, Quat, Vec2, Vec3};

mod front;
use hp::{screens, BEZEL, BLK, GLARE, GREEN_LENS, RED_LENS};

// The tub, the consoles and the throttle quadrant are grey (photographs of
// 61-7976 and the Commons cockpit views: a mid blue-grey, worn; dark gull grey
// FS 36231 taken as its paint, an estimate), the panels black.
const GREY: Mat = mt(mat::SATIN, 0.105, 0.112, 0.125).pat(pat::PIT);
const GREY_DK: Mat = mt(mat::SATIN, 0.050, 0.053, 0.060).pat(pat::PIT);
const HEADREST: Mat = mt(mat::FABRIC, 0.030, 0.031, 0.034);

// ---------------------------------------------------------------- where things are

/// From the Hornet's cockpit to the front one here (eye to eye, the seat set
/// low under the small canopy), and to the rear one.
const FRONT: Vec3 = Vec3::new(0.0, -0.13, -9.75);
const REAR: Vec3 = Vec3::new(0.0, -0.13, -8.40);
/// The floor (one level through both), and the tops of the side consoles (inner edge `hp::CON_X`).
const FLOOR: f32 = hp::FLOOR + FRONT.y;
const CON_Y: f32 = hp::CON_Y + FRONT.y;
/// Front of the pedal well, where the skin's opening starts, the back of the rear cockpit.
const Z0: f32 = -15.76;
const Z_OPEN: f32 = -15.30;
const Z1: f32 = -12.34;
/// The bulkhead between the cockpits leans with the front seat's back: where it is at height y.
fn bulk_z(y: f32) -> f32 {
    -13.95 + (y - FLOOR) * 0.245
}
const BULK_TOP: f32 = 0.90;

/// The canopies (sr71.py CANOPY): Blender station, half width at the sill, height of the top.
const CANOPY: [[f32; 3]; 14] = [
    [12.55, 0.02, 0.56], [12.35, 0.17, 0.62], [12.00, 0.28, 0.80], [11.80, 0.345, 0.92], [11.60, 0.40, 1.05],
    [11.20, 0.43, 1.14], [10.70, 0.44, 1.16], [10.20, 0.44, 1.16], [9.70, 0.44, 1.15], [9.20, 0.43, 1.11],
    [8.80, 0.41, 1.06], [8.40, 0.36, 0.99], [8.00, 0.28, 0.93], [7.60, 0.16, 0.885],
];
/// Where the windscreen's knife edge starts, and its bow (sr71.py WS_APEX, BOW).
const SCREEN: [f32; 2] = [12.55, 11.72];
/// The fuselage section's form by station (sr71.py SHAPE, but for its underside): station,
/// the body's two exponents, how high the hollow between it and the chine is filled.
const SHAPE: [[f32; 4]; 14] = [
    [16.70, 1.00, 2.00, 0.05], [14.00, 1.00, 2.00, 0.11], [12.50, 1.10, 2.00, 0.16], [11.00, 1.10, 2.00, 0.20], [9.50, 0.90, 2.00, 0.25],
    [8.00, 0.70, 2.10, 0.29], [6.00, 0.55, 2.30, 0.32], [4.00, 0.50, 2.40, 0.34], [1.20, 0.50, 2.40, 0.34], [-1.50, 0.50, 2.40, 0.33],
    [-6.40, 0.50, 2.30, 0.31], [-9.00, 0.50, 2.10, 0.24], [-11.00, 0.50, 2.00, 0.14], [-14.74, 0.50, 2.00, 0.02],
];

/// The fuselage's section at body station z.
fn row(z: f32) -> [f32; 7] {
    fuse_at(-z - CG as f32)
}
fn canopy_at(z: f32) -> [f32; 3] {
    let y = -z - CG as f32;
    if y >= CANOPY[0][0] {
        return CANOPY[0];
    }
    for w in CANOPY.windows(2) {
        if w[0][0] >= y && y >= w[1][0] {
            let t = (w[0][0] - y) / (w[0][0] - w[1][0]);
            return [y, w[0][1] + (w[1][1] - w[0][1]) * t, w[0][2] + (w[1][2] - w[0][2]) * t];
        }
    }
    CANOPY[CANOPY.len() - 1]
}
/// How far above the chine's height the skin is, ax out (sr71.py `section_h`, its upper side).
fn section_h(r: &[f32; 7], ax: f32) -> f32 {
    let [y, hw, top, mid, _, rb, _] = *r;
    if hw < 1e-6 {
        return 0.0;
    }
    let y = y.clamp(SHAPE[SHAPE.len() - 1][0], SHAPE[0][0]);
    let w = SHAPE.windows(2).find(|w| w[0][0] >= y && y >= w[1][0]).unwrap();
    let t = (w[0][0] - y) / (w[0][0] - w[1][0]);
    let [_, a, b, c] = std::array::from_fn(|k| w[0][k] + (w[1][k] - w[0][k]) * t);
    let ax = ax.abs().min(hw);
    let e = top - mid;
    let body = if rb > 1e-6 && ax < rb { e * (1.0 - (ax / rb).powf(b)).max(0.0).powf(a) } else { 0.0 };
    let s = (ax / (0.6 * rb).max(1e-6)).min(1.0);
    let fill = c.min(0.8 * e) * (1.0 - ax / hw).powf(1.15) * s * s * (3.0 - 2.0 * s);
    body.hypot(fill)
}
/// Height of the fuselage's upper skin at station z, x out.
fn skin_y(z: f32, x: f32) -> f32 {
    let r = row(z);
    r[3] + section_h(&r, x)
}
/// Half width of the fuselage's skin at station z, height y (above the chine).
fn skin_hw(z: f32, y: f32) -> f32 {
    let r = row(z);
    let want = (y - r[3]).max(0.0);
    if want >= section_h(&r, 0.0) {
        return 0.0;
    }
    let (mut lo, mut hi) = (0.0, r[1]);
    for _ in 0..24 {
        let m = (lo + hi) * 0.5;
        if section_h(&r, m) >= want { lo = m } else { hi = m }
    }
    lo
}
/// Is the skin cut away over station z (sr71.py TUB_Y)?
fn open(z: f32) -> bool {
    z > Z_OPEN && z < -12.3
}
/// The canopy's edge on the skin (sr71.py `sill_z`), and the inner face of the sill above it.
fn sill_y(z: f32) -> f32 {
    skin_y(z, canopy_at(z)[1]) - 0.02
}
fn sill_x(z: f32) -> f32 {
    canopy_at(z)[1] - 0.034
}
/// The cockpits' side walls: inside the sill, and inside the skin below it.
fn wall_x(z: f32, y: f32) -> f32 {
    let body = skin_hw(z, y.min(sill_y(z) - 0.04)) - 0.035;
    if open(z) { sill_x(z).min(body) } else { body.min(0.30) }
}
/// Height of the canopy's inside at station z, x out (sr71.py `canopy_pt`; six flat facets just inside its
/// arc), and ahead of the bow the windscreen's two flat panes, meeting on the centreline (`screen_pt`).
fn glass_y(z: f32, x: f32) -> f32 {
    let [_, w, zt] = canopy_at(z);
    let z0 = sill_y(z);
    let c = (x.abs() / w).min(1.0);
    // the panes' corners: (cos, sin) of 0, 30, 60 and 90 degrees
    let k = [(1.0f32, 0.0f32), (0.8660254, 0.5), (0.5, 0.8660254), (0.0, 1.0)];
    for p in k.windows(2) {
        if c <= p[0].0 && c >= p[1].0 {
            let t = (p[0].0 - c) / (p[0].0 - p[1].0);
            let arc = p[0].1 + (p[1].1 - p[0].1) * t;
            let round = ((SCREEN[0] + z + CG as f32) / (SCREEN[0] - SCREEN[1])).clamp(0.0, 1.0).powf(2.5);
            return z0 + (zt - z0) * (1.0 - c + (arc - 1.0 + c) * round) - 0.026;
        }
    }
    z0
}
/// How far out the inside reaches at station z, height y: to the glass above the sill, to the wall below it.
fn reach(z: f32, y: f32) -> f32 {
    let z0 = sill_y(z);
    if y <= z0 {
        return wall_x(z, y);
    }
    let [_, w, _] = canopy_at(z);
    let (mut lo, mut hi) = (0.0, w);
    for _ in 0..20 {
        let m = (lo + hi) * 0.5;
        if glass_y(z, m) >= y { lo = m } else { hi = m }
    }
    lo - 0.015
}

/// A piece of the Hornet's cockpit, moved by `d` and tucked in under this
/// canopy (the seats' rails and headboxes stand a little taller than it).
fn moved(build: impl Fn(&mut Mesh), d: Vec3) -> Mesh {
    let mut m = Mesh::default();
    build(&mut m);
    m.transform(0, Mat4::from_translation(d));
    for v in &mut m.v {
        v.pos[1] = v.pos[1].min(glass_y(v.pos[2], v.pos[0]) - 0.03);
    }
    m
}

/// The seat: the Hornet's bucket, cushions and harness with the D-ring between
/// the knees, under the Blackbird seat's square headrest box.
fn seat(m: &mut Mesh) {
    hp::seat(m);
    let up = Vec3::new(0.0, 1.0, 0.24).normalize();
    let fwd = Vec3::new(0.0, up.z, -up.y);
    let tilt = Quat::from_rotation_arc(Vec3::Y, up);
    let at = |b: f32, h: f32| hp::SRP + up * b + fwd * h;
    m.rbox(&hp::SEAT_GREY, at(0.76, -0.085), Vec3::new(0.170, 0.155, 0.098), 0.006, tilt);
    m.rbox(&HEADREST, at(0.74, 0.030), Vec3::new(0.120, 0.095, 0.034), 0.006, tilt);
}

// ---------------------------------------------------------------- the cockpits

pub fn build(b: &mut Builder) {
    let mut tub = Mesh::default();
    walls(&mut tub);
    bulkheads(&mut tub);
    periscope(&mut tub);
    b.fixed("cockpit tub", G_ENGINE, tub);

    let mut p = Mesh::default();
    let f = panel_face();
    front::panel(&mut p, &f, b);
    hood(&mut p);
    front::apex(&mut p);
    rear_panel(&mut p);
    b.fixed("instrument panel", G_ENGINE, p);

    let mut c = Mesh::default();
    // Panels, front to back: (from, to, title); an untitled one is the throttle
    // quadrant, "-" a blank plate with a map case, "*" one of the pilot's laid
    // out in `front`.
    consoles(
        &mut c, -15.13, -13.93, 60.0,
        &[(-15.13, -14.98, "-"), (-14.98, -14.66, "*INLET"), (-14.66, -14.33, ""), (-14.33, -14.13, "UHF"), (-14.13, -13.93, "OXY")],
        &[(-15.13, -14.98, "-"), (-14.98, -14.74, "*AP"), (-14.74, -14.52, "*ELEC"), (-14.52, -14.33, "INS"), (-14.33, -14.13, "TACAN"), (-14.13, -13.93, "IFF")],
    );
    consoles(
        &mut c, -13.85, -12.50, 160.0,
        &[(-13.85, -13.55, "SENSOR"), (-13.55, -13.25, "ECM"), (-13.25, -12.95, "MAP PROJ"), (-12.95, -12.50, "-")],
        &[(-13.85, -13.52, "NAV"), (-13.52, -13.20, "INS"), (-13.20, -12.90, "RADAR"), (-12.90, -12.50, "-")],
    );
    b.fixed("consoles", G_ENGINE, c);

    b.fixed("ejection seat", G_ENGINE, moved(seat, FRONT));
    b.fixed("rear ejection seat", G_ENGINE, moved(seat, REAR));

    front::controls(b, &f);
}

// ---------------------------------------------------------------- walls, floor, bulkheads

fn walls(m: &mut Mesh) {
    for s in [-1.0f32, 1.0] {
        // The side wall: from the floor up to the canopy sill, following the
        // skin (and staying under it ahead of the opening).
        m.patch(&GREY, 72, 10, s < 0.0, |u, v| {
            let z = Z0 + (Z1 - Z0) * u;
            let top = sill_y(z) + 0.012;
            let y = FLOOR - 0.02 + (top - FLOOR + 0.02) * v;
            let x = wall_x(z, y);
            let y = if open(z) { y } else { y.min(skin_y(z, x) - 0.02) };
            (Vec3::new(s * x, y, z), [z, y], 0.0)
        });
        // The rounded inner lip of the sills, with the canopies' lock hooks.
        let lip: Vec<Vec3> = (0..=56).map(|i| {
            let z = Z_OPEN + 0.04 + (Z1 - Z_OPEN - 0.06) * i as f32 / 56.0;
            Vec3::new(s * (sill_x(z) - 0.004), sill_y(z) + 0.012, z)
        }).collect();
        m.tube(&GREY, &lip, &|_| 0.009, 10, true);
        for k in 0..8 {
            let z = -14.95 + k as f32 * 0.30 + if k > 3 { 0.25 } else { 0.0 };
            let p = Vec3::new(s * (sill_x(z) - 0.014), sill_y(z) + 0.006, z);
            m.rbox(&GREY_DK, p, Vec3::new(0.007, 0.011, 0.015), 0.003, Quat::IDENTITY);
            m.bolt(&STEEL, p + Vec3::new(-s * 0.007, 0.0, 0.0), Vec3::X * -s, 0.0032);
        }
        // A row of screws along each wall's panel joint, above the consoles.
        for (za, zb) in [(-15.05, -14.00), (-13.80, -12.55)] {
            for k in 0..20 {
                let z = za + (zb - za) * k as f32 / 19.0;
                let row = CON_Y + 0.05;
                m.screw(&SCREW_PAINT, Vec3::new(s * (wall_x(z, row) - 0.0005), row, z), Vec3::X * -s, 0.0022, k as f32 + za);
            }
        }
    }
    // The floor with its gritty walkway.
    m.patch(&hp::FLOOR_M, 6, 32, true, |u, v| {
        let z = Z0 + (Z1 - Z0) * v;
        let x = (u * 2.0 - 1.0) * (wall_x(z, FLOOR) + 0.01);
        (Vec3::new(x, FLOOR, z), [x, z], 0.0)
    });
}

/// The pedal well's front, the leaning bulkhead between the cockpits, and
/// the back of the rear one.
fn bulkheads(m: &mut Mesh) {
    let hw = wall_x(Z0, FLOOR) + 0.01;
    m.patch(&GREY_DK, 10, 5, false, |u, v| {
        let x = (u * 2.0 - 1.0) * hw;
        let y = FLOOR - 0.02 + (skin_y(Z0, x) - 0.02 - FLOOR + 0.02) * v;
        (Vec3::new(x, y, Z0 + 0.005), [x, y], 0.0)
    });
    // Between the seats: its front faces the pilot's seat, its back the officer's feet.
    for (dz, aft) in [(-0.012f32, false), (0.012, true)] {
        m.patch(&GREY, 12, 10, aft, |u, v| {
            let y = FLOOR - 0.02 + (BULK_TOP - FLOOR + 0.02) * v;
            let z = bulk_z(y) + dz;
            let x = (u * 2.0 - 1.0) * (reach(z, y) + 0.008);
            (Vec3::new(x, y, z), [x, y], 0.0)
        });
    }
    let zt = bulk_z(BULK_TOP);
    let w = reach(zt, BULK_TOP);
    m.tube(&GREY_DK, &[Vec3::new(-w, BULK_TOP, zt), Vec3::new(w, BULK_TOP, zt)], &|_| 0.014, 10, true);
    // Behind the rear seat: the bulkhead under the back of its canopy.
    m.patch(&GREY, 12, 8, true, |u, v| {
        let y = FLOOR - 0.02 + (1.02 - FLOOR + 0.02) * v;
        let x = (u * 2.0 - 1.0) * (reach(Z1, y) + 0.008);
        (Vec3::new(x, y.min(glass_y(Z1, x) - 0.02), Z1 - 0.005), [x, y], 0.0)
    });
    let pl = Face::new(Vec3::new(-0.18, 0.60, Z1 - 0.0055), -Vec3::X, Vec3::Y);
    rect(m, &legend_mat(style::RED_PLACARD, sid("DANGER"), GREY.col), pl.o, pl.ax, pl.ay, 0.035, 0.012);
}

/// The periscope's housing, hanging from the windscreen's bow: its eyepiece
/// looks down and back at the pilot.
fn periscope(m: &mut Mesh) {
    let z = -14.84;
    let top = glass_y(z, 0.0) - 0.022;
    m.rbox(&BLK, Vec3::new(0.0, top - 0.020, z), Vec3::new(0.030, 0.020, 0.045), 0.008, Quat::IDENTITY);
    let n = Vec3::new(0.0, -0.45, 1.0).normalize();
    let c = Vec3::new(0.0, top - 0.026, z + 0.046);
    m.lathe(&BEZEL, c, n, &[[0.024, 0.0], [0.024, 0.008], [0.019, 0.010], [0.019, 0.003]], 20, false);
    m.disc(&mt(mat::GLASS, 0.03, 0.035, 0.05), c + n * 0.003, n, Vec3::Y, 0.019, 20);
}

// ---------------------------------------------------------------- the pilot's panel

/// A round instrument in its black case, its face under the bezel's lip.
fn dial(m: &mut Mesh, f: &Face, u: f32, v: f32, r: f32, id: f32, seed: f32) {
    m.rbox(&BLK, f.at_h(u, v, 0.005), Vec3::new(r + 0.008, r + 0.008, 0.005), 0.004, f.rot());
    let c = f.at_h(u, v, 0.0105);
    m.disc(&mt(mat::GAUGE, 0.02, 0.02, 0.02).x(id), c, f.n(), f.ay, r, 36);
    m.lathe(&BLK, c, f.n(), &[[r, 0.0], [r, 0.005], [r + 0.003, 0.0065], [r + 0.006, 0.006], [r + 0.006, -0.0005]], 36, false);
    for (k, (du, dv)) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].iter().enumerate() {
        m.screw(&SCREW_BLACK, f.at_h(u + du * (r + 0.0045), v + dv * (r + 0.0045), 0.010), f.n(), 0.0018, seed + k as f32);
    }
}

/// The main panel, leaning back 15 degrees.
fn panel_face() -> Face {
    let t = 15f32.to_radians();
    Face::new(Vec3::new(0.0, 0.555, -15.0), Vec3::X, Vec3::new(0.0, t.cos(), -t.sin()))
}

/// The glare shield over the panel, running forward and down to the skin
/// under the windscreen.
fn hood(m: &mut Mesh) {
    let half = [(0.345f32, 0.40f32, -14.93f32), (0.345, 0.52, -14.945), (0.335, 0.64, -14.96), (0.29, 0.725, -14.97), (0.14, 0.748, -14.975)];
    let mut ctl: Vec<Vec3> = half.iter().map(|&(x, y, z)| Vec3::new(-x.min(reach(z, y) - 0.008), y, z)).collect();
    ctl.push(Vec3::new(0.0, 0.752, -14.975));
    ctl.extend(half.iter().rev().map(|&(x, y, z)| Vec3::new(x.min(reach(z, y) - 0.008), y, z)));
    let rear = hp::catmull(&ctl, 5);
    let (nz, front_z) = (12, Z_OPEN - 0.02);
    let rows: Vec<Vec<SP>> = (0..=nz).map(|i| {
        let t = i as f32 / nz as f32;
        rear.iter().map(|p| {
            let z = p.z + (front_z - p.z) * t;
            // Forward, it narrows with the glass and drops to the skin ahead of the opening.
            let e = t * t * (3.0 - 2.0 * t);
            let x = p.x * (1.0 - t * (1.0 - canopy_at(z)[1] / canopy_at(p.z)[1]));
            let y = (p.y + (skin_y(front_z, x) - 0.002 - p.y) * e).min(glass_y(z, x) - 0.02);
            let lim = (reach(z, y) - 0.004).max(0.02);
            (Vec3::new(x.clamp(-lim, lim), y, z), [p.x, z], 0.0)
        }).collect()
    }).collect();
    m.grid(&GLARE.pat(pat::PIT), &rows, false, true);
    let under: Vec<Vec<SP>> = (0..=3).map(|i| {
        let t = i as f32 / 3.0 * 0.08;
        rear.iter().map(|p| (Vec3::new(p.x * 0.985, p.y - 0.016, p.z - t), [p.x, t], 0.0)).collect()
    }).collect();
    m.grid(&GLARE, &under, false, false);
    let lip: Vec<Vec3> = rear.iter().map(|p| *p + Vec3::new(0.0, -0.007, 0.004)).collect();
    m.tube(&GLARE, &lip, &|_| 0.0085, 10, true);
}

// ---------------------------------------------------------------- the rear panel

fn rear_face() -> Face {
    let t = 10f32.to_radians();
    Face::new(Vec3::new(0.0, 0.70, -13.60), Vec3::X, Vec3::new(0.0, t.cos(), -t.sin()))
}

/// The reconnaissance systems officer's panel, standing off the bulkhead:
/// the viewsight's scope under its hood, the map projector's screen, a few
/// flight instruments, the sensors' switches.
fn rear_panel(m: &mut Mesh) {
    let f = rear_face();
    let outline = vec![Vec2::new(0.34, -0.17), Vec2::new(-0.34, -0.17), Vec2::new(-0.34, 0.06), Vec2::new(-0.30, 0.14), Vec2::new(0.30, 0.14), Vec2::new(0.34, 0.06)];
    m.slab(&BLK, &hp::wind(outline, false), &[], f.o, f.ax, f.ay, 0.03);
    // What holds it off the bulkhead, and the shelf over it.
    m.rbox(&GREY_DK, f.at_h(0.0, -0.02, -0.07), Vec3::new(0.20, 0.12, 0.04), 0.01, f.rot());
    m.rbox(&GLARE, f.at_h(0.0, 0.148, 0.012), Vec3::new(0.295, 0.006, 0.045), 0.004, f.rot());
    let sc = f.sub(0.0, 0.015, 0.0);
    m.lathe(&BEZEL, sc.o, sc.n(), &[[0.092, 0.0], [0.092, 0.014], [0.082, 0.016], [0.082, 0.004]], 40, false);
    m.disc(&mt(mat::DISPLAY, 0.0, 0.0, 0.0).x(screens::DDI_R), sc.at_h(0.0, 0.0, 0.004), sc.n(), sc.ay, 0.082, 40);
    m.lathe(&mt(mat::RUBBER, 0.02, 0.02, 0.022), sc.at_h(0.0, 0.0, 0.014), sc.n(), &[[0.090, 0.0], [0.095, 0.055], [0.090, 0.057], [0.084, 0.0]], 40, true);
    // The map projector: the moving map on a screen in a deep bezel.
    m.rbox(&BEZEL, f.at_h(-0.215, 0.058, 0.006), Vec3::new(0.070, 0.058, 0.006), 0.006, f.rot());
    screen_quad(m, &mt(mat::DISPLAY, 0.0, 0.0, 0.0).x(screens::AMPCD), f.at_h(-0.215, 0.058, 0.0124), f.ax, f.ay, 0.058, 0.048);
    for (k, u) in [-0.262f32, -0.168].iter().enumerate() {
        hp::knob(m, &f.sub(0.0, 0.0, 0.0), *u, -0.008, 0.0042, 70.0 + k as f32, false);
    }
    dial(m, &f, -0.258, -0.068, 0.028, gauge::MACH, 51.0);
    dial(m, &f, -0.172, -0.068, 0.028, gauge::ASI, 52.0);
    dial(m, &f, 0.165, 0.072, 0.032, gauge::AI, 53.0);
    dial(m, &f, 0.165, -0.020, 0.032, gauge::ALT, 54.0);
    dial(m, &f, 0.262, 0.066, 0.026, gauge::HI, 55.0);
    dial(m, &f, 0.262, -0.020, 0.026, gauge::CLOCK, 56.0);
    hp::plate(m, &f, -0.33, -0.166, -0.10, -0.108, 57.0);
    hp::populate(m, &f, -0.326, -0.162, -0.104, -0.112, 57.0, None);
    hp::plate(m, &f, 0.10, -0.166, 0.33, -0.064, 58.0);
    hp::populate(m, &f, 0.104, -0.162, 0.326, -0.068, 58.0, Some("VIEWSIGHT"));
}

// ---------------------------------------------------------------- side consoles

fn consoles(m: &mut Mesh, z0: f32, z1: f32, seed: f32, left: &[(f32, f32, &str)], right: &[(f32, f32, &str)]) {
    let (cx, top, floor) = (hp::CON_X, CON_Y, FLOOR);
    for s in [-1.0f32, 1.0] {
        // Inner side down to the floor, and the top: a grey tray the panels sit in.
        hp::quad_to(m, &GREY, [Vec3::new(s * cx, floor - 0.01, z1), Vec3::new(s * cx, floor - 0.01, z0), Vec3::new(s * cx, top, z0), Vec3::new(s * cx, top, z1)], Vec3::new(0.0, 0.3, (z0 + z1) * 0.5));
        let xo = |z: f32| s * (wall_x(z, top) + 0.004);
        hp::quad_to(m, &GREY, [Vec3::new(s * cx, floor - 0.01, z0), Vec3::new(xo(z0), floor - 0.01, z0), Vec3::new(xo(z0), top, z0), Vec3::new(s * cx, top, z0)], Vec3::new(0.0, 0.3, z0 - 1.0));
        m.patch(&GREY, 2, 16, s > 0.0, |u, v| {
            let z = z0 + (z1 - z0) * v;
            let x = s * cx + (xo(z) - s * cx) * u;
            (Vec3::new(x, top, z), [x, z], 0.0)
        });
        m.tube(&GREY, &[Vec3::new(s * cx, top - 0.004, z0), Vec3::new(s * cx, top - 0.004, z1)], &|_| 0.006, 10, true);
    }
    // Looking down from the seat: u is x, v forward.
    let f = Face::new(Vec3::new(0.0, top, 0.0), Vec3::X, -Vec3::Z);
    let mut seed = seed;
    for (s, list) in [(-1.0f32, left), (1.0, right)] {
        for &(za, zb, title) in list {
            seed += 7.0;
            let xo = wall_x((za + zb) * 0.5, top).min(wall_x(za, top)).min(wall_x(zb, top)) - 0.004;
            let (ua, ub) = if s < 0.0 { (-xo, -cx - 0.003) } else { (cx + 0.003, xo) };
            let (va, vb) = (-zb, -za);
            if title.is_empty() {
                // The throttle quadrant: a grey drum on the console.
                front::quadrant(m);
                continue;
            }
            hp::plate(m, &f, ua, va, ub, vb, seed);
            match title {
                "*INLET" => front::inlet_panel(m, &f, ua, ub, va, vb),
                "*AP" => front::autopilot_panel(m, &f, ua, ub, va, vb),
                "*ELEC" => front::elec_panel(m, &f, ua, ub, va, vb),
                _ => {}
            }
            if title.starts_with('*') {
                continue;
            }
            if title == "-" {
                rect(m, &legend_mat(style::PLACARD, 0, Vec3::new(0.7, 0.7, 0.66)), f.at_h((ua + ub) * 0.5, (va + vb) * 0.5, 0.0047), f.ax, f.ay, (ub - ua) * 0.32, (vb - va) * 0.3);
                continue;
            }
            hp::populate(m, &f, ua + 0.004, va + 0.004, ub - 0.004, vb - 0.004, seed, Some(title));
        }
    }
}

/// Looking down or behind from the front seat, the view is mostly of the cockpit.
pub fn sees_inside(eye: Vec3, d: Vec3) -> bool {
    let h = Vec2::new(d.x, d.z);
    let hl = h.length().max(1e-4);
    if d.z > 0.0 && d.x.abs() < 0.40 * hl && d.y < 0.25 {
        return true; // the headbox, and the bulkhead behind it
    }
    // How far out the cockpit's edge is that way, and how far below the eye.
    let fwd = (-d.z / hl).max(0.0);
    let side = (d.x / hl).abs();
    let reach = 1.0 / ((fwd / 0.68).powi(2) + (side / 0.40).powi(2)).sqrt().max(1e-3);
    let drop = eye.y - (0.75 * fwd + 0.47 * (1.0 - fwd)).max(0.45);
    d.y / hl < -drop / reach
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nothing in the cockpits pokes out through the canopies, stands outside
    /// the sills or comes up through the skin ahead of the opening.
    #[test]
    fn cockpits_fit_under_the_canopies() {
        let mut b = Builder::default();
        build(&mut b);
        let (mut n, mut bad) = (0, Vec::new());
        for p in &b.pieces {
            for v in &p.mesh.v {
                let [x, y, z] = v.pos;
                let ok = if open(z) {
                    // (The sills' lips lie against the frame: 2 cm of grace across.)
                    let z0 = sill_y(z);
                    if y > z0 { y < glass_y(z, x.abs() - 0.02) + 0.006 } else { x.abs() < canopy_at(z)[1] + 0.02 }
                } else {
                    y < skin_y(z, x) + 0.002 && x.abs() < row(z)[1]
                };
                if !(ok && y > FLOOR - 0.08 && z > Z0 - 0.01 && z < Z1 + 0.01) {
                    bad.push(format!("{} at {:?}", p.name, v.pos));
                }
                n += 1;
            }
        }
        assert!(bad.is_empty(), "{} vertices outside the cockpits, the first: {:?}", bad.len(), &bad[..bad.len().min(12)]);
        println!("{} cockpit pieces, {n} vertices, all under the canopies", b.pieces.len());
    }
}
