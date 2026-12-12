//! The F-22A's hands-on-throttle-and-stick controls: the right-hand side-stick
//! and the two throttle grips on the left console, each switch on them its own
//! small piece so that its mouse target rides with the grip.
//!
//! What is public: the stick is a short side-stick on the right console
//! with a long armrest behind it (it moves about a quarter of an inch, USAF and
//! Lockheed Martin fact sheets); the throttles are two levers on the left
//! console, one per F119. The switch layout of the real grips is not public.
//! The arrangement here is an estimate after the F-16's side-stick (weapon
//! release top left, trim hat on top, target management switch forward of it,
//! display and countermeasures switches on the thumb side, the two-stage
//! trigger in front, the paddle low on the front) and the F-15/F-16 throttle
//! grips (speed brake and communications switches under the thumb, cursor
//! slew on top, countermeasures and uncage under the fingers). Grip sizes
//! follow a large hand: about 3.4 cm across, 4.5 cm fore and aft, 11 cm tall.
//!
//! Clickable: weapon release (fire a missile), the trim hat (wheel: trim),
//! the target management switch (lock / cycle target), each throttle grip
//! (wheel: throttle), the speed brake switch on the inboard grip and its
//! communications hat (push to talk, held). The trigger, paddle, display
//! management, countermeasures, cursor, uncage and pinky switches are
//! decorative: the simulator has nothing for them to do (the paddle would be
//! the autopilot disconnect).
use crate::aircraft::Hotspot;
use super::*;
use crate::aircraft::fa18::pit as hp;
use glam::{Quat, Vec3};
use std::f32::consts::{PI, TAU};

/// The side-stick's pivot on the right console, the throttles' under the left one.
pub(super) const STICK: Vec3 = Vec3::new(0.345, hp::CON_Y + 0.012, -5.74);
pub(super) const THR_PIVOT: Vec3 = Vec3::new(-0.340, hp::CON_Y - 0.17, -5.60);
/// The two levers' slots: the left engine's outboard, the right engine's inboard.
pub(super) const THR_X: [f32; 2] = [-0.368, -0.318];
/// How far above its pivot a throttle grip's base is.
const THR_ARM: f32 = 0.232;

/// Black textured rubber on the grips, satin black plastic on their heads, the switches' caps.
const GRIP: Mat = mt(mat::RUBBER, 0.030, 0.030, 0.032).pat(pat::KNURL);
const HEAD: Mat = mt(mat::PLASTIC, 0.026, 0.026, 0.028);
const CAP: Mat = mt(mat::PLASTIC, 0.012, 0.012, 0.013);
const CAP_GREY: Mat = mt(mat::PLASTIC, 0.09, 0.09, 0.095);
const RED_CAP: Mat = mt(mat::PLASTIC, 0.42, 0.03, 0.025);
const BOOT: Mat = mt(mat::RUBBER, 0.024, 0.024, 0.026);
const ARM_STEEL: Mat = mt(mat::STEEL, 0.25, 0.25, 0.26);

// ---------------------------------------------------------------- a lofted grip

