//! The F-22A's cockpit: a glass office under the frameless bubble, with no
//! round instruments at all. Laid out after the USAF museum's F-22A cockpit
//! (photographs: Commons "Lockheed Martin F-22A Raptor cockpit.jpg") and the
//! public descriptions of its six colour LCDs (USAF fact sheet, Code One
//! "The New Front Office", airforce-technology.com):
//!
//! - the integrated control panel (ICP) standing out under the wide-field
//!   HUD: a row of ten function keys across its top, a 3 x 4 keypad and a
//!   scratchpad window on the left, five green option windows on the right
//!   with a round option select button beside each, a rocker and an enter key
//!   at its right edge; a pair of red warning lights either side of it;
//! - an up-front display (3 x 4 in) either side of the ICP: communication,
//!   navigation and identification data and the caution list on the left, the
//!   standby flight group and fuel quantity on the right;
//! - the primary multifunction display (PMFD, 8 x 8 in) in the middle, the
//!   tactical situation display; a secondary display (SMFD, 6.25 x 6.25 in)
//!   either side of it and the third below it between the knees;
//! - the landing gear handle, the emergency/parking brake handle and the
//!   master arm switch at the panel's left and right edges;
//! - the side-stick on the right console, the throttles on the left
//!   (`hotas.rs`), an ACES II seat (`seat.rs`).
//!
//! The panel's exact dimensions are not public: sizes come from the displays'
//! published sizes, positions are estimates from photographs. The display
//! pages are drawn by pit18.wgsl's Raptor-only `display22` (and the HUD by
//! `hud22`), behind the aircraft's own kind (4). Everything here is body
//! frame (+X right, +Y up, -Z forward).
use crate::aircraft::Hotspot;
use super::*;
use super::hotas::{self, STICK, THR_X};
use super::seat::{self, SRP};
use crate::aircraft::b747::deck::{legend_mat, rect, screen_quad, sid, style, Face};
use crate::aircraft::fa18::pit as hp;
use glam::{Quat, Vec2, Vec3};
use hp::{BEZEL, BLK, COMBINER_FRAME, FLOOR_M, GLARE, GREEN_LENS, GREY, GREY_DK, RED_LENS};
use std::f32::consts::{FRAC_PI_2, TAU};

/// The light grey square keys round the displays and on the ICP (the museum aircraft's).
const KEY: Mat = mt(mat::PLASTIC, 0.72, 0.72, 0.70);
const KNOB_CAP: Mat = mt(mat::PLASTIC, 0.70, 0.70, 0.68);

/// What `mat::DISPLAY` extra the Raptor's screens get (pit18.wgsl `display22`).
pub mod screens {
    pub const PMFD: f32 = 40.0;
    pub const SMFD_L: f32 = 41.0;
    pub const SMFD_R: f32 = 42.0;
    pub const SMFD_C: f32 = 43.0;
    pub const UFD_L: f32 = 44.0;
    pub const UFD_R: f32 = 45.0;
    /// the ICP's five option windows (one screen) and its scratchpad
    pub const ICP_OPT: f32 = 46.0;
    pub const ICP_SCR: f32 = 47.0;
}

// ---------------------------------------------------------------- where things are

const FLOOR: f32 = hp::FLOOR;
/// Side consoles: height of their tops, inner edge, front and back.
const CON_Y: f32 = hp::CON_Y;
const CON_X: f32 = hp::CON_X;
const CON_Z0: f32 = -6.28;
const CON_Z1: f32 = -4.72;
/// The bulkhead behind the seat.
const REAR_Z: f32 = -4.64;

/// The canopy (f22.py CANOPY): Blender station, half width at the sill, height of the top.
const CANOPY: [[f32; 3]; 10] = [
    [7.30, 0.20, 0.52], [7.00, 0.33, 0.74], [6.60, 0.42, 0.98], [6.20, 0.46, 1.14], [5.70, 0.48, 1.23],
    [5.20, 0.48, 1.25], [4.70, 0.46, 1.18], [4.30, 0.40, 1.04], [3.95, 0.30, 0.86], [3.70, 0.18, 0.72],
];

