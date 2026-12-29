// The Lockheed SR-71A's finishes (kind 7, aircraft/sr71): appended to
// plane.wgsl (render.rs), called from it in the type's specialised shader only;
// the baked paint (assets/blender/sr71_paint.py) is what the generic one shows.
// All strengths are estimates, judged by eye against the photographs listed in
// assets/blender/sr71_paint.py: a satin black that is dark grey in daylight and
// takes a soft sheen of sky at a glancing look, its gloss as uneven as its
// colour; ejector flaps of scaled, browned metal over corrugated liners; tyres
// silvered with aluminium. Stations here are the model's (sr71.py), metres
// ahead of its origin: -L.z - 3.3.
const CORR71 = 0.0737;   // the wing skins' corrugations, crest to crest (sr71_paint.py CORRUGATION)

// The wing's skins, corrugated fore and aft over its tanks; elsewhere broad, shallow swells between the frames.
fn waves71(L: vec3f, Nl: vec3f, px: f32) -> f32 {
  let yb = -L.z - 3.3;
  let ax = abs(L.x);
  let w = nz(L * vec3f(0.62, 0.62, 0.36) + 0.37).r;
  let swell = (w - 0.5) * 0.0016 * (1.0 - smoothstep(0.03, 0.10, px));
  let d_le = (4.2 - 1.732 * ax - yb) * 0.5;
  let on = step(abs(L.y + 0.1), 0.26) * smoothstep(0.7, 0.85, abs(Nl.y)) * max(step(1.80, ax) * step(ax, 3.20), step(5.05, ax))
    * smoothstep(0.50, 0.56, d_le) * step(-10.35 + 0.33 * max(ax - 4.95, 0.0), yb);
  let ridge = 0.0011 * cos(6.2831853 * ax / CORR71) * (1.0 - smoothstep(0.008, 0.026, px));
  return swell + on * ridge;
}