/// A grip lofted through rounded-square sections. `frame(t)` gives each
/// section's centre and its across (outboard) axis for t from 0 (foot) to 1
/// (top), its forward axis following as up x across; `sect(t)` its half sizes
/// outboard, inboard, forward and aft. The top is closed with a dome leaning
/// toward `cap`.
pub(super) fn loft(m: &mut Mesh, mm: &Mat, rows: usize, segs: usize, frame: &dyn Fn(f32) -> (Vec3, Vec3, Vec3), sect: &dyn Fn(f32) -> [f32; 4], cap: Vec3, cap_h: f32) {
    let p = 2.6;
    let mut grid: Vec<Vec<SP>> = Vec::new();
    let ring_at = |t: f32, scale: f32, lift: Vec3, along: f32| -> Vec<SP> {
        let (c, side, up) = frame(t);
        let fwd = up.cross(side).normalize();
        let s = sect(t);
        (0..=segs).map(|k| {
            let a = k as f32 / segs as f32 * TAU;
            let (cs, sn) = (a.cos(), a.sin());
            let ex = cs.signum() * cs.abs().powf(2.0 / p);
            let ey = sn.signum() * sn.abs().powf(2.0 / p);
            let x = ex * if cs >= 0.0 { s[0] } else { s[1] };
            let y = ey * if sn >= 0.0 { s[2] } else { s[3] };
            (c + (side * x + fwd * y) * scale + lift, [a * 0.02, along], 0.0)
        }).collect()
    };
    let mut along = 0.0;
    let mut last = frame(0.0).0;
    for i in 0..=rows {
        let t = i as f32 / rows as f32;
        let c = frame(t).0;
        along += (c - last).length();
        last = c;
        grid.push(ring_at(t, 1.0, Vec3::ZERO, along));
    }
    let cap = cap.normalize();
    for (k, (sc, h)) in [(0.82f32, 0.55f32), (0.52, 0.85), (0.0, 1.0)].into_iter().enumerate() {
        grid.push(ring_at(1.0, sc, cap * (cap_h * h), along + 0.004 * (k + 1) as f32));
    }
    m.grid(mm, &grid, true, true);
}

/// A four-way hat switch: a collar, the castellated cap on its stem; facing `n`.
fn hat(m: &mut Mesh, c: Vec3, n: Vec3, r: f32, mm: &Mat) {
    let n = n.normalize();
    m.lathe(&CAP, c, n, &[[r * 1.25, 0.0], [r * 1.25, r * 0.30], [r * 1.05, r * 0.42], [r * 0.45, r * 0.42]], 14, false);
    m.lathe(mm, c + n * (r * 0.42), n, &[[r * 0.9, 0.0], [r * 0.9, r * 0.45], [r * 0.7, r * 0.62], [0.0, r * 0.66]], 12, false);
    // the four ribs that tell the thumb which way it is pushing
    let u = n.any_orthonormal_vector();
    for k in 0..4 {
        let d = Quat::from_axis_angle(n, k as f32 * PI * 0.5) * u;
        m.rbox(mm, c + n * (r * 0.95) + d * (r * 0.62), Vec3::new(r * 0.16, r * 0.16, r * 0.30), r * 0.07, Quat::from_rotation_arc(Vec3::Z, d));
    }
}

/// A round push button in a raised collar, facing `n`.
fn button(m: &mut Mesh, c: Vec3, n: Vec3, r: f32, mm: &Mat) {
    let n = n.normalize();
    m.lathe(&CAP, c, n, &[[r * 1.35, 0.0], [r * 1.35, r * 0.35], [r * 1.12, r * 0.55], [r * 1.02, r * 0.55]], 14, false);
    m.lathe(mm, c + n * (r * 0.2), n, &[[r, 0.0], [r, r * 0.45], [r * 0.82, r * 0.68], [0.0, r * 0.74]], 14, false);
}

// ---------------------------------------------------------------- the side-stick

