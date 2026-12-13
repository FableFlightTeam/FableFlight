// Volumetric raymarched atmospheric nuclear detonation shader (nuke.rs).
//
// Two-pass architecture for high visual fidelity at a fraction of the GPU cost:
// 1. `fs_nuke_march` (half resolution, checkerboard sub-pixel jittered):
//    - Tight 3-volume analytical bounds (cap ellipsoid + stem cylinder + ground
//      skirt cylinder) skip empty air completely.
//    - Adaptive 44..64-step march with single-tap directional detail shadowing
//      + 4-step analytical macro self-shadowing (skipped completely at night).
//    - Authentic thermonuclear morphology: Rayleigh-Taylor cellular fireball ->
//      sculptural overhanging toroidal cauliflower cap -> stratospheric anvil
//      flattening at the tropopause; fluted muscular suction stem with NO2 /
//      irradiated soil coloration; dense billowing Mach-stem ground dust wall
//      (or foaming water base surge); soft volumetric-feeling Wilson mist dome,
//      closely-draped pileus ice veil, and silky lenticular condensation collars.
//    - Rich nocturnal radiance: blazing internal lantern scattering, subtle
//      early ionized-air violet fluorescence, and persistent crimson-amber
//      underglow from the multi-kilometre ground firestorm.
// 2. `fs_nuke_up` (full resolution, premultiplied over HDR):
//    - Depth-aware joint bilateral upsample of the half-res cloud (crisp,
//      halo-free silhouettes against wings, cockpit struts, mountains & towers).
//    - Full-res blinding double-flash whiteout veil & fireball atmospheric glare.
//    - Full-res night atmospheric skyglow dome (fireball sky illumination +
//      persistent firestorm horizon glow dome over burning devastation zones).

@group(1) @binding(0) var t_depth: texture_depth_2d;
@group(1) @binding(1) var t_cloud: texture_2d<f32>;
@group(1) @binding(3) var t_cdist: texture_2d<f32>;

struct Nuke {
  // xyz ground zero relative to camera (m), w age (s, < 0 = inactive)
  pos: vec4f,
  // xyz local planet up unit vector, w yield (kt)
  up: vec4f,
  // xyz local east unit vector, w initial burst height AGL (m)
  east: vec4f,
  // xyz local north unit vector, w water flag (0 land, 1 water)
  north: vec4f,
  // x cap centre height AGL (m), y cap outer radius (m), z cap half-thickness (m), w fireball radius (m)
  cap: vec4f,
  // x shockwave sphere radius (m), y Wilson dome radius (m), z Wilson dome opacity 0..1, w ground skirt radius (m)
  wave: vec4f,
  // x double-flash intensity (0..1.5), y core temperature (K), z stem waist radius (m), w seed
  glow: vec4f,
  // xy horizontal wind drift of cap (east, north, m), z life fade 0..1, w bounding sphere radius (m)
  wind: vec4f,
  // x morphology time scale (fireball maximum / 2.4 s), y its sqrt, z pileus opacity, w surface touch 0..1
  ext: vec4f,
  // x ground firestorm radius (m), y ground firestorm intensity 0..1, z max fireball radius (m), w 5-psi radius (m)
  fire: vec4f,
};

struct NukeUniform {
  // x total active entries, y entries with visible volumetric clouds
  head: vec4f,
  nukes: array<Nuke, 4>,
};

@group(2) @binding(0) var<uniform> NU: NukeUniform;
@group(2) @binding(1) var t_ap_l: texture_3d<f32>;
@group(2) @binding(2) var t_ap_t: texture_3d<f32>;

@group(3) @binding(0) var t_nhalf: texture_2d<f32>;
@group(3) @binding(1) var t_nhz: texture_2d<f32>;

struct HalfOut {
  @location(0) c: vec4f,
  @location(1) z: f32,
};

// Sub-pixel offset cycling through each 2x2 block across frames (matches fluid_draw.wgsl).
fn nk_sub_px() -> vec2i {
  let f = u32(G.time.w);
  return vec2i(i32(f & 1u), i32(((f >> 1u) ^ f) & 1u));
}

fn nk_hg(c: f32, g: f32) -> f32 {
  let d = 1.0 + g * g - 2.0 * g * c;
  return (1.0 - g * g) / (4.0 * PI * d * sqrt(d));
}

// Physically inspired blackbody RGB + HDR radiance scale for nuclear plasma & embers,
// calibrated to FableFlight's SUN_E = 10.0 HDR space.
fn nk_blackbody(tk: f32) -> vec3f {
  if (tk < 600.0) { return vec3f(0.0); }
  let x = clamp((tk - 600.0) / 5400.0, 0.0, 1.0);
  var col = mix(vec3f(0.95, 0.032, 0.002), vec3f(1.0, 0.22, 0.015), smoothstep(0.0, 0.16, x));
  col = mix(col, vec3f(1.0, 0.58, 0.12), smoothstep(0.16, 0.44, x));
  col = mix(col, vec3f(1.0, 0.94, 0.78), smoothstep(0.44, 0.82, x));
  col = mix(col, vec3f(0.84, 0.94, 1.0), smoothstep(5800.0, 11500.0, tk));
  let u = (tk - 600.0) / 1180.0;
  let lum = u * u * (0.48 + 0.52 * u);
  let plasma = 1.0 + 3.4 * smoothstep(3200.0, 9200.0, tk);
  return col * min(lum * plasma, 240.0);
}

// Smooth weather-cloud transmittance in front of a point at distance `d`
// (bilinear filter on t_cloud eliminates half-res edge stippling!).
fn nk_cloud_vis(uv: vec2f, d: f32) -> f32 {
  if (G.lite.y < 0.5) { return 1.0; }
  let T = textureSampleLevel(t_cloud, s_clamp, uv, 0.0).a;
  let dc = textureSampleLevel(t_cdist, s_clamp, uv, 0.0).r * 1000.0;
  if (dc <= 0.0) { return 1.0; }
  return mix(T, 1.0, smoothstep(-0.18, 0.18, (dc - d) / max(d, 1.0)));
}

fn nk_sample_ap(uv: vec2f, dist: f32) -> Scatter {
  if (dist <= 150.0) { return Scatter(vec3f(0.0), vec3f(1.0)); }
  let ap_max = max(G.lite.z, 100000.0);
  let u = clamp(dist / ap_max, 0.0, 1.0);
  let z = (sqrt(u) * 31.0 + 0.5) / 32.0;
  let uvw = vec3f(uv, z);
  return Scatter(
    textureSampleLevel(t_ap_l, s_clamp, uvw, 0.0).rgb,
    textureSampleLevel(t_ap_t, s_clamp, uvw, 0.0).rgb,
  );
}

// Ray vs axis-aligned ellipsoid centered at `c` with semi-axes `rad`. Returns (t0, t1), t1 < 0 if miss.
fn nk_ray_ellipsoid(ro: vec3f, rd: vec3f, c: vec3f, rad: vec3f) -> vec2f {
  let o = (ro - c) / rad;
  let d = rd / rad;
  let a = dot(d, d);
  let b = dot(o, d);
  let cc = dot(o, o) - 1.0;
  let disc = b * b - a * cc;
  if (disc <= 0.0) { return vec2f(1e9, -1.0); }
  let sq = sqrt(disc);
  return vec2f((-b - sq) / a, (-b + sq) / a);
}

// Ray vs vertical finite cylinder centered at `(cx, cy)` spanning `[z0, z1]` with radius `R`.
fn nk_ray_cyl(ro: vec3f, rd: vec3f, cxy: vec2f, z0: f32, z1: f32, R: f32) -> vec2f {
  let o = ro.xy - cxy;
  let a = dot(rd.xy, rd.xy);
  var t0 = -1e9;
  var t1 = 1e9;
  if (a > 1e-8) {
    let b = dot(o, rd.xy);
    let c = dot(o, o) - R * R;
    let disc = b * b - a * c;
    if (disc <= 0.0) { return vec2f(1e9, -1.0); }
    let sq = sqrt(disc);
    t0 = (-b - sq) / a;
    t1 = (-b + sq) / a;
  } else if (dot(o, o) > R * R) {
    return vec2f(1e9, -1.0);
  }
  if (abs(rd.z) > 1e-6) {
    let tz0 = (z0 - ro.z) / rd.z;
    let tz1 = (z1 - ro.z) / rd.z;
    t0 = max(t0, min(tz0, tz1));
    t1 = min(t1, max(tz0, tz1));
  } else if (ro.z < z0 || ro.z > z1) {
    return vec2f(1e9, -1.0);
  }
  if (t1 <= t0 || t1 <= 0.0) { return vec2f(1e9, -1.0); }
  return vec2f(t0, t1);
}

