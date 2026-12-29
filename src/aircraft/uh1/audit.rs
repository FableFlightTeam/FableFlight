//! A check of the Huey's geometry that needs no eyes: nothing floats free of
//! the airframe, nothing of the cockpit sticks out through the skin, nothing
//! outside shows in the cabin, and the controls move clear of what is round them.
//!
//! Each piece's mesh is taken apart into its connected shells (a screw, a
//! tube, a box). Two shells touch where their triangles come within `TOUCH`.

use super::{cockpit, exterior, rotor};
use crate::airframe::{Anim, Builder, Drive, Input, Piece, Vis};
use glam::{Mat4, Vec3};
use std::collections::HashMap;

/// Shells nearer than this touch (m): a fitting's foot on a curved skin.
const TOUCH: f32 = 0.0025;
const CELL: f32 = 0.05;

type Tri = [Vec3; 3];
struct Shell {
    piece: usize,
    name: &'static str,
    tris: Vec<Tri>,
    lo: Vec3,
    hi: Vec3,
}
impl Shell {
    fn mid(&self) -> Vec3 {
        (self.lo + self.hi) * 0.5
    }
    /// In the exterior's measures: x, metres aft of the nose, metres over the ground; its size.
    fn place(&self) -> String {
        let c = self.mid();
        let s = self.hi - self.lo;
        format!("{} x {:.3} d {:.3} h {:.3} size {:.3} {:.3} {:.3}", self.name, c.x, c.z + super::CG_D, c.y + super::CG_H, s.x, s.z, s.y)
    }
}

fn find(up: &mut [usize], mut i: usize) -> usize {
    while up[i] != i {
        up[i] = up[up[i]];
        i = up[i];
    }
    i
}

/// Every piece's shells, posed by `pose`.
fn shells(pieces: &[Piece], pose: &[Mat4]) -> Vec<Shell> {
    let mut out = Vec::new();
    for (pi, p) in pieces.iter().enumerate() {
        if p.vis != Vis::Always {
            continue;
        }
        let mut ids: HashMap<[i32; 3], usize> = HashMap::new();
        let id: Vec<usize> = p.mesh.v.iter().map(|v| { let n = ids.len(); *ids.entry(v.pos.map(|x| (x * 2e4).round() as i32)).or_insert(n) }).collect();
        let mut up: Vec<usize> = (0..ids.len()).collect();
        for t in p.mesh.i.chunks(3) {
            let a = find(&mut up, id[t[0] as usize]);
            for k in 1..3 {
                let b = find(&mut up, id[t[k] as usize]);
                up[b] = a;
            }
        }
        let mut of: HashMap<usize, usize> = HashMap::new();
        for t in p.mesh.i.chunks(3) {
            let r = find(&mut up, id[t[0] as usize]);
            let k = *of.entry(r).or_insert_with(|| {
                out.push(Shell { piece: pi, name: p.name, tris: Vec::new(), lo: Vec3::splat(f32::MAX), hi: Vec3::splat(f32::MIN) });
                out.len() - 1
            });
            let tri: Tri = std::array::from_fn(|j| pose[pi].transform_point3(Vec3::from(p.mesh.v[t[j] as usize].pos)));
            for q in tri {
                out[k].lo = out[k].lo.min(q);
                out[k].hi = out[k].hi.max(q);
            }
            out[k].tris.push(tri);
        }
    }
    out
}

