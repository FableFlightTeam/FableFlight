// The UH-1H's outside (aircraft/uh1/exterior.rs), kind 19: its windows and
// doors, the riveted aluminium skin, its schemes, wear and finishes. Appended
// to plane.wgsl; all but `window_uh1` is used only in the shader specialised
// to it (KIND == 19u). Coordinates as exterior.rs: d (m aft of the nose) and
// h (m over the ground): body z + 3.687, y + 1.58.

const UH_D0 = 3.687;
const UH_H0 = 1.58;
fn uh1_rect(p: vec2f, lo: vec2f, hi: vec2f) -> f32 {
  let q = abs(p - (lo + hi) * 0.5) - (hi - lo) * 0.5;
  return length(max(q, vec2f(0.0))) + min(max(q.x, q.y), 0.0);
}
fn uh1_pillar(h: f32) -> f32 { return 0.76 + max(h - 1.43, 0.0) * 0.667; }
// Keep in step with exterior.rs `window`.
fn window_uh1(p: vec3f) -> f32 {
  let d = p.z + UH_D0;
  let h = p.y + UH_H0;
  let ax = abs(p.x);
  let q = vec2f(d, h);
  var w = max(max(1.635 - 0.24 * ax * ax - h, d - 1.085), max(d - (uh1_pillar(h) - 0.055), 0.045 - ax));
  let q3 = vec3f(max(0.040 - d, d - 0.70), 0.250 - ax, h - 1.06) + 0.070;
  w = min(w, length(max(q3, vec3f(0.0))) + min(max(q3.x, max(q3.y, q3.z)), 0.0) - 0.070);
  w = min(w, max(max(max(1.215 - d, d - 1.640), max(0.300 - ax, ax - 0.820)), 2.18 - h));
  if (ax > 0.62) {
    w = min(w, sd_poly(q, quad(vec2f(0.885, 1.35), vec2f(1.215, 1.35), vec2f(1.215, 1.93), vec2f(0.905, 1.46)), 4) - 0.018);
    w = min(w, uh1_rect(q, vec2f(1.320, 1.350), vec2f(1.640, 2.030)) - 0.025);
    w = min(w, uh1_rect(q, vec2f(2.125, 1.400), vec2f(2.395, 1.930)) - 0.040);
    w = min(w, uh1_rect(q, vec2f(2.715, 1.405), vec2f(3.265, 1.925)) - 0.055);
    w = min(w, uh1_rect(q, vec2f(3.565, 1.405), vec2f(4.195, 1.925)) - 0.055);
  }
  return w;
}
// Distance to the doors' outlines.
fn door_uh1(L: vec3f) -> f32 {
  if (abs(L.x) < 0.62) { return 1.0; }
  let q = vec2f(L.z + UH_D0, L.y + UH_H0);
  var g = abs(sd_poly(q, array<vec2f, 5>(vec2f(0.76, 0.85), vec2f(1.74, 0.85), vec2f(1.74, 2.15), vec2f(1.240, 2.15), vec2f(0.76, 1.43)), 5));
  g = min(g, abs(uh1_rect(q, vec2f(1.980, 0.83), vec2f(2.510, 2.13))));
  g = min(g, abs(uh1_rect(q, vec2f(2.510, 0.83), vec2f(4.480, 2.13))));
  return g;
}

// ---------------------------------------------------------------- the skin

