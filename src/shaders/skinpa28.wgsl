// The Piper Archer III's skin (kind 17, aircraft/pa28): its wear, the relief
// of its riveted aluminium and glassfibre, and the finish of its paint, metal,
// rubber. Appended to plane.wgsl after skindr400.wgsl (render.rs), called from
// it for kind 17 in the type's specialised shader only. Laid out from the
// photographs listed as [N] and [W] in pa28/mod.rs. Body frame; uv as
// pa28/mod.rs builds it (fuselage: station z, arc from the top; wing and
// tail: span station, signed chord distance).

// How metallic the paint is (PT.c.w).
fn pa28_metallic() -> f32 { return select(0.0, PT.c.w, livery_style() > 0u); }

// Exhaust soot from the stack under the cowl along the belly, oil mist from
// the breather, a tide mark round each fuel filler, scuffs on the wing walk's edges.
fn weather_pa28(L: vec3f, N: vec3f, base: vec3f, belly: f32) -> vec4f {
  var c = base;
  let ax = abs(L.x);
  let d = L.z + 1.09;
  var rough = 0.06 * belly;
  if (d > -0.05 && L.y < -0.2 && L.y > -0.53 && L.z < 3.2 && ax < 0.6) {
    let spread = 0.04 + max(d, 0.0) * 0.07;
    let off = (L.x - 0.12) / spread;
    let streak = nz(vec3f(L.x * 9.0, L.y * 9.0, L.z * 0.4)).r;
    let soot = exp(-off * off) * exp(-max(d, 0.0) / 1.5) * smoothstep(-0.05, 0.03, d) * sat(belly * 1.6) * (0.4 + 0.8 * streak);
    c = mix(c, vec3f(0.035, 0.03, 0.026), sat(soot * 1.1));
    rough += 0.2 * soot;
  }
  if (L.y < -0.38 && L.y > -0.53 && L.z > -1.1 && L.z < 1.8 && ax < 0.6) {
    let oil = exp(-L.x * L.x / 0.012) * exp(-(L.z + 1.0) / 1.2) * (0.4 + 0.6 * nz(vec3f(L.x * 6.0, 0.0, L.z * 0.6)).b);
    c = mix(c, c * vec3f(0.6, 0.5, 0.34), sat(oil * 0.5));
  }
  let fl = length(vec2f(ax - 1.62, L.z));
  if (fl < 0.3 && L.y > -0.3) {
    let f = exp(-fl / 0.07) * (0.4 + 0.6 * nz(vec3f(L.x * 14.0, 0.0, L.z * 14.0)).r) * smoothstep(0.04, 0.05, fl);
    c = mix(c, c * vec3f(0.74, 0.84, 1.0), sat(f * 1.1));
  }
  if (L.y < -0.53) {
    // The wheel fairings: road dust and grass juice low down behind the tyres.
    let m = nz(vec3f(L.x * 6.0, L.y * 9.0, L.z * 2.2));
    let low = smoothstep(-0.70, -0.87, L.y);
    c = mix(c, vec3f(0.10, 0.092, 0.074), sat(low * (0.08 + 0.40 * smoothstep(0.45, 0.8, m.g))));
    rough += 0.18 * low * m.g;
  }
  return vec4f(c, rough);
}

// ---------------------------------------------------------------- relief

