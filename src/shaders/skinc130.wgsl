// The Lockheed C-130H's skin (kind 11, aircraft/c130): the lie of its thin
// sheet between the frames and stringers, and the finish of its paint, metal
// and rubber. Appended to plane.wgsl after skinbonanza.wgsl (render.rs),
// called from it in the type's specialised shader only; its schemes, soot,
// seams and rivets, which the generic shader draws as well, are in plane.wgsl
// (`livery_c130`, `weather_c130`, `relief_c130`). Judged by eye against the
// photographs listed in c130/mod.rs (all strengths are estimates). d: metres
// back from the nose, h: above the ground, as in dims.rs. No loops here (see
// the note at `bon_near` in plane.wgsl).

// Where in its bay of sheet a point is (0..1 across, 0..1 along), and which
// bay: between two frames and two stringers of the body, two ribs and two
// stringers of the wing and tail.
struct Bay130 { q: vec2f, id: vec2f, amp: f32 }
fn bay_c130(L: vec3f, pt: u32, part: u32) -> Bay130 {
  let d = L.z + C130_ZN;
  let h = L.y + C130_YG;
  let ax = abs(L.x);
  var a = vec2f(0.0);
  var amp = 0.0;
  if (part == 0u) {
    // Frames every 20 in, stringers about 22 cm apart (relief_c130's rows).
    let spon = ax > C130P_FUSE_HALF_W - 0.03 && d > C130P_SPON.x && d < C130P_SPON.y && h < C130P_SPON.w + 0.05;
    a = vec2f((d - C130P_D.y) / 0.508, atan2(ax, h - c130_mid_h(d)) / 0.105);
    amp = 0.0012;
    if (spon) { a = vec2f((d - C130P_SPON.x) / 0.487, (h - 1.75) / 0.31); }
    if (c130_joint(d, h) < 0.1) { amp = 0.0; }
  } else if (part == 1u) {
    // The wing's planks are machined, thick and flat; its edges are sheet.
    let f = (d - c130_le(ax)) / c130_chord(ax);
    a = vec2f((ax - C130P_WING_ROOT.x) / 0.61, f / 0.06);
    amp = select(0.00035, 0.0008, f < 0.14 || f > 0.62);
    if (pt == P_CTRL) { a = vec2f(ax / 0.36, f / 0.12); amp = 0.0008; }
  } else if (part == 2u) {
    a = vec2f(d / 0.42, atan2(ax - select(C130P_ENG0.x, C130P_ENG1.x, ax > 7.6), h - 3.8) / 0.5);
    amp = 0.0005;
  } else {
    let s = select(ax, h - C130P_FIN_H.x, part == 3u);
    a = vec2f(s / select(0.508, 0.36, pt == P_CTRL), d / 0.24);
    amp = 0.0008;
  }
  return Bay130(fract(a), floor(a), amp);
}

fn sheet_c130(pt: u32, L: vec3f, Nl: vec3f, px: f32) -> vec3f {
  var r = relief_c130(pt, L, Nl, px);
  if (pt == 0u || pt == P_TREAD) { return r; }
  let part = c130_part(L, pt);
  let b = bay_c130(L, pt, part);
  // Each bay stands a little proud or hollow of its rivet rows, none alike,
  // over a long uneven swell; gone before a bay is a few pixels wide.
  let v = hash2(b.id + vec2f(f32(part) * 17.0, sign(L.x) * 5.0));
  let pillow = 16.0 * b.q.x * (1.0 - b.q.x) * b.q.y * (1.0 - b.q.y);
  r.x += b.amp * (1.5 * v - 0.45) * pillow * (1.0 - smoothstep(0.012, 0.045, px));
  r.x += (nz(L * 0.9).r - 0.5) * 0.0011 + (nz(L * 3.1).g - 0.5) * 0.00025;
  // Too far off to see the heads apart, a riveted row is a faint line.
  let row = min(b.q.x, 1.0 - b.q.x) * 0.5;
  r.y = max(r.y, 0.10 * line(row, max(0.005, px)) * min(1.0, 0.006 / max(px, 0.0001)) * step(0.0007, b.amp) * smoothstep(0.002, 0.006, px));
  return r;
}

// A clear gloss over the paint (the civil schemes' coat); 0 on the military ones.
fn coat_c130(f: Finish320) -> f32 {
  let style = livery_style();
  return select(0.0, sat(f.spec_k), livery_ours() && style >= 2u);
}

