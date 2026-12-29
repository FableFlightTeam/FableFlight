//! The cockpit under the bubble, laid out as in a Régent: the footwell
//! running forward under the panel to the rudder pedals at the firewall;
//! the anthracite panel under a padded black glareshield (flight
//! instruments on the left, the radio stack in the middle, engine gauges,
//! clock and breakers to the right); the centre console under it with the
//! throttle and mixture levers, the fuel selector and the parking brake;
//! the trim wheel and the handbrake-style flap lever on the tunnel between
//! the front seats; a stick each; contoured seats in velour and leatherette
//! with their belts, the rear bench and the baggage space behind it; vinyl
//! side panels with armrests, map pockets and air vents; and the canopy: one
//! blown perspex windscreen and side windows with a painted roof and apron,
//! which slides forward whole over the cowl; behind it the fixed cabin roof
//! with the rear windows let into it.
use crate::aircraft::Hotspot;
use super::*;
use crate::aircraft::c172::cabin::{gauge, rect, strap};
use glam::{Mat3, Mat4, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const PANEL_Z: f32 = -1.08;
pub const FLOOR_Y: f32 = -0.52;
/// Where the sliding canopy ends and the fixed cabin begins, just behind the
/// front seats (from side views of G-PAYD and F-GNNE, ±4 cm).
pub const SPLIT_Z: f32 = -0.20;
/// Where the canopy's handle hangs from its roof, over the front seats.
const HANDLE_Z: f32 = -0.372;
/// The footwell's front wall, just aft of the firewall.
const TOE_Z: f32 = FIREWALL_Z + 0.05;

/// The Robin's panel and console: a medium grey, the instruments black in it.
const PANEL_COL: Mat = mt(mat::PLASTIC, 0.105, 0.11, 0.12);
const TRIM: Mat = mt(mat::PLASTIC, 0.30, 0.295, 0.28);
/// Dark leatherette: seat bolsters, armrests, the sill pads.
const VINYL: Mat = mt(mat::PLASTIC, 0.038, 0.039, 0.043);
/// Blue-grey velour seat inserts.
const CLOTH: Mat = mt(mat::FABRIC, 0.060, 0.075, 0.110);
const CARPET: Mat = mt(mat::FABRIC, 0.048, 0.050, 0.056);
const STRAP: Mat = mt(mat::FABRIC, 0.040, 0.045, 0.055);
const KNOB: Mat = mt(mat::PLASTIC, 0.02, 0.02, 0.022);
const RED: Mat = mt(mat::PLASTIC, 0.38, 0.025, 0.02);
/// The canopy's tubular bows inside, grey.
const FRAME: Mat = mt(mat::SATIN, 0.16, 0.165, 0.175);
/// The headliner: pale perforated vinyl.
const LINER: Mat = mt(mat::FABRIC, 0.42, 0.41, 0.385);
const FACE: Mat = mt(mat::GAUGE, 0.02, 0.02, 0.02);

pub fn build(b: &mut Builder) {
    let mut m = Mesh::default();
    lining(&mut m);
    panel(&mut m, b);
    console(&mut m, b);
    seats(&mut m);
    extras(&mut m);
    side_panels(&mut m);
    b.fixed("cabin", G_FUSE, m);
    controls(b);
    gauge_knobs(b);
    canopy(b);
}

// ---------------------------------------------------------------- helpers

/// A bar whose section `prof` (a closed outline, counter-clockwise in
/// (a, b)) is swept along `path`, with a along `ax[k]` and b along `bx[k]`
/// at each point; flat-shaded faces.
fn sweep(m: &mut Mesh, mat: &Mat, path: &[Vec3], ax: &[Vec3], bx: &[Vec3], prof: &[Vec2]) {
    let np = prof.len();
    for e in 0..np {
        let (p0, p1) = (prof[e], prof[(e + 1) % np]);
        let d = p1 - p0;
        let n2 = Vec2::new(d.y, -d.x).normalize();
        let base = m.v.len() as u32;
        let mut s = 0.0;
        for k in 0..path.len() {
            if k > 0 {
                s += (path[k] - path[k - 1]).length();
            }
            let n = ax[k] * n2.x + bx[k] * n2.y;
            for (j, p) in [p0, p1].iter().enumerate() {
                m.push(path[k] + ax[k] * p.x + bx[k] * p.y, n, [j as f32 * d.length(), s], mat, 0.0);
            }
        }
        for k in 0..path.len() as u32 - 1 {
            let a = base + k * 2;
            m.i.extend([a, a + 2, a + 1, a + 1, a + 2, a + 3]);
        }
    }
}

/// A rectangle (a from a0 to a1, b from 0 to depth), counter-clockwise.
fn rect_prof(a0: f32, a1: f32, depth: f32) -> [Vec2; 4] {
    [Vec2::new(a0, 0.0), Vec2::new(a1, 0.0), Vec2::new(a1, depth), Vec2::new(a0, depth)]
}

/// A small printed label.
fn label(m: &mut Mesh, c: Vec3, hx: f32, hy: f32, rot: Quat) {
    m.rbox(&mt(mat::PLASTIC, 0.58, 0.58, 0.56).pat(pat::PLACARD), c, Vec3::new(hx, hy, 0.0004), 0.0002, rot);
}

// ---------------------------------------------------------------- shell

/// The sill's point (right side) at station z: where the skin stops under the
/// canopy; ahead of it and behind the cabin, just under the closed skin's top.
pub fn sill(z: f32) -> Vec2 {
    let s = sec(z);
    let y = if (CANOPY[0]..=CANOPY[1]).contains(&z) { SILL_Y } else { s.top - 0.04 };
    sec_pt(&s, fuse_th(z, y))
}

/// Half width inside the walls at station z, height y.
fn inner_x(z: f32, y: f32) -> f32 {
    sec_pt(&sec(z), fuse_th(z, y)).x - 0.02
}

/// The floor: flat under the seats, rising into a heel board toward the firewall.
fn floor_y(z: f32) -> f32 {
    FLOOR_Y + 0.12 * smoothstep(-1.20, TOE_Z, z)
}

fn lining(m: &mut Mesh) {
    // The side walls, from the sill down to the floor.
    let (z0, z1) = (TOE_Z, CANOPY[1] + 0.25);
    let nz = 70;
    let mut side = Mesh::default();
    let rows: Vec<Vec<SP>> = (0..=nz)
        .map(|i| {
            let z = z0 + (z1 - z0) * i as f32 / nz as f32;
            let top = sill(z).y - 0.01;
            let bot = floor_y(z) - 0.01;
            (0..=14)
                .map(|k| {
                    let y = top + (bot - top) * k as f32 / 14.0;
                    (Vec3::new(inner_x(z, y), y, z), [z, y], 0.0)
                })
                .collect()
        })
        .collect();
    side.grid(&TRIM.pat(pat::LINING), &rows, false, true);
    // The sill's top: a padded rail from the wall out to the skin's edge.
    let rail: Vec<Vec<SP>> = (0..=nz)
        .map(|i| {
            let z = z0 + (z1 - z0) * i as f32 / nz as f32;
            let s = sill(z);
            // (Under the closed skin ahead and behind, it stops short of it.)
            let edge = if (CANOPY[0]..=CANOPY[1]).contains(&z) { s.x } else { s.x - 0.045 };
            let (a, c) = (inner_x(z, s.y - 0.01).min(edge), edge);
            (0..=4)
                .map(|k| {
                    let t = k as f32 / 4.0;
                    let y = s.y - 0.01 + 0.012 * (t * PI).sin();
                    (Vec3::new(a + (c - a) * t, y, z), [z, t], 0.0)
                })
                .collect()
        })
        .collect();
    side.grid(&VINYL, &rail, false, true);
    // A beading strip along the wall under the sill.
    let bead: Vec<Vec3> = (0..=40).map(|k| { let z = PANEL_Z + 0.02 + (z1 - 0.1 - PANEL_Z) * k as f32 / 40.0; Vec3::new(inner_x(z, -0.085) - 0.002, -0.085, z) }).collect();
    side.tube(&mt(mat::PLASTIC, 0.12, 0.12, 0.12), &bead, &|_| 0.0045, 8, true);
    // Armrests for the front and rear seats, a map pocket under the front one.
    for (za, zb) in [(-0.80f32, -0.14f32), (0.22, 0.86)] {
        let (zc, ix) = ((za + zb) * 0.5, inner_x((za + zb) * 0.5, -0.12));
        side.rbox(&VINYL, Vec3::new(ix - 0.026, -0.115, zc), Vec3::new(0.034, 0.024, (zb - za) * 0.5), 0.018, Quat::IDENTITY);
        for z in [za + 0.04, zb - 0.04] {
            side.screw(&SCREW_BLACK, Vec3::new(ix - 0.026, -0.115 - 0.024, z), Vec3::NEG_Y, 0.003, z);
        }
    }
    let ix = inner_x(-0.60, -0.30);
    side.rbox(&VINYL, Vec3::new(ix - 0.012, -0.32, -0.60), Vec3::new(0.012, 0.075, 0.17), 0.008, Quat::from_rotation_z(-0.05));
    side.tube(&mt(mat::FABRIC, 0.03, 0.03, 0.033), &[Vec3::new(ix - 0.02, -0.245, -0.77), Vec3::new(ix - 0.026, -0.243, -0.60), Vec3::new(ix - 0.02, -0.245, -0.43)], &|_| 0.006, 8, true);
    let l = side.mirror_x();
    m.append(&side);
    m.append(&l);
    // The floor on the centre section, carpeted, with rubber heel mats.
    m.patch(&CARPET.pat(pat::CARPET), 40, 6, false, |a, c| {
        let z = z0 + (z1 - z0) * a;
        let y = floor_y(z);
        let w = inner_x(z, y);
        (Vec3::new((c * 2.0 - 1.0) * w, y, z), [z, c], 0.0)
    });
    for xs in [-0.27f32, 0.27] {
        m.rbox(&RUBBER, Vec3::new(xs, FLOOR_Y + 0.004, -1.03), Vec3::new(0.14, 0.004, 0.15), 0.003, Quat::IDENTITY);
    }
    // The bulkhead behind the baggage space, and the firewall's lining at the front.
    for (z, n, mt_) in [(z1, Vec3::NEG_Z, TRIM.pat(pat::LINING)), (z0, Vec3::Z, mt(mat::SATIN, 0.08, 0.08, 0.085))] {
        let s = sec(z);
        let t0 = fuse_th(z, s.top - 0.03);
        let ring: Vec<Vec3> = (0..=32).map(|k| { let t = t0 + (PI - t0) * k as f32 / 32.0; let p = sec_pt(&s, t); Vec3::new(p.x - 0.02, p.y, z) }).collect();
        let mut ring2 = ring.clone();
        ring2.extend(ring.iter().rev().map(|p| Vec3::new(-p.x, p.y, p.z)));
        m.fan(&mt_, Vec3::new(0.0, (s.mid + FLOOR_Y) * 0.5, z), &ring2, n);
    }
    // The baggage floor behind the rear seat, with a net on the bulkhead.
    let (bz0, by) = (0.80f32, -0.26f32);
    m.patch(&CARPET.pat(pat::CARPET), 6, 6, false, |a, c| {
        let z = bz0 + (z1 - 0.005 - bz0) * a;
        let w = inner_x(z, by);
        (Vec3::new((c * 2.0 - 1.0) * w, by, z), [z, c], 0.0)
    });
    let nz_ = z1 - 0.012;
    for k in 0..4 {
        let y = by + 0.06 + k as f32 * 0.07;
        let w = inner_x(z1, y) - 0.04;
        strap(m, &STRAP.pat(pat::WEBBING), Vec3::new(-w, y, nz_), Vec3::new(w, y, nz_), Vec3::NEG_Z, 0.02, 0.003);
    }
    for k in 0..5 {
        let x = -0.32 + k as f32 * 0.16;
        strap(m, &STRAP.pat(pat::WEBBING), Vec3::new(x, by + 0.02, nz_ - 0.002), Vec3::new(x, by + 0.28, nz_ - 0.002), Vec3::NEG_Z, 0.02, 0.003);
    }
}

// ---------------------------------------------------------------- panel
//
// The layout follows the DR400/180 flight manual's panel key (edition 20,
// April 1992, serials 2062 to 2215, pp. 1.10-1.11; the numbers in brackets
// below are its item numbers) and photographs of club DR400s (see
// docs/cockpit-audits/dr400.md). The manual gives no dimensions: positions
// and sizes are estimates from the drawing and the photographs, scaled from
// the 3 1/8 in instruments (about ±2 cm).

/// The upper instrument panel's top edge, and the raised strip in the middle
/// of the glareshield's lip with the warning lamps (27), the day/night switch
/// (28), the lighting rheostats (29) and the light switches (30).
const MAIN_TOP: f32 = 0.095;
const BAND_TOP: f32 = 0.158;
const BAND_HW: f32 = 0.33;
/// The centre sub-panel under the flight instruments: tachometer, engine and
/// fuel gauges, the carburettor heat and the fuel pump switch (x0, x1, y0, y1).
const SUB: [f32; 4] = [-0.235, 0.048, -0.26, -0.12];
/// The glove boxes (39) either side of it (y0, y1), and the strips under them
/// that stand proud of the panel: the left one with the voltmeter, the
/// magneto switch and the battery and alternator switches, the right one
/// with the placards and the breakers.
const GLOVE: [f32; 2] = [-0.188, -0.126];
const GLOVE_X: [[f32; 2]; 2] = [[-0.47, -0.245], [0.058, 0.40]];
const STRIP: [f32; 2] = [-0.245, -0.188];
const STRIP_D: f32 = 0.035;
/// The two push-pull throttles (40), linked behind the panel: the bezel each
/// rod comes out of, and the rod's direction (aft and down, toward the knob).
pub const THROTTLES: [(Vec2, Vec3); 2] = [(Vec2::new(-0.445, -0.108), Vec3::new(-0.34, -0.42, 0.84)), (Vec2::new(0.040, -0.113), Vec3::new(0.0, -0.45, 0.89))];
/// How far a throttle's knob stands off its bezel at idle, and how far it
/// goes in at full power (estimates).
const THR_OUT: f32 = 0.12;
const THR_TRAVEL: f32 = 0.075;

/// The DR400's own instrument faces (plane.wgsl `gauge`): the main tank's
/// contents (22) and the fuel pressure (20).
pub const MAIN_TANK: f32 = 70.0;
pub const FUEL_PRESS: f32 = 71.0;

/// Instruments: id, x, y, radius, and how far the face stands proud of the panel.
const GAUGES: [(f32, f32, f32, f32, f32); 19] = [
    (gauge::ASI, -0.285, 0.035, 0.040, 0.0),         // 1, in km/h
    (gauge::AI, -0.19, 0.035, 0.040, 0.0),           // 2
    (gauge::ALT, -0.095, 0.035, 0.040, 0.0),         // 3
    (gauge::CDI, 0.0, 0.035, 0.040, 0.0),            // 4 (option: VOR)
    (gauge::CLOCK, -0.378, -0.062, 0.030, 0.0),      // 5 (option: clock)
    (gauge::TC, -0.285, -0.065, 0.040, 0.0),         // 6 (turn indicator option)
    (gauge::HI, -0.19, -0.065, 0.040, 0.0),          // 7 (option: directional gyro)
    (gauge::VSI, -0.095, -0.065, 0.040, 0.0),        // 8
    (gauge::ADF, 0.285, 0.035, 0.040, 0.0),          // 10 (option: ADF)
    (gauge::EGT, 0.265, -0.068, 0.021, 0.0),         // 11 (option: EGT)
    (gauge::SUCTION, -0.455, -0.072, 0.019, 0.0),    // 16
    (gauge::TACH, -0.178, -0.167, 0.036, 0.0),       // 14
    (gauge::OIL_P, -0.105, -0.150, 0.021, 0.0),      // 18
    (gauge::OIL_T, -0.055, -0.150, 0.021, 0.0),      // 19
    (FUEL_PRESS, -0.005, -0.150, 0.021, 0.0),        // 20
    (gauge::FUEL_L, -0.195, -0.234, 0.018, 0.0),     // 21
    (MAIN_TANK, -0.145, -0.234, 0.018, 0.0),         // 22
    (gauge::FUEL_R, -0.095, -0.234, 0.018, 0.0),     // 23
    (gauge::AMPS, -0.445, -0.2175, 0.019, STRIP_D),   // 17 (the simulator's ammeter stands in for the voltmeter)
];
/// Blanking plates over the holes for options not fitted: item 9, items 12
/// and 13 on the right, and 24 in the sub-panel (x, y, radius).
const BLANKS: [(f32, f32, f32); 3] = [(0.0, -0.062, 0.040), (0.39, -0.068, 0.021), (-0.045, -0.234, 0.018)];
/// The radio stack's opening (15): x0, x1, y0, y1.
const STACK: [f32; 4] = [0.058, 0.218, -0.098, 0.088];
/// The fresh-air vents (33) at the panel's ends.
const VENTS: [Vec2; 2] = [Vec2::new(-0.405, 0.035), Vec2::new(0.405, 0.035)];

/// The panel's top edge at x: the raised middle under the glareshield's hump.
fn panel_top(x: f32) -> f32 {
    MAIN_TOP + (BAND_TOP - MAIN_TOP) * (1.0 - smoothstep(BAND_HW - 0.01, BAND_HW + 0.07, x.abs()))
}

/// A knurled round knob on `axis`: radius `r`, height `h`, a skirt at its foot
/// and a white pointer line across its face.
fn knob(m: &mut Mesh, mat: &Mat, c: Vec3, axis: Vec3, up: Vec3, r: f32, h: f32, pointer: bool) {
    let a = axis.normalize();
    m.lathe(mat, c, a, &[[r * 1.25, 0.0], [r * 1.25, h * 0.15], [r, h * 0.25], [r, h * 0.85], [r * 0.85, h], [0.0, h]], 20, false);
    if pointer {
        let u = (up - a * up.dot(a)).normalize();
        let rot = Quat::from_mat3(&Mat3::from_cols(a.cross(u).normalize(), u, a));
        m.rbox(&PAINT_WHITE, c + a * (h + 0.0002) + u * r * 0.45, Vec3::new(r * 0.09, r * 0.42, 0.0004), 0.0001, rot);
    }
}

/// A rocker switch in its black bezel on a face (`rot`: x across, y up, z out):
/// the rocker itself goes in `sw`, the bezel into `m`.
fn rocker(m: &mut Mesh, sw: &mut Mesh, c: Vec3, rot: Quat, col: &Mat) {
    let z = rot * Vec3::Z;
    m.rbox(&BLACK, c + z * 0.002, Vec3::new(0.0085, 0.0135, 0.0025), 0.0015, rot);
    // A rocker: a curved top with its ON end standing out, the end ribbed.
    sw.rbox(col, c + z * 0.0055, Vec3::new(0.0065, 0.0112, 0.0035), 0.0022, rot);
    sw.rbox(&mt(mat::PLASTIC, 0.75, 0.75, 0.72), c + z * 0.0092 + rot * Vec3::new(0.0, 0.0065, 0.0), Vec3::new(0.0045, 0.0012, 0.0002), 0.0001, rot);
}

fn panel(m: &mut Mesh, b: &mut Builder) {
    let z = PANEL_Z;
    let w = 0.50;
    let f = z + 0.0005;
    let mut outline: Vec<Vec2> = [(-w, STRIP[0]), (SUB[0], STRIP[0]), (SUB[0], SUB[2]), (SUB[1], SUB[2]), (SUB[1], STRIP[0]), (w, STRIP[0])].iter().map(|&(x, y)| Vec2::new(x, y)).collect();
    outline.extend((0..=40).map(|k| { let x = w - 2.0 * w * k as f32 / 40.0; Vec2::new(x, panel_top(x)) }));
    let circle = |c: Vec2, r: f32| -> Vec<Vec2> { (0..32).map(|k| { let a = -(k as f32) / 32.0 * TAU; c + Vec2::new(a.cos(), a.sin()) * r }).collect() };
    let mut holes: Vec<Vec<Vec2>> = GAUGES.iter().filter(|g| g.4 == 0.0).map(|g| circle(Vec2::new(g.1, g.2), g.3 + 0.001)).collect();
    holes.extend(VENTS.iter().map(|&v| circle(v, 0.031)));
    let rect_hole = |x0: f32, x1: f32, y0: f32, y1: f32| vec![Vec2::new(x0, y0), Vec2::new(x0, y1), Vec2::new(x1, y1), Vec2::new(x1, y0)];
    holes.push(rect_hole(STACK[0], STACK[1], STACK[2], STACK[3]));
    for g in GLOVE_X {
        holes.push(rect_hole(g[0], g[1], GLOVE[0], GLOVE[1]));
    }
    m.slab(&PANEL_COL.pat(pat::PANEL), &outline, &holes, Vec3::new(0.0, 0.0, z), Vec3::X, Vec3::Y, 0.012);

    // The seams round the flight instrument sub-panel and the centre engine
    // sub-panel, and their screws.
    let seam = mt(mat::BLACK, 0.008, 0.008, 0.009);
    for &(x0, x1, y0, y1) in &[(-0.48f32, 0.05f32, -0.118f32, 0.088f32), (SUB[0], SUB[1], SUB[2] + 0.002, SUB[3])] {
        for (a, c) in [(Vec3::new(x0, y0, f), Vec3::new(x1, y0, f)), (Vec3::new(x0, y1, f), Vec3::new(x1, y1, f)), (Vec3::new(x0, y0, f), Vec3::new(x0, y1, f)), (Vec3::new(x1, y0, f), Vec3::new(x1, y1, f))] {
            strap(m, &seam, a, c, Vec3::Z, 0.0016, 0.0004);
        }
        for (x, y) in [(x0 + 0.008, y0 + 0.008), (x1 - 0.008, y0 + 0.008), (x0 + 0.008, y1 - 0.008), (x1 - 0.008, y1 - 0.008)] {
            m.screw(&SCREW_BLACK, Vec3::new(x, y, f), Vec3::Z, 0.0026, x * 13.0 + y);
        }
    }

    // The strips under the glove boxes, standing proud; the glove boxes'
    // insides, and a document wallet left in the right-hand one.
    let fs = z + STRIP_D + 0.0005;
    for (x0, x1) in [(-w, GLOVE_X[0][1] + 0.007), (GLOVE_X[1][0] - 0.006, w)] {
        m.rbox(&PANEL_COL.pat(pat::PANEL), Vec3::new((x0 + x1) * 0.5, (STRIP[0] + STRIP[1]) * 0.5, z + STRIP_D * 0.5 - 0.006), Vec3::new((x1 - x0) * 0.5, (STRIP[1] - STRIP[0]) * 0.5, STRIP_D * 0.5 + 0.006), 0.004, Quat::IDENTITY);
        for x in [x0 + 0.012, x1 - 0.012] {
            m.screw(&SCREW_BLACK, Vec3::new(x, STRIP[0] + 0.01, fs), Vec3::Z, 0.0024, x);
            m.screw(&SCREW_BLACK, Vec3::new(x, STRIP[1] - 0.01, fs), Vec3::Z, 0.0024, x + 1.0);
        }
    }
    let inside = mt(mat::PLASTIC, 0.018, 0.018, 0.02);
    for g in GLOVE_X {
        // (the liner starts 1.5 mm behind the panel's face and its floor and
        // roof stand 1 mm inside the opening, so that none of its faces lies
        // in the panel's face, the opening's edges or the strip's top)
        let (cx, hx, d, back) = ((g[0] + g[1]) * 0.5, (g[1] - g[0]) * 0.5, 0.16, 0.0015);
        let (cz, hz) = (z - (d + back) * 0.5, (d - back) * 0.5);
        m.rbox(&inside, Vec3::new(cx, GLOVE[0] - 0.002, cz), Vec3::new(hx, 0.003, hz), 0.0, Quat::IDENTITY);
        m.rbox(&inside, Vec3::new(cx, GLOVE[1] + 0.002, cz), Vec3::new(hx, 0.003, hz), 0.0, Quat::IDENTITY);
        m.rbox(&inside, Vec3::new(cx, (GLOVE[0] + GLOVE[1]) * 0.5, z - d), Vec3::new(hx, (GLOVE[1] - GLOVE[0]) * 0.5, 0.003), 0.0, Quat::IDENTITY);
        for x in g {
            m.rbox(&inside, Vec3::new(x, (GLOVE[0] + GLOVE[1]) * 0.5, cz), Vec3::new(0.003, (GLOVE[1] - GLOVE[0]) * 0.5, hz), 0.0, Quat::IDENTITY);
        }
    }
    m.rbox(&mt(mat::PLASTIC, 0.03, 0.05, 0.12), Vec3::new(0.25, GLOVE[0] + 0.008, z - 0.075), Vec3::new(0.10, 0.005, 0.07), 0.003, Quat::from_rotation_y(0.08));
    m.rbox(&mt(mat::PLASTIC, 0.32, 0.31, 0.28).pat(pat::PLACARD), Vec3::new(0.23, GLOVE[0] + 0.0145, z - 0.08), Vec3::new(0.075, 0.0015, 0.05), 0.001, Quat::from_rotation_y(0.15));

    // The cheeks of the glareshield either side of the panel.
    for s in [-1.0f32, 1.0] {
        m.rbox(&mt(mat::PLASTIC, 0.022, 0.022, 0.024), Vec3::new(s * (w + 0.012), -0.02, z + 0.02), Vec3::new(0.016, 0.125, 0.035), 0.012, Quat::IDENTITY);
    }

    // The glareshield: a padded brow over the panel's top edge, then the
    // hood running forward to the windscreen's foot.
    let gs = mt(mat::PLASTIC, 0.022, 0.022, 0.024);
    let brow: Vec<Vec3> = (0..=40).map(|k| { let x = -w - 0.02 + 2.0 * (w + 0.02) * k as f32 / 40.0; Vec3::new(x, panel_top(x) + 0.006, z + 0.016) }).collect();
    m.tube(&gs, &brow, &|_| 0.017, 12, true);
    m.patch(&mt(mat::FABRIC, 0.026, 0.026, 0.028), 32, 10, false, |a, c| {
        let x = (a - 0.5) * 2.0 * w;
        let zz = z + 0.016 - c * (z + 0.016 - CANOPY[0] + 0.05);
        let top = 0.195;
        let y0 = panel_top(x) + 0.022;
        let y = y0 + (top - y0) * (1.0 - (1.0 - c) * (1.0 - c));
        // (Kept inside the windscreen's foot, where it curves down at the sides.)
        let s = sec(zz);
        let xc = x.signum() * x.abs().min(s.w - 0.035);
        let roof = s.mid + (s.top - s.mid) * (1.0 - (xc.abs() / s.w).powf(s.nt)).max(0.0).powf(1.0 / s.nt);
        (Vec3::new(xc, y.max(y0).min(roof - 0.016), zz), [x, c], 0.0)
    });

    // Instruments: the recessed face, its bezel and four screws.
    for (k, &(id, x, y, r, dz)) in GAUGES.iter().enumerate() {
        let zf = z + dz;
        // (A gauge on a strip sits in a bezel standing on its face.)
        let c = Vec3::new(x, y, zf - if dz > 0.0 { -0.0012 } else { 0.010 });
        m.disc(&FACE.x(id), c, Vec3::Z, Vec3::Y, r, 40);
        let ring = if dz > 0.0 { [[r, -0.0012], [r, 0.0035], [r + 0.0035, 0.0055], [r + 0.0065, 0.0042], [r + 0.0068, -0.0012]] } else { [[r, 0.0], [r, 0.0095], [r + 0.0035, 0.0125], [r + 0.0065, 0.0112], [r + 0.0068, 0.0098]] };
        m.lathe(&BLACK, c, Vec3::Z, &ring, 40, false);
        let q = r * 1.06;
        for (dx, dy) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            m.screw(&SCREW_BLACK, Vec3::new(x + dx * q, y + dy * q, zf + 0.0005), Vec3::Z, if r > 0.03 { 0.0025 } else { 0.0018 }, k as f32 * 4.0 + dx + dy * 2.0);
        }
        // The decorative knobs: the attitude indicator's caging and the
        // ADF's card knobs (the altimeter's, the heading indicator's and the
        // VOR's are clickable: `gauge_knobs`).
        if id == gauge::AI || id == gauge::ADF {
            knob(m, &KNOB.pat(pat::KNURL), Vec3::new(x + 0.031 * if id == gauge::AI { 0.0 } else { -1.0 }, y - 0.034, zf + 0.0005), Vec3::Z, Vec3::Y, 0.0065, 0.011, false);
        }
    }
    for &(x, y, r) in &BLANKS {
        m.disc(&mt(mat::PLASTIC, 0.03, 0.03, 0.032), Vec3::new(x, y, f + 0.001), Vec3::Z, Vec3::Y, r + 0.006, 32);
        for (dx, dy) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            m.screw(&SCREW_BLACK, Vec3::new(x + dx * r * 0.72, y + dy * r * 0.72, f + 0.0015), Vec3::Z, 0.002, x + dx + dy * 3.0);
        }
    }
    // The fresh-air vents (33): a grey ring and the black eyeball that turns in it.
    for v in VENTS {
        let c = Vec3::new(v.x, v.y, f);
        m.lathe(&mt(mat::PLASTIC, 0.20, 0.22, 0.25), c - Vec3::Z * 0.004, Vec3::Z, &[[0.031, 0.0], [0.036, 0.003], [0.036, 0.007], [0.030, 0.010], [0.026, 0.010], [0.026, -0.01]], 28, true);
        m.lathe(&BLACK, c, Vec3::new(-v.x.signum() * 0.15, -0.1, 1.0).normalize(), &[[0.025, -0.012], [0.025, 0.0], [0.022, 0.008], [0.014, 0.012], [0.009, 0.012], [0.009, -0.01]], 22, true);
        for k in 0..4 {
            let a = k as f32 * FRAC_PI_2 + 0.4;
            m.rbox(&BLACK, c + Vec3::new(a.cos() * 0.012, a.sin() * 0.012, 0.009), Vec3::new(0.0012, 0.008, 0.002), 0.0005, Quat::from_rotation_z(a));
        }
    }

    // The radio stack (15): audio panel, nav-com, transponder, and a GPS
    // added since (the 1992 option list leaves the radios to the owner).
    let units: [(f32, f32, f32); 4] = [(0.086, 0.060, -1.0), (0.058, 0.006, 0.0), (0.004, -0.040, 2.0), (-0.042, -0.097, 3.0)];
    for (k, &(y1, y0, disp)) in units.iter().enumerate() {
        let (cx, cy) = ((STACK[0] + STACK[1]) * 0.5, (y0 + y1) * 0.5);
        let (hx, hy) = ((STACK[1] - STACK[0]) * 0.5 - 0.001, (y1 - y0) * 0.5 - 0.0012);
        m.rbox(&mt(mat::PLASTIC, 0.045, 0.046, 0.05), Vec3::new(cx, cy, z - 0.003), Vec3::new(hx, hy, 0.008), 0.0025, Quat::IDENTITY);
        let fz = z + 0.0051;
        if disp >= 0.0 {
            let (dw, dh) = if disp == 3.0 { (0.040, 0.019) } else { (0.040, 0.0085) };
            let dx = cx - 0.012;
            let dy = cy + if disp == 3.0 { 0.004 } else { 0.0 };
            m.rbox(&BLACK, Vec3::new(dx, dy, fz - 0.0005), Vec3::new(dw + 0.003, dh + 0.003, 0.001), 0.001, Quat::IDENTITY);
            rect(m, &mt(mat::DISPLAY, 0.0, 0.0, 0.0).x(disp), Vec3::new(dx, dy, fz + 0.0007), Vec3::X, Vec3::Y, dw, dh);
            // Concentric knobs on the right, a volume knob on the left.
            let kn = Vec3::new(STACK[1] - 0.012, cy - hy * 0.25, fz);
            m.lathe(&KNOB.pat(pat::KNURL), kn, Vec3::Z, &[[0.0095, 0.0], [0.0095, 0.008], [0.0085, 0.009], [0.0, 0.009]], 20, false);
            m.lathe(&KNOB.pat(pat::KNURL), kn + Vec3::Z * 0.009, Vec3::Z, &[[0.0058, 0.0], [0.0058, 0.008], [0.005, 0.009], [0.0, 0.009]], 16, false);
            m.lathe(&KNOB, Vec3::new(STACK[0] + 0.009, cy + hy * 0.4, fz), Vec3::Z, &[[0.005, 0.0], [0.005, 0.006], [0.0, 0.007]], 14, false);
        }
        // Push buttons along the bottom (the audio panel: one row of them, with their lamps).
        let nb = if disp == -1.0 { 8 } else if disp == 3.0 { 5 } else { 3 };
        for i in 0..nb {
            let (bx, by) = if disp == -1.0 { (STACK[0] + 0.014 + i as f32 * 0.0175, cy - 0.002) } else { (cx - 0.045 + i as f32 * 0.018, y0 + 0.0065) };
            m.rbox(&mt(mat::PLASTIC, 0.09, 0.09, 0.095).pat(pat::PLACARD), Vec3::new(bx, by, fz + 0.002), Vec3::new(0.0055, 0.0035, 0.0025), 0.0012, Quat::IDENTITY);
            if disp == -1.0 && i % 3 == 0 {
                m.disc(&mt(mat::LAMP, 0.2, 0.9, 0.3).x(lamp::ANNUNC), Vec3::new(bx, by + 0.0068, fz + 0.0005), Vec3::Z, Vec3::Y, 0.0012, 8);
            }
        }
        for (dx, dy) in [(-1.0f32, -1.0f32), (1.0, 1.0)] {
            m.screw(&SCREW_BLACK, Vec3::new(cx + dx * (hx - 0.004), cy + dy * (hy - 0.003), fz), Vec3::Z, 0.0016, k as f32 * 3.0 + dx);
        }
    }

    // ---- The strip under the glareshield (27-30), darker than the panel.
    let bc = Vec3::new(0.0, (MAIN_TOP + BAND_TOP) * 0.5 - 0.002, f + 0.0012);
    m.rbox(&mt(mat::PLASTIC, 0.03, 0.03, 0.033).pat(pat::PANEL), bc, Vec3::new(BAND_HW, (BAND_TOP - MAIN_TOP) * 0.5 - 0.004, 0.0015), 0.002, Quat::IDENTITY);
    let fb = bc.z + 0.0015;
    let by = 0.131;
    // The day/night switch, its TEST position springing back (28).
    let t = Vec3::new(-0.305, by, fb);
    m.lathe(&CHROME, t, Vec3::Z, &[[0.0055, 0.0], [0.0055, 0.002], [0.0035, 0.003], [0.0035, 0.006], [0.0, 0.006]], 14, false);
    m.tube(&CHROME, &[t + Vec3::Z * 0.006, t + Vec3::new(0.0, 0.006, 0.019)], &|s| 0.0018 + 0.0008 * s, 8, true);
    for (k, dy) in [0.012f32, 0.0, -0.012].iter().enumerate() {
        label(m, Vec3::new(-0.322, by + dy, fb), 0.006, 0.0022, Quat::IDENTITY);
        let _ = k;
    }
    // The warning lamps (27), left to right: oil pressure, fuel pressure, low
    // fuel and tank shut-off, alternator charge, starter engaged (red and
    // amber), then flaps extended, pitot heat and a spare (green, amber).
    // Unlit: their circuits are not simulated.
    let cols = [(0.32, 0.02, 0.015), (0.32, 0.02, 0.015), (0.32, 0.02, 0.015), (0.36, 0.12, 0.01), (0.32, 0.02, 0.015), (0.02, 0.22, 0.05), (0.02, 0.22, 0.05), (0.36, 0.12, 0.01)];
    for (i, &(r, g, bb)) in cols.iter().enumerate() {
        let x = -0.275 + i as f32 * 0.0235;
        m.rbox(&BLACK, Vec3::new(x, by, fb + 0.0015), Vec3::new(0.0112, 0.0092, 0.0018), 0.0008, Quat::IDENTITY);
        m.rbox(&mt(mat::PLASTIC, r, g, bb).pat(pat::PLACARD), Vec3::new(x, by, fb + 0.0042), Vec3::new(0.0094, 0.0074, 0.0012), 0.0012, Quat::IDENTITY);
    }
    // The registration and type plate under the lamps.
    m.rbox(&mt(mat::PLASTIC, 0.6, 0.6, 0.58).pat(pat::PLACARD), Vec3::new(-0.19, 0.108, fb + 0.0002), Vec3::new(0.05, 0.0055, 0.0004), 0.0003, Quat::IDENTITY);
    // The ELT's remote switch (25): a red placard, MANUAL / AUTO.
    let e = Vec3::new(-0.045, by - 0.002, fb);
    m.rbox(&mt(mat::PLASTIC, 0.33, 0.02, 0.015).pat(pat::PLACARD), e, Vec3::new(0.013, 0.021, 0.0006), 0.0005, Quat::IDENTITY);
    m.lathe(&CHROME, e + Vec3::Z * 0.0006, Vec3::Z, &[[0.004, 0.0], [0.004, 0.002], [0.0025, 0.0035], [0.0, 0.0035]], 12, false);
    m.tube(&CHROME, &[e + Vec3::Z * 0.003, e + Vec3::new(0.0, -0.004, 0.013)], &|s| 0.0016 + 0.0006 * s, 8, true);
    // The lighting rheostats (29): panel 1, panel 2, radios.
    for i in 0..3 {
        let x = 0.035 + i as f32 * 0.038;
        knob(m, &KNOB.pat(pat::KNURL), Vec3::new(x, by + 0.004, fb), Vec3::Z, Vec3::new(-0.6, 1.0, 0.0), 0.0085, 0.013, true);
        label(m, Vec3::new(x, by - 0.017, fb), 0.014, 0.003, Quat::IDENTITY);
    }
    strap(m, &PAINT_WHITE, Vec3::new(0.02, 0.105, fb + 0.0002), Vec3::new(0.13, 0.105, fb + 0.0002), Vec3::Z, 0.0008, 0.0002);
    // The light switches (30): landing, taxi, anti-collision (red), navigation, pitot heat.
    for i in 0..5 {
        let x = 0.175 + i as f32 * 0.029;
        let c = Vec3::new(x, by + 0.002, fb);
        let col = if i == 2 { RED } else { mt(mat::PLASTIC, 0.03, 0.03, 0.032) };
        let mut sw = Mesh::default();
        rocker(m, &mut sw, c, Quat::IDENTITY, &col);
        label(m, Vec3::new(x, by - 0.019, fb), 0.012, 0.0028, Quat::IDENTITY);
        let pivot = c + Vec3::Z * 0.004;
        match i {
            0 => {
                let piece = b.add("rocker", G_FUSE, sw, Anim::hinge(Drive::new(Input::LandingLights, -0.36).offset(0.18)), pivot, Vec3::X, None);
                b.pieces[piece].hotspot = Some(Hotspot::click(Vec3::Z * 0.004, 0.0095, "landing_lights"));
            }
            4 => {
                let piece = b.add("rocker", G_FUSE, sw, Anim::hinge(Drive::new(Input::PitotHeat, -0.36).offset(0.18)), pivot, Vec3::X, None);
                b.pieces[piece].hotspot = Some(Hotspot::click(Vec3::Z * 0.004, 0.0095, "pitot_heat"));
            }
            _ => {
                // (Taxi, anti-collision and navigation lights: decorative, rocked off.)
                sw.transform(0, Mat4::from_translation(pivot) * Mat4::from_rotation_x(0.18) * Mat4::from_translation(-pivot));
                m.append(&sw);
            }
        }
    }

    // ---- The left strip: voltmeter (17), magneto switch (35), battery and
    // alternator switches (31).
    // The magneto switch: a chrome bezel in its placard ring (OFF, R, L,
    // BOTH), the key in it. The starter is the separate button (44) by the
    // tank selector, so the key only selects the magnetos; the simulator's
    // magnetos are OFF or BOTH.
    let kc = Vec3::new(-0.33, -0.2185, fs);
    m.disc(&mt(mat::PLASTIC, 0.30, 0.30, 0.29).pat(pat::PLACARD), kc + Vec3::Z * 0.0002, Vec3::Z, Vec3::Y, 0.024, 32);
    m.disc(&mt(mat::PLASTIC, 0.03, 0.03, 0.032), kc + Vec3::Z * 0.0004, Vec3::Z, Vec3::Y, 0.0165, 28);
    for k in 0..4 {
        let a = (-60.0f32 + 40.0 * k as f32).to_radians();
        let d = Vec3::new(a.sin(), a.cos(), 0.0);
        m.rbox(&PAINT_WHITE, kc + d * 0.020 + Vec3::Z * 0.0006, Vec3::new(0.0008, 0.0025, 0.0003), 0.0002, Quat::from_rotation_z(-a));
    }
    m.lathe(&CHROME, kc, Vec3::Z, &[[0.0135, 0.0], [0.0135, 0.003], [0.0115, 0.0055], [0.0065, 0.0065], [0.0, 0.0065]], 28, true);
    m.rbox(&BLACK, kc + Vec3::Z * 0.0066, Vec3::new(0.0012, 0.0045, 0.0003), 0.0002, Quat::IDENTITY);
    let mut key = Mesh::default();
    let brass = mt(mat::STEEL, 0.62, 0.50, 0.28);
    key.rbox(&brass, kc + Vec3::new(0.0, 0.0, 0.010), Vec3::new(0.0012, 0.0042, 0.006), 0.0006, Quat::IDENTITY);
    key.rbox(&brass, kc + Vec3::new(0.0, 0.0, 0.0175), Vec3::new(0.0016, 0.0062, 0.0025), 0.0008, Quat::IDENTITY);
    // The bow: black rubber, a rounded spade with a hole for the ring.
    key.rbox(&mt(mat::RUBBER, 0.02, 0.02, 0.022), kc + Vec3::new(0.0, 0.0, 0.028), Vec3::new(0.0042, 0.0125, 0.0095), 0.0038, Quat::IDENTITY);
    key.lathe(&CHROME, kc + Vec3::new(-0.0045, 0.0, 0.034), Vec3::X, &[[0.0035, 0.0], [0.0035, 0.0009], [0.0, 0.0009]], 10, false);
    let ring: Vec<Vec3> = (0..=16).map(|k| { let a = k as f32 / 16.0 * TAU; kc + Vec3::new(0.0, -0.004 - 0.009 * (1.0 + a.cos()), 0.034 + 0.009 * a.sin()) + Vec3::Y * 0.0 }).collect();
    key.tube(&CHROME, &ring, &|_| 0.0008, 6, false);
    let piece = b.add("magneto key", G_FUSE, key, Anim::hinge(Drive::new(Input::Ignition, -2.1).smooth(0.0, 1.0).offset(1.05)), kc, Vec3::Z, None);
    b.pieces[piece].hotspot = Some(Hotspot::click(Vec3::Z * 0.028, 0.0135, "ignition"));
    label(m, kc - Vec3::Y * 0.033, 0.016, 0.0035, Quat::IDENTITY);
    // Battery and alternator field (31): two red rockers on the one master.
    for (i, x) in [-0.287f32, -0.266].iter().enumerate() {
        let c = Vec3::new(*x, -0.2165, fs);
        let mut sw = Mesh::default();
        rocker(m, &mut sw, c, Quat::IDENTITY, &RED);
        let pivot = c + Vec3::Z * 0.004;
        let piece = b.add("rocker", G_FUSE, sw, Anim::hinge(Drive::new(Input::Master, -0.36).offset(0.18)), pivot, Vec3::X, None);
        b.pieces[piece].hotspot = Some(Hotspot::click(Vec3::Z * 0.004, 0.0095, "master"));
        label(m, Vec3::new(*x, -0.2365, fs), 0.0085, 0.0025, Quat::IDENTITY);
        let _ = i;
    }

    // ---- The right strip: the limitations placard and the battery and
    // alternator breakers (38); over it, the three cabin heat and demist
    // pulls (34).
    m.rbox(&mt(mat::PLASTIC, 0.40, 0.40, 0.38).pat(pat::PLACARD), Vec3::new(0.22, -0.2165, fs + 0.0002), Vec3::new(0.07, 0.022, 0.0004), 0.0003, Quat::IDENTITY);
    m.rbox(&mt(mat::PLASTIC, 0.40, 0.40, 0.38).pat(pat::PLACARD), Vec3::new(0.345, -0.2165, fs + 0.0002), Vec3::new(0.026, 0.018, 0.0004), 0.0003, Quat::IDENTITY);
    for (i, x) in [0.432f32, 0.462].iter().enumerate() {
        let p = Vec3::new(*x, -0.226, fs);
        m.lathe(&CHROME, p, Vec3::Z, &[[0.0075, 0.0], [0.0075, 0.0025], [0.0058, 0.0035], [0.0, 0.0035]], 14, false);
        m.lathe(&BLACK, p + Vec3::Z * 0.0035, Vec3::Z, &[[0.0045, 0.0], [0.0045, 0.0075], [0.0040, 0.009], [0.0, 0.0095]], 12, true);
        m.rbox(&PAINT_WHITE, p + Vec3::new(0.0, 0.0, 0.0094), Vec3::new(0.0022, 0.0006, 0.0002), 0.0001, Quat::IDENTITY);
        label(m, Vec3::new(*x, -0.2055, fs), 0.010, 0.0028, Quat::IDENTITY);
        let _ = i;
    }
    for (k, (x, y)) in [(0.432f32, -0.140f32), (0.468, -0.155), (0.432, -0.170)].iter().enumerate() {
        let p = Vec3::new(*x, *y, f);
        m.tube(&CHROME, &[p - Vec3::Z * 0.01, p + Vec3::Z * 0.008], &|_| 0.0022, 8, false);
        m.lathe(&KNOB, p + Vec3::Z * 0.008, Vec3::Z, &[[0.0022, 0.0], [0.0082, 0.002], [0.0088, 0.008], [0.0075, 0.0105], [0.0, 0.011]], 16, true);
        m.disc(&PAINT_WHITE.pat(pat::PLACARD), Vec3::new(*x - 0.017, *y, f + 0.0004), Vec3::Z, Vec3::Y, 0.0045, 12);
        let _ = k;
    }

    // ---- The centre sub-panel: the carburettor heat (41, clickable: see
    // `controls`), the electric fuel pump's switch (32) and their placards.
    let pc = Vec3::new(0.018, -0.234, f);
    let mut pump = Mesh::default();
    rocker(m, &mut pump, pc, Quat::IDENTITY, &RED);
    // (The fuel pump is not simulated: its switch stays off.)
    pump.transform(0, Mat4::from_translation(pc + Vec3::Z * 0.004) * Mat4::from_rotation_x(0.18) * Mat4::from_translation(-(pc + Vec3::Z * 0.004)));
    m.append(&pump);
    label(m, pc + Vec3::Y * 0.021, 0.011, 0.0035, Quat::IDENTITY);
    m.rbox(&mt(mat::PLASTIC, 0.55, 0.55, 0.53).pat(pat::PLACARD), Vec3::new(-0.105, -0.199, f + 0.0002), Vec3::new(0.034, 0.0075, 0.0004), 0.0003, Quat::IDENTITY);
    // Each small gauge's legend under it.
    for &(id, x, y, r, dz) in &GAUGES {
        if r < 0.025 && dz == 0.0 && y > -0.2 && id != gauge::SUCTION && id != gauge::EGT {
            label(m, Vec3::new(x, y - r - 0.0075, f), 0.010, 0.0022, Quat::IDENTITY);
        }
    }

    // The compass on top of the glareshield, on its little pedestal.
    let c = Vec3::new(0.0, BAND_TOP + 0.052, z - 0.11);
    m.rbox(&BLACK, c - Vec3::Y * 0.035, Vec3::new(0.022, 0.012, 0.03), 0.006, Quat::IDENTITY);
    m.rbox(&BLACK, c, Vec3::new(0.036, 0.03, 0.032), 0.012, Quat::IDENTITY);
    rect(m, &FACE.x(gauge::COMPASS), c + Vec3::Z * 0.0322, Vec3::X, Vec3::Y, 0.026, 0.017);
    m.screw(&SCREW_BLACK, c + Vec3::new(0.026, -0.022, 0.0322), Vec3::Z, 0.0022, 1.0);
    m.screw(&SCREW_BLACK, c + Vec3::new(-0.026, -0.022, 0.0322), Vec3::Z, 0.0022, 2.0);
    // Its deviation card, clipped under it.
    m.rbox(&mt(mat::PLASTIC, 0.75, 0.75, 0.72).pat(pat::PLACARD), c + Vec3::new(0.0, -0.040, 0.034), Vec3::new(0.022, 0.011, 0.0006), 0.0004, Quat::from_rotation_x(-0.15));

    // The throttles' bezels (40): a chrome flange round the rod's bush.
    for (p, d) in THROTTLES {
        let c = Vec3::new(p.x, p.y, f);
        m.lathe(&CHROME, c, Vec3::Z, &[[0.0115, 0.0], [0.0115, 0.0015], [0.0085, 0.0035], [0.0055, 0.0042], [0.0055, 0.0]], 22, true);
        m.lathe(&BLACK, c + Vec3::Z * 0.0015, d, &[[0.0058, 0.0], [0.0058, 0.006], [0.0048, 0.008], [0.0, 0.008]], 14, false);
    }
}

