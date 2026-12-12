//! The A350's controls the crew handle, modelled from their real shapes (a
//! child of `deck`, whose layout constants it uses): the side-sticks on
//! their stepped boots, the tillers, the thrust levers with their cross-bar
//! grips, A/THR instinctive disconnect pushbuttons and reverse latches, the
//! speed brake and flaps levers and the flaps' gate, ENG MASTER 1 and 2 in
//! their boxes and the ENG MODE pointer knob, the PARK BRK T-handle, the
//! landing gear lever, the pitch trim switches, the seats' sidestick
//! armrests with their adjustment, the rudder pedals.
//!
//! What they are modelled from (see also docs/cockpit-audits/a350.md):
//! - Photograph P1 of docs/a350-cockpit.md (F-WWYB, the real aircraft,
//!   2048 x 1365, examined in 3x crops): the side-stick's glossy black grip,
//!   slender at the boot and swelling to a head whose flat top faces up and
//!   aft with a dark inset pad, the red take-over pushbutton on the head's
//!   inboard side, the square flange over a four-step square rubber boot; the
//!   tiller, a round scaled base, a hub with a PEDALS DISC pushbutton on top
//!   and a neck rising aft into a straight handle reaching forward over it;
//!   the thrust levers, flat black blades topped by cross-bar grips with the
//!   red A/THR pushbutton at each grip's outboard end, between two grey
//!   D-shaped side plates engraved with the detents; the speed brake's black
//!   blade handle in a slot with ARMED, RET, 1/2 and FULL; the flaps
//!   lever's wing-section handle over a raised gate with a notch a detent;
//!   ENG MASTER 1 and 2, square light grey caps in raised square boxes
//!   either side of the ENG MODE pointer knob (CRANK, NORM, IGN START); the
//!   PARK BRK black T-bar with PULL & TURN on its top; the gear lever's
//!   chamfered gate with outlined UP and DOWN arrows.
//! - Photograph P4 (MAKS 2015): the F/O's stick, the same grip mirrored.
//! - FlyByWire's A380X briefing (the A350's sibling quadrant, simulator
//!   documentation): a red A/THR instinctive disconnect pushbutton on each
//!   lever, held 15 s it disconnects A/THR for the flight; the reverse is
//!   selected from the IDLE detent.
//!   https://docs.flybywiresim.com/pilots-corner/a380x/a380x-briefing/flight-deck/pedestal/throttle/
//! - K. Petitt, "A350 thrust levers" (2020): the TOGA, FLX MCT, CL and IDLE
//!   detents and the red disconnect pushbutton on the side of each lever.
//!   https://karlenepetitt.blogspot.com/2020/11/a350-thrust-levers.html
//!
//! Every size here is an estimate scaled from the photographs against the
//! 15 mm pushbutton caps and the 0.317 m DU screen (about +-15 %): grip
//! heights about 15 cm, the thrust levers' cross-bars about 7 cm, the
//! tiller's handle about 11 cm. The armrests' adjustment (a thumbwheel and
//! a position window at the armrest's front) follows Airbus commonality
//! (the A320 and A330 crew seats); the A350's was not seen in a photograph.
use super::*;
use std::f32::consts::TAU;

/// Glossy black (the side-stick's moulding), satin black (lever handles) and
/// the dark grey insets; the quadrant's light grey side plates.
const GLOSS_BLK: Mat = mt(mat::PAINT, 0.010, 0.010, 0.011);
const SATIN_BLK: Mat = mt(mat::PLASTIC, 0.016, 0.016, 0.018);
const GREY_IN: Mat = mt(mat::PLASTIC, 0.045, 0.047, 0.052);
const PLATE_G: Mat = mt(mat::PLASTIC, 0.20, 0.225, 0.255).pat(pat::PANEL);
const GATE_G: Mat = mt(mat::PLASTIC, 0.26, 0.285, 0.315);
const BOOT: Mat = mt(mat::RUBBER, 0.020, 0.020, 0.022);

// ---------------------------------------------------------------- lofting

/// One cross-section of a loft: its middle, the axes across it (`x`, `y`),
/// its half sizes along them, and how square it is (2 an ellipse, 4 and up
/// a rounded box: a superellipse's exponent).
#[derive(Clone, Copy)]
pub(super) struct Sec {
    pub c: Vec3,
    pub x: Vec3,
    pub y: Vec3,
    pub w: f32,
    pub h: f32,
    pub e: f32,
}

/// Sections along a path of (point, half width, half height, squareness):
/// each section square to the path, its x axis toward `side`.
pub(super) fn along(pts: &[(Vec3, f32, f32, f32)], side: Vec3) -> Vec<Sec> {
    let n = pts.len();
    (0..n)
        .map(|i| {
            let t = (pts[(i + 1).min(n - 1)].0 - pts[i.saturating_sub(1)].0).normalize();
            let x = (side - t * side.dot(t)).normalize();
            let y = t.cross(x);
            Sec { c: pts[i].0, x, y, w: pts[i].1, h: pts[i].2, e: pts[i].3 }
        })
        .collect()
}

