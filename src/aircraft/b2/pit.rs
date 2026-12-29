//! The B-2A's cockpit: two crew side by side under the hump, the pilot on the
//! left and the mission commander on the right, each with a centre stick, four
//! throttles on the left hand and a glass panel of four colour multifunction
//! displays. Laid out after published photographs (the cockpit seen from the
//! entry hatch with both crew aboard, Whiteman AFB, 2006; USAF and Northrop
//! Grumman releases) and the public descriptions (USAF fact sheet; Air & Space
//! Forces Magazine, "The Spirit of the B-2"; Northrop Grumman):
//!
//! - two wide front windscreens either side of a centre post and a side
//!   window beyond each (b2.py `WINDOWS`), the dark lined hump close overhead;
//! - a glare shield over a panel running the cockpit's width: each crew
//!   station two displays over two (the photographs show two rows), the
//!   centre stack between them with the master warning and caution lights,
//!   each crew member's keypad ("digital entry panel") with its scratchpad,
//!   the landing gear handle and the parking brake handle on its left;
//! - a centre stick in front of each seat (not a side-stick), rudder pedals,
//!   ACES II ejection seats;
//! - four throttles at each crew member's left hand: the pilot's on the left
//!   console, the mission commander's on the centre console;
//! - the engine start panel (battery, one start switch per engine, the start
//!   button) on the centre console ahead of the pilot's right hand;
//! - an overhead panel between the seats, and behind them the rest area
//!   (a cot, a chemical toilet), the floor hatch the crew climb in by.
//!
//! The panel's dimensions and every console's layout are estimates from
//! photographs (the cockpit's drawings are not public), and so are the
//! displays' pages: the 747's primary flight display, map and engine pages
//! (deck747.wgsl) stand in for the B-2's own, and the Raptor's scratchpad
//! (pit18.wgsl) for the keypads' (plane.wgsl, the display case). The consoles
//! other than the start panel and the throttles are stand-ins: titles and
//! switches decorative. Clickable: both sets of throttles, the gear handle,
//! the parking brake, the battery, the four engine start switches (the
//! simulator's one ignition), the start button, the speedbrake switch (the
//! drag rudders), the autopilot keys on the pilot's keypad and the trim on
//! both sticks. Not clickable: the toe brakes (the pedals are under the
//! panel, out of sight from the seat), the flaps (it has none).
//!
//! Everything here is body frame (+X right, +Y up, -Z forward).
use crate::aircraft::Hotspot;
use super::*;
use crate::aircraft::b747::deck::{legend_mat, rect, screen_quad, sid, style, Face};
use crate::aircraft::fa18::pit as hp;
use glam::{Mat4, Quat, Vec2, Vec3};
use hp::{BEZEL, BLK, FLOOR_M, GLARE, GREEN_LENS, GREY, GREY_DK, RED_LENS};

/// The light grey keys of the keypads.
const KEY: Mat = mt(mat::PLASTIC, 0.70, 0.70, 0.68);
/// The lining under the hump: dark grey, a little lighter than the panel.
const LINING: Mat = mt(mat::SATIN, 0.13, 0.135, 0.14).pat(pat::PIT);
const AMBER_LENS: Mat = mt(mat::LAMP, 1.0, 0.55, 0.05).x(lamp::ANNUNC);
const GRIP: Mat = mt(mat::RUBBER, 0.030, 0.030, 0.032).pat(pat::KNURL);
const CAP: Mat = mt(mat::PLASTIC, 0.012, 0.012, 0.013);

/// What `mat::DISPLAY` extra the B-2's screens get (plane.wgsl sends them to
/// the 747's and the Raptor's pages).
pub mod screens {
    /// The pilot's four: top outboard, top inboard, bottom outboard, bottom inboard.
    pub const PILOT: [f32; 4] = [48.0, 49.0, 50.0, 51.0];
    /// The mission commander's, likewise.
    pub const MC: [f32; 4] = [52.0, 53.0, 54.0, 55.0];
    /// The keypads' scratchpads, the standby display.
    pub const SCRATCH_L: f32 = 56.0;
    pub const SCRATCH_R: f32 = 57.0;
    pub const STANDBY: f32 = 58.0;
}

// ---------------------------------------------------------------- where things are

const FLOOR: f32 = 0.55;
/// The lining's front edge (under the glare shield), the bulkhead behind the rest area, the side walls.
const Z_FRONT: f32 = -7.04;
const Z_REAR: f32 = -2.80;
const X_WALL: f32 = 1.62;
/// The pedal well's front wall.
const Z_WELL: f32 = -6.40;
/// Consoles: height of their tops, front and back; the left one's inner edge and the centre one's half width.
const CON_Y: f32 = 0.84;
const CON_Z0: f32 = -5.62;
const CON_Z1: f32 = -4.12;
const CON_L: f32 = -0.93;
const CON_C: f32 = 0.29;
/// The side consoles' outer edges: as far out as the lining stays over their tops.
const CON_OUT: f32 = 1.44;
/// The seat reference points (as the Raptor's seat is drawn about `f22::seat::SRP`).
fn srp(s: f32) -> Vec3 {
    Vec3::new(s * 0.55, 0.66, -4.82)
}
/// The windows, right side: (span station, station aft of the nose) corners, b2.py `WINDOWS`.
const WINDOWS: [&[[f32; 2]]; 2] = [
    &[[0.07, 3.02], [0.62, 3.08], [1.00, 3.32], [1.12, 3.62], [0.94, 4.33], [0.07, 4.26]],
    &[[1.25, 3.78], [1.46, 4.30], [1.53, 4.84], [1.38, 5.04], [1.14, 4.94], [0.99, 4.50]],
];

/// The inside of the lining under the hump: the skin less its frames.
fn lin(x: f32, z: f32) -> f32 {
    (zu(x.abs(), z + NOSE) - 0.06).max(FLOOR + 0.004)
}
fn skin(x: f32, z: f32) -> f32 {
    zu(x.abs(), z + NOSE)
}
/// A window's corners moved out from its middle by `d`, as (x, z), on side s.
fn window(k: usize, s: f32, d: f32) -> Vec<Vec2> {
    let w = WINDOWS[k];
    let c = w.iter().fold(Vec2::ZERO, |a, p| a + Vec2::new(p[0], p[1])) / w.len() as f32;
    w.iter().map(|p| {
        let q = Vec2::new(p[0], p[1]);
        let q = q + (q - c).normalize() * d;
        Vec2::new(s * q.x, q.y - NOSE)
    }).collect()
}
fn inside(poly: &[Vec2], p: Vec2) -> bool {
    let mut c = false;
    let n = poly.len();
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (b.x - a.x) * (p.y - a.y) / (b.y - a.y) {
            c = !c;
        }
    }
    c
}
/// Is (x, z) in one of the windows' openings (grown by `d`)?
fn in_window(x: f32, z: f32, d: f32) -> bool {
    let s = if x < 0.0 { -1.0 } else { 1.0 };
    (0..2).any(|k| inside(&window(k, s, d), Vec2::new(x, z)))
}

// ---------------------------------------------------------------- the cockpit

