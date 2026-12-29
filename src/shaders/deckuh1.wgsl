// The UH-1H's instruments (aircraft/uh1/cockpit.rs): round dials with white
// paint on matt black, their limits' coloured arcs, the caution panel and the
// warning lights, the decals and every engraved word. Appended to plane.wgsl
// after deck145.wgsl, whose `t5` draws the packed texts; `uh_label`,
// `uh_caution` and the UH_* texts are uh1/cockpit.rs `text_wgsl`.
//
// The scales and markings follow TM 55-1520-210-10 figure 5-1; where the
// numbers sit round each face is est. from photographs of the instruments.
// The airspeed scale is even here (the real one opens out below 80 kt).
//
// Interface: `display_uh1(id, uv, px, night, panel)` gives what the face reflects
// (c), what it gives off (e: 1 is a lit lamp) and its roughness, for every
// `mat::DISPLAY` quad or disc of the Huey's, only in its specialised shader
// (KIND == 19u; render.rs `OWN_DISPLAYS`). uv -1..1 across and up.
// Data: O.params[0..1] (airspeed, altitude, climb, heading; pitch, bank, turn,
// slip), G.nav (NAV 1's course deviation), G.cockpit 0 (the setting), 1 and 3
// (ADF, VOR), and rows 12-16 (uh1/cockpit.rs `globals`): 12 rotor rpm, engine
// rpm x 100, N1 %, EGT C; 13 torque psi, fuel lb, engine oil psi, C; 14
// transmission oil psi, C, fuel psi, main load; 15 DC volts, standby load, AC
// volts, flags (1 power, 2 inverter, 4 rpm light, 8 fire, 16 master caution);
// 16 caution bits, outside air C, local time s.

struct FaceUh1 { c: vec3f, e: vec3f, rough: f32 }

const UHC_W = vec3f(0.78, 0.78, 0.74);
const UHC_BG = vec3f(0.012, 0.012, 0.012);
const UHC_G = vec3f(0.03, 0.34, 0.07);
const UHC_Y = vec3f(0.72, 0.48, 0.02);
const UHC_R = vec3f(0.55, 0.02, 0.015);

// A round gauge: its scale from v0 at a0 to v1 at a1 (degrees clockwise from
// the top), `n` graduations with every `per`th long, numbers every `ls` from
// `l0` divided by `ld`.
struct ScaleUh1 { v0: f32, v1: f32, a0: f32, a1: f32, n: f32, per: f32, l0: f32, ls: f32, ln: f32, ld: f32, lr: f32, lh: f32 }
fn uh_ang(s: ScaleUh1, v: f32) -> f32 { return rad(mix(s.a0, s.a1, clamp((v - s.v0) / (s.v1 - s.v0), -0.01, 1.01))); }
fn uh_scale(c0: vec3f, uv: vec2f, s: ScaleUh1, px: f32) -> vec3f {
  return put(c0, UHC_W, sr71_scale(uv, px, rad(s.a0), rad(s.a1), s.v0, s.v1, s.n, s.per, s.ln, s.l0, s.ls, s.ld, s.lr, s.lh));
}
fn uh_band(c0: vec3f, uv: vec2f, s: ScaleUh1, v0: f32, v1: f32, col: vec3f, px: f32) -> vec3f {
  return put(c0, col, arc(uv, uh_ang(s, v0), uh_ang(s, v1), 0.89, 0.98, px));
}
// A limit's red line across the scale, out to the rim.
fn uh_mark(c0: vec3f, uv: vec2f, s: ScaleUh1, v: f32, col: vec3f, px: f32) -> vec3f {
  let a = uh_ang(s, v);
  let d = vec2f(sin(a), cos(a));
  return put(c0, col, seg_line(uv, d * 0.74, d * 0.99, 0.028, px));
}
// A pointer: its tapered blade, dark tail, the hub.
fn uh_needle(c0: vec3f, uv: vec2f, a: f32, len: f32, w: f32, px: f32) -> vec3f {
  var c = c0 * (1.0 - 0.6 * needle(uv + vec2f(-0.02, 0.025), a, len, w, 0.22, px * 4.0));
  c = put(c, vec3f(0.03), needle(uv, a, 0.0, w * 1.1, 0.26, px));
  c = put(c, UHC_W, needle(uv, a, len, w, 0.0, px));
  return put(c, vec3f(0.035), aa_fill(length(uv) - w * 2.1, px));
}
fn uh_gauge(uv: vec2f, s: ScaleUh1, v: f32, px: f32, c0: vec3f) -> vec3f {
  return uh_needle(uh_scale(c0, uv, s, px), uv, uh_ang(s, v), 0.74, 0.050, px);
}

fn uh_flag(b: u32) -> bool { return (u32(G.cockpit[15].w + 0.5) & b) != 0u; }

