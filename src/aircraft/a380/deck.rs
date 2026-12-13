//! The A380-800's flight deck: Airbus's two-crew "glass" deck with side-stick
//! controllers, eight interchangeable display units and the keyboard and
//! cursor control units (KCCU) that make most of them interactive.
//!
//! # Layout (as built here)
//!
//! - The main instrument panel: across it the five portrait display units
//!   of the top row, captain's PFD and ND, the Engine/Warning Display in the
//!   middle, the first officer's ND and PFD; the onboard information
//!   terminals (OIT, the OIS's two landscape screens) on its outboard ends,
//!   turned toward each pilot. Under the E/WD the lower centre panel slopes
//!   back to the pedestal with the three displays of the lower row: the
//!   captain's MFD, the System Display, the first officer's MFD. On the knee
//!   panels: the integrated standby instrument (ISIS) left of the lower centre
//!   panel; right of it the landing gear panel (the NLG / WLG / BLG lights,
//!   the gear lever, the BODY ACCU pressure gauge, the AUTO BRK selector, RTO
//!   and A-SKID, the clock); under each PFD the display unit control panel and
//!   the slot of the stowed table.
//! - The glareshield: the AFS control panel ("FCU") in the middle (SPD/MACH,
//!   HDG/TRK, ALT and V/S windows and knobs; LOC, AP1, AP2, A/THR, APPR, ALT,
//!   METER and the SPD MACH and HDG-V/S TRK-FPA buttons), an EFIS control
//!   panel each side (baro window and knob, LS, VV, the ND mode and range
//!   knobs and its filter buttons), and outboard MASTER WARN / MASTER CAUT,
//!   AUTO LAND and the side-stick priority lights.
//! - The pedestal: forward, the two KCCUs (keyboard, track ball and click
//!   button, the display keys) either side of the four thrust levers
//!   (reverse latches on the inboard two only, as only engines 2 and 3 have
//!   reversers); the speed brake lever (left) and the flap lever (0, 1, 2, 3,
//!   FULL; right) beside the ENG MASTER 1-4 levers with their FIRE / FAULT
//!   lights; aft of them the ECAM control panel, the two RMPs, the trim panel
//!   (pitch trim switch, rudder trim knob and display, RESET), the PARK BRK
//!   handle, the surveillance panel, the cockpit door panel and the printer.
//! - The overhead, forward to aft in its three columns (the A320 family's
//!   arrangement, which the A380 keeps): wipers, exterior lights, APU,
//!   signs, interior lights; anti-ice and ENG START (selector and MAN START);
//!   AIR and PRESS; ELEC (BAT 1, ESS BAT, APU BAT, BAT 2, the external power
//!   and generator buttons); FUEL; HYD; ENG and APU FIRE; on the left the
//!   calls, oxygen, recorder and evacuation, emergency electrical power,
//!   flight controls (PRIM, SEC) and ADIRS; on the right the calls, cargo
//!   smoke, ventilation, ENG MAN START, fuel jettison and flight controls.
//! - The side consoles with the side-stick (moving with the pitch and roll
//!   input), the tiller ahead of it, the oxygen mask stowage, the
//!   loudspeaker and the lateral console's controls; the rudder pedals; the
//!   two pilot seats, the third and fourth occupants' seats behind them; the
//!   lining with its window trims (`window_frames`, round every opening
//!   `dims::window` cuts), sun visors on their rails, the floor, the aft
//!   bulkhead with the cockpit door.
//!
//! # Sources
//!
//! - FlyByWire Simulations, A380X pilot briefing (a community reference
//!   compiled from Airbus documents; secondary, used for names and functions,
//!   not dimensions): flight deck overviews
//!   https://docs.flybywiresim.com/pilots-corner/a380x/a380x-briefing/flight-deck/
//!   (panel names on the overhead, glareshield and main panel, pedestal),
//!   AFS CP https://docs.flybywiresim.com/pilots-corner/a380x/a380x-briefing/flight-deck/glareshield/afs
//!   (knobs and buttons), centre right panel
//!   https://docs.flybywiresim.com/pilots-corner/a380x/a380x-briefing/flight-deck/main-panel/center-right
//!   (NLG/WLG/BLG lights, BODY ACCU 4,872-5,000 psi green, AUTO BRK, RTO,
//!   A-SKID, gear lever, clock), thrust levers
//!   https://docs.flybywiresim.com/pilots-corner/a380x/a380x-briefing/flight-deck/pedestal/throttle
//!   (IDLE, CLB, FLX/MCT, TOGA detents; reverser levers 2 and 3), engine
//!   masters https://docs.flybywiresim.com/pilots-corner/a380x/a380x-briefing/flight-deck/pedestal/engine-master
//!   (FIRE red, FAULT amber), trim panel
//!   https://docs.flybywiresim.com/pilots-corner/a380x/a380x-briefing/flight-deck/pedestal/trim-panel
//!   (pitch trim switch, rudder trim knob, display and RESET).
//! - Aviation Today, "A380 innovations: a balancing act" (2003),
//!   https://www.aviationtoday.com/2003/03/01/a380-innovations-a-balancing-act/ :
//!   eight identical interchangeable LCD units; the two MFDs at the centre
//!   flank the system display.
//! - Flight International, "Pilot's perspective" (A380 flight test report),
//!   https://flightglobal.com/pilots-perspective/48369.article : the KCCUs
//!   either side of the power levers each with its MFD; the track ball in the
//!   KCCU's palm rest; all displays interactive but the PFD and the E/WD.
//! - Photographs of production flight decks (Wikimedia Commons, category
//!   "Cockpits of Airbus A380") for proportions, colours and what stands
//!   where: the whole forward deck of F-WWOW (the top row, the SD between
//!   the MFDs, the KCCUs, the gear lever right of the lower centre panel,
//!   the side-sticks and seats)
//!   https://commons.wikimedia.org/wiki/File:Airbus_A380_cockpit.jpg ; the
//!   captain's side, glareshield and windshield of Air France's F-HPJC
//!   https://commons.wikimedia.org/wiki/File:Cockpit_of_Air_France_A380_F-HPJC_(4942537307).jpg ;
//!   the pedestal of Lufthansa's D-AIMD (PARK BRK, rudder and pitch trim,
//!   speed brake, ENG MASTER 1-4, the thrust levers, an RMP, the ECAM CP)
//!   https://commons.wikimedia.org/wiki/File:A380_switches_and_knobs_and_levers.jpg ;
//!   the side-stick
//!   https://commons.wikimedia.org/wiki/File:Airbus_A380_cockpit_zoom_on_sidestick.JPG .
//!
//! The deck's positions are estimates scaled from the photographs to the
//! envelope in `dims` (itself estimated round the published eye, AC p151):
//! no drawing gives them. The display units are taken as 158 x 211 mm active
//! area in a 208 x 248 mm case [est]. The pedestal's top rises from the lower
//! centre panel (about 0.35 m over the floor) to `dims::PED_TOP_Y` at its aft
//! part; the glareshield's lip is `dims::GLARE_Y` / `GLARE_Z` and the thrust
//! levers pivot at `dims::PED_LEVER_Z` (the dims tests check the view over
//! the nose against them); the gear lever stands right of the lower centre
//! panel, on the first officer's knee panel.
//!
//! # The displays (`deck380.wgsl`)
//!
//! Each screen is a `mat::DISPLAY` quad whose `extra` is one of
//! `screen::*` (100 and up; plane.wgsl sends those to `display380`), uv -1..1
//! across and up the screen as the pilot sees it; `screen::HALF` gives each
//! one's half size. The pushbuttons' lit legends are DISPLAY quads too, of
//! one shape (`LIT_ASP`), whose `extra` is `screen::LIT + 128 x string + code`
//! (`lit::code`: the colour and the simulated condition that lights it).
//! deck380.wgsl's header lists what each display shows and what is
//! simplified.
//!
//! # Clickable controls (`aircraft::Hotspot`, each on its own moving piece)
//!
//! - "thrust lever" x4: wheel = throttle; the inboard two (2 and 3) also
//!   hold = reversers (their reverse latches lift with the reversers).
//! - "engine master" x4: click = `ignition` (the simulator's one fuel
//!   control; all four move together, `Input::FuelControl(0)`).
//! - "engine start selector" (overhead ENG START panel): hold = `starter`
//!   (turns to IGN START while the starter runs).
//! - "battery 1" / "battery 2" (overhead ELEC, BAT 1 and BAT 2): click =
//!   `battery_l` / `battery_r` (the one battery master stays on while either
//!   is in: `Plane::pair_on`); the buttons stand out when released (OFF).
//! - "gear lever": click = `gear`. "flap lever": wheel, a detent a notch
//!   (the simulator's six stops: 0, 1, 1+F, 2, 3, FULL; the plate prints
//!   0, 1, 2, 3, FULL as the real lever's, its "1" between the 1 and 1+F
//!   stops, which the real lever's single 1 detent covers). "speed brake
//!   lever": click. "park brake
//!   handle": click. "pitch trim switch": wheel = pitch trim.
//! - "rudder pedal" (captain's two): hold = left / right toe brake.
//! - "landing light switch" x2 (overhead EXT LT, LAND L and R): click.
//! - "integral light knob" (overhead INT LT, OVHD INTEG LT): click =
//!   `panel_lights`; "dome light switch" (the DOME toggle on the overhead's
//!   forward right panel): click = `dome_light` (the real one has BRT, DIM
//!   and OFF; the simulator's is on or off).
//! - AFS CP: "AP1 button", "AP2 button" (click = `ap`), "A/THR button"
//!   (`ap_at`), "LOC button" (`ap_nav`), "APPR button" (`ap_apr`), "ALT
//!   button" (`ap_alt`, level off); "SPD knob" (wheel = speed target), "HDG
//!   knob" (wheel = heading, click = HDG mode), "ALT knob" (wheel = altitude
//!   target), "V/S knob" (wheel = V/S target, click = V/S mode).
//! - "baro knob" x2 (EFIS CPs): click = baro to QNH. "RMP knob" (captain's
//!   RMP): wheel = tune the next / previous NAV station.
//!
//! A cold-and-dark start with the mouse alone: BAT 1 (or 2), the four
//! ENG MASTERs ON, hold the ENG START selector, thrust levers.
//!
//! # Simplified or decorative
//!
//! One engine state drives all four Trents: the four masters move together,
//! the selector's hold is the one starter, the E/WD's four engines read
//! alike. Decorative: everything on the overhead but BAT 1 / 2, the ENG
//! START selector, LAND L / R, OVHD INTEG LT and DOME; the APU (not simulated), fire handles,
//! fuel pumps and valves, hydraulics, bleeds, packs and pressurisation,
//! anti-ice, the other lights and signs; the FD, SPD MACH, HDG-V/S TRK-FPA
//! and METER buttons, the EFIS filters and ND mode and range knobs (the ND
//! shows ARC at 40 NM); the KCCU keys and track balls, the MFD and OIT
//! pages (a made-up flight plan and documents), the ECAM control panel (the
//! SD picks its page from the flight phase), the RMP keys and the first
//! officer's RMP, the surveillance and door panels, the printer, the
//! autobrake selector, RTO and A-SKID, the rudder trim (not simulated: it
//! reads 0.0), the first officer's toe brakes, the tiller (it turns with
//! the nose wheel but is not a mouse target: there is no steering action),
//! the second autopilot (AP1 and AP2 both work the one autopilot). Lit
//! legends follow the simulated state where it has one (the FCU's mode
//! bars, MASTER WARN / CAUT, FD on), the dark-cockpit rest stays out.
//!
//! # Known departures
//!
//! - The A380's real SD sits between the MFDs as here, but every dimension
//!   of the panels, the pedestal and the overhead is estimated.
//! - The flap lever has the simulator's six stops; the real lever five.
use super::dims::*;
use crate::aircraft::b747::deck::{legend_mat, rect, screen_quad, sid, style, Face};
use crate::aircraft::fa18::pit as hp;
use crate::aircraft::Hotspot;
use crate::airframe::*;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::FRAC_PI_2;

// ---------------------------------------------------------------- the displays

/// What the screens show (`mat::DISPLAY` extra); keep in step with deck380.wgsl.
pub mod screen {
    /// The top row, left to right, and the lower row.
    pub const PFD_L: f32 = 100.0;
    pub const ND_L: f32 = 101.0;
    pub const EWD: f32 = 102.0;
    pub const ND_R: f32 = 103.0;
    pub const PFD_R: f32 = 104.0;
    pub const MFD_L: f32 = 105.0;
    pub const SD: f32 = 106.0;
    pub const MFD_R: f32 = 107.0;
    /// The onboard information terminals, captain's and first officer's.
    pub const OIT_L: f32 = 108.0;
    pub const OIT_R: f32 = 109.0;
    /// The integrated standby instrument; the clock (UTC, chrono, elapsed time).
    pub const ISIS: f32 = 110.0;
    pub const CLOCK: f32 = 111.0;
    /// The AFS control panel's windows.
    pub const FCU_SPD: f32 = 112.0;
    pub const FCU_HDG: f32 = 113.0;
    pub const FCU_ALT: f32 = 114.0;
    pub const FCU_VS: f32 = 115.0;
    /// The rudder trim's display, the BODY ACCU pressure gauge, the RMPs'
    /// windows, the landing gear lights (NLG, WLG, BLG), the EFIS CPs' baro windows.
    pub const RUD_TRIM: f32 = 116.0;
    pub const ACCU: f32 = 117.0;
    pub const RMP_L: f32 = 118.0;
    pub const RMP_R: f32 = 119.0;
    pub const GEAR: f32 = 120.0;
    pub const BARO_L: f32 = 121.0;
    pub const BARO_R: f32 = 122.0;
    /// Half width and half height (m) of each screen, by id - 100.
    pub const HALF: [[f32; 2]; 23] = [
        DU, DU, DU, DU, DU, DU, DU, DU,
        [0.100, 0.072], [0.100, 0.072],
        [0.040, 0.040], [0.024, 0.019],
        [0.021, 0.0085], [0.021, 0.0085], [0.028, 0.0085], [0.021, 0.0085],
        [0.017, 0.0068], [0.019, 0.019], [0.040, 0.0095], [0.040, 0.0095],
        [0.034, 0.010], [0.019, 0.0072], [0.019, 0.0072],
    ];
    /// A display unit's active area (158 x 211 mm [est]).
    pub const DU: [f32; 2] = [0.079, 0.1055];
    /// The lit legends: `LIT + 128 x string + lit::code(..)`.
    pub const LIT: f32 = 100_000.0;
}

/// What lights a pushbutton's legend, and in which colour (`lit::code`);
/// keep in step with deck380.wgsl `lit380`. (Every condition the shader
/// knows, though not every one lights a legend yet.)
#[allow(dead_code)]
pub mod lit {
    pub const WHITE: u32 = 0;
    pub const AMBER: u32 = 1;
    pub const BLUE: u32 = 2;
    pub const GREEN: u32 = 3;
    pub const RED: u32 = 4;
    /// Never lit: the dark cockpit's legends (the faint legend shows).
    pub const NEVER: u32 = 0;
    /// Lit while the bus is powered.
    pub const POWER: u32 = 1;
    /// The autopilot engaged; the autothrust; LOC (NAV) mode; APPR; ALT hold; V/S.
    pub const AP: u32 = 2;
    pub const ATHR: u32 = 3;
    pub const LOC: u32 = 4;
    pub const APPR: u32 = 5;
    pub const ALT: u32 = 6;
    pub const VS: u32 = 7;
    /// The engines running; the starter turning them.
    pub const RUN: u32 = 8;
    pub const START: u32 = 9;
    /// The master warning and caution (deck380.wgsl `master380`).
    pub const WARN: u32 = 10;
    pub const CAUT: u32 = 11;
    /// The parking brake set.
    pub const PARK: u32 = 12;
    pub const fn code(cond: u32, col: u32) -> f32 {
        (cond * 5 + col) as f32
    }
}

/// The flap lever's CONF at a notch of the simulator's (the hover label).
pub fn conf_name(notch: u8) -> &'static str {
    super::flight::CONF_NAMES.get(notch as usize).copied().unwrap_or("FULL")
}

/// VLS, the PFD's lowest selectable speed (kt, indicated): 1.23 times the
/// 1 g stall speed at this weight with the flaps and slats where they are
/// now, the stall from the flight model's own CLmax (`Plane::stall_alpha`,
/// as the 1 g stall in plane.rs's A380 tests). Airbus's VLS likewise comes
/// from the weight and the configuration, not from the angle of attack.
pub fn vls_kt(p: &crate::plane::Plane) -> f64 {
    use crate::plane::{cas_from, density, RHO0};
    let s = p.spec;
    let cl_max = (s.cl0 + s.flap_cl * p.flaps + s.cl_a * p.stall_alpha()).max(0.1);
    let vs_eas = (2.0 * p.mass() * 9.81 / (RHO0 * s.wing_area * cl_max)).sqrt();
    let (_, _, h) = crate::geo::pos_to_lla(p.pos);
    1.23 * cas_from(vs_eas * (RHO0 / density(h)).sqrt(), h) * 1.943_84
}

/// The A380's own values in the cockpit globals (main.rs `cockpit_globals`),
/// in the slots the piston aircraft's gauges use and the A380 does not
/// (common.wgsl `Globals::cockpit`): row 0's w, VLS (kt, `vls_kt`); row 2's
/// x, the flap lever's notch plus half the slats' extension (0..1), so
/// deck380.wgsl can tell CONF 1 (slats, no flaps) from clean.
pub fn globals(p: &crate::plane::Plane, data: &mut [[f32; 4]; 22]) {
    data[0][3] = vls_kt(p) as f32;
    data[2][0] = p.flap_set as f32 + 0.5 * p.slats.clamp(0.0, 1.0) as f32;
}

/// The lit legends' quads all have this aspect (half width / half height).
pub const LIT_ASP: f32 = 2.2;

// ---------------------------------------------------------------- materials

/// Airbus's blue-grey panels (linear) and their darker frames.
const PANEL_COL: Vec3 = Vec3::new(0.105, 0.122, 0.148);
const PANEL: Mat = mt(mat::PLASTIC, 0.105, 0.122, 0.148).pat(pat::PANEL);
const PANEL_DK: Mat = mt(mat::PLASTIC, 0.058, 0.066, 0.080).pat(pat::PANEL);
const DU_BEZEL: Mat = mt(mat::PLASTIC, 0.030, 0.032, 0.037).pat(pat::PANEL);
const MASK: Mat = mt(mat::PLASTIC, 0.008, 0.008, 0.009);
const GLARE: Mat = mt(mat::FABRIC, 0.016, 0.018, 0.022);
const LINER: Mat = mt(mat::PLASTIC, 0.40, 0.41, 0.42).pat(pat::LINING);
const LINER_LOW: Mat = mt(mat::PLASTIC, 0.16, 0.175, 0.20);
const TRIM_MAT: Mat = mt(mat::PLASTIC, 0.30, 0.31, 0.325);
const CARPET: Mat = mt(mat::FABRIC, 0.032, 0.037, 0.048).pat(pat::CARPET);
const LEATHER: Mat = mt(mat::FABRIC, 0.050, 0.056, 0.072).pat(pat::SEAT);
const SEAT_SHELL: Mat = mt(mat::PLASTIC, 0.085, 0.092, 0.105);
const KEY: Mat = mt(mat::PLASTIC, 0.020, 0.021, 0.024);
const CAP: Mat = mt(mat::PLASTIC, 0.011, 0.011, 0.012);
const GRIP: Mat = mt(mat::PLASTIC, 0.016, 0.016, 0.018);
const POLISH: Mat = mt(mat::ALU, 0.70, 0.71, 0.72);
const RED_PAINT: Mat = mt(mat::PAINT, 0.42, 0.03, 0.02);
const HARNESS: Mat = mt(mat::FABRIC, 0.06, 0.065, 0.08).pat(pat::WEBBING);