/// The instruments' setting knobs that do something: the altimeter's
/// pressure setting, the heading indicator's (set to the compass) and the
/// VOR's course selector.
fn gauge_knobs(b: &mut Builder) {
    for (id, hs) in [
        (gauge::ALT, Hotspot::click(Vec3::ZERO, 0.0095, "baro_qnh")),
        (gauge::HI, Hotspot::click(Vec3::ZERO, 0.0095, "heading_sync")),
        (gauge::CDI, Hotspot::wheel(Vec3::ZERO, 0.0095, "obs_right", "obs_left")),
    ] {
        let &(_, x, y, _, _) = GAUGES.iter().find(|g| g.0 == id).unwrap();
        let c = Vec3::new(x - 0.032, y - 0.034, PANEL_Z + 0.0005);
        let mut k = Mesh::default();
        knob(&mut k, &KNOB.pat(pat::KNURL), c, Vec3::Z, Vec3::Y, 0.0068, 0.012, false);
        let piece = b.fixed("instrument knob", G_FUSE, k);
        let mut h = hs;
        h.at = (c + Vec3::Z * 0.008).to_array();
        b.pieces[piece].hotspot = Some(h);
    }
}

// ---------------------------------------------------------------- console
//
// The pedestal (flight manual items 42-48): a narrow column down from the
// centre sub-panel, the parking brake knob at its top, the trim tab
// repeater (46) on the left and the mixture's slot (42) on the right; then
// the round tank selector (43) where it meets the floor, the starter button
// (44) on its plate; then the tunnel between the seats with the trim wheel
// (45) and the flap lever (48). Shapes from the photographs of F-GLVJ and a
// DR400-120 (docs/cockpit-audits/dr400.md); sizes estimated.

