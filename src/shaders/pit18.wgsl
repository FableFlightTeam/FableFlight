// The F/A-18C's cockpit (aircraft/fa18/pit.rs): what its screens show, the
// HUD symbology on the combiner, and what the canopy mirrors from inside.
// Appended to plane.wgsl after deck747.wgsl (whose text and line helpers it
// uses), with the string table in front.
//
// Jet instrument params (game/scene.rs `instruments`):
// params[0] IAS kt, altitude ft, vertical speed fpm, heading deg
// params[1] pitch deg, bank deg, turn rate, slip
// params[2] N1 (fraction), EGT C, fuel flow kg/h an engine, fuel on board kg
// params[3] Mach, ground speed kt, radio altitude ft, TAT C
// params[4] throttle 0..1, local time s, gear 0..1, flaps deg

const FLOOR18 = 0.16;  // pit.rs FLOOR
const G18 = vec3f(0.30, 1.0, 0.42);    // the DDIs' and the HUD's green
const LCD18 = vec3f(0.28, 1.0, 0.36);  // the UFC's windows
const IFEI18 = vec3f(0.86, 0.92, 0.84);

// The labels beside a display's twenty buttons (0: none). Top and bottom read
// left to right, the sides top to bottom.
fn ddi_labels(p: vec2f, aa: f32, top: array<u32, 5>, bot: array<u32, 5>, lft: array<u32, 5>, rgt: array<u32, 5>) -> f32 {
  var a = 0.0;
  for (var k = 0; k < 5; k++) {
    let t = f32(k - 2) * 0.375;
    if (top[k] > 0u) { a = max(a, str_at(p, vec2f(t, 0.87), top[k], 0.075, aa, 0.0)); }
    if (bot[k] > 0u) { a = max(a, str_at(p, vec2f(t, -0.87), bot[k], 0.075, aa, 0.0)); }
    if (lft[k] > 0u) { a = max(a, str_at(p, vec2f(-0.93, -t), lft[k], 0.075, aa, -1.0)); }
    if (rgt[k] > 0u) { a = max(a, str_at(p, vec2f(0.93, -t), rgt[k], 0.075, aa, 1.0)); }
  }
  return a;
}

// The left DDI: the ADI page.
fn ddi_adi(p: vec2f, aa: f32) -> f32 {
  let P0 = O.params[0];
  let P1 = O.params[1];
  let pitch = P1.x;
  let bank = P1.y;
  var a = 0.0;
  let k = 0.030;
  if (abs(p.x) < 0.66 && abs(p.y) < 0.66) {
    let q = rot2(p, rad(bank));
    let rel = q.y / k + pitch;
    // Horizon, and the ladder every 5 degrees, dashed below.
    a = max(a, aa_line(q.y + pitch * k, 0.007, aa) * step(0.10, abs(q.x)) * step(abs(q.x), 0.62));
    let st = round(rel / 5.0) * 5.0;
    if (abs(st) > 0.1) {
      let dy = (rel - st) * k;
      let dash = select(1.0, step(0.45, fract(q.x * 9.0)), st < 0.0);
      a = max(a, aa_line(dy, 0.0045, aa) * step(0.12, abs(q.x)) * step(abs(q.x), 0.30) * dash);
      let n = num_at(vec2f(abs(q.x), q.y), vec2f(0.38, (st - pitch) * k), abs(st), 0u, 1u, 0.055, aa, 0.0);
      a = max(a, n);
    }
  }
  // The aircraft: a fixed W.
  let w = array<vec2f, 7>(vec2f(-0.16, 0.0), vec2f(-0.08, 0.0), vec2f(-0.04, -0.05), vec2f(0.0, 0.0), vec2f(0.04, -0.05), vec2f(0.08, 0.0), vec2f(0.16, 0.0));
  for (var i = 0; i < 6; i++) { a = max(a, seg_line(p, w[i], w[i + 1], 0.006, aa)); }
  // Bank scale along the top, its pointer.
  let r = length(p);
  let ang = atan2(p.x, p.y);
  if (p.y > 0.0 && r > 0.50 && r < 0.58) {
    for (var i = -3; i <= 3; i++) {
      let t = rad(f32(i) * select(10.0, 15.0, abs(i) == 3));
      let len = select(0.53, 0.50, i == 0 || abs(i) == 3);
      a = max(a, aa_line((ang - t) * r, 0.005, aa) * step(len, r));
    }
  }
  let pa = rad(-bank);
  let tip = vec2f(sin(pa), cos(pa)) * 0.49;
  let side = vec2f(cos(pa), -sin(pa)) * 0.025;
  a = max(a, seg_line(p, tip, tip - tip * 0.08 + side, 0.004, aa));
  a = max(a, seg_line(p, tip, tip - tip * 0.08 - side, 0.004, aa));
  // Speed and altitude in boxes, heading at the bottom.
  a = max(a, box_line(p, vec2f(-0.56, 0.0), vec2f(0.13, 0.05), 0.004, aa));
  a = max(a, num_at(p, vec2f(-0.56, 0.0), P0.x, 0u, 1u, 0.065, aa, 0.0));
  a = max(a, box_line(p, vec2f(0.56, 0.0), vec2f(0.15, 0.05), 0.004, aa));
  a = max(a, num_at(p, vec2f(0.56, 0.0), round(P0.y / 10.0) * 10.0, 0u, 1u, 0.065, aa, 0.0));
  a = max(a, box_line(p, vec2f(0.0, -0.70), vec2f(0.09, 0.045), 0.004, aa));
  a = max(a, num_at(p, vec2f(0.0, -0.70), round(P0.w), 0u, 3u, 0.06, aa, 0.0));
  a = max(a, num_at(p, vec2f(0.56, -0.12), round(P0.z / 10.0) * 10.0, 0u, 1u, 0.045, aa, 0.0));
  a = max(a, ddi_labels(p, aa, array<u32, 5>(S_ADI, 0u, S_STBY, 0u, S_SCL), array<u32, 5>(S_STORES, S_HSI, S_MENU, S_SA, S_DATA),
                        array<u32, 5>(0u, S_AUTO, 0u, 0u, 0u), array<u32, 5>(S_UFC, 0u, 0u, S_DCLTR, 0u)));
  return a;
}

// The right DDI: the radar's attack page (range while search, a B-scan).
fn ddi_radar(p: vec2f, aa: f32) -> f32 {
  var a = 0.0;
  let c = vec2f(0.0, -0.03);
  let h = vec2f(0.66, 0.66);
  a = max(a, box_line(p, c, h, 0.004, aa));
  let q = p - c;
  // Azimuth ticks top and bottom, range ticks down the left side.
  for (var i = -2; i <= 2; i++) {
    let x = f32(i) * 0.33;
    a = max(a, seg_line(q, vec2f(x, h.y), vec2f(x, h.y - select(0.03, 0.05, i == 0)), 0.004, aa));
    a = max(a, seg_line(q, vec2f(x, -h.y), vec2f(x, -h.y + select(0.03, 0.05, i == 0)), 0.004, aa));
    let y = f32(i) * 0.33;
    a = max(a, seg_line(q, vec2f(-h.x, y), vec2f(-h.x + 0.04, y), 0.004, aa));
  }
  // The antenna sweeping: the azimuth caret along the bottom and a faint scan line.
  let sx = sin(G.time.x * 1.1) * 0.6;
  a = max(a, seg_line(q, vec2f(sx, -h.y - 0.01), vec2f(sx - 0.03, -h.y - 0.06), 0.004, aa));
  a = max(a, seg_line(q, vec2f(sx, -h.y - 0.01), vec2f(sx + 0.03, -h.y - 0.06), 0.004, aa));
  a = max(a, aa_line(q.x - sx, 0.003, aa) * step(abs(q.y), h.y) * 0.25);
  // The elevation caret on the left.
  a = max(a, seg_line(q, vec2f(-h.x - 0.06, 0.06), vec2f(-h.x - 0.02, 0.04), 0.004, aa));
  // A few contacts: bricks drifting slowly down the scope, brighter for a while after the sweep passes.
  for (var i = 0; i < 4; i++) {
    let s = f32(i) * 7.31 + 1.7;
    let bx = (hash1(s) - 0.5) * 1.1;
    let by = fract(hash1(s + 3.3) - G.time.x * 0.004 * (0.5 + hash1(s + 1.1))) * 1.2 - 0.6;
    let age = fract((G.time.x * 1.1 / 6.2831853) - (bx / 1.2 + 0.25) * 0.5);
    let lit = 0.35 + 0.65 * (1.0 - age);
    a = max(a, aa_fill(sd_box(q, vec2f(bx, by), vec2f(0.022, 0.012)), aa) * lit);
  }
  a = max(a, str_at(p, vec2f(-0.80, 0.75), S_40, 0.07, aa, -1.0));
  a = max(a, ddi_labels(p, aa, array<u32, 5>(S_RWS, 0u, 0u, S_STT, S_RSET), array<u32, 5>(0u, S_SIL, S_MENU, 0u, S_TWS),
                        array<u32, 5>(0u, S_AZ, S_EL, 0u, 0u), array<u32, 5>(S_OPR, 0u, 0u, S_SCL, 0u)));
  return a;
}

// The AMPCD: a heading-up colour moving map under the HSI's compass rose.
fn ampcd(p: vec2f, aa: f32) -> vec3f {
  let P0 = O.params[0];
  let hdg = P0.w;
  let c = vec2f(0.0, -0.22);
  let q = p - c;
  // The chart: water, low ground, hills, a road or two.
  let m = rot2(q, -rad(hdg)) * 0.5 + vec2f(0.37, 0.61) + vec2f(sin(G.time.x * 0.01), cos(G.time.x * 0.013)) * 0.05;
  let land = nz(vec3f(m * 0.6, 0.37)).g + 0.15 * nz(vec3f(m * 2.4, 0.11)).r;
  var col = mix(vec3f(0.05, 0.12, 0.35), vec3f(0.25, 0.33, 0.16), smoothstep(0.47, 0.5, land));
  col = mix(col, vec3f(0.42, 0.33, 0.20), smoothstep(0.62, 0.75, land));
  col = mix(col, vec3f(0.85, 0.75, 0.55), smoothstep(0.80, 0.86, land));
  let road = aa_line(nz(vec3f(m * 1.3, 0.73)).b - 0.5, 0.006, aa * 2.0) * smoothstep(0.5, 0.52, land);
  col = put(col, vec3f(0.85, 0.55, 0.25), road);
  col *= 0.75;
  // The compass rose: ticks every 5 degrees, longer every 10, cardinal letters, numbers every 30.
  let r = length(q);
  let ang = atan2(q.x, q.y) + rad(hdg);
  let deg = ang * 57.29578;
  let d5 = abs(deg / 5.0 - round(deg / 5.0)) * 5.0;
  let len = select(0.03, 0.055, abs(deg / 10.0 - round(deg / 10.0)) < 0.01 || d5 < 0.01 && abs(fract(deg / 10.0 + 0.5) - 0.5) < 0.01);
  var ink = aa_line(d5 * 0.0174533 * r, 0.004, aa) * step(0.60 - len, r) * step(r, 0.60);
  ink = max(ink, aa_line(r - 0.60, 0.003, aa));
  for (var i = 0; i < 12; i++) {
    let a0 = rad(f32(i) * 30.0 - hdg);
    let pc = c + vec2f(sin(a0), cos(a0)) * 0.48;
    var s = 0u;
    switch i { case 0: { s = S_N; } case 3: { s = S_E; } case 6: { s = S_S; } case 9: { s = S_W; } default: {} }
    if (s > 0u) { ink = max(ink, str_at(p, pc, s, 0.075, aa, 0.0)); }
    else { ink = max(ink, num_at(p, pc, f32(i) * 3.0, 0u, 1u, 0.06, aa, 0.0)); }
  }
  col = put(col, vec3f(0.95), ink);
  // The course to the next waypoint (magenta), the waypoint, the aircraft.
  let brg = rad(40.0 - hdg);
  let dir = vec2f(sin(brg), cos(brg));
  let wp = c + dir * 0.42;
  col = put(col, vec3f(1.0, 0.3, 1.0), seg_line(p, c, wp, 0.006, aa));
  col = put(col, vec3f(1.0, 0.3, 1.0), aa_line(length(p - wp) - 0.025, 0.005, aa));
  let ac = array<vec2f, 4>(vec2f(0.0, 0.06), vec2f(0.0, -0.06), vec2f(-0.05, 0.0), vec2f(0.05, 0.0));
  col = put(col, vec3f(1.0), max(seg_line(q, ac[0], ac[1], 0.008, aa), seg_line(q, ac[2], ac[3], 0.008, aa)));
  col = put(col, vec3f(1.0), seg_line(q, vec2f(-0.025, -0.05), vec2f(0.025, -0.05), 0.006, aa));
  // Heading box, the labels.
  col = put(col, vec3f(0.0), aa_fill(sd_box(p, vec2f(0.0, 0.62), vec2f(0.09, 0.05)), aa));
  col = put(col, vec3f(0.95), box_line(p, vec2f(0.0, 0.62), vec2f(0.09, 0.05), 0.004, aa));
  col = put(col, vec3f(0.95), num_at(p, vec2f(0.0, 0.62), round(hdg), 0u, 3u, 0.06, aa, 0.0));
  let lab = ddi_labels(p, aa, array<u32, 5>(S_HSI, S_MAP, 0u, S_TCN, S_WYPT), array<u32, 5>(S_DATA, S_SCL, S_MENU, S_SEQ1, S_TAC),
                       array<u32, 5>(0u, S_AUTO, 0u, 0u, S_DCLTR), array<u32, 5>(0u, S_GS, S_RNG, 0u, 0u));
  col = put(col, G18, lab);
  return col * step(abs(p.x), 1.0) * step(abs(p.y), 1.0);
}