fn canopy_at(z: f32) -> [f32; 3] {
    let y = -z;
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
/// Height of the fuselage's upper skin at station z, x out (f22.py section_z:
/// flat across the top, then a facet down to the chine).
fn skin_y(z: f32, x: f32) -> f32 {
    let [_, hw, top, mid, _, wt, _, ku, _] = fuse_at(-z);
    let ax = x.abs().min(hw);
    if ax <= wt || hw - wt < 1e-6 {
        return top;
    }
    mid + (top - mid) * (1.0 - (1.0 - (hw - ax) / (hw - wt)).powf(ku))
}
/// Where the canopy stands on the skin (f22.py sill_z), and the top of the sill inside it.
fn sill_y(z: f32) -> f32 {
    skin_y(z, canopy_at(z)[1]) - 0.02
}
fn sill_top(z: f32) -> f32 {
    sill_y(z) + 0.018
}
/// The cockpit's side walls: straight down from the sill's inner face (f22.py: w - 0.03).
fn wall_x(z: f32) -> f32 {
    (canopy_at(z)[1] - 0.034).max(0.20)
}
/// Height of the canopy glass's inside at station z, x out (f22.py canopy_arc).
fn glass_y(z: f32, x: f32) -> f32 {
    let [_, w, zt] = canopy_at(z);
    let z0 = sill_y(z);
    let c = (x.abs() / w).min(1.0);
    z0 + (zt - z0) * (1.0 - c * c).sqrt() - 0.006
}

// ---------------------------------------------------------------- the cockpit

pub fn build(b: &mut Builder) {
    let mut tub = Mesh::default();
    walls(&mut tub);
    rear(&mut tub);
    b.fixed("cockpit tub", G_ENGINE, tub);

    let mut p = Mesh::default();
    let f = main_face();
    main_panel(&mut p, &f);
    pedestal(&mut p);
    hood(&mut p);
    hud(&mut p);
    icp_body(&mut p);
    b.fixed("instrument panel", G_ENGINE, p);

    let mut c = Mesh::default();
    consoles(&mut c, b);
    b.fixed("consoles", G_ENGINE, c);

    let mut s = Mesh::default();
    seat::seat(&mut s);
    // (Its rails stand a little taller than this canopy has room for.)
    for v in s.v.iter_mut() {
        v.pos[1] = v.pos[1].min(glass_y(v.pos[2], v.pos[0]) - 0.012);
    }
    b.fixed("ejection seat", G_ENGINE, s);

    let mut g = Mesh::default();
    combiner(&mut g);
    let k = b.fixed("hud combiner", G_ENGINE, g);
    b.pieces[k].glass = true;

    controls(b, &f);
}

// ---------------------------------------------------------------- walls, floor, rear deck

fn walls(m: &mut Mesh) {
    let (z0, z1) = (-6.92, REAR_Z + 0.02);
    for s in [-1.0f32, 1.0] {
        // The side wall: from the floor up to the canopy sill.
        m.patch(&GREY, 40, 12, s < 0.0, |u, v| {
            let z = z0 + (z1 - z0) * u;
            let top = sill_top(z) - 0.004;
            let y = FLOOR - 0.02 + (top - FLOOR + 0.02) * v;
            (Vec3::new(s * wall_x(z), y, z), [z, y], 0.0)
        });
        // The rounded inner lip of the sill on top of it, with the canopy's lock hooks.
        let lip: Vec<Vec3> = (0..=40).map(|i| {
            let z = z0 + 0.1 + (z1 - z0 - 0.1) * i as f32 / 40.0;
            Vec3::new(s * (wall_x(z) - 0.006), sill_top(z) - 0.007, z)
        }).collect();
        m.tube(&GREY, &lip, &|_| 0.010, 14, true);
        for k in 0..6 {
            let z = -6.35 + k as f32 * 0.30;
            let p = Vec3::new(s * (wall_x(z) - 0.018), sill_top(z) - 0.012, z);
            m.rbox(&GREY_DK, p, Vec3::new(0.008, 0.012, 0.016), 0.003, Quat::IDENTITY);
            m.bolt(&STEEL, p + Vec3::new(-s * 0.008, 0.0, 0.0), Vec3::X * -s, 0.0035);
        }
        // A row of screws along the wall's panel joint above the console.
        for k in 0..28 {
            let z = -6.20 + k as f32 * 0.052;
            m.screw(&SCREW_PAINT, Vec3::new(s * (wall_x(z) - 0.0005), CON_Y + 0.045, z), Vec3::X * -s, 0.0022, k as f32);
        }
    }
    // The floor, and the pedal well's front.
    m.patch(&FLOOR_M, 6, 16, true, |u, v| {
        let z = -6.90 + (REAR_Z + 6.90) * v;
        let x = (u * 2.0 - 1.0) * (wall_x(z) + 0.01);
        (Vec3::new(x, FLOOR, z), [x, z], 0.0)
    });
    let w = wall_x(-6.88) + 0.01;
    hp::quad_to(m, &GREY_DK, [Vec3::new(-w, FLOOR - 0.01, -6.88), Vec3::new(w, FLOOR - 0.01, -6.88), Vec3::new(w, 0.47, -6.88), Vec3::new(-w, 0.47, -6.88)], EYE);
}

/// Behind the seat: the bulkhead, and the deck under the back of the canopy.
fn rear(m: &mut Mesh) {
    let deck_y = |x: f32, z: f32| skin_y(z, x) - 0.035;
    m.patch(&GREY, 12, 8, true, |u, v| {
        let x = (u * 2.0 - 1.0) * (wall_x(REAR_Z) + 0.01);
        let top = deck_y(x, REAR_Z);
        let y = FLOOR - 0.02 + (top - FLOOR + 0.02) * v;
        (Vec3::new(x, y, REAR_Z), [x, y], 0.0)
    });
    m.patch(&GREY, 14, 8, true, |u, v| {
        let z = REAR_Z + (-4.16 - REAR_Z) * v;
        let x = (u * 2.0 - 1.0) * (wall_x(z) + 0.012);
        (Vec3::new(x, deck_y(x, z), z), [x, z], 0.0)
    });
    // The canopy actuator's housing and an avionics box on the deck.
    let at = |x: f32, z: f32, h: f32| Vec3::new(x, deck_y(x, z) + h, z);
    m.rbox(&GREY_DK, at(0.0, -4.40, 0.035), Vec3::new(0.08, 0.045, 0.16), 0.02, Quat::IDENTITY);
    m.tube(&CHROME, &[at(0.0, -4.55, 0.05), at(0.0, -4.28, 0.10)], &|_| 0.012, 12, true);
    for s in [-1.0f32, 1.0] {
        m.rbox(&BLK, at(s * 0.22, -4.45, 0.022), Vec3::new(0.07, 0.026, 0.10), 0.006, Quat::IDENTITY);
    }
    // (facing forward, toward the seat)
    let f = Face::new(Vec3::new(-0.20, deck_y(0.0, REAR_Z) - 0.12, REAR_Z - 0.0005), -Vec3::X, Vec3::Y);
    rect(m, &legend_mat(style::RED_PLACARD, sid("DANGER"), GREY.col), f.o, f.ax, f.ay, 0.035, 0.012);
}

// ---------------------------------------------------------------- instrument panel

/// The panel, leaning back 15 degrees.
fn main_face() -> Face {
    let t = 15f32.to_radians();
    Face::new(Vec3::new(0.0, 0.60, -6.19), Vec3::X, Vec3::new(0.0, t.cos(), -t.sin()))
}
/// The lower panel between the knees: it hangs from the panel's foot, leaning back further.
fn pedestal_face() -> Face {
    let t = 40f32.to_radians();
    let ay = Vec3::new(0.0, t.cos(), -t.sin());
    Face::new(main_face().at(0.0, -0.19) - ay * 0.105, Vec3::X, ay)
}
/// A face at (u, v) on f, turned about its up axis to look toward the eye by `share`.
fn toward_eye(f: &Face, u: f32, v: f32, share: f32) -> Face {
    let o = f.at(u, v);
    let n = f.n().lerp((EYE - o).normalize(), share).normalize();
    let ax = f.ay.cross(n).normalize();
    Face::new(o, ax, n.cross(ax))
}

/// A multifunction display: a square screen `s` across (half) in a black
/// bezel with a chamfered edge, `n` square keys along each side, a knob with a
/// white pointer cap in its top corners, its case `depth` deep behind.
fn mfd(m: &mut Mesh, f: &Face, id: f32, s: f32, n: usize, depth: f32, seed: f32) {
    let h = s + 0.024;
    m.slab(&BEZEL, &hp::rrect(h, h, 0.008), &[hp::ccw(hp::rrect(s + 0.003, s + 0.003, 0.003))], f.at_h(0.0, 0.0, 0.010), f.ax, f.ay, depth);
    // A thin raised lip round the glass, the screen a little behind it.
    m.slab(&BLK, &hp::rrect(s + 0.004, s + 0.004, 0.003), &[hp::ccw(hp::rrect(s + 0.0005, s + 0.0005, 0.002))], f.at_h(0.0, 0.0, 0.0115), f.ax, f.ay, 0.002);
    screen_quad(m, &mt(mat::DISPLAY, 0.0, 0.0, 0.0).x(id), f.at_h(0.0, 0.0, 0.0065), f.ax, f.ay, s, s);
    let g = f.sub(0.0, 0.0, 0.010);
    let e = h - 0.0115;
    let pitch = (2.0 * s - 0.012) / n as f32;
    for k in 0..n {
        let t = (k as f32 - (n as f32 - 1.0) * 0.5) * pitch;
        for (u, v) in [(t, e), (t, -e), (-e, t), (e, t)] {
            m.rbox(&KEY, g.at_h(u, v, 0.0021), Vec3::new(0.0052, 0.0052, 0.0021), 0.0011, g.rot());
        }
    }
    // The corner knobs (brightness and contrast), with their pointer caps.
    for du in [-1.0f32, 1.0] {
        let c = g.at(du * (h - 0.0095), h - 0.0095);
        m.lathe(&hp::KNOB, c, g.n(), &[[0.0060, 0.0], [0.0060, 0.0015], [0.0050, 0.0022], [0.0050, 0.0085], [0.0045, 0.0092], [0.0, 0.0094]], 16, false);
        m.disc(&KNOB_CAP, c + g.n() * 0.00945, g.n(), g.ay, 0.0034, 14);
        let rot = g.rot() * Quat::from_rotation_z((hash(seed + du) - 0.5) * 1.6);
        m.rbox(&KNOB_CAP, c + g.n() * 0.0080 + rot * Vec3::new(0.0, 0.0035, 0.0), Vec3::new(0.0007, 0.0018, 0.0016), 0.0003, rot);
    }
    for (du, dv) in [(-1.0f32, -1.0f32), (1.0, -1.0)] {
        m.screw(&SCREW_BLACK, g.at(du * (h - 0.006), dv * (h - 0.006)), g.n(), 0.0017, seed + du + 2.0 * dv);
    }
}

/// An up-front display: portrait, 3 x 4 in, in a bezel with a brightness knob.
fn ufd(m: &mut Mesh, f: &Face, id: f32, seed: f32) {
    let (sx, sy) = (0.0381, 0.0508);
    let (hx, hy) = (sx + 0.010, sy + 0.012);
    m.slab(&BEZEL, &hp::rrect(hx, hy, 0.006), &[hp::ccw(hp::rrect(sx + 0.002, sy + 0.002, 0.002))], f.at_h(0.0, 0.0, 0.010), f.ax, f.ay, 0.030);
    screen_quad(m, &mt(mat::DISPLAY, 0.0, 0.0, 0.0).x(id), f.at_h(0.0, 0.0, 0.006), f.ax, f.ay, sx, sy);
    let g = f.sub(0.0, 0.0, 0.010);
    // three keys under it, the knob at its outer bottom corner
    for k in 0..3 {
        m.rbox(&KEY, g.at_h(-0.016 + k as f32 * 0.016, -hy + 0.0060, 0.0018), Vec3::new(0.0045, 0.0032, 0.0018), 0.0009, g.rot());
    }
    let du = if f.o.x < 0.0 { -1.0 } else { 1.0 };
    let c = g.at(du * (hx - 0.0055), -hy + 0.0060);
    m.lathe(&hp::KNOB, c, g.n(), &[[0.0048, 0.0], [0.0048, 0.0070], [0.0042, 0.0078], [0.0, 0.0080]], 14, false);
    m.disc(&KNOB_CAP, c + g.n() * 0.00805, g.n(), g.ay, 0.0028, 12);
    m.screw(&SCREW_BLACK, g.at(-du * (hx - 0.004), hy - 0.004), g.n(), 0.0015, seed);
}

/// Where the gear handle's slot is on the panel.
const GEAR_U: f32 = -0.372;
const GEAR_V: f32 = -0.040;
/// The displays on the panel: the PMFD's centre (v), the SMFDs' (u, v), the UFDs' (u, v).
const PMFD_V: f32 = -0.068;
const SMFD: (f32, f32) = (0.236, -0.082);
const UFD: (f32, f32) = (0.200, 0.090);

fn main_panel(m: &mut Mesh, f: &Face) {
    // Wide below, where the displays are; its shoulders cut back under the glare shield.
    let outline = vec![
        Vec2::new(0.405, -0.19), Vec2::new(0.405, 0.03), Vec2::new(0.33, 0.11), Vec2::new(0.25, 0.17),
        Vec2::new(-0.25, 0.17), Vec2::new(-0.33, 0.11), Vec2::new(-0.405, 0.03), Vec2::new(-0.405, -0.19),
    ];
    m.slab(&BLK, &hp::wind(outline, false), &[], f.o, f.ax, f.ay, 0.03);
    // The primary display in the middle, a secondary one each side canted toward the pilot.
    mfd(m, &f.sub(0.0, PMFD_V, 0.0), screens::PMFD, 0.0985, 6, 0.012, 1.0);
    // (Standing proud of the panel, so that their inner edges clear it.)
    let proud = f.sub(0.0, 0.0, 0.020);
    mfd(m, &toward_eye(&proud, -SMFD.0, SMFD.1, 0.25), screens::SMFD_L, 0.0775, 5, 0.05, 2.0);
    mfd(m, &toward_eye(&proud, SMFD.0, SMFD.1, 0.25), screens::SMFD_R, 0.0775, 5, 0.05, 3.0);
    // The up-front displays either side of the ICP.
    for (u, id) in [(-UFD.0, screens::UFD_L), (UFD.0, screens::UFD_R)] {
        ufd(m, &toward_eye(&f.sub(0.0, 0.0, 0.006), u, UFD.1, 0.15), id, u);
    }
    // Down the right edge: the master arm switch and the emergency jettison button.
    hp::word(m, f, 0.370, -0.055, 0.0030, "MASTER ARM");
    hp::guarded(m, f, 0.370, -0.085, false);
    hp::word(m, f, 0.370, -0.125, 0.0030, "EMERG JETT");
    hp::light(m, f, 0.370, -0.150, 0.014, 0.010, sid("JETT"), &mt(mat::LAMP, 1.0, 0.55, 0.05).x(lamp::ANNUNC));
    // Down the left edge: the landing gear's lights over the handle's slot,
    // the gear placard, the brake handle's placard under it.
    hp::word(m, f, -0.380, 0.020, 0.0030, "LDG GEAR");
    for (i, s) in ["NOSE", "LEFT", "RIGHT"].iter().enumerate() {
        hp::light(m, f, -0.397 + i as f32 * 0.017, 0.003, 0.0072, 0.0058, sid(s), &GREEN_LENS);
    }
    m.rbox(&mt(mat::BLACK, 0.004, 0.004, 0.004), f.at_h(GEAR_U, GEAR_V, 0.0), Vec3::new(0.0055, 0.034, 0.002), 0.002, f.rot());
    hp::word(m, f, GEAR_U + 0.018, GEAR_V + 0.026, 0.0028, "UP");
    hp::word(m, f, GEAR_U + 0.018, GEAR_V - 0.030, 0.0028, "DN");
    hp::word(m, f, GEAR_U, GEAR_V - 0.122, 0.0028, "PARK BRAKE");
    // Panel screws along its edges.
    for k in 0..9 {
        let v = -0.18 + k as f32 * 0.025;
        for s in [-1.0f32, 1.0] {
            m.screw(&SCREW_BLACK, f.at_h(s * 0.398, v, 0.0), f.n(), 0.0016, k as f32 + s);
        }
    }
}

/// The lower panel between the knees: the third SMFD.
fn pedestal(m: &mut Mesh) {
    let f = pedestal_face();
    m.slab(&BLK, &hp::rrect(0.112, 0.112, 0.008), &[], f.o, f.ax, f.ay, 0.06);
    mfd(m, &f.sub(0.0, 0.0, 0.0), screens::SMFD_C, 0.0775, 5, 0.012, 4.0);
    // Its foot down to the floor.
    let foot = f.at_h(0.0, -0.11, -0.03);
    m.rbox(&GREY_DK, Vec3::new(0.0, (foot.y + FLOOR) * 0.5, foot.z - 0.03), Vec3::new(0.085, (foot.y - FLOOR) * 0.5 + 0.01, 0.03), 0.008, Quat::IDENTITY);
}

/// The glare shield over the panel, running forward under the canopy to its nose.
fn hood(m: &mut Mesh) {
    // Its rear edge seen from the seat: a flat top over the HUD and the
    // up-front displays, the shoulders coming down outside the side displays.
    let rear: Vec<Vec3> = hp::catmull(&[
        Vec3::new(-0.425, 0.46, -6.10), Vec3::new(-0.430, 0.58, -6.105), Vec3::new(-0.415, 0.66, -6.115), Vec3::new(-0.33, 0.735, -6.14),
        Vec3::new(-0.21, 0.790, -6.165), Vec3::new(0.0, 0.798, -6.175), Vec3::new(0.21, 0.790, -6.165), Vec3::new(0.33, 0.735, -6.14),
        Vec3::new(0.415, 0.66, -6.115), Vec3::new(0.430, 0.58, -6.105), Vec3::new(0.425, 0.46, -6.10),
    ], 5);
    let nz = 14;
    let front_z = -7.06;
    let rows: Vec<Vec<SP>> = (0..=nz).map(|i| {
        let t = i as f32 / nz as f32;
        rear.iter().map(|p| {
            let z = p.z + (front_z - p.z) * t;
            // Forward, it narrows with the canopy and drops to the sill.
            let x = p.x * ((canopy_at(z)[1] - 0.035) / 0.43).min(1.0);
            let e = t * t * (3.0 - 2.0 * t);
            let lim = glass_y(z, x) - 0.02;
            let y0 = p.y.min(lim);
            let foot = (sill_y(z) + 0.025).min(y0);
            (Vec3::new(x, (y0 + (foot - y0) * e * 0.85).min(lim), z), [p.x, z], 0.0)
        }).collect()
    }).collect();
    m.grid(&GLARE.pat(pat::PIT), &rows, false, true);
    // Its underside back from the lip, and the rolled lip itself (edged in a
    // dark blue fabric binding, as on the museum aircraft).
    let under: Vec<Vec<SP>> = (0..=3).map(|i| {
        let t = i as f32 / 3.0 * 0.09;
        rear.iter().map(|p| (Vec3::new(p.x * 0.985, p.y - 0.016, p.z - t), [p.x, t], 0.0)).collect()
    }).collect();
    m.grid(&GLARE, &under, false, false);
    let lip: Vec<Vec3> = rear.iter().map(|p| *p + Vec3::new(0.0, -0.007, 0.004)).collect();
    m.tube(&mt(mat::FABRIC, 0.020, 0.024, 0.060), &lip, &|_| 0.0095, 12, true);
}

/// The combiner's foot (f22.py has nothing here: plane.wgsl `F22_HUD` finds the glass by this box).
const HUD_BASE: Vec3 = Vec3::new(0.0, 0.872, -6.162);

/// The HUD on top of the glare shield: a low, wide body, the combiner's frame and the bar at its foot.
fn hud(m: &mut Mesh) {
    // (its underside clear of the ICP below it)
    m.rbox(&BLK, Vec3::new(0.0, 0.818, -6.275), Vec3::new(0.125, 0.040, 0.125), 0.012, Quat::from_rotation_x(0.05));
    // Its rear face, sloping, with the camera window and the photocell.
    let rf = Face::new(Vec3::new(0.0, 0.828, -6.142), Vec3::X, Vec3::new(0.0, 1.0, 0.25));
    m.rbox(&BEZEL, rf.o, Vec3::new(0.118, 0.026, 0.006), 0.004, rf.rot());
    let g = rf.sub(0.0, 0.0, 0.006);
    m.lathe(&mt(mat::GLASS, 0.05, 0.06, 0.07), g.at(0.050, 0.004), g.n(), &[[0.0060, 0.0], [0.0060, 0.001], [0.0, 0.0012]], 14, false);
    m.disc(&BLK, g.at_h(-0.060, 0.004, 0.0005), g.n(), g.ay, 0.0030, 10);
    for s in [-1.0f32, 1.0] {
        m.screw(&SCREW_BLACK, g.at(s * 0.108, -0.016), g.n(), 0.0016, s);
    }
    let up = Vec3::new(0.0, 1.0, 0.30).normalize();
    let tilt = Quat::from_rotation_arc(Vec3::Y, up);
    for s in [-1.0f32, 1.0] {
        m.rbox(&COMBINER_FRAME, HUD_BASE + Vec3::X * (s * 0.118) + up * 0.062, Vec3::new(0.004, 0.068, 0.010), 0.002, tilt);
    }
    m.rbox(&COMBINER_FRAME, HUD_BASE + Vec3::new(0.0, -0.006, -0.012), Vec3::new(0.124, 0.007, 0.012), 0.004, Quat::IDENTITY);
}

/// The combiner glass, wide and leaning aft at the top (drawn in the glass
/// pass; pit18.wgsl `hud22` draws the symbology on it).
fn combiner(m: &mut Mesh) {
    let mut pts = vec![(-0.112, 0.0), (0.112, 0.0), (0.114, 0.12)];
    // its rounded top
    for k in 0..=8 {
        let a = k as f32 / 8.0 * std::f32::consts::PI;
        pts.push((0.114 * a.cos(), 0.12 + 0.062 * a.sin()));
    }
    pts.push((-0.114, 0.12));
    let up = Vec3::new(0.0, 1.0, 0.30).normalize();
    let ring: Vec<Vec3> = pts.iter().map(|&(x, y)| HUD_BASE + Vec3::X * x + up * y).collect();
    let c = ring.iter().fold(Vec3::ZERO, |a, p| a + *p) / ring.len() as f32;
    m.fan(&mt(mat::GLASS, 0.1, 0.1, 0.1), c, &ring, Vec3::X.cross(up));
}

// ---------------------------------------------------------------- the ICP

/// The ICP's face: under the HUD, standing out from the panel toward the
/// pilot and tipped up to face him.
fn icp_face() -> Face {
    let t = 24f32.to_radians();
    Face::new(Vec3::new(0.0, 0.726, -6.148), Vec3::X, Vec3::new(0.0, t.cos(), -t.sin()))
}
const ICP_HW: f32 = 0.112;
const ICP_HH: f32 = 0.048;
/// Where its keys are on its face: the top row, the keypad's columns and
/// rows, the option select buttons' column, the option windows' column.
const ICP_TOP_V: f32 = 0.034;
const ICP_PAD_U: f32 = -0.086;
const ICP_OSB_U: f32 = 0.004;

/// The ICP's box, its face and the fixed keys (the clickable ones are pieces: `icp_keys`).
fn icp_body(m: &mut Mesh) {
    let f = icp_face();
    // The box back to the panel under the HUD, its face, the red lights either side.
    let back = f.o + Vec3::new(0.0, 0.004, -0.070);
    m.rbox(&BLK, (f.o + back) * 0.5 - f.n() * 0.004, Vec3::new(ICP_HW - 0.004, ICP_HH - 0.004, 0.040), 0.006, f.rot());
    m.slab(&BEZEL, &hp::rrect(ICP_HW, ICP_HH, 0.006), &[], f.at_h(0.0, 0.0, 0.004), f.ax, f.ay, 0.008);
    let g = f.sub(0.0, 0.0, 0.004);
    for (du, dv) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        m.screw(&SCREW_BLACK, g.at(du * (ICP_HW - 0.005), dv * (ICP_HH - 0.005)), g.n(), 0.0015, du + 3.0 * dv);
    }
    let key = |m: &mut Mesh, u: f32, v: f32, hw: f32, hh: f32, s: &str| {
        m.rbox(&KEY, g.at_h(u, v, 0.0030), Vec3::new(hw, hh, 0.0030), 0.0012, g.rot());
        rect(m, &legend_mat(11, if s.is_empty() { 0 } else { sid(s) }, KEY.col), g.at_h(u, v, 0.00605), g.ax, g.ay, hw * 0.86, hh * 0.80);
    };
    // The top row: the tall mark key at the left end, then the function keys
    // (their legends estimates after published simulations; the museum's keys are blank).
    key(m, -0.100, 0.022, 0.0058, 0.0145, "MARK");
    for (k, s) in ["COM1", "COM2", "NAV", "STPT", "IFF", "ALT", "HUD", "OTHR"].iter().enumerate() {
        key(m, -0.080 + k as f32 * 0.0192, ICP_TOP_V, 0.0074, 0.0062, s);
    }
    // (the tenth key, A/P, is a piece)
    // The scratchpad window over the keypad.
    m.rbox(&BLK, g.at_h(-0.054, 0.0145, 0.0006), Vec3::new(0.038, 0.0060, 0.0010), 0.0010, g.rot());
    screen_quad(m, &mt(mat::DISPLAY, 0.0, 0.0, 0.0).x(screens::ICP_SCR), g.at_h(-0.054, 0.0145, 0.0017), g.ax, g.ay, 0.036, 0.0050);
    // The keypad.
    let pad = [["1", "2", "3"], ["4", "5", "6"], ["7", "8", "9"], ["CLR", "0", "ENT"]];
    for (r, row) in pad.iter().enumerate() {
        for (c, s) in row.iter().enumerate() {
            key(m, ICP_PAD_U + 0.0185 * c as f32 + 0.006, 0.0005 - 0.0128 * r as f32, 0.0070, 0.0054, s);
        }
    }
    // The five option windows (one screen behind a mask with five slots).
    let ow = g.sub(0.054, -0.006, 0.0);
    m.rbox(&BLK, ow.at_h(0.0, 0.0, 0.0006), Vec3::new(0.040, 0.034, 0.0010), 0.0010, ow.rot());
    screen_quad(m, &mt(mat::DISPLAY, 0.0, 0.0, 0.0).x(screens::ICP_OPT), ow.at_h(0.0, 0.0, 0.0017), ow.ax, ow.ay, 0.038, 0.032);
    for k in 0..4 {
        m.rbox(&BEZEL, ow.at_h(0.0, 0.0256 - k as f32 * 0.0128 - 0.0064, 0.0022), Vec3::new(0.0385, 0.0011, 0.0008), 0.0004, ow.rot());
    }
    // The two upper keys at its right edge: decorative here (sequence up/down).
    key(m, 0.103, 0.022, 0.0050, 0.0060, "UP");
    key(m, 0.103, 0.007, 0.0050, 0.0060, "DN");
    // The red warning lights either side of it, two lamps to a housing.
    for (s, words) in [(-1.0f32, ["WARN", "CAUT"]), (1.0, ["FIRE", "APU"])] {
        let c = f.at_h(s * (ICP_HW + 0.036), 0.046, 0.0);
        let lf = Face::new(c, Vec3::X, f.ay);
        m.rbox(&mt(mat::SATIN, 0.16, 0.16, 0.17), lf.at_h(0.0, 0.0, -0.004), Vec3::new(0.030, 0.014, 0.010), 0.004, lf.rot());
        for (k, w) in words.iter().enumerate() {
            // a red lens with its one-word legend (dark until lit)
            let g = lf.sub(-0.014 + k as f32 * 0.028, 0.0, 0.006);
            m.rbox(&BEZEL, g.at_h(0.0, 0.0, 0.003), Vec3::new(0.013, 0.0115, 0.003), 0.0012, g.rot());
            m.rbox(&RED_LENS, g.at_h(0.0, 0.0, 0.0062), Vec3::new(0.011, 0.0095, 0.0006), 0.0004, g.rot());
            rect(m, &legend_mat(11, sid(w), Vec3::new(0.03, 0.02, 0.02)), g.at_h(0.0, 0.0, 0.0070), g.ax, g.ay, 0.010, 0.0060);
        }
    }
}

