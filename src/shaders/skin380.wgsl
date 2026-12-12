// The A380-841's exterior (aircraft/a380, kind 14): its flight deck windows
// and gear wells (cut in the skin by plane.wgsl's `window` and `well`), its
// paint schemes, panel lines and fasteners, finish and weathering. Appended
// to plane.wgsl after skin320.wgsl and deck380.wgsl (render.rs), as the
// A320's skin320.wgsl is. The window and well cuts and the flight deck
// envelope are read by every shader that draws the aircraft (the generic one
// draws its glass and shadows); the paint, relief, finish and weather only in
// the shader specialised to the A380 (plane.wgsl tests the compile-time
// `KIND == 14u`), so they do not grow the generic one (see relief320).

// ---------------------------------------------------------------- A380 (kind 14)
// A380: its frame (a380::dims ZN, YG), the flight deck windows (dims::WINDOWS,
// as the C-130's: view 0 front (|x|, h) gated by d, 1 side (d, h) gated by
// |x|; WIN_R), the gear wells (dims::well) and the flight deck envelope (dims
// DECK_*: |x|, floor y, forward z, aft z; and its top). Keep in step with
// a380/dims.rs (its test `shader_matches` checks).
const A380_ZN = 33.415;
const A380_YG = 5.6;
const A380_WIN_R = 0.05;
const A380_WINP = array<vec4f, 6>(
  vec4f(0.1, 6.74, 1.22, 6.81), vec4f(1.26, 7.41, 0.1, 7.46),
  vec4f(2.3, 6.8, 3.0, 6.83), vec4f(3.0, 7.41, 2.8, 7.41),
  vec4f(3.24, 6.81, 3.71, 6.85), vec4f(3.51, 7.39, 3.24, 7.41)
);
const A380_WINK = array<vec4f, 3>(
  vec4f(0.0, 1.56, 2.85, 0.0),
  vec4f(1.0, 1.0, 0.0, 0.0),
  vec4f(1.0, 1.0, 0.0, 0.0)
);
const A380_DECK = vec4f(3.3, 0.4, -31.715, -27.615);
const A380_DECK_TOP = 3.858;
// A380: the flight deck windows; matches a380::dims::window.
fn window_a380(p: vec3f) -> f32 {
  let d = p.z + A380_ZN;
  let h = p.y + A380_YG;
  let ax = abs(p.x);
  if (d < 1.5 || d > 4.4 || h < 6.5) { return 1.0; }
  var best = 1.0;
  for (var i = 0; i < 3; i++) {
    let k = A380_WINK[i];
    var q = vec2f(d, ax);
    var on = h > k.y;
    if (k.x < 0.5) { q = vec2f(ax, h); on = d >= k.y && d <= k.z; }
    else if (k.x < 1.5) { q = vec2f(d, h); on = ax > k.y; }
    if (on) {
      let a = A380_WINP[2 * i];
      let b = A380_WINP[2 * i + 1];
      best = min(best, sd_poly(q, quad(a.xy, a.zw, b.xy, b.zw), 4) - A380_WIN_R);
    }
  }
  return best;
}
// A380: the gear wells' openings; matches a380::dims::well.
fn well_a380(p: vec3f) -> f32 {
  var d = 1.0;
  if (p.y < -2.4) { d = min(d, sd_box2(vec2f(p.z, p.x), vec4f(-31.565, -27.465, -0.75, 0.75))); }
  if (p.y < -2.2) { d = min(d, sd_box2(vec2f(p.z, abs(p.x)), vec4f(-1.565, 1.785, 1.25, 7.3))); }
  if (p.y < -2.8) { d = min(d, sd_box2(vec2f(p.z, abs(p.x)), vec4f(1.485, 7.985, 1.55, 3.7))); }
  return d + 0.005;
}
// ---------------------------------------------------------------- A380 paint, surface detail, weather
// The schemes (a380::paint::LIVERIES, style in PT.a.w; see there for what is
// real, approximated or made up): 0 Airbus's house colours as the prototype
// F-WWOW wears them, 1 Orivante and 2 Kestralis (the fictional airlines of
// the 747 and the G650), 3 plain white (fictional). Keyed on the body-frame
// position L through these copies of a380::dims (each named after the Rust
// constants; a380::paint's test `shader_mirrors_dims` checks them). d is the
// distance back from the nose, h the height above the ground.
const A380P_D = vec4f(1.55, 6.5, 56.0, 72.73);            // dims D_RADOME, D_DECK, D_CONE, D_TAIL
const A380P_PLAN = vec4f(19.21, 17.67, 28.5, 11.7);       // dims PLAN[1] (LE, chord), PLAN[2] (LE, chord)
const A380P_PLAN_TIP = vec4f(3.57, 14.5, 39.875, 46.97);  // dims Y_SOB, Y_KINK, SPAN, PLAN[3] LE
const A380P_TIP_C = 3.98;                                 // dims PLAN[3] chord
const A380P_GULL = vec4f(3.85, 2.49, 10.9, 1.55);         // dims WING_ROOT_H, GULL_RISE, GULL_L, GULL_P
const A380P_INC = vec3f(4.5, 2.0, -1.0);                  // dims WING_INC_DEG
const A380P_ENG0 = vec3f(14.8, 3.0, 22.23);               // dims ENG[0]: span station, height, inlet lip d
const A380P_ENG1 = vec3f(25.7, 3.85, 29.94);              // dims ENG[1]
const A380P_NAC = vec3f(1.95, 6.2, 6.93);                 // dims NAC_R, FAN_EXIT, CORE_EXIT
const A380P_FIN = vec4f(53.94, 66.0, 68.02, 70.4);        // dims FIN_LE (root, tip), FIN_TE (root, tip)
const A380P_FIN_H = vec2f(9.58, 14.59);                   // dims FIN_ROOT_H, FIN_H
const A380P_STAB = vec4f(57.28, 68.85, 67.06, 72.57);     // dims STAB_LE (root, tip), STAB_TE (root, tip)
const A380P_STAB_H = vec3f(15.185, 7.75, 0.0922);         // dims STAB_SPAN, STAB_ROOT_H, STAB_DIHEDRAL
const A380P_FAIR = vec4f(18.0, 47.0, 4.45, 1.66);         // dims FAIRING_D, fuselage.rs J_H (the fillet's join), dims FAIRING_BOT_H
const A380P_DOOR = vec4f(1.07, 1.9, 5.15, 7.9);           // dims DOOR_W, DOOR_H, MAIN_DECK_H, UPPER_DECK_H
const A380P_MAIN_DOORS = array<f32, 5>(6.32, 16.5, 32.68, 44.74, 53.63); // dims MAIN_DOORS
const A380P_UPPER_DOORS = array<f32, 3>(20.94, 40.3, 49.19);             // dims UPPER_DOORS
const A380P_CARGO = array<vec4f, 3>(vec4f(10.175, 13.285, 3.0, 4.75), vec4f(46.675, 49.465, 3.1, 4.85), vec4f(50.64, 51.54, 3.35, 4.55)); // dims FWD_, AFT_, BULK_CARGO_DOOR
const A380P_WIN = vec4f(6.25, 8.95, 0.533, 0.26);         // dims MAIN_WIN_H, UPPER_WIN_H, WIN_PITCH, WIN_SIZE[0]
const A380P_WIN_D = vec4f(7.7, 55.0, 12.4, 52.4);         // dims MAIN_WIN_D, UPPER_WIN_D
// The fuselage's circumferential butt joints (d) [est: the A380's section
// breaks (S11/12 nose, S13, S15 centre, S16, S17, S18, S19 tail) and the skin
// panels' splices within them, read off photographs, not drawings], the
// first two the flight deck section's ends (D_RADOME's has its screws in the
// geometry); and its longitudinal lap joints (arc length round the section
// from the crown, m) [est]: above the upper deck's windows, between the
// decks, below the main deck's windows and on the lower lobe.
const A380P_BUTTS = array<f32, 14>(6.5, 10.9, 15.0, 19.55, 24.4, 29.0, 34.3, 41.3, 47.0, 51.6, 56.0, 61.2, 66.3, 70.3);
const A380P_LAPS = vec4f(2.85, 5.25, 7.85, 10.0);
// The paints when no scheme was sent (another type's uniform): the house colours.
const A380_NAVY = vec3f(0.0, 0.014, 0.104);    // Airbus dark blue (about #00205B)
const A380_BLUE = vec3f(0.018, 0.10, 0.36);    // the titles' and ribbons' mid blue (about #2659A1)
const A380_LIGHT = vec3f(0.30, 0.48, 0.78);    // the ribbons' light blue (about #95B8E4)
const A380_PALE = vec3f(0.62, 0.70, 0.80);     // the ribbons' palest band
const A380_GREY = vec3f(0.34, 0.36, 0.39);     // wing and tailplane grey
const A380_FAIRING = vec3f(0.64, 0.65, 0.66);  // the belly fairing's light grey
// Strings in the stroke font, 8 bits a glyph (b747::deck::glyph): "A380";
// the registrations F-WWOW (the prototype's), OV-ORA, KS-KEA and ZZ-WHT (made up).
const A380_STR_A380 = vec2u(0x00080310u, 0u);
const A380_REGS = array<vec2u, 4>(vec2u(0x0D0D2714u, 0x0D1Cu), vec2u(0x1C27221Cu, 0x101Fu), vec2u(0x19270C19u, 0x100Bu), vec2u(0x0D272525u, 0x2016u));

