// The A320neo's finishes (aircraft/a320): its paint's panels, rivets and wear,
// and the leather, carpet, plastic, laminate and metal of its flight deck and
// cabin. Appended to plane.wgsl after deck350.wgsl; `relief` and `surface`
// call relief320 and mat320 for kind 13. All estimates from photographs; the
// wing's planform, the stations and the windows are a320/mod.rs's.

// Distances are metres. `d` runs aft from the radome's tip, `h` up from the ground.
const D320 = 16.393;
const H320 = 3.30;
const FRAME320 = 0.5335;   // the fuselage frames' pitch
const JOINTS320 = array<f32, 8>(4.75, 7.45, 11.2, 14.4, 18.7, 22.4, 26.2, 30.4);
const LAPS320 = array<f32, 3>(1.55, 3.55, 5.0);   // along the skin from the crown

struct Finish320 { c: vec3f, rough: f32, spec_k: f32, metal: f32 }

// 0 the body, 1 a wing, 2 a nacelle, 3 the tailplane, 4 the fin.
fn part320(L: vec3f, Nl: vec3f) -> u32 {
  let ax = abs(L.x);
  let d = L.z + D320;
  let h = L.y + H320;
  if (abs(ax - 5.75) < 1.45 && d > 10.9 && d < 16.2 && h < 3.12) { return 2u; }
  if (d > 29.0 && ax < 0.7 && h > 5.95 - 0.02 * (d - 29.0)) { return 4u; }
  if (d > 31.4 + 0.652 * ax && (ax > 1.42 || (ax > 0.95 && abs(h - 4.70 - 0.104 * ax) < 0.28 && abs(Nl.y) > 0.6))) { return 3u; }
  if (d > 11.5 && d < 24.0 && ax > 2.05 && (ax > 3.2 || h > 2.5)) { return 1u; }
  return 0u;
}
fn wing_le320(ax: f32) -> f32 { return 11.885 + 0.5155 * ax; }
fn wing_te320(ax: f32) -> f32 { return 18.87 + 0.31155 * max(ax - 6.42, 0.0); }
// Station on the skin round the fuselage from the crown (m).
fn girth320(L: vec3f) -> f32 { return atan2(abs(L.x), L.y + H320 - 3.85) * 2.02; }

// Nearest two cells of a jittered lattice: the distance, how much further the
// second is (0 on the border between two), and the cell's own number.
fn cells320(p: vec2f) -> vec3f {
  let c = floor(p);
  let f = p - c;
  var a = 8.0;
  var b = 8.0;
  var id = 0.0;
  for (var j = -1; j <= 1; j++) { for (var i = -1; i <= 1; i++) {
    let o = vec2f(f32(i), f32(j));
    let q = fract((c + o) / 289.0) * 289.0;
    let r = o + 0.15 + 0.7 * vec2f(hash2(q), hash2(q + 17.3)) - f;
    let e = dot(r, r);
    if (e < a) { b = a; a = e; id = hash2(q + 41.0); } else if (e < b) { b = e; }
  } }
  return vec3f(sqrt(a), sqrt(b) - sqrt(a), id);
}
// The surface laid flat, along the axis it faces most.
fn flat320(L: vec3f, N: vec3f) -> vec2f {
  let a = abs(N);
  if (a.y >= a.x && a.y >= a.z) { return L.xz; }
  if (a.x >= a.z) { return L.zy; }
  return L.xy;
}
fn cabin320(L: vec3f) -> bool { return abs(L.x) < A320_TUB.x && L.y > A320_TUB.y - 0.02 && L.z > A320_TUB.z && L.z < A320_TUB.w; }
// How far a detail `size` across still shows with pixels `px` wide.
fn seen320(px: f32, size: f32) -> f32 { return 1.0 - smoothstep(size * 0.25, size * 0.9, px); }
// Seat cushions' stitched seams: distance across from the nearest (m).
fn seam320(L: vec3f) -> f32 {
  let ax = abs(L.x);
  let k = clamp(round((ax - 0.60) / 0.47), 0.0, 2.0);
  return abs(abs(ax - 0.60 - k * 0.47) - 0.135);
}