// A row of rivets: x the dome of a raised head, the pitch 25 mm as the real skins' (about 1 in).
fn uh1_row(along: f32, across: f32) -> f32 { return rivets(along, across, 0.0254, 0.0034); }
// The nearest lap or panel seam (x) and the rivets along the frames and
// stringers (y); z an access panel's quarter-turn fasteners.
fn seams_uh1(pt: u32, L: vec3f, Nl: vec3f) -> vec3f {
  let d = L.z + UH_D0;
  let h = L.y + UH_H0;
  let ax = abs(L.x);
  var seam = 1.0;
  var rv = 0.0;
  var qt = 0.0;
  let q = vec2f(d, h);
  // round the section: measured along whichever way the skin runs
  let round_ = select(ax, h, abs(Nl.x) > 0.6);
  if (pt == P_FUSE) {
    // the nose door over the battery, the belts round the windscreen and under the chin
    if (d < 0.76) {
      let nose = abs(max(max(0.10 - d, d - 0.50), ax - 0.34));
      if (h > 1.12) { seam = min(seam, nose); qt = max(qt, rivets(d + ax, nose - 0.018, 0.16, 0.0060)); }
      seam = min(seam, abs(h - 1.10));
      rv = max(rv, uh1_row(d + ax, abs(abs(h - 1.10) - 0.016)));
    }
    // frames: either side of the doors, over the cabin, aft of it
    for (var i = 0; i < 7; i++) {
      let s = abs(d - array<f32, 7>(0.720, 1.860, 4.520, 4.840, 5.170, 5.500, 5.880)[i]);
      rv = max(rv, uh1_row(round_, abs(s - 0.011)));
      if (i == 2 || i == 5) { seam = min(seam, s); }
    }
    // round the doors' edges and every window's frame
    let dg = door_uh1(L);
    if (dg < 0.03) { rv = max(rv, uh1_row(d + h, abs(dg - 0.014))); }
    let wd = window_uh1(L);
    if (wd > 0.0 && wd < 0.04) {
      var along = d + h;
      if (h > 2.18 || h < 1.10) { along = d + ax; } else if (d < 1.12 && ax < 0.95) { along = h + ax; }
      rv = max(rv, uh1_row(along, abs(wd - 0.026)));
    }
    if (h > 2.22) {
      // the roof: its laps along and the beams across it
      seam = min(seam, abs(ax - 0.62));
      rv = max(rv, uh1_row(d, abs(abs(ax - 0.62) - 0.012)));
      rv = max(rv, uh1_row(d, abs(ax - 0.98)));
      for (var i = 0; i < 5; i++) { rv = max(rv, uh1_row(L.x, abs(d - array<f32, 5>(1.70, 2.20, 2.70, 3.20, 3.70)[i]))); }
    }
    if (h < 0.86 && d > 0.74) {
      // the sill's doubler, the belly's access panels between its keel beams
      rv = max(rv, uh1_row(d, abs(abs(h - 0.790) - 0.015)));
      let keel = abs(ax - 0.44);
      seam = min(seam, keel);
      rv = max(rv, uh1_row(d, abs(keel - 0.013)));
      if (ax < 0.44) {
        let s = abs((fract(d / 0.62) - 0.5) * 0.62);
        seam = min(seam, s);
        qt = max(qt, rivets(L.x, s - 0.022, 0.11, 0.0060));
      }
    }
    if (d > 4.48) {
      // the aft cabin: the electrical and oil compartments' doors, the longerons
      let a = min(abs(uh1_rect(q, vec2f(4.915, 1.235), vec2f(5.460, 1.640)) - 0.012), abs(uh1_rect(q, vec2f(4.915, 0.880), vec2f(5.460, 1.190)) - 0.012));
      seam = min(seam, min(a, abs(uh1_rect(q, vec2f(5.540, 1.235), vec2f(5.860, 1.620)) - 0.012)));
      rv = max(rv, uh1_row(d, abs(h - 1.700)));
      rv = max(rv, uh1_row(d, abs(h - 1.213)) * step(5.5, d));
      rv = max(rv, uh1_row(d, abs(h - 0.840)) * step(4.5, d));
    }
  }
  if (pt == P_COWL) {
    for (var i = 0; i < 5; i++) {
      let s = abs(d - array<f32, 5>(2.96, 3.740, 4.400, 4.960, 5.470)[i]);
      seam = min(seam, s);
      rv = max(rv, uh1_row(round_, abs(s - 0.014)));
    }
    if (d > 3.74 && d < 5.9) { seam = min(seam, abs(ax - 0.16)); qt = max(qt, rivets(d, abs(ax - 0.16) - 0.020, 0.14, 0.0060) * step(2.5, h)); }
    let foot = h - mix(2.335, 2.14, smoothstep(4.2, 5.6, d));
    rv = max(rv, uh1_row(d, abs(foot)));
  }
  if (pt == P_TAIL) {
    if (ax < 0.22 && d > 10.7 && h > 1.95) {
      // the fin: ribs square to its spar, the spars' rows, the tip's cap
      let u = rot2(q - vec2f(11.2, 1.81), -0.66);
      rv = max(rv, uh1_row(u.x, abs((fract(u.y / 0.285) - 0.5) * 0.285)));
      rv = max(rv, uh1_row(u.y, abs(u.x + 0.20)));
      rv = max(rv, uh1_row(u.y, abs(u.x - 0.17)));
      seam = min(seam, abs(u.y - 1.50));
    } else if (d > 8.95 && ax > 0.24) {
      // the elevator: ribs and spars
      rv = max(rv, uh1_row(d, abs((fract((ax - 0.30) / 0.22) - 0.5) * 0.22)));
      rv = max(rv, uh1_row(L.x, abs(d - 9.34)));
      rv = max(rv, uh1_row(L.x, abs(d - 9.72)));
    } else {
      // the boom: frames every 41 cm, four longerons, the skins' laps between them
      let k = (d - 6.29) / 0.41;
      let s = abs((fract(k + 0.5) - 0.5) * 0.41);
      rv = max(rv, uh1_row(round_, abs(s - 0.010)));
      if (fract(round(k) * 0.333333) < 0.1) { seam = min(seam, s); }
      let mid = mix(1.362, 1.79, sat((d - 6.29) / 4.9));
      let hh = mix(0.50, 0.22, sat((d - 6.29) / 4.9));
      rv = max(rv, uh1_row(d, abs(abs(h - mid) - hh * 0.62)));
      rv = max(rv, uh1_row(d, abs(h - mid)));
      seam = min(seam, abs(h - mid - hh * 0.66));
      // the inspection plates low on the left
      let c = abs(length(vec2f(d - 7.50, h - 1.24)) - 0.055);
      if (L.x < 0.0) { seam = min(seam, c); }
    }
  }
  return vec3f(seam, rv, qt);
}
fn relief_uh1(pt: u32, uv: vec2f, L: vec3f, Nl: vec3f, px: f32) -> vec3f {
  let gw = max(0.0016, px * 0.9);
  let s = seams_uh1(pt, L, Nl);
  let dg = door_uh1(L);
  let near = 1.0 - smoothstep(0.0012, 0.0060, px);
  var hgt = -0.0012 * line(dg, gw * 2.0) * min(1.0, 0.0035 / gw);
  hgt -= 0.0005 * line(s.x, gw) * min(1.0, 0.0020 / gw);
  // raised heads, and the skin drawn down round each row of them: the
  // quilted look of thin riveted aluminium in a low light
  hgt += s.y * 0.00080 * near + s.z * 0.0006 * near;
  hgt += (nz(L * 2.1).r - 0.5) * 0.0020 + (nz(L * 5.5).g - 0.5) * 0.00060;
  let _u = uv;
  return vec3f(hgt, sat(line(dg, gw * 2.4) + 0.8 * line(s.x, gw * 1.6) + 0.35 * smoothstep(0.0, 0.2, s.y) * near), s.z);
}

