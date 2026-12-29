//! The damage model's checks (`damage.rs`), on the H145 (and the scenarios on the UH-1H): a rotor strike at
//! full rotor speed breaks blades and throws the pieces; a sustained
//! overspeed bends the blades before one lets go; a gentle touchdown breaks
//! nothing; a hard landing spreads the skids without a crash; nothing goes
//! non-finite while it comes apart, and every wreck comes to an end.

use super::damage::YIELD;
use super::*;
use crate::aircraft::h145;
use crate::plane::{Controls, Impact, Plane};
use crate::world::World;
use std::sync::Arc;

fn flat_world() -> World {
    let dir = std::env::temp_dir().join("fablegame-test-cache");
    let src = Arc::new(crate::sources::Sources::new(crate::fetch::Fetcher::new(dir, true), String::new()));
    let mut w = World::new(crate::sources::Loader::new(src, 0), 14);
    w.flat = Some(0.0);
    w
}

fn rc() -> &'static Rotorcraft {
    &h145::flight::ROTOR
}

/// Hovering over flat ground with the skids `agl` metres up, then set up as `scenario` (`Plane::apply_damage`).
fn near_ground(agl: f64, damage: &str) -> Plane {
    near_ground_in(&h145::SPEC, agl, damage)
}

fn near_ground_in(spec: &'static crate::aircraft::Spec, agl: f64, damage: &str) -> Plane {
    let low = spec.gear.iter().map(|l| l.at.y).fold(f64::MAX, f64::min);
    let mut p = Plane::spawn(spec, 0.6, -2.1, agl - low, 0.0, 0.0);
    p.fuel = 0.5 * spec.fuel_kg;
    let (_, n, u) = crate::geo::enu(p.pos);
    p.heli_air_start(spec.rotor.unwrap(), n, u, 0.0);
    p.apply_damage(damage);
    p
}

/// Steps `secs` (collective held where it was), the state finite throughout;
/// the impact that ends it, if any.
fn run(p: &mut Plane, w: &World, secs: f64, each: impl FnMut(&mut Plane, f64)) -> Option<Impact> {
    run_with(p, w, secs, &Controls { throttle_set: None, ..Default::default() }, each)
}

fn run_with(p: &mut Plane, w: &World, secs: f64, c: &Controls, mut each: impl FnMut(&mut Plane, f64)) -> Option<Impact> {
    for k in 0..(secs * 180.0) as usize {
        if let Some(i) = p.step(1.0 / 180.0, c, w) {
            assert!(i.pos.is_finite() && i.vel.is_finite());
            return Some(i);
        }
        let h = p.heli().unwrap();
        assert!(p.pos.is_finite() && p.vel.is_finite() && p.omega.is_finite() && p.rot.is_finite() && h.is_finite(), "non-finite at {:.2} s: {:?}", k as f64 / 180.0, p.notes);
        assert!(p.dmg.vibe.is_finite() && p.shed.iter().all(|s| s.kick.is_finite()));
        if std::env::var("HELI_TRACE").is_ok() && k % 18 == 0 {
            let up = p.pos.normalize();
            let h = p.heli().unwrap();
            eprintln!("{:5.2} s alt {:6.2} vs {:+5.2} gnd {} skid {:.2} nr {:.3} up {:.2} w {:.2} blades {:?} unb {:.0} vibe {:.2}", k as f64 / 180.0, p.pos.length() - crate::geo::R, p.vel.dot(up), p.on_ground, h.skid_load, h.nr(p.spec.rotor.unwrap()), (p.rot.inverse() * up).y, p.omega.length(), blades_left(p), h.harm.unbalance, p.dmg.vibe);
        }
        each(p, k as f64 / 180.0);
    }
    None
}

fn blades_left(p: &Plane) -> Vec<f32> {
    p.dmg.blades[..p.spec.rotor.unwrap().main.blades].to_vec()
}

