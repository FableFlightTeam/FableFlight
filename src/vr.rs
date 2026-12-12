//! OpenXR runtime (Vulkan on Linux, D3D12 on Windows) and VR camera helpers.
//!
//! Linux PC VR runtimes for Meta Quest 2 (WiVRn, Monado, SteamVR, ALVR) expose
//! OpenXR over Vulkan (`XR_KHR_vulkan_enable2` or `XR_KHR_vulkan_enable`).
//! Because those runtimes require specific Vulkan instance/device extensions
//! (e.g. DMA-BUF / external memory & semaphore sharing) and select the GPU
//! driving the headset, [`XrVulkanBootstrap`] creates the `wgpu::Instance`,
//! `wgpu::Adapter`, and `wgpu::Device` through `wgpu-hal` before opening the
//! OpenXR session.

use glam::{DQuat, DVec3, Mat4, Quat, Vec3};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

static ACTIVE: AtomicBool = AtomicBool::new(false);

/// Whether an OpenXR VR session is currently active.
pub fn active() -> bool {
    ACTIVE.load(Ordering::Relaxed)
}

pub fn set_active(on: bool) {
    ACTIVE.store(on, Ordering::Relaxed);
}

/// How the tracked controllers are drawn in the cockpit.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Default)]
pub enum HandStyle {
    /// Glowing orbs whose colour shows idle, hover and grab.
    #[default]
    Orbs,
    /// Nothing drawn; the controllers still work.
    Hidden,
}

impl HandStyle {
    pub const ALL: [HandStyle; 2] = [HandStyle::Orbs, HandStyle::Hidden];

    pub fn name(self) -> &'static str {
        match self {
            HandStyle::Orbs => "orbs",
            HandStyle::Hidden => "hidden",
        }
    }

    pub fn parse(s: &str) -> Option<HandStyle> {
        HandStyle::ALL.into_iter().find(|h| h.name() == s)
    }
}

/// The player's VR preferences (Settings › VR), saved in settings.json under `vr`.
#[derive(Clone, Debug, PartialEq)]
pub struct VrPrefs {
    /// How the controllers are drawn.
    pub hands: HandStyle,
    /// The hands can take hold of the yoke or stick. Off for a physical stick or
    /// yoke, so a hand resting near the virtual one never grabs it.
    pub grab_flight_controls: bool,
    /// The cockpit's own yoke or stick is drawn (off: out of the way of the panel).
    pub show_yoke: bool,
    /// Controller vibration, 0 (off) to 1 (full).
    pub haptics: f32,
    /// Engine roughness and damage shake the view (off: only the controllers shake).
    pub cockpit_shake: bool,
    /// Outside views keep the horizon level and follow only the heading.
    pub level_outside: bool,
    /// Comfort vignette while the view is turned for you: 0 off, 1 low, 2 medium, 3 high.
    pub vignette: u8,
    /// Requested headset refresh rate in Hz; 0 keeps the runtime's choice.
    pub refresh_hz: f32,
    /// Hand the runtime each eye's depth, for positional reprojection (ASW, SSW, Monado).
    pub depth_layer: bool,
    /// Menus go to the headset as their own layer, sampled once by the compositor (sharper text).
    pub menu_layer: bool,
    /// The flight pauses when the headset is taken off or its system menu opens.
    pub auto_pause: bool,
}

impl Default for VrPrefs {
    fn default() -> Self {
        Self {
            hands: HandStyle::Orbs,
            grab_flight_controls: true,
            show_yoke: true,
            haptics: 1.0,
            cockpit_shake: false,
            level_outside: true,
            vignette: 0,
            refresh_hz: 0.0,
            depth_layer: true,
            menu_layer: true,
            auto_pause: true,
        }
    }
}

impl VrPrefs {
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "hands": self.hands.name(),
            "grab_flight_controls": self.grab_flight_controls,
            "show_yoke": self.show_yoke,
            "haptics": self.haptics,
            "cockpit_shake": self.cockpit_shake,
            "level_outside": self.level_outside,
            "vignette": self.vignette,
            "refresh_hz": self.refresh_hz,
            "depth_layer": self.depth_layer,
            "menu_layer": self.menu_layer,
            "auto_pause": self.auto_pause,
        })
    }

    /// Reads what `to_json` wrote; anything missing or unreadable keeps its default.
    pub fn from_json(j: &serde_json::Value) -> Self {
        let d = Self::default();
        let b = |k: &str, v: bool| j[k].as_bool().unwrap_or(v);
        let f = |k: &str, v: f32| j[k].as_f64().filter(|x| x.is_finite()).map_or(v, |x| x as f32);
        Self {
            hands: j["hands"].as_str().and_then(HandStyle::parse).unwrap_or(d.hands),
            grab_flight_controls: b("grab_flight_controls", d.grab_flight_controls),
            show_yoke: b("show_yoke", d.show_yoke),
            haptics: f("haptics", d.haptics).clamp(0.0, 1.0),
            cockpit_shake: b("cockpit_shake", d.cockpit_shake),
            level_outside: b("level_outside", d.level_outside),
            vignette: j["vignette"].as_u64().map_or(d.vignette, |v| v.min(3) as u8),
            refresh_hz: f("refresh_hz", d.refresh_hz).clamp(0.0, 500.0),
            depth_layer: b("depth_layer", d.depth_layer),
            menu_layer: b("menu_layer", d.menu_layer),
            auto_pause: b("auto_pause", d.auto_pause),
        }
    }

    /// The vignette's strength at full effect, 0..1.
    pub fn vignette_strength(&self) -> f32 {
        [0.0, 0.45, 0.7, 0.9][self.vignette.min(3) as usize]
    }
}

/// How strongly the comfort vignette closes in for a view turning at `rate`
/// rad/s without the head turning it: nothing below a gentle turn, all of it
/// by a fast roll.
pub fn vignette_amount(strength: f32, rate: f32) -> f32 {
    let t = ((rate - 0.25) / 1.0).clamp(0.0, 1.0);
    strength * t * t * (3.0 - 2.0 * t)
}

/// Base world pose of the seated cockpit head for the current frame, passed
/// into [`crate::render::Renderer::render`] so per-eye OpenXR poses can be
/// applied cleanly without inverting jittered projection matrices.
#[derive(Copy, Clone, Debug)]
pub struct XrViewBase {
    /// World orientation of the reference frame (aircraft cockpit attitude in
    /// cockpit view, or the base camera orientation in menu/external views).
    pub cockpit_rot: Quat,
    /// Recentered head position (body frame, m) that was already baked into
    /// the frame's camera world origin `cam`. Subtracted from each eye's
    /// predicted position so only the tiny IPD + inter-frame delta remains.
    pub head_pos: Vec3,
}

/// GPU instance data for one translucent 3D VR hand indicator orb.
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub struct VrOrb {
    /// Camera-relative 3D position (m) and sphere radius (m) in `w`.
    pub pos_r: [f32; 4],
    /// `x`: visual mode (`0` = idle yellow, `1` = hover glowing yellow, `2` = active cyan);
    /// `y`: pulse/activity strength `0..1`; `z`: grip/trigger amount `0..1`; `w`: reserved.
    pub state: [f32; 4],
}

/// 3D floating UI panel quad rendered stereoscopically in VR (in the recentered
/// head/menu reference frame, rotated by `XrViewBase::cockpit_rot`).
#[derive(Copy, Clone, Debug)]
pub struct VrUiQuad {
    /// Panel center in base frame (m), e.g. `(0, 0, -1.8)`.
    pub center: Vec3,
    /// Unit right axis of the panel in base frame.
    pub right: Vec3,
    /// Unit up axis of the panel in base frame.
    pub up: Vec3,
    /// Half-width and half-height of the panel in metres.
    pub half_w: f32,
    pub half_h: f32,
}

/// GPU instance data for a 3D VR laser beam segment (camera-relative world coords).
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub struct VrLaserBeam {
    /// Start position (xyz) and beam radius in metres (w).
    pub start_r: [f32; 4],
    /// End position (xyz) and far-end fade flag (`0.0` = crisp hit end, `1.0` = fade out).
    pub end_fade: [f32; 4],
    /// RGBA display-space glow color.
    pub color: [f32; 4],
}

/// GPU instance data for a 3D VR laser target dot or controller emitter dot.
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub struct VrLaserDot {
    /// World-relative center (xyz) and outer disc radius in metres (w).
    pub pos_r: [f32; 4],
    /// Surface normal (xyz) facing the viewer (`0,0,0` = camera billboard) and style (`w`: `0` = reticle dot, `1` = controller orb).
    pub norm_style: [f32; 4],
    /// RGBA display-space color (`a` = pressed/pulse intensity).
    pub color: [f32; 4],
}

/// Per-frame VR menu/overlay primitives rendered after tonemap (in LDR display space
/// with a short near plane so UI and lasers are never clipped by orbital globe near planes).
#[derive(Clone, Debug, Default)]
pub struct VrOverlay {
    /// Floating 3D UI quad (presents the egui texture in VR when menus/panels are open).
    pub panel: Option<VrUiQuad>,
    /// The same panel in the recentered tracking frame, for an OpenXR menu layer.
    pub panel_rel: Option<VrUiQuad>,
    /// 3D laser beams (active pointer ray, plus connecting pinch beam on globe).
    pub beams: Vec<VrLaserBeam>,
    /// 3D reticle dot on the UI panel + controller emitter orbs.
    pub dots: Vec<VrLaserDot>,
    /// Continuously advancing wall-clock seconds for smooth hover animations even in paused menus.
    pub time: f32,
}

/// Angular size (radians per egui logical point) of 3D-anchored globe labels in VR.
/// Gives ~0.98° tall city names (14 pt) across all headset FOVs and resolutions.
pub const VR_GLOBE_RAD_PER_PT: f32 = 1.0 / 820.0;

/// Angular size (radians per egui logical point) of 3D-anchored cockpit hand labels in VR.
/// Gives ~1.26° tall control names (15 pt) at arm's length for effortless legibility.
pub const VR_COCKPIT_RAD_PER_PT: f32 = 1.0 / 680.0;

/// How far out and how far below the line of sight a notice fixed to the head
/// sits (`head_card_basis`): read at a glance, clear of what is looked at.
pub const VR_NOTICE_DIST: f32 = 0.8;
pub const VR_NOTICE_DOWN_DEG: f32 = 14.0;

/// A notice card that follows the head (the shader-compile card): its anchor
/// (the card's centre), right and up axes and metres per egui point, in the
/// camera-relative world frame of [`VrGlobeLabels`], for the head at `head`
/// turned `rot` in seated space. It turns with the head, so it stays upright
/// and square to the eyes.
pub fn head_card_basis(base: XrViewBase, head: Vec3, rot: Quat) -> (Vec3, Vec3, Vec3, f32) {
    let down = VR_NOTICE_DOWN_DEG.to_radians();
    let off = Vec3::new(0.0, -down.sin(), -down.cos()) * VR_NOTICE_DIST;
    let rel = base.cockpit_rot * (head - base.head_pos + rot * off);
    let turn = base.cockpit_rot * rot;
    (rel, turn * Vec3::X, turn * Vec3::Y, VR_NOTICE_DIST * VR_COCKPIT_RAD_PER_PT)
}

/// One 3D-anchored label or marker on the VR globe (city, airport, multiplayer plane,
/// or start spot), pre-tessellated in local egui points around `(0, 0)` and projected
/// stereoscopically through each eye's exact view-projection matrix.
#[derive(Clone, Debug)]
pub struct VrGlobeLabel {
    /// Camera-relative 3D position on the Earth surface `(p_ecef - cam)` in metres.
    pub rel_pos: Vec3,
    /// Unit right axis of the viewer-facing billboard plane at `rel_pos` (camera-relative world space).
    pub right: Vec3,
    /// Unit up axis of the viewer-facing billboard plane at `rel_pos` (camera-relative world space).
    pub up: Vec3,
    /// World-space metres per egui logical point (`rel_pos.length() * VR_GLOBE_RAD_PER_PT`).
    pub scale: f32,
    /// Local-space tessellated egui primitives around `(0, 0)` (+X right, +Y down).
    pub primitives: Vec<egui::ClippedPrimitive>,
}

/// Collection of 3D-anchored globe labels/markers projected per eye in VR so text stays
/// locked to the curved 3D planet with exact stereoscopic depth and full headset FOV.
#[derive(Clone, Debug, Default)]
pub struct VrGlobeLabels {
    pub labels: Vec<VrGlobeLabel>,
    pub pixels_per_point: f32,
}

/// Computes a viewer-facing billboard basis `(right, up, scale)` at camera-relative Earth
/// surface point `rel_pos`. Uses `world_up` (globe North / seated +Y) so both eyes share
/// the exact same 3D plane and labels stay upright with the globe.
pub fn globe_label_basis(rel_pos: Vec3, world_up: Vec3, fallback_right: Vec3) -> Option<(Vec3, Vec3, f32)> {
    let dist = rel_pos.length();
    if !dist.is_finite() || dist < 1.0 {
        return None;
    }
    let to_cam = -rel_pos / dist;
    let ref_up = if to_cam.dot(world_up).abs() > 0.98 {
        fallback_right
    } else {
        world_up
    };
    let right = ref_up.cross(to_cam).normalize_or_zero();
    if right.length_squared() < 0.5 {
        return None;
    }
    let up = to_cam.cross(right).normalize_or_zero();
    if up.length_squared() < 0.5 {
        return None;
    }
    let scale = dist * VR_GLOBE_RAD_PER_PT;
    Some((right, up, scale))
}

/// Computes a viewer-facing billboard basis `(right, up, scale)` for a 3D cockpit
/// control tooltip at camera-relative position `rel_pos` (typically 0.25–1.0 m away).
pub fn cockpit_label_basis(rel_pos: Vec3, world_up: Vec3, fallback_right: Vec3) -> Option<(Vec3, Vec3, f32)> {
    let dist = rel_pos.length();
    if !dist.is_finite() || dist < 0.08 {
        return None;
    }
    let to_cam = -rel_pos / dist;
    let ref_up = if to_cam.dot(world_up).abs() > 0.98 {
        fallback_right
    } else {
        world_up
    };
    let right = ref_up.cross(to_cam).normalize_or_zero();
    if right.length_squared() < 0.5 {
        return None;
    }
    let up = to_cam.cross(right).normalize_or_zero();
    if up.length_squared() < 0.5 {
        return None;
    }
    let scale = dist.clamp(0.28, 1.2) * VR_COCKPIT_RAD_PER_PT;
    Some((right, up, scale))
}

impl VrGlobeLabels {
    pub fn is_empty(&self) -> bool {
        self.labels.is_empty()
    }

    /// Projects all 3D-anchored globe labels through `eye_vp` into egui primitives sized
    /// for a target framebuffer of `[eye_w, eye_h]` physical pixels.
    pub fn project_for_eye(&self, eye_vp: Mat4, eye_w: u32, eye_h: u32) -> Vec<egui::ClippedPrimitive> {
        if self.labels.is_empty() || eye_w == 0 || eye_h == 0 {
            return Vec::new();
        }
        let ppp = self.pixels_per_point.max(0.5);
        let sw = eye_w as f32 / ppp;
        let sh = eye_h as f32 / ppp;
        let clip_rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(sw, sh));
        let mut out = Vec::with_capacity(self.labels.len() * 2);