/// The ICP's clickable keys: A/P at the end of the top row; the option select
/// buttons beside the autopilot page's lines (altitude hold, heading, NAV);
/// the rocker at its right edge for the altitude.
fn icp_keys(b: &mut Builder) {
    let g = icp_face().sub(0.0, 0.0, 0.004);
    let add = |b: &mut Builder, name: &'static str, mesh: Mesh, at: Vec3, h: Hotspot| {
        let k = b.add(name, G_ENGINE, mesh, Anim::Fixed, at, Vec3::X, None);
        b.pieces[k].hotspot = Some(h);
    };
    // A/P: the last key of the top row.
    let ap = g.at_h(0.076, ICP_TOP_V, 0.0);
    let mut m = Mesh::default();
    m.rbox(&KEY, ap + g.n() * 0.0030, Vec3::new(0.0074, 0.0062, 0.0030), 0.0012, g.rot());
    rect(&mut m, &legend_mat(11, sid("A/P"), KEY.col), ap + g.n() * 0.00605, g.ax, g.ay, 0.0064, 0.0050);
    add(b, "icp a/p key", m, ap, Hotspot::click(g.n() * 0.006, 0.0072, "ap"));
    // The option select buttons: round, white, down the middle of the face.
    for (k, id) in ["ap", "ap_alt", "ap_hdg", "ap_nav", ""].into_iter().enumerate() {
        let c = g.at(ICP_OSB_U, 0.0196 - k as f32 * 0.0128);
        let mut m = Mesh::default();
        m.lathe(&KEY, c, g.n(), &[[0.0050, 0.0], [0.0050, 0.0030], [0.0042, 0.0042], [0.0, 0.0046]], 16, false);
        if id.is_empty() {
            // (the fifth line has nothing to select here)
            b.add("icp option select", G_ENGINE, m, Anim::Fixed, c, Vec3::X, None);
            continue;
        }
        let name: &'static str = ["icp option 1", "icp option 2", "icp option 3", "icp option 4"][k];
        add(b, name, m, c, Hotspot::click(g.n() * 0.0045, 0.0056, id));
    }
    // The rocker at the right edge, under the up / down keys: a wide key that tips.
    let rk = g.at(0.103, -0.026);
    let mut m = Mesh::default();
    m.rbox(&KEY, rk + g.n() * 0.0030, Vec3::new(0.0050, 0.0140, 0.0030), 0.0016, g.rot());
    for s in [-1.0f32, 1.0] {
        m.rbox(&BEZEL, rk + g.n() * 0.0061 + g.ay * (s * 0.0085), Vec3::new(0.0030, 0.0008, 0.0003), 0.0002, g.rot());
    }
    add(b, "icp rocker", m, rk, Hotspot::wheel(g.n() * 0.006, 0.0085, "ap_alt_up", "ap_alt_down"));
}