pub fn build(b: &mut Builder) {
    let mut tub = Mesh::default();
    lining(&mut tub);
    walls(&mut tub);
    rest_area(&mut tub);
    b.fixed("cockpit tub", G_ENGINE, tub);

    let mut p = Mesh::default();
    let f = main_face();
    glare_shield(&mut p);
    main_panel(&mut p, &f);
    overhead(&mut p);
    b.fixed("instrument panel", G_ENGINE, p);

    let mut c = Mesh::default();
    consoles(&mut c);
    b.fixed("consoles", G_ENGINE, c);

    let mut s = Mesh::default();
    for side in [-1.0f32, 1.0] {
        let from = s.v.len();
        crate::aircraft::f22::seat::seat(&mut s);
        s.transform(from, Mat4::from_translation(srp(side) - crate::aircraft::f22::seat::SRP));
        // The seat's rails down to the floor.
        let c = srp(side);
        s.rbox(&GREY_DK, Vec3::new(c.x, (FLOOR + c.y - 0.11) * 0.5, c.z + 0.12), Vec3::new(0.17, (c.y - 0.11 - FLOOR) * 0.5 + 0.01, 0.20), 0.01, Quat::IDENTITY);
    }
    b.fixed("ejection seat", G_ENGINE, s);

    controls(b, &f);
}

// ---------------------------------------------------------------- lining, walls, floor

/// The lining under the hump, with the windows' openings cut out, and a trim
/// round each opening up to the glass.
/// The lining's grid (cells across, cells fore and aft): its vertices come
/// first in the "cockpit tub" piece, row by row across (`smooth_lining`).
pub const LINING_N: (usize, usize) = (108, 140);

fn lining(m: &mut Mesh) {
    let (nx, nz) = LINING_N;
    let at = |i: usize, j: usize| -> Vec3 {
        let x = -X_WALL + 2.0 * X_WALL * i as f32 / nx as f32;
        let z = Z_FRONT + (Z_REAR - Z_FRONT) * j as f32 / nz as f32;
        Vec3::new(x, lin(x, z), z)
    };
    let base = m.v.len() as u32;
    for i in 0..=nx {
        for j in 0..=nz {
            let p = at(i, j);
            let dx = at((i + 1).min(nx), j) - at(i.saturating_sub(1), j);
            let dz = at(i, (j + 1).min(nz)) - at(i, j.saturating_sub(1));
            m.push(p, dx.cross(dz), [p.x, p.z], &LINING, 0.0);
        }
    }
    let idx = |i: usize, j: usize| base + (i * (nz + 1) + j) as u32;
    for i in 0..nx {
        for j in 0..nz {
            let corners = [at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1)];
            // (Nor where, in the front corners ahead of the pedal wells, the
            // skin comes down below the floor and the lining would show through it.)
            if corners.iter().any(|p| in_window(p.x, p.z, 0.0) || p.y > skin(p.x, p.z) - 0.005) {
                continue;
            }
            let (a, b2) = (idx(i, j), idx(i + 1, j));
            m.i.extend([a, b2, a + 1, a + 1, b2, b2 + 1]);
        }
    }
    // Round each opening: a flat trim on the lining hiding the cut's steps, and
    // the reveal from the lining up to the glass.
    let trim = mt(mat::SATIN, 0.07, 0.072, 0.076).pat(pat::PIT);
    for s in [-1.0f32, 1.0] {
        for k in 0..2 {
            let (inner, outer) = (window(k, s, 0.0), window(k, s, 0.05));
            let ring = |w: &[Vec2], n: usize| -> Vec<Vec2> {
                (0..w.len()).flat_map(|e| (0..n).map(move |t| w[e].lerp(w[(e + 1) % w.len()], t as f32 / n as f32))).collect()
            };
            let (ri, ro) = (ring(&inner, 12), ring(&outer, 12));
            let c = inner.iter().fold(Vec2::ZERO, |a, p| a + *p) / inner.len() as f32;
            let cy = lin(c.x, c.y) - 0.3;
            let below = Vec3::new(c.x, cy, c.y);
            for t in 0..ri.len() {
                let u = (t + 1) % ri.len();
                let p = |q: Vec2, dy: f32| Vec3::new(q.x, lin(q.x, q.y) - dy, q.y);
                hp::quad_to(m, &trim, [p(ri[t], 0.006), p(ri[u], 0.006), p(ro[u], 0.006), p(ro[t], 0.006)], below);
                let g = |q: Vec2| Vec3::new(q.x, skin(q.x, q.y) - 0.012, q.y);
                hp::quad_to(m, &trim, [p(ri[t], 0.006), p(ri[u], 0.006), g(ri[u]), g(ri[t])], below + Vec3::new(0.0, 0.3, 0.0));
            }
        }
    }
}

fn walls(m: &mut Mesh) {
    // The side walls, from the floor up to the lining's edge.
    for s in [-1.0f32, 1.0] {
        m.patch(&GREY, 40, 4, s > 0.0, |u, v| {
            let z = Z_WELL + (Z_REAR - Z_WELL) * u;
            let y = FLOOR - 0.01 + (lin(s * X_WALL, z) + 0.004 - FLOOR) * v;
            (Vec3::new(s * X_WALL, y, z), [z, y], 0.0)
        });
    }
    // The floor, and the pedal well's front wall up to the glare shield.
    m.patch(&FLOOR_M, 16, 24, true, |u, v| {
        let x = (u * 2.0 - 1.0) * X_WALL;
        let z = Z_WELL + (Z_REAR - Z_WELL) * v;
        (Vec3::new(x, FLOOR, z), [x, z], 0.0)
    });
    m.patch(&GREY_DK, 16, 4, false, |u, v| {
        let x = (u * 2.0 - 1.0) * X_WALL;
        let y = FLOOR - 0.01 + (glare_y(x, Z_WELL) - 0.02 - FLOOR) * v;
        (Vec3::new(x, y, Z_WELL), [x, y], 0.0)
    });
    // The bulkhead behind the rest area, up to the lining.
    m.patch(&GREY, 24, 4, true, |u, v| {
        let x = (u * 2.0 - 1.0) * X_WALL;
        let y = FLOOR - 0.01 + (lin(x, Z_REAR) + 0.004 - FLOOR) * v;
        (Vec3::new(x, y, Z_REAR), [x, y], 0.0)
    });
    // Screws along the walls' panel joint above the consoles.
    for s in [-1.0f32, 1.0] {
        for k in 0..24 {
            let z = -5.6 + k as f32 * 0.11;
            if lin(X_WALL, z) < CON_Y + 0.09 {
                continue;
            }
            m.screw(&SCREW_PAINT, Vec3::new(s * (X_WALL - 0.0005), CON_Y + 0.06, z), Vec3::X * -s, 0.0024, k as f32);
        }
    }
}

