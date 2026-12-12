// The A350's flight deck (aircraft/a350/deck.rs): what its six display units,
// the standby flight display, the FCU, EFIS and RMP windows show, and its
// Airbus pushbutton legends; and the A320neo's (aircraft/a320), drawn from the
// same parts (`a320()`). Appended to plane.wgsl after deck747.wgsl,
// pit18.wgsl and deck650.wgsl, whose text and drawing helpers (str_at,
// num_at, aa_fill, aa_line, sd_box, seg_line, put, rot2, rad, wrapa, sd_poly)
// it uses; the strings are b747::deck::STRINGS (S_* constants).
//
// What each shows (the layouts and colours follow docs/a350-cockpit.md
// section 7, checked against: N. Sarter, FAA, "Information Management on the
// Flight Deck of Highly Automated Aircraft" (2024) pp. 42-53, the A350 PFD,
// ND / VD and ECAM figures, https://rosap.ntl.bts.gov/view/dot/77507/dot_77507_DS1.pdf;
// Aerofly FS's A350 tutorials' display screenshots (a certified-sim
// replica's look, simulator documentation used for proportions only),
// https://www.aerofly.com/aircraft-tutorials/a350_flightdeck/; photographs
// P1 and P2 of docs/a350-cockpit.md; the Airbus FBW colour convention:
// green active / normal, cyan armed / selected, magenta managed and LS,
// amber caution, red warning, white labels, yellow references):
// - PFD (pfd350, the outboard half of each inner DU): the FMA's five
//   columns (A/THR: SPEED, MAN TOGA framed; vertical: ALT, ALT*, V/S +nnnn,
//   G/S, armed ALT / G/S cyan; lateral: HDG, LOC armed / active; approach
//   capability LAND3 SINGLE in APPR; AP1, 1FD2, A/THR), SRS and RWY on the
//   take-off roll at TOGA. The attitude sphere (straight sides, round top
//   and bottom) with the pitch scale, the roll scale (10, 20, 30, 45, green
//   67 degree bank limits), the fixed reference and roll index, the
//   sideslip index; the green FD bars (the autopilot's pitch and bank
//   commands, while its modes are engaged); the aircraft symbol; the radio
//   altitude below 2,500 ft; the LS scales with magenta deviation diamonds
//   while an ILS is received (the LS pushbutton is decorative). The speed
//   tape: VMAX barber pole (VMO, MMO, VFE, VLE 250 kt), in flight VLS
//   (amber), alpha-prot (amber / black), alpha-max (red), the 10 s trend
//   arrow, the selected speed (cyan; never magenta: no FMS), green dot / S
//   / F, the next VFE (amber '=' below 15,000 ft), Mach past 0.50. The
//   altitude tape: hundreds every 500 ft, the ground's red ribbon, the
//   yellow-framed readout with its rolling twenties, the selected altitude
//   (cyan), STD (framed yellow) or QNH. The V/S scale (1, 2, 6) and needle,
//   the value in hundreds. The heading tape, the lubber line, selected
//   heading (cyan), track diamond (green), ILS course (magenta). Bottom
//   left the ILS's frequency and DME. The lower band: the slats and flaps
//   (S and F tracks, green triangles, the configuration 1, 1+F, 2, 3, FULL
//   green, cyan in transit); on the ground PITCH TRIM and RUD TRIM, in
//   flight the urgent memos (L/G not down, stall, speed brake).
// - ND (nd350, the inboard half): ARC mode at 20 NM (the EFIS mode and range
//   knobs are decorative): the compass arc, lubber line, track diamond,
//   selected heading, dashed range rings with their distances, the four
//   nearest VORs (magenta, as VORD shows them), the VOR1 pointer and
//   VOR1's frequency and DME, GS / TAS and the wind (from / kt, arrow). The VD
//   (vd350) along the bottom: the distance and altitude scales, the
//   aircraft, its flight path (from the flight path angle), the selected
//   altitude, the ground.
// - ECAM (ecam350): the ED (the thrust limit TOGA / CLB and its %; each
//   engine's THR dial in % of TOGA thrust with the limit and lever marks,
//   EGT arc with no scale, N1 as a number); the SD with the page the flight
//   phase calls for (game/scene.rs `a350_globals`: DOOR cold, ENG starting and
//   at take-off power and climbing with slats out, WHEEL taxiing and gear
//   down, F/CTL with the stick moved on the ground, CRUISE clean; the ECP
//   keys are decorative); the permanent data (TAT, SAT, ISA; FLT time and
//   UTC; GW, GWCG, FOB); the mailbox frame and the WD's warnings, cautions
//   and memos from the simulated state.
// - MFD (mfd350, lower centre DU): each half an FMS page frame (tabs, the
//   POSITION page with live GS, IAS, FOB and time). Representative.
// - OIS (ois350, outer DUs): an airport chart page frame, made up.
// - SFD (sfd350): standby attitude, speed and altitude, baro.
// - FCU windows: SPD (or dashes and the managed dot), HDG (dashes and the
//   dot once LOC has the localizer), ALT, V/S (+nnnn, or dashes); the EFIS
//   baro windows; the RMPs (representative frequencies); the FCU mode lights.
//
// Simulated: attitude, air data, the autopilot's modes and targets, the FD
// commands, the speed bands (from the flight model's 1 g stall speed in the
// present configuration and weight, at 1 g: the real ones come from the
// angle of attack and rise in a turn; VLS 1.23 VS1g, alpha-prot and
// alpha-max a350::LAW's 1.12 and 1.04 VS1g), the configuration, the speed
// trend, ILS deviations and DME, wind, track and flight path angle, N1,
// EGT (game/scene.rs estimate), THR (the flight model's thrust over its TOGA
// thrust here), fuel flow and quantity, weight and CG, the gear, brakes
// and park brake, door 1L, the cabin altitude (scheduled), flight time.
// Nominal or estimated (not simulated): N2 and N3 (from N1), oil pressure
// and temperature (from N3), the brakes' temperatures (ambient), the rudder
// trim (0.0), the CLB thrust limit (89 %), green dot (1.42 VS1g clean), S
// (1.22 VS1g clean) and F (1.20 VS1g in 1+F), ISA deviation 0 (the sim's
// air is ISA), the other doors (shut), the VD's terrain (flat, from the
// radio altimeter), the slats' travel by configuration (the sim has one).
// Not shown: managed (magenta) targets, the route and waypoints (no FMS),
// terrain, weather and traffic, ROSE and PLAN modes, the other SD pages
// (APU, BLEED, COND, CAB PRESS, ELEC, FUEL, HYD, C/B, VIDEO, STATUS),
// procedures and limitations, V1 / VR, the FPV and FPD (TRK / FPA is
// decorative), BTV / autobrake on the FMA.
//
// Globals each reads:
// - O.params (game/scene.rs `instruments`; the A350's attitude and heading come
//   from its IRS once powered): [0] IAS kt, altitude ft, V/S fpm, heading;
//   [1] pitch, bank, turn, slip; [2] N1 (fraction), EGT C, fuel flow kg/h an
//   engine, fuel kg; [3] Mach, GS kt, radio altitude ft, TAT C; [4] throttle,
//   local time s, gear 0..1, flaps deg; [5] lights (w: landing lights on).
// - G.cockpit (game/scene.rs `cockpit_globals`, common.wgsl): [0].x the baro
//   setting (inHg x 100); [2].z the bus powered; [4..7] the nearest VORs
//   (east, north in 10 NM, z 1 if any); [8] autopilot mode bits (1 AP, 2
//   A/THR, lateral 4 HDG / 8 NAV / 16 APPR, vertical 32 ALT / 64 V/S / 128
//   G/S, 256 NAV captured, 512 G/S captured, 1024 ALT capturing), the
//   selected heading, altitude ft, speed kt; [9] the V/S target fpm, trim
//   deg, speed brake lever, spoilers; [10] reversers, flags (1 running, 2
//   starter, 4 fuel on, 8 powered, 16 on the ground, 32 park brake), toe
//   brakes, AOA / stall AOA; [11] battery volts, amps, cabin altitude,
//   speed trend kt / 6 s. The A350's own (game/scene.rs `a350_globals`): [12]
//   VLS, V alpha-prot, V alpha-max, VMAX (kt); [13] the characteristic
//   speed (kt) and which (1 green dot, 2 S, 3 F), the next VFE, the flight
//   path angle (deg); [14] the FD's pitch and bank commands less the
//   present (deg), FD bars on, TAS; [15] the wind (from, deg true; kt),
//   NAV 1's DME (NM, -1 none), the flight time (s, -1 not flown); [16] UTC
//   (s), THR (%), the thrust limit (%), its mode (1 TOGA, 2 CLB); [17] the
//   SD page (0 DOOR, 1 ENG, 2 WHEEL, 3 F/CTL, 4 CRUISE), the configuration
//   (0, 1, 1+F, 2, 3, FULL as 0-5; +10 while the surfaces run), slats,
//   flaps (0..1); [18] GW kg, CG % MAC, fuel used kg, door 1L 0..1; [19]
//   the surfaces (stick pitch, roll, pedals -1..1), the track (deg true);
//   [20] the ILS course (deg, -1 a VOR), NAV 1's frequency (MHz, 0 by
//   name), NAV 1 tuned, the ND range (NM); [21] the lever's THR (%), N2,
//   N3 (%).
// - G.nav: NAV 1 (deviation, glide slope, OBS, flags).
//
// Draw text only with txt350 / num350 (they note the text under the pixel
// and display350 draws it once, see T350): every direct str_at / num_at is
// inlined whole into the aircraft shader, whose cold driver compile already
// takes long. `cargo test --release inlined_size -- --ignored --nocapture`
// (a350/deck.rs) reports how big each function gets once inlined.
//
// Simplified: both engines show the same (the sim has one engine state);
// text is upper case only.

const AB_W = vec3f(0.94, 0.95, 0.96);
const AB_G = vec3f(0.20, 1.0, 0.30);
const AB_C = vec3f(0.20, 0.85, 1.0);
const AB_M = vec3f(1.0, 0.30, 1.0);
const AB_A = vec3f(1.0, 0.62, 0.05);
const AB_R = vec3f(1.0, 0.10, 0.06);
const AB_Y = vec3f(1.0, 0.95, 0.10);
const AB_GREY = vec3f(0.45, 0.46, 0.48);
const AB_SKY = vec3f(0.10, 0.45, 0.85);
const AB_GND = vec3f(0.48, 0.28, 0.10);
const AB_TAPE = vec3f(0.22, 0.23, 0.25);
// (Their limits come with the speed bands: game/scene.rs `a350_globals`.)
// The A320 (kind 13) shows the same pages cropped to its square units: see
// `display350`, `ewd320` and `mcdu320`.
fn a320() -> bool { return kind() == 13u; }

fn ap350() -> u32 { return u32(G.cockpit[8].x + 0.5); }
fn fl350() -> u32 { return u32(G.cockpit[10].y + 0.5); }
fn tri350(p: vec2f, a: vec2f, b: vec2f, c: vec2f) -> f32 { return sd_poly(p, array<vec2f, 5>(a, b, c, a, a), 3); }
// Text on the displays. The driver inlines every call, and str_at / num_at
// are big: a hundred of them made the aircraft shader take many minutes to
// compile. So txt350 / num350 only note the text whose box the pixel is in
// (T350), and display350 draws that one at the end: one str_at and one
// num_at in all. (Boxes should not overlap: the last one noted wins.)
// They keep the shape of a drawing call: c comes back unchanged.
struct Tx350 { p: vec2f, at: vec2f, h: f32, aa: f32, align: f32, col: vec3f, s: u32, v: f32, dec: u32, pad: u32, num: bool, on: bool };
var<private> T350: Tx350;
// Is p in the box of n glyphs of height h at `at` (str_at's alignment)?
fn in_text350(p: vec2f, at: vec2f, h: f32, n: f32, align: f32) -> bool {
  let s = h * 0.5;
  let w = (n * 1.45 - 0.45) * s;
  let left = at.x - w * 0.5 * (1.0 + align);
  return p.x > left - 0.6 * s && p.x < left + w + 0.6 * s && abs(p.y - at.y) < h * 0.95;
}
fn txt350(c: vec3f, p: vec2f, at: vec2f, s: u32, h: f32, aa: f32, col: vec3f, align: f32) -> vec3f {
  if (s > 0u && in_text350(p, at, h, f32(str_len(s)), align)) { T350 = Tx350(p, at, h, aa, align, col, s, 0.0, 0u, 0u, false, true); }
  return c;
}
fn num350(c: vec3f, p: vec2f, at: vec2f, v: f32, dec: u32, pad: u32, h: f32, aa: f32, col: vec3f, align: f32) -> vec3f {
  let digits = max(max(f32(pad), f32(dec) + 1.0), floor(log2(max(abs(v) * pow(10.0, f32(dec)), 1.0)) * 0.30103 + 1e-4) + 1.0);
  let n = digits + select(0.0, 1.0, dec > 0u) + select(0.0, 1.0, v < 0.0);
  if (in_text350(p, at, h, n, align)) { T350 = Tx350(p, at, h, aa, align, col, 0u, v, dec, pad, true, true); }
  return c;
}
// The text noted for this pixel, drawn over c.
fn text350(c: vec3f) -> vec3f {
  if (!T350.on) { return c; }
  let t = T350;
  var a = 0.0;
  if (t.num) { a = num_at(t.p, t.at, t.v, t.dec, t.pad, t.h, t.aa, t.align); }
  else { a = str_at(t.p, t.at, t.s, t.h, t.aa, t.align); }
  return put(c, t.col, a);
}
fn on_ground350() -> bool { return (fl350() & 16u) != 0u; }
fn powered350() -> bool { return G.cockpit[2].z > 0.5; }

// ---------------------------------------------------------------- warnings

// The master lights and the WD's top lines: (warning, caution) 0 or 1.
// Warning: the gear not down near the ground with the flaps out (L/G GEAR
// NOT DOWN), a stall. Caution: the speed brake out with thrust set, the
// engines out in flight, low fuel. (Simplified: no FWS logic past these.)
fn gear_warn350() -> bool { return !on_ground350() && O.params[4].z < 0.5 && O.params[3].z < 750.0 && O.params[4].w > 12.0; }
fn stall350() -> bool { return !on_ground350() && G.cockpit[10].w > 1.0; }
fn sbrk_caut350() -> bool { return G.cockpit[9].z > 0.05 && O.params[4].x > 0.6; }
fn eng_caut350() -> bool { return !on_ground350() && (fl350() & 1u) == 0u; }
fn fuel_caut350() -> bool { return O.params[2].w < select(4000.0, 1500.0, a320()); }
fn master350() -> vec2f {
  if (!powered350()) { return vec2f(0.0); }
  let w = gear_warn350() || stall350();
  let c = sbrk_caut350() || eng_caut350() || fuel_caut350();
  return vec2f(select(0.0, 1.0, w), select(0.0, 1.0, c));
}