// ---------------------------------------------------------------- side consoles

fn consoles(m: &mut Mesh, b: &mut Builder) {
    let xo = |z: f32| wall_x(z) + 0.004;
    for s in [-1.0f32, 1.0] {
        // Inner side down to the floor, the front facing the pedals, the back.
        hp::quad_to(m, &GREY, [Vec3::new(s * CON_X, FLOOR - 0.01, CON_Z1), Vec3::new(s * CON_X, FLOOR - 0.01, CON_Z0), Vec3::new(s * CON_X, CON_Y, CON_Z0), Vec3::new(s * CON_X, CON_Y, CON_Z1)], Vec3::new(0.0, 0.3, -5.5));
        for (z, toward) in [(CON_Z0, -7.0), (CON_Z1, -4.0)] {
            hp::quad_to(m, &GREY, [Vec3::new(s * CON_X, FLOOR - 0.01, z), Vec3::new(s * xo(z), FLOOR - 0.01, z), Vec3::new(s * xo(z), CON_Y, z), Vec3::new(s * CON_X, CON_Y, z)], Vec3::new(0.0, 0.3, toward));
        }
        // The top: a grey tray the panels sit in, its rounded inner edge.
        m.patch(&GREY, 2, 16, s > 0.0, |u, v| {
            let z = CON_Z0 + (CON_Z1 - CON_Z0) * v;
            let x = s * (CON_X + (xo(z) - CON_X) * u);
            (Vec3::new(x, CON_Y, z), [x, z], 0.0)
        });
        m.tube(&GREY, &[Vec3::new(s * CON_X, CON_Y - 0.004, CON_Z0), Vec3::new(s * CON_X, CON_Y - 0.004, CON_Z1)], &|_| 0.006, 10, true);
    }
    // Panels, front to back; an empty title is the throttle's or the stick's
    // place, "ENG" the engine start panel (`engine_panel`). The others are
    // stand-ins: their titles are estimates and their switches decorative.
    let left: [(f32, f32, &str); 6] = [(-6.28, -6.08, "FUEL"), (-6.08, -5.84, "ENG"), (-5.84, -5.40, ""), (-5.40, -5.18, "COMM"), (-5.18, -4.94, "FCS"), (-4.94, -4.72, "IFF")];
    let right: [(f32, f32, &str); 6] = [(-6.28, -6.08, "ECS"), (-6.08, -5.88, "INTR LT"), (-5.88, -5.36, ""), (-5.36, -5.14, "SENSOR"), (-5.14, -4.92, "OXY"), (-4.92, -4.72, "DEFOG")];
    // Looking down from the seat: u is x, v forward.
    let f = Face::new(Vec3::new(0.0, CON_Y, 0.0), Vec3::X, -Vec3::Z);
    let mut seed = 150.0;
    for (s, list) in [(-1.0f32, &left[..]), (1.0, &right[..])] {
        for &(z0, z1, title) in list {
            seed += 7.0;
            let out = wall_x(z0).min(wall_x(z1)) - 0.002;
            let (ua, ub) = if s < 0.0 { (-out, -CON_X - 0.003) } else { (CON_X + 0.003, out) };
            let (va, vb) = (-z1, -z0);
            if title.is_empty() && s < 0.0 {
                // The throttle quadrant, a narrow panel each side of it.
                hp::plate(m, &f, ua, va, THR_X[0] - 0.030, vb, seed);
                hp::plate(m, &f, THR_X[1] + 0.030, va, ub, vb, seed + 1.0);
                hotas::quadrant(m, z0, z1);
                continue;
            }
            hp::plate(m, &f, ua, va, ub, vb, seed);
            if title == "ENG" {
                engine_panel(m, b, &f, ua, va, ub, vb);
            } else if !title.is_empty() {
                hp::populate(m, &f, ua + 0.004, va + 0.004, ub - 0.004, vb - 0.004, seed, Some(title));
            }
        }
    }
    hotas::stick_housing(m);
    // The canopy switch on the right sill, forward (the museum aircraft's
    // placard: CANOPY SWITCH, UP / HOLD / DOWN).
    let z = -5.62;
    let wf = Face::new(Vec3::new(wall_x(z) - 0.001, CON_Y + 0.085, z), Vec3::Z, Vec3::Y);
    hp::word(m, &wf, 0.0, 0.014, 0.0040, "CANOPY");
    for (k, w) in ["UP", "HOLD", "DN"].iter().enumerate() {
        hp::word(m, &wf, 0.020, 0.002 - k as f32 * 0.013, 0.0028, w);
    }
    m.rbox(&BLK, wf.at_h(0.0, -0.012, 0.004), Vec3::new(0.012, 0.018, 0.004), 0.003, wf.rot());
    let mut canopy = Mesh::default();
    let cf = wf.sub(0.0, -0.012, 0.008);
    // A paddle-shaped lever (three positions).
    canopy.lathe(&CHROME, cf.o, cf.n(), &[[0.0050, 0.0], [0.0050, 0.0018], [0.0036, 0.0022], [0.0, 0.0024]], 10, false);
    canopy.rbox(&hp::KNOB, cf.at_h(0.0, 0.0, 0.010), Vec3::new(0.0042, 0.0022, 0.0085), 0.0015, cf.rot());
    let piece = b.add("canopy switch", G_ENGINE, canopy, Anim::hinge(Drive::new(Input::Canopy, 0.60).offset(-0.30)), cf.o, wf.ax, None);
    b.pieces[piece].hotspot = Some(Hotspot::click(cf.n() * 0.017, 0.010, "canopy"));
    // The canopy jettison handle on the left sill: yellow and black, decorative.
    let z = -5.80;
    let jf = Face::new(Vec3::new(-(wall_x(z) - 0.001), CON_Y + 0.090, z), -Vec3::Z, Vec3::Y);
    hp::word(m, &jf, 0.0, 0.030, 0.0036, "CANOPY JETT");
    m.rbox(&BLK, jf.at_h(0.0, 0.0, 0.004), Vec3::new(0.022, 0.012, 0.004), 0.003, jf.rot());
    m.tube(&STEEL, &[jf.at_h(0.0, 0.0, 0.006), jf.at_h(0.0, 0.0, 0.020)], &|_| 0.0035, 8, false);
    m.tube(&hp::stripes(0.010, true), &[jf.at_h(-0.020, 0.0, 0.022), jf.at_h(0.020, 0.0, 0.022)], &|_| 0.0055, 12, true);
}