#[test]
fn a_rotor_strike_at_full_rotor_speed_breaks_blades_and_throws_them() {
    let w = flat_world();
    let mut p = near_ground(2.0, "crash=rotor-strike");
    let mut shed = 0;
    let mut notes = Vec::new();
    let mut struck_at = None;
    let end = run(&mut p, &w, 25.0, |p, t| {
        shed += p.shed.len();
        // (what the game would take: the pieces thrown along the blades' path)
        for s in p.shed.drain(..) {
            assert!(s.local && s.axis.is_some() || s.rigid, "a rotor piece goes on turning");
        }
        notes.extend(p.notes.drain(..));
        if struck_at.is_none() && p.dmg.blades.iter().any(|b| *b < 1.0) {
            struck_at = Some(t);
        }
    });
    eprintln!("blades {:?}, {shed} pieces, struck at {struck_at:?}, notes {notes:?}, ended {:?}", blades_left(&p), end.as_ref().map(|_| p.cause));
    assert!(notes.iter().any(|n| n.starts_with("ROTOR STRIKE")), "{notes:?}");
    assert!(blades_left(&p).iter().filter(|b| **b < 0.9).count() >= 2, "{:?}", blades_left(&p));
    assert!(shed >= 3, "{shed} pieces thrown");
    // not an instant crash: it plays out, and then ends where it came to rest
    assert!(struck_at.is_some_and(|t| t < 3.0));
    assert!(end.is_some(), "the wreck should end the flight once at rest");
}

#[test]
fn a_sustained_overspeed_warps_the_blades_before_one_fails() {
    let w = flat_world();
    let mut p = near_ground(1_500.0, "");
    let vne = rc().limits.vne_at(0.0);
    // (a wind tunnel: held at 1.35 VNE, level, whatever the rotor does)
    let (_, n, u) = crate::geo::enu(p.pos);
    p.heli_air_start(rc(), n, u, 1.35 * vne);
    let (pos0, rot0) = (p.pos, p.rot);
    let (mut warped, mut failed, mut vibe_warped) = (None, None, 0.0f32);
    run(&mut p, &w, 90.0, |p, t| {
        p.notes.clear();
        if failed.is_none() {
            p.vel = n * (1.35 * vne);
            p.pos = pos0 + n * (1.35 * vne * t);
            p.rot = rot0;
            p.omega = DVec3::ZERO;
        }
        let h = p.heli().unwrap();
        let worst = h.harm.strain.iter().cloned().fold(0.0, f64::max);
        if warped.is_none() && worst >= YIELD {
            warped = Some(t);
        }
        if warped.is_some() && failed.is_none() {
            vibe_warped = vibe_warped.max(p.dmg.vibe);
        }
        if failed.is_none() && p.dmg.blades.iter().any(|b| *b < 1.0) {
            failed = Some(t);
            let tip = h.rotor.blades.iter().map(|b| b.warp[0].abs()).fold(0.0, f64::max);
            eprintln!("failed at {t:.1} s, the tips bent up to {tip:.2} m, vibration {vibe_warped:.2}");
            assert!(tip > 0.1);
        }
    });
    eprintln!("warped at {warped:?}, failed at {failed:?}");
    let (wt, ft) = (warped.expect("the blades bend"), failed.expect("a blade lets go"));
    assert!(wt > 1.0, "progressive, not instant: bent at {wt:.1} s");
    assert!(ft > wt + 1.0, "bent first ({wt:.1} s), then gone ({ft:.1} s)");
    assert!(vibe_warped > 0.3, "a bent rotor shakes: {vibe_warped}");
}

#[test]
fn flying_within_the_limits_strains_nothing() {
    let w = flat_world();
    let mut p = near_ground(1_500.0, "");
    let vne = rc().limits.vne_at(0.0);
    let (_, n, u) = crate::geo::enu(p.pos);
    p.heli_air_start(rc(), n, u, 0.92 * vne);
    run(&mut p, &w, 20.0, |_, _| {});
    let h = p.heli().unwrap();
    // (the air start's settling may leave a trace: far from a lasting bend)
    assert!(h.harm.strain.iter().all(|s| *s < 0.02 * YIELD), "{:?}", h.harm.strain);
    assert!(h.rotor.blades.iter().all(|b| b.warp == [0.0; 3]));
    assert!(h.harm.unbalance < 1.0 && blades_left(&p).iter().all(|b| *b == 1.0));
}