fn ring(s: &Sec, segs: usize) -> Vec<Vec3> {
    let f = |v: f32, e: f32| v.signum() * v.abs().powf(2.0 / e);
    (0..=segs)
        .map(|k| {
            let (sn, cs) = (k as f32 / segs as f32 * TAU).sin_cos();
            s.c + s.x * (s.w * f(cs, s.e)) + s.y * (s.h * f(sn, s.e))
        })
        .collect()
}

/// A smooth skin through the sections (a grip, a handle, a blade), closed
/// at both ends when `caps`.
pub(super) fn loft(m: &mut Mesh, mm: &Mat, secs: &[Sec], segs: usize, caps: bool) {
    let rows: Vec<Vec<SP>> = secs
        .iter()
        .enumerate()
        .map(|(i, s)| ring(s, segs).into_iter().enumerate().map(|(k, q)| (q, [k as f32 / segs as f32 * 0.05, i as f32 * 0.01], 0.0)).collect())
        .collect();
    let start = m.v.len();
    m.grid(mm, &rows, true, false);
    let nc = segs + 1;
    for (k, v) in m.v[start..].iter_mut().enumerate() {
        let s = &secs[k / nc];
        if Vec3::from(v.nrm).dot(Vec3::from(v.pos) - s.c) < 0.0 {
            v.nrm = (-Vec3::from(v.nrm)).into();
        }
    }
    if caps {
        for (i, d) in [(0usize, -1.0f32), (secs.len() - 1, 1.0)] {
            let s = &secs[i];
            let r = ring(s, segs);
            m.fan(mm, s.c, &r[..segs], s.x.cross(s.y) * d);
        }
    }
}

/// A round pushbutton standing out of a surface along `n`: a black bezel and its cap.
fn pushbutton(m: &mut Mesh, cap: &Mat, c: Vec3, n: Vec3, r: f32) {
    m.lathe(&SATIN_BLK, c - n * 0.001, n, &[[r * 1.30, 0.0], [r * 1.30, r * 0.30], [r * 1.05, r * 0.36], [0.0, r * 0.36]], 16, false);
    m.lathe(cap, c, n, &[[r, 0.0], [r, r * 0.55], [r * 0.85, r * 0.72], [0.0, r * 0.76]], 16, true);
}

// ---------------------------------------------------------------- the side-sticks

/// The stepped square rubber boot round each stick's foot (P1: four steps).
pub(super) fn stick_boot(m: &mut Mesh, sx: f32) {
    let bc = p(sx * STICK[0], STICK[1], POD_H);
    for k in 0..4 {
        let k = k as f32;
        let hw = 0.050 - k * 0.0085;
        m.rbox_lod(&BOOT, bc + Vec3::Y * (0.0045 + k * 0.0085), Vec3::new(hw, 0.0045, hw * 1.05), 0.0045, Quat::IDENTITY);
    }
}

/// A side-stick: the gimbal (left and right), the grip (fore and aft) with
/// its take-over pushbutton (a mouse target: disconnects the autopilot) and
/// PTT trigger.
pub(super) fn sidestick(b: &mut Builder, sx: f32) {
    let base = p(sx * STICK[0], STICK[1], POD_H + 0.030);
    let inb = -sx; // toward the pedestal
    let mut gm = Mesh::default();
    gm.lathe(&SATIN_BLK, base - Vec3::Y * 0.012, Vec3::Y, &[[0.016, 0.0], [0.016, 0.006], [0.0, 0.006]], 12, false);
    let roll = b.add("sidestick gimbal", G_ENGINE, gm, Anim::hinge(Drive::new(Input::Roll, 0.30)), base, -Vec3::Z, None);
    let mut s = Mesh::default();
    // The flange over the boot, square with rounded corners.
    s.rbox(&GLOSS_BLK, base + Vec3::Y * 0.006, Vec3::new(0.024, 0.0022, 0.027), 0.006, Quat::IDENTITY);
    s.lathe(&GLOSS_BLK, base + Vec3::Y * 0.007, Vec3::Y, &[[0.012, 0.0], [0.010, 0.006], [0.0, 0.006]], 16, false);
    // The grip: (height, aft of the foot, half width across, half depth fore and aft).
    const G: [(f32, f32, f32, f32); 12] = [
        (0.010, 0.000, 0.0090, 0.0100),
        (0.025, -0.001, 0.0105, 0.0118),
        (0.045, -0.002, 0.0125, 0.0140),
        (0.068, -0.003, 0.0145, 0.0165),
        (0.090, -0.004, 0.0165, 0.0190),
        (0.108, -0.004, 0.0180, 0.0208),
        (0.122, -0.003, 0.0190, 0.0218),
        (0.134, -0.001, 0.0192, 0.0220),
        (0.142, 0.002, 0.0186, 0.0214),
        (0.148, 0.006, 0.0174, 0.0200),
        (0.152, 0.010, 0.0150, 0.0176),
        (0.1535, 0.012, 0.0115, 0.0140),
    ];
    let pts: Vec<(Vec3, f32, f32, f32)> = G.iter().map(|&(h, a, w, d)| (base + Vec3::new(0.0, h, a), w, d, 2.3)).collect();
    let secs = along(&pts, Vec3::X);
    loft(&mut s, &GLOSS_BLK, &secs, 28, true);
    // The head's top faces up and aft: its dark inset pad.
    let top = secs[secs.len() - 1];
    let tn = top.x.cross(top.y).normalize();
    let tr = Quat::from_mat3(&glam::Mat3::from_cols(top.x, tn, -top.y));
    s.rbox(&GREY_IN, top.c + tn * 0.0002, Vec3::new(0.0095, 0.0008, 0.0115), 0.0007, tr);
    // A thin parting line round the head.
    let pl = secs[6];
    let mut pr = ring(&Sec { w: pl.w + 0.0003, h: pl.h + 0.0003, ..pl }, 28);
    pr.pop();
    pr.push(pr[0]);
    s.tube(&GREY_IN, &pr, &|_| 0.0005, 4, false);
    // The PTT trigger under the index finger, on the grip's front.
    let tc = base + Vec3::new(0.0, 0.100, -0.004 - 0.0203);
    s.rbox(&GREY_IN, tc, Vec3::new(0.0055, 0.0090, 0.0035), 0.0025, Quat::from_rotation_x(0.25));
    let k = b.add("sidestick", G_ENGINE, s, Anim::hinge(Drive::new(Input::Pitch, -0.28)), base, Vec3::X, Some(roll));
    // The red take-over pushbutton on the head's inboard side, under the thumb.
    let n = Vec3::new(inb * 0.85, 0.40, 0.33).normalize();
    let bc = base + Vec3::new(inb * 0.0182, 0.131, 0.002);
    let mut t = Mesh::default();
    pushbutton(&mut t, &RED, bc, n, 0.0052);
    let i = b.add("sidestick takeover button", G_ENGINE, t, Anim::Fixed, bc, n, Some(k));
    b.pieces[i].hotspot = Some(Hotspot::click(n * 0.004, 0.0085, "ap_disc"));
}