// The RWR scope: range rings, the aircraft in the middle, the threats round it.
fn rwr(p: vec2f, aa: f32) -> f32 {
  let r = length(p);
  var a = max(aa_line(r - 0.33, 0.006, aa), aa_line(r - 0.66, 0.006, aa));
  a = max(a, aa_line(r - 0.96, 0.008, aa));
  a = max(a, max(aa_line(p.x, 0.005, aa), aa_line(p.y, 0.005, aa)) * step(r, 0.12));
  let hdg = rad(O.params[0].w);
  let threats = array<vec3f, 3>(vec3f(rad(35.0), 0.55, 2.0), vec3f(rad(210.0), 0.78, 6.0), vec3f(rad(300.0), 0.42, 4.0));
  for (var i = 0; i < 3; i++) {
    let t = threats[i];
    let pc = vec2f(sin(t.x - hdg), cos(t.x - hdg)) * t.y;
    a = max(a, num_at(p, pc, t.z, 0u, 1u, 0.16, aa, 0.0));
    if (i == 0) { a = max(a, aa_line(sd_box(rot2(p - pc, 0.785), vec2f(0.0), vec2f(0.1)), 0.008, aa)); }
  }
  return a;
}

// The Hornet's IFEI (pit.rs: two tall windows either side of its button
// column, 0.030 x 0.052 m). The left: RPM, TEMP, FF (pph x 100), NOZ, OIL,
// the labels down the middle between the left and right engines' columns
// (the simulator runs both engines alike, so both columns read the same).
fn ifei_eng18(uv: vec2f, aa: f32) -> f32 {
  let q = uv * vec2f(0.577, 1.0);
  let P2 = O.params[2];
  let x = sat((P2.x - 0.62) / 0.38);
  let ab = burner();
  let vals = array<f32, 5>(round(70.0 + 30.0 * x + ab * 2.0), round(P2.y + ab * 60.0), round(P2.z * 2.2046 / 100.0 * (1.0 + ab * 2.5)), round(mix(78.0, 4.0, x) + ab * 70.0), round(42.0 + 48.0 * x));
  let names = array<u32, 5>(S_RPM, S_TEMP, S_FF, S_NOZ, S_OIL);
  var a = 0.0;
  for (var i = 0; i < 5; i++) {
    let y = 0.78 - f32(i) * 0.39;
    a = max(a, str_at(q, vec2f(0.0, y - 0.12), names[i], 0.075, aa, 0.0));
    a = max(a, num_at(q, vec2f(-0.07, y + 0.02), vals[i], 0u, 1u, 0.13, aa, 1.0));
    a = max(a, num_at(q, vec2f(0.53, y + 0.02), vals[i], 0u, 1u, 0.13, aa, 1.0));
  }
  return a;
}
// The right: total and internal fuel (lb), the bingo setting, the time of day.
fn ifei_fuel18(uv: vec2f, aa: f32) -> f32 {
  let q = uv * vec2f(0.577, 1.0);
  let P4 = O.params[4];
  let lb = round(O.params[2].w * 2.2046 / 10.0) * 10.0;
  var a = num_at(q, vec2f(0.38, 0.76), lb, 0u, 1u, 0.15, aa, 1.0);
  a = max(a, str_at(q, vec2f(0.48, 0.76), S_T, 0.10, aa, 0.0));
  a = max(a, num_at(q, vec2f(0.38, 0.46), lb, 0u, 1u, 0.15, aa, 1.0));
  a = max(a, str_at(q, vec2f(0.48, 0.46), S_I, 0.10, aa, 0.0));
  a = max(a, str_at(q, vec2f(0.0, 0.16), S_BINGO, 0.08, aa, 0.0));
  a = max(a, num_at(q, vec2f(0.38, -0.08), 3000.0, 0u, 1u, 0.13, aa, 1.0));
  let t = P4.y;
  let hh = floor(t / 3600.0) % 24.0;
  let mm = floor(t / 60.0) % 60.0;
  let ss = floor(t) % 60.0;
  let tv = array<f32, 3>(hh, mm, ss);
  for (var i = 0; i < 3; i++) {
    let v = tv[i];
    a = max(a, num_at(q, vec2f(-0.36 + f32(i) * 0.36, -0.68), v, 0u, 2u, 0.12, aa, 0.0));
  }
  for (var i = 0; i < 2; i++) {
    let x = -0.18 + f32(i) * 0.36;
    a = max(a, max(aa_fill(length(q - vec2f(x, -0.65)) - 0.012, aa), aa_fill(length(q - vec2f(x, -0.71)) - 0.012, aa)));
  }
  return a;
}

// The Hornet's left DDI: the EADI page (A1-F18AC-NFM-000 figure 2-23 and
// 2.13.4.3, MC OFP 13C and up): the attitude ball, its ground hatched, the
// pitch scale every 10 degrees across the horizon, the zenith circle and the
// nadir's crossed circle; airspeed and altitude boxed at the top, the
// climb rate over the altitude; the turn indicator's boxes under the ball;
// INS, MENU and STBY (boxed) along the bottom.
fn ddi_eadi18(p: vec2f, aa: f32) -> f32 {
  let P0 = O.params[0];
  let P1 = O.params[1];
  let pitch = P1.x;
  let bank = P1.y;
  let c = vec2f(0.0, 0.02);
  let R = 0.60;
  var a = 0.0;
  let d = p - c;
  let r = length(d);
  a = max(a, aa_line(r - R, 0.006, aa));
  if (r < R) {
    let q = rot2(d, rad(bank));
    // the height on the ball of a line `l` degrees up, seen from the front
    let hy = R * sin(rad(clamp(0.0 - pitch, -90.0, 90.0)));
    // ground: hatched below the horizon
    if (q.y < hy && abs(pitch) < 90.0) {
      a = max(a, aa_line(fract((q.x - q.y) * 14.0) - 0.5, 0.11, aa * 14.0) * 0.8);
    }
    a = max(a, aa_line(q.y - hy, 0.006, aa));
    // the pitch scale: a line square to the horizon, ticked and numbered every 10 degrees
    for (var i = -9; i <= 9; i++) {
      let l = f32(i) * 10.0;
      let e = l - pitch;
      if (abs(e) >= 89.0) { continue; }
      let y = R * sin(rad(e));
      let half = select(0.035, 0.07, i == 0);
      a = max(a, aa_line(q.y - y, 0.005, aa) * step(abs(q.x), half));
      if (i != 0) { a = max(a, num_at(q, vec2f(0.055, y + 0.025), abs(l), 0u, 1u, 0.05, aa, -1.0)); }
    }
    let ylo = R * sin(rad(clamp(-90.0 - pitch, -89.0, 89.0)));
    let yhi = R * sin(rad(clamp(90.0 - pitch, -89.0, 89.0)));
    a = max(a, aa_line(q.x, 0.005, aa) * step(ylo, q.y) * step(q.y, yhi) * step(abs(q.y - hy), 0.42));
    // zenith and nadir
    let zy = R * sin(rad(90.0 - pitch));
    if (90.0 - pitch < 89.0) { a = max(a, aa_line(length(q - vec2f(0.0, zy)) - 0.03, 0.005, aa)); }
    let ny = R * sin(rad(-90.0 - pitch));
    if (-90.0 - pitch > -89.0) {
      let nq = q - vec2f(0.0, ny);
      a = max(a, aa_line(length(nq) - 0.03, 0.005, aa));
      a = max(a, max(aa_line(nq.x - nq.y, 0.005, aa), aa_line(nq.x + nq.y, 0.005, aa)) * step(length(nq), 0.03));
    }
  }
  // the aircraft: a fixed waterline symbol in the middle
  let w = array<vec2f, 6>(vec2f(-0.14, 0.0), vec2f(-0.07, 0.0), vec2f(-0.035, -0.045), vec2f(0.0, 0.0), vec2f(0.035, -0.045), vec2f(0.07, 0.0));
  for (var i = 0; i < 5; i++) { a = max(a, seg_line(p - c, w[i], w[i + 1], 0.006, aa)); }
  a = max(a, seg_line(p - c, vec2f(0.07, 0.0), vec2f(0.14, 0.0), 0.006, aa));
  // airspeed and altitude, the climb rate over the altitude
  a = max(a, box_line(p, vec2f(-0.58, 0.70), vec2f(0.12, 0.045), 0.004, aa));
  a = max(a, num_at(p, vec2f(-0.58, 0.70), round(P0.x), 0u, 1u, 0.055, aa, 0.0));
  a = max(a, box_line(p, vec2f(0.56, 0.70), vec2f(0.14, 0.045), 0.004, aa));
  a = max(a, num_at(p, vec2f(0.56, 0.70), round(P0.y / 10.0) * 10.0, 0u, 1u, 0.055, aa, 0.0));
  a = max(a, num_at(p, vec2f(0.69, 0.79), round(P0.z / 10.0) * 10.0, 0u, 1u, 0.045, aa, 1.0));
  // the turn indicator: three boxes, the lower one sliding under an end one at a standard rate turn
  for (var i = -1; i <= 1; i++) {
    a = max(a, box_line(p, vec2f(f32(i) * 0.12, -0.645), vec2f(0.045, 0.022), 0.004, aa));
  }
  let tr = clamp(P1.z / 3.0, -1.4, 1.4) * 0.12;
  a = max(a, box_line(p, vec2f(tr, -0.70), vec2f(0.045, 0.022), 0.004, aa));
  a = max(a, ddi_labels(p, aa, array<u32, 5>(0u, 0u, 0u, 0u, 0u), array<u32, 5>(S_INS, 0u, S_MENU, 0u, S_STBY),
                        array<u32, 5>(0u, 0u, 0u, 0u, 0u), array<u32, 5>(0u, 0u, 0u, 0u, 0u)));
  a = max(a, box_line(p, vec2f(0.75, -0.87), vec2f(0.11, 0.05), 0.004, aa));
  return a;
}