// The wing's planform and mean plane (dims chord, le_d, wing_mid_h, wing_inc):
// chord and leading edge at span station x, the chord line's height at chord fraction f.
fn a380_chord(x: f32) -> f32 {
  let a = min(abs(x), A380P_PLAN_TIP.z);
  if (a <= A380P_PLAN_TIP.x) { return A380P_PLAN.y; }
  if (a <= A380P_PLAN_TIP.y) { return mix(A380P_PLAN.y, A380P_PLAN.w, (a - A380P_PLAN_TIP.x) / (A380P_PLAN_TIP.y - A380P_PLAN_TIP.x)); }
  return mix(A380P_PLAN.w, A380P_TIP_C, (a - A380P_PLAN_TIP.y) / (A380P_PLAN_TIP.z - A380P_PLAN_TIP.y));
}
fn a380_le(x: f32) -> f32 {
  let a = min(abs(x), A380P_PLAN_TIP.z);
  if (a <= A380P_PLAN_TIP.x) { return A380P_PLAN.x; }
  if (a <= A380P_PLAN_TIP.y) { return mix(A380P_PLAN.x, A380P_PLAN.z, (a - A380P_PLAN_TIP.x) / (A380P_PLAN_TIP.y - A380P_PLAN_TIP.x)); }
  return mix(A380P_PLAN.z, A380P_PLAN_TIP.w, (a - A380P_PLAN_TIP.y) / (A380P_PLAN_TIP.z - A380P_PLAN_TIP.y));
}
fn a380_wing_h(x: f32, f: f32) -> f32 {
  let a = abs(x);
  let u = max(a - A380P_PLAN_TIP.x, 0.0) / A380P_GULL.z;
  let ym = A380P_GULL.x + A380P_GULL.y * (1.0 - exp(-pow(u, A380P_GULL.w)));
  var inc = A380P_INC.x;
  if (a > A380P_PLAN_TIP.x) { inc = select(mix(A380P_INC.y, A380P_INC.z, min((a - A380P_PLAN_TIP.y) / (A380P_PLAN_TIP.z - A380P_PLAN_TIP.y), 1.0)), mix(A380P_INC.x, A380P_INC.y, (a - A380P_PLAN_TIP.x) / (A380P_PLAN_TIP.y - A380P_PLAN_TIP.x)), a <= A380P_PLAN_TIP.y); }
  return ym + sin(radians(inc)) * a380_chord(a) * (0.5 - f);
}
// The nearest engine: (x outboard of its axis, y above it, z behind its inlet lip, its index).
fn a380_eng(L: vec3f) -> vec4f {
  let ax = abs(L.x);
  let ob = abs(ax - A380P_ENG1.x) < abs(ax - A380P_ENG0.x);
  let e = select(A380P_ENG0, A380P_ENG1, ob);
  return vec4f(ax - e.x, L.y + A380_YG - e.y, L.z + A380_ZN - e.z, select(0.0, 1.0, ob));
}
// Which part a point is on: 0 the fuselage (doors, belly fairing, radome,
// tail cone), 1 a wing (its movables, the flap track fairings), 2 a nacelle
// or pylon, 3 the fin and rudders, 4 the tailplane and elevators, 5 a wingtip fence.
fn a380_part(L: vec3f, pt: u32) -> u32 {
  let d = L.z + A380_ZN;
  let h = L.y + A380_YG;
  let ax = abs(L.x);
  if (pt == P_NACELLE) { return 2u; }
  if (pt == P_WING) { return 1u; }
  if (pt == P_TAIL) {
    if (ax > 30.0) { return 5u; }
    return select(4u, 3u, ax < 1.2 && h > 8.9);
  }
  if (pt == P_CTRL) {
    if (d > 55.0) { return select(4u, 3u, ax < 1.2 && h > 8.9); }
    return 1u;
  }
  // (Unpatterned paint: the flap track fairings, the wing gear's bay floor, tail fittings.)
  if (pt == 0u && ax > 4.6 && d < 55.0 && d > 10.0) { return 1u; }
  if (pt == 0u && d > 55.0 && ax > 1.2) { return 4u; }
  return 0u;
}
// A string of up to eight glyphs (8 bits each in code) centred on c, glyph
// height hh, stroke half width w in glyph units: ink coverage (as title_ink).
fn a380_str(p: vec2f, c: vec2f, code: vec2u, n: u32, hh: f32, w: f32, aa: f32) -> f32 {
  let s = hh * 0.5;
  let q = (p - c + vec2f((f32(n) * 1.45 - 0.45) * s * 0.5, s)) / s;
  if (q.x < -0.6 || q.x > f32(n) * 1.45 || q.y < -0.6 || q.y > 2.6) { return 0.0; }
  let k = u32(max(floor((q.x + 0.225) / 1.45), 0.0));
  if (k >= n) { return 0.0; }
  let g = (select(code.y, code.x, k < 4u) >> (8u * (k % 4u))) & 255u;
  if (g == 15u) { return 0.0; }
  let e = aa / s + 0.02;
  return 1.0 - smoothstep(w - e, w + e, glyph_d(g, vec2f(q.x - f32(k) * 1.45, q.y)));
}
// The registration on the rear fuselage above the window line, ahead of the
// fin (the house colours' on the blue at 58 m, the others' clear of their
// tail colours at 56 m), reading nose-first on the left (0.55 m glyphs).
fn a380_reg(L: vec3f, aa: f32, style: u32) -> f32 {
  let d = L.z + A380_ZN;
  let h = L.y + A380_YG;
  let dc = select(56.0, 58.0, style == 0u);
  if (abs(L.x) < 1.0 || abs(d - dc) > 2.6 || abs(h - 8.4) > 0.6) { return 0.0; }
  return a380_str(vec2f((dc - d) * sign(L.x), h), vec2f(0.0, 8.4), A380_REGS[min(style, 3u)], 6u, 0.55, 0.22, aa);
}
// The airline's title (PT.title) on the forward fuselage between the decks'
// window rows (6.06-8.76 m up), reading nose-first on the left; u is that
// reading coordinate, centred 17.6 m back from the nose.
fn a380_titles(L: vec3f, aa: f32, uc: f32, hh: f32) -> f32 {
  let d = L.z + A380_ZN;
  let h = L.y + A380_YG;
  if (abs(L.x) < 2.0 || d < 9.0 || d > 26.5 || abs(h - 7.6) > 1.2) { return 0.0; }
  return title_ink(vec2f((17.6 - d) * sign(L.x), h), vec2f(uc, 7.62), hh, 0.33, aa);
}
// The belly fairing (with its fillet), where it stands out of the fuselage:
// coverage (dims fair_fill and fuselage.rs fair_g; its painted edge drops to
// the keel at its pointed ends).
fn a380_fairing(d: f32, h: f32, aa: f32) -> f32 {
  let u = (2.0 * d - A380P_FAIR.x - A380P_FAIR.y) / (A380P_FAIR.y - A380P_FAIR.x);
  if (abs(u) >= 1.0) { return 0.0; }
  let g = smoothstep(0.35, 0.85, sqrt(max(1.0 - pow(abs(u), 5.0), 0.0)));
  let top = A380P_FAIR.w + (A380P_FAIR.z - 0.02 - A380P_FAIR.w) * g;
  return smoothstep(aa, -aa, h - top);
}
// Coverage of the band r0 < r < r1, antialiased.
fn a380_band(r: f32, r0: f32, r1: f32, aa: f32) -> f32 { return smoothstep(r0 - aa, r0 + aa, r) * smoothstep(r1 + aa, r1 - aa, r); }
// The fin's chord at a point on it: (chord fraction, chord, height above its root).
fn a380_fin_x(d: f32, h: f32) -> vec3f {
  let s = h - A380P_FIN_H.x;
  let u = sat(s / A380P_FIN_H.y);
  let le = mix(A380P_FIN.x, A380P_FIN.y, u);
  let c = mix(A380P_FIN.z, A380P_FIN.w, u) - le;
  return vec3f((d - le) / c, c, s);
}

