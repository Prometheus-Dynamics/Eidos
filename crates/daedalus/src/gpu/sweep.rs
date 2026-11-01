//! The plane sweep on the GPU: [`eidos_depth::PlaneSweep`]'s coarse-to-fine
//! sweep (warped census costs, the 1/16 coarse pass and the band around it,
//! semi-global aggregation over four paths, the best plane per pixel over
//! the families, and the check that a neighbour sees it), with the CPU's
//! depth output, run without the tick ever waiting on the GPU.
//!
//! What it runs is the CPU sweep's rules, kernel for kernel
//! (`shaders/sweep.wgsl`, `shaders/sweep_frag.wgsl`), in integer
//! arithmetic where the CPU's is. The one input the GPU cannot reproduce in
//! f32 is the warp grid: the lens projection of the grid nodes, which the
//! CPU computes in f64. A few ulps there flip the 1/256-pixel sample
//! quantization of the warp, and the TSDF downstream amplifies the flipped
//! costs. So the grid nodes are projected here in f64 on the CPU, exactly as
//! the CPU sweep does. Only the nodes the search reads are projected: the
//! nodes near each tile at the control planes of the tile's band.
//!
//! That makes the sweep two submissions, split by data dependency:
//!
//! 1. the coarse pass (it searches every plane and its grid is small: every
//!    node is projected at the submit), and the fine level's reference
//!    census; the coarse depth is read back (16 KB at 80x50);
//! 2. on a later tick, once it has arrived: the fine tile bands from it, in
//!    f64 as the CPU sweep's `plane_tiles`, the fine grid nodes in f64 for
//!    the bands' control planes, then the fine costs, aggregation, pick and
//!    output; the depth is read back.
//!
//! [`GpuSweep::poll`] moves it along (one non-blocking poll per tick);
//! nothing waits except [`GpuSweep::wait`] (benches, tests, and the dense
//! node's whole-keyframe mode).
//!
//! The sweep supports the settings the dense node runs ([`GpuSweep::supports`]):
//! `Warp` census costs, four aggregation paths, every view kept
//! (`best_views` at least the views), at most 512 planes and 2 views.
//! Anything else is the CPU's.
//!
//! The per-pixel stages (the reference census and the costs) come in two
//! forms ([`SweepForm`]): fragment passes over textures (the default: the
//! fast path of V3D and Mali) and compute kernels over storage buffers. Both
//! feed the same aggregation, pick and output kernels, and give the same
//! depth.

use std::time::Instant;

use daedalus::gpu::{FragmentPass, FragmentRects, GpuStorage, GpuTexture, wgpu};
use eidos_calibration::{
    CameraCalibration, LensModel, PixelCoordinate, Point3, Se3Transform,
    project_camera_point_checked, se3_compose, se3_inverse, unproject_pixel,
};
use eidos_depth::{
    CensusCost, CoarseToFine, DepthMap, FamilyCombine, PlaneSweepConfig, SgmPaths, SweepReport,
    SweepView, half_calibration, plan,
};
use eidos_frame::BorrowedLuma;

use super::{GpuClass, GpuDevice, ReadState, Readback, workgroups};

const SWEEP: &str = include_str!("shaders/sweep.wgsl");
const GREY_BUFFER: &str = include_str!("shaders/grey_buffer.wgsl");
const SWEEP_FRAG: &str = include_str!("shaders/sweep_frag.wgsl");

/// Most planes and views the GPU sweep takes.
pub const MAX_GPU_PLANES: usize = 512;
pub const MAX_GPU_VIEWS: usize = 2;

/// A grid node no ray reaches (the kernels' `INVALID`).
const INVALID: f32 = -1.0e30;

/// The form of the sweep's per-pixel stages (the reference census and the
/// costs). The aggregation, the pick and the output are compute kernels in
/// both.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SweepForm {
    /// Fragment passes: the images and intermediate planes in textures,
    /// written as render targets (Daedalus's `FragmentPass`). The fast path
    /// of tile-based GPUs (V3D, Mali), and it runs everywhere. The default.
    #[default]
    Fragment,
    /// Compute kernels over packed `u32` storage buffers: one fused kernel
    /// per plane with the warp and census in workgroup memory. Natural on
    /// desktop GPUs; slow on V3D, whose buffer path is its weak one.
    Compute,
}

impl SweepForm {
    /// The form the dense path uses on `gpu` (the same output either way):
    /// fragment passes on V3D (its buffer path is slow, and its compute
    /// submission blocks in the driver), compute on Mali (written, untested
    /// on a board: a real compute path, and on lavapipe the compute TSDF
    /// update takes 32-68 ms against 100-108), fragment elsewhere.
    pub fn for_device(gpu: &GpuDevice) -> Self {
        match gpu.class() {
            GpuClass::Mali => Self::Compute,
            GpuClass::V3d | GpuClass::Other => Self::Fragment,
        }
    }
}

/// A hash of the kernels' sources (a stored probe is of these kernels).
pub(crate) fn kernels_hash() -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for source in [SWEEP, GREY_BUFFER, SWEEP_FRAG] {
        for &byte in source.as_bytes() {
            hash = (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
        }
    }
    hash
}

/// The compute kernels.
struct Kernels {
    census_ref: wgpu::ComputePipeline,
    costs: wgpu::ComputePipeline,
    sgm: [wgpu::ComputePipeline; 4],
    cand_clear: wgpu::ComputePipeline,
    pick: wgpu::ComputePipeline,
    output: wgpu::ComputePipeline,
    marker: wgpu::ComputePipeline,
}

/// The fragment passes of the per-pixel stages.
struct FragmentKernels {
    census_ref: FragmentPass,
    warp: FragmentPass,
    dist: FragmentPass,
    /// The box cost in one pass ((2r+1)^2 reads; not in the packed
    /// layout), and separable: the row sums, then the box from them
    /// (2(2r+1) reads; `BoxKernel`).
    cost: Option<FragmentPass>,
    rows: FragmentPass,
    cost_cols: FragmentPass,
}

/// The sections of `sweep_frag.wgsl` (cut at its `//@ name` lines).
fn section<'a>(name: &str) -> &'a str {
    let marker = format!("//@ {name}\n");
    let start = SWEEP_FRAG.find(&marker).expect("section") + marker.len();
    let end = SWEEP_FRAG[start..]
        .find("//@ ")
        .map_or(SWEEP_FRAG.len(), |e| start + e);
    &SWEEP_FRAG[start..end]
}

/// A fragment pass of the common section, `sections` and its bindings:
/// textures `textures` (in order from binding 0), then the storage buffers
/// `buffers` (name, type).
fn fragment_pass(
    gpu: &GpuDevice,
    sections: &[&str],
    textures: &[&str],
    buffers: &[(&str, &str)],
    targets: &[wgpu::TextureFormat],
) -> Result<FragmentPass, String> {
    let mut bindings = String::new();
    for (i, name) in textures.iter().enumerate() {
        // `u:name`: an integer texture (the packed layout's atlases).
        let (name, kind) = match name.strip_prefix("u:") {
            Some(name) => (name, "u32"),
            None => (*name, "f32"),
        };
        bindings += &format!("@group(0) @binding({i}) var {name}: texture_2d<{kind}>;\n");
    }
    for (i, (name, ty)) in buffers.iter().enumerate() {
        let at = textures.len() + i;
        bindings += &format!("@group(0) @binding({at}) var<storage, read> {name}: {ty};\n");
    }
    let throttle = std::env::var("EIDOS_GPU_THROTTLE")
        .ok()
        .and_then(|v| v.parse::<u32>().ok())
        .unwrap_or(1)
        .max(1);
    let mut source = section("common").replace("@BINDINGS", &bindings).replace(
        "const THROTTLE: u32 = 1u;",
        &format!("const THROTTLE: u32 = {throttle}u;"),
    );
    for name in sections {
        source += section(name);
    }
    FragmentPass::new(&gpu.context, &source, targets)
        .map_err(|e| format!("GPU sweep pass {}: {e}", sections.last().unwrap_or(&"")))
}

impl FragmentKernels {
    /// The passes, in order: the reference census, the warp, the census
    /// distance and the box cost.
    const PASSES: usize = 6;

    /// The passes of the packed layout (`pack` 16), in the same slots: the
    /// reference census, the warp, the distance, the row sums and the box
    /// (no one-pass box).
    const PACKED_PASSES: usize = 5;

    fn pass(gpu: &GpuDevice, index: usize, pack: usize) -> Result<FragmentPass, String> {
        use wgpu::TextureFormat::{Rgba8Unorm, Rgba32Uint};
        let level = ("level", "Level");
        if pack == 16 {
            return match index {
                0 => fragment_pass(
                    gpu,
                    &["census_ref"],
                    &["grey"],
                    &[level],
                    &[Rgba8Unorm, Rgba8Unorm],
                ),
                1 => fragment_pass(
                    gpu,
                    &["bands", "warp_fns", "warp16"],
                    &["grids", "view0", "view1", "bands"],
                    &[level],
                    &[Rgba32Uint; 3],
                ),
                2 => fragment_pass(
                    gpu,
                    &["bands", "planes16", "dist16"],
                    &[
                        "u:warp0",
                        "u:warp1",
                        "u:warp_seen",
                        "ref_lo",
                        "ref_hi",
                        "bands",
                    ],
                    &[level],
                    &[Rgba32Uint; 2],
                ),
                3 => fragment_pass(
                    gpu,
                    &["dists16", "rows16"],
                    &["u:dist0", "u:dist1"],
                    &[level],
                    &[Rgba32Uint; 2],
                ),
                _ => fragment_pass(
                    gpu,
                    &["bands", "planes16", "dists16", "box16"],
                    &["u:dist0", "u:dist1", "u:warp_seen", "bands"],
                    &[level],
                    &[Rgba32Uint],
                ),
            };
        }
        match index {
            0 => fragment_pass(
                gpu,
                &["census_ref"],
                &["grey"],
                &[level],
                &[Rgba8Unorm, Rgba8Unorm],
            ),
            1 => fragment_pass(
                gpu,
                &["bands", "warp_fns", "warp"],
                &["grids", "view0", "view1", "bands"],
                &[level],
                &[Rgba8Unorm; 3],
            ),
            2 => fragment_pass(
                gpu,
                &["bands", "dist"],
                &["warp0", "warp1", "warp_seen", "ref_lo", "ref_hi", "bands"],
                &[level],
                &[Rgba8Unorm; 2],
            ),
            3 => fragment_pass(
                gpu,
                &["bands", "dists", "boxsum_full", "box"],
                &["dist0", "dist1", "warp_seen", "bands"],
                &[level],
                &[Rgba8Unorm],
            ),
            4 => fragment_pass(
                gpu,
                &["dists", "rows"],
                &["dist0", "dist1"],
                &[level],
                &[Rgba8Unorm; 2],
            ),
            _ => fragment_pass(
                gpu,
                &["bands", "dists", "boxsum_cols", "box"],
                &["dist0", "dist1", "warp_seen", "bands"],
                &[level],
                &[Rgba8Unorm],
            ),
        }
    }

    fn from_passes(mut passes: Vec<FragmentPass>, pack: usize) -> Self {
        let cost_cols = passes.pop().expect("the passes");
        let rows = passes.pop().expect("the passes");
        let cost = if pack == 16 {
            None
        } else {
            Some(passes.pop().expect("the passes"))
        };
        let dist = passes.pop().expect("the passes");
        let warp = passes.pop().expect("the passes");
        let census_ref = passes.pop().expect("the passes");
        Self {
            census_ref,
            warp,
            dist,
            cost,
            rows,
            cost_cols,
        }
    }
}

/// The compute kernels' entry points, in [`Kernels`] order.
const COMPUTE_ENTRIES: [&str; 10] = [
    "census_ref",
    "costs",
    "sgm_left",
    "sgm_right",
    "sgm_down",
    "sgm_up",
    "cand_clear",
    "pick",
    "output",
    "marker",
];

impl Kernels {
    fn from_pipelines(pipelines: Vec<wgpu::ComputePipeline>) -> Self {
        let mut p = pipelines.into_iter();
        let mut next = || p.next().expect("a pipeline per entry");
        Self {
            census_ref: next(),
            costs: next(),
            sgm: [next(), next(), next(), next()],
            cand_clear: next(),
            pick: next(),
            output: next(),
            marker: next(),
        }
    }
}

/// The sweep's GPU state built a piece at a time ([`GpuSweep::warm`]): the
/// compute module and its pipelines, the fragment passes, the line
/// aggregation's (a module and four pipelines per plane count).
#[derive(Default)]
struct Warm {
    module: Option<wgpu::ShaderModule>,
    compute: Vec<wgpu::ComputePipeline>,
    passes: Vec<FragmentPass>,
    line: Option<(usize, wgpu::ShaderModule, Vec<wgpu::ComputePipeline>)>,
    /// The coarse level's size for the views warmed for, once known.
    coarse_size: Option<((usize, usize), (usize, usize))>,
    /// The levels whose depth readback has run once (its staging made):
    /// the one in flight, and how many are done.
    readback: Option<Readback>,
    readbacks: usize,
    /// The first submission went (an empty one); the blank sweep ran.
    submitted: bool,
    dry_done: bool,
}

/// A node-owned storage buffer (Daedalus's `GpuStorage`) that grows to the
/// largest size asked for.
#[derive(Default)]
struct Grown {
    storage: Option<GpuStorage>,
}

impl Grown {
    fn get(&mut self, gpu: &GpuDevice, label: &str, size: u64) -> Result<wgpu::Buffer, String> {
        let size = size.max(16).next_multiple_of(16);
        match &mut self.storage {
            Some(storage) => {
                if storage.size() < size {
                    super::audit::create(gpu, "storage (grown)", label, size, || {
                        storage.ensure_size(size)
                    })
                    .map_err(|e| format!("GPU storage {label}: {e}"))?;
                }
            }
            None => self.storage = Some(gpu.persistent(label, size)?),
        }
        Ok(self.storage.as_ref().expect("made above").buffer().clone())
    }

    fn storage(&self) -> Result<&GpuStorage, String> {
        self.storage
            .as_ref()
            .ok_or_else(|| "GPU sweep buffer not sized".to_string())
    }

    /// Whether [`get`](Self::get) of `size` would allocate.
    fn needs(&self, size: u64) -> bool {
        let size = size.max(16).next_multiple_of(16);
        self.storage.as_ref().is_none_or(|s| s.size() < size)
    }
}

/// A grid row's pitch in its host-mapped staging: `width` Rg32Float texels,
/// 256-byte aligned (a buffer-to-texture copy's row alignment).
fn grid_pitch(width: usize) -> usize {
    (width * 8).next_multiple_of(256)
}

/// Uploads family `f`'s grid (tightly packed rows): written in place into its
/// host-mapped staging for the next encode to copy into the texture, or
/// through the queue (`write_rows`) without one.
fn put_grid(
    queue: &wgpu::Queue,
    fl: &mut FragmentLevel,
    f: usize,
    bytes: &[u8],
) -> Result<(), String> {
    let texture = fl.grids[f].tex();
    let width = texture.size().0 as usize;
    let row = width * 8;
    match fl.grid_up.get(f).and_then(Option::as_ref) {
        Some(up) if row > 0 && bytes.len().is_multiple_of(row) => {
            let tick = std::time::Instant::now();
            let pitch = grid_pitch(width);
            let rows = bytes.len() / row;
            if rows as u64 * pitch as u64 > up.size() || rows > texture.size().1 as usize {
                return Err(format!("{rows} grid rows overflow the staging"));
            }
            for (r, line) in bytes.chunks_exact(row).enumerate() {
                up.write_mapped((r * pitch) as u64, line)
                    .map_err(|e| e.to_string())?;
            }
            fl.grid_rows[f] = rows as u32;
            super::audit::copied(
                super::audit::CopyKind::WriteMapped,
                "sweep grids, mapped",
                bytes.len() as u64,
                Some(tick),
            );
            Ok(())
        }
        _ => {
            fl.grid_rows[f] = 0;
            write_rows(queue, texture, bytes)
        }
    }
}

