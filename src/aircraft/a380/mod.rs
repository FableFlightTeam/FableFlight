//! Airbus A380-800 (A380-841: four Rolls-Royce Trent 970-84 turbofans, weight
//! variant WV008), the double-deck long-range airliner. Every dimension the
//! exterior, the flight deck, the flight model and the paint share lives in
//! `dims.rs` (the dimensional contract, with its sources and which figures
//! are estimates); `flight.rs` holds the `Spec` (mass, engines,
//! aerodynamics, limits and handling, with its reference targets and
//! measured results), `deck.rs` the flight deck (and `deck380.wgsl` its
//! displays), `paint.rs` the paint schemes.
//!
//! The exterior is built here, one file per part: `fuselage.rs` (the skin
//! from the radome to the tail cone, the belly fairing, the flight deck
//! section's shell, glazing and window seals, the sixteen passenger doors
//! and three cargo doors, the cabin windows, the gear bays' walls, probes,
//! antennas, drain masts and lights), `wing.rs` (the gull wing, droop noses
//! and slats, the three Fowler flaps a side with the flap-track fairings,
//! ailerons, spoilers, the tip fences with their lights, the inner
//! structure), `engines.rs` (the Trent 970 nacelles, fans, the inboard
//! engines' thrust reversers, the pylons), `tail.rs` (the trimmable
//! stabiliser, elevators, fin, rudders, dischargers, logo lights) and
//! `gear.rs` (the nose, wing and body gears, their stays and doors).
//!
//! # References
//!
//! The numbers are `dims.rs`'s (its header lists them with their tags): the
//! Airbus *A380 Aircraft Characteristics* (AC, rev. Dec 01/25) for the
//! general arrangement, gear, doors, nacelle, clearances, weights and
//! cockpit visibility; EASA TCDS A.110 and E.012; Airbus's *A380 Flight
//! Controls* and *A380 Landing Gear* presentations and van den Bossche
//! (ICAS 2006) for the movables' arrangement. `flight.rs` lists the
//! performance sources, `deck.rs` the flight deck's, `paint.rs` the
//! schemes' photographs; each exterior file names the photographs its
//! shapes were read from. Shapes no drawing gives (sections, fairings,
//! probes, gear parts, the flight deck's furniture) are ESTIMATES, marked
//! [est] where they are set.
//!
//! # Piece names (the contract the tests, damage model and animation key off)
//!
//! "left X" / "right X" pairs come from `Builder::pair` (right side built,
//! left mirrored); left pieces go in `G_LWING`, right in `G_RWING` where
//! they are on a wing. Groups: `G_FUSE` "fuselage", `G_TAIL` "tail",
//! `G_LWING`/`G_RWING`, `G_ENGINE` "flight deck" (the nose section and
//! everything in it or under it), `G_PROP` "radome", `G_GEAR` "gear".
//!
//! Landing gear legs (`Spec::gear` order, `Role::Gear(i)`): 0 nose, 1 left
//! wing gear, 2 right wing gear, 3 left body gear, 4 right body gear.
//!
//! fuselage.rs, tail.rs, gear.rs:
//! - "radome" (G_PROP, fixed), "flight deck section" (G_ENGINE, fixed: the
//!   nose skin from the radome to `D_DECK`; deck.rs's AO bake uses it as the
//!   occluder), "windows" (G_ENGINE, `glass`: the flight deck glazing).
//! - "fuselage" (G_FUSE, fixed), "belly fairing" (G_FUSE, fixed), "tail
//!   cone" (G_TAIL, `Role::TailCone`, from `D_CONE` aft, with the APU exhaust).
//! - Doors (fixed: no `Input` drives them): "left M1 door" .. "right M5
//!   door", "left U1 door" .. "right U3 door", "forward cargo door", "aft
//!   cargo door", "bulk cargo door" (G_FUSE).
//! - "fin" (`Role::Stab`), "stabiliser" (`Role::Stab`, both halves,
//!   trimming with `Input::Trim`), "left inboard elevator", "left outboard
//!   elevator" and right (`Role::Elevator`, `Input::Elevator`), "lower
//!   rudder", "upper rudder" (`Role::Rudder`, `Input::Rudder`), "tail
//!   structure" (`Role::TailStructure`); all G_TAIL.
//! - Nose gear (`Role::Gear(0)`, G_GEAR): "nose leg" (`Input::Gear`),
//!   "nose steering" (`Input::Steer`), "nose oleo" (`Input::Compress(0)`),
//!   "nose wheels" (`Input::Wheel(0)`), "nose drag stay", "nose drag stay
//!   link" (the folding drag stay). Its doors, "left nose door", "right
//!   nose door" (the forward pair, open while the gear passes) and "left
//!   aft nose door", "right aft nose door" (open while it is down), are
//!   G_ENGINE, as on the 747 and the C-130: they hang off the nose section
//!   and go with it when it is lost.
//! - Wing gear (legs 1, 2; G_GEAR): "left wing gear leg", "left wing gear
//!   oleo" (`Compress`), "left wing gear bogie", "left wing gear wheels"
//!   (`Wheel`; the forward axle's), "left wing gear aft wheels", "left wing
//!   gear side stay", "left wing gear side stay link", "left wing gear
//!   door", "left wing gear outer door" (the bay's floor in the wing) and
//!   the right ones.
//! - Body gear (legs 3, 4; G_GEAR): "left body gear leg", "left body gear
//!   oleo", "left body gear bogie", "left body gear wheels", "left body
//!   gear centre wheels", "left body gear aft axle" (turning with
//!   `Input::Steer`) with its "left body gear aft wheels", "left body gear drag
//!   stay", "left body gear drag stay link", "left body gear door", "left
//!   body gear inner door", "left body gear leg door" (open while it is
//!   down) and the right ones.
//! - The main bogies hang front-up in the air (`gear::WING_TILT`,
//!   `gear::BODY_TILT`) and level under the weight.
//!
//! wing.rs, engines.rs:
//! - "left wing", "right wing" (fixed, with the tip fences and lights),
//!   "left wing structure", "right wing structure" (`Role::WingStructure`).
//! - Flaps (`Role::Flap(side)`, `Input::Flaps`): "left inboard flap",
//!   "left mid flap", "left outboard flap" and right. The flap-track
//!   fairings' fixed fore-bodies are part of the wing, their moving tails
//!   part of the flap they ride with (so they go with it when it is lost).
//! - Ailerons (`Role::Aileron(side)`, `Input::Aileron(±1)`): "left inboard
//!   aileron", "left mid aileron", "left outboard aileron" and right.
//! - Spoilers (`Input::Spoiler(±1)`): "left spoiler 1" .. "left spoiler 8"
//!   (1 innermost) and right (`dims::SPOILER_NAMES`).
//! - Leading edge (`Input::Slats`): "left droop nose 1" .. (`dims::DROOP`,
//!   1 innermost) and "left slat 1" .. "left slat 6" (`dims::SLATS`), and
//!   right (`dims::DROOP_NAMES`, `dims::SLAT_NAMES`).
//! - Engines (index 0 inboard, 1 outboard): "left inboard nacelle",
//!   "left outboard nacelle" (fixed, with the pylon), "left inboard fan",
//!   "left outboard fan" (`Role::Prop`, `Input::Prop`), "left inboard
//!   reverser" (`Input::Reverser`; inboard engines ONLY: the outboard
//!   Trents have no reversers) and right. `exhaust` gives the core nozzles'
//!   exits as drawn (the contrails start there).
//!
//! deck.rs: solid furniture under the names `cockpit::blockers` knows
//! ("flight deck panels", "pedestal", "crew seats", "flight deck
//! furnishings"); every clickable control its own moving piece with its
//! hotspot (see deck.rs).
//!
//! # Surfaces for the paint (plane.wgsl)
//!
//! - `pat::FUSE`: the fuselage skin, flight deck section, tail cone, doors'
//!   outer skins, belly fairing. uv = (body z, arc length round the section
//!   from the crown, m; negative on the left). Cut by `window_a380` and
//!   `well_a380`.
//! - no pattern (0): the radome (composite).
//! - `pat::WING`: wing skins; uv = (span station m, chord position m: +
//!   upper surface, − lower). `pat::CTRL`: flaps, ailerons, spoilers,
//!   slats, elevators, rudders (uv as WING). `pat::TAIL`: fin and
//!   stabiliser (the fin's "span" its height above its root).
//! - `pat::NACELLE`: nacelles and pylons; uv = (distance aft of the inlet
//!   lip, arc length round from the top, m). `pat::SPINNER`: the spinners.
//! - Materials: `mat::LIVERY` for everything painted in the scheme,
//!   `mat::GLASS` the flight deck glazing, `mat::EXHAUST` the nozzles,
//!   `mat::LAMP` lenses, `mat::SATIN` wells and interiors, `mat::STEEL` /
//!   `mat::ALU` gear and fittings, `mat::RUBBER` tyres.
//!
//! # Body frame
//!
//! +X right, +Y up, -Z forward; the origin is the reference centre of
//! gravity, at `dims::CG_MAC` (37%) of the mean aerodynamic chord,
//! `dims::ZN` behind the nose and `dims::YG` above the ground at rest on the
//! gear. Drawing positions are given as `d`, the distance back from the
//! nose, and `h`, the height above the ground (`dims::bz`, `dims::by`).
//!
//! # Simulator simplifications
//!
//! - One engine state drives all four Trents (the simulator's
//!   `Engine::Fan` with n = 4): no engine-out, asymmetric thrust or VMCG /
//!   VMCA; the four fans turn together, the E/WD's four engines read alike.
//! - Reverse thrust: the shared reversers act on the total thrust; only the
//!   two inboard engines have reversers (`dims::HAS_REVERSER`, and only
//!   they are drawn), and flight.rs sizes the reverse fraction for that pair.
//! - Fly-by-wire: only the shared load-factor clamp (`Spec::fbw_g`, +2.5 /
//!   -1 g); no alpha protection or floor, attitude or high-speed
//!   protection. The shared law clamps the angle of attack it asks for, so
//!   the held load runs some 10-15% short of 2.5 g low down and reaches it
//!   at height; the pitch damping is set so no full pull overshoots into
//!   the structure's fatigue (plane.rs `an_a380_cannot_overstress_in_normal_law`).
//! - No thrust ratings (full throttle is TOGA at any height), fuel flow
//!   linear in thrust (cruise matched, take-off and approach flows high),
//!   no autobrake or body gear steering, CONF 1+F's automatic retraction
//!   not modelled, VFE / VLE / tyre limits shown but not enforced:
//!   flight.rs's "Simulator limitations" has the full list with numbers.
//! - The passenger and cargo doors have no `Input`: they stay shut. The
//!   body gears' aft axles turn with the nose wheel in the drawing, but the
//!   flight model steers with the nose wheel alone.
//!
//! # Known shortcomings
//!
//! - Every flight deck dimension is estimated round the published eye
//!   (deck.rs "Known departures"); the flap lever has the simulator's six
//!   stops where the real one has five; most of the overhead, the KCCUs,
//!   the MFD and OIT pages are decorative (deck.rs).
//! - The displays: no FMS (a made-up flight plan), the ND's terrain flat,
//!   THR, N2, N3, EGT, oil and brake temperatures estimated from N1
//!   (deck380.wgsl's header).
//! - The wing is rigid in its static MRW shape (no flex); one spoiler input
//!   moves all sixteen panels, roll included (wing.rs).
//! - The thrust reversers' blocker doors are not modelled; the pylons' toe-in
//!   and pitch, the section shapes, the gear's parts and every hinge beyond
//!   the AC's few figures are estimates (engines.rs, gear.rs).
//! - At full thrust held level low down it runs past VMO (no high-speed
//!   protection) to the shared flutter speed, as the 747 does in
//!   `--fly-check` (flight.rs).
mod engines;
mod fuselage;
mod gear;
mod tail;
mod wing;