fn livery_a380(L: vec3f, aa: f32, pt: u32) -> vec3f {
  let style = livery_style();
  let part = a380_part(L, pt);
  if (style == 1u) { return a380_orivante(L, aa, pt, part); }
  if (style == 2u) { return a380_kestralis(L, aa, pt, part); }
  if (style == 3u) { return a380_plain(L, aa, pt, part); }
  return a380_house(L, aa, pt, part);
}

// Airbus's house colours as the prototype F-WWOW wore them from 2007
// (photographs: see a380::paint): white overall; the fin dark blue with its
// leading edge light grey and the lower rudder's aft corner white, sweeping
// ribbons of mid, light and pale blue arcing across its upper half
// (approximated by concentric circular bands), "A380" in white across its
// lower half; the dark blue wrapping down over the aft fuselage, its front
// edge slanting from the fin's root forward to the belly behind the wing,
// the tail cone under the tailplane white; "AIRBUS" in mid blue and "A380"
// in dark blue on the forward fuselage between the decks; the registration
// in white on the blue; grey wings and tailplane, dark blue wingtip fences,
// white nacelles and pylons, a light grey belly fairing.
fn a380_house(L: vec3f, aa: f32, pt: u32, part: u32) -> vec3f {
  let sent = livery_ours() && dot(PT.a.rgb + PT.b.rgb, vec3f(1.0)) > 0.0;
  let navy = select(A380_NAVY, PT.a.rgb, sent);
  let blue = select(A380_BLUE, PT.b.rgb, sent);
  let light = select(A380_LIGHT, PT.c.rgb, sent);
  let grey = select(A380_GREY, PT.d.rgb, sent);
  let d = L.z + A380_ZN;
  let h = L.y + A380_YG;
  if (part == 3u) {
    let fx = a380_fin_x(d, h);
    var c = navy;
    // The ribbons fan out from the fin's upper aft corner and curve down to
    // its leading edge: bands of the angle below the horizontal, seen from a
    // point there, bent by the distance from it (deg; aa in deg at ~10 m).
    let q = vec2f(d - 71.5, h - 26.0);
    let a = degrees(atan2(-q.y, -q.x)) + 4.5 * length(q);
    let ea = aa * 5.7 / max(length(q), 2.0);
    c = mix(c, blue, a380_band(a, 84.0, 100.0, ea));
    c = mix(c, light, a380_band(a, 72.0, 80.0, ea));
    c = mix(c, A380_PALE, a380_band(a, 61.0, 68.0, ea));
    c = mix(c, light, a380_band(a, 51.0, 57.0, ea));
    c = mix(c, A380_PALE, a380_band(a, 44.0, 47.5, ea));
    c = mix(c, WHITE_PAINT, a380_str(vec2f((62.3 - d) * sign(L.x), h), vec2f(0.0, 12.4), A380_STR_A380, 4u, 2.3, 0.3, aa));
    // (the white corner: 3.4 m of the chord at the root, gone 6.5 m up)
    let corner = smoothstep(-aa, aa, (fx.x - 1.0) * fx.y + 3.4 * sat(1.0 - fx.z / 6.5));
    c = mix(c, WHITE_PAINT, corner * step(fx.z, 6.5));
    return mix(c, vec3f(0.55, 0.56, 0.58), smoothstep(aa, -aa, (fx.x - 0.05) * fx.y));
  }
  if (part == 5u) { return navy; }
  if (part == 1u || part == 4u) { return grey; }
  if (part == 2u) { return WHITE_PAINT; }
  var c = mix(WHITE_PAINT, A380_FAIRING, a380_fairing(d, h, aa));
  // The blue over the aft fuselage.
  let front = 49.5 + (h - 3.0) * 0.95;
  let bot = 2.0 + max(d - 60.5, 0.0) * 0.85;
  let wrap = smoothstep(-aa, aa, min((d - front) * 0.72, (h - bot) * 0.76));
  c = mix(c, navy, wrap);
  // "AIRBUS A380": 1.5 m and 0.9 m glyphs on one baseline, 8.95 m long.
  c = mix(c, blue, a380_titles(L, aa, -1.38, 1.5));
  c = mix(c, navy, a380_str(vec2f((17.6 - d) * sign(L.x), h), vec2f(3.27, 7.32), A380_STR_A380, 4u, 0.9, 0.3, aa) * step(2.0, abs(L.x)));
  return mix(c, select(navy, WHITE_PAINT, wrap > 0.5), a380_reg(L, aa, 0u));
}