fn point_tri(p: Vec3, t: &Tri) -> f32 {
    let (a, b, c) = (t[0], t[1], t[2]);
    let n = (b - a).cross(c - a);
    if n.length_squared() > 1e-18 {
        let inside = [(a, b), (b, c), (c, a)].iter().all(|(u, v)| (*v - *u).cross(p - *u).dot(n) >= 0.0);
        if inside {
            return ((p - a).dot(n) / n.length()).abs();
        }
    }
    [(a, b), (b, c), (c, a)].iter().map(|(u, v)| { let e = *v - *u; let s = ((p - *u).dot(e) / e.length_squared().max(1e-12)).clamp(0.0, 1.0); (p - *u - e * s).length() }).fold(f32::MAX, f32::min)
}
fn seg_seg(p: Vec3, q: Vec3, a: Vec3, b: Vec3) -> f32 {
    let (d1, d2, r) = (q - p, b - a, p - a);
    let (aa, e, f, c, bb) = (d1.length_squared().max(1e-12), d2.length_squared().max(1e-12), d2.dot(r), d1.dot(r), d1.dot(d2));
    let den = aa * e - bb * bb;
    let mut s = if den > 1e-12 { ((bb * f - c * e) / den).clamp(0.0, 1.0) } else { 0.0 };
    let t = ((bb * s + f) / e).clamp(0.0, 1.0);
    s = ((bb * t - c) / aa).clamp(0.0, 1.0);
    (p + d1 * s - a - d2 * t).length()
}
/// Where along it the segment crosses the triangle.
fn crosses(p: Vec3, q: Vec3, t: &Tri) -> Option<f32> {
    let d = q - p;
    let (e1, e2) = (t[1] - t[0], t[2] - t[0]);
    let h = d.cross(e2);
    let det = e1.dot(h);
    if det.abs() < 1e-14 {
        return None;
    }
    let s = p - t[0];
    let u = s.dot(h) / det;
    let k = s.cross(e1);
    let v = d.dot(k) / det;
    let w = e2.dot(k) / det;
    (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && (0.0..=1.0).contains(&w)).then_some(w)
}
fn near(a: &Tri, b: &Tri, tol: f32) -> bool {
    let bx = |t: &Tri| (t[0].min(t[1]).min(t[2]), t[0].max(t[1]).max(t[2]));
    let ((al, ah), (bl, bh)) = (bx(a), bx(b));
    if (al - tol).cmpgt(bh).any() || (bl - tol).cmpgt(ah).any() {
        return false;
    }
    (0..3).any(|i| point_tri(a[i], b) < tol || point_tri(b[i], a) < tol || crosses(a[i], a[(i + 1) % 3], b).is_some() || crosses(b[i], b[(i + 1) % 3], a).is_some() || (0..3).any(|j| seg_seg(a[i], a[(i + 1) % 3], b[j], b[(j + 1) % 3]) < tol))
}

/// The shells in groups that touch, by the group's root.
fn joined(s: &[Shell]) -> Vec<usize> {
    let cell = |p: Vec3| (p / CELL).floor().as_ivec3();
    let mut grid: HashMap<glam::IVec3, Vec<(u32, u32)>> = HashMap::new();
    let mut up: Vec<usize> = (0..s.len()).collect();
    for (i, sh) in s.iter().enumerate() {
        for (k, t) in sh.tris.iter().enumerate() {
            let lo = cell(t[0].min(t[1]).min(t[2]) - TOUCH);
            let hi = cell(t[0].max(t[1]).max(t[2]) + TOUCH);
            for x in lo.x..=hi.x {
                for y in lo.y..=hi.y {
                    for z in lo.z..=hi.z {
                        let c = grid.entry(glam::IVec3::new(x, y, z)).or_default();
                        for &(j, l) in c.iter() {
                            let (a, b) = (find(&mut up, i), find(&mut up, j as usize));
                            if a != b && near(t, &s[j as usize].tris[l as usize], TOUCH) {
                                up[a] = b;
                            }
                        }
                        c.push((i as u32, k as u32));
                    }
                }
            }
        }
    }
    (0..s.len()).map(|i| find(&mut up, i)).collect()
}

/// The pieces, and how many of them (the first ones) are the outside.
fn pieces() -> (Vec<Piece>, usize) {
    let mut b = Builder::default();
    exterior::build(&mut b);
    rotor::main_rotor(&mut b);
    rotor::tail_rotor(&mut b);
    let n = b.pieces.len();
    cockpit::build(&mut b);
    (b.pieces, n)
}
fn rest(p: &[Piece]) -> Vec<Mat4> {
    vec![Mat4::IDENTITY; p.len()]
}
/// As `Plane::pose`, with the inputs' values given.
fn posed(pieces: &[Piece], input: &dyn Fn(Input) -> f32) -> Vec<Mat4> {
    let mut out: Vec<Mat4> = Vec::new();
    for p in pieces {
        let d = |d: &Drive| if d.gain == 0.0 { d.offset } else { d.eval(input(d.input)) };
        let local = match p.anim {
            Anim::Move(m) => Mat4::from_translation(m.dir * d(&m.slide) + p.pivot) * Mat4::from_axis_angle(p.axis, d(&m.turn[0]) + d(&m.turn[1])) * Mat4::from_translation(-p.pivot),
            _ => Mat4::IDENTITY,
        };
        out.push(p.parent.map_or(local, |i| out[i] * local));
    }
    out
}

/// Every part is joined to the airframe, through others if need be.
#[test]
fn nothing_floats() {
    let (p, _) = pieces();
    let s = shells(&p, &rest(&p));
    let root = joined(&s);
    let main = root[(0..s.len()).filter(|&i| s[i].name == "cabin").max_by_key(|&i| s[i].tris.len()).expect("a cabin")];
    let mut loose: HashMap<usize, Vec<usize>> = HashMap::new();
    for i in (0..s.len()).filter(|&i| root[i] != main) {
        loose.entry(root[i]).or_default().push(i);
    }
    println!("{} shells, {} loose groups", s.len(), loose.len());
    let mut bad: Vec<String> = loose.values().map(|g| { let big = *g.iter().max_by(|a, b| (s[**a].hi - s[**a].lo).length().total_cmp(&(s[**b].hi - s[**b].lo).length())).unwrap(); format!("{} shells by {}", g.len(), s[big].place()) }).collect();
    bad.sort();
    assert!(bad.is_empty(), "\n{}", bad.join("\n"));
}