#[test]
fn a_gentle_touchdown_breaks_nothing() {
    let w = flat_world();
    let mut p = near_ground(0.6, "");
    let up = p.pos.normalize();
    p.vel = -up * 0.8;
    // (the collective lowered smoothly: it settles on, and stays)
    let lever = p.throttle;
    let mut notes = Vec::new();
    let mut end = None;
    let (mut sink, mut down, mut lv) = (0.0f64, false, lever);
    for _ in 0..100 {
        // (sinking at 0.6 m/s on the collective until the skids touch, then it goes down)
        down |= p.on_ground;
        let vs = p.vel.dot(p.pos.normalize());
        lv = if down { 0.4 * lever } else { (lv - 0.02 * (vs + 0.6)).clamp(0.5 * lever, 1.2 * lever) };
        let c = Controls { throttle_set: Some(lv), ..Default::default() };
        end = end.or(run_with(&mut p, &w, 0.1, &c, |p, _| {
            notes.extend(p.notes.drain(..));
            if !p.on_ground {
                sink = sink.max(-p.vel.dot(p.pos.normalize()));
            }
        }));
    }
    eprintln!("touched down at {sink:.2} m/s");
    assert!(end.is_none(), "{}", p.cause);
    assert!(p.on_ground, "it should be down");
    assert_eq!(p.dmg.skid, [0.0; 2]);
    assert!(blades_left(&p).iter().all(|b| *b == 1.0) && p.dmg.tail_rotor == 1.0 && !p.dmg.mast && p.dmg.hull == 0.0);
    assert!(notes.is_empty(), "{notes:?}");
    assert!(p.heli().unwrap().over.touchdown < 1.5);
}

#[test]
fn a_hard_landing_spreads_the_skids_and_a_harder_one_collapses_them() {
    let w = flat_world();
    let mut p = near_ground(0.3, "crash=hard-landing");
    let mut notes = Vec::new();
    let end = run(&mut p, &w, 5.0, |p, _| notes.extend(p.notes.drain(..)));
    eprintln!("hard: skids {:?}, notes {notes:?}", p.dmg.skid);
    assert!(end.is_none(), "a hard landing is not a crash: {}", p.cause);
    // (the hover's slight left bank: the left skid takes it first, and most)
    assert!(p.dmg.skid.iter().any(|s| *s > 0.0) && p.dmg.skid.iter().all(|s| *s < crate::damage::SKID_COLLAPSED), "{:?}", p.dmg.skid);
    assert!(notes.iter().any(|n| n.contains("SKID SPREAD")));
    assert!(blades_left(&p).iter().all(|b| *b == 1.0));

    let mut p = near_ground(0.3, "crash=collapse");
    run(&mut p, &w, 5.0, |p, _| p.notes.clear());
    eprintln!("harder: skids {:?}", p.dmg.skid);
    assert!(p.dmg.skid.iter().any(|s| *s >= crate::damage::SKID_COLLAPSED), "{:?}", p.dmg.skid);
}

#[test]
fn a_tail_strike_destroys_the_fenestron_and_it_spins() {
    let w = flat_world();
    let mut p = near_ground(1.5, "crash=tail-strike");
    let mut yaw = 0.0f64;
    run(&mut p, &w, 2.0, |p, _| {
        p.notes.clear();
        yaw = yaw.max(p.omega.y.abs());
    });
    eprintln!("fan {}, tail {}, yaw rate {yaw:.2}", p.dmg.tail_rotor, p.dmg.tail.is_some());
    assert!(p.dmg.tail_rotor == 0.0 || p.dmg.tail.is_some());
}

#[test]
fn nothing_goes_non_finite_while_it_comes_apart() {
    let w = flat_world();
    for (scenario, agl) in [("rotor-strike", 2.0), ("tail-strike", 1.5), ("rollover", 0.02), ("collapse", 0.3), ("hard-landing", 0.3)] {
        let mut p = near_ground(agl, &format!("crash={scenario}"));
        let end = run(&mut p, &w, 30.0, |p, _| {
            p.notes.clear();
            p.shed.clear();
        });
        eprintln!("{scenario}: ended {:?} ({}), blades {:?}, mast {}, skids {:?}", end.is_some(), p.cause, blades_left(&p), p.dmg.mast, p.dmg.skid);
        if matches!(scenario, "rotor-strike" | "rollover") {
            assert!(end.is_some(), "{scenario}: the wreck should come to an end");
        }
    }
    // the mast shearing under an out-of-balance rotor, in the air
    let mut p = near_ground(800.0, "blade0=0.3,blade2=0.5");
    let mut gone = None;
    run(&mut p, &w, 15.0, |p, t| {
        p.notes.clear();
        p.shed.clear();
        if gone.is_none() && p.dmg.mast {
            gone = Some(t);
        }
    });
    eprintln!("two blades short: the mast went at {gone:?}");
    assert!(gone.is_some(), "a rotor that far out of balance tears itself off");
}