// Orivante (fictional), as on its 747: white overall over a pale grey belly;
// the fin teal (PT.a) with two coral (PT.b) arcs sweeping across it, the
// teal wrapping down over the tail cone behind the wider arc; teal fences
// and nacelles (pylons white), grey wings and tailplane (PT.d); big teal
// titles between the decks.
fn a380_orivante(L: vec3f, aa: f32, pt: u32, part: u32) -> vec3f {
  let sent = livery_ours();
  let teal = select(vec3f(0.004, 0.10, 0.11), PT.a.rgb, sent);
  let coral = select(vec3f(0.80, 0.24, 0.10), PT.b.rgb, sent);
  let grey = select(vec3f(0.40, 0.42, 0.45), PT.d.rgb, sent);
  let d = L.z + A380_ZN;
  let h = L.y + A380_YG;
  let r = length(vec2f(d - 40.0, h + 2.0));
  let arc = sat(smoothstep(aa, -aa, abs(r - 27.0) - 0.7) + smoothstep(aa, -aa, abs(r - 28.8) - 0.23));
  if (part == 3u) { return mix(teal, coral, arc); }
  if (part == 5u) { return teal; }
  if (part == 1u || part == 4u) { return grey; }
  if (part == 2u) {
    let e = a380_eng(L);
    return select(WHITE_PAINT, teal, length(e.xy) < A380P_NAC.x + 0.12 && e.z < A380P_NAC.y + 0.2);
  }
  let yb = 4.0 + max(d - 50.0, 0.0) * 0.17 - max(6.0 - d, 0.0) * 0.15;
  var c = mix(WHITE_PAINT, vec3f(0.62, 0.63, 0.64), smoothstep(yb + aa, yb - aa, h));
  let wrap = smoothstep(aa, -aa, 26.3 - r) * step(48.0, d);
  c = mix(c, teal, wrap);
  c = mix(c, coral, arc * step(48.0, d) * step(r, 29.2));
  c = mix(c, teal, a380_titles(L, aa, 0.0, 1.4));
  return mix(c, select(teal, WHITE_PAINT, wrap > 0.5), a380_reg(L, aa, 1u));
}

// Kestralis (fictional), as on its 747: a deep blue (PT.a) belly whose edge
// runs under the main deck's windows, curving down at the nose and up behind
// the wing to fill the tail, an orange (PT.b) pinstripe along it; orange and
// white chevrons on the blue fin; blue nacelles (PT.c) with an orange band
// round the intake, white pylons, orange fences, grey wings (PT.d); blue
// titles between the decks.
fn a380_kestralis(L: vec3f, aa: f32, pt: u32, part: u32) -> vec3f {
  let sent = livery_ours();
  let blue = select(vec3f(0.006, 0.02, 0.10), PT.a.rgb, sent);
  let orange = select(vec3f(0.85, 0.36, 0.02), PT.b.rgb, sent);
  let nac = select(vec3f(0.006, 0.02, 0.10), PT.c.rgb, sent);
  let grey = select(vec3f(0.38, 0.40, 0.43), PT.d.rgb, sent);
  let d = L.z + A380_ZN;
  let h = L.y + A380_YG;
  if (part == 3u) {
    // (Scaled 1.05 from the 747's and centred on the fin's area, clear of its root.)
    let p = (vec2f(d, h) - vec2f(60.0, 16.6)) / 1.05;
    let e = aa / 1.05;
    let s1 = min(seg_d(p, vec2f(0.0, 0.0), vec2f(6.5, 3.6)), seg_d(p, vec2f(0.0, 0.0), vec2f(6.5, -3.6)));
    let s2 = min(seg_d(p, vec2f(2.2, 0.0), vec2f(7.2, 2.6)), seg_d(p, vec2f(2.2, 0.0), vec2f(7.2, -2.6)));
    let c = mix(blue, orange, smoothstep(e, -e, s1 - 0.55));
    return mix(c, WHITE_PAINT, smoothstep(e, -e, s2 - 0.22));
  }
  if (part == 5u) { return orange; }
  if (part == 1u || part == 4u) { return grey; }
  if (part == 2u) {
    let e = a380_eng(L);
    if (length(e.xy) > A380P_NAC.x + 0.12 || e.z > A380P_NAC.y + 0.2) { return WHITE_PAINT; }
    return select(nac, orange, e.z < 0.55);
  }
  let ye = 5.75 - max(11.0 - d, 0.0) * max(11.0 - d, 0.0) * 0.035 + max(d - 48.0, 0.0) * max(d - 48.0, 0.0) * 0.03;
  let under = smoothstep(aa, -aa, h - ye);
  var c = mix(WHITE_PAINT, blue, under);
  c = mix(c, orange, smoothstep(aa, -aa, abs(h - ye - 0.24) - 0.085) * (1.0 - under));
  c = mix(c, blue, a380_titles(L, aa, 0.0, 1.3));
  return mix(c, select(blue, WHITE_PAINT, under > 0.5), a380_reg(L, aa, 2u));
}

