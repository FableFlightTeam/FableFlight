// The A380's flight deck (aircraft/a380/deck.rs): what its eight display
// units, the OITs, the ISIS, the clock, the FCU, RMP and EFIS windows and
// the pushbuttons' lit legends show, in Airbus's symbology and colours, from
// the simulated state. Appended to plane.wgsl after deck747.wgsl, pit18.wgsl,
// deck650.wgsl, deck350.wgsl and skin320.wgsl (its colours are AB380_*, apart
// from deck350.wgsl's AB_*), whose text and drawing helpers it uses (str_at, num_at,
// rtext, aa_fill, aa_line, sd_box, seg_line, put); the strings are
// b747::deck::STRINGS.
//
// What each shows:
// - PFD (portrait): the FMA across the top (A/THR SPEED; the vertical mode
//   ALT, ALT*, V/S with its target, G/S, armed modes in blue; HDG, NAV or LOC
//   and armed LOC; AP1, 1 FD 2, A/THR), the attitude (blue sky, brown
//   ground, pitch scale every 2.5 deg, the bank scale with its index and the
//   slip index, the yellow aircraft symbol, the FD bars computed here from
//   the autopilot's targets), the grey speed scale (ticks every 10 kt, the
//   trend arrow, the VMAX barber pole, the VLS strip in flight, the selected
//   speed in blue), Mach under it, the altitude scale (the yellow window with
//   the green altitude, the selected altitude in blue, the ground reference
//   from the radio altitude), the V/S scale and needle, the heading scale with
//   the selected heading, the radio altitude under the attitude below 2,500
//   ft, the LOC and G/S deviation scales on an ILS, the baro setting (QNH,
//   hPa) under the altitude scale, the LS frequency.
// - ND (portrait): ARC mode, 40 NM, heading up: the compass arc, the
//   lubber line, the selected heading, the range ring, the tuned NAV station
//   (cyan) with its course and the VORs near by (white), GS and TAS, the
//   tuned frequency; under it the A380's vertical display: the altitude
//   scale, the aircraft on its flight path angle and the ground (the
//   altitude less the radio altitude, flat).
// - E/WD: for each of the four engines THR (%), N1 (%) and EGT dials, N2,
//   N3 and fuel flow; FOB; the slat / flap indication (the slats' and the
//   flaps' own positions) with the lever's CONF (1, 1+F, 2, 3, FULL; blue
//   while the surfaces run, green once there); the warnings (red) and cautions (amber) on the left of its lower
//   part, the memos (green) on the right.
// - SD: the page the flight phase calls (the A380 picks them as other
//   Airbuses do): DOOR at the gate with the engines stopped, ENG while
//   starting, WHEEL on the ground and with the gear down, CRUISE in flight;
//   the permanent data (TAT, SAT, the time) along the bottom.
// - MFDs: an FMS ACTIVE / F-PLN page (made-up flight plan, live time).
//   OITs: an OIS menu (made-up documents). ISIS: attitude, speed, altitude,
//   baro. Clock: the local time (the simulator's), chrono and ET dashes.
// - FCU windows: the autopilot's speed, heading, altitude and V/S targets.
//   RMPs: VHF 1 (made-up) and the tuned NAV frequency. Rudder trim 0.0.
//   BODY ACCU: charged (not simulated). Gear lights: green down and locked,
//   red UNLK in transit. Lit legends: `lit380`.
//
// Sources and conventions: the FlyByWire A380X briefing and Airbus's
// A320-family symbology (colours: green active / measured, blue (cyan)
// selected and armed, magenta managed, amber caution, red warning, yellow
// the aircraft's references, white scales); photographs of A380 displays for
// the layout. Simplified: one engine state feeds all four engines (they read
// alike); THR is derived from N1, N2 and N3 from N1, and the EGT, oil and
// brake temperatures are estimates; VLS is 1.23 x the flight model's 1 g
// stall speed at the weight and configuration (a380/deck.rs `vls_kt`, no
// buffet margin at height); VFE follows the slats and flaps where they are
// (263 kt with the slats out, then by flap angle); no FMS (the flight plan is made up, the speed
// and altitude targets are the simulator autopilot's selected ones); the
// ND's terrain is flat; the PFD's lower area shows only what an A320 PFD
// shows there (the LS data and baro), since no source found describes the
// A380's; everything is dark while the bus is unpowered but the clock (on
// the hot battery bus).
//
// Interface:
// - `display380(id, uv, px)` from plane.wgsl for every `mat::DISPLAY` quad
//   of the A380's; it returns the emitted colour. Only in the shader
//   specialised to the A380 (plane.wgsl `case 14u`, `KIND == 15u`), which
//   draws its displays (render.rs `OWN_DISPLAYS`): not in the generic one,
//   which draws every other cockpit's. ids: a380
//   deck.rs `screen::*`; 100000 and up a lit legend: 100000 + 128 x string
//   + 5 x condition + colour (deck.rs `lit`).
// - uv -1..1 across and up each screen; the display units are 0.749 wide
//   for 1 tall, so `uv * vec2f(0.749, 1.0)` is square.
// - Data: O.params (main.rs `instruments`), G.cockpit rows 0-3 and 8-11
//   (common.wgsl; row 0's w and row 2's x carry the A380's own VLS and flap
//   lever / slats, a380/deck.rs `globals`), G.nav.

// The A380's limits (a380/flight.rs; the test `shader_knows_the_limits` checks them).
const VMO380 = 340.0;
const MMO380 = 0.89;
const VLE380 = 250.0;
const VLEM380 = 0.55;
// VFE with the slats out (CONF 1), and by flap angle (deg, kt): CONF 1+F, 2, 3, FULL.
const VFE1_380 = 263.0;
const VFE380 = array<vec2f, 4>(vec2f(8.0, 222.0), vec2f(17.0, 220.0), vec2f(26.0, 196.0), vec2f(32.0, 182.0));
// The flap angle (deg) at each of the flap lever's notches: 0, 1, 1+F, 2, 3, FULL.
const FLAP380 = array<f32, 6>(0.0, 0.0, 8.0, 17.0, 26.0, 32.0);
// The display units' shape: width over height.
const DU380 = 0.749;

const AB380_W = vec3f(0.93, 0.94, 0.95);
const AB380_G = vec3f(0.12, 1.0, 0.25);
const AB380_C = vec3f(0.18, 0.80, 1.0);
const AB380_M = vec3f(1.0, 0.25, 1.0);
const AB380_A = vec3f(1.0, 0.60, 0.04);
const AB380_R = vec3f(1.0, 0.10, 0.06);
const AB380_Y = vec3f(1.0, 0.92, 0.10);
const AB380_GREY = vec3f(0.22, 0.24, 0.27);
const AB380_SKY = vec3f(0.02, 0.36, 0.85);
const AB380_GND = vec3f(0.50, 0.26, 0.06);

fn bits380() -> u32 { return u32(G.cockpit[8].x + 0.5); }
fn flags380() -> u32 { return u32(G.cockpit[10].y + 0.5); }
fn ground380() -> bool { return (flags380() & 16u) != 0u; }
fn running380() -> bool { return (flags380() & 1u) != 0u; }
fn starting380() -> bool { return (flags380() & 2u) != 0u; }
fn tri380(p: vec2f, a: vec2f, b: vec2f, c: vec2f) -> f32 { return sd_poly(p, array<vec2f, 5>(a, b, c, a, a), 3); }
// The flap lever's notch (0 .. 5) and the slats' extension (0..1): a380/deck.rs `globals`.
fn lever380() -> f32 { return floor(G.cockpit[2].x); }
fn slats380() -> f32 { return sat((G.cockpit[2].x - lever380()) * 2.0); }

// The lowest VFE / VLE / VMO / MMO limit with the slats, flaps and gear where they are (kt, IAS).
fn vmax380() -> f32 {
  let P0 = O.params[0];
  let P3 = O.params[3];
  let P4 = O.params[4];
  var v = VMO380;
  if (P3.x > 0.2) { v = min(v, P0.x * MMO380 / P3.x); }
  if (P4.z > 0.05) {
    v = min(v, VLE380);
    if (P3.x > 0.2) { v = min(v, P0.x * VLEM380 / P3.x); }
  }
  if (slats380() > 0.02) { v = min(v, VFE1_380); }
  for (var i = 0; i < 4; i++) {
    if (P4.w > VFE380[i].x - 1.0) { v = min(v, VFE380[i].y); }
  }
  return v;
}
// VLS: 1.23 x the 1 g stall speed at this weight and configuration (kt, IAS;
// a380/deck.rs `vls_kt`).
fn vls380() -> f32 {
  return G.cockpit[0].w;
}