/// The armrest on the seat's outboard side, where the forearm rests to fly
/// the side-stick: its padded top, the adjustment thumbwheel under its front
/// and the position window with its scale (Airbus commonality).
pub(super) fn armrest(m: &mut Mesh, x: f32, d: f32, h: f32, sx: f32) {
    let q = p(x, d, h);
    let pad = mt(mat::FABRIC, 0.030, 0.032, 0.040).pat(pat::SEAT);
    // The structure under it and the padded top, its front rounded down.
    m.rbox_lod(&SEAT_DK, q - Vec3::Y * 0.022, Vec3::new(0.022, 0.016, 0.150), 0.010, Quat::IDENTITY);
    let pts: Vec<(Vec3, f32, f32, f32)> = [(0.155f32, 0.010, 0.006), (0.150, 0.024, 0.016), (0.120, 0.030, 0.021), (-0.110, 0.030, 0.021), (-0.150, 0.027, 0.018), (-0.160, 0.016, 0.010)]
        .iter()
        .map(|&(dz, w, hh)| (q + Vec3::new(0.0, 0.0, -dz), w, hh, 3.2))
        .collect();
    loft(m, &pad, &along(&pts, Vec3::X), 20, true);
    // The seam (stitching) round the pad's top edge.
    let seam: Vec<Vec3> = (0..=24).map(|k| q + Vec3::new(0.0, 0.0175, 0.13 - 0.26 * k as f32 / 24.0)).collect();
    for dx in [-0.026f32, 0.026] {
        let s: Vec<Vec3> = seam.iter().map(|&v| v + Vec3::X * dx).collect();
        m.tube(&mt(mat::FABRIC, 0.06, 0.062, 0.07).pat(pat::WEBBING), &s, &|_| 0.0011, 4, false);
    }
    // The adjustment: a knurled thumbwheel under the front, on the inboard
    // side, and the position window on its inboard side with its scale.
    let inb = -sx;
    let wc = q + Vec3::new(inb * 0.024, -0.026, -0.120);
    m.lathe(&KNOB_DK.pat(pat::KNURL), wc - Vec3::X * 0.006, Vec3::X, &[[0.0, 0.0], [0.013, 0.0], [0.014, 0.002], [0.014, 0.010], [0.013, 0.012], [0.0, 0.012]], 20, false);
    let ff = Face::new(q + Vec3::new(inb * 0.0312, -0.002, -0.092), -Vec3::Z * inb, Vec3::Y);
    m.rbox_lod(&MASK, ff.at_h(0.0, 0.0, 0.0), Vec3::new(0.013, 0.0045, 0.0012), 0.001, ff.rot());
    for k in 0..7 {
        let u = -0.010 + k as f32 * (0.020 / 6.0);
        m.rbox_lod(&hp::INK, ff.at_h(u, if k % 3 == 0 { -0.0005 } else { 0.0005 }, 0.0013), Vec3::new(0.0003, if k % 3 == 0 { 0.0028 } else { 0.0018 }, 0.0002), 0.0, ff.rot());
    }
    m.rbox_lod(&mt(mat::PAINT, 0.70, 0.08, 0.04), ff.at_h(0.0015, 0.0, 0.0015), Vec3::new(0.0006, 0.0038, 0.0002), 0.0, ff.rot());
}

// ---------------------------------------------------------------- the tillers