fn display18(id: u32, uv: vec2f, px: f32) -> vec3f {
  let aa = max(px * 1.1, 0.004);
  let P2 = O.params[2];
  let P4 = O.params[4];
  let bg = vec3f(0.0, 0.010, 0.004);
  switch id {
    case 40u: {
      // (The Hornet's own EADI page; the Raptor and Blackbird keep ddi_adi.)
      if (kind() == 2u) { return mix(bg, G18, ddi_eadi18(uv, aa)); }
      return mix(bg, G18, ddi_adi(uv, aa));
    }
    case 41u: { return mix(bg, G18, ddi_radar(uv, aa)); }
    case 42u: { return ampcd(uv, aa); }
    case 43u: {
      // The scratchpad: the TACAN channel being entered.
      let q = uv * vec2f(4.0, 1.0);
      return mix(vec3f(0.0, 0.02, 0.006), LCD18, max(str_at(q, vec2f(3.3, 0.0), S_71X, 1.1, aa * 4.0, 1.0), str_at(q, vec2f(-3.3, 0.0), S_TCN, 1.1, aa * 4.0, -1.0)));
    }
    case 44u, 45u, 46u, 47u, 48u: {
      let k = id - 44u;
      let words = array<u32, 5>(S_T_R, S_RCV, S_A_A, S_X, S_Y);
      let q = uv * vec2f(2.7, 1.0);
      var a = str_at(q, vec2f(0.4, 0.0), words[k], 1.0, aa * 3.0, 0.0);
      // The cue: a colon by the selected option.
      if (k == 0u) { a = max(a, max(aa_fill(length(q - vec2f(-1.6, 0.3)) - 0.13, aa * 3.0), aa_fill(length(q - vec2f(-1.6, -0.3)) - 0.13, aa * 3.0))); }
      return mix(vec3f(0.0, 0.02, 0.006), LCD18, a);
    }
    case 49u: { return mix(vec3f(0.0, 0.02, 0.006), LCD18, num_at(uv, vec2f(0.0), 2.0, 0u, 1u, 1.3, aa * 2.0, 0.0)); }
    case 50u: { return mix(vec3f(0.0, 0.02, 0.006), LCD18, str_at(uv, vec2f(0.0), S_M, 1.3, aa * 2.0, 0.0)); }
    case 51u: {
      // (The Hornet's IFEI windows are taller and narrower: ifei_eng18.)
      if (kind() == 2u) { return mix(vec3f(0.006), IFEI18, ifei_eng18(uv, aa)); }
      // IFEI, engines: RPM, exhaust temperature, fuel flow (pph x 100), nozzle position, oil pressure.
      let q = uv * vec2f(0.84, 1.0);
      let n1 = P2.x;
      let x = sat((n1 - 0.62) / 0.38);
      let ab = burner();
      let vals = array<f32, 5>(round(70.0 + 30.0 * x + ab * 2.0), round(P2.y + ab * 60.0), round(P2.z * 2.2046 / 100.0 * (1.0 + ab * 2.5)), round(mix(78.0, 4.0, x) + ab * 70.0), round(42.0 + 48.0 * x));
      let names = array<u32, 5>(S_RPM, S_TEMP, S_FF, S_NOZ, S_OIL);
      var a = 0.0;
      for (var i = 0; i < 5; i++) {
        let y = 0.76 - f32(i) * 0.38;
        a = max(a, str_at(q, vec2f(0.0, y), names[i], 0.10, aa, 0.0));
        a = max(a, num_at(q, vec2f(-0.18, y), vals[i], 0u, 1u, 0.17, aa, 1.0));
        a = max(a, num_at(q, vec2f(0.62, y), vals[i], 0u, 1u, 0.17, aa, 1.0));
      }
      return mix(vec3f(0.006), IFEI18, a);
    }
    case 52u: {
      if (kind() == 2u) { return mix(vec3f(0.006), IFEI18, ifei_fuel18(uv, aa)); }
      // IFEI, fuel: total and internal (lb), the bingo setting, the time of day.
      let q = uv * vec2f(0.84, 1.0);
      let lb = round(P2.w * 2.2046 / 10.0) * 10.0;
      var a = num_at(q, vec2f(0.50, 0.70), lb, 0u, 1u, 0.20, aa, 1.0);
      a = max(a, str_at(q, vec2f(0.68, 0.70), S_T, 0.13, aa, 0.0));
      a = max(a, num_at(q, vec2f(0.50, 0.36), lb, 0u, 1u, 0.20, aa, 1.0));
      a = max(a, str_at(q, vec2f(0.68, 0.36), S_I, 0.13, aa, 0.0));
      a = max(a, str_at(q, vec2f(0.0, 0.06), S_BINGO, 0.10, aa, 0.0));
      a = max(a, num_at(q, vec2f(0.50, -0.20), 3000.0, 0u, 1u, 0.17, aa, 1.0));
      let t = P4.y;
      let hh = floor(t / 3600.0) % 24.0;
      let mm = floor(t / 60.0) % 60.0;
      let ss = floor(t) % 60.0;
      a = max(a, num_at(q, vec2f(-0.48, -0.70), hh, 0u, 2u, 0.15, aa, 0.0));
      a = max(a, num_at(q, vec2f(-0.08, -0.70), mm, 0u, 2u, 0.15, aa, 0.0));
      a = max(a, num_at(q, vec2f(0.32, -0.70), ss, 0u, 2u, 0.15, aa, 0.0));
      for (var i = 0; i < 2; i++) {
        let x = -0.28 + f32(i) * 0.40;
        a = max(a, max(aa_fill(length(q - vec2f(x, -0.66)) - 0.014, aa), aa_fill(length(q - vec2f(x, -0.74)) - 0.014, aa)));
      }
      return mix(vec3f(0.006), IFEI18, a);
    }
    case 53u: { return mix(vec3f(0.0, 0.012, 0.004), G18, rwr(uv, aa)); }
    default: {}
  }
  return bg;
}

// ---------------------------------------------------------------- HUD

// The legacy Hornet's NAV master mode symbology (A1-F18AC-NFM-000, figure
// 2-26 and 2.13.4.8.11), in degrees from the waterline (x right, y up): the
// 30 degree heading scale on top with its caret; airspeed and altitude boxes
// whose tops sit on the waterline, the climb rate over the altitude box;
// angle of attack, Mach and g down the left; the velocity vector, the
// flight path/pitch ladder turning about it, every 5 degrees, solid above
// the horizon and dashed below, its lines bent toward the horizon by half
// their angle with their ends ticked toward it and numbered at both ends;
// the bank scale at the bottom. Gear down: Mach and g go, the waterline
// symbol, the AOA bracket and the extended horizon appear. (Only the Hornet
// draws this: plane.wgsl calls hud18 for kind 2.)

// The pitch ladder at r: the point in the frame centred on the velocity
// vector and turned with the bank; gamma the flight path angle.
fn hud_ladder(r: vec2f, gamma: f32, ext: bool, w: f32, aa: f32) -> f32 {
  var a = 0.0;
  let ax = abs(r.x);
  let base = round((r.y + gamma) / 5.0);
  let xin = 1.9;
  let xout = 4.8;
  for (var k = -2; k <= 2; k++) {
    let L = (base + f32(k)) * 5.0;
    if (abs(L) > 90.0) { continue; }
    let y0 = L - gamma;
    if (abs(L) < 0.1) {
      a = max(a, aa_line(r.y - y0, w, aa) * step(xin, ax) * step(ax, select(7.0, 10.5, ext)));
      continue;
    }
    let slope = tan(rad(abs(L) * 0.5)) * sign(L);
    let ly = y0 - slope * (ax - xin);
    var seg = aa_line(r.y - ly, w, aa) * step(xin, ax) * step(ax, xout);
    if (L < 0.0) { seg *= step(0.38, fract((ax - xin) / 1.45)); }
    a = max(a, seg);
    // The tick at the outer end, toward the horizon, and the number beyond it.
    let ye = y0 - slope * (xout - xin);
    let tick = -sign(L) * 0.55;
    a = max(a, aa_line(ax - xout, w, aa) * step(min(ye, ye + tick), r.y) * step(r.y, max(ye, ye + tick)));
    a = max(a, num_at(r, vec2f(sign(r.x) * (xout + 0.95), ye + tick * 0.5), abs(L), 0u, 1u, 0.40, aa, 0.0));
  }
  return a;
}

// An alpha, drawn as the HUD draws it: an open loop and two strokes.
fn hud_alpha(q: vec2f, c: vec2f, w: f32, aa: f32) -> f32 {
  let p = q - c;
  let e = length(p / vec2f(0.15, 0.13)) - 1.0;
  var a = aa_line(e * 0.14, w, aa) * step(p.x, 0.04);
  a = max(a, seg_line(p, vec2f(0.02, 0.0), vec2f(0.24, 0.17), w, aa));
  a = max(a, seg_line(p, vec2f(0.02, 0.0), vec2f(0.24, -0.17), w, aa));
  return a;
}