/// The pedestal's side profile (z, y): the top of its face under the
/// sub-panel, the face's foot, the tank selector's sloping plate's foot.
const PED_A: Vec2 = Vec2::new(-1.062, -0.26);
const PED_B: Vec2 = Vec2::new(-0.985, -0.425);
const PED_C: Vec2 = Vec2::new(-0.865, -0.462);
const PED_HW: f32 = 0.046;
/// The tunnel's top, between the seats, and where the trim wheel and the
/// flap lever's pivot sit along it.
const TUN_TOP: f32 = -0.452;
const TRIM_Z: f32 = -0.775;
const FLAP_Z: f32 = -0.695;
/// The mixture knob's travel down its slot, from rich (top) to cut-off; the
/// trim repeater's, from nose down (top) to nose up (`Plane::trim` -0.05 to
/// 0.24 rad).
const MIX_U: [f32; 2] = [0.032, 0.138];
const TRIM_U: [f32; 2] = [0.034, 0.134];

/// A point on the face from `a` to `b` (side profile), x across and u (m)
/// down it from `a`; the face's frame (x across, y up the face, z out of it).
fn face(a: Vec2, b: Vec2, x: f32, u: f32) -> (Vec3, Quat) {
    let d = (b - a).normalize();
    let p = a + d * u;
    let up = Vec3::new(0.0, -d.y, -d.x);
    let n = Vec3::X.cross(up);
    (Vec3::new(x, p.y, p.x) + n * 0.0005, Quat::from_mat3(&Mat3::from_cols(Vec3::X, up, n)))
}
fn ped_face(x: f32, u: f32) -> (Vec3, Quat) {
    face(PED_A, PED_B, x, u)
}

