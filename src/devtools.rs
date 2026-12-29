//! Developer commands run from the command line instead of the game: JSBSim comparisons and flight checks.

use crate::*;

/// `--jsbsim-compare FILE [--aircraft NAME]`: prints how a JSBSim aircraft's
/// aerodynamics compare with ours (the Cessna unless NAME picks another).
pub(crate) fn jsbsim_compare(file: Option<&String>, which: Option<&String>) -> i32 {
    let Some(file) = file else {
        eprintln!("--jsbsim-compare takes a JSBSim aircraft file (…/c172p/c172p.xml)");
        return 2;
    };
    let j = match jsbsim::Aircraft::load(std::path::Path::new(file)) {
        Ok(j) => j,
        Err(e) => {
            eprintln!("{file}: {e}");
            return 1;
        }
    };
    let want = which.map(|w| w.to_lowercase()).unwrap_or_else(|| "172".into());
    let Some(spec) = aircraft::BUILTIN.iter().copied().find(|s| s.name.to_lowercase().contains(&want)) else {
        eprintln!("no aircraft of ours matches {want:?}: {}", aircraft::BUILTIN.iter().map(|s| s.name).collect::<Vec<_>>().join(", "));
        return 2;
    };
    println!("{}", jsbsim::compare(&j, spec, our_roll_rate(spec)));
    0
}

/// Ours flown: the highest roll rate full aileron reaches from 90 kt, level,
/// in the first four seconds (rad/s). No world is loaded (offline, empty).
pub(crate) fn our_roll_rate(spec: &'static aircraft::Spec) -> Option<f64> {
    let dir = std::env::temp_dir().join("fablegame-jsbsim-compare");
    let src = Arc::new(sources::Sources::new(fetch::Fetcher::new(dir, true), String::new()));
    let w = world::World::new(sources::Loader::new(src, 0), 14);
    let mut p = Plane::spawn(spec, 45f64.to_radians(), 5f64.to_radians(), 1500.0, 0.0, 90.0 / 1.943_84);
    p.throttle = 0.7;
    let c = Controls { roll: 1.0, ..Default::default() };
    let dt = 1.0 / 180.0;
    let mut best: f64 = 0.0;
    for _ in 0..(4.0 / dt) as usize {
        if p.step(dt, &c, &w).is_some() {
            break;
        }
        best = best.max(p.omega.z.abs());
    }
    Some(best)
}