fn hud_ink(q: vec2f, aa: f32) -> f32 {
  let P0 = O.params[0];
  let P1 = O.params[1];
  let P3 = O.params[3];
  let P4 = O.params[4];
  let pitch = P1.x;
  let bank = P1.y;
  let gear = P4.z > 0.5;
  let w = 0.028;
  var a = 0.0;
  // The velocity vector: where the aircraft is going (flight path angle from
  // the climb rate and ground speed; the angle of attack is the difference),
  // held within 8 degrees of the optical centre, 4 degrees under the waterline.
  let gamma = degrees(atan2(P0.z / 196.85, max(P3.y, 30.0) * 0.5144));
  let alpha = clamp((pitch - gamma) / max(cos(rad(bank)), 0.4), -6.0, 30.0);
  let fpm = vec2f(0.0, max(-alpha, -12.0));
  let f = q - fpm;
  a = max(a, aa_line(length(f) - 0.45, w, aa));
  a = max(a, seg_line(f, vec2f(0.45, 0.0), vec2f(1.25, 0.0), w, aa));
  a = max(a, seg_line(f, vec2f(-0.45, 0.0), vec2f(-1.25, 0.0), w, aa));
  a = max(a, seg_line(f, vec2f(0.0, 0.45), vec2f(0.0, 0.95), w, aa));
  // The flight path/pitch ladder, turning about the velocity vector.
  a = max(a, hud_ladder(rot2(f, rad(bank)), pitch + fpm.y, gear, w, aa));
  if (gear) {
    // The waterline symbol, and the AOA bracket beside the velocity vector:
    // centred on it at the optimum 8.1 degrees, lower as the AOA grows.
    let wl = array<vec2f, 6>(vec2f(-1.1, 0.0), vec2f(-0.55, 0.0), vec2f(-0.28, -0.45), vec2f(0.0, 0.0), vec2f(0.28, -0.45), vec2f(0.55, 0.0));
    for (var i = 0; i < 5; i++) { a = max(a, seg_line(q, wl[i], wl[i + 1], w, aa)); }
    a = max(a, seg_line(q, vec2f(0.55, 0.0), vec2f(1.1, 0.0), w, aa));
    let bc = fpm + vec2f(-1.55, clamp(8.1 - alpha, -6.0, 6.0));
    a = max(a, seg_line(q, bc + vec2f(0.0, -1.2), bc + vec2f(0.0, 1.2), w, aa));
    a = max(a, seg_line(q, bc + vec2f(0.0, 1.2), bc + vec2f(0.38, 1.2), w, aa));
    a = max(a, seg_line(q, bc + vec2f(0.0, -1.2), bc + vec2f(0.38, -1.2), w, aa));
  }
  // The heading scale: a tick every 5 degrees, longer and numbered (three
  // digits) every 10, 30 degrees of it in view, the caret under it.
  let hdg = P0.w;
  let hy = 1.25;
  let s = 0.40;
  let hx = q.x / s + hdg;
  let h5 = round(hx / 5.0) * 5.0;
  if (abs(q.x) < 6.2) {
    let tall = abs(h5 / 10.0 - round(h5 / 10.0)) < 0.01;
    a = max(a, aa_line((hx - h5) * s, w, aa) * step(hy, q.y) * step(q.y, hy + select(0.22, 0.42, tall)));
    if (tall) {
      let hv = (h5 + 360.0) % 360.0;
      a = max(a, num_at(q, vec2f((h5 - hdg) * s, hy + 0.80), round(hv), 0u, 3u, 0.38, aa, 0.0));
    }
  }
  a = max(a, seg_line(q, vec2f(0.0, hy - 0.06), vec2f(-0.2, hy - 0.36), w, aa));
  a = max(a, seg_line(q, vec2f(0.0, hy - 0.06), vec2f(0.2, hy - 0.36), w, aa));
  // Airspeed and altitude in boxes with their tops on the waterline, the
  // climb rate over the altitude.
  a = max(a, box_line(q, vec2f(-4.8, -0.38), vec2f(0.85, 0.34), w, aa));
  a = max(a, num_at(q, vec2f(-4.8, -0.38), round(P0.x), 0u, 1u, 0.45, aa, 0.0));
  a = max(a, box_line(q, vec2f(4.8, -0.38), vec2f(1.05, 0.34), w, aa));
  a = max(a, num_at(q, vec2f(4.8, -0.38), round(P0.y / 10.0) * 10.0, 0u, 1u, 0.45, aa, 0.0));
  a = max(a, num_at(q, vec2f(5.7, 0.42), round(P0.z / 10.0) * 10.0, 0u, 1u, 0.36, aa, 1.0));
  // Angle of attack, Mach and g down the left (Mach and g not with the gear down).
  let lx = -5.55;
  a = max(a, hud_alpha(q, vec2f(lx, -1.55), w, aa));
  a = max(a, num_at(q, vec2f(lx + 0.45, -1.55), alpha, 1u, 1u, 0.36, aa, -1.0));
  if (!gear) {
    a = max(a, str_at(q, vec2f(lx, -2.25), S_M, 0.36, aa, 0.0));
    a = max(a, num_at(q, vec2f(lx + 0.45, -2.25), P3.x, 2u, 1u, 0.36, aa, -1.0));
    a = max(a, str_at(q, vec2f(lx, -2.95), S_G, 0.36, aa, 0.0));
    a = max(a, num_at(q, vec2f(lx + 0.45, -2.95), 1.0 / max(cos(rad(bank)), 0.15), 1u, 1u, 0.36, aa, -1.0));
  }
  // The bank angle scale at the bottom: ticks at 0, 5, 10, 15, 20, 30, 45, the pointer.
  let bc2 = vec2f(0.0, 2.0);
  let br = q - bc2;
  let bl = length(br);
  let ba = atan2(br.x, -br.y) * 57.29578;
  if (bl > 9.6 && bl < 10.3 && abs(ba) < 50.0) {
    let ticks = array<f32, 7>(0.0, 5.0, 10.0, 15.0, 20.0, 30.0, 45.0);
    for (var i = 0; i < 7; i++) {
      let len = select(0.35, 0.6, i == 0 || i == 2 || i == 5 || i == 6);
      a = max(a, aa_line((abs(ba) - ticks[i]) * 0.01745 * bl, w, aa) * step(bl, 9.6 + len));
    }
  }
  let pa = rad(clamp(-bank, -45.0, 45.0));
  let tip = bc2 + vec2f(sin(pa), -cos(pa)) * 9.5;
  let side = vec2f(cos(pa), sin(pa)) * 0.25;
  a = max(a, seg_line(q, tip, tip + (tip - bc2) * -0.05 + side, w, aa));
  a = max(a, seg_line(q, tip, tip + (tip - bc2) * -0.05 - side, w, aa));
  return a;
}

fn hud18(in: VOut, px: f32) -> vec4f {
  let V = normalize(in.P);
  let ml = transpose(mat3x3f(O.model[0].xyz, O.model[1].xyz, O.model[2].xyz));
  let d = ml * V;
  let q = vec2f(degrees(atan2(d.x, -d.z)), degrees(atan2(d.y, length(d.xz))));
  let aa = max(degrees(px / max(length(in.P), 0.05)), 0.002) * 1.3;
  let ink = hud_ink(q, aa);
  let l = light_at(in.P);
  let night = 1.0 - smoothstep(-0.08, 0.1, dot(l.upn, G.sun_dir.xyz));
  // Bright enough to read against a sunlit cloud by day, turned well down at night.
  let k = G.sun_dir.w * mix(0.16, 0.010, night);
  // The combiner's coating mirrors a little green-gold of the sky.
  let coat = vec3f(0.04, 0.05, 0.03) * l.amb;
  return vec4f(G18 * ink * k + coat, 0.06);
}

// What the canopy mirrors seen from the seat: the grey cockpit (lit by the
// sun when it reaches in) below, darkness above.
fn pit_mirror(p0: vec3f, r: vec3f, l: Light, ls: vec3f) -> vec3f {
  let down = sat(-r.y * 2.5 + 0.2);
  let n = 0.6 + 0.8 * nz(r * 1.3 + p0 * 0.7).r;
  return (l.amb * (0.012 + 0.035 * down) + l.sun * max(ls.y, 0.0) * 0.025 * down) * n;
}

// ---------------------------------------------------------------- the F-22A's displays (kind 4)

// The Raptor's six colour LCDs, its ICP windows and its HUD (aircraft/f22/pit.rs
// `screens`; plane.wgsl sends ids 40-47 here only for kind 4). After the USAF
// museum's F-22A (its displays showing sample pages) and the public
// descriptions: black backgrounds; range rings in dark blue; the ownship
// white; friendly tracks green, other tracks cyan, hostile red, unknown
// yellow; text white, green and magenta. Formats beyond what photographs
// show are estimates: the real pages are not public. The tracks, threats
// and stores shown are a fixed scenario, not simulated sensors.

const BLUE22 = vec3f(0.10, 0.16, 0.95);
const CYAN22 = vec3f(0.20, 0.85, 1.0);
const GRN22 = vec3f(0.25, 1.0, 0.30);
const RED22 = vec3f(1.0, 0.12, 0.08);
const YEL22 = vec3f(1.0, 0.90, 0.15);
const MAG22 = vec3f(1.0, 0.25, 0.95);
const WHT22 = vec3f(0.92, 0.94, 0.95);

// The ownship: a small white aircraft outline pointing up.
fn own22(p: vec2f, c: vec2f, s: f32, aa: f32) -> f32 {
  let q = (p - c) / s;
  var a = seg_line(q, vec2f(0.0, 1.0), vec2f(0.0, -0.9), 0.09, aa / s);
  a = max(a, seg_line(q, vec2f(-0.85, -0.05), vec2f(0.0, 0.35), 0.09, aa / s));
  a = max(a, seg_line(q, vec2f(0.85, -0.05), vec2f(0.0, 0.35), 0.09, aa / s));
  a = max(a, seg_line(q, vec2f(-0.4, -0.9), vec2f(0.4, -0.9), 0.09, aa / s));
  return a;
}
// A track: 0 friendly (a circle), 1 other (a circle with a dot), 2 hostile (a
// chevron), 3 unknown (a square); a velocity stick toward `dir`.
fn trk22(p: vec2f, c: vec2f, dir: vec2f, kind: u32, s: f32, aa: f32) -> f32 {
  let q = p - c;
  var a = seg_line(q, dir * s, dir * s * 2.6, s * 0.16, aa);
  switch kind {
    case 0u: { a = max(a, aa_line(length(q) - s * 0.8, s * 0.16, aa)); }
    case 1u: { a = max(max(a, aa_line(length(q) - s * 0.8, s * 0.16, aa)), aa_fill(length(q) - s * 0.25, aa)); }
    case 2u: {
      let side = vec2f(dir.y, -dir.x);
      a = max(a, seg_line(q, dir * s, -dir * s * 0.7 + side * s, s * 0.16, aa));
      a = max(a, seg_line(q, dir * s, -dir * s * 0.7 - side * s, s * 0.16, aa));
    }
    default: { a = max(a, box_line(q, vec2f(0.0), vec2f(s * 0.75), s * 0.14, aa)); }
  }
  return a;
}
// The labels for the keys round a display (white, small): top and bottom rows.
fn labels22(p: vec2f, aa: f32, top: array<u32, 5>, bot: array<u32, 5>) -> f32 {
  var a = 0.0;
  for (var k = 0; k < 5; k++) {
    let t = f32(k - 2) * 0.40;
    if (top[k] > 0u) { a = max(a, str_at(p, vec2f(t, 0.90), top[k], 0.065, aa, 0.0)); }
    if (bot[k] > 0u) { a = max(a, str_at(p, vec2f(t, -0.93), bot[k], 0.065, aa, 0.0)); }
  }
  return a;
}
// Where the fixed scenario's aircraft are, in nautical miles east and north of
// the ownship (they fly along with it), which way each points, and its kind.
fn scen22(i: i32) -> vec4f {
  switch i {
    case 0: { return vec4f(-6.0, 52.0, 180.0, 1.0); }
    case 1: { return vec4f(-2.0, 55.0, 185.0, 1.0); }
    case 2: { return vec4f(5.0, 40.0, 190.0, 1.0); }
    case 3: { return vec4f(-30.0, 62.0, 120.0, 2.0); }
    case 4: { return vec4f(-18.0, -6.0, 0.0, 0.0); }
    default: { return vec4f(-12.0, -14.0, 0.0, 0.0); }
  }
}
// A scenario point turned heading up (nm right, nm ahead).
fn rel22(e: vec2f, hdg: f32) -> vec2f {
  let a0 = rad(-hdg);
  return vec2f(e.x * cos(a0) + e.y * sin(a0), -e.x * sin(a0) + e.y * cos(a0));
}

