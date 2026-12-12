//! The tail: the trimmable horizontal stabiliser with its two elevators a
//! side, the fin with its dorsal fairing and the HF aerial in it, the
//! upper and lower rudders, the hinge fittings in the gaps, the static
//! dischargers, the logo lights, and the spars and ribs a broken tail
//! shows. (The tail cone, the APU and the tail light are the fuselage's.)
//!
//! Every outline is `dims`'s (AC p34-35, see dims.rs). Estimates: the
//! tips' rounding, the dorsal fairing's size, the stabiliser's trim pivot
//! (its rear spar on the centreline) and how far it trims, the hinge
//! fittings' places, the static dischargers' number and places (from
//! photographs of A380 tails: three on each outboard elevator and on the
//! upper rudder, two on the inboard elevators and the lower rudder, two at
//! the fin's tip, one at each stabiliser tip), the logo lights' places
//! (dims LOGO_LIGHT_X) and the HF aerial's (AC p97: in the fin's root).
use super::wing::wick;
use super::*;
use glam::Quat;

/// The tailplane as drawn: `dims::stab_sect`, its tips rounded off [est].
fn render_stab() -> Foil {
    Foil {
        at: Box::new(|s: f32| {
            let mut k = stab_sect(s);
            let x = s.abs();
            let r = 0.35;
            if x > STAB_SPAN - r {
                let u = ((x - (STAB_SPAN - r)) / r).min(1.0);
                let q = 1.0 - (1.0 - u * u).max(0.0).sqrt();
                k.le += k.cdir * (k.c * 0.18 * q);
                k.c -= k.c * 0.30 * q;
                k.tf *= (1.0 - u * u).max(0.03).sqrt();
            }
            k
        }),
        t: STAB_TC,
        camber: 0.0,
    }
}
/// The fin as drawn: `dims::fin_sect`, a rounded cap on top [est].
fn render_fin() -> Foil {
    Foil {
        at: Box::new(|s: f32| {
            let mut k = fin_sect(s);
            let r = 0.28;
            if s > FIN_H - r {
                let u = ((s - (FIN_H - r)) / r).min(1.0);
                let q = 1.0 - (1.0 - u * u).max(0.0).sqrt();
                k.le += k.cdir * (k.c * 0.06 * q);
                k.c -= k.c * 0.10 * q;
                k.tf *= (1.0 - u * u).max(0.03).sqrt();
            }
            k
        }),
        t: FIN_TC,
        camber: 0.0,
    }
}
/// Point and outward normal on a foil's `side` (+1 the side its section's
/// `up` points to). The span and chord tangents' cross product is signed
/// against `up`, so it faces out on the tailplane (span along x, up +y) as
/// on the fin (span along y, up +x).
fn foil_frame(f: &Foil, s: f32, xc: f32, side: f32) -> (Vec3, Vec3) {
    let p = f.pt(s, xc, side, -1.0);
    let ds = f.pt(s + 0.01, xc, side, -1.0) - f.pt(s - 0.01, xc, side, -1.0);
    let dx = f.pt(s, xc + 0.002, side, -1.0) - f.pt(s, (xc - 0.002).max(0.0), side, -1.0);
    let n = ds.cross(dx).normalize_or_zero();
    (p, if n.dot((f.at)(s).up) * side < 0.0 { -n } else { n })
}
/// A hinge fitting in the gap between a surface's rear spar and its control
/// surface's nose: the bracket off the spar, the bearing.
fn hinge_fitting(m: &mut Mesh, f: &Foil, s: f32, xh: f32, axis: Vec3) {
    let a = f.pt(s, xh - 0.02, 0.0, -1.0);
    let c = f.pt(s, xh + 0.006, 0.0, -1.0);
    let k = (f.at)(s);
    let up = k.up;
    m.rbox(&STRUT, (a + c) * 0.5, Vec3::new(0.025, 0.06, (c - a).length() * 0.5 + 0.02), 0.008, Quat::from_mat3(&glam::Mat3::from_cols(up.cross(k.cdir).normalize(), up, k.cdir)));
    m.tube(&STEEL, &[c - axis * 0.04, c + axis * 0.04], &|_| 0.022, 8, true);
}