/// Writes the first rows of `texture` from tightly packed `bytes` (whole
/// rows; a grid texture sized for more views than this keyframe has).
fn write_rows(queue: &wgpu::Queue, texture: &GpuTexture, bytes: &[u8]) -> Result<(), String> {
    let (width, height) = texture.size();
    let row = width as usize * texture.texel_bytes();
    if row == 0 || !bytes.len().is_multiple_of(row) || bytes.len() / row > height as usize {
        return Err(format!(
            "{} bytes are not whole rows of the {width}x{height} texture",
            bytes.len()
        ));
    }
    let rows = (bytes.len() / row) as u32;
    if rows == 0 {
        return Ok(());
    }
    queue.write_texture(
        texture.texture().as_image_copy(),
        bytes,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(row as u32),
            rows_per_image: Some(rows),
        },
        wgpu::Extent3d {
            width,
            height: rows,
            depth_or_array_layers: 1,
        },
    );
    Ok(())
}

/// A texture of the fragment form, made again when its size changes.
#[derive(Default)]
struct Tex {
    texture: Option<GpuTexture>,
}

impl Tex {
    fn get(
        &mut self,
        gpu: &GpuDevice,
        label: &str,
        size: (usize, usize),
        format: wgpu::TextureFormat,
    ) -> Result<&GpuTexture, String> {
        let size = (size.0 as u32, size.1 as u32);
        if self
            .texture
            .as_ref()
            .is_none_or(|t| t.size() != size || t.format() != format)
        {
            let bytes = u64::from(size.0)
                * u64::from(size.1)
                * u64::from(format.block_copy_size(None).unwrap_or(4));
            self.texture = Some(
                super::audit::create(gpu, "texture", label, bytes, || {
                    GpuTexture::new(&gpu.context, size, format, Some(label))
                })
                .map_err(|e| format!("GPU texture {label}: {e}"))?,
            );
        }
        Ok(self.texture.as_ref().expect("made above"))
    }

    fn tex(&self) -> &GpuTexture {
        self.texture.as_ref().expect("sized before use")
    }

    /// [`get`](Self::get), keeping a texture of the same width and format
    /// that has at least `size`'s rows (a level's grids: one or two views'
    /// rows in the texture sized for two), so it is made once.
    fn get_min(
        &mut self,
        gpu: &GpuDevice,
        label: &str,
        size: (usize, usize),
        format: wgpu::TextureFormat,
    ) -> Result<&GpuTexture, String> {
        if !self.needs_min(size, format) {
            return Ok(self.tex());
        }
        self.get(gpu, label, size, format)
    }

    /// Whether [`get_min`](Self::get_min) would make a texture.
    fn needs_min(&self, size: (usize, usize), format: wgpu::TextureFormat) -> bool {
        self.texture.as_ref().is_none_or(|t| {
            t.size().0 != size.0 as u32 || (t.size().1 as usize) < size.1 || t.format() != format
        })
    }

    /// Whether [`get`](Self::get) would make a texture.
    fn needs(&self, size: (usize, usize), format: wgpu::TextureFormat) -> bool {
        let size = (size.0 as u32, size.1 as u32);
        self.texture
            .as_ref()
            .is_none_or(|t| t.size() != size || t.format() != format)
    }
}

/// One level's sizes and settings.
#[derive(Clone, Copy, Debug)]
struct Dims {
    w: usize,
    h: usize,
    config: PlaneSweepConfig,
    planes: usize,
    views: usize,
    families: usize,
    gx: usize,
    gy: usize,
    controls: usize,
    tiles_x: usize,
    tiles_y: usize,
    tiles_stride: usize,
    row_words: usize,
    cost_row: usize,
    /// The fragment form's plane atlases: a `w x h` cell per group of four
    /// planes, `atlas_cols` to a row, `atlas_rows` rows.
    atlas_cols: usize,
    /// Planes a cell holds (`GpuSweep::pack`).
    group: usize,
    atlas_rows: usize,
    band: Option<usize>,
    coarse_size: (usize, usize),
}

impl Dims {
    fn new(
        (w, h): (usize, usize),
        config: PlaneSweepConfig,
        views: usize,
        families: usize,
        band: Option<usize>,
        coarse_size: (usize, usize),
        max_texture: usize,
        group: usize,
    ) -> Self {
        let planes = config.planes;
        let groups = planes.div_ceil(group);
        let atlas_cols = (max_texture / w).clamp(1, groups);
        let atlas_rows = groups.div_ceil(atlas_cols);
        let (tiles_x, tiles_y) = (w.div_ceil(plan::BAND_TILE), h.div_ceil(plan::BAND_TILE));
        Self {
            w,
            h,
            config,
            planes,
            views,
            families,
            gx: plan::grid_nodes(w, config.grid_step).len(),
            gy: plan::grid_nodes(h, config.grid_step).len(),
            controls: (planes - 1).div_ceil(config.plane_step) + 1,
            tiles_x,
            tiles_y,
            tiles_stride: tiles_x.next_multiple_of(32),
            row_words: w.div_ceil(4),
            cost_row: (atlas_cols * w * group).next_multiple_of(256) / 4,
            group,
            atlas_cols,
            atlas_rows,
            band,
            coarse_size,
        }
    }

    fn pixels(&self) -> usize {
        self.w * self.h
    }

    fn atlas(&self) -> (usize, usize) {
        (self.atlas_cols * self.w, self.atlas_rows * self.h)
    }

    fn grid_len(&self) -> usize {
        self.views * self.controls * self.gx * self.gy
    }

    fn tiles_bytes(&self) -> usize {
        self.tiles_stride * self.tiles_y * 8
    }

    /// The control plane below plane `d` (its pair is the next one), as the
    /// CPU sweep steps through them.
    fn control_of(&self, d: usize) -> usize {
        if d == 0 {
            0
        } else {
            (d - 1) / self.config.plane_step
        }
    }
}

/// One level's GPU resources (the coarse pass or the fine sweep).
#[derive(Default)]
struct Level {
    rays_key: Option<(CameraCalibration, usize, usize)>,
    rays: Vec<[f64; 2]>,
    /// The rays of a new calibration while they are made, and its key.
    rays_next: Vec<[f64; 2]>,
    rays_next_key: Option<(CameraCalibration, usize, usize)>,
    rays_bytes: Vec<u8>,
    rays_buffer: Grown,
    grey: Grown,
    refcen: Grown,
    cost: Grown,
    sums: Grown,
    cand: Grown,
    out: Grown,
    camera: Option<wgpu::Buffer>,
    /// Per family: its uniform, tile bands and grid.
    params: Vec<wgpu::Buffer>,
    params_bytes: Vec<Vec<u8>>,
    tiles: Vec<Grown>,
    grids: Vec<Grown>,
    frag: FragmentLevel,
    grey_scratch: Vec<u8>,
}

/// One level's textures and parameter buffers of the fragment form.
#[derive(Default)]
struct FragmentLevel {
    grey: [Tex; 3],
    ref_lo: Tex,
    ref_hi: Tex,
    /// The plane atlases, four planes a texel: the views' warped samples and
    /// their seen bits; the views' census distances.
    warp: [Tex; 3],
    dist: [Tex; 2],
    cost: Tex,
    /// Per family: its parameters, grid and tile bands, and the atlas
    /// rectangles its passes draw: per plane group, the tiles whose band
    /// (`own`) or whose 3x3 neighbourhood's (`near`, the warp and the
    /// distances, which read a few pixels around) meets the group.
    params: Vec<GpuStorage>,
    grids: Vec<Tex>,
    bands: Vec<Tex>,
    near: Vec<Option<FragmentRects>>,
    own: Vec<Option<FragmentRects>>,
    /// Per family: the grid's host-mapped staging (rows 256-byte aligned,
    /// written in place; see [`super::mapped_uploads`]) and the rows written
    /// there that the next encode copies into the grid texture (0: none).
    grid_up: Vec<Option<GpuStorage>>,
    grid_rows: Vec<u32>,
}

/// The fragment form's box cost; both give the same values.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BoxKernel {
    /// A row-sum pass, then the box from the row sums: 2(2r+1) reads a
    /// pixel (the default, when the largest row sum fits a byte).
    #[default]
    Separable,
    /// One pass over the whole box: (2r+1)^2 reads.
    Full,
}

/// The aggregation's kernel; both give the same values.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SgmKernel {
    /// An invocation per line, the path values in private memory, no
    /// barrier: few invocations (a line each), each long; for small GPUs
    /// whose workgroup memory is general memory (V3D).
    Lines,
    /// A workgroup per line, an invocation per plane, the path values in
    /// workgroup memory and a barrier per pixel (7x faster than `Lines` on a
    /// desktop GPU). [`SgmKernel::for_device`] picks one per device.
    #[default]
    Lanes,
}

impl SgmKernel {
    /// The faster kernel on `gpu`, by its measured cost (the same values
    /// either way): `Lines` on V3D (CM5: 0.77 s against 2.86 s a keyframe)
    /// and on Mali (written, untested on a board: lavapipe, the closest
    /// small-GPU proxy, 0.61 s against 1.43 s), `Lanes` elsewhere (desktop:
    /// 5 ms against 36 ms).
    pub fn for_device(gpu: &GpuDevice) -> Self {
        match gpu.class() {
            GpuClass::V3d | GpuClass::Mali => Self::Lines,
            GpuClass::Other => Self::Lanes,
        }
    }
}

/// Where a submitted sweep is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SweepPoll {
    /// No sweep was submitted.
    Idle,
    /// The GPU is still at it.
    Pending,
    /// The depth can be taken ([`GpuSweep::take`]).
    Ready,
}

/// The stages of a sweep in flight. Between the two submissions the CPU
/// work the second one needs is cut by data: a family's bands (and the grid
/// nodes they need) a poll, then its f64 grid nodes in slices of
/// [`GRID_SLICE`] projected nodes a poll.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    /// The coarse pass and the fine census: waiting for the coarse depth.
    Bands,
    /// Family `f`'s bands from the coarse depth.
    Prep { f: usize },
    /// Family `f`'s grid nodes from flat node index `next` on.
    Grid { f: usize, next: usize },
    /// Family `f`'s second submission (the depth's readback after the last).
    Submit { f: usize },
    /// The fine sweep: waiting for the depth.
    Depth,
}

/// Grid nodes projected in f64 per poll between the submissions: about
/// 1 ms of the vision core on x86 (3 on an A76).
const GRID_SLICE: usize = 12_000;

/// Rows of rays unprojected per poll on a new calibration (f64; about
/// 1 ms of the vision core on x86 at 640 a row).
const RAY_ROWS: usize = 40;

/// The steps of a submission after [`GpuSweep::submit`] (which copies the
/// views), a poll each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StartStep {
    /// The fine level's rays from row `row` on (a new calibration only).
    Rays {
        row: usize,
    },
    /// View `view` halved for the coarse pass.
    Halve {
        view: usize,
    },
    /// A level's buffers and textures, one made a poll (the first sweep,
    /// or a new size).
    Alloc {
        level: usize,
    },
    /// The coarse pass's uploads; a family's bands and grid; its census's
    /// submission; its submission.
    Coarse,
    CoarseGrid {
        f: usize,
    },
    CoarseCensus,
    CoarseSubmit {
        f: usize,
    },
    /// The fine level's uploads; the fine census's submission and the
    /// coarse depth's readback.
    CensusPrep,
    Census,
}

/// A sweep being submitted.
struct Start {
    calibration: CameraCalibration,
    coarse: Option<CoarseToFine>,
    poses: Vec<Se3Transform>,
    normals: Vec<[f64; 3]>,
    views: usize,
    families: usize,
    width: usize,
    height: usize,
    coarse_size: (usize, usize),
    step: StartStep,
    tick: Instant,
}

/// A sweep in flight.
struct Job {
    stage: Stage,
    start: Instant,
    dims: Dims,
    calibration: CameraCalibration,
    poses: Vec<Se3Transform>,
    normals: Vec<[f64; 3]>,
    /// The readback of the coarse depth (none without a coarse pass), and
    /// its values once arrived.
    coarse: Readback,
    coarse_depth: Option<Vec<f32>>,
    /// Per family, the fine grid nodes its bands need.
    needed: Vec<Vec<bool>>,
    /// The family's grid so far (its upload).
    grid: Vec<u8>,
}

/// What the last sweep cost.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SweepCost {
    /// Submit of the first stage to the depth ready, milliseconds (seen by a
    /// poll, so an upper bound by the poll interval).
    pub gpu_ms: f64,
    /// The vision core's time in the sweep: the submits, the bands' handling
    /// with the f64 grid nodes, and the depth's copy out, milliseconds.
    pub cpu_ms: f64,
    /// Of `cpu_ms`, the f64 grid nodes.
    pub grid_ms: f64,
    /// Grid nodes projected in f64 (over the levels, views and families),
    /// and the nodes a full grid has.
    pub projected: usize,
    pub grid_nodes: usize,
    /// Polls from the submit to the depth (the ticks the sweep spans, with
    /// one poll per tick).
    pub polls: usize,
    /// The longest of the sweep's calls (submit, a poll, take): the most the
    /// sweep adds to one tick, milliseconds; and the submit's and the take's.
    pub max_call_ms: f64,
    pub submit_ms: f64,
    pub take_ms: f64,
    /// The second submissions' (a family each) longest encode, submit and
    /// readback start, ms.
    pub second_ms: [f64; 3],
    /// The longest poll step of each kind: a family's bands, a grid slice,
    /// a step of the submission (rays, coarse, census), ms.
    pub step_max_ms: [f64; 3],
}

/// GPU time per stage of a sweep (benches): timestamps at the start and the
/// end of each compute pass, labelled by stage, read back after the sweep.
/// A stage of fragment passes (the costs of the fragment form) is the gap
/// between the compute passes around it (the next pass reads its output,
/// so it starts after it). Needs the device's timestamp queries.
struct Profiler {
    set: wgpu::QuerySet,
    resolve: wgpu::Buffer,
    storage: GpuStorage,
    period_ns: f64,
    /// The stages of this sweep in order: a compute pass (its timestamp
    /// pair) or a gap.
    entries: Vec<(&'static str, Option<u32>)>,
    /// Timestamps written so far.
    written: u32,
    resolved: u32,
}

/// Most timestamps of one sweep.
const PROFILE_MARKS: u32 = 128;

impl Profiler {
    fn new(gpu: &GpuDevice) -> Result<Self, String> {
        if !gpu
            .device
            .features()
            .contains(wgpu::Features::TIMESTAMP_QUERY)
        {
            return Err("the device has no timestamp queries".into());
        }
        let set = gpu.device.create_query_set(&wgpu::QuerySetDescriptor {
            label: Some("eidos.sweep.profile"),
            ty: wgpu::QueryType::Timestamp,
            count: PROFILE_MARKS,
        });
        let resolve = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("eidos.sweep.profile"),
            size: u64::from(PROFILE_MARKS) * 8,
            usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        Ok(Self {
            set,
            resolve,
            storage: gpu.persistent("eidos.sweep.profile", u64::from(PROFILE_MARKS) * 8)?,
            period_ns: f64::from(gpu.queue.get_timestamp_period()),
            entries: Vec::new(),
            written: 0,
            resolved: 0,
        })
    }