// The attitude indicator (MD-1 type): grey sky and black ground, the pitch
// scale each 10 degrees, the bank scale at the foot with its pointer, the
// yellow miniature aircraft, the OFF flag.
fn uh_adi(uv: vec2f, px: f32) -> vec3f {
  let on = uh_flag(2u);
  let pitch = select(-18.0, O.params[1].x, on);
  let bank = select(24.0, O.params[1].y, on);
  let q = rot2(uv, rad(bank));
  let y = q.y + clamp(pitch, -60.0, 60.0) * 0.0215;
  var c = mix(vec3f(0.022), vec3f(0.33, 0.37, 0.40), smoothstep(-px, px, y));
  let deg = y / 0.0215;
  let k = round(deg / 10.0);
  if (abs(k) > 0.5 && abs(k) < 9.5) {
    let d = abs(deg - k * 10.0) * 0.0215;
    c = put(c, select(vec3f(0.03), UHC_W, k < 0.0), aa_line(d, 0.008, px) * step(abs(q.x), select(0.15, 0.26, abs(k % 3.0) < 0.5)));
    let nc = num_code(u32(abs(k) * 10.0));
    let sx = sign(q.x);
    c = put(c, select(vec3f(0.03), UHC_W, k < 0.0), label_code(vec2f(q.x, y), vec2f(0.38 * sx, k * 0.215), nc.x, nc.y, 0.10, px) * step(abs(k % 3.0), 0.5));
  }
  c = put(c, UHC_W, aa_line(y, 0.012, px));
  let r = length(uv);
  // the outer ring, its bank marks at the foot, the pointer that rolls with the ball
  c = put(c, UHC_BG, smoothstep(0.80 - px, 0.80 + px, r));
  for (var i = 0; i < 9; i++) {
    let a = rad(180.0 + array<f32, 9>(-90.0, -60.0, -30.0, -20.0, 0.0, 20.0, 30.0, 60.0, 90.0)[i]);
    let d = vec2f(sin(a), cos(a));
    c = put(c, UHC_W, seg_line(uv, d * 0.83, d * select(0.97, 0.91, i == 3 || i == 5), 0.012, px));
  }
  let pd = rot2(vec2f(0.0, -0.79), rad(-bank));
  let pn = normalize(pd);
  let s = uv - pd;
  let al = dot(s, -pn);
  c = put(c, UHC_W, aa_fill(max(abs(s.x * pn.y - s.y * pn.x) - 0.055 + al * 0.42, max(-al, al - 0.12)), px));
  // the miniature aircraft, fixed
  let m = min(min(seg_d(uv, vec2f(-0.50, 0.0), vec2f(-0.17, 0.0)), seg_d(uv, vec2f(0.17, 0.0), vec2f(0.50, 0.0))), min(min(seg_d(uv, vec2f(-0.17, 0.0), vec2f(-0.10, -0.09)), seg_d(uv, vec2f(0.17, 0.0), vec2f(0.10, -0.09))), length(uv)));
  c = put(c, vec3f(0.01), aa_fill(m - 0.037, px));
  c = put(c, UHC_Y * 1.2, aa_fill(m - 0.024, px));
  if (!on) {
    let b = sd_box(uv, vec2f(0.40, -0.45), vec2f(0.20, 0.10));
    c = put(c, UHC_R, aa_fill(b, px));
    c = put(c, UHC_W, t5(uv, vec2f(0.40, -0.45), UH_OFF, 0.12, px, 0.0));
  }
  return c;
}

// The altimeter (AAU-31): one pointer for the hundreds, a counter for the
// thousands (its ten thousands drum hatched when zero), the setting's window.
fn uh_alt(uv: vec2f, px: f32) -> vec3f {
  let alt = O.params[0].y;
  var c = UHC_BG;
  c = put(c, UHC_W, ticks(uv, 0.0, 6.2831853, 50.0, 5.0, px));
  let k = round(ang_of(uv) / rad(36.0));
  let nc = num_code(u32((i32(k) + 10) % 10));
  let a = k * rad(36.0);
  c = put(c, UHC_W, label_code(uv, vec2f(sin(a), cos(a)) * 0.63, nc.x, nc.y, 0.20, px));
  let w = sd_box(uv, vec2f(-0.14, 0.20), vec2f(0.34, 0.115));
  c = put(c, vec3f(0.035), aa_fill(w, px));
  let pos = max(alt, 0.0);
  let th = floor(pos / 1000.0);
  let hd = floor(pos / 100.0);
  let frac = smoothstep(0.80, 1.0, fract(pos / 100.0));
  // ten thousands and thousands, then the hundreds' drum rolling
  let tens = u32(th / 10.0) % 10u;
  if (tens == 0u) {
    c = put(c, UHC_W * 0.7, aa_line(fract((uv.x + uv.y) * 12.0) - 0.5, 0.22, 0.1) * aa_fill(sd_box(uv, vec2f(-0.37, 0.20), vec2f(0.08, 0.095)), px));
  } else {
    let n1 = num_code(tens);
    c = put(c, UHC_W, label_code(uv, vec2f(-0.37, 0.20), n1.x, n1.y, 0.16, px));
  }
  let n2 = num_code(u32(th) % 10u);
  c = put(c, UHC_W, label_code(uv, vec2f(-0.19, 0.20), n2.x, n2.y, 0.16, px));
  if (w < 0.0) {
    let n3 = num_code(u32(hd) % 10u);
    let n4 = num_code((u32(hd) + 1u) % 10u);
    c = put(c, UHC_W, label_code(uv, vec2f(-0.01, 0.20 + frac * 0.21), n3.x, n3.y, 0.13, px));
    c = put(c, UHC_W, label_code(uv, vec2f(-0.01, 0.20 - 0.21 + frac * 0.21), n4.x, n4.y, 0.13, px));
    c = put(c, UHC_W, num_at(uv, vec2f(0.12, 0.20), 0.0, 0u, 2u, 0.09, px, 0.0));
  }
  c = put(c, UHC_W, t5(uv, vec2f(0.02, 0.42), UH_ALT, 0.11, px, 0.0));
  let b = sd_box(uv, vec2f(0.30, -0.16), vec2f(0.19, 0.075));
  c = put(c, vec3f(0.035), aa_fill(b, px));
  c = put(c, UHC_W, num_at(uv, vec2f(0.30, -0.16), G.cockpit[0].x / 100.0, 2u, 1u, 0.10, px, 0.0));
  return uh_needle(c, uv, fract(alt / 1000.0) * 6.2831853, 0.82, 0.040, px);
}