// The warnings and cautions (the E/WD's list and the master lights):
// x the red ones, y the amber ones, as bit sets.
//  red 1: L/G GEAR NOT DOWN (gear not down and locked below 750 ft RA with
//         CONF 3 or FULL, or at idle); 2: CONFIG (take-off thrust on the
//         ground with the park brake set, CONF 0 or the speed brake out);
//         4: ALL ENG FAIL (in flight, none running).
//  amber 1: FUEL LO LVL (under 15 t); 2: SPD BRK (out with CONF 3 or FULL).
fn alerts380() -> vec2u {
  let P2 = O.params[2];
  let P3 = O.params[3];
  let P4 = O.params[4];
  let fl = flags380();
  let gnd = (fl & 16u) != 0u;
  var red = 0u;
  var amb = 0u;
  if (!gnd && P4.z < 0.99 && P3.z < 750.0 && (P4.w > 25.0 || P4.x < 0.05)) { red |= 1u; }
  if (gnd && P4.x > 0.75 && ((fl & 32u) != 0u || P4.w < 1.0 || G.cockpit[9].z > 0.05)) { red |= 2u; }
  if (!gnd && (fl & 1u) == 0u) { red |= 4u; }
  if (P2.w < 15000.0) { amb |= 1u; }
  if (!gnd && G.cockpit[9].z > 0.05 && P4.w > 25.0) { amb |= 2u; }
  return vec2u(red, amb);
}
fn master380() -> vec2f {
  if (G.cockpit[2].z < 0.5) { return vec2f(0.0); }
  let a = alerts380();
  return vec2f(select(0.0, 1.0, a.x != 0u), select(0.0, 1.0, a.y != 0u));
}

// ---------------------------------------------------------------- lit legends

// Whether condition c (a380 deck.rs `lit`) holds.
fn lit_on380(c: u32) -> bool {
  let b = bits380();
  let ap = (b & 1u) != 0u;
  switch c {
    case 1u: { return true; }
    case 2u: { return ap; }
    case 3u: { return (b & 2u) != 0u; }
    case 4u: { return ap && (b & 24u) != 0u; }
    case 5u: { return ap && (b & 16u) != 0u; }
    case 6u: { return ap && (b & 224u) == 32u; }
    case 7u: { return ap && (b & 224u) == 64u; }
    case 8u: { return running380(); }
    case 9u: { return starting380(); }
    case 10u: { return master380().x > 0.5; }
    case 11u: { return master380().y > 0.5; }
    case 12u: { return (flags380() & 32u) != 0u; }
    default: { return false; }
  }
}
fn lit380(code: u32, s: u32, uv: vec2f, px: f32) -> vec3f {
  let cond = code / 5u;
  let k = code % 5u;
  var col = AB380_W;
  if (k == 1u) { col = AB380_A; }
  if (k == 2u) { col = AB380_C; }
  if (k == 3u) { col = AB380_G; }
  if (k == 4u) { col = AB380_R; }
  let q = uv * vec2f(2.2, 1.0);
  let aa = max(px * 1.6, 0.03);
  var a = 0.0;
  if (s == 0u) {
    // The AFS CP's three short bars.
    for (var i = -1; i <= 1; i++) { a = max(a, aa_fill(sd_box(q, vec2f(f32(i) * 0.62, 0.0), vec2f(0.24, 0.30)), aa)); }
  } else {
    let n = f32(str_len(s));
    let h = min(1.25, 3.9 / max((n * 1.45 - 0.45) * 0.5, 0.5));
    a = str_at(q, vec2f(0.0), s, h, aa, 0.0);
  }
  let on = G.cockpit[2].z > 0.5 && lit_on380(cond);
  return col * a * select(0.010, 1.0, on);
}

// ---------------------------------------------------------------- PFD

fn fma_cell380(c0: vec3f, p: vec2f, x: f32, y: f32, s: u32, col: vec3f, aa: f32) -> vec3f {
  if (s == 0u) { return c0; }
  return put(c0, col, str_at(p, vec2f(x, y), s, 0.050, aa, 0.0));
}

