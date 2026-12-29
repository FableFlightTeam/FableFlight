//! Northrop Grumman B-2A Spirit: a four-engine, two-crew flying-wing stealth bomber.
//!
//! The airframe is modelled in Blender (`assets/blender/b2.py`, which also
//! saves `b2.blend`) and exported to `assets/b2.bin.gz`: one mesh per piece,
//! with the hinge each one turns about. How the pieces move, what they belong
//! to and what they are to the damage model is set here, by name. Rebuild the
//! asset with
//!
//!   blender -b --factory-startup --python assets/blender/b2.py -- assets
//!
//! The cockpit inside is built here in Rust (`pit.rs`).
//!
//! Bake the projected skin with `python assets/blender/b2_paint.py`.
//!
//! The skin's finish (satin coating, stained exhaust troughs, white gear) is
//! src/shaders/skinb2.wgsl.
//!
//! The figures are the B-2A's (USAF fact sheet, af.mil "B-2 Spirit";
//! Northrop Grumman): 52.43 m (172 ft) across, 21.03 m (69 ft) long, 5.18 m
//! (17 ft) tall, a 477.5 m² (5,140 ft²) wing; 71,700 kg (158,000 lb) empty,
//! 75,750 kg (167,000 lb) of fuel, 152,200 kg (336,500 lb) typical take-off
//! weight, 170,600 kg (376,000 lb) maximum; four General Electric
//! F118-GE-100 of 17,300 lbf (77 kN), no afterburners; high subsonic,
//! 50,000 ft ceiling. The planform (twelve straight edges, all swept 33°),
//! its kinks, the thickness, the control surfaces, the crew hump, the gear:
//! sources and estimates in b2.py's header (Cross, Faber and Telles,
//! Virginia Tech AOE 4124, 2009, for the planform's stations and the centre
//! of gravity; photographs for the rest).
//!
//! Body frame as everywhere: +X right, +Y up, -Z forward, origin at the centre
//! of gravity (10.0 m aft of the nose, 34.8 % of the mean chord).
use super::*;
use crate::airframe::*;
use std::collections::HashMap;

mod pit;

const KT: f64 = 1.0 / 1.94384;

// ---------------------------------------------------------------- geometry (in step with b2.py)

/// Every edge of the planform is swept 33° (its tangent).
const TAN: f32 = 0.649_407_6;
/// The half span (86 ft).
pub(crate) const SPAN: f32 = 26.2128;
/// The trailing edge's kinks (span stations): outer point, outer notch, inner point, inner notch.
const KINK: [f32; 4] = [22.11, 13.62, 5.98, 4.45];
/// The nose is this far ahead of the centre of gravity.
const NOSE: f32 = 10.0;

const fn p1a() -> f32 {
    TAN * (2.0 * SPAN - KINK[0])
}
fn stations() -> [f32; 5] {
    let p1 = p1a();
    let n1 = p1 - TAN * (KINK[0] - KINK[1]);
    let p2 = n1 + TAN * (KINK[1] - KINK[2]);
    let n2 = p2 - TAN * (KINK[2] - KINK[3]);
    [p1, n1, p2, n2, n2 + TAN * KINK[3]]
}
/// The leading edge's station (m aft of the nose) at span station `ax`, and the trailing edge's.
fn le_a(ax: f32) -> f32 {
    TAN * ax
}
fn te_a(ax: f32) -> f32 {
    let [p1, n1, p2, n2, ca] = stations();
    let [y1, y2, y3, y4] = KINK;
    if ax <= y4 {
        ca - TAN * ax
    } else if ax <= y3 {
        n2 + TAN * (ax - y4)
    } else if ax <= y2 {
        p2 - TAN * (ax - y3)
    } else if ax <= y1 {
        n1 + TAN * (ax - y2)
    } else {
        p1 - TAN * (ax - y1)
    }
}
fn chord(ax: f32) -> f32 {
    (te_a(ax) - le_a(ax)).max(0.02)
}

fn tab(t: &[[f32; 2]], x: f32) -> f32 {
    if x <= t[0][0] {
        return t[0][1];
    }
    for w in t.windows(2) {
        if x <= w[1][0] {
            return w[0][1] + (w[1][1] - w[0][1]) * (x - w[0][0]) / (w[1][0] - w[0][0]);
        }
    }
    t[t.len() - 1][1]
}

const TAU: [[f32; 2]; 7] = [[0.0, 0.100], [3.0, 0.104], [6.0, 0.105], [9.0, 0.100], [13.6, 0.090], [20.0, 0.084], [26.2, 0.076]];
/// Washout, degrees.
const TWIST: [[f32; 2]; 4] = [[0.0, 0.0], [7.0, 0.0], [13.6, 1.2], [26.2, 3.0]];
const DROOP: [[f32; 2]; 4] = [[0.0, 0.32], [4.5, 0.30], [7.5, 0.12], [10.0, 0.0]];
const Z_W: f32 = -0.15;
const UPPER: f32 = 0.58;
const D_U: [[f32; 2]; 18] = [
    [0.0, 0.0], [0.8, 0.10], [1.8, 0.18], [2.6, 0.24], [3.1, 0.36], [3.6, 0.55], [4.1, 0.74], [4.6, 0.86], [5.3, 0.94],
    [6.2, 0.95], [8.0, 0.84], [10.0, 0.66], [12.0, 0.50], [14.0, 0.35], [16.0, 0.22], [18.0, 0.10], [19.6, 0.03], [21.1, 0.0],
];
const W_U: [[f32; 2]; 11] = [[0.0, 0.05], [1.0, 0.9], [2.5, 1.40], [4.0, 1.62], [6.0, 1.78], [8.0, 1.95], [11.0, 2.25], [14.0, 2.35], [17.0, 2.1], [19.5, 1.7], [21.1, 1.4]];
const D_L: [[f32; 2]; 9] = [[0.0, 0.0], [1.5, 0.05], [4.0, 0.12], [7.0, 0.18], [10.0, 0.18], [13.0, 0.14], [16.0, 0.08], [19.0, 0.02], [21.1, 0.0]];
const W_L: [[f32; 2]; 6] = [[0.0, 0.4], [2.0, 2.0], [4.0, 2.8], [8.0, 3.3], [16.0, 3.3], [21.1, 2.6]];