// The PMFD: the tactical situation display, heading up, the ownship low in the middle.
fn pmfd22(p: vec2f, aa: f32) -> vec3f {
  let hdg = O.params[0].w;
  let o = vec2f(0.0, -0.45);
  let rng = 80.0;
  let k = 1.15 / rng;
  var col = vec3f(0.0);
  let q = p - o;
  let r = length(q);
  let ang = atan2(q.x, q.y);
  // Range arcs at half and full range, the outer one a compass rose.
  col = put(col, BLUE22, aa_line(r - 0.575, 0.004, aa) * step(-0.45, p.y));
  col = put(col, BLUE22, aa_line(r - 1.15, 0.004, aa) * step(abs(ang), 1.2));
  let deg = degrees(ang) + hdg;
  let d10 = abs(deg / 10.0 - round(deg / 10.0)) * 10.0;
  col = put(col, BLUE22, aa_line(d10 * 0.01745 * r, 0.004, aa) * step(1.15, r) * step(r, 1.19) * step(abs(ang), 1.2));
  for (var i = -3; i <= 3; i++) {
    let h = round(hdg / 30.0) * 30.0 + f32(i) * 30.0;
    let a0 = rad(h - hdg);
    if (abs(a0) < 1.15) {
      let pc = o + vec2f(sin(a0), cos(a0)) * 1.08;
      col = put(col, BLUE22, num_at(p, pc, (((h % 360.0) + 360.0) % 360.0) / 10.0, 0u, 1u, 0.05, aa, 0.0));
    }
  }
  // The radar's search volume: a white sector, 60 degrees either side, to 60 nm.
  let rr = 60.0 * k;
  let edge = max(seg_line(q, vec2f(0.0), vec2f(sin(1.047), cos(1.047)) * rr, 0.004, aa), seg_line(q, vec2f(0.0), vec2f(-sin(1.047), cos(1.047)) * rr, 0.004, aa));
  col = put(col, WHT22, max(edge, aa_line(r - rr, 0.004, aa) * step(abs(ang), 1.047)) * 0.9);
  // The route to the steerpoint (magenta), its circle.
  let sb = rad(35.0 - hdg);
  let sp = o + vec2f(sin(sb), cos(sb)) * 44.0 * k;
  col = put(col, MAG22, seg_line(p, o, sp, 0.003, aa) * 0.8);
  col = put(col, MAG22, aa_line(length(p - sp) - 0.025, 0.004, aa));
  // The tracks.
  for (var i = 0; i < 6; i++) {
    let t = scen22(i);
    let e = t.xy + vec2f(sin(G.time.x * 0.013 + f32(i)), cos(G.time.x * 0.011 + f32(i))) * 1.5;
    let c = o + rel22(e, hdg) * k;
    let dir = vec2f(sin(rad(t.z - hdg)), cos(rad(t.z - hdg)));
    let kind = u32(t.w);
    var tc = CYAN22;
    if (kind == 0u) { tc = GRN22; }
    if (kind == 2u) { tc = RED22; }
    col = put(col, tc, trk22(p, c, dir, kind, 0.022, aa));
  }
  col = put(col, WHT22, own22(p, o, 0.035, aa));
  // The cursor, the altitude coverage beside it.
  let cq = abs(p);
  col = put(col, WHT22, max(aa_line(p.x, 0.003, aa) * step(0.012, cq.y) * step(cq.y, 0.035), aa_line(p.y, 0.003, aa) * step(0.012, cq.x) * step(cq.x, 0.035)));
  col = put(col, WHT22, num_at(p, vec2f(-0.05, 0.03), 31.0, 0u, 2u, 0.045, aa, 1.0));
  col = put(col, WHT22, num_at(p, vec2f(-0.05, -0.03), 24.0, 0u, 2u, 0.045, aa, 1.0));
  // The heading box, the range by the arc, the bullseye's bearing and range top left.
  col = put(col, WHT22, box_line(p, vec2f(0.0, 0.80), vec2f(0.075, 0.04), 0.003, aa));
  col = put(col, WHT22, num_at(p, vec2f(0.0, 0.80), round(hdg) % 360.0, 0u, 3u, 0.05, aa, 0.0));
  col = put(col, WHT22, num_at(p, vec2f(0.62, 0.66), rng, 0u, 1u, 0.06, aa, 0.0));
  col = put(col, MAG22, str_at(p, vec2f(-0.86, 0.74), S_BULL, 0.05, aa, -1.0));
  col = put(col, MAG22, num_at(p, vec2f(-0.56, 0.74), 348.0, 0u, 3u, 0.05, aa, 1.0));
  col = put(col, MAG22, num_at(p, vec2f(-0.42, 0.74), 111.0, 0u, 1u, 0.05, aa, 1.0));
  col = put(col, WHT22, labels22(p, aa, array<u32, 5>(S_MENU, S_TSD, 0u, 0u, 0u), array<u32, 5>(S_SMS, S_ENG, S_FUEL, 0u, S_RNG)));
  return col;
}

// The left SMFD: the attack format (ASD): the targets ahead and the missile's envelope.
fn asd22(p: vec2f, aa: f32) -> vec3f {
  let hdg = O.params[0].w;
  let o = vec2f(0.0, -0.62);
  let k = 1.45 / 40.0;
  var col = vec3f(0.0);
  let q = p - o;
  let r = length(q);
  col = put(col, BLUE22, aa_line(r - 0.725, 0.004, aa) * step(-0.6, p.y));
  col = put(col, BLUE22, aa_line(r - 1.45, 0.004, aa) * step(abs(atan2(q.x, q.y)), 0.9));
  // The launch zone: a green circle round the target group.
  col = put(col, GRN22, aa_line(length(p - vec2f(-0.04, 0.24)) - 0.34, 0.005, aa));
  for (var i = 0; i < 3; i++) {
    let t = scen22(i);
    let c = o + rel22(t.xy, hdg) * 0.6 * k;
    col = put(col, CYAN22, trk22(p, c, vec2f(sin(rad(t.z - hdg)), cos(rad(t.z - hdg))), 1u, 0.028, aa));
  }
  col = put(col, WHT22, own22(p, o, 0.045, aa));
  // The range scale down the right: the target's range against the missile's.
  col = put(col, WHT22, box_line(p, vec2f(0.78, -0.05), vec2f(0.025, 0.40), 0.003, aa));
  col = put(col, GRN22, aa_fill(sd_box(p, vec2f(0.78, -0.25), vec2f(0.015, 0.20)), aa) * 0.8);
  col = put(col, RED22, aa_line(p.y + 0.30, 0.008, aa) * step(abs(p.x - 0.78), 0.035));
  col = put(col, WHT22, str_at(p, vec2f(0.86, 0.74), S_40, 0.06, aa, 1.0));
  col = put(col, GRN22, str_at(p, vec2f(0.0, -0.80), S_AIM_120, 0.055, aa, 0.0));
  col = put(col, WHT22, labels22(p, aa, array<u32, 5>(S_MENU, S_ASD, 0u, 0u, 0u), array<u32, 5>(S_TSD, 0u, 0u, 0u, 0u)));
  return col;
}

// The right SMFD: the defensive format (DSD): the ownship in the middle, a
// surface threat's ring, the countermeasures left.
fn dsd22(p: vec2f, aa: f32) -> vec3f {
  let hdg = O.params[0].w;
  var col = vec3f(0.0);
  let r = length(p);
  col = put(col, BLUE22, aa_line(r - 0.36, 0.004, aa));
  col = put(col, BLUE22, aa_line(r - 0.72, 0.004, aa));
  let k = 0.72 / 40.0;
  let sb = rad(250.0 - hdg);
  let sc = vec2f(sin(sb), cos(sb)) * 0.55;
  let dash = step(0.5, fract(atan2(p.y - sc.y, p.x - sc.x) * 6.0));
  col = put(col, RED22, aa_line(length(p - sc) - 0.22, 0.004, aa) * dash);
  col = put(col, RED22, aa_line(sd_box(rot2(p - sc, 0.785), vec2f(0.0), vec2f(0.022)), 0.004, aa));
  for (var i = 0; i < 3; i++) {
    let t = scen22(i);
    col = put(col, CYAN22, trk22(p, rel22(t.xy, hdg) * 0.6 * k, vec2f(sin(rad(t.z - hdg)), cos(rad(t.z - hdg))), 1u, 0.024, aa));
  }
  col = put(col, WHT22, own22(p, vec2f(0.0), 0.04, aa));
  col = put(col, WHT22, str_at(p, vec2f(0.86, 0.74), S_40, 0.06, aa, 1.0));
  let rows = array<u32, 3>(S_CHAFF, S_FLARE, S_PROG);
  let vals = array<f32, 3>(50.0, 50.0, 10.0);
  for (var i = 0; i < 3; i++) {
    let y = -0.58 - f32(i) * 0.085;
    col = put(col, WHT22, str_at(p, vec2f(0.50, y), rows[i], 0.055, aa, -1.0));
    col = put(col, WHT22, num_at(p, vec2f(0.88, y), vals[i], 0u, 2u, 0.055, aa, 1.0));
  }
  col = put(col, WHT22, labels22(p, aa, array<u32, 5>(S_MENU, S_DSD, 0u, 0u, 0u), array<u32, 5>(S_TSD, 0u, 0u, 0u, 0u)));
  return col;
}

// A round engine dial: a green arc with a red end, the pointer, the value boxed under it.
fn dial22(p: vec2f, c: vec2f, x: f32, v: f32, aa: f32) -> vec3f {
  let q = p - c;
  let r = length(q);
  let a = atan2(q.x, q.y);
  var col = vec3f(0.0);
  col = put(col, GRN22, aa_line(r - 0.15, 0.005, aa) * step(-2.2, a) * step(a, 1.6));
  col = put(col, RED22, aa_line(r - 0.15, 0.007, aa) * step(1.6, a) * step(a, 2.0));
  let pa = -2.2 + 3.8 * sat(x);
  col = put(col, WHT22, seg_line(q, vec2f(0.0), vec2f(sin(pa), cos(pa)) * 0.14, 0.006, aa));
  col = put(col, WHT22, box_line(p, c + vec2f(0.0, -0.20), vec2f(0.085, 0.035), 0.003, aa));
  col = put(col, WHT22, num_at(p, c + vec2f(0.0, -0.20), v, 0u, 1u, 0.05, aa, 0.0));
  return col;
}