        for lbl in &self.labels {
            let ac = eye_vp * lbl.rel_pos.extend(1.0);
            if ac.w <= 1e-3 {
                continue;
            }
            let ax = ac.x / ac.w;
            let ay = ac.y / ac.w;
            // Generous left margin because text extends to the right (+X) of its anchor dot.
            if !ax.is_finite() || !ay.is_finite() || ax < -1.65 || ax > 1.35 || ay < -1.35 || ay > 1.35 {
                continue;
            }

            let sx_axis = lbl.right * lbl.scale;
            let sy_axis = -lbl.up * lbl.scale;

            for prim in &lbl.primitives {
                let egui::epaint::Primitive::Mesh(src_mesh) = &prim.primitive else {
                    continue;
                };
                if src_mesh.vertices.is_empty() || src_mesh.indices.is_empty() {
                    continue;
                }
                let mut mesh = egui::epaint::Mesh {
                    indices: src_mesh.indices.clone(),
                    vertices: Vec::with_capacity(src_mesh.vertices.len()),
                    texture_id: src_mesh.texture_id,
                };
                let mut ok = true;
                let mut any_visible = false;
                for v in &src_mesh.vertices {
                    let p3d = lbl.rel_pos + sx_axis * v.pos.x + sy_axis * v.pos.y;
                    let c = eye_vp * p3d.extend(1.0);
                    if c.w <= 1e-3 {
                        ok = false;
                        break;
                    }
                    let nx = c.x / c.w;
                    let ny = c.y / c.w;
                    if !nx.is_finite() || !ny.is_finite() {
                        ok = false;
                        break;
                    }
                    if (-1.05..=1.05).contains(&nx) && (-1.05..=1.05).contains(&ny) {
                        any_visible = true;
                    }
                    let px = (nx * 0.5 + 0.5) * sw;
                    let py = (0.5 - ny * 0.5) * sh;
                    mesh.vertices.push(egui::epaint::Vertex {
                        pos: egui::pos2(px, py),
                        uv: v.uv,
                        color: v.color,
                    });
                }
                if ok && any_visible {
                    out.push(egui::ClippedPrimitive {
                        clip_rect,
                        primitive: egui::epaint::Primitive::Mesh(mesh),
                    });
                }
            }
        }
        out
    }
}

/// Tracked OpenXR hand controller state in the recentered seated cockpit frame
/// (+X right, +Y up, -Z forward, origin at the recentered head midpoint).
#[derive(Copy, Clone, Debug)]
pub struct XrHandState {
    pub tracked: bool,
    pub pos: Vec3,
    pub rot: Quat,
    /// OpenXR aim pose (ergonomic pointing ray origin & orientation along `-Z`).
    /// Falls back to `(pos, rot)` if the runtime does not provide a separate aim pose.
    pub aim_tracked: bool,
    pub aim_pos: Vec3,
    pub aim_rot: Quat,
    pub trigger: f32,
    pub squeeze: f32,
    pub thumbstick: [f32; 2],
    pub thumbstick_click: bool,
    pub primary_btn: bool,
    pub secondary_btn: bool,
    pub menu_btn: bool,
}

impl Default for XrHandState {
    fn default() -> Self {
        Self {
            tracked: false,
            pos: Vec3::ZERO,
            rot: Quat::IDENTITY,
            aim_tracked: false,
            aim_pos: Vec3::ZERO,
            aim_rot: Quat::IDENTITY,
            trigger: 0.0,
            squeeze: 0.0,
            thumbstick: [0.0; 2],
            thumbstick_click: false,
            primary_btn: false,
            secondary_btn: false,
            menu_btn: false,
        }
    }
}

/// Normalizes a quaternion safely, falling back to `fallback` if zero/non-finite.
fn safe_quat(q: Quat, fallback: Quat) -> Quat {
    let l2 = q.length_squared();
    if l2.is_finite() && l2 > 1e-12 {
        q / l2.sqrt()
    } else {
        fallback
    }
}

/// Extracts only the horizontal yaw rotation around +Y from a right-handed
/// Y-up, -Z-forward orientation quaternion. Used when capturing the seated
/// VR recenter origin so tilting the head never tilts the horizon.
pub fn yaw_only(q: Quat) -> Quat {
    let q = safe_quat(q, Quat::IDENTITY);
    let fwd = q * Vec3::NEG_Z;
    if fwd.x.hypot(fwd.z) > 1e-3 {
        Quat::from_rotation_y((-fwd.x).atan2(-fwd.z))
    } else {
        Quat::IDENTITY
    }
}

/// Infinite far plane, reverse-Z (1 at `near`, 0 at infinity) asymmetric
/// perspective matrix for an OpenXR eye FOV, matching wgpu's clip space
/// (+X right, +Y up, Z in [0, 1]).
pub fn asymmetric_projection_rev(fov: openxr::Fovf, near: f32) -> Mat4 {
    let tan_l = fov.angle_left.tan();
    let tan_r = fov.angle_right.tan();
    let tan_d = fov.angle_down.tan();
    let tan_u = fov.angle_up.tan();
    let n = near.max(0.01);
    let inv_w = 1.0 / (tan_r - tan_l).max(1e-4);
    let inv_h = 1.0 / (tan_u - tan_d).max(1e-4);
    Mat4::from_cols_array(&[
        2.0 * inv_w, 0.0, 0.0, 0.0,
        0.0, 2.0 * inv_h, 0.0, 0.0,
        (tan_r + tan_l) * inv_w, (tan_u + tan_d) * inv_h, 0.0, -1.0,
        0.0, 0.0, n, 0.0,
    ])
}

/// Builds `(view_proj, inv_view_proj)` for one OpenXR eye.
///
/// `view_proj` includes the eye's translation relative to the frame's camera
/// origin (`cam`) for exact stereoscopic parallax on the cockpit and world.
/// `inv_view_proj` intentionally omits translation so `view_ray(uv)` in
/// `common.wgsl`, `composite.wgsl`, `clouds.wgsl`, and `ao.wgsl` returns a
/// pure ray from the eye rather than amplifying the IPD offset by `1 / near`.
pub fn eye_matrices(
    base: XrViewBase,
    eye_pos_rel: Vec3,
    eye_rot_rel: Quat,
    fov: openxr::Fovf,
    near: f32,
) -> (Mat4, Mat4) {
    let p = asymmetric_projection_rev(fov, near);
    let eye_offset_world = base.cockpit_rot * (eye_pos_rel - base.head_pos);
    let eye_world_rot = safe_quat(base.cockpit_rot * eye_rot_rel, base.cockpit_rot);
    let view_rot = Mat4::from_quat(eye_world_rot.conjugate());
    let view = view_rot * Mat4::from_translation(-eye_offset_world);
    let vp = p * view;
    let inv_vp = (p * view_rot).inverse();
    (vp, inv_vp)
}

#[cfg(target_os = "linux")]
type XrGfx = openxr::Vulkan;
#[cfg(windows)]
type XrGfx = openxr::D3D12;

#[cfg(any(windows, target_os = "linux"))]
#[derive(Clone)]
pub struct XrFrame {
    pub display_time: openxr::Time,
    /// Recentered per-eye poses & FOVs (in cockpit body frame: +X right, +Y up, -Z forward).
    pub views: Vec<openxr::View>,
    pub should_render: bool,
}

#[cfg(any(windows, target_os = "linux"))]
struct ActiveXrFrame {
    display_time: openxr::Time,
    /// Raw OpenXR views in `space` (submitted unchanged to `xrEndFrame` for ATW/ASW).
    views: Vec<openxr::View>,
    images: [Option<usize>; 2],
    should_render: bool,
    /// The near plane of this frame's reversed, infinite-far projection (for the depth layer).
    near: f32,
    /// Both eyes' depth was written into the depth swapchains this frame.
    depth_written: [bool; 2],
    /// The menu layer's pose and size in `space`, when a menu is shown on its own layer.
    ui_quad: Option<(openxr::Posef, openxr::Extent2Df)>,
}

/// One OpenXR swapchain with its images wrapped as wgpu textures. The views
/// drop before the textures, and the textures before the swapchain.
#[cfg(any(windows, target_os = "linux"))]
struct XrChain {
    views: Vec<wgpu::TextureView>,
    _textures: Vec<wgpu::Texture>,
    swapchain: openxr::Swapchain<XrGfx>,
    size: [u32; 2],
    /// The image acquired for the frame being drawn.
    image: Option<usize>,
}

#[cfg(any(windows, target_os = "linux"))]
impl XrChain {
    fn acquire(&mut self) -> openxr::Result<()> {
        let i = self.swapchain.acquire_image()? as usize;
        // (set before the wait, so a failed wait still releases it)
        self.image = Some(i);
        self.swapchain.wait_image(openxr::Duration::INFINITE)
    }

    fn view(&self) -> Option<&wgpu::TextureView> {
        self.views.get(self.image?)
    }

    fn release(&mut self) -> openxr::Result<()> {
        if self.image.take().is_some() {
            self.swapchain.release_image()?;
        }
        Ok(())
    }

    fn sub_image(&self) -> openxr::SwapchainSubImage<'_, XrGfx> {
        openxr::SwapchainSubImage::new()
            .swapchain(&self.swapchain)
            .image_array_index(0)
            .image_rect(openxr::Rect2Di {
                offset: openxr::Offset2Di { x: 0, y: 0 },
                extent: openxr::Extent2Di { width: self.size[0] as i32, height: self.size[1] as i32 },
            })
    }
}

/// Vulkan format numbers for the swapchains FableFlight makes besides the eyes'.
#[cfg(target_os = "linux")]
const DEPTH_RAW_FORMAT: u32 = 126; // VK_FORMAT_D32_SFLOAT
#[cfg(windows)]
const DEPTH_RAW_FORMAT: u32 = 40; // DXGI_FORMAT_D32_FLOAT

/// Creates an OpenXR swapchain and wraps its Vulkan images for wgpu.
#[cfg(target_os = "linux")]
fn make_chain(
    session: &openxr::Session<XrGfx>,
    device: &wgpu::Device,
    raw_format: u32,
    format: wgpu::TextureFormat,
    [w, h]: [u32; 2],
    label: &'static str,
) -> anyhow::Result<XrChain> {
    use ash::vk::{self, Handle as _};
    let depth = format.is_depth_stencil_format();
    let swapchain = session
        .create_swapchain(&openxr::SwapchainCreateInfo {
            create_flags: openxr::SwapchainCreateFlags::EMPTY,
            usage_flags: if depth { openxr::SwapchainUsageFlags::DEPTH_STENCIL_ATTACHMENT } else { openxr::SwapchainUsageFlags::COLOR_ATTACHMENT },
            format: raw_format,
            sample_count: 1,
            width: w,
            height: h,
            face_count: 1,
            array_size: 1,
            mip_count: 1,
        })
        .map_err(|e| anyhow::anyhow!("could not create the {label} swapchain: {e}"))?;
    let images = swapchain.enumerate_images().map_err(|e| anyhow::anyhow!("could not list the {label} images: {e}"))?;
    let hal_dev = unsafe { device.as_hal::<wgpu::hal::api::Vulkan>() }.ok_or_else(|| anyhow::anyhow!("device is not a Vulkan device"))?;
    let size = wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 };
    // OpenXR hands out acquired images in the attachment layout of their kind.
    let uses = if depth { wgpu::TextureUses::DEPTH_STENCIL_WRITE } else { wgpu::TextureUses::COLOR_TARGET };
    let mut textures = Vec::with_capacity(images.len());
    let mut views = Vec::with_capacity(images.len());
    for raw in images {
        let hal_desc = wgpu::hal::TextureDescriptor {
            label: Some(label),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: uses,
            memory_flags: wgpu::hal::MemoryFlags::empty(),
            view_formats: Vec::new(),
        };
        // OpenXR owns the image and its memory: wgpu must never destroy it.
        let hal_tex = unsafe { hal_dev.texture_from_raw(vk::Image::from_raw(raw), &hal_desc, Some(Box::new(|| {})), wgpu::hal::vulkan::TextureMemory::External) };
        let desc = wgpu::TextureDescriptor {
            label: Some(label),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        };
        let texture = unsafe { device.create_texture_from_hal::<wgpu::hal::api::Vulkan>(hal_tex, &desc, uses) };
        views.push(texture.create_view(&wgpu::TextureViewDescriptor { label: Some(label), ..Default::default() }));
        textures.push(texture);
    }
    Ok(XrChain { views, _textures: textures, swapchain, size: [w, h], image: None })
}

/// Creates an OpenXR swapchain and wraps its Direct3D 12 images for wgpu.
#[cfg(windows)]
fn make_chain(
    session: &openxr::Session<XrGfx>,
    device: &wgpu::Device,
    raw_format: u32,
    format: wgpu::TextureFormat,
    [w, h]: [u32; 2],
    label: &'static str,
) -> anyhow::Result<XrChain> {
    use windows::core::Interface;
    let depth = format.is_depth_stencil_format();
    let swapchain = session
        .create_swapchain(&openxr::SwapchainCreateInfo {
            create_flags: openxr::SwapchainCreateFlags::EMPTY,
            usage_flags: if depth { openxr::SwapchainUsageFlags::DEPTH_STENCIL_ATTACHMENT } else { openxr::SwapchainUsageFlags::COLOR_ATTACHMENT },
            format: raw_format,
            sample_count: 1,
            width: w,
            height: h,
            face_count: 1,
            array_size: 1,
            mip_count: 1,
        })
        .map_err(|e| anyhow::anyhow!("could not create the {label} swapchain: {e}"))?;
    let images = swapchain.enumerate_images().map_err(|e| anyhow::anyhow!("could not list the {label} images: {e}"))?;
    let size = wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 };
    let uses = if depth { wgpu::TextureUses::DEPTH_STENCIL_WRITE } else { wgpu::TextureUses::COLOR_TARGET };
    let mut textures = Vec::with_capacity(images.len());
    let mut views = Vec::with_capacity(images.len());
    for raw in images {
        let borrowed = unsafe { windows::Win32::Graphics::Direct3D12::ID3D12Resource::from_raw_borrowed(&raw) }
            .ok_or_else(|| anyhow::anyhow!("OpenXR returned a null {label} image"))?;
        let hal_texture = unsafe { wgpu::hal::dx12::Device::texture_from_raw(borrowed.clone(), format, wgpu::TextureDimension::D2, size, 1, 1) };
        let desc = wgpu::TextureDescriptor {
            label: Some(label),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        };
        let texture = unsafe { device.create_texture_from_hal::<wgpu::hal::api::Dx12>(hal_texture, &desc, uses) };
        views.push(texture.create_view(&wgpu::TextureViewDescriptor { label: Some(label), ..Default::default() }));
        textures.push(texture);
    }
    Ok(XrChain { views, _textures: textures, swapchain, size: [w, h], image: None })
}

/// The per-eye depth swapchains, when the runtime takes depth and has a 32-bit float depth format.
#[cfg(any(windows, target_os = "linux"))]
fn make_depth_chains(
    instance: &openxr::Instance,
    session: &openxr::Session<XrGfx>,
    device: &wgpu::Device,
    runtime_formats: &[u32],
    eye_extents: [[u32; 2]; 2],
) -> Option<[XrChain; 2]> {
    if instance.exts().khr_composition_layer_depth.is_none() {
        log::info!("OpenXR: the runtime takes no depth layer (XR_KHR_composition_layer_depth); reprojection is rotation-only");
        return None;
    }
    if !runtime_formats.contains(&DEPTH_RAW_FORMAT) {
        log::info!("OpenXR: the runtime has no 32-bit float depth swapchain format; no depth layer");
        return None;
    }
    let make = |eye: usize| make_chain(session, device, DEPTH_RAW_FORMAT, wgpu::TextureFormat::Depth32Float, eye_extents[eye], if eye == 0 { "OpenXR left depth" } else { "OpenXR right depth" });
    match (make(0), make(1)) {
        (Ok(l), Ok(r)) => {
            log::info!("OpenXR: depth layer on (positional reprojection)");
            Some([l, r])
        }
        (Err(e), _) | (_, Err(e)) => {
            log::warn!("OpenXR: no depth layer: {e}");
            None
        }
    }
}

/// The extensions FableFlight turns on when the runtime has them.
#[cfg(any(windows, target_os = "linux"))]
fn enable_optional_extensions(available: &openxr::ExtensionSet, enabled: &mut openxr::ExtensionSet) {
    enabled.khr_composition_layer_depth = available.khr_composition_layer_depth;
    enabled.fb_display_refresh_rate = available.fb_display_refresh_rate;
}

/// The refresh rates the headset offers, when the runtime can change them.
#[cfg(any(windows, target_os = "linux"))]
fn refresh_rates(instance: &openxr::Instance, session: &openxr::Session<XrGfx>) -> Vec<f32> {
    if instance.exts().fb_display_refresh_rate.is_none() {
        return Vec::new();
    }
    let mut rates = session.enumerate_display_refresh_rates().unwrap_or_default();
    rates.retain(|r| r.is_finite() && *r > 1.0);
    rates.sort_by(|a, b| a.total_cmp(b));
    rates.dedup_by(|a, b| (*a - *b).abs() < 0.01);
    rates
}

