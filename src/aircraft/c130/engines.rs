//! The four T56 nacelles, the 54H60 propellers and the external fuel tanks.
use super::*;
use glam::Mat4;
use std::f32::consts::TAU;

/// The nacelle's section along its length, relative to the propeller hub:
/// (distance aft of the propeller plane, half width of the upper part, top,
/// bottom, squareness, half width of the chin). Seen from ahead the T56
/// nacelle is a keyhole: a round upper part about 1 m across round the
/// offset reduction gearbox, over a narrower, slab-sided chin round the
/// engine's air intake and the oil cooler; it is deeper than it is wide
/// (about 1.5 m by 1.0-1.2 m). Its top climbs gently from the cowl's face to
/// the wing's upper skin behind the leading edge; it widens a little to
/// about 1.2 m where the wing meets it, and stays at full depth well back
/// under the wing before its underside sweeps up into the lower skin ahead
/// of the flaps. [est: read off the three-view's front and plan views
/// (33 px/m: the nacelle 0.9-1.0 m across the cowl face, 1.2 m at the
/// leading edge, 1.5 m deep, the chin about 0.76 m wide) and photographs,
/// e.g. https://commons.wikimedia.org/wiki/File:JASDF_KC-130H(85-1080)_T56-A-15_turboprop_engine_nacelle(right_wing,_outside)_right_front_view_at_Komaki_Air_Base_March_2,_2019.jpg ;
/// the leading edge is 2.45 m behind the propeller plane on both engines (dims)]
#[rustfmt::skip]
const NAC: [[f32; 6]; 14] = [
    [0.34, 0.445, 0.445, -0.445, 2.0, 0.445],
    [0.42, 0.46, 0.46, -0.62, 2.1, 0.42],
    [0.50, 0.475, 0.48, -0.91, 2.3, 0.385],
    [0.70, 0.50, 0.52, -0.955, 2.5, 0.385],
    [0.95, 0.51, 0.56, -0.96, 2.6, 0.385],
    [1.22, 0.525, 0.615, -0.965, 2.7, 0.395],
    [1.36, 0.53, 0.64, -1.12, 2.7, 0.41],
    [1.80, 0.55, 0.70, -1.10, 2.8, 0.44],
    [2.20, 0.565, 0.80, -1.04, 2.8, 0.48],
    [2.50, 0.58, 0.89, -0.99, 2.8, 0.50],
    [2.90, 0.59, 1.00, -0.94, 2.8, 0.52],
    [3.60, 0.58, 1.00, -0.90, 2.8, 0.52],
    [4.00, 0.56, 0.99, -0.86, 2.7, 0.51],
    [4.20, 0.55, 0.98, -0.84, 2.7, 0.50],
];
/// Where the nacelle's tail closes against the wing's lower skin: the
/// distance aft of the propeller plane (just ahead of the flaps' noses) and
/// the height there (relative to the hub).
fn nac_tail(e: usize) -> (f32, f32) {
    let x = ENG[e][0];
    let s_end = le_d(x) + (XF_FLAP - 0.03) * chord(x) - ENG[e][2];
    let lower = wing_foil().pt(x, XF_FLAP - 0.03, -1.0, -1.0).y - prop_hub(e).y;
    (s_end, lower)
}

/// Catmull-Rom through the table's column.
fn nac_at(col: usize, s: f32, tbl: &[[f32; 6]]) -> f32 {
    let n = tbl.len();
    if s <= tbl[0][0] {
        return tbl[0][col];
    }
    if s >= tbl[n - 1][0] {
        return tbl[n - 1][col];
    }
    let i = (0..n - 1).find(|&i| s < tbl[i + 1][0]).unwrap();
    let h = tbl[i + 1][0] - tbl[i][0];
    let t = (s - tbl[i][0]) / h;
    let slope = |k: usize| -> f32 {
        let (a, b) = (k.saturating_sub(1), (k + 1).min(n - 1));
        (tbl[b][col] - tbl[a][col]) / (tbl[b][0] - tbl[a][0]) * h
    };
    let (y0, y1, m0, m1) = (tbl[i][col], tbl[i + 1][col], slope(i), slope(i + 1));
    let (t2, t3) = (t * t, t * t * t);
    (2.0 * t3 - 3.0 * t2 + 1.0) * y0 + (t3 - 2.0 * t2 + t) * m0 + (-2.0 * t3 + 3.0 * t2) * y1 + (t3 - t2) * m1
}

