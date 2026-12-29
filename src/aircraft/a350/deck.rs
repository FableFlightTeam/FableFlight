//! The A350-941's flight deck: Airbus's two-crew forward-facing deck with
//! side-sticks and six identical 15-inch landscape display units, laid out
//! from docs/a350-cockpit.md (its sources and photographs) and fitted inside
//! the nose's skin (`super::section`, the glazing outlines).
//!
//! - The main instrument panel (leaning back 15 degrees): the five upper
//!   DUs in a row, the outer two (the OIS) angled 20 degrees in toward their
//!   pilot; each pilot's inner DU split PFD (outboard half) | ND (inboard
//!   half); the ECAM DU in the middle. Between the ECAM and the inner DUs
//!   two narrow strips: on the left the LIMIT SPD placard and the AIR DATA
//!   and FMS selectors, on the right BRK FAN, ANTI SKID, RWY COND, A/BRK and
//!   the landing gear lever in its UP/DOWN gate. Outboard of each OIS DU the
//!   lateral panel (MAP LT, CONSOLE LT, PEDALS LT, the OIS switch and VIEW
//!   OPPOSITE). Under the ECAM, on the centre panel tilted 40 degrees back,
//!   the lower DU (the MFD, split captain | F/O), the standby flight
//!   display (SFD) left of it and the blank SND position right of it (as on
//!   F-WWYB), with the OIS ON CENTER pushbuttons. Under each pilot's DUs the
//!   OIS table housing and the FULL TO ADJUST PEDALS handle; the rudder pedals.
//! - The glareshield: a raised middle carrying the FCU between the two EFIS
//!   control panels, the lower lateral parts with MASTER WARN over MASTER
//!   CAUT, SIDESTICK PRIORITY and CHRONO, and over each OIS DU the
//!   LOUDSPEAKER knob and two pushbuttons.
//! - The pedestal, front to back: the two thrust levers (TOGA, FLX MCT, CL,
//!   IDLE, reverse; a red A/THR disconnect button on each, a reverse latch
//!   on each grip's front) between KCCU 1 and 2; RMP 1, the ENG START panel
//!   (ENG MASTER 1 and 2, the ENG MODE selector CRANK / NORM / IGN START)
//!   over the ECAM control panel, RMP 2; the SPEED BRAKE lever, the TCAS /
//!   surveillance panel, the FLAPS lever; the PARK BRK handle (PULL & TURN),
//!   the striped L/G GRVTY EXTN guard, CKPT LT knobs, the rudder trim knob
//!   and RESET, the pitch trim switch aft of the flaps lever, RMP 3; the
//!   hand microphone across the aft end.
//! - The overhead panel in three columns (forward to aft): in the middle
//!   APU, ANTI ICE, CABIN PRESS, AIR, FUEL, ELEC, HYD, the FIRE panel and the
//!   maintenance panel; on the left WIPER, CALLS, OXYGEN, RCDR, EVAC, F/CTL
//!   (PRIM and SEC), ADIRS (IR 1, IR 3, IR 2), CABIN and CKPT EQPT POWER
//!   SUPPLY; on the right WIPER, CARGO SMOKE, CARGO AIR COND, FUEL, ELEC
//!   PUMPS, SURV, CVR and CKPT EQPT POWER SUPPLY; across its sloping front
//!   the EXT LT toggles, SIGNS, EMER EXIT LT and INT LT. Its HYD, ELEC, FUEL
//!   and AIR mimic lines glow green while the aircraft is powered.
//! - The side consoles with the side-sticks on their raised forward pods
//!   (black grip, red take-over button, stepped boot), the tillers aft and
//!   outboard of them, armrests and cup holders; the two crew seats (light
//!   blue-grey moulded shells with the A350 badge and the 2 LIFE VESTS
//!   placard, dark blue fabric, dark headrests); the six windows' moulded
//!   trims in the light blue-grey lining; the roof escape hatch right of the
//!   centreline aft of the overhead; the aft bulkhead with the cockpit door.
//!
//! # Sources
//!
//! docs/a350-cockpit.md gives each with what it shows. Chiefly:
//! - Airbus, A350 Aircraft Characteristics (AC), section 4-4-0: the design eye
//!   0.53 m either side of the centreline, 3.04 m aft of the nose, 20 degrees
//!   down over the nose; the roof escape hatch (2-8-0, 10-0-0).
//!   https://mediaassets.airbus.com/pm_38_916_916746-gxtwm2qvq4.pdf
//! - N. Sarter, FAA, "Information Management on the Flight Deck of Highly
//!   Automated Aircraft" (2024), section 3, A350 panel, glareshield, pedestal,
//!   overhead, ECAM and display descriptions:
//!   https://rosap.ntl.bts.gov/view/dot/77507/dot_77507_DS1.pdf
//! - Thales: six 15-inch DUs and the KCCU; Leeham News (2015) on the six DUs,
//!   OIS and KCCUs; K. Petitt (2020) on the thrust lever detents and the red
//!   A/THR disconnect buttons.
//! - Photographs (Wikimedia Commons), each named in docs/a350-cockpit.md:
//!   "Airbus A-350 XWB F-WWYB cockpit view.jpg" (P1, the real aircraft: the
//!   glareshield and FCU legends, the centre strips, the pedestal, the
//!   captain's console), "A350-900 full flight simulator cockpit VHHH.jpg"
//!   (P2: the whole overhead, the six DUs, the pedestal, the seats), the
//!   Tehran Mehrabad 2016 demonstration photographs (P3), "На пороге
//!   совершенства.jpg" (P4, the console) and "The nose of an Airbus A350 XWB
//!   (-1000 variant).jpg" (P6, the windows and the hatch).
//! - Aerofly FS's A350 tutorials (simulator documentation, a cross-check
//!   only): the cold and dark start's switch names, the EFIS controls.
//!
//! Estimated, not measured (no drawing of the deck is public): every depth
//! and height, scaled from P1 and P2 by the DU width (0.317 m of screen) and
//! fitted to the skin; they are good to about 7 cm. Where they differ from
//! the research's table it is to keep the AC's sightlines: the upper DUs sit
//! about 5 cm lower than estimated there, so that from the design eye their
//! tops clear the glareshield (the 20 degree over-nose line fixes its lip),
//! and the lower DU and the pedestal follow them down; the overhead starts
//! aft of the windshield's top (the exterior's outline), not 0.62 m ahead
//! of the eye. Overhead switch names and order on the forward strip, the
//! APU / ANTI ICE / CABIN PRESS rows and the smaller panels' contents are
//! Airbus commonality (A330 / A380) and simulator documentation, not read
//! from an A350 photograph; most cap legends there are the generic FAULT /
//! OFF. The ECP, KCCU and RMP key legends are representative. The seat
//! fabric (dark blue; the white stars are left out) is airline-specific.
//!
//! # What works
//!
//! Every control below is a mouse (and gamepad aim) target, doing what its
//! action's key does, and moves with the simulated state:
//! - pedestal: thrust levers 1 and 2 (wheel; one shared throttle), their
//!   reverse latches (hold), the SPEED BRAKE lever (click: the sim's speed
//!   brake is out or in), the FLAPS lever (wheel, a detent a notch: 0, 1,
//!   2, 3, FULL), PARK BRK (click), ENG MASTER 1 and 2 (click: the sim's one
//!   fuel control, on while either is ON: `Plane::pair_off`), the ENG MODE
//!   selector (click: to IGN START the sim's one starter for both engines,
//!   latched until they idle, when the selector shows NORM again; clicked
//!   back before light-off it stops the crank), the pitch trim switch (wheel),
//!   the A/THR instinctive disconnect pushbutton at each lever grip's outboard
//!   end (click: disconnects A/THR, `athr_disc`);
//! - side consoles: each side-stick's red take-over pushbutton (click:
//!   disconnects the autopilot, `ap_disc`);
//! - main panel: the landing gear lever (click); the captain's toe brakes
//!   on the rudder pedals (hold);
//! - glareshield: on the FCU the SPD, HDG, ALT and V/S knobs (wheel; HDG and
//!   V/S pulled, a click, select their modes), LOC, APPR, ALT, AP1, AP2
//!   (both the one autopilot) and A/THR (click), both EFIS baro knobs
//!   (click: to the QNH), both EFIS range selectors (wheel: the NDs' one
//!   range, ZOOM to 640 NM, `Plane::nd_range`; the knob and its green LED turn
//!   to the detent);
//! - overhead: BAT 1 and BAT 2 (click: the sim's one battery master, on
//!   while either is in; pushed in = AUTO, out = OFF lit white once powered),
//!   the LAND toggle (click).
//! A cold and dark start with the mouse alone: BAT 1 (or 2), ENG MODE to
//! IGN START, ENG MASTER 1 (or 2) ON, the thrust levers.
//!
//! Lit from the simulated state: MASTER WARN and MASTER CAUT (deck350.wgsl
//! `master350`), the BAT OFF legends, the FCU's AP1, AP2, A/THR, LOC, APPR
//! and FD lights, the overhead mimic lines (while powered).
//!
//! Decorative: the APU, EXT PWR, BAT EMER, generators and everything else
//! electrical; the fuel pumps, bleeds, packs, anti-ice, pressurisation,
//! hydraulics, F/CTL computers, ADIRS (the attitude is live once powered),
//! fire panel, recorders, oxygen, calls, wipers, signs and the lights other
//! than LAND; A/BRK, RWY COND, BRK FAN and ANTI SKID; AIR DATA and FMS
//! selectors; the EFIS mode and overlay controls, LS, VV, TAXI, the
//! FCU's SPD/MACH, TRUE/MAG, HDG V/S - TRK FPA, METRIC and FD (always on)
//! buttons; the KCCU keys and trackballs, the RMPs, the ECP, TCAS panel,
//! rudder trim and RESET, CKPT LT, L/G GRVTY EXTN, the cockpit door
//! control; MASTER WARN/CAUT and CHRONO (not clickable); the side-sticks
//! (they follow the stick), their PTT triggers, the PEDALS DISC buttons and
//! the armrests' adjustment; the tillers (they follow the nose wheel). The
//! speed brake's ARM and 1/2 positions are not simulated. The real ENG MODE
//! selector stays at IGN START until the crew turns it back to NORM; here it
//! goes back by itself once the engines idle. The real A350 trims pitch by
//! itself in normal law: the switch here works the sim's trim at any time.
//!
//! # The displays (for `deck350.wgsl`)
//!
//! Each screen is a `mat::DISPLAY` quad (`screen_quad`) whose `extra` is one
//! of `screen::*` (100 and up; plane.wgsl sends those to `display350`). Its
//! uv runs -1..1 across and up the screen as the pilot sees it; `screen::HALF`
//! gives each one's half size in metres (the DUs are 3:2, so `uv * (1.5, 1)`
//! is square). deck350.wgsl's header lists what each shows and which
//! globals it reads.
//!
//! The symbology follows the A350's: the PFD (FMA, attitude sphere, speed
//! tape with VLS / alpha-prot / alpha-max / VMAX bands and trend, altitude
//! tape, V/S, heading tape, LS scales, the slats / flaps and trims band),
//! the ND in ARC with its VD, the ECAM (ED with THR dials in % of TOGA
//! thrust, EGT arcs, N1; the SD's DOOR, ENG, WHEEL, F/CTL and CRUISE pages
//! chosen by flight phase; the permanent data; the WD), from the FAA report
//! above (pp. 42-53), photographs P1 and P2 and Aerofly FS's A350 tutorial
//! screenshots (proportions only). The values come from the simulation
//! (game/scene.rs `a350_globals`); those the sim does not model (N2 and N3, oil,
//! brake temperatures, rudder trim, the CLB limit, the characteristic
//! speeds' factors) are nominal or estimated, and deck350.wgsl's header says
//! which. There is no FMS: no managed (magenta) targets, route or V-speeds;
//! the EFIS mode (ARC; ZOOM's airport map is drawn as a 5 NM arc), the
//! ECP's page keys and LS are decorative.
//!
//! Body frame (+X right, +Y up, -Z forward); positions are given as drawing
//! stations (`p(x, d, h)`: m right, m behind the radome's tip, m above the
//! ground at rest), as in `super`.
use super::*;
use crate::aircraft::b747::deck::{legend_mat, rect, screen_quad, sid, style, Face};
use crate::aircraft::fa18::pit as hp;
use crate::aircraft::Hotspot;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI};
use std::sync::OnceLock;

#[path = "handles.rs"]
mod handles;

// ---------------------------------------------------------------- the displays

/// What the screens show (`mat::DISPLAY` extra); keep in step with deck350.wgsl.
pub mod screen {
    /// The captain's outer DU (OIS), inner DU (PFD left half, ND right half),
    /// the ECAM DU, the F/O's inner DU (ND left, PFD right) and outer DU (OIS).
    pub const OIS_L: f32 = 100.0;
    pub const PFD_ND_L: f32 = 101.0;
    pub const ECAM: f32 = 102.0;
    pub const PFD_ND_R: f32 = 103.0;
    pub const OIS_R: f32 = 104.0;
    /// The lower centre DU: the captain's MFD on the left half, the F/O's on the right.
    pub const MFD: f32 = 105.0;
    /// The standby flight display (ISIS) left of the MFD.
    pub const SFD: f32 = 106.0;
    /// The FCU's two LCD windows (SPD | HDG, ALT | V/S) and the EFIS CPs' baro windows.
    pub const FCU_SPD_HDG: f32 = 107.0;
    pub const FCU_ALT_VS: f32 = 108.0;
    pub const BARO_L: f32 = 109.0;
    pub const BARO_R: f32 = 110.0;
    /// The radio management panels' displays: 1 and 2 on the forward
    /// pedestal, 3 aft right.
    pub const RMP_1: f32 = 111.0;
    pub const RMP_2: f32 = 112.0;
    pub const RMP_3: f32 = 113.0;
    /// The green bars in the FCU's pushbuttons that light when engaged:
    /// 120 + `FCU_MODES` index.
    pub const FCU_LIGHT: f32 = 120.0;
    #[allow(dead_code)] // (the order deck350.wgsl reads them in)
    pub const FCU_MODES: [&str; 7] = ["AP1", "AP2", "A/THR", "LOC", "APPR", "FD", "FD2"];
    /// Half width and half height (m) of each screen's quad, by id - 100.
    pub const HALF: [[f32; 2]; 14] = [
        [0.1585, 0.1055], [0.1585, 0.1055], [0.1585, 0.1055], [0.1585, 0.1055], [0.1585, 0.1055], [0.1585, 0.1055],
        [0.038, 0.038],
        [0.046, 0.0115], [0.048, 0.0115],
        [0.020, 0.0090], [0.020, 0.0090],
        [0.040, 0.020], [0.040, 0.020], [0.040, 0.020],
    ];
    /// A light's half size.
    pub const FCU_LIGHT_HALF: [f32; 2] = [0.0055, 0.0011];
}

// ---------------------------------------------------------------- materials

/// Airbus's A350 panels: a medium blue-grey (docs/a350-cockpit.md 8), and
/// darker for the boxes behind them, the DUs' bezels, the coaming.
const PANEL_COL: Vec3 = Vec3::new(0.100, 0.128, 0.158);
const PANEL: Mat = mt(mat::PLASTIC, 0.100, 0.128, 0.158).pat(pat::PANEL);
const PANEL_DK: Mat = mt(mat::PLASTIC, 0.055, 0.068, 0.084).pat(pat::PANEL);
const DU_BEZEL: Mat = mt(mat::PLASTIC, 0.024, 0.027, 0.032).pat(pat::PANEL);
const MASK: Mat = mt(mat::PLASTIC, 0.008, 0.008, 0.009);
const GLARE: Mat = mt(mat::FABRIC, 0.021, 0.023, 0.027);
const LINER: Mat = mt(mat::SATIN, 0.36, 0.41, 0.47).pat(pat::PIT);
const LINER_DK: Mat = mt(mat::SATIN, 0.22, 0.255, 0.295).pat(pat::PIT);
const TRIM: Mat = mt(mat::PLASTIC, 0.31, 0.355, 0.40);
const SEAL: Mat = mt(mat::RUBBER, 0.02, 0.02, 0.022);
const CARPET: Mat = mt(mat::FABRIC, 0.030, 0.033, 0.040).pat(pat::CARPET);
/// The seats: dark blue fabric, light blue-grey moulded shells, dark headrests.
const SEAT_FAB: Mat = mt(mat::FABRIC, 0.022, 0.030, 0.072).pat(pat::SEAT);
const SEAT_SHELL: Mat = mt(mat::PLASTIC, 0.33, 0.39, 0.45);
const SEAT_DK: Mat = mt(mat::PLASTIC, 0.035, 0.038, 0.045);
const HEADREST: Mat = mt(mat::FABRIC, 0.028, 0.030, 0.040).pat(pat::SEAT);
const KEY: Mat = mt(mat::PLASTIC, 0.030, 0.034, 0.041);
/// Airbus's light grey knobs, and the black lever handles.
const KNOB_G: Mat = mt(mat::PLASTIC, 0.50, 0.52, 0.55);
const KNOB_DK: Mat = mt(mat::PLASTIC, 0.20, 0.215, 0.235);
const HANDLE: Mat = mt(mat::PLASTIC, 0.018, 0.018, 0.020);
const RED: Mat = mt(mat::PAINT, 0.45, 0.025, 0.02);
const SCREW_G: Mat = mt(mat::SCREW, 0.26, 0.28, 0.31);

// ---------------------------------------------------------------- where things are

/// Body point at `x` right, drawing station `d` behind the radome's tip, `h` above the ground.
fn p(x: f32, d: f32, h: f32) -> Vec3 {
    Vec3::new(x, by(h), bz(d))
}
/// How far the lining stands inside the skin.
const INSET: f32 = 0.05;
/// The floor's height (h).
const FL: f32 = 5.05;
/// The wall ahead of the pedals and the bulkhead with the door (drawing stations).
const D_FWD: f32 = 1.80;
const D_AFT: f32 = 4.95;
/// The pilots sit either side of the centreline (the AC).
const SEAT_X: f32 = 0.53;
/// The main panel: its face through the middle of the upper DUs, leaning back 15 degrees.
const MIP_D: f32 = 2.26;
const MIP_H: f32 = 5.755;
fn mip() -> Face {
    let t = 15f32.to_radians();
    Face::new(p(0.0, MIP_D, MIP_H), Vec3::X, Vec3::new(0.0, t.cos(), -t.sin()))
}
/// The DUs' cases' half size, the inner DUs' middles, the hinge of each
/// outer part (where the OIS DU turns in toward its pilot) and its angle,
/// and the panel's top and bottom (v).
const DU_HALF: [f32; 2] = [0.170, 0.125];
const INNER_U: f32 = 0.405;
const WING_U: f32 = 0.582;
const WING_ANG: f32 = 20.0;
const MIP_TOP: f32 = 0.135;
const MIP_BOT: f32 = -0.140;
/// The outer part of the main panel on side `sx`: u runs out from the hinge
/// (sx * s for s metres out), v as on the main panel.
fn wing(sx: f32) -> Face {
    let f = mip();
    let a = WING_ANG.to_radians();
    Face::new(f.at(sx * WING_U, 0.0), f.ax * a.cos() + f.n() * (sx * a.sin()), f.ay)
}
/// The lower centre panel (the MFD, the SFD), leaning back 40 degrees.
const LC_D: f32 = 2.38;
const LC_H: f32 = 5.53;
const LC_W: f32 = 0.28;
fn lower() -> Face {
    let t = 40f32.to_radians();
    Face::new(p(0.0, LC_D, LC_H), Vec3::X, Vec3::new(0.0, t.cos(), -t.sin()))
}
/// The glareshield: its face's foot (drawing station, height), the tops of
/// its raised middle (FCU and EFIS CPs) and of its lateral parts, the
/// middle's half width; its face leans back 10 degrees.
const GS_D: f32 = 2.395;
const GS_BOT: f32 = 5.960;
const GS_TOP_MID: f32 = 6.070;
const GS_TOP_SIDE: f32 = 6.035;
const HUMP: f32 = 0.39;
const GS_TILT: f32 = 10.0;
/// How far the glareshield's (and the panel's) outer parts stand back, x out.
fn wing_back(x: f32) -> f32 {
    (x.abs() - WING_U).max(0.0) * WING_ANG.to_radians().tan()
}
fn gs_top(x: f32) -> f32 {
    GS_TOP_SIDE + (GS_TOP_MID - GS_TOP_SIDE) * smoothstep(HUMP + 0.012, HUMP - 0.012, x.abs())
}
/// The glareshield's face at x, height h: its station.
fn gs_d(x: f32, h: f32) -> f32 {
    GS_D + wing_back(x) - (h - GS_BOT) * GS_TILT.to_radians().tan()
}
/// The glareshield face's planar parts: the raised middle, the lateral part
/// on side sx (straight, then angled in with the OIS DU).
fn gs_mid() -> Face {
    let t = GS_TILT.to_radians();
    let hm = (GS_TOP_MID + GS_BOT) * 0.5;
    Face::new(p(0.0, gs_d(0.0, hm), hm), Vec3::X, Vec3::new(0.0, t.cos(), -t.sin()))
}
fn gs_side() -> Face {
    let t = GS_TILT.to_radians();
    let hm = (GS_TOP_SIDE + GS_BOT) * 0.5;
    Face::new(p(0.0, gs_d(0.0, hm), hm), Vec3::X, Vec3::new(0.0, t.cos(), -t.sin()))
}
fn gs_wing(sx: f32) -> Face {
    let f = gs_side();
    let a = WING_ANG.to_radians();
    let o = f.at(sx * WING_U, 0.0);
    Face::new(o, Vec3::new(a.cos(), 0.0, sx * a.sin()) * 1.0, f.ay)
}
/// The pedestal: its half width, its front (the lower centre panel's foot)
/// and back, its top; the stations of its rows (KCCUs; RMPs and ENG START;
/// speed brake, TCAS and flaps; park brake and the aft panels).
const PED_W: f32 = 0.28;
const PED_TOP: f32 = 5.425;
const PED_ROWS: [f32; 5] = [2.478, 2.765, 2.985, 3.165, 3.40];
/// The thrust levers (x), their pivot inside the pedestal and the grips' distance from it.
const THR_X: [f32; 2] = [-0.042, 0.042];
const THR_PIVOT: [f32; 2] = [2.600, 5.350];
const THR_ARM: f32 = 0.205;
/// The side consoles' inner edge, top, front and back, and where the top
/// turns up into the sill under the windows.
const CON_X: f32 = 0.82;
const CON_H: f32 = 5.66;
const CON_D: [f32; 2] = [2.56, 3.56];
const CON_SILL: f32 = 1.18;
/// The side-stick's boot (x, d) on its pod, the pod's top; the tiller.
const STICK: [f32; 2] = [0.93, 2.70];
const POD_H: f32 = 5.695;
const TILLER: [f32; 2] = [1.03, 2.93];
/// The overhead panel's underside at x = 0: drawing stations and heights of
/// its three faces' ends, and each face's half width.
const OH_D: [f32; 4] = [2.80, 2.98, 3.56, 3.84];
const OH_H: [f32; 4] = [6.66, 6.80, 7.06, 7.16];
const OH_W: [f32; 3] = [0.46, 0.50, 0.50];
fn oh_face(k: usize) -> (Face, f32) {
    let (a, b) = (p(0.0, OH_D[k], OH_H[k]), p(0.0, OH_D[k + 1], OH_H[k + 1]));
    (Face::new((a + b) * 0.5, Vec3::X, b - a), (b - a).length() * 0.5)
}
fn oh_h(d: f32) -> f32 {
    let k = if d < OH_D[1] { 0 } else if d < OH_D[2] { 1 } else { 2 };
    let t = ((d - OH_D[k]) / (OH_D[k + 1] - OH_D[k])).clamp(0.0, 1.0);
    OH_H[k] + (OH_H[k + 1] - OH_H[k]) * t
}
/// The roof escape hatch (AC 2-8-0): its stations and how far right of the centreline.
const HATCH_D: [f32; 2] = [3.88, 4.38];
const HATCH_X: [f32; 2] = [0.04, 0.56];

