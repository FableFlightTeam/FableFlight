# Airbus A350-900 airframe and performance reference

This file collects references for the A350-941, the baseline A350-900 with two Rolls-Royce Trent XWB-84 engines, for FableFlight. It covers geometry, mass and balance, engines, performance and handling, and lists the exterior details a Blender modeller needs. It is a research document, not a specification. Each figure carries its source. Figures fall into four classes:

- **Documented**: stated in a primary source such as the TCDS, the Airbus AC document or an engine TCDS.
- **Measured (estimate)**: read off the scaled AC drawings by pixel measurement. These are usually good to about ±2–3%, because the drawings are not perfectly to scale.
- **Derived (estimate)**: calculated from documented figures. The method is shown.
- **Unverified / estimate**: from secondary or unofficial sources, or engineering judgement. Do not quote these as fact.

Units are metres, kilograms, kN and knots unless stated otherwise. Drawing positions use the conventions of `src/aircraft/b747/mod.rs` and `assets/blender/g650.py`. `d` is the distance aft of the nose tip in metres, `y` the distance out from the centreline in metres (positive means either wing), and `h` the height above the ground in metres with the aircraft at rest. Unless a statement says otherwise, `h` is at maximum ramp weight with a forward CG: the AC "MRW, FWD CG (26.2%)" column. The game body frame is +X right, +Y up, -Z forward, with its origin at the reference CG. A point (d, y_right, h) becomes body (y_right, h - CG_H, d - CG_D).

Configuration reproduced: **A350-941, Trent XWB-84 (not -84EP), weight variant WV000 (268 t MTOW, the 2014 entry-into-service standard), standard (non-ULR) winglet, basic fuel system (no MOD 110211)**. Where a later WV or standard differs, the difference is noted.

## Sources

Short tags are used in the text. Every figure is tagged.

| Tag | Source |
| --- | --- |
| [AC] | Airbus, *A350 Aircraft Characteristics – Airport and Maintenance Planning*, issue Nov 01/16, **Rev. 16, Feb 01/26**, https://mediaassets.airbus.com/pm_38_787_787482-4sir0n2x4f.pdf (index page: https://aircraft.airbus.com/en/customer-care/fleet-wide-care/airport-operations-and-aircraft-characteristics/aircraft-characteristics). Section numbers such as "AC 2-2-0" refer to it. |
| [TCDS] | EASA type-certificate data sheet **EASA.A.151, Airbus A350, Issue 33, 01.07.2026**, https://www.easa.europa.eu/downloads/17736/en |
| [E111] | EASA TCDS **EASA.E.111, Trent XWB series, Issue 20, 30 March 2026**, https://www.easa.europa.eu/en/downloads/7635/en |
| [EEDB] | ICAO Aircraft Engine Emissions Databank, **Issue 32B** (EASA-hosted), https://www.easa.europa.eu/en/downloads/131424/en, Trent XWB-84 **UID 01P18RR124** (it supersedes 14RR075 and 18RR079 and has the same performance figures) |
| [FF] | Airbus, *A350 Family Facts and Figures*, October 2024, https://www.airbus.com/sites/g/files/jlcbta136/files/2024-10/Airbus-A350-Family-Facts-and-Figures-October-2024.pdf |
| [LUL] | C. Lulla (Airbus), "Functional flexibility of the A350XWB high lift system", DLRK 2011, https://www.fzt.haw-hamburg.de/pers/Scholz/dglr/dlrk2011/Papers/241431.pdf |
| [STR] | H. Strüber (Airbus), "The aerodynamic design of the A350 XWB-900 high lift system", ICAS 2014, https://www.icas.org/icas_archive/ICAS2014/data/papers/2014_0298_paper.pdf |
| [REC] | D. Reckzeh (Airbus), "Multifunctional wing moveables: design of the A350XWB and the way to future concepts", ICAS 2014, https://www.fzt.haw-hamburg.de/pers/Scholz/dglr/hh/text_2017_05_04_FluegelA350XWB.pdf |
| [WP] | Wikipedia, "Airbus A350" (secondary; it cites the Aviation Week pilot report and Airbus technical references), https://en.wikipedia.org/wiki/Airbus_A350 |
| [RRP] | Rolls-Royce Trent XWB poster, https://www.rolls-royce.com/~/media/Files/R/Rolls-Royce/documents/civil-aerospace-downloads/High-Res-posters/High-Res-poster_Trent-XWB.pdf (figures taken from a search excerpt, not from the opened file) |
| [AFR] | FACC/Goodrich press release on the Trent XWB nacelle (2010), https://www.airframer.com/news/release/9737 (search excerpt) |
| [CW] | CompositesWorld, "Panelized option attested early on", https://compositesworld.com/articles/panelized-option-attested-early-on (search excerpt) |
| [ABTI] | Airbus, "A350: less weight, less fuel", https://aircraft.airbus.com/en/aircraft/a350-clean-sheet-clean-start/a350-less-weight-less-fuel-more-sustainable (search excerpt) |
| [CS25] | EASA CS-25 Large Aeroplanes (25.119, 25.337), https://www.easa.europa.eu/en/document-library/certification-specifications/group/cs-25-large-aeroplanes |
| [CARDS] | Unofficial pilot study flashcards (NOT authoritative): https://www.brainscape.com/flashcards/limitations-14462138/packs/21706421 , https://quizlet.com/hk/329014205/a350-limitations-flash-cards/ |
| [SCQ] | SmartCockpit A350 flight-envelope quiz (unofficial), https://www.smartcockpit.com/wp_quiz/airbus-a350-flight-envelope/ |

The AC document is Airbus copyright, "not to be reproduced without permission". Quote its numbers with attribution. Do not copy its drawings into the repository.

## 1. Geometry

### 1.1 Overall dimensions (documented)

