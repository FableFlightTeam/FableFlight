//! The pilot's office: the instrument panel as the SR-71A's is laid out, and
//! everything the pilot handles, built for this aircraft rather than borrowed
//! from the Hornet.
//!
//! References (see docs/cockpit-audits/sr71.md):
//! - SR-71A 61-7976, National Museum of the USAF: forward cockpit and
//!   instrument panel photographs (Wikimedia Commons, "Lockheed SR-71A
//!   Blackbird, National Museum of the United States Air Force ... forward
//!   cockpit, instrument panel detail" and "... cockpit, forward view").
//!   Every position below is read off the panel detail photograph, scaled
//!   by the attitude indicator's case (taken as 5.1 in, 0.13 m, a standard
//!   5 in ADI: an estimate) at 0.43 mm a pixel across and 0.45 up; the side
//!   subpanels are folded in at 45 degrees to fit this model's cockpit, which
//!   is a little narrower than the photographs suggest.
//! - SR-71 cockpit photographs on Commons (Flickr 4527966172, 4527969868, the
//!   "triddle" panel view) for the stick, the right console and the seat.
//! - The control stick's switches: a four-way trim button, the CSC/NWS button
//!   (control stick command and nose wheel steering) and a multipurpose
//!   trigger that disconnects the autopilot and the refuelling boom
//!   (worldwarwings.com's summary of the flight manual; the manual itself,
//!   sr-71.org/blackbird/manual/1, was not reachable to check the figure).
//!
//! The dials are plane.wgsl's `gauge` faces; ids 80 and up are this
//! aircraft's own (`sr71_gauge`): the triple display indicator, the Mach and
//! airspeed indicator, the flight director's sphere, the climb and dive
//! indicator, the angle of attack, the compressor inlet pressure, the
//! forward bypass doors, the oil and hydraulic pressures, the CG.
use super::*;

/// This aircraft's gauge faces in plane.wgsl (`sr71_gauge`); the rest are c172::cabin::gauge's.
mod g {
    pub const TDI: f32 = 80.0;
    pub const CIP: f32 = 81.0;
    pub const BYPASS: f32 = 82.0;
    pub const AOA: f32 = 83.0;
    pub const CLIMB_DIVE: f32 = 84.0;
    pub const ACCEL: f32 = 85.0;
    pub const OIL: f32 = 86.0;
    pub const HYD: f32 = 87.0;
    pub const CG: f32 = 88.0;
    pub const LIQ: f32 = 89.0;
    pub const TEMP_F: f32 = 90.0;
    pub const TANK: f32 = 91.0;
    pub const TRIM: f32 = 92.0;
    pub const MACH_IAS: f32 = 93.0;
    pub const FDI: f32 = 94.0;
    /// (the C-130's horizontal situation indicator, plane.wgsl id 61: heading card, course arrow)
    pub const HSI: f32 = 61.0;
}

// ---------------------------------------------------------------- materials

/// The stick grip: moulded black, glossy where the hand wears it.
const GRIP: Mat = mt(mat::PLASTIC, 0.016, 0.016, 0.018);
const GRIP_TOP: Mat = mt(mat::PAINT, 0.020, 0.020, 0.022);
/// The throttle grips: bare, brushed aluminium (photographs: worn silver-grey).
const THR_ALU: Mat = mt(mat::ALU, 0.36, 0.37, 0.38);
/// The yellow T-handles (drag chute, surface limiter release).
const YELLOW: Mat = mt(mat::PAINT, 0.62, 0.42, 0.02);
const WHITE_CAP: Mat = mt(mat::PLASTIC, 0.62, 0.61, 0.57);
const CLEAR: Mat = mt(mat::PLASTIC, 0.30, 0.33, 0.34);
const BTN_GREY: Mat = mt(mat::STEEL, 0.20, 0.20, 0.21);
const GAUGE_M: Mat = mt(mat::GAUGE, 0.02, 0.02, 0.02);

// ---------------------------------------------------------------- panel helpers