// ---------------------------------------------------------------- where things are

/// Body point at `x` right, drawing station `d` behind the nose tip, `h` above the ground.
fn p(x: f32, d: f32, h: f32) -> Vec3 {
    Vec3::new(x, by(h), bz(d))
}
const FLOOR: f32 = DECK_FLOOR_Y;
/// The published view over the nose: 19.5° down from the eye. Nothing the
/// deck builds ahead of the eye stands above this line (the glareshield's
/// aft edge stays a little under it).
fn over_nose_y(z: f32) -> f32 {
    EYE.y - (EYE.z - z).max(0.0) * 19.5f32.to_radians().tan()
}

/// The main panel's lean (top aft) and its face through the middle of its height.
const PT: f32 = 0.12;
fn panel_face() -> Face {
    Face::new(Vec3::new(0.0, (PANEL_TOP_Y + PANEL_BOT_Y) * 0.5, PANEL_Z), Vec3::X, Vec3::new(0.0, PT.cos(), PT.sin()))
}
/// Half height of the main panel along its face.
fn ph() -> f32 {
    (PANEL_TOP_Y - PANEL_BOT_Y) * 0.5 / PT.cos()
}
/// The flat part's half width; outboard of it the wings with the OITs, turned aft by `WING_A`.
const PW: f32 = 0.70;
const WING_W: f32 = 0.34;
const WING_A: f32 = 0.52;
/// The top row's display units: their middles across the panel, the row's height on it, the case's half size.
const DU_U: [f32; 5] = [-0.505, -0.252, 0.0, 0.252, 0.505];
const DU_V: f32 = 0.048;
const DU_CASE: [f32; 2] = [0.104, 0.124];
/// The lower centre panel: its top edge on the main panel (v), its length down its face, its slope back from vertical, half width.
const LOW_V: f32 = DU_V - DU_CASE[1] - 0.004;
const LOW_LEN: f32 = 0.262;
const LOW_A: f32 = 0.80;
const LOW_W: f32 = 0.335;
fn lower_face() -> Face {
    let top = panel_face().at(0.0, LOW_V);
    let ay = Vec3::new(0.0, LOW_A.cos(), -LOW_A.sin());
    Face::new(top - ay * (LOW_LEN * 0.5), Vec3::X, ay)
}
/// The glareshield's face (the AFS CP and EFIS CPs): its lean (top aft),
/// half height and half width; its top edge is the lip, `dims::GLARE_Y` /
/// `GLARE_Z`.
const GLARE_T: f32 = 0.30;
const GLARE_HH: f32 = 0.053;
const GLARE_HW: f32 = 0.96;
fn glare_face() -> Face {
    let ay = Vec3::new(0.0, GLARE_T.cos(), GLARE_T.sin());
    Face::new(Vec3::new(0.0, GLARE_Y, GLARE_Z) - ay * GLARE_HH, Vec3::X, ay)
}
/// The pedestal: where its top rises to `PED_TOP_Y` (drawing station), the
/// forward part's half width and where it narrows to `PED_HALF_W`.
const PED_RISE_D: f32 = 3.00;
const PED_W1: f32 = LOW_W;
const PED_NARROW_D: f32 = 2.95;
/// The pedestal's top at station z (body y).
fn ped_top(z: f32) -> f32 {
    let lf = lower_face();
    let b = lf.at(0.0, -LOW_LEN * 0.5);
    let zr = bz(PED_RISE_D);
    if z >= zr {
        PED_TOP_Y
    } else {
        b.y + (PED_TOP_Y - b.y) * ((z - b.z) / (zr - b.z)).clamp(0.0, 1.0)
    }
}
fn ped_front_z() -> f32 {
    lower_face().at(0.0, -LOW_LEN * 0.5).z
}
/// The pedestal's top face at station d (centred on x 0), tilted with the rise.
fn ped_face(d: f32) -> Face {
    let z = bz(d);
    let (a, b) = (Vec3::new(0.0, ped_top(z - 0.01), z - 0.01), Vec3::new(0.0, ped_top(z + 0.01), z + 0.01));
    // up on the face = forward (toward the panel), as the pilots read it
    Face::new(Vec3::new(0.0, ped_top(z), z), Vec3::X, a - b)
}
/// The thrust levers (x, engines 1 to 4), their pivots' height (at
/// `dims::PED_LEVER_Z`) and the grip's distance from the pivot.
const THR_X: [f32; 4] = [-0.078, -0.026, 0.026, 0.078];
const THR_PIVOT_H: f32 = 6.40;
const THR_ARM: f32 = 0.235;
/// The engine masters (x as the thrust levers), the speed brake and flap levers' station and x.
const MASTER_D: f32 = 2.87;
const LEVER_D: f32 = 2.89;
const LEVER_X: f32 = 0.215;
/// The overhead: its face from the forward edge (d 2.70 at `OVHD_LOW_Y`)
/// rising aft along the ceiling; how long it is along its face.
const OH_A: f32 = 0.385;
const OH_LEN: f32 = 1.38;
fn oh_face() -> Face {
    // up on the face is aft: legends read from the seat, looking up and forward
    Face::new(Vec3::new(0.0, OVHD_LOW_Y, OVHD_FWD_Z), Vec3::X, Vec3::new(0.0, OH_A.sin(), OH_A.cos()))
}
/// The side consoles: inner edge (|x|), stations.
const CON_X: f32 = 0.80;
const CON_D: [f32; 2] = [2.30, 3.70];
/// The side-stick's pivot (on the console) below the grip's top `SIDESTICK`.
const STICK_LEN: f32 = 0.125;

// ---------------------------------------------------------------- printing and small parts

/// A printed legend (white) on `bg`, glyph height h, sized to its text.
fn word_on(m: &mut Mesh, f: &Face, u: f32, v: f32, h: f32, s: &str, bg: Vec3) {
    let n = s.chars().count().max(1) as f32;
    let hw = (n * 1.45 - 0.45) * h * 0.25 + h * 0.3;
    let id = if s.is_empty() { 0 } else { sid(s) };
    rect(m, &legend_mat(style::TEXT, id, bg), f.at_h(u, v, 0.0004), f.ax, f.ay, hw, h * 0.72);
}
fn word(m: &mut Mesh, f: &Face, u: f32, v: f32, h: f32, s: &str) {
    word_on(m, f, u, v, h, s, PANEL_COL);
}
/// A name printed over a control, as small as it must be to fit `room` across.
fn name(m: &mut Mesh, f: &Face, u: f32, v: f32, room: f32, s: &str) {
    if s.is_empty() {
        return;
    }
    let n = s.chars().count() as f32;
    word(m, f, u, v, (room * 0.47 / ((n * 1.45 - 0.45) * 0.25 + 0.3)).min(0.0042), s);
}
/// A panel plate standing proud, a Dzus fastener in each corner; its face is 4 mm up.
fn plate(m: &mut Mesh, f: &Face, u0: f32, v0: f32, u1: f32, v1: f32, seed: f32) {
    let (cu, cv) = ((u0 + u1) * 0.5, (v0 + v1) * 0.5);
    let (hu, hv) = ((u1 - u0) * 0.5 - 0.0007, (v1 - v0) * 0.5 - 0.0007);
    m.rbox(&PANEL, f.at_h(cu, cv, 0.0014), Vec3::new(hu, hv, 0.0026), 0.0012, f.rot());
    for (k, (du, dv)) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].iter().enumerate() {
        m.screw(&mt(mat::SCREW, 0.20, 0.21, 0.23).x(1.0), f.at_h(cu + du * (hu - 0.0045), cv + dv * (hv - 0.0045), 0.0040), f.n(), 0.0021, seed + k as f32);
    }
}
fn on(f: &Face) -> Face {
    f.sub(0.0, 0.0, 0.0040)
}
/// A lit legend on a button: a DISPLAY quad `LIT_ASP` wide for its height.
#[allow(clippy::too_many_arguments)]
fn lit_quad(m: &mut Mesh, f: &Face, u: f32, v: f32, h: f32, hw: f32, s: &str, code: f32) {
    let id = screen::LIT + if s.is_empty() { 0.0 } else { sid(s) as f32 } * 128.0 + code;
    screen_quad(m, &mt(mat::DISPLAY, 0.0, 0.0, 0.0).x(id), f.at_h(u, v, h), f.ax, f.ay, hw, hw / LIT_ASP);
}
/// Half size of a pushbutton's cap.
const PB: f32 = 0.0105;
/// An Airbus pushbutton switch: a square dark cap, its upper legend (FAULT,
/// FIRE, AVAIL...) and lower one (OFF, ON...), each lit by its code.
fn pb(m: &mut Mesh, f: &Face, u: f32, v: f32, top: (&str, f32), bot: (&str, f32)) {
    m.rbox(&CAP, f.at_h(u, v, 0.0042), Vec3::new(PB, PB, 0.0042), 0.0012, f.rot());
    let hw = PB * 0.82;
    if !top.0.is_empty() {
        lit_quad(m, f, u, v + PB * 0.45, 0.0085, hw, top.0, top.1);
    }
    if !bot.0.is_empty() {
        lit_quad(m, f, u, v - PB * 0.45, 0.0085, hw, bot.0, bot.1);
    }
}
/// A pushbutton with its name printed on the cap and a lit bar under it (the AFS CP's).
fn bar_pb(m: &mut Mesh, f: &Face, u: f32, v: f32, s: &str, code: f32) {
    m.rbox(&mt(mat::PLASTIC, 0.035, 0.037, 0.042), f.at_h(u, v, 0.0042), Vec3::new(0.0095, 0.0080, 0.0042), 0.0015, f.rot());
    rect(m, &legend_mat(style::TEXT, sid(s), Vec3::new(0.035, 0.037, 0.042)), f.at_h(u, v + 0.0025, 0.0086), f.ax, f.ay, 0.0075, 0.0030);
    lit_quad(m, f, u, v - 0.0040, 0.0086, 0.0066, "", code);
}
/// A knob (black, white pointer).
fn knob(m: &mut Mesh, f: &Face, u: f32, v: f32, r: f32, seed: f32) {
    hp::knob(m, f, u, v, r, seed, false);
}
/// A bat-handle toggle switch (decorative), up or down.
fn toggle(m: &mut Mesh, f: &Face, u: f32, v: f32, up: bool) {
    let c = f.at(u, v);
    let n = f.n();
    m.lathe(&CHROME, c, n, &[[0.0050, 0.0], [0.0050, 0.0016], [0.0038, 0.0020], [0.0038, 0.0038], [0.0, 0.0040]], 8, false);
    let tip = c + n * 0.014 + f.ay * if up { 0.005 } else { -0.005 };
    m.tube(&CHROME, &[c + n * 0.004, tip], &|t| 0.0016 + 0.0005 * t, 8, true);
    m.dome(&CHROME, tip, (tip - c).normalize(), 0.0023, 0.0018, 8, 0.0);
}
/// A guarded pushbutton (red guard for the ones that matter).
fn guarded(m: &mut Mesh, f: &Face, u: f32, v: f32, top: &str, bot: &str, red: bool) {
    pb(m, f, u, v, (top, lit::code(lit::NEVER, lit::AMBER)), (bot, lit::code(lit::NEVER, lit::WHITE)));
    let col = if red { RED_PAINT } else { mt(mat::PLASTIC, 0.03, 0.03, 0.032) };
    m.rbox(&col, f.at_h(u, v + PB + 0.002, 0.012), Vec3::new(PB + 0.0025, 0.0018, 0.0085), 0.0010, f.rot());
}
/// A small readout window (a `screen` id).
fn readout(m: &mut Mesh, f: &Face, u: f32, v: f32, id: f32) {
    let [hw, hh] = screen::HALF[(id - 100.0) as usize];
    m.rbox(&MASK, f.at_h(u, v, 0.0008), Vec3::new(hw + 0.0025, hh + 0.0025, 0.0010), 0.0008, f.rot());
    screen_quad(m, &mt(mat::DISPLAY, 0.0, 0.0, 0.0).x(id), f.at_h(u, v, 0.0019), f.ax, f.ay, hw, hh);
}
/// A display unit: the case, the black mask, the screen under its glass, the
/// screws, the brightness knob and the light sensor along the bottom.
fn du(m: &mut Mesh, f: &Face, u: f32, v: f32, id: f32, seed: f32) {
    let [hx, hy] = DU_CASE;
    let rot = f.rot();
    m.rbox(&DU_BEZEL, f.at_h(u, v, 0.010), Vec3::new(hx, hy, 0.010), 0.006, rot);
    let [sx, sy] = screen::DU;
    m.rbox(&MASK, f.at_h(u, v + 0.005, 0.0202), Vec3::new(sx + 0.005, sy + 0.005, 0.0006), 0.002, rot);
    screen_quad(m, &mt(mat::DISPLAY, 0.0, 0.0, 0.0).x(id), f.at_h(u, v + 0.005, 0.0210), f.ax, f.ay, sx, sy);
    for (k, (du, dv)) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].iter().enumerate() {
        m.screw(&SCREW_BLACK, f.at_h(u + du * (hx - 0.0045), v + dv * (hy - 0.0045), 0.0202), f.n(), 0.0017, seed + k as f32);
    }
    let g = f.sub(0.0, 0.0, 0.0202);
    knob(m, &g, u + hx - 0.016, v - hy + 0.0085, 0.0034, seed + 9.0);
    m.disc(&mt(mat::GLASS, 0.0, 0.0, 0.0), g.at_h(u - hx + 0.014, v - hy + 0.0085, 0.0002), f.n(), f.ay, 0.0020, 10);
}
/// Rows of made-up switches and lights to fill a plate (seeded).
fn filler(m: &mut Mesh, f: &Face, u0: f32, v0: f32, u1: f32, v1: f32, seed: f32) {
    let rows = (((v1 - v0) / 0.034).floor() as usize).max(1);
    let rh = (v1 - v0) / rows as f32;
    for r in 0..rows {
        let v = v1 - (r as f32 + 0.62) * rh;
        let n = (((u1 - u0) / 0.034).floor() as usize).max(1);
        let pitch = (u1 - u0) / n as f32;
        for i in 0..n {
            let u = u0 + (i as f32 + 0.5) * pitch;
            let s = seed + r as f32 * 13.0 + i as f32 * 1.37;
            let k = hash(s);
            if k < 0.12 {
                continue;
            }
            if k < 0.55 {
                pb(m, f, u, v, ("", 0.0), ("OFF", lit::code(lit::NEVER, lit::WHITE)));
            } else if k < 0.75 {
                knob(m, f, u, v, 0.0050, s);
            } else {
                toggle(m, f, u, v, k > 0.88);
            }
            word(m, f, u, v + 0.0145, 0.0024, "");
        }
    }
}

// ---------------------------------------------------------------- the envelope

/// The lining's surface point at station z and height y on side sx (the wall).
fn wall(z: f32, y: f32, sx: f32) -> Vec3 {
    Vec3::new(sx * deck_half_w(z, y), y, z)
}
/// Clamp a point to stay `gap` inside the envelope (sideways and under the ceiling).
fn inside(p: Vec3, gap: f32) -> Vec3 {
    let y = p.y.min(deck_ceiling(p.z) - gap).max(FLOOR + gap);
    let hx = (deck_half_w(p.z, y) - gap).max(0.0);
    Vec3::new(p.x.clamp(-hx, hx), y, p.z)
}

// ---------------------------------------------------------------- the deck

pub fn build(b: &mut Builder) {
    let mut shell = Mesh::default();
    lining(&mut shell);
    floor(&mut shell);
    window_frames(&mut shell);
    b.fixed("flight deck lining", G_ENGINE, shell);

    let mut m = Mesh::default();
    main_panel(&mut m);
    lower_centre(&mut m);
    glareshield(&mut m, b);
    overhead(&mut m, b);
    b.fixed("flight deck panels", G_ENGINE, m);

    let mut pd = Mesh::default();
    pedestal(&mut pd, b);
    b.fixed("pedestal", G_ENGINE, pd);

    let mut s = Mesh::default();
    seats(&mut s);
    b.fixed("crew seats", G_ENGINE, s);

    let mut fu = Mesh::default();
    side_consoles(&mut fu);
    aft_deck(&mut fu);
    b.fixed("flight deck furnishings", G_ENGINE, fu);

    levers(b);
    sticks_and_pedals(b);
}

// ---------------------------------------------------------------- lining and floor

fn lining(m: &mut Mesh) {
    let (z0, z1) = (DECK_FWD_Z, DECK_AFT_Z);
    let nz = 140;
    let mut side = Mesh::default();
    let rows: Vec<Vec<SP>> = (0..=nz)
        .map(|i| {
            let z = z0 + (z1 - z0) * i as f32 / nz as f32;
            let yc = deck_ceiling(z);
            let xc = deck_half_w(z, yc);
            let mut pts: Vec<Vec3> = (0..=36).map(|k| wall(z, FLOOR - 0.01 + (yc - FLOOR + 0.01) * (k as f32 / 36.0).powf(0.85), 1.0)).collect();
            for k in 1..=10 {
                pts.push(Vec3::new(xc * (1.0 - k as f32 / 10.0), yc, z));
            }
            let mut arc = 0.0;
            let mut prev = pts[0];
            pts.iter()
                .map(|&q| {
                    arc += (q - prev).length();
                    prev = q;
                    (q, [z, arc], 0.0)
                })
                .collect()
        })
        .collect();
    side.grid(&LINER, &rows, false, false);
    // The dado below the windows: a darker blue-grey wipe-clean panel.
    for v in &mut side.v {
        if v.pos[1] < FLOOR + 0.42 {
            let c = LINER_LOW.col;
            v.col = [c.x, c.y, c.z, 1.0];
        }
    }
    m.append(&side.mirror_x());
    m.append(&side);
    // A kick strip along the floor.
    for sx in [-1.0f32, 1.0] {
        let pts: Vec<Vec3> = (0..=30).map(|k| inside(wall(z0 + 0.05 + (z1 - z0 - 0.1) * k as f32 / 30.0, FLOOR + 0.05, sx), 0.012)).collect();
        m.tube(&LINER_LOW, &pts, &|_| 0.012, 6, true);
    }
    // The forward end of the lining under the glareshield (out of sight), dark.
    let zf = DECK_FWD_Z;
    let yf = deck_ceiling(zf);
    let ring: Vec<Vec3> = (0..=16).map(|k| wall(zf, FLOOR + (yf - FLOOR) * k as f32 / 16.0, 1.0)).chain((0..=16).map(|k| wall(zf, yf - (yf - FLOOR) * k as f32 / 16.0, -1.0))).collect();
    m.fan(&mt(mat::SATIN, 0.03, 0.033, 0.04), Vec3::new(0.0, (FLOOR + yf) * 0.5, zf), &ring, Vec3::Z);
}

fn floor(m: &mut Mesh) {
    let (z0, z1) = (DECK_FWD_Z, DECK_AFT_Z);
    m.patch(&CARPET, 60, 24, false, |a, c| {
        let z = z0 + (z1 - z0) * a;
        let x = (c - 0.5) * 2.0 * (deck_half_w(z, FLOOR + 0.001) - 0.002);
        (Vec3::new(x, FLOOR + 0.001, z), [z, x], 0.0)
    });
    // The pilots' seat tracks.
    for sx in [-1.0f32, 1.0] {
        for dx in [-0.15f32, 0.15] {
            m.rbox(&mt(mat::ALU, 0.35, 0.35, 0.36), Vec3::new(sx * SEAT_L.x.abs() + dx, FLOOR + 0.006, SEAT_L.z + 0.02), Vec3::new(0.014, 0.006, 0.34), 0.002, Quat::IDENTITY);
        }
    }
}

