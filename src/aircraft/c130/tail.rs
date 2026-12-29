//! The tail: the fin with its long dorsal fillet, the rudder and its tab,
//! the tailplane, the elevators and their tabs, the spars and ribs a broken
//! tail shows. (The tail cone and its light are the fuselage's.)
use super::*;

/// The tailplane as drawn: `dims::stab_sect`, its tips rounded off [est].
fn render_stab() -> Foil {
    Foil {
        at: Box::new(|s: f32| {
            let mut k = stab_sect(s);
            let x = s.abs();
            let r = 0.30;
            if x > STAB_SPAN - r {
                let u = ((x - (STAB_SPAN - r)) / r).min(1.0);
                let q = 1.0 - (1.0 - u * u).max(0.0).sqrt();
                k.le += k.cdir * (k.c * 0.22 * q);
                k.c -= k.c * 0.42 * q;
                k.tf *= (1.0 - u * u).max(0.03).sqrt();
            }
            k
        }),
        t: 0.12,
        camber: 0.0,
    }
}
/// The fin as drawn: `dims::fin_sect`, its top rounded off, the leading
/// edge's corner on a long curve [est, from the side views of 84-0210 and
/// 46707 listed in mod.rs].
fn render_fin() -> Foil {
    Foil {
        at: Box::new(|s: f32| {
            let mut k = fin_sect(s);
            let r = 0.62;
            if s > FIN_H - r {
                let u = ((s - (FIN_H - r)) / r).min(1.0);
                let q = 1.0 - (1.0 - u * u).max(0.0).sqrt();
                k.le += k.cdir * (k.c * 0.27 * q);
                k.c -= k.c * 0.34 * q;
                k.tf *= (1.0 - u * u).max(0.03).sqrt();
            }
            k
        }),
        t: 0.13,
        camber: 0.0,
    }
}

/// The elevator's and rudder's tabs: span (from the root / the fin's root)
/// and the chord fraction of their hinges [est].
const ELEV_TAB: [f32; 2] = [1.05, 3.10];
const RUDDER_TAB: [f32; 2] = [0.55, 2.70];
const TAB_XC: f32 = 0.905;

