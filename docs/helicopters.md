# Helicopters

FableFlight flies helicopters with their own flight model. None of the wing's model applies. The shared code is generic and is driven by each type's data. The types are the Airbus H145 D3 (`--aircraft h145`) and the Bell UH-1H Huey (`--aircraft uh1`). This page describes the framework, its physics, damage and sound, and how to add another helicopter.

## Where the code lives

| What | Where |
| --- | --- |
| A type's rotorcraft data (`Rotorcraft`: rotors, airframe, engines, transmission, limits, AFCS, `Structure`) and the rotor's moving pieces (`add_main_rotor`, `blur_disc`, the switch `bits`) | `src/aircraft/rotorcraft.rs` |
| The flight model: controls, drivetrain, the six degrees of freedom, the skids, warnings | `src/plane/heli/mod.rs` |
| Main rotor by blade elements, inflow, flapping, the per-blade state (`Blade`: flap, lag, bend, `warp`, `integrity`) | `src/plane/heli/rotor.rs` |
| Anti-torque (tail rotor or Fenestron), fuselage, stabiliser and fin in the wake | `src/plane/heli/loads.rs` |
| Turboshafts under a FADEC: start, ratings, the first limit indicator, freewheels | `src/plane/heli/engine.rs` |
| Stability augmentation, attitude and heading hold, the upper modes | `src/plane/heli/afcs.rs` |
| The trimmed state for a speed and climb (air starts, checks) | `src/plane/heli/trim.rs` |
| What breaks, and how that changes the flying | `src/plane/heli/damage.rs` |
| Tests | `src/plane/heli/tests.rs`, `src/plane/heli/damage_tests.rs` |
| Sound | `src/audio/rotor.rs` (the source) and `src/game/sound.rs` `heli_sound` (what it is told) |
| The H145: its numbers with their sources, exterior, rotor, cockpit, liveries | `src/aircraft/h145/` and `src/shaders/deck145.wgsl` |
| The UH-1H: the same | `src/aircraft/uh1/`, `src/shaders/deckuh1.wgsl` (instruments, lettering) and `src/shaders/skinuh1.wgsl` (paint, rivets, wear) |
| Checks that no part of the UH-1H floats, pokes through the skin or meets another as the controls and doors move | `src/aircraft/uh1/audit.rs` (`cargo test --bin fablegame uh1::audit`; add `list_the_overlaps -- --include-ignored --nocapture` to list every crossing for review) |

A type is a helicopter when `Spec::rotor` is `Some(&Rotorcraft)` and its engine is `Engine::Rotor`. `Plane::step` then hands each step (1/180 s) to `heli_inner`.

## Physics