/// `--fly-check KEY`: flies an aircraft in an empty world and prints how it
/// does: a take-off run at full power, level flight at full power (its top
/// speed) and a power-off slow-down to the stall. For checking a fit (hangar.rs).
pub(crate) fn fly_check(key: Option<&String>) -> i32 {
    hangar::load_installed();
    custom::load_all();
    let Some(spec) = key.and_then(|k| aircraft::by_key(k)) else {
        eprintln!("--fly-check KEY: one of {}", aircraft::list().iter().map(|s| s.keys[0]).collect::<Vec<_>>().join(", "));
        return 1;
    };
    let dir = std::env::temp_dir().join("fablegame-jsbsim-compare");
    let src = Arc::new(sources::Sources::new(fetch::Fetcher::new(dir, true), String::new()));
    let mut w = world::World::new(sources::Loader::new(src, 0), 14);
    w.flat = Some(0.0);
    let dt = 1.0 / 120.0;
    let kt = |v: f64| v * 1.943_84;
    println!("{}: mass {:.0} kg, cruise {:.0} kt, approach {:.0} kt, vne {:.0} kt", spec.name, spec.mass, kt(spec.cruise), kt(spec.approach.0), kt(spec.vne));
    // the day's air: `--oat C` (at sea level) and `--qnh HPA`, standard without them.
    let argv: Vec<String> = std::env::args().collect();
    let num = |flag: &str| argv.iter().position(|a| a == flag).and_then(|i| argv.get(i + 1)).and_then(|v| v.parse::<f64>().ok());
    let (oat, qnh) = (num("--oat"), num("--qnh"));
    if oat.is_some() || qnh.is_some() {
        let (qnh, dev) = (qnh.unwrap_or(1013.25), oat.map_or(0.0, |t| t - 15.0));
        plane::set_air(qnh, dev);
        println!("  air: qnh {qnh:.0} hpa, {dev:+.0} c from standard");
    }
    let (lat, lon) = (37.6f64, -122.37f64);
    if let Some(rc) = spec.rotor {
        return fly_check_rotor(spec, rc, &w, lat, lon);
    }
    // wings held level; pitch to an attitude (degrees), gently
    let level = |p: &Plane| (p.right().dot(p.pos.normalize()) * 3.0 + p.omega.z * 0.5).clamp(-1.0, 1.0);
    let attitude = |p: &Plane, want: f64| ((want - p.forward().dot(p.pos.normalize()).asin().to_degrees()) * 0.1 - p.omega.x * 0.3).clamp(-1.0, 1.0);
    // Take-off: first flap notch, full power, rotate to 10° at 1.1 times the clean stall.
    let mut p = Plane::spawn_ground(spec, lat.to_radians(), lon.to_radians(), 0.0, 0.5, 0.0);
    p.hold = false;
    p.t = 2.0;
    if spec.max_notch() > 0 {
        p.flap_set = 1;
        p.flaps = spec.flap_frac(1);
    }
    let vr = spec.approach.0 / 1.3 * 1.15;
    let start = p.pos;
    let (mut off, mut t, mut crashed) = (None, 0.0, false);
    while t < 120.0 {
        let c = Controls { throttle: 1.0, pitch: if p.vel.length() > vr { attitude(&p, 10.0) } else { 0.0 }, roll: level(&p), ..Default::default() };
        if p.step(dt, &c, &w).is_some() {
            crashed = true;
            break;
        }
        if off.is_none() && !p.on_ground && t > 5.0 {
            off = Some((t, (p.pos - start).length(), kt(p.vel.length())));
        }
        if off.is_some_and(|o| t > o.0 + 20.0) {
            break;
        }
        t += dt;
    }
    let h = geo::pos_to_lla(p.pos).2;
    match off {
        Some((t, d, v)) => println!("  take-off: lift-off after {t:.0} s, {d:.0} m, {v:.0} kt; 20 s later {h:.0} m{}", if crashed { ", CRASHED" } else { "" }),
        None => println!("  take-off: never left the ground ({:.0} kt){}", kt(p.vel.length()), if crashed { ", CRASHED" } else { "" }),
    }
    println!("    notes {:?}, gear {:?}", p.notes, p.dmg.gear);
    // Level at full power: hold the height, see where the speed settles.
    let alt0 = 1500.0;
    let hold = |p: &Plane| {
        let h = geo::pos_to_lla(p.pos).2;
        ((alt0 - h) * 0.002 - p.vel.dot(p.pos.normalize()) * 0.02 - p.omega.x * 0.3).clamp(-1.0, 1.0)
    };
    let mut p = Plane::spawn(spec, lat.to_radians(), lon.to_radians(), alt0, 0.0, spec.cruise);
    p.throttle = 1.0;
    let mut line = String::new();
    for k in 0..(180.0 / dt) as usize {
        let c = Controls { throttle: 1.0, pitch: hold(&p), roll: level(&p), ..Default::default() };
        if p.step(dt, &c, &w).is_some() {
            line += " CRASHED";
            break;
        }
        if k % (30.0 / dt) as usize == 0 {
            line += &format!("  {:.0}kt/{:.0}m", kt(p.ias()), geo::pos_to_lla(p.pos).2);
        }
    }
    println!("  level, full power:{line}  -> {:.0} kt, alpha {:.1}°, wings {:?}, notes {:?}", kt(p.ias()), p.alpha.to_degrees(), p.dmg.wing, p.notes);
    // Power off, hold the height until it stalls.
    let mut p = Plane::spawn(spec, lat.to_radians(), lon.to_radians(), alt0, 0.0, spec.cruise * 0.7);
    p.throttle = 0.0;
    let mut stall = None;
    for k in 0..(240.0 / dt) as usize {
        let c = Controls { throttle: 0.0, pitch: hold(&p), roll: level(&p), ..Default::default() };
        if p.step(dt, &c, &w).is_some() {
            break;
        }
        if stall.is_none() && k as f64 * dt > 5.0 && (p.alpha > spec.stall_alpha * 0.98 || alt0 - geo::pos_to_lla(p.pos).2 > 60.0) {
            stall = Some((kt(p.ias()), p.alpha.to_degrees()));
        }
    }
    match stall {
        Some((v, a)) => println!("  slow-down, power off: stalls at {v:.0} kt, {a:.1}°"),
        None => println!("  slow-down: no stall in 240 s"),
    }
    0
}