fn pfd380(p: vec2f, aa: f32) -> vec3f {
  let P0 = O.params[0];
  let P1 = O.params[1];
  let P3 = O.params[3];
  let C8 = G.cockpit[8];
  let C9 = G.cockpit[9];
  let b = bits380();
  let ap = (b & 1u) != 0u;
  let ias = P0.x;
  let alt = P0.y;
  let vs = P0.z;
  let hdg = P0.w;
  let pitch = P1.x;
  let bank = P1.y;
  var c = vec3f(0.0);
  let ac = vec2f(0.0, 0.18);
  let k = 0.0185;
  // The attitude: inside its rounded window.
  let win = sd_box(p - ac, vec2f(0.0), vec2f(0.29, 0.50)) - 0.03;
  if (win < 0.0) {
    let q = rot2(p - ac, rad(bank));
    let hy = q.y + pitch * k;
    c = select(AB380_GND, AB380_SKY, hy > 0.0);
    c = put(c, AB380_W, aa_line(hy, 0.004, aa));
    // The pitch scale: 2.5 deg ticks, 10 deg numbered.
    let rel = q.y / k + pitch;
    let st = round(rel / 2.5) * 2.5;
    if (abs(st) > 0.1 && abs(st) <= 80.0 && abs(q.x) < 0.2) {
      let ten = abs(st % 10.0) < 0.1;
      let five = abs(st % 5.0) < 0.1;
      let hw = select(select(0.025, 0.05, five), 0.10, ten);
      c = put(c, AB380_W, aa_line((rel - st) * k, 0.0035, aa) * step(abs(q.x), hw));
      if (ten) {
        let y = (st - pitch) * k;
        c = put(c, AB380_W, max(num_at(q, vec2f(-hw - 0.04, y), abs(st), 0u, 1u, 0.035, aa, 0.0), num_at(q, vec2f(hw + 0.04, y), abs(st), 0u, 1u, 0.035, aa, 0.0)));
      }
    }
    // The heading ticks along the horizon (every 10 deg).
    let hx = q.x / (k * 1.0) + hdg;
    let ht = round(hx / 10.0) * 10.0;
    c = put(c, AB380_W, aa_line((hx - ht) * k, 0.003, aa) * step(abs(hy), 0.012) * step(0.0, hy));
    // The FD bars (green), from the autopilot's targets.
    if (ap || (G.cockpit[2].z > 0.5 && !ground380())) {
      let herr = clamp(((C8.y - hdg + 540.0) % 360.0 - 180.0) * 0.4, -25.0, 25.0);
      let roll_cmd = clamp((herr - bank) * 0.004, -0.12, 0.12);
      var vs_t = C9.x;
      if ((b & 224u) == 32u) { vs_t = clamp((C8.z - alt) * 2.0, -1500.0, 1500.0); }
      let pitch_cmd = clamp((vs_t - vs) * 0.00005, -0.12, 0.12);
      if (ap) {
        c = put(c, AB380_G, aa_line(p.x - ac.x - roll_cmd, 0.005, aa) * step(abs(p.y - ac.y), 0.15));
        c = put(c, AB380_G, aa_line(p.y - ac.y - pitch_cmd, 0.005, aa) * step(abs(p.x - ac.x), 0.15));
      }
    }
  }
  // The window's edge.
  c = put(c, vec3f(0.0), aa_line(win - 0.004, 0.004, aa));
  // The bank scale and its index, the slip index.
  let r = p - ac;
  let rl = length(r);
  let ang = atan2(r.x, r.y);
  for (var i = 0; i < 9; i++) {
    let a = rad(array<f32, 9>(-45.0, -30.0, -20.0, -10.0, 0.0, 10.0, 20.0, 30.0, 45.0)[i]);
    let d = abs(ang - a) * rl;
    let long = select(0.025, 0.04, abs(a) > 0.5 || abs(a) < 0.01);
    c = put(c, AB380_W, aa_line(d, 0.004, aa) * step(0.47, rl) * step(rl, 0.47 + long));
  }
  c = put(c, AB380_W, aa_line(rl - 0.47, 0.003, aa) * step(abs(ang), rad(46.0)));
  let ri = rot2(r, -rad(bank));
  c = put(c, AB380_Y, aa_fill(tri380(ri, vec2f(0.0, 0.468), vec2f(-0.022, 0.43), vec2f(0.022, 0.43)), aa));
  let slip = clamp(P1.w * 0.02, -0.04, 0.04);
  c = put(c, AB380_Y, aa_fill(sd_box(ri, vec2f(slip, 0.415), vec2f(0.022, 0.008)), aa));
  // The aircraft symbol: the two wings and the centre square, yellow outlined in black.
  for (var s = -1.0; s <= 1.0; s += 2.0) {
    let wb = sd_box(p - ac, vec2f(s * 0.14, 0.0), vec2f(0.06, 0.008));
    let wt = sd_box(p - ac, vec2f(s * 0.087, -0.018), vec2f(0.008, 0.020));
    c = put(c, vec3f(0.0), aa_fill(min(wb, wt) - 0.004, aa));
    c = put(c, AB380_Y, aa_fill(min(wb, wt), aa));
  }
  c = put(c, vec3f(0.0), aa_fill(sd_box(p - ac, vec2f(0.0), vec2f(0.012)), aa));
  c = put(c, AB380_Y, aa_line(sd_box(p - ac, vec2f(0.0), vec2f(0.009)), 0.003, aa));
  // The radio altitude, under the attitude, below 2,500 ft.
  let ra = P3.z;
  if (ra < 2500.0 && !ground380()) {
    let rv = select(round(ra / 10.0) * 10.0, round(ra), ra < 50.0);
    c = put(c, select(AB380_G, AB380_A, ra < 400.0), num_at(p, ac + vec2f(0.0, -0.32), rv, 0u, 1u, 0.055, aa, 0.0));
  }

  // The speed scale.
  let sx0 = -0.70;
  let sx1 = -0.44;
  let ks = 0.0055;
  if (p.x > sx0 && p.x < sx1 && abs(p.y - ac.y) < 0.52) {
    c = AB380_GREY;
    let sp = max(ias, 30.0);
    let v = sp + (p.y - ac.y) / ks;
    if (v >= 30.0) {
      let t = round(v / 10.0) * 10.0;
      c = put(c, AB380_W, aa_line((v - t) * ks, 0.003, aa) * step(sx1 - 0.03, p.x));
      if (abs(t % 20.0) < 0.1) { c = put(c, AB380_W, num_at(p, vec2f(sx1 - 0.045, ac.y + (t - sp) * ks), t, 0u, 2u, 0.040, aa, 1.0)); }
    }
    // VMAX: the red and black barber pole above it.
    let vm = vmax380();
    if (v > vm && p.x > sx1 - 0.018) {
      c = select(vec3f(0.0), AB380_R, fract((p.y - ac.y) * 22.0) > 0.5);
    }
    // VLS: the amber strip (in flight).
    if (!ground380()) {
      let vl = vls380();
      if (v < vl && v > vl - 25.0 && p.x > sx1 - 0.008) { c = AB380_A; }
      if (v < vl - 25.0 && p.x > sx1 - 0.018) { c = select(vec3f(0.0), AB380_R, fract((p.y - ac.y) * 22.0) > 0.5); }
    }
  }
  if (abs(p.y - ac.y) < 0.52) {
    c = put(c, AB380_W, aa_line(p.x - sx1, 0.002, aa));
    // The trend arrow (10 s ahead), the selected speed (blue triangle).
    let tr = G.cockpit[11].w * (10.0 / 6.0);
    if (abs(tr) > 2.0 && !ground380()) {
      let y1 = ac.y + tr * ks;
      c = put(c, AB380_Y, aa_line(p.x - (sx1 - 0.012), 0.003, aa) * step(min(ac.y, y1), p.y) * step(p.y, max(ac.y, y1)));
      c = put(c, AB380_Y, aa_fill(tri380(p, vec2f(sx1 - 0.012, y1 + sign(tr) * 0.015), vec2f(sx1 - 0.024, y1), vec2f(sx1, y1)), aa));
    }
    if (C8.w > 1.0) {
      let ys = clamp(ac.y + (C8.w - ias) * ks, ac.y - 0.50, ac.y + 0.50);
      c = put(c, AB380_C, aa_fill(tri380(p, vec2f(sx1 + 0.002, ys), vec2f(sx1 + 0.026, ys + 0.016), vec2f(sx1 + 0.026, ys - 0.016)), aa));
    }
  }
  // The yellow speed reference.
  c = put(c, AB380_Y, aa_fill(sd_box(p, vec2f(sx1 - 0.02, ac.y), vec2f(0.05, 0.004)), aa));
  c = put(c, AB380_Y, aa_fill(tri380(p, vec2f(sx1 - 0.03, ac.y), vec2f(sx1 + 0.012, ac.y + 0.016), vec2f(sx1 + 0.012, ac.y - 0.016)), aa));
  // Mach under the scale.
  if (P3.x > 0.5) { c = put(c, AB380_G, num_at(p, vec2f(-0.57, ac.y - 0.58), P3.x, 3u, 1u, 0.050, aa, 0.0)); }

  // The altitude scale.
  let ax0 = 0.40;
  let ax1 = 0.58;
  let ka = 0.00045;
  if (p.x > ax0 && p.x < ax1 && abs(p.y - ac.y) < 0.52) {
    c = AB380_GREY;
    let a = alt + (p.y - ac.y) / ka;
    let t = round(a / 100.0) * 100.0;
    c = put(c, AB380_W, aa_line((a - t) * ka, 0.003, aa) * step(p.x, ax0 + 0.025));
    let t5 = round(a / 500.0) * 500.0;
    if (abs(t5 / 100.0 - round(t5 / 100.0)) < 0.01) {
      c = put(c, AB380_W, num_at(p, vec2f(ax0 + 0.035, ac.y + (t5 - alt) * ka), t5 / 100.0, 0u, 3u, 0.040, aa, -1.0));
    }
    // The ground (red ribbon below the radio altitude's ground).
    let gnd = alt - P3.z;
    if (a < gnd && P3.z < 2500.0) { c = mix(c, AB380_R, select(0.0, 0.8, fract((p.x + p.y) * 30.0) > 0.5)); }
  }
  if (abs(p.y - ac.y) < 0.52) {
    // The selected altitude: blue, on the scale or its value above / below it.
    let ys = ac.y + (C8.z - alt) * ka;
    if (abs(ys - ac.y) < 0.50) {
      c = put(c, AB380_C, aa_line(sd_box(p, vec2f(ax0 + 0.05, ys), vec2f(0.045, 0.03)), 0.003, aa));
    }
  }
  if (C8.z > 0.0) {
    let above = C8.z > alt;
    c = put(c, AB380_C, num_at(p, vec2f((ax0 + ax1) * 0.5, select(ac.y - 0.57, ac.y + 0.57, above)), round(C8.z / 100.0) * 100.0, 0u, 1u, 0.045, aa, 0.0));
  }
  // The altitude window: yellow outline, green digits.
  let aw = sd_box(p, vec2f((ax0 + ax1) * 0.5 + 0.01, ac.y), vec2f(0.10, 0.038));
  if (aw < 0.0) { c = vec3f(0.0); }
  c = put(c, AB380_Y, aa_line(aw, 0.003, aa));
  c = put(c, AB380_G, num_at(p, vec2f(ax1 + 0.03, ac.y), round(alt / 20.0) * 20.0, 0u, 2u, 0.050, aa, 1.0));
  // The V/S scale and its needle.
  let vx = 0.66;
  if (p.x > 0.61 && p.x < 0.72 && abs(p.y - ac.y) < 0.36) { c = mix(c, AB380_GREY, 0.85); }
  for (var i = -3; i <= 3; i++) {
    let y = ac.y + f32(i) * 0.11;
    c = put(c, AB380_W, aa_line(p.y - y, 0.003, aa) * step(abs(p.x - 0.625), 0.012));
  }
  let vy = ac.y + clamp(sign(vs) * sqrt(abs(vs) / 6000.0) * 0.33, -0.34, 0.34);
  c = put(c, select(AB380_G, AB380_A, abs(vs) > 6000.0), seg_line(p, vec2f(0.80, ac.y), vec2f(vx - 0.02, vy), 0.004, aa) * step(p.x, 0.72));
  if (abs(vs) > 200.0) {
    c = put(c, AB380_G, num_at(p, vec2f(0.665, vy + select(-0.03, 0.03, vs > 0.0)), round(abs(vs) / 100.0), 0u, 2u, 0.032, aa, 0.0));
  }

  // The heading scale.
  let hy0 = -0.44;
  if (abs(p.x) < 0.30 && p.y > hy0 - 0.06 && p.y < hy0 + 0.04) {
    c = AB380_GREY;
    let kh = 0.010;
    let h = hdg + p.x / kh;
    let t = round(h / 5.0) * 5.0;
    let ten = abs(t % 10.0) < 0.1;
    c = put(c, AB380_W, aa_line((h - t) * kh, 0.003, aa) * step(hy0 + select(0.02, 0.0, ten), p.y));
    if (ten && abs((t / 10.0) % 3.0) < 0.1) {
      let lab = (t + 360.0) % 360.0 / 10.0;
      c = put(c, AB380_W, num_at(p, vec2f((t - hdg) * kh, hy0 - 0.03), lab, 0u, 1u, 0.035, aa, 0.0));
    }
    // The selected heading.
    let dh = ((C8.y - hdg + 540.0) % 360.0) - 180.0;
    let xs = clamp(dh * kh, -0.29, 0.29);
    c = put(c, AB380_C, aa_fill(tri380(p, vec2f(xs, hy0 + 0.002), vec2f(xs - 0.015, hy0 + 0.03), vec2f(xs + 0.015, hy0 + 0.03)), aa));
  }
  c = put(c, AB380_Y, aa_line(p.x, 0.004, aa) * step(abs(p.y - (hy0 + 0.02)), 0.035));

  // The ILS: LOC under the attitude, G/S right of it (magenta diamonds), the LS data.
  let nv = G.nav;
  let alive = (u32(nv.w + 0.5) & 1u) != 0u;
  let gs_alive = (u32(nv.w + 0.5) & 8u) != 0u;
  if (alive && gs_alive) {
    for (var i = -2; i <= 2; i++) {
      if (i != 0) {
        c = put(c, AB380_W, aa_line(length(p - vec2f(f32(i) * 0.08, ac.y - 0.43)) - 0.008, 0.002, aa));
        c = put(c, AB380_W, aa_line(length(p - vec2f(0.355, ac.y + f32(i) * 0.08)) - 0.008, 0.002, aa));
      }
    }
    let lx = clamp(nv.x, -1.0, 1.0) * 0.16;
    let gy = clamp(nv.y, -1.0, 1.0) * 0.16;
    let dl = abs(p.x - lx) / 0.022 + abs(p.y - (ac.y - 0.43)) / 0.012 - 1.0;
    let dg = abs(p.x - 0.355) / 0.012 + abs(p.y - (ac.y + gy)) / 0.022 - 1.0;
    c = put(c, AB380_M, aa_fill(min(dl, dg) * 0.01, aa));
  }
  // The FMA.
  let fy = 0.92;
  for (var i = 1; i < 5; i++) {
    c = put(c, AB380_W, aa_line(p.x - (-0.749 + f32(i) * 0.30), 0.002, aa) * step(0.79, p.y));
  }
  if (G.cockpit[2].z > 0.5) {
    if ((b & 2u) != 0u) { c = fma_cell380(c, p, -0.60, fy, S_SPEED, AB380_G, aa); }
    let vert = b & 224u;
    if (ap) {
      if (vert == 32u) { c = fma_cell380(c, p, -0.30, fy, select(S_ALT, S_ALT_, (b & 1024u) != 0u), AB380_G, aa); }
      if (vert == 64u) {
        c = fma_cell380(c, p, -0.36, fy, S_V_S, AB380_G, aa);
        c = put(c, AB380_G, num_at(p, vec2f(-0.22, fy), C9.x, 0u, 1u, 0.050, aa, 0.0));
        if (C8.z > 0.0) { c = fma_cell380(c, p, -0.30, fy - 0.075, S_ALT, AB380_C, aa); }
      }
      if (vert == 128u) { c = fma_cell380(c, p, -0.30, fy, S_G_S, AB380_G, aa); }
      let lat = b & 28u;
      var ls = S_HDG;
      if (lat == 8u) { ls = select(S_HDG, S_NAV, (b & 256u) != 0u); }
      if (lat == 16u) { ls = select(S_HDG, S_LOC, (b & 256u) != 0u); }
      if (lat == 0u) { ls = 0u; }
      c = fma_cell380(c, p, 0.0, fy, ls, AB380_G, aa);
      if ((lat == 8u || lat == 16u) && (b & 256u) == 0u) { c = fma_cell380(c, p, 0.0, fy - 0.075, select(S_NAV, S_LOC, lat == 16u), AB380_C, aa); }
      if (lat == 16u && (b & 512u) == 0u) { c = fma_cell380(c, p, -0.30, fy - 0.075, S_G_S, AB380_C, aa); }
      c = fma_cell380(c, p, 0.60, fy, S_AP1, AB380_W, aa);
    }
    c = fma_cell380(c, p, 0.60, fy - 0.075, S_1_FD_2, AB380_W, aa);
    if ((b & 2u) != 0u) { c = fma_cell380(c, p, 0.60, fy - 0.15, S_A_THR, AB380_W, aa); }
  }
  // The lower area: the LS frequency (when one is tuned), the baro setting.
  let f = G.cockpit[1].x;
  if (f > 100.0) {
    c = put(c, AB380_M, str_at(p, vec2f(-0.62, -0.62), S_LS, 0.045, aa, -1.0));
    c = put(c, AB380_M, num_at(p, vec2f(-0.62, -0.70), f, 2u, 1u, 0.045, aa, -1.0));
  }
  c = put(c, AB380_C, str_at(p, vec2f(0.34, -0.62), S_QNH, 0.045, aa, -1.0));
  c = put(c, AB380_C, num_at(p, vec2f(0.34, -0.70), G.cockpit[0].x * 0.01 * 33.8639, 0u, 4u, 0.050, aa, -1.0));
  return c;
}