/// Behind the seats: the cot along the left wall, the chemical toilet on the
/// right, the entry hatch in the floor between, racks on the bulkhead.
fn rest_area(m: &mut Mesh) {
    let cushion = mt(mat::FABRIC, 0.05, 0.055, 0.05).pat(pat::MESH);
    m.rbox(&GREY_DK, Vec3::new(-1.30, FLOOR + 0.17, -3.42), Vec3::new(0.30, 0.17, 0.55), 0.02, Quat::IDENTITY);
    m.rbox(&cushion, Vec3::new(-1.30, FLOOR + 0.37, -3.42), Vec3::new(0.29, 0.035, 0.54), 0.03, Quat::IDENTITY);
    m.rbox(&GREY_DK, Vec3::new(1.30, FLOOR + 0.21, -3.20), Vec3::new(0.22, 0.21, 0.24), 0.03, Quat::IDENTITY);
    m.lathe(&BLK, Vec3::new(1.30, FLOOR + 0.42, -3.20), Vec3::Y, &[[0.0, 0.0], [0.16, 0.0], [0.16, 0.02], [0.0, 0.02]], 20, false);
    // The hatch: a frame in the floor, its handle, the ladder stowed beside it.
    let hf = Face::new(Vec3::new(0.0, FLOOR, -3.50), Vec3::X, -Vec3::Z);
    m.slab(&GREY_DK, &hp::rrect(0.36, 0.30, 0.03), &[hp::ccw(hp::rrect(0.33, 0.27, 0.02))], hf.at_h(0.0, 0.0, 0.004), hf.ax, hf.ay, 0.006);
    m.rbox(&mt(mat::PAINT, 0.62, 0.45, 0.012), hf.at_h(0.0, -0.20, 0.012), Vec3::new(0.08, 0.012, 0.010), 0.004, Quat::IDENTITY);
    for k in 0..2 {
        let x = 0.48 + k as f32 * 0.30;
        m.tube(&STEEL, &[Vec3::new(x, FLOOR + 0.03, -3.0), Vec3::new(x, FLOOR + 0.03, -4.0)], &|_| 0.012, 10, true);
    }
    for k in 0..6 {
        let z = -3.1 - k as f32 * 0.17;
        m.tube(&STEEL, &[Vec3::new(0.48, FLOOR + 0.03, z), Vec3::new(0.78, FLOOR + 0.03, z)], &|_| 0.009, 8, true);
    }
    // Racks and a fire extinguisher on the bulkhead.
    for (x, w) in [(-0.62, 0.22), (0.0, 0.26), (0.62, 0.22)] {
        let top = lin(x, Z_REAR) - 0.10;
        m.rbox(&BLK, Vec3::new(x, (FLOOR + top) * 0.5 + 0.12, Z_REAR + 0.13), Vec3::new(w, (top - FLOOR) * 0.5 - 0.10, 0.12), 0.01, Quat::IDENTITY);
    }
    m.tube(&mt(mat::PAINT, 0.45, 0.03, 0.02), &[Vec3::new(-1.05, FLOOR + 0.25, Z_REAR + 0.08), Vec3::new(-1.05, FLOOR + 0.62, Z_REAR + 0.08)], &|_| 0.055, 16, true);
    let f = Face::new(Vec3::new(0.0, FLOOR + 0.06, Z_REAR + 0.255), Vec3::X, Vec3::Y);
    rect(m, &legend_mat(style::RED_PLACARD, sid("DANGER"), GREY.col), f.o, f.ax, f.ay, 0.035, 0.012);
}

// ---------------------------------------------------------------- glare shield and panel

/// The glare shield's top: flat, under the windscreens' lower edge, coming down with the lining toward the sides.
const GS_Y: f32 = 1.105;
const GS_Z: f32 = -5.79;
fn glare_y(x: f32, z: f32) -> f32 {
    GS_Y.min(lin(x, z) - 0.012)
}

fn glare_shield(m: &mut Mesh) {
    let half = 1.30;
    // (Fine enough that its edge against the windscreens is a clean curve.)
    m.patch(&GLARE.pat(pat::PIT), 88, 44, true, |u, v| {
        let x = (u * 2.0 - 1.0) * half;
        let z = GS_Z + (Z_FRONT - 0.02 - GS_Z) * v;
        (Vec3::new(x, glare_y(x, z), z), [x, z], 0.0)
    });
    // The rolled lip along its back edge, and the face down to the panel.
    let lip: Vec<Vec3> = (0..=40).map(|i| {
        let x = (i as f32 / 40.0 * 2.0 - 1.0) * (half - 0.02);
        Vec3::new(x, glare_y(x, GS_Z) - 0.008, GS_Z + 0.004)
    }).collect();
    m.tube(&mt(mat::FABRIC, 0.022, 0.022, 0.026), &lip, &|_| 0.010, 12, true);
    // The standby compass on the centre post, at the top of the windscreens.
    let c = Vec3::new(0.0, skin(0.0, -5.95) - 0.10, -5.95);
    m.rbox(&BLK, c, Vec3::new(0.035, 0.028, 0.030), 0.006, Quat::IDENTITY);
    let g = Face::new(c + Vec3::new(0.0, 0.0, 0.0305), Vec3::X, Vec3::Y);
    m.disc(&mt(mat::GLASS, 0.05, 0.05, 0.05), g.o, g.n(), g.ay, 0.018, 18);
    m.tube(&BLK, &[c + Vec3::new(0.0, 0.028, 0.0), Vec3::new(0.0, skin(0.0, -5.95) - 0.06, -5.95)], &|_| 0.008, 10, false);
}

/// The panel, leaning back 15 degrees; u = 0 on the centreline.
fn main_face() -> Face {
    let t = 15f32.to_radians();
    Face::new(Vec3::new(0.0, 0.93, -5.78), Vec3::X, Vec3::new(0.0, t.cos(), -t.sin()))
}
/// Each crew station's display columns (u, inboard and outboard of its middle) and rows (v).
const STATION_U: f32 = 0.55;
const COL_DU: f32 = 0.104;
const ROW_V: [f32; 2] = [0.062, -0.146];
/// The centre stack: the gear handle's slot, the parking brake's (u, v); the keypads' middles (u).
const GEAR: (f32, f32) = (-0.268, -0.150);
const PARK: (f32, f32) = (-0.040, -0.150);
const PAD_U: f32 = 0.148;

/// A multifunction display: a square screen `s` across (half) in a black
/// bezel, five square keys along each side, brightness and contrast rockers
/// in its top corners.
fn mfd(m: &mut Mesh, f: &Face, id: f32, s: f32, seed: f32) {
    let h = s + 0.024;
    m.slab(&BEZEL, &hp::rrect(h, h, 0.008), &[hp::ccw(hp::rrect(s + 0.003, s + 0.003, 0.003))], f.at_h(0.0, 0.0, 0.010), f.ax, f.ay, 0.03);
    m.slab(&BLK, &hp::rrect(s + 0.004, s + 0.004, 0.003), &[hp::ccw(hp::rrect(s + 0.0005, s + 0.0005, 0.002))], f.at_h(0.0, 0.0, 0.0115), f.ax, f.ay, 0.002);
    screen_quad(m, &mt(mat::DISPLAY, 0.0, 0.0, 0.0).x(id), f.at_h(0.0, 0.0, 0.0065), f.ax, f.ay, s, s);
    let g = f.sub(0.0, 0.0, 0.010);
    let e = h - 0.0115;
    let n = 5;
    let pitch = (2.0 * s - 0.016) / n as f32;
    for k in 0..n {
        let t = (k as f32 - (n as f32 - 1.0) * 0.5) * pitch;
        for (u, v) in [(t, -e), (-e, t), (e, t)] {
            m.rbox_lod(&KEY, g.at_h(u, v, 0.0021), Vec3::new(0.0055, 0.0055, 0.0021), 0.0011, g.rot());
        }
    }
    for du in [-1.0f32, 1.0] {
        for k in 0..2 {
            let u = du * (0.035 + k as f32 * 0.02);
            m.rbox_lod(&KEY, g.at_h(u, e, 0.0021), Vec3::new(0.0072, 0.0042, 0.0021), 0.0011, g.rot());
        }
    }
    for (du, dv) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        m.screw(&SCREW_BLACK, g.at(du * (h - 0.006), dv * (h - 0.006)), g.n(), 0.0017, seed + du + 2.0 * dv);
    }
}

