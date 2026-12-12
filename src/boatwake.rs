//! Boat wakes on the water (boats.rs puts them down, composite.wgsl `wake_at`
//! shows them).
//!
//! The whitecaps of ocean.wgsl live on a grid that tiles every 250 m, so a
//! wake put into it would show again in every tile: the wakes get a field of
//! their own instead, with the same behaviour (it builds up where a boat
//! goes, drifts downwind with the surface and fades). Two squares of texels
//! around the camera, 768 across, at 2.5 m and 14 m a texel (about 1.9 and
//! 10.8 km across): the near one for the small craft's narrow trails, the far
//! one for the ships'. Their lattice is laid on the water, which drifts with
//! the wind (about 3 % of it, as the foam does), so the trails drift without
//! being resampled; the squares follow the camera by whole texels.
//!
//! Each trail texel holds the churned white foam (fades within about half a
//! minute), the pale aerated water and the smoothed "slick" behind a hull
//! (a few minutes, so a ship's track stays visible for kilometres) and the
//! broken bow-wave crests (seconds). A second layer holds the Kelvin waves'
//! slope, drawn again each frame round every boat (boatwake.wgsl).

use glam::{DVec2, DVec3};

/// Texels across each square.
pub const N: u32 = 768;
/// Metres per texel of the near and the far square.
pub const TEXEL: [f64; 2] = [2.5, 14.0];
/// Layers: per square the trail (two, read one, write the other) and the Kelvin waves.
pub const LAYERS: u32 = 6;
/// The most boats' shares drawn in a frame.
pub const MAX_STAMPS: usize = 512;
/// How long each part of a trail lasts (s, to 1/e): foam, aerated water, bow foam.
const TAU: [f64; 3] = [22.0, 160.0, 1.5];
/// How fast a trail spreads (m^2/s).
const SPREAD: f64 = 1.2;
/// The axes are laid again when the camera is this far from where they were (m).
const REANCHOR: f64 = 60_000.0;
/// With nothing put down for this long, the field is left alone (s).
const IDLE: f64 = 5.0 * 160.0;

/// One boat's share for a frame (boatwake.wgsl `Stamp`), in metres from the
/// far square's centre on its axes.
#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable, Debug, Default)]
pub struct Stamp {
    pub a: [f32; 4],
    pub b: [f32; 4],
    pub c: [f32; 4],
}

/// boatwake.wgsl `LU`.
#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable, Debug, Default)]
pub struct LevelU {
    pub shift: [f32; 4],
    pub keep: [f32; 4],
    pub off: [f32; 4],
}

/// What the renderer does with the field this frame.
pub struct WakeFrame {
    pub levels: [LevelU; 2],
    /// the trail layer written this frame (0 or 1, of each square's pair)
    pub flip: usize,
    pub stamps: Vec<Stamp>,
    /// stamps for each square: (first, count)
    pub ranges: [(u32, u32); 2],
}

/// The field's frame on the CPU: where its axes are, how far the water has
/// drifted, where each square is.
#[derive(Default)]
pub struct WakeField {
    /// origin, east and north
    axes: Option<(DVec3, DVec3, DVec3)>,
    /// how far the water has drifted along the axes since they were laid (m), and how fast (m/s)
    drift: DVec2,
    drift_v: DVec2,
    /// each square's centre, in texels on the axes
    centre: [Option<(i64, i64)>; 2],
    flip: usize,
    /// seconds since the last stamp
    idle: f64,
    /// this frame: the camera on the axes, and the frame for the renderer
    cam_q: DVec2,
    on: bool,
    stamps: [Vec<Stamp>; 2],
    /// what the renderer is handed, when there is something to draw
    frame: Option<WakeFrame>,
    draw: bool,
}

impl WakeField {
    /// Where a point (planet frame) is on the drifting water's axes (m).
    pub fn q(&self, p: DVec3) -> DVec2 {
        match self.axes {
            Some((o, e, n)) => DVec2::new((p - o).dot(e), (p - o).dot(n)) - self.drift,
            None => DVec2::ZERO,
        }
    }