use crate::airframe::*;
use glam::{Vec2, Vec3};

pub mod deck;
pub mod dims;
pub mod flight;
pub mod paint;
pub use flight::SPEC;

use dims::*;

// ---------------------------------------------------------------- materials

/// The paint: the shader paints `mat::LIVERY` (plane.wgsl `livery_a380`).
const SKIN: Mat = WHITE;
/// Wells, bays and the insides of doors: primer.
const WELL_MAT: Mat = mt(mat::SATIN, 0.30, 0.31, 0.29);
const DARK: Mat = mt(mat::BLACK, 0.02, 0.02, 0.022);
/// The landing gear's paint (gloss light grey).
const STRUT: Mat = mt(mat::PAINT, 0.62, 0.63, 0.64);
const EXHAUST_MAT: Mat = mt(mat::EXHAUST, 0.30, 0.28, 0.26);
const GLASS_MAT: Mat = mt(mat::GLASS, 0.1, 0.1, 0.1);

// ---------------------------------------------------------------- the model

pub fn build() -> Model {
    let mut b = Builder::default();
    fuselage::fuselage(&mut b);
    fuselage::flight_deck(&mut b);
    wing::wings(&mut b);
    engines::engines(&mut b);
    tail::tail(&mut b);
    gear::gear(&mut b);
    bake_ao(&mut b.pieces, &AoBake { vox: 0.25, reach: 16.0, rays: 14, open: &|q, pat| window(q) < 0.0 || (pat != pat::LINING && well(q) < 0.0) });
    // The gear doors were baked shut round the legs standing down through
    // them, but spend most of their time shut in the open air.
    for p in b.pieces.iter_mut().filter(|p| p.name.ends_with(" door") && (p.group == G_GEAR || p.name.contains("nose door"))) {
        for v in p.mesh.v.iter_mut().filter(|v| v.mat[0] == mat::LIVERY) {
            v.col[3] = v.col[3].max(0.85);
        }
    }
    // The flight deck gets its own finer bake, shut in by the nose's skin.
    let mut d = Builder::default();
    deck::build(&mut d);
    let n_deck = d.pieces.len();
    if let Some(k) = b.pieces.iter().position(|p| p.name == "flight deck section") {
        d.fixed("skin (occluder)", G_ENGINE, b.pieces[k].mesh.clone());
    }
    bake_ao(&mut d.pieces, &AoBake { vox: 0.04, reach: 3.0, rays: 24, open: &|q, _| window(q) < 0.0 });
    let off = b.pieces.len();
    for mut p in d.pieces.into_iter().take(n_deck) {
        p.parent = p.parent.map(|i| i + off);
        b.pieces.push(p);
    }
    Model::finish(b.pieces)
}

