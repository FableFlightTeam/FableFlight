// The Starship stack's skin and finishes (kind 5, aircraft/starship): appended
// to plane.wgsl after skinb2.wgsl (render.rs), called from it in the type's
// specialised shader only; the generic one shows the plain vertex colours.
//
// Bare cold-rolled 304L in rings 1.8 m tall, each a coil of its own: a slightly
// different tone, sheen and set, one upright weld apiece, dished between its
// frames; and on the ship the black hexagonal tiles, drawn one by one, the
// edge of the shield stepping round whole tiles. Laid out from the photographs
// listed in assets/blender/starship.py, whose stations these repeat; strengths,
// colours and the tiles' size (0.29 m across flats) are estimates by eye.
// Everything finer than a pixel fades to its average.
//
// Body frame: the nose is -Z, the tiles face -Y. y here: station up the stack
// (-L.z); a: the angle round from the windward side (-pi..pi).
const P_STAR_SHIP = 25u; const P_STAR_BOOST = 26u; const P_STAR_PART = 27u; const P_STAR_TILED = 28u;
const P_STAR_ENG = 29u; const P_STAR_GRID = 30u; const P_STAR_HSR = 31u;

const STAR_R = 4.5;
const STAR_RING = 1.8;
const STAR_SHIP0 = 23.0;                            // the ship's skirt
const STAR_BOOST0 = -47.2;                          // the booster's
const STAR_NOSE = 59.45;                            // the nose's base and its tip
const STAR_TIP = 72.95;
const STAR_NOSE_STEP = 1.5;
const STAR_OGIVE = vec2f(24.027778, 19.527778);     // its radius, less the barrel's
const STAR_CAP = 0.653;
const STAR_TILE = 0.29;
const STAR_STRINGERS = 66.0;
// How far round the tiles reach (starship.py TILE_EDGE): station, degrees.
const STAR_EDGE = array<vec2f, 18>(
  vec2f(23.0, 90.0), vec2f(32.0, 90.0), vec2f(32.0, 106.0), vec2f(35.5, 109.0), vec2f(36.5, 104.0), vec2f(56.6, 104.0),
  vec2f(56.6, 134.0), vec2f(57.6, 133.0), vec2f(60.4, 108.0), vec2f(60.4, 90.0), vec2f(64.6, 90.0), vec2f(64.6, 136.0),
  vec2f(65.6, 136.0), vec2f(67.0, 124.0), vec2f(69.0, 122.0), vec2f(71.1, 136.0), vec2f(71.1, 181.0), vec2f(73.5, 181.0));

struct SkinStar { c: vec3f, rough: f32, metal: f32, spec_k: f32, tilt: vec2f, tile: f32 };

fn star_edge(y: f32) -> f32 {
  var e = 90.0;
  for (var i = 0; i < 17; i++) {
    let p = STAR_EDGE[i];
    let q = STAR_EDGE[i + 1];
    if (y >= p.x && y < q.x) { e = mix(p.y, q.y, (y - p.x) / (q.x - p.x)); }
  }
  return radians(e);
}
fn star_ship_r(y: f32) -> f32 {
  if (y <= STAR_NOSE) { return STAR_R; }
  let x = min(y - STAR_NOSE, 14.0);
  let og = max(sqrt(STAR_OGIVE.x * STAR_OGIVE.x - x * x) - STAR_OGIVE.y, 0.05);
  let b = y - (STAR_TIP - STAR_CAP);
  return select(og, min(og, sqrt(max(STAR_CAP * STAR_CAP - b * b, 0.0025))), b > 0.0);
}