- **Main rotor.** The model sweeps the blade elements around the azimuth, with Glauert and Pitt-Peters inflow. It includes translational lift, the transverse flow effect, Hayden's ground effect and the vortex ring state, a fit to Leishman's data plus an estimated extra inflow. Flapping is quasi-steady, in multi-blade coordinates, with hinge offset or bearingless stiffness. Retreating-blade stall and Mach drag are modelled. Rotor speed comes from the engines' torque against the rotors', and the energy stored in the drivetrain is what carries an autorotation's flare.
- **Anti-torque.** A Fenestron or tail rotor with its own inflow, vortex ring and loss of effectiveness. The fuselage, stabiliser, endplates and fin sit in the main rotor's wake.
- **Engines.** Turboshafts with Ng, N2, TOT, torque, fuel flow and the FLI. Each has a main switch (OFF/IDLE/FLT), a crank, light-off and idle sequence, the AEO and OEI ratings with their timers, and a limiter (TQ, N1, TOT).
- **AFCS.** SAS, attitude hold with fly-through, heading hold below 20 m/s and turn coordination above it, beep trim, and upper modes (HDG, ALT, V/S, IAS). The autopilot panel's keys map onto them.
- **A teetering rotor without an autopilot (the UH-1H).** `Head::Teetering` gives no hub moment: the fuselage follows only the thrust's tilt, so it answers late and swings under the rotor. `Limits::flap` is the flapping angle its stops are at, shown as the mast warning. `Afcs::bar` is Bell's stabiliser bar, a mechanical rate damping in the cyclic that forgets a steady rate over about three seconds and cannot be switched off. The attitude and heading hold the SAS key works is a game aid on this type, the "steady hand" (the cockpit's FORCE TRIM switch): the real aircraft has none. The game's autopilot also flies it, as it does every type, though the real one has no autopilot.
- **A start by hand (`Powerplant::trigger`).** The UH-1H cranks only while the start trigger is held (the `starter` key or the trigger on the collective), and only burns with the MAIN FUEL switch on. Let go before light-off and it runs down. `F4` still does the whole start.
- **The pilot's hand.** A game stick hard over adds only part of the cyclic's and the pedals' real travel to the trim (`HAND`), which gives about 50°/s of roll or pitch in the hover. The keys raise the collective at `LEVER_RATE` and only creep past the take-off rating. With the feet off the pedals, the AFCS feeds the collective's torque forward to them. On letting go, the attitude held is kept within 10° nose down, 11° up and 30° of bank. These are estimates and game simplifications. `cargo test handling_probe -- --ignored --nocapture` prints the response.
- **Ground.** Terrain that loads in over the aircraft lifts it back above the ground instead of striking it, and the contact springs are limited to their travel. Flying level into a steep slope is a crash. Skids with friction, running landings, dynamic rollover on one skid, and per-side sink rates that spread or collapse the skids. The skids touch with their tubes' undersides, at seven points along each flat run and three up the toe, so a nose-low touchdown lands on the toes rather than sinking them into the ground. Each cross tube is a spring: the ground's push is worked out at each one, front and aft on each side, from the lowest straight line over the skid's points (the tube is stiff, so it rests on the highest ground under it), and drawn: the skid swings up and out about the cross tubes' roots under the cabin and pitches between its two tubes. A hard landing's lasting sag is drawn and felt the same way. The H145's CG is close to its aft cross tube, so the aft tubes bend about 6 cm parked and the front ones about 1.5 cm (estimates).

`cargo run --release -- --fly-check h145` prints the hover, speed, climb, range and autorotation figures. The H145's measured results against Airbus's figures are in the comments of `src/aircraft/h145/flight.rs`; the UH-1H's, against the Army manual's charts, are checked by the tests at the end of `src/aircraft/uh1/flight.rs`.

## How the rotor is drawn

- **The blades are always drawn**, as separate pieces that flap, feather, bend and cast shadows. At 100 % NR a five-bladed rotor turns 38° in a sixtieth of a second, over half the 72° between blades, so drawn at its true angle it would strobe. `Plane::rotor_show` turns the drawn rotor at most 0.24 of the blade spacing a frame. The flight model, the strikes and the sound keep the true azimuth.
- **The disc** (`rotor_disc` in `plane.wgsl`) adds each blade's motion streak and a faint haze.
- **From the cockpit, blades at speed cast no shadows**, so they do not flash across the panel about a dozen times a second.
- **Rotor wash** (`src/game/downwash.rs`) throws spray, snow or dust out in a ring when the rotor is within about four radii of the surface. It is driven by the induced velocity, the height and the airspeed. The amounts were set by eye.
- **The H145's finishes** are in `finish_h145`, `seams_h145` and `relief_h145` in `plane.wgsl`: solid enamel (metallic on the executive scheme and the police scheme's silver), the black nose and window belt every scheme has (`belt_h145`), seams, fasteners, door gaps, blade erosion shields, skids and cockpit plastics. The clear coat over the paint is a second layer lit on its own (`coat` in the main shading, `COAT_F0` and `COAT_ROUGH`), in the type's specialised shader only. How strongly it reflects was set by eye.

## Damage

All the damage code is in `src/plane/heli/damage.rs`. Each type's `Structure` sets the strengths that differ: composite or metal blades, the skid sink limits, the boom, the mounts, the seizure torque, the intakes and exhausts.

