// The Beechcraft A36 Bonanza's skin (kind 10, aircraft/bonanza): the lie of
// its thin sheet and the beads pressed into its control surfaces, and the
// finish of its paint, metal and rubber. Appended to plane.wgsl after
// skinpa28.wgsl (render.rs), called from it in the type's specialised shader
// only; its scheme, wear, seams and rivets, which the generic shader draws as
// well, are in plane.wgsl (`livery_bonanza`, `weather_bonanza`,
// `relief_bonanza`). Laid out from the photographs [P1] to [P7] in
// bonanza/mod.rs. Body frame; uv as bonanza/mod.rs builds it. (No loops: see
// the note at `bon_near`.)

fn chord_bonanza(s: f32) -> f32 { return 2.220 - 0.2135 * min(s, 4.84); }

// Which of the skin is glass-fibre: the nose bowl, the wing's and the
// stabiliser's tips, the fin's cap, the tail cone's end.
fn plastic_bonanza(L: vec3f, pt: u32) -> bool {
  return (pt == P_COWL && L.z < -2.032) || abs(L.x) > 4.84 || (abs(L.x) > 1.685 && L.z > 4.0) || (L.y > 1.43) || (pt == P_FUSE && L.z > 5.30);
}

// Distance to the nearest row of rivets, where the sheet is drawn down to a
// frame, rib or stringer under it (the rows of `relief_bonanza`).
fn row_bonanza(pt0: u32, uv: vec2f, L: vec3f, Nl: vec3f) -> f32 {
  let pt = select(pt0, P_WING, pt0 == P_FUSE && abs(L.x) > 0.5 && Nl.y < -0.7 && L.y < -0.1);
  if (pt == P_FUSE) {
    let z = uv.x;
    let s = abs(uv.y);
    if (s > 9.0) { return 1.0; }
    var d = 1.0;
    d = bon_near(z, -1.118, d); d = bon_near(z, -0.86, d); d = bon_near(z, -0.46, d); d = bon_near(z, 0.05, d); d = bon_near(z, 0.368, d);
    d = bon_near(z, 0.72, d); d = bon_near(z, 1.074, d); d = bon_near(z, 1.45, d); d = bon_near(z, 1.95, d); d = bon_near(z, 2.299, d);
    d = bon_near(z, 2.55, d); d = bon_near(z, 2.794, d); d = bon_near(z, 3.30, d); d = bon_near(z, 3.57, d); d = bon_near(z, 3.85, d);
    d = bon_near(z, 4.40, d); d = bon_near(z, 4.95, d);
    if (z > 2.79) { return min(abs(d), abs(fract(s / 0.16) - 0.5) * 0.16); }
    return min(abs(d), min(abs(L.y + 0.29), abs(L.y - 0.20)));
  }
  if (pt == P_WING) {
    let s = abs(uv.x);
    let av = abs(uv.y);
    let c = chord_bonanza(s);
    let rib = abs(fract((s - 0.70) / 0.28 + 0.5) - 0.5) * 0.28;
    return min(min(rib, abs(av - 0.12 * c)), min(abs(av - 0.23 * c), abs(av - 0.62 * c)));
  }
  if (pt == P_TAIL) {
    let av = abs(uv.y);
    if (abs(Nl.x) > 0.7) { return min(abs(fract((uv.x - 0.10) / 0.25 + 0.5) - 0.5) * 0.25, abs(av - 0.24)); }
    let s = abs(uv.x);
    var d = bon_near(s, 0.387, s - 0.185);
    d = bon_near(s, 0.648, d); d = bon_near(s, 0.908, d); d = bon_near(s, 1.168, d); d = bon_near(s, 1.429, d);
    return min(abs(d), abs(av - 0.22));
  }
  return 1.0;
}