// Hexagons w across the flats, a corner up: the cell, how far inside its edge
// the point is (m), and its middle.
struct Hex { id: vec2f, d: f32, c: vec2f };
fn star_hex(p: vec2f, w: f32) -> Hex {
  let q = p / w;
  let r = vec2f(1.0, 1.7320508);
  let a = q - r * floor(q / r) - 0.5 * r;
  let q2 = q - 0.5 * r;
  let b = q2 - r * floor(q2 / r) - 0.5 * r;
  let g = select(b, a, dot(a, a) < dot(b, b));
  let c = q - g;
  let s = abs(g);
  return Hex(floor(c * vec2f(2.0, 1.1547005) + 0.5), (0.5 - max(s.x, dot(s, vec2f(0.5, 0.8660254)))) * w, c * w);
}
// The tile at a point of the ship's body; on: how much of it is tiled (0..1).
// Up the nose the tiles go in bands, as laid, a seam between two.
struct Tile { h: Hex, on: f32 };
fn star_tile_at(L: vec3f, px: f32) -> Tile {
  let y = -L.z;
  let a = atan2(L.x, -L.y);
  var y0 = STAR_SHIP0;
  var rm = STAR_R;
  var k = 1.0;
  var band = 0.0;
  if (y > STAR_NOSE) {
    band = 1.0 + floor((y - STAR_NOSE) / STAR_NOSE_STEP);
    y0 = STAR_NOSE + (band - 1.0) * STAR_NOSE_STEP;
    rm = star_ship_r(y0 + 0.5 * STAR_NOSE_STEP);
    k = length(vec2f(1.0, (star_ship_r(y0) - star_ship_r(y0 + STAR_NOSE_STEP - 0.05)) / STAR_NOSE_STEP));
  }
  var h = star_hex(vec2f(a * rm, (y - y0) * k), STAR_TILE);
  let step_on = select(0.0, 1.0, abs(h.c.x) / rm < star_edge(y0 + h.c.y / k));
  let far_on = smoothstep(-px, px, (star_edge(y) - abs(a)) * rm);
  if (band > 0.5) { h.d = min(h.d, min(y - y0, y0 + STAR_NOSE_STEP - y)); }
  h.id += vec2f(0.0, band * 61.0);
  return Tile(h, mix(step_on, far_on, smoothstep(0.08, 0.18, px)));
}
// How dark the gap between tiles is at d metres inside one: a 8 mm slit, widened to a pixel and thinned to match.
fn star_gap(d: f32, px: f32) -> f32 {
  let w = max(0.005, 0.6 * px);
  return smoothstep(w * 1.4, w * 0.5, d) * min(1.0, 0.007 / w);
}

// A tile's finish: black glass over a light, soft ceramic; no two quite alike,
// a few new ones paler, dust and streaks in patches.
fn star_tile_skin(h: Hex, L: vec3f, px: f32) -> SkinStar {
  var s: SkinStar;
  let near = 1.0 - smoothstep(0.07, 0.17, px);
  let r1 = mix(0.5, hash2(h.id * 0.731 + 3.1), near);
  let r2 = hash2(h.id * 1.317 + 17.7);
  let r3 = mix(0.5, hash2(h.id * 0.917 + 41.3), near);
  let r4 = mix(0.5, hash2(h.id * 1.093 + 71.9), near);
  let broad = nz(L * 0.085 + 0.31);
  let mid = nz(vec3f(L.x * 0.36, L.y * 0.36, L.z * 0.13));
  let dust = smoothstep(0.42, 0.75, broad.r * 0.55 + mid.g * 0.5);
  var c = vec3f(0.0165, 0.0175, 0.0205) * (0.66 + 0.68 * r1);
  c += vec3f(0.0105, 0.0108, 0.0117) * dust * (0.55 + 0.9 * r3);
  // New ones, and a handful still bare.
  let new_ = step(0.972, r2) * near;
  let bare = step(0.998, r2) * near;
  c = mix(c, vec3f(0.058, 0.060, 0.064), new_);
  c = mix(c, vec3f(0.26, 0.26, 0.25), bare);
  let gap = star_gap(h.d, px);
  // (a lighter line inside the gap where the glass rounds over)
  let rim = (1.0 - smoothstep(0.0025, 0.009, px)) * line(h.d - 0.012, 0.004);
  s.c = c * (1.0 - 0.85 * gap) * (1.0 + 0.5 * rim);
  s.rough = 0.36 + 0.20 * r3 + 0.16 * dust + 0.3 * gap + 0.25 * bare;
  s.metal = 0.0;
  s.spec_k = 1.0 - 0.8 * gap;
  s.tilt = (vec2f(r4, r1) - 0.5) * vec2f(0.050, 0.036) * near;
  s.tile = 1.0;
  return s;
}