    /// Where water that was at a point `dt` ago is now, minus where that
    /// point is now (add it to `q` of a past position).
    pub fn drift_since(&self, dt: f64) -> DVec2 {
        self.drift_v * dt
    }

    /// A direction (planet frame) on the axes.
    pub fn dir(&self, d: DVec3) -> DVec2 {
        match self.axes {
            Some((_, e, n)) => DVec2::new(d.dot(e), d.dot(n)),
            None => DVec2::ZERO,
        }
    }

    /// Starts a frame: the camera at `cam`, the water drifting at `drift`
    /// (m/s along east, north of the camera), `dt` game seconds on.
    pub fn begin(&mut self, cam: DVec3, drift: DVec2, dt: f64) {
        if self.axes.is_none_or(|(o, _, _)| o.distance(cam) > REANCHOR) {
            let (e, n, _) = crate::geo::enu(cam);
            self.axes = Some((cam, e, n));
            self.drift = DVec2::ZERO;
            self.centre = [None, None];
        }
        // (The camera's east and north are the axes' to well under a degree.)
        self.drift += drift * dt;
        self.drift_v = drift;
        self.cam_q = self.q(cam);
        self.idle += dt;
        self.stamps[0].clear();
        self.stamps[1].clear();
    }

    /// Whether a point is inside the far square (with room for a stamp `r` m).
    pub fn reaches(&self, q: DVec2, r: f64) -> bool {
        let h = 0.5 * N as f64 * TEXEL[1] - r;
        (q - self.cam_q).abs().max_element() < h
    }

    /// A boat's stern trail from `a` to `b` (on the axes, m), `w` half wide,
    /// with that much foam and aerated water.
    pub fn trail(&mut self, a: DVec2, b: DVec2, w: f64, foam: f64, aer: f64) {
        let r = w + a.distance(b);
        if !self.reaches(a, r) {
            return;
        }
        let s = Stamp { a: [0.0; 4], b: [w as f32, foam as f32, aer as f32, 0.0], c: [0.0; 4] };
        self.push(s, &[a, b], r);
    }

    /// A boat's Kelvin waves: its bow at `bow`, heading `fwd` (unit, on the
    /// axes), `speed` m/s, hull `len` by `beam` m; the waves' steepness and
    /// the bow wave's foam.
    #[allow(clippy::too_many_arguments)]
    pub fn kelvin(&mut self, bow: DVec2, fwd: DVec2, speed: f64, len: f64, beam: f64, steep: f64, foam: f64) {
        if speed < 0.6 {
            return;
        }
        // Some ten wavelengths, at least three hull lengths.
        let lambda = std::f64::consts::TAU * speed * speed / 9.81;
        let reach = (10.0 * lambda).max(3.0 * len).min(25.0 * len).min(2500.0);
        if !self.reaches(bow, reach) {
            return;
        }
        let s = Stamp { a: [0.0, 0.0, fwd.x as f32, fwd.y as f32], b: [speed as f32, len as f32, beam as f32, 1.0], c: [steep as f32, reach as f32, foam as f32, 0.0] };
        self.push(s, &[bow], reach);
    }

    /// Into each square it reaches, positions from that frame's reference.
    fn push(&mut self, s: Stamp, pts: &[DVec2], r: f64) {
        self.idle = 0.0;
        for l in 0..2 {
            if self.stamps[0].len() + self.stamps[1].len() >= MAX_STAMPS {
                return;
            }
            let half = 0.5 * N as f64 * TEXEL[l];
            if pts.iter().any(|p| (*p - self.cam_q).abs().max_element() > half + r) {
                continue;
            }
            // (Relative to the far square's centre: f32 keeps centimetres.)
            let c1 = self.centre_m(1);
            let mut s = s;
            let r0 = pts[0] - c1;
            s.a[0] = r0.x as f32;
            s.a[1] = r0.y as f32;
            if let Some(p1) = pts.get(1) {
                let r1 = *p1 - c1;
                s.a[2] = r1.x as f32;
                s.a[3] = r1.y as f32;
            }
            self.stamps[l].push(s);
        }
    }