/// Blades that meet the ground break or fold, and a folded one stays bent
/// (as drawn: `rotor_draw`), lifts less and shakes the aircraft.
#[test]
fn blades_that_graze_the_ground_bend_and_stay_bent() {
    let w = flat_world();
    let (mut bent, mut broken) = (0, 0);
    for agl in [1.2, 1.6, 2.0, 2.4, 2.8] {
        let mut p = near_ground(agl, "crash=rotor-strike");
        let (mut kinks, mut notes) = (vec![[0.0f64; 3]; rc().main.blades], Vec::new());
        run(&mut p, &w, 12.0, |p, _| {
            p.shed.clear();
            notes.extend(p.notes.drain(..));
            for (k, b) in p.heli().unwrap().rotor.blades.iter().enumerate() {
                if b.kink[0] > 0.0 {
                    kinks[k] = b.kink;
                }
            }
        });
        let h = p.heli().unwrap();
        let kept = h.rotor.blades.iter().filter(|b| b.kink[0] > 0.0).count();
        eprintln!("{agl} m: blades {:?}, bent {kinks:.2?}, {kept} still bent, {notes:?}", blades_left(&p));
        bent += notes.iter().filter(|n| n.starts_with("BLADE BENT")).count();
        broken += blades_left(&p).iter().filter(|b| **b < 0.95).count();
        for (k, b) in h.rotor.blades.iter().enumerate().filter(|(_, b)| b.kink[0] > 0.0) {
            let d = p.rotor_draw(crate::airframe::Role::Blade(k as u8));
            assert!(d[2][1] > 0.0 && d[2][2] > 0.1, "a bent blade is drawn bent: {d:?}");
            assert!(b.integrity < 1.0);
        }
    }
    assert!(bent >= 3 && broken >= 5, "{bent} bent, {broken} broken");
}

/// A crash leaves no pristine rotor on the wreck if it was turning.
#[test]
fn a_crash_wrecks_the_turning_rotor() {
    let mut p = near_ground(50.0, "");
    p.heli_crash_rotor();
    let h = p.heli().unwrap();
    assert!((0..rc().main.blades).all(|k| p.dmg.blades[k] < 0.95 || h.rotor.blades[k].kink[0] > 0.0));
}

/// With the tail boom gone every light on it has gone too, and those on the
/// fuselage have not (the beacon on the fin once stayed behind, blinking).
#[test]
fn the_tail_takes_its_lights_with_it() {
    use crate::airframe::lamp;
    let m = (h145::SPEC.build)();
    let mut p = near_ground(50.0, "");
    let shown = |p: &Plane| -> Vec<crate::airframe::Lamp> {
        m.lamps().into_iter().filter(|l| l.id != lamp::DOME as u32).filter(|l| {
            let q = &m.pieces[l.piece];
            !p.dmg.hidden(q) && p.dmg.tears_for(q).iter().all(|t| t.keeps(l.at))
        }).collect()
    };
    let whole = shown(&p);
    let mut hs = p.heli.take().unwrap();
    p.lose_boom(&mut hs, rc(), 4.0, "TEST");
    p.heli = Some(hs);
    let left = shown(&p);
    eprintln!("{} lights, {} without the tail: {left:?}", whole.len(), left.len());
    assert!(whole.iter().any(|l| l.at.z > 7.0 && l.id == lamp::BEACON as u32));
    assert!(left.iter().all(|l| l.at.z < 3.0), "a light hangs in the air");
    assert_eq!(left.len(), whole.iter().filter(|l| l.at.z < 3.0).count());
}