// The radio magnetic indicator: the card turns under its index; the single
// pointer to the ADF's station, the double one to the VOR's.
fn uh_rmi(uv: vec2f, px: f32) -> vec3f {
  let hdg = O.params[0].w;
  var c = UHC_BG;
  let q = rot2(uv, rad(-hdg));
  let r = length(uv);
  let th = ang_of(q);
  let k = round(th / rad(5.0));
  let major = abs(k - round(k / 2.0) * 2.0) < 0.5;
  c = put(c, UHC_W, aa_line((th - k * rad(5.0)) * r, 0.010, px) * smoothstep(select(0.80, 0.75, major), select(0.81, 0.76, major), r) * step(r, 0.87));
  let kl = round(th / rad(30.0));
  let cc = card_code(i32(kl));
  let la = kl * rad(30.0);
  let lp = rot2(q, la);
  c = put(c, UHC_W, label_code(lp, vec2f(0.0, 0.63), cc.x, cc.y, 0.16, px));
  let pw = uh_flag(2u);
  // the double pointer: the tuned VOR
  let st = G.cockpit[3];
  if (st.z > 0.5 && pw) {
    let a = atan2(st.x, st.y) - rad(hdg);
    let p = rot2(uv, a);
    let body = max(abs(abs(p.x) - 0.045) - 0.014, abs(p.y) - 0.52);
    let tip = max(abs(p.x) - 0.10 + (p.y - 0.46) * 0.62, max(0.46 - p.y, p.y - 0.62));
    c = put(c, UHC_W, aa_fill(min(body, tip), px) * step(0.12, r));
  }
  // the single one: the ADF
  let af = select(rad(90.0), rad(G.cockpit[1].z), G.cockpit[1].w > 0.5 && pw);
  {
    let p = rot2(uv, af);
    let body = max(abs(p.x) - 0.016, abs(p.y) - 0.54);
    let tip = max(abs(p.x) - 0.07 + (p.y - 0.44) * 0.36, max(0.44 - p.y, p.y - 0.63));
    c = put(c, UHC_Y, aa_fill(min(body, tip), px));
  }
  c = put(c, UHC_W, aa_fill(max(abs(uv.x) - (uv.y - 0.86) * 0.8, uv.y - 0.97), px));
  for (var i = 1; i < 8; i++) {
    let a = rad(45.0) * f32(i);
    let d = vec2f(sin(a), cos(a));
    c = put(c, UHC_W, seg_line(uv, d * 0.91, d * 0.97, 0.012, px));
  }
  return put(c, vec3f(0.05), aa_fill(r - 0.09, px));
}

