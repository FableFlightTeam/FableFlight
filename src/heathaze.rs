//! The heat haze behind a jet's engines, for the aircraft that have no exhaust
//! plume of their own (the airliners, the business jet, the turboprop, a
//! downloaded jet): the air behind each nozzle shimmers, what lies beyond it
//! wavering in the hot, turbulent jet. Most visible on the ground, down a
//! runway behind an airliner spooling up, and at any power once looked along.
//!
//! Each engine gets three long quads crossed along its jet axis, made of the
//! plume material (`mat::PLUME`, layer 4) so `plane.wgsl` `jet_haze` bends the
//! scene seen through them by how hard the engines run. They are glass pieces:
//! drawn in the transparent pass, no part of the shadows or the depth.

use crate::aircraft::{Engine, Spec};
use crate::airframe::{mat, mt, Anim, Mesh, Model, Piece, Role, Vis};
use crate::contrails::spec_engines;
use glam::Vec3;

/// The plume material's layer `jet_haze` draws (plane.wgsl `plume`).
pub const LAYER: f32 = 4.0;

/// Radius (m) of an engine's exhaust at the nozzle from its thrust (N): a
/// T56 turboprop's tailpipe ~0.35, a BR725 ~0.55, a PW4056's core and fan
/// ~1.0, a Trent XWB ~1.25 [est, sized to the nozzles].
pub fn nozzle_radius(thrust: f64) -> f32 {
    (0.5 * (thrust / 60_000.0).max(0.0).sqrt()).clamp(0.3, 1.4) as f32
}

/// How far back (m) the shimmer reaches behind a nozzle of radius `r`: the
/// jet stays hot enough to bend the light for some 25-30 diameters [est].
pub fn haze_length(r: f32) -> f32 {
    r * 28.0
}

/// Three crossed quads along +Z (aft) from `at`, `len` long, widening from
/// `r` to three times that, and discs across the jet (what is seen looking
/// up or down it, when the quads are edge-on). uv.x how far aft (0 at the
/// nozzle, 1 at the end); col.x the radius at the nozzle, col.yz where on
/// the cross-section (-1..1 out to the haze's edge, interpolated).
fn haze_mesh(m: &mut Mesh, at: Vec3, r: f32, len: f32) {
    let at_ = |u: f32, v: f32| mt(mat::PLUME, r, u, v).x(LAYER);
    const ROWS: usize = 6;
    for k in 0..3 {
        let a = k as f32 * std::f32::consts::PI / 3.0;
        let across = Vec3::new(a.cos(), a.sin(), 0.0);
        let n = Vec3::new(-a.sin(), a.cos(), 0.0);
        let base = m.v.len() as u32;
        for j in 0..=ROWS {
            let t = j as f32 / ROWS as f32;
            let w = r * (1.0 + 2.0 * t);
            let p = at + Vec3::Z * (len * t);
            m.push(p - across * w, n, [t, -1.0], &at_(-1.0, 0.0), 0.0);
            m.push(p + across * w, n, [t, 1.0], &at_(1.0, 0.0), 0.0);
        }
        for j in 0..ROWS as u32 {
            let i = base + j * 2;
            m.i.extend_from_slice(&[i, i + 1, i + 3, i, i + 3, i + 2]);
        }
    }
    const DISCS: usize = 6;
    for j in 0..DISCS {
        let t = 0.06 + 0.8 * j as f32 / (DISCS - 1) as f32;
        let w = r * (1.0 + 2.0 * t);
        let c = at + Vec3::Z * (len * t);
        let base = m.v.len() as u32;
        for (u, v) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            m.push(c + Vec3::new(u * w, v * w, 0.0), Vec3::Z, [t, 0.0], &at_(u, v), 0.0);
        }
        m.i.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
}

/// Add the heat haze pieces (one a side, so it goes with a lost wing) to a
/// jet's model, unless it already draws its own exhaust plume.
pub fn add(spec: &Spec, model: &mut Model) {
    let Engine::Fan(fe) = &spec.engine else { return };
    if model.pieces.iter().any(|p| p.name == "afterburner" || p.name.ends_with("plume") || p.name == "heat haze") {
        return;
    }
    let r = nozzle_radius(fe.thrust);
    let len = haze_length(r);
    // One piece per breakable group the engines hang from (G_LWING, G_RWING,
    // G_FUSE, G_TAIL, G_ENGINE), so the haze goes with a lost wing or tail.
    let mut sides: Vec<(usize, Mesh)> = Vec::new();
    for e in spec_engines(spec, 0) {
        let at = match sides.iter().position(|(g, _)| *g == e.group) {
            Some(i) => i,
            None => {
                sides.push((e.group, Mesh::default()));
                sides.len() - 1
            }
        };
        haze_mesh(&mut sides[at].1, e.pos, r, len);
    }
    for (group, mesh) in sides {
        if mesh.v.is_empty() {
            continue;
        }
        model.pieces.push(Piece {
            hotspot: None,
            name: "heat haze",
            mesh,
            group,
            parent: None,
            pivot: Vec3::ZERO,
            axis: Vec3::X,
            anim: Anim::Fixed,
            role: Role::Other,
            vis: Vis::Always,
            glass: true,
            occluder: false,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aircraft;

    #[test]
    fn airliners_get_a_haze_behind_every_engine_and_fighters_keep_their_plume() {
        let mut m = (aircraft::b747::SPEC.build)();
        add(&aircraft::b747::SPEC, &mut m);
        let haze: Vec<&Piece> = m.pieces.iter().filter(|p| p.name == "heat haze").collect();
        assert_eq!(haze.len(), 2, "a piece a wing");
        // four engines: three quads of (6 + 1) * 2 vertices and six discs of 4
        assert_eq!(haze.iter().map(|p| p.mesh.v.len()).sum::<usize>(), 4 * (3 * 14 + 6 * 4));
        assert!(haze.iter().all(|p| p.glass && !p.occluder && p.mesh.v.iter().all(|v| v.mat[0] == mat::PLUME && v.mat[3] == LAYER)));
        // It starts at the nozzles and streams aft (+Z).
        let zmin = haze.iter().flat_map(|p| p.mesh.v.iter()).map(|v| v.pos[2]).fold(f32::MAX, f32::min);
        let zmax = haze.iter().flat_map(|p| p.mesh.v.iter()).map(|v| v.pos[2]).fold(f32::MIN, f32::max);
        assert!(zmax - zmin > 20.0, "{zmin}..{zmax}");

        let mut f = (aircraft::fa18::SPEC.build)();
        let n = f.pieces.len();
        add(&aircraft::fa18::SPEC, &mut f);
        assert_eq!(f.pieces.len(), n, "the Hornet has its own plume");

        let mut c = (aircraft::c172::SPEC.build)();
        let n = c.pieces.len();
        add(&aircraft::c172::SPEC, &mut c);
        assert_eq!(c.pieces.len(), n, "no haze on a piston single");
    }
}