/// A tiller (P1): the round base with its scale (fixed), the hub turning with
/// the nose wheel, its PEDALS DISC pushbutton on top, the neck rising aft
/// into the handle reaching forward over the hub.
pub(super) fn tiller(b: &mut Builder, tc: Vec3) {
    let mut base = Mesh::default();
    base.lathe(&PANEL, tc, Vec3::Y, &[[0.044, 0.0], [0.044, 0.004], [0.041, 0.006], [0.0, 0.006]], 28, false);
    for k in 0..13 {
        let a = (k as f32 - 6.0) * 0.20;
        let q = tc + Vec3::new(a.sin() * 0.038, 0.0063, -a.cos() * 0.038);
        let long = k % 3 == 0;
        base.rbox_lod(&hp::INK, q, Vec3::new(0.0005, 0.0002, if long { 0.0035 } else { 0.0020 }), 0.0, Quat::from_rotation_y(-a));
    }
    b.fixed("tiller base", G_ENGINE, base);
    let mut t = Mesh::default();
    t.lathe(&SATIN_BLK, tc + Vec3::Y * 0.006, Vec3::Y, &[[0.028, 0.0], [0.028, 0.009], [0.025, 0.013], [0.012, 0.015], [0.0, 0.015]], 24, true);
    // The PEDALS DISC pushbutton on the hub (decorative: the sim's pedals always steer).
    let pc = tc + Vec3::Y * 0.021;
    t.lathe(&mt(mat::PLASTIC, 0.10, 0.105, 0.115), pc - Vec3::Y * 0.001, Vec3::Y, &[[0.0115, 0.0], [0.0115, 0.0035], [0.0100, 0.0045], [0.0, 0.0047]], 20, false);
    rect(&mut t, &legend_mat(style::TEXT, sid("PEDALS"), Vec3::new(0.10, 0.105, 0.115)), pc + Vec3::new(0.0, 0.0038, 0.0035), Vec3::X, -Vec3::Z, 0.0070, 0.0018);
    rect(&mut t, &legend_mat(style::TEXT, sid("DISC"), Vec3::new(0.10, 0.105, 0.115)), pc + Vec3::new(0.0, 0.0038, -0.0035), Vec3::X, -Vec3::Z, 0.0045, 0.0018);
    // The neck and handle: one moulding.
    let h = |y: f32, z: f32, w: f32, d: f32| (tc + Vec3::new(0.0, y, z), w, d, 2.4);
    let pts = [
        h(0.012, 0.022, 0.0095, 0.0080),
        h(0.030, 0.027, 0.0090, 0.0085),
        h(0.048, 0.025, 0.0095, 0.0095),
        h(0.060, 0.016, 0.0105, 0.0110),
        h(0.065, 0.000, 0.0110, 0.0115),
        h(0.067, -0.025, 0.0115, 0.0120),
        h(0.067, -0.055, 0.0118, 0.0122),
        h(0.066, -0.075, 0.0112, 0.0116),
        h(0.064, -0.086, 0.0090, 0.0092),
        h(0.063, -0.091, 0.0050, 0.0050),
    ];
    loft(&mut t, &SATIN_BLK, &along(&pts, Vec3::X), 20, true);
    b.add("tiller", G_ENGINE, t, Anim::hinge(Drive::new(Input::Steer, -1.8)), tc, Vec3::Y, None);
}

// ---------------------------------------------------------------- the thrust quadrant

/// The thrust levers' detents, as lever angles about their pivot (+ aft):
/// TOGA, FLX MCT, CL, IDLE (the sim's throttle 1, 0.75, 0.42, 0: `controls`'
/// lever drive, 0.14 - 0.80 x throttle), and the reverse aft of IDLE.
pub(super) const DETENTS: [(&str, f32); 5] = [("TOGA", -0.66), ("FLX MCT", -0.46), ("CL", -0.196), ("IDLE", 0.14), ("REV", 0.45)];

/// The D-shaped side plates either side of the levers (P1: light grey, the
/// detents engraved on them) and the detent marks on the cover between.
pub(super) fn quadrant_plates(m: &mut Mesh, piv: Vec3, qw: f32) {
    let rr = 0.128;
    for sx in [-1.0f32, 1.0] {
        let x = sx * (qw + 0.003);
        // The plate: an arc about the pivot from ahead of TOGA round to aft
        // of REV, down to the pedestal's top.
        let a0 = -1.05f32;
        let a1 = 0.80f32;
        let top = by(PED_TOP) + 0.002;
        let arc: Vec<Vec3> = (0..=24)
            .map(|k| {
                let a = a0 + (a1 - a0) * k as f32 / 24.0;
                let q = piv + Vec3::new(0.0, a.cos() * rr, a.sin() * rr);
                Vec3::new(0.0, q.y.max(top), q.z)
            })
            .collect();
        let mut outline: Vec<Vec2> = arc.iter().map(|q| Vec2::new(q.z, q.y)).collect();
        outline.push(Vec2::new(arc[24].z, top));
        outline.push(Vec2::new(arc[0].z, top));
        let out = hp::wind(outline, false);
        // (the slab's face toward +x for the right plate, -x for the left)
        let (ax, ay) = (Vec3::Z * -sx, Vec3::Y);
        let o = Vec3::new(x + sx * 0.003, 0.0, 0.0);
        let pts: Vec<Vec2> = out.iter().map(|q| Vec2::new(q.x * -sx, q.y)).collect();
        m.slab(&PLATE_G, &hp::wind(pts, false), &[], o, ax, ay, 0.006);
        // The detents engraved on its outer face: a notch line and the name.
        let side = Face::new(Vec3::new(x + sx * 0.0032, piv.y, piv.z), Vec3::Z * -sx, Vec3::Y);
        for (s, a) in DETENTS {
            let dir = Vec2::new(a.sin(), a.cos());
            let q = dir * (rr - 0.020);
            let u = if sx > 0.0 { -q.x } else { q.x };
            let r = side.rot() * Quat::from_rotation_z(if sx > 0.0 { a } else { -a });
            let qm = dir * (rr - 0.006);
            let um = if sx > 0.0 { -qm.x } else { qm.x };
            m.rbox_lod(&hp::INK, side.at_h(um, qm.y, 0.0002), Vec3::new(0.0004, 0.006, 0.0002), 0.0, r);
            word_on(m, &side, u, q.y, 0.0034, s, PLATE_G.col);
        }
    }
}

