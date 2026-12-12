// Smoke and steam plumes in the world (smoke.rs): house chimneys on cold
// mornings and evenings, steam over cooling towers and factory stacks, autumn
// bonfires. Drawn over the lit scene and the clouds, with the contrails.
//
// One instance per plume and no simulation: its puffs are made here from the
// plume's source, the wind and the clock. Puff i of a plume left the source
// (i + phase) emission intervals ago (the CPU counts the intervals, so a puff
// keeps its identity and its noise as it ages); it rises as a buoyant plume
// that levels off, drifts with the wind at its height and with the gusts of
// the field drawn on the ground (G.gust, gust_band: the air it rides in, so
// the plume bends where the grass and the lakes show a gust), wanders, spreads
// and thins out. Far plumes draw every second or fourth puff, larger.
//
// Each puff is a camera-facing disc shaded as a soft ball: sun and sky light
// worked out at its centre in the vertex stage (cloud shadows included), the
// aerial perspective from the frame's own volume (atmlut.wgsl), so it sits in
// the same haze as the ground behind it.

@group(1) @binding(0) var t_depth: texture_depth_2d;
@group(1) @binding(1) var t_cloud: texture_2d<f32>;
@group(1) @binding(3) var t_cdist: texture_2d<f32>;

struct Plume {
  // xyz the source relative to the camera (m), w its radius (m)
  src: vec4f,
  // xyz the wind at the source (planet frame, m/s), w how far above it the plume levels off (m)
  wlo: vec4f,
  // xyz the wind up there, w the rise's time constant (s)
  whi: vec4f,
  // x optical depth through a puff as it leaves, y life (s), z spread (m/s), w seed 0..1
  look: vec4f,
  // x kind + 8 stride + 64 back-to-front flip, y puffs emitted (mod 4096), z phase 0..1, w fade 0..1
  cyc: vec4f,
};
@group(2) @binding(0) var<storage, read> plumes: array<Plume>;
@group(2) @binding(1) var t_ap_l: texture_3d<f32>;
@group(2) @binding(2) var t_ap_t: texture_3d<f32>;

// Puffs a plume holds over its life (smoke.rs PUFFS).
const PUFFS = 24u;
// How the puffs' ages run along the line (see vs_smoke).
const AGE_POW = 1.6;
// Kinds (smoke.rs Kind).
const K_WOOD = 0u;
const K_BOILER = 1u;
const K_STACK = 2u;
const K_TOWER = 3u;
const K_CELLS = 4u;
const K_FIRE = 5u;

struct SOut {
  @builtin(position) clip: vec4f,
  // disc coordinates -1..1
  @location(0) uv: vec2f,
  // x optical depth through the middle, y radius drawn (m), z distance (m), w kind
  @location(1) @interpolate(flat) a: vec4f,
  // the sun on the puff (after its phase), times its albedo
  @location(2) @interpolate(flat) sun: vec3f,
  // the sky and ground light on it, times its albedo
  @location(3) @interpolate(flat) amb: vec3f,
  // the sun across the disc: right, up and toward the camera
  @location(4) @interpolate(flat) sd: vec3f,
  // the haze in front: transmittance, in-scattered light
  @location(5) @interpolate(flat) air_t: vec3f,
  @location(6) @interpolate(flat) air_l: vec3f,
  // noise offset of this puff (its identity), glow of a fire under it
  @location(7) @interpolate(flat) nz: vec4f,
};

fn pcg(v: u32) -> u32 {
  let s = v * 747796405u + 2891336453u;
  let w = ((s >> ((s >> 28u) + 4u)) ^ s) * 277803737u;
  return (w >> 22u) ^ w;
}
fn u01(h: u32) -> f32 { return f32(h & 0xFFFFFFu) / 16777216.0; }

fn s_hg(c: f32, g: f32) -> f32 {
  let d = 1.0 + g * g - 2.0 * g * c;
  return (1.0 - g * g) / (4.0 * PI * d * sqrt(d));
}