// Pure-ALU macro cloud density (used for fast sun self-shadow marching and
// empty-space skipping — zero texture samples!).
fn nk_density_macro(q: vec3f, n: Nuke) -> f32 {
  let age = n.pos.w;
  let cap_h = n.cap.x;
  let cap_r = n.cap.y;
  let cap_t = n.cap.z;
  let fb_r = n.cap.w;
  let skirt_r = n.wave.w;
  let stem_r = n.glow.z;
  let ak = age / n.ext.x;
  let morph = smoothstep(1.5, 6.8, ak);
  let anvil = smoothstep(7500.0, 14500.0, cap_h);

  let wf = clamp(q.z / max(cap_h, 120.0), 0.0, 1.15);
  let pxy = q.xy - n.wind.xy * (wf * wf);
  let r = length(pxy);
  let gcut = smoothstep(-120.0, -15.0, q.z);
  var d = 0.0;

  // 1. Fireball / overhanging toroidal cap + cumulus crown / stratospheric anvil
  let dz_cap = q.z - cap_h;
  if (abs(dz_cap) < cap_t * 1.48 && r < cap_r * 1.38) {
    let fb_d = length(vec3f(pxy, dz_cap * 1.04)) / max(fb_r, 10.0);
    // Flat/cupped overhanging rim + rolling vortex torus
    let r_maj = cap_r * mix(0.48, 0.57, anvil);
    let r_rx = cap_r * mix(0.52, 0.47, anvil);
    let r_rz = cap_t * mix(0.64, 0.50, anvil);
    let dr = (r - r_maj) / max(r_rx, 10.0);
    let dz = (dz_cap + cap_t * 0.06) / max(r_rz, 10.0);
    let torus_d = sqrt(dr * dr + dz * dz);
    // Towering overshooting crown dome (flattening smoothly at tropopause)
    let crown_h = cap_t * mix(0.84, 0.66, anvil);
    let dz_cr = (q.z - (cap_h + cap_t * mix(0.24, 0.16, anvil))) / max(crown_h, 10.0);
    let r_cr = r / max(cap_r * mix(0.76, 0.86, anvil), 10.0);
    let crown_d = sqrt(r_cr * r_cr + dz_cr * dz_cr);
    let shape_d = mix(fb_d, min(torus_d, crown_d), morph);
    if (shape_d < 1.28) {
      let mask = clamp(1.0 - (shape_d / 1.24) * (shape_d / 1.24), 0.0, 1.0);
      d = max(d, mask * gcut * 0.017);
    }
  }

  // 2. Muscular flaring suction stem
  let stem_vis = smoothstep(0.9, 4.8, ak) * (1.0 - 0.55 * smoothstep(320.0, 960.0, age));
  if (stem_vis > 0.01 && q.z > -55.0 && q.z < cap_h + cap_t * 0.22) {
    let base_flare = 2.0 * exp(-max(q.z, 0.0) / max(fb_r * 0.62, 220.0));
    let top_flare = 1.45 * smoothstep(cap_h * 0.48, cap_h * 0.96, q.z);
    let rs = stem_r * (1.16 + base_flare + top_flare);
    if (r < rs * 1.42) {
      let s_d = r / max(rs * 1.24, 10.0);
      let s_mask = clamp(1.0 - s_d * s_d, 0.0, 1.0) * gcut;
      d = max(d, s_mask * stem_vis * 0.014);
    }
  }

  // 3. Chaotic ground-hugging Mach-stem dust wall / water base surge
  //    (peaks fiercely during blast rollout, then settles between 75..155 s so
  //    flyovers see the devastated wasteland, crater & rising firestorm smoke).
  let skirt_h = mix(fb_r * 0.44, fb_r * 0.68, smoothstep(1.5, 28.0, age / n.ext.y)) * (1.0 - 0.50 * smoothstep(65.0, 150.0, age));
  let sk_age = smoothstep(0.08, 0.75, ak) * (1.0 - smoothstep(75.0, 155.0, age));
  if (sk_age > 0.01 && q.z > -55.0 && q.z < skirt_h * 1.48 && r < skirt_r * 1.28) {
    let u = r / max(skirt_r, 20.0);
    let lip = exp(-pow((u - 0.66) / 0.34, 2.0));
    let h_prof = skirt_h * (0.38 + 0.78 * lip) * (1.0 - smoothstep(0.72, 1.18, u));
    if (q.z < h_prof * 1.30) {
      let v = max(q.z, 0.0) / max(h_prof, 10.0);
      let sk = clamp(1.0 - v * v * 0.72, 0.0, 1.0) * gcut * sk_age;
      d = max(d, sk * 0.014);
    }
  }

  return d * n.wind.z;
}

struct NukeSample {
  sig: f32,
  temp: f32,
  albedo: vec3f,
  // 0..1: deep inside cloud/crevice (for ambient occlusion & internal lantern glow)
  depth_k: f32,
  // 0..1: underside/throat facing down toward ground firestorm
  under_k: f32,
  // 0..1: ionized nitrogen plasma corona (early-mid night glow)
  ion_k: f32,
  // Directional sample coordinate & scale for 1-tap detail sun shadowing
  sh_p: vec3f,
  sh_inv: f32,
};