fn console(m: &mut Mesh, b: &mut Builder) {
    let col = mt(mat::PLASTIC, 0.05, 0.05, 0.053).pat(pat::PANEL);
    let outline: Vec<Vec2> = [(PANEL_Z - 0.05, SUB[2]), (PED_A.x, PED_A.y), (PED_B.x, PED_B.y), (PED_C.x, PED_C.y), (-0.80, PED_C.y + 0.008), (-0.80, FLOOR_Y), (PANEL_Z - 0.05, FLOOR_Y)].iter().map(|&(z, y)| Vec2::new(z, y)).collect();
    m.slab(&col, &outline, &[], Vec3::new(-PED_HW, 0.0, 0.0), Vec3::Z, Vec3::Y, PED_HW * 2.0);
    // Rounded edges down the face.
    for s in [-1.0f32, 1.0] {
        let edge: Vec<Vec3> = [PED_A, PED_B, PED_C].iter().map(|p| Vec3::new(s * (PED_HW - 0.002), p.y - 0.002, p.x - 0.002)).collect();
        m.tube(&col, &edge, &|_| 0.0045, 8, true);
    }
    // The tunnel aft between the seats.
    m.rbox(&col, Vec3::new(0.0, (TUN_TOP + FLOOR_Y) * 0.5, -0.52), Vec3::new(0.052, (TUN_TOP - FLOOR_Y) * 0.5, 0.30), 0.02, Quat::IDENTITY);

    // ---- The parking brake knob (47) at the top: pulled out to set, with
    // the pedals held down; pushed in to release (placard p. 2.09).
    let (pb, rot) = ped_face(0.0, 0.024);
    let n = rot * Vec3::Z;
    m.lathe(&BLACK, pb, n, &[[0.0085, 0.0], [0.0085, 0.002], [0.0055, 0.003], [0.0, 0.003]], 16, false);
    let mut brake = Mesh::default();
    brake.tube(&CHROME, &[pb - n * 0.02, pb + n * 0.008], &|_| 0.003, 8, false);
    brake.lathe(&mt(mat::PLASTIC, 0.03, 0.03, 0.032), pb + n * 0.008, n, &[[0.003, 0.0], [0.0125, 0.0015], [0.0145, 0.004], [0.0145, 0.013], [0.0130, 0.0155], [0.0, 0.016]], 22, true);
    // FREIN DE PARC in white round its face.
    brake.lathe(&mt(mat::PAINT, 0.45, 0.45, 0.43).pat(pat::PLACARD), pb + n * 0.0241, n, &[[0.0102, 0.0], [0.0082, 0.0], [0.0082, -0.0001]], 22, false);
    let piece = b.add("parking brake", G_FUSE, brake, Anim::slide(Drive::new(Input::ParkingBrake, 0.022), n), pb, n, None);
    b.pieces[piece].hotspot = Some(Hotspot::click(n * 0.016, 0.017, "parking_brake"));
    let (pl, rot2) = ped_face(0.0, 0.068);
    label(m, pl, 0.011, 0.016, rot2);

    // ---- The trim tab repeater (46): a slot with its scale, nose down at
    // the top (PIQUE, 1) to nose up (CABRE, 10), the take-off band (3 to 5)
    // marked; the index rides in it.
    let (tc, rot) = ped_face(-0.027, (TRIM_U[0] + TRIM_U[1]) * 0.5);
    let len = TRIM_U[1] - TRIM_U[0] + 0.022;
    m.rbox(&mt(mat::PLASTIC, 0.012, 0.012, 0.013), tc, Vec3::new(0.0095, len * 0.5, 0.001), 0.001, rot);
    m.rbox(&mt(mat::BLACK, 0.003, 0.003, 0.003), tc + rot * Vec3::new(-0.0035, 0.0, 0.0008), Vec3::new(0.0012, len * 0.5 - 0.004, 0.0004), 0.0003, rot);
    for k in 0..10 {
        let v = TRIM_U[0] + (TRIM_U[1] - TRIM_U[0]) * k as f32 / 9.0 - (TRIM_U[0] + TRIM_U[1]) * 0.5;
        m.rbox(&PAINT_WHITE, tc + rot * Vec3::new(0.0035, -v, 0.0012), Vec3::new(0.0022, 0.0004, 0.0002), 0.0001, rot);
    }
    let band = (TRIM_U[1] - TRIM_U[0]) * 2.0 / 9.0;
    let mid = TRIM_U[0] + (TRIM_U[1] - TRIM_U[0]) * 3.0 / 9.0 - (TRIM_U[0] + TRIM_U[1]) * 0.5;
    m.rbox(&PAINT_WHITE, tc + rot * Vec3::new(0.0068, -mid, 0.0012), Vec3::new(0.0012, band * 0.5, 0.0002), 0.0001, rot);
    for (k, s) in [1.0f32, -1.0].iter().enumerate() {
        m.rbox(&PAINT_WHITE.pat(pat::PLACARD), tc + rot * Vec3::new(-0.0062, s * (len * 0.5 - 0.004), 0.0012), Vec3::new(0.0018, 0.0055, 0.0002), 0.0001, rot);
        let _ = k;
    }
    let t0 = TRIM_U[0] + (TRIM_U[1] - TRIM_U[0]) * 0.05 / 0.29;
    let (ti, rot) = ped_face(-0.0305, t0);
    let mut idx = Mesh::default();
    idx.rbox(&mt(mat::STEEL, 0.62, 0.50, 0.25), ti + rot * Vec3::Z * 0.002, Vec3::new(0.0028, 0.0022, 0.0018), 0.0008, rot);
    b.add("trim repeater", G_FUSE, idx, Anim::slide(Drive::new(Input::Trim, (TRIM_U[1] - TRIM_U[0]) / 0.29), -(rot * Vec3::Y)), ti, Vec3::Z, None);

    // ---- The mixture's slot (42), RICHE at the top; the knob's in
    // `controls`, and the mixture friction wheel (49) beside it.
    let (mc, rot) = ped_face(0.027, (MIX_U[0] + MIX_U[1]) * 0.5);
    let len = MIX_U[1] - MIX_U[0] + 0.024;
    m.rbox(&mt(mat::PLASTIC, 0.012, 0.012, 0.013), mc, Vec3::new(0.0085, len * 0.5, 0.001), 0.001, rot);
    m.rbox(&mt(mat::BLACK, 0.003, 0.003, 0.003), mc + rot * Vec3::new(-0.002, 0.0, 0.0008), Vec3::new(0.0018, len * 0.5 - 0.005, 0.0004), 0.0003, rot);
    m.rbox(&PAINT_WHITE.pat(pat::PLACARD), mc + rot * Vec3::new(0.0045, 0.0, 0.0012), Vec3::new(0.0022, len * 0.36, 0.0002), 0.0001, rot);
    m.rbox(&PAINT_WHITE.pat(pat::PLACARD), mc + rot * Vec3::new(0.0, len * 0.5 - 0.003, 0.0012), Vec3::new(0.006, 0.0018, 0.0002), 0.0001, rot);
    let (fw, rot) = ped_face(PED_HW, 0.10);
    m.lathe(&KNOB.pat(pat::KNURL), fw, Vec3::X, &[[0.0, 0.0], [0.014, 0.0], [0.0145, 0.002], [0.0145, 0.006], [0.014, 0.008], [0.0, 0.008]], 20, false);
    let _ = rot;
    for (x, u) in [(-0.035f32, 0.006f32), (0.035, 0.006), (-0.035, 0.168), (0.035, 0.168)] {
        let (p, r) = ped_face(x, u);
        m.screw(&SCREW_BLACK, p, r * Vec3::Z, 0.0022, x + u * 3.0);
    }

    // ---- The tank selector (43) on its round boss, a placard round it:
    // shut-off at the top (FERME), left wing tank (GAUCHE), right (DROIT),
    // the main tank at the bottom (PRINCIPAL); the selector's black handle,
    // its white dot the pointer; the starter button (44) at the top left,
    // under the handle when the fuel is off.
    let (fs, rot) = face(PED_B, PED_C, 0.0, 0.062);
    let n = rot * Vec3::Z;
    let up = rot * Vec3::Y;
    m.lathe(&col, fs - n * 0.035, n, &[[0.054, 0.0], [0.054, 0.031], [0.052, 0.034], [0.049, 0.0352], [0.0, 0.0352]], 36, false);
    m.disc(&FACE.x(gauge::FUEL_SEL_MAIN), fs + n * 0.0008, n, up, 0.047, 36);
    m.lathe(&CHROME, fs + n * 0.0002, n, &[[0.0495, 0.0], [0.0495, 0.0012], [0.047, 0.0014]], 36, false);
    let mut selector = Mesh::default();
    let hub = fs + n * 0.001;
    selector.lathe(&BLACK, hub, n, &[[0.011, 0.0], [0.011, 0.004], [0.0, 0.004]], 16, false);
    // The handle: a bar across the hub, a little higher toward its pointer end.
    let bar = |s: f32| hub + n * 0.011 - up * s;
    selector.rbox(&mt(mat::PLASTIC, 0.02, 0.02, 0.022), bar(0.006), Vec3::new(0.0085, 0.025, 0.0085), 0.0042, rot);
    selector.rbox(&mt(mat::PLASTIC, 0.02, 0.02, 0.022), bar(0.026) + n * 0.001, Vec3::new(0.0072, 0.006, 0.0078), 0.0036, rot);
    selector.disc(&PAINT_WHITE, bar(0.027) + n * 0.0090, n, up, 0.0026, 12);
    let piece = b.add("tank selector", G_FUSE, selector, Anim::hinge(Drive::new(Input::FuelValve, FRAC_PI_2)), fs, n, None);
    let mut target = Hotspot::wheel(n * 0.012 - up * 0.006, 0.019, "fuel_next", "fuel_prev");
    target.click = Some("fuel_valve");
    b.pieces[piece].hotspot = Some(target);
    // The starter button: red, in a chrome bezel; it goes in while pressed.
    let sb = fs + (rot * Vec3::new(-0.025, 0.020, 0.0)) + n * 0.0008;
    m.lathe(&CHROME, sb, n, &[[0.0075, 0.0], [0.0075, 0.0015], [0.0062, 0.0025], [0.0, 0.0025]], 18, false);
    let mut button = Mesh::default();
    button.lathe(&RED, sb + n * 0.001, n, &[[0.0055, 0.0], [0.0055, 0.0045], [0.0045, 0.006], [0.0, 0.0065]], 16, true);
    let piece = b.add("starter button", G_FUSE, button, Anim::slide(Drive::new(Input::Ignition, -0.0035).smooth(1.2, 1.45), n), sb, n, None);
    b.pieces[piece].hotspot = Some(Hotspot::hold(n * 0.006, 0.009, "starter"));

    // ---- The trim wheel's slot on the tunnel, with its arrows, and the
    // flap lever's slot behind it with the notched sector.
    let top = TUN_TOP;
    let mut slot = Mesh::default();
    slot.rbox(&BLACK, Vec3::new(0.0, top + 0.001, TRIM_Z), Vec3::new(0.017, 0.0025, 0.045), 0.0015, Quat::IDENTITY);
    let piece = b.fixed("trim wheel slot", G_FUSE, slot);
    // (The wheel turns, but the part the hand rolls stays where it is.)
    b.pieces[piece].hotspot = Some(Hotspot::wheel(Vec3::new(0.0, top + 0.016, TRIM_Z), 0.022, "trim_down", "trim_up"));
    for (dz, s) in [(-0.052f32, 1.0f32), (0.052, -1.0)] {
        m.rbox(&mt(mat::PLASTIC, 0.22, 0.22, 0.21).pat(pat::PLACARD), Vec3::new(0.0, top + 0.0008, TRIM_Z + dz), Vec3::new(0.014, 0.0004, 0.006), 0.0002, Quat::IDENTITY);
        let _ = s;
    }
    m.rbox(&BLACK, Vec3::new(0.0, top + 0.001, FLAP_Z + 0.13), Vec3::new(0.011, 0.0025, 0.15), 0.0015, Quat::IDENTITY);
    m.rbox(&mt(mat::PLASTIC, 0.22, 0.22, 0.21).pat(pat::PLACARD), Vec3::new(0.026, top + 0.0008, FLAP_Z + 0.07), Vec3::new(0.006, 0.0004, 0.03), 0.0002, Quat::IDENTITY);
}

