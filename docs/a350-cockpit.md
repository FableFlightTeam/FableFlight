# Airbus A350-900 flight deck: reference for the cockpit and display builders

**Variant:** A350-941 with Rolls-Royce Trent XWB-84, standard two-crew forward-fit flight deck. This document is for the people building `src/aircraft/a350/` (the deck geometry, clickable controls and labels) and its display shader. Every claim has a source next to it. Anything read from a photograph says which photograph it came from. Anything derived or estimated is marked **(est.)** with the reasoning. Nothing here was measured in a real aircraft.

## 0. Sources used

Each source has a short key, used in square brackets throughout this document.

| Key | Source | What it gives |
| --- | --- | --- |
| **[AC]** | Airbus, *A350 Aircraft Characteristics – Airport and Maintenance Planning*, rev. 17, 1 Jul 2026, https://mediaassets.airbus.com/pm_38_916_916746-gxtwm2qvq4.pdf?fileName=a350-aircraft-characteristics-airport-and-maintenance-planning.pdf | Official. §4-4-0 *Visibility from Cockpit in Static Position* (PDF pp. 255–256): pilot eye 0.53 m from the centreline, 3.04 m aft of the nose tip, 20° down over the nose, 27° up; at 90° to the side, 32° up and 15° down. §2-3-0 ground clearances (PDF pp. 56–57). §2-8-0 and §10-0-0: the cockpit emergency exit is a roof escape hatch with a rope (PDF pp. 130, 536). |
| **[FAA]** | N. Sarter, *Information Management on the Flight Deck of Highly Automated Aircraft*, FAA/Univ. of Michigan, Aug 2024, https://rosap.ntl.bts.gov/view/dot/77507/dot_77507_DS1.pdf, §3 "A320 vs. A350", pp. 35–61 | A350 main panel, glareshield, pedestal, overhead, PFD, ND/VD, ECAM, ECP, ISIS/SFD, OIS and KCCU descriptions. The authors had no FCOM and say so. Their figures are Airbus 2011 images. |
| **[BRF]** | Airbus, *A350-900 Flight Deck and Systems Briefing for Pilots* (flight controls chapter), copy on SlideShare: https://www.slideshare.net/slideshow/a350-flight-controls-systems-in-pdf-format/271089486 | The list of flight-deck controls: sidesticks, rudder pedals, rudder trim selector, pitch trim switch and speed brake lever. "Pitch trim switch which replaces the trim wheels … only active on ground or in direct law." |
| **[LEE]** | Leeham News, "Airbus A350 cockpit compared to A320/A330", 1 Jun 2015, https://leehamnews.com/2015/06/01/airbus-a350-cockpit-compared-to-a320a330/ | Six identical displays with OIS on the two outer ones. Flaps and trim at the bottom of the PFD. THR shown in percent. The mailbox. Two KCCUs. Stowable OIS keyboards. A reader's comment adds that the keyboards stow below the MIP. |
| **[AF1]** | Aerofly FS, *A350 & A380 Quickstart Guide*, https://www.aerofly.com/aircraft-tutorials/a350/ | Cold-and-dark start sequence and switch names. **Simulator documentation, used only as a cross-check.** |
| **[AF2]** | Aerofly FS, *Airbus A350 Flightdeck Introduction*, https://www.aerofly.com/aircraft-tutorials/a350_flightdeck/ | EFIS CP knob positions, baro push/pull, the A/BRK pushbutton, RWY COND knob, EMER DES, CAPT/F/O OIS ON CENTER. Simulator documentation, cross-check only. |
| **[KP]** | K. Petitt (A350 airline pilot), "A350 thrust levers", Nov 2020, https://karlenepetitt.blogspot.com/2020/11/a350-thrust-levers.html | Thrust lever detents. Red A/THR disconnect pushbutton on the side of each lever. |
| **[AB-MX]** | Airbus, "Save up to 25% maintenance costs with the A350", Oct 2024, https://www.aircraft.airbus.com/en/newsroom/case-study/2024-10-save-up-to-25-maintenance-costs-with-the-a350 | "2-circuit, 5,000 psi hydraulic system". EHA and EBHA actuators. |
| **[BTV-F]** | iniBuilds forum, BTV how-to: https://forum.inibuilds.com/topic/24995-how-to-brake-to-vacate-btv-setup-operation/ ; AVSIM thread: https://www.avsim.com/forums/topic/641056-auto-brake-selector-for-pmdg-with-tca-struggle-help/ | The A350 has an A/BRK pushbutton and a runway-condition knob above the gear lever, with no A380-style mode rotary. Forum posts, low weight, but they agree with photo P1. |
| **[SF]** | Simple Flying, "Why do aircraft have a hatch above the cockpit?", https://simpleflying.com/aircraft-cockpit-hatch/ | The A350 uses a ceiling hatch rather than opening side windows (secondary source). [AC] confirms this. |
| **[B612]** | B612 font, https://github.com/polarsys/b612 | Open font from Airbus's cockpit-display typography research (Airbus, ENAC, Intactile, 2010–2017). The closest free match for Airbus display text. It is not confirmed to be the font in production A350 DUs. |
| **[THL]** | Thales, "Thales technologies on board the A350 XWB", https://www.thalesgroup.com/en/worldwide/thales-technologies-onboard-a350-xwb | Six 15-inch displays and the KCCU, both Thales. Known only from a search summary; the page did not render when fetched. |

Photographs (Wikimedia Commons). These were downloaded and examined at full resolution. Every photo-derived statement below names the photo by its key.

| Key | Commons file | Notes |
| --- | --- | --- |
| **P1** | `File:Airbus A-350 XWB F-WWYB cockpit view.jpg` (J. C. Medau, 7 Aug 2014, 2048×1365), https://commons.wikimedia.org/wiki/File:Airbus_A-350_XWB_F-WWYB_cockpit_view.jpg | **The main reference.** Real aircraft, MSN 002, photographed from behind the captain's seat. It shows the glareshield labels, centre panel, pedestal, captain's console with sidestick and tiller, and the lateral panel. |
| **P2** | `File:A350-900 full flight simulator cockpit VHHH.jpg` (I. Kousa, 26 Apr 2024, 1600×1203), https://commons.wikimedia.org/wiki/File:A350-900_full_flight_simulator_cockpit_VHHH.jpg | Finnair full-flight simulator, a certified replica. Symmetric view from the centreline: the whole overhead, all six DUs, the whole pedestal, seats. |
| **P3** | `File:Airbus A350 demonstration at Tehran Mehrabad Airport (7).jpg` and `(12).jpg` (M. Akhlaghi, 2016, F-WWCF, 800×532) | Real aircraft. Pilots' hands on the tillers. The F/O's OIS keyboard pulled out. Overhead mimic lines lit green. |
| **P4** | `File:На пороге совершенства.jpg` (MAKS 2015, 1920×1434) | Real aircraft. Captain's console: sidestick, cup holders, lateral panel, MFD pages on the OIS DU. |
| **P5** | `File:Singapore Airshow 2014 (12750019133).jpg` | A350 cockpit (display mock-up at the show). Seats and side view. |
| **P6** | `File:The nose of an Airbus A350 XWB (-1000 variant).jpg` (1920×1280) | Head-on: the six windows, the black mask, the wipers, the roof hatch outline. The -1000 nose and windows are the same as the -900's. |