fn gm(id: f32) -> Mat {
    GAUGE_M.x(id)
}
/// A square instrument case (the ADI's, the HSI's) with a screw in each corner.
fn case(m: &mut Mesh, f: &Face, u: f32, v: f32, hw: f32, hh: f32, seed: f32) {
    m.rbox(&BLK, f.at_h(u, v, 0.0035), Vec3::new(hw, hh, 0.0035), 0.003, f.rot());
    for (k, (du, dv)) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].iter().enumerate() {
        m.screw(&SCREW_BLACK, f.at_h(u + du * (hw - 0.0045), v + dv * (hh - 0.0045), 0.007), f.n(), 0.0019, seed + k as f32);
    }
}
/// A rectangular instrument face (the TDI, the angle of attack) sunk into its case.
fn window(m: &mut Mesh, f: &Face, u: f32, v: f32, hx: f32, hy: f32, id: f32, seed: f32) {
    m.rbox(&BLK, f.at_h(u, v, 0.004), Vec3::new(hx + 0.007, hy + 0.007, 0.004), 0.003, f.rot());
    rect(m, &gm(id), f.at_h(u, v, 0.0105), f.ax, f.ay, hx, hy);
    // The bezel's lip round the glass.
    for (du, dv, hu, hv) in [(0.0, hy + 0.0025, hx + 0.004, 0.0025), (0.0, -hy - 0.0025, hx + 0.004, 0.0025), (hx + 0.0025, 0.0, 0.0025, hy), (-hx - 0.0025, 0.0, 0.0025, hy)] {
        m.rbox(&BEZEL, f.at_h(u + du, v + dv, 0.0125), Vec3::new(hu, hv, 0.0015), 0.0008, f.rot());
    }
    for (k, (du, dv)) in [(-1.0f32, -1.0f32), (1.0, 1.0)].iter().enumerate() {
        m.screw(&SCREW_BLACK, f.at_h(u + du * (hx + 0.0045), v + dv * (hy + 0.0045), 0.012), f.n(), 0.0016, seed + k as f32);
    }
}
/// A warning or indicator light: a lens in its bezel with one legend and no
/// made-up second line (deck747.wgsl legend style 11, the G650's cap style).
fn lamp(m: &mut Mesh, f: &Face, u: f32, v: f32, hw: f32, hh: f32, s: u32, lens: &Mat) {
    m.rbox(&BEZEL, f.at_h(u, v, 0.003), Vec3::new(hw + 0.002, hh + 0.002, 0.003), 0.0012, f.rot());
    m.rbox(lens, f.at_h(u, v, 0.0062), Vec3::new(hw, hh, 0.0006), 0.0004, f.rot());
    rect(m, &legend_mat(11, s, Vec3::new(0.03, 0.02, 0.02)), f.at_h(u, v, 0.0070), f.ax, f.ay, hw, hh);
}
/// A toggle with a white plastic tip (the exhaust gas temperature trim switches).
fn white_toggle(m: &mut Mesh, f: &Face, u: f32, v: f32, lean: f32) {
    let c = f.at(u, v);
    let n = f.n();
    m.lathe(&CHROME, c, n, &[[0.0055, 0.0], [0.0055, 0.0018], [0.0040, 0.0022], [0.0040, 0.0045], [0.0, 0.0047]], 10, false);
    let tip = c + n * 0.013 + f.ay * lean;
    m.tube(&CHROME, &[c + n * 0.004, tip], &|t| 0.0017 + 0.0004 * t, 8, false);
    let d = (tip - c).normalize();
    m.lathe(&WHITE_CAP, tip - d * 0.001, d, &[[0.0, 0.0], [0.0042, 0.0], [0.0046, 0.004], [0.0044, 0.0095], [0.0032, 0.0108], [0.0, 0.011]], 12, true);
}
/// A bar knob: a round skirt with a raised pointer bar across it (the inlet
/// controls' selectors), `a` its turn from straight up.
fn bar_knob(m: &mut Mesh, f: &Face, u: f32, v: f32, r: f32, a: f32, mat: &Mat, pointer: bool) {
    let c = f.at(u, v);
    let n = f.n();
    m.lathe(&hp::KNOB, c, n, &[[r, 0.0], [r, r * 0.35], [r * 0.9, r * 0.45], [0.0, r * 0.45]], 18, false);
    let rot = f.rot() * Quat::from_rotation_z(a);
    m.rbox(mat, c + n * (r * 0.9), Vec3::new(r * 0.28, r * 1.05, r * 0.45), r * 0.12, rot);
    if pointer {
        m.rbox(&hp::INK, c + n * (r * 1.36) + rot * Vec3::new(0.0, r * 0.62, 0.0), Vec3::new(r * 0.07, r * 0.36, 0.0003), 0.0001, rot);
    }
}
/// A plain round knob with a knurled skirt (the HSI's heading and course knobs).
fn set_knob(m: &mut Mesh, f: &Face, u: f32, v: f32, r: f32) {
    let c = f.at(u, v);
    m.lathe(&hp::KNOB.pat(pat::KNURL), c, f.n(), &[[r, 0.0], [r, r * 0.9], [r * 0.85, r * 1.05], [0.0, r * 1.1]], 16, false);
    m.rbox(&hp::INK, c + f.n() * (r * 1.105) + f.ay * (r * 0.5), Vec3::new(r * 0.08, r * 0.35, 0.0002), 0.0001, f.rot());
}
/// A yellow T handle on its stalk, out of the panel by `out`: the bar along
/// `along`, words left and right of its middle.
fn t_handle(m: &mut Mesh, c: Vec3, n: Vec3, along: Vec3, half: f32, out: f32, words: [&str; 2]) {
    m.lathe(&STEEL, c - n * 0.004, n, &[[0.0055, 0.0], [0.0055, 0.004], [0.0035, 0.005], [0.0035, out], [0.0, out]], 10, false);
    let up = n.cross(along).normalize();
    let rot = Quat::from_mat3(&Mat3::from_cols(along, up, n));
    let bc = c + n * (out + 0.006);
    m.rbox(&YELLOW, bc, Vec3::new(half, 0.0075, 0.0065), 0.004, rot);
    // the dark boss in its middle, over the stalk
    m.rbox(&BLK, bc + n * 0.0015, Vec3::new(0.0055, 0.0068, 0.0063), 0.002, rot);
    for (k, w) in words.iter().enumerate() {
        let s = if k == 0 { -1.0 } else { 1.0 };
        rect(m, &legend_mat(style::RED_PLACARD, sid(w), YELLOW.col), bc + n * 0.0066 + along * (s * half * 0.55), along, up, half * 0.36, 0.0042);
    }
}

// ---------------------------------------------------------------- the panel

/// Where the main panel ends either side, and the side subpanels folded back from there.
const EDGE: f32 = 0.27;
const WING_A: f32 = 0.785; // 45 degrees
const WING_W: f32 = 0.10;
const BOTTOM: f32 = -0.235;

/// A side subpanel's face: u from 0 at the fold outwards (negative on the left).
fn wing(f: &Face, s: f32) -> Face {
    let ax = f.ax * WING_A.cos() + f.n() * (s * WING_A.sin());
    Face::new(f.at(s * EDGE, 0.0), ax, f.ay)
}