// Detailed multi-component volumetric sample of the mushroom cloud at local ENU `q`.
fn nk_eval(q: vec3f, n: Nuke, need_fine: bool) -> NukeSample {
  var out = NukeSample(0.0, 0.0, vec3f(0.5), 0.0, 0.0, 0.0, vec3f(0.0), 0.0);
  let age = n.pos.w;
  let cap_h = n.cap.x;
  let cap_r = n.cap.y;
  let cap_t = n.cap.z;
  let fb_r = n.cap.w;
  let skirt_r = n.wave.w;
  let core_temp = n.glow.y;
  let stem_r = n.glow.z;
  let seed = n.glow.w;
  let water = n.north.w;
  let fade = n.wind.z;

  if (q.z < -60.0) { return out; }

  let ak = age / n.ext.x;
  let sk = n.ext.y;
  let morph = smoothstep(1.5, 6.8, ak);
  let anvil = smoothstep(7500.0, 14500.0, cap_h);
  let wf = clamp(q.z / max(cap_h, 120.0), 0.0, 1.15);
  let pxy = q.xy - n.wind.xy * (wf * wf);
  let r = length(pxy);
  let seed_v = vec3f(seed * 13.7, seed * 7.3, seed * 19.1);
  let gcut = smoothstep(-120.0, -15.0, q.z);

  // ---- Component A: Fireball -> Sculpted Toroidal Cauliflower Cap -> Stratospheric Anvil ----
  let dz_cap = q.z - cap_h;
  if (abs(dz_cap) < cap_t * 1.48 && r < cap_r * 1.38) {
    // Early blistering fireball sphere (flattened slightly on bottom when touching ground).
    let touch_flat = select(1.0, 1.22, dz_cap < 0.0) * mix(1.0, 1.0, n.ext.w);
    let fb_d = length(vec3f(pxy, dz_cap * mix(1.02, touch_flat, 1.0 - morph))) / max(fb_r, 10.0);

    // Overhanging rolling toroidal vortex rim: noticeably wider and flatter on its underside
    // than a simple ellipsoid, curling inward toward the stem throat!
    let r_maj = cap_r * mix(0.48, 0.57, anvil);
    let r_rx = cap_r * mix(0.50, 0.45, anvil);
    let r_rz_bot = cap_t * mix(0.48, 0.36, anvil);
    let r_rz_top = cap_t * mix(0.68, 0.52, anvil);
    let r_rz = select(r_rz_top, r_rz_bot, dz_cap < -cap_t * 0.04);
    let dr_m = r - r_maj;
    let dr_n = dr_m / max(r_rx, 10.0);
    // Subtle cupped overhang lift around the outer bottom edge so the torus curls under.
    let cup = smoothstep(0.35, 1.05, r / max(cap_r, 10.0)) * cap_t * 0.14 * morph;
    let dz_tor = (dz_cap + cap_t * 0.05 - cup) / max(r_rz, 10.0);
    let torus_d = sqrt(dr_n * dr_n + dz_tor * dz_tor);

    // Towering asymmetrical cumulonimbus crown surging above the vortex ring,
    // flattening progressively as it hits the tropopause into an anvil with a central boil.
    let crown_top = cap_t * mix(0.86, 0.64, anvil);
    let crown_off = cap_t * mix(0.24, 0.15, anvil);
    let dz_cr = (q.z - (cap_h + crown_off)) / max(crown_top, 10.0);
    let r_cr = r / max(cap_r * mix(0.75, 0.85, anvil), 10.0);
    // Slight top flattening near the tropopause inversion lid.
    let lid_sq = select(1.0, 1.0 + 0.45 * anvil * smoothstep(0.25, 0.95, dz_cr), dz_cr > 0.2);
    let crown_d = sqrt(r_cr * r_cr + dz_cr * dz_cr * lid_sq);

    // Central overshooting turret punching slightly above the stratospheric anvil.
    let ov_r = r / max(cap_r * 0.42, 10.0);
    let ov_z = (q.z - (cap_h + cap_t * 0.42)) / max(cap_t * 0.56, 10.0);
    let over_d = sqrt(ov_r * ov_r + ov_z * ov_z) + (1.0 - anvil) * 0.25;

    let hu = clamp(0.5 + 0.5 * (crown_d - torus_d) / 0.24, 0.0, 1.0);
    var cap_d = mix(crown_d, torus_d, hu) - 0.24 * hu * (1.0 - hu);
    let ho = clamp(0.5 + 0.5 * (over_d - cap_d) / 0.22, 0.0, 1.0);
    cap_d = mix(over_d, cap_d, ho) - 0.22 * ho * (1.0 - ho);

    let shape_d = mix(fb_d, cap_d, morph);
    if (shape_d < 1.30) {
      // Poloidal vortex roll: billows surge up the hot core, crest over the crown,
      // and roll downward & inward around the underside collar!
      let rad_dir = select(vec2f(1.0, 0.0), pxy / r, r > 1.0);
      let roll_ang = -ak * 0.14 * morph;
      let ca = cos(roll_ang);
      let sa = sin(roll_ang);
      let p_r = dr_m * ca - dz_cap * sa;
      let p_z = dr_m * sa + dz_cap * ca;
      let adv_p = vec3f(rad_dir * (r_maj + p_r), p_z);

      let inv_s = 1.0 / max(cap_r * 1.18, 300.0);
      let t_up = vec3f(0.0, 0.0, -ak * 0.015);
      // Macro asymmetric cauliflower turret warp (breaks symmetry decisively!).
      let n_macro = textureSampleLevel(t_noise, s_repeat, adv_p * (inv_s * 0.56) + seed_v + t_up, 0.0);
      let warp = (n_macro.gba - 0.5) * (cap_r * mix(0.16, 0.30, morph));
      let wp = adv_p + warp;

      let n0 = textureSampleLevel(t_noise, s_repeat, wp * (inv_s * 1.12) + seed_v + vec3f(0.0, 0.0, -ak * 0.024), 0.0);
      let n1 = textureSampleLevel(t_noise, s_repeat, wp * (inv_s * 2.75) + seed_v * 1.7 + vec3f(0.0, 0.0, -ak * 0.050), 0.0);

      // Sculptural cumulus billows: bold rounded cauliflower domes bulge OUTWARD,
      // narrow dark crevices carve INWARD. High-frequency octaves stay tight so the
      // outer skyline reads as solid rounded cumulonimbus puffs (zero feathery fuzz!).
      let macro_lobe = smoothstep(0.12, 0.84, n_macro.r * 0.44 + n_macro.g * 0.56);
      let billow_raw = n0.g * 0.58 + n0.b * 0.28 + n0.r * 0.14;
      let billow = smoothstep(0.14, 0.80, billow_raw);
      let fine_w = smoothstep(0.16, 0.84, n1.g * 0.58 + n1.b * 0.28 + n1.a * 0.14);

      let bulge = (macro_lobe - 0.44) * mix(0.28, 0.62, morph);
      let crev0 = pow(clamp(1.0 - billow, 0.0, 1.0), 1.55);
      let erode = crev0 * mix(0.18, 0.34, morph) + (1.0 - fine_w) * mix(0.025, 0.065, morph);
      var sd = shape_d - bulge + erode;

      // Subtle close-range micro relief inside the skin (tapered near outer silhouette).
      if (need_fine && sd < 0.96 && sd > 0.68 && morph > 0.05) {
        let n2 = textureSampleLevel(t_noise, s_repeat, wp * (inv_s * 4.6) + seed_v * 2.3 + vec3f(0.0, 0.0, -ak * 0.05), 0.0);
        sd += (0.50 - (n2.g * 0.62 + n2.b * 0.38)) * 0.035 * morph;
      }

      if (sd < 1.0) {
        let dens = smoothstep(1.0, mix(0.78, 0.88, morph), sd) * gcut;
        // High optical density like solid towering cumulonimbus.
        let sig_cap = dens * mix(0.040, 0.028, morph) * (540.0 / max(fb_r, 220.0)) * 2.25 * mix(1.0, 2.0, morph);

        let dz_n = dz_cap / max(cap_t, 10.0);
        let under_k = smoothstep(0.28, -0.54, dz_n);
        let inner_k = smoothstep(0.92, 0.28, shape_d);
        // Deep narrow convective cracks between cauliflower domes expose the furnace inside!
        let crevice = smoothstep(0.42, 0.86, 1.0 - billow_raw) * smoothstep(0.32, 0.80, 1.0 - fine_w);
        // Early fireball: high-contrast Rayleigh-Taylor plasma cells & dark cooling ash lanes!
        let early_cell = 0.42 + 0.56 * billow + 0.30 * fine_w;
        let mature_cool = smoothstep(3.2, 22.0, ak);
        let mature_hot = clamp(
          under_k * (0.52 + 0.90 * crevice) * (0.52 + 0.48 * inner_k)
          + crevice * 0.52 * (1.0 - smoothstep(0.12, 0.62, dz_n))
          + inner_k * 0.38 * (1.0 - mature_cool * 0.78),
          0.0,
          1.30,
        );
        // Upper crown cools swiftly into thick sunlit cumulonimbus; underside throat blazes!
        let top_cool = 1.0 - smoothstep(-0.12, 0.45, dz_n) * smoothstep(3.0, 14.0, ak) * 0.94;
        let t_local = core_temp * mix(early_cell, mature_hot * top_cool, morph);

        // Authentic thermonuclear coloration:
        // - Upper crown: luminous sunlit cream-ivory cumulus (glacial white over water).
        // - Mid/lower rolling torus (land): unmistakable salmon-apricot / rust-ochre NO2
        //   gas & irradiated pulverized soil blending into dark smoky charcoal-umber underbelly!
        let crown_k = smoothstep(-0.36, 0.50, dz_n) * smoothstep(1.8, 13.0, ak);
        let no2_band = exp(-pow((dz_n + 0.14) / 0.40, 2.0)) * (1.0 - water) * smoothstep(1.2, 9.0, ak) * (1.0 - 0.50 * smoothstep(180.0, 720.0, age));
        let under_smoke = mix(vec3f(0.20, 0.14, 0.11), vec3f(0.50, 0.54, 0.58), water);
        let no2_rust = vec3f(0.76, 0.40, 0.23);
        let sunlit_dome = mix(vec3f(0.95, 0.89, 0.80), vec3f(0.95, 0.97, 0.99), water);
        var alb = mix(under_smoke, sunlit_dome, clamp(0.10 + 0.84 * crown_k + 0.12 * macro_lobe, 0.0, 1.0));
        alb = mix(alb, no2_rust, no2_band * (0.48 + 0.32 * (1.0 - billow_raw)));
        // Deep sculptural AO inside cauliflower folds so sunlit domes pop in 3D relief!
        let turret_ao = 0.46 + 0.62 * (billow * 0.68 + fine_w * 0.32);
        alb *= turret_ao;

        // Subtle high-energy ionized nitrogen fluorescence on the early-mid hot outer shell.
        let ion_age = smoothstep(0.3, 2.5, ak) * (1.0 - smoothstep(12.0, 40.0, age));
        let ion_shell = smoothstep(0.58, 0.94, sd) * (0.4 + 0.6 * under_k) * ion_age;

        out.sig = sig_cap;
        out.temp = t_local;
        out.albedo = alb;
        out.depth_k = clamp(inner_k * 0.58 + (1.0 - crown_k) * 0.42 + (1.0 - billow_raw) * 0.30, 0.0, 1.0);
        out.under_k = under_k * smoothstep(1.08, 0.35, sd);
        out.ion_k = ion_shell;
        out.sh_p = wp * (inv_s * 1.12) + seed_v + vec3f(0.0, 0.0, -ak * 0.024);
        out.sh_inv = inv_s * 1.12;
      }
    }
  }

  // ---- Component B: Muscular, Fluted, Upward-Streaming Suction Stem ----
  let stem_vis = smoothstep(0.9, 4.8, ak) * (1.0 - 0.55 * smoothstep(320.0, 960.0, age));
  if (stem_vis > 0.01 && q.z > -55.0 && q.z < cap_h + cap_t * 0.22) {
    let base_flare = 2.0 * exp(-max(q.z, 0.0) / max(fb_r * 0.62, 220.0));
    let top_flare = 1.45 * smoothstep(cap_h * 0.48, cap_h * 0.96, q.z);
    let rs = stem_r * (1.14 + base_flare + top_flare);
    if (r < rs * 1.44) {
      // Gentle helical twist + rapid vertical streaming striations.
      let twist = q.z * 0.0012;
      let ct = cos(twist);
      let st = sin(twist);
      let sp = vec2f(pxy.x * ct - pxy.y * st, pxy.x * st + pxy.y * ct);
      let s_inv = 1.0 / max(stem_r * 2.0, 180.0);
      let sp0 = vec3f(sp * s_inv * 0.90, (q.z - age * 145.0) * s_inv * 0.42) + seed_v * 0.7;
      let sn0 = textureSampleLevel(t_noise, s_repeat, sp0, 0.0);
      let sn1 = textureSampleLevel(t_noise, s_repeat, vec3f(sp * s_inv * 2.1, (q.z - age * 200.0) * s_inv * 0.55) + seed_v * 1.4, 0.0);
      let lobe = sn0.r * 0.45 + sn0.g * 0.55;
      let flute = sn1.g * 0.55 + sn1.b * 0.30 + sn1.a * 0.15;
      let sd = r / max(rs, 10.0) - (lobe - 0.42) * 0.54 + (1.0 - flute) * 0.36;
      if (sd < 1.0) {
        let dens = smoothstep(1.0, 0.64, sd) * stem_vis * gcut;
        let top_fade = 1.0 - smoothstep(cap_h - cap_t * 0.08, cap_h + cap_t * 0.22, q.z);
        // After ~2 min the lower stem foot thins out as ground debris finishes ascending,
        // revealing the blast crater & ground zero wasteland to flyovers!
        let foot_thin = mix(1.0, 0.22 + 0.78 * smoothstep(250.0, 1900.0, q.z), smoothstep(115.0, 230.0, age));
        let sig_stem = dens * top_fade * foot_thin * 0.020 * (540.0 / max(fb_r, 220.0)) * 1.65;
        if (sig_stem > 1e-5) {
          let throat = smoothstep(cap_h * 0.34, cap_h * 0.95, q.z);
          let t_stem = core_temp * throat * 0.68 * (0.38 + 0.82 * sn1.g);
          // Land stem: pulverized dark umber-terracotta earth & soot rising into
          // rusty salmon-ochre NO2 near the cap throat; water stem: foaming white spray!
          let dirt_col = mix(vec3f(0.36, 0.24, 0.17), vec3f(0.68, 0.39, 0.24), throat * 0.78);
          let stem_alb = mix(dirt_col, vec3f(0.88, 0.91, 0.95), water) * (0.64 + 0.52 * lobe);
          let total = out.sig + sig_stem;
          out.albedo = (out.albedo * out.sig + stem_alb * sig_stem) / max(total, 1e-6);
          if (sig_stem > out.sig) {
            out.sh_p = sp0;
            out.sh_inv = s_inv * 0.90;
          }
          out.sig = max(out.sig, sig_stem);
          out.temp = max(out.temp, t_stem);
          out.depth_k = max(out.depth_k, 0.48);
          out.under_k = max(out.under_k, 0.65 * (1.0 - throat * 0.4));
          out.ion_k = max(out.ion_k, throat * 0.45 * (1.0 - smoothstep(14.0, 44.0, age)));
        }
      }
    }
  }

  // ---- Component C: Chaotic 3D Rolling Mach-Stem Dust Wall / Water Base Surge ----
  // Outward-scaling domain-warped cauliflower billows (NO radial subtraction singularity,
  // so NEVER concentric bullseye rings!). Settles cleanly between 75..155 s so players
  // flying over ground zero see the obliterated city, blown-down forest & crater!
  let skirt_h = mix(fb_r * 0.44, fb_r * 0.68, smoothstep(1.5, 28.0, age / sk)) * (1.0 - 0.50 * smoothstep(65.0, 150.0, age));
  let sk_age = smoothstep(0.08, 0.75, ak) * (1.0 - smoothstep(75.0, 155.0, age));
  if (sk_age > 0.01 && q.z > -55.0 && q.z < skirt_h * 1.48 && r < skirt_r * 1.28) {
    let u = r / max(skirt_r, 20.0);
    // Low chaotic surge wall rolling outward along the ground with irregular height lumps.
    let lip = exp(-pow((u - 0.66) / 0.34, 2.0));
    let inner_apron = exp(-u * u * 2.8) * 0.58;
    let h_prof = skirt_h * (0.34 + 0.80 * lip + inner_apron) * (1.0 - smoothstep(0.72, 1.18, u));
    if (q.z < h_prof * 1.38) {
      let sk_inv = 1.0 / max(skirt_r * 0.46, 520.0);
      // Radial expansion via coordinate scaling (preserves 3D billow isotropy at all radii!).
      let exp_s = 1.0 / (1.0 + age * 0.014);
      let sp_base = vec3f(pxy * exp_s, q.z * 1.10 - age * 14.0) * sk_inv + seed_v * 1.3;
      let sn_w = textureSampleLevel(t_noise, s_repeat, sp_base * 0.55, 0.0);
      let wp_sk = sp_base + (sn_w.rgb - 0.5) * 0.72;
      let sn0 = textureSampleLevel(t_noise, s_repeat, wp_sk * 1.15 + vec3f(0.17, 0.43, 0.0), 0.0);
      // Rotated second octave prevents any axis-aligned or circular pattern.
      let wp_rot = vec3f(wp_sk.x * 0.64 - wp_sk.y * 0.77, wp_sk.x * 0.77 + wp_sk.y * 0.64, wp_sk.z * 1.25);
      let sn1 = textureSampleLevel(t_noise, s_repeat, wp_rot * 2.65 + seed_v * 2.1, 0.0);
      let bill = smoothstep(0.14, 0.84, sn0.r * 0.45 + sn0.g * 0.55);
      let fine = sn1.g * 0.55 + sn1.b * 0.30 + sn1.a * 0.15;
      // Strongly irregular billow lobes tear up both the height profile and circular perimeter!
      let h_mod = h_prof * (0.38 + 1.05 * bill) * (0.72 + 0.45 * sn_w.g);
      let v = max(q.z, 0.0) / max(h_mod, 15.0) + (1.0 - fine) * 0.32;
      let edge_r = smoothstep(1.12, 0.56, u + (0.55 - bill) * 0.52 + (0.50 - sn_w.r) * 0.34);
      if (v < 1.0 && edge_r > 0.01) {
        let dens = smoothstep(1.0, 0.52, v) * edge_r * gcut * sk_age;
        let sig_sk = dens * 0.019 * (540.0 / max(fb_r, 220.0)) * 1.65;
        if (sig_sk > 1e-5) {
          // Dark dusty earth/charcoal surge over land; foaming sea spray over water.
          let dust_lo = vec3f(0.28, 0.22, 0.17);
          let dust_hi = vec3f(0.56, 0.44, 0.34);
          let dust_col = mix(dust_lo, dust_hi, clamp(v * 0.70 + bill * 0.35, 0.0, 1.0));
          let dust_alb = mix(dust_col, vec3f(0.92, 0.95, 0.98), water) * (0.58 + 0.55 * bill);
          let inner_fire = exp(-u * 2.8) * smoothstep(22.0 * sk, 0.5, age);
          let t_sk = core_temp * inner_fire * 0.48 * sn1.g;
          let total = out.sig + sig_sk;
          out.albedo = (out.albedo * out.sig + dust_alb * sig_sk) / max(total, 1e-6);
          if (sig_sk > out.sig) {
            out.sh_p = wp_sk * 1.15;
            out.sh_inv = sk_inv * exp_s * 1.15;
          }
          out.sig = max(out.sig, sig_sk);
          out.temp = max(out.temp, t_sk);
          // Keep outer dust surge dark smoky ash at night — only underlit near the fiery inner core!
          out.under_k = max(out.under_k, (1.0 - v) * exp(-u * 1.55) * 0.48);
        }
      }
    }
  }

  out.sig *= fade;
  return out;
}

