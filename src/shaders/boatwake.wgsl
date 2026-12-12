// Boat wakes (boatwake.rs): two squares of texels around the camera, laid
// on the drifting water (so whatever is left there drifts with it), about 2 km
// and 11 km across. Each frame, per square:
//  - `fs_advect` carries last frame's trails over to this frame's square
//    (whole texels, as the square follows the camera), spreads them a little
//    (the turbulent wake widens) and lets them fade: the white foam within
//    half a minute or so, the pale aerated water and the smoothed slick over
//    a few minutes, the bow waves' broken crests within seconds;
//  - `fs_stamp` puts down each boat's share: its stern trail since the last
//    frame (kept with the larger of old and new, so a boat going over its own
//    track does not pile it up), and its Kelvin wave pattern, made again
//    every frame where the boat is now (that one is not kept: it goes with
//    the boat).
// The trail layer holds (foam, aerated water, bow-wave foam, 0); the Kelvin
// layer the waves' slope (east, north of the square's axes).

struct LU {
  // x, y: texel offset of this frame's square in last frame's; z: 1 = start
  // afresh (nothing kept); w: metres per texel
  shift: vec4f,
  // per-frame factors the foam, aerated water and bow foam keep; how much
  // each texel takes of its neighbours' mean (the spreading)
  keep: vec4f,
  // xy: this square's centre from the stamps' reference (m), z: half its side (m)
  off: vec4f,
};
@group(0) @binding(0) var<uniform> U: LU;

// A boat's share. Trail (b.w = 0): a = the stern's last and present
// positions (m, the reference frame), b.x = half width (m), b.y foam, b.z
// aerated water. Kelvin pattern (b.w = 1): a = the bow's position and the
// heading (unit), b.x = speed (m/s), b.y = hull length (m), b.z = beam (m);
// c.x = steepness of the waves, c.y = length of the pattern drawn (m), c.z =
// foam of the breaking bow wave.
struct Stamp { a: vec4f, b: vec4f, c: vec4f };
@group(0) @binding(1) var<storage, read> stamps: array<Stamp>;
@group(0) @binding(2) var t_src: texture_2d<f32>;

const GRAV = 9.81;
const TAU = 6.2831853;
// tan of the Kelvin angle (19.47 degrees): the wedge's edge.
const CUSP = 0.35355339;

struct FOut { @location(0) trail: vec4f, @location(1) kelvin: vec4f };

@vertex fn vs_full(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
  let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
  return vec4f(p * 2.0 - 1.0, 0.0, 1.0);
}

fn src_at(p: vec2i) -> vec4f {
  let n = vec2i(textureDimensions(t_src));
  if (any(p < vec2i(0)) || any(p >= n)) { return vec4f(0.0); }
  return textureLoad(t_src, p, 0);
}

@fragment fn fs_advect(@builtin(position) fc: vec4f) -> FOut {
  if (U.shift.z > 0.5) { return FOut(vec4f(0.0), vec4f(0.0)); }
  let p = vec2i(fc.xy) + vec2i(i32(U.shift.x), i32(U.shift.y));
  let c = src_at(p);
  let m = 0.25 * (src_at(p + vec2i(1, 0)) + src_at(p - vec2i(1, 0)) + src_at(p + vec2i(0, 1)) + src_at(p - vec2i(0, 1)));
  var v = mix(c, m, U.keep.w);
  v = vec4f(v.xyz * U.keep.xyz, 0.0);
  // (Under a trace, let it go: half floats would linger on denormals.)
  v = select(v, vec4f(0.0), v < vec4f(2e-3));
  return FOut(v, vec4f(0.0));
}

struct SOut {
  @builtin(position) clip: vec4f,
  // position in the stamps' reference frame (m)
  @location(0) q: vec2f,
  @location(1) @interpolate(flat) k: u32,
};

const CORNERS = array<vec2f, 6>(vec2f(-1.0, -1.0), vec2f(1.0, -1.0), vec2f(1.0, 1.0), vec2f(-1.0, -1.0), vec2f(1.0, 1.0), vec2f(-1.0, 1.0));