/// The supported rate closest to `want`.
pub fn nearest_rate(rates: &[f32], want: f32) -> Option<f32> {
    rates.iter().copied().min_by(|a, b| (a - want).abs().total_cmp(&(b - want).abs()))
}

/// A recentered-frame pose (the frame `XrFrame::views` and the menus use) back
/// in the runtime's tracking space, given the recentering origin.
pub fn to_tracking_space(origin: (Quat, Vec3), pos: Vec3, rot: Quat) -> (Vec3, Quat) {
    let (q, p) = origin;
    (q * pos + p, (q * rot).normalize())
}

#[cfg(any(windows, target_os = "linux"))]
struct XrInput {
    /// Drop hand action spaces before actions, action_set, and session.
    aim_spaces: [openxr::Space; 2],
    hand_spaces: [openxr::Space; 2],
    aim_pose: openxr::Action<openxr::Posef>,
    hand_pose: openxr::Action<openxr::Posef>,
    trigger: openxr::Action<f32>,
    squeeze: openxr::Action<f32>,
    thumbstick: openxr::Action<openxr::Vector2f>,
    thumbstick_click: openxr::Action<bool>,
    primary_btn: openxr::Action<bool>,
    secondary_btn: openxr::Action<bool>,
    menu_btn: openxr::Action<bool>,
    haptic: openxr::Action<openxr::Haptic>,
    action_set: openxr::ActionSet,
    hand_paths: [openxr::Path; 2],
}

#[cfg(any(windows, target_os = "linux"))]
impl XrInput {
    fn new(instance: &openxr::Instance, session: &openxr::Session<XrGfx>) -> anyhow::Result<Self> {
        let left = instance.string_to_path("/user/hand/left")?;
        let right = instance.string_to_path("/user/hand/right")?;
        let hand_paths = [left, right];

        let action_set = instance.create_action_set("flight_controls", "Flight Controls", 0)?;
        let hand_pose = action_set.create_action::<openxr::Posef>("hand_pose", "Hand Pose", &hand_paths)?;
        let aim_pose = action_set.create_action::<openxr::Posef>("aim_pose", "Aim Pose", &hand_paths)?;
        let trigger = action_set.create_action::<f32>("trigger", "Trigger", &hand_paths)?;
        let squeeze = action_set.create_action::<f32>("squeeze", "Grip Squeeze", &hand_paths)?;
        let thumbstick = action_set.create_action::<openxr::Vector2f>("thumbstick", "Thumbstick", &hand_paths)?;
        let thumbstick_click = action_set.create_action::<bool>("thumbstick_click", "Thumbstick Click", &hand_paths)?;
        let primary_btn = action_set.create_action::<bool>("primary_btn", "Primary Button", &hand_paths)?;
        let secondary_btn = action_set.create_action::<bool>("secondary_btn", "Secondary Button", &hand_paths)?;
        let menu_btn = action_set.create_action::<bool>("menu_btn", "Menu Button", &[left])?;
        let haptic = action_set.create_action::<openxr::Haptic>("haptic", "Haptic Feedback", &hand_paths)?;

        let p = |s: &str| instance.string_to_path(s);

        // Meta Quest / Oculus Touch controllers
        if let Ok(profile) = p("/interaction_profiles/oculus/touch_controller") {
            let mut b = Vec::new();
            for (s, _) in [("left", left), ("right", right)] {
                if let Ok(path) = p(&format!("/user/hand/{s}/input/grip/pose")) { b.push(openxr::Binding::new(&hand_pose, path)); }
                if let Ok(path) = p(&format!("/user/hand/{s}/input/aim/pose")) { b.push(openxr::Binding::new(&aim_pose, path)); }
                if let Ok(path) = p(&format!("/user/hand/{s}/input/trigger/value")) { b.push(openxr::Binding::new(&trigger, path)); }
                if let Ok(path) = p(&format!("/user/hand/{s}/input/squeeze/value")) { b.push(openxr::Binding::new(&squeeze, path)); }
                if let Ok(path) = p(&format!("/user/hand/{s}/input/thumbstick")) { b.push(openxr::Binding::new(&thumbstick, path)); }
                if let Ok(path) = p(&format!("/user/hand/{s}/input/thumbstick/click")) { b.push(openxr::Binding::new(&thumbstick_click, path)); }
                if let Ok(path) = p(&format!("/user/hand/{s}/output/haptic")) { b.push(openxr::Binding::new(&haptic, path)); }
            }
            if let Ok(path) = p("/user/hand/left/input/x/click") { b.push(openxr::Binding::new(&primary_btn, path)); }
            if let Ok(path) = p("/user/hand/right/input/a/click") { b.push(openxr::Binding::new(&primary_btn, path)); }
            if let Ok(path) = p("/user/hand/left/input/y/click") { b.push(openxr::Binding::new(&secondary_btn, path)); }
            if let Ok(path) = p("/user/hand/right/input/b/click") { b.push(openxr::Binding::new(&secondary_btn, path)); }
            if let Ok(path) = p("/user/hand/left/input/menu/click") { b.push(openxr::Binding::new(&menu_btn, path)); }
            let _ = instance.suggest_interaction_profile_bindings(profile, &b);
        }

        // Valve Index controllers
        if let Ok(profile) = p("/interaction_profiles/valve/index_controller") {
            let mut b = Vec::new();
            for s in ["left", "right"] {
                if let Ok(path) = p(&format!("/user/hand/{s}/input/grip/pose")) { b.push(openxr::Binding::new(&hand_pose, path)); }
                if let Ok(path) = p(&format!("/user/hand/{s}/input/aim/pose")) { b.push(openxr::Binding::new(&aim_pose, path)); }
                if let Ok(path) = p(&format!("/user/hand/{s}/input/trigger/value")) { b.push(openxr::Binding::new(&trigger, path)); }
                if let Ok(path) = p(&format!("/user/hand/{s}/input/squeeze/value")) { b.push(openxr::Binding::new(&squeeze, path)); }
                if let Ok(path) = p(&format!("/user/hand/{s}/input/thumbstick")) { b.push(openxr::Binding::new(&thumbstick, path)); }
                if let Ok(path) = p(&format!("/user/hand/{s}/input/thumbstick/click")) { b.push(openxr::Binding::new(&thumbstick_click, path)); }
                if let Ok(path) = p(&format!("/user/hand/{s}/input/a/click")) { b.push(openxr::Binding::new(&primary_btn, path)); }
                if let Ok(path) = p(&format!("/user/hand/{s}/input/b/click")) { b.push(openxr::Binding::new(&secondary_btn, path)); }
                if let Ok(path) = p(&format!("/user/hand/{s}/output/haptic")) { b.push(openxr::Binding::new(&haptic, path)); }
            }
            let _ = instance.suggest_interaction_profile_bindings(profile, &b);
        }

        // Windows Mixed Reality controllers
        if let Ok(profile) = p("/interaction_profiles/microsoft/motion_controller") {
            let mut b = Vec::new();
            for s in ["left", "right"] {
                if let Ok(path) = p(&format!("/user/hand/{s}/input/grip/pose")) { b.push(openxr::Binding::new(&hand_pose, path)); }
                if let Ok(path) = p(&format!("/user/hand/{s}/input/aim/pose")) { b.push(openxr::Binding::new(&aim_pose, path)); }
                if let Ok(path) = p(&format!("/user/hand/{s}/input/trigger/value")) { b.push(openxr::Binding::new(&trigger, path)); }
                if let Ok(path) = p(&format!("/user/hand/{s}/input/squeeze/click")) { b.push(openxr::Binding::new(&squeeze, path)); }
                if let Ok(path) = p(&format!("/user/hand/{s}/input/thumbstick")) { b.push(openxr::Binding::new(&thumbstick, path)); }
                if let Ok(path) = p(&format!("/user/hand/{s}/input/thumbstick/click")) { b.push(openxr::Binding::new(&thumbstick_click, path)); }
                if let Ok(path) = p(&format!("/user/hand/{s}/output/haptic")) { b.push(openxr::Binding::new(&haptic, path)); }
            }
            if let Ok(path) = p("/user/hand/left/input/menu/click") { b.push(openxr::Binding::new(&menu_btn, path)); }
            let _ = instance.suggest_interaction_profile_bindings(profile, &b);
        }

        // HTC Vive controllers
        if let Ok(profile) = p("/interaction_profiles/htc/vive_controller") {
            let mut b = Vec::new();
            for s in ["left", "right"] {
                if let Ok(path) = p(&format!("/user/hand/{s}/input/grip/pose")) { b.push(openxr::Binding::new(&hand_pose, path)); }
                if let Ok(path) = p(&format!("/user/hand/{s}/input/aim/pose")) { b.push(openxr::Binding::new(&aim_pose, path)); }
                if let Ok(path) = p(&format!("/user/hand/{s}/input/trigger/value")) { b.push(openxr::Binding::new(&trigger, path)); }
                if let Ok(path) = p(&format!("/user/hand/{s}/input/squeeze/click")) { b.push(openxr::Binding::new(&squeeze, path)); }
                if let Ok(path) = p(&format!("/user/hand/{s}/input/trackpad")) { b.push(openxr::Binding::new(&thumbstick, path)); }
                if let Ok(path) = p(&format!("/user/hand/{s}/input/trackpad/click")) { b.push(openxr::Binding::new(&primary_btn, path)); }
                if let Ok(path) = p(&format!("/user/hand/{s}/output/haptic")) { b.push(openxr::Binding::new(&haptic, path)); }
            }
            if let Ok(path) = p("/user/hand/left/input/menu/click") { b.push(openxr::Binding::new(&menu_btn, path)); }
            let _ = instance.suggest_interaction_profile_bindings(profile, &b);
        }

        // Khronos Simple Controller universal fallback
        if let Ok(profile) = p("/interaction_profiles/khr/simple_controller") {
            let mut b = Vec::new();
            for s in ["left", "right"] {
                if let Ok(path) = p(&format!("/user/hand/{s}/input/grip/pose")) { b.push(openxr::Binding::new(&hand_pose, path)); }
                if let Ok(path) = p(&format!("/user/hand/{s}/input/aim/pose")) { b.push(openxr::Binding::new(&aim_pose, path)); }
                if let Ok(path) = p(&format!("/user/hand/{s}/input/select/click")) { b.push(openxr::Binding::new(&trigger, path)); }
                if let Ok(path) = p(&format!("/user/hand/{s}/output/haptic")) { b.push(openxr::Binding::new(&haptic, path)); }
            }
            if let Ok(path) = p("/user/hand/left/input/menu/click") { b.push(openxr::Binding::new(&menu_btn, path)); }
            let _ = instance.suggest_interaction_profile_bindings(profile, &b);
        }

        session.attach_action_sets(&[&action_set])?;
        let left_space = hand_pose.create_space(session, left, openxr::Posef::IDENTITY)?;
        let right_space = hand_pose.create_space(session, right, openxr::Posef::IDENTITY)?;
        let left_aim = aim_pose.create_space(session, left, openxr::Posef::IDENTITY)?;
        let right_aim = aim_pose.create_space(session, right, openxr::Posef::IDENTITY)?;

        Ok(Self {
            aim_spaces: [left_aim, right_aim],
            hand_spaces: [left_space, right_space],
            aim_pose,
            hand_pose,
            trigger,
            squeeze,
            thumbstick,
            thumbstick_click,
            primary_btn,
            secondary_btn,
            menu_btn,
            haptic,
            action_set,
            hand_paths,
        })
    }
}

/// Active OpenXR headset session.
///
/// Field drop order is critical: `views` and `textures` MUST drop before
/// `swapchains`, and `swapchains` / `input` / `space` / `frame_stream` / `frame_wait` /
/// `session` MUST drop before `instance` and `_entry`.
#[cfg(any(windows, target_os = "linux"))]
pub struct OpenXrRuntime {
    /// Per-eye depth swapchains (the depth layer), and the menu layer's swapchain.
    depth: Option<[XrChain; 2]>,
    ui: Option<XrChain>,
    views: [Vec<wgpu::TextureView>; 2],
    _textures: [Vec<wgpu::Texture>; 2],
    swapchains: [openxr::Swapchain<XrGfx>; 2],
    input: Option<XrInput>,
    space: openxr::Space,
    frame_stream: openxr::FrameStream<XrGfx>,
    frame_wait: openxr::FrameWaiter,
    session: openxr::Session<XrGfx>,
    _system: openxr::SystemId,
    instance: openxr::Instance,
    _entry: openxr::Entry,
    extent: [u32; 2],
    eye_extents: [[u32; 2]; 2],
    format: wgpu::TextureFormat,
    blend: openxr::EnvironmentBlendMode,
    runtime_name: String,
    session_state: openxr::SessionState,
    running: bool,
    exiting: bool,
    active_frame: Option<ActiveXrFrame>,
    tracking_origin: Option<(Quat, Vec3)>,
    last_head_pose: Option<(Vec3, Quat)>,
    last_hands: [XrHandState; 2],
    /// The eye swapchains' format, as the runtime numbers it (for the menu layer's swapchain).
    color_raw: u32,
    /// The frame waited for at the start of the game's frame, not begun yet.
    pending: Option<openxr::FrameState>,
    /// The display time of the frame waited for before it.
    prev_display: Option<openxr::Time>,
    /// The player's choices: depth layer on, refresh rate (0 = runtime's), vibration 0..1.
    want_depth: bool,
    want_hz: f32,
    applied_hz: Option<f32>,
    haptic_gain: f32,
    refresh_rates: Vec<f32>,
    /// The headset's frame time, seconds (from the last frame waited for).
    period: Option<f64>,
}

/// Linux Vulkan bootstrap: creates the OpenXR instance, queries the runtime's
/// Vulkan requirements, creates the `VkInstance` / `VkPhysicalDevice` /
/// `VkDevice` via `XR_KHR_vulkan_enable2` (or `XR_KHR_vulkan_enable`), and
/// wraps them for `wgpu`.
#[cfg(target_os = "linux")]
pub struct XrVulkanBootstrap {
    entry: openxr::Entry,
    instance: openxr::Instance,
    system: openxr::SystemId,
    use_enable2: bool,
    vk_entry: ash::Entry,
    vk_instance: ash::Instance,
    vk_physical_device: ash::vk::PhysicalDevice,
}

