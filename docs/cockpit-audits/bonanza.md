# Bonanza A36 cockpit audit

Aircraft: Beechcraft A36 Bonanza, serial E-2111 and after (the 1984 panel), as a 1990s aircraft with a conventional ("steam gauge") panel. Key `bonanza`. Cockpit code: `src/aircraft/bonanza/cabin.rs`.

## Sources

- **[S]** Beech 36/A36/A36TC shop manual, 1998 revision: <http://www.aeroelectric.com/Reference_Docs/Beech/beech_36_a36_a36tc_shop_manual_v1998.pdf>
  - Section 2: the parking brake is a pull control that only holds a valve.
  - Section 4: electric trim (E-978 on). It needs two actions, press to enable, then fore or aft. There is a TRIM INTER momentary button on the control wheel's left grip, and the PITCH TRIM switch is in the lower right corner of the panel. The single control column, Figure 4-1, applies to the earlier serials.
  - Section 5: from E-185 there are three green gear-down lights, one per leg, and a red in-transit light. All are out with the gear up.
- **[AC]** Aviation Consumer, "Beech 36, A36 Bonanza": <https://aviationconsumer.com/?p=1984>. The 1984 model has "an all-new (and very well laid out) instrument panel: gone was the trademark Bonanza throwover control wheel ... in favor of a pair of ordinary control yokes". It also has the conventional quadrant and the gear and flap switches in the usual places.
- **[B]** Black Square / Just Flight, *Bonanza Professional User Guide* (2025), a study simulation of a mid-2000s A36 with the 1984 panel: <https://downloads.justflight.com/products/JFF004080/BKSQ_BonanzaProfessionalManual.pdf>
  - p. 24: eight annunciators on the pilot's glareshield, with the ANNUN TEST button to the left of the magneto switch.
  - p. 34: the column of engine dials (MP, RPM, fuel flow, CHT, EGT, oil temperature, oil pressure).
  - p. 35: fuel gauges on the subpanel behind the quadrant, placarded 37 gal usable each.
  - p. 48: the volt and ammeters under the fuel gauges, the main breaker panel on the left sidewall and the avionics breakers under the copilot's subpanel.
  - p. 51: a pilot's and a copilot's wheel, each with a chronometer and a map light.
  - Engine section: "the friction lock knob located on the right of the throttle quadrant".
- **[FAR]** 14 CFR 23.781, cockpit control knob shapes, figures in the 2011 CFR: <https://www.govinfo.gov/content/pkg/CFR-2011-title14-vol1/pdf/CFR-2011-title14-vol1-sec23-781.pdf>
  - Flaps: an airfoil-shaped paddle.
  - Gear: a wheel.
  - Quadrant power: a wide smooth roller.
  - RPM: a paddle with a three-lobed crown.
  - Mixture: a roller with points.

No surveyed cockpit drawing was available. Positions, grip and knob sizes are estimates from photographs and the sources above, to within a few centimetres. Colours are estimates.

## Findings

### Should not be there

| Finding | Status |
| --- | --- |
| **The throw-over control column with a single wheel.** This belongs to the pre-1984 A36. From 1984 (E-2111 on) the A36 has two wheels, each on its own column out of the panel [AC][B]. | **Fixed**: two wheels on separate chrome columns, both moving with pitch and roll. The pilot's wheel carries the trim switch target. |
| Two gear lights (green and amber). The A36 has three green and one red [S]. | **Fixed**: three green lights and a red in-transit light. The red light is a new Bonanza-only lamp id (20) that is lit while the gear is between up and down, with bus power. |

### Unrealistic

| Finding | Status |
| --- | --- |
| Wheel: a uniform round tube, with box hub and box switches. | **Fixed**: a Beech-style wheel built along a spline. It has thicker moulded grips with four finger contours on the forward face, rounded horn ends, a moulded hub with a plain face plate (the factory emblem is left off) and screws. On the pilot's wheel: a split, ribbed electric trim rocker under the left thumb [S], a red TRIM INTER / AP disconnect button on the left grip's top, a microphone trigger on the forward face and a map light under the hub [B]. The column has a clamp, a bolt and a chrome escutcheon with screws. |
| Quadrant knobs: generic box, lathe and lathe shapes, on round wire levers. | **Fixed**: the [FAR] shapes, which Beech follows. The throttle is a wide black roller (34 mm), the propeller a blue crowned paddle with three lobes and bevelled faces, and the mixture a red roller with two rows of points. The flat satin steel blades have a bright, worn grip boss and steel ferrules. |
| Friction lock on the quadrant's face. | **Fixed**: moved to the housing's right side [B], with a knurled, ribbed knob on a chrome boss. |
| Quadrant legend "THR PROP MIX" as one string. | **Fixed**: THROTTLE / RPM / MIXTURE under each slot, plus brush seals in the slots and screws on the face. The real placard probably reads PROP rather than RPM; RPM is used because no PROP string exists in the shared legend table (adding strings slows the shader compile, see `label`). |
| Gear knob: a plain lathe drum. | **Fixed**: a tyre with a rounded tread and sidewalls and a grey hub cap each side, on a tapered chrome lever with a bushing. The axle runs across the lever, as in the [FAR] figure. The hotspot is moved onto the knob. |
| Flap knob: an extruded airfoil outline facing the pilot. | **Fixed**: the [FAR] paddle, square across the lever and teardrop-shaped in side view. The hotspot is moved onto it. |
| Trim wheel: a plain disc. | **Fixed**: a hub, a dished web, a thick rim with 48 finger ribs across the tread, a white index and a hub screw. |
| Parking brake: a box T-handle. | **Fixed**: a rounded T-handle with a finger groove underneath, on a chrome shaft with a hex nut on the panel. |
| Key: two boxes. | **Fixed**: the lock barrel, a brass blade, a rubber head with grip ribs and a ring hole, a key ring and a tag. |
| Rudder pedals: flat boxes. | **Fixed**: flattened steel arms, a cast plate wider at the toe, a rubber pad with nine tread ribs, and the toe brake master cylinder behind each pedal. |
| Fuel selector handle: a box and a triangle. | **Fixed**: a fin-shaped grip with ribbed sides that tapers to a pointer, with a white line along its top. |
| A placard where the pilot's column now comes out. | **Fixed**: moved clear. |
| The red split master rocker is a Cessna-style part. Whether the 1984 Beech subpanel has a split rocker or separate BAT and ALT toggles was not established. | Remaining (unverified) |
| The annunciator lenses carry no legends. [B] lists GEAR UP, LOW VOLTS, STARTER ENGAGED, DOOR, AC DOOR, SUCTION, STBY VAC and STBY ALT. | Remaining: the shared legend table lacks the strings (see `label`). |