// ---------------------------------------------------------------- the skin, the lining, the glazing

fn radial(q: Vec3) -> Vec3 {
    Vec3::new(q.x, q.y - section(q.z).mid, 0.0).try_normalize().unwrap_or(Vec3::Y)
}
/// The point `inset` inside the skin, in from its point nearest q.
fn lin_pt(q: Vec3, inset: f32) -> Vec3 {
    let s = to_skin(q);
    s - radial(s) * inset
}
/// The lining's half width at station z, height y; its height x out.
fn lin_x(z: f32, y: f32) -> f32 {
    (skin_half_width(z, y) - INSET).max(0.0)
}
fn lin_top(z: f32, x: f32) -> f32 {
    skin_height(z, x, true) - INSET
}

/// The six openings (the windshield panes, the lateral and the aft lateral
/// windows), and each one's outline unrolled on the skin: (station, angle round the section).
struct Glaze {
    rings: Vec<Vec<Vec3>>,
    unrolled: Vec<Vec<Vec2>>,
}
fn unroll(q: Vec3) -> Vec2 {
    Vec2::new(q.z + CG_D, (q.y - section(q.z).mid).atan2(q.x))
}
fn glaze() -> &'static Glaze {
    static G: OnceLock<Glaze> = OnceLock::new();
    G.get_or_init(|| {
        let rings = vec![
            windshield_outline(-1.0), windshield_outline(1.0),
            side_window_outline(-1.0, 0), side_window_outline(1.0, 0),
            side_window_outline(-1.0, 1), side_window_outline(1.0, 1),
        ];
        let unrolled = rings.iter().map(|r| r.iter().map(|&q| unroll(q)).collect()).collect();
        Glaze { rings, unrolled }
    })
}
fn ring_dist(r: &[Vec3], q: Vec3) -> f32 {
    let n = r.len();
    (0..n).map(|i| {
        let (a, b) = (r[i], r[(i + 1) % n]);
        let e = b - a;
        let t = ((q - a).dot(e) / e.length_squared().max(1e-12)).clamp(0.0, 1.0);
        (a + e * t - q).length()
    }).fold(f32::MAX, f32::min)
}
/// Signed distance (m, about: negative in an opening) from a point of the skin to the glazing.
fn glaze_sd(q: Vec3) -> f32 {
    let g = glaze();
    let u = unroll(q);
    let inside = g.unrolled.iter().any(|r| sd_poly(u, r) < 0.0);
    let dist = g.rings.iter().map(|r| ring_dist(r, q)).fold(f32::MAX, f32::min);
    if inside { -dist } else { dist }
}
/// How far from the openings other than `k` a point is.
fn other_dist(k: usize, q: Vec3) -> f32 {
    glaze().rings.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, r)| ring_dist(r, q)).fold(f32::MAX, f32::min)
}
fn nearest_ring(q: Vec3) -> usize {
    let g = glaze();
    (0..g.rings.len()).min_by(|&x, &y| ring_dist(&g.rings[x], q).total_cmp(&ring_dist(&g.rings[y], q))).unwrap()
}
/// How wide the trim round the opening nearest q is (m): half way to the
/// next opening at the posts, 5 cm elsewhere.
fn trim_w(q: Vec3) -> f32 {
    (other_dist(nearest_ring(q), q) * 0.5 - 0.002).clamp(0.012, 0.05)
}
/// How far from the openings the lining is cut away: its edge under the trim.
fn cut_at(q: Vec3) -> f32 {
    (trim_w(q) - 0.008).max(0.004)
}
/// Turn the normals of the vertices from `from` on to face the point `toward(p)` gives.
fn face_to(m: &mut Mesh, from: usize, toward: impl Fn(Vec3) -> Vec3) {
    for v in &mut m.v[from..] {
        let q = Vec3::from(v.pos);
        if Vec3::from(v.nrm).dot(toward(q) - q) < 0.0 {
            v.nrm = (-Vec3::from(v.nrm)).into();
        }
    }
}
/// A point on the fuselage's axis level with q: what the lining faces.
fn axis_of(q: Vec3) -> Vec3 {
    Vec3::new(0.0, section(q.z).mid, q.z)
}
/// The windshield's sill seen from above: the station and height it runs along at |x|.
fn sill(x: f32) -> (f32, f32) {
    static S: OnceLock<Vec<Vec3>> = OnceLock::new();
    let s = S.get_or_init(|| {
        let ring = windshield_outline(1.0);
        // (the lower edge: for each x the lowest point of the outline)
        let mut v: Vec<Vec3> = Vec::new();
        for k in 0..=48 {
            let x = 0.065 + (WINDSHIELD[1][0] - 0.065) * k as f32 / 48.0;
            let lo = ring.iter().filter(|q| (q.x - x).abs() < 0.02).min_by(|a, b| a.y.total_cmp(&b.y));
            if let Some(q) = lo {
                v.push(Vec3::new(x, q.y + CG_H, q.z + CG_D));
            }
        }
        v
    });
    let x = x.abs();
    match s.iter().position(|q| q.x >= x) {
        Some(0) => (s[0].z, s[0].y),
        Some(i) => {
            let (a, b) = (s[i - 1], s[i]);
            let t = (x - a.x) / (b.x - a.x).max(1e-6);
            (a.z + (b.z - a.z) * t, a.y + (b.y - a.y) * t)
        }
        None => { let l = s.last().unwrap(); (l.z, l.y) }
    }
}

pub fn build(b: &mut Builder) {
    let mut l = Mesh::default();
    lining(&mut l);
    floor_and_bulkheads(&mut l);
    b.fixed("flight deck lining", G_ENGINE, l);
    // (The window trims cast no occlusion: they would darken the lining
    // under them, and that shows as a stepped shadow past their edges.)
    let mut t = Mesh::default();
    trims(&mut t);
    let k = b.fixed("window trims", G_ENGINE, t);
    b.pieces[k].occluder = false;

    let mut m = Mesh::default();
    main_panel(&mut m);
    glareshield(&mut m, b);
    b.fixed("instrument panel", G_ENGINE, m);

    let mut c = Mesh::default();
    pedestal(&mut c);
    b.fixed("pedestal", G_ENGINE, c);

    // ("flight deck panels": a solid part the mouse cannot click through, cockpit::blockers)
    let mut o = Mesh::default();
    overhead(&mut o);
    b.fixed("flight deck panels", G_ENGINE, o);

    let mut s = Mesh::default();
    side_consoles(&mut s);
    b.fixed("consoles", G_ENGINE, s);

    let mut st = Mesh::default();
    for sx in [-1.0f32, 1.0] {
        seat(&mut st, sx);
    }
    b.fixed("crew seats", G_ENGINE, st);

    controls(b);
}

// ---------------------------------------------------------------- lining, window trims, floor

fn lining(m: &mut Mesh) {
    let (nz, na) = (150usize, 260usize);
    let mut rows: Vec<Vec<SP>> = Vec::new();
    // Each vertex: 0 kept, 1 moved onto the cut's edge, 2 deep in an opening (dropped).
    let mut state: Vec<u8> = Vec::new();
    for i in 0..=nz {
        let z = bz(D_FWD + (D_AFT - D_FWD) * i as f32 / nz as f32);
        // Round from the floor on the right over the crown to the floor on the left.
        let (mut lo, mut hi) = (-FRAC_PI_2, FRAC_PI_2);
        for _ in 0..30 {
            let a = (lo + hi) * 0.5;
            if skin_point(z, a, 0.0).y < FLOOR_Y - 0.02 { lo = a } else { hi = a }
        }
        let a0 = (lo + hi) * 0.5;
        let mut row = Vec::new();
        let mut arc = 0.0;
        let mut prev = Vec3::ZERO;
        for j in 0..=na {
            let a = a0 + (PI - 2.0 * a0) * j as f32 / na as f32;
            let mut q = skin_point(z, a, 0.0);
            // Near an opening, the vertex slides along the skin onto the
            // cut's edge, so the edge is smooth.
            let (sd, cut) = (glaze_sd(q), cut_at(q));
            let st = if sd >= cut { 0 } else if sd > cut - 0.045 { 1 } else { 2 };
            if st == 1 {
                for _ in 0..4 {
                    let (sd, cut) = (glaze_sd(q), cut_at(q));
                    if (sd - cut).abs() < 0.0005 {
                        break;
                    }
                    let e = 0.003;
                    let f = |p: Vec3| glaze_sd(to_skin(p));
                    let g = Vec3::new(f(q + Vec3::X * e) - f(q - Vec3::X * e), f(q + Vec3::Y * e) - f(q - Vec3::Y * e), f(q + Vec3::Z * e) - f(q - Vec3::Z * e)) / (2.0 * e);
                    let nr = radial(q);
                    let gt = g - nr * g.dot(nr);
                    if gt.length_squared() < 1e-6 {
                        break;
                    }
                    q = to_skin(q + gt * ((cut - sd) / gt.length_squared()));
                }
            }
            let l = q - radial(q) * INSET;
            if j > 0 {
                arc += (l - prev).length();
            }
            prev = l;
            row.push((l, [z, arc], 0.0));
            state.push(st);
        }
        rows.push(row);
    }
    let mut g = Mesh::default();
    g.grid(&LINER, &rows, false, false);
    face_to(&mut g, 0, axis_of);
    // The light blue-grey lining, a darker band low on the walls by the floor;
    // the escape hatch's panel a shade apart.
    for v in &mut g.v {
        let (x, h, d) = (v.pos[0], v.pos[1] + CG_H, v.pos[2] + CG_D);
        let mut c = LINER.col.lerp(LINER_DK.col, smoothstep(5.45, 5.25, h));
        if (HATCH_D[0]..HATCH_D[1]).contains(&d) && (HATCH_X[0]..HATCH_X[1]).contains(&x) && h > 7.2 {
            c *= 0.93;
        }
        v.col = [c.x, c.y, c.z, 1.0];
    }
    // Leave out the triangles with a corner deep in an opening, or all three on the cut's edge.
    g.i = g.i.chunks(3).filter(|t| t.iter().all(|&k| state[k as usize] < 2) && t.iter().any(|&k| state[k as usize] == 0)).flatten().copied().collect();
    m.append(&g);
}

/// A closed ring resampled every `step` metres, back on the skin.
fn resample(r: &[Vec3], step: f32) -> Vec<Vec3> {
    let n = r.len();
    let mut out = Vec::new();
    for i in 0..n {
        let (a, b) = (r[i], r[(i + 1) % n]);
        let k = ((b - a).length() / step).ceil().max(1.0) as usize;
        for j in 0..k {
            out.push(to_skin(a.lerp(b, j as f32 / k as f32)));
        }
    }
    out
}

/// The moulded trim round each opening: a rubber seal against the glass, the
/// reveal in from the skin to the lining, a rounded surround over the
/// lining's cut edge; where two openings are close (the posts) the surrounds
/// meet half way.
fn trims(m: &mut Mesh) {
    let g = glaze();
    for k in 0..g.rings.len() {
        let ring = resample(&g.rings[k], 0.012);
        let n = ring.len();
        let sd = |q: Vec3| glaze_sd(to_skin(q));
        let mut seal: Vec<Vec<SP>> = Vec::new();
        let mut trim: Vec<Vec<SP>> = Vec::new();
        let mut arc = 0.0;
        for i in 0..=n {
            let q = ring[i % n];
            if i > 0 {
                arc += (q - ring[i - 1]).length();
            }
            let nr = radial(q);
            let e = 0.004;
            let gv = Vec3::new(sd(q + Vec3::X * e) - sd(q - Vec3::X * e), sd(q + Vec3::Y * e) - sd(q - Vec3::Y * e), sd(q + Vec3::Z * e) - sd(q - Vec3::Z * e));
            let gt = (gv - nr * gv.dot(nr)).normalize_or_zero();
            let w = (other_dist(k, q) * 0.5 - 0.002).clamp(0.012, 0.05);
            let at = |a: f32, inset: f32| lin_pt(q + gt * a, inset);
            // Keep the inner seal behind the recessed pane along the whole lip.
            seal.push(vec![(at(-0.006, 0.018), [arc, 0.0], 0.0), (at(-0.001, 0.020), [arc, 0.004], 0.0), (at(0.002, 0.022), [arc, 0.008], 0.0)]);
            trim.push(vec![
                (at(0.002, 0.022), [arc, 0.0], 0.0),
                (at(0.006, INSET - 0.005), [arc, 0.03], 0.0),
                (at(0.013, INSET - 0.009), [arc, 0.04], 0.0),
                (at(w * 0.6, INSET - 0.010), [arc, 0.04 + w * 0.6], 0.0),
                (at(w - 0.003, INSET - 0.009), [arc, 0.04 + w], 0.0),
                (at(w, INSET - 0.003), [arc, 0.05 + w], 0.0),
                (at(w + 0.002, INSET + 0.001), [arc, 0.06 + w], 0.0),
            ]);
        }
        for (rows, mm) in [(seal, SEAL), (trim, TRIM)] {
            let start = m.v.len();
            m.grid(&mm, &rows, false, false);
            face_to(m, start, axis_of);
        }
    }
}

fn floor_and_bulkheads(m: &mut Mesh) {
    let fl = FLOOR_Y;
    let s0 = m.v.len();
    m.patch(&CARPET, 44, 14, false, |u, v| {
        let z = bz(D_FWD + 0.005 + (D_AFT - D_FWD - 0.01) * u);
        let x = (v * 2.0 - 1.0) * (lin_x(z, fl) + 0.01);
        (Vec3::new(x, fl, z), [x, z], 0.0)
    });
    face_to(m, s0, |q| q + Vec3::Y);
    // Seat tracks either side of each seat.
    for sx in [-1.0f32, 1.0] {
        for dx in [-0.15f32, 0.15] {
            m.rbox_lod(&ALU.pat(pat::KNURL), p(sx * SEAT_X + dx, 3.20, FL + 0.006), Vec3::new(0.014, 0.006, 0.40), 0.002, Quat::IDENTITY);
        }
    }
    // The wall ahead of the pedals, up under the panel.
    let zf = bz(D_FWD);
    let s0 = m.v.len();
    m.patch(&LINER_DK, 12, 8, false, |u, v| {
        let y = fl - 0.02 + (by(5.80) - fl + 0.02) * v;
        (Vec3::new((u * 2.0 - 1.0) * (lin_x(zf, y) + 0.01), y, zf), [u, y], 0.0)
    });
    face_to(m, s0, |q| q + Vec3::Z);
    // The bulkhead behind, with the cockpit door.
    let za = bz(D_AFT) - 0.002;
    let s0 = m.v.len();
    m.patch(&LINER, 16, 12, false, |u, v| {
        let y = fl - 0.02 + (lin_top(za, 0.0) + 0.025 - fl + 0.02) * v;
        (Vec3::new((u * 2.0 - 1.0) * (lin_x(za, y) + 0.02), y, za), [u, y], 0.0)
    });
    face_to(m, s0, |q| q - Vec3::Z);
    // The reinforced cockpit door: its frame, the viewer, the handle and the
    // keypad's lights beside it.
    let d = Face::new(p(0.0, D_AFT - 0.006, FL + 1.00), -Vec3::X, Vec3::Y);
    m.rbox_lod(&mt(mat::PLASTIC, 0.30, 0.345, 0.39), d.at_h(0.0, 0.0, 0.006), Vec3::new(0.40, 0.98, 0.006), 0.004, d.rot());
    let frame = [d.at_h(-0.42, -1.00, 0.004), d.at_h(-0.42, 1.00, 0.004), d.at_h(0.42, 1.00, 0.004), d.at_h(0.42, -1.00, 0.004)];
    m.tube(&TRIM, &frame, &|_| 0.016, 8, false);
    m.rbox_lod(&mt(mat::ALU, 0.62, 0.63, 0.65), d.at_h(0.33, 0.02, 0.022), Vec3::new(0.012, 0.060, 0.012), 0.006, d.rot());
    m.disc(&mt(mat::GLASS, 0.0, 0.0, 0.0), d.at_h(0.0, 0.58, 0.0135), d.n(), Vec3::Y, 0.020, 18);
    rect(m, &legend_mat(style::PLACARD, 0, Vec3::new(0.80, 0.79, 0.75)), d.at_h(0.0, 0.30, 0.0125), d.ax, d.ay, 0.08, 0.05);
    // The two observer seats folded against the bulkhead either side of the door.
    for sx in [-1.0f32, 1.0] {
        let j = Face::new(p(sx * 0.78, D_AFT - 0.006, FL + 0.80), -Vec3::X, Vec3::Y);
        m.rbox_lod(&SEAT_FAB, j.at_h(0.0, 0.12, 0.04), Vec3::new(0.20, 0.30, 0.04), 0.03, j.rot());
        m.rbox_lod(&SEAT_SHELL, j.at_h(0.0, -0.24, 0.06), Vec3::new(0.21, 0.07, 0.06), 0.02, j.rot());
        m.rbox_lod(&HEADREST, j.at_h(0.0, 0.58, 0.04), Vec3::new(0.12, 0.08, 0.04), 0.03, j.rot());
    }
    // The roof escape hatch: its frame round the panel, the handle, the
    // escape rope's stowage beside it.
    let hz = |d: f32, x: f32| { let q = p(x, d, 0.0); Vec3::new(x, lin_top(q.z, x) - 0.004, q.z) };
    let corners = [hz(HATCH_D[0], HATCH_X[0]), hz(HATCH_D[0], HATCH_X[1]), hz(HATCH_D[1], HATCH_X[1]), hz(HATCH_D[1], HATCH_X[0])];
    let mut edge = Vec::new();
    for k in 0..4 {
        for j in 0..8 {
            let (a, c) = (corners[k], corners[(k + 1) % 4]);
            let q = a.lerp(c, j as f32 / 8.0);
            edge.push(Vec3::new(q.x, lin_top(q.z, q.x) - 0.006, q.z));
        }
    }
    edge.push(edge[0]);
    m.tube(&TRIM, &edge, &|_| 0.012, 8, false);
    let hc = hz((HATCH_D[0] + HATCH_D[1]) * 0.5, (HATCH_X[0] + HATCH_X[1]) * 0.5);
    m.rbox_lod(&mt(mat::PLASTIC, 0.12, 0.13, 0.14), hc - Vec3::Y * 0.02, Vec3::new(0.09, 0.015, 0.025), 0.01, Quat::IDENTITY);
    m.rbox_lod(&RED, hc - Vec3::Y * 0.04, Vec3::new(0.07, 0.01, 0.012), 0.006, Quat::IDENTITY);
    let rope = hz(HATCH_D[1] + 0.10, 0.30);
    m.rbox_lod(&mt(mat::PLASTIC, 0.22, 0.25, 0.28), rope - Vec3::Y * 0.03, Vec3::new(0.10, 0.03, 0.06), 0.015, Quat::IDENTITY);
    rect(m, &legend_mat(style::RED_PLACARD, sid("ESCAPE ROPE"), Vec3::new(0.22, 0.25, 0.28)), rope - Vec3::Y * 0.0605, Vec3::X, Vec3::Z, 0.06, 0.012);
}