/// The nacelle's table for engine e, its tail closing on the wing: full
/// depth to about 1.3 m ahead of the flaps, then the underside sweeps up.
fn nac_table(e: usize) -> Vec<[f32; 6]> {
    let (s_end, lower) = nac_tail(e);
    let mut t: Vec<[f32; 6]> = NAC.iter().copied().filter(|r| r[0] < s_end - 1.3).collect();
    t.push([s_end - 0.9, 0.48, 0.94, lower - 0.70, 2.6, 0.44]);
    t.push([s_end - 0.4, 0.32, 0.88, lower - 0.32, 2.4, 0.30]);
    t.push([s_end, 0.05, 0.80, lower + 0.04, 2.0, 0.05]);
    t
}

/// A point on engine e's nacelle (right side): s aft of the propeller
/// plane, a round from the top (0) through the outboard side. The upper
/// half is a superellipse of the upper half width; below the thrust line
/// the sides draw in to the chin's half width, squarer (slab-sided).
fn nac_pt(e: usize, tbl: &[[f32; 6]], s: f32, a: f32) -> Vec3 {
    let (w, t, bt, n, wb) = (nac_at(1, s, tbl), nac_at(2, s, tbl), nac_at(3, s, tbl), nac_at(4, s, tbl), nac_at(5, s, tbl));
    let (sn, cs) = a.sin_cos();
    let ex = |v: f32, n: f32| v.signum() * v.abs().powf(2.0 / n);
    if cs >= 0.0 {
        prop_hub(e) + Vec3::new(w * ex(sn, n), t * ex(cs, n), s)
    } else {
        let nb = n + 0.6;
        let ww = w + (wb - w) * smoothstep(0.10, 0.85, -cs);
        prop_hub(e) + Vec3::new(ww * ex(sn, nb), -bt * ex(cs, nb), s)
    }
}