// ---------------------------------------------------------------- legends (styles 11-15 on the A350)

// deck.rs `cap`: 11 a printed cap legend (unlit); 12 / 13 MASTER WARN (red) and
// MASTER CAUT (amber), lit from master350; 14 lit white while powered (a
// released pushbutton's OFF); 15 the overhead's mimic lines, green while
// powered (string 0: the whole quad).
fn legend350(style: u32, s: u32, uv: vec2f, asp: f32, px: f32) -> Legend {
  var r = Legend(vec3f(0.0), 0.0, vec3f(0.0), vec3f(0.0));
  let aa = max(px, 0.002);
  var a = 0.0;
  if (s > 0u) {
    let n = f32(str_len(s));
    let hh = min(0.95, asp * 1.8 / max((n * 1.45 - 0.45) * 0.5, 0.5));
    a = str_at(uv, vec2f(0.0), s, hh, aa, 0.0);
  } else if (style == 15u) {
    a = 1.0;
  }
  let pw = powered350();
  switch style {
    case 11u: {
      r.col = vec3f(0.55, 0.56, 0.56);
      r.a = a * 0.85;
      r.glow = r.col * a * 0.6;
    }
    case 12u, 13u: {
      let m = master350();
      let on = select(m.y, m.x, style == 12u) > 0.5;
      let lit = select(AB_A, vec3f(1.0, 0.07, 0.04), style == 12u);
      let dim = select(vec3f(0.24, 0.15, 0.04), vec3f(0.24, 0.05, 0.04), style == 12u);
      if (on) { r.col = lit; r.a = a; r.lit = lit * a; } else { r.col = dim; r.a = a * 0.9; r.glow = dim * a * 0.4; }
    }
    case 14u: {
      if (pw) { r.col = vec3f(0.95); r.a = a; r.lit = vec3f(0.9) * a; } else { r.col = vec3f(0.30); r.a = a * 0.6; }
    }
    default: {
      // The mimic lines: printed dull green-grey, lit green while powered.
      if (pw) { r.col = vec3f(0.30, 1.0, 0.40); r.a = a; r.lit = vec3f(0.12, 0.60, 0.18) * a; } else { r.col = vec3f(0.16, 0.24, 0.18); r.a = a * 0.8; }
    }
  }
  return r;
}

// ---------------------------------------------------------------- PFD

// One half-DU: p is x -0.75..0.75, y -1..1 (square units). Laid out as the
// A350's PFD (FAA report p. 43-45; the Aerofly FS A350 tutorial's PFD
// screenshots for proportions): the FMA across the top, the attitude
// sphere (straight sides, round top and bottom) with the speed tape left of
// it and the altitude tape and V/S scale right of it, the heading tape under
// it, and the lower band (slats / flaps left, trims or memos right).
const PFD_AC = vec2f(-0.03, 0.20);
// attitude: square units a degree of pitch; the tapes' half height
const PFD_K = 0.024;
const PFD_TH = 0.38;
const PFD_SX = -0.50;
const PFD_AX = 0.43;
const PFD_VX = 0.60;
const PFD_HY = -0.31;

// A diamond's distance (roughly) from c, half width w, half height h.
fn dia350(p: vec2f, c: vec2f, w: f32, h: f32) -> f32 { let q = abs(p - c); return (q.x / w + q.y / h - 1.0) * min(w, h) * 0.7; }
// A triangle pointing at `tip` from `dir` (a unit vector from the tip back), half base b, length l.
fn arrow350(p: vec2f, tip: vec2f, dir: vec2f, b: f32, l: f32) -> f32 {
  let n = vec2f(-dir.y, dir.x);
  return tri350(p, tip, tip + dir * l + n * b, tip + dir * l - n * b);
}
// One NAV deviation scale's two dots a side and the magenta index, along axis ax (unit).
fn dev350(c0: vec3f, p: vec2f, o: vec2f, ax: vec2f, v: f32, aa: f32) -> vec3f {
  var c = c0;
  for (var i = -2; i <= 2; i++) {
    if (i == 0) { continue; }
    c = put(c, AB_W, aa_line(length(p - o - ax * f32(i) * 0.065) - 0.009, 0.0025, aa));
  }
  let m = o + ax * clamp(v, -1.1, 1.1) * 0.13;
  let q = vec2f(dot(p - m, ax), dot(p - m, vec2f(-ax.y, ax.x)));
  c = put(c, AB_M, aa_line(dia350(q, vec2f(0.0), 0.022, 0.014), 0.003, aa));
  return c;
}

// The attitude sphere, the roll scale, FD bars, the aircraft symbol, RA, LS scales.
fn att350(c0: vec3f, p: vec2f, aa: f32) -> vec3f {
  var c = c0;
  let P1 = O.params[1];
  let pitch = P1.x;
  let bank = P1.y;
  let d = p - PFD_AC;
  let win = max(length(d) - 0.40, abs(d.x) - 0.30);
  if (win < 0.0) {
    let q = rot2(d, rad(bank));
    let hy = -pitch * PFD_K;
    c = select(AB_GND, AB_SKY, q.y > hy);
    c = put(c, AB_W, aa_line(q.y - hy, 0.0035, aa));
    // The pitch scale every 2.5 degrees, numbered every 10 either side.
    let rel = q.y / PFD_K + pitch;
    let st = round(rel / 2.5) * 2.5;
    let m10 = abs(st % 10.0) < 0.01;
    let m5 = abs(st % 5.0) < 0.01;
    let hw = select(select(0.022, 0.045, m5), 0.10, m10);
    if (abs(st) > 0.1 && abs(st) < 85.0 && abs(q.y) < 0.27) {
      c = put(c, AB_W, aa_line((rel - st) * PFD_K, 0.003, aa) * step(abs(q.x), hw));
    }
    let s10 = round(rel / 10.0) * 10.0;
    if (abs(s10) > 0.1 && abs(s10) < 85.0 && abs(q.y) < 0.27) {
      let y = (s10 - pitch) * PFD_K;
      c = num350(c, q, vec2f(select(0.14, -0.14, q.x < 0.0), y), abs(s10), 0u, 1u, 0.034, aa, AB_W, 0.0);
    }
  }
  // The roll scale (10, 20, 30, 45; green bank limits at 67), the fixed
  // reference above it, the roll index and the sideslip index under it.
  let rl = length(d);
  if (d.y > 0.0 && rl > 0.40 && rl < 0.47) {
    let ang = abs(degrees(atan2(d.x, d.y)));
    let marks = array<f32, 4>(10.0, 20.0, 30.0, 45.0);
    for (var i = 0; i < 4; i++) {
      let len = select(0.025, 0.045, i == 2);
      let dd = abs(ang - marks[i]) * 0.017453 * rl;
      c = put(c, AB_W, (1.0 - smoothstep(0.003, 0.003 + aa, dd)) * step(rl, 0.405 + len));
    }
    let dg = abs(abs(ang - 67.0) * 0.017453 * rl - 0.008);
    c = put(c, AB_G, (1.0 - smoothstep(0.0025, 0.0025 + aa, dg)) * step(rl, 0.43));
  }
  c = put(c, AB_Y, aa_line(tri350(d, vec2f(-0.024, 0.445), vec2f(0.024, 0.445), vec2f(0.0, 0.405)), 0.003, aa));
  let rq = rot2(d, rad(bank));
  c = put(c, AB_Y, aa_line(tri350(rq, vec2f(-0.024, 0.360), vec2f(0.024, 0.360), vec2f(0.0, 0.396)), 0.003, aa));
  let slip = clamp(P1.w, -1.0, 1.0) * 0.04;
  c = put(c, AB_Y, aa_line(sd_box(rq, vec2f(slip, 0.346), vec2f(0.026, 0.006)), 0.003, aa));
  // The flight director bars (green): what the autopilot's modes ask for.
  let C14 = G.cockpit[14];
  if (C14.z > 0.5 && !on_ground350()) {
    let fy = clamp(C14.x * PFD_K, -0.22, 0.22);
    let fx = clamp(C14.y * 0.008, -0.22, 0.22);
    c = put(c, AB_G, seg_line(p, PFD_AC + vec2f(-0.17, fy), PFD_AC + vec2f(0.17, fy), 0.005, aa));
    c = put(c, AB_G, seg_line(p, PFD_AC + vec2f(fx, -0.17), PFD_AC + vec2f(fx, 0.17), 0.005, aa));
  }
  // The fixed aircraft symbol: yellow wings outlined in black, the square in the middle.
  let wx = abs(d.x);
  let wing = min(sd_box(vec2f(wx, d.y), vec2f(0.17, 0.0), vec2f(0.065, 0.008)), sd_box(vec2f(wx, d.y), vec2f(0.113, -0.022), vec2f(0.008, 0.022)));
  c = put(c, vec3f(0.0), aa_fill(wing - 0.004, aa));
  c = put(c, AB_Y, aa_fill(wing, aa));
  c = put(c, vec3f(0.0), aa_fill(sd_box(d, vec2f(0.0), vec2f(0.012)), aa));
  c = put(c, AB_Y, aa_line(sd_box(d, vec2f(0.0), vec2f(0.009)), 0.003, aa));
  // The radio altitude under the sphere (green, below 2,500 ft).
  let ra = O.params[3].z;
  if (ra < 2500.0 && !on_ground350()) {
    c = num350(c, p, PFD_AC + vec2f(0.0, -0.33), select(round(ra / 10.0) * 10.0, round(ra / 5.0) * 5.0, ra < 50.0), 0u, 1u, 0.050, aa, AB_G, 0.0);
  }
  // The LS scales with their magenta deviation indexes, while an ILS is received.
  if (G.cockpit[20].x >= 0.0 && (u32(G.nav.w + 0.5) & 1u) != 0u) {
    if ((u32(G.nav.w + 0.5) & 8u) != 0u) { c = dev350(c, p, PFD_AC + vec2f(0.345, 0.0), vec2f(0.0, 1.0), G.nav.y, aa); }
    c = dev350(c, p, PFD_AC + vec2f(0.0, -0.435), vec2f(1.0, 0.0), G.nav.x, aa);
  }
  return c;
}

// The speed tape: grey, white marks every 10 kt, numbers every 20; on its
// right edge VMAX's red and black barber pole and, in flight, VLS (amber),
// α-prot (amber and black) and α-max (red); the yellow reference line,
// the speed trend arrow, the selected speed (cyan), the characteristic
// speed (green dot, S or F), the next VFE (amber); the Mach number under it.
fn spd350(c0: vec3f, p: vec2f, aa: f32) -> vec3f {
  var c = c0;
  let ias = max(O.params[0].x, 30.0);
  let cy = PFD_AC.y;
  let sc = 0.0075;
  let sx = PFD_SX;
  let C12 = G.cockpit[12];
  let C13 = G.cockpit[13];
  let air = !on_ground350();
  let dy = p.y - cy;
  if (abs(p.x - sx) < 0.075 && abs(dy) < PFD_TH) {
    c = AB_TAPE;
    let sv = ias + dy / sc;
    let t10 = round(sv / 10.0) * 10.0;
    if (t10 >= 30.0) { c = put(c, AB_W, aa_line(p.y - ((t10 - ias) * sc + cy), 0.003, aa) * step(sx + 0.048, p.x)); }
    let t20 = round(sv / 20.0) * 20.0;
    if (t20 >= 40.0) { c = num350(c, p, vec2f(sx + 0.030, (t20 - ias) * sc + cy), t20, 0u, 1u, 0.040, aa, AB_W, 1.0); }
    if (sv < 30.0) { c = AB_TAPE * 0.7; }
    if (p.x > sx + 0.052) {
      let bar = fract(p.y / 0.024) < 0.5;
      if (sv > C12.w) { c = select(vec3f(0.0), AB_R, bar); }
      if (air) {
        if (sv < C12.z) { c = AB_R; }
        else if (sv < C12.y) { c = select(vec3f(0.0), AB_A, bar); }
        else if (sv < C12.x && p.x < sx + 0.062) { c = AB_A; }
      }
    }
  }
  // The speed reference: the yellow line across the tape and its pointer.
  c = put(c, AB_Y, aa_fill(sd_box(p, vec2f(sx + 0.01, cy), vec2f(0.085, 0.004)), aa));
  c = put(c, AB_Y, aa_fill(arrow350(p, vec2f(sx + 0.075, cy), vec2f(1.0, 0.0), 0.016, 0.03), aa));
  // The trend: where the speed will be in 10 s, past 2 kt.
  let tr = clamp(G.cockpit[11].w * 10.0 / 6.0, -48.0, 48.0);
  if (air && abs(tr) > 2.0) {
    let ty = cy + tr * sc;
    let s = sign(tr);
    c = put(c, AB_Y, seg_line(p, vec2f(sx + 0.062, cy), vec2f(sx + 0.062, ty - s * 0.02), 0.003, aa));
    c = put(c, AB_Y, aa_line(arrow350(p, vec2f(sx + 0.062, ty), vec2f(0.0, -s), 0.012, 0.022), 0.0025, aa));
  }
  // The selected speed: a cyan triangle, or its value over or under the tape.
  let spd = G.cockpit[8].w;
  if (spd > 1.0) {
    let yb = (spd - ias) * sc;
    if (abs(yb) < PFD_TH) {
      c = put(c, AB_C, aa_line(arrow350(p, vec2f(sx + 0.078, cy + yb), vec2f(1.0, 0.0), 0.016, 0.03), 0.003, aa));
    } else {
      c = num350(c, p, vec2f(sx, cy + sign(yb) * (PFD_TH + 0.035)), round(spd), 0u, 1u, 0.042, aa, AB_C, 0.0);
    }
  }
  if (air) {
    // Green dot, S or F (C13.y 1, 2, 3).
    let yc = cy + (C13.x - ias) * sc;
    if (C13.y > 0.5 && abs(yc - cy) < PFD_TH) {
      if (C13.y < 1.5) { c = put(c, AB_G, aa_line(length(p - vec2f(sx + 0.092, yc)) - 0.010, 0.003, aa)); }
      else {
        c = put(c, AB_G, seg_line(p, vec2f(sx + 0.075, yc), vec2f(sx + 0.090, yc), 0.003, aa));
        c = txt350(c, p, vec2f(sx + 0.108, yc), select(S_F, S_S, C13.y < 2.5), 0.036, aa, AB_G, 0.0);
      }
    }
    // The next configuration's VFE (amber '='), below 15,000 ft.
    let yf = cy + (C13.z - ias) * sc;
    if (C13.z > 1.0 && O.params[0].y < 15000.0 && abs(yf - cy) < PFD_TH) {
      c = put(c, AB_A, seg_line(p, vec2f(sx + 0.078, yf + 0.006), vec2f(sx + 0.096, yf + 0.006), 0.0028, aa));
      c = put(c, AB_A, seg_line(p, vec2f(sx + 0.078, yf - 0.006), vec2f(sx + 0.096, yf - 0.006), 0.0028, aa));
    }
  }
  // The Mach number under the tape (green, past 0.50).
  let m = O.params[3].x;
  if (m > 0.5) {
    c = put(c, AB_G, aa_fill(length(p - vec2f(sx - 0.043, cy - PFD_TH - 0.067)) - 0.0045, aa));
    c = num350(c, p, vec2f(sx - 0.032, cy - PFD_TH - 0.05), round(m * 1000.0), 0u, 3u, 0.042, aa, AB_G, -1.0);
  }
  return c;
}