/// The grip's axis: it leans forward about 14 degrees and in toward the
/// pilot about 8 (estimates from photographs of the right console).
fn stick_axes() -> (Vec3, Vec3, Vec3) {
    let up = Vec3::new(-0.14, 1.0, -0.25).normalize();
    let side = (Vec3::X - up * up.x).normalize();
    let fwd = up.cross(side).normalize();
    (up, side, fwd)
}
const GRIP_H: f32 = 0.108;
fn grip_base() -> Vec3 {
    STICK + Vec3::Y * 0.034
}
fn grip_frame(t: f32) -> (Vec3, Vec3, Vec3) {
    let (up, side, fwd) = stick_axes();
    // the head leans a little further forward over the fingers
    (grip_base() + up * (GRIP_H * t) + fwd * (0.010 * t * t), side, up)
}
fn grip_sect(t: f32) -> [f32; 4] {
    // across: a slim waist, fuller under the palm, the thumb rest swelling inboard near the top
    let a = 0.0150 + 0.0030 * (t * PI).sin();
    let thumb = 0.0035 * hp_smooth(0.55, 0.80, t) * (1.0 - hp_smooth(0.92, 1.0, t));
    // fore and aft: three finger grooves in front, the palm swell behind, the head overhanging forward
    let grooves = if (0.16..0.70).contains(&t) { -0.0028 * ((t - 0.16) / 0.18 * TAU).cos().max(-0.2) + 0.0006 } else { 0.0 };
    let front = 0.0175 + grooves + 0.011 * hp_smooth(0.74, 0.94, t);
    let back = 0.020 + 0.0075 * (t.min(0.9) / 0.9 * PI).sin() - 0.004 * hp_smooth(0.9, 1.0, t);
    [a, a + thumb, front, back]
}
fn hp_smooth(a: f32, b: f32, x: f32) -> f32 {
    crate::airframe::smoothstep(a, b, x)
}
/// The middle of the head's top face, and the way it faces (tilted back toward the pilot).
fn head_top() -> (Vec3, Vec3) {
    let (up, _, fwd) = stick_axes();
    let n = (up - fwd * 0.30).normalize();
    let (c, _, _) = grip_frame(1.0);
    (c + fwd * 0.004 + n * 0.0058, n)
}