| Item | Value | Source |
| --- | --- | --- |
| Overall length (nose tip to tailplane tip trailing edge) | **66.80 m** (219.16 ft) | [AC] 2-2-0 sheet 2, [FF] |
| Nose tip to fin-tip trailing edge | 66.61 m | [AC] 2-2-0 sheet 1 |
| Fuselage length (nose tip to tail-cone/APU-exhaust end) | **65.26 m** (214.11 ft) | [AC] 2-2-0 sheet 1 |
| Wing span (over the winglets) | **64.75 m** (212.43 ft) | [AC] 2-2-0, [FF] |
| Height (Airbus brochure figure) | **17.05 m** (55 ft 11 in) | [FF] |
| Fin top above ground, MRW fwd CG / aft CG | 17.26 / 17.20 m; 17.47 m at 140 t | [AC] 2-3-0 "VT" |
| Fuselage max outer width | **5.96 m** (19.55 ft) | [AC] 2-2-0, [FF] |
| Fuselage max outer height | **6.09 m** (19.98 ft) | [AC] 2-2-0 |
| Cabin width | 5.61 m (221 in) | [FF] ("221 inch-wide cabin / 5.6 m") |
| Wheelbase (nose gear to main bogie centre) | **28.665 m** (28.66 m) | [AC] 7-2-0, 2-2-0 |
| Nose tip to nose-gear axle | 4.63 m | [AC] 2-2-0, 4-4-0 |
| Main-gear track (bogie centre to bogie centre) | **10.600 m** | [AC] 7-2-0 |
| Main gear over the outer tyre edges | 12.87 m | [AC] 2-2-0 |
| Main bogie: wheel track (axle) / axle spacing | 1.735 m / 2.040 m | [AC] 7-2-0 |
| Nose wheels: track | 0.748 m | [AC] 7-2-0 |
| Tailplane span | **18.79 m** (61.65 ft) | [AC] 2-2-0 |
| Engine centreline, out from the aircraft centreline | **10.50 m** | [AC] 2-2-0 sheet 2 |
| Nose tip to nacelle inlet lip | **21.97 m** | [AC] 2-2-0 sheet 2 |
| Nose tip to the aftmost point of the wingtip (winglet trailing point) | 46.68 m | [AC] 2-2-0 sheet 2 |
| Wing chord at the side of the body | 13.47 m | [AC] 2-2-0 sheet 2 (interpretation of the dimension: root LE to root TE at the fuselage side; it agrees with the traced plan, 13.5 m) |
| Flap-track fairings, out from the centreline | 7.86, 12.75, 17.02 m | [AC] 2-2-0 sheet 2 |
| Winglet in plan: spanwise extent / fore-aft extent | 2.88 m / 5.18 m | [AC] 2-2-0 sheet 2 |
| Vertical tail: height above its root reference line | 9.42 m | [AC] 2-2-0 sheet 1 |
| Vertical tail: root chord / tip chord | 7.79 m / 3.04 m | [AC] 2-2-0 sheet 1 |
| Vertical tail: root LE to tip LE, horizontally | 9.09 m | [AC] 2-2-0 sheet 1 (read with the drawing's own scale; it also matches the 44° leading edge traced off the side view) |
| Horizontal tail: apex (LE on the centreline) to tip TE | 9.62 m | [AC] 2-2-0 sheet 2 |
| Horizontal tail: centreline chord / tip chord | 6.21 m / 2.46 m | [AC] 2-2-0 sheet 2 (interpretation confirmed by the trace: 6.33 m / 2.48 m) |

### 1.2 Ground clearances (documented, [AC] 2-3-0)

These are heights above the ground in metres. Door figures are taken at the sill centre and floor level.

| Point | MRW fwd CG 26.2% | MRW aft CG 33.2% | 140 t fwd 20% | 140 t aft 40% | Jacked (fuselage datum line, FDL, at 6.50 m) |
| --- | --- | --- | --- | --- | --- |
| D1 door 1 sill | 5.04 | 5.08 | 5.13 | 5.36 | 6.36 |
| D2 | 5.11 | 5.13 | 5.22 | 5.34 | 6.37 |
| D3 | 5.21 | 5.19 | 5.36 | 5.30 | 6.37 |
| D4 | 5.28 | 5.24 | 5.46 | 5.27 | 6.37 |
| D5 (inferred to be the cockpit escape hatch on the crown; the AC drawing marks it at the nose top) | 7.25 | 7.31 | 7.33 | 7.61 | 8.54 |
| C1 fwd cargo door / C2 aft / C3 bulk | 3.08 / 3.31 / 3.31 | 3.12 / 3.28 / 3.27 | — | — | 4.11 / 4.11 / 4.41 |
| F1 / F2 fuselage bottom, fwd / aft | 2.40 / 2.58 | 2.44 / 2.55 | 2.50 / 2.74 | 2.70 / 2.63 | 3.71 / 3.71 |
| F3 / F4 fuselage top, fwd / aft | 8.50 / 8.46 | 8.53 / 8.44 | 8.60 / 8.64 | 8.78 / 8.49 | 9.69 / 9.76 |
| BF1 / BF2 / BF3 belly fairing (BF2 is its lowest point) | 2.45 / 1.96 / 2.56 | 2.47 / 1.96 / 2.54 | — | — | 3.62 / 3.16 / 3.70 |
| EBAY avionics door | 2.40 | 2.44 | — | — | 3.71 |
| CP1 (cockpit window sill; see 1.6) | 5.82 | 5.87 | 5.90 | 6.18 | 7.16 |
| RD1 (radome, lower) | 3.95 | 4.00 | 4.03 | 4.32 | 5.30 |
| W1 winglet top (standard) | **9.45** | 9.42 | 9.62 | 9.48 | 10.57 |
| W1 winglet top (ULR winglet) | 9.95 | 9.92 | — | — | 11.07 |
| W2 wingtip lower | 7.02 | 7.00 | 7.19 | 7.09 | 8.38 |
| HT tailplane tip | 7.75 | 7.69 | 7.96 | 7.64 | 8.82 |
| AP APU exhaust | 6.70 | 6.64 | 6.91 | 6.59 | 7.72 |
| VT fin tip | 17.26 | 17.20 | 17.47 | 17.14 | 18.27 |
| N1 nacelle bottom | **0.76** | 0.77 | 0.88 | 0.95 | 1.99 |
| N1 including the drain mast | 0.60 | 0.61 | 0.73 | — | 1.81 |

The cabin floor is about 2.64 m above the fuselage bottom: the D1 sill at 5.04 m minus F1 at 2.40 m. When jacked, the FDL (6.50 m) runs about 0.14 m above the cabin floor (6.36 m) (derived).

Moving-surface heights at MRW with a forward CG, from [AC] 2-3-0 sheets 3–9:

- Droop nose, inboard 3.43 m / outboard 4.60 m.
- Slats, 6 per side, from 4.62 m (slat 1 inboard) to 6.66 m (slat 6 outboard).
- Flaps extended, from 2.57 m (flap 1 inboard) to 5.69 m (outboard flap tip).
- Spoilers 1–7 extended, from 5.03 to 7.08 m.
- Ailerons down, from 5.95 to 6.84 m; ailerons up, from 6.96 to 7.49 m.
- Flap-track fairings, retracted 3.75 / 4.56 / 5.21 m and extended 2.86 / 3.37 / 4.04 m.

### 1.3 Fuselage

**Cross-section.**
- The outer section is 5.96 m wide and 6.09 m high [AC]. Wikipedia describes it as a "double-lobe (ovoid)" section with a 5.97 m maximum outer diameter [WP].
- Measured off the front view (estimate): the sides are nearly vertical, with the half-width within 2.93–2.98 m from about 1.0 m to about 3.4 m above the fuselage bottom. The widest point is therefore at or slightly below mid-height. The upper lobe closes to the crown with a radius of about 2.9–3.0 m, and the lower lobe is slightly flatter.
- In the AC cargo-door section (2-7-0, fig. 991-004) the section looks almost circular. For modelling, use a super-ellipse or two arcs. Take an upper half-height of 3.10 m and a lower half-height of 2.99 m, both measured from the widest line, with a half-width of 2.98 m (estimate).
- Below the wing box, the belly fairing adds about 0.45–0.55 m of depth. Its lowest point, BF2, is at 1.96 m against 2.40 m for the fuselage bottom [AC].
- The constant section runs from about d = 11 m to d = 48 m (measured).

**Profile stations (measured estimate).** Traced off the AC side and plan views (2-2-0 and 8-0-0). Heights are rescaled to the AC MRW heights: fuselage bottom 2.40 m, crown 8.49 m, height 6.09 m.

| d (m aft of nose) | half-width (m) | top h (m) | bottom h (m) | notes |
| --- | --- | --- | --- | --- |
| 0.10 | 0.29 | 4.27 | 3.77 | radome tip; its centre is about 4.0 m high, about 1.6 m above the bottom line |
| 0.50 | 0.66 | 4.79 | 3.38 | |
| 1.00 | 0.94 | 5.21 | 3.13 | |
| 1.40 | 1.15 | 5.55 | 3.0 | radome/nose joint (vertical line in side view) |
| 2.00 | 1.38 | 6.06 | 2.82 | windshield lower corner region |
| 3.00 | 1.71 | 7.00 | 2.61 | pilot eye station (3.04 m) |
| 4.00 | 2.00 | 7.55 | 2.50 | escape hatch 4.12 m |
| 5.00 | 2.25 | 7.89 | 2.44 | |
| 6.00 | 2.47 | 8.15 | 2.40 | door 1 at 6.82 m |
| 8.00 | 2.80 | 8.40 | 2.40 | |
| 9–11 | 2.87–2.98 | 8.49 | 2.40 | joins the constant section |
| 11–48 | 2.98 | 8.49 | 2.40 (belly fairing below, d ≈ 20–43) | constant section |
| 50.0 | 2.91 | 8.49 | 2.87 | tail upsweep begins at about d = 45–46 |
| 52.0 | 2.72 | 8.40 | 3.29 | door 4 at 52.55 m |
| 54.0 | 2.43 | 8.28 | 3.72 | |
| 56.0 | 2.04 | 8.15 | 4.19 | |
| 58.0 | 1.54 | 7.99 | 4.66 | safety stay point 58.75 m |
| 60.0 | ≈1.2 | 7.76 | 5.17 | |
| 62.0 | ≈0.95 | 7.39 | 5.64 | |
| 64.0 | ≈0.6 | 6.98 | 6.14 | |
| 65.26 | 0.13 | ≈6.9 | ≈6.3 | APU exhaust (AP at 6.70 m [AC]) |

- The tail upsweep of the underside is about 13° (measured from 50 to 64 m).
- The crown stays level to about d = 50 m. It then falls about 4° to the fin trailing-edge root at d ≈ 60 m and about 9° from there to the tail tip.
- The plan view of the nose is a smooth ogive, with the half-width reaching 2.0 m at d = 4 m and 2.8 m at d = 8 m.

**Nose and cockpit.** The nose is a short, blunt, rounded "beak". The radome tip sits low, about a quarter of the fuselage height above the bottom line. The crown line rises steadily to the cockpit and on aft to about d = 9 m. Both the AC drawings and the composite-materials map ([AC] 10-0-0 fig. 991-006) show the nose structure around the cockpit as **aluminium alloy** and the radome as **quartz/glass**.

### 1.4 Doors and openings

Positions are measured to the door, as drawn ([AC] 2-7-0 fig. 991-001). Sizes come from [AC] 2-7-0 figs. 991-002 to 991-131. The interpretation of the size labels is noted.

| Opening | d (m) | Side | Size (from the AC dimensioning) |
| --- | --- | --- | --- |
| Door 1L/1R (type A) | 6.82 | both | 1.26 m wide at the top of the cut-out, 2.16 m high; 0.06 m step from the floor |
| Door 2L/2R (type A) | 18.86 | both | 1.26 × 2.16 m |
| Door 3L/3R (type A, over the wing) | 37.93 | both | 1.26 × 2.11 m |
| Door 4L/4R (type A) | 52.55 | both | 1.26 × 2.16 m |
| Cockpit escape hatch (crown, right of centre) | 4.12 | top | small hatch on the crown |
| Avionics compartment door (belly) | 6.54 | bottom | just aft of the nose-gear bay |
| Forward cargo door | 11.68 | right | 2.91 m wide; 1.76 m clear height (2.40 m including its frame); opens upward, swing 2.55 m |
| Aft cargo door | 47.30 | right | 2.85 m wide; 1.75 m clear height (2.40 m); swing 2.53 m |
| Bulk cargo door | 49.99 | left | 0.95 m wide × 0.76 m clear (1.76 m figure as dimensioned) |
| Nose-gear doors | ≈ 4–7 | bottom | 4 doors opening sideways: the fwd pair is hydraulic and closes again after extension; the aft pair is mechanically linked and stays open with the gear down. AC fig. 991-131 gives door lengths of about 2.9 m and 2.0 m and opening angles of 61.8° and 69.8°. |
| Main-gear doors | ≈ 31–35 | bottom | one main door per gear (opening 81.3°, swing R 2.43 m); closed on the ground except while the gear moves. The leg also carries a small fixed fairing door and a hinged door. |

The passenger and cargo doors are plug doors with a curved top outline. On the real aircraft, doors 1–4 are rectangles with rounded corners, about 1.1 m wide in clear opening. The 1.26 m AC figure is the outer cut-out at its widest (estimate; verify against photographs).

**Passenger windows (measured estimate).** In the AC side view the window pitch is **0.63 m**, which matches 25-inch frame spacing. Counts per side in the AC drawing:

| Stretch | Windows (drawing) |
| --- | --- |
| Door 1 to door 2 | about 15 |
| Door 2 to door 3 | about 19 |
| Door 3 to door 4 | about 21–22 |
| Aft of door 4 | 1–2 |

The windows are tall ovals, roughly 0.27 m wide by 0.40 m high (estimate; check against photographs). Their centres sit about 0.8–1.0 m above the cabin floor, about 5.9–6.0 m above the ground at MRW (estimate).

### 1.5 Wing

**Documented and widely quoted figures**

| Item | Value | Source / status |
| --- | --- | --- |
| Span | 64.75 m | [AC], [FF] documented |
| Reference area | **442 m²** (A350-1000: 464.3 m²) | [WP] citing Airbus technical data. Airbus brochures do not give it. Treat as well established but secondary. |
| Aspect ratio | **9.49** (= 64.75² / 442) | [WP]; consistent with the above |
| Quarter-chord sweep | **31.9°** (design cruise M 0.85) | [WP] citing the Aviation Week pilot report |
| Wingtip device | curves upward over the final 4.4 m | [WP] |
| Wing structure | CFRP skins and spars (A350 "53 % composites") | [FF], [AC] 10-0-0 |

**Planform, measured off the AC scaled plan (8-0-0) and the dimension sheet (2-2-0).** These are estimates.

| y (m out) | LE d (m) | TE d (m) | chord (m) | notes |
| --- | --- | --- | --- | --- |
| 0 (extrapolated to the centreline) | 20.1 | 35.9 | 15.8 | |
| 2.98 (side of the body) | 22.4 | 35.9 | 13.5 | AC 13.47 m |
| 7.75 (leading-edge kink, engine inboard) | 26.0 | 35.9 | 9.9 | the inboard trailing edge is unswept |
| 10.2 (trailing-edge kink) | 27.7 | 35.9 | 8.2 | at about the engine station |
| 13.24 | 30.0 | 37.2 | 7.1 | |
| 17.0 | 32.6 | 38.7 | 6.1 | |
| 20.6 | 35.2 | 40.0 | 4.9 | outboard flap ends / aileron 1 begins at about y = 20 |
| 24.2 | 37.7 | 41.6 | 3.85 | aileron 1 / aileron 2 split at about y = 24.5 |
| 27.9 | 40.3 | 43.1 | 2.85 | |
| 29.5 (winglet blend starts) | 41.4 | 43.8 | 2.4 | ailerons end at about y = 29 |
| 32.375 (tip) | ≈45.3 | 46.68 (AC) | ≈1.3 | top of the curved winglet |

- **Leading-edge sweep** is about **37°** inboard of the engine and about **35°** outboard (measured). The trailing edge is unswept inboard of y ≈ 10.2 and swept about **22°** outboard. The implied quarter-chord sweep outboard is **32.1°**, which agrees with the quoted 31.9°.
- **Gross trapezoidal area** to y = 29.5, including the body carry-through, is about 450 m² by the trace, or about 455 m² with the winglets. Exposed area is about 363 m². The difference from 442 m² is within the drawing accuracy and the area definition.
- **MAC (derived, recommended): 9.1 m (9.06–9.15 m)**, leading edge **28.47 m** aft of the nose. Method: the AC "Maximum Pavement Loads" (7-3-0) give nose and main loads at MRW for several CG positions in % MAC. At WV000 268.9 t, 33 % gives 125,960 kg per main strut and 38.09 % gives 128,150 kg. At WV001 275.9 t, 33.2 % gives 129,330 kg and 34.83 % gives 130,040 kg. The fwd-CG cases are 23.4 % at 250.2 t and 24.26 % at 275.9 t. Taking moments about the main bogie, at d = 4.63 + 28.665 = 33.295 m, gives one consistent line: MAC 9.06–9.15 m, LEMAC 28.46–28.49 m. The trace estimate (9.36 m MAC at y ≈ 10.8 m, LE ≈ 28.1–28.2 m) agrees within the drawing error.
- No straight trapezoid can match 442 m², 64.75 m and a 9.1 m MAC together, because the A350 has a large inboard chord extension. Model the kinked planform above rather than a single trapezoid.
- **Dihedral (measured from the front view, estimate): about 5°** on the wing mean line from y = 13 to y = 30. The upper surface gives about 4.7° and the lower about 5.8°. At y = 30 the wing is about 7.0–7.2 m above the ground (AC W2: 7.02 m).
- **Thickness (estimate):** about 1.3–1.5 m deep at the side of the body, about 0.6 m at y = 13 and about 0.3 m at y = 25. That gives t/c of roughly 10–11 % at the root and 7–9 % outboard. The root lower surface is about 1.1–1.3 m above the fuselage bottom.
- **Twist and incidence:** not published. Wikipedia notes that the twist was revised in the performance-improvement package [WP]. A typical transport washout of 4–6° root to tip and about 2–3° root incidence to the FDL are unverified estimates.
- **Winglet (curved, "sharklet-style"):**
  - In plan it adds 2.88 m spanwise and runs 5.18 m fore and aft from its blend line to its trailing point [AC].
  - Its top is at 9.45 m against about 7.0 m for the wingtip lower edge (W1/W2) [AC]. That is about 2.0 m above the extended wing plane (measured).
  - The curve starts at about y = 30.5 m. The final portion leans about 70–75° from horizontal, i.e. 15–20° outboard of vertical (measured estimate).
  - The leading edge sweeps back strongly into the winglet, and the trailing point lies 46.68 m aft of the nose [AC].
  - The ULR winglet stands 0.50 m taller (W1 ULR 9.95 m) [AC]. Whether later standard production -900s carry it is unverified.

**Moving surfaces per side ([LUL], [STR], [AC] 2-3-0)**

| Device | Count per side | Notes |
| --- | --- | --- |
| Droop nose device (DND) | 1 | Inboard of the engine (y ≈ 3.5–9 m, estimate). Gapless; it rotates on a hinge near the lower surface, up to **25°** [STR]. Chord about 1.0 m in plan (measured). |
| Slats | 6 | Outboard of the engine to the tip (y ≈ 11.5–29.5 m, estimate). "Contour generated sealed slats": sealed in lever positions 1–3, unsealed only in FULL [LUL]. Chord about 0.7 m inboard, tapering to about 0.4 m (measured). |
| Inboard nacelle strake | 1 per nacelle | On the inboard side of the nacelle; its vortex delays separation behind the pylon [STR]. |
| Flaps | 2 (inner, outer) | **Adaptive dropped hinge flaps (ADHF)** on simple hinges, without tracks [REC], [STR]. The inner flap runs from the side of the body to about the nacelle (about 3–10 m); the outer from about 10.3 to 20 m (estimate). The outer flap's kinematics add a streamwise motion to seal the inter-flap gap [REC]. Three flap-support fairings per side at y = 7.86, 12.75 and 17.02 m [AC]. In plan, about 0.7–0.9 m of flap chord shows aft of the spoilers (measured). |
| Droop panel + spoilers | 1 droop panel + **7 spoilers** | The droop panel and spoilers 1–2 sit over the inner flap and spoilers 3–7 over the outer flap [LUL]. The spoilers droop down to 12° with the flaps to control the flap gap [STR]. Spoiler chord about 0.9 m (measured). |
| Ailerons | **2** | Outboard of the outer flap (about 20–24.5 m and 24.5–29 m, estimate). They droop with the flaps for high lift [LUL]. Chord about 0.85 m, about 23 % of local chord (measured). |
| Differential flap setting / variable camber | — | An active differential gearbox lets the inner and outer flaps run differentially for load control, cruise camber trim and lateral trim [LUL], [REC]. TCDS special condition SC D-20 covers "lateral trim function through differential flap setting" [TCDS]. |

### 1.6 Cockpit section and windshield (the "raccoon mask")

The A350 has **six flight-deck windows**: two large windshields and two side windows on each side [WP: "six-panel flightdeck windscreen, with the centre post width reduced"]. The black painted surround that gives the "mask" look outlines all six. Measured estimates from the AC front and side views:

| Item | Value | Status |
| --- | --- | --- |
| Window band, fore and aft (side view) | d ≈ 2.0 m (windshield lower-front corner) to d ≈ 3.8 m (rear edge of the aft side window) | measured |
| Window sill height | **5.82 m** at MRW, which is AC "CP1" (the sill traced off the side view, rescaled, gives the same value), about 3.4 m above the fuselage bottom and 2.65 m below the crown | documented (CP1) / measured |
| Windshield panes (front view) | each about 0.89 m wide, projected (x = 0.06–0.95 m from the centreline); centre post about 0.12 m; projected height about 0.65 m (5.9 → 6.6 m in the drawing frame). The panes are steeply raked, so the true pane length is larger. | measured |
| First side window (sliding, crew-openable) | d ≈ 2.55–3.15 m; top edge rises from about 6.7 to 7.0 m (MRW) | measured |
| Second side window (fixed, aft) | d ≈ 3.30–3.80 m; top about 7.2–7.4 m | measured |
| Window top line | follows the crown curve about 0.6–1.0 m below the outer skin | measured |
| Pilot eye position | **3.04 m aft of the nose tip, 0.53 m either side of the centreline** | [AC] 4-4-0 (Airbus design eye: "eyes in line with the red and white balls") |
| Pilot eye height | about **6.27 m** above the ground: the over-nose angle of 20° to the first visible ground at 14.20 m ahead of the nose gives 17.24 × tan 20°. The figure's weight is unspecified. That puts the eye about 0.45 m above the window sill and about 3.9 m above the fuselage bottom. | derived (estimate ±0.2 m) |
| Vision angles | 20° down over the nose and 27° up; 32° up and 15° down at the side (perpendicular plane); 120° aft azimuth with the head turned (105.5° on the opposite side) | [AC] 4-4-0 |

### 1.7 Empennage

**Horizontal tail.** Derived from [AC] 2-2-0 and the plan trace (estimate where stated):
- Apex (LE on the centreline) at d = 57.18 m. Centreline chord 6.21 m, so the centreline TE is at d = 63.39 m.
- Tip at y = 9.395 m with a 2.46 m chord: tip LE at d = 64.34 m, tip TE at d = 66.80 m.
- LE sweep **37.3°**, TE sweep about 19.9°, quarter-chord sweep about **33.5°**.
- Gross area (trapezoid to the centreline) about **81.5 m²**, aspect ratio about 4.3, taper about 0.40. A published area was not found.
- Dihedral about **6°** (measured from the front view). The tip is at 7.75 m above the ground [AC HT] and the root, at the tail cone, at about 6.6–6.9 m (estimate).
- Elevator: one per side in the AC drawings, about 30 % of chord, full span (measured).
- The tailplane is a trimmable horizontal stabiliser. Its pivot is inside the tail cone near the rear spar (location estimate). A visible slot or seal fairing at the root is typical. The model blends the root into the tail cone on a fillet of about 0.40 m radius, fading out at the leading edge and over the aft half of the chord, clear of the elevators (estimate; `assets/blender/a350.py` `stab_ring`).

**Vertical tail** ([AC] 2-2-0, derived):
- Root reference line at d = 54.48 m (LE) to 62.27 m (TE), chord 7.79 m. Tip LE at 63.57 m and tip TE at 66.61 m, chord 3.04 m.
- Height 9.42 m. The root line is about 7.84 m above the ground at MRW: 17.26 − 9.42.
- LE sweep **44.0°**, TE sweep about 24.7°, quarter-chord sweep about **40°**.
- Area about **51.0 m²** above the reference line, aspect ratio about 1.74. A dorsal fillet blends the leading edge into the crown from d ≈ 53.
- The fin's root (and the dorsal fillet's) flares into the crown on a fillet of about 0.55 m radius, meeting the skin at a shallow angle. The fillet fades out over the first 0.8 m of the chord and the last 4 m, so that the trailing edge stays sharp and the fillet keeps clear of the rudder. This is an estimate from photographs; `assets/blender/a350.py` `fin_ring` builds it (see "root fillets" there).
- Rudder: a single surface in the AC drawings, about 27–31 % of chord, full height (measured).
- Fin thickness at the root about 0.75 m (measured from the front view). The HF antenna fairing is in the fin leading edge [AC] 2-11-0.

