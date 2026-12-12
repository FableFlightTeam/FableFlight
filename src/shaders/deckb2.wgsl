// The B-2A's cockpit displays (aircraft/b2/pit.rs `screens`). Appended to
// plane.wgsl after deck747.wgsl, whose text, line and page helpers it uses.
//
// The B-2's own display formats are not public beyond photographs; each crew
// station's four colour displays stand in with the 747's primary flight
// display, map, primary and secondary engine pages, and the keypads'
// scratchpads with the steerpoint in use. An estimate, flagged as such in pit.rs.
//
// 48-51 pilot, 52-55 mission commander: flight, map, engines, status.
// 56, 57 the keypads' scratchpads; 58 the standby attitude display.

fn displayb2(id: u32, uv: vec2f, px: f32) -> vec3f {
  // Dark without electrical power.
  if (G.cockpit[2].z < 0.5) { return vec3f(0.0); }
  let pu = max(px, 0.003);
  if (id >= 48u && id <= 55u) {
    switch (id - 48u) % 4u {
      case 0u: { return pfd(uv, pu); }
      case 1u: { return nd(uv, pu); }
      case 2u: { return eicas(uv, pu); }
      default: { return eicas2(uv, pu); }
    }
  }
  if (id == 56u || id == 57u) {
    // STPT and its number, green on the black window (4.7 : 1).
    let q = uv * vec2f(4.7, 1.0);
    let a = max(str_at(q, vec2f(-4.3, 0.0), S_STPT, 1.0, pu * 4.7, -1.0), num_at(q, vec2f(4.3, 0.0), 12.0, 0u, 2u, 1.0, pu * 4.7, 1.0));
    return mix(vec3f(0.0, 0.02, 0.005), C_GREEN, a * 0.9);
  }
  if (id == 58u) {
    // The standby display: the attitude, speed and altitude page, squeezed to its 4 : 3 window.
    return pfd(uv * vec2f(1.0, 0.78), pu);
  }
  return vec3f(0.0);
}