/// The cockpit stays inside the skin, and what is fixed outside stays out of the cabin.
#[test]
fn nothing_pokes_through_the_skin() {
    let (p, outside) = pieces();
    let s = shells(&p, &rest(&p));
    let mut bad = Vec::new();
    for sh in &s {
        let name = sh.name;
        let pts = || sh.tris.iter().flatten().copied();
        if sh.piece >= outside {
            let out = pts().filter(|q| !exterior::inside_pod(*q, 0.004)).count();
            if out > 0 {
                bad.push(format!("{out} points of the cockpit outside: {}", sh.place()));
            }
        } else if !["cabin", "windscreen"].contains(&name) && !p[sh.piece].glass {
            // (the lining is 30 mm in, and the cabin ends at 4.5 m)
            // (what is under the floor does not show, but for the nose's, through the chin bubbles)
            let n = pts().filter(|q| q.z + super::CG_D < 4.48 && (q.y + super::CG_H > cockpit::FLOOR_H || q.z + super::CG_D < 0.74) && exterior::inside_pod(*q, 0.034)).count();
            if n > 0 {
                bad.push(format!("{n} points of the outside in the cabin: {}", sh.place()));
            }
        }
    }
    bad.sort();
    assert!(bad.is_empty(), "\n{}", bad.join("\n"));
}

/// How deep `q` is inside the closed shell `s`; 0 outside it.
fn depth(s: &Shell, q: Vec3) -> f32 {
    if q.cmplt(s.lo).any() || q.cmpgt(s.hi).any() {
        return 0.0;
    }
    let odd = |d: Vec3| s.tris.iter().filter(|t| crosses(q, q + d * 20.0, t).is_some()).count() % 2 == 1;
    let votes = [Vec3::new(0.31, 0.83, 0.47), Vec3::new(-0.71, 0.22, 0.67), Vec3::new(0.13, -0.91, -0.39)].into_iter().filter(|&d| odd(d)).count();
    if votes < 2 {
        return 0.0;
    }
    s.tris.iter().map(|t| point_tri(q, t)).fold(f32::MAX, f32::min)
}
/// The deepest one shell's corners go into the other, either way.
fn bite(a: &Shell, b: &Shell) -> f32 {
    if a.lo.cmpgt(b.hi).any() || b.lo.cmpgt(a.hi).any() {
        return 0.0;
    }
    let f = |a: &Shell, b: &Shell| a.tris.iter().flatten().step_by(2).map(|&q| depth(b, q)).fold(0.0, f32::max);
    f(a, b).max(f(b, a))
}

/// (Review aid, run by hand: which shells go deep into which, in the cockpit and outside.)
#[test]
#[ignore]
fn list_the_overlaps() {
    let (p, _) = pieces();
    let s = shells(&p, &rest(&p));
    let mut list = Vec::new();
    for i in 0..s.len() {
        for j in i + 1..s.len() {
            let (a, b) = (&s[i], &s[j]);
            let big = |s: &Shell| (s.hi - s.lo).max_element() > 0.05 && s.tris.len() < 6000;
            if !big(a) || !big(b) {
                continue;
            }
            let k = bite(a, b);
            // (the surfaces truly cross: `depth` alone is fooled by open shells)
            if k > 0.010 && a.tris.iter().any(|t| b.tris.iter().any(|u| near(t, u, 0.0))) {
                list.push((k, format!("{:.0} mm: {} | {}", k * 1000.0, a.place(), b.place())));
            }
        }
    }
    list.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (_, l) in list {
        println!("{l}");
    }
}

/// Whether a shell closes on itself: every edge has a triangle on both sides.
/// Only then does `depth` mean anything; a sheet, such as a door's seal, has no inside.
fn closed(s: &Shell) -> bool {
    let key = |p: Vec3| (p * 2e4).round().as_ivec3().to_array();
    let mut edges: HashMap<[[i32; 3]; 2], u32> = HashMap::new();
    for t in &s.tris {
        let k = t.map(key);
        for i in 0..3 {
            let (a, b) = (k[i], k[(i + 1) % 3]);
            if a != b {
                *edges.entry(if a < b { [a, b] } else { [b, a] }).or_default() += 1;
            }
        }
    }
    edges.values().all(|n| n % 2 == 0)
}