@vertex fn vs_stamp(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> SOut {
  let s = stamps[ii];
  let c = CORNERS[vi];
  var q: vec2f;
  if (s.b.w < 0.5) {
    // A box round the segment, half a width beyond each end.
    let a = s.a.xy;
    let b = s.a.zw;
    // (At least a texel and a half: a narrow trail still covers texels' middles.)
    let w = max(s.b.x, 1.5 * U.shift.w);
    let d0 = b - a;
    let l = length(d0);
    let d = select(vec2f(1.0, 0.0), d0 / max(l, 1e-4), l > 1e-3);
    let nrm = vec2f(-d.y, d.x);
    let mid = 0.5 * (a + b);
    q = mid + d * c.x * (0.5 * l + w) + nrm * c.y * w;
  } else {
    // The wedge behind the bow, and a little ahead of it.
    let bow = s.a.xy;
    let f = s.a.zw;
    let side = vec2f(-f.y, f.x);
    let len = s.c.y;
    let back = 0.5 * (c.x + 1.0) * (len + s.b.z) - s.b.z;
    let half = (len * CUSP * 1.15 + s.b.z) * c.y;
    q = bow - f * back + side * half;
  }
  let r = (q + U.off.xy) / U.off.z;
  return SOut(vec4f(r.x, r.y, 0.0, 1.0), q, ii);
}

fn hash2(p: vec2f) -> f32 {
  return fract(sin(dot(p, vec2f(127.1, 311.7))) * 43758.5453);
}

@fragment fn fs_stamp(in: SOut) -> FOut {
  let s = stamps[in.k];
  let h = U.shift.w;
  if (s.b.w < 0.5) {
    // The stern trail: churned white water in the middle, aerated water a
    // little wider, both ragged at the edge.
    let a = s.a.xy;
    let b = s.a.zw;
    let ab = b - a;
    let t = clamp(dot(in.q - a, ab) / max(dot(ab, ab), 1e-6), 0.0, 1.0);
    let w = max(s.b.x, 1.5 * h);
    let d = length(in.q - (a + ab * t)) / w;
    let rag = 0.85 + 0.3 * hash2(floor(in.q / max(h, 0.5)));
    let foam = s.b.y * (1.0 - smoothstep(0.25, 0.75, d * rag));
    let aer = s.b.z * (1.0 - smoothstep(0.45, 1.0, d));
    return FOut(vec4f(foam, aer, 0.0, 0.0), vec4f(0.0));
  }
  // The Kelvin pattern of a boat of speed U: in the boat's frame (x behind
  // the bow, y across), the transverse and the divergent waves of the
  // stationary-phase solution, both of the wave number k0 / cos^2(psi) with
  // tan(theta) = tan(psi) / (1 + 2 tan^2(psi)), theta the bearing from the
  // bow's track; they meet at the cusps, 19.47 degrees either side, where
  // the crests are highest. Drawn as their slope (the gradient of the phase
  // is k along psi), only where a wave is at least four texels long.
  let bow = s.a.xy;
  let f = s.a.zw;
  let side = vec2f(-f.y, f.x);
  let v = in.q - bow;
  let x = -dot(v, f);
  let y = dot(v, side);
  let ay = abs(y);
  let sy = select(-1.0, 1.0, y >= 0.0);
  let spd = max(s.b.x, 0.5);
  let L = max(s.b.y, 1.0);
  let B = max(s.b.z, 0.5);
  let k0 = GRAV / (spd * spd);
  let len = s.c.y;
  var slope = vec2f(0.0);
  var bowf = 0.0;
  if (x > 0.0 && x < len) {
    let r = length(vec2f(x, ay));
    let T = ay / x;
    let Tc = min(T, CUSP);
    let disc = sqrt(max(1.0 - 8.0 * Tc * Tc, 0.0));
    // (Fading out past the cusp over a wavelength or so, along the pattern's
    // last stretch, and in from the bow over a third of the hull.)
    let outside = exp(-max(T - CUSP, 0.0) * x * k0 * 1.2);
    let env = s.c.x * outside / sqrt(1.0 + 0.5 * k0 * r / TAU) * smoothstep(0.0, 0.35 * L, x) * (1.0 - smoothstep(0.75 * len, len, x));
    let cusp = 1.0 + 1.6 * (1.0 - smoothstep(0.0, 0.45, disc));
    // Transverse waves (stable form of (1 - disc) / 4T).
    let tt = 2.0 * Tc / (1.0 + disc);
    let ct = inverseSqrt(1.0 + tt * tt);
    let kt = k0 / (ct * ct);
    let pt = k0 * (x + ay * tt) / ct;
    let lt = smoothstep(3.0 * h, 5.0 * h, TAU / kt);
    slope -= env * 0.55 * lt * sin(pt) * vec2f(ct, sy * tt * ct);
    // Divergent waves: steeper and shorter, strongest near the cusps.
    let td = min((1.0 + disc) / max(4.0 * Tc, 1e-4), 12.0);
    let cd = inverseSqrt(1.0 + td * td);
    let kd = k0 / (cd * cd);
    let pd = k0 * (x + ay * td) / cd;
    let ld = smoothstep(3.0 * h, 5.0 * h, TAU / kd);
    slope -= env * cusp * ld * sin(pd) * vec2f(cd, sy * td * cd);
    // The bow wave breaking along the arms, near the hull; further back the
    // steep crests at the cusps break now and then, in a row of white
    // patches down each arm.
    let arm = abs(ay - (0.5 * B + x * 0.3));
    bowf = s.c.z * exp(-x / (0.9 * L)) * (1.0 - smoothstep(0.0, 0.25 * B + 0.04 * x + h, arm));
    let crest = smoothstep(0.55, 0.95, cos(pd)) * smoothstep(1.5, 2.4, cusp) * ld * outside;
    bowf = max(bowf, s.c.z * 0.7 * crest * exp(-x / (3.0 * L + 40.0)));
  }
  // Along the hull: the water pushed aside foams at the bow.
  let alongside = (1.0 - smoothstep(0.5 * B, 0.5 * B + 1.5 * h + 0.3 * B, ay)) * smoothstep(-0.1 * L, 0.05 * L, x) * (1.0 - smoothstep(0.1 * L, 0.6 * L, x));
  bowf = max(bowf, s.c.z * 0.8 * alongside);
  // Into the square's axes: x runs back along -f, y along side.
  let sl = -f * slope.x + side * slope.y;
  return FOut(vec4f(0.0, 0.0, bowf, 0.0), vec4f(sl, 0.0, 0.0));
}