/// One nacelle (right side, engine e): the cowling, its intakes, the jet
/// pipe's exit on the outboard side under the wing, latches.
fn nacelle(e: usize) -> Mesh {
    let hub = prop_hub(e);
    let tbl = nac_table(e);
    let s_end = tbl.last().unwrap()[0];
    let cowl = SKIN.pat(pat::NACELLE);
    let mut m = Mesh::default();
    let ss = stations(NAC[0][0], s_end, &|s| if s < 0.54 { 0.03 } else if (1.18..1.42).contains(&s) { 0.05 } else if s > s_end - 1.2 { 0.08 } else { 0.15 });
    const NA: usize = 48;
    let rows: Vec<Vec<SP>> = ss
        .iter()
        .map(|&s| {
            let mut arc = 0.0;
            let mut prev = nac_pt(e, &tbl, s, 0.0);
            (0..=NA)
                .map(|k| {
                    let a = k as f32 / NA as f32 * TAU;
                    let p = nac_pt(e, &tbl, s, a);
                    arc += (p - prev).length();
                    prev = p;
                    (p, [s, arc], 0.0)
                })
                .collect()
        })
        .collect();
    m.grid(&cowl, &rows, true, false);
    // The front: a ring round the spinner's after-body.
    m.lathe(&cowl, hub, Vec3::Z, &[[0.36, 0.345], [0.446, 0.340]], 32, false);
    // The engine's air intake under the spinner: a deep D-shaped mouth with a
    // thick, heated lip, its underside the nacelle's chin; behind and under it
    // the oil cooler's flat, wide scoop [from the photographs of 85-1080's
    // nacelle and of the wing seen from ahead, listed in mod.rs; sizes est].
    let lip = mt(mat::ALU, 0.42, 0.39, 0.35);
    let d_shape = |t: f32| {
        // (flatter on top, under the spinner, than round its chin)
        let q = oval(0.335, 0.245, 2.6)(t);
        Vec2::new(q.x * (1.0 + 0.10 * q.y / 0.245), q.y * if q.y > 0.0 { 0.92 } else { 1.0 })
    };
    mouth(&mut m, &lip, hub + Vec3::new(0.0, -0.70, 0.22), Vec3::NEG_Z, Vec3::Y, &d_shape, 0.030, 0.07, 0.62);
    mouth(&mut m, &cowl, hub + Vec3::new(0.0, -0.70, 0.285), Vec3::NEG_Z, Vec3::Y, &d_shape, 0.031, 0.30, 0.10);
    mouth(&mut m, &lip, hub + Vec3::new(0.0, -1.040, 1.00), Vec3::NEG_Z, Vec3::Y, &oval(0.275, 0.072, 3.4), 0.017, 0.05, 0.20);
    mouth(&mut m, &cowl, hub + Vec3::new(0.0, -1.040, 1.045), Vec3::NEG_Z, Vec3::Y, &oval(0.275, 0.072, 3.4), 0.018, 0.36, 0.08);
    // The cooler's exit flap hanging open, and a drain mast behind it.
    let open = 0.50f32;
    let fl = hub + Vec3::new(0.0, nac_at(3, 1.95, &tbl) + 0.01, 1.95);
    m.rbox(&cowl, fl + Vec3::new(0.0, -open.sin() * 0.16, open.cos() * 0.16), Vec3::new(0.19, 0.008, 0.16), 0.006, Quat::from_rotation_x(open));
    m.rbox(&DARK, fl + Vec3::new(0.0, -0.004, 0.16), Vec3::new(0.175, 0.006, 0.15), 0.0, Quat::IDENTITY);
    let dm = hub + Vec3::new(0.0, nac_at(3, 2.75, &tbl), 2.75);
    blade_antenna(&mut m, dm, Vec3::NEG_Y, Vec3::NEG_Z, 0.17, 0.10, &cowl);
    // A small cooling-air scoop on top, ahead of the wing.
    let tc = hub + Vec3::new(-0.14, nac_at(2, 2.35, &tbl) - 0.02, 2.35);
    m.rbox(&cowl, tc + Vec3::new(0.0, 0.035, 0.10), Vec3::new(0.065, 0.04, 0.14), 0.025, Quat::from_rotation_x(-0.12));
    m.rbox(&DARK, tc + Vec3::new(0.0, 0.035, -0.035), Vec3::new(0.048, 0.025, 0.008), 0.0, Quat::IDENTITY);
    // Cowl latches along the lower cowling's seams, both sides.
    for sx in [-1.0f32, 1.0] {
        for k in 0..5 {
            let s = 0.75 + k as f32 * 0.35;
            let a = if sx > 0.0 { 2.15 } else { TAU - 2.15 };
            let p = nac_pt(e, &tbl, s, a);
            let n = (p - (hub + Vec3::new(0.0, -0.2, s))).normalize();
            m.rbox(&cowl, p + n * 0.006, Vec3::new(0.012, 0.012, 0.05), 0.004, Quat::from_rotation_arc(Vec3::X, n));
        }
    }
    // The jet pipe: out of the nacelle's outboard side just under the wing's
    // lower skin, angled a little outboard (the T56's tailpipe; the soot it
    // leaves runs back under the flap) [est: dims EXHAUST_*].
    let ex = exhaust(e);
    let dir = Vec3::new(0.30, 0.0, 1.0).normalize();
    let start = ex - dir * 0.75 - Vec3::X * 0.18;
    m.tube(&cowl, &[start, ex - dir * 0.10], &|t| EXHAUST_R + 0.03 * (1.0 - t), 20, false);
    m.tube(&EXHAUST_MAT, &[ex - dir * 0.10, ex], &|_| EXHAUST_R + 0.01, 20, false);
    m.lathe(&EXHAUST_MAT, ex, dir, &[[EXHAUST_R + 0.01, 0.0], [EXHAUST_R - 0.015, 0.0], [EXHAUST_R - 0.025, -0.50]], 20, false);
    m.disc(&DARK, ex - dir * 0.48, dir, Vec3::Y, EXHAUST_R - 0.024, 20);
    m
}