fn skin_relief320(L: vec3f, Nl: vec3f, px: f32) -> vec3f {
  var h = 0.0;
  var dirt = 0.0;
  var rv = 0.0;
  let gw = max(0.0012, px * 0.8);
  let ga = 0.0005 * min(1.0, 0.0012 / gw);
  let rr = 0.0024;
  let rf = 1.0 - smoothstep(rr * 0.5, rr * 1.6, px);
  let d = L.z + D320;
  let ax = abs(L.x);
  switch part320(L, Nl) {
    case 0u: {
      if (d > 1.1 && d < 35.6) {
        let s = girth320(L);
        for (var i = 0; i < 8; i++) {
          let e = d - JOINTS320[i];
          h -= ga * line(e, gw);
          dirt += line(e, gw * 2.5);
          rv = max(rv, rivets(s, abs(abs(e) - 0.016), 0.026, rr) * rf);
        }
        for (var i = 0; i < 3; i++) {
          let e = s - LAPS320[i];
          if (d > 4.75 && d < 30.4) {
            h -= ga * line(e, gw);
            dirt += line(e, gw * 2.0);
            rv = max(rv, rivets(d, abs(abs(e) - 0.014), 0.026, rr) * rf);
          }
        }
        if (d > 4.75) {
          let fr = (fract(d / FRAME320) - 0.5) * FRAME320;
          rv = max(rv, rivets(s, fr, 0.032, rr) * rf * 0.6);
          let sr = (fract(s / 0.185) - 0.5) * 0.185;
          rv = max(rv, rivets(d, sr, 0.034, rr) * rf * 0.5);
          // The skin pulled in a little at its frames and stringers: it shows in what it mirrors.
          h += 0.00035 * cos(6.2831853 * d / FRAME320 + 3.14159) * cos(6.2831853 * s / 0.37) * seen320(px, 0.12);
        }
      }
    }
    case 1u: {
      let le = wing_le320(ax);
      let c = wing_te320(ax) - le;
      let f = (d - le) / c;
      if (ax < 16.3 && f > 0.0) {
        for (var i = 0; i < 3; i++) {
          let e = (f - select(select(0.66, 0.40, i == 1), 0.145, i == 0)) * c;
          if (i != 1) { h -= ga * line(e, gw); dirt += line(e, gw * 2.0); }
          rv = max(rv, rivets(ax, abs(abs(e) - 0.014), 0.028, rr) * rf);
        }
        let rib = (fract(ax / 0.64) - 0.5) * 0.64;
        rv = max(rv, rivets(d, rib, 0.030, rr) * rf * 0.6);
        let j = (fract(ax / 4.5 + 0.2) - 0.5) * 4.5;
        if (f > 0.145 && f < 0.66) { h -= ga * line(j, gw); dirt += line(j, gw * 2.0); }
        h += 0.00020 * cos(6.2831853 * ax / 0.64) * cos(6.2831853 * (d - le) / 0.30) * seen320(px, 0.12);
        // The tank's access panels, underneath: an oval between each pair of ribs.
        if (Nl.y < -0.5 && ax > 2.8 && f > 0.25 && f < 0.60) {
          let q = vec2f((fract(ax / 0.64 + 0.5) - 0.5) * 0.64, (f - 0.42) * c) / vec2f(0.15, 0.24);
          let e = (length(q) - 1.0) * 0.15;
          h -= ga * line(e, gw);
          dirt += line(e, gw * 2.5);
          rv = max(rv, rivets(atan2(q.x, q.y) * 0.20, abs(e + 0.02), 0.035, rr) * rf);
        }
      }
    }
    case 2u: {
      let lines = array<f32, 3>(11.62, 13.15, 14.62);
      for (var i = 0; i < 3; i++) {
        let e = d - lines[i];
        h -= ga * 1.4 * line(e, gw);
        dirt += line(e, gw * 2.5);
      }
      let q = vec2f(ax - 5.75, L.y + H320 - 1.815);
      if (d > 11.62 && q.y < 0.0) {
        h -= ga * 1.4 * line(q.x, gw);
        dirt += line(q.x, gw * 2.5);
        // the latches across it
        let k = (fract((d - 11.9) / 0.42) - 0.5) * 0.42;
        let b = max(abs(k) - 0.035, abs(q.x) - 0.07);
        dirt += line(b, gw * 1.5) * 0.8;
      }
      let g = atan2(q.x, q.y) * 1.25;
      rv = max(rv, rivets(g, abs(abs(d - 11.62) - 0.018), 0.045, rr) * rf);
      rv = max(rv, rivets(g, abs(abs(d - 13.15) - 0.018), 0.045, rr) * rf);
    }
    default: {
      // the tail surfaces: spars along, ribs across
      let fin = part320(L, Nl) == 4u;
      let t = select(ax, L.y + H320, fin);
      let le = select(31.52 + 0.652 * ax, 29.89 + 0.8545 * (L.y + H320 - 5.80), fin);
      let te = select(35.33 + 0.220 * ax, 35.38 + 0.2224 * (L.y + H320 - 5.80), fin);
      let e = d - le - 0.13 * (te - le);
      h -= ga * line(e, gw);
      dirt += line(e, gw * 2.0);
      rv = max(rv, rivets(t, abs(abs(e) - 0.014), 0.028, rr) * rf);
      let rib = (fract(t / 0.60) - 0.5) * 0.60;
      rv = max(rv, rivets(d, rib, 0.030, rr) * rf * 0.5);
    }
  }
  // Flush rivets: hardly any height, a ring of grime.
  h += rv * 0.00012;
  // The paint's orange peel.
  h += 0.000012 * nz(L * 45.0).g * seen320(px, 0.006);
  return vec3f(h, sat(dirt) * min(1.0, 0.0030 / gw), rv);
}