// ---------------------------------------------------------------- what sits on a panel

/// A printed legend in white on the panel, glyph height `h` (pieces of at most 15 glyphs).
fn word(m: &mut Mesh, f: &Face, u: f32, v: f32, h: f32, s: &str) {
    word_on(m, f, u, v, h, s, PANEL_COL);
}
fn word_on(m: &mut Mesh, f: &Face, u: f32, v: f32, h: f32, s: &str, col: Vec3) {
    if s.is_empty() {
        return;
    }
    let len = s.chars().count();
    if len > 15 {
        let left = u - (len as f32 * 1.45 - 0.45) * 0.25 * h;
        let mut start = 0;
        for piece in split15(s) {
            let n = piece.chars().count() as f32;
            word_on(m, f, left + (start as f32 * 1.45 + (n * 1.45 - 0.45) * 0.5) * 0.5 * h, v, h, piece, col);
            start += piece.chars().count() + 1;
        }
        return;
    }
    let n = len.max(1) as f32;
    let hw = (n * 1.45 - 0.45) * h * 0.25 + h * 0.3;
    rect(m, &legend_mat(style::TEXT, sid(s), col), f.at_h(u, v, 0.0004), f.ax, f.ay, hw, h * 0.72);
}
fn split15(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut a = 0;
    let mut last = 0;
    for (i, c) in s.char_indices().chain([(s.len(), ' ')]) {
        if c != ' ' {
            continue;
        }
        if s[a..i].chars().count() > 15 && last > a {
            out.push(&s[a..last]);
            a = last + 1;
        }
        last = i;
    }
    out.push(&s[a..]);
    out
}
/// An '&' of glyph height h centred at (u, v), in strokes of white paint.
fn ampersand(m: &mut Mesh, f: &Face, u: f32, v: f32, h: f32) {
    const SEG: [[f32; 4]; 9] = [[0.95, 0.0, 0.25, 1.45], [0.25, 1.45, 0.35, 1.9], [0.35, 1.9, 0.6, 1.9], [0.6, 1.9, 0.7, 1.6], [0.7, 1.6, 0.1, 0.8], [0.1, 0.8, 0.1, 0.3], [0.1, 0.3, 0.35, 0.0], [0.35, 0.0, 0.6, 0.0], [0.6, 0.0, 0.95, 0.6]];
    let s = h * 0.5;
    for [x0, y0, x1, y1] in SEG {
        let (a, b) = (Vec2::new(x0 - 0.5, y0 - 1.0) * s, Vec2::new(x1 - 0.5, y1 - 1.0) * s);
        let c = (a + b) * 0.5;
        let d = b - a;
        let rot = f.rot() * Quat::from_rotation_z(d.y.atan2(d.x));
        m.rbox_lod(&hp::INK, f.at_h(u + c.x, v + c.y, 0.0004), Vec3::new(d.length() * 0.5 + s * 0.09, s * 0.09, 0.0002), 0.0, rot);
    }
}
/// A name printed on the panel, as small as it must be to fit `room` (m) across.
fn label(m: &mut Mesh, f: &Face, u: f32, v: f32, room: f32, s: &str) {
    if s.is_empty() {
        return;
    }
    let n = s.chars().count() as f32;
    word(m, f, u, v, (room * 0.47 / ((n * 1.45 - 0.45) * 0.25 + 0.3)).min(LEGEND_H), s);
}
/// A panel's title, larger than the names under it (as Airbus prints them).
fn title(m: &mut Mesh, f: &Face, u: f32, v: f32, room: f32, s: &str) {
    if s.is_empty() {
        return;
    }
    let n = s.chars().count() as f32;
    word(m, f, u, v, (room * 0.47 / ((n * 1.45 - 0.45) * 0.25 + 0.3)).min(TITLE_H), s);
}
/// The printed legends' largest glyph heights: Airbus's panel legends are
/// about 3 mm, titles about 4 mm (est. from photographs P1/P2 against the
/// 15 mm pushbutton caps); read from the seat at 0.6-1.0 m.
const LEGEND_H: f32 = 0.0034;
const TITLE_H: f32 = 0.0042;
/// A panel plate standing proud with a quarter-turn fastener in each corner;
/// its face is 4.3 mm up.
fn plate(m: &mut Mesh, f: &Face, u0: f32, v0: f32, u1: f32, v1: f32, seed: f32) {
    let (cu, cv) = ((u0 + u1) * 0.5, (v0 + v1) * 0.5);
    let (hu, hv) = ((u1 - u0) * 0.5 - 0.0007, (v1 - v0) * 0.5 - 0.0007);
    m.rbox_lod(&PANEL, f.at_h(cu, cv, 0.0015), Vec3::new(hu, hv, 0.0028), 0.0012, f.rot());
    if hu > 0.02 && hv > 0.012 {
        for (k, (du, dv)) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].iter().enumerate() {
            m.screw(&SCREW_G, f.at_h(cu + du * (hu - 0.0045), cv + dv * (hv - 0.0045), 0.0044), f.n(), 0.0020, seed + k as f32);
        }
    }
}
/// The plate's face, for what sits on it.
fn on(f: &Face) -> Face {
    f.sub(0.0, 0.0, 0.0043)
}
/// The A350's cap legends (deck350.wgsl `legend350`, styles 11-15 on this aircraft).
mod cap {
    /// A printed legend on a pushbutton's cap (unlit: the dark cockpit).
    pub const PB: u32 = 11;
    /// MASTER WARN (red) and MASTER CAUT (amber), lit from the simulated
    /// state (deck350.wgsl `master350`).
    pub const WARN: u32 = 12;
    pub const CAUT: u32 = 13;
    /// Lit white while the aircraft is powered (a released pushbutton's OFF).
    pub const LIT_W: u32 = 14;
    /// The overhead's mimic lines, lit green while powered (string 0: the whole quad).
    pub const MIMIC: u32 = 15;
}
/// An Airbus square pushbutton: a dark cap in its bezel with the two-part
/// legend (upper and lower halves, "" for none), unlit.
fn pb(m: &mut Mesh, f: &Face, u: f32, v: f32, hw: f32, top: &str, bot: &str) {
    m.rbox_lod(&hp::BEZEL, f.at_h(u, v, 0.0025), Vec3::new(hw + 0.0018, hw + 0.0018, 0.0025), 0.0010, f.rot());
    m.rbox_lod(&KEY, f.at_h(u, v, 0.0055), Vec3::new(hw, hw, 0.0030), 0.0010, f.rot());
    cap_legends(m, f, u, v, hw, top, bot, 0.0086);
}
fn cap_legends(m: &mut Mesh, f: &Face, u: f32, v: f32, hw: f32, top: &str, bot: &str, h: f32) {
    for (s, dv) in [(top, 0.45f32), (bot, -0.45)] {
        if !s.is_empty() {
            rect(m, &legend_mat(cap::PB, sid(s), KEY.col), f.at_h(u, v + dv * hw, h), f.ax, f.ay, hw * 0.92, hw * 0.42);
        }
    }
}
/// A key with its legend (`style::KEY`; "" a blank).
fn key(m: &mut Mesh, f: &Face, u: f32, v: f32, hw: f32, hh: f32, s: &str) {
    m.rbox_lod(&KEY, f.at_h(u, v, 0.0022), Vec3::new(hw, hh, 0.0022), 0.0010, f.rot());
    rect(m, &legend_mat(style::KEY, if s.is_empty() { 0 } else { sid(s) }, KEY.col), f.at_h(u, v, 0.0046), f.ax, f.ay, hw * 0.88, hh * 0.80);
}
/// An Airbus rotary selector: a light grey skirt and a bar knob with its index line.
fn selector(m: &mut Mesh, f: &Face, u: f32, v: f32, r: f32, angle: f32) {
    let c = f.at(u, v);
    let n = f.n();
    m.lathe(&KNOB_G, c, n, &[[r * 1.25, 0.0], [r * 1.25, r * 0.25], [r * 1.05, r * 0.32], [0.0, r * 0.34]], 18, false);
    let rot = f.rot() * Quat::from_rotation_z(angle);
    m.rbox_lod(&KNOB_G, c + n * (r * 0.75) + rot * Vec3::ZERO, Vec3::new(r * 0.38, r * 1.15, r * 0.42), r * 0.2, rot);
    m.rbox_lod(&hp::INK, c + n * (r * 1.175) + rot * Vec3::new(0.0, r * 0.6, 0.0), Vec3::new(r * 0.07, r * 0.45, 0.0002), 0.0001, rot);
}
/// A round light grey knob (FCU, EFIS, rheostats), knurled, with its pointer.
fn knob(m: &mut Mesh, f: &Face, u: f32, v: f32, r: f32, seed: f32) {
    let c = f.at(u, v);
    let n = f.n();
    m.lathe(&KNOB_G.pat(pat::KNURL), c, n, &[[r * 1.2, 0.0], [r * 1.2, r * 0.25], [r, r * 0.35], [r, r * 1.3], [r * 0.88, r * 1.45], [0.0, r * 1.48]], 18, false);
    let a = (hash(seed) - 0.5) * 2.4;
    let rot = f.rot() * Quat::from_rotation_z(a);
    m.rbox_lod(&mt(mat::PLASTIC, 0.05, 0.05, 0.055), c + n * (r * 1.48) + rot * Vec3::new(0.0, r * 0.45, 0.0), Vec3::new(r * 0.09, r * 0.38, 0.0003), 0.0001, rot);
}
/// The overhead's INT LT panel (`overhead`): the OVHD INTEG LT knob, which
/// stands for the panels' integral lighting (turned clockwise from OFF), and
/// the DOME switch, forward for on (the real one has BRT, DIM and OFF).
const INT_LT_U0: f32 = 0.330;
const INT_LT_DU: f32 = 0.045;
fn int_lt(b: &mut Builder, g: &Face) {
    let mut km = Mesh::default();
    knob(&mut km, g, INT_LT_U0, 0.002, 0.0070, 133.0);
    let k = b.add("integral light knob", G_ENGINE, km, Anim::hinge(Drive::new(Input::PanelLights, -2.0)), g.at(INT_LT_U0, 0.002), g.n(), None);
    b.pieces[k].hotspot = Some(Hotspot::click(g.n() * 0.009, 0.010, "panel_lights"));
    let c = g.at(INT_LT_U0 + 2.0 * INT_LT_DU, 0.004);
    let mut lm = Mesh::default();
    lm.lathe(&CHROME, c, g.n(), &[[0.0048, 0.0], [0.0048, 0.0016], [0.0036, 0.0020], [0.0036, 0.0040], [0.0, 0.0042]], 8, false);
    let tip = c + g.n() * 0.0150;
    lm.tube(&CHROME, &[c + g.n() * 0.004, tip], &|t| 0.0016 + 0.0006 * t, 8, true);
    lm.dome(&CHROME, tip, g.n(), 0.0023, 0.0018, 8, 0.0);
    let k = b.add("dome light switch", G_ENGINE, lm, Anim::hinge(Drive::new(Input::DomeLight, 0.90).offset(-0.45)), c, g.ax, None);
    b.pieces[k].hotspot = Some(Hotspot::click(g.n() * 0.012, 0.011, "dome_light"));
}

/// A metal toggle switch, its lever up (+v) or down.
fn toggle(m: &mut Mesh, f: &Face, u: f32, v: f32, up: bool) {
    hp::toggle(m, f, u, v, up);
}
/// A small round pushbutton.
fn rbtn(m: &mut Mesh, f: &Face, u: f32, v: f32, r: f32) {
    m.lathe(&hp::BEZEL, f.at(u, v), f.n(), &[[r * 1.4, 0.0], [r * 1.4, r * 0.3], [r, r * 0.35], [r, r * 0.9], [r * 0.85, r * 1.05], [0.0, r * 1.08]], 14, false);
}
/// A guard over a pushbutton or switch: red, or striped yellow and black.
fn guard(m: &mut Mesh, f: &Face, u: f32, v: f32, hw: f32, hazard: bool) {
    let col = if hazard { hp::stripes(0.005, false) } else { RED };
    for s in [-1.0f32, 1.0] {
        m.rbox_lod(&col, f.at_h(u + s * (hw + 0.003), v, 0.007), Vec3::new(0.0014, hw + 0.002, 0.007), 0.0006, f.rot());
    }
    m.rbox_lod(&col, f.at_h(u, v + hw + 0.003, 0.0125), Vec3::new(hw + 0.0044, 0.0014, 0.0015), 0.0006, f.rot());
}
/// A small readout window (a `screen` id).
fn readout(m: &mut Mesh, f: &Face, u: f32, v: f32, id: f32) {
    let [hw, hh] = screen::HALF[(id - 100.0) as usize];
    m.rbox_lod(&MASK, f.at_h(u, v, 0.0008), Vec3::new(hw + 0.0025, hh + 0.0025, 0.0010), 0.0008, f.rot());
    screen_quad(m, &mt(mat::DISPLAY, 0.0, 0.0, 0.0).x(id), f.at_h(u, v, 0.0019), f.ax, f.ay, hw, hh);
}
/// A panel plate under its title with rows of controls, laid out as the
/// photographs show the real one. Rows run from the title down (on the
/// overhead, aft to forward), each with a caption ("" for none) and its
/// controls left to right:
/// - "NAME": a pushbutton with FAULT / OFF on its cap, its name above;
/// - "NAME/ON": a pushbutton for a system normally off (ON on its cap);
/// - "NAME/AVAIL": AVAIL over ON (the APU's START, EXT PWR);
/// - "*NAME": a rotary selector, "@NAME" a round knob, "^NAME" a toggle;
/// - "!NAME": a red-guarded pushbutton;
/// - "-": a gap.
fn panel(m: &mut Mesh, f: &Face, u0: f32, v0: f32, u1: f32, v1: f32, seed: f32, name: &str, rows: &[(&str, &[&str])]) {
    plate(m, f, u0, v0, u1, v1, seed);
    let g = on(f);
    let mut top = v1;
    if !name.is_empty() {
        title(m, &g, (u0 + u1) * 0.5, v1 - 0.0058, (u1 - u0) * 0.8, name);
        top -= 0.009;
    }
    let rh = (top - v0) / rows.len().max(1) as f32;
    for (r, (caption, items)) in rows.iter().enumerate() {
        let cv = top - (r as f32 + 0.5) * rh - 0.002;
        if !caption.is_empty() {
            label(m, &g, (u0 + u1) * 0.5, cv + rh * 0.5 - 0.003, (u1 - u0) * 0.8, caption);
        }
        let n = items.len().max(1);
        let pitch = ((u1 - u0 - 0.008) / n as f32).min(0.034);
        let start = (u0 + u1) * 0.5 - (n as f32 - 1.0) * pitch * 0.5;
        let hw = (pitch * 0.5 - 0.004).clamp(0.0045, 0.0085).min(rh * 0.30);
        for (i, it) in items.iter().enumerate() {
            let x = start + i as f32 * pitch;
            if *it == "-" {
                continue;
            }
            let (kind, name) = match it.chars().next() {
                Some(c @ ('*' | '@' | '^' | '!')) => (c, &it[1..]),
                _ => (' ', &it[..]),
            };
            match kind {
                '*' => selector(m, &g, x, cv - 0.002, hw * 0.85, (hash(seed + i as f32) - 0.5) * 1.4),
                '@' => knob(m, &g, x, cv - 0.002, hw * 0.8, seed + i as f32 * 1.7),
                '^' => toggle(m, &g, x, cv - 0.002, true),
                '!' => {
                    pb(m, &g, x, cv - 0.002, hw, "", "");
                    guard(m, &g, x, cv - 0.002, hw, false);
                }
                _ => {
                    let (nm, lg) = name.split_once('/').map(|(a, b)| (a, Some(b))).unwrap_or((name, None));
                    match lg {
                        Some("ON") => pb(m, &g, x, cv - 0.002, hw, "", "ON"),
                        Some("AVAIL") => pb(m, &g, x, cv - 0.002, hw, "AVAIL", "ON"),
                        Some(_) => pb(m, &g, x, cv - 0.002, hw, "", ""),
                        None => pb(m, &g, x, cv - 0.002, hw, "FAULT", "OFF"),
                    }
                    let _ = nm;
                }
            }
            let nm = name.split_once('/').map(|(a, _)| a).unwrap_or(name);
            label(m, &g, x, cv - 0.002 + hw + 0.0062, pitch * 0.96, nm);
        }
    }
}
/// A mimic line on the overhead, lit green while powered: from (u0, v0) to (u1, v1), straight across or along.
fn mimic(m: &mut Mesh, f: &Face, a: (f32, f32), c: (f32, f32)) {
    let (cu, cv) = ((a.0 + c.0) * 0.5, (a.1 + c.1) * 0.5);
    rect(m, &legend_mat(cap::MIMIC, 0, PANEL_COL), f.at_h(cu, cv, 0.0003), f.ax, f.ay, ((c.0 - a.0) * 0.5).abs() + 0.0007, ((c.1 - a.1) * 0.5).abs() + 0.0007);
}

/// A display unit: the case, the black mask round the screen, the screen
/// under its glass (a `screen` id), the case's screws and light sensor.
fn du(m: &mut Mesh, f: &Face, u: f32, v: f32, id: f32, seed: f32) {
    let [hx, hy] = DU_HALF;
    m.rbox_lod(&DU_BEZEL, f.at_h(u, v, 0.012), Vec3::new(hx, hy, 0.012), 0.006, f.rot());
    m.rbox_lod(&MASK, f.at_h(u, v + 0.002, 0.0242), Vec3::new(0.1625, 0.1095, 0.0006), 0.002, f.rot());
    let [sx, sy] = screen::HALF[(id - 100.0) as usize];
    screen_quad(m, &mt(mat::DISPLAY, 0.0, 0.0, 0.0).x(id), f.at_h(u, v + 0.002, 0.0250), f.ax, f.ay, sx, sy);
    for (k, (du, dv)) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].iter().enumerate() {
        m.screw(&SCREW_BLACK, f.at_h(u + du * (hx - 0.0040), v + dv * (hy - 0.0040), 0.0242), f.n(), 0.0016, seed + k as f32);
    }
    m.disc(&mt(mat::GLASS, 0.0, 0.0, 0.0), f.at_h(u + hx - 0.010, v - hy + 0.0055, 0.0243), f.n(), f.ay, 0.0018, 10);
}

// ---------------------------------------------------------------- the main instrument panel

fn main_panel(m: &mut Mesh) {
    let f = mip();
    // The middle part: the inner DUs and the ECAM with the strips between.
    let rr = |u0: f32, u1: f32| vec![Vec2::new(u1, MIP_TOP), Vec2::new(u0, MIP_TOP), Vec2::new(u0, MIP_BOT), Vec2::new(u1, MIP_BOT)];
    m.slab(&PANEL, &hp::wind(rr(-WING_U, WING_U), false), &[], f.o, f.ax, f.ay, 0.03);
    // The outer parts, turned in toward each pilot.
    for sx in [-1.0f32, 1.0] {
        let w = wing(sx);
        let (a, c) = if sx < 0.0 { (-0.445, 0.0) } else { (0.0, 0.445) };
        m.slab(&PANEL, &hp::wind(rr(a, c), false), &[], w.o, w.ax, w.ay, 0.03);
    }
    // The five upper DUs.
    du(m, &f, -INNER_U, 0.0, screen::PFD_ND_L, 1.0);
    du(m, &f, 0.0, 0.0, screen::ECAM, 2.0);
    du(m, &f, INNER_U, 0.0, screen::PFD_ND_R, 3.0);
    for (sx, id) in [(-1.0f32, screen::OIS_L), (1.0, screen::OIS_R)] {
        let w = wing(sx);
        du(m, &w, sx * 0.180, 0.0, id, 5.0 + sx);
        lateral_panel(m, &w, sx);
    }
    centre_strips(m, &f);
    lower_centre(m);
    knee_boxes(m);
}