// 4-step analytical sun shadow march through the mushroom cloud macro envelope (0 texture taps!).
fn nk_sun_shadow(q: vec3f, sun_l: vec3f, n: Nuke) -> f32 {
  let scale = max(n.cap.y * 0.56, 240.0);
  var steps = array<f32, 4>(0.08, 0.22, 0.48, 0.92);
  var lens = array<f32, 4>(0.12, 0.20, 0.34, 0.54);
  var od = 0.0;
  for (var i = 0; i < 4; i++) {
    let qs = q + sun_l * (steps[i] * scale);
    od += nk_density_macro(qs, n) * (lens[i] * scale);
  }
  return od;
}

// Soft, vaporous Wilson condensation cloud (rarefaction mist dome, t = 0.2..5.5 s).
// Uses a gentle limb fade + patchy cloud erosion so it reads as authentic vaporous
// condensation mist rather than a hard-edged glass bubble!
fn nk_wilson_dome(ro_l: vec3f, rd_l: vec3f, t_max: f32, n: Nuke, sun_l: vec3f, sun_col: vec3f, sky_col: vec3f) -> vec4f {
  let wa = n.wave.z;
  if (wa <= 0.005) { return vec4f(0.0); }
  let wr = n.wave.y;
  let burst = vec3f(0.0, 0.0, n.east.w * 0.25);
  let oc = ro_l - burst;
  let hit = ray_sphere(oc, rd_l, wr);
  if (hit.y <= 0.0) { return vec4f(0.0); }

  let seed_v = vec3f(n.glow.w * 11.3, n.glow.w * 5.7, n.glow.w * 17.1);
  let cs = dot(rd_l, sun_l);
  let phase = 0.52 + 1.6 * nk_hg(cs, 0.55);
  let fb_glow = vec3f(1.0, 0.72, 0.40) * (n.glow.x * 0.95 + 0.35 * smoothstep(1000.0, 4500.0, n.glow.y));

  var L = vec3f(0.0);
  var T = 1.0;
  var ts = array<f32, 2>(hit.x, hit.y);
  for (var k = 0; k < 2; k++) {
    let t = ts[k];
    if (t <= 1.0 || t >= t_max) { continue; }
    let p = ro_l + rd_l * t;
    if (p.z < -5.0) { continue; }
    let nrm = normalize(p - burst);
    let ndv = abs(dot(nrm, rd_l));
    // Soft cloud limb taper: fades gently to 0 at grazing tangent (NO hard glass rim!).
    let limb = smoothstep(0.02, 0.42, ndv) * (0.45 + 0.55 * ndv);
    let wn = textureSampleLevel(t_noise, s_repeat, p * (1.0 / max(wr * 0.65, 240.0)) + seed_v, 0.0);
    let wn2 = textureSampleLevel(t_noise, s_repeat, p * (1.0 / max(wr * 0.25, 110.0)) + seed_v * 1.9, 0.0);
    // Patchy vaporous breakup as the dome dissolves.
    let wisp = smoothstep(0.18 + (1.0 - wa) * 0.42, 0.85, wn.r * 0.55 + wn.g * 0.30 + wn2.g * 0.15);
    if (wisp < 0.01) { continue; }
    // Bell-shaped condensation band hugging the humid lower-to-mid atmosphere.
    let dome = smoothstep(0.0, wr * 0.18, p.z) * (1.0 - 0.35 * smoothstep(wr * 0.65, wr, p.z));
    let tau = wa * wisp * dome * limb * 0.55;
    let a = 1.0 - exp(-tau);
    let ndl = dot(nrm, sun_l) * 0.5 + 0.5;
    let col = vec3f(0.95, 0.97, 1.0) * (sun_col * ndl * phase * 0.55 + sky_col * 1.25) + fb_glow * (0.55 + 0.45 * ndv);
    L += T * col * a;
    T *= (1.0 - a);
  }
  return vec4f(L, 1.0 - T);
}