// `relief_bonanza` with the sheet's own shape under it.
fn sheet_bonanza(pt: u32, uv: vec2f, L: vec3f, Nl: vec3f, px: f32) -> vec3f {
  var r = relief_bonanza(pt, uv, L, Nl, px);
  if (pt == 0u || pt == P_TREAD) { return r; }
  if (plastic_bonanza(L, pt)) {
    // Glass-fibre: a faint unevenness under the paint, no rivets.
    return vec3f(r.x - r.z * 0.00006 + (nz(L * 2.7).b - 0.5) * 0.0005, r.y, 0.0);
  }
  // (Seams far off are thin lines, not wide ones.)
  r.y *= mix(1.0, 0.42, smoothstep(0.0010, 0.0050, px));
  let beaded = pt == P_CTRL && abs(Nl.y) > 0.5;
  // (no rib rows between the beads)
  if (beaded) { r.y = 0.0; r.z = 0.0; }
  let row = row_bonanza(pt, uv, L, Nl);
  // Drawn down a little along each row and full between them.
  r.x += 0.00030 * smoothstep(0.0, 0.09, row) * step(row, 0.5) + (nz(L * 1.9).r - 0.5) * 0.0007 + (nz(L * 5.1).g - 0.5) * 0.0002;
  // Too far off to see the heads apart, a row is a faint line.
  r.y = max(r.y, 0.09 * line(row, max(0.0035, px)) * min(1.0, 0.0040 / px) * smoothstep(0.0012, 0.0050, px));
  if (beaded) {
    // The beads across the chord of the flaps, ailerons and elevators.
    let s = abs(uv.x);
    let av = abs(uv.y);
    var from_ = 0.0;
    var to = 0.0;
    if (L.z > 3.5) {
      let a = min(s / 1.685, 1.0);
      let le = 4.293 + 0.177 * a;
      from_ = 4.928 - le + 0.055;
      to = 5.461 - 0.152 * a - le - 0.018;
    } else {
      let c = chord_bonanza(s);
      from_ = c * select(0.79, 0.80, s < 2.86) + 0.055;
      to = c - 0.020;
    }
    let d = abs(fract(s / 0.088) - 0.5) * 0.088;
    let ends = smoothstep(from_ - 0.02, from_ + 0.02, av) * smoothstep(to + 0.012, to - 0.012, av);
    // (Its slope is taken between pixels: gone before a bead is too few of
    // them wide, where a line of shade carries it on.)
    r.x += 0.0020 * (1.0 - smoothstep(0.002, 0.024, d)) * ends * (1.0 - smoothstep(0.006, 0.014, px));
    r.y = max(r.y, 0.22 * line(d - 0.012, max(0.006, px * 0.8)) * min(1.0, 0.014 / px) * ends);
  }
  return r;
}