pub(super) fn tail(b: &mut Builder) {
    let stab = render_stab();
    let fin = render_fin();
    let grey = SKIN.pat(pat::TAIL);
    let ctrl = SKIN.pat(pat::CTRL);
    let one = |_: f32| 1.0;
    let zero = |_: f32| 0.0;

    // The tailplane, both halves from inside the tail cone out.
    let mut m = Mesh::default();
    for sgn in [1.0f32, -1.0] {
        let (a, c) = if sgn > 0.0 { (0.0, STAB_SPAN) } else { (-STAB_SPAN, 0.0) };
        // (the rounded tip in finer steps)
        let r = sgn * (STAB_SPAN - 0.32);
        for (s0, s1, n) in [(sgn * 0.0, r, 32), (r, sgn * STAB_SPAN, 10)] {
            stab.skin(&mut m, &grey, s0.min(s1), s0.max(s1), n, &zero, &|_| ELEV_HINGE + SHROUD, 22, false);
        }
        stab.web(&mut m, &GAP_MAT, a, c, 12, &|_| ELEV_HINGE - 0.004);
        // the tip, outboard of the elevator
        let t = sgn * STAB_SPAN;
        let e = sgn * (STAB_SPAN - 0.05);
        let (a, c) = if sgn > 0.0 { (e, t) } else { (t, e) };
        stab.skin(&mut m, &grey, a, c, 3, &|_| ELEV_HINGE - 0.004, &one, 8, false);
        stab.cap(&mut m, &grey, t, 0.0, 1.0, false);
    }
    let k = b.fixed("stabiliser", G_TAIL, m);
    b.role(k, Role::Stab);

    // Elevators, a tab let into each one's trailing edge inboard.
    let mut el = Mesh::default();
    let (x0, x1) = (ELEV_ROOT, STAB_SPAN - 0.06);
    for (a, c, xt) in [(x0, ELEV_TAB[0], 1.0), (ELEV_TAB[0], ELEV_TAB[1], TAB_XC - 0.004), (ELEV_TAB[1], x1, 1.0)] {
        stab.skin(&mut el, &ctrl, a, c, ((c - a) * 3.0).ceil() as usize, &|_| ELEV_HINGE + 0.004, &|_| if xt < 1.0 { xt + 0.02 } else { 1.0 }, 10, true);
        if xt < 1.0 {
            stab.web(&mut el, &GAP_MAT, a, c, 6, &|_| xt);
            stab.cap(&mut el, &GAP_MAT, a, xt, 1.0, false);
            stab.cap(&mut el, &GAP_MAT, c, xt, 1.0, false);
        }
    }
    stab.cap(&mut el, &ctrl, x0, ELEV_HINGE + 0.004, 1.0, true);
    stab.cap(&mut el, &ctrl, x1, ELEV_HINGE + 0.004, 1.0, true);
    for s in [5.2f32, 6.4, 7.6] {
        wick(&mut el, stab.pt(s, 1.0, 0.0, -1.0), Vec3::Z);
    }
    let p0 = stab.pt(x0, ELEV_HINGE, 0.0, -1.0);
    let p1 = stab.pt(x1, ELEV_HINGE, 0.0, -1.0);
    let (l, r) = b.pair(["left elevator", "right elevator"], [G_TAIL, G_TAIL], el, |_| Anim::hinge(Drive::new(Input::Elevator, -0.40)), p0, p1 - p0, [None, None]);
    b.role(l, Role::Elevator).role(r, Role::Elevator);
    // the tabs: geared against the elevator [est].
    let mut tab = Mesh::default();
    let (a, c) = (ELEV_TAB[0] + 0.015, ELEV_TAB[1] - 0.015);
    stab.skin(&mut tab, &ctrl, a, c, 6, &|_| TAB_XC + 0.003, &one, 6, true);
    stab.cap(&mut tab, &ctrl, a, TAB_XC + 0.003, 1.0, true);
    stab.cap(&mut tab, &ctrl, c, TAB_XC + 0.003, 1.0, true);
    let t0 = stab.pt(a, TAB_XC + 0.01, 0.0, -1.0);
    let t1 = stab.pt(c, TAB_XC + 0.01, 0.0, -1.0);
    let (tl, tr) = b.pair(["left elevator tab", "right elevator tab"], [G_TAIL, G_TAIL], tab, |_| Anim::hinge(Drive::new(Input::Elevator, 0.30)), t0, t1 - t0, [Some(l), Some(r)]);
    b.role(tl, Role::Elevator).role(tr, Role::Elevator);

    // The fin: below, beside and above the rudder; its cap.
    let mut fm = Mesh::default();
    fin.skin(&mut fm, &grey, -0.4, RUDDER_SPAN[0], 4, &zero, &one, 26, false);
    fin.skin(&mut fm, &grey, RUDDER_SPAN[0], RUDDER_SPAN[1], 34, &zero, &|_| RUDDER_HINGE + SHROUD, 26, false);
    fin.web(&mut fm, &GAP_MAT, RUDDER_SPAN[0], RUDDER_SPAN[1], 12, &|_| RUDDER_HINGE - 0.004);
    fin.cap(&mut fm, &GAP_MAT, RUDDER_SPAN[0], RUDDER_HINGE - 0.004, 1.0, false);
    fin.cap(&mut fm, &GAP_MAT, RUDDER_SPAN[1], RUDDER_HINGE - 0.004, 1.0, false);
    fin.skin(&mut fm, &grey, RUDDER_SPAN[1], FIN_H, 16, &zero, &one, 26, false);
    fin.cap(&mut fm, &grey, FIN_H, 0.0, 1.0, false);
    // The long dorsal fillet: a low ridge rising off the crown from behind
    // the wing to run into the fin's leading edge [est, from photographs and
    // the three-views].
    let fin_le = |s: f32| FIN_LE[0] + (FIN_LE[1] - FIN_LE[0]) * s / FIN_H;
    let fillet = Foil {
        at: Box::new(move |s: f32| {
            let u = (s / 1.15).clamp(0.0, 1.0);
            let le = fin_le(s.max(0.0)) - 3.5 * (1.0 - u).powi(2);
            let te = fin_le(s.max(0.0)) + 1.3;
            Sect { le: Vec3::new(0.0, by(FIN_ROOT_H) + s, bz(le)), c: te - le, cdir: Vec3::Z, up: Vec3::X, tf: 1.0 - 0.3 * u }
        }),
        t: 0.09,
        camber: 0.0,
    };
    fillet.skin(&mut fm, &grey, -0.25, 1.15, 10, &zero, &one, 20, false);
    // The VOR/localiser aerials: a thin blade out of each side of the fin,
    // 9.2 m up [est: place from the head-on photograph of 85-1080].
    for sx in [-1.0f32, 1.0] {
        let s = 9.20 - FIN_ROOT_H;
        let p = fin.pt(s, 0.30, sx, -1.0);
        let pts = [Vec2::new(0.0, -0.01), Vec2::new(0.16, 0.13), Vec2::new(0.42, 0.13), Vec2::new(0.46, -0.01)];
        fm.slab(&mt(mat::LIVERY, 0.20, 0.22, 0.22), &pts, &[], p + Vec3::Y * 0.009, Vec3::Z, Vec3::X * sx, 0.018);
    }
    // the fin tip's fairing and its static discharger
    wick(&mut fm, fin.pt(FIN_H - 0.35, 1.0, 0.0, -1.0), Vec3::Z);
    let k = b.fixed("fin", G_TAIL, fm);
    b.role(k, Role::Stab);

    // The rudder, its tab let into its trailing edge low down.
    let mut ru = Mesh::default();
    for (a, c, xt) in [(RUDDER_SPAN[0], RUDDER_TAB[0], 1.0), (RUDDER_TAB[0], RUDDER_TAB[1], TAB_XC - 0.004), (RUDDER_TAB[1], RUDDER_SPAN[1], 1.0)] {
        fin.skin(&mut ru, &ctrl, a, c, ((c - a) * 3.0).ceil().max(1.0) as usize, &|_| RUDDER_HINGE + 0.004, &|_| if xt < 1.0 { xt + 0.02 } else { 1.0 }, 12, true);
        if xt < 1.0 {
            fin.web(&mut ru, &GAP_MAT, a, c, 6, &|_| xt);
            fin.cap(&mut ru, &GAP_MAT, a, xt, 1.0, false);
            fin.cap(&mut ru, &GAP_MAT, c, xt, 1.0, false);
        }
    }
    fin.cap(&mut ru, &ctrl, RUDDER_SPAN[0], RUDDER_HINGE + 0.004, 1.0, true);
    fin.cap(&mut ru, &ctrl, RUDDER_SPAN[1], RUDDER_HINGE + 0.004, 1.0, true);
    for s in [4.4f32, 5.6, 6.8] {
        wick(&mut ru, fin.pt(s, 1.0, 0.0, -1.0), Vec3::Z);
    }
    let p0 = fin.pt(RUDDER_SPAN[0], RUDDER_HINGE, 0.0, -1.0);
    let p1 = fin.pt(RUDDER_SPAN[1], RUDDER_HINGE, 0.0, -1.0);
    let rk = b.add("rudder", G_TAIL, ru, Anim::hinge(Drive::new(Input::Rudder, 0.45)), p0, p1 - p0, None);
    b.role(rk, Role::Rudder);
    let mut tab = Mesh::default();
    let (a, c) = (RUDDER_TAB[0] + 0.015, RUDDER_TAB[1] - 0.015);
    fin.skin(&mut tab, &ctrl, a, c, 6, &|_| TAB_XC + 0.003, &one, 6, true);
    fin.cap(&mut tab, &ctrl, a, TAB_XC + 0.003, 1.0, true);
    fin.cap(&mut tab, &ctrl, c, TAB_XC + 0.003, 1.0, true);
    let t0 = fin.pt(a, TAB_XC + 0.01, 0.0, -1.0);
    let t1 = fin.pt(c, TAB_XC + 0.01, 0.0, -1.0);
    let tk = b.add("rudder tab", G_TAIL, tab, Anim::hinge(Drive::new(Input::Rudder, -0.30)), t0, t1 - t0, Some(rk));
    b.role(tk, Role::Rudder);

    // Spars and ribs for when it breaks.
    let mut ts = Mesh::default();
    let sf = stab_foil();
    structure(&sf, &mut ts, -STAB_SPAN + 0.3, STAB_SPAN - 0.3, &[0.15, 0.6], &[(-6.0, 0.03, 0.66), (-4.0, 0.03, 0.66), (-2.0, 0.03, 0.66), (2.0, 0.03, 0.66), (4.0, 0.03, 0.66), (6.0, 0.03, 0.66)]);
    let ff = fin_foil();
    structure(&ff, &mut ts, 0.2, FIN_H - 0.3, &[0.15, 0.6], &[(1.5, 0.03, 0.62), (3.0, 0.03, 0.62), (4.5, 0.03, 0.62), (6.0, 0.03, 0.62)]);
    let k = b.fixed("tail structure", G_TAIL, ts);
    b.role(k, Role::TailStructure);
}