fn main_panel(m: &mut Mesh, f: &Face) {
    // One panel across the cockpit, its outer ends cut back under the glare shield's shoulders.
    let outline = vec![
        Vec2::new(0.80, -0.255), Vec2::new(0.80, 0.10), Vec2::new(0.74, 0.175), Vec2::new(-0.74, 0.175), Vec2::new(-0.80, 0.10), Vec2::new(-0.80, -0.255),
    ];
    m.slab(&BLK, &hp::wind(outline, false), &[], f.o, f.ax, f.ay, 0.04);
    // Each station's four displays, canted a little toward its crew member.
    for (s, ids) in [(-1.0f32, screens::PILOT), (1.0, screens::MC)] {
        let eye = if s < 0.0 { EYE } else { EYE2 };
        for (k, (du, v)) in [(1.0f32, ROW_V[0]), (-1.0, ROW_V[0]), (1.0, ROW_V[1]), (-1.0, ROW_V[1])].into_iter().enumerate() {
            let u = s * (STATION_U + du * COL_DU);
            mfd(m, &toward(&f.sub(0.0, 0.0, 0.004), u, v, 0.12, eye), ids[k], 0.076, k as f32 + s * 7.0);
        }
    }
    let g = f.sub(0.0, 0.0, 0.0);
    // The master warning and caution lights at the top of the centre stack, a pair for each crew member.
    for s in [-1.0f32, 1.0] {
        for (k, (w, lens)) in [("WARN", RED_LENS), ("CAUT", AMBER_LENS)].into_iter().enumerate() {
            let u = s * (0.255 - k as f32 * 0.046);
            hp::light(m, &g, u, 0.135, 0.019, 0.012, sid(w), &lens);
        }
        hp::light(m, &g, s * 0.07, 0.135, 0.019, 0.012, sid("FIRE"), &RED_LENS);
    }
    // The keypads: a scratchpad window over a 3 x 4 pad and a column of function keys.
    for (s, id) in [(-1.0f32, screens::SCRATCH_L), (1.0, screens::SCRATCH_R)] {
        keypad(m, &g.sub(s * PAD_U, -0.010, 0.0), id, s < 0.0);
    }
    // The landing gear's lights over its handle's slot, the placards.
    hp::word(m, &g, GEAR.0 + 0.005, GEAR.1 + 0.083, 0.0030, "LDG GEAR");
    for (i, w) in ["NOSE", "LEFT", "RIGHT"].iter().enumerate() {
        hp::light(m, &g, GEAR.0 - 0.020 + i as f32 * 0.020, GEAR.1 + 0.063, 0.0082, 0.0062, sid(w), &GREEN_LENS);
    }
    m.rbox(&mt(mat::BLACK, 0.004, 0.004, 0.004), g.at_h(GEAR.0, GEAR.1, 0.0), Vec3::new(0.0055, 0.038, 0.002), 0.002, g.rot());
    hp::word(m, &g, GEAR.0 + 0.022, GEAR.1 + 0.030, 0.0028, "UP");
    hp::word(m, &g, GEAR.0 + 0.022, GEAR.1 - 0.034, 0.0028, "DN");
    hp::word(m, &g, PARK.0, PARK.1 + 0.030, 0.0028, "PARK BRAKE");
    // The standby display (attitude, airspeed and altitude) on the right of the stack's foot.
    let sf = g.sub(0.150, -0.190, 0.0);
    m.slab(&BEZEL, &hp::rrect(0.058, 0.046, 0.006), &[hp::ccw(hp::rrect(0.046, 0.036, 0.003))], sf.at_h(0.0, 0.0, 0.010), sf.ax, sf.ay, 0.03);
    screen_quad(m, &mt(mat::DISPLAY, 0.0, 0.0, 0.0).x(screens::STANDBY), sf.at_h(0.0, 0.0, 0.006), sf.ax, sf.ay, 0.045, 0.035);
    hp::knob(m, &sf.sub(0.0, 0.0, 0.010), -0.050, -0.040, 0.0045, 31.0, false);
    // Panel screws along its edges.
    for k in 0..14 {
        let v = -0.24 + k as f32 * 0.025;
        for s in [-1.0f32, 1.0] {
            m.screw(&SCREW_BLACK, g.at_h(s * 0.79, v, 0.0), g.n(), 0.0016, k as f32 + s);
        }
    }
    // The panel's foot down to the floor between the pedal wells (the pedals
    // either side of it), and its underside back from the glare shield.
    let foot = f.at_h(0.0, -0.255, -0.04);
    m.rbox(&GREY_DK, Vec3::new(0.0, (foot.y + FLOOR) * 0.5, foot.z - 0.05), Vec3::new(0.25, (foot.y - FLOOR) * 0.5, 0.08), 0.01, Quat::IDENTITY);
    // Either side, the panel's cheek down from the glare shield's shoulder to
    // the floor: its back, inner and outer faces, its top just under the
    // shield all the way along (a flat top would come through the shield
    // where it slopes down toward the wall).
    let (zb, top) = (GS_Z + 0.006, |x: f32, z: f32| glare_y(x, z) - 0.006);
    for s in [-1.0f32, 1.0] {
        let (x0, x1) = (0.802, 1.29);
        m.patch(&GREY_DK, 12, 4, false, |u, v| {
            let x = if s < 0.0 { -x1 + (x1 - x0) * u } else { x0 + (x1 - x0) * u };
            let y = FLOOR - 0.01 + (top(x, zb) - FLOOR + 0.01) * v;
            (Vec3::new(x, y, zb), [x, y], 0.0)
        });
        for (x, inner) in [(s * x0, true), (s * x1, false)] {
            m.patch(&GREY_DK, 10, 4, (s > 0.0) == inner, |u, v| {
                let z = zb + (Z_WELL - zb) * u;
                let y = FLOOR - 0.01 + (top(x, z) - FLOOR + 0.01) * v;
                (Vec3::new(x, y, z), [z, y], 0.0)
            });
        }
        m.patch(&GREY_DK, 12, 10, s < 0.0, |u, v| {
            let x = s * (x0 + (x1 - x0) * u);
            let z = zb + (Z_WELL - zb) * v;
            (Vec3::new(x, top(x, z), z), [x, z], 0.0)
        });
    }
}

/// A face at (u, v) on f, turned toward `eye` by `share`.
fn toward(f: &Face, u: f32, v: f32, share: f32, eye: Vec3) -> Face {
    let o = f.at(u, v);
    let n = f.n().lerp((eye - o).normalize(), share).normalize();
    let ax = f.ay.cross(n).normalize();
    Face::new(o, ax, n.cross(ax))
}