fn relief320(id: u32, pt: u32, uv: vec2f, L: vec3f, Nl: vec3f, px: f32) -> vec3f {
  if (pt == P_HORNET) { return skin_relief320(L, Nl, px); }
  let q = flat320(L, Nl);
  if (cabin320(L)) {
    if (id == M_FABRIC && pt == 0u && L.z < -11.99) {
      return vec3f(0.00006 * smoothstep(0.0, 0.35, cells320(q / 0.0011).y) * seen320(px, 0.0011), 0.0, 0.0);
    }
    if (id == M_FABRIC && pt == 0u) {
      // Leather: pebbled grain, soft creases, a stitched seam down the cushions.
      let g = cells320(q / 0.0021);
      var h = 0.00016 * smoothstep(0.0, 0.35, g.y) * seen320(px, 0.0021);
      h += 0.0011 * nz(L * 5.0).g * seen320(px, 0.03) + 0.0005 * nz(vec3f(L.x * 9.0, L.y * 26.0, L.z * 9.0)).b * seen320(px, 0.012);
      var dirt = (1.0 - smoothstep(0.0, 0.25, g.y)) * 0.5 * seen320(px, 0.0021);
      {
        let e = seam320(L);
        h -= 0.0016 * line(e, max(0.0022, px)) * min(1.0, 0.0022 / max(px, 1e-5));
        let run = L.y + L.z;
        let st = step(0.35, fract(run / 0.0055)) * line(abs(e - 0.0055), max(0.0009, px)) * seen320(px, 0.004);
        h += 0.0004 * st;
        dirt += line(e, max(0.0030, px)) * min(1.0, 0.003 / max(px, 1e-5));
      }
      return vec3f(h, sat(dirt), 0.0);
    }
    if (pt == P_CARPET) {
      let g = cells320(q / 0.0045);
      return vec3f(0.0016 * (1.0 - g.x) * seen320(px, 0.0045), smoothstep(0.35, 0.75, g.x) * seen320(px, 0.0045), 0.0);
    }
    if (id == M_PLASTIC && pt == 0u) {
      let g = cells320(q / 0.0011);
      return vec3f(0.00005 * smoothstep(0.0, 0.4, g.y) * seen320(px, 0.0011), 0.0, 0.0);
    }
    if (id == M_PLASTIC && pt == P_PANEL) {
      // Textured paint: fine, low bumps.
      return vec3f(0.00008 * nz(L * 140.0).r * seen320(px, 0.0010) + 0.00003 * nz(L * 31.0).g * seen320(px, 0.004), 0.0, 0.0);
    }
    if (id == M_SATIN && pt == 0u) {
      // Laminate: a fine linen embossing.
      let t = abs(fract(q / 0.0019) - 0.5) * 2.0;
      return vec3f(0.000045 * (t.x * t.x + t.y * t.y) * seen320(px, 0.0012) + 0.00025 * nz(L * 2.3).g, 0.0, 0.0);
    }
    if (id == M_ALU) {
      return vec3f(0.000012 * nz(vec3f(q.x * 6.0, q.y * 160.0, 0.5)).r * seen320(px, 0.001), 0.0, 0.0);
    }
  }
  return vec3f(-1.0, 0.0, 0.0);   // (the shared patterns)
}