// ---------------------------------------------------------------- ND

fn nd380(p: vec2f, aa: f32) -> vec3f {
  let P0 = O.params[0];
  let P3 = O.params[3];
  let C8 = G.cockpit[8];
  let hdg = P0.w;
  var c = vec3f(0.0);
  // The map: ARC, the aircraft at (0, -0.15), 40 NM to the arc.
  let o = vec2f(0.0, -0.13);
  let R = 0.62;
  let nm = R / 40.0;
  let r = p - o;
  let rl = length(r);
  let ang = atan2(r.x, r.y);
  let map = p.y > -0.33;
  if (map) {
    // The compass arc: ticks every 5 deg, numbers every 30.
    if (abs(ang) < rad(62.0)) {
      c = put(c, AB380_W, aa_line(rl - R, 0.003, aa));
      let hh = hdg + ang * 57.29578;
      let t = round(hh / 5.0) * 5.0;
      let ten = abs(t % 10.0) < 0.1;
      let d = abs(hh - t) * 0.01745 * rl;
      c = put(c, AB380_W, aa_line(d, 0.003, aa) * step(R, rl) * step(rl, R + select(0.018, 0.032, ten)));
      if (abs(t % 30.0) < 0.1) {
        let a = rad(t - hdg);
        c = put(c, AB380_W, num_at(p, o + vec2f(sin(a), cos(a)) * (R + 0.065), ((t + 360.0) % 360.0) / 10.0, 0u, 1u, 0.040, aa, 0.0));
      }
      // The half-range ring, dashed.
      c = put(c, AB380_W, aa_line(rl - R * 0.5, 0.002, aa) * step(0.5, fract(ang * 12.0)) * 0.7);
    }
    // The lubber line, the selected heading.
    c = put(c, AB380_Y, aa_fill(sd_box(p, o + vec2f(0.0, R + 0.03), vec2f(0.004, 0.035)), aa));
    let dh = rad(((C8.y - hdg + 540.0) % 360.0) - 180.0);
    if (abs(dh) < rad(60.0)) {
      let q = rot2(r, dh);
      c = put(c, AB380_C, aa_fill(tri380(q, vec2f(0.0, R + 0.002), vec2f(-0.015, R + 0.030), vec2f(0.015, R + 0.030)), aa));
    }
    // The stations: rows 3-7 are east / north in units of 10 NM; rotate to heading up.
    for (var i = 4; i < 8; i++) {
      let s = G.cockpit[i];
      if (s.z > 0.5) {
        let sp = rot2(s.xy * 10.0 * nm, rad(hdg));
        let q = p - o - sp;
        if (length(sp) < R) {
          c = put(c, AB380_W, aa_line(max(abs(q.x), abs(q.y)) - 0.009, 0.002, aa));
          c = put(c, AB380_W, aa_line(length(q) - 0.0035, 0.002, aa));
        }
      }
    }
    let st = G.cockpit[3];
    if (st.z > 0.5) {
      let sp = rot2(st.xy * 10.0 * nm, rad(hdg));
      let q = p - o - sp;
      if (length(sp) < R * 1.1) {
        c = put(c, AB380_C, aa_line(max(abs(q.x), abs(q.y)) - 0.012, 0.0025, aa));
        // Its course (the OBS), through it.
        let crs = rad(G.nav.z - hdg);
        let dir = vec2f(sin(crs), cos(crs));
        c = put(c, AB380_C, seg_line(p, o + sp - dir * 0.5, o + sp + dir * 0.5, 0.002, aa) * step(rl, R) * step(-0.33, p.y));
      }
    }
    // The aircraft symbol.
    c = put(c, AB380_Y, aa_fill(min(sd_box(r, vec2f(0.0, -0.01), vec2f(0.004, 0.035)), min(sd_box(r, vec2f(0.0, 0.006), vec2f(0.032, 0.004)), sd_box(r, vec2f(0.0, -0.038), vec2f(0.013, 0.003)))), aa));
  }
  // The top left: GS and TAS; the top right: the tuned NAV frequency.
  c = put(c, AB380_W, str_at(p, vec2f(-0.72, 0.92), S_GS, 0.040, aa, -1.0));
  c = put(c, AB380_G, num_at(p, vec2f(-0.62, 0.92), round(P3.y), 0u, 1u, 0.045, aa, -1.0));
  c = put(c, AB380_W, str_at(p, vec2f(-0.40, 0.92), S_TAS, 0.040, aa, -1.0));
  // TAS from the Mach number and the static air temperature (the SD's SAT,
  // from the TAT): the speed of sound is 38.967 kt x sqrt(SAT in kelvin).
  let tas = P3.x * 38.967 * sqrt(max((P3.w + 273.15) / (1.0 + 0.2 * P3.x * P3.x), 150.0));
  c = put(c, AB380_G, num_at(p, vec2f(-0.27, 0.92), round(tas), 0u, 1u, 0.045, aa, -1.0));
  if (G.cockpit[1].x > 100.0) {
    c = put(c, AB380_W, str_at(p, vec2f(0.72, 0.92), S_VOR1, 0.040, aa, 1.0));
    c = put(c, AB380_C, num_at(p, vec2f(0.72, 0.84), G.cockpit[1].x, 2u, 1u, 0.045, aa, 1.0));
  }
  c = put(c, AB380_C, num_at(p, vec2f(-0.55, -0.24), 40.0, 0u, 1u, 0.035, aa, 0.0));
  c = put(c, AB380_W, str_at(p, vec2f(-0.47, -0.24), S_NM, 0.030, aa, 0.0));
  // The vertical display, under the map: altitude against distance ahead.
  let vy0 = -0.92;
  let vy1 = -0.40;
  c = put(c, AB380_W, aa_line(p.y - (vy1 + 0.01), 0.0025, aa) * step(abs(p.x), 0.74));
  if (p.y < vy1 && p.y > vy0) {
    let alt = P0.y;
    let ft = (vy1 - vy0) / 8000.0;
    let ay = vy0 + 0.20;
    let x0 = -0.52;
    // the altitude scale (every 1,000 ft about the aircraft)
    let a = alt + (p.y - ay) / ft;
    let t = round(a / 1000.0) * 1000.0;
    c = put(c, AB380_W, aa_line((a - t) * ft, 0.002, aa) * step(abs(p.x - (x0 - 0.02)), 0.015));
    if (abs((t / 1000.0) % 2.0) < 0.1 && t >= 0.0) { c = put(c, AB380_W, num_at(p, vec2f(x0 - 0.06, ay + (t - alt) * ft), t / 100.0, 0u, 3u, 0.032, aa, 1.0)); }
    // the ground (flat at the altitude less the radio altitude, when that is known)
    if (P3.z < 2500.0 || ground380()) {
      let gy = ay + (alt - P3.z - alt) * ft;
      if (p.y < gy && p.x > x0) { c = mix(c, vec3f(0.35, 0.20, 0.08), 0.8); }
    }
    // the aircraft and its path ahead (the flight path angle from V/S and ground speed)
    let fpa = atan2(P0.z / 60.0, max(P3.y * 1.6878, 1.0));
    let xs = (1.2) / 40.0;
    c = put(c, AB380_W, seg_line(p, vec2f(x0, ay), vec2f(0.72, ay + tan(fpa) * (0.72 - x0) / xs * 6076.0 * ft), 0.003, aa) * step(x0, p.x));
    c = put(c, AB380_Y, aa_fill(tri380(p, vec2f(x0 + 0.03, ay), vec2f(x0 - 0.01, ay + 0.02), vec2f(x0 - 0.01, ay - 0.02)), aa));
    // the selected altitude
    let ys = ay + (C8.z - alt) * ft;
    c = put(c, AB380_C, aa_line(p.y - ys, 0.002, aa) * step(x0, p.x) * step(0.5, fract(p.x * 30.0)));
  }
  return c;
}