// The altitude tape: grey, marks every 100 ft, the hundreds every 500;
// the ground's red ribbon; the yellow-framed green readout with its
// rolling twenties; the selected altitude (cyan); the baro setting under it.
fn alt350(c0: vec3f, p: vec2f, aa: f32) -> vec3f {
  var c = c0;
  let alt = O.params[0].y;
  let cy = PFD_AC.y;
  let ax = PFD_AX;
  let asc = 0.0007;
  let dy = p.y - cy;
  let sel = G.cockpit[8].z;
  if (abs(p.x - ax) < 0.055 && abs(dy) < PFD_TH) {
    c = AB_TAPE;
    let av = alt + dy / asc;
    let t1 = round(av / 100.0) * 100.0;
    // (Airbus: the marks along the tape's right edge, the labels left of
    // them in hundreds of feet, three digits with leading zeros: 005, 010;
    // as the A32NX replica draws them, flybywiresim VerticalTape.tsx.)
    c = put(c, AB_W, aa_line(p.y - ((t1 - alt) * asc + cy), 0.003, aa) * step(ax + 0.039, p.x));
    let t5 = round(av / 500.0) * 500.0;
    c = num350(c, p, vec2f(ax - 0.009, (t5 - alt) * asc + cy), abs(t5) / 100.0, 0u, 3u, 0.040, aa, AB_W, 0.0);
    if (av < alt - O.params[3].z && p.x > ax + 0.035) { c = AB_R; }
    let ys = (sel - alt) * asc;
    if (sel > 1.0 && abs(ys) < PFD_TH) { c = put(c, AB_C, aa_line(sd_box(p, vec2f(ax, cy + ys), vec2f(0.052, 0.028)), 0.004, aa)); }
  }
  if (sel > 1.0 && abs((sel - alt) * asc) >= PFD_TH) {
    c = num350(c, p, vec2f(ax, cy + sign(sel - alt) * (PFD_TH + 0.035)), round(sel / 100.0) * 100.0, 0u, 1u, 0.042, aa, AB_C, 0.0);
  }
  // The readout: the hundreds large, the last two digits on a drum.
  let rb = sd_box(p, vec2f(ax + 0.032, cy), vec2f(0.09, 0.034));
  if (rb < 0.0) { c = vec3f(0.0); T350.on = false; }
  c = put(c, AB_Y, aa_line(rb, 0.004, aa));
  let a = max(alt, 0.0);
  c = num350(c, p, vec2f(ax + 0.057, cy), floor((round(a / 20.0) * 20.0) / 100.0), 0u, 1u, 0.056, aa, AB_G, 1.0);
  c = num350(c, p, vec2f(ax + 0.085, cy), (round(a / 20.0) * 20.0) % 100.0, 0u, 2u, 0.036, aa, AB_G, 0.0);
  // The baro reference under the tape: STD (cyan, framed yellow) or QNH and its value in hPa.
  let qnh = G.cockpit[0].x / 2.9529983;
  let by = cy - PFD_TH - 0.06;
  if (abs(qnh - 1013.0) < 0.6) {
    c = txt350(c, p, vec2f(ax, by), S_STD, 0.044, aa, AB_C, 0.0);
    c = put(c, AB_Y, aa_line(sd_box(p, vec2f(ax, by), vec2f(0.058, 0.035)), 0.003, aa));
  } else {
    c = txt350(c, p, vec2f(ax - 0.06, by), S_QNH, 0.036, aa, AB_W, 0.0);
    c = num350(c, p, vec2f(ax + 0.10, by), round(qnh), 0u, 4u, 0.044, aa, AB_C, 0.0);
  }
  return c;
}

// The V/S scale: dark grey, marked 1, 2 and 6 (thousands of ft/min); the
// green needle from a pivot off to the right; the value in hundreds.
fn vsi350(c0: vec3f, p: vec2f, aa: f32) -> vec3f {
  var c = c0;
  let cy = PFD_AC.y;
  let vx = PFD_VX;
  let vs = O.params[0].z;
  let dy = p.y - cy;
  let half = 0.03 - 0.012 * smoothstep(0.22, 0.36, abs(dy));
  if (abs(p.x - vx) < half && abs(dy) < 0.36) { c = vec3f(0.16, 0.17, 0.18); }
  let ys = array<f32, 5>(0.065, 0.13, 0.185, 0.24, 0.36);
  for (var i = 0; i < 5; i++) {
    let long = i == 1 || i == 3 || i == 4;
    for (var sgn = -1; sgn <= 1; sgn += 2) {
      let y = cy + f32(sgn) * ys[i];
      c = put(c, AB_W, seg_line(p, vec2f(vx - 0.026, y), vec2f(vx - select(0.016, 0.006, long), y), 0.0025, aa));
    }
  }
  let lab = array<u32, 3>(S_1, S_2, S_6);
  for (var i = 0; i < 3; i++) {
    let y = select(select(0.36, 0.24, i == 1), 0.13, i == 0);
    c = txt350(c, p, vec2f(vx - 0.042, cy + y), lab[i], 0.030, aa, AB_W, 0.0);
    c = txt350(c, p, vec2f(vx - 0.042, cy - y), lab[i], 0.030, aa, AB_W, 0.0);
  }
  let a = abs(vs);
  let f = select(select(0.24 + 0.12 * min(a - 2000.0, 4000.0) / 4000.0, 0.13 + 0.11 * (a - 1000.0) / 1000.0, a < 2000.0), 0.13 * a / 1000.0, a < 1000.0);
  let tip = vec2f(vx - 0.026, cy + sign(vs) * f);
  if (p.x < vx + 0.03) { c = put(c, AB_G, seg_line(p, tip, vec2f(vx + 0.26, cy), 0.0045, aa)); }
  if (a > 200.0) {
    let ny = tip.y + sign(vs) * 0.035;
    let nb = sd_box(p, vec2f(vx + 0.005, ny), vec2f(0.034, 0.022));
    if (nb < 0.0) { T350.on = false; }
    c = put(c, vec3f(0.0), aa_fill(nb, aa));
    c = num350(c, p, vec2f(vx + 0.005, ny), round(a / 100.0), 0u, 2u, 0.032, aa, AB_G, 0.0);
  }
  return c;
}

// The heading tape under the sphere: marks every 5 degrees, the tens of
// degrees every 10; the yellow lubber line, the selected heading (cyan),
// the track (green diamond) and, an ILS received, its course (magenta).
fn hdg350(c0: vec3f, p: vec2f, aa: f32) -> vec3f {
  var c = c0;
  let hdg = O.params[0].w;
  let hk = 0.0125;
  let x0 = PFD_AC.x;
  let dx = p.x - x0;
  if (abs(dx) < 0.30 && abs(p.y - PFD_HY) < 0.045) {
    c = AB_TAPE;
    let hv = hdg + dx / hk;
    let t5 = round(hv / 5.0) * 5.0;
    let ten = abs(t5 % 10.0) < 0.1;
    c = put(c, AB_W, aa_line(dx - (t5 - hdg) * hk, 0.0028, aa) * step(PFD_HY + select(0.030, 0.016, ten), p.y));
    let t10 = round(hv / 10.0) * 10.0;
    let big = abs(t10 % 30.0) < 0.1;
    c = num350(c, p, vec2f(x0 + (t10 - hdg) * hk, PFD_HY - 0.012), ((t10 + 360.0) % 360.0) / 10.0, 0u, 1u, select(0.030, 0.038, big), aa, AB_W, 0.0);
  }
  c = put(c, AB_Y, seg_line(p, vec2f(x0, PFD_HY - 0.04), vec2f(x0, PFD_HY + 0.075), 0.004, aa));
  let sa = wrapa(rad(G.cockpit[8].y - hdg)) * 57.29578 * hk;
  if (abs(sa) < 0.30) {
    c = put(c, AB_C, aa_fill(arrow350(p, vec2f(x0 + sa, PFD_HY + 0.045), vec2f(0.0, 1.0), 0.016, 0.026), aa));
  } else {
    c = num350(c, p, vec2f(x0 + sign(sa) * 0.255, PFD_HY + 0.07), (round(G.cockpit[8].y) + 360.0) % 360.0, 0u, 3u, 0.036, aa, AB_C, 0.0);
  }
  let ta = wrapa(rad(G.cockpit[19].w - hdg)) * 57.29578 * hk;
  if (abs(ta) < 0.29) { c = put(c, AB_G, aa_line(dia350(p, vec2f(x0 + ta, PFD_HY - 0.056), 0.012, 0.016), 0.0028, aa)); }
  let crs = G.cockpit[20].x;
  let ca = wrapa(rad(crs - hdg)) * 57.29578 * hk;
  if (crs >= 0.0 && abs(ca) < 0.29 && (u32(G.nav.w + 0.5) & 1u) != 0u) {
    c = put(c, AB_M, seg_line(p, vec2f(x0 + ca, PFD_HY + 0.005), vec2f(x0 + ca, PFD_HY + 0.06), 0.004, aa));
  }
  return c;
}

// The FMA: five columns (A/THR, vertical, lateral, approach capability,
// AP / FD / A/THR engagement), active modes green, armed cyan, messages white.
fn fma350(c0: vec3f, p: vec2f, aa: f32) -> vec3f {
  var c = c0;
  if (p.y < 0.70) { return c; }
  let bits = ap350();
  let xs = array<f32, 4>(-0.45, -0.12, 0.21, 0.45);
  for (var i = 0; i < 4; i++) { c = put(c, AB_W * 0.75, seg_line(p, vec2f(xs[i], 0.73), vec2f(xs[i], 0.985), 0.0022, aa)); }
  let r1 = 0.93;
  let r2 = 0.855;
  let r3 = 0.78;
  let ap_on = (bits & 1u) != 0u;
  let at_on = (bits & 2u) != 0u;
  let toga = O.params[4].x > 0.97;
  // Column 1: SPEED with the A/THR active; MAN TOGA (framed) with the levers in TOGA.
  if (toga && !at_on) {
    c = txt350(c, p, vec2f(-0.60, r1), S_MAN, 0.040, aa, AB_W, 0.0);
    c = txt350(c, p, vec2f(-0.60, r2), S_TOGA, 0.040, aa, AB_W, 0.0);
    c = put(c, AB_W, aa_line(sd_box(p, vec2f(-0.60, 0.893), vec2f(0.09, 0.07)), 0.0025, aa));
  } else if (at_on) {
    c = txt350(c, p, vec2f(-0.60, r1), S_SPEED, 0.040, aa, AB_G, 0.0);
  }
  // The take-off modes on the runway: SRS, RWY.
  if (toga && on_ground350()) {
    c = txt350(c, p, vec2f(-0.285, r1), S_SRS, 0.040, aa, AB_G, 0.0);
    c = txt350(c, p, vec2f(0.045, r1), S_RWY, 0.040, aa, AB_G, 0.0);
  }
  if (ap_on) {
    // Column 2: the vertical mode (V/S with its target), ALT or G/S armed under it.
    let vert = bits & 224u;
    if (vert == 32u) { c = txt350(c, p, vec2f(-0.285, r1), select(S_ALT, S_ALT_, (bits & 1024u) != 0u), 0.040, aa, AB_G, 0.0); }
    if (vert == 64u) {
      let v = G.cockpit[9].x;
      c = txt350(c, p, vec2f(-0.37, r1), select(S_V_S, S_ALT_, (bits & 1024u) != 0u), 0.040, aa, AB_G, 0.0);
      if ((bits & 1024u) == 0u) {
        c = put(c, AB_G, seg_line(p, vec2f(-0.297, r1), vec2f(-0.273, r1), 0.0035, aa));
        if (v >= 0.0) { c = put(c, AB_G, seg_line(p, vec2f(-0.285, r1 - 0.012), vec2f(-0.285, r1 + 0.012), 0.0035, aa)); }
        c = num350(c, p, vec2f(-0.265, r1), round(abs(v) / 100.0) * 100.0, 0u, 1u, 0.040, aa, AB_G, -1.0);
        c = txt350(c, p, vec2f(-0.285, r2), S_ALT, 0.036, aa, AB_C, 0.0);
      }
    }
    if (vert == 128u) { c = txt350(c, p, vec2f(-0.285, r1), S_G_S, 0.040, aa, AB_G, 0.0); }
    // Column 3: HDG, or LOC (armed until the localizer is captured).
    let lat = bits & 28u;
    let cap = (bits & 256u) != 0u;
    if (lat == 4u || (lat >= 8u && !cap)) { c = txt350(c, p, vec2f(0.045, r1), S_HDG, 0.040, aa, AB_G, 0.0); }
    if (lat >= 8u) { c = txt350(c, p, vec2f(0.045, select(r2, r1, cap)), S_LOC, select(0.036, 0.040, cap), aa, select(AB_C, AB_G, cap), 0.0); }
    if (lat == 16u) {
      if ((bits & 512u) == 0u) { c = txt350(c, p, vec2f(-0.285, r2), S_G_S, 0.036, aa, AB_C, 0.0); }
      // Column 4: the approach capability (one autopilot).
      c = txt350(c, p, vec2f(0.33, r1), S_LAND3, 0.036, aa, AB_W, 0.0);
      c = txt350(c, p, vec2f(0.33, r2), S_SINGLE, 0.036, aa, AB_W, 0.0);
    }
    c = txt350(c, p, vec2f(0.60, r1), S_AP1, 0.036, aa, AB_W, 0.0);
  }
  // Column 5: the FDs (always on) and the A/THR.
  c = txt350(c, p, vec2f(0.60, r2), S_1FD2, 0.036, aa, AB_W, 0.0);
  if (at_on) { c = txt350(c, p, vec2f(0.60, r3), S_A_THR, 0.036, aa, AB_W, 0.0); }
  return c;
}