/// The lateral panel outboard of each OIS DU (P1): MAP LT, CONSOLE LT, PEDALS
/// LT; the OIS group (its AVNCS / EFB switch, VIEW OPPOSITE).
fn lateral_panel(m: &mut Mesh, w: &Face, sx: f32) {
    let (u0, u1) = (sx * 0.356, sx * 0.440);
    let (a, c) = (u0.min(u1), u0.max(u1));
    plate(m, w, a, -0.122, c, 0.122, 60.0 + sx);
    let g = on(w);
    let cu = sx * 0.398;
    for (k, s) in ["MAP LT", "CONSOLE LT"].iter().enumerate() {
        let v = 0.090 - k as f32 * 0.048;
        knob(m, &g, cu, v - 0.006, 0.0065, 61.0 + k as f32 + sx);
        label(m, &g, cu, v + 0.012, 0.070, s);
        word(m, &g, cu - 0.020, v - 0.020, 0.0022, "OFF");
        word(m, &g, cu + 0.020, v - 0.020, 0.0022, "BRT");
    }
    label(m, &g, cu, -0.008, 0.070, "PEDALS LT");
    toggle(m, &g, cu, -0.026, true);
    // The OIS group, boxed.
    label(m, &g, cu, -0.052, 0.070, "OIS");
    toggle(m, &g, cu - sx * 0.016, -0.078, true);
    word(m, &g, cu - sx * 0.016, -0.062, 0.0022, "AVNCS");
    word(m, &g, cu - sx * 0.016, -0.096, 0.0022, "EFB");
    pb(m, &g, cu + sx * 0.016, -0.080, 0.0065, "", "");
    label(m, &g, cu + sx * 0.016, -0.101, 0.034, "VIEW OPPOSITE");
}

/// The strips either side of the ECAM DU (P1, read at 5x zoom).
fn centre_strips(m: &mut Mesh, f: &Face) {
    let g = on(f);
    // Left: the LIMIT SPD placard, AIR DATA and FMS.
    let (u0, u1) = (-0.232, -0.176);
    plate(m, f, u0, MIP_BOT + 0.004, u1, MIP_TOP - 0.004, 70.0);
    let cu = (u0 + u1) * 0.5;
    rect(m, &legend_mat(style::PLACARD, 0, Vec3::new(0.70, 0.72, 0.74)), g.at_h(cu, 0.085, 0.0006), g.ax, g.ay, 0.024, 0.036);
    word_on(m, &g, cu, 0.116, 0.0021, "LIMIT SPD", Vec3::new(0.70, 0.72, 0.74));
    label(m, &g, cu, 0.031, 0.050, "AIR DATA");
    selector(m, &g, cu, 0.008, 0.0065, 0.0);
    word(m, &g, cu - 0.019, 0.019, 0.0013, "CAPT");
    word(m, &g, cu, 0.022, 0.0013, "AUTO");
    word(m, &g, cu + 0.019, 0.019, 0.0013, "F/O");
    label(m, &g, cu, -0.030, 0.050, "FMS");
    selector(m, &g, cu, -0.053, 0.0065, 0.0);
    word(m, &g, cu - 0.019, -0.042, 0.0013, "BOTH 1");
    word(m, &g, cu, -0.039, 0.0013, "NORM");
    word(m, &g, cu + 0.019, -0.042, 0.0013, "BOTH 2");
    // Right: BRK FAN, ANTI SKID, RWY COND, A/BRK; the gear lever's gate
    // (the lever is a piece of its own).
    let (u0, u1) = (0.176, 0.232);
    plate(m, f, u0, MIP_BOT + 0.004, u1, MIP_TOP - 0.004, 71.0);
    let cu = (u0 + u1) * 0.5;
    label(m, &g, cu, 0.122, 0.040, "BRK FAN");
    pb(m, &g, cu, 0.108, 0.0062, "", "ON");
    label(m, &g, cu, 0.093, 0.040, "ANTI SKID");
    toggle(m, &g, cu, 0.080, true);
    word(m, &g, cu + 0.013, 0.071, 0.0014, "OFF");
    knob(m, &g, cu, 0.048, 0.0060, 72.0);
    word(m, &g, cu - 0.019, 0.060, 0.0013, "RWY COND");
    word(m, &g, cu + 0.017, 0.060, 0.0013, "BRAKING");
    label(m, &g, cu, 0.031, 0.040, "A/BRK");
    pb(m, &g, cu, 0.017, 0.0068, "", "ON");
    // The gate: a slot with UP and DOWN arrows beside it.
    m.rbox_lod(&MASK, g.at_h(GEAR_U, GEAR_V, 0.0002), Vec3::new(0.0055, GEAR_TRAVEL + 0.016, 0.0012), 0.002, g.rot());
    word(m, &g, cu + 0.019, GEAR_V + GEAR_TRAVEL, 0.0022, "UP");
    word(m, &g, cu + 0.019, GEAR_V - GEAR_TRAVEL, 0.0020, "DOWN");
    // (the arrows beside the slot, up and down)
    for (s, v) in [(1.0f32, GEAR_V + GEAR_TRAVEL - 0.014), (-1.0, GEAR_V - GEAR_TRAVEL + 0.014)] {
        m.rbox_lod(&hp::INK, g.at_h(cu + 0.019, v - s * 0.006, 0.0003), Vec3::new(0.0006, 0.007, 0.0002), 0.0001, g.rot());
        for k in [-1.0f32, 1.0] {
            let r = g.rot() * Quat::from_rotation_z(k * s * 0.6);
            m.rbox_lod(&hp::INK, g.at_h(cu + 0.019 + k * 0.0018, v - 0.0012 * s, 0.0003), Vec3::new(0.0005, 0.0030, 0.0002), 0.0001, r);
        }
    }
    label(m, &g, cu - 0.019, GEAR_V, 0.010, "L/G");
}
/// The gear lever's slot on the right strip (u, v of its middle, half travel).
const GEAR_U: f32 = 0.202;
const GEAR_V: f32 = -0.062;
const GEAR_TRAVEL: f32 = 0.040;

/// The centre panel under the ECAM, leaning back 40 degrees: the MFD, the
/// SFD left of it, the blank SND position right of it (F-WWYB, P1), the
/// OIS ON CENTER pushbuttons.
fn lower_centre(m: &mut Mesh) {
    let f = lower();
    let rr = vec![Vec2::new(LC_W, 0.140), Vec2::new(-LC_W, 0.140), Vec2::new(-LC_W, -0.150), Vec2::new(LC_W, -0.150)];
    m.slab(&PANEL, &hp::wind(rr, false), &[], f.o, f.ax, f.ay, 0.03);
    du(m, &f, 0.0, -0.010, screen::MFD, 9.0);
    let g = on(&f);
    // The SFD in its case, its two buttons under it and the knob at its lower right corner.
    let su = -0.226;
    plate(m, &f, -LC_W + 0.004, -0.146, -0.174, 0.136, 73.0);
    m.rbox_lod(&DU_BEZEL, g.at_h(su, 0.050, 0.008), Vec3::new(0.048, 0.050, 0.008), 0.004, g.rot());
    readout(m, &g.sub(0.0, 0.0, 0.016), su, 0.052, screen::SFD);
    knob(m, &g.sub(0.0, 0.0, 0.016), su + 0.038, 0.010, 0.0045, 74.0);
    for k in 0..2 {
        pb(m, &g, su - 0.015 + k as f32 * 0.030, -0.018, 0.0062, "", "");
    }
    label(m, &g, su, -0.040, 0.060, "CAPT OIS");
    pb(m, &g, su, -0.058, 0.0070, "", "ON");
    label(m, &g, su, -0.075, 0.060, "ON CENTER");
    // The SND position: blank on F-WWYB, with the F/O's OIS ON CENTER and DISPLAY CYCLE.
    plate(m, &f, 0.174, -0.146, LC_W - 0.004, 0.136, 75.0);
    m.rbox_lod(&PANEL_DK, g.at_h(-su, 0.050, 0.002), Vec3::new(0.048, 0.050, 0.002), 0.003, g.rot());
    label(m, &g, -su, -0.040, 0.060, "F/O OIS");
    pb(m, &g, -su, -0.058, 0.0070, "", "ON");
    label(m, &g, -su, -0.075, 0.060, "ON CENTER");
    pb(m, &g, -su, -0.110, 0.0062, "", "");
    label(m, &g, -su, -0.094, 0.060, "DISPLAY CYCLE");
}

/// Under each pilot's DUs: the OIS table's housing (its keyboard slides out
/// over the knees), the pedal adjustment handle under it.
fn knee_boxes(m: &mut Mesh) {
    let f = mip();
    let lip = f.at(0.0, MIP_BOT);
    let (d0, h0) = (lip.z + CG_D, lip.y + CG_H);
    for sx in [-1.0f32, 1.0] {
        let xs: Vec<f32> = (0..=12).map(|k| sx * (LC_W + 0.005 + (0.80 - LC_W - 0.005) * k as f32 / 12.0)).collect();
        // Its profile at x: from the panel's lip back over the top, down the front, forward under it.
        let prof = |x: f32| {
            let b = wing_back(x);
            [(d0 + b - 0.02, h0 + 0.005), (d0 + b + 0.12, h0 + 0.002), (d0 + b + 0.13, h0 - 0.012), (d0 + b + 0.13, h0 - 0.080), (d0 + b + 0.11, h0 - 0.095), (d0 + b - 0.10, h0 - 0.095)]
        };
        let rows: Vec<Vec<SP>> = xs.iter().map(|&x| prof(x).iter().enumerate().map(|(k, &(d, h))| (p(x, d, h), [x, k as f32 * 0.05], 0.0)).collect()).collect();
        let s0 = m.v.len();
        m.grid(&PANEL_DK, &rows, false, false);
        face_to(m, s0, |q| q + Vec3::new(0.0, 0.3, 0.8));
        for &x in [xs[0], xs[12]].iter() {
            let ring: Vec<Vec3> = prof(x).iter().map(|&(d, h)| p(x, d, h)).collect();
            let c = ring.iter().fold(Vec3::ZERO, |a, &q| a + q) / ring.len() as f32;
            m.fan(&PANEL_DK, c, &ring, Vec3::X * if x.abs() > 0.5 { sx } else { -sx });
        }
        // The table's front edge, a finger pull, and the pedal adjustment handle under it.
        let b = wing_back(sx * 0.55);
        let face = Face::new(p(sx * 0.55, d0 + b + 0.131, h0 - 0.045), Vec3::X, Vec3::Y);
        m.rbox_lod(&KNOB_DK, face.at_h(0.0, 0.020, 0.002), Vec3::new(0.06, 0.004, 0.003), 0.002, Quat::IDENTITY);
        let hx = sx * (LC_W + 0.06);
        let hb = p(hx, d0 + 0.10, h0 - 0.14);
        m.tube(&HANDLE, &[hb - Vec3::Y * 0.0, hb - Vec3::Y * 0.05], &|_| 0.005, 8, true);
        m.rbox_lod(&HANDLE, hb - Vec3::Y * 0.055, Vec3::new(0.030, 0.008, 0.010), 0.005, Quat::IDENTITY);
        let pf = Face::new(p(hx, d0 + wing_back(hx) + 0.1315, h0 - 0.065), Vec3::X, Vec3::Y);
        word_on(m, &pf, 0.0, 0.0, 0.0040, "FULL TO ADJUST PEDALS", PANEL_DK.col);
    }
}

// ---------------------------------------------------------------- the glareshield

fn glareshield(m: &mut Mesh, b: &mut Builder) {
    let w_end = 0.975;
    let lim = |q: Vec3| lin_x(q.z, q.y) - 0.012;
    // The face: from its foot to its top at each x, down the lateral parts and up the middle.
    let face_pt = |x: f32, t: f32| {
        let h = GS_BOT + (gs_top(x) - GS_BOT) * t;
        p(x, gs_d(x, h), h)
    };
    let s0 = m.v.len();
    m.patch(&PANEL_DK, 120, 4, false, |u, v| {
        let x = (u * 2.0 - 1.0) * w_end;
        (face_pt(x, v), [x, v], 0.0)
    });
    face_to(m, s0, |q| q + Vec3::new(0.0, 0.2, 1.0));
    // The rolled lip along its top, and the coaming forward to the windshield's sill.
    let lip: Vec<Vec3> = (0..=120).map(|k| { let x = (k as f32 / 60.0 - 1.0) * w_end; face_pt(x, 1.0) + Vec3::new(0.0, -0.002, 0.012) }).collect();
    m.tube(&GLARE, &lip, &|_| 0.012, 10, true);
    let s0 = m.v.len();
    m.patch(&GLARE, 120, 12, false, |u, v| {
        let x = (u * 2.0 - 1.0) * w_end;
        let a = face_pt(x, 1.0) + Vec3::new(0.0, 0.010, 0.004);
        let (sd, sh) = sill(x);
        let (sd, sh) = if x.abs() > WINDSHIELD[1][0] { (sd.max(a.z + CG_D - 0.25), sh) } else { (sd, sh) };
        let front = p(x, sd + 0.015, sh - 0.012);
        // (a little fuller in the middle, over the FCU)
        let q = a.lerp(front, v) + Vec3::Y * (0.012 * (v * PI).sin());
        let l = lim(q);
        (Vec3::new(q.x.clamp(-l, l), q.y, q.z), [x, v], 0.0)
    });
    face_to(m, s0, |q| q + Vec3::Y);
    // The underside, from the face's foot back to the panel's top.
    let f = mip();
    let s0 = m.v.len();
    m.patch(&PANEL_DK, 120, 2, false, |u, v| {
        let x = (u * 2.0 - 1.0) * w_end;
        let a = face_pt(x, 0.0);
        let top = if x.abs() <= WING_U { f.at_h(x, MIP_TOP, -0.004) } else {
            let w = wing(x.signum());
            let s = ((x.abs() - WING_U) / WING_ANG.to_radians().cos()).min(0.445);
            w.at_h(x.signum() * s, MIP_TOP, -0.004)
        };
        let q = a.lerp(top, v);
        let l = lim(q);
        (Vec3::new(q.x.clamp(-l, l), q.y, q.z), [x, v], 0.0)
    });
    face_to(m, s0, |q| q - Vec3::Y);
    // The ends, closed against the lining.
    for sx in [-1.0f32, 1.0] {
        let x = sx * w_end;
        let a = face_pt(x, 0.0);
        let c = face_pt(x, 1.0);
        let (sd, sh) = sill(x);
        hp::quad_to(m, &PANEL_DK, [a, c, p(x, sd.max(c.z + CG_D - 0.25) + 0.015, sh - 0.012), p(x, a.z + CG_D - 0.15, a.y + CG_H - 0.03)], Vec3::new(0.0, a.y, a.z));
    }

    // On the raised middle: the captain's EFIS CP, the FCU, the F/O's EFIS CP.
    let gm = gs_mid();
    let hh = (GS_TOP_MID - GS_BOT) * 0.5 / GS_TILT.to_radians().cos();
    plate(m, &gm, -0.168, -hh + 0.004, 0.168, hh - 0.006, 80.0);
    for sx in [-1.0f32, 1.0] {
        let (a, c) = if sx < 0.0 { (-0.386, -0.172) } else { (0.172, 0.386) };
        plate(m, &gm, a, -hh + 0.004, c, hh - 0.006, 81.0 + sx);
        efis_cp(m, b, &on(&gm), sx);
    }
    fcu(m, b, &on(&gm));
    // The lateral parts: MASTER WARN over MASTER CAUT, SIDESTICK PRIORITY,
    // CHRONO (P1); over each OIS DU the LOUDSPEAKER knob and two pushbuttons.
    let gsd = gs_side();
    let hs = (GS_TOP_SIDE - GS_BOT) * 0.5 / GS_TILT.to_radians().cos();
    for sx in [-1.0f32, 1.0] {
        let (a, c) = if sx < 0.0 { (-0.575, -0.392) } else { (0.392, 0.575) };
        plate(m, &gsd, a, -hs + 0.004, c, hs - 0.005, 84.0 + sx);
        let g = on(&gsd);
        let u = sx * 0.415;
        for (k, (st, s1, s2)) in [(cap::WARN, "MASTER", "WARN"), (cap::CAUT, "MASTER", "CAUT")].iter().enumerate() {
            let v = 0.0125 - k as f32 * 0.0255;
            m.rbox_lod(&hp::BEZEL, g.at_h(u, v, 0.003), Vec3::new(0.0125, 0.0115, 0.003), 0.001, g.rot());
            m.rbox_lod(&KEY, g.at_h(u, v, 0.006), Vec3::new(0.0110, 0.0100, 0.003), 0.001, g.rot());
            rect(m, &legend_mat(*st, sid(s1), KEY.col), g.at_h(u, v + 0.0045, 0.0092), g.ax, g.ay, 0.0095, 0.0038);
            rect(m, &legend_mat(*st, sid(s2), KEY.col), g.at_h(u, v - 0.0045, 0.0092), g.ax, g.ay, 0.0095, 0.0038);
        }
        // SIDESTICK PRIORITY: a dark lens (lit only when one side takes priority).
        let u = sx * 0.458;
        label(m, &g, u, 0.022, 0.032, "SIDESTICK");
        label(m, &g, u, 0.016, 0.032, "PRIORITY");
        m.rbox_lod(&hp::BEZEL, g.at_h(u, -0.006, 0.003), Vec3::new(0.0115, 0.0105, 0.003), 0.001, g.rot());
        m.rbox_lod(&mt(mat::GLASS, 0.02, 0.02, 0.02), g.at_h(u, -0.006, 0.0062), Vec3::new(0.0095, 0.0085, 0.0006), 0.0005, g.rot());
        let u = sx * 0.500;
        label(m, &g, u, 0.016, 0.024, "CHRONO");
        rbtn(m, &g, u, -0.004, 0.0062);
        // A blank (the HUD control panel's place when the HUD is fitted).
        m.rbox_lod(&PANEL_DK, g.at_h(sx * 0.545, 0.0, 0.0008), Vec3::new(0.022, 0.024, 0.0008), 0.002, g.rot());
        // Over the OIS DU: a PTT button with its light, LOUDSPEAKER, two pushbuttons.
        let gw = gs_wing(sx);
        let (a, c) = if sx < 0.0 { (-0.395, 0.0) } else { (0.0, 0.395) };
        plate(m, &gw, a, -hs + 0.004, c, hs - 0.005, 86.0 + sx);
        let g = on(&gw);
        rbtn(m, &g, sx * 0.040, -0.002, 0.0055);
        m.rbox_lod(&hp::GREEN_LENS, g.at_h(sx * 0.040, 0.016, 0.001), Vec3::new(0.003, 0.002, 0.001), 0.0005, g.rot());
        word(m, &g, sx * 0.040, -0.018, 0.0022, "PTT");
        knob(m, &g, sx * 0.110, -0.004, 0.0072, 87.0 + sx);
        label(m, &g, sx * 0.110, 0.019, 0.060, "LOUDSPEAKER");
        word(m, &g, sx * 0.110 - 0.017, -0.020, 0.0021, "OFF");
        word(m, &g, sx * 0.110 + 0.017, -0.020, 0.0021, "MAX");
        pb(m, &g, sx * 0.180, -0.002, 0.0080, "", "");
        pb(m, &g, sx * 0.215, -0.002, 0.0080, "", "");
        label(m, &g, sx * 0.180, 0.017, 0.030, "ATC MSG");
    }
}