pub(super) fn panel(m: &mut Mesh, f: &Face, b: &mut Builder) {
    // The panel, its upper corners cut to clear the windscreen's panes.
    let outline = vec![Vec2::new(EDGE, BOTTOM), Vec2::new(-EDGE, BOTTOM), Vec2::new(-EDGE, 0.10), Vec2::new(-0.20, 0.175), Vec2::new(0.20, 0.175), Vec2::new(EDGE, 0.10)];
    m.slab(&BLK, &hp::wind(outline, false), &[], f.o, f.ax, f.ay, 0.03);
    let g = f.sub(0.0, 0.0, 0.0004);
    // ---- the flight instruments: the attitude director over the HSI, in square cases
    case(m, f, 0.0, 0.070, 0.058, 0.058, 1.0);
    dial(m, f, 0.0, 0.070, 0.047, g::FDI, 2.0);
    case(m, f, 0.0, -0.048, 0.055, 0.055, 3.0);
    dial(m, f, 0.0, -0.048, 0.044, g::HSI, 4.0);
    set_knob(m, f, -0.047, -0.112, 0.0075);
    set_knob(m, f, 0.047, -0.112, 0.0075);
    hp::word(m, &g, -0.047, -0.096, 0.0027, "HDG");
    hp::word(m, &g, 0.047, -0.096, 0.0027, "CRS");
    // Mach and airspeed, the altimeter, the clock over it, the vertical speed.
    dial(m, f, -0.1075, 0.0655, 0.036, g::MACH_IAS, 5.0);
    dial(m, f, 0.1075, 0.0655, 0.036, gauge::ALT, 6.0);
    dial(m, f, 0.097, 0.1375, 0.022, gauge::CLOCK, 7.0);
    dial(m, f, 0.108, -0.035, 0.031, gauge::VSI, 8.0);
    // The triple display indicator: KEAS, altitude and Mach on counters.
    window(m, f, -0.103, -0.031, 0.030, 0.044, g::TDI, 9.0);
    // ---- the inlets: compressor inlet temperature and pressure, the spikes'
    // and forward bypass doors' positions, the accelerometer, and the inlets'
    // manual controls under them.
    dial(m, f, -0.192, 0.058, 0.024, gauge::CIT, 10.0);
    hp::word(m, &g, -0.192, 0.024, 0.0027, "CIT");
    dial(m, f, -0.180, -0.052, 0.022, g::CIP, 11.0);
    for (k, (u, id, name)) in [(-0.205f32, gauge::SPIKE, "SPIKE"), (-0.150, g::BYPASS, "FWD BYPASS"), (-0.095, g::ACCEL, "ACCEL")].iter().enumerate() {
        dial(m, f, *u, -0.112, 0.022, *id, 12.0 + k as f32);
        hp::word(m, &g, *u, -0.141, 0.0027, name);
    }
    // The spikes' and the forward bypass doors' manual selectors (AUTO, then by Mach / percent open).
    for (k, u) in [-0.232f32, -0.188, -0.137, -0.092].iter().enumerate() {
        bar_knob(m, &g, *u, -0.168, 0.0085, -2.2 + 0.1 * k as f32, &hp::KNOB, true);
        hp::word(m, &g, *u, -0.181, 0.0026, if k % 2 == 0 { "L" } else { "R" });
    }
    hp::word(m, &g, -0.210, -0.152, 0.0026, "SPIKE");
    hp::word(m, &g, -0.115, -0.152, 0.0026, "FWD BYPASS");
    // The inlets' restart switches, and the trim position indicators.
    for (k, u) in [-0.244f32, -0.212].iter().enumerate() {
        hp::toggle(m, &g.sub(0.0, 0.0, 0.0), *u, -0.212, false);
        hp::word(m, &g, *u, -0.226, 0.0026, if k == 0 { "L" } else { "R" });
    }
    hp::word(m, &g, -0.228, -0.196, 0.0026, "RESTART");
    for (k, (u, name)) in [(-0.163f32, "PITCH"), (-0.122, "ROLL"), (-0.081, "YAW")].iter().enumerate() {
        dial(m, f, *u, -0.203, 0.016, g::TRIM, 20.0 + k as f32);
        hp::word(m, &g, *u, -0.228, 0.0025, name);
    }
    // ---- top left: the air refuelling switch and its lights, the nose wheel steering and KEAS lights
    hp::toggle(m, &g, -0.128, 0.152, true);
    hp::word(m, &g, -0.128, 0.168, 0.0026, "AIR REFUEL");
    hp::rbutton(m, &g, -0.085, 0.152, 0.0045);
    hp::word(m, &g, -0.085, 0.165, 0.0025, "RESET");
    let amber = mt(mat::LAMP, 1.0, 0.55, 0.05).x(lamp::ANNUNC);
    lamp(m, f, -0.140, 0.124, 0.009, 0.0055, sid("NWS"), &GREEN_LENS);
    lamp(m, f, -0.115, 0.124, 0.009, 0.0055, sid("KEAS"), &amber);
    lamp(m, f, -0.087, 0.124, 0.011, 0.0055, sid("READY"), &GREEN_LENS);
    // The marker beacon light, between the attitude director and the vertical speed.
    lamp(m, f, 0.072, 0.014, 0.007, 0.0040, sid("MKR"), &mt(mat::LAMP, 0.85, 0.85, 0.9).x(lamp::ANNUNC));
    // ---- left: the drag chute handle (a piece of its own), the temperature
    // indicator, the RSO's ejection light and the bail-out switch
    rect(m, &legend_mat(style::TEXT, sid("PULL TO DEPLOY"), BLK.col), g.at(-0.245, 0.083), f.ax, f.ay, 0.020, 0.0042);
    rect(m, &legend_mat(style::TEXT, sid("JETTISON PUSH"), BLK.col), g.at(-0.245, 0.071), f.ax, f.ay, 0.020, 0.0042);
    m.rbox(&BEZEL, f.at_h(-0.245, 0.040, 0.0015), Vec3::new(0.009, 0.009, 0.0015), 0.002, f.rot());
    dial(m, f, -0.248, -0.030, 0.024, g::TEMP_F, 22.0);
    hp::word(m, &g, -0.248, -0.063, 0.0026, "TEMP");
    lamp(m, f, -0.168, -0.004, 0.013, 0.0075, sid("RSO EJECTED"), &RED_LENS);
    hp::guarded(m, &g, -0.205, -0.004, false);
    hp::word(m, &g, -0.205, 0.016, 0.0025, "RSO BAILOUT");
    // ---- right: the engines' instruments, two by two: rpm, exhaust gas
    // temperature, nozzle position, fuel flow, oil pressure; the hydraulic
    // pressures and the navigation display selectors beside them
    for (r, (v, id, name)) in [(0.055f32, gauge::JET_RPM, "RPM"), (-0.030, gauge::JET_EGT, "EGT"), (-0.088, gauge::NOZZLE, "NOZ"), (-0.146, gauge::JET_FF, "FF"), (-0.204, g::OIL, "OIL PRESS")].iter().enumerate() {
        for (k, u) in [0.178f32, 0.228].iter().enumerate() {
            dial(m, f, *u, *v, 0.019, *id, 30.0 + (r * 2 + k) as f32);
        }
        hp::word(m, &g, 0.203, *v + 0.0255, 0.0025, name);
    }
    for (k, v) in [-0.146f32, -0.204].iter().enumerate() {
        dial(m, f, 0.118, *v, 0.019, g::HYD, 40.0 + k as f32);
        hp::word(m, &g, 0.118, *v + 0.0255, 0.0025, if k == 0 { "SPIKE HYD" } else { "SURF HYD" });
    }
    bar_knob(m, &g, 0.080, -0.098, 0.0085, 0.6, &hp::KNOB, true);
    hp::word(m, &g, 0.080, -0.080, 0.0025, "DISPLAY MODE");
    hp::pbutton(m, &g, 0.124, -0.090, 0.0085, 0.0055, style::BUTTON, sid("TACAN"));
    for (k, v) in [-0.150f32, -0.205].iter().enumerate() {
        hp::toggle(m, &g, 0.075, *v, k == 0);
        hp::word(m, &g, 0.075, *v + 0.016, 0.0024, if k == 0 { "BRG SEL" } else { "ATT REF" });
    }
    // ---- bottom middle, under the HSI: the surface limiter's release and the
    // flight control computers' reset buttons (the pedestal carries on below)
    m.rbox(&GREY_DK, f.at_h(0.0, -0.175, 0.001), Vec3::new(0.052, 0.058, 0.001), 0.002, f.rot());
    t_handle(m, f.at(-0.030, -0.196), f.n(), f.ax, 0.020, 0.016, ["SURF", "LIMIT"]);
    hp::word(m, &g, -0.030, -0.170, 0.0025, "SURF LIMIT");
    for (k, v) in [-0.140f32, -0.172, -0.204].iter().enumerate() {
        lamp(m, f, 0.036, *v, 0.010, 0.0085, sid("RESET"), &RED_LENS);
        let _ = k;
    }
    hp::word(m, &g, 0.036, -0.124, 0.0024, "CMPTR");
    // ---- the side subpanels
    left_wing(m, f);
    right_wing(m, f);
    pedestal(m, f);
    // The drag chute's handle: a yellow T, pulled out to stream the chute.
    let c = f.at_h(-0.245, 0.040, 0.0);
    let mut handle = Mesh::default();
    t_handle(&mut handle, c, f.n(), f.ax, 0.026, 0.020, ["DRAG", "CHUTE"]);
    let piece = b.add("drag chute handle", G_ENGINE, handle, Anim::slide(Drive::new(Input::Spoiler(-1.0), 0.025), f.n()), c, f.n(), None);
    b.pieces[piece].hotspot = Some(Hotspot::click(f.n() * 0.026, 0.020, "speedbrake"));
}