/// The engine start panel at the front of the left console: battery and APU
/// switches, an engine master switch per engine (each the simulator's L or R
/// fuel control) and the engine start button between them. (The real panel's
/// layout is not public: an estimate.)
fn engine_panel(m: &mut Mesh, b: &mut Builder, f: &Face, u0: f32, v0: f32, u1: f32, v1: f32) {
    let g = f.sub(0.0, 0.0, 0.0043);
    hp::word(m, &g, (u0 + u1) * 0.5, v1 - 0.009, 0.0042, "ENG START");
    let col = |k: f32| u0 + 0.030 + k * 0.042;
    let (r1, r2) = (v1 - 0.058, v0 + 0.050);
    // Lever-lock toggles that tip fore (on) and aft, each a piece.
    let mut toggle = |b: &mut Builder, name: &'static str, u: f32, v: f32, input: Option<Input>, label: &str, id: Option<&'static str>| {
        hp::word(m, &g, u, v + 0.021, 0.0030, label);
        hp::word(m, &g, u, v - 0.019, 0.0024, "OFF");
        m.lathe(&CHROME, g.at(u, v), g.n(), &[[0.0060, 0.0], [0.0060, 0.0018], [0.0045, 0.0024], [0.0, 0.0026]], 12, false);
        let piv = g.at(u, v);
        let mut t = Mesh::default();
        t.tube(&CHROME, &[piv + g.n() * 0.002, piv + g.n() * 0.016], &|s| 0.0018 + 0.0006 * s, 10, true);
        t.dome(&CHROME, piv + g.n() * 0.016, g.n(), 0.0026, 0.0020, 10, 0.0);
        // (off: tipped aft, toward the pilot; on: forward)
        let anim = match input { Some(i) => Anim::hinge(Drive::new(i, -0.70).offset(0.35)), None => Anim::hinge(Drive::NONE.offset(0.35)) };
        let k = b.add(name, G_ENGINE, t, anim, piv, Vec3::X, None);
        if let Some(id) = id {
            b.pieces[k].hotspot = Some(Hotspot::click(g.n() * 0.0165, 0.0068, id));
        }
    };
    toggle(b, "battery switch", col(0.0), r1, Some(Input::Master), "BATT", Some("master"));
    toggle(b, "apu switch", col(1.0), r1, None, "APU", None);
    toggle(b, "left engine switch", col(0.0), r2, Some(Input::FuelControl(0)), "L ENG", Some("fuel_control_l"));
    toggle(b, "right engine switch", col(1.0), r2, Some(Input::FuelControl(1)), "R ENG", Some("fuel_control_r"));
    // The start button: a guarded, momentary push button (held to start).
    let c = g.at(col(2.4), (r1 + r2) * 0.5);
    hp::word(m, &g, col(2.4), (r1 + r2) * 0.5 + 0.022, 0.0030, "START");
    m.rbox(&BEZEL, c + g.n() * 0.003, Vec3::new(0.011, 0.011, 0.003), 0.002, g.rot());
    let mut sb = Mesh::default();
    sb.lathe(&mt(mat::PLASTIC, 0.10, 0.10, 0.10), c + g.n() * 0.006, g.n(), &[[0.0072, 0.0], [0.0072, 0.0040], [0.0062, 0.0052], [0.0, 0.0055]], 18, false);
    rect(&mut sb, &legend_mat(style::KEY, sid("START"), Vec3::splat(0.10)), c + g.n() * 0.0116, g.ax, g.ay, 0.0055, 0.0025);
    let k = b.add("start button", G_ENGINE, sb, Anim::Fixed, c, Vec3::X, None);
    b.pieces[k].hotspot = Some(Hotspot::hold(g.n() * 0.0115, 0.0085, "starter"));
}