/// The keypad's fixed parts (the clickable keys are pieces: `pad_keys`).
const PAD_HW: f32 = 0.066;
const PAD_HH: f32 = 0.088;
/// Where on the keypad (from its middle) the function key column is, and its rows.
const FN_U: f32 = 0.050;
const FN_V: [f32; 4] = [0.024, 0.004, -0.016, -0.036];
fn keypad(m: &mut Mesh, f: &Face, id: f32, pilot: bool) {
    m.slab(&BEZEL, &hp::rrect(PAD_HW, PAD_HH, 0.006), &[], f.at_h(0.0, 0.0, 0.004), f.ax, f.ay, 0.012);
    let g = f.sub(0.0, 0.0, 0.004);
    m.rbox(&BLK, g.at_h(0.0, 0.066, 0.0006), Vec3::new(0.058, 0.014, 0.0010), 0.0010, g.rot());
    screen_quad(m, &mt(mat::DISPLAY, 0.0, 0.0, 0.0).x(id), g.at_h(0.0, 0.066, 0.0017), g.ax, g.ay, 0.056, 0.012);
    let key = |m: &mut Mesh, u: f32, v: f32, s: &str| {
        m.rbox_lod(&KEY, g.at_h(u, v, 0.0030), Vec3::new(0.0080, 0.0062, 0.0030), 0.0012, g.rot());
        rect(m, &legend_mat(11, sid(s), KEY.col), g.at_h(u, v, 0.00605), g.ax, g.ay, 0.0068, 0.0050);
    };
    let pad = [["1", "2", "3"], ["4", "5", "6"], ["7", "8", "9"], ["CLR", "0", "ENT"]];
    for (r, row) in pad.iter().enumerate() {
        for (c, s) in row.iter().enumerate() {
            key(m, -0.046 + 0.020 * c as f32, 0.034 - 0.016 * r as f32, s);
        }
    }
    // The function keys down the right: on the pilot's, the autopilot's are pieces.
    if !pilot {
        for (k, s) in ["A/P", "ALT", "HDG", "NAV"].iter().enumerate() {
            key(m, FN_U, FN_V[k], s);
        }
    }
    for (k, s) in ["COM1", "COM2", "IFF", "STPT", "MARK", "OTHR"].iter().enumerate() {
        key(m, -0.046 + 0.0192 * (k % 3) as f32 + if k % 3 == 2 { 0.0004 } else { 0.0 }, -0.052 - 0.016 * (k / 3) as f32, s);
    }
    for (du, dv) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        m.screw(&SCREW_BLACK, g.at(du * (PAD_HW - 0.005), dv * (PAD_HH - 0.005)), g.n(), 0.0015, du + 3.0 * dv);
    }
}

/// The overhead panel between the seats: lights, intercom, environmental
/// controls (stand-ins, decorative).
fn overhead(m: &mut Mesh) {
    let (z0, z1) = (-5.55, -4.45);
    let x = 0.30;
    let y = (0..=4).map(|k| lin(x, z0 + (z1 - z0) * k as f32 / 4.0)).fold(f32::MAX, f32::min) - 0.07;
    m.rbox(&GREY_DK, Vec3::new(0.0, y + 0.035, (z0 + z1) * 0.5), Vec3::new(x + 0.02, 0.035, (z1 - z0) * 0.5 + 0.02), 0.01, Quat::IDENTITY);
    // Looking up at it: u across, v aft.
    let f = Face::new(Vec3::new(0.0, y, 0.0), Vec3::X, Vec3::Z);
    let titles = ["INTR LT", "ECS", "OXY", "DEFOG"];
    for (k, t) in titles.iter().enumerate() {
        let (va, vb) = (z0 + (z1 - z0) * k as f32 / 4.0, z0 + (z1 - z0) * (k + 1) as f32 / 4.0);
        for s in [-1.0f32, 1.0] {
            let (ua, ub) = if s < 0.0 { (-x, -0.004) } else { (0.004, x) };
            hp::plate(m, &f, ua, va, ub, vb, 300.0 + k as f32 * 3.0 + s);
            hp::populate(m, &f, ua + 0.004, va + 0.004, ub - 0.004, vb - 0.004, 310.0 + k as f32 * 7.0 + s, if s < 0.0 { Some(t) } else { None });
        }
    }
}

// ---------------------------------------------------------------- consoles

fn console_box(m: &mut Mesh, x0: f32, x1: f32) {
    let c = Vec3::new((x0 + x1) * 0.5, (CON_Y + FLOOR) * 0.5, (CON_Z0 + CON_Z1) * 0.5);
    m.rbox(&GREY, c, Vec3::new((x1 - x0) * 0.5, (CON_Y - FLOOR) * 0.5, (CON_Z1 - CON_Z0) * 0.5), 0.012, Quat::IDENTITY);
}

/// Between a side console's outer edge and the wall the hump's lining comes
/// down below the consoles' height at the front: there the console's top
/// steps down under the lining to meet the wall (top, front and back faces).
fn console_sill(m: &mut Mesh, s: f32) {
    let (a, b) = (CON_OUT, X_WALL - 0.002);
    let top = |x: f32, z: f32| CON_Y.min(lin(x, z) - 0.010);
    m.patch(&GREY, 6, 24, s > 0.0, |u, v| {
        let x = s * (a + (b - a) * u);
        let z = CON_Z0 + (CON_Z1 - CON_Z0) * v;
        (Vec3::new(x, top(x, z), z), [x, z], 0.0)
    });
    for (z, front) in [(CON_Z0, true), (CON_Z1, false)] {
        m.patch(&GREY, 6, 3, (s > 0.0) == front, |u, v| {
            let x = s * (a + (b - a) * u);
            let y = FLOOR + (top(x, z) - FLOOR) * v;
            (Vec3::new(x, y, z), [x, y], 0.0)
        });
    }
}

/// The quadrant four levers stand in: a slot for each, the idle and full
/// marks; `xs` the levers' span stations.
fn quadrant(m: &mut Mesh, f: &Face, xs: [f32; 4], z0: f32, z1: f32) {
    let (ua, ub) = (xs[0] - 0.026, xs[3] + 0.026);
    m.rbox(&BLK, f.at_h((ua + ub) * 0.5, -(z0 + z1) * 0.5, 0.003), Vec3::new((ub - ua) * 0.5, (z1 - z0) * 0.5, 0.004), 0.003, f.rot());
    let g = f.sub(0.0, 0.0, 0.007);
    for x in xs {
        m.rbox(&mt(mat::BLACK, 0.004, 0.004, 0.004), g.at_h(x, -(z0 + z1) * 0.5, 0.0), Vec3::new(0.0035, (z1 - z0) * 0.5 - 0.014, 0.0012), 0.001, g.rot());
    }
    hp::word(&mut *m, &g, (ua + ub) * 0.5, -z0 - 0.008, 0.0030, "MAX");
    hp::word(&mut *m, &g, (ua + ub) * 0.5, -z1 + 0.008, 0.0030, "IDLE");
}

/// The throttle levers' span stations: the pilot's on the left console, the mission commander's on the centre console.
const THR_PILOT: [f32; 4] = [-1.215, -1.180, -1.145, -1.110];
const THR_MC: [f32; 4] = [0.095, 0.130, 0.165, 0.200];
/// Where the quadrants are along the consoles (front, back) and the levers' pivot under them.
const THR_Z: [f32; 2] = [-5.50, -5.04];
const THR_PIVOT: (f32, f32) = (CON_Y - 0.16, -5.27);
const THR_ARM: f32 = 0.235;
/// The engine start panel on the centre console: span stations of its columns, its rows (z).
const START_X: [f32; 4] = [-0.240, -0.200, -0.160, -0.120];
const START_Z: [f32; 2] = [-5.50, -5.40];
/// The weapons panel behind it: the bay doors and master arm switches' span stations, their row (z).
/// (Its place on the centre console, where both crew reach it, is an estimate: the
/// B-2's weapons panels have not been published.)
const WPN_X: [f32; 2] = [-0.215, -0.135];
const WPN_Z: f32 = -5.255;