// ---------------------------------------------------------------- seats

/// A seat's cushion and back, in velour panels between leatherette bolsters.
/// `c` is the middle of the cushion, `half` its half width; the back leans
/// back by `lean` from a hinge `back_z` behind the cushion's middle.
fn seat(m: &mut Mesh, c: Vec3, half: f32, back_z: f32, lean: f32, headrest: bool) {
    let cloth = CLOTH.pat(pat::SEAT);
    let tilt = Quat::from_rotation_x(0.10);
    let at = |p: Vec3| c + tilt * p;
    m.rbox(&cloth, at(Vec3::new(0.0, 0.004, 0.01)), Vec3::new(half - 0.035, 0.045, 0.20), 0.03, tilt);
    for s in [-1.0f32, 1.0] {
        m.rbox(&VINYL, at(Vec3::new(s * (half - 0.022), 0.012, 0.0)), Vec3::new(0.03, 0.052, 0.215), 0.026, tilt);
    }
    m.rbox(&VINYL, at(Vec3::new(0.0, -0.004, -0.198)), Vec3::new(half, 0.05, 0.032), 0.03, tilt);
    m.rbox(&VINYL, at(Vec3::new(0.0, -0.05, 0.0)), Vec3::new(half - 0.005, 0.02, 0.2), 0.01, tilt);
    // The back.
    let rot = Quat::from_rotation_x(lean);
    let hinge = c + Vec3::new(0.0, 0.03, back_z);
    let bk = |p: Vec3| hinge + rot * p;
    let h = 0.29;
    m.rbox(&cloth, bk(Vec3::new(0.0, h, 0.0)), Vec3::new(half - 0.035, h - 0.02, 0.045), 0.035, rot);
    for s in [-1.0f32, 1.0] {
        m.rbox(&VINYL, bk(Vec3::new(s * (half - 0.022), h, -0.012)), Vec3::new(0.03, h, 0.058), 0.028, rot);
    }
    m.rbox(&VINYL, bk(Vec3::new(0.0, 2.0 * h - 0.01, -0.004)), Vec3::new(half, 0.03, 0.055), 0.028, rot);
    m.rbox(&VINYL, bk(Vec3::new(0.0, h, 0.052)), Vec3::new(half - 0.004, h + 0.01, 0.012), 0.01, rot);
    if headrest {
        m.rbox(&VINYL, bk(Vec3::new(0.0, 2.0 * h + 0.11, -0.005)), Vec3::new(0.115, 0.065, 0.045), 0.035, rot);
        m.rbox(&cloth, bk(Vec3::new(0.0, 2.0 * h + 0.11, -0.048)), Vec3::new(0.085, 0.042, 0.004), 0.003, rot);
        for dx in [-0.07f32, 0.07] {
            m.tube(&CHROME, &[bk(Vec3::new(dx, 2.0 * h + 0.005, 0.0)), bk(Vec3::new(dx, 2.0 * h + 0.05, 0.0))], &|_| 0.0045, 8, false);
        }
    }
}

/// The top of the seat cushion at (x, z) from its middle `c`.
fn on_cushion(c: Vec3, dx: f32, dz: f32) -> Vec3 {
    c + Quat::from_rotation_x(0.10) * Vec3::new(dx, 0.05, dz)
}

fn seats(m: &mut Mesh) {
    let belt = STRAP.pat(pat::WEBBING);
    for xs in [-0.27f32, 0.27] {
        let c = Vec3::new(xs, FLOOR_Y + 0.11, -0.50);
        seat(m, c, 0.20, 0.23, 0.28, true);
        // The seat's frame on its two rails, and the adjuster bar under the front.
        for dx in [-0.13f32, 0.13] {
            m.rbox(&ALU, Vec3::new(xs + dx, FLOOR_Y + 0.006, -0.50), Vec3::new(0.012, 0.006, 0.33), 0.002, Quat::IDENTITY);
            for k in 0..22 {
                m.disc(&BLACK, Vec3::new(xs + dx, FLOOR_Y + 0.0125, -0.80 + k as f32 * 0.028), Vec3::Y, Vec3::Z, 0.004, 8);
            }
            for dz in [-0.68f32, -0.32] {
                m.tube(&BLACK, &[Vec3::new(xs + dx, FLOOR_Y + 0.012, dz), Vec3::new(xs + dx, c.y - 0.06, dz + 0.02)], &|_| 0.011, 8, false);
            }
        }
        m.tube(&CHROME, &[Vec3::new(xs - 0.06, c.y - 0.06, -0.70), Vec3::new(xs - 0.06, c.y - 0.075, -0.745), Vec3::new(xs + 0.06, c.y - 0.075, -0.745), Vec3::new(xs + 0.06, c.y - 0.06, -0.70)], &|_| 0.0045, 6, false);
        // A three-point belt: the lap belt's halves lying on the cushion, the
        // shoulder strap coming over the outboard shoulder of the back.
        let so = xs.signum();
        let buckle = on_cushion(c, -so * 0.10, -0.02) + Vec3::Y * 0.004;
        strap(m, &belt, on_cushion(c, so * 0.20, 0.18) + Vec3::Y * 0.006, buckle - Vec3::X * so * 0.03, Vec3::Y, 0.045, 0.003);
        strap(m, &belt, on_cushion(c, -so * 0.20, 0.17) + Vec3::Y * 0.006, buckle + Vec3::X * so * 0.02, Vec3::Y, 0.045, 0.003);
        m.rbox(&CHROME, buckle, Vec3::new(0.03, 0.005, 0.022), 0.003, Quat::from_rotation_y(0.3 * so));
        m.rbox(&BLACK, buckle + Vec3::new(-so * 0.03, 0.002, 0.0), Vec3::new(0.012, 0.006, 0.018), 0.004, Quat::from_rotation_y(0.3 * so));
        let rot = Quat::from_rotation_x(0.28);
        let hinge = c + Vec3::new(0.0, 0.03, 0.23);
        let top = hinge + rot * Vec3::new(so * 0.13, 0.58, -0.06);
        let low = hinge + rot * Vec3::new(-so * 0.10, 0.09, -0.052);
        strap(m, &belt, top, low, rot * Vec3::NEG_Z, 0.045, 0.003);
        strap(m, &belt, top + rot * Vec3::new(0.0, 0.0, 0.0), hinge + rot * Vec3::new(so * 0.14, 0.62, 0.07), rot * Vec3::Y, 0.045, 0.003);
    }
    // The rear bench: two places, a fold-down armrest between them.
    for xs in [-0.235f32, 0.235] {
        let c = Vec3::new(xs, FLOOR_Y + 0.12, 0.42);
        seat(m, c, 0.205, 0.24, 0.22, false);
        let so = xs.signum();
        let buckle = on_cushion(c, -so * 0.09, 0.02) + Vec3::Y * 0.004;
        strap(m, &belt, on_cushion(c, so * 0.20, 0.17) + Vec3::Y * 0.006, buckle, Vec3::Y, 0.045, 0.003);
        m.rbox(&CHROME, buckle, Vec3::new(0.03, 0.005, 0.022), 0.003, Quat::IDENTITY);
    }
    m.rbox(&VINYL, Vec3::new(0.0, FLOOR_Y + 0.33, 0.70), Vec3::new(0.03, 0.12, 0.05), 0.025, Quat::from_rotation_x(0.22));
    m.rbox(&TRIM, Vec3::new(0.0, FLOOR_Y + 0.035, 0.42), Vec3::new(0.46, 0.035, 0.21), 0.015, Quat::IDENTITY);
}

// ---------------------------------------------------------------- odds and ends