    /// Centre of square `l` this frame (m on the axes), snapped to its texels.
    fn centre_m(&self, l: usize) -> DVec2 {
        let (x, y) = Self::snap(self.cam_q, l);
        DVec2::new(x as f64, y as f64) * TEXEL[l]
    }

    fn snap(q: DVec2, l: usize) -> (i64, i64) {
        ((q.x / TEXEL[l]).round() as i64, (q.y / TEXEL[l]).round() as i64)
    }

    /// Switched off: nothing drawn, nothing kept.
    pub fn off(&mut self) -> [[f32; 4]; 4] {
        self.draw = false;
        self.axes = None;
        self.centre = [None, None];
        [[0.0; 4]; 4]
    }

    /// This frame's work for the renderer, if any (after `finish`).
    pub fn frame(&self) -> Option<&WakeFrame> {
        self.frame.as_ref().filter(|_| self.draw)
    }

    /// Ends the frame: works out the renderer's part (`frame`), and returns
    /// the shaders' globals (`wake`).
    pub fn finish(&mut self, dt: f64) -> [[f32; 4]; 4] {
        self.draw = false;
        let Some((_, e, n)) = self.axes else { return [[0.0; 4]; 4] };
        self.on = self.idle < IDLE;
        if !self.on {
            self.centre = [None, None];
            return [[0.0; 4]; 4];
        }
        let mut levels = [LevelU::default(); 2];
        let mut cq = [DVec2::ZERO; 2];
        let c1 = self.centre_m(1);
        let moved_any = dt > 0.0;
        let mut shifted = false;
        for l in 0..2 {
            let c = Self::snap(self.cam_q, l);
            let (dx, dy, fresh) = match self.centre[l] {
                Some(o) => (c.0 - o.0, c.1 - o.1, false),
                None => (0, 0, true),
            };
            // (Texel rows run south: north is up the square.)
            let far = dx.abs() >= N as i64 || dy.abs() >= N as i64;
            shifted |= dx != 0 || dy != 0 || fresh;
            self.centre[l] = Some(c);
            let h = TEXEL[l];
            let k = |tau: f64| (-dt.max(0.0) / tau).exp() as f32;
            let w = (4.0 * SPREAD * dt.max(0.0) / (h * h)).min(0.25);
            let cm = DVec2::new(c.0 as f64, c.1 as f64) * h;
            cq[l] = self.cam_q - cm;
            let off = c1 - cm;
            levels[l] = LevelU {
                shift: [dx as f32, -dy as f32, if fresh || far { 1.0 } else { 0.0 }, h as f32],
                keep: [k(TAU[0]), k(TAU[1]), k(TAU[2]), w as f32],
                off: [off.x as f32, off.y as f32, (0.5 * N as f64 * h) as f32, 0.0],
            };
        }
        let any = !self.stamps[0].is_empty() || !self.stamps[1].is_empty();
        let draw = moved_any || shifted || any;
        if draw {
            self.flip ^= 1;
        }
        let g = [
            [e.x as f32, e.y as f32, e.z as f32, 1.0],
            [n.x as f32, n.y as f32, n.z as f32, self.flip as f32],
            [cq[0].x as f32, cq[0].y as f32, cq[1].x as f32, cq[1].y as f32],
            [(0.5 * N as f64 * TEXEL[0]) as f32, (0.5 * N as f64 * TEXEL[1]) as f32, 0.0, 0.0],
        ];
        if !draw {
            return g;
        }
        let n0 = self.stamps[0].len() as u32;
        let n1 = self.stamps[1].len() as u32;
        let f = self.frame.get_or_insert_with(|| WakeFrame { levels, flip: 0, stamps: Vec::with_capacity(MAX_STAMPS), ranges: [(0, 0); 2] });
        f.levels = levels;
        f.flip = self.flip;
        f.stamps.clear();
        f.stamps.extend_from_slice(&self.stamps[0]);
        f.stamps.extend_from_slice(&self.stamps[1]);
        f.ranges = [(0, n0), (n0, n1)];
        self.draw = true;
        g
    }
}