/// The section's thickness distribution: a sharp beak on the centreline, the wing's leading edge blunt (b2.py `le_pow`, `fthick`).
fn fthick(u: f32, ax: f32) -> f32 {
    if u <= 0.0 || u >= 1.0 {
        return 0.0;
    }
    if ax <= 2.5 {
        return 3.083 * u.powf(0.62) * (1.0 - u).powf(1.1);
    }
    let p = 0.62 + (0.50 - 0.62) * smoothstep(2.5, 7.0, ax);
    let um = p / (p + 1.1);
    1.0019 / (um.powf(p) * (1.0 - um).powf(1.1)) * u.powf(p) * (1.0 - u).powf(1.1)
}
/// Height of the camber line at span station `ax`, fraction `u` along the chord.
fn mean(ax: f32, u: f32) -> f32 {
    let c = chord(ax);
    Z_W + (u - 0.25) * c * tab(&TWIST, ax).to_radians().tan() - tab(&DROOP, ax) * (1.0 - u / 0.22).max(0.0).powi(2) + 0.04 * smoothstep(0.7, 1.0, u)
}
fn closing(ax: f32, ya: f32) -> f32 {
    smoothstep(0.0, 0.35, ya - le_a(ax))
}
fn body_u(ax: f32, ya: f32) -> f32 {
    let r = ax / tab(&W_U, ya).max(1e-3);
    if r >= 1.0 {
        return 0.0;
    }
    tab(&D_U, ya) * (1.0 - r.powf(2.2)).powf(0.62) * smoothstep(1.0, 0.7, r) * closing(ax, ya)
}
fn body_l(ax: f32, ya: f32) -> f32 {
    let r = ax / tab(&W_L, ya).max(1e-3);
    if r >= 1.0 {
        return 0.0;
    }
    tab(&D_L, ya) * (1.0 - r.powf(3.5)).powf(0.5) * smoothstep(1.0, 0.8, r) * closing(ax, ya)
}
/// The upper skin's height at span station `ax`, `ya` aft of the nose (b2.py `zu`
/// without the engine nacelles and their decks: what the crew compartment and
/// the centreline need).
pub(crate) fn zu(ax: f32, ya: f32) -> f32 {
    let ax = ax.abs();
    let u = ((ya - le_a(ax)) / chord(ax)).clamp(0.0, 1.0);
    mean(ax, u) + UPPER * chord(ax) * tab(&TAU, ax) * fthick(u, ax) + body_u(ax, ya)
}
fn zl(ax: f32, ya: f32) -> f32 {
    let ax = ax.abs();
    let u = ((ya - le_a(ax)) / chord(ax)).clamp(0.0, 1.0);
    mean(ax, u) - (1.0 - UPPER) * chord(ax) * tab(&TAU, ax) * fthick(u, ax) - body_l(ax, ya)
}

/// The right wing's section at a span station, for the flight and damage
/// models: its chord line, washed out toward the tip (the leading edge's
/// droop over the centre body is camber, left to the section's zero-lift angle).
/// (At least 1.2 m of chord out to the tip, about 0.6 m² more a side: on the
/// pointed tip the strips' share of the load (Schrenk's, half the chord's and
/// half an ellipse's) grows without bound as the chord goes to nothing, and
/// the last foot of span would stall the whole wing at 3°.)
pub fn wing_sect(x: f32) -> Sect {
    let x = x.clamp(0.0, SPAN);
    let tw = tab(&TWIST, x).to_radians();
    let c = chord(x).max(1.2);
    let le_y = Z_W - 0.25 * c * tw.tan();
    let cdir = Vec3::new(0.0, tw.sin(), tw.cos());
    Sect { le: Vec3::new(x, le_y, le_a(x) - NOSE), c, cdir, up: Vec3::new(0.0, tw.cos(), -tw.sin()), tf: 1.0 }
}

/// The centre body at station z: top, camber line, bottom.
fn fuse(z: f32) -> (f32, f32, f32) {
    let ya = (z + NOSE).clamp(0.0, stations()[4]);
    (zu(0.0, ya), mean(0.0, ya / chord(0.0)), zl(0.0, ya))
}

/// The pilot's eye (left seat); the mission commander's is its mirror (right seat).
const EYE: Vec3 = Vec3::new(-0.55, 1.42, -4.95);
const EYE2: Vec3 = Vec3::new(0.55, 1.42, -4.95);

// ---------------------------------------------------------------- the model