// ---------------------------------------------------------------- the paint

// The title on both sides of the boom, reading right way round.
fn uh1_title(L: vec3f, aa: f32, h0: f32, size: f32) -> f32 {
  let d = L.z + UH_D0;
  let h = L.y + UH_H0;
  if (abs(L.x) < 0.06 || d < 6.5 || d > 9.1) { return 0.0; }
  // (along the boom's own slope)
  let y = h - h0 - (d - 7.75) * 0.075;
  return title_ink(vec2f((d - 7.75) * -sign(L.x), y), vec2f(0.0), size, 0.24, aa);
}
// uh1::LIVERIES: 1 olive drab, 2 fire and rescue, 3 charter, 4 a gloss warbird
// (2 to 4 and every name fictional). Style 0 is plain white.
// Which skin a fitting painted with the airframe (P_NACELLE) stands on.
fn uh1_zone(L: vec3f) -> u32 {
  if (L.z + UH_D0 > 6.3) { return P_TAIL; }
  return select(P_FUSE, P_COWL, L.y + UH_H0 > 2.33 && abs(L.x) < 0.5 && L.z + UH_D0 > 2.4);
}
fn livery_uh1(L: vec3f, aa: f32, pt0: u32) -> vec3f {
  let pt = select(pt0, uh1_zone(L), pt0 == P_NACELLE);
  let style = livery_style();
  if (style == 0u) { return WHITE_PAINT; }
  let d = L.z + UH_D0;
  let h = L.y + UH_H0;
  let ax = abs(L.x);
  let elevator = pt == P_TAIL && ax > 0.24 && d > 8.9;
  var c = PT.a.rgb;
  if (style == 1u || style == 4u) {
    // the glare panel in matt black ahead of the windscreens, over the nose
    let glare = max(d - 0.80, 1.36 - h + 0.10 * smoothstep(0.2, 0.0, d));
    if (pt == P_FUSE) { c = mix(c, PT.b.rgb * select(1.0, 0.015, style == 4u), smoothstep(aa, -aa, glare)); }
    // the tail rotor's warning band round the boom
    let band = abs(d - 10.30) - 0.085;
    if (pt == P_TAIL && !elevator) { c = mix(c, PT.c.rgb, smoothstep(aa, -aa, band)); }
    if (style == 4u) {
      // a wide band round the boom, edged thin
      let b2 = abs(d - 6.80) - 0.16;
      if (pt == P_TAIL && !elevator) { c = mix(c, PT.b.rgb, smoothstep(aa, -aa, b2)); }
    }
    let t = uh1_title(L, aa, select(1.55, 1.55, style == 1u), select(0.15, 0.24, style == 4u));
    return mix(c, PT.d.rgb, t);
  }
  if (style == 2u) {
    // white over red, the break rising aft in a curve to the boom, a thin dark line along it
    let br = 1.215 + 0.12 * smoothstep(4.3, 6.4, d) + 0.085 * max(d - 6.4, 0.0);
    let e = h - br;
    c = mix(PT.b.rgb, PT.a.rgb, smoothstep(-aa, aa, e));
    c = mix(c, PT.c.rgb, smoothstep(0.012 + aa, 0.012 - aa, abs(e - 0.045)));
    if (pt == P_TAIL && d > 10.75) { c = PT.b.rgb; }
    if (elevator) { c = PT.b.rgb; }
    if (pt == P_COWL) { c = mix(PT.a.rgb, PT.b.rgb, smoothstep(2.50 - aa, 2.50 + aa, h)); }
    return mix(c, PT.d.rgb, uh1_title(L, aa, 1.735, 0.165));
  }
  // 3: a pale sweep over the dark body, up from the nose's chin to the cowling
  let e = h - (1.02 + 0.06 * d + 0.030 * d * d);
  let sw = smoothstep(-aa, aa, e) * smoothstep(aa, -aa, e - 0.13 - 0.05 * d);
  if (d < 5.6 && pt != P_TAIL) { c = mix(c, PT.b.rgb, sw); }
  let ln = abs(e + 0.055) - 0.018;
  if (d < 5.6 && pt != P_TAIL) { c = mix(c, PT.c.rgb, smoothstep(aa, -aa, ln)); }
  if (pt == P_TAIL && d > 10.75) { c = mix(PT.c.rgb, PT.b.rgb, smoothstep(2.60 - aa, 2.60 + aa, h)); }
  if (elevator) { c = PT.b.rgb; }
  return mix(c, PT.d.rgb, uh1_title(L, aa, 1.55, 0.23));
}
// Soot down the boom behind the tailpipe, hydraulic oil and dust from the
// roof and the transmission, mud thrown up along the belly.
fn weather_uh1(L: vec3f, N: vec3f, base: vec3f, belly: f32) -> vec4f {
  var c = base;
  let d = L.z + UH_D0;
  let h = L.y + UH_H0;
  let hard = select(0.45, 1.0, livery_style() == 1u);
  if (d > 5.7 && h > 1.55) {
    let e = d - 5.7;
    let streak = nz(vec3f(L.x * 5.0, h * 8.0, d * 0.35)).r;
    let soot = sat(N.y * 0.8 + 0.35) * exp(-e / 2.6) * (0.35 + 0.8 * streak);
    c = mix(c, vec3f(0.018, 0.016, 0.014), sat(soot * 0.75 * hard));
  }
  let run = nz(vec3f(d * 7.0, h * 0.55, L.x * 7.0));
  if (abs(N.x) > 0.5 && h > 1.4 && d > 3.0 && d < 5.6) {
    // streaks washed down the sides from the engine deck
    let s = smoothstep(0.56, 0.80, run.g) * smoothstep(1.4, 2.3, h);
    c = mix(c, c * vec3f(0.42, 0.38, 0.32), s * 0.55 * hard);
  }
  let mud = smoothstep(1.05, 0.45, h) * smoothstep(0.35, 0.75, nz(L * 2.7).b + 0.15 * belly);
  c = mix(c, vec3f(0.105, 0.080, 0.052), mud * 0.35 * hard * step(d, 6.4));
  return vec4f(c, 0.08 * belly);
}