fn uh_vsi(uv: vec2f, px: f32) -> vec3f {
  // zero at nine o'clock, 4,000 ft/min at three either way round, the first thousand spread
  let v = clamp(O.params[0].z / 1000.0, -4.2, 4.2);
  var c = UHC_BG;
  let r = length(uv);
  var b = wrapa(ang_of(uv) + rad(90.0));
  let s = sign(b);
  b = abs(b) / rad(170.0);
  // (the scale: x in thousands to the share of the half turn)
  let x = select((b - 0.40) / 0.2, b / 0.40, b < 0.40);
  let kk = select(1.0 + round(x * 2.0) * 0.5, round(x * 10.0) * 0.1, b < 0.40);
  let kc = clamp(kk, 0.0, 4.0);
  let at = select(0.40 + (kc - 1.0) * 0.2, kc * 0.40, kc < 1.0);
  let major = abs(kc - round(kc)) < 0.01 || abs(kc - 0.5) < 0.01;
  c = put(c, UHC_W, aa_line((b - at) * rad(170.0) * r, 0.011, px) * smoothstep(select(0.84, 0.77, major), select(0.85, 0.78, major), r) * step(r, 0.95));
  let kn = clamp(round(kc), 0.0, 4.0);
  let an = rad(-90.0) + s * rad(170.0) * select(0.40 + (kn - 1.0) * 0.2, 0.0, kn < 0.5);
  let nc = num_code(u32(kn));
  c = put(c, UHC_W, label_code(uv, vec2f(sin(an), cos(an)) * 0.62, nc.x, nc.y, 0.18, px));
  c = put(c, UHC_W, t5(uv, vec2f(-0.22, 0.20), UH_UP, 0.11, px, 0.0) + t5(uv, vec2f(-0.22, -0.20), UH_DN, 0.11, px, 0.0) + t5(uv, vec2f(0.14, -0.36), UH_FPM, 0.085, px, 0.0));
  let av = abs(v);
  let nv = select(0.40 + (av - 1.0) * 0.2, av * 0.40, av < 1.0);
  return uh_needle(c, uv, rad(-90.0) + sign(v) * nv * rad(170.0), 0.78, 0.045, px);
}

// The turn and slip: the needle over its doghouses, the ball in its curved tube.
fn uh_turn(uv: vec2f, px: f32) -> vec3f {
  var c = UHC_BG;
  for (var i = -1; i < 2; i++) {
    let a = rad(26.0) * f32(i);
    let p = rot2(uv - vec2f(0.0, -0.18), a) - vec2f(0.0, 0.92);
    c = put(c, UHC_W, aa_fill(max(abs(p.x) - 0.050, max(p.y - 0.02 + abs(p.x) * 0.8, -0.10 - p.y)), px));
  }
  c = put(c, UHC_W, t5(uv, vec2f(0.0, -0.18), UH_TURN, 0.105, px, 0.0));
  // the tube: an arc hung from above
  let tq = uv - vec2f(0.0, 1.10);
  let tr = length(tq);
  let ta = atan2(tq.x, -tq.y);
  let tube = max(abs(tr - 1.58) - 0.095, (abs(ta) - 0.36) * 1.58);
  c = put(c, vec3f(0.50, 0.50, 0.42), aa_fill(tube, px));
  c = put(c, vec3f(0.01), (aa_line((abs(ta) - 0.070) * 1.58, 0.010, px)) * aa_fill(tube, px));
  let ba = clamp(O.params[1].w, -1.0, 1.0) * 0.30;
  let bp = vec2f(0.0, 1.10) + vec2f(sin(ba), -cos(ba)) * 1.58;
  c = put(c, vec3f(0.008), aa_fill(length(uv - bp) - 0.078, px));
  c = put(c, vec3f(0.35), aa_fill(length(uv - bp - vec2f(-0.025, 0.028)) - 0.014, px));
  let a = clamp(O.params[1].z, -2.2, 2.2) * rad(26.0);
  let p = rot2(uv - vec2f(0.0, -0.18), a);
  c = put(c, UHC_W, aa_fill(max(abs(p.x) - 0.042, max(p.y - 0.80, 0.02 - p.y)), px));
  return c;
}

// The course indicator (ID-453 / ID-1347): the two bars, the course, TO and FROM, the flags.
fn uh_cdi(uv: vec2f, px: f32) -> vec3f {
  let n = G.nav;
  let f = u32(n.w + 0.5);
  var c = UHC_BG;
  let r = length(uv);
  let th = ang_of(rot2(uv, rad(-n.z)));
  let k = round(th / rad(10.0));
  let major = abs(k - round(k / 3.0) * 3.0) < 0.5;
  c = put(c, UHC_W, aa_line((th - k * rad(10.0)) * r, 0.010, px) * smoothstep(select(0.86, 0.80, major), select(0.87, 0.81, major), r) * step(r, 0.95));
  let cc = card_code(i32(round(th / rad(30.0))));
  let lp = rot2(uv, rad(-n.z) + round(th / rad(30.0)) * rad(30.0));
  c = put(c, UHC_W, label_code(lp, vec2f(0.0, 0.68), cc.x, cc.y, 0.14, px));
  c = put(c, UHC_Y, aa_fill(max(abs(uv.x) - (uv.y - 0.86) * 0.7, uv.y - 0.98), px));
  c = put(c, vec3f(0.028), aa_fill(r - 0.54, px));
  for (var i = -2; i < 3; i++) {
    if (i == 0) { continue; }
    c = put(c, UHC_W, aa_fill(min(length(uv - vec2f(f32(i) * 0.16, 0.0)), length(uv - vec2f(0.0, f32(i) * 0.16))) - 0.018, px));
  }
  c = put(c, UHC_W, aa_line(r - 0.055, 0.010, px));
  let live = (f & 1u) != 0u;
  let ins = aa_fill(r - 0.50, px);
  c = put(c, UHC_W, aa_line(uv.x - select(0.0, clamp(n.x, -1.0, 1.0) * 0.36, live), 0.016, px) * ins);
  c = put(c, UHC_W, aa_line(uv.y - select(0.36, clamp(n.y, -1.0, 1.0) * 0.36, (f & 8u) != 0u), 0.014, px) * ins);
  if (!live) {
    c = put(c, UHC_R, aa_fill(sd_box(uv, vec2f(-0.27, 0.22), vec2f(0.12, 0.065)), px));
    c = put(c, UHC_W, t5(uv, vec2f(-0.27, 0.22), UH_OFF, 0.075, px, 0.0));
  }
  if ((f & 2u) != 0u) { c = put(c, UHC_W, t5(uv, vec2f(0.28, 0.22), UH_TO, 0.10, px, 0.0)); }
  if ((f & 4u) != 0u) { c = put(c, UHC_W, t5(uv, vec2f(0.28, -0.22), UH_FR, 0.10, px, 0.0)); }
  return c;
}