/// The stabiliser's trim pivot: its rear spar on the centreline [est].
pub(super) fn stab_pivot() -> Vec3 {
    Vec3::new(0.0, by(STAB_ROOT_H), bz(STAB_LE[0] + 0.62 * (STAB_TE[0] - STAB_LE[0])))
}

pub(super) fn tail(b: &mut Builder) {
    let stab = render_stab();
    let fin = render_fin();
    let grey = SKIN.pat(pat::TAIL);
    let ctrl = SKIN.pat(pat::CTRL);
    let one = |_: f32| 1.0;
    let zero = |_: f32| 0.0;
    let (e0, e1) = (ELEVATORS[0][0], ELEVATORS[1][1]);

    // ---- the stabiliser, both halves from inside the tail cone out: the
    // full chord inboard of the elevators and at the tip, open behind the
    // hinge along them; the hinge fittings, the fasteners along the leading
    // edge's joint, the logo lights, the tip's discharger.
    let mut m = Mesh::default();
    for sgn in [1.0f32, -1.0] {
        let segs = [(0.0, e0, 1.0), (e0, e1, ELEV_HINGE - 0.004), (e1, STAB_SPAN, 1.0)];
        for (a, c, x1) in segs {
            let (a, c) = if sgn > 0.0 { (a, c) } else { (-c, -a) };
            let ns = ((c - a).abs() * 2.0).ceil().max(2.0) as usize;
            stab.skin(&mut m, &grey, a, c, ns, &zero, &|_| x1, 22, false);
            if x1 < 1.0 {
                stab.web(&mut m, &WELL_MAT, a, c, ns, &|_| x1);
            }
        }
        stab.cap(&mut m, &grey, sgn * STAB_SPAN, 0.0, 1.0, false);
        stab.cap(&mut m, &WELL_MAT, sgn * e0, ELEV_HINGE - 0.004, 1.0, false);
        stab.cap(&mut m, &WELL_MAT, sgn * e1, ELEV_HINGE - 0.004, 1.0, false);
        for s in [2.4f32, 5.3, 8.3, 8.9, 11.9, 14.6] {
            hinge_fitting(&mut m, &stab, sgn * s, ELEV_HINGE, Vec3::X);
        }
        // fasteners along the leading edge's joint, above and below
        for side in [1.0f32, -1.0] {
            let mut s = 2.2f32;
            while s < STAB_SPAN - 0.4 {
                let (p, n) = foil_frame(&stab, sgn * s, 0.12, side);
                m.screw(&mt(mat::LIVERY, 0.8, 0.8, 0.78), p + n * 0.0008, n, 0.005, s * 7.0 + side);
                s += 0.16;
            }
        }
        // the logo light in the upper skin, shining in and up at the fin [est]
        let (p, n) = foil_frame(&stab, sgn * LOGO_LIGHT_X, 0.22, 1.0);
        m.rbox(&SKIN, p, Vec3::new(0.12, 0.03, 0.09), 0.02, Quat::from_rotation_arc(Vec3::Y, n));
        m.disc(&mt(mat::PAINT, 0.55, 0.56, 0.55), p + n * 0.031, (n + Vec3::X * -sgn * 0.8).normalize(), Vec3::Z, 0.05, 14);
        wick(&mut m, stab.pt(sgn * (STAB_SPAN - 0.12), 0.92, 0.0, -1.0), Vec3::new(sgn * 0.3, 0.0, 1.0));
    }
    // (it trims about its rear spar: leading edge down for nose-up trim [est: half the trimmed angle of attack])
    let sp = stab_pivot();
    let k = b.add("stabiliser", G_TAIL, m, Anim::hinge(Drive::new(Input::Trim, -0.5).offset(0.012)), sp, Vec3::X, None);
    b.role(k, Role::Stab);
    let stab_k = k;

    // ---- the elevators: inboard and outboard a side, each about its hinge
    for (i, s) in ELEVATORS.iter().enumerate() {
        let (s0, s1) = (s[0] + 0.025, s[1] - 0.025);
        let mut el = Mesh::default();
        let ns = ((s1 - s0) * 2.0).ceil() as usize;
        stab.skin(&mut el, &ctrl, s0, s1, ns, &|_| ELEV_HINGE + 0.004, &one, 12, true);
        stab.cap(&mut el, &ctrl, s0, ELEV_HINGE + 0.004, 1.0, true);
        stab.cap(&mut el, &ctrl, s1, ELEV_HINGE + 0.004, 1.0, true);
        let wicks: &[f32] = if i == 0 { &[5.0, 8.0] } else { &[10.4, 12.4, 14.4] };
        for &w in wicks {
            wick(&mut el, stab.pt(w, 1.0, 0.0, -1.0), Vec3::Z);
        }
        let p0 = stab.pt(s0, ELEV_HINGE, 0.0, -1.0);
        let p1 = stab.pt(s1, ELEV_HINGE, 0.0, -1.0);
        let (l, r) = b.pair(ELEVATOR_NAMES[i], [G_TAIL, G_TAIL], el, |_| Anim::hinge(Drive::new(Input::Elevator, -ELEV_MAX_DEG.to_radians())), p0, p1 - p0, [Some(stab_k), Some(stab_k)]);
        b.role(l, Role::Elevator).role(r, Role::Elevator);
    }

    // ---- the fin: below, beside and above the rudders, its cap; the
    // hinge fittings; the fasteners; the dorsal fairing with the HF aerial.
    let (r0, r1) = (RUDDERS[0][0], RUDDERS[1][1]);
    let mut fm = Mesh::default();
    for (a, c, x1) in [(-0.8, r0, 1.0), (r0, r1, RUDDER_HINGE - 0.004), (r1, FIN_H, 1.0)] {
        let ns = ((c - a) * 2.0).ceil().max(2.0) as usize;
        fin.skin(&mut fm, &grey, a, c, ns, &zero, &|_| x1, 26, false);
        if x1 < 1.0 {
            fin.web(&mut fm, &WELL_MAT, a, c, ns, &|_| x1);
        }
    }
    fin.cap(&mut fm, &grey, FIN_H, 0.0, 1.0, false);
    fin.cap(&mut fm, &WELL_MAT, r0, RUDDER_HINGE - 0.004, 1.0, false);
    fin.cap(&mut fm, &WELL_MAT, r1, RUDDER_HINGE - 0.004, 1.0, false);
    let fin_axis = (fin.pt(r1, RUDDER_HINGE, 0.0, -1.0) - fin.pt(r0, RUDDER_HINGE, 0.0, -1.0)).normalize();
    for s in [0.9f32, 3.0, 5.2, 7.1, 7.5, 9.7, 11.9, 13.8] {
        hinge_fitting(&mut fm, &fin, s, RUDDER_HINGE, fin_axis);
    }
    for side in [1.0f32, -1.0] {
        let mut s = 0.5f32;
        while s < FIN_H - 0.4 {
            let (p, n) = foil_frame(&fin, s, 0.12, side);
            fm.screw(&mt(mat::LIVERY, 0.8, 0.8, 0.78), p + n * 0.0008, n, 0.005, s * 5.0 + side);
            s += 0.16;
        }
    }
    // the fin tip's dischargers
    for s in [FIN_H - 0.15, FIN_H - 0.55] {
        wick(&mut fm, fin.pt(s, 0.995, 0.0, -1.0), Vec3::new(0.0, 0.25, 1.0));
    }
    // The dorsal fairing: a low ridge rising off the tail cone's crown into
    // the fin's leading edge [est: about 3 m long, from photographs].
    let fin_le = |s: f32| FIN_LE[0] + (FIN_LE[1] - FIN_LE[0]) * s / FIN_H;
    let top = |d: f32| sec(bz(d)).top - by(FIN_ROOT_H);
    let fillet = Foil {
        at: Box::new(move |s: f32| {
            let u = ((s + 0.4) / 1.6).clamp(0.0, 1.0);
            let le = fin_le(s.max(0.0)) - 3.2 * (1.0 - u).powi(2);
            let te = fin_le(s.max(0.0)) + 2.5;
            Sect { le: Vec3::new(0.0, by(FIN_ROOT_H) + s, bz(le)), c: te - le, cdir: Vec3::Z, up: Vec3::X, tf: 1.25 - 0.45 * u }
        }),
        t: 0.10,
        camber: 0.0,
    };
    let s_lo = top(FIN_LE[0] - 3.2) - 0.35;
    fillet.skin(&mut fm, &grey, s_lo, 1.2, 14, &zero, &one, 20, false);
    // the HF aerial: a dielectric probe forward out of the fairing's root [der AC p97]
    let hp = fillet.pt(s_lo + 0.45, 0.0, 0.0, -1.0);
    fm.lathe(&mt(mat::PAINT, 0.70, 0.70, 0.68), hp + Vec3::Z * 0.25, Vec3::NEG_Z, &[[0.06, 0.0], [0.055, 0.30], [0.035, 0.52], [0.0, 0.60]], 14, true);
    let k = b.fixed("fin", G_TAIL, fm);
    b.role(k, Role::Stab);

    // ---- the rudders, lower and upper, each about the fin's hinge line
    for (i, s) in RUDDERS.iter().enumerate() {
        let (s0, s1) = (s[0] + 0.025, s[1] - 0.025);
        let mut ru = Mesh::default();
        let ns = ((s1 - s0) * 2.0).ceil() as usize;
        fin.skin(&mut ru, &ctrl, s0, s1, ns, &|_| RUDDER_HINGE + 0.004, &one, 12, true);
        fin.cap(&mut ru, &ctrl, s0, RUDDER_HINGE + 0.004, 1.0, true);
        fin.cap(&mut ru, &ctrl, s1, RUDDER_HINGE + 0.004, 1.0, true);
        let wicks: &[f32] = if i == 0 { &[3.2, 5.6] } else { &[9.0, 11.2, 13.4] };
        for &w in wicks {
            wick(&mut ru, fin.pt(w, 1.0, 0.0, -1.0), Vec3::Z);
        }
        let p0 = fin.pt(s0, RUDDER_HINGE, 0.0, -1.0);
        let p1 = fin.pt(s1, RUDDER_HINGE, 0.0, -1.0);
        let rk = b.add(RUDDER_NAMES[i], G_TAIL, ru, Anim::hinge(Drive::new(Input::Rudder, RUDDER_MAX_DEG.to_radians())), p0, p1 - p0, None);
        b.role(rk, Role::Rudder);
    }

    // ---- spars and ribs for when it breaks
    let mut ts = Mesh::default();
    let sf = stab_foil();
    let ribs: Vec<(f32, f32, f32)> = [-13.0f32, -10.0, -7.0, -4.0, 4.0, 7.0, 10.0, 13.0].iter().map(|&s| (s, 0.04, ELEV_HINGE - 0.02)).collect();
    structure(&sf, &mut ts, -STAB_SPAN + 0.4, STAB_SPAN - 0.4, &[0.14, 0.62], &ribs);
    let ff = fin_foil();
    let ribs: Vec<(f32, f32, f32)> = [2.0f32, 4.5, 7.0, 9.5, 12.0].iter().map(|&s| (s, 0.04, RUDDER_HINGE - 0.02)).collect();
    structure(&ff, &mut ts, 0.3, FIN_H - 0.4, &[0.14, 0.62], &ribs);
    let k = b.fixed("tail structure", G_TAIL, ts);
    b.role(k, Role::TailStructure);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn posed(m: &Model, f: impl Fn(&mut crate::plane::Plane)) -> Vec<glam::Mat4> {
        let mut p = crate::plane::Plane::spawn(&SPEC, 0.6, -2.1, 1000.0, 0.0, 120.0);
        f(&mut p);
        p.pose(&m.pieces)
    }
    /// The trailing edge's middle (the posed mesh's aftmost points, averaged).
    fn te(m: &Model, pose: &[glam::Mat4], name: &str) -> Vec3 {
        let i = m.pieces.iter().position(|p| p.name == name).unwrap_or_else(|| panic!("no {name}"));
        let pts: Vec<Vec3> = m.pieces[i].mesh.v.iter().map(|v| pose[i].transform_point3(Vec3::from(v.pos))).collect();
        let zmax = pts.iter().map(|p| p.z).fold(f32::MIN, f32::max);
        let back: Vec<&Vec3> = pts.iter().filter(|p| p.z > zmax - 0.3).collect();
        back.iter().copied().copied().sum::<Vec3>() / back.len() as f32
    }

    /// Stick forward puts the elevators' trailing edges down, right pedal
    /// the rudders' to the right; the stabiliser trims leading edge down
    /// for a higher trimmed angle of attack.
    #[test]
    fn tail_surfaces_move_the_right_way() {
        let m = build();
        let rest = posed(&m, |_| {});
        // (the surfaces follow what the flight control system makes of the stick: `Plane::surf`)
        let fwd = posed(&m, |p| (p.stick.x, p.surf.x) = (-1.0, -1.0));
        let right = posed(&m, |p| (p.stick.y, p.surf.y) = (1.0, 1.0));
        for n in ["right inboard elevator", "right outboard elevator", "left inboard elevator", "left outboard elevator"] {
            let (a, c) = (te(&m, &rest, n), te(&m, &fwd, n));
            println!("{n}: trailing edge {:.2} -> {:.2} m", a.y, c.y);
            assert!(c.y < a.y - 0.3, "{n} does not go down with the stick forward");
        }
        for n in ["lower rudder", "upper rudder"] {
            let (a, c) = (te(&m, &rest, n), te(&m, &right, n));
            assert!(c.x > a.x + 0.3, "{n} does not go right with right pedal");
        }
        let lo = posed(&m, |p| p.trim = 0.02);
        let hi = posed(&m, |p| p.trim = 0.10);
        let i = m.pieces.iter().position(|p| p.name == "stabiliser").unwrap();
        let le = Vec3::new(3.0, by(STAB_ROOT_H) + 0.3, bz(STAB_LE[0] + 1.0));
        assert!(hi[i].transform_point3(le).y < lo[i].transform_point3(le).y - 0.02);
    }

    /// The fasteners' and the logo lights' frames face out of the skin: up
    /// on the tailplane's upper surface (either half), down on its lower;
    /// out to each side on the fin.
    #[test]
    fn frames_face_out() {
        let (stab, fin) = (render_stab(), render_fin());
        for s in [2.5f32, LOGO_LIGHT_X, 10.0, 14.5] {
            for sgn in [1.0f32, -1.0] {
                for xc in [0.12f32, 0.22, 0.5] {
                    let (up, down) = (foil_frame(&stab, sgn * s, xc, 1.0).1, foil_frame(&stab, sgn * s, xc, -1.0).1);
                    assert!(up.y > 0.9 && down.y < -0.9, "tailplane at {}, {xc}: {up} {down}", sgn * s);
                }
            }
        }
        for s in [1.0f32, 7.0, 13.5] {
            for xc in [0.12f32, 0.5] {
                let (r, l) = (foil_frame(&fin, s, xc, 1.0).1, foil_frame(&fin, s, xc, -1.0).1);
                assert!(r.x > 0.9 && l.x < -0.9, "fin at {s}, {xc}: {r} {l}");
            }
        }
    }

    /// The tail's size: fin tip at the published height, the tailplane's
    /// span, the fin's and stabiliser's roots inside the tail cone.
    #[test]
    fn tail_to_size() {
        let m = build();
        let i = m.pieces.iter().position(|p| p.name == "fin").unwrap();
        let top = m.pieces[i].mesh.v.iter().map(|v| v.pos[1]).fold(f32::MIN, f32::max) + YG;
        let i = m.pieces.iter().position(|p| p.name == "stabiliser").unwrap();
        let span = m.pieces[i].mesh.v.iter().map(|v| v.pos[0].abs()).fold(0.0, f32::max) * 2.0;
        println!("fin top {top:.2} m, tailplane span {span:.2} m");
        assert!((top - HEIGHT).abs() < 0.12 && (span - 2.0 * STAB_SPAN).abs() < 0.2);
    }
}