// The lower SMFD: the engine page (an estimate in the style of the museum
// aircraft's green pages): each engine's RPM and FTIT dials, nozzle bar, oil
// pressure, fuel flow and thrust; the fuel quantity along the bottom.
fn eng22(p: vec2f, aa: f32) -> vec3f {
  let P2 = O.params[2];
  let n1 = P2.x;
  let ab = burner();
  let run = sat((n1 - 0.05) * 2.0);
  let x = sat((n1 - 0.62) / 0.38);
  var col = vec3f(0.0);
  for (var e = 0; e < 2; e++) {
    let cx = select(-0.45, 0.45, e == 1);
    col = put(col, GRN22, str_at(p, vec2f(cx, 0.78), select(S_L, S_R, e == 1), 0.07, aa, 0.0));
    col = max(col, dial22(p, vec2f(cx, 0.50), n1, round(n1 * 100.0), aa));
    col = put(col, GRN22, str_at(p, vec2f(cx - 0.21, 0.66), S_RPM, 0.04, aa, -1.0));
    let ftit = round((P2.y * 1.25 + ab * 60.0) * run);
    col = max(col, dial22(p, vec2f(cx, 0.08), sat(ftit / 1100.0), ftit, aa));
    col = put(col, GRN22, str_at(p, vec2f(cx - 0.21, 0.24), S_FTIT, 0.04, aa, -1.0));
    // The nozzle: a vertical bar, open at idle and in afterburner, yellow in afterburner.
    let noz = sat(mix(0.7, 0.1, x) * run + ab * 0.8);
    let bx = cx + select(-0.30, 0.30, e == 1);
    col = put(col, WHT22, box_line(p, vec2f(bx, 0.27), vec2f(0.022, 0.20), 0.003, aa));
    col = put(col, select(GRN22, YEL22, ab > 0.5), aa_fill(sd_box(p, vec2f(bx, 0.07 + noz * 0.2), vec2f(0.016, max(noz * 0.2, 0.0))), aa));
    col = put(col, GRN22, str_at(p, vec2f(bx, 0.01), S_NOZ, 0.035, aa, 0.0));
    // Oil pressure (psi), fuel flow (pph), thrust (% of military).
    let ff = round(P2.z * 2.2046 * (1.0 + ab * 2.2) / 10.0) * 10.0;
    let vals = array<f32, 3>(round((25.0 + 30.0 * x) * run), ff, round(x * 100.0 * run + ab * 35.0));
    let names = array<u32, 3>(S_OIL, S_FF, S_THRUST);
    for (var i = 0; i < 3; i++) {
      let y = -0.22 - f32(i) * 0.10;
      col = put(col, GRN22, str_at(p, vec2f(cx - 0.32, y), names[i], 0.045, aa, -1.0));
      col = put(col, WHT22, num_at(p, vec2f(cx + 0.30, y), vals[i], 0u, 1u, 0.05, aa, 1.0));
    }
  }
  // The fuel: total (lb) and the bingo setting.
  let lb = round(P2.w * 2.2046 / 10.0) * 10.0;
  col = put(col, GRN22, aa_line(p.y + 0.56, 0.003, aa) * step(abs(p.x), 0.8));
  col = put(col, GRN22, str_at(p, vec2f(-0.78, -0.66), S_FUEL, 0.05, aa, -1.0));
  col = put(col, WHT22, num_at(p, vec2f(-0.08, -0.66), lb, 0u, 1u, 0.06, aa, 1.0));
  col = put(col, GRN22, str_at(p, vec2f(0.12, -0.66), S_BINGO, 0.045, aa, -1.0));
  col = put(col, WHT22, num_at(p, vec2f(0.78, -0.66), 4000.0, 0u, 1u, 0.05, aa, 1.0));
  col = put(col, WHT22, labels22(p, aa, array<u32, 5>(S_MENU, S_ENG, 0u, 0u, 0u), array<u32, 5>(S_SMS, S_TSD, S_FUEL, 0u, 0u)));
  return col;
}

// The left UFD: communication, navigation and identification (CNI) lines in
// green over the caution list (warnings red, cautions yellow, from the
// simulated state).
fn ufd_l22(p: vec2f, aa: f32) -> vec3f {
  let q = p * vec2f(0.75, 1.0);
  var col = vec3f(0.0);
  let h = 0.095;
  col = put(col, GRN22, str_at(q, vec2f(-0.70, 0.84), S_COM1, h, aa, -1.0));
  col = put(col, GRN22, num_at(q, vec2f(0.70, 0.84), 251.0, 2u, 1u, h, aa, 1.0));
  col = put(col, GRN22, str_at(q, vec2f(-0.70, 0.68), S_COM2, h, aa, -1.0));
  col = put(col, GRN22, num_at(q, vec2f(0.70, 0.68), 317.5, 2u, 1u, h, aa, 1.0));
  col = put(col, GRN22, str_at(q, vec2f(-0.70, 0.52), S_TCN, h, aa, -1.0));
  col = put(col, GRN22, str_at(q, vec2f(0.70, 0.52), S_71X, h, aa, 1.0));
  col = put(col, GRN22, str_at(q, vec2f(-0.70, 0.36), S_IFF, h, aa, -1.0));
  col = put(col, GRN22, num_at(q, vec2f(0.70, 0.36), 4000.0, 0u, 4u, h, aa, 1.0));
  col = put(col, GRN22, str_at(q, vec2f(-0.70, 0.20), S_STPT, h, aa, -1.0));
  col = put(col, GRN22, num_at(q, vec2f(0.70, 0.20), 1.0, 0u, 1u, h, aa, 1.0));
  col = put(col, GRN22, aa_line(q.y - 0.09, 0.004, aa) * step(abs(q.x), 0.72));
  col = put(col, WHT22, str_at(q, vec2f(0.0, -0.01), S_ICAWS, 0.07, aa, 0.0));
  let flags = u32(G.cockpit[10].y + 0.5);
  var y = -0.17;
  if (O.params[2].w < 900.0) { col = put(col, RED22, str_at(q, vec2f(-0.70, y), S_FUEL_LOW, 0.085, aa, -1.0)); y -= 0.15; }
  if ((flags & 1u) == 0u) { col = put(col, YEL22, str_at(q, vec2f(-0.70, y), S_GEN_OFF, 0.085, aa, -1.0)); y -= 0.15; }
  if ((flags & 32u) != 0u) { col = put(col, YEL22, str_at(q, vec2f(-0.70, y), S_PARKING_BRAKE, 0.085, aa, -1.0)); y -= 0.15; }
  if (G.cockpit[9].z > 0.05) { col = put(col, YEL22, str_at(q, vec2f(-0.70, y), S_SPD_BRK, 0.085, aa, -1.0)); y -= 0.15; }
  if (O.params[4].z < 0.99 && O.params[3].z < 1500.0 && O.params[0].z < -300.0) { col = put(col, RED22, str_at(q, vec2f(-0.70, y), S_GEAR_NOT_DOWN, 0.085, aa, -1.0)); }
  return col;
}

// The right UFD: the standby flight group (attitude, airspeed, altitude,
// heading, Mach) and the fuel quantity under it.
fn ufd_r22(p: vec2f, aa: f32) -> vec3f {
  let q = p * vec2f(0.75, 1.0);
  let P0 = O.params[0];
  let P1 = O.params[1];
  var col = vec3f(0.0);
  let c = vec2f(0.0, 0.30);
  let a = q - c;
  if (abs(a.x) < 0.36 && abs(a.y) < 0.36) {
    let r = rot2(a, rad(P1.y));
    let k = 0.014;
    let h = r.y + P1.x * k;
    col = select(vec3f(0.05, 0.16, 0.45), vec3f(0.30, 0.17, 0.06), h < 0.0);
    col = put(col, WHT22, aa_line(h, 0.004, aa));
    for (var i = -2; i <= 2; i++) {
      if (i == 0) { continue; }
      col = put(col, WHT22, aa_line(h - f32(i) * 10.0 * k, 0.003, aa) * step(abs(r.x), 0.08));
    }
  }
  col = put(col, YEL22, seg_line(a, vec2f(-0.20, 0.0), vec2f(-0.07, 0.0), 0.008, aa));
  col = put(col, YEL22, seg_line(a, vec2f(0.20, 0.0), vec2f(0.07, 0.0), 0.008, aa));
  col = put(col, YEL22, aa_fill(length(a) - 0.015, aa));
  col = put(col, WHT22, box_line(q, c, vec2f(0.36), 0.003, aa));
  col = put(col, WHT22, num_at(q, vec2f(-0.70, -0.16), round(P0.x), 0u, 1u, 0.10, aa, -1.0));
  col = put(col, WHT22, num_at(q, vec2f(0.72, -0.16), round(P0.y / 10.0) * 10.0, 0u, 1u, 0.10, aa, 1.0));
  col = put(col, GRN22, str_at(q, vec2f(-0.70, -0.30), S_KCAS, 0.065, aa, -1.0));
  col = put(col, GRN22, str_at(q, vec2f(0.72, -0.30), S_ALT, 0.065, aa, 1.0));
  col = put(col, WHT22, num_at(q, vec2f(0.0, -0.43), round(P0.w) % 360.0, 0u, 3u, 0.085, aa, 0.0));
  col = put(col, GRN22, str_at(q, vec2f(0.0, 0.79), S_SFG, 0.07, aa, 0.0));
  col = put(col, GRN22, aa_line(q.y + 0.56, 0.003, aa) * step(abs(q.x), 0.72));
  col = put(col, GRN22, str_at(q, vec2f(-0.70, -0.70), S_FUEL, 0.085, aa, -1.0));
  col = put(col, WHT22, num_at(q, vec2f(0.72, -0.70), round(O.params[2].w * 2.2046 / 10.0) * 10.0, 0u, 1u, 0.10, aa, 1.0));
  col = put(col, GRN22, str_at(q, vec2f(-0.70, -0.85), S_TOTAL, 0.06, aa, -1.0));
  col = put(col, GRN22, str_at(q, vec2f(0.35, -0.85), S_M, 0.06, aa, -1.0));
  col = put(col, WHT22, num_at(q, vec2f(0.72, -0.85), O.params[3].x, 2u, 1u, 0.07, aa, 1.0));
  return col;
}

// The ICP's five option windows: the autopilot page, live from the autopilot
// (a block by each mode engaged).
fn icp_opt22(p: vec2f, aa: f32) -> vec3f {
  let q = p * vec2f(1.19, 1.0);
  let bits = u32(G.cockpit[8].x + 0.5);
  var a = 0.0;
  let h = 0.24;
  let ys = array<f32, 5>(0.80, 0.40, 0.0, -0.40, -0.80);
  let on = array<bool, 4>((bits & 1u) != 0u, (bits & 32u) != 0u, (bits & 4u) != 0u, (bits & 8u) != 0u);
  let names = array<u32, 4>(S_A_P, S_ALT_HOLD, S_HDG_SEL, S_NAV);
  for (var i = 0; i < 4; i++) {
    a = max(a, str_at(q, vec2f(-0.95, ys[i]), names[i], h, aa * 2.0, -1.0));
    if (on[i]) { a = max(a, aa_fill(sd_box(q, vec2f(-1.08, ys[i]), vec2f(0.035)), aa * 2.0)); }
  }
  a = max(a, str_at(q, vec2f(1.12, ys[0]), select(S_OFF, S_ON, on[0]), h, aa * 2.0, 1.0));
  a = max(a, num_at(q, vec2f(1.12, ys[1]), round(G.cockpit[8].z / 10.0) * 10.0, 0u, 1u, h, aa * 2.0, 1.0));
  a = max(a, num_at(q, vec2f(1.12, ys[2]), round(G.cockpit[8].y) % 360.0, 0u, 3u, h, aa * 2.0, 1.0));
  a = max(a, str_at(q, vec2f(1.12, ys[3]), S_STPT, h, aa * 2.0, 1.0));
  a = max(a, str_at(q, vec2f(-0.95, ys[4]), S_STPT, h, aa * 2.0, -1.0));
  a = max(a, num_at(q, vec2f(1.12, ys[4]), 1.0, 0u, 1u, h, aa * 2.0, 1.0));
  return mix(vec3f(0.0, 0.025, 0.006), GRN22, a);
}

fn display22(id: u32, uv: vec2f, px: f32) -> vec3f {
  // Dark without electrical power.
  if (G.cockpit[2].z < 0.5) { return vec3f(0.0); }
  let aa = max(px * 1.1, 0.004);
  switch id {
    case 40u: { return pmfd22(uv, aa); }
    case 41u: { return asd22(uv, aa); }
    case 42u: { return dsd22(uv, aa); }
    case 43u: { return eng22(uv, aa); }
    case 44u: { return ufd_l22(uv, aa); }
    case 45u: { return ufd_r22(uv, aa); }
    case 46u: { return icp_opt22(uv, aa); }
    case 47u: {
      // The scratchpad: COM 1's frequency.
      let q = uv * vec2f(7.2, 1.0);
      let a = max(str_at(q, vec2f(-6.6, 0.0), S_COM1, 1.1, aa * 6.0, -1.0), num_at(q, vec2f(6.6, 0.0), 251.0, 2u, 1u, 1.1, aa * 6.0, 1.0));
      return mix(vec3f(0.0, 0.025, 0.006), GRN22, a);
    }
    default: {}
  }
  return vec3f(0.0);
}