// ---------------------------------------------------------------- window frames

// The glazing structure, seen from inside: a flat frame `FR_W` wide standing
// `FR_H` proud of the lining round every opening `dims::window` cuts in it,
// and where two openings come close (or, 10 cm inside the skin, run into
// each other) one post `2 FR_POST` wide between them, centred on the line
// half way between the two. It is one surface: the band of the lining
// within `FR_W` of the nearest opening (`frame_field`, from each opening's
// distance measured along the lining, `win_dists`), so the frames close
// round every pane, posts and sills join at the corners and nothing
// crosses. Its edges are found on a fine chart of the lining (marching
// squares): the inner one (the opening, shrunk to the posts) turned back
// into a reveal with a rubber seal, the outer one rounding off just under
// the lining. (Adapted from c130/deck.rs, whose `dims` API this one shares;
// the A380's trims are moulded plastic, so without the C-130's rivets.)
const FR_W: f32 = 0.048;
const FR_POST: f32 = 0.032;
const FR_H: f32 = 0.016;
const FR_STEP: f32 = 0.006;
/// How far aft the chart of the lining reaches (drawing distance): past the
/// last window's frame.
const FR_AFT_D: f32 = 4.40;

/// The lining as a grid: rows at stations z (`FR_STEP` apart, from the
/// lining's forward end), each sampled every `FR_STEP` along the lining from
/// the ceiling's centreline out and down the right wall to the floor
/// (`lining` draws the same surface), with the way into the deck.
struct Chart {
    nz: usize,
    ns: usize,
    p: Vec<Vec3>,
    n: Vec<Vec3>,
    ok: Vec<bool>,
}

impl Chart {
    fn new() -> Chart {
        let (z0, z1) = (DECK_FWD_Z, bz(FR_AFT_D));
        let nz = ((z1 - z0) / FR_STEP).ceil() as usize + 1;
        let rows: Vec<Vec<Vec3>> = (0..nz).map(|i| lining_row(z0 + (z1 - z0) * i as f32 / (nz - 1) as f32)).collect();
        let ns = rows.iter().map(|r| r.len()).max().unwrap_or(2);
        let mut p = vec![Vec3::ZERO; nz * ns];
        let mut ok = vec![false; nz * ns];
        for (i, r) in rows.iter().enumerate() {
            for (j, q) in r.iter().enumerate() {
                p[i * ns + j] = *q;
                ok[i * ns + j] = true;
            }
        }
        let mut c = Chart { nz, ns, p, n: vec![Vec3::ZERO; nz * ns], ok };
        for i in 0..nz {
            for j in 0..ns {
                if !c.ok[c.k(i, j)] {
                    continue;
                }
                let g = |a: usize, b: usize| if c.ok[c.k(a, b)] { Some(c.p[c.k(a, b)]) } else { None };
                let pc = c.p[c.k(i, j)];
                let du = g((i + 1).min(nz - 1), j).unwrap_or(pc) - g(i.saturating_sub(1), j).unwrap_or(pc);
                let dv = g(i, (j + 1).min(ns - 1)).unwrap_or(pc) - g(i, j.saturating_sub(1)).unwrap_or(pc);
                let mut n = du.cross(dv).normalize_or_zero();
                if n.dot(Vec3::new(-pc.x, FLOOR + 0.9 - pc.y, 0.0)) < 0.0 {
                    n = -n;
                }
                let k = c.k(i, j);
                c.n[k] = n;
            }
        }
        // Blurred across the row (about 5 cm), so the frame stood off along
        // them runs smoothly over the crease where the lining's flat ceiling
        // meets the wall.
        for _ in 0..2 {
            let n0 = c.n.clone();
            for i in 0..nz {
                for j in 0..ns {
                    if !c.ok[c.k(i, j)] {
                        continue;
                    }
                    let mut a = Vec3::ZERO;
                    for jj in j.saturating_sub(4)..(j + 5).min(ns) {
                        if c.ok[c.k(i, jj)] {
                            a += n0[c.k(i, jj)];
                        }
                    }
                    let k = c.k(i, j);
                    c.n[k] = a.normalize_or_zero();
                }
            }
        }
        c
    }
    fn k(&self, i: usize, j: usize) -> usize {
        i * self.ns + j
    }
    /// The lining's point and the way in at fractional grid place (u row, v column).
    fn at(&self, u: f32, v: f32) -> (Vec3, Vec3) {
        let (i, j) = ((u.floor().max(0.0) as usize).min(self.nz - 2), (v.floor().max(0.0) as usize).min(self.ns - 2));
        let (fu, fv) = (u - i as f32, v - j as f32);
        let bl = |a: &[Vec3]| {
            let (p00, p10, p01, p11) = (a[self.k(i, j)], a[self.k(i + 1, j)], a[self.k(i, j + 1)], a[self.k(i + 1, j + 1)]);
            p00.lerp(p10, fu).lerp(p01.lerp(p11, fu), fv)
        };
        (bl(&self.p), bl(&self.n).normalize_or_zero())
    }
    /// Which way along the lining a step (du, dv) in the grid goes, and how far.
    fn dir(&self, u: f32, v: f32, d: Vec2) -> Vec3 {
        let (a, _) = self.at(u - d.x * 0.5, v - d.y * 0.5);
        let (b, _) = self.at(u + d.x * 0.5, v + d.y * 0.5);
        b - a
    }
}

/// The lining's section at station z from the ceiling's centreline out and
/// down the right wall to the floor, every `FR_STEP` along it.
fn lining_row(z: f32) -> Vec<Vec3> {
    let yc = deck_ceiling(z);
    let s = sec(z);
    let xc = deck_half_w(z, yc);
    let mut pts: Vec<Vec3> = (0..=60).map(|k| Vec3::new(xc * k as f32 / 60.0, yc, z)).collect();
    let (t0, t1) = (fuse_th(z, yc), fuse_th(z, FLOOR));
    for k in 1..=600 {
        let q = sec_pt(&s, t0 + (t1 - t0) * k as f32 / 600.0);
        pts.push(Vec3::new(q.x - LINING, q.y, z));
    }
    // Every FR_STEP along it.
    let mut out = vec![pts[0]];
    let (mut acc, mut next) = (0.0f32, FR_STEP);
    for w in pts.windows(2) {
        let l = (w[1] - w[0]).length();
        while acc + l >= next && l > 0.0 {
            out.push(w[0].lerp(w[1], (next - acc) / l));
            next += FR_STEP;
        }
        acc += l;
    }
    out
}

/// One window's opening as `dims::window` cuts it, at p: negative inside.
/// (The outline's distance in the window's own projection, or the gate's:
/// at most the distance along the lining, never more.)
fn win_raw(w: &Win, p: Vec3) -> f32 {
    let (d, h, ax) = (p.z + ZN, p.y + YG, p.x.abs());
    let (q, gate) = match w.view {
        FRONT => (Vec2::new(ax, h), (w.gate[0] - d).max(d - w.gate[1])),
        SIDE => (Vec2::new(d, h), w.gate[0] - ax),
        _ => (Vec2::new(d, ax), w.gate[0] - h),
    };
    let poly = w.pts.map(|v| Vec2::new(v[0], v[1]));
    let lo = poly.iter().copied().fold(Vec2::splat(f32::MAX), Vec2::min);
    let hi = poly.iter().copied().fold(Vec2::splat(f32::MIN), Vec2::max);
    let far = (lo - q).max(q - hi).max_element() - WIN_R;
    if far > 0.3 {
        return far.max(gate);
    }
    (sd_poly(q, &poly) - WIN_R).max(gate)
}

/// How far (m, along the lining; negative inside) every chart point is from
/// each window's opening, out to `FR_FAR`: the distance to the opening's
/// edge, found on the chart (marching squares) and measured in the deck.
const FR_FAR: f32 = 0.14;
fn win_dists(c: &Chart) -> Vec<Vec<f32>> {
    const B: usize = 8;
    WINDOWS
        .iter()
        .map(|w| {
            let raw: Vec<f32> = (0..c.nz * c.ns).map(|k| if c.ok[k] { win_raw(w, c.p[k]) } else { 1.0 }).collect();
            let edge = march(c, &raw, 0.0, f32::MAX);
            let mut blocks: std::collections::HashMap<(usize, usize), Vec<(Vec3, Vec3)>> = Default::default();
            for ((_, qa), (_, qb)) in &edge.segs {
                let m = (*qa + *qb) * 0.5;
                blocks.entry((m.x as usize / B, m.y as usize / B)).or_default().push((c.at(qa.x, qa.y).0, c.at(qb.x, qb.y).0));
            }
            (0..c.nz * c.ns)
                .map(|k| {
                    let r = raw[k];
                    if !c.ok[k] || r.abs() > FR_FAR || blocks.is_empty() {
                        return r.signum() * FR_FAR.max(r.abs());
                    }
                    let (i, j) = (k / c.ns / B, k % c.ns / B);
                    let p = c.p[k];
                    let mut best = FR_FAR;
                    for bi in i.saturating_sub(3)..=i + 3 {
                        for bj in j.saturating_sub(3)..=j + 3 {
                            for &(a, b) in blocks.get(&(bi, bj)).map(|v| v.as_slice()).unwrap_or(&[]) {
                                let ab = b - a;
                                let t = ((p - a).dot(ab) / ab.length_squared().max(1e-12)).clamp(0.0, 1.0);
                                best = best.min((p - a - ab * t).length());
                            }
                        }
                    }
                    if r < 0.0 { -best } else { best }
                })
                .collect()
        })
        .collect()
}

/// The frame's field from the windows' distances: negative in an opening
/// (each shrunk back `FR_POST` from the line half way to its nearest
/// neighbour, so adjacent panes share one post), rising across the frame.
fn frame_field(ds: &[f32]) -> f32 {
    let mut h = f32::MAX;
    for i in 0..ds.len() {
        let m = (0..ds.len()).filter(|&j| j != i).map(|j| ds[j]).fold(f32::MAX, f32::min);
        h = h.min(ds[i].max((ds[i] - m) * 0.5 + FR_POST));
    }
    h
}

/// How far the frame stands in from the lining at field value h: flat
/// across, rounding down under the lining at its outer edge.
fn fr_lift(h: f32) -> f32 {
    FR_H - (FR_H + 0.004) * smoothstep(FR_W - 0.014, FR_W, h)
}

/// How far behind the lining (up to `want`, negative) a point of the frame
/// may go at p (the way in n) and stay within the deck's envelope (as the
/// test `deck_stays_in_its_envelope` measures it, give or take 1.5 cm): at
/// the walls' shoulders, where the section narrows fast, hardly at all.
fn sink(p: Vec3, n: Vec3, want: f32) -> f32 {
    let ok = |q: Vec3| {
        let z = q.z.clamp(DECK_FWD_Z, DECK_AFT_Z);
        let y = q.y.clamp(FLOOR, deck_ceiling(z));
        q.z >= DECK_FWD_Z - 0.015 && q.y <= deck_ceiling(z) + 0.015 && q.x.abs() <= deck_half_w(z, y) + 0.015
    };
    let mut h = want;
    while h < 0.0 && !ok(p + n * h) {
        h = (h + 0.0005).min(0.0);
    }
    h
}

/// A place on the chart: a grid point, or where the field crosses a grid
/// edge (0 along a row, 1 along a column) at some level.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Node {
    Corner(usize, usize),
    Edge(usize, usize, u8),
    /// Where the frame's outer edge (`FR_W`) crosses a grid edge.
    Outer(usize, usize, u8),
}

/// The grid edge a side of a cell's polygon lies along (None: the contour).
fn grid_edge(a: Node, b: Node) -> Option<(usize, usize, u8)> {
    match (a, b) {
        (Node::Corner(i, j), Node::Corner(k, l)) => {
            let (lo, hi) = if (i, j) < (k, l) { ((i, j), (k, l)) } else { ((k, l), (i, j)) };
            Some((lo.0, lo.1, if lo.0 != hi.0 { 0 } else { 1 }))
        }
        (Node::Corner(..), Node::Edge(i, j, d)) | (Node::Edge(i, j, d), Node::Corner(..)) => Some((i, j, d)),
        _ => None,
    }
}

/// Marching squares on the chart's field `f` at `level`: the cells' parts
/// at or above it (polygons of nodes and their grid places) and the
/// contour's segments, each with the solid side on its left.
struct March {
    polys: Vec<Vec<(Node, Vec2)>>,
    segs: Vec<Seg>,
}

fn march(c: &Chart, f: &[f32], level: f32, skip_above: f32) -> March {
    let mut out = March { polys: Vec::new(), segs: Vec::new() };
    for i in 0..c.nz - 1 {
        for j in 0..c.ns - 1 {
            let ks = [c.k(i, j), c.k(i + 1, j), c.k(i + 1, j + 1), c.k(i, j + 1)];
            if ks.iter().any(|&k| !c.ok[k]) {
                continue;
            }
            let v = ks.map(|k| f[k]);
            if v.iter().all(|&x| x < level) || v.iter().all(|&x| x > skip_above) {
                continue;
            }
            let corner = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)];
            let solid = v.map(|x| x >= level);
            // The crossings on the four edges (counter-clockwise from (i, j)).
            let edge_node = |e: usize| -> (Node, Vec2) {
                let (a, b) = (e, (e + 1) % 4);
                // Canonical end first, so both cells find the same place.
                let (lo, hi) = if corner[a] < corner[b] { (a, b) } else { (b, a) };
                let t = ((level - v[lo]) / (v[hi] - v[lo])).clamp(0.0, 1.0);
                let pl = Vec2::new(corner[lo].0 as f32, corner[lo].1 as f32);
                let ph = Vec2::new(corner[hi].0 as f32, corner[hi].1 as f32);
                let dir = if corner[lo].0 != corner[hi].0 { 0 } else { 1 };
                (Node::Edge(corner[lo].0, corner[lo].1, dir), pl.lerp(ph, t))
            };
            let cross: Vec<(usize, bool)> = (0..4).filter(|&e| solid[e] != solid[(e + 1) % 4]).map(|e| (e, solid[e])).collect();
            let centre = v.iter().sum::<f32>() * 0.25 >= level;
            // Each exit (solid to empty, going round) with its entry.
            let partner = |k: usize| -> usize {
                let n = cross.len();
                (1..n).map(|s| if centre { (k + s) % n } else { (k + n - s) % n }).find(|&m| !cross[m].1).unwrap()
            };
            for (k, &(e, exit)) in cross.iter().enumerate() {
                if exit {
                    out.segs.push((edge_node(e), edge_node(cross[partner(k)].0)));
                }
            }
            // The solid part(s) of the cell.
            let mut seen = [false; 4];
            for s0 in 0..4 {
                if !solid[s0] || seen[s0] {
                    continue;
                }
                let mut poly = Vec::new();
                let mut s = s0;
                for _ in 0..12 {
                    seen[s] = true;
                    poly.push((Node::Corner(corner[s].0, corner[s].1), Vec2::new(corner[s].0 as f32, corner[s].1 as f32)));
                    let e = s;
                    if let Some(k) = cross.iter().position(|&(ce, ex)| ce == e && ex) {
                        poly.push(edge_node(e));
                        let en = cross[partner(k)].0;
                        poly.push(edge_node(en));
                        s = (en + 1) % 4;
                    } else {
                        s = (s + 1) % 4;
                    }
                    if s == s0 {
                        break;
                    }
                }
                out.polys.push(poly);
            }
        }
    }
    out
}

/// The segments joined into runs (open where the chart ends), in order.
/// A contour segment: its two ends, each a node and its grid place.
type Seg = ((Node, Vec2), (Node, Vec2));

fn chains(segs: &[Seg]) -> Vec<Vec<Vec2>> {
    use std::collections::HashMap;
    let mut from: HashMap<Node, usize> = HashMap::new();
    let mut ends: std::collections::HashSet<Node> = Default::default();
    for (k, s) in segs.iter().enumerate() {
        from.insert(s.0 .0, k);
        ends.insert(s.1 .0);
    }
    let mut used = vec![false; segs.len()];
    let mut out = Vec::new();
    let starts: Vec<usize> = (0..segs.len()).filter(|&k| !ends.contains(&segs[k].0 .0)).chain(0..segs.len()).collect();
    for k0 in starts {
        if used[k0] {
            continue;
        }
        let mut run = vec![segs[k0].0 .1];
        let mut k = k0;
        loop {
            used[k] = true;
            run.push(segs[k].1 .1);
            match from.get(&segs[k].1 .0) {
                Some(&n) if !used[n] => k = n,
                _ => break,
            }
        }
        out.push(run);
    }
    out
}