/// Every piece: name (as in the .blend), breakable group, what it is to the
/// damage model, and the piece it hangs from (listed before it).
const PIECES: &[(&str, usize, Role, Option<&str>)] = &[
    ("crew compartment", G_ENGINE, Role::Other, None),
    ("windows", G_ENGINE, Role::Other, None),
    ("window frames", G_ENGINE, Role::Other, None),
    ("centre body", G_FUSE, Role::Other, None),
    ("left inlet", G_FUSE, Role::Other, None),
    ("right inlet", G_FUSE, Role::Other, None),
    ("left nozzle", G_FUSE, Role::Other, None),
    ("right nozzle", G_FUSE, Role::Other, None),
    ("left aux door 1", G_PROP, Role::Other, None),
    ("left aux door 2", G_PROP, Role::Other, None),
    ("right aux door 1", G_PROP, Role::Other, None),
    ("right aux door 2", G_PROP, Role::Other, None),
    ("beaver tail", G_TAIL, Role::Elevator, None),
    ("left wing", G_LWING, Role::Other, None),
    ("right wing", G_RWING, Role::Other, None),
    // (the inner and middle elevons are the damage model's flaps, the outer its ailerons)
    ("left inner elevon", G_LWING, Role::Flap(0), None),
    ("right inner elevon", G_RWING, Role::Flap(1), None),
    ("left middle elevon", G_LWING, Role::Flap(0), None),
    ("right middle elevon", G_RWING, Role::Flap(1), None),
    ("left outer elevon", G_LWING, Role::Aileron(0), None),
    ("right outer elevon", G_RWING, Role::Aileron(1), None),
    ("left drag rudder upper", G_LWING, Role::Rudder, None),
    ("left drag rudder lower", G_LWING, Role::Rudder, None),
    ("right drag rudder upper", G_RWING, Role::Rudder, None),
    ("right drag rudder lower", G_RWING, Role::Rudder, None),
    ("nose leg", G_GEAR, Role::Gear(0), None),
    ("nose leg plate", G_GEAR, Role::Gear(0), Some("nose leg")),
    ("nose fork", G_GEAR, Role::Gear(0), Some("nose leg")),
    ("nose wheels", G_GEAR, Role::Gear(0), Some("nose fork")),
    ("left main leg", G_GEAR, Role::Gear(1), None),
    ("left main bogie", G_GEAR, Role::Gear(1), Some("left main leg")),
    ("left main wheels fwd", G_GEAR, Role::Gear(1), Some("left main bogie")),
    ("left main wheels aft", G_GEAR, Role::Gear(1), Some("left main bogie")),
    ("right main leg", G_GEAR, Role::Gear(2), None),
    ("right main bogie", G_GEAR, Role::Gear(2), Some("right main leg")),
    ("right main wheels fwd", G_GEAR, Role::Gear(2), Some("right main bogie")),
    ("right main wheels aft", G_GEAR, Role::Gear(2), Some("right main bogie")),
    ("nose door", G_ENGINE, Role::Other, None),
    ("right nose door", G_ENGINE, Role::Other, None),
    // (the wells' frames and lines, and the skin's teeth between them and the doors)
    ("gear bays", G_FUSE, Role::Other, None),
    ("left main door", G_FUSE, Role::Other, None),
    ("right main door", G_FUSE, Role::Other, None),
    // The weapon bays: their fixed parts, doors, rotary launchers and weapons (b2.py `bays`).
    ("left weapon bay", G_FUSE, Role::Other, None),
    ("left bay door inner", G_FUSE, Role::Other, None),
    ("left bay door outer", G_FUSE, Role::Other, None),
    ("left launcher", G_FUSE, Role::Other, None),
    ("left bomb 1", G_FUSE, Role::Other, Some("left launcher")),
    ("left bomb 2", G_FUSE, Role::Other, Some("left launcher")),
    ("left bomb 3", G_FUSE, Role::Other, Some("left launcher")),
    ("left bomb 4", G_FUSE, Role::Other, Some("left launcher")),
    ("left bomb 5", G_FUSE, Role::Other, Some("left launcher")),
    ("left bomb 6", G_FUSE, Role::Other, Some("left launcher")),
    ("left bomb 7", G_FUSE, Role::Other, Some("left launcher")),
    ("left bomb 8", G_FUSE, Role::Other, Some("left launcher")),
    ("right weapon bay", G_FUSE, Role::Other, None),
    ("right bay door inner", G_FUSE, Role::Other, None),
    ("right bay door outer", G_FUSE, Role::Other, None),
    ("right launcher", G_FUSE, Role::Other, None),
    ("right bomb 1", G_FUSE, Role::Other, Some("right launcher")),
    ("right bomb 2", G_FUSE, Role::Other, Some("right launcher")),
    ("right bomb 3", G_FUSE, Role::Other, Some("right launcher")),
    ("right bomb 4", G_FUSE, Role::Other, Some("right launcher")),
    ("right bomb 5", G_FUSE, Role::Other, Some("right launcher")),
    ("right bomb 6", G_FUSE, Role::Other, Some("right launcher")),
    ("right bomb 7", G_FUSE, Role::Other, Some("right launcher")),
    ("right bomb 8", G_FUSE, Role::Other, Some("right launcher")),
];