// Panel joints and rows of universal-head rivets: (nearest joint, a rivet's
// dome, nearest row, a wider gap such as a door's).
fn seams_pa28(pt: u32, uv: vec2f, L: vec3f, Nl: vec3f) -> vec4f {
  var seam = 1.0;
  var rv = 0.0;
  var row = 1.0;
  var gap = 1.0;
  let rr = 0.0026;
  if (pt == P_FUSE) {
    let z = uv.x;
    let s = abs(uv.y);
    // Skin laps (a joint with a row either side) and frames (rows only).
    var dl = 1.0;
    dl = bon_near(z, -1.05, dl); dl = bon_near(z, -0.50, dl); dl = bon_near(z, 0.52, dl); dl = bon_near(z, 1.18, dl); dl = bon_near(z, 1.75, dl);
    dl = bon_near(z, 2.35, dl); dl = bon_near(z, 2.95, dl); dl = bon_near(z, 3.55, dl); dl = bon_near(z, 4.15, dl);
    var df = 1.0;
    df = bon_near(z, -0.78, df); df = bon_near(z, 0.0, df); df = bon_near(z, 0.85, df); df = bon_near(z, 1.45, df);
    df = bon_near(z, 2.05, df); df = bon_near(z, 2.65, df); df = bon_near(z, 3.25, df); df = bon_near(z, 3.85, df);
    seam = abs(dl);
    let r1 = abs(abs(dl) - 0.011);
    row = min(r1, abs(df));
    rv = max(rivets(s, r1, 0.024, rr), rivets(s, abs(df), 0.030, rr));
    // Lengthwise laps: under the windows and low on the cabin's sides; two on
    // the tail cone, with rows of stringer rivets between them.
    let cab = z > -1.05 && z < 1.75 && abs(L.x) > 0.3;
    let dy = select(L.y + 0.27, L.y - 0.17, abs(L.y - 0.17) < abs(L.y + 0.27));
    let ds = select(s - 0.80, s - 0.34, abs(s - 0.34) < abs(s - 0.80));
    let dg = select(select(1.0, ds, z > 1.75), dy, cab);
    seam = min(seam, abs(dg));
    row = min(row, abs(dg - 0.010));
    rv = max(rv, rivets(z, abs(dg - 0.010), 0.026, rr));
    if (z > 1.75) {
      let k = abs((fract(s / 0.15) - 0.5) * 0.15);
      row = min(row, k);
      rv = max(rv, rivets(z, k, 0.040, rr * 0.9));
    }
    if (L.x > 0.2) { gap = min(abs(door_pa28(L)), abs(baggage_pa28(L))); }
  } else if (pt == P_WING) {
    let s = abs(uv.x);
    let av = abs(uv.y);
    let c = pa28_chord(min(s, 5.22));
    let xc = av / c;
    seam = min(abs(s - 5.22), abs(s - 2.68));
    if (s < 5.21) {
      let hinge = select(1.0, select(0.84, 0.83, s < 2.68), s > 0.58 && s < 5.19);
      let dr = abs(abs(bon_near(s, 5.22, s - 2.68)) - 0.011);
      row = dr;
      rv = rivets(av, dr, 0.024, rr);
      if (s > 0.70 && xc < hinge - 0.01 && xc > 0.10) {
        let d = abs((fract((s - 0.70) / 0.30 + 0.5) - 0.5) * 0.30);
        row = min(row, d);
        rv = max(rv, rivets(av, d, 0.026, rr));
      }
      // The main spar's cap and the rear spar.
      let m = abs(abs(xc - 0.30) * c - 0.011);
      let b = abs(xc - 0.62) * c;
      row = min(row, min(m, b));
      rv = max(rv, max(rivets(s, m, 0.025, rr), rivets(s, b, 0.028, rr)));
      let tank = s > 0.95 && s < 2.20;
      if (!tank) {
        // The leading edge's own sheet, lapped a tenth of the chord back.
        let le = av - 0.10 * c;
        seam = min(seam, abs(le));
        row = min(row, abs(le + 0.010));
        rv = max(rv, rivets(s, abs(le + 0.010), 0.024, rr));
      }
      // The removable tank: the leading edge between two ribs back to the
      // spar, held all round by a close row of screws.
      let o = bon_rect(vec2f(s, av), vec2f(0.95, -0.1), vec2f(2.20, 0.29 * c));
      seam = min(seam, abs(o));
      if (o < 0.0 && av > 0.01) {
        row = min(row, abs(o + 0.012));
        rv = max(rv, rivets(select(av, s, av > 0.29 * c - 0.02), abs(o + 0.012), 0.020, rr * 1.35));
      }
    }
  } else if (pt == P_TAIL) {
    if (abs(Nl.x) > 0.5 && L.y > 0.45 && uv.x < 0.98) {
      let y = 0.25 + uv.x;
      let av = abs(uv.y);
      let hinge = 4.227 + 0.30 * (y - 0.185) - (3.709 + 1.034 * (y - 0.596));
      let a = abs(av - (hinge - 0.025));
      row = min(a, abs(av - 0.055));
      rv = max(rivets(uv.x, a, 0.026, rr), rivets(uv.x, abs(av - 0.055), 0.026, rr));
    }
    if (L.y > 0.45) { seam = abs(uv.x - 0.985); }
  } else if (pt == P_CTRL) {
    let s = abs(uv.x);
    let av = abs(uv.y);
    if (L.z > 3.9 && abs(Nl.y) > 0.5) {
      let a = abs(av - 0.19);
      row = a;
      rv = rivets(s, a, 0.024, rr);
    } else {
      row = abs(av - 0.03);
      rv = rivets(s, row, 0.028, rr);
    }
  } else if (pt == P_COWL) {
    if (L.y > -0.5 && L.z < -1.04 && abs(L.x) < 0.6) {
      // The joint between the cowl's halves, the firewall's edge, the oil door.
      if (L.z > -2.06) { seam = abs(L.y - 0.10); }
      gap = abs(L.z + 1.055);
      if (L.y > 0.3) { gap = min(gap, abs(bon_rect(vec2f(L.z, L.x), vec2f(-1.63, 0.11), vec2f(-1.39, 0.29)) - 0.02)); }
    } else if (L.y < -0.56) {
      // A wheel fairing: the joint between its front and rear halves, screwed.
      let dz = L.z - select(0.545, -1.440, L.z < -0.8);
      seam = abs(dz);
      rv = rivets(L.y, abs(dz - 0.014), 0.055, 0.0040);
    }
  }
  return vec4f(seam, rv, row, gap);
}