/// The stick's gimbal (pitch) and the grip on it (roll), with its switches.
pub(super) fn stick(b: &mut Builder) {
    // The boot over the gimbal, and its collar.
    let mut boot = Mesh::default();
    let prof: Vec<[f32; 2]> = (0..=10).map(|i| {
        let t = i as f32 / 10.0;
        [0.036 - 0.018 * t + 0.0035 * (i % 2) as f32, t * 0.032]
    }).collect();
    boot.lathe(&BOOT, STICK, Vec3::Y, &prof, 20, true);
    let g = b.add("stick gimbal", G_ENGINE, boot, Anim::hinge(Drive::new(Input::Pitch, 0.09)), STICK, Vec3::X, None);

    let mut m = Mesh::default();
    let (up, side, fwd) = stick_axes();
    // The shaft out of the boot into the grip's foot: a collar with its locking ring.
    m.lathe(&CAP, STICK + Vec3::Y * 0.022, up, &[[0.0125, 0.0], [0.0125, 0.008], [0.0145, 0.0095], [0.0145, 0.0135], [0.012, 0.016]], 18, false);
    for k in 0..6 {
        let a = k as f32 / 6.0 * TAU;
        let d = side * a.cos() + fwd * a.sin();
        m.screw(&SCREW_BLACK, STICK + Vec3::Y * 0.0285 + d * 0.0146, d, 0.0013, 40.0 + k as f32);
    }
    loft(&mut m, &GRIP, 16, 28, &grip_frame, &grip_sect, (up - fwd * 0.30).normalize(), 0.006);
    // A smooth band where the grip meets the head, and the head's rim.
    let (hc, _, _) = grip_frame(0.80);
    m.lathe(&HEAD, hc + fwd * 0.002 - up * 0.002, up, &[[0.0205, 0.0], [0.0215, 0.002], [0.0215, 0.004], [0.0205, 0.006]], 24, true);
    let (top, tn) = head_top();
    // Thumb side (inboard, -side): the display management switch up by the
    // head, the countermeasures switch below it, the nose wheel steering /
    // air refuelling button aft of them.
    let thumb = |t: f32, f: f32| -> Vec3 {
        let (c, _, _) = grip_frame(t);
        let s = grip_sect(t);
        c - side * (s[1] + 0.0008) + fwd * f
    };
    hat(&mut m, thumb(0.80, 0.010), -side + up * 0.25, 0.0042, &CAP);
    hat(&mut m, thumb(0.64, 0.012), -side, 0.0036, &CAP_GREY);
    button(&mut m, thumb(0.70, -0.012), -side - fwd * 0.2, 0.0034, &CAP);
    // Front: the two-stage trigger in its guard, the paddle switch low down.
    let tg = |t: f32| -> Vec3 { let (c, _, _) = grip_frame(t); c + fwd * (grip_sect(t)[2] + 0.002) };
    let trig = hp::catmull(&[tg(0.74) + fwd * 0.002, tg(0.68) + fwd * 0.010, tg(0.60) + fwd * 0.007 - up * 0.002], 4);
    m.tube(&CAP, &trig, &|t| 0.0042 - 0.0012 * t, 10, true);
    let guard = hp::catmull(&[tg(0.80) - fwd * 0.001, tg(0.75) + fwd * 0.020, tg(0.60) + fwd * 0.020, tg(0.53) + fwd * 0.004, tg(0.50) - fwd * 0.002], 4);
    m.tube(&HEAD, &guard, &|_| 0.0022, 8, true);
    let pad = hp::catmull(&[tg(0.40) + fwd * 0.001, tg(0.32) + fwd * 0.011, tg(0.22) + fwd * 0.009], 4);
    m.tube(&CAP_GREY, &pad, &|_| 0.0034, 8, true);
    // The pinky switch low on the outboard side, under the little finger.
    {
        let (c, _, _) = grip_frame(0.20);
        button(&mut m, c + side * (grip_sect(0.20)[0] + 0.0005) + fwd * 0.012, side + fwd * 0.4, 0.0032, &CAP_GREY);
    }
    // The head's moulding line and a placard plate on its back.
    let (hb, _, _) = grip_frame(0.88);
    m.rbox(&HEAD, hb - fwd * (grip_sect(0.88)[3] - 0.0012), Vec3::new(0.007, 0.006, 0.0012), 0.001, Quat::from_mat3(&glam::Mat3::from_cols(side, up, -fwd)));
    let stick = b.add("stick", G_ENGINE, m, Anim::hinge(Drive::new(Input::Roll, -0.10)), STICK, Vec3::Z, Some(g));

    // The switches on its head, each its own piece riding with it.
    let across = |t: f32| (top - tn * 0.0058) + side * t;
    // Weapon release: top left and aft, under the thumb's tip; a red cap in a raised guard ring.
    let wr = across(-0.0085) - fwd * 0.0075;
    let mut w = Mesh::default();
    w.lathe(&CAP, wr, tn, &[[0.0066, 0.0], [0.0066, 0.0045], [0.0056, 0.0050], [0.0052, 0.0030]], 16, false);
    w.lathe(&RED_CAP, wr + tn * 0.0015, tn, &[[0.0047, 0.0], [0.0047, 0.0026], [0.0036, 0.0040], [0.0, 0.0043]], 14, false);
    let k = b.add("weapon release", G_ENGINE, w, Anim::Fixed, STICK, Vec3::X, Some(stick));
    b.pieces[k].hotspot = Some(Hotspot::click(wr + tn * 0.004 - STICK, 0.0068, "fire_missile"));
    // The trim hat: on top, a little forward of the middle.
    let th = across(0.0015) + fwd * 0.0045;
    let mut tm = Mesh::default();
    hat(&mut tm, th, tn, 0.0048, &CAP);
    let k = b.add("trim hat", G_ENGINE, tm, Anim::Fixed, STICK, Vec3::X, Some(stick));
    b.pieces[k].hotspot = Some(Hotspot::wheel(th + tn * 0.004 - STICK, 0.0062, "trim_up", "trim_down"));
    // The target management switch: forward on the head, sloping down to the fingers.
    let tn2 = (tn + fwd * 0.9).normalize();
    let tms = across(-0.0035) + fwd * 0.0205 - tn * 0.0050;
    let mut t = Mesh::default();
    hat(&mut t, tms, tn2, 0.0042, &CAP_GREY);
    let k = b.add("target management switch", G_ENGINE, t, Anim::Fixed, STICK, Vec3::X, Some(stick));
    b.pieces[k].hotspot = Some(Hotspot::click(tms + tn2 * 0.0035 - STICK, 0.0058, "target_lock"));
}