Airbus-family commonality (A320, A330, A380) is used **only** where no A350 source exists, and is labelled **(commonality)**.

---

## 1. Overall layout and dimensions

### 1.1 What is documented

| Item | Value | Source |
| --- | --- | --- |
| Lateral offset of each pilot's design eye from the aircraft centreline | **0.53 m** (captain left, F/O right, symmetric) | [AC] Fig. 4-4-0-991-001 |
| Design eye aft of the nose tip | **3.04 m** | [AC] same figure |
| Nose tip to nose-gear axle | 4.63 m | [AC] same figure |
| Over-nose vision, straight ahead | **20° down**, 27° up (vertical plane through the eye) | [AC] |
| Ground blind zone ahead of the nose tip | 14.20 m | [AC] |
| Vision with the head turned 90° to the side | **32° up, 15° down** | [AC] Fig. 4-4-0-991-002 note |
| Horizontal field of view | 120° aft with the head turned (105.5° also shown) | [AC] |
| Eye-reference indicator | "Pilot eye position when pilot's eyes are in line with the red and white balls" (balls on the windshield centre post) | [AC] note |
| Door 1 sill (cabin floor) above ground | 5.04–5.36 m depending on weight and CG; 6.36 m on jacks with fuselage datum line (FDL) at 6.5 m | [AC] §2-3-0 table, item D1 |
| "CP1" (cockpit window lower edge, from the drawing) above ground | 5.82 m (MRW, fwd CG) to 6.18 m (light, aft CG) | [AC] §2-3-0 |
| Cockpit volume | 8.23 m³ | [AC] §2-1-0 |
| Cockpit emergency exit | Ceiling **escape hatch** that opens into the cockpit (push the handle, turn it CCW, push the hatch). An escape rope is stowed next to it. | [AC] §10-0-0, §2-8-0 |

### 1.2 Derived and estimated geometry (relative to the captain's design eye point, DEP)

Conventions are those of the game body frame. **x** is lateral from the aircraft centreline (captain negative). **Δy** is height relative to the eye (up positive). **fwd** is the distance ahead of the eye (fwd = −Δz). The F/O mirrors the captain.

- **Eye height above the cockpit floor: 1.20 m (est.).** Two estimates agree. (a) [AC] puts the far end of the 20° over-nose ray 17.24 m ahead of the eye (14.20 + 3.04), so the eye is about 17.24 × tan 20° ≈ 6.27 m above the ground. Door 1 sill (cabin floor) is 5.04–5.13 m at MRW, and the cockpit floor is assumed level with the cabin floor, giving about 1.15–1.23 m. (b) A seated design eye is typically about 0.45 m H-point height plus about 0.76 m seated eye height, about 1.21 m.
- **Lateral and vertical window limits at the side:** the side lining is about 0.52 m outboard of the eye at eye height (est.; cockpit interior half-width about 1.05 m). The 32°/15° figures from [AC] then put the lateral-window opening at about **+0.33 m above to −0.14 m below the eye** abeam the pilot.
- **Forward windshield:** the lower edge must sit below the 20° ray, at about −0.30 m 0.85 m ahead. The upper edge is at +27°, about +0.45 m about 0.9 m ahead (est.).
- **Display sizes:** [THL] gives six identical 15-inch displays. [FAA] says "six 12" x 8" DUs", which is a 3:2 landscape active area: 15 in diagonal → **0.317 × 0.211 m active area** (est.). Measured in P2, the screens are 1.55–1.6:1, which agrees. The case with bezel is about **0.34 × 0.25 m** (est., bezel about 12 mm, slightly deeper at the bottom for the softkey labels). All horizontal positions below are scaled from P1 and P2 using this screen width.

| Element | x (m) | Δy (m) | fwd (m) | Notes |
| --- | --- | --- | --- | --- |
| Captain's DEP | −0.53 | 0 | 0 | [AC] |
| Seat centreline | −0.53 | — | — | Seat aligned with the eye (P2: seats symmetric about the DUs). Seat pan about −0.75 Δy (0.45 m above floor), backrest face about 0.20 m aft of the eye (est.). |
| Cockpit floor | — | −1.20 | — | est., see above |
| Glareshield top (aft lip) | ±0.95 span | −0.22 | 0.62 | Must clear the 20° ray (−0.23 at 0.62 m). Coaming depth about 0.30 m, running forward to the windshield (est.). |
| FCU + 2 EFIS CP face | −0.36 … +0.36 | −0.24 … −0.33 | 0.66 | FCU about 0.32 m wide, each EFIS CP about 0.20 m (P1 scaled; est.). Face nearly vertical, tilted about 10° back. |
| Lateral glareshield panels | ±0.36 … ±0.95 | −0.24 … −0.33 | 0.66 → 0.60 | Follow the coaming outboard. P1 shows them stepping slightly aft at the outer ends. |
| Main instrument panel, upper DU row, screen centres | ECAM 0; inner DUs ±0.405; outer DUs about ±0.74 | −0.46 | 0.78 | Panel tilted about 15° back from vertical (est.). Screen top −0.35, bottom −0.57. |
| Captain's PFD (outboard half of the inner DU) centre | −0.485 | −0.46 | 0.78 | Inner DU screen from x = −0.247 to −0.564. The pilot's eye sits about 4 cm outboard of the PFD centre. |
| Captain's ND (inboard half) centre | −0.326 | −0.46 | 0.78 | |
| Outer DU (OIS) | −0.575 … −0.90 | −0.46 | 0.78 → 0.67 | **Angled inboard by about 20°** ([FAA]: "lateral screens are angled inward"; P2) (est.). |
| Captain's lateral panel (MAP LT and so on) | −0.90 … −0.97 | −0.40 … −0.60 | 0.65 | P1, outboard of the OIS DU. |
| Centre strips beside the ECAM | ±0.175 … ±0.235 | −0.36 … −0.60 | 0.78 | Left: LIMIT SPD placard, AIR DATA, FMS. Right: BRK FAN, ANTI SKID, RWY COND, A/BRK, then the gear lever. |
| Gear lever knob (DOWN) | +0.205 | −0.58 | 0.74 | P1: right strip, lower half, below A/BRK. |
| Lower centre DU (MFD), screen centre | 0 | −0.69 | 0.68 | Directly under the ECAM DU (about 3 cm gap). **Tilted about 40° back** (P2 foreshortening; est.). |
| SFD (ISIS) | −0.25 | −0.66 | 0.67 | Left of the MFD DU ([FAA]; P1, P2). About 3-inch square screen (est.). |
| SND (optional) / blank | +0.25 | −0.66 | 0.67 | Fitted in P2 (Finnair FFS), blank in P1 (F-WWYB). |
| Pedestal top at the front (KCCU) | −0.30 … +0.30 | −0.72 | 0.55 | Pedestal about **0.60 m wide** (est.: two KCCUs about 0.21 m each plus the thrust quadrant about 0.17 m, P2). Front top about 0.48 m above the floor, level with the seat cushions in P2. |
| Pedestal aft end | ±0.30 | −0.78 | −0.05 | Runs back to about level with the eye (P2: handset cradle level with the seat cushions). Overall length about 1.0 m (est.). |
| Thrust levers (2) | ±0.04 | −0.62 (knob at IDLE) | 0.52 | Front centre of the pedestal ([FAA]: "relocated to the front"). Lever about 0.17 m, arc about 45° (est.). |
| Side console top | −0.80 … −1.08 | −0.53 | +0.55 … −0.40 | About 0.30 m wide, about 0.67 m above the floor (est., P1/P4). |
| Sidestick grip top | −0.93 | −0.47 | 0.38 | Front of the side console. Grip about 0.13 m tall on a stepped rubber boot (P1). est. |
| Tiller (handle) | −0.98 | −0.50 | 0.18 | Aft of and slightly outboard of the sidestick (P1, P3). est. |
| Rudder pedals (pad centres) | −0.53 ± 0.12 | −1.00 | 0.98 | est. "FULL TO ADJUST PEDALS" adjustment handle under the MIP, inboard (P1). |
| Overhead panel, forward edge | ±0.50 | +0.40 | 0.62 | About 1.0 m wide: three columns of about 0.30 m (P2). Forward part sloped about 40° (est.). |
| Overhead panel, aft edge | ±0.50 | +0.62 | −0.35 | Nearly horizontal at the back (est.). The aft centre panel is the maintenance panel ([FAA]). The escape hatch is in the ceiling aft of it ([AC]). |
| Cockpit floor width at the seats | 2.4–2.6 m total | — | — | est. **Fit to the exterior loft at the eye station** rather than trusting this number. |