### Missing

| Finding | Status |
| --- | --- |
| The copilot's control wheel. | **Fixed** (it has no trim switch). |
| Lever names on the quadrant. | **Fixed** |
| Yoke chronometers, an HSI or RMI, an autopilot annunciator strip, an engine monitor and an oxygen gauge are found on some 1990s and later aircraft [B]. They are optional equipment of the period, so the generic fit is kept. | Remaining (optional equipment) |
| The emergency gear hand crank behind the front seats [AC]. | Remaining |
| Control lock stowage. | Remaining |

### Displays and instruments

- **Flight instruments**: the six-pack is the basic T. The ASI arcs, AI, altimeter, turn coordinator, DG and VSI are drawn by the shared gauge shader and look right for the period. A DG rather than an HSI is a valid base fit.
- **Engine instruments**: the factory panel pairs manifold pressure with fuel flow on one dial, and pairs volts with amps. The simulator shows fuel flow on its own dial, and the volts share the ammeter. **Remaining**, as before.
- **Fuel gauges**: fractional, as in [B]. The "37 GALLONS USABLE" placards are not drawn (no string).
- **Gear lights**: **fixed**, see above.
- **Radios**: a generic stack (audio, GPS-com, nav-com, transponder, autopilot), not a particular aircraft's. It is kept.

## What changed

All changes are in `src/aircraft/bonanza/cabin.rs`, except one line in a shared file. `src/shaders/plane.wgsl` gets one additive lamp case, `case 20u`, for the Bonanza's gear in-transit light. It is used by no other aircraft. New helpers in the Bonanza module are `sweep` (a cross-section swept along a centreline), `spline` (Catmull-Rom) and `rsec` (a superellipse section).

## Verification

- `cargo check --release`: clean.
- `cargo test --release --bin fablegame -- hotspot bonanza layout_tests geometry_tests`: all pass. These cover the hotspot reachability and pick tests, the Bonanza layout, flight and dimension tests, and the finite-vertex and bounds test. `cockpit_mesh_budget` is new; it prints the cabin's vertex and triangle counts and caps them.
- `cargo test --release --test shaders`, for the new lamp case.
- Screenshots from the seat, before and after: views ahead, of the yoke, the quadrant, the left subpanel, the floor and the trim wheel. All controls sit inside the cabin. The new columns are horizontal and come out under the flight instruments, clear of the switch row. The grips first rendered pale in sunlight; they were changed to a dark satin plastic.
- In-game hover check: the scripted screenshots (`--cursor` pinned on the trim rocker, and on the gear knob as a control) did not show the hover ring for either control, including one this pass did not move. So the scripted-shot method, not the targets, is suspect. **Remaining**: hover over each control from the seat in an interactive session.

## Exterior

A later pass over the outside, against photographs ([P1] to [P7], listed with their URLs in `src/aircraft/bonanza/mod.rs`). Sizes are scaled off the tyres and the spinner, to a few centimetres.

- **Nose**: a moulded bowl instead of a flat face. The cooling inlets run round its shoulders, with a finned cylinder, baffle seal and leads behind them. Under the polished spinner are the landing light and the slatted induction grille. Each side has a panel of upright louvres. The openings are cut in the shader (`well`, `well_bonanza`), so the two must stay in step.
- **Landing gear**: the broad tapered main doors and the wheel bays they close, folded door edges, drag braces, white dished wheels with a brake disc and caliper, and the one-legged nose fork. Pivots, folds, axles and contact points are unchanged.
- **Control surfaces**: they had a trough 7 % of the chord wide at every hinge. They now have round noses under the fixed skin's edge. The flaps, ailerons and elevators have their pressed beads.
- **Tail and tips**: the stepped fin cap with the beacon on its front, VOR blades, a slightly longer tail cone, and wing tips with a sharp upswept edge. The flight and damage models keep `wing_sect` as it was.
- **Paint**: a gloss layer, small differences between sheets, film under the wings and belly, and the registration in large letters low behind the wing.
- **Not done or simplified**: no clear cover over the wing tip lights, no maker's lettering, cowl flaps without their linkage, and wells with only a little of their real plumbing. The generic shader (another player's Bonanza) has the scheme, seams, rivets and openings, but not the beads or the gloss layer.
- **Cost**: 109,324 triangles outside, down from 266,470 (`exterior_mesh_budget` holds it under 110,000).