fn finish_c130(f0: Finish320, id: u32, pt: u32, L: vec3f, Nl: vec3f, uv: vec2f, wear: f32, mw: f32, rel: vec3f, px: f32, wd: f32) -> Finish320 {
  var f = f0;
  let d = L.z + C130_ZN;
  let h = L.y + C130_YG;
  let ax = abs(L.x);
  if (id == M_PROP) {
    // The 54H60's blades: grey enamel, scoured in streaks along the airflow
    // and dressed bright along the leading edge outboard (uv.x is r x 0.4).
    let r = uv.x * 2.5;
    let n = nz(vec3f(r * 14.0, uv.y * 3.0, 0.3));
    let m = nz(vec3f(r * 2.1, uv.y * 1.3, 0.7));
    f.c = vec3f(0.215, 0.218, 0.215) * (0.80 + 0.30 * n.g + 0.16 * m.r);
    f.c = mix(f.c, vec3f(0.09, 0.085, 0.078), 0.35 * smoothstep(0.55, 0.85, m.b));
    // (their rear faces matt black)
    f.c = mix(vec3f(0.016) + vec3f(0.012) * n.g, f.c, step(0.0, uv.y));
    let ero = smoothstep(0.50, 0.95, wear) * smoothstep(0.9, 1.9, r) * smoothstep(0.30, 0.6, n.b + 0.2);
    f.c = mix(f.c, vec3f(0.50, 0.50, 0.51), ero);
    f.metal = 0.9 * ero;
    f.rough = 0.50 + 0.12 * n.r - 0.12 * ero;
    f.spec_k = 0.8;
    return f;
  }
  if (id == M_RUBBER && h < 1.9) {
    // Tyres: black, greyed by dust, most where they roll.
    f.c = mix(vec3f(0.015, 0.015, 0.016), vec3f(0.060, 0.056, 0.050), 0.18 * nz(L * 3.0).g + select(0.0, 0.20, pt == P_TREAD && rel.y < 0.3 && abs(Nl.x) < 0.6));
    f.rough = 0.82;
    return f;
  }
  if ((id == M_PAINT || id == M_SATIN || id == M_STEEL) && h < 1.9 && d > 1.9 && d < 16.5 && cabin_box(L) < 0.5) {
    // The gear's legs and wheels: oil, road film and brake dust in the hollows and low down.
    let n = nz(L * vec3f(7.0, 5.0, 7.0));
    let g = 0.10 + 0.42 * smoothstep(0.42, 0.80, n.g) + 0.22 * smoothstep(0.9, 0.2, h) * n.r;
    f.c = f.c * 0.92 * mix(vec3f(1.0), vec3f(0.40, 0.35, 0.29), g);
    f.rough = max(f.rough, 0.38 + 0.35 * g);
    return f;
  }
  if (id == M_PAINT && f0.c.r < 0.03 && cabin_box(L) < 0.5 && ax > 2.5) {
    // The spinners' and the blade cuffs' flat black, greyed by dust and rain.
    let n = nz(L * 5.0);
    f.c = vec3f(0.0085, 0.0090, 0.0100) + vec3f(0.010, 0.010, 0.010) * n.g;
    f.rough = 0.50 + 0.15 * n.r;
    f.spec_k = 0.6;
    return f;
  }
  if (id != M_LIVERY) { return f; }

  let part = c130_part(L, pt);
  let style = livery_style();
  let civil = livery_ours() && style >= 2u;
  let camo = livery_ours() && style == 1u;
  let n = nz(L * 0.55);
  let n2 = nz(L * 2.3);
  let fine = nz(L * 9.0);
  // Which sheet this is (between the butt joints and laps, the wing's planks,
  // the nacelle's doors): each was made, painted and touched up apart.
  var cell = vec2f(0.0);
  if (part == 0u) {
    let th = atan2(ax, h - c130_mid_h(d));
    cell.x = step(1.75, d) + step(4.2, d) + step(6.95, d) + step(10.0, d) + step(13.05, d) + step(16.1, d) + step(19.45, d) + step(21.6, d) + step(24.0, d) + step(26.4, d);
    cell.y = step(C130P_LAPS.x, th) + step(C130P_LAPS.y, th) + step(C130P_LAPS.z, th) + step(C130P_LAPS.w, th);
    if (ax > C130P_FUSE_HALF_W - 0.03 && d > C130P_SPON.x && d < C130P_SPON.y && h < C130P_SPON.w + 0.05) { cell = vec2f(40.0 + floor((d - C130P_SPON.x) / 1.46 + 0.5), step(1.75, h)); }
  } else if (part == 1u) {
    let x = (d - c130_le(ax)) / c130_chord(ax);
    cell = vec2f(60.0 + step(5.588, ax) + step(9.4, ax) + step(13.6, ax), step(0.12, x) + step(0.27, x) + step(0.39, x) + step(0.51, x) + step(0.62, x) + 10.0 * f32(pt == P_CTRL));
  } else if (part == 2u) {
    let e = d - 8.5;
    cell = vec2f(80.0 + step(1.1, e) + step(2.15, e) + step(3.55, e), step(7.6, ax) + 2.0 * step(3.6, h));
  } else {
    cell = vec2f(90.0 + f32(part) + 3.0 * f32(pt == P_CTRL), floor(select(ax, h, part == 3u) / 2.1));
  }
  let tone = hash2(cell + vec2f(3.0, sign(L.x) * 7.0));
  let up = sat(Nl.y);
  let seam = sat(rel.y);
  let k = select(1.0, 0.45, civil);

  // Sheets of slightly different age, large soft blotches where the paint has
  // faded or been touched up, small mottling close to.
  f.c *= 1.0 + k * (0.13 * (tone - 0.5) + 0.26 * (n.r - 0.5) + 0.10 * (n2.g - 0.5) + 0.05 * (fine.r - 0.5));
  if (!civil) {
    // Touched-up patches: fresher and darker, with soft sprayed edges.
    let fresh = smoothstep(0.64, 0.70, nz(L * 0.83 + 0.37).b);
    f.c *= 1.0 - 0.10 * fresh;
    // Sun-bleached and chalked where it faces the sky.
    let chalk = up * (0.55 + 0.6 * n.g);
    let grey = dot(f.c, vec3f(0.3333));
    f.c = mix(f.c, mix(vec3f(grey), f.c, 0.55) * 1.28 + 0.006, chalk * select(0.55, 0.75, camo));
  }
  // Rain and grime have run down the sides, streaked back in flight.
  let side = (1.0 - abs(Nl.y)) * f32(part == 0u || part == 3u);
  let run = nz(vec3f(L.z * 2.3, L.y * 0.16, sign(L.x) * 0.3)).r;
  let run2 = nz(vec3f(L.z * 7.0, L.y * 0.30, sign(L.x) * 0.7)).g;
  f.c *= 1.0 - k * side * (0.16 * smoothstep(0.50, 0.80, run) + 0.10 * smoothstep(0.55, 0.85, run2));
  // Back along the chord of the wing and tail from the seams and fasteners.
  let aft = nz(vec3f(L.x * 3.1, L.y * 1.7, L.z * 0.22)).r;
  if (part != 0u) { f.c *= 1.0 - k * 0.20 * smoothstep(0.50, 0.82, aft); }
  // Film wiped back along the belly and under the wings.
  let film = sat(-Nl.y) * (0.25 + 0.75 * nz(vec3f(L.x * 3.0, L.y * 2.0, L.z * 0.35)).g) * select(0.35, 0.55, part == 0u) * k;
  f.c = mix(f.c, f.c * vec3f(0.55, 0.50, 0.43), film);
  // Dirt in the seams, a ring of it round each fastener.
  f.c *= 1.0 - 0.42 * seam;
  let ring = smoothstep(0.0, 0.2, rel.z) * (1.0 - smoothstep(0.3, 0.6, rel.z));
  f.c *= 1.0 - 0.15 * ring;

  // The radome: neoprene-coated glass-fibre, smooth, a touch darker and
  // warmer than the skin, pitted at its nose; lightning diverter strips run
  // forward over it from the joint [twelve, est: from the photographs of
  // 05-1085 and 85-1080].
  if (part == 0u && !camo && !civil) {
    let j = c130_joint(d, h);
    let dome = smoothstep(0.004 + px, -0.004 - px, j);
    f.c *= mix(vec3f(1.0), vec3f(0.90, 0.885, 0.87), dome);
  }
  if (part == 0u && d < 1.8 && d > 0.36) {
    let a = atan2(L.x, h - 2.02) / 6.2831853 * 12.0;
    let s = (fract(a) - 0.5) * 0.5235988 * length(vec2f(L.x, h - 2.02));
    f.c = mix(f.c, vec3f(0.028), 0.8 * aline(s, 0.006, px) * step(c130_joint(d, h), -0.03));
  }

  f.metal = 0.0;
  if (civil) {
    f.rough = 0.26 + 0.07 * n.g + 0.06 * up;
    f.spec_k = 0.92 * (1.0 - 0.8 * seam) * (1.0 - 0.6 * film);
  } else {
    // Flat polyurethane: a broad, weak sheen, polished a little by hands and
    // the airflow, dead where it has chalked.
    f.rough = clamp(select(0.60, 0.68, camo) + 0.12 * up + 0.10 * (n.g - 0.5) + 0.08 * (tone - 0.5) - 0.08 * smoothstep(0.55, 0.8, n2.b) + 0.15 * film, 0.45, 0.92);
    f.spec_k = 0.62 * (1.0 - 0.7 * seam);
  }
  // The line of sealant round the glass.
  if (pt == P_FUSE && wd > -0.001 && wd < 0.012 && d < 4.5) { f.c = mix(f.c, vec3f(0.022), 0.75); f.spec_k *= 0.3; }
  return f;
}