fn uh_clock(uv: vec2f, px: f32) -> vec3f {
  let t = G.cockpit[16].z;
  var c = UHC_BG;
  c = put(c, UHC_W, ticks(uv, 0.0, 6.2831853, 60.0, 5.0, px));
  let k = round(ang_of(uv) / rad(30.0));
  let h = (i32(k) + 11) % 12 + 1;
  let nc = num_code(u32(h));
  let a = k * rad(30.0);
  c = put(c, UHC_W, label_code(uv, vec2f(sin(a), cos(a)) * 0.64, nc.x, nc.y, 0.17, px));
  c = uh_needle(c, uv, fract(t / 43200.0) * 6.2831853, 0.48, 0.055, px);
  c = uh_needle(c, uv, fract(t / 3600.0) * 6.2831853, 0.74, 0.040, px);
  return put(c, UHC_W, needle(uv, floor(fract(t / 60.0) * 60.0) / 60.0 * 6.2831853, 0.82, 0.012, 0.2, px));
}

// The dual tachometer: the engine's scale outside (pointer E), the rotor's inside (R).
fn uh_tach(uv: vec2f, px: f32) -> vec3f {
  let e = ScaleUh1(0.0, 72.0, 180.0, 510.0, 36.0, 5.0, 0.0, 10.0, 8.0, 1.0, 0.70, 0.125);
  let o = ScaleUh1(0.0, 350.0, 180.0, 501.0, 35.0, 5.0, 0.0, 50.0, 7.0, 10.0, 0.36, 0.105);
  var c = UHC_BG;
  c = uh_band(c, uv, e, 60.0, 64.0, UHC_Y, px);
  c = uh_band(c, uv, e, 64.0, 66.0, UHC_G, px);
  c = uh_scale(c, uv, e, px);
  c = uh_mark(c, uv, e, 67.0, UHC_R, px);
  let q = uv / 0.58;
  if (length(q) < 1.0) {
    c = put(c, UHC_G, arc(q, uh_ang(o, 294.0), uh_ang(o, 324.0), 0.90, 0.99, px * 1.7));
    c = put(c, UHC_W, sr71_scale(q, px * 1.7, rad(o.a0), rad(o.a1), 0.0, 350.0, 35.0, 5.0, 8.0, 0.0, 50.0, 10.0, 0.62, 0.19));
    let a = uh_ang(o, 339.0);
    c = put(c, UHC_R, seg_line(q, vec2f(sin(a), cos(a)) * 0.78, vec2f(sin(a), cos(a)) * 0.99, 0.035, px * 1.7));
  }
  let ar = uh_ang(o, G.cockpit[12].x);
  let ae = uh_ang(e, G.cockpit[12].y);
  c = uh_needle(c, uv, ar, 0.50, 0.060, px);
  c = uh_needle(c, uv, ae, 0.80, 0.042, px);
  // the letters on the pointers
  c = put(c, vec3f(0.01), t5(uv, vec2f(sin(ar), cos(ar)) * 0.24, UH_R, 0.07, px, 0.0));
  return c;
}

// The gas producer's tachometer: tens round the dial, the units on a little one.
fn uh_n1(uv: vec2f, px: f32) -> vec3f {
  let s = ScaleUh1(0.0, 110.0, 0.0, 250.0, 22.0, 2.0, 0.0, 20.0, 6.0, 1.0, 0.62, 0.17);
  let v = G.cockpit[12].z;
  var c = uh_scale(UHC_BG, uv, s, px);
  c = uh_mark(c, uv, s, 101.5, UHC_R, px);
  let q = (uv - vec2f(-0.40, 0.36)) / 0.34;
  if (length(q) < 1.15) {
    c = put(c, UHC_W, ticks(q, 0.0, 6.2831853, 10.0, 5.0, px * 3.0));
    c = put(c, UHC_W, needle(q, fract(v / 10.0) * 6.2831853, 0.78, 0.10, 0.2, px * 3.0));
  }
  c = put(c, UHC_W, t5(uv, vec2f(0.10, -0.20), UH_PCT, 0.095, px, 0.0) + t5(uv, vec2f(0.10, -0.35), UH_RPM, 0.095, px, 0.0));
  return uh_needle(c, uv, uh_ang(s, v), 0.74, 0.055, px);
}