// The lower band: the slats and flaps (left: the wing, the S and F tracks,
// green triangles where they are, the configuration green, cyan while the
// surfaces run); right, the pitch and rudder trims on the ground, in flight
// the memos the WD has most urgently (L/G not down, stall, speed brake).
fn low350(c0: vec3f, p: vec2f, aa: f32) -> vec3f {
  var c = c0;
  c = put(c, AB_W * 0.75, seg_line(p, vec2f(-0.74, -0.48), vec2f(0.74, -0.48), 0.0022, aa));
  c = put(c, AB_W * 0.75, seg_line(p, vec2f(-0.03, -0.48), vec2f(-0.03, -0.99), 0.0022, aa));
  let C17 = G.cockpit[17];
  let code = u32(C17.y + 0.5);
  let conf = code % 10u;
  let moving = code >= 10u;
  let clean = conf == 0u && C17.z < 0.01 && C17.w < 0.01;
  // The wing section, white.
  let wc = vec2f(-0.39, -0.62);
  let wq = p - wc;
  let wing = max(length(wq * vec2f(1.0, 2.6)) - 0.075, -wq.y - 0.004);
  c = put(c, AB_W * 0.8, aa_line(wing, 0.0025, aa));
  c = put(c, AB_W * 0.8, seg_line(p, wc + vec2f(-0.075, 0.0), wc + vec2f(0.075, 0.0), 0.0025, aa));
  if (!clean) {
    let sa = wc + vec2f(-0.085, -0.008);
    let fa = wc + vec2f(0.085, -0.008);
    let sd = vec2f(-0.17, -0.075);
    let fdir = vec2f(0.22, -0.11);
    // the tracks' stops (S: 1/2, 3, FULL; F: 1+F, 2, 3, FULL)
    let st = array<f32, 3>(0.62, 0.81, 1.0);
    for (var i = 0; i < 3; i++) { c = put(c, AB_W, aa_fill(length(p - sa - sd * st[i]) - 0.006, aa)); }
    var ft = array<f32, 4>(0.41, 0.54, 0.71, 1.0);
    if (a320()) { ft = array<f32, 4>(0.33, 0.52, 0.755, 1.0); }
    for (var i = 0; i < 4; i++) { c = put(c, AB_W, aa_fill(length(p - fa - fdir * ft[i]) - 0.006, aa)); }
    // where they are: the slats run to their notch's stop (the sim has one slat travel)
    let s_t = C17.z * select(select(0.62, 0.81, conf == 4u), 1.0, conf == 5u);
    c = put(c, AB_G, aa_fill(arrow350(p, sa + sd * s_t + vec2f(0.0, 0.004), normalize(vec2f(0.075, -0.17)), 0.014, 0.024), aa));
    c = put(c, AB_G, aa_fill(arrow350(p, fa + fdir * C17.w + vec2f(0.0, 0.004), normalize(vec2f(0.11, 0.22)), 0.014, 0.024), aa));
    c = txt350(c, p, vec2f(-0.66, -0.57), S_S, 0.038, aa, AB_W, 0.0);
    c = txt350(c, p, vec2f(-0.11, -0.57), S_F, 0.038, aa, AB_W, 0.0);
    let names = array<u32, 6>(S_0, S_1, S_1_F, S_2, S_3, S_FULL);
    c = txt350(c, p, vec2f(-0.39, -0.80), names[min(conf, 5u)], 0.046, aa, select(AB_G, AB_C, moving), 0.0);
  }
  if (on_ground350()) {
    let t = G.cockpit[9].y;
    c = txt350(c, p, vec2f(0.35, -0.58), S_PITCH_TRIM, 0.034, aa, AB_W, 0.0);
    c = num350(c, p, vec2f(0.37, -0.66), abs(t), 1u, 1u, 0.042, aa, AB_G, 1.0);
    c = txt350(c, p, vec2f(0.43, -0.66), select(S_DN, S_UP, t >= 0.0), 0.036, aa, AB_G, -1.0);
    c = txt350(c, p, vec2f(0.35, -0.78), S_RUD_TRIM, 0.034, aa, AB_W, 0.0);
    c = num350(c, p, vec2f(0.37, -0.86), 0.0, 1u, 1u, 0.042, aa, AB_G, 1.0);
  } else {
    var y = -0.58;
    if (gear_warn350()) { c = txt350(c, p, vec2f(0.02, y), S_GEAR_NOT_DOWN, 0.038, aa, AB_R, -1.0); y -= 0.08; }
    if (stall350()) { c = txt350(c, p, vec2f(0.02, y), S_STALL, 0.038, aa, AB_R, -1.0); y -= 0.08; }
    if (G.cockpit[9].z > 0.02) { c = txt350(c, p, vec2f(0.02, y), S_SPEED_BRK, 0.038, aa, select(AB_G, AB_A, sbrk_caut350()), -1.0); }
  }
  return c;
}

fn pfd350(p: vec2f, aa: f32) -> vec3f {
  var c = att350(vec3f(0.0), p, aa);
  c = spd350(c, p, aa);
  c = alt350(c, p, aa);
  c = vsi350(c, p, aa);
  c = hdg350(c, p, aa);
  c = fma350(c, p, aa);
  c = low350(c, p, aa);
  // NAV 1, an ILS received: its frequency and DME distance (magenta), bottom left.
  let C20 = G.cockpit[20];
  if (C20.x >= 0.0 && C20.z > 0.5) {
    c = txt350(c, p, vec2f(-0.72, -0.28), S_ILS, 0.034, aa, AB_M, -1.0);
    if (C20.y > 1.0) { c = num350(c, p, vec2f(-0.72, -0.345), C20.y, 2u, 1u, 0.036, aa, AB_M, -1.0); }
    let dme = G.cockpit[15].z;
    if (dme >= 0.0) {
      c = num350(c, p, vec2f(-0.72, -0.41), round(dme * 10.0) / 10.0, 1u, 1u, 0.036, aa, AB_M, -1.0);
      c = txt350(c, p, vec2f(-0.56, -0.41), S_NM, 0.028, aa, AB_C, -1.0);
    }
  }
  return c;
}

// ---------------------------------------------------------------- ND

// The ND in ARC mode (the EFIS mode and range knobs are decorative: ARC,
// G.cockpit[20].w NM), heading up: the compass arc, marks every 5 degrees
// and the tens every 10; the yellow lubber line, the track (green diamond),
// the selected heading (cyan); the range rings, dashed, their distances
// cyan; the VORs about (magenta, as the VORD option shows them); NAV 1's
// bearing (a VOR: the white VOR1 pointer); GS / TAS, the wind top left;
// VOR1's frequency and DME bottom left. The VD across the bottom 22 %.
const ND_AC = vec2f(0.0, -0.20);
const ND_R = 0.80;

fn nd350(p: vec2f, aa: f32) -> vec3f {
  let P0 = O.params[0];
  let hdg = P0.w;
  let rng = G.cockpit[20].w;
  var c = vec3f(0.0);
  let d = p - ND_AC;
  let r = length(d);
  let above = p.y > -0.50;
  if (d.y > -0.12 && above) {
    let a = degrees(atan2(d.x, d.y));
    // The arc, its marks and numbers.
    c = put(c, AB_W, aa_line(r - ND_R, 0.0028, aa) * step(abs(a), 58.0));
    let hv = hdg + a;
    let t5 = round(hv / 5.0) * 5.0;
    let ten = abs(t5 % 10.0) < 0.1;
    let td = abs(wrapa(rad(hv - t5))) * r;
    c = put(c, AB_W, (1.0 - smoothstep(0.0028, 0.0028 + aa, td)) * step(r, ND_R) * step(ND_R - select(0.022, 0.040, ten), r));
    let t10 = round(hv / 10.0) * 10.0;
    let q10 = rot2(d, rad(t10 - hdg));
    let big = abs(t10 % 30.0) < 0.1;
    c = num350(c, q10, vec2f(0.0, ND_R + 0.045), ((t10 + 360.0) % 360.0) / 10.0, 0u, 1u, select(0.036, 0.048, big), aa, AB_W, 0.0);
    // The range rings at a quarter, a half and three quarters, dashed.
    for (var i = 1; i < 4; i++) {
      let rr = ND_R * f32(i) * 0.25;
      let dash = step(0.45, fract(atan2(d.x, d.y) * rr / 0.035));
      c = put(c, AB_W * 0.9, aa_line(r - rr, 0.0022, aa) * dash);
    }
  }
  // The rings' distances (cyan), either side.
  for (var i = 2; i < 4; i++) {
    let rr = ND_R * f32(i) * 0.25;
    let v = rng * f32(i) * 0.25;
    c = num350(c, p, vec2f(select(1.0, -1.0, p.x < 0.0) * rr * 0.82, ND_AC.y + rr * 0.57 - 0.01), v, select(0u, 1u, fract(v) > 0.01), 1u, 0.034, aa, AB_C, 0.0);
  }
  // The VORs about (the four nearest, magenta): each a small circle with a dot.
  let sh = sin(rad(hdg));
  let ch = cos(rad(hdg));
  for (var i = 4; i < 8; i++) {
    let v = G.cockpit[i];
    if (v.z < 0.5) { continue; }
    let en = v.xy * 10.0 * ND_R / rng;
    let at = ND_AC + vec2f(en.x * ch - en.y * sh, en.x * sh + en.y * ch);
    if (length(at - ND_AC) < ND_R && at.y > -0.48) {
      c = put(c, AB_M, aa_line(length(p - at) - 0.014, 0.0025, aa));
      c = put(c, AB_M, aa_fill(length(p - at) - 0.0035, aa));
    }
  }
  // NAV 1 a VOR, received: the VOR1 pointer (white, single line).
  let C20 = G.cockpit[20];
  if (C20.x < 0.0 && C20.z > 0.5 && (u32(G.nav.w + 0.5) & 1u) != 0u && above) {
    let q = rot2(d, rad(G.nav.z - hdg));
    c = put(c, AB_W, seg_line(q, vec2f(0.0, ND_R * 0.45), vec2f(0.0, ND_R * 0.97), 0.003, aa));
    c = put(c, AB_W, seg_line(q, vec2f(0.0, -ND_R * 0.52), vec2f(0.0, -ND_R * 0.30), 0.003, aa));
    c = put(c, AB_W, aa_line(arrow350(q, vec2f(0.0, ND_R * 0.97), vec2f(0.0, -1.0), 0.02, 0.04), 0.003, aa));
  }
  // The lubber line (yellow), the selected heading (cyan), the track (green).
  c = put(c, AB_Y, seg_line(p, ND_AC + vec2f(0.0, ND_R - 0.035), ND_AC + vec2f(0.0, ND_R + 0.045), 0.005, aa));
  let sa = wrapa(rad(G.cockpit[8].y - hdg));
  if (abs(sa) < 0.95) {
    let q = rot2(d, sa);
    c = put(c, AB_C, aa_fill(arrow350(q, vec2f(0.0, ND_R + 0.002), vec2f(0.0, 1.0), 0.018, 0.036), aa));
  }
  let ta = wrapa(rad(G.cockpit[19].w - hdg));
  if (abs(ta) < 0.95) {
    let q = rot2(d, ta);
    c = put(c, AB_G, aa_line(dia350(q, vec2f(0.0, ND_R - 0.022), 0.012, 0.02), 0.0028, aa));
  }
  // The aircraft symbol.
  c = put(c, AB_Y, seg_line(p, ND_AC + vec2f(0.0, 0.045), ND_AC - vec2f(0.0, 0.075), 0.006, aa));
  c = put(c, AB_Y, seg_line(p, ND_AC + vec2f(-0.055, 0.0), ND_AC + vec2f(0.055, 0.0), 0.006, aa));
  c = put(c, AB_Y, seg_line(p, ND_AC + vec2f(-0.022, -0.065), ND_AC + vec2f(0.022, -0.065), 0.005, aa));
  // GS and TAS, the wind (from / kt, its arrow) top left.
  let C14 = G.cockpit[14];
  let C15 = G.cockpit[15];
  c = txt350(c, p, vec2f(-0.72, 0.935), S_GS, 0.030, aa, AB_W, -1.0);
  c = num350(c, p, vec2f(-0.62, 0.935), round(O.params[3].y), 0u, 1u, 0.040, aa, AB_G, -1.0);
  c = txt350(c, p, vec2f(-0.44, 0.935), S_TAS, 0.030, aa, AB_W, -1.0);
  c = num350(c, p, vec2f(-0.30, 0.935), round(C14.w), 0u, 1u, 0.040, aa, AB_G, -1.0);
  if (C14.w > 100.0) {
    c = num350(c, p, vec2f(-0.62, 0.865), round(C15.x) % 360.0, 0u, 3u, 0.040, aa, AB_G, 1.0);
    c = put(c, AB_G, seg_line(p, vec2f(-0.592, 0.845), vec2f(-0.572, 0.885), 0.003, aa));
    c = num350(c, p, vec2f(-0.555, 0.865), round(C15.y), 0u, 1u, 0.040, aa, AB_G, -1.0);
    if (C15.y > 2.0) {
      let wq = rot2(p - vec2f(-0.66, 0.76), rad(C15.x - hdg));
      c = put(c, AB_G, seg_line(wq, vec2f(0.0, 0.045), vec2f(0.0, -0.035), 0.003, aa));
      c = put(c, AB_G, aa_fill(arrow350(wq, vec2f(0.0, -0.05), vec2f(0.0, 1.0), 0.013, 0.025), aa));
    }
  }
  // VOR1 bottom left: its frequency (white) and DME (green).
  if (C20.x < 0.0 && C20.z > 0.5) {
    c = txt350(c, p, vec2f(-0.60, -0.36), S_VOR1, 0.034, aa, AB_W, -1.0);
    c = put(c, AB_W, seg_line(p, vec2f(-0.68, -0.39), vec2f(-0.68, -0.33), 0.003, aa));
    c = put(c, AB_W, aa_line(arrow350(p, vec2f(-0.68, -0.32), vec2f(0.0, -1.0), 0.012, 0.022), 0.0025, aa));
    if (C20.y > 1.0) { c = num350(c, p, vec2f(-0.60, -0.42), C20.y, 2u, 1u, 0.034, aa, AB_W, -1.0); }
    if (C15.z >= 0.0) {
      c = num350(c, p, vec2f(-0.60, -0.48), round(C15.z * 10.0) / 10.0, 1u, 1u, 0.034, aa, AB_G, -1.0);
      c = txt350(c, p, vec2f(-0.42, -0.48), S_NM, 0.028, aa, AB_C, -1.0);
    }
  }
  if (p.y < -0.53) { c = vd350(p, aa); }
  c = put(c, AB_W * 0.6, seg_line(p, vec2f(-0.74, -0.53), vec2f(0.74, -0.53), 0.002, aa));
  return c;
}