// Steel of one ring. y0: the bottom weld of the lowest ring; step_: a ring's
// height; r: the radius here; gores: upright seams round the ring; seed.
fn star_steel(L: vec3f, y: f32, a: f32, r: f32, y0: f32, step_: f32, gores: f32, seed: f32, px: f32) -> SkinStar {
  var s: SkinStar;
  let k = floor((y - y0) / step_);
  let f = y - y0 - k * step_;
  let d = min(f, step_ - f);                        // to the nearest weld
  let up_ = select(-1.0, 1.0, f > 0.5 * step_);
  let h1 = hash2(vec2f(k, seed));
  let h2 = hash2(vec2f(k + 0.37, seed * 1.7 + 3.0));
  let h3 = hash2(vec2f(k * 1.31, seed + 9.0));
  // The upright seams, and the sheet between two.
  let turn = (a / 6.2831853 + 0.5 + h2) * gores;
  let g = floor(turn);
  let dg = min(turn - g, g + 1.0 - turn) * 6.2831853 / gores * r;
  let hg = select(hash2(vec2f(g * 1.9 + k * 7.0, seed + 5.0)), h3, gores < 1.5);
  let o = vec3f(0.0, 0.0, h1 * 13.0);
  let big = nz(L * vec3f(0.085, 0.085, 0.14) + o);
  let mid = nz(L * vec3f(0.27, 0.27, 0.43) + o);
  let str_ = nz(vec3f(L.xy * 0.95, L.z * 0.022 + h2));
  let fade = 1.0 - smoothstep(0.05, 0.16, px);
  // Dished between the frames, puckered along the welds, each sheet set a hair differently.
  s.tilt = (big.rg - 0.5) * vec2f(0.100, 0.045) + (mid.gb - 0.5) * vec2f(0.036, 0.022) * fade;
  s.tilt.y += (h1 - 0.5) * 0.011 + 0.026 * up_ * exp(-d / 0.10) * (0.35 + 1.3 * mid.r) * fade;
  s.tilt.x += (hg - 0.5) * 0.020;
  // The cold-rolled sheet: warm or cool by the coil.
  var c = mix(vec3f(0.568, 0.560, 0.545), vec3f(0.543, 0.552, 0.564), h2) * (0.92 + 0.15 * mix(h1, hg, 0.45));
  var rough = 0.225 + 0.09 * h3 + 0.10 * (big.b - 0.4) + 0.05 * (mid.a - 0.5);
  // Its grain runs round the barrel.
  let grain = nz(vec3f(L.xy * 0.5, L.z * 37.0)).r - 0.5;
  c *= 1.0 + 0.10 * grain * (1.0 - smoothstep(0.004, 0.016, px));
  // Rain and dust run down it.
  let run = smoothstep(0.52, 0.80, str_.r) * (0.4 + 0.6 * smoothstep(0.35, 0.7, mid.r));
  c *= 1.0 - 0.13 * run;
  rough += 0.10 * run;
  // The welds: a bright rough bead in a straw-to-grey stain, wider than a pixel or fainter.
  let wd = min(d, select(dg, dg + 0.004, gores < 1.5));
  let stain = exp(-wd * wd / (0.045 * 0.045 + px * px * 0.5)) * min(1.0, 0.075 / max(px, 0.02));
  let bead = smoothstep(0.013 + px, 0.010, wd) * min(1.0, 0.024 / max(px, 0.005));
  c = mix(c, c * vec3f(0.66, 0.60, 0.54), stain * (0.38 + 0.4 * mid.g));
  c = mix(c, vec3f(0.36, 0.35, 0.335), bead * 0.7);
  rough += 0.12 * stain + 0.10 * bead;
  // Spot welds of the stringers and frames inside, in rows by the welds.
  let dots = step(0.42, h2) * smoothstep(0.02, 0.006, px);
  if (dots > 0.0) {
    let ac = a * r;
    let e = abs(f - 0.32);
    let q = vec2f((fract(ac / 0.085) - 0.5) * 0.085, min(min(e, abs(e - 0.07)), abs(f - step_ + 0.20)));
    let m = smoothstep(0.013, 0.008, length(q));
    c *= 1.0 - 0.34 * m * dots;
  }
  s.c = c;
  s.rough = clamp(rough, 0.17, 0.62);
  s.metal = 1.0;
  s.spec_k = 1.0;
  s.tile = 0.0;
  return s;
}