// The Raptor's HUD (an estimate: its symbology is not public beyond
// photographs of the wide-field combiner): the conformal pitch ladder and
// flight path marker, the boresight cross, heading along the top, airspeed and
// altitude in boxes, Mach, g and angle of attack under the speed, the climb
// rate and the radar altitude (when low) under the altitude, the bank scale.
fn hud22_ink(q: vec2f, aa: f32) -> f32 {
  let P0 = O.params[0];
  let P1 = O.params[1];
  let P3 = O.params[3];
  let pitch = P1.x;
  let bank = P1.y;
  let w = 0.028;
  var a = 0.0;
  let gamma = degrees(atan2(P0.z / 196.85, max(P3.y, 30.0) * 0.5144));
  let alpha = clamp((pitch - gamma) / max(cos(rad(bank)), 0.4), -6.0, 20.0);
  let fpm = vec2f(0.0, -alpha);
  let f = q - fpm;
  a = max(a, aa_line(length(f) - 0.40, w, aa));
  a = max(a, seg_line(f, vec2f(0.40, 0.0), vec2f(1.1, 0.0), w, aa));
  a = max(a, seg_line(f, vec2f(-0.40, 0.0), vec2f(-1.1, 0.0), w, aa));
  a = max(a, seg_line(f, vec2f(0.0, 0.40), vec2f(0.0, 0.85), w, aa));
  let r = rot2(q - vec2f(0.0, fpm.y), rad(bank));
  let v = r.y + fpm.y + pitch;
  let st = round(v / 5.0) * 5.0;
  let dy = v - st;
  if (abs(st) < 0.1) {
    a = max(a, aa_line(dy, w, aa) * step(2.0, abs(r.x)) * step(abs(r.x), 10.0));
  } else if (abs(r.x) < 6.0) {
    let dash = select(1.0, step(0.4, fract(abs(r.x) * 1.6)), st < 0.0);
    a = max(a, aa_line(dy, w, aa) * step(2.0, abs(r.x)) * step(abs(r.x), 4.2) * dash);
    let tick = select(-0.5, 0.5, st < 0.0);
    a = max(a, aa_line(abs(r.x) - 4.2, w, aa) * step(min(0.0, tick), dy) * step(dy, max(0.0, tick)));
    a = max(a, num_at(vec2f(abs(r.x), r.y), vec2f(5.0, st - pitch - fpm.y), abs(st), 0u, 1u, 0.42, aa, 0.0));
  }
  a = max(a, max(seg_line(q, vec2f(-0.35, 0.0), vec2f(0.35, 0.0), w, aa), seg_line(q, vec2f(0.0, -0.35), vec2f(0.0, 0.35), w, aa)) * step(0.12, length(q)));
  let hdg = P0.w;
  let hy = 5.6;
  let s = 0.45;
  let hx = q.x / s + hdg;
  let h5 = round(hx / 5.0) * 5.0;
  if (abs(q.x) < 4.5) {
    let tall = abs(h5 / 10.0 - round(h5 / 10.0)) < 0.01;
    a = max(a, aa_line((hx - h5) * s, w, aa) * step(hy, q.y) * step(q.y, hy + select(0.22, 0.4, tall)));
    if (tall) {
      let hv = (h5 + 360.0) % 360.0;
      a = max(a, num_at(q, vec2f((h5 - hdg) * s, hy + 0.85), round(hv / 10.0), 0u, 2u, 0.42, aa, 0.0));
    }
  }
  a = max(a, seg_line(q, vec2f(0.0, hy - 0.05), vec2f(-0.2, hy - 0.35), w, aa));
  a = max(a, seg_line(q, vec2f(0.0, hy - 0.05), vec2f(0.2, hy - 0.35), w, aa));
  a = max(a, box_line(q, vec2f(-6.0, 1.5), vec2f(0.85, 0.34), w, aa));
  a = max(a, num_at(q, vec2f(-6.0, 1.5), round(P0.x), 0u, 1u, 0.45, aa, 0.0));
  a = max(a, box_line(q, vec2f(6.0, 1.5), vec2f(1.05, 0.34), w, aa));
  a = max(a, num_at(q, vec2f(6.0, 1.5), round(P0.y / 10.0) * 10.0, 0u, 1u, 0.45, aa, 0.0));
  a = max(a, str_at(q, vec2f(-6.6, 0.6), S_M, 0.36, aa, 0.0));
  a = max(a, num_at(q, vec2f(-5.8, 0.6), P3.x, 2u, 1u, 0.36, aa, 0.0));
  a = max(a, str_at(q, vec2f(-6.6, -0.1), S_G, 0.36, aa, 0.0));
  a = max(a, num_at(q, vec2f(-5.8, -0.1), 1.0 / max(cos(rad(bank)), 0.15), 1u, 1u, 0.36, aa, 0.0));
  a = max(a, str_at(q, vec2f(-6.8, -0.8), S_AOA, 0.30, aa, 0.0));
  a = max(a, num_at(q, vec2f(-5.8, -0.8), G.cockpit[10].w * 37.2, 1u, 1u, 0.36, aa, 0.0));
  a = max(a, num_at(q, vec2f(6.0, 0.6), round(P0.z / 10.0) * 10.0, 0u, 1u, 0.36, aa, 0.0));
  if (P3.z < 5000.0) {
    a = max(a, str_at(q, vec2f(5.2, -0.1), S_R, 0.36, aa, 0.0));
    a = max(a, num_at(q, vec2f(6.2, -0.1), round(P3.z / 10.0) * 10.0, 0u, 1u, 0.36, aa, 0.0));
  }
  let bc = vec2f(0.0, 1.0);
  let br = q - bc;
  let bl = length(br);
  let ba = atan2(br.x, -br.y) * 57.29578;
  if (bl > 9.6 && bl < 10.3 && abs(ba) < 50.0) {
    let ticks = array<f32, 5>(0.0, 10.0, 20.0, 30.0, 45.0);
    for (var i = 0; i < 5; i++) {
      let len = select(0.35, 0.6, i == 0 || i == 3);
      a = max(a, aa_line((abs(ba) - ticks[i]) * 0.01745 * bl, w, aa) * step(bl, 9.6 + len));
    }
  }
  let pa = rad(clamp(-bank, -50.0, 50.0));
  let tip = bc + vec2f(sin(pa), -cos(pa)) * 9.5;
  let side = vec2f(cos(pa), sin(pa)) * 0.25;
  a = max(a, seg_line(q, tip, tip + (tip - bc) * -0.05 + side, w, aa));
  a = max(a, seg_line(q, tip, tip + (tip - bc) * -0.05 - side, w, aa));
  return a;
}

fn hud22(in: VOut, px: f32) -> vec4f {
  let V = normalize(in.P);
  let ml = transpose(mat3x3f(O.model[0].xyz, O.model[1].xyz, O.model[2].xyz));
  let d = ml * V;
  let q = vec2f(degrees(atan2(d.x, -d.z)), degrees(atan2(d.y, length(d.xz))));
  let aa = max(degrees(px / max(length(in.P), 0.05)), 0.002) * 1.3;
  // (dark without electrical power)
  let ink = hud22_ink(q, aa) * step(0.5, G.cockpit[2].z);
  let l = light_at(in.P);
  let night = 1.0 - smoothstep(-0.08, 0.1, dot(l.upn, G.sun_dir.xyz));
  let k = G.sun_dir.w * mix(0.16, 0.010, night);
  let coat = vec3f(0.04, 0.05, 0.03) * l.amb;
  return vec4f(G18 * ink * k + coat, 0.06);
}

// ---------------------------------------------------------------- the Hornet's skin and nozzles (fa18.py, fa18_paint.py)

// Thin skins riveted to frames and stringers never lie dead flat: a very
// shallow unevenness, seen only in how the light slides over them.
fn waves18(L: vec3f, px: f32) -> f32 {
  let w = nz(L * vec3f(0.42, 0.42, 0.26)).r;
  return (w - 0.5) * 0.0022 * (1.0 - smoothstep(0.02, 0.08, px));
}

// How flat its paint is. The tactical greys are matt, but handling, cleaning
// and fluids polish them unevenly, drawn out along the airflow; the radome's
// rain-erosion coating is smoother, the walkways on the leading-edge
// extensions are grit.
fn rough18(L: vec3f, Nl: vec3f, paint: vec3f, n: f32, px: f32) -> f32 {
  let flow = nz(vec3f(L.x * 3.1, L.y * 3.1, L.z * 0.34)).g;
  let grain = nz(L * 6.3).r;
  var r = 0.49 + 0.10 * (n - 0.5) + 0.16 * (flow - 0.5) + 0.10 * (grain - 0.5);
  // oil and hydraulic stains (browner than the greys) shine a little
  r -= 0.14 * smoothstep(0.0, 0.05, paint.r - paint.b + 0.02);
  // fresh touch-up, paler, is dead flat
  r += 0.10 * smoothstep(0.29, 0.36, paint.g);
  r = mix(r, 0.40 + 0.08 * flow, smoothstep(-7.19, -7.21, L.z));
  let ax = abs(L.x);
  let walk = step(0.60, ax) * step(-3.55, L.z) * step(L.z, -0.95) * step(0.6, Nl.y) * step(ax, 1.42 + 0.17 * L.z + 0.25);
  r = mix(r, 0.86, walk);
  return clamp(r, 0.30, 0.92);
}

// The nozzles' flaps outside: rgb their colour, a their roughness. q: from the
// engine's centreline; s: 0 at the hinge ring .. 1 at the lip. Bare high
// temperature alloy, each flap heated a little differently: straw by the
// hinges, then violet-grey, sooted in the seams and at the lip.
fn nozzle18(L: vec3f, q: vec2f, s: f32, grain: f32) -> vec4f {
  let a = atan2(q.y, q.x) / 0.5235988;
  let k = round(a);
  let d = abs(a - k);
  let h = hash2(vec2f(k + 13.0 * step(0.0, L.x), 5.0));
  let h2 = hash2(vec2f(k * 1.7 + 3.0, 11.0 + step(0.0, L.x)));
  var c = mix(vec3f(0.185, 0.182, 0.180), vec3f(0.130, 0.128, 0.130), smoothstep(0.10, 0.75, s));
  let straw = smoothstep(0.10, 0.26, s) * smoothstep(0.52, 0.30, s) * (0.35 + 0.65 * h2);
  c = mix(c, vec3f(0.185, 0.145, 0.100), straw * 0.45);
  let blue = smoothstep(0.42, 0.62, s) * smoothstep(0.92, 0.72, s) * (0.3 + 0.7 * h);
  c = mix(c, vec3f(0.095, 0.100, 0.130), blue * 0.50);
  c *= 0.80 + 0.36 * h;
  // rubbed and sooted fore and aft
  let st = nz(vec3f(a * 1.9, 0.37 + k * 0.11, L.z * 0.55)).r;
  let st2 = nz(vec3f(a * 7.0, 0.71, L.z * 0.9)).g;
  c *= 0.72 + 0.40 * st + 0.16 * st2;
  let edge = smoothstep(0.30, 0.405, d);
  let seal = smoothstep(0.400, 0.412, d);
  c *= 1.0 - 0.35 * edge;
  c = mix(c, vec3f(0.040, 0.038, 0.037), seal * 0.75);
  c = mix(c, vec3f(0.028, 0.026, 0.025), smoothstep(0.86, 1.0, s) * 0.85);
  return vec4f(c, clamp(0.34 + 0.14 * st + 0.12 * grain + 0.20 * seal + 0.20 * smoothstep(0.8, 1.0, s), 0.25, 0.85));
}