/// What makes it somebody's aeroplane: a headset and a checklist left on the right seat.
fn extras(m: &mut Mesh) {
    let c = Vec3::new(0.27, FLOOR_Y + 0.11, -0.50);
    let cup = mt(mat::PLASTIC, 0.06, 0.062, 0.068);
    let seal = mt(mat::FABRIC, 0.02, 0.02, 0.022);
    let (ca, cb) = (on_cushion(c, -0.08, -0.08) + Vec3::Y * 0.004, on_cushion(c, 0.08, -0.02) + Vec3::Y * 0.004);
    for p in [ca, cb] {
        m.lathe(&seal, p, Vec3::Y, &[[0.0, 0.0], [0.042, 0.0], [0.047, 0.008], [0.044, 0.016]], 22, false);
        m.lathe(&cup, p + Vec3::Y * 0.014, Vec3::Y, &[[0.043, 0.0], [0.045, 0.012], [0.04, 0.03], [0.026, 0.04], [0.0, 0.042]], 22, false);
        m.disc(&mt(mat::PAINT, 0.5, 0.5, 0.5).pat(pat::PLACARD), p + Vec3::Y * 0.0565, Vec3::Y, Vec3::Z, 0.012, 14);
    }
    let mid = (ca + cb) * 0.5;
    let side = (cb - ca).normalize();
    let bow = -Vec3::Y.cross(side).normalize();
    let band: Vec<Vec3> = (0..=16)
        .map(|k| {
            let a = (k as f32 / 16.0 - 0.5) * PI;
            mid + side * (a.sin() * 0.085) + bow * (a.cos() * 0.10) + Vec3::Y * 0.03
        })
        .collect();
    m.tube(&cup, &band, &|_| 0.0055, 8, true);
    m.tube(&seal, &band[4..13], &|_| 0.011, 10, true);
    let boom: Vec<Vec3> = [(0.0, 0.03, 0.0), (-0.03, 0.028, -0.04), (-0.04, 0.02, -0.10), (-0.025, 0.012, -0.14)].iter().map(|&(x, y, z)| ca + Vec3::new(x, y, z)).collect();
    m.tube(&BLACK, &boom, &|_| 0.0022, 6, true);
    m.dome(&seal, *boom.last().unwrap(), Vec3::new(0.3, 0.2, -1.0).normalize(), 0.011, 0.016, 12, 0.0);
    let cord: Vec<Vec3> = [(0.0, 0.01, 0.03), (0.03, -0.003, 0.09), (-0.05, -0.004, 0.13), (-0.10, -0.004, 0.06), (-0.14, -0.01, 0.0), (-0.15, -0.07, -0.03), (-0.15, -0.16, -0.06)]
        .iter()
        .map(|&(x, y, z)| ca + Vec3::new(x, y, z))
        .collect();
    m.tube(&BLACK, &cord, &|_| 0.0028, 6, true);
    // A laminated checklist beside it.
    let card = Quat::from_rotation_x(0.10) * Quat::from_rotation_y(0.35);
    let cc = on_cushion(c, 0.08, 0.12) + Vec3::Y * 0.0015;
    m.rbox(&mt(mat::PLASTIC, 0.75, 0.74, 0.70).pat(pat::PLACARD), cc, Vec3::new(0.055, 0.0012, 0.08), 0.001, card);
    m.rbox(&mt(mat::PLASTIC, 0.04, 0.12, 0.35), cc + card * Vec3::new(0.0, 0.0006, -0.068), Vec3::new(0.0545, 0.0008, 0.011), 0.0006, card);
}

/// The panels low on the side walls ahead of the seats (36, 37): breakers on
/// the left, the fuse holders on the right, and the headset and microphone
/// jacks on both. Decorative.
fn side_panels(m: &mut Mesh) {
    for s in [-1.0f32, 1.0] {
        let (z0, z1, y0, y1) = (-1.03f32, -0.87f32, -0.36f32, -0.25f32);
        let (zc, yc) = ((z0 + z1) * 0.5, (y0 + y1) * 0.5);
        let x = s * (inner_x(zc, yc) - 0.004);
        // Facing in, leaning back a little with the wall.
        let rot = Quat::from_rotation_y(-s * FRAC_PI_2) * Quat::from_rotation_x(-0.12);
        let n = rot * Vec3::Z;
        let c = Vec3::new(x, yc, zc);
        m.rbox(&PANEL_COL.pat(pat::PANEL), c, Vec3::new((z1 - z0) * 0.5, (y1 - y0) * 0.5, 0.006), 0.004, rot);
        let face = c + n * 0.0062;
        let at = |u: f32, v: f32| face + rot * Vec3::new(u, v, 0.0);
        for (u, v) in [(-0.07f32, -0.045f32), (0.07, -0.045), (-0.07, 0.045), (0.07, 0.045)] {
            m.screw(&SCREW_BLACK, at(u * s, v), n, 0.002, u + v);
        }
        for k in 0..6 {
            let u = (-0.05 + k as f32 * 0.02) * s;
            if s < 0.0 {
                // Push-pull breakers, their ratings on a strip above.
                m.lathe(&CHROME, at(u, 0.008), n, &[[0.006, 0.0], [0.006, 0.002], [0.0045, 0.003], [0.0, 0.003]], 12, false);
                m.lathe(&BLACK, at(u, 0.008) + n * 0.003, n, &[[0.0038, 0.0], [0.0038, 0.0065], [0.0032, 0.0078], [0.0, 0.008]], 10, true);
            } else {
                // Bayonet fuse holders.
                m.lathe(&BLACK, at(u, 0.008), n, &[[0.0065, 0.0], [0.0065, 0.004], [0.005, 0.005], [0.005, 0.011], [0.0, 0.012]], 10, true);
            }
            label(m, at(u, 0.024), 0.0075, 0.0025, rot);
        }
        // The headset (larger) and microphone jacks.
        for (k, &r) in [0.0042f32, 0.0032].iter().enumerate() {
            let p = at(s * (-0.03 + k as f32 * 0.028), -0.028);
            m.lathe(&CHROME, p, n, &[[r + 0.003, 0.0], [r + 0.003, 0.0015], [r, 0.0025], [r, 0.0]], 14, false);
            m.disc(&BLACK, p + n * 0.0005, n, Vec3::Y, r, 12);
            label(m, at(s * (-0.03 + k as f32 * 0.028), -0.043), 0.009, 0.0025, rot);
        }
    }
}

// ---------------------------------------------------------------- controls

/// A lathe profile for a stick's grip, `len` long: a flared foot, then rings
/// moulded round it for the fingers, swelling a little where the palm sits,
/// and a rounded cap.
fn grip_profile(len: f32) -> Vec<[f32; 2]> {
    let mut p = vec![[0.0108, -0.004], [0.0175, 0.0], [0.0178, 0.004], [0.0150, 0.008]];
    let n = 15;
    let (h0, h1) = (0.011, len - 0.022);
    for i in 0..=n * 2 {
        let t = i as f32 / (n * 2) as f32;
        let h = h0 + (h1 - h0) * t;
        let swell = 0.0012 * (t * PI).sin();
        let r = if i % 2 == 0 { 0.0152 } else { 0.0166 } + swell;
        p.push([r, h]);
    }
    for k in 1..=6 {
        let a = k as f32 / 6.0 * FRAC_PI_2;
        p.push([0.0158 * a.cos(), h1 + 0.004 + 0.018 * a.sin()]);
    }
    p
}

fn controls(b: &mut Builder) {
    for xs in [-0.27f32, 0.27] {
        // A stick each, on a gimbal under the floor: the ball turns fore and
        // aft with the elevator and carries the stick, which leans with the
        // ailerons. The Robin's tube rises through a boot, kinks aft over the
        // first few centimetres and carries a ribbed black grip, a
        // press-to-talk button on its cap (fitted to most club aircraft;
        // decorative here).
        let pv = Vec3::new(xs, FLOOR_Y + 0.02, -0.84);
        let mut g = Mesh::default();
        g.lathe(&BLACK, pv, Vec3::Y, &[[0.0, -0.02], [0.02, -0.015], [0.026, 0.0], [0.02, 0.015], [0.0, 0.02]], 14, true);
        let gim = b.add("stick gimbal", G_FUSE, g, Anim::hinge(Drive::new(Input::Pitch, -0.22)), pv, Vec3::X, None);
        let mut s = Mesh::default();
        let tube = mt(mat::SATIN, 0.028, 0.028, 0.03);
        let path: Vec<Vec3> = [(0.0, 0.0), (0.06, 0.0), (0.09, 0.008), (0.13, 0.03), (0.17, 0.042), (0.22, 0.046), (0.40, 0.05)].iter().map(|&(y, z)| pv + Vec3::new(0.0, y, z)).collect();
        s.tube(&tube, &path, &|_| 0.0105, 14, false);
        let base = *path.last().unwrap();
        let ax = Vec3::new(0.0, 1.0, 0.06).normalize();
        // A ferrule where the grip goes on, then the grip.
        s.lathe(&mt(mat::STEEL, 0.4, 0.4, 0.42), base - ax * 0.012, ax, &[[0.0112, 0.0], [0.0118, 0.002], [0.0118, 0.010], [0.0109, 0.012]], 16, false);
        let len = 0.135;
        s.lathe(&RUBBER, base, ax, &grip_profile(len), 22, true);
        // The press-to-talk button on the cap, toward the pilot.
        let cap = base + ax * (len - 0.004);
        let pn = (ax + Vec3::Z * 0.9).normalize();
        s.lathe(&BLACK, cap + Vec3::Z * 0.0085, pn, &[[0.0058, 0.0], [0.0058, 0.002], [0.0, 0.0025]], 14, false);
        s.dome(&RED, cap + Vec3::Z * 0.0085 + pn * 0.002, pn, 0.0042, 0.0028, 12, 0.0);
        b.add("stick", G_FUSE, s, Anim::hinge(Drive::new(Input::Roll, -0.30)), pv, Vec3::Z, Some(gim));
        // A leather boot over the gimbal, and its trim ring on the floor.
        let mut s2 = Mesh::default();
        let boot: Vec<[f32; 2]> = (0..=10).map(|k| { let t = k as f32 / 10.0; [0.068 - 0.056 * t.powf(0.7) + 0.003 * (t * 9.0 * PI).sin() * (1.0 - t), -0.015 + 0.095 * t] }).collect();
        s2.lathe(&mt(mat::PLASTIC, 0.03, 0.028, 0.026), pv, Vec3::Y, &boot, 20, true);
        s2.lathe(&ALU, pv - Vec3::Y * 0.014, Vec3::Y, &[[0.082, 0.0], [0.082, 0.004], [0.07, 0.006]], 24, false);
        for k in 0..6 {
            let a = k as f32 / 6.0 * TAU;
            s2.screw(&SCREW_STEEL, pv + Vec3::new(a.cos() * 0.076, -0.0085, a.sin() * 0.076), Vec3::Y, 0.0022, a);
        }
        b.fixed("stick boot", G_FUSE, s2);

        // The rudder pedals, hinged on a torque tube low on the heel board:
        // an aluminium arm each, a ribbed rubber pad, and the toe brake above
        // it hinged at the pad's top, its own ribbed tread.
        let pz = -1.33;
        let py = floor_y(pz) + 0.035;
        let mut tt = Mesh::default();
        tt.tube(&GREY, &[Vec3::new(xs - 0.14, py, pz), Vec3::new(xs + 0.14, py, pz)], &|_| 0.011, 10, true);
        for dx in [-0.135f32, 0.0, 0.135] {
            tt.rbox(&GREY, Vec3::new(xs + dx, py - 0.016, pz), Vec3::new(0.012, 0.02, 0.018), 0.004, Quat::IDENTITY);
        }
        b.fixed("rudder bar", G_FUSE, tt);
        for dx in [-0.085f32, 0.085] {
            let mut p = Mesh::default();
            let pv = Vec3::new(xs + dx, py, pz);
            let tilt = Quat::from_rotation_x(-0.5);
            let pc = pv + Vec3::new(0.0, 0.06, 0.045);
            for sx in [-0.03f32, 0.03] {
                p.tube(&ALU, &[pv + Vec3::X * sx, pc + Vec3::X * sx - tilt * Vec3::Y * 0.02 - tilt * Vec3::Z * 0.006], &|_| 0.0055, 8, true);
            }
            p.rbox(&ALU, pc, Vec3::new(0.037, 0.034, 0.0045), 0.004, tilt);
            for k in 0..4 {
                p.rbox(&RUBBER, pc + tilt * Vec3::new(0.0, -0.024 + k as f32 * 0.016, 0.0052), Vec3::new(0.031, 0.0042, 0.0016), 0.0012, tilt);
            }
            p.tube(&BLACK, &[pc + tilt * Vec3::new(0.0, -0.01, -0.006), pc + tilt * Vec3::new(0.0, -0.02, -0.06)], &|_| 0.008, 8, true);
            let pedal = b.add("pedal", G_FUSE, p, Anim::hinge(Drive::new(Input::Yaw, -dx.signum() * 0.18)), pv, Vec3::X, None);
            let mut toe = Mesh::default();
            let th = pc + tilt * Vec3::new(0.0, 0.036, 0.0);
            let tc = th + tilt * Vec3::new(0.0, 0.032, 0.004);
            toe.tube(&ALU, &[th - Vec3::X * 0.036, th + Vec3::X * 0.036], &|_| 0.004, 8, true);
            toe.rbox(&ALU, tc, Vec3::new(0.038, 0.030, 0.0045), 0.004, tilt);
            for k in 0..5 {
                toe.rbox(&RUBBER, tc + tilt * Vec3::new(0.0, -0.022 + k as f32 * 0.011, 0.0052), Vec3::new(0.033, 0.0032, 0.0016), 0.001, tilt);
            }
            let piece = b.add("toe brake", G_FUSE, toe, Anim::hinge(Drive::new(Input::Brake(dx.signum()), -0.25)), th, Vec3::X, Some(pedal));
            // (The right seat's targets sit on the pads' outboard halves, so
            // the pilot's line to them clears the centre throttle's ball.)
            let off = if xs > 0.0 { Vec3::X * 0.02 } else { Vec3::ZERO };
            b.pieces[piece].hotspot = Some(Hotspot::hold(tc + tilt * Vec3::new(0.0, -0.018, 0.006) + off - th, 0.038, if dx < 0.0 { "brake_left" } else { "brake_right" }));
        }
    }

    // The two throttles (40): push-pull rods out of the panel, linked behind
    // it, a black ball on each; in for power. Each is its own target.
    for (p, d) in THROTTLES {
        let d = d.normalize();
        let bz = Vec3::new(p.x, p.y, PANEL_Z + 0.004);
        let ball = bz + d * THR_OUT;
        let mut t = Mesh::default();
        t.tube(&mt(mat::STEEL, 0.16, 0.16, 0.17), &[bz - d * (THR_TRAVEL + 0.01), ball - d * 0.012], &|_| 0.0042, 12, false);
        // A collar, then the ball (phenolic, a little flattened on its neck).
        t.lathe(&BLACK, ball - d * 0.022, d, &[[0.0055, 0.0], [0.0058, 0.006], [0.0050, 0.008]], 14, false);
        let mut sph: Vec<[f32; 2]> = (0..=12).map(|k| { let a = -FRAC_PI_2 + PI * k as f32 / 12.0; [0.0175 * a.cos(), 0.0175 * a.sin()] }).collect();
        sph[0][0] = 0.0045;
        t.lathe(&mt(mat::PLASTIC, 0.015, 0.015, 0.017), ball, d, &sph, 24, true);
        let piece = b.add("throttle", G_FUSE, t, Anim::slide(Drive::new(Input::Throttle, -THR_TRAVEL), d), bz, d, None);
        b.pieces[piece].hotspot = Some(Hotspot::wheel(ball - bz, 0.021, "throttle_up", "throttle_down"));
    }

    // The mixture (42): a red knob on a stem out of its slot, set over to the
    // right, rich at the top of the slot and pulled down to lean.
    let (mk, rot) = ped_face(0.027, MIX_U[0]);
    let n = rot * Vec3::Z;
    let down = -(rot * Vec3::Y);
    let ka = (n + Vec3::X * 0.75).normalize();
    let mut mixture = Mesh::default();
    mixture.tube(&CHROME, &[mk - n * 0.006, mk + n * 0.009], &|_| 0.0028, 8, false);
    let kb = mk + n * 0.006;
    mixture.lathe(&RED, kb, ka, &[[0.0035, 0.0], [0.0105, 0.002], [0.0118, 0.005], [0.0118, 0.021], [0.0108, 0.0235], [0.0, 0.0235]], 22, true);
    mixture.disc(&mt(mat::PLASTIC, 0.55, 0.55, 0.55), kb + ka * 0.0237, ka, Vec3::Y, 0.0075, 18);
    let piece = b.add("mixture knob", G_FUSE, mixture, Anim::slide(Drive::new(Input::Mixture, -(MIX_U[1] - MIX_U[0])).offset(MIX_U[1] - MIX_U[0]), down), mk, down, None);
    b.pieces[piece].hotspot = Some(Hotspot::wheel(kb + ka * 0.012 - mk, 0.016, "mixture_rich", "mixture_lean"));

    // The carburettor heat (41): a big round knob, pulled out for heat.
    let ch = Vec3::new(-0.030, -0.199, PANEL_Z + 0.0005);
    let mut carb = Mesh::default();
    carb.tube(&CHROME, &[ch - Vec3::Z * 0.035, ch + Vec3::Z * 0.012], &|_| 0.0035, 10, false);
    carb.lathe(&mt(mat::PLASTIC, 0.42, 0.42, 0.38), ch + Vec3::Z * 0.012, Vec3::Z, &[[0.0035, 0.0], [0.0110, 0.0015], [0.0155, 0.006], [0.0160, 0.011], [0.0130, 0.0175], [0.0065, 0.0205], [0.0, 0.021]], 24, true);
    let piece = b.add("carb heat", G_FUSE, carb, Anim::slide(Drive::new(Input::CarbHeat, 0.03), Vec3::Z), ch, Vec3::Z, None);
    b.pieces[piece].hotspot = Some(Hotspot::click(Vec3::Z * 0.024, 0.018, "carb_heat"));

    // The pitch trim wheel (45), half sunk in the tunnel: a moulded wheel
    // with a ribbed rim.
    let mut w = Mesh::default();
    let wr = 0.062;
    let wc = Vec3::new(0.0, TUN_TOP + 0.024 - wr, TRIM_Z);
    let wheel = mt(mat::PLASTIC, 0.035, 0.035, 0.038);
    w.lathe(&wheel, wc - Vec3::X * 0.011, Vec3::X, &[[0.0, 0.0], [wr - 0.004, 0.0], [wr, 0.003], [wr, 0.019], [wr - 0.004, 0.022], [0.0, 0.022]], 48, false);
    for k in 0..40 {
        let a = k as f32 / 40.0 * TAU;
        let r = Vec3::new(0.0, a.cos(), a.sin());
        w.rbox(&wheel, wc + r * (wr + 0.0012), Vec3::new(0.0105, 0.0016, 0.0018), 0.0, Quat::from_rotation_x(a));
    }
    b.add("trim wheel", G_FUSE, w, Anim::hinge(Drive::new(Input::Trim, 18.0)), wc, Vec3::X, None);

    // The flap lever (48): hinged at the front of its slot, lying along the
    // tunnel flaps up, pulled up a notch at a time like a handbrake (15° and
    // 60° of flap); a moulded black grip at its end with the release button.
    let mut fl = Mesh::default();
    let fp = Vec3::new(0.0, TUN_TOP - 0.012, FLAP_Z);
    let tip = fp + Vec3::new(0.0, 0.05, 0.26);
    let d = (tip - fp).normalize();
    let rot = Quat::from_rotation_x(-d.y.atan2(d.z));
    fl.rbox(&mt(mat::STEEL, 0.35, 0.35, 0.37), fp + d * 0.07, Vec3::new(0.0045, 0.011, 0.08), 0.003, rot);
    let g0 = fp + d * 0.14;
    // (The grip turns up a little at its end, clear of the tunnel.)
    let grip: Vec<Vec3> = (0..=10).map(|k| { let t = k as f32 / 10.0; g0 + d * (0.13 * t) + Vec3::Y * 0.018 * t * t }).collect();
    fl.tube(&mt(mat::PLASTIC, 0.02, 0.02, 0.022), &grip, &|t| 0.0115 + 0.0035 * (t * PI).sin() - 0.0012 * ((t * 4.0 * TAU).sin().max(0.0)) * (1.0 - t), 16, true);
    let end = *grip.last().unwrap();
    let de = (end - grip[8]).normalize();
    fl.lathe(&CHROME, end + de * 0.004, de, &[[0.0062, -0.002], [0.0062, 0.003], [0.0, 0.004]], 14, true);
    let piece = b.add("flap lever", G_FUSE, fl, Anim::hinge(Drive::new(Input::FlapLever, -0.52)), fp, Vec3::X, None);
    b.pieces[piece].hotspot = Some(Hotspot::wheel(grip[6] - fp, 0.022, "flaps_up", "flaps_down"));
}