// ---------------------------------------------------------------- what moves

fn controls(b: &mut Builder, f: &Face) {
    hotas::stick(b);
    hotas::throttles(b);
    icp_keys(b);

    // The landing gear handle: a wheel-shaped knob (red light inside) on an arm moving up and down its slot.
    let w = f.sub(GEAR_U, GEAR_V, 0.0);
    let mut gh = Mesh::default();
    let arm_top = w.at_h(0.0, 0.0, 0.052);
    gh.tube(&STEEL, &[w.at_h(0.0, 0.0, -0.01), arm_top], &|t| 0.0048 - 0.0008 * t, 12, false);
    let c = arm_top + w.n() * 0.004;
    // The wheel: a white tyre with tread grooves round it, a red lens in its hub.
    let white = mt(mat::PLASTIC, 0.75, 0.74, 0.70);
    let prof: Vec<[f32; 2]> = {
        let mut p = vec![[0.0, 0.0], [0.016, 0.0], [0.0185, 0.0025]];
        for k in 0..6 {
            let y = 0.004 + k as f32 * 0.003;
            p.push([0.0192, y]);
            p.push([0.0180, y + 0.0012]);
        }
        p.extend([[0.0192, 0.0220], [0.016, 0.0245], [0.0, 0.0245]]);
        p
    };
    gh.lathe(&white, c - w.ax * 0.0122, w.ax, &prof, 26, false);
    gh.lathe(&RED_LENS, c - w.ax * 0.0128, w.ax, &[[0.0, 0.0], [0.0085, 0.0], [0.0085, 0.0256], [0.0, 0.0256]], 16, false);
    let piece = b.add("gear handle", G_ENGINE, gh, Anim::slide(Drive::new(Input::GearHandle, -0.028), w.ay), w.o, Vec3::X, None);
    b.pieces[piece].hotspot = Some(Hotspot::click(c - w.o, 0.021, "gear"));

    // The emergency and parking brake handle under it: a T handle pulled out to set.
    let pb = f.sub(GEAR_U, GEAR_V - 0.100, 0.0);
    let mut ph = Mesh::default();
    ph.tube(&STEEL, &[pb.at_h(0.0, 0.0, -0.004), pb.at_h(0.0, 0.0, 0.022)], &|_| 0.004, 10, false);
    ph.tube(&mt(mat::PLASTIC, 0.08, 0.08, 0.085), &[pb.at_h(-0.020, 0.0, 0.026), pb.at_h(0.020, 0.0, 0.026)], &|t| 0.0058 - 0.0008 * (t * TAU).cos().abs(), 12, true);
    let piece = b.add("parking brake handle", G_ENGINE, ph, Anim::slide(Drive::new(Input::ParkingBrake, 0.03), pb.n()), pb.o, Vec3::X, None);
    b.pieces[piece].hotspot = Some(Hotspot::click(pb.n() * 0.026, 0.015, "parking_brake"));

    seat::pedals(b);
    let _ = (STICK, SRP, FRAC_PI_2);
}

/// Looking down or behind from the seat, the view is mostly of the cockpit.
pub fn sees_inside(eye: Vec3, d: Vec3) -> bool {
    let h = Vec2::new(d.x, d.z);
    let hl = h.length().max(1e-4);
    if d.z > 0.0 && d.x.abs() < 0.35 * hl && d.y < 0.2 {
        return true; // the headbox
    }
    // How far out the cockpit's edge is that way, and how far below the eye
    // (the glare shield ahead, the low sills to the sides).
    let fwd = (-d.z / hl).max(0.0);
    let side = (d.x / hl).abs();
    let reach = 1.0 / ((fwd / 0.66).powi(2) + (side / 0.45).powi(2)).sqrt().max(1e-3);
    let drop = eye.y - (0.80 * fwd + 0.55 * (1.0 - fwd)).max(0.53);
    d.y / hl < -drop / reach
}
