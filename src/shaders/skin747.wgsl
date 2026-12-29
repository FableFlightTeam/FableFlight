// The 747-400's finish close to: skin joints, doors' contrasting bands, the
// cabin windows with their shades, bare metal (inlet lips, core cowls,
// leading edges), spoiler and flap gaps, tank panels, cowl markings.
// Appended to plane.wgsl after deck747.wgsl (render.rs), called from its
// `skin747` and `relief747`. Compiled only into the shader specialised to the
// 747 (they test the compile-time `KIND == 1u`), so it does not grow the
// generic one. Laid out from the photographs listed in b747/mod.rs and:
//   https://commons.wikimedia.org/wiki/File:KLM_Boeing_747-400_PH-BFI_nose_section_(10205055606).jpg
//   https://commons.wikimedia.org/wiki/File:G-CIVH_(7050404233)_(5).jpg
//   https://commons.wikimedia.org/wiki/File:Massive_747-400_wing_with_flaps_deployed_(7747239584)_(2).jpg
//   https://commons.wikimedia.org/wiki/File:Airindia_nose_b747-400_vt-aic_arp.jpg (PW4056 cowls)
// Panel pitches between the documented joints are estimates.

// The spoiler panels: (inboard end, outboard end, chord fraction of their
// trailing edge); matches b747::wings.
const SPOIL747 = array<vec3f, 6>(vec3f(4.2, 7.4, 0.70), vec3f(7.4, 10.6, 0.70), vec3f(13.6, 16.1, 0.73), vec3f(16.1, 18.6, 0.73), vec3f(18.6, 21.1, 0.73), vec3f(21.1, 23.6, 0.73));

// The passenger doors and the upper deck's (negative inside).
fn pax_door747(L: vec3f) -> f32 {
  let d = L.z + 31.6;
  var best = sd_rbox(vec2f(d - 15.2, L.y - 3.50), vec2f(0.56, 0.95), 0.14);
  for (var i = 0; i < 5; i++) {
    best = min(best, sd_rbox(vec2f(d - DOORS747[i], L.y - 0.92), vec2f(0.595, 0.965), 0.16));
  }
  return best;
}
// Height of the wing-to-body fairing's upper edge at station d (see FAIR747).
fn fair_top747(d: f32) -> f32 {
  if (d < 18.2) { return mix(-2.15, -0.95, sat((d - 16.9) / 1.3)); }
  if (d < 20.7) { return mix(-0.95, 0.25, (d - 18.2) / 2.5); }
  if (d < 26.5) { return mix(0.27, -0.05, (d - 20.7) / 5.8); }
  if (d < 36.0) { return mix(-0.05, -1.3, (d - 26.5) / 9.5); }
  return mix(-1.3, -2.9, (d - 36.0) / 3.8);
}
// The engine's bare parts, from `eng747`: the inlet lip and the core cowl.
fn lip747(e: vec4f) -> bool { return e.z < 0.235 || (length(e.xy) < 1.15 && e.z < 0.42); }
fn core747(e: vec4f) -> bool { return length(e.xy) < 0.95 && e.z > 1.4 && !(e.y > 0.5 && abs(e.x) < 0.27 && e.z > 4.9); }

// Skin that is never quite flat: pillowed between frames and stringers by
// cabin pressure and riveting, a millimetre or less, seen only where it
// bends a reflection. Height (m).
fn oilcan747(a: f32, b: f32, pa: f32, pb: f32, amp: f32, px: f32) -> f32 {
  let fade = 1.0 - smoothstep(0.03, 0.12, px);
  if (fade <= 0.0) { return 0.0; }
  let k = nz(vec3f(a * 0.19, b * 0.27, 0.37)).r;
  return amp * fade * (0.35 + 1.1 * k) * (0.5 - 0.5 * cos(6.2831853 * a / pa)) * (0.5 - 0.5 * cos(6.2831853 * b / pb));
}