#[cfg(target_os = "linux")]
impl XrVulkanBootstrap {
    /// Connects to the active Linux OpenXR runtime and builds a compatible
    /// `wgpu::Instance` and `wgpu::Adapter` on the headset's GPU.
    pub fn init() -> anyhow::Result<(wgpu::Instance, wgpu::Adapter, Self)> {
        use ash::vk::{self, Handle as _};
        use std::ffi::{CStr, CString, c_void};

        let entry = unsafe { openxr::Entry::load(&()) }
            .or_else(|e1| unsafe { openxr::Entry::load_from(Path::new("libopenxr_loader.so"), &()) }.map_err(|_| e1))
            .map_err(|e| anyhow::anyhow!("OpenXR loader (libopenxr_loader.so.1) unavailable: {e}"))?;
        let available = entry
            .enumerate_extensions()
            .map_err(|e| anyhow::anyhow!("could not query OpenXR extensions (is an OpenXR runtime such as WiVRn, SteamVR, or Monado active?): {e}"))?;
        let use_enable2 = if available.khr_vulkan_enable2 {
            true
        } else if available.khr_vulkan_enable {
            false
        } else {
            anyhow::bail!("the active OpenXR runtime does not support Vulkan (neither XR_KHR_vulkan_enable2 nor XR_KHR_vulkan_enable)");
        };
        let mut enabled = openxr::ExtensionSet::default();
        if use_enable2 {
            enabled.khr_vulkan_enable2 = true;
        } else {
            enabled.khr_vulkan_enable = true;
        }
        enable_optional_extensions(&available, &mut enabled);
        let xr_instance = entry
            .create_instance(
                &openxr::ApplicationInfo {
                    application_name: "FableFlight",
                    application_version: 1,
                    engine_name: "FableFlight",
                    engine_version: 1,
                    api_version: openxr::Version::new(1, 0, 0),
                },
                &enabled,
                &[],
                &(),
            )
            .map_err(|e| anyhow::anyhow!("OpenXR instance creation failed (check that WiVRn / SteamVR / Monado is running and active_runtime.json is set): {e}"))?;
        let system = xr_instance
            .system(openxr::FormFactor::HEAD_MOUNTED_DISPLAY)
            .map_err(|e| anyhow::anyhow!("no OpenXR headset is available (connect your Meta Quest 2 via WiVRn / ALVR / SteamVR first): {e}"))?;
        let req = xr_instance
            .graphics_requirements::<openxr::Vulkan>(system)
            .map_err(|e| anyhow::anyhow!("OpenXR Vulkan requirements failed: {e}"))?;

        let vk_entry = unsafe { ash::Entry::load() }
            .map_err(|e| anyhow::anyhow!("could not load Vulkan loader (libvulkan.so.1): {e}"))?;
        let loader_ver = unsafe { vk_entry.try_enumerate_instance_version() }
            .map_err(|e| anyhow::anyhow!("vkEnumerateInstanceVersion failed: {e}"))?
            .unwrap_or(vk::API_VERSION_1_0);
        let min_vk = vk::make_api_version(
            0,
            req.min_api_version_supported.major() as u32,
            req.min_api_version_supported.minor() as u32,
            0,
        );
        let max_vk = vk::make_api_version(
            0,
            req.max_api_version_supported.major() as u32,
            req.max_api_version_supported.minor() as u32,
            0,
        );
        if loader_ver < min_vk {
            anyhow::bail!(
                "Vulkan {}.{}.{} is older than the OpenXR runtime minimum ({}.{})",
                vk::api_version_major(loader_ver),
                vk::api_version_minor(loader_ver),
                vk::api_version_patch(loader_ver),
                req.min_api_version_supported.major(),
                req.min_api_version_supported.minor(),
            );
        }
        // Stay within both wgpu-hal's max (1.3) and the OpenXR runtime's tested range (>= 1.1).
        let app_vk_ver = if loader_ver < vk::API_VERSION_1_1 {
            vk::API_VERSION_1_0
        } else {
            loader_ver.min(vk::API_VERSION_1_3).min(max_vk.max(vk::API_VERSION_1_1))
        };

        let wgpu_flags = wgpu::InstanceFlags::empty();
        let wgpu_exts = wgpu::hal::vulkan::Instance::desired_extensions(&vk_entry, app_vk_ver, wgpu_flags)
            .map_err(|e| anyhow::anyhow!("Vulkan instance extensions query failed: {e}"))?;

        let mut legacy_ext_cstrings: Vec<CString> = Vec::new();
        let mut ext_ptrs: Vec<*const std::ffi::c_char> = wgpu_exts.iter().map(|s| s.as_ptr()).collect();
        if !use_enable2 {
            let needed = xr_instance
                .vulkan_legacy_instance_extensions(system)
                .map_err(|e| anyhow::anyhow!("could not query OpenXR Vulkan instance extensions: {e}"))?;
            for name in needed.split_whitespace() {
                let cs = CString::new(name)?;
                if !wgpu_exts.iter().any(|e| *e == cs.as_c_str())
                    && !legacy_ext_cstrings.iter().any(|e| e.as_c_str() == cs.as_c_str())
                {
                    legacy_ext_cstrings.push(cs);
                }
            }
            for cs in &legacy_ext_cstrings {
                ext_ptrs.push(cs.as_ptr());
            }
        }

        let app_info = vk::ApplicationInfo::default()
            .application_name(c"FableFlight")
            .application_version(1)
            .engine_name(c"wgpu-hal")
            .engine_version(2)
            .api_version(app_vk_ver);
        let create_info = vk::InstanceCreateInfo::default()
            .application_info(&app_info)
            .enabled_extension_names(&ext_ptrs);

        let vk_instance = if use_enable2 {
            let get_proc: openxr::sys::platform::VkGetInstanceProcAddr = unsafe {
                std::mem::transmute(vk_entry.static_fn().get_instance_proc_addr)
            };
            let raw = unsafe {
                xr_instance.create_vulkan_instance(
                    system,
                    get_proc,
                    &create_info as *const vk::InstanceCreateInfo as *const c_void,
                )
            }
            .map_err(|e| anyhow::anyhow!("xrCreateVulkanInstanceKHR failed: {e}"))?
            .map_err(|vk_err| anyhow::anyhow!("OpenXR Vulkan instance creation failed (VkResult {vk_err})"))?;
            let handle = vk::Instance::from_raw(raw as u64);
            unsafe { ash::Instance::load(vk_entry.static_fn(), handle) }
        } else {
            unsafe { vk_entry.create_instance(&create_info, None) }
                .map_err(|e| anyhow::anyhow!("vkCreateInstance for OpenXR failed: {e}"))?
        };

        let raw_phd = unsafe {
            xr_instance.vulkan_graphics_device(system, vk_instance.handle().as_raw() as *const c_void)
        }
        .map_err(|e| anyhow::anyhow!("xrGetVulkanGraphicsDevice failed: {e}"))?;
        let vk_physical_device = vk::PhysicalDevice::from_raw(raw_phd as u64);
        if vk_physical_device == vk::PhysicalDevice::null() {
            anyhow::bail!("OpenXR returned a null Vulkan physical device");
        }

        let has_nv_optimus = unsafe { vk_entry.enumerate_instance_layer_properties() }
            .map(|layers| layers.iter().any(|l| l.layer_name_as_c_str() == Ok(c"VK_LAYER_NV_optimus")))
            .unwrap_or(false);
        let hal_instance = unsafe {
            wgpu::hal::vulkan::Instance::from_raw(
                vk_entry.clone(),
                vk_instance.clone(),
                app_vk_ver,
                0,
                None,
                wgpu_exts,
                wgpu_flags,
                wgpu::MemoryBudgetThresholds::default(),
                has_nv_optimus,
                None,
            )
        }
        .map_err(|e| anyhow::anyhow!("wgpu-hal Vulkan instance wrap failed: {e}"))?;

        let exposed = hal_instance
            .expose_adapter(vk_physical_device)
            .ok_or_else(|| anyhow::anyhow!("wgpu could not expose the Vulkan GPU required by OpenXR"))?;
        let wgpu_instance = unsafe { wgpu::Instance::from_hal::<wgpu::hal::api::Vulkan>(hal_instance) };
        let adapter = unsafe { wgpu_instance.create_adapter_from_hal(exposed) };

        let runtime_name = xr_instance
            .properties()
            .map(|p| p.runtime_name)
            .unwrap_or_else(|_| "OpenXR".into());
        log::info!(
            "OpenXR Vulkan bootstrap ready ({runtime_name}, {}, Vulkan {}.{})",
            if use_enable2 { "XR_KHR_vulkan_enable2" } else { "XR_KHR_vulkan_enable" },
            vk::api_version_major(app_vk_ver),
            vk::api_version_minor(app_vk_ver),
        );

        let _ = CStr::from_bytes_with_nul; // keep import clean if unused
        Ok((
            wgpu_instance,
            adapter,
            Self {
                entry,
                instance: xr_instance,
                system,
                use_enable2,
                vk_entry,
                vk_instance,
                vk_physical_device,
            },
        ))
    }

    /// Creates the logical `VkDevice` through OpenXR (injecting all runtime-
    /// required device extensions) and wraps it into a `wgpu::Device`/`Queue`.
    pub fn create_device(
        &self,
        adapter: &wgpu::Adapter,
        desc: &wgpu::DeviceDescriptor,
    ) -> anyhow::Result<(wgpu::Device, wgpu::Queue, u32)> {
        use ash::vk::{self, Handle as _};
        use std::ffi::{CString, c_void};

        let (open_device, family_index) = unsafe {
            let hal_adapter = adapter
                .as_hal::<wgpu::hal::api::Vulkan>()
                .ok_or_else(|| anyhow::anyhow!("adapter is not a Vulkan adapter"))?;

            let qprops = self.vk_instance.get_physical_device_queue_family_properties(self.vk_physical_device);
            let family_index = qprops
                .iter()
                .position(|q| q.queue_flags.contains(vk::QueueFlags::GRAPHICS | vk::QueueFlags::COMPUTE))
                .or_else(|| qprops.iter().position(|q| q.queue_flags.contains(vk::QueueFlags::GRAPHICS)))
                .ok_or_else(|| anyhow::anyhow!("Vulkan GPU has no graphics queue family"))? as u32;

            let enabled_extensions = hal_adapter.required_device_extensions(desc.required_features);
            let mut enabled_phd_features = hal_adapter.physical_device_features(&enabled_extensions, desc.required_features);

            let mut legacy_ext_cstrings: Vec<CString> = Vec::new();
            let mut ext_ptrs: Vec<*const std::ffi::c_char> = enabled_extensions.iter().map(|s| s.as_ptr()).collect();
            if !self.use_enable2 {
                let needed = self
                    .instance
                    .vulkan_legacy_device_extensions(self.system)
                    .map_err(|e| anyhow::anyhow!("could not query OpenXR Vulkan device extensions: {e}"))?;
                for name in needed.split_whitespace() {
                    let cs = CString::new(name)?;
                    if !enabled_extensions.iter().any(|e| *e == cs.as_c_str())
                        && !legacy_ext_cstrings.iter().any(|e| e.as_c_str() == cs.as_c_str())
                    {
                        legacy_ext_cstrings.push(cs);
                    }
                }
                for cs in &legacy_ext_cstrings {
                    ext_ptrs.push(cs.as_ptr());
                }
            }

            let priorities = [1.0f32];
            let queue_infos = [vk::DeviceQueueCreateInfo::default()
                .queue_family_index(family_index)
                .queue_priorities(&priorities)];
            let pre_info = vk::DeviceCreateInfo::default()
                .queue_create_infos(&queue_infos)
                .enabled_extension_names(&ext_ptrs);
            let dev_create_info = enabled_phd_features.add_to_device_create(pre_info);

            let ash_device = if self.use_enable2 {
                let get_proc: openxr::sys::platform::VkGetInstanceProcAddr =
                    std::mem::transmute(self.vk_entry.static_fn().get_instance_proc_addr);
                let raw = self
                    .instance
                    .create_vulkan_device(
                        self.system,
                        get_proc,
                        self.vk_physical_device.as_raw() as *const c_void,
                        &dev_create_info as *const vk::DeviceCreateInfo as *const c_void,
                    )
                    .map_err(|e| anyhow::anyhow!("xrCreateVulkanDeviceKHR failed: {e}"))?
                    .map_err(|vk_err| anyhow::anyhow!("OpenXR Vulkan device creation failed (VkResult {vk_err})"))?;
                let handle = vk::Device::from_raw(raw as u64);
                ash::Device::load(self.vk_instance.fp_v1_0(), handle)
            } else {
                self.vk_instance
                    .create_device(self.vk_physical_device, &dev_create_info, None)
                    .map_err(|e| anyhow::anyhow!("vkCreateDevice for OpenXR failed: {e}"))?
            };

            let open = hal_adapter
                .device_from_raw(
                    ash_device,
                    None,
                    &enabled_extensions,
                    desc.required_features,
                    &desc.required_limits,
                    &desc.memory_hints,
                    family_index,
                    0,
                )
                .map_err(|e| anyhow::anyhow!("wgpu-hal Vulkan device wrap failed: {e}"))?;
            (open, family_index)
        };

        let (device, queue) = unsafe { adapter.create_device_from_hal(open_device, desc) }
            .map_err(|e| anyhow::anyhow!("wgpu create_device_from_hal failed: {e}"))?;
        Ok((device, queue, family_index))
    }

    /// Creates the OpenXR Vulkan session and per-eye swapchains on `device`.
    pub fn finish(self, device: &wgpu::Device, family_index: u32) -> anyhow::Result<OpenXrRuntime> {
        use ash::vk::{self, Handle as _};
        use std::ffi::c_void;

        let hal_dev = unsafe { device.as_hal::<wgpu::hal::api::Vulkan>() }
            .ok_or_else(|| anyhow::anyhow!("device is not a Vulkan device"))?;
        let raw_dev_handle = hal_dev.raw_device().handle().as_raw() as *const c_void;

        let (session, frame_wait, frame_stream) = unsafe {
            self.instance.create_session::<openxr::Vulkan>(
                self.system,
                &openxr::vulkan::SessionCreateInfo {
                    instance: self.vk_instance.handle().as_raw() as *const c_void,
                    physical_device: self.vk_physical_device.as_raw() as *const c_void,
                    device: raw_dev_handle,
                    queue_family_index: family_index,
                    queue_index: 0,
                },
            )
        }
        .map_err(|e| anyhow::anyhow!("OpenXR could not create a Vulkan session: {e}"))?;

        let configs = self
            .instance
            .enumerate_view_configuration_views(self.system, openxr::ViewConfigurationType::PRIMARY_STEREO)
            .map_err(|e| anyhow::anyhow!("could not read headset view sizes: {e}"))?;
        if configs.len() != 2 {
            anyhow::bail!("OpenXR runtime reported {} views; FableFlight needs 2", configs.len());
        }
        let eye_extents = [
            [configs[0].recommended_image_rect_width.max(1), configs[0].recommended_image_rect_height.max(1)],
            [configs[1].recommended_image_rect_width.max(1), configs[1].recommended_image_rect_height.max(1)],
        ];
        let extent = [
            eye_extents[0][0].max(eye_extents[1][0]),
            eye_extents[0][1].max(eye_extents[1][1]),
        ];
        let blend = self
            .instance
            .enumerate_environment_blend_modes(self.system, openxr::ViewConfigurationType::PRIMARY_STEREO)
            .map_err(|e| anyhow::anyhow!("could not query headset blend modes: {e}"))?
            .into_iter()
            .next()
            .unwrap_or(openxr::EnvironmentBlendMode::OPAQUE);
        let space = session
            .create_reference_space(openxr::ReferenceSpaceType::LOCAL, openxr::Posef::IDENTITY)
            .map_err(|e| anyhow::anyhow!("could not create headset reference space: {e}"))?;

        let runtime_formats = session
            .enumerate_swapchain_formats()
            .map_err(|e| anyhow::anyhow!("could not query headset swapchain formats: {e}"))?;
        // Prefer sRGB formats: OpenXR compositors treat sRGB swapchains as
        // display-encoded sRGB and UNORM swapchains as linear (which washes out
        // gamma-encoded colours if written directly).
        let candidates: [(vk::Format, wgpu::TextureFormat); 4] = [
            (vk::Format::R8G8B8A8_SRGB, wgpu::TextureFormat::Rgba8UnormSrgb),
            (vk::Format::B8G8R8A8_SRGB, wgpu::TextureFormat::Bgra8UnormSrgb),
            (vk::Format::R8G8B8A8_UNORM, wgpu::TextureFormat::Rgba8Unorm),
            (vk::Format::B8G8R8A8_UNORM, wgpu::TextureFormat::Bgra8Unorm),
        ];
        let (vk_fmt, texture_format) = candidates
            .into_iter()
            .find(|(vkf, _)| runtime_formats.contains(&(vkf.as_raw() as u32)))
            .ok_or_else(|| anyhow::anyhow!("the OpenXR runtime exposed no supported 8-bit RGBA/BGRA swapchain format (available: {runtime_formats:?})"))?;

        let make_eye_swapchain = |eye: usize| -> anyhow::Result<(openxr::Swapchain<openxr::Vulkan>, Vec<wgpu::Texture>, Vec<wgpu::TextureView>)> {
            let [w, h] = eye_extents[eye];
            let swapchain = session
                .create_swapchain(&openxr::SwapchainCreateInfo {
                    create_flags: openxr::SwapchainCreateFlags::EMPTY,
                    usage_flags: openxr::SwapchainUsageFlags::COLOR_ATTACHMENT,
                    format: vk_fmt.as_raw() as u32,
                    sample_count: 1,
                    width: w,
                    height: h,
                    face_count: 1,
                    array_size: 1,
                    mip_count: 1,
                })
                .map_err(|e| anyhow::anyhow!("could not create eye {eye} OpenXR swapchain: {e}"))?;
            let images = swapchain
                .enumerate_images()
                .map_err(|e| anyhow::anyhow!("could not enumerate eye {eye} swapchain images: {e}"))?;
            let mut textures = Vec::with_capacity(images.len());
            let mut views = Vec::with_capacity(images.len());
            let size = wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 };
            let label = if eye == 0 { "OpenXR left eye" } else { "OpenXR right eye" };
            for raw in images {
                let hal_desc = wgpu::hal::TextureDescriptor {
                    label: Some(label),
                    size,
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: texture_format,
                    usage: wgpu::TextureUses::COLOR_TARGET,
                    memory_flags: wgpu::hal::MemoryFlags::empty(),
                    view_formats: Vec::new(),
                };
                // OpenXR owns the VkImage and its backing memory; pass a no-op
                // drop callback + TextureMemory::External so wgpu never calls
                // vkDestroyImage on it. OpenXR hands acquired images in
                // VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL (COLOR_TARGET).
                let hal_tex = unsafe {
                    hal_dev.texture_from_raw(
                        vk::Image::from_raw(raw),
                        &hal_desc,
                        Some(Box::new(|| {})),
                        wgpu::hal::vulkan::TextureMemory::External,
                    )
                };
                let desc = wgpu::TextureDescriptor {
                    label: Some(label),
                    size,
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: texture_format,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                    view_formats: &[],
                };
                let texture = unsafe {
                    device.create_texture_from_hal::<wgpu::hal::api::Vulkan>(
                        hal_tex,
                        &desc,
                        wgpu::TextureUses::COLOR_TARGET,
                    )
                };
                let tv = texture.create_view(&wgpu::TextureViewDescriptor {
                    label: Some(label),
                    ..Default::default()
                });
                textures.push(texture);
                views.push(tv);
            }
            Ok((swapchain, textures, views))
        };