/// The left subpanel: the temperature selector and the air conditioning
/// switches, the landing gear's lights and handle (a piece), the emergency
/// brake handle under it, the anti-skid and steering switches.
fn left_wing(m: &mut Mesh, f: &Face) {
    let w = wing(f, -1.0);
    let outline = vec![Vec2::new(0.0, BOTTOM), Vec2::new(-WING_W, BOTTOM), Vec2::new(-WING_W, 0.05), Vec2::new(-0.004, 0.10), Vec2::new(0.0, 0.10)];
    m.slab(&BLK, &hp::wind(outline, false), &[], w.o, w.ax, w.ay, 0.03);
    let g = w.sub(0.0, 0.0, 0.0004);
    bar_knob(m, &g, -0.050, 0.045, 0.0095, 0.5, &hp::KNOB, true);
    hp::word(m, &g, -0.050, 0.070, 0.0027, "TEMP IND SEL");
    for (k, (u, name)) in [(-0.075f32, "AUTO TEMP"), (-0.030, "REFRIG")].iter().enumerate() {
        hp::toggle(m, &g, *u, 0.000, k == 0);
        hp::word(m, &g, *u, 0.016, 0.0024, name);
    }
    for (k, (u, name)) in [(-0.075f32, "ANTI SKID"), (-0.030, "ALT STEER")].iter().enumerate() {
        hp::toggle(m, &g, *u, -0.045, k == 0);
        hp::word(m, &g, *u, -0.029, 0.0024, name);
    }
    // The gear's three green lights over the handle's slot.
    hp::word(m, &g, -0.050, -0.066, 0.0027, "LDG GEAR");
    for (i, s) in ["NOSE", "LEFT", "RIGHT"].iter().enumerate() {
        lamp(m, &w, -0.080 + i as f32 * 0.030, -0.080, 0.011, 0.0055, sid(s), &GREEN_LENS);
    }
    m.rbox(&mt(mat::BLACK, 0.004, 0.004, 0.004), w.at_h(GEAR_U, GEAR_V + 0.03, 0.0), Vec3::new(0.0055, 0.036, 0.002), 0.002, w.rot());
    hp::word(m, &g, GEAR_U + 0.022, GEAR_V + 0.058, 0.0025, "UP");
    hp::word(m, &g, GEAR_U + 0.022, GEAR_V - 0.002, 0.0025, "DN");
    hp::word(m, &g, BRAKE_U, BRAKE_V + 0.017, 0.0025, "EMER BRAKE");
}

/// The right subpanel: the fuel quantity, the liquid nitrogen, the centre of
/// gravity and the tanks' pressure, the fuel transfer and dump switches.
fn right_wing(m: &mut Mesh, f: &Face) {
    let w = wing(f, 1.0);
    let outline = vec![Vec2::new(WING_W, BOTTOM), Vec2::new(0.0, BOTTOM), Vec2::new(0.0, 0.10), Vec2::new(0.004, 0.10), Vec2::new(WING_W, 0.05)];
    m.slab(&BLK, &hp::wind(outline, false), &[], w.o, w.ax, w.ay, 0.03);
    let g = w.sub(0.0, 0.0, 0.0004);
    dial(m, &w, 0.050, 0.010, 0.036, gauge::JET_FUEL, 50.0);
    hp::word(m, &g, 0.050, 0.060, 0.0027, "FUEL");
    dial(m, &w, 0.030, -0.067, 0.018, g::CG, 51.0);
    hp::word(m, &g, 0.030, -0.044, 0.0025, "CG");
    dial(m, &w, 0.030, -0.125, 0.018, g::TANK, 52.0);
    hp::word(m, &g, 0.030, -0.102, 0.0025, "TANK PRESS");
    dial(m, &w, 0.030, -0.185, 0.018, g::LIQ, 53.0);
    hp::word(m, &g, 0.030, -0.162, 0.0025, "LIQ N2");
    for (k, (v, name)) in [(-0.065f32, "FWD TRANS"), (-0.115, "AFT TRANS"), (-0.165, "MAN FUEL")].iter().enumerate() {
        hp::toggle(m, &g, 0.076, *v, k == 1);
        hp::word(m, &g, 0.076, *v + 0.016, 0.0023, name);
    }
    hp::guarded(m, &g, 0.076, -0.210, false);
    hp::word(m, &g, 0.076, -0.193, 0.0023, "FUEL DUMP");
}

/// The pedestal under the panel's middle, between the knees: its cooling
/// grille, a few switches and the trim power switch.
fn pedestal(m: &mut Mesh, f: &Face) {
    let p = f.sub(0.0, 0.0, -0.004);
    let outline = vec![Vec2::new(0.062, -0.40), Vec2::new(-0.062, -0.40), Vec2::new(-0.062, BOTTOM + 0.002), Vec2::new(0.062, BOTTOM + 0.002)];
    m.slab(&GREY_DK, &hp::wind(outline, false), &[], p.o, p.ax, p.ay, 0.16);
    hp::plate(m, &p, -0.060, -0.395, 0.060, BOTTOM - 0.002, 60.0);
    let g = p.sub(0.0, 0.0, 0.0043);
    // The grille: louvres down the middle.
    for i in 0..14 {
        let v = -0.262 - i as f32 * 0.0085;
        m.rbox(&BLK, g.at_h(0.006, v, 0.002), Vec3::new(0.020, 0.0022, 0.002), 0.0008, g.rot() * Quat::from_rotation_x(-0.5));
    }
    for (k, (v, name)) in [(-0.262f32, "W/S DEICE"), (-0.312, "TRIM POWER"), (-0.362, "PITOT HEAT")].iter().enumerate() {
        hp::toggle(m, &g, -0.040, *v, k != 1);
        hp::word(m, &g, -0.040, *v + 0.016, 0.0023, name);
    }
    for v in [-0.272f32, -0.312, -0.352] {
        hp::rbutton(m, &g, 0.044, v, 0.0045);
    }
    hp::word(m, &g, 0.044, -0.255, 0.0023, "TEST");
}

/// On the windscreen's frame over the glare shield: the angle of attack
/// indicator and the climb and dive indicator beside it.
pub(super) fn apex(m: &mut Mesh) {
    let t = 15f32.to_radians();
    let a = Face::new(Vec3::new(0.0, 0.792, -14.990), Vec3::X, Vec3::new(0.0, t.cos(), -t.sin()));
    // The housing, running forward onto the glare shield.
    m.rbox(&BLK, a.at_h(-0.012, -0.002, -0.045), Vec3::new(0.068, 0.042, 0.045), 0.008, a.rot());
    case(m, &a, 0.012, 0.0, 0.040, 0.040, 70.0);
    dial(m, &a, 0.012, 0.0, 0.031, g::CLIMB_DIVE, 71.0);
    window(m, &a, -0.052, -0.004, 0.012, 0.026, g::AOA, 72.0);
    hp::word(m, &a.sub(0.0, 0.0, 0.0004), -0.052, 0.033, 0.0024, "AOA");
}

// ---------------------------------------------------------------- consoles