fn detail747(f0: Fin, pt: u32, L: vec3f, uv: vec2f, wear: f32, px: f32) -> Fin {
  var f = f0;
  let d = L.z + 31.6;
  let ax = abs(L.x);
  let side = sign(L.x);
  if (pt == P_FUSE) {
    let s = abs(uv.y);
    if (d > 2.25) {
      // Butt joints and the panels between them, the lap joints: fine shadow
      // lines that thin out with distance.
      let bj = (fract((d - 1.6) / 6.096 + 0.5) - 0.5) * 6.096;
      let bk = (fract((d - 1.6) / 2.032 + 0.5) - 0.5) * 2.032;
      var j = max(0.38 * aline(bj, 0.006, px), 0.22 * aline(bk, 0.004, px));
      for (var i = 0; i < 4; i++) { j = max(j, 0.26 * aline(s - LAPS747[i], 0.005, px)); }
      f.c *= 1.0 - j;
    }
    if (ax > 1.3 && L.y > -0.2) {
      let pd = pax_door747(L);
      if (pd < 0.12 + px) {
        // The band round each door in a contrasting colour (as the rules
        // require), the sill's bare scuff plate.
        let on_white = step(0.22, luma(f.c));
        let band = afill(abs(pd - 0.034) - 0.024, px);
        f.c = mix(f.c, mix(vec3f(0.74), vec3f(0.27, 0.28, 0.30), on_white), band * 0.9);
        f.rough = mix(f.rough, 0.3, band);
      }
      for (var i = 0; i < 5; i++) {
        let q = vec2f(d - DOORS747[i], L.y - 0.92);
        if (abs(q.x) < 0.8 && abs(q.y) < 1.3) {
          let sill = afill(sd_rbox(q + vec2f(0.0, 1.075), vec2f(0.52, 0.035), 0.01), px);
          f.c = mix(f.c, vec3f(0.42, 0.42, 0.43), sill);
          f.metal = mix(f.metal, 0.9, sill);
          f.rough = mix(f.rough, 0.38, sill);
          // The rain gutter over it.
          f.c *= 1.0 - 0.35 * aline(q.y - 1.10, 0.008, px) * step(abs(q.x), 0.70);
        }
      }
      let ws = cabin_win_sd747(L);
      if (ws < 0.03 + px) {
        // Each window: a grey reveal behind the outer pane, the shade drawn
        // down as far as its passenger left it, the dim cabin below.
        let upper = step(2.5, L.y);
        let iw = floor((d - select(2.4, 9.6, upper > 0.5)) / 0.508);
        let h = hash2(vec2f(iw + side * 131.0, upper * 17.0 + 3.0));
        let h2 = hash2(vec2f(iw * 0.37 + side * 7.0, upper * 5.0 + 11.0));
        let v = L.y - select(0.69, 3.42, upper > 0.5);
        let drop = select(select(0.30, mix(0.17, -0.10, h2), h > 0.50), -0.30, h > 0.86);
        let shade = afill(drop - v, px) * step(abs(v), 0.25);
        let pane = afill(ws + 0.012, px);
        let reveal = 1.0 - afill(ws + 0.034, px);
        var glass = mix(vec3f(0.028, 0.029, 0.031), vec3f(0.060, 0.056, 0.050), smoothstep(0.05, -0.17, v) * (0.4 + 0.8 * h2));
        glass = mix(glass, vec3f(0.235, 0.225, 0.205) * (0.85 + 0.25 * h2), shade);
        glass = mix(glass, vec3f(0.105, 0.105, 0.102), reveal * 0.75);
        f.c = mix(f.c, glass, pane);
        f.rough = mix(f.rough, 0.05, pane);
        let frame = afill(abs(ws + 0.002) - 0.010, px);
        f.c = mix(f.c, vec3f(0.33, 0.335, 0.34), frame * 0.8);
        f.metal = mix(f.metal, 0.35, frame * 0.8);
        f.rough = mix(f.rough, 0.35, frame * 0.8);
      }
    }
    // The wing-to-body fairing's own panels, held by rows of screws.
    if (d > 17.0 && d < 39.6 && L.y < fair_top747(d) - 0.05 && ax > 0.4) {
      let vj = (fract((d - 17.6) / 1.27 + 0.5) - 0.5) * 1.27;
      let hj = min(abs(L.y + 1.30), select(abs(ax - 1.65), 9.0, L.y > -2.9));
      var j = 0.30 * max(aline(vj, 0.005, px), aline(hj, 0.005, px));
      let dots = max(rivets(L.y, abs(vj) - 0.035, 0.09, 0.009), rivets(d, hj - 0.035, 0.09, 0.009));
      j = max(j, 0.45 * step(0.05, dots) * (1.0 - smoothstep(0.004, 0.012, px)));
      f.c *= 1.0 - j;
    }
    // The stabiliser's seal plate, its paint rubbed by the trimming tailplane.
    if (d > 56.5 && d < 63.0 && ax > 0.7) {
      let sp = sd_rbox(vec2f(d - 59.7, L.y - 2.45), vec2f(2.5, 0.95), 0.35);
      f.c *= 1.0 - 0.30 * aline(sp, 0.005, px);
      let rub = nz(vec3f(length(vec2f(d - 65.5, L.y - 2.4)) * 5.0, 0.3, side)).r;
      f.c *= 1.0 - 0.12 * afill(sp, 0.2) * smoothstep(0.35, 0.75, rub);
    }
  }
  if (pt == P_WING && L.z < 22.0 && uv.x != 0.0) {
    let s = abs(uv.x);
    let c = chord747(s);
    let av = abs(uv.y);
    let xc = av / c;
    if (uv.y > 0.0) {
      var g = 0.0;
      for (var i = 0; i < 6; i++) {
        let p = SPOIL747[i];
        if (s > p.x - 0.1 && s < p.y + 0.1) { g = max(g, aline(sd_box2(vec2f(s, av), vec4f(p.x, p.y, 0.585 * c, p.z * c)), 0.010, px)); }
      }
      f.c = mix(f.c, vec3f(0.02), g * 0.75);
    } else {
      // The tanks' oval access panels under the wing box, two rows between
      // the spars, one outboard; the Krueger flaps' edges ahead of them.
      if (s > 4.2 && s < 28.5 && xc > 0.14 && xc < 0.58) {
        let k = (fract(s / 0.66) - 0.5) * 0.66;
        let row = min(abs(xc - 0.27), select(abs(xc - 0.46), 9.0, s > 21.0)) * c;
        let ov = (length(vec2f(k / 0.17, row / 0.24)) - 1.0) * 0.19;
        f.c *= 1.0 - 0.34 * aline(ov, 0.005, px);
        f.c *= 1.0 + 0.05 * afill(ov, px) * (hash1(floor(s / 0.66) + side * 40.0) - 0.5);
      }
      if (s > 4.0 && s < 30.6 && abs(s - 11.6) > 0.7 && abs(s - 21.0) > 0.6) {
        var kr = aline(av - 0.115 * c, 0.007, px);
        let ks = select(select((fract((s - 21.6) / 1.8 + 0.5) - 0.5) * 1.8, (fract((s - 12.4) / 2.0 + 0.5) - 0.5) * 2.0, s < 21.0), (fract((s - 4.0) / 2.3 + 0.5) - 0.5) * 2.3, s < 11.6);
        if (xc < 0.115) { kr = max(kr, aline(ks, 0.007, px)); }
        f.c *= 1.0 - 0.5 * kr;
      }
    }
    // Skin joints at the production breaks, and along the planks.
    let br = min(min(abs(s - 13.38), abs(s - 24.02)), min(abs(s - 18.5), abs(s - 29.6)));
    let pl = (fract(av / 1.24 + 0.5) - 0.5) * 1.24;
    let box = step(0.15, xc) * step(xc, 0.58);
    f.c *= 1.0 - max(0.30 * aline(br, 0.005, px), 0.16 * aline(pl, 0.003, px) * box);
    // The front spar line, where the leading edge's panels are screwed on.
    f.c *= 1.0 - 0.25 * aline(xc * c - 0.13 * c, 0.005, px);
    if (xc < 0.13 && uv.y > 0.0) { f.c *= 1.0 - 0.22 * aline((fract(s / 1.6 + 0.5) - 0.5) * 1.6, 0.004, px); }
  }
  // The fin's polished leading edge.
  if (pt == P_TAIL && ax < 0.9 && d > 54.7 && L.y > 5.0) {
    let bare = smoothstep(0.90, 0.93, wear);
    f.c = mix(f.c, vec3f(0.62, 0.63, 0.65), bare);
    f.metal = mix(f.metal, 1.0, bare);
    f.rough = mix(f.rough, 0.30, bare);
    let rb = (fract((L.y - 4.2) / 1.45 + 0.5) - 0.5) * 1.45;
    f.c *= 1.0 - 0.18 * aline(rb, 0.004, px);
  }
  if (pt == P_NACELLE) {
    let e = eng747(L);
    let r = length(e.xy);
    let n = nz(vec3f(L.x * 4.0, L.y * 4.0, L.z * 0.35));
    if (lip747(e)) {
      // Satin aluminium, dulled in streaks by the rain and grit it swallows.
      f.c = vec3f(0.70, 0.71, 0.73) * (0.92 + 0.12 * n.r);
      f.metal = 1.0;
      f.rough = 0.27 + 0.10 * n.g;
      f.c *= 1.0 - 0.4 * aline(e.z - 0.23, 0.004, px);
    } else if (core747(e)) {
      // The core cowl's bare sheet, browned and blued by heat toward the nozzle.
      let hot = smoothstep(3.6, 5.6, e.z + 0.5 * (n.b - 0.5));
      f.c = mix(vec3f(0.47, 0.465, 0.455), vec3f(0.30, 0.255, 0.215), hot);
      f.c = mix(f.c, vec3f(0.27, 0.28, 0.36), 0.45 * smoothstep(0.12, 0.0, abs(hot - 0.42)));
      f.c *= 0.86 + 0.26 * n.r;
      f.metal = 1.0;
      f.rough = 0.33 + 0.14 * n.g;
      var j = max(max(aline(e.z - 3.72, 0.006, px), aline(e.z - 4.75, 0.008, px)), aline(e.z - 5.62, 0.005, px));
      let a = atan2(e.x, e.y) * r;
      let lat = (fract(a / 0.62 + 0.5) - 0.5) * 0.62;
      j = max(j, 0.6 * aline(lat, 0.004, px) * step(e.z, 4.75));
      f.c *= 1.0 - 0.55 * j;
    } else if (r < 1.31 && e.z < 3.0) {
      // The fan cowls: joint lines, latches' access, the red line in the plane
      // of the fan (the containment warning), blocks of stencilling, an oil
      // filler door and a pressure relief door.
      let a = atan2(e.x, e.y);
      let on_dark = step(luma(f.c), 0.22);
      let ink = mix(vec3f(0.05), vec3f(0.72), on_dark);
      let j = max(aline(e.z - 0.95, 0.006, px), aline(e.z - 1.90, 0.007, px));
      f.c *= 1.0 - 0.45 * j;
      let lo = 3.14159 - abs(a);
      f.c *= 1.0 - 0.40 * aline(lo * r, 0.006, px) * step(0.95, e.z);
      f.c = mix(f.c, vec3f(0.50, 0.03, 0.02), 0.85 * aline(e.z - 1.06, 0.012, px) * step(0.5, abs(a)) * step(abs(a), 2.6));
      let q = vec2f((abs(a) - 1.45) * r, e.z - 1.45);
      let stripes = step(0.45, fract(q.x / 0.045));
      let txt = afill(max(abs(q.x) - 0.11, abs(q.y) - 0.13), px) * mix(stripes, 0.5, smoothstep(0.01, 0.03, px));
      f.c = mix(f.c, ink, 0.6 * txt);
      let q1 = vec2f((a - 2.15 * side) * r, e.z - 1.42);
      let q2 = vec2f((a + 1.95 * side) * r, e.z - 1.55);
      let dr = min(sd_rbox(q1, vec2f(0.17, 0.13), 0.03), sd_rbox(q2, vec2f(0.14, 0.20), 0.03));
      f.c *= 1.0 - 0.45 * aline(dr, 0.005, px);
    } else {
      // The pylon: access panels along its sides, soot where the core exhaust washes it.
      let zj = (fract((e.z - 0.4) / 1.15 + 0.5) - 0.5) * 1.15;
      let yj = e.y - 1.75;
      f.c *= 1.0 - 0.28 * max(aline(zj, 0.005, px), aline(yj, 0.005, px));
      f.c = mix(f.c, vec3f(0.07, 0.065, 0.06), 0.35 * smoothstep(4.8, 7.5, e.z) * smoothstep(1.7, 0.8, e.y) * (0.5 + 0.7 * n.r));
    }
  }
  if (pt == 0u && ax > 6.0) {
    // The flap track fairings: a joint every 1.2 m, oily behind.
    let j = (fract(uv.y / 1.2 + 0.5) - 0.5) * 1.2;
    let n = nz(vec3f(L.x * 3.0, L.y * 3.0, L.z * 0.25));
    f.c *= 1.0 - 0.28 * aline(j, 0.005, px);
    f.c *= 1.0 - 0.12 * smoothstep(0.35, 0.8, n.r);
  }
  return f;
}