**How these were derived:** the horizontal spacing comes from P2, the symmetric centreline view. Inner-DU screen width (168 px) equals 0.317 m, so 1.89 mm/px at panel depth. The ECAM-to-inner-DU pitch is 211 px, or 0.40 m. The strip between them is about 62 mm. The depths (fwd) come from Airbus DEP practice: the PFD sits about 30° below the horizontal line of sight. They also have to respect the [AC] 20° over-nose limit and fit the stacked heights: FCU 0.09 m, upper DU 0.25 m, lower DU 0.25 m × cos 40°. Treat every depth to ±0.07 m.

### 1.3 Windows and the "mask" (P6, [AC])

- **Six windows:** two windshields, two lateral windows and two aft lateral windows. [AC] Fig. 4-4-0-991-002 names them CAPTAIN WINDSHIELD, CAPTAIN LATERAL WINDOW, CAPTAIN AFT WINDOW and the F/O equivalents.
- **Windshields:** two large near-rectangular panes with rounded corners. They are separated by a narrow centre post, about 0.10–0.15 m wide including frames (P6, est.), which carries the eye-reference balls ([AC]). Each pane is about 0.90 m wide × 0.65 m along the slope (est. from P6, sized so that the 0.53 m eye sits near the middle of its pane). Two wipers park vertically at the bottom of the centre post (P6).
- **Lateral and aft lateral windows:** narrow, tall and curved, leaning aft. The aft window is narrower than the lateral (P6).
- **Mask:** all six windows sit in one continuous black-painted surround. The top edge rises in a shallow peak over the centre post and sweeps down and aft past the aft windows. The lower edge dips under the windshields and curves up under the side windows (P6). Window frames have visible fastener rows (P6).
- **Openable?** The side windows **do not open**. The cockpit emergency exit is the ceiling escape hatch with a rope ([AC] §2-8-0 and §10-0-0; [SF]). This differs from the A320 and A330, which use sliding windows. Note that [AC] Fig. 4-4-0-991-002 still says "sliding window frame" in its example text. This looks like legacy wording. Model the lateral window as fixed and do not add a crank.

### 1.4 Plan view (schematic, not to scale)

```
                    ____________ windshield L | windshield R ____________
       lateral  /                                                        \ lateral
   aft lat  /   [CAPT lat glare][EFIS CP 1][  FCU  ][EFIS CP 2][F/O lat glare]  \ aft lat
           |  [lat pnl][ OUTER DU ][ INNER DU  ]|s|[ ECAM DU ]|s|[ INNER DU ][ OUTER DU ][lat pnl]
           |           (OIS)     (PFD | ND)      | (ED/SD|MBX/WD) |  (ND | PFD)  (OIS)
           |                               [SFD][  MFD DU (MFD1|MFD2) ][SND]
           |   side console              ________________________          side console
           |   [stick][tiller]          | KCCU1 |THR LVR| KCCU2  |        [tiller][stick]
           |   [cup holders]            | RMP1 | ENG START | RMP2 |        [cup holders]
           |                            |      |   + ECP   |      |
           |    CAPT SEAT               |SPD BRK| TCAS/SURV|FLAPS |          F/O SEAT
           |                            |PARK BRK, L/G GRVTY, CKPT LT,|
           |                            |RUD TRIM, PITCH TRIM | RMP3  |
           |                            |______ handset _______________|
```

---

## 2. Main instrument panel

### 2.1 The six display units

All six are **identical, landscape, 15-inch** ([THL], [LEE]). Five sit in the main panel and one on the centre tilt panel. With split screens they "effectively support 10 separate displays" ([FAA] p. 37).