### 1.8 Engines, nacelles and pylons (geometry)

| Item | Value | Source |
| --- | --- | --- |
| Fan diameter | **3.00 m** (118 in), 22 blades | [E111]; blade count [RRP], [WP] |
| Bare engine length (A1 to A7 flange) | 4.483 m | [E111] |
| Bare engine maximum radius (excluding the drain mast) | 2.001 m | [E111] |
| Nacelle inlet lip | d = 21.97 m | [AC] |
| Nacelle max diameter | ≈ 3.9–4.1 m, at d ≈ 24.3–24.9 m | measured (plan and front views) |
| Fan cowl / thrust-reverser sleeve trailing edge (bypass exit) | d ≈ 27.9 m, so the lip-to-bypass-exit length is about 5.9–6.0 m | measured |
| Core cowl and exhaust plug end | d ≈ 29.5–30 m (partly hidden under the wing in plan) | estimate |
| Engine centreline | y = 10.50 m [AC]; h ≈ **2.75 m** at MRW: N1 0.76 m plus a nacelle radius of about 2.0 m (estimate; the front view gives 2.6–2.8 m) | derived |
| Nacelle bottom | 0.76 m, or 0.60 m at the drain mast (MRW fwd CG) | [AC] |
| Pylon | Titanium primary structure [AC] 10-0-0. The engine is close-coupled: the fan cowl's upper line almost meets the droop nose. The pylon fairing runs aft under the wing to about d ≈ 31–32 m. | measured / estimate |
| Thrust line | about 2.2–2.4 m below a reference CG at h ≈ 5.0 m, so thrust gives a nose-up pitch moment | derived estimate |