// The vertical display: the profile ahead to the ND's range. Distance
// along the top (white, quarters of the range, dashed verticals), altitude
// up the left (white, every 1,000 ft), the aircraft (yellow), its flight
// path (green, from the flight path angle), the selected altitude (cyan,
// dashed; its value top left when off the scale), the ground (brown: flat
// at the radio altimeter's height, the terrain database is not simulated).
fn vd350(p: vec2f, aa: f32) -> vec3f {
  var c = vec3f(0.0);
  let alt = O.params[0].y;
  let rng = G.cockpit[20].w;
  let x0 = -0.46;
  let xw = 1.14;
  let yb = -0.97;
  let yh = 0.36;
  let span = 4000.0;
  let bot = floor(alt / 1000.0) * 1000.0 - 1000.0;
  let ya = yb + (alt - bot) / span * yh;
  // The ground.
  let gy = yb + (alt - O.params[3].z - bot) / span * yh;
  if (p.y < gy && p.x > x0 && p.y > yb) { c = vec3f(0.42, 0.26, 0.10); }
  // The distance scale and its dashed verticals.
  c = put(c, AB_W, seg_line(p, vec2f(x0, -0.595), vec2f(x0 + xw, -0.595), 0.0025, aa));
  for (var i = 0; i < 5; i++) {
    let x = x0 + xw * f32(i) * 0.25;
    let v = rng * f32(i) * 0.25;
    c = num350(c, p, vec2f(x, -0.562), v, select(0u, 1u, fract(v) > 0.01), 1u, 0.030, aa, AB_W, 0.0);
    c = put(c, AB_W * 0.7, seg_line(p, vec2f(x, -0.60), vec2f(x, yb), 0.0018, aa) * step(0.5, fract(p.y / 0.03)));
  }
  // The altitude scale.
  c = put(c, AB_W, seg_line(p, vec2f(x0 - 0.05, -0.60), vec2f(x0 - 0.05, yb), 0.0025, aa));
  for (var i = 1; i < 4; i++) {
    let y = yb + yh * f32(i) * 0.25;
    c = put(c, AB_W, seg_line(p, vec2f(x0 - 0.07, y), vec2f(x0 - 0.05, y), 0.0025, aa));
    c = num350(c, p, vec2f(x0 - 0.085, y), bot + 1000.0 * f32(i), 0u, 1u, 0.030, aa, AB_W, 1.0);
  }
  // The selected altitude.
  let sel = G.cockpit[8].z;
  let ys = yb + (sel - bot) / span * yh;
  if (ys > yb && ys < -0.60) {
    c = put(c, AB_C, seg_line(p, vec2f(x0, ys), vec2f(x0 + xw, ys), 0.0025, aa) * step(0.4, fract(p.x / 0.04)));
  } else if (sel > 1.0) {
    c = num350(c, p, vec2f(-0.73, -0.565), round(sel / 100.0) * 100.0, 0u, 1u, 0.032, aa, AB_C, -1.0);
  }
  // The flight path and the aircraft.
  let fpa = G.cockpit[13].w;
  let y1 = ya + rng * 6076.1 * tan(rad(fpa)) / span * yh;
  if (p.y > yb && p.y < -0.60) { c = put(c, AB_G, seg_line(p, vec2f(x0, ya), vec2f(x0 + xw, y1), 0.003, aa)); }
  c = put(c, AB_Y, aa_fill(tri350(p, vec2f(x0, ya), vec2f(x0 - 0.06, ya - 0.004), vec2f(x0 - 0.055, ya + 0.028)), aa));
  return c;
}

// ---------------------------------------------------------------- ECAM

// The ED's engine: s -1 engine 1 (left), +1 engine 2. Inboard the THR dial
// (0 to 10, i.e. 0-100 % of TOGA thrust: grey sector to the value, green
// needle, the boxed value, the thrust limit amber, the lever's position
// cyan), outboard the EGT arc without a scale (needle, box, an amber limit
// mark), N1 under the dial as a number only (FAA report p. 51).
fn eng_ed350(c0: vec3f, p: vec2f, s: f32, aa: f32) -> vec3f {
  var c = c0;
  let C16 = G.cockpit[16];
  let running = (fl350() & 1u) != 0u || O.params[2].x > 0.05;
  let o = vec2f(-0.795 + s * 0.215, 0.715);
  let r = 0.12;
  let d = p - o;
  let a = atan2(d.x, d.y);
  let rl = length(d);
  let a0 = -2.27;
  let a1 = 1.31;
  let thr = clamp(C16.y, 0.0, 110.0);
  let ta = a0 + (a1 - a0) * thr / 100.0;
  if (rl < r && a > a0 && a < ta && running) { c = vec3f(0.30, 0.31, 0.33); }
  if (a > a0 && a < a1) { c = put(c, AB_W, aa_line(rl - r, 0.0035, aa)); }
  for (var i = 0; i <= 10; i++) {
    let t = a0 + (a1 - a0) * f32(i) * 0.1;
    let u = vec2f(sin(t), cos(t));
    c = put(c, AB_W, seg_line(p, o + u * (r - select(0.014, 0.026, i % 5 == 0)), o + u * r, 0.003, aa));
  }
  c = txt350(c, p, o + vec2f(sin(a0 + (a1 - a0) * 0.5), cos(a0 + (a1 - a0) * 0.5)) * 0.075, S_5, 0.030, aa, AB_W, 0.0);
  c = txt350(c, p, o + vec2f(sin(a1), cos(a1)) * 0.072 + vec2f(-0.01, 0.0), S_10, 0.030, aa, AB_W, 0.0);
  // the limit (amber) and the lever (cyan) on the arc
  let tl = a0 + (a1 - a0) * C16.z / 100.0;
  c = put(c, AB_A, seg_line(p, o + vec2f(sin(tl), cos(tl)) * (r - 0.005), o + vec2f(sin(tl), cos(tl)) * (r + 0.03), 0.005, aa));
  let lv = a0 + (a1 - a0) * clamp(G.cockpit[21].w, 0.0, 105.0) / 100.0;
  c = put(c, AB_C, aa_line(length(p - o - vec2f(sin(lv), cos(lv)) * (r + 0.018)) - 0.011, 0.003, aa));
  if (running) { c = put(c, AB_G, seg_line(p, o + vec2f(sin(ta), cos(ta)) * 0.03, o + vec2f(sin(ta), cos(ta)) * (r + 0.005), 0.006, aa)); }
  let bx = o + vec2f(0.05, -0.05);
  let bb = sd_box(p, bx, vec2f(0.068, 0.030));
  if (bb < 0.0) { c = vec3f(0.0); T350.on = false; }
  c = put(c, AB_W * 0.85, aa_line(bb, 0.0025, aa));
  c = num350(c, p, bx + vec2f(0.058, 0.0), round(thr * 10.0) / 10.0, 1u, 1u, 0.040, aa, AB_G, 1.0);
  // EGT: the arc from -90 to +90 degrees for 0-1,000 C, the amber mark at 900 C.
  let e = vec2f(-0.795 + s * 0.50, 0.625);
  let de = p - e;
  if (de.y > -0.01) { c = put(c, AB_W, aa_line(length(de) - 0.10, 0.0035, aa)); }
  let egt = O.params[2].y;
  let te = -1.5708 + 3.1416 * clamp(egt / 1000.0, 0.0, 1.0);
  let tm = -1.5708 + 3.1416 * 0.9;
  c = put(c, AB_A, seg_line(p, e + vec2f(sin(tm), cos(tm)) * 0.085, e + vec2f(sin(tm), cos(tm)) * 0.12, 0.005, aa));
  if (running) { c = put(c, AB_G, seg_line(p, e + vec2f(sin(te), cos(te)) * 0.02, e + vec2f(sin(te), cos(te)) * 0.105, 0.006, aa)); }
  let eb = sd_box(p, e + vec2f(0.0, -0.035), vec2f(0.058, 0.028));
  if (eb < 0.0) { c = vec3f(0.0); T350.on = false; }
  c = put(c, AB_W * 0.85, aa_line(eb, 0.0025, aa));
  c = num350(c, p, e + vec2f(0.0, -0.035), round(egt), 0u, 1u, 0.038, aa, AB_G, 0.0);
  c = txt350(c, p, e + vec2f(s * 0.085, 0.15), S_EGT, 0.030, aa, AB_W, 0.0);
  c = txt350(c, p, e + vec2f(s * 0.085, 0.105), S_DEGC, 0.030, aa, AB_C, 0.0);
  // N1, a number only.
  c = num350(c, p, vec2f(o.x, 0.545), round(O.params[2].x * 1000.0) / 10.0, 1u, 1u, 0.044, aa, AB_G, 0.0);
  return c;
}

// The SD pages, in the box x -1.48..-0.10, y -0.52..0.47; cx its middle.
const SD_CX = -0.79;

// DOOR: the fuselage, its eight passenger doors and the cargo doors, green
// shut, amber open (door 1L is the sim's `canopy`; the others stay shut).
fn sd_door350(c0: vec3f, p: vec2f, aa: f32) -> vec3f {
  var c = c0;
  let q = p - vec2f(SD_CX, -0.06);
  let body = length(vec2f(q.x, q.y - clamp(q.y, -0.36, 0.26))) - 0.10;
  c = put(c, AB_W, aa_line(body, 0.003, aa));
  let open1 = G.cockpit[18].w > 0.02;
  for (var i = 0; i < 4; i++) {
    let y = 0.24 - f32(i) * 0.19;
    for (var sd = -1; sd <= 1; sd += 2) {
      // (The A320's: doors 1 and 4 open both sides; its overwing exits in between.)
      let open = open1 && select(i == 0 && sd < 0, i == 0 || i == 3, a320());
      let b = sd_box(q, vec2f(f32(sd) * 0.10, y), vec2f(0.012, 0.03));
      c = put(c, select(AB_G, AB_A, open), aa_fill(b, aa));
    }
  }
  let cy = array<f32, 3>(0.12, -0.24, -0.36);
  let cn = array<u32, 3>(S_FWD, S_AFT, S_BULK);
  for (var i = 0; i < 3; i++) {
    if (a320() && i == 2) { continue; }
    c = put(c, select(AB_G, AB_A, open1 && a320()), aa_fill(sd_box(q, vec2f(0.10, cy[i]), vec2f(0.012, 0.04 - f32(i / 2) * 0.015)), aa));
    c = txt350(c, p, vec2f(SD_CX + 0.16, cy[i] - 0.06), cn[i], 0.030, aa, AB_W, -1.0);
  }
  c = txt350(c, p, vec2f(SD_CX, 0.40), S_CKPT, 0.030, aa, AB_W, 0.0);
  return c;
}

// ENG: both engines' N2, N3, fuel flow, fuel used, oil pressure and
// temperature (oil: nominal values from N3, not simulated), the label in
// the middle (white), its unit (cyan), the values either side (green).
fn sd_eng350(c0: vec3f, p: vec2f, aa: f32) -> vec3f {
  var c = c0;
  let C21 = G.cockpit[21];
  let run = (fl350() & 1u) != 0u;
  let oilp = max(C21.z - 25.0, 0.0) * 1.25;
  let oilt = select(O.params[3].w, 75.0 + 0.45 * C21.z, run);
  let labels = array<u32, 6>(S_N2, S_N3, S_FF, S_F_USED, S_OIL_P, S_OIL_T);
  let units = array<u32, 6>(S_PCT, S_PCT, S_KG_H, S_KG, S_PSI, S_DEGC);
  let vals = array<f32, 6>(C21.y, C21.z, round(O.params[2].z / 10.0) * 10.0, round(G.cockpit[18].z * 0.5 / 10.0) * 10.0, round(oilp), round(oilt));
  for (var i = 0; i < 6; i++) {
    // (the LEAP has two spools)
    if (a320() && i == 1) { continue; }
    let y = 0.30 - f32(i) * 0.135;
    c = txt350(c, p, vec2f(SD_CX, y + 0.022), labels[i], 0.032, aa, AB_W, 0.0);
    c = txt350(c, p, vec2f(SD_CX, y - 0.028), units[i], 0.026, aa, AB_C, 0.0);
    let dec = select(0u, 1u, i < 2);
    c = num350(c, p, vec2f(SD_CX + select(0.26, -0.26, p.x < SD_CX), y), vals[i], dec, 1u, 0.042, aa, AB_G, 0.0);
  }
  return c;
}

// WHEEL: the gear (green down and locked, red in transit, nothing up: UP
// grey), the eight main wheels' brakes on the two bogies with their
// temperatures (nominal: ambient, brake heating is not simulated), the
// park brake and the speed brake.
fn sd_wheel350(c0: vec3f, p: vec2f, aa: f32) -> vec3f {
  var c = c0;
  let gear = O.params[4].z;
  let fl = fl350();
  for (var i = -1; i <= 1; i++) {
    let x = SD_CX + f32(i) * 0.36;
    let y = select(0.18, 0.32, i == 0);
    if (gear > 0.01) {
      let gc = select(AB_R, AB_G, gear > 0.99);
      c = put(c, gc, aa_line(tri350(p, vec2f(x - 0.04, y + 0.035), vec2f(x + 0.04, y + 0.035), vec2f(x, y - 0.03)), 0.004, aa));
      c = put(c, gc, aa_fill(tri350(p, vec2f(x - 0.022, y + 0.022), vec2f(x + 0.022, y + 0.022), vec2f(x, y - 0.012)), aa));
    } else {
      c = txt350(c, p, vec2f(x, y), S_UP, 0.032, aa, AB_GREY, 0.0);
    }
  }
  let b = max(G.cockpit[10].z, select(0.0, 1.0, (fl & 32u) != 0u));
  let q = vec2f(abs(p.x - SD_CX), p.y);
  for (var i = 0; i < 4; i++) {
    if (a320() && i > 1) { break; }
    let w = vec2f(0.22 + f32(i % 2) * 0.16, 0.0 - f32(i / 2) * 0.24);
    c = put(c, AB_W, aa_line(sd_box(q, w, vec2f(0.022, 0.045)), 0.003, aa));
    if (b > 0.05) { c = put(c, AB_G, aa_fill(sd_box(q, w + vec2f(0.0, -0.045 + 0.045 * b), vec2f(0.012, 0.042 * b)), aa)); }
    c = num350(c, p, vec2f(SD_CX + select(w.x, -w.x, p.x < SD_CX), w.y + 0.08), round(O.params[3].w / 5.0) * 5.0, 0u, 1u, 0.032, aa, AB_G, 0.0);
  }
  if (!a320()) {
    c = put(c, AB_W, seg_line(q, vec2f(0.22, -0.12), vec2f(0.38, -0.12), 0.003, aa));
    c = put(c, AB_W, seg_line(q, vec2f(0.30, -0.12), vec2f(0.30, 0.0), 0.003, aa) * step(p.y, -0.05));
  }
  if ((fl & 32u) != 0u) { c = txt350(c, p, vec2f(SD_CX, -0.40), S_PARK_BRK, 0.036, aa, AB_G, 0.0); }
  if (G.cockpit[9].z > 0.02) { c = txt350(c, p, vec2f(SD_CX, -0.10), S_SPD_BRK, 0.032, aa, AB_G, 0.0); }
  c = txt350(c, p, vec2f(SD_CX, 0.06), S_BRAKES, 0.028, aa, AB_W, 0.0);
  return c;
}