// Plain white (fictional): white (PT.a), grey wings and tailplane (PT.b),
// white nacelles (PT.c), a grey belly fairing (PT.d); the registration in black.
fn a380_plain(L: vec3f, aa: f32, pt: u32, part: u32) -> vec3f {
  let sent = livery_ours();
  let white = select(WHITE_PAINT, PT.a.rgb, sent);
  let grey = select(A380_GREY, PT.b.rgb, sent);
  let nac = select(WHITE_PAINT, PT.c.rgb, sent);
  let fair = select(A380_FAIRING, PT.d.rgb, sent);
  let d = L.z + A380_ZN;
  let h = L.y + A380_YG;
  if (part == 1u || part == 4u) { return grey; }
  if (part == 2u) { return nac; }
  if (part != 0u) { return white; }
  let c = mix(white, fair, a380_fairing(d, h, aa));
  return mix(c, vec3f(0.014), a380_reg(L, aa, 3u));
}

// The finish over the scheme, the same under every one: each skin panel's
// paint a shade apart; the radome's own paint; the doors' handle markings
// (a red outline round the flush handle and the arrow showing which way it
// turns) [est, after photographs of A380 doors]; the red no-paint outline
// round the static ports; the wing's polished leading edges (fixed leading
// edge, droop noses and slats; the inlet lips are bare metal in the
// geometry); the walkway on top of each wing root outlined in black, and
// the no-step lines behind the leading edge devices and ahead of the
// spoilers [est: placement from photographs, not a drawing].
fn skin_a380(f0: Fin, pt: u32, L: vec3f, Nl: vec3f, uv: vec2f, wear: f32, px: f32) -> Fin {
  var f = f0;
  let d = L.z + A380_ZN;
  let h = L.y + A380_YG;
  let ax = abs(L.x);
  let side = sign(L.x);
  let part = a380_part(L, pt);
  if (pt == P_FUSE) {
    let s = abs(uv.y);
    var pi = 0.0;
    for (var i = 0; i < 14; i++) { pi += step(A380P_BUTTS[i], d); }
    let pj = step(A380P_LAPS.x, s) + step(A380P_LAPS.y, s) + step(A380P_LAPS.z, s) + step(A380P_LAPS.w, s);
    let hp = hash2(vec2f(pi * 1.37 + side * 0.71, pj * 2.91));
    f.c *= 0.986 + 0.028 * hp;
    f.rough += 0.04 * (hash1(pi * 7.3 + pj * 1.9 + side * 2.0) - 0.5);
    // The belly fairing's composite panels, each a shade apart and a little flatter.
    if (d > A380P_FAIR.x && d < A380P_FAIR.y && h < A380P_FAIR.z) {
      f.c *= 0.975 + 0.045 * hash2(vec2f(floor((d - A380P_FAIR.x) / 1.62), floor((s - 8.5) / 1.25) + side * 3.0));
      f.rough += 0.05;
    }
    // The radome: its own paint, a touch greyer and duller.
    if (d < A380P_D.x) { f.c *= vec3f(0.95, 0.95, 0.93); f.rough += 0.08; }
    if (ax > 2.0) {
      // The passenger doors' handle markings.
      var q = vec2f(1e3);
      for (var i = 0; i < 5; i++) {
        let qi = vec2f(d - A380P_MAIN_DOORS[i], h - A380P_DOOR.z - 0.5 * A380P_DOOR.y - 0.02);
        if (abs(qi.x) < abs(q.x)) { q = qi; }
      }
      for (var i = 0; i < 3; i++) {
        let qi = vec2f(d - A380P_UPPER_DOORS[i], h - A380P_DOOR.w - 0.5 * A380P_DOOR.y - 0.02);
        if (abs(qi.x) + 3.0 * step(1.2, abs(qi.y)) < abs(q.x) + 3.0 * step(1.2, abs(q.y))) { q = qi; }
      }
      if (abs(q.x) < 0.6 && abs(q.y) < 1.0) {
        let red = aline(sd_rbox(q, vec2f(0.27, 0.105), 0.03), 0.008, px);
        let qa = vec2f(q.x * side, q.y + 0.24);
        let arrow = afill(max(abs(qa.y) - 0.012, abs(qa.x) - 0.13), px) + afill(max(abs(qa.y) - 0.05 + (qa.x - 0.09) * 0.9, -(qa.x - 0.09)), px);
        f.c = mix(f.c, vec3f(0.55, 0.035, 0.025), sat(red + arrow * 0.9));
      }
      // The static ports' red outline (dims: the integrated static probes, 9.2-9.5 m back, 3.3 m up).
      if (abs(d - 9.32) < 0.5 && abs(h - 3.3) < 0.3) {
        f.c = mix(f.c, vec3f(0.55, 0.035, 0.025), aline(sd_rbox(vec2f(d - 9.32, h - 3.3), vec2f(0.32, 0.17), 0.04), 0.008, px));
      }
    }
  }
  if (part == 1u && (pt == P_WING || pt == P_CTRL)) {
    let s = abs(uv.x);
    let c = a380_chord(s);
    let xf = abs(uv.y) / c;
    // Bare, polished leading edges.
    let bare = smoothstep(0.70, 0.82, wear) * step(xf, 0.2);
    let polish = 0.85 + 0.15 * nz(vec3f(L.x * 0.8, L.y * 30.0, L.z * 30.0)).r;
    f.c = mix(f.c, vec3f(0.58, 0.59, 0.61) * polish, bare);
    f.metal = mix(f.metal, 1.0, bare);
    f.rough = mix(f.rough, 0.34 + 0.1 * nz(L * 3.0).g, bare);
    if (pt == P_WING && uv.y > 0.0) {
      let inr = step(4.6, s) * step(s, 12.0);
      let ina = step(0.16, xf) * step(xf, 0.60);
      let w = (aline(s - 4.6, 0.02, px) + aline(s - 12.0, 0.02, px)) * ina + (aline((xf - 0.16) * c, 0.02, px) + aline((xf - 0.60) * c, 0.02, px)) * inr;
      f.c = mix(f.c, vec3f(0.02), sat(w) * 0.85);
      f.rough = mix(f.rough, 0.6, inr * ina);
      let ns = (aline((xf - 0.70) * c, 0.012, px) * step(s, 25.2) + aline((xf - 0.135) * c, 0.012, px) * step(s, 38.0)) * step(4.6, s);
      f.c = mix(f.c, vec3f(0.02), sat(ns) * 0.7);
    }
  }
  if (pt == P_NACELLE) {
    // Each cowl a shade apart: the inlet, the fan cowl doors, the reverser or fan exhaust cowl.
    let z = uv.x;
    f.c *= 0.975 + 0.035 * hash1(step(1.67, z) + step(3.77, z) * 2.0 + side * 5.0 + floor(ax / 20.0) * 9.0);
  }
  return f;
}