The nacelles have no chevrons: plain smooth exits on both the bypass and core nozzles. The fan cowls carry a long inboard strake [STR].

### 1.9 Landing gear

| Item | Value | Source |
| --- | --- | --- |
| Nose gear | Twin wheels on a single-stage oleo with a forward drag stay. Retracts **forward**. Steerable (nose-wheel steering in the main fitting). Hydraulics from the yellow system. | [AC] 2-9-0 |
| Nose-gear axle station | d = 4.63 m, on the centreline | [AC] |
| Nose tyres | **2 × 1050×395R16 28PR**, 16 in wheels: about 1.05 m diameter, 0.395 m wide. 12.2 bar (177 psi). | [TCDS] 2.12, [AC] 7-2-0 |
| Main gear | Mounted in the wing just outboard of the wing root, "within the trailing edge". **Retracts sideways (inboard) into fuselage bays.** 4-wheel twin-tandem bogie, double side stay (fwd and aft), separate lock stays, bogie pitch trimmer actuator. One main door per gear. Hydraulics from the green system. | [AC] 2-9-0 |
| Main-bogie centre | d = 4.63 + 28.665 = **33.295 m**; y = ±5.300 m | [AC] (derived) |
| Main tyres | **8 × 1400×530R23 42PR**, 23 in wheels: about 1.40 m diameter, 0.53 m wide. 16.6 bar (241 psi) at WV000. | [TCDS], [AC] 7-2-0 |
| Main-bogie layout | axles 2.040 m apart; 1.735 m between the wheel centres on an axle | [AC] |
| Load on the mains at MRW | 93.7 % (CG 33 %) to 95.3 % (CG 38.1 %) | [AC] 7-2-0 |
| Wing jacking point (near the main gear) | d = 33.22 m, y = ±8.71 m | [AC] 2-14-1 (jacking datum X = 0; assumed at the nose tip, consistent with the 4.63 m nose gear) |
| Forward fuselage jacking point | d = 4.77 m | [AC] 2-14-1 |
| Tail safety stay | d = 58.75 m | [AC] 2-14-1 |
| Oleo and tyre travel, static to unloaded (derived) | About **0.39 m** at the nose gear: lifting the fwd jacking point from 3.08 m (on wheels, 130.7 t) to 4.32 m (jacked) leaves the nose tyres 0.85 m clear. About **0.7 m** at the main gear: 4.65 → 5.66 m at the wing jacking point with 0.30 m clearance, which includes the bogie tilting when unloaded. Strut lengths are not published. Estimates: nose leg about 2.0 m from bay to axle; main leg about 3.5 m from trunnion to bogie pivot. | derived / estimate |