    fn clear(&mut self) {
        self.entries.clear();
        self.written = 0;
        self.resolved = 0;
    }

    /// The timestamp writes of the next compute pass, of stage `label`.
    fn pass(&mut self, label: &'static str) -> Option<wgpu::ComputePassTimestampWrites<'_>> {
        if self.written + 2 > PROFILE_MARKS {
            return None;
        }
        let at = self.written;
        self.written += 2;
        self.entries.push((label, Some(at)));
        Some(wgpu::ComputePassTimestampWrites {
            query_set: &self.set,
            beginning_of_pass_write_index: Some(at),
            end_of_pass_write_index: Some(at + 1),
        })
    }

    /// A stage of passes that cannot be timed, between the compute passes.
    fn gap(&mut self, label: &'static str) {
        self.entries.push((label, None));
    }

    /// Resolves the timestamps of this submission into the readable buffer.
    fn resolve(&mut self, encoder: &mut wgpu::CommandEncoder) {
        let (from, to) = (self.resolved, self.written);
        if to > from {
            // Resolved at the start of the resolve buffer (its offset must be
            // 256-aligned), then copied to their place.
            encoder.resolve_query_set(&self.set, from..to, &self.resolve, 0);
            encoder.copy_buffer_to_buffer(
                &self.resolve,
                0,
                self.storage.buffer(),
                u64::from(from) * 8,
                u64::from(to - from) * 8,
            );
        }
        self.resolved = to;
        // A gap is timed between passes of one submission only.
        self.entries.push(("|", None));
    }

    /// The stages' GPU times, milliseconds, summed by label (blocks: benches).
    fn read(&mut self) -> Vec<(&'static str, f64)> {
        let mut bytes = vec![0u8; self.written as usize * 8];
        if bytes.is_empty() || self.storage.read_into(0, &mut bytes).is_err() {
            return Vec::new();
        }
        let ticks: Vec<u64> = bytes
            .as_chunks::<8>()
            .0
            .iter()
            .map(|b| u64::from_le_bytes(*b))
            .collect();
        let ms = |a: u64, b: u64| b.saturating_sub(a) as f64 * self.period_ns / 1e6;
        let mut out: Vec<(&'static str, f64)> = Vec::new();
        let mut add = |label: &'static str, v: f64| match out.iter_mut().find(|(l, _)| *l == label)
        {
            Some(entry) => entry.1 += v,
            None => out.push((label, v)),
        };
        for (i, &(label, at)) in self.entries.iter().enumerate() {
            if label == "|" {
                continue;
            }
            match at {
                Some(at) => add(label, ms(ticks[at as usize], ticks[at as usize + 1])),
                None => {
                    // From the end of the pass before to the start of the one after.
                    let before = self.entries[..i]
                        .iter()
                        .rev()
                        .take_while(|e| e.0 != "|")
                        .find_map(|e| e.1);
                    let after = self.entries[i + 1..]
                        .iter()
                        .take_while(|e| e.0 != "|")
                        .find_map(|e| e.1);
                    if let (Some(b), Some(a)) = (before, after) {
                        add(label, ms(ticks[b as usize + 1], ticks[a as usize]));
                    }
                }
            }
        }
        self.clear();
        out
    }
}

/// The plane sweep on the GPU, its kernels and buffers kept between sweeps.
pub struct GpuSweep {
    gpu: GpuDevice,
    config: PlaneSweepConfig,
    /// The compute kernels once built (`warm`).
    kernels: Option<Kernels>,
    warm: Warm,
    sgm_kernel: SgmKernel,
    /// A sweep being submitted (before its job).
    start: Option<Start>,
    /// The sweep in flight is the warm-up's blank one.
    dry: bool,
    /// The keyframe reference made from the camera's frame on the GPU
    /// (`frame_ref`; `EIDOS_GPU_FRAME_IMPORT=1`), whether this sweep uses
    /// it, and whether its copy into the reference texture is still to be
    /// encoded.
    #[cfg(target_os = "linux")]
    frame_ref: Option<super::frame_ref::FrameRef>,
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    ref_from_frame: bool,
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    ref_copy: bool,
    /// The fragment form's box cost (`EIDOS_GPU_BOX=full` for the one-pass
    /// box; the experiment log's round 8).
    box_kernel: BoxKernel,
    /// Planes a fragment cell holds: 4 (rgba8 atlases), or 16 packed a byte
    /// a plane in rgba32uint atlases (`EIDOS_GPU_PACK=16`; the experiment
    /// log's round 9; the same output).
    pack: usize,
    /// The line aggregation's pipelines per plane count (its source is
    /// specialised to it), made on first use.
    line_kernels: Vec<(
        usize,
        [wgpu::ComputePipeline; 4],
        Option<wgpu::ComputePipeline>,
    )>,
    /// The line aggregation's sums two labels a word as i16, with its own
    /// pick (`EIDOS_GPU_SUMS16=1`; the experiment log's round 10).
    sums16: bool,
    form: SweepForm,
    fragment: Option<FragmentKernels>,
    levels: [Level; 2],
    job: Option<Job>,
    readback: Readback,
    cost: SweepCost,
    profiler: Option<Profiler>,
    profile: Vec<(&'static str, f64)>,
    coarse_grey: Vec<Vec<u8>>,
    coarse_tmp: Vec<u8>,
    tight: Vec<Vec<u8>>,
}

impl GpuSweep {
    /// Why `config` with `views` neighbours cannot run on the GPU, if it
    /// cannot.
    pub fn supports(config: &PlaneSweepConfig, views: usize) -> Result<(), &'static str> {
        let warp = |m: CensusCost| m == CensusCost::Warp;
        if !warp(config.census_cost) || !config.slanted_cost.is_none_or(warp) {
            return Err("the GPU sweep takes warped census costs only");
        }
        if config.paths != Some(SgmPaths::Four) {
            return Err("the GPU sweep aggregates over four paths only");
        }
        if config.best_views < views {
            return Err("the GPU sweep keeps every view (best_views at least the views)");
        }
        if config.planes < 3 || config.planes > MAX_GPU_PLANES {
            return Err("the GPU sweep takes 3 to 512 planes");
        }
        if views == 0 || views > MAX_GPU_VIEWS {
            return Err("the GPU sweep takes 1 or 2 views");
        }
        if !(1..=3).contains(&config.census_radius) || config.cost_radius > 2 {
            return Err("the GPU sweep takes census radius 1 to 3 and cost radius 0 to 2");
        }
        if config.grid_step == 0 || config.plane_step == 0 {
            return Err("the GPU sweep needs positive grid and plane steps");
        }
        Ok(())
    }

    /// The sweep of `config` on `gpu`, its per-pixel stages in `form`, its
    /// GPU state built.
    pub fn new(gpu: &GpuDevice, config: PlaneSweepConfig, form: SweepForm) -> Result<Self, String> {
        let mut sweep = Self::deferred(gpu, config, form);
        sweep.finish_warm()?;
        Ok(sweep)
    }

    /// [`new`](Self::new) with the fragment form's atlases holding `pack`
    /// planes a cell (4, or 16 packed; tests compare them, the same values).
    #[doc(hidden)]
    pub fn new_packed(
        gpu: &GpuDevice,
        config: PlaneSweepConfig,
        form: SweepForm,
        pack: usize,
    ) -> Result<Self, String> {
        let mut sweep = Self::deferred(gpu, config, form);
        let bits = census_bits(config.census_radius);
        if pack == 16
            && form == SweepForm::Fragment
            && bits * (2 * config.cost_radius as u32 + 1) <= 255
        {
            sweep.pack = 16;
        }
        sweep.finish_warm()?;
        Ok(sweep)
    }

    /// [`new`](Self::new) of a variant the probe tries.
    pub(crate) fn with_variant(
        gpu: &GpuDevice,
        config: PlaneSweepConfig,
        variant: super::probe::GpuVariant,
    ) -> Result<Self, String> {
        let mut sweep = Self::new_packed(gpu, config, variant.form, variant.pack)?;
        sweep.set_sgm_kernel(variant.sgm);
        Ok(sweep)
    }

    /// [`deferred`](Self::deferred) of the variant the probe picked.
    pub(crate) fn deferred_variant(
        gpu: &GpuDevice,
        config: PlaneSweepConfig,
        variant: super::probe::GpuVariant,
    ) -> Self {
        let mut sweep = Self::deferred(gpu, config, variant.form);
        let bits = census_bits(config.census_radius);
        if variant.pack == 16
            && variant.form == SweepForm::Fragment
            && bits * (2 * config.cost_radius as u32 + 1) <= 255
        {
            sweep.pack = 16;
        }
        sweep.set_sgm_kernel(variant.sgm);
        sweep
    }

    /// The sweep, its GPU state (pipelines, the line aggregation's for the
    /// sweep's plane counts, the rays and the level buffers) built by
    /// [`warm`](Self::warm) a piece a call, or at the first submit.
    pub fn deferred(gpu: &GpuDevice, config: PlaneSweepConfig, form: SweepForm) -> Self {
        Self {
            gpu: gpu.clone(),
            config,
            kernels: None,
            warm: Warm::default(),
            sgm_kernel: SgmKernel::for_device(gpu),
            start: None,
            dry: false,
            #[cfg(target_os = "linux")]
            frame_ref: None,
            ref_from_frame: false,
            ref_copy: false,
            pack: {
                let bits = census_bits(config.census_radius);
                let fits = bits * (2 * config.cost_radius as u32 + 1) <= 255;
                if form == SweepForm::Fragment
                    && fits
                    && std::env::var("EIDOS_GPU_PACK").is_ok_and(|v| v == "16")
                {
                    16
                } else {
                    4
                }
            },
            box_kernel: if std::env::var("EIDOS_GPU_BOX").is_ok_and(|v| v == "full") {
                BoxKernel::Full
            } else {
                BoxKernel::Separable
            },
            line_kernels: Vec::new(),
            sums16: std::env::var("EIDOS_GPU_SUMS16").is_ok_and(|v| v == "1")
                && 4 * (u32::from(config.p2) + 255) < 32768,
            form,
            fragment: None,
            levels: Default::default(),
            job: None,
            readback: Readback::new(),
            cost: SweepCost::default(),
            profiler: None,
            profile: Vec::new(),
            coarse_grey: Vec::new(),
            coarse_tmp: Vec::new(),
            tight: Vec::new(),
        }
    }

    /// Whether the pipelines are built.
    fn built(&self) -> bool {
        self.kernels.is_some() && (self.form == SweepForm::Compute || self.fragment.is_some())
    }

    /// Builds the pipelines a piece a call until they are all there.
    fn finish_warm(&mut self) -> Result<(), String> {
        while !self.built() {
            self.warm_pipelines()?;
        }
        Ok(())
    }

    /// One piece of the pipelines: the compute module, a compute pipeline,
    /// or a fragment pass. False when they are all built.
    fn warm_pipelines(&mut self) -> Result<bool, String> {
        if self.kernels.is_none() {
            match &self.warm.module {
                None => {
                    let source = format!("{SWEEP}\n{GREY_BUFFER}");
                    self.warm.module = Some(self.gpu.module_checked("eidos.sweep", &source)?);
                }
                Some(module) => {
                    let entry = COMPUTE_ENTRIES[self.warm.compute.len()];
                    let pipeline = self.gpu.pipeline_from("eidos.sweep", module, entry)?;
                    self.warm.compute.push(pipeline);
                    if self.warm.compute.len() == COMPUTE_ENTRIES.len() {
                        self.kernels = Some(Kernels::from_pipelines(std::mem::take(
                            &mut self.warm.compute,
                        )));
                        self.warm.module = None;
                    }
                }
            }
            return Ok(true);
        }
        if self.form == SweepForm::Fragment && self.fragment.is_none() {
            let pass = FragmentKernels::pass(&self.gpu, self.warm.passes.len(), self.pack)?;
            self.warm.passes.push(pass);
            let count = if self.pack == 16 {
                FragmentKernels::PACKED_PASSES
            } else {
                FragmentKernels::PASSES
            };
            if self.warm.passes.len() == count {
                self.fragment = Some(FragmentKernels::from_passes(
                    std::mem::take(&mut self.warm.passes),
                    self.pack,
                ));
            }
            return Ok(true);
        }
        Ok(false)
    }

    /// One piece of the line aggregation's pipelines for `planes` planes
    /// (with that kernel); false once they are there.
    fn warm_lines(&mut self, planes: usize) -> Result<bool, String> {
        if self.sgm_kernel != SgmKernel::Lines
            || self.line_kernels.iter().any(|(p, _, _)| *p == planes)
        {
            return Ok(false);
        }
        let sums16 = self.sums16 && planes.is_multiple_of(2);
        let count = if sums16 { 5 } else { 4 };
        const ENTRIES: [&str; 5] = [
            "sgm_line_left",
            "sgm_line_right",
            "sgm_line_down",
            "sgm_line_up",
            "pick",
        ];
        match &mut self.warm.line {
            Some((p, module, pipelines)) if *p == planes => {
                let entry = ENTRIES[pipelines.len()];
                pipelines.push(self.gpu.pipeline_from("eidos.sweep", module, entry)?);
                if pipelines.len() == count {
                    let (_, _, mut pipelines) = self.warm.line.take().expect("matched");
                    let pick = if sums16 { pipelines.pop() } else { None };
                    let kernels: [wgpu::ComputePipeline; 4] =
                        pipelines.try_into().map_err(|_| "four line pipelines")?;
                    self.line_kernels.push((planes, kernels, pick));
                }
            }
            _ => {
                let source = format!("{SWEEP}\n{GREY_BUFFER}")
                    .replace(
                        "const LINE_LABELS: u32 = 512u;",
                        &format!("const LINE_LABELS: u32 = {planes}u;"),
                    )
                    .replace(
                        "const SUMS16: bool = false;",
                        &format!("const SUMS16: bool = {sums16};"),
                    );
                let module = self.gpu.module_checked("eidos.sweep.lines", &source)?;
                self.warm.line = Some((planes, module, Vec::new()));
            }
        }
        Ok(true)
    }

    /// One piece of the GPU state a sweep of `width` x `height` views
    /// (coarse-to-fine by `coarse`) of `calibration` needs, built ahead of
    /// the first keyframe (call it on idle ticks): a pipeline, a slice of
    /// the rays, or one of the fine level's buffers. False once there is
    /// nothing left, when the first submit has nothing to build.
    pub fn warm(
        &mut self,
        calibration: &CameraCalibration,
        width: usize,
        height: usize,
        coarse: Option<CoarseToFine>,
    ) -> Result<bool, String> {
        let tick = Instant::now();
        let built = self.kernels.is_some() as u8 + self.fragment.is_some() as u8;
        let result = self.warm_inner(calibration, width, height, coarse);
        super::trace(
            &format_args!(
                "sweep warm (built {built}, lines {}, rays {}, readbacks {}, dry {})",
                self.line_kernels.len(),
                self.levels[1].rays_key.is_some(),
                self.warm.readbacks,
                self.dry
            ),
            tick,
        );
        result
    }

    fn warm_inner(
        &mut self,
        calibration: &CameraCalibration,
        width: usize,
        height: usize,
        coarse: Option<CoarseToFine>,
    ) -> Result<bool, String> {
        if self.dry {
            // The blank sweep in flight: moved along, taken once done.
            if self.poll_inner()? == SweepPoll::Ready {
                let mut map = DepthMap::new();
                if let Some(result) = self.take(&mut map) {
                    result?;
                }
                self.dry = false;
                self.warm.dry_done = true;
            }
            return Ok(true);
        }
        if self.start.is_some() || self.job.is_some() {
            return Ok(false);
        }
        if !self.warm.submitted {
            // A first submission, on its own (a driver's first one is slow).
            let encoder = self.gpu.device.create_command_encoder(&Default::default());
            self.gpu.queue.submit([encoder.finish()]);
            super::timeline(&format_args!("sweep submit (sweep.rs:1190)"));
            self.warm.submitted = true;
            return Ok(true);
        }
        if self.warm_pipelines()? || self.warm_lines(self.config.planes)? {
            return Ok(true);
        }
        if let Some(c) = coarse
            && self.warm_lines(plan::coarse_config(&self.config, c).planes)?
        {
            return Ok(true);
        }
        // The rays, 40 rows a call.
        let key = (*calibration, width, height);
        let level = &mut self.levels[1];
        if level.rays_key != Some(key) {
            if level.rays_next_key != Some(key) {
                level.rays_next.clear();
                level.rays_next.reserve(width * height);
                level.rays_next_key = Some(key);
            }
            let row = level.rays_next.len() / width.max(1);
            let end = (row + RAY_ROWS).min(height);
            push_rays(&mut level.rays_next, calibration, width, row..end);
            if end == height {
                self.finish_rays(key)?;
            }
            return Ok(true);
        }
        let max_texture = self.gpu.limits.max_texture_dimension_2d as usize;
        // The levels as a sweep of the most views and the families of a
        // level camera (a later sweep makes what differs).
        let families = plan::family_normals(&self.config, eidos_calibration::se3_identity()).1;
        let mut coarse_size = (1, 1);
        if let Some(c) = coarse {
            match self.warm.coarse_size {
                Some((size, coarse)) if size == (width, height) => coarse_size = coarse,
                _ => {
                    // The coarse size as the halving makes it (a blank view).
                    let blank = vec![0u8; width * height];
                    let image = BorrowedLuma::tight_grey(&blank, width, height)
                        .map_err(|e| format!("{e:?}"))?;
                    let mut out = Vec::new();
                    let size = plan::halve_into(image, c.halvings, &mut self.coarse_tmp, &mut out)
                        .map_err(|e| format!("{e:?}"))?;
                    self.warm.coarse_size = Some(((width, height), size));
                    return Ok(true);
                }
            }
            let dims = Dims::new(
                coarse_size,
                plan::coarse_config(&self.config, c),
                MAX_GPU_VIEWS,
                families,
                None,
                (1, 1),
                max_texture,
                self.pack,
            );
            if self.alloc_step(0, &dims)? {
                return Ok(true);
            }
        }
        let dims = Dims::new(
            (width, height),
            self.config,
            MAX_GPU_VIEWS,
            families,
            coarse.map(|c| c.band),
            coarse_size,
            max_texture,
            self.pack,
        );
        if self.alloc_step(1, &dims)? {
            return Ok(true);
        }
        // Each level's depth read back once, so its staging buffer (a first
        // map of its memory) is made now rather than in a keyframe's tick.
        let levels = if coarse.is_some() { 2 } else { 1 };
        if self.warm.readbacks < levels {
            let index = if coarse.is_some() {
                self.warm.readbacks
            } else {
                1
            };
            match self.warm.readback.as_mut() {
                None => {
                    let mut readback = Readback::new();
                    readback.start(self.levels[index].out.storage()?, 4)?;
                    self.warm.readback = Some(readback);
                }
                Some(readback) => {
                    if matches!(readback.poll(), ReadState::Ready | ReadState::Failed) {
                        self.warm.readback = None;
                        self.warm.readbacks += 1;
                    }
                }
            }
            return Ok(true);
        }
        // A whole sweep of blank views, once, its steps on idle ticks: every
        // first use (bindings, render passes, the shader variants a driver
        // makes at a first draw, staging) before a keyframe's. A keyframe's
        // submit abandons it.
        if !self.warm.dry_done && super::warm_dry() {
            let blank = vec![128u8; width * height];
            let view = |x: f64| -> Result<SweepView<'_>, String> {
                let mut pose = eidos_calibration::se3_identity();
                pose.translation.x = x;
                Ok(SweepView {
                    image: BorrowedLuma::tight_grey(&blank, width, height)
                        .map_err(|e| format!("{e:?}"))?,
                    reference_from_camera: pose,
                })
            };
            let neighbours: Vec<SweepView<'_>> = (1..=MAX_GPU_VIEWS)
                .map(|i| view(0.05 * i as f64))
                .collect::<Result<_, _>>()?;
            let calibration = *calibration;
            self.submit(&calibration, view(0.0)?, &neighbours, coarse)?;
            self.dry = true;
            return Ok(true);
        }
        Ok(false)
    }

    /// The fine level's rays made (`rays_next` whole): uploaded for `key`.
    fn finish_rays(&mut self, key: (CameraCalibration, usize, usize)) -> Result<(), String> {
        let n = key.1 * key.2;
        let level = &mut self.levels[1];
        let rays_buffer = level
            .rays_buffer
            .get(&self.gpu, "eidos.sweep.rays", (n * 8) as u64)?;
        std::mem::swap(&mut level.rays, &mut level.rays_next);
        level.rays_next.clear();
        level.rays_next_key = None;
        level.rays_bytes.clear();
        for r in &level.rays {
            let (x, y) = if r[0].is_finite() && r[1].is_finite() {
                (r[0] as f32, r[1] as f32)
            } else {
                (INVALID, INVALID)
            };
            level.rays_bytes.extend_from_slice(&x.to_le_bytes());
            level.rays_bytes.extend_from_slice(&y.to_le_bytes());
        }
        let audit_t0 = std::time::Instant::now();
        self.gpu
            .queue
            .write_buffer(&rays_buffer, 0, &level.rays_bytes);
        super::audit::copied(
            super::audit::CopyKind::WriteBuffer,
            concat!(file!(), ":", line!()),
            (level.rays_bytes.len()) as u64,
            Some(audit_t0),
        );
        level.rays_key = Some(key);
        Ok(())
    }

    pub fn config(&self) -> &PlaneSweepConfig {
        &self.config
    }

    /// The line aggregation's packed i16 sums (tests compare them; the same
    /// values). Set before the first sweep.
    #[doc(hidden)]
    pub fn set_sums16(&mut self, on: bool) {
        self.sums16 = on && 4 * (u32::from(self.config.p2) + 255) < 32768;
        self.line_kernels.clear();
    }

    /// The fragment form's box cost (tests compare them; the same values).
    pub fn set_box_kernel(&mut self, kernel: BoxKernel) {
        self.box_kernel = kernel;
    }

    /// The aggregation's kernel (benches compare them; the same values).
    pub fn set_sgm_kernel(&mut self, kernel: SgmKernel) {
        self.sgm_kernel = kernel;
    }

    pub fn sgm_kernel(&self) -> SgmKernel {
        self.sgm_kernel
    }

    /// The line aggregation's pipelines for `planes` planes, made on first
    /// use.
    fn ensure_line_kernels(&mut self, planes: usize) -> Result<(), String> {
        while self.warm_lines(planes)? {}
        Ok(())
    }

    /// The form of the per-pixel stages.
    pub fn form(&self) -> SweepForm {
        self.form
    }

    /// The device it runs on.
    pub fn device(&self) -> &GpuDevice {
        &self.gpu
    }

    /// Submit to depth of the last sweep, milliseconds.
    pub fn gpu_ms(&self) -> f64 {
        self.cost.gpu_ms
    }

    /// What the last sweep cost (the GPU's time and the vision core's).
    pub fn cost(&self) -> SweepCost {
        self.cost
    }

    /// Times each stage of the next sweeps on the GPU (timestamp queries;
    /// an error without them). Benches only: the times are read back with a
    /// wait when the depth is taken ([`profile`](Self::profile)).
    pub fn set_profile(&mut self, on: bool) -> Result<(), String> {
        self.profiler = if on {
            Some(Profiler::new(&self.gpu)?)
        } else {
            None
        };
        Ok(())
    }

    /// The GPU time of each stage of the last sweep taken, milliseconds
    /// (with [`set_profile`](Self::set_profile)): `coarse`, `census`, and
    /// per plane family `costs`, `aggregate` and `pick`, summed, then
    /// `output`.
    pub fn profile(&self) -> &[(&'static str, f64)] {
        &self.profile
    }

    /// Whether a sweep is in flight (submitted, its depth not taken).
    pub fn is_pending(&self) -> bool {
        (self.job.is_some() || self.start.is_some()) && !self.dry
    }

    /// Submits the sweep of `reference` from `neighbours` (images of the
    /// camera `calibration` describes, at its resolution), coarse-to-fine
    /// when `coarse` is given, as [`PlaneSweep::begin`] would run it. Nothing
    /// waits; [`poll`](Self::poll) moves it along and [`take`](Self::take)
    /// gets the depth.
    ///
    /// [`PlaneSweep::begin`]: eidos_depth::PlaneSweep::begin
    pub fn submit(
        &mut self,
        calibration: &CameraCalibration,
        reference: SweepView<'_>,
        neighbours: &[SweepView<'_>],
        coarse: Option<CoarseToFine>,
    ) -> Result<(), String> {
        let tick = Instant::now();
        super::timeline(&"sweep keyframe submit");
        if self.dry {
            // The warm-up's blank sweep gives way (its GPU work, queued
            // before this one's, runs out harmlessly).
            self.job = None;
            self.start = None;
            self.readback = Readback::new();
            self.dry = false;
            // Once only: a warm-up never starts it again.
            self.warm.dry_done = true;
        }
        if self.job.is_some() || self.start.is_some() {
            return Err("a GPU sweep is already in flight".into());
        }
        // Pipelines not built yet by `warm`, all at once.
        self.finish_warm()?;
        Self::supports(&self.config, neighbours.len()).map_err(str::to_string)?;
        let (width, height) = (reference.image.width(), reference.image.height());
        if width < 4 || height < 4 {
            return Err("GPU sweep image too small".into());
        }
        if neighbours
            .iter()
            .any(|n| n.image.width() != width || n.image.height() != height)
        {
            return Err("plane sweep views differ in size".into());
        }
        self.cost = SweepCost::default();
        // Tight copies of the views (the images may be strided).
        let mut tight = std::mem::take(&mut self.tight);
        tight.resize_with(neighbours.len() + 1, Vec::new);
        for (out, image) in tight
            .iter_mut()
            .zip(std::iter::once(reference.image).chain(neighbours.iter().map(|n| n.image)))
        {
            out.clear();
            for y in 0..image.height() {
                out.extend_from_slice(image.line(y));
            }
        }
        let poses: Vec<Se3Transform> = neighbours
            .iter()
            .map(|n| {
                se3_compose(
                    se3_inverse(n.reference_from_camera),
                    reference.reference_from_camera,
                )
            })
            .collect();
        let (all_normals, families) =
            plan::family_normals(&self.config, reference.reference_from_camera);
        let normals = all_normals[..families].to_vec();
        let views = neighbours.len();
        // The rest runs a step a poll, cut by data: the rays (on a new
        // calibration, a slice of rows a poll), the coarse pass's
        // submission, the fine census's.
        self.tight = tight;
        self.start = Some(Start {
            calibration: *calibration,
            coarse,
            poses,
            normals,
            views,
            families,
            width,
            height,
            coarse_size: (0, 0),
            step: StartStep::Rays { row: 0 },
            tick,
        });
        self.cost.submit_ms = tick.elapsed().as_secs_f64() * 1e3;
        self.charge(tick);
        Ok(())
    }

    /// A level's dimensions for the sweep being submitted (the coarse
    /// level's once its views are halved).
    fn start_dims(&self, start: &Start, index: usize) -> Dims {
        let max_texture = self.gpu.limits.max_texture_dimension_2d as usize;
        match (index, start.coarse) {
            (0, Some(c)) => Dims::new(
                start.coarse_size,
                plan::coarse_config(&self.config, c),
                start.views,
                start.families,
                None,
                (1, 1),
                max_texture,
                self.pack,
            ),
            _ => Dims::new(
                (start.width, start.height),
                self.config,
                start.views,
                start.families,
                start.coarse.map(|c| c.band),
                start.coarse_size,
                max_texture,
                self.pack,
            ),
        }
    }

    /// Makes at most one of a level's missing buffers or textures (the
    /// large ones `prepare` would make all at once); false when none is.
    fn alloc_step(&mut self, index: usize, dims: &Dims) -> Result<bool, String> {
        if index == 0 && dims.w == 0 {
            return Ok(false);
        }
        let gpu = self.gpu.clone();
        let fragment = self.form == SweepForm::Fragment;
        // The frame import's kernel and output (fine level, fragment form).
        #[cfg(target_os = "linux")]
        if index == 1 && fragment && self.frame_ref.is_none() {
            self.frame_ref = Some(super::frame_ref::FrameRef::new(&gpu, (dims.w, dims.h))?);
            return Ok(true);
        }
        let n = dims.pixels();
        let level = &mut self.levels[index];
        let cost_bytes = if fragment {
            dims.atlas_rows * dims.h * dims.cost_row * 4
        } else {
            dims.planes * dims.h * dims.row_words * 4
        };
        let buffers: [(&mut Grown, &str, usize); 6] = [
            (&mut level.rays_buffer, "eidos.sweep.rays", n * 8),
            (&mut level.refcen, "eidos.sweep.refcen", n * 8),
            (&mut level.cost, "eidos.sweep.cost", cost_bytes),
            (&mut level.sums, "eidos.sweep.sums", n * dims.planes * 4),
            (&mut level.cand, "eidos.sweep.cand", n * 16),
            (&mut level.out, "eidos.sweep.out", 3 * n * 4),
        ];
        for (buffer, label, size) in buffers {
            if buffer.needs(size as u64) {
                let tick = Instant::now();
                let b = buffer.get(&gpu, label, size as u64)?;
                super::trace(
                    &format_args!("alloc level {index} {label} {size} B: create"),
                    tick,
                );
                let tick = Instant::now();
                super::touch_buffer(&gpu, &b);
                super::trace(
                    &format_args!("alloc level {index} {label} {size} B: first use"),
                    tick,
                );
                return Ok(true);
            }
        }
        // The camera's uniform (its size is fixed: `16 + 4 * 48` floats).
        if level.camera.is_none() {
            level.camera = Some(gpu.uniform("eidos.sweep.camera", ((16 + 4 * 48) * 4) as u64));
            return Ok(true);
        }
        // Per family: the parameters and the tile bands (and the compute
        // form's grid).
        if level.params.len() < dims.families {
            level.params.push(gpu.uniform("eidos.sweep.level", 144));
            return Ok(true);
        }
        while level.tiles.len() < dims.families {
            level.tiles.push(Grown::default());
            level.grids.push(Grown::default());
        }
        for f in 0..dims.families {
            if level.tiles[f].needs(dims.tiles_bytes() as u64) {
                level.tiles[f].get(&gpu, "eidos.sweep.tiles", dims.tiles_bytes() as u64)?;
                return Ok(true);
            }
            if !fragment && level.grids[f].needs((dims.grid_len() * 8) as u64) {
                level.grids[f].get(&gpu, "eidos.sweep.grids", (dims.grid_len() * 8) as u64)?;
                return Ok(true);
            }
        }
        if fragment {
            use wgpu::TextureFormat::{R8Unorm, Rg32Float, Rgba8Unorm};
            let fl = &mut level.frag;
            for t in &mut fl.grey {
                if t.needs((dims.w, dims.h), R8Unorm) {
                    t.get(&gpu, "eidos.sweep.grey", (dims.w, dims.h), R8Unorm)?;
                    return Ok(true);
                }
            }
            if fl.params.len() < dims.families {
                fl.params.push(gpu.persistent("eidos.sweep.level", 144)?);
                fl.grids.push(Tex::default());
                fl.bands.push(Tex::default());
                fl.near.push(None);
                fl.own.push(None);
                fl.grid_up.push(None);
                fl.grid_rows.push(0);
                return Ok(true);
            }
            let grid = (dims.gx, dims.gy * dims.controls * dims.views);
            for f in 0..dims.families {
                if fl.grids[f].needs_min(grid, Rg32Float) {
                    fl.grids[f].get_min(&gpu, "eidos.sweep.grids", grid, Rg32Float)?;
                    return Ok(true);
                }
                let staging = (grid_pitch(grid.0) * grid.1) as u64;
                if super::mapped_uploads()
                    && fl.grid_up[f].as_ref().is_none_or(|s| s.size() < staging)
                {
                    fl.grid_up[f] = super::audit::create(
                        &gpu,
                        "storage (host-mapped)",
                        "eidos.sweep.grids.up",
                        staging,
                        || {
                            GpuStorage::new_host_mapped(
                                &gpu.context,
                                staging,
                                Some("eidos.sweep.grids.up"),
                            )
                        },
                    )
                    .ok();
                    // Without host-mapped memory the grids go through the
                    // queue (`write_rows`).
                    if fl.grid_up[f].is_some() {
                        return Ok(true);
                    }
                }
                if fl.bands[f].needs((dims.tiles_x, dims.tiles_y), Rg32Float) {
                    fl.bands[f].get(
                        &gpu,
                        "eidos.sweep.bands",
                        (dims.tiles_x, dims.tiles_y),
                        Rg32Float,
                    )?;
                    return Ok(true);
                }
                // The band rects at their most (every tile, every plane
                // group), so no keyframe grows them.
                let most = (dims.tiles_x * dims.tiles_y * dims.planes.div_ceil(dims.group))
                    .next_power_of_two();
                for slot in [&mut fl.near[f], &mut fl.own[f]] {
                    if slot.as_ref().is_none_or(|r| r.capacity() < most) {
                        *slot = Some(
                            super::audit::create(
                                &gpu,
                                "rects",
                                "sweep rects",
                                most as u64 * 16,
                                || FragmentRects::new(&gpu.context, most),
                            )
                            .map_err(|e| format!("GPU sweep rects: {e}"))?,
                        );
                        return Ok(true);
                    }
                }
            }
            let atlas = dims.atlas();
            let mut textures: Vec<(&mut Tex, &str, (usize, usize))> = vec![
                (&mut fl.ref_lo, "eidos.sweep.ref_lo", (dims.w, dims.h)),
                (&mut fl.ref_hi, "eidos.sweep.ref_hi", (dims.w, dims.h)),
                (&mut fl.cost, "eidos.sweep.cost", atlas),
            ];
            for t in fl.warp.iter_mut().chain(fl.dist.iter_mut()) {
                textures.push((t, "eidos.sweep.plane", atlas));
            }
            for (t, label, size) in textures {
                let format = if size == atlas && dims.group == 16 {
                    wgpu::TextureFormat::Rgba32Uint
                } else {
                    Rgba8Unorm
                };
                if t.needs(size, format) {
                    let tick = Instant::now();
                    let texture = t.get(&gpu, label, size, format)?;
                    super::trace(
                        &format_args!("alloc level {index} {label} {size:?} {format:?}: create"),
                        tick,
                    );
                    let tick = Instant::now();
                    super::touch_texture(&gpu, texture);
                    super::trace(
                        &format_args!("alloc level {index} {label} {size:?} {format:?}: first use"),
                        tick,
                    );
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// One step of the submission (see [`StartStep`]).
    fn start_step(&mut self) -> Result<(), String> {
        let mut start = self.start.take().ok_or("no GPU sweep starting")?;
        let tick = Instant::now();
        let step = start.step;
        let result = self.start_stage(&mut start);
        super::trace(&format_args!("sweep start {step:?}"), tick);
        let ms = tick.elapsed().as_secs_f64() * 1e3;

        self.cost.step_max_ms[2] = self.cost.step_max_ms[2].max(ms);
        if result.is_ok() && self.job.is_none() {
            self.start = Some(start);
        }
        result
    }

    fn start_stage(&mut self, start: &mut Start) -> Result<(), String> {
        let (width, height) = (start.width, start.height);
        match start.step {
            StartStep::Rays { row } => {
                // The fine level's rays, as `plan::rays` makes them, rows at a
                // time (the CPU sweep's f64 unprojection; once a calibration).
                let key = (start.calibration, width, height);
                let level = &mut self.levels[1];
                if level.rays_key == Some(key) {
                    start.step = StartStep::Halve { view: 0 };
                    return self.start_stage(start);
                }
                // Rows the idle-tick warm-up made already count.
                let row = if level.rays_next_key == Some(key) {
                    row.max(level.rays_next.len() / width.max(1))
                } else {
                    level.rays_next.clear();
                    level.rays_next.reserve(width * height);
                    level.rays_next_key = Some(key);
                    0
                };
                let end = (row + RAY_ROWS).min(height);
                push_rays(&mut level.rays_next, &start.calibration, width, row..end);
                if end < height {
                    start.step = StartStep::Rays { row: end };
                    return Ok(());
                }
                self.finish_rays(key)?;
                start.step = StartStep::Halve { view: 0 };
            }
            StartStep::Halve { view } => {
                let Some(c) = start.coarse else {
                    start.step = StartStep::Alloc { level: 1 };
                    return Ok(());
                };
                // One view halved a poll.
                self.coarse_grey.resize_with(self.tight.len(), Vec::new);
                let image = BorrowedLuma::tight_grey(&self.tight[view], width, height)
                    .map_err(|e| format!("{e:?}"))?;
                let size = plan::halve_into(
                    image,
                    c.halvings,
                    &mut self.coarse_tmp,
                    &mut self.coarse_grey[view],
                )
                .map_err(|e| format!("{e:?}"))?;
                if size.0 < 4 || size.1 < 4 {
                    return Err("coarse-to-fine GPU sweep image too small".into());
                }
                start.coarse_size = size;
                start.step = if view + 1 < self.tight.len() {
                    StartStep::Halve { view: view + 1 }
                } else {
                    StartStep::Alloc { level: 0 }
                };
            }
            StartStep::Alloc { level } => {
                let dims = self.start_dims(start, level);
                if !self.alloc_step(level, &dims)? {
                    start.step = if level == 0 {
                        StartStep::Alloc { level: 1 }
                    } else {
                        StartStep::Coarse
                    };
                    // The next level's (cheap when it has all): no heavier
                    // step in the same poll.
                    if level == 0 {
                        return self.start_stage(start);
                    }
                }
            }
            StartStep::Coarse => {
                let Some(c) = start.coarse else {
                    start.step = StartStep::CensusPrep;
                    return self.start_stage(start);
                };
                // The coarse level's uploads and parameters.
                let coarse_calibration = coarse_calibration(&start.calibration, c);
                let coarse_grey = std::mem::take(&mut self.coarse_grey);
                let dims = self.start_dims(start, 0);
                let images: Vec<&[u8]> = coarse_grey.iter().map(Vec::as_slice).collect();
                let (poses, normals) = (start.poses.clone(), start.normals.clone());
                let prepared =
                    self.prepare(0, &dims, &coarse_calibration, &images, &poses, &normals);
                self.coarse_grey = coarse_grey;
                prepared?;
                if let Some(p) = self.profiler.as_mut() {
                    p.clear();
                }
                start.step = StartStep::CoarseGrid { f: 0 };
            }
            StartStep::CoarseGrid { f } => {
                // A family's bands and grid: the coarse pass searches every
                // plane, and its grid is small: every node.
                let c = start.coarse.ok_or("no coarse pass")?;
                let coarse_calibration = coarse_calibration(&start.calibration, c);
                let dims = self.start_dims(start, 0);
                self.bands(0, f, &dims, None, &start.normals[f])?;
                let normal = [start.normals[f]];
                let poses = start.poses.clone();
                self.grid_family(0, f, &dims, &coarse_calibration, &poses, &normal, None)?;
                start.step = if f + 1 < start.families {
                    StartStep::CoarseGrid { f: f + 1 }
                } else {
                    StartStep::CoarseCensus
                };
            }
            StartStep::CoarseCensus => {
                let dims = self.start_dims(start, 0);
                let mut encoder =
                    self.gpu
                        .device
                        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                            label: Some("eidos.sweep.coarse_census"),
                        });
                let mut profiler = self.profiler.take();
                let result = self.encode_first(&mut encoder, 0, &dims, profiler.as_mut(), "coarse");
                if let Some(p) = profiler.as_mut() {
                    p.resolve(&mut encoder);
                }
                self.profiler = profiler;
                result?;
                self.gpu.queue.submit([encoder.finish()]);
                super::timeline(&format_args!("sweep submit (sweep.rs:1811)"));
                start.step = StartStep::CoarseSubmit { f: 0 };
            }
            StartStep::CoarseSubmit { f } => {
                let dims = self.start_dims(start, 0);
                self.ensure_line_kernels(dims.planes)?;
                let mut encoder =
                    self.gpu
                        .device
                        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                            label: Some("eidos.sweep.coarse"),
                        });
                let mut profiler = self.profiler.take();
                let result =
                    self.encode_second(&mut encoder, 0, &dims, profiler.as_mut(), true, f..f + 1);
                if let Some(p) = profiler.as_mut() {
                    p.resolve(&mut encoder);
                }
                self.profiler = profiler;
                result?;
                self.gpu.queue.submit([encoder.finish()]);
                super::timeline(&format_args!("sweep submit (sweep.rs:1831)"));
                start.step = if f + 1 < start.families {
                    StartStep::CoarseSubmit { f: f + 1 }
                } else {
                    StartStep::CensusPrep
                };
            }
            StartStep::CensusPrep => {
                let dims = self.start_dims(start, 1);
                let tight = std::mem::take(&mut self.tight);
                let images: Vec<&[u8]> = tight.iter().map(Vec::as_slice).collect();
                let (poses, normals) = (start.poses.clone(), start.normals.clone());
                let prepared =
                    self.prepare(1, &dims, &start.calibration, &images, &poses, &normals);
                self.tight = tight;
                prepared?;
                start.step = StartStep::Census;
            }
            StartStep::Census => {
                let dims = self.start_dims(start, 1);
                let (poses, normals) = (start.poses.clone(), start.normals.clone());
                if start.coarse.is_none()
                    && let Some(p) = self.profiler.as_mut()
                {
                    p.clear();
                }
                let mut encoder =
                    self.gpu
                        .device
                        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                            label: Some("eidos.sweep.census"),
                        });
                let mut profiler = self.profiler.take();
                let result = self.encode_first(&mut encoder, 1, &dims, profiler.as_mut(), "census");
                if let Some(p) = profiler.as_mut() {
                    p.resolve(&mut encoder);
                }
                self.profiler = profiler;
                result?;
                self.gpu.queue.submit([encoder.finish()]);
                super::timeline(&format_args!("sweep submit (sweep.rs:1870)"));
                // The coarse depth, read back for the fine bands and the grid
                // nodes they need; without a coarse pass the bands come next.
                let mut depth = Readback::new();
                if start.coarse.is_some() {
                    let level = &self.levels[0];
                    depth.start(
                        level.out.storage()?,
                        dims.coarse_size.0 * dims.coarse_size.1 * 4,
                    )?;
                }
                self.job = Some(Job {
                    stage: if start.coarse.is_some() {
                        Stage::Bands
                    } else {
                        Stage::Prep { f: 0 }
                    },
                    start: start.tick,
                    dims,
                    calibration: start.calibration,
                    poses,
                    normals,
                    coarse: depth,
                    coarse_depth: None,
                    needed: Vec::new(),
                    grid: Vec::new(),
                });
            }
        }
        Ok(())
    }

    /// Adds a call's time to the costs.
    fn charge(&mut self, tick: Instant) {
        let ms = tick.elapsed().as_secs_f64() * 1e3;
        self.cost.cpu_ms += ms;
        self.cost.max_call_ms = self.cost.max_call_ms.max(ms);
    }

    /// One step of the CPU work between the submissions (see [`Stage`]);
    /// the last one encodes and submits the second stage.
    fn step(&mut self) -> Result<(), String> {
        let mut job = self.job.take().ok_or("no GPU sweep in flight")?;
        let result = self.step_job(&mut job);
        self.job = Some(job);
        result
    }

    fn step_job(&mut self, job: &mut Job) -> Result<(), String> {
        let dims = job.dims;
        let tick = Instant::now();
        let kind = matches!(job.stage, Stage::Grid { .. }) as usize;
        let stage = job.stage;
        let result = self.step_stage(job, &dims);
        super::trace(&format_args!("sweep {stage:?}"), tick);
        let ms = tick.elapsed().as_secs_f64() * 1e3;
        self.cost.step_max_ms[kind] = self.cost.step_max_ms[kind].max(ms);
        result
    }

    fn step_stage(&mut self, job: &mut Job, dims: &Dims) -> Result<(), String> {
        let dims = *dims;
        match job.stage {
            Stage::Bands | Stage::Depth => {}
            Stage::Prep { f } => {
                if f == 0 && dims.band.is_some() && job.coarse_depth.is_none() {
                    job.coarse_depth = Some(
                        job.coarse
                            .bytes()
                            .as_chunks::<4>()
                            .0
                            .iter()
                            .map(|b| f32::from_le_bytes(*b))
                            .collect(),
                    );
                }
                let bands =
                    self.bands(1, f, &dims, job.coarse_depth.as_deref(), &job.normals[f])?;
                job.needed.truncate(f);
                job.needed.push(needed_nodes(&dims, &bands));
                job.grid.clear();
                job.stage = Stage::Grid { f, next: 0 };
            }
            Stage::Grid { f, next } => {
                let next = self.grid_slice(1, f, &dims, job, next)?;
                job.stage = match next {
                    Some(next) => Stage::Grid { f, next },
                    None => Stage::Submit { f },
                };
            }
            Stage::Submit { f } => {
                // The family's costs, aggregation and pick go to the GPU
                // while the CPU makes the next family's grid.
                self.second(&dims, f)?;
                job.stage = if f + 1 < dims.families {
                    Stage::Prep { f: f + 1 }
                } else {
                    Stage::Depth
                };
            }
        }
        Ok(())
    }

    /// Moves the sweep in flight along after one non-blocking poll: once the
    /// bands have arrived, the fine grid nodes and the second submission;
    /// once the depth has, `Ready`.
    /// Halves the camera frame `input` (`width` x `height` grey) into the
    /// reference of keyframe `key` on the GPU (see `frame_ref`); false when
    /// the import is off or its sizes do not fit (the copy path then).
    #[cfg(target_os = "linux")]
    pub fn import_reference(
        &mut self,
        key: u64,
        input: daedalus::gpu::GpuFrameInput,
        width: usize,
        height: usize,
    ) -> Result<bool, String> {
        match self.frame_ref.as_mut() {
            Some(r) => r.submit(&self.gpu, key, input, width, height),
            None => Ok(false),
        }
    }

    /// Whether the next sweep (keyframe `key`) takes its fine reference from
    /// the frame imported for it; sets it for that sweep.
    #[cfg(target_os = "linux")]
    pub fn use_imported_reference(&mut self, key: u64) -> bool {
        self.ref_from_frame = self.frame_ref.as_ref().is_some_and(|r| r.holds(key));
        self.ref_from_frame
    }

    /// The imported reference's pixels against `cpu` (the CPU's half of the
    /// same frame): the pixels that differ, and of how many.
    #[cfg(target_os = "linux")]
    pub fn check_imported_reference(&self, cpu: &[u8]) -> Result<(usize, usize), String> {
        let r = self.frame_ref.as_ref().ok_or("no frame import")?;
        let gpu = r.read_blocking()?;
        let n = gpu.len().min(cpu.len());
        Ok((
            gpu[..n]
                .iter()
                .zip(&cpu[..n])
                .filter(|(a, b)| a != b)
                .count(),
            n,
        ))
    }

    /// Releases an imported frame whose halving is done.
    #[cfg(target_os = "linux")]
    pub fn release_frame(&mut self) {
        if let Some(r) = self.frame_ref.as_mut() {
            r.release();
        }
    }

    pub fn poll(&mut self) -> Result<SweepPoll, String> {
        if self.dry {
            return Ok(SweepPoll::Idle);
        }
        self.poll_inner()
    }

    fn poll_inner(&mut self) -> Result<SweepPoll, String> {
        if self.start.is_some() {
            self.cost.polls += 1;
            let tick = Instant::now();
            self.start_step()?;
            self.charge(tick);
            return Ok(SweepPoll::Pending);
        }
        let Some(job) = self.job.as_mut() else {
            return Ok(SweepPoll::Idle);
        };
        self.cost.polls += 1;
        let tick = Instant::now();
        match job.stage {
            Stage::Bands => {
                match job.coarse.poll() {
                    ReadState::Ready => job.stage = Stage::Prep { f: 0 },
                    ReadState::Failed => return Err("GPU sweep coarse readback failed".into()),
                    _ => {}
                }
                Ok(SweepPoll::Pending)
            }
            Stage::Prep { .. } | Stage::Grid { .. } | Stage::Submit { .. } => {
                self.step()?;
                self.charge(tick);
                Ok(SweepPoll::Pending)
            }
            Stage::Depth => match self.readback.poll() {
                ReadState::Ready => {
                    super::timeline(&"sweep ready");
                    if self.cost.gpu_ms == 0.0 {
                        self.cost.gpu_ms = job.start.elapsed().as_secs_f64() * 1e3;
                    }
                    Ok(SweepPoll::Ready)
                }
                ReadState::Failed => Err("GPU sweep readback failed".into()),
                _ => Ok(SweepPoll::Pending),
            },
        }
    }

    /// Blocks until the sweep in flight is done (the whole-keyframe mode,
    /// benches and tests).
    pub fn wait(&mut self) -> Result<SweepPoll, String> {
        loop {
            if self.start.is_some() {
                self.poll()?;
                continue;
            }
            let Some(job) = self.job.as_mut() else {
                return Ok(SweepPoll::Idle);
            };
            match job.stage {
                Stage::Bands => {
                    job.coarse.wait();
                }
                Stage::Prep { .. } | Stage::Grid { .. } | Stage::Submit { .. } => {}
                Stage::Depth => {
                    self.readback.wait();
                }
            }
            if self.poll()? == SweepPoll::Ready {
                return Ok(SweepPoll::Ready);
            }
        }
    }

    /// The second submission: the fine costs, aggregation, pick and
    /// output, and the depth's readback.
    fn second(&mut self, dims: &Dims, f: usize) -> Result<(), String> {
        let tick = Instant::now();
        let mut encoder = self
            .gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("eidos.sweep.second"),
            });
        let mut profiler = self.profiler.take();
        self.ensure_line_kernels(dims.planes)?;
        let result = self.encode_second(&mut encoder, 1, dims, profiler.as_mut(), false, f..f + 1);
        if let Some(p) = profiler.as_mut() {
            p.resolve(&mut encoder);
        }
        self.profiler = profiler;
        result?;
        let encoded = Instant::now();
        self.gpu.queue.submit([encoder.finish()]);
        super::timeline(&format_args!("sweep submit (sweep.rs:2069)"));
        let submitted = Instant::now();
        let started = if f + 1 == dims.families {
            self.readback
                .start(self.levels[1].out.storage()?, 3 * dims.pixels() * 4)
        } else {
            Ok(())
        };
        let parts = [
            (encoded - tick).as_secs_f64() * 1e3,
            (submitted - encoded).as_secs_f64() * 1e3,
            submitted.elapsed().as_secs_f64() * 1e3,
        ];
        for (max, part) in self.cost.second_ms.iter_mut().zip(parts) {
            *max = max.max(part);
        }
        started
    }