/// The propeller (spinner, four blades, blur disc) on hub `hub`, turning
/// clockwise seen from behind on every engine (as all four 54H60s do).
/// The blades: broad paddles of nearly constant chord, square-tipped, the
/// root cuffs and the tips flat black, the rest grey (`mat::PROP`), the
/// maker's decal on each face [est: planform and colours from photographs;
/// one fixed pitch, about 30° at the tip].
fn propeller(hub: Vec3) -> (Mesh, Mesh, Mesh) {
    let mut sp = Mesh::default();
    // The spinner: a blunt bullet, full-bodied over most of its length and
    // rounded at the tip, its after-body round to the cowling [est, from
    // photographs]. (Built along -Z, forward, so its profile rises along the
    // lathe's axis and the normals face out.)
    let prof: Vec<[f32; 2]> = (0..=24)
        .map(|k| {
            let u = k as f32 / 24.0;
            let r = SPINNER_R * (1.0 - u.powf(1.55)).max(0.0).powf(0.60);
            [if k == 24 { 0.0 } else { r.max(0.012) }, SPINNER_L * u]
        })
        .collect();
    sp.lathe(&FLAT_BLACK, hub, Vec3::NEG_Z, &prof, 36, true);
    sp.lathe(&FLAT_BLACK, hub, Vec3::NEG_Z, &[[0.33, -0.335], [0.432, -0.330], [0.425, -0.30], [SPINNER_R + 0.012, -0.08], [SPINNER_R + 0.005, -0.03], [SPINNER_R + 0.005, 0.0], [SPINNER_R, 0.02]], 36, true);
    // Its fasteners round the joint with the after-body.
    for k in 0..16 {
        let a = k as f32 / 16.0 * TAU;
        let n = Vec3::new(a.cos(), a.sin(), 0.0);
        sp.screw(&SCREW_STEEL, hub + n * (SPINNER_R + 0.002) - Vec3::Z * 0.06, n, 0.006, k as f32);
    }
    let mut blades = Mesh::default();
    let r_tip = PROP_R;
    for k in 0..4 {
        let mut bl = Mesh::default();
        let blade = Foil {
            at: Box::new(move |r: f32| {
                let beta = (0.95 / r.max(0.3)).atan() + 0.08;
                // The de-icing cuff is as broad as the blade right down to
                // the spinner, where it stops square; then a paddle of
                // nearly constant chord to a square tip, its corners just
                // rounded [chords read off the photograph of the wing from
                // ahead, 176 px/m: 0.50 m at the cuff, 0.45 m mid-blade,
                // 0.42 m at the tip].
                let out = smoothstep(0.80, 1.00, r);
                let mut c = 0.50 - 0.045 * out - 0.035 * smoothstep(1.4, r_tip, r);
                let q = ((r - (r_tip - 0.07)) / 0.07).clamp(0.0, 1.0);
                c *= 0.80 + 0.20 * (1.0 - q * q).max(0.0).sqrt();
                let tf = (2.7 - 1.1 * smoothstep(0.45, 0.80, r)) * (1.0 - out) + (1.35 - 0.80 * ((r - 0.85) / 1.2).clamp(0.0, 1.0)) * out;
                let cdir = -Vec3::X * beta.cos() + Vec3::Z * beta.sin();
                let up = Vec3::NEG_Z * beta.cos() - Vec3::X * beta.sin();
                Sect { le: hub + Vec3::Y * r - cdir * (0.38 * c), c, cdir, up, tf }
            }),
            t: 0.08,
            camber: 0.03,
        };
        let cuff = 0.86;
        let root = 0.47;
        bl.tube(&mt(mat::STEEL, 0.20, 0.20, 0.21).x(2.0), &[hub + Vec3::Y * 0.30, hub + Vec3::Y * 0.52], &|_| 0.085, 14, false);
        let tip = r_tip - 0.09;
        blade.cap(&mut bl, &FLAT_BLACK, root, 0.0, 1.0, false);
        blade.skin(&mut bl, &FLAT_BLACK, root, cuff, 8, &|_| 0.0, &|_| 1.0, 12, false);
        let n0 = bl.v.len();
        blade.skin(&mut bl, &mt(mat::PROP, 0.5, 0.5, 0.5), cuff, tip, 20, &|_| 0.0, &|_| 1.0, 12, false);
        // The shader paints mat::PROP's tip band past uv.x 0.86: keep it off these big blades.
        for v in &mut bl.v[n0..] {
            v.uv[0] *= 0.4;
        }
        blade.skin(&mut bl, &FLAT_BLACK, tip, r_tip, 4, &|_| 0.0, &|_| 1.0, 12, false);
        blade.cap(&mut bl, &FLAT_BLACK, r_tip, 0.0, 1.0, false);
        // the maker's decal on each face
        for side in [1.0f32, -1.0] {
            let (p, n) = foil_frame(&blade, 1.22, 0.45, side);
            let along = (blade.pt(1.30, 0.45, side, -1.0) - blade.pt(1.14, 0.45, side, -1.0)).normalize();
            oval_plate(&mut bl, &mt(mat::PAINT, 0.62, 0.62, 0.60), p + n * 0.002, n, along, 0.030, 0.060, 2.0);
            oval_plate(&mut bl, &mt(mat::PAINT, 0.36, 0.035, 0.030), p + n * 0.003, n, along, 0.024, 0.052, 2.0);
        }
        bl.transform(0, Mat4::from_translation(hub) * Mat4::from_rotation_z(k as f32 * PI * 0.5 + PI * 0.25) * Mat4::from_translation(-hub));
        blades.append(&bl);
    }
    let mut disc = Mesh::default();
    disc.disc(&mt(mat::PROPDISC, 0.1, 0.1, 0.1), hub + Vec3::Z * 0.005, Vec3::NEG_Z, Vec3::Y, r_tip, 64);
    (sp, blades, disc)
}