// Silky horizontal lenticular condensation collar skirts wrapping the stem & cap throat
// (Castle Bravo / Ivy Mike / Redwing ice collars!).
fn nk_collar_rings(
  ro_l: vec3f,
  rd_l: vec3f,
  t_max: f32,
  n: Nuke,
  sun_l: vec3f,
  sun_col: vec3f,
  sky_col: vec3f,
  core_col: vec3f,
  core_power: f32,
  fire_col: vec3f,
  sun_on: bool,
) -> vec4f {
  let age = n.pos.w;
  let ring_vis = smoothstep(3.5, 12.0, age / n.ext.x) * (1.0 - smoothstep(28.0, 58.0, age / n.ext.y)) * n.wind.z;
  if (ring_vis <= 0.005) { return vec4f(0.0); }

  // Smoothly fade infinitely-thin horizontal planes when viewed edge-on (NO razor lines!).
  let edge_fade = smoothstep(0.03, 0.16, abs(rd_l.z));
  if (edge_fade <= 0.005) { return vec4f(0.0); }

  let cap_h = n.cap.x;
  let cap_r = n.cap.y;
  let stem_r = n.glow.z;
  let water = n.north.w;
  let seed_v = vec3f(n.glow.w * 9.1, n.glow.w * 4.3, n.glow.w * 15.7);
  let cs = dot(rd_l, sun_l);
  let phase = 0.48 + 1.55 * nk_hg(cs, 0.58);

  // Iconic wispy atmospheric condensation skirts wrapping cleanly outside the stem waist.
  var rh = array<f32, 3>(cap_h * 0.36, cap_h * 0.58, cap_h * 0.76);
  var r_in = array<f32, 3>(stem_r * 1.38, stem_r * 1.48, cap_r * 0.30);
  var r_out = array<f32, 3>(stem_r * 2.45 + cap_r * 0.09, stem_r * 2.65 + cap_r * 0.14, stem_r * 1.65 + cap_r * 0.36);
  var r_op = array<f32, 3>(0.34, 0.44, 0.42);

  var L = vec3f(0.0);
  var T = 1.0;

  let denom = select(rd_l.z, select(1e-4, -1e-4, rd_l.z < 0.0), abs(rd_l.z) < 1e-4);
  for (var k = 0; k < 3; k++) {
    let z_r = rh[k];
    let t = (z_r - ro_l.z) / denom;
    if (t <= 2.0 || t >= t_max) { continue; }
    let p = ro_l + rd_l * t;
    let wf = clamp(z_r / max(cap_h, 120.0), 0.0, 1.1);
    let pxy = p.xy - n.wind.xy * (wf * wf);
    let r = length(pxy);
    if (r < r_in[k] * 0.8 || r > r_out[k] * 1.32) { continue; }

    let rn = textureSampleLevel(t_noise, s_repeat, vec3f(pxy * (1.0 / max(r_out[k] * 0.78, 220.0)), f32(k) * 0.37 + age * 0.005) + seed_v, 0.0);
    let rn2 = textureSampleLevel(t_noise, s_repeat, vec3f(pxy * (1.0 / max(r_out[k] * 0.32, 100.0)), f32(k) * 0.71 - age * 0.008) + seed_v, 0.0);
    let wisp = smoothstep(0.18, 0.86, rn.r * 0.50 + rn.g * 0.34 + rn2.g * 0.16);
    let r_mod = r_out[k] * (0.64 + 0.58 * wisp);
    let ru = (r - r_in[k]) / max(r_mod - r_in[k], 40.0);
    if (ru <= 0.0 || ru >= 1.0) { continue; }

    let prof = smoothstep(0.0, 0.30, ru) * (1.0 - smoothstep(0.40, 1.0, ru));
    let graze = clamp(0.22 / max(abs(rd_l.z), 0.20), 0.35, 1.10);
    let a = clamp(prof * (0.35 + 0.75 * wisp) * r_op[k] * ring_vis * edge_fade * graze * (0.85 + 0.28 * water), 0.0, 0.72);
    if (a < 0.004) { continue; }

    var sun_lit = vec3f(0.0);
    if (sun_on) {
      let od = nk_sun_shadow(p, sun_l, n);
      sun_lit = sun_col * (exp(-od * 0.90) * phase * 0.72 + 0.18 * exp(-od * 0.26));
    }
    // Subtle warm underglow at night (wispy vapor skirt, never a neon saucer!).
    let d_core = length(vec3f(pxy, z_r - cap_h * 0.90));
    let c_rad = max(cap_r * 0.50, 300.0);
    let fire_lit = core_col * (core_power * (c_rad * c_rad) / (c_rad * c_rad + d_core * d_core) * 0.032 * G.sun_dir.w)
                 + fire_col * (0.28 + 0.25 * (1.0 - f32(k) * 0.28));
    let col = vec3f(0.95, 0.97, 1.0) * (sun_lit + sky_col * 1.10 + fire_lit);
    L += T * col * a;
    T *= (1.0 - a);
  }
  return vec4f(L, 1.0 - T);
}

// Analytical optical shockwave: razor-subtle airborne refraction shimmer + vivid
// ground-hugging Mach-stem dust kick-up ring (never a milky soap bubble!).
fn nk_shockwave(ro_l: vec3f, rd_l: vec3f, t_max: f32, n: Nuke, sun_l: vec3f, sun_col: vec3f, sky_col: vec3f) -> vec4f {
  let age = n.pos.w;
  if (age < 0.05 || age > 22.0) { return vec4f(0.0); }
  let r_sh = n.wave.x;
  let burst = vec3f(0.0, 0.0, n.east.w * 0.30);
  let oc = ro_l - burst;
  let hit = ray_sphere(oc, rd_l, r_sh);
  if (hit.y <= 0.0) { return vec4f(0.0); }

  let fade = smoothstep(0.05, 0.20, age) * exp(-age / 5.5) * n.wind.z;
  if (fade < 0.004) { return vec4f(0.0); }

  var acc = vec3f(0.0);
  var alpha = 0.0;
  var ts = array<f32, 2>(hit.x, hit.y);
  for (var k = 0; k < 2; k++) {
    let t = ts[k];
    if (t <= 1.0 || t >= t_max) { continue; }
    let p = ro_l + rd_l * t;
    if (p.z < -12.0) { continue; }
    let nrm = normalize(p - burst);
    let ndv = abs(dot(nrm, rd_l));
    // Whisper-thin grazing refraction glint on the shock front itself.
    let rim = pow(clamp(1.0 - ndv, 0.0, 1.0), 14.0) * 0.42;
    // Strong ground-hugging Mach-stem blast dust wave racing outward along the terrain!
    let mach = exp(-max(p.z, 0.0) / max(r_sh * 0.035, 35.0)) * (0.28 + 0.65 * pow(clamp(1.0 - ndv, 0.0, 1.0), 3.0));
    let strength = (rim + mach) * fade;
    if (strength < 0.003) { continue; }
    let cs = max(dot(rd_l, sun_l), 0.0);
    let glint = 0.35 + 1.5 * pow(cs, 5.0);
    let fb_tint = vec3f(1.0, 0.72, 0.38) * n.glow.x * 0.38;
    let mach_col = mix(vec3f(0.76, 0.68, 0.58), vec3f(0.92, 0.96, 1.0), n.north.w);
    let base_col = mix(vec3f(0.92, 0.96, 1.0), mach_col, clamp(mach * 2.0, 0.0, 1.0));
    let col = base_col * (sun_col * glint * 0.26 + sky_col * 0.75) + fb_tint;
    let a = clamp(strength * 0.34, 0.0, 0.42);
    acc += col * a;
    alpha = clamp(alpha + a * 0.30, 0.0, 0.40);
  }
  return vec4f(acc, alpha);
}