    /// The sweep's depth into `out` once it is ready (as [`PlaneSweep`]'s
    /// output: depth, margin and views per pixel, zero where none). `None`
    /// while it is not.
    ///
    /// [`PlaneSweep`]: eidos_depth::PlaneSweep
    pub fn take(&mut self, out: &mut DepthMap) -> Option<Result<SweepReport, String>> {
        let job = self.job.as_ref()?;
        if job.stage != Stage::Depth || self.readback.state() != ReadState::Ready {
            return None;
        }
        let tick = Instant::now();
        let dims = job.dims;
        let n = dims.pixels();
        out.reset(dims.w, dims.h);
        let bytes = self.readback.bytes();
        let word = |i: usize| u32::from_le_bytes(bytes[4 * i..4 * i + 4].try_into().unwrap());
        let mut valid = 0;
        let rays = &self.levels[1].rays;
        let min_views = dims.config.min_views.max(1);
        let (max_u, max_v) = ((dims.w - 1) as f64, (dims.h - 1) as f64);
        for i in 0..n {
            let depth = f32::from_bits(word(i));
            if depth <= 0.0 {
                continue;
            }
            let mut views = word(2 * n + i);
            if views & 256 != 0 {
                // Too near a border for f32: the views counted in f64, as the
                // CPU sweep counts them.
                let (r, z) = (rays[i], f64::from(depth));
                let point = Point3 {
                    x: r[0] * z,
                    y: r[1] * z,
                    z,
                };
                views = job
                    .poses
                    .iter()
                    .filter(|pose| {
                        project_camera_point_checked(transform(pose, point), &job.calibration)
                            .is_some_and(|px| {
                                px.u >= 0.0 && px.v >= 0.0 && px.u <= max_u && px.v <= max_v
                            })
                    })
                    .count() as u32;
                if (views as usize) < min_views {
                    continue;
                }
            }
            out.depth[i] = depth;
            out.confidence[i] = f32::from_bits(word(n + i));
            out.views[i] = views as u8;
            valid += 1;
        }
        self.readback.take();
        self.job = None;
        self.charge(tick);
        self.cost.take_ms = tick.elapsed().as_secs_f64() * 1e3;
        if let Some(p) = self.profiler.as_mut() {
            self.profile = p.read();
        }
        Some(Ok(SweepReport {
            pixels: n,
            valid,
            planes: self.config.planes,
            views: dims.views,
            plane_pairs: 0,
        }))
    }