/// The weapon bays (weapons.rs): two rotary launchers of eight B83-1
/// strategic thermonuclear gravity bombs, the B-2A's primary nuclear load
/// (USAF fact sheet; National Museum of the USAF: 1,100 kg / 2,400 lb,
/// 3.67 m long, 0.457 m body diameter, variable yield up to 1.2 Mt).
/// A launcher turns 45° between weapons; how quickly, how hard it throws them
/// clear, and the bomb's subsonic drag coefficient (~0.22 for its streamlined
/// casing) are estimates. Fuzed for low airburst (~160 m AGL, or contact if
/// released lower) so the fireball interacts dramatically with the surface.
pub const BAY: Bay = Bay {
    name: "B83-1",
    mass: 1100.0,
    // (the launchers' middles 10.2 m aft of the nose: b2.py RLA_A)
    at: 0.2,
    launchers: &["left launcher", "right launcher"],
    weapons: &[
        ("left bomb 1", 0), ("left bomb 2", 0), ("left bomb 3", 0), ("left bomb 4", 0),
        ("left bomb 5", 0), ("left bomb 6", 0), ("left bomb 7", 0), ("left bomb 8", 0),
        ("right bomb 1", 1), ("right bomb 2", 1), ("right bomb 3", 1), ("right bomb 4", 1),
        ("right bomb 5", 1), ("right bomb 6", 1), ("right bomb 7", 1), ("right bomb 8", 1),
    ],
    step: std::f64::consts::FRAC_PI_4,
    rate: 1.0,
    eject: 4.0,
    cd: 0.22,
    area: 0.164,
    power: 12.0,
    yield_kt: 1200.0,
    burst_agl: 160.0,
    // The B83's parachute (nuclearweaponarchive.org/Usa/Weapons/B83.html): a
    // 46 ft (14 m) Kevlar-nylon ribbon canopy on 60 lines, pulled out by
    // three 4 ft pilot chutes, 180 lb in all, slowing the bomb from Mach 0.93
    // to 65 ft/s (20 m/s) "within a few seconds"; rated for release up to
    // Mach 2. Drag area from that descent rate: 2 m g / (rho0 v²) = 2 x 1100
    // x 9.81 / (1.225 x 19.8²) ≈ 44 m². The real weapon's retarded modes are
    // for low-level release, the chute coming out just after it leaves; the
    // game lets a bomb dropped from high fall free first and opens it 1.5 km
    // up (a simplification), so it hangs nose-down for its last ~40 s
    // instead of drifting down for seven minutes.
    chute_area: 44.0,
    chute_agl: 1500.0,
};
/// The B83's parachute, open, for drawing over a falling bomb (weapons.rs
/// `Bomb::chute`): +Z runs from the bomb's tail, where the riser is made
/// fast, out to the canopy. A 14 m (46 ft) ribbon canopy fills out to about
/// two-thirds of that across (typical of ribbon canopies), its ribbons
/// leaving bands of open gaps; 60 lines (drawn as 30) 14 m long gather on a
/// 3 m riser. The orange and white gores follow test-range photographs of
/// parachute-retarded weapons in general; the B83's own colours are an
/// assumption.
pub fn chute_mesh() -> Mesh {
    use std::f32::consts::TAU;
    let orange = mt(mat::SATIN, 0.72, 0.16, 0.035);
    let white = mt(mat::SATIN, 0.74, 0.73, 0.69);
    let cord = mt(mat::SATIN, 0.55, 0.53, 0.47);
    let riser = mt(mat::SATIN, 0.06, 0.06, 0.055);
    let mut m = Mesh::default();
    let (conf, line_len, r_max, depth) = (3.0f32, 14.0f32, 4.7f32, 2.7f32);
    // The canopy's meridian: tucked in at the skirt, widest a little above
    // it, closing on a 0.6 m vent at the crown.
    let (th0, th1) = (-0.35f32, 1.45f32);
    let skirt_r = r_max * th0.cos();
    let skirt_z = conf + (line_len * line_len - skirt_r * skirt_r).sqrt();
    let at = |th: f32, a: f32| {
        let r = r_max * th.cos();
        Vec3::new(r * a.cos(), r * a.sin(), skirt_z + depth * (th.sin() - th0.sin()))
    };
    let nrm = |th: f32, a: f32| Vec3::new(th.cos() * a.cos() * depth, th.cos() * a.sin() * depth, th.sin() * r_max).normalize();
    let (gores, bands, steps) = (30usize, 8usize, 2usize);
    for b in 0..bands {
        // each band of ribbons, with a gap of open slots above it (none at the skirt band's foot)
        let lo = th0 + (th1 - th0) * b as f32 / bands as f32;
        let hi = th0 + (th1 - th0) * (b as f32 + 0.8) / bands as f32;
        for g in 0..gores {
            let mat = if g % 2 == 0 { &orange } else { &white };
            let (a0, a1) = (TAU * g as f32 / gores as f32, TAU * (g + 1) as f32 / gores as f32);
            for side in [1.0f32, -1.0] {
                let base = m.v.len() as u32;
                for i in 0..=steps {
                    let th = lo + (hi - lo) * i as f32 / steps as f32;
                    for a in [a0, a1] {
                        m.push(at(th, a), nrm(th, a) * side, [a * r_max, th * r_max], mat, 0.0);
                    }
                }
                for i in 0..steps as u32 {
                    let k = base + i * 2;
                    if side > 0.0 {
                        m.i.extend([k, k + 1, k + 2, k + 1, k + 3, k + 2]);
                    } else {
                        m.i.extend([k, k + 2, k + 1, k + 1, k + 2, k + 3]);
                    }
                }
            }
        }
    }
    // the radial tapes along the gore seams, over the gaps, and the lines down to the riser
    for g in 0..gores {
        let a = TAU * g as f32 / gores as f32;
        let tape: Vec<Vec3> = (0..=10).map(|i| at(th0 + (th1 - th0) * i as f32 / 10.0, a) + nrm(th0 + (th1 - th0) * i as f32 / 10.0, a) * 0.01).collect();
        m.tube(&cord, &tape, &|_| 0.02, 3, false);
        m.tube(&cord, &[Vec3::new(0.0, 0.0, conf), at(th0, a)], &|_| 0.012, 3, false);
    }
    m.tube(&riser, &[Vec3::ZERO, Vec3::new(0.0, 0.0, conf)], &|_| 0.035, 6, false);
    m
}

/// The bay doors' drag, all four open: each bay's two doors (5.4 by 0.9 m)
/// hanging in the stream and its open cavity, about 2 m² of drag area on the
/// 477.5 m² wing (an estimate).
pub const BAY_CD: f64 = 0.004;