// Which of the skin is glassfibre: the cowling and fairings, the wing's tips, the fin's cap.
fn plastic_pa28(L: vec3f, pt: u32) -> bool {
  return pt == P_COWL || pt == 0u || (pt == P_WING && abs(L.x) > 5.22) || (pt == P_TAIL && L.y > 1.235) || L.z > 4.53;
}

fn relief_pa28(pt: u32, uv: vec2f, L: vec3f, Nl: vec3f, px: f32) -> vec3f {
  if (pt == 0u) { return vec3f(0.0); }
  let near = 1.0 - smoothstep(0.0012, 0.0050, px);
  let gw = max(0.0009, px * 0.9);
  let far = min(1.0, 0.0022 / gw);
  let thin = select(1.0, 0.0, plastic_pa28(L, pt));
  if (pt == P_TREAD) {
    // The tyres' tread: circumferential grooves.
    var c = vec3f(sign(L.x) * 1.524, -0.768, 0.4750);
    if (L.z < -0.8) { c = vec3f(0.0, -0.778, -1.524); }
    let ax = abs(L.x - c.x);
    if (length(L.yz - c.yz) < 0.200) { return vec3f(0.0); }
    let gd = min(abs(ax - 0.013), abs(ax - 0.040));
    let g = line(gd, max(0.003, px));
    return vec3f(-0.003 * g, g, 0.0);
  }
  let s = seams_pa28(pt, uv, L, Nl);
  var h = -0.0005 * line(s.x, gw) * far + s.y * 0.0007 * near;
  h -= 0.0014 * line(s.w, max(0.0014, px * 0.9)) * min(1.0, 0.0030 / gw);
  var dirt = line(s.x, gw * 1.6) * far;
  dirt = max(dirt, line(s.w, max(0.0020, px * 1.1)) * min(1.0, 0.0042 / gw));
  // Too far off to see the heads apart, a row is a faint line.
  dirt = max(dirt, 0.13 * line(s.z, max(0.0035, px)) * min(1.0, 0.0035 / px) * smoothstep(0.0012, 0.0050, px));
  // Thin sheet: drawn down a little along each row and full between them.
  h += thin * (0.00026 * smoothstep(0.0, 0.10, s.z) * step(s.z, 0.5) + (nz(L * 1.9).r - 0.5) * 0.0007 + (nz(L * 5.1).g - 0.5) * 0.00022);
  if (pt == P_CTRL || pt == P_TAIL) {
    // Beads pressed into the skins across the chord: the fin and rudder,
    // ailerons and flaps, and the stabilator behind its spar.
    let av = abs(uv.y);
    let fin = pt == P_TAIL;
    if (!fin || (L.y > 0.45 && abs(Nl.x) > 0.5 && uv.x < 0.97)) {
      let d = (fract(abs(uv.x) / 0.105) - 0.5) * 0.105;
      let stab = L.z > 3.9 && abs(Nl.y) > 0.5;
      var ends = smoothstep(select(0.055, 0.235, stab), select(0.085, 0.275, stab), av);
      if (fin) {
        let y = 0.25 + uv.x;
        let hinge = 4.227 + 0.30 * (y - 0.185) - (3.709 + 1.034 * (y - 0.596));
        ends = smoothstep(0.085, 0.115, av) * smoothstep(hinge - 0.045, hinge - 0.075, av);
      }
      // (Its slope is taken between pixels: gone before a bead is too few of
      // them wide, where a faint line of shade carries it on.)
      let e = 1.0 - smoothstep(0.002, 0.019, abs(d));
      h += 0.0017 * e * ends * (1.0 - smoothstep(0.0025, 0.0065, px));
      dirt = max(dirt, select(0.10, 0.17, fin) * line(d - 0.010, max(0.006, px)) * min(1.0, 0.010 / px) * ends);
    }
  }
  if (pt == P_WING && uv.y > 0.0 && L.x > 0.60 && L.x < 1.08) {
    // The walkway's grit.
    let xc = abs(uv.y) / pa28_chord(L.x);
    if (xc > 0.22 && xc < 0.83) { h += 0.0005 * nz(L * 180.0).r * (1.0 - smoothstep(0.0003, 0.0012, px)); }
  }
  // Glassfibre: a faint unevenness under the paint.
  h += (1.0 - thin) * (nz(L * 2.7).b - 0.5) * 0.0005;
  return vec3f(h, sat(dirt), s.y * near);
}