- **Blade strikes.** While the rotor is near the ground, buildings, trees or water, each blade is traced from root to tip as it flaps and bends. The innermost station inside something is where it strikes. A composite blade shatters back from that point, in two or three pieces, and a metal one bends and snaps. The pieces leave as debris along the blade's path at the speed they had, spinning about the rotor's axis. A lighter blow against the ground, a building or a trunk (near the tip, or with the rotor slowing down) bends the blade instead: it keeps a sharp crease (`Blade::kink`) that is drawn, also on the wreck, and that costs it lift and balance. The strike brakes the rotor and shoves the fuselage. A sudden stop can seize the transmission, and the fuselage then yaws hard.
- **Imbalance.** What is left of each blade adds up to a 1/rev force at the hub. Blades out of track add a 1/rev moment. Both shake the aircraft and the camera. The mounts take fatigue from the load, and the mast shears when they give way.
- **Overstress in flight.** Overspeed past VNE, rotor overspeed, g past the limit, mast moment, deep stall and blade root loads all strain the blades. Past a yield point the blades take a lasting bend (`Blade::warp`). The shader draws the bend, and the blades lose lift and go out of track. The weakest blade fails at last.
- **The rest.** A Fenestron strike destroys the anti-torque, and the fuselage spins. A hard tail strike breaks the boom off, and its lights and antennas go with it. (Build anything mounted on the boom or fin into the tail's own pieces: what is in a fuselage piece stays behind.) Skids spread, then collapse. A skid is torn off by a drop past `Skids::tear[0]` (6 m/s on the H145) or by digging its leading edge in while sliding sideways past `tear[1]` (6 m/s) with weight on it, as in a drifting touchdown. It leaves as debris with the outer halves of its cross tubes (each side is drawn as the pieces whose role is its front leg's `Role::Gear`), the slide loses most of its speed, and that side comes down on the belly, which can roll the aircraft into a rotor strike. Debris in an intake, or a hot engine, costs power and may start a fire, with smoke from the exhausts. A wreck on its side, or with no rotor, ends as a crash once it comes to rest. Below 6 m/s it ends as a gentle crash, with no crater or fireball unless an engine was burning.
- **What it reports.** Notes go to the damage report, translated through the `damage.*` keys. Particles go through `HeliState::harm.fx` (`game/combat.rs` `heli_fx`) and sounds through `harm.sounds`.

Scenario flags, for testing and screenshots:

```
--aircraft h145 --heli-crash rotor-strike|hard-landing|collapse|skid-tear|tail-strike|rollover|overspeed
--aircraft h145 --damage warp=0.8            (the blades strained past their yield, so they bend; warp3=1 for blade 3 only)
--aircraft h145 --damage bend=0.5            (every blade creased by a strike and bent up 0.5 rad; bend3=0.5 for blade 3 only)
--aircraft h145 --damage seized,fire1,eng2=0.5,mast,skids=0.4,lskid=0.2
--aircraft h145 --damage lskidoff            (the left skid torn off; rskidoff for the right)
```

`cargo test --bin fablegame plane::heli::damage_tests` covers, among others:

- a strike at full rotor speed breaks and throws blades;
- a sustained overspeed warps the blades before one fails;
- flying within the limits strains nothing;
- a gentle touchdown breaks nothing;
- a hard landing spreads the skids and a harder one collapses them;
- parked, and after a hard landing, the skids are drawn on the ground (within a centimetre), not in it or over it;
- a skid that digs in sideways is torn off and leaves as debris, and the trailing one stays on;
- a tail strike takes the Fenestron and the fuselage spins;
- blades that graze the ground bend and stay bent;
- no light is left behind when the tail goes;
- the drawn fan turns;
- nothing goes non-finite while it comes apart.

The strengths, impulse shares and strain rates are estimates, chosen so the sequences unfold plausibly. No crash test data is public. The skid sink limits come from the certification drop-test energies (CS/FAR 27.725 and 27.727).

## Sound