fn consoles(m: &mut Mesh) {
    console_box(m, -CON_OUT, CON_L);
    console_box(m, 0.93, CON_OUT);
    console_sill(m, -1.0);
    console_sill(m, 1.0);
    console_box(m, -CON_C, CON_C);
    // Looking down from the seats: u is x, v forward.
    let f = Face::new(Vec3::new(0.0, CON_Y, 0.0), Vec3::X, -Vec3::Z);
    let mut seed = 150.0;
    // The left console: a panel ahead of the throttles, the quadrant, panels behind.
    let (lu0, lu1) = (-CON_OUT + 0.010, CON_L - 0.008);
    for (z0, z1, title) in [(CON_Z0 + 0.01, THR_Z[0] - 0.01, "COMM"), (THR_Z[1] + 0.01, -4.66, "FUEL"), (-4.66, CON_Z1 - 0.01, "IFF")] {
        seed += 7.0;
        hp::plate(m, &f, lu0, -z1, lu1, -z0, seed);
        hp::populate(m, &f, lu0 + 0.004, -z1 + 0.004, lu1 - 0.004, -z0 - 0.004, seed, Some(title));
    }
    hp::plate(m, &f, lu0, -THR_Z[1], THR_PILOT[0] - 0.032, -THR_Z[0], seed + 1.0);
    hp::plate(m, &f, THR_PILOT[3] + 0.032, -THR_Z[1], lu1, -THR_Z[0], seed + 2.0);
    quadrant(m, &f, THR_PILOT, THR_Z[0], THR_Z[1]);
    // Beside the quadrant: the speedbrake switch's place (the switch is a piece).
    let g = f.sub(0.0, 0.0, 0.0043);
    hp::word(m, &g, -1.020, -THR_Z[0] - 0.040, 0.0032, "SPD BRK");
    // The right console: the mission commander's radios and sensors (stand-ins).
    let (ru0, ru1) = (0.93 + 0.008, CON_OUT - 0.010);
    for (z0, z1, title) in [(CON_Z0 + 0.01, -5.20, "COMM"), (-5.20, -4.76, "SENSOR"), (-4.76, CON_Z1 - 0.01, "FCS")] {
        seed += 7.0;
        hp::plate(m, &f, ru0, -z1, ru1, -z0, seed);
        hp::populate(m, &f, ru0 + 0.004, -z1 + 0.004, ru1 - 0.004, -z0 - 0.004, seed, Some(title));
    }
    // The centre console: the engine start panel on the left half and the
    // mission commander's throttles on the right, panels behind.
    let (cu0, cu1) = (-CON_C + 0.008, CON_C - 0.008);
    hp::plate(m, &f, cu0, -(START_Z[1] + 0.07), -0.010, -CON_Z0 - 0.01, seed + 3.0);
    hp::word(m, &g, (cu0 - 0.010) * 0.5, -CON_Z0 - 0.022, 0.0040, "ENG START");
    for (k, x) in START_X.into_iter().enumerate() {
        hp::word(m, &g, x, -START_Z[1] + 0.022, 0.0030, ["ENG 1", "ENG 2", "ENG 3", "ENG 4"][k]);
        m.lathe(&CHROME, g.at(x, -START_Z[1]), g.n(), &[[0.0060, 0.0], [0.0060, 0.0018], [0.0045, 0.0024], [0.0, 0.0026]], 12, false);
    }
    hp::word(m, &g, START_X[0], -START_Z[0] + 0.020, 0.0030, "BATT");
    m.lathe(&CHROME, g.at(START_X[0], -START_Z[0]), g.n(), &[[0.0060, 0.0], [0.0060, 0.0018], [0.0045, 0.0024], [0.0, 0.0026]], 12, false);
    hp::word(m, &g, START_X[2], -START_Z[0] + 0.020, 0.0030, "START");
    m.rbox(&BEZEL, g.at_h(START_X[2], -START_Z[0], 0.003), Vec3::new(0.012, 0.012, 0.003), 0.002, g.rot());
    hp::plate(m, &f, 0.010, -THR_Z[1], cu1, -THR_Z[0], seed + 4.0);
    quadrant(m, &f, THR_MC, THR_Z[0], THR_Z[1]);
    // The weapons panel: the bay doors' and the master arm's switches, guarded.
    hp::plate(m, &f, cu0, -(WPN_Z + 0.06), -0.010, -(START_Z[1] + 0.07), seed + 5.0);
    hp::word(m, &g, (cu0 - 0.010) * 0.5, -(START_Z[1] + 0.07) - 0.012, 0.0036, "WEAPONS");
    for (x, top, bottom) in [(WPN_X[0], "BAY DOORS", "OPEN"), (WPN_X[1], "MASTER ARM", "ARM")] {
        hp::word(m, &g, x, -WPN_Z + 0.030, 0.0026, top);
        hp::word(m, &g, x, -WPN_Z + 0.017, 0.0024, bottom);
        hp::word(m, &g, x, -WPN_Z - 0.020, 0.0024, if bottom == "ARM" { "SAFE" } else { "CLOSE" });
        m.lathe(&CHROME, g.at(x, -WPN_Z), g.n(), &[[0.0060, 0.0], [0.0060, 0.0018], [0.0045, 0.0024], [0.0, 0.0026]], 12, false);
        // (a guard either side of the switch, as on any weapons switch)
        for d in [-0.013f32, 0.013] {
            m.rbox(&BEZEL, g.at_h(x + d, -WPN_Z, 0.010), Vec3::new(0.0018, 0.010, 0.012), 0.0012, g.rot());
        }
    }
    for (z0, z1, title) in [(WPN_Z + 0.06, THR_Z[1] + 0.01, "FUEL"), (THR_Z[1] + 0.01, -4.58, "ECS"), (-4.58, CON_Z1 - 0.01, "OXY")] {
        seed += 7.0;
        let (a, b) = if title == "FUEL" { (cu0, -0.010) } else { (cu0, cu1) };
        hp::plate(m, &f, a, -z1, b, -z0, seed);
        hp::populate(m, &f, a + 0.004, -z1 + 0.004, b - 0.004, -z0 - 0.004, seed, Some(title));
    }
}

// ---------------------------------------------------------------- what moves

