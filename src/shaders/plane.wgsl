// The aircraft (and its wreckage): paint scheme, panel seams and rivets,
// weathering, the cockpit's instruments and radios, and the transparent pass
// (windows and the propeller blur). Every vertex carries its body-frame
// position at rest (L), so whatever is painted here stays put on moving parts.
// Material, pattern, light and instrument ids follow airframe.rs / cabin.rs.

// tear: up to two breaks through the body frame (plane normal, offset); dmg:
// the mode of each (see damage.rs), scrapes 0..1, raggedness of the edge (m);
// dmg2: oil film on the windshield, crack centre z and y, crack size;
// crumple: a lasting dent's centre (body frame) and radius, crumple_dir the
// way it was pushed in and its depth (damage.rs); pose: the top three rows of
// the piece's pose, mesh frame to body frame; flex.x: wing bending, the tip's
// deflection over the half-span squared (main.rs, plane.rs `wing_flex`);
// cabin: the cockpit's panel lights and dome light (0..1 each, switched and
// powered), z 1 on the aircraft being flown, w 1 for the sunlight bounced
// round the cockpit (with the ambient occlusion setting); dome: the dome light's place
// (body frame) and reach (m); panel: where the panel's displays glow from
// and how much of it is screens; see game/scene.rs `cabin_lights`.
struct Obj { model: mat4x4f, tint: vec4f, glow: vec4f, params: array<vec4f, 6>, tear: array<vec4f, 2>, dmg: vec4f, dmg2: vec4f, crumple: vec4f, crumple_dir: vec4f, pose: array<vec4f, 3>, flex: vec4f, cabin: vec4f, dome: vec4f, panel: vec4f, rotor: array<vec4f, 3> };
@group(1) @binding(0) var<uniform> O: Obj;
@group(2) @binding(0) var<uniform> CS: Cascade;
// The glass pass only: the lit scene before the glass went on, and its depth.
@group(2) @binding(1) var t_scene: texture_2d<f32>;
@group(2) @binding(2) var t_gdepth: texture_depth_2d;

// params[0] airspeed kt, altitude ft, vertical speed fpm, heading deg
// params[1] pitch deg, bank deg, turn rate deg/s, slip
// params[2] rpm, manifold pressure, fuel left, fuel right (gal)
// params[3] oil temp F, oil pressure psi, EGT 0..1, amps
// params[4] suction, clock (s), gear position, flaps deg
// params[5] nav lights (on: 1000 + the compass card's heading), strobe flash, beacon flash, landing light

const M_PAINT = 0u; const M_LIVERY = 1u; const M_ALU = 2u; const M_STEEL = 3u; const M_RUBBER = 4u;
const M_PLASTIC = 5u; const M_FABRIC = 6u; const M_GLASS = 7u; const M_LAMP = 8u; const M_GAUGE = 9u;
const M_BLACK = 10u; const M_EXHAUST = 11u; const M_SCREW = 12u; const M_PROP = 13u; const M_DISPLAY = 14u;
const M_SATIN = 15u; const M_PROPDISC = 16u; const M_PLUME = 17u; const M_TEX = 18u;
const P_FUSE = 1u; const P_WING = 2u; const P_CTRL = 3u; const P_COWL = 4u; const P_TAIL = 5u; const P_TREAD = 6u;
const P_LINING = 7u; const P_SEAT = 8u; const P_CARPET = 9u; const P_PANEL = 10u; const P_PLACARD = 11u; const P_KNURL = 12u;
const P_NACELLE = 13u; const P_LEGEND = 14u; const P_FLEECE = 15u; const P_SPINNER = 16u; const P_HORNET = 17u;
// The Hornet's cockpit (aircraft/fa18/pit.rs, pit18.wgsl).
const P_PIT = 18u; const P_MESH = 19u; const P_WEBBING = 20u; const P_NONSLIP = 21u; const P_STRIPE = 22u; const P_HOSE = 23u;
// A helicopter's rotor blade and blur disc (airframe.rs pat::BLADE, `blade_bend`, `rotor_disc`).
const P_BLADE = 24u;

// The paint of the aircraft being flown (aircraft::Paint, e.g. the Hornet's
// assets/fa18_paint.jpg): it seen from above, from below and from the left,
// layers 0 to 2, and for some from the right, layer 3 (the A350's also its
// body's own from the left and the right, 4 and 5: `a350_body_x`). PT.box: the rectangle
// each picture covers, across (and up the side views) and fore and aft; how
// far the pictures' edges are from the datum, ahead and below. PT.view.x: how
// many pictures (0: it has no paint); .y: how much relief its lines stand
// for; .z: how much its sheen follows its tone (a dark paint's panels).
@group(1) @binding(1) var t_paint: texture_2d_array<f32>;
// A downloaded aircraft's meshes bind its own textures there instead (fgmodel.rs):
// layer `layer` (< 0: none), repeating.
fn tex_at(uv: vec2f, layer: f32, dx: vec2f, dy: vec2f) -> vec4f {
  if (layer < -0.5) { return vec4f(1.0); }
  return textureSampleGrad(t_paint, s_aniso, fract(uv), i32(layer + 0.5), dx, dy);
}
// PT.a .. PT.d, PT.title: the paint scheme picked in the aircraft picker
// (aircraft::livery_uniform, each type's LIVERIES): four colours, the style in
// a.w (all zero when the type has none), and an airline's name, 8 bits a
// glyph with its length in the top byte (`title_ink`). b.w is the flown
// type's kind + 1: only that type reads the scheme (`livery_ours`).
struct Paint { box: vec4f, view: vec4f, a: vec4f, b: vec4f, c: vec4f, d: vec4f, title: vec4u };
@group(1) @binding(2) var<uniform> PT: Paint;

// Which aircraft is being drawn (aircraft::Spec::id, carried in glow.y): 0 the
// light single, 1 the 747, 2 the Hornet, 3 the Phantom, 4 the Raptor, 5 the Starship rocket. Its windows, wells,
// paint and panel lines differ. tint.y and tint.z carry the engines: how far the afterburners
// are lit, and how hard they are running dry (0 idle .. 1).
// specialisation, render.rs `specialise` rewrites these two lines. a kind under 99 is fixed.
const KIND: u32 = 99u;
// instrument faces and displays, 0 left out (drawn by their own pipeline), 1 drawn.
const INSTR: u32 = 1u;
fn kind() -> u32 { if (KIND < 99u) { return KIND; } return u32(O.glow.y + 0.5); }
// The fighters: modelled in Blender, their paint a picture, one blown canopy over a tub.
fn fighter() -> bool { return (kind() >= 2u && kind() <= 4u) || kind() == 7u; }
// The engines, of the aircraft being flown only (wreckage and parts that have come off carry a glow.x).
fn burner() -> f32 { return O.tint.y * step(O.glow.x, 0.001); }
fn dry_power() -> f32 { return O.tint.z * step(O.glow.x, 0.001); }

const WHITE_PAINT = vec3f(0.80, 0.80, 0.78);

struct VOut {
  // invariant so prepass and shading depth match
  @builtin(position) @invariant clip: vec4f,
  @location(0) P: vec3f,
  @location(1) N: vec3f,
  @location(2) col: vec4f,
  @location(3) uv: vec2f,
  @location(4) @interpolate(flat) mat: vec4f,
  @location(5) wear: f32,
  @location(6) L: vec3f,
  @location(7) Nl: vec3f,
};
struct GOut { @location(0) c: vec4f, @location(1) n: vec4f, @location(2) amb: f32 };
struct SOut { @builtin(position) clip: vec4f, @location(0) L: vec3f, @location(1) @interpolate(flat) mat: vec4f };

// The airframe's shape under load and after a hard hit, worked out in the
// body frame (so a deflected aileron bends with its wing about the bent hinge):
// the wing bent up in a parabola from the centreline to the tip's deflection,
// and a lasting dent, a smooth bowl pushed in along the blow, only on the
// faces turned to it (the far side of a fuselage stays put). The normal is
// tilted by the same displacement so the light shows the shape. Glass and a
// rocket's plume are left as they are.
struct Bent { p: vec3f, n: vec3f };
fn deform(p: vec3f, n: vec3f, mat: vec4f) -> Bent {
  let m = u32(mat.x + 0.5);
  let depth = O.crumple_dir.w;
  let dented = O.crumple.w > 0.001 && depth > 0.001;
  if (m == M_GLASS || m == M_PLUME || (!dented && O.flex.x == 0.0)) { return Bent(p, n); }
  let r0 = O.pose[0]; let r1 = O.pose[1]; let r2 = O.pose[2];
  let b = vec3f(dot(r0, vec4f(p, 1.0)), dot(r1, vec4f(p, 1.0)), dot(r2, vec4f(p, 1.0)));
  let nb = vec3f(dot(r0.xyz, n), dot(r1.xyz, n), dot(r2.xyz, n));
  var d = vec3f(0.0);
  // For a displacement d(b) the normal goes (to first order) to n - J^T n,
  // J the displacement's gradient.
  var jn = vec3f(0.0);
  let bend = O.flex.x;
  d.y += bend * b.x * b.x;
  jn.x += 2.0 * bend * b.x * nb.y;
  if (dented) {
    let rel = b - O.crumple.xyz;
    let dist = length(rel);
    let rad = O.crumple.w;
    if (dist < rad) {
      let t = 1.0 - dist / rad;
      let inward = normalize(O.crumple_dir.xyz);
      let facing = smoothstep(-0.1, 0.65, dot(nb, -inward));
      let wrinkle = nz(b * 5.5).x - 0.5;
      let k = depth * facing;
      d += inward * (k * t * t * (3.0 - 2.0 * t) * (1.0 + 0.12 * wrinkle));
      // (d/d dist of the smoothstep bowl, along the way out from its centre)
      jn += rel / max(dist, 1e-4) * (-k * 6.0 * t * (1.0 - t) / rad) * dot(inward, nb);
    }
  }
  // Back into the mesh frame: the pose's rotation is orthonormal, so its
  // transpose takes body-frame vectors back.
  let back = d.x * r0.xyz + d.y * r1.xyz + d.z * r2.xyz;
  let nn = nb - jn;
  return Bent(p + back, normalize(nn.x * r0.xyz + nn.y * r1.xyz + nn.z * r2.xyz));
}

// A helicopter's rotor as it is drawn (pat::BLADE; O.rotor from
// `Plane::rotor_draw`), in the mesh frame, which for these pieces is the
// body frame at rest: a blade bent along its span (uv.x the span fraction,
// uv.y chordwise toward the leading edge) by the tip's flap along the
// shaft's axis (rotor[0]), its lag along the way it moves (rotor[1]), both
// growing as the span squared, and twisted by rotor[2].x at the tip; the
// blur disc (uv the point in the rotor's plane) coned and tilted with the
// flapping (rotor[2]: coning, longitudinal, lateral) and sagging at the tips.
// (The radius of the types with such blades, m: the H145's, the UH-1H's.)
fn rotor_r() -> f32 { return select(5.40, 7.356, kind() == 19u); }
fn blade_bend(p: vec3f, uv: vec2f, mat: vec4f) -> vec3f {
  if (u32(mat.y + 0.5) != P_BLADE) { return p; }
  if (u32(mat.x + 0.5) == M_PROPDISC) {
    let r = length(uv);
    let psi = atan2(uv.y, uv.x);
    let b = O.rotor[2];
    let s = r / max(mat.w, 0.1);
    return p + O.rotor[0].xyz * (r * (b.x + b.y * cos(psi) + b.z * sin(psi)) + O.rotor[0].w * s * s);
  }
  let s2 = uv.x * uv.x;
  var q = p + O.rotor[0].xyz * (O.rotor[0].w * s2 + O.rotor[2].x * uv.x * uv.y) + O.rotor[1].xyz * (O.rotor[1].w * s2);
  // A crease where it struck something (`Blade::kinked`): outboard of span
  // rotor[2].y bent up by rotor[2].z and back by rotor[2].w (rad).
  let k = O.rotor[2];
  if (k.y > 0.0 && uv.x > k.y - 0.02) {
    let e = uv.x - k.y;
    let t = select((e + 0.02) * (e + 0.02) / 0.08, e, e > 0.02) * rotor_r();
    var out = cross(O.rotor[1].xyz, O.rotor[0].xyz);
    out = out * sign(dot(out, p));
    q += O.rotor[0].xyz * (sin(k.z) * t) - O.rotor[1].xyz * (sin(k.w) * cos(k.z) * t) + out * ((cos(k.z) * cos(k.w) - 1.0) * t);
  }
  return q;
}
// The normal of a creased blade, turned up with its outer part.
fn blade_nrm(n: vec3f, p: vec3f, uv: vec2f, mat: vec4f) -> vec3f {
  let k = O.rotor[2];
  if (u32(mat.y + 0.5) != P_BLADE || u32(mat.x + 0.5) == M_PROPDISC || k.y <= 0.0 || uv.x < k.y) { return n; }
  var out = cross(O.rotor[1].xyz, O.rotor[0].xyz);
  out = out * sign(dot(out, p));
  let up = O.rotor[0].xyz;
  let a = dot(n, out);
  let b = dot(n, up);
  let c = cos(k.z);
  let s = sin(k.z);
  return n + out * (a * c - b * s - a) + up * (a * s + b * c - b);
}

@vertex fn vs(@location(0) pos: vec3f, @location(1) nrm: vec3f, @location(2) col: vec4f, @location(3) uv: vec2f, @location(4) mat: vec4f) -> VOut {
  // (A rocket's plume is as wide as the engines burning make it, and spreads in thin air.)
  let bent = deform(blade_bend(pos, uv, mat), blade_nrm(nrm, pos, uv, mat), mat);
  var at = bent.p;
  if (kind() == 5u && u32(mat.x + 0.5) == M_PLUME) { at = vec3f(pos.xy * rocket_spread(pos), pos.z); }
  if (kind() == 16u && u32(mat.x + 0.5) == M_PLUME) { at = vec3f(X15_NOZZLE.xy + (pos.xy - X15_NOZZLE.xy) * x15_spread(pos.z), pos.z); }
  let P = (O.model * vec4f(at, 1.0)).xyz;
  let N = (O.model * vec4f(bent.n, 0.0)).xyz;
  return VOut(G.view_proj * vec4f(P, 1.0), P, N, col, uv, mat, mat.z, pos, nrm);
}
@vertex fn vs_shadow(@location(0) pos: vec3f, @location(1) nrm: vec3f, @location(3) uv: vec2f, @location(4) mat: vec4f) -> SOut {
  let at = deform(blade_bend(pos, uv, mat), nrm, mat).p;
  return SOut(CS.vp * vec4f((O.model * vec4f(at, 1.0)).xyz, 1.0), pos, mat);
}
@fragment fn fs_shadow(in: SOut) {
  // Sunlight comes in through the windows, the gear wells stay open, and
  // nothing is cast by what has been torn off.
  // (The A380's windows and wells, which `window` and `well` cut in its
  // specialised shader only, asked for here: its shadows are this shader's.
  // Its wing gear passes through the lower wing skin, as the 747's.)
  if (kind() == 15u) {
    let pt = u32(in.mat.y + 0.5);
    let wl = well_a380(in.L) < 0.0;
    if ((pt == P_WING && wl) || ((pt == P_FUSE || pt == P_COWL || pt == P_LINING) && (window_a380(in.L) < 0.0 || (pt != P_LINING && wl)))) { discard; }
  }
  if (kind() == 17u) {
    let pt = u32(in.mat.y + 0.5);
    if ((pt == P_FUSE || pt == P_COWL || pt == P_LINING) && window_pa28(in.L) < 0.0) { discard; }
  }
  if (kind() == 19u) {
    let pt = u32(in.mat.y + 0.5);
    if ((pt == P_FUSE || pt == P_COWL || pt == P_LINING) && window_uh1(in.L) < 0.0) { discard; }
  }
  if (cut_here(in.L, u32(in.mat.y + 0.5)) || u32(in.mat.x + 0.5) == M_GLASS || u32(in.mat.x + 0.5) == M_PROPDISC || u32(in.mat.x + 0.5) == M_PLUME || tear_d(in.L) > 0.0) { discard; }
}

// ---------------------------------------------------------------- helpers

fn sat(x: f32) -> f32 { return clamp(x, 0.0, 1.0); }
fn nz(p: vec3f) -> vec4f { return textureSampleLevel(t_noise, s_repeat, p, 0.0); }
fn seg_d(p: vec2f, a: vec2f, b: vec2f) -> f32 {
  let pa = p - a;
  let ba = b - a;
  let h = clamp(dot(pa, ba) / max(dot(ba, ba), 1e-9), 0.0, 1.0);
  return length(pa - ba * h);
}
fn line(d: f32, w: f32) -> f32 { return exp(-d * d / (w * w)); }
fn rot2(p: vec2f, a: f32) -> vec2f { let c = cos(a); let s = sin(a); return vec2f(c * p.x - s * p.y, s * p.x + c * p.y); }
// A row of round-headed rivets along `along`, `across` from the row: 0..1 dome.
fn rivets(along: f32, across: f32, pitch: f32, r: f32) -> f32 {
  let a = (fract(along / pitch + 0.5) - 0.5) * pitch;
  return max(0.0, 1.0 - (a * a + across * across) / (r * r));
}

// Exact signed distance to a polygon of n <= 5 points (negative inside).
fn sd_poly(p: vec2f, vin: array<vec2f, 5>, n: i32) -> f32 {
  var v = vin;
  var d = dot(p - v[0], p - v[0]);
  var s = 1.0;
  var j = n - 1;
  for (var i = 0; i < n; i++) {
    let e = v[j] - v[i];
    let w = p - v[i];
    let b = w - e * clamp(dot(w, e) / dot(e, e), 0.0, 1.0);
    d = min(d, dot(b, b));
    let c1 = p.y >= v[i].y;
    let c2 = p.y < v[j].y;
    let c3 = e.x * w.y > e.y * w.x;
    if ((c1 && c2 && c3) || (!c1 && !c2 && !c3)) { s = -s; }
    j = i;
  }
  return s * sqrt(d);
}
fn quad(a: vec2f, b: vec2f, c: vec2f, d: vec2f) -> array<vec2f, 5> { return array<vec2f, 5>(a, b, c, d, a); }

// Window openings (negative inside); matches c172::window / b747::window.
fn window(p: vec3f) -> f32 {
  if (kind() == 1u) { return window747(p); }
  // The H145: its glazing (window_h145, small enough for the generic shader too).
  if (kind() == 18u) { return window_h145(p); }
  // The Huey's (window_uh1, skinuh1.wgsl), in its specialised shader only, as the
  // Archer's below.
  if (kind() == 19u) {
    if (KIND == 19u) { return window_uh1(p); }
    return 1.0;
  }
  if (kind() == 10u) { return window_bonanza(p); }
  // The Archer's windows (window_pa28), in its specialised shader only, as the
  // A380's (see relief320): in the generic one, which draws it only until that is
  // built or as another player's, its code took the pixel shader past what the
  // Windows CI's WARP survives (device lost). That one cuts none (its glass: tex_glass).
  if (kind() == 17u) {
    if (KIND == 17u) { return window_pa28(p); }
    return 1.0;
  }
  // C-130: the flight deck's windows cut in the nose skin (c130::dims::window).
  if (kind() == 11u) { return window_c130(p); }
  // A380: the flight deck's windows cut in the nose skin (a380::dims::window,
  // skin380.wgsl), in its specialised shader only (see relief320); the generic
  // one, which draws it only until that is built or as another player's, cuts
  // none (its glass: tex_glass).
  if (kind() == 15u) {
    if (KIND == 15u) { return window_a380(p); }
    return 1.0;
  }
  // (The Robin's canopy is a glass piece of its own, all of it clear.)
  if (kind() == 8u) { return -1.0; }
  // A fighter's canopy is blown glass: all of it is window.
  if (fighter()) { return -1.0; }
  // (The X-15's two windows are a glass piece of their own.)
  if (kind() == 16u) { return -1.0; }
  // (Concorde's windscreen, side windows and visor are glass pieces of their own.)
  if (kind() == 6u) { return -1.0; }
  // (So are the G650's windshield, side windows and cabin windows: its skin has the openings cut in it.)
  if (kind() == 9u) { return -1.0; }
  // (And the A350's and the A320's: their six flight deck windows and its cabin windows.)
  if (kind() == 12u || kind() == 13u) { return -1.0; }
  // (And the B-2's four panes.)
  if (kind() == 14u) { return -1.0; }
  let zy = vec2f(p.z, p.y);
  var d = sd_poly(zy, array<vec2f, 5>(vec2f(-1.72, 0.31), vec2f(-1.52, 0.07), vec2f(-1.03, 0.64), vec2f(-1.0, 0.80), vec2f(-1.75, 0.80)), 5) + 0.01;
  if (abs(p.x) > 0.3 && p.y < 0.6) {
    d = min(d, sd_poly(zy, quad(vec2f(-1.36, 0.12), vec2f(-0.60, 0.12), vec2f(-0.60, 0.48), vec2f(-0.98, 0.48)), 4) - 0.04);
    d = min(d, sd_poly(zy, quad(vec2f(-0.42, 0.12), vec2f(0.62, 0.12), vec2f(0.42, 0.48), vec2f(-0.42, 0.48)), 4) - 0.04);
  }
  if (p.y > 0.35) {
    d = min(d, sd_poly(vec2f(p.z, p.x), quad(vec2f(0.84, -0.30), vec2f(1.48, -0.17), vec2f(1.48, 0.17), vec2f(0.84, 0.30)), 4) - 0.04);
  }
  return d;
}
// Landing gear wells (only the skin has them); matches c172::well / b747::well.
fn well(p: vec3f) -> f32 {
  if (kind() == 1u) { return well747(p); }
  // (The H145 and the Huey stand on skids.)
  if (kind() == 18u || kind() == 19u) { return 1.0; }
  if (kind() == 10u) { return well_bonanza(p); }
  // (The Archer's gear is fixed.)
  if (kind() == 17u) { return 1.0; }
  // C-130: the nose well and the main wells in the sponsons (c130::dims::well).
  if (kind() == 11u) { return well_c130(p); }
  // A380: the nose, wing gear and body gear wells (a380::dims::well, skin380.wgsl),
  // in its specialised shader only, as its windows.
  if (kind() == 15u) {
    if (KIND == 15u) { return well_a380(p); }
    return 1.0;
  }
  if (kind() == 8u) { return 1.0; }
  // (The G650's wells are cut into its exported skin.)
  if (kind() == 9u) { return 1.0; }
  if (kind() == 12u || kind() == 13u) { return 1.0; }
  var d = 1.0;
  // The Cessna's nose cap: the cooling inlets and the landing lights' recess (c172::INLET, CHIN).
  if (kind() == 0u && p.z < -3.0) {
    let a = abs(vec2f(abs(p.x) - 0.292, p.y - 0.050)) - vec2f(0.056, 0.026);
    let b = abs(vec2f(p.x, p.y + 0.350)) - vec2f(0.083, 0.009);
    d = min(length(max(a, vec2f(0.0))) + min(max(a.x, a.y), 0.0) - 0.040, length(max(b, vec2f(0.0))) + min(max(b.x, b.y), 0.0) - 0.045);
  }
  if (p.y < -0.40) {
    // (Convex outlines, each the farthest of its edges' distances. As polygons in
    // sd_poly's loop, Apple's Metal compiler built the Cessna's specialised shader
    // so that specks of the belly went missing round them.)
    d = min(d, max(abs(p.z + 2.4575) - 0.5425, abs(p.x) - 0.135) + 0.005);
    let q = vec2f(p.z, abs(p.x));
    let trough = max(max(0.215 - q.x, q.x - 1.15), max(dot(q - vec2f(0.215, 0.37), vec2f(-0.19612, -0.98060)), dot(q - vec2f(0.215, 0.55), vec2f(0.13043, 0.99146))));
    let bay = max(max(max(1.14 - q.x, q.x - 1.545), 0.03 - q.y), max(dot(q - vec2f(1.27, 0.505), vec2f(0.26312, 0.96478)), dot(q - vec2f(1.14, 0.44), vec2f(-0.44722, 0.89446))));
    d = min(d, min(trough, bay) + 0.005);
  }
  return d;
}
fn cut_here(L: vec3f, pt: u32) -> bool {
  // Nothing else is cut out of the Robin's skin: it simply stops under the canopy.
  if (kind() == 8u) { return pt == P_COWL && inlet_dr400(L) < 0.0; }
  // C-130: as the default below: the skin (fuselage and sponsons, pat FUSE) and
  // the lining are cut by window_c130 and the skin by well_c130; its nacelles
  // use pat NACELLE, which is not cut.
  // The 747's and the A380's wing gear pass through the lower wing skin as well.
  let wing_well = (kind() == 1u || KIND == 15u) && pt == P_WING && well(L) < 0.0;
  return wing_well || ((pt == P_FUSE || pt == P_COWL || pt == P_LINING) && (window(L) < 0.0 || (pt != P_LINING && well(L) < 0.0)));
}
fn torn() -> bool { return O.dmg.x != 0.0 || O.dmg.y != 0.0; }
// Signed distance past the piece's break(s): positive where it has been torn
// away. The edge wanders by dmg.w, the same way on both sides of the break,
// so the stump and the part that left share one ragged line.
fn tear_d(L: vec3f) -> f32 {
  if (!torn()) { return -1e3; }
  let jag = O.dmg.w;
  // A few big jags, torn skin between them, and fine shredding along the edge.
  let n1 = (nz(L * 1.4).r - 0.5) * 1.6 + (nz(L * 4.5).b - 0.5) * 0.7;
  let n2 = nz(L * 16.0).g - 0.5;
  var s = -1e3;
  for (var i = 0; i < 2; i++) {
    let m = select(O.dmg.x, O.dmg.y, i == 1);
    if (m == 0.0) { continue; }
    let t = O.tear[i];
    var q = L;
    if (abs(m) > 1.5) { q.x = abs(q.x); }
    var v = dot(q, t.xyz) - t.w + n1 * jag + n2 * jag * 0.35;
    if (m < 0.0) { v = -v; }
    s = max(s, v);
  }
  return s;
}
// Cabin door outline in (z, y).
fn door(L: vec3f) -> f32 {
  return sd_poly(vec2f(L.z, L.y), array<vec2f, 5>(vec2f(-1.47, -0.42), vec2f(-0.47, -0.42), vec2f(-0.47, 0.59), vec2f(-0.99, 0.59), vec2f(-1.47, 0.03)), 5);
}
fn baggage_door(L: vec3f) -> f32 {
  let q = vec2f(L.z - 1.25, L.y + 0.14);
  let b = abs(q) - vec2f(0.20, 0.17) + 0.03;
  return length(max(b, vec2f(0.0))) + min(max(b.x, b.y), 0.0) - 0.03;
}

// ---------------------------------------------------------------- lettering

// Keep dynamically indexed font data in a uniform. Inlining the tables at
// every label can exhaust the Asahi shader compiler's register allocator.
struct StrokeFont {
  segments: array<vec4f, 246>,
  starts: array<vec4u, 14>,
  strings: array<vec4u, STRING_COUNT>,
};
@group(1) @binding(3) var<uniform> font: StrokeFont;

fn glyph_start(g: u32) -> u32 { return font.starts[g / 4u][g % 4u]; }
fn glyph_d(g: u32, p: vec2f) -> f32 {
  var d = 1e3;
  let s = glyph_start(g);
  let e = glyph_start(g + 1u);
  for (var i = s; i < e; i++) {
    let q = font.segments[i];
    d = min(d, seg_d(p, q.xy, q.zw));
  }
  return d;
}
// A packed string (4 bits a glyph, first lowest) at p in glyph units: glyphs
// are 1 wide, 2 tall, 1.45 apart. Returns ink coverage.
fn text(p: vec2f, code: u32, n: u32, stroke: f32, aa: f32) -> f32 {
  if (p.y < -0.6 || p.y > 2.6 || p.x < -0.6) { return 0.0; }
  let k = i32(floor((p.x + 0.225) / 1.45));
  if (k < 0 || k >= i32(n)) { return 0.0; }
  let g = (code >> (4u * u32(k))) & 15u;
  let d = glyph_d(g, vec2f(p.x - f32(k) * 1.45, p.y));
  return 1.0 - smoothstep(stroke - aa, stroke + aa, d);
}
fn num_code(v: u32) -> vec2u {
  var digs = array<u32, 6>(0u, 0u, 0u, 0u, 0u, 0u);
  var x = v;
  var n = 0u;
  loop {
    digs[n] = x % 10u;
    x = x / 10u;
    n = n + 1u;
    if (x == 0u || n >= 6u) { break; }
  }
  var code = 0u;
  for (var i = 0u; i < n; i++) { code = code | (digs[n - 1u - i] << (4u * i)); }
  return vec2u(code, n);
}
// A string centred on c, glyph height h (same units as p).
fn label_code(p: vec2f, c: vec2f, code: u32, n: u32, h: f32, aa: f32) -> f32 {
  let s = h * 0.5;
  let w = (f32(n) * 1.45 - 0.45) * s;
  return text((p - c + vec2f(w * 0.5, h * 0.5)) / s, code, n, 0.17, aa / s + 0.02);
}
fn pack(a: u32, b: u32, c: u32, d: u32, e: u32, f: u32) -> u32 {
  return a | (b << 4u) | (c << 8u) | (d << 12u) | (e << 16u) | (f << 20u);
}

// ---------------------------------------------------------------- paint scheme

fn livery(L: vec3f, aa: f32, pt: u32) -> vec3f {
  if (kind() == 1u) { return livery747(L, aa, pt); }
  if (kind() == 8u) { return livery_dr400(L, aa, pt); }
  if (kind() == 10u) { return livery_bonanza(L, aa, pt); }
  // (The Archer's schemes in its specialised shader only, see window_pa28 above; the
  // generic one paints it in the scheme's main colour.)
  if (kind() == 17u) {
    if (KIND == 17u) { return livery_pa28(L, aa, pt); }
    return select(WHITE_PAINT, PT.b.rgb, livery_style() > 0u);
  }
  // C-130: its own scheme (livery_c130).
  if (kind() == 11u) { return livery_c130(L, aa, pt); }
  // The H145's schemes in its specialised shader only (as the Archer's); the
  // generic one paints it in the scheme's main colour.
  if (kind() == 18u) {
    if (KIND == 18u) { return livery_h145(L, aa, pt); }
    return select(WHITE_PAINT, PT.a.rgb, livery_style() > 0u);
  }
  // The Huey's schemes (skinuh1.wgsl), the same way.
  if (kind() == 19u) {
    if (KIND == 19u) { return livery_uh1(L, aa, pt); }
    return select(WHITE_PAINT, PT.a.rgb, livery_style() > 0u);
  }
  // A380: its own schemes (livery_a380, skin380.wgsl), in its specialised shader
  // only (see relief320); the generic one, which draws it only until that is
  // built or as another player's, paints it plain white with grey wings.
  if (kind() == 15u) {
    if (KIND == 15u) { return livery_a380(L, aa, pt); }
    return select(WHITE_PAINT, A380_GREY, pt == P_WING || pt == P_CTRL);
  }
  // The Cessna: white, and the scheme picked for it (PT.a: main colour, w 1
  // if painted; PT.b: the pinstripe).
  var c = WHITE_PAINT;
  let ax = abs(L.x);
  // (Another type flown: the default navy and red.)
  let ours = livery_ours();
  let painted = !ours || PT.a.w > 0.5;
  let prim = select(vec3f(0.010, 0.024, 0.075), PT.a.rgb, ours);
  let trim = select(vec3f(0.34, 0.018, 0.012), PT.b.rgb, ours);
  let fin = ax < 0.15 && L.y > 0.33 && L.z > 2.8;
  // No scheme: no paint at all, the airframe in bare aluminium (made metallic
  // in the material switch, `bare_c172`), only the registration painted on.
  if (!painted) { c = vec3f(0.62, 0.63, 0.65); }
  if (painted) {
    // Cheat line along the fuselage, sweeping up the tail cone: a broad band,
    // a pinstripe over it and a thin line of the main colour under it. (Not on
    // the stabiliser's root or the wing, which reach into its box.)
    if (!fin && ax < 0.62 && L.y < 0.62 && L.z > -3.16 && L.z < 4.7 && pt != P_TAIL && pt != P_CTRL && pt != P_WING) {
      let zz = max(L.z - 1.0, 0.0);
      let yc = -0.18 + zz * zz * 0.045;
      let dy = L.y - yc;
      let taper = smoothstep(-3.13, -2.55, L.z);
      let hw = 0.065 * taper;
      let band = smoothstep(hw + aa, hw - aa, abs(dy));
      let pin = smoothstep(0.009 * taper + aa, 0.009 * taper - aa, abs(dy - 0.095 * taper));
      let low = smoothstep(0.007 * taper + aa, 0.007 * taper - aa, abs(dy + 0.090 * taper));
      c = mix(c, prim, max(band, low) * step(0.001, taper));
      c = mix(c, trim, pin * step(0.001, taper));
    }
    if (fin) {
      let band = smoothstep(aa, -aa, abs(L.y - 1.09) - 0.07);
      let pin = smoothstep(aa, -aa, abs(L.y - 1.205) - 0.014);
      c = mix(c, prim, max(band, smoothstep(1.69 - aa, 1.69 + aa, L.y)));
      c = mix(c, trim, pin);
    }
    // Wing and stabiliser tips, spinner.
    if (ax > 5.26 && L.y > 0.5) { c = prim; }
    if (ax > 1.53 && L.z > 3.3 && L.y > -0.1 && L.y < 0.3) { c = prim; }
    if (L.z < -3.178 && pt != P_COWL) { c = prim; }
  }
  // Registration on both sides of the tail cone, reading nose-to-tail on the
  // left and tail-to-nose on the right as painted: in the scheme's colour, or
  // black on a bare aeroplane.
  if (ax > 0.1 && L.z > 1.6 && L.z < 3.0 && L.y > 0.0 && L.y < 0.3) {
    let tx = (2.25 - L.z) * sign(L.x) + 0.44;
    let reg = pack(10u, 4u, 1u, 9u, 6u, 12u);
    let ink = text(vec2f(tx, L.y - 0.045) / 0.09, reg, 6u, 0.19, aa / 0.09 + 0.01);
    c = mix(c, select(vec3f(0.012, 0.012, 0.014), prim, painted), ink);
  }
  return c;
}

// The Cessna with no paint scheme: its skin is bare aluminium.
fn bare_c172() -> bool { return kind() == 0u && livery_ours() && PT.a.w < 0.5; }

// Whether the scheme in PT is this aircraft's: it is the flown type's, and
// the uniform is shared by everything drawn (multiplayer aircraft, wreckage).
fn livery_ours() -> bool { return u32(PT.b.w + 0.5) == kind() + 1u; }
// The style of the scheme picked (PT.a.w; 0 when none was sent, or for
// another type than the flown one).
fn livery_style() -> u32 { return select(0u, u32(PT.a.w + 0.5), livery_ours()); }
// The airline's name (PT.title) centred on c, glyph height h, stroke half
// width w in glyph units: ink coverage.
fn title_ink(p: vec2f, c: vec2f, h: f32, w: f32, aa: f32) -> f32 {
  let n = PT.title.w >> 24u;
  if (n == 0u) { return 0.0; }
  let s = h * 0.5;
  let q = (p - c + vec2f((f32(n) * 1.45 - 0.45) * s * 0.5, s)) / s;
  if (q.x < -0.6 || q.x > f32(n) * 1.45 || q.y < -0.6 || q.y > 2.6) { return 0.0; }
  let k = u32(max(floor((q.x + 0.225) / 1.45), 0.0));
  if (k >= n) { return 0.0; }
  let g = (PT.title[k / 4u] >> (8u * (k % 4u))) & 255u;
  if (g == 15u) { return 0.0; }
  let e = aa / s + 0.02;
  return 1.0 - smoothstep(w - e, w + e, glyph_d(g, vec2f(q.x - f32(k) * 1.45, q.y)));
}

// (The Robin DR 400's skin: skindr400.wgsl.)

// Grime, exhaust soot, oil and fuel stains, fading: everything a few hundred
// hours of flying leaves on the paint. Returns (colour, extra roughness).
fn weather(L: vec3f, N: vec3f, base: vec3f) -> vec4f {
  var c = base;
  let n = nz(L * 0.35);
  let belly = sat(-N.y * 1.5 + 0.2);
  c *= 1.0 - (0.03 + 0.07 * belly) * n.g;
  if (kind() == 1u) { return weather747(L, N, c, belly, n); }
  if (kind() == 8u) { return weather_dr400(L, N, c, belly); }
  if (kind() == 10u) { return weather_bonanza(L, N, c, belly); }
  // (The Archer's in its specialised shader only, see window_pa28.)
  if (kind() == 17u) {
    if (KIND == 17u) { return weather_pa28(L, N, c, belly); }
    return vec4f(c, 0.0);
  }
  if (kind() == 18u) {
    if (KIND == 18u) { return weather_h145(L, N, c, belly); }
    return vec4f(c, 0.0);
  }
  if (kind() == 19u) {
    if (KIND == 19u) { return weather_uh1(L, N, c, belly); }
    return vec4f(c, 0.0);
  }
  // C-130: exhaust soot under the wings, oil, hydraulic grime (weather_c130; not the Cessna's).
  if (kind() == 11u) { return weather_c130(L, N, c, belly, n); }
  // A380: soot behind the Trents, gear bay and drain stains (weather_a380, skin380.wgsl;
  // not the Cessna's), in its specialised shader only.
  if (kind() == 15u) {
    if (KIND == 15u) { return weather_a380(L, N, c, belly, n); }
    return vec4f(c, 0.0);
  }
  // Soot from the exhaust stack streaking back along the belly.
  let d = L.z + 2.1;
  if (d > 0.0 && L.y < -0.2) {
    let cx = 0.335 - min(d, 1.8) * 0.12;
    let spread = 0.05 + d * 0.07;
    let streak = nz(vec3f(L.x * 7.0, L.y * 7.0, L.z * 0.35)).r;
    // (squared by hand: pow of a negative number is undefined, and came out as black specks)
    let off = (L.x - cx) / spread;
    let soot = exp(-off * off) * exp(-d / 1.6) * sat(belly * 1.5) * (0.55 + 0.6 * streak);
    c = mix(c, vec3f(0.035, 0.03, 0.026), sat(soot * 1.2));
  }
  // Oil mist from the breather along the belly centreline.
  if (L.y < -0.45 && L.z > -2.2 && L.z < 1.5) {
    let oil = exp(-L.x * L.x / 0.03) * exp(-(L.z + 2.1) / 1.4) * (0.4 + 0.6 * nz(vec3f(L.x * 5.0, 0.0, L.z * 0.5)).b);
    c = mix(c, c * vec3f(0.62, 0.52, 0.36), sat(oil * 0.6));
  }
  // Blue streaks of spilt avgas behind the fuel caps.
  if (L.y > 0.6 && abs(abs(L.x) - 1.55) < 0.12 && L.z > -0.5 && L.z < 0.3) {
    let off = (abs(L.x) - 1.55) / 0.035;
    let f = exp(-off * off) * smoothstep(-0.47, -0.42, L.z) * exp(-(L.z + 0.42) / 0.25) * nz(vec3f(L.x * 18.0, 0.0, L.z * 2.0)).r;
    c = mix(c, c * vec3f(0.72, 0.84, 1.0), sat(f * 1.6));
  }
  return vec4f(c, 0.08 * belly * n.b);
}


// ---------------------------------------------------------------- surface relief

fn chord_at(s: f32) -> f32 { return select(1.65 - 0.5 * (s - 2.55) / 2.95, 1.65, s <= 2.55); }


// Height (m), seam dirt, rivet coverage, for the surface pattern.
// constant tables live in constant memory, not copied per pixel.
const FUSE_STATIONS = array<f32, 8>(-1.98, 0.92, 1.52, 2.12, 2.72, 3.32, 3.92, 4.40);
const LAPS747 = array<f32, 4>(1.7, 3.6, 5.6, 7.7);
const CHORDS747 = array<f32, 5>(0.44, 1.36, 2.48, 4.94, 6.06);
fn relief(pt: u32, uv: vec2f, L: vec3f, Nl: vec3f, px: f32) -> vec3f {
  if (kind() == 1u) { return relief747(pt, uv, L, Nl, px); }
  // The Cessna's skin, in its specialised shader (relief172); the generic one keeps the plainer relief below.
  if (KIND == 0u) {
    if (pt >= 1u && pt <= 5u) { return relief172(pt, uv, L, Nl, px); }
  }
  // The Robin is wood and fabric: no rivets, no laps (its cabin keeps its
  // upholstery, carpet, crinkle paint and knurling).
  // (in its specialised shader only; in the generic one, another player's, it is smooth)
  if (kind() == 8u && pt <= 6u) {
    if (KIND == 8u) { return relief_dr400(pt, uv, L, px); }
    return vec3f(0.0);
  }
  // The Bonanza: flush-riveted aluminium (its cabin keeps the shared patterns below).
  if (kind() == 10u && pt <= 6u) {
    // (its thin sheet and pressed beads in its specialised shader only, skinbonanza.wgsl)
    if (KIND == 10u) { return sheet_bonanza(pt, uv, L, Nl, px); }
    return relief_bonanza(pt, uv, L, Nl, px);
  }
  // The Archer: riveted aluminium, glassfibre cowl and fairings, beaded control surfaces.
  // (In its specialised shader only, see window_pa28.)
  if (kind() == 17u && pt <= 6u) {
    if (KIND == 17u) { return relief_pa28(pt, uv, L, Nl, px); }
    return vec3f(0.0);
  }
  // The H145: composite panels, its doors' gaps, the cowlings' fasteners (in its specialised shader only).
  if (kind() == 18u && pt <= 6u) {
    if (KIND == 18u) { return relief_h145(pt, uv, L, Nl, px); }
    return vec3f(0.0);
  }
  // The Starship's welds and tiles (in its specialised shader only, skinstarship.wgsl).
  if (kind() == 5u) {
    if (KIND == 5u) { return relief_starship(pt, L, Nl, px); }
    return vec3f(0.0);
  }
  // The Huey: riveted aluminium (in its specialised shader only).
  if (kind() == 19u && pt <= 6u) {
    if (KIND == 19u) { return relief_uh1(pt, uv, L, Nl, px); }
    return vec3f(0.0);
  }
  // C-130: its own panel lines and rivets (relief_c130; not the Cessna's).
  // (its sheet's lie between the rows in its specialised shader only, skinc130.wgsl)
  if (kind() == 11u && (pt <= 6u || pt == P_NACELLE)) {
    if (KIND == 11u) { return sheet_c130(pt, L, Nl, px); }
    return relief_c130(pt, L, Nl, px);
  }
  // A380: its own panel lines and fasteners (relief_a380, skin380.wgsl; not the
  // Cessna's), in its specialised shader only.
  if (kind() == 15u && (pt <= 6u || pt == P_NACELLE)) {
    if (KIND == 15u) { return relief_a380(pt, uv, L, Nl, px); }
    return vec3f(0.0);
  }
  var h = 0.0;
  var dirt = 0.0;
  var rv = 0.0;
  let gw = max(0.0007, px * 0.9);
  let ga = 0.00045 * min(1.0, 0.0012 / gw);
  let rr = 0.0024;
  let rf = 1.0 - smoothstep(rr * 0.5, rr * 1.6, px);
  switch pt {
    case 1u: { // fuselage
      let z = uv.x;
      let s = abs(uv.y);
      for (var i = 0; i < 8; i++) {
        let dz = z - FUSE_STATIONS[i];
        if (abs(dz) < 0.04) {
          h -= ga * line(dz, gw);
          dirt += line(dz, gw * 2.5);
          rv = max(rv, rivets(s, abs(abs(dz) - 0.012), 0.027, rr) * rf);
        }
      }
      if (L.y < -0.4 && z > -1.9 && z < 0.9) {
        for (var i = 0; i < 3; i++) {
          let dz = z - (-1.25 + f32(i) * 0.75);
          h -= ga * line(dz, gw);
          dirt += line(dz, gw * 2.5);
          rv = max(rv, rivets(s, abs(abs(dz) - 0.012), 0.027, rr) * rf);
        }
      }
      if (z > 0.92) {
        for (var i = 0; i < 2; i++) {
          let ds = s - select(1.25, 0.6, i == 0);
          h -= ga * line(ds, gw);
          dirt += line(ds, gw * 2.0);
          rv = max(rv, rivets(z, abs(ds - 0.011), 0.027, rr) * rf);
        }
        // Single rows of rivets on the stringers between the laps.
        let k = (fract(s / 0.21) - 0.5) * 0.21;
        rv = max(rv, rivets(z, k, 0.04, rr * 0.9) * rf * 0.8);
      }
      if (abs(L.x) > 0.35) {
        let dd = door(L);
        h -= ga * 1.8 * line(dd, gw * 1.3);
        dirt += line(dd, gw * 3.0);
        if (L.x < 0.0) {
          let bd = baggage_door(L);
          h -= ga * 1.6 * line(bd, gw * 1.2);
          dirt += line(bd, gw * 2.5);
        }
      }
      h += rv * 0.0006;
    }
    case 2u, 5u: { // wing, tail surfaces
      let s = abs(uv.x);
      let av = abs(uv.y);
      let tail = pt == 5u;
      let c = select(chord_at(s), 1.0, tail);
      let xc = av / c;
      let rib_p = select(0.305, 0.21, tail);
      let rib0 = select(0.62, 0.15, tail);
      if (s > rib0 && s < select(5.24, 1.6, tail)) {
        let d = (fract((s - rib0) / rib_p + 0.5) - 0.5) * rib_p;
        rv = max(rv, rivets(av, d, 0.03, rr) * rf);
      }
      let spar = select(0.25 * c, 0.20, tail);
      rv = max(rv, rivets(s, av - spar, 0.03, rr) * rf);
      if (!tail) {
        rv = max(rv, rivets(s, av - 0.66 * c, 0.03, rr) * rf);
        let le = av - 0.13 * c;
        h -= ga * line(le, gw);
        dirt += line(le, gw * 2.0);
        rv = max(rv, rivets(s, abs(le + 0.012), 0.025, rr) * rf);
        for (var i = 0; i < 3; i++) {
          let ds = s - select(select(5.28, 3.9, i == 1), 2.55, i == 0);
          h -= ga * line(ds, gw);
          dirt += line(ds, gw * 2.0);
          if (i < 2) { rv = max(rv, rivets(av, abs(ds) - 0.012, 0.027, rr) * rf); }
        }
      }
      h += rv * 0.0006;
    }
    case 3u: { // control surfaces: stiffening beads across the span
      let d = (fract(abs(uv.x) / 0.075) - 0.5) * 0.075;
      h += 0.0009 * line(d, max(0.0045, px));
      dirt += 0.3 * line(abs(d) - 0.007, gw * 2.0);
    }
    case 4u: { // cowling
      let lines = array<f32, 2>(L.z + 2.975, L.y + 0.085);
      for (var i = 0; i < 2; i++) {
        let d = lines[i];
        h -= ga * 1.4 * line(d, gw);
        dirt += line(d, gw * 2.5);
      }
      if (L.y > 0.15) {
        let q = vec2f(L.z + 2.36, L.x);
        let b = abs(q) - vec2f(0.12, 0.10);
        let od = length(max(b, vec2f(0.0))) + min(max(b.x, b.y), 0.0);
        h -= ga * 1.5 * line(od, gw);
        dirt += line(od, gw * 2.0);
      }
    }
    case 7u: { // cabin lining: door gaps, headliner seams, grain
      if (kind() == 8u) {
        // The Robin's vinyl side panels: a stitched seam under the sill and a coarser grain.
        let d = L.y + 0.035;
        h -= 0.0012 * line(d, max(0.0018, px));
        let st = step(0.5, fract(L.z / 0.006)) * line(abs(d) - 0.006, max(0.0006, px));
        h -= 0.0002 * st;
        dirt += 0.6 * line(d, max(0.004, px * 2.0)) + 0.3 * st;
        h += 0.00025 * nz(L * 70.0).r * (1.0 - smoothstep(0.0004, 0.0016, px));
      }
      if (kind() != 8u && abs(L.x) > 0.35) {
        let dd = door(L);
        h -= 0.0015 * line(dd, max(0.0015, px));
        dirt += line(dd, max(0.003, px * 2.0));
      }
      if (kind() != 8u && L.y > 0.46) {
        let d = (fract((L.z + 0.6) / 0.42) - 0.5) * 0.42;
        h -= 0.001 * line(d, max(0.004, px));
        dirt += 0.5 * line(d, 0.006);
      }
      h += 0.00015 * nz(L * 40.0).r * (1.0 - smoothstep(0.0005, 0.002, px));
    }
    case 8u: { // pleated upholstery
      if (abs(Nl.x) < 0.7) {
        let t = fract(L.x / 0.065 + 0.5) * 2.0 - 1.0;
        h += 0.004 * sqrt(max(1.0 - t * t, 0.0));
        dirt += smoothstep(0.85, 1.0, abs(t));
      }
      h += 0.0004 * nz(L * 60.0).g * (1.0 - smoothstep(0.0005, 0.002, px));
    }
    case 9u: { h += 0.0015 * nz(L * 45.0).r * (1.0 - smoothstep(0.001, 0.004, px)); }
    case 18u: { // cockpit paint: orange peel
      h += 0.00010 * nz(L * 110.0).r * (1.0 - smoothstep(0.0002, 0.0009, px));
    }
    case 19u: { // open-weave mesh fabric: raised threads round small holes
      let q = uv / 0.0026;
      let f = abs(fract(q) - 0.5) * 2.0;
      let thread = max(smoothstep(0.55, 0.9, f.x), smoothstep(0.55, 0.9, f.y));
      let fade = 1.0 - smoothstep(0.0003, 0.0012, px);
      h += 0.0004 * thread * fade + 0.0012 * nz(L * 18.0).g;
      dirt += (1.0 - thread) * 0.7 * fade;
    }
    case 20u: { // webbing: a twill weave, stitching along both edges
      let tw = sin((uv.y + uv.x * 0.6) * 2400.0);
      let fade = 1.0 - smoothstep(0.0002, 0.0008, px);
      h += 0.00012 * tw * fade;
      let st = step(0.5, fract(uv.y / 0.004)) * line(abs(abs(uv.x) - 0.017), 0.0006);
      h -= 0.0002 * st * fade;
      dirt += st * 0.5 * fade;
    }
    case 21u: { // anti-skid grit
      h += 0.0005 * nz(L * 190.0).r * (1.0 - smoothstep(0.0003, 0.0012, px));
    }
    case 23u: { // corrugated hose
      let r = sin(uv.y * 6.2831853 / 0.0065);
      h += 0.0011 * r * (1.0 - smoothstep(0.0006, 0.0025, px));
      dirt += smoothstep(0.6, 1.0, -r) * 0.4;
    }
    case 10u: { h += select(0.0002, 0.00006, fighter()) * nz(L * 160.0).r * (1.0 - smoothstep(0.0003, 0.0012, px)); }
    case 12u: { h += 0.00025 * sin((L.x + L.y * 1.3 + L.z * 0.7) * 2600.0) * (1.0 - smoothstep(0.0002, 0.0008, px)); }
    case 6u: { // tyre tread: circumferential grooves
      var c = vec3f(sign(L.x) * 1.25, -1.31, 0.30);
      var r = 0.19;
      var g = vec2f(0.022, 0.048);
      if (L.z < -1.0) { c = vec3f(0.0, -1.335, -2.87); r = 0.165; g = vec2f(0.018, 0.038); }
      let ax = abs(L.x - c.x);
      let rad = length(L.yz - c.yz);
      if (rad > r * 0.9) {
        let gd = min(abs(ax - g.x), abs(ax - g.y));
        h -= 0.002 * line(gd, max(0.003, px));
        dirt += line(gd, max(0.004, px));
      }
    }
    default: {}
  }
  // Fine seams fade with distance rather than widen into dark bands.
  return vec3f(h, sat(dirt) * min(1.0, 0.0022 / gw), rv);
}

// ---------------------------------------------------------------- instruments
// Each instrument only sets up what is on its face below; the graduations,
// arcs, needles and lettering are then drawn once, so the shader stays small.

fn ang_of(uv: vec2f) -> f32 { return atan2(uv.x, uv.y); }
fn unwrap(th: f32, a0: f32) -> f32 { return a0 + fract((th - a0) / 6.2831853) * 6.2831853; }
fn wrapa(a: f32) -> f32 { return a - round(a / 6.2831853) * 6.2831853; }
// Graduations: n intervals between angles a0 and a1, every `per`th long.
fn ticks(uv: vec2f, a0: f32, a1: f32, n: f32, per: f32, px: f32) -> f32 {
  let r = length(uv);
  let th = unwrap(ang_of(uv), min(a0, a1) - 0.05);
  let k = clamp(round((th - a0) / (a1 - a0) * n), 0.0, n);
  let ak = a0 + (a1 - a0) * k / n;
  let major = abs(k - round(k / per) * per) < 0.5;
  let len = select(0.085, 0.17, major);
  let w = select(0.011, 0.022, major);
  let d = abs(wrapa(th - ak)) * r;
  let inr = smoothstep(0.95 - len - px, 0.95 - len + px, r) * smoothstep(0.95 + px, 0.95 - px, r);
  return inr * (1.0 - smoothstep(w - px, w + px, d));
}
fn arc(uv: vec2f, a0: f32, a1: f32, r0: f32, r1: f32, px: f32) -> f32 {
  let r = length(uv);
  let th = unwrap(ang_of(uv), a0 - 0.3);
  let inside = step(a0, th) * step(th, a1);
  return inside * smoothstep(r0 - px, r0 + px, r) * smoothstep(r1 + px, r1 - px, r);
}
fn needle(uv: vec2f, a: f32, len: f32, w: f32, tail: f32, px: f32) -> f32 {
  let d = vec2f(sin(a), cos(a));
  let t = clamp(dot(uv, d), -tail, len);
  let r = w * mix(1.0, 0.3, sat(t / len));
  return 1.0 - smoothstep(-px, px, length(uv - d * t) - r);
}
fn dial(v: f32, vmin: f32, vmax: f32, a0: f32, a1: f32) -> f32 { return a0 + sat((v - vmin) / (vmax - vmin)) * (a1 - a0); }
fn rad(d: f32) -> f32 { return d * 0.017453293; }
// Compass card lettering: N, 3, 6, E, 12 ... for card index 0..11.
fn card_code(k: i32) -> vec2u {
  let ki = u32((k % 12 + 12) % 12);
  if (ki == 0u) { return vec2u(10u, 1u); }
  if (ki == 3u) { return vec2u(11u, 1u); }
  if (ki == 6u) { return vec2u(12u, 1u); }
  if (ki == 9u) { return vec2u(13u, 1u); }
  return num_code(ki * 3u);
}

// The C-130's gauge markings, copies of the flight model's figures (the test
// `gauges_follow_the_flight_model` in aircraft/c130/deck.rs checks them):
// C130G_VNE_KT is c130::flight::VNE_KT (the airspeed's red line); C130G_IDLE
// the engine's ground idle (`Fan::idle`, the fraction of 100% RPM it idles
// at); C130G_TRIM the elevator tab indicator's span of the pitch trim (an
// angle of attack, rad): zero tab where the reference mass is trimmed at the
// cruise speed at sea level, the auto-trim's lower clamp and `alpha_trim`.
const C130G_VNE_KT = 320.0;
const C130G_IDLE = 0.72;
const C130G_TRIM = vec3f(0.0197, -0.05, 0.22);
// The C-130H's four T56s, as the one simulated engine (`Engine::Fan`, its
// propellers at 72% at ground idle) shows them (aircraft/c130/deck.rs,
// "Instruments"): torque (in-lb), percent RPM, running (0/1, from the fuel
// flow), and the power setting 0..1 above idle. RPM is the simulated speed
// itself: 72% at ground idle (the real low-speed ground idle is 69-75.5%)
// rising with the power lever to 100% (the real engine runs at 100% in
// flight and changes blade angle instead: not simulated); torque carries the
// power, to 19,600 in-lb at take-off.
fn c130_eng() -> vec4f {
  let n1 = O.params[2].x;
  let run = step(1.0, O.params[2].z);
  let x = sat((n1 - C130G_IDLE) / (1.0 - C130G_IDLE));
  let rpm = 100.0 * n1;
  let tq = select(-900.0 * sat(n1 / (0.5 * C130G_IDLE)), 700.0 + 18900.0 * x, run > 0.5);
  return vec4f(tq, rpm, run, x);
}
// The C-130's radar altimeter dial, as on the HC-130H's (photograph "USCG
// Lockheed HC-130H 1704 cockpit 3"): 0 at the top, linear to 500 ft at the
// bottom, then logarithmic: 1,000 ft at about 8 o'clock, 2,500 ft at about
// 10 o'clock (77 deg per e-fold, fitted to the photograph's 10/15/20/25).
fn c130_ra_ang(ft: f32) -> f32 {
  if (ft <= 500.0) { return rad(180.0) * ft / 500.0; }
  return rad(180.0) + rad(77.0) * log(ft / 500.0);
}
fn c130_ra_ft(a: f32) -> f32 {
  if (a <= rad(180.0)) { return 500.0 * a / rad(180.0); }
  return 500.0 * exp((a - rad(180.0)) / rad(77.0));
}
// The small vernier dial on the C-130H's torquemeter, tachometer and TIT
// indicator (photograph "USCG Lockheed HC-130H 1704 cockpit 3"): a ring of
// ten graduations round centre c, radius r, its pointer one turn per main
// dial step (`turns`, the fraction of a turn). Ink.
fn c130_sub(uv: vec2f, c: vec2f, r: f32, turns: f32, px: f32) -> f32 {
  let p = uv - c;
  let d = length(p);
  let ring = 1.0 - smoothstep(0.0, px, abs(d - r) - 0.008);
  let th = ang_of(p);
  let k = round(th / rad(36.0)) * rad(36.0);
  let tk = (1.0 - smoothstep(0.0, px, abs(wrapa(th - k)) * d - 0.008)) * smoothstep(r * 0.62 - px, r * 0.62 + px, d) * step(d, r);
  return max(max(ring, tk), needle(p, turns * 6.2831853, r * 0.85, 0.016, 0.0, px));
}
// The C-130H's fuel flow dial (lb/h x 1000) is not linear (same photograph):
// 1 at about 2 o'clock, 2 at 5, 3 at 7, then 4 to 10 crowded up the left to
// 10 o'clock. Angle (clockwise from the top) of a reading, and its inverse.
fn c130_ff_ang(k: f32) -> f32 {
  if (k <= 1.0) { return rad(60.0) * k; }
  if (k <= 3.0) { return rad(60.0) + rad(75.0) * (k - 1.0); }
  return rad(210.0) + rad(90.0) * min(k - 3.0, 7.0) / 7.0;
}
fn c130_ff_val(a: f32) -> f32 {
  if (a <= rad(60.0)) { return a / rad(60.0); }
  if (a <= rad(210.0)) { return 1.0 + (a - rad(60.0)) / rad(75.0); }
  return 3.0 + (a - rad(210.0)) / rad(90.0) * 7.0;
}

// The face of an instrument: rgb albedo, a = how much of it is luminous paint.
// ---------------------------------------------------------------- the Blackbird's own dials

// (aircraft/sr71/pit/front.rs, gauge ids 80 to 99.) The readings are the
// instruments' (game/scene.rs): P0 airspeed, altitude, climb, heading; P1
// pitch, bank; P2 engine speed, EGT, fuel flow, fuel; P3 Mach, groundspeed.

// The standard atmosphere's pressure ratio at a pressure altitude in feet.
fn sr71_delta(ft: f32) -> f32 {
  let h = ft * 0.3048;
  if (h < 11000.0) { return pow(max(1.0 - 2.25577e-5 * h, 0.01), 5.25588); }
  return 0.22336 * exp(-(h - 11000.0) / 6341.6);
}
// Graduations and the nearest number round a dial.
fn sr71_scale(q: vec2f, px: f32, a0: f32, a1: f32, vmin: f32, vmax: f32, tn: f32, tper: f32, ln: f32, lfirst: f32, lstep: f32, ldiv: f32, lr: f32, lh: f32) -> f32 {
  var ink = ticks(q, a0, a1, tn, tper, px);
  if (ln > 0.0) {
    let ang = unwrap(ang_of(q), min(a0, a1) - 0.3);
    let x = vmin + (ang - a0) / (a1 - a0) * (vmax - vmin);
    let k = clamp(round((x - lfirst) / lstep), 0.0, ln - 1.0);
    let v = lfirst + k * lstep;
    let a = a0 + (v - vmin) / (vmax - vmin) * (a1 - a0);
    let nc = num_code(u32(round(abs(v) / ldiv)));
    ink = max(ink, label_code(q, vec2f(sin(a), cos(a)) * lr, nc.x, nc.y, lh, px));
  }
  return ink;
}
// `n` figures of v, zero-padded, as label_code packs them (the first in the low nibble).
fn sr71_figures(v: u32, n: u32) -> u32 {
  var code = 0u;
  var x = v;
  for (var i = 0u; i < n; i++) {
    code = code | ((x % 10u) << (4u * (n - 1u - i)));
    x = x / 10u;
  }
  return code;
}
// A counter in its black window: (inside the window, the figures' ink).
fn sr71_counter(uv: vec2f, c: vec2f, w: vec2f, code: u32, n: u32, h: f32, px: f32) -> vec2f {
  let b = abs(uv - c) - w;
  let inside = 1.0 - smoothstep(-px, px, max(b.x, b.y));
  return vec2f(inside, label_code(uv, c, code, n, h, px) * inside);
}
// Mach as d.dd for label_code (glyph 14 the point).
fn sr71_mach_code(mach: f32) -> u32 {
  let m = u32(round(clamp(mach, 0.0, 9.99) * 100.0));
  return (m / 100u % 10u) | (14u << 4u) | ((m / 10u % 10u) << 8u) | ((m % 10u) << 12u);
}

fn sr71_gauge(id: u32, uv: vec2f, px: f32) -> vec4f {
  let P0 = O.params[0];
  let P1 = O.params[1];
  let P2 = O.params[2];
  let P3 = O.params[3];
  let r = length(uv);
  let mach = P3.x;
  // (the engines' pumps: pressure once they turn)
  let run = smoothstep(0.15, 0.55, P2.x);
  var bg = vec3f(0.012, 0.012, 0.013);
  var ink = 0.0;   // white lettering and marks
  var dk = 0.0;    // black lettering on a light face
  var ndl = 0.0;   // the needles
  var col = vec3f(0.0);
  var cov = 0.0;
  var hub = true;
  var round_face = true;
  let green = vec3f(0.05, 0.4, 0.08);
  let red = vec3f(0.6, 0.02, 0.01);
  let orange = vec3f(0.85, 0.45, 0.05);
  switch id {
    case 80u: { // triple display indicator: KEAS, pressure altitude, Mach, on counters (uv.x to 0.68)
      round_face = false; hub = false;
      bg = vec3f(0.035, 0.035, 0.037);
      let keas = 661.47 * mach * sqrt(sr71_delta(P0.y));
      let w1 = sr71_counter(uv, vec2f(0.0, 0.66), vec2f(0.33, 0.13), sr71_figures(u32(round(clamp(keas, 0.0, 999.0))), 3u), 3u, 0.17, px);
      let w2 = sr71_counter(uv, vec2f(0.0, 0.10), vec2f(0.40, 0.13), sr71_figures(u32(round(clamp(P0.y, 0.0, 99990.0) / 10.0)) * 10u, 5u), 5u, 0.17, px);
      let w3 = sr71_counter(uv, vec2f(0.0, -0.46), vec2f(0.33, 0.13), sr71_mach_code(mach), 4u, 0.17, px);
      bg = mix(bg, vec3f(0.004), max(max(w1.x, w2.x), w3.x));
      ink = max(max(w1.y, w2.y), w3.y);
      ink = max(ink, str_at(uv, vec2f(0.0, 0.43), S_EAS_KNOTS, 0.10, px, 0.0));
      ink = max(ink, str_at(uv, vec2f(0.0, -0.13), S_ALTITUDE_FT, 0.10, px, 0.0));
      ink = max(ink, str_at(uv, vec2f(0.0, -0.69), S_MACH, 0.10, px, 0.0));
    }
    case 81u: { // compressor inlet pressure, psia: the free stream's total pressure, less the inlet's losses past Mach 1 [est]
      let rec = 1.0 - 0.07 * pow(max(mach - 1.0, 0.0), 1.3);
      let pt = 14.696 * sr71_delta(P0.y) * pow(1.0 + 0.2 * mach * mach, 3.5) * rec;
      ink = sr71_scale(uv, px, rad(-135.0), rad(135.0), 0.0, 30.0, 30.0, 5.0, 7.0, 0.0, 5.0, 1.0, 0.6, 0.17);
      ndl = needle(uv, dial(pt, 0.0, 30.0, rad(-135.0), rad(135.0)), 0.86, 0.04, 0.18, px);
      ink = max(ink, str_at(uv, vec2f(0.0, -0.36), S_PSIA, 0.13, px, 0.0));
      ink = max(ink, str_at(uv, vec2f(0.0, 0.30), S_CIP, 0.13, px, 0.0));
    }
    case 82u: { // forward bypass doors, percent open: shut subsonic, opening past Mach 1.4 to hold the shock [est]
      let v = 35.0 * smoothstep(1.4, 2.2, mach);
      ink = sr71_scale(uv, px, rad(-120.0), rad(120.0), 0.0, 100.0, 10.0, 2.0, 6.0, 0.0, 20.0, 1.0, 0.58, 0.16);
      ndl = needle(uv, dial(v, 0.0, 100.0, rad(-120.0), rad(120.0)), 0.86, 0.045, 0.18, px);
      ink = max(ink, str_at(uv, vec2f(0.0, -0.40), S_OPEN, 0.14, px, 0.0));
    }
    case 83u: { // angle of attack, degrees, on a vertical scale (uv.x to 0.46): pitch less the flight path [est, wings level]
      round_face = false; hub = false;
      let gamma = atan2(P0.z / 101.27, max(P3.y, 1.0)) * 57.29578;
      let alpha = clamp(P1.x - gamma, -5.0, 25.0);
      let at = -0.80 + (alpha + 5.0) / 30.0 * 1.6;
      let deg = (uv.y + 0.80) / 1.6 * 30.0 - 5.0;
      let k = round(deg);
      let major = abs(k - round(k / 5.0) * 5.0) < 0.5;
      let d = abs(uv.y - (-0.80 + (k + 5.0) / 30.0 * 1.6));
      let len = select(0.10, 0.22, major);
      ink = (1.0 - smoothstep(0.008, 0.008 + px, d)) * step(0.10, uv.x) * step(uv.x, 0.10 + len) * step(abs(uv.y), 0.82);
      let kn = clamp(round(deg / 5.0), 0.0, 4.0) * 5.0;
      let nc = num_code(u32(kn));
      ink = max(ink, label_code(uv, vec2f(-0.14, -0.80 + (kn + 5.0) / 30.0 * 1.6), nc.x, nc.y, 0.14, px));
      // the pusher's red band, past 12 degrees
      let band = step(-0.80 + 17.0 / 30.0 * 1.6, uv.y) * step(uv.y, 0.82) * step(0.34, uv.x) * step(uv.x, 0.42);
      col = red * band;
      cov = band;
      // the pointer: a white wedge from the left edge
      ndl = step(abs(uv.y - at), (uv.x + 0.42) * 0.35) * step(-0.42, uv.x) * step(uv.x, -0.26);
    }
    case 84u: { // climb and dive indicator: a drum turning with the pitch, CLIMB light above, DIVE black below
      hub = false;
      let hz = -P1.x * 0.03;
      let up = smoothstep(hz - px, hz + px, uv.y);
      bg = mix(vec3f(0.03), vec3f(0.55, 0.55, 0.52), up);
      let deg = (uv.y - hz) / 0.03;
      let k = round(deg / 5.0) * 5.0;
      let d = abs(uv.y - hz - k * 0.03);
      let w = select(0.12, 0.24, abs(k - round(k / 10.0) * 10.0) < 0.5);
      let mark = (1.0 - smoothstep(0.009, 0.009 + px, d)) * step(abs(uv.x), w) * step(2.5, abs(k)) * step(0.5, abs(abs(k) - 15.0)) * step(0.5, abs(abs(k) - 20.0));
      let line = 1.0 - smoothstep(0.0, px * 1.5, abs(uv.y - hz) - 0.012);
      let k10 = round(deg / 10.0) * 10.0;
      let nc = num_code(u32(abs(k10) / 10.0));
      let num = label_code(uv, vec2f(0.40, hz + k10 * 0.03), nc.x, nc.y, 0.12, px) * step(5.0, abs(k10));
      let words = str_at(uv, vec2f(0.0, hz + 0.525), S_CLIMB, 0.12, px, 0.0) + str_at(uv, vec2f(0.0, hz - 0.525), S_DIVE, 0.12, px, 0.0);
      let all = max(max(mark, num), max(line, sat(words)));
      dk = all * up;
      ink = all * (1.0 - up);
      // the fixed aircraft: a W across the middle and a dot, orange
      let wing = (1.0 - smoothstep(0.0, px, abs(uv.y + abs(uv.x) * 0.25 - 0.02) - 0.018)) * step(abs(uv.x), 0.36) * step(0.06, abs(uv.x));
      let dot = 1.0 - smoothstep(0.03, 0.03 + px, r);
      col = orange * max(wing, dot);
      cov = max(wing, dot);
    }
    case 85u: { // accelerometer, g: not simulated, the needle at 1 g
      ink = sr71_scale(uv, px, rad(-135.0), rad(135.0), -2.0, 4.0, 12.0, 2.0, 7.0, -2.0, 1.0, 1.0, 0.6, 0.17);
      ndl = needle(uv, dial(1.0, -2.0, 4.0, rad(-135.0), rad(135.0)), 0.86, 0.04, 0.18, px);
      ink = max(ink, str_at(uv, vec2f(0.0, -0.36), S_G_UNITS, 0.12, px, 0.0));
    }
    case 86u: { // oil pressure, psi [est: about 45 running]
      ink = sr71_scale(uv, px, rad(-135.0), rad(135.0), 0.0, 100.0, 20.0, 5.0, 6.0, 0.0, 20.0, 1.0, 0.6, 0.17);
      cov = arc(uv, dial(35.0, 0.0, 100.0, rad(-135.0), rad(135.0)), dial(55.0, 0.0, 100.0, rad(-135.0), rad(135.0)), 0.88, 0.95, px);
      col = green * cov;
      ndl = needle(uv, dial(45.0 * run, 0.0, 100.0, rad(-135.0), rad(135.0)), 0.86, 0.04, 0.18, px);
      ink = max(ink, str_at(uv, vec2f(0.0, -0.38), S_PSI, 0.13, px, 0.0));
    }
    case 87u: { // hydraulic pressure, psi x 1000: 3,000 psi systems
      ink = sr71_scale(uv, px, rad(-135.0), rad(135.0), 0.0, 5.0, 10.0, 2.0, 6.0, 0.0, 1.0, 1.0, 0.6, 0.17);
      cov = arc(uv, dial(2.8, 0.0, 5.0, rad(-135.0), rad(135.0)), dial(3.3, 0.0, 5.0, rad(-135.0), rad(135.0)), 0.88, 0.95, px);
      col = green * cov;
      ndl = needle(uv, dial(3.05 * run, 0.0, 5.0, rad(-135.0), rad(135.0)), 0.86, 0.04, 0.18, px);
      ink = max(ink, str_at(uv, vec2f(0.0, -0.38), S_PSI_X_1000, 0.11, px, 0.0));
    }
    case 88u: { // centre of gravity, percent of the mean chord: the fuel sequencing's schedule (sr71 RIG.cg_mach)
      let cg = select(select(mix(23.5, 25.0, sat((mach - 2.0) / 1.2)), mix(16.7, 23.5, sat((mach - 0.9) / 1.1)), mach < 2.0), 16.7, mach < 0.9);
      ink = sr71_scale(uv, px, rad(-120.0), rad(120.0), 16.0, 28.0, 12.0, 2.0, 7.0, 16.0, 2.0, 1.0, 0.58, 0.16);
      ndl = needle(uv, dial(cg, 16.0, 28.0, rad(-120.0), rad(120.0)), 0.86, 0.045, 0.18, px);
      ink = max(ink, str_at(uv, vec2f(0.0, -0.40), S_PCT_MAC, 0.13, px, 0.0));
    }
    case 89u: { // liquid nitrogen, liters: not simulated
      ink = sr71_scale(uv, px, rad(-120.0), rad(120.0), 0.0, 100.0, 10.0, 2.0, 6.0, 0.0, 20.0, 1.0, 0.58, 0.16);
      ndl = needle(uv, dial(78.0, 0.0, 100.0, rad(-120.0), rad(120.0)), 0.86, 0.045, 0.18, px);
      ink = max(ink, str_at(uv, vec2f(0.0, -0.40), S_LITERS, 0.13, px, 0.0));
    }
    case 90u: { // temperature, deg F (the cockpit's, by the selector): not simulated
      ink = sr71_scale(uv, px, rad(-135.0), rad(135.0), 40.0, 160.0, 12.0, 2.0, 7.0, 40.0, 20.0, 1.0, 0.6, 0.16);
      ndl = needle(uv, dial(72.0, 40.0, 160.0, rad(-135.0), rad(135.0)), 0.86, 0.04, 0.18, px);
      ink = max(ink, str_at(uv, vec2f(0.0, -0.38), S_DEGF, 0.14, px, 0.0));
    }
    case 91u: { // the fuel tanks' nitrogen pressure, psi: not simulated
      ink = sr71_scale(uv, px, rad(-120.0), rad(120.0), -2.0, 8.0, 10.0, 2.0, 6.0, -2.0, 2.0, 1.0, 0.58, 0.16);
      ndl = needle(uv, dial(1.5, -2.0, 8.0, rad(-120.0), rad(120.0)), 0.86, 0.045, 0.18, px);
      ink = max(ink, str_at(uv, vec2f(0.0, -0.40), S_PSI, 0.13, px, 0.0));
    }
    case 92u: { // a trim position indicator, centred: not simulated
      ink = ticks(uv, rad(-60.0), rad(60.0), 6.0, 3.0, px);
      ndl = needle(uv, 0.0, 0.86, 0.05, 0.18, px);
    }
    case 93u: { // Mach and airspeed: the needle on knots (hundreds round the dial), Mach on a counter
      ink = sr71_scale(uv, px, rad(-150.0), rad(150.0), 0.0, 600.0, 60.0, 5.0, 7.0, 0.0, 100.0, 100.0, 0.62, 0.17);
      ndl = needle(uv, dial(P0.x, 0.0, 600.0, rad(-150.0), rad(150.0)), 0.86, 0.035, 0.18, px);
      let w = sr71_counter(uv, vec2f(0.0, -0.38), vec2f(0.24, 0.10), sr71_mach_code(mach), 4u, 0.13, px);
      bg = mix(bg, vec3f(0.004), w.x);
      ink = max(ink, w.y * (1.0 - ndl));
      ink = max(ink, str_at(uv, vec2f(0.0, -0.18), S_MACH, 0.11, px, 0.0));
      ink = max(ink, str_at(uv, vec2f(0.0, 0.26), S_KNOTS_IAS, 0.10, px, 0.0));
    }
    case 94u: { // flight director's attitude sphere: light grey above, black below, CLIMB and DIVE written on it
      hub = false;
      let roll = rad(P1.y);
      let qq = rot2(uv, roll);
      let hz = -P1.x * 0.022;
      if (r < 0.80) {
        let up = smoothstep(hz - px, hz + px, qq.y);
        bg = mix(vec3f(0.025), vec3f(0.62, 0.62, 0.60), up);
        let deg = (qq.y - hz) / 0.022;
        let k = round(deg / 5.0) * 5.0;
        let w = select(0.10, 0.22, abs(k - round(k / 10.0) * 10.0) < 0.5);
        let mark = (1.0 - smoothstep(0.0, px, abs(qq.y - hz - k * 0.022) - 0.007)) * step(abs(qq.x), w) * step(2.5, abs(k)) * step(0.5, abs(abs(k) - 15.0)) * step(0.5, abs(abs(k) - 20.0));
        let line = 1.0 - smoothstep(0.0, px * 1.5, abs(qq.y - hz) - 0.010);
        let words = str_at(qq, vec2f(0.0, hz + 0.385), S_CLIMB, 0.12, px, 0.0) + str_at(qq, vec2f(0.0, hz - 0.385), S_DIVE, 0.12, px, 0.0);
        let all = max(max(mark, line), sat(words));
        dk = all * up;
        ink = all * (1.0 - up);
      } else {
        // the bank scale on the case's ring: 10, 20, 30, 60, 90; the pointer turns with the sphere
        bg = vec3f(0.02);
        let a = abs(ang_of(uv)) * 57.29578;
        let mk = select(select(round(a / 10.0) * 10.0, 60.0, a >= 45.0 && a < 75.0), 90.0, a >= 75.0);
        let dd = abs(a - mk) * 0.017453 * r;
        ink = (1.0 - smoothstep(0.012, 0.012 + px, dd)) * step(0.86, r) * step(mk, 90.5) * select(0.0, 1.0, mk <= 30.0 || mk == 60.0 || mk == 90.0);
        let tri = step(abs(qq.x), (qq.y - 0.80) * 0.45) * step(0.80, qq.y) * step(qq.y, 0.90);
        col = orange * tri;
        cov = tri;
      }
      // the fixed aircraft: orange wings and a dot
      let wing = (1.0 - smoothstep(0.0, px, abs(uv.y) - 0.020)) * step(0.14, abs(uv.x)) * step(abs(uv.x), 0.46);
      let dot = 1.0 - smoothstep(0.035, 0.035 + px, r);
      let ac = max(wing, dot);
      col = mix(col, orange, ac);
      cov = max(cov, ac);
    }
    default: {}
  }
  if (hub && round_face) {
    let hb = 1.0 - smoothstep(0.075 - px, 0.075 + px, r);
    ndl = ndl * (1.0 - hb);
    col = mix(col, vec3f(0.02), hb);
    cov = max(cov, hb);
  }
  var c = mix(bg, col / max(cov, 1e-3), sat(cov));
  c = mix(c, vec3f(0.78, 0.78, 0.74), ink * (1.0 - cov * 0.5));
  c = mix(c, vec3f(0.015), dk * (1.0 - cov));
  c = mix(c, vec3f(0.82, 0.82, 0.78), ndl);
  if (round_face) { c *= 1.0 - 0.6 * smoothstep(0.8, 1.0, r) * step(r, 1.01); }
  return vec4f(c, max(ink, ndl) * 0.8 + cov * 0.2);
}

fn gauge(id: u32, uv: vec2f, px: f32) -> vec4f {
  // (The Blackbird's own faces: sr71_gauge.)
  if (id >= 80u && id < 100u) { return sr71_gauge(id, uv, px); }
  if (id == 31u || id == 32u) {
    let value = select(G.cockpit[2].y, O.params[4].w / 30.0, id == 32u);
    let notch = clamp(round((0.85-uv.y)/1.7*3.0),0.0,3.0);
    let mark = 0.85-1.7*notch/3.0;
    let ticks = (1.0 - smoothstep(0.02, 0.04, abs(uv.y-mark))) * step(0.2, uv.x);
    var ink = ticks;
    if (id == 32u) { let code=num_code(u32(notch)*10u); ink=max(ink,label_code(uv,vec2f(0.0,mark+0.08),code.x,code.y,0.18,px)); }
    let pointer = (1.0 - smoothstep(0.025, 0.055, abs(uv.y - (0.85 - 1.7 * value)))) * step(uv.x, -0.2);
    let col = mix(vec3f(0.025), vec3f(0.8), ink);
    return vec4f(mix(col, vec3f(0.9,0.55,0.08), pointer), pointer);
  }
  let P0 = O.params[0];
  let P1 = O.params[1];
  let P2 = O.params[2];
  let P3 = O.params[3];
  let P4 = O.params[4];
  let r = length(uv);
  var bg = vec3f(0.012, 0.012, 0.013);
  var ink = 0.0;
  var col = vec3f(0.0);
  var cov = 0.0;
  var ndl = 0.0;
  // Dial: angles, value range, graduations.
  var a0 = 0.0; var a1 = 0.0; var vmin = 0.0; var vmax = 1.0; var tn = 0.0; var tper = 1.0;
  var q = uv;                       // where the dial is drawn (small gauges sit low)
  // Numbers round the dial: count, first value, step, divisor, radius, height.
  var ln = 0.0; var lfirst = 0.0; var lstep = 1.0; var ldiv = 1.0; var lr = 0.6; var lh = 0.15;
  // Coloured arcs (value from, to; colour) and a red line.
  var arcs = array<vec4f, 3>(vec4f(0.0), vec4f(0.0), vec4f(0.0));
  var arc_col = array<vec3f, 3>(vec3f(0.0), vec3f(0.0), vec3f(0.0));
  var redline = -1e9;
  // Needles: angle, length, width, tail.
  var nd = array<vec4f, 3>(vec4f(0.0), vec4f(0.0), vec4f(0.0));
  var nn = 0;
  // One more piece of lettering: point in its frame, centre, code, glyphs, height.
  var tp = uv; var tc = vec2f(9.0); var tcode = 0u; var tlen = 0u; var th = 0.1;
  var hub = true;
  // (The C-130's dials print their name and units: strings from b747::deck::STRINGS, 0 none.)
  var title = 0u; var tpos = vec2f(0.0, -0.32); var units = 0u; var upos = vec2f(0.0, 0.34); var tsz = 0.13;
  let green = vec3f(0.05, 0.4, 0.08);
  // The lettering's and the needles' colour (the C-130's fuel and oil dials are printed in yellow).
  var ink_c = vec3f(0.78, 0.78, 0.74); var ndl_c = vec3f(0.82, 0.82, 0.78);
  switch id {
    case 0u: { // airspeed
      a0 = 0.0; a1 = rad(330.0); vmax = 200.0; tn = 40.0; tper = 4.0;
      ln = 7.0; lfirst = 40.0; lstep = 20.0; lr = 0.62;
      // A 172's markings (indicated): white Vso..Vfe, green Vs1..Vno, yellow to Vne.
      arcs[0] = vec4f(50.0, 129.0, 0.86, 0.95); arc_col[0] = green;
      arcs[1] = vec4f(129.0, 163.0, 0.86, 0.95); arc_col[1] = vec3f(0.6, 0.45, 0.02);
      arcs[2] = vec4f(45.0, 85.0, 0.79, 0.85); arc_col[2] = vec3f(0.6);
      redline = 163.0;
      nd[0] = vec4f(dial(P0.x, 0.0, 200.0, a0, a1), 0.86, 0.035, 0.18); nn = 1;
      if (kind() == 0u) {
        // The 172RG's own markings, KIAS (1981 POH figure 2-2): white 42-100,
        // green 50-145, yellow 145-164, the red line at 164.
        arcs[0] = vec4f(50.0, 145.0, 0.86, 0.95); arcs[1] = vec4f(145.0, 164.0, 0.86, 0.95); arcs[2] = vec4f(42.0, 100.0, 0.79, 0.85);
        redline = 164.0;
      }
      if (kind() == 1u) {
        // The 747's standby airspeed: 60 to 450 kt, no arcs, the barber pole at Vmo.
        a0 = rad(10.0); vmin = 60.0; vmax = 450.0; tn = 39.0; tper = 3.0;
        ln = 8.0; lfirst = 100.0; lstep = 50.0;
        arcs[0] = vec4f(0.0); arcs[1] = vec4f(0.0); arcs[2] = vec4f(0.0);
        redline = 365.0;
        nd[0] = vec4f(dial(P0.x, 60.0, 450.0, a0, a1), 0.86, 0.035, 0.18);
      }
      if (kind() == 17u) {
        // The Archer III's markings, KIAS (POH VB-1611 section 2): white 45-102,
        // green 50-125, yellow 125-154, the red line at 154.
        arcs[0] = vec4f(50.0, 125.0, 0.86, 0.95); arcs[1] = vec4f(125.0, 154.0, 0.86, 0.95); arcs[2] = vec4f(45.0, 102.0, 0.79, 0.85);
        redline = 154.0;
      }
      if (kind() == 10u) {
        // The A36's markings, KIAS (G36/A36 limits, aircraft/bonanza): white
        // 51-122, green 61-165, yellow 165-203, the red line at 203.
        vmax = 220.0; tn = 44.0; ln = 10.0;
        arcs[0] = vec4f(61.0, 165.0, 0.86, 0.95); arcs[1] = vec4f(165.0, 203.0, 0.86, 0.95); arcs[2] = vec4f(51.0, 122.0, 0.79, 0.85);
        redline = 203.0;
        nd[0] = vec4f(dial(P0.x, 0.0, 220.0, a0, a1), 0.86, 0.035, 0.18);
      }
      if (fighter() || kind() == 6u) {
        // A fighter's airspeed (and Concorde's): 50 to 850 kt.
        a0 = rad(10.0); vmin = 50.0; vmax = 850.0; tn = 32.0; tper = 4.0;
        ln = 8.0; lfirst = 100.0; lstep = 100.0; ldiv = 10.0;
        arcs[0] = vec4f(0.0); arcs[1] = vec4f(0.0); arcs[2] = vec4f(0.0);
        redline = -1e9;
        nd[0] = vec4f(dial(P0.x, vmin, vmax, a0, a1), 0.86, 0.035, 0.18);
      }
      if (kind() == 11u) {
        // The C-130's: 40 to 360 kt, the red line at the flight model's maximum
        // speed (C130G_VNE_KT, c130::flight::VNE_KT). No coloured arcs: the H's
        // military airspeed indicator has none (so no flap arc either).
        a0 = rad(10.0); vmin = 40.0; vmax = 360.0; tn = 32.0; tper = 5.0;
        ln = 7.0; lfirst = 50.0; lstep = 50.0; ldiv = 1.0; lh = 0.14;
        arcs[0] = vec4f(0.0); arcs[1] = vec4f(0.0); arcs[2] = vec4f(0.0);
        redline = C130G_VNE_KT;
        nd[0] = vec4f(dial(P0.x, vmin, vmax, a0, a1), 0.86, 0.035, 0.18);
        title = S_KNOTS; tpos = vec2f(0.0, 0.3); tsz = 0.11;
      }
      if (kind() == 8u) {
        // The DR400/180's, in km/h (flight manual p. 2.03): white 95-170
        // (Vso-Vfe), green 105-260 (Vs1-Vno), yellow 260-308, red line 308 (Vne).
        vmax = 320.0; tn = 32.0; tper = 5.0;
        ln = 6.0; lfirst = 50.0; lstep = 50.0; ldiv = 1.0; lh = 0.14;
        arcs[0] = vec4f(105.0, 260.0, 0.86, 0.95); arcs[1] = vec4f(260.0, 308.0, 0.86, 0.95); arcs[2] = vec4f(95.0, 170.0, 0.79, 0.85);
        redline = 308.0;
        nd[0] = vec4f(dial(P0.x * 1.852, 0.0, 320.0, a0, a1), 0.86, 0.035, 0.18);
      }
    }
    case 2u: { // altimeter: hundreds, thousands, ten thousands, pressure window
      a0 = 0.0; a1 = rad(360.0); vmax = 10.0; tn = 50.0; tper = 5.0;
      ln = 10.0; lfirst = 0.0; lstep = 1.0; lr = 0.64; lh = 0.17;
      let alt = P0.y;
      nd[0] = vec4f(fract(alt / 1000.0) * 6.2831853, 0.8, 0.03, 0.15);
      nd[1] = vec4f(fract(alt / 10000.0) * 6.2831853, 0.5, 0.06, 0.1);
      nd[2] = vec4f(fract(alt / 100000.0) * 6.2831853, 0.93, 0.012, 0.0);
      nn = 3;
      let kb = abs(uv - vec2f(0.52, 0.0)) - vec2f(0.2, 0.07);
      if (max(kb.x, kb.y) < 0.0) { bg = vec3f(0.0); ln = 0.0; tn = 0.0; }
      tc = vec2f(0.52, 0.0);
      let pressure = u32(round(G.cockpit[0].x));
      tcode = pack(pressure / 1000u, pressure / 100u % 10u, 14u, pressure / 10u % 10u, pressure % 10u, 0u); tlen = 5u; th = 0.08;
    }
    case 5u: { // vertical speed
      a0 = rad(-260.0); a1 = rad(80.0); vmin = -2000.0; vmax = 2000.0; tn = 40.0; tper = 5.0;
      ln = 9.0; lfirst = -2000.0; lstep = 500.0; ldiv = 100.0;
      nd[0] = vec4f(dial(P0.z, vmin, vmax, a0, a1), 0.86, 0.035, 0.18); nn = 1;
      if (fighter() || kind() == 6u || kind() == 11u) {
        vmin = -6000.0; vmax = 6000.0; lfirst = -6000.0; lstep = 2000.0; ln = 7.0; ldiv = 1000.0; tn = 24.0; tper = 4.0;
        nd[0] = vec4f(dial(P0.z, vmin, vmax, a0, a1), 0.86, 0.035, 0.18);
      }
    }
    case 21u: { // the Hornet's brake accumulator pressure, psi x 1000
      a0 = rad(-120.0); a1 = rad(120.0); vmin = 0.0; vmax = 4.0; tn = 8.0; tper = 2.0;
      ln = 5.0; lfirst = 0.0; lstep = 1.0; lr = 0.58; lh = 0.2;
      arcs[0] = vec4f(2.0, 3.2, 0.88, 0.95); arc_col[0] = vec3f(0.05, 0.4, 0.08);
      nd[0] = vec4f(dial(3.0, vmin, vmax, a0, a1), 0.84, 0.045, 0.15); nn = 1;
    }
    // The Phantom's engine instruments (aircraft/f4): a jet's readings, see game/scene.rs `instruments`.
    case 22u: { // engine speed, percent
      a0 = rad(-135.0); a1 = rad(135.0); vmax = 110.0; tn = 22.0; tper = 2.0;
      ln = 6.0; lfirst = 0.0; lstep = 20.0; ldiv = 10.0; lr = 0.60; lh = 0.17;
      arcs[0] = vec4f(60.0, 100.0, 0.88, 0.95); arc_col[0] = green;
      redline = 103.0;
      nd[0] = vec4f(dial(P2.x * 100.0, vmin, vmax, a0, a1), 0.86, 0.035, 0.18); nn = 1;
      // (The F-4E's PERCENT RPM: 0 at the top, clockwise to 100 at nine o'clock, a red mark past it; no arcs.)
      if (kind() == 3u) {
        a0 = 0.0; a1 = rad(297.0); tn = 22.0; ln = 10.0; lfirst = 10.0; lstep = 10.0; ldiv = 1.0; lr = 0.64; lh = 0.14;
        arcs[0] = vec4f(0.0); redline = 102.0; title = S_RPM; tpos = vec2f(0.12, -0.30); tsz = 0.12;
        nd[0] = vec4f(dial(P2.x * 100.0, vmin, vmax, a0, a1), 0.86, 0.035, 0.18);
      }
      // (The Blackbird's J58s: rpm x 100, about 7,400 at full power [est].)
      if (kind() == 7u) { vmax = 80.0; tn = 16.0; ln = 9.0; lstep = 10.0; ldiv = 1.0; arcs[0] = vec4f(30.0, 74.0, 0.88, 0.95); redline = 74.5; nd[0] = vec4f(dial(P2.x * 74.0, vmin, vmax, a0, a1), 0.86, 0.035, 0.18); }
    }
    case 23u: { // exhaust gas temperature, degrees C x 100
      a0 = rad(-135.0); a1 = rad(135.0); vmax = 1000.0; tn = 20.0; tper = 2.0;
      ln = 6.0; lfirst = 0.0; lstep = 200.0; ldiv = 100.0; lr = 0.60; lh = 0.17;
      arcs[0] = vec4f(200.0, 650.0, 0.88, 0.95); arc_col[0] = green;
      redline = 700.0;
      nd[0] = vec4f(dial(P2.y, vmin, vmax, a0, a1), 0.86, 0.035, 0.18); nn = 1;
      // (The F-4E's TEMP C x 100: 0 to 12 clockwise from five o'clock round to one, a red mark at 7; no arcs.)
      // (The X-15's CHAMBER PRESSURE, psi: 600 at full thrust, 300 at its lowest setting.)
      if (kind() == 16u) {
        vmax = 700.0; tn = 14.0; ln = 8.0; lstep = 100.0; ldiv = 100.0;
        arcs[0] = vec4f(290.0, 610.0, 0.88, 0.95); redline = 650.0;
        nd[0] = vec4f(dial(P2.y, vmin, vmax, a0, a1), 0.86, 0.035, 0.18);
      }
      if (kind() == 3u) {
        a0 = rad(150.0); a1 = rad(390.0); vmax = 1200.0; tn = 24.0; ln = 12.0; lfirst = 100.0; lstep = 100.0; ldiv = 100.0; lr = 0.64; lh = 0.15;
        arcs[0] = vec4f(0.0); redline = 685.0; title = S_TEMP; tpos = vec2f(0.0, 0.25); tsz = 0.12;
        nd[0] = vec4f(dial(P2.y, vmin, vmax, a0, a1), 0.86, 0.035, 0.18);
      }
    }
    case 24u: { // fuel flow of one engine, lb/h x 1000, the afterburner's included (a J79: 10 at military power, 35 lit)
      a0 = rad(-135.0); a1 = rad(135.0); vmax = 40.0; tn = 40.0; tper = 5.0;
      ln = 5.0; lfirst = 0.0; lstep = 10.0; lr = 0.60; lh = 0.17;
      nd[0] = vec4f(dial(P2.z * 2.20462 / 1000.0, vmin, vmax, a0, a1), 0.86, 0.035, 0.18); nn = 1;
      // (Concorde's: kg/h x 1000; an Olympus burns 16 flat out, 23 with reheat.)
      if (kind() == 6u) { vmax = 30.0; tn = 30.0; nd[0] = vec4f(dial(P2.z / 1000.0, vmin, vmax, a0, a1), 0.86, 0.035, 0.18); }
      // (The F-4E's FUEL FLOW PPH x 1000: 0 to 12 round from the top, the dry flow only (in
      // afterburner about a quarter of the total, Heatblur manual).)
      if (kind() == 3u) {
        a0 = 0.0; a1 = rad(330.0); vmax = 12.0; tn = 24.0; tper = 2.0; ln = 12.0; lfirst = 0.0; lstep = 1.0; ldiv = 1.0; lr = 0.64; lh = 0.15;
        title = S_PPH_X_1000; tpos = vec2f(0.0, -0.30); tsz = 0.10;
        nd[0] = vec4f(dial(P2.z * 2.20462 / 1000.0 / (1.0 + 3.0 * burner()), vmin, vmax, a0, a1), 0.86, 0.035, 0.18);
      }
      // (The Blackbird's: a J58 burns some 48,000 lb/h in full afterburner at sea level.)
      if (kind() == 7u) { vmax = 60.0; tn = 30.0; ln = 7.0; nd[0] = vec4f(dial(P2.z * 2.20462 / 1000.0, vmin, vmax, a0, a1), 0.86, 0.035, 0.18); }
    }
    case 25u: { // nozzle position: wide open idling, closing to military power, open again as the burners light
      a0 = rad(-120.0); a1 = rad(120.0); vmax = 4.0; tn = 8.0; tper = 2.0;
      ln = 5.0; lfirst = 0.0; lstep = 1.0; lr = 0.58; lh = 0.2;
      let open = max(1.0 - smoothstep(0.05, 0.9, dry_power()), burner());
      nd[0] = vec4f(dial(0.6 + 3.2 * open, vmin, vmax, a0, a1), 0.84, 0.045, 0.15); nn = 1;
      // (The F-4E's JET NOZZLE POSITION: OPEN on the left, 3/4, 1/2, 1/4, CLOSE on the right, over the top.)
      if (kind() == 3u) {
        a0 = rad(-70.0); a1 = rad(70.0); tn = 4.0; tper = 1.0; ln = 0.0;
        q = uv + vec2f(0.0, 0.25);
        nd[0] = vec4f(dial(4.0 - 3.6 * open, vmin, vmax, a0, a1), 0.80, 0.05, 0.0);
        ink = max(str_at(uv, vec2f(-0.56, 0.05), S_OPEN, 0.15, px, 0.0), str_at(uv, vec2f(0.54, 0.05), S_CLOSE, 0.15, px, 0.0));
        ink = max(ink, str_at(uv, vec2f(0.0, -0.18), S_NOZZLE, 0.13, px, 0.0));
      }
    }
    case 26u: { // fuel on board, lb x 1000
      a0 = rad(-135.0); a1 = rad(135.0); vmax = 14.0; tn = 28.0; tper = 2.0;
      ln = 8.0; lfirst = 0.0; lstep = 2.0; lr = 0.60; lh = 0.17;
      arcs[0] = vec4f(0.0, 2.0, 0.88, 0.95); arc_col[0] = vec3f(0.6, 0.02, 0.01);
      // (The Blackbird carries 80,000 lb: its scale runs to 90.)
      if (kind() == 7u) { vmax = 90.0; tn = 18.0; ln = 10.0; lstep = 10.0; arcs[0] = vec4f(0.0, 10.0, 0.88, 0.95); }
      // (The X-15's propellant, about 18,000 lb of oxygen and ammonia: to 20.)
      if (kind() == 16u) { vmax = 20.0; tn = 20.0; ln = 6.0; lstep = 4.0; arcs[0] = vec4f(0.0, 1.5, 0.88, 0.95); }
      nd[0] = vec4f(dial(P2.w * 2.20462 / 1000.0, vmin, vmax, a0, a1), 0.86, 0.035, 0.18); nn = 1;
      // (The F-4E's: the fuselage cells' 0 to 10 x 1000 lb over the top half, the total
      // internal fuel in the counter below (LBS TOTAL INTERNAL); the fuel is pooled here, so
      // the fuselage's share is taken as the total less the 3,100 lb of the wings' cells.)
      if (kind() == 3u) {
        let lb = P2.w * 2.20462;
        a0 = rad(-90.0); a1 = rad(90.0); vmax = 10.0; tn = 20.0; tper = 2.0; ln = 6.0; lstep = 2.0; lr = 0.66; lh = 0.15;
        arcs[0] = vec4f(0.0);
        nd[0] = vec4f(dial(max(lb - 3100.0, 0.0) / 1000.0, vmin, vmax, a0, a1), 0.80, 0.04, 0.0);
        let cb = abs(uv - vec2f(0.0, -0.30)) - vec2f(0.34, 0.11);
        if (max(cb.x, cb.y) < 0.0) { bg = vec3f(0.0); }
        tc = vec2f(0.0, -0.30); let nc = num_code(u32(lb / 10.0)); tcode = nc.x; tlen = nc.y; th = 0.17;
        hub = false;
      }
      // (Concorde's: tonnes, 96 of them with the tanks full.)
      if (kind() == 6u) {
        vmax = 100.0; tn = 20.0; ln = 6.0; lstep = 20.0;
        arcs[0] = vec4f(0.0, 10.0, 0.88, 0.95);
        nd[0] = vec4f(dial(P2.w / 1000.0, vmin, vmax, a0, a1), 0.86, 0.035, 0.18);
      }
    }
    case 27u: { // Mach number, tenths
      a0 = rad(20.0); a1 = rad(340.0); vmin = 0.4; vmax = 2.4; tn = 20.0; tper = 2.0;
      ln = 6.0; lfirst = 0.4; lstep = 0.4; ldiv = 0.1; lr = 0.62; lh = 0.15;
      // (The Blackbird's runs to Mach 3.6.)
      if (kind() == 7u) { vmax = 3.6; tn = 32.0; tper = 4.0; ln = 9.0; lh = 0.13; }
      // (The X-15's, from its inertial speed, to Mach 7.)
      if (kind() == 16u) { vmin = 0.0; vmax = 7.0; tn = 28.0; tper = 4.0; ln = 8.0; lfirst = 0.0; lstep = 1.0; ldiv = 1.0; lh = 0.14; }
      nd[0] = vec4f(dial(P3.x, vmin, vmax, a0, a1), 0.86, 0.035, 0.18); nn = 1;
    }
    // The Blackbird's own (aircraft/sr71).
    case 28u: { // an inlet spike's position, inches aft: forward below Mach 1.6, 26 in back by Mach 3.2 (as sr71 `anim` moves it)
      a0 = rad(-120.0); a1 = rad(120.0); vmax = 26.0; tn = 13.0; tper = 5.0;
      ln = 3.0; lfirst = 0.0; lstep = 10.0; lr = 0.56; lh = 0.22;
      arcs[0] = vec4f(0.0, 1.0, 0.88, 0.95); arc_col[0] = green;
      nd[0] = vec4f(dial(26.0 * smoothstep(1.6, 3.2, P3.x), vmin, vmax, a0, a1), 0.84, 0.05, 0.15); nn = 1;
    }
    case 29u: { // compressor inlet temperature (the air's total temperature), degrees C x 100: what limits its speed
      a0 = rad(-135.0); a1 = rad(135.0); vmax = 450.0; tn = 18.0; tper = 2.0;
      ln = 5.0; lfirst = 0.0; lstep = 100.0; ldiv = 100.0; lr = 0.58; lh = 0.2;
      arcs[0] = vec4f(0.0, 400.0, 0.88, 0.95); arc_col[0] = green;
      redline = 427.0;
      nd[0] = vec4f(dial(P3.w, vmin, vmax, a0, a1), 0.86, 0.04, 0.18); nn = 1;
    }
    case 6u: { // tachometer with its hour meter
      a0 = rad(-135.0); a1 = rad(135.0); vmax = 3500.0; tn = 35.0; tper = 5.0;
      ln = 8.0; lfirst = 0.0; lstep = 500.0; ldiv = 100.0;
      arcs[0] = vec4f(2100.0, 2700.0, 0.86, 0.95); arc_col[0] = green;
      // (The 172RG's: a wide green arc 2100-2500, a narrow one 2500-2700 for 7,500 ft and above; POH figure 2-3.)
      if (kind() == 0u) { arcs[0] = vec4f(2100.0, 2500.0, 0.86, 0.95); arcs[1] = vec4f(2500.0, 2700.0, 0.90, 0.95); arc_col[1] = green; }
      redline = 2700.0;
      // (The Archer III's, POH section 2: green 500-2700 rpm, red line 2700.)
      if (kind() == 17u) { arcs[0] = vec4f(500.0, 2700.0, 0.86, 0.95); }
      // (The DR400/180's, flight manual p. 2.06: red arc 2150-2350 rpm, green 2350-2600, red line 2700.)
      if (kind() == 8u) {
        arcs[0] = vec4f(2350.0, 2600.0, 0.86, 0.95);
        arcs[1] = vec4f(2150.0, 2350.0, 0.86, 0.95); arc_col[1] = vec3f(0.6, 0.02, 0.01);
      }
      nd[0] = vec4f(dial(P2.x, 0.0, vmax, a0, a1), 0.86, 0.035, 0.18); nn = 1;
      let hb = abs(uv - vec2f(0.0, -0.45)) - vec2f(0.2, 0.065);
      if (max(hb.x, hb.y) < 0.0) { bg = vec3f(0.0); tn = 0.0; ln = 0.0; }
      tc = vec2f(0.0, -0.45); tcode = num_code(u32(G.cockpit[2].w)).x; tlen = 4u; th = 0.085;
    }
    case 7u: { // manifold pressure
      a0 = rad(-135.0); a1 = rad(135.0); vmin = 10.0; vmax = 35.0; tn = 25.0; tper = 5.0;
      ln = 6.0; lfirst = 10.0; lstep = 5.0; lh = 0.16;
      arcs[0] = vec4f(15.0, 25.0, 0.86, 0.95); arc_col[0] = green;
      // (The Bonanza's IO-550-B: green 15 to 29.6 in Hg.)
      if (kind() == 10u) { arcs[0] = vec4f(15.0, 29.6, 0.86, 0.95); }
      nd[0] = vec4f(dial(P2.y, vmin, vmax, a0, a1), 0.86, 0.04, 0.18); nn = 1;
    }
    case 8u, 9u, 10u, 11u, 12u, 13u, 16u, 18u, 34u, 70u, 71u, 72u: { // small engine gauges, dial low on the face
      a0 = rad(-60.0); a1 = rad(60.0); tn = 10.0; tper = 5.0;
      q = (uv + vec2f(0.0, 0.35)) * 0.78;
      var v = 0.0; var g0 = 0.0; var g1 = 0.0;
      if (id == 8u) { v = P2.z; vmax = select(26.0, max(G.cockpit[0].w, 1.0), kind() == 0u || kind() == 10u || kind() == 17u); g0 = 2.0; g1 = vmax; }
      if (id == 9u) { v = P2.w; vmax = select(26.0, max(G.cockpit[0].w, 1.0), kind() == 0u || kind() == 10u || kind() == 17u); g0 = 2.0; g1 = vmax; }
      if (id == 10u) { v = P3.x; vmin = 100.0; vmax = 250.0; g0 = 100.0; g1 = 240.0; }
      if (id == 11u) { v = P3.y; vmax = 115.0; g0 = 60.0; g1 = 90.0; redline = 114.0; }
      if (id == 12u) { v = P3.w; vmin = -60.0; vmax = 60.0; g0 = -5.0; g1 = 60.0; }
      if (id == 13u) { v = P4.x; vmin = 3.0; vmax = 7.0; g0 = 4.5; g1 = 5.5; }
      if (id == 16u) { v = P3.z; g0 = 0.5; g1 = 0.8; }
      // (fuel flow, US gal/h: the Bonanza's, game/scene.rs `cockpit_globals` row 3 w)
      if (id == 34u) { v = G.cockpit[3].w; vmax = 30.0; g0 = 6.0; g1 = 27.0; }
      if (id == 18u) { v = select(P3.x * 1.6 + 30.0, G.cockpit[2].x, kind() == 0u || kind() == 10u); vmin = 200.0; vmax = 500.0; g0 = 200.0; g1 = 460.0; }
      // The 172RG's markings (POH figure 2-3): oil temperature green 100-245 F,
      // red line 245; oil pressure green 60-90 psi, red lines 25 and 115; CHT
      // green 200-500 F, red line 500; suction green 4.5-5.4 in Hg.
      if (kind() == 0u) {
        if (id == 10u) { vmax = 260.0; g1 = 245.0; redline = 245.0; }
        if (id == 11u) { vmax = 120.0; redline = 115.0; arcs[1] = vec4f(0.0, 25.0, 0.86, 0.95); arc_col[1] = vec3f(0.6, 0.02, 0.01); }
        if (id == 18u) { vmax = 520.0; g1 = 500.0; redline = 500.0; }
        if (id == 13u) { g1 = 5.4; }
      }
      // The DR400/180's (aircraft/dr400/cabin.rs): oil in degrees C and bar
      // (flight manual p. 2.06: 60-118 C green, red line 118; 3.8-6.5 bar
      // green, red at 1.7 and 7.9); its three tanks in litres, from the one
      // simulated fuel load: the wings' 40 l each above the main tank's 110 l
      // (70: the main tank); 71: fuel pressure, mbar (35-550 normal), as the
      // engine-driven pump delivers it running.
      if (kind() == 8u) {
        let litres = (P2.z + P2.w) * 3.785;
        if (id == 8u || id == 9u) { v = clamp((litres - 110.0) * 0.5, 0.0, 40.0); vmax = 40.0; g1 = 40.0; }
        if (id == 10u) { v = (P3.x - 32.0) / 1.8; vmin = 40.0; vmax = 140.0; g0 = 60.0; g1 = 118.0; redline = 118.0; }
        if (id == 11u) { v = P3.y * 0.0689; vmax = 10.0; g0 = 3.8; g1 = 6.5; redline = 7.9; }
      }
      // The Archer III's (POH section 2): oil temperature green 100-245 F, red
      // line 245; oil pressure green 55-95 psi, red lines 25 and 115; 72:
      // fuel pressure, psi (green 0.5-8, red lines at both), from the pumps
      // (game/scene.rs `cockpit_globals` row 12 x).
      if (kind() == 17u) {
        if (id == 10u) { vmax = 260.0; g1 = 245.0; redline = 245.0; }
        if (id == 11u) { vmax = 120.0; g0 = 55.0; g1 = 95.0; redline = 115.0; arcs[1] = vec4f(0.0, 25.0, 0.86, 0.95); arc_col[1] = vec3f(0.6, 0.02, 0.01); }
      }
      if (id == 72u) { v = G.cockpit[12].x; vmax = 10.0; g0 = 0.5; g1 = 8.0; redline = 8.0; arcs[1] = vec4f(0.0, 0.5, 0.86, 0.95); arc_col[1] = vec3f(0.6, 0.02, 0.01); }
      if (id == 70u) { v = min((P2.z + P2.w) * 3.785, 110.0); vmax = 110.0; g0 = 10.0; g1 = 110.0; }
      if (id == 71u) { v = 320.0 * smoothstep(250.0, 700.0, P2.x); vmax = 600.0; g0 = 35.0; g1 = 550.0; }
      arcs[0] = vec4f(g0, g1, 0.86, 0.95); arc_col[0] = green;
      if (kind() == 8u && id == 11u) { arcs[1] = vec4f(0.0, 1.7, 0.86, 0.95); arc_col[1] = vec3f(0.6, 0.02, 0.01); }
      if (id == 8u || id == 9u || id == 70u) {
        arcs[1] = vec4f(vmin, 2.0, 0.86, 0.95); arc_col[1] = vec3f(0.6, 0.02, 0.01);
        tc = vec2f(-0.55, 0.35); tcode = 0u; tlen = 1u; th = 0.16;
      }
      nd[0] = vec4f(dial(v, vmin, vmax, a0, a1), 0.9, 0.05, 0.0); nn = 1;
      ndl = 1.0 - smoothstep(0.06 - px, 0.06 + px, length(q));
      hub = false;
    }
    case 14u: { // clock, with a red sweep second hand
      a0 = 0.0; a1 = rad(360.0); vmax = 12.0; tn = 60.0; tper = 5.0;
      ln = 4.0; lfirst = 3.0; lstep = 3.0; lh = 0.2;
      let t = P4.y;
      nd[0] = vec4f(fract(t / 43200.0) * 6.2831853, 0.5, 0.05, 0.1);
      nd[1] = vec4f(fract(t / 3600.0) * 6.2831853, 0.8, 0.035, 0.1);
      nn = 2;
      let sec = needle(uv, floor(t) * 0.10471976, 0.9, 0.012, 0.2, px);
      col = vec3f(0.6, 0.05, 0.02) * sec;
      cov = sec;
    }
    case 1u: { // attitude indicator
      let roll = rad(P1.y);
      let pitch = P1.x;
      let qq = rot2(uv, roll);
      let hz = -pitch * 0.028;
      bg = mix(vec3f(0.2, 0.09, 0.03), vec3f(0.06, 0.2, 0.5), smoothstep(hz - px, hz + px, qq.y));
      if (r < 0.74) {
        ink = 1.0 - smoothstep(0.0, px * 1.5, abs(qq.y - hz) - 0.01);
        let k = clamp(round((qq.y - hz) / 0.14), -4.0, 4.0);
        let w = select(0.1, 0.2, abs(k - round(k / 2.0) * 2.0) < 0.5);
        let m = (1.0 - smoothstep(0.0, px, abs(qq.y - hz - k * 0.14) - 0.008)) * step(abs(qq.x), w) * step(0.5, abs(k));
        ink = max(ink, m);
      } else {
        // Bank scale on the rotating ring: 10, 20, 30, 45, 60, 90 degrees.
        let a = abs(ang_of(qq)) * 57.29578;
        let mk = select(select(select(round(a / 10.0) * 10.0, 45.0, a > 37.5 && a < 52.5), 60.0, a >= 52.5 && a < 75.0), 90.0, a >= 75.0);
        let d = abs(a - mk) * 0.017453 * r;
        let len = select(0.1, 0.18, mk == 30.0 || mk == 60.0 || mk == 90.0);
        ink = (1.0 - smoothstep(0.012, 0.012 + px, d)) * step(0.97 - len, r) * step(mk, 90.5) * select(0.0, 1.0, mk != 40.0 && mk != 50.0 && mk != 70.0 && mk != 80.0);
      }
      let tri = step(abs(uv.x), (0.74 - uv.y) * 0.5) * step(0.62, uv.y) * step(uv.y, 0.74);
      let wing = (1.0 - smoothstep(0.0, px, abs(uv.y) - 0.022)) * step(0.16, abs(uv.x)) * step(abs(uv.x), 0.5);
      let fixed_ = max(max(tri, wing), 1.0 - smoothstep(0.04, 0.04 + px, r));
      col = vec3f(0.75, 0.35, 0.02) * fixed_;
      cov = fixed_;
      if (kind() == 3u) {
        // The F-4E's ADI: a ball, light grey above the horizon and black below,
        // its pitch lines black on the grey; a white miniature aircraft.
        let sky = smoothstep(hz - px, hz + px, qq.y) * step(r, 0.74);
        bg = mix(vec3f(0.012), vec3f(0.46, 0.46, 0.43), sky);
        let dark = ink * sky;
        ink = ink * (1.0 - sky);
        col = vec3f(0.85, 0.85, 0.82) * fixed_;
        cov = max(fixed_, dark);
      }
      hub = false;
    }
    case 4u: { // heading indicator: the card turns under a fixed lubber line
      let hdg = rad(P0.w);
      a0 = 0.0; a1 = rad(360.0); tn = 72.0; tper = 2.0;
      q = rot2(uv, -hdg);
      let k = round((ang_of(uv) + hdg) / rad(30.0));
      let a = k * rad(30.0) - hdg;
      tp = rot2(uv - vec2f(sin(a), cos(a)) * 0.6, a);
      tc = vec2f(0.0);
      let cc = card_code(i32(k));
      tcode = cc.x; tlen = cc.y; th = 0.17;
      let lub = step(abs(uv.x), (0.98 - uv.y) * 0.4) * step(0.8, uv.y);
      let plane = max((1.0 - smoothstep(0.0, px, abs(uv.x) - 0.02)) * step(abs(uv.y + 0.05), 0.3), (1.0 - smoothstep(0.0, px, abs(uv.y - 0.05) - 0.02)) * step(abs(uv.x), 0.25));
      col = vec3f(0.75, 0.35, 0.02) * lub + vec3f(0.6) * plane;
      cov = max(lub, plane);
      hub = false;
    }
    case 3u: { // turn coordinator
      let qq = rot2(uv, clamp(P1.z / 3.0, -1.6, 1.6) * rad(20.0));
      let wing = (1.0 - smoothstep(0.0, px, abs(qq.y) - 0.025)) * step(abs(qq.x), 0.62);
      let body = 1.0 - smoothstep(0.07, 0.07 + px, length(qq));
      let fin = (1.0 - smoothstep(0.0, px, abs(qq.x) - 0.018)) * step(0.0, qq.y) * step(qq.y, 0.2);
      ink = max(max(wing, body), fin);
      // Level and standard-rate marks either side.
      let a = abs(ang_of(uv));
      let mk = select(rad(110.0), rad(90.0), a < rad(100.0));
      ink = max(ink, (1.0 - smoothstep(0.02, 0.02 + px, abs(a - mk) * r)) * step(0.66, r) * step(r, 0.85));
      // Inclinometer: a ball in a curved glass tube.
      let tube = vec2f(uv.x, uv.y + 0.52 - uv.x * uv.x * 0.25);
      if (abs(tube.y) < 0.09 && abs(tube.x) < 0.45) {
        let lines = 1.0 - smoothstep(0.0, px, abs(abs(tube.x) - 0.1) - 0.008);
        let ball = 1.0 - smoothstep(0.075 - px, 0.075 + px, length(tube - vec2f(clamp(P1.w, -1.0, 1.0) * 0.32, 0.0)));
        bg = mix(vec3f(0.45, 0.45, 0.42), vec3f(0.01), max(ball, lines));
      }
      hub = false;
    }
    case 15u: { // VOR / ILS course deviation indicator, on NAV 1 (G.nav, game/scene.rs `nav_globals`)
      let nv = G.nav;
      let flags = u32(nv.w + 0.5);
      let live = (flags & 1u) != 0u;
      // The OBS card turns under the index at the top: ticks every 5°, figures every 30°.
      let obs = rad(nv.z);
      a0 = 0.0; a1 = rad(360.0); tn = 72.0; tper = 2.0;
      q = rot2(uv, -obs);
      if (r < 0.8) { tn = 0.0; }
      let k = round((ang_of(uv) + obs) / rad(30.0));
      let a = k * rad(30.0) - obs;
      tp = rot2(uv - vec2f(sin(a), cos(a)) * 0.68, a);
      tc = vec2f(0.0);
      let cc = card_code(i32(k));
      tcode = cc.x; tlen = cc.y; th = 0.13;
      if (r < 0.6) { tlen = 0u; }
      let index = step(abs(uv.x), (0.99 - uv.y) * 0.35) * step(0.88, uv.y);
      // Five dots each side of centre for the course, and for the glide slope on the right.
      let kx = clamp(round(uv.x / 0.1), -5.0, 5.0);
      var dots = (1.0 - smoothstep(0.016, 0.016 + px, length(uv - vec2f(kx * 0.1, 0.0)))) * step(0.5, abs(kx));
      let gsl = (flags & 8u) != 0u;
      let ky = clamp(round(uv.y / 0.1), -5.0, 5.0);
      dots = max(dots, (1.0 - smoothstep(0.013, 0.013 + px, length(uv - vec2f(0.6, ky * 0.1)))) * step(0.5, abs(ky)));
      ink = max(ink, dots);
      // The course needle hangs from the top; full scale at the fifth dot.
      let dev = select(0.0, clamp(nv.x, -1.0, 1.0) * 0.5, live);
      ndl = (1.0 - smoothstep(0.0, px, abs(uv.x - dev) - 0.016)) * step(abs(uv.y), 0.62);
      // The glide slope needle, across, while it is alive (stowed below otherwise).
      let gy = select(-0.66, clamp(nv.y, -1.0, 1.0) * 0.5, gsl);
      ndl = max(ndl, (1.0 - smoothstep(0.0, px, abs(uv.y - gy) - 0.014)) * step(abs(uv.x), 0.5));
      // TO / FROM: a white triangle pointing up or down beside the centre.
      let tri_up = step(abs(uv.x + 0.3), (0.32 - uv.y) * 0.6) * step(0.2, uv.y);
      let tri_dn = step(abs(uv.x + 0.3), (uv.y + 0.32) * 0.6) * step(uv.y, -0.2);
      var tf = 0.0;
      if ((flags & 2u) != 0u) { tf = tri_up; }
      if ((flags & 4u) != 0u) { tf = tri_dn; }
      // The red NAV flag while the receiver hears nothing usable; the GS flag the same.
      let flag = step(abs(uv.x - 0.3), 0.12) * step(abs(uv.y - 0.32), 0.06) * select(1.0, 0.0, live);
      let gflag = step(abs(uv.x - 0.6), 0.06) * step(abs(uv.y - 0.6), 0.1) * select(1.0, 0.0, gsl);
      col = vec3f(0.75, 0.35, 0.02) * index + vec3f(0.7) * tf + vec3f(0.6, 0.02, 0.01) * max(flag, gflag);
      cov = max(max(index, tf), max(flag, gflag));
      hub = false;
    }
    case 30u: { // ADF: bearing relative to the nose, independent of NAV 1's OBS.
      a0 = 0.0; a1 = rad(360.0); vmax = 360.0; tn = 36.0; tper = 3.0;
      ln = 12.0; lfirst = 0.0; lstep = 30.0; ldiv = 10.0; lr = 0.68; lh = 0.14;
      if (G.cockpit[1].w > 0.5) {
        nd[0] = vec4f(rad(G.cockpit[1].z), 0.78, 0.025, 0.48); nn = 1;
      } else {
        col = vec3f(0.65,0.02,0.01) * step(abs(uv.x),0.16) * step(abs(uv.y-0.25),0.07);
        cov = max(col.r,0.0);
      }
    }
    case 17u: { // magnetic compass: a card seen edge-on through a window
      let hdg = O.params[5].x % 1000.0;
      let x = uv.x * 32.0 + hdg;
      let k = round(x / 5.0);
      let major = abs(k - round(k / 2.0) * 2.0) < 0.5;
      ink = (1.0 - smoothstep(0.008, 0.008 + px, abs(x - k * 5.0) / 32.0)) * step(select(0.3, 0.05, major), uv.y) * step(uv.y, 0.7);
      let kl = round(x / 30.0);
      tc = vec2f((kl * 30.0 - hdg) / 32.0, -0.35);
      let cc = card_code(i32(kl));
      tcode = cc.x; tlen = cc.y; th = 0.5;
      let lub = 1.0 - smoothstep(0.0, px, abs(uv.x) - 0.02);
      col = vec3f(0.6, 0.05, 0.02) * lub;
      cov = lub;
      bg = vec3f(0.02, 0.02, 0.022) * (1.0 - 0.4 * uv.y * uv.y);
      hub = false;
    }
    case 20u: { // outside air temperature, degrees C (the standard atmosphere's at this height)
      a0 = rad(-135.0); a1 = rad(135.0); vmin = -40.0; vmax = 50.0; tn = 18.0; tper = 2.0;
      ln = 5.0; lfirst = -40.0; lstep = 20.0; lr = 0.58; lh = 0.2;
      arcs[0] = vec4f(-40.0, 0.0, 0.88, 0.95); arc_col[0] = vec3f(0.05, 0.15, 0.5);
      nd[0] = vec4f(dial(15.0 - 1.98 * P0.y / 1000.0, vmin, vmax, a0, a1), 0.84, 0.045, 0.15); nn = 1;
    }
    case 19u, 33u: { // 172RG and DR400 fuel selector plates
      ink = 1.0 - smoothstep(0.0, px, abs(r - 0.92) - 0.02);
      // (The DR400/180's, flight manual p. 2.08: shut-off at the top, the main tank at the bottom.)
      let flip = select(1.0, -1.0, id == 33u);
      ink = max(ink, str_at(uv, vec2f(0.0,0.62 * flip), select(S_BOTH, S_MAIN, id == 33u), 0.17, px, 0.0));
      ink = max(ink, str_at(uv, vec2f(-0.62,0.0), S_L, 0.17, px, 0.0));
      ink = max(ink, str_at(uv, vec2f(0.62,0.0), S_R, 0.17, px, 0.0));
      ink = max(ink, str_at(uv, vec2f(0.0,-0.65 * flip), S_OFF, 0.17, px, 0.0));
      hub = false;
    }
    // ---- The C-130H's instruments (aircraft/c130/deck.rs `gauge_id`), all
    // from the one simulated engine (`c130_eng`) and the jet readings
    // game/scene.rs `instruments` sends (row 3.x carries the pitch trim for it).
    case 40u: { // torquemeter, in-lb x 1000 (T56-A-15: 19,600 the take-off limit), as the HC-130H's:
      // -5 at 1 o'clock clockwise through 0 at 3 to 25 at 11; no coloured arcs, a red
      // mark at the limit; the vernier (one turn a thousand) top right.
      a0 = rad(40.0); a1 = rad(340.0); vmin = -5.0; vmax = 25.0; tn = 30.0; tper = 5.0;
      ln = 7.0; lfirst = -5.0; lstep = 5.0; lr = 0.62; lh = 0.15;
      redline = 19.6;
      let tq = c130_eng().x / 1000.0;
      nd[0] = vec4f(dial(tq, vmin, vmax, a0, a1), 0.86, 0.03, 0.2); nn = 1;
      ink = max(ink, c130_sub(uv, vec2f(0.30, 0.47), 0.2, fract(tq), px));
      title = S_TORQUE; tpos = vec2f(0.0, -0.22);
    }
    case 41u: { // tachometer, percent RPM (100% = 13,820 rpm): the simulated speed, 72% at ground idle (c130_eng).
      // As the HC-130H's: 0 at the top clockwise to 100 at half past nine, the vernier (one
      // turn ten percent) top left, a red mark at the overspeed limit.
      a0 = 0.0; a1 = rad(285.0); vmax = 100.0; tn = 50.0; tper = 5.0;
      ln = 11.0; lfirst = 0.0; lstep = 10.0; lr = 0.63; lh = 0.14;
      redline = 103.5;
      let rpm = c130_eng().y;
      nd[0] = vec4f(a0 + rpm / 100.0 * (a1 - a0), 0.86, 0.03, 0.2); nn = 1;
      ink = max(ink, c130_sub(uv, vec2f(-0.30, 0.45), 0.19, fract(rpm / 10.0), px));
      title = S_RPM;
    }
    case 42u: { // turbine inlet temperature, deg C x 100 (1,083 the take-off limit), as the HC-130H's:
      // 0 at 1 o'clock clockwise to 12 at half past ten, a blue-green band round the
      // working range, the broad white pointer, the vernier (one turn a hundred) at
      // the top and the red flag window low (an estimate of its legend: not drawn).
      a0 = rad(30.0); a1 = rad(315.0); vmax = 1200.0; tn = 24.0; tper = 2.0;
      ln = 13.0; lfirst = 0.0; lstep = 100.0; ldiv = 100.0; lr = 0.63; lh = 0.14;
      arcs[0] = vec4f(300.0, 1050.0, 0.79, 0.84); arc_col[0] = vec3f(0.04, 0.42, 0.48);
      redline = 1083.0;
      nd[0] = vec4f(dial(P2.y, vmin, vmax, a0, a1), 0.80, 0.055, 0.12); nn = 1;
      ink = max(ink, c130_sub(uv, vec2f(0.0, 0.46), 0.17, fract(P2.y / 100.0), px));
      let flag = step(abs(uv.x), 0.11) * step(abs(uv.y + 0.40), 0.045);
      col += vec3f(0.55, 0.03, 0.02) * flag; cov = max(cov, flag);
      title = S_TIT; tpos = vec2f(0.0, -0.22);
    }
    case 43u: { // fuel flow, lb/h x 1000, on the HC-130H's non-linear dial (c130_ff_ang), printed in yellow
      let ff = P2.z * 2.20462 / 1000.0;
      nd[0] = vec4f(c130_ff_ang(clamp(ff, 0.0, 10.0)), 0.86, 0.035, 0.18); nn = 1;
      let ta = unwrap(ang_of(q), -0.05);
      let hv = c130_ff_val(ta);
      // Graduations every 100 lb/h to 3,000, every 500 on; long at each thousand.
      var tk = clamp(round(hv * 10.0) / 10.0, 0.0, 3.0);
      var major = abs(tk - round(tk)) < 0.01;
      if (hv > 3.0) { tk = clamp(round(hv * 2.0) / 2.0, 3.0, 10.0); major = abs(tk - round(tk)) < 0.01; }
      let in_scale = step(ta, rad(302.0));
      let tlen_ = select(0.085, 0.17, major);
      let tw = select(0.011, 0.022, major);
      let dd = abs(wrapa(ta - c130_ff_ang(tk))) * r;
      ink = max(ink, in_scale * smoothstep(0.95 - tlen_ - px, 0.95 - tlen_ + px, r) * smoothstep(0.95 + px, 0.95 - px, r) * (1.0 - smoothstep(tw - px, tw + px, dd)));
      let lv = clamp(round(hv), 0.0, 10.0);
      let la = c130_ff_ang(lv);
      let nc = num_code(u32(lv));
      if (in_scale > 0.5 || lv < 0.5) { tp = q; tc = vec2f(sin(la), cos(la)) * 0.62; tcode = nc.x; tlen = nc.y; th = 0.15; }
      title = S_FUEL_FLOW; tpos = vec2f(0.0, 0.2);
      ink_c = vec3f(0.80, 0.62, 0.22); ndl_c = vec3f(0.85, 0.66, 0.24);
    }
    case 44u, 45u, 46u, 47u, 48u: { // the oil: temperature, pressure, gearbox pressure, quantity; the oil cooler flap
      a0 = rad(-135.0); a1 = rad(135.0); tn = 20.0; tper = 5.0; lr = 0.6; lh = 0.17;
      let e = c130_eng();
      let turn = sat(P2.x / C130G_IDLE);
      var v = 0.0;
      if (id == 44u) { vmin = -50.0; vmax = 150.0; tn = 20.0; tper = 5.0; ln = 5.0; lfirst = -50.0; lstep = 50.0; arcs[0] = vec4f(60.0, 85.0, 0.88, 0.95); redline = 100.0; v = mix(P3.w, 75.0, e.z); title = S_OIL; units = S_TEMP; upos = vec2f(0.0, -0.5); }
      if (id == 45u) { vmax = 100.0; ln = 6.0; lstep = 20.0; arcs[0] = vec4f(50.0, 60.0, 0.88, 0.95); redline = 75.0; v = 55.0 * turn * turn; title = S_OIL_PRESS; }
      if (id == 46u) { vmax = 300.0; tn = 30.0; ln = 4.0; lstep = 100.0; ldiv = 100.0; arcs[0] = vec4f(150.0, 250.0, 0.88, 0.95); v = 210.0 * turn * turn; title = S_GEARBOX_OIL; }
      if (id == 47u) { vmax = 12.0; tn = 12.0; tper = 2.0; ln = 7.0; lstep = 2.0; arcs[0] = vec4f(0.0, 4.0, 0.88, 0.95); arc_col[0] = vec3f(0.6, 0.02, 0.01); v = 9.6; title = S_OIL_QTY; }
      if (id == 48u) { a0 = rad(190.0); a1 = rad(340.0); vmax = 100.0; tn = 10.0; ln = 2.0; lstep = 50.0; v = e.z * (15.0 + 55.0 * e.w); title = S_COOLER_FLAP; }
      if (id != 47u) { arc_col[0] = green; }
      // (As in the HC-130H photograph: the gearbox oil and oil quantity dials
      // carry blue-green bands; the oil dials are printed in yellow.)
      if (id == 46u) { arc_col[0] = vec3f(0.04, 0.42, 0.48); }
      if (id == 47u) { arcs[1] = vec4f(4.0, 12.0, 0.90, 0.96); arc_col[1] = vec3f(0.04, 0.42, 0.48); }
      if (id != 45u) { ink_c = vec3f(0.80, 0.62, 0.22); ndl_c = vec3f(0.85, 0.66, 0.24); }
      nd[0] = vec4f(dial(v, vmin, vmax, a0, a1), 0.86, 0.04, 0.18); nn = 1;
    }
    case 49u: { // radar altimeter, ft x 100, on its non-linear dial (c130_ra_ang); the needle stops at 2,500 ft
      nd[0] = vec4f(c130_ra_ang(clamp(P3.z, 0.0, 2500.0)), 0.86, 0.035, 0.18); nn = 1;
      // Graduations every 20 ft to 500, every 100 ft on to 2,500; long every 100 and every 500.
      let ta = unwrap(ang_of(q), -0.05);
      let hv = c130_ra_ft(ta);
      var tk = clamp(round(hv / 100.0) * 100.0, 500.0, 2500.0);
      var major = abs(tk - round(tk / 500.0) * 500.0) < 0.5;
      if (hv <= 500.0) { tk = clamp(round(hv / 20.0) * 20.0, 0.0, 500.0); major = abs(tk - round(tk / 100.0) * 100.0) < 0.5; }
      let tlen_ = select(0.085, 0.17, major);
      let tw = select(0.011, 0.022, major);
      let dd = abs(wrapa(ta - c130_ra_ang(tk))) * r;
      ink = max(ink, smoothstep(0.95 - tlen_ - px, 0.95 - tlen_ + px, r) * smoothstep(0.95 + px, 0.95 - px, r) * (1.0 - smoothstep(tw - px, tw + px, dd)));
      // The numbers: 1 to 5 down the right, 10, 15, 20, 25 up the left.
      var lv = clamp(round(hv / 500.0), 2.0, 5.0) * 500.0;
      if (hv <= 750.0) { lv = clamp(round(hv / 100.0), 1.0, 5.0) * 100.0; }
      let la = c130_ra_ang(lv);
      let nc = num_code(u32(round(lv / 100.0)));
      tp = q; tc = vec2f(sin(la), cos(la)) * 0.62; tcode = nc.x; tlen = nc.y; th = 0.14;
      title = S_RADIO_ALT; units = S_FT_X_100;
    }
    case 50u, 51u, 52u, 53u, 54u: { // hydraulic pressures, psi x 1000: utility, booster, auxiliary, brakes, rudder boost
      a0 = rad(-135.0); a1 = rad(135.0); vmax = 4.0; tn = 20.0; tper = 5.0;
      ln = 5.0; lfirst = 0.0; lstep = 1.0; lr = 0.6; lh = 0.18;
      arcs[0] = vec4f(2.8, 3.2, 0.88, 0.95); arc_col[0] = green;
      // The engine-driven pumps follow the engines; the auxiliary pump (electric) is
      // not simulated and the brake accumulator holds its charge.
      var v = 3.0 * smoothstep(0.2, 0.6, P2.x / C130G_IDLE);
      if (id == 52u) { v = 0.0; }
      if (id == 53u) { v = 2.9; }
      nd[0] = vec4f(dial(v, vmin, vmax, a0, a1), 0.86, 0.045, 0.18); nn = 1;
      var names = array<u32, 5>(S_UTILITY, S_BOOSTER, S_AUXILIARY, S_BRAKES, S_RUDDER_BOOST);
      title = names[id - 50u]; units = S_PSI_X_1000;
    }
    case 55u: { // flap position, percent of full travel (36 deg, c130::dims::FLAP_MAX_DEG)
      a0 = rad(-135.0); a1 = rad(135.0); vmax = 100.0; tn = 20.0; tper = 2.0;
      ln = 6.0; lfirst = 0.0; lstep = 20.0; lr = 0.6; lh = 0.16;
      nd[0] = vec4f(dial(P4.w / 36.0 * 100.0, vmin, vmax, a0, a1), 0.86, 0.045, 0.18); nn = 1;
      title = S_FLAPS; units = S_PERCENT;
    }
    case 56u, 57u: { // trim tab positions: elevator (from the pitch trim), rudder (no rudder trim simulated: 0)
      a0 = rad(-120.0); a1 = rad(120.0); vmin = -25.0; vmax = 25.0; tn = 10.0; tper = 5.0;
      ln = 3.0; lfirst = -25.0; lstep = 25.0; lr = 0.58; lh = 0.18;
      // The pitch trim (an angle of attack) across the dial's span: zero tab
      // where the aircraft is trimmed for cruise (C130G_TRIM.x), the stops
      // (25) at the trim's own limits either way. (The real tab's travel in
      // degrees was not found: the end marks are the trim's limits.)
      let t = P3.x - C130G_TRIM.x;
      let v = select(0.0, 25.0 * select(t / (C130G_TRIM.x - C130G_TRIM.y), t / (C130G_TRIM.z - C130G_TRIM.x), t > 0.0), id == 56u);
      nd[0] = vec4f(dial(v, vmin, vmax, a0, a1), 0.84, 0.05, 0.15); nn = 1;
      title = select(S_RUDDER_TAB, S_ELEV_TAB, id == 56u); tpos = vec2f(0.0, -0.45); units = select(S_L_R, S_NOSE_UP, id == 56u); upos = vec2f(0.0, 0.35);
    }
    case 58u, 59u: { // fuel quantity, lb x 1000: a tank's share (the fuel is pooled, not tank by tank) and the total
      a0 = rad(-135.0); a1 = rad(135.0); lr = 0.6; lh = 0.16;
      let lb = P2.w * 2.20462 / 1000.0;
      var v = lb / 8.0;
      vmax = 10.0; tn = 20.0; tper = 2.0; ln = 6.0; lstep = 2.0;
      if (id == 59u) { v = lb; vmax = 70.0; tn = 14.0; ln = 8.0; lstep = 10.0; }
      nd[0] = vec4f(dial(v, vmin, vmax, a0, a1), 0.86, 0.04, 0.18); nn = 1;
      title = S_FUEL_QTY; units = S_LBS_X_1000;
    }
    case 60u: { // a landing gear position indicator: the wheel down and locked, UP, striped in transit
      let g = P4.z;
      bg = vec3f(0.015);
      if (g > 0.99) {
        ink = (1.0 - smoothstep(0.0, px, abs(r - 0.55) - 0.07)) + (1.0 - smoothstep(0.0, px, r - 0.10));
      } else if (g < 0.01) {
        ink = str_at(uv, vec2f(0.0), S_UP, 0.75, px, 0.0);
      } else {
        ink = step(0.5, fract((uv.x + uv.y) * 2.2));
      }
      hub = false;
    }
    case 61u: { // horizontal situation indicator: the heading card, the course arrow and its deviation bar (NAV 1)
      let hdg = rad(P0.w);
      a0 = 0.0; a1 = rad(360.0); tn = 72.0; tper = 2.0;
      q = rot2(uv, -hdg);
      if (r < 0.72) { tn = 0.0; }
      let k = round((ang_of(uv) + hdg) / rad(30.0));
      let a = k * rad(30.0) - hdg;
      tp = rot2(uv - vec2f(sin(a), cos(a)) * 0.6, a);
      tc = vec2f(0.0);
      let cc = card_code(i32(k));
      tcode = cc.x; tlen = cc.y; th = 0.14;
      if (r < 0.5) { tlen = 0u; }
      let nv = G.nav;
      let live = (u32(nv.w + 0.5) & 1u) != 0u;
      let ca = rot2(uv, rad(nv.z) - hdg);
      let shaft = step(abs(ca.x), 0.018) * step(0.18, abs(ca.y)) * step(abs(ca.y), 0.55);
      let head = step(abs(ca.x), (0.62 - ca.y) * 0.45) * step(0.5, ca.y) * step(ca.y, 0.62);
      let dev = select(0.0, clamp(nv.x, -1.0, 1.0) * 0.3, live);
      let bar = step(abs(ca.x - dev), 0.018) * step(abs(ca.y), 0.17);
      let dots = (1.0 - smoothstep(0.02, 0.02 + px, length(vec2f(abs(ca.x) - round(abs(ca.x) / 0.15) * 0.15, ca.y)))) * step(0.1, abs(ca.x)) * step(abs(ca.x), 0.32);
      ink = max(ink, dots);
      let lub = step(abs(uv.x), (0.98 - uv.y) * 0.4) * step(0.84, uv.y);
      let plane = max((1.0 - smoothstep(0.0, px, abs(uv.x) - 0.02)) * step(abs(uv.y + 0.05), 0.2), (1.0 - smoothstep(0.0, px, abs(uv.y - 0.03) - 0.02)) * step(abs(uv.x), 0.16));
      let arrow = max(max(shaft, head), bar);
      col = vec3f(0.85, 0.15, 0.85) * arrow + vec3f(0.75, 0.35, 0.02) * lub + vec3f(0.75) * plane;
      cov = max(max(arrow, lub), plane);
      hub = false;
    }
    case 62u: { // a dial whose reading is not simulated (cabin pressure, the accelerometer...): needle at rest
      a0 = rad(-135.0); a1 = rad(135.0); vmax = 10.0; tn = 20.0; tper = 5.0;
      ln = 6.0; lfirst = 0.0; lstep = 2.0; lr = 0.6; lh = 0.17;
      nd[0] = vec4f(dial(0.0, vmin, vmax, a0, a1), 0.86, 0.04, 0.18); nn = 1;
    }
    // The Phantom's own (aircraft/f4; main.rs `instruments` puts its AOA units and load factor in row 3).
    case 63u: { // angle of attack, units 0 to 30: the approach (on-speed) index at 19.2
      a0 = rad(-150.0); a1 = rad(60.0); vmax = 30.0; tn = 30.0; tper = 5.0;
      ln = 4.0; lfirst = 0.0; lstep = 10.0; lr = 0.62; lh = 0.16;
      arcs[0] = vec4f(18.7, 19.7, 0.86, 0.97); arc_col[0] = vec3f(0.75, 0.75, 0.72);
      nd[0] = vec4f(dial(P3.w, vmin, vmax, a0, a1), 0.86, 0.04, 0.18); nn = 1;
      title = S_AOA; tpos = vec2f(0.0, -0.40); tsz = 0.12;
    }
    case 64u: { // accelerometer, g: -4 to 10, the limits marked red
      a0 = rad(-210.0); a1 = rad(210.0); vmin = -4.0; vmax = 10.0; tn = 28.0; tper = 2.0;
      ln = 8.0; lfirst = -4.0; lstep = 2.0; lr = 0.62; lh = 0.16;
      arcs[0] = vec4f(8.5, 10.0, 0.86, 0.97); arc_col[0] = vec3f(0.6, 0.02, 0.01);
      arcs[1] = vec4f(-4.0, -3.0, 0.86, 0.97); arc_col[1] = vec3f(0.6, 0.02, 0.01);
      nd[0] = vec4f(dial(P3.y, vmin, vmax, a0, a1), 0.86, 0.04, 0.18); nn = 1;
    }
    default: {}
  }
  // The dial, drawn once whatever the instrument.
  if (tn > 0.0) {
    ink = max(ink, ticks(q, a0, a1, tn, tper, px));
    for (var i = 0; i < 3; i++) {
      if (arcs[i].x != arcs[i].y) {
        let m = arc(q, dial(arcs[i].x, vmin, vmax, a0, a1), dial(arcs[i].y, vmin, vmax, a0, a1), arcs[i].z, arcs[i].w, px);
        col += arc_col[i] * m;
        cov = max(cov, m);
      }
    }
    if (redline > -1e8) {
      let m = arc(q, dial(redline, vmin, vmax, a0, a1) - 0.012, dial(redline, vmin, vmax, a0, a1) + 0.012, 0.78, 0.97, px);
      col += vec3f(0.6, 0.02, 0.01) * m;
      cov = max(cov, m);
    }
  }
  for (var i = 0; i < nn; i++) {
    ndl = max(ndl, needle(q, nd[i].x, nd[i].y, nd[i].z, nd[i].w, px));
  }
  // Lettering: the nearest number round the dial, or the instrument's own.
  if (ln > 0.0) {
    let ang = unwrap(ang_of(q), min(a0, a1) - 0.3);
    let x = vmin + (ang - a0) / (a1 - a0) * (vmax - vmin);
    let k = clamp(round((x - lfirst) / lstep), 0.0, ln - 1.0);
    let v = lfirst + k * lstep;
    let a = a0 + (v - vmin) / (vmax - vmin) * (a1 - a0);
    let c = vec2f(sin(a), cos(a)) * lr;
    if (length(q - c) < length(tp - tc)) {
      let nc = num_code(u32(round(abs(v) / ldiv)));
      tp = q; tc = c; tcode = nc.x; tlen = nc.y; th = lh;
    }
  }
  if (tlen > 0u) { ink = max(ink, label_code(tp, tc, tcode, tlen, th, px)); }
  if (title > 0u) { ink = max(ink, str_at(uv, tpos, title, tsz, px, 0.0)); }
  if (units > 0u) { ink = max(ink, str_at(uv, upos, units, tsz * 0.72, px, 0.0)); }
  if (hub) {
    let hb = 1.0 - smoothstep(0.075 - px, 0.075 + px, r);
    ndl = ndl * (1.0 - hb);
    col = mix(col, vec3f(0.02), hb);
    cov = max(cov, hb);
  }
  var c = mix(bg, col / max(cov, 1e-3), sat(cov));
  c = mix(c, ink_c, ink * (1.0 - cov * 0.5));
  c = mix(c, ndl_c, ndl);
  c *= 1.0 - 0.6 * smoothstep(0.8, 1.0, r) * step(r, 1.01) * select(1.0, 0.0, id == 17u);
  return vec4f(c, max(ink, ndl) * 0.8 + cov * 0.2);
}

// Radio readouts (emissive): up to two strings per display.
fn display(id: u32, uv: vec2f, px: f32) -> vec3f {
  var size = vec2f(0.048, 0.0085);
  var c0 = vec2f(9.0); var k0 = 0u; var n0 = 0u; var h0 = 0.0105; var col0 = vec3f(0.0);
  var c1 = vec2f(9.0); var k1 = 0u; var n1 = 0u; var h1 = 0.0105; var col1 = vec3f(0.0);
  var bg = vec3f(0.0);
  switch id {
    case 0u: { // nav-com: active and standby
      let freq = u32(round(G.cockpit[1].x * 100.0));
      c0 = vec2f(-0.023, 0.0); k0 = pack(freq / 10000u, freq / 1000u % 10u, freq / 100u % 10u, 14u, freq / 10u % 10u, freq % 10u); n0 = 6u; col0 = vec3f(0.35, 1.0, 0.45);
      if (freq == 0u) {
        n0 = 0u;
        bg = vec3f(0.2,0.7,0.3) * str_at(uv,vec2f(-0.45,0.0),select(S_OFF,S_ILS,G.cockpit[3].z>0.5),0.75,px*100.0,0.0);
      }
      let adf = num_code(u32(G.cockpit[1].y));
      c1 = vec2f(0.024, 0.0); k1 = adf.x; n1 = adf.y; col1 = vec3f(0.2, 0.55, 0.25);
    }
    case 1u: { // No simulated GA autopilot: do not display a fictitious selected altitude.
      bg = vec3f(0.25,0.14,0.025) * str_at(uv,vec2f(0.0),S_OFF,0.8,px*100.0,0.0);
    }
    case 2u: { // transponder: code and pressure altitude
      c0 = vec2f(0.012, 0.0); k0 = pack(1u, 2u, 0u, 0u, 0u, 0u); n0 = 4u; col0 = vec3f(1.0, 0.55, 0.1);
      let a = num_code(u32(max(G.cockpit[0].y, 0.0)));
      c1 = vec2f(-0.025, 0.0); k1 = a.x; n1 = a.y; h1 = 0.007; col1 = vec3f(0.6, 0.33, 0.06);
    }
    case 3u: { // GPS: a heading-up moving map, ground speed in the corner
      size = vec2f(0.052, 0.027);
      // Heading-up navigation plot, 10 NM to the edge: actual relative station positions.
      let heading = rad(O.params[0].w);
      let grid = 1.0 - smoothstep(0.005, 0.012, min(abs(fract(uv.x * 2.0 + 0.5)-0.5), abs(fract(uv.y * 2.0 + 0.5)-0.5)));
      bg = vec3f(0.015,0.035,0.045) + vec3f(0.025) * grid;
      let waypoint = rot2(G.cockpit[3].xy, -heading);
      if (G.cockpit[3].z > 0.5) {
        let delta = uv - waypoint;
        let dotmark = 1.0 - smoothstep(0.025,0.045,length(delta));
        let along = clamp(dot(uv,waypoint)/max(dot(waypoint,waypoint),0.0001),0.0,1.0);
        let route = 1.0-smoothstep(0.008,0.014,length(uv-waypoint*along));
        bg = mix(bg,vec3f(0.8,0.1,0.8),max(dotmark,route)*0.9);
      }
      for (var i=4u; i<8u; i++) {
        let station = rot2(G.cockpit[i].xy,-heading);
        let dotmark = (1.0-smoothstep(0.015,0.025,length(uv-station))) * G.cockpit[i].z;
        bg = mix(bg,vec3f(0.3,0.7,0.9),dotmark);
      }
      let own = step(abs(uv.x),(0.12-uv.y)*0.5)*step(-0.08,uv.y);
      bg = mix(bg,vec3f(0.9),own);
      let gs = num_code(u32(G.cockpit[0].z));
      c0 = vec2f(-0.04,0.021); k0=gs.x; n0=gs.y; h0=0.006; col0=vec3f(1.0);
    }
    case 5u: { // hour meter
      size = vec2f(0.021, 0.0065);
      c0 = vec2f(0.0); k0 = num_code(u32(G.cockpit[2].w * 10.0)).x; n0 = 5u; h0 = 0.008; col0 = vec3f(0.9);
    }
    default: {}
  }
  let q = uv * size;
  var c = bg;
  if (n0 > 0u) { c = mix(c, col0, label_code(q, c0, k0, n0, h0, px)); }
  if (n1 > 0u) { c = mix(c, col1, label_code(q, c1, k1, n1, h1, px)); }
  return c;
}

// ---------------------------------------------------------------- lighting

fn ggx(ndh: f32, a: f32) -> f32 {
  let a2 = a * a;
  let d = ndh * ndh * (a2 - 1.0) + 1.0;
  return a2 / (PI * d * d);
}
fn vis(ndv: f32, ndl: f32, a: f32) -> f32 {
  let k = a * 0.5;
  return 0.25 / ((ndv * (1.0 - k) + k) * (ndl * (1.0 - k) + k));
}

// ---------------------------------------------------------------- the Hornet (aircraft/fa18)

// Its paint: three pictures of it (from above, from below and from the left
// side, the layers of t_paint) projected back onto the skin, each where the
// surface faces that way. The rectangles they cover are GUIDE_* in
// assets/blender/fa18.py. rgb the paint; a 0 where no picture faces the
// surface (the lips of the intakes, the ends of things).
// The other painted types' work the same way, each with its own rectangle
// (PT, from its aircraft::Paint); those with a picture of each side have
// their lettering the right way round on both.
// The A350's two more side pictures (assets/blender/a350_paint.py: side_body,
// right_body) see only its body and what is close to it, the wing's and the
// tailplane's roots and their fillets: seen whole from a side, the outer wing,
// the nacelles and the outer tailplane stand in front of them, and those
// surfaces face sideways too. How far out from the centreline they see, at
// station L.z (a350.py `body_x`: 3.8 m along the cabin, in to 2.3 m from 48
// to 58 m aft of the radome's tip, which is 30.93 m ahead of the datum).
fn a350_body_x(z: f32) -> f32 { return mix(3.8, 2.3, clamp((z + 30.93 - 48.0) / 10.0, 0.0, 1.0)); }

fn hornet_paint(L: vec3f, Nl: vec3f, dLx: vec3f, dLy: vec3f) -> vec4f {
  // across (and up the side views), fore and aft; then how far the pictures' edges are from the datum: to the side, ahead, below
  let box = PT.box.xy;
  let off = vec3f(PT.box.x * 0.5, PT.box.zw);
  let n = Nl * inverseSqrt(max(dot(Nl, Nl), 1e-12));
  var w = vec3f(pow(max(n.y, 0.0), 4.0), pow(max(-n.y, 0.0), 4.0), pow(abs(n.x), 4.0));
  let sum = w.x + w.y + w.z;
  if (sum < 0.02) { return vec4f(0.0); }
  w /= sum;
  let v = (L.z + off.y) / box.y;
  let dv = vec2f(dLx.z, dLy.z) / box.y;
  var c = vec3f(0.0);
  if (w.x > 0.004) { c += w.x * textureSampleGrad(t_paint, s_aniso, vec2f((L.x + off.x) / box.x, v), 0, vec2f(dLx.x / box.x, dv.x), vec2f(dLy.x / box.x, dv.y)).rgb; }
  if (w.y > 0.004) { c += w.y * textureSampleGrad(t_paint, s_aniso, vec2f((off.x - L.x) / box.x, v), 1, vec2f(-dLx.x / box.x, dv.x), vec2f(-dLy.x / box.x, dv.y)).rgb; }
  // (With six pictures, the A350's, its body's own side pictures near the centreline.)
  let near_body = PT.view.x > 5.5 && abs(L.x) < a350_body_x(L.z);
  if (w.z > 0.004) { c += w.z * textureSampleGrad(t_paint, s_aniso, vec2f((L.y + off.z) / box.x, v), 2 + select(0, 1, PT.view.x > 3.5 && n.x > 0.0) + select(0, 2, near_body), vec2f(dLx.y / box.x, dv.x), vec2f(dLy.y / box.x, dv.y)).rgb; }
  return vec4f(c, 1.0);
}

// Where the engines' exhaust leaves: how far out the engines' centrelines
// are and their height, and the station of the nozzle exits. The Hornet's:
// 0.52 m either side, 0.05 m below the datum, at z = 8.0.
// The Phantom's (assets/blender/f4.py): 0.50 m either side, 0.36 m below, at z = 5.4.
const F4_NOZZLE = vec3f(0.50, -0.36, 5.4);
// The Raptor's (assets/blender/f22.py): 0.78 m either side, 0.12 m below, at z = 7.3. Its
// nozzles are flat, 1.3 m long from their hinge with the flame holder 0.9 m
// in, and its jets leave them wider than they are tall (PLUME_SQUASH there).
const F22_NOZZLE = vec3f(0.78, -0.12, 7.3);
const F22_SQUASH = vec2f(1.30, 0.65);
// The Blackbird's (assets/blender/sr71.py, moved 3.3 m forward onto its centre of gravity: sr71/mod.rs `CG`): out on the wings, 4.12 m either side, 0.10 m below, at z = 9.1.
// Its nozzles are the Hornet's 1.85 times as wide and 1.5 m long, its plumes as much wider and 2.5 times as long.
const SR71_NOZZLE = vec3f(4.12, -0.10, 8.55);
const SR71_PLUME = vec2f(1.853, 2.5);
fn nozzle() -> vec3f { return select(select(select(vec3f(0.52, -0.05, 8.0), F4_NOZZLE, kind() == 3u), F22_NOZZLE, kind() == 4u), SR71_NOZZLE, kind() == 7u); }
// How long the nozzle is, shroud to lip, and how deep inside it is lit.
fn nozzle_len() -> vec2f { return select(select(select(vec2f(0.85, 0.58), vec2f(0.70, 0.62), kind() == 3u), vec2f(1.3, 0.9), kind() == 4u), vec2f(1.135, 2.2), kind() == 7u); }
fn plume_r(L: vec3f) -> f32 { return length(vec2f(abs(L.x) - nozzle().x, L.y - nozzle().y) / select(select(vec2f(1.0), F22_SQUASH, kind() == 4u), vec2f(SR71_PLUME.x), kind() == 7u)); }

// The Phantom's two cockpits under their canopy, as the Hornet's tub below:
// half width, floor, front and back; and where an eye inside them is: half
// width, lowest, highest, front, back.
const F4_TUB = vec4f(0.56, 0.2, -6.56, -2.75);
const F4_CABIN = array<f32, 5>(0.6, 0.2, 1.5, -6.4, -2.5);
// The Raptor's cockpit, likewise.
const F22_TUB = vec4f(0.48, 0.1, -7.1, -4.1);
const F22_CABIN = array<f32, 5>(0.55, 0.1, 1.35, -7.1, -3.9);
// Its HUD's combiner (f22/pit.rs HUD_BASE): half width, lowest, highest, front, back.
const F22_HUD = array<f32, 5>(0.125, 0.86, 1.07, -6.20, -6.08);
// Concorde (assets/blender/concorde.py, kind 6): four engines, their centrelines 4.755 m and
// 6.105 m either side and 1.92 m below the datum, the nozzles' exits at z = 19.5; the
// buckets are 1.6 m long with the flame holders 1.2 m in; its reheat plumes are 1.4 times
// the Hornet's. Its flight deck: half width, floor, front and back; and an eye inside it.
const CONCORDE_NOZZLE = vec4f(4.755, 6.105, -1.82, 18.9);
const CONCORDE_PLUME = 1.4;
const CONCORDE_TUB = vec4f(1.36, -0.75, -25.3, -20.85);
const CONCORDE_CABIN = array<f32, 5>(1.3, -0.75, 1.5, -25.3, -20.85);
// The G650's flight deck (g650/mod.rs: the nose section's skin, FLOOR_Y, DECK_Z), likewise.
const G650_TUB = vec4f(1.20, -0.36, -12.75, -9.95);
const G650_CABIN = array<f32, 5>(1.15, -0.36, 1.55, -12.75, -9.95);
// The A350's flight deck (a350/mod.rs: the nose section from the radome's joint to DECK_Z, above FLOOR_Y), likewise.
const A350_TUB = vec4f(2.3, -0.02, -29.53, -25.93);
const A350_CABIN = array<f32, 5>(2.25, -0.02, 2.9, -29.53, -25.93);
// The A320's flight deck and passenger cabin (a320/mod.rs), likewise.
const A320_TUB = vec4f(1.99, 0.15, -15.44, 14.6);
const A320_CABIN = array<f32, 5>(1.85, 0.15, 2.55, -15.40, 14.5);
// The nozzle a point belongs to: `nozzle()`, or of two engines a side the nearer one.
fn nozzle_at(L: vec3f) -> vec3f {
  if (kind() == 6u) { return vec3f(select(CONCORDE_NOZZLE.x, CONCORDE_NOZZLE.y, abs(L.x) > 0.5 * (CONCORDE_NOZZLE.x + CONCORDE_NOZZLE.y)), CONCORDE_NOZZLE.zw); }
  return nozzle();
}
// How many times the Hornet's size the plume is, and its radius about its own engine's jet in the Hornet's measure.
fn plume_scale() -> f32 { return select(1.0, CONCORDE_PLUME, kind() == 6u); }
fn plume_r_at(L: vec3f) -> f32 {
  if (kind() == 6u) { let n = nozzle_at(L); return length(vec2f(abs(L.x) - n.x, L.y - n.y)) / CONCORDE_PLUME; }
  return plume_r(L);
}
// The Blackbird's two cockpits, likewise.
const SR71_TUB = vec4f(0.46, -0.02, -15.8, -12.3);
const SR71_CABIN = array<f32, 5>(0.5, 0.0, 1.25, -15.4, -12.2);

// The X-15 (aircraft/x15, kind 16): its one XLR99 on the centreline, the
// nozzle's exit (x15.py NOZZLE_EXIT_FT) and its radius. tint.x how thin the
// air is (0 sea level .. 1 a vacuum), tint.y how hard the chamber burns, tint.z
// the throttle's share of full thrust (0.5 .. 1).
const X15_NOZZLE = vec4f(0.0, -0.076, 5.959, 0.499);
// Its cockpit, under the canopy: the round body's largest radius about its
// centre, lowest, front and back; and where an eye inside it is (x15/pit.rs).
const X15_TUB = vec4f(0.686, -0.56, -6.95, -3.90);
const X15_CABIN = array<f32, 5>(0.5, -0.5, 0.8, -6.9, -4.0);
// The X-15's black: a high-emissivity, heat-resistant paint over the Inconel X
// skin, a semi-gloss when fresh that showed the sky and the lakebed in it (the
// flight photographs in Jenkins, SP-2007-562), which each flight's heating
// dulled unevenly: flatter toward the nose, along the leading edges and on the
// belly, and in mottled patches that differed from panel to panel. Returns the
// paint's roughness. (Estimated from photographs; no measured gloss is known.)
fn x15_rough(L: vec3f, Nl: vec3f, wear: f32, px: f32) -> f32 {
  let n = Nl * inverseSqrt(max(dot(Nl, Nl), 1e-12));
  // A faint orange peel, gone where a pixel spans it (it would only sparkle).
  var r = 0.18 + 0.03 * (nz(L * 9.0).r - 0.5) * (1.0 - smoothstep(0.004, 0.015, px));
  // Mottling: broad patches the heat flattened (the noise's smooth Perlin channel:
  // its cellular ones leave a lacy pattern in the highlights).
  let m = nz(L * 0.42).r + 0.35 * (nz(L * 1.3).r - 0.5);
  r += 0.13 * smoothstep(0.45, 0.85, m);
  // The nose ahead of the canopy, the belly, the leading edges.
  r += 0.12 * smoothstep(-6.6, -8.6, L.z);
  r += 0.07 * sat(-n.y * 1.3 - 0.2);
  r += 0.10 * smoothstep(0.55, 1.0, wear);
  return r;
}

// The skin's panels are not quite flat (the Inconel sheet between the frames
// and stringers, the expansion it was built to take): a height a fraction of a
// millimetre high over half a metre or so, that only shows as the reflections
// wander across a glossy surface. Faded out where a pixel spans too much of it.
fn x15_waves(L: vec3f, px: f32) -> f32 {
  // (The noise's smooth Perlin channel: its cellular ones read as hammered metal.)
  let w = nz(L * vec3f(0.30, 0.30, 0.18)).r;
  return (w - 0.5) * 0.004 * (1.0 - smoothstep(0.02, 0.08, px));
}

// How far a point of the plume's shells is pushed out from its axis: wider
// the thinner the air and the further aft, where nothing holds the exhaust in.
fn x15_spread(z: f32) -> f32 {
  let thin = O.tint.x;
  let d = max(z - X15_NOZZLE.z, 0.0);
  return 1.0 + thin * thin * (0.15 + 0.5 * d / 6.0);
}
// Ammonia and liquid oxygen burn almost clear: a pale violet-blue core off the
// nozzle with shock diamonds standing in it low down, a faint salmon sheath; up
// high the diamonds go and the plume opens out, fainter. (Photographs of
// launches and the XLR99 on its stand: the flame is hard to see in daylight.)
fn x15_plume(in: VOut) -> vec4f {
  let layer = u32(in.mat.w + 0.5);
  let L = in.L;
  let lit = burner();
  if (lit < 0.01) { discard; }
  let thin = O.tint.x;
  let pw = mix(0.6, 1.0, sat((O.tint.z - 0.5) * 2.0));
  let z = L.z - X15_NOZZLE.z;
  let R = X15_NOZZLE.w;
  let ndv = abs(dot(normalize(in.N), normalize(in.P)));
  let t = G.time.x;
  let n1 = nz(vec3f(L.x * 1.2, L.y * 1.2, z * 0.25 - t * 9.0));
  let n2 = nz(vec3f(L.x * 3.5, L.y * 3.5, z * 0.7 - t * 19.0));
  if (layer == 0u) {
    // Heat haze, less of it the thinner the air.
    let k = 0.75 * lit * (1.0 - 0.8 * thin) * (0.3 + 0.7 * smoothstep(0.0, 0.6, ndv)) * smoothstep(-0.1, 1.0, z) * (1.0 - smoothstep(9.0, 19.0, z));
    if (k < 0.01) { discard; }
    let off = (vec2f(n1.g, n1.b) - 0.5 + (vec2f(n2.r, n2.a) - 0.5) * 0.6) * k * 0.06 / max(length(in.P), 2.0);
    let uv = in.clip.xy * G.screen.zw + off;
    var seen = textureLoad(t_scene, vec2i(in.clip.xy), 0).rgb;
    let q = vec2i(clamp(uv * G.screen.xy, vec2f(0.0), G.screen.xy - 1.0));
    if (textureLoad(t_gdepth, q, 0) <= in.clip.z) { seen = textureSampleLevel(t_scene, s_clamp, uv, 0.0).rgb; }
    let a = sat(k * 1.6);
    return vec4f(seen * a, a);
  }
  let l = light_at_nv(in.P);
  let night = 1.0 - smoothstep(-0.08, 0.1, dot(l.upn, G.sun_dir.xyz));
  // (The diamonds stand about a nozzle's width and a half apart, fading aft and with height.)
  let dia = pow(0.5 + 0.5 * cos((z / (R * 2.9) - 0.4) * 6.2832), 3.0) * exp(-max(z, 0.0) / 3.2) * smoothstep(0.2, 0.8, z) * (1.0 - 0.85 * thin);
  let cone = exp(-max(z, 0.0) / 0.6);
  let flick = 0.75 + 0.5 * n1.r;
  var col = vec3f(0.0);
  var glow = 0.0;
  if (layer == 2u) {
    let s = z / 4.4;
    col = mix(vec3f(0.62, 0.62, 1.0), vec3f(0.95, 0.70, 0.75), smoothstep(0.1, 0.8, s));
    col = mix(col, vec3f(1.0, 0.92, 0.85), sat(dia * 1.3));
    glow = (0.12 + 0.8 * cone + 1.6 * dia) * pow(ndv, 1.3) * (1.0 - smoothstep(0.4, 1.0, s)) * flick;
  } else if (layer == 1u) {
    let s = z / mix(8.5, 12.0, thin);
    col = mix(vec3f(0.85, 0.55, 0.60), vec3f(1.0, 0.55, 0.30), smoothstep(0.3, 0.95, s));
    glow = (0.10 + 0.2 * cone + 0.25 * dia) * pow(ndv, mix(1.8, 0.8, thin)) * (1.0 - smoothstep(0.3, 1.0, s)) * (0.5 + n2.g);
  } else {
    let r = length(L.xy - X15_NOZZLE.xy) / max(R * (1.0 - 0.6 * z / 7.0), 0.08);
    col = mix(vec3f(0.80, 0.78, 1.0), vec3f(0.95, 0.60, 0.65), sat(smoothstep(0.0, 6.0, z) * 0.6 + 0.4 * r));
    glow = 0.18 * pow(ndv, 3.0) * pow(sat(1.0 - r * r), 1.5) * (1.0 - smoothstep(2.5, 6.5, z)) * (0.6 + 1.2 * dia + 0.6 * cone) * flick;
  }
  glow *= lit * pw * smoothstep(-0.12, 0.1, z) * mix(1.0, 0.45, thin);
  if (glow < 0.0005) { discard; }
  return vec4f(col * glow * G.sun_dir.w * mix(0.08, 0.008, night), 0.0);
}

// The rocket (aircraft/starship, kind 5): each stage's engines make one plume on
// the centreline. Its radius at the exit, the station of the exit plane and
// the length of the flame, for the booster and for the ship (starship.py).
// tint.z says which stage is burning (0 the booster, 1 the ship, 2 both: the
// ship lit on top of the booster's centre engines as they part) and, in its
// fraction, how many of its engines (0.9 = all); tint.w how thin the air is
// (0 sea level .. 1 a vacuum); glow.z how hot the air makes the ship's tiles.
const ROCKET_BOOSTER = vec3f(4.3, 48.0, 64.0);
const ROCKET_SHIP = vec3f(3.8, -23.2, 28.0);
// How hard the engines of the stage this point belongs to are burning.
fn rocket_lit(L: vec3f) -> f32 {
  let stage = floor(O.tint.z + 0.01);
  return burner() * select(step(0.5, stage), 1.0 - step(0.5, stage) + step(1.5, stage), L.z > 40.0);
}
// The share of that stage's engines that are (all of the ship's while staging).
fn rocket_some(L: vec3f) -> f32 {
  return select(sat(fract(O.tint.z + 0.01) / 0.9), 1.0, O.tint.z > 1.99 && L.z < 40.0);
}
// How wide their flame stands, as a share of all of them burning: three in
// the middle make a thin core, all 33 the full fan.
fn rocket_width(L: vec3f) -> f32 {
  return 0.12 + 0.88 * pow(rocket_some(L), select(1.3, 0.6, L.z > 40.0));
}
// And how far out a point of the plume's shells is pushed for that: wider
// still the thinner the air and the further behind the engines, where
// nothing holds the exhaust in.
fn rocket_spread(L: vec3f) -> f32 {
  let S = select(ROCKET_SHIP, ROCKET_BOOSTER, L.z > 40.0);
  let thin = O.tint.w;
  return rocket_width(L) * (1.0 + thin * thin * (0.5 + 5.0 * max(L.z - S.y, 0.0) / S.z));
}
// Is the engine whose bell this is one of those burning? (The booster's rim
// of 20 only with all 33, its ring of 10 with the inner 13; the ship's three
// vacuum engines only with all six.)
fn rocket_bell(L: vec3f) -> f32 {
  let r = length(L.xy);
  let some = rocket_some(L);
  return select(select(1.0, step(0.75, some), r > 1.6), select(select(1.0, step(0.3, some), r > 1.5), step(0.9, some), r > 3.1), L.z > 40.0);
}
// Methane and oxygen burn almost clear: a blue-white core going violet, shock
// diamonds a couple of plume-widths apart, an orange tail where it meets the
// air; fainter and wider the thinner the air.
fn rocket_plume(in: VOut) -> vec4f {
  let layer = u32(in.mat.w + 0.5);
  let L = in.L;
  let lit = rocket_lit(L);
  if (lit < 0.01) { discard; }
  let S0 = select(ROCKET_SHIP, ROCKET_BOOSTER, L.z > 40.0);
  let wide = rocket_width(L);
  // (The diamonds stand as far apart as the flame is wide.)
  let S = vec3f(S0.x * wide, S0.yz);
  let some = mix(0.55, 1.0, rocket_some(L));
  let thin = O.tint.w;
  let z = L.z - S.y;
  let s = z / S.z;
  let ndv = abs(dot(normalize(in.N), normalize(in.P)));
  let t = G.time.x;
  let n1 = nz(vec3f(L.x * 0.22, L.y * 0.22, z * 0.045 - t * 5.0));
  let n2 = nz(vec3f(L.x * 0.8, L.y * 0.8, z * 0.15 - t * 13.0));
  if (layer == 0u) {
    let k = 0.7 * lit * (1.0 - thin) * (0.3 + 0.7 * smoothstep(0.0, 0.6, ndv)) * smoothstep(-0.5, 6.0, z) * (1.0 - smoothstep(0.8, 1.35, s));
    if (k < 0.01) { discard; }
    let off = (vec2f(n1.g, n1.b) - 0.5 + (vec2f(n2.r, n2.a) - 0.5) * 0.6) * k * 0.5 / max(length(in.P), 20.0);
    let uv = in.clip.xy * G.screen.zw + off;
    var seen = textureLoad(t_scene, vec2i(in.clip.xy), 0).rgb;
    let q = vec2i(clamp(uv * G.screen.xy, vec2f(0.0), G.screen.xy - 1.0));
    if (textureLoad(t_gdepth, q, 0) <= in.clip.z) { seen = textureSampleLevel(t_scene, s_clamp, uv, 0.0).rgb; }
    let a = sat(k * 1.6);
    return vec4f(seen * a, a);
  }
  let l = light_at_nv(in.P);
  let night = 1.0 - smoothstep(-0.08, 0.1, dot(l.upn, G.sun_dir.xyz));
  let dia = pow(0.5 + 0.5 * cos((z / (S.x * 2.6) - 0.35) * 6.2832), 3.0) * exp(-max(z, 0.0) / (S.z * 0.45)) * smoothstep(1.0, 4.0, z) * (1.0 - 0.8 * thin);
  let cone = exp(-max(z, 0.0) / (S.z * 0.12));
  let flick = 0.75 + 0.5 * n1.r;
  var col = vec3f(0.0);
  var glow = 0.0;
  if (layer == 2u) {
    col = mix(vec3f(0.80, 0.86, 1.0), vec3f(0.72, 0.55, 1.0), smoothstep(0.0, 0.5, s));
    col = mix(col, vec3f(1.0, 0.88, 0.72), sat(dia * 1.3));
    glow = (0.25 + 1.0 * cone + 1.7 * dia) * pow(ndv, 1.3) * (1.0 - smoothstep(0.35, 0.62, s)) * flick;
  } else if (layer == 1u) {
    col = mix(vec3f(0.52, 0.58, 1.0), vec3f(1.0, 0.50, 0.22), smoothstep(0.3, 0.95, s));
    glow = (0.22 + 0.3 * cone + 0.3 * dia) * pow(ndv, mix(1.6, 0.7, thin)) * (1.0 - smoothstep(0.5, 1.0, s)) * (0.5 + n2.g);
  } else {
    let r = length(L.xy) / max(S0.x * (1.0 - 0.6 * s), 0.3);
    col = mix(vec3f(0.80, 0.85, 1.0), vec3f(0.85, 0.55, 0.80), sat(smoothstep(0.0, 0.6, s) * 0.6 + 0.5 * r));
    glow = 0.22 * pow(ndv, 3.0) * pow(sat(1.0 - r * r), 1.5) * (1.0 - smoothstep(0.45, 0.85, s)) * (0.6 + 1.2 * dia + 0.6 * cone) * flick;
  }
  glow *= lit * some * smoothstep(-0.5, 1.0, z) * mix(1.0, 0.4, thin);
  if (glow < 0.0005) { discard; }
  return vec4f(col * glow * G.sun_dir.w * mix(0.15, 0.012, night), 0.0);
}

// The heat haze behind an engine with no plume of its own (heathaze.rs, the
// plume material's layer 4): three quads crossed along the jet and
// six discs across it. uv.x how far
// aft (0 at the nozzle, 1 at the end); col.x the jet's radius at the nozzle
// (m), col.yz where on its cross-section (-1..1). What lies behind wavers as
// the hot, turbulent jet bends the light passing through it, more the harder
// the engines run; the eddies stream aft at the jet's pace.
fn jet_haze(in: VOut) -> vec4f {
  let dry = dry_power();
  let r = max(in.col.x, 0.2);
  let x = in.uv.x;
  let ndv = abs(dot(normalize(in.N), normalize(in.P)));
  var k = (0.35 + 0.65 * dry) * smoothstep(0.0, 0.06, x) * (1.0 - smoothstep(0.35, 1.0, x));
  // (strongest along the jet's axis, gone at the haze's edge; the long quads
  // and the discs each fade out as they turn edge-on)
  k *= 1.0 - smoothstep(0.3, 1.0, length(in.col.yz));
  k *= smoothstep(0.08, 0.45, ndv);
  if (k < 0.01) { discard; }
  let t = G.time.x;
  let L = in.L / r;
  let flow = t * (2.0 + 4.0 * dry);
  // Eddies about the jet's radius across riding on ones three times that,
  // streaming aft and churning as they go: slow and broad enough that the
  // temporal anti-aliasing follows them instead of averaging them away.
  let n1 = nz(vec3f(L.x * 0.06, L.y * 0.06, L.z * 0.03 - flow * 0.03));
  let n2 = nz(vec3f(L.x * 0.18 + 2.3, L.y * 0.18, L.z * 0.09 - flow * 0.09 + t * 0.05));
  let w = (vec2f(n1.g, n1.b) - 0.5) + (vec2f(n2.r, n2.a) - 0.5) * 1.2;
  // In proportion to the jet's size on the screen: some pixels close behind
  // an airliner, nothing from far off.
  let off = w * k * 1.5 * r / max(length(in.P), 10.0) * vec2f(G.screen.y * G.screen.z, 1.0);
  let uv = in.clip.xy * G.screen.zw + off;
  var seen = textureLoad(t_scene, vec2i(in.clip.xy), 0).rgb;
  let q = vec2i(clamp(uv * G.screen.xy, vec2f(0.0), G.screen.xy - 1.0));
  if (textureLoad(t_gdepth, q, 0) <= in.clip.z) { seen = textureSampleLevel(t_scene, s_clamp, uv, 0.0).rgb; }
  let a = sat(k * 1.4);
  return vec4f(seen * a, a);
}

// The exhaust plume (material 17, drawn in the transparent pass): shells and
// discs round each engine's jet that glow by how squarely they are looked
// through, so the whole reads as a volume. in.mat.w: 0 the heat haze, 1 the
// flame's sheath, 2 its core, 3 discs across it (what is seen looking up the
// jet). Dry, the jet only makes the air shimmer; with the afterburners lit
// it is a flame five metres long with shock diamonds standing in it.
fn plume(in: VOut) -> vec4f {
  if (u32(in.mat.w + 0.5) == 4u) { return jet_haze(in); }
  if (kind() == 5u) { return rocket_plume(in); }
  if (kind() == 16u) { return x15_plume(in); }
  let layer = u32(in.mat.w + 0.5);
  let ab = burner();
  let dry = dry_power();
  let L = in.L;
  // (how far aft of the nozzle, in the Hornet's plume's lengths; min reheat
  // burns a shorter flame than max, which reaches the full length)
  let reach = select(1.0, mix(0.55, 1.0, sat((ab - 0.3) / 0.7)), ab > 0.01);
  let z = (L.z - nozzle_at(L).z) / select(plume_scale(), SR71_PLUME.y, kind() == 7u) / reach;
  let V = normalize(in.P);
  let ndv = abs(dot(normalize(in.N), V));
  let t = G.time.x;
  let side = sign(L.x);
  // Turbulence streaming aft with the jet.
  let n1 = nz(vec3f(L.x * 1.7 + side * 3.1, L.y * 1.7, z * 0.30 - t * 9.0));
  let n2 = nz(vec3f(L.x * 5.0 + side, L.y * 5.0, z * 0.9 - t * 21.0));
  if (layer == 0u) {
    // Heat haze: what lies behind the jet shimmers through it.
    let k = (0.10 + 0.55 * dry + 0.6 * ab) * (0.3 + 0.7 * smoothstep(0.0, 0.6, ndv)) * smoothstep(-0.05, 0.8, z) * (1.0 - smoothstep(5.0, 11.5, z));
    if (k < 0.01) { discard; }
    let off = (vec2f(n1.g, n1.b) - 0.5 + (vec2f(n2.r, n2.a) - 0.5) * 0.6) * k * 0.05 / max(length(in.P), 2.0);
    let uv = in.clip.xy * G.screen.zw + off;
    var seen = textureLoad(t_scene, vec2i(in.clip.xy), 0).rgb;
    let q = vec2i(clamp(uv * G.screen.xy, vec2f(0.0), G.screen.xy - 1.0));
    if (textureLoad(t_gdepth, q, 0) <= in.clip.z) { seen = textureSampleLevel(t_scene, s_clamp, uv, 0.0).rgb; }
    let a = sat(k * 1.6);
    return vec4f(seen * a, a);
  }
  let l = light_at_nv(in.P);
  let night = 1.0 - smoothstep(-0.08, 0.1, dot(l.upn, G.sun_dir.xyz));
  // Shock diamonds: bright knots where the pressure waves in the jet cross,
  // closer together and fainter aft; and the cone of flame off the nozzle.
  let zd = z * (1.0 + 0.035 * z);
  let dia = pow(0.5 + 0.5 * cos((zd - 0.62) * 6.2832 / 0.88), 3.0) * exp(-max(z, 0.0) / 2.6) * smoothstep(0.15, 0.5, z);
  let cone = exp(-max(z, 0.0) / 0.45);
  let flick = 0.72 + 0.56 * n1.r;
  var col = vec3f(0.0);
  var glow = 0.0;
  if (layer == 2u) {
    // The core: blue-white off the nozzle, the diamonds yellow-white, orange further back.
    let s = z / 4.5;
    col = mix(vec3f(0.55, 0.70, 1.0), vec3f(1.0, 0.72, 0.36), smoothstep(0.0, 0.6, s));
    col = mix(col, vec3f(1.0, 0.90, 0.70), sat(dia * 1.4));
    glow = ab * (0.10 + 1.1 * cone + 2.3 * dia) * pow(ndv, 1.4) * (1.0 - smoothstep(0.5, 1.0, s)) * flick;
  } else if (layer == 1u) {
    // The sheath: a thin orange going to red, with a violet edge near the nozzle.
    let s = z / 6.9;
    col = mix(vec3f(1.0, 0.46, 0.14), vec3f(0.85, 0.18, 0.04), smoothstep(0.1, 0.9, s));
    col = mix(col, vec3f(0.50, 0.40, 1.0), 0.45 * (1.0 - ndv) * (1.0 - smoothstep(0.0, 0.45, s)));
    glow = ab * (0.20 + 0.25 * cone + 0.40 * dia) * pow(ndv, 2.0) * (1.0 - smoothstep(0.25, 1.0, s)) * (0.5 + 1.0 * n2.g);
    // Dry, at full power: a faint glow off the nozzle, only seen at dusk.
    glow += dry * dry * 0.012 * pow(ndv, 2.0) * (1.0 - smoothstep(0.0, 0.3, s));
  } else {
    // Discs across the jet: its glow seen from behind, down its length.
    let s = z / 5.6;
    let r = plume_r_at(L) / max(0.36 * (1.0 - 0.75 * s), 0.05);
    col = mix(vec3f(0.75, 0.80, 1.0), vec3f(1.0, 0.55, 0.20), sat(smoothstep(0.0, 0.7, s) * 0.6 + 0.6 * r));
    glow = ab * 0.20 * pow(ndv, 3.0) * pow(sat(1.0 - r * r), 1.5) * (1.0 - smoothstep(0.4, 1.0, s)) * (0.6 + 1.2 * dia + 0.6 * cone) * flick;
  }
  glow *= smoothstep(-0.14, 0.06, z);
  if (glow < 0.0005) { discard; }
  // (Turned down at night, when the eye has opened up; it still blooms.)
  return vec4f(col * glow * G.sun_dir.w * mix(0.06, 0.007, night), 0.0);
}

// Lit colour, normal and SSR weight, and whether the fragment lies in an opening.
struct Shaded { c: vec4f, n: vec4f, kill: f32, amb: f32 };

// Pieces with openings cut in them (skin, lining) discard; everything else
// goes through fs_solid, which never does, so early depth testing stays on.
@fragment fn fs(in: VOut) -> GOut {
  let s = surface(in);
  if (s.kill > 0.5) { discard; }
  return GOut(s.c, s.n, s.amb);
}
// depth prepass, writes depth only
@fragment fn fs_pre(in: VOut) -> GOut {
  return GOut(vec4f(0.0), vec4f(0.0), 0.0);
}
@fragment fn fs_solid(in: VOut) -> GOut {
  let s = surface(in);
  return GOut(s.c, s.n, s.amb);
}

// ---------------------------------------------------------------- the cockpit's light

// The cockpit's volume (body frame): 1 inside it. A box round the cessna's
// cabin; kinds 10 and up are not shaped like it.
fn cabin_box(L: vec3f) -> f32 {
  // A380: the flight deck envelope (a380::dims DECK_*, skin380.wgsl), in its
  // specialised shader only (the generic one draws the A380 only until that is
  // built or as another player's: no cabin light then).
  if (KIND == 15u) { return step(abs(L.x), A380_DECK.x) * step(A380_DECK.z - 0.02, L.z) * step(L.z, A380_DECK.w + 0.02) * step(A380_DECK.y - 0.02, L.y); }
  switch kind() {
    case 1u: { return step(abs(L.x), 2.2) * step(-29.0, L.z) * step(L.z, -22.4) * step(1.9, L.y); }
    // The Hornet's cockpit tub, under its canopy.
    case 2u: { return step(abs(L.x), 0.56) * step(-6.2, L.z) * step(L.z, -3.1) * step(0.0, L.y); }
    case 3u: { return step(abs(L.x), F4_TUB.x) * step(F4_TUB.z, L.z) * step(L.z, F4_TUB.w) * step(F4_TUB.y, L.y); }
    case 4u: { return step(abs(L.x), F22_TUB.x) * step(F22_TUB.z, L.z) * step(L.z, F22_TUB.w) * step(F22_TUB.y, L.y); }
    case 6u: { return step(abs(L.x), CONCORDE_TUB.x) * step(CONCORDE_TUB.z, L.z) * step(L.z, CONCORDE_TUB.w) * step(CONCORDE_TUB.y, L.y); }
    case 7u: { return step(abs(L.x), SR71_TUB.x) * step(SR71_TUB.z, L.z) * step(L.z, SR71_TUB.w) * step(SR71_TUB.y, L.y); }
    case 8u: { return step(abs(L.x), 0.59) * step(-0.72, L.z) * step(L.z, 1.53) * step(-0.60, L.y) * step(L.y, 0.62); }
    case 9u: { return step(abs(L.x), G650_TUB.x) * step(G650_TUB.z, L.z) * step(L.z, G650_TUB.w) * step(G650_TUB.y, L.y); }
    case 10u: { return step(abs(L.x), 0.58) * step(-1.11, L.z) * step(L.z, 2.69) * step(-0.5, L.y) * step(L.y, 0.78); }
    case 17u: { return step(abs(L.x), 0.565) * step(-1.04, L.z) * step(L.z, 1.74) * step(-0.44, L.y) * step(L.y, 0.81); }
    // The H145: the pod's inside, from the panel back to the cabin's aft end (h145/exterior.rs POD).
    case 18u: { return step(abs(L.x), 0.84) * step(-3.35, L.z) * step(L.z, 2.45) * step(-1.02, L.y) * step(L.y, 0.80); }
    // The Huey: the crew's and the troops' compartment (uh1/cockpit.rs).
    case 19u: { return step(abs(L.x), 1.17) * step(-3.64, L.z) * step(L.z, 0.84) * step(-1.14, L.y) * step(L.y, 0.71); }
    // C-130: the flight deck envelope (c130::dims DECK_*: floor, forward limit, aft bulkhead).
    case 11u: { return step(abs(L.x), C130_DECK.x) * step(C130_DECK.z, L.z) * step(L.z, C130_DECK.w) * step(C130_DECK.y, L.y); }
    case 12u: { return step(abs(L.x), A350_TUB.x) * step(A350_TUB.z, L.z) * step(L.z, A350_TUB.w) * step(A350_TUB.y, L.y); }
    case 13u: { return step(abs(L.x), A320_TUB.x) * step(A320_TUB.z, L.z) * step(L.z, A320_TUB.w) * step(A320_TUB.y, L.y); }
    // The X-15's: inside the round body under the canopy.
    case 16u: { return step(length(vec2f(L.x, L.y - X15_NOZZLE.y)), X15_TUB.x + 0.05) * step(X15_TUB.z, L.z) * step(L.z, X15_TUB.w) * step(X15_TUB.y, L.y); }
    default: { return step(abs(L.x), 0.58) * step(-1.42, L.z) * step(L.z, 1.5) * step(L.y, 0.62) * step(f32(kind()), 9.5); }
  }
}
// Which surfaces in that volume are the cabin's: not the skin or paint round it
// (nor a downloaded aircraft's own model).
fn cabin_part(id: u32, pt: u32) -> f32 {
  if (id == M_TEX) { return 0.0; }
  // (the A380's, as the 747's: cabin_box)
  if (KIND == 15u) { return select(0.0, 1.0, id != M_LIVERY && pt != P_FUSE); }
  switch kind() {
    case 1u, 11u: { return select(0.0, 1.0, id != M_LIVERY && pt != P_FUSE); }
    case 2u, 3u, 4u, 6u, 7u, 9u, 12u, 13u: { return select(0.0, 1.0, pt != P_HORNET); }
    case 10u, 17u: { return select(0.0, 1.0, id != M_LIVERY && pt != P_FUSE && pt != P_COWL && pt != P_WING); }
    // (The X-15's tub walls lie against its outer skin: only the material tells
    // them apart — the skin is plain satin, the cockpit's satin carries a pattern.)
    case 16u: { return select(1.0, 0.0, id == M_SATIN && pt == 0u); }
    // (The Huey's fittings outside carry P_NACELLE: skinuh1.wgsl.)
    case 19u: { return select(0.0, 1.0, id != M_LIVERY && pt != P_FUSE && pt != P_COWL && pt != P_NACELLE); }
    default: { return select(0.0, 1.0, id != M_LIVERY && pt != P_FUSE && pt != P_COWL); }
  }
}

// Body frame to world (camera-relative) for this piece: its pose (O.pose,
// mesh to body) undone, then its model matrix (mesh to world).
fn body_to_world(b: vec3f) -> vec3f {
  let d = b - vec3f(O.pose[0].w, O.pose[1].w, O.pose[2].w);
  let m = O.pose[0].xyz * d.x + O.pose[1].xyz * d.y + O.pose[2].xyz * d.z;
  return (O.model * vec4f(m, 1.0)).xyz;
}

// A body-frame direction in the world.
fn body_dir_to_world(b: vec3f) -> vec3f {
  let m = O.pose[0].xyz * b.x + O.pose[1].xyz * b.y + O.pose[2].xyz * b.z;
  return normalize((O.model * vec4f(m, 0.0)).xyz);
}

// Sunlight bounced once inside the cabin, a reflective shadow map of sorts:
// every texel of the aircraft's own shadow map is a patch the sun lights,
// at the depth stored there. Patches round P that lie in the cockpit (the
// skin outside it would light it through the walls) each send their share
// back, taken as Lambertian, facing the sun, of a mid-grey cabin. x: the
// irradiance at P as a share of the sun's; y: how much of the sampled cabin
// round P is sunlit (0..1).
fn sun_bounce(P: vec3f, N: vec3f, Lm: vec3f, frag: vec2f) -> vec2f {
  if (G.pshadow.w <= 0.0) { return vec2f(0.0); }
  let Ls = G.sun_dir.xyz;
  // (from the seat, the cockpit's own map: millimetres a texel, and only the cabin in it)
  let pit = G.pit.w > 0.0;
  var M = G.pshadow_vp;
  if (pit) { M = G.pit_vp; }
  let q = M * vec4f(P, 1.0);
  // The light's axes, per unit of its clip space: the map's rows inverted.
  let r0 = vec3f(M[0].x, M[1].x, M[2].x);
  let r1 = vec3f(M[0].y, M[1].y, M[2].y);
  let r2 = vec3f(M[0].z, M[1].z, M[2].z);
  let a0 = r0 / dot(r0, r0);
  let a1 = r1 / dot(r1, r1);
  let a2 = r2 / dot(r2, r2);
  let k = length(r0);
  let big = kind() == 1u || kind() == 11u || kind() == 12u || kind() == 13u || kind() == 6u || kind() == 9u || KIND == 15u;
  let R = select(0.85, 1.5, big);
  let dims = vec2f(textureDimensions(t_shadow).xy);
  let side = dims * select(G.pshadow.z, G.pit.z, pit);
  let corner = select(vec2f(0.0), vec2f(dims.x * (1.0 - G.pit.z), 0.0), pit);
  let rm = mat3x3f(O.model[0].xyz, O.model[1].xyz, O.model[2].xyz);
  let rot = ign(frag + vec2f(G.time.w * 5.588, G.time.w * 3.13)) * 6.2831853;
  const NS = 14;
  var e = 0.0;
  var lit = 0.0;
  var seen = 0.0;
  for (var i = 0; i < NS; i++) {
    let u = (f32(i) + 0.5) / f32(NS);
    let rr = sqrt(u) * R;
    let ang = f32(i) * 2.3999632 + rot;
    let dq = vec2f(cos(ang), sin(ang)) * rr * k;
    let uv = (q.xy + dq) * vec2f(0.5, -0.5) + 0.5;
    if (any(uv <= vec2f(0.002)) || any(uv >= vec2f(0.998))) { continue; }
    let d = textureLoad(t_shadow, vec2i(uv * side + corner), 3, 0);
    if (d >= 0.9999) { continue; }
    let dw = a0 * dq.x + a1 * dq.y + a2 * (d - q.z);
    // Is that patch in the cockpit? (mesh frame back to the body frame)
    let m = Lm + transpose(rm) * dw;
    let b = vec3f(dot(O.pose[0].xyz, m), dot(O.pose[1].xyz, m), dot(O.pose[2].xyz, m)) + vec3f(O.pose[0].w, O.pose[1].w, O.pose[2].w);
    if (cabin_box(b) < 0.5) { continue; }
    seen += 1.0;
    let d2 = dot(dw, dw);
    let dir = dw * inverseSqrt(max(d2, 1e-8));
    let cr = dot(N, dir);
    let ce = -dot(Ls, dir);
    // (Each patch stands for its share of the disc, as the sun sees it.)
    lit += 1.0;
    if (cr <= 0.0 || ce <= 0.0) { continue; }
    e += cr * ce / (d2 + 0.03);
  }
  // albedo 0.4, over pi; the disc's area shared out among the samples
  let area = PI * R * R / f32(NS);
  return vec2f(min(e * 0.4 * area / PI, 0.6), select(0.0, lit / max(seen, 1.0), seen > 0.0) * sat(seen / 4.0));
}

// How far the panel lights are on: the switch on the aircraft being flown
// (O.cabin.x), always on in everyone else's.
fn panel_lit() -> f32 { return select(1.0, O.cabin.x, O.cabin.z > 0.5); }
// The colour of the cockpit's lighting: warm white, the fighters' night-vision
// green or the Phantom's and Blackbird's red, as their legends (case 5u).
fn cabin_tint() -> vec3f {
  if (kind() == 2u || kind() == 4u) { return vec3f(0.62, 1.0, 0.68); }
  if (kind() == 3u || kind() == 7u) { return vec3f(1.0, 0.30, 0.18); }
  return vec3f(1.0, 0.72, 0.48);
}
// A small lamp: irradiance from a point at Lp (world), falling off with the
// square of the distance (softened: the lamp has a size) and gone by `reach`,
// aimed along `aim` (cosine `spread` at its edge).
fn lamp_at(P: vec3f, N: vec3f, Lp: vec3f, reach: f32, aim: vec3f, spread: f32) -> f32 {
  let d = Lp - P;
  let d2 = dot(d, d);
  let dir = d * inverseSqrt(max(d2, 1e-8));
  let x = d2 / (reach * reach);
  let fade = sat(1.0 - x * x);
  let cone = sat((dot(-dir, aim) - spread) / (1.0 - spread));
  // (wrapped a little: its light also bounces off the cabin's sides)
  return sat(dot(N, dir) * 0.8 + 0.2) * fade * cone / (d2 + 0.09);
}
// The cockpit's own lights, as irradiance (the same units as the sky's, before
// the albedo): the dome light overhead (O.dome), the floods with the panel
// lights (O.cabin.x), and the glow of the panel's displays on the pilots.
fn cabin_light(P: vec3f, N: vec3f, ao: f32) -> vec3f {
  let w = G.sun_dir.w;
  let occ = 0.3 + 0.7 * ao;
  var c = vec3f(0.0);
  let at = body_to_world(O.dome.xyz);
  if (O.cabin.y > 0.0) {
    // The dome light: a frosted lens under the roof, warm white all round
    // below it, brightest in the pool under it.
    c += vec3f(1.0, 0.88, 0.72) * O.cabin.y * w * 0.024 * lamp_at(P, N, at, O.dome.w, body_dir_to_world(vec3f(0.0, -1.0, 0.0)), -0.6) * occ;
  }
  if (O.cabin.x > 0.0) {
    // The floods: from overhead behind the pilots, onto the panel.
    let fwd = body_dir_to_world(normalize(vec3f(0.0, -0.5, -1.0)));
    c += cabin_tint() * O.cabin.x * w * 0.0065 * lamp_at(P, N, at, O.dome.w * 1.2, fwd, 0.2) * occ;
    // The displays' and gauges' own light, back onto the pilots, their
    // laps, the yokes and the seats: a cool dim glow from the panel.
    let pg = body_to_world(O.panel.xyz);
    c += vec3f(0.55, 0.65, 0.8) * O.cabin.x * w * 0.0025 * O.panel.w * lamp_at(P, N, pg, O.dome.w, body_dir_to_world(vec3f(0.0, 0.0, 1.0)), -0.2) * occ;
  }
  return c;
}

fn surface(in: VOut) -> Shaded {
  let id = u32(in.mat.x + 0.5);
  let pt = u32(in.mat.y + 0.5);
  // Everything that needs screen derivatives first, while control flow is uniform.
  let dPx = dpdx(in.P);
  let dPy = dpdy(in.P);
  let px = max(length(dPx), length(dPy));
  let duvx = dpdx(in.uv);
  let duvy = dpdy(in.uv);
  let duv = max(length(duvx), length(duvy));
  let dLx = dpdx(in.L);
  let dLy = dpdy(in.L);
  // low preset skips panel lines and rivets, G.quality.x is 1.8 there.
  var rel = vec3f(0.0);
  if (G.quality.x <= 1.5) {
    rel = relief(pt, in.uv, in.L, in.Nl, px);
  }
  // (The A320's finishes, where they are its own: skin320.wgsl; inside on every preset.
  // Only in the shader specialised to the A320: in the generic one this code
  // grew the pixel shader past what the Windows CI's WARP survives (device lost).)
  if (KIND == 13u && (G.quality.x <= 1.5 || pt != P_HORNET)) {
    let r = relief320(id, pt, in.uv, in.L, in.Nl, px);
    if (r.x > -0.5) { rel = r; }
  }
  // The Hornet's paint; its panel lines and rivets, darker than the skin
  // round them, are taken to lie a little below it.
  var paint = vec4f(0.0);
  if (PT.view.x > 0.5 && pt == P_HORNET) {
    if (kind() == 12u && PT.view.x == 1.0) {
      paint = textureSampleGrad(t_paint, s_aniso, in.uv, 0, duvx, duvy);
    } else {
      paint = hornet_paint(in.L, in.Nl, dLx, dLy);
      if (KIND == 4u) { paint = vec4f(inner22(paint.rgb, in.L, in.Nl), paint.a); }
    }
    var h = luma(paint.rgb);
    // (The X-15's black: its grain and its panels' tones are colour, not relief, and on its gloss
    // they would crinkle every reflection; only the seams and the fastener heads, well off it, count,
    // and the markings are flat paint, no prouder than a fastener's head.)
    if (kind() == 16u) { h = 1.5 * clamp(h - clamp(h, 0.017, 0.029), -0.02, 0.045); }
    // (The Phantom's: its white markings are no prouder than the seams are deep.)
    if (kind() == 3u) { h = 0.12 * log2(1.0 + 12.0 * h); }
    // (The B-2's: its white stencils are flat; only its tape and joints stand off the skin.)
    if (KIND == 14u) { h = clamp(h, 0.045, 0.095); }
    // (The Blackbird's: only its seams and fasteners stand off the skin, not its stencils.)
    if (KIND == 7u) { h = clamp(h, 0.012, 0.055); }
    // (The Raptor's: its white refuelling marks are flat too.)
    if (KIND == 4u) { h = min(h, 0.32); }
    rel.x += h * 0.004 * PT.view.y * paint.a * (1.0 - smoothstep(0.003, 0.012, px));
    if (kind() == 16u && G.quality.x <= 1.5) { rel.x += x15_waves(in.L, px) * paint.a; }
    // (The Hornet's skins between their frames: pit18.wgsl.)
    if (kind() == 2u && G.quality.x <= 1.5) { rel.x += waves18(in.L, px) * paint.a; }
    if (kind() == 3u && G.quality.x <= 1.5) { rel.x += waves4(in.L, px) * paint.a; }
    // (The Raptor's, in its specialised shader only.)
    if (KIND == 4u && G.quality.x <= 1.5) { rel.x += waves22(in.L, px) * paint.a; }
    if (KIND == 6u && G.quality.x <= 1.5) { rel.x += waves_concorde(in.L, px) * paint.a; }
    if (KIND == 7u && G.quality.x <= 1.5) { rel.x += waves71(in.L, in.Nl, px) * paint.a; }
  }
  let hx = dpdx(rel.x);
  let hy = dpdy(rel.x);
  let cuts = ((pt == P_FUSE || pt == P_COWL || pt == P_LINING) && kind() != 8u) || (pt == P_COWL && kind() == 8u);
  var wd = 1.0;
  var wl = 1.0;
  if (cuts) { wd = select(window(in.L), inlet_dr400(in.L), kind() == 8u); }
  // The 747's lining is cut back round its windows by the width of the trim (b747::deck::lining_window).
  if (kind() == 1u && pt == P_LINING) {
    // Measured on the skin straight outside (radially from 0.3 m up), less the trim.
    let rr = normalize(vec2f(in.L.x, in.L.y - 0.3));
    wd = window(in.L + vec3f(rr * 0.10, 0.0)) - 0.03;
  }
  if (pt == P_FUSE || pt == P_COWL) { wl = well(in.L); }
  // The well outlines are drawn in plan (z, x); on the steep sides of the
  // belly that stretches distances along the skin, so measure the edge there.
  let wl_s = wl * px / max(length(vec2f(dpdx(wl), dpdy(wl))), 1e-7);
  let td = tear_d(in.L);
  // A downloaded aircraft's own texture (fgmodel.rs), its see-through parts cut out.
  var tex = vec4f(1.0);
  if (id == M_TEX) { tex = tex_at(in.uv, in.mat.w, duvx, duvy); }
  let kill = (cuts && (wd < 0.0 || wl < 0.0)) || id == M_GLASS || id == M_PROPDISC || id == M_PLUME || td > 0.0 || tex.a < 0.5;

  var n0 = in.N;
  if (dot(n0, n0) < 1e-10) { n0 = -in.P; }
  n0 = normalize(n0);
  let r1 = cross(dPy, n0);
  let r2 = cross(n0, dPx);
  let det = dot(dPx, r1);
  var N = n0;
  if (abs(det) > 1e-14) { N = normalize(abs(det) * n0 - sign(det) * (hx * r1 + hy * r2)); }
  let V = normalize(in.P);
  var Ng = n0;
  let back = dot(n0, V) > 0.0;
  if (back) { N = -N; Ng = -n0; }
  let l = light_at(in.P);
  let night = 1.0 - smoothstep(-0.08, 0.1, dot(l.upn, G.sun_dir.xyz));
  let L = in.L;
  let ns = nz(L * 2.1);
  let fine = nz(L * 13.0);

  var albedo = in.col.rgb;
  var rough = 0.5;
  var metal = 0.0;
  var emit = vec3f(0.0);
  var spec_k = 1.0;
  var ssr = 0.0;
  var ao = in.col.a;
  let cav = 1.0 - rel.y * 0.4;

  switch id {
    case 0u, 1u, 15u: {
      if (id == 1u) { albedo = livery(L, px * 1.2, pt); }
      rough = select(0.13 + 0.08 * ns.g, 0.5 + 0.15 * ns.g, id == 15u);
      // (The X-15's butt straps at its skin joints, painted with the skin: the cockpit's satin carries P_PIT.)
      if (kind() == 16u && id == 15u && pt == 0u) { rough = x15_rough(L, in.Nl, in.wear, px) + 0.04; }
      // (The C-130's paint: flat military finishes, or a civil gloss; sheen_c130.)
      if (id == 1u && kind() == 11u) { rough = sheen_c130(L, pt, px * 1.2) + 0.08 * ns.g; }
      if (id == 1u && bare_c172()) {
        // Bare aluminium, as `case 2u`; the black registration stays paint.
        metal = smoothstep(0.08, 0.3, luma(albedo));
        rough = mix(rough, 0.22 + 0.18 * fine.g, metal);
        albedo *= mix(1.0, 0.9 + 0.12 * ns.r, metal);
      }
      if (pt == P_HORNET && paint.a > 0.5) {
        // The Hornet's matte tactical greys, as painted; fluid stains (darker and browner) are a little glossier.
        albedo = paint.rgb * 0.85;
        // (The G650 in an airline's scheme: painted over its plain skin.)
        if (kind() == 9u && livery_style() > 0u) { albedo = livery_g650(L, albedo, px * 1.2); }
        // (The A350's black mask round its flight deck's windows.)
        if (kind() == 12u) { albedo = mix(albedo, vec3f(0.016, 0.017, 0.019), mask350(L, max(px, 0.002))); }
        // (Only the Hornet's: on a camouflage the tans and greens are not stains.)
        rough = 0.48 + 0.14 * ns.g - select(0.0, 0.12, kind() == 2u) * smoothstep(0.02, 0.10, paint.r - paint.b);
        // (The Hornet's own: its walkways, radome, chalked and rubbed panels; pit18.wgsl.)
        // (These, and the two fighters' nozzles below, in their specialised shaders only.)
        if (KIND == 2u) { rough = rough18(L, in.Nl, paint.rgb, ns.g, px); }
        // (The Phantom's satin camouflage and the bare titanium round and behind its jet pipes; pit18.wgsl.)
        if (KIND == 3u) {
          let bare = metal4(L);
          rough = rough4(L, in.Nl, ns.g, bare);
          metal = 0.85 * bare;
          albedo *= 1.0 + 0.25 * bare;
        }
        // (The X-15's semi-gloss black, unevenly heat-dulled: x15_rough.)
        if (kind() == 16u) { rough = x15_rough(L, in.Nl, in.wear, px); }
        // (A dark paint's panels: the lighter, baked ones flatter, the darker, fresher ones with more of a sheen.)
        rough += PT.view.z * (sat(luma(paint.rgb) * 25.0) - 0.5);
        // (Concorde's is an airliner's gloss white, kept clean.)
        if (kind() == 6u || kind() == 12u || kind() == 13u) { rough = 0.16 + 0.08 * ns.g; }
        // (The G650's: a business jet's deep gloss, polished.)
        if (kind() == 9u) { rough = 0.12 + 0.06 * ns.g; }
        // (The B-2's satin coating, its sheen differing panel to panel: the
        // lighter sealant tape and sanded patches flatter, fresh coating glossier; b2_paint.py.)
        if (kind() == 14u) { rough = 0.42 + 0.10 * ns.g + clamp((luma(paint.rgb) - 0.074) * 9.0, -0.14, 0.22); }
      }
      // Each skin panel's paint aged a little differently.
      albedo *= 0.985 + 0.03 * fine.a * select(0.4, 1.0, id == 1u);
      if (id == 1u || pt == P_FUSE) {
        if (G.quality.x <= 1.5) {
          let w = weather(L, in.Nl, albedo);
          albedo = w.rgb;
          rough += w.a;
        }
        // Chipped paint where things get knocked: leading edges, around fasteners.
        // (There is no metal under the Robin's paint to show.)
        let chip = smoothstep(0.80, 0.83, nz(L * 7.0).b + in.wear * 0.07) * sat(in.wear * 1.5) * select(1.0, 0.0, kind() == 8u)
          * select(1.0, 1.0 - smoothstep(0.003, 0.010, px), KIND == 11u); // (the C-130's: gone before one is smaller than a pixel)
        albedo = mix(albedo, vec3f(0.55, 0.56, 0.58), chip);
        metal = max(metal, chip);
        rough = mix(rough, 0.35, chip);
        // Bugs on the leading edges.
        let bugs = smoothstep(0.86, 0.9, nz(L * 9.0).a) * smoothstep(0.75, 0.97, in.wear) * sat(-in.Nl.z * 2.0) * (1.0 - smoothstep(0.002, 0.008, px));
        albedo = mix(albedo, vec3f(0.12, 0.09, 0.03), bugs * select(0.7, 0.3, KIND == 0u));
        ssr = 1.0;
      }
      if (pt == P_PIT) {
        // The Hornet's cockpit grey: satin, worn where boots and elbows go,
        // grimier low down, scuffed through to lighter primer here and there.
        rough = 0.55 + 0.12 * fine.g;
        albedo *= 0.9 + 0.2 * nz(L * 3.1).r;
        albedo *= mix(0.7, 1.0, sat((L.y - FLOOR18) / 0.35));
        let sc = smoothstep(0.80, 0.9, nz(vec3f(L.x * 34.0, L.y * 34.0, L.z * 5.0)).r) * smoothstep(0.45, 0.7, nz(L * 4.3).b);
        albedo = mix(albedo, albedo * 1.8 + vec3f(0.03), sc * 0.6);
        rough = mix(rough, 0.4, sc);
        albedo = mix(albedo, albedo * 0.6, smoothstep(0.62, 0.85, nz(L * 9.0).g) * 0.4);
      }
      if (kind() == 10u && pt == P_WING) {
        let wk = walkway_bonanza(L, px);
        rough = mix(rough, 0.85, wk);
        spec_k = mix(spec_k, 0.5, wk);
      }
      if (KIND == 17u && id == 1u) {
        // (in its specialised shader only, see window_pa28)
        // The Archer's metallic paint (pa28::LIVERIES): flake under a clear coat.
        let mk = pa28_metallic();
        metal = 0.55 * mk;
        rough = mix(rough, 0.24 + 0.10 * fine.g, mk);
        albedo *= mix(1.0, 0.92 + 0.16 * fine.r, mk);
        if (pt == P_WING) {
          let wk = walkway_pa28(L, px);
          rough = mix(rough, 0.85, wk);
          spec_k = mix(spec_k, 0.5, wk);
          metal *= 1.0 - wk;
        }
      }
      if (kind() == 8u && pt == P_WING) {
        let wk = walkway_dr400(L, px);
        rough = mix(rough, 0.85, wk);
        spec_k = mix(spec_k, 0.5, wk);
      }
      if (pt == P_NONSLIP) {
        rough = 0.92;
        spec_k = 0.4;
        albedo *= 0.8 + 0.4 * nz(L * 60.0).r;
        albedo = mix(albedo, vec3f(0.06, 0.055, 0.05), smoothstep(0.5, 0.8, nz(L * 7.0).g) * 0.5);
      }
      if (pt == P_STRIPE) {
        // Yellow and black: diagonal on a face, rings along a tube or strap.
        let w = in.mat.w;
        let t = select(in.uv.x + in.uv.y, in.uv.y, w < 0.0) / max(abs(w), 1e-4);
        let blk = smoothstep(0.47, 0.53, abs(fract(t) - 0.5) * 2.0 + 0.0);
        albedo = mix(albedo, vec3f(0.012), blk) * (0.85 + 0.25 * fine.r);
        rough = 0.35 + 0.15 * fine.g;
      }
      if (kind() == 1u && (id == 1u || pt == P_SPINNER)) {
        let fn_ = skin747(Fin(albedo, rough, metal), pt, L, in.Nl, in.uv, in.wear, px, wd);
        albedo = fn_.c;
        rough = fn_.rough;
        metal = fn_.metal;
        // At night the cabin shows through its windows (not the wreck's):
        // warm, each a little different, a few dimmer and some shades down.
        if (id == 1u && night > 0.001 && O.glow.x < 0.001) {
          let sd = cabin_win_sd747(L);
          if (sd < 0.01) {
            let d = L.z + 31.6;
            let upper = step(2.5, L.y);
            let iw = floor((d - select(2.4, 9.6, upper > 0.5)) / 0.508);
            let h = hash2(vec2f(iw + sign(L.x) * 131.0, upper * 17.0 + 3.0));
            let h2 = hash2(vec2f(iw * 0.37 + sign(L.x) * 7.0, upper * 5.0 + 11.0));
            // Shades down on about one in seven; a block of rows dimmed now and then.
            let blind = step(0.86, h);
            let zone = 0.55 + 0.45 * step(0.25, hash1(floor(d / 7.5) + sign(L.x) * 3.0));
            let tint = mix(vec3f(1.0, 0.80, 0.56), vec3f(1.0, 0.90, 0.78), h2);
            // Brightest in the middle of the pane, the reveal round it darker;
            // dimmer looked at slantwise (the far wall seen instead of the lamps).
            let inner = smoothstep(0.012, -0.05, sd);
            let ndv = abs(dot(normalize(in.N), V));
            let k = inner * (0.35 + 0.65 * ndv) * zone * mix(1.0, 0.12, blind) * (0.75 + 0.5 * h2);
            emit += tint * k * night * G.sun_dir.w * 0.006;
            albedo *= 1.0 - 0.6 * inner * night;
          }
        }
      }
      // The A380's finish: panel shades, door markings, bare leading edges, walkways
      // (skin_a380, skin380.wgsl), in its specialised shader only (a test of
      // KIND alone, which every compiler drops from the others).
      if (KIND == 15u) {
        if (id == 1u) {
          let fa = skin_a380(Fin(albedo, rough, metal), pt, L, in.Nl, in.uv, in.wear, px);
          albedo = fa.c;
          rough = fa.rough;
          metal = fa.metal;
        }
      }
      // Window sealant and the edges of the gear wells.
      if (pt == P_FUSE || pt == P_COWL) {
        // (The Archer's windows show only a thin line of sealant round them.)
        let gw = select(select(0.016, 0.0045, KIND == 17u), 0.010, KIND == 10u);
        let gk = smoothstep(gw + px, gw - px, wd) * step(-0.001, wd) * select(1.0, 0.0, kind() == 8u);
        var we = smoothstep(0.004 + px, 0.004 - px, wl_s) * step(-0.001, wl);
        // (The Cessna's wells are only measured below -0.40 m and its inlets ahead of -3.0 m:
        // across those lines the distance jumps, which drew them on the skin, dashed.)
        if (KIND == 0u) { we *= step(L.y + 2.0 * px, -0.40) * step(2.0 * px - 3.0, L.z); }
        albedo = mix(albedo, vec3f(0.012), max(gk, we * 0.6));
        rough = mix(rough, 0.6, gk);
        ssr *= 1.0 - gk;
      }
      albedo *= cav;
      // Rivet heads catch a little grime round their edges.
      albedo *= 1.0 - rel.z * (1.0 - rel.z) * 0.35 - rel.z * 0.03;
    }
    case 2u: { // bare aluminium
      metal = 1.0;
      rough = 0.22 + 0.18 * fine.g;
      albedo *= 0.9 + 0.12 * ns.r;
      ssr = 0.6;
    }
    case 3u: { // steel: 0 machined, 1 chrome, 2 cast iron / heat-tinted
      metal = 1.0;
      rough = select(select(0.25, 0.05, in.mat.w > 0.5 && in.mat.w < 1.5), 0.45, in.mat.w > 1.5);
      if (in.mat.w > 1.5) {
        albedo = mix(albedo, vec3f(0.30, 0.16, 0.07), smoothstep(0.4, 0.7, fine.r) * 0.6);
        metal = 0.8;
        // (The Phantom's nozzles' hinge rings: bright, evenly heat-stained.)
        if (kind() == 3u) { albedo = vec3f(0.42, 0.40, 0.375) * (0.75 + 0.35 * fine.r); rough = 0.34; }
      }
      ssr = 0.5;
    }
    case 4u: { // rubber: dusty, the tread worn lighter
      rough = 0.85;
      albedo = mix(albedo, vec3f(0.07, 0.065, 0.058), sat(rel.y * 0.0 + smoothstep(0.3, 0.8, ns.g) * 0.4 + select(0.0, 0.45, pt == P_TREAD && rel.y < 0.3)));
      spec_k = 0.4;
      if (kind() == 1u) {
        // An airliner's tyres: near-black, greyed by brake dust and rubber
        // scrubbed off on landing; the sidewalls a touch glossier.
        let tread = select(0.0, 1.0, pt == P_TREAD && abs(in.Nl.x) < 0.5);
        albedo = mix(vec3f(0.022, 0.022, 0.023), vec3f(0.05, 0.049, 0.048), sat(smoothstep(0.3, 0.8, ns.g) * 0.5 + tread * 0.5));
        rough = mix(0.62, 0.85, tread);
      }
    }
    case 5u: {
      rough = 0.5 + 0.2 * fine.b;
      spec_k = 0.6;
      albedo *= cav;
      if (pt == P_LEGEND) {
        // Printed legends, button faces, scales (deck747.wgsl): white paint
        // lit from behind at night; annunciators that are on glow by day too.
        let code = u32(floor(in.mat.w));
        var lg = legend(code % 16u, code / 16u, in.uv, max(in.wear, 0.05), max(duv, 0.002), fract(in.mat.w) * 100.0);
        // (The Airbuses' pushbutton legends take styles 11-15 for their own: deck350.wgsl `legend350`.)
        if ((kind() == 12u || kind() == 13u) && code % 16u >= 11u) { lg = legend350(code % 16u, code / 16u, in.uv, max(in.wear, 0.05), max(duv, 0.002)); }
        albedo = mix(albedo, lg.col, lg.a);
        rough = mix(rough, 0.35, lg.a);
        emit = (lg.glow * mix(0.0, 0.004, night) * panel_lit() + lg.lit * mix(0.05, 0.012, night)) * G.sun_dir.w;
        // (The Hornet's panels are edge-lit in NVG green.)
        if (kind() == 2u) { emit *= vec3f(0.55, 1.0, 0.62); }
        // (The Phantom's in red.)
        if (kind() == 3u) { emit *= vec3f(1.0, 0.22, 0.12); }
        // (The Raptor's in NVG green, as the Hornet's.)
        if (kind() == 4u) { emit *= vec3f(0.55, 1.0, 0.62); }
        // (The Blackbird's in red, as the Phantom's.)
        if (kind() == 7u) { emit *= vec3f(1.0, 0.22, 0.12); }
      }
      if (pt == 0u && kind() == 1u && in.wear > 0.0) {
        // The 747's knobs, grips and handles (b747/deck.rs `worn`): polished
        // smooth and greyed by hands where they are held.
        let w = in.wear * smoothstep(0.3, 0.75, nz(L * 140.0).r);
        rough = mix(rough, 0.2, w);
        albedo = mix(albedo, albedo * vec3f(0.82, 0.80, 0.76) + vec3f(0.004), w * 0.55);
      }
      if (pt == P_LINING && kind() == 1u) {
        // The flight deck's lining: matte, stippled plastic.
        rough = 0.8 + 0.08 * fine.b;
        spec_k = 0.45;
      }
      if (pt == P_PANEL && kind() == 1u) {
        // Boeing's grey-brown: a fine texture, scuffs and grime where hands go.
        rough = 0.55 + 0.15 * fine.g;
        albedo *= 0.92 + 0.12 * nz(L * 37.0).r;
        albedo = mix(albedo, albedo * 0.7, smoothstep(0.62, 0.85, nz(L * 6.0).g) * 0.5);
      }
      if (pt == P_PANEL && fighter()) {
        // Black lacquered panels: satin, dusty where they face up, rubbed shiny here and there.
        rough = 0.45 + 0.12 * fine.g - 0.12 * smoothstep(0.75, 0.92, nz(L * 23.0).r);
        albedo *= 0.94 + 0.12 * nz(L * 41.0).r;
        albedo = mix(albedo, vec3f(0.055, 0.054, 0.052), smoothstep(0.55, 0.85, nz(L * 13.0).g) * sat(in.Nl.y * 2.0) * 0.18);
      }
      if (pt == P_PLACARD) {
        let t = fract(in.uv * vec2f(220.0, 340.0));
        let txt = step(0.3, t.y) * step(t.y, 0.72) * step(0.45, nz(vec3f(in.uv * 300.0, 0.5)).r);
        albedo = mix(albedo, vec3f(0.02), txt * 0.8 * (1.0 - smoothstep(0.0003, 0.001, px)));
      }
    }
    case 6u: { // fabric: rough with a soft sheen at grazing angles
      rough = 0.95;
      spec_k = 0.15;
      albedo *= cav * (0.9 + 0.2 * fine.r);
      if (pt == P_MESH) {
        // Olive mesh: the holes dark, the weave faded by the sun unevenly.
        albedo *= (1.0 - rel.y * 0.55) * (0.85 + 0.3 * nz(L * 3.7).g);
        albedo = mix(albedo, albedo * vec3f(1.15, 1.1, 1.25), smoothstep(0.5, 0.8, nz(L * 1.3).r) * 0.5);
      }
      if (pt == P_WEBBING) {
        albedo *= (1.0 - rel.y * 0.4) * (0.9 + 0.2 * nz(L * 9.0).r);
        spec_k = 0.3;
      }
      if (pt == P_FLEECE) {
        // Sheepskin: tufts of wool, lighter at their tips.
        let tuft = nz(L * 70.0);
        albedo *= 0.65 + 0.6 * tuft.r * tuft.g + 0.25 * nz(L * 9.0).b;
        ao *= 0.75 + 0.25 * tuft.g;
      }
      let ndv = max(dot(N, -V), 0.0);
      albedo *= 1.0 + 0.35 * pow(1.0 - ndv, 3.0);
    }
    case 8u: { // light lens
      rough = 0.08;
      let ch = u32(in.mat.w + 0.5);
      let P4 = O.params[4];
      let P5 = O.params[5];
      var on = 0.0;
      var k = 0.0;
      switch ch {
        case 0u, 1u, 2u: { on = step(999.0, P5.x); k = mix(0.08, 0.9, night); }
        case 3u: { on = P5.y; k = mix(3.0, 3.5, night); }
        case 4u: { on = P5.z; k = mix(0.5, 1.2, night); }
        case 5u: { on = P5.w; k = mix(0.3, 2.0, night); }
        case 6u: { on = step(0.999, P4.z) * select(1.0, G.cockpit[2].z, kind() == 0u || kind() == 9u); k = mix(0.05, 0.01, night); }
        case 7u: { on = step(P4.z, 0.001) * select(1.0, G.cockpit[2].z, kind() == 0u || kind() == 9u); k = mix(0.05, 0.01, night); }
        // The Bonanza's red gear-in-transit light (bonanza/cabin.rs LAMP_GEAR_TRANSIT).
        case 20u: { on = step(0.001, P4.z) * step(P4.z, 0.999) * G.cockpit[2].z; k = mix(0.05, 0.01, night); }
        // Formation light strips: pale panels by day, a soft green glow with the navigation lights at night.
        case 9u: { on = step(999.0, P5.x); k = 0.012 * night; }
        // The cockpit's dome light (airframe::lamp::DOME), with its switch.
        case 21u: { on = O.cabin.y; k = mix(0.03, 0.05, night); }
        default: { on = 1.0; k = 0.004; }
      }
      emit = in.col.rgb * on * k * G.sun_dir.w;
      // Not a flat glowing block: the bulb sits behind a moulded lens, so
      // the light is hottest (and burns towards white) where the glass faces
      // the eye, falls off towards its edges, and the lens's prisms break
      // it into fine bright and dark ribs.
      if (ch <= 5u) {
        let fv = abs(dot(normalize(in.N), V));
        let ribs = 0.6 + 0.8 * nz(L * 140.0).r * (0.5 + 0.5 * sin(dot(L, vec3f(310.0, 0.0, 190.0))));
        let core = pow(fv, 6.0);
        emit *= (0.12 + 0.88 * pow(fv, 2.0)) * ribs;
        emit = mix(emit, vec3f(luma(emit)) * 1.2, core * 0.6);
      }
      // (A landing light's lens is dark seen from behind, from the cabin.)
      if (ch == 5u) { emit *= (0.6 + 0.4 * smoothstep(1.0, 0.0, length(in.uv))) * select(1.0, 0.0, back); }
      albedo = in.col.rgb * 0.15;
      if (ch == 9u) { albedo = vec3f(0.40, 0.43, 0.27); rough = 0.4; }
      // (The Hornet's: yellowed cream plastic by day.)
      if (ch == 9u && kind() == 2u) { albedo = vec3f(0.36, 0.345, 0.245) * (0.92 + 0.12 * fine.r); rough = 0.5; }
      // (The dome light's lens is frosted white plastic, off or on.)
      if (ch == 21u) { albedo = in.col.rgb * 0.75; rough = 0.45; }
      ssr = select(0.5, 0.0, ch == 21u);
    }
    case 9u: { // instrument face under glass
      if (INSTR != 0u) {
        let g = gauge(u32(in.mat.w + 0.5), in.uv, max(duv * 1.2, 0.004));
        albedo = g.rgb;
        rough = 0.04;
        spec_k = 0.5;
        emit = g.rgb * g.a * G.sun_dir.w * 0.0045 * night * panel_lit();
      }
    }
    case 10u: { // matte black: scuffed
      rough = 0.65 + 0.2 * fine.g;
      albedo *= 0.8 + 0.5 * smoothstep(0.6, 0.9, fine.a);
      spec_k = 0.5;
      if (kind() == 5u && O.glow.z > 0.01 && O.glow.x < 0.001) {
        // The rocket's heat shield coming back through the air: the tiles
        // glow, most where they face it, dull red going to orange-white.
        let hot = O.glow.z * (0.35 + 0.65 * sat(-in.Nl.y)) * (0.8 + 0.4 * fine.g);
        emit = mix(vec3f(1.0, 0.14, 0.02), vec3f(1.0, 0.62, 0.30), sat(hot * hot)) * hot * hot * G.sun_dir.w * mix(0.06, 0.012, night);
      }
    }
    case 11u: { // exhaust: heat-tinted, sooted at the outlet
      metal = 0.75;
      if (fighter() || kind() == 6u) {
        // A fighter's nozzles (and Concorde's reheated ones). in.mat.w: 0 the petals outside, 1 inside the
        // nozzle, 2 the flame holder at the bottom of it.
        let part = u32(in.mat.w + 0.5);
        let nzl = nozzle_at(L);
        let nl = select(nozzle_len(), vec2f(1.4, 1.2), kind() == 6u);
        let s = sat((L.z - nzl.z + nl.x) / nl.x);  // 0 at the shroud .. 1 at the lip
        if (part == 0u) {
          // Titanium petals: straw and blue heat tints toward the lip, soot streaked along them.
          rough = 0.38 + 0.2 * fine.g;
          metal = 0.9;
          let streak = nz(vec3f(atan2(L.y - nzl.y, abs(L.x) - nzl.x) * 2.4, 0.3, L.z * 0.6)).r;
          albedo = mix(vec3f(0.36, 0.34, 0.32), vec3f(0.30, 0.23, 0.16), smoothstep(0.05, 0.55, s));
          albedo = mix(albedo, vec3f(0.17, 0.165, 0.20), smoothstep(0.5, 0.9, s) * 0.7);
          albedo *= (0.55 + 0.6 * streak) * (0.8 + 0.3 * fine.r);
          albedo = mix(albedo, vec3f(0.03), smoothstep(0.93, 1.0, s) * 0.7);
          if (kind() == 4u) {
            // The Raptor's flat nozzle flaps: dark coated metal, heat-tinted toward their sawtooth edges, streaked fore and aft.
            let st = nz(vec3f(L.x * 3.0, 0.3, L.z * 0.5)).r;
            albedo = mix(vec3f(0.115, 0.118, 0.125), vec3f(0.17, 0.14, 0.11), smoothstep(0.3, 0.9, s)) * (0.7 + 0.5 * st) * (0.85 + 0.3 * fine.r);
            rough = 0.45 + 0.2 * fine.g;
            metal = 0.8;
          }
          if (KIND == 2u) {
            // (The Hornet's twelve flaps and their seals: pit18.wgsl.)
            let nf = nozzle18(L, vec2f(abs(L.x) - nzl.x, L.y - nzl.y), s, fine.r);
            albedo = nf.rgb;
            rough = nf.a;
          }
          if (KIND == 3u) {
            let nf = nozzle4(L, vec2f(abs(L.x) - nzl.x, L.y - nzl.y), s, fine.r);
            albedo = nf.rgb;
            rough = nf.a;
          }
        } else {
          // Sooted black inside; glowing when the burners are lit, and a dull
          // red from the turbine at full dry power, deep in.
          rough = 0.85;
          metal = 0.2;
          albedo = vec3f(0.035, 0.032, 0.03) * (0.6 + 0.8 * fine.g);
          let deep = sat((nzl.z - L.z) / nl.y);
          if (KIND == 2u) { albedo = inside18(vec2f(abs(L.x) - nzl.x, L.y - nzl.y), L.z, deep, fine.g); }
          if (KIND == 3u) { albedo = inside4(vec2f(abs(L.x) - nzl.x, L.y - nzl.y), L.z, deep, fine.g); }
          let fl = 0.8 + 0.4 * nz(vec3f(L.xy * 4.0, G.time.x * 7.0)).r;
          let dry = dry_power();
          var heat = burner() * fl * mix(0.35, 1.3, deep) + dry * dry * 0.03 * deep;
          if (part == 2u) { heat = burner() * fl * 2.4 + dry * dry * 0.07; }
          emit = mix(vec3f(1.0, 0.30, 0.06), vec3f(1.0, 0.72, 0.38), sat(heat * 0.6)) * heat * G.sun_dir.w * mix(0.08, 0.014, night);
          ao = max(ao, 0.3);
        }
        break;
      }
      if (kind() == 5u) {
        // A rocket engine's bell (in.mat.w: 0 outside, 1 inside, 2 the injector
        // at its throat): dark, heat-stained metal; inside it the flame when
        // its stage is burning.
        let part = u32(in.mat.w + 0.5);
        rough = 0.5 + 0.2 * fine.g;
        albedo = mix(vec3f(0.20, 0.17, 0.14), vec3f(0.09, 0.09, 0.10), sat(fine.r * 0.7 + 0.15)) * (0.7 + 0.5 * ns.g);
        if (part > 0u) {
          albedo = vec3f(0.04, 0.036, 0.034) * (0.6 + 0.8 * fine.g);
          rough = 0.85;
          metal = 0.2;
          let heat = rocket_lit(L) * rocket_bell(L) * (0.8 + 0.4 * nz(vec3f(L.xy * 2.0, G.time.x * 7.0)).r) * select(1.0, 2.2, part == 2u);
          emit = mix(vec3f(0.55, 0.50, 1.0), vec3f(0.90, 0.92, 1.0), sat(heat * 0.5)) * heat * G.sun_dir.w * mix(0.08, 0.014, night);
          ao = max(ao, 0.3);
        }
        break;
      }
      if (kind() == 16u) {
        // The XLR99's bell: brazed tubes, heat-stained bronze going blue and
        // sooted toward the lip; inside (in.mat.w 1) black, and lit by the
        // flame while the chamber burns.
        let part = u32(in.mat.w + 0.5);
        let a = atan2(L.y - X15_NOZZLE.y, L.x);
        let tubes = 0.85 + 0.15 * cos(a * 180.0);
        let s = sat((L.z - X15_NOZZLE.z + 0.45) / 0.45);
        rough = 0.45 + 0.2 * fine.g;
        albedo = mix(vec3f(0.30, 0.24, 0.18), vec3f(0.16, 0.15, 0.19), smoothstep(0.2, 0.9, s)) * tubes * (0.7 + 0.4 * ns.g);
        albedo = mix(albedo, vec3f(0.03), smoothstep(0.9, 1.0, s) * 0.6);
        if (part > 0u) {
          albedo = vec3f(0.04, 0.036, 0.034) * (0.6 + 0.8 * fine.g) * tubes;
          rough = 0.85;
          metal = 0.2;
          let deep = sat((X15_NOZZLE.z - L.z) / 0.9);
          let heat = burner() * (0.8 + 0.4 * nz(vec3f(L.xy * 2.0, G.time.x * 7.0)).r) * mix(0.4, 1.6, deep);
          emit = mix(vec3f(0.60, 0.55, 1.0), vec3f(0.95, 0.85, 1.0), sat(heat * 0.5)) * heat * G.sun_dir.w * mix(0.08, 0.014, night);
          ao = max(ao, 0.3);
        }
        break;
      }
      if (kind() == 11u) {
        // C-130: a T56's tailpipe, heat-tinted stainless steel streaked with soot.
        rough = 0.45;
        albedo = mix(vec3f(0.34, 0.31, 0.28), vec3f(0.09, 0.085, 0.08), sat(fine.r * 0.6 + 0.25)) * (0.75 + 0.4 * ns.g);
        albedo = mix(albedo, vec3f(0.30, 0.18, 0.10), smoothstep(0.55, 0.8, ns.b) * 0.4);
        break;
      }
      if (kind() == 1u) {
        // A turbofan's nozzle and plug: heat-blued steel, darker toward the outlet.
        rough = 0.4;
        albedo = mix(vec3f(0.36, 0.33, 0.30), vec3f(0.10, 0.09, 0.10), sat(fine.r * 0.6 + 0.2)) * (0.75 + 0.4 * ns.g);
        albedo = mix(albedo, vec3f(0.30, 0.17, 0.09), smoothstep(0.55, 0.8, ns.b) * 0.5);
        break;
      }
      rough = 0.45;
      let t = sat((L.y + 0.45) / -0.3);
      albedo = mix(vec3f(0.42, 0.33, 0.20), vec3f(0.18, 0.16, 0.20), t) * (0.6 + 0.6 * fine.r);
      albedo = mix(albedo, vec3f(0.35, 0.18, 0.08), smoothstep(0.55, 0.8, ns.b) * 0.6);
      albedo = mix(albedo, vec3f(0.02), smoothstep(-2.2, -2.11, L.z));
    }
    case 12u: { // screw head: a cross recess, paint worn off the rim
      let q = in.uv;
      let cr = min(max(abs(q.x) - 0.15, abs(q.y) - 0.62), max(abs(q.y) - 0.15, abs(q.x) - 0.62));
      let slot = 1.0 - smoothstep(-0.05, 0.05, cr);
      let kind = in.mat.w;
      metal = select(1.0, select(0.0, 0.4, kind > 1.5), kind > 0.5);
      rough = select(0.3, select(0.18, 0.5, kind > 1.5), kind > 0.5);
      if (kind > 0.5 && kind < 1.5) {
        let worn = smoothstep(0.6, 0.85, length(q)) * smoothstep(0.4, 0.7, fine.g) + slot * 0.6;
        albedo = mix(albedo, vec3f(0.5, 0.5, 0.52), sat(worn));
        metal = sat(worn);
      }
      albedo *= 1.0 - slot * 0.9;
      ao *= 1.0 - slot * 0.7;
    }
    case 13u: { // propeller: grey face, black back, painted tips, eroded edge
      let r = in.uv.x;
      let front = in.uv.y > 0.0;
      albedo = select(vec3f(0.018), vec3f(0.30, 0.30, 0.31), front);
      rough = select(0.75, 0.4, front);
      let tip = smoothstep(0.864, 0.866, r);
      let band = smoothstep(0.865, 0.867, r) * smoothstep(0.885, 0.883, r);
      albedo = mix(albedo, vec3f(0.78, 0.78, 0.74), tip);
      albedo = mix(albedo, vec3f(0.5, 0.03, 0.02), band);
      let ero = smoothstep(0.5, 0.95, in.wear) * smoothstep(0.35, 0.9, r) * smoothstep(0.4, 0.7, fine.r);
      albedo = mix(albedo, vec3f(0.6, 0.6, 0.62), ero);
      metal = ero;
    }
    case 14u: { // backlit display under glass
      // The A380's eight display units, OITs, ISIS, FCU windows and lit legends
      // (deck380.wgsl): drawn by its own specialised shader, which keeps its
      // screens (render.rs `OWN_DISPLAYS`), never by this generic one, which
      // shows them dark (another player's A380, or one whose shader is not built
      // yet). In the generic shader that draws every other cockpit's displays,
      // a page set of its own grew it past what the Windows CI's WARP survives
      // (device lost; see the B-2's below and relief320 for the A320's).
      if (KIND == 15u || kind() == 15u) {
        if (KIND == 15u) { emit = display380(u32(in.mat.w + 0.5), in.uv, duv) * G.sun_dir.w * mix(0.07, 0.01, night); }
        albedo = vec3f(0.010, 0.011, 0.013);
        rough = 0.1;
        ssr = 0.3;
        break;
      }
      // The H145's Helionix displays (deck145.wgsl) the same way.
      if (KIND == 18u || kind() == 18u) {
        if (KIND == 18u) { emit = display145(u32(in.mat.w + 0.5), in.uv, duv) * G.sun_dir.w * mix(0.07, 0.01, night); }
        albedo = vec3f(0.010, 0.011, 0.013);
        rough = 0.1;
        ssr = 0.3;
        break;
      }
      // The Huey's instruments, lights and lettering (deckuh1.wgsl) the same way.
      if (KIND == 19u || kind() == 19u) {
        albedo = vec3f(0.014);
        rough = 0.5;
        if (KIND == 19u) {
          let f = display_uh1(u32(in.mat.w + 0.5), in.uv, duv, night, panel_lit());
          albedo = f.c;
          emit = f.e * G.sun_dir.w;
          rough = f.rough;
        }
        break;
      }
      if (INSTR == 0u) { break; }
      albedo = vec3f(0.01);
      rough = 0.05;
      var did = u32(in.mat.w + 0.5);
      var duv_uv = in.uv;
      // The B-2's screens (aircraft/b2/pit.rs `screens`) show pages the shader
      // already has: its colour displays (48-55) the 747's primary flight
      // display, map and engine pages, its standby (58) the 747's primary
      // flight display squeezed to 4 : 3, its keypads' scratchpads (56, 57) the
      // Raptor's. Sent through those aircraft's calls below, not called again:
      // a second copy of the pages grew this generic shader past what the
      // Windows CI's WARP survives (device lost; see relief320 for the A320's).
      var dark = 1.0;
      if (KIND == 99u && kind() == 14u && did >= 48u && did < 60u) {
        dark = step(0.5, G.cockpit[2].z);
        if (did <= 55u) {
          did = 20u + (did - 48u) % 4u;
        } else if (did == 58u) {
          did = 20u;
          duv_uv = in.uv * vec2f(1.0, 0.78);
        } else {
          did = 47u;
        }
      }
      // (a shader specialised to one kind keeps only its own cockpit's screens: the
      // range is picked per pixel, so without the kind test every deck stays reachable.)
      if (did >= 100u && (KIND == 99u || KIND == 12u || KIND == 13u)) {
        // The A350's (and the A320's) six display units, standby, FCU, EFIS and RMP windows (deck350.wgsl).
        emit = display350(did, in.uv, duv) * G.sun_dir.w * mix(0.07, 0.01, night);
        albedo = vec3f(0.010, 0.011, 0.013);
        rough = 0.1;
        ssr = 0.3;
      } else if (did >= 60u && did < 100u && (KIND == 99u || KIND == 9u)) {
        // The G650's PlaneView displays, SMCs, MCDUs and readouts (deck650.wgsl).
        emit = display650(did, in.uv, duv) * G.sun_dir.w * mix(0.07, 0.01, night);
        albedo = vec3f(0.010, 0.011, 0.013);
        rough = 0.1;
        ssr = 0.3;
      } else if (did >= 40u && did < 48u && (kind() == 4u || kind() == 14u) && (KIND == 99u || KIND == 4u)) {
        // The Raptor's colour LCDs and ICP windows (pit18.wgsl `display22`), and the B-2's scratchpads.
        emit = display22(did, in.uv, duv) * G.sun_dir.w * mix(0.06, 0.009, night);
        albedo = vec3f(0.010, 0.011, 0.012);
        rough = 0.1;
        ssr = 0.3;
      } else if (did >= 40u && (KIND == 99u || KIND == 2u || KIND == 3u || KIND == 4u || KIND == 7u)) {
        // The Hornet's DDIs, AMPCD, UFC windows and IFEI (pit18.wgsl).
        emit = display18(did, in.uv, duv) * G.sun_dir.w * mix(0.06, 0.009, night);
        albedo = vec3f(0.010, 0.012, 0.012);
        rough = 0.1;
        ssr = 0.3;
      } else if (did >= 20u && (KIND == 99u || KIND == 1u)) {
        // The 747's CRTs: bright enough by day, turned down at night.
        emit = display747(did, duv_uv, duv) * G.sun_dir.w * mix(0.07, 0.01, night) * dark;
        albedo = vec3f(0.012, 0.014, 0.016);
        rough = 0.12;
        ssr = 0.3;
      } else {
      emit = display(did, in.uv, max(duv * 0.012, 0.00015)) * G.sun_dir.w * mix(0.09, 0.012, night) * G.cockpit[2].z;
      }
    }
    case 18u: { // a downloaded aircraft's surface: its texture times its material colour
      albedo = tex.rgb * in.col.rgb;
      ao = 1.0;
      let r = in.mat.z;
      let glow = r >= 1.5;
      rough = clamp(select(r, r - 2.0, glow), 0.08, 1.0);
      if (glow) { emit = albedo * G.sun_dir.w * mix(0.02, 0.004, 1.0 - night); }
      ssr = select(0.0, 0.25, rough < 0.3);
    }
    default: {}
  }

  // The 747's skin seen from the flight deck (slivers at the window cut-outs): insulation blanket.
  if (kind() == 1u && back && pt == P_FUSE && L.z < -22.0 && !torn()) {
    albedo = vec3f(0.035, 0.034, 0.032);
    metal = 0.0;
    rough = 0.9;
    ssr = 0.0;
  }
  // (The A380's too, all of it, its cabins not being modelled: also what
  // shows through its flight deck windows from outside when the deck is not
  // drawn, far off, and up into its gear wells. In its specialised shader only.)
  if (KIND == 15u) {
    if (back && pt == P_FUSE && !torn()) {
      albedo = vec3f(0.035, 0.034, 0.032);
      metal = 0.0;
      rough = 0.9;
      ssr = 0.0;
    }
  }
  // The A320's finishes (skin320.wgsl), in its specialised shader only (see relief320 above).
  if (KIND == 13u) {
    let m3 = mat320(Finish320(albedo, rough, spec_k, metal), in.col.rgb, id, pt, L, in.Nl, rel, px);
    albedo = m3.c;
    rough = m3.rough;
    spec_k = m3.spec_k;
    metal = m3.metal;
  }

  // The H145's finishes (finish_h145), in its specialised shader only.
  // coat: how much of a clear coat lies over the paint (0..1), a second,
  // smooth layer lit on its own below.
  var coat = 0.0;
  if (KIND == 18u) {
    {
      let f = finish_h145(Finish320(albedo, rough, spec_k, metal), id, pt, L, in.Nl, in.uv, in.wear, rel, px);
      albedo = f.c;
      rough = f.rough;
      spec_k = f.spec_k;
      metal = f.metal;
      // (spec_k on the skin: 1 on the paint, less in the seams and the doors' gaps;
      // the fasteners' bare heads have no lacquer.)
      if (id == 1u && !back) { coat = sat(f.spec_k) * (1.0 - smoothstep(0.25, 0.45, rel.z)); }
    }
  }

  // The Huey's finishes (finish_uh1, skinuh1.wgsl), the same way: a clear coat only on its gloss schemes.
  if (KIND == 19u) {
    let f = finish_uh1(Finish320(albedo, rough, spec_k, metal), id, pt, L, in.Nl, in.uv, in.wear, rel, px);
    albedo = f.c;
    rough = f.rough;
    spec_k = f.spec_k;
    metal = f.metal;
    if (id == 1u && !back && livery_style() != 1u) { coat = 0.75 * sat(f.spec_k) * (1.0 - smoothstep(0.25, 0.45, rel.z)); }
  }

  // The Cessna's finishes (finish172), in its specialised shader only: a few
  // years old, its enamel still has a gloss over it.
  if (KIND == 0u) {
    let f = finish172(Finish320(albedo, rough, spec_k, metal), id, pt, L, in.Nl, in.uv, in.wear, in.mat.w, rel, px, wd);
    albedo = f.c;
    rough = f.rough;
    spec_k = f.spec_k;
    metal = f.metal;
    if (id == 1u && !back && !bare_c172()) { coat = 0.50 * sat(f.spec_k) * (1.0 - smoothstep(0.25, 0.45, rel.y)) * (1.0 - metal); }
  }

  // The Robin's finishes (finish_dr400, skindr400.wgsl), in its specialised shader only.
  if (KIND == 8u) {
    let f = finish_dr400(Finish320(albedo, rough, spec_k, metal), id, pt, L, in.Nl, in.uv, in.wear, in.mat.w, rel, px);
    albedo = f.c;
    rough = f.rough;
    spec_k = f.spec_k;
    metal = f.metal;
    if (id == 1u && !back) { coat = 0.9 * sat(f.spec_k); }
  }

  // The Archer's finishes (finish_pa28, skinpa28.wgsl), in its specialised shader only.
  if (KIND == 17u) {
    let f = finish_pa28(Finish320(albedo, rough, spec_k, metal), id, pt, L, in.Nl, in.uv, in.wear, in.mat.w, rel, px, wd);
    albedo = f.c;
    rough = f.rough;
    spec_k = f.spec_k;
    metal = f.metal;
    if (id == 1u && !back) { coat = sat(f.spec_k); }
  }

  // The Bonanza's finishes (finish_bonanza, skinbonanza.wgsl), in its specialised shader only.
  if (KIND == 10u) {
    let f = finish_bonanza(Finish320(albedo, rough, spec_k, metal), id, pt, L, in.Nl, in.uv, in.wear, in.mat.w, rel, px, wd);
    albedo = f.c;
    rough = f.rough;
    spec_k = f.spec_k;
    metal = f.metal;
    if (id == 1u && !back) { coat = sat(f.spec_k); }
  }

  // The Raptor's metallic coats, nozzles and gear (finish22, pit18.wgsl), in its specialised shader only.
  if (KIND == 4u) {
    let f = finish22(Finish320(albedo, rough, spec_k, metal), id, pt, L, u32(in.mat.w + 0.5), paint, px);
    albedo = f.c;
    rough = f.rough;
    metal = f.metal;
  }

  // The Hercules's finishes (finish_c130, skinc130.wgsl), in its specialised shader only.
  if (KIND == 11u) {
    let f = finish_c130(Finish320(albedo, rough, spec_k, metal), id, pt, L, in.Nl, in.uv, in.wear, in.mat.w, rel, px, wd);
    albedo = f.c;
    rough = f.rough;
    spec_k = f.spec_k;
    metal = f.metal;
    if (id == 1u && !back) { coat = coat_c130(f); }
  }

  // The B-2's finishes (finish_b2, skinb2.wgsl), in its specialised shader only.
  if (KIND == 14u) {
    let f = finish_b2(Finish320(albedo, rough, spec_k, metal), id, pt, L, in.Nl, in.mat.w, px);
    albedo = f.c;
    rough = f.rough;
    spec_k = f.spec_k;
    metal = f.metal;
  }

  // The Blackbird's finishes (finish71, skinsr71.wgsl), in its specialised shader only.
  if (KIND == 7u) {
    let f = finish71(Finish320(albedo, rough, spec_k, metal), id, pt, L, in.Nl, in.mat.w, px);
    albedo = f.c;
    rough = f.rough;
    spec_k = f.spec_k;
    metal = f.metal;
  }

  // Concorde's finishes (finish_concorde, skinconcorde.wgsl), in its specialised shader only.
  if (KIND == 6u) {
    let f = finish_concorde(Finish320(albedo, rough, spec_k, metal), id, pt, L, in.Nl, in.mat.w, px);
    albedo = f.c;
    rough = f.rough;
    spec_k = f.spec_k;
    metal = f.metal;
    if (id == M_SATIN && pt == P_HORNET && !back) { coat = coat_concorde(f, in.Nl); }
  }

  // The Starship's steel, tiles and engines (finish_starship, skinstarship.wgsl), in its specialised shader only.
  if (KIND == 5u && id != M_LAMP) {
    let f = finish_starship(Finish320(albedo, rough, spec_k, metal), id, pt, L, in.Nl, in.uv, in.mat.w, px);
    albedo = f.c;
    rough = f.rough;
    spec_k = f.spec_k;
    metal = f.metal;
    // (its sheets and tiles do not lie quite true)
    let tl = normalize(cross(vec3f(0.0, 0.0, -1.0), in.Nl) + vec3f(1e-5, 0.0, 0.0));
    N = normalize(N + body_dir_to_world(tl) * f.tilt.x + body_dir_to_world(vec3f(0.0, 0.0, -1.0)) * f.tilt.y);
    if (pt == P_STAR_SHIP) {
      // (the glow coming back through the air, as `case 10u`, on the tiles as drawn here)
      emit = vec3f(0.0);
      if (O.glow.z > 0.01 && O.glow.x < 0.001) {
        let hot = O.glow.z * (0.35 + 0.65 * sat(-in.Nl.y)) * (0.8 + 0.4 * fine.g) * f.tile;
        emit = mix(vec3f(1.0, 0.14, 0.02), vec3f(1.0, 0.62, 0.30), sat(hot * hot)) * hot * hot * G.sun_dir.w * mix(0.06, 0.012, night);
      }
    }
    // (light finds its way in among the bells, more than the baked occlusion's coarse grid knows)
    if (pt == P_STAR_ENG || (pt == P_STAR_PART && id == M_STEEL)) { ao = max(ao, 0.45); }
    // (no screen reflections: they come and go from ring to ring with the sheen)
    ssr = 0.0;
  }

  // Damage. The inside of a torn skin: primer, stringers and ribs, no paint.
  let exterior = pt == P_WING || pt == P_TAIL || pt == P_CTRL || pt == P_FUSE || pt == P_COWL;
  if (torn() && back && exterior) {
    var inner = vec3f(0.30, 0.36, 0.24) * (0.7 + 0.5 * fine.g);
    let rib = line((fract((abs(L.x) - 0.62) / 0.305 + 0.5) - 0.5) * 0.305, 0.012);
    let str_ = line((fract(L.y / 0.09 + 0.5) - 0.5) * 0.09, 0.006) * select(0.0, 1.0, pt == P_FUSE);
    inner *= 1.0 - 0.5 * max(rib, str_);
    albedo = inner;
    metal = 0.0;
    rough = 0.6;
    spec_k = 0.5;
    ssr = 0.0;
    emit = vec3f(0.0);
    // Open to the sky through the break: more light gets in than the bake knew.
    ao = max(ao, 0.55);
  }
  // The torn edge: bare, crumpled metal curling back from the break.
  if (torn()) {
    let rip = smoothstep(-0.05, -0.004, td);
    let shred = nz(L * 40.0).r;
    albedo = mix(albedo, vec3f(0.36, 0.37, 0.39) * (0.5 + 0.8 * shred), rip);
    metal = mix(metal, 0.85, rip);
    rough = mix(rough, 0.5, rip);
    coat *= 1.0 - rip;
    N = normalize(N + (nz(L * 23.0).gba - 0.5) * rip * 1.2);
    ao *= 1.0 - 0.35 * rip;
  }
  // Scrapes and dents from trees, roofs and the ground, streaked back along
  // the airflow; green smears where foliage went over the leading edges.
  if (O.dmg.z > 0.0 && exterior && (id == M_LIVERY || id == M_PAINT || id == M_SATIN)) {
    let scuff = O.dmg.z;
    // Where it gets knocked: leading edges, the belly, and patches at random.
    let where_ = sat(in.wear * 1.5 + sat(-in.Nl.y) * 0.5) * 0.6 + 0.6 * smoothstep(0.55, 0.8, nz(L * 1.7).a);
    let sc = nz(vec3f(L.x * 9.0, L.y * 9.0, L.z * 1.3));
    let scratch = smoothstep(0.84 - 0.2 * scuff * where_, 0.9 - 0.2 * scuff * where_, sc.r) * scuff * where_;
    albedo = mix(albedo, vec3f(0.5, 0.5, 0.52), scratch * 0.8);
    metal = max(metal, scratch * 0.7);
    rough = mix(rough, 0.4, scratch);
    coat *= 1.0 - scratch;
    let sap = smoothstep(0.4, 0.95, in.wear) * scuff * smoothstep(0.45, 0.7, sc.b);
    albedo = mix(albedo, vec3f(0.12, 0.16, 0.05), sap * 0.5);
    // Dents.
    N = normalize(N + (nz(L * 4.0).gba - 0.5) * 0.3 * scuff * where_ * smoothstep(0.5, 0.75, nz(L * 2.3).r));
  }

  // Wreckage: soot and burn-through.
  let cn = nz(L * 0.35 + O.glow.w);
  var char = clamp(O.tint.a * 1.6 - cn.g * 0.7, 0.0, 1.0);
  // (A flying rocket's parts carry how thin the air is there, frame.rs: soot on its wreck only.)
  if (KIND == 5u && !(all(O.tint.xyz == vec3f(1.0)) && O.dmg.z > 0.59)) { char = 0.0; }
  albedo = mix(albedo, vec3f(0.015, 0.013, 0.012), char);
  rough = mix(rough, 0.9, char);
  metal *= 1.0 - char;
  ssr *= 1.0 - char;
  coat *= 1.0 - char;

  // Light: sun (with the aircraft's own fine shadow), sky, ground bounce, moon.
  let sh = shadow_at(in.P, Ng);
  let Ls = G.sun_dir.xyz;
  let ndl = max(dot(N, Ls), 0.0);
  let ndv = max(dot(N, -V), 1e-3);
  let H = normalize(Ls - V);
  let a = max(rough * rough, 0.002);
  let F0 = mix(vec3f(0.04), albedo, metal);
  let Fs = F0 + (1.0 - F0) * pow(1.0 - max(dot(-V, H), 0.0), 5.0);
  let spec = l.sun * ggx(max(dot(N, H), 0.0), a) * vis(ndv, ndl, a) * Fs * ndl * sh * spec_k;
  // Inside the cabin, light bounces around off every surface: a fill that the
  // occlusion term alone would miss (cabin_box: the cockpit's volume; the skin
  // and paint round it are outside).
  var inside = cabin_box(L) * cabin_part(id, pt);
  // (The baked occlusion already counts only the sky seen through the
  // windows; the eye adapts to the dimmer cabin, main.rs / cockpit.rs.)
  let amb_ao = mix(ao * ao * (3.0 - 2.0 * ao), 0.06 + 0.94 * ao, inside);
  // Inside, the light that comes in is mostly the sun's, off whatever it
  // falls on in there (sun_bounce, which reads the aircraft's shadow map for
  // where that is), and the sky's through the windows: only a little of it
  // fills the cabin evenly, the rest comes from where it is lit.
  var gi = vec3f(0.0);
  let sun_up = max(dot(l.upn, Ls), 0.0);
  var even = 0.03;
  // (with the ambient occlusion only, O.cabin.w: the low presets keep the even share)
  if (inside > 0.5 && O.cabin.z > 0.5 && dot(in.P, in.P) < 400.0 && O.cabin.w > 0.5) {
    let b = sun_bounce(in.P, N, in.L, in.clip.xy);
    gi = l.sun * b.x * shadow_world(in.P, Ng);
    // (where the sun cannot get in, an even share of the sky's light instead)
    even = mix(0.022, 0.012, b.y);
  }
  let fill = (l.amb * 0.2 + l.sun * sun_up * even) * (0.25 + 0.75 * ao) * inside;
  let bounce = l.sun * sun_up * 0.05 * sat(0.5 - 0.5 * dot(N, l.upn)) + l.sun * sun_up * 0.025;
  let moon = moon_light(l.upn, l.h) * max(dot(N, G.moon.xyz), 0.0);
  // The cockpit's own lights (cabin_light): the flood, the dome light, the
  // glow of the panel's displays on the pilots.
  var lamps = vec3f(0.0);
  if (inside > 0.5 && O.cabin.z > 0.5) { lamps = cabin_light(in.P, N, ao); }
  let diffuse = albedo * (1.0 - metal) * ((l.sun * ndl * sh + moon + gi * (0.35 + 0.65 * ao)) / PI + (l.amb * (0.55 + 0.45 * dot(N, l.upn)) + bounce) * amb_ao + fill + fire_light(in.P, N) + lamps);
  let R = reflect(V, N);
  var env_sharp = env_reflect(in.P, R, l.upn, false);
  if (KIND == 4u) { env_sharp = env22(env_sharp, metal); }
  var env_soft = sky_lut(normalize(mix(R, l.upn, 0.5))) * 0.9;
  // (The Raptor's flake shows what it faces: below the horizon the ground, not the sky.)
  if (KIND == 4u) { env_soft = env22(mix(env_soft, env_sharp, smoothstep(0.20, -0.35, dot(R, l.upn))), metal); }
  // (The Starship's bare steel has a reflection of its own: env_starship.)
  var env_mix = sat(rough * 1.6);
  if (KIND == 5u) {
    if (metal > 0.01) {
      env_soft = mix(mix(env_sharp, env_soft, env_mix), env_starship(R, l.upn, rough), metal);
      env_mix = 1.0;
    }
  }
  let Fe = F0 + (max(vec3f(1.0 - rough), F0) - F0) * pow(1.0 - ndv, 5.0);
  let spec_occ = sat(pow(ndv + ao, 2.0) - 1.0 + ao) * ao;
  let envw = Fe * spec_occ * spec_k;
  var c = diffuse + spec + mix(env_sharp, env_soft, env_mix) * envw;
  // (Its belly's share of the light off the ground: under22, pit18.wgsl.)
  var under = vec3f(0.0);
  if (KIND == 4u) {
    if (id == 15u && paint.a > 0.5) { under = albedo * under22(l.amb, l.sun * sun_up, dot(N, l.upn)) * amb_ao * (1.0 - inside); }
    c += under;
  }
  // The clear coat (the H145's): a smooth lacquer over the flake, reflecting
  // the sky, the ground and the sun sharply and without colour, and taking
  // what it reflects from the paint beneath.
  var coat_w = 0.0;
  if (KIND == 0u || KIND == 6u || KIND == 8u || KIND == 10u || KIND == 11u || KIND == 17u || KIND == 18u || KIND == 19u) {
    if (coat > 0.0) {
      // (the H145's solid enamels wash out at the others' strength: nearer a real lacquer's 0.04)
      let cf0 = select(COAT_F0, 0.065, KIND == 18u || KIND == 6u || KIND == 8u || KIND == 10u || KIND == 11u || KIND == 17u);
      coat_w = coat * spec_occ * (cf0 + (1.0 - cf0) * pow(1.0 - ndv, 5.0));
      let fs = coat * (cf0 + (1.0 - cf0) * pow(1.0 - max(dot(-V, H), 0.0), 5.0));
      let ac = COAT_ROUGH * COAT_ROUGH;
      c = c * (1.0 - coat_w) + env_sharp * coat_horizon(R, l.upn) * coat_w + l.sun * ggx(max(dot(N, H), 0.0), ac) * vis(ndv, ndl, ac) * fs * ndl * sh;
    }
  }
  // The cabin has its own occlusion baked in, at the scale of its windows;
  // the screen-space kind adds the small corners (round knobs, under the
  // glareshield's lip, between the seats) to its indirect light.
  g_amb = albedo * (1.0 - metal) * ((l.amb * (0.55 + 0.45 * dot(N, l.upn)) + bounce) * amb_ao + mix(vec3f(0.0), fill + gi * (0.35 + 0.65 * ao) / PI, inside)) + under;
  // Instrument flood lighting at night, warm and dim, inside the cabin:
  // enough to make out the panel and glareshield (from outside too, through
  // the windows), still well under the displays. With the panel lights.
  var flood = 0.0045;
  if (O.cabin.z > 0.5) { flood = 0.0012 * O.cabin.x; }
  c += albedo * cabin_tint() * G.sun_dir.w * flood * night * inside * ao;
  // Cockpit-only gaze-adaptive luminance: as the pilot looks into a dark
  // cockpit (desktop or VR), dark interior surfaces subtly adapt in luminance
  // the way human dark-adaptation works, without affecting the outside world
  // or blowing out sunlit panels and self-lit displays.
  if (inside > 0.5 && G.pit_adapt.w > 0.001 && O.glow.x < 0.001 && dot(in.P, in.P) < 25.0) {
    let exp_now = max(G.time.z * 1.6, 1e-4);
    let lum_disp = luma(c) * exp_now;
    let dark_need = 1.0 - smoothstep(0.015, 0.24, lum_disp);
    let gaze_w = 0.65 + 0.35 * smoothstep(-0.2, 0.85, dot(V, G.pit_adapt.xyz));
    let ak = G.pit_adapt.w * gaze_w * dark_need;
    if (ak > 0.001) {
      c *= 1.0 + ak * 1.5;
      if (id != M_DISPLAY) {
        let shape = 0.32 + 0.48 * ndv + 0.20 * (0.5 + 0.5 * dot(N, l.upn));
        let ao_soft = 0.28 + 0.72 * sqrt(sat(ao));
        let fres = 0.035 * (0.35 + 0.65 * pow(1.0 - ndv, 2.5));
        let refl = albedo * (1.0 - metal * 0.5) * 0.45 + vec3f((1.0 - metal * 0.3) * 0.022 + fres);
        let tint = mix(vec3f(0.98, 0.99, 1.0), vec3f(0.90, 0.94, 1.0), night);
        c += tint * refl * (0.60 * ak * shape * ao_soft / exp_now);
      }
    }
  }
  c += emit;
  // Embers along the charred edges while it burns.
  let ember = smoothstep(0.45, 0.7, cn.b) * smoothstep(0.2, 0.6, char) * O.glow.x;
  c += vec3f(1.0, 0.28, 0.04) * ember * G.sun_dir.w * 1.5;
  // Screen-space reflections (in the composite) only where they would show.
  let rw = dot(envw, vec3f(0.333));
  var reflect_w = select(0.0, rw, ssr > 0.0 && rough < 0.3 && rw > 0.09) * ssr;
  if (KIND == 18u || KIND == 19u) {
    // (none on the clear coat: its curved skin catches only scraps of the rotor and
    // the cowlings on the screen, which showed as dithered streaks over the roof)
    if (coat > 0.0) { reflect_w = 0.0; }
  }
  // (Nor on the Cessna's skin, painted or bare: the same dithered specks.)
  if (KIND == 0u || KIND == 8u || KIND == 10u || KIND == 11u || KIND == 17u) { if (id == M_LIVERY) { reflect_w = 0.0; } }
  return Shaded(vec4f(c, 1.0), vec4f(N, -reflect_w), select(0.0, 1.0, kill), amb_share(c));
}

// ---------------------------------------------------------------- rain on the glass

// Rain on the windows (rain.rs): G.start.y is the rain falling (0..1), .z how
// wet the glass is (0..1), .w the airspeed over it (kt indicated). A window
// piece carries the phases of its water: glow.z the beads' turnover
// (lifetimes), glow.w how far drops have run down (m), tint.w how far the
// airflow has driven them (m). The water is on the outside: from the cabin
// each drop is a tiny lens that shows the scene behind it upside down and
// shrunk, ringed by a dark band where the light is reflected back inside it.

// How hard the airflow drags a drop against the surface tension pinning it,
// and how fast it then drives the drops (m/s); match rain.rs.
fn rain_mob(kt: f32) -> f32 { return smoothstep(8.0, 40.0, kt); }
fn rain_flow_speed(kt: f32) -> f32 { let s = kt / 60.0; return min(rain_mob(kt) * 0.25 * s * s, 6.0); }
// An integer hash of a cell (exact at any phase, unlike the sine hash).
fn rh(c: vec2f, s: u32) -> f32 {
  var x = bitcast<u32>(i32(c.x)) * 1664525u + bitcast<u32>(i32(c.y)) * 2246822519u + s * 3266489917u;
  x ^= x >> 15u; x *= 2654435761u; x ^= x >> 13u; x *= 1274126177u; x ^= x >> 16u;
  return f32(x >> 8u) * (1.0 / 16777216.0);
}

// Water over a point of the glass: height above it (m), its slope along the
// window's two axes, and how much of the pixel a drop covers.
struct Water { h: f32, g: vec2f, cov: f32, f: f32 };

// A drop sitting on the glass: a spherical cap of footprint radius r meeting
// it at a contact angle with sine sc. q is the offset from its middle, y along
// the way it moves; e stretches it that way (running drops elongate, and a
// fast one smears over a frame), taper narrows it behind into a tail, k
// flattens it (a film-thin streak), fade is the share of the frame it is
// there for (a smeared drop only passes over a point for part of it).
fn rain_cap(w0: Water, q0: vec2f, r: f32, e: f32, taper: f32, sc: f32, k: f32, px: f32, fade: f32) -> Water {
  var w = w0;
  let sx = 1.0 + taper * max(-q0.y, 0.0) / r;
  let q = vec2f(q0.x * sx, q0.y / e);
  let rho2 = dot(q, q);
  let rp = r + px;
  if (rho2 >= rp * rp) { return w; }
  let rho = sqrt(rho2);
  let R = r / sc;
  let cc = sqrt(1.0 - sc * sc);
  let s = sqrt(max(R * R - min(rho2, r * r), 1e-12));
  let h = max(s - R * cc, 0.0) * k;
  // Footprint edge, a pixel wide (the cap's own slope is steepest there).
  let cov = sat((r - rho) / max(px * 0.75, 1e-6) + 0.5) * fade;
  if (h > w.h || (w.h == 0.0 && cov > w.cov)) {
    let g = -q / s * k;
    w.h = h;
    w.g = vec2f(g.x * sx, g.y / e);
  }
  w.cov = max(w.cov, cov);
  return w;
}

// Drops running along a (across c) at speed set by phase, one at most per
// cell of a column, each with the trail it leaves: a thin rivulet narrowing
// behind it and the beads it strands (fixed to the glass, so they stay put
// as the drop moves on). Columns slip at their own pace, in fits and starts
// (stick) where the drag barely beats the pinning.
fn rain_run(w0: Water, a: f32, c: f32, cw: f32, cl: f32, phase: f32, r0: f32, dens: f32, e: f32, trail: f32, stick: f32, k: f32, px: f32, seed: u32) -> Water {
  var w = w0;
  let col = floor(c / cw);
  let hs = rh(vec2f(col, 0.0), seed);
  let fq = 6.2831853 / (cl * (0.6 + 0.8 * rh(vec2f(col, 1.0), seed)));
  let off = (0.55 + 0.9 * hs) * (phase + stick * 0.85 / fq * sin(fq * phase + 6.2831853 * hs));
  let as_ = a - off;
  let row = floor(as_ / cl);
  let kc = vec2f(col, row);
  if (rh(kc, seed + 1u) > dens) { return w; }
  let r = r0 * (0.6 + 0.8 * rh(kc, seed + 2u));
  // The drop near the head of its cell, so its trail stays inside it.
  let ad = (row + 0.72 + 0.2 * rh(kc, seed + 3u)) * cl + off;
  // The path it wanders down, a function of where along the glass it is.
  let amp = max(cw * 0.5 - r * 1.6, 0.0) * 0.6;
  let h1 = rh(kc, seed + 4u) * 6.2831853;
  let wob = sin(a * 31.0 + h1) * 0.6 + sin(a * 83.0 + h1 * 2.3) * 0.4;
  let xc = (col + 0.5) * cw + amp * wob;
  let x = c - xc;
  let t = ad - a;
  if (abs(x) > cw * 0.5 || t < -r * e * 1.5 || t > trail + r) { return w; }
  // (Smeared once e is mostly motion blur: fainter, as it passes in part of a frame.)
  let fade = min(1.0, sqrt(2.5 / e));
  w = rain_cap(w, vec2f(x, -t), r, e, 0.35, 0.82, k, px, fade);
  if (t > r * 0.5 && trail > 0.0) {
    // The rivulet: a thin cylindrical bead of water (meeting the glass at
    // some 35 degrees), narrowing to nothing.
    let f = sat((t - r * 0.5) / trail);
    let wt = r * 0.32 * sqrt(1.0 - f);
    if (abs(x) < wt + px) {
      let R = wt / 0.57;
      let xm = min(abs(x), wt);
      let s = sqrt(max(R * R - xm * xm, 1e-12));
      let h = max(s - R * 0.82, 0.0) * k;
      let cov = sat((wt - abs(x)) / max(px * 0.75, 1e-6) + 0.5) * (1.0 - f * f) * fade;
      if (h > w.h || (w.h == 0.0 && cov > w.cov)) { w.h = h; w.g = vec2f(-sign(x) * xm / s * k, 0.0); }
      w.cov = max(w.cov, cov);
    }
    // Stranded beads, every few millimetres along the glass.
    let ds = r * 1.3;
    let bi = floor(a / ds);
    let kb = vec2f(col, bi);
    if (rh(kb, seed + 5u) < 0.55) {
      let ab = (bi + 0.5) * ds;
      let tb = ad - ab;
      if (tb > r && tb < trail * (0.6 + 0.4 * rh(kb, seed + 6u))) {
        let rb = r * (0.18 + 0.22 * rh(kb, seed + 7u));
        let xb = (col + 0.5) * cw + amp * (sin(ab * 31.0 + h1) * 0.6 + sin(ab * 83.0 + h1 * 2.3) * 0.4) + (rh(kb, seed + 8u) - 0.5) * r * 0.6;
        w = rain_cap(w, vec2f(c - xb, a - ab), rb, 1.0, 0.0, 0.85, k, px, 1.0);
      }
    }
  }
  return w;
}

// Beads that land and sit, one at most per cell, each living part of every
// turnover before it merges away and another lands elsewhere in the cell.
fn rain_beads(w0: Water, p: vec2f, cs: f32, rmin: f32, rmax: f32, dens: f32, phase: f32, px: f32, seed: u32) -> Water {
  var w = w0;
  let c = floor(p / cs);
  let ph = phase * (0.6 + 0.8 * rh(c, seed)) + rh(c, seed + 1u);
  let kc = c + vec2f(floor(ph) * 7.0, 0.0);
  if (rh(kc, seed + 2u) > dens) { return w; }
  let fr = fract(ph);
  let r = mix(rmin, rmax, pow(rh(kc, seed + 3u), 2.2)) * smoothstep(0.0, 0.02, fr) * (1.0 - smoothstep(0.96, 1.0, fr));
  if (r <= 0.0) { return w; }
  let m = rmax / cs;
  let o = (c + 0.5 + (vec2f(rh(kc, seed + 4u), rh(kc, seed + 5u)) - 0.5) * (1.0 - 2.0 * m)) * cs;
  // Bigger beads sag a little and sit flatter.
  let sc = mix(0.88, 0.72, sat((r - 0.0012) / 0.002));
  w = rain_cap(w, p - o, r, 1.0, 0.0, sc, 1.0, px, 1.0);
  return w;
}

// Folds one layer's water (slopes along its own across/along axes, given as
// directions in the window's axes) into the total, the higher surface winning.
fn rain_merge(w0: Water, s: Water, dc: vec2f, da: vec2f) -> Water {
  var w = w0;
  if (s.h > w.h || (w.h == 0.0 && s.cov > w.cov)) {
    w.h = s.h;
    w.g = s.g.x * dc + s.g.y * da;
  }
  w.cov = max(w.cov, s.cov);
  return w;
}

// All the water on one window, in its own axes p (m): the airflow runs along
// fdir over it (unit, in those axes; up a windshield, aft along the side),
// gravity toward -y. gt: how steeply the glass leans (1 = upright), edge: 1
// at the frame where the air is slow and beads cling. Returns the film's
// share in .f.
fn rain_water(p: vec2f, fdir: vec2f, gt: f32, edge: f32, px: f32) -> Water {
  var w = Water(0.0, vec2f(0.0), 0.0, 0.0);
  let rain = G.start.y;
  let wet = G.start.z;
  let kt = G.start.w;
  let mob = rain_mob(kt);
  let vs = rain_flow_speed(kt);
  let fast = smoothstep(55.0, 170.0, kt);
  // Patchy, as rain on glass always is.
  let patchy = 0.65 + 0.7 * nz(vec3f(p * 0.9, 0.37)).r;
  // Beads: swept off once the drag beats the pinning, except in the slow air along the frame.
  let keep = max(1.0 - smoothstep(18.0, 110.0, kt), edge * 0.8 * (1.0 - 0.7 * fast));
  let bd = sat(wet * 1.25) * keep * patchy;
  if (bd > 0.0) {
    w = rain_beads(w, p, 0.0072, 0.0007, 0.0021, bd * 0.85, O.glow.z, px, 11u);
    w = rain_beads(w, p + vec2f(0.0041, 0.0023), 0.0145, 0.0015, 0.0044, bd * 0.6, O.glow.z * 0.7, px, 23u);
  }
  // Big drops running down while the airflow is weak (and the glass leans enough).
  let gd = sat(wet * 1.4 - 0.25) * (1.0 - mob) * smoothstep(0.25, 0.6, gt) * patchy;
  if (gd > 0.0) {
    var s = Water(0.0, vec2f(0.0), 0.0, 0.0);
    s = rain_run(s, -p.y, p.x, 0.032, 0.17, O.glow.w, 0.004, gd * 0.55, 1.25, 0.10, 1.0, 1.0, px, 37u);
    w = rain_merge(w, s, vec2f(1.0, 0.0), vec2f(0.0, -1.0));
  }
  // Driven by the airflow: up and back over a windshield, aft along the side.
  // (Where the glass curves, so does the flow, and the streams with it.)
  let da = fdir;
  let dc = vec2f(da.y, -da.x);
  let fa = dot(p, da);
  let fc = dot(p, dc);
  // Smeared over a frame (1/60 s) once they move fast.
  let blur = vs * 0.016;
  let fd = sat(max(wet * 1.3, rain * 0.6)) * mob * (1.0 - fast * 0.85) * patchy;
  if (fd > 0.0) {
    let r = 0.0024;
    var s = Water(0.0, vec2f(0.0), 0.0, 0.0);
    s = rain_run(s, fa, fc, 0.021, 0.13, O.tint.w, r, fd * 0.6, 1.15 + blur / r, 0.05 + 0.04 * mob, 1.0 - mob * 0.7, 1.0, px, 53u);
    w = rain_merge(w, s, dc, da);
  }
  // Fast flight: fresh drops torn into streaks that race over the glass.
  let sd = sat(rain * 0.9 + wet * 0.5) * fast;
  if (sd > 0.0) {
    let r = 0.0011;
    var s = Water(0.0, vec2f(0.0), 0.0, 0.0);
    s = rain_run(s, fa, fc, 0.0075, 0.24, O.tint.w * 1.3, r, sd * 0.3, min(1.6 + blur / r, 60.0), 0.16, 0.0, 0.25, px, 71u);
    w = rain_merge(w, s, dc, da);
  }
  // The thin film the airflow leaves, rippled into streaks along the flow.
  let film = sat(wet * 1.5) * smoothstep(25.0, 140.0, kt);
  if (film > 0.0) {
    let n = nz(vec3f(fc * 9.0, (fa - O.tint.w * 0.8) * 0.45, 0.61));
    let m = nz(vec3f(fc * 31.0, (fa - O.tint.w) * 1.4, 0.13));
    let gf = ((n.gb - 0.5) * vec2f(0.05, 0.012) + (m.gb - 0.5) * vec2f(0.03, 0.006)) * film;
    w.g += gf.x * dc + gf.y * da;
    w.f = film;
  }
  return w;
}

// ---------------------------------------------------------------- transparent pass

// How far a window bends the view through it (radians along its two in-plane
// axes). Formed acrylic is never optically flat: broad lens-like swells, faint
// ripples drawn into the sheet, and worse where it is clamped at the frame and
// where the windshield is pulled round its corners.
fn glass_bend(g: vec2f, edge: f32, curve: f32) -> vec2f {
  let a = textureSampleLevel(t_wave, s_repeat, g * 0.8 + vec2f(0.31, 0.77), 0.0).rg * 2.0 - 1.0;
  let b = textureSampleLevel(t_wave, s_repeat, vec2f(g.x * 0.3, g.y * 2.4) + vec2f(0.61, 0.23), 0.0).rg * 2.0 - 1.0;
  let c = textureSampleLevel(t_wave, s_repeat, g * 2.7 + vec2f(0.13, 0.52), 0.0).rg * 2.0 - 1.0;
  let s = a * 0.005 + vec2f(b.x * 0.3, b.y) * 0.0026 + c * 0.0006;
  return s * (1.0 + 2.5 * edge + 1.5 * curve);
}
// What the inside of a window mirrors, seen from the cabin: the glareshield
// in the windshield (lit where the sun falls on it), elsewhere the dim cabin.
fn cabin_mirror(p0: vec3f, r: vec3f, l: Light, ls: vec3f) -> vec3f {
  var t = 0.01;
  for (var i = 0; i < 22; i++) {
    let p = p0 + r * t;
    let g = (GS_Z + 0.025 - p.z) / 0.46;
    if (g >= 0.0 && g <= 1.0 && abs(p.x) < 0.56 && p.y < 0.185 + 0.12 * g * g * g) {
      let up = normalize(O.model[1].xyz);
      let sg = shadow_at((O.model * vec4f(p, 1.0)).xyz, up);
      let weave = 0.75 + 0.5 * nz(p * 23.0).g;
      // Black fabric, a little dusty.
      return vec3f(0.055, 0.054, 0.056) * weave / PI * (l.sun * max(ls.y, 0.0) * sg + l.amb * 0.55);
    }
    if (p.y < 0.17 && p.z < GS_Z + 0.03) { break; }
    t += 0.03;
  }
  // Seats, lining, a shirt: lighter and darker patches as the eye moves.
  return l.amb * 0.035 * (0.5 + 1.0 * nz(r * 0.9 + vec3f(0.3, 0.1, 0.6)).r);
}
const GS_Z = -1.30; // cabin::PANEL_Z

// A downloaded aircraft's see-through surfaces (windows, propeller discs):
// its texture's alpha times its material's, lit, with the sky mirrored on top.
fn tex_glass(in: VOut) -> vec4f {
  let t = tex_at(in.uv, in.mat.w, dpdx(in.uv), dpdy(in.uv));
  let V = normalize(in.P);
  var N = normalize(in.N);
  if (dot(N, V) > 0.0) { N = -N; }
  let l = light_at(in.P);
  let sh = shadow_at(in.P, N);
  let Ls = G.sun_dir.xyz;
  let a = sat(t.a * in.col.a);
  let base = t.rgb * in.col.rgb;
  let lit = base * (l.sun * max(dot(N, Ls), 0.0) * sh / PI + l.amb * (0.55 + 0.45 * dot(N, l.upn)));
  let ndv = max(dot(N, -V), 0.0);
  let F = 0.04 + 0.96 * pow(1.0 - ndv, 5.0);
  let R = reflect(V, N);
  // (a window, whose material is see-through, reflects; a texture's cut-outs, like a propeller's blur, don't)
  let k = select(0.0, F * (1.0 - a * 0.8), in.col.a < 0.99);
  let H = normalize(Ls - V);
  let glint = l.sun * ggx(max(dot(N, H), 0.0), 0.004) * vis(ndv, max(dot(N, Ls), 0.0), 0.004) * F * max(dot(N, Ls), 0.0) * sh;
  return vec4f(lit * a + env_reflect(in.P, R, l.upn, false) * k + glint * k, sat(a + k));
}

fn uh1_roof(L: vec3f) -> bool { return kind() == 19u && L.y + UH_H0 > 2.07 && L.z + UH_D0 > 1.15 && L.z + UH_D0 < 1.70 && abs(L.x) < 0.95; }
@fragment fn fs_glass(in: VOut) -> @location(0) vec4f {
  let px = max(length(dpdx(in.P)), length(dpdy(in.P)));
  let id = u32(in.mat.x + 0.5);
  if (id == M_PLUME) { return plume(in); }
  if (id == M_TEX) { return tex_glass(in); }
  let V = normalize(in.P);
  var N = normalize(in.N);
  let from_inside = dot(N, V) > 0.0;
  if (from_inside) { N = -N; }
  let l = light_at(in.P);
  let sh = shadow_at(in.P, N);
  let Ls = G.sun_dir.xyz;
  if (id == M_PROPDISC && u32(in.mat.y + 0.5) == P_BLADE) { return rotor_disc(in, l.sun * max(dot(N, Ls), 0.0) * sh / PI + l.amb * 0.8, px); }
  if (id == M_PROPDISC && kind() == 11u) { return propdisc_c130(in, l.sun * max(dot(N, Ls), 0.0) * sh / PI + l.amb * 0.8, px); }
  if (id == M_PROPDISC) {
    // The blur of the spinning blades: their share of each ring, a slow
    // shutter beat, painted tips showing as a ring.
    let r = length(in.uv) * 0.975;
    if (r < 0.2 || r > 0.975) { discard; }
    let c = max(0.155 - 0.11 * pow((r - 0.55) / 0.42, 2.0), 0.05);
    var cover = 2.0 * c / (6.2831853 * r);
    let ang = atan2(in.L.y + 0.03, in.L.x);
    let beat = 0.65 + 0.35 * cos(2.0 * (ang - G.time.x * 1.9));
    let tip = smoothstep(0.86, 0.87, r);
    // One blade snapped: only the inner part of the disc is swept twice.
    if (torn()) { cover *= select(0.5, 1.0, r < 0.45); }
    let lit = l.sun * max(dot(N, Ls), 0.0) * sh / PI + l.amb * 0.8;
    let back = from_inside == false && dot(in.N, -V) > 0.0;
    var col = select(vec3f(0.30), vec3f(0.02), dot(in.N, V) < 0.0);
    col = mix(col, vec3f(0.78, 0.78, 0.74), tip);
    let alpha = sat(cover * beat * O.tint.x * (1.0 - smoothstep(0.955, 0.975, r)) * 1.3);
    let _b = back;
    return vec4f(col * lit * alpha, alpha);
  }
  // The Hornet's HUD combiner: the symbology, focused at infinity. (The
  // combiner's top is at 1.045; the canopy passes over it from 1.13 up.)
  if (kind() == 2u && in.L.y > 0.86 && in.L.y < 1.06 && abs(in.L.x) < 0.1 && in.L.z > -5.3 && in.L.z < -5.15) { return hud18(in, px); }
  // The Raptor's (f22/pit.rs HUD_BASE, `F22_HUD`).
  if (kind() == 4u && abs(in.L.x) < F22_HUD[0] && in.L.y > F22_HUD[1] && in.L.y < F22_HUD[2] && in.L.z > F22_HUD[3] && in.L.z < F22_HUD[4]) { return hud22(in, px); }
  // (The A380's sheet lies 12 mm inside the skin, along its normal, which
  // over the nose leans well away from the windows' projections: carried
  // 15 mm past the opening, under the skin, it fills it right to its edge.
  // Its openings asked for here, as `window` gives them only in its
  // specialised shader and the glass is drawn by this one.)
  var d = window(in.L);
  if (kind() == 15u) { d = window_a380(in.L) - 0.015; }
  // (The Archer's likewise: `window` gives them only in its specialised shader.)
  if (kind() == 17u) { d = window_pa28(in.L); }
  if (kind() == 19u) { d = window_uh1(in.L); }
  let cov = 1.0 - smoothstep(-px, px, d);
  if (cov <= 0.0) { discard; }
  let ndv = max(dot(N, -V), 0.0);
  let F = 0.04 + 0.96 * pow(1.0 - ndv, 5.0);
  let R = reflect(V, N);
  // The body frame (rigid): where the eye is, and the window's own axes.
  let ml = transpose(mat3x3f(O.model[0].xyz, O.model[1].xyz, O.model[2].xyz));
  let eye_l = -(ml * O.model[3].xyz);
  var in_cabin = from_inside && abs(eye_l.x) < 0.6 && eye_l.y > -0.5 && eye_l.y < 0.85 && eye_l.z > -1.3 && eye_l.z < 1.6;
  if (kind() == 1u) { in_cabin = from_inside && abs(eye_l.x) < 1.6 && eye_l.y > 2.2 && eye_l.y < 4.8 && eye_l.z > -28.5 && eye_l.z < -22.5; }
  if (kind() == 2u) { in_cabin = from_inside && abs(eye_l.x) < 0.6 && eye_l.y > 0.2 && eye_l.y < 1.5 && eye_l.z > -6.3 && eye_l.z < -2.6; }
  if (kind() == 18u) { in_cabin = from_inside && abs(eye_l.x) < 0.85 && eye_l.y > -0.9 && eye_l.y < 0.85 && eye_l.z > -3.4 && eye_l.z < 2.6; }
  if (kind() == 19u) { in_cabin = from_inside && abs(eye_l.x) < 1.2 && eye_l.y > -1.0 && eye_l.y < 0.75 && eye_l.z > -3.65 && eye_l.z < 0.9; }
  if (kind() == 3u) { in_cabin = from_inside && abs(eye_l.x) < F4_CABIN[0] && eye_l.y > F4_CABIN[1] && eye_l.y < F4_CABIN[2] && eye_l.z > F4_CABIN[3] && eye_l.z < F4_CABIN[4]; }
  if (kind() == 4u) { in_cabin = from_inside && abs(eye_l.x) < F22_CABIN[0] && eye_l.y > F22_CABIN[1] && eye_l.y < F22_CABIN[2] && eye_l.z > F22_CABIN[3] && eye_l.z < F22_CABIN[4]; }
  if (kind() == 6u) { in_cabin = from_inside && abs(eye_l.x) < CONCORDE_CABIN[0] && eye_l.y > CONCORDE_CABIN[1] && eye_l.y < CONCORDE_CABIN[2] && eye_l.z > CONCORDE_CABIN[3] && eye_l.z < CONCORDE_CABIN[4]; }
  // C-130: the eye inside the flight deck envelope.
  if (kind() == 15u) { in_cabin = from_inside && abs(eye_l.x) < A380_DECK.x && eye_l.y > A380_DECK.y && eye_l.y < A380_DECK_TOP && eye_l.z > A380_DECK.z && eye_l.z < A380_DECK.w; }
  if (kind() == 11u) { in_cabin = from_inside && abs(eye_l.x) < C130_DECK.x && eye_l.y > C130_DECK.y && eye_l.y < C130_DECK_TOP && eye_l.z > C130_DECK.z && eye_l.z < C130_DECK.w; }
  if (kind() == 9u) { in_cabin = from_inside && abs(eye_l.x) < G650_CABIN[0] && eye_l.y > G650_CABIN[1] && eye_l.y < G650_CABIN[2] && eye_l.z > G650_CABIN[3] && eye_l.z < G650_CABIN[4]; }
  if (kind() == 8u) { in_cabin = from_inside && abs(eye_l.x) < 0.59 && eye_l.y > -0.52 && eye_l.y < 0.62 && eye_l.z > -0.69 && eye_l.z < 1.30; }
  if (kind() == 10u) { in_cabin = from_inside && abs(eye_l.x) < 0.58 && eye_l.y > -0.46 && eye_l.y < 0.78 && eye_l.z > -1.1 && eye_l.z < 2.7; }
  if (kind() == 17u) { in_cabin = from_inside && abs(eye_l.x) < 0.565 && eye_l.y > -0.44 && eye_l.y < 0.81 && eye_l.z > -1.04 && eye_l.z < 1.74; }
  if (kind() == 12u) { in_cabin = from_inside && abs(eye_l.x) < A350_CABIN[0] && eye_l.y > A350_CABIN[1] && eye_l.y < A350_CABIN[2] && eye_l.z > A350_CABIN[3] && eye_l.z < A350_CABIN[4]; }
  if (kind() == 13u) { in_cabin = from_inside && abs(eye_l.x) < A320_CABIN[0] && eye_l.y > A320_CABIN[1] && eye_l.y < A320_CABIN[2] && eye_l.z > A320_CABIN[3] && eye_l.z < A320_CABIN[4]; }
  if (kind() == 16u) { in_cabin = from_inside && abs(eye_l.x) < X15_CABIN[0] && eye_l.y > X15_CABIN[1] && eye_l.y < X15_CABIN[2] && eye_l.z > X15_CABIN[3] && eye_l.z < X15_CABIN[4]; }
  if (kind() == 7u) { in_cabin = from_inside && abs(eye_l.x) < SR71_CABIN[0] && eye_l.y > SR71_CABIN[1] && eye_l.y < SR71_CABIN[2] && eye_l.z > SR71_CABIN[3] && eye_l.z < SR71_CABIN[4]; }
  let wind = abs(in.Nl.x) < 0.5 || uh1_roof(in.L);
  let tb = select(vec3f(0.0, 0.0, 1.0), vec3f(1.0, 0.0, 0.0), wind);
  let bb = select(vec3f(0.0, 1.0, 0.0), vec3f(0.0, 0.454, 0.891), wind);
  let g2 = vec2f(dot(in.L, tb), dot(in.L, bb));
  // Looking out, the glass mostly mirrors the dim cabin.
  var env = l.amb * 0.035;
  if (!from_inside) { env = env_reflect(in.P, R, l.upn, true); }
  // A sheet has two faces, and from inside both mirror the cabin.
  // low preset skips the cabin reflection, rain spots and scratches.
  let lowq = G.quality.x > 1.5;
  if (in_cabin && !lowq) {
    env = select(cabin_mirror(in.L, ml * R, l, ml * Ls), deck_mirror(in.L, ml * R, l, ml * Ls), kind() == 1u) * 2.0 / (1.0 + F);
    if (fighter()) { env = pit_mirror(in.L, ml * R, l, ml * Ls) * 2.0 / (1.0 + F); }
  }
  let H = normalize(Ls - V);
  let ndl = max(dot(N, Ls), 0.0);
  let glint = l.sun * ggx(max(dot(N, H), 0.0), 0.02) * vis(max(ndv, 1e-3), ndl, 0.02) * ndl * sh * (0.04 + 0.96 * pow(1.0 - max(dot(-V, H), 0.0), 5.0));
  // Exterior laminated flight-deck glazing. Fine acrylic scratches and
  // individual dirt samples alias across these panes in the orbit camera.
  if (((kind() == 12u && in.L.z < -25.93) || (kind() == 13u && in.L.z < -11.99)) && !in_cabin) {
    // Opposite panes share this transparent draw and have no depth writes.
    // From outside, shade the near sheet once at each covered pixel.
    if (from_inside) { discard; }
    let transmission = 0.14 * (1.0 - F);
    return vec4f((env * F + glint) * cov, (1.0 - transmission) * cov);
  }
  // The B-2's windscreens from outside: thick, coated panes, dark with a
  // bronze cast, the crew only just showing through.
  if (kind() == 14u && !from_inside) {
    let transmission = 0.30 * (1.0 - F);
    let body = vec3f(0.020, 0.017, 0.012) * (l.amb * 0.5 + l.sun * ndl * sh / PI);
    return vec4f((env * min(F * 1.6, 1.0) * vec3f(1.0, 0.96, 0.88) + glint + body) * cov, (1.0 - transmission) * cov);
  }
  // Dust, smudges, grime along the edges and bugs low on the windshield; they
  // light up when you look toward the sun.
  let L = in.L;
  let n1 = nz(L * 2.3);
  let n2 = nz(L * 17.0);
  var haze = 0.012 + 0.03 * smoothstep(0.45, 0.85, n1.r) + 0.02 * smoothstep(0.6, 0.9, n2.g);
  haze += 0.06 * smoothstep(-0.05, 0.0, d);
  // Dried rain: rings of grime left where drops evaporated, in clusters.
  var spots = 0.0;
  let spot_cs = 0.016;
  let fine = select(1.0 - smoothstep(spot_cs * 0.06, spot_cs * 0.25, px), 0.0, lowq);
  if (fine > 0.0) {
    let cl = smoothstep(0.5, 0.78, nz(L * 1.6 + vec3f(0.4, 0.0, 0.2)).g);
    if (cl > 0.0) {
      let cell = floor(g2 / spot_cs);
      var sp = 0.0;
      for (var j = -1; j <= 1; j++) { for (var i = -1; i <= 1; i++) {
        let c = cell + vec2f(f32(i), f32(j));
        if (hash2(c + 41.3) > 0.3) { continue; }
        let o = (c + vec2f(hash2(c + 7.7), hash2(c + 13.1))) * spot_cs;
        let rad = spot_cs * (0.15 + 0.5 * hash2(c + 23.9) * hash2(c + 29.3));
        let q = (g2 - o) / rad;
        let rr = length(q * vec2f(1.0, 1.0 + 0.3 * hash2(c + 3.3))) + 0.12 * (nz(vec3f(q * 0.8 + c, 0.5) * 0.2).r - 0.5);
        let ring = 1.0 - smoothstep(0.0, max(0.22, px * 1.2 / rad), abs(rr - 0.88));
        let fill = (1.0 - smoothstep(0.75, 0.95, rr)) * 0.3;
        sp = max(sp, max(ring, fill));
      } }
      spots = sp * cl * fine;
      haze += spots * 0.05;
    }
  }
  let bugs = smoothstep(0.86, 0.9, nz(L * 12.0).a) * step(L.z, -1.25) * smoothstep(0.55, 0.2, L.y) * select(1.0, 0.0, kind() == 1u || kind() == 6u || kind() == 9u || kind() == 12u || kind() == 15u) * (1.0 - smoothstep(0.002, 0.008, px));
  let toward = pow(max(dot(V, Ls), 0.0), 6.0);
  let lit = l.sun * sh * (0.15 + 2.5 * toward) + l.amb * 0.6;
  var rgb = env * F + glint + haze * lit * 0.35 + vec3f(0.05, 0.04, 0.02) * bugs * (l.amb + l.sun * sh * 0.2);
  // The spots scatter forward: they glow round the sun, and are faint grey otherwise.
  let fwd = max(dot(V, Ls), 0.0);
  rgb += spots * (l.amb * 0.02 + l.sun * sh * (0.003 + 0.06 * pow(fwd, 6.0) + 0.5 * pow(fwd, 60.0)));
  var trans = (1.0 - F) * (1.0 - haze) * (1.0 - bugs * 0.9) * 0.93;
  // The Raptor's canopy carries a thin metal-oxide coating: seen from outside it mirrors the sky in gold and is darker to look through.
  if (kind() == 4u && !in_cabin) {
    rgb += env * (0.09 + 0.25 * F) * vec3f(1.0, 0.72, 0.34) + (l.amb + l.sun * sh * 0.08) * vec3f(0.036, 0.0215, 0.005);
    trans *= mix(0.50, 0.74, ndv);
  }
  // The Robin's canopy is smoked perspex: from outside it reads as glass, not as an
  // open cockpit. Both faces of the sheet reflect; the cabin behind is dim through it.
  if (kind() == 8u && !in_cabin) {
    rgb += env * (0.035 + 0.55 * F * (1.0 - F));
    trans *= mix(0.45, 0.66, ndv);
  }
  // The Archer's is lightly tinted acrylic: the same, a little clearer.
  if (kind() == 17u && !in_cabin) {
    rgb += env * (0.030 + 0.50 * F * (1.0 - F));
    trans *= mix(0.42, 0.68, ndv);
  }
  // The Bonanza's is tinted a pale blue-green ([P1] and [P3] in bonanza/mod.rs).
  if (kind() == 10u && !in_cabin) {
    rgb += env * (0.030 + 0.50 * F * (1.0 - F)) * vec3f(0.80, 1.0, 1.0);
    trans *= mix(0.36, 0.60, ndv);
  }
  // The Hercules's thick laminated panes: dark from outside, mirroring the sky.
  if (kind() == 11u && !in_cabin) {
    rgb += env * (0.030 + 0.50 * F * (1.0 - F));
    trans *= mix(0.22, 0.40, ndv);
  }
  // Concorde's visor and windscreen: thick laminated panes, dark and faintly bronze from outside.
  if (KIND == 6u && !in_cabin) {
    rgb += env * (0.030 + 0.50 * F * (1.0 - F)) * vec3f(1.0, 0.95, 0.86);
    trans *= mix(0.25, 0.48, ndv);
  }
  // Hairline scratches from years of wiping, fixed in the plastic. Each one
  // scatters sunlight only when it lies across the line to the sun, so the
  // lit ones ring the sun and slide round as the head moves.
  let face = dot(V, Ls);
  if (face > 0.2 && !lowq) {
    let dv = V - Ls;
    let d2 = vec2f(dot(dv, normalize((O.model * vec4f(tb, 0.0)).xyz)), dot(dv, normalize((O.model * vec4f(bb, 0.0)).xyz)));
    let dn = d2 / max(length(d2), 1e-5);
    let cs = 0.014;
    let cell = floor(g2 / cs);
    let w = max(px * 0.7, 0.00005);
    var sc = 0.0;
    for (var j = -1; j <= 1; j++) { for (var i = -1; i <= 1; i++) {
      let c = cell + vec2f(f32(i), f32(j));
      if (hash2(c) > 0.85) { continue; }
      // Mostly the circular strokes of a polishing cloth, some random.
      let o = (c + vec2f(hash2(c + 3.1), hash2(c + 5.7))) * cs;
      let swirl = normalize(vec2f(-(o.y - 0.4), o.x + 0.1) + vec2f(1e-4));
      let ra = hash2(c + 17.3) * 3.14159;
      let sd = normalize(mix(vec2f(cos(ra), sin(ra)), swirl, step(0.35, hash2(c + 2.9))));
      let len = cs * (0.8 + 2.2 * hash2(c + 9.2));
      let q = g2 - o;
      let along = dot(q, sd);
      let across = abs(q.x * sd.y - q.y * sd.x);
      let ln = (1.0 - smoothstep(w * 0.5, w * 1.5, across)) * (1.0 - smoothstep(len * 0.3, len * 0.5, abs(along)));
      let m = 1.0 - abs(dot(sd, dn));
      sc = max(sc, ln * pow(m, 14.0) * (0.25 + 0.75 * hash2(c + 1.7)));
    } }
    sc *= sqrt(min(1.0, 0.00015 / w));
    rgb += l.sun * sh * sc * (0.015 + 0.6 * pow(face, 18.0) + 12.0 * pow(face, 120.0)) * 1.6;
    // The ones too fine to see one by one, and the smears a rag leaves: a
    // milky, blotchy glare round the sun.
    let smear = 0.35 + 1.3 * smoothstep(0.3, 0.8, n1.g) + 0.5 * n2.b;
    rgb += l.sun * sh * smear * (0.002 + 0.03 * pow(face, 24.0) + 0.12 * pow(face, 400.0)) * 0.5;
  }
  if (L.z < -0.95 && kind() == 0u) {
    // Engine oil blown back over the windshield: a brown film, thickest low
    // down, drawn up and back by the airflow into streaks.
    let oil = O.dmg2.x;
    if (oil > 0.0) {
      let st = nz(vec3f(L.x * 14.0, L.y * 2.2 - L.z * 1.6, 0.3));
      let low = 1.0 - clamp((L.y - 0.05) / 0.8, 0.0, 1.0);
      let film = clamp((st.r * 0.7 + st.g * 0.45 + low * 0.7 - 1.05 + oil * 1.1) * 2.5, 0.0, 1.0) * smoothstep(0.0, 0.15, oil);
      rgb += vec3f(0.22, 0.13, 0.05) * film * (l.amb * 0.8 + l.sun * sh * 0.25 + l.sun * toward * 0.6);
      trans *= 1.0 - film * 0.92;
    }
    // A crack: radial spokes with rings between, scattering the light.
    let size = O.dmg2.w;
    if (size > 0.0) {
      let q = vec2f(L.z, L.y) - O.dmg2.yz;
      let r = length(q);
      if (r < size * 1.05) {
        let th = atan2(q.y, q.x);
        let k = round(th / 0.8976);
        let ak = k * 0.8976 + 0.25 * sin(k * 4.7) + 0.35 * (nz(vec3f(r * 5.0, k * 0.3, 0.7)).r - 0.5);
        let spoke = (1.0 - smoothstep(0.0, px * 1.5 + 0.0012, abs(sin(th - ak)) * r)) * step(r, size * (0.75 + 0.25 * nz(vec3f(k, 0.2, 0.4)).g));
        let ring = (1.0 - smoothstep(0.0, px * 1.5 + 0.001, abs(fract(r / (size * 0.28) + 0.3 * nz(vec3f(th, 0.5, 0.1)).r) - 0.5) * size * 0.28)) * step(r, size * 0.7) * step(size * 0.08, r);
        let web = max(spoke, ring * 0.7) * (1.0 - smoothstep(size * 0.6, size, r)) + (1.0 - smoothstep(0.0, size * 0.1, r)) * 0.6;
        rgb += web * (l.amb * 0.9 + l.sun * sh * (0.08 + 0.5 * toward));
        trans *= 1.0 - web * 0.7;
      }
    }
  }
  if (in_cabin) {
    // From inside, the glass replaces what is behind it: the view out, bent
    // by the acrylic and tinted by it (darker in a band along the top of the
    // windshield). Whatever lies in front of the glass is not bent.
    var tint = vec3f(0.95, 0.98, 0.965);
    if (wind && L.z < -0.95 && kind() == 0u) { tint *= mix(vec3f(1.0), vec3f(0.62, 0.72, 0.69), smoothstep(0.64, 0.77, L.y)); }
    // The 747's laminated, electrically heated glass: a faint green-blue, deeper toward the frame.
    if (kind() == 1u) { tint = mix(vec3f(0.93, 0.965, 0.955), vec3f(0.80, 0.88, 0.86), 1.0 - smoothstep(0.0, 0.05, -d)); }
    // The Hornet's stretched acrylic canopy: a faint warm tint.
    if (fighter()) { tint = vec3f(0.95, 0.95, 0.91); }
    // (The Raptor's coated one: amber.)
    if (kind() == 4u) { tint = vec3f(0.96, 0.91, 0.78); }
    // (Concorde's is laminated and heated like the 747's.)
    if (kind() == 6u || kind() == 9u || kind() == 11u || kind() == 12u || kind() == 13u || kind() == 15u) { tint = vec3f(0.93, 0.965, 0.955); }
    // (The Huey's roof windows: green plexiglass against the sun.)
    if (uh1_roof(in.L)) { tint = vec3f(0.30, 0.62, 0.42); }
    let edge = 1.0 - smoothstep(0.0, 0.08, -d);
    let curve = select(0.0, smoothstep(0.12, 0.45, abs(in.Nl.x)), wind);
    // (The 747's laminated glass is far flatter than formed acrylic: a faint waviness only.)
    let bend = select(glass_bend(g2, edge, curve), glass_bend(g2 * 0.6, 0.0, 0.0) * 0.18, kind() == 1u || kind() == 6u || kind() == 9u || kind() == 11u || kind() == 12u || kind() == 13u || kind() == 15u);
    let dw = (O.model * vec4f(tb * bend.x + bb * bend.y, 0.0)).xyz;
    var seen = textureLoad(t_scene, vec2i(in.clip.xy), 0).rgb;
    let cp = G.view_proj * vec4f(V + dw, 0.0);
    if (cp.w > 1e-4) {
      let uv = vec2f(0.5 + 0.5 * cp.x / cp.w, 0.5 - 0.5 * cp.y / cp.w);
      let q = vec2i(clamp(uv * G.screen.xy, vec2f(0.0), G.screen.xy - 1.0));
      if (textureLoad(t_gdepth, q, 0) <= in.clip.z) { seen = textureSampleLevel(t_scene, s_clamp, uv, 0.0).rgb; }
    }
    // The Hornet's canopy runs on down inside the sills, in front of the
    // consoles: no rain where the tub's own parts are what lies behind it.
    var skirt = false;
    if (kind() == 2u && (G.start.y > 0.0 || G.start.z > 0.002)) {
      let uvp = in.clip.xy * G.screen.zw;
      let pb = G.inv_view_proj * vec4f(uvp.x * 2.0 - 1.0, 1.0 - uvp.y * 2.0, textureLoad(t_gdepth, vec2i(in.clip.xy), 0), 1.0);
      let lb = ml * (pb.xyz / pb.w - O.model[3].xyz);
      skirt = abs(lb.x) < 0.6 && lb.z > -6.2 && lb.z < -3.1 && lb.y > 0.0 && lb.y < in.L.y;
    }
    if ((G.start.y > 0.0 || G.start.z > 0.002) && !skirt) {
      // Rain on the outside (rain_water). Its axes: those of the spots, and
      // on the Hornet's one-piece canopy both sets, blended where they meet.
      let nl = normalize(in.Nl);
      // Copied to a plain vec3 first: naga's Metal output for mat3 * -packed vec3 does not compile.
      let upn: vec3<f32> = l.upn;
      let down = ml * -upn;
      let gt = length(down - nl * dot(down, nl));
      let edge_r = select(1.0 - smoothstep(0.0, 0.05, -d), 0.0, kind() == 2u);
      let side_w = smoothstep(0.42, 0.58, abs(nl.x));
      var wa = Water(0.0, vec2f(0.0), 0.0, 0.0);
      var ws = Water(0.0, vec2f(0.0), 0.0, 0.0);
      let tw = vec3f(1.0, 0.0, 0.0);
      let bw = vec3f(0.0, 0.454, 0.891);
      let ts = vec3f(0.0, 0.0, 1.0);
      let bs = vec3f(0.0, 1.0, 0.0);
      // The airflow over the glass: straight back, along it.
      let f3 = vec3f(0.0, 0.0, 1.0) - nl * nl.z;
      let fw = vec2f(dot(f3, tw), dot(f3, bw));
      let fs = vec2f(dot(f3, ts), dot(f3, bs));
      // Axes about the middle of the cockpit glass, so the turn of the flow
      // over curved glass bends the streams rather than shearing them apart.
      var lr = L - vec3f(0.0, 0.4, -1.3);
      if (kind() == 1u) { lr = L - vec3f(0.0, 4.0, -26.5); }
      if (kind() == 11u) { lr = L - vec3f(0.0, 0.55, -9.3); } // C-130
      if (kind() == 15u) { lr = L - vec3f(0.0, 1.5, -31.3); } // A380
      if (kind() == 2u) { lr = L - vec3f(0.0, 1.0, -4.6); }
      if (side_w < 1.0) { wa = rain_water(vec2f(dot(lr, tw), dot(lr, bw)), select(vec2f(0.0, 1.0), normalize(fw), length(fw) > 0.05), gt, edge_r, px); }
      if (side_w > 0.0) { ws = rain_water(vec2f(dot(lr, ts), dot(lr, bs)), select(vec2f(1.0, 0.0), normalize(fs), length(fs) > 0.05), gt, edge_r, px); }
      // Slopes into the body frame, then the world.
      var gl = wa.g.x * tw + wa.g.y * bw;
      var wc = wa.cov;
      var wf = wa.f;
      if (side_w > 0.0) {
        let gs = ws.g.x * ts + ws.g.y * bs;
        let pick = ws.h * side_w > wa.h * (1.0 - side_w);
        gl = select(select(gl, gs, pick), gs, side_w >= 1.0);
        wc = mix(wa.cov, ws.cov, side_w);
        wf = mix(wa.f, ws.f, side_w);
      }
      let wv = max(wc, wf);
      if (wv > 0.0) {
        let nout = -N;
        var gw = (O.model * vec4f(gl, 0.0)).xyz;
        gw -= nout * dot(gw, nout);
        let nd = normalize(nout - gw);
        // Through the glass into the water (the flat sheet only bends the
        // ray once, air to water), then out through the drop's curved face.
        let vw = refract(V, N, 1.0 / 1.333);
        let vo = refract(vw, -nd, 1.333);
        let night = night_at(l.upn);
        // Bent back inside: the dim cabin and its lights.
        let inner = env + l.amb * 0.05 + vec3f(1.0, 0.62, 0.38) * G.sun_dir.w * 0.0025 * night * 0.12;
        // Drops are not perfect lenses: each also scatters some of the light
        // round it, most at its rim, so bright lights gather a halo of lit drops.
        var near = vec3f(0.0);
        let a0 = hash2(in.clip.xy) * 6.2831853;
        for (var i = 0; i < 8; i++) {
          let ang = a0 + f32(i) * 2.3999632;
          let rad = select(9.0, 30.0, i >= 4) * (G.screen.x / 1600.0);
          let uv = (in.clip.xy + vec2f(cos(ang), sin(ang)) * rad) * G.screen.zw;
          near += textureSampleLevel(t_scene, s_clamp, uv, 0.0).rgb;
        }
        near *= 0.125;
        var thru = inner + near * 0.3;
        if (dot(vo, vo) > 0.5) {
          let ct = max(dot(vo, nd), 0.0);
          let fr = 0.02 + 0.98 * pow(1.0 - ct, 5.0);
          // The lensed view out: whatever lies that way on screen beyond
          // the glass, else the sky or the ground.
          // (Under a storm that sky is its dark base: the clear sky's blue
          // lit every runner and bead up as a bright cyan hairline.)
          var look = (env_reflect(in.P, vo, l.upn, false) + l.sun * sh * pow(max(dot(vo, Ls), 0.0), 3000.0) * 0.5) * (1.0 - 0.85 * G.stormfx.w);
          let cq = G.view_proj * vec4f(vo, 0.0);
          if (cq.w > 1e-4) {
            let uv = vec2f(0.5 + 0.5 * cq.x / cq.w, 0.5 - 0.5 * cq.y / cq.w);
            if (all(uv > vec2f(0.0)) && all(uv < vec2f(1.0))) {
              let q = vec2i(uv * G.screen.xy);
              if (textureLoad(t_gdepth, q, 0) <= in.clip.z) { look = textureSampleLevel(t_scene, s_clamp, uv, 0.0).rgb; }
            }
          }
          // Light scattered through the drops toward the sun.
          look += l.sun * sh * pow(max(dot(vo, Ls), 0.0), 300.0) * 0.004;
          thru = look * (1.0 - fr) + (inner + near * 0.3) * fr + near * 0.05;
        }
        rgb *= 1.0 - 0.5 * wc;
        seen = mix(seen, thru, wv);
      }
    }
    return vec4f((rgb + seen * trans * tint) * cov, cov);
  }
  // (Seen from outside by day an airliner's flight deck is dark beside the
  // sky; here it is lit as brightly as the skin round it, so through the
  // A350's thick, tinted, heated windshield it showed up grey and busy: let
  // less of it through, and the glass reads dark, mirroring the sky.)
  if (kind() == 12u || (kind() == 13u && !in_cabin)) { trans *= 0.35; }
  // (The Huey's green roof windows, from outside.)
  if (uh1_roof(in.L)) {
    trans *= 0.45;
    rgb += (l.amb + l.sun * 0.10 * sh) * vec3f(0.012, 0.130, 0.050);
  }
  let alpha = 1.0 - trans;
  return vec4f(rgb * cov, alpha * cov);
}

// ---------------------------------------------------------------- the 747 (aircraft/b747)
// Body frame: the origin 31.6 m behind the nose (d = L.z + 31.6), 5.0 m above the ground.

fn sd_box2(p: vec2f, b: vec4f) -> f32 {
  let c = vec2f((b.x + b.y) * 0.5, (b.z + b.w) * 0.5);
  let h = vec2f((b.y - b.x) * 0.5, (b.w - b.z) * 0.5);
  let q = abs(p - c) - h;
  return length(max(q, vec2f(0.0))) + min(max(q.x, q.y), 0.0);
}
fn sd_rbox(p: vec2f, h: vec2f, r: f32) -> f32 {
  let q = abs(p) - h + vec2f(r);
  return length(max(q, vec2f(0.0))) + min(max(q.x, q.y), 0.0) - r;
}
// The flight deck windows; matches b747::window (the outlines are explained there).
// The windshield in the front view (|x|, y), cut off behind by the post to the
// No. 2 window; the side windows in the side view (d, y); all less 5 cm corners.
fn window747(p: vec3f) -> f32 {
  let d = p.z + 31.6;
  if (d < 3.9 || d > 6.7 || p.y < 2.0) { return 1.0; }
  let ws = array<vec2f, 5>(vec2f(0.12, 3.34), vec2f(1.60, 3.34), vec2f(1.30, 3.76), vec2f(0.12, 3.76), vec2f(0.0));
  let post = (d - 5.22 - 0.59 * (p.y - 3.30)) / sqrt(1.0 + 0.59 * 0.59);
  var best = max(sd_poly(vec2f(abs(p.x), p.y), ws, 4) - 0.05, post);
  let q = vec2f(d, p.y);
  best = min(best, sd_poly(q, array<vec2f, 5>(vec2f(5.399, 3.37), vec2f(5.75, 3.37), vec2f(5.75, 3.76), vec2f(5.629, 3.76), vec2f(0.0)), 4) - 0.05);
  best = min(best, sd_poly(q, array<vec2f, 5>(vec2f(5.92, 3.30), vec2f(6.31, 3.30), vec2f(6.31, 3.76), vec2f(5.92, 3.76), vec2f(0.0)), 4) - 0.05);
  return best;
}
// The gear wells; matches b747::well.
fn well747(p: vec3f) -> f32 {
  if (p.y > -1.2) { return 1.0; }
  let q = vec2f(p.z, abs(p.x));
  var d = sd_box2(q, vec4f(-27.35, -22.95, -0.78, 0.78));
  d = min(d, sd_box2(q, vec4f(-0.95, 0.45, 1.15, 4.0)));
  d = min(d, sd_box2(q, vec4f(0.15, 3.05, 1.05, 2.8)));
  d = min(d, sd_box2(q, vec4f(3.0, 5.75, 1.6, 2.24)));
  d = min(d, seg_d(q, vec2f(0.85, 5.75), vec2f(-0.30, 2.75)) - 0.36);
  return d + 0.005;
}
// ---------------------------------------------------------------- C-130 (kind 10)
// C-130: its frame (c130::dims ZN, YG: the drawing's nose and ground), the
// flight deck windows (dims::WINDOWS: view 0 front (|x|, h) gated by d,
// 1 side (d, h) gated by |x|, 2 top (d, |x|) gated by h; WIN_R) and the
// flight deck envelope (dims DECK_*: |x|, floor y, forward z, aft z; ceiling
// y). Keep in step with c130/dims.rs (its test `shader_matches` checks).
const C130_ZN = 12.1;
const C130_YG = 2.7;
const C130_WIN_R = 0.035;
const C130_WINP = array<vec4f, 22>(
  vec4f(-0.25, 3.4, 0.25, 3.4), vec4f(0.25, 4.03, -0.25, 4.03),
  vec4f(0.36, 3.4, 0.74, 3.41), vec4f(0.67, 3.98, 0.36, 4.02),
  vec4f(0.85, 3.42, 1.16, 3.42), vec4f(1.08, 3.82, 0.78, 3.94),
  vec4f(0.6, 3.07, 0.92, 3.07), vec4f(0.88, 3.31, 0.66, 3.31),
  vec4f(2.7, 4.05, 2.92, 4.05), vec4f(2.94, 4.23, 2.82, 4.22),
  vec4f(3.01, 4.02, 3.29, 4.02), vec4f(3.29, 4.24, 3.03, 4.24),
  vec4f(3.38, 4.02, 3.68, 4.02), vec4f(3.68, 4.24, 3.38, 4.24),
  vec4f(2.74, 3.47, 3.12, 3.47), vec4f(3.12, 3.88, 2.8, 3.88),
  vec4f(3.21, 3.47, 3.68, 3.47), vec4f(3.68, 3.88, 3.21, 3.88),
  vec4f(2.16, 2.5, 2.39, 2.49), vec4f(2.39, 3.08, 2.16, 3.09),
  vec4f(2.49, 2.49, 2.81, 2.48), vec4f(2.81, 3.08, 2.49, 3.08)
);
const C130_WINK = array<vec4f, 11>(
  vec4f(0.0, 1.55, 2.7, 0.0),
  vec4f(0.0, 1.55, 2.7, 0.0),
  vec4f(0.0, 1.55, 2.7, 0.0),
  vec4f(0.0, 1.55, 2.7, 0.0),
  vec4f(1.0, 0.6, 0.0, 0.0),
  vec4f(1.0, 0.7, 0.0, 0.0),
  vec4f(1.0, 0.7, 0.0, 0.0),
  vec4f(1.0, 1.0, 0.0, 0.0),
  vec4f(1.0, 1.0, 0.0, 0.0),
  vec4f(1.0, 0.5, 0.0, 0.0),
  vec4f(1.0, 0.5, 0.0, 0.0)
);
const C130_DECK = vec4f(1.95, -0.2, -10.36, -5.15);
const C130_DECK_TOP = 1.9;
// C-130: the flight deck windows; matches c130::dims::window.
fn window_c130(p: vec3f) -> f32 {
  let d = p.z + C130_ZN;
  let h = p.y + C130_YG;
  let ax = abs(p.x);
  if (d < 1.5 || d > 4.0 || h < 1.3) { return 1.0; }
  var best = 1.0;
  for (var i = 0; i < 11; i++) {
    let k = C130_WINK[i];
    var q = vec2f(d, ax);
    var on = h > k.y;
    if (k.x < 0.5) { q = vec2f(ax, h); on = d >= k.y && d <= k.z; }
    else if (k.x < 1.5) { q = vec2f(d, h); on = ax > k.y; }
    if (on) {
      let a = C130_WINP[2 * i];
      let b = C130_WINP[2 * i + 1];
      best = min(best, sd_poly(q, quad(a.xy, a.zw, b.xy, b.zw), 4) - C130_WIN_R);
    }
  }
  return best;
}
// C-130: the gear wells' openings (nose; main, in the sponsons); matches c130::dims::well.
fn well_c130(p: vec3f) -> f32 {
  var d = 1.0;
  if (p.y < -1.4) { d = min(d, sd_box2(vec2f(p.z, p.x), vec4f(-10.12, -8.02, -0.45, 0.45))); }
  if (p.y < -1.6) { d = min(d, sd_box2(vec2f(p.z, abs(p.x)), vec4f(-0.415, 2.735, 1.66, 2.52))); }
  return d + 0.005;
}
// ---------------------------------------------------------------- C-130 paint, surface detail, weather
// The schemes (c130::paint::LIVERIES, style in PT.a.w; see there for what
// is real and what is made up): 0 the USAF's overall AMC grey with
// low-visibility markings, 1 European One camouflage, 2 Orivante Cargo
// (fictional), 3 a high-visibility rescue scheme (fictional). Everything
// here is keyed on the body-frame position L, not the mesh's uvs, through
// these copies of c130::dims (each named after the Rust constant; checked by
// c130::paint's test `shader_mirrors_dims`). d: distance back from the
// nose, h: height above the ground (as in dims.rs).
const C130P_D = vec4f(1.75, 6.95, 19.45, 29.79);        // dims D_RADOME, D_DECK, D_RAMP, D_TAIL
const C130P_RADOME = vec3f(2.45, 1.4, 3.05);             // dims RADOME_JOINT
const C130P_FUSE_H = vec3f(4.68, 2.42, 0.55);            // dims FUSE_TOP_H, FUSE_MID_H, FUSE_BOT_H
const C130P_FUSE_HALF_W = 2.16;                          // dims FUSE_HALF_W
const C130P_WING = vec4f(10.8808, 4.8768, 2.54, 20.205); // dims LE0_D, CR, CT, SPAN
const C130P_TAPER_X = 5.588;
const C130P_WING_ROOT = vec3f(2.16, 4.46, 0.043661);    // dims WING_ROOT_X, WING_ROOT_H, DIHEDRAL
const C130P_FLAPS = vec4f(2.25, 13.55, 0.7, 0.75);      // dims FLAP_IB[0], FLAP_OB[1], XF_FLAP, XF_AIL
const C130P_AILERON = vec2f(13.65, 19.7);               // dims AILERON
const C130P_ENG0 = vec3f(4.98, 3.8, 8.47);              // dims ENG[0]: span station, height, propeller plane d
const C130P_ENG1 = vec3f(10.3, 4.03, 8.65);             // dims ENG[1]
const C130P_NAC = vec2f(0.66, 0.95);                    // dims NAC_R, SPINNER_L
const C130P_EXHAUST = vec4f(0.5, 0.42, 12.15, 12.3);    // dims EXHAUST_OFF (out, up), EXHAUST_D (inboard, outboard)
const C130P_EXT_TANK = vec4f(7.64, 3.15, 9.4, 7.6);      // dims EXT_TANK: span station, height, nose d, length
const C130P_STAB = vec4f(24.65688, 27.3253, 29.3, 29.05);    // dims STAB_LE (root, tip), STAB_TE (root, tip)
const C130P_STAB_SH = vec2f(8.025, 4.0);                // dims STAB_SPAN, STAB_H
const C130P_FIN = vec4f(22.2, 26.7704, 28.55, 28.65);      // dims FIN_LE (root, tip), FIN_TE (root, tip)
const C130P_FIN_H = vec3f(4.1, 7.56, 0.66);             // dims FIN_ROOT_H, FIN_H, RUDDER_HINGE
const C130P_CREW_DOOR = vec4f(5.3, 6.2, 0.95, 2.7);     // dims CREW_DOOR (d0, d1, h0, h1), left side
const C130P_PARA_DOOR = vec4f(17.75, 18.75, 1.1, 3.05); // dims PARA_DOOR, both sides
const C130P_RAMP = vec4f(19.45, 22.5, 26.0, 1.6);       // dims D_RAMP, RAMP_TIP_D, AFT_DOOR_END_D, RAMP_HALF_W
const C130P_SPON = vec4f(8.7, 17.3, 2.66, 2.7);         // dims SPON_D, SPON_XO, SPON_TOP_H
const C130P_GEAR = vec4f(2.17, 0.24, 0.508, 0.33);      // dims TRACK / 2, NOSE_WHEEL_X, MAIN_TYRE_W, NOSE_TYRE_W
// The skin's circumferential butt joints (d) [est, from photographs and the
// 20 in frame pitch], except the radome's (D_RADOME: the first, which
// follows the joint's curve, c130_joint), FS 245 (D_DECK) and the ramp
// hinge, FS 737 (D_RAMP); the overhead escape hatches (d) [est]; the
// fuselage's lap joints (angle round the section from the crown) [est].
const C130P_BUTTS = array<f32, 11>(1.75, 4.2, 6.95, 10.0, 13.05, 16.1, 19.45, 21.6, 24.0, 26.4, 28.5);
const C130P_HATCH = vec3f(5.6, 9.3, 17.9);
const C130P_LAPS = vec4f(0.42, 1.15, 1.95, 2.62);
// The paints when no scheme was sent (another type's uniform): AMC grey.
const C130_AMC = vec3f(0.138, 0.15, 0.159);
const C130_GUNSHIP = vec3f(0.076, 0.089, 0.093);
const C130_INK = vec3f(0.014);

// Chord, leading edge (d) and the chord line's height (h) at span station x
// and chord fraction f (dims chord, le_d, wing_sect: 2°30' of dihedral
// outboard of the root, 3° of incidence washing out to the tip).
fn c130_outer(x: f32) -> f32 { return sat((abs(x) - C130P_TAPER_X) / (C130P_WING.w - C130P_TAPER_X)); }
fn c130_chord(x: f32) -> f32 { return C130P_WING.y - (C130P_WING.y - C130P_WING.z) * c130_outer(x); }
fn c130_le(x: f32) -> f32 { return C130P_WING.x + 0.25 * (C130P_WING.y - c130_chord(x)); }
fn c130_wing_h(x: f32, f: f32) -> f32 {
  let ax = abs(x);
  let ym = C130P_WING_ROOT.y + C130P_WING_ROOT.z * max(ax - C130P_TAPER_X, 0.0);
  let inc = radians(3.0 * (1.0 - c130_outer(ax)));
  return ym + sin(inc) * c130_chord(ax) * (0.5 - f);
}
// Height of the fuselage section's widest point along it (dims FUSE's mid
// column: the nose's, the constant section's, the tail cone sweeping up).
fn c130_mid_h(d: f32) -> f32 { return 2.21 + 0.21 * smoothstep(0.0, 6.5, d) + max(d - C130P_D.z, 0.0) * 0.134; }
// Which part a point is on: 0 the fuselage (with the sponsons, radome, ramp
// and doors), 1 a wing (flaps, ailerons, pylons), 2 a nacelle or external
// tank, 3 the fin and rudder, 4 the tailplane and elevators.
fn c130_part(L: vec3f, pt: u32) -> u32 {
  let d = L.z + C130_ZN;
  let h = L.y + C130_YG;
  let ax = abs(L.x);
  // (A cowling pattern out on the wing is a nacelle's too.)
  if (pt == P_NACELLE || (pt == P_COWL && ax > C130P_FUSE_HALF_W + 0.5)) { return 2u; }
  if (pt == P_WING) { return 1u; }
  if (pt == P_TAIL || pt == P_CTRL) {
    if (d > C130P_FIN.x - 0.5 && h > C130P_FIN_H.x - 0.3) { return select(4u, 3u, ax < 0.6 && h > C130P_FIN_H.x + 0.02); }
    if (pt == P_CTRL && d < C130P_RAMP.x - 0.5) { return 1u; }
    if (pt == P_TAIL) { return 4u; }
    return 0u;
  }
  // (Unpatterned paint: the tanks' pylons under the wing; the radome.)
  if (ax > C130P_FUSE_HALF_W + 0.8 && h > 2.8) { return 1u; }
  return 0u;
}
// The upper surface of a wing (above its chord line).
fn c130_upper(L: vec3f) -> bool {
  let ax = abs(L.x);
  let f = (L.z + C130_ZN - c130_le(ax)) / c130_chord(ax);
  return L.y + C130_YG > c130_wing_h(ax, f);
}
// A five-pointed star of point radius r, point up (iq's sdStar5).
fn c130_star(p0: vec2f, r: f32) -> f32 {
  let k1 = vec2f(0.809016994, -0.587785252);
  let k2 = vec2f(-k1.x, k1.y);
  var p = vec2f(abs(p0.x), p0.y);
  p -= 2.0 * max(dot(k1, p), 0.0) * k1;
  p -= 2.0 * max(dot(k2, p), 0.0) * k2;
  p.x = abs(p.x);
  p.y -= r;
  let ba = 0.382 * vec2f(-k1.y, k1.x) - vec2f(0.0, 1.0);
  let t = clamp(dot(p, ba) / dot(ba, ba), 0.0, r);
  return length(p - ba * t) * sign(p.y * ba.x - p.x * ba.y);
}
// The USAF star and bar, its disc of radius R centred on q = 0, the star's
// point to +q.y; the bars a disc's radius either side, half as tall, their
// tops level with the star's upper arms. (x: disc and bars, y: the star.)
fn c130_insignia(q: vec2f, R: f32) -> vec2f {
  let bars = sd_box2(q, vec4f(-2.0 * R, 2.0 * R, -0.191 * R, 0.309 * R));
  return vec2f(min(length(q) - R, bars), c130_star(q, R));
}
// Where the schemes put it: on the aft fuselage behind the paratroop doors,
// and on the upper left and lower right wing outboard of the engines (seen
// from above / below, the star's point forward). Signed distances, or 1e3.
fn c130_insignia_at(L: vec3f, part: u32) -> vec2f {
  let d = L.z + C130_ZN;
  let h = L.y + C130_YG;
  let ax = abs(L.x);
  if (part == 0u && ax > 1.0 && abs(d - 20.0) < 1.2 && abs(h - 2.85) < 0.6) { return c130_insignia(vec2f(d - 20.0, h - 2.85), 0.42); }
  if (part == 1u && abs(ax - 15.6) < 1.7) {
    let dc = c130_le(15.6) + 0.45 * c130_chord(15.6);
    if (c130_upper(L) == (L.x < 0.0)) { return c130_insignia(vec2f(ax - 15.6, dc - d), 0.7); }
  }
  return vec2f(1e3);
}
// The radome (forward of its joint), the flat black anti-glare panel on the
// nose ahead of the windshield, and a line on the fuselage's sides in the
// inboard propellers' plane: coverage.
// How far aft of the radome's joint (d) a point at height h is (dims
// radome_joint_d: upright, then curving forward over the top).
fn c130_joint(d: f32, h: f32) -> f32 {
  let u = sat((h - C130P_RADOME.x) / (C130P_RADOME.z - C130P_RADOME.x));
  return d - (C130P_D.x - (C130P_D.x - C130P_RADOME.y) * u * u);
}
fn c130_radome(d: f32, h: f32, aa: f32) -> f32 { return smoothstep(aa, -aa, c130_joint(d, h)); }
// (From the radome's joint up to the windshield's top frame, out to its
// corner panes: dims WINDOWS[0..2], about 4.04 m high and 1.2 m out.)
fn c130_antiglare(d: f32, h: f32, ax: f32, aa: f32) -> f32 {
  let e = max(max(3.0 - h, max(h - 4.1, ax - 1.25 + max(h - 3.75, 0.0) * 0.8)), max(-c130_joint(d, h), d - 2.7));
  return smoothstep(aa, -aa, e);
}
fn c130_prop_line(d: f32, h: f32, ax: f32, aa: f32) -> f32 {
  return smoothstep(aa, -aa, abs(d - C130P_ENG0.z) - 0.05) * step(1.0, ax) * step(1.25, h) * step(h, 3.95);
}
// Black walkway lines on top of the wing between the fuselage and the outboard engine [est].
fn c130_walkway(L: vec3f, aa: f32) -> f32 {
  let ax = abs(L.x);
  if (ax < C130P_WING_ROOT.x + 0.15 || ax > 9.6 || !c130_upper(L)) { return 0.0; }
  let c = c130_chord(ax);
  let x = L.z + C130_ZN - c130_le(ax);
  return sat(aline(x - 0.17 * c, 0.02, aa) + aline(x - 0.58 * c, 0.02, aa));
}
// The scheme's title, on the fixed fin (a serial) or on the forward
// fuselage's sides (a name), reading nose-first on the left; only the flown
// type's (the uniform is shared). The name is centred 6.62 m back from the
// nose, 3.42 m up: behind the flight deck's side windows (to d 4.75), above
// the crew door (to h 2.70, C130P_CREW_DOOR) and the cheat line, ahead of the
// line in the inboard propellers' plane (C130P_ENG0.z, 8.47 m); hgt up to
// 0.5 m keeps a six-letter name, 0.34 m a fourteen-letter one, inside that.
fn c130_fin_title(L: vec3f, aa: f32) -> f32 {
  if (!livery_ours()) { return 0.0; }
  return title_ink(vec2f((25.3 - (L.z + C130_ZN)) * sign(L.x), L.y + C130_YG), vec2f(0.0, 6.3), 0.30, 0.2, aa);
}
fn c130_side_title(L: vec3f, aa: f32, hgt: f32) -> f32 {
  if (!livery_ours() || abs(L.x) < 1.5) { return 0.0; }
  return title_ink(vec2f((6.62 - (L.z + C130_ZN)) * sign(L.x), L.y + C130_YG), vec2f(0.0, 3.42), hgt, 0.3, aa);
}

fn livery_c130(L: vec3f, aa: f32, pt: u32) -> vec3f {
  let style = livery_style();
  let part = c130_part(L, pt);
  if (style == 1u) { return c130_euro1(L, aa, pt, part); }
  if (style == 2u) { return c130_cargo(L, aa, pt, part); }
  if (style == 3u) { return c130_rescue(L, aa, pt, part); }
  // AMC grey (also every C-130 not the flown type, which has no scheme sent).
  let sent = livery_ours() && dot(PT.a.rgb, vec3f(1.0)) > 0.0;
  let grey = select(C130_AMC, PT.a.rgb, sent);
  let dark = select(C130_GUNSHIP, PT.b.rgb, sent);
  let ink = select(C130_INK, PT.c.rgb, sent);
  let d = L.z + C130_ZN;
  let h = L.y + C130_YG;
  let ax = abs(L.x);
  var c = grey;
  let ins = c130_insignia_at(L, part);
  // (The low-visibility star and bar: outlines only, as on 84-0210 and 46707,
  // whose radomes are the skin's grey and which have no anti-glare panel.)
  c = mix(c, dark, sat(aline(ins.x, 0.022, aa) + aline(ins.y, 0.022, aa) * afill(ins.x, aa)));
  if (part == 0u) { c = mix(c, ink, c130_prop_line(d, h, ax, aa)); }
  if (part == 1u) { c = mix(c, ink, c130_walkway(L, aa)); }
  if (part == 3u && pt == P_TAIL) { c = mix(c, ink, c130_fin_title(L, aa)); }
  return c;
}

// European One: two greens and a grey in broad bands wrapping round the
// airframe, top and bottom alike (generated, not the real pattern drawings),
// black markings.
fn c130_euro1(L: vec3f, aa: f32, pt: u32, part: u32) -> vec3f {
  let sent = livery_ours();
  let g1 = select(vec3f(0.049, 0.073, 0.062), PT.a.rgb, sent);
  let g2 = select(vec3f(0.074, 0.078, 0.048), PT.b.rgb, sent);
  let gy = select(vec3f(0.061, 0.062, 0.071), PT.c.rgb, sent);
  let ink = select(C130_INK, PT.d.rgb, sent);
  let d = L.z + C130_ZN;
  let h = L.y + C130_YG;
  let ax = abs(L.x);
  let w = 1.2 * (nz(L * 0.21).r - 0.5);
  let f = sin(0.55 * L.z + 0.75 * L.y + 0.32 * L.x + w) + sin(0.4 * L.z - 0.65 * L.y - 0.47 * L.x + 1.9) + 0.6 * sin(0.25 * L.x - 0.85 * L.z + 0.55 * L.y + 4.1);
  // (Sprayed: the edges a few centimetres soft.)
  let e = 0.05 + aa;
  var c = mix(g1, g2, smoothstep(-0.5 - e, -0.5 + e, f));
  c = mix(c, gy, smoothstep(0.55 - e, 0.55 + e, f));
  let ins = c130_insignia_at(L, part);
  c = mix(c, ink, sat(aline(ins.x, 0.025, aa) + aline(ins.y, 0.025, aa) * afill(ins.x, aa)));
  if (part == 0u) { c = mix(c, ink, max(max(c130_radome(d, h, aa), c130_antiglare(d, h, ax, aa)), c130_prop_line(d, h, ax, aa))); }
  if (part == 1u) { c = mix(c, ink, c130_walkway(L, aa)); }
  if (part == 3u && pt == P_TAIL) { c = mix(c, ink, c130_fin_title(L, aa)); }
  return c;
}

// Orivante Cargo (fictional): white over light grey, a teal cheat line with a
// coral pinstripe over it sweeping up the tail cone, the teal fin with coral
// arcs, teal nacelles, grey wings and tailplane, the name on the forward
// fuselage; a red line in the propellers' plane.
fn c130_cargo(L: vec3f, aa: f32, pt: u32, part: u32) -> vec3f {
  let sent = livery_ours();
  let teal = select(vec3f(0.004, 0.10, 0.11), PT.a.rgb, sent);
  let coral = select(vec3f(0.80, 0.24, 0.10), PT.b.rgb, sent);
  let grey = select(vec3f(0.352, 0.366, 0.376), PT.c.rgb, sent);
  let white = select(WHITE_PAINT, PT.d.rgb, sent);
  let d = L.z + C130_ZN;
  let h = L.y + C130_YG;
  let ax = abs(L.x);
  if (part == 3u) {
    let r = length(vec2f(d - 18.0, h - 2.0));
    let arc = sat(smoothstep(aa, -aa, abs(r - 9.6) - 0.28) + smoothstep(aa, -aa, abs(r - 10.35) - 0.09));
    return mix(teal, coral, arc);
  }
  if (part == 1u || part == 4u) { return grey; }
  if (part == 2u) { return teal; }
  let rise = c130_mid_h(d) - C130P_FUSE_H.y;
  var c = mix(white, grey, smoothstep(1.85 + rise + aa, 1.85 + rise - aa, h));
  let taper = smoothstep(C130P_D.x, 3.2, d) * (1.0 - smoothstep(27.5, 29.3, d));
  let y0 = 2.85 + rise;
  c = mix(c, teal, smoothstep(aa, -aa, abs(h - y0) - 0.12 * taper));
  c = mix(c, coral, smoothstep(aa, -aa, abs(h - y0 - 0.2 * taper) - 0.028 * taper));
  c = mix(c, grey, c130_radome(d, h, aa));
  c = mix(c, C130_INK, c130_antiglare(d, h, ax, aa));
  c = mix(c, vec3f(0.42, 0.025, 0.02), c130_prop_line(d, h, ax, aa));
  return mix(c, teal, c130_side_title(L, aa, 0.34));
}

// Rescue (fictional): light grey; fluorescent red-orange on the top of the
// fin, the wing and tailplane tips and a band round the tail cone; a black
// radome and anti-glare panel; "RESCUE" on the forward fuselage.
fn c130_rescue(L: vec3f, aa: f32, pt: u32, part: u32) -> vec3f {
  let sent = livery_ours();
  let grey = select(vec3f(0.352, 0.366, 0.376), PT.a.rgb, sent);
  let orange = select(vec3f(0.871, 0.091, 0.017), PT.b.rgb, sent);
  let ink = select(C130_INK, PT.c.rgb, sent);
  let d = L.z + C130_ZN;
  let h = L.y + C130_YG;
  let ax = abs(L.x);
  if (part == 3u) { return mix(grey, orange, smoothstep(6.9 - aa, 6.9 + aa, h)); }
  if (part == 4u) { return mix(grey, orange, smoothstep(5.9 - aa, 5.9 + aa, ax)); }
  if (part == 1u) { return mix(mix(grey, orange, smoothstep(17.3 - aa, 17.3 + aa, ax)), ink, c130_walkway(L, aa)); }
  if (part == 2u) { return grey; }
  var c = mix(grey, orange, smoothstep(aa, -aa, abs(d - 21.2) - 0.75));
  c = mix(c, ink, max(max(c130_radome(d, h, aa), c130_antiglare(d, h, ax, aa)), c130_prop_line(d, h, ax, aa)));
  return mix(c, ink, c130_side_title(L, aa, 0.5));
}

// How glossy the paint is (roughness): the military schemes flat, the
// civil ones a polyurethane gloss; the anti-glare panel flattest.
fn sheen_c130(L: vec3f, pt: u32, aa: f32) -> f32 {
  let style = livery_style();
  var r = select(select(select(0.62, 0.7, style == 1u), 0.22, style == 2u), 0.32, style == 3u);
  if (c130_part(L, pt) == 0u) {
    let d = L.z + C130_ZN;
    if (style != 0u) { r = mix(r, 0.85, c130_antiglare(d, L.y + C130_YG, abs(L.x), aa)); }
  }
  return r;
}

// The C-130's weathering: soot from each T56's tailpipe (out of the
// nacelle's outboard side under the wing's lower skin, c130::dims EXHAUST_*)
// trailing back under the wing and the flaps (never on their upper
// surfaces), oil streaks under the nacelles, hydraulic grime and brake dust
// swept back from the main gear, grime along the ramp's hinge and the belly.
fn weather_c130(L: vec3f, N: vec3f, base: vec3f, belly: f32, n: vec4f) -> vec4f {
  var c = base;
  var rough = 0.08 * belly * n.b;
  let d = L.z + C130_ZN;
  let h = L.y + C130_YG;
  let ax = abs(L.x);
  let fine = nz(vec3f(L.x * 8.0, L.y * 8.0, L.z * 0.3)).g;
  let streak = nz(vec3f(L.x * 2.5, L.y * 2.5, L.z * 0.12)).r;
  for (var e = 0; e < 2; e++) {
    let eng = select(C130P_ENG0, C130P_ENG1, e == 1);
    let ex = eng.x + C130P_EXHAUST.x;
    let t = d - select(C130P_EXHAUST.z, C130P_EXHAUST.w, e == 1);
    if (t > -0.3 && t < 9.0 && abs(ax - ex) < 1.6 && h > eng.y + C130P_EXHAUST.y - 1.0 && !c130_upper(L)) {
      let tt = max(t, 0.0);
      let spread = 0.10 + 0.08 * tt;
      let k = exp(-pow((ax - ex - 0.04 * tt) / spread, 2.0)) * exp(-tt / 3.2) * smoothstep(-0.3, 0.05, t) * (0.5 + 0.7 * fine) * (0.7 + 0.5 * streak);
      c = mix(c, vec3f(0.028, 0.026, 0.024), sat(k * 0.85));
      rough += k * 0.15;
    }
    // Oil from the engine's breathers and drains, streaked back under the nacelle.
    let to = d - eng.z - 2.2;
    if (to > 0.0 && to < 7.0 && abs(ax - eng.x) < 0.7 && h < eng.y) {
      let k = exp(-pow((ax - eng.x) / (0.12 + 0.03 * to), 2.0)) * exp(-to / 3.0) * smoothstep(0.3, 0.8, streak) * (0.5 + 0.7 * fine);
      c = mix(c, c * vec3f(0.55, 0.48, 0.38), sat(k * 0.8));
    }
  }
  // Hydraulic fluid and brake dust from the main gear, back along the sponsons and the belly.
  if (h < 2.2 && d > C130P_SPON.x + 2.0 && d < C130P_RAMP.y) {
    let k = smoothstep(C130P_SPON.x + 2.0, 14.0, d) * (1.0 - smoothstep(18.0, C130P_RAMP.y, d)) * sat((2.2 - h) * 0.8) * smoothstep(0.4, 0.8, streak) * (0.5 + 0.6 * fine);
    c = mix(c, c * vec3f(0.62, 0.56, 0.48), sat(k * 0.55));
  }
  // The ramp's hinge and the belly's drains: a darker band of grime.
  if (h < C130P_FUSE_H.z + 0.6 && abs(d - C130P_D.z) < 1.2) { c *= 1.0 - 0.12 * smoothstep(1.2, 0.0, abs(d - C130P_D.z)) * (0.5 + 0.5 * fine); }
  // Rain has run down the fuselage's sides from the window frames and the wing root.
  if (ax > 1.5 && h > 1.0 && h < 4.0) {
    let run = nz(vec3f(L.z * 3.0, L.y * 0.12, L.x * 0.1)).r;
    c *= 1.0 - 0.04 * smoothstep(0.55, 0.85, run);
  }
  return vec4f(c, rough);
}

// The C-130's propeller blur (M_PROPDISC; the shared disc is a light
// two-blade propeller's): four broad 54H60 paddles, grey with their black
// root cuffs and black tips (engines.rs `propeller`: the same chord, pitch
// and colour bands), each ring as dense as the blades' share of it seen
// edge-on through their pitch, a slow four-fold shutter beat. r in metres
// from the hub (the disc's uv is 1 at the tip, dims PROP_R). The opacity
// scale is set by eye from renders: it shows about half the sky through
// mid-blade, a little more at the tips (a nominal 0.85 mid-blade, 0.6 at
// the tips, about halved on screen by the glass pass's blending).
fn propdisc_c130(in: VOut, lit: vec3f, px: f32) -> vec4f {
  let R = 2.0574;
  let r = length(in.uv) * R;
  if (r < 0.40 || r > R) { discard; }
  var c = mix(0.17, 0.50, smoothstep(0.45, 0.49, r)) - 0.045 * smoothstep(0.80, 1.00, r) - 0.035 * smoothstep(1.4, R, r);
  let q = clamp((r - (R - 0.07)) / 0.07, 0.0, 1.0);
  c *= 0.80 + 0.20 * sqrt(max(1.0 - q * q, 0.0));
  let beta = atan(0.95 / max(r, 0.3)) + 0.08;
  var cover = 4.0 * c * cos(beta) / (6.2831853 * r);
  // One blade snapped: only its stump still sweeps the inner part.
  if (torn()) { cover *= select(0.75, 1.0, r < 0.9); }
  let beat = 0.88 + 0.12 * cos(4.0 * (atan2(in.uv.y, in.uv.x) - G.time.x * 1.3));
  let aa = max(px * 1.5, 0.004);
  let black = max(smoothstep(0.86 + aa, 0.86 - aa, r), smoothstep(R - 0.09 - aa, R - 0.09 + aa, r));
  // (The grey blades blur darker than their paint: edge-on through their
  // pitch, much of what is seen is their shaded side.)
  let col = mix(vec3f(0.13, 0.13, 0.125), vec3f(0.02), black);
  let alpha = min(cover * 6.0 * beat * O.tint.x * (1.0 - smoothstep(R - 0.02, R, r)), 0.92);
  return vec4f(col * lit * alpha, alpha);
}

// The C-130's panel seams, rivet rows and fasteners (height, seam dirt,
// rivets), keyed on L and the dims copies above: the fuselage's frames
// every 20 in with a rivet row on each, its skin butt and lap joints with
// double rows, the stringers' single rows, the doors, ramp, escape hatches,
// avionics bays and the sponsons' panels; the wing's leading edge panels
// (housing the bleed-air anti-icing), spars, the joints between its
// integrally stiffened skin planks, ribs, the centre-to-outer-wing joint at
// WS 220 [1] and the fuel tank access doors underneath; the tail's spars and
// ribs; the control surfaces' ribs; the nacelles' cowl joints, the cowl
// doors' hinge and latch lines with their fasteners; the external tanks'
// joints; the tyres' grooves. Positions not in dims are [est] from photographs.
fn relief_c130(pt: u32, L: vec3f, Nl: vec3f, px: f32) -> vec3f {
  var h = 0.0;
  var dirt = 0.0;
  var rv = 0.0;
  let gw = max(0.0012, px * 0.9);
  let ga = 0.0007 * min(1.0, 0.0018 / gw);
  let rr = 0.0035;
  let rf = 1.0 - smoothstep(rr * 0.5, rr * 1.6, px);
  let d = L.z + C130_ZN;
  let y = L.y + C130_YG;
  let ax = abs(L.x);
  if (pt == P_TREAD) {
    // Four circumferential grooves in each tyre [est].
    var cx = sign(L.x) * C130P_GEAR.x;
    var g = C130P_GEAR.z * vec2f(0.12, 0.3);
    if (ax < 1.0) { cx = sign(L.x) * C130P_GEAR.y; g = C130P_GEAR.w * vec2f(0.12, 0.3); }
    if (abs(Nl.x) < 0.6) {
      let o = abs(L.x - cx);
      let gd = min(abs(o - g.x), abs(o - g.y));
      h -= 0.003 * line(gd, max(0.005, px));
      dirt += line(gd, max(0.006, px));
    }
    return vec3f(h, sat(dirt) * min(1.0, 0.003 / gw), 0.0);
  }
  if (pt == 0u || (pt > 5u && pt != P_NACELLE)) { return vec3f(0.0); }
  let part = c130_part(L, pt);
  if (part == 0u) {
    let th = atan2(ax, y - c130_mid_h(d));
    let spon = ax > C130P_FUSE_HALF_W - 0.03 && d > C130P_SPON.x && d < C130P_SPON.y && y < C130P_SPON.w + 0.05;
    // (round the section: about metres of skin from the crown; up the sponsons' sides)
    let around = select(th * 2.05, y + ax, spon);
    if (c130_joint(d, y) > 0.1 && d < C130P_D.w - 0.4) {
      let fr = (fract((d - C130P_D.y) / 0.508 + 0.5) - 0.5) * 0.508;
      rv = max(rv, rivets(around, abs(fr), 0.034, rr) * rf * 0.7);
    }
    for (var i = 0; i < 11; i++) {
      var dz = d - C130P_BUTTS[i];
      if (i == 0) { dz = c130_joint(d, y); }
      if (abs(dz) < 0.06) {
        h -= ga * line(dz, gw);
        dirt += line(dz, gw * 2.5);
        rv = max(rv, rivets(around, abs(abs(dz) - 0.014), 0.03, rr) * rf);
      }
    }
    if (spon) {
      // The sponson's panels: joints every 1.46 m and along its middle [est].
      let pz = (fract((d - C130P_SPON.x) / 1.46 + 0.5) - 0.5) * 1.46;
      let hz = y - 1.75;
      h -= ga * (line(pz, gw) + line(hz, gw));
      dirt += line(pz, gw * 2.0) + line(hz, gw * 2.0);
      rv = max(rv, max(rivets(y, abs(abs(pz) - 0.013), 0.032, rr), rivets(d, abs(abs(hz) - 0.013), 0.032, rr)) * rf);
    } else if (d > 2.6 && d < 26.5) {
      for (var i = 0; i < 4; i++) {
        let dl = (th - C130P_LAPS[i]) * 2.05;
        h -= ga * line(dl, gw);
        dirt += line(dl, gw * 2.0);
        rv = max(rv, rivets(d, abs(abs(dl) - 0.013), 0.032, rr) * rf);
      }
      // A single row on each stringer between them.
      let k = (fract(th / 0.105 + 0.5) - 0.5) * 0.105 * 2.05;
      rv = max(rv, rivets(d, abs(k), 0.045, rr * 0.9) * rf * 0.7);
    }
    if (ax > 1.0) {
      // The crew entrance door (left) and the paratroop doors, a row of fasteners round each frame.
      var dd = sd_rbox(vec2f(d - 0.5 * (C130P_PARA_DOOR.x + C130P_PARA_DOOR.y), y - 0.5 * (C130P_PARA_DOOR.z + C130P_PARA_DOOR.w)), 0.5 * vec2f(C130P_PARA_DOOR.y - C130P_PARA_DOOR.x, C130P_PARA_DOOR.w - C130P_PARA_DOOR.z), 0.08);
      if (L.x < 0.0) { dd = min(dd, sd_rbox(vec2f(d - 0.5 * (C130P_CREW_DOOR.x + C130P_CREW_DOOR.y), y - 0.5 * (C130P_CREW_DOOR.z + C130P_CREW_DOOR.w)), 0.5 * vec2f(C130P_CREW_DOOR.y - C130P_CREW_DOOR.x, C130P_CREW_DOOR.w - C130P_CREW_DOOR.z), 0.08)); }
      h -= ga * 2.0 * line(dd, gw * 1.3);
      dirt += line(dd, gw * 3.0);
      rv = max(rv, rivets(d + y, abs(dd - 0.035), 0.04, rr) * rf * 0.8);
      // The avionics bays' access panels on the lower nose [est].
      if (d > 2.6 && d < 5.0 && y < 2.0) {
        let q = vec2f(select(d - 4.3, d - 3.2, d < 3.75), y - 1.35);
        let ad = sd_rbox(q, vec2f(0.36, 0.24), 0.05);
        h -= ga * 1.4 * line(ad, gw);
        dirt += line(ad, gw * 2.5);
        rv = max(rv, rivets(q.x + q.y, abs(ad + 0.02), 0.05, rr * 1.2) * rf);
      }
    }
    // The ramp and the aft cargo door under the tail: their edges.
    if (y < c130_mid_h(d) && d > C130P_RAMP.x - 0.1 && d < C130P_RAMP.z + 0.1) {
      let across = min(abs(d - C130P_RAMP.x), min(abs(d - C130P_RAMP.y), abs(d - C130P_RAMP.z)));
      let od = min(abs(ax - C130P_RAMP.w), select(1e3, across, ax < C130P_RAMP.w));
      h -= ga * 2.0 * line(od, gw * 1.3);
      dirt += line(od, gw * 3.0);
    }
    // The overhead escape hatches: the flight deck's and two in the cargo compartment's roof.
    if (y > 3.6 && ax < 0.8) {
      for (var i = 0; i < 3; i++) {
        let hd = sd_rbox(vec2f(d - C130P_HATCH[i], L.x), vec2f(0.33, 0.33), 0.06);
        h -= ga * 1.6 * line(hd, gw);
        dirt += line(hd, gw * 2.5);
        rv = max(rv, rivets(d + L.x, abs(hd - 0.03), 0.04, rr) * rf * 0.8);
      }
    }
  } else if (pt == P_CTRL) {
    // Flaps, ailerons, elevators, rudder: a row on each rib [est 14 in apart].
    let span = select(ax, y - C130P_FIN_H.x, part == 3u);
    let rb = (fract(span / 0.36 + 0.5) - 0.5) * 0.36;
    rv = max(rv, rivets(d, abs(rb), 0.035, rr) * rf * 0.8);
    dirt += 0.25 * line(rb, gw * 2.0);
  } else if (part == 1u) {
    let c = c130_chord(ax);
    let x = d - c130_le(ax);
    let f = x / c;
    // The leading edge's removable panels (the bleed-air anti-icing ducts run inside them).
    let lea = x - 0.12 * c;
    h -= ga * line(lea, gw);
    dirt += line(lea, gw * 2.0);
    rv = max(rv, rivets(ax, abs(lea + 0.014), 0.03, rr) * rf);
    if (f < 0.12) {
      let j = (fract((ax - C130P_WING_ROOT.x) / 1.83 + 0.5) - 0.5) * 1.83;
      h -= ga * line(j, gw);
      dirt += line(j, gw * 2.0);
    }
    // Front and rear spars: double rows.
    for (var i = 0; i < 2; i++) {
      let ds = x - select(0.15, 0.62, i == 1) * c;
      rv = max(rv, rivets(ax, abs(abs(ds) - 0.016), 0.032, rr) * rf);
    }
    // The integrally stiffened skin planks between the spars: their joints (no stringer rows).
    if (f > 0.15 && f < 0.62) {
      for (var i = 0; i < 3; i++) {
        let dp = x - (0.27 + 0.12 * f32(i)) * c;
        h -= ga * 0.8 * line(dp, gw);
        dirt += 0.7 * line(dp, gw * 2.0);
        rv = max(rv, rivets(ax, abs(dp - 0.012), 0.032, rr * 0.9) * rf);
      }
    }
    // Ribs every 24 in.
    if (ax > C130P_WING_ROOT.x + 0.1 && ax < C130P_WING.w - 0.3 && f > 0.12) {
      let rb = (fract((ax - C130P_WING_ROOT.x) / 0.61 + 0.5) - 0.5) * 0.61;
      rv = max(rv, rivets(x, abs(rb), 0.038, rr) * rf * 0.8);
    }
    // The centre wing's joint to the outer wing at WS 220: a raised strap
    // with a double row of bolts each side of the splice.
    let jw = abs(ax - 5.588);
    if (jw < 0.12) {
      h += 0.0008 * (1.0 - smoothstep(0.065, 0.075, jw));
      h -= ga * 1.4 * line(jw - 0.075, gw);
      dirt += line(jw - 0.075, gw * 2.0);
      rv = max(rv, rivets(x, min(abs(jw - 0.022), abs(jw - 0.05)), 0.045, rr * 1.3) * rf);
    }
    // The tip cap.
    let tj = ax - (C130P_AILERON.y + 0.05);
    h -= ga * line(tj, gw);
    dirt += line(tj, gw * 2.0);
    // Fuel tank access doors along the lower skin, a ring of screws round each.
    if (!c130_upper(L) && ax > 3.0 && ax < 18.0) {
      let q = vec2f((fract((ax - 3.0) / 1.22 + 0.5) - 0.5) * 1.22, x - 0.40 * c);
      let ad = sd_rbox(q, vec2f(0.24, 0.15), 0.07);
      h -= ga * 1.3 * line(ad, gw);
      dirt += line(ad, gw * 2.5);
      rv = max(rv, rivets(q.x + q.y, abs(ad + 0.022), 0.04, rr) * rf);
    }
  } else if (part == 2u) {
    if (abs(ax - C130P_EXT_TANK.x) < min(abs(ax - C130P_ENG0.x), abs(ax - C130P_ENG1.x))) {
      // An external tank: its nose cone, middle and tail cone joints [est].
      let tz = d - C130P_EXT_TANK.z;
      let a = atan2(ax - C130P_EXT_TANK.x, y - C130P_EXT_TANK.y) * 0.6;
      for (var i = 0; i < 3; i++) {
        let dz = tz - C130P_EXT_TANK.w * select(select(0.18, 0.5, i == 1), 0.82, i == 2);
        h -= ga * line(dz, gw);
        dirt += line(dz, gw * 2.0);
        rv = max(rv, rivets(a, abs(abs(dz) - 0.013), 0.03, rr) * rf);
      }
    } else {
      // A nacelle: the intake lip, the cowl doors' front and back, the
      // nacelle's joint over the wing; the cowl doors split along the top
      // (hinges) and underneath (latches, larger fasteners) [est].
      let eng = select(C130P_ENG0, C130P_ENG1, abs(ax - C130P_ENG1.x) < abs(ax - C130P_ENG0.x));
      let e = vec3f(ax - eng.x, y - eng.y, d - eng.z);
      let r = length(e.xy);
      let a = atan2(e.x, e.y);
      for (var i = 0; i < 4; i++) {
        let dz = e.z - C130P_NAC.y - select(select(select(0.15, 1.2, i == 1), 2.6, i == 2), 3.7, i == 3);
        h -= ga * 1.4 * line(dz, gw);
        dirt += line(dz, gw * 2.5);
        rv = max(rv, rivets(a * r, abs(abs(dz) - 0.014), 0.03, rr) * rf);
      }
      let on = step(C130P_NAC.y + 1.2, e.z) * step(e.z, C130P_NAC.y + 2.6);
      let ls = min(abs(a), 3.14159 - abs(a)) * max(r, 0.1);
      h -= ga * line(ls, gw) * on;
      dirt += line(ls, gw * 2.0) * on;
      rv = max(rv, rivets(e.z, abs(ls - 0.035), 0.09, rr * 1.5) * rf * on * step(1.6, abs(a)));
    }
  } else {
    // The fin and the tailplane: leading edge panels, spars, ribs every 20 in [est].
    var s = ax;
    var u = sat(ax / C130P_STAB_SH.x);
    var le = mix(C130P_STAB.x, C130P_STAB.y, u);
    var te = mix(C130P_STAB.z, C130P_STAB.w, u);
    if (part == 3u) {
      s = y - C130P_FIN_H.x;
      u = sat(s / C130P_FIN_H.y);
      le = mix(C130P_FIN.x, C130P_FIN.y, u);
      te = mix(C130P_FIN.z, C130P_FIN.w, u);
    }
    let c = te - le;
    let x = d - le;
    let lea = x - 0.10 * c;
    h -= ga * line(lea, gw);
    dirt += line(lea, gw * 2.0);
    rv = max(rv, rivets(s, abs(lea + 0.014), 0.03, rr) * rf);
    for (var i = 0; i < 2; i++) {
      let ds = x - select(0.14, 0.62, i == 1) * c;
      rv = max(rv, rivets(s, abs(abs(ds) - 0.015), 0.032, rr) * rf);
    }
    if (x > 0.10 * c) {
      let rb = (fract(s / 0.508 + 0.5) - 0.5) * 0.508;
      rv = max(rv, rivets(x, abs(rb), 0.036, rr) * rf * 0.8);
    }
  }
  h += rv * 0.0008;
  return vec3f(h, sat(dirt) * min(1.0, 0.003 / gw), rv);
}
// Door outlines on the fuselage sides in (d, y): the five main deck doors
// each side, the upper deck exit, and the cargo doors on the right.
fn door747(L: vec3f) -> f32 {
  let d = L.z + 31.6;
  var best = 1e3;
  for (var i = 0; i < 5; i++) {
    best = min(best, sd_rbox(vec2f(d - DOORS747[i], L.y - 0.92), vec2f(0.595, 0.965), 0.16));
  }
  best = min(best, sd_rbox(vec2f(d - 15.2, L.y - 3.50), vec2f(0.56, 0.95), 0.14));
  if (L.x > 0.0) {
    best = min(best, sd_rbox(vec2f(d - 13.35, L.y + 1.75), vec2f(1.30, 0.86), 0.12));
    best = min(best, sd_rbox(vec2f(d - 45.2, L.y + 1.70), vec2f(1.30, 0.86), 0.12));
    best = min(best, sd_rbox(vec2f(d - 48.75, L.y + 1.45), vec2f(0.56, 0.58), 0.1));
  }
  return best;
}
// The nearest main deck door: (along, up from its centre, 1 inside it / 0).
fn door_local747(L: vec3f) -> vec3f {
  let d = L.z + 31.6;
  var best = vec2f(1e3);
  for (var i = 0; i < 5; i++) {
    let q = vec2f(d - DOORS747[i], L.y - 0.92);
    if (abs(q.x) < abs(best.x)) { best = q; }
  }
  let inside = abs(best.x) < 0.595 && abs(best.y) < 0.965 && abs(L.x) > 2.0;
  return vec3f(best, select(0.0, 1.0, inside));
}

// The wing-to-body fairing's edge on the fuselage side in (d, y), traced from
// the side view of D6-58326-1 fig. 2.2.1: its rounded nose 16.9 m back, up
// over the wing root to 5.3 m above the ground, down onto the wing by 26.5 m;
// and its aft edge behind the wing root (an estimate) down to the belly at
// 39.8 m. Distance (m) to the seam; matches b747 `FUSE` and `root_fillet`.
const FAIR747 = array<vec2f, 10>(vec2f(18.6, -2.95), vec2f(17.5, -2.65), vec2f(16.9, -2.15), vec2f(17.2, -1.55), vec2f(18.2, -0.95), vec2f(19.4, -0.3), vec2f(20.7, 0.25), vec2f(23.2, 0.3), vec2f(25.0, 0.15), vec2f(26.5, -0.05));
const FAIR747_AFT = array<vec2f, 4>(vec2f(36.0, -1.3), vec2f(38.0, -1.8), vec2f(39.3, -2.4), vec2f(39.8, -2.9));
fn fairing747(L: vec3f) -> f32 {
  let q = vec2f(L.z + 31.6, L.y);
  if (abs(L.x) < 1.5 || q.y > 0.6 || q.x < 16.5 || q.x > 40.2 || (q.x > 26.8 && q.x < 35.7)) { return 1e3; }
  var d = 1e3;
  for (var i = 0; i < 9; i++) { d = min(d, seg_d(q, FAIR747[i], FAIR747[i + 1])); }
  for (var i = 0; i < 3; i++) { d = min(d, seg_d(q, FAIR747_AFT[i], FAIR747_AFT[i + 1])); }
  return d;
}

// The finish of the 747's paint, after the livery: each skin panel's paint a
// shade apart, glazed windows, door seams and their markings, the radome's
// lightning strips, bare leading edges, walkways, grime and soot.
struct Fin { c: vec3f, rough: f32, metal: f32 };
// `wd`: the skin's distance to its openings, as `surface` cut them (window747).
fn skin747(f0: Fin, pt: u32, L: vec3f, Nl: vec3f, uv: vec2f, wear: f32, px: f32, wd: f32) -> Fin {
  var f = f0;
  let d = L.z + 31.6;
  let ax = abs(L.x);
  let side = sign(L.x);
  if (pt == P_FUSE) {
    // Panels between the butt joints and the lap joints, each painted a touch apart.
    let s = abs(uv.y);
    let pi = floor((d - 1.6) / 6.096);
    let pj = step(1.7, s) + step(3.6, s) + step(5.6, s) + step(7.7, s);
    let hp = hash2(vec2f(pi * 1.37 + side * 0.71, pj * 2.91));
    f.c *= 0.982 + 0.036 * hp;
    f.c = mix(f.c, f.c * vec3f(1.0, 0.992, 0.972), hash1(pi * 3.1 + pj * 5.7 + side) * 0.7);
    f.rough += 0.05 * (hash1(pi * 7.3 + pj * 1.9 + side * 2.0) - 0.5);
    // The radome: its own paint, greyer and duller, and the lightning diverter strips (dashed).
    if (d < 2.25) {
      let m = 0.30;
      let a = atan2(L.x, L.y - m);
      let k = (fract(a / 6.2831853 * 8.0 + 0.5) - 0.5) / 8.0 * 6.2831853;
      let r = length(vec2f(L.x, L.y - m));
      let dash = step(0.35, fract(d / 0.06)) * smoothstep(0.35, 0.55, d) * smoothstep(2.18, 2.05, d);
      let strip = aline(k * r, 0.012, px) * dash * step(abs(a), 2.6);
      f.c = mix(f.c * vec3f(0.93, 0.925, 0.90), vec3f(0.42, 0.42, 0.42), strip * 0.7);
      f.rough = mix(f.rough + 0.12, 0.35, strip);
      f.metal = max(f.metal, strip * 0.8);
      f.c = mix(f.c, vec3f(0.62, 0.62, 0.60), aline(d - 2.2, 0.006, px));
    }
    // Glazing: smoky acrylic in a grey frame, smooth as glass.
    var ws = 1.0;
    if (ax > 1.3 && L.y > -0.2) { ws = cabin_win_sd747(L); }
    if (ws < 0.03) {
      let pane = afill(ws + 0.010, px);
      let frame = afill(ws, px) - pane;
      f.c = mix(f.c, vec3f(0.20, 0.205, 0.21), frame);
      f.c = mix(f.c, vec3f(0.012, 0.014, 0.017), pane);
      f.rough = mix(f.rough, 0.025, pane);
      f.metal *= 1.0 - afill(ws, px);
    }
    // The flight deck windows' frames: a bare grey retainer about 4.5 cm wide
    // round each pane (as photographs show it, unpainted whatever the
    // livery), sealant where it meets the glass and a seam at its outer edge.
    // (Measured by the cut itself, `wd`: evaluated a second time here, Apple's
    // Metal compiler built this shader so that the skin's discard no longer
    // happened over the windshields, which then showed as a dark sheet from
    // the flight deck.)
    if (d > 3.8 && d < 6.8 && L.y > 2.9) {
      let wf = wd;
      if (wf < 0.07) {
        let band = afill(wf - 0.045, px);
        f.c = mix(f.c, vec3f(0.40, 0.41, 0.42), band);
        f.metal = mix(f.metal, 0.5, band);
        f.rough = mix(f.rough, 0.4, band);
        f.c *= 1.0 - 0.6 * aline(wf - 0.046, 0.002, px) - 0.75 * afill(wf - 0.005, px);
      }
    }
    // Door gaps, and on each main door its handle flap with a red outline
    // and the OPEN arrow; the cargo doors' latch row.
    if (ax > 1.5) {
      let dd = door747(L);
      f.c *= 1.0 - 0.75 * aline(dd, 0.005, px);
      f.c *= 1.0 - 0.55 * aline(fairing747(L), 0.004, px);
      let dl = door_local747(L);
      if (dl.z > 0.0) {
        let q = dl.xy - vec2f(0.0, 0.08);
        let hd = sd_rbox(q, vec2f(0.16, 0.045), 0.02);
        f.c = mix(f.c, vec3f(0.06), afill(hd + 0.004, px) * 0.35);
        let red = aline(sd_rbox(q, vec2f(0.24, 0.10), 0.03), 0.008, px);
        let qa = vec2f(q.x * side, q.y + 0.17);
        let arrow = afill(max(abs(qa.y) - 0.012, abs(qa.x) - 0.14), px) + afill(max(abs(qa.y) - 0.05 + (qa.x - 0.10) * 0.9, -(qa.x - 0.10)), px);
        f.c = mix(f.c, vec3f(0.55, 0.035, 0.025), sat(red + arrow * 0.9));
      }
      if (L.x > 0.0 && L.y < -0.7) {
        for (var i = 0; i < 2; i++) {
          let c = select(45.2, 13.35, i == 0);
          let qx = d - c;
          if (abs(qx) < 1.2) {
            let lp = (fract(qx / 0.4 + 0.5) - 0.5) * 0.4;
            f.c *= 1.0 - 0.5 * afill(sd_rbox(vec2f(lp, L.y + 2.50), vec2f(0.05, 0.025), 0.01), px);
          }
        }
      }
    }
    // The air conditioning packs' ram air inlets in the belly fairing ahead of
    // the wing (a ramp widening aft into a dark mouth), and their exhaust louvres behind.
    if (L.y < -1.5 && d > 21.5 && d < 29.0) {
      let t = (d - 21.8) / 1.7;
      let w = 0.06 + 0.16 * sat(t);
      let q = vec2f(d - 22.65, ax - 1.25);
      let ramp = max(abs(q.x) - 0.85, abs(q.y) - w);
      let inside = afill(ramp, px);
      f.c = mix(f.c, f.c * mix(0.75, 0.05, smoothstep(0.4, 1.0, t)), inside);
      f.c *= 1.0 - 0.5 * aline(ramp, 0.004, px);
      f.rough = mix(f.rough, 0.6, inside * smoothstep(0.6, 1.0, t));
      let lq = vec2f(d - 27.6, ax - 1.15);
      let louv = sd_rbox(lq, vec2f(0.45, 0.22), 0.03);
      let slat = 0.5 + 0.5 * cos((d - 27.6) / 0.06 * 3.14159);
      f.c = mix(f.c, f.c * (0.25 + 0.5 * slat), afill(louv, px) * (1.0 - smoothstep(0.02, 0.05, px)) + afill(louv, px) * smoothstep(0.02, 0.05, px) * 0.5);
      f.c *= 1.0 - 0.5 * aline(louv, 0.004, px);
    }
    // Static ports on the nose: polished discs in a red no-paint ring.
    if (ax > 1.5 && d > 7.6 && d < 8.6 && abs(L.y + 0.35) < 0.3) {
      let q = vec2f(d - 8.1, L.y + 0.35);
      let sp = length(vec2f(abs(q.x) - 0.12, q.y));
      f.c = mix(f.c, vec3f(0.55, 0.035, 0.025), aline(sd_rbox(q, vec2f(0.24, 0.10), 0.04), 0.008, px));
      let disc = afill(sp - 0.035, px);
      f.c = mix(f.c, vec3f(0.75, 0.76, 0.78), disc);
      f.metal = max(f.metal, disc);
      f.rough = mix(f.rough, 0.15, disc);
    }
  }
  if (pt == P_WING || pt == P_CTRL || (pt == P_TAIL && ax > 0.9)) {
    let s = abs(uv.x);
    let av = abs(uv.y);
    let upper = uv.y > 0.0;
    // Skin planks running spanwise, each a slightly different grey.
    let hp = hash2(vec2f(floor(av / 0.62), floor(s / 6.2) + side * 0.5 + f32(pt) * 3.0));
    f.c *= 0.955 + 0.09 * hp;
    f.rough += 0.06 * (hp - 0.5);
    // Grime drawn back along the chord by the airflow; heavier underneath and
    // on the flaps, sooty behind the engines.
    let g = nz(vec3f(L.x * 2.2, L.y * 2.2, L.z * 0.10)).r;
    let gg = nz(vec3f(L.x * 9.0, L.y * 9.0, L.z * 0.4)).g;
    let dirt = smoothstep(0.35, 0.85, g) * (0.6 + 0.5 * gg) * select(0.16, 0.08, upper);
    f.c *= 1.0 - dirt;
    f.rough += dirt * 0.6;
    if (!upper && pt != P_TAIL && L.z < 12.0) {
      let e = eng747(L);
      let soot = exp(-e.x * e.x / 1.4) * smoothstep(5.0, 7.5, e.z) * (0.5 + 0.5 * gg);
      f.c = mix(f.c, vec3f(0.06, 0.055, 0.05), sat(soot * 0.35));
    }
    // Bare, polished leading edges (the wing's and the stabiliser's).
    if (pt != P_CTRL) {
      // (Only the nose itself, the first 3% of the chord: the rest is painted.)
      let bare = smoothstep(0.76, 0.84, wear) * select(1.0, 0.0, pt == P_TAIL && ax > 30.0);
      let polish = 0.85 + 0.15 * nz(vec3f(L.x * 0.8, L.y * 30.0, L.z * 30.0)).r;
      f.c = mix(f.c, vec3f(0.58, 0.59, 0.61) * polish * (1.0 - 0.25 * dirt), bare);
      f.metal = mix(f.metal, 1.0, bare);
      f.rough = mix(f.rough, 0.38 + 0.12 * gg, bare);
    }
    // The walkway over the wing root, outlined in black, and the no-step
    // lines along the flaps' and spoilers' front edges.
    if (upper && pt == P_WING && s < 13.0 && L.z < 12.0) {
      let c = chord747(s);
      let inr = step(3.9, s) * step(s, 11.6);
      let ina = step(0.17 * c, av) * step(av, 0.56 * c);
      let w = (aline(s - 3.9, 0.02, px) + aline(s - 11.6, 0.02, px)) * ina + (aline(av - 0.17 * c, 0.02, px) + aline(av - 0.56 * c, 0.02, px)) * inr;
      f.c = mix(f.c, vec3f(0.02), sat(w) * 0.85);
      // A non-slip finish inside it.
      f.rough = mix(f.rough, 0.7, inr * ina);
      f.c *= 1.0 - 0.06 * inr * ina;
    }
    if (upper && pt == P_WING && s > 3.4 && s < 24.0 && L.z < 12.0) {
      f.c = mix(f.c, vec3f(0.02), aline(av - 0.575 * chord747(s), 0.012, px) * 0.8);
    }
  }
  if (pt == P_NACELLE) {
    let e = eng747(L);
    let r = length(e.xy);
    if (r < 1.34) {
      // Oil and exhaust grime along the bottom of the cowls, soot at the sleeve's end.
      let bot = sat(-e.y / r);
      let st = nz(vec3f(L.x * 6.0, L.y * 6.0, L.z * 0.25)).r;
      f.c *= 1.0 - 0.18 * bot * bot * smoothstep(0.3, 0.8, st) * smoothstep(0.5, 2.5, e.z);
      f.c *= 1.0 - 0.25 * smoothstep(2.55, 2.95, e.z);
      // Each cowl panel a shade apart.
      f.c *= 0.975 + 0.04 * hash1(step(0.95, e.z) + step(1.9, e.z) * 2.0 + side * 5.0 + e.w * 9.0);
    } else {
      // The pylon: a little grimier toward its aft end.
      f.c *= 1.0 - 0.10 * smoothstep(3.0, 7.0, e.z) * smoothstep(0.3, 0.8, nz(L * vec3f(3.0, 3.0, 0.3)).r);
    }
  }
  if (pt == P_SPINNER) {
    // A dark spinner with a white swirl, so ground crew can see the fan turn.
    let e = eng747(L);
    let r = length(e.xy);
    let a = atan2(e.x, e.y) * side;
    let k = wrapa(a - r * 9.0);
    let band = aline(k * max(r, 0.02), 0.03, px) * smoothstep(0.03, 0.06, r) * step(e.z, 1.13);
    f.c = mix(vec3f(0.035, 0.036, 0.04), vec3f(0.80), band);
    f.rough = 0.22;
    f.metal = 0.0;
  }
  // (Seams, doors, shades, bare metal, stencils: skin747.wgsl, in the specialised shader only.)
  if (KIND == 1u) { f = detail747(f, pt, L, uv, wear, px); }
  return f;
}

// Cabin windows on the skin (there is no cabin behind them): 10 x 15 in,
// every 20 in along the main deck, and along the upper deck; the small
// window in each door. Signed distance (m) to the nearest pane.
const DOORS747 = array<f32, 5>(9.50, 18.80, 30.61, 40.74, 55.14);
fn cabin_win_sd747(L: vec3f) -> f32 {
  let d = L.z + 31.6;
  var sd = 1.0;
  if (abs(L.x) > 2.3 && abs(L.y - 0.69) < 0.3 && d > 2.4 && d < 57.8) {
    var near_door = false;
    let k = (fract((d - 2.4) / 0.508) - 0.5) * 0.508;
    // (Whole windows are left out beside the doors, not cut through.)
    for (var i = 0; i < 5; i++) { if (abs(d - k - DOORS747[i]) < 0.9) { near_door = true; } }
    if (!near_door) {
      sd = sd_rbox(vec2f(k, L.y - 0.69), vec2f(0.127, 0.19), 0.07);
    }
  }
  if (abs(L.x) > 1.3 && abs(L.y - 3.42) < 0.3 && d > 9.6 && d < 22.3) {
    let k = (fract((d - 9.6) / 0.508) - 0.5) * 0.508;
    if (abs(d - k - 15.2) > 0.8) { sd = min(sd, sd_rbox(vec2f(k, L.y - 3.42), vec2f(0.127, 0.18), 0.07)); }
  }
  if (abs(L.x) > 2.3 && abs(L.y - 1.32) < 0.2) {
    for (var i = 0; i < 5; i++) { sd = min(sd, sd_rbox(vec2f(d - DOORS747[i], L.y - 1.32), vec2f(0.11, 0.15), 0.06)); }
  }
  if (abs(L.x) > 1.3 && abs(L.y - 3.42) < 0.3) { sd = min(sd, sd_rbox(vec2f(d - 15.2, L.y - 3.42), vec2f(0.11, 0.15), 0.06)); }
  return sd;
}
fn cabin_windows747(L: vec3f, aa: f32) -> f32 { return smoothstep(aa, -aa, cabin_win_sd747(L)); }

// A line |d| < hw wide, filtered over a footprint px: it fades to its average
// coverage once it is thinner than a pixel instead of vanishing or aliasing.
fn aline(d: f32, hw: f32, px: f32) -> f32 {
  let w = max(hw, px * 0.5);
  return sat((w - abs(d)) / max(px, 1e-5) + 0.5) * (hw / w);
}
// Filled shape (sd < 0) filtered the same way.
fn afill(sd: f32, px: f32) -> f32 { return sat(0.5 - sd / max(px, 1e-5)); }

// The nearest engine: (x outboard of its axis, y above it, z behind its inlet lip, inboard 1/outboard 0).
fn eng747(L: vec3f) -> vec4f {
  let ib = abs(L.x) < 16.3;
  let ex = select(21.0, 11.68, ib);
  return vec4f(L.x - sign(L.x) * ex, L.y - select(-1.58, -2.5, ib), L.z - select(0.81, -8.36, ib), select(0.0, 1.0, ib));
}

// The engine's pylon, by `eng747`: outside the fan cowl or behind it (left wing
// grey whatever colour the cowls are, as airlines do).
fn pylon747(e: vec4f) -> bool { return e.z > 3.0 || dot(e.xy, e.xy) > 1.716; }

const B_BELLY = vec3f(0.46, 0.48, 0.51);
const B_GREY = vec3f(0.34, 0.36, 0.39);
const B_NAVY = vec3f(0.012, 0.03, 0.095);
const B_RED = vec3f(0.42, 0.025, 0.02);

// The G650 in one of the 747's fictional airlines' schemes (g650::LIVERIES):
// painted over the plain white skin (assets/g650_plain.jpg), whose panel
// lines, rivets and door outlines darken the colour as they did the white.
// Its frame (g650.py): station d aft of the radome's tip, height h above the
// ground; the cabin's axis about 2.77 m up, 1.3 m round.
// ---------------------------------------------------------------- the A350's mask
// The black paint round its flight deck's six windows that almost every A350
// wears, drawn here rather than in its paint pictures (a350_paint.py: at
// their 31 mm a pixel its edge was a staircase). The windows as a350.py's
// and a350/mod.rs's WINDSHIELD and SIDE_WINDOWS (drawing stations d aft of
// the nose and heights h, the body frame's origin at d 30.93, h 5.00): the
// surround follows one continuous upper and lower edge on the curved nose.
// The lower edge sweeps up to meet the upper edge behind the last pane.
fn mask350(L: vec3f, aa: f32) -> f32 {
  let d = L.z + 30.93;
  let h = L.y + 5.00;
  if (d < 1.3 || d > 4.6 || h < 5.6 || h > 7.2) { return 0.0; }
  let upper = 6.78 + 0.27 * smoothstep(2.85, 4.12, d);
  let lower = 5.73 + 0.30 * smoothstep(1.75, 3.85, d)
                  + 1.10 * smoothstep(3.83, 4.36, d);
  let edge = max(h - upper, lower - h);
  return 1.0 - smoothstep(-aa, aa, edge);
}

fn livery_g650(L: vec3f, base: vec3f, aa: f32) -> vec3f {
  let d = L.z + 14.35;
  let h = L.y + 2.55;
  let ax = abs(L.x);
  // How white the skin is here (1: the plain paint; darker at its lines):
  // windows, frames and dark parts keep their own colour.
  let shade = luma(base) / (0.92 * 0.85);
  let paintable = smoothstep(0.5, 0.75, shade);
  let body = length(vec2f(L.x, h - 2.77)) < 1.42 && d < 27.5;
  let fin = ax < 0.35 && h > 4.0 && d > 21.0;
  let nacelle = abs(ax - 2.2) < 0.75 && abs(h - 3.75) < 0.75 && d > 18.8 && d < 22.7;
  let style = livery_style();
  var c = WHITE_PAINT;
  var a = 0.0;
  // (The title and registration read nose-first on the left.)
  let side = vec2f((11.2 - d) * sign(L.x), h);
  if (style == 1u) {
    // Orivante: the fin and tail-cone wrap in PT.a behind arcs of PT.b; teal nacelles, titles.
    let q = vec2f(d - 15.0, h - 0.6);
    let r = length(q);
    let arc = sat(smoothstep(aa, -aa, abs(r - 9.4) - 0.24) + smoothstep(aa, -aa, abs(r - 10.05) - 0.08));
    if (fin) { c = mix(PT.a.rgb, PT.b.rgb, arc); a = 1.0; }
    else if (nacelle) { c = select(PT.a.rgb, PT.c.rgb, d < 19.1); a = 1.0; }
    else if (body) {
      let wrap = smoothstep(aa, -aa, 9.15 - r) * step(19.0, d);
      let ink = title_ink(side, vec2f(0.0, 3.62), 0.46, 0.3, aa);
      c = mix(PT.a.rgb, PT.b.rgb, arc * step(19.0, d) * step(r, 10.3));
      a = max(max(wrap, arc * step(19.0, d) * step(r, 10.3)), ink);
      c = select(c, PT.a.rgb, ink > 0.0 && wrap < 0.5);
    }
  } else {
    // Kestralis: a PT.a belly rising to fill the tail behind a PT.b pinstripe, a chevron on the fin.
    if (fin) {
      // (Scaled 0.8 and centred on the fin between its swept leading edge,
      // its trailing edge, the tail cone and the T-tail, g650.py `fin_le`, `fin_te`.)
      let p = (vec2f(d, h) - vec2f(24.65, 5.75)) / 0.8;
      let e = aa / 0.8;
      let s1 = min(seg_d(p, vec2f(0.0), vec2f(2.6, 1.3)), seg_d(p, vec2f(0.0), vec2f(2.6, -1.3)));
      let s2 = min(seg_d(p, vec2f(0.9, 0.0), vec2f(2.9, 0.9)), seg_d(p, vec2f(0.9, 0.0), vec2f(2.9, -0.9)));
      c = mix(PT.a.rgb, PT.b.rgb, smoothstep(e, -e, s1 - 0.22));
      c = mix(c, WHITE_PAINT, smoothstep(e, -e, s2 - 0.09));
      a = 1.0;
    } else if (nacelle) { c = select(PT.c.rgb, PT.b.rgb, d < 19.1); a = 1.0; }
    else if (body) {
      let ye = 2.5 - max(4.0 - d, 0.0) * max(4.0 - d, 0.0) * 0.04 + max(d - 16.5, 0.0) * max(d - 16.5, 0.0) * 0.032;
      let under = smoothstep(aa, -aa, h - ye);
      let pin = smoothstep(aa, -aa, abs(h - ye - 0.09) - 0.03) * (1.0 - under);
      let ink = title_ink(side, vec2f(0.0, 3.62), 0.42, 0.3, aa);
      c = mix(mix(WHITE_PAINT, PT.a.rgb, under), PT.b.rgb, pin);
      c = mix(c, PT.a.rgb, ink);
      a = max(max(under, pin), ink);
    }
  }
  // Colour in place of the white, shaded as the white was.
  return mix(base, c * 0.85 * min(shade, 1.05) * (0.92 / 0.80), a * paintable);
}

// The 747's paint, in the scheme picked (b747::LIVERIES, all fictional
// airlines): style 0 the classic white over a grey belly, a navy cheatline
// with a red pinstripe sweeping up the tail, grey wings, a navy fin with a
// white emblem; 1 and 2 the Orivante and Kestralis designs.
fn livery747(L: vec3f, aa: f32, pt: u32) -> vec3f {
  let style = livery_style();
  if (style == 1u) { return orivante747(L, aa, pt); }
  if (style == 2u) { return kestralis747(L, aa, pt); }
  // (Classic: the colours sent, or the original ones if none were.)
  let sent = livery_ours() && dot(PT.d.rgb, vec3f(1.0)) > 0.0;
  let navy = select(B_NAVY, PT.a.rgb, sent);
  let red = select(B_RED, PT.b.rgb, sent);
  let belly = select(B_BELLY, PT.c.rgb, sent);
  let grey = select(B_GREY, PT.d.rgb, sent);
  let d = L.z + 31.6;
  let ax = abs(L.x);
  let fin = ax < 0.9 && L.y > 3.9 && d > 52.0;
  if (fin) {
    var c = navy;
    // The emblem: a white ring with three swept bands inside, a red ring outside it.
    // (Centred on the fin's area, 2.5 m across its red ring, clear of its
    // root, swept leading edge and trailing edge.)
    let q = (vec2f(d, L.y) - vec2f(64.5, 8.3)) / 1.3;
    let e = aa / 1.3;
    let r = length(q);
    let ring = smoothstep(e, -e, abs(r - 1.68) - 0.09);
    let rr = smoothstep(e, -e, abs(r - 1.92) - 0.035);
    let band = abs(fract((q.x * 0.55 + q.y) / 0.95 + 0.25) - 0.5) - 0.13;
    let inner = smoothstep(e, -e, band) * smoothstep(1.5 + e, 1.5 - e, r);
    c = mix(c, WHITE_PAINT, max(ring, inner));
    c = mix(c, red, rr);
    return c;
  }
  if (ax > 30.5 && (pt == P_TAIL || L.y > 1.6)) { return navy; }
  if (pt == P_WING || pt == P_CTRL || pt == P_TAIL) { return grey; }
  if (pt == P_NACELLE) { return select(WHITE_PAINT, grey * 1.35, pylon747(eng747(L))); }
  // Unpatterned painted parts: the flap track fairings under the wings are
  // wing grey, the gear doors belly grey.
  if (pt == 0u) { return select(grey, belly, ax < 6.0); }
  var c = WHITE_PAINT;
  // Grey belly below a line that rises with the tail's upsweep.
  let yb = -1.15 + max(d - 46.0, 0.0) * 0.17 - max(4.0 - d, 0.0) * 0.12;
  c = mix(c, belly, smoothstep(yb + aa, yb - aa, L.y));
  // The cheatline under the windows, sweeping up over the tail cone.
  if (d > 1.4 && d < 68.5 && ax > 0.2) {
    let rise = max(d - 50.0, 0.0) * 0.16;
    let taper = smoothstep(1.4, 4.0, d) * (1.0 - smoothstep(64.0, 68.5, d));
    let y0 = 0.17 + rise;
    let nv = smoothstep(aa, -aa, abs(L.y - y0) - 0.13 * taper);
    let pin = smoothstep(aa, -aa, abs(L.y - y0 - 0.215 * taper) - 0.022 * taper);
    c = mix(c, navy, nv);
    c = mix(c, red, pin);
  }
  c = mix(c, navy, reg747(L, aa));
  // The cabin windows.
  c = mix(c, vec3f(0.018, 0.02, 0.025), cabin_windows747(L, aa));
  return c;
}

// Registration on the rear fuselage, reading nose-first on the left.
fn reg747(L: vec3f, aa: f32) -> f32 {
  let d = L.z + 31.6;
  if (abs(L.x) > 0.5 && d > 54.5 && d < 60.5 && L.y > 1.3 && L.y < 2.1) {
    let reg = pack(10u, 7u, 4u, 7u, 12u, 11u);
    return label_code(vec2f((57.5 - d) * sign(L.x), L.y), vec2f(0.0, 1.7), reg, 6u, 0.5, aa);
  }
  return 0.0;
}
// The airline's name on the forward fuselage, between the main deck's
// windows and the upper deck's (between its second and third doors, clear
// of both), reading nose-first on the left.
fn titles747(L: vec3f, aa: f32, h: f32) -> f32 {
  let d = L.z + 31.6;
  if (abs(L.x) < 1.5 || d < 12.0 || d > 32.0 || abs(L.y - 2.05) > 1.0) { return 0.0; }
  // (Leaning forward a little, in a lighter stroke than the shared glyphs'.)
  return title_ink(vec2f((24.6 - d) * sign(L.x) - (L.y - 2.05) * 0.20, L.y), vec2f(0.0, 2.05), h, 0.25, aa);
}
// The parts every style paints alike: windows on top, wings and tailplane
// grey (PT.d).
fn windows747(c: vec3f, L: vec3f, aa: f32) -> vec3f {
  return mix(c, vec3f(0.018, 0.02, 0.025), cabin_windows747(L, aa));
}

// Orivante (fictional): white overall; the fin in PT.a with a sweeping arc of
// PT.b, the fin's colour wrapping down over the tail cone behind a PT.b
// pinstripe; nacelles in PT.a with polished lips (PT.c); big titles.
fn orivante747(L: vec3f, aa: f32, pt: u32) -> vec3f {
  let d = L.z + 31.6;
  let ax = abs(L.x);
  let teal = PT.a.rgb;
  let coral = PT.b.rgb;
  // Arcs across the fin (and the wrap): circles about a point ahead of and below it.
  let q = vec2f(d - 46.0, L.y + 6.0);
  let r = length(q);
  let arc = smoothstep(aa, -aa, abs(r - 19.2) - 0.55) + smoothstep(aa, -aa, abs(r - 20.6) - 0.18);
  if (ax < 0.9 && L.y > 3.9 && d > 52.0) { return mix(teal, coral, sat(arc)); }
  if (ax > 30.5 && (pt == P_TAIL || L.y > 1.6)) { return teal; }
  if (pt == P_WING || pt == P_CTRL || pt == P_TAIL) { return PT.d.rgb; }
  if (pt == P_NACELLE) {
    let e = eng747(L);
    if (pylon747(e)) { return PT.d.rgb * 1.25; }
    return select(teal, PT.c.rgb, e.z < 0.55);
  }
  if (pt == 0u) { return select(PT.d.rgb, vec3f(0.62, 0.63, 0.64), ax < 6.0); }
  var c = WHITE_PAINT;
  // A pale grey belly, barely parted from the white.
  let yb = -1.6 + max(d - 46.0, 0.0) * 0.17;
  c = mix(c, vec3f(0.62, 0.63, 0.64), smoothstep(yb + aa, yb - aa, L.y));
  // The wrap: the fin's colour over the tail cone, its front edge an arc.
  let wrap = smoothstep(aa, -aa, 18.6 - r) * step(48.0, d);
  c = mix(c, teal, wrap);
  c = mix(c, coral, sat(arc) * step(48.0, d) * step(r, 21.0));
  c = mix(c, teal, titles747(L, aa, 1.25));
  c = mix(c, select(teal, WHITE_PAINT, wrap > 0.5), reg747(L, aa));
  return windows747(c, L, aa);
}

// Kestralis (fictional): a deep PT.a belly that rises in a curve to fill the
// tail, a PT.b pinstripe along its edge, a chevron of PT.b on the fin,
// nacelles in PT.c with PT.b lips, PT.b winglets, titles above the windows.
fn kestralis747(L: vec3f, aa: f32, pt: u32) -> vec3f {
  let d = L.z + 31.6;
  let ax = abs(L.x);
  let blue = PT.a.rgb;
  let orange = PT.b.rgb;
  if (ax < 0.9 && L.y > 3.9 && d > 52.0) {
    // Two chevrons, wings swept back from a point at the front: orange, then white.
    // (Scaled 0.8 and placed so the whole of it sits on the fin, centred
    // between its swept leading edge and its trailing edge.)
    let p = (vec2f(d, L.y) - vec2f(60.5, 8.2)) / 0.8;
    let e = aa / 0.8;
    let s1 = min(seg_d(p, vec2f(0.0, 0.0), vec2f(6.5, 3.6)), seg_d(p, vec2f(0.0, 0.0), vec2f(6.5, -3.6)));
    let s2 = min(seg_d(p, vec2f(2.2, 0.0), vec2f(7.2, 2.6)), seg_d(p, vec2f(2.2, 0.0), vec2f(7.2, -2.6)));
    var c = mix(blue, orange, smoothstep(e, -e, s1 - 0.55));
    return mix(c, WHITE_PAINT, smoothstep(e, -e, s2 - 0.22));
  }
  if (ax > 30.5 && (pt == P_TAIL || L.y > 1.6)) { return orange; }
  if (pt == P_WING || pt == P_CTRL || pt == P_TAIL) { return PT.d.rgb; }
  if (pt == P_NACELLE) {
    let e = eng747(L);
    if (pylon747(e)) { return PT.d.rgb * 1.25; }
    return select(PT.c.rgb, orange, e.z < 0.55);
  }
  if (pt == 0u) { return select(PT.d.rgb, blue, ax < 6.0); }
  var c = WHITE_PAINT;
  // The belly's edge: under the windows along the cabin, curving down to the
  // nose and up behind the wing to fill the tail cone.
  let ye = 0.12 - max(9.0 - d, 0.0) * max(9.0 - d, 0.0) * 0.035 + max(d - 44.0, 0.0) * max(d - 44.0, 0.0) * 0.028;
  let under = smoothstep(aa, -aa, L.y - ye);
  c = mix(c, blue, under);
  c = mix(c, orange, smoothstep(aa, -aa, abs(L.y - ye - 0.2) - 0.07) * (1.0 - under));
  c = mix(c, blue, titles747(L, aa, 1.15));
  c = mix(c, select(blue, WHITE_PAINT, under > 0.5), reg747(L, aa));
  return windows747(c, L, aa);
}

fn weather747(L: vec3f, N: vec3f, base: vec3f, belly: f32, n: vec4f) -> vec4f {
  var c = base;
  // Streaks of grime back along the belly from the drains, and a darker
  // patch behind the APU exhaust.
  let streak = nz(vec3f(L.x * 1.5, L.y * 1.5, L.z * 0.06)).r;
  c *= 1.0 - 0.08 * belly * smoothstep(0.4, 0.8, streak);
  let d = L.z + 31.6;
  let fine = nz(vec3f(L.x * 8.0, L.y * 8.0, L.z * 0.3)).g;
  // Hydraulic fluid and brake dust swept back from the gear wells, brownish.
  if (L.y < -0.6 && L.z > -1.5 && L.z < 24.0) {
    let k = smoothstep(-1.5, 2.0, L.z) * (1.0 - smoothstep(10.0, 24.0, L.z)) * sat(-L.y - 0.6) * smoothstep(0.35, 0.75, streak) * (0.5 + 0.7 * fine);
    c = mix(c, c * vec3f(0.62, 0.55, 0.48), sat(k * 0.55));
  }
  // Drain masts under the belly: a stain trailing from each.
  for (var i = 0; i < 2; i++) {
    let z0 = select(15.4, -15.6, i == 0);
    let t = L.z - z0;
    if (t > 0.0 && L.y < -2.0) {
      let k = exp(-L.x * L.x / (0.02 + t * 0.012)) * exp(-t / 5.0) * (0.5 + 0.6 * fine);
      c = mix(c, c * vec3f(0.55, 0.50, 0.44), sat(k * 0.7));
    }
  }
  // Rain has run down from the window frames and door seams on the sides.
  if (abs(L.x) > 2.0 && L.y > -1.2 && L.y < 3.8) {
    let run = nz(vec3f(L.z * 3.0, L.y * 0.12, L.x * 0.1)).r;
    let below = select(0.0, 1.0, L.y < 0.5) * smoothstep(-1.2, 0.3, L.y);
    c *= 1.0 - 0.035 * smoothstep(0.55, 0.85, run) * (0.4 + 0.6 * below);
  }
  // The wing-to-body fairing's lower edge and the keel beam: scuffed, darker.
  if (L.y < -2.6 && abs(L.z) < 18.0) { c *= 1.0 - 0.06 * smoothstep(0.5, 0.8, nz(L * 1.3).b); }
  if (d > 68.0) { c = mix(c, vec3f(0.03), smoothstep(68.6, 69.8, d) * 0.7); }
  return vec4f(c, 0.08 * belly * n.b);
}

// Chord of the wing at a span station (plan view).
fn chord747(x: f32) -> f32 {
  let le = select(37.086 + 0.841 * (x - 21.0), 18.06 + 0.906 * x, x < 21.0);
  let te = select(39.151 + 0.58 * (x - 13.4), 34.93 + 0.315 * x, x < 13.4);
  return te - le;
}

// The 747's panel seams and rivet rows (height, seam dirt, rivets).
fn relief747(pt: u32, uv: vec2f, L: vec3f, Nl: vec3f, px: f32) -> vec3f {
  var h = 0.0;
  var dirt = 0.0;
  var rv = 0.0;
  let gw = max(0.0012, px * 0.9);
  let ga = 0.0007 * min(1.0, 0.0018 / gw);
  let rr = 0.004;
  let rf = 1.0 - smoothstep(rr * 0.5, rr * 1.6, px);
  switch pt {
    case 1u: {
      let d = L.z + 31.6;
      let s = abs(uv.y);
      // A rivet row on every frame (20 in apart), a butt joint every twelfth.
      let fr = (fract(d / 0.508 + 0.5) - 0.5) * 0.508;
      rv = max(rv, rivets(s, abs(fr), 0.04, rr) * rf * 0.6);
      if (KIND == 1u) { h += oilcan747(d, s, 0.508, 0.254, 0.0010, px); }
      let bj = (fract((d - 1.6) / 6.096 + 0.5) - 0.5) * 6.096;
      h -= ga * line(bj, gw);
      dirt += line(bj, gw * 2.5);
      for (var i = 0; i < 4; i++) {
        let ds = s - LAPS747[i];
        h -= ga * line(ds, gw);
        dirt += line(ds, gw * 2.0);
        rv = max(rv, rivets(d, abs(abs(ds) - 0.014), 0.035, rr) * rf);
      }
      if (abs(L.x) > 1.5) {
        let dd = door747(L);
        h -= ga * 2.0 * line(dd, gw * 1.3);
        dirt += line(dd, gw * 3.0);
        let fd = fairing747(L);
        h -= ga * 1.5 * line(fd, gw);
        dirt += line(fd, gw * 2.5);
        // The panes sit a little in from the skin, the edge of the opening bevelled.
        let ws = cabin_win_sd747(L);
        h -= 0.006 * smoothstep(0.004, -0.010, ws) * (1.0 - smoothstep(0.004, 0.012, px));
        dirt += 0.5 * line(ws - 0.002, gw * 1.5);
        // Each door's flush handle flap, and the hinged access panels on the belly.
        let dl = door_local747(L);
        if (dl.z > 0.0) {
          let hd = sd_rbox(dl.xy - vec2f(0.0, 0.08), vec2f(0.16, 0.045), 0.02);
          h -= ga * 1.5 * line(hd, gw);
          dirt += line(hd, gw * 2.0);
        }
      }
      if (L.y < -1.5) {
        let pz = (fract(L.z / 1.524 + 0.5) - 0.5) * 1.524;
        let bp = sd_rbox(vec2f(pz, abs(L.x) - 0.9), vec2f(0.28, 0.20), 0.03);
        let keep = step(0.55, hash1(floor(L.z / 1.524) + sign(L.x) * 0.37));
        h -= ga * line(bp, gw) * keep;
        dirt += line(bp, gw * 2.0) * keep;
        rv = max(rv, rivets(pz + abs(L.x) * 3.0, abs(bp + 0.012), 0.04, rr) * rf * keep);
      }
      h += rv * 0.0008;
    }
    case 2u, 5u: {
      let s = abs(uv.x);
      let av = abs(uv.y);
      let c = select(chord747(s), 6.0, pt == 5u);
      if (KIND == 1u) { h += oilcan747(s, av, 0.6, 0.31, 0.0006, px); }
      rv = max(rv, rivets(av, (fract(s / 0.6 + 0.5) - 0.5) * 0.6, 0.045, rr) * rf);
      rv = max(rv, rivets(s, av - 0.15 * c, 0.04, rr) * rf);
      rv = max(rv, rivets(s, av - 0.62 * c, 0.04, rr) * rf);
      let le = av - 0.12 * c;
      h -= ga * line(le, gw);
      dirt += line(le, gw * 2.0);
      h += rv * 0.0008;
    }
    case 3u: {
      let dd = (fract(abs(uv.x) / 0.5) - 0.5) * 0.5;
      h -= ga * 0.7 * line(dd, gw);
      dirt += 0.3 * line(dd, gw * 2.0);
    }
    case 7u: { // the flight deck lining: panel joints, a fine grain
      let d = L.z + 31.6;
      let j = (fract((d - 4.6) / 0.62 + 0.5) - 0.5) * 0.62;
      h -= 0.0012 * line(j, max(0.002, px));
      dirt += 0.4 * line(j, max(0.004, px * 2.0));
      h += 0.00012 * nz(L * 50.0).r * (1.0 - smoothstep(0.0005, 0.002, px));
    }
    case 8u: {
      if (abs(Nl.x) < 0.7) {
        let t = fract(L.x / 0.065 + 0.5) * 2.0 - 1.0;
        h += 0.004 * sqrt(max(1.0 - t * t, 0.0));
        dirt += smoothstep(0.85, 1.0, abs(t));
      }
      h += 0.0004 * nz(L * 60.0).g * (1.0 - smoothstep(0.0005, 0.002, px));
    }
    case 9u: { h += 0.0015 * nz(L * 45.0).r * (1.0 - smoothstep(0.001, 0.004, px)); }
    case 10u: { h += 0.00012 * nz(L * 220.0).r * (1.0 - smoothstep(0.0002, 0.0009, px)); }
    case 12u: { h += 0.00025 * sin((L.x + L.y * 1.3 + L.z * 0.7) * 2600.0) * (1.0 - smoothstep(0.0002, 0.0008, px)); }
    case 15u: { h += 0.003 * nz(L * 70.0).r * (1.0 - smoothstep(0.001, 0.004, px)); }
    case 13u: {
      // Inlet cowl / fan cowl / reverser joints round the nacelle, and the
      // fan cowl halves' hinge line on top and latch line underneath.
      let e = eng747(L);
      let r = length(e.xy);
      if (r < 1.34) {
        let a = atan2(e.x, e.y);
        var cj = min(abs(e.z - 0.95), abs(e.z - 1.90));
        h -= ga * 1.4 * line(cj, gw);
        dirt += line(cj, gw * 2.5);
        let ls = min(abs(a), 3.14159 - abs(a)) * r;
        let on = step(0.95, e.z) * step(e.z, 2.95);
        h -= ga * line(ls, gw) * on;
        dirt += line(ls, gw * 2.0) * on;
        rv = max(rv, rivets(e.z, abs(cj - 0.016), 0.03, rr) * rf);
        rv = max(rv, rivets(r * a, abs(e.z - 0.25), 0.035, rr) * rf);
        h += rv * 0.0008;
      } else {
        let sj = uv.y - 0.25;
        h -= ga * line(sj, gw);
        dirt += line(sj, gw * 2.5);
      }
    }
    case 6u: {
      let ax = abs(L.x);
      var c = CHORDS747[0];
      for (var i = 1; i < 5; i++) { if (abs(ax - CHORDS747[i]) < abs(ax - c)) { c = CHORDS747[i]; } }
      if (abs(Nl.x) < 0.6) {
        let o = abs(ax - c);
        let gd = min(abs(o - 0.07), abs(o - 0.16));
        h -= 0.003 * line(gd, max(0.005, px));
        dirt += line(gd, max(0.006, px));
      }
    }
    default: {}
  }
  return vec3f(h, sat(dirt) * min(1.0, 0.003 / gw), rv);
}

// ---------------------------------------------------------------- the Bonanza (kind 10, aircraft/bonanza)
// An aluminium semi-monocoque: lapped skins on frames and stringers, flush
// rivets (seen as faint rings, not domes), the cabin door and the double
// cargo doors on the right, a nose bowl and two engine compartment doors
// hinged on the top centre line. Body frame; uv as bonanza/mod.rs builds it
// (fuselage: station z, arc from the top; wing and tail: span station,
// signed chord distance). Window and well outlines: keep in step with
// bonanza::window and bonanza::well.

const BON_WIN_R = 0.035;
// (No loops in the Bonanza's code: a loop over a constant table in its
// relief made the NVIDIA driver take half an hour to compile this shader.
// Each family of seams is drawn once, at the nearest one, found by `bon_near`.)
// The signed distance from z to `a`, if it is nearer than `cur`.
fn bon_near(z: f32, a: f32, cur: f32) -> f32 { return select(cur, z - a, abs(z - a) < abs(cur)); }

fn bon_rect(p: vec2f, lo: vec2f, hi: vec2f) -> f32 {
  let c = (lo + hi) * 0.5;
  let h = (hi - lo) * 0.5;
  let q = abs(p - c) - h;
  return length(max(q, vec2f(0.0))) + min(max(q.x, q.y), 0.0);
}
fn window_bonanza(p: vec3f) -> f32 {
  let zy = vec2f(p.z, p.y);
  var d = sd_poly(zy, array<vec2f, 5>(vec2f(-1.054, 0.36), vec2f(-0.762, 0.375), vec2f(-0.292, 0.731), vec2f(-0.241, 0.82), vec2f(-1.092, 0.82)), 5) + 0.01;
  if (abs(p.x) > 0.33 && p.y < 0.75) {
    d = min(d, sd_poly(zy, array<vec2f, 5>(vec2f(-0.56, 0.265), vec2f(0.31, 0.265), vec2f(0.31, 0.665), vec2f(-0.214, 0.665), vec2f(-0.616, 0.36)), 5) - BON_WIN_R);
    d = min(d, bon_rect(zy, vec2f(0.446, 0.280), vec2f(0.956, 0.650)) - BON_WIN_R);
    d = min(d, bon_rect(zy, vec2f(1.196, 0.280), vec2f(1.565, 0.574)) - BON_WIN_R);
    d = min(d, bon_rect(zy, vec2f(1.790, 0.296), vec2f(2.162, 0.513)) - BON_WIN_R);
  }
  return d;
}
fn well_bonanza(p: vec3f) -> f32 {
  let ax = abs(p.x);
  // The nose bowl's openings, in front view: a cooling inlet either side of
  // the spinner, the landing light, the induction air's grille. (Each opening
  // here is bounded by planes, not skipped outside them: a jump in the
  // distance would be drawn as an edge on the skin.)
  let q = vec2f((ax - 0.262) / 0.092, (p.y - 0.020) / 0.090);
  let q2 = q * q;
  let inlet = (sqrt(sqrt(dot(q2, q2))) - 1.0) * 0.090;
  let light = length(vec2f(p.x, p.y + 0.180)) - 0.043;
  let grille = bon_rect(p.xy, vec2f(-0.115, -0.351), vec2f(0.115, -0.279)) - 0.012;
  let front = max(min(inlet, min(light, grille)), p.z + 2.06);
  let nose = max(bon_rect(vec2f(p.z, p.x), vec2f(-2.165, -0.115), vec2f(-1.25, 0.115)) + 0.005, p.y + 0.40);
  // The main wheel's circle and the bay of its leg and tapered door.
  let wheel = length(vec2f(ax - 1.037, p.z - 0.404)) - 0.25;
  let bay = max(max(abs(p.z - 0.404) - 0.212 - 0.148 * sat((ax - 1.17) / 0.25), 1.17 - ax), ax - 1.67);
  let main = max(max(min(wheel, bay) + 0.005, p.y + 0.2), -0.7 - p.y);
  return min(front, min(nose, main));
}
// The cabin door (right side), and the cargo doors aft of the wing: distance to their outlines.
fn door_bonanza(L: vec3f) -> f32 {
  return sd_poly(vec2f(L.z, L.y), array<vec2f, 5>(vec2f(-0.69, -0.153), vec2f(0.368, -0.153), vec2f(0.368, 0.77), vec2f(-0.28, 0.77), vec2f(-0.76, 0.39)), 5);
}
fn cargo_bonanza(L: vec3f) -> f32 {
  let q = vec2f(L.z, L.y);
  let o = bon_rect(q, vec2f(1.074 + 0.04, -0.313 + 0.04), vec2f(2.299 - 0.04, 0.654 - 0.04)) - 0.04;
  // (the split between the two leaves)
  let split = select(1.0, abs(L.z - 1.687), L.y > -0.313 && L.y < 0.654);
  return min(abs(o), split);
}
// The black non-slip walkway on the right wing root (the doors are on the right).
fn walkway_bonanza(L: vec3f, aa: f32) -> f32 {
  if (L.x < 0.6 || L.x > 1.2) { return 0.0; }
  let le = -0.4953 + 0.05512 * L.x;
  let c = 2.220 - 0.2135 * L.x;
  let xc = (L.z - le) / c;
  let chord_y = -0.407 + 0.1051 * L.x - (L.z - le) * 0.06;
  if (L.y < chord_y + 0.02) { return 0.0; }
  let e = min(min(L.x - 0.66, 1.15 - L.x), min(xc - 0.18, 0.74 - xc) * c);
  return smoothstep(-aa, aa, e);
}
// The registration, N741TZ (made up), in glyph units as `text` lays them
// out (1 wide, 2 tall, 1.45 apart): ink coverage. Drawn segment by segment
// for the one glyph under p, without `text`'s loop over the font table (see
// the note on loops above).
fn bon_reg(p: vec2f, stroke: f32, aa: f32) -> f32 {
  if (p.y < -0.6 || p.y > 2.6 || p.x < -0.6) { return 0.0; }
  let k = i32(floor((p.x + 0.225) / 1.45));
  if (k < 0 || k > 5) { return 0.0; }
  let q = vec2f(p.x - f32(k) * 1.45, p.y);
  var d = 1e3;
  switch k {
    case 0: { // N
      d = min(min(seg_d(q, vec2f(0.0, 0.0), vec2f(0.0, 2.0)), seg_d(q, vec2f(0.0, 2.0), vec2f(1.0, 0.0))), seg_d(q, vec2f(1.0, 0.0), vec2f(1.0, 2.0)));
    }
    case 1: { // 7
      d = min(seg_d(q, vec2f(0.0, 2.0), vec2f(1.0, 2.0)), seg_d(q, vec2f(1.0, 2.0), vec2f(0.35, 0.0)));
    }
    case 2: { // 4
      d = min(min(seg_d(q, vec2f(0.75, 0.0), vec2f(0.75, 2.0)), seg_d(q, vec2f(0.75, 2.0), vec2f(0.0, 0.65))), seg_d(q, vec2f(0.0, 0.65), vec2f(1.0, 0.65)));
    }
    case 3: { // 1
      d = min(seg_d(q, vec2f(0.55, 0.0), vec2f(0.55, 2.0)), seg_d(q, vec2f(0.55, 2.0), vec2f(0.2, 1.65)));
    }
    case 4: { // T
      d = min(seg_d(q, vec2f(0.0, 2.0), vec2f(1.0, 2.0)), seg_d(q, vec2f(0.5, 2.0), vec2f(0.5, 0.0)));
    }
    default: { // Z
      d = min(min(seg_d(q, vec2f(0.0, 2.0), vec2f(1.0, 2.0)), seg_d(q, vec2f(1.0, 2.0), vec2f(0.0, 0.0))), seg_d(q, vec2f(0.0, 0.0), vec2f(1.0, 0.0)));
    }
  }
  return 1.0 - smoothstep(stroke - aa, stroke + aa, d);
}
// The paint: white, and the scheme picked (bonanza::LIVERIES, livery_style()
// 1: PT.a the main stripe, PT.b its pinstripe, PT.c the tips). In the manner
// of Beech's factory schemes of the 1970s-80s (period-inspired, not traced
// from a drawing; see bonanza::LIVERIES): a broad stripe under the window
// belt from the nose bowl, sweeping up the tail cone and on across the fin
// and rudder at about 39°, a pinstripe over it, coloured wing tips and
// stabiliser tips. The spinner is polished metal. The registration (made up)
// is in large letters low on the side behind the wing, under the stripe, as
// on the A36s in the photographs, both sides reading the right way round.
// Clear of the walkway; the glass, rubber, exhausts and the bare propeller
// are other materials and never come here. Style 0 (none picked, or another
// type flown): plain white with a black registration.
fn livery_bonanza(L: vec3f, aa: f32, pt: u32) -> vec3f {
  var c = WHITE_PAINT;
  if (pt == P_WING) {
    let wk = walkway_bonanza(L, aa);
    if (wk > 0.0) { return mix(c, vec3f(0.035, 0.035, 0.037), wk); }
  }
  let ax = abs(L.x);
  let picked = livery_style() > 0u;
  let main_c = PT.a.rgb;
  let pin_c = PT.b.rgb;
  let tip_c = PT.c.rgb;
  if (picked) {
    // One centre line for the whole stripe, side view: level under the
    // windows (their lower corners at y 0.23), a parabola up the tail cone
    // from z 2.975 meeting the fin's root at z 4.0, y 0.48 at a slope of
    // 0.8, and straight on up the fin. Distance measured square to it.
    let t = clamp(L.z - 2.975, 0.0, 1.025);
    let yc = 0.07 + 0.39 * t * t + 0.8 * max(L.z - 4.0, 0.0);
    let slope = select(0.78 * t, 0.8, L.z > 4.0);
    let d = (L.y - yc) / sqrt(1.0 + slope * slope);
    if (ax < 0.62 && L.z > -2.32 && L.y > -0.3) {
      // Drawn in a little round the nose bowl, where it runs into the inlets.
      let taper = 0.75 + 0.25 * smoothstep(-2.32, -1.95, L.z);
      let hw = 0.062 * taper;
      let band = smoothstep(hw + aa, hw - aa, abs(d));
      let pin = smoothstep(0.011 * taper + aa, 0.011 * taper - aa, abs(d - 0.105 * taper));
      c = mix(c, main_c, band);
      c = mix(c, pin_c, pin);
    }
    // The wing's glass-fibre tip caps beyond the outer rib (bonanza::TIP_RIB).
    if (ax > 4.84 && L.y > -0.5) { c = tip_c; }
    // The stabiliser's rounded tips (outboard of STAB_HALF - 0.17).
    if (ax > 1.685 && L.z > 4.0 && abs(L.y - 0.31) < 0.12) { c = tip_c; }
  }
  // The registration, on both sides low behind the wing (on the right across
  // the aft cargo door, as there): nose-to-tail on the left, tail-to-nose on
  // the right; the stripe's colour, or black.
  if (pt == P_FUSE && ax > 0.2 && L.z > 1.84 && L.z < 2.80 && L.y > -0.27 && L.y < 0.0) {
    let h = 0.21;
    let s = h * 0.5;
    let w = 8.25 * s;
    let tx = (2.32 - L.z) * sign(L.x) + w * 0.5;
    let ink = bon_reg(vec2f(tx, L.y - (-0.137 - s)) / s, 0.17, aa / s + 0.01);
    c = mix(c, select(vec3f(0.012, 0.012, 0.014), main_c, picked), ink);
  }
  return c;
}
// Exhaust soot from the two stacks under the cowl along the belly, oil
// mist from the breather, a tide mark round each fuel filler, scuffs by the step.
fn weather_bonanza(L: vec3f, N: vec3f, base: vec3f, belly: f32) -> vec4f {
  var c = base;
  let ax = abs(L.x);
  let d = L.z + 1.12;
  if (d > -0.05 && L.y < -0.25 && L.z < 3.0 && ax < 0.62) {
    let cx = 0.23 - min(max(d, 0.0), 1.5) * 0.08;
    let spread = 0.04 + max(d, 0.0) * 0.06;
    let streak = nz(vec3f(L.x * 9.0, L.y * 9.0, L.z * 0.4)).r;
    let off = (ax - cx) / spread;
    let soot = exp(-off * off) * exp(-max(d, 0.0) / 1.5) * smoothstep(-0.05, 0.03, d) * sat(belly * 1.6) * (0.5 + 0.7 * streak);
    c = mix(c, vec3f(0.035, 0.03, 0.026), sat(soot * 1.3));
  }
  if (L.y < -0.5 && L.z > -1.2 && L.z < 2.0) {
    let oil = exp(-L.x * L.x / 0.012) * exp(-(L.z + 1.1) / 1.2) * (0.4 + 0.6 * nz(vec3f(L.x * 6.0, 0.0, L.z * 0.6)).b);
    c = mix(c, c * vec3f(0.6, 0.5, 0.34), sat(oil * 0.6));
  }
  let fl = length(vec2f(ax - 1.95, L.z + 0.136));
  if (fl < 0.3 && L.y > -0.3) {
    let f = exp(-fl / 0.07) * (0.4 + 0.6 * nz(vec3f(L.x * 14.0, 0.0, L.z * 14.0)).r) * smoothstep(0.04, 0.05, fl);
    c = mix(c, c * vec3f(0.74, 0.84, 1.0), sat(f * 1.5));
  }
  if (L.x > 0.5 && L.x < 1.25 && L.y > -0.5 && L.y < -0.2 && L.z > -0.4 && L.z < 1.9) {
    let scuff = smoothstep(0.55, 0.9, nz(L * vec3f(5.0, 5.0, 2.0)).g) * sat(N.y * 2.0);
    c = mix(c, c * vec3f(0.80, 0.78, 0.74), scuff * 0.5);
  }
  return vec4f(c, 0.08 * belly);
}
// A flush rivet row along `along`, `across` from it: 0..1 coverage of the head.
fn bon_rivets(along: f32, across: f32, pitch: f32, r: f32) -> f32 { return rivets(along, across, pitch, r); }
fn relief_bonanza(pt0: u32, uv: vec2f, L: vec3f, Nl: vec3f, px: f32) -> vec3f {
  var h = 0.0;
  var dirt = 0.0;
  var rv = 0.0;
  let gw = max(0.0007, px * 0.9);
  let ga = 0.00045 * min(1.0, 0.0012 / gw);
  let rr = 0.0021;
  let rf = 1.0 - smoothstep(rr * 0.5, rr * 1.6, px);
  // The inboard lower wing skin carries the fuselage pattern (so the wheel
  // well can be cut out of it): it gets the wing's seams.
  let pt = select(pt0, 2u, pt0 == 1u && abs(L.x) > 0.5 && Nl.y < -0.7 && L.y < -0.1);
  switch pt {
    case 1u: { // fuselage
      let z = uv.x;
      let s = abs(uv.y);
      // (Each family of seams is drawn once, at the nearest of them: far
      // cheaper for the shader compiler than a seam drawn per entry.)
      var dl = 1.0;
      dl = bon_near(z, -1.118, dl); dl = bon_near(z, 0.368, dl); dl = bon_near(z, 1.074, dl); dl = bon_near(z, 2.299, dl); dl = bon_near(z, 2.794, dl);
      dl = bon_near(z, 3.30, dl); dl = bon_near(z, 3.85, dl); dl = bon_near(z, 4.40, dl); dl = bon_near(z, 4.95, dl); dl = bon_near(z, 5.30, dl);
      var df = 1.0;
      df = bon_near(z, -0.86, df); df = bon_near(z, -0.46, df); df = bon_near(z, 0.05, df); df = bon_near(z, 0.72, df);
      df = bon_near(z, 1.45, df); df = bon_near(z, 1.95, df); df = bon_near(z, 2.55, df); df = bon_near(z, 3.57, df);
      h -= ga * line(dl, gw);
      dirt += line(dl, gw * 2.5);
      rv = max(rv, bon_rivets(s, abs(abs(dl) - 0.011), 0.024, rr) * rf);
      rv = max(rv, bon_rivets(s, abs(df), 0.030, rr) * rf);
      // Longitudinal laps: under the window belt and low on the sides of
      // the cabin; on the tail cone, two laps and stringer rows between.
      let cab = z > -1.12 && z < 2.80 && abs(L.x) > 0.3;
      let dy = select(L.y + 0.30, L.y - 0.19, abs(L.y - 0.19) < abs(L.y + 0.30));
      let ds = select(s - 0.95, s - 0.40, abs(s - 0.40) < abs(s - 0.95));
      let dlong = select(select(1.0, ds, z > 2.79), dy, cab);
      h -= ga * line(dlong, gw);
      dirt += line(dlong, gw * 2.0);
      rv = max(rv, bon_rivets(z, abs(dlong - 0.010), 0.026, rr) * rf);
      let k = (fract(s / 0.16) - 0.5) * 0.16;
      rv = max(rv, bon_rivets(z, k, 0.040, rr * 0.9) * rf * 0.8 * step(2.79, z));
      // The doors on the right (a wider, darker gap); an access panel low on
      // the left of the tail cone (the ELT and battery).
      var dd = 1.0;
      if (L.x > 0.2) { dd = min(abs(door_bonanza(L)), cargo_bonanza(L)); }
      if (L.x < -0.2 && z > 2.3 && z < 2.7) { dd = abs(bon_rect(vec2f(z, L.y), vec2f(2.40, 0.05), vec2f(2.62, 0.22)) - 0.02); }
      h -= ga * 1.8 * line(dd, gw * 1.3);
      dirt += line(dd, gw * 3.0);
    }
    case 2u: { // wing
      let s = abs(uv.x);
      let av = abs(uv.y);
      let c = 2.220 - 0.2135 * min(s, 4.84);
      let xc = av / c;
      let hinge = select(1.0, select(0.79, 0.80, s < 2.86), s > 0.66 && s < 4.81);
      if (s > 0.70 && s < 4.84 && xc < hinge - 0.01) {
        let d = (fract((s - 0.70) / 0.28 + 0.5) - 0.5) * 0.28;
        rv = max(rv, bon_rivets(av, d, 0.026, rr) * rf);
      }
      rv = max(rv, bon_rivets(s, abs(abs(xc - 0.23) * c - 0.011), 0.025, rr) * rf);
      rv = max(rv, bon_rivets(s, abs(xc - 0.62) * c, 0.028, rr) * rf);
      // The leading-edge skin's lap, both surfaces.
      let le = av - 0.12 * c;
      h -= ga * line(le, gw);
      dirt += line(le, gw * 2.0);
      rv = max(rv, bon_rivets(s, abs(le + 0.010), 0.024, rr) * rf);
      // Spanwise splices: at the flap's end, at the tip rib.
      let ds = bon_near(s, 4.84, s - 2.86);
      h -= ga * line(ds, gw);
      dirt += line(ds, gw * 2.0);
      rv = max(rv, bon_rivets(av, abs(abs(ds) - 0.011), 0.024, rr) * rf);
      if (uv.y < 0.0) {
        // The fuel cell access plates under the leading edge.
        let q = vec2f(bon_near(s, 1.95, bon_near(s, 1.45, s - 0.95)), av - 0.13 * c);
        let o = bon_rect(q, vec2f(-0.09, -0.05), vec2f(0.09, 0.05)) - 0.02;
        h -= ga * 1.4 * line(o, gw * 1.2);
        dirt += line(o, gw * 2.5);
        rv = max(rv, bon_rivets(atan2(q.y, q.x) * 0.1, abs(o + 0.012), 0.009, rr * 1.4) * rf);
      } else if (L.x > 0.62 && L.x < 1.18 && xc > 0.17 && xc < 0.75) {
        // The walkway's grit.
        h += 0.0005 * nz(L * 180.0).r * (1.0 - smoothstep(0.0003, 0.0012, px));
      }
    }
    case 5u: { // stabiliser and fin
      let fin = abs(Nl.x) > 0.7;
      let s = select(abs(uv.x), uv.x, fin);
      let av = abs(uv.y);
      var c = 0.0;
      var hinge = 0.0;
      if (fin) {
        let y = 0.42 + s;
        let le = 4.293 + 0.7225 * (y - 0.804);
        c = 5.461 + 0.18 * (y - 0.29) - le;
        hinge = 4.978 + 0.36 * (y - 0.41) - le;
        let d = (fract((s - 0.10) / 0.25 + 0.5) - 0.5) * 0.25;
        if (av < hinge - 0.02 && s > 0.05) { rv = max(rv, bon_rivets(av, d, 0.024, rr) * rf); }
      } else {
        let a = min(s / 1.685, 1.0);
        let le = 4.293 + 0.177 * a;
        c = 5.461 - 0.152 * a - le;
        hinge = 4.928 - le;
        // Rib stations (shop manual, 7.28 .. 66.55 in out).
        var d = bon_near(s, 0.185, s - 0.387);
        d = bon_near(s, 0.648, d); d = bon_near(s, 0.908, d); d = bon_near(s, 1.168, d); d = bon_near(s, 1.429, d); d = bon_near(s, 1.690, d);
        if (av < hinge - 0.02) { rv = max(rv, bon_rivets(av, abs(d), 0.024, rr) * rf); }
      }
      rv = max(rv, bon_rivets(s, abs(av - 0.22 * c), 0.024, rr) * rf);
      rv = max(rv, bon_rivets(s, abs(av - (hinge - 0.02)), 0.026, rr) * rf);
    }
    case 3u: { // control surfaces: rib rows and the spar along the nose
      let s = abs(uv.x);
      let av = abs(uv.y);
      let d = (fract(s / 0.16) - 0.5) * 0.16;
      rv = max(rv, bon_rivets(av, abs(d), 0.028, rr) * rf * 0.9);
      dirt += 0.15 * line(abs(d), gw * 2.0);
    }
    case 4u: { // cowling
      let fwd = L.z > -2.29;
      if (fwd && L.z < -1.10) {
        // The nose bowl's joint, the firewall edge.
        let dz = bon_near(L.z, -1.125, L.z + 2.032);
        h -= ga * 1.4 * line(dz, gw);
        dirt += line(dz, gw * 2.5);
        if (L.z > -2.032) {
          // The engine compartment doors: their bottom edges, the piano hinge on top.
          let dy = L.y + 0.15;
          h -= ga * 1.5 * line(dy, gw);
          dirt += line(dy, gw * 2.5);
          if (L.y > 0.2) {
            let hx = abs(L.x) - 0.006;
            h -= ga * 1.2 * line(hx, gw);
            dirt += line(hx, gw * 2.0);
            let kn = step(0.5, fract(L.z / 0.025)) * line(L.x, 0.004);
            h += 0.0002 * kn;
            dirt += 0.3 * kn;
            // The oil door, left of the hinge.
            let o = bon_rect(vec2f(L.z, L.x), vec2f(-1.66, -0.24), vec2f(-1.44, -0.10)) - 0.02;
            h -= ga * 1.4 * line(o, gw);
            dirt += line(o, gw * 2.0);
          }
          // The louvre panels' outlines.
          let o = bon_rect(vec2f(L.z, L.y), vec2f(-1.97, -0.32), vec2f(-1.54, -0.10)) - 0.01;
          h -= ga * 1.3 * line(o, gw);
          dirt += line(o, gw * 2.0);
        }
        // Camloc-row and frame rivets along the door edges.
        rv = max(rv, bon_rivets(L.z, abs(L.y + 0.15 + 0.012), 0.03, rr) * rf * step(-2.03, L.z));
      }
    }
    case 6u: { // tyre tread: circumferential grooves
      var c = vec3f(sign(L.x) * 1.457, -0.908, 0.404);
      var r = 0.222;
      var g = vec2f(0.022, 0.050);
      if (L.z < -1.0) { c = vec3f(0.0, -1.07, -2.05); r = 0.18; g = vec2f(0.016, 0.038); }
      let ax = abs(L.x - c.x);
      let rad = length(L.yz - c.yz);
      if (rad > r * 0.9) {
        let gd = min(abs(ax - g.x), abs(ax - g.y));
        h -= 0.002 * line(gd, max(0.003, px));
        dirt += line(gd, max(0.004, px));
      }
    }
    default: {}
  }
  // Flush rivets: barely proud of the skin; the ring of grime round each shows them.
  h += rv * 0.00006;
  return vec3f(h, sat(dirt) * min(1.0, 0.0022 / gw), rv);
}

// ---------------------------------------------------------------- the Archer (kind 17, aircraft/pa28)
// A riveted aluminium semi-monocoque with a glassfibre cowling, wing tips
// and wheel fairings (no rivets on those), beaded skins on the stabilator,
// rudder, ailerons and flaps, one cabin door and a baggage door on the
// right. Body frame; uv as pa28/mod.rs builds it (fuselage: station z, arc
// from the top; wing and tail: span station, signed chord distance). Window
// and door outlines: keep in step with pa28::window, DOOR and BAGGAGE.
// (No loops, as the Bonanza's code above: see its note.)

fn window_pa28(p: vec3f) -> f32 {
  let zy = vec2f(p.z, p.y);
  var d = sd_poly(zy, array<vec2f, 5>(vec2f(-0.93, 0.44), vec2f(-0.55, 0.30), vec2f(-0.235, 0.72), vec2f(-0.20, 0.86), vec2f(-0.97, 0.86)), 5) + 0.01;
  let wr = 0.05; // pa28::WIN_R
  d = max(d, p.z - (-0.42 + 0.60 * p.x * p.x));
  if (abs(p.x) > 0.30 && p.y < 0.76) {
    d = min(d, sd_poly(zy, array<vec2f, 5>(vec2f(-0.27, 0.36), vec2f(0.41, 0.36), vec2f(0.41, 0.625), vec2f(-0.115, 0.625), vec2f(-0.285, 0.385)), 5) - wr);
    d = min(d, bon_rect(zy, vec2f(0.615, 0.30), vec2f(1.06, 0.545)) - wr);
    d = min(d, bon_rect(zy, vec2f(1.27, 0.265), vec2f(1.60, 0.41)) - wr);
  }
  return d;
}
// The cabin door and the baggage door (right side): distance to their outlines.
fn door_pa28(L: vec3f) -> f32 {
  return sd_poly(vec2f(L.z, L.y), array<vec2f, 5>(vec2f(-0.50, -0.17), vec2f(0.52, -0.17), vec2f(0.52, 0.77), vec2f(-0.16, 0.77), vec2f(-0.52, 0.30)), 5);
}
fn baggage_pa28(L: vec3f) -> f32 {
  return bon_rect(vec2f(L.z, L.y), vec2f(1.18 + 0.03, -0.37 + 0.03), vec2f(1.69 - 0.03, 0.17 - 0.03)) - 0.03;
}
// The wing's leading edge (z) and chord at span station s (pa28::wing_sect).
fn pa28_le(s: f32) -> f32 { return -0.32004 - 0.391 * max(1.24 - s, 0.0) + 0.0916 * max(s - 2.68, 0.0); }
fn pa28_chord(s: f32) -> f32 { return 1.6 - 0.1018 * max(s - 2.68, 0.0) + 0.32004 + pa28_le(s); }
// The black non-slip walk on the right wing root, from the trailing edge
// forward past the door.
fn walkway_pa28(L: vec3f, aa: f32) -> f32 {
  if (L.x < 0.55 || L.x > 1.15) { return 0.0; }
  let le = pa28_le(L.x);
  let c = pa28_chord(L.x);
  let xc = (L.z - le) / c;
  let chord_y = -0.40 + 0.1228 * L.x - (L.z - le) * 0.03;
  if (L.y < chord_y + 0.01) { return 0.0; }
  let e = min(min(L.x - 0.60, 1.08 - L.x), min(xc - 0.22, 0.83 - xc) * c);
  return smoothstep(-aa, aa, e);
}
// Thin parallel stripes: `n` of them `pitch` apart, each `w` wide, the first
// centred on d = 0 (d: distance across them). Ink coverage.
fn pa28_pins(d: f32, n: f32, pitch: f32, w: f32, aa: f32) -> f32 {
  let k = clamp(round(d / pitch), 0.0, n - 1.0);
  return smoothstep(w * 0.5 + aa, w * 0.5 - aa, abs(d - k * pitch));
}
// The registration (the scheme's title), slanted block letters centred at
// (zc, yc) on each side of the fuselage, `h` tall, reading the right way
// round on both sides.
fn pa28_reg(L: vec3f, zc: f32, yc: f32, h: f32, aa: f32) -> f32 {
  if (abs(L.x) < 0.08 || abs(L.y - yc) > h * 0.75 || abs(L.z - zc) > h * 4.2) { return 0.0; }
  let x = (L.z - zc) * -sign(L.x) - (L.y - yc) * 0.22;
  return title_ink(vec2f(x, L.y), vec2f(0.0, yc), h, 0.205, aa);
}
// The paint (pa28::LIVERIES; PT.a the lower colour or the stripe, PT.b the
// upper colour, PT.c the pinstripes, PT.d the registration's letters):
// style 1, as N343MM wears it: the upper colour over the top of the
// fuselage, the cowling, the wings and the stabilator, the lower colour
// below a band of five thin pinstripes that runs from the nose to the tail
// under the windows, the fin's upper half in the lower colour above the
// same pinstripes sloping across it, the wing tips and the lower halves of
// the wheel fairings in the lower colour, the registration large on the
// aft fuselage; style 2, a generic club scheme: the upper colour all over,
// a broad cheat line and a thin one under it, a band across the fin,
// coloured tips and fairings. Style 0 (none picked, or another type flown):
// plain white. The manufacturer's emblem and model script are not drawn.
// The glass, rubber, exhaust, the polished spinner and the bare propeller
// are other materials and never come here.
fn livery_pa28(L: vec3f, aa: f32, pt: u32) -> vec3f {
  var c = WHITE_PAINT;
  let style = livery_style();
  let ax = abs(L.x);
  if (style > 0u) { c = PT.b.rgb; }
  if (pt == P_WING) {
    let wk = walkway_pa28(L, aa);
    if (wk > 0.0) { return mix(c, vec3f(0.035, 0.035, 0.037), wk); }
  }
  if (style == 0u) { return c; }
  let low = PT.a.rgb;
  let pin = PT.c.rgb;
  let roof = 0.815 - 0.1325 * (L.z - 0.08);
  if (L.y < -0.53) {
    // The wheel fairings: split a little above the axles.
    let d = L.y + 0.735;
    c = mix(c, low, smoothstep(aa, -aa, d));
    if (style == 1u) { c = mix(c, pin, pa28_pins(d - 0.012, 3.0, 0.016, 0.006, aa)); }
    return c;
  }
  if (L.z > 2.6 && L.y > roof + 0.012 && ax < 0.09) {
    // The fin and rudder: a boundary sloping up aft.
    let d = (L.y - (0.70 + 0.42 * (L.z - 4.2))) * 0.922;
    if (style == 1u) {
      c = mix(c, low, smoothstep(0.094 - aa, 0.094 + aa, d));
      c = mix(c, pin, pa28_pins(d, 5.0, 0.019, 0.008, aa));
    } else {
      c = mix(c, low, smoothstep(0.075 + aa, 0.075 - aa, abs(d)));
      c = mix(c, pin, smoothstep(0.012 + aa, 0.012 - aa, abs(d + 0.115)));
    }
    return c;
  }
  if (pt == P_WING || pt == P_CTRL || ax > 0.62) {
    // Wings, stabilator, strut fairings: the upper colour; the wing's
    // glassfibre tips beyond the outer rib (pa28::TIP_RIB) in the lower.
    if (ax > 5.22) { c = low; }
    return c;
  }
  // The fuselage and cowling.
  if (style == 1u) {
    let d = L.y - 0.085;
    c = mix(low, c, smoothstep(-aa, aa, d));
    c = mix(c, pin, pa28_pins(d - 0.008, 5.0, 0.019, 0.008, aa));
    c = mix(c, PT.d.rgb, pa28_reg(L, 2.70, -0.125, 0.25, aa));
  } else {
    // The cheat line: pointed at the nose, level under the windows.
    let taper = smoothstep(-2.13, -1.70, L.z);
    let d = L.y - 0.07;
    c = mix(c, low, smoothstep(0.065 * taper + aa, 0.065 * taper - aa, abs(d)));
    c = mix(c, pin, smoothstep(0.011 * taper + aa, 0.011 * taper - aa, abs(d + 0.105 * taper)));
    c = mix(c, PT.d.rgb, pa28_reg(L, 2.62, 0.285, 0.17, aa));
  }
  return c;
}
// (How metallic the paint is, its wear, relief and finish: skinpa28.wgsl.)

// ---------------------------------------------------------------- helicopters

// A helicopter's main rotor turning too fast to follow (airframe.rs
// pat::BLADE on mat::PROPDISC, rotorcraft::blur_disc; O.rotor from
// `Plane::rotor_draw`): each point of the disc is covered by a blade for the
// share of the frame's exposure the blade spent over it. The blades
// themselves are drawn solid under it; blade i's middle is at blade 0's drawn
// azimuth (rotor[1].x) plus i spacings, and its streak reaches half of
// rotor[1].y radians (its sweep while the frame was exposed) either side of
// it, thinning away from it, as strong as rotor[1].z. Under the streaks lies
// the faint even haze the turning blades average to (their share of each ring).
// Broken blades (rotor[1].w, base 3 per blade: 1 its outer half gone, 2
// gone) leave their share out where they no longer reach; their colour is
// the vertex's, their tips lighter (the caps), the chord its alpha, the blade
// count the vertex's wear and the radius its extra.
fn rotor_disc(in: VOut, lit: vec3f, px: f32) -> vec4f {
  let n = in.mat.z;
  let big = max(in.mat.w, 0.1);
  let r = length(in.uv);
  let s = r / big;
  if (s > 1.0 || n < 0.5) { discard; }
  let psi = atan2(in.uv.y, in.uv.x);
  // (a tail fan's blur, the same over a small disc: square tips, all one
  // colour, its blades unevenly spaced by rotor[2].w)
  let fan = big < 2.0;
  let tip = select(sat((s - 0.926) / 0.074), 0.0, fan);
  let w = in.col.a * (1.0 - 0.6 * tip * tip) / max(r, 0.05);
  let sweep = max(O.rotor[1].y, 1e-3);
  var code = u32(O.rotor[1].w + 0.5);
  let nb = u32(n + 0.5);
  var cov = 0.0;
  var mean = 0.0;
  for (var i = 0u; i < 12u; i++) {
    if (i >= nb) { break; }
    let st = code % 3u;
    code = code / 3u;
    let reach = select(select(1.0, 0.5, st == 1u), 0.0, st == 2u);
    if (s > reach) { continue; }
    mean += w / 6.2831853;
    let even = f32(i) * 6.2831853 / n;
    let c = O.rotor[1].x + even + select(0.0, O.rotor[2].w * sin(2.0 * even), fan);
    // how far round from the blade's middle, either way
    let d = abs(fract((c - psi) / 6.2831853 + 0.5) - 0.5) * 6.2831853;
    let hw = 0.5 * w;
    let t = sat((d - hw) / (0.5 * sweep));
    cov = max(cov, min(1.0, w / sweep) * (1.0 - t) * (1.0 - t));
  }
  let k = mean * 0.55 + cov * 0.85 * sat(O.rotor[1].z);
  let edge = (1.0 - smoothstep(0.985, 1.0, s)) * select(smoothstep(0.42, 0.52, r), smoothstep(0.15, 0.17, r), fan);
  // (the H145's are amber)
  let col = mix(in.col.rgb, select(vec3f(0.45, 0.45, 0.46), vec3f(0.50, 0.27, 0.05), kind() == 18u), select(smoothstep(0.92, 0.935, s), 0.0, fan));
  let alpha = sat(k * O.tint.x * edge);
  let _p = px;
  return vec4f(col * lit * alpha, alpha);
}

// The Airbus H145 (D-3), kind 18: its glazing and doors as h145/exterior.rs
// has them (keep in step with `window`, `door_at`), in [R]'s coordinates
// d (m aft of the nose) and h (m over the ground): body z + 3.50, y + 1.55.
fn h145_pillar(h: f32) -> f32 { return 1.03 + (h - 1.42) * 0.69; }
fn h145_rect(p: vec2f, lo: vec2f, hi: vec2f) -> f32 {
  let c = (lo + hi) * 0.5;
  let q = abs(p - c) - (hi - lo) * 0.5;
  return length(max(q, vec2f(0.0))) + min(max(q.x, q.y), 0.0);
}
fn window_h145(p: vec3f) -> f32 {
  let d = p.z + 3.50;
  let h = p.y + 1.55;
  let ax = abs(p.x);
  let q = vec2f(d, h);
  // The windscreen, less the nose cap and the centre post; the chin windows.
  let fwd = d - (h145_pillar(h) - 0.05);
  let top = d - (1.45 - 0.15 * p.x * p.x);
  let r = max(0.25 - abs(fwd - top), 0.0);
  var w = max(fwd, top) + r * r;
  let flare = clamp((0.80 - d) / 0.55, 0.0, 1.0);
  w = max(w, 0.042 + 0.10 * flare * flare - ax);
  w = max(w, max(1.410 - h, 0.27 - d));
  if (ax > 0.17) {
    w = min(w, sd_poly(q, array<vec2f, 5>(vec2f(0.29, 1.21), vec2f(0.90, 1.27), vec2f(0.84, 1.10), vec2f(0.70, 0.985), vec2f(0.50, 0.975)), 5) - 0.03);
  }
  if (ax > 0.40) {
    w = min(w, sd_poly(q, array<vec2f, 5>(vec2f(1.15, 1.44), vec2f(1.88, 1.44), vec2f(1.88, 2.05), vec2f(1.66, 2.09), vec2f(1.36, 1.75)), 5) - 0.04);
    w = min(w, h145_rect(q, vec2f(2.07, 1.45), vec2f(2.93, 1.95)) - 0.05);
    w = min(w, h145_rect(q, vec2f(3.35, 1.46), vec2f(3.96, 1.83)) - 0.05);
    w = min(w, sd_poly(q, quad(vec2f(4.27, 1.46), vec2f(4.47, 1.46), vec2f(4.62, 1.83), vec2f(4.27, 1.86)), 4) - 0.035);
  }
  if (ax > 0.10) {
    w = min(w, sd_poly(q, quad(vec2f(5.28, 1.24), vec2f(5.66, 1.23), vec2f(5.95, 1.70), vec2f(5.55, 1.71)), 4) - 0.035);
  }
  return w;
}
// Distance to the doors' outlines (their gaps): the pilots' doors, the
// sliding doors, the clamshells (and the seam between them on the centreline).
fn door_h145(L: vec3f) -> f32 {
  let q = vec2f(L.z + 3.50, L.y + 1.55);
  var g = 1.0;
  if (abs(L.x) > 0.45) {
    // (the pilots': its front edge upright under the belt, its sill rising forward)
    g = min(g, abs(sd_poly(q, array<vec2f, 5>(vec2f(0.97, 1.105), vec2f(1.955, 0.938), vec2f(1.955, 2.17), vec2f(1.5475, 2.17), vec2f(0.97, 1.333)), 5)));
    g = min(g, abs(h145_rect(q, vec2f(1.965, 0.88), vec2f(3.07, 2.125))));
  }
  let clam = sd_poly(q, array<vec2f, 5>(vec2f(4.58, 0.72), vec2f(7.0, 0.72), vec2f(7.0, 1.78), vec2f(4.98, 1.78), vec2f(4.58, 1.22)), 5);
  g = min(g, abs(clam));
  if (clam < 0.0) { g = min(g, abs(L.x)); }
  return g;
}
// The scheme's break: level under the window belt, sweeping up over the
// clamshells to the boom, then low along it (its title above).
fn h145_break(d: f32) -> f32 {
  if (d > 6.2) { return 2.00 - 0.032 * (d - 6.2); }
  return 1.245 + 0.755 * smoothstep(3.7, 6.35, d) / 0.9909;
}
// The black every H145 has whatever its scheme: the nose cap, the frames of
// the windscreen and the chin windows, and the belt the cabin's windows sit
// in (negative inside; h145/details.rs [P1], [P4], [P5]). An irregular
// outline in the side view, walked round as sd_poly does.
fn belt_h145(L: vec3f) -> f32 {
  let q = vec2f(L.z + 3.50, L.y + 1.55);
  if (q.x > 5.0 || q.y < 0.7) { return 1.0; }
  var v = array<vec2f, 14>(
    vec2f(-0.2, 1.17), vec2f(0.10, 1.115), vec2f(0.24, 1.03), vec2f(0.40, 0.935), vec2f(0.56, 0.895), vec2f(0.73, 0.905), vec2f(0.86, 1.02), vec2f(0.95, 1.20),
    vec2f(1.06, 1.36), vec2f(4.555, 1.36), vec2f(4.80, 1.93), vec2f(4.30, 2.06), vec2f(3.00, 2.155), vec2f(1.50, 2.235));
  var m = dot(q - v[0], q - v[0]);
  var sg = 1.0;
  var j = 13;
  // (the front of the outline is open upward: the windscreen's header bounds it there)
  for (var i = 0; i < 14; i++) {
    let e = v[j] - v[i];
    let w = q - v[i];
    let b = w - e * clamp(dot(w, e) / dot(e, e), 0.0, 1.0);
    if (i != 0) { m = min(m, dot(b, b)); }
    let c1 = q.y >= v[i].y;
    let c2 = q.y < v[j].y;
    let c3 = e.x * w.y > e.y * w.x;
    if ((c1 && c2 && c3) || (!c1 && !c2 && !c3)) { sg = -sg; }
    j = i;
  }
  let side = sg * sqrt(m);
  // over the belt's top edge, forward: everything up to the header behind the glass
  let head = max(q.x - (1.505 - 0.15 * L.x * L.x), min(1.36, 1.15 + 0.42 * q.x) - q.y);
  return min(side, head);
}
// The title (the scheme's name) along the tail boom, both sides reading
// toward the nose's side as one walks along it.
fn h145_title(L: vec3f, aa: f32) -> f32 {
  let d = L.z + 3.50;
  let h = L.y + 1.55;
  if (abs(L.x) < 0.05 || d < 6.5 || d > 9.0 || abs(h - 2.14) > 0.16) { return 0.0; }
  let x = (d - 7.70) * -sign(L.x);
  return title_ink(vec2f(x, h), vec2f(0.0, 2.14), 0.18, 0.235, aa);
}
// The paint (h145::LIVERIES; all fictional): style 0 factory white; 1 an
// air rescue scheme, PT.a below the break, PT.b above it, a band of PT.c
// along it, the title in PT.d on the boom and the fin's top in PT.b; 2 a
// police scheme, PT.a above, PT.b below, a two-row check of PT.c and PT.a
// along the break, the title in PT.d; 3 an executive scheme, PT.a below,
// PT.b above, two thin pinstripes of PT.c, no title. The rotor's dome is
// the upper colour. Glass, the skids, the blades, the exhausts and the
// lenses are other materials and never come here.
fn livery_h145(L: vec3f, aa: f32, pt: u32) -> vec3f {
  var c = scheme_h145(L, aa, pt);
  if (pt != P_FUSE) { return c; }
  c = mix(c, H145_BLACK, smoothstep(aa, -aa, belt_h145(L)));
  // The orange surrounds of the doors' handles, which rescue crews look for.
  if (livery_style() == 1u && abs(L.x) > 0.45) {
    let q = vec2f(L.z + 3.50, L.y - (1.36 - 1.55));
    let o = min(length((q - vec2f(1.850, 0.0)) / vec2f(0.092, 0.058)), length((q - vec2f(2.960, 0.0)) / vec2f(0.092, 0.058)));
    c = mix(c, vec3f(0.78, 0.13, 0.008), smoothstep(aa, -aa, (o - 1.0) * 0.07));
  }
  return c;
}
const H145_BLACK = vec3f(0.0065, 0.0068, 0.0075);
fn scheme_h145(L: vec3f, aa: f32, pt: u32) -> vec3f {
  let style = livery_style();
  if (style == 0u) { return WHITE_PAINT; }
  let d = L.z + 3.50;
  let h = L.y + 1.55;
  let br = h145_break(d);
  let e = h - br;
  var lo = PT.a.rgb;
  var hi = PT.b.rgb;
  if (style == 2u) { lo = PT.b.rgb; hi = PT.a.rgb; }
  var c = mix(lo, hi, smoothstep(-aa, aa, e));
  if (d > 9.3) {
    // The shroud and the fin: the lower colour, the fin's top the upper.
    if (style == 1u) { c = mix(lo, hi, smoothstep(-aa, aa, h - (3.04 - 0.11 * (d - 9.95)))); } else { c = lo; }
    if (style == 2u) { c = hi; }
  }
  // The stabiliser: the lower colour, the police scheme's the upper, no band.
  if (pt == P_TAIL && abs(L.x) > 0.205 && d > 8.5 && d < 9.3) { return select(lo, hi, style == 2u); }
  if (style == 1u && d <= 9.3) {
    c = mix(c, PT.c.rgb, smoothstep(0.045 + aa, 0.045 - aa, abs(e - 0.07)));
  }
  if (style == 2u && d <= 9.3 && d > 0.6) {
    // The check: two rows of squares along the break.
    let sq = 0.085;
    let row = floor((e + sq) / sq);
    if (row >= 0.0 && row < 2.0) {
      let col = floor(d / sq);
      let k = (u32(col) + u32(row)) % 2u;
      c = select(PT.a.rgb, PT.c.rgb, k == 0u);
    }
  }
  if (style == 3u && d <= 9.3) {
    c = mix(c, PT.c.rgb, smoothstep(0.007 + aa, 0.007 - aa, abs(e - 0.03)));
    c = mix(c, PT.c.rgb, smoothstep(0.004 + aa, 0.004 - aa, abs(e - 0.06)));
  }
  if (style == 1u || style == 2u) {
    c = mix(c, PT.d.rgb, h145_title(L, aa));
  }
  return c;
}
// Soot from the exhausts along the cowlings and the boom, grime on the belly.
fn weather_h145(L: vec3f, N: vec3f, base: vec3f, belly: f32) -> vec4f {
  var c = base;
  let d = L.z + 3.50;
  let h = L.y + 1.55;
  let e = d - 5.35;
  if (e > 0.0 && e < 3.2 && h > 1.9) {
    let hc = 2.50 - 0.09 * e;
    let spread = 0.09 + 0.06 * e;
    let streak = nz(vec3f(L.x * 3.0, h * 9.0, d * 0.4)).r;
    let soot = exp(-pow((h - hc) / spread, 2.0)) * exp(-e / 1.4) * (0.5 + 0.6 * streak);
    c = mix(c, vec3f(0.03, 0.028, 0.025), sat(soot * 0.8));
  }
  return vec4f(c, 0.06 * belly);
}
// The seams of the skins: the distance to the nearest (x), the nearest row of
// quarter-turn fasteners' heads beside one (y: the dome of a head, 0..1) and
// the flush rivets, painted over (z: 0..1). The doors' gaps are door_h145's;
// the latches, screws and vents are modelled (h145/details.rs, whose [P1] to
// [P3] are the photographs these places are from).
fn h145_flush(along: f32, across: f32) -> f32 { return rivets(along, across, 0.026, 0.0030); }
fn seams_h145(pt: u32, L: vec3f, rr: f32) -> vec3f {
  let d = L.z + 3.50;
  let h = L.y + 1.55;
  let ax = abs(L.x);
  var seam = 1.0;
  var rv = 0.0;
  var fl = 0.0;
  if (pt == P_FUSE) {
    // the nose cap's joint, the belly panels
    if (h < 1.66) { seam = min(seam, abs(d - 0.240)); }
    if (h < 0.72 && d > 1.0 && d < 4.4) {
      let keel = abs(ax - 0.55);
      seam = min(seam, keel);
      rv = max(rv, rivets(d, keel - 0.020, 0.14, rr));
      fl = max(fl, h145_flush(d, abs(ax - 0.18)));
      for (var i = 0; i < 4; i++) {
        let s = abs(d - array<f32, 4>(1.35, 2.35, 3.30, 4.25)[i]);
        if (ax < 0.55) { seam = min(seam, s); rv = max(rv, rivets(L.x, s - 0.020, 0.11, rr)); }
        fl = max(fl, h145_flush(L.x, abs(s - 0.045)));
      }
    }
    if (ax > 0.45) {
      // The riveted cabin frame aft of the sliding door: upright rows at the
      // frames either side of the windows, double rows along their sills and
      // over them, and the stringers lower down.
      if (d > 3.04 && d < 4.56 && h > 0.74 && h < 2.16) {
        for (var i = 0; i < 4; i++) {
          let x = abs(d - array<f32, 4>(3.150, 3.235, 4.090, 4.165)[i]);
          fl = max(fl, h145_flush(h, x));
        }
        fl = max(fl, h145_flush(d, abs(h - 1.385)));
        fl = max(fl, h145_flush(d, abs(h - 1.945)));
        fl = max(fl, h145_flush(d, abs(h - 1.005)));
        fl = max(fl, h145_flush(d, abs(h - 0.840)));
      }
      // under the doors, along the sill
      if (d > 1.0 && d < 3.04) { fl = max(fl, h145_flush(d, abs(abs(h - 0.800) - 0.016))); }
      // the panels under the windows
      seam = min(seam, abs(h145_rect(vec2f(d, h), vec2f(3.125, 1.12), vec2f(3.200, 1.245)) - 0.008));
      seam = min(seam, abs(h145_rect(vec2f(d, h), vec2f(3.305, 1.06), vec2f(3.465, 1.235)) - 0.012));
      seam = min(seam, abs(h145_rect(vec2f(d, h), vec2f(4.165, 1.07), vec2f(4.495, 1.21)) - 0.012));
      seam = min(seam, abs(length(vec2f(d - 4.46, h - 1.345)) - 0.050));
    }
    // the joint over the clamshells
    if (d > 4.6 && d < 6.1) { fl = max(fl, h145_flush(d, abs(h - 1.820))); }
  }
  if (pt == P_COWL) {
    // the cowlings' joints: the fairing's, the intake's edge, the gearbox
    // and engine doors', the aft cowling's
    for (var i = 0; i < 5; i++) {
      let s = abs(d - array<f32, 5>(1.95, 3.00, 3.32, 4.09, 4.99)[i]);
      seam = min(seam, s);
      if (i != 2) { rv = max(rv, rivets(h + ax, s - 0.020, 0.095, rr)); }
    }
    // the split along the top, and the aft cowling's access panel
    if (d > 3.32 && d < 4.99) { seam = min(seam, abs(ax - 0.13)); rv = max(rv, rivets(d, abs(ax - 0.13) - 0.020, 0.16, rr) * step(2.6, h)); }
    seam = min(seam, abs(h145_rect(vec2f(d, h), vec2f(5.47, 2.14), vec2f(5.78, 2.34))));
  }
  if (pt == P_TAIL) {
    let a = min(abs(d - 6.24), abs(d - 9.30));
    if (d < 9.5) {
      seam = min(seam, a);
      rv = max(rv, rivets(atan2(L.y - 0.55, L.x) * 0.19, a - 0.018, 0.052, rr));
      fl = max(fl, h145_flush(atan2(L.y - 0.55, L.x) * 0.19, abs(a - 0.045)));
    }
    if (d > 6.3 && d < 9.25 && ax < 0.21) {
      // the boom: the rows down its frames and along its lower panels, the
      // hatches under it
      let low = L.y - mix(0.385, 0.265, (d - 6.3) / 2.95);
      fl = max(fl, h145_flush(d, abs(low - 0.055)));
      fl = max(fl, h145_flush(d, abs(low - 0.155)) * step(7.6, d));
      for (var i = 0; i < 3; i++) {
        fl = max(fl, h145_flush(atan2(L.y - 0.55, L.x) * 0.19, abs(d - array<f32, 3>(7.05, 7.95, 8.58)[i])));
      }
      if (L.y < 0.45) {
        seam = min(seam, abs(h145_rect(vec2f(d, L.x), vec2f(7.98, -0.05), vec2f(8.16, 0.05)) - 0.03));
        seam = min(seam, abs(h145_rect(vec2f(d, L.x), vec2f(8.30, -0.05), vec2f(8.52, 0.05)) - 0.03));
      }
    }
    if (d > 9.5) {
      // the fin's cap, the fin's root on the shroud, the drive shaft's
      // oval cover where the boom runs into the shroud, the ventral joint
      if (h > 2.7) {
        seam = min(seam, abs(h - 3.745));
        seam = min(seam, abs(h - 2.93));
        fl = max(fl, h145_flush(d, abs(abs(h - 2.93) - 0.020)));
      }
      let q = rot2(vec2f(d - 9.74, h - 1.69), 0.60) / vec2f(0.16, 0.055);
      seam = min(seam, abs(length(q) - 1.0) * 0.055);
      if (h < 1.6) {
        let s = abs(length(vec2f(d - 10.52, h - 2.05)) - 0.735);
        if (d > 10.0 && d < 11.1) { fl = max(fl, h145_flush(d, s)); }
      }
    }
    // the stabiliser's caps
    if (ax > 0.9) { seam = min(seam, abs(ax - 1.315)); fl = max(fl, h145_flush(d, abs(ax - 1.10)) ); }
  }
  return vec3f(seam, rv, fl);
}
// The composite skins' relief: the doors' gaps and the panel seams sunk in,
// the fasteners' heads, and the paint itself, which is not the glassy flat
// of a plastic toy: orange peel at a few millimetres, and the slow waviness
// that moulded skins over honeycomb have, which makes the reflections swim.
fn relief_h145(pt: u32, uv: vec2f, L: vec3f, Nl: vec3f, px: f32) -> vec3f {
  let gw = max(0.0022, px * 0.9);
  let rr = 0.0065;
  let rf = 1.0 - smoothstep(rr * 0.6, rr * 2.0, px);
  let s = seams_h145(pt, L, rr);
  let dg = door_h145(L);
  var hgt = -0.0011 * line(dg, gw * 1.6) * min(1.0, 0.0035 / gw);
  hgt -= 0.0006 * line(s.x, gw) * min(1.0, 0.0022 / gw);
  let rv = s.y * rf;
  hgt += rv * 0.0005;
  // (flush rivets: a faint dimple round each, only seen from close by)
  let ff = 1.0 - smoothstep(0.0012, 0.0042, px);
  hgt -= smoothstep(0.0, 0.5, s.z) * 0.00022 * ff;
  hgt += (nz(L * 1.3).r - 0.5) * 0.0011 + (nz(L * 3.7).g - 0.5) * 0.00028;
  hgt += (nz(L * 38.0).b - 0.5) * 0.00002 * (1.0 - smoothstep(0.001, 0.005, px));
  let dirt = line(dg, gw * 2.2) + 0.8 * line(s.x, gw * 1.6);
  let _n = Nl;
  let _u = uv;
  return vec3f(hgt, sat(dirt + 0.35 * smoothstep(0.0, 0.3, s.z) * ff), rv);
}
// The clear coat over the H145's paint (lit in the main shading): what it
// reflects seen square on, and its roughness. Polyurethane lacquer (n 1.5)
// gives 0.04; more here, by eye, as the sky it mirrors is softer
// than a real one, with its clouds and edges.
const COAT_F0: f32 = 0.13;
const COAT_ROUGH: f32 = 0.075;
// The horizon in the lacquer: env_reflect fades the ground into the haze over
// some 17 degrees, too soft to see as a line. Here the land and sea below it
// darken at once, the sky just above it brightens: the edge that runs along
// the flanks of anything lacquered. By eye.
fn coat_horizon(R: vec3f, upn: vec3f) -> f32 {
  let u = dot(R, upn);
  return mix(0.45, 1.0, smoothstep(-0.05, 0.015, u)) + 0.5 * smoothstep(-0.02, 0.03, u) * smoothstep(0.45, 0.03, u);
}
// What the surfaces are made of (called after the materials; h145/exterior.rs
// and rotor.rs build them). Colours and finishes est. from photographs of
// D-3s in service.
fn finish_h145(f0: Finish320, id: u32, pt: u32, L: vec3f, Nl: vec3f, uv: vec2f, wear: f32, rel: vec3f, px: f32) -> Finish320 {
  var f = f0;
  let d = L.z + 3.50;
  let h = L.y + 1.55;
  if (pt == P_BLADE) {
    // A composite blade: uv.x the span fraction, uv.y metres ahead of the
    // quarter chord. (The cuff, inboard, keeps its vertex colours.)
    let r = uv.x * 5.40;
    let streak = nz(vec3f(L.x * 1.1, L.y * 3.0, L.z * 1.1) + vec3f(uv.y * 26.0, 0.0, 0.0)).r;
    let grain = nz(vec3f(r * 7.0, uv.y * 55.0, 0.3)).g;
    if (r < 1.16) {
      f.rough = 0.42 + 0.12 * grain;
      f.c *= 0.85 + 0.3 * grain;
      return f;
    }
    let tip = sat((r - 5.0) / 0.4);
    let lead = 0.075 - 0.16 * tip * tip - uv.y; // behind the leading edge (m)
    let aa = px * 0.8 + 0.0006;
    f.metal = 0.0;
    f.c = vec3f(0.070, 0.073, 0.078) * (0.80 + 0.35 * streak);
    f.rough = 0.40 + 0.14 * grain;
    // dust and insects thicken toward the leading edge, the paint scoured at the tip
    let scour = smoothstep(0.5, 1.0, uv.x) * smoothstep(0.16, 0.03, lead);
    f.c = mix(f.c, vec3f(0.16, 0.155, 0.145), scour * 0.45 * smoothstep(0.35, 0.75, grain));
    // the amber tip, above and below, that shows the disc's edge ([P2], [P5], [P7])
    let paint = smoothstep(-aa, aa, r - 5.02);
    f.c = mix(f.c, vec3f(0.60, 0.31, 0.045) * (0.82 + 0.25 * streak), paint);
    f.rough = mix(f.rough, 0.30, paint);
    // the erosion shield: stainless over the outer blade's leading edge, its
    // aft edge a hard line, brushed chordwise and dulled by sand at the front
    let sh = smoothstep(-aa, aa, r - 1.95) * smoothstep(aa, -aa, lead - 0.042);
    f.c = mix(f.c, vec3f(0.50, 0.50, 0.51) * (0.75 + 0.35 * grain), sh);
    f.metal = mix(f.metal, 0.95, sh);
    f.rough = mix(f.rough, 0.30 + 0.15 * nz(vec3f(r * 90.0, uv.y * 8.0, 0.7)).r, sh);
    // its joint, and the bond line along the spar
    f.c *= 1.0 - 0.55 * line(lead - 0.044, aa) * step(1.95, r) * min(1.0, 0.0012 / aa);
    return f;
  }
  if (cabin_box(L) > 0.5 && id != 1u && (id == 5u || id == 10u || id == 15u)) {
    // The cockpit's painted and moulded parts: a fine grain that breaks up
    // the sheen, polished where hands and boots rub, dust in the hollows
    // and on what faces up. (Legends keep their ink, glass and cloth their own.)
    if (pt == P_LEGEND) { return f; }
    let g = nz(L * 47.0);
    let b = nz(L * 5.3);
    let near = 1.0 - smoothstep(0.0008, 0.004, px);
    let speck = nz(L * 190.0).r;
    f.c *= (0.86 + 0.22 * b.r) * (1.0 + (speck - 0.5) * 0.45 * near);
    f.rough = clamp(0.40 + 0.22 * g.g + (speck - 0.5) * 0.25 * near, 0.28, 0.85);
    f.spec_k = 1.0;
    let rub = smoothstep(0.58, 0.80, b.g) * smoothstep(0.35, 0.7, g.r);
    f.c = mix(f.c, f.c * 1.5 + vec3f(0.006), rub * 0.5);
    f.rough = mix(f.rough, 0.27, rub * 0.6);
    let dust = smoothstep(0.55, 1.0, Nl.y) * (0.35 + 0.65 * b.b);
    f.c = mix(f.c, vec3f(0.14, 0.13, 0.115), dust * 0.14);
    f.rough = mix(f.rough, 0.85, dust * 0.4);
    return f;
  }
  if (id != 1u) {
    if (id == 15u && pt == 0u && h < 0.62 && abs(L.x) > 0.3) {
      // The skids and cross tubes: black powder coat, scraped to the metal
      // along the bottoms, scuffed by boots on top.
      let g = nz(L * vec3f(19.0, 19.0, 5.0));
      let low = smoothstep(0.024, 0.004, h) * smoothstep(0.30, 0.60, g.r + 0.15);
      f.c = mix(f.c * (0.8 + 0.5 * g.g), vec3f(0.40, 0.40, 0.41), low);
      f.metal = mix(0.0, 0.9, low);
      f.rough = mix(0.38 + 0.15 * g.b, 0.36, low);
      f.c = mix(f.c, vec3f(0.13, 0.115, 0.095), 0.22 * smoothstep(0.5, 0.8, g.b) * smoothstep(0.35, 0.0, h));
      f.spec_k = mix(0.55, 1.0, low);
    } else if ((id == 15u || id == 10u) && luma(f.c) < 0.03) {
      // The outside's black fittings (wipers, wire cutters, antennas, steps):
      // a dull powder coat, which the low sun must not turn to bronze.
      f.rough = 0.55 + 0.15 * nz(L * 23.0).g;
      f.spec_k = 0.45;
    }
    return f;
  }
  // The skin: metallic paint (aluminium flake in the colour) under a clear
  // coat, polished but flown. This is the paint; the lacquer over it is lit
  // as a layer of its own (coat, in the main shading), where spec_k says.
  let ns = nz(L * 1.7);
  f.spec_k = 1.0;
  // Whites are pearls, with much less flake: more would turn them grey.
  let lum = luma(f.c);
  // Only the executive scheme and the police scheme's silver are metallics;
  // the rest, and the black round the glass, are solid enamels.
  let sty = livery_style();
  var flake = 0.0;
  if (sty == 3u || (sty == 2u && lum > 0.4)) { flake = mix(0.70, 0.30, smoothstep(0.62, 0.78, lum)) * smoothstep(0.010, 0.022, lum); }
  f.metal = flake;
  f.rough = mix(0.42, 0.27, step(0.01, flake)) + 0.05 * ns.g;
  // The flakes' sparkle, close up.
  let fl = nz(L * 210.0).r * (1.0 - smoothstep(0.001, 0.004, px));
  f.c *= 1.0 + flake * (fl - 0.5) * 0.35;
  // Each panel a touch different, dulled a little on top by the sun.
  f.c *= 0.975 + 0.05 * ns.r;
  f.rough += 0.05 * smoothstep(0.4, 1.0, Nl.y);
  // Grime: wiped along the airflow behind the seams and under the belly.
  let run = nz(vec3f(L.x * 7.0, h * 11.0, d * 0.8));
  let under = sat(-Nl.y);
  let film = 0.20 * under * (0.4 + run.r) + 0.10 * smoothstep(0.60, 0.85, run.g) * smoothstep(1.6, 0.7, h);
  f.c = mix(f.c, f.c * vec3f(0.42, 0.39, 0.34), sat(film));
  f.rough += 0.35 * film;
  // Oil and heat haze behind the mast, over the deck.
  if (h > 2.6 && d > 3.4 && d < 5.6 && abs(L.x) < 0.5) {
    let o = smoothstep(0.50, 0.80, run.r) * smoothstep(5.6, 3.8, d);
    f.c = mix(f.c, f.c * vec3f(0.55, 0.50, 0.42), o * 0.45);
  }
  // The seams: shadowed, with the dirt they hold; the doors' gaps, black, with
  // the rubber seal showing. Thinner than a pixel they fade by their share of it.
  let aa = px * 0.75;
  let s = seams_h145(pt, L, 0.0065);
  let seam = smoothstep(0.0016 + aa, 0.0016 - aa, s.x) * min(1.0, 0.0032 / max(px, 1e-5));
  let halo = line(s.x, 0.012) * (0.3 + 0.7 * run.r);
  f.c *= 1.0 - 0.16 * halo;
  f.c = mix(f.c, f.c * 0.10, seam * 0.85);
  f.spec_k *= 1.0 - 0.8 * seam;
  let rvt = smoothstep(0.0, 0.25, s.z) * (1.0 - smoothstep(0.45, 0.8, s.z)) * (1.0 - smoothstep(0.0012, 0.0042, px));
  f.c *= 1.0 - 0.30 * rvt;
  let dg = door_h145(L);
  let gap = smoothstep(0.0040 + aa, 0.0040 - aa, dg) * min(1.0, 0.0080 / max(px, 1e-5));
  f.c *= 1.0 - 0.20 * line(dg, 0.016) * (0.3 + 0.7 * run.r);
  f.c = mix(f.c, vec3f(0.006), gap);
  f.rough = mix(f.rough, 0.9, gap);
  f.spec_k *= 1.0 - 0.9 * gap;
  f.metal *= 1.0 - max(gap, seam);
  // The quarter-turn fasteners: bare steel heads, a dark ring round each.
  let head = smoothstep(0.25, 0.45, rel.z);
  let ring = smoothstep(0.0, 0.10, rel.z) * (1.0 - head);
  f.c = mix(f.c * (1.0 - 0.6 * ring), vec3f(0.42, 0.42, 0.43), head);
  f.metal = mix(f.metal, 0.85, head);
  f.rough = mix(f.rough, 0.34, head);
  let _w = wear;
  return f;
}

// ---------------------------------------------------------------- the Cessna 172RG

// Its skin and finishes in its specialised shader (KIND == 0u). From photographs
// of 172RGs (sources in c172/mod.rs): domed rivets in rows along the frames,
// ribs, spars and stringers, thin skins that quilt a little between them,
// chordwise corrugations in the control surfaces, a glassfibre nose cap and
// tips. L is the body frame; uv the skin's own coordinates (c172/mod.rs).

// Which of its skin is glassfibre: the nose cap, the wing's and the tail's tips.
fn plastic172(L: vec3f, pt: u32) -> bool {
  let ax = abs(L.x);
  return (pt == P_COWL && L.z < -2.975) || (ax > 5.28 && L.y > 0.5) || (L.z > 3.3 && ax > 1.585 && ax < 2.0) || (ax < 0.2 && L.y > 1.725 && L.z > 3.8);
}

// x the distance to the nearest lap or panel joint, y a rivet's dome, z the
// distance to the nearest row of rivets.
fn seams172(pt: u32, uv: vec2f, L: vec3f, Nl: vec3f) -> vec3f {
  var seam = 1.0;
  var rv = 0.0;
  var row = 1.0;
  let r = 0.0026;
  let z = uv.x;
  let s = abs(uv.y);
  if (pt == P_FUSE) {
    for (var i = 0; i < 8; i++) {
      let d = abs(z - FUSE_STATIONS[i]);
      seam = min(seam, d);
      row = min(row, abs(d - 0.012));
      rv = max(rv, rivets(s, abs(d - 0.012), 0.027, r));
    }
    // the posts either side of the door, and the row along the floor
    for (var i = 0; i < 3; i++) {
      let d = abs(z - array<f32, 3>(-1.60, -0.40, 0.60)[i]);
      row = min(row, d);
      rv = max(rv, rivets(s, d, 0.030, r));
    }
    if (z < 0.92) {
      let f = abs(L.y + 0.50);
      row = min(row, f);
      rv = max(rv, rivets(z, f, 0.030, r));
      if (L.y < -0.52) {
        for (var i = 0; i < 3; i++) {
          let d = abs(z - (-1.25 + f32(i) * 0.75));
          seam = min(seam, d);
          row = min(row, abs(d - 0.012));
          rv = max(rv, rivets(s, abs(d - 0.012), 0.027, r));
        }
      }
    } else {
      for (var i = 0; i < 2; i++) {
        let d = s - select(1.25, 0.60, i == 0);
        seam = min(seam, abs(d));
        row = min(row, abs(d - 0.011));
        rv = max(rv, rivets(z, d - 0.011, 0.027, r));
      }
      let k = abs((fract(s / 0.21) - 0.5) * 0.21);
      row = min(row, k);
      rv = max(rv, rivets(z, k, 0.040, r));
    }
  } else if (pt == P_WING) {
    let c = chord_at(abs(uv.x));
    let sp = abs(uv.x);
    if (sp > 0.62 && sp < 5.24) {
      let d = abs((fract((sp - 0.62) / 0.305 + 0.5) - 0.5) * 0.305);
      if (s > 0.13 * c) { row = min(row, d); rv = max(rv, rivets(s, d, 0.032, r)); }
    }
    for (var i = 0; i < 2; i++) {
      let d = abs(s - select(0.25, 0.64, i == 1) * c);
      row = min(row, d);
      rv = max(rv, rivets(sp, d, 0.030, r));
    }
    let le = s - 0.13 * c;
    seam = min(seam, abs(le));
    row = min(row, abs(le + 0.012));
    rv = max(rv, rivets(sp, le + 0.012, 0.027, r));
    for (var i = 0; i < 3; i++) {
      let d = abs(sp - array<f32, 3>(2.55, 3.90, 5.28)[i]);
      seam = min(seam, d);
      row = min(row, abs(d - 0.012));
      rv = max(rv, rivets(s, abs(d - 0.012), 0.027, r));
    }
  } else if (pt == P_TAIL) {
    let sp = abs(uv.x);
    let tip = select(1.585, 1.455, abs(L.x) < 0.14 && L.y > 0.25);
    if (sp > 0.15 && sp < tip) {
      let d = abs((fract((sp - 0.15) / 0.235 + 0.5) - 0.5) * 0.235);
      row = min(row, d);
      rv = max(rv, rivets(s, d, 0.032, r));
    }
    let d = abs(s - 0.20);
    row = min(row, d);
    rv = max(rv, rivets(sp, d, 0.032, r));
    seam = min(seam, abs(sp - tip));
  } else if (pt == P_COWL) {
    seam = min(abs(L.z + 2.975), abs(L.z + 2.062));
    if (L.z > -2.975) { seam = min(seam, abs(L.y + 0.085)); }
    if (L.y > 0.15) {
      let b = abs(vec2f(L.z + 2.36, L.x)) - vec2f(0.12, 0.10);
      seam = min(seam, abs(length(max(b, vec2f(0.0))) + min(max(b.x, b.y), 0.0) - 0.015));
    }
  }
  return vec3f(seam, rv, row);
}

fn relief172(pt: u32, uv: vec2f, L: vec3f, Nl: vec3f, px: f32) -> vec3f {
  let near = 1.0 - smoothstep(0.0012, 0.0050, px);
  let gw = max(0.0009, px * 0.9);
  let far = min(1.0, 0.0022 / gw);
  let metal = select(1.0, 0.25, plastic172(L, pt));
  if (pt == P_CTRL) {
    // Corrugations pressed across the chord every 75 mm.
    let k = 0.5 + 0.5 * cos(uv.x * 6.2831853 / 0.075);
    let fade = 1.0 - smoothstep(0.010, 0.030, px);
    // (shallower on bare metal, whose mirror sheen shows every slope)
    var h = select(0.0024, 0.0011, bare_c172()) * k * k * k * fade * metal;
    var gap = 1.0;
    // the trim tab in the right elevator
    if (L.x > 0.3 && L.x < 1.4 && L.z > 4.3 && L.y < 0.25) {
      let b = abs(vec2f(L.x - 0.80, L.z - 4.56)) - vec2f(0.46, 0.135);
      gap = abs(max(b.x, b.y));
      h -= 0.0008 * line(gap, gw * 1.5) * far;
    }
    return vec3f(h, sat(line(gap, gw * 2.0)) * far + 0.10 * (1.0 - k) * fade, 0.0);
  }
  let s = seams172(pt, uv, L, Nl);
  var h = -0.0005 * line(s.x, gw) * far;
  h += s.y * 0.0007 * near;
  // Thin sheet, drawn down along each row and full between them.
  h += 0.00035 * smoothstep(0.0, 0.10, s.z) * metal * step(s.z, 0.5);
  h += ((nz(L * 1.9).r - 0.5) * 0.0011 + (nz(L * 5.1).g - 0.5) * 0.00035) * metal;
  var dirt = line(s.x, gw * 1.7) * far;
  // Too far to see the heads apart, a row is a faint line.
  dirt = max(dirt, 0.16 * line(s.z, max(0.0035, px)) * min(1.0, 0.0035 / px) * smoothstep(0.0012, 0.0050, px));
  if (pt == P_FUSE && abs(L.x) > 0.35) {
    // (the cabin door's outline, `door`, without its loop: see `well`)
    let e = vec2f(L.z, L.y);
    var g = abs(max(max(max(-0.42 - e.y, e.y - 0.59), max(-1.47 - e.x, e.x + 0.47)), dot(e - vec2f(-1.47, 0.03), vec2f(-0.75924, 0.65078))));
    if (L.x < 0.0) { g = min(g, abs(baggage_door(L))); }
    h -= 0.0016 * line(g, max(0.0016, px * 0.9)) * min(1.0, 0.0035 / gw);
    dirt = max(dirt, line(g, max(0.0024, px * 1.2)) * min(1.0, 0.0050 / gw));
  }
  return vec3f(h, sat(dirt), s.y * near);
}

fn finish172(f0: Finish320, id: u32, pt: u32, L: vec3f, Nl: vec3f, uv: vec2f, wear: f32, mw: f32, rel: vec3f, px: f32, wd: f32) -> Finish320 {
  var f = f0;
  if (id == M_PROP) {
    // The McCauley's blades: matt black on both faces with a white tip, the
    // leading edge sanded bright toward the tip.
    let n = nz(vec3f(uv.x * 9.0, uv.y * 40.0, 0.3));
    f.c = vec3f(0.017, 0.017, 0.018) * (0.85 + 0.4 * n.g);
    let aft = step(uv.y, 0.0);
    f.rough = mix(0.46, 0.76, aft) + 0.12 * n.r;
    f.c = mix(f.c, vec3f(0.74, 0.74, 0.71), smoothstep(0.868, 0.872, uv.x));
    let ero = smoothstep(0.45, 0.95, wear) * smoothstep(0.30, 0.85, uv.x) * smoothstep(0.30, 0.6, n.b + 0.2);
    f.c = mix(f.c, vec3f(0.52, 0.52, 0.53), ero);
    f.metal = 0.9 * ero;
    f.spec_k = mix(0.8, 0.4, aft);
    return f;
  }
  if (id == M_SCREW && mw > 0.5 && mw < 1.5 && cabin_box(L) < 0.5) {
    // Screws painted over with the skin; far off they are lost in it.
    let far = smoothstep(0.0010, 0.0040, px);
    let skin = livery(L, px, P_FUSE);
    f.c = mix(mix(skin, f.c, 0.25), skin, far);
    f.metal = mix(f.metal * 0.6, select(0.0, 1.0, bare_c172()), far);
    f.rough = mix(f.rough, 0.35, far);
    return f;
  }
  if (id == M_RUBBER) {
    // Black tyres, greyed by dust where they roll.
    f.c = mix(vec3f(0.019, 0.019, 0.020), vec3f(0.060, 0.056, 0.050), 0.22 * nz(L * 3.0).g + select(0.0, 0.22, pt == P_TREAD && rel.y < 0.3));
    f.rough = 0.80;
    return f;
  }
  if (id != M_LIVERY) { return f; }
  let n = nz(L * 1.3);
  let g = nz(L * 9.0);
  // The windows' retaining strips end in a seam of their own (`wd`, as the skin was cut).
  let seam = max(rel.y, select(0.0, 0.7 * line(wd - 0.046, max(0.0016, px)) * min(1.0, 0.0030 / max(px, 1e-5)), pt == P_FUSE || pt == P_COWL));
  let comp = plastic172(L, pt);
  // Which panel of the skin this is, for the small differences between them.
  var cell = vec2f(floor(L.z / 0.6 + 0.47), floor(L.y / 0.45) + sign(L.x) * 7.0);
  if (pt == P_WING) {
    let ax = abs(L.x);
    cell = vec2f(step(2.55, ax) + step(3.90, ax) + sign(L.x) * 5.0, step(0.13 * chord_at(ax), abs(uv.y)) + 3.0 * step(0.0, uv.y));
  }
  if (pt == P_COWL) { cell = vec2f(3.0, step(-0.085, L.y)); }
  if (pt == 0u) { cell = vec2f(5.0, 2.0); }
  if (pt == P_CTRL) { cell = vec2f(21.0, sign(L.x) + step(3.0, L.z) * 5.0); }
  let tone = fract(sin(dot(cell, vec2f(12.9898, 78.233))) * 43758.547);
  if (bare_c172()) {
    let ink = 1.0 - smoothstep(0.08, 0.3, luma(f0.c));
    if (comp) {
      // The glassfibre parts of an unpainted aeroplane wear their grey primer.
      f.c = vec3f(0.40, 0.41, 0.41) * (0.94 + 0.10 * n.g) * (1.0 - 0.4 * seam);
      f.metal = 0.0;
      f.rough = 0.42 + 0.10 * g.g;
      return f;
    }
    // Alclad sheet: each piece its own shade and lustre, rolled along its
    // length, dulled by a thin uneven bloom.
    let along = select(vec3f(L.x * 34.0, L.y * 34.0, L.z * 1.2), vec3f(L.x * 1.2, L.y * 34.0, L.z * 34.0), pt == P_WING);
    let grain = nz(along).r;
    let fade = 1.0 - smoothstep(0.002, 0.012, px);
    let bloom = smoothstep(0.42, 0.78, n.r);
    f.c = vec3f(0.80, 0.81, 0.825) * (0.80 + 0.17 * tone + 0.06 * (grain - 0.5) * fade - 0.08 * bloom) * (1.0 - 0.45 * seam);
    f.rough = clamp(0.23 + 0.09 * tone + 0.10 * bloom + 0.05 * (grain - 0.5) * fade, 0.18, 0.5);
    f.metal = 1.0 - ink;
    f.c = mix(f.c, f0.c, ink);
    f.rough = mix(f.rough, 0.25, ink);
    return f;
  }
  // Enamel, waxed now and then: a soft base under the gloss, chalkier on top.
  f.c *= 0.975 + 0.035 * tone;
  f.rough = mix(f.rough, 0.30 + 0.08 * n.g + 0.06 * sat(Nl.y), 1.0 - f.metal);
  f.spec_k = 1.0 - 0.8 * seam;
  return f;
}