`src/audio/rotor.rs` is a procedural source for any rotorcraft. Each frame, `game/sound.rs` fills it in from `HeliState`.

- The main rotor's blade-passing thump, at NR × blades / 60 Hz: 31.9 Hz for the H145 at 383 rpm. It is a harmonic series, brighter when the loading is impulsive.
- The whop. At ~32 Hz the thump is mostly below what laptop speakers and headphones give out, so on its own the rotor was a quiet hum (63 % of the sound outside, 85 % in the cabin, lay under 60 Hz). Each blade's passage therefore throws a short, hard burst of low and mid noise (about 100 Hz to 1.5 kHz) that snaps on in a millisecond and is gone within a third of the spacing. It is harder with the load, in forward flight and when the blades slap.
- The chop. Each blade's passage also has a knock and a rush of air, no two blades quite alike, and the airstream's noise is beaten by the rotor's wake. The strengths are estimates, not fitted to a recording.
- Blade slap (blade-vortex interaction) in descents, decelerations and the vortex ring. High-speed impulsive noise as the advancing tip nears Mach 0.9.
- The Huey's wop (`Heli::heavy`). Two wide blades at 10.8 passages a second are heard one by one, so its pulses are lengths in seconds rather than shares of the spacing, as the H145's are: a low blow falling from 78 to 52 Hz with a burst of air 10 to 25 ms long, a lull, and a faint second blow from the retreating side. Measured: the blow stands about 18 dB over the lull, outside and in the cabin, with under a fifth of the sound below 60 Hz (`the_huey_wops`). In cruise the advancing tip is at Mach 0.88 and slaps ahead of the aircraft. The tail rotor buzzes at 55 Hz and its harmonics. The character follows NASA's and the Army's UH-1 reports cited in `rotor.rs`; the lengths and levels are estimates, not fitted to recordings.
- The Fenestron's whine. Its blades are unevenly spaced, so the tone spreads over several shaft harmonics (`FAN_SPREAD`). An open tail rotor gives one tone.
- The turbines: the Ng whine, the starter, the igniters, the light-off and the exhaust.
- The main gearbox's mesh tones, which are loud in the cabin.
- With damage, a once-per-revolution beat and rattles, a grind as the rotor winds down, and the strike, shatter, tear and clatter events.
- Rotor RPM horns (low: a warble; high: a steady tone) and CAS chimes. On the H145 the chimes key on new `h145::cockpit::cas_bits`.
- Outside, Doppler and directivity apply. Inside, the thump comes through the structure, the whop through the roof with the panels buzzing in time with it, and the gearbox's and turbines' whine from just overhead. A turbine helicopter's cabin is loud, mostly in those.
- The mix (`T_*` and `I_*` in `rotor.rs`) was set by measurement against the other aircraft, not from acoustic data. Close by, outside and in the cabin, the H145 is within about 2 dB of a light single's take-off roll, with a third or less of it under 60 Hz.

`cargo test --bin fablegame audio::tests` checks these:

- the fundamental against NR: 31.90 Hz measured, 31.92 Hz expected;
- the Doppler shift: 38.80 Hz measured at 60 m/s closing, 38.76 Hz expected;
- that the sound swells and fades with each blade, hovering and in cruise, outside and in the cabin;
- that it is about as loud as a light single at take-off power and not mostly sub-bass, from the chase camera and in the cabin (`a_helicopter_is_loud_and_audible`);
- that the slap is heard;
- that the cabin is quieter and darker than outside;
- that the Fenestron spreads its tone;
- the light-off;
- no clicks from a start to a wreck;
- that the crash sounds and chimes stand out over the rotor.

To listen, render the demo scenes to a WAV with `AUDIO_DEMO=/path/out.wav AUDIO_SCENES=helicopter cargo test --bin fablegame audio_demo -- --nocapture` (`AUDIO_SCENES=huey` for the UH-1H). The turbine and gearbox frequencies are estimates chosen to sound right. No acoustic data was used.

## Around the game