/// `--fly-check` for a helicopter (`Spec::rotor`): the trimmed model's hover
/// power in and out of ground effect at MTOW, the hover ceilings, the
/// fastest level speed on the maximum continuous rating, the best climb,
/// the fuel's range and endurance, and flown: an autorotation (both engines
/// out, collective down) and a hands-off hover. Each beside the published
/// figure where there is one (the H145's are Airbus's, see aircraft/h145;
/// the UH-1H's the Army's, see aircraft/uh1/flight.rs).
fn fly_check_rotor(spec: &'static aircraft::Spec, rc: &'static aircraft::rotorcraft::Rotorcraft, w: &world::World, lat: f64, lon: f64) -> i32 {
    use plane::heli::{engine, trim, Switch};
    let kt = 1.0 / 1.943_844;
    let mtow = spec.mass + spec.payload[1];
    let pp = &rc.power;
    let n = pp.count as f64;
    let tq = |p: f64| 100.0 * p / (n * rc.xmsn.tq_100);
    let case = |mass: f64, speed: f64, climb: f64, h: f64, agl: Option<f64>| trim::Case { mass, cg: glam::DVec3::ZERO, speed, climb, rho: plane::density(h), sound: plane::sound_speed(h), hub_agl: agl, nr: 1.0 };
    let amb = |h: f64| {
        let (t, _) = plane::atmosphere(h);
        engine::Ambient { sigma: plane::density(h) / plane::RHO0, oat: t - 273.15, isa_dev: plane::air_now().1 }
    };
    let avail = |r: &aircraft::rotorcraft::Rating, h: f64| n * engine::available(pp, &rc.xmsn, r, &amb(h));
    // the hub's height over the ground in a hover with the skids 1 m up (est.: the usual IGE figure)
    let skid = -spec.gear.iter().map(|l| l.at.y).fold(0.0f64, f64::min);
    let ige = rc.main.hub.y + skid + 1.0;
    println!("  rotor: {} blades, {:.2} m across, {:.0} rpm, solidity {:.3}, Lock number {:.1}; MTOW {:.0} kg", rc.main.blades, 2.0 * rc.main.radius, rc.main.rpm, rc.main.solidity(), rc.main.lock(), mtow);
    // published: HOGE, HIGE, the cruise, the range, the endurance
    let pubd: [&str; 5] = match spec.keys[0] {
        "h145" => ["2,729 m (8,955 ft)", "3,807 m (12,490 ft)", "Airbus's recommended cruise 130 kt", "Airbus: 650 km (no reserve)", "Airbus: 3 h 35"],
        "uh1" => ["TM fig 7-2: about 4,100 ft", "TM fig 7-2 (skids 2 ft up): about 10,700 ft", "TM: airspeed limit 114 kt at 9,500 lb", "TM: 554 lb/h (251 kg/h) at 105 kt, 8,500 lb, 8,000 ft, -30 C", "-"],
        _ => ["-"; 5],
    };
    let mut bad = 0;
    for (name, agl) in [("hover OGE", None), ("hover IGE (skids 1 m up)", Some(ige))] {
        match trim::solve(rc, &case(mtow, 0.0, 0.0, 0.0, agl)) {
            Some(t) => println!("  {name} at MTOW, sea level: {:.0} kW ({:.0} % torque each; main rotor {:.0}, anti-torque {:.0} kW), collective {:.0} %, pedals {:+.2}, pitch {:+.1}°, bank {:+.1}°", t.power / 1e3, tq(t.power), t.p_main / 1e3, t.p_tail / 1e3, t.lever * 100.0, t.stick.y, t.pitch.to_degrees(), t.roll.to_degrees()),
            None => {
                println!("  {name}: NO TRIM");
                bad += 1;
            }
        }
    }
    // the ceilings: where the take-off rating just holds the hover
    let ceiling = |agl: Option<f64>| {
        let short = |h: f64| trim::solve(rc, &case(mtow, 0.0, 0.0, h, agl)).map_or(1e9, |t| t.power) - avail(&pp.aeo_top, h);
        let (mut lo, mut hi) = (0.0, 7_000.0);
        if short(lo) > 0.0 {
            return 0.0;
        }
        for _ in 0..24 {
            let m = 0.5 * (lo + hi);
            if short(m) > 0.0 { hi = m } else { lo = m }
        }
        lo
    };
    let (hoge, hige) = (ceiling(None), ceiling(Some(ige)));
    println!("  HOGE at MTOW, ISA: {hoge:.0} m ({:.0} ft); published {}", hoge / 0.3048, pubd[0]);
    println!("  HIGE at MTOW, ISA: {hige:.0} m ({:.0} ft); published {}", hige / 0.3048, pubd[1]);
    // power required against speed; the fastest level speed on the continuous rating
    let mut curve = Vec::new();
    let mut v = 0.0;
    while v <= 170.0 {
        if let Some(t) = trim::solve(rc, &case(mtow, v * kt, 0.0, 0.0, None)) {
            curve.push((v, t));
        }
        v += 10.0;
    }
    println!("  power required at MTOW, sea level (kt: kW, torque each, collective):");
    for (v, t) in &curve {
        println!("    {v:>4.0}: {:>5.0} kW  {:>3.0} %  {:>3.0} %", t.power / 1e3, tq(t.power), t.lever * 100.0);
    }
    let mcp = avail(&pp.aeo_mcp, 0.0);
    let vh = curve.windows(2).find(|w| w[0].1.power <= mcp && w[1].1.power > mcp && w[0].0 > 40.0).map(|w| w[0].0 + (mcp - w[0].1.power) / (w[1].1.power - w[0].1.power) * (w[1].0 - w[0].0));
    match vh {
        Some(v) => println!("  fastest level speed on MCP ({:.0} kW): {v:.0} KTAS; {}, VNE {:.0} KIAS", mcp / 1e3, pubd[2], rc.limits.vne_at(0.0) / kt),
        None => println!("  fastest level speed on MCP: past the curve's end"),
    }
    let (vy, py) = curve.iter().filter(|(v, _)| *v > 20.0).map(|(v, t)| (*v, t.power)).fold((0.0, f64::MAX), |a, b| if b.1 < a.1 { b } else { a });
    // the best climb: on the take-off rating at the minimum-power speed
    let top = avail(&pp.aeo_top, 0.0);
    let (mut lo, mut hi) = (0.0, 25.0);
    for _ in 0..20 {
        let m = 0.5 * (lo + hi);
        if trim::solve(rc, &case(mtow, vy * kt, m, 0.0, None)).is_some_and(|t| t.power < top) { lo = m } else { hi = m }
    }
    println!("  best climb at MTOW, sea level: {:.0} ft/min at {vy:.0} kt on the take-off rating ({:.0} kW; minimum power {:.0} kW)", lo * 196.85, top / 1e3, py / 1e3);
    // the fuel: both engines' flow at a power (`engine.rs`: per engine, idle flow and per watt)
    let flow = |p: f64| n * pp.fuel[0] + pp.fuel[1] * p;
    let usable = spec.fuel_kg;
    if let Some(v) = vh {
        let p = mcp;
        let hours = usable / flow(p) / 3600.0;
        println!("  fuel at {v:.0} kt (MCP): {:.0} kg/h, {usable:.0} kg last {hours:.1} h, {:.0} km; {}", flow(p) * 3600.0, hours * v * 1.852, pubd[3]);
    }
    let be = usable / flow(py) / 3600.0;
    println!("  endurance at {vy:.0} kt: {:.0} kg/h, {be:.1} h ({}:{:02}); {}", flow(py) * 3600.0, be as u32, ((be.fract()) * 60.0) as u32, pubd[4]);
    // flown, at a mass (full fuel, the payload making up the rest): spawned
    // trimmed, then re-trimmed at that mass
    let dt = 1.0 / 120.0;
    let at = |mass: f64, h: f64, speed: f64| {
        let mut p = Plane::spawn(spec, lat.to_radians(), lon.to_radians(), h, 0.0, speed);
        p.fuel = spec.fuel_kg;
        p.payload = (mass - p.mass() + p.payload).max(0.0);
        let (_, n, u) = geo::enu(p.pos);
        p.heli_air_start(rc, n, u, speed);
        p
    };
    // an autorotation from 70 kt, 1,500 m: both engines out, collective down,
    // at MTOW and light (the power-off NR range differs either side of
    // `nr_off_mass`)
    for mass in [mtow, (rc.limits.nr_off_mass - 50.0).max(spec.mass)] {
        let mut p = at(mass, 1_500.0, 70.0 * kt);
        for e in p.heli_mut().into_iter().flat_map(|h| h.engines.iter_mut()) {
            e.switch = Switch::Off;
        }
        let c = Controls { throttle_set: Some(0.0), ..Default::default() };
        let (mut lo_nr, mut hi_nr, mut vs, mut k) = (f64::MAX, f64::MIN, 0.0, 0);
        for i in 0..(30.0 / dt) as usize {
            if p.step(dt, &c, w).is_some() {
                println!("  autorotation: CRASHED");
                bad += 1;
                break;
            }
            if i as f64 * dt > 10.0 {
                let nr = p.heli().map_or(0.0, |h| h.nr(rc));
                (lo_nr, hi_nr) = (lo_nr.min(nr), hi_nr.max(nr));
                vs += p.vel.dot(p.pos.normalize());
                k += 1;
            }
        }
        let vs = vs / k.max(1) as f64;
        let lim = rc.limits.nr_off[if p.mass() > rc.limits.nr_off_mass { 1 } else { 0 }];
        println!("  autorotation at {:.0} kg, collective down: NR {:.0}..{:.0} % (power-off range {:.0}..{:.0} %), {:.0} ft/min at {:.0} KIAS", p.mass(), lo_nr * 100.0, hi_nr * 100.0, lim * 100.0, rc.limits.nr_off[2] * 100.0, -vs * 196.85, p.ias() / kt);
    }
    // a hover at MTOW, hands off, the AFCS holding
    let mut p = at(mtow, 300.0, 0.0);
    let c = Controls { throttle_set: Some(p.throttle), ..Default::default() };
    let h0 = p.pos.length();
    for _ in 0..(30.0 / dt) as usize {
        if p.step(dt, &c, w).is_some() {
            println!("  hover: CRASHED");
            bad += 1;
            break;
        }
    }
    println!("  hover hands off for 30 s at {:.0} kg: drifting {:.1} m/s, height {:+.1} m, NR {:.1} %", p.mass(), p.vel.length(), p.pos.length() - h0, p.heli().map_or(0.0, |h| h.nr(rc)) * 100.0);
    i32::from(bad > 0)
}