fn window_frames(m: &mut Mesh) {
    let frame = TRIM_MAT;
    let seal = mt(mat::RUBBER, 0.02, 0.02, 0.022);
    let c = Chart::new();
    let dist = win_dists(&c);
    let field: Vec<f32> = (0..c.nz * c.ns)
        .map(|k| {
            if !c.ok[k] {
                return 1.0;
            }
            let ds: Vec<f32> = dist.iter().map(|d| d[k]).collect();
            frame_field(&ds)
        })
        .collect();
    let mut side = Mesh::default();

    // The frame's face: the band from the openings out to where it rounds off.
    let band = march(&c, &field, 0.0, FR_W + 0.004);
    let mut idx: std::collections::HashMap<Node, u32> = Default::default();
    let mut verts: Vec<(Vec3, Vec3, Vec2)> = Vec::new();
    let mut tris: Vec<[u32; 3]> = Vec::new();
    let val = |node: Node| match node {
        Node::Corner(i, j) => field[c.k(i, j)],
        Node::Edge(..) => 0.0,
        Node::Outer(..) => FR_W,
    };
    for poly0 in &band.polys {
        // Cut at the frame's outer edge, so it ends on a smooth line.
        let mut poly: Vec<(Node, Vec2)> = Vec::new();
        for k in 0..poly0.len() {
            let (a, b) = (poly0[k], poly0[(k + 1) % poly0.len()]);
            let (va, vb) = (val(a.0), val(b.0));
            if va <= FR_W {
                poly.push(a);
            }
            if (va <= FR_W) != (vb <= FR_W) {
                if let Some((i, j, d)) = grid_edge(a.0, b.0) {
                    let ((ql, vl), (qh, vh)) = if (a.1.x, a.1.y) < (b.1.x, b.1.y) { ((a.1, va), (b.1, vb)) } else { ((b.1, vb), (a.1, va)) };
                    poly.push((Node::Outer(i, j, d), ql.lerp(qh, ((FR_W - vl) / (vh - vl)).clamp(0.0, 1.0))));
                }
            }
        }
        if poly.len() < 3 {
            continue;
        }
        let ids: Vec<u32> = poly
            .iter()
            .map(|&(node, q)| {
                *idx.entry(node).or_insert_with(|| {
                    let (p, n) = c.at(q.x, q.y);
                    let l = fr_lift(val(node));
                    verts.push((p + n * if l < 0.0 { sink(p, n, l) } else { l }, n, q));
                    (verts.len() - 1) as u32
                })
            })
            .collect();
        for k in 1..ids.len().saturating_sub(1) {
            tris.push([ids[0], ids[k], ids[k + 1]]);
        }
    }
    let mut nrm = vec![Vec3::ZERO; verts.len()];
    for t in &tris {
        let (a, b, cc) = (verts[t[0] as usize].0, verts[t[1] as usize].0, verts[t[2] as usize].0);
        let fnrm = (b - a).cross(cc - a);
        for &k in t {
            nrm[k as usize] += fnrm;
        }
    }
    let base = side.v.len() as u32;
    for (k, &(p, n, q)) in verts.iter().enumerate() {
        let nn = if nrm[k].dot(n) < 0.0 { -nrm[k] } else { nrm[k] };
        let (pp, _) = c.at(q.x, q.y);
        side.push(p, if nn.length_squared() > 1e-14 { nn } else { n }, [pp.z, q.y * FR_STEP], &frame, 0.0);
    }
    for t in &tris {
        side.i.extend(t.iter().map(|k| k + base));
    }
    // Closed where the chart ends at the lining's forward end.
    for j in 0..c.ns - 1 {
        let (a, b) = (c.k(0, j), c.k(0, j + 1));
        if !c.ok[a] || !c.ok[b] || (field[a] < 0.0 && field[b] < 0.0) || (field[a] > FR_W && field[b] > FR_W) {
            continue;
        }
        let at = |q: f32| -> (Vec3, f32) {
            let h = field[a] + (field[b] - field[a]) * q;
            (c.at(0.0, j as f32 + q).0, h)
        };
        let (t0, t1) = {
            let (fa, fb) = (field[a], field[b]);
            let cut = if (fa < 0.0) != (fb < 0.0) { fa / (fa - fb) } else { 0.0 };
            if fa < 0.0 { (cut, 1.0) } else if fb < 0.0 { (0.0, cut) } else { (0.0, 1.0) }
        };
        let (pa, ha) = at(t0);
        let (pb, hb) = at(t1);
        let n = c.at(0.0, j as f32 + 0.5).1;
        let ha = if t0 > 0.0 { 0.0 } else { ha };
        let hb = if t1 < 1.0 { 0.0 } else { hb };
        side.quad(&frame, [pa + n * sink(pa, n, -0.004), pb + n * sink(pb, n, -0.004), pb + n * fr_lift(hb), pa + n * fr_lift(ha)]);
    }

    // The reveal round each opening: the frame turned back past the lining,
    // the rubber seal at its back.
    for run in chains(&band.segs) {
        if run.len() < 2 {
            continue;
        }
        let pts: Vec<(Vec3, Vec3)> = run.iter().map(|q| c.at(q.x, q.y)).collect();
        // Into the opening: right of the way the run goes on the chart.
        let into: Vec<Vec3> = (0..run.len())
            .map(|k| {
                let (a, b) = (run[k.saturating_sub(1)], run[(k + 1).min(run.len() - 1)]);
                let d = b - a;
                let w = c.dir(run[k].x, run[k].y, Vec2::new(d.y, -d.x).normalize_or_zero());
                let n = pts[k].1;
                (w - n * w.dot(n)).normalize_or_zero()
            })
            .collect();
        // How deep it goes behind the lining: as deep as the envelope lets it
        // (the least of its neighbours', averaged, so the edge runs smooth).
        let deep: Vec<f32> = pts.iter().map(|&(p, n)| sink(p, n, -0.011)).collect();
        let near = |k: usize, r: usize, f: &dyn Fn(usize) -> f32| -> Vec<f32> { (k.saturating_sub(r)..(k + r + 1).min(run.len())).map(f).collect() };
        let least: Vec<f32> = (0..run.len()).map(|k| near(k, 3, &|i| deep[i]).into_iter().fold(f32::MIN, f32::max)).collect();
        let deep: Vec<f32> = (0..run.len()).map(|k| { let v = near(k, 2, &|i| least[i]); v.iter().sum::<f32>() / v.len() as f32 }).collect();
        for (mat, f0, f1) in [(&frame, -1.0f32, 0.4f32), (&seal, 0.4, 1.0)] {
            let rows: Vec<Vec<SP>> = (0..run.len())
                .map(|k| {
                    let (p, n) = pts[k];
                    let at = |f: f32| p + n * if f < 0.0 { FR_H } else { deep[k] * f };
                    vec![(at(f0), [k as f32, 0.0], 0.0), (at(f1), [k as f32, 1.0], 0.0)]
                })
                .collect();
            let start = side.v.len();
            side.grid(mat, &rows, false, false);
            for (k, v) in side.v[start..].iter_mut().enumerate() {
                v.nrm = into[k / 2].into();
            }
        }
    }

    m.append(&side.mirror_x());
    m.append(&side);
    sun_visors(m);
}

/// The sun visors: tinted panels on rails along the top of the windshield
/// and the forward side window, slid aside (stowed) over each pilot.
fn sun_visors(m: &mut Mesh) {
    let tint = mt(mat::PLASTIC, 0.03, 0.045, 0.04);
    for sx in [-1.0f32, 1.0] {
        // Along the windshield's top frame, outboard half.
        let z = bz(2.62);
        let slope = ((deck_ceiling(z + 0.05) - deck_ceiling(z - 0.05)) / 0.1).atan();
        let tilt = Quat::from_rotation_x(-slope);
        let c = inside(Vec3::new(sx * 0.55, deck_ceiling(z) - 0.035, z), 0.035);
        m.rbox(&tint, c, Vec3::new(0.15, 0.004, 0.09), 0.003, tilt);
        m.tube(&CHROME, &[c + tilt * Vec3::new(-0.17, 0.012, -0.08), c + tilt * Vec3::new(0.17, 0.012, -0.08)], &|_| 0.004, 6, true);
        // Over the forward side window, folded up.
        let z = bz(2.92);
        let w = inside(wall(z, by(7.55), sx), 0.10);
        m.rbox(&tint, w, Vec3::new(0.004, 0.06, 0.08), 0.003, Quat::from_rotation_z(sx * 0.5));
    }
}

// ---------------------------------------------------------------- main instrument panel

fn main_panel(m: &mut Mesh) {
    let f = panel_face();
    let h = ph();
    // The flat centre part: wall to wall across the displays.
    let outline = vec![Vec2::new(-PW, -h), Vec2::new(PW, -h), Vec2::new(PW, h), Vec2::new(-PW, h)];
    m.slab(&PANEL, &hp::wind(outline, false), &[], f.o, f.ax, f.ay, 0.03);
    m.rbox(&PANEL_DK, f.at_h(0.0, -0.01, -0.08), Vec3::new(PW - 0.02, h - 0.03, 0.05), 0.02, f.rot());
    // The lip under the knee panels.
    m.tube(&PANEL_DK, &[f.at_h(-PW, -h, -0.012), f.at_h(PW, -h, -0.012)], &|_| 0.012, 8, true);
    for sx in [-1.0f32, 1.0] {
        wing(m, sx);
    }
    // The top row: PFD, ND, E/WD, ND, PFD.
    for (k, (u, id)) in DU_U.iter().zip([screen::PFD_L, screen::ND_L, screen::EWD, screen::ND_R, screen::PFD_R]).enumerate() {
        du(m, &f, *u, DU_V, id, k as f32 * 7.0);
    }
    // Knee panels: under each PFD the display unit control panel and the
    // stowed table's slot; the ISIS on the captain's side of the lower
    // centre panel; the landing gear panel on the first officer's.
    let g = on(&f);
    for sx in [-1.0f32, 1.0] {
        // DUCP: brightness and the display swap knobs under the PFD.
        let cu = sx * 0.545;
        plate(m, &f, cu - 0.14, LOW_V - 0.062, cu + 0.14, LOW_V - 0.004, 30.0 + sx);
        word(m, &g, cu, LOW_V - 0.012, 0.0034, "DSPL CTL");
        for (k, s) in ["PFD", "ND", "OIT", "MFD"].iter().enumerate() {
            let u = cu - 0.09 + k as f32 * 0.06;
            knob(m, &g, u, LOW_V - 0.040, 0.0052, 40.0 + k as f32 + sx);
            word(m, &g, u, LOW_V - 0.024, 0.0026, s);
        }
        // The table's slot and its handle.
        let tu = sx * 0.53;
        m.rbox(&mt(mat::PLASTIC, 0.012, 0.013, 0.015), f.at_h(tu, -h + 0.040, 0.004), Vec3::new(0.19, 0.012, 0.004), 0.003, f.rot());
        m.rbox(&mt(mat::PLASTIC, 0.07, 0.075, 0.085), f.at_h(tu, -h + 0.040, 0.010), Vec3::new(0.17, 0.006, 0.006), 0.003, f.rot());
        word(m, &g, tu, -h + 0.064, 0.0028, "TABLE");
    }
    // The ISIS (left of the lower centre panel) with its buttons.
    let iu = -0.42;
    let iv = LOW_V - 0.107;
    m.rbox(&DU_BEZEL, f.at_h(iu, iv, 0.008), Vec3::new(0.056, 0.056, 0.008), 0.004, f.rot());
    readout(m, &f.sub(0.0, 0.0, 0.016), iu, iv + 0.006, screen::ISIS);
    for k in 0..4 {
        m.rbox(&KEY, f.at_h(iu - 0.030 + k as f32 * 0.020, iv - 0.046, 0.018), Vec3::new(0.006, 0.0035, 0.002), 0.001, f.rot());
    }
    m.lathe(&KNOB_MAT, f.at_h(iu + 0.046, iv - 0.046, 0.016), f.n(), &[[0.0060, 0.0], [0.0060, 0.008], [0.0, 0.009]], 12, false);
    // The landing gear panel (centre right).
    gear_panel(m, &f);
}
const KNOB_MAT: Mat = mt(mat::PLASTIC, 0.013, 0.013, 0.014).pat(pat::KNURL);

/// Panel v of the landing gear panel's rows; its middle across (u).
const GEAR_U: f32 = 0.420;
fn gear_panel(m: &mut Mesh, f: &Face) {
    let h = ph();
    let (u0, u1) = (LOW_W + 0.010, 0.69);
    plate(m, f, u0, -h + 0.075, u1, LOW_V - 0.004, 50.0);
    let g = on(f);
    // NLG / WLG / BLG lights over the lever.
    readout(m, &g, GEAR_U, LOW_V - 0.030, screen::GEAR);
    word(m, &g, GEAR_U, LOW_V - 0.012, 0.0030, "LDG GEAR");
    // The gear lever's slot, UP and DOWN.
    let gv = gear_rest_v();
    m.rbox(&MASK, g.at_h(GEAR_U, gv - 0.022, 0.0), Vec3::new(0.007, 0.040, 0.002), 0.002, f.rot());
    word(m, &g, GEAR_U - 0.024, gv + 0.012, 0.0032, "UP");
    word(m, &g, GEAR_U - 0.024, gv - 0.058, 0.0032, "DOWN");
    // The red arrow (lit when the gear is not down for landing: not simulated, dark).
    rect(m, &mt(mat::PLASTIC, 0.12, 0.01, 0.01), g.at_h(GEAR_U + 0.026, gv - 0.020, 0.001), f.ax, f.ay, 0.006, 0.008);
    // BODY ACCU gauge, AUTO BRK selector, RTO, A-SKID, the clock.
    let bu = 0.505;
    readout(m, &g, bu, LOW_V - 0.040, screen::ACCU);
    word(m, &g, bu, LOW_V - 0.012, 0.0028, "BODY ACCU");
    let au = 0.505;
    let av = gv - 0.040;
    knob(m, &g, au, av, 0.0085, 51.0);
    word(m, &g, au, av + 0.022, 0.0030, "AUTO BRK");
    for (k, s) in ["DISARM", "BTV", "LO", "2", "3", "HI"].iter().enumerate() {
        let a = -1.2 + k as f32 * 0.48;
        word(m, &g, au + a.sin() * 0.017, av + a.cos() * 0.017 - 0.0, 0.0020, s);
    }
    pb(m, &g, 0.565, av, ("", 0.0), ("RTO", lit::code(lit::NEVER, lit::BLUE)));
    word(m, &g, 0.565, av + 0.016, 0.0026, "RTO");
    toggle(m, &g, 0.565, LOW_V - 0.040, true);
    word(m, &g, 0.565, LOW_V - 0.020, 0.0026, "A-SKID");
    readout(m, &g, 0.640, LOW_V - 0.050, screen::CLOCK);
    word(m, &g, 0.640, LOW_V - 0.020, 0.0028, "UTC");
    for (k, s) in ["CHR", "ET", "RST"].iter().enumerate() {
        let u = 0.622 + k as f32 * 0.018;
        m.rbox(&KEY, g.at_h(u, LOW_V - 0.083, 0.002), Vec3::new(0.0055, 0.0040, 0.002), 0.001, f.rot());
        word(m, &g, u, LOW_V - 0.095, 0.0022, s);
    }
}
/// Where the gear lever's knob rests on the panel (v), DOWN; it rises `GEAR_TRAVEL` to UP.
fn gear_rest_v() -> f32 {
    LOW_V - 0.105
}
const GEAR_TRAVEL: f32 = 0.040;

/// A wing of the main panel outboard of the flat part, turned aft toward
/// the pilot, with the OIT and under it the loudspeaker and oxygen panel.
fn wing_face(sx: f32) -> Face {
    let f = panel_face();
    let inner = f.at(sx * PW, 0.0);
    let dir = Vec3::new(sx * WING_A.cos(), 0.0, WING_A.sin());
    let c = inner + dir * (WING_W * 0.5);
    let ax = if sx > 0.0 { dir } else { -dir };
    Face::new(c, ax, f.ay)
}
fn wing(m: &mut Mesh, sx: f32) {
    let h = ph();
    let w = wing_face(sx);
    let outline = vec![Vec2::new(-WING_W * 0.5, -h), Vec2::new(WING_W * 0.5, -h), Vec2::new(WING_W * 0.5, h), Vec2::new(-WING_W * 0.5, h)];
    m.slab(&PANEL, &hp::wind(outline, false), &[], w.o, w.ax, w.ay, 0.03);
    // The OIT: a landscape screen in its bezel.
    let ou = 0.0;
    let ov = 0.055;
    m.rbox(&DU_BEZEL, w.at_h(ou, ov, 0.009), Vec3::new(0.122, 0.092, 0.009), 0.006, w.rot());
    let [hx, hy] = screen::HALF[(if sx < 0.0 { screen::OIT_L } else { screen::OIT_R } - 100.0) as usize];
    m.rbox(&MASK, w.at_h(ou, ov + 0.004, 0.0182), Vec3::new(hx + 0.005, hy + 0.005, 0.0006), 0.002, w.rot());
    screen_quad(m, &mt(mat::DISPLAY, 0.0, 0.0, 0.0).x(if sx < 0.0 { screen::OIT_L } else { screen::OIT_R }), w.at_h(ou, ov + 0.004, 0.0190), w.ax, w.ay, hx, hy);
    let g = w.sub(0.0, 0.0, 0.018);
    for k in 0..6 {
        m.rbox(&KEY, g.at_h(-0.075 + k as f32 * 0.030, ov - 0.082, 0.001), Vec3::new(0.008, 0.0035, 0.0015), 0.001, w.rot());
    }
    // Under it: the loudspeaker knob and the oxygen / mask test panel.
    plate(m, &w, -0.15, -h + 0.02, 0.15, -0.075, 60.0 + sx);
    let gg = on(&w);
    knob(m, &gg, -0.10, -0.115, 0.0075, 61.0 + sx);
    word(m, &gg, -0.10, -0.092, 0.0030, "LOUD SPKR");
    pb(m, &gg, -0.02, -0.120, ("", 0.0), ("ON", lit::code(lit::NEVER, lit::BLUE)));
    word(m, &gg, -0.02, -0.100, 0.0026, "OXYGEN");
    toggle(m, &gg, 0.05, -0.120, false);
    word(m, &gg, 0.05, -0.100, 0.0026, "MASK");
    pb(m, &gg, 0.10, -0.120, ("", 0.0), ("", 0.0));
    rect(m, &legend_mat(style::PLACARD, 0, Vec3::new(0.75, 0.74, 0.70)), gg.at_h(0.0, -h + 0.045, 0.0006), w.ax, w.ay, 0.11, 0.014);
}

// ---------------------------------------------------------------- lower centre panel

fn lower_centre(m: &mut Mesh) {
    let f = lower_face();
    let hl = LOW_LEN * 0.5;
    let outline = vec![Vec2::new(-LOW_W, -hl), Vec2::new(LOW_W, -hl), Vec2::new(LOW_W, hl), Vec2::new(-LOW_W, hl)];
    m.slab(&PANEL, &hp::wind(outline, false), &[], f.o, f.ax, f.ay, 0.03);
    for (k, (u, id)) in [(-0.218f32, screen::MFD_L), (0.0, screen::SD), (0.218, screen::MFD_R)].iter().enumerate() {
        du(m, &f, *u, 0.0, *id, 20.0 + k as f32 * 7.0);
    }
    // The cheeks between it and the main panel's knee panels, down to the floor.
    let mp = panel_face();
    for sx in [-1.0f32, 1.0] {
        let top = mp.at(sx * LOW_W, LOW_V);
        let bot = f.at(sx * LOW_W, -hl);
        let pts = [top, bot, Vec3::new(bot.x, FLOOR, bot.z), Vec3::new(top.x, FLOOR, mp.at(sx * LOW_W, -ph()).z)];
        let mut q = Mesh::default();
        q.quad(&PANEL_DK, pts);
        m.append(&q);
    }
}

// ---------------------------------------------------------------- glareshield