        let (sc0, tex0, view0) = make_eye_swapchain(0)?;
        let (sc1, tex1, view1) = make_eye_swapchain(1)?;
        let depth = make_depth_chains(&self.instance, &session, device, &runtime_formats, eye_extents);
        let rates = refresh_rates(&self.instance, &session);
        let runtime_name = self
            .instance
            .properties()
            .map(|p| p.runtime_name)
            .unwrap_or_else(|_| "OpenXR runtime".into());
        log::info!(
            "OpenXR Vulkan ready: {runtime_name}, {}×{} per eye ({texture_format:?})",
            extent[0],
            extent[1],
        );

        let input = match XrInput::new(&self.instance, &session) {
            Ok(i) => {
                log::info!("OpenXR hand controllers & haptics attached");
                Some(i)
            }
            Err(e) => {
                log::warn!("OpenXR controller actions unavailable (head-tracking only): {e}");
                None
            }
        };

        Ok(OpenXrRuntime {
            depth,
            ui: None,
            views: [view0, view1],
            _textures: [tex0, tex1],
            swapchains: [sc0, sc1],
            input,
            space,
            frame_stream,
            frame_wait,
            session,
            _system: self.system,
            instance: self.instance,
            _entry: self.entry,
            extent,
            eye_extents,
            format: texture_format,
            blend,
            runtime_name,
            session_state: openxr::SessionState::UNKNOWN,
            running: false,
            exiting: false,
            active_frame: None,
            tracking_origin: None,
            last_head_pose: None,
            last_hands: [XrHandState::default(); 2],
            color_raw: vk_fmt.as_raw() as u32,
            pending: None,
            prev_display: None,
            want_depth: true,
            want_hz: 0.0,
            applied_hz: None,
            haptic_gain: 1.0,
            refresh_rates: rates,
            period: None,
        })
    }
}

#[cfg(windows)]
impl OpenXrRuntime {
    pub fn new(
        adapter: &wgpu::Adapter,
        device: &wgpu::Device,
        surface_format: wgpu::TextureFormat,
    ) -> anyhow::Result<Self> {
        use windows::core::Interface;

        let entry = unsafe { openxr::Entry::load(&()) }
            .map_err(|e| anyhow::anyhow!("OpenXR loader unavailable: {e}"))?;
        let available = entry
            .enumerate_extensions()
            .map_err(|e| anyhow::anyhow!("could not query OpenXR extensions: {e}"))?;
        if !available.khr_d3d12_enable {
            anyhow::bail!("the active OpenXR runtime does not support D3D12");
        }
        let mut enabled = openxr::ExtensionSet::default();
        enabled.khr_d3d12_enable = true;
        enable_optional_extensions(&available, &mut enabled);
        let instance = entry
            .create_instance(
                &openxr::ApplicationInfo {
                    application_name: "FableFlight",
                    application_version: 1,
                    engine_name: "FableFlight",
                    engine_version: 1,
                    api_version: openxr::Version::new(1, 0, 0),
                },
                &enabled,
                &[],
                &(),
            )
            .map_err(|e| anyhow::anyhow!("OpenXR could not start: {e}"))?;
        let system = instance
            .system(openxr::FormFactor::HEAD_MOUNTED_DISPLAY)
            .map_err(|e| anyhow::anyhow!("no OpenXR headset is available: {e}"))?;
        let requirements = instance
            .graphics_requirements::<openxr::D3D12>(system)
            .map_err(|e| anyhow::anyhow!("OpenXR D3D12 requirements failed: {e}"))?;

        let hal_adapter = unsafe { adapter.as_hal::<wgpu::hal::api::Dx12>() }
            .ok_or_else(|| anyhow::anyhow!("the game did not select a Direct3D 12 adapter"))?;
        let adapter_desc = unsafe { hal_adapter.raw_adapter().GetDesc2() }
            .map_err(|e| anyhow::anyhow!("could not read the graphics adapter id: {e}"))?;
        if adapter_desc.AdapterLuid.LowPart != requirements.adapter_luid.LowPart
            || adapter_desc.AdapterLuid.HighPart != requirements.adapter_luid.HighPart
        {
            anyhow::bail!("OpenXR requires a different graphics adapter; set Windows graphics preferences so FableFlight and the headset runtime use the same GPU");
        }

        let hal = unsafe { device.as_hal::<wgpu::hal::api::Dx12>() }
            .ok_or_else(|| anyhow::anyhow!("the game did not start on Direct3D 12"))?;
        let info = adapter.get_info();
        if info.backend != wgpu::Backend::Dx12 {
            anyhow::bail!("OpenXR D3D12 needs the game to use the Direct3D 12 backend");
        }
        let raw_device = hal.raw_device().as_raw() as *mut _;
        let raw_queue = hal.raw_queue().as_raw() as *mut _;
        let (session, frame_wait, frame_stream) = unsafe {
            instance.create_session::<openxr::D3D12>(
                system,
                &openxr::d3d::SessionCreateInfoD3D12 { device: raw_device, queue: raw_queue },
            )
        }
        .map_err(|e| anyhow::anyhow!("OpenXR could not create a D3D12 session: {e}"))?;

        let configs = instance
            .enumerate_view_configuration_views(system, openxr::ViewConfigurationType::PRIMARY_STEREO)
            .map_err(|e| anyhow::anyhow!("could not read headset view sizes: {e}"))?;
        if configs.len() != 2 {
            anyhow::bail!("this OpenXR runtime reported {} views; FableFlight needs two", configs.len());
        }
        let eye_extents = [
            [configs[0].recommended_image_rect_width.max(1), configs[0].recommended_image_rect_height.max(1)],
            [configs[1].recommended_image_rect_width.max(1), configs[1].recommended_image_rect_height.max(1)],
        ];
        let extent = [
            eye_extents[0][0].max(eye_extents[1][0]),
            eye_extents[0][1].max(eye_extents[1][1]),
        ];
        let blend = instance
            .enumerate_environment_blend_modes(system, openxr::ViewConfigurationType::PRIMARY_STEREO)
            .map_err(|e| anyhow::anyhow!("could not query headset blend modes: {e}"))?
            .into_iter()
            .next()
            .unwrap_or(openxr::EnvironmentBlendMode::OPAQUE);
        let space = session
            .create_reference_space(openxr::ReferenceSpaceType::LOCAL, openxr::Posef::IDENTITY)
            .map_err(|e| anyhow::anyhow!("could not create headset reference space: {e}"))?;

        let runtime_formats = session
            .enumerate_swapchain_formats()
            .map_err(|e| anyhow::anyhow!("could not query headset image formats: {e}"))?;
        let _ = surface_format;
        // Prefer sRGB formats (29 = R8G8B8A8_UNORM_SRGB, 91 = B8G8R8A8_UNORM_SRGB), then UNORM.
        let candidates: [(u32, wgpu::TextureFormat); 4] = [
            (29, wgpu::TextureFormat::Rgba8UnormSrgb),
            (91, wgpu::TextureFormat::Bgra8UnormSrgb),
            (28, wgpu::TextureFormat::Rgba8Unorm),
            (87, wgpu::TextureFormat::Bgra8Unorm),
        ];
        let (dxgi_fmt, texture_format) = candidates
            .into_iter()
            .find(|(f, _)| runtime_formats.contains(f))
            .ok_or_else(|| anyhow::anyhow!("the OpenXR runtime has no supported 8-bit RGBA/BGRA swapchain format"))?;

        let make_eye_swapchain = |eye: usize| -> anyhow::Result<(openxr::Swapchain<openxr::D3D12>, Vec<wgpu::Texture>, Vec<wgpu::TextureView>)> {
            let [w, h] = eye_extents[eye];
            let swapchain = session
                .create_swapchain(&openxr::SwapchainCreateInfo {
                    create_flags: openxr::SwapchainCreateFlags::EMPTY,
                    usage_flags: openxr::SwapchainUsageFlags::COLOR_ATTACHMENT,
                    format: dxgi_fmt,
                    sample_count: 1,
                    width: w,
                    height: h,
                    face_count: 1,
                    array_size: 1,
                    mip_count: 1,
                })
                .map_err(|e| anyhow::anyhow!("could not create eye {eye} headset swapchain: {e}"))?;
            let images = swapchain
                .enumerate_images()
                .map_err(|e| anyhow::anyhow!("could not get eye {eye} headset images: {e}"))?;
            let mut textures = Vec::with_capacity(images.len());
            let mut views = Vec::with_capacity(images.len());
            let size = wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 };
            let label = if eye == 0 { "OpenXR left eye" } else { "OpenXR right eye" };
            for raw in images {
                let borrowed = unsafe { windows::Win32::Graphics::Direct3D12::ID3D12Resource::from_raw_borrowed(&raw) }
                    .ok_or_else(|| anyhow::anyhow!("OpenXR returned a null swapchain image"))?;
                let resource = borrowed.clone();
                let hal_texture = unsafe {
                    wgpu::hal::dx12::Device::texture_from_raw(
                        resource,
                        texture_format,
                        wgpu::TextureDimension::D2,
                        size,
                        1,
                        1,
                    )
                };
                let desc = wgpu::TextureDescriptor {
                    label: Some(label),
                    size,
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: texture_format,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                    view_formats: &[],
                };
                let texture = unsafe {
                    device.create_texture_from_hal::<wgpu::hal::api::Dx12>(
                        hal_texture,
                        &desc,
                        wgpu::TextureUses::COLOR_TARGET,
                    )
                };
                let tv = texture.create_view(&wgpu::TextureViewDescriptor {
                    label: Some(label),
                    ..Default::default()
                });
                textures.push(texture);
                views.push(tv);
            }
            Ok((swapchain, textures, views))
        };

        let (sc0, tex0, view0) = make_eye_swapchain(0)?;
        let (sc1, tex1, view1) = make_eye_swapchain(1)?;
        let depth = make_depth_chains(&instance, &session, device, &runtime_formats, eye_extents);
        let rates = refresh_rates(&instance, &session);
        let runtime_name = instance
            .properties()
            .map(|p| p.runtime_name)
            .unwrap_or_else(|_| "OpenXR runtime".into());
        log::info!(
            "OpenXR D3D12 ready: {runtime_name}, {}×{} per eye ({texture_format:?})",
            extent[0],
            extent[1],
        );

        let input = match XrInput::new(&instance, &session) {
            Ok(i) => {
                log::info!("OpenXR hand controllers & haptics attached");
                Some(i)
            }
            Err(e) => {
                log::warn!("OpenXR controller actions unavailable (head-tracking only): {e}");
                None
            }
        };

        Ok(Self {
            depth,
            ui: None,
            views: [view0, view1],
            _textures: [tex0, tex1],
            swapchains: [sc0, sc1],
            input,
            space,
            frame_stream,
            frame_wait,
            session,
            _system: system,
            instance,
            _entry: entry,
            extent,
            eye_extents,
            format: texture_format,
            blend,
            runtime_name,
            session_state: openxr::SessionState::UNKNOWN,
            running: false,
            exiting: false,
            active_frame: None,
            tracking_origin: None,
            last_head_pose: None,
            last_hands: [XrHandState::default(); 2],
            color_raw: dxgi_fmt,
            pending: None,
            prev_display: None,
            want_depth: true,
            want_hz: 0.0,
            applied_hz: None,
            haptic_gain: 1.0,
            refresh_rates: rates,
            period: None,
        })
    }
}

#[cfg(any(windows, target_os = "linux"))]
impl OpenXrRuntime {
    pub fn extent(&self) -> [u32; 2] { self.extent }
    pub fn format(&self) -> wgpu::TextureFormat { self.format }
    pub fn head_pose(&self) -> Option<(Vec3, Quat)> { self.last_head_pose }
    pub fn hands(&self) -> [XrHandState; 2] { self.last_hands }
    pub fn is_running(&self) -> bool { self.running }
    pub fn is_exiting(&self) -> bool { self.exiting }

    pub fn recenter(&mut self) {
        self.tracking_origin = None;
    }

    pub fn apply_haptic(&self, hand: usize, amplitude: f32, frequency: f32, duration_ns: i64) {
        let Some(input) = &self.input else { return };
        if !self.running || self.session_state != openxr::SessionState::FOCUSED || hand >= 2 {
            return;
        }
        let amp = (amplitude * self.haptic_gain).clamp(0.0, 1.0);
        if amp <= 0.005 {
            return;
        }
        let event = openxr::HapticVibration::new()
            .amplitude(amp)
            .frequency(frequency.max(0.0))
            .duration(openxr::Duration::from_nanos(duration_ns.max(1_000_000)));
        let _ = input.haptic.apply_feedback(&self.session, input.hand_paths[hand], &event);
    }

    pub fn stop_haptic(&self, hand: usize) {
        let Some(input) = &self.input else { return };
        if !self.running || hand >= 2 {
            return;
        }
        let _ = input.haptic.stop_feedback(&self.session, input.hand_paths[hand]);
    }