/// A thrust lever (its pivot `pv`, x side `s`): a flat black blade up out of
/// its slot to a cross-bar grip, the red A/THR instinctive disconnect
/// pushbutton at the grip's outboard end (a mouse target: disconnects A/THR),
/// the reverse latch on the blade's front under the grip (held: reverse).
pub(super) fn thrust_lever(b: &mut Builder, pv: Vec3, s: f32) {
    let mut m = Mesh::default();
    let up = |y: f32, z: f32, w: f32, d: f32| (pv + Vec3::new(0.0, y, z), w, d, 5.0);
    let blade = [up(0.060, 0.0, 0.0050, 0.0110), up(0.110, -0.001, 0.0055, 0.0130), up(0.160, -0.002, 0.0060, 0.0160), up(0.188, -0.003, 0.0065, 0.0180)];
    loft(&mut m, &SATIN_BLK, &along(&blade, Vec3::X), 20, true);
    let gc = pv + Vec3::Y * THR_ARM;
    // The cross-bar grip: round, a little fuller in the middle, its ends rounded.
    let half = 0.036;
    let bar: Vec<(Vec3, f32, f32, f32)> = [(-1.0f32, 0.0070), (-0.97, 0.0112), (-0.90, 0.0128), (-0.5, 0.0134), (0.0, 0.0138), (0.5, 0.0134), (0.90, 0.0128), (0.97, 0.0120), (1.0, 0.0105)]
        .iter()
        .map(|&(t, r)| (gc + Vec3::X * (t * half), r, r * 1.08, 2.0))
        .collect();
    loft(&mut m, &SATIN_BLK, &along(&bar, Vec3::Z), 22, true);
    // (where the blade meets the bar, a rounded block)
    m.rbox(&SATIN_BLK, gc - Vec3::Y * 0.010, Vec3::new(0.0080, 0.0085, 0.0165), 0.004, Quat::IDENTITY);
    let k = b.add("thrust lever", G_ENGINE, m, Anim::hinge2(Drive::new(Input::Throttle, -0.80).offset(0.14), Drive::new(Input::Reverser, 0.38)), pv, Vec3::X, None);
    // (The grip's target on the bar's right half, clear of the red button
    // and of the captain's line of sight down to the reverse latches.)
    b.pieces[k].hotspot = Some(Hotspot::wheel(Vec3::new(0.010, THR_ARM + 0.006, 0.004), 0.018, "throttle_up", "throttle_down"));
    // The red A/THR instinctive disconnect pushbutton in the bar's outboard end.
    let bc = gc + Vec3::X * (s * (half + 0.0004));
    let mut r = Mesh::default();
    pushbutton(&mut r, &RED, bc, Vec3::X * s, 0.0064);
    let i = b.add("athr disconnect button", G_ENGINE, r, Anim::Fixed, bc, Vec3::X * s, Some(k));
    b.pieces[i].hotspot = Some(Hotspot::click(Vec3::X * (s * 0.004), 0.0080, "athr_disc"));
    // The reverse latch: a curved finger lever on the blade's front under the grip.
    let rl = gc + Vec3::new(0.0, -0.030, -0.0185);
    let mut l = Mesh::default();
    let lp = [
        (rl + Vec3::new(0.0, -0.016, 0.004), 0.0045, 0.0020, 4.0),
        (rl + Vec3::new(0.0, -0.006, -0.001), 0.0055, 0.0022, 4.0),
        (rl + Vec3::new(0.0, 0.004, -0.004), 0.0060, 0.0024, 4.0),
        (rl + Vec3::new(0.0, 0.011, -0.004), 0.0058, 0.0024, 4.0),
    ];
    loft(&mut l, &mt(mat::PLASTIC, 0.09, 0.092, 0.10), &along(&lp, Vec3::X), 12, true);
    let rk = b.add("reverse latch", G_ENGINE, l, Anim::Fixed, pv, Vec3::X, Some(k));
    b.pieces[rk].hotspot = Some(Hotspot::hold(rl - pv + Vec3::new(0.0, -0.004, -0.004), 0.0095, "reversers"));
}

// ---------------------------------------------------------------- the speed brake and flaps