// Wispy lenticular pileus ice veil hugging the very crest of the rising crown
// (tightly conformed & heavily feathered so it NEVER reads as a detached glass dome!).
fn nk_pileus(ro_l: vec3f, rd_l: vec3f, t_max: f32, n: Nuke, sun_l: vec3f, sun_col: vec3f, sky_col: vec3f) -> vec4f {
  let op = n.ext.z;
  if (op <= 0.008) { return vec4f(0.0); }
  let cap_h = n.cap.x;
  let cap_r = n.cap.y;
  let cap_t = n.cap.z;
  let c = vec3f(n.wind.xy, cap_h + cap_t * 0.06);
  let rad = vec3f(cap_r * 0.72, cap_r * 0.72, cap_t * 0.80);
  let hit = nk_ray_ellipsoid(ro_l, rd_l, c, rad);
  if (hit.y <= 0.0) { return vec4f(0.0); }
  let seed_v = vec3f(n.glow.w * 6.1, n.glow.w * 12.9, n.glow.w * 3.7);
  let cs = dot(rd_l, sun_l);
  let phase = 0.5 + 1.8 * nk_hg(cs, 0.65);
  var L = vec3f(0.0);
  var T = 1.0;
  var ts = array<f32, 2>(hit.x, hit.y);
  for (var k = 0; k < 2; k++) {
    let t = ts[k];
    if (t <= 1.0 || t >= t_max) { continue; }
    let p = ro_l + rd_l * t;
    let e = (p - c) / rad;
    let wn = textureSampleLevel(t_noise, s_repeat, p * (1.0 / max(cap_r * 0.45, 220.0)) + seed_v, 0.0);
    let r_xy = length(e.xy);
    let hood = smoothstep(0.72, 0.94, e.z + (wn.r - 0.5) * 0.36) * (1.0 - smoothstep(0.55, 0.90, r_xy + (wn.g - 0.5) * 0.25));
    if (hood <= 0.004) { continue; }
    let nrm = normalize(e / rad);
    let ndv = abs(dot(nrm, rd_l));
    let limb_fade = smoothstep(0.15, 0.58, ndv);
    let silk = smoothstep(0.28, 0.82, wn.g * 0.55 + wn.b * 0.45);
    let tau = op * hood * silk * limb_fade * 0.14;
    let al = 1.0 - exp(-tau);
    let ndl = dot(nrm, sun_l) * 0.5 + 0.5;
    let col = vec3f(0.97, 0.98, 1.0) * (sun_col * (ndl * 0.50 + 0.16) * phase + sky_col * 1.15);
    L += T * col * al;
    T *= 1.0 - al;
  }
  return vec4f(L, 1.0 - T);
}