/// How a piece moves. Hinges point so that a positive angle puts a trailing
/// edge down; the gear is modelled down and locked, its doors open, the
/// auxiliary inlet doors shut. A piece's `angle` is how far it turns to stow:
/// the legs swing up, the doors shut; `leg_stow` is the leg's, which a
/// bogie turns back by so that it stows level.
///
/// - The elevons work together for pitch and apart for roll (the inner and
///   middle ones, inboard of the outer wing, with less roll: estimates).
/// - The split drag rudders open on one side for yaw (the upper half up, the
///   lower half down), on both together as the speedbrake.
/// - The nose gear swings aft, the plate on its front going up with it; the mains swing forward.
/// - The gust load alleviation surface (the "beaver tail") follows the pitch command.
/// - The auxiliary inlet doors on the nacelles stand open with the gear down
///   (they are open on the ground and at low speed; tied to the gear here).
fn anim(name: &str, stow: f32, leg_stow: f32) -> Anim {
    let left = name.starts_with("left");
    let s = if left { -1.0 } else { 1.0 };
    let leg = if name.starts_with("nose") { 0 } else if left { 1 } else { 2 };
    if name.contains(" bay door ") {
        // The weapon bay doors: the canopy key's (`stow` is how far each turns to open).
        Anim::hinge(Drive::new(Input::Canopy, stow).smooth(0.0, 1.0))
    } else if name.ends_with(" launcher") {
        Anim::hinge(Drive::new(Input::Launcher(if left { 0 } else { 1 }), 1.0))
    } else if name.ends_with("inner elevon") {
        Anim::hinge2(Drive::new(Input::Aileron(s), 0.18), Drive::new(Input::Elevator, 0.40))
    } else if name.ends_with("middle elevon") {
        Anim::hinge2(Drive::new(Input::Aileron(s), 0.28), Drive::new(Input::Elevator, 0.36))
    } else if name.ends_with("outer elevon") {
        Anim::hinge2(Drive::new(Input::Aileron(s), 0.45), Drive::new(Input::Elevator, 0.20))
    } else if name.ends_with("drag rudder upper") || name.ends_with("drag rudder lower") {
        // (the upper half opens trailing edge up: negative)
        let k = if name.ends_with("upper") { -1.0 } else { 1.0 };
        let yaw = if left { Drive::new(Input::Rudder, k * 0.80).smooth(0.0, -1.0) } else { Drive::new(Input::Rudder, k * 0.80).smooth(0.0, 1.0) };
        Anim::hinge2(yaw, Drive::new(Input::Spoiler(0.0), k * 0.75))
    } else if name == "beaver tail" {
        Anim::hinge(Drive::new(Input::Elevator, 0.30))
    } else if name.contains("aux door") {
        Anim::hinge(Drive::new(Input::Gear, -1.25).smooth(0.1, 0.6))
    } else if name.ends_with(" leg") {
        Anim::hinge(Drive::new(Input::Gear, -stow).smooth(0.15, 0.85).offset(stow))
    } else if name.ends_with("main bogie") {
        Anim::turn_slide(Drive::new(Input::Gear, leg_stow).smooth(0.15, 0.85).offset(-leg_stow), Drive::new(Input::Compress(leg), 1.0), Vec3::Y)
    } else if name.ends_with(" door") {
        // open before the legs come down, shut once they are up
        Anim::hinge(Drive::new(Input::Gear, -stow).smooth(0.0, 0.2).offset(stow))
    } else if name == "nose fork" {
        Anim::turn_slide(Drive::new(Input::Steer, 1.0), Drive::new(Input::Compress(0), 1.0), Vec3::Y)
    } else if name == "nose wheels" || name.contains("main wheels") {
        Anim::hinge(Drive::new(Input::Wheel(leg), -1.0))
    } else {
        Anim::Fixed
    }
}

pub fn build() -> Model {
    let objs = fa18::load(include_bytes!("../../../assets/b2.bin.gz"), "b2");
    let mut b = Builder::default();
    let mut at: HashMap<&str, usize> = HashMap::new();
    for &(name, group, role, parent) in PIECES {
        let o = objs.get(name).unwrap_or_else(|| panic!("b2 model has no piece called {name:?}"));
        let leg_stow = parent.and_then(|p| objs.get(p)).map_or(0.0, |p| p.angle);
        let k = b.add(name, group, o.mesh.clone(), anim(name, o.angle, leg_stow), o.pivot, o.axis, parent.map(|p| at[p]));
        b.role(k, role);
        if name == "windows" {
            b.pieces[k].glass = true;
        }
        at.insert(name, k);
    }
    bake_ao(&mut b.pieces, &AoBake { vox: 0.08, reach: 3.5, rays: 48, open: &|_, _| false });
    for p in b.pieces.iter_mut().filter(|p| !p.glass && matches!(p.name, "crew compartment" | "centre body" | "left wing" | "right wing" | "beaver tail") || p.name.contains("elevon") || p.name.contains("drag rudder")) {
        even_skin(&mut p.mesh);
    }
    // The cockpit gets its own, much finer bake, shut in by the crew
    // compartment's skin; the light comes in through the windows.
    let mut c = Builder::default();
    pit::build(&mut c);
    let n_pit = c.pieces.len();
    if n_pit > 0 {
        for name in ["crew compartment", "window frames"] {
            if let Some(k) = b.pieces.iter().position(|p| p.name == name) {
                let mut skin = b.pieces[k].mesh.clone();
                skin.i = skin.i.chunks(3).filter(|t| t.iter().all(|&i| { let v = skin.v[i as usize].pos; v[2] > -7.6 && v[2] < -2.4 && v[1] > 0.3 })).flatten().copied().collect();
                c.fixed("skin (occluder)", G_ENGINE, skin);
            }
        }
        bake_ao(&mut c.pieces, &AoBake { vox: 0.014, reach: 1.6, rays: 64, open: &|_, _| false });
        pit::smooth_lining(&mut c);
    }
    let off = b.pieces.len();
    for mut p in c.pieces.into_iter().take(n_pit) {
        p.parent = p.parent.map(|i| i + off);
        b.pieces.push(p);
    }
    Model::finish(b.pieces)
}

/// The skin's baked occlusion, evened out: on its long, barely curved surfaces
/// the rays that skim it catch the bake's own voxels here and there, which on
/// a dark satin aircraft shows as blotches in what it mirrors of the sky. Lifted
/// to where open skin is fully open, and averaged between neighbours.
fn even_skin(m: &mut Mesh) {
    let mut ao: Vec<f32> = m.v.iter().map(|v| (v.col[3] * 1.18).min(1.0)).collect();
    for _ in 0..3 {
        let mut sum = ao.clone();
        let mut n = vec![1.0f32; ao.len()];
        for t in m.i.chunks_exact(3) {
            for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                let (a, b) = (a as usize, b as usize);
                sum[a] += ao[b];
                sum[b] += ao[a];
                n[a] += 1.0;
                n[b] += 1.0;
            }
        }
        for k in 0..ao.len() {
            ao[k] = sum[k] / n[k];
        }
    }
    for (v, a) in m.v.iter_mut().zip(ao) {
        v.col[3] = a;
    }
}