fn glareshield(m: &mut Mesh, b: &mut Builder) {
    let f = glare_face();
    let mp = panel_face();
    // The housing: its face (the panels' backing) extruded forward over the panel's top.
    let outline = vec![Vec2::new(-GLARE_HW, -GLARE_HH), Vec2::new(GLARE_HW, -GLARE_HH), Vec2::new(GLARE_HW, GLARE_HH), Vec2::new(-GLARE_HW, GLARE_HH)];
    m.slab(&GLARE, &hp::wind(outline, false), &[], f.o, f.ax, f.ay, 0.10);
    // Its underside back to the main panel (the shade over the displays).
    let bot_aft = f.at(0.0, -GLARE_HH);
    let bot_fwd = mp.at(0.0, ph());
    m.patch(&GLARE, 20, 1, true, |a, c| {
        let x = (a - 0.5) * 2.0 * GLARE_HW;
        let q = bot_aft.lerp(bot_fwd, c);
        (Vec3::new(x, q.y.min(bot_aft.y), q.z), [x, c], 0.0)
    });
    // The padded top, from the face's top edge forward and down under the windshield.
    let top = f.at(0.0, GLARE_HH);
    let top = Vec3::new(0.0, top.y.min(over_nose_y(top.z) - 0.012), top.z);
    m.patch(&GLARE, 44, 14, false, |a, c| {
        let x = (a - 0.5) * 2.0;
        let z = top.z - 0.34 * c;
        let y = top.y - 0.38 * c * c.sqrt() - 0.03 * x.powi(8);
        let q = inside(Vec3::new(x * (GLARE_HW + 0.04), y, z), 0.012);
        (q, [x, z], 0.0)
    });
    // The rolled aft edge.
    let edge: Vec<Vec3> = (0..=40).map(|k| {
        let x = (k as f32 / 40.0 - 0.5) * 2.0;
        inside(Vec3::new(x * (GLARE_HW - 0.01), top.y - 0.006 - 0.03 * x.powi(8), top.z + 0.004), 0.015)
    }).collect();
    m.tube(&GLARE, &edge, &|_| 0.008, 8, true);
    // End caps down to the OIT wings.
    for sx in [-1.0f32, 1.0] {
        let a = f.at(sx * GLARE_HW, GLARE_HH);
        let bb = f.at(sx * GLARE_HW, -GLARE_HH);
        let c = mp.at(sx * GLARE_HW.min(PW + 0.1), ph());
        let mut q = Mesh::default();
        q.quad(&PANEL_DK, [a, bb, c, Vec3::new(c.x, a.y, c.z - 0.02)]);
        m.append(&q);
    }

    // The AFS control panel.
    let g = on(&f);
    plate(m, &f, -0.315, -GLARE_HH + 0.004, 0.315, GLARE_HH - 0.004, 70.0);
    for (u, id, s) in [(-0.235f32, screen::FCU_SPD, "SPD"), (-0.12, screen::FCU_HDG, "HDG"), (0.105, screen::FCU_ALT, "ALT"), (0.225, screen::FCU_VS, "V/S")] {
        readout(m, &g, u, 0.022, id);
        word(m, &g, u - 0.030, 0.040, 0.0030, s);
    }
    word(m, &g, -0.235 + 0.018, 0.040, 0.0030, "MACH");
    word(m, &g, -0.12 + 0.018, 0.040, 0.0030, "TRK");
    word(m, &g, 0.225 + 0.018, 0.040, 0.0030, "FPA");
    // The buttons (decorative ones in the mesh; the working ones are pieces).
    bar_pb(m, &g, -0.290, -0.024, "SPD MACH", lit::code(lit::NEVER, lit::GREEN));
    bar_pb(m, &g, -0.175, 0.022, "HDG V/S", lit::code(lit::NEVER, lit::GREEN));
    bar_pb(m, &g, 0.165, 0.022, "METER", lit::code(lit::NEVER, lit::GREEN));
    bar_pb(m, &g, -0.176, -0.024, "TRUE", lit::code(lit::NEVER, lit::GREEN));
    for (u, v, s, act, code) in [
        (-0.060f32, -0.024f32, "LOC", "ap_nav", lit::code(lit::LOC, lit::GREEN)),
        (-0.025, 0.022, "AP1", "ap", lit::code(lit::AP, lit::GREEN)),
        (0.025, 0.022, "AP2", "ap", lit::code(lit::NEVER, lit::GREEN)),
        (0.0, -0.024, "A/THR", "ap_at", lit::code(lit::ATHR, lit::GREEN)),
        (0.055, -0.024, "APPR", "ap_apr", lit::code(lit::APPR, lit::GREEN)),
        (0.160, -0.024, "ALT", "ap_alt", lit::code(lit::ALT, lit::GREEN)),
    ] {
        let mut k = Mesh::default();
        bar_pb(&mut k, &g, u, v, s, code);
        let c = g.at_h(u, v, 0.0084);
        let name = match s { "LOC" => "LOC button", "AP1" => "AP1 button", "AP2" => "AP2 button", "A/THR" => "A/THR button", "APPR" => "APPR button", _ => "ALT button" };
        let i = b.add(name, G_ENGINE, k, Anim::Fixed, c, Vec3::X, None);
        b.pieces[i].hotspot = Some(Hotspot::click(Vec3::ZERO, 0.011, act));
    }
    // The four knobs (push / pull and turn).
    for (u, kind) in [(-0.235f32, 0), (-0.12, 1), (0.105, 2), (0.225, 3)] {
        let mut k = Mesh::default();
        let c = g.at(u, -0.022);
        k.lathe(&KNOB_MAT, c, f.n(), &[[0.0125, 0.0], [0.0125, 0.010], [0.0115, 0.014], [0.0, 0.0145]], 18, false);
        k.lathe(&mt(mat::PLASTIC, 0.05, 0.05, 0.055), c + f.n() * 0.0145, f.n(), &[[0.0045, 0.0], [0.0, 0.001]], 10, false);
        let tip = c + f.n() * 0.0145;
        let (name, h) = match kind {
            0 => ("SPD knob", Hotspot::wheel(Vec3::ZERO, 0.013, "ap_spd_up", "ap_spd_down")),
            1 => ("HDG knob", Hotspot { click: Some("ap_hdg"), ..Hotspot::wheel(Vec3::ZERO, 0.013, "ap_hdg_right", "ap_hdg_left") }),
            2 => ("ALT knob", Hotspot::wheel(Vec3::ZERO, 0.013, "ap_alt_up", "ap_alt_down")),
            _ => ("V/S knob", Hotspot { click: Some("ap_vs"), ..Hotspot::wheel(Vec3::ZERO, 0.013, "ap_vs_up", "ap_vs_down") }),
        };
        let i = b.add(name, G_ENGINE, k, Anim::Fixed, tip, f.n(), None);
        b.pieces[i].hotspot = Some(h);
    }
    // The ALT knob's 100 / 1000 ring.
    word(m, &g, 0.105 - 0.024, -0.040, 0.0024, "100");
    word(m, &g, 0.105 + 0.026, -0.040, 0.0024, "1000");

    // The EFIS control panels.
    for sx in [-1.0f32, 1.0] {
        let (u0, u1) = if sx < 0.0 { (-0.72, -0.37) } else { (0.37, 0.72) };
        plate(m, &f, u0, -GLARE_HH + 0.004, u1, GLARE_HH - 0.004, 80.0 + sx);
        let cu = (u0 + u1) * 0.5;
        // Baro: window over the knob (outboard), STD in its middle.
        let bu = cu - sx * 0.120;
        readout(m, &g, bu, 0.024, if sx < 0.0 { screen::BARO_L } else { screen::BARO_R });
        word(m, &g, bu, 0.040, 0.0028, "BARO");
        let mut k = Mesh::default();
        let c = g.at(bu, -0.022);
        k.lathe(&KNOB_MAT, c, f.n(), &[[0.0120, 0.0], [0.0120, 0.009], [0.0105, 0.013], [0.0, 0.0135]], 18, false);
        let i = b.add("baro knob", G_ENGINE, k, Anim::Fixed, c + f.n() * 0.0135, f.n(), None);
        b.pieces[i].hotspot = Some(Hotspot::click(Vec3::ZERO, 0.012, "baro_qnh"));
        word(m, &g, bu - 0.026, -0.022, 0.0024, "IN");
        word(m, &g, bu + 0.026, -0.022, 0.0024, "HPA");
        // LS and VV, the filters, the ND mode and range knobs.
        bar_pb(m, &g, cu - sx * 0.060, 0.022, "LS", lit::code(lit::NEVER, lit::GREEN));
        bar_pb(m, &g, cu - sx * 0.060, -0.024, "VV", lit::code(lit::NEVER, lit::GREEN));
        bar_pb(m, &g, cu - sx * 0.030, -0.024, "FD", lit::code(lit::POWER, lit::GREEN));
        let ku = cu + sx * 0.035;
        knob(m, &g, ku, -0.018, 0.0085, 82.0 + sx);
        word(m, &g, ku, 0.004, 0.0026, "ND MODE");
        knob(m, &g, ku + sx * 0.075, -0.018, 0.0085, 83.0 + sx);
        word(m, &g, ku + sx * 0.075, 0.004, 0.0026, "RANGE");
        for (k2, s) in ["CSTR", "WPT", "VORD", "NDB", "ARPT"].iter().enumerate() {
            let u = ku - sx * 0.002 + (k2 as f32 - 2.0) * 0.024 + sx * 0.038;
            m.rbox(&KEY, g.at_h(u, 0.032, 0.002), Vec3::new(0.0095, 0.0055, 0.002), 0.001, f.rot());
            rect(m, &legend_mat(style::TEXT, sid(s), KEY.col), g.at_h(u, 0.032, 0.0042), f.ax, f.ay, 0.0085, 0.0032);
        }
        // Outboard: MASTER WARN, MASTER CAUT, AUTO LAND and the side-stick priority arrow.
        let (w0, w1) = if sx < 0.0 { (-0.93, -0.735) } else { (0.735, 0.93) };
        plate(m, &f, w0, -GLARE_HH + 0.004, w1, GLARE_HH - 0.004, 85.0 + sx);
        let mu = (w0 + w1) * 0.5 - sx * 0.035;
        warn_light(m, &g, mu, 0.018, "MASTER WARN", lit::code(lit::WARN, lit::RED));
        warn_light(m, &g, mu, -0.020, "MASTER CAUT", lit::code(lit::CAUT, lit::AMBER));
        warn_light(m, &g, mu + sx * 0.065, 0.018, "AUTO LAND", lit::code(lit::NEVER, lit::RED));
        lit_quad(m, &g, mu + sx * 0.065, -0.020, 0.004, 0.011, "<", lit::code(lit::NEVER, lit::GREEN));
        word(m, &g, mu + sx * 0.065, -0.036, 0.0022, "PRIORITY");
    }
}
/// A big square switchlight with a two-line legend (the glareshield's warnings).
fn warn_light(m: &mut Mesh, f: &Face, u: f32, v: f32, s: &str, code: f32) {
    m.rbox(&CAP, f.at_h(u, v, 0.005), Vec3::new(0.016, 0.0135, 0.005), 0.002, f.rot());
    let (a, bb) = s.split_once(' ').unwrap_or((s, ""));
    lit_quad(m, f, u, v + 0.0055, 0.0102, 0.013, a, code);
    if !bb.is_empty() {
        lit_quad(m, f, u, v - 0.0055, 0.0102, 0.013, bb, code);
    }
}

// ---------------------------------------------------------------- pedestal

fn pedestal(m: &mut Mesh, b: &mut Builder) {
    let zf = ped_front_z();
    let zn = bz(PED_NARROW_D);
    let za = PED_AFT_Z;
    // The body: its side profile (z, y) extruded across, wide forward under
    // the lower centre panel, narrow aft between the seats.
    for (z0, z1, w) in [(zf, zn, PED_W1), (zn - 0.002, za, PED_HALF_W)] {
        let n = 14;
        let mut v = vec![Vec2::new(z0, FLOOR), Vec2::new(z1, FLOOR)];
        for k in 0..=n {
            let z = z1 + (z0 - z1) * k as f32 / n as f32;
            v.push(Vec2::new(z, ped_top(z)));
        }
        m.slab(&PANEL_DK, &hp::wind(v, false), &[], Vec3::new(-w, 0.0, 0.0), Vec3::Z, Vec3::Y, 2.0 * w);
    }
    // A kick plate round the foot.
    m.rbox(&LINER_LOW, Vec3::new(0.0, FLOOR + 0.04, (zf + za) * 0.5), Vec3::new(PED_HALF_W + 0.006, 0.04, (za - zf) * 0.5 - 0.01), 0.004, Quat::IDENTITY);

    // The KCCUs either side of the thrust levers.
    let f = ped_face(2.565);
    for sx in [-1.0f32, 1.0] {
        kccu(m, &f, sx);
    }
    // The thrust lever housing: its slots and the detent legends.
    plate(m, &f, -0.118, -0.115, 0.118, 0.125, 90.0);
    let g = on(&f);
    for &x in &THR_X {
        m.rbox(&MASK, g.at_h(x, 0.004, 0.0), Vec3::new(0.0065, 0.105, 0.002), 0.002, f.rot());
    }
    for (t, s) in [(-0.12f32, "REV"), (0.0, "IDLE"), (0.72, "CLB"), (0.86, "FLX MCT"), (1.0, "TOGA")] {
        let a = 0.30 - 0.60 * t;
        let v = -(a.sin() * THR_ARM) * 0.92;
        word(m, &g, -0.104, v, 0.0030, s);
        word(m, &g, 0.104, v, 0.0030, s);
    }
    for (k, &x) in THR_X.iter().enumerate() {
        word(m, &g, x, 0.115, 0.0050, ["1", "2", "3", "4"][k]);
    }

    // The ENG MASTER panel (behind the levers), the speed brake and flap
    // levers' gates either side of it.
    let f = ped_face(MASTER_D);
    plate(m, &f, -0.122, -0.045, 0.122, 0.045, 91.0);
    let g = on(&f);
    word(m, &g, 0.0, 0.037, 0.0036, "ENG");
    for (k, &x) in THR_X.iter().enumerate() {
        lit_quad(m, &g, x, 0.019, 0.003, 0.010, "FIRE", lit::code(lit::NEVER, lit::RED));
        lit_quad(m, &g, x, 0.009, 0.003, 0.010, "FAULT", lit::code(lit::NEVER, lit::AMBER));
        m.rbox(&MASK, g.at_h(x, -0.010, 0.0), Vec3::new(0.008, 0.017, 0.002), 0.002, f.rot());
        word(m, &g, x, -0.036, 0.0034, ["MASTER 1", "MASTER 2", "MASTER 3", "MASTER 4"][k]);
    }
    word(m, &g, 0.106, 0.002, 0.0026, "ON");
    word(m, &g, 0.106, -0.022, 0.0026, "OFF");
    let f = ped_face(LEVER_D);
    for sx in [-1.0f32, 1.0] {
        let x = sx * LEVER_X;
        plate(m, &f, x - 0.040, -0.075, x + 0.040, 0.075, 92.0 + sx);
        let g = on(&f);
        m.rbox(&MASK, g.at_h(x, 0.0, 0.0), Vec3::new(0.006, 0.062, 0.002), 0.002, f.rot());
        if sx < 0.0 {
            word(m, &g, x, 0.068, 0.0036, "SPEED BRAKE");
            for (t, s) in [(0.0f32, "RET"), (0.5, "1/2"), (1.0, "FULL")] {
                let a = -0.30 + 0.80 * t;
                word(m, &g, x + 0.024, -(a.sin() * 0.115), 0.0030, s);
            }
            word(m, &g, x - 0.024, 0.038, 0.0026, "ARM");
        } else {
            word(m, &g, x, 0.068, 0.0036, "FLAPS");
            for (k, s) in [(0.0f32, "0"), (1.5, "1"), (3.0, "2"), (4.0, "3"), (5.0, "FULL")] {
                let a = 0.42 - 0.85 * k / 5.0;
                word(m, &g, x - 0.026, -(a.sin() * 0.115), 0.0034, s);
            }
        }
    }

    // The aft pedestal: ECAM control panel, RMPs, trim panel, PARK BRK,
    // surveillance, cockpit door, printer.
    let w = PED_HALF_W - 0.006;
    let f = ped_face(3.015);
    plate(m, &f, -w, -0.040, w, 0.040, 93.0);
    let g = on(&f);
    for (r, row) in [["ENG", "BLEED", "PRESS", "EL/AC", "EL/DC", "FUEL", "HYD"], ["WHEEL", "F/CTL", "C/B", "CRUISE", "DOOR", "STS", "ALL"]].iter().enumerate() {
        for (k, s) in row.iter().enumerate() {
            let u = -0.150 + k as f32 * 0.050;
            key(m, &g, u, 0.018 - r as f32 * 0.024, 0.020, 0.009, s);
        }
    }
    key(m, &g, 0.203, 0.018, 0.020, 0.009, "CLR");
    key(m, &g, 0.203, -0.006, 0.020, 0.009, "RCL");
    key(m, &g, -0.203, 0.018, 0.020, 0.009, "EMER CANC");
    key(m, &g, -0.203, -0.006, 0.020, 0.009, "TO CONFIG");
    word(m, &g, 0.0, -0.033, 0.0030, "ECAM");

    let f = ped_face(3.135);
    for sx in [-1.0f32, 1.0] {
        let (u0, u1) = if sx < 0.0 { (-w, -0.004) } else { (0.004, w) };
        plate(m, &f, u0, -0.062, u1, 0.062, 94.0 + sx);
        let g = on(&f);
        let cu = (u0 + u1) * 0.5;
        readout(m, &g, cu - 0.020, 0.040, if sx < 0.0 { screen::RMP_L } else { screen::RMP_R });
        for (r, row) in [["VHF 1", "VHF 2", "VHF 3", "HF 1", "HF 2"], ["VOR", "LS", "ADF", "SQWK", "TEL"]].iter().enumerate() {
            for (k, s) in row.iter().enumerate() {
                key(m, &g, cu - 0.088 + k as f32 * 0.034, 0.008 - r as f32 * 0.022, 0.014, 0.0085, s);
            }
        }
        for k in 0..6 {
            m.rbox(&KEY, g.at_h(cu - 0.088 + k as f32 * 0.030, -0.048, 0.002), Vec3::new(0.008, 0.005, 0.002), 0.001, f.rot());
        }
        word(m, &g, cu - 0.020, 0.057, 0.0030, "RMP");
        if sx > 0.0 {
            knob(m, &g, cu + 0.085, 0.036, 0.0095, 96.0);
        }
    }
    // The captain's RMP knob tunes NAV 1 (the simulator's one NAV receiver).
    {
        let g = on(&f);
        let cu = (-w - 0.004) * 0.5;
        let c = g.at(cu + 0.085, 0.036);
        let mut k = Mesh::default();
        k.lathe(&KNOB_MAT, c, f.n(), &[[0.0125, 0.0], [0.0125, 0.008], [0.0085, 0.009], [0.0085, 0.016], [0.0, 0.0165]], 18, false);
        let i = b.add("RMP knob", G_ENGINE, k, Anim::Fixed, c + f.n() * 0.0165, f.n(), None);
        b.pieces[i].hotspot = Some(Hotspot::wheel(Vec3::ZERO, 0.013, "nav_next", "nav_prev"));
    }

    let f = ped_face(3.255);
    plate(m, &f, -w, -0.045, -0.004, 0.045, 97.0);
    let g = on(&f);
    word(m, &g, -0.190, 0.036, 0.0030, "PITCH TRIM");
    word(m, &g, -0.190, 0.022, 0.0024, "NOSE DOWN");
    word(m, &g, -0.190, -0.036, 0.0024, "NOSE UP");
    word(m, &g, -0.090, 0.036, 0.0030, "RUD TRIM");
    knob(m, &g, -0.115, -0.010, 0.0095, 98.0);
    word(m, &g, -0.137, -0.010, 0.0026, "L");
    word(m, &g, -0.093, -0.010, 0.0026, "R");
    readout(m, &g, -0.048, 0.010, screen::RUD_TRIM);
    key(m, &g, -0.048, -0.020, 0.018, 0.008, "RESET");
    // PARK BRK.
    plate(m, &f, 0.004, -0.045, 0.120, 0.045, 99.0);
    word(m, &g, 0.062, 0.036, 0.0034, "PARK BRK");
    word(m, &g, 0.028, -0.034, 0.0028, "OFF");
    word(m, &g, 0.096, -0.034, 0.0028, "ON");
    // Surveillance.
    plate(m, &f, 0.124, -0.045, w, 0.045, 100.0);
    word(m, &g, 0.178, 0.036, 0.0028, "SURV");
    filler(m, &g, 0.130, -0.040, w - 0.004, 0.025, 101.0);
    // Cockpit door and printer at the aft end.
    let f = ped_face(3.355);
    plate(m, &f, -w, -0.036, -0.004, 0.036, 102.0);
    let g = on(&f);
    word(m, &g, -0.120, 0.027, 0.0030, "COCKPIT DOOR");
    toggle(m, &g, -0.120, -0.008, true);
    word(m, &g, -0.075, 0.004, 0.0024, "UNLOCK");
    word(m, &g, -0.075, -0.020, 0.0024, "LOCK");
    plate(m, &f, 0.004, -0.036, w, 0.036, 103.0);
    word(m, &g, 0.120, 0.027, 0.0030, "PRINTER");
    m.rbox(&MASK, g.at_h(0.120, -0.006, 0.0), Vec3::new(0.085, 0.003, 0.002), 0.001, f.rot());
    m.rbox(&mt(mat::PLASTIC, 0.75, 0.74, 0.70), g.at_h(0.120, -0.004, 0.004), Vec3::new(0.075, 0.0006, 0.006), 0.0004, f.rot());
}