| DU | Normal content | Source |
| --- | --- | --- |
| Captain outer | **OIS** (Onboard Information System, the EFB: charts, performance, documents), driven by the captain's OIS laptop. It can also show MFD pages (P4 shows FMS PERF and SURV CONTROLS side by side). | [FAA] p. 36, 54; [LEE]; P1, P4 |
| Captain inner | **PFD on the outboard (left) half, ND on the inboard (right) half**, split side by side. The ND has a **VD** (vertical display) across its lower part. The **TAXI** pushbutton on the EFIS CP replaces the PFD half with ETACS camera views. | [FAA] p. 42, 46–47; P1 (ETACS on the PFD half), P2 |
| Centre upper | **ECAM**. Left half: **ED** (engine display) at the top, **SD** (system display) in the middle, **permanent data** strip at the bottom. Right half: **mailbox** (ATC datalink) at the top, **WD** (warning display) below. | [FAA] pp. 50–52; P1 (DOOR page and WD memos visible) |
| F/O inner | **ND on the inboard (left) half, PFD on the outboard (right) half** (mirror of the captain's). | P2 |
| F/O outer | F/O **OIS** | [FAA]; P2 |
| Centre lower (pedestal tilt panel) | **MFD**, split: **captain's MFD left, F/O's MFD right** (FMS pages; replaces the MCDU). Can also take an OIS ("CAPT OIS ON CENTER" / "F/O OIS ON CENTER" pushbuttons). | [FAA] p. 37, 50; [AF2]; P1 (FMS 1 / FMS 2 tabs), P2 |

Notes:
- **Reconfiguration:** content moves to other DUs on failure or crew selection ([LEE]; [FAA] Figs. 49–54). The OIS-on-centre pushbuttons sit under the SFD (captain) and under the SND or blank panel (F/O) (P1: "F/O OIS ON CENTER" and a second pushbutton, possibly "DISPLAY CYCLE", label unclear).
- **Touchscreens:** on aircraft delivered from Dec 2019, the two outer DUs and the lower centre DU can be touch-capable. The PFD/ND and ECAM DUs are not (AIN, 20 Dec 2019; known from a search summary only). Not needed for the sim.
- **No analogue clock.** Clock functions are on the MFD *FMS Position/Time* page, and UTC and flight time appear in the ECAM permanent data strip ([FAA] p. 38; P1 shows "FLT 00:00" and "14:17:40").
- **Standby:** a single **ISIS SFD** (Standby Flight Display) on the left of the lower centre DU. An optional **SND** (Standby Navigation Display) goes on the right ([FAA] p. 54). Two small square pushbuttons sit below the SFD, and a knob sits on its lower-right corner (P1). The standby magnetic compass stays on the windshield centre post ([FAA] p. 54) (exact mounting not seen; **commonality**).

### 2.2 Centre panel strips (P1, read at 5× zoom)

- **Left strip** (between the captain's inner DU and the ECAM), top to bottom:
  - **"LIMIT SPD (CAS KT)"** placard: VLO–VLE "NORM & GRAVITY", VFE for 1, 1+F, 2, 3 and FULL. The figures are unreadable.
  - **"AIR DATA"** rotary: CAPT ON BKUP – AUTO – F/O ON BKUP.
  - **"FMS"** rotary: BOTH ON 1 – NORM – BOTH ON 2. The left and right order is not certain from P1.
- **Right strip**, top to bottom:
  - **"BRK FAN"** pushbutton (square).
  - **"ANTI SKID"** toggle (up = on, down = **OFF**).
  - Knob labelled **"RWY COND"** on its left and **"BRAKING ACTION"** on its right, a light-grey round knob. [AF2] calls it the "runway condition step knob", default WET with DRY available.
  - **"A/BRK"** square pushbutton. It arms autobrake/BTV. On the ground it arms RTO ([AF2], [BTV-F]). Mode and level are shown on the PFD FMA ([FAA] p. 38: "autobrake selector switch changed to send indications to the FMA"). **There is no A380-style autobrake mode rotary on the A350.**
  - **Landing gear lever** in a lever gate with **UP** and **DOWN** arrows printed beside the slot. The lever has a dark handle and moves vertically (P1).
- **There is no gear position indicator panel and no brake triple gauge.** Gear position, brake temperatures and brake pressure are on the ECAM WHEEL page ([FAA] p. 38).

### 2.3 Lateral panels (P1 captain; F/O mirrored per P2)

Outboard of each OIS DU, top to bottom:
- **"MAP LT"** knob (OFF–BRT).
- **"CONSOLE LT"** knob (OFF–BRT).
- **"PEDALS LT"** toggle (ON/OFF).
- To the right of these, a group boxed **"OIS"** with a toggle (upper label **"AVNCS"**, lower label probably "EFB"; unclear) and a **"VIEW OPPOSITE"** square pushbutton.

Under the side window, forward of the sidestick, is a small panel with two knobs (P1: labels look like "LAT VENT / DEFOG" and "FOOT VENT", OFF–MAX; partly unreadable). A **loudspeaker grille** is on the console front face, inboard of the sidestick (P1, P4).

---

## 3. Glareshield (P1, read at 4–5× zoom; [FAA] p. 38)

From the captain's outboard end to the centre (the F/O side mirrors it):

1. **Captain's lateral glareshield panel:** a round pushbutton with small legend (looks like "PTT"; unclear) and an indicator light, a **"LOUDSPEAKER"** knob (OFF … MAX), and two square pushbuttons (functions unread; [FAA] lists an "indicator for datalink messages from ATC" as new on the A350 glareshield, so one of them is probably the ATC MSG light).
2. A **blank or HUD panel**: plain in P1. [FAA] says a HUD control panel goes here when the HUD option is fitted.
3. **"CHRONO"** round pushbutton.
4. **"SIDESTICK PRIORITY"** square light (red arrow / green CAPT-F/O legends on real Airbus types; **commonality**).
5. Two stacked square switchlights at the inboard end of the lateral panel: **MASTER WARN** (top, red) and **MASTER CAUT** (bottom, amber). The positions follow [FAA] ("outboard sections … warnings, cautions, sidestick priority and autoland"). The legends are not readable in P1. An autoland light is listed by [FAA] but not identified in P1.
6. **EFIS control panel (EFIS CP)**, captain:
   - Top-left: a small **"TAXI"** pushbutton, green-lit in P1 (ETACS on the PFD, [FAA] p. 46).
   - **Baro window** showing "Std". Baro knob under it. **Push = STD, pull = QNH** (the reverse of the A320, [AF2]).
   - **Overlay pushbutton matrix:** a row of five "⌄" pushbuttons above a two-line legend window, and a row of five "⌃" pushbuttons below it. Upper legends: **CSTR, WPT, VORD, NDB, ARPT**. Lower legends: **(VOR/ADF 1 needle symbol), WX, TERR, TRAF, (VOR/ADF 2 needle symbol)**. A selected item lights a **green bar** in its pushbutton (P1 shows two lit). [FAA] p. 48 describes ten overlays with the pushbuttons next to their legends.
   - **ND mode knob** (knurled, skirted). Positions read anticlockwise to clockwise: **LS, VOR, NAV, ARC, PLAN**. The selected position is shown by a **green LED** beside the label, not a pointer ([FAA] p. 49). [AF2] lists NAV, ARC, PLAN, ILS and VOR.
   - **ND range knob:** **ZOOM, 10, 20, 40, 80, 160, 320, 640** NM, with a green LED at the selection. 640 NM is the maximum ([FAA]). ZOOM is the airport map.
   - Bottom-left pushbuttons: **"LS"** and **"VV"** (velocity vector).
7. **FCU (AFS control panel)**, left to right:
   - **SPD/HDG block:** small round toggle pushbuttons labelled **"SPD ○ MACH"** and **"TRUE ○ MAG"**. One LCD window shows **SPD** "100 KT" and **HDG** "000°". **SPD knob** (plain skirt) and **HDG knob** (with a serrated, star-shaped bezel ring). **"LOC"** square pushbutton under the HDG knob.
   - **Centre block:** round toggle **"HDG V/S ○ TRK FPA"**, **"FD"** square pushbutton, **"AP1"** and **"AP2"** side by side, **"A/THR"** below them.
   - **ALT/VS block:** round **"METRIC"** pushbutton. One LCD window shows **ALT** "49000" and **V/S** "+00oo" (dashes or "oo" when idle). **ALT knob** with an outer **100 / 1000** increment ring. **V/S knob** marked **UP** / **DN**. **"ALT"** pushbutton under the ALT knob and **"APPR"** under the V/S knob.
   - **No EXPED pushbutton is visible** on F-WWYB (P1), unlike the A320 and A380. Do not add one unless another source shows it.
   - The knobs are light grey (aluminium-look) cylinders. The windows are black LCDs with white segment digits and small white labels above the values (P1).
8. **F/O EFIS CP:** mirror image (baro window on the right, LS/VV pushbuttons bottom-right).

Note: [FAA] p. 48 says "VV … (in the center of the FCU)". P1 clearly shows VV on each EFIS CP next to LS, and **FD** on the FCU centre. Follow the photo.

---

## 4. Pedestal

Front to back (P1, P2; [FAA] pp. 39–40; [AF2]):

1. **Thrust levers (2)**, front centre, black handles side by side ([FAA]: "relocated to the front of the panel").
   - Detents: **TOGA, FLX MCT, CL, IDLE** ([KP]), then reverse aft of idle: REV IDLE and MAX REV (**commonality** with the A330 and A380; no A350-specific source was found for the reverse latch geometry).
   - A **red A/THR instinctive-disconnect pushbutton** is on the outboard side of each lever ([KP]; [AF2]).
   - Pulling to the idle stop with A/THR engaged disconnects A/THR ([KP]).
2. **KCCU 1 (left) and KCCU 2 (right)**, flanking the thrust levers ([FAA] p. 39, 55; P1, P2). Each has:
   - A full **QWERTY keyboard** with numeric keys and a top row of function keys. These include **MAILBOX, MFD, ND, OIS** ([FAA] p. 55) and FMS page keys carried over from the MCDU.
   - A **trackball with scroll wheel and click (validation) button** under a large grey **palm-rest dome** on the outboard-aft corner (P2: domes clearly visible).
   - The KCCU controls the MFD, ND, mailbox and OIS ([FAA]).
3. **RMP 1 (left) and RMP 2 (right)**, behind the KCCUs. Each has a small LCD showing "121.700 VHF1 / 121.500 VHF2 / DATA VHF3" (P1), line keys either side, a keypad, and knobs (volume) below ([FAA]: "digitized … own small display screens").
4. **Centre: "ENG START" panel and the ECAM control panel (ECP)**, between the RMPs (P1):
   - **ENG MASTER 1 and 2:** lift-and-move toggle levers with square light-grey caps marked "1" and "2". Engine 1 is on the left (upper) side and engine 2 on the right (lower). Positions are **ON** (forward) and **OFF** (aft) (labels read ON / OFF; **commonality** for the lift-to-unlock action).
   - **Engine mode selector** in the middle, a light-grey bar-knob. Positions **CRANK – NORM – IGN START** ([AF1] calls it the "ENG START selector … IGN START … NORM"; P1 shows the "CRANK" label left of the knob).
   - Lights next to the masters for FIRE and FAULT (**commonality**; not resolved in P1).
   - **ECP** below: rows of square page pushbuttons, two **"✓" check pushbuttons**, two **scroll wheels** (oval recesses), the **SD page selector knob** and the **VIDEO knob**, and a red-legend pushbutton (function unread). [FAA] p. 53 lists the scroll wheel and check pushbutton for the WD, the SD rotary selector, separate AC and DC ELEC pages, a C/B page, DEFRD, RCL ALL, RCL LAST, MORE, VIDEO and STS, plus CLR ([AF2]) and T.O CONFIG ([AF2]).
5. **"SPEED BRAKE" lever** (left), black T-handle in a slot. Scale on the panel: **RET** (top), **1/2**, **FULL** (bottom); pull the lever up at RET to **ARM** the ground spoilers. Position names are from low-weight sources (flashcards); the 1/2 and FULL marks are visible but unreadable in P1. The cyan triangle on the PFD S/F display shows ground spoilers armed ([AF1]). **EMER DES** pushbutton next to the speed brake lever ([AF2]).
6. **TCAS / surveillance panel** (centre, between the levers), labelled **"TCAS"** in P1. Six light-grey knobs (three each side) and green-lit pushbuttons. [FAA] p. 40: it controls radar, TCAS and TAWS. Transponder and TCAS modes are set on the **MFD SURV page** (P4 shows "SURV – CONTROLS / STATUS & SWITCHING").
7. **"FLAPS" lever** (right), with a broad wing-shaped handle and a gated slot. Positions **0, 1, 2, 3, FULL**. Selecting 1 on the ground gives **1+F** (shown on the PFD, [AF1]; the LIMIT SPD placard lists 1, 1+F, 2, 3, FULL, P1).
8. Aft-left panel (P1):
   - **"PARK BRK"** handle labelled **"PULL & TURN"**: a dark rotary T-handle, turned clockwise to set (direction is **commonality**).
   - **"L/G GRVTY EXTN"** switch under a **yellow/black striped guard**.
   - **"CKPT LT"** knobs (four light-grey rheostats: flood and integral lighting).
   - The **rudder trim** knob (large light-grey bar knob) with a **"RESET"** pushbutton ([BRF]: rudder trim selector and control panel).
   - An amber-lit item at the bottom, probably the **cockpit door** control (label partly read as "CKPT DOOR"; uncertain).
   - A round decorative badge on F-WWYB (an XWB globe logo).
9. **Pitch trim switch**: rocker switches **aft of the flaps lever** ([FAA] p. 40). [BRF]: it "replaces the trim wheels" and is "only active on ground or in direct law". **The A350 has no pitch trim wheels**: in normal and alternate law the trim is automatic. In P1, two red-capped guarded switches aft and right of the flaps lever are probably this (unverified).
10. **RMP 3** (aft right, spare; [FAA]; P2).
11. A blank area with four pushbuttons on the aft left (function unknown; possibly the printer or the third audio panel).
12. **Hand microphone** in a cradle across the aft end, with a coiled cord (P2).

**ATC transponder:** there is no separate ATC/TCAS box. The transponder code is set on the MFD SURV page via the KCCU ([FAA]; P4). **Weather radar:** controlled from the TCAS/SURV panel and the MFD ([FAA]).

---

## 5. Overhead panel

### 5.1 Layout

This is read from P2 (sim, whole overhead) and P3 (real aircraft). Only the large titles are legible at the available resolution, so treat the names in italics as **probable**. [FAA] p. 41 says the A350 keeps the A320's relative arrangement in the centre column, adds a **maintenance panel at the aft centre**, and moves the circuit breakers out to the two lateral rows.

There are three columns, plus circuit-breaker strips on the outer slopes. The forward end slopes down towards the windshield and the aft end is nearly flat.

**Centre column, aft to forward:**

1. **Maintenance panel** (blank in P2, with a lamp or handle in the middle) ([FAA]).
2. **FIRE panel**: three large red-capped guarded **fire pushbuttons**, **ENG 1 | APU | ENG 2**, with "FIRE" printed vertically at each side. Under each are two **AGENT** pushbuttons (one under the APU) and a **TEST** pushbutton between them (P2).
3. **HYD**: each engine has a **GREEN** pump label (green-printed tab) and a **YELLOW** pump label (yellow tab) above guarded engine-pump pushbuttons, giving four pumps in pairs (P2: green / yellow / green / yellow tabs). The system is **two circuits, GREEN and YELLOW, at 5000 psi**, with EHA and EBHA local actuators replacing a third circuit ([AB-MX]). Electric pumps sit on the right column (*"ELEC PUMPS"*, with green and yellow tabs) (P2, probable).
4. **ELEC**, as two synoptic rows (AC generators, bus ties and external power; batteries and DC). Pushbuttons include **BAT 1, BAT EMER 1, BAT EMER 2, BAT 2, EXT 1, EXT 2** ([AF1]), engine generators and APU GEN (**commonality**).
5. ***FUEL***: synoptic with tank pumps **L TK MAIN+STBY, CTR TK L+R, R TK MAIN+STBY** ([AF1]) and crossfeed.
6. **AIR**: three light-grey knobs (zone or pack temperature and flow) and the bleed synoptic: **APU BLEED** ([AF1]), engine bleeds, packs and crossbleed.
7. Forward rows (on the sloping section, seen edge-on in P2): **APU MASTER SW** and **APU START** (green **AVAIL**) ([AF1], [AF2]); **ANTI ICE** (wing, engine; **commonality**); **CABIN PRESS**, with **"CABIN ALT MODE"** selector and **"CABIN ALT TRGT"** knob ([AF2]); and along the forward strip **EXT LT** toggles: **STROBE** (OFF/AUTO/ON), **BEACON**, **WING**, **NAV** (with a "1" position per [AF1]), **LOGO**, **RWY TURN OFF**, **LAND**, **NOSE** (TAXI/TO); **SIGNS**: **SEAT BELTS**, **NO MOBILE** ([AF1]); **EMER EXIT LT** (OFF/ARM/ON, [AF1]); and the **INT LT** strip. Switch names are from [AF1]. Their order along the strip is **commonality** (A330/A380) and could not be read in P2.

**Left column, aft to forward (P2):**

- **CKPT EQPT POWER SUPPLY** row (reset buttons or breakers; the title is legible).
- **CABIN** (pushbuttons such as *PAX SYS*, *LAVATORY*, *GALLEY*; partly legible).
- **ADIRS**: three IR mode rotaries, **IR 1, IR 3, IR 2** from left to right, with a fault pushbutton above each. Rotary positions OFF / NAV / ATT ([AF1]: "all three ADIRS mode selectors to NAV").
- **F/CTL**: **PRIM 1/2/3** and **SEC 1/2/3** pushbuttons (titles **commonality**; P2 shows a row of four plus red-guarded ones below).
- *EVAC*, *RCDR* (**"RCDR GND CTL"**, [AF1]), *OXYGEN* (**"CREW SUPPLY"**, [AF1]), *CALLS*.
- **WIPER** rotary at the forward end (P2: a lone knob at the front of each outer column).

**Right column, aft to forward (P2):**

- **CKPT EQPT POWER SUPPLY**.
- **CVR** (TEST pushbutton, headset jack, ERASE) (title legible).
- **SURV** (two pushbuttons) (legible).
- A three-pushbutton panel (title unread).
- *ELEC PUMPS* for GREEN and YELLOW (lit green and amber legends in P2).
- **FUEL** (two pushbuttons; legible; probably jettison).
- **CARGO AIR COND**, with two temperature knobs (legible).
- *CARGO SMOKE* and *VENT* (unclear).
- F/O **WIPER** rotary at the forward end.

**The overhead mimic (flow) lines glow green** on the HYD, ELEC, FUEL and AIR panels, in the simulator (P2) and in the real aircraft (P3). Whether this is fixed integral lighting or state-driven was not verified. Treat it as part of the panel lighting.

### 5.2 Pushbutton convention ("dark cockpit", **commonality** with all FBW Airbus types)

- Square pushbutton switches with a two-part legend. **Upper** half: **FAULT** (amber) or **AVAIL** (green). **Lower** half: **OFF** or **ON**.
  - Systems that are normally on show **nothing** when in the normal state. Pushed out they show **OFF in white**.
  - Systems that are normally off show **ON in blue (cyan)** when selected.
  - Guarded pushbuttons have clear or red guards.
- In normal flight with all systems normal, **no lights are on** on the overhead ([AF1]: "confirm no white lights remain on the overhead").

### 5.3 Cold-and-dark start (A350, from [AF1], with [AF2] cross-check)

1. **EXT 2, EXT 1** pushbuttons ON if the green AVAIL light shows.
2. **BAT 1, BAT EMER 1, BAT EMER 2, BAT 2** on, left to right.
3. **APU MASTER SW** ON, then **APU START** (APU AVAIL green).
4. **CREW SUPPLY** (oxygen) ON, **RCDR GND CTL** ON.
5. **ADIRS IR 1, 2, 3** to NAV.
6. Fuel pumps: **L TK MAIN+STBY, CTR TK L+R, R TK MAIN+STBY** ON.
7. **APU BLEED** ON. EXT 1 and EXT 2 off.
8. **BEACON** ON, **STROBE** AUTO, **NAV** 1, **LOGO** ON. **SEAT BELTS** and **NO MOBILE** ON. **EMER EXIT LT** ARM.
9. Pedestal **engine mode selector** to **IGN START**.
10. **ENG MASTER** (first engine) **ON**. FADEC auto-start; monitor on the SD ENG page. At AVAIL, start the second engine.
11. Mode selector back to **NORM**. APU BLEED OFF, APU off later.

**Minimum set for the sim** (see §9): BAT 1 and BAT 2 (the sim's one battery master; BAT EMER can be decorative), APU MASTER/START (decorative unless an APU is added), fuel pumps (decorative), BEACON (decorative), **engine mode selector IGN START** (→ the sim's starter), **ENG MASTER 1 and 2** (→ the sim's fuel control).

---

## 6. Side consoles and seats

- **Sidesticks:** on the outboard console of each pilot, near its forward end. Each has a black ergonomic grip with a thumb rest, a **red takeover (instinctive disconnect) pushbutton** on the top inboard side, and a radio **PTT trigger** on the front. A stepped black rubber boot covers the base (P1 close-up; [AF2]: "instinctive takeover button on the sidestick (red)"). The captain's stick is on the left console and the F/O's on the right.
- **Tillers:** one per pilot on the side console, **aft of and slightly outboard of the sidestick**. It is a crank handle on a round base with a scale (P1), and both pilots are seen holding them in P3.
- **Behind the stick and tiller:** an armrest and stowage tray, and **two round cup holders** at the aft end of each console (P4).
- **Oxygen masks:** stowage boxes in the side consoles (**commonality**; not identified in the photos).
- **OIS keyboards and tables:** a sliding table with keyboard pulls out from **under the main instrument panel** in front of each pilot (P3 shows the F/O typing on it; [LEE] comment: stored below the MIP). In addition, each pilot has an OIS laptop stowed in the lateral area ([FAA] p. 54).
- **Rudder pedals** with a pedal-adjust handle under the MIP, labelled "… TO ADJUST PEDALS" (P1, both sides). The A350 has no control columns, so the pedals and the knee area are open.
- **Windows:** the lateral windows are **fixed** (§1.3). Small round air outlets and a vent grille sit along the sill (P1, P4).
- **Seats:** Airbus-style crew seats with **light blue-grey moulded backrest shells** carrying the "A350" badge and a red **"2 LIFE VESTS"** placard. Fabric is **dark blue with a white star pattern** on the Airbus aircraft and the Finnair FFS (P1, P2, P5). The fabric is airline-specific. Headrests are dark.
- **Lining:** light blue-grey moulded side walls and ceiling (P1, P2).

---

## 7. Display symbology (for the shader author)

**Fractions are of the half-DU active area** (0.158 m × 0.211 m portrait) unless stated otherwise. They are estimates from P1, P2 and [FAA] figures, adjusted to Airbus A320, A330 and A380 practice (**commonality**). Treat them as starting points to tune against P1 and P2.

### 7.1 Colours (Airbus ECAM and EFIS convention, **commonality**, confirmed in P1 and P2 and in [FAA] p. 43)

| Colour | Use |
| --- | --- |
| **Green** | Active modes (FMA row 1), normal parameters, current values, memos ("ELEC EXT PWR", P1) |
| **Cyan (blue)** | Armed modes (FMA row 2), pilot-selectable or selected values, ground spoiler ARM triangle ([AF1]) |
| **Magenta** | Managed targets and FMS constraints, the FD ring on the FPV ([FAA] p. 44) |
| **Amber** | Cautions, abnormal values, failure flags |
| **Red** | Warnings, limits (VMAX barber pole, VLS-prot red bands) |
| **White** | Scales, titles, labels, remarks |
| **Yellow** | Aircraft reference symbol, speed index line and trend arrow, selection in progress |
| Attitude | Sky blue (about #2a8fd8) over brown earth (about #7a4a20), white horizon (P2 F/O PFD) |
| Backgrounds | PFD, ND and ECAM black. MFD dark navy-grey with lighter grey framed boxes (P1). OIS is a white or grey document UI (P1) |

**Font:** Airbus cockpit sans-serif. The nearest open font is **B612 / B612 Mono** ([B612]). The FCU windows use 7-segment-style LCD digits (P1).

### 7.2 PFD (outboard half of each inner DU)

- **FMA:** top 0–11 %. Five columns ([FAA] p. 43): **1 A/THR mode, 2 vertical, 3 lateral, 4 approach capability (CAT 3 DUAL, etc.), 5 AP/FD/A/THR engagement**. Three rows: row 1 active (green), row 2 armed (cyan), row 3 messages and BTV/autobrake. Column widths about 20/22/22/16/20 %, with thin white vertical separators.
- **Speed tape:** x 3–20 %, y 14–62 %. Grey background, white numbers every 20 kt and ticks every 10 kt. Yellow speed reference line and trend arrow. **VLS** amber strip, **Vα prot** amber/black strip, **Vα max** red, **VMAX** red/black barber pole. Magenta (managed) or cyan (selected) target triangle. Green "S", "F" and "O" speeds. Mach number below the tape.
- **Attitude:** centre about (45 %, 38 %), sphere about 25 % of the half-width in radius, roll scale arc above. Yellow fixed aircraft symbol (wings and square). FD bars green, or with **VV** the **FPV "bird"** (green) with the **magenta FD ring, speed line and energy chevrons** of the A350 "harmonised PFD" ([FAA] p. 44). Sideslip index under the roll pointer.
- **Altitude tape:** x 72–86 %, y 14–62 %. Grey background, white numbers. Green 5-digit readout box. Cyan or magenta altitude target. Baro setting below (cyan "STD" or QNH).
- **V/S scale:** x 88–98 %, green needle, digital value in hundreds.
- **Heading tape:** y 64–70 %, yellow centre line, cyan or magenta heading or track target. LS deviation scales: vertical on the right of the sphere, horizontal under it (magenta diamonds).
- **Lower band** (y 72–100 %, new on the A350; [FAA] p. 45, [LEE]):
  - Left: **slats/flaps indication** (S and F tracks with commanded and actual positions, labels 0, 1, 1+F, 2, 3, FULL, green or cyan).
  - Right: the **thrust setting for the phase of flight**, or the actual detent ([FAA]). On the ground it shows **pitch and rudder trim** ([LEE]: "flaps and trim information").
  - [LEE]'s reader calls this area "SFTM" (unexpanded).

### 7.3 ND and VD (inboard half of each inner DU)

- **Modes:** **ARC, ROSE NAV, ROSE VOR, ROSE LS, PLAN**. Range 10–640 NM and ZOOM (airport map) ([FAA] p. 49; EFIS CP).
- **ARC:** aircraft symbol (yellow) at about 75 % height of the ND area, 90° arc above.
- **ROSE:** compass rose centred about 42 %.
- **Top lines:** GS/TAS (white and green) and wind at top-left. Active waypoint, bearing, distance and ETA (white, green, cyan) at top-right.
- **Route and terrain colours:** flight plan green line (active leg), cyan (selected HDG/TRK), white (temporary or secondary). Terrain shading green/yellow/red. WX radar green/yellow/red/magenta. TCAS traffic as aircraft-shaped icons ([FAA] p. 50).
- **VD:** a full-width strip across the **bottom about 22 %** of the ND area ([FAA] p. 47). Shows aircraft profile, flight path, altitude constraints, terrain and weather in profile, and its own range scale.

### 7.4 ECAM (centre upper DU, full-width fractions; P1 measured)

- **Left half (about 47 % of the width)**:
  - **ED**, top 0–24 % of height. Per engine (engine 1 left, engine 2 right, mirrored): a large **THR** dial (0–10 scale shown as %, "THR xx" label, white arc and green needle) on the inboard side; a smaller **EGT** semicircle with numeric value and **no scale numbers** on the outboard side ([FAA] p. 51); and **N1 as a numeric readout only** ("N1" label between the engines). **No N2 or FF on the ED** (those are on the SD ENG page) ([FAA]).
  - **SD** page, 24–80 %.
  - **Permanent data** strip, 80–100 %: TAT / SAT / ISA (left), FLT time and UTC clock (centre), GW / GWCG / FOB (right) ([FAA] p. 52; P1).
- **Right half (about 53 %)**:
  - **Mailbox**, top about 0–35 %, a framed box for CPDLC messages ([FAA]).
  - **WD**, 35–100 %: alerts and procedures in amber or red, LIMITATIONS split into "ALL PHASES" and "APPR & LDG" columns, memos in green (P1).
  - Small soft labels at the bottom edge.
- **SD pages** ([FAA] p. 53; ECP; **commonality** for names): **ENG, APU, BLEED, COND, CAB PRESS, ELEC AC, ELEC DC, FUEL, HYD, WHEEL, F/CTL, DOOR** (P1 shows DOOR with an OXYGEN box), **C/B** (new), **STATUS** (STS pushbutton), and **VIDEO** (cabin, cockpit door and ETACS cameras).

### 7.5 MFD (centre lower DU, two halves)

Each half has:
- Header tabs, e.g. **"FMS 1"** then **ACTIVE / POSITION / SEC INDEX / DATA**.
- A sub-page title bar and framed data fields (cyan or green values, white labels, grey buttons).
- Bottom-left **"CLEAR INFO"** and **"RETURN"**, with a message line (P1: AIRCRAFT STATUS page, "A350-900 / TRENT XWB-84 / … ACTIVE NAV DATABASE …").

---

## 8. Lighting, materials and colours

These colours are judged from P1 (real aircraft, cool daylight) and P2 (FFS, warm light). Photo white balance varies, so tune them on screen.

- **Panels** (MIP, glareshield face, pedestal, overhead): **medium blue-grey**, a cooler and somewhat darker grey-blue than the A320's. Not black or anthracite. Suggested sRGB starting point about (92, 108, 122).
- **DU bezels:** darker grey, about (42, 46, 52).
- **Glareshield top / coaming:** dark charcoal, matte, about (40, 43, 48) (P1, P2).
- **Lining** (walls, ceiling, side-console shells): light blue-grey, about (170, 182, 194) (P1, P2).
- **Seats:** light blue-grey backrest shells, dark navy fabric with white stars (airline-specific), dark headrests.
- **Knobs:** **light grey or aluminium-look** cylinders with grey skirts on the FCU, EFIS CP, centre panel and overhead. The pedestal TCAS knobs are lighter grey. The RWY COND knob is light grey. Lever handles (speed brake, park brake, tiller, thrust) are **black**. The flap handle is grey-black. ENG MASTER caps are light grey squares. The L/G GRVTY guard is yellow/black striped (P1).
- **Legends:** white silkscreen. Integral panel lighting is white (**commonality**), plus the **green mimic lines** on the overhead (P2, P3). Pushbutton legends follow §5.2.
- **FCU and RMP windows:** black LCD with white digits (FCU) or white and green text (RMP) (P1).
- **Floor:** dark carpet (P1). Pedal surfaces: black ribbed (P1).

---

## 9. Clickable controls mapped to FableFlight actions

Existing ids are from `src/bind.rs` (`ACTIONS`) and the mouse-only list `c172::cabin::MOUSE_ACTIONS`.

### 9.1 Priority list

| # | Control (real name) | Interaction | Action id(s) | Notes |
| --- | --- | --- | --- | --- |
| 1 | Thrust levers 1 and 2 (each its own hotspot) | wheel | `throttle_up` / `throttle_down` | Animated by `Throttle`. Detents TOGA / FLX MCT / CL / IDLE are visual only. |
| 2 | Reverse (thrust levers aft of idle / reverse latches) | hold | `reversers` | The A350 has no separate piggy-back levers. Use a hotspot on the latch at the front of each lever. |
| 3 | Gear lever | click | `gear` | `GearHandle`. |
| 4 | FLAPS lever | wheel (one notch per detent) | `flaps_down` / `flaps_up` | 0, 1(+F), 2, 3, FULL. |
| 5 | SPEED BRAKE lever | click or wheel | `speedbrake` | Wheel if the sim gains intermediate settings (RET, 1/2, FULL); click toggles today (as on the G650). |
| 6 | PARK BRK "PULL & TURN" handle | click | `parking_brake` | `ParkingBrake`. |
| 7 | ENG MASTER 1 and 2 | click | `fuel_control_l`, `fuel_control_r` | Same as the G650's pair logic (`pair_switch`). **Gap:** the hover labels read "L fuel control switch". Add A350-specific ids or labels such as `eng_master_1`/`_2` ("ENG 1 master"), or accept the generic wording. |
| 8 | Engine mode selector CRANK / NORM / IGN START | click (to IGN START, latches until running) | `starter` | The real rotary stays at IGN START until moved back to NORM. **Gap:** a 3-position rotary state (CRANK unused). |
| 9 | BAT 1 and BAT 2 (overhead ELEC) | click | `battery_l`, `battery_r` | One battery master in the sim. BAT EMER 1/2 decorative, or also mapped to the pair. As on the aircraft, the engines' generators carry the buses with both batteries off: the displays stay lit while an engine runs (`systems::Electrics::gen_bus`). |
| 10 | FCU AP1 and AP2 | click | `ap` | Both toggle the one AP. |
| 11 | FCU A/THR pushbutton, and the A/THR disconnect pushbuttons on the levers | click | `ap_at` | |
| 12 | FCU SPD knob | wheel | `ap_spd_up` / `ap_spd_down` | |
| 13 | FCU HDG knob | wheel; click = select | `ap_hdg_right` / `ap_hdg_left`; click `ap_hdg` | Real: pull = selected, push = managed. |
| 14 | FCU ALT knob | wheel; click | `ap_alt_up` / `ap_alt_down`; click `ap_alt` (or the ALT pushbutton) | |
| 15 | FCU V/S knob | wheel; click | `ap_vs_up` / `ap_vs_down`; click `ap_vs` | |
| 16 | FCU LOC pushbutton | click | `ap_nav` | |
| 17 | FCU APPR pushbutton | click | `ap_apr` | |
| 18 | FCU ALT pushbutton | click | `ap_alt` | |
| 19 | EFIS CP baro knob (capt; F/O decorative or same) | click | `baro_qnh` | Real: push STD / pull QNH. |
| 20 | Rudder pedals (toe brakes) | hold | `brake_left` / `brake_right` (or `brakes`) | Pedal pieces. |
| 21 | Pitch trim switch (aft of the flaps) | hold or wheel | `trim_up` / `trim_down` | Real: ground or direct law only. Note in the docs that the sim's auto-trim may differ. |
| 22 | LAND (landing lights, overhead EXT LT) | click | `landing_lights` | |
| 23 | Sidestick takeover pushbutton | click | `ap` (disconnect only) | Optional. Real function is AP disconnect and priority. |

### 9.2 Gaps (no matching action today)

- **APU MASTER SW and APU START** (no APU in the sim).
- **A/BRK** pushbutton and **RWY COND** knob (no autobrake).
- **BRK FAN**, **ANTI SKID**.
- **BEACON**, **STROBE**, **NAV**, and the other exterior lights apart from LAND.
- **Rudder trim** knob and RESET.
- **EFIS ND mode and range knobs**, overlay pushbuttons, LS, VV.
- **FD** and the **HDG V/S / TRK FPA** toggle.
- **METRIC**, **SPD/MACH** and **TRUE/MAG** pushbuttons.
- **ECP** page pushbuttons (an SD page select would be nice for the shader).
- **EMER DES**, **L/G GRVTY EXTN**, **CHRONO**, **MASTER WARN** / **MASTER CAUT** (cancel).

The ECP SD page pushbuttons, the ND range knob and the ND mode knob are the most valuable to add, because they change what the displays show.

### 9.3 Likely decorative

- The whole overhead except BAT 1/2, LAND and the bits above. That means ADIRS, PRIM/SEC, hydraulics, fuel pumps, bleeds, packs, anti-ice, pressurisation, fire pushbuttons and AGENT, CVR, oxygen, calls, EVAC, wipers, signs, internal lights and circuit breakers.
- KCCU keys and trackballs. RMP 1/2/3. TCAS/SURV panel knobs.
- Lateral panels (MAP LT, CONSOLE LT, PEDALS LT, OIS switch, VIEW OPPOSITE). LOUDSPEAKER knobs.
- AIR DATA and FMS selectors. CKPT LT knobs. Cockpit door control. Hand mic.
- OIS tables. Tillers (animate with nose-wheel steering, as on the G650). Second baro knob. SFD buttons.

---

## 10. Biggest uncertainties

1. **Depths and heights** (fwd and Δy of panel, pedestal, overhead and pedals) are estimates, ±0.07 m. Only the eye's lateral offset (0.53 m), its distance from the nose (3.04 m) and the vision angles are Airbus-documented ([AC]).
2. **Overhead switch names and order** in the forward EXT LT, SIGNS, APU and ANTI ICE strip are from simulator documentation and A330/A380 commonality, not from a legible A350 photo. Only the large panel titles were read.
3. **Pitch trim switch** identity and exact location (the red-capped switches aft of the flaps lever are probably it).
4. **Glareshield lateral pushbuttons:** which square is the ATC MSG light, and the exact legends of MASTER WARN and MASTER CAUT.
5. **Reverse thrust mechanism** on the A350 levers (latch levers assumed by commonality).
6. **PFD lower band** content (S/F plus thrust and trim) and all symbology fractions.
7. Engine mode selector and FMS selector **label order**.
8. **Overhead density.** The modelled overhead keeps the real panels' titles, order (forward to aft in the centre column: AIR, FUEL, ELEC, HYD, FIRE, then the maintenance panel, checked against P2) and principal switches, but it carries fewer controls per panel than the real one. The real panels are much denser, and many legends are unread.
9. **Legend sizes.** Printed panel legends are at most 3.4 mm and titles at most 4.2 mm (`LEGEND_H`, `TITLE_H` in deck.rs). These are estimates from P1/P2 scaled against the 15 mm pushbutton caps. At the default field of view and 1600 px, they are only a few pixels tall from the seat, as the real ones would be. Zoom in (mouse wheel) to read them.
10. **Altitude tape labels.** The tape shows three-digit hundreds (005, 010, ...), with the marks on the tape's right edge. This follows the FlyByWire A32NX replica (`VerticalTape.tsx`) by A320 commonality, not an A350 source. Below zero, the labels show the absolute value; the real "NEG" background is not drawn.