// ---------------------------------------------------------------- canopy

/// How far the canopy slides open (m), and which way: forward over the cowl,
/// rising a little on its rails.
const SLIDE: f32 = 0.58;
fn slide_dir() -> Vec3 {
    Vec3::new(0.0, 0.11, -1.0).normalize()
}

// The canopy and the cabin's roof are laid out on the hull's own surface
// (`sec`): a point is a station z and v, 0 on the centreline at the top to 1
// at the foot of the glass, 35 mm above the sill.
const FOOT: f32 = 0.035;
fn th_foot(z: f32) -> f32 {
    fuse_th(z, SILL_Y + FOOT)
}
/// How far down either side the painted roof reaches.
const ROOF_V: f32 = 0.50;
/// The sliding canopy: its front edge, lying on the cowl's deck, and the
/// glass's front edge behind the painted apron, swept back at the sides.
const APRON_Z: f32 = -1.262;
fn glass_front(v: f32) -> f32 {
    -1.205 + 0.235 * v.powf(1.7)
}
/// The glass's rear edge: the roof's rounded tongue, and the rear bow under it.
fn glass_back(v: f32) -> f32 {
    let (tip, back) = (-0.66, SPLIT_Z - 0.036);
    let e = (v / ROOF_V).min(1.0);
    back - (back - tip) * (1.0 - e.powf(2.2)).max(0.0).powf(0.55)
}
/// The fixed rear window, its corners rounded: its front and rear edges at v.
fn rear_window(v: f32) -> (f32, f32) {
    let (z0, z1) = (SPLIT_Z + 0.050, 0.655);
    let cut = |t: f32, r: f32| r * (1.0 - (1.0 - t.clamp(0.0, 1.0).powi(2)).max(0.0).sqrt());
    let d = cut((ROOF_V + 0.10 - v) / 0.10, 0.075) + cut((v - 0.93) / 0.07, 0.05);
    // (The rear edge leans forward a little toward the top.)
    (z0 + d, z1 - 0.05 * (1.0 - v) - d)
}
/// Is the hull painted there, over the cabin (not glass)?
fn painted(z: f32, v: f32) -> bool {
    if z < SPLIT_Z {
        z < glass_front(v) || z > glass_back(v)
    } else {
        let (a, b) = rear_window(v);
        v < ROOF_V || z < a || z > b
    }
}
/// The hull's surface at (z, angle) on side sx, `off` outside it, and its normal.
fn hull(z: f32, th: f32, sx: f32, off: f32) -> (Vec3, Vec3) {
    let (p, n) = (fuse_pt(z, th), fuse_n(z, th));
    let p = p + n * off;
    (Vec3::new(p.x * sx, p.y, p.z), Vec3::new(n.x * sx, n.y, n.z))
}
fn chart(z: f32, v: f32) -> f32 {
    v * th_foot(z)
}
/// The strip under the glass: v 0 at its foot to 1 a little below the sill.
fn chart_low(z: f32, v: f32) -> f32 {
    let (a, b) = (th_foot(z), fuse_th(z, SILL_Y - 0.012));
    a + (b - a) * v
}

/// A piece of the hull between two edges z0(v) and z1(v), through the rows
/// `vs`, on both sides; `off` outside the hull, facing in when `inward`.
fn sheet(m: &mut Mesh, mat: &Mat, th: &dyn Fn(f32, f32) -> f32, vs: &[f32], nz: usize, z0: &dyn Fn(f32) -> f32, z1: &dyn Fn(f32) -> f32, off: f32, inward: bool) {
    for sx in [-1.0f32, 1.0] {
        let base = m.v.len() as u32;
        for &v in vs {
            let (a, b) = (z0(v), z1(v).max(z0(v) + 1e-4));
            for k in 0..=nz {
                let z = a + (b - a) * k as f32 / nz as f32;
                let (p, n) = hull(z, th(z, v), sx, off);
                m.push(p, if inward { -n } else { n }, [z, v], mat, 0.0);
            }
        }
        let nc = nz as u32 + 1;
        for i in 0..vs.len() as u32 - 1 {
            for j in 0..nz as u32 {
                let a = base + i * nc + j;
                // (Rows run down the right side, columns aft.)
                if (sx > 0.0) != inward { m.i.extend([a, a + 1, a + nc, a + nc, a + 1, a + nc + 1]) } else { m.i.extend([a, a + nc, a + 1, a + 1, a + nc, a + nc + 1]) }
            }
        }
    }
}
/// A low rounded strip `w` wide lying along a line of (z, angle) points on
/// the hull, both sides: a rubber seal or a joint's cover.
fn bead(m: &mut Mesh, mat: &Mat, line: &[(f32, f32)], w: f32, off: f32, rise: f32) {
    for sx in [-1.0f32, 1.0] {
        let pn: Vec<(Vec3, Vec3)> = line.iter().map(|&(z, th)| hull(z, th, sx, off)).collect();
        let n = pn.len();
        let rows: Vec<Vec<SP>> = (0..n)
            .map(|i| {
                let t = pn[(i + 1).min(n - 1)].0 - pn[i.saturating_sub(1)].0;
                let side = pn[i].1.cross(t).normalize_or_zero();
                (0..=4).map(|k| { let a = k as f32 / 2.0 - 1.0; (pn[i].0 + side * (a * w * 0.5) + pn[i].1 * (rise * (1.0 - a * a)), [i as f32 * 0.01, a], 0.0) }).collect()
            })
            .collect();
        let from = m.v.len();
        m.grid(mat, &rows, false, false);
        // Facing out whichever way the line runs.
        if Vec3::from(m.v[from + 2].nrm).dot(pn[0].1) < 0.0 {
            for v in &mut m.v[from..] {
                v.nrm = v.nrm.map(|c| -c);
            }
        }
    }
}
/// Screws every `pitch` along such a line.
fn screws_along(m: &mut Mesh, mat: &Mat, line: &[(f32, f32)], pitch: f32, off: f32, r: f32) {
    for sx in [-1.0f32, 1.0] {
        let mut run = pitch * 0.5;
        for k in 1..line.len() {
            let ((a, _), (b, n)) = (hull(line[k - 1].0, line[k - 1].1, sx, off), hull(line[k].0, line[k].1, sx, off));
            let l = (b - a).length();
            while run < l {
                m.screw(mat, a.lerp(b, run / l), n, r, run * 91.0 + k as f32);
                run += pitch;
            }
            run -= l;
        }
    }
}
/// A bow across the cabin inside the hull at station z: `w` wide, `d` deep, its foot on the sills.
fn bow(m: &mut Mesh, mat: &Mat, z: f32, w: f32, d: f32, off: f32) {
    let n = 60;
    let foot = fuse_th(z, SILL_Y);
    let pn: Vec<(Vec3, Vec3)> = (0..=n).map(|k| { let u = 1.0 - k as f32 / n as f32 * 2.0; hull(z, u.abs() * foot, if u < 0.0 { -1.0 } else { 1.0 }, off) }).collect();
    let path: Vec<Vec3> = pn.iter().map(|p| p.0).collect();
    let inward: Vec<Vec3> = pn.iter().map(|p| (-p.1 * Vec3::new(1.0, 1.0, 0.0)).normalize()).collect();
    sweep(m, mat, &path, &vec![Vec3::Z; n + 1], &inward, &rect_prof(-w * 0.5, w * 0.5, d));
}