/// A key with its legend printed on it.
#[allow(clippy::too_many_arguments)]
fn key(m: &mut Mesh, f: &Face, u: f32, v: f32, hw: f32, hh: f32, s: &str) {
    m.rbox(&KEY, f.at_h(u, v, 0.0030), Vec3::new(hw, hh, 0.0030), 0.0015, f.rot());
    let n = s.chars().count().max(1) as f32;
    let h = (hw * 1.7 / ((n * 1.45 - 0.45) * 0.25 + 0.3)).min(hh * 0.9);
    let hwl = (n * 1.45 - 0.45) * h * 0.25 + h * 0.3;
    rect(m, &legend_mat(style::TEXT, sid(s), KEY.col), f.at_h(u, v, 0.0062), f.ax, f.ay, hwl, h * 0.72);
}

/// A keyboard and cursor control unit: the alphanumeric keyboard, the
/// display keys, the track ball and its click button in the palm rest.
fn kccu(m: &mut Mesh, f: &Face, sx: f32) {
    let cu = sx * 0.226;
    m.rbox(&PANEL, f.at_h(cu, 0.0, 0.008), Vec3::new(0.098, 0.205, 0.010), 0.006, f.rot());
    let g = f.sub(0.0, 0.0, 0.018);
    // The display keys across the top.
    for (k, s) in ["ND", "MFD", "SD", "MAILBOX", "FMS"].iter().enumerate() {
        key(&mut *m, &g, cu - 0.072 + k as f32 * 0.036, 0.180, 0.015, 0.008, s);
    }
    // QWERTY (made up rows), the number block.
    for r in 0..4 {
        for c in 0..10 {
            let u = cu - 0.082 + c as f32 * 0.0182 + (r % 2) as f32 * 0.004;
            let v = 0.140 - r as f32 * 0.020;
            m.rbox(&KEY, g.at_h(u, v, 0.0028), Vec3::new(0.0078, 0.0080, 0.0028), 0.0014, f.rot());
            rect(m, &legend_mat(style::KEY, 0, KEY.col), g.at_h(u, v, 0.0058), f.ax, f.ay, 0.004, 0.004);
        }
    }
    for r in 0..3 {
        for c in 0..6 {
            m.rbox(&KEY, g.at_h(cu - 0.070 + c as f32 * 0.028, 0.050 - r as f32 * 0.020, 0.0028), Vec3::new(0.012, 0.008, 0.0028), 0.0014, f.rot());
        }
    }
    // The palm rest with the track ball and its click key.
    m.rbox(&mt(mat::PLASTIC, 0.05, 0.055, 0.065), g.at_h(cu, -0.120, 0.006), Vec3::new(0.090, 0.075, 0.008), 0.02, f.rot());
    let tb = g.at_h(cu + sx * 0.020, -0.105, 0.012);
    m.lathe(&MASK, tb, f.n(), &[[0.020, 0.0], [0.020, 0.004], [0.0, 0.004]], 18, false);
    m.dome(&mt(mat::PLASTIC, 0.02, 0.022, 0.03), tb + f.n() * 0.003, f.n(), 0.016, 0.012, 16, 0.0);
    m.rbox(&KEY, g.at_h(cu - sx * 0.045, -0.105, 0.013), Vec3::new(0.016, 0.022, 0.004), 0.003, f.rot());
    word_on(m, &g.sub(0.0, 0.0, 0.014), cu, -0.180, 0.0040, "KCCU", Vec3::new(0.05, 0.055, 0.065));
}

// ---------------------------------------------------------------- overhead

/// The overhead's columns (u ranges).
const OH_L: [f32; 2] = [-0.49, -0.185];
const OH_C: [f32; 2] = [-0.175, 0.175];
const OH_R: [f32; 2] = [0.185, 0.49];

/// A panel of the overhead: its plate, title and rows of controls. Each
/// row has a caption ("" for none) and its controls left to right:
/// "NAME" a pushbutton (FAULT / OFF), "NAME|ON" one whose lower legend is
/// ON (blue), "*NAME" a knob, "^NAME" a toggle switch, "!NAME" a guarded red
/// button (FIRE), "-" a gap, "#NAME" a working control built as a piece of
/// its own (its place is returned).
#[allow(clippy::too_many_arguments)]
fn oh_panel(m: &mut Mesh, u0: f32, u1: f32, v0: f32, v1: f32, seed: f32, title: &str, rows: &[(&str, &[&str])]) -> Vec<(String, f32, f32)> {
    let f = oh_face();
    plate(m, &f, u0, v0, u1, v1, seed);
    let g = on(&f);
    let mut out = Vec::new();
    let mut top = v1;
    if !title.is_empty() {
        word(m, &g, (u0 + u1) * 0.5, v1 - 0.0065, 0.0040, title);
        rect(m, &mt(mat::PLASTIC, 0.55, 0.56, 0.57), g.at_h((u0 + u1) * 0.5, v1 - 0.0125, 0.0003), f.ax, f.ay, (u1 - u0) * 0.42, 0.0005);
        top -= 0.013;
    }
    let rh = (top - v0) / rows.len().max(1) as f32;
    for (r, (caption, items)) in rows.iter().enumerate() {
        let cv = top - (r + 1) as f32 * rh + (rh * 0.38).max(0.010);
        if !caption.is_empty() {
            word(m, &g, u0 + 0.014 + caption.len() as f32 * 0.0012, cv, 0.0028, caption);
        }
        let n = items.len().max(1);
        let pitch = ((u1 - u0 - 0.010) / n as f32).min(0.050);
        let start = (u0 + u1) * 0.5 - (n as f32 - 1.0) * pitch * 0.5;
        for (i, it) in items.iter().enumerate() {
            let u = start + i as f32 * pitch;
            let s = seed + (r * 13 + i) as f32 * 1.37;
            if *it == "-" {
                continue;
            }
            let label = it.trim_start_matches(['*', '^', '!', '#']).split('|').next().unwrap_or("");
            if let Some(nm) = it.strip_prefix('#') {
                out.push((nm.to_string(), u, cv));
            } else if it.starts_with('*') {
                knob(m, &g, u, cv, 0.0060, s);
            } else if it.starts_with('^') {
                toggle(m, &g, u, cv, hash(s) > 0.5);
            } else if it.starts_with('!') {
                guarded(m, &g, u, cv, "FIRE", "AGENT", true);
            } else if let Some((_, lo)) = it.split_once('|') {
                pb(m, &g, u, cv, ("FAULT", lit::code(lit::NEVER, lit::AMBER)), (lo, lit::code(lit::NEVER, if lo == "ON" { lit::BLUE } else { lit::WHITE })));
            } else {
                pb(m, &g, u, cv, ("FAULT", lit::code(lit::NEVER, lit::AMBER)), ("OFF", lit::code(lit::NEVER, lit::WHITE)));
            }
            name(m, &g, u, cv + PB + 0.0060, pitch * 0.96, label);
        }
    }
    out
}

fn overhead(m: &mut Mesh, b: &mut Builder) {
    let f = oh_face();
    let hw = OVHD_HALF_W;
    // The box: the panels' backing, its sides up to the ceiling, the front fascia.
    let outline = vec![Vec2::new(-hw, -0.01), Vec2::new(hw, -0.01), Vec2::new(hw, OH_LEN), Vec2::new(-hw, OH_LEN)];
    m.slab(&PANEL_DK, &hp::wind(outline, false), &[], f.o, f.ax, f.ay, 0.012);
    for sx in [-1.0f32, 1.0] {
        let rows: Vec<Vec<SP>> = (0..=20).map(|k| {
            let v = -0.01 + (OH_LEN + 0.01) * k as f32 / 20.0;
            let a = f.at(sx * hw, v);
            let top = Vec3::new(a.x * 1.06, deck_ceiling(a.z) - 0.005, a.z);
            vec![(a, [v, 0.0], 0.0), (inside(top, 0.004), [v, 1.0], 0.0)]
        }).collect();
        m.grid(&LINER_LOW, &rows, false, false);
    }
    let fe = f.at(0.0, -0.01);
    let fc = inside(Vec3::new(0.0, deck_ceiling(fe.z), fe.z), 0.004);
    m.quad(&LINER_LOW, [f.at(-hw, -0.01), f.at(hw, -0.01), Vec3::new(hw, fc.y, fe.z), Vec3::new(-hw, fc.y, fe.z)]);

    let mut work: Vec<(String, f32, f32)> = Vec::new();
    // Forward row: wipers, exterior lights, interior lights.
    oh_panel(m, OH_L[0], OH_L[1], 0.010, 0.130, 200.0, "WIPER", &[("", &["*WIPER", "*RAIN RPLNT", "^EMER EXIT LT"])]);
    work.extend(oh_panel(m, OH_C[0], OH_C[1], 0.010, 0.130, 201.0, "EXT LT", &[("", &["^STROBE", "^BEACON", "^WING", "^NAV LOGO", "^RWY TURN OFF", "#LAND L", "#LAND R", "^NOSE"])]));
    work.extend(oh_panel(m, OH_R[0], OH_R[1], 0.010, 0.130, 202.0, "WIPER", &[("", &["*WIPER", "*RAIN RPLNT", "#DOME"])]));
    // APU and signs; calls; interior lights.
    oh_panel(m, OH_L[0], OH_L[1], 0.140, 0.260, 203.0, "CALLS", &[("", &["MECH", "FWD", "MID", "EXIT", "AFT", "ALL"])]);
    oh_panel(m, OH_C[0], -0.005, 0.140, 0.260, 204.0, "APU", &[("", &["MASTER SW|ON", "START|ON"])]);
    oh_panel(m, 0.005, OH_C[1], 0.140, 0.260, 205.0, "SIGNS", &[("", &["^SEAT BELTS", "^NO SMOKING", "^EMER EXIT LT"])]);
    work.extend(oh_panel(m, OH_R[0], OH_R[1], 0.140, 0.260, 206.0, "INT LT", &[("", &["#OVHD INTEG LT", "^ICE IND", "^STBY COMPASS", "^ANN LT"])]));
    // Anti-ice and engine start; oxygen; cargo smoke.
    oh_panel(m, OH_L[0], OH_L[1], 0.270, 0.420, 207.0, "OXYGEN", &[("", &["CREW SUPPLY", "PASSENGER|ON", "-", "MASK MAN ON"])]);
    oh_panel(m, OH_C[0], OH_C[1], 0.270, 0.340, 208.0, "ANTI ICE", &[("", &["WING|ON", "ENG 1|ON", "ENG 2|ON", "ENG 3|ON", "ENG 4|ON"])]);
    work.extend(oh_panel(m, OH_C[0], OH_C[1], 0.345, 0.420, 209.0, "ENG START", &[("", &["#ENG START", "-", "MAN START 1|ON", "MAN START 2|ON", "MAN START 3|ON", "MAN START 4|ON"])]));
    oh_panel(m, OH_R[0], OH_R[1], 0.270, 0.420, 210.0, "CARGO SMOKE", &[("", &["FWD", "AFT", "BULK", "-"]), ("", &["*TEST", "-", "DISCH", "-"])]);
    // Air and press; recorder and evacuation; ventilation.
    oh_panel(m, OH_L[0], OH_L[1], 0.430, 0.580, 211.0, "RCDR EVAC", &[("", &["^GND CTL", "-", "*EVAC", "CMD|ON"])]);
    oh_panel(m, OH_C[0], OH_C[1], 0.430, 0.580, 212.0, "AIR", &[("", &["PACK 1", "HOT AIR 1", "APU BLEED|ON", "HOT AIR 2", "PACK 2"]), ("", &["ENG 1 BLEED", "ENG 2 BLEED", "*X BLEED", "ENG 3 BLEED", "ENG 4 BLEED"])]);
    oh_panel(m, OH_R[0], OH_R[1], 0.430, 0.580, 213.0, "VENTILATION", &[("", &["AVNCS", "CAB FANS", "-", "*PRESS"])]);
    // Electrics; emergency electrical power; fuel jettison.
    oh_panel(m, OH_L[0], OH_L[1], 0.590, 0.800, 214.0, "EMER ELEC PWR", &[("", &["!EMER GEN", "-", "GEN 1 LINE"]), ("", &["*RAT", "-", "MAN ON"])]);
    work.extend(oh_panel(m, OH_C[0], OH_C[1], 0.590, 0.800, 215.0, "ELEC", &[("", &["#BAT 1", "ESS BAT", "APU BAT", "#BAT 2"]), ("", &["EXT 1|ON", "EXT 2|ON", "EXT 3|ON", "EXT 4|ON"]), ("", &["GEN 1", "GEN 2", "APU GEN A", "APU GEN B", "GEN 3", "GEN 4"])]));
    oh_panel(m, OH_R[0], OH_R[1], 0.590, 0.800, 216.0, "FUEL JETTISON", &[("", &["ARM|ON", "ACTIVE|ON"]), ("ENG MAN START", &["ENG 1|ON", "ENG 2|ON", "ENG 3|ON", "ENG 4|ON"])]);
    // Fuel; flight controls.
    oh_panel(m, OH_L[0], OH_L[1], 0.810, 1.060, 217.0, "FLT CTL", &[("", &["PRIM 1", "PRIM 2", "PRIM 3"]), ("", &["SEC 1", "SEC 2", "SEC 3"]), ("", &["-", "ELAC", "-"])]);
    oh_panel(m, OH_C[0], OH_C[1], 0.810, 1.060, 218.0, "FUEL", &[("MAIN", &["FEED 1", "FEED 2", "FEED 3", "FEED 4"]), ("STBY", &["FEED 1", "FEED 2", "FEED 3", "FEED 4"]), ("", &["OUTR TK", "MID TK", "INR TK", "INR TK", "MID TK", "OUTR TK"]), ("", &["TRIM TK", "X FEED 1|ON", "X FEED 2|ON", "X FEED 3|ON", "X FEED 4|ON", "TRIM TK"])]);
    oh_panel(m, OH_R[0], OH_R[1], 0.810, 1.060, 219.0, "FLT CTL", &[("", &["PRIM 1", "PRIM 2", "PRIM 3"]), ("", &["SEC 1", "SEC 2", "SEC 3"])]);
    // Hydraulics; ADIRS; pressurisation.
    oh_panel(m, OH_L[0], OH_L[1], 1.070, 1.220, 220.0, "ADIRS", &[("", &["*IR 1", "*IR 3", "*IR 2"]), ("", &["ADR 1", "ADR 3", "ADR 2"])]);
    oh_panel(m, OH_C[0], OH_C[1], 1.070, 1.220, 221.0, "HYD", &[("GREEN", &["ENG 1A", "ENG 1B", "ENG 2A", "ENG 2B"]), ("YELLOW", &["ENG 3A", "ENG 3B", "ENG 4A", "ENG 4B"])]);
    oh_panel(m, OH_R[0], OH_R[1], 1.070, 1.220, 222.0, "PRESS", &[("", &["*LDG ELEV", "MAN|ON", "*MAN V/S"])]);
    // Fire, aft.
    oh_panel(m, OH_L[0], OH_L[1], 1.230, 1.370, 223.0, "RESET", &[("", &["*", "-", "*"])]);
    oh_panel(m, OH_C[0], OH_C[1], 1.230, 1.370, 224.0, "ENG FIRE", &[("", &["!ENG 1", "!ENG 2", "!APU", "!ENG 3", "!ENG 4"])]);
    oh_panel(m, OH_R[0], OH_R[1], 1.230, 1.370, 225.0, "MAINT", &[("", &["BLUE SERV", "-", "*OXY"])]);

    // The working controls.
    let g = on(&f);
    for (nm, u, v) in work {
        match nm.as_str() {
            "LAND L" | "LAND R" => {
                let c = g.at(u, v);
                let mut k = Mesh::default();
                k.lathe(&CHROME, c, f.n(), &[[0.0058, 0.0], [0.0058, 0.0018], [0.0044, 0.0022], [0.0044, 0.0044], [0.0, 0.0046]], 10, false);
                let tip = c + f.n() * 0.017;
                k.tube(&CHROME, &[c + f.n() * 0.004, tip], &|t| 0.0019 + 0.0005 * t, 8, true);
                k.dome(&CHROME, tip, f.n(), 0.0026, 0.002, 8, 0.0);
                let i = b.add("landing light switch", G_ENGINE, k, Anim::hinge(Drive::new(Input::LandingLights, -0.6).offset(0.3)), c, f.ax, None);
                b.pieces[i].hotspot = Some(Hotspot::click(f.n() * 0.016, 0.011, "landing_lights"));
            }
            "ENG START" => {
                // CRANK, NORM, IGN START: at NORM, turned to IGN START while the starter runs.
                let c = g.at(u, v);
                let mut k = Mesh::default();
                k.lathe(&KNOB_MAT, c, f.n(), &[[0.0110, 0.0], [0.0110, 0.006], [0.0, 0.007]], 16, false);
                k.rbox(&mt(mat::PLASTIC, 0.02, 0.02, 0.022), c + f.n() * 0.012, Vec3::new(0.0040, 0.0105, 0.006), 0.002, f.rot());
                k.rbox(&mt(mat::PLASTIC, 0.7, 0.7, 0.68), c + f.n() * 0.0182 + f.ay * 0.006, Vec3::new(0.0008, 0.004, 0.0003), 0.0002, f.rot());
                let i = b.add("engine start selector", G_ENGINE, k, Anim::hinge(Drive::new(Input::Ignition, -0.8).smooth(1.1, 1.4)), c, f.n(), None);
                b.pieces[i].hotspot = Some(Hotspot::hold(f.n() * 0.014, 0.014, "starter"));
                for (a, s) in [(0.8f32, "CRANK"), (0.0, "NORM"), (-0.8, "IGN START")] {
                    word(m, &g, u + a.sin() * 0.022, v + a.cos() * 0.019, 0.0024, s);
                }
            }
            "OVHD INTEG LT" => {
                // The panels' integral lighting (the simulator's panel lights, on or
                // off): turned clockwise from OFF.
                let mut k = Mesh::default();
                knob(&mut k, &g, u, v, 0.0060, 206.0);
                let i = b.add("integral light knob", G_ENGINE, k, Anim::hinge(Drive::new(Input::PanelLights, -2.0)), g.at(u, v), f.n(), None);
                b.pieces[i].hotspot = Some(Hotspot::click(f.n() * 0.008, 0.010, "panel_lights"));
            }
            "DOME" => {
                // The dome light: forward for on, as the landing lights' switches (the
                // real one has BRT, DIM and OFF).
                let c = g.at(u, v);
                let mut k = Mesh::default();
                k.lathe(&CHROME, c, f.n(), &[[0.0050, 0.0], [0.0050, 0.0016], [0.0038, 0.0020], [0.0038, 0.0038], [0.0, 0.0040]], 8, false);
                let tip = c + f.n() * 0.014;
                k.tube(&CHROME, &[c + f.n() * 0.004, tip], &|t| 0.0016 + 0.0005 * t, 8, true);
                k.dome(&CHROME, tip, f.n(), 0.0023, 0.0018, 8, 0.0);
                let i = b.add("dome light switch", G_ENGINE, k, Anim::hinge(Drive::new(Input::DomeLight, -0.6).offset(0.3)), c, f.ax, None);
                b.pieces[i].hotspot = Some(Hotspot::click(f.n() * 0.013, 0.010, "dome_light"));
            }
            "BAT 1" | "BAT 2" => {
                let k_ = (nm == "BAT 2") as u8;
                let mut k = Mesh::default();
                pb(&mut k, &g, u, v, ("FAULT", lit::code(lit::NEVER, lit::AMBER)), ("OFF", lit::code(lit::NEVER, lit::WHITE)));
                let c = g.at(u, v);
                let i = b.add(if k_ == 0 { "battery 1" } else { "battery 2" }, G_ENGINE, k, Anim::slide(Drive::new(Input::Battery(k_), -0.0035), f.n()), c, f.n(), None);
                b.pieces[i].hotspot = Some(Hotspot::click(f.n() * 0.0085, 0.012, if k_ == 0 { "battery_l" } else { "battery_r" }));
            }
            _ => {}
        }
    }
}