/// An EFIS control panel (P1): TAXI, the baro window and knob, the ten
/// overlay pushbuttons round their legend window, the ND mode and range
/// knobs, LS and VV; the F/O's is the mirror image.
fn efis_cp(m: &mut Mesh, b: &mut Builder, g: &Face, sx: f32) {
    // (u from the outer edge in: o(a) is a metres in from it)
    let o = |a: f32| sx * (0.386 - a);
    pb(m, g, o(0.014), 0.040, 0.0050, "", "");
    word(m, g, o(0.014), 0.030, 0.0015, "TAXI");
    readout(m, g, o(0.034), 0.020, if sx < 0.0 { screen::BARO_L } else { screen::BARO_R });
    // The baro knob (a mouse target: pulled, the QNH).
    let mut k = Mesh::default();
    knob(&mut k, g, o(0.034), -0.014, 0.0085, 90.0 + sx);
    let i = b.fixed("efis baro knob", G_ENGINE, k);
    b.pieces[i].hotspot = Some(Hotspot::click(g.at_h(o(0.034), -0.014, 0.012), 0.011, "baro_qnh"));
    word(m, g, o(0.034) - 0.016, -0.002, 0.0015, "PUSH STD");
    word(m, g, o(0.034) + 0.014, -0.030, 0.0015, "PULL QNH");
    for (k, s) in ["LS", "VV"].iter().enumerate() {
        let u = o(0.012 + k as f32 * 0.020);
        pb(m, g, u, -0.044, 0.0060, "", "");
        word(m, g, u, -0.034, 0.0021, s);
    }
    // The overlay matrix: five pushbuttons above the legend window, five under it.
    let top = ["CSTR", "WPT", "VORD", "NDB", "ARPT"];
    let bot = ["VOR 1", "WX", "TERR", "TRAF", "VOR 2"];
    m.rbox_lod(&MASK, g.at_h(sx * 0.282, 0.020, 0.0008), Vec3::new(0.077, 0.0115, 0.0010), 0.0008, g.rot());
    for i in 0..5 {
        let j = if sx < 0.0 { i } else { 4 - i };
        let u = sx * 0.282 + (i as f32 - 2.0) * 0.030;
        let (ts, bs) = if sx < 0.0 { (top[j], bot[j]) } else { (top[4 - j], bot[4 - j]) };
        word_on(m, g, u, 0.026, 0.0026, ts, Vec3::new(0.01, 0.01, 0.01));
        word_on(m, g, u, 0.014, 0.0026, bs, Vec3::new(0.01, 0.01, 0.01));
        for v in [0.042f32, -0.002] {
            m.rbox_lod(&KEY, g.at_h(u, v, 0.0025), Vec3::new(0.0105, 0.0060, 0.0025), 0.001, g.rot());
            // (its chevron, down on the upper row, up on the lower)
            let dn = if v > 0.0 { -1.0f32 } else { 1.0 };
            for k in [-1.0f32, 1.0] {
                let r = g.rot() * Quat::from_rotation_z(k * dn * 0.9);
                m.rbox_lod(&hp::INK, g.at_h(u + k * 0.0022, v, 0.0051), Vec3::new(0.0028, 0.0005, 0.0002), 0.0001, r);
            }
        }
    }
    // The ND mode and range knobs, their positions round them with a green
    // LED at the selected one (ARC and 40 here).
    let modes = ["LS", "VOR", "NAV", "ARC", "PLAN"];
    let ranges = ["ZOOM", "10", "20", "40", "80", "160", "320", "640"];
    for (kk, (u, list, sel)) in [(sx * 0.322, &modes[..], 3usize), (sx * 0.232, &ranges[..], 3)].into_iter().enumerate() {
        let u = if sx > 0.0 { if kk == 0 { 0.232 } else { 0.322 } } else { u };
        let v = -0.034;
        m.lathe(&KNOB_DK, g.at(u, v), g.n(), &[[0.0125, 0.0], [0.0125, 0.0018], [0.0, 0.0018]], 18, false);
        let n = list.len();
        for (i, s) in list.iter().enumerate() {
            let a = -2.2 + 4.4 * i as f32 / (n - 1) as f32;
            let (sa, ca) = a.sin_cos();
            word(m, g, u + sa * 0.0215, v + ca * 0.0175, 0.0013, s);
            let led = if i == sel && kk == 0 { hp::GREEN_LENS } else { mt(mat::PLASTIC, 0.02, 0.02, 0.02) };
            m.disc(&led, g.at_h(u + sa * 0.0145, v + ca * 0.0145, 0.0006), g.n(), g.ay, 0.0011, 8);
        }
        if kk == 0 {
            knob(m, g, u, v, 0.0080, 92.0 + kk as f32 + sx);
        } else {
            // The range selector works the ND's range (`Plane::nd_range`): a
            // piece of its own, turning a detent a notch, its pointer and
            // the green LED beside it at the selected range.
            let r = 0.0080;
            let c = g.at(u, v);
            let mut k = Mesh::default();
            k.lathe(&KNOB_G.pat(pat::KNURL), c, g.n(), &[[r * 1.2, 0.0], [r * 1.2, r * 0.25], [r, r * 0.35], [r, r * 1.3], [r * 0.88, r * 1.45], [0.0, r * 1.48]], 18, false);
            k.rbox_lod(&mt(mat::PLASTIC, 0.05, 0.05, 0.055), c + g.n() * (r * 1.48) + g.ay * (r * 0.45), Vec3::new(r * 0.09, r * 0.38, 0.0003), 0.0001, g.rot());
            k.disc(&hp::GREEN_LENS, g.at_h(u, v + 0.0145, 0.0009), g.n(), g.ay, 0.0011, 8);
            let step = 4.4 / (n - 1) as f32;
            let i = b.add("efis range selector", G_ENGINE, k, Anim::hinge(Drive::new(Input::NdRange, -step).offset(2.2)), c, g.n(), None);
            b.pieces[i].hotspot = Some(Hotspot::wheel(g.n() * 0.008, 0.0105, "nd_range_up", "nd_range_down"));
        }
    }
}

/// The FCU (P1): SPD/HDG, the AP block, ALT/V/S, as the photograph shows it
/// left to right; knobs and buttons that work the autopilot are mouse
/// targets of their own.
fn fcu(m: &mut Mesh, b: &mut Builder, g: &Face) {
    let at = |u: f32, v: f32, h: f32| g.at_h(u, v, h);
    // A knob that is a mouse target of its own; `star`: the HDG knob's serrated bezel ring.
    let fcu_knob = |b: &mut Builder, name: &'static str, u: f32, v: f32, r: f32, star: bool, h: Hotspot| {
        let mut k = Mesh::default();
        let c = g.at(u, v);
        if star {
            for i in 0..16 {
                let a = i as f32 / 16.0 * PI * 2.0;
                let rot = g.rot() * Quat::from_rotation_z(a);
                k.rbox_lod(&KNOB_G, c + g.n() * 0.0025 + rot * Vec3::new(0.0, r * 1.38, 0.0), Vec3::new(0.0016, 0.0028, 0.0025), 0.0006, rot);
            }
        }
        k.lathe(&KNOB_G.pat(pat::KNURL), c, g.n(), &[[r * 1.25, 0.0], [r * 1.25, r * 0.3], [r, r * 0.4], [r, r * 1.35], [r * 0.85, r * 1.5], [0.0, r * 1.52]], 20, false);
        let i = b.fixed(name, G_ENGINE, k);
        b.pieces[i].hotspot = Some(h);
    };
    // A square pushbutton with its legend and the green light bar under it
    // (a `screen::FCU_LIGHT` quad); a mouse target when `id` is given.
    let fcu_pb = |m: &mut Mesh, b: &mut Builder, u: f32, v: f32, s: &str, light: Option<usize>, id: Option<&'static str>| {
        let mut k = Mesh::default();
        let (hw, hh) = (0.0085, 0.0070);
        k.rbox_lod(&hp::BEZEL, at(u, v, 0.0022), Vec3::new(hw + 0.0015, hh + 0.0015, 0.0022), 0.001, g.rot());
        k.rbox_lod(&KEY, at(u, v, 0.0045), Vec3::new(hw, hh, 0.0025), 0.0012, g.rot());
        rect(&mut k, &legend_mat(cap::PB, sid(s), KEY.col), at(u, v + 0.0018, 0.0072), g.ax, g.ay, hw * 0.9, 0.0030);
        if let Some(l) = light {
            let [lx, ly] = screen::FCU_LIGHT_HALF;
            screen_quad(&mut k, &mt(mat::DISPLAY, 0.0, 0.0, 0.0).x(screen::FCU_LIGHT + l as f32), at(u, v - 0.0035, 0.0072), g.ax, g.ay, lx, ly);
        }
        match id {
            Some(id) => {
                let i = b.fixed("fcu button", G_ENGINE, k);
                b.pieces[i].hotspot = Some(Hotspot::click(at(u, v, 0.0075), 0.0095, id));
            }
            None => m.append(&k),
        }
    };
    // The SPD/HDG block.
    for (u, s) in [(-0.140f32, "SPD MACH"), (-0.088, "TRUE MAG")] {
        rbtn(m, g, u, 0.040, 0.0040);
        word(m, g, u, 0.049, 0.0015, s);
    }
    readout(m, g, -0.112, 0.019, screen::FCU_SPD_HDG);
    fcu_knob(b, "fcu spd knob", -0.137, -0.017, 0.0105, false, Hotspot::wheel(at(-0.137, -0.017, 0.015), 0.0125, "ap_spd_up", "ap_spd_down"));
    let mut h = Hotspot::wheel(at(-0.086, -0.017, 0.015), 0.0125, "ap_hdg_right", "ap_hdg_left");
    h.click = Some("ap_hdg");
    fcu_knob(b, "fcu hdg knob", -0.086, -0.017, 0.0105, true, h);
    fcu_pb(m, b, -0.086, -0.044, "LOC", Some(3), Some("ap_nav"));
    // The middle: HDG V/S - TRK FPA, FD, AP1 AP2, A/THR.
    rbtn(m, g, 0.0, 0.040, 0.0040);
    word(m, g, -0.020, 0.044, 0.0014, "HDG V/S");
    word(m, g, 0.020, 0.044, 0.0014, "TRK FPA");
    fcu_pb(m, b, 0.0, 0.017, "FD", Some(5), None);
    fcu_pb(m, b, -0.0165, -0.011, "AP1", Some(0), Some("ap"));
    fcu_pb(m, b, 0.0165, -0.011, "AP2", Some(1), Some("ap"));
    fcu_pb(m, b, 0.0, -0.037, "A/THR", Some(2), Some("ap_at"));
    // The ALT/VS block.
    rbtn(m, g, 0.074, 0.040, 0.0040);
    word(m, g, 0.074, 0.049, 0.0015, "METRIC");
    readout(m, g, 0.112, 0.019, screen::FCU_ALT_VS);
    fcu_knob(b, "fcu alt knob", 0.080, -0.017, 0.0105, false, Hotspot::wheel(at(0.080, -0.017, 0.015), 0.0125, "ap_alt_up", "ap_alt_down"));
    m.lathe(&KNOB_DK, g.at(0.080, -0.017), g.n(), &[[0.0170, 0.0], [0.0170, 0.0022], [0.0, 0.0022]], 20, false);
    word(m, g, 0.080 - 0.018, -0.004, 0.0013, "100");
    word(m, g, 0.080 + 0.018, -0.004, 0.0013, "1000");
    let mut h = Hotspot::wheel(at(0.140, -0.017, 0.015), 0.0125, "ap_vs_up", "ap_vs_down");
    h.click = Some("ap_vs");
    fcu_knob(b, "fcu vs knob", 0.140, -0.017, 0.0105, false, h);
    word(m, g, 0.140 - 0.016, -0.002, 0.0015, "UP");
    word(m, g, 0.140 - 0.016, -0.032, 0.0015, "DN");
    fcu_pb(m, b, 0.080, -0.044, "ALT", None, Some("ap_alt"));
    fcu_pb(m, b, 0.140, -0.044, "APPR", Some(4), Some("ap_apr"));
}

// ---------------------------------------------------------------- the pedestal

/// One block of the pedestal's body between x0 and x1: its sides and its top
/// along the profile `prof` (drawing d, h from the floor forward round to the floor aft).
fn prism(m: &mut Mesh, mm: &Mat, x0: f32, x1: f32, prof: &[(f32, f32)]) {
    let c = prof.iter().fold(Vec2::ZERO, |a, &(d, h)| a + Vec2::new(d, h)) / prof.len() as f32;
    for (x, s) in [(x0, -1.0f32), (x1, 1.0)] {
        let ring: Vec<Vec3> = prof.iter().map(|&(d, h)| p(x, d, h)).collect();
        m.fan(mm, p(x, c.x, c.y), &ring, Vec3::X * s);
    }
    let xm = (x0 + x1) * 0.5;
    for k in 0..prof.len() - 1 {
        let ((d0, h0), (d1, h1)) = (prof[k], prof[k + 1]);
        let mid = p(xm, (d0 + d1) * 0.5, (h0 + h1) * 0.5);
        hp::quad_to(m, mm, [p(x0, d0, h0), p(x1, d0, h0), p(x1, d1, h1), p(x0, d1, h1)], mid + (mid - p(xm, c.x, c.y)) * 4.0);
    }
}
/// Looking down on the pedestal: u across (right), v forward, its face at the top.
fn ped_face() -> Face {
    Face::new(p(0.0, 0.0, PED_TOP), Vec3::X, -Vec3::Z)
}
/// v on the pedestal's face (whose origin is at station 0) of a station d.
fn ped_v(d: f32) -> f32 {
    -d
}

fn pedestal(m: &mut Mesh) {
    let [r0, r1, r2, r3, r4] = PED_ROWS;
    // The body: its front under the lower centre panel, the top level aft.
    prism(m, &PANEL_DK, -PED_W, PED_W, &[(r0, FL), (r0, PED_TOP - 0.004), (r4, PED_TOP - 0.004), (r4 + 0.02, PED_TOP - 0.03), (r4 + 0.02, FL)]);
    let f = ped_face();
    let g = on(&f);
    // KCCU 1 and 2 either side of the thrust quadrant.
    for sx in [-1.0f32, 1.0] {
        kccu(m, &f, sx);
    }
    thrust_quadrant(m);
    // Row 2: RMP 1, ENG START over the ECP, RMP 2.
    for (sx, id) in [(-1.0f32, screen::RMP_1), (1.0, screen::RMP_2)] {
        let (a, c) = if sx < 0.0 { (-PED_W + 0.004, -0.106) } else { (0.106, PED_W - 0.004) };
        rmp(m, &f, a, ped_v(r2) + 0.004, c, ped_v(r1) - 0.004, id, 100.0 + sx);
    }
    eng_start(m, &f, &g);
    // Row 3: the SPEED BRAKE lever's panel, TCAS, the FLAPS lever's panel.
    plate(m, &f, -PED_W + 0.004, ped_v(r3) + 0.004, -0.106, ped_v(r2) - 0.004, 104.0);
    let cs = (-PED_W - 0.106) * 0.5;
    label(m, &g, cs - 0.030, ped_v(r2) - 0.040, 0.050, "SPEED");
    label(m, &g, cs - 0.030, ped_v(r2) - 0.048, 0.050, "BRAKE");
    m.rbox_lod(&MASK, g.at_h(SPD_X, ped_v(LEVER_D), 0.0002), Vec3::new(0.0045, 0.070, 0.0012), 0.002, g.rot());
    for (k, s) in ["RET", "1/2", "FULL"].iter().enumerate() {
        let v = ped_v(LEVER_D) + 0.055 - k as f32 * 0.055;
        word(m, &g, SPD_X + 0.024, v, 0.0026, s);
        m.rbox_lod(&hp::INK, g.at_h(SPD_X + 0.011, v, 0.0003), Vec3::new(0.004, 0.0005, 0.0003), 0.0, g.rot());
    }
    // ARMED above RET (the lever pulled up there arms the ground spoilers), in a white box.
    word(m, &g, SPD_X, ped_v(LEVER_D) + 0.079, 0.0026, "ARMED");
    for (du, dv, hu, hv) in [(0.0f32, 0.0055f32, 0.012f32, 0.0003f32), (0.0, -0.0055, 0.012, 0.0003), (-0.012, 0.0, 0.0003, 0.0055), (0.012, 0.0, 0.0003, 0.0055)] {
        m.rbox_lod(&hp::INK, g.at_h(SPD_X + du, ped_v(LEVER_D) + 0.079 + dv, 0.0003), Vec3::new(hu, hv, 0.0002), 0.0, g.rot());
    }
    pb(m, &g, cs - 0.030, ped_v(r3) + 0.030, 0.0080, "", "");
    label(m, &g, cs - 0.030, ped_v(r3) + 0.046, 0.040, "EMER DES");
    plate(m, &f, -0.102, ped_v(r3) + 0.004, 0.102, ped_v(r2) - 0.004, 105.0);
    label(m, &g, 0.0, ped_v(r2) - 0.010, 0.080, "TCAS");
    for (k, s) in [-1.0f32, 1.0].iter().enumerate() {
        for j in 0..3 {
            knob(m, &g, s * 0.070, ped_v(r2) - 0.035 - j as f32 * 0.048, 0.0068, 106.0 + (k * 3 + j) as f32);
        }
        for j in 0..4 {
            let u = s * 0.030;
            pb(m, &g, u, ped_v(r2) - 0.032 - j as f32 * 0.036, 0.0080, "", if j == 1 || j == 2 { "ON" } else { "" });
        }
    }
    plate(m, &f, 0.106, ped_v(r3) + 0.004, PED_W - 0.004, ped_v(r2) - 0.004, 107.0);
    let cf = (PED_W + 0.106) * 0.5;
    label(m, &g, cf + 0.035, ped_v(r2) - 0.012, 0.050, "FLAPS");
    m.rbox_lod(&MASK, g.at_h(FLAP_X, ped_v(LEVER_D), 0.0002), Vec3::new(0.0045, 0.070, 0.0012), 0.002, g.rot());
    for (k, s) in ["0", "1", "2", "3", "FULL"].iter().enumerate() {
        let v = ped_v(LEVER_D) + LEVER_SWEEP - k as f32 * LEVER_SWEEP * 0.5;
        word(m, &g, FLAP_X + 0.030, v, 0.0034, s);
        m.rbox_lod(&hp::INK, g.at_h(FLAP_X + 0.019, v, 0.0003), Vec3::new(0.0035, 0.0005, 0.0003), 0.0001, g.rot());
    }
    handles::flap_gate(m, &g, FLAP_X, ped_v(LEVER_D) + LEVER_SWEEP, LEVER_SWEEP * 0.5);
    // Row 4, left: PARK BRK (its handle a piece of its own), L/G GRVTY EXTN under its
    // striped guard, CKPT LT, the rudder trim knob and RESET, the door control, the XWB badge.
    plate(m, &f, -PED_W + 0.004, ped_v(r4) + 0.004, -0.004, ped_v(r3) - 0.004, 110.0);
    label(m, &g, PB_X, ped_v(PB_D) + 0.030, 0.050, "PARK BRK");
    // PULL & TURN (the '&' drawn: the stroke font has none, and a glyph
    // added to plane.wgsl's table made the aircraft shader take most of an
    // hour to compile on NVIDIA's driver)
    // (PULL & TURN is printed on the handle's top: handles::park_brake)
    word(m, &g, PB_X - 0.030, ped_v(PB_D) + 0.004, 0.0024, "OFF");
    word(m, &g, PB_X + 0.008, ped_v(PB_D) - 0.034, 0.0024, "ON");
    m.lathe(&MASK, g.at(PB_X, ped_v(PB_D)), g.n(), &[[0.020, 0.0], [0.020, 0.0012], [0.0, 0.0012]], 20, false);
    let gu = -0.205;
    label(m, &g, gu, ped_v(r3) - 0.080, 0.050, "L/G GRVTY EXTN");
    pb(m, &g, gu, ped_v(r3) - 0.110, 0.0110, "", "");
    m.rbox_lod(&hp::stripes(0.006, false), g.at_h(gu, ped_v(r3) - 0.110, 0.016), Vec3::new(0.016, 0.019, 0.0020), 0.0015, g.rot());
    label(m, &g, -0.150, ped_v(r3) - 0.020, 0.060, "CKPT LT");
    for k in 0..4 {
        knob(m, &g, -0.190 + k as f32 * 0.032, ped_v(r3) - 0.042, 0.0065, 111.0 + k as f32);
    }
    // The XWB badge (F-WWYB, P1).
    m.lathe(&mt(mat::PLASTIC, 0.06, 0.10, 0.30), g.at(-0.065, ped_v(r3) - 0.055), g.n(), &[[0.020, 0.0], [0.020, 0.0012], [0.0, 0.0015]], 24, false);
    rect(m, &legend_mat(style::TEXT, sid("XWB"), Vec3::new(0.06, 0.10, 0.30)), g.at_h(-0.065, ped_v(r3) - 0.055, 0.0016), g.ax, g.ay, 0.012, 0.005);
    label(m, &g, -0.120, ped_v(r4) + 0.075, 0.060, "RUD TRIM");
    selector(m, &g, -0.120, ped_v(r4) + 0.048, 0.0095, 0.0);
    word(m, &g, -0.142, ped_v(r4) + 0.060, 0.0020, "L");
    word(m, &g, -0.098, ped_v(r4) + 0.060, 0.0020, "R");
    pb(m, &g, -0.075, ped_v(r4) + 0.048, 0.0075, "", "");
    word(m, &g, -0.075, ped_v(r4) + 0.063, 0.0020, "RESET");
    pb(m, &g, -0.205, ped_v(r4) + 0.030, 0.0085, "", "");
    label(m, &g, -0.205, ped_v(r4) + 0.047, 0.050, "CKPT DOOR");
    // Row 4, right: the pitch trim switch's panel (the switch is a piece of
    // its own) aft of the flaps lever, RMP 3.
    plate(m, &f, 0.004, ped_v(r4) + 0.004, PED_W - 0.004, ped_v(r3) - 0.004, 112.0);
    label(m, &g, TRIM_X, ped_v(TRIM_D) + 0.026, 0.050, "PITCH TRIM");
    word(m, &g, TRIM_X + 0.022, ped_v(TRIM_D) + 0.012, 0.0020, "NOSE DN");
    word(m, &g, TRIM_X + 0.022, ped_v(TRIM_D) - 0.012, 0.0020, "NOSE UP");
    guard(m, &g, TRIM_X, ped_v(TRIM_D), 0.010, false);
    rmp(m, &f, 0.090, ped_v(r4) + 0.008, PED_W - 0.008, ped_v(r3) - 0.070, screen::RMP_3, 113.0);
    // The hand microphone in its cradle across the aft end.
    let hc = p(0.0, r4 - 0.035, PED_TOP + 0.012);
    m.rbox_lod(&HANDLE, hc, Vec3::new(0.11, 0.012, 0.022), 0.010, Quat::IDENTITY);
    m.rbox_lod(&HANDLE, hc + Vec3::new(-0.09, 0.012, 0.0), Vec3::new(0.025, 0.010, 0.022), 0.008, Quat::IDENTITY);
    let coil: Vec<Vec3> = (0..=40).map(|k| { let t = k as f32 / 40.0; hc + Vec3::new(0.11 + 0.02 * (t * 30.0).sin(), -0.02 - 0.02 * (t * 30.0).cos(), t * 0.06) }).collect();
    m.tube(&HANDLE, &coil, &|_| 0.0025, 6, false);
}
/// Where the levers on the pedestal are: the speed brake (x), the flaps
/// (x), the station both pivot under, half their travel on the face; the
/// park brake handle; the pitch trim switch.
const SPD_X: f32 = -0.215;
const FLAP_X: f32 = 0.172;
const LEVER_D: f32 = 3.075;
const LEVER_SWEEP: f32 = 0.055;
const PB_X: f32 = -0.215;
const PB_D: f32 = 3.300;
const TRIM_X: f32 = 0.040;
const TRIM_D: f32 = 3.215;