// ---------------------------------------------------------------- the paint schemes
// a320::LIVERIES (all fictional; what each is: there). Only what the model
// paints white (the body, its doors) or navy (the fin, nacelles and
// sharklets) changes; the greys and the dark lines keep their colour.
// `base` is the model's own colour; style 0, the house scheme, leaves it.
fn livery320(L: vec3f, Nl: vec3f, base: vec3f, aa: f32) -> vec3f {
  let style = livery_style();
  let lum = luma(base);
  let white = lum > 0.7;
  if (style == 0u || !(white || lum < 0.06)) { return base; }
  let d = L.z + D320;
  let h = L.y + H320;
  let ax = abs(L.x);
  let pa = PT.a.rgb;
  let pb = PT.b.rgb;
  let pc = PT.c.rgb;
  let part = part320(L, Nl);
  let fin = !white && ax < 0.9;
  if (!white && ax > 12.0) { return pb; }   // the sharklets
  if (!white && !fin) {                     // the nacelles, their front ring in pc
    return mix(pc, select(pa, pb, style == 3u), smoothstep(-aa, aa, d - 11.95));
  }
  if (white && (part == 1u || part == 2u || part == 3u)) { return base; }
  // Along the side (reading nose-first on the left), and up the skin from the widest point.
  let sgn = sign(L.x);
  let v = (1.5708 - atan2(ax, h - 3.85)) * 2.02;
  var c = base;
  if (style == 1u) {
    // Orivante: the tail in pa, arcs of pb across it.
    let rr = length(vec2f(d - 17.0, h - 6.5));
    let arc = sat(smoothstep(aa, -aa, abs(rr - 16.6) - 0.32) + smoothstep(aa, -aa, abs(rr - 17.45) - 0.11));
    let wrap = select(smoothstep(-aa, aa, rr - 14.6) * step(24.0, d), 1.0, fin);
    c = mix(c, pa, wrap);
    c = mix(c, pb, arc * wrap);
    c = mix(c, pa, title_ink(vec2f((10.0 - d) * sgn, v), vec2f(0.0, 1.24), 0.72, 0.3, aa) * step(0.6, ax));
  } else if (style == 2u) {
    // Kestralis: a pa belly rising to fill the tail, a pb line along its edge; a chevron on the fin.
    if (fin) {
      let p = vec2f(d, h) - vec2f(32.95, 8.7);
      let s1 = min(seg_d(p, vec2f(0.0), vec2f(2.3, 1.25)), seg_d(p, vec2f(0.0), vec2f(2.3, -1.25)));
      let s2 = min(seg_d(p, vec2f(0.85, 0.0), vec2f(2.45, 0.85)), seg_d(p, vec2f(0.85, 0.0), vec2f(2.45, -0.85)));
      c = mix(mix(pa, pb, smoothstep(aa, -aa, s1 - 0.21)), WHITE_PAINT, smoothstep(aa, -aa, s2 - 0.085));
    } else {
      let f = max(4.5 - d, 0.0);
      let t = max(d - 23.5, 0.0);
      let ye = 3.50 - f * f * 0.03 + t * t * 0.030;
      let under = smoothstep(aa, -aa, h - ye);
      c = mix(c, pa, under);
      c = mix(c, pb, smoothstep(aa, -aa, abs(h - ye - 0.12) - 0.045) * (1.0 - under));
      c = mix(c, pa, title_ink(vec2f((10.0 - d) * sgn, v), vec2f(0.0, 1.24), 0.66, 0.3, aa) * step(0.6, ax));
    }
  } else if (style == 3u) {
    // Pikolo: the back half in pa, cut off aslant behind two pb stripes; a huge name; a crescent on the fin.
    let e = d + 0.9 * (h - 4.0);
    let back = select(smoothstep(-aa, aa, e - 22.3), 1.0, fin);
    c = mix(c, pa, back);
    if (!fin) {
      c = mix(c, pb, smoothstep(aa, -aa, abs(e - 21.75) - 0.30));
      c = mix(c, pb, smoothstep(aa, -aa, abs(e - 20.95) - 0.14));
      c = mix(c, pa, title_ink(vec2f((11.9 - d) * sgn, v), vec2f(0.0, 0.42), 1.75, 0.34, aa) * step(0.6, ax));
    } else {
      let q = vec2f(d, h) - vec2f(34.25, 8.9);
      c = mix(c, pb, smoothstep(aa, -aa, length(q) - 1.05) * smoothstep(-aa, aa, length(q - vec2f(0.30, 0.42)) - 0.90));
    }
  } else if (style == 4u) {
    // Tamarisso: a sun's rays from low behind the wing, up over the tail, in pa, pb and pc.
    let q = vec2f(d - 24.0, h - 0.6);
    let an = atan2(q.y, q.x);
    let w = 0.20;
    let k = an / w + 0.35;
    let cell = i32(min(floor(k), 5.0) + 3.0) % 3;
    let ray = select(select(pc, pb, cell == 1), pa, cell == 0);
    let nxt = select(select(pa, pc, cell == 1), pb, cell == 0);
    let edge = (1.0 - fract(k)) * w * length(q);
    let on = select(step(24.0, d) * smoothstep(-aa, aa, length(q) - 4.6) * smoothstep(aa, -aa, (an - 1.13) * length(q)), 1.0, fin);
    c = mix(c, mix(ray, nxt, smoothstep(aa, -aa, edge)), on);
    c = mix(c, pa, title_ink(vec2f((10.2 - d) * sgn, v), vec2f(0.0, 1.24), 0.70, 0.3, aa) * step(0.6, ax));
  } else {
    // Nerevia: pa all over, a pb line under the windows; a pb fin with three pa waves.
    if (fin) {
      c = pb;
      let y = h - 8.5 - 0.16 * sin(d * 2.6) + 0.18 * (d - 34.0);
      for (var i = 0; i < 3; i++) {
        c = mix(c, pa, smoothstep(aa, -aa, abs(y - (f32(i) - 1.0) * 0.72) - 0.17));
      }
    } else {
      c = pa;
      c = mix(c, pb, smoothstep(aa, -aa, abs(h - 3.78 - 0.02 * max(d - 24.0, 0.0) * max(d - 24.0, 0.0)) - 0.05) * step(3.0, d));
      c = mix(c, pb, title_ink(vec2f((10.0 - d) * sgn, v), vec2f(0.0, 1.24), 0.72, 0.3, aa) * step(0.6, ax));
    }
  }
  return c;
}