/// The Fenestron's fan goes round as it is drawn, the same way, never
/// more than half its blades' spacing a frame (which would look still, or backwards).
#[test]
fn the_drawn_fan_turns() {
    let mut p = near_ground(50.0, "");
    let spacing = std::f64::consts::TAU / rc().anti.blades as f64;
    for fps in [30.0, 60.0, 144.0] {
        for _ in 0..50 {
            let a = p.heli().unwrap().show_fan;
            p.rotor_show(1.0 / fps);
            let d = (p.heli().unwrap().show_fan - a).rem_euclid(std::f64::consts::TAU);
            assert!(d > 0.2 * spacing && d < 0.45 * spacing, "{fps} fps: {d}");
        }
    }
    let m = (h145::SPEC.build)();
    let fan = m.pieces.iter().find(|q| q.name == "fenestron fan").unwrap();
    assert!(fan.vis == crate::airframe::Vis::Always, "its blades are drawn at any speed");
}

/// Each skid tube's lowest point as it is drawn (`Plane::pose`), metres
/// over the flat ground (the world's sea level).
fn skid_bottoms(p: &Plane, model: &crate::airframe::Model) -> [f64; 2] {
    let spec = &h145::SPEC;
    let pose = p.pose(&model.pieces);
    let cg = DVec3::new(0.0, 0.0, (p.cg() - spec.cg[0]) * spec.mac);
    let mut low = [f64::MAX; 2];
    for (i, pc) in model.pieces.iter().enumerate() {
        let s = match pc.name {
            "left skid" => 0,
            "right skid" => 1,
            _ => continue,
        };
        for v in &pc.mesh.v {
            let b = pose[i].transform_point3(glam::Vec3::from(v.pos)).as_dvec3();
            low[s] = low[s].min(crate::geo::pos_to_lla(p.pos + p.rot * (b - cg)).2);
        }
    }
    low
}

/// Standing parked, the skids are drawn on the ground (not sunk into it,
/// nor floating over it), the cross tubes bent a few centimetres by the
/// weight.
#[test]
fn the_skids_stand_on_the_ground_and_bend_under_the_weight() {
    let w = flat_world();
    let model = (h145::SPEC.build)();
    let mut p = Plane::spawn_ground(&h145::SPEC, 0.6, -2.1, 0.0, 0.0, 0.0);
    p.hold = false;
    p.cold_and_dark();
    let c = Controls { throttle_set: Some(0.0), ..Default::default() };
    run_with(&mut p, &w, 5.0, &c, |p, _| p.notes.clear());
    let h = p.heli().unwrap();
    let low = skid_bottoms(&p, &model);
    eprintln!("parked: skids' undersides {:.4} / {:.4} m, cross tubes bent {:?} m, load {:.2}", low[0], low[1], h.skid_flex, h.skid_load);
    for s in 0..2 {
        assert!((-0.006..0.010).contains(&low[s]), "side {s}: the skid drawn {:.3} m off the ground", low[s]);
        // (est. about 4 cm on average at 2,340 kg: `h145::skid`'s springs;
        // the CG is near the aft cross tube, which takes most of it)
        let [front, aft] = h.skid_flex[s];
        assert!((0.005..0.03).contains(&front) && (0.03..0.08).contains(&aft) && (0.025..0.055).contains(&(0.5 * (front + aft))), "side {s}: bent {front:.3} / {aft:.3} m");
    }
    assert_eq!(p.dmg.skid, [0.0; 2]);
}

/// A hard landing's lasting sag and the ground's push are drawn as the
/// physics has them: the spread skid still sits on the ground.
#[test]
fn a_spread_skid_is_drawn_where_it_sits() {
    let w = flat_world();
    let model = (h145::SPEC.build)();
    for scenario in ["hard-landing", "collapse"] {
        let mut p = near_ground(0.3, &format!("crash={scenario}"));
        let c = Controls { throttle_set: Some(0.0), ..Default::default() };
        run(&mut p, &w, 3.0, |p, _| p.notes.clear());
        run_with(&mut p, &w, 3.0, &c, |p, _| p.notes.clear());
        let low = skid_bottoms(&p, &model);
        eprintln!("{scenario}: sag {:?}, bent {:?}, undersides {:.3} / {:.3} m", p.dmg.skid, p.heli().unwrap().skid_flex, low[0], low[1]);
        assert!(p.on_ground);
        for s in 0..2 {
            assert!((-0.012..0.03).contains(&low[s]), "{scenario}, side {s}: the skid drawn {:.3} m off the ground", low[s]);
        }
        assert!(!p.dmg.skid_gone(0) && !p.dmg.skid_gone(1), "{scenario}: a skid torn off");
    }
}