    fn poll_hands(&mut self, display_time: openxr::Time) {
        let Some(input) = &self.input else {
            self.last_hands = [XrHandState::default(); 2];
            return;
        };
        if self.session_state != openxr::SessionState::FOCUSED {
            self.last_hands = [XrHandState::default(); 2];
            return;
        }
        if self.session.sync_actions(&[openxr::ActiveActionSet::new(&input.action_set)]).is_err() {
            return;
        }
        let (origin_q, origin_p) = self.tracking_origin.unwrap_or((Quat::IDENTITY, Vec3::ZERO));
        let inv_origin = origin_q.conjugate();

        for i in 0..2 {
            let sub = input.hand_paths[i];
            let mut hs = XrHandState::default();
            let pose_active = input.hand_pose.is_active(&self.session, sub).unwrap_or(false);
            if pose_active {
                if let Ok(loc) = input.hand_spaces[i].locate(&self.space, display_time) {
                    let valid = loc.location_flags.contains(
                        openxr::SpaceLocationFlags::POSITION_VALID | openxr::SpaceLocationFlags::ORIENTATION_VALID,
                    );
                    if valid {
                        let raw_p = Vec3::new(loc.pose.position.x, loc.pose.position.y, loc.pose.position.z);
                        let raw_q = safe_quat(
                            Quat::from_xyzw(
                                loc.pose.orientation.x,
                                loc.pose.orientation.y,
                                loc.pose.orientation.z,
                                loc.pose.orientation.w,
                            ),
                            Quat::IDENTITY,
                        );
                        hs.tracked = true;
                        hs.pos = inv_origin * (raw_p - origin_p);
                        hs.rot = (inv_origin * raw_q).normalize();
                    }
                }
            }
            let aim_active = input.aim_pose.is_active(&self.session, sub).unwrap_or(false);
            if aim_active {
                if let Ok(loc) = input.aim_spaces[i].locate(&self.space, display_time) {
                    let valid = loc.location_flags.contains(
                        openxr::SpaceLocationFlags::POSITION_VALID | openxr::SpaceLocationFlags::ORIENTATION_VALID,
                    );
                    if valid {
                        let raw_p = Vec3::new(loc.pose.position.x, loc.pose.position.y, loc.pose.position.z);
                        let raw_q = safe_quat(
                            Quat::from_xyzw(
                                loc.pose.orientation.x,
                                loc.pose.orientation.y,
                                loc.pose.orientation.z,
                                loc.pose.orientation.w,
                            ),
                            Quat::IDENTITY,
                        );
                        hs.aim_tracked = true;
                        hs.aim_pos = inv_origin * (raw_p - origin_p);
                        hs.aim_rot = (inv_origin * raw_q).normalize();
                    }
                }
            }
            if !hs.aim_tracked && hs.tracked {
                hs.aim_tracked = true;
                hs.aim_pos = hs.pos;
                hs.aim_rot = hs.rot;
            }
            if let Ok(st) = input.trigger.state(&self.session, sub) {
                if st.is_active { hs.trigger = st.current_state.clamp(0.0, 1.0); }
            }
            if let Ok(st) = input.squeeze.state(&self.session, sub) {
                if st.is_active { hs.squeeze = st.current_state.clamp(0.0, 1.0); }
            }
            if let Ok(st) = input.thumbstick.state(&self.session, sub) {
                if st.is_active { hs.thumbstick = [st.current_state.x.clamp(-1.0, 1.0), st.current_state.y.clamp(-1.0, 1.0)]; }
            }
            if let Ok(st) = input.thumbstick_click.state(&self.session, sub) {
                if st.is_active { hs.thumbstick_click = st.current_state; }
            }
            if let Ok(st) = input.primary_btn.state(&self.session, sub) {
                if st.is_active { hs.primary_btn = st.current_state; }
            }
            if let Ok(st) = input.secondary_btn.state(&self.session, sub) {
                if st.is_active { hs.secondary_btn = st.current_state; }
            }
            if i == 0 {
                if let Ok(st) = input.menu_btn.state(&self.session, sub) {
                    if st.is_active { hs.menu_btn = st.current_state; }
                }
            }
            self.last_hands[i] = hs;
        }
    }

    pub fn status_text(&self) -> String {
        let state = match self.session_state {
            openxr::SessionState::FOCUSED => "active",
            openxr::SessionState::VISIBLE => "visible",
            openxr::SessionState::SYNCHRONIZED => "synchronized",
            openxr::SessionState::READY => "ready",
            openxr::SessionState::IDLE => "waiting for headset",
            openxr::SessionState::STOPPING => "stopping",
            openxr::SessionState::LOSS_PENDING | openxr::SessionState::EXITING => "disconnected",
            _ => "initializing",
        };
        format!(
            "{} · {}×{}/eye ({})",
            self.runtime_name, self.extent[0], self.extent[1], state
        )
    }

