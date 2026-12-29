// The Robin DR 400/180's skin: its paint schemes, wear, the relief of its wood,
// fabric and glass-fibre surfaces, and the finish of its metal, rubber and
// perspex. Appended to plane.wgsl after skin747.wgsl (render.rs), called from it
// for kind 8. The finish (`finish_dr400`) is compiled only into the shader
// specialised to the type. Laid out from the photographs listed in dr400/mod.rs.
// The design frame of dr400/mod.rs is 0.55 m ahead of the body frame the
// arguments `Lb` are in; `uv` is in the design frame.

const DR_DZ = vec3f(0.0, 0.0, 0.55);

// The two cooling-air openings in the nose bowl, either side of the spinner
// (dr400::INLET, keep in step): negative inside, where the skin is cut away.
fn inlet_dr400(L: vec3f) -> f32 {
  if (L.z > -1.62) { return 1.0; }
  let q = vec2f((abs(L.x) - 0.262) / 0.105, (L.y + 0.055) / 0.095);
  let q2 = q * q;
  return (sqrt(sqrt(dot(q2, q2))) - 1.0) * 0.1;
}

// The wing's plan and where its chord plane lies, at a distance ax from the
// centreline (dr400::wing_sect): x the leading edge's z, y the chord, z the
// height of the chord plane, w the station along the span.
fn wing_dr400(ax: f32) -> vec4f {
  let out = max(ax - 2.63, 0.0);
  let s = 2.63 + out / 0.96908;
  let t = sat((s - 2.63) / 1.78);
  let g = 0.42 * pow(1.0 - sat((ax - 0.56) / 0.78), 1.15);
  return vec4f(-1.0 + 0.29 * t - g, 1.71 - 0.78 * t + g, -0.66 + out * 0.25458, select(ax, s, ax > 2.63));
}

// Coverage of the walkway on the top of a wing root (body frame; 0 off it).
fn walkway_dr400(Lb: vec3f, aa: f32) -> f32 {
  let L = Lb - DR_DZ;
  let ax = abs(L.x);
  let xc = (L.z + 1.0) / 1.71;
  if (ax < 0.59 || ax > 0.98 || xc < 0.05 || xc > 0.80 || L.y < -0.66 - 0.0895 * xc) { return 0.0; }
  let e = min(min(ax - 0.645, 0.945 - ax), min(xc - 0.10, 0.74 - xc) * 1.71);
  return smoothstep(-aa, aa, e);
}