/// The speed brake lever: a black blade handle on its stem (pulled up at
/// RET it arms the ground spoilers: not simulated); click.
pub(super) fn speedbrake_lever(b: &mut Builder, pv: Vec3) {
    let mut m = Mesh::default();
    let st = |y: f32, z: f32, w: f32, d: f32| (pv + Vec3::new(0.0, y, z), w, d, 5.0);
    loft(&mut m, &SATIN_BLK, &along(&[st(0.055, 0.0, 0.0035, 0.0055), st(0.100, 0.0, 0.0035, 0.0060), st(0.118, 0.0, 0.0040, 0.0070)], Vec3::X), 12, true);
    // The blade: wider fore and aft toward its rounded top, a thumb groove each side.
    let bl = [st(0.112, 0.0, 0.0050, 0.0080), st(0.125, -0.001, 0.0060, 0.0130), st(0.140, -0.002, 0.0062, 0.0165), st(0.152, -0.002, 0.0060, 0.0170), st(0.158, -0.002, 0.0050, 0.0150), st(0.160, -0.002, 0.0030, 0.0100)];
    loft(&mut m, &SATIN_BLK, &along(&bl, Vec3::X), 20, true);
    for sx in [-1.0f32, 1.0] {
        m.rbox(&GREY_IN, pv + Vec3::new(sx * 0.0058, 0.143, -0.002), Vec3::new(0.0008, 0.0060, 0.0105), 0.0007, Quat::IDENTITY);
    }
    let k = b.add("speedbrake lever", G_ENGINE, m, Anim::hinge(Drive::new(Input::Speedbrake, 0.62).offset(-0.31)), pv, Vec3::X, None);
    b.pieces[k].hotspot = Some(Hotspot::click(Vec3::Y * 0.142, 0.020, "speedbrake"));
}

/// The flaps lever: its stem and a wing-section handle across it, the lift
/// trigger under the handle's front (lifted, the lever leaves its detent);
/// wheel, a detent a notch.
pub(super) fn flap_lever(b: &mut Builder, pv: Vec3) {
    let mut m = Mesh::default();
    let st = |y: f32, z: f32, w: f32, d: f32| (pv + Vec3::new(0.0, y, z), w, d, 5.0);
    loft(&mut m, &SATIN_BLK, &along(&[st(0.055, 0.0, 0.0040, 0.0060), st(0.105, 0.0, 0.0040, 0.0065), st(0.132, 0.0, 0.0050, 0.0080)], Vec3::X), 12, true);
    // The handle: an aerofoil section (chord fore and aft, its round nose
    // forward), across the lever, its ends tapered.
    let hc = pv + Vec3::Y * 0.142;
    let span: Vec<(Vec3, f32, f32, f32)> = [(-1.0f32, 0.55), (-0.93, 0.92), (-0.80, 1.0), (0.80, 1.0), (0.93, 0.92), (1.0, 0.55)]
        .iter()
        .map(|&(t, f)| (hc + Vec3::new(t * 0.030, 0.0, 0.002), 0.0175 * f, 0.0068 * f, 2.6))
        .collect();
    let secs = along(&span, -Vec3::Z);
    loft(&mut m, &SATIN_BLK, &secs, 22, true);
    // (the nose fuller than the tail: a second, thicker loft along its front half)
    let nose: Vec<Sec> = secs.iter().map(|s| Sec { c: s.c + s.x * (s.w * 0.30), w: s.w * 0.62, h: s.h * 1.18, ..*s }).collect();
    loft(&mut m, &SATIN_BLK, &nose, 22, true);
    // The lift trigger under its front.
    m.rbox(&GREY_IN, hc + Vec3::new(0.0, -0.0105, -0.010), Vec3::new(0.012, 0.0022, 0.0050), 0.0018, Quat::IDENTITY);
    let k = b.add("flap lever", G_ENGINE, m, Anim::hinge(Drive::new(Input::FlapLever, 0.62).offset(-0.31)), pv, Vec3::X, None);
    b.pieces[k].hotspot = Some(Hotspot::wheel(Vec3::Y * 0.142, 0.021, "flaps_up", "flaps_down"));
}

/// The flaps lever's gate (P1): a raised grey rail each side of the slot,
/// notched at each detent (0, 1, 2, 3, FULL), on the face `g` at slot `u`;
/// `v0` the 0 detent, `dv` between detents (aft is -v).
pub(super) fn flap_gate(m: &mut Mesh, g: &Face, u: f32, v0: f32, dv: f32) {
    let n = 5;
    let (vf, va) = (v0 + 0.012, v0 - (n - 1) as f32 * dv - 0.012);
    for s in [-1.0f32, 1.0] {
        let x = u + s * 0.0105;
        // Rail pieces between the notches.
        let mut cuts: Vec<f32> = (0..n).map(|k| v0 - k as f32 * dv).collect();
        cuts.insert(0, vf + 0.003);
        cuts.push(va - 0.003);
        for w in cuts.windows(2) {
            let (a, c) = (w[0] - if w[0] < vf { 0.0028 } else { 0.0 }, w[1] + if w[1] > va { 0.0028 } else { 0.0 });
            if a - c < 0.002 {
                continue;
            }
            m.rbox_lod(&GATE_G, g.at_h(x, (a + c) * 0.5, 0.0040), Vec3::new(0.0050, (a - c) * 0.5, 0.0040), 0.0012, g.rot());
        }
    }
}

// ---------------------------------------------------------------- ENG MASTER, ENG MODE, PARK BRK