/// The doors open past the fittings round them, and the sliding ones clear the skin aft.
#[test]
fn the_doors_open_freely() {
    let (p, outside) = pieces();
    let door = |n: &str| (n.contains("door") && !n.contains("carrier")) && !n.contains("lining");
    let small = |s: &Shell| (s.hi - s.lo).max_element() < 0.9;
    // (a hinge's pin and the strap on it are in the door's own edge)
    let pin = |s: &Shell| [0.752f32, 1.972].iter().any(|d| ((s.hi.z + super::CG_D) - d).abs() < 0.014);
    let fixed: Vec<Shell> = shells(&p, &rest(&p)).into_iter().filter(|s| s.piece < outside && ["cabin", "roof and cabin fittings", "belly fittings"].contains(&s.name) && small(s) && !pin(s)).collect();
    let solid: Vec<bool> = fixed.iter().map(closed).collect();
    let mut bad = Vec::new();
    for open in [0.02f32, 0.05, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0] {
        let s = shells(&p, &posed(&p, &|i| if i == Input::Canopy { open } else { 0.0 }));
        for a in s.iter().filter(|s| door(s.name) && !p[s.piece].glass) {
            if a.name.contains("sliding") && open > 0.15 {
                let n = a.tris.iter().flatten().filter(|q| q.z + super::CG_D > exterior::SLIDE_DOOR[1] && exterior::inside_pod(**q, 0.0)).count();
                if n > 0 {
                    bad.push(format!("open {open}: {n} points in the skin: {}", a.place()));
                }
            }
            let a_solid = small(a) && closed(a);
            for (b, &b_solid) in fixed.iter().zip(&solid) {
                let apart = |lo: Vec3, hi: Vec3| lo.cmpgt(b.hi).any() || b.lo.cmpgt(hi).any();
                if apart(a.lo, a.hi) {
                    continue;
                }
                let k = if a_solid && b_solid { bite(a, b) } else if a.tris.iter().filter(|t| !apart(t[0].min(t[1]).min(t[2]), t[0].max(t[1]).max(t[2]))).any(|t| b.tris.iter().any(|u| near(t, u, 0.0))) { 1.0 } else { 0.0 };
                if k > 0.002 {
                    bad.push(format!("open {open}: {} | {}", a.place(), b.place()));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}\n{}", bad.len(), bad.join("\n"));
}

/// The controls through their whole travel meet nothing that is not joined to them.
#[test]
fn the_controls_move_freely() {
    let (p, _) = pieces();
    let moving = |k: usize| { let mut k = Some(k); while let Some(i) = k { if p[i].anim != Anim::Fixed { return true; } k = p[i].parent; } false };
    // (a control's own boot, pivot and track are where it is fixed)
    let home = |n: &str| n.contains("cyclic") || n.contains("stick") || n.contains("collective") || n.contains("twist grip") || n.contains("start trigger") || n.contains("landing light switch") || n == "pedal";
    let fixed: Vec<Shell> = shells(&p, &rest(&p)).into_iter().filter(|s| ["instrument panel", "pedestal", "crew seats", "overhead console", "windscreen frames", "cabin furnishings"].contains(&s.name) && (s.hi - s.lo).max_element() > 0.03).collect();
    let mut bad = Vec::new();
    for lever in [0.0f32, 0.5, 1.0] {
        for (pitch, roll) in [(0.0f32, 0.0f32), (-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
            let pose = posed(&p, &|i| match i {
                Input::Throttle | Input::Rotor(0) => lever,
                Input::Rotor(1) => pitch,
                Input::Rotor(2) | Input::Rotor(3) => roll,
                _ => 0.0,
            });
            let s: Vec<Shell> = shells(&p, &pose).into_iter().filter(|s| home(s.name) && moving(s.piece)).collect();
            for a in &s {
                for b in &fixed {
                    let k = bite(a, b);
                    if k > 0.002 {
                        bad.push(format!("{:.0} mm, collective {lever} pitch {pitch} roll {roll}: {} | {}", k * 1000.0, a.place(), b.place()));
                    }
                }
                // one control against another
                for b in s.iter().filter(|b| b.piece > a.piece && a.name.contains("stick") != b.name.contains("stick") && p[b.piece].parent != Some(a.piece)) {
                    let k = bite(a, b);
                    if k > 0.002 {
                        bad.push(format!("{:.0} mm, collective {lever} pitch {pitch} roll {roll}: {} | {}", k * 1000.0, a.place(), b.place()));
                    }
                }
            }
        }
    }
    bad.sort();
    bad.dedup();
    assert!(bad.is_empty(), "{}\n{}", bad.len(), bad.join("\n"));
}