// ---------------------------------------------------------------- finish
// Urethane enamel some years old, still glossy: `spec_k` of a clear gloss is
// lit over it as a layer of its own in the main shading.
fn finish_bonanza(f0: Finish320, id: u32, pt: u32, L: vec3f, Nl: vec3f, uv: vec2f, wear: f32, mw: f32, rel: vec3f, px: f32, wd: f32) -> Finish320 {
  var f = f0;
  if (id == M_PROP) {
    // The McCauley's metal blades: grey enamel ahead, matt black behind,
    // white tips; the leading edge dressed bright toward the tip.
    let r = uv.x;
    let n = nz(vec3f(r * 9.0, uv.y * 40.0, 0.3));
    let front = step(0.0, uv.y);
    let w = max(px, 0.0008);
    f.c = mix(vec3f(0.016), vec3f(0.27, 0.275, 0.28) * (0.92 + 0.14 * n.g), front);
    f.c = mix(f.c, vec3f(0.72, 0.72, 0.69), smoothstep(0.905 - w, 0.905 + w, r));
    let ero = smoothstep(0.50, 0.95, wear) * smoothstep(0.35, 0.85, r) * smoothstep(0.30, 0.6, n.b + 0.2);
    f.c = mix(f.c, vec3f(0.52, 0.52, 0.53), ero);
    f.metal = 0.9 * ero;
    f.rough = mix(0.75, 0.30 + 0.10 * n.r, front);
    f.spec_k = mix(0.4, 1.0, front);
    return f;
  }
  if (id == M_STEEL && L.z < -2.22 && length(L.xy - vec2f(0.0, 0.05)) < 0.18) {
    // The spinner: polished aluminium, buffed round and round, dulled a
    // little by rain and insects at its tip.
    let q = L.xy - vec2f(0.0, 0.05);
    let ring = nz(vec3f(length(q) * 60.0, atan2(q.y, q.x) * 0.8, 0.4));
    let near = 1.0 - smoothstep(0.0008, 0.004, px);
    let dull = smoothstep(-2.50, -2.63, L.z);
    f.c = vec3f(0.84, 0.845, 0.855) * (0.96 + 0.06 * (ring.r - 0.5) * near - 0.10 * dull);
    f.rough = 0.12 + 0.05 * ring.g + 0.14 * dull;
    f.metal = 1.0;
    return f;
  }
  if (id == M_EXHAUST) {
    // The stacks: steel browned by heat, sooted at the outlet.
    let n = nz(L * vec3f(14.0, 14.0, 6.0));
    f.c = mix(vec3f(0.085, 0.070, 0.060), vec3f(0.165, 0.090, 0.050), smoothstep(0.42, 0.78, n.r));
    f.c = mix(f.c, vec3f(0.02), smoothstep(-1.16, -1.12, L.z));
    f.rough = 0.48 + 0.25 * n.g;
    f.metal = 0.45;
    return f;
  }
  if (id == M_RUBBER && L.y < -0.6) {
    // Black tyres, greyed by dust where they roll.
    f.c = mix(vec3f(0.014, 0.014, 0.015), vec3f(0.050, 0.048, 0.044), 0.16 * nz(L * 3.0).g + select(0.0, 0.16, pt == P_TREAD && rel.y < 0.3));
    f.rough = 0.80;
    return f;
  }
  if (id == M_PAINT && L.y < -0.40) {
    // The gear's white castings and wheels: oil and road film in the hollows
    // and low down.
    let n = nz(L * vec3f(8.0, 5.0, 8.0));
    let g = 0.12 + 0.40 * smoothstep(0.42, 0.80, n.g) + 0.18 * smoothstep(-0.75, -1.1, L.y);
    f.c = f.c * 0.90 * mix(vec3f(1.0), vec3f(0.42, 0.38, 0.32), g);
    f.rough = 0.32 + 0.35 * g;
    return f;
  }
  if (id == M_SCREW && mw < 0.5 && L.z < -1.0) {
    // The cowling's quarter-turn fasteners: steel, lost in the paint far off.
    let far = smoothstep(0.0012, 0.0050, px);
    f.c = mix(vec3f(0.42), livery(L, px, P_COWL) * 0.88, far);
    f.metal = 0.8 * (1.0 - far);
    f.rough = 0.38;
    return f;
  }
  if (id == M_SCREW && mw > 0.5 && mw < 1.5 && cabin_box(L) < 0.5) {
    // Screws painted over with the skin; far off they are lost in it.
    let far = smoothstep(0.0010, 0.0040, px);
    let skin = livery(L, px, select(P_FUSE, P_WING, abs(L.x) > 0.62)) * 0.93;
    f.c = mix(skin * 0.8, skin, far);
    f.metal = 0.0;
    f.rough = 0.32;
    return f;
  }
  if (id != M_LIVERY) { return f; }
  let n = nz(L * 1.3);
  var wk = 0.0;
  if (pt == P_WING) { wk = walkway_bonanza(L, px); }
  // Which sheet of the skin this is, for the small differences between them.
  let ax = abs(L.x);
  var cell = vec2f(step(-1.118, L.z) + step(0.368, L.z) + step(1.074, L.z) + step(2.299, L.z) + step(3.30, L.z) + step(4.40, L.z), step(-0.30, L.y) + step(0.19, L.y) + sign(L.x) * 7.0);
  if (pt == P_WING || (pt == P_FUSE && ax > 0.62)) {
    cell = vec2f(step(1.54, ax) + step(2.86, ax) + step(4.84, ax) + sign(L.x) * 5.0, step(0.12 * chord_bonanza(ax), abs(uv.y)) + step(0.62 * chord_bonanza(ax), abs(uv.y)) + 4.0 * step(0.0, uv.y));
  }
  if (pt == P_COWL) { cell = vec2f(3.0 + step(-2.032, L.z), step(-0.15, L.y) * (2.0 + sign(L.x))); }
  if (pt == 0u) { cell = vec2f(5.0, 2.0 + sign(L.x)); }
  if (pt == P_CTRL) { cell = vec2f(21.0 + step(2.86, ax), sign(L.x) + step(3.0, L.z) * 5.0 + step(1.43, L.y)); }
  if (pt == P_TAIL) { cell = vec2f(31.0 + step(1.43, L.y), step(0.5, abs(Nl.x)) * 3.0 + sign(L.x)); }
  let tone = fract(sin(dot(cell, vec2f(12.9898, 78.233))) * 43758.547);
  let gfrp = select(0.0, 1.0, plastic_bonanza(L, pt));
  let seam = sat(rel.y);
  f.c *= 0.895 + 0.050 * tone + 0.030 * (n.r - 0.5);
  f.metal = 0.0;
  // (chalked a little where it faces the sky)
  f.rough = 0.27 + 0.06 * n.g + 0.07 * sat(Nl.y) + 0.03 * tone + (f0.rough - 0.24) * 0.3;
  f.c *= 1.0 - 0.50 * seam;
  // A ring of grime round each rivet's head.
  let ring = smoothstep(0.0, 0.2, rel.z) * (1.0 - smoothstep(0.3, 0.6, rel.z));
  f.c *= 1.0 - 0.16 * ring;
  // Film wiped back along the belly, under the wings and behind the wheels' bays.
  let run = nz(vec3f(L.x * 7.0, L.y * 9.0, L.z * 0.8));
  var film = 0.20 * sat(-Nl.y) * (0.3 + run.r);
  if (L.z > 0.6 && L.z < 1.7 && ax > 0.75 && ax < 1.75) { film += 0.22 * sat(-Nl.y) * run.g * smoothstep(1.7, 0.7, L.z); }
  f.c = mix(f.c, f.c * vec3f(0.50, 0.46, 0.40), sat(film));
  f.rough += 0.3 * film;
  f.spec_k = mix(0.88, 1.0, gfrp) * (1.0 - 0.8 * seam) * (1.0 - 0.6 * sat(film));
  // The line of sealant round the glass stays matt (`wd`, as the skin was cut),
  // and the rubber along the wing root fillet's edge.
  if ((pt == P_FUSE || pt == P_COWL) && wd > -0.001 && wd < 0.010) { f.spec_k = 0.12; }
  if (pt == P_FUSE && uv.y > 9.5) {
    let e = smoothstep(0.955, 0.970, uv.y - 10.0);
    f.c = mix(f.c, vec3f(0.018), e);
    f.spec_k *= 1.0 - 0.9 * e;
  }
  // The wing walk: black grit, greyed where shoes go.
  let worn = smoothstep(0.50, 0.85, nz(L * vec3f(9.0, 9.0, 3.0)).g) * 0.6;
  f.c = mix(f.c, mix(vec3f(0.024, 0.024, 0.026), vec3f(0.065, 0.062, 0.058), worn), wk);
  f.rough = mix(f.rough, 0.92, wk);
  f.spec_k = mix(f.spec_k, 0.05, wk);
  return f;
}