fn finish71(f0: Finish320, id: u32, pt: u32, L: vec3f, Nl: vec3f, mw: f32, px: f32) -> Finish320 {
  var f = f0;
  let yb = -L.z - 3.3;
  let ax = abs(L.x);
  if (id == M_SATIN && (pt == P_HORNET || (pt == 0u && ax > 2.6 && L.y > 0.4))) {
    // The paint (and the fins' inner faces, which have no picture).
    let broad = nz(vec3f(L.x * 0.07, L.y * 0.2, L.z * 0.05));
    let mid = nz(vec3f(L.x * 0.37, L.y * 0.45, L.z * 0.19));
    let streak = nz(vec3f(L.x * 2.3, L.y * 2.3, L.z * 0.13));
    let fine = nz(vec3f(L.x * 7.0, L.y * 7.0, L.z * 2.6));
    let near = 1.0 - smoothstep(0.004, 0.02, px);
    f.c *= 1.0 + (broad.r - 0.5) * 0.16 + (mid.g - 0.5) * 0.10 + (streak.b - 0.5) * 0.14 + (fine.r - 0.5) * 0.12 * near;
    if (pt == 0u && ax > 3.0) {
      // The fins' inner faces have no picture: their seams, and each skin its own black.
      let fu = (L.y - 0.66) / 2.68;
      let ff = (6.40 + 2.80 * fu + yb) / -max(5.00 - 2.80 * fu, 0.5);
      let bay = step(0.13, ff) + step(0.45, ff) + step(0.80, ff);
      let up = (L.y + 0.37 * bay) / 0.92;
      f.c *= 0.94 + 0.12 * hash2(vec2f(bay + 7.0 * step(0.0, L.x), floor(up)));
      let w = max(0.006, px * 0.8);
      let d = min(min(min(abs(ff - 0.13), abs(ff - 0.45)), abs(ff - 0.80)) * (5.0 - 2.8 * fu), abs(fract(up + 0.5) - 0.5) * 0.92);
      f.c *= 1.0 - 0.35 * min(1.0, 0.012 / w) * (1.0 - smoothstep(0.0, w * 1.5, d));
    }
    let base = luma(f0.c);
    f.rough = 0.47 + (broad.g - 0.5) * 0.12 + (mid.b - 0.5) * 0.13 + (streak.r - 0.5) * 0.14 + (fine.g - 0.5) * 0.08 * near;
    // Fuel's wet streaks shine; the plastic wedges are a little flatter, chalk and stencils flatter still.
    f.rough += 0.08 * (1.0 - smoothstep(0.0165, 0.0215, base)) - 0.20 * (1.0 - smoothstep(0.0075, 0.0115, base)) + 0.14 * smoothstep(0.045, 0.09, base);
    f.rough = clamp(f.rough, 0.27, 0.72);
    f.metal = 0.0;
    f.spec_k = 1.0;
    return f;
  }
  if (id == M_EXHAUST) {
    let q = vec2f(ax - SR71_NOZZLE.x, L.y - SR71_NOZZLE.y);
    let a = atan2(q.y, q.x) / 0.4487990;   // 14 flaps
    let r = length(q);
    let t = fract(a);
    let h = hash2(vec2f(floor(a) + 31.0 * step(0.0, L.x), 5.0));
    let st = nz(vec3f(a * 1.9, 0.37, L.z * 0.55));
    let grain = nz(L * 9.0).g;
    let s = sat((L.z - 7.415) / 1.135);     // along the flaps: 0 at the hinge, 1 at the lip
    if (mw < 0.5) {
      // The free-floating flaps: scaled brown-black, no two alike, streaked, rubbed bright along the lip.
      var c = mix(vec3f(0.044, 0.041, 0.039), vec3f(0.068, 0.060, 0.053), smoothstep(0.1, 0.9, s + (st.g - 0.5) * 0.7));
      c = mix(c, vec3f(0.075, 0.078, 0.090), 0.45 * smoothstep(0.55, 0.75, st.b) * smoothstep(0.3, 0.8, s));
      c *= (0.72 + 0.50 * h) * (0.62 + 0.74 * st.r) * (0.85 + 0.3 * grain);
      let near = 1.0 - smoothstep(0.004, 0.010, px);
      // Rows of rivets down each edge and across the hinge and the lip's doubler.
      let across = min(t, 1.0 - t) * 0.4487990 * r;
      let ra = rivets(L.z, across - 0.035, 0.045, 0.0065) + rivets(a * 0.36, L.z - 7.47, 0.045, 0.0065) + rivets(a * 0.36, L.z - 8.40, 0.045, 0.0065);
      c *= 1.0 + 0.7 * min(ra, 1.0) * near;
      c *= 1.0 - 0.35 * near * exp(-pow((L.z - 8.36) / 0.006, 2.0));
      c = mix(c, vec3f(0.23, 0.205, 0.18), smoothstep(0.965, 0.995, s) * 0.75);
      f.c = c;
      f.metal = 0.45;
      f.rough = 0.44 + 0.22 * st.r;
      return f;
    }
    if (mw < 1.5) {
      let corr = 0.5 + 0.5 * cos(6.2831853 * t * 9.0);
      let ccut = 1.0 - smoothstep(0.008, 0.03, px);
      if (L.z > 7.5) {
        // The flaps' liners: corrugated, bronze to grey, sooted toward the throat.
        var c = mix(vec3f(0.128, 0.108, 0.088), vec3f(0.102, 0.098, 0.095), smoothstep(0.3, 0.7, st.g));
        c *= (0.70 + 0.5 * h) * (0.50 + 0.85 * st.r) * mix(0.72, 0.42 + 0.60 * corr, ccut);
        c = mix(vec3f(0.028, 0.025, 0.023), c, smoothstep(7.50, 7.95, L.z));
        f.c = c;
        f.metal = 0.35;
        f.rough = 0.55;
        return f;
      }
      // The afterburner's liner: pale ceramic, scorched, pricked with cooling holes in rings.
      var c = mix(vec3f(0.190, 0.168, 0.140), vec3f(0.105, 0.090, 0.075), smoothstep(0.35, 0.65, st.g));
      c *= 0.55 + 0.75 * st.r;
      let g = vec2f(a * 9.0, L.z / 0.05);
      let hole = 1.0 - smoothstep(0.16, 0.26, length(fract(vec2f(g.x + 0.5 * floor(g.y), g.y)) - 0.5));
      c *= 1.0 - 0.6 * hole * (1.0 - smoothstep(0.004, 0.012, px));
      f.c = c * smoothstep(5.45, 6.4, L.z);
      f.metal = 0.1;
      f.rough = 0.7;
      return f;
    }
    // The flame holder's rings, pale and burnt; the seals behind the flaps' gaps, black.
    f.c = select(vec3f(0.36, 0.32, 0.26) * (0.6 + 0.6 * nz(L * 5.0).r), vec3f(0.018, 0.016, 0.015), r > 0.6);
    f.metal = 0.1;
    f.rough = 0.65;
    return f;
  }
  if (id == M_STEEL && mw > 1.5 && L.z > 5.0) {
    // The ejector's throat and its flaps' edges.
    let st = nz(vec3f(L.x * 5.0, L.y * 5.0, L.z));
    f.c = mix(vec3f(0.185, 0.160, 0.138), vec3f(0.075, 0.066, 0.060), smoothstep(0.35, 0.7, st.r));
    f.metal = 0.6;
    f.rough = 0.45 + 0.2 * st.g;
    return f;
  }
  if (id == M_BLACK && ax > 2.6) {
    // The ducts, dark a hand's breadth in.
    f.c *= 0.5;
    f.spec_k = 0.12;
    return f;
  }
  if (id == M_RUBBER && L.y < -0.2) {
    // Tyres: the sides silvered, scuffed and brown with brake dust; the treads worn grey.
    let n = nz(L * 3.1);
    let m = nz(L * 13.0);
    let silver = smoothstep(0.12, 0.22, luma(f0.c));
    f.c *= mix(0.75 + 0.6 * m.r, (0.62 + 0.45 * n.g) * (0.80 + 0.35 * m.g), silver);
    f.c = mix(f.c, vec3f(0.060, 0.052, 0.045), silver * smoothstep(0.52, 0.80, n.r * 0.6 + m.b * 0.45) * 0.7);
    f.metal = 0.35 * silver;
    f.rough = mix(0.82, 0.50 + 0.2 * m.r, silver);
    return f;
  }
  if (id == M_PAINT && pt == 0u && (L.y < -0.3 || ax > 1.0)) {
    // The gear's grey enamel, the wells and the doors' insides: dulled, streaked with grease and dust.
    let n = nz(L * vec3f(2.3, 0.8, 2.3));
    let m = nz(L * 9.0);
    let dirt = smoothstep(0.42, 0.80, n.r * 0.65 + m.g * 0.40);
    f.c = mix(f.c * (0.82 + 0.28 * n.b), f.c * vec3f(0.36, 0.32, 0.28), dirt * 0.7);
    f.rough = 0.40 + 0.28 * dirt + 0.08 * m.r;
  }
  return f;
}