/// The left console's front panel, ahead of the throttles: the exhaust gas
/// temperature trim switches and the inlets' aft bypass selectors (decorative).
pub(super) fn inlet_panel(m: &mut Mesh, f: &Face, u0: f32, u1: f32, v0: f32, v1: f32) {
    let g = f.sub(0.0, 0.0, 0.0043);
    let cu = (u0 + u1) * 0.5;
    hp::word(m, &g, cu, v1 - 0.012, 0.0040, "EXH GAS TEMP");
    for (k, du) in [-0.026f32, 0.026].iter().enumerate() {
        white_toggle(m, &g, cu + du, v1 - 0.052, 0.0);
        hp::word(m, &g, cu + du + 0.016, v1 - 0.040, 0.0026, "INCR");
        hp::word(m, &g, cu + du + 0.016, v1 - 0.052, 0.0026, "HOLD");
        hp::word(m, &g, cu + du + 0.016, v1 - 0.064, 0.0026, "DECR");
        hp::word(m, &g, cu + du - 0.012, v1 - 0.030, 0.0030, if k == 0 { "L" } else { "R" });
    }
    hp::word(m, &g, cu, v1 - 0.090, 0.0040, "INLET AFT BYP");
    for (k, du) in [-0.028f32, 0.028].iter().enumerate() {
        let (mat, ptr) = if k == 0 { (WHITE_CAP, false) } else { (hp::KNOB, true) };
        bar_knob(m, &g, cu + du, v1 - 0.140, 0.012, -0.5 + 0.3 * k as f32, &mat, ptr);
        hp::word(m, &g, cu + du - 0.016, v1 - 0.164, 0.0026, "CLOSE");
        hp::word(m, &g, cu + du + 0.016, v1 - 0.118, 0.0026, "OPEN");
        hp::word(m, &g, cu + du - 0.018, v1 - 0.122, 0.0030, if k == 0 { "L" } else { "R" });
    }
    let _ = (f, v0);
}

/// Throttle quadrant: where it is, the drum's radius, the levers' lines.
pub(super) const ZQ: f32 = -14.50;
const QX: [f32; 2] = [-0.334, -0.240];
const QR: f32 = 0.145;
const QY: f32 = CON_Y - 0.085;
const LEVER_X: [f32; 2] = [-0.306, -0.264];
/// The levers' angles (rad, + aft) at OFF, IDLE, MIL and MAX A/B (estimates: the gate's marks).
const THR_OFF: f32 = 0.42;
const THR_IDLE: f32 = 0.30;
const THR_MIL: f32 = -0.08;
const THR_MAX: f32 = -0.34;

/// The throttle quadrant: a grey drum on the left console, the two levers
/// running along its top, the gate's marks on its inboard face and the
/// friction lever.
pub(super) fn quadrant(m: &mut Mesh) {
    let arc = 0.66f32;
    let pts: Vec<Vec2> = {
        let mut p = vec![Vec2::new(-QR * arc.sin() - 0.012, CON_Y - QY), Vec2::new(QR * arc.sin() + 0.012, CON_Y - QY)];
        for i in 0..=20 {
            let a = arc - 2.0 * arc * i as f32 / 20.0;
            p.push(Vec2::new(QR * a.sin(), QR * a.cos()));
        }
        p
    };
    // (outline in z, y about the drum's axis, extruded outboard from its inboard face)
    let o = Vec3::new(QX[1], QY, ZQ);
    m.slab(&GREY, &hp::wind(pts, false), &[], o, -Vec3::Z, Vec3::Y, QX[1] - QX[0]);
    // The slots: dark strips along the top, a lip either side.
    for &x in &LEVER_X {
        m.patch(&mt(mat::BLACK, 0.004, 0.004, 0.004), 1, 18, false, |u, v| {
            let a = (v - 0.5) * 2.0 * (arc - 0.05);
            let x = x + (u - 0.5) * 0.009;
            (Vec3::new(x, QY + (QR + 0.0006) * a.cos(), ZQ + (QR + 0.0006) * a.sin()), [u, v], 0.0)
        });
        for s in [-1.0f32, 1.0] {
            let lip: Vec<Vec3> = (0..=18).map(|i| {
                let a = (i as f32 / 18.0 - 0.5) * 2.0 * (arc - 0.05);
                Vec3::new(x + s * 0.0062, QY + (QR + 0.0012) * a.cos(), ZQ + (QR + 0.0012) * a.sin())
            }).collect();
            m.tube(&GREY_DK, &lip, &|_| 0.0016, 6, true);
        }
    }
    // The gate's marks on the inboard face (read from the seat: forward is to the right).
    let side = Face::new(Vec3::new(QX[1] + 0.0006, QY, ZQ), -Vec3::Z, Vec3::Y);
    for (a, name) in [(THR_OFF, "OFF"), (THR_IDLE, "IDLE"), (THR_MIL, "MIL"), (THR_MAX, "MAX A/B")] {
        let r = QR - 0.016;
        let at = Vec2::new(-r * a.sin(), r * a.cos());
        // (a short radial tick, the word inside it)
        let d = side.ax * -a.sin() + side.ay * a.cos();
        let t = side.ax * a.cos() + side.ay * a.sin();
        rect(m, &mt(mat::PAINT, 0.70, 0.70, 0.66), side.at_h(at.x, at.y, 0.0004) + d * 0.009, t, d, 0.0006, 0.0045);
        hp::word(m, &side, at.x * 0.86, at.y * 0.86 - 0.006, 0.0040, name);
    }
    hp::word(m, &side, 0.0, CON_Y - QY + 0.012, 0.0035, "INC FRICTION");
    // The friction lever on the drum's inboard top corner, and the throttles' detent plate.
    let fz = ZQ + 0.070;
    let fp = Vec3::new(QX[1], QY + QR * 0.84, fz);
    m.lathe(&STEEL, fp, Vec3::X, &[[0.007, 0.0], [0.007, 0.006], [0.0, 0.006]], 12, false);
    m.tube(&STEEL, &[fp + Vec3::X * 0.004, fp + Vec3::new(0.012, 0.010, -0.030)], &|_| 0.0028, 8, true);
    m.rbox(&GREY_DK, fp + Vec3::new(0.012, 0.012, -0.034), Vec3::new(0.004, 0.006, 0.008), 0.003, Quat::IDENTITY);
    // Screws round the drum's side plate.
    for i in 0..9 {
        let a = arc * (i as f32 / 4.0 - 1.0);
        let r = QR - 0.006;
        m.screw(&SCREW_PAINT, Vec3::new(QX[1] + 0.0004, QY + r * a.cos(), ZQ + r * a.sin()), Vec3::X, 0.0018, 90.0 + i as f32);
    }
}