// The small gauges: scale, bands, marks and words by id.
fn uh_small(id: u32, uv: vec2f, px: f32) -> vec3f {
  let full = ScaleUh1(0.0, 100.0, -150.0, 150.0, 20.0, 2.0, 0.0, 20.0, 6.0, 1.0, 0.60, 0.19);
  var s = full;
  var c = UHC_BG;
  var v = 0.0;
  var w1 = UH_OIL;
  var w2 = UH_PSI;
  let r12 = G.cockpit[12]; let r13 = G.cockpit[13]; let r14 = G.cockpit[14]; let r15 = G.cockpit[15];
  switch id {
    case 209u: { v = r13.x; w1 = UH_TORQUE; c = uh_mark(c, uv, s, 50.0, UHC_R, px); }
    case 211u: {
      s = ScaleUh1(0.0, 1000.0, -150.0, 150.0, 20.0, 2.0, 0.0, 200.0, 6.0, 100.0, 0.60, 0.19);
      v = r12.w; w1 = UH_EGT; w2 = UH_CX100;
      c = uh_band(c, uv, s, 400.0, 610.0, UHC_G, px);
      c = uh_band(c, uv, s, 610.0, 625.0, UHC_Y, px);
      c = uh_mark(c, uv, s, 625.0, UHC_R, px);
      c = uh_mark(c, uv, s, 760.0, UHC_R, px);
    }
    case 212u: {
      s = ScaleUh1(0.0, 50.0, -130.0, 130.0, 10.0, 2.0, 0.0, 10.0, 6.0, 1.0, 0.58, 0.19);
      v = r14.z; w1 = UH_FUEL;
      c = uh_band(c, uv, s, 5.0, 35.0, UHC_G, px);
      c = uh_mark(c, uv, s, 5.0, UHC_R, px);
      c = uh_mark(c, uv, s, 35.0, UHC_R, px);
    }
    case 213u: {
      s = ScaleUh1(0.0, 1600.0, -130.0, 130.0, 16.0, 2.0, 0.0, 400.0, 5.0, 100.0, 0.58, 0.19);
      v = r13.y; w1 = UH_FUEL; w2 = UH_LBS;
    }
    case 214u: {
      v = r13.z; w1 = UH_ENG;
      c = uh_band(c, uv, s, 80.0, 100.0, UHC_G, px);
      c = uh_mark(c, uv, s, 25.0, UHC_R, px);
      c = uh_mark(c, uv, s, 100.0, UHC_R, px);
    }
    case 215u: {
      s = ScaleUh1(-50.0, 150.0, -130.0, 130.0, 20.0, 5.0, 0.0, 50.0, 4.0, 1.0, 0.56, 0.17);
      v = r13.w; w1 = UH_ENG; w2 = UH_DEGC;
      c = uh_mark(c, uv, s, 93.0, UHC_R, px);
    }
    case 216u: {
      v = r14.x; w1 = UH_XMSN;
      c = uh_band(c, uv, s, 40.0, 60.0, UHC_G, px);
      c = uh_mark(c, uv, s, 30.0, UHC_R, px);
      c = uh_mark(c, uv, s, 70.0, UHC_R, px);
    }
    case 217u: {
      s = ScaleUh1(-50.0, 150.0, -130.0, 130.0, 20.0, 5.0, 0.0, 50.0, 4.0, 1.0, 0.56, 0.17);
      v = r14.y; w1 = UH_XMSN; w2 = UH_DEGC;
      c = uh_mark(c, uv, s, 110.0, UHC_R, px);
    }
    case 218u, 220u: {
      s = ScaleUh1(0.0, 125.0, -70.0, 70.0, 5.0, 5.0, 0.0, 50.0, 3.0, 10.0, 0.66, 0.20);
      v = select(r15.y, r14.w, id == 218u) * 100.0;
      if (id == 218u) { w1 = UH_MAIN; } else { w1 = UH_STBY; }
      w2 = UH_LOAD;
      c = uh_mark(c, uv, s, 100.0, UHC_R, px);
    }
    case 219u: {
      s = ScaleUh1(0.0, 30.0, -70.0, 70.0, 6.0, 2.0, 0.0, 10.0, 4.0, 1.0, 0.64, 0.20);
      v = r15.x; w1 = UH_DC; w2 = vec4u(0u);
    }
    default: {
      s = ScaleUh1(0.0, 150.0, -70.0, 70.0, 6.0, 2.0, 0.0, 50.0, 4.0, 1.0, 0.64, 0.20);
      v = r15.z; w1 = UH_AC; w2 = vec4u(0u);
      c = uh_band(c, uv, s, 104.0, 122.0, UHC_G, px);
    }
  }
  // (the words between the hub and the scale's open foot, clear of its first and last numbers)
  let y0 = select(-0.20, -0.30, id >= 218u);
  let lh = select(0.105, 0.12, id >= 218u);
  c = uh_scale(c, uv, s, px);
  c = put(c, UHC_W, t5(uv, vec2f(0.0, y0), w1, lh, px, 0.0));
  if (w2.w != 0u) { c = put(c, UHC_W, t5(uv, vec2f(0.0, y0 - 0.16), w2, lh, px, 0.0)); }
  return uh_needle(c, uv, uh_ang(s, v), 0.74, 0.060, px);
}

