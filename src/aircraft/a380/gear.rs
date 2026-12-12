//! The landing gear: the steerable twin-wheel nose gear retracting forward
//! into its well under the flight deck; the two four-wheel wing gears
//! retracting sideways inboard into the belly fairing; the two six-wheel
//! body gears retracting aft into the fairing behind them, their aft axles
//! steering; every gear's doors.
//!
//! References [AC = Airbus, *A380 Aircraft Characteristics*, rev. Dec 01/25,
//! PDF pages]: the gears' layout and parts AC p71-82 (2-9-0: "Wing Landing
//! Gear - General", "Body Landing Gear - General", "Nose Landing Gear -
//! General"): the wing gear's leg with its two-piece side stay and lock
//! stay, the bogie trim actuator, torque and slave links, brake rods; the
//! body gear's leg with its two-piece drag stay (aft of the leg), its
//! steering actuator on the aft axle, its bogie trim actuator; the nose
//! gear's main fitting, drag stay and steering; carbon brakes on every wing
//! gear wheel and on the body gears' forward and centre axles, not the aft
//! ones [pub AC p72]. The doors AC p62-66 (2-7-0): the nose gear's forward
//! doors hinged 0.75 m out, opening 62° for the gear to pass and closing
//! again, its aft doors open 69.2° while it is down; the wing gears' main
//! doors (hydraulic, opening 79° to 0.10-0.25 m off the ground), the body
//! gears' outer and inner doors (99° and 94°). Tyres 1270x455R22 and
//! 1400x530R23 [pub AC p287].
//!
//! Estimates: every part's size and shape, the stays' anchors, the bogies'
//! tilt in the air (the front axle up, so the aft wheels touch first) and
//! how they are trimmed to stow, the leg-mounted doors, the wing gear's
//! outer door over its bay in the wing (with a notch the leg passes through,
//! stopping at the inboard flap's nose)
//! and where every hinge is beyond the AC's few figures.
//!
//! The wing gear's wheels lie flat in their bay when stowed (the leg turns
//! about a fore-and-aft axis and the bogie has no joint to roll back); the
//! body gear's bogie is trimmed level to lie under the floor behind its leg.
use super::*;
use glam::Quat;

/// The bogies' tilt in the air, the front axle up (rad) [est: 6° and 4°].
pub(super) const WING_TILT: f32 = 0.10;
pub(super) const BODY_TILT: f32 = 0.07;
/// Wheel rims (bead radius, R22 and R23) [pub].
const NOSE_RIM: f32 = 0.279;
const MAIN_RIM: f32 = 0.292;

const STRUT_DARK: Mat = mt(mat::PAINT, 0.42, 0.43, 0.44);
const HOSE: Mat = mt(mat::BLACK, 0.03, 0.03, 0.032);
const PIPE: Mat = mt(mat::STEEL, 0.55, 0.56, 0.58);
const HEAT: Mat = mt(mat::STEEL, 0.30, 0.27, 0.25).x(2.0);

/// How far a gear leg turns to stow (rad) and about which axis.
pub(super) fn stow(pivot: Vec3, axle: Vec3, stowed: Vec3) -> (Vec3, f32) {
    let (a, c) = ((axle - pivot).normalize(), (stowed - pivot).normalize());
    (a.cross(c).normalize(), a.dot(c).clamp(-1.0, 1.0).acos())
}
/// The legs swing over the middle of the gear's travel (as `Plane::pose`'s doors expect).
fn lift(ang: f32) -> Drive {
    Drive::new(Input::Gear, -ang).smooth(0.15, 0.85).offset(ang)
}
/// A door's travel: open while the gear moves, shut at both ends.
fn transit(open: f32) -> Drive {
    Drive::new(Input::Gear, open).pulse(0.0, 0.12, 0.88, 1.0)
}
/// A door's travel: open from when the gear starts down, while it is down.
fn while_down(open: f32) -> Drive {
    Drive::new(Input::Gear, open).smooth(0.0, 0.12)
}

/// A folding stay from its anchor `a` on the airframe to `l` on the leg
/// (gear down): its upper link turns about the anchor, its lower one about
/// the knee, so that up (the leg's point at `ls`) and down the two meet
/// the leg and each other exactly; the knee breaks towards `fold`.
struct Stay {
    a: Vec3,
    k: Vec3,
    l: Vec3,
    ax1: Vec3,
    ang1: f32,
    ax2: Vec3,
    ang2: f32,
}
fn stay(a: Vec3, l: Vec3, ls: Vec3, fold: Vec3) -> Stay {
    let k = a.lerp(l, 0.5);
    let (l1, l2) = ((k - a).length(), (l - k).length());
    let dv = ls - a;
    let dd = dv.length().min(l1 + l2 - 1e-3);
    let e = dv.normalize();
    let p = (l1 * l1 - l2 * l2 + dd * dd) / (2.0 * dd);
    let h = (l1 * l1 - p * p).max(0.0).sqrt();
    let perp = (fold - e * fold.dot(e)).normalize();
    let ks = a + e * p + perp * h;
    let r1 = Quat::from_rotation_arc((k - a).normalize(), (ks - a).normalize());
    let (ax1, ang1) = r1.to_axis_angle();
    let want = r1.inverse() * (ls - ks).normalize();
    let r2 = Quat::from_rotation_arc((l - k).normalize(), want);
    let (ax2, ang2) = r2.to_axis_angle();
    Stay { a, k, l, ax1, ang1, ax2, ang2 }
}
/// The nose gear's drag stay: from the well's roof ahead of the leg to the
/// leg's front, its knee folding up as the leg swings forward [est].
fn nose_stay() -> Stay {
    let (axis, ang) = stow(NOSE_PIVOT, NOSE_AXLE, NOSE_STOWED);
    let down = (NOSE_AXLE - NOSE_PIVOT).normalize();
    let l = NOSE_PIVOT + down * 1.30 + Vec3::NEG_Z * 0.16;
    let ls = NOSE_PIVOT + Quat::from_axis_angle(axis, ang) * (l - NOSE_PIVOT);
    stay(Vec3::new(0.0, by(NOSE_WELL_ANCHOR_H), bz(NOSE_WELL_ANCHOR_D)), l, ls, Vec3::Y)
}
/// The wing gear's side stay: from its anchor in the wing's bay inboard
/// and up, to the leg's inboard lug; its knee breaks outboard as the leg
/// swings in, the two links folding flat in the bay [est].
fn wing_stay() -> Stay {
    let (axis, ang) = stow(WING_PIVOT, WING_AXLE, WING_STOWED);
    let down = (WING_AXLE - WING_PIVOT).normalize();
    let l = WING_PIVOT + down * 1.35 + Vec3::NEG_X * 0.26;
    let ls = WING_PIVOT + Quat::from_axis_angle(axis, ang) * (l - WING_PIVOT);
    stay(Vec3::new(WING_STAY_ANCHOR[0], by(WING_STAY_ANCHOR[1]), WING_PIVOT.z + 0.05), l, ls, Vec3::X)
}
/// The body gear's drag stay: from its anchor over the stowed bogie down
/// and forward to the leg's back; its knee breaks down as the leg swings
/// aft [AC p77; places est].
fn body_stay() -> Stay {
    let (axis, ang) = stow(BODY_PIVOT, BODY_AXLE, BODY_STOWED);
    let down = (BODY_AXLE - BODY_PIVOT).normalize();
    let l = BODY_PIVOT + down * 1.30 + Vec3::Z * 0.28;
    let ls = BODY_PIVOT + Quat::from_axis_angle(axis, ang) * (l - BODY_PIVOT);
    stay(Vec3::new(BODY_PIVOT.x, by(BODY_STAY_ANCHOR[0]), bz(BODY_STAY_ANCHOR[1])), l, ls, Vec3::NEG_Y)
}