// What heat leaves on bare steel, k 0..1: straw, brown, violet, blue, then grey scale.
fn star_heat(c: vec3f, k: f32) -> vec3f {
  let straw = c * vec3f(0.98, 0.88, 0.70);
  let brown = c * vec3f(0.74, 0.59, 0.48);
  let blue = c * vec3f(0.44, 0.47, 0.62);
  let ash = c * vec3f(0.46, 0.43, 0.41);
  var o = mix(c, straw, smoothstep(0.0, 0.25, k));
  o = mix(o, brown, smoothstep(0.25, 0.48, k));
  o = mix(o, blue, smoothstep(0.48, 0.70, k));
  return mix(o, ash, smoothstep(0.72, 1.0, k));
}

fn finish_starship(f0: Finish320, id: u32, pt: u32, L: vec3f, Nl: vec3f, uv: vec2f, w: f32, px: f32) -> SkinStar {
  var s = SkinStar(f0.c, f0.rough, f0.metal, f0.spec_k, vec2f(0.0), 0.0);
  let y = -L.z;
  let a = atan2(L.x, -L.y);
  switch pt {
    case 25u: { // the ship's body
      let t = star_tile_at(L, px);
      if (t.on < 0.999) {
        let nose = y > STAR_NOSE;
        let r = star_ship_r(y);
        if (nose) {
          let rb = star_ship_r(STAR_NOSE + (floor((y - STAR_NOSE) / STAR_NOSE_STEP) + 0.5) * STAR_NOSE_STEP);
          s = star_steel(L, y, a, r, STAR_NOSE, STAR_NOSE_STEP, max(floor(6.2831853 * rb / 1.35), 6.0), 23.0, px);
        } else {
          s = star_steel(L, y, a, r, STAR_SHIP0, STAR_RING, 1.0, 5.0, px);
          // The skirt, warmed by its own engines and the ring's fire.
          let k = smoothstep(26.4, 23.0, y) * (0.25 + 0.75 * nz(vec3f(L.xy * 0.33, L.z * 0.10)).g);
          s.c = star_heat(s.c, k * 0.62);
        }
        // The shadow in the step down from the tiles.
        let near_ = (abs(a) - star_edge(y)) * r;
        s.c *= 1.0 - 0.35 * exp(-max(near_, 0.0) / 0.10) * (1.0 - smoothstep(0.05, 0.2, px)) * step(0.0, near_);
      }
      if (t.on > 0.001) {
        let u = star_tile_skin(t.h, L, px);
        s.c = mix(s.c, u.c, t.on);
        s.rough = mix(s.rough, u.rough, t.on);
        s.metal = mix(s.metal, 0.0, t.on);
        s.spec_k = mix(s.spec_k, u.spec_k, t.on);
        s.tilt = mix(s.tilt, u.tilt, t.on);
        s.tile = t.on;
      }
    }
    case 26u: { // the booster's
      s = star_steel(L, y, a, STAR_R, STAR_BOOST0, STAR_RING, 1.0, 11.0, px);
      // The heat of the engines, licking up from the skirt.
      let n = nz(vec3f(L.xy * 0.24, L.z * 0.055));
      let up_ = sat((y + 47.2) / (4.5 + 7.0 * n.r));
      s.c = star_heat(s.c, (1.0 - up_) * (0.05 + 0.80 * n.g));
      s.rough = mix(s.rough + 0.14, s.rough, up_);
      // Between the stringers: the dirt that gathers at their feet, and their spot welds.
      if (y > 16.70 || y < -41.7) {
        let u = abs(fract((a / 6.2831853 + 0.75) * STAR_STRINGERS) - 0.5) * 6.2831853 / STAR_STRINGERS * STAR_R;
        let foot = exp(-max(u - 0.055, 0.0) / 0.035);
        s.c *= 1.0 - 0.38 * foot * min(1.0, 0.06 / max(px, 0.02));
        s.rough += 0.10 * foot;
      }
      // The doubler where the two tanks share a dome.
      let dome = abs(y + 1.45) - 0.55;
      let dd = smoothstep(px * 0.7 + 0.004, -px * 0.7, dome);
      s.c *= 1.0 - 0.16 * dd;
      s.rough += 0.09 * dd;
      s.c *= 1.0 - 0.45 * line(dome, max(0.012, px * 0.7)) * min(1.0, 0.03 / max(px, 0.01));
      if (dd > 0.0 && px < 0.03) {
        let q = vec2f((fract(a * STAR_R / 0.10) - 0.5) * 0.10, (fract((y + 1.45) / 0.18 + 0.5) - 0.5) * 0.18);
        s.c *= 1.0 - 0.35 * dd * smoothstep(0.015, 0.009, length(q)) * smoothstep(0.03, 0.008, px);
      }
    }
    case 27u: { // other bare steel: covers, chines, stringers, the flaps' leeward skins
      if (id != M_ALU) { break; }
      let n = nz(L * vec3f(0.21, 0.33, 0.12));
      let m = nz(vec3f(L.xy * 1.3, L.z * 0.09));
      var c = f0.c * (0.82 + 0.34 * n.r);
      var rough = 0.27 + 0.16 * n.g + 0.08 * m.r;
      s.tilt = (n.gb - 0.5) * 0.070;
      var seam = 1e3;
      var tone = 0.5;
      if (abs(L.x) > 4.6 && abs(Nl.y) > 0.8 && y > 23.0) {
        // A flap: strips laid on the slant either side of a spar.
        let ax = abs(L.x);
        let spar = ax - select(6.55, 5.95, y > 50.0);
        let v = y + select(0.42, -0.42, spar > 0.0) * ax;
        seam = min(abs(fract(v / 1.05) - 0.5) * 1.05, abs(spar));
        tone = hash2(vec2f(floor(v / 1.05 + 0.5), step(0.0, spar) + sign(L.x) * 3.0 + step(50.0, y) * 7.0));
        c *= 0.96;
        rough += 0.05;
      } else {
        seam = abs(fract(y / STAR_RING) - 0.5) * STAR_RING;
        tone = hash2(vec2f(floor(y / STAR_RING + 0.5), floor(a * 2.0)));
      }
      c *= 0.90 + 0.20 * tone;
      s.tilt.y += (tone - 0.5) * 0.030;
      c *= 1.0 - 0.45 * line(seam, max(0.008, px * 0.7)) * min(1.0, 0.018 / max(px, 0.005));
      let run = smoothstep(0.5, 0.8, m.g);
      c *= 1.0 - 0.18 * run;
      let up_ = sat((y + 47.2) / (4.5 + 7.0 * n.r));
      s.c = star_heat(c, (1.0 - up_) * (0.05 + 0.75 * m.r));
      s.rough = clamp(rough + 0.08 * run + 0.1 * (1.0 - up_), 0.2, 0.65);
      s.metal = 1.0;
    }
    case 28u: { // tiled, off the barrel: flat on the flaps, round the edges in bands
      var p = vec2f(L.x, y);
      if (abs(Nl.y) < 0.5) { p = select(vec2f(L.x, L.y + 0.11), vec2f(L.y + 0.145, y), abs(Nl.x) > abs(Nl.z)); }
      s = star_tile_skin(star_hex(p, STAR_TILE), L, px);
      s.tilt *= vec2f(sign(L.x), 1.0);
    }
    case 29u: { // the engines
      let e = normalize(uv + vec2f(1e-5));
      let r = length(uv);
      let bell = id == M_EXHAUST;
      let part = u32(w + 0.5);
      let st = nz(vec3f(e * 1.4, y * 0.16));
      if (bell && part == 0u) {
        // Oxidised copper and nickel: brown-grey, streaked down the coolant's channels, blued and sooted at the lip.
        let q = nz(vec3f(L.xy * 0.4, y * 1.2));
        let lip = sat((r - 0.30) / select(0.30, 0.85, r > 0.66));
        var c = mix(vec3f(0.33, 0.29, 0.245), vec3f(0.215, 0.205, 0.20), smoothstep(0.3, 0.7, st.r));
        c = mix(c, vec3f(0.17, 0.18, 0.215), smoothstep(0.35, 0.85, lip) * (0.3 + 0.6 * q.g));
        c *= 0.75 + 0.45 * st.g;
        let ch = 0.5 + 0.5 * cos(atan2(uv.y, uv.x) * 96.0);
        c *= 1.0 - 0.18 * ch * (1.0 - smoothstep(0.003, 0.012, px));
        s.c = c;
        s.rough = 0.34 + 0.18 * st.b;
        s.metal = 0.9;
      } else if (bell && part == 1u) {
        let ch = 0.5 + 0.5 * cos(atan2(uv.y, uv.x) * 96.0);
        s.c = vec3f(0.235, 0.215, 0.195) * (0.6 + 0.7 * st.r) * (1.0 - 0.25 * ch * (1.0 - smoothstep(0.003, 0.012, px)));
        s.rough = 0.55;
        s.metal = 0.6;
      } else if (!bell) {
        // The powerheads: machined, cast and wrapped, all of it stained.
        let q = nz(L * 0.9);
        let h = nz(L * 3.1);
        var c = mix(vec3f(0.36, 0.35, 0.34), vec3f(0.17, 0.145, 0.12), smoothstep(0.4, 0.62, q.r));
        c = mix(c, vec3f(0.060, 0.058, 0.058), smoothstep(0.60, 0.68, q.g));
        s.c = c * (0.7 + 0.6 * h.r);
        s.rough = 0.34 + 0.25 * h.g;
        s.metal = 0.85;
      }
    }
    case 30u: { // the grid fins: welded steel, oxidised near black, rubbed on its edges
      let n = nz(L * 0.55);
      let h = nz(L * 2.7);
      s.c = mix(vec3f(0.050, 0.047, 0.045), vec3f(0.115, 0.088, 0.066), smoothstep(0.45, 0.78, n.r * 0.6 + h.g * 0.4)) * (0.75 + 0.5 * h.r);
      s.rough = 0.48 + 0.2 * h.b;
      s.metal = 0.55;
    }
    case 31u: { // the hot-staging ring: scorched, most round its slots and on its shield
      let n = nz(vec3f(L.xy * 0.29, L.z * 0.21));
      let h = nz(L * 1.7);
      let inner = id == M_STEEL;
      var c = select(vec3f(0.56, 0.545, 0.52), vec3f(0.40, 0.37, 0.335), inner) * (0.80 + 0.35 * h.r);
      c = star_heat(c, sat(select(0.10, 0.45, inner) + 0.95 * (n.r - 0.32) + 0.25 * (h.g - 0.5)));
      s.c = c * select(1.0, 0.72, inner);
      s.rough = 0.32 + 0.22 * n.g + select(0.0, 0.12, inner);
      s.metal = 0.95;
      s.tilt = (n.gb - 0.5) * 0.06;
    }
    default: {}
  }
  return s;
}