/// The middle of engine e's core nozzle exit (0 inboard, 1 outboard), right
/// side, body frame, as engines.rs draws it (its toe-in and pitch): the
/// contrails' emitter. The left engines' are its mirror image.
pub fn exhaust(e: usize) -> Vec3 {
    engines::core_exit(e)
}

// ---------------------------------------------------------------- shared helpers

/// Mirror a right-side mesh to the left, winding its triangles back.
fn mirrored(m: &Mesh) -> Mesh {
    let mut l = m.mirror_x();
    for t in l.i.chunks_mut(3) {
        t.swap(1, 2);
    }
    l
}

/// The right half and its mirror image, the left's uv.y negative (the
/// fuselage skin convention: arc length round from the crown).
fn both_sides(r: Mesh) -> Mesh {
    let mut l = mirrored(&r);
    for v in &mut l.v {
        v.uv[1] = -v.uv[1];
    }
    let mut m = r;
    m.append(&l);
    m
}

/// Pieces whose name is one of a left/right pair (the side's index).
#[cfg(test)]
fn side_of(name: &str) -> Option<usize> {
    if name.starts_with("left ") {
        Some(0)
    } else if name.starts_with("right ") {
        Some(1)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_builds_whole_and_to_size() {
        let t0 = std::time::Instant::now();
        let m = build();
        let (c, h) = m.bounds();
        let nv: usize = m.pieces.iter().map(|p| p.mesh.v.len()).sum();
        for p in &m.pieces {
            assert!(!p.mesh.i.is_empty(), "{} is empty", p.name);
            assert!(p.mesh.v.iter().all(|v| v.pos.iter().chain(v.nrm.iter()).all(|x| x.is_finite())), "{} has NaNs", p.name);
        }
        let len = h.z * 2.0;
        let span = h.x * 2.0;
        let top = c.y + h.y + YG;
        println!("A380: {} pieces, {nv} vertices, {:.1} s; length {len:.2} m, span {span:.2} m, height {top:.2} m", m.pieces.len(), t0.elapsed().as_secs_f64());
        assert!((len - LENGTH).abs() < 0.4, "{len}");
        assert!((span - B).abs() < 0.4, "{span}");
        assert!((top - HEIGHT).abs() < 0.4, "{top}");
    }

    /// The pieces the damage model, the animation and the other agents' tests
    /// key off are all there, with their roles (the list in the module docs).
    #[test]
    fn pieces_have_their_roles() {
        let m = build();
        let role = |n: &str| m.pieces.iter().find(|p| p.name == n).map(|p| p.role).unwrap_or_else(|| panic!("no {n}"));
        assert_eq!(role("tail cone"), Role::TailCone);
        for (s, side) in [("left", 0u8), ("right", 1)] {
            for k in ["inboard", "mid", "outboard"] {
                assert_eq!(role(&format!("{s} {k} flap")), Role::Flap(side));
                assert_eq!(role(&format!("{s} {k} aileron")), Role::Aileron(side));
            }
            for k in ["inboard", "outboard"] {
                assert_eq!(role(&format!("{s} {k} elevator")), Role::Elevator);
                assert_eq!(role(&format!("{s} {k} fan")), Role::Prop);
                role(&format!("{s} {k} nacelle"));
            }
            assert_eq!(role(&format!("{s} wing structure")), Role::WingStructure(side));
            role(&format!("{s} inboard reverser"));
            assert!(m.pieces.iter().all(|p| p.name != format!("{s} outboard reverser")), "the outboard Trents have no reversers");
            for n in SPOILER_NAMES[side as usize].iter().chain(DROOP_NAMES[side as usize].iter()).chain(SLAT_NAMES[side as usize].iter()) {
                role(n);
            }
            assert_eq!(role(&format!("{s} wing gear wheels")), Role::Gear(1 + side));
            assert_eq!(role(&format!("{s} body gear wheels")), Role::Gear(3 + side));
            assert_eq!(role(&format!("{s} wing gear leg")), Role::Gear(1 + side));
            assert_eq!(role(&format!("{s} body gear leg")), Role::Gear(3 + side));
        }
        assert_eq!(role("upper rudder"), Role::Rudder);
        assert_eq!(role("lower rudder"), Role::Rudder);
        assert_eq!(role("fin"), Role::Stab);
        assert_eq!(role("stabiliser"), Role::Stab);
        assert_eq!(role("tail structure"), Role::TailStructure);
        assert_eq!(role("nose wheels"), Role::Gear(0));
        assert_eq!(role("nose leg"), Role::Gear(0));
        for n in ["radome", "fuselage", "flight deck section", "belly fairing", "left wing", "right wing"] {
            role(n);
        }
        assert!(m.pieces.iter().any(|p| p.glass && p.name == "windows"));
        // Left and right pieces belong to their side's wing where they are on a wing.
        for p in &m.pieces {
            if let Some(s) = side_of(p.name) {
                if p.group == G_LWING || p.group == G_RWING {
                    assert_eq!(p.group, [G_LWING, G_RWING][s], "{}", p.name);
                }
            }
        }
    }

    fn posed(m: &Model, gear: f64, flaps: f64) -> Vec<glam::Mat4> {
        let mut p = crate::plane::Plane::spawn(&SPEC, 0.6, -2.1, 1000.0, 0.0, 120.0);
        p.gear = gear;
        p.flaps = flaps;
        p.pose(&m.pieces)
    }
    fn world_box(m: &Model, pose: &[glam::Mat4], name: &str) -> (Vec3, Vec3) {
        let i = m.pieces.iter().position(|p| p.name == name).unwrap_or_else(|| panic!("no {name}"));
        m.pieces[i].mesh.v.iter().map(|v| pose[i].transform_point3(Vec3::from(v.pos))).fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(lo, hi), q| (lo.min(q), hi.max(q)))
    }

    /// Down in the air (oleos fully extended) the tyres hang `*_SQUAT` below
    /// the ground line they stand on at rest; up, the wheels are inside the
    /// skin over them.
    #[test]
    fn gear_stands_and_stows() {
        let m = build();
        let down = posed(&m, 1.0, 0.0);
        let up = posed(&m, 0.0, 0.0);
        // (the main bogies hang front-up in the air: their forward axle's wheels ride that much higher)
        for (n, squat, tilt) in [("nose wheels", NOSE_SQUAT, 0.0), ("right wing gear wheels", MAIN_SQUAT, -WING_AXLES_DZ[0] * gear::WING_TILT.sin()), ("right body gear wheels", MAIN_SQUAT, -BODY_AXLES_DZ[0] * gear::BODY_TILT.sin())] {
            let (lo, _) = world_box(&m, &down, n);
            assert!((lo.y - (by(0.0) - squat + tilt)).abs() < 0.04, "{n} is not on the ground (fully extended): {lo}");
            let (lo, hi) = world_box(&m, &up, n);
            let c = (lo + hi) * 0.5;
            println!("{n} up: {lo:.2} .. {hi:.2} (skin {:.2})", skin_bottom(c.z, c.x));
            assert!(c.y > skin_bottom(c.z, c.x) + 0.2 && lo.y > skin_bottom(c.z, c.x) - 0.05, "{n} stowed below the skin: {lo} (skin {:.2})", skin_bottom(c.z, c.x));
        }
    }

    /// The flaps go back and down; the slats forward and down; the droop
    /// noses' leading edges down.
    #[test]
    fn high_lift_moves_the_right_way() {
        let m = build();
        let up = posed(&m, 1.0, 0.0);
        let full = posed(&m, 1.0, 1.0);
        for n in ["right inboard flap", "right mid flap", "right outboard flap"] {
            let (a0, a1) = world_box(&m, &up, n);
            let (b0, b1) = world_box(&m, &full, n);
            assert!(b1.z > a1.z + 0.3 && b0.y < a0.y - 0.3, "{n}: up {a0}..{a1}, full {b0}..{b1}");
        }
        // The slats (CONF 1 on: slats out, flaps up) run forward and down; the droop noses turn down.
        let slats = {
            let mut p = crate::plane::Plane::spawn(&SPEC, 0.6, -2.1, 1000.0, 0.0, 120.0);
            (p.gear, p.flaps, p.slats) = (1.0, 0.0, 1.0);
            p.pose(&m.pieces)
        };
        for n in ["right slat 1", "right slat 4", "right slat 6", "left slat 3"] {
            let (a0, a1) = world_box(&m, &up, n);
            let (b0, b1) = world_box(&m, &slats, n);
            assert!(b0.z < a0.z - 0.2 && b0.y < a0.y - 0.1, "{n}: in {a0}..{a1}, out {b0}..{b1}");
        }
        for n in ["right droop nose 1", "left droop nose 2"] {
            // (its leading edge: the vertex furthest forward at rest)
            let i = m.pieces.iter().position(|p| p.name == n).unwrap();
            let v = m.pieces[i].mesh.v.iter().map(|v| Vec3::from(v.pos)).min_by(|a, b| up[i].transform_point3(*a).z.total_cmp(&up[i].transform_point3(*b).z)).unwrap();
            let (a, b) = (up[i].transform_point3(v), slats[i].transform_point3(v));
            assert!(b.y < a.y - 0.1, "{n}: leading edge {a} -> {b}");
        }
    }
}