// The standby compass: the card floating behind its window, read against the lubber line.
fn uh_compass(uv: vec2f, px: f32) -> vec3f {
  let x = uv.x * 1.55;
  // (a drum read from behind: the numbers grow to the left)
  let v = O.params[0].w - asin(clamp(x / 1.75, -1.0, 1.0)) * 57.3 * 0.9;
  var c = vec3f(0.018);
  let k = round(v / 10.0) * 10.0;
  let dx = (v - k) / 10.0 * 0.30;
  let major = abs(k - round(k / 30.0) * 30.0) < 0.1;
  c = put(c, UHC_W, aa_line(dx, 0.016, px * 1.55) * step(uv.y, select(-0.35, -0.10, major)) * step(-0.85, uv.y));
  let k3 = round(v / 30.0) * 30.0;
  let cc = card_code(i32(round(k3 / 30.0)));
  c = put(c, UHC_W, label_code(vec2f(-(v - k3) / 30.0 * 1.10, uv.y), vec2f(0.0, 0.34), cc.x, cc.y, 0.62, px * 1.55));
  return put(c, UHC_R, aa_line(x, 0.020, px * 1.55));
}

// The operating limits decal: the airspeed limits ([TM] figure 5-2) by weight and height.
fn uh_limits(uv: vec2f, px: f32) -> vec3f {
  let p = vec2f(uv.x * 2.0, uv.y);
  let a = px * 1.4;
  var c = vec3f(0.012);
  var ink = max(box_line(p, vec2f(0.0), vec2f(1.94, 0.94), 0.015, a), t5(p, vec2f(0.0, 0.74), UH_LIM0, 0.19, a, 0.0));
  ink = max(ink, aa_line(p.y - 0.56, 0.010, a) * step(abs(p.x), 1.94));
  ink = max(ink, t5(p, vec2f(-1.28, 0.38), UH_FT100, 0.14, a, 0.0));
  ink = max(ink, max(t5(p, vec2f(-0.25, 0.38), UH_W1, 0.15, a, 0.0), max(t5(p, vec2f(0.60, 0.38), UH_W2, 0.15, a, 0.0), t5(p, vec2f(1.42, 0.38), UH_W3, 0.15, a, 0.0))));
  // (height in hundreds of feet; the limits fall off with height, uh1/flight.rs VNE)
  let row = clamp(floor((0.24 - p.y) / 0.235), 0.0, 4.0);
  let y = 0.24 - (row + 0.5) * 0.235;
  let h = row * 30.0 + 20.0 * step(row, 0.0);
  ink = max(ink, num_at(p, vec2f(-1.28, y), h, 0u, 1u, 0.15, a, 0.0));
  let col = clamp(round((p.x + 0.25) / 0.835), 0.0, 2.0);
  ink = max(ink, num_at(p, vec2f(-0.25 + col * 0.835, y), 124.0 - 5.0 * col * step(0.5, col) - row * 7.0, 0u, 1u, 0.15, a, 0.0));
  return put(c, UHC_W, ink);
}
// The compass correction card: handwritten figures in its frame.
fn uh_card(uv: vec2f, px: f32) -> vec3f {
  var c = vec3f(0.55, 0.54, 0.47);
  let p = vec2f(uv.x * 0.65, uv.y);
  let a = px;
  var ink = box_line(p, vec2f(0.0), vec2f(0.60, 0.94), 0.010, a);
  ink = max(ink, aa_line(p.x, 0.006, a));
  ink = max(ink, aa_line(p.y - 0.70, 0.006, a));
  let row = clamp(floor((0.66 - p.y) / 0.265), 0.0, 5.0);
  let y = 0.66 - (row + 0.5) * 0.265;
  let side = step(0.0, p.x);
  let hd = (row + side * 6.0) * 30.0;
  ink = max(ink, num_at(p, vec2f(-0.40 + side * 0.60, y), hd, 0u, 3u, 0.12, a, 0.0));
  ink = max(ink, 0.8 * num_at(p, vec2f(-0.14 + side * 0.60, y), (hd + round((hash1(hd + 3.0) - 0.5) * 5.0) + 360.0) % 360.0, 0u, 3u, 0.12, a, 0.0));
  return put(c, vec3f(0.02, 0.02, 0.05), ink);
}