// ---------------------------------------------------------------- finish
// Urethane enamel, some of it metallic (N343MM's silver and blue: aluminium
// flake in the colour under a clear coat), a few years old. The gloss over it
// is lit as a layer of its own in the main shading, `spec_k` of it.
fn finish_pa28(f0: Finish320, id: u32, pt: u32, L: vec3f, Nl: vec3f, uv: vec2f, wear: f32, mw: f32, rel: vec3f, px: f32, wd: f32) -> Finish320 {
  var f = f0;
  if (id == M_PROP) {
    // The Sensenich's metal blades: grey enamel ahead, matt black behind,
    // white tips with a red band; the leading edge dressed bright toward the tip.
    let r = uv.x;
    let n = nz(vec3f(r * 9.0, uv.y * 40.0, 0.3));
    let front = step(0.0, uv.y);
    f.c = mix(vec3f(0.016), vec3f(0.29, 0.295, 0.30) * (0.92 + 0.14 * n.g), front);
    let w = max(px, 0.0008);
    f.c = mix(f.c, vec3f(0.74, 0.74, 0.71), smoothstep(0.865 - w, 0.865 + w, r));
    f.c = mix(f.c, vec3f(0.46, 0.03, 0.02), smoothstep(0.866 - w, 0.866 + w, r) * smoothstep(0.884 + w, 0.884 - w, r));
    let ero = smoothstep(0.50, 0.95, wear) * smoothstep(0.35, 0.85, r) * smoothstep(0.30, 0.6, n.b + 0.2);
    f.c = mix(f.c, vec3f(0.52, 0.52, 0.53), ero);
    f.metal = 0.9 * ero;
    f.rough = mix(0.75, 0.30 + 0.10 * n.r, front);
    f.spec_k = mix(0.4, 1.0, front);
    return f;
  }
  if (id == M_STEEL && L.z < -2.09) {
    // The spinner: polished aluminium, buffed round and round, dulled a
    // little by rain and insects at its tip.
    let q = L.xy - vec2f(0.0, 0.21);
    let ring = nz(vec3f(length(q) * 60.0, atan2(q.y, q.x) * 0.8, 0.4));
    let near = 1.0 - smoothstep(0.0008, 0.004, px);
    let dull = smoothstep(-2.36, -2.46, L.z);
    f.c = vec3f(0.86, 0.865, 0.875) * (0.96 + 0.06 * (ring.r - 0.5) * near - 0.10 * dull);
    f.rough = 0.13 + 0.05 * ring.g + 0.14 * dull;
    f.metal = 1.0;
    return f;
  }
  if (id == M_EXHAUST) {
    // The stack: steel browned by heat, rust in its hollows, sooted at the outlet.
    let n = nz(L * vec3f(14.0, 14.0, 6.0));
    f.c = mix(vec3f(0.085, 0.070, 0.060), vec3f(0.165, 0.090, 0.050), smoothstep(0.42, 0.78, n.r));
    f.c = mix(f.c, vec3f(0.02), smoothstep(-1.13, -1.09, L.z));
    f.rough = 0.48 + 0.25 * n.g;
    f.metal = 0.45;
    return f;
  }
  if (id == M_RUBBER && L.y < -0.5) {
    // Black tyres, greyed by dust where they roll.
    f.c = mix(vec3f(0.014, 0.014, 0.015), vec3f(0.050, 0.048, 0.044), 0.16 * nz(L * 3.0).g + select(0.0, 0.14, pt == P_TREAD && rel.y < 0.3));
    f.rough = 0.80;
    return f;
  }
  let mk = pa28_metallic();
  if (id == M_SCREW && mw < 0.5 && L.z < -1.0) {
    // The cowling's quarter-turn fasteners: bright steel, lost in the paint far off.
    f.c = mix(max(f.c, vec3f(0.16)), livery(L, px, P_COWL) * 0.9, smoothstep(0.0012, 0.0050, px));
    f.metal = mix(0.8, 0.70 * mk, smoothstep(0.0012, 0.0050, px));
    f.rough = 0.38;
    return f;
  }
  if (id == M_SCREW && mw > 0.5 && mw < 1.5 && cabin_box(L) < 0.5) {
    // Screws painted over with the skin; far off they are lost in it.
    let far = smoothstep(0.0010, 0.0040, px);
    let skin = livery(L, px, select(P_FUSE, P_WING, abs(L.x) > 0.62));
    f.c = mix(skin * 0.8, skin, far);
    f.metal = 0.70 * mk;
    f.rough = 0.35;
    return f;
  }
  if (id != M_LIVERY) { return f; }
  let n = nz(L * 1.3);
  let g = nz(L * 9.0);
  var wk = 0.0;
  if (pt == P_WING) { wk = walkway_pa28(L, px); }
  if (L.y < -0.60 && Nl.y < -0.15 && pt == P_COWL) {
    // The slot under each wheel fairing that the tyre comes out of.
    let nose = L.z < -0.8;
    let q = abs(vec2f(abs(L.x) - select(1.524, 0.0, nose), L.z - select(0.475, -1.524, nose))) - vec2f(0.062, 0.185);
    let e = length(max(q, vec2f(0.0))) + min(max(q.x, q.y), 0.0) - 0.030;
    let k = smoothstep(px, -px, e);
    if (k > 0.5) { return Finish320(vec3f(0.006), 0.9, 0.0, 0.0); }
  }
  // Which sheet of the skin this is, for the small differences between them.
  var cell = vec2f(floor(L.z / 0.6 + 0.47), floor(L.y / 0.45) + sign(L.x) * 7.0);
  if (pt == P_WING) {
    let ax = abs(L.x);
    cell = vec2f(step(2.68, ax) + step(5.22, ax) + sign(L.x) * 5.0, step(0.10 * pa28_chord(ax), abs(uv.y)) + 3.0 * step(0.0, uv.y));
  }
  if (pt == P_COWL) { cell = vec2f(3.0 + sign(L.x) * step(L.y, -0.5), step(0.10, L.y)); }
  if (pt == 0u) { cell = vec2f(5.0, 2.0); }
  if (pt == P_CTRL) { cell = vec2f(21.0, sign(L.x) + step(3.0, L.z) * 5.0); }
  if (pt == P_TAIL) { cell = vec2f(31.0, 1.0); }
  let tone = fract(sin(dot(cell, vec2f(12.9898, 78.233))) * 43758.547);
  let gfrp = select(0.0, 1.0, plastic_pa28(L, pt));
  let seam = sat(rel.y);
  // The base coat. Solid: a soft enamel. Metallic: the flake lies flat in it
  // and mirrors broadly, bright toward the light and dark away from it; each
  // part, sprayed on its own, a slightly different shade.
  // (The letters and pinstripes are solid colours over it.)
  let flake = mk * 0.72;
  f.c *= 0.975 + 0.035 * tone + 0.02 * (n.r - 0.5);
  f.metal = flake;
  f.rough = 0.31 + 0.07 * n.g + 0.05 * sat(Nl.y) + (f0.rough - 0.24) * 0.3;
  if (mk > 0.0) {
    f.rough = 0.36 + 0.04 * tone + 0.05 * n.g + 0.03 * g.r;
    f.c *= mix(1.0, 1.14 + 0.05 * (tone - 0.5), mk);
    let spark = smoothstep(0.62, 0.86, nz(L * 260.0).r) * (1.0 - smoothstep(0.0006, 0.0026, px));
    f.c *= 1.0 + 0.55 * spark * mk;
  }
  f.c *= 1.0 - 0.50 * seam;
  // A ring of grime round each rivet's head, the head itself rubbed clean.
  let ring = smoothstep(0.0, 0.2, rel.z) * (1.0 - smoothstep(0.3, 0.6, rel.z));
  f.c *= 1.0 - 0.18 * ring;
  // Film wiped back along the belly and under the wings.
  let run = nz(vec3f(L.x * 7.0, L.y * 9.0, L.z * 0.8));
  let film = 0.16 * sat(-Nl.y) * (0.3 + run.r);
  f.c = mix(f.c, f.c * vec3f(0.50, 0.46, 0.40), film);
  f.rough += 0.3 * film;
  f.spec_k = mix(0.88, 1.0, gfrp) * (1.0 - 0.8 * seam) * (1.0 - 0.6 * film);
  // The line of sealant round the glass stays matt (`wd`, as the skin was cut).
  if ((pt == P_FUSE || pt == P_COWL) && wd > -0.001 && wd < 0.0045) { f.spec_k = 0.15; f.metal = 0.0; }
  // The wing walk: black grit, greyed where shoes go.
  let worn = smoothstep(0.50, 0.85, nz(L * vec3f(9.0, 9.0, 3.0)).g) * 0.6;
  f.c = mix(f.c, mix(vec3f(0.024, 0.024, 0.026), vec3f(0.065, 0.062, 0.058), worn), wk);
  f.rough = mix(f.rough, 0.92, wk);
  f.metal *= 1.0 - wk;
  f.spec_k = mix(f.spec_k, 0.05, wk);
  return f;
}