/// ENG MASTER n (0 or 1) at `c` on the pedestal's face `g`: the lever, its
/// lift collar and square light grey cap (ON forward, OFF aft), in a raised
/// square box (P1).
pub(super) fn eng_master_box(m: &mut Mesh, g: &Face, u: f32, v: f32) {
    let (hw, hl, hh) = (0.0145, 0.026, 0.0050);
    for s in [-1.0f32, 1.0] {
        m.rbox_lod(&KNOB_DK, g.at_h(u + s * hw, v, hh), Vec3::new(0.0018, hl, hh), 0.0012, g.rot());
        m.rbox_lod(&KNOB_DK, g.at_h(u, v + s * hl, hh), Vec3::new(hw + 0.0018, 0.0018, hh), 0.0012, g.rot());
    }
    m.rbox_lod(&MASK, g.at_h(u, v, 0.0006), Vec3::new(hw - 0.001, hl - 0.001, 0.0006), 0.001, g.rot());
    m.rbox_lod(&MASK, g.at_h(u, v, 0.0014), Vec3::new(0.0030, 0.016, 0.0004), 0.0, g.rot());
}
pub(super) fn eng_master(b: &mut Builder, c: Vec3, n: usize) {
    let mut s = Mesh::default();
    s.tube(&CHROME, &[c, c + Vec3::Y * 0.020], &|_| 0.0026, 10, false);
    // The collar the fingers lift to unlock the lever.
    s.lathe(&CHROME, c + Vec3::Y * 0.016, Vec3::Y, &[[0.0042, 0.0], [0.0042, 0.0030], [0.0030, 0.0036], [0.0, 0.0036]], 14, false);
    s.rbox(&KNOB_G, c + Vec3::Y * 0.029, Vec3::new(0.0090, 0.0075, 0.0090), 0.0020, Quat::IDENTITY);
    // (its grooved sides for the fingers)
    for dz in [-1.0f32, 1.0] {
        s.rbox_lod(&mt(mat::PLASTIC, 0.38, 0.40, 0.43), c + Vec3::new(0.0, 0.028, dz * 0.0091), Vec3::new(0.0070, 0.0040, 0.0004), 0.0, Quat::IDENTITY);
    }
    rect(&mut s, &legend_mat(style::TEXT, sid(["1", "2"][n]), Vec3::new(0.08, 0.08, 0.09)), c + Vec3::Y * 0.0366, Vec3::X, -Vec3::Z, 0.004, 0.005);
    let k = b.add("eng master switch", G_ENGINE, s, Anim::hinge(Drive::new(Input::FuelControl(n as u8), -0.70).offset(0.35)), c, Vec3::X, None);
    b.pieces[k].hotspot = Some(Hotspot::click(Vec3::Y * 0.029, 0.012, ["eng_master_1", "eng_master_2"][n]));
}

/// The ENG MODE selector: a light grey pointer knob on its skirt (NORM up,
/// IGN START clockwise, CRANK anticlockwise), its index line.
pub(super) fn eng_mode(b: &mut Builder, c: Vec3) {
    let mut s = Mesh::default();
    let pt = |z: f32, w: f32, h: f32| (c + Vec3::new(0.0, 0.0075, z), w, h, 4.5);
    let secs = along(&[pt(0.012, 0.0045, 0.0062), pt(0.006, 0.0065, 0.0072), pt(-0.004, 0.0060, 0.0068), pt(-0.013, 0.0035, 0.0052), pt(-0.0165, 0.0018, 0.0036)], Vec3::X);
    loft(&mut s, &KNOB_G, &secs, 16, true);
    s.lathe(&KNOB_G, c, Vec3::Y, &[[0.0085, 0.0], [0.0085, 0.0020], [0.0, 0.0020]], 18, false);
    s.rbox(&hp::INK, c + Vec3::new(0.0, 0.0146, -0.006), Vec3::new(0.0006, 0.0002, 0.0075), 0.0, Quat::IDENTITY);
    let k = b.add("eng mode selector", G_ENGINE, s, Anim::hinge(Drive::new(Input::Ignition, -0.785).smooth(1.1, 1.4)), c, Vec3::Y, None);
    b.pieces[k].hotspot = Some(Hotspot::click(Vec3::Y * 0.010, 0.014, "eng_mode"));
}

/// PARK BRK: a black T-bar on its stem, PULL & TURN printed on its top
/// (P1); pulled up and turned clockwise to set.
pub(super) fn park_brake(b: &mut Builder, pv: Vec3) {
    let mut m = Mesh::default();
    m.lathe(&SATIN_BLK, pv, Vec3::Y, &[[0.0075, 0.0], [0.0075, 0.016], [0.0090, 0.019], [0.0, 0.019]], 16, false);
    let bc = pv + Vec3::Y * 0.026;
    let bar: Vec<(Vec3, f32, f32, f32)> = [(-1.0f32, 0.55), (-0.95, 0.90), (-0.85, 1.0), (0.85, 1.0), (0.95, 0.90), (1.0, 0.55)]
        .iter()
        .map(|&(t, f)| (bc + Vec3::X * (t * 0.034), 0.0110 * f, 0.0085 * f, 3.6))
        .collect();
    // (sections square to the bar: across it fore and aft, up)
    loft(&mut m, &SATIN_BLK, &along(&bar, -Vec3::Z), 18, true);
    let top = Face::new(bc + Vec3::Y * 0.0086, Vec3::X, -Vec3::Z);
    word_on(&mut m, &top, -0.016, 0.0, 0.0030, "PULL", SATIN_BLK.col);
    word_on(&mut m, &top, 0.016, 0.0, 0.0030, "TURN", SATIN_BLK.col);
    ampersand(&mut m, &top, 0.0, 0.0, 0.0030);
    let k = b.add("parking brake handle", G_ENGINE, m, Anim::turn_slide(Drive::new(Input::ParkingBrake, -FRAC_PI_2), Drive::new(Input::ParkingBrake, 0.012), Vec3::Y), pv, Vec3::Y, None);
    b.pieces[k].hotspot = Some(Hotspot::click(Vec3::Y * 0.026, 0.020, "parking_brake"));
}

