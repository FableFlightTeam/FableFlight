// Concorde's finishes (kind 6, aircraft/concorde): appended to plane.wgsl after
// skinb2.wgsl (render.rs), called from it in the type's specialised shader only;
// the baked paint (assets/blender/concorde_paint.py) is what the generic one
// shows. All strengths are estimates, judged by eye against the photographs
// listed in assets/blender/concorde.py: a clean gloss white over smooth machined
// skins, duller and creamier underneath; bare, heat-browned steel round the
// engines; aluminium-painted legs. st: station, metres ahead of the datum.
const CONC_WINDOW = vec4f(0.45, 0.085, 0.065, 0.50);  // height, half length, half height, pitch
const CONC_NAC = vec4f(4.0, 6.86, -1.40, 13.40);       // the engine bays' bare doors: |x| from, to; below; aft of

// The skins between their frames and stringers: hardly any waviness (they are
// machined from thick plate), just enough to break up a reflection.
fn waves_concorde(L: vec3f, px: f32) -> f32 {
  let a = nz(L * vec3f(0.42, 0.42, 0.23) + 0.31).r - 0.5;
  let b = nz(L * vec3f(1.7, 1.7, 0.9) + 0.77).g - 0.5;
  return (a * 0.0016 + b * 0.00022) * (1.0 - smoothstep(0.05, 0.16, px));
}

fn conc_nacelle(L: vec3f) -> f32 {
  let ax = abs(L.x);
  return step(CONC_NAC.x, ax) * step(ax, CONC_NAC.y) * step(L.y, CONC_NAC.z) * step(CONC_NAC.w, L.z);
}

// How deep inside a cabin window a point of the fuselage's side is (m; negative outside).
fn conc_window(L: vec3f, Nl: vec3f) -> f32 {
  let st = -L.z;
  if (abs(L.x) > 1.5 || abs(Nl.x) < 0.7 || L.y < 0.2 || L.y > 0.7) { return -1.0; }
  // two rows, the middle door between them
  let row = select(vec2f(3.65, 25.0), vec2f(18.30, 25.0), st > 4.6);
  let k = clamp(floor((row.x - st) / CONC_WINDOW.w + 0.5), 0.0, row.y);
  let q = abs(vec2f(st - (row.x - k * CONC_WINDOW.w), L.y - CONC_WINDOW.x)) - CONC_WINDOW.yz + 0.04;
  return 0.04 - (length(max(q, vec2f(0.0))) + min(max(q.x, q.y), 0.0));
}