/// Sliding sideways onto the ground, the leading skid digs in and is torn
/// off: it goes as debris, the cabin comes down on that side, and the
/// physics stays finite.
#[test]
fn a_skid_that_digs_in_sideways_is_torn_off() {
    let w = flat_world();
    let mut p = near_ground(0.3, "crash=skid-tear");
    let (mut notes, mut shed) = (Vec::new(), Vec::new());
    let end = run(&mut p, &w, 6.0, |p, _| {
        notes.extend(p.notes.drain(..));
        shed.extend(p.shed.drain(..).map(|s| s.sel));
    });
    eprintln!("skid-tear: ended {:?} ({}), notes {notes:?}", end.is_some(), p.cause);
    assert!(notes.iter().any(|n| n == "LEFT SKID TORN OFF (DUG IN SIDEWAYS)"), "{notes:?}");
    assert!(p.dmg.skid_gone(0) && !p.dmg.gear[0] && !p.dmg.gear[2]);
    // (the trailing one, its slide mostly gone, stays on)
    assert!(!p.dmg.skid_gone(1), "{notes:?}");
    assert!(shed.iter().any(|s| matches!(s, crate::damage::Sel::Role(crate::airframe::Role::Gear(0)))), "the skid should leave as debris");
    assert!(p.dmg.report().iter().any(|l| l == "L SKID TORN OFF"));
}

#[test]
fn a_stiff_tube_rests_on_the_highest_ground_under_it() {
    use super::damage::support;
    // level: the line is the depth
    let lvl = support(&[(-1.0, 0.03), (0.0, 0.03), (1.0, 0.03)], [-0.9, 0.9]);
    assert!((lvl[0] - 0.03).abs() < 1e-9 && (lvl[1] - 0.03).abs() < 1e-9, "{lvl:?}");
    // a bump in the middle: it rests on it, level
    let bump = support(&[(-1.0, -0.05), (0.0, 0.04), (1.0, -0.05)], [-0.9, 0.9]);
    assert!((bump[0] - 0.04).abs() < 1e-9 && (bump[1] - 0.04).abs() < 1e-9, "{bump:?}");
    // nose down: the front pushed up most, the line over every point
    let pts = [(-1.2, 0.08), (-0.6, 0.05), (0.0, 0.02), (0.6, -0.01), (1.2, -0.04)];
    let tilt = support(&pts, [-0.9, 0.9]);
    assert!(tilt[0] > tilt[1] && (tilt[0] - 0.065).abs() < 1e-9 && (tilt[1] + 0.025).abs() < 1e-9, "{tilt:?}");
    assert_eq!(support(&[], [-0.9, 0.9]), [0.0; 2]);
}

/// The same scenarios on the Huey: two blades, aluminium skin, an open tail rotor.
#[test]
fn the_huey_breaks_where_it_is_struck() {
    let w = flat_world();
    for (scenario, agl) in [("rotor-strike", 2.0), ("tail-strike", 1.5), ("rollover", 0.02), ("collapse", 0.3), ("hard-landing", 0.3), ("skid-tear", 0.3)] {
        let mut p = near_ground_in(&crate::aircraft::uh1::SPEC, agl, &format!("crash={scenario}"));
        let (mut shed, mut notes) = (0, Vec::new());
        let end = run(&mut p, &w, 30.0, |p, _| {
            shed += p.shed.drain(..).count();
            notes.extend(p.notes.drain(..));
        });
        eprintln!("uh1 {scenario}: ended {} ({}), blades {:?}, {shed} pieces, mast {}, tail rotor {}, tail {}, skids {:?}, notes {notes:?}", end.is_some(), p.cause, blades_left(&p), p.dmg.mast, p.dmg.tail_rotor, p.dmg.tail.is_some(), p.dmg.skid);
        match scenario {
            "rotor-strike" | "rollover" => {
                assert!(end.is_some(), "{scenario}: the wreck should come to an end");
                assert!(shed >= 2 && blades_left(&p).iter().any(|b| *b < 0.9), "{scenario}: the rotor breaks");
            }
            "tail-strike" => assert!(p.dmg.tail_rotor < 1.0 || p.dmg.tail.is_some()),
            "collapse" => assert!(p.dmg.skid.iter().any(|s| *s >= crate::damage::SKID_COLLAPSED)),
            "hard-landing" => {
                assert!(end.is_none(), "a hard landing is not a crash: {}", p.cause);
                assert!(p.dmg.skid.iter().any(|s| *s > 0.0) && blades_left(&p).iter().all(|b| *b == 1.0));
            }
            _ => assert!(shed > 0 || p.dmg.skid.iter().any(|s| *s > 0.0)),
        }
    }
}