// ---------------------------------------------------------------- side consoles

fn side_consoles(m: &mut Mesh) {
    let y = CONSOLE_TOP_Y;
    let (z0, z1) = (bz(CON_D[0]), bz(CON_D[1]));
    for sx in [-1.0f32, 1.0] {
        // The top: from the inner edge out to the wall.
        m.patch(&PANEL, 30, 8, sx > 0.0, |a, c| {
            let z = z0 + (z1 - z0) * a;
            let xo = deck_half_w(z, y) - 0.01;
            let x = CON_X + (xo - CON_X) * c;
            (Vec3::new(sx * x, y, z), [z, x], 0.0)
        });
        // The inner face and the ends, down to the floor.
        m.quad(&LINER_LOW, [Vec3::new(sx * CON_X, y, z0), Vec3::new(sx * CON_X, y, z1), Vec3::new(sx * CON_X, FLOOR, z1), Vec3::new(sx * CON_X, FLOOR, z0)]);
        for z in [z0, z1] {
            let xo = deck_half_w(z, y) - 0.01;
            m.quad(&LINER_LOW, [Vec3::new(sx * CON_X, y, z), Vec3::new(sx * xo, y, z), Vec3::new(sx * deck_half_w(z, FLOOR + 0.01), FLOOR, z), Vec3::new(sx * CON_X, FLOOR, z)]);
        }
        m.tube(&PANEL_DK, &[Vec3::new(sx * CON_X, y, z0), Vec3::new(sx * CON_X, y, z1)], &|_| 0.008, 8, true);
        let f = Face::new(Vec3::new(0.0, y + 0.0005, 0.0), Vec3::X, Vec3::NEG_Z);
        let g = f.sub(0.0, 0.0, 0.0);
        // The side-stick's boot and its fixed collar.
        let s = Vec3::new(sx * SIDESTICK.x.abs(), y, SIDESTICK.z);
        m.lathe(&mt(mat::PLASTIC, 0.025, 0.026, 0.03), s, Vec3::Y, &[[0.048, 0.0], [0.048, 0.006], [0.040, 0.010], [0.0, 0.010]], 24, false);
        m.lathe(&mt(mat::RUBBER, 0.02, 0.02, 0.022), s + Vec3::Y * 0.010, Vec3::Y, &[[0.034, 0.0], [0.030, 0.012], [0.022, 0.022], [0.016, 0.030], [0.0, 0.031]], 16, true);
        // The forearm rest ahead of it (the A380's armrest is on the seat; this is the console's pad).
        m.rbox(&LEATHER, s + Vec3::new(sx * 0.02, 0.018, 0.17), Vec3::new(0.055, 0.018, 0.09), 0.015, Quat::IDENTITY);
        // The tiller's housing (the handwheel is a piece).
        let t = Vec3::new(sx * 0.94, y, bz(2.60));
        m.lathe(&mt(mat::PLASTIC, 0.025, 0.026, 0.03), t, Vec3::Y, &[[0.06, 0.0], [0.06, 0.008], [0.0, 0.010]], 20, false);
        word(m, &g, t.x * 1.0 - 0.0, -t.z - 0.075, 0.0034, "STEERING");
        // The lateral console's panel: lights, the audio jacks, the mic switch.
        plate(m, &f, sx * 1.10 - 0.12, -bz(2.50) - 0.05, sx * 1.10 + 0.12, -bz(2.50) + 0.05, 300.0 + sx);
        let gg = on(&f);
        for (k, s) in ["FLOOD LT", "CONSOLE", "TABLE"].iter().enumerate() {
            let u = sx * 1.10 - 0.07 + k as f32 * 0.07;
            knob(m, &gg, u, -bz(2.50) - 0.012, 0.0065, 301.0 + k as f32 + sx);
            word(m, &gg, u, -bz(2.50) + 0.016, 0.0028, s);
        }
        // The oxygen mask stowage box (its doors, the test lever).
        let o = Vec3::new(sx * 1.30, y + 0.06, bz(3.30));
        let o = inside(o, 0.10);
        m.rbox(&mt(mat::PLASTIC, 0.03, 0.032, 0.036), o, Vec3::new(0.075, 0.06, 0.09), 0.01, Quat::IDENTITY);
        m.rbox(&mt(mat::PLASTIC, 0.62, 0.62, 0.60), o + Vec3::new(0.0, 0.061, -0.02), Vec3::new(0.06, 0.0006, 0.035), 0.0004, Quat::IDENTITY);
        m.rbox(&mt(mat::PLASTIC, 0.6, 0.05, 0.03), o + Vec3::new(-sx * 0.076, 0.02, 0.04), Vec3::new(0.004, 0.012, 0.018), 0.002, Quat::IDENTITY);
        // A cup holder and the loudspeaker grille aft.
        m.lathe(&MASK, Vec3::new(sx * 0.95, y, bz(3.45)), Vec3::Y, &[[0.040, 0.0], [0.040, 0.004], [0.034, 0.004], [0.034, -0.06], [0.0, -0.06]], 18, false);
        m.rbox(&mt(mat::PLASTIC, 0.02, 0.02, 0.022).pat(pat::MESH), Vec3::new(sx * 1.10, y + 0.001, bz(3.55)), Vec3::new(0.06, 0.001, 0.05), 0.001, Quat::IDENTITY);
    }
}

// ---------------------------------------------------------------- seats and the aft deck

/// A crew seat: its pedestal on the tracks, the cushion, the reclined back
/// with the headrest, the armrests (the outboard one folded down beside the
/// side-stick), the harness.
fn seat(m: &mut Mesh, c: Vec3, crew: bool) {
    let cushion = c - Vec3::Y * 0.05;
    m.rbox(&SEAT_SHELL, Vec3::new(c.x, (FLOOR + cushion.y) * 0.5 - 0.02, c.z), Vec3::new(0.17, (cushion.y - FLOOR) * 0.5 - 0.03, 0.20), 0.03, Quat::IDENTITY);
    m.rbox(&LEATHER, cushion, Vec3::new(0.24, 0.05, 0.25), 0.04, Quat::IDENTITY);
    let back = Quat::from_rotation_x(0.16);
    let bc = c + Vec3::new(0.0, 0.40, 0.27);
    m.rbox(&LEATHER, bc, Vec3::new(0.24, 0.38, 0.06), 0.045, back);
    m.rbox(&SEAT_SHELL, bc + back * Vec3::new(0.0, 0.0, 0.05), Vec3::new(0.25, 0.39, 0.03), 0.03, back);
    let hc = c + Vec3::new(0.0, 0.86, 0.35);
    m.rbox(&LEATHER, hc, Vec3::new(0.14, 0.08, 0.06), 0.04, back);
    if crew {
        for side in [-1.0f32, 1.0] {
            let a = c + Vec3::new(side * 0.27, 0.21, 0.02);
            m.rbox(&LEATHER, a, Vec3::new(0.035, 0.03, 0.17), 0.02, Quat::IDENTITY);
            m.rbox(&SEAT_SHELL, a - Vec3::new(0.0, 0.10, -0.12), Vec3::new(0.012, 0.09, 0.012), 0.005, Quat::IDENTITY);
        }
        // The harness: shoulder straps over the back, lap belt ends on the cushion.
        for side in [-1.0f32, 1.0] {
            let pts = [c + Vec3::new(side * 0.09, 0.78, 0.31), c + Vec3::new(side * 0.10, 0.82, 0.24), c + Vec3::new(side * 0.10, 0.60, 0.21), c + Vec3::new(side * 0.06, 0.25, 0.17)];
            m.tube(&HARNESS, &pts, &|_| 0.012, 6, true);
            m.rbox(&HARNESS, c + Vec3::new(side * 0.16, 0.012, 0.0), Vec3::new(0.06, 0.006, 0.022), 0.004, Quat::IDENTITY);
        }
        m.lathe(&POLISH, c + Vec3::new(0.0, 0.02, -0.02), Vec3::Y, &[[0.035, 0.0], [0.035, 0.012], [0.0, 0.014]], 16, false);
    }
}

fn seats(m: &mut Mesh) {
    seat(m, SEAT_L, true);
    seat(m, SEAT_R, true);
    // The third occupant (behind the centre) and the fourth (folding, right).
    seat(m, p(-0.22, 4.05, 6.42), true);
    seat(m, p(0.80, 4.45, 6.42), false);
}

fn aft_deck(m: &mut Mesh) {
    let zb = DECK_AFT_Z - 0.004;
    let yc = deck_ceiling(zb);
    // The aft bulkhead (the envelope's section) and the cockpit door in it.
    let ring: Vec<Vec3> = (0..=24).map(|k| wall(zb, FLOOR + (yc - FLOOR) * k as f32 / 24.0, 1.0)).chain((0..=24).map(|k| wall(zb, yc - (yc - FLOOR) * k as f32 / 24.0, -1.0))).collect();
    m.fan(&mt(mat::PLASTIC, 0.36, 0.37, 0.38), Vec3::new(0.0, FLOOR + 1.0, zb), &ring, Vec3::NEG_Z);
    let dc = Vec3::new(0.0, FLOOR + 0.98, zb - 0.02);
    m.rbox(&mt(mat::PLASTIC, 0.30, 0.31, 0.32), dc, Vec3::new(0.42, 0.96, 0.02), 0.01, Quat::IDENTITY);
    m.rbox(&TRIM_MAT, dc + Vec3::new(0.0, 0.0, -0.005), Vec3::new(0.46, 1.00, 0.012), 0.01, Quat::IDENTITY);
    m.rbox(&POLISH, dc + Vec3::new(0.34, -0.02, -0.03), Vec3::new(0.012, 0.06, 0.012), 0.005, Quat::IDENTITY);
    m.disc(&mt(mat::GLASS, 0.0, 0.0, 0.0), dc + Vec3::new(0.0, 0.62, -0.023), Vec3::NEG_Z, Vec3::Y, 0.012, 12);
    // Behind the seats: equipment and coat closets with their circuit breaker panels.
    for sx in [-1.0f32, 1.0] {
        let z = bz(5.15);
        let x = deck_half_w(bz(4.60), FLOOR + 1.62) - 0.30;
        let c = Vec3::new(sx * x, FLOOR + 0.80, z);
        m.rbox(&mt(mat::PLASTIC, 0.32, 0.33, 0.34), c, Vec3::new(0.28, 0.80, 0.55), 0.02, Quat::IDENTITY);
        let f = Face::new(c + Vec3::new(-sx * 0.281, 0.25, 0.0), Vec3::new(0.0, 0.0, -sx), Vec3::Y);
        plate(m, &f, -0.45, -0.30, 0.45, 0.30, 400.0 + sx);
        let g = on(&f);
        for r in 0..9 {
            for k in 0..24 {
                if hash(sx * 7.0 + (r * 31 + k) as f32) < 0.08 {
                    continue;
                }
                m.lathe(&CAP, g.at(-0.42 + k as f32 * 0.0365, 0.25 - r as f32 * 0.062), g.n(), &[[0.0052, 0.0], [0.0052, 0.0016], [0.0038, 0.0022], [0.0038, 0.0085], [0.0, 0.0095]], 8, false);
                if k % 6 == 0 {
                    word(m, &g, -0.42 + k as f32 * 0.0365 + 0.09, 0.27 - r as f32 * 0.062, 0.0028, "");
                }
            }
        }
    }
    // The fire extinguisher and the crash axe beside the door.
    let e = Vec3::new(-0.62, FLOOR + 0.35, zb - 0.10);
    m.lathe(&RED_PAINT, e, Vec3::Y, &[[0.06, 0.0], [0.06, 0.34], [0.03, 0.40], [0.0, 0.40]], 16, true);
    m.rbox(&RED_PAINT, Vec3::new(0.62, FLOOR + 1.05, zb - 0.03), Vec3::new(0.02, 0.22, 0.012), 0.005, Quat::IDENTITY);
}

// ---------------------------------------------------------------- the moving controls

fn levers(b: &mut Builder) {
    // Thrust levers: each its own lever in its slot; the inboard two with their reverse latches.
    for (k, &x) in THR_X.iter().enumerate() {
        let piv = Vec3::new(x, by(THR_PIVOT_H), PED_LEVER_Z);
        let grip = piv + Vec3::Y * THR_ARM;
        let mut m = Mesh::default();
        m.rbox(&mt(mat::SATIN, 0.06, 0.062, 0.068), piv + Vec3::Y * (THR_ARM * 0.45), Vec3::new(0.0045, THR_ARM * 0.45, 0.009), 0.003, Quat::IDENTITY);
        m.rbox(&GRIP, grip, Vec3::new(0.017, 0.016, 0.026), 0.010, Quat::IDENTITY);
        m.rbox(&RED_PAINT, grip + Vec3::new(-x.signum() * 0.017, 0.004, 0.0), Vec3::new(0.0015, 0.005, 0.005), 0.0012, Quat::IDENTITY);
        m.rbox(&mt(mat::PLASTIC, 0.70, 0.70, 0.68), grip + Vec3::new(0.0, 0.0162, 0.0), Vec3::new(0.006, 0.0004, 0.006), 0.0003, Quat::IDENTITY);
        let anim = Anim::hinge2(Drive::new(Input::Throttle, -0.60).offset(0.30), Drive::new(Input::Reverser, 0.16));
        let i = b.add("thrust lever", G_ENGINE, m, anim, piv, Vec3::X, None);
        let inboard = k == 1 || k == 2;
        let h = Hotspot::wheel(grip - piv, 0.018, "throttle_up", "throttle_down");
        b.pieces[i].hotspot = Some(if inboard { Hotspot { hold: Some("reversers"), ..h } } else { h });
        if inboard {
            // The reverse latch under the grip's front, lifted while reversing.
            let lp = grip + Vec3::new(0.0, -0.022, -0.020);
            let mut l = Mesh::default();
            l.rbox(&GRIP, lp + Vec3::new(0.0, 0.0, 0.016), Vec3::new(0.012, 0.004, 0.016), 0.003, Quat::IDENTITY);
            b.add("reverse latch", G_ENGINE, l, Anim::hinge(Drive::new(Input::Reverser, -0.7)), lp, Vec3::X, Some(i));
        }
    }
    // The four ENG MASTER levers: down OFF, up (forward) ON.
    let f = ped_face(MASTER_D);
    let g = on(&f);
    for &x in &THR_X {
        let piv = g.at(x, -0.010);
        let n = f.n();
        let mut m = Mesh::default();
        m.tube(&POLISH, &[piv, piv + n * 0.030], &|_| 0.0030, 8, true);
        m.lathe(&mt(mat::PLASTIC, 0.012, 0.012, 0.013).pat(pat::KNURL), piv + n * 0.026, n, &[[0.0085, 0.0], [0.0095, 0.004], [0.0095, 0.012], [0.0075, 0.016], [0.0, 0.0165]], 14, true);
        let i = b.add("engine master", G_ENGINE, m, Anim::hinge(Drive::new(Input::FuelControl(0), -0.70).offset(0.35)), piv, f.ax, None);
        b.pieces[i].hotspot = Some(Hotspot::click(n * 0.035, 0.013, "ignition"));
    }
    // The speed brake lever (RET forward to FULL aft) and the flap lever (0 aft to FULL forward).
    let f = ped_face(LEVER_D);
    let g = on(&f);
    for sx in [-1.0f32, 1.0] {
        let piv = g.at(sx * LEVER_X, 0.0) - f.n() * 0.03;
        let n = f.n();
        let grip = piv + n * 0.145;
        let mut m = Mesh::default();
        m.tube(&POLISH, &[piv, grip - n * 0.01], &|_| 0.0045, 8, true);
        if sx < 0.0 {
            m.rbox(&GRIP, grip, Vec3::new(0.026, 0.010, 0.012), 0.006, f.rot());
            let i = b.add("speed brake lever", G_ENGINE, m, Anim::hinge(Drive::new(Input::Speedbrake, 0.80).offset(-0.30)), piv, f.ax, None);
            b.pieces[i].hotspot = Some(Hotspot::click(grip - piv, 0.020, "speedbrake"));
        } else {
            m.rbox(&GRIP, grip, Vec3::new(0.022, 0.016, 0.014), 0.007, f.rot());
            m.rbox(&mt(mat::PLASTIC, 0.70, 0.70, 0.68), grip + n * 0.0145, Vec3::new(0.012, 0.004, 0.0004), 0.0003, f.rot());
            let i = b.add("flap lever", G_ENGINE, m, Anim::hinge(Drive::new(Input::FlapLever, -0.85).offset(0.42)), piv, f.ax, None);
            b.pieces[i].hotspot = Some(Hotspot::wheel(grip - piv, 0.020, "flaps_up", "flaps_down"));
        }
    }
    // The pitch trim switch (spring-loaded to centre) and the PARK BRK handle.
    let f = ped_face(3.255);
    let g = on(&f);
    {
        let c = g.at(-0.190, 0.0);
        let mut m = Mesh::default();
        m.lathe(&CHROME, c, f.n(), &[[0.0075, 0.0], [0.0075, 0.002], [0.0055, 0.003], [0.0, 0.003]], 12, false);
        m.rbox(&GRIP, c + f.n() * 0.012, Vec3::new(0.0085, 0.0040, 0.010), 0.003, f.rot());
        let i = b.add("pitch trim switch", G_ENGINE, m, Anim::Fixed, c, f.ax, None);
        b.pieces[i].hotspot = Some(Hotspot::wheel(f.n() * 0.014, 0.014, "trim_down", "trim_up"));
    }
    {
        let c = g.at(0.062, -0.002);
        let n = f.n();
        let mut m = Mesh::default();
        m.lathe(&POLISH, c, n, &[[0.008, 0.0], [0.008, 0.004], [0.005, 0.006], [0.005, 0.020], [0.0, 0.021]], 12, false);
        m.rbox(&RED_PAINT, c + n * 0.026, Vec3::new(0.030, 0.0085, 0.008), 0.005, f.rot());
        let i = b.add("park brake handle", G_ENGINE, m, Anim::hinge(Drive::new(Input::ParkingBrake, -FRAC_PI_2)), c, n, None);
        b.pieces[i].hotspot = Some(Hotspot::click(n * 0.026, 0.020, "parking_brake"));
    }
    // The gear lever on its panel: its wheel-shaped knob, UP at the top of its slot.
    let f = panel_face();
    let g = on(&f);
    let base = g.at(GEAR_U, gear_rest_v() - 0.022);
    let knob_c = base + f.n() * 0.055;
    let mut m = Mesh::default();
    m.tube(&CHROME, &[base, knob_c], &|_| 0.0055, 10, true);
    m.lathe(&mt(mat::PLASTIC, 0.85, 0.85, 0.83), knob_c - f.n() * 0.004, f.n(), &[[0.0, 0.0], [0.020, 0.0], [0.022, 0.006], [0.022, 0.012], [0.020, 0.018], [0.0, 0.018]], 24, false);
    let i = b.add("gear lever", G_ENGINE, m, Anim::slide(Drive::new(Input::GearHandle, -GEAR_TRAVEL * 0.5).offset(GEAR_TRAVEL * 0.5 - 0.022), f.ay), base, f.ax, None);
    b.pieces[i].hotspot = Some(Hotspot::click(knob_c - base + f.n() * 0.006, 0.024, "gear"));
}