fn controls(b: &mut Builder, f: &Face) {
    // The sticks.
    for s in [-1.0f32, 1.0] {
        stick(b, s);
    }
    // The throttles: four levers each side, each its own piece and target.
    for (xs, pilot) in [(THR_PILOT, true), (THR_MC, false)] {
        for (k, x) in xs.into_iter().enumerate() {
            let pivot = Vec3::new(x, THR_PIVOT.0, THR_PIVOT.1);
            let mut lever = Mesh::default();
            let top = pivot + Vec3::Y * THR_ARM;
            lever.tube(&STEEL, &[pivot + Vec3::Y * 0.12, top], &|t| 0.0045 - 0.001 * t, 10, false);
            // A rounded knob, the outer lever's (nearest the hand) ridged for the palm.
            let knob = top + Vec3::new(0.0, 0.010, 0.006);
            lever.rbox(&if (k == 0) == pilot { GRIP } else { CAP }, knob, Vec3::new(0.0125, 0.016, 0.020), 0.009, Quat::IDENTITY);
            let names: [&'static str; 4] = if pilot { ["pilot throttle 1", "pilot throttle 2", "pilot throttle 3", "pilot throttle 4"] } else { ["mc throttle 1", "mc throttle 2", "mc throttle 3", "mc throttle 4"] };
            let piece = b.add(names[k], G_ENGINE, lever, Anim::hinge(Drive::new(Input::Throttle, -0.62).offset(0.31)), pivot, Vec3::X, None);
            b.pieces[piece].hotspot = Some(Hotspot::wheel(knob - pivot + Vec3::Y * 0.006, 0.0150, "throttle_up", "throttle_down"));
        }
    }
    // The speedbrake switch beside the pilot's throttles: a lever-lock toggle, aft to open.
    let g = Face::new(Vec3::new(0.0, CON_Y + 0.0043, 0.0), Vec3::X, -Vec3::Z);
    toggle(b, &g, "speedbrake switch", -1.020, -THR_Z[0] - 0.062, Some(Input::Speedbrake), "speedbrake");
    // The engine start panel: the battery, a start switch per engine (all of
    // them the simulator's one ignition), the start button.
    toggle(b, &g, "battery switch", START_X[0], -START_Z[0], Some(Input::Master), "master");
    let names = ["engine 1 switch", "engine 2 switch", "engine 3 switch", "engine 4 switch"];
    for (k, x) in START_X.into_iter().enumerate() {
        toggle(b, &g, names[k], x, -START_Z[1], Some(Input::Ignition), "ignition");
    }
    // The weapons panel: the bay doors (the canopy key's) and the master arm.
    toggle(b, &g, "bay doors switch", WPN_X[0], -WPN_Z, Some(Input::Canopy), "canopy");
    toggle(b, &g, "master arm switch", WPN_X[1], -WPN_Z, Some(Input::MasterArm), "master_arm");
    let c = g.at(START_X[2], -START_Z[0]);
    let mut sb = Mesh::default();
    sb.lathe(&mt(mat::PLASTIC, 0.10, 0.10, 0.10), c + g.n() * 0.006, g.n(), &[[0.0080, 0.0], [0.0080, 0.0040], [0.0068, 0.0052], [0.0, 0.0055]], 18, false);
    rect(&mut sb, &legend_mat(style::KEY, sid("START"), Vec3::splat(0.10)), c + g.n() * 0.0116, g.ax, g.ay, 0.0058, 0.0026);
    let k = b.add("start button", G_ENGINE, sb, Anim::Fixed, c, Vec3::X, None);
    b.pieces[k].hotspot = Some(Hotspot::hold(g.n() * 0.0115, 0.0090, "starter"));

    // The pilot's keypad's autopilot keys.
    let pg = f.sub(-PAD_U, -0.010, 0.008);
    for (k, (s, id)) in [("A/P", "ap"), ("ALT", "ap_alt"), ("HDG", "ap_hdg"), ("NAV", "ap_nav")].into_iter().enumerate() {
        let c = pg.at(FN_U, FN_V[k]);
        let mut km = Mesh::default();
        km.rbox_lod(&KEY, c + pg.n() * 0.0030, Vec3::new(0.0080, 0.0062, 0.0030), 0.0012, pg.rot());
        rect(&mut km, &legend_mat(11, sid(s), KEY.col), c + pg.n() * 0.00605, pg.ax, pg.ay, 0.0068, 0.0050);
        let name: &'static str = ["keypad a/p key", "keypad alt key", "keypad hdg key", "keypad nav key"][k];
        let piece = b.add(name, G_ENGINE, km, Anim::Fixed, c, Vec3::X, None);
        b.pieces[piece].hotspot = Some(Hotspot::click(pg.n() * 0.006, 0.0068, id));
    }

    // The landing gear handle: a wheel-shaped knob (a red light in it) on an arm up and down its slot.
    let w = f.sub(GEAR.0, GEAR.1, 0.0);
    let mut gh = Mesh::default();
    let arm_top = w.at_h(0.0, 0.0, 0.055);
    gh.tube(&STEEL, &[w.at_h(0.0, 0.0, -0.01), arm_top], &|t| 0.0050 - 0.0008 * t, 12, false);
    let c = arm_top + w.n() * 0.004;
    let white = mt(mat::PLASTIC, 0.75, 0.74, 0.70);
    let prof: Vec<[f32; 2]> = {
        let mut p = vec![[0.0, 0.0], [0.017, 0.0], [0.0195, 0.0025]];
        for k in 0..6 {
            let y = 0.004 + k as f32 * 0.003;
            p.push([0.0202, y]);
            p.push([0.0190, y + 0.0012]);
        }
        p.extend([[0.0202, 0.0220], [0.017, 0.0245], [0.0, 0.0245]]);
        p
    };
    gh.lathe(&white, c - w.ax * 0.0122, w.ax, &prof, 26, false);
    gh.lathe(&RED_LENS, c - w.ax * 0.0128, w.ax, &[[0.0, 0.0], [0.0085, 0.0], [0.0085, 0.0256], [0.0, 0.0256]], 16, false);
    let piece = b.add("gear handle", G_ENGINE, gh, Anim::slide(Drive::new(Input::GearHandle, -0.030), w.ay), w.o, Vec3::X, None);
    b.pieces[piece].hotspot = Some(Hotspot::click(c - w.o, 0.022, "gear"));

    // The parking brake handle: a T handle pulled out to set.
    let pb = f.sub(PARK.0, PARK.1, 0.0);
    let mut ph = Mesh::default();
    ph.tube(&STEEL, &[pb.at_h(0.0, 0.0, -0.004), pb.at_h(0.0, 0.0, 0.022)], &|_| 0.004, 10, false);
    ph.tube(&mt(mat::PLASTIC, 0.08, 0.08, 0.085), &[pb.at_h(-0.022, 0.0, 0.026), pb.at_h(0.022, 0.0, 0.026)], &|_| 0.0058, 12, true);
    let piece = b.add("parking brake handle", G_ENGINE, ph, Anim::slide(Drive::new(Input::ParkingBrake, 0.03), pb.n()), pb.o, Vec3::X, None);
    b.pieces[piece].hotspot = Some(Hotspot::click(pb.n() * 0.026, 0.016, "parking_brake"));

    // The rudder pedals: the Raptor's, under each crew member's panel (their
    // toe brakes out of reach of the mouse here: hidden under the panel).
    for s in [-1.0f32, 1.0] {
        let mut t = Builder::default();
        crate::aircraft::f22::seat::pedals(&mut t);
        let d = srp(s) - crate::aircraft::f22::seat::SRP;
        for mut p in t.pieces {
            let from = 0;
            p.mesh.transform(from, Mat4::from_translation(d));
            p.pivot += d;
            p.hotspot = None;
            let name: &'static str = match (p.name, s < 0.0) {
                ("rudder pedal", true) => "pilot rudder pedal",
                ("rudder pedal", false) => "mc rudder pedal",
                (_, true) => "pilot pedal box",
                (_, false) => "mc pedal box",
            };
            p.name = name;
            b.pieces.push(p);
        }
    }
}

/// A lever-lock toggle switch on the consoles' face `g` at (u, v): tipped aft
/// (toward the crew) for off, forward for on.
fn toggle(b: &mut Builder, g: &Face, name: &'static str, u: f32, v: f32, input: Option<Input>, id: &'static str) {
    let piv = g.at(u, v);
    let mut t = Mesh::default();
    t.tube(&CHROME, &[piv + g.n() * 0.002, piv + g.n() * 0.017], &|s| 0.0019 + 0.0006 * s, 10, true);
    t.dome(&CHROME, piv + g.n() * 0.017, g.n(), 0.0027, 0.0021, 10, 0.0);
    let anim = match input { Some(i) => Anim::hinge(Drive::new(i, -0.70).offset(0.35)), None => Anim::Fixed };
    let k = b.add(name, G_ENGINE, t, anim, piv, Vec3::X, None);
    b.pieces[k].hotspot = Some(Hotspot::click(g.n() * 0.0170, 0.0080, id));
}