// ------------------------------------------------------------------ GPU

pub struct WakeGpu {
    /// all six layers, as the shaders sample them (common.wgsl `t_wake`)
    pub view: wgpu::TextureView,
    layer: Vec<wgpu::TextureView>,
    ub: [wgpu::Buffer; 2],
    sb: wgpu::Buffer,
    p_advect: wgpu::RenderPipeline,
    p_stamp: wgpu::RenderPipeline,
    /// per square and per trail layer read: the advect's bind group
    bg_advect: [[wgpu::BindGroup; 2]; 2],
    bg_stamp: [wgpu::BindGroup; 2],
}

const FMT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

impl WakeGpu {
    pub fn new(d: &wgpu::Device) -> Self {
        let tex = d.create_texture(&wgpu::TextureDescriptor {
            label: Some("boat wakes"),
            size: wgpu::Extent3d { width: N, height: N, depth_or_array_layers: LAYERS },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FMT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = tex.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() });
        let layer: Vec<_> = (0..LAYERS).map(|i| tex.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2), base_array_layer: i, array_layer_count: Some(1), ..Default::default() })).collect();
        let m = d.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("boat wakes"), source: wgpu::ShaderSource::Wgsl(include_str!("shaders/boatwake.wgsl").into()) });
        let target = |blend: Option<wgpu::BlendState>| Some(wgpu::ColorTargetState { format: FMT, blend, write_mask: wgpu::ColorWrites::ALL });
        let pipe = |label: &str, vs: &str, fs: &str, targets: &[Option<wgpu::ColorTargetState>]| {
            d.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: None,
                vertex: wgpu::VertexState { module: &m, entry_point: Some(vs), compilation_options: Default::default(), buffers: &[] },
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                fragment: Some(wgpu::FragmentState { module: &m, entry_point: Some(fs), compilation_options: Default::default(), targets }),
                multiview_mask: None,
                cache: None,
            })
        };
        let max = wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Max };
        let add = wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add };
        let p_advect = pipe("wake advect", "vs_full", "fs_advect", &[target(None), target(None)]);
        let p_stamp = pipe("wake stamp", "vs_stamp", "fs_stamp", &[target(Some(wgpu::BlendState { color: max, alpha: max })), target(Some(wgpu::BlendState { color: add, alpha: add }))]);
        let ubuf = |l: &str| d.create_buffer(&wgpu::BufferDescriptor { label: Some(l), size: std::mem::size_of::<LevelU>() as u64, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let ub = [ubuf("wake near"), ubuf("wake far")];
        let sb = d.create_buffer(&wgpu::BufferDescriptor { label: Some("wake stamps"), size: (MAX_STAMPS * std::mem::size_of::<Stamp>()) as u64, usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let la = p_advect.get_bind_group_layout(0);
        let ls = p_stamp.get_bind_group_layout(0);
        let advect = |l: usize, read: usize| {
            d.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("wake advect"),
                layout: &la,
                entries: &[wgpu::BindGroupEntry { binding: 0, resource: ub[l].as_entire_binding() }, crate::render::tex_res(2, &layer[3 * l + read])],
            })
        };
        let stamp = |l: usize| d.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("wake stamp"), layout: &ls, entries: &[wgpu::BindGroupEntry { binding: 0, resource: ub[l].as_entire_binding() }, wgpu::BindGroupEntry { binding: 1, resource: sb.as_entire_binding() }] });
        let bg_advect = [[advect(0, 0), advect(0, 1)], [advect(1, 0), advect(1, 1)]];
        let bg_stamp = [stamp(0), stamp(1)];
        Self { view, layer, ub, sb, p_advect, p_stamp, bg_advect, bg_stamp }
    }

    /// This frame's trails: carried over, faded, and the boats' shares put down.
    pub fn draw(&self, q: &wgpu::Queue, enc: &mut wgpu::CommandEncoder, f: &WakeFrame) {
        let n = f.stamps.len().min(MAX_STAMPS);
        if n > 0 {
            q.write_buffer(&self.sb, 0, bytemuck::cast_slice(&f.stamps[..n]));
        }
        for l in 0..2 {
            q.write_buffer(&self.ub[l], 0, bytemuck::bytes_of(&f.levels[l]));
            let write = 3 * l + f.flip;
            fn att(v: &wgpu::TextureView) -> Option<wgpu::RenderPassColorAttachment<'_>> {
                Some(wgpu::RenderPassColorAttachment { view: v, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store } })
            }
            let mut rp = enc.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("boat wakes"), color_attachments: &[att(&self.layer[write]), att(&self.layer[3 * l + 2])], depth_stencil_attachment: None, timestamp_writes: None, occlusion_query_set: None, multiview_mask: None });
            rp.set_pipeline(&self.p_advect);
            rp.set_bind_group(0, &self.bg_advect[l][f.flip ^ 1], &[]);
            rp.draw(0..3, 0..1);
            let (first, count) = f.ranges[l];
            let end = (first + count).min(n as u32);
            if end > first {
                rp.set_pipeline(&self.p_stamp);
                rp.set_bind_group(0, &self.bg_stamp[l], &[]);
                rp.draw(0..6, first..end);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stamps_land_in_the_squares_that_reach_them() {
        let cam = crate::geo::lla_to_pos(0.6, 0.1, 500.0);
        let mut w = WakeField::default();
        w.begin(cam, DVec2::ZERO, 0.016);
        let q = w.q(cam);
        // Near: both squares; 3 km out: only the far one; 8 km: neither.
        w.trail(q, q + DVec2::X, 2.0, 1.0, 1.0);
        w.trail(q + DVec2::new(3000.0, 0.0), q + DVec2::new(3001.0, 0.0), 2.0, 1.0, 1.0);
        w.trail(q + DVec2::new(8000.0, 0.0), q + DVec2::new(8001.0, 0.0), 2.0, 1.0, 1.0);
        let g = w.finish(0.016);
        let f = w.frame().unwrap();
        assert_eq!(f.ranges, [(0, 1), (1, 2)]);
        assert_eq!(g[0][3], 1.0);
        // The square's centre follows the camera within half a texel.
        assert!(g[2][0].abs() <= TEXEL[0] as f32 * 0.5 + 1e-3 && g[2][2].abs() <= TEXEL[1] as f32 * 0.5 + 1e-3);
        // The camera moves 10 m east: the near square by four texels.
        let (e, _, _) = crate::geo::enu(cam);
        w.begin(cam + e * 10.0, DVec2::ZERO, 0.016);
        w.finish(0.016);
        assert_eq!(w.frame().unwrap().levels[0].shift[0], 4.0);
    }

    #[test]
    fn the_water_drifts_and_takes_the_lattice_with_it() {
        let cam = crate::geo::lla_to_pos(0.6, 0.1, 500.0);
        let mut w = WakeField::default();
        w.begin(cam, DVec2::ZERO, 0.0);
        let q0 = w.q(cam);
        for _ in 0..100 {
            w.begin(cam, DVec2::new(0.3, 0.0), 0.1);
        }
        // A fixed point is 3 m further upwind on the drifting water.
        assert!((w.q(cam).x - (q0.x - 3.0)).abs() < 1e-6);
    }
}
