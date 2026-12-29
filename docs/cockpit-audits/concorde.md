# Concorde flight deck audit

Aircraft key: `concorde`. Variant: production Concorde 102, British Airways fit as preserved (G-BOAG at the Museum of Flight, G-BOAD, G-BOAA). No airline branding is reproduced. Code: `src/aircraft/concorde/pit.rs`. The exterior (`assets/blender/concorde.py`) was not touched by this audit; its later rework is described at the end.

## Sources

- Photographs of G-BOAG's flight deck (Museum of Flight), Wikimedia Commons: [Cockpit. Concorde G-BOAG. Museum of Flight.](https://commons.wikimedia.org/wiki/File:Cockpit._Concorde_G-BOAG._Museum_of_Flight._(6663908967)_(2).jpg) and [G-boag Concorde Cockpit](https://commons.wikimedia.org/wiki/File:G-boag_Concorde_Cockpit_(31691288027).jpg). These were the main layout reference: the AFCS panel, the nose and visor gate, the throttle quadrant, the trim knobs and the panel colours.
- [British Airways Concorde G-BOAA Cockpit](https://commons.wikimedia.org/wiki/File:British_Airways_Concorde_G-BOAA_Cockpit.jpg) and [G-BOAD Cockpit](https://commons.wikimedia.org/wiki/File:British_Airways_Concorde_G-BOAD_Cockpit_(3619301368).jpg): the overhead panel, the engineer's panel and the roof.
- Heritage Concorde: [pilot's instruments](https://www.heritageconcorde.com/pilots-instruments), [first officer's instruments](https://www.heritageconcorde.com/first-officers-instruments), [centre panel](https://heritageconcorde.com/center-panel), [centre console aft](https://www.heritageconcorde.com/center-console-aft), [glareshield panels](https://www.heritageconcorde.com/glareshield-panels). These give the instrument lists. The nose selector, gear lights, Icovol and gear selector appear on the first officer's panel only. The CG indicator, standby horizon and standby ASI appear on the captain's panel only. The engines have five rows (N2, N1, fuel flow, EGT, % area) under the power management lights (green clear to go, amber configuration, blue reverse). The panel also has brake pressure, the take-off monitor, and the fuel contents. The aft console has the roll, pitch and yaw trim, the standby nose and gear selectors, the radios and INS 3.
- [Flight International, 1971, on the droop nose](https://www.flightglobal.com/video-concordes-remarkable-droop-nose-system/132193.article): the nose and visor lever sits on the main panel next to the landing gear controls.

All dimensions remain estimates scaled from the photographs against the existing panel. No surveyed drawings were available.

## Findings

### Missing

| Finding | Status |
| --- | --- |
| The AFCS glare shield panel had only 8 generic 747-style buttons. The real panel has two rows of square mode buttons (MACH HOLD, IAS HOLD, IAS ACQ, TRK HDG, HDG HOLD, TURB, PITCH HOLD, MAX CLIMB, ALT HOLD, BACK BEAM, VOR LOC, AUTOLAND, LAND, GLIDE, MAX CRUISE, VERT SPEED, ALT ACQ), engage levers (AT1, AT2, FD1, AP1, AP2, FD2), selector counters and SPEED/ALTITUDE SELECT knobs. | Fixed |
| No navigation control boxes and no AUTO LAND lights at the panel's ends. | Fixed |
| Five engine rows with power-management lights, brake pressure, brake lights, take-off monitor and fuel contents (the model had four rows). | Fixed |
| The nose/visor gate box, nose position lights, the four-leg gear lights (nose, left, right, tail bumper) and the Icovol. | Fixed |
| The radio altimeter, angle-of-attack/g strip, DME counter, radio compass, captain's standby horizon and standby ASI, and the CG indicator. | Fixed. The RA uses the existing non-linear radar altimeter dial (id 49). |
| Trim controls: the pitch trim knob (clickable, turns with the trim) and the roll and yaw trim knobs. | Fixed. Roll and yaw trim are decorative. |
| Reheat switches behind the throttles. | Fixed. Decorative, because the simulator has no per-engine reheat state; reheat is the throttle past full or Space. |
| Reverse levers on the throttles. | Fixed. Each is clickable (`reversers`, hold) and lifts with the reversers. |
| Overhead fire handles shaped as T-handles, with DISCH lights; the roof strip light. | Fixed |
| Yoke switches: pitch trim rocker, AP disconnect, PTT. | Fixed. The captain's AP disconnect is clickable (`ap_disc`, off only; wired at merge time); the trim rocker and PTT are geometry only. |

### Unrealistic

| Finding | Status |
| --- | --- |
| All panels were black. The real panels are mid grey with white legends, and the instruments sit in black cases. | Fixed: grey panel, pedestal, engineer's panel and overhead, with grey-backed legends. |
| The glare shield was black. The real top is a pale moulding with a fan of stiffening ribs toward each end. | Fixed |
| The throttles were round knobs on thin rods. The real ones are flat grey blades with barrel grips that together form one bar numbered 1 to 4, with rounded end caps on 1 and 4. | Fixed |
| The throttle quadrant sat mid-pedestal behind two INS keypads. The real quadrant is at the pedestal's front, right under the engine instruments. | Fixed: quadrant moved forward and INS 3 moved to the aft step. |
| The yoke was a U-shaped tube. The real ram's-horn yoke has straight arms rising in a V from a hub, bending up into grips. | Fixed: V arms, grips with finger grooves, a hub plate with screws. |
| The nose lever was a small box on a hinged rod, and the gear lever was above it. The real nose selector, a white knob in a baulked gate, is at the top of the first officer's inboard column, with the gear selector below. | Fixed |
| Rudder pedals were flat boxes. | Fixed: frame, ribbed tread, toe-brake strip, cranked arm. |
| Sheepskin seat covers. | Fixed: grey check cloth, dark leather sides. |
| The overhead was a large panel under the middle of the roof. The real one is small, at the roof's front. | Fixed |
| The lining was beige. The real lining is a pale blue-grey. | Fixed |

### Should not be there

| Finding | Status |
| --- | --- |
| A turn coordinator in each pilot's T (Concorde has none). | Removed: replaced by the DME counter. |
| An invented 12-light warning panel and two rows of switches at the bottom of the centre panel. On the real aircraft, the engine instruments run down to the pedestal. | Removed: a blank strip with engine numbers instead. |
| Trim wheels at the quadrant's sides (Concorde uses knobs). | Removed |
| Two INS keypads at the front of the pedestal. | Removed: one INS 3 keypad aft. |

### Displays (all analogue)

| Finding | Status |
| --- | --- |
| Faces are the shared `gauge` shader dials. ASI 50–850 kt linear, Machmeter 0.4–2.4 linear. The real ASI has a non-linear scale with a VMO pointer and a counter, and the real Machmeter has a counter window and coloured arcs. | Remaining (shared shader) |
| N1 and N2 rows both show the one simulated spool speed (`n1`), and all four engines read the same. | Remaining (simulator limitation) |
| % area uses the Phantom's nozzle-position face (0–4). The real face reads 0–120 %. | Remaining |
| The HSI uses the heading indicator face, without a course arrow or deviation. The RMI uses the ADF face, with one needle and a fixed card. | Remaining |
| The ADI uses the generic blue/brown ball, without the flight director bars or the CHECK ATT tab. | Remaining |
| DME, AFCS counters, Icovol, CG and AoA strips are decorative, with made-up figures or fixed indices. | Remaining |

## Clickable controls

| Control | Action |
| --- | --- |
| Thrust levers 1–4 | Wheel: `throttle_up`, `throttle_down` |
| Reverse levers 1–4 | Hold: `reversers` |
| Pitch trim knob | Wheel: `trim_down`, `trim_up` |
| Gear selector | Click: `gear` |
| Nose/visor lever | Wheel: `flaps_up`, `flaps_down`, by its four detents |
| Parking brake | Click: `parking_brake` |
| Toe brakes (both pilots) | Hold: `brake_left`, `brake_right` |
| AFCS mode buttons | Click: HDG HOLD `ap_hdg`, VOR LOC `ap_nav`, LAND `ap_apr`, ALT HOLD `ap_alt`, VERT SPEED `ap_vs` |
| AT1/AT2 engage levers | Click: `ap_at` |
| AP1/AP2 engage levers | Click: `ap` |
| SPEED SELECT | Wheel: `ap_spd_up`, `ap_spd_down` |
| Heading selector | Wheel: `ap_hdg_right`, `ap_hdg_left` |
| Course selector | Wheel: `obs_right`, `obs_left` |
| ALTITUDE SELECT | Wheel: `ap_alt_up`, `ap_alt_down` |

Unclickable or decorative: all other AFCS buttons, the FD levers, roll and yaw trim, reheat switches, yoke switches, standby nose and gear selectors, radios, INS, overhead, engineer's panel (engine start, fuel, electrics: use F4), circuit breakers. The AFCS buttons and engage levers do not light or move with the autopilot state. That would need new `Input`s.

## What remains

- The Concorde-specific instrument faces listed under Displays. These need gated `kind() == 6u` work in `plane.wgsl` `gauge`.
- The engineer's panel is still a generic switch and gauge stand-in, recoloured grey with cream switch tips. The real panel's layout (fuel management with its CG trim transfer, engine start, intakes, electrics, air) is not reproduced.
- A real per-engine reheat state, so the reheat switches could be live.
- AFCS lamps that follow the autopilot's modes.

## Exterior rework

The exterior was rebuilt in `assets/blender/concorde.py` (shape), `assets/blender/concorde_paint.py` (baked paint) and `src/shaders/skinconcorde.wgsl` (finish). The CALLISTO scheme and QX-CLO are fictional. The sources are listed at the top of `concorde.py`.

| Was | Now |
| --- | --- |
| The wing was nearly a flat plate at its leading edge. | The leading edge droops along the span and the tip hangs 0.30 m. The amounts are estimates read off a head-on photograph. |
| The intakes were square boxes with a flat dark end. | Black lips raked back, white ducts with ramps in the roof, a splitter between the two, and the engine's face at the end. |
| Each nozzle was a plain tube. | Upper and lower buckets with a gap between them, hinge arms and jacks, side walls, and the 36-petal primary nozzle inside. |
| No fairings over the elevons' actuators. | One pod for each jack, the front half on the wing, the aft half moving with the elevon. |
| Plain gear legs, plain discs for wheels. | Side braces, steering jacks, torque links, hoses and spray guards; grooved tyres on dished rims with holes. |
| The tail bumper was one fixed leg. | Two wheels on a leg that retracts rearward behind two doors. |
| The fin met the fuselage at a corner. | A curved dorsal root. |
| A thick dark visor frame. | Thin white straps, and darker laminated glass from outside. |

Known differences:

- The drawn leading edge and tip are lower than the flat wing the flight model uses. The flight model was not changed.
- The drawn intakes' lower lips are about 0.24 m below the nacelles' contact points.
- The main gear's side brace meets both its ends only with the gear fully down or fully up; in between it is approximate.
- The model is 61.66 m long. Heritage Concorde gives 62.10 m.
- The buckets do not move with the reversers or with Mach number.