// F/CTL: the spoilers (seven a wing, green bars up), the ailerons and
// elevators on their scales, the rudder on its arc, the pitch trim (the
// surfaces shown where the sim's smoothed stick and pedals put them).
fn sd_fctl350(c0: vec3f, p: vec2f, aa: f32) -> vec3f {
  var c = c0;
  let C19 = G.cockpit[19];
  let sp = G.cockpit[9].w;
  let side = select(1.0, -1.0, p.x < SD_CX);
  let q = vec2f(abs(p.x - SD_CX), p.y);
  // spoilers: the speed brake plus the roll spoilers on the wing going down
  let up = clamp(sp + max(side * C19.y, 0.0) * 0.55, 0.0, 1.0);
  for (var i = 0; i < 7; i++) {
    if (a320() && i > 4) { break; }
    let x = 0.08 + f32(i) * 0.055;
    let y = 0.33 - f32(i) * 0.012;
    c = put(c, AB_G, seg_line(q, vec2f(x - 0.02, y), vec2f(x + 0.02, y), 0.003, aa));
    if (up > 0.03) { c = put(c, AB_G, seg_line(q, vec2f(x, y), vec2f(x, y + 0.07 * up), 0.004, aa)); }
  }
  // ailerons (outboard) and elevators (inboard, lower): white scales, green index
  let ail = -side * C19.y;
  let sc = array<vec3f, 2>(vec3f(0.56, 0.10, ail), vec3f(0.24, -0.26, C19.x));
  for (var i = 0; i < 2; i++) {
    let s = sc[i];
    c = put(c, AB_W, seg_line(q, vec2f(s.x, s.y - 0.11), vec2f(s.x, s.y + 0.11), 0.003, aa));
    c = put(c, AB_W, seg_line(q, vec2f(s.x - 0.015, s.y), vec2f(s.x, s.y), 0.003, aa));
    let iy = s.y - clamp(s.z, -1.0, 1.0) * 0.10;
    c = put(c, AB_G, aa_fill(arrow350(q, vec2f(s.x - 0.006, iy), vec2f(-1.0, 0.0), 0.014, 0.026), aa));
  }
  c = txt350(c, p, vec2f(SD_CX, 0.14), S_AIL, 0.030, aa, AB_W, 0.0);
  c = txt350(c, p, vec2f(SD_CX, -0.12), S_ELEV, 0.030, aa, AB_W, 0.0);
  // the rudder
  let rd = p - vec2f(SD_CX, -0.20);
  let ra = atan2(rd.x, -rd.y);
  if (abs(ra) < 0.5) { c = put(c, AB_W, aa_line(length(rd) - 0.22, 0.003, aa)); }
  let rr = -clamp(C19.z, -1.0, 1.0) * 0.45;
  c = put(c, AB_G, seg_line(p, vec2f(SD_CX, -0.20) + vec2f(sin(rr), -cos(rr)) * 0.12, vec2f(SD_CX, -0.20) + vec2f(sin(rr), -cos(rr)) * 0.21, 0.006, aa));
  c = txt350(c, p, vec2f(SD_CX, -0.47), S_RUD, 0.030, aa, AB_W, 0.0);
  c = txt350(c, p, vec2f(-1.40, -0.47), S_PITCH_TRIM, 0.028, aa, AB_W, -1.0);
  let t = G.cockpit[9].y;
  c = num350(c, p, vec2f(-1.12, -0.40), abs(t), 1u, 1u, 0.036, aa, AB_G, 1.0);
  c = txt350(c, p, vec2f(-1.09, -0.40), select(S_DN, S_UP, t >= 0.0), 0.030, aa, AB_G, -1.0);
  return c;
}

// CRUISE: FUEL (the fuel flow and the fuel used each engine) and CAB
// PRESS (the differential pressure from the altitude and the cabin's,
// the cabin altitude).
fn sd_cruise350(c0: vec3f, p: vec2f, aa: f32) -> vec3f {
  var c = c0;
  c = txt350(c, p, vec2f(-1.44, 0.30), S_FUEL, 0.034, aa, AB_W, -1.0);
  c = txt350(c, p, vec2f(SD_CX, 0.30), S_FF, 0.032, aa, AB_W, 0.0);
  c = txt350(c, p, vec2f(SD_CX, 0.255), S_KG_H, 0.024, aa, AB_C, 0.0);
  c = txt350(c, p, vec2f(SD_CX, 0.17), S_F_USED, 0.032, aa, AB_W, 0.0);
  c = txt350(c, p, vec2f(SD_CX, 0.125), S_KG, 0.024, aa, AB_C, 0.0);
  let vx = SD_CX + select(0.26, -0.26, p.x < SD_CX);
  c = num350(c, p, vec2f(vx, 0.285), round(O.params[2].z / 10.0) * 10.0, 0u, 1u, 0.040, aa, AB_G, 0.0);
  c = num350(c, p, vec2f(vx, 0.155), round(G.cockpit[18].z * 0.5 / 10.0) * 10.0, 0u, 1u, 0.040, aa, AB_G, 0.0);
  c = txt350(c, p, vec2f(-1.44, -0.02), S_CABIN_PRESS, 0.034, aa, AB_W, -1.0);
  let alt = O.params[0].y;
  let cab = G.cockpit[11].z;
  let dp = 14.696 * (pow(max(1.0 - 6.8756e-6 * cab, 0.05), 5.2559) - pow(max(1.0 - 6.8756e-6 * alt, 0.05), 5.2559));
  c = txt350(c, p, vec2f(-1.20, -0.14), S_DELTA_P, 0.030, aa, AB_W, 0.0);
  c = num350(c, p, vec2f(-1.20, -0.22), round(dp * 10.0) / 10.0, 1u, 1u, 0.040, aa, AB_G, 1.0);
  c = txt350(c, p, vec2f(-1.15, -0.22), S_PSI, 0.026, aa, AB_C, -1.0);
  c = txt350(c, p, vec2f(-0.62, -0.14), S_CAB_ALT, 0.030, aa, AB_W, 0.0);
  c = num350(c, p, vec2f(-0.58, -0.22), round(cab / 50.0) * 50.0, 0u, 1u, 0.040, aa, AB_G, 1.0);
  c = txt350(c, p, vec2f(-0.53, -0.22), S_FT, 0.026, aa, AB_C, -1.0);
  return c;
}

fn ecam350(p: vec2f, aa: f32) -> vec3f {
  var c = vec3f(0.0);
  let C16 = G.cockpit[16];
  let fl = fl350();
  let lx = -0.07;
  c = put(c, AB_GREY, seg_line(p, vec2f(lx, -1.0), vec2f(lx, 1.0), 0.004, aa));
  // ---- ED (left half, top): the thrust limit, both engines, THR and N1 between.
  if (p.y > 0.47) {
    c = txt350(c, p, vec2f(-0.86, 0.905), select(S_CLB, S_TOGA, C16.w < 1.5), 0.040, aa, AB_C, 1.0);
    c = num350(c, p, vec2f(-0.68, 0.905), C16.z, 1u, 1u, 0.040, aa, AB_G, 1.0);
    c = txt350(c, p, vec2f(-0.65, 0.905), S_PCT, 0.034, aa, AB_C, -1.0);
    c = eng_ed350(c, p, -1.0, aa);
    c = eng_ed350(c, p, 1.0, aa);
    c = txt350(c, p, vec2f(-0.795, 0.78), S_THR, 0.032, aa, AB_W, 0.0);
    c = txt350(c, p, vec2f(-0.795, 0.735), S_PCT, 0.028, aa, AB_C, 0.0);
    c = txt350(c, p, vec2f(-0.795, 0.565), S_N1, 0.032, aa, AB_W, 0.0);
    c = txt350(c, p, vec2f(-0.795, 0.52), S_PCT, 0.028, aa, AB_C, 0.0);
  }
  c = put(c, AB_W * 0.7, seg_line(p, vec2f(-1.48, 0.475), vec2f(lx - 0.02, 0.475), 0.0022, aa));
  // ---- SD: the page the flight phase calls for (G.cockpit[17].x), its title underlined.
  let page = u32(G.cockpit[17].x + 0.5);
  if (p.y < 0.47 && p.y > -0.55) {
    let titles = array<u32, 5>(S_DOOR, S_ENG, S_WHEEL, S_F_CTL, S_CRUISE);
    let tn = f32(str_len(titles[min(page, 4u)]));
    c = txt350(c, p, vec2f(-1.45, 0.42), titles[min(page, 4u)], 0.040, aa, AB_W, -1.0);
    c = put(c, AB_W, seg_line(p, vec2f(-1.45, 0.39), vec2f(-1.45 + tn * 0.029, 0.39), 0.0025, aa));
    switch page {
      case 0u: { c = sd_door350(c, p, aa); }
      case 1u: { c = sd_eng350(c, p, aa); }
      case 2u: { c = sd_wheel350(c, p, aa); }
      case 3u: { c = sd_fctl350(c, p, aa); }
      default: { c = sd_cruise350(c, p, aa); }
    }
  }
  // ---- the permanent data (left half, bottom): TAT SAT ISA | FLT, UTC | GW GWCG FOB.
  if (p.y < -0.55) { c = perm350(c, p, aa); }
  // ---- the mailbox (right, top) and the WD.
  c = put(c, AB_GREY, aa_line(sd_box(p, vec2f(0.72, 0.65), vec2f(0.74, 0.33)), 0.003, aa));
  var y = 0.20;
  let wx = 0.04;
  if (master350().x > 0.5) {
    if (gear_warn350()) { c = txt350(c, p, vec2f(wx, y), S_GEAR_NOT_DOWN, 0.046, aa, AB_R, -1.0); y -= 0.10; }
    if (stall350()) { c = txt350(c, p, vec2f(wx, y), S_STALL, 0.046, aa, AB_R, -1.0); y -= 0.10; }
  }
  if (powered350()) {
    if (eng_caut350()) { c = txt350(c, p, vec2f(wx, y), S_ENG_1_2_FAIL, 0.046, aa, AB_A, -1.0); y -= 0.10; }
    if (fuel_caut350()) { c = txt350(c, p, vec2f(wx, y), S_FUEL_LO_LEVEL, 0.046, aa, AB_A, -1.0); y -= 0.10; }
    if (sbrk_caut350()) { c = txt350(c, p, vec2f(wx, y), S_SPEEDBRAKE_EXT, 0.046, aa, AB_A, -1.0); y -= 0.10; }
    // Memos, green.
    y = min(y, -0.30);
    if ((fl & 32u) != 0u) { c = txt350(c, p, vec2f(0.80, y), S_PARK_BRK, 0.044, aa, AB_G, -1.0); y -= 0.09; }
    if ((fl & 2u) != 0u) { c = txt350(c, p, vec2f(0.80, y), S_IGNITION, 0.044, aa, AB_G, -1.0); y -= 0.09; }
    if (G.cockpit[9].z > 0.02) { c = txt350(c, p, vec2f(0.80, y), S_SPEED_BRK, 0.044, aa, AB_G, -1.0); y -= 0.09; }
    if (O.params[5].w > 0.5) { c = txt350(c, p, vec2f(0.80, y), S_LDG_LT, 0.044, aa, AB_G, -1.0); y -= 0.09; }
    c = txt350(c, p, vec2f(0.80, y), S_SEAT_BELTS, 0.044, aa, AB_G, -1.0);
  }
  return c;
}

// The permanent data strip: TAT, SAT and ISA (the sim's air is the
// standard atmosphere: ISA +0), the flight time (h, min since lift-off)
// and UTC (h:min:s), GW, GWCG (% MAC) and FOB.
fn perm350(c0: vec3f, p: vec2f, aa: f32) -> vec3f {
  var c = c0;
  let P3 = O.params[3];
  let lx = -0.07;
  c = put(c, AB_W * 0.7, seg_line(p, vec2f(-1.48, -0.565), vec2f(lx - 0.02, -0.565), 0.0022, aa));
  c = put(c, AB_W * 0.7, seg_line(p, vec2f(-1.04, -0.565), vec2f(-1.04, -0.99), 0.0022, aa));
  c = put(c, AB_W * 0.7, seg_line(p, vec2f(-0.58, -0.565), vec2f(-0.58, -0.99), 0.0022, aa));
  let tat = P3.w;
  let sat = tat - (tat + 273.15) * 0.2 * P3.x * P3.x / (1.0 + 0.2 * P3.x * P3.x);
  let ln = array<u32, 3>(S_TAT, S_SAT, S_ISA);
  let lv = array<f32, 3>(round(tat), round(sat), 0.0);
  let gw = array<u32, 3>(S_GW, S_GWCG, S_FOB);
  let gv = array<f32, 3>(round(G.cockpit[18].x / 100.0) * 100.0, round(G.cockpit[18].y * 10.0) / 10.0, round(O.params[2].w / 100.0) * 100.0);
  let gu = array<u32, 3>(S_KG, S_PCT, S_KG);
  for (var i = 0; i < 3; i++) {
    let y = -0.64 - f32(i) * 0.115;
    c = txt350(c, p, vec2f(-1.45, y), ln[i], 0.034, aa, AB_W, -1.0);
    c = num350(c, p, vec2f(-1.17, y), lv[i], 0u, 1u, 0.040, aa, AB_G, 1.0);
    c = txt350(c, p, vec2f(-1.08, y), S_DEGC, 0.028, aa, AB_C, 0.0);
    c = txt350(c, p, vec2f(-0.55, y), gw[i], 0.034, aa, AB_W, -1.0);
    c = num350(c, p, vec2f(-0.20, y), gv[i], select(0u, 1u, i == 1), 1u, 0.040, aa, AB_G, 1.0);
    c = txt350(c, p, vec2f(-0.13, y), gu[i], 0.028, aa, AB_C, 0.0);
  }
  // the flight time and the clock
  let ft = G.cockpit[15].w;
  c = txt350(c, p, vec2f(-1.00, -0.64), S_FLT, 0.032, aa, AB_W, -1.0);
  if (ft >= 0.0) {
    c = num350(c, p, vec2f(-0.83, -0.64), floor(ft / 3600.0), 0u, 2u, 0.036, aa, AB_G, 0.0);
    c = num350(c, p, vec2f(-0.71, -0.64), floor((ft % 3600.0) / 60.0), 0u, 2u, 0.036, aa, AB_G, 0.0);
    c = put(c, AB_G, aa_fill(length(vec2f(p.x + 0.77, abs(p.y + 0.64) - 0.009)) - 0.004, aa));
  }
  let t = G.cockpit[16].x;
  c = num350(c, p, vec2f(-0.94, -0.80), floor(t / 3600.0), 0u, 2u, 0.052, aa, AB_G, 0.0);
  c = num350(c, p, vec2f(-0.79, -0.80), floor((t % 3600.0) / 60.0), 0u, 2u, 0.052, aa, AB_G, 0.0);
  c = put(c, AB_G, aa_fill(length(vec2f(p.x + 0.865, abs(p.y + 0.80) - 0.012)) - 0.005, aa));
  c = num350(c, p, vec2f(-0.67, -0.81), floor(t % 60.0), 0u, 2u, 0.036, aa, AB_G, 0.0);
  c = txt350(c, p, vec2f(-0.81, -0.91), S_UTC, 0.028, aa, AB_W, 0.0);
  return c;
}