// ---------------------------------------------------------------- the type

/// A main gear: a four-wheel bogie. Track and wheel size are estimates from
/// photographs (none are published); springs and dampers sized for a
/// 42 % share each of 152 t, settling about a third of the oleo's travel.
const fn main_leg(x: f64, name: &'static str, kick: f64) -> Leg {
    Leg {
        at: DVec3::new(x, -3.25, 0.75),
        wheel_r: 0.56,
        travel: 0.45,
        k: 4.0e6,
        c: 6.0e5,
        nf_max: 1.1e7,
        steer: 0.0,
        brakes: true,
        mu: 0.8,
        roll_mu: 0.015,
        brake_mu: 0.55,
        fold_vn: 4.0,
        fold_kick: DVec3::new(0.3, 0.0, kick),
        name,
        // tyre pressure an estimate; anti-skid
        tyre: Tyre { wheels: 4, pressure: 1400.0, caster: 0.0, oleo: true, antiskid: true },
    }
}

/// The surface-element rig (aero.rs). Sources and estimates:
///
/// - the wing from this model's own sections (`wing_sect`), 477.7 m² against
///   the book's 477.5; a thin, reflexed section (its pitching moment about
///   nil: a flying wing trims itself) with about 3° of washout at the tip;
/// - elevons: the inner and middle ones (the `flap` span, no flaps) and the
///   outer one (`Spec::aileron`), about 1.7 m of chord, ±30° (estimates);
///   the beaver tail (the gust load alleviation surface) is left out;
/// - no fin: the split drag rudders yaw it by their drag, and its flight
///   control system makes up the directional stability a fin would give.
///   Both stand here as a virtual fin at the drag rudders' station centred on
///   the centre of gravity's height (so it rolls nothing), with the rudder
///   as their command; sideslip held at nil by the flight control system;
/// - the neutral point put where the VT study has it (see `fuse`), and the
///   flying wing's want of directional stability, as fuselage coefficients
///   (estimates);
/// - fly-by-wire: load factor and roll rate commanded, an angle-of-attack
///   limit (estimates; the B-2's control laws are not public);
/// - the sections a little nose-down (cm0), so that the trim stays inside its
///   range from 130 to 300 kt.
///
/// What it does (`--fly-check b2`, 114 t, sea level; 2026-12): stalls power
/// off at 116 kt and 13.9°; trimmed at 11° and 145 kt on the approach;
/// with the sixteen GBU-31s aboard (124.6 t, arcade mode) it stalls at
/// 121 kt and lifts off after 2.2 km: come in some 7 kt faster with them;
/// the nose comes up at about 150 kt and it lifts off at about 155 kt with
/// full back stick (172 kt with the fly-check's gentler rotation, 2.0 km).
/// No published take-off or approach speeds or field lengths were found to
/// check these against: the 145 kt approach is a commonly quoted figure, the
/// rest follows from the weight, the wing and the gear. Held level at full
/// power down low it runs past its 450 kt limit (an estimate; the B-2's
/// speed limits are not public) into flutter, as the 747 does.
pub static RIG: crate::aero::Rig = crate::aero::Rig {
    wing_foil: crate::aero::Foil2d { cl_a: 6.1, a0: -0.005, cl_max: 1.4, cd0: 0.005, cm0: -0.010 },
    wing_strips: 16,
    oswald: 0.85,
    elevons: true,
    // (The beaver tail left out: on the centre body's 15-21 m chord the lift a
    // short surface adds acts near half chord, by the centre of gravity, so it
    // pitches little; it eases gusts.)
    flap: crate::aero::Ctrl { span: [6.25, 13.45], chord: 0.15, travel: [0.0, 0.0] },
    aileron_chord_m: 1.7,
    aileron_travel: [0.35, 0.35],
    elevator: crate::aero::Ctrl { span: [0.0, 0.0], chord: 0.0, travel: [0.5236, 0.5236] },
    trim: [0.0873, 0.1745],
    fin: crate::aero::Planform { root: DVec3::new(0.0, -2.0, 9.2), tip: DVec3::new(0.0, 2.0, 9.2), chord: [5.0, 5.0], incidence: [0.0, 0.0] },
    rudder: crate::aero::Ctrl { span: [0.0, 4.0], chord: 0.30, travel: [0.5236, 0.5236] },
    // (cm_a: strips each lifting on their own miss the swept wing's outboard
    // loading, which puts its aerodynamic centre further aft than they do: on
    // their own they put the neutral point 0.91 m ahead of the reference CG.
    // This moves it to the VT study's 32.98 ft, 10.05 m aft of the nose, 7 cm
    // ahead of its CG: the relaxed stability the fly-by-wire flies it with.)
    fuse: crate::aero::Fuse { cm_a: -0.33, cn_b: -0.012, cl_b: -0.01, cy_b: -0.06, cl_a: 0.0 },
    eta_tail: 1.0,
    fcs: crate::aero::Fcs { g_law: true, alpha_max: 0.24, roll_rate: 0.6, beta_cmd: 0.05, speed_hold: 1.5, flare_alpha: 0.10, ..crate::aero::Fcs::NONE },
    // (The model's origin on `Spec::mac`: the CG lies 0.12 m behind it.)
    datum: 0.348,
    ..crate::aero::Rig::BASE
};