// Render one nuclear detonation's volumetric mushroom cloud along view ray `rd`
// (half-resolution pass; flash whiteout veil & night atmospheric skyglow run
// at full resolution in `fs_nuke_up`).
fn trace_nuke(n: Nuke, rd: vec3f, t_scene: f32, uv: vec2f, px: vec2f) -> vec4f {
  let age = n.pos.w;
  if (age < 0.0 || n.wind.z <= 0.001) { return vec4f(0.0); }

  let P0 = n.pos.xyz;
  let E = n.east.xyz;
  let N = n.north.xyz;
  let U = n.up.xyz;

  // Quick outer bounding sphere reject (covers cloud + shockwave + Wilson dome).
  let cap_h = n.cap.x;
  let bound_c = P0 + U * (cap_h * 0.42);
  let bound_r = n.wind.w;
  let outer = ray_sphere(-bound_c, rd, bound_r);
  if (outer.y <= 0.0 || outer.x >= t_scene) {
    return vec4f(0.0);
  }

  let ro_l = vec3f(dot(-P0, E), dot(-P0, N), dot(-P0, U));
  let rd_l = vec3f(dot(rd, E), dot(rd, N), dot(rd, U));
  let sun = G.sun_dir.xyz;
  let sun_l = vec3f(dot(sun, E), dot(sun, N), dot(sun, U));

  // Physical atmosphere & sun lighting at ground zero, mid-cloud, and stratospheric cap.
  let low_w = P0 + U * 120.0;
  let mid_w = P0 + U * (cap_h * 0.65);
  let top_w = P0 + U * (cap_h + n.cap.z * 0.55);
  let lgt_low = light_at_nv(low_w);
  let lgt_mid = light_at_nv(mid_w);
  let lgt_top = light_at_nv(top_w);
  let sun_on = dot(lgt_top.sun + lgt_mid.sun + lgt_low.sun, vec3f(1.0)) > 1e-4;
  let night_k = night_at(U);
  let cs = dot(rd, sun);

  // Tight 3-volume bounding interval: Cap ellipsoid + Stem cylinder + Ground skirt cylinder.
  // Pixels in the empty "armpit" outside the stem & below the overhanging cap skip raymarching!
  let cap_r = n.cap.y;
  let cap_t = n.cap.z;
  let fb_r = n.cap.w;
  let ak = age / n.ext.x;
  let h_cap = nk_ray_ellipsoid(ro_l, rd_l, vec3f(n.wind.xy, cap_h + cap_t * 0.06), vec3f(cap_r * 1.38, cap_r * 1.38, cap_t * 1.48));
  let stem_vis = smoothstep(0.9, 4.8, ak) * (1.0 - 0.55 * smoothstep(320.0, 960.0, age));
  var h_stem = vec2f(1e9, -1.0);
  if (stem_vis > 0.01) {
    let sr_max = n.glow.z * 4.7 + length(n.wind.xy) * 0.65;
    h_stem = nk_ray_cyl(ro_l, rd_l, n.wind.xy * 0.45, -60.0, cap_h + cap_t * 0.24, max(sr_max, fb_r * 1.15));
  }
  let skirt_h = mix(fb_r * 0.44, fb_r * 0.68, smoothstep(1.5, 28.0, age / n.ext.y)) * (1.0 - 0.50 * smoothstep(65.0, 150.0, age));
  let sk_age = smoothstep(0.08, 0.75, ak) * (1.0 - smoothstep(75.0, 155.0, age));
  var h_skirt = vec2f(1e9, -1.0);
  if (sk_age > 0.01) {
    h_skirt = nk_ray_cyl(ro_l, rd_l, vec2f(0.0), -60.0, skirt_h * 1.48, n.wave.w * 1.28);
  }

  var t0 = 1e9;
  var t1 = -1.0;
  if (h_cap.y > 0.0) { t0 = min(t0, h_cap.x); t1 = max(t1, h_cap.y); }
  if (h_stem.y > 0.0) { t0 = min(t0, h_stem.x); t1 = max(t1, h_stem.y); }
  if (h_skirt.y > 0.0) { t0 = min(t0, h_skirt.x); t1 = max(t1, h_skirt.y); }
  t0 = max(t0, 0.5);
  t1 = min(t1, t_scene);

  var T = 1.0;
  var L = vec3f(0.0);
  var t_acc = 0.0;
  var w_acc = 0.0;

  let core_c = vec3f(n.wind.xy, cap_h * 0.88);
  let core_rad = max(cap_r * 0.48, fb_r * 0.86);
  let core_col = nk_blackbody(n.glow.y);
  let core_power = (n.glow.x * 1.15 + 0.65 * exp(-age / (26.0 * n.ext.y))) * smoothstep(520.0, 1350.0, n.glow.y);

  // Ground firestorm crimson-amber underglow illuminating cap underside, collars & stem!
  // Calibrated to NIGHT_EXPOSURE = 5.0 (10x brighter than day) so the underside glows
  // ominous crimson-orange while the outer upper crown stays a dark smoky silhouette!
  let fire_r = n.fire.x;
  let fire_i = n.fire.y;
  let fire_pulse = 0.92 + 0.08 * sin(age * 3.1 + n.glow.w * 19.0);
  let gnd_fire_base = vec3f(1.0, 0.24, 0.04) * (fire_i * fire_pulse * mix(0.24, 0.11, night_k) * G.sun_dir.w * 0.10);

  let d_cam = length(P0);
  let need_fine = d_cam < 34000.0;

  if (t1 > t0) {
    let span = t1 - t0;
    // Adaptive 64-step march: big strides in empty air, tight crisp steps on cloud skin!
    let base_dt = span / 52.0;
    let jit = fract(ign(px) + G.time.w * 0.618034);
    var t = t0 + base_dt * 0.50 * jit;

    let ph_fwd = nk_hg(cs, 0.64);
    let ph_back = nk_hg(cs, -0.22);
    let ph_iso = 1.0 / (4.0 * PI);
    let mu_gnd = max(dot(U, sun), 0.0);

    for (var i = 0; i < 68; i++) {
      if (t >= t1 || T < 0.018) { break; }
      let q = ro_l + rd_l * t;
      if (q.z < -60.0) {
        t += base_dt * 2.2;
        continue;
      }

      let macro_d = nk_density_macro(q, n);
      if (macro_d < 0.00014) {
        t += base_dt * 2.3;
        continue;
      }

      // Crisp steps on the visible outer optical skin; widen gently once deep inside.
      let skin_k = mix(0.95, 0.48, smoothstep(0.05, 0.45, T));
      let dt = min(base_dt * skin_k, t1 - t);
      let s = nk_eval(q, n, need_fine && T > 0.18);
      if (s.sig > 1e-5) {
        let h_frac = clamp(q.z / max(cap_h + cap_t, 200.0), 0.0, 1.0);
        let amb_c = select(
          mix(lgt_low.amb, lgt_mid.amb, h_frac * 2.0),
          mix(lgt_mid.amb, lgt_top.amb, (h_frac - 0.5) * 2.0),
          h_frac > 0.5,
        );

        var sun_lit = vec3f(0.0);
        var od = 0.0;
        if (sun_on) {
          let sun_c = select(
            mix(lgt_low.sun, lgt_mid.sun, h_frac * 2.0),
            mix(lgt_mid.sun, lgt_top.sun, (h_frac - 0.5) * 2.0),
            h_frac > 0.5,
          );
          // 4-step analytical macro self-shadowing + 1-tap directional cauliflower relief!
          od = nk_sun_shadow(q, sun_l, n) * 1.25;
          if (T > 0.04 && s.sh_inv > 0.0) {
            let d_step = max(cap_r * 0.085, 60.0);
            let ns = textureSampleLevel(t_noise, s_repeat, s.sh_p + sun_l * (d_step * s.sh_inv), 0.0);
            let occ_det = smoothstep(0.22, 0.76, ns.g * 0.62 + ns.b * 0.38);
            od += occ_det * 2.35;
          }
          // 3-octave multiple scattering + strong Beer-powder sculptural contrast.
          let ms0 = exp(-od * 1.20) * mix(ph_fwd, ph_back, 0.25);
          let ms1 = 0.40 * exp(-od * 0.36) * mix(ph_fwd * 0.5 + ph_iso * 0.5, ph_iso, 0.45);
          let ms2 = 0.14 * exp(-od * 0.12) * ph_iso;
          let powder = mix(1.0, 1.0 - exp(-s.sig * 190.0), 0.58 * (1.0 - max(cs, 0.0)));
          sun_lit = sun_c * (ms0 + ms1 + ms2) * 4.3 * powder;
        }

        // Sky dome ambient (cooler & deeper in shadowed underside folds so sunlit turrets pop!).
        let sky_open = clamp(0.18 + 0.84 * h_frac - 0.36 * s.depth_k, 0.12, 1.12);
        var amb_lit = amb_c * (1.22 * sky_open);
        if (sun_on) {
          amb_lit += lgt_low.sun * mu_gnd * (0.055 * (1.0 - h_frac * 0.55));
        }

        // Internal incandescent fireball core scattering through the cloud underside & throat!
        // Calibrated for night exposure so cool outer upper billows stay dramatic dark smoke
        // silhouettes while the underside, throat & deep crevices blaze molten amber-orange!
        var fire_lit = vec3f(0.0);
        if (core_power > 0.004) {
          let d_c = length(core_c - q);
          let att = (core_rad * core_rad) / (core_rad * core_rad + d_c * d_c * 1.25);
          let under_mask = mix(1.0, 0.12 + 0.88 * max(s.under_k, s.depth_k * 0.65), smoothstep(1.8, 7.0, ak));
          let fire_t = exp(-od * 0.14) * 0.72 + 0.28 * exp(-s.depth_k * 1.1);
          let night_cal = mix(1.0, 0.34, night_k);
          fire_lit = core_col * (core_power * att * under_mask * fire_t * 0.048 * night_cal * G.sun_dir.w);
        }

        // Persistent ground firestorm crimson-orange underglow illuminating the overhanging
        // cap underside, stem and dust skirt!
        if (fire_i > 0.01) {
          let r_g = length(q.xy);
          let h_att = (fire_r * fire_r) / (fire_r * fire_r + q.z * q.z * 0.95 + r_g * r_g * 0.40);
          fire_lit += gnd_fire_base * (h_att * (0.14 + 1.05 * s.under_k) * (1.0 - 0.68 * h_frac));
        }

        // Direct blackbody plasma / molten-ember emission inside hot gas + subtle early ionized-air glow.
        // At night, exposure is 10x higher, so temper diffuse emit slightly while keeping blazing HDR cores!
        let emit_cal = mix(0.36, 0.20, night_k);
        var emit = nk_blackbody(s.temp) * (emit_cal * G.sun_dir.w);
        if (s.ion_k > 0.004) {
          emit += vec3f(0.34, 0.22, 1.0) * (s.ion_k * mix(0.08, 0.22, night_k) * G.sun_dir.w * 0.06);
        }

        let scat = s.albedo * (sun_lit + amb_lit + fire_lit);
        let step_t = exp(-s.sig * dt);
        let contrib = T * (1.0 - step_t);
        L += contrib * (scat + emit);
        t_acc += contrib * t;
        w_acc += contrib;
        T *= step_t;
      }
      t += dt;
    }
  }

  let cloud_alpha = 1.0 - T;
  let t_mean = select(clamp(outer.x, 100.0, t_scene), t_acc / max(w_acc, 1e-5), w_acc > 1e-4);

  // Silky lenticular condensation collar skirts (cleanly occluded behind the dense stem!).
  let t_ring_max = select(t_scene, min(t_scene, t_mean + 80.0), cloud_alpha > 0.65);
  let rings = nk_collar_rings(ro_l, rd_l, t_ring_max, n, sun_l, lgt_mid.sun, lgt_mid.amb, core_col, core_power, gnd_fire_base, sun_on);
  L = rings.rgb + L * (1.0 - rings.a);
  T *= (1.0 - rings.a);

  // Closely-draped silky pileus ice scarf over the rising crown.
  let pil = nk_pileus(ro_l, rd_l, t_ring_max, n, sun_l, lgt_top.sun, lgt_top.amb);
  L = pil.rgb + L * (1.0 - pil.a);
  T *= (1.0 - pil.a);

  // Vaporous Wilson condensation mist dome (early rarefaction cloud).
  let wilson = nk_wilson_dome(ro_l, rd_l, t_scene, n, sun_l, lgt_low.sun, lgt_low.amb);
  L = wilson.rgb + L * (1.0 - wilson.a);
  T *= (1.0 - wilson.a);

  // Crisp optical shockwave shimmer & ground-hugging Mach-stem dust wave.
  let sw = nk_shockwave(ro_l, rd_l, t_scene, n, sun_l, lgt_mid.sun, lgt_mid.amb);
  L = L + sw.rgb * (0.45 + 0.55 * T);
  let total_a = clamp((1.0 - T) + sw.a * T, 0.0, 1.0);

  if (total_a < 0.001 && dot(L, vec3f(1.0)) < 1e-4) { return vec4f(0.0); }

  // Apply physical aerial perspective haze so distant mushroom clouds sit authentically in the atmosphere.
  let ap = nk_sample_ap(uv, t_mean);
  L = L * ap.T + ap.L * total_a;

  // Smooth bilinear weather-cloud occlusion in front of the nuclear cloud.
  let cvis = nk_cloud_vis(uv, t_mean);
  L *= cvis;
  return vec4f(L, total_a * cvis);
}

// Pass 1: half-resolution volumetric march (4x fewer pixels than full-res).
@fragment fn fs_nuke_march(in: FsIn) -> HalfOut {
  let full = vec2i(textureDimensions(t_depth));
  let pxc = min(vec2i(in.pos.xy) * 2 + nk_sub_px(), full - 1);
  let z = textureLoad(t_depth, pxc, 0);
  var out = HalfOut(vec4f(0.0), z);

  let count = min(i32(NU.head.x + 0.5), 4);
  if (count <= 0 || NU.head.y < 0.5) { return out; }

  let uv = (vec2f(pxc) + 0.5) / vec2f(full);
  let rd = normalize(view_ray(uv));
  var t_scene = 1e7;
  if (z > 0.0) {
    let fwd = normalize(view_ray(vec2f(0.5)));
    t_scene = G.misc.x / z / max(dot(rd, fwd), 0.05);
  }

  // Sort active nukes back-to-front (at most 4).
  var order = array<i32, 4>(0, 1, 2, 3);
  var dists = array<f32, 4>(0.0, 0.0, 0.0, 0.0);
  for (var i = 0; i < count; i++) {
    dists[i] = length(NU.nukes[i].pos.xyz);
  }
  for (var i = 0; i < count; i++) {
    for (var j = i + 1; j < count; j++) {
      if (dists[order[j]] > dists[order[i]]) {
        let tmp = order[i];
        order[i] = order[j];
        order[j] = tmp;
      }
    }
  }

  var acc = vec3f(0.0);
  var T = 1.0;
  for (var i = 0; i < count; i++) {
    let c = trace_nuke(NU.nukes[order[i]], rd, t_scene, uv, vec2f(pxc));
    if (c.a > 0.0 || dot(c.rgb, vec3f(1.0)) > 0.0) {
      acc = c.rgb + acc * (1.0 - c.a);
      T *= (1.0 - c.a);
    }
  }

  out.c = vec4f(acc, 1.0 - T);
  return out;
}