/// The right console's front: the autopilot and stability augmentation panel
/// (the autopilot's engage switch works it), the fuel quantity selector; the
/// electrical panel behind it with the battery switch (a piece).
pub(super) fn autopilot_panel(m: &mut Mesh, f: &Face, u0: f32, u1: f32, v0: f32, v1: f32) {
    let g = f.sub(0.0, 0.0, 0.0043);
    let cu = (u0 + u1) * 0.5;
    hp::word(m, &g, cu, v1 - 0.009, 0.0036, "STAB AUG");
    for (k, name) in ["PITCH", "YAW", "ROLL"].iter().enumerate() {
        let u = cu - 0.036 + k as f32 * 0.036;
        hp::guarded(m, &g, u, v1 - 0.042, false);
        hp::word(m, &g, u, v1 - 0.022, 0.0026, name);
    }
    // (the engage switch itself is a piece: `controls`)
    hp::word(m, &g, AP_U, AP_V + 0.023, 0.0034, "AUTOPILOT");
    hp::word(m, &g, AP_U, AP_V - 0.016, 0.0024, "PITCH ROLL");
    for (k, name) in ["MACH HOLD", "KEAS HOLD", "AUTO NAV", "HDG HOLD"].iter().enumerate() {
        let u = cu - 0.042 + (k % 2) as f32 * 0.084;
        let v = v1 - 0.085 - (k / 2) as f32 * 0.040;
        hp::toggle(m, &g, u, v, false);
        hp::word(m, &g, u, v + 0.015, 0.0024, name);
    }
    let _ = v0;
}
pub(super) fn elec_panel(m: &mut Mesh, f: &Face, u0: f32, u1: f32, v0: f32, v1: f32) {
    let g = f.sub(0.0, 0.0, 0.0043);
    let cu = (u0 + u1) * 0.5;
    hp::word(m, &g, cu, v1 - 0.010, 0.0036, "ELEC");
    hp::word(m, &g, BAT_U, BAT_V + 0.022, 0.0030, "BATTERY");
    for (k, name) in ["L GEN", "R GEN"].iter().enumerate() {
        let u = cu - 0.025 + k as f32 * 0.050;
        hp::toggle(m, &g, u, v0 + 0.060, true);
        hp::word(m, &g, u, v0 + 0.077, 0.0024, name);
    }
}

// ---------------------------------------------------------------- what moves

/// The gear handle's slot on the left subpanel, the emergency brake handle under it.
const GEAR_U: f32 = -0.030;
const GEAR_V: f32 = -0.150;
const BRAKE_U: f32 = -0.070;
const BRAKE_V: f32 = -0.205;
/// The battery switch on the electrical panel (console u, v = -z).
const BAT_U: f32 = 0.300;
const BAT_V: f32 = 14.66;
/// The autopilot's engage switch (console u, v).
const AP_U: f32 = 0.300;
const AP_V: f32 = 14.79;

pub(super) fn controls(b: &mut Builder, f: &Face) {
    stick(b);
    throttles(b);
    pedals(b);
    // The landing gear handle: a clear wheel-shaped knob (a red light inside)
    // on an arm moving up and down its slot.
    let w = wing(f, -1.0).sub(GEAR_U, GEAR_V + 0.03, 0.0);
    let mut gh = Mesh::default();
    let arm_top = w.at_h(0.0, 0.0, 0.042);
    gh.tube(&STEEL, &[w.at_h(0.0, 0.0, -0.01), arm_top], &|_| 0.0042, 10, false);
    gh.lathe(&STEEL, w.at_h(0.0, 0.0, 0.0), w.n(), &[[0.007, 0.0], [0.007, 0.003], [0.0045, 0.004]], 12, false);
    let c = arm_top + w.n() * 0.004;
    gh.lathe(&CLEAR, c - w.ax * 0.011, w.ax, &[[0.0, 0.0], [0.014, 0.0], [0.0175, 0.002], [0.0185, 0.006], [0.0185, 0.016], [0.0175, 0.020], [0.014, 0.022], [0.0, 0.022]], 24, true);
    gh.lathe(&RED_LENS, c - w.ax * 0.0115, w.ax, &[[0.0, 0.0], [0.0075, 0.0], [0.0075, 0.023], [0.0, 0.023]], 14, false);
    // ribs round the knob's rim, for the gloved hand
    for k in 0..12 {
        let a = k as f32 / 12.0 * std::f32::consts::TAU;
        let d = w.ay * a.cos() + w.n() * a.sin();
        gh.rbox(&CLEAR, c + d * 0.0186, Vec3::new(0.0095, 0.0012, 0.0012), 0.0005, Quat::from_mat3(&Mat3::from_cols(w.ax, d, w.ax.cross(d))));
    }
    let piece = b.add("gear handle", G_ENGINE, gh, Anim::slide(Drive::new(Input::GearHandle, -0.028), w.ay), w.o, Vec3::X, None);
    b.pieces[piece].hotspot = Some(Hotspot::click(c - w.o, 0.020, "gear"));
    // The emergency (and parking) brake: a T handle under it, pulled out to set.
    let pb = wing(f, -1.0).sub(BRAKE_U, BRAKE_V, 0.0);
    let mut ph = Mesh::default();
    ph.lathe(&STEEL, pb.at_h(0.0, 0.0, -0.004), pb.n(), &[[0.004, 0.0], [0.004, 0.024], [0.0, 0.024]], 10, false);
    ph.tube(&mt(mat::PLASTIC, 0.06, 0.06, 0.065), &[pb.at_h(-0.020, 0.0, 0.027), pb.at_h(0.020, 0.0, 0.027)], &|t| 0.0058 - 0.0012 * (1.0 - (2.0 * t - 1.0).abs()), 12, true);
    let piece = b.add("parking brake handle", G_ENGINE, ph, Anim::slide(Drive::new(Input::ParkingBrake, 0.03), pb.n()), pb.o, Vec3::X, None);
    b.pieces[piece].hotspot = Some(Hotspot::click(pb.n() * 0.027, 0.016, "parking_brake"));
    // The battery switch: a lever-lock toggle on the electrical panel, forward ON.
    let base = Vec3::new(BAT_U, CON_Y + 0.0043, -BAT_V);
    let mut bt = Mesh::default();
    bt.lathe(&CHROME, base, Vec3::Y, &[[0.0060, 0.0], [0.0060, 0.0020], [0.0044, 0.0025], [0.0044, 0.0050], [0.0, 0.0052]], 10, false);
    bt.tube(&CHROME, &[base + Vec3::Y * 0.004, base + Vec3::Y * 0.019], &|t| 0.0021 - 0.0004 * t, 8, false);
    bt.dome(&CHROME, base + Vec3::Y * 0.019, Vec3::Y, 0.0030, 0.0024, 10, 0.0);
    let piece = b.add("battery switch", G_ENGINE, bt, Anim::hinge(Drive::new(Input::Master, -0.55).offset(0.28)), base, Vec3::X, None);
    b.pieces[piece].hotspot = Some(Hotspot::click(Vec3::Y * 0.018, 0.012, "master"));
    // The autopilot's engage switch (both axes): it shows no state of its own.
    let base = Vec3::new(AP_U, CON_Y + 0.0043, -AP_V);
    let mut ap = Mesh::default();
    ap.lathe(&CHROME, base, Vec3::Y, &[[0.0060, 0.0], [0.0060, 0.0020], [0.0044, 0.0025], [0.0044, 0.0050], [0.0, 0.0052]], 10, false);
    let tip = base + Vec3::new(0.0, 0.016, 0.006);
    ap.tube(&CHROME, &[base + Vec3::Y * 0.004, tip], &|t| 0.0021 - 0.0004 * t, 8, false);
    ap.lathe(&WHITE_CAP, tip, (tip - base).normalize(), &[[0.0, 0.0], [0.0040, 0.0], [0.0042, 0.006], [0.0, 0.0075]], 10, true);
    let piece = b.add("autopilot switch", G_ENGINE, ap, Anim::Fixed, base, Vec3::X, None);
    b.pieces[piece].hotspot = Some(Hotspot::click(tip - base + Vec3::Y * 0.003, 0.012, "ap"));
}