Retraction geometry for modelling (estimate):
- The main leg pivots about a fore-aft axis near the wing rear spar, at about y ≈ 5.3–5.6 m and h ≈ 4.0–4.3 m. It swings inboard through about 90° so that the bogie lies roughly flat in the fuselage bay, which sits under the floor aft of the wing box at d ≈ 32–35 m.
- The bogie pitch trimmer actuator sets the stow attitude.
- The nose leg pivots about a lateral axis near the bay's aft end and swings forward and up about 90–100° into the bay under the cockpit floor. The AC retraction sweep figure (2-9-1 fig. 991-002) shows the tyre arc.

### 1.10 Belly fairing, APU and other details

- **Belly fairing:** runs from about d = 20–21 m to about 42–43 m (measured). It is deepest around d = 28–34 m, at 1.96 m above the ground against 2.40 m for the fuselage bottom [AC BF2]. The main-gear bays and doors are in its rear half.
- **Wing-to-body fairing (model, estimates from photographs; not dimensioned in the AC):** the wing's upper skin flares up into the body's side on a fillet of 0.55 m radius between the leading-edge and trailing-edge devices, 0.32 m beside the droop nose and the droop panel, and 0.17 m beside the inner flap. These limits keep it clear of the moving surfaces, which start 3.10–3.25 m out. The lower skin flares into the belly fairing on 0.30 m, except beside the main leg's slot and door (d ≈ 32–34 m). In plan, the root's leading edge sweeps up to 0.35 m forward into the body, and its trailing edge runs up to 0.8 m aft along it. `assets/blender/a350.py` `wing_root_ring` builds it.
- **APU:** Honeywell HGT1700 [TCDS]. The exhaust is at the tail-cone tip (d = 65.26 m, h = 6.70 m) [AC]. The APU access doors are on the tail cone (TCDS ESF D-34). The air-intake door is on the tail-cone side or underside (estimate).
- **Exterior lighting** ([AC] 2-10-0):
  - Navigation lights: green right and red left at the wingtips/winglets, white on the tail cone.
  - Red anti-collision beacons, one upper (crown) and one lower (belly).
  - White strobes at the wingtips and the tail.
  - Logo lights on the tailplane upper surface, lighting the fin.
  - Engine-scan and wing-scan lights on the fuselage sides, ahead of the wing.
  - Taxi-camera lights on the nose gear and main gear.
  - Landing, runway turn-off, taxi and take-off lights on the nose gear and wing root/belly.
  - Cargo-compartment flood lights and gear-bay dome lights.
- **Antennas and probes** ([AC] 2-11-0):
  - Crown: GNSS 1/2, TCAS 2 (top), WACS, SATCOM, VHF 1, ADF 1/2, VHF 3, ELT. TCAS 1 (top) sits forward on the right crown.
  - Belly: DME 1/2, marker, radio altimeters R1–R3 / E1–E3, TCAS 1/2 (bottom), VHF 2.
  - Fin: HF in the fin leading edge, VOR on the fin tip, optional Ku/Ka radome on the crown aft of the wing.
  - Nose: pitot, AoA vanes, TAT probes 1/2, side-slip sensors SSA 1–3, multifunction probes MFP 1–3, ice detector, and localizer, glideslope and weather-radar antennas in the radome.

## 2. Mass and balance

| Item | Value | Source |
| --- | --- | --- |
| MTOW, WV000 (chosen baseline) | **268,000 kg** (MRW 268,900 kg) | [AC] 2-1-0 |
| MLW, WV000 | **205,000 kg** | [AC] |
| MZFW, WV000 | **192,000 kg** | [AC] |
| Other WVs (for reference) | WV001 275 t / 207 / 195.7; WV010 and WV022 280 t; **WV020 283 t / 207 / 195.7** (the TCDS maximum); WV013 (ULR) 280 t | [AC], [TCDS] |
| Usable fuel, basic | **140,795 l = 110,523 kg** at 0.785 kg/l. Wing tanks 29,924 l **each**, centre 80,947 l. | [TCDS] 2.2 (the wing figure is per wing: 2 × 29,924 + 80,947 = 140,795) |
| Usable fuel, AC figure | 138,000 l = 108,330 kg (ULR: 165,000 l = 129,500 kg) | [AC] 2-1-0 (it differs from the TCDS basic figure by 2 %; prefer the TCDS) |
| Max fuel capacity (brochure) | 141,000 l | [FF] |
| Fuel density used by Airbus | 0.785 kg/l | [TCDS], [AC] |
| Manufacturer's weight empty | about 115.7 t | [WP] (secondary, uncited figure; unverified) |
| Typical OEW | about **135–142 t**, depending on cabin. The AC uses 140 t as its "light weight, maintenance configuration" and 130.7 t in its jacking table. | estimate; [WP] gives 139.3 t "typical" |
| Standard seating | 315 (48 business, 267 economy) in two classes; maximum 440 (exit limit) | [AC], [TCDS] |
| Cargo loads | forward 22,000 kg, aft 19,000 kg, bulk 3,468 kg ([TCDS]; the AC gives 1,500 kg bulk) | [TCDS], [AC] |
| MAC | **≈ 9.1 m**, LEMAC ≈ **28.47 m** aft of the nose | derived (section 1.5) |
| CG range | About 23–38 % MAC at MRW, used for the gear-load cases: fwd 23.1–24.3 %, aft 33–38.1 %. The full envelope reaches about 17.5–42 % MAC at light weights (AC jacking cases at 17.5/20/41/42 %; ground clearances at 20 % and 40 % for 140 t). The certified envelope is in the AFM, not public [TCDS 1.6]. | [AC] 7-3-0, 2-3-0, 2-14-1 / estimate |
| Reference CG for the game (suggestion) | about 27 % MAC, d ≈ **30.9–31.0 m** aft of the nose; h ≈ 5.0 m above the ground at rest. The fuselage centre is at about 5.45 m; the CG of a low-wing airliner usually lies a little below it. | estimate |
| Main gear position relative to the MAC | 33.295 m, about 53 % MAC | derived |