fn canopy(b: &mut Builder) {
    let skin = WHITE.pat(pat::FUSE);
    // (Pattern 0: the canopy's own glass-fibre, not the fuselage's fabric.)
    let shell = WHITE;
    let black = mt(mat::BLACK, 0.014, 0.014, 0.015);
    let ease = |a: f32, b: f32, n: usize| -> Vec<f32> { (0..=n).map(|k| a + (b - a) * (k as f32 / n as f32 * FRAC_PI_2).sin()).collect() };
    let steps = |a: f32, b: f32, n: usize| -> Vec<f32> { (0..=n).map(|k| a + (b - a) * k as f32 / n as f32).collect() };
    // Rows from the centreline down to the foot of the glass, close together
    // where the edges curve.
    let mut rows = ease(0.0, ROOF_V, 26);
    rows.extend(steps(ROOF_V, 1.0, 16).into_iter().skip(1));
    let (split, end) = (SPLIT_Z, CANOPY[1]);

    // The sliding canopy's glass.
    let mut g = Mesh::default();
    sheet(&mut g, &mt(mat::GLASS, 0.0, 0.0, 0.0), &chart, &rows, 30, &glass_front, &glass_back, 0.001, false);
    let open = || Anim::slide(Drive::new(Input::Canopy, SLIDE), slide_dir());
    let k = b.add("canopy", G_FUSE, g, open(), Vec3::ZERO, Vec3::Z, None);
    b.pieces[k].glass = true;
    b.pieces[k].occluder = false;
    // Its shell: the apron on the cowl, the roof and the rear bow, the strip
    // along the sill; a little proud of the hull, so it slides over the cowl.
    let mut f = Mesh::default();
    let off = 0.0045;
    sheet(&mut f, &shell, &chart, &rows, 8, &|_| APRON_Z, &glass_front, off, false);
    sheet(&mut f, &shell, &chart, &rows, 12, &glass_back, &|_| split, off, false);
    let low = steps(0.0, 1.0, 4);
    sheet(&mut f, &shell, &chart_low, &low, 48, &|_| APRON_Z, &|_| split, off, false);
    // Inside: the headliner under the roof, the apron's dark back.
    sheet(&mut f, &LINER, &chart, &rows, 12, &glass_back, &|_| split, -0.010, true);
    sheet(&mut f, &black, &chart, &rows, 6, &|_| APRON_Z + 0.03, &glass_front, -0.004, true);
    sheet(&mut f, &FRAME, &chart_low, &low[..3], 40, &|_| -0.98, &|_| split, -0.008, true);
    let front: Vec<(f32, f32)> = rows.iter().map(|&v| (glass_front(v), chart(glass_front(v), v))).collect();
    let back: Vec<(f32, f32)> = rows.iter().map(|&v| (glass_back(v), chart(glass_back(v), v))).collect();
    let foot: Vec<(f32, f32)> = steps(glass_front(1.0), glass_back(1.0), 24).into_iter().map(|z| (z, th_foot(z))).collect();
    for l in [&front, &back, &foot] {
        bead(&mut f, &black, l, 0.0075, off, 0.0012);
    }
    // The front edge, the lower edge and the rear edge of the shell, turned under.
    let lip: Vec<(f32, f32)> = rows.iter().map(|&v| (APRON_Z, chart(APRON_Z, v))).chain([(APRON_Z, fuse_th(APRON_Z, SILL_Y - 0.012))]).collect();
    let under: Vec<(f32, f32)> = steps(APRON_Z, split, 40).into_iter().map(|z| (z, fuse_th(z, SILL_Y - 0.012))).collect();
    for l in [&lip, &under] {
        bead(&mut f, &black, l, 0.006, 0.0012, 0.0);
    }
    // The screws that hold the perspex: along the apron, the roof's edge and the sill.
    let inset = |v: f32| glass_front(v) - 0.020;
    let l: Vec<(f32, f32)> = rows.iter().map(|&v| (inset(v), chart(inset(v), v))).collect();
    screws_along(&mut f, &SCREW_STEEL, &l, 0.070, off, 0.0042);
    let l: Vec<(f32, f32)> = steps(-1.16, split - 0.03, 40).into_iter().map(|z| (z, fuse_th(z, SILL_Y + 0.012))).collect();
    screws_along(&mut f, &SCREW_STEEL, &l, 0.085, off, 0.0042);
    let l: Vec<(f32, f32)> = rows.iter().filter(|&&v| v > ROOF_V).map(|&v| (split - 0.018, chart(split - 0.018, v))).collect();
    screws_along(&mut f, &SCREW_PAINT, &l, 0.075, off, 0.0036);
    // The rear bow's tube inside, and the handles.
    bow(&mut f, &FRAME, split - 0.022, 0.032, 0.020, -0.004);
    for sx in [-1.0f32, 1.0] {
        let base = hull(split - 0.10, fuse_th(split - 0.10, SILL_Y + 0.01), sx, -0.014).0;
        f.rbox(&BLACK, base - Vec3::X * sx * 0.006, Vec3::new(0.006, 0.012, 0.018), 0.003, Quat::IDENTITY);
        f.tube(&BLACK, &[base - Vec3::X * sx * 0.01, base + Vec3::new(-sx * 0.02, 0.005, 0.06)], &|t| 0.006 - 0.001 * t, 8, true);
        f.dome(&BLACK, base + Vec3::new(-sx * 0.02, 0.005, 0.06), Vec3::Z, 0.0065, 0.005, 10, 0.0);
    }
    let h = Vec3::new(0.0, sec(HANDLE_Z).top - 0.012, HANDLE_Z);
    let hl = [h - Vec3::X * 0.065, h - Vec3::X * 0.065 - Vec3::Y * 0.03 + Vec3::Z * 0.008, h + Vec3::X * 0.065 - Vec3::Y * 0.03 + Vec3::Z * 0.008, h + Vec3::X * 0.065];
    f.tube(&BLACK, &hl, &|_| 0.0075, 10, true);
    for p in [hl[0], hl[3]] {
        f.rbox(&BLACK, p, Vec3::new(0.012, 0.004, 0.016), 0.003, Quat::IDENTITY);
        f.screw(&SCREW_BLACK, p - Vec3::Y * 0.004, Vec3::NEG_Y, 0.0022, p.x);
    }
    // The outside air thermometer's stem through the roof.
    let t = Vec3::new(0.0, sec(-0.50).top + off, -0.50);
    f.lathe(&CHROME, t, Vec3::Y, &[[0.013, -0.002], [0.013, 0.004], [0.006, 0.007], [0.0045, 0.012], [0.0045, 0.052], [0.0, 0.055]], 16, true);
    let piece = b.add("canopy frame", G_FUSE, f, open(), Vec3::ZERO, Vec3::Z, None);
    b.pieces[piece].hotspot = Some(Hotspot::click((hl[1] + hl[2]) * 0.5, 0.034, "canopy"));

    // The fixed cabin behind: the roof running on into the spine, the rear windows in it.
    let from = split + 0.008;
    let mut side = vec![ROOF_V];
    side.extend(ease(ROOF_V, ROOF_V + 0.10, 8).iter().map(|&v| 2.0 * ROOF_V + 0.10 - v).rev().skip(1));
    side.extend(steps(ROOF_V + 0.10, 0.93, 10).into_iter().skip(1));
    side.extend(ease(0.93, 1.0, 8).into_iter().skip(1));
    let mut g = Mesh::default();
    sheet(&mut g, &mt(mat::GLASS, 0.0, 0.0, 0.0), &chart, &side, 26, &|v| rear_window(v).0, &|v| rear_window(v).1, -0.002, false);
    let k = b.fixed("rear windows", G_FUSE, g);
    b.pieces[k].glass = true;
    b.pieces[k].occluder = false;
    let mut r = Mesh::default();
    let top = ease(0.0, ROOF_V, 26);
    for (mat, off, inward) in [(&skin, 0.0, false), (&LINER, -0.012, true)] {
        sheet(&mut r, mat, &chart, &top, 40, &|_| from, &|_| end, off, inward);
        sheet(&mut r, mat, &chart, &side, 5, &|_| from, &|v| rear_window(v).0, off, inward);
        sheet(&mut r, mat, &chart, &side, 5, &|v| rear_window(v).1, &|_| end, off, inward);
    }
    // (Down to the sill and a little under it, over the skin's edge.)
    sheet(&mut r, &skin, &chart_low, &[0.0, 0.5, 0.80], 40, &|_| from, &|_| end, 0.0, false);
    sheet(&mut r, &LINER, &chart_low, &[0.0, 0.5, 0.80], 40, &|_| from, &|_| end, -0.012, true);
    // The liner's return to the skin round the window, and the black rubber
    // the perspex is bedded in, with its row of screws.
    let mut ring: Vec<(f32, f32)> = side.iter().map(|&v| (rear_window(v).0, chart(rear_window(v).0, v))).collect();
    let (a, b1) = rear_window(1.0);
    ring.extend(steps(a, b1, 16).into_iter().skip(1).map(|z| (z, th_foot(z))));
    ring.extend(side.iter().rev().skip(1).map(|&v| (rear_window(v).1, chart(rear_window(v).1, v))));
    let (a, b1) = rear_window(ROOF_V);
    ring.extend(steps(b1, a, 16).into_iter().skip(1).map(|z| (z, chart(z, ROOF_V))));
    bead(&mut r, &black, &ring, 0.020, 0.0010, 0.0022);
    bead(&mut r, &black, &ring, 0.016, -0.013, -0.001);
    // The joint the canopy closes on: a rubber channel on the fixed bow.
    let joint: Vec<(f32, f32)> = rows.iter().map(|&v| (split + 0.003, chart(split + 0.003, v))).chain([(split + 0.003, fuse_th(split, SILL_Y))]).collect();
    bead(&mut r, &black, &joint, 0.020, -0.0045, 0.0);
    bow(&mut r, &FRAME, split + 0.026, 0.030, 0.020, -0.006);
    // The dark underside of the deck ahead of the glareshield.
    sheet(&mut r, &black, &chart, &rows, 8, &|_| -1.44, &|_| CANOPY[0] - 0.001, -0.006, true);
    // The rails the canopy runs on, along the inside of the sills.
    for sx in [-1.0f32, 1.0] {
        let rail: Vec<Vec3> = (0..=30).map(|k| { let z = -1.20 + (split + 1.20) * k as f32 / 30.0; Vec3::new(sx * (sill(z).x - 0.016), SILL_Y + 0.006, z) }).collect();
        r.tube(&CHROME, &rail, &|_| 0.006, 8, true);
    }
    b.fixed("cabin roof", G_FUSE, r);
}

// ---------------------------------------------------------------- what the eye sees

/// Whether a look from `eye` along `d` (body frame) ends on something in the
/// cockpit (true) or goes out through the canopy (false).
pub fn sees_inside(eye: Vec3, d: Vec3) -> bool {
    let mut t = 0.02;
    while t < 3.0 {
        let p = eye + d * t;
        if p.y < FLOOR_Y + 0.01 {
            return true;
        }
        if p.z < PANEL_Z + 0.01 && p.y < panel_top(p.x) + 0.03 + 0.6 * (PANEL_Z - p.z).max(0.0) {
            return true;
        }
        if p.z < CANOPY[0] || p.z > CANOPY[1] {
            return p.y < sec(p.z).top;
        }
        if sec_f(p.z, p.x, p.y) > 0.0 {
            // Out through the walls, the roof or the glass.
            return p.y < SILL_Y + FOOT || painted(p.z, fuse_th(p.z, p.y) / th_foot(p.z));
        }
        t += 0.015 + t * 0.01;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The cockpit is drawn every frame: its detail stays in a budget.
    #[test]
    fn cockpit_stays_within_its_vertex_budget() {
        let mut b = Builder::default();
        build(&mut b);
        let n: usize = b.pieces.iter().map(|p| p.mesh.v.len()).sum();
        let tris: usize = b.pieces.iter().map(|p| p.mesh.i.len() / 3).sum();
        println!("DR400 cockpit: {} pieces, {n} vertices, {tris} triangles", b.pieces.len());
        assert!(n < 400_000, "{n} vertices");
    }

    /// Where the pilot can see each toe brake from (diagnostics for
    /// `hotspot_tests`: the first target and solid piece in the way).
    #[test]
    fn toe_brakes_seen_from_the_seat() {
        use crate::aircraft::{animated_hotspots, cockpit_controls, pick};
        let spec = &super::super::SPEC;
        let model = (spec.build)();
        let controls = cockpit_controls(spec, &model.pieces);
        let plane = crate::plane::Plane::spawn(spec, 0.6, -2.1, 1000.0, 0.0, 55.0);
        let pose = plane.pose(&model.pieces);
        let targets = animated_hotspots(&controls, &pose);
        let blockers = crate::cockpit::blockers(&model.pieces);
        for (i, h) in targets.iter().enumerate().filter(|(_, h)| h.hold.is_some_and(|a| a.starts_with("brake"))) {
            let delta = Vec3::from(h.at) - spec.eye;
            let (yaw, pitch) = (delta.x.atan2(-delta.z) as f64, (-delta.y / delta.length()).asin() as f64);
            let mut head = crate::cockpit::Head::new(yaw, pitch);
            for (x, y) in [(0.0, 0.0), (-0.14, -0.05), (0.14, -0.05), (0.0, -0.22), (-0.15, -0.35), (0.15, -0.35), (0.0, -0.40)] {
                head.center_seat();
                head.lean_by(x, y);
                let view = head.update(spec, 1.0, (yaw, pitch), 58.0, glam::DVec3::ZERO, glam::DQuat::IDENTITY, glam::DVec3::Y, 1.5, 1.0);
                let eye = view.eye.as_vec3();
                let ray = Vec3::from(h.at) - eye;
                let dir = ray.normalize();
                let picked = pick(&targets, eye, dir);
                let limit = ray.length() - h.r - 0.005;
                let by: Vec<&str> = blockers.iter().filter(|b| crate::cockpit::occluded(&model.pieces, &pose, &[**b], eye, dir, limit)).map(|b| model.pieces[b.0].name).collect();
                println!("{:?} at {:?} from {eye}: picks {:?}, blocked by {by:?}", h.hold, h.at, picked.map(|k| (k == i, targets[k].click.or(targets[k].hold))));
            }
        }
    }

    /// The mixture knob, the throttles' balls and the parking brake knob
    /// move their targets with them, the way the real ones go.
    #[test]
    fn controls_follow_their_settings() {
        let spec = &super::super::SPEC;
        let model = (spec.build)();
        let mut plane = crate::plane::Plane::spawn(spec, 0.6, -2.1, 1000.0, 0.0, 55.0);
        let at = |plane: &crate::plane::Plane, name: &str| -> Vec3 {
            let pose = plane.pose(&model.pieces);
            let i = model.pieces.iter().position(|p| p.name == name).unwrap();
            let h = model.pieces[i].hotspot.unwrap();
            pose[i].transform_point3(model.pieces[i].pivot + Vec3::from(h.at))
        };
        plane.mixture = 1.0;
        let rich = at(&plane, "mixture knob");
        plane.mixture = 0.0;
        let lean = at(&plane, "mixture knob");
        assert!(lean.y < rich.y - 0.08, "mixture pulls down its slot: {rich} {lean}");
        plane.throttle = 0.0;
        let idle = at(&plane, "throttle");
        plane.throttle = 1.0;
        let full = at(&plane, "throttle");
        assert!(full.z < idle.z - 0.05, "throttle goes in for power: {idle} {full}");
        plane.parking_brake = false;
        let off = at(&plane, "parking brake");
        plane.parking_brake = true;
        let set = at(&plane, "parking brake");
        assert!(set.z > off.z + 0.005, "parking brake pulls out: {off} {set}");
    }
}