/// The external tank's radius (fraction of `EXT_TANK_R`) at fraction u of
/// its length from the nose: an ogive nose coming to a small rounded cap, a
/// parallel middle, a long tapered tail [est, from photographs].
pub(super) fn tank_r(u: f32) -> f32 {
    if u < 0.24 {
        let v = 1.0 - u / 0.24;
        (1.0 - v.powf(1.8)).max(0.0).powf(0.6)
    } else if u < 0.52 {
        1.0
    } else {
        let v = (u - 0.52) / 0.48;
        (1.0 - v.powf(1.7)).max(0.0).powf(0.8)
    }
}

/// An external fuel tank (right side) on its pylon.
fn ext_tank() -> Mesh {
    let mut t = Mesh::default();
    let c = ext_tank_nose();
    let tank = SKIN.pat(pat::NACELLE);
    // A blunt ogive nose, a parallel middle, a long tapered tail [est].
    // (Nose to tail along +Z, so the profile rises along the lathe's axis
    // and the normals face out.)
    let prof: Vec<[f32; 2]> = (0..=40)
        .map(|k| {
            let u = k as f32 / 40.0;
            let r = tank_r(u);
            [EXT_TANK_R * r.max(if k == 0 || k == 40 { 0.0 } else { 0.01 }), u * EXT_TANK_L]
        })
        .collect();
    t.lathe(&tank, c, Vec3::Z, &prof, 32, true);
    // the nose cap and the tail's vent
    t.lathe(&mt(mat::PAINT, 0.62, 0.60, 0.55), c, Vec3::NEG_Z, &[[0.075, -0.06], [0.07, 0.0], [0.04, 0.035], [0.0, 0.045]], 14, true);
    t.tube(&ALU, &[c + Vec3::Z * (EXT_TANK_L - 0.05), c + Vec3::Z * (EXT_TANK_L + 0.12)], &|_| 0.012, 6, true);
    // seams where the sections join, and the filler cap on top
    for u in [0.24f32, 0.52] {
        t.lathe(&tank, c + Vec3::Z * (u * EXT_TANK_L), Vec3::Z, &[[EXT_TANK_R + 0.003, -0.01], [EXT_TANK_R + 0.003, 0.01]], 32, false);
    }
    t.lathe(&mt(mat::LIVERY, 0.2, 0.22, 0.22), c + Vec3::new(0.0, EXT_TANK_R - 0.004, 0.3 * EXT_TANK_L), Vec3::Y, &[[0.06, 0.0], [0.06, 0.01], [0.0, 0.012]], 14, false);
    // The pylon up into the wing.
    let x = EXT_TANK[0];
    let y0 = c.y + EXT_TANK_R * 0.85;
    let y1 = wing_foil().pt(x, 0.35, -1.0, -1.0).y + 0.12;
    let (f0, f1) = (c.z + 0.30 * EXT_TANK_L, bz(le_d(x)) + 0.12);
    let (b0, b1) = (c.z + 0.66 * EXT_TANK_L, bz(le_d(x)) + 0.62 * chord(x));
    let pylon = Foil {
        at: Box::new(move |s: f32| {
            let u = s.clamp(0.0, 1.0);
            let le = Vec3::new(x, y0 + (y1 - y0) * u, f0 + (f1 - f0) * u);
            Sect { le, c: (b0 + (b1 - b0) * u) - le.z, cdir: Vec3::Z, up: Vec3::X, tf: 1.0 }
        }),
        t: 0.09,
        camber: 0.0,
    };
    pylon.skin(&mut t, &SKIN.pat(pat::NACELLE), 0.0, 1.0, 6, &|_| 0.0, &|_| 1.0, 16, false);
    t
}