// ---------------------------------------------------------------- the gear lever, pitch trim, pedals

/// The landing gear lever (P1, right strip): its stem out of the gate and the
/// wheel-shaped knob (Airbus's, a tyre seen edge-on), up and down the slot.
pub(super) fn gear_lever(b: &mut Builder, w: &Face, travel: f32) {
    let mut gh = Mesh::default();
    gh.tube(&STEEL, &[w.at_h(0.0, 0.0, -0.01), w.at_h(0.0, 0.0, 0.034)], &|_| 0.0042, 12, false);
    let c = w.at_h(0.0, 0.0, 0.046);
    // The knob: a tyre's section turned about the lever's cross axis.
    let prof: Vec<[f32; 2]> = (0..=12)
        .map(|k| {
            let a = k as f32 / 12.0 * std::f32::consts::PI;
            [0.0105 + 0.0045 * a.sin(), -0.012 * a.cos()]
        })
        .collect();
    let mut pr = vec![[0.0, -0.012]];
    pr.extend(prof);
    pr.push([0.0, 0.012]);
    gh.lathe(&SATIN_BLK, c, w.ax, &pr, 24, true);
    // (its tread: grooves round the rim)
    for k in 0..12 {
        let a = k as f32 / 12.0 * TAU;
        let r = Quat::from_axis_angle(w.ax, a);
        let d = r * w.n();
        let rot = Quat::from_mat3(&glam::Mat3::from_cols(w.ax, d.cross(w.ax), d));
        gh.rbox_lod(&GREY_IN, c + d * 0.0150, Vec3::new(0.0070, 0.0006, 0.0006), 0.0, rot);
    }
    let k = b.add("gear lever", G_ENGINE, gh, Anim::slide(Drive::new(Input::GearHandle, -travel), w.ay), w.o, Vec3::X, None);
    b.pieces[k].hotspot = Some(Hotspot::click(c - w.o, 0.017, "gear"));
}

/// The pitch trim switches aft of the flaps lever: two rockers side by side
/// (both moved together, as on the A380), ridged for the fingers.
pub(super) fn pitch_trim(b: &mut Builder, tp: Vec3) {
    let mut t = Mesh::default();
    for dx in [-0.0050f32, 0.0050] {
        let c = tp + Vec3::new(dx, 0.0065, 0.0);
        t.rbox(&SATIN_BLK, c, Vec3::new(0.0038, 0.0050, 0.0095), 0.0018, Quat::IDENTITY);
        for k in 0..4 {
            t.rbox_lod(&GREY_IN, c + Vec3::new(0.0, 0.0050, -0.006 + k as f32 * 0.004), Vec3::new(0.0034, 0.0004, 0.0006), 0.0, Quat::IDENTITY);
        }
    }
    let k = b.fixed("pitch trim switch", G_ENGINE, t);
    b.pieces[k].hotspot = Some(Hotspot::wheel(tp + Vec3::Y * 0.014, 0.011, "trim_down", "trim_up"));
}

/// A rudder pedal (its pivot `pv`, the pad's middle `pc`): the arm, the
/// pedal's frame and its ribbed black rubber treads, the heel step.
pub(super) fn pedal_mesh(pv: Vec3, pc: Vec3) -> Mesh {
    let mut pm = Mesh::default();
    pm.tube(&STEEL, &[pv, pc + Vec3::new(0.0, 0.06, -0.01)], &|_| 0.010, 10, true);
    let tilt = Quat::from_rotation_x(-0.55);
    pm.rbox(&mt(mat::ALU, 0.30, 0.31, 0.33), pc, Vec3::new(0.052, 0.095, 0.008), 0.006, tilt);
    for k in 0..7 {
        let v = -0.075 + k as f32 * 0.025;
        pm.rbox_lod(&RUBBER, pc + tilt * Vec3::new(0.0, v, 0.0095), Vec3::new(0.044, 0.0065, 0.0028), 0.0018, tilt);
    }
    // The toe-brake's top edge and the heel step.
    pm.rbox_lod(&mt(mat::ALU, 0.30, 0.31, 0.33), pc + tilt * Vec3::new(0.0, 0.098, 0.004), Vec3::new(0.052, 0.004, 0.012), 0.003, tilt);
    pm.rbox_lod(&mt(mat::ALU, 0.30, 0.31, 0.33), pc + tilt * Vec3::new(0.0, -0.098, 0.010), Vec3::new(0.050, 0.004, 0.016), 0.003, tilt);
    pm
}