// ---------------------------------------------------------------- MFD, OIS, SFD

// One MFD half: p x -0.75..0.75, y -1..1; `side` 1 or 2.
fn mfd350(p: vec2f, aa: f32, side: u32) -> vec3f {
  var c = vec3f(0.018, 0.022, 0.034);
  // The tabs.
  c = put(c, vec3f(0.06, 0.07, 0.09), step(0.84, p.y));
  c = txt350(c, p, vec2f(-0.70, 0.92), select(S_FMS_2, S_FMS_1, side == 1u), 0.040, aa, AB_W, -1.0);
  let tabs = array<u32, 4>(S_ACTIVE, S_POSITION, S_SEC_INDEX, S_DATA);
  for (var i = 0; i < 4; i++) {
    let x = -0.32 + f32(i) * 0.28;
    let sel = i == 1;
    if (sel) { c = put(c, vec3f(0.14, 0.16, 0.20), aa_fill(sd_box(p, vec2f(x, 0.92), vec2f(0.13, 0.05)), aa)); }
    c = txt350(c, p, vec2f(x, 0.92), tabs[i], 0.028, aa, AB_W, 0.0);
  }
  c = put(c, vec3f(0.08, 0.09, 0.12), step(0.70, p.y) * step(p.y, 0.80));
  c = txt350(c, p, vec2f(-0.70, 0.75), S_POS_MONITOR, 0.036, aa, AB_W, -1.0);
  // Framed fields with live values: GS, IAS, FOB, the time.
  let labels = array<u32, 4>(S_GS, S_IAS, S_FOB, S_UTC);
  let P0 = O.params[0];
  let vals = array<f32, 4>(round(O.params[3].y), round(P0.x), round(O.params[2].w / 100.0) / 10.0, floor(O.params[4].y / 3600.0) * 100.0 + floor((O.params[4].y % 3600.0) / 60.0));
  for (var i = 0; i < 4; i++) {
    let y = 0.52 - f32(i) * 0.24;
    c = txt350(c, p, vec2f(-0.68, y), labels[i], 0.034, aa, AB_W, -1.0);
    c = put(c, vec3f(0.0), aa_fill(sd_box(p, vec2f(0.25, y), vec2f(0.36, 0.06)), aa));
    c = put(c, AB_GREY, aa_line(sd_box(p, vec2f(0.25, y), vec2f(0.36, 0.06)), 0.003, aa));
    c = num350(c, p, vec2f(0.55, y), vals[i], select(0u, 1u, i == 2), select(1u, 4u, i == 3), 0.044, aa, select(AB_G, AB_C, i == 2), 1.0);
  }
  // CLEAR INFO and RETURN at the bottom.
  for (var i = 0; i < 2; i++) {
    let x = -0.50 + f32(i) * 0.45;
    c = put(c, vec3f(0.12, 0.13, 0.16), aa_fill(sd_box(p, vec2f(x, -0.88), vec2f(0.19, 0.055)), aa));
    c = txt350(c, p, vec2f(x, -0.88), select(S_RETURN, S_CLEAR_INFO, i == 0), 0.030, aa, AB_W, 0.0);
  }
  return c;
}

// An OIS page: a dark chart frame with a made-up airport diagram. s: square units, x -1.5..1.5.
fn ois350(s: vec2f, aa: f32) -> vec3f {
  var c = vec3f(0.02, 0.022, 0.025);
  c = put(c, vec3f(0.08, 0.09, 0.10), step(0.86, s.y));
  c = txt350(c, s, vec2f(-1.42, 0.93), S_AIRPORT_INFO, 0.040, aa, AB_W, -1.0);
  c = put(c, vec3f(0.08, 0.09, 0.10), step(s.y, -0.88));
  let q = rot2(s - vec2f(-0.15, -0.05), 0.45);
  c = put(c, vec3f(0.85), aa_fill(sd_box(q, vec2f(0.0), vec2f(0.95, 0.045)), aa));
  c = put(c, vec3f(0.85), aa_fill(sd_box(rot2(s - vec2f(0.1, 0.1), -0.9), vec2f(0.0), vec2f(0.70, 0.035)), aa));
  c = put(c, vec3f(0.55), aa_line(sd_box(q, vec2f(0.0, 0.25), vec2f(0.85, 0.01)), 0.004, aa));
  c = put(c, vec3f(0.50, 0.52, 0.55), aa_line(sd_box(s, vec2f(1.10, 0.0), vec2f(0.32, 0.78)), 0.003, aa));
  for (var i = 0; i < 8; i++) {
    let y = 0.68 - f32(i) * 0.18;
    c = put(c, vec3f(0.70), aa_fill(sd_box(s, vec2f(1.10, y), vec2f(0.24 - f32(i % 3) * 0.04, 0.012)), aa));
  }
  return c;
}

// The standby flight display (an ISIS-type instrument): the attitude over
// the whole face (pitch scale, bank scale and pointer, the yellow aircraft
// symbol), the speed tape left and the altitude tape right on dark strips
// with framed readouts, the baro setting at the bottom. q: -1..1 square.
fn sfd350(q: vec2f, aa: f32) -> vec3f {
  let P0 = O.params[0];
  let P1 = O.params[1];
  let k = 0.03;
  let r = rot2(q, rad(P1.y));
  let hy = -P1.x * k;
  var c = select(AB_GND, AB_SKY, r.y > hy);
  c = put(c, AB_W, aa_line(r.y - hy, 0.007, aa));
  let rel = r.y / k + P1.x;
  let st = round(rel / 5.0) * 5.0;
  if (abs(st) > 0.1 && abs(r.y) < 0.42) {
    c = put(c, AB_W, aa_line((rel - st) * k, 0.005, aa) * step(abs(r.x), select(0.07, 0.16, abs(st % 10.0) < 0.1)));
  }
  // the bank scale (10, 20, 30, 45, 60), its fixed index and the pointer
  let rl = length(q);
  if (q.y > 0.0 && rl > 0.62 && rl < 0.72) {
    let ang = abs(degrees(atan2(q.x, q.y)));
    let marks = array<f32, 5>(10.0, 20.0, 30.0, 45.0, 60.0);
    for (var i = 0; i < 5; i++) {
      let dd = abs(ang - marks[i]) * 0.017453 * rl;
      c = put(c, AB_W, (1.0 - smoothstep(0.007, 0.007 + aa, dd)) * step(rl, select(0.68, 0.72, i == 2 || i == 4)));
    }
  }
  c = put(c, AB_W, aa_fill(tri350(q, vec2f(-0.05, 0.74), vec2f(0.05, 0.74), vec2f(0.0, 0.64)), aa));
  c = put(c, AB_Y, aa_fill(tri350(r, vec2f(-0.05, 0.53), vec2f(0.05, 0.53), vec2f(0.0, 0.61)), aa));
  // the aircraft symbol
  let w = vec2f(abs(q.x), q.y);
  let sym = min(sd_box(w, vec2f(0.30, 0.0), vec2f(0.12, 0.022)), sd_box(q, vec2f(0.0), vec2f(0.03, 0.03)));
  c = put(c, vec3f(0.0), aa_fill(sym - 0.012, aa));
  c = put(c, AB_Y, aa_fill(sym, aa));
  // the tapes
  let ias = max(P0.x, 30.0);
  let alt = P0.y;
  if (q.x < -0.56) {
    c = mix(c, vec3f(0.05), 0.85);
    let sv = ias + q.y / 0.010;
    let t10 = round(sv / 10.0) * 10.0;
    if (t10 >= 30.0) { c = put(c, AB_W, seg_line(q, vec2f(-0.64, (t10 - ias) * 0.010), vec2f(-0.57, (t10 - ias) * 0.010), 0.006, aa)); }
    let t20 = round(sv / 20.0) * 20.0;
    if (t20 >= 40.0) { c = num350(c, q, vec2f(-0.69, (t20 - ias) * 0.010), t20, 0u, 1u, 0.11, aa, AB_W, 1.0); }
  }
  if (q.x > 0.52) {
    c = mix(c, vec3f(0.05), 0.85);
    let av = alt + q.y / 0.0012;
    let t1 = round(av / 100.0) * 100.0;
    c = put(c, AB_W, seg_line(q, vec2f(0.53, (t1 - alt) * 0.0012), vec2f(0.59, (t1 - alt) * 0.0012), 0.006, aa));
    let t5 = round(av / 500.0) * 500.0;
    c = num350(c, q, vec2f(0.98, (t5 - alt) * 0.0012), t5, 0u, 1u, 0.10, aa, AB_W, 1.0);
  }
  // the readouts, yellow-framed, and the baro
  for (var si = 0; si < 2; si++) {
    let s = f32(si) * 2.0 - 1.0;
    let b = sd_box(q, vec2f(s * 0.76, 0.0), vec2f(0.24, 0.09));
    if (b < 0.0) { c = vec3f(0.0); T350.on = false; }
    c = put(c, AB_Y, aa_line(b, 0.008, aa));
  }
  c = num350(c, q, vec2f(-0.56, 0.0), round(P0.x), 0u, 3u, 0.13, aa, AB_W, 1.0);
  c = num350(c, q, vec2f(0.98, 0.0), round(alt / 10.0) * 10.0, 0u, 1u, 0.12, aa, AB_W, 1.0);
  let qb = sd_box(q, vec2f(0.0, -0.86), vec2f(0.30, 0.10));
  if (qb < 0.0) { c = vec3f(0.0); T350.on = false; }
  let qnh = G.cockpit[0].x / 2.9529983;
  if (abs(qnh - 1013.0) < 0.6) { c = txt350(c, q, vec2f(0.0, -0.86), S_STD, 0.12, aa, AB_C, 0.0); }
  else { c = num350(c, q, vec2f(0.0, -0.86), round(qnh), 0u, 4u, 0.12, aa, AB_C, 0.0); }
  return c;
}

// ---------------------------------------------------------------- the A320's own pages

// One of the engine dials of the A320's E/WD: an arc round o, the value t
// (0..1 of the scale), its readout under the needle's hub, a red or amber mark at m.
fn dial320(c0: vec3f, q: vec2f, o: vec2f, r: f32, t: f32, m: f32, v: f32, dec: u32, on: bool, aa: f32) -> vec3f {
  var c = c0;
  let d = q - o;
  let a0 = -2.0;
  let a1 = 1.35;
  let a = atan2(d.x, d.y);
  let rl = length(d);
  if (a > a0 && a < a1) { c = put(c, AB_W, aa_line(rl - r, 0.006, aa)); }
  if (a > a0 + (a1 - a0) * m && a < a1) { c = put(c, AB_R, aa_line(rl - r, 0.012, aa)); }
  for (var i = 0; i < 4; i++) {
    let k = a0 + (a1 - a0) * (0.4 + 0.2 * f32(i));
    let u = vec2f(sin(k), cos(k));
    c = put(c, AB_W, seg_line(q, o + u * (r - 0.03), o + u * r, 0.005, aa));
  }
  if (on) {
    let k = a0 + (a1 - a0) * clamp(t, 0.0, 1.05);
    let u = vec2f(sin(k), cos(k));
    c = put(c, AB_G, seg_line(q, o + u * 0.06, o + u * (r + 0.02), 0.009, aa));
  }
  let b = sd_box(q, o + vec2f(0.08, -0.07), vec2f(0.125, 0.050));
  if (b < 0.0) { c = vec3f(0.0); T350.on = false; }
  c = put(c, AB_GREY, aa_line(b, 0.004, aa));
  return num350(c, q, o + vec2f(0.185, -0.07), v, dec, 1u, 0.075, aa, AB_G, 1.0);
}