// The A380's weathering, as an airliner in service keeps it (washed, not
// neglected): soot from each Trent's core exhaust on the flaps' and flap
// track fairings' undersides behind it, oil from the cowls' drains along the
// nacelles' bottoms, hydraulic fluid and brake dust streaked aft from the
// gear bays along the belly fairing, stains trailing from the two drain
// masts, grime along the fairing's lower panels, rain streaks under the
// windows and doors, soot round the APU's exhaust.
fn weather_a380(L: vec3f, N: vec3f, base: vec3f, belly: f32, n: vec4f) -> vec4f {
  var c = base;
  var rough = 0.06 * belly * n.b;
  let d = L.z + A380_ZN;
  let h = L.y + A380_YG;
  let ax = abs(L.x);
  let streak = nz(vec3f(L.x * 1.5, L.y * 1.5, L.z * 0.06)).r;
  let fine = nz(vec3f(L.x * 8.0, L.y * 8.0, L.z * 0.3)).g;
  c *= 1.0 - 0.06 * belly * smoothstep(0.45, 0.8, streak);
  // Core exhaust soot under the flaps behind each engine.
  let e = a380_eng(L);
  let t = e.z - A380P_NAC.z;
  if (t > -1.0 && t < 14.0 && abs(e.x) < 3.5 && e.y > 0.0 && e.y < 4.0 && N.y < 0.25) {
    let tt = max(t, 0.0);
    let spread = 0.45 + 0.09 * tt;
    let k = exp(-e.x * e.x / (spread * spread)) * exp(-tt / 6.0) * smoothstep(-1.0, 0.5, t) * (0.45 + 0.7 * fine) * (0.7 + 0.5 * streak) * sat(0.4 - N.y);
    c = mix(c, vec3f(0.045, 0.04, 0.036), sat(k * 0.55));
    rough += k * 0.12;
  }
  // Oil from the nacelle's drains, streaked back along its bottom.
  if (e.z > 1.7 && e.z < A380P_NAC.y && length(e.xy) < A380P_NAC.x + 0.1 && e.y < -1.2) {
    let k = exp(-e.x * e.x / 0.08) * smoothstep(1.7, 3.0, e.z) * smoothstep(0.45, 0.8, nz(vec3f(L.x * 6.0, L.y * 6.0, L.z * 0.25)).r) * (0.5 + 0.6 * fine);
    c = mix(c, c * vec3f(0.6, 0.53, 0.44), sat(k * 0.6));
  }
  // Hydraulic fluid and brake dust from the wing and body gear bays.
  if (h < 4.4 && ax < 4.6 && d > 33.0 && d < 52.0) {
    let k = smoothstep(34.5, 37.0, d) * (1.0 - smoothstep(44.0, 52.0, d)) * smoothstep(0.35, 0.75, streak) * (0.5 + 0.6 * fine) * sat(belly * 1.4);
    c = mix(c, c * vec3f(0.64, 0.58, 0.5), sat(k * 0.5));
  }
  // Drain masts under the keel (fuselage.rs, 0.35 m off the centreline).
  for (var i = 0; i < 2; i++) {
    let tq = d - select(50.6, 14.6, i == 0);
    if (tq > 0.0 && tq < 14.0 && h < 4.0) {
      let k = exp(-pow(ax - 0.35, 2.0) / (0.015 + tq * 0.01)) * exp(-tq / 4.5) * (0.5 + 0.6 * fine);
      c = mix(c, c * vec3f(0.58, 0.53, 0.47), sat(k * 0.6));
    }
  }
  // The fairing's lower panels: road dust and grime thrown up on the ground.
  if (h < 2.6 && d > A380P_FAIR.x && d < A380P_FAIR.y) { c *= 1.0 - 0.06 * smoothstep(0.5, 0.8, nz(L * 1.3).b); }
  // Rain run down the sides from the window frames and door seams.
  if (ax > 2.5 && h > 4.5 && h < 10.0) {
    let run = nz(vec3f(L.z * 3.0, L.y * 0.12, L.x * 0.1)).r;
    c *= 1.0 - 0.03 * smoothstep(0.55, 0.85, run);
  }
  // Soot round the APU's exhaust at the tail cone's tip.
  if (d > 71.3) { c = mix(c, vec3f(0.035), smoothstep(71.3, 72.6, d) * 0.6); }
  return vec4f(c, rough);
}