    /// The level's uploads and parameters: the images, the rays (when the
    /// calibration or size changed), the camera and one parameter set per
    /// family.
    fn prepare(
        &mut self,
        index: usize,
        dims: &Dims,
        calibration: &CameraCalibration,
        images: &[&[u8]],
        poses: &[Se3Transform],
        normals: &[[f64; 3]],
    ) -> Result<(), String> {
        let gpu = self.gpu.clone();
        let fragment = self.form == SweepForm::Fragment;
        let n = dims.pixels();
        let level = &mut self.levels[index];
        // Rays, when the calibration or the size changed.
        let key = (*calibration, dims.w, dims.h);
        let rays_buffer = level
            .rays_buffer
            .get(&gpu, "eidos.sweep.rays", (n * 8) as u64)?;
        if level.rays_key != Some(key) {
            level.rays = plan::rays(calibration, dims.w, dims.h);
            level.rays_bytes.clear();
            for r in &level.rays {
                let (x, y) = if r[0].is_finite() && r[1].is_finite() {
                    (r[0] as f32, r[1] as f32)
                } else {
                    (INVALID, INVALID)
                };
                level.rays_bytes.extend_from_slice(&x.to_le_bytes());
                level.rays_bytes.extend_from_slice(&y.to_le_bytes());
            }
            let audit_t1 = std::time::Instant::now();
            gpu.queue.write_buffer(&rays_buffer, 0, &level.rays_bytes);
            super::audit::copied(
                super::audit::CopyKind::WriteBuffer,
                concat!(file!(), ":", line!()),
                (level.rays_bytes.len()) as u64,
                Some(audit_t1),
            );
            level.rays_key = Some(key);
        }
        // The images: in one packed buffer (compute) or as textures (fragment).
        if fragment {
            // The fine level's reference from the camera's frame, made on the
            // GPU already (`frame_ref`): copied at the encode, not uploaded.
            #[cfg(target_os = "linux")]
            let from_frame = index == 1
                && self.ref_from_frame
                && self
                    .frame_ref
                    .as_ref()
                    .is_some_and(|r| r.size() == (dims.w, dims.h));
            #[cfg(not(target_os = "linux"))]
            let from_frame = false;
            for (slot, (t, image)) in level
                .frag
                .grey
                .iter_mut()
                .zip(
                    images
                        .iter()
                        .chain(std::iter::repeat(&images[images.len() - 1]))
                        .take(3),
                )
                .enumerate()
            {
                let audit_t2 = std::time::Instant::now();
                let texture = t.get(
                    &gpu,
                    "eidos.sweep.grey",
                    (dims.w, dims.h),
                    wgpu::TextureFormat::R8Unorm,
                )?;
                if slot == 0 && from_frame {
                    self.ref_copy = true;
                    continue;
                }
                texture
                    .write(&image[..n])
                    .map_err(|e| format!("GPU grey upload: {e}"))?;
                super::audit::copied(
                    super::audit::CopyKind::WriteTexture,
                    concat!(file!(), ":", line!()),
                    (n) as u64,
                    Some(audit_t2),
                );
            }
        } else {
            level.grey_scratch.clear();
            for image in images {
                level.grey_scratch.extend_from_slice(&image[..n]);
                level
                    .grey_scratch
                    .resize(level.grey_scratch.len().next_multiple_of(4), 0);
            }
            let grey = level
                .grey
                .get(&gpu, "eidos.sweep.grey", level.grey_scratch.len() as u64)?;
            let audit_t3 = std::time::Instant::now();
            gpu.queue.write_buffer(&grey, 0, &level.grey_scratch);
            super::audit::copied(
                super::audit::CopyKind::WriteBuffer,
                concat!(file!(), ":", line!()),
                (level.grey_scratch.len()) as u64,
                Some(audit_t3),
            );
        }
        // The camera: intrinsics, lens and the neighbour-from-reference poses.
        let c = calibration;
        let mut camera = vec![0f32; 16 + 4 * 48];
        camera[..16].copy_from_slice(&[
            c.intrinsics.fx as f32,
            c.intrinsics.fy as f32,
            c.intrinsics.cx as f32,
            c.intrinsics.cy as f32,
            c.intrinsics.skew as f32,
            if c.lens_model == LensModel::Fisheye {
                1.0
            } else {
                0.0
            },
            0.0,
            0.0,
            c.distortion.k1 as f32,
            c.distortion.k2 as f32,
            c.distortion.k3 as f32,
            c.distortion.k4 as f32,
            c.distortion.k5 as f32,
            c.distortion.k6 as f32,
            c.distortion.p1 as f32,
            c.distortion.p2 as f32,
        ]);
        for (v, pose) in poses.iter().enumerate() {
            let m = &pose.rotation.m;
            let t = [pose.translation.x, pose.translation.y, pose.translation.z];
            for r in 0..3 {
                let at = 16 + (3 * v + r) * 4;
                camera[at..at + 4].copy_from_slice(&[
                    m[r][0] as f32,
                    m[r][1] as f32,
                    m[r][2] as f32,
                    t[r] as f32,
                ]);
            }
        }
        let camera_buffer = level
            .camera
            .get_or_insert_with(|| gpu.uniform("eidos.sweep.camera", (camera.len() * 4) as u64))
            .clone();
        let audit_t4 = std::time::Instant::now();
        gpu.queue
            .write_buffer(&camera_buffer, 0, &f32_bytes(&camera));
        super::audit::copied(
            super::audit::CopyKind::WriteBuffer,
            concat!(file!(), ":", line!()),
            (camera.len() * 4) as u64,
            Some(audit_t4),
        );
        // One parameter set per family.
        let cfg = &dims.config;
        level.params_bytes.clear();
        for normal in normals {
            let words: [u32; 36] = [
                dims.w as u32,
                dims.h as u32,
                dims.planes as u32,
                dims.views as u32,
                cfg.min_views as u32,
                cfg.census_radius as u32,
                cfg.cost_radius as u32,
                census_bits(cfg.census_radius),
                u32::from(cfg.p1),
                u32::from(cfg.p2),
                dims.row_words as u32,
                n.next_multiple_of(4) as u32,
                cfg.grid_step as u32,
                cfg.plane_step as u32,
                dims.gx as u32,
                dims.gy as u32,
                dims.controls as u32,
                dims.tiles_x as u32,
                dims.tiles_y as u32,
                dims.band.map_or(u32::MAX, |b| b as u32),
                dims.coarse_size.0 as u32,
                dims.coarse_size.1 as u32,
                u32::from(cfg.combine == FamilyCombine::Margin),
                plan::warp_cost_max(cfg),
                (1.0 / cfg.max_depth as f32).to_bits(),
                (1.0 / cfg.min_depth as f32).to_bits(),
                cfg.min_margin.to_bits(),
                cfg.paths.map_or(0, |p| p.count() as u32),
                (normal[0] as f32).to_bits(),
                (normal[1] as f32).to_bits(),
                (normal[2] as f32).to_bits(),
                0,
                dims.tiles_stride as u32,
                if fragment { dims.group as u32 } else { 0 },
                dims.cost_row as u32,
                dims.atlas_cols as u32,
            ];
            level
                .params_bytes
                .push(crate::gpu::invert::words_bytes(&words));
        }
        while level.params.len() < normals.len() {
            level.params.push(gpu.uniform("eidos.sweep.level", 144));
        }
        for (buffer, bytes) in level.params.iter().zip(&level.params_bytes) {
            let audit_t5 = std::time::Instant::now();
            gpu.queue.write_buffer(buffer, 0, bytes);
            super::audit::copied(
                super::audit::CopyKind::WriteBuffer,
                concat!(file!(), ":", line!()),
                (bytes.len()) as u64,
                Some(audit_t5),
            );
        }
        while level.tiles.len() < normals.len() {
            level.tiles.push(Grown::default());
            level.grids.push(Grown::default());
        }
        for f in 0..normals.len() {
            level.tiles[f].get(&gpu, "eidos.sweep.tiles", dims.tiles_bytes() as u64)?;
        }
        if fragment {
            use wgpu::TextureFormat::{Rg32Float, Rgba8Unorm};
            let fl = &mut level.frag;
            fl.ref_lo
                .get(&gpu, "eidos.sweep.ref_lo", (dims.w, dims.h), Rgba8Unorm)?;
            fl.ref_hi
                .get(&gpu, "eidos.sweep.ref_hi", (dims.w, dims.h), Rgba8Unorm)?;
            let plane_format = if dims.group == 16 {
                wgpu::TextureFormat::Rgba32Uint
            } else {
                Rgba8Unorm
            };
            for t in fl.warp.iter_mut().chain(fl.dist.iter_mut()) {
                t.get(&gpu, "eidos.sweep.plane", dims.atlas(), plane_format)?;
            }
            fl.cost
                .get(&gpu, "eidos.sweep.cost", dims.atlas(), plane_format)?;
            while fl.params.len() < normals.len() {
                fl.params.push(gpu.persistent("eidos.sweep.level", 144)?);
                fl.grids.push(Tex::default());
                fl.bands.push(Tex::default());
                fl.near.push(None);
                fl.own.push(None);
            }
            for (f, bytes) in level.params_bytes.iter().enumerate() {
                let audit_t6 = std::time::Instant::now();
                fl.params[f]
                    .write(0, bytes)
                    .map_err(|e| format!("GPU sweep params: {e}"))?;
                super::audit::copied(
                    super::audit::CopyKind::WriteBuffer,
                    concat!(file!(), ":", line!()),
                    (bytes.len()) as u64,
                    Some(audit_t6),
                );
                fl.grids[f].get_min(
                    &gpu,
                    "eidos.sweep.grids",
                    (dims.gx, dims.gy * dims.controls * dims.views),
                    Rg32Float,
                )?;
                fl.bands[f].get(
                    &gpu,
                    "eidos.sweep.bands",
                    (dims.tiles_x, dims.tiles_y),
                    Rg32Float,
                )?;
            }
        } else {
            for f in 0..normals.len() {
                level.grids[f].get(&gpu, "eidos.sweep.grids", (dims.grid_len() * 8) as u64)?;
            }
        }
        let gpu_sized = |g: &mut Grown, label: &str, size: usize| g.get(&gpu, label, size as u64);
        gpu_sized(&mut level.refcen, "eidos.sweep.refcen", n * 8)?;
        gpu_sized(
            &mut level.cost,
            "eidos.sweep.cost",
            if fragment {
                dims.atlas_rows * dims.h * dims.cost_row * 4
            } else {
                dims.planes * dims.h * dims.row_words * 4
            },
        )?;
        gpu_sized(&mut level.sums, "eidos.sweep.sums", n * dims.planes * 4)?;
        gpu_sized(&mut level.cand, "eidos.sweep.cand", n * 16)?;
        gpu_sized(&mut level.out, "eidos.sweep.out", 3 * n * 4)?;
        Ok(())
    }