// Inside the Hornet's nozzles: the divergent flaps' pale, sooted ceramic with
// a dark gap at each seal, blackening toward the throat (`deep` 0 at the lip).
fn inside18(q: vec2f, z: f32, deep: f32, grain: f32) -> vec3f {
  let a = atan2(q.y, q.x) / 0.5235988;
  let d = abs(a - round(a));
  let st = nz(vec3f(a * 2.3, 0.53, z * 0.7)).r;
  var c = mix(vec3f(0.075, 0.070, 0.064), vec3f(0.012, 0.011, 0.011), smoothstep(0.04, 0.42, deep));
  c *= (0.45 + 0.85 * st) * (0.8 + 0.3 * grain);
  return c * (1.0 - 0.75 * smoothstep(0.385, 0.415, d));
}

// ---------------------------------------------------------------- the Phantom's skin, bare metal and nozzles (f4.py, f4_paint.py)

// Its painted skins between their frames, as waves18.
fn waves4(L: vec3f, px: f32) -> f32 {
  let w = nz(L * vec3f(0.44, 0.44, 0.29) + 0.37).r;
  return (w - 0.5) * 0.0021 * (1.0 - smoothstep(0.02, 0.08, px));
}

// How far the skin is bare titanium and steel: the end of the body round the jet
// pipes, the boom under a climbing line, the inner stabilators (f4_paint.py, metal_at).
fn metal4(L: vec3f) -> f32 {
  let ax = abs(L.x);
  let edge = 0.16 + 0.62 * smoothstep(4.9, 7.0, L.z);
  let boom = smoothstep(4.685, 4.70, L.z) * (1.0 - smoothstep(-0.012, 0.012, L.y - edge));
  return boom * (1.0 - smoothstep(1.250, 1.262, ax)) * max(1.0 - smoothstep(8.78, 8.80, L.z), step(0.42, ax));
}

// How flat its paint is: a satin camouflage, chalked flatter on top and polished
// unevenly along the airflow; the radome's coating is smoother, the metal smoother still.
fn rough4(L: vec3f, Nl: vec3f, n: f32, m: f32) -> f32 {
  let flow = nz(vec3f(L.x * 2.9, L.y * 2.9, L.z * 0.31)).g;
  var r = 0.45 + 0.10 * (n - 0.5) + 0.15 * (flow - 0.5) + 0.05 * max(Nl.y, 0.0);
  r = mix(r, 0.34 + 0.08 * flow, smoothstep(-8.09, -8.11, L.z));
  r = mix(r, 0.36 + 0.22 * (flow - 0.5) + 0.10 * (n - 0.5), m);
  return clamp(r, 0.26, 0.80);
}

// The nozzles' twenty-four flaps outside: rgb their colour, a their roughness.
// q: from the engine's centreline; s: 0 at the hinge ring .. 1 at the lip. Bare
// steel gone silver-blue and brown with heat, each flap its own shade, dark
// slots between them.
fn nozzle4(L: vec3f, q: vec2f, s: f32, grain: f32) -> vec4f {
  let a = atan2(q.y, q.x) / 0.2617994;
  let k = round(a);
  let d = abs(a - k);
  let h = hash2(vec2f(k + 29.0 * step(0.0, L.x), 7.0));
  let h2 = hash2(vec2f(k * 1.7 + 3.0, 17.0 + step(0.0, L.x)));
  var c = mix(vec3f(0.300, 0.290, 0.275), vec3f(0.205, 0.210, 0.225), smoothstep(0.15, 0.65, s));
  c = mix(c, vec3f(0.235, 0.180, 0.125), 0.40 * h2 * smoothstep(0.08, 0.28, s) * smoothstep(0.62, 0.36, s));
  c *= 0.76 + 0.42 * h;
  let st = nz(vec3f(a * 1.7, 0.41 + k * 0.13, L.z * 0.6)).r;
  c *= 0.70 + 0.55 * st;
  let slot = smoothstep(0.390, 0.412, d);
  c = mix(c, vec3f(0.030, 0.029, 0.028), slot * 0.8);
  c *= 1.0 - 0.45 * smoothstep(0.86, 1.0, s);
  return vec4f(c, clamp(0.34 + 0.16 * st + 0.10 * grain + 0.25 * slot, 0.25, 0.85));
}

// Inside them: grey, sooted flaps with a dark gap at each seal, black toward the
// burner (`deep` 0 at the lip).
fn inside4(q: vec2f, z: f32, deep: f32, grain: f32) -> vec3f {
  let a = atan2(q.y, q.x) / 0.2617994;
  let d = abs(a - round(a));
  let st = nz(vec3f(a * 1.9, 0.53, z * 0.7)).r;
  let c = mix(vec3f(0.125, 0.115, 0.105), vec3f(0.013, 0.012, 0.011), smoothstep(0.10, 0.85, deep));
  return c * (0.50 + 0.80 * st) * (0.8 + 0.3 * grain) * (1.0 - 0.75 * smoothstep(0.385, 0.415, d));
}

// ---------------------------------------------------------------- the Raptor's coats and nozzles (f22.py, f22_paint.py)

// Its filled and sanded skins are flatter than riveted ones, but a metallic
// coat shows the least unevenness: broad, shallow swells.
fn waves22(L: vec3f, px: f32) -> f32 {
  let w = nz(L * vec3f(0.50, 0.50, 0.30) + 0.19).r;
  return (w - 0.5) * 0.0017 * (1.0 - smoothstep(0.03, 0.10, px));
}

// The tail code is on the fins' outer faces only. The pictures from the side
// show both faces, so on the inner ones the letters (told by their colour,
// cool on the warm patch) take the colour of the dark patch they stand on
// (f22_paint.py `lines_side`: where they are).
fn inner22(c: vec3f, L: vec3f, Nl: vec3f) -> vec3f {
  if (L.x * Nl.x >= 0.0 || abs(L.x) < 1.2) { return c; }
  let code = vec2f(0.44, 0.33) - abs(vec2f(L.z, L.y) - vec2f(4.35, 1.42));
  let serial = vec2f(0.64, 0.13) - abs(vec2f(L.z, L.y) - vec2f(4.33, 0.92));
  let m = max(smoothstep(0.0, 0.03, min(code.x, code.y)), smoothstep(0.0, 0.03, min(serial.x, serial.y)));
  let patch22 = vec3f(0.122, 0.113, 0.106);
  let plain = mix(c, patch22, m * smoothstep(-0.0165, -0.011, c.b - c.r));
  // (and the patch's own mottling fades out round them, so that they leave no trace)
  let calm = smoothstep(-0.10, 0.12, min(0.55 - abs(L.z - 4.35), 0.46 - abs(L.y - 1.24)));
  return mix(plain, patch22, 0.75 * calm * (1.0 - smoothstep(0.125, 0.16, plain.g)));
}

// The topcoat is a grey paint loaded with metal flake: about half of what it
// sends back is the paint's own even grey, the rest is the light it faces, so
// that the same panel is bright silver from one side and dull grey from
// another. (What it mirrors loses most of its colour: `env22`.) No official figure for it is public: the
// strengths here are by eye, from photographs. The painted picture tells the
// coats apart: warm greys are the two silvers, cool ones the flat edge
// treatments, the radome and the markings, black the vents and seams.
fn finish22(f0: Finish320, id: u32, pt: u32, L: vec3f, part: u32, paint: vec4f, px: f32) -> Finish320 {
  var f = f0;
  let flow = nz(vec3f(L.x * 2.7, L.y * 2.7, L.z * 0.31)).g;
  let mott = nz(L * 0.83).r;
  if (id == 15u && pt == P_HORNET && paint.a > 0.5) {
    var c = paint.rgb;
    let y = luma(c);
    let silver = smoothstep(-0.11, -0.01, (c.r - c.b) / max(y, 0.01)) * smoothstep(0.05, 0.085, y);
    let dark = 1.0 - smoothstep(0.13, 0.25, y);
    f.metal = silver * mix(0.50, 0.42, dark);
    f.rough = mix(0.54, mix(0.45, 0.50, dark), silver) + 0.12 * (flow - 0.5) + 0.10 * (mott - 0.5);
    // (The warmth is mostly there to tell the coats apart: hardly a trace of it is the metal's own.)
    let own = mix(c * vec3f(0.95, 1.0, 1.05), y * vec3f(0.88, 1.0, 1.11), 0.94 * silver);
    f.c = own * mix(1.12, mix(0.86, 1.05, dark), silver) * (0.93 + 0.14 * mott);
    return f;
  }
  if (id == 11u) {
    let ax = abs(L.x) - F22_NOZZLE.x;
    let st = nz(vec3f(L.x * 5.0, 0.3, L.z * 0.45)).r;
    let grain = nz(L * 11.0).g;
    if (part == 0u) {
      // The flaps outside: bare metal near the silver of the skin, browned toward the edge.
      let s = sat((L.z - 5.95) / 1.4);
      f.c = mix(vec3f(0.36, 0.358, 0.352), vec3f(0.27, 0.245, 0.218), smoothstep(0.35, 1.0, s)) * (0.74 + 0.42 * st) * (0.92 + 0.16 * grain);
      f.metal = 0.85;
      f.rough = 0.36 + 0.14 * st;
    } else if (part == 1u) {
      // Inside: perforated liners, baked brown and grey, streaked by the jet, black toward the turbine.
      var c = mix(vec3f(0.215, 0.180, 0.148), vec3f(0.160, 0.154, 0.148), smoothstep(0.35, 0.65, nz(vec3f(L.x * 2.0, L.y * 2.0, L.z * 1.1)).b));
      c *= 0.55 + 0.75 * st;
      let rust = smoothstep(0.62, 0.72, nz(vec3f(L.x * 9.0, 0.8, L.z * 0.35)).g);
      c = mix(c, vec3f(0.185, 0.095, 0.045), rust * 0.45);
      let g = (vec2f(L.x + 0.5 * L.y, L.z) / 0.016);
      let q = fract(vec2f(g.x + 0.5 * floor(g.y), g.y)) - 0.5;
      c *= 1.0 - 0.6 * (1.0 - smoothstep(0.13, 0.22, length(q))) * (1.0 - smoothstep(0.003, 0.008, px));
      c = mix(vec3f(0.012, 0.011, 0.011), c, smoothstep(5.35, 6.35, L.z));
      f.c = c;
      f.metal = 0.25;
      f.rough = 0.62;
    }
    return f;
  }
  // The gear's white enamel, dulled and grubby low down.
  if (id == 0u && pt == 0u) {
    f.rough = 0.34 + 0.14 * flow;
    f.c *= 0.80 + 0.22 * mott - 0.18 * smoothstep(0.55, 0.8, nz(L * 7.0).g);
  }
  return f;
}

// What the flake mirrors, scattered by the grains and seen through the grey
// they lie in: nearly without colour, whatever the land and the haze are.
fn env22(env: vec3f, metal: f32) -> vec3f {
  return mix(env, luma(env) * vec3f(0.97, 1.0, 1.045), 0.88 * sat(metal * 2.4));
}

// Light the land and the sea send up onto the skins that face them (the even
// share the shared ambient term gives is small there): its belly shows its panels.
fn under22(amb: vec3f, sun: vec3f, up: f32) -> vec3f {
  return (luma(amb) * vec3f(0.95, 1.0, 1.07) * 0.32 + sun * 0.022) * smoothstep(0.25, -0.75, up);
}