// ---------------------------------------------------------------- E/WD

// An engine dial: the arc (white, its red line), the needle, the value boxed under it.
fn dial380(c0: vec3f, p: vec2f, o: vec2f, r: f32, v: f32, red: f32, val: f32, dec: u32, aa: f32) -> vec3f {
  var c = c0;
  let q = p - o;
  let rl = length(q);
  let a0 = rad(-135.0);
  let a1 = rad(45.0);
  let ang = atan2(q.x, q.y);
  let a = a0 + (a1 - a0) * sat(v);
  let ar = a0 + (a1 - a0) * red;
  if (ang > a0 - 0.02 && ang < a1 + 0.05) {
    c = put(c, select(AB380_W, AB380_R, ang > ar), aa_line(rl - r, select(0.003, 0.006, ang > ar), aa));
  }
  // The needle (green).
  let dir = vec2f(sin(a), cos(a));
  c = put(c, AB380_G, seg_line(p, o, o + dir * r * 1.05, 0.004, aa));
  // The value.
  c = put(c, AB380_G, num_at(p, o + vec2f(r * 0.45, -r * 0.55), val, dec, 1u, 0.042, aa, 0.0));
  return c;
}

fn ewd380(p: vec2f, aa: f32) -> vec3f {
  let P2 = O.params[2];
  let P4 = O.params[4];
  var c = vec3f(0.0);
  let run = running380() || starting380();
  let n1 = P2.x;
  let egt = P2.y;
  let thr = 100.0 * sat((n1 - 0.20) / 0.80);
  let ex = array<f32, 4>(-0.56, -0.19, 0.19, 0.56);
  for (var i = 0; i < 4; i++) {
    let x = ex[i];
    c = dial380(c, p, vec2f(x, 0.74), 0.125, thr / 100.0, 1.0, round(thr * 10.0) / 10.0, 1u, aa);
    c = dial380(c, p, vec2f(x, 0.44), 0.10, n1 / 1.1, 1.0 / 1.1, n1 * 100.0, 1u, aa);
    c = dial380(c, p, vec2f(x, 0.16), 0.10, egt / 1000.0, 0.90, round(egt), 0u, aa);
    // N2 and N3 (estimates from N1), fuel flow.
    let n3 = select(0.0, 60.0 + 40.0 * sat((n1 - 0.20) / 0.85), run);
    let n2 = select(0.0, 45.0 + 50.0 * sat((n1 - 0.20) / 0.82), run);
    c = put(c, AB380_G, num_at(p, vec2f(x, -0.02), n2, 1u, 1u, 0.040, aa, 0.0));
    c = put(c, AB380_G, num_at(p, vec2f(x, -0.09), n3, 1u, 1u, 0.040, aa, 0.0));
    c = put(c, AB380_G, num_at(p, vec2f(x, -0.16), round(P2.z / 10.0) * 10.0, 0u, 1u, 0.040, aa, 0.0));
    c = put(c, AB380_W, num_at(p, vec2f(x, 0.93), f32(i + 1), 0u, 1u, 0.035, aa, 0.0));
  }
  c = put(c, AB380_W, str_at(p, vec2f(0.0, 0.80), S_THR, 0.036, aa, 0.0));
  c = put(c, AB380_W, str_at(p, vec2f(0.0, 0.50), S_N1, 0.036, aa, 0.0));
  c = put(c, AB380_W, str_at(p, vec2f(0.0, 0.22), S_EGT, 0.036, aa, 0.0));
  c = put(c, AB380_W, str_at(p, vec2f(0.0, -0.02), S_N2, 0.032, aa, 0.0));
  c = put(c, AB380_W, str_at(p, vec2f(0.0, -0.09), S_N3, 0.032, aa, 0.0));
  c = put(c, AB380_W, str_at(p, vec2f(0.0, -0.16), S_FF, 0.032, aa, 0.0));
  // FOB, the slat / flap indicator.
  c = put(c, AB380_W, str_at(p, vec2f(-0.72, -0.27), S_FOB, 0.040, aa, -1.0));
  c = put(c, AB380_G, num_at(p, vec2f(-0.44, -0.27), round(P2.w / 100.0) * 100.0, 0u, 1u, 0.045, aa, -1.0));
  c = put(c, AB380_C, str_at(p, vec2f(-0.12, -0.27), S_KG, 0.034, aa, -1.0));
  let fd = P4.w;
  let slat = slats380();
  let flap = sat(fd / 32.0);
  let fo = vec2f(0.32, -0.27);
  // slats: a line down-left; flaps: down-right; the wing stub between.
  c = put(c, AB380_W, aa_fill(sd_box(p, fo, vec2f(0.05, 0.010)), aa));
  c = put(c, AB380_G, seg_line(p, fo + vec2f(-0.055, 0.0), fo + vec2f(-0.055 - 0.10 * slat, -0.05 * slat), 0.008, aa));
  c = put(c, AB380_G, seg_line(p, fo + vec2f(0.055, 0.0), fo + vec2f(0.055 + 0.16 * flap, -0.06 * flap), 0.008, aa));
  c = put(c, AB380_W, str_at(p, fo + vec2f(-0.12, 0.05), S_S, 0.032, aa, 0.0));
  c = put(c, AB380_W, str_at(p, fo + vec2f(0.17, 0.05), S_F, 0.032, aa, 0.0));
  // The configuration the flap lever selects: green once the slats and flaps
  // are there, blue (cyan) while they run.
  let lv = u32(clamp(lever380(), 0.0, 5.0));
  let confs = array<u32, 6>(0u, S_1, S_1_F, S_2, S_3, S_FULL);
  if (lv > 0u) {
    let there = abs(fd - FLAP380[lv]) < 0.5 && slat > 0.98;
    c = put(c, select(AB380_C, AB380_G, there), str_at(p, fo + vec2f(0.0, -0.06), confs[lv], 0.040, aa, 0.0));
  }
  // The ECAM's lower part: warnings left, memos right.
  c = put(c, AB380_W, aa_line(p.y + 0.36, 0.002, aa));
  c = put(c, AB380_W, aa_line(p.x - 0.12, 0.002, aa) * step(p.y, -0.37) * step(-0.95, p.y));
  let al = alerts380();
  var y = -0.43;
  if ((al.x & 1u) != 0u) {
    c = put(c, AB380_R, max(str_at(p, vec2f(-0.72, y), S_L_G, 0.040, aa, -1.0), str_at(p, vec2f(-0.55, y), S_GEAR_NOT_DOWN, 0.040, aa, -1.0)));
    y -= 0.07;
  }
  if ((al.x & 2u) != 0u) {
    c = put(c, AB380_R, str_at(p, vec2f(-0.72, y), S_CONFIG, 0.040, aa, -1.0));
    y -= 0.07;
  }
  if ((al.x & 4u) != 0u) { c = put(c, AB380_R, str_at(p, vec2f(-0.72, y), S_ALL_ENG_FAIL, 0.040, aa, -1.0)); y -= 0.07; }
  if ((al.y & 1u) != 0u) { c = put(c, AB380_A, str_at(p, vec2f(-0.72, y), S_FUEL_LO_LVL, 0.040, aa, -1.0)); y -= 0.07; }
  if ((al.y & 2u) != 0u) { c = put(c, AB380_A, str_at(p, vec2f(-0.72, y), S_SPEED_BRK, 0.040, aa, -1.0)); y -= 0.07; }
  var m = -0.43;
  let fl = flags380();
  if ((fl & 32u) != 0u) { c = put(c, AB380_G, str_at(p, vec2f(0.17, m), S_PARK_BRK, 0.040, aa, -1.0)); m -= 0.07; }
  if (O.params[5].w > 0.5) { c = put(c, AB380_G, str_at(p, vec2f(0.17, m), S_LDG_LT, 0.040, aa, -1.0)); m -= 0.07; }
  if (G.cockpit[9].z > 0.05 && (al.y & 2u) == 0u) { c = put(c, AB380_G, str_at(p, vec2f(0.17, m), S_SPEED_BRK, 0.040, aa, -1.0)); m -= 0.07; }
  if (starting380()) { c = put(c, AB380_G, str_at(p, vec2f(0.17, m), S_IGN, 0.040, aa, -1.0)); m -= 0.07; }
  return c;
}