/// A KCCU: its keyboard (function keys, the alphabet, numbers), the
/// trackball under its grey palm-rest dome at the outboard aft corner.
fn kccu(m: &mut Mesh, f: &Face, sx: f32) {
    let [r0, r1, ..] = PED_ROWS;
    let (a, c) = if sx < 0.0 { (-PED_W + 0.004, -0.078) } else { (0.078, PED_W - 0.004) };
    // Tilted toward its pilot a little, front edge low.
    let t = Quat::from_rotation_x(-0.08);
    let mid = p((a + c) * 0.5, (r0 + r1) * 0.5, PED_TOP + 0.010);
    let kf = Face { o: mid, ax: t * Vec3::X, ay: t * -Vec3::Z };
    let (hw, hl) = ((c - a) * 0.5, (r1 - r0) * 0.5 - 0.004);
    m.rbox_lod(&PANEL_DK, kf.at_h(0.0, 0.0, -0.012), Vec3::new(hw, hl, 0.014), 0.004, kf.rot());
    plate(m, &kf, -hw, -hl, hw, hl, 120.0 + sx);
    let g = on(&kf);
    // Function keys across the top (forward) rows.
    let fk = ["MFD", "ND", "OIS", "MAILBOX", "DIR", "PERF", "INIT", "DATA"];
    for (i, s) in fk.iter().enumerate() {
        let (col, row) = (i % 4, i / 4);
        key(m, &g, -hw + 0.030 + col as f32 * 0.036, hl - 0.016 - row as f32 * 0.018, 0.016, 0.0065, s);
    }
    // The alphabet, QWERTY, and the number keys inboard.
    const QW: [&str; 26] = ["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P", "A", "S", "D", "F", "G", "H", "J", "K", "L", "Z", "X", "C", "V", "B", "N", "M"];
    let rows: [&[&str]; 3] = [&QW[0..10], &QW[10..19], &QW[19..26]];
    for (r, row) in rows.iter().enumerate() {
        for (i, s) in row.iter().enumerate() {
            let u = -hw + 0.012 + r as f32 * 0.004 + i as f32 * 0.0135;
            key(m, &g, u, hl - 0.060 - r as f32 * 0.0145, 0.0058, 0.0060, s);
        }
    }
    key(m, &g, -hw + 0.060, hl - 0.104, 0.030, 0.0058, "SP");
    const NUM: [&str; 12] = ["1", "2", "3", "4", "5", "6", "7", "8", "9", ".", "0", "+/-"];
    let nu = sx * 0.040;
    for (k, s) in NUM.iter().enumerate() {
        let u = -hw + 0.150 + (k % 3) as f32 * 0.013 - if sx > 0.0 { 0.0 } else { 0.0 } + nu * 0.0;
        key(m, &g, u, hl - 0.060 - (k / 3) as f32 * 0.0145, 0.0055, 0.0060, s);
    }
    // The palm rest over the trackball, the scroll wheel and the validation keys.
    let du = sx * (hw - 0.040);
    let dv = -hl + 0.050;
    m.dome(&mt(mat::PLASTIC, 0.30, 0.33, 0.37), g.at(du, dv), g.n(), 0.038, 0.034, 20, 0.0);
    m.lathe(&mt(mat::PLASTIC, 0.10, 0.11, 0.12).pat(pat::KNURL), g.at(du - sx * 0.050, dv) + g.ax * (-sx * 0.004), g.ax, &[[0.0, -0.004], [0.008, -0.004], [0.008, 0.004], [0.0, 0.004]], 14, false);
    for k in 0..2 {
        key(m, &g, du - sx * 0.050, dv + 0.022 + k as f32 * 0.0, 0.010, 0.006, "");
        let _ = k;
    }
    key(m, &g, du - sx * 0.050, dv - 0.022, 0.010, 0.006, "");
    let _ = f;
}

/// The thrust quadrant between the KCCUs: a cover curved about the levers'
/// pivot with a slot for each, the detents printed along the sides.
fn thrust_quadrant(m: &mut Mesh) {
    let piv = p(0.0, THR_PIVOT[0], THR_PIVOT[1]);
    let (qr, qw) = (0.088, 0.074);
    let s0 = m.v.len();
    m.patch(&PANEL_DK, 18, 6, false, |u, v| {
        let a = (u - 0.5) * 1.9;
        let x = (v - 0.5) * 2.0 * qw;
        (piv + Vec3::new(x, a.cos() * qr, a.sin() * qr), [x, a], 0.0)
    });
    face_to(m, s0, |q| q + (q - piv));
    for sx in [-1.0f32, 1.0] {
        let ring: Vec<Vec3> = (0..=18).map(|k| { let a = (k as f32 / 18.0 - 0.5) * 1.9; piv + Vec3::new(sx * qw, a.cos() * qr, a.sin() * qr) }).collect();
        let mut r2 = ring.clone();
        r2.push(Vec3::new(sx * qw, by(PED_TOP) - 0.004, piv.z + 0.075));
        r2.push(Vec3::new(sx * qw, by(PED_TOP) - 0.004, piv.z - 0.075));
        m.fan(&PANEL_DK, Vec3::new(sx * qw, by(PED_TOP) + 0.02, piv.z), &r2, Vec3::X * sx);
    }
    // The D-shaped side plates engraved with the detents: TOGA, FLX MCT, CL, IDLE, REV (K. Petitt).
    handles::quadrant_plates(m, piv, qw);
    // The detent marks across the cover between the slots.
    for (_, a) in handles::DETENTS {
        let q = piv + Vec3::new(0.0, a.cos() * (qr + 0.0006), a.sin() * (qr + 0.0006));
        m.rbox_lod(&hp::INK, q, Vec3::new(0.012, 0.0003, 0.0007), 0.0, Quat::from_rotation_x(a));
    }
    // The slots.
    for x in THR_X {
        let ring: Vec<Vec3> = (0..=16).map(|k| { let a = (k as f32 / 16.0 - 0.5) * 1.5; piv + Vec3::new(x, a.cos() * (qr + 0.0008), a.sin() * (qr + 0.0008)) }).collect();
        m.tube(&MASK, &ring, &|_| 0.005, 6, true);
    }
}

/// A radio management panel: its display (a `screen` id), line keys either
/// side, the keypad, the volume knobs.
fn rmp(m: &mut Mesh, f: &Face, u0: f32, v0: f32, u1: f32, v1: f32, id: f32, seed: f32) {
    plate(m, f, u0, v0, u1, v1, seed);
    let g = on(f);
    let cu = (u0 + u1) * 0.5;
    let top = v1 - 0.032;
    readout(m, &g, cu, top, id);
    for s in [-1.0f32, 1.0] {
        for k in 0..3 {
            key(m, &g, cu + s * 0.052, top + 0.013 - k as f32 * 0.013, 0.0055, 0.0045, "");
        }
    }
    let keys = ["VHF1", "VHF2", "VHF3", "HF1", "HF2", "TEL", "INT", "CAB", "PA", "NAV", "XFR", "CLR"];
    let rows = ((top - 0.030 - (v0 + 0.012)) / 0.016).floor().max(1.0) as usize;
    for (k, s) in keys.iter().enumerate().take(rows * 4) {
        let (c, r) = (k % 4, k / 4);
        key(m, &g, cu - 0.045 + c as f32 * 0.030, top - 0.034 - r as f32 * 0.016, 0.011, 0.0055, s);
    }
    if v1 - v0 > 0.18 {
        for k in 0..5 {
            knob(m, &g, cu - 0.048 + k as f32 * 0.024, v0 + 0.016, 0.0048, seed + k as f32);
        }
    }
}

/// The ENG START panel (ENG MASTER 1 and 2, the ENG MODE selector: the
/// levers and the selector are pieces of their own) and the ECAM control
/// panel aft of it.
fn eng_start(m: &mut Mesh, f: &Face, g: &Face) {
    let [_, r1, r2, ..] = PED_ROWS;
    plate(m, f, -0.102, ped_v(ENG_D) - 0.024, 0.102, ped_v(r1) - 0.004, 102.0);
    label(m, g, 0.0, ped_v(r1) - 0.011, 0.070, "ENG START");
    for (k, sx) in [-1.0f32, 1.0].iter().enumerate() {
        let u = sx * ENG_X;
        // The master's housing, its ON / OFF, FIRE and FAULT lights (dark).
        handles::eng_master_box(m, g, u, ped_v(ENG_D));
        word(m, g, u + sx * 0.025, ped_v(ENG_D) + 0.014, 0.0022, "ON");
        word(m, g, u + sx * 0.025, ped_v(ENG_D) - 0.014, 0.0022, "OFF");
        word(m, g, u - sx * 0.024, ped_v(ENG_D) + 0.006, 0.0045, ["1", "2"][k]);
        for (j, s) in ["FIRE", "FAULT"].iter().enumerate() {
            let v = ped_v(ENG_D) + 0.010 - j as f32 * 0.020;
            m.rbox_lod(&hp::BEZEL, g.at_h(u + sx * 0.048, v, 0.002), Vec3::new(0.0085, 0.0065, 0.002), 0.001, g.rot());
            rect(m, &legend_mat(cap::PB, sid(s), KEY.col), g.at_h(u + sx * 0.048, v, 0.0042), g.ax, g.ay, 0.0075, 0.0030);
        }
    }
    // The ENG MODE selector's positions.
    let (mu, mv) = (0.0, ped_v(ENG_D) - 0.002);
    m.lathe(&KNOB_G, g.at(mu, mv), g.n(), &[[0.013, 0.0], [0.013, 0.003], [0.0, 0.0034]], 18, false);
    for (s, a) in [("CRANK", -0.785f32), ("NORM", 0.0), ("IGN START", 0.785)] {
        let (sa, ca) = a.sin_cos();
        word(m, g, mu + sa * 0.026, mv + ca * 0.021, 0.0022, s);
    }
    label(m, g, 0.0, mv - 0.020, 0.040, "MODE");
    // The ECP: two rows of page keys, the check keys and scroll wheels, the
    // SD page and VIDEO knobs, CLR and RCL.
    plate(m, f, -0.102, ped_v(r2) + 0.004, 0.102, ped_v(ENG_D) - 0.028, 103.0);
    let top = ped_v(ENG_D) - 0.040;
    let pages = [["ENG", "APU", "BLEED", "COND", "PRESS", "ELEC AC"], ["ELEC DC", "FUEL", "HYD", "WHEEL", "F/CTL", "DOOR"]];
    for (r, row) in pages.iter().enumerate() {
        for (i, s) in row.iter().enumerate() {
            key(m, g, -0.075 + i as f32 * 0.030, top - r as f32 * 0.016, 0.012, 0.0058, s);
        }
    }
    for (i, s) in ["STS", "C/B", "MORE", "RCL", "T.O CONFIG", "CLR"].iter().enumerate() {
        key(m, g, -0.075 + i as f32 * 0.030, top - 0.036, 0.012, 0.0058, s);
    }
    for sx in [-1.0f32, 1.0] {
        let u = sx * 0.072;
        m.rbox_lod(&MASK, g.at_h(u, top - 0.062, 0.0004), Vec3::new(0.010, 0.006, 0.0014), 0.003, g.rot());
        m.lathe(&KNOB_DK.pat(pat::KNURL), g.at(u - 0.006, top - 0.062), g.ax, &[[0.0, -0.0], [0.0055, 0.0], [0.0055, 0.012], [0.0, 0.012]], 14, false);
        key(m, g, u - sx * 0.026, top - 0.062, 0.008, 0.0058, "CHECK");
    }
    knob(m, g, -0.012, top - 0.062, 0.0060, 104.0);
    knob(m, g, 0.016, top - 0.062, 0.0060, 105.0);
    word(m, g, 0.016, top - 0.075, 0.0021, "VIDEO");
    m.rbox_lod(&RED, g.at_h(0.040, top - 0.008, 0.003), Vec3::new(0.006, 0.0045, 0.003), 0.001, g.rot());
}
/// The ENG MASTER levers (x either side) and the station of the ENG START panel's middle.
const ENG_X: f32 = 0.040;
const ENG_D: f32 = 2.808;

// ---------------------------------------------------------------- the overhead panel