// Cloud transmittance in front of a puff at distance d (as contrails.wgsl).
fn smoke_cloud_cover(px: vec2f, d: f32) -> f32 {
  if (G.lite.y < 0.5) { return 1.0; }
  let dims = vec2i(textureDimensions(t_cloud)) - 1;
  let c = clamp(vec2i(px * 0.5), vec2i(0), dims);
  let T = textureLoad(t_cloud, c, 0).a;
  let dc = textureLoad(t_cdist, c, 0).r * 1000.0;
  if (dc <= 0.0) { return 1.0; }
  return mix(T, 1.0, smoothstep(-0.14, 0.14, (dc - d) / max(d, 1.0)));
}

fn culled() -> SOut {
  var o: SOut;
  o.clip = vec4f(2.0, 2.0, 2.0, 1.0);
  return o;
}

@vertex fn vs_smoke(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> SOut {
  let pl = plumes[ii];
  let code = u32(pl.cyc.x + 0.5);
  let kind = code & 7u;
  let stride = max((code >> 3u) & 7u, 1u);
  let flip = (code & 64u) != 0u;
  let count = u32(pl.cyc.y + 0.5);
  let n = PUFFS / stride;
  var j = vi / 6u;
  if (j >= n) { return culled(); }
  // (Drawn from the far end of the plume to the near one.)
  if (flip) { j = n - 1u - j; }
  // The puffs a far plume keeps are every stride-th one emitted, so they keep their places.
  let i = (count % stride) + j * stride;
  if (i >= PUFFS) { return culled(); }
  let life = pl.look.y;
  // Puffs crowd near the source, where the plume is narrow, and thin out
  // along it: the age goes as the 1.6 power of the puff's place in line.
  let x = (f32(i) + pl.cyc.z) / f32(PUFFS);
  let age = life * pow(x, AGE_POW);
  let k = age / life;
  // The age between one puff drawn and the next.
  let da = life * AGE_POW * pow(max(x, 0.5 / f32(PUFFS)), AGE_POW - 1.0) * f32(stride) / f32(PUFFS);
  let e = (count + 4096u - i) & 4095u;
  let h = pcg(e * 2654435761u ^ u32(pl.look.w * 16777215.0));
  let h2 = pcg(h);
  let h3 = pcg(h2);

  // Rising: fast at first, levelling off at H with time constant tr.
  let H = pl.wlo.w;
  let tr = max(pl.whi.w, 0.5);
  let z = H * (1.0 - exp(-age / tr));
  let upn = normalize(pl.src.xyz - G.planet.xyz);
  // Drifting with the wind on the way up (the wind it met, averaged).
  let wf = clamp(z / max(H, 1.0) * 0.75, 0.0, 1.0);
  let wind = mix(pl.wlo.xyz, pl.whi.xyz, wf * wf * (3.0 - 2.0 * wf));
  var P = pl.src.xyz + upn * z + wind * age;
  let r0 = pl.src.w;
  let spread = pl.look.z;
  // Spreading: the buoyant rise entrains air (a radius of about 0.35 of the rise), then turbulence.
  var r = r0 + 0.32 * z + spread * age;
  // Wandering: each puff off the plume's line by a random part of its own size.
  let rnd = vec3f(u01(h), u01(h2), u01(h3)) * 2.0 - 1.0;
  let dir = normalize(wind + upn * 0.01);
  let side = normalize(cross(upn, dir));
  P += (side * rnd.x + upn * rnd.y * 0.6 + dir * rnd.z * 0.5) * (r * 0.45 + spread * age * 0.2);
  // The gusts carry it as they carry the air: the field is frozen in the air
  // the puff rides in, so the gust it met is the one where it is now.
  let d0 = length(P);
  if (gust_on() && d0 < 9000.0 && age > 0.5) {
    let along = G.gust[0].xyz;
    let across = normalize(cross(upn, along));
    let g1 = gust_band(P, 140.0);
    let g2 = gust_band(P + across * 173.0 + along * 97.0, 140.0);
    let sigma = G.gust[1].x * (0.12 + 0.3 * G.gust[1].y);
    P += (along * g1 + across * g2 * 0.75) * sigma * age * 0.7 * (1.0 - smoothstep(6000.0, 9000.0, d0));
  }
  // Optical depth through the middle: the puff thins as it spreads and the
  // droplets evaporate or the smoke disperses, toward the end of its life.
  let r_thin = max(r0, 0.6);
  var tau = pl.look.x * pow(r_thin / max(r, r_thin), 1.2) * pow(1.0 - k, 1.4);
  tau *= smoothstep(0.0, 0.035, k) * pl.cyc.w;
  // Never gaps between the puffs: at least as wide as the way between two,
  // as thick in all (the same smoke spread wider).
  let rise_v = H / tr * exp(-age / tr);
  let gap = (length(wind) + rise_v) * da;
  let r_gap = max(r, gap * 0.75);
  tau *= (r / r_gap) * (r / r_gap);
  r = r_gap;

  let dist = max(length(P), 1e-3);
  // At least a pixel and a half: thinner far away rather than shimmering.
  let px = dist * G.misc.w;
  let r_draw = max(r, px * 1.5);
  tau *= (r / r_draw) * (r / r_draw);
  if (tau < 0.004 || dist < 0.3) { return culled(); }

  let V = P / dist;
  var right = cross(V, upn);
  if (dot(right, right) < 1e-6) { right = G.east.xyz; }
  right = normalize(right);
  let up = cross(right, V);
  let corners = array<vec2f, 6>(vec2f(-1.0, -1.0), vec2f(1.0, -1.0), vec2f(1.0, 1.0), vec2f(-1.0, -1.0), vec2f(1.0, 1.0), vec2f(-1.0, 1.0));
  let c = corners[vi % 6u];
  let W = P + (right * c.x + up * c.y) * r_draw;

  var o: SOut;
  o.clip = G.view_proj * vec4f(W, 1.0);
  o.uv = c;
  o.a = vec4f(tau, r_draw, dist, f32(kind));

  // Light at its middle.
  let lgt = light_at_nv(P);
  let sun = G.sun_dir.xyz;
  let cs = dot(V, sun);
  var albedo = vec3f(0.93, 0.94, 0.95);
  var g = 0.72;
  if (kind == K_WOOD) {
    // Wood smoke: fine particles, a blue-grey against the light, browner where thick.
    albedo = mix(vec3f(0.5, 0.5, 0.5), vec3f(0.62, 0.66, 0.74), smoothstep(0.1, 0.5, k));
    g = 0.55;
  } else if (kind == K_FIRE) {
    albedo = mix(vec3f(0.46, 0.44, 0.41), vec3f(0.66, 0.67, 0.7), smoothstep(0.15, 0.6, k));
    g = 0.5;
  } else if (kind == K_STACK) {
    albedo = vec3f(0.84, 0.84, 0.85);
    g = 0.65;
  }
  // Thin smoke scatters mostly forward (a bright veil seen toward the sun),
  // thick steam lights like a cloud: its sunward side.
  let thin = exp(-tau * 0.6);
  let ph = mix(s_hg(cs, g) * 0.6 + s_hg(cs, -0.2) * 0.4, s_hg(cs, 0.3) * 0.5 + 0.06, 1.0 - thin) * 4.0 * PI;
  o.sun = albedo * lgt.sun * ph / PI;
  // The sky from above, a little of the lit ground from below.
  let mu = dot(upn, sun);
  o.amb = albedo * (lgt.amb * 1.1 + lgt.sun * max(mu, 0.0) * 0.04);
  o.sd = vec3f(dot(right, sun), dot(up, sun), -cs);

  // The haze in front, as the ground behind it gets it (composite.wgsl sample_ap).
  let cl = G.view_proj * vec4f(P, 1.0);
  let suv = clamp(vec2f(cl.x, -cl.y) / max(cl.w, 1e-3) * 0.5 + 0.5, vec2f(0.0), vec2f(1.0));
  let ap_max = max(G.lite.z, 100000.0);
  let zz = (sqrt(clamp(dist / ap_max, 0.0, 1.0)) * 31.0 + 0.5) / 32.0;
  if (dist > 150.0) {
    o.air_t = textureSampleLevel(t_ap_t, s_clamp, vec3f(suv, zz), 0.0).rgb;
    o.air_l = textureSampleLevel(t_ap_l, s_clamp, vec3f(suv, zz), 0.0).rgb;
  } else {
    o.air_t = vec3f(1.0);
    o.air_l = vec3f(0.0);
  }
  // A fire's glow on the smoke just over it, by night mostly (the flames are a light of their own).
  var glow = 0.0;
  if (kind == K_FIRE) { glow = exp(-age / 2.5) * (0.35 + 0.65 * night_at(upn)); }
  o.nz = vec4f(u01(h) * 7.0, u01(h2) * 7.0, u01(h3) * 7.0 + age * 0.012, glow);
  return o;
}

@fragment fn fs_smoke(in: SOut) -> @location(0) vec4f {
  let r2 = dot(in.uv, in.uv);
  if (r2 >= 1.0) { discard; }
  let r_draw = in.a.y;
  let dist = in.a.z;

  // Soft against whatever stands in front or cuts through it (the roof under a chimney).
  let z = textureLoad(t_depth, vec2i(in.clip.xy), 0);
  var soft = 1.0;
  if (z > 0.0) {
    let t_scene = length(view_ray(in.clip.xy * G.screen.zw) / z);
    soft = clamp((t_scene - dist) / max(r_draw * 0.7, 0.3) + 0.25, 0.0, 1.0);
    if (soft <= 0.002) { discard; }
  }
  // Fading as the camera comes into it, so a plume flown through is no wall.
  let near = smoothstep(r_draw * 0.6, r_draw * 2.5 + 3.0, dist);
  if (near <= 0.002) { discard; }

  // Billows: the edge eaten into by noise (one tap; puffs are many and small).
  let px = r_draw / max(dist * G.misc.w, 1e-4);
  let nz = textureSampleLevel(t_noise, s_repeat, vec3f(in.uv * 0.23, 0.0) + in.nz.xyz, 0.0);
  let bill = nz.r * 0.55 + nz.g * 0.3 + nz.b * 0.15;
  let rr = sqrt(r2) + (0.55 - bill) * mix(0.15, 0.7, smoothstep(2.0, 12.0, px));
  var d = clamp(1.0 - rr * rr, 0.0, 1.0);
  d = d * sqrt(d) * (0.55 + 0.9 * bill);
  let tau = in.a.x * d;
  let alpha_raw = 1.0 - exp(-tau);

  // Shaded as a ball: the side toward the sun lit, the far side in its own shadow
  // (less so for thin smoke, which the light passes through).
  let nzz = sqrt(max(1.0 - r2, 0.0));
  let ns = in.uv.x * in.sd.x + in.uv.y * in.sd.y + nzz * in.sd.z;
  let self_sh = mix(1.0, 0.35 + 0.65 * clamp(0.5 + 0.6 * ns, 0.0, 1.0), clamp(in.a.x * 0.35, 0.0, 1.0));
  var L = in.sun * self_sh + in.amb * (0.85 + 0.25 * in.uv.y);
  // The fire under a bonfire's smoke.
  L += vec3f(1.0, 0.42, 0.12) * in.nz.w * 0.012 * G.sun_dir.w * (1.0 - smoothstep(0.0, 0.9, r2));
  let Lf = L * in.air_t + in.air_l;

  let alpha = clamp(alpha_raw * soft * near * smoke_cloud_cover(in.clip.xy, dist), 0.0, 0.97);
  if (alpha <= 0.002) { discard; }
  return vec4f(Lf * alpha, alpha);
}