// The A380's panel seams and fastener rows (height, seam dirt, rivets),
// following its construction:
// - The fuselage is aluminium alloy with GLARE (fibre-metal laminate) for
//   the upper shells of the main sections, all riveted: double rows along
//   the butt and lap joints, single rows on the frames (every 0.533 m, the
//   window pitch) and, on the upper shells, the stringers; the lower shells'
//   stringers are laser-beam welded, so they show no rows. Rings of rivets
//   round each window's forged frame and round the doors' doublers.
// - The rear fuselage aft of the pressure bulkhead (section 19, D_CONE) is
//   CFRP: only its joints' fastener lines. The belly fairing is composite:
//   removable panels, screws round each. The APU's access doors.
// - The wing: aluminium skins on front and rear spars (their bolts are in
//   the geometry; the rivet rows beside them here), the fixed leading edge's
//   joint, the skin planks' joints, ribs, the skin's spanwise splices, the
//   trailing edge's removable panels, the tip. Its movables: metal slats,
//   droop noses, flaps and ailerons with their ribs; CFRP spoilers (none).
// - The fin, tailplane and their rudders and elevators are CFRP: the
//   leading edge panels' joints, sparse bolts along the spars, the tip caps.
// - The nacelles: the inlet's outer barrel and the nose cowl's aft flange
//   riveted, the composite fan cowl doors and reverser cowls plain (their
//   seams and latches are geometry); the pylons' fairing panels.
// - The tyres' grooves.
// Positions not in dims are [est] from photographs.
fn relief_a380(pt: u32, uv: vec2f, L: vec3f, Nl: vec3f, px: f32) -> vec3f {
  var h = 0.0;
  var dirt = 0.0;
  var rv = 0.0;
  let gw = max(0.0012, px * 0.9);
  let ga = 0.0006 * min(1.0, 0.0018 / gw);
  let rr = 0.0032;
  // (Rivets fade out before a head spans a pixel: on the dark blues their
  // glints would otherwise sparkle in rows at a distance.)
  let rf = 1.0 - smoothstep(rr * 0.3, rr * 0.9, px);
  let d = L.z + A380_ZN;
  let y = L.y + A380_YG;
  let ax = abs(L.x);
  if (pt == P_TREAD) {
    // Four circumferential grooves in each tyre: the nose's, the wing and body gears' (dims *_WHEEL_X, *_TYRE_W).
    var cx = 0.525;
    var w = 0.455;
    let cands = array<f32, 4>(5.553, 6.903, 1.867, 3.397);
    for (var i = 0; i < 4; i++) { if (abs(ax - cands[i]) < abs(ax - cx)) { cx = cands[i]; w = 0.53; } }
    if (abs(Nl.x) < 0.6) {
      let o = abs(ax - cx);
      let gd = min(abs(o - 0.12 * w), abs(o - 0.3 * w));
      h -= 0.003 * line(gd, max(0.005, px));
      dirt += line(gd, max(0.006, px));
    }
    return vec3f(h, sat(dirt) * min(1.0, 0.003 / gw), 0.0);
  }
  if (pt == 0u || (pt > 5u && pt != P_NACELLE)) { return vec3f(0.0); }
  let part = a380_part(L, pt);
  if (pt == P_FUSE) {
    let s = abs(uv.y);
    let fair = d > A380P_FAIR.x && d < A380P_FAIR.y && y < A380P_FAIR.z + 0.02;
    let cfrp = d > A380P_D.z;
    if (fair) {
      // The belly fairing's panels [est 1.62 x 1.25 m], screws round each.
      let pd = (fract((d - A380P_FAIR.x) / 1.62 + 0.5) - 0.5) * 1.62;
      let ps = (fract((s - 8.5) / 1.25 + 0.5) - 0.5) * 1.25;
      h -= ga * (line(pd, gw) + line(ps, gw));
      dirt += line(pd, gw * 2.0) + line(ps, gw * 2.0);
      rv = max(rv, max(rivets(s, abs(abs(pd) - 0.03), 0.10, rr * 1.3), rivets(d, abs(abs(ps) - 0.03), 0.10, rr * 1.3)) * rf * 0.8);
    } else {
      for (var i = 0; i < 14; i++) {
        let dz = d - A380P_BUTTS[i];
        if (abs(dz) < 0.08) {
          h -= ga * line(dz, gw);
          dirt += line(dz, gw * 2.5);
          // (CFRP: a single row of larger fasteners; metal: a double row of rivets each side.)
          if (A380P_BUTTS[i] > A380P_D.z + 0.1) { rv = max(rv, rivets(s, abs(abs(dz) - 0.025), 0.06, rr * 1.2) * rf); }
          else { rv = max(rv, max(rivets(s, abs(abs(dz) - 0.016), 0.032, rr), rivets(s + 0.016, abs(abs(dz) - 0.04), 0.032, rr)) * rf); }
        }
      }
      if (!cfrp && d > A380P_D.x + 0.1) {
        let fr = (fract((d - A380P_WIN_D.x - 0.5 * A380P_WIN.z) / A380P_WIN.z + 0.5) - 0.5) * A380P_WIN.z;
        rv = max(rv, rivets(s, abs(fr), 0.038, rr) * rf * 0.5);
        if (d > A380P_D.y) {
          for (var i = 0; i < 4; i++) {
            let dl = s - A380P_LAPS[i];
            h -= ga * line(dl, gw);
            dirt += line(dl, gw * 2.0);
            rv = max(rv, max(rivets(d, abs(abs(dl) - 0.014), 0.032, rr), rivets(d + 0.016, abs(abs(dl) - 0.038), 0.032, rr)) * rf);
          }
          if (s < A380P_LAPS.z) {
            let k = (fract(s / 0.19 + 0.5) - 0.5) * 0.19;
            rv = max(rv, rivets(d, abs(k), 0.042, rr * 0.85) * rf * 0.55);
          }
        }
      }
      if (ax > 2.0) {
        // Each cabin window's frame: a ring of rivets round it.
        for (var row = 0; row < 2; row++) {
          let wh = select(A380P_WIN.x, A380P_WIN.y, row == 1);
          let d0 = select(A380P_WIN_D.x, A380P_WIN_D.z, row == 1);
          let d1 = select(A380P_WIN_D.y, A380P_WIN_D.w, row == 1);
          if (abs(y - wh) < 0.45 && d > d0 - 0.4 && d < d1 + 0.4) {
            let k = clamp(round((d - d0) / A380P_WIN.z), 0.0, floor((d1 - d0) / A380P_WIN.z));
            let q = vec2f(d - d0 - k * A380P_WIN.z, y - wh);
            let wd = sd_rbox(q, vec2f(0.13, 0.19), 0.09);
            let along = select(q.y, q.x, abs(q.x) * 0.19 < abs(q.y) * 0.13);
            rv = max(rv, rivets(along, abs(wd - 0.065), 0.04, rr * 0.9) * rf * 0.8);
          }
        }
        // The doors' doublers: two rings round each frame (sills: the decks' floors).
        var dd = 1e3;
        var q = vec2f(0.0);
        for (var i = 0; i < 5; i++) {
          let qi = vec2f(d - A380P_MAIN_DOORS[i], y - A380P_DOOR.z - 0.5 * A380P_DOOR.y);
          let si = sd_rbox(qi, vec2f(0.555, 0.97), 0.17);
          if (si < dd) { dd = si; q = qi; }
        }
        for (var i = 0; i < 3; i++) {
          let qi = vec2f(d - A380P_UPPER_DOORS[i], y - A380P_DOOR.w - 0.5 * A380P_DOOR.y);
          let si = sd_rbox(qi, vec2f(0.555, 0.97), 0.17);
          if (si < dd) { dd = si; q = qi; }
        }
        if (L.x > 0.0) {
          for (var i = 0; i < 3; i++) {
            let b = A380P_CARGO[i];
            let qi = vec2f(d - 0.5 * (b.x + b.y), y - 0.5 * (b.z + b.w));
            let si = sd_rbox(qi, 0.5 * vec2f(b.y - b.x, b.w - b.z), 0.12);
            if (si < dd) { dd = si; q = qi; }
          }
        }
        if (dd < 0.2 && dd > 0.0) {
          let along = q.x + q.y;
          rv = max(rv, max(rivets(along, abs(dd - 0.07), 0.036, rr), rivets(along + 0.018, abs(dd - 0.11), 0.036, rr)) * rf * 0.85);
        }
      }
    }
    // The APU's access doors under the tail cone (fuselage.rs: FR112-FR117).
    if (y < 7.2 && d > 63.0 && d < 67.3) {
      let ad = sd_box2(vec2f(d, L.x), vec4f(63.5, 66.8, -0.9, 0.9));
      h -= ga * 1.5 * line(ad, gw);
      dirt += line(ad, gw * 2.5);
      rv = max(rv, rivets(d + L.x, abs(ad + 0.03), 0.07, rr * 1.2) * rf * step(ad, 0.0));
    }
  } else if (part == 1u) {
    let s = abs(uv.x);
    let c = a380_chord(s);
    let x = abs(uv.y);
    let f = x / c;
    if (pt == P_WING) {
      // The fixed leading edge's joint to the box.
      let lea = x - 0.125 * c;
      h -= ga * line(lea, gw);
      dirt += line(lea, gw * 2.0);
      // The spars (their bolts are geometry): rows of rivets either side.
      for (var i = 0; i < 2; i++) {
        let ds = x - select(0.14, 0.64, i == 1) * c;
        rv = max(rv, rivets(s, abs(abs(ds) - 0.035), 0.034, rr) * rf);
      }
      if (f > 0.14 && f < 0.64) {
        // The skin planks' joints, a single row along each.
        for (var i = 0; i < 3; i++) {
          let dp = x - (0.265 + 0.125 * f32(i)) * c;
          h -= ga * 0.8 * line(dp, gw);
          dirt += 0.6 * line(dp, gw * 2.0);
          rv = max(rv, rivets(s, abs(dp - 0.014), 0.034, rr * 0.9) * rf);
        }
        // Ribs about every 0.76 m [est].
        if (s > A380P_PLAN_TIP.x) {
          let rb = (fract((s - A380P_PLAN_TIP.x) / 0.76 + 0.5) - 0.5) * 0.76;
          rv = max(rv, rivets(x, abs(rb), 0.042, rr) * rf * 0.6);
        }
      }
      // The skins' spanwise splices [est].
      for (var i = 0; i < 2; i++) {
        let js = s - select(13.0, 26.2, i == 1);
        if (abs(js) < 0.08 && f > 0.12 && f < 0.66) {
          h -= ga * line(js, gw);
          dirt += line(js, gw * 2.0);
          rv = max(rv, rivets(x, min(abs(abs(js) - 0.018), abs(abs(js) - 0.045)), 0.034, rr) * rf);
        }
      }
      // Aft of the rear spar: the trailing edge's removable panels, screws round each.
      if (f > 0.655) {
        let te0 = x - 0.665 * c;
        let pj = (fract(s / 1.25 + 0.5) - 0.5) * 1.25;
        h -= ga * (line(te0, gw) + line(pj, gw) * step(0.0, te0));
        dirt += line(te0, gw * 2.0) + line(pj, gw * 2.0) * step(0.0, te0);
        rv = max(rv, max(rivets(s, abs(te0 - 0.025), 0.09, rr * 1.2), rivets(x, abs(abs(pj) - 0.025), 0.09, rr * 1.2) * step(0.0, te0)) * rf);
      }
      // The tip, at the fence's root.
      let tj = s - (A380P_PLAN_TIP.z - 0.3);
      h -= ga * line(tj, gw);
      dirt += line(tj, gw * 2.0);
    } else if (!(uv.y > 0.0 && f > 0.73 && f < 0.9 && s < 25.3)) {
      // Slats, droop noses, flaps, ailerons (metal; the spoilers, CFRP, are left plain):
      // a row on each rib, one along the front spar.
      let pitch = select(0.5, 0.42, f < 0.2);
      let rb = (fract(s / pitch + 0.5) - 0.5) * pitch;
      rv = max(rv, rivets(x, abs(rb), 0.036, rr) * rf * 0.7);
      let x0 = select(select(0.80, 0.77, s > 26.0), 0.0, f < 0.2);
      let sp = x - (x0 + select(0.05, 0.065, f < 0.2)) * c;
      rv = max(rv, rivets(s, abs(sp), 0.034, rr) * rf * 0.8);
      dirt += 0.25 * line(rb, gw * 2.0);
    }
  } else if (part == 3u || part == 4u) {
    if (pt == P_TAIL) {
      var s = y - A380P_FIN_H.x;
      var u = sat(s / A380P_FIN_H.y);
      var le = mix(A380P_FIN.x, A380P_FIN.y, u);
      var te = mix(A380P_FIN.z, A380P_FIN.w, u);
      var tip = A380P_FIN_H.y;
      if (part == 4u) {
        s = ax;
        u = sat(ax / A380P_STAB_H.x);
        le = mix(A380P_STAB.x, A380P_STAB.y, u);
        te = mix(A380P_STAB.z, A380P_STAB.w, u);
        tip = A380P_STAB_H.x;
      }
      let c = te - le;
      let x = d - le;
      // (CFRP boxes: the leading edge panels' joint, sparse bolts along the spars, the tip cap.)
      let lea = x - 0.12 * c;
      h -= ga * line(lea, gw);
      dirt += line(lea, gw * 2.0);
      for (var i = 0; i < 2; i++) {
        let ds = x - select(0.17, 0.64, i == 1) * c;
        rv = max(rv, rivets(s, abs(ds), 0.12, rr * 1.2) * rf * 0.8);
      }
      let tj = s - (tip - 0.35);
      h -= ga * line(tj, gw);
      dirt += line(tj, gw * 2.0);
    }
  } else if (part == 2u) {
    let e = a380_eng(L);
    if (length(e.xy) < A380P_NAC.x + 0.12) {
      // The inlet's outer barrel joint behind the lip, the nose cowl's aft flange.
      let z = uv.x;
      let j0 = z - 0.32;
      h -= ga * line(j0, gw);
      dirt += line(j0, gw * 2.0);
      rv = max(rv, rivets(uv.y, abs(j0 - 0.02), 0.032, rr) * rf);
      rv = max(rv, rivets(uv.y, abs(z - 1.63), 0.032, rr) * rf);
    } else {
      // The pylon's fairing panels [est 1.1 m], fasteners along their joints.
      let pz = (fract(e.z / 1.1 + 0.5) - 0.5) * 1.1;
      let hz = e.y - 2.35;
      h -= ga * (line(pz, gw) + line(hz, gw));
      dirt += line(pz, gw * 2.0) + line(hz, gw * 2.0);
      rv = max(rv, max(rivets(L.y, abs(abs(pz) - 0.015), 0.04, rr), rivets(d, abs(abs(hz) - 0.015), 0.04, rr)) * rf);
    }
  }
  h += rv * 0.0007;
  return vec3f(h, sat(dirt) * min(1.0, 0.003 / gw), rv);
}