pub static SPEC: Spec = Spec {
    id: 14,
    name: "B-2A Spirit",
    keys: &["b2", "b-2", "b2a", "b-2a", "spirit"],
    blurb: "Four-engine flying-wing stealth bomber, 110 t. Fly-by-wire, no tail and no flaps: split drag rudders yaw it, / opens them as a speedbrake. 145 kt approach. C twice for the mission commander's seat. Canopy key: bomb bay doors; in arcade mode, sixteen B83-1 nuclear bombs aboard: 3 arms, 5 drops one.",
    origin: None,
    ext: None,
    still: include_bytes!("../../../assets/aircraft/b2.png"),
    paint: Some(Paint {
        jpg: include_bytes!("../../../assets/b2_paint.jpg"),
        views: 4, span: 54.0, length: 54.0, centre: [-0.515, 0.0],
        relief: 3.0, sheen: 0.0,
    }),
    build,
    groups: [("centre body", 30_000.0), ("tail", 1_200.0), ("left wing", 16_000.0), ("right wing", 16_000.0), ("crew compartment", 3_500.0), ("inlet doors", 160.0), ("gear", 4_800.0)],
    span: SPAN,
    wing_sect,
    fuse,
    aileron: [13.8, 18.15],
    tank: [2.0, 20.0],
    tail: Tail {
        // (No fin and no tailplane: the hump over the crew stands in for a fin
        // top, the beaver tail and the trailing edge's inner points for a scraped tail.)
        fin_y0: 0.2,
        fin_h: 0.3,
        rudder_y0: 0.2,
        rudder_h: 0.2,
        stab_root: 4.0,
        elev_root: 4.0,
        break_z: [7.0, 9.0],
        fin_base: DVec3::new(0.0, 0.2, 9.0),
        fin_tip: DVec3::new(0.0, 1.99, -4.0),
        stab_tip: DVec3::new(5.98, -0.12, 9.13),
    },
    eye: EYE,
    eye2: Some(EYE2),
    sees_inside: pit::sees_inside,
    hotspots: &[],
    contacts: &[
        ([0.0, -0.43, -9.7], Part::Nose),
        ([0.0, -0.77, -9.0], Part::Nose),
        ([0.0, 0.31, -9.0], Part::Nose),
        ([0.0, -0.97, -7.0], Part::Belly),
        ([0.0, -1.12, -5.0], Part::Belly),
        ([0.0, -1.21, -3.0], Part::Belly),
        ([0.0, -1.17, 0.0], Part::Belly),
        ([0.0, -0.90, 4.0], Part::Belly),
        ([0.0, -0.46, 8.0], Part::Belly),
        ([-3.0, -0.91, 0.0], Part::Belly),
        ([3.0, -0.91, 0.0], Part::Belly),
        ([-4.1, -0.81, 0.0], Part::Belly),
        ([4.1, -0.81, 0.0], Part::Belly),
        ([-1.6, 0.89, -5.0], Part::Side),
        ([1.6, 0.89, -5.0], Part::Side),
        ([-6.1, 0.76, 0.0], Part::Side),
        ([6.1, 0.76, 0.0], Part::Side),
        ([0.0, 1.90, -5.0], Part::Roof),
        ([0.0, 1.97, -3.0], Part::Roof),
        ([0.0, 1.68, 0.0], Part::Roof),
        ([0.0, 1.08, 4.0], Part::Roof),
        ([-4.1, 1.26, -1.0], Part::Roof),
        ([4.1, 1.26, -1.0], Part::Roof),
    ],
    // under the trailing edge's middle, back to the beaver tail's tip
    tail_pts: &[[0.0, -0.34, 9.0], [0.0, -0.16, 10.5], [0.0, -0.11, 11.0]],
    wing_st: [5.0 / SPAN, 9.0 / SPAN, 13.5 / SPAN, 18.5 / SPAN, 24.0 / SPAN],
    hard: [
        DVec3::new(0.0, -0.43, -10.0),
        DVec3::new(-26.17, -0.15, 7.0),
        DVec3::new(26.17, -0.15, 7.0),
        DVec3::new(0.0, -0.11, 11.03),
        DVec3::new(0.0, 1.99, -4.0),
        DVec3::new(0.0, -1.21, -3.0),
        DVec3::new(4.1, -0.81, 0.0),
    ],
    gear: &[
        Leg {
            at: DVec3::new(0.0, -3.25, -5.20),
            wheel_r: 0.43,
            travel: 0.40,
            k: 1.5e6,
            c: 2.2e5,
            nf_max: 3.5e6,
            steer: 1.0,
            brakes: false,
            mu: 0.8,
            roll_mu: 0.015,
            brake_mu: 0.0,
            fold_vn: 3.8,
            fold_kick: DVec3::new(-0.4, 0.0, 0.0),
            name: "NOSE GEAR",
            tyre: Tyre { wheels: 2, pressure: 1100.0, caster: 0.0, oleo: true, antiskid: true },
        },
        main_leg(-6.10, "LEFT MAIN GEAR", 0.3),
        main_leg(6.10, "RIGHT MAIN GEAR", -0.3),
    ],
    hull: Hull { k: 8.0e6, c: 1.2e6, nf_max: 1.6e7, drag: 4.0e5 },
    hole: Hole { fus: [2.3, 1.45, 0.3, 1.0], wing: [Z_W, 0.0, 0.70, 0.12], stab: [0.0, 0.0, 0.0], fin: [0.2, 0.3, 0.05, 0.03], pods: [[0.0; 3]; 2] },
    // 71,700 kg empty, two crew and half its fuel, its bays empty: in arcade
    // mode, where the weapons work, the sixteen GBU-31s (14.8 t, `BAY`) are
    // aboard until dropped (weapons.rs). With them and the tanks full it is
    // near the book's 152,200 kg typical take-off weight (170,600 kg maximum).
    mass: 109_800.0,
    // 75,750 kg (167,000 lb); four F118s: about 0.25 kg/s each idling and 1.45
    // at full thrust (a specific consumption of 0.68 lb/lbf/h, estimated for
    // a low-bypass turbofan of this class; no published figure).
    fuel_kg: 75_750.0,
    fuel_flow: [1.0, 5.8, 5.8],
    payload: [200.0, 300.0, 0.0],
    // The mean chord, 12.49 m, its leading edge 5.65 m aft of the nose: the
    // model's origin, 10.0 m aft of the nose, is at 34.8 % (`RIG.datum`); the
    // centre of gravity at the VT study's estimate, 33.2 ft (10.12 m), 35.8 %,
    // with the neutral point at 32.98 ft (limits: estimates).
    mac: 12.49,
    cg: [0.358, 0.30, 0.38],
    fuel_arm: 0.0,
    // Pitch, yaw, roll: estimates. A flying wing's mass lies along its span:
    // radii of gyration of about 0.19 of the length in pitch, 0.21 of the
    // span in roll.
    inertia: DVec3::new(1.9e6, 1.45e7, 1.25e7),
    wing_area: 477.5,
    b: 52.43,
    // Aspect ratio 5.76, swept 33°: a clean, efficient wing (lift over drag
    // near 22 at best: an estimate; the real figure is not public).
    cl0: 0.02,
    cl_a: 3.9,
    cd0: 0.0075,
    k_ind: 0.065,
    cd_gear: 0.022,
    cd_flap: [0.0, 0.0],
    flap_cl: 0.0,
    stall_alpha: 0.30,
    stall_flap: 0.0,
    stall_slat: 0.0,
    alpha_trim: 0.24,
    mcrit: 0.84,
    cd_wave: 0.0,
    // the drag rudders, both sides open together
    spoiler_cd: 0.035,
    spoiler_cl: 0.0,
    chute: None,
    canopy_q: None,
    // No flaps.
    flaps: &[0.0],
    vfe: &[1e9],
    flap_rate: 0.5,
    slats_at: 0,
    lever: None,
    gear_rate: 1.0 / 10.0,
    electric_actuators: false,
    // Limits are not public: estimates (high subsonic, Mach 0.95).
    vne: 450.0 * KT,
    mmo: 0.95,
    flutter_v: 520.0 * KT,
    inlet_mach: 0.0,
    dry_mach: 0.0,
    g_limit: 2.6,
    g_break: 4.0,
    fbw_g: 2.5,
    steer_max: 1.0,
    steer_fade: 15.0,
    // Four F118-GE-100s of 17,300 lbf (77 kN) each, a low-bypass turbofan
    // (bypass ratio about 0.87) without afterburner: its lapse with Mach
    // number between a fighter's and an airliner's (estimate). (The boost is
    // the game's own, for arcade mode.)
    engine: Engine::Fan(Fan { n: 4, thrust: 77_000.0, idle: 0.60, idle_thrust: 0.04, n1_rpm: 8_000.0, spool_up: 0.6, spool_down: 0.5, reverse: 0.0, reverser_time: 1.0, boost: 1.08, mach_lapse: [0.45, 0.40], nozzle_z: 5.6 }),
    // (Used only without the rig: an airliner's, quicker in roll.)
    handling: Handling {
        q_ref: 11_000.0,
        a_max: 1.6,
        damp_v: 68.0,
        ad_min: 0.3,
        ad_max: 1.6,
        pitch_k: 3.0,
        pitch_k_lost: 1.0,
        pitch_ctl: 0.25,
        alpha_ctl: 0.2,
        pitch_d: 5.5,
        roll_ctl: 0.8,
        roll_d: 2.75,
        roll_beta: 0.25,
        roll_clean: 0.6,
        yaw_ctl: 0.15,
        yaw_beta: 1.0,
        yaw_d: 2.5,
        dihedral: 0.05,
        adverse: 0.1,
        stall_pitch: 0.3,
        stall_drop: 0.4,
        stall_yaw: 0.6,
    },
    rig: Some(&RIG),
    cruise: 200.0,
    approach: (75.0, 0),
    cam_dist: 62.0,
    shadow_r: 30.0,
    rotor: None,
    floats: false,
    sound: Sound::Jet,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_builds_whole() {
        let m = build();
        let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        for p in &m.pieces {
            assert!(p.mesh.v.iter().all(|v| v.pos.iter().chain(v.nrm.iter()).all(|x| x.is_finite())), "{} has NaNs", p.name);
            assert!(!p.mesh.i.is_empty(), "{} is empty", p.name);
            for v in &p.mesh.v {
                lo = lo.min(Vec3::from(v.pos));
                hi = hi.max(Vec3::from(v.pos));
            }
        }
        // 21.03 m long, 52.43 m across, 5.18 m tall on its wheels.
        let (len, span, top) = (hi.z - lo.z, hi.x - lo.x, hi.y + 3.25);
        println!("{} pieces, length {len:.2} m, span {span:.2} m, height {top:.2} m", m.pieces.len());
        assert!((len - 21.03).abs() < 0.1, "{len}");
        assert!((span - 52.43).abs() < 0.2, "{span}");
        assert!((top - 5.18).abs() < 0.15, "{top}");
        // The planform: its centre chord is the length, and the wing in the
        // flight model is the published area.
        assert!((stations()[4] - 21.03).abs() < 0.01, "{}", stations()[4]);
        let n = 4000;
        let area: f32 = (0..n).map(|i| wing_sect((i as f32 + 0.5) * SPAN / n as f32).c * SPAN / n as f32).sum::<f32>() * 2.0;
        println!("wing area {area:.1} m²");
        assert!((area - 477.5).abs() < 2.0, "{area}");
        // The crew hump stands 2 m over the centre of gravity, as drawn.
        assert!((zu(0.0, 6.0) - 1.99).abs() < 0.02, "{}", zu(0.0, 6.0));
    }

    #[test]
    fn gear_stows_inside_the_skin() {
        let m = build();
        let mut p = crate::plane::Plane::spawn(&SPEC, 0.6, -2.1, 1000.0, 0.0, 120.0);
        p.gear = 0.0;
        let pose = p.pose(&m.pieces);
        for (i, pc) in m.pieces.iter().enumerate().filter(|(_, pc)| pc.name.contains("wheels")) {
            let c = pose[i].transform_point3(pc.pivot);
            let ya = c.z + NOSE;
            println!("{} stowed at {c:?}", pc.name);
            assert!(c.y > zl(c.x, ya) && c.y < zu(c.x, ya), "{} sticks out: {c:?}", pc.name);
        }
    }
}