pub(super) fn engines(b: &mut Builder) {
    const NAC_N: [[&str; 2]; 2] = [["left inboard nacelle", "right inboard nacelle"], ["left outboard nacelle", "right outboard nacelle"]];
    const SPIN: [[&str; 2]; 2] = [["left inboard spinner", "right inboard spinner"], ["left outboard spinner", "right outboard spinner"]];
    const BLADES: [[&str; 2]; 2] = [["left inboard propeller", "right inboard propeller"], ["left outboard propeller", "right outboard propeller"]];
    const DISC: [[&str; 2]; 2] = [["left inboard prop disc", "right inboard prop disc"], ["left outboard prop disc", "right outboard prop disc"]];
    for e in 0..2 {
        let m = nacelle(e);
        b.fixed(NAC_N[e][0], G_LWING, mirrored(&m));
        b.fixed(NAC_N[e][1], G_RWING, m);
        // The propellers are not mirrored: all four turn the same way.
        for (side, group) in [(0usize, G_LWING), (1, G_RWING)] {
            let mut hub = prop_hub(e);
            if side == 0 {
                hub.x = -hub.x;
            }
            let (sp, bl, disc) = propeller(hub);
            let spin = Anim::hinge(Drive::new(Input::Prop, -1.0));
            let k = b.add(SPIN[e][side], group, sp, spin, hub, Vec3::Z, None);
            b.role(k, Role::Prop);
            let k = b.add(BLADES[e][side], group, bl, spin, hub, Vec3::Z, None);
            b.role(k, Role::Prop);
            b.pieces[k].vis = Vis::SlowProp;
            b.pieces[k].occluder = false;
            let k = b.add(DISC[e][side], group, disc, spin, hub, Vec3::Z, None);
            b.role(k, Role::Prop);
            b.pieces[k].vis = Vis::FastProp;
            b.pieces[k].glass = true;
            b.pieces[k].occluder = false;
        }
    }
    let t = ext_tank();
    b.fixed("left external tank", G_LWING, mirrored(&t));
    b.fixed("right external tank", G_RWING, t);
}