- **Career:** the helicopter licence (`Lic::Heli`: level 3, the `e_heli` checkride, $20,000) and `Class::Heli` (ferry, tours, photo flights, air ambulance; no runway needed). Rent and price are round estimates.
- **Missions:** the `e_heli` checkride at Half Moon Bay.
- **Pilot badge:** "Rotorhead".
- **Multiplayer and AI traffic:** puppets turn their rotor at the governed speed (`Plane::heli_follow_prop`). The network does not carry rotor speed.
- **Replays:** a replay sets the rotor from its recorded `prop`/`prop_rate`.
- **Checklists:** `checklist.rs` `HELI`, and `HUEY` for the UH-1H's start by hand.
- **Planner:** ICAO types EC45 and UH1, and a low cruise altitude.
- **Not available to helicopters:** the approach trainer and the fixed-wing autopilot laws.

## Adding a helicopter

1. Read `src/aircraft/h145/` first. Find the variant's real figures: the type certificate data sheet, the manufacturer's technical data and the flight manual. Record each figure with its source in the type's `flight.rs`, and mark the estimates.
2. Write the type's `Rotorcraft`:
   - `MainRotor`: radius, blades, chord, twist, rpm, blade mass, inertia, head type, hinge offset, direction, shaft tilt, hub position;
   - `AntiTorque`;
   - `Airframe`: drag areas and surfaces;
   - `Powerplant`: count, ratings, governor, start, fuel and `ng_rpm`;
   - `Transmission`, `Limits` (the VNE table, the NR ranges), `Afcs`;
   - `Structure`: composite or metal, skid sink limits, boom, mounts, seizure torque, intakes and exhausts.
3. Write the `Spec` with `rotor: Some(&ROTOR)`, `Engine::Rotor` and `sound: Sound::Rotor`. Register it in `aircraft::BUILTIN`.
4. Build the rotor with `rotorcraft::add_main_rotor`. It makes the head (`Role::RotorHead`), one piece per blade (`Role::Blade(k)`, driven by `Input::Blade`/`BladePitch`) and the disc. The renderer then bends, blurs and breaks them from the blade state with no type-specific code. Give it `skids: Some(Skids { .. })` (friction, the toe, the cross tubes' roots and stations, the tear limits) or `None` for wheels. Draw each side's skid and the outer halves of its cross tubes as pieces with its front leg's `Role::Gear`, turned about the cross tubes' roots by `Input::Rotor(11..=14)` (each cross tube end's deflection; see the H145's `exterior::skids`), and the fan with `Input::Rotor(10)`. The other `Input::Rotor(n)` channels are listed in `airframe.rs`.
5. Add the cockpit with hotspots, as `AGENTS.md` describes. The switch bits in `rotorcraft::bits` are shared.
6. Verify:
   - run `cargo test` (the heli, damage, audio and hotspot tests);
   - run `--fly-check <key>` against the published hover ceilings, speeds, range and endurance;
   - try the `--heli-crash` scenarios;
   - listen to the demo WAV.

## Sources

- EASA TCDS R.010 (MBB-BK117), the H145 D3 data. Airbus H145 technical data. Both are cited figure by figure in `src/aircraft/h145/flight.rs`.
- US Army TM 55-1520-210-10 (the UH-1H/V operator's manual), NASA CR-3144 and NASA TM-73254 (the UH-1H's handling data and model), cited figure by figure in `src/aircraft/uh1/`.
- Airbus SIN 3061-S-00 rev 1, the H145 D-3 three-view, cited in `src/aircraft/h145/mod.rs`.
- Rotor aerodynamics: J. G. Leishman, *Principles of Helicopter Aerodynamics* (inflow, vortex ring state, ground effect); G. D. Padfield, *Helicopter Flight Dynamics* (flapping, trim).
- Crashworthiness: CS-27 / 14 CFR 27.725 and 27.727 (the landing gear drop tests behind the skid sink limits).
- Arriel 1 gas generator speed (about 52,000 rpm at 100 %), from the Safran Arriel type data. Used only to place the turbine whine, and marked as an estimate.