/// The stick's housing on the console and the armrest behind it (part of the consoles).
pub(super) fn stick_housing(m: &mut Mesh) {
    let y = hp::CON_Y + 0.004;
    m.lathe(&hp::GREY_DK, Vec3::new(STICK.x, y, STICK.z), Vec3::Y, &[[0.056, 0.0], [0.056, 0.008], [0.050, 0.012], [0.040, 0.012], [0.040, 0.008], [0.0, 0.008]], 28, false);
    for k in 0..8 {
        let a = k as f32 / 8.0 * TAU + 0.2;
        m.screw(&SCREW_BLACK, Vec3::new(STICK.x + a.cos() * 0.049, y + 0.0105, STICK.z + a.sin() * 0.049), Vec3::Y, 0.0016, 60.0 + k as f32);
    }
    // The armrest: a padded rest on a pedestal, sloping up toward the back,
    // its front end shaped for the wrist (adjustable in the real aircraft).
    let pad = mt(mat::FABRIC, 0.032, 0.033, 0.035).pat(pat::SEAT);
    let tilt = Quat::from_rotation_x(-0.06);
    m.rbox(&hp::GREY_DK, Vec3::new(STICK.x + 0.012, hp::CON_Y + 0.018, STICK.z + 0.25), Vec3::new(0.050, 0.018, 0.120), 0.008, Quat::IDENTITY);
    m.rbox(&pad, Vec3::new(STICK.x + 0.012, hp::CON_Y + 0.047, STICK.z + 0.25), Vec3::new(0.047, 0.013, 0.118), 0.011, tilt);
    m.rbox(&pad, Vec3::new(STICK.x + 0.012, hp::CON_Y + 0.043, STICK.z + 0.115), Vec3::new(0.040, 0.011, 0.022), 0.010, Quat::from_rotation_x(0.35));
    // stitching along the pad's top edges
    for s in [-1.0f32, 1.0] {
        let a = Vec3::new(STICK.x + 0.012 + s * 0.043, hp::CON_Y + 0.0605, STICK.z + 0.14);
        let b = Vec3::new(STICK.x + 0.012 + s * 0.043, hp::CON_Y + 0.0590, STICK.z + 0.36);
        m.tube(&mt(mat::FABRIC, 0.07, 0.07, 0.072), &[a, b], &|_| 0.0009, 4, false);
    }
}

// ---------------------------------------------------------------- the throttles