    /// Family `f`'s tile bands at a level, as the CPU sweep's `plane_tiles`
    /// computes them in f64: with `coarse` (the coarse level's depth), the
    /// planes within `band` of the coarse depth of each tile's pixels, every
    /// plane for a tile none of whose pixels with a ray has one, none for a
    /// tile without rays; without it, every plane of every tile. Uploaded
    /// for the kernels (and as a texture for the passes), and returned.
    fn bands(
        &mut self,
        index: usize,
        f: usize,
        dims: &Dims,
        coarse: Option<&[f32]>,
        normal: &[f64; 3],
    ) -> Result<Vec<[f32; 2]>, String> {
        let tile = plan::BAND_TILE;
        let planes = dims.planes;
        let last = planes - 1;
        let tiles = dims.tiles_x * dims.tiles_y;
        let level = &mut self.levels[index];
        let mut lo = vec![0usize; tiles];
        let mut hi = vec![last; tiles];
        if let (Some(coarse), Some(band)) = (coarse, dims.band) {
            let (cw, ch) = dims.coarse_size;
            let (far, near) = (1.0 / dims.config.max_depth, 1.0 / dims.config.min_depth);
            let scale = last as f64 / (near - far);
            let mut rays = vec![false; tiles];
            lo.fill(planes);
            hi.fill(0);
            for y in 0..dims.h {
                for x in 0..dims.w {
                    let r = level.rays[y * dims.w + x];
                    let dot = normal[0] * r[0] + normal[1] * r[1] + normal[2];
                    if !(dot > 0.0 && r[0].is_finite()) {
                        continue;
                    }
                    let t = (y / tile) * dims.tiles_x + x / tile;
                    rays[t] = true;
                    let z = f64::from(coarse[(y * ch / dims.h) * cw + x * cw / dims.w]);
                    let pos = (1.0 / (z * dot) - far) * scale;
                    if z > 0.0 && pos.is_finite() {
                        let below = (pos.floor() - band as f64).max(0.0) as usize;
                        let above = (pos.ceil() + band as f64).max(0.0) as usize;
                        lo[t] = lo[t].min(below.min(last));
                        hi[t] = hi[t].max(above.min(last));
                    }
                }
            }
            for t in 0..tiles {
                if rays[t] && lo[t] > hi[t] {
                    lo[t] = 0;
                    hi[t] = last;
                }
            }
        }
        if self.dry && index == 1 {
            // The warm-up's blank sweep: one plane group, so its GPU work is
            // small (it only has to touch the paths a first sweep uses).
            lo.fill(0);
            hi.fill(3.min(last));
        }
        let bands: Vec<[f32; 2]> = lo
            .iter()
            .zip(&hi)
            .map(|(&l, &h)| [l as f32, h as f32])
            .collect();
        // The kernels' layout: `tiles_stride` tiles to a row.
        let mut bytes = vec![0u8; dims.tiles_bytes()];
        let mut tight = Vec::with_capacity(tiles * 8);
        for (t, b) in bands.iter().enumerate() {
            let at = ((t / dims.tiles_x) * dims.tiles_stride + t % dims.tiles_x) * 8;
            bytes[at..at + 4].copy_from_slice(&b[0].to_le_bytes());
            bytes[at + 4..at + 8].copy_from_slice(&b[1].to_le_bytes());
            tight.extend_from_slice(&b[0].to_le_bytes());
            tight.extend_from_slice(&b[1].to_le_bytes());
        }
        let buffer = level.tiles[f].storage()?.buffer().clone();
        let audit_t7 = std::time::Instant::now();
        self.gpu.queue.write_buffer(&buffer, 0, &bytes);
        super::audit::copied(
            super::audit::CopyKind::WriteBuffer,
            concat!(file!(), ":", line!()),
            (bytes.len()) as u64,
            Some(audit_t7),
        );
        if self.form == SweepForm::Fragment {
            let audit_t8 = std::time::Instant::now();
            level.frag.bands[f]
                .tex()
                .write(&tight)
                .map_err(|e| format!("GPU band upload: {e}"))?;
            super::audit::copied(
                super::audit::CopyKind::WriteTexture,
                concat!(file!(), ":", line!()),
                (tight.len()) as u64,
                Some(audit_t8),
            );
            let (near, own) = band_rects(dims, &bands);
            let ctx = &self.gpu.context;
            let atlas = dims.atlas();
            let atlas = (atlas.0 as u32, atlas.1 as u32);
            for (slot, rects) in [
                (&mut level.frag.near[f], near),
                (&mut level.frag.own[f], own),
            ] {
                if slot.as_ref().is_none_or(|r| r.capacity() < rects.len()) {
                    let cap = rects.len().next_power_of_two();
                    *slot = Some(
                        super::audit::create(
                            &self.gpu,
                            "rects",
                            "sweep rects",
                            cap as u64 * 16,
                            || FragmentRects::new(ctx, cap),
                        )
                        .map_err(|e| format!("GPU sweep rects: {e}"))?,
                    );
                }
                let audit_t9 = std::time::Instant::now();
                slot.as_mut()
                    .expect("made above")
                    .write(atlas, &rects)
                    .map_err(|e| format!("GPU sweep rects: {e}"))?;
                super::audit::copied(
                    super::audit::CopyKind::WriteBuffer,
                    concat!(file!(), ":", line!()),
                    (std::mem::size_of_val(&rects[..])) as u64,
                    Some(audit_t9),
                );
            }
        }
        Ok(bands)
    }