**Inertia (estimate; no published values).** Two independent estimates agree to about ±15 %:

- **Method 1**: scale the 747-400 values in `src/aircraft/b747/mod.rs` by m·L².
- **Method 2**: Roskam-style non-dimensional radii of gyration: R̄x ≈ 0.26 (span), R̄y ≈ 0.37 (length), R̄z ≈ 0.45 (mean of span and length).

At m ≈ 215 t (about OEW + half fuel + typical payload):

| Axis | Estimate (kg m²) |
| --- | --- |
| Pitch Iyy | about 3.0 × 10⁷ |
| Yaw Izz | about 4.5 × 10⁷ |
| Roll Ixx | about 1.6–1.9 × 10⁷ |

Roll inertia rises strongly with wing fuel.

## 3. Engines: Rolls-Royce Trent XWB-84

| Item | Value | Source |
| --- | --- | --- |
| Type | Three-shaft high-bypass turbofan: 1-stage fan, 8-stage IPC, 6-stage HPC, annular combustor with 20 nozzles, 1-stage HPT, 2-stage IPT, 6-stage LPT, dual-channel FADEC | [E111] |
| Take-off thrust (net, 5 min) | **374.5 kN (84,200 lbf)** per engine. Equivalent bare engine: 379.0 kN. | [E111] |
| Maximum continuous (net) | 317.6 kN (71,400 lbf) | [E111] |
| Rated thrust (ICAO) | 379 kN | [EEDB] |
| Flat-rating temperature | Not given in [E111]. The engine may be used up to ISA +40 °C. The AC take-off charts are published for ISA and ISA +15 °C. An ISA +15 °C flat rating is a common assumption but is **unverified**. | [E111], [AC] 3-3-0 |
| Bypass ratio | **9.01** (ICAO, take-off); 9.6:1 (Rolls-Royce marketing figure) | [EEDB]; [RRP] |
| Overall pressure ratio | 41.1 (ICAO, take-off); 50:1 (Rolls-Royce top-of-climb figure) | [EEDB]; [RRP] |
| Fuel flow per engine, ICAO LTO | take-off **2.819 kg/s**, climb-out 2.306, approach 0.801, **idle 0.291 kg/s** | [EEDB] UID 01P18RR124 |
| Both engines (for `Spec::fuel_flow`) | idle about 0.58 kg/s; take-off about 5.64 kg/s | derived from [EEDB] |
| Dry weight | 7,277 kg (bare engine) | [E111] |
| Rotor speeds, 100 % | N1 2,700 rpm, N2 8,200, N3 12,600. Take-off limits about 98–99 % N1. | [E111] |
| Ground N1 keep-out zone | about 67–79.7 % N1: no stabilised ground running in this range | [E111] |
| Spool-up | Not published. CS 25.119 requires go-around thrust to be available 8 s after the levers start to move from flight idle [CS25]. Model about 5–7 s from approach idle to 95 % take-off thrust and about 8–10 s from ground idle (estimate). | [CS25] / estimate |
| Thrust reverser | Airframer-supplied (not part of the engine type design) [E111]. The Goodrich (now Collins) nacelle has a **translating sleeve with blocker doors**; FACC made the translating sleeves [AFR]. That implies a cascade-type reverser (inference). Maximum reverse is not to be used below 60 KCAS, and reverse is fully deselected below 40 KCAS [E111]. Both engines have reversers. | [E111], [AFR] |
| -84EP (later) | the same 374.5 kN take-off rating; ICAO BPR 8.76, take-off fuel flow 2.784 kg/s, idle 0.253 kg/s | [E111], [EEDB] UID 07P27RR153 |
| APU | Honeywell HGT1700 | [TCDS] 2.9 |

## 4. Performance

| Item | Value | Source / status |
| --- | --- | --- |
| VMO / MMO | **340 KCAS / M 0.89** | [WP] (Aviation Week); FCOM excerpts in [SCQ] and [CARDS]. It is widely consistent but not in a primary public document (the TCDS refers to the AFM). |
| Overspeed warning | VMO + 4 kt / MMO + 0.006 | [SCQ] (unofficial) |
| Design cruise Mach | **M 0.85** | [WP] |
| Maximum operating altitude | **43,100 ft** | [TCDS] 2.7 |
| Range (brochure, 283 t) | 8,300 nm (15,400 km) | [FF] |
| Final approach speed | **140 kt at MLW 207 t**, CONF FULL, ISA (approach category C) | [AC] 3-5-0 (documented) |
| Take-off field length, ISA, sea level (AC chart 3-3-0, read off) | about **2,800 m at 280 t**, 2,500 m at 268 t, 2,160 m at 250 t, 1,890 m at 230 t, 1,765 m at 210 t | [AC] (chart reading ±50 m) |
| Required landing field length, dry, sea level (AC chart 3-4-0, read off) | about **1,990 m at 207 t**, 1,970 m at 205 t, 1,620 m at 160 t, levelling to about 1,600 m below 158 t | [AC]. These are factored distances. The actual air plus ground distance ≈ 0.6 × that, i.e. about 1,190 m at 207 t (derived). |
| Wikipedia take-off / landing summary | 2,600 m / 2,000 m | [WP] |

**Flap and slat configurations.**
- Lever positions 0, 1, 2, 3 and FULL.
- Position 1 gives **CONF 1** (slats only) or **CONF 1+F** for take-off, through an automatic flap command [LUL].
- Positions 1–3 set the slats to the **sealed** extended position and FULL sets them **unsealed** [LUL].
- CONF 3 has the same flap position for take-off and landing. The slats differ: the "3+S" auto-command unseals them for approach and landing [LUL].
- The flaps stay retracted at lever 0 and 1 (CONF 1) and extend at 2, 3 and FULL [LUL].
- Pilots have a flapless (slats-only) holding setting, three take-off settings and one landing setting [STR].
- **Exact slat and flap angles are not in any public primary source.** Unverified forum values (A330-like) are slats about 18–27° and flaps about 10–37°. The ICAS paper gives the DND maximum as 25° [STR].
- Model suggestion (estimate, A330/A380-family-like):

| Configuration | Slats | Flaps |
| --- | --- | --- |
| CONF 1 | 18° (sealed) | 0° |
| 1+F | 18° | 10° |
| 2 | 22° | 15° |
| 3 | 22° (take-off) / 24° unsealed (landing) | 22° |
| FULL | 26° | 35° |

**VFE (unofficial; [CARDS], consistent across two independent card sets):**

| Configuration | VFE |
| --- | --- |
| CONF 1 | 255 kt |
| 1+F | 220 kt |
| 2 | 212 kt |
| 3 | 195 kt |
| FULL | 186 kt |

The automatic flap retraction in 1+F occurs at 210 kt [CARDS].