// ---------------------------------------------------------------- SD

fn sd_bottom380(c0: vec3f, p: vec2f, aa: f32) -> vec3f {
  var c = c0;
  let P3 = O.params[3];
  let sat_c = P3.w - (P3.w + 273.15) * (1.0 - 1.0 / (1.0 + 0.2 * P3.x * P3.x));
  c = put(c, AB380_W, aa_line(p.y + 0.78, 0.002, aa));
  c = put(c, AB380_W, str_at(p, vec2f(-0.72, -0.85), S_TAT, 0.036, aa, -1.0));
  c = put(c, AB380_G, num_at(p, vec2f(-0.50, -0.85), round(P3.w), 0u, 1u, 0.040, aa, -1.0));
  c = put(c, AB380_W, str_at(p, vec2f(-0.72, -0.93), S_SAT, 0.036, aa, -1.0));
  c = put(c, AB380_G, num_at(p, vec2f(-0.50, -0.93), round(sat_c), 0u, 1u, 0.040, aa, -1.0));
  let t = O.params[4].y;
  let hm = floor(t / 3600.0) * 100.0 + floor((t % 3600.0) / 60.0);
  c = put(c, AB380_G, num_at(p, vec2f(0.05, -0.89), hm, 0u, 4u, 0.050, aa, 0.0));
  return c;
}

// A wheel and its brake temperature.
fn wheel380(c0: vec3f, p: vec2f, o: vec2f, t: f32, aa: f32) -> vec3f {
  var c = c0;
  c = put(c, AB380_W, aa_line(sd_box(p, o, vec2f(0.028, 0.035)), 0.002, aa));
  c = put(c, AB380_G, num_at(p, o, t, 0u, 1u, 0.026, aa, 0.0));
  return c;
}
fn gear_tri380(c0: vec3f, p: vec2f, o: vec2f, aa: f32) -> vec3f {
  let g = O.params[4].z;
  if (g < 0.01) { return c0; }
  let col = select(AB380_R, AB380_G, g > 0.99);
  var c = c0;
  for (var s = -1.0; s <= 1.0; s += 2.0) {
    c = put(c, col, aa_line(tri380(p, o + vec2f(s * 0.022, -0.02), o + vec2f(s * 0.022 - 0.018, 0.012), o + vec2f(s * 0.022 + 0.018, 0.012)), 0.002, aa));
  }
  return c;
}