    /// Family `f`'s grid in f64: every view's node `(i, j)` at control
    /// plane `c`, projected exactly as the CPU sweep's `control_grids`
    /// (`INVALID` where none, or not `needed`), uploaded to its buffer or
    /// texture.
    #[allow(clippy::too_many_arguments)]
    fn grid_family(
        &mut self,
        index: usize,
        f: usize,
        dims: &Dims,
        calibration: &CameraCalibration,
        poses: &[Se3Transform],
        normal: &[[f64; 3]; 1],
        needed: Option<&[bool]>,
    ) -> Result<(), String> {
        let tick = Instant::now();
        let normal = normal[0];
        let xs = plan::grid_nodes(dims.w, dims.config.grid_step);
        let ys = plan::grid_nodes(dims.h, dims.config.grid_step);
        let level = &mut self.levels[index];
        let per_control = dims.gx * dims.gy;
        let mut bytes = Vec::with_capacity(dims.grid_len() * 8);
        let mut projected = 0;
        for pose in poses {
            for c in 0..dims.controls {
                let plane = (c * dims.config.plane_step).min(dims.planes - 1);
                let inverse = dims.config.inverse_depth(plane as f64);
                for (j, &ny) in ys.iter().enumerate() {
                    for (i, &nx) in xs.iter().enumerate() {
                        let mut at = [INVALID; 2];
                        if needed.is_none_or(|n| n[c * per_control + j * dims.gx + i]) {
                            let r = level.rays[ny * dims.w + nx];
                            let dot = normal[0] * r[0] + normal[1] * r[1] + normal[2];
                            if r[0].is_finite() && dot > 0.0 {
                                projected += 1;
                                let z = 1.0 / (inverse * dot);
                                let point = Point3 {
                                    x: r[0] * z,
                                    y: r[1] * z,
                                    z,
                                };
                                if let Some(px) = project_camera_point_checked(
                                    transform(pose, point),
                                    calibration,
                                ) {
                                    at = [px.u as f32, px.v as f32];
                                }
                            }
                        }
                        bytes.extend_from_slice(&at[0].to_le_bytes());
                        bytes.extend_from_slice(&at[1].to_le_bytes());
                    }
                }
            }
        }
        if self.form == SweepForm::Fragment {
            put_grid(&self.gpu.queue, &mut level.frag, f, &bytes)
                .map_err(|e| format!("GPU grid upload: {e}"))?;
        } else {
            let buffer = level.grids[f].storage()?.buffer().clone();
            let audit_t11 = std::time::Instant::now();
            self.gpu.queue.write_buffer(&buffer, 0, &bytes);
            super::audit::copied(
                super::audit::CopyKind::WriteBuffer,
                concat!(file!(), ":", line!()),
                (bytes.len()) as u64,
                Some(audit_t11),
            );
        }
        self.cost.projected += projected;
        self.cost.grid_nodes += dims.grid_len();
        let ms = tick.elapsed().as_secs_f64() * 1e3;
        self.cost.grid_ms += ms;
        Ok(())
    }

    /// A slice of family `f`'s fine grid in f64 (the nodes `job.needed`
    /// names, as [`grid_family`](Self::grid_family) projects them), from
    /// flat node index `next` (view, control plane, row, column) until
    /// [`GRID_SLICE`] nodes are projected: the next index, or `None` once
    /// the family's grid is whole and uploaded.
    fn grid_slice(
        &mut self,
        index: usize,
        f: usize,
        dims: &Dims,
        job: &mut Job,
        next: usize,
    ) -> Result<Option<usize>, String> {
        let tick = Instant::now();
        let normal = job.normals[f];
        let needed = &job.needed[f];
        let xs = plan::grid_nodes(dims.w, dims.config.grid_step);
        let ys = plan::grid_nodes(dims.h, dims.config.grid_step);
        let level = &mut self.levels[index];
        let per_control = dims.gx * dims.gy;
        let per_view = dims.controls * per_control;
        let total = job.poses.len() * per_view;
        let bytes = &mut job.grid;
        bytes.reserve(total * 8);
        let mut projected = 0;
        let mut n = next;
        while n < total && projected < GRID_SLICE {
            let (v, rest) = (n / per_view, n % per_view);
            let (c, cell) = (rest / per_control, rest % per_control);
            let (j, i) = (cell / dims.gx, cell % dims.gx);
            let mut at = [INVALID; 2];
            if needed[c * per_control + cell] {
                let (nx, ny) = (xs[i], ys[j]);
                let r = level.rays[ny * dims.w + nx];
                let dot = normal[0] * r[0] + normal[1] * r[1] + normal[2];
                if r[0].is_finite() && dot > 0.0 {
                    projected += 1;
                    let plane = (c * dims.config.plane_step).min(dims.planes - 1);
                    let inverse = dims.config.inverse_depth(plane as f64);
                    let z = 1.0 / (inverse * dot);
                    let point = Point3 {
                        x: r[0] * z,
                        y: r[1] * z,
                        z,
                    };
                    if let Some(px) = project_camera_point_checked(
                        transform(&job.poses[v], point),
                        &job.calibration,
                    ) {
                        at = [px.u as f32, px.v as f32];
                    }
                }
            }
            bytes.extend_from_slice(&at[0].to_le_bytes());
            bytes.extend_from_slice(&at[1].to_le_bytes());
            n += 1;
        }
        self.cost.projected += projected;
        let done = n >= total;
        if done {
            if self.form == SweepForm::Fragment {
                put_grid(&self.gpu.queue, &mut level.frag, f, bytes)
                    .map_err(|e| format!("GPU grid upload: {e}"))?;
            } else {
                let buffer = level.grids[f].storage()?.buffer().clone();
                let audit_t13 = std::time::Instant::now();
                self.gpu.queue.write_buffer(&buffer, 0, bytes);
                super::audit::copied(
                    super::audit::CopyKind::WriteBuffer,
                    concat!(file!(), ":", line!()),
                    (bytes.len()) as u64,
                    Some(audit_t13),
                );
            }
            self.cost.grid_nodes += dims.grid_len();
        }
        self.cost.grid_ms += tick.elapsed().as_secs_f64() * 1e3;
        Ok((!done).then_some(n))
    }

    /// The first stage of a level: the reference census.
    fn encode_first(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        index: usize,
        dims: &Dims,
        mut profiler: Option<&mut Profiler>,
        label: &'static str,
    ) -> Result<(), String> {
        let level = &self.levels[index];
        let k = self.kernels.as_ref().ok_or("GPU sweep kernels not built")?;
        let gpu = &self.gpu;
        let refcen = level.refcen.storage()?.buffer();
        let per_pixel = per_pixel(dims);
        let p0 = &level.params[0];
        match &self.fragment {
            Some(f) => {
                if let Some(p) = profiler.as_deref_mut() {
                    p.gap(label);
                }
                let fl = &level.frag;
                #[cfg(target_os = "linux")]
                if index == 1
                    && std::mem::take(&mut self.ref_copy)
                    && let Some(r) = self.frame_ref.as_ref()
                {
                    r.encode_copy(encoder, fl.grey[0].tex());
                }
                f.census_ref
                    .encode(
                        encoder,
                        &[fl.grey[0].tex()],
                        &[&fl.params[0]],
                        &[fl.ref_lo.tex(), fl.ref_hi.tex()],
                    )
                    .map_err(|e| format!("GPU census pass: {e}"))?;
            }
            None => {
                let grey = level.grey.storage()?.buffer();
                let g = bind(gpu, &k.census_ref, p0, &[(2, grey), (6, refcen)]);
                dispatch(encoder, &k.census_ref, &g, per_pixel, profiler, label);
            }
        }
        Ok(())
    }