// The E/WD (a square unit, q -1..1): N1 and EGT dials, N2 and fuel flow, the
// thrust limit, the fuel on board and the slats and flaps; under the line
// the warnings and cautions (left) and the memos (right), as ecam350's.
fn ewd320(q: vec2f, aa: f32) -> vec3f {
  var c = vec3f(0.0);
  let C16 = G.cockpit[16];
  let fl = fl350();
  let on = (fl & 1u) != 0u || O.params[2].x > 0.05;
  let n1 = O.params[2].x * 100.0;
  let egt = O.params[2].y;
  let s = select(1.0, -1.0, q.x < -0.28);
  let ox = -0.28 + s * 0.40;
  if (q.y > 0.56) { c = dial320(c, q, vec2f(ox, 0.70), 0.19, n1 / 110.0, 0.945, round(n1 * 10.0) / 10.0, 1u, on, aa); }
  else if (q.y > 0.15) { c = dial320(c, q, vec2f(ox, 0.31), 0.17, egt / 1200.0, 0.90, round(egt), 0u, on, aa); }
  c = txt350(c, q, vec2f(-0.28, 0.76), S_N1, 0.070, aa, AB_W, 0.0);
  c = txt350(c, q, vec2f(-0.28, 0.67), S_PCT, 0.055, aa, AB_C, 0.0);
  c = txt350(c, q, vec2f(-0.28, 0.37), S_EGT, 0.070, aa, AB_W, 0.0);
  c = txt350(c, q, vec2f(-0.28, 0.28), S_DEGC, 0.055, aa, AB_C, 0.0);
  c = txt350(c, q, vec2f(-0.28, 0.09), S_N2, 0.060, aa, AB_W, 0.0);
  c = num350(c, q, vec2f(ox + 0.12, 0.09), G.cockpit[21].y, 1u, 1u, 0.075, aa, AB_G, 1.0);
  c = txt350(c, q, vec2f(-0.28, -0.03), S_FF, 0.060, aa, AB_W, 0.0);
  c = txt350(c, q, vec2f(-0.28, -0.11), S_KG_H, 0.045, aa, AB_C, 0.0);
  c = num350(c, q, vec2f(ox + 0.12, -0.03), round(O.params[2].z / 10.0) * 10.0, 0u, 1u, 0.075, aa, AB_G, 1.0);
  // the thrust limit
  c = txt350(c, q, vec2f(0.62, 0.88), select(S_CLB, S_TOGA, C16.w < 1.5), 0.075, aa, AB_C, 1.0);
  c = num350(c, q, vec2f(0.88, 0.88), C16.z, 1u, 1u, 0.075, aa, AB_G, 1.0);
  c = txt350(c, q, vec2f(0.90, 0.88), S_PCT, 0.055, aa, AB_C, -1.0);
  // the fuel on board
  c = txt350(c, q, vec2f(-0.95, -0.28), S_FOB, 0.070, aa, AB_W, -1.0);
  c = num350(c, q, vec2f(-0.28, -0.28), round(O.params[2].w / 20.0) * 20.0, 0u, 1u, 0.080, aa, AB_G, 1.0);
  c = txt350(c, q, vec2f(-0.22, -0.28), S_KG, 0.060, aa, AB_C, -1.0);
  // the slats and flaps
  let code = u32(G.cockpit[17].y + 0.5);
  let conf = code % 10u;
  let w = vec2f(0.58, 0.02);
  c = put(c, AB_W, aa_line(max(length((q - w) * vec2f(1.0, 2.6)) - 0.12, w.y - 0.006 - q.y), 0.005, aa));
  if (conf > 0u || G.cockpit[17].z > 0.01 || G.cockpit[17].w > 0.01) {
    let sa = w + vec2f(-0.14, -0.01);
    let fa = w + vec2f(0.14, -0.01);
    let sd = vec2f(-0.18, -0.11);
    let fd = vec2f(0.20, -0.13);
    let ft = array<f32, 4>(0.33, 0.52, 0.755, 1.0);
    for (var i = 0; i < 4; i++) {
      c = put(c, AB_W, aa_fill(length(q - fa - fd * ft[i]) - 0.008, aa));
      if (i > 0) { c = put(c, AB_W, aa_fill(length(q - sa - sd * array<f32, 4>(0.0, 0.67, 0.81, 1.0)[i]) - 0.008, aa)); }
    }
    let st = G.cockpit[17].z * select(select(0.67, 0.81, conf == 3u || conf == 4u), 1.0, conf == 5u);
    c = put(c, AB_G, aa_fill(arrow350(q, sa + sd * st, normalize(vec2f(0.11, -0.18)), 0.026, 0.045), aa));
    c = put(c, AB_G, aa_fill(arrow350(q, fa + fd * G.cockpit[17].w, normalize(vec2f(0.13, 0.20)), 0.026, 0.045), aa));
    c = txt350(c, q, vec2f(0.28, 0.06), S_S, 0.060, aa, AB_W, 0.0);
    c = txt350(c, q, vec2f(0.90, 0.06), S_F, 0.060, aa, AB_W, 0.0);
    let names = array<u32, 6>(S_0, S_1, S_1_F, S_2, S_3, S_FULL);
    c = txt350(c, q, vec2f(0.58, -0.22), names[min(conf, 5u)], 0.075, aa, select(AB_G, AB_C, code >= 10u), 0.0);
  }
  c = put(c, AB_W, seg_line(q, vec2f(-0.96, -0.39), vec2f(0.28, -0.39), 0.005, aa));
  c = put(c, AB_W, seg_line(q, vec2f(0.52, -0.39), vec2f(0.96, -0.39), 0.005, aa));
  c = put(c, AB_W, seg_line(q, vec2f(0.40, -0.43), vec2f(0.40, -0.95), 0.005, aa));
  var y = -0.49;
  if (master350().x > 0.5) {
    if (gear_warn350()) { c = txt350(c, q, vec2f(-0.95, y), S_GEAR_NOT_DOWN, 0.075, aa, AB_R, -1.0); y -= 0.12; }
    if (stall350()) { c = txt350(c, q, vec2f(-0.95, y), S_STALL, 0.075, aa, AB_R, -1.0); y -= 0.12; }
  }
  if (eng_caut350()) { c = txt350(c, q, vec2f(-0.95, y), S_ENG_1_2_FAIL, 0.075, aa, AB_A, -1.0); y -= 0.12; }
  if (fuel_caut350()) { c = txt350(c, q, vec2f(-0.95, y), S_FUEL_LO_LEVEL, 0.075, aa, AB_A, -1.0); y -= 0.12; }
  if (sbrk_caut350()) { c = txt350(c, q, vec2f(-0.95, y), S_SPEEDBRAKE_EXT, 0.075, aa, AB_A, -1.0); y -= 0.12; }
  if (y > -0.5) { c = txt350(c, q, vec2f(-0.95, y), S_SEAT_BELTS, 0.070, aa, AB_G, -1.0); }
  var m = -0.49;
  if ((fl & 32u) != 0u) { c = txt350(c, q, vec2f(0.46, m), S_PARK_BRK, 0.070, aa, AB_G, -1.0); m -= 0.12; }
  if ((fl & 2u) != 0u) { c = txt350(c, q, vec2f(0.46, m), S_IGNITION, 0.070, aa, AB_G, -1.0); m -= 0.12; }
  if (G.cockpit[9].z > 0.02) { c = txt350(c, q, vec2f(0.46, m), S_SPEED_BRK, 0.070, aa, AB_G, -1.0); m -= 0.12; }
  if (O.params[5].w > 0.5) { c = txt350(c, q, vec2f(0.46, m), S_LDG_LT, 0.070, aa, AB_G, -1.0); }
  return c;
}

// An MCDU's PROG page (its keys are decorative): live GS, IAS, FOB and UTC. w: x -1.3..1.3, y -1..1.
fn mcdu320(w: vec2f, aa: f32) -> vec3f {
  var c = vec3f(0.005, 0.008, 0.010);
  c = txt350(c, w, vec2f(0.0, 0.86), S_PROGRESS, 0.12, aa, AB_W, 0.0);
  let labels = array<u32, 4>(S_GS, S_IAS, S_FOB, S_UTC);
  let vals = array<f32, 4>(round(O.params[3].y), round(O.params[0].x), round(O.params[2].w / 100.0) / 10.0, floor(O.params[4].y / 3600.0) * 100.0 + floor((O.params[4].y % 3600.0) / 60.0));
  let i = clamp(i32(floor((0.72 - w.y) / 0.36)), 0, 3);
  let y = 0.60 - f32(i) * 0.36;
  c = txt350(c, w, vec2f(-1.2, y), labels[i], 0.10, aa, AB_W, -1.0);
  return num350(c, w, vec2f(1.2, y - 0.10), vals[i], select(0u, 1u, i == 2), select(1u, 4u, i == 3), 0.13, aa, select(AB_G, AB_C, i == 2), 1.0);
}

// ---------------------------------------------------------------- the dispatcher

fn display350(id0: u32, uv: vec2f, px: f32) -> vec3f {
  if (!powered350()) { return vec3f(0.0); }
  var id = id0;
  T350.on = false;
  let C8 = G.cockpit[8];
  let bits = ap350();
  let pu = max(px, 0.003);
  var s = uv * vec2f(1.5, 1.0);
  var aa = max(px * 0.9, 0.0025);
  var c = vec3f(0.0);
  if (a320()) {
    // The A320's square units: the A350's PFD and ND without their lower
    // bands, the ECAM's SD page and permanent data.
    switch id0 {
      case 100u, 104u: { s = vec2f(uv.x * 0.75 - 0.75, uv.y * 0.75 + 0.25); id = 101u; aa = max(px * 0.7, 0.002); }
      case 101u, 103u: { s = vec2f(uv.x * 0.75 + 0.75, uv.y * 0.75 + 0.25); id = 101u; aa = max(px * 0.7, 0.002); }
      case 102u: { return text350(ewd320(uv, max(px * 0.9, 0.004))); }
      case 105u: {
        s = vec2f(uv.x * 0.70 - 0.79, select(0.47 - (1.0 - uv.y) * 0.70, -0.565 - (-0.45 - uv.y) * 0.70, uv.y < -0.44));
        id = 102u;
        aa = max(px * 0.65, 0.002);
      }
      case 113u: { return text350(mcdu320(uv * vec2f(1.3, 1.0), max(px * 1.5, 0.008))); }
      default: {}
    }
  }
  switch id {
    // The inner DUs: the captain's PFD left, ND right; the F/O's ND left, PFD right.
    case 101u, 103u: {
      let left = s.x < 0.0;
      let q = s - vec2f(select(0.75, -0.75, left), 0.0);
      if (left == (id == 101u)) { c = pfd350(q, aa); } else { c = nd350(q, aa); }
      c = put(c, AB_GREY * 0.6, aa_line(s.x, 0.003, aa));
    }
    case 102u: { c = ecam350(s, aa); }
    case 100u, 104u: { c = ois350(s, aa); }
    case 105u: {
      let left = s.x < 0.0;
      c = mfd350(s - vec2f(select(0.75, -0.75, left), 0.0), aa, select(2u, 1u, left));
      c = put(c, vec3f(0.0), aa_line(s.x, 0.006, aa));
    }
    case 106u: { c = sfd350(uv, max(px * 2.0, 0.008)); }
    // The FCU's windows: white LCD digits, the small labels above them.
    case 107u: {
      let w = uv * vec2f(4.0, 1.0);
      c = txt350(c, w, vec2f(-2.3, 0.55), S_SPD, 0.36, pu * 4.0, AB_W * 0.8, 0.0);
      c = txt350(c, w, vec2f(1.0, 0.55), S_HDG, 0.36, pu * 4.0, AB_W * 0.8, 0.0);
      // Dashes and the managed dot where the FMS would steer: the speed with
      // none selected, the heading once LOC (or APPR) has the localizer.
      let dot = aa_fill(length(w - vec2f(select(-0.35, 3.05, w.x > 0.0), -0.25)) - 0.13, pu * 4.0);
      if (C8.w < 1.0) {
        c = txt350(c, w, vec2f(-1.8, -0.25), S____, 1.0, pu * 4.0, AB_W, 0.0);
        if (w.x < 0.0) { c = put(c, AB_W, dot); }
      } else { c = num350(c, w, vec2f(-1.8, -0.25), round(C8.w), 0u, 3u, 1.0, pu * 4.0, AB_W, 0.0); }
      if ((bits & 24u) != 0u && (bits & 256u) != 0u) {
        c = txt350(c, w, vec2f(1.6, -0.25), S____, 1.0, pu * 4.0, AB_W, 0.0);
        if (w.x > 0.0) { c = put(c, AB_W, dot); }
      } else { c = num350(c, w, vec2f(1.6, -0.25), (round(C8.y) + 360.0) % 360.0, 0u, 3u, 1.0, pu * 4.0, AB_W, 0.0); }
    }
    case 108u: {
      let w = uv * vec2f(4.17, 1.0);
      c = txt350(c, w, vec2f(-2.4, 0.55), S_ALT, 0.36, pu * 4.0, AB_W * 0.8, 0.0);
      c = txt350(c, w, vec2f(1.8, 0.55), S_V_S, 0.36, pu * 4.0, AB_W * 0.8, 0.0);
      c = num350(c, w, vec2f(-1.4, -0.25), round(C8.z / 100.0) * 100.0, 0u, 5u, 1.0, pu * 4.0, AB_W, 0.0);
      if ((bits & 224u) == 64u) {
        let v = G.cockpit[9].x;
        c = num350(c, w, vec2f(2.3, -0.25), round(abs(v) / 100.0) * 100.0, 0u, 4u, 0.9, pu * 4.0, AB_W, 0.0);
        c = put(c, AB_W, seg_line(w, vec2f(0.62, -0.25), vec2f(0.98, -0.25), 0.07, pu * 4.0));
        if (v >= 0.0) { c = put(c, AB_W, seg_line(w, vec2f(0.8, -0.43), vec2f(0.8, -0.07), 0.07, pu * 4.0)); }
      } else {
        c = txt350(c, w, vec2f(2.2, -0.25), S______, 0.9, pu * 4.0, AB_W, 0.0);
      }
    }
    // The EFIS CPs' baro windows: STD, or the QNH in hPa.
    case 109u, 110u: {
      let w = uv * vec2f(2.2, 1.0);
      let qnh = G.cockpit[0].x / 2.9529983;
      if (abs(qnh - 1013.0) < 0.6) { c = txt350(c, w, vec2f(0.0), S_STD, 1.1, pu * 2.2, AB_W, 0.0); }
      else { c = num350(c, w, vec2f(0.0), round(qnh), 0u, 4u, 1.1, pu * 2.2, AB_W, 0.0); }
    }
    // The RMPs: VHF 1 and 2 active, VHF 3 on DATA (representative, as P1 shows).
    case 111u, 112u, 113u: {
      let w = uv * vec2f(2.0, 1.0);
      c = txt350(c, w, vec2f(-1.85, 0.55), S_121_700, 0.34, pu * 2.0, AB_W, -1.0);
      c = txt350(c, w, vec2f(1.85, 0.55), S_VHF1, 0.28, pu * 2.0, AB_G, 1.0);
      c = txt350(c, w, vec2f(-1.85, 0.0), S_121_500, 0.34, pu * 2.0, AB_W, -1.0);
      c = txt350(c, w, vec2f(1.85, 0.0), S_VHF2, 0.28, pu * 2.0, AB_G, 1.0);
      c = txt350(c, w, vec2f(-1.85, -0.55), S_DATA, 0.34, pu * 2.0, AB_W, -1.0);
      c = txt350(c, w, vec2f(1.85, -0.55), S_VHF3, 0.28, pu * 2.0, AB_G, 1.0);
    }
    default: {
      // The FCU's mode lights (120 + k): AP1, AP2, A/THR, LOC, APPR, FD, FD.
      if (id >= 120u && id < 127u) {
        let k = id - 120u;
        let ap = (bits & 1u) != 0u;
        var lit = false;
        switch k {
          case 0u, 1u: { lit = ap; }
          case 2u: { lit = (bits & 2u) != 0u; }
          case 3u: { lit = ap && (bits & 28u) == 8u; }
          case 4u: { lit = ap && (bits & 28u) == 16u; }
          default: { lit = true; }
        }
        c = select(vec3f(0.0), vec3f(0.25, 1.0, 0.35) * 0.9, lit);
      }
    }
  }
  return text350(c);
}