// The scheme: the maker's of the 1980s and 90s, in outline. The top of the
// cowl and the canopy's apron in the main colour, two stripes along the
// sides that sweep up into the fin with a broad band ahead of them, the
// wing's leading edge in the main colour. No registration; the four colour
// sets (dr400::LIVERIES) are made up.
const ROBIN_BLUE = vec3f(0.012, 0.045, 0.20);
const ROBIN_RED = vec3f(0.42, 0.02, 0.015);
fn band_dr400(x: f32, a: f32, b: f32, aa: f32) -> f32 {
  return smoothstep(a - aa, a + aa, x) * smoothstep(b + aa, b - aa, x);
}
fn livery_dr400(Lb: vec3f, aa: f32, pt: u32) -> vec3f {
  let L = Lb - DR_DZ;
  let picked = livery_style() > 0u;
  let line_c = select(ROBIN_BLUE, PT.a.rgb, picked);
  let pin_c = select(ROBIN_RED, PT.b.rgb, picked);
  let tip_c = select(ROBIN_RED, PT.c.rgb, picked);
  let body_c = select(WHITE_PAINT, PT.d.rgb, picked);
  let ax = abs(L.x);
  if (pt == P_WING || (pt == P_CTRL && ax > 0.55 && L.z < 1.5)) {
    let wk = walkway_dr400(Lb, aa) * select(0.0, 1.0, pt == P_WING);
    let w = wing_dr400(ax);
    let d = L.z - w.x;
    // The leading edge, further back on top than underneath.
    let reach = select(0.055, 0.125, L.y > w.z - 0.052 * d);
    var c = mix(body_c, line_c, smoothstep(reach + aa, reach - aa, d) * select(0.0, 1.0, pt == P_WING));
    c = mix(c, tip_c, smoothstep(4.235 - aa, 4.235 + aa, w.w));
    let worn = smoothstep(0.50, 0.85, nz(L * vec3f(9.0, 9.0, 3.0)).g) * 0.6;
    return mix(c, mix(vec3f(0.024, 0.024, 0.026), vec3f(0.065, 0.062, 0.058), worn), wk);
  }
  if (L.z < -2.404) { return tip_c; }
  let fin = ax < 0.13 && L.z > 2.45 && (pt == P_TAIL || pt == P_CTRL || L.y > 0.10);
  if (!fin && (ax > 0.62 || L.y < -0.60 || (pt != P_FUSE && pt != P_COWL && pt != 0u))) { return body_c; }
  var c = body_c;
  // The stripes follow the edge of a corner: along the side, then up the fin.
  let y0 = -0.150 + 0.022 * max(L.z - 0.6, 0.0);
  let a = L.y - y0;
  let b = (3.66 + 0.83 * L.y - L.z) * 0.77;
  let h = sat(0.5 + 0.5 * (b - a) / 0.16);
  let g = mix(b, a, h) - 0.16 * h * (1.0 - h);
  let stop_ = smoothstep(-2.372 - aa, -2.372 + aa, L.z);
  c = mix(c, pin_c, band_dr400(g, 0.0, 0.040, aa) * stop_);
  c = mix(c, line_c, band_dr400(g, -0.062, -0.018, aa) * stop_);
  // The top of the cowl, the canopy's apron, the bar behind the windows.
  if (L.z < -0.80) { c = mix(c, line_c, smoothstep(-aa, aa, L.y + 0.022)); }
  if (L.z > 0.70 && !fin) { c = mix(c, line_c, band_dr400(a, 0.066, 0.128, aa) * band_dr400(L.z + 0.9 * a, 0.90, 2.75, aa)); }
  // The broad band up the fin and rudder.
  if (fin) { c = mix(c, line_c, band_dr400(b, 0.085, 0.300, aa) * smoothstep(0.02 - aa, 0.02 + aa, L.y - 0.03)); }
  return c;
}

// Wear: exhaust soot and oil under the belly behind the cowl's outlet and the
// tail pipe, dust thrown up on the wheel fairings, scuffs where shoes go,
// avgas under the fillers. (colour, extra roughness)
fn weather_dr400(Lb: vec3f, N: vec3f, base: vec3f, belly: f32) -> vec4f {
  let L = Lb - DR_DZ;
  var c = base;
  let ax = abs(L.x);
  var rough = 0.05 * belly;
  if (L.y < -0.45 && L.z > -1.75 && L.z < 3.2 && ax < 0.62) {
    let streak = nz(vec3f(L.x * 9.0, L.y * 5.0, L.z * 0.4)).r;
    let d = L.z + 0.55;
    let sp = 0.06 + max(d, 0.0) * 0.07;
    let off = (L.x + 0.06) / sp;
    var soot = exp(-off * off) * exp(-max(d, 0.0) / 1.4) * smoothstep(-0.10, 0.10, d);
    soot = soot * sat(belly * 1.6) * (0.35 + 0.8 * streak);
    c = mix(c, vec3f(0.045, 0.040, 0.034), sat(soot * 0.9));
    let o2 = L.x / 0.16;
    let oil = exp(-o2 * o2) * exp(-(L.z + 1.75) / 1.1) * (0.3 + 0.8 * streak) * sat(belly * 1.6);
    c = mix(c, c * vec3f(0.52, 0.42, 0.28), sat(oil * 0.75));
    rough += 0.15 * soot;
  }
  if (L.y < -0.80) {
    // The wheel fairings and legs: road dust and grass juice behind and below the tyres.
    let m = nz(vec3f(L.x * 6.0, L.y * 9.0, L.z * 2.2));
    let low = smoothstep(-0.95, -1.16, L.y);
    c = mix(c, c * vec3f(0.55, 0.50, 0.40), sat(low * (0.18 + 0.75 * smoothstep(0.45, 0.8, m.g))) * 0.6);
    rough += 0.2 * low * m.g;
  }
  if (L.y > -0.78 && L.y < -0.35 && ax > 0.5 && ax < 1.05 && L.z > -0.9 && L.z < 0.95) {
    let scuff = smoothstep(0.55, 0.9, nz(L * vec3f(5.0, 5.0, 2.0)).g) * sat(N.y * 2.0);
    c = mix(c, c * vec3f(0.78, 0.76, 0.72), scuff * 0.5);
  }
  let fl = length(vec2f(ax - 1.2, L.z + 0.49));
  if (fl < 0.35 && L.y > -0.66 && L.y < -0.4) {
    let f = exp(-fl / 0.08) * (0.4 + 0.6 * nz(vec3f(L.x * 14.0, 0.0, L.z * 14.0)).r) * smoothstep(0.04, 0.05, fl);
    c = mix(c, c * vec3f(0.80, 0.86, 0.96), sat(f));
  }
  return vec4f(c, rough);
}