// The shape in the skin that light rakes across: beads and the tiles' rounded
// edges (m; `relief` in plane.wgsl).
fn relief_starship(pt: u32, L: vec3f, Nl: vec3f, px: f32) -> vec3f {
  let near = 1.0 - smoothstep(0.004, 0.022, px);
  if (near <= 0.0 || (pt != P_STAR_SHIP && pt != P_STAR_BOOST)) { return vec3f(0.0); }
  let y = -L.z;
  var h = 0.0;
  if (pt == P_STAR_SHIP) {
    let t = star_tile_at(L, px);
    if (t.on > 0.5) {
      return vec3f(-0.007 * (1.0 - smoothstep(0.002, 0.016 + px, t.h.d)) * near, 0.0, 0.0);
    }
  }
  let y0 = select(STAR_SHIP0, STAR_BOOST0, pt == P_STAR_BOOST);
  let f = select(fract((y - y0) / STAR_RING) * STAR_RING, fract((y - STAR_NOSE) / STAR_NOSE_STEP) * STAR_NOSE_STEP, y > STAR_NOSE);
  let d = min(f, select(STAR_RING, STAR_NOSE_STEP, y > STAR_NOSE) - f);
  h += 0.0020 * line(d, max(0.010, px)) * near;
  return vec3f(h, 0.0, 0.0);
}

