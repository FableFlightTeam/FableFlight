// The Northrop Grumman B-2A's finishes (kind 14, aircraft/b2): appended to
// plane.wgsl after skinc130.wgsl (render.rs), called from it in the type's
// specialised shader only; the baked paint (assets/blender/b2_paint.py) is what
// the generic one shows. All strengths are estimates, judged by eye against the
// photographs listed in assets/blender/b2_paint.py: a satin dark grey, soft and
// dull seen square on and bright with sky at a glancing look, no two panels
// quite alike, and heat-stained liners in the exhaust troughs. ya: metres aft
// of the nose; the constants are b2.py's.
const B2_NOSE = 10.0;
const B2_TAN = 0.6494076;
const B2_XN = 4.10;                                 // the nacelles' middles
const B2_TROUGH = vec4f(1.22, 15.35, 2.70, 0.40);   // half width, head, length, depth at the head

// How deep the trough's floor lies at a station (m).
fn b2_trough(ya: f32) -> f32 {
  let t = sat((ya - B2_TROUGH.y) / B2_TROUGH.z);
  return B2_TROUGH.w * pow(1.0 - t, 1.15);
}

fn finish_b2(f0: Finish320, id: u32, pt: u32, L: vec3f, Nl: vec3f, mw: f32, px: f32) -> Finish320 {
  var f = f0;
  let ya = L.z + B2_NOSE;
  let ax = abs(L.x);
  if (id == M_SATIN && pt == P_HORNET) {
    // The coating: its shade and its sheen drift over metres, a little more from
    // spray pass to spray pass; streaked faintly aft.
    let broad = nz(vec3f(L.x * 0.055, L.y * 0.2, L.z * 0.055));
    let mid = nz(vec3f(L.x * 0.31, L.y * 0.4, L.z * 0.17));
    let fine = nz(vec3f(L.x * 2.6, L.y * 2.0, L.z * 0.45));
    let tone = (broad.r - 0.5) * 0.30 + (mid.g - 0.5) * 0.16 + (fine.b - 0.5) * 0.07;
    f.c *= 1.0 + tone;
    let base = luma(f0.c);
    // Tape and sanded repairs (lighter in the paint) flatter, fresh coating glossier.
    f.rough = 0.44 + (broad.g - 0.5) * 0.20 + (mid.b - 0.5) * 0.14 + (fine.r - 0.5) * 0.06 + clamp((base - 0.070) * 3.0, -0.08, 0.14);
    // The leading edge's strip is smoother.
    let d = ya - B2_TAN * ax;
    f.rough -= 0.07 * (1.0 - smoothstep(0.55, 0.62, d));
    f.spec_k = 1.0;
    // (White stencils are flat paint.)
    f.rough = mix(f.rough, 0.6, smoothstep(0.12, 0.2, base));
    if (mw > 2.5) {
      // The exhaust trough: heat-resistant liners in strips fore and aft, sooted
      // dark behind the slot, straw to brown and a little blue further back.
      let u = sat((ya - B2_TROUGH.y) / B2_TROUGH.z);
      let k = smoothstep(0.004, 0.05, b2_trough(ya));
      let x = (L.x - sign(L.x) * B2_XN) * sign(L.x);
      let st = nz(vec3f(L.x * 1.7, 0.31, ya * 0.16));
      let st2 = nz(vec3f(L.x * 6.5, 0.73, ya * 0.35));
      var c = mix(vec3f(0.030, 0.028, 0.027), vec3f(0.086, 0.075, 0.064), smoothstep(0.02, 0.75, u + (st.r - 0.5) * 0.5));
      c = mix(c, vec3f(0.066, 0.069, 0.078), smoothstep(0.55, 0.95, u + (st.g - 0.5) * 0.7) * 0.7);
      c *= 0.72 + 0.35 * st2.r + 0.25 * st.b;
      // Its strips' joints and the rows across, a darker line each.
      let w = max(0.006, px * 0.8);
      let fade = min(1.0, 0.012 / w);
      let jx = abs(fract(x / 0.348 + 0.5) - 0.5) * 0.348;
      let jz = abs(fract((ya - B2_TROUGH.y) / 0.62 + 0.03) - 0.5) * 0.62;
      let strip_ = hash2(vec2f(floor(x / 0.348 + 0.5), sign(L.x)));
      c *= 0.88 + 0.24 * strip_;
      c *= 1.0 - 0.6 * fade * max(1.0 - smoothstep(0.0, w * 1.5, jx), 1.0 - smoothstep(0.0, w * 1.5, 0.31 - jz));
      // (Its upright sides see the trough, not the ground that the sky's
      // mirror picture would put in them.)
      let open = mix(0.35, 1.0, smoothstep(0.15, 0.7, Nl.y));
      c *= open;
      f.spec_k = mix(1.0, open * open, k);
      f.c = mix(f.c, c, k);
      f.rough = mix(f.rough, 0.46 + 0.2 * st2.g, k);
      f.metal = 0.25 * k;
    }
    return f;
  }
  if (id == M_SATIN && pt == 0u) {
    // Lips, frames and the inlets' doors: the same coating.
    f.rough = 0.46 + 0.10 * (nz(L * 1.3).g - 0.5);
    f.c *= 0.94 + 0.12 * nz(L * 2.1).r;
    // (Inside the inlets' lips: facing in and down, they see the duct.)
    if (abs(ax - B2_XN) < 1.7 && L.y > 0.4 && ya < 8.2) {
      let open = mix(0.18, 1.0, smoothstep(-0.05, 0.35, Nl.y));
      f.c *= open;
      f.spec_k = open * open;
    }
    return f;
  }
  if (id == M_EXHAUST) {
    // The slot's lip and the pipes behind it: scaled, heat-browned metal going to soot.
    let deep = sat((B2_TROUGH.y - ya) / 0.7);
    let st = nz(vec3f(L.x * 5.0, L.y * 5.0, ya * 0.6));
    f.c = mix(vec3f(0.060, 0.052, 0.045), vec3f(0.016, 0.0145, 0.014), sqrt(deep)) * (0.7 + 0.6 * st.r);
    f.rough = mix(0.45, 0.85, deep);
    f.metal = 0.35 * (1.0 - deep);
    f.c *= mix(0.4, 1.0, smoothstep(0.1, 0.7, Nl.y));
    f.spec_k = mix(0.12, 1.0, smoothstep(0.1, 0.7, Nl.y));
    return f;
  }
  if (id == M_BLACK && abs(L.x) > 2.0) {
    f.rough = 0.62;
    f.spec_k = 0.5;
    // (The ducts, dark a hand's breadth in.)
    if (abs(ax - B2_XN) < 1.7 && L.y > 0.2) {
      f.c *= 0.45;
      f.spec_k = 0.06;
    }
    return f;
  }
  // (Below the cockpit's floor: the flight deck's own paint is left alone.)
  if (id == M_PAINT && pt == 0u && L.y < 0.53) {
    // The landing gear's, wells' and doors' white: glossy, dulled and
    // yellowed a little, grime in patches and streaks.
    let g = nz(vec3f(L.x * 2.3, L.y * 0.9, L.z * 2.3));
    let h = nz(L * 9.0);
    let dirt = smoothstep(0.50, 0.85, g.r * 0.7 + h.g * 0.35);
    f.c = f.c * vec3f(1.0, 0.985, 0.94) * (0.88 + 0.16 * g.b);
    f.c = mix(f.c, f.c * vec3f(0.50, 0.45, 0.38), dirt * 0.45);
    f.rough = 0.30 + 0.30 * dirt + 0.08 * h.r;
  }
  return f;
}