    fn poll_events(&mut self) -> anyhow::Result<()> {
        let mut event = openxr::EventDataBuffer::new();
        while let Some(ev) = self.instance.poll_event(&mut event)? {
            match ev {
                openxr::Event::SessionStateChanged(s) => {
                    self.session_state = s.state();
                    match s.state() {
                        openxr::SessionState::READY => {
                            self.session.begin(openxr::ViewConfigurationType::PRIMARY_STEREO)?;
                            self.running = true;
                            // (a new session takes the refresh rate asked for again)
                            self.applied_hz = None;
                        }
                        openxr::SessionState::STOPPING => {
                            // (a frame waited for is dropped with the session)
                            self.pending = None;
                            if self.running {
                                self.session.end()?;
                            }
                            self.running = false;
                        }
                        openxr::SessionState::EXITING | openxr::SessionState::LOSS_PENDING => {
                            self.pending = None;
                            self.running = false;
                            self.exiting = true;
                        }
                        _ => {}
                    }
                }
                openxr::Event::ReferenceSpaceChangePending(_) => {
                    self.tracking_origin = None;
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Asks for the refresh rate the player chose, once per session and choice.
    fn apply_refresh_rate(&mut self) {
        if self.refresh_rates.is_empty() || !self.running {
            return;
        }
        let want = if self.want_hz > 0.0 { nearest_rate(&self.refresh_rates, self.want_hz).unwrap_or(0.0) } else { 0.0 };
        if self.applied_hz == Some(want) {
            return;
        }
        // (0 asks for the runtime's own choice again)
        match self.session.request_display_refresh_rate(want) {
            Ok(()) => log::info!("OpenXR: refresh rate {}", if want > 0.0 { format!("{want:.0} Hz") } else { "left to the runtime".into() }),
            Err(e) => log::warn!("OpenXR: could not set the refresh rate to {want:.0} Hz: {e}"),
        }
        self.applied_hz = Some(want);
    }

    /// Waits for the headset's next frame and reads the head and hands at the
    /// time it will be shown. Called at the start of the game's frame, so the
    /// simulation is stepped to that time and the camera follows that head
    /// pose. Returns the seconds between this frame's display time and the
    /// last one's (the step that keeps motion smooth in the headset), or
    /// `None` when the session is not running.
    pub fn wait(&mut self) -> anyhow::Result<Option<f64>> {
        self.poll_events()?;
        if !self.running {
            return Ok(None);
        }
        if let Some(old) = self.pending.take() {
            // A frame waited for and never drawn: close it, or this wait would block for good.
            self.frame_stream.begin()?;
            self.frame_stream.end(old.predicted_display_time, self.blend, &[])?;
        }
        self.apply_refresh_rate();
        let state = self.frame_wait.wait()?;
        let t = state.predicted_display_time;
        let period = state.predicted_display_period.as_nanos() as f64 * 1e-9;
        self.period = (period > 0.0).then_some(period);
        let dt = self
            .prev_display
            .map(|p| (t.as_nanos() - p.as_nanos()) as f64 * 1e-9)
            .filter(|d| *d > 0.0)
            .unwrap_or(period);
        self.prev_display = Some(t);
        self.pending = Some(state);
        if state.should_render {
            self.locate(t)?;
        }
        self.poll_hands(t);
        Ok(Some(dt))
    }

    /// The eyes at display time `t`: the raw views (for `xrEndFrame`) and the
    /// recentered ones, with the head pose updated; `None` without tracking.
    fn locate(&mut self, t: openxr::Time) -> anyhow::Result<Option<(Vec<openxr::View>, Vec<openxr::View>)>> {
        let (flags, raw_views) = self.session.locate_views(openxr::ViewConfigurationType::PRIMARY_STEREO, t, &self.space)?;
        let pose_valid = flags.contains(openxr::ViewStateFlags::ORIENTATION_VALID)
            && flags.contains(openxr::ViewStateFlags::POSITION_VALID)
            && raw_views.len() == 2;
        if !pose_valid {
            return Ok(None);
        }
        let mut tracked_views = raw_views.clone();
        let quat = |o: openxr::Quaternionf| safe_quat(Quat::from_xyzw(o.x, o.y, o.z, o.w), Quat::IDENTITY);
        let vec = |p: openxr::Vector3f| Vec3::new(p.x, p.y, p.z);
        let mid = (vec(raw_views[0].pose.position) + vec(raw_views[1].pose.position)) * 0.5;
        let q_left = quat(raw_views[0].pose.orientation);
        let (origin_q, origin_p) = *self.tracking_origin.get_or_insert_with(|| (yaw_only(q_left), mid));
        let inv_origin = origin_q.conjugate();
        for view in tracked_views.iter_mut() {
            let rel_q = (inv_origin * quat(view.pose.orientation)).normalize();
            let rel_p = inv_origin * (vec(view.pose.position) - origin_p);
            view.pose.orientation = openxr::Quaternionf { x: rel_q.x, y: rel_q.y, z: rel_q.z, w: rel_q.w };
            view.pose.position = openxr::Vector3f { x: rel_p.x, y: rel_p.y, z: rel_p.z };
        }
        let (p0, p1) = (vec(tracked_views[0].pose.position), vec(tracked_views[1].pose.position));
        let (q0, q1) = (quat(tracked_views[0].pose.orientation), quat(tracked_views[1].pose.orientation));
        let head_q = if q0.dot(q1) < 0.0 { q0.slerp(-q1, 0.5) } else { q0.slerp(q1, 0.5) }.normalize();
        self.last_head_pose = Some(((p0 + p1) * 0.5, head_q));
        Ok(Some((raw_views, tracked_views)))
    }

    /// Begins drawing the frame waited for (waiting first if the game's frame
    /// did not), with the eyes located again as late as possible.
    pub fn poll_begin(&mut self) -> anyhow::Result<Option<XrFrame>> {
        if self.pending.is_none() && self.wait()?.is_none() {
            return Ok(None);
        }
        let Some(state) = self.pending.take() else { return Ok(None) };
        let t = state.predicted_display_time;
        self.frame_stream.begin()?;
        // Registered right after begin so finish() always balances it with end, even on error.
        self.active_frame = Some(ActiveXrFrame {
            display_time: t,
            views: Vec::new(),
            images: [None, None],
            should_render: false,
            near: 0.1,
            depth_written: [false; 2],
            ui_quad: None,
        });
        let skip = XrFrame { display_time: t, views: Vec::new(), should_render: false };
        if !state.should_render {
            return Ok(Some(skip));
        }
        let Some((raw_views, tracked_views)) = self.locate(t)? else {
            return Ok(Some(skip));
        };
        for eye in 0..2 {
            let idx = self.swapchains[eye].acquire_image()? as usize;
            if let Some(af) = self.active_frame.as_mut() {
                af.images[eye] = Some(idx);
            }
            self.swapchains[eye].wait_image(openxr::Duration::INFINITE)?;
        }
        if self.want_depth {
            let mut failed = None;
            if let Some(depth) = self.depth.as_mut() {
                for chain in depth.iter_mut() {
                    if let Err(e) = chain.acquire() {
                        failed = Some(e);
                    }
                }
            }
            if let Some(e) = failed {
                log::warn!("OpenXR: depth layer turned off: {e}");
                if let Some(depth) = self.depth.as_mut() {
                    for chain in depth.iter_mut() {
                        let _ = chain.release();
                    }
                }
                self.depth = None;
            }
        }
        if let Some(af) = self.active_frame.as_mut() {
            af.views = raw_views;
            af.should_render = true;
        }
        Ok(Some(XrFrame { display_time: t, views: tracked_views, should_render: true }))
    }

    pub fn target(&self, eye: usize) -> Option<&wgpu::TextureView> {
        let idx = self.active_frame.as_ref()?.images.get(eye).copied().flatten()?;
        self.views.get(eye)?.get(idx)
    }

    /// The depth image this frame's eye `eye` writes to, when the depth layer is on.
    pub fn depth_target(&self, eye: usize) -> Option<&wgpu::TextureView> {
        self.active_frame.as_ref().filter(|f| f.should_render)?;
        self.depth.as_ref()?.get(eye)?.view()
    }

    /// Records that `eye`'s depth was written, drawn with near plane `near`.
    pub fn depth_written(&mut self, eye: usize, near: f32) {
        if let Some(af) = self.active_frame.as_mut() {
            af.near = near;
            if let Some(w) = af.depth_written.get_mut(eye) {
                *w = true;
            }
        }
    }

    /// The menu layer's image for this frame, `size` pixels (made again when
    /// the size changes); `None` when it cannot be had, and the menu is then
    /// drawn into the eyes as before.
    pub fn ui_target(&mut self, device: &wgpu::Device, size: [u32; 2]) -> Option<wgpu::TextureView> {
        if !self.active_frame.as_ref().is_some_and(|f| f.should_render) {
            return None;
        }
        if let Some(ui) = &self.ui {
            if ui.image.is_some() {
                return ui.view().cloned();
            }
            if ui.size != size {
                self.ui = None;
            }
        }
        if self.ui.is_none() {
            match make_chain(&self.session, device, self.color_raw, self.format, size, "OpenXR menu layer") {
                Ok(c) => self.ui = Some(c),
                Err(e) => {
                    log::warn!("OpenXR: menus stay in the eyes' images: {e}");
                    return None;
                }
            }
        }
        let ui = self.ui.as_mut()?;
        if let Err(e) = ui.acquire() {
            log::warn!("OpenXR: menu layer image unavailable: {e}");
            let _ = ui.release();
            return None;
        }
        ui.view().cloned()
    }

    /// Places this frame's menu layer: a panel centred at `center` with
    /// orientation `rot` (facing +Z) in the recentered frame, `w` x `h` metres.
    pub fn set_ui_quad(&mut self, center: Vec3, rot: Quat, w: f32, h: f32) {
        let origin = self.tracking_origin.unwrap_or((Quat::IDENTITY, Vec3::ZERO));
        let (p, q) = to_tracking_space(origin, center, rot);
        if let Some(af) = self.active_frame.as_mut() {
            af.ui_quad = Some((
                openxr::Posef {
                    orientation: openxr::Quaternionf { x: q.x, y: q.y, z: q.z, w: q.w },
                    position: openxr::Vector3f { x: p.x, y: p.y, z: p.z },
                },
                openxr::Extent2Df { width: w.max(0.01), height: h.max(0.01) },
            ));
        }
    }

    pub fn finish(&mut self) -> anyhow::Result<()> {
        let Some(frame) = self.active_frame.take() else { return Ok(()); };
        let mut first_err: Option<anyhow::Error> = None;
        for eye in 0..2 {
            if frame.images[eye].is_some() {
                if let Err(e) = self.swapchains[eye].release_image() {
                    first_err.get_or_insert(e.into());
                }
            }
        }
        if let Some(depth) = self.depth.as_mut() {
            for chain in depth.iter_mut() {
                if let Err(e) = chain.release() {
                    first_err.get_or_insert(e.into());
                }
            }
        }
        let ui_drawn = self.ui.as_ref().is_some_and(|u| u.image.is_some());
        if let Some(ui) = self.ui.as_mut() {
            if let Err(e) = ui.release() {
                first_err.get_or_insert(e.into());
            }
        }
        if frame.should_render && frame.images[0].is_some() && frame.images[1].is_some() && frame.views.len() == 2 {
            // Reversed, infinite-far depth: 0 is infinitely far, 1 is the near plane.
            let depth_on = self.want_depth && frame.depth_written == [true, true] && self.depth.is_some();
            let depth_infos: Vec<openxr::sys::CompositionLayerDepthInfoKHR> = match (&self.depth, depth_on) {
                (Some(depth), true) => depth
                    .iter()
                    .map(|chain| openxr::sys::CompositionLayerDepthInfoKHR {
                        ty: openxr::sys::CompositionLayerDepthInfoKHR::TYPE,
                        next: std::ptr::null(),
                        sub_image: *chain.sub_image().as_raw(),
                        min_depth: 0.0,
                        max_depth: 1.0,
                        near_z: f32::INFINITY,
                        far_z: frame.near.max(0.001),
                    })
                    .collect(),
                _ => Vec::new(),
            };
            let projection_views = [0, 1].map(|eye| {
                let rect = openxr::Rect2Di {
                    offset: openxr::Offset2Di { x: 0, y: 0 },
                    extent: openxr::Extent2Di {
                        width: self.eye_extents[eye][0] as i32,
                        height: self.eye_extents[eye][1] as i32,
                    },
                };
                let view = openxr::CompositionLayerProjectionView::new()
                    .pose(frame.views[eye].pose)
                    .fov(frame.views[eye].fov)
                    .sub_image(
                        openxr::SwapchainSubImage::new()
                            .swapchain(&self.swapchains[eye])
                            .image_array_index(0)
                            .image_rect(rect),
                    );
                match depth_infos.get(eye) {
                    Some(info) => {
                        let mut raw = view.into_raw();
                        raw.next = info as *const openxr::sys::CompositionLayerDepthInfoKHR as *const std::ffi::c_void;
                        // SAFETY: `depth_infos` outlives the `end` call below.
                        unsafe { openxr::CompositionLayerProjectionView::from_raw(raw) }
                    }
                    None => view,
                }
            });
            let quad_info = frame.ui_quad.filter(|_| ui_drawn).zip(self.ui.as_ref());
            // A menu on its own layer goes under the scene, which leaves a hole
            // (alpha 0) where the menu shows, so the laser drawn in the scene
            // stays in front of it.
            let projection = openxr::CompositionLayerProjection::new()
                .space(&self.space)
                .layer_flags(if quad_info.is_some() { openxr::CompositionLayerFlags::BLEND_TEXTURE_SOURCE_ALPHA } else { openxr::CompositionLayerFlags::EMPTY })
                .views(&projection_views);
            match quad_info {
                Some(((pose, size), ui)) => {
                    let quad = openxr::CompositionLayerQuad::new()
                        .space(&self.space)
                        .layer_flags(openxr::CompositionLayerFlags::BLEND_TEXTURE_SOURCE_ALPHA)
                        .eye_visibility(openxr::EyeVisibility::BOTH)
                        .sub_image(ui.sub_image())
                        .pose(pose)
                        .size(size);
                    self.frame_stream.end(frame.display_time, self.blend, &[&quad, &projection])?;
                }
                None => self.frame_stream.end(frame.display_time, self.blend, &[&projection])?,
            }
        } else {
            self.frame_stream.end(frame.display_time, self.blend, &[])?;
        }
        if let Some(e) = first_err {
            return Err(e);
        }
        Ok(())
    }

    /// The player's choices: depth layer on, refresh rate in Hz (0: the runtime's), vibration 0..1.
    pub fn set_prefs(&mut self, depth: bool, hz: f32, haptics: f32) {
        self.want_depth = depth;
        self.want_hz = hz;
        self.haptic_gain = haptics.clamp(0.0, 1.0);
    }

    /// The headset's frame time in seconds, once a frame has been waited for.
    pub fn period(&self) -> Option<f64> {
        self.period.filter(|_| self.running)
    }

    /// The refresh rates the headset can be set to (empty when the runtime cannot change it).
    pub fn refresh_rates(&self) -> &[f32] {
        &self.refresh_rates
    }

    /// Whether the depth layer can be used with this runtime.
    pub fn has_depth_layer(&self) -> bool {
        self.depth.is_some()
    }

    /// The session has input focus: the headset is worn and no system menu is over the game.
    pub fn focused(&self) -> bool {
        self.running && self.session_state == openxr::SessionState::FOCUSED
    }
}

/// Standard Quest 2 physical hardware specifications.
pub const QUEST_2_IPD_PRESET_1: f32 = 0.058; // 58 mm (Setting 1 - Narrow)
pub const QUEST_2_IPD_PRESET_2: f32 = 0.063; // 63 mm (Setting 2 - Standard / Default)
pub const QUEST_2_IPD_PRESET_3: f32 = 0.068; // 68 mm (Setting 3 - Wide)
pub const QUEST_2_DEFAULT_FOV_V: f32 = 98.0; // degrees vertical FOV
pub const QUEST_2_DEFAULT_FOV_H: f32 = 104.0; // degrees horizontal FOV

/// Eye identifier for stereoscopic rendering.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Eye {
    Left,
    Right,
}

/// Head tracking pose in local headset space.
#[derive(Copy, Clone, Debug)]
pub struct HeadPose {
    pub position: DVec3,
    pub orientation: DQuat,
    pub yaw: f64,
    pub pitch: f64,
    pub roll: f64,
}

impl Default for HeadPose {
    fn default() -> Self {
        Self {
            position: DVec3::ZERO,
            orientation: DQuat::IDENTITY,
            yaw: 0.0,
            pitch: 0.0,
            roll: 0.0,
        }
    }
}

/// Clamps the persistent VR cockpit seat offset (body frame, metres: +X right,
/// +Y up, -Z forward) to a comfortable range inside the cabin.
pub fn clamp_seat_offset(v: Vec3) -> Vec3 {
    Vec3::new(
        if v.x.is_finite() { v.x.clamp(-0.25, 0.25) } else { 0.0 },
        if v.y.is_finite() { v.y.clamp(-0.25, 0.25) } else { 0.0 },
        if v.z.is_finite() { v.z.clamp(-0.35, 0.35) } else { 0.0 },
    )
}

/// State for VR settings and desktop preview fallback when no OpenXR headset is active.
#[derive(Clone, Debug)]
pub struct VrSystem {
    pub enabled: bool,
    /// Interpupillary distance in metres (typically 0.058 - 0.068 m).
    pub ipd: f32,
    /// Persistent cockpit seat position offset in aircraft body frame (metres: +X right, +Y up, -Z forward).
    pub seat_offset: Vec3,
    /// Settings › VR.
    pub prefs: VrPrefs,
    /// The view's orientation last frame and the comfort vignette's strength now.
    pub prev_view_rot: Option<Quat>,
    pub vignette: f32,
    /// The headset had input focus last frame (for pausing when it is taken off).
    pub was_focused: bool,
    /// Vertical field of view in degrees.
    pub fov_v: f32,
    /// Horizontal field of view in degrees.
    pub fov_h: f32,
    /// Whether a likely OpenXR runtime manifest was found on this machine.
    pub runtime_detected: bool,
    /// Runtime name / description.
    pub runtime_name: String,
    /// Current head tracking pose.
    pub pose: HeadPose,
    /// Recentering offset.
    pub center_yaw: f64,
    pub center_pos: DVec3,
}

impl Default for VrSystem {
    fn default() -> Self {
        Self::new(false)
    }
}

impl VrSystem {
    /// Creates VR state and checks for a configured OpenXR runtime manifest.
    pub fn new(enabled: bool) -> Self {
        let (detected, name) = detect_openxr_runtime();
        Self {
            enabled,
            ipd: QUEST_2_IPD_PRESET_2,
            seat_offset: Vec3::ZERO,
            prefs: VrPrefs::default(),
            prev_view_rot: None,
            vignette: 0.0,
            was_focused: false,
            fov_v: QUEST_2_DEFAULT_FOV_V,
            fov_h: QUEST_2_DEFAULT_FOV_H,
            runtime_detected: detected,
            runtime_name: name,
            pose: HeadPose::default(),
            center_yaw: 0.0,
            center_pos: DVec3::ZERO,
        }
    }

    /// Shifts the persistent VR cockpit seat position by `delta` (body frame, metres).
    pub fn nudge_seat(&mut self, delta: Vec3) {
        self.seat_offset = clamp_seat_offset(self.seat_offset + delta);
    }

    /// The comfort vignette for a view (not counting the head) at orientation
    /// `rot` after `dt` seconds: it closes in quickly as the view turns and
    /// opens gently once it stops. `dt` 0 lets it fade.
    pub fn vignette_step(&mut self, rot: Quat, dt: f64) -> f32 {
        let dt = dt as f32;
        let rate = match self.prev_view_rot {
            Some(p) if dt > 1e-4 => p.angle_between(rot) / dt,
            _ => 0.0,
        };
        self.prev_view_rot = (dt > 1e-4).then_some(rot);
        // (a jump, a respawn or a change of view, is not motion)
        let rate = if rate > 8.0 { 0.0 } else { rate };
        let want = vignette_amount(self.prefs.vignette_strength(), rate);
        let k = if want > self.vignette { 10.0 } else { 2.0 };
        self.vignette += (want - self.vignette) * (1.0 - (-k * dt.max(0.011)).exp());
        if self.prefs.vignette == 0 {
            self.vignette = 0.0;
        }
        self.vignette
    }

    /// Resets the persistent VR cockpit seat offset back to the aircraft's default eye point.
    pub fn reset_seat(&mut self) {
        self.seat_offset = Vec3::ZERO;
    }

    /// Recenter the headset view to the current physical forward orientation and position.
    pub fn recenter(&mut self) {
        self.center_yaw = self.pose.yaw;
        self.center_pos = self.pose.position;
    }

    /// Update tracking state from inputs or OpenXR poll.
    pub fn update(&mut self, mouse_look: (f64, f64), _dt: f64) {
        if !self.enabled {
            return;
        }
        self.pose.yaw = mouse_look.0 - self.center_yaw;
        self.pose.pitch = mouse_look.1;
        let q_yaw = DQuat::from_rotation_y(self.pose.yaw);
        let q_pitch = DQuat::from_rotation_x(self.pose.pitch);
        let q_roll = DQuat::from_rotation_z(self.pose.roll);
        self.pose.orientation = q_yaw * q_pitch * q_roll;
    }

    /// Calculate the eye position for stereoscopic rendering.
    pub fn eye_position(&self, head_pos: DVec3, head_right: DVec3, eye: Eye) -> DVec3 {
        let half_ipd = (self.ipd * 0.5) as f64;
        match eye {
            Eye::Left => head_pos - head_right * half_ipd,
            Eye::Right => head_pos + head_right * half_ipd,
        }
    }

    /// Computes the projection matrix for the given eye.
    pub fn eye_projection(&self, eye: Eye, aspect: f32, near: f32) -> Mat4 {
        let fov_rad = self.fov_v.to_radians();
        let f = 1.0 / (fov_rad * 0.5).tan();
        let _ = eye;
        Mat4::from_cols_array(&[
            f / aspect, 0.0, 0.0, 0.0,
            0.0, f, 0.0, 0.0,
            0.0, 0.0, 0.0, -1.0,
            0.0, 0.0, near, 0.0,
        ])
    }
}

/// Reads the runtime name or library path from an OpenXR runtime manifest JSON.
fn describe_runtime_manifest(path: &Path) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    let json: serde_json::Value = serde_json::from_str(&text).ok()?;
    if let Some(name) = json.get("runtime").and_then(|r| r.get("name")).and_then(|n| n.as_str()) {
        if !name.trim().is_empty() {
            return Some(name.trim().to_string());
        }
    }
    if let Some(lib) = json.get("runtime").and_then(|r| r.get("library_path")).and_then(|l| l.as_str()) {
        let low = lib.to_ascii_lowercase();
        if low.contains("wivrn") {
            return Some("WiVRn OpenXR".into());
        }
        if low.contains("monado") {
            return Some("Monado OpenXR".into());
        }
        if low.contains("steam") || low.contains("vrclient") {
            return Some("SteamVR OpenXR".into());
        }
        if low.contains("alvr") {
            return Some("ALVR OpenXR".into());
        }
        if !lib.trim().is_empty() {
            return Some(format!("OpenXR ({lib})"));
        }
    }
    Some(format!("OpenXR ({})", path.display()))
}

/// Looks for a configured OpenXR runtime manifest on Linux or Windows.
fn detect_openxr_runtime() -> (bool, String) {
    if let Ok(xr_path) = std::env::var("XR_RUNTIME_JSON") {
        let p = Path::new(&xr_path);
        if p.exists() {
            let desc = describe_runtime_manifest(p).unwrap_or_else(|| format!("Custom OpenXR Runtime: {xr_path}"));
            return (true, desc);
        }
    }

    #[cfg(target_os = "linux")]
    {
        let mut candidates = Vec::new();
        if let Some(cfg) = dirs::config_dir() {
            candidates.push(cfg.join("openxr/1/active_runtime.json"));
        }
        candidates.push(Path::new("/etc/xdg/openxr/1/active_runtime.json").to_path_buf());
        candidates.push(Path::new("/usr/share/openxr/1/active_runtime.json").to_path_buf());
        for p in candidates {
            if p.exists() {
                let desc = describe_runtime_manifest(&p).unwrap_or_else(|| format!("OpenXR ({})", p.display()));
                return (true, desc);
            }
        }
    }

    #[cfg(windows)]
    {
        let oculus_link_path = Path::new(r"C:\Program Files\Oculus\Support\oculus-runtime\oculus_openxr_64.json");
        if oculus_link_path.exists() {
            return (true, "Meta Quest Link (Oculus OpenXR)".to_string());
        }
        let steamvr_openxr = Path::new(r"C:\Program Files (x86)\Steam\steamapps\common\SteamVR\steamxr_win64.json");
        if steamvr_openxr.exists() {
            return (true, "SteamVR OpenXR (Quest / PC VR)".to_string());
        }
    }

    (false, "No OpenXR runtime detected".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vr_initialization() {
        let vr = VrSystem::new(true);
        assert!(vr.enabled);
        assert_eq!(vr.ipd, QUEST_2_IPD_PRESET_2);
        assert_eq!(vr.fov_v, QUEST_2_DEFAULT_FOV_V);
        assert!(!vr.runtime_name.is_empty());
    }

    #[test]
    fn test_vr_eye_separation() {
        let vr = VrSystem::new(true);
        let head = DVec3::new(10.0, 5.0, -2.0);
        let right = DVec3::X;
        let left_eye = vr.eye_position(head, right, Eye::Left);
        let right_eye = vr.eye_position(head, right, Eye::Right);

        let dist = (right_eye - left_eye).length();
        assert!((dist - vr.ipd as f64).abs() < 1e-6);
        assert_eq!(left_eye.x, head.x - (vr.ipd as f64 * 0.5));
        assert_eq!(right_eye.x, head.x + (vr.ipd as f64 * 0.5));
    }

    #[test]
    fn test_vr_head_pose_and_recentering() {
        let mut vr = VrSystem::new(true);
        vr.update((1.5, 0.4), 0.016);
        assert!((vr.pose.yaw - 1.5).abs() < 1e-6);
        assert!((vr.pose.pitch - 0.4).abs() < 1e-6);

        vr.recenter();
        assert!((vr.center_yaw - 1.5).abs() < 1e-6);

        vr.update((1.5, 0.4), 0.016);
        assert!((vr.pose.yaw - 0.0).abs() < 1e-6);
    }

    #[test]
    fn test_vr_eye_projection() {
        let vr = VrSystem::new(true);
        let proj = vr.eye_projection(Eye::Left, 1.0, 0.1);
        let cols = proj.to_cols_array();
        assert!(cols.iter().all(|v| v.is_finite()));
        assert!(cols[0] > 0.0);
        assert!(cols[5] > 0.0);
    }

    #[test]
    fn test_yaw_only_preserves_horizon() {
        // Looking 60 deg left and 25 deg down with 10 deg head roll.
        let q = Quat::from_rotation_y(1.05) * Quat::from_rotation_x(-0.44) * Quat::from_rotation_z(0.17);
        let y = yaw_only(q);
        // Removing yaw_only aligns horizontal forward with -Z without touching gravity up.
        let recentered = y.conjugate() * q;
        let fwd = recentered * Vec3::NEG_Z;
        assert!(fwd.x.abs() < 1e-4, "recentered forward x should be 0, got {}", fwd.x);
        assert!(fwd.z < 0.0, "recentered forward z should be negative");
        assert!((y * Vec3::Y - Vec3::Y).length() < 1e-5, "yaw_only must not tilt Y");
    }

    #[test]
    fn test_asymmetric_projection_rev_corners() {
        let fov = openxr::Fovf {
            angle_left: -0.95,
            angle_right: 0.78,
            angle_up: 0.85,
            angle_down: -0.82,
        };
        let near = 0.03f32;
        let p = asymmetric_projection_rev(fov, near);
        // Point on the near plane at the right/up edge maps to NDC (+1, +1, 1).
        let pt = glam::Vec4::new(fov.angle_right.tan() * near, fov.angle_up.tan() * near, -near, 1.0);
        let clip = p * pt;
        let ndc = clip.truncate() / clip.w;
        assert!((ndc.x - 1.0).abs() < 1e-5, "ndc.x = {}", ndc.x);
        assert!((ndc.y - 1.0).abs() < 1e-5, "ndc.y = {}", ndc.y);
        assert!((ndc.z - 1.0).abs() < 1e-5, "ndc.z = {}", ndc.z);
        // Point on left/down edge at far distance maps to NDC (-1, -1, near/d).
        let d = 100.0f32;
        let pt2 = glam::Vec4::new(fov.angle_left.tan() * d, fov.angle_down.tan() * d, -d, 1.0);
        let clip2 = p * pt2;
        let ndc2 = clip2.truncate() / clip2.w;
        assert!((ndc2.x + 1.0).abs() < 1e-5, "ndc2.x = {}", ndc2.x);
        assert!((ndc2.y + 1.0).abs() < 1e-5, "ndc2.y = {}", ndc2.y);
        assert!((ndc2.z - near / d).abs() < 1e-5, "ndc2.z = {}", ndc2.z);
    }

    #[test]
    fn test_eye_matrices_stereo_at_90_deg_head_turn_and_view_ray_uncorrupted() {
        let fov = openxr::Fovf {
            angle_left: -0.85,
            angle_right: 0.85,
            angle_up: 0.85,
            angle_down: -0.85,
        };
        let near = 0.03f32;
        // Pilot turns head 90 deg right in cockpit: forward is +X, right is +Z.
        let head_rot = Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2);
        let base = XrViewBase { cockpit_rot: Quat::IDENTITY, head_pos: Vec3::ZERO };
        let half_ipd = 0.0315f32;
        let right_eye_pos = head_rot * Vec3::new(half_ipd, 0.0, 0.0); // (0, 0, +0.0315)
        let left_eye_pos = head_rot * Vec3::new(-half_ipd, 0.0, 0.0); // (0, 0, -0.0315)

        let (vp_l, inv_l) = eye_matrices(base, left_eye_pos, head_rot, fov, near);
        let (vp_r, inv_r) = eye_matrices(base, right_eye_pos, head_rot, fov, near);

        // Object 1 m straight ahead of where the pilot is looking: (+1, 0, 0).
        // Left eye should see it slightly to the RIGHT (+ndc.x), right eye to the LEFT (-ndc.x).
        let obj = glam::Vec4::new(1.0, 0.0, 0.0, 1.0);
        let nl = { let c = vp_l * obj; c.x / c.w };
        let nr = { let c = vp_r * obj; c.x / c.w };
        assert!(nl > 0.02 && nr < -0.02 && (nl + nr).abs() < 1e-5, "stereo broken: nl={nl}, nr={nr}");

        // Center screen view_ray (ndc 0,0,1,1) must point strictly along +X (NOT skewed by IPD/near!).
        let rl = { let p = inv_l * glam::Vec4::new(0.0, 0.0, 1.0, 1.0); (p.truncate() / p.w).normalize() };
        let rr = { let p = inv_r * glam::Vec4::new(0.0, 0.0, 1.0, 1.0); (p.truncate() / p.w).normalize() };
        assert!((rl - Vec3::X).length() < 1e-5, "left view_ray skewed: {rl:?}");
        assert!((rr - Vec3::X).length() < 1e-5, "right view_ray skewed: {rr:?}");
    }

    #[test]
    fn test_vr_globe_labels_stereo_projection_matches_planet_and_wide_fov() {
        let near = 20_000.0f32;
        let fov_l = openxr::Fovf { angle_left: -0.95, angle_right: 0.78, angle_up: 0.85, angle_down: -0.85 };
        let fov_r = openxr::Fovf { angle_left: -0.78, angle_right: 0.95, angle_up: 0.85, angle_down: -0.85 };
        let base = XrViewBase { cockpit_rot: Quat::IDENTITY, head_pos: Vec3::ZERO };

        // Simulate realistic 15 cm off-center head pose + 5 deg canted lenses (like Valve Index).
        let head = Vec3::new(0.15, 0.08, -0.10);
        let left_rot = Quat::from_rotation_y(5.0f32.to_radians());
        let right_rot = Quat::from_rotation_y(-5.0f32.to_radians());
        let (vp_l, _) = eye_matrices(base, head + Vec3::new(-0.0315, 0.0, 0.0), left_rot, fov_l, near);
        let (vp_r, _) = eye_matrices(base, head + Vec3::new(0.0315, 0.0, 0.0), right_rot, fov_r, near);

        // Label anchored 40 deg up-right on the orbital globe (outside desktop 60 deg FOV!).
        let d = 1.1e7f32;
        let rel = Vec3::new(d * 0.45, d * 0.65, -d * 0.61);
        let (right, up, scale) = globe_label_basis(rel, Vec3::Y, Vec3::X).expect("valid basis");
        assert!((right.length() - 1.0).abs() < 1e-5);
        assert!((up.length() - 1.0).abs() < 1e-5);
        assert!(right.dot(up).abs() < 1e-5);
        assert!(right.dot(rel.normalize()).abs() < 1e-5);

        let mut src = egui::epaint::Mesh::default();
        src.vertices.push(egui::epaint::Vertex { pos: egui::pos2(0.0, 0.0), uv: egui::pos2(0.0, 0.0), color: egui::Color32::WHITE });
        src.vertices.push(egui::epaint::Vertex { pos: egui::pos2(80.0, 0.0), uv: egui::pos2(1.0, 0.0), color: egui::Color32::WHITE });
        src.vertices.push(egui::epaint::Vertex { pos: egui::pos2(80.0, 14.0), uv: egui::pos2(1.0, 1.0), color: egui::Color32::WHITE });
        src.indices = vec![0, 1, 2];

        let labels = VrGlobeLabels {
            labels: vec![VrGlobeLabel {
                rel_pos: rel,
                right,
                up,
                scale,
                primitives: vec![egui::ClippedPrimitive {
                    clip_rect: egui::Rect::EVERYTHING,
                    primitive: egui::epaint::Primitive::Mesh(src),
                }],
            }],
            pixels_per_point: 1.5,
        };

        let (ew, eh) = (1832u32, 1920u32);
        let out_l = labels.project_for_eye(vp_l, ew, eh);
        let out_r = labels.project_for_eye(vp_r, ew, eh);
        assert_eq!(out_l.len(), 1, "label outside 60 deg desktop FOV must still project in wide VR FOV");
        assert_eq!(out_r.len(), 1);

        let check_eye = |vp: Mat4, prim: &egui::ClippedPrimitive| {
            let egui::epaint::Primitive::Mesh(m) = &prim.primitive else { panic!("expected mesh") };
            // Anchor vertex (0, 0) must project to exact same pixel as `vp * rel`.
            let c0 = vp * rel.extend(1.0);
            let ex0 = (c0.x / c0.w * 0.5 + 0.5) * (ew as f32 / 1.5);
            let ey0 = (0.5 - c0.y / c0.w * 0.5) * (eh as f32 / 1.5);
            assert!((m.vertices[0].pos.x - ex0).abs() < 1e-3);
            assert!((m.vertices[0].pos.y - ey0).abs() < 1e-3);

            // Text endpoint (80, 14) must project to exact same pixel as `vp * (rel + 80*scale*right - 14*scale*up)`.
            let p2 = rel + right * (80.0 * scale) - up * (14.0 * scale);
            let c2 = vp * p2.extend(1.0);
            let ex2 = (c2.x / c2.w * 0.5 + 0.5) * (ew as f32 / 1.5);
            let ey2 = (0.5 - c2.y / c2.w * 0.5) * (eh as f32 / 1.5);
            assert!((m.vertices[2].pos.x - ex2).abs() < 1e-3);
            assert!((m.vertices[2].pos.y - ey2).abs() < 1e-3);
        };
        check_eye(vp_l, &out_l[0]);
        check_eye(vp_r, &out_r[0]);

        // Turning head 180 deg away from the planet must cleanly cull the label.
        let (vp_back, _) = eye_matrices(base, head, Quat::from_rotation_y(std::f32::consts::PI), fov_l, near);
        assert!(labels.project_for_eye(vp_back, ew, eh).is_empty());
    }

    #[test]
    fn test_vr_cockpit_label_basis_works_at_arms_length() {
        let rel = Vec3::new(0.18, -0.15, -0.48);
        assert!(globe_label_basis(rel, Vec3::Y, Vec3::X).is_none());
        let (right, up, scale) = cockpit_label_basis(rel, Vec3::Y, Vec3::X).expect("cockpit label basis at 0.53 m");
        assert!((right.length() - 1.0).abs() < 1e-5);
        assert!((up.length() - 1.0).abs() < 1e-5);
        assert!(right.dot(up).abs() < 1e-5);
        assert!(scale > 0.0005 && scale < 0.002);
        // Too close (< 8 cm) is rejected cleanly.
        assert!(cockpit_label_basis(Vec3::new(0.0, 0.0, -0.04), Vec3::Y, Vec3::X).is_none());
    }

    #[test]
    fn test_vr_head_card_is_seen_low_centre_by_both_eyes() {
        let fov_l = openxr::Fovf { angle_left: -0.95, angle_right: 0.78, angle_up: 0.85, angle_down: -0.85 };
        let fov_r = openxr::Fovf { angle_left: -0.78, angle_right: 0.95, angle_up: 0.85, angle_down: -0.85 };
        // A banked, pitched aircraft, the head recentred off the seat and then
        // moved and turned since (as in flight: `head_pos` is baked into `cam`).
        let base = XrViewBase {
            cockpit_rot: Quat::from_rotation_z(0.4) * Quat::from_rotation_x(-0.2) * Quat::from_rotation_y(1.1),
            head_pos: Vec3::new(0.02, -0.03, 0.05),
        };
        let head = Vec3::new(0.06, 0.01, -0.04);
        for rot in [Quat::IDENTITY, Quat::from_rotation_y(0.9) * Quat::from_rotation_x(-0.5), Quat::from_rotation_y(-2.0) * Quat::from_rotation_x(0.3)] {
            let (rel, right, up, scale) = head_card_basis(base, head, rot);
            assert!((right.length() - 1.0).abs() < 1e-5 && (up.length() - 1.0).abs() < 1e-5 && right.dot(up).abs() < 1e-5);
            // A card 260 x 60 points centred on its anchor.
            let mut src = egui::epaint::Mesh::default();
            for (x, y) in [(-130.0, -30.0), (130.0, -30.0), (130.0, 30.0), (-130.0, 30.0)] {
                src.vertices.push(egui::epaint::Vertex { pos: egui::pos2(x, y), uv: egui::pos2(0.0, 0.0), color: egui::Color32::WHITE });
            }
            src.indices = vec![0, 1, 2, 0, 2, 3];
            let labels = VrGlobeLabels {
                labels: vec![VrGlobeLabel { rel_pos: rel, right, up, scale, primitives: vec![egui::ClippedPrimitive { clip_rect: egui::Rect::EVERYTHING, primitive: egui::epaint::Primitive::Mesh(src) }] }],
                pixels_per_point: 1.5,
            };
            let (ew, eh) = (1832u32, 1920u32);
            let (sw, sh) = (ew as f32 / 1.5, eh as f32 / 1.5);
            for (dx, fov) in [(-0.0315, fov_l), (0.0315, fov_r)] {
                let (vp, _) = eye_matrices(base, head + rot * Vec3::new(dx, 0.0, 0.0), rot, fov, 0.05);
                let out = labels.project_for_eye(vp, ew, eh);
                assert_eq!(out.len(), 1, "the card is drawn for each eye");
                let egui::epaint::Primitive::Mesh(m) = &out[0].primitive else { panic!("expected mesh") };
                let v: Vec<egui::Pos2> = m.vertices.iter().map(|v| v.pos).collect();
                // wholly on screen, under the middle, upright and level.
                assert!(v.iter().all(|p| p.x > 0.0 && p.x < sw && p.y > 0.0 && p.y < sh), "{v:?}");
                let mid_y = (v[0].y + v[2].y) * 0.5;
                assert!(mid_y > sh * 0.6 && mid_y < sh * 0.85, "card centre at {mid_y} of {sh}");
                assert!(v[0].y < v[3].y && v[0].x < v[1].x, "upright: {v:?}");
                assert!((v[0].y - v[1].y).abs() < 1.0, "level: {v:?}");
                // about 22 degrees wide: across a fifth to a third of the view.
                let w = v[1].x - v[0].x;
                assert!(w > sw * 0.15 && w < sw * 0.35, "card {w} wide of {sw}");
            }
        }
    }

    #[test]
    fn test_vr_seat_offset_nudge_clamp_and_reset() {
        let mut vr = VrSystem::new(true);
        assert_eq!(vr.seat_offset, Vec3::ZERO);

        // Moving back (+Z) shifts seat rearward; moving forward (-Z) shifts toward the panel.
        vr.nudge_seat(Vec3::new(0.0, 0.025, 0.06));
        assert!((vr.seat_offset - Vec3::new(0.0, 0.025, 0.06)).length() < 1e-6);

        // Extreme values and non-finite inputs clamp cleanly.
        vr.nudge_seat(Vec3::new(1.0, -1.0, 1.0));
        assert_eq!(vr.seat_offset, Vec3::new(0.25, -0.25, 0.35));
        assert_eq!(clamp_seat_offset(Vec3::new(f32::NAN, f32::INFINITY, -0.10)), Vec3::new(0.0, 0.0, -0.10));

        vr.reset_seat();
        assert_eq!(vr.seat_offset, Vec3::ZERO);
    }

    #[test]
    fn vr_prefs_round_trip_and_keep_defaults_for_missing_or_bad_values() {
        let p = VrPrefs { hands: HandStyle::Hidden, grab_flight_controls: false, show_yoke: false, haptics: 0.3, cockpit_shake: true, level_outside: false, vignette: 3, refresh_hz: 120.0, depth_layer: false, menu_layer: false, auto_pause: false };
        assert_eq!(VrPrefs::from_json(&p.to_json()), p);
        assert_eq!(VrPrefs::from_json(&serde_json::Value::Null), VrPrefs::default());
        let odd = VrPrefs::from_json(&serde_json::json!({"hands": "tentacles", "haptics": 7.0, "vignette": 99, "refresh_hz": -5.0}));
        assert_eq!(odd.hands, HandStyle::Orbs);
        assert_eq!((odd.haptics, odd.vignette, odd.refresh_hz), (1.0, 3, 0.0));
        for h in HandStyle::ALL {
            assert_eq!(HandStyle::parse(h.name()), Some(h));
        }
    }

    /// No vignette for gentle turns or with it off; most of it by a brisk roll, never past the setting.
    #[test]
    fn vignette_follows_the_turn_rate() {
        assert_eq!(vignette_amount(0.9, 0.1), 0.0);
        assert_eq!(vignette_amount(0.0, 3.0), 0.0);
        assert!(vignette_amount(0.9, 0.7) > 0.2 && vignette_amount(0.9, 0.7) < 0.9);
        assert!((vignette_amount(0.9, 3.0) - 0.9).abs() < 1e-6);
        let mut vr = VrSystem::new(true);
        vr.prefs.vignette = 2;
        // a 1.5 rad/s roll at 90 Hz closes it in within a third of a second
        let mut q = Quat::IDENTITY;
        for _ in 0..30 {
            q = Quat::from_rotation_z(1.5 / 90.0) * q;
            vr.vignette_step(q, 1.0 / 90.0);
        }
        assert!(vr.vignette > 0.5, "{}", vr.vignette);
        // and it opens again once the view holds still
        for _ in 0..360 {
            vr.vignette_step(q, 1.0 / 90.0);
        }
        assert!(vr.vignette < 0.02, "{}", vr.vignette);
        // a respawn's jump in the view is not motion
        vr.vignette_step(Quat::from_rotation_y(2.0), 1.0 / 90.0);
        assert!(vr.vignette < 0.02);
        vr.prefs.vignette = 0;
        assert_eq!(vr.vignette_step(Quat::from_rotation_z(0.5), 1.0 / 90.0), 0.0);
    }

    #[test]
    fn nearest_refresh_rate() {
        let r = [72.0, 80.0, 90.0, 120.0];
        assert_eq!(nearest_rate(&r, 90.0), Some(90.0));
        assert_eq!(nearest_rate(&r, 100.0), Some(90.0));
        assert_eq!(nearest_rate(&r, 500.0), Some(120.0));
        assert_eq!(nearest_rate(&[], 90.0), None);
    }

    /// The menu layer is placed in the runtime's space: a panel 1 m ahead in
    /// the recentered frame lands where the recentered views see it.
    #[test]
    fn recentered_poses_go_back_to_tracking_space() {
        let origin = (Quat::from_rotation_y(0.7), Vec3::new(0.2, 1.1, -0.3));
        let (p, q) = to_tracking_space(origin, Vec3::new(0.0, 0.0, -1.0), Quat::IDENTITY);
        // the inverse of the recentering in `locate`
        let back = origin.0.conjugate() * (p - origin.1);
        assert!((back - Vec3::new(0.0, 0.0, -1.0)).length() < 1e-5);
        assert!((origin.0.conjugate() * q).angle_between(Quat::IDENTITY) < 1e-4);
    }
}