fn sd380(p: vec2f, aa: f32) -> vec3f {
  var c = vec3f(0.0);
  let gnd = ground380();
  let P3 = O.params[3];
  let P4 = O.params[4];
  let temp = round(P3.w);
  if (starting380() || (gnd && !running380() && (flags380() & 4u) != 0u)) {
    // ENG: N2 / N3, oil, the start valves.
    c = put(c, AB380_W, str_at(p, vec2f(0.0, 0.92), S_ENG, 0.055, aa, 0.0));
    let n1 = O.params[2].x;
    let ex = array<f32, 4>(-0.56, -0.19, 0.19, 0.56);
    for (var i = 0; i < 4; i++) {
      let x = ex[i];
      c = put(c, AB380_W, num_at(p, vec2f(x, 0.80), f32(i + 1), 0u, 1u, 0.040, aa, 0.0));
      c = dial380(c, p, vec2f(x, 0.58), 0.09, n1 / 1.1, 1.0, n1 * 100.0, 1u, aa);
      let op = sat(n1 / 0.22) * 55.0;
      c = put(c, AB380_G, num_at(p, vec2f(x, 0.36), round(op), 0u, 1u, 0.040, aa, 0.0));
      c = put(c, AB380_G, num_at(p, vec2f(x, 0.26), round(temp + sat(n1 / 0.22) * 40.0), 0u, 1u, 0.040, aa, 0.0));
      // the start valve: a circle, the line through it when open (green)
      let o = vec2f(x, 0.05);
      c = put(c, AB380_G, aa_line(length(p - o) - 0.035, 0.003, aa));
      let open = starting380();
      c = put(c, AB380_G, seg_line(p, o - select(vec2f(0.035, 0.0), vec2f(0.0, 0.035), open), o + select(vec2f(0.035, 0.0), vec2f(0.0, 0.035), open), 0.003, aa));
    }
    c = put(c, AB380_W, str_at(p, vec2f(0.0, 0.58), S_N2, 0.032, aa, 0.0));
    c = put(c, AB380_W, str_at(p, vec2f(0.0, 0.36), S_OIL_P, 0.030, aa, 0.0));
    c = put(c, AB380_W, str_at(p, vec2f(0.0, 0.26), S_OIL_T, 0.030, aa, 0.0));
    c = put(c, AB380_W, str_at(p, vec2f(0.0, 0.14), S_IGN, 0.034, aa, 0.0));
  } else if (gnd && !running380()) {
    // DOOR: the fuselage, its doors (closed, green).
    c = put(c, AB380_W, str_at(p, vec2f(0.0, 0.92), S_DOOR, 0.055, aa, 0.0));
    let body = sd_box(p, vec2f(0.0, 0.05), vec2f(0.20, 0.70)) - 0.10;
    c = put(c, AB380_W, aa_line(body, 0.003, aa));
    for (var i = 0; i < 5; i++) {
      let y = 0.62 - f32(i) * 0.28;
      for (var s = -1.0; s <= 1.0; s += 2.0) {
        c = put(c, AB380_G, aa_fill(sd_box(p, vec2f(s * 0.30, y), vec2f(0.012, 0.03)), aa));
        if (i < 3) { c = put(c, AB380_G, aa_line(sd_box(p, vec2f(s * 0.22, y - 0.10), vec2f(0.010, 0.025)), 0.002, aa)); }
      }
    }
  } else if (gnd || P4.z > 0.01) {
    // WHEEL: the nose gear's two wheels, the wing gears' four, the body gears' six; the gear lights.
    c = put(c, AB380_W, str_at(p, vec2f(0.0, 0.92), S_WHEEL, 0.055, aa, 0.0));
    let bt = temp + 15.0;
    c = gear_tri380(c, p, vec2f(0.0, 0.74), aa);
    c = wheel380(c, p, vec2f(-0.035, 0.62), bt, aa);
    c = wheel380(c, p, vec2f(0.035, 0.62), bt, aa);
    for (var s = -1.0; s <= 1.0; s += 2.0) {
      c = gear_tri380(c, p, vec2f(s * 0.52, 0.34), aa);
      for (var r = 0; r < 2; r++) {
        for (var k = 0; k < 2; k++) { c = wheel380(c, p, vec2f(s * (0.47 + f32(k) * 0.10), 0.20 - f32(r) * 0.09), bt, aa); }
      }
      c = gear_tri380(c, p, vec2f(s * 0.20, 0.08), aa);
      for (var r = 0; r < 3; r++) {
        for (var k = 0; k < 2; k++) { c = wheel380(c, p, vec2f(s * (0.15 + f32(k) * 0.10), -0.06 - f32(r) * 0.09), bt, aa); }
      }
    }
    c = put(c, AB380_W, str_at(p, vec2f(-0.72, -0.52), S_AUTO_BRK, 0.036, aa, -1.0));
    c = put(c, AB380_W, str_at(p, vec2f(-0.72, -0.62), S_PARK_BRK, 0.036, aa, -1.0));
    if ((flags380() & 32u) != 0u) { c = put(c, AB380_G, str_at(p, vec2f(-0.30, -0.62), S_ON, 0.036, aa, -1.0)); }
  } else {
    // CRUISE: the engines' oil, the cabin.
    c = put(c, AB380_W, str_at(p, vec2f(0.0, 0.92), S_CRUISE, 0.055, aa, 0.0));
    c = put(c, AB380_W, str_at(p, vec2f(-0.72, 0.78), S_ENG, 0.040, aa, -1.0));
    let ex = array<f32, 4>(-0.48, -0.16, 0.16, 0.48);
    for (var i = 0; i < 4; i++) {
      c = put(c, AB380_G, num_at(p, vec2f(ex[i], 0.66), 18.5, 1u, 1u, 0.040, aa, 0.0));
      c = put(c, AB380_G, num_at(p, vec2f(ex[i], 0.56), 0.4, 1u, 1u, 0.040, aa, 0.0));
    }
    c = put(c, AB380_W, str_at(p, vec2f(-0.72, 0.66), S_OIL, 0.030, aa, -1.0));
    c = put(c, AB380_W, str_at(p, vec2f(-0.72, 0.56), S_VIB, 0.030, aa, -1.0));
    c = put(c, AB380_W, str_at(p, vec2f(-0.72, 0.36), S_AIR, 0.040, aa, -1.0));
    let cab = G.cockpit[11].z;
    c = put(c, AB380_W, str_at(p, vec2f(-0.50, 0.24), S_CAB_ALT, 0.036, aa, -1.0));
    c = put(c, AB380_G, num_at(p, vec2f(0.40, 0.24), round(cab / 50.0) * 50.0, 0u, 1u, 0.045, aa, 1.0));
    c = put(c, AB380_W, str_at(p, vec2f(-0.50, 0.14), S_DELTA_P, 0.036, aa, -1.0));
    let alt = O.params[0].y;
    let pa = 14.696 * pow(max(1.0 - alt * 6.8756e-6, 0.05), 5.2559);
    let pc = 14.696 * pow(max(1.0 - cab * 6.8756e-6, 0.05), 5.2559);
    c = put(c, AB380_G, num_at(p, vec2f(0.40, 0.14), max(pc - pa, 0.0), 1u, 1u, 0.045, aa, 1.0));
    c = put(c, AB380_C, str_at(p, vec2f(0.45, 0.14), S_PSI, 0.030, aa, -1.0));
    c = put(c, AB380_W, str_at(p, vec2f(-0.72, -0.05), S_FUEL, 0.040, aa, -1.0));
    c = put(c, AB380_W, str_at(p, vec2f(-0.50, -0.17), S_FOB, 0.036, aa, -1.0));
    c = put(c, AB380_G, num_at(p, vec2f(0.40, -0.17), round(O.params[2].w / 100.0) * 100.0, 0u, 1u, 0.045, aa, 1.0));
    c = put(c, AB380_C, str_at(p, vec2f(0.45, -0.17), S_KG, 0.030, aa, -1.0));
  }
  return sd_bottom380(c, p, aa);
}

// ---------------------------------------------------------------- MFD, OIT, ISIS

fn mfd380(p: vec2f, aa: f32, side: f32) -> vec3f {
  var c = vec3f(0.01, 0.012, 0.02);
  // The tab row (white on grey), the page's title.
  if (p.y > 0.88) { c = vec3f(0.10, 0.11, 0.13); }
  for (var i = 0; i < 4; i++) {
    let x = -0.56 + f32(i) * 0.37;
    c = put(c, AB380_W, rtext(p, vec2f(x, 0.94), 5u, f32(i) + side * 9.0, 0.035, aa, 0.0));
    c = put(c, vec3f(0.35), aa_line(p.x - (x + 0.185), 0.002, aa) * step(0.88, p.y));
  }
  c = put(c, AB380_W, str_at(p, vec2f(-0.72, 0.80), S_ACTIVE, 0.040, aa, -1.0));
  c = put(c, AB380_W, str_at(p, vec2f(-0.35, 0.80), S_F_PLN, 0.040, aa, -1.0));
  // The flight plan: waypoints in green (the TO waypoint white), time, speed / altitude and the distances (made up).
  let t = O.params[4].y;
  for (var i = 0; i < 11; i++) {
    let y = 0.66 - f32(i) * 0.12;
    let col = select(AB380_G, AB380_W, i == 1);
    c = put(c, col, rtext(p, vec2f(-0.72, y), 5u, f32(i) * 3.1 + side, 0.040, aa, -1.0));
    let hm = floor((t + f32(i) * 420.0) / 3600.0) % 24.0 * 100.0 + floor(((t + f32(i) * 420.0) % 3600.0) / 60.0);
    c = put(c, col, num_at(p, vec2f(-0.10, y), hm, 0u, 4u, 0.036, aa, 0.0));
    c = put(c, AB380_M, rtext(p, vec2f(0.38, y), 7u, f32(i) * 5.7, 0.034, aa, 0.0));
    c = put(c, vec3f(0.30), aa_line(p.y - (y - 0.06), 0.0015, aa) * step(abs(p.x), 0.72));
  }
  return c;
}

fn oit380(p: vec2f, aa: f32, side: f32) -> vec3f {
  var c = vec3f(0.46, 0.47, 0.50);
  if (p.y > 0.80) { c = vec3f(0.04, 0.13, 0.30); }
  c = put(c, AB380_W, rtext(p, vec2f(-1.3, 0.90), 12u, 3.0 + side, 0.09, aa, -1.0));
  for (var i = 0; i < 6; i++) {
    let y = 0.62 - f32(i) * 0.26;
    let box = sd_box(p, vec2f(-0.75, y), vec2f(0.55, 0.10));
    c = put(c, vec3f(0.56, 0.57, 0.59), aa_fill(box, aa));
    c = put(c, vec3f(0.45, 0.47, 0.52), aa_line(box, 0.006, aa));
    c = put(c, vec3f(0.05, 0.06, 0.10), rtext(p, vec2f(-1.22, y), 10u, f32(i) * 2.3 + side, 0.075, aa, -1.0));
    c = put(c, vec3f(0.25, 0.27, 0.32), rtext(p, vec2f(-0.05, y + 0.03), 16u, f32(i) * 7.1 + side, 0.05, aa, -1.0));
    c = put(c, vec3f(0.35, 0.37, 0.42), rtext(p, vec2f(-0.05, y - 0.06), 12u, f32(i) * 1.9 + side, 0.05, aa, -1.0));
  }
  return c;
}