// ---------------------------------------------------------------- the finishes

fn finish_uh1(f0: Finish320, id: u32, pt: u32, L: vec3f, Nl: vec3f, uv: vec2f, wear: f32, rel: vec3f, px: f32) -> Finish320 {
  var f = f0;
  let d = L.z + UH_D0;
  let h = L.y + UH_H0;
  let _w = wear;
  if (pt == P_BLADE) {
    // A bonded aluminium blade: matt black under, olive drab over; uv.x the
    // span fraction, uv.y metres ahead of the quarter chord.
    let r = uv.x * 7.356;
    let grain = nz(vec3f(r * 6.0, uv.y * 40.0, 0.4)).g;
    let streak = nz(vec3f(r * 0.5, uv.y * 22.0, 0.1)).r;
    if (r < 1.03) {
      f.rough = 0.45 + 0.15 * grain;
      f.c *= 0.8 + 0.4 * grain;
      return f;
    }
    let lead = 0.133 - uv.y;
    let aa = px * 0.8 + 0.0006;
    let top = smoothstep(-0.2, 0.2, Nl.y);
    f.metal = 0.0;
    f.c = mix(vec3f(0.020, 0.020, 0.020), vec3f(0.033, 0.034, 0.018), top) * (0.75 + 0.5 * streak);
    f.rough = 0.74 + 0.14 * grain;
    f.spec_k = 0.45;
    // the yellow tip, 15 cm
    let tip = smoothstep(-aa, aa, r - 7.206);
    f.c = mix(f.c, vec3f(0.58, 0.37, 0.018) * (0.8 + 0.3 * streak), tip);
    // the abrasion strip along the leading edge, sanded bright
    let sh = smoothstep(-aa, aa, r - 1.30) * smoothstep(aa, -aa, lead - 0.048);
    f.c = mix(f.c, vec3f(0.46, 0.46, 0.47) * (0.7 + 0.45 * grain), sh);
    f.metal = mix(f.metal, 0.92, sh);
    f.rough = mix(f.rough, 0.34 + 0.15 * nz(vec3f(r * 80.0, uv.y * 8.0, 0.7)).r, sh);
    // paint worn off behind it toward the tip; the spar's and the trailing edge's bond lines
    let worn = smoothstep(0.55, 1.0, uv.x) * smoothstep(0.15, 0.05, lead) * (0.10 + 0.25 * smoothstep(0.3, 0.8, streak)) * (1.0 - sh);
    f.c = mix(f.c, vec3f(0.34, 0.34, 0.33), worn * 0.7);
    f.metal = mix(f.metal, 0.8, worn * 0.7);
    f.c *= 1.0 - 0.45 * (line(lead - 0.050, aa) + line(lead - 0.205, aa) + line(lead - 0.505, aa)) * min(1.0, 0.0012 / aa);
    return f;
  }
  if (pt == P_NACELLE && id != 1u) {
    // What is bolted on outside: dulled cadmium, castings, black non-skid,
    // and the screws, brushed over with the skin's paint.
    let g = nz(L * 31.0);
    let b = nz(L * 6.0);
    if (id == 3u) {
      f.metal = 0.80;
      f.rough = 0.44 + 0.22 * g.g;
      f.spec_k = 0.8;
      f.c = mix(f.c * (0.75 + 0.45 * b.r), vec3f(0.050, 0.044, 0.034), 0.45 * smoothstep(0.45, 0.80, b.g + 0.2 * (g.r - 0.5)));
    } else if (id == 12u) {
      let cr = min(max(abs(uv.x) - 0.15, abs(uv.y) - 0.62), max(abs(uv.y) - 0.15, abs(uv.x) - 0.62));
      let bare = smoothstep(0.58, 0.72, nz(L * 17.0).r) * select(0.25, 0.8, livery_style() == 1u);
      f.c = mix(livery_uh1(L, px, P_NACELLE) * 1.1, vec3f(0.26, 0.26, 0.25), bare);
      f.c *= 1.0 - 0.65 * (1.0 - smoothstep(-0.05, 0.05, cr));
      f.metal = 0.8 * bare;
      f.rough = mix(0.62, 0.45, bare);
      f.spec_k = 0.7;
    } else {
      f.rough = 0.86;
      f.spec_k = 0.4;
      f.c = mix(f.c, vec3f(0.085, 0.074, 0.055), 0.06 + 0.10 * b.b);
    }
    return f;
  }
  if (cabin_box(L) > 0.5 && id != 1u && (id == 5u || id == 10u || id == 15u)) {
    // the cockpit's lustreless black and grey: scuffed to the primer and metal on its edges
    let g = nz(L * 43.0);
    let b = nz(L * 5.1);
    let near = 1.0 - smoothstep(0.0008, 0.004, px);
    f.c *= (0.82 + 0.28 * b.r) * (1.0 + (nz(L * 170.0).r - 0.5) * 0.4 * near);
    f.rough = clamp(0.62 + 0.2 * (g.g - 0.5), 0.45, 0.9);
    f.spec_k = 0.8;
    let rub = smoothstep(0.60, 0.80, b.g) * smoothstep(0.40, 0.7, g.r);
    f.c = mix(f.c, f.c * 1.7 + vec3f(0.010, 0.011, 0.008), rub * 0.6);
    f.rough = mix(f.rough, 0.38, rub * 0.5);
    if (pt == P_NONSLIP) {
      let bare = smoothstep(0.56, 0.74, nz(L * 3.3).r + 0.2 * (g.b - 0.5));
      f.c = mix(f.c, vec3f(0.24, 0.24, 0.23), bare * 0.55);
      f.c = mix(f.c, vec3f(0.13, 0.10, 0.07), smoothstep(0.5, 0.8, b.b) * 0.35);
    }
    let dust = smoothstep(0.55, 1.0, Nl.y) * (0.35 + 0.65 * b.b);
    f.c = mix(f.c, vec3f(0.15, 0.13, 0.10), dust * 0.16);
    return f;
  }
  if ((id == 2u || id == 3u) && cabin_box(L) > 0.5) {
    // The cabin's tubing and hardware: anodised or plated, handled dull, no mirror.
    let g = nz(L * 23.0);
    f.metal = 0.65;
    f.rough = 0.46 + 0.16 * g.g;
    f.c *= 0.62 + 0.25 * g.r;
    f.spec_k = 0.8;
    return f;
  }
  if (id == 3u && pt == 0u && d > 5.5) {
    // the tailpipe: stainless blued and browned by the heat, sooted toward its lip
    let g = nz(L * vec3f(9.0, 9.0, 3.0));
    f.metal = 0.75;
    f.rough = 0.42 + 0.2 * g.g;
    f.c = mix(vec3f(0.24, 0.185, 0.14), vec3f(0.13, 0.12, 0.13), smoothstep(0.35, 0.7, g.r)) * mix(1.0, 0.35, smoothstep(5.95, 6.12, d));
    return f;
  }
  if (id != 1u) {
    if (id == 15u && pt == 0u && h < 0.60 && abs(L.x) > 0.3) {
      // the skids: paint scraped off along the bottoms and where boots climb
      let g = nz(L * vec3f(19.0, 19.0, 5.0));
      let low = smoothstep(0.034, 0.008, h) * smoothstep(0.30, 0.60, g.r + 0.15);
      let boots = smoothstep(0.55, 0.75, g.g) * smoothstep(0.5, 1.0, Nl.y) * 0.15;
      let bare = max(low, boots) * (1.0 - 0.75 * smoothstep(0.002, 0.008, px));
      f.c = mix(f.c * (0.8 + 0.5 * g.g), vec3f(0.40, 0.40, 0.41), bare);
      f.metal = 0.9 * bare;
      f.rough = mix(0.62, 0.38, bare);
      f.c = mix(f.c, vec3f(0.12, 0.095, 0.065), 0.45 * smoothstep(0.45, 0.8, g.b) * smoothstep(0.35, 0.0, h));
    }
    return f;
  }
  // The skin's paint. Olive drab: lustreless, chalked by the sun on what faces
  // up, patched with fresher paint, worn through where hands and boots go.
  // The other schemes: a solid gloss enamel (its lacquer is lit as `coat`).
  let matt = livery_style() == 1u;
  let ns = nz(L * 1.3);
  let n2 = nz(L * 4.1);
  let fine = nz(L * 33.0);
  f.metal = 0.0;
  if (matt) {
    f.rough = 0.72 + 0.12 * (ns.g - 0.5);
    f.spec_k = 0.55;
    let sun = smoothstep(0.1, 1.0, Nl.y);
    f.c = mix(f.c, f.c * vec3f(1.55, 1.42, 1.45) + vec3f(0.006), sun * (0.35 + 0.5 * ns.r));
    f.c *= 0.82 + 0.36 * ns.b;
    // touched-up patches, square-edged
    let cell = floor(vec2f(d * 2.1 + 0.3, h * 2.7));
    let k = hash1(cell.x * 7.3 + cell.y * 31.7 + sign(L.x) * 3.1);
    if (k > 0.86) { f.c *= vec3f(0.80, 0.86, 0.74); f.rough -= 0.08; }
    // chips to the primer and metal along the sills, the steps and the roof
    let busy = max(smoothstep(0.14, 0.02, abs(h - 0.85)) * step(abs(d - 2.7), 1.9), max(smoothstep(0.10, 0.02, abs(d - 4.64)) * step(abs(h - 1.4), 0.55), smoothstep(2.28, 2.33, h) * step(1.7, d) * step(d, 2.95) * 0.5));
    // (from farther off the specks merge into a faint lightening)
    let seen = (1.0 - smoothstep(0.0012, 0.0050, px)) * select(0.0, 1.0, pt <= P_FUSE);
    let chip = smoothstep(0.80, 0.86, fine.r * 0.55 + n2.g * 0.45 + busy * 0.13) * seen;
    f.c = mix(f.c, vec3f(0.20, 0.21, 0.13), smoothstep(0.75, 0.81, fine.r * 0.55 + n2.g * 0.45 + busy * 0.12) * 0.5 * busy * seen);
    f.c = mix(f.c, vec3f(0.42, 0.42, 0.43), chip * busy);
    f.metal = 0.8 * chip * busy;
    f.rough = mix(f.rough, 0.42, chip * busy);
  } else {
    f.rough = 0.36 + 0.06 * ns.g;
    f.spec_k = 1.0;
    f.c *= 0.975 + 0.05 * ns.r;
    let run = nz(vec3f(L.x * 7.0, h * 11.0, d * 0.8));
    f.c = mix(f.c, f.c * vec3f(0.45, 0.42, 0.36), sat(0.22 * sat(-Nl.y) * (0.4 + run.r)));
  }
  // the laps and the rivets: dirt held along them, the heads catching the light
  let aa = px * 0.75;
  let s = seams_uh1(pt, L, Nl);
  let near = 1.0 - smoothstep(0.0012, 0.0055, px);
  let seam = smoothstep(0.0012 + aa, 0.0012 - aa, s.x) * min(1.0, 0.0026 / max(px, 1e-5));
  let dirt = nz(vec3f(L.x * 9.0, h * 9.0, d * 2.0)).r;
  f.c *= 1.0 - 0.22 * line(s.x, 0.011) * (0.3 + 0.7 * dirt);
  f.c = mix(f.c, f.c * 0.18, seam * 0.8);
  let ring = smoothstep(0.0, 0.15, s.y) * (1.0 - smoothstep(0.25, 0.55, s.y));
  f.c *= 1.0 - 0.40 * ring * near;
  f.c *= 1.0 + 0.35 * smoothstep(0.55, 0.95, s.y) * near;
  // (from farther off a row reads as a faint line)
  f.c *= 1.0 - 0.10 * smoothstep(0.0, 0.1, s.y) * (1.0 - near);
  f.spec_k *= 1.0 - 0.7 * seam;
  let dg = door_uh1(L);
  let gap = smoothstep(0.0040 + aa, 0.0040 - aa, dg) * min(1.0, 0.0080 / max(px, 1e-5));
  f.c *= 1.0 - 0.28 * line(dg, 0.018) * (0.3 + 0.7 * dirt);
  f.c = mix(f.c, vec3f(0.005), gap);
  f.rough = mix(f.rough, 0.9, gap);
  f.spec_k *= 1.0 - 0.9 * gap;
  // the quarter-turns: worn steel
  let head = smoothstep(0.25, 0.45, rel.z) * (1.0 - smoothstep(0.003, 0.010, px));
  f.c = mix(f.c, vec3f(0.32, 0.32, 0.32), head * 0.8);
  f.metal = mix(f.metal, 0.8, head * 0.8);
  f.rough = mix(f.rough, 0.42, head);
  return f;
}