// ---------------------------------------------------------------- relief
// Wood under doped fabric: plywood ahead of the spar, bare fabric shrunk over
// the ribs behind it, every rib under a tape; a glass-fibre cowling and wheel
// fairings in pieces held by screws. No rivets.

// Fabric over ribs `pitch` apart from s0 along s, from chord distance x0 to x1
// (m): (height, tone of the tapes' edges, how far down in the sag 0..1).
fn fabric_dr400(s: f32, x: f32, s0: f32, pitch: f32, x0: f32, x1: f32, sag: f32, px: f32) -> vec3f {
  if (x < x0 || x > x1) { return vec3f(0.0); }
  let d = (fract((s - s0) / pitch + 0.5) - 0.5) * pitch;
  let f = (x - x0) / max(x1 - x0, 1e-3);
  // Full depth soon behind the spar, nothing at the trailing edge's strip.
  let env = smoothstep(0.0, 0.18, f) * smoothstep(1.0, 0.72, f);
  // Tight over the rib, a shallow catenary between: sharper at the ribs than a cosine.
  let u = abs(d) / (0.5 * pitch);
  let low = 1.0 - (1.0 - u) * (1.0 - u);
  let fade = 1.0 - smoothstep(0.05, 0.16, px);
  let near = 1.0 - smoothstep(0.0015, 0.0060, px);
  let hw = 0.017;
  let tape = smoothstep(hw + max(px, 0.0008), hw - max(px, 0.0008), abs(d)) * near;
  let stitch = line(fract(x / 0.065) - 0.5, 0.06) * line(d, 0.004) * (1.0 - smoothstep(0.0005, 0.002, px));
  let h = -sag * env * low * fade + 0.00035 * tape + 0.00025 * stitch;
  let tone = 0.30 * line(abs(d) - hw, max(px, 0.0012)) * near + 0.2 * stitch;
  return vec3f(h, tone, env * low);
}
fn chord_dr400(s: f32) -> f32 {
  let t = sat((s - 2.63) / 1.78);
  return 1.71 - 0.78 * t + 0.42 * pow(1.0 - sat((s - 0.56) / 0.78), 1.15);
}
fn relief_dr400(pt: u32, uv: vec2f, L: vec3f, px: f32) -> vec3f {
  var h = 0.0;
  var dirt = 0.0;
  let gw = max(0.0009, px * 0.9);
  let far = min(1.0, 0.0022 / gw);
  let ga = 0.0006 * far;
  // The slight unevenness of a hand-finished wooden airframe, under paint.
  h += 0.0010 * (nz(L * 1.25).r - 0.5) + 0.00022 * (nz(L * 4.3).g - 0.5);
  let weave = 1.0 - smoothstep(0.0003, 0.0012, px);
  switch pt {
    case 2u: { // wing
      let s = abs(uv.x);
      let x = abs(uv.y);
      let c = chord_dr400(s);
      if (s > 0.62 && s < 4.28) {
        let f = fabric_dr400(s, x, 0.45, 0.29, 0.31 * c, 0.985 * c, 0.0030, px);
        h += f.x;
        dirt += f.y;
        h += 0.000035 * weave * (sin(uv.x * 9000.0) + sin(uv.y * 9000.0)) * step(0.31 * c, x);
      }
      // The edge of the plywood along the spar, under its tape.
      let ds = x - 0.31 * c;
      h += 0.00030 * smoothstep(max(px, 0.003), -max(px, 0.003), ds);
      dirt += 0.35 * line(ds, gw * 1.5) * far;
      // The joint between the centre section and the outer panel.
      let dk = abs(s - 2.63) - 0.022;
      h -= ga * line(dk, gw);
      dirt += 0.8 * line(dk, gw * 1.6) * far;
      let dt = s - 4.26;
      h -= ga * line(dt, gw);
      dirt += 0.6 * line(dt, gw * 1.6) * far;
      if (uv.y > 0.0 && s > 0.60 && s < 0.98) {
        h += 0.0006 * nz(L * 180.0).r * (1.0 - smoothstep(0.0003, 0.0012, px)) * step(0.63, s) * step(s, 0.955);
      }
      if (uv.y < 0.0) {
        for (var i = 0; i < 2; i++) {
          let od = sd_rbox(vec2f(s - select(1.35, 3.30, i == 1), x - 0.62), vec2f(0.105, 0.085), 0.015);
          h -= ga * line(od, gw);
          dirt += line(od, gw * 1.6) * far;
        }
      }
    }
    case 3u: { // ailerons, flaps, tailplane, rudder: fabric over ribs
      let s = abs(uv.x);
      let tail = L.z > 2.5;
      let lead = select(-1.0, 0.24, tail);
      let f = fabric_dr400(s, abs(uv.y), select(0.45, 0.10, tail), select(0.29, 0.21, tail), lead, select(2.4, 0.94, tail && abs(L.x) > 0.13), select(0.0010, 0.0018, tail), px);
      h += f.x;
      dirt += f.y;
    }
    case 5u: { // fin: plywood ahead of its spar, fabric behind
      let f = fabric_dr400(uv.x, abs(uv.y), 0.05, 0.22, 0.28, 1.2, 0.0016, px);
      h += f.x;
      dirt += f.y;
    }
    case 1u: { // fuselage: plywood sides and stringered decking under fabric
      let z = uv.x;
      let ax = abs(L.x);
      if (z > 0.80) {
        // The frames show through the sides, the stringers through the decking.
        let u = abs(fract((z - 0.80) / 0.42 + 0.5) - 0.5) * 2.0;
        let side = smoothstep(3.5, 2.9, z) * (1.0 - smoothstep(0.05, 0.16, px));
        h -= 0.0016 * (1.0 - (1.0 - u) * (1.0 - u)) * side;
        if (L.y > 0.0) {
          let a = atan2(L.x, L.y + 0.18);
          let v = abs(fract(a / 0.42) - 0.5) * 2.0;
          h -= 0.0010 * (1.0 - v * v) * side;
        }
      }
      if (z > 2.2 && z < 3.2 && ax > 0.1) {
        let d = length(vec2f(z - 2.65, L.y + 0.12)) - 0.055;
        h -= ga * 1.5 * line(d, gw);
        dirt += line(d, gw * 1.8) * far;
      }
      if (L.y < -0.6 && z > -0.3 && z < 0.4) {
        let od = sd_rbox(vec2f(z - 0.05, L.x), vec2f(0.22, 0.16), 0.02);
        h -= ga * 1.4 * line(od, gw);
        dirt += line(od, gw * 1.8) * far;
      }
      // The baggage door's outline on the left, the static port on both sides.
      if (L.x < -0.3 && z > 0.78 && z < 1.5) {
        let od = sd_rbox(vec2f(z - 1.12, L.y - 0.02), vec2f(0.21, 0.17), 0.05);
        h -= 0.0012 * line(od, max(0.0014, px * 0.9)) * far;
        dirt += line(od, gw * 2.0) * min(1.0, 0.0035 / gw);
      }
      if (z > 1.8 && z < 2.0) {
        let d = length(vec2f(z - 1.9, L.y + 0.05));
        dirt += smoothstep(0.010, 0.004, d) * 0.6;
      }
    }
    case 4u: { // cowling (and the gear fairings, glass fibre too)
      let z = L.z - 0.55;
      // Glass-fibre: a faint orange peel.
      h += 0.00003 * (nz(L * 60.0).r - 0.5) * (1.0 - smoothstep(0.001, 0.004, px));
      if (L.y > -0.72 && z < -1.45) {
        // The split between the upper and lower halves, the firewall edge.
        let split = select(1.0, L.y + 0.12, abs(L.x) > 0.15);
        for (var i = 0; i < 2; i++) {
          let e = select(split, z + 1.515, i == 1);
          h -= 0.0012 * line(e, max(0.0015, px * 0.9)) * far;
          dirt += line(e, gw * 1.8) * min(1.0, 0.0032 / gw);
        }
        if (L.y > 0.05) {
          // The oil door on top.
          let od = sd_rbox(vec2f(z + 1.86, L.x - 0.12), vec2f(0.10, 0.075), 0.02);
          h -= ga * 1.5 * line(od, gw);
          dirt += line(od, gw * 1.8) * far;
        }
      } else if (L.y < -0.80) {
        // The wheel fairings: halves joined down the middle, the tail cone's joint.
        let nose = abs(L.x) < 0.6;
        let zj = z - select(-0.195, -1.785, nose);
        let xj = abs(L.x) - select(1.30, 0.0, nose);
        let e = select(abs(xj), abs(zj), abs(zj) < abs(xj));
        h -= ga * 1.4 * line(e, gw);
        dirt += line(e, gw * 1.7) * far;
        // Its screws, painted over.
        let k = (fract(L.y / 0.055) - 0.5) * 0.055;
        let sc = length(vec2f(zj - 0.016, k)) - 0.0045;
        dirt += 0.8 * smoothstep(max(px, 0.0008), -max(px, 0.0008), sc) * min(1.0, 0.006 / max(px, 1e-4));
      }
    }
    case 6u: { // tyre tread: circumferential grooves
      var c = vec3f(sign(L.x) * 1.30, -1.08, 0.15);
      var r = 0.19;
      var g = vec2f(0.012, 0.034);
      if (abs(L.x) < 0.6) { c = vec3f(0.0, -1.105, -1.43); r = 0.165; g = vec2f(0.010, 0.028); }
      let ax = abs(L.x - c.x);
      let rad = length(L.yz - c.yz);
      if (rad > r * 0.9) {
        let gd = min(abs(ax - g.x), abs(ax - g.y));
        h -= 0.003 * line(gd, max(0.003, px));
        dirt += line(gd, max(0.004, px));
      }
    }
    default: {}
  }
  return vec3f(h, sat(dirt), 0.0);
}

