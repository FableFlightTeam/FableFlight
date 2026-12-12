# Airbus A320neo airframe, flight deck and performance reference

What the A320neo (`src/aircraft/a320`, `assets/blender/a320.py`) was built from, what was measured in the simulator, and what is simplified. Configuration: **A320-251N, two CFM LEAP-1A26, sharklets, 79.0 t weight variant, 180-seat single-class cabin**.

Each figure is **documented** (a source below), **traced** (off the AC's scaled drawings, about ±2 cm) or an **estimate** (derived, from photographs, or judgement). Anything not marked documented or traced is an estimate.

## Sources

| Tag | Source |
| --- | --- |
| [AC] | Airbus, *A320 Aircraft Characteristics – Airport and Maintenance Planning*, rev. Jul 01/26, https://mediaassets.airbus.com/pm_38_916_916266-iujedqawwy.pdf?fileName=aca32001-jul-2026-2.pdf |
| [TCDS] | UK CAA type-certificate data sheet UK.TC.E.00073, CFM LEAP-1A, https://www.caa.co.uk/Documents/Download/3939/984aa08e-5352-4da9-824b-309ec7cec37d/3707 |
| [LIM] | Limitations summary (secondary, unofficial), https://www.aviationhunt.com/?p=4842 |
| [FBW] | FlyByWire A32NX documentation, flap lever and automatic retraction (a study simulation, secondary), https://docs.flybywiresim.com/pilots-corner/a32nx-briefing/flight-deck/pedestal/flaps/ |

The AC is Airbus copyright: its numbers are cited, its drawings are not in this repository.

## Geometry

| Item | Real | Model |
| --- | --- | --- |
| Overall length | 37.57 m [AC] | 37.57 m |
| Span over the sharklets | 35.80 m [AC] | 35.84 m |
| Height | 11.76 m [AC] | 11.78 m |
| Fuselage width × height | 3.95 × 4.14 m [AC] | 3.95 × 4.14 m |
| Wheelbase, main-gear track | 12.64 m, 7.59 m [AC] | same |
| Tailplane span | 12.45 m [AC] | 12.45 m |
| Engines from the centreline, intake lips aft of the nose | 5.75 m, 11.14 m [AC] | same |
| Tyres, main and nose | 46x17R20, 30x8.8R15 [AC] | same |
| Captain's eye: aft of the nose, up, out | 2.41, 4.56, 0.53 m [AC] | same |
| Wing area | 122.6 m² reference (secondary) | 121.1 m² as modelled |

Outlines, doors and windows are traced. Aerofoil sections, incidence, dihedral, twist, the gear bays, the flight deck's depths and the cabin's fittings are estimates from photographs. Six paint schemes, all fictional, are drawn in the shader (`livery320`): the plain house scheme, Orivante and Kestralis (the 747's airlines), and Pikolo (low-cost), Tamarisso (holiday) and Nerevia. They carry no registrations, and the upper wing-root fillets stay white in all of them.

Finishes are drawn in the shader (`src/shaders/skin320.wgsl`), not from photographs or scanned textures: panel joints, rivets and paint wear outside; leather, loop-pile carpet, moulded plastic, painted panels, laminate and brushed metal inside. The joints' stations, the wear and every colour are estimates. The outside's panel lines and rivets are skipped on the Low and Very Low presets, as on the other aircraft; the rest shows on all.

Moving parts: ailerons, flaps, slats, spoilers, elevators, trimming stabiliser, rudder, reverser sleeves, fans, landing gear with its doors, links and steering, wheels, cabin and cargo doors, flight-deck controls.

## Mass, engines and limits

MTOW 79.0 t, MLW 67.4 t, MZFW 64.3 t and usable fuel 23,740 l are from the AC; 44.3 t operating empty mass is an estimate. Take-off thrust (120.64 kN each) and 100 % N1 (3,856 rpm) are from the TCDS. VMO 350 kt, MMO 0.82, VFE 230/215/200/185/177 kt and VLE 280 kt are from [LIM], and CONF 1+F's automatic retraction at 210 kt from [FBW]. The inertias, centre of gravity travel, gear springs, idle, spool rates, reverser effect and thrust lapse are estimates.

## Simulator results

From the tests in `plane.rs` (`performance_is_an_a320`, `an_a320_takes_off_and_climbs`, `an_a320_approaches_and_lands`, `an_a320_is_protected`) and `plane/modes.rs`. Still air, standard atmosphere.

| Check | Simulator | Target |
| --- | --- | --- |
| Cruise, FL350, M0.78, 65 t | alpha 1.5° (trim), N1 83 %, about 2.0 t/h, L/D 17.3 | about 2–3°, mid 80s N1, about 2 t/h, L/D about 17.5 (estimates) |
| 1 g stall at 67.4 t: 0, 1, 1+F, 2, 3, FULL | 149, 134, 123, 118, 112, 107 kt | FULL 107 kt, from the AC's 131.5 kt approach speed (1.23 VS1g); others estimates |
| Approach at 67.4 t, CONF FULL | 138 kt, pitch 3.1°, N1 56 % | about 3° nose up (estimate) |
| Landing from 50 ft at 67.3 t | 468 m airborne, 468 m rolling | none published as such |
| Take-off at 79 t, CONF 1+F | off after 1,208 m at 148 kt; 35 ft after 1,645 m | VR 145, V2 150 kt (estimates) |
| Climb to FL350 from 79 t | 19.1 min, 1,320 kg | estimate |
| Climb left at M0.78 | 851 fpm FL350 at MTOW; 413 FL390 at MTOW; 1,019 FL390 at 65 t | 300 fpm or more at the ceiling |
| Normal law | alpha and bank protections hold; no stall with full back stick, CONF 0 and FULL | protected in both |
| Handling | Dutch roll ζ 0.39 cruise, 0.41 approach; short period no overshoot | MIL-F-8785C Level 1, class III |

## Limits

- The cruise attitude is about a degree lower than the real aircraft's, and CONF FULL's slow-speed margin is a little wide: both the A350's kind of law with estimated sections.
- Both engines share one state, one fuel control and one starter, as on the other airliners: ENG MASTER 1/2 and BAT 1/2 each drive the same switch.
- The MCDUs, most of the overhead, the radio and audio panels, the ECAM control panel, the EFIS mode and overlay keys and the flight-control computers' switches are decorative. The E/WD is simplified, and the ND's 640 NM range goes past the range knob's markings.
- Normal law only: no alternate or direct law, and no fuel tank-by-tank use.
- The cabin is furnished but empty; its seats do not move. From the window seat (V key) the view includes the wing and its moving surfaces.