/// Where the stick stands (the Hornet's point, moved to this cockpit), and its grip's frame.
const STICK: Vec3 = Vec3::new(0.0, hp::STICK.y + FRONT.y, -14.74);
/// The grip's foot, above the column's collar.
const GRIP0: Vec3 = Vec3::new(0.0, STICK.y + 0.300, STICK.z + 0.004);

/// A loft of ellipses along `spine`: half width across (x) and half depth (fore and aft) by t.
fn loft(m: &mut Mesh, mat: &Mat, spine: &[Vec3], size: &dyn Fn(f32) -> (f32, f32)) {
    let n = spine.len();
    let rows: Vec<Vec<SP>> = (0..n).map(|i| {
        let t = i as f32 / (n - 1) as f32;
        let tan = (spine[(i + 1).min(n - 1)] - spine[i.saturating_sub(1)]).normalize();
        let side = Vec3::X;
        let fwd = side.cross(tan).normalize();
        let side = tan.cross(fwd).normalize();
        let (a, d) = size(t);
        (0..=20).map(|k| {
            let ang = k as f32 / 20.0 * std::f32::consts::TAU;
            (spine[i] + side * (ang.cos() * a) + fwd * (ang.sin() * d), [ang * a, t * 0.15], 0.0)
        }).collect()
    }).collect();
    m.grid(mat, &rows, true, false);
}

/// The stick: a column from the floor through its egg-shaped boot to a
/// collar, the grip rising from it and bending left into a broad head: the
/// interphone button (ribbed) on the head's left lobe, the trim button (a
/// four-way hat, ringed) in its middle, the CSC/NWS button on the right, the
/// trigger under the head at the front.
fn stick(b: &mut Builder) {
    let mut boot = Mesh::default();
    boot.lathe(&mt(mat::RUBBER, 0.025, 0.025, 0.027), STICK, Vec3::Y, &[[0.070, -0.02], [0.070, -0.008], [0.050, 0.0], [0.026, 0.018], [0.0, 0.020]], 24, false);
    let gimbal = b.add("stick gimbal", G_ENGINE, boot, Anim::hinge(Drive::new(Input::Pitch, 0.20)), STICK, Vec3::X, None);
    let mut m = Mesh::default();
    let black = mt(mat::PAINT, 0.018, 0.018, 0.020);
    m.tube(&black, &[STICK + Vec3::Y * 0.01, STICK + Vec3::Y * 0.135], &|_| 0.0135, 14, false);
    // The egg: widest low down, a seam round it.
    let egg: Vec<[f32; 2]> = [[0.014, 0.0], [0.030, 0.010], [0.041, 0.030], [0.046, 0.055], [0.045, 0.075], [0.039, 0.098], [0.028, 0.116], [0.018, 0.126]].to_vec();
    m.lathe(&black, STICK + Vec3::Y * 0.135, Vec3::Y, &egg, 28, true);
    m.lathe(&mt(mat::STEEL, 0.30, 0.30, 0.31), STICK + Vec3::Y * 0.190, Vec3::Y, &[[0.0458, 0.0], [0.0462, 0.002], [0.0462, 0.005], [0.0458, 0.007]], 28, false);
    // The neck and the collar's flange.
    m.tube(&black, &[STICK + Vec3::Y * 0.255, STICK + Vec3::Y * 0.292], &|_| 0.0165, 14, false);
    m.lathe(&black, STICK + Vec3::Y * 0.288, Vec3::Y, &[[0.017, 0.0], [0.031, 0.002], [0.033, 0.007], [0.029, 0.011], [0.017, 0.013]], 24, true);
    // The grip: a loft up and over to the left.
    let s0 = GRIP0;
    let spine = hp::catmull(&[s0, s0 + Vec3::new(0.0, 0.050, -0.001), s0 + Vec3::new(-0.004, 0.095, -0.006), s0 + Vec3::new(-0.014, 0.128, -0.013), s0 + Vec3::new(-0.024, 0.140, -0.017)], 6);
    loft(&mut m, &GRIP, &spine, &|t| {
        let swell = (t * std::f32::consts::PI).sin();
        (0.0150 + 0.0035 * swell + 0.004 * t, 0.0175 + 0.0060 * swell + 0.003 * t)
    });
    // The head: broad across, flat-topped, leaning back toward the pilot.
    let hc = s0 + Vec3::new(-0.010, 0.150, -0.016);
    let hrot = Quat::from_rotation_z(0.08) * Quat::from_rotation_x(-0.28);
    m.rbox(&GRIP, hc, Vec3::new(0.040, 0.014, 0.024), 0.011, hrot);
    m.rbox(&GRIP_TOP, hc + hrot * Vec3::new(0.0, 0.010, 0.0), Vec3::new(0.035, 0.005, 0.020), 0.005, hrot);
    let up = hrot * Vec3::Y;
    let top = |x: f32, z: f32| hc + hrot * Vec3::new(x, 0.0145, z);
    // Interphone: a raised pad with ribs across it.
    let ip = top(-0.024, 0.002);
    m.rbox(&BTN_GREY, ip + up * 0.002, Vec3::new(0.008, 0.002, 0.012), 0.0015, hrot);
    for k in 0..6 {
        m.rbox(&mt(mat::STEEL, 0.42, 0.42, 0.43), ip + up * 0.0042 + hrot * Vec3::new(0.0, 0.0, -0.010 + k as f32 * 0.004), Vec3::new(0.0068, 0.0007, 0.0009), 0.0004, hrot);
    }
    // Trim: a four-way hat with stepped rings, on a dark boss.
    let tr = top(0.004, -0.002);
    m.lathe(&BTN_GREY, tr, up, &[[0.0125, 0.0], [0.0125, 0.0015], [0.0112, 0.0020], [0.0108, 0.0034], [0.0086, 0.0038], [0.0082, 0.0052], [0.0058, 0.0056], [0.0054, 0.0068], [0.0030, 0.0072], [0.0, 0.0080]], 24, false);
    // CSC / NWS: a pale round button on the right.
    let nw = top(0.028, 0.004);
    m.lathe(&BLK, nw, up, &[[0.0062, 0.0], [0.0062, 0.002], [0.0, 0.002]], 12, false);
    m.lathe(&WHITE_CAP, nw + up * 0.002, up, &[[0.0045, 0.0], [0.0045, 0.0045], [0.0038, 0.0058], [0.0, 0.006]], 12, true);
    // The trigger at the front, under the head, in its guard.
    let tg = s0 + Vec3::new(-0.006, 0.112, -0.030);
    m.tube(&BLK, &hp::catmull(&[tg + Vec3::new(0.0, 0.016, 0.008), tg + Vec3::new(0.0, 0.006, -0.008), tg + Vec3::new(0.0, -0.012, -0.004)], 5), &|_| 0.0042, 8, true);
    m.tube(&GRIP, &hp::catmull(&[tg + Vec3::new(0.0, 0.026, 0.010), tg + Vec3::new(0.0, 0.020, -0.024), tg + Vec3::new(0.0, -0.022, -0.018), tg + Vec3::new(0.0, -0.030, 0.006)], 5), &|_| 0.0026, 6, true);
    // Finger grooves on the grip's front, under the trigger.
    for k in 0..3 {
        let p = s0 + Vec3::new(0.0, 0.030 + k as f32 * 0.020, -0.021 - 0.002 * k as f32);
        m.tube(&GRIP_TOP, &[p - Vec3::X * 0.012, p + Vec3::X * 0.012], &|_| 0.0018, 6, true);
    }
    let piece = b.add("stick", G_ENGINE, m, Anim::hinge(Drive::new(Input::Roll, -0.22)), STICK, Vec3::Z, Some(gimbal));
    // The trim button's target: nose up and down on the wheel.
    b.pieces[piece].hotspot = Some(Hotspot::wheel(tr + up * 0.004 - STICK, 0.011, "trim_up", "trim_down"));
}