/// The stay's two links as meshes (each a pair of arms `w` apart across
/// `across`, joined at the knee by a lock link) and their pieces.
#[allow(clippy::too_many_arguments)]
fn stay_pieces(b: &mut Builder, s: &Stay, across: Vec3, w: f32, r: f32, names: [[&'static str; 2]; 2], legs: [u8; 2], pair: bool) -> (usize, usize) {
    let mut up = Mesh::default();
    for sx in [-1.0f32, 1.0] {
        up.tube(&STRUT, &[s.a + across * (sx * w), s.k + across * (sx * w * 0.35)], &|t| r * (1.0 - 0.25 * t), 10, true);
    }
    up.tube(&STEEL, &[s.a - across * (w + 0.06), s.a + across * (w + 0.06)], &|_| r * 0.9, 10, true);
    up.tube(&STEEL, &[s.k - across * (w * 0.35 + 0.05), s.k + across * (w * 0.35 + 0.05)], &|_| r * 0.7, 10, true);
    let mut lo = Mesh::default();
    lo.tube(&STRUT, &[s.k, s.l], &|t| r * (1.0 - 0.2 * t), 10, true);
    lo.tube(&STEEL, &[s.l - across * 0.09, s.l + across * 0.09], &|_| r * 0.7, 8, true);
    // the lock springs along the lower link
    let side = (s.l - s.k).cross(across).normalize_or_zero();
    lo.tube(&mt(mat::PAINT, 0.75, 0.62, 0.10), &[s.k.lerp(s.l, 0.15) + side * (r * 1.6), s.k.lerp(s.l, 0.6) + side * (r * 1.6)], &|_| r * 0.35, 6, true);
    let (a1, n1, a2, n2) = (s.ang1, s.ax1, s.ang2, s.ax2);
    if pair {
        let (ul, ur) = b.pair(names[0], [G_GEAR, G_GEAR], up, |_| Anim::hinge(lift(a1)), s.a, n1, [None, None]);
        let (ll, lr) = b.pair(names[1], [G_GEAR, G_GEAR], lo, |_| Anim::hinge(lift(a2)), s.k, n2, [Some(ul), Some(ur)]);
        b.role(ul, Role::Gear(legs[0])).role(ur, Role::Gear(legs[1])).role(ll, Role::Gear(legs[0])).role(lr, Role::Gear(legs[1]));
        (ur, lr)
    } else {
        let u = b.add(names[0][1], G_GEAR, up, Anim::hinge(lift(a1)), s.a, n1, None);
        let l = b.add(names[1][1], G_GEAR, lo, Anim::hinge(lift(a2)), s.k, n2, Some(u));
        b.role(u, Role::Gear(legs[1])).role(l, Role::Gear(legs[1]));
        (u, l)
    }
}

/// A wheel pair on an axle (right side, `c` the axle's middle, the wheels
/// `wx` either side): tyres, hubs, the valve, the tyre pressure sensor.
fn wheel_pair(c: Vec3, wx: f32, r: f32, half_w: f32, rim: f32) -> Mesh {
    let mut m = Mesh::default();
    for sx in [-1.0f32, 1.0] {
        let wc = c + Vec3::X * (sx * wx);
        wheel(&mut m, wc, Vec3::X * sx, r, half_w, rim, false);
        // the hub cap and its tyre pressure sensor
        m.lathe(&mt(mat::SATIN, 0.58, 0.59, 0.60), wc + Vec3::X * (sx * half_w * 0.75), Vec3::X * sx, &[[rim * 0.36, 0.0], [rim * 0.34, 0.022], [rim * 0.2, 0.036], [0.0, 0.04]], 18, true);
        m.rbox(&DARK, wc + Vec3::X * (sx * (half_w * 0.75 + 0.03)) + Vec3::Y * 0.03, Vec3::new(0.008, 0.02, 0.015), 0.004, Quat::IDENTITY);
    }
    m
}
/// The axle and, where `brakes`, the carbon brake units inboard of each
/// wheel (they stay with the bogie; the wheels turn round them).
fn axle_parts(m: &mut Mesh, c: Vec3, wx: f32, half_w: f32, rim: f32, brakes: bool) {
    m.tube(&STRUT, &[c - Vec3::X * (wx - half_w * 0.6), c + Vec3::X * (wx - half_w * 0.6)], &|t| 0.085 + 0.02 * (1.0 - (2.0 * t - 1.0).abs()), 14, true);
    if !brakes {
        return;
    }
    for sx in [-1.0f32, 1.0] {
        let inner = c + Vec3::X * (sx * (wx - half_w * 0.95));
        // the heat stack showing through the hub, the piston housing, its pistons
        m.tube(&HEAT, &[inner + Vec3::X * (sx * 0.02), inner + Vec3::X * (sx * (half_w * 1.25))], &|_| rim * 0.80, 24, true);
        m.tube(&STRUT_DARK, &[inner - Vec3::X * (sx * 0.06), inner + Vec3::X * (sx * 0.02)], &|_| rim * 0.66, 20, true);
        for k in 0..7 {
            let a = k as f32 / 7.0 * std::f32::consts::TAU + 0.2;
            let o = Vec3::new(0.0, a.cos(), a.sin()) * (rim * 0.55);
            m.tube(&STRUT_DARK, &[inner + o - Vec3::X * (sx * 0.06), inner + o - Vec3::X * (sx * 0.10)], &|_| 0.024, 8, true);
        }
        // the torque arm down to the brake rod's clevis
        m.rbox(&STRUT_DARK, inner - Vec3::X * (sx * 0.03) + Vec3::new(0.0, -0.10, 0.0), Vec3::new(0.03, 0.16, 0.06), 0.015, Quat::IDENTITY);
    }
}

pub(super) fn gear(b: &mut Builder) {
    nose_gear(b);
    wing_gear(b);
    body_gear(b);
}

// ---------------------------------------------------------------- nose gear

fn nose_gear(b: &mut Builder) {
    let (axis, ang) = stow(NOSE_PIVOT, NOSE_AXLE, NOSE_STOWED);
    let down = (NOSE_AXLE - NOSE_PIVOT).normalize();
    let len = (NOSE_AXLE - NOSE_PIVOT).length();
    // The leg: the trunnion across the well, the main fitting's two arms
    // down to the shock absorber's cylinder, the steering housing at its foot
    // [AC p81]; the lights on its front: two taxi and take-off lights, the
    // runway turn-off lights angled out either side [est].
    let low = NOSE_PIVOT + down * (len - 1.05);
    let mut nl = Mesh::default();
    nl.tube(&STEEL, &[NOSE_PIVOT - Vec3::X * 0.46, NOSE_PIVOT + Vec3::X * 0.46], &|_| 0.075, 14, true);
    for sx in [-1.0f32, 1.0] {
        nl.tube(&STRUT, &[NOSE_PIVOT + Vec3::X * (sx * 0.40), NOSE_PIVOT + down * 0.62 + Vec3::X * (sx * 0.13)], &|t| 0.085 - 0.02 * t, 12, true);
    }
    nl.tube(&STRUT, &[NOSE_PIVOT + down * 0.45, low], &|t| 0.15 - 0.012 * t, 20, true);
    nl.lathe(&STRUT, low - down * 0.08, down, &[[0.15, -0.04], [0.19, -0.03], [0.19, 0.06], [0.16, 0.08]], 20, false);
    // the retraction actuator's lug and the drag stay's fitting on the leg's front
    let fwd = Vec3::NEG_Z;
    nl.rbox(&STRUT, NOSE_PIVOT + down * 1.30 + fwd * 0.16, Vec3::new(0.12, 0.08, 0.07), 0.02, Quat::IDENTITY);
    nl.tube(&STRUT_DARK, &[NOSE_PIVOT + down * 0.25 + Vec3::new(0.18, 0.0, -0.12), NOSE_PIVOT + down * 1.0 + Vec3::new(0.16, 0.0, -0.16)], &|_| 0.06, 10, true);
    let lamp = mt(mat::LAMP, 0.95, 0.93, 0.86).x(lamp::LANDING);
    let lc = NOSE_PIVOT + down * 1.70 + fwd * 0.16;
    nl.rbox(&STRUT, lc, Vec3::new(0.22, 0.09, 0.07), 0.025, Quat::IDENTITY);
    for (sx, out) in [(-1.0f32, 0.0f32), (1.0, 0.0), (-1.0, 1.0), (1.0, 1.0)] {
        let x = sx * if out > 0.0 { 0.20 } else { 0.08 };
        let aim = (fwd + Vec3::X * (sx * out * 0.9) - Vec3::Y * 0.05).normalize();
        let p = lc + Vec3::new(x, if out > 0.0 { -0.01 } else { 0.0 }, -0.075);
        nl.lathe(&mt(mat::STEEL, 0.75, 0.75, 0.76).x(1.0), p - aim * 0.02, aim, &[[0.0, -0.01], [0.05, 0.0], [0.06, 0.02]], 16, true);
        nl.disc(&lamp, p + aim * 0.021, aim, Vec3::Y, 0.055, 16);
    }
    // hydraulic lines down its side
    for dx in [0.20f32, 0.24] {
        nl.tube(if dx < 0.22 { &HOSE } else { &PIPE }, &[NOSE_PIVOT + down * 0.1 + Vec3::new(dx, 0.0, 0.06), low + Vec3::new(dx * 0.9, 0.0, 0.05)], &|_| 0.012, 6, true);
    }
    let leg = b.add("nose leg", G_GEAR, nl, Anim::hinge(lift(ang)), NOSE_PIVOT, axis, None);
    b.role(leg, Role::Gear(0));
    // The steering collar and its two actuators (nose wheel steering) [AC p81].
    let mut st = Mesh::default();
    st.lathe(&STEEL, low + down * 0.02, down, &[[0.165, 0.0], [0.165, 0.14], [0.13, 0.17]], 20, false);
    for sx in [-1.0f32, 1.0] {
        st.tube(&STRUT_DARK, &[low + down * 0.08 + Vec3::new(sx * 0.17, 0.0, 0.05), low + down * 0.08 + Vec3::new(sx * 0.30, 0.0, -0.22)], &|_| 0.045, 10, true);
    }
    let steer = b.add("nose steering", G_GEAR, st, Anim::hinge(Drive::new(Input::Steer, 1.0)), NOSE_AXLE, down, Some(leg));
    b.role(steer, Role::Gear(0));
    // The shock absorber's chromed piston, the axle, the torque links ahead,
    // the towing fitting.
    let mut ol = Mesh::default();
    ol.tube(&CHROME, &[low - down * 0.30, NOSE_AXLE - down * 0.14], &|_| 0.105, 16, true);
    ol.rbox(&STRUT, NOSE_AXLE - down * 0.07, Vec3::new(0.16, 0.11, 0.13), 0.04, Quat::from_rotation_arc(Vec3::NEG_Y, down));
    axle_parts(&mut ol, NOSE_AXLE, NOSE_WHEEL_X, NOSE_TYRE_W * 0.5, NOSE_RIM, false);
    let mid = (low + NOSE_AXLE) * 0.5 + fwd * 0.24;
    ol.tube(&STRUT, &[low + down * 0.16 + fwd * 0.10, mid], &|_| 0.035, 8, true);
    ol.tube(&STRUT, &[mid, NOSE_AXLE - down * 0.18 + fwd * 0.10], &|_| 0.035, 8, true);
    ol.tube(&STEEL, &[mid - Vec3::X * 0.06, mid + Vec3::X * 0.06], &|_| 0.025, 8, true);
    ol.tube(&STEEL, &[NOSE_AXLE + fwd * 0.10 - down * 0.03, NOSE_AXLE + fwd * 0.30 - down * 0.06], &|_| 0.028, 8, true);
    ol.lathe(&STEEL, NOSE_AXLE + fwd * 0.30 - down * 0.06, fwd, &[[0.045, 0.0], [0.045, 0.03], [0.0, 0.04]], 10, true);
    let oleo = b.add("nose oleo", G_GEAR, ol, Anim::slide(Drive::new(Input::Compress(0), 1.0), -down), NOSE_AXLE, Vec3::X, Some(steer));
    b.role(oleo, Role::Gear(0));
    let nw = wheel_pair(NOSE_AXLE, NOSE_WHEEL_X, NOSE_TYRE_R, NOSE_TYRE_W * 0.5, NOSE_RIM);
    let k = b.add("nose wheels", G_GEAR, nw, Anim::hinge(Drive::new(Input::Wheel(0), -1.0)), NOSE_AXLE, Vec3::X, Some(oleo));
    b.role(k, Role::Gear(0));

    // The drag stay: from the well's roof ahead of the leg down to the leg's
    // front, its knee folding up as the leg swings forward [est].
    let s = nose_stay();
    stay_pieces(b, &s, Vec3::X, 0.24, 0.055, [["", "nose drag stay"], ["", "nose drag stay link"]], [0, 0], false);

    // The doors: the forward pair, hinged along the well's sides 0.75 m out,
    // opens 62° for the gear to pass and shuts behind it; the aft pair opens
    // 69.2° and stays open round the leg while it is down [pub AC p62-63].
    let [z0, z1, _, hw] = NOSE_WELL;
    for (a, c, anim, names) in [
        (z0, NOSE_DOOR_SPLIT, transit(62f32.to_radians()), ["left nose door", "right nose door"]),
        (NOSE_DOOR_SPLIT, z1, while_down(69.2f32.to_radians()), ["left aft nose door", "right aft nose door"]),
    ] {
        let dr = belly_door(&|u, v| {
            let z = a + 0.012 + (c - a - 0.024) * u;
            let x = 0.006 + (hw - 0.014) * v;
            Vec3::new(x, skin_bottom(z, x), z)
        });
        let h0 = Vec3::new(hw, skin_bottom(a, hw), a);
        let h1 = Vec3::new(hw, skin_bottom(c, hw), c);
        b.pair(names, [G_ENGINE, G_ENGINE], dr, move |_| Anim::hinge(anim), h0, h1 - h0, [None, None]);
    }
}
/// The nose gear doors' split (body z) [est: AC p62's forward doors about three quarters of the well].
const NOSE_DOOR_SPLIT: f32 = bz(4.55);
/// The nose drag stay's anchor in the well (height, distance from the nose) [est].
const NOSE_WELL_ANCHOR_H: f32 = 4.75;
const NOSE_WELL_ANCHOR_D: f32 = 3.85;

/// A door over a bay, its outer skin following `surf(u, v)` (u, v in
/// 0..1): the outer skin, the primer inside 3 cm in, the edges, the
/// stiffeners inside; it faces down and out.
fn belly_door(surf: &dyn Fn(f32, f32) -> Vec3) -> Mesh {
    let mut m = Mesh::default();
    let (nu, nv) = (16usize, 8usize);
    let at = |u: f32, v: f32, lift: f32| -> SP {
        let p = surf(u, v);
        (p + Vec3::Y * lift, [p.z, p.x], 0.0)
    };
    let skin: Vec<Vec<SP>> = (0..=nu).map(|i| (0..=nv).map(|j| at(i as f32 / nu as f32, j as f32 / nv as f32, -0.004)).collect()).collect();
    let inner: Vec<Vec<SP>> = (0..=nu).map(|i| (0..=nv).map(|j| at(i as f32 / nu as f32, j as f32 / nv as f32, 0.03)).collect()).collect();
    let flip = |rows: &Vec<Vec<SP>>, out: Vec3| -> bool {
        let n = (rows[nu / 2 + 1][nv / 2].0 - rows[nu / 2 - 1][nv / 2].0).cross(rows[nu / 2][nv / 2 + 1].0 - rows[nu / 2][nv / 2 - 1].0);
        n.dot(out) < 0.0
    };
    let out = Vec3::NEG_Y;
    let f = flip(&skin, out);
    // (the scheme's paint, but no skin pattern: plane.wgsl cuts the gear wells
    // out of pattern-FUSE surfaces where these doors lie shut)
    m.grid(&SKIN, &skin, false, f);
    m.grid(&WELL_MAT, &inner, false, !f);
    for e in 0..4 {
        let rows: Vec<Vec<SP>> = (0..=12)
            .map(|i| {
                let t = i as f32 / 12.0;
                let (u, v) = match e { 0 => (t, 0.0), 1 => (t, 1.0), 2 => (0.0, t), _ => (1.0, t) };
                vec![at(u, v, -0.004), at(u, v, 0.03)]
            })
            .collect();
        m.grid(&WELL_MAT, &rows, false, e % 2 == 1);
    }
    for u in [0.2f32, 0.5, 0.8] {
        let pts: Vec<Vec3> = (0..=8).map(|k| surf(u, k as f32 / 8.0) + Vec3::Y * 0.05).collect();
        m.tube(&WELL_MAT, &pts, &|_| 0.018, 5, true);
    }
    m
}

// ---------------------------------------------------------------- wing gear

/// The notch in the wing gear's outer door the leg passes through with the
/// gear down, closed by the door on the leg with it up (d0, d1, x0, x1; its
/// aft edge no further than the inboard flap's nose) [est].
const WING_NOTCH: [f32; 4] = [33.0, 34.0, 4.95, 6.45];
/// The wing gear's main door's hinge (|x|, height) [der AC p64: its tip
/// swings from the fairing's side 4.28 m out to 3.23 m out and 0.10-0.25 m
/// off the ground through 79°].
const WING_DOOR_HINGE: [f32; 2] = [1.83, 2.40];
const WING_DOOR_OPEN: f32 = 79.0;
/// The side stay's anchor in the wing's bay (|x|, height) [est].
const WING_STAY_ANCHOR: [f32; 2] = [4.55, 3.90];

/// The inboard flap's nose (body z) at span station x: the wing gear's bay
/// in the wing stops there (behind it is the flap's own lower skin).
fn flap_nose_z(x: f32) -> f32 {
    if x < FLAPS[0][0] {
        return WING_WELL[1];
    }
    let k = wing_sect(x);
    (k.le.z + (XF_FLAP[0] - 0.012) * k.c * k.cdir.z).min(WING_WELL[1])
}
/// The lower skin of the wing over (x, z) (the wing's own surface).
fn wing_low(x: f32, z: f32) -> f32 {
    super::wing::wing_lower_y(x, z).unwrap_or(by(3.3))
}

fn wing_gear(b: &mut Builder) {
    let (pivot, axle, stowed) = (WING_PIVOT, WING_AXLE, WING_STOWED);
    let (axis, ang) = stow(pivot, axle, stowed);
    let down = (axle - pivot).normalize();
    let len = (axle - pivot).length();
    let legs = [1u8, 2];
    let names = WING_GEAR_NAMES;
    let fwd = Vec3::NEG_Z;
    let inb = Vec3::NEG_X;
    // The leg: the trunnion fore and aft through the pivot with the main
    // fitting's fork down from it, the shock absorber's cylinder, the bogie
    // trim actuator's housing, the hydraulic lines; the fairing door on its
    // outboard side, which shuts the notch in the outer door with it up.
    let low = pivot + down * (len - 1.10);
    let mut leg = Mesh::default();
    leg.tube(&STEEL, &[pivot - axis * 0.62, pivot + axis * 0.62], &|_| 0.11, 14, true);
    for s in [-1.0f32, 1.0] {
        leg.tube(&STRUT, &[pivot + axis * (s * 0.52), pivot + down * 0.85 + axis * (s * 0.12)], &|t| 0.12 - 0.03 * t, 14, true);
    }
    leg.tube(&STRUT, &[pivot + down * 0.55, low], &|t| 0.21 - 0.02 * t, 22, true);
    for t in [0.25f32, 0.55, 0.85] {
        let p = (pivot + down * 0.55).lerp(low, t);
        leg.lathe(&STRUT, p, down, &[[0.20, -0.025], [0.235, -0.02], [0.235, 0.02], [0.20, 0.025]], 20, false);
    }
    leg.lathe(&STRUT, low - down * 0.06, down, &[[0.19, -0.05], [0.25, -0.04], [0.25, 0.05], [0.20, 0.07]], 22, false);
    // the side stay's lug on the leg's inboard side, the lock stay's
    let lug = pivot + down * 1.35 + inb * 0.20;
    leg.rbox(&STRUT, lug, Vec3::new(0.08, 0.12, 0.10), 0.02, Quat::IDENTITY);
    // the bogie trim actuator's cylinder down the leg's front
    leg.tube(&STRUT_DARK, &[low - down * 0.65 + fwd * 0.24, low + fwd * 0.27], &|_| 0.07, 12, true);
    leg.rbox(&STRUT, low - down * 0.7 + fwd * 0.20, Vec3::new(0.06, 0.08, 0.08), 0.02, Quat::IDENTITY);
    for (k, o) in [(0, 0.0f32), (1, 0.05)] {
        let off = Vec3::new(0.22 + o * 0.4, 0.0, 0.10 + o);
        leg.tube(if k == 0 { &HOSE } else { &PIPE }, &[pivot + down * 0.3 + off, low + off * 0.95], &|_| 0.014, 6, true);
    }
    // the fairing door: modelled shut (gear up) over the notch, carried down with the leg
    {
        let back = Quat::from_axis_angle(axis, -ang);
        let [d0, d1, x0, x1] = WING_NOTCH;
        let door = belly_door(&|u, v| {
            let x = x0 + 0.012 + (x1 - x0 - 0.024) * v;
            let (za, zc) = (bz(d0 + 0.012), bz(d1 - 0.012).min(flap_nose_z(x)));
            let z = za + (zc - za) * u;
            Vec3::new(x, wing_low(x, z) - 0.006, z)
        });
        let mut d = door;
        for v in &mut d.v {
            let p = Vec3::from(v.pos);
            v.pos = (pivot + back * (p - pivot)).into();
            v.nrm = (back * Vec3::from(v.nrm)).into();
        }
        // its arms up to the leg
        for t in [0.3f32, 0.7] {
            let (x, z) = (x0 + (x1 - x0) * 0.4, bz(d0 + (d1 - d0) * t));
            let p = Vec3::new(x, wing_low(x, z) + 0.06, z);
            let at = pivot + back * (p - pivot);
            let on = pivot + down * (at - pivot).dot(down).clamp(0.1, 1.0);
            d.tube(&STRUT, &[at, on], &|_| 0.03, 8, true);
        }
        leg.append(&d);
    }
    let (ll, lr) = b.pair(names[0], [G_GEAR, G_GEAR], leg, |_| Anim::hinge(lift(ang)), pivot, axis, [None, None]);
    b.role(ll, Role::Gear(legs[0])).role(lr, Role::Gear(legs[1]));

    // The shock absorber's piston, the torque links aft, the slave links,
    // the bogie's pivot clevis, the brake lines down to the bogie.
    let up = -down;
    let mut ol = Mesh::default();
    ol.tube(&CHROME, &[low - down * 0.35, axle - down * 0.30], &|_| 0.165, 18, true);
    ol.rbox(&STRUT, axle - down * 0.17, Vec3::new(0.20, 0.13, 0.24), 0.05, Quat::from_rotation_arc(Vec3::Y, up));
    let aft = Vec3::Z;
    let mid = (low + axle) * 0.5 + aft * 0.34;
    ol.tube(&STRUT, &[low + down * 0.14 + aft * 0.16, mid], &|_| 0.05, 8, true);
    ol.tube(&STRUT, &[mid, axle - down * 0.34 + aft * 0.15], &|_| 0.05, 8, true);
    ol.tube(&STEEL, &[mid - Vec3::X * 0.08, mid + Vec3::X * 0.08], &|_| 0.032, 10, true);
    ol.tube(&HOSE, &[low + Vec3::new(0.21, 0.0, 0.10) - down * 0.2, low + Vec3::new(0.28, 0.0, 0.12) + down * 0.25, axle - down * 0.32 + Vec3::new(0.18, 0.0, 0.05)], &|_| 0.016, 8, true);
    let (ol_l, ol_r) = b.pair(names[1], [G_GEAR, G_GEAR], ol, |s| Anim::slide(Drive::new(Input::Compress(if s < 0.0 { legs[0] } else { legs[1] }), 1.0), up * Vec3::new(s, 1.0, 1.0)), axle, Vec3::X, [Some(ll), Some(lr)]);
    b.role(ol_l, Role::Gear(legs[0])).role(ol_r, Role::Gear(legs[1]));

    // The bogie: tilted front-up in the air, levelled by the weight, trimmed
    // back level to stow [est]; the beam, two axles with their brakes, the
    // brake rods to the leg, the towing lugs.
    let mut bg = Mesh::default();
    let (f, a) = (WING_AXLES_DZ[0], WING_AXLES_DZ[1]);
    bg.tube(&STRUT, &[axle + Vec3::Z * (f - 0.22), axle + Vec3::Z * (a + 0.22)], &|t| 0.13 + 0.03 * (1.0 - (2.0 * t - 1.0).abs()), 16, true);
    bg.rbox(&STRUT, axle + Vec3::Y * 0.10, Vec3::new(0.16, 0.12, 0.22), 0.04, Quat::IDENTITY);
    for dz in WING_AXLES_DZ {
        let c = axle + Vec3::Z * dz;
        axle_parts(&mut bg, c, WING_WHEEL_X, MAIN_TYRE_W * 0.5, MAIN_RIM, true);
        for sx in [-1.0f32, 1.0] {
            let arm = c + Vec3::new(sx * (WING_WHEEL_X - MAIN_TYRE_W * 0.5 - 0.05), -0.26, 0.0);
            bg.tube(&STEEL, &[arm, axle + Vec3::new(sx * 0.22, 0.28, dz * 0.1)], &|_| 0.026, 8, true);
        }
    }
    for dz in [f - 0.22, a + 0.22] {
        bg.lathe(&STEEL, axle + Vec3::Z * dz, Vec3::Z * dz.signum(), &[[0.11, 0.0], [0.09, 0.04], [0.0, 0.05]], 14, true);
    }
    let (bl, br) = b.pair(
        names[2],
        [G_GEAR, G_GEAR],
        bg,
        |s| {
            let k = if s < 0.0 { legs[0] } else { legs[1] };
            Anim::hinge2(Drive::new(Input::Compress(k), -WING_TILT).smooth(0.0, 0.05).offset(WING_TILT), Drive::new(Input::Gear, WING_TILT).smooth(0.15, 0.85).offset(-WING_TILT))
        },
        axle,
        Vec3::X,
        [Some(ol_l), Some(ol_r)],
    );
    b.role(bl, Role::Gear(legs[0])).role(br, Role::Gear(legs[1]));
    // The wheels, a pair on each axle.
    for (k, dz) in WING_AXLES_DZ.iter().enumerate() {
        let c = axle + Vec3::Z * *dz;
        let wm = wheel_pair(c, WING_WHEEL_X, MAIN_TYRE_R, MAIN_TYRE_W * 0.5, MAIN_RIM);
        let n = if k == 0 { names[3] } else { ["left wing gear aft wheels", "right wing gear aft wheels"] };
        let (wl, wr) = b.pair(n, [G_GEAR, G_GEAR], wm, |s| Anim::hinge(Drive::new(Input::Wheel(if s < 0.0 { legs[0] } else { legs[1] }), -1.0)), c, Vec3::X, [Some(bl), Some(br)]);
        b.role(wl, Role::Gear(legs[0])).role(wr, Role::Gear(legs[1]));
    }

    // The side stay: from its anchor in the bay inboard and up, down to the
    // leg's inboard lug; its knee breaks upward as the leg swings in.
    let s = wing_stay();
    stay_pieces(b, &s, Vec3::Z, 0.16, 0.07, [["left wing gear side stay", "right wing gear side stay"], ["left wing gear side stay link", "right wing gear side stay link"]], legs, true);

    // The main door: the fairing's underside over the bay, from the keel's
    // side out to where the fairing meets the wing, swung down about its
    // hinge inside the bay while the gear moves.
    let (z0, z1) = (WING_WELL[0] + 0.015, WING_WELL[1] - 0.015);
    let t_at = |z: f32, f: &dyn Fn(Vec3) -> f32| -> f32 {
        // the fairing's t (0 its upper edge, 1 the keel) where f, positive at the upper edge, crosses zero
        let (mut a, mut c) = (0.0f32, 1.0f32);
        for _ in 0..30 {
            let m = (a + c) * 0.5;
            if f(fair_pt(z, m)) > 0.0 { a = m } else { c = m }
        }
        (a + c) * 0.5
    };
    let door = belly_door(&|u, v| {
        let z = z0 + (z1 - z0) * u;
        let t_in = t_at(z, &|p| p.x - (WING_WELL[2] + 0.015));
        let y_w = wing_low(FAIRING_HALF_W, z) - 0.01;
        let t_out = t_at(z, &|p| p.y - y_w).min(t_in - 0.05);
        fair_pt(z, t_in + (t_out - t_in) * v)
    });
    let h = Vec3::new(WING_DOOR_HINGE[0], by(WING_DOOR_HINGE[1]), 0.0);
    b.pair(["left wing gear door", "right wing gear door"], [G_GEAR, G_GEAR], door, |_| Anim::hinge(transit(-WING_DOOR_OPEN.to_radians())), h + Vec3::Z * z0, Vec3::Z, [None, None]);
    // The outer door: the bay's floor in the wing, outboard of the fairing,
    // hinged along its outboard edge, the notch for the leg in it [est].
    let x_in = FAIRING_HALF_W + 0.0;
    let x_out = WING_WELL[3] - 0.03;
    let [nd0, nd1, nx0, nx1] = WING_NOTCH;
    let mut od = Mesh::default();
    for (za, zc, xa, xc) in [(WING_WELL[0] + ZN + 0.015, nd0, x_in, x_out), (nd1, WING_WELL[1] + ZN - 0.015, x_in, x_out), (nd0, nd1, x_in, nx0 - 0.01), (nd0, nd1, nx1 + 0.01, x_out)] {
        od.append(&belly_door(&|u, v| {
            let x = xa + (xc - xa) * v;
            let (z0, z1) = (bz(za), bz(zc).min(flap_nose_z(x) - 0.01));
            let z = z0 + (z1 - z0).max(0.0) * u;
            Vec3::new(x, wing_low(x, z), z)
        }));
    }
    let hz = bz(33.5);
    let hinge = Vec3::new(x_out, wing_low(x_out, hz), WING_WELL[0]);
    b.pair(["left wing gear outer door", "right wing gear outer door"], [G_GEAR, G_GEAR], od, |_| Anim::hinge(transit(85f32.to_radians())), hinge, Vec3::Z, [None, None]);
}

// ---------------------------------------------------------------- body gear

/// The body gear's doors: the inner and outer doors split at this |x|, the
/// leg's slot (d0, d1, x0, x1) [est, from AC p65-66: the outer door hinged
/// outboard, the inner door inboard].
const BODY_DOOR_SPLIT: f32 = 2.30;
const BODY_SLOT: [f32; 4] = [35.45, 37.15, 2.30, 2.96];
/// The drag stay's anchor over the stowed bogie, aft of the leg (height, distance from the nose) [est, AC p77].
const BODY_STAY_ANCHOR: [f32; 2] = [4.32, 38.25];

fn body_gear(b: &mut Builder) {
    let (pivot, axle, stowed) = (BODY_PIVOT, BODY_AXLE, BODY_STOWED);
    let (axis, ang) = stow(pivot, axle, stowed);
    let down = (axle - pivot).normalize();
    let len = (axle - pivot).length();
    let legs = [3u8, 4];
    let names = BODY_GEAR_NAMES;
    let aft = Vec3::Z;
    // The leg: the trunnion across, the pintle frame, the outer cylinder, the
    // drag stay's lug at its back, the bogie trim actuator, the lines.
    let low = pivot + down * (len - 1.15);
    let mut leg = Mesh::default();
    leg.tube(&STEEL, &[pivot - Vec3::X * 0.55, pivot + Vec3::X * 0.55], &|_| 0.12, 14, true);
    for s in [-1.0f32, 1.0] {
        leg.tube(&STRUT, &[pivot + Vec3::X * (s * 0.48), pivot + down * 0.80 + Vec3::X * (s * 0.14)], &|t| 0.12 - 0.03 * t, 14, true);
    }
    leg.tube(&STRUT, &[pivot + down * 0.5, low], &|t| 0.23 - 0.02 * t, 22, true);
    for t in [0.2f32, 0.5, 0.8] {
        let p = (pivot + down * 0.5).lerp(low, t);
        leg.lathe(&STRUT, p, down, &[[0.22, -0.025], [0.255, -0.02], [0.255, 0.02], [0.22, 0.025]], 20, false);
    }
    leg.lathe(&STRUT, low - down * 0.06, down, &[[0.21, -0.05], [0.27, -0.04], [0.27, 0.05], [0.22, 0.07]], 22, false);
    let lug = pivot + down * 1.30 + aft * 0.22;
    leg.rbox(&STRUT, lug, Vec3::new(0.12, 0.10, 0.09), 0.02, Quat::IDENTITY);
    leg.tube(&STRUT_DARK, &[low - down * 0.6 - aft * 0.25, low - aft * 0.28], &|_| 0.07, 12, true);
    for (k, o) in [(0, 0.0f32), (1, 0.05)] {
        let off = Vec3::new(0.24 + o * 0.4, 0.0, -0.06 - o);
        leg.tube(if k == 0 { &HOSE } else { &PIPE }, &[pivot + down * 0.3 + off, low + off * 0.95], &|_| 0.014, 6, true);
    }
    let (ll, lr) = b.pair(names[0], [G_GEAR, G_GEAR], leg, |_| Anim::hinge(lift(ang)), pivot, axis, [None, None]);
    b.role(ll, Role::Gear(legs[0])).role(lr, Role::Gear(legs[1]));

    let up = -down;
    let mut ol = Mesh::default();
    ol.tube(&CHROME, &[low - down * 0.35, axle - down * 0.30], &|_| 0.175, 18, true);
    ol.rbox(&STRUT, axle - down * 0.17, Vec3::new(0.22, 0.13, 0.26), 0.05, Quat::from_rotation_arc(Vec3::Y, up));
    let fwd = Vec3::NEG_Z;
    let mid = (low + axle) * 0.5 + fwd * 0.34;
    ol.tube(&STRUT, &[low + down * 0.14 + fwd * 0.16, mid], &|_| 0.05, 8, true);
    ol.tube(&STRUT, &[mid, axle - down * 0.34 + fwd * 0.16], &|_| 0.05, 8, true);
    ol.tube(&STEEL, &[mid - Vec3::X * 0.08, mid + Vec3::X * 0.08], &|_| 0.032, 10, true);
    ol.tube(&HOSE, &[low + Vec3::new(0.23, 0.0, -0.06) - down * 0.2, low + Vec3::new(0.30, 0.0, -0.08) + down * 0.25, axle - down * 0.32 + Vec3::new(0.2, 0.0, -0.05)], &|_| 0.016, 8, true);
    let (ol_l, ol_r) = b.pair(names[1], [G_GEAR, G_GEAR], ol, |s| Anim::slide(Drive::new(Input::Compress(if s < 0.0 { legs[0] } else { legs[1] }), 1.0), up * Vec3::new(s, 1.0, 1.0)), axle, Vec3::X, [Some(ll), Some(lr)]);
    b.role(ol_l, Role::Gear(legs[0])).role(ol_r, Role::Gear(legs[1]));

    // The bogie: the beam, the three axles (brakes on the forward and
    // centre ones), the aft axle's steering actuator, the brake rods. Tilted
    // front-up in the air, levelled by the weight; trimmed level to stow, as
    // the leg swings aft, against the leg's turn.
    let mut bg = Mesh::default();
    let (f, a) = (BODY_AXLES_DZ[0], BODY_AXLES_DZ[2]);
    bg.tube(&STRUT, &[axle + Vec3::Z * (f - 0.22), axle + Vec3::Z * (a + 0.22)], &|t| 0.14 + 0.03 * (1.0 - (2.0 * t - 1.0).abs()), 16, true);
    bg.rbox(&STRUT, axle + Vec3::Y * 0.10, Vec3::new(0.17, 0.12, 0.24), 0.04, Quat::IDENTITY);
    for (k, dz) in BODY_AXLES_DZ.iter().enumerate() {
        let c = axle + Vec3::Z * *dz;
        if k < 2 {
            axle_parts(&mut bg, c, BODY_WHEEL_X, MAIN_TYRE_W * 0.5, MAIN_RIM, true);
            for sx in [-1.0f32, 1.0] {
                let arm = c + Vec3::new(sx * (BODY_WHEEL_X - MAIN_TYRE_W * 0.5 - 0.05), -0.26, 0.0);
                bg.tube(&STEEL, &[arm, axle + Vec3::new(sx * 0.24, 0.28, *dz * 0.1)], &|_| 0.026, 8, true);
            }
        }
    }
    // the aft axle's steering actuator along the beam, its pivot housing
    bg.tube(&STRUT_DARK, &[axle + Vec3::new(0.18, 0.06, 0.4), axle + Vec3::new(0.30, 0.04, a - 0.25)], &|_| 0.06, 10, true);
    bg.lathe(&STRUT, axle + Vec3::Z * a - Vec3::Y * 0.12, Vec3::Y, &[[0.17, 0.0], [0.17, 0.26]], 16, false);
    for dz in [f - 0.22, a + 0.22] {
        bg.lathe(&STEEL, axle + Vec3::Z * dz, Vec3::Z * dz.signum(), &[[0.12, 0.0], [0.10, 0.04], [0.0, 0.05]], 14, true);
    }
    let trim = ang - BODY_TILT;
    let (bl, br) = b.pair(
        names[2],
        [G_GEAR, G_GEAR],
        bg,
        |s| {
            let k = if s < 0.0 { legs[0] } else { legs[1] };
            Anim::hinge2(Drive::new(Input::Compress(k), -BODY_TILT).smooth(0.0, 0.05).offset(BODY_TILT), Drive::new(Input::Gear, -trim).smooth(0.15, 0.85).offset(trim))
        },
        axle,
        Vec3::X,
        [Some(ol_l), Some(ol_r)],
    );
    b.role(bl, Role::Gear(legs[0])).role(br, Role::Gear(legs[1]));
    // the forward and centre wheels; the aft axle, which steers against the nose wheel, and its wheels
    for (k, dz) in BODY_AXLES_DZ.iter().enumerate().take(2) {
        let c = axle + Vec3::Z * *dz;
        let wm = wheel_pair(c, BODY_WHEEL_X, MAIN_TYRE_R, MAIN_TYRE_W * 0.5, MAIN_RIM);
        let n = if k == 0 { names[3] } else { ["left body gear centre wheels", "right body gear centre wheels"] };
        let (wl, wr) = b.pair(n, [G_GEAR, G_GEAR], wm, |s| Anim::hinge(Drive::new(Input::Wheel(if s < 0.0 { legs[0] } else { legs[1] }), -1.0)), c, Vec3::X, [Some(bl), Some(br)]);
        b.role(wl, Role::Gear(legs[0])).role(wr, Role::Gear(legs[1]));
    }
    let ca = axle + Vec3::Z * a;
    let mut ax = Mesh::default();
    axle_parts(&mut ax, ca, BODY_WHEEL_X, MAIN_TYRE_W * 0.5, MAIN_RIM, false);
    ax.rbox(&STRUT, ca + Vec3::Y * 0.02, Vec3::new(0.16, 0.12, 0.15), 0.03, Quat::IDENTITY);
    // (body wheel steering: about 15° against the nose wheel at full lock [est: a quarter of its angle])
    let (al, ar) = b.pair(["left body gear aft axle", "right body gear aft axle"], [G_GEAR, G_GEAR], ax, |s| Anim::hinge(Drive::new(Input::Steer, 0.25 * s)), ca, Vec3::Y, [Some(bl), Some(br)]);
    b.role(al, Role::Gear(legs[0])).role(ar, Role::Gear(legs[1]));
    let wm = wheel_pair(ca, BODY_WHEEL_X, MAIN_TYRE_R, MAIN_TYRE_W * 0.5, MAIN_RIM);
    let (wl, wr) = b.pair(["left body gear aft wheels", "right body gear aft wheels"], [G_GEAR, G_GEAR], wm, |s| Anim::hinge(Drive::new(Input::Wheel(if s < 0.0 { legs[0] } else { legs[1] }), -1.0)), ca, Vec3::X, [Some(al), Some(ar)]);
    b.role(wl, Role::Gear(legs[0])).role(wr, Role::Gear(legs[1]));

    // The drag stay: from its anchor over the stowed bogie down and forward
    // to the leg's back; its knee breaks down as the leg swings aft [AC p77].
    let s = body_stay();
    stay_pieces(b, &s, Vec3::X, 0.22, 0.075, [["left body gear drag stay", "right body gear drag stay"], ["left body gear drag stay link", "right body gear drag stay link"]], legs, true);

    // The doors: the outer door hinged outboard, the inner door inboard, both
    // open while the gear moves; the leg's slot door open while it is down.
    let [w0, w1, wx0, wx1] = BODY_WELL;
    let (z0, z1) = (w0 + 0.015, w1 - 0.015);
    let surf = |z: f32, x: f32| Vec3::new(x, skin_bottom(z, x), z);
    let [s0, s1, sx0, sx1] = [bz(BODY_SLOT[0]), bz(BODY_SLOT[1]), BODY_SLOT[2], BODY_SLOT[3]];
    let mut outer = Mesh::default();
    for (za, zc, xa) in [(z0, s0 - 0.01, BODY_DOOR_SPLIT + 0.01), (s0 - 0.01, s1 + 0.01, sx1 + 0.01), (s1 + 0.01, z1, BODY_DOOR_SPLIT + 0.01)] {
        outer.append(&belly_door(&|u, v| surf(za + (zc - za) * u, xa + (wx1 - 0.015 - xa) * v)));
    }
    let hz = (z0 + z1) * 0.5;
    let ho = surf(hz, wx1) + Vec3::Y * 0.01;
    b.pair(["left body gear door", "right body gear door"], [G_GEAR, G_GEAR], outer, |_| Anim::hinge(transit(95f32.to_radians())), Vec3::new(ho.x, ho.y, z0), Vec3::Z, [None, None]);
    let inner = belly_door(&|u, v| surf(z0 + (z1 - z0) * u, wx0 + 0.015 + (BODY_DOOR_SPLIT - 0.01 - wx0 - 0.015) * v));
    let hi = surf(hz, wx0) + Vec3::Y * 0.01;
    b.pair(["left body gear inner door", "right body gear inner door"], [G_GEAR, G_GEAR], inner, |_| Anim::hinge(transit(-94f32.to_radians())), Vec3::new(hi.x, hi.y, z0), Vec3::Z, [None, None]);
    let slot = belly_door(&|u, v| surf(s0 + (s1 - s0) * u, sx0 + 0.005 + (sx1 - sx0 - 0.01) * v));
    let hs = surf((s0 + s1) * 0.5, sx1) + Vec3::Y * 0.01;
    b.pair(["left body gear leg door", "right body gear leg door"], [G_GEAR, G_GEAR], slot, |_| Anim::hinge(while_down(88f32.to_radians())), Vec3::new(hs.x, hs.y, s0), Vec3::Z, [None, None]);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn posed(m: &Model, gear: f64, comp: f64) -> Vec<glam::Mat4> {
        let mut p = crate::plane::Plane::spawn(&SPEC, 0.6, -2.1, 1000.0, 0.0, 120.0);
        p.gear = gear;
        for (k, c) in p.compress.iter_mut().enumerate().take(5) {
            *c = comp * if k == 0 { NOSE_SQUAT as f64 } else { MAIN_SQUAT as f64 };
        }
        p.pose(&m.pieces)
    }
    fn pts(m: &Model, pose: &[glam::Mat4], name: &str) -> Vec<Vec3> {
        let i = m.pieces.iter().position(|p| p.name == name).unwrap_or_else(|| panic!("no {name}"));
        m.pieces[i].mesh.v.iter().map(|v| pose[i].transform_point3(Vec3::from(v.pos))).collect()
    }
    fn lowest(m: &Model, pose: &[glam::Mat4], name: &str) -> f32 {
        pts(m, pose, name).iter().map(|p| p.y).fold(f32::MAX, f32::min)
    }
    /// How far below the airframe's outer skin a point is (positive: outside, under it).
    fn below_skin(p: Vec3) -> f32 {
        let x = p.x.abs();
        // (outboard of the fairing's near-vertical side, the wing's lower skin)
        if x > FAIRING_HALF_W - 0.06 {
            match super::super::wing::wing_lower_y(x, p.z) {
                Some(y) => y - p.y,
                None => -1.0,
            }
        } else {
            skin_bottom(p.z, x) - p.y
        }
    }

    /// At rest (oleos at their squat) the tyres stand on the ground, the
    /// bogies level; in the air the bogies tilt front-up.
    #[test]
    fn gear_stands_on_the_ground() {
        let m = build();
        let rest = posed(&m, 1.0, 1.0);
        for n in ["nose wheels", "right wing gear wheels", "right wing gear aft wheels", "right body gear wheels", "right body gear centre wheels", "right body gear aft wheels", "left body gear aft wheels"] {
            let lo = lowest(&m, &rest, n);
            println!("{n} at rest: lowest {:.3} m off the ground", lo - by(0.0));
            assert!((lo - by(0.0)).abs() < 0.03, "{n}: {:.3}", lo - by(0.0));
        }
        let air = posed(&m, 1.0, 0.0);
        let f = lowest(&m, &air, "right wing gear wheels");
        let a = lowest(&m, &air, "right wing gear aft wheels");
        assert!(a < f - 0.1, "the wing gear's bogie should hang front-up: fwd {f:.2} aft {a:.2}");
        let f = lowest(&m, &air, "right body gear wheels");
        let a = lowest(&m, &air, "right body gear aft wheels");
        assert!(a < f - 0.15, "the body gear's bogie should hang front-up: fwd {f:.2} aft {a:.2}");
    }

    /// Up, every part of every gear is inside the airframe (over the skin,
    /// in its bay), the doors shut flush; down at rest, the doors clear the
    /// tyres and the ground.
    #[test]
    fn gear_stows_inside_and_doors_clear() {
        let m = build();
        let up = posed(&m, 0.0, 0.0);
        let gear: Vec<&str> = m.pieces.iter().filter(|p| matches!(p.role, Role::Gear(_))).map(|p| p.name).collect();
        let mut worst = (f32::MIN, "", Vec3::ZERO);
        for n in &gear {
            for p in pts(&m, &up, n) {
                let e = below_skin(p);
                if e > worst.0 {
                    worst = (e, n, p);
                }
            }
        }
        println!("stowed: worst {:.3} m below the skin ({} at d {:.2} h {:.2} x {:.2})", worst.0, worst.1, worst.2.z + ZN, worst.2.y + YG, worst.2.x);
        assert!(worst.0 < 0.03, "{} sticks out under the skin by {:.3} m at {:?}", worst.1, worst.0, worst.2);
        // the stowed wheels are in their bays
        for (n, well_box) in [("right wing gear wheels", WING_WELL), ("right wing gear aft wheels", WING_WELL), ("right body gear wheels", BODY_WELL), ("right body gear aft wheels", BODY_WELL)] {
            for p in pts(&m, &up, n) {
                assert!(p.z > well_box[0] - 0.05 && p.z < well_box[1] + 0.05 && p.x.abs() > well_box[2] - 0.05 && p.x.abs() < well_box[3] + 0.05, "{n} stowed outside its bay at {p}");
            }
        }
        for p in pts(&m, &up, "nose wheels") {
            assert!(p.z > NOSE_WELL[0] - 0.03 && p.z < NOSE_WELL[1] + 0.03 && p.x.abs() < NOSE_WELL[3] + 0.03 && p.y < DECK_FLOOR_Y - 0.4, "nose wheels stowed outside their well at {p}");
        }
        // the doors shut flush with gear up and down
        let doors = ["right nose door", "right aft nose door", "right wing gear door", "right wing gear outer door", "right body gear door", "right body gear inner door", "right body gear leg door"];
        for n in doors {
            let e = pts(&m, &up, n).iter().map(|p| below_skin(*p)).fold(f32::MIN, f32::max);
            println!("{n} shut: {e:.3} m proud");
            assert!(e < 0.03, "{n} is not flush shut: {e}");
        }
        let rest = posed(&m, 1.0, 1.0);
        for n in ["right nose door", "right wing gear door", "right wing gear outer door", "right body gear door", "right body gear inner door"] {
            let e = pts(&m, &rest, n).iter().map(|p| below_skin(*p)).fold(f32::MIN, f32::max);
            assert!(e < 0.03, "{n} is not shut with the gear down: {e}");
        }
        // the doors open while the gear moves clear the ground
        let mid = posed(&m, 0.5, 0.0);
        for n in doors {
            let lo = lowest(&m, &mid, n) - by(0.0);
            println!("{n} open: {lo:.2} m off the ground");
            assert!(lo > 0.08, "{n} hits the ground open: {lo}");
        }
        // the wing gear's main door swings to 0.10-0.25 m off the ground [AC p64], covering the fairing's bay out to the wing
        let lo = lowest(&m, &mid, "right wing gear door") - by(0.0);
        assert!((0.08..0.30).contains(&lo), "wing gear door open {lo:.2} m off the ground");
        let span = pts(&m, &up, "right wing gear door").iter().fold((f32::MAX, f32::MIN), |(a, c), p| (a.min(p.x), c.max(p.x)));
        assert!(span.0 < WING_WELL[2] + 0.05 && span.1 > FAIRING_HALF_W - 0.1, "wing gear door covers x {:.2}..{:.2} only", span.0, span.1);
        // the doors that stay open with the gear down clear the tyres
        for (door, wheels) in [("right aft nose door", "nose wheels"), ("right body gear leg door", "right body gear wheels"), ("right body gear leg door", "right body gear centre wheels")] {
            let d = pts(&m, &rest, door);
            let w = pts(&m, &rest, wheels);
            let (dlo, dhi) = d.iter().fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(a, c), p| (a.min(*p), c.max(*p)));
            let clash = w.iter().any(|p| p.x > dlo.x - 0.02 && p.x < dhi.x + 0.02 && p.y > dlo.y - 0.02 && p.y < dhi.y + 0.02 && p.z > dlo.z && p.z < dhi.z);
            assert!(!clash, "{door} hits {wheels}");
            assert!(dlo.y > by(0.0) + 0.2, "{door} drags on the ground");
        }
    }

    /// The stays stay joined to the leg at both ends of the travel.
    #[test]
    fn stays_meet_the_legs() {
        let m = build();
        for gear in [0.0f64, 1.0] {
            let pose = posed(&m, gear, 0.0);
            for (link, leg, s) in [("right wing gear side stay link", "right wing gear leg", wing_stay()), ("right body gear drag stay link", "right body gear leg", body_stay()), ("nose drag stay link", "nose leg", nose_stay())] {
                let i = m.pieces.iter().position(|p| p.name == link).unwrap();
                let j = m.pieces.iter().position(|p| p.name == leg).unwrap();
                let gap = (pose[i].transform_point3(s.l) - pose[j].transform_point3(s.l)).length();
                println!("{link} with gear {gear}: {gap:.3} m from {leg}");
                assert!(gap < 0.03, "{link} parts from {leg} with gear {gear}: {gap}");
            }
        }
    }
}