fn sticks_and_pedals(b: &mut Builder) {
    for sx in [-1.0f32, 1.0] {
        // The side-stick: a gimbal turning with roll, the stick on it with pitch.
        let top = Vec3::new(sx * SIDESTICK.x.abs(), SIDESTICK.y, SIDESTICK.z);
        let piv = top - Vec3::Y * STICK_LEN;
        let mut gm = Mesh::default();
        gm.lathe(&mt(mat::RUBBER, 0.015, 0.015, 0.017), piv + Vec3::Y * 0.030, Vec3::Y, &[[0.016, 0.0], [0.016, 0.006], [0.0, 0.006]], 12, false);
        let gi = b.add("sidestick gimbal", G_ENGINE, gm, Anim::hinge(Drive::new(Input::Roll, -0.28)), piv, Vec3::Z, None);
        let mut s = Mesh::default();
        s.tube(&GRIP, &[piv + Vec3::Y * 0.03, piv + Vec3::Y * 0.06], &|_| 0.010, 10, true);
        // The grip, leaning forward and inboard a little, the AP disconnect button on top and the radio trigger.
        let lean = Quat::from_rotation_x(-0.20) * Quat::from_rotation_z(-sx * 0.10);
        let gc = piv + Vec3::Y * 0.090;
        s.rbox(&GRIP, gc, Vec3::new(0.020, 0.040, 0.024), 0.016, lean);
        s.rbox(&GRIP, gc + lean * Vec3::new(sx * 0.016, -0.005, -0.010), Vec3::new(0.008, 0.028, 0.014), 0.007, lean);
        s.lathe(&RED_PAINT, gc + lean * Vec3::new(-sx * 0.004, 0.040, -0.004), lean * Vec3::Y, &[[0.0065, 0.0], [0.0065, 0.004], [0.0, 0.0045]], 12, false);
        s.rbox(&mt(mat::PLASTIC, 0.035, 0.036, 0.04), gc + lean * Vec3::new(0.0, 0.010, -0.025), Vec3::new(0.006, 0.010, 0.004), 0.003, lean);
        b.add("sidestick", G_ENGINE, s, Anim::hinge(Drive::new(Input::Pitch, -0.28)), piv, Vec3::X, Some(gi));
        // The tiller's handwheel, turning with the nose wheel.
        let t = Vec3::new(sx * 0.94, CONSOLE_TOP_Y + 0.010, bz(2.60));
        let mut tm = Mesh::default();
        tm.lathe(&GRIP, t, Vec3::Y, &[[0.046, 0.0], [0.048, 0.006], [0.046, 0.012], [0.040, 0.014], [0.012, 0.016], [0.0, 0.017]], 24, false);
        tm.rbox(&GRIP, t + Vec3::new(0.0, 0.030, -0.036), Vec3::new(0.008, 0.022, 0.008), 0.006, Quat::IDENTITY);
        b.add("tiller", G_ENGINE, tm, Anim::hinge(Drive::new(Input::Steer, -1.0)), t, Vec3::Y, None);
        // The rudder pedals: hinged at their foot for the toe brakes, sliding with the rudder.
        for ps in [-1.0f32, 1.0] {
            let x = sx * SEAT_L.x.abs() + ps * 0.10;
            let piv = p(x, 2.24, 6.07);
            let mut pm = Mesh::default();
            let up = Vec3::new(0.0, 0.97, -0.24).normalize();
            pm.rbox(&mt(mat::PLASTIC, 0.04, 0.042, 0.048), piv + up * 0.10, Vec3::new(0.048, 0.10, 0.010), 0.008, Quat::from_rotation_x(-0.245));
            pm.tube(&mt(mat::SATIN, 0.05, 0.052, 0.058), &[piv + up * 0.06 + Vec3::Z * 0.012, piv + Vec3::new(0.0, 0.17, -0.16)], &|_| 0.009, 8, true);
            pm.lathe(&POLISH, piv - Vec3::X * 0.05, Vec3::X, &[[0.008, 0.0], [0.008, 0.10], [0.0, 0.10]], 10, true);
            let anim = Anim::turn_slide(Drive::new(Input::Brake(ps), -0.22), Drive::new(Input::Yaw, -ps * 0.06), Vec3::Z);
            let i = b.add("rudder pedal", G_ENGINE, pm, anim, piv, Vec3::X, None);
            if sx < 0.0 {
                b.pieces[i].hotspot = Some(Hotspot::hold(up * 0.15 + Vec3::Z * 0.012, 0.035, if ps < 0.0 { "brake_left" } else { "brake_right" }));
            }
        }
    }
}

// ---------------------------------------------------------------- what the camera sees

/// Whether a look from `eye` along `d` (body frame) ends on something on the
/// flight deck (true) or goes out through a window (false).
pub fn sees_inside(eye: Vec3, d: Vec3) -> bool {
    let d = d.normalize_or_zero();
    let mut t = 0.03;
    let gz = glare_face().at(0.0, GLARE_HH).z;
    let oh = oh_face();
    while t < 8.0 {
        let q = eye + d * t;
        if q.y < FLOOR + 0.01 || q.z > DECK_AFT_Z {
            return true;
        }
        // The panel and the glareshield ahead; the pedestal; the overhead; the consoles.
        if q.z < gz && q.y < over_nose_y(q.z) - 0.005 && q.x.abs() < GLARE_HW + 0.06 {
            return true;
        }
        if q.x.abs() < PED_W1 && q.y < ped_top(q.z) && q.z > ped_front_z() && q.z < PED_AFT_Z {
            return true;
        }
        let rel = q - oh.o;
        let v = rel.dot(oh.ay);
        if q.x.abs() < OVHD_HALF_W && v > -0.01 && v < OH_LEN && rel.dot(oh.n()) < 0.0 {
            return true;
        }
        if q.x.abs() > CON_X && q.y < CONSOLE_TOP_Y && q.z > bz(CON_D[0]) && q.z < bz(CON_D[1]) {
            return true;
        }
        // Reached the lining: a window, or the wall.
        if q.y >= deck_ceiling(q.z) || q.x.abs() >= deck_half_w(q.z, q.y) || q.z < DECK_FWD_Z {
            return window(q) >= 0.0;
        }
        t += 0.012 + t * 0.01;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aircraft::b747::deck::STRINGS;

    fn deck() -> Builder {
        let mut b = Builder::default();
        build(&mut b);
        b
    }

    /// Straight ahead and over the nose the pilot sees out; the panel, the pedestal and the overhead are inside.
    #[test]
    fn the_pilot_sees_out_and_the_panel() {
        assert!(!sees_inside(EYE, Vec3::NEG_Z));
        assert!(!sees_inside(EYE, Vec3::new(0.0, -0.08, -1.0)));
        assert!(!sees_inside(EYE, Vec3::new(-1.0, 0.0, -0.2)), "out of the side window");
        assert!(sees_inside(EYE, (panel_face().at(EYE.x, DU_V) - EYE).normalize()));
        assert!(sees_inside(EYE, (Vec3::new(0.0, PED_TOP_Y - 0.02, bz(MASTER_D)) - EYE).normalize()));
        assert!(sees_inside(EYE, (oh_face().at(0.0, 0.5) - EYE).normalize()));
    }

    /// Nothing solid of the deck pokes out of the envelope the exterior is built round.
    #[test]
    fn deck_stays_in_its_envelope() {
        let b = deck();
        let mut bad = Vec::new();
        for p in &b.pieces {
            for q in p.mesh.v.iter().map(|v| Vec3::from(v.pos)) {
                let z = q.z.clamp(DECK_FWD_Z, DECK_AFT_Z);
                let y = q.y.clamp(FLOOR, deck_ceiling(z));
                // (the ceiling falls steeply forward: measured a little aft, as the lining's normal leans)
                let ok = q.z >= DECK_FWD_Z - 0.02 && q.z <= DECK_AFT_Z + 0.02 && q.y >= FLOOR - 0.03 && q.y <= deck_ceiling((z + 0.03).min(DECK_AFT_Z)) + 0.02 && q.x.abs() <= deck_half_w(z, y) + 0.02;
                if !ok {
                    bad.push(format!("{}: {q:?} (d {:.2} h {:.2})", p.name, q.z + ZN, q.y + YG));
                    break;
                }
            }
        }
        assert!(bad.is_empty(), "outside the flight deck envelope:\n{}", bad.join("\n"));
    }

    /// Nothing ahead of the eye stands above the published view over the nose.
    #[test]
    fn the_view_over_the_nose_is_clear() {
        let b = deck();
        let mut worst = (f32::MIN, String::new());
        for p in &b.pieces {
            for q in p.mesh.v.iter().map(|v| Vec3::from(v.pos)) {
                // (straight ahead of either pilot, over the panel)
                if p.name != "flight deck lining" && q.y < EYE.y && (q.x.abs() - EYE.x.abs()).abs() < 0.15 && q.z < EYE.z - 0.5 && q.z > DECK_FWD_Z + 0.25 {
                    let over = q.y - over_nose_y(q.z);
                    if over > worst.0 {
                        worst = (over, format!("{} at {q:?}", p.name));
                    }
                }
            }
        }
        assert!(worst.0 < 0.0, "{:.3} m over the 19.5 degree line: {}", worst.0, worst.1);
    }

    /// Every screen is there (the displays once, the EFIS baro windows twice),
    /// and every lit legend names a string and a code the shader knows.
    #[test]
    fn screens_and_legends() {
        let b = deck();
        let mut count = [0usize; 23];
        let mut lit_n = 0;
        for p in &b.pieces {
            for v in p.mesh.v.iter().filter(|v| v.mat[0] == mat::DISPLAY) {
                let id = v.mat[3];
                if id >= screen::LIT {
                    let k = (id - screen::LIT) as u32;
                    assert!(((k / 128) as usize) < STRINGS.len() && k % 128 < 13 * 5, "lit legend {id}");
                    lit_n += 1;
                } else {
                    count[(id - 100.0) as usize] += 1;
                }
            }
        }
        // (four vertices a quad)
        let want: Vec<usize> = (0..23).map(|_| 4).collect();
        assert_eq!(count.to_vec(), want, "screens 100..122");
        assert!(lit_n > 400, "{lit_n}");
    }

    /// The displays are drawn by the A380's own specialised shader (render.rs
    /// `OWN_DISPLAYS`), and plane.wgsl compiles its pages and skin into that
    /// one only, by its id (`KIND == 15u`), not into the generic one.
    #[test]
    fn its_shader_has_its_displays() {
        let id = crate::aircraft::a380::SPEC.id;
        assert!(crate::render::OWN_DISPLAYS.contains(&id));
        let plane = include_str!("../../shaders/plane.wgsl");
        let gate = format!("if (KIND == {id}u) {{ emit = display380(");
        assert!(plane.contains(&gate), "plane.wgsl lacks {gate}");
        for f in ["livery_a380(", "weather_a380(", "relief_a380(", "window_a380(p)", "well_a380(p)"] {
            assert!(plane.contains(&format!("if (KIND == {id}u) {{ return {f}")), "plane.wgsl: {f} not gated on KIND == {id}u");
        }
    }

    /// The shader's copies of the limits are the flight model's.
    #[test]
    fn shader_knows_the_limits() {
        use super::super::flight;
        let src = include_str!("../../shaders/deck380.wgsl");
        for want in [format!("const VMO380 = {:?};", flight::VMO_KT as f32), format!("const MMO380 = {:?};", flight::MMO as f32), format!("const VLE380 = {:?};", flight::VLE_KT as f32), format!("const VLEM380 = {:?};", flight::VLE_MACH as f32)] {
            assert!(src.contains(&want), "deck380.wgsl lacks {want}");
        }
        let vfe: Vec<String> = flight::FLAP_DEG.iter().zip(flight::VFE_KT.iter()).skip(2).map(|(d, v)| format!("vec2f({:?}, {:?})", *d as f32, *v as f32)).collect();
        assert!(src.contains(&format!("const VFE380 = array<vec2f, 4>({});", vfe.join(", "))), "VFE table: {}", vfe.join(", "));
        // CONF 1 is the slats alone: its VFE goes with them, not with a flap angle.
        assert_eq!(flight::FLAP_DEG[1], 0.0);
        assert!(src.contains(&format!("const VFE1_380 = {:?};", flight::VFE_KT[1] as f32)), "VFE CONF 1");
        let deg: Vec<String> = flight::FLAP_DEG.iter().map(|d| format!("{:?}", *d as f32)).collect();
        assert!(src.contains(&format!("const FLAP380 = array<f32, 6>({});", deg.join(", "))), "flap angles: {}", deg.join(", "));
    }

    /// VLS (the PFD's amber strip) is 1.23 times the 1 g stall speed at the
    /// weight and the configuration, the stall as plane.rs's A380 tests
    /// compute it from the lever's notch: CONF FULL at 395 t is the AC's
    /// 138 kt; CONF 1 (slats, no flaps) is well under clean.
    #[test]
    fn vls_is_the_stall_speed_times_1_23() {
        use crate::plane::{Plane, RHO0};
        let s = &super::super::SPEC;
        let vs = |kg: f64, notch: u8| {
            let f = s.flap_frac(notch);
            let slats = if notch >= s.slats_at { 1.0 } else { 0.0 };
            let cl = s.cl0 + s.flap_cl * f + s.cl_a * (s.stall_alpha - s.stall_flap * f + s.stall_slat * slats);
            (2.0 * kg * 9.81 / (RHO0 * s.wing_area * cl)).sqrt() * 1.943_84
        };
        let vls = |kg: f64, notch: u8, alt: f64| {
            let mut p = Plane::spawn(s, 0.6, -2.1, alt, 0.0, 80.0);
            p.fuel = kg - s.mass + 0.5 * s.fuel_kg;
            p.flap_set = notch;
            p.flaps = s.flap_frac(notch);
            p.slats = if notch >= s.slats_at { 1.0 } else { 0.0 };
            assert!((p.mass() - kg).abs() < 1.0);
            vls_kt(&p)
        };
        for (kg, notch) in [(395_000.0, 5u8), (300_000.0, 5), (450_000.0, 3), (500_000.0, 1), (575_000.0, 0)] {
            let (got, want) = (vls(kg, notch, 0.0), 1.23 * vs(kg, notch));
            println!("VLS at {:.0} t, CONF {}: {got:.1} kt (1.23 VS1g {want:.1})", kg / 1000.0, conf_name(notch));
            assert!((got - want).abs() < 1.0, "{got} {want}");
        }
        assert!((vls(395_000.0, 5, 0.0) - 138.0).abs() < 2.5);
        assert!(vls(450_000.0, 1, 0.0) < vls(450_000.0, 0, 0.0) - 10.0);
        // (indicated: at height the same weight's VLS reads a little higher, compressibility)
        let (lo, hi) = (vls(450_000.0, 0, 0.0), vls(450_000.0, 0, 10_668.0));
        assert!(hi > lo && hi < lo + 12.0, "{lo} {hi}");
    }

    fn posed(f: impl Fn(&mut crate::plane::Plane)) -> (Vec<Piece>, Vec<glam::Mat4>) {
        let pieces = deck().pieces;
        let mut p = crate::plane::Plane::spawn(&super::super::SPEC, 0.6, -2.1, 1000.0, 0.0, 120.0);
        p.throttle = 0.0;
        p.ignition = false;
        p.gear_down = true;
        p.flap_set = 0;
        p.speedbrake = 0.0;
        p.parking_brake = false;
        p.landing_lights = false;
        p.sys.elec.master = false;
        p.stick = glam::DVec3::ZERO;
        f(&mut p);
        let pose = p.pose(&pieces);
        (pieces, pose)
    }
    fn centre(pieces: &[Piece], pose: &[glam::Mat4], name: &str, nth: usize) -> Vec3 {
        let i = pieces.iter().enumerate().filter(|(_, p)| p.name == name).nth(nth).unwrap_or_else(|| panic!("no {name}")).0;
        let v = &pieces[i].mesh.v;
        v.iter().map(|q| pose[i].transform_point3(Vec3::from(q.pos))).sum::<Vec3>() / v.len() as f32
    }

    /// The controls move with the simulated state, the right way.
    #[test]
    fn controls_follow_the_simulated_state() {
        let (pc, p0) = posed(|_| {});
        let at = |f: &dyn Fn(&mut crate::plane::Plane), name: &str, nth: usize| -> Vec3 {
            let (pc, p1) = posed(f);
            centre(&pc, &p1, name, nth) - centre(&pc, &p0, name, nth)
        };
        // Thrust forward, the flap lever forward to FULL, the speed brake aft, the gear lever up.
        assert!(at(&|p| p.throttle = 1.0, "thrust lever", 0).z < -0.05);
        assert!(at(&|p| p.flap_set = 5, "flap lever", 0).z < -0.04);
        assert!(at(&|p| p.speedbrake = 1.0, "speed brake lever", 0).z > 0.04);
        assert!(at(&|p| p.gear_down = false, "gear lever", 0).y > 0.03);
        // The masters up and forward; BAT 1 pushed in; the landing light switches over; the park brake turned.
        assert!(at(&|p| p.ignition = true, "engine master", 3).z < -0.005);
        assert!(at(&|p| p.sys.elec.master = true, "battery 1", 0).length() > 0.002);
        assert!(at(&|p| p.landing_lights = true, "landing light switch", 1).length() > 0.003);
        // (the park brake handle turns about its own shaft: compare its pose)
        let (pc1, p1) = posed(|p| p.parking_brake = true);
        let i = pc1.iter().position(|q| q.name == "park brake handle").unwrap();
        assert!(!(p1[i] - p0[i]).abs_diff_eq(glam::Mat4::ZERO, 1e-4));
        // The side-stick: forward and right with the stick, both pilots'; the left pedal forward with left rudder.
        let fwd = at(&|p| p.stick = glam::DVec3::new(1.0, 0.0, 0.0), "sidestick", 0);
        let right = at(&|p| p.stick = glam::DVec3::new(0.0, 0.0, 1.0), "sidestick", 1);
        assert!(fwd.z < -0.01 && right.x > 0.01, "{fwd} {right}");
        assert!(at(&|p| p.stick = glam::DVec3::new(0.0, -1.0, 0.0), "rudder pedal", 0).z < -0.04);
        // The inboard reverse latches lift, the outboard levers have none.
        assert_eq!(pc.iter().filter(|q| q.name == "reverse latch").count(), 2);
    }

    /// Distance from p to a triangle.
    fn tri_dist(p: Vec3, t: [Vec3; 3]) -> f32 {
        let (a, b, c) = (t[0], t[1], t[2]);
        let n = (b - a).cross(c - a);
        if n.length_squared() > 1e-14 {
            let n = n.normalize();
            let q = p - n * (p - a).dot(n);
            let inside = [(a, b), (b, c), (c, a)].iter().all(|(u, v)| (*v - *u).cross(q - *u).dot(n) >= 0.0);
            if inside {
                return (p - q).length();
            }
        }
        [(a, b), (b, c), (c, a)].iter().map(|(u, v)| {
            let e = *v - *u;
            let h = ((p - *u).dot(e) / e.length_squared().max(1e-12)).clamp(0.0, 1.0);
            (p - *u - e * h).length()
        }).fold(f32::MAX, f32::min)
    }

    /// Every mouse target sits on the control it works: within its radius of the piece's own surface.
    #[test]
    fn hotspots_sit_on_their_pieces() {
        let b = deck();
        let mut n = 0;
        for p in &b.pieces {
            let Some(h) = p.hotspot else { continue };
            n += 1;
            let at = p.pivot + Vec3::from(h.at);
            let d = p.mesh.i.chunks(3).map(|t| tri_dist(at, [0, 1, 2].map(|k| Vec3::from(p.mesh.v[t[k] as usize].pos)))).fold(f32::MAX, f32::min);
            assert!(d < h.r + 0.004, "{}: target {d:.3} m from its piece (r {})", p.name, h.r);
            assert!(h.r >= 0.01 && h.r <= 0.04, "{}: radius {}", p.name, h.r);
        }
        assert!(n >= 30, "{n} targets");
    }
}