    /// The second stage of a level, its grids uploaded: the candidates
    /// cleared, per family the costs, the four paths and the pick, then the
    /// output.
    fn encode_second(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        index: usize,
        dims: &Dims,
        mut profiler: Option<&mut Profiler>,
        coarse: bool,
        families: std::ops::Range<usize>,
    ) -> Result<(), String> {
        let (setup, finish) = (families.start == 0, families.end == dims.families);
        // Stage labels (the coarse level is one stage).
        let name = |fine: &'static str| if coarse { "coarse" } else { fine };
        let level = &self.levels[index];
        let k = self.kernels.as_ref().ok_or("GPU sweep kernels not built")?;
        let gpu = &self.gpu;
        let rays = level.rays_buffer.storage()?.buffer();
        let cost = level.cost.storage()?.buffer();
        let sums = level.sums.storage()?.buffer();
        let cand = level.cand.storage()?.buffer();
        let out = level.out.storage()?.buffer();
        let refcen = level.refcen.storage()?.buffer();
        let camera = level.camera.as_ref().ok_or("no GPU sweep camera")?;
        let per_pixel = per_pixel(dims);
        // The candidates cleared (first, so a fragment stage after it is
        // timed from its end).
        if setup {
            let g = bind(gpu, &k.cand_clear, &level.params[0], &[(9, cand)]);
            dispatch(
                encoder,
                &k.cand_clear,
                &g,
                per_pixel,
                profiler.as_deref_mut(),
                name("setup"),
            );
        }
        for f in families {
            let params = &level.params[f];
            let tiles = level.tiles[f].storage()?.buffer();
            match &self.fragment {
                Some(passes) => {
                    // Profiled, each pass is timed apart: a marker pass after
                    // it closes its gap (the coarse level is one stage).
                    let mark = |profiler: &mut Option<&mut Profiler>,
                                encoder: &mut wgpu::CommandEncoder,
                                next: &'static str| {
                        if let Some(p) = profiler.as_deref_mut() {
                            if !coarse {
                                let mut pass =
                                    encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                                        label: Some("eidos.sweep.marker"),
                                        timestamp_writes: p.pass("marker"),
                                    });
                                pass.set_pipeline(&k.marker);
                                pass.dispatch_workgroups(1, 1, 1);
                            }
                            p.gap(name(next));
                        }
                    };
                    if let Some(p) = profiler.as_deref_mut() {
                        p.gap(name("warp"));
                    }
                    let fl = &level.frag;
                    // The grid written in place, into its texture first.
                    if fl.grid_rows[f] > 0
                        && let Some(up) = fl.grid_up[f].as_ref()
                    {
                        let texture = fl.grids[f].tex();
                        encoder.copy_buffer_to_texture(
                            wgpu::TexelCopyBufferInfo {
                                buffer: up.buffer(),
                                layout: wgpu::TexelCopyBufferLayout {
                                    offset: 0,
                                    bytes_per_row: Some(
                                        grid_pitch(texture.size().0 as usize) as u32
                                    ),
                                    rows_per_image: Some(fl.grid_rows[f]),
                                },
                            },
                            texture.texture().as_image_copy(),
                            wgpu::Extent3d {
                                width: texture.size().0,
                                height: fl.grid_rows[f],
                                depth_or_array_layers: 1,
                            },
                        );
                    }
                    let fparams = &fl.params[f];
                    let bands = fl.bands[f].tex();
                    let warp: Vec<&GpuTexture> = fl.warp.iter().map(Tex::tex).collect();
                    let dist: Vec<&GpuTexture> = fl.dist.iter().map(Tex::tex).collect();
                    // Every group of four planes at once, a cell each in the
                    // atlases; only the tiles whose bands meet the group are
                    // drawn (nothing reads the others).
                    let near = fl.near[f].as_ref().ok_or("no GPU sweep rects")?;
                    let own = fl.own[f].as_ref().ok_or("no GPU sweep rects")?;
                    let err = |what: &'static str| move |e| format!("GPU {what} pass: {e}");
                    {
                        let bound = passes
                            .warp
                            .bind(
                                &[fl.grids[f].tex(), fl.grey[1].tex(), fl.grey[2].tex(), bands],
                                &[fparams],
                            )
                            .map_err(err("warp"))?;
                        passes
                            .warp
                            .encode_rects(encoder, &bound, near, &warp, false)
                            .map_err(err("warp"))?;
                        mark(&mut profiler, encoder, "distance");
                        let mut inputs = warp.clone();
                        inputs.extend([fl.ref_lo.tex(), fl.ref_hi.tex(), bands]);
                        let seen = warp[2];
                        let bound = passes
                            .dist
                            .bind(&inputs, &[fparams])
                            .map_err(err("distance"))?;
                        passes
                            .dist
                            .encode_rects(encoder, &bound, near, &dist, false)
                            .map_err(err("distance"))?;
                        mark(&mut profiler, encoder, "box cost");
                        // The separable box when its row sums fit a byte.
                        let row_max = census_bits(dims.config.census_radius)
                            * (2 * dims.config.cost_radius as u32 + 1);
                        if (self.box_kernel == BoxKernel::Separable && row_max <= 255)
                            || self.pack == 16
                        {
                            let bound = passes.rows.bind(&dist, &[fparams]).map_err(err("rows"))?;
                            passes
                                .rows
                                .encode_rects(encoder, &bound, near, &warp[..2], false)
                                .map_err(err("rows"))?;
                            let mut inputs = warp[..2].to_vec();
                            inputs.extend([seen, bands]);
                            let bound = passes
                                .cost_cols
                                .bind(&inputs, &[fparams])
                                .map_err(err("cost"))?;
                            passes
                                .cost_cols
                                .encode_rects(encoder, &bound, own, &[fl.cost.tex()], false)
                                .map_err(err("cost"))?;
                        } else {
                            let mut inputs = dist.clone();
                            inputs.extend([seen, bands]);
                            let full = passes.cost.as_ref().ok_or("no one-pass box")?;
                            let bound = full.bind(&inputs, &[fparams]).map_err(err("cost"))?;
                            full.encode_rects(encoder, &bound, own, &[fl.cost.tex()], false)
                                .map_err(err("cost"))?;
                        }
                    }
                    let (aw, ah) = dims.atlas();
                    let audit_t14 = std::time::Instant::now();
                    encoder.copy_texture_to_buffer(
                        fl.cost.tex().texture().as_image_copy(),
                        wgpu::TexelCopyBufferInfo {
                            buffer: cost,
                            layout: wgpu::TexelCopyBufferLayout {
                                offset: 0,
                                bytes_per_row: Some((dims.cost_row * 4) as u32),
                                rows_per_image: Some(ah as u32),
                            },
                        },
                        wgpu::Extent3d {
                            width: aw as u32,
                            height: ah as u32,
                            depth_or_array_layers: 1,
                        },
                    );
                    super::audit::copied(
                        super::audit::CopyKind::GpuCopy,
                        concat!(file!(), ":", line!()),
                        (dims.cost_row * 4 * dims.atlas().1) as u64,
                        Some(audit_t14),
                    );
                }
                None => {
                    let grey = level.grey.storage()?.buffer();
                    let grids = level.grids[f].storage()?.buffer();
                    let g = bind(
                        gpu,
                        &k.costs,
                        params,
                        &[(2, grey), (4, grids), (5, tiles), (6, refcen), (7, cost)],
                    );
                    dispatch(
                        encoder,
                        &k.costs,
                        &g,
                        (dims.tiles_x as u32, dims.tiles_y as u32, dims.planes as u32),
                        profiler.as_deref_mut(),
                        name("costs"),
                    );
                }
            }
            let line_entry = self
                .line_kernels
                .iter()
                .find(|(p, _, _)| *p == dims.planes)
                .filter(|_| self.sgm_kernel == SgmKernel::Lines);
            let line_kernels = line_entry.map(|(_, k, _)| k);
            // The packed sums' own pick, with the line aggregation that
            // writes them.
            let pick = line_entry
                .and_then(|(_, _, pick)| pick.as_ref())
                .unwrap_or(&k.pick);
            for i in 0..4 {
                let sgm = line_kernels.map_or(&k.sgm[i], |l| &l[i]);
                let g = bind(gpu, sgm, params, &[(5, tiles), (7, cost), (8, sums)]);
                // Rows for the horizontal paths, columns for the vertical:
                // a workgroup a line, or an invocation a line (16 a group).
                let lines = if i < 2 { dims.h } else { dims.w };
                let groups = if line_kernels.is_some() {
                    lines.div_ceil(16)
                } else {
                    lines
                };
                dispatch(
                    encoder,
                    sgm,
                    &g,
                    (groups as u32, 1, 1),
                    profiler.as_deref_mut(),
                    name("aggregate"),
                );
            }
            let g = bind(
                gpu,
                pick,
                params,
                &[(3, rays), (5, tiles), (7, cost), (8, sums), (9, cand)],
            );
            dispatch(
                encoder,
                pick,
                &g,
                per_pixel,
                profiler.as_deref_mut(),
                name("pick"),
            );
        }
        if !finish {
            return Ok(());
        }
        let g = bind(
            gpu,
            &k.output,
            &level.params[0],
            &[(1, camera), (3, rays), (9, cand), (10, out)],
        );
        dispatch(encoder, &k.output, &g, per_pixel, profiler, name("output"));
        Ok(())
    }
}

/// Which grid nodes the search reads, from a family's tile bands (`bands`:
/// lo and hi per tile, row-major): for each tile
/// with planes, the nodes of the cells within the census and box radius of
/// it, at the control planes from its lowest plane's to its highest's pair.
/// Indexed `c * gx * gy + j * gx + i`.
fn needed_nodes(dims: &Dims, bands: &[[f32; 2]]) -> Vec<bool> {
    let per_control = dims.gx * dims.gy;
    let mut needed = vec![false; dims.controls * per_control];
    let reach = (dims.config.cost_radius + dims.config.census_radius) as isize;
    let step = dims.config.grid_step;
    let cell = |p: usize, count: usize| (p / step).min(count - 2);
    for ty in 0..dims.tiles_y {
        for tx in 0..dims.tiles_x {
            let [lo, hi] = bands[ty * dims.tiles_x + tx];
            if lo
                .partial_cmp(&hi)
                .is_none_or(|o| o == std::cmp::Ordering::Greater)
            {
                continue;
            }
            let (lo, hi) = (lo as usize, hi as usize);
            let span = |start: usize, len: usize| {
                let a = (start as isize - reach).max(0) as usize;
                let b =
                    ((start + plan::BAND_TILE - 1) as isize + reach).min(len as isize - 1) as usize;
                (a, b)
            };
            let (x0, x1) = span(tx * plan::BAND_TILE, dims.w);
            let (y0, y1) = span(ty * plan::BAND_TILE, dims.h);
            let (i0, i1) = (cell(x0, dims.gx), cell(x1, dims.gx) + 1);
            let (j0, j1) = (cell(y0, dims.gy), cell(y1, dims.gy) + 1);
            let c0 = dims.control_of(lo);
            let c1 = (dims.control_of(hi) + 1).min(dims.controls - 1);
            for c in c0..=c1 {
                for j in j0..=j1 {
                    let row = c * per_control + j * dims.gx;
                    needed[row + i0..=row + i1].fill(true);
                }
            }
        }
    }
    needed
}

/// `pose * point`.
fn transform(pose: &Se3Transform, p: Point3) -> Point3 {
    let m = &pose.rotation.m;
    let t = &pose.translation;
    Point3 {
        x: m[0][0] * p.x + m[0][1] * p.y + m[0][2] * p.z + t.x,
        y: m[1][0] * p.x + m[1][1] * p.y + m[1][2] * p.z + t.y,
        z: m[2][0] * p.x + m[2][1] * p.y + m[2][2] * p.z + t.z,
    }
}

/// A bind group of `pipeline` with its uniform `params` at binding 0 and
/// `entries`.
fn bind(
    gpu: &GpuDevice,
    pipeline: &wgpu::ComputePipeline,
    params: &wgpu::Buffer,
    entries: &[(u32, &wgpu::Buffer)],
) -> wgpu::BindGroup {
    let mut all = vec![(0u32, params)];
    all.extend_from_slice(entries);
    gpu.bind_at(pipeline, &all)
}

/// One dispatch in a compute pass of its own (timed as stage `label` when
/// profiling).
fn dispatch(
    encoder: &mut wgpu::CommandEncoder,
    pipeline: &wgpu::ComputePipeline,
    group: &wgpu::BindGroup,
    (x, y, z): (u32, u32, u32),
    profiler: Option<&mut Profiler>,
    label: &'static str,
) {
    let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
        label: Some("eidos.sweep"),
        timestamp_writes: profiler.and_then(|p| p.pass(label)),
    });
    pass.set_pipeline(pipeline);
    pass.set_bind_group(0, group, &[]);
    pass.dispatch_workgroups(x, y, z);
}

/// Workgroups of 64 for one invocation per pixel.
fn per_pixel(dims: &Dims) -> (u32, u32, u32) {
    let (x, y) = workgroups(dims.pixels().div_ceil(64) as u32);
    (x, y, 1)
}

/// The bits of a census window of `radius`.
fn census_bits(radius: usize) -> u32 {
    let side = 2 * radius as u32 + 1;
    side * side - 1
}

fn f32_bytes(values: &[f32]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_le_bytes()).collect()
}

/// The atlas rectangles of a family's fragment passes, from its tile bands
/// (`bands`: lo and hi per tile, row-major): per group of four planes, a
/// tile's square in the group's cell where the band of the tile (`own`) or
/// of its 3x3 neighbourhood (`near`) meets the group. A pixel outside them
/// reads as inactive in every pass, so nothing reads what is not drawn.
fn band_rects(dims: &Dims, bands: &[[f32; 2]]) -> (Vec<[u32; 4]>, Vec<[u32; 4]>) {
    let tile = plan::BAND_TILE;
    let (tx, ty) = (dims.tiles_x, dims.tiles_y);
    let group = dims.group;
    let groups = dims.planes.div_ceil(group);
    let at = |x: usize, y: usize| bands[y * tx + x];
    let (mut near, mut own) = (Vec::new(), Vec::new());
    for y in 0..ty {
        for x in 0..tx {
            let [lo, hi] = at(x, y);
            let (mut nlo, mut nhi) = (f32::INFINITY, f32::NEG_INFINITY);
            for ny in y.saturating_sub(1)..(y + 2).min(ty) {
                for nx in x.saturating_sub(1)..(x + 2).min(tx) {
                    let [l, h] = at(nx, ny);
                    if l <= h {
                        nlo = nlo.min(l);
                        nhi = nhi.max(h);
                    }
                }
            }
            let (px, py) = (x * tile, y * tile);
            let (w, h) = (tile.min(dims.w - px), tile.min(dims.h - py));
            for g in 0..groups {
                let (first, last) = ((group * g) as f32, (group * g + group - 1) as f32);
                let rect = || {
                    let (cx, cy) = (g % dims.atlas_cols, g / dims.atlas_cols);
                    [
                        (cx * dims.w + px) as u32,
                        (cy * dims.h + py) as u32,
                        w as u32,
                        h as u32,
                    ]
                };
                if nlo <= nhi && nlo <= last && nhi >= first {
                    near.push(rect());
                }
                if lo <= hi && lo <= last && hi >= first {
                    own.push(rect());
                }
            }
        }
    }
    (near, own)
}

/// The rays of rows `rows` of a `width`-wide view of `calibration`, as the
/// CPU sweep's `plan::rays` makes them (f64 unprojection; NaN where none).
fn push_rays(
    out: &mut Vec<[f64; 2]>,
    calibration: &CameraCalibration,
    width: usize,
    rows: std::ops::Range<usize>,
) {
    for v in rows {
        for u in 0..width {
            let ray = unproject_pixel(
                PixelCoordinate {
                    u: u as f64,
                    v: v as f64,
                },
                calibration,
            );
            out.push(ray.map_or([f64::NAN; 2], |point| [point.x, point.y]));
        }
    }
}

/// The coarse level's calibration: `calibration` halved `c.halvings` times.
fn coarse_calibration(calibration: &CameraCalibration, c: CoarseToFine) -> CameraCalibration {
    let mut out = *calibration;
    for _ in 0..c.halvings {
        out = half_calibration(&out);
    }
    out
}