/// The two throttles: levers along the drum's top, each with a horizontal
/// brushed grip pointing inboard (the left one's outboard of the right one's,
/// so that one hand works both), a finger lift on top and, on the right
/// grip's end, the microphone button.
fn throttles(b: &mut Builder) {
    for (k, &x) in LEVER_X.iter().enumerate() {
        let piv = Vec3::new(x, QY, ZQ);
        let mut t = Mesh::default();
        let top = piv + Vec3::Y * (QR + 0.046);
        t.rbox(&mt(mat::STEEL, 0.28, 0.28, 0.29), piv + Vec3::Y * (QR - 0.01), Vec3::new(0.0035, 0.060, 0.008), 0.002, Quat::IDENTITY);
        t.rbox(&mt(mat::STEEL, 0.28, 0.28, 0.29), top - Vec3::Y * 0.012, Vec3::new(0.006, 0.012, 0.010), 0.003, Quat::IDENTITY);
        let (x0, x1) = if k == 0 { (x - 0.016, x + 0.020) } else { (x - 0.016, x + 0.034) };
        let gy = top.y + 0.004;
        let gz = ZQ - 0.004;
        t.lathe(&THR_ALU, Vec3::new(x0, gy, gz), Vec3::X, &[[0.0, 0.0], [0.0150, 0.0], [0.0165, 0.003], [0.0168, x1 - x0 - 0.004], [0.0150, x1 - x0], [0.0, x1 - x0]], 22, true);
        // a flat on the grip's top, worn bright, and the finger lift ahead of it
        t.rbox(&mt(mat::ALU, 0.50, 0.51, 0.52), Vec3::new((x0 + x1) * 0.5, gy + 0.0158, gz + 0.004), Vec3::new((x1 - x0) * 0.40, 0.0012, 0.006), 0.001, Quat::IDENTITY);
        t.rbox(&mt(mat::STEEL, 0.22, 0.22, 0.23), Vec3::new(x0 + 0.010, gy + 0.008, gz - 0.017), Vec3::new(0.006, 0.006, 0.0025), 0.0015, Quat::from_rotation_x(0.4));
        if k == 0 {
            t.disc(&BLK, Vec3::new(x0 - 0.0002, gy, gz), -Vec3::X, Vec3::Y, 0.012, 16);
        } else {
            // the microphone button in the inboard end, in a black cup
            t.lathe(&BLK, Vec3::new(x1, gy, gz), Vec3::X, &[[0.0130, 0.0], [0.0130, 0.0015], [0.0085, 0.0018], [0.0, 0.0018]], 18, false);
            t.lathe(&mt(mat::RUBBER, 0.03, 0.03, 0.032), Vec3::new(x1 + 0.0018, gy, gz), Vec3::X, &[[0.0072, 0.0], [0.0072, 0.0030], [0.0055, 0.0042], [0.0, 0.0045]], 14, true);
        }
        let anim = Anim::hinge(Drive::new(Input::Throttle, THR_MIL - THR_IDLE).offset(THR_IDLE));
        let piece = b.add("throttle", G_ENGINE, t, anim, piv, Vec3::X, None);
        b.pieces[piece].hotspot = Some(Hotspot::wheel(Vec3::new((x0 + x1) * 0.5 - x, gy - piv.y, gz - piv.z), 0.020, "throttle_up", "throttle_down"));
    }
}

/// The rudder pedals: hinged at the top of their arms under the panel, each
/// a ribbed plate whose upper half is the toe brake.
fn pedals(b: &mut Builder) {
    for s in [-1.0f32, 1.0] {
        let mut p = Mesh::default();
        let pv = Vec3::new(s * 0.125, 0.27, -15.41);
        let pc = Vec3::new(s * 0.125, 0.105, -15.35);
        p.tube(&GREY_DK, &[pv, pv + Vec3::new(0.0, -0.06, 0.012), pc + Vec3::new(0.0, 0.02, 0.004)], &|_| 0.010, 10, true);
        let tilt = Quat::from_rotation_x(-0.42);
        p.rbox(&GREY_DK, pc + Vec3::new(0.0, 0.0, 0.010), Vec3::new(0.052, 0.080, 0.008), 0.006, tilt);
        // The tread: ribs across the plate, the toe brake's lower edge, the heel guard.
        for k in 0..9 {
            let y = -0.062 + k as f32 * 0.0155;
            p.rbox(&mt(mat::RUBBER, 0.03, 0.03, 0.032), pc + tilt * Vec3::new(0.0, y, 0.0205), Vec3::new(0.044, 0.0035, 0.0025), 0.0015, tilt);
        }
        p.rbox(&mt(mat::STEEL, 0.30, 0.30, 0.31), pc + tilt * Vec3::new(0.0, 0.012, 0.019), Vec3::new(0.050, 0.0018, 0.003), 0.001, tilt);
        p.rbox(&GREY_DK, pc + tilt * Vec3::new(0.0, -0.084, 0.024), Vec3::new(0.054, 0.006, 0.016), 0.004, tilt);
        for (du, dv) in [(-0.040f32, 0.070f32), (0.040, 0.070), (-0.040, -0.072), (0.040, -0.072)] {
            p.screw(&SCREW_BLACK, pc + tilt * Vec3::new(du, dv, 0.0185), tilt * Vec3::Z, 0.0022, du + dv);
        }
        let piece = b.add("rudder pedal", G_ENGINE, p, Anim::hinge2(Drive::new(Input::Yaw, s * 0.16), Drive::new(Input::Brake(s), 0.14)), pv, Vec3::X, None);
        let pad = pc + tilt * Vec3::new(0.0, -0.035, 0.023);
        b.pieces[piece].hotspot = Some(Hotspot::hold(pad - pv, 0.036, if s < 0.0 { "brake_left" } else { "brake_right" }));
    }
    let mut pb = Mesh::default();
    pb.tube(&GREY_DK, &[Vec3::new(-0.20, 0.27, -15.41), Vec3::new(0.20, 0.27, -15.41)], &|_| 0.014, 12, true);
    pb.rbox(&GREY_DK, Vec3::new(0.0, 0.29, -15.50), Vec3::new(0.22, 0.04, 0.10), 0.01, Quat::IDENTITY);
    b.fixed("pedal box", G_ENGINE, pb);
}