fn isis380(p: vec2f, aa: f32) -> vec3f {
  let P0 = O.params[0];
  let P1 = O.params[1];
  let k = 0.022;
  let q = rot2(p, rad(P1.y));
  var c = select(AB380_GND, AB380_SKY, q.y + P1.x * k > 0.0);
  c = put(c, AB380_W, aa_line(q.y + P1.x * k, 0.006, aa));
  for (var i = -2; i <= 2; i++) {
    if (i != 0) { c = put(c, AB380_W, aa_line(q.y + (P1.x - f32(i) * 10.0) * k, 0.005, aa) * step(abs(q.x), 0.15)); }
  }
  // speed (left) and altitude (right) strips
  if (p.x < -0.62) {
    c = vec3f(0.08);
    let v = P0.x + p.y / 0.008;
    let t = round(v / 10.0) * 10.0;
    c = put(c, AB380_W, aa_line((v - t) * 0.008, 0.005, aa) * step(-0.72, p.x));
  }
  if (p.x > 0.58) {
    c = vec3f(0.08);
    let a = P0.y + p.y / 0.0008;
    let t = round(a / 100.0) * 100.0;
    c = put(c, AB380_W, aa_line((a - t) * 0.0008, 0.005, aa) * step(p.x, 0.68));
  }
  c = put(c, vec3f(0.0), aa_fill(sd_box(p, vec2f(-0.80, 0.0), vec2f(0.20, 0.09)), aa));
  c = put(c, AB380_W, num_at(p, vec2f(-0.62, 0.0), round(max(P0.x, 0.0)), 0u, 3u, 0.12, aa, 1.0));
  c = put(c, vec3f(0.0), aa_fill(sd_box(p, vec2f(0.78, 0.0), vec2f(0.22, 0.09)), aa));
  c = put(c, AB380_W, num_at(p, vec2f(0.98, 0.0), round(P0.y / 10.0) * 10.0, 0u, 1u, 0.10, aa, 1.0));
  // the aircraft symbol, the baro
  c = put(c, AB380_Y, aa_fill(min(sd_box(p, vec2f(-0.25, 0.0), vec2f(0.12, 0.018)), min(sd_box(p, vec2f(0.25, 0.0), vec2f(0.12, 0.018)), sd_box(p, vec2f(0.0), vec2f(0.025)))), aa));
  c = put(c, vec3f(0.0), aa_fill(sd_box(p, vec2f(0.0, -0.88), vec2f(0.5, 0.12)), aa));
  c = put(c, AB380_C, num_at(p, vec2f(0.0, -0.88), G.cockpit[0].x * 0.01 * 33.8639, 0u, 4u, 0.13, aa, 0.0));
  return c;
}

// ---------------------------------------------------------------- dispatch

fn display380(id: u32, uv: vec2f, px: f32) -> vec3f {
  let on = G.cockpit[2].z > 0.5;
  if (id >= 100000u) {
    let k = id - 100000u;
    return lit380(k % 128u, k / 128u, uv, px);
  }
  let pu = max(px, 0.003);
  let C8 = G.cockpit[8];
  // The clock runs off the hot battery bus; everything else is dark with the bus.
  if (id == 111u) {
    let t = O.params[4].y;
    let hm = floor(t / 3600.0) * 100.0 + floor((t % 3600.0) / 60.0);
    let w = uv * vec2f(1.26, 1.0);
    var c = vec3f(0.9, 0.95, 0.9) * num_at(w, vec2f(0.0, 0.25), hm, 0u, 4u, 0.55, pu * 1.3, 0.0) * 0.8;
    c += vec3f(0.6, 0.65, 0.6) * str_at(w, vec2f(0.0, -0.55), S____, 0.35, pu * 1.3, 0.0) * 0.6;
    return c;
  }
  if (!on) { return vec3f(0.0); }
  let q = uv * vec2f(DU380, 1.0);
  let aa = max(px, 0.0025);
  var c = vec3f(0.0);
  switch id {
    case 100u, 104u: { c = pfd380(q, aa); }
    case 101u, 103u: { c = nd380(q, aa); }
    case 102u: { c = ewd380(q, aa); }
    case 105u: { c = mfd380(q, aa, 0.0); }
    case 107u: { c = mfd380(q, aa, 1.0); }
    case 106u: { c = sd380(q, aa); }
    case 108u, 109u: { c = oit380(uv * vec2f(1.39, 1.0), max(px * 1.4, 0.004), f32(id)); }
    case 110u: { c = isis380(uv, max(px, 0.006)); }
    // The FCU's windows (amber): speed, heading, altitude, V/S.
    case 112u: {
      if (C8.w < 1.0) { c = AB380_A * str_at(uv * vec2f(2.5, 1.0), vec2f(0.0), S____, 1.15, pu * 2.5, 0.0) * 0.8; }
      else { c = AB380_A * num_at(uv * vec2f(2.5, 1.0), vec2f(0.0), round(C8.w), 0u, 3u, 1.15, pu * 2.5, 0.0) * 0.8; }
    }
    case 113u: { c = AB380_A * num_at(uv * vec2f(2.5, 1.0), vec2f(0.0), (round(C8.y) + 359.0) % 360.0 + 1.0, 0u, 3u, 1.15, pu * 2.5, 0.0) * 0.8; }
    case 114u: { c = AB380_A * num_at(uv * vec2f(3.3, 1.0), vec2f(0.0), round(C8.z / 100.0) * 100.0, 0u, 1u, 1.15, pu * 3.3, 0.0) * 0.8; }
    case 115u: {
      let w = uv * vec2f(2.5, 1.0);
      if ((bits380() & 224u) == 64u) { c = AB380_A * num_at(w, vec2f(0.0), round(G.cockpit[9].x / 100.0) * 100.0, 0u, 1u, 1.15, pu * 2.5, 0.0) * 0.8; }
      else { c = AB380_A * str_at(w, vec2f(0.0), S_____, 1.15, pu * 2.5, 0.0) * 0.8; }
    }
    case 116u: { c = AB380_W * num_at(uv * vec2f(2.5, 1.0), vec2f(0.0), 0.0, 1u, 1u, 1.15, pu * 2.5, 0.0) * 0.7; }
    case 117u: {
      // BODY ACCU: 0-5 (x 1000 psi), charged.
      let rl = length(uv);
      let a = atan2(uv.x, uv.y);
      var g = aa_line(rl - 0.85, 0.04, pu * 2.0) * step(abs(a), 2.4);
      let na = -2.4 + 4.8 * (4.95 / 5.0);
      g = max(g, seg_line(uv, vec2f(0.0), vec2f(sin(na), cos(na)) * 0.8, 0.05, pu * 2.0));
      c = vec3f(0.8) * g * 0.5 + AB380_G * aa_line(rl - 0.85, 0.06, pu * 2.0) * step(1.85, a) * step(a, 2.4) * 0.6;
    }
    case 118u, 119u: {
      let w = uv * vec2f(4.2, 1.0);
      c = AB380_G * num_at(w, vec2f(-2.0, 0.0), select(118.7, 121.5, id == 119u), 3u, 1u, 1.1, pu * 4.2, 0.0) * 0.8;
      let f = G.cockpit[1].x;
      if (id == 118u && f > 100.0) { c += AB380_W * num_at(w, vec2f(2.0, 0.0), f, 2u, 1u, 1.1, pu * 4.2, 0.0) * 0.8; }
      else { c += AB380_W * num_at(w, vec2f(2.0, 0.0), select(122.8, 131.725, id == 119u), 3u, 1u, 1.1, pu * 4.2, 0.0) * 0.8; }
    }
    case 120u: {
      // NLG, WLG, BLG: green down and locked, red UNLK in transit.
      let g = O.params[4].z;
      let w = uv * vec2f(3.4, 1.0);
      let cell = clamp(round(w.x / 2.2), -1.0, 1.0);
      let o = vec2f(cell * 2.2, 0.0);
      if (g > 0.99) {
        c = AB380_G * aa_fill(tri380(w, o + vec2f(0.0, -0.6), o + vec2f(-0.7, 0.6), o + vec2f(0.7, 0.6)), pu * 3.4) * 0.9;
      } else if (g > 0.01) {
        c = AB380_R * str_at(w, o, S_UNLK, 0.8, pu * 3.4, 0.0) * 0.9;
      }
    }
    case 121u, 122u: { c = AB380_C * num_at(uv * vec2f(2.6, 1.0), vec2f(0.0), G.cockpit[0].x * 0.01 * 33.8639, 0u, 4u, 1.15, pu * 2.6, 0.0) * 0.8; }
    default: {}
  }
  return c;
}