/// A block standing in for a building, `d0`..`d1` m north of the test
/// spawn and `half` m either side of it, `top` m tall.
fn block(w: &mut World, d0: f64, d1: f64, half: f64, top: f64) {
    let (lat, lon, r) = (0.6f64, -2.1f64, crate::geo::R);
    let dl = half / (r * lat.cos());
    w.test_blocks.push(([lat + d0 / r, lon - dl], [lat + d1 / r, lon + dl], 0.0, top));
}

/// Flown level into the side of a building, slow or fast, it crashes into
/// it, there at the wall, rather than coming out the other side.
#[test]
fn flown_into_a_building_it_crashes_into_it() {
    for spec in [&h145::SPEC, &crate::aircraft::uh1::SPEC] {
        let mut w = flat_world();
        block(&mut w, 60.0, 100.0, 30.0, 120.0);
        for speed in [15.0, 30.0, 60.0] {
            let mut p = Plane::spawn(spec, 0.6, -2.1, 40.0, 0.0, speed);
            p.fuel = 0.5 * spec.fuel_kg;
            let (_, n, u) = crate::geo::enu(p.pos);
            p.heli_air_start(spec.rotor.unwrap(), n, u, speed);
            let start = p.pos;
            let end = run(&mut p, &w, 12.0, |_, _| {});
            let at = (p.pos - start).dot(n);
            let imp = end.unwrap_or_else(|| panic!("{} at {speed} m/s: no crash, {at:.1} m on", spec.name));
            let into = (imp.pos - start).dot(n);
            eprintln!("{} at {speed} m/s: {} at {into:.1} m, building {:?}", spec.name, p.cause, imp.building.is_some());
            assert!(imp.building.is_some(), "{} at {speed} m/s: {}", spec.name, p.cause);
            assert!(into < 62.0, "{} at {speed} m/s: {into:.1} m in", spec.name);
        }
    }
}

/// A roof is stood on as the ground is: set down on one gently, it stays.
#[test]
fn it_lands_on_a_roof() {
    let mut w = flat_world();
    block(&mut w, -25.0, 25.0, 25.0, 30.0);
    let mut p = near_ground(30.6, "");
    let up = p.pos.normalize();
    p.vel = -up * 0.8;
    let lever = p.throttle;
    let (mut down, mut lv, mut end) = (false, lever, None);
    for _ in 0..100 {
        down |= p.on_ground;
        let vs = p.vel.dot(p.pos.normalize());
        lv = if down { 0.4 * lever } else { (lv - 0.02 * (vs + 0.6)).clamp(0.5 * lever, 1.2 * lever) };
        let c = Controls { throttle_set: Some(lv), ..Default::default() };
        end = end.or(run_with(&mut p, &w, 0.1, &c, |_, _| {}));
    }
    let agl = p.pos.length() - crate::geo::R;
    eprintln!("on the roof at {agl:.2} m");
    assert!(end.is_none(), "{}", p.cause);
    assert!(p.on_ground && agl > 30.0 && agl < 32.5, "{agl:.2}");
    assert!(blades_left(&p).iter().all(|b| *b == 1.0) && p.dmg.hull == 0.0 && !p.dmg.tail.is_some());
}

/// The boom starts where the drawn one breaks off, so that a strike anywhere
/// along it takes it off, and one on the cabin does not.
#[test]
fn the_boom_starts_where_it_breaks() {
    for spec in [&h145::SPEC, &crate::aircraft::uh1::SPEC] {
        let st = &spec.rotor.unwrap().structure;
        let z = spec.tail.break_z[0] as f64;
        assert!((st.boom_from - z).abs() < 0.3, "{}: {} against {z}", spec.name, st.boom_from);
        assert!(st.boom.iter().any(|b| b.0 == st.boom_from), "{}: not a station of its outline", spec.name);
        // (the mid-boom and tail points are the boom's)
        assert!(spec.tail_pts.iter().any(|p| p[2] as f64 > st.boom_from), "{}", spec.name);
    }
}