/// A centre stick: a boot on the floor, a long shaft, a grip leaning a little
/// forward with the trim switch on top (clickable).
fn stick(b: &mut Builder, s: f32) {
    let base = Vec3::new(s * 0.55, FLOOR + 0.02, -5.38);
    let mut boot = Mesh::default();
    let prof: Vec<[f32; 2]> = (0..=10).map(|i| {
        let t = i as f32 / 10.0;
        [0.060 - 0.035 * t + 0.004 * (i % 2) as f32, t * 0.07]
    }).collect();
    boot.lathe(&mt(mat::RUBBER, 0.024, 0.024, 0.026), base, Vec3::Y, &prof, 20, true);
    // (both named "stick": what the VR hands grab and Settings › VR hides)
    let names: [&'static str; 2] = if s < 0.0 { ["pilot stick gimbal", "stick"] } else { ["mc stick gimbal", "stick"] };
    let g = b.add(names[0], G_ENGINE, boot, Anim::hinge(Drive::new(Input::Pitch, 0.18)), base, Vec3::X, None);
    let mut m = Mesh::default();
    let up = Vec3::new(0.0, 1.0, -0.08).normalize();
    let grip0 = base + up * 0.30;
    m.tube(&mt(mat::SATIN, 0.06, 0.062, 0.066).pat(pat::PIT), &[base + Vec3::Y * 0.05, grip0], &|t| 0.012 - 0.003 * t, 14, false);
    // The grip: a tapered, rounded handle, the trigger in front, the thumb buttons.
    let grip1 = grip0 + up * 0.115;
    m.tube(&GRIP, &[grip0, grip0.lerp(grip1, 0.5), grip1], &|t| 0.017 + 0.003 * (t * std::f32::consts::PI).sin(), 18, true);
    m.dome(&CAP, grip1, up, 0.019, 0.012, 16, 0.0);
    m.rbox(&CAP, grip0.lerp(grip1, 0.55) + Vec3::new(0.0, 0.0, -0.019), Vec3::new(0.005, 0.014, 0.004), 0.002, Quat::IDENTITY);
    let stick = b.add(names[1], G_ENGINE, m, Anim::hinge(Drive::new(Input::Roll, -0.16)), base, Vec3::Z, Some(g));
    // The weapon release ("pickle") button: red, on the grip's inboard shoulder under the thumb.
    let (wr, wn) = (grip1 + up * 0.010 + Vec3::new(-s * 0.010, 0.0, 0.004), (up + Vec3::X * -s * 0.6).normalize());
    let mut w = Mesh::default();
    w.lathe(&mt(mat::PLASTIC, 0.42, 0.03, 0.025), wr, wn, &[[0.0045, 0.0], [0.0045, 0.003], [0.0, 0.004]], 12, false);
    let name: &'static str = if s < 0.0 { "pilot weapon release" } else { "mc weapon release" };
    let k = b.add(name, G_ENGINE, w, Anim::Fixed, base, Vec3::X, Some(stick));
    b.pieces[k].hotspot = Some(Hotspot::click(wr + wn * 0.003 - base, 0.0055, "fire_missile"));
    // The trim switch: a four-way hat on top of the grip.
    let th = grip1 + up * 0.012 + Vec3::new(s * 0.004, 0.0, -0.004);
    let mut tm = Mesh::default();
    tm.lathe(&CAP, th, up, &[[0.0060, 0.0], [0.0060, 0.003], [0.0042, 0.0055], [0.0, 0.006]], 14, false);
    let name: &'static str = if s < 0.0 { "pilot trim switch" } else { "mc trim switch" };
    let k = b.add(name, G_ENGINE, tm, Anim::Fixed, base, Vec3::X, Some(stick));
    b.pieces[k].hotspot = Some(Hotspot::wheel(th + up * 0.006 - base, 0.0085, "trim_up", "trim_down"));
}

/// Does a look from the eye along `d` meet the cockpit rather than a window?
/// (March along it until it passes the lining: through a window opening or not.)
pub fn sees_inside(eye: Vec3, d: Vec3) -> bool {
    let d = d.normalize_or_zero();
    for k in 1..=120 {
        let p = eye + d * (k as f32 * 0.025);
        if p.x.abs() > X_WALL || p.y < FLOOR || p.z > Z_REAR || p.z < Z_FRONT {
            return true;
        }
        if p.y >= lin(p.x, p.z) {
            return !in_window(p.x, p.z, 0.0);
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crew_look_out_through_the_windows() {
        // Ahead through the windscreen, out the side window, up into the lining, down into the cockpit.
        assert!(!sees_inside(EYE, Vec3::new(0.0, 0.05, -1.0)));
        assert!(!sees_inside(EYE2, Vec3::new(0.0, 0.05, -1.0)));
        assert!(!sees_inside(EYE, Vec3::new(-0.8, 0.0, -1.0)));
        assert!(sees_inside(EYE, Vec3::new(0.0, 1.0, 0.0)));
        assert!(sees_inside(EYE, Vec3::new(0.0, -1.0, -0.3)));
        assert!(sees_inside(EYE, Vec3::new(0.0, 0.0, 1.0)));
        // The eyes are under the lining, clear of it.
        for e in [EYE, EYE2] {
            assert!(lin(e.x, e.z) - e.y > 0.25, "{}", lin(e.x, e.z) - e.y);
        }
    }


    /// Nothing in the cockpit comes through the crew compartment's skin.
    #[test]
    fn cockpit_inside_the_skin() {
        let mut b = Builder::default();
        build(&mut b);
        let mut bad = Vec::new();
        for p in &b.pieces {
            let (mut worst, mut at) = (0.0f32, Vec3::ZERO);
            for &i in &p.mesh.i {
                let q = Vec3::from(p.mesh.v[i as usize].pos);
                let out = q.y - (skin(q.x, q.z) - 0.005);
                if out > worst {
                    (worst, at) = (out, q);
                }
            }
            if worst > 0.0 {
                bad.push(format!("{} {:.3} m out at {at:.2}", p.name, worst));
            }
        }
        assert!(bad.is_empty(), "through the skin:\n{}", bad.join("\n"));
    }
}

/// Evens out the lining's baked occlusion over about 15 cm: shut in under the
/// hump, only the few rays that find a window get out, and each vertex's
/// handful of them shows as blotches a hand across.
pub fn smooth_lining(b: &mut Builder) {
    let Some(p) = b.pieces.iter_mut().find(|p| p.name == "cockpit tub") else { return };
    let (nx, nz) = (LINING_N.0 + 1, LINING_N.1 + 1);
    if p.mesh.v.len() < nx * nz {
        return;
    }
    let ao: Vec<f32> = p.mesh.v[..nx * nz].iter().map(|v| v.col[3]).collect();
    let r = 5i32;
    for i in 0..nx {
        for j in 0..nz {
            let (mut sum, mut w) = (0.0, 0.0);
            for di in -r..=r {
                for dj in -r..=r {
                    let (a, c) = (i as i32 + di, j as i32 + dj);
                    if a < 0 || c < 0 || a >= nx as i32 || c >= nz as i32 {
                        continue;
                    }
                    let k = 1.0 / (1.0 + (di * di + dj * dj) as f32 * 0.15);
                    sum += ao[a as usize * nz + c as usize] * k;
                    w += k;
                }
            }
            p.mesh.v[i * nz + j].col[3] = sum / w;
        }
    }
}