// ---------------------------------------------------------------- finish
// Two-pack polyurethane over filled glass-fibre (deep gloss), and over doped
// fabric and plywood (a little softer); the clear gloss over it is lit as a
// layer of its own in the main shading, `spec_k` of it.
fn finish_dr400(f0: Finish320, id: u32, pt: u32, Lb: vec3f, Nl: vec3f, uv: vec2f, wear: f32, mw: f32, rel: vec3f, px: f32) -> Finish320 {
  var f = f0;
  let L = Lb - DR_DZ;
  if (id == M_PROP) {
    // The Sensenich's metal blades: grey enamel ahead, matt black behind, the
    // tips banded white, grey, white; the leading edge dressed bright.
    let r = uv.x;
    let n = nz(vec3f(r * 9.0, uv.y * 40.0, 0.3));
    let front = step(0.0, uv.y);
    f.c = mix(vec3f(0.016), vec3f(0.27, 0.275, 0.28) * (0.92 + 0.14 * n.g), front);
    let aa = max(px, 0.0008);
    let w = max(band_dr400(r, 0.795, 0.832, aa), smoothstep(0.868 - aa, 0.868 + aa, r));
    f.c = mix(f.c, vec3f(0.74, 0.74, 0.71), w);
    let ero = smoothstep(0.55, 0.95, wear) * smoothstep(0.35, 0.85, r) * smoothstep(0.30, 0.6, n.b + 0.2);
    f.c = mix(f.c, vec3f(0.52, 0.52, 0.53), ero);
    f.metal = 0.9 * ero;
    f.rough = mix(0.75, 0.30 + 0.10 * n.r, front);
    f.spec_k = mix(0.4, 1.0, front);
    return f;
  }
  if (id == M_EXHAUST) {
    // The silencer under the belly: mild steel, browned by heat, rust in its
    // hollows, sooted at the outlet.
    let n = nz(L * vec3f(14.0, 14.0, 6.0));
    let m = nz(L * 3.1);
    f.c = mix(vec3f(0.060, 0.050, 0.044), vec3f(0.150, 0.080, 0.045), smoothstep(0.42, 0.78, n.r * 0.7 + m.g * 0.4));
    f.c = mix(f.c, vec3f(0.16, 0.15, 0.145), 0.5 * smoothstep(0.62, 0.8, m.b));
    f.c = mix(f.c, vec3f(0.018), smoothstep(-0.52, -0.42, L.z));
    f.rough = 0.48 + 0.25 * n.g;
    f.metal = 0.45;
    return f;
  }
  if (id == M_RUBBER && L.y < -0.8) {
    f.c = mix(vec3f(0.019, 0.019, 0.020), vec3f(0.070, 0.064, 0.055), 0.25 * nz(L * 3.0).g + select(0.0, 0.25, pt == P_TREAD && rel.y < 0.3));
    f.rough = 0.82;
    return f;
  }
  if (id == M_SCREW && mw > 0.5 && mw < 1.5 && cabin_box(Lb) < 0.5) {
    // Screws painted over with the skin; far off they are lost in it.
    let far = smoothstep(0.0015, 0.0060, px);
    let skin = livery(Lb, px, P_FUSE);
    f.c = mix(skin * 0.75, skin, far);
    f.metal = 0.0;
    f.rough = 0.35;
    return f;
  }
  if (id != M_LIVERY) { return f; }
  let n = nz(L * 0.9);
  let g = nz(L * 7.0);
  // Glass-fibre: the cowling and wheel fairings, the canopy's roof (pattern 0);
  // the rest fabric over plywood or ribs.
  let gfrp = select(0.0, 1.0, pt == P_COWL || pt == 0u);
  // Resprayed parts and years of sun: each piece of the aeroplane a shade its own.
  var part = 3.0;
  if (pt == P_WING) { part = 5.0 + step(2.63, abs(uv.x)) + sign(L.x) * 3.0; }
  if (pt == P_COWL) { part = 11.0 + step(-0.12, L.y) + select(0.0, 3.0 + sign(L.x), L.y < -0.72); }
  if (pt == P_CTRL) { part = 21.0 + sign(L.x) + step(2.5, L.z) * 4.0; }
  if (pt == P_TAIL) { part = 31.0; }
  let tone = fract(sin(part * 12.9898) * 43758.547);
  f.c *= 0.965 + 0.04 * tone + 0.03 * (n.r - 0.5);
  f.rough = 0.27 + 0.07 * n.g + 0.05 * g.r * (1.0 - gfrp) + 0.06 * sat(Nl.y) + (f0.rough - 0.17) * 0.5;
  // Where the fabric lies on nothing the light comes through a little and the
  // paint has gone dull; over each rib and the plywood it is fuller.
  if (pt == P_WING) {
    let s = abs(uv.x);
    let c = chord_dr400(s);
    if (s > 0.62 && s < 4.28) {
      let fb = fabric_dr400(s, abs(uv.y), 0.45, 0.29, 0.31 * c, 0.985 * c, 0.0, px);
      f.c *= 1.0 - 0.035 * fb.z;
    }
  }
  let seam = sat(rel.y);
  f.c *= 1.0 - 0.45 * seam;
  let wk = select(0.0, walkway_dr400(Lb, px), pt == P_WING);
  f.rough = mix(f.rough, 0.88, wk);
  f.spec_k = mix(mix(0.80, 1.0, gfrp) * (1.0 - 0.85 * seam) * (1.0 - 0.35 * sat(f0.rough - 0.25)), 0.10, wk);
  f.metal = 0.0;
  return f;
}