// What the bare steel shows: a soft, upright lobe (the sheet's grain runs round
// the barrel, so it blurs what it reflects up and down), the sky above the
// horizon and the lit ground below it; the ground patchy, light and dark by
// the compass, as sand, scrub and water are.
fn env_starship(R: vec3f, upn: vec3f, rough: f32) -> vec3f {
  let ax = body_dir_to_world(vec3f(0.0, 0.0, -1.0));
  let w = 0.07 + 1.9 * rough * rough;
  let ru = dot(R, upn);
  var sky = vec3f(0.0);
  for (var i = 0; i < 4; i++) {
    let d = normalize(R + ax * (w * (f32(i) - 1.5) * 0.9));
    sky += 0.25 * sky_lut(normalize(d + upn * max(0.02 - dot(d, upn), 0.0)));
  }
  sky = mix(sky, vec3f(luma(sky)), 0.22);
  let hz = R - upn * ru;
  let hzn = hz / max(length(hz), 1e-3);
  let e = dot(hzn, G.east.xyz);
  let n = dot(hzn, cross(upn, G.east.xyz));
  let patch_ = nz(vec3f(e * 0.31, n * 0.31, 0.21));
  let far = nz(vec3f(e * 0.83, n * 0.83, 0.67));
  let mu = dot(upn, G.sun_dir.xyz);
  let lit = sun_trans(0.0, mu) * max(mu, 0.0) * G.sun_dir.w / PI + sky_lut(upn) * 0.6;
  // (what the low sun turns the ground is only half as warm seen through the air)
  let gnd = vec3f(0.214, 0.200, 0.194) * mix(lit, vec3f(luma(lit)), 0.78) * (0.68 + 0.70 * patch_.r);
  let glow = sky_lut(normalize(hzn + upn * 0.05));
  let haze = mix(glow, vec3f(luma(glow)), 0.6);
  let below = mix(haze * (0.55 + 0.5 * far.g), gnd, 0.80 * smoothstep(-0.02, 0.45, -ru));
  // (and a little of everything at once, off the scratches)
  let all_ = 0.5 * sky_lut(normalize(upn + hzn * 0.5)) + 0.5 * gnd;
  return mix(mix(sky * (0.90 + 0.22 * far.r), below, smoothstep(w, -w, ru + 0.01)), all_, 0.16);
}