/// One throttle lever, built standing straight up from its pivot (the
/// animation leans it). Both grips are held in the one left hand: the
/// outboard (left engine) grip under the fingers, the inboard (right engine)
/// grip under the palm and thumb.
fn throttle_mesh(m: &mut Mesh, piv: Vec3, inboard: bool) {
    // The arm up through the slot, with the gate's finger lift.
    m.rbox(&ARM_STEEL, piv + Vec3::Y * 0.16, Vec3::new(0.0045, 0.08, 0.011), 0.003, Quat::IDENTITY);
    m.rbox(&ARM_STEEL, piv + Vec3::Y * (THR_ARM - 0.008), Vec3::new(0.008, 0.010, 0.016), 0.004, Quat::IDENTITY);
    let base = piv + Vec3::Y * THR_ARM;
    let frame = move |t: f32| -> (Vec3, Vec3, Vec3) {
        // a slim neck rising out of the arm, then the head curling forward over the fingers
        let up = Vec3::new(0.0, 1.0, -0.5 * t).normalize();
        (base + Vec3::new(0.0, 0.080 * t, -0.022 * t * t), Vec3::X, up)
    };
    let sect = move |t: f32| -> [f32; 4] {
        // inboard / outboard half widths; the palm swells over the pair's outer faces
        let w = 0.012 + 0.004 * crate::airframe::smoothstep(0.0, 0.6, t);
        let swell = 0.004 * (t * PI).sin();
        let (i, o) = if inboard { (w + swell, w) } else { (w, w + swell) };
        // finger grooves down the front under the overhanging head; the palm's curve behind
        let grooves = 0.0022 * ((t - 0.12) / 0.14 * TAU).cos().max(-0.3) * crate::airframe::smoothstep(0.08, 0.16, t) * (1.0 - crate::airframe::smoothstep(0.48, 0.56, t));
        let front = 0.012 + grooves + 0.016 * crate::airframe::smoothstep(0.45, 0.95, t);
        let back = 0.022 + 0.006 * (t * PI).sin();
        [i, o, front, back]
    };
    loft(m, &GRIP, 16, 26, &frame, &sect, Vec3::new(0.0, 1.0, 0.25), 0.005);
    let (top, _, _) = frame(1.0);
    if inboard {
        // On top: the cursor slew control, a pressure-sensitive nub in its collar.
        let c = top + Vec3::new(0.0, 0.0050, -0.004);
        m.lathe(&CAP, c, Vec3::new(0.0, 1.0, 0.2), &[[0.0060, 0.0], [0.0060, 0.0018], [0.0042, 0.0026], [0.0042, 0.0018]], 14, false);
        m.lathe(&mt(mat::RUBBER, 0.06, 0.06, 0.062).pat(pat::KNURL), c + Vec3::Y * 0.0008, Vec3::new(0.0, 1.0, 0.2), &[[0.0038, 0.0], [0.0038, 0.0022], [0.0026, 0.0040], [0.0, 0.0044]], 12, false);
        // Under the fingers in front: the weapon select switch (a forward-facing hat).
        let (fc, _, _) = frame(0.78);
        hat(m, fc + Vec3::new(0.0, 0.0, -(sect(0.78)[2] + 0.0004)), -Vec3::Z + Vec3::Y * 0.3, 0.0040, &CAP_GREY);
        // A rocker on the back for the radar elevation.
        let (bc, _, _) = frame(0.55);
        m.rbox(&CAP, bc + Vec3::new(0.0, 0.0, sect(0.55)[3] + 0.0012), Vec3::new(0.0050, 0.0080, 0.0020), 0.0015, Quat::IDENTITY);
    } else {
        // The outboard grip: countermeasures dispense and the uncage button under
        // the fingers, the pinky switch at the foot of its front face.
        for (t, r) in [(0.76f32, 0.0040f32), (0.52, 0.0034), (0.26, 0.0032)] {
            let (fc, _, _) = frame(t);
            button(m, fc + Vec3::new(0.0, 0.0, -(sect(t)[2] + 0.0003)), -Vec3::Z + Vec3::Y * 0.2, r, if t > 0.6 { &CAP } else { &CAP_GREY });
        }
        // A hat for the display selection on its outer top corner.
        hat(m, top + Vec3::new(-0.0070, 0.0050, 0.004), Vec3::new(-0.6, 1.0, 0.0), 0.0038, &CAP);
    }
}