// Full-resolution blinding flash whiteout veil, fireball corona glare, AND
// nighttime atmospheric skyglow dome (fireball illumination + persistent
// firestorm horizon glow). Separates foreground veil (in front of cloud) from
// sky dome glow (behind opaque cloud, so dark smoky mushroom silhouettes stand
// out dramatically against the blazing night sky!).
struct AtmGlow {
  front: vec3f,
  behind: vec3f,
};

fn nk_atmosphere_glow(rd: vec3f, t_scene: f32, count: i32) -> AtmGlow {
  var front = vec3f(0.0);
  var behind = vec3f(0.0);
  let is_sky = t_scene > 5e5;
  // Foreground cockpit / aircraft wings close to the camera keep only subtle lens glare.
  let air_path = 1.0 - exp(-t_scene / 3500.0);

  for (var i = 0; i < count; i++) {
    let n = NU.nukes[i];
    let age = n.pos.w;
    if (age < 0.0) { continue; }
    let P0 = n.pos.xyz;
    let U = n.up.xyz;
    let cap_h = n.cap.x;
    let night_k = night_at(U);

    // 1. Prompt blinding double-flash whiteout lighting the whole sky & air.
    let fi = n.glow.x;
    if (fi > 0.015) {
      let P_fl = P0 + U * min(cap_h, n.cap.w);
      let d_fl = length(P_fl);
      let dir_fl = P_fl / max(d_fl, 1.0);
      let reach = 14000.0 * sqrt(max(n.up.w, 1.0) / 1000.0);
      let att = 1.0 / (1.0 + (d_fl / reach) * (d_fl / reach)) + 0.18 * exp(-d_fl / 90000.0);
      let vcol = mix(vec3f(0.88, 0.95, 1.0), vec3f(1.0, 0.84, 0.62), smoothstep(0.18, 2.8, age));
      let ca = max(dot(rd, dir_fl), 0.0);
      let fwd = 0.65 + 0.70 * pow(ca, 3.0);
      let air = 0.28 + 0.72 * air_path;
      front += vcol * (G.sun_dir.w * 0.88 * fi * fi * att * fwd * air);

      // Tight solar-style forward scattering corona around the blazing fireball.
      if (d_fl < t_scene * 1.05 || is_sky) {
        let halo = pow(ca, 64.0) * 1.15 + pow(ca, 14.0) * 0.26 + pow(ca, 3.2) * 0.045;
        let att_d = exp(-d_fl / 48000.0);
        let fcol = mix(vec3f(0.88, 0.95, 1.0), vec3f(1.0, 0.70, 0.32), smoothstep(0.14, 2.2, age));
        front += fcol * (halo * fi * att_d * G.sun_dir.w * 0.24);
      }
    }

    // 2. Nighttime / twilight atmospheric skyglow dome (calibrated to NIGHT_EXPOSURE = 5.0):
    // Deep volcanic amber-crimson skyglow behind the mushroom cloud so the dark
    // turbulent upper cloud looms starkly against a glowing hellish night sky!
    if (night_k > 0.02) {
      let P_core = P0 + U * clamp(cap_h * 0.72, 300.0, 7000.0);
      let d_core = length(P_core);
      let dir_core = P_core / max(d_core, 1.0);
      let ca_c = max(dot(rd, dir_core), 0.0);
      let el = dot(rd, G.up.xyz);
      let horiz_air = 0.22 + 0.95 * exp(-max(el, 0.0) * 4.8);
      // Smooth continuous air-path factor across terrain-to-sky horizon (ZERO horizon seam!).
      // Foreground aircraft stays crisp; distant horizon terrain and sky blend seamlessly to 1.0.
      let vis_air = air_path * smoothstep(350.0, 3500.0, t_scene) * (0.42 + 0.58 * smoothstep(22000.0, 125000.0, t_scene));

      // (a) Incandescent fireball & rising throat lighting up the night sky dome (0..180 s).
      let fb_sky = (fi * 1.05 + 0.44 * exp(-age / (24.0 * n.ext.y)) + 0.11 * exp(-age / (85.0 * n.ext.y))) * n.wind.z;
      if (fb_sky > 0.005) {
        let d_att = exp(-d_core / 85000.0) / (1.0 + (d_core / 24000.0) * (d_core / 24000.0) * 0.45);
        let lobe = 0.025 + 0.24 * pow(ca_c, 3.0) + 0.78 * pow(ca_c, 10.0) + 1.15 * pow(ca_c, 28.0);
        let sky_col = mix(
          vec3f(0.95, 0.18, 0.025),
          mix(vec3f(1.0, 0.48, 0.09), vec3f(0.90, 0.95, 1.0), smoothstep(0.65, 1.30, fi)),
          smoothstep(34.0 * n.ext.y, 1.5, age),
        );
        behind += sky_col * (fb_sky * d_att * lobe * horiz_air * vis_air * night_k * 0.105);
      }

      // (b) Persistent crimson-amber skyglow dome from the burning 11 km ground firestorm!
      let fire_i = n.fire.y;
      if (fire_i > 0.01) {
        let P_gnd = P0 + U * 500.0;
        let d_g = length(P_gnd);
        let dir_g = P_gnd / max(d_g, 1.0);
        let ca_g = max(dot(rd, dir_g), 0.0);
        let dome_el = exp(-max(el + 0.04, 0.0) * 7.2);
        let ang_w = pow(ca_g, 4.5) * 0.48 + pow(ca_g, 15.0) * 0.92;
        let dist_w = exp(-d_g / 75000.0) * (1.0 / (1.0 + (d_g / 26000.0) * (d_g / 26000.0) * 0.35));
        let pulse = 0.94 + 0.06 * sin(age * 2.4 + n.glow.w * 13.0);
        behind += vec3f(0.96, 0.16, 0.022) * (fire_i * pulse * dome_el * ang_w * dist_w * vis_air * night_k * 0.050);
      }
    }
  }
  return AtmGlow(front, behind);
}

// Pass 2: full-resolution depth-aware joint bilateral upsample + flash veil & night skyglow.
@fragment fn fs_nuke_up(in: FsIn) -> @location(0) vec4f {
  let count = min(i32(NU.head.x + 0.5), 4);
  if (count <= 0) { discard; }

  let p = vec2i(in.pos.xy);
  let z = textureLoad(t_depth, p, 0);
  let rd = normalize(view_ray(in.uv));
  var t_scene = 1e7;
  if (z > 0.0) {
    let fwd = normalize(view_ray(vec2f(0.5)));
    t_scene = G.misc.x / z / max(dot(rd, fwd), 0.05);
  }

  var c = vec4f(0.0);
  if (NU.head.y > 0.5) {
    let sub = nk_sub_px();
    let hd = vec2i(textureDimensions(t_nhalf));
    let dz = select(1e6, G.misc.x / z, z > 0.0);
    let hp = vec2f(p - sub) * 0.5;
    let h0 = vec2i(floor(hp));
    var acc = vec4f(0.0);
    var wsum = 0.0;
    var best = vec4f(0.0);
    var bestd = 1e30;
    for (var k = 0; k < 4; k++) {
      let hq = clamp(h0 + vec2i(k & 1, k >> 1), vec2i(0), hd - 1);
      let sp = vec2f(hq * 2 + sub);
      let ws = max(1.0 - abs(sp - vec2f(p)) * 0.5, vec2f(0.0));
      let s = textureLoad(t_nhalf, hq, 0);
      let zq = textureLoad(t_nhz, hq, 0).r;
      let dq = select(1e6, G.misc.x / zq, zq > 0.0);
      let rel = abs(dq - dz) / max(min(dq, dz), 1.0);
      let wd = 1.0 / (1.0 + rel * rel * 400.0);
      let w = ws.x * ws.y * wd + 1e-5;
      acc += s * w;
      wsum += w;
      if (rel < bestd) { bestd = rel; best = s; }
    }
    c = select(acc / wsum, best, wsum < 0.05);
  }

  let atm = nk_atmosphere_glow(rd, t_scene, count);
  // Skyglow sits BEHIND the opaque mushroom cloud (only ~4% foreground scatter in front),
  // preserving dramatic dark silhouetted smoky turrets against a blazing night sky!
  let rgb = c.rgb + atm.front + atm.behind * (1.0 - c.a * 0.96);
  c = vec4f(rgb, c.a);
  if (c.a < 0.001 && dot(c.rgb, vec3f(1.0)) < 1e-5) { discard; }
  return c;
}