fn overhead(m: &mut Mesh) {
    // The box: its three faces, the sides up to the lining, the front end.
    for k in 0..3 {
        let (f, l) = oh_face(k);
        let w = OH_W[k];
        m.rbox_lod(&PANEL_DK, f.at_h(0.0, 0.0, -0.010), Vec3::new(w, l, 0.010), 0.003, f.rot());
        for sx in [-1.0f32, 1.0] {
            let (a, c) = (f.at(sx * w, -l), f.at(sx * w, l));
            let (ta, tc) = (lin_top(a.z, a.x) + 0.02, lin_top(c.z, c.x) + 0.02);
            hp::quad_to(m, &PANEL_DK, [a, c, Vec3::new(a.x, tc, c.z), Vec3::new(a.x, ta, a.z)], Vec3::new(0.0, a.y, a.z));
        }
    }
    {
        let (f, l) = oh_face(0);
        let (a, c) = (f.at(-OH_W[0], -l), f.at(OH_W[0], -l));
        hp::quad_to(m, &PANEL_DK, [a, c, Vec3::new(c.x, lin_top(c.z, c.x) + 0.02, c.z), Vec3::new(a.x, lin_top(a.z, a.x) + 0.02, a.z)], EYE);
        for k in 0..2 {
            let (f0, l0) = oh_face(k);
            for sx in [-1.0f32, 1.0] {
                let a = f0.at(sx * OH_W[k], l0);
                let c = Vec3::new(sx * OH_W[k + 1], a.y, a.z);
                hp::quad_to(m, &PANEL_DK, [a, c, Vec3::new(c.x, lin_top(c.z, c.x) + 0.02, c.z), Vec3::new(a.x, lin_top(a.z, a.x) + 0.02, a.z)], EYE);
            }
        }
        let (f2, l2) = oh_face(2);
        let (a, c) = (f2.at(-OH_W[2], l2), f2.at(OH_W[2], l2));
        hp::quad_to(m, &PANEL_DK, [a, c, Vec3::new(c.x, lin_top(c.z, c.x) + 0.02, c.z), Vec3::new(a.x, lin_top(a.z, a.x) + 0.02, a.z)], EYE + Vec3::Z * 3.0);
    }

    // The sloping front: EXT LT (the LAND toggle is a piece of its own),
    // SIGNS, EMER EXIT LT and INT LT (names from Aerofly's A350 guide; their
    // order along the strip is A330/A380 commonality).
    let (f, l) = oh_face(0);
    let g = on(&f);
    let (v0, v1) = (-l + 0.006, l - 0.004);
    plate(m, &f, -0.445, v0, 0.095, v1, 130.0);
    title(m, &g, -0.175, v1 - 0.008, 0.10, "EXT LT");
    for (i, s) in EXT_LT.iter().enumerate() {
        let u = EXT_U0 + i as f32 * EXT_DU;
        label(m, &g, u, 0.030, EXT_DU * 0.95, s);
        if *s != "LAND" {
            toggle(m, &g, u, 0.004, true);
            word(m, &g, u + 0.016, 0.010, 0.0021, if *s == "STROBE" { "AUTO" } else { "ON" });
            word(m, &g, u + 0.016, -0.010, 0.0021, "OFF");
        } else {
            word(m, &g, u + 0.016, 0.010, 0.0021, "ON");
            word(m, &g, u + 0.016, -0.010, 0.0021, "OFF");
        }
    }
    plate(m, &f, 0.099, v0, 0.300, v1, 131.0);
    title(m, &g, 0.200, v1 - 0.008, 0.10, "SIGNS");
    for (k, s) in ["SEAT BELTS", "NO MOBILE", "EMER EXIT LT"].iter().enumerate() {
        let u = 0.130 + k as f32 * 0.068;
        label(m, &g, u, 0.030, 0.064, s);
        toggle(m, &g, u, 0.004, true);
    }
    plate(m, &f, 0.304, v0, 0.445, v1, 132.0);
    title(m, &g, 0.375, v1 - 0.008, 0.10, "INT LT");
    for (k, s) in ["OVHD INTEG LT", "ANN LT", "DOME"].iter().enumerate() {
        let u = INT_LT_U0 + k as f32 * INT_LT_DU;
        label(m, &g, u, 0.030, 0.044, s);
        // (the OVHD INTEG LT knob and the DOME switch are pieces: `int_lt`)
        if k == 1 { toggle(m, &g, u, 0.004, true) }
    }

    // The systems: three columns (seen from the seats u is to the right, v aft).
    let (f, l) = oh_face(1);
    let g = on(&f);
    let (va, vb) = (-l + 0.004, l - 0.004);
    let vr = |a: f32, c: f32| (va + (vb - va) * a, va + (vb - va) * c);
    let (cl, cm, cr) = ((-0.480, -0.170), (-0.160, 0.160), (0.170, 0.480));
    // Left column, forward to aft.
    let left: [(f32, f32, &str, &[(&str, &[&str])]); 7] = [
        (0.0, 0.12, "WIPER", &[("", &["*WIPER", "-", "@RAIN RPLNT"])]),
        (0.12, 0.25, "CALLS", &[("", &["MECH", "ALL", "FWD", "AFT", "EMER/ON"])]),
        (0.25, 0.37, "OXYGEN", &[("", &["CREW SUPPLY/ON", "-", "PAX SYS/ON"])]),
        (0.37, 0.47, "RCDR", &[("", &["RCDR GND CTL/ON", "-", "CVR TEST/ON"])]),
        (0.47, 0.58, "EVAC", &[("", &["COMMAND/ON", "-", "HORN SHUT OFF/ON"])]),
        (0.58, 0.80, "F/CTL", &[("", &["PRIM 1", "PRIM 2", "PRIM 3"]), ("", &["SEC 1", "SEC 2", "SEC 3"])]),
        (0.80, 1.0, "ADIRS", &[("", &["IR 1", "IR 3", "IR 2"]), ("", &["*IR 1", "*IR 3", "*IR 2"])]),
    ];
    for (k, (a, c, t, rows)) in left.iter().enumerate() {
        let (p0, p1) = vr(*a, *c);
        panel(m, &f, cl.0, p0, cl.1, p1, 140.0 + k as f32, t, rows);
    }
    // Right column, forward to aft.
    let right: [(f32, f32, &str, &[(&str, &[&str])]); 7] = [
        (0.0, 0.12, "WIPER", &[("", &["@RAIN RPLNT", "-", "*WIPER"])]),
        (0.12, 0.26, "CARGO SMOKE", &[("", &["FWD/ON", "AFT/ON", "!DISCH"])]),
        (0.26, 0.42, "CARGO AIR COND", &[("", &["@FWD", "@BULK", "HOT AIR"])]),
        (0.42, 0.54, "FUEL", &[("", &["JETTISON/ON", "-", "ARM/ON"])]),
        (0.54, 0.70, "ELEC PUMPS", &[("GREEN", &["A/ON", "B/ON"]), ("YELLOW", &["A/ON", "B/ON"])]),
        (0.70, 0.82, "", &[("", &["", "", ""])]),
        (0.82, 1.0, "SURV", &[("", &["XPDR", "TCAS", "WXR"])]),
    ];
    for (k, (a, c, t, rows)) in right.iter().enumerate() {
        let (p0, p1) = vr(*a, *c);
        panel(m, &f, cr.0, p0, cr.1, p1, 150.0 + k as f32, t, rows);
    }
    // The middle column, forward to aft: APU, ANTI ICE, CABIN PRESS, AIR, FUEL, ELEC.
    let (p0, p1) = vr(0.0, 0.10);
    panel(m, &f, cm.0, p0, -0.004, p1, 160.0, "APU", &[("", &["MASTER SW/ON", "START/AVAIL"])]);
    panel(m, &f, 0.004, p0, cm.1, p1, 161.0, "ANTI ICE", &[("", &["WING/ON", "ENG 1/ON", "ENG 2/ON"])]);
    let (p0, p1) = vr(0.10, 0.21);
    panel(m, &f, cm.0, p0, cm.1, p1, 162.0, "CABIN PRESS", &[("", &["*CABIN ALT MODE", "@CABIN ALT TRGT", "-", "DITCHING/ON"])]);
    // AIR: the temperature knobs, the packs and bleeds with their mimic lines.
    let (p0, p1) = vr(0.21, 0.39);
    panel(m, &f, cm.0, p0, cm.1, p1, 163.0, "AIR", &[("", &["@CKPT", "@CABIN", "@FLOW"]), ("", &["PACK 1", "-", "PACK 2"]), ("", &["ENG 1 BLEED", "APU BLEED/ON", "X BLEED", "ENG 2 BLEED"])]);
    let rh = (p1 - 0.009 - p0) / 3.0;
    mimic(m, &g, (-0.13, p0 + rh * 0.5 + 0.010), (0.13, p0 + rh * 0.5 + 0.010));
    mimic(m, &g, (-0.10, p0 + rh * 1.5 - 0.002), (-0.10, p0 + rh * 0.5 + 0.010));
    mimic(m, &g, (0.10, p0 + rh * 1.5 - 0.002), (0.10, p0 + rh * 0.5 + 0.010));
    // FUEL: the tank pumps and the crossfeed, the lines between them.
    let (p0, p1) = vr(0.39, 0.58);
    panel(m, &f, cm.0, p0, cm.1, p1, 164.0, "FUEL", &[("", &["L TK MAIN", "L TK STBY", "CTR TK L", "CTR TK R", "R TK STBY", "R TK MAIN"]), ("", &["ENG 1 X FEED/ON", "-", "ENG 2 X FEED/ON"])]);
    let rh = (p1 - 0.009 - p0) / 2.0;
    mimic(m, &g, (-0.14, p0 + rh * 1.0 - 0.004), (0.14, p0 + rh * 1.0 - 0.004));
    // ELEC: the AC row (generators, bus ties, external power) and the batteries
    // (BAT 1 and BAT 2 are pieces of their own).
    let (p0, p1) = vr(0.58, 1.0);
    panel(m, &f, cm.0, p0, cm.1, p1, 165.0, "ELEC", &[
        ("", &["GEN 1", "BUS TIE/ON", "APU GEN", "BUS TIE/ON", "GEN 2"]),
        ("", &["EXT 1/AVAIL", "-", "-", "EXT 2/AVAIL"]),
        ("", &["AC ESS FEED", "-", "-", "DC ESS FEED"]),
        ("", &["-", "BAT EMER 1/ON", "BAT EMER 2/ON", "-"]),
    ]);
    let rh = (p1 - 0.009 - p0) / 4.0;
    for r in 0..3 {
        let v = p0 + rh * (r as f32 + 1.0) - 0.002;
        mimic(m, &g, (-0.14, v), (0.14, v));
    }
    mimic(m, &g, (-0.10, p0 + rh * 1.0), (-0.10, p0 + rh * 3.0));
    mimic(m, &g, (0.10, p0 + rh * 1.0), (0.10, p0 + rh * 3.0));
    for (k, u) in BAT_U.iter().enumerate() {
        label(m, &g, *u, BAT_V + 0.0145, 0.030, ["BAT 1", "BAT 2"][k]);
    }

    // Aft: HYD, the FIRE panel and the maintenance panel in the middle; CABIN,
    // CVR and the CKPT EQPT POWER SUPPLY rows outboard.
    let (f, l) = oh_face(2);
    let g = on(&f);
    let (va, vb) = (-l + 0.004, l - 0.004);
    let vr = |a: f32, c: f32| (va + (vb - va) * a, va + (vb - va) * c);
    let (p0, p1) = vr(0.0, 0.28);
    panel(m, &f, cm.0, p0, cm.1, p1, 170.0, "HYD", &[("ENG 1   ENG 2", &["GREEN", "YELLOW", "-", "GREEN", "YELLOW"])]);
    let rh = p1 - 0.009 - p0;
    mimic(m, &g, (-0.13, p0 + rh * 0.5 - 0.016), (0.13, p0 + rh * 0.5 - 0.016));
    // The tabs over each engine pump: green and yellow.
    for (k, u) in [-0.0952f32, -0.0476, 0.0476, 0.0952].iter().enumerate() {
        let col = if k % 2 == 0 { Vec3::new(0.05, 0.30, 0.08) } else { Vec3::new(0.55, 0.45, 0.02) };
        m.rbox_lod(&mt(mat::PAINT, col.x, col.y, col.z), g.at_h(*u, p0 + rh * 0.5 + 0.020, 0.0003), Vec3::new(0.012, 0.0025, 0.0004), 0.0002, g.rot());
    }
    let (p0, p1) = vr(0.28, 0.76);
    plate(m, &f, cm.0, p0, cm.1, p1, 171.0);
    for (k, s) in ["ENG 1", "APU", "ENG 2"].iter().enumerate() {
        let u = -0.100 + k as f32 * 0.100;
        let v = (p0 + p1) * 0.5 + 0.018;
        label(m, &g, u, v + 0.036, 0.05, s);
        // The fire pushbutton under its red guard, the AGENT pushbuttons under it.
        m.rbox_lod(&hp::BEZEL, g.at_h(u, v, 0.004), Vec3::new(0.022, 0.016, 0.004), 0.002, g.rot());
        m.rbox_lod(&mt(mat::PLASTIC, 0.20, 0.02, 0.02), g.at_h(u, v, 0.008), Vec3::new(0.020, 0.014, 0.004), 0.002, g.rot());
        rect(m, &legend_mat(cap::PB, sid("FIRE"), Vec3::new(0.20, 0.02, 0.02)), g.at_h(u, v, 0.0122), g.ax, g.ay, 0.016, 0.006);
        for s in [-1.0f32, 1.0] {
            m.rbox_lod(&RED, g.at_h(u + s * 0.025, v, 0.010), Vec3::new(0.0015, 0.018, 0.010), 0.0006, g.rot());
        }
        let agents: &[f32] = if k == 1 { &[0.0] } else { &[-0.016, 0.016] };
        for du in agents {
            pb(m, &g, u + du, v - 0.040, 0.0075, "", "");
            word(m, &g, u + du, v - 0.026, 0.0021, "AGENT");
        }
        word(m, &g, u + if k == 1 { 0.0 } else { 0.0 }, v - 0.058, 0.0022, if k == 1 { "TEST" } else { "" });
    }
    for s in [-1.0f32, 1.0] {
        word(m, &g, s * 0.150, (p0 + p1) * 0.5 + 0.018, 0.0030, "FIRE");
    }
    let (p0, p1) = vr(0.76, 1.0);
    plate(m, &f, cm.0, p0, cm.1, p1, 172.0);
    title(m, &g, 0.0, p1 - 0.008, 0.10, "MAINTENANCE");
    m.rbox_lod(&mt(mat::PLASTIC, 0.70, 0.72, 0.70), g.at_h(0.0, (p0 + p1) * 0.5 - 0.004, 0.006), Vec3::new(0.022, 0.012, 0.006), 0.004, g.rot());
    for (side, (u0, u1)) in [(-1.0f32, cl), (1.0, cr)] {
        let (p0, p1) = vr(0.0, 0.45);
        if side < 0.0 {
            panel(m, &f, u0, p0, u1, p1, 173.0, "CABIN", &[("", &["PAX SYS", "LAVATORY", "GALLEY"]), ("", &["IFE", "COMMERCIAL", "-"])]);
        } else {
            panel(m, &f, u0, p0, u1, p1, 174.0, "CVR", &[("", &["CVR TEST/ON", "-", "ERASE/ON"]), ("", &["-", "-", "-"])]);
        }
        let (p0, p1) = vr(0.45, 1.0);
        plate(m, &f, u0, p0, u1, p1, 175.0 + side);
        title(m, &g, (u0 + u1) * 0.5, p1 - 0.008, 0.20, "CKPT EQPT POWER SUPPLY");
        for r in 0..3 {
            for c in 0..6 {
                let u = u0 + 0.030 + c as f32 * 0.050;
                let v = p1 - 0.030 - r as f32 * 0.032;
                m.lathe(&mt(mat::PLASTIC, 0.03, 0.03, 0.033), g.at(u, v), g.n(), &[[0.0060, 0.0], [0.0060, 0.0045], [0.0045, 0.0055], [0.0, 0.0056]], 12, false);
                rect(m, &legend_mat(style::TEXT, 0, PANEL_COL), g.at_h(u, v + 0.011, 0.0004), g.ax, g.ay, 0.014, 0.0022);
            }
        }
    }
}
/// The exterior lights' toggles along the front strip, and where they are.
const EXT_LT: [&str; 8] = ["STROBE", "BEACON", "WING", "NAV", "LOGO", "RWY TURN OFF", "LAND", "NOSE"];
const EXT_U0: f32 = -0.415;
const EXT_DU: f32 = 0.0645;
/// BAT 1 and BAT 2 on the ELEC panel's last row (u, and v on the middle face).
const BAT_U: [f32; 2] = [-0.110, 0.110];
fn bat_v() -> f32 {
    let (_, l) = oh_face(1);
    let (va, vb) = (-l + 0.004, l - 0.004);
    let (p0, p1) = (va + (vb - va) * 0.58, vb);
    let rh = (p1 - 0.009 - p0) / 4.0;
    p0 + rh * 0.5 - 0.002
}
const BAT_V: f32 = 0.0;

// ---------------------------------------------------------------- side consoles

fn side_consoles(m: &mut Mesh) {
    for sx in [-1.0f32, 1.0] {
        let (d0, d1) = (CON_D[0], CON_D[1]);
        let y = by(CON_H);
        // The top, from the inner edge out to where it turns up into the sill.
        let out = |d: f32| (lin_x(bz(d), y) - 0.005).min(CON_SILL);
        let s0 = m.v.len();
        m.patch(&PANEL_DK, 2, 16, false, |u, v| {
            let d = d0 + (d1 - d0) * v;
            let x = CON_X + (out(d) - CON_X) * u;
            (p(sx * x, d, CON_H), [x, d], 0.0)
        });
        face_to(m, s0, |q| q + Vec3::Y);
        // The sill panel, up from the top's outer edge to the lining under the windows.
        let s0 = m.v.len();
        m.patch(&mt(mat::PLASTIC, 0.25, 0.29, 0.335), 4, 16, false, |u, v| {
            let d = d0 + (d1 - d0) * v;
            let z = bz(d);
            let h = CON_H + (5.92 - CON_H) * u;
            let x = out(d) + (lin_x(z, by(h)) + 0.004 - out(d)) * u;
            (p(sx * x, d, h), [u, d], 0.0)
        });
        face_to(m, s0, |q| Vec3::new(0.0, q.y, q.z));
        // The inner face down to the floor, the ends.
        let x = sx * CON_X;
        hp::quad_to(m, &PANEL_DK, [p(x, d0, FL), p(x, d1, FL), p(x, d1, CON_H), p(x, d0, CON_H)], Vec3::new(0.0, y, bz((d0 + d1) * 0.5)));
        for d in [d0, d1] {
            let z = bz(d);
            let (xb, xt) = (sx * (lin_x(z, FLOOR_Y) + 0.02), sx * out(d));
            hp::quad_to(m, &PANEL_DK, [p(x, d, FL), Vec3::new(xb, FLOOR_Y, z), Vec3::new(xt, y, z), p(x, d, CON_H)], Vec3::new(0.0, y, z + (z - EYE.z) * 4.0));
        }
        m.tube(&PANEL, &[p(x, d0, CON_H - 0.006), p(x, d1, CON_H - 0.006)], &|_| 0.008, 8, true);
        // The side-stick's pod at the forward end: a raised block, the
        // stepped rubber boot (the stick is a piece of its own).
        let pod = p(sx * 0.96, 2.67, (CON_H + POD_H) * 0.5);
        m.rbox_lod(&PANEL_DK, pod, Vec3::new(0.12, (POD_H - CON_H) * 0.5 + 0.01, 0.11), 0.02, Quat::IDENTITY);
        handles::stick_boot(m, sx);
        // The loudspeaker grille on the pod's inboard face, the vent panel
        // (LAT VENT / DEFOG, FOOT VENT) ahead of it.
        let gf = Face::new(p(sx * (0.96 - 0.12 - 0.0005), 2.67, CON_H - 0.02), Vec3::Z * sx, Vec3::Y);
        for i in 0..6 {
            for j in 0..3 {
                m.disc(&MASK, gf.at_h(-0.05 + i as f32 * 0.018, -0.01 + j as f32 * 0.010, 0.0), gf.n(), gf.ay, 0.003, 8);
            }
        }
        let f = Face::new(p(0.0, 0.0, POD_H + 0.002), Vec3::X, -Vec3::Z);
        let vf = f.sub(sx * 1.02, ped_v(2.60), 0.0);
        for (k, s) in ["LAT VENT", "FOOT VENT"].iter().enumerate() {
            knob(m, &vf, (k as f32 - 0.5) * 0.050, 0.0, 0.0060, 200.0 + k as f32 + sx);
            label(m, &vf, (k as f32 - 0.5) * 0.050, 0.016, 0.046, s);
        }
        // Behind the stick and tiller: the stowage tray (P1: a recess in a
        // raised rim; the forearm rests on the seat's armrest), two cup holders.
        let tf = Face::new(p(0.0, 0.0, CON_H + 0.0005), Vec3::X, -Vec3::Z);
        let tr = [p(sx * 0.885, 3.05, CON_H + 0.010), p(sx * 1.035, 3.05, CON_H + 0.010), p(sx * 1.035, 3.34, CON_H + 0.010), p(sx * 0.885, 3.34, CON_H + 0.010)];
        let mut rim: Vec<Vec3> = tr.to_vec();
        rim.push(tr[0]);
        m.tube(&PANEL_DK, &rim, &|_| 0.010, 8, false);
        m.rbox_lod(&MASK, p(sx * 0.96, 3.195, CON_H + 0.002), Vec3::new(0.070, 0.002, 0.140), 0.004, Quat::IDENTITY);
        m.rbox_lod(&MASK, tf.at_h(sx * 1.08, ped_v(3.20), 0.0), Vec3::new(0.035, 0.10, 0.0015), 0.01, tf.rot());
        for k in 0..2 {
            m.lathe(&MASK, p(sx * (0.92 + k as f32 * 0.085), 3.46, CON_H + 0.001), Vec3::Y, &[[0.038, 0.0], [0.038, 0.002], [0.0, 0.002]], 20, false);
        }
        // The oxygen mask's stowage box low on the console's inner face.
        m.rbox_lod(&mt(mat::PLASTIC, 0.20, 0.23, 0.26), p(sx * (CON_X - 0.004), 3.30, 5.40), Vec3::new(0.004, 0.08, 0.10), 0.003, Quat::IDENTITY);
        rect(m, &legend_mat(style::RED_PLACARD, sid("OXYGEN"), Vec3::new(0.20, 0.23, 0.26)), p(sx * (CON_X - 0.0085), 3.30, 5.43), Vec3::Z * sx, Vec3::Y, 0.03, 0.008);
    }
}

// ---------------------------------------------------------------- seats

fn seat(m: &mut Mesh, sx: f32) {
    let x = sx * SEAT_X;
    let at = |dx: f32, d: f32, h: f32| p(x + dx, d, FL + h);
    // The base on the tracks, the pan and cushion.
    m.rbox_lod(&SEAT_DK, at(0.0, 3.18, 0.12), Vec3::new(0.15, 0.11, 0.22), 0.03, Quat::IDENTITY);
    m.rbox_lod(&SEAT_SHELL, at(0.0, 3.10, 0.30), Vec3::new(0.24, 0.05, 0.23), 0.03, Quat::IDENTITY);
    m.rbox_lod(&SEAT_FAB, at(0.0, 3.08, 0.385), Vec3::new(0.215, 0.05, 0.22), 0.045, Quat::from_rotation_x(-0.06));
    // The back, leaning back 12 degrees, and the headrest behind the pilot's head.
    let lean = Quat::from_rotation_x(0.21);
    let bc = at(0.0, 3.38, 0.80);
    m.rbox_lod(&SEAT_SHELL, bc + lean * Vec3::new(0.0, 0.0, 0.07), Vec3::new(0.245, 0.39, 0.045), 0.04, lean);
    m.rbox_lod(&SEAT_FAB, bc, Vec3::new(0.21, 0.36, 0.055), 0.05, lean);
    m.rbox_lod(&HEADREST, bc + lean * Vec3::new(0.0, 0.48, 0.01), Vec3::new(0.13, 0.09, 0.055), 0.045, lean);
    // The shell's back: the A350 badge and the red 2 LIFE VESTS placard.
    let bf = Face::new(bc + lean * Vec3::new(0.0, 0.0, 0.1155), lean * -Vec3::X, lean * Vec3::Y);
    m.rbox_lod(&mt(mat::PAINT, 0.62, 0.52, 0.18), bf.at_h(0.0, 0.25, 0.002), Vec3::new(0.050, 0.020, 0.002), 0.015, bf.rot());
    rect(m, &legend_mat(style::TEXT, sid("A350"), Vec3::new(0.62, 0.52, 0.18)), bf.at_h(0.0, 0.25, 0.0042), bf.ax, bf.ay, 0.040, 0.014);
    rect(m, &legend_mat(style::RED_PLACARD, sid("2 LIFE VESTS"), Vec3::new(0.70, 0.70, 0.68)), bf.at_h(0.0, -0.18, 0.0012), bf.ax, bf.ay, 0.055, 0.010);
    // Armrests both sides, folded down.
    // (the outboard one the side-stick armrest with its adjustment)
    for ax in [-1.0f32, 1.0] {
        let q = at(ax * 0.255, 3.12, 0.62);
        if ax == sx {
            handles::armrest(m, x + ax * 0.255, 3.12, FL + 0.655, sx);
            m.rbox_lod(&SEAT_DK, q + Vec3::new(0.0, -0.07, 0.13), Vec3::new(0.018, 0.07, 0.022), 0.010, Quat::IDENTITY);
            continue;
        }
        m.rbox_lod(&SEAT_SHELL, q, Vec3::new(0.026, 0.030, 0.16), 0.024, Quat::IDENTITY);
        m.rbox_lod(&SEAT_DK, q + Vec3::new(0.0, -0.07, 0.13), Vec3::new(0.018, 0.07, 0.022), 0.010, Quat::IDENTITY);
    }
    // The harness: shoulder straps over the back to the buckle on the cushion.
    for dx in [-0.08f32, 0.08] {
        let a = bc + lean * Vec3::new(dx, 0.36, -0.03);
        m.tube(&mt(mat::FABRIC, 0.05, 0.05, 0.055), &[a, a + Vec3::new(0.0, -0.02, -0.06), at(dx * 1.4, 3.06, 0.44)], &|_| 0.010, 6, true);
    }
    m.rbox_lod(&CHROME, at(0.0, 2.96, 0.44), Vec3::new(0.045, 0.007, 0.035), 0.007, Quat::IDENTITY);
}

// ---------------------------------------------------------------- what moves