fn finish_concorde(f0: Finish320, id: u32, pt: u32, L: vec3f, Nl: vec3f, mw: f32, px: f32) -> Finish320 {
  var f = f0;
  let broad = nz(vec3f(L.x * 0.05, L.y * 0.16, L.z * 0.045) + 0.13);
  let mid = nz(vec3f(L.x * 0.33, L.y * 0.4, L.z * 0.15));
  let fine = nz(vec3f(L.x * 3.1, L.y * 3.1, L.z * 0.5));
  if (id == M_SATIN && pt == P_HORNET) {
    let under = sat(-Nl.y);
    if (conc_nacelle(L) > 0.5) {
      // The engine bays' doors: bare steel and titanium, browned by the heat, streaked aft.
      let s = sat((L.z - CONC_NAC.w) / 4.1);
      let st = nz(vec3f(L.x * 2.6, L.y * 2.6, L.z * 0.40));
      let bay = hash2(vec2f(floor((L.z - 13.4) / 0.82), floor(abs(L.x) / 0.45) + 9.0 * floor(L.y / 0.5)));
      f.c = mix(vec3f(0.215, 0.205, 0.195), vec3f(0.150, 0.120, 0.095), smoothstep(0.1, 0.9, s + 0.35 * (st.r - 0.5)));
      f.c = mix(f.c, vec3f(0.120, 0.122, 0.140), 0.35 * smoothstep(0.55, 0.8, st.g));
      f.c *= (0.72 + 0.5 * st.b) * (0.86 + 0.28 * bay) * (0.45 + 1.1 * min(luma(f0.c) / 0.16, 1.0) * 0.5);
      f.metal = 0.55;
      f.rough = 0.46 + 0.16 * st.g + 0.10 * (bay - 0.5);
      f.spec_k = 1.0;
      return f;
    }
    // The paint: its shade drifts over metres (the sun on the crown, dirt below).
    let tone = (broad.r - 0.5) * 0.085 + (mid.g - 0.5) * 0.045 + (fine.b - 0.5) * 0.020;
    f.c *= 1.0 + tone;
    f.c *= mix(vec3f(1.0), vec3f(1.0, 0.990, 0.970), 0.4 * under + 0.4 * broad.g * under);
    f.rough = clamp(0.24 + 0.10 * (mid.b - 0.5) + 0.16 * under + 0.10 * (broad.b - 0.5), 0.16, 0.5);
    f.spec_k = 1.0;
    let w = conc_window(L, Nl);
    if (w > -0.03) {
      // A cabin window: a dark pane of glass set just inside a bright metal ring.
      let e = max(px, 0.0015);
      let glass = smoothstep(-e, e, w - 0.004) * (1.0 - smoothstep(0.02, 0.05, px));
      let gap = (1.0 - smoothstep(0.003, 0.003 + e, abs(w - 0.002))) * min(1.0, 0.006 / e);
      f.c = mix(f.c, vec3f(0.012, 0.014, 0.018) + 0.02 * smoothstep(0.03, 0.065, w) * mid.r, glass);
      f.c *= 1.0 - 0.55 * gap;
      f.rough = mix(f.rough, 0.06, glass);
    }
    return f;
  }
  if (id == M_EXHAUST) {
    let nzl = nozzle_at(L);
    let q = vec2f(abs(L.x) - nzl.x, L.y - nzl.y);
    let s = sat((L.z - nzl.z + 1.4) / 1.4);
    let st = mix(nz(vec3f(atan2(q.y, q.x) * 2.2, 0.4 + nzl.x, L.z * 0.55)), nz(L * 1.3), 0.5);
    if (u32(mw + 0.5) == 0u) {
      // The buckets: stainless honeycomb, straw to brown, blued and sooted toward the lip.
      f.c = mix(vec3f(0.330, 0.320, 0.310), vec3f(0.245, 0.215, 0.185), smoothstep(0.10, 0.60, s + 0.5 * (st.r - 0.5)));
      f.c = mix(f.c, vec3f(0.150, 0.150, 0.165), 0.60 * smoothstep(0.50, 0.85, s + 0.4 * (st.g - 0.5)));
      f.c = mix(f.c, vec3f(0.030, 0.028, 0.026), 0.75 * smoothstep(0.88, 1.0, s));
      f.c *= 0.78 + 0.40 * st.b;
      // riveted edge members, a line each
      let j = min(abs(L.z - 17.72), min(abs(L.z - 18.28), abs(L.z - 18.60)));
      f.c *= 1.0 - 0.45 * (1.0 - smoothstep(0.006, 0.006 + 1.5 * px, j)) * min(1.0, 0.012 / max(px, 0.001));
      f.metal = 0.80;
      f.rough = 0.38 + 0.22 * st.g;
    } else if (u32(mw + 0.5) == 1u) {
      // Inside them: grey-brown under the soot, in streaks.
      f.c = mix(vec3f(0.070, 0.066, 0.062), vec3f(0.024, 0.023, 0.022), smoothstep(0.25, 0.75, st.r + 0.5 * (1.0 - s))) * (0.85 + 0.3 * st.g);
      f.metal = 0.45;
      f.rough = 0.62;
    }
    return f;
  }
  if (cabin_box(L) > 0.5) { return f; }
  if (id == M_RUBBER) {
    let r = nz(L * 5.0);
    f.c = mix(vec3f(0.016, 0.016, 0.017), vec3f(0.060, 0.056, 0.050), 0.45 * r.g);
    f.rough = 0.78 + 0.12 * r.r;
    f.spec_k = 0.6;
    return f;
  }
  if (id == M_PAINT && pt == 0u) {
    let g = nz(vec3f(L.x * 3.3, L.y * 1.6, L.z * 3.3));
    let h = nz(L * 11.0);
    let dirt = smoothstep(0.50, 0.85, g.r * 0.7 + h.g * 0.35);
    let y = luma(f0.c);
    if (L.z > 6.0 && L.z < 12.5 && abs(L.x) > 3.9) {
      // Inside the intakes: white, dulled and streaked further in.
      f.c *= mix(vec3f(1.0), vec3f(0.42, 0.40, 0.37), smoothstep(7.8, 11.0, L.z)) * (0.90 + 0.15 * g.g);
      f.rough = 0.35;
      return f;
    }
    if (y > 0.25 && y < 0.52 && L.y < -1.0) {
      // The legs and the wheels' rims: aluminium paint, oily and dusty in the corners.
      f.c = mix(f.c, f.c * vec3f(0.40, 0.35, 0.29), dirt * 0.65) * (0.86 + 0.25 * h.b);
      f.metal = 0.35 * (1.0 - dirt);
      f.rough = 0.34 + 0.32 * dirt;
      return f;
    }
    f.c = mix(f.c, f.c * vec3f(0.55, 0.49, 0.41), dirt * 0.45);
    f.rough = 0.42 + 0.2 * dirt;
  }
  return f;
}

// The gloss over the white: full on the washed upper skin, dulled underneath.
fn coat_concorde(f: Finish320, Nl: vec3f) -> f32 { return (1.0 - f.metal) * mix(0.95, 0.40, sat(-Nl.y * 1.3)); }