fn mat320(f0: Finish320, col: vec3f, id: u32, pt: u32, L: vec3f, Nl: vec3f, rel: vec3f, px: f32) -> Finish320 {
  var f = f0;
  let q = flat320(L, Nl);
  let d = L.z + D320;
  let ax = abs(L.x);
  let big = nz(L * 0.7);
  if (pt == P_HORNET) {
    let part = part320(L, Nl);
    // (the scheme in place of the model's colour, shaded as that was)
    f.c = livery320(L, Nl, col, max(px, 0.002)) * (luma(f.c) / max(luma(col), 1e-4));
    let down = sat(-Nl.y * 1.4 - 0.1);
    let streak = nz(vec3f(L.x * 2.6, L.y * 2.6, L.z * 0.13));
    // Each panel's paint aged a little differently.
    if (part == 0u) {
      var bay = 0.0;
      for (var i = 0; i < 8; i++) { bay += step(JOINTS320[i], d); }
      let s = girth320(L);
      let lap = step(LAPS320[0], s) + step(LAPS320[1], s) + step(LAPS320[2], s);
      f.c *= 0.965 + 0.07 * hash2(vec2f(bay + sign(L.x) * 9.0, lap));
    } else if (part == 1u) {
      f.c *= 0.94 + 0.10 * hash2(vec2f(floor(ax / 4.5 + 0.2), floor((d - wing_le320(ax)) / 1.6) + step(0.0, Nl.y) * 7.0));
    }
    var grime = 0.22 * big.g * (0.35 + down) + 0.10 * smoothstep(0.5, 0.75, streak.g);
    if (part == 0u) {
      // The belly: dust and fluids streaked aft, most behind the gear bays.
      let aft = smoothstep(17.6, 19.0, d) * smoothstep(33.0, 21.0, d);
      grime += down * (0.17 + 0.45 * aft) * smoothstep(0.25, 0.75, streak.r);
      // rain streaks down from the windows
      if (abs(Nl.y) < 0.6 && d > 5.5 && d < 29.5 && L.y < 1.0) {
        let w = nz(vec3f(L.z * 5.0, L.y * 0.35, sign(L.x) * 0.3)).r;
        grime += 0.26 * smoothstep(0.5, 0.75, w) * smoothstep(1.0, 0.8, L.y) * smoothstep(-0.9, 0.6, L.y);
      }
      // The tail cone, sooted by the APU.
      grime += 0.35 * smoothstep(35.3, 37.3, d) * (0.5 + 0.5 * big.r);
    }
    if (part == 1u) {
      let le = wing_le320(ax);
      let u = sat((d - le) / max(wing_te320(ax) - le, 0.1));
      let chordwise = nz(vec3f(L.x * 4.0, 0.2, L.z * 0.22)).r;
      grime += (0.10 + 0.32 * u + 0.18 * down) * smoothstep(0.3, 0.8, chordwise);
      // Behind the engines.
      if (Nl.y < 0.0) { grime += 0.22 * exp(-pow((ax - 5.75) / 0.7, 2.0)) * smoothstep(0.1, 0.6, u); }
      // The leading edge's paint worn by rain and grit, and insects.
      let edge = smoothstep(0.05, 0.0, u);
      let worn = edge * smoothstep(0.52, 0.8, nz(L * 6.0).b);
      f.c = mix(f.c, vec3f(0.50, 0.51, 0.53), worn * 0.55);
      f.rough = mix(f.rough, 0.42, worn);
      // The walkway's outline on the top.
      if (Nl.y > 0.5 && ax > 2.3 && ax < 5.2 && u > 0.18 && u < 0.64) {
        let b = min(min(ax - 2.3, 5.2 - ax), min(u - 0.18, 0.64 - u) * (wing_te320(ax) - le));
        f.c = mix(f.c, vec3f(0.03), smoothstep(0.05 + px, 0.05 - px, b));
      }
    }
    if (part == 2u) {
      let g = nz(vec3f(L.x * 3.0, L.y * 3.0, L.z * 0.25));
      grime += (0.10 + 0.34 * sat(-Nl.y) + 0.22 * smoothstep(13.0, 15.5, d)) * smoothstep(0.3, 0.8, g.r);
    }
    // Insects on what faces forward.
    let bug = smoothstep(0.84, 0.88, nz(L * 10.0).a) * smoothstep(0.55, 0.95, -Nl.z) * seen320(px, 0.012);
    f.c = mix(f.c, vec3f(0.11, 0.085, 0.04), bug * 0.6);
    grime = sat(grime);
    f.c = mix(f.c, f.c * vec3f(0.60, 0.565, 0.51), grime);
    f.rough += 0.28 * grime + 0.04 * big.b;
    f.c *= 1.0 - 0.55 * rel.y - 0.22 * rel.z * seen320(px, 0.003);
    return f;
  }
  if (cabin320(L)) {
    if (id == M_FABRIC && pt == 0u && L.z < -11.99) {
      // The glareshield's matte, fine-grained cover, a little dusty on top.
      f.c = mix(f.c * (0.92 + 0.14 * nz(L * 60.0).r), vec3f(0.06, 0.058, 0.054), 0.10 * sat(Nl.y) * smoothstep(0.4, 0.8, nz(L * 5.0).r));
      f.rough = 0.9;
      f.spec_k = 0.25;
      return f;
    }
    if (id == M_FABRIC && pt == 0u) {
      // Leather: a low sheen, rubbed shinier and a little lighter where it is sat on.
      let rub = smoothstep(0.35, 0.7, nz(L * 0.9).r);
      f.rough = 0.50 + 0.10 * nz(L * 17.0).r - 0.10 * rub;
      f.spec_k = 0.75;
      f.c *= (0.90 + 0.16 * rub) * (1.0 - 0.50 * rel.y) * (0.92 + 0.15 * nz(L * 41.0).r);
      return f;
    }
    if (pt == P_CARPET) {
      // Loop pile, each tuft its own tone, flecked; trodden grey down the aisle.
      let g = cells320(q / 0.0045);
      let k = seen320(px, 0.0045);
      let fleck = step(0.86, g.z);
      f.c *= mix(1.0, (0.62 + 0.75 * g.z) * (1.0 - 0.45 * rel.y), k);
      f.c = mix(f.c, f.c * 1.8 + vec3f(0.008), fleck * 0.5 * k);
      let soil = smoothstep(0.35, 0.05, ax) * (0.5 + 0.5 * nz(L * 1.6).g);
      f.c = mix(f.c, vec3f(0.075, 0.072, 0.068), soil * 0.35);
      f.rough = 0.97;
      f.spec_k = 0.1;
      return f;
    }
    if (id == M_PLASTIC && pt == 0u) {
      // Moulded plastic: hand grease here, a dull scuff there.
      let touch = smoothstep(0.55, 0.8, nz(L * 4.7).g);
      f.rough = 0.48 + 0.12 * nz(L * 23.0).r - 0.12 * touch;
      let sc = smoothstep(0.83, 0.92, nz(vec3f(q.x * 21.0, q.y * 4.0, 0.4)).r) * smoothstep(0.5, 0.75, nz(L * 5.0).b);
      let g = cells320(q / 0.0016);
      let fl = (0.94 + 0.12 * g.z) * mix(1.0, 0.95, smoothstep(0.35, 0.0, g.y));
      f.c *= mix(1.0, fl, seen320(px, 0.0016)) * (0.92 + 0.14 * nz(L * 2.1).r) * mix(1.0, 0.90, touch);
      f.c = mix(f.c, f.c * 1.5 + vec3f(0.01), sc * 0.5);
      return f;
    }
    if (id == M_PLASTIC && pt == P_PANEL) {
      // Painted panels: satin, dusty on what faces up, rubbed and scratched by hands.
      f.rough = 0.50 + 0.12 * nz(L * 19.0).g;
      f.c *= (0.84 + 0.28 * nz(L * 43.0).r) * (0.90 + 0.18 * nz(L * 5.3).g);
      let dust = smoothstep(0.45, 0.8, nz(L * 11.0).g) * sat(Nl.y * 1.6 - 0.3);
      f.c = mix(f.c, vec3f(0.20, 0.195, 0.18), dust * 0.14);
      let sc = smoothstep(0.86, 0.93, nz(vec3f(q.x * 26.0, q.y * 5.0, 0.7)).r) * smoothstep(0.55, 0.8, nz(L * 4.0).b);
      f.c = mix(f.c, f.c * 1.7 + vec3f(0.02), sc * 0.4);
      f.rough = mix(f.rough, 0.36, sc);
      f.c = mix(f.c, f.c * 0.72, smoothstep(0.62, 0.85, nz(L * 7.0).g) * 0.35);
      return f;
    }
    if (id == M_SATIN && pt == 0u) {
      // The lining's laminate: off-white, scuffed and soiled low down, hand marks.
      let low = smoothstep(0.65, 0.0, L.y - A320_TUB.y);
      let m = smoothstep(0.5, 0.82, nz(L * 2.9).g);
      f.c *= (0.94 + 0.12 * nz(L * 0.9).r) * mix(1.0, 0.94 + 0.12 * nz(L * 55.0).r, seen320(px, 0.006));
      f.c *= 1.0 - 0.06 * (1.0 - smoothstep(0.15, 0.5, abs(fract(q.y / 0.0019) - 0.5) * 2.0)) * seen320(px, 0.0012);
      f.c = mix(f.c, f.c * vec3f(0.74, 0.71, 0.66), sat(0.22 * m + 0.45 * low * smoothstep(0.3, 0.8, nz(L * 6.0).r)));
      let sc = smoothstep(0.84, 0.92, nz(vec3f(L.x * 6.0, L.y * 19.0, L.z * 3.0)).r) * low;
      f.c = mix(f.c, vec3f(0.12), sc * 0.35);
      f.rough = 0.42 + 0.14 * nz(L * 12.0).g + 0.12 * m;
      f.spec_k = 0.7;
      return f;
    }
    if (id == M_ALU) {
      // Brushed stainless: streaks one way, finger marks.
      let br = nz(vec3f(q.x * 3.0, q.y * 110.0, 0.5)).r;
      f.rough = 0.26 + 0.12 * br + 0.14 * smoothstep(0.5, 0.8, nz(L * 4.0).g);
      f.c *= 0.88 + 0.16 * br * seen320(px, 0.004) + 0.04;
      return f;
    }
    return f;
  }
  if (id == M_RUBBER) {
    // Tyres: near-black, the tread greyed by rubber and brake dust.
    let tread = smoothstep(0.75, 0.35, abs(Nl.x));
    f.c = mix(vec3f(0.020, 0.020, 0.021), vec3f(0.052, 0.050, 0.048), sat(0.45 * smoothstep(0.3, 0.8, nz(L * 2.1).g) + 0.5 * tread)) * (0.85 + 0.3 * nz(L * 37.0).r);
    f.rough = mix(0.64, 0.86, tread);
  } else if (id == M_ALU) {
    // Wheels and cold-section metal under brake dust; the intake lips, polished, finely scratched.
    let wheel = step(L.y + H320, 1.2);
    let dust = wheel * (0.25 + 0.45 * smoothstep(0.35, 0.8, nz(L * 4.0).g));
    f.c = mix(f.c, vec3f(0.07, 0.062, 0.055), dust);
    f.rough = mix(f.rough, 0.62, dust);
    f.c *= 0.93 + 0.10 * nz(vec3f(L.x * 2.0, L.y * 2.0, L.z * 26.0)).r;
  } else if (id == M_PAINT && L.y + H320 < 3.2) {
    // The legs' paint: grease and dust, run down from the joints.
    let run = nz(vec3f(L.x * 11.0, L.y * 1.6, L.z * 11.0)).r;
    let g = sat(0.12 + 0.5 * smoothstep(0.5, 0.85, run) + 0.25 * smoothstep(0.5, 0.8, nz(L * 5.0).g));
    f.c = mix(f.c, f.c * vec3f(0.34, 0.30, 0.25), g * 0.6);
    f.rough = mix(f.rough, 0.5, g);
  } else if (id == M_SATIN) {
    // Bays and the insides of doors: primer, oily and dusty.
    let g = sat(smoothstep(0.35, 0.8, nz(L * 2.4).g) * 0.7 + smoothstep(0.55, 0.85, nz(vec3f(L.x * 8.0, L.y * 1.5, L.z * 8.0)).r) * 0.6);
    f.c = mix(f.c, f.c * vec3f(0.46, 0.42, 0.36), g * 0.65);
    f.rough = mix(0.5, 0.75, g);
  }
  return f;
}