/// The throttle levers, and the switches on the inboard grip under the thumb.
pub(super) fn throttles(b: &mut Builder) {
    for (engine, x) in THR_X.into_iter().enumerate() {
        let inboard = engine == 1;
        let pivot = Vec3::new(x, THR_PIVOT.y, THR_PIVOT.z);
        let mut grip = Mesh::default();
        throttle_mesh(&mut grip, pivot, inboard);
        let lever = b.add("throttle", G_ENGINE, grip, Anim::hinge(Drive::new(Input::Throttle, -0.55).offset(0.30)), pivot, Vec3::X, None);
        // The palm's place on the back of the grip, high up (clear of the thumb switches).
        b.pieces[lever].hotspot = Some(Hotspot::wheel(Vec3::new(if inboard { 0.004 } else { -0.004 }, THR_ARM + 0.060, 0.016), 0.015, "throttle_up", "throttle_down"));
        if !inboard {
            continue;
        }
        // Thumb switches on the inboard face (toward the pilot): the speed brake
        // (a slide switch, aft to extend) above, the communications hat below.
        let face_x = x + 0.0175 + 0.0016;
        let sb = Vec3::new(face_x, THR_PIVOT.y + THR_ARM + 0.062, THR_PIVOT.z - 0.006);
        let mut m = Mesh::default();
        m.rbox(&CAP, sb - Vec3::X * 0.0010, Vec3::new(0.0012, 0.0065, 0.0105), 0.0008, Quat::IDENTITY);
        let mut knob = Mesh::default();
        knob.rbox(&CAP_GREY, sb + Vec3::X * 0.0018, Vec3::new(0.0022, 0.0055, 0.0040), 0.0014, Quat::IDENTITY);
        for k in 0..3 {
            knob.rbox(&CAP, sb + Vec3::new(0.0042, 0.0, -0.0022 + k as f32 * 0.0022), Vec3::new(0.0004, 0.0048, 0.0005), 0.0002, Quat::IDENTITY);
        }
        b.pieces[lever].mesh.append(&m);
        let k = b.add("speed brake switch", G_ENGINE, knob, Anim::slide(Drive::new(Input::Speedbrake, 0.0065).offset(-0.0035), Vec3::Z), sb, Vec3::X, Some(lever));
        b.pieces[k].hotspot = Some(Hotspot::click(Vec3::X * 0.004, 0.0068, "speedbrake"));
        let cm = Vec3::new(face_x - 0.0005, THR_PIVOT.y + THR_ARM + 0.032, THR_PIVOT.z + 0.004);
        let mut c = Mesh::default();
        hat(&mut c, cm, Vec3::X, 0.0042, &CAP);
        let k = b.add("comm switch", G_ENGINE, c, Anim::Fixed, cm, Vec3::X, Some(lever));
        b.pieces[k].hotspot = Some(Hotspot::hold(Vec3::X * 0.0045, 0.0068, "atc_talk"));
    }
}

/// The quadrant the levers stand in: the slot plate, the detent legends, the friction lever.
pub(super) fn quadrant(m: &mut Mesh, z0: f32, z1: f32) {
    let y = hp::CON_Y;
    let (x0, x1) = (THR_X[0] - 0.030, THR_X[1] + 0.030);
    let (cx, cz) = ((x0 + x1) * 0.5, (z0 + z1) * 0.5);
    m.rbox(&hp::BLK, Vec3::new(cx, y + 0.010, cz), Vec3::new((x1 - x0) * 0.5, 0.010, (z1 - z0) * 0.5), 0.006, Quat::IDENTITY);
    let f = crate::aircraft::b747::deck::Face::new(Vec3::new(0.0, y + 0.0201, 0.0), Vec3::X, -Vec3::Z);
    for x in THR_X {
        // the slot, its brush seal
        m.rbox(&mt(mat::BLACK, 0.004, 0.004, 0.004), Vec3::new(x, y + 0.0203, -5.595), Vec3::new(0.0048, 0.0004, 0.085), 0.0003, Quat::IDENTITY);
        m.rbox(&mt(mat::FABRIC, 0.02, 0.02, 0.022), Vec3::new(x, y + 0.0206, -5.595), Vec3::new(0.0012, 0.0005, 0.083), 0.0002, Quat::IDENTITY);
    }
    // Detents along the outboard edge: OFF (aft, past the idle gate), IDLE, MIL, AB (forward).
    for (z, s) in [(-5.505f32, "OFF"), (-5.545, "IDLE"), (-5.625, "MIL"), (-5.665, "AB")] {
        hp::word(m, &f, x0 + 0.010, -z, 0.0034, s);
        m.rbox(&hp::INK, Vec3::new(x0 + 0.020, y + 0.0205, z), Vec3::new(0.0035, 0.0003, 0.0005), 0.0002, Quat::IDENTITY);
    }
    // The friction lever inboard, and the screws holding the plate.
    m.rbox(&hp::KNOB, Vec3::new(x1 - 0.008, y + 0.026, -5.47), Vec3::new(0.004, 0.006, 0.016), 0.003, Quat::from_rotation_x(0.3));
    for (dx, dz) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        m.screw(&SCREW_BLACK, Vec3::new(cx + dx * ((x1 - x0) * 0.5 - 0.006), y + 0.0202, cz + dz * ((z1 - z0) * 0.5 - 0.006)), Vec3::Y, 0.0018, dx + dz * 3.0);
    }
}