fn display_uh1(id: u32, uv: vec2f, px0: f32, night: f32, panel: f32) -> FaceUh1 {
  let px = max(px0 * 1.1, 0.004);
  var o = FaceUh1(UHC_BG, vec3f(0.0), 0.55);
  // the dials' own light: red-white posts on their rims, only with the panel lights on
  var lit = 0.011;
  if (id >= 300u) {
    // an engraved word: white fill in the black plate (cockpit.rs `word`'s margins)
    let t = uh_label(id - 300u);
    let w = (f32(t.w >> 24u) * 1.45 - 0.45) * 0.25 + 0.3;
    let p = vec2f(uv.x * w, uv.y * 0.72);
    o.c = put(vec3f(0.021), UHC_W * 0.9, t5(p, vec2f(0.0), t, 1.0, max(px0 * 0.72, 0.01), 0.0));
    lit = 0.009;
  } else {
    switch id {
      case 200u: {
        let s = ScaleUh1(0.0, 150.0, 0.0, 320.0, 30.0, 2.0, 0.0, 20.0, 8.0, 1.0, 0.62, 0.17);
        var c = UHC_BG;
        c = uh_mark(c, uv, s, 124.0, UHC_R, px);
        c = put(c, UHC_W, t5(uv, vec2f(0.0, 0.26), UH_KNOTS, 0.11, px, 0.0));
        o.c = uh_gauge(uv, s, O.params[0].x, px, c);
      }
      case 201u: { o.c = uh_adi(uv, px); }
      case 202u: { o.c = uh_alt(uv, px); }
      case 203u: { o.c = uh_rmi(uv, px); }
      case 204u: { o.c = uh_vsi(uv, px); }
      case 205u: { o.c = uh_turn(uv, px); }
      case 206u: { o.c = uh_cdi(uv, px); }
      case 207u: { o.c = uh_clock(uv, px); }
      case 208u: { o.c = uh_tach(uv, px); }
      case 210u: { o.c = uh_n1(uv, px); }
      case 222u: {
        // the caution panel: amber words on black bars, two columns of ten
        let bits = u32(G.cockpit[16].x + 0.5);
        let q = vec2f((uv.x * 0.5 + 0.5) * 2.0, (0.5 - uv.y * 0.5) * 10.0);
        let k = u32(clamp(floor(q.y), 0.0, 9.0)) + 10u * u32(clamp(floor(q.x), 0.0, 1.0));
        let cell = fract(q) - 0.5;
        let aa = px * 5.0;
        let b = sd_box(vec2f(cell.x * 5.7, cell.y), vec2f(0.0), vec2f(2.70, 0.40));
        let p = vec2f(cell.x * 5.7, -cell.y);
        let t = t5(p, vec2f(0.0), uh_caution(k), 0.42, aa, 0.0);
        let on = (bits & (1u << k)) != 0u;
        o.c = put(vec3f(0.012), vec3f(0.030, 0.029, 0.026), aa_fill(b, aa));
        o.c = put(o.c, vec3f(0.060, 0.048, 0.028), t);
        if (on) { o.e = vec3f(1.0, 0.50, 0.05) * t; }
        o.rough = 0.3;
      }
      case 223u, 224u, 225u: {
        // a warning light's lens: its word dark until lit
        let fire = id == 225u;
        let on = uh_flag(select(select(16u, 4u, id == 224u), 8u, fire));
        let p = vec2f(uv.x * 1.85, uv.y);
        var t = 0.0;
        if (id == 223u) { t = t5(p, vec2f(0.0, 0.36), UH_MASTER, 0.44, px * 1.8, 0.0) + t5(p, vec2f(0.0, -0.36), UH_CAUTION, 0.44, px * 1.8, 0.0); }
        if (id == 224u) { t = t5(p, vec2f(0.0, 0.0), UH_RPM, 0.80, px * 1.8, 0.0); }
        if (fire) { t = t5(p, vec2f(0.0, 0.0), UH_FIRE, 0.80, px * 1.8, 0.0); }
        let col = select(vec3f(1.0, 0.46, 0.04), vec3f(1.0, 0.06, 0.02), id != 223u);
        o.c = put(col * 0.016 + vec3f(0.010), vec3f(0.003), t);
        if (on) { o.e = col * (0.55 * (1.0 - 0.93 * t)); }
        o.rough = 0.2;
      }
      case 226u: { o.c = uh_limits(uv, px); }
      case 227u: { o.c = uh_compass(uv, px); }
      case 228u: { o.c = uh_card(uv, px); }
      case 229u, 230u: {
        // the radios' mechanical counters: the tuned NAV and ADF frequencies
        let p = vec2f(uv.x * 3.3, uv.y);
        let f = G.cockpit[1];
        o.c = vec3f(0.02);
        let adf = id == 230u;
        let v = select(f.x, f.y, adf);
        if (v > 1.0) { o.c = put(o.c, UHC_W, num_at(p, vec2f(0.0), v, select(2u, 0u, adf), select(3u, 4u, adf), 1.0, px * 3.0, 0.0)); }
      }
      default: { o.c = uh_small(id, uv, px); }
    }
  }
  o.e = o.e * mix(0.060, 0.016, night) + o.c * vec3f(1.0, 0.62, 0.42) * lit * night * panel;
  return o;
}