fn controls(b: &mut Builder) {
    // The two thrust levers, the speed brake and flaps levers, PARK BRK, the
    // pitch trim switches, ENG MASTER 1 and 2, the ENG MODE selector: their
    // real shapes in `handles`.
    for x in THR_X {
        handles::thrust_lever(b, p(x, THR_PIVOT[0], THR_PIVOT[1]), x.signum());
    }
    handles::speedbrake_lever(b, p(SPD_X, LEVER_D, PED_TOP - 0.07));
    handles::flap_lever(b, p(FLAP_X, LEVER_D, PED_TOP - 0.07));
    handles::park_brake(b, p(PB_X, PB_D, PED_TOP + 0.004));
    handles::pitch_trim(b, p(TRIM_X, TRIM_D, PED_TOP + 0.0045));
    let g = on(&ped_face());
    for (n, sx) in [-1.0f32, 1.0].into_iter().enumerate() {
        handles::eng_master(b, g.at_h(sx * ENG_X, ped_v(ENG_D), 0.0), n);
    }
    handles::eng_mode(b, g.at_h(0.0, ped_v(ENG_D) - 0.002, 0.0034));

    // The landing gear lever: its wheel-shaped knob up and down the gate.
    let f = on(&mip());
    handles::gear_lever(b, &f.sub(GEAR_U, GEAR_V, 0.0), GEAR_TRAVEL);

    // BAT 1 and BAT 2 on the overhead's ELEC panel: pushed in (AUTO) while
    // on, out with OFF lit white once the aircraft is powered.
    let g1 = on(&oh_face(1).0);
    let bv = bat_v();
    let _ = BAT_V;
    for (n, u) in BAT_U.iter().enumerate() {
        let gf = Face { o: g1.at(*u, bv), ..g1 };
        let hw = 0.0080;
        let mut bm = Mesh::default();
        bm.rbox_lod(&hp::BEZEL, gf.at_h(0.0, 0.0, 0.0025), Vec3::new(hw + 0.0018, hw + 0.0018, 0.0025), 0.001, gf.rot());
        b.fixed("battery switch bezel", G_ENGINE, bm);
        let face = gf.at_h(0.0, 0.0, 0.0090);
        let mut cm = Mesh::default();
        cm.rbox_lod(&KEY, face - gf.n() * 0.0035, Vec3::new(hw, hw, 0.0035), 0.001, gf.rot());
        rect(&mut cm, &legend_mat(cap::PB, sid("FAULT"), KEY.col), face + gf.n() * 0.0002 + gf.ay * (hw * 0.45), gf.ax, gf.ay, hw * 0.92, hw * 0.42);
        let piece = b.add("battery switch", G_ENGINE, cm, Anim::slide(Drive::new(Input::Battery(n as u8), -0.0022), gf.n()), face, gf.n(), None);
        b.pieces[piece].hotspot = Some(Hotspot::click(gf.n() * -0.002, 0.0105, ["bat_1", "bat_2"][n]));
        let mut lit = Mesh::default();
        rect(&mut lit, &legend_mat(cap::LIT_W, sid("OFF"), KEY.col), face + gf.n() * 0.0004 - gf.ay * (hw * 0.45), gf.ax, gf.ay, hw * 0.92, hw * 0.42);
        b.add("battery OFF legend", G_ENGINE, lit, Anim::slide(Drive::new(Input::Battery(n as u8), -0.0016), gf.n()), face, gf.n(), Some(piece));
    }
    // The LAND toggle on the EXT LT strip: ON forward, OFF aft.
    let (f0, _) = oh_face(0);
    let g0 = on(&f0);
    let i = EXT_LT.iter().position(|s| *s == "LAND").unwrap();
    let c = g0.at(EXT_U0 + i as f32 * EXT_DU, 0.004);
    let mut lm = Mesh::default();
    lm.lathe(&CHROME, c, g0.n(), &[[0.0048, 0.0], [0.0048, 0.0016], [0.0036, 0.0020], [0.0036, 0.0040], [0.0, 0.0042]], 8, false);
    let tip = c + g0.n() * 0.0150;
    lm.tube(&CHROME, &[c + g0.n() * 0.004, tip], &|t| 0.0016 + 0.0006 * t, 8, true);
    lm.dome(&CHROME, tip, g0.n(), 0.0023, 0.0018, 8, 0.0);
    let k = b.add("landing light switch", G_ENGINE, lm, Anim::hinge(Drive::new(Input::LandingLights, 0.90).offset(-0.45)), c, g0.ax, None);
    b.pieces[k].hotspot = Some(Hotspot::click(g0.n() * 0.012, 0.011, "landing_lights"));
    int_lt(b, &g0);

    // The side-sticks (`handles::sidestick`: the gimbal, the grip, its
    // take-over pushbutton), the tillers aft and outboard of them, the rudder
    // pedals with their toe brakes hung from above (the captain's toe brakes
    // are targets).
    for sx in [-1.0f32, 1.0] {
        handles::sidestick(b, sx);
        handles::tiller(b, p(sx * TILLER[0], TILLER[1], CON_H));
        let x = sx * SEAT_X;
        for dx in [-0.11f32, 0.11] {
            let pv = p(x + dx, 2.00, 5.56);
            let pc = p(x + dx, 2.10, 5.27);
            let pm = handles::pedal_mesh(pv, pc);
            let k = b.add("rudder pedal", G_ENGINE, pm, Anim::hinge2(Drive::new(Input::Yaw, dx.signum() * 0.16), Drive::new(Input::Brake(dx.signum()), 0.12)), pv, Vec3::X, None);
            if sx < 0.0 {
                b.pieces[k].hotspot = Some(Hotspot::hold(pc - pv + Vec3::new(0.0, 0.03, 0.02), 0.040, if dx < 0.0 { "brake_left" } else { "brake_right" }));
            }
        }
    }
}

// ---------------------------------------------------------------- what the eye sees

fn in_overhead(q: Vec3) -> bool {
    let d = q.z + CG_D;
    if !(OH_D[0]..OH_D[3]).contains(&d) {
        return false;
    }
    let k = if d < OH_D[1] { 0 } else if d < OH_D[2] { 1 } else { 2 };
    q.x.abs() < OH_W[k] && q.y + CG_H > oh_h(d)
}

/// Does a look from the seat end on the flight deck, rather than out through
/// a window? Followed out to the lining: it is a window only where the skin
/// beyond has an opening.
pub fn sees_inside(eye: Vec3, d: Vec3) -> bool {
    let d = d.normalize_or_zero();
    let mut t = 0.04;
    while t < 6.0 {
        let q = eye + d * t;
        let (dd, h) = (q.z + CG_D, q.y + CG_H);
        if dd > D_AFT - 0.01 || dd < D_FWD || q.y < FLOOR_Y + 0.005 {
            return true;
        }
        // The panel and the glareshield: under the lip, and under the coaming
        // sloping down from it to the windshield's sill; the overhead.
        let (lip_d, lip_h) = (gs_d(q.x, gs_top(q.x)) + 0.024, gs_top(q.x) + 0.012);
        if dd < lip_d {
            let (sd, sh) = sill(q.x);
            let t = ((dd - sd) / (lip_d - sd).max(0.05)).clamp(0.0, 1.0);
            if h < sh + (lip_h - sh) * t {
                return true;
            }
        }
        if in_overhead(q) {
            return true;
        }
        if skin_depth(q) < INSET {
            return glaze_sd(to_skin(q)) >= 0.0;
        }
        t += 0.015;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nothing on the flight deck pokes out through the skin.
    #[test]
    fn deck_fits_inside_the_skin() {
        let mut b = Builder::default();
        build(&mut b);
        let mut worst = ("", Vec3::ZERO, 1.0f32);
        let mut n = 0;
        for pc in &b.pieces {
            for v in &pc.mesh.v {
                let q = Vec3::from(v.pos);
                if skin_depth(q) < worst.2 {
                    worst = (pc.name, q, skin_depth(q));
                }
                n += 1;
            }
        }
        let mut by: std::collections::BTreeMap<&str, usize> = Default::default();
        for pc in &b.pieces {
            *by.entry(pc.name).or_default() += pc.mesh.v.len();
        }
        let mut by: Vec<_> = by.into_iter().collect();
        by.sort_by_key(|(_, k)| std::cmp::Reverse(*k));
        println!("by piece: {by:?}");
        println!("{} flight deck pieces, {n} vertices; the closest to the skin: {} at {:?} ({:.4} m in)", b.pieces.len(), worst.0, worst.1, worst.2);
        assert!(worst.2 > 0.0, "{} sticks out of the skin at {:?} ({:.4})", worst.0, worst.1, worst.2);
    }

    #[test]
    fn the_captain_sees_out_ahead_and_to_his_left() {
        let dir = |yaw: f32, pitch: f32| Vec3::new(yaw.sin() * pitch.cos(), -pitch.sin(), -yaw.cos() * pitch.cos());
        assert!(!sees_inside(EYE, dir(0.0, 0.0)), "ahead: the windshield");
        assert!(!sees_inside(EYE, dir(0.0, -0.3)), "ahead and up: the windshield");
        assert!(sees_inside(EYE, dir(0.0, 0.7)), "down ahead: the panel");
        assert!(sees_inside(EYE, dir(0.0, -1.4)), "up: the overhead");
        assert!(!sees_inside(EYE, dir(-1.4, 0.15)), "to the left, a little down: the lateral window");
        assert!(sees_inside(EYE, dir(PI, 0.0)), "behind: the bulkhead");
        // The view down over the nose, past the glareshield (the AC: 20 degrees).
        let cut = (0..60).map(|k| k as f32 * 0.5).find(|a| sees_inside(EYE, dir(0.0, a.to_radians()))).unwrap();
        println!("the glareshield cuts the view ahead at {cut:.1} degrees down");
        assert!(cut > 18.0 && cut < 22.5, "{cut}");
    }

    /// From the design eye, the upper DUs' screens clear the glareshield's
    /// foot, and the lower DU clears the ECAM's case.
    #[test]
    fn the_displays_are_in_view() {
        let f = mip();
        let foot = |x: f32| p(x, gs_d(x, GS_BOT), GS_BOT);
        for u in [-INNER_U, 0.0, INNER_U] {
            let top = f.at_h(u, 0.002 + screen::HALF[1][1], 0.025);
            let a = foot(u);
            let ang = |q: Vec3| ((EYE.y - q.y) / (EYE.z - q.z)).atan().to_degrees();
            println!("DU at {u}: screen top {:.1} deg down, glareshield foot {:.1}", ang(top), ang(a));
            assert!(ang(top) > ang(a) + 0.3, "DU at {u} hidden under the glareshield");
        }
    }

    /// The lining's openings are the skin's (`in_glazing`, from the exterior's outlines).
    #[test]
    fn openings_agree_with_the_glazing() {
        let mut bad = 0;
        let mut n = 0;
        for i in 0..60 {
            for j in 0..60 {
                let z = bz(D_FWD + (D_AFT - D_FWD) * i as f32 / 59.0);
                let q = skin_point(z, 0.15 + (PI - 0.3) * j as f32 / 59.0, 0.0);
                let sd = glaze_sd(q);
                let h = q.y + CG_H;
                if sd.abs() > 0.02 && h > 5.85 {
                    n += 1;
                    if (sd < 0.0) != in_glazing(q) {
                        if bad < 12 {
                            println!("disagree at d {:.2} h {h:.2} x {:.2}: sd {sd:.3}, in_glazing {}", q.z + CG_D, q.x, in_glazing(q));
                        }
                        bad += 1;
                    }
                }
            }
        }
        assert!(bad * 50 < n, "{bad} of {n} disagree");
    }

    /// Where each mouse target is on a 1600 x 900 screen (58 degrees of view)
    /// for a few looks from the seat: for scripting `--cursor` / `--click` /
    /// `--wheel` checks. (`A350_VIEWS="yaw_deg,pitch_rad;..."` picks the looks.)
    #[test]
    #[ignore]
    fn where_the_targets_are_on_screen() {
        let model = (SPEC.build)();
        let controls = crate::aircraft::cockpit_controls(&SPEC, &model.pieces);
        let mut plane = crate::plane::Plane::spawn(&SPEC, 0.6, -2.1, 1000.0, 0.0, 120.0);
        if std::env::var("A350_COLD").is_ok() {
            plane.cold_and_dark();
            plane.gear_down = true;
            plane.gear = 1.0;
        }
        let pose = plane.pose(&model.pieces);
        let hs = crate::aircraft::animated_hotspots(&controls, &pose);
        let views: Vec<(f64, f64)> = std::env::var("A350_VIEWS").ok().map(|v| v.split(';').filter_map(|w| { let a: Vec<f64> = w.split(',').filter_map(|x| x.parse().ok()).collect(); (a.len() == 2).then(|| (a[0], a[1])) }).collect()).unwrap_or(vec![(0.0, 0.45), (20.0, 0.85), (0.0, 0.25), (20.0, -1.0), (25.0, 1.0)]);
        // (the window's size: `A350_WH="w,h"`, as the screenshots come out)
        let wh: Vec<f32> = std::env::var("A350_WH").ok().map(|v| v.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or(vec![1600.0, 900.0]);
        let (w, h) = (wh[0], wh[1]);
        let blockers = crate::cockpit::blockers(&model.pieces);
        for (yd, pt) in views {
            let mut head = crate::cockpit::Head::new(yd.to_radians(), pt);
            let mut view = None;
            for _ in 0..40 {
                view = Some(head.update(&SPEC, 0.1, (yd.to_radians(), pt), 58.0, glam::DVec3::ZERO, glam::DQuat::IDENTITY, glam::DVec3::Y, w / h, 1.0));
            }
            let view = view.unwrap();
            let inv = view.rot.inverse().as_quat();
            let t = (view.fov.to_radians() * 0.5).tan();
            println!("view yaw {yd} deg, pitch {pt} rad:");
            for hh in &hs {
                let eye = view.eye.as_vec3();
                let dir = (Vec3::from(hh.at) - eye).normalize();
                let pk = crate::aircraft::pick(&hs, eye, dir);
                let what = match pk {
                    Some(i) => {
                        let depth = (Vec3::from(hs[i].at) - eye).dot(dir) - hs[i].r - 0.005;
                        let occ = crate::cockpit::occluded(&model.pieces, &pose, &blockers, eye, dir, depth);
                        format!("picks {}{}", hs[i].click.or(hs[i].wheel.map(|w| w.0)).or(hs[i].hold).unwrap_or(""), if occ { " OCCLUDED" } else { "" })
                    }
                    None => "picks nothing".into(),
                };
                let v = inv * (Vec3::from(hh.at) - view.eye.as_vec3());
                if v.z >= -0.01 {
                    continue;
                }
                let (x, y) = (v.x / -v.z / (t * w / h), v.y / -v.z / t);
                if x.abs() < 0.98 && y.abs() < 0.98 {
                    let id = hh.click.or(hh.wheel.map(|w| w.0)).or(hh.hold).unwrap_or("");
                    println!("  {:>16} at {:.0},{:.0}  {what}", id, (x + 1.0) * 0.5 * w, (1.0 - y) * 0.5 * h);
                }
            }
        }
    }

    /// The displays are where the screen ids say, and the controls the mouse
    /// works sit on the pieces that show them.
    #[test]
    fn screens_and_targets() {
        let mut b = Builder::default();
        build(&mut b);
        let mut ids = std::collections::BTreeSet::new();
        for pc in &b.pieces {
            for v in &pc.mesh.v {
                if v.mat[0] == mat::DISPLAY && v.mat[3] >= 100.0 {
                    ids.insert(v.mat[3] as u32);
                }
            }
        }
        for id in 100..=113 {
            assert!(ids.contains(&id), "no screen {id}");
        }
        let n = b.pieces.iter().filter(|p| p.hotspot.is_some()).count();
        println!("{n} mouse targets; screens {ids:?}");
        for pc in b.pieces.iter().filter(|p| p.hotspot.is_some()) {
            let h = pc.hotspot.unwrap();
            println!("  {}: {:?}", pc.name, h.click.or(h.wheel.map(|w| w.0)).or(h.hold));
        }
        assert!(n >= 29);
    }
}

#[cfg(test)]
mod shader_size {
    /// How big the aircraft shader gets once the driver inlines every call
    /// (a proxy for its compile time): `cargo test --release inlined_size -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn inlined_size() {
        use crate::aircraft::b747::deck::strings_wgsl;
        let parts = [include_str!("../../shaders/common.wgsl"), include_str!("../../shaders/plane.wgsl")];
        let tail = [concat!(include_str!("../../shaders/deck747.wgsl"), "\n", include_str!("../../shaders/skin747.wgsl"), "\n", include_str!("../../shaders/skindr400.wgsl"), "\n", include_str!("../../shaders/skinpa28.wgsl"), "\n", include_str!("../../shaders/skinbonanza.wgsl"), "\n", include_str!("../../shaders/skinc130.wgsl"), "\n", include_str!("../../shaders/skinb2.wgsl"), "\n", include_str!("../../shaders/skinstarship.wgsl"), "\n", include_str!("../../shaders/skinconcorde.wgsl"), "\n", include_str!("../../shaders/skinsr71.wgsl")), include_str!("../../shaders/pit18.wgsl"), include_str!("../../shaders/deck650.wgsl"), include_str!("../../shaders/deck350.wgsl"), include_str!("../../shaders/skin320.wgsl"), include_str!("../../shaders/deck380.wgsl"), include_str!("../../shaders/skin380.wgsl"), include_str!("../../shaders/deck145.wgsl"), include_str!("../../shaders/deckuh1.wgsl"), include_str!("../../shaders/skinuh1.wgsl")];
        let src = format!("{}\n{}\n{}\n{}", parts[0], parts[1], strings_wgsl(), tail.join("\n"));
        let m = naga::front::wgsl::parse_str(&src).unwrap();
        let mut memo: std::collections::HashMap<naga::Handle<naga::Function>, u64> = Default::default();
        fn calls(b: &naga::Block, out: &mut Vec<naga::Handle<naga::Function>>) {
            for s in b.iter() {
                match s {
                    naga::Statement::Call { function, .. } => out.push(*function),
                    naga::Statement::Block(b) => calls(b, out),
                    naga::Statement::If { accept, reject, .. } => { calls(accept, out); calls(reject, out); }
                    naga::Statement::Switch { cases, .. } => for c in cases { calls(&c.body, out) },
                    naga::Statement::Loop { body, continuing, .. } => { calls(body, out); calls(continuing, out); }
                    _ => {}
                }
            }
        }
        fn size(m: &naga::Module, h: naga::Handle<naga::Function>, memo: &mut std::collections::HashMap<naga::Handle<naga::Function>, u64>) -> u64 {
            if let Some(&s) = memo.get(&h) { return s; }
            let f = &m.functions[h];
            let mut cs = Vec::new();
            calls(&f.body, &mut cs);
            let s = f.expressions.len() as u64 + cs.iter().map(|&c| size(m, c, memo)).sum::<u64>();
            memo.insert(h, s);
            s
        }
        let mut top: Vec<(String, u64)> = m.functions.iter().map(|(h, f)| (f.name.clone().unwrap_or_default(), size(&m, h, &mut memo))).collect();
        top.sort_by(|a, b| b.1.cmp(&a.1));
        for (n, s) in top.iter().filter(|t| t.1 > 2500 || t.0.ends_with("350") || ["str_at","num_at","txt350","num350","glyph_ink","glyph_d","rtext","str_len","str_glyph","legend350","eng_ed350"].contains(&t.0.as_str())) { println!("{s:>10} {n}"); }
        for ep in &m.entry_points {
            let mut cs = Vec::new();
            calls(&ep.function.body, &mut cs);
            let s = ep.function.expressions.len() as u64 + cs.iter().map(|&c| size(&m, c, &mut memo)).sum::<u64>();
            if ep.name.starts_with("fs") { println!("entry {} {s}", ep.name); }
        }
    }
}

#[cfg(test)]
mod aim {
    use super::*;
    /// (Review aid, run by hand: where each target shows on a 1600x900
    /// screenshot from the captain's seat, for scripted --click checks.)
    #[test]
    #[ignore]
    fn print_hotspot_pixels() {
        use glam::DVec3;
        let s = &crate::aircraft::a350::SPEC;
        let model = (s.build)();
        let controls = crate::aircraft::cockpit_controls(s, &model.pieces);
        let mut plane = crate::plane::Plane::spawn(s, 0.6, -2.1, 1000.0, 0.0, 55.0);
        if std::env::var("COLD").is_ok() {
            (plane.ignition, plane.sys.elec.master, plane.throttle, plane.running, plane.parking_brake) = (false, false, 0.0, false, true);
        }
        let targets = crate::aircraft::animated_hotspots(&controls, &plane.pose(&model.pieces));
        let views: Vec<(f64, f64)> = std::env::var("VIEWS").unwrap_or("0,0.42".into()).split(';').map(|v| { let a: Vec<f64> = v.split(',').map(|x| x.parse().unwrap()).collect(); (a[0], a[1]) }).collect();
        let fov: f64 = std::env::var("FOV").ok().and_then(|f| f.parse().ok()).unwrap_or(60.0);
        let smooth = |a: f64, b: f64, x: f64| { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) };
        for (yd, p) in views {
            let y = yd.to_radians();
            let side = smooth(0.9, 1.8, y.abs());
            let back = smooth(1.9, 2.7, y.abs());
            let down = smooth(0.3, 0.9, p) * (1.0 - side * 0.5);
            let upl = smooth(-0.25, -0.7, p);
            let mut lean = if y < 0.0 { DVec3::new(-0.06, 0.0, -0.04) * side + DVec3::new(0.04, 0.01, 0.06) * back } else { DVec3::new(0.10, -0.01, -0.05) * side + DVec3::new(0.03, 0.01, 0.07) * back };
            lean += DVec3::new(0.0, -0.04, -0.07) * down + DVec3::new(0.0, -0.01, 0.04) * upl;
            let q = crate::cockpit::look(y, p);
            let neck = DVec3::new(0.0, -0.075, 0.085);
            let eye = s.eye.as_dvec3() + lean + neck - q * neck;
            let ty = (fov.to_radians() * 0.5).tan();
            let tx = ty * 1600.0 / 900.0;
            println!("view yaw {yd} pitch {p}:");
            for h in &targets {
                let c = q.inverse() * (Vec3::from(h.at).as_dvec3() - eye);
                if c.z >= -0.01 { continue; }
                let (xn, yn) = (c.x / (-c.z * tx), c.y / (-c.z * ty));
                if xn.abs() > 1.0 || yn.abs() > 1.0 { continue; }
                let id = h.click.or(h.wheel.map(|w| w.0)).or(h.hold).unwrap_or("?");
                println!("  {id:16} {:7.1} {:6.1}", (xn + 1.0) * 800.0, (1.0 - yn) * 450.0);
            }
        }
    }
}