**VLE / VLO:** 250 kt / M 0.55 [CARDS]. A FCOM excerpt quoted by a search engine gives "VMO/MMO with L/G extended and doors closed: 255 kt / M 0.64". The sources conflict, so both are unverified.

**Stall and reference speeds (derived / estimate):**
- With Vapp = VLS + 5 kt, the documented 140 kt approach at 207 t gives VLS(FULL) ≈ 135 kt, so **VS1g(FULL) ≈ 110 kt at 207 t** (VLS = 1.23 VS1g). That implies CLmax(FULL) ≈ 2.3–2.4 on 442 m².
- Scale with √W, e.g. VS1g(FULL) ≈ 97 kt at 160 t.
- Clean VS1g ≈ 140 kt at 207 t, from CLmax ≈ 1.45 (estimate).
- CONF 1+F take-off at 268 t: VS1g ≈ 137 kt (CLmax ≈ 1.95), V2 ≈ 1.13 VSR ≈ 155 kt (estimate).
- The ICAS paper's design target was Vapp ≈ 145 kt [STR].

**Climb, cruise and fuel burn (estimates):**
- Initial climb is about 2,500–3,500 ft/min at typical weights, with about 20–25 min to FL350 at heavy weights.
- The usual Airbus climb schedule is 250 kt below FL100, then about 300 kt and M 0.85 (estimate).
- Cruise fuel burn for both engines is about **5.7–6.5 t/h**. A secondary source gives an average of 5.7 t/h (https://aviatorinsider.com/airplane-brands/airbus-a350/). A Breguet check at 230 t with L/D ≈ 19 and TSFC ≈ 0.054 kg/(N·h) gives about 6.4 t/h.
- Aerodynamic starting values for the flight model (estimates, to be tuned with `--fly-check`):

| Parameter | Estimate |
| --- | --- |
| CLα | about 4.5–5.3 per rad (low speed, with the fuselage) |
| CD0 (clean) | about 0.016–0.018 |
| Induced-drag factor k = 1/(π·A·e) | about 0.040–0.042 (A = 9.49, e ≈ 0.80–0.85) |
| L/D max | about 19–21 |

## 5. Handling: fly-by-wire normal law (summary for the simulator)

Most of the characteristics below are common to Airbus FBW aircraft. The A350 has a common type rating with the A330 [FF], [TCDS] V.2.c. The TCDS lists the related special conditions: B-04 (stability and low-energy awareness), **B-05 flight envelope protection**, **B-06 normal load factor limiting**, B-02 (motion of cockpit controls), D-07 (control surface position awareness) and D-20 (lateral trim by differential flap) [TCDS]. A350-specific numbers come from unofficial material unless stated.

- **Controls:** side-sticks with no mechanical feedback, and non-moving thrust levers in the autothrust detents.
- **Pitch:** a load-factor (C*-type) demand. Neutral stick holds 1 g corrected for pitch attitude, i.e. a constant flight-path angle.
- **Auto-trim:** the THS trims automatically, so the pilot never trims in pitch.
- **Flare mode:** near the ground, flare mode adds a gentle nose-down bias that the pilot must counter.
- **Load-factor limits:** +2.5 / −1.0 g clean and +2.0 / 0 g with slats or flaps out. These are the CS 25.337 minimum manoeuvring limits [CS25]; [SCQ] lists the same values as options.
- **Roll:** a roll-rate demand, with the bank held at neutral stick up to 33°. Beyond 33° the aircraft returns to 33° when the stick is released. The bank limit is **67°** (60° in high-lift configurations) [SCQ], and 45° in high-speed protection.
- **Pitch attitude limits:** typically +30° / −15° on Airbus FBW (A350 value unverified).
- **High-AoA protection:**
  - Above α-prot, the stick commands angle of attack instead of load factor, up to α-max at full back stick.
  - α-floor commands TOGA thrust.
  - The aircraft cannot be stalled in normal law.
- **High-speed protection:** above VMO/MMO the aircraft applies a nose-up demand and reduces the bank limit. The A350 also auto-extends the speedbrakes and engages autothrust at VMO + 10 kt [SCQ].
- **Yaw:** turn coordination and yaw damping are automatic. The rudder pedals command sideslip and yaw.
- **Lateral trim:** mostly automatic, including by differential flap. Engine-out compensation is largely automatic in normal law.
- **Degraded laws:** alternate law (load-factor demand without some protections) and direct law (stick to surface, manual pitch trim). These are not needed for a first implementation.
- **Feel for the simulator:** heavy and stable, with no pitch change from configuration or thrust. The thrust-line pitch moment is cancelled by the control law. Roll rate is modest (about 15°/s maximum), and the response to the control law is crisp.

## 6. Exterior realism notes

**Materials and construction** ([AC] 10-0-0, [FF], [CW], [ABTI]):
- **Fuselage:** CFRP monolithic skin. The forward and aft sections are each made of four large panels (crown, two sides and keel). The centre section adds two lateral wing-junction panels [CW]. Aluminium rivets were replaced by **titanium fasteners** [ABTI].
- **Visual result:** smooth skins with **longitudinal panel lap joints**, at about the window-belt top, the floor line and the keel. **Circumferential joints** lie at the section breaks (positions estimate: ahead of door 2, around the wing box and ahead of the tail cone). Small flush titanium fastener rows run along those joints and around the doors and windows. There are no dense aluminium rivet fields.
- **Nose:** the area round the cockpit is aluminium alloy, so a few more fastener rows show there. The radome is quartz/glass, with a visible joint ring at about d = 1.4 m.
- **Wing:** CFRP skins. The leading-edge slats and some trailing-edge parts are aluminium [AC] 10-0-0. Panel lines run spanwise along the spar lines and around the access panels. There are three flap-support fairings, flap and spoiler gaps, a curved one-piece winglet, and static dischargers on the trailing edges and winglet.
- **Nacelles and pylons:** an aluminium inlet lip (bare metal or painted), composite fan cowls, and a translating thrust-reverser sleeve with a visible circumferential break. The pylon is titanium [AC], [AFR].
- **Tail:** CFRP fin and tailplane, with some glass/quartz and aluminium edge parts [AC].

**Paint and finish:**
- **The black cockpit-window "mask"** is a painted feature that almost every operator keeps. It outlines all six windows as one continuous dark band, swept back at the sides. The game draws it from the window outlines (`src/shaders/plane.wgsl` `mask350`, crisp at any distance), not in the projected paint, whose 31 mm pixels left a stepped edge. Its outline is an estimate from photographs.
- Gear doors and the wheel wells are light grey.
- Leading edges on many A350s are bare or erosion-coated.

**Notable shapes to get right:**
- The blunt rounded nose with the low radome tip.
- The upswept tail cone with the APU exhaust at its tip.
- The deep belly fairing.
- The close-coupled nacelle: its lip is 21.97 m from the nose, ahead of the wing leading edge, which reaches the engine station at about d ≈ 27.7 m.
- The kinked inboard trailing edge.
- The strongly curved winglet.
- The tall, swept fin with its dorsal fillet.
- Large passenger windows at 0.63 m pitch.

**Livery:**
- The project's liveries must be **fictional**. Reuse the project's existing fictional airlines **Orivante** and **Kestralis** (`b747::ORIVANTE`, `b747::KESTRALIS`, already shared with the G650). Their schemes suit a widebody.
- An A350-specific house scheme (FICTIONAL): white fuselage, light-grey belly and wings, the black window mask, and a deep-teal fin with a coral abstract wave emblem. No titles, or the made-up title "ORIVANTE".
- Do not reproduce Airbus's own house livery or "XWB" demonstrator markings, and do not use any real carrier's colours or a real-format registration.
- If a registration is wanted, use something that is visibly not a valid registration and does not copy a real Airbus test registration such as F-WXWB.

## 7. Paste-ready source comment (style of `src/aircraft/g650/mod.rs`)

```
//! # Sources and figures
//!
//! - Airbus, A350 Aircraft Characteristics - Airport and Maintenance Planning,
//!   Rev. 16 (Feb 2026), https://mediaassets.airbus.com/pm_38_787_787482-4sir0n2x4f.pdf :
//!   length 66.80 m (65.26 m to the tail cone), span 64.75 m, fuselage 5.96 m
//!   wide x 6.09 m high, wheelbase 28.665 m (nose gear 4.63 m aft of the nose),
//!   main track 10.600 m, bogie 1.735 x 2.040 m, nose wheels 0.748 m apart,
//!   tailplane span 18.79 m, engines 10.50 m out, inlet lip 21.97 m aft of the
//!   nose; heights at MRW fwd CG: fuselage 2.40-8.50 m, fin tip 17.26 m,
//!   winglet top 9.45 m, nacelle bottom 0.76 m, door sills 5.04-5.28 m; doors at
//!   6.82 / 18.86 / 37.93 / 52.55 m; pilot eye 3.04 m aft of the nose, 0.53 m out;
//!   WV000: MTOW 268 t, MLW 205 t, MZFW 192 t; approach 140 kt at 207 t.
//! - EASA TCDS EASA.A.151 issue 33, https://www.easa.europa.eu/downloads/17736/en :
//!   Trent XWB-84; usable fuel 140,795 l / 110,523 kg (0.785 kg/l); max 43,100 ft;
//!   tyres nose 2 x 1050x395R16, main 8 x 1400x530R23; APU HGT1700; MTOW up to 283 t.
//! - EASA TCDS EASA.E.111 issue 20, https://www.easa.europa.eu/en/downloads/7635/en :
//!   374.5 kN (84,200 lbf) take-off, 317.6 kN max continuous; fan 3.00 m.
//! - ICAO engine emissions databank 32B, https://www.easa.europa.eu/en/downloads/131424/en ,
//!   UID 01P18RR124: BPR 9.01; fuel flow per engine 2.819 kg/s take-off,
//!   2.306 climb-out, 0.801 approach, 0.291 idle.
//! - Estimates (see docs/a350-airframe.md): MAC 9.1 m with its leading edge
//!   28.47 m aft of the nose (from the AC gear-load tables); wing area 442 m²,
//!   31.9 deg quarter-chord sweep (secondary); planform, tail, nacelle and
//!   cockpit-window outlines measured off the AC drawings; CG range, inertia,
//!   flap/slat angles, VFE, VLE and stall speeds.
```

## 8. Checks that could not be completed

These figures could not be verified from primary public sources. Treat them as estimates.

- **Slat and flap angles** per configuration. The FCOM is the only source and was not accessible.
- **VFE, VLE and VLO.** These come only from unofficial cards, and the VLE sources conflict.
- **VMO/MMO 340 / 0.89.** Every source agrees, but none is a primary document.
- **Wing area 442 m² and 31.9° sweep.** Secondary sources only. The planform trace supports both within 2–3 %.
- **MAC.** Derived from gear loads; no published value was found.
- **CG envelope.** Only the CG cases quoted in the AC are known; the AFM envelope is not public.
- **OEW and MWE.**
- **Twist, incidence and airfoil thickness.**
- **Horizontal and vertical tail areas.** Derived from AC dimensions.
- **Winglet cant and height above the wing plane.** Measured.
- **Nacelle outer diameter and length.** Measured. The fan diameter and bare-engine dimensions are documented.
- **Window size**, and whether the 1.26 m door figure is the clear opening or the skin cut-out.
- **Flat-rating temperature and spool-up times.**
- **Inertia.**
- **Cruise fuel burn.**
- **Gear strut lengths and pivot positions.**
- The **ULR (taller) winglet**, and whether later standard -900s have it.

## Key numbers

| Quantity | Value | Status |
| --- | --- | --- |
| Length overall / fuselage | 66.80 m / 65.26 m | documented [AC] |
| Span | 64.75 m | documented [AC] |
| Height (brochure / AC fin tip at MRW) | 17.05 m / 17.26 m | documented [FF]/[AC] |
| Fuselage width × height | 5.96 × 6.09 m | documented [AC] |
| Wing area / AR / ¼-chord sweep | 442 m² / 9.49 / 31.9° | secondary [WP] |
| MAC / LEMAC | 9.1 m / 28.47 m aft of the nose | derived |
| Wing chord at the side of the body | 13.47 m | documented [AC] |
| Dihedral | ≈ 5° | measured |
| Winglet top above the ground (MRW) | 9.45 m (ULR 9.95 m) | documented [AC] |
| Tailplane span / area / LE sweep | 18.79 m / ≈ 81.5 m² / 37° | documented / derived |
| Fin height / area / LE sweep | 9.42 m / ≈ 51 m² / 44° | documented / derived |
| Engine y / inlet lip d / centreline h | 10.50 m / 21.97 m / ≈ 2.75 m | documented / documented / derived |
| Fan diameter | 3.00 m | documented [E111] |
| Wheelbase / main track | 28.665 m / 10.600 m | documented [AC] |
| Nose gear d / main bogie d | 4.63 m / 33.295 m | documented / derived |
| Tyres nose / main | 2 × 1050×395R16 / 8 × 1400×530R23 | documented [TCDS] |
| Fuselage bottom / crown at MRW | 2.40 m / 8.50 m | documented [AC] |
| Nacelle ground clearance (MRW) | 0.76 m | documented [AC] |
| Pilot eye | d 3.04 m, y ±0.53 m, h ≈ 6.27 m | documented / derived |
| Doors 1–4 (d) | 6.82 / 18.86 / 37.93 / 52.55 m | documented [AC] |
| MTOW / MLW / MZFW (WV000) | 268 / 205 / 192 t | documented [AC] |
| MTOW (WV020, max) | 283 t | documented [TCDS] |
| OEW (typical) | ≈ 135–142 t | estimate |
| Usable fuel | 140,795 l = 110,523 kg | documented [TCDS] |
| CG range (MRW) | ≈ 23–38 % MAC | derived from [AC] |
| Thrust (TO / MCT) per engine | 374.5 kN / 317.6 kN | documented [E111] |
| BPR (ICAO) | 9.01 | documented [EEDB] |
| Fuel flow per engine idle / TO | 0.291 / 2.819 kg/s | documented [EEDB] |
| VMO / MMO | 340 kt / M 0.89 | consistent secondary |
| Cruise Mach | 0.85 | secondary [WP] |
| Max altitude | 43,100 ft | documented [TCDS] |
| Vapp at MLW 207 t | 140 kt | documented [AC] |
| VS1g FULL at 207 t | ≈ 110 kt | derived |
| VFE 1 / 1+F / 2 / 3 / FULL | 255 / 220 / 212 / 195 / 186 kt | unofficial |
| VLE / VLO | 250 kt / M 0.55 | unofficial |
| TOFL ISA SL at 268 t / 280 t | ≈ 2,500 / 2,800 m | chart reading [AC] |
| Landing field length (dry, factored) at 207 t | ≈ 1,990 m | chart reading [AC] |
| Range (283 t) | 8,300 nm | documented [FF] |
| Inertia pitch / yaw / roll (≈ 215 t) | ≈ 3.0 / 4.5 / 1.7 × 10⁷ kg m² | estimate |
| Cruise fuel burn (both engines) | ≈ 5.7–6.5 t/h | estimate |

## Fictional liveries

Borealis, Caldera, Pelagic, Sunbird and Glacier each have their own wordmark, registration, tail emblem and fuselage paint. The original Orivante scheme remains available. The Blender mesh carries an **Airline paint** UV map with separate islands for port and starboard titles, the fin and rudder, the engine cowls, and upper and lower wing surfaces. The game reads those coordinates from the exported mesh. Orivante uses projected views instead: the top, bottom and both sides, plus each side again seeing only the body and the wing and tailplane roots within `a350.py` `body_x` of the centreline. The shader (`a350_body_x`) takes those two pictures for surfaces that near, so the root fillets and the skin behind them do not take the paint of the outer wing, nacelles or outer tailplane that stand in front of them in the full side view.

The layouts and ImageGen source artwork are in `assets/blender/a350_art/`. Run `python3 assets/blender/a350_art/bake.py` to rebuild the five 4096 × 4096 atlases. The bake uses Pillow, NumPy, SciPy and the Liberation fonts. To render a picker image, pass the output PNG and its atlas to `assets/blender/a350_still.py`.
