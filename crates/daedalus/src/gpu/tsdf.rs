//! TSDF integration on the GPU: the voxel update of
//! [`eidos_reconstruction::TsdfIntegrator`] (`shaders/tsdf.wgsl`), the volume
//! kept on the GPU between keyframes.
//!
//! The CPU walks each depth image and allocates the blocks (the hash map:
//! sparse, serial work); [`GpuTsdf::submit`] then folds the image into the
//! listed blocks' voxels on the GPU, with the CPU's rules and codes (two
//! words a voxel: signed distance and weight codes, grey and grey weight
//! codes). The volume is kept in pages of [`TSDF_PAGE_BLOCKS`] blocks, indexed by
//! the CPU volume's block index, a page made whole as the volume reaches
//! it, so every device holds any volume the CPU does. [`GpuTsdf::start_gather`] reads the blocks and
//! single voxels the mesher needs back.
//!
//! Two forms ([`SweepForm`]), the same codes: fragment passes over atlas
//! texture pages (rgba16uint, a block a 64x8 tile, 64 tiles to a row; per
//! page one draw over its visited blocks into a scratch atlas the size of
//! the visit, one copying them back; V3D's fast path), and a compute kernel
//! over storage buffer pages.

use std::time::Instant;

use daedalus::gpu::{FragmentPass, FragmentRects, GpuStorage, GpuTexture, GpuTicket, wgpu};
use eidos_calibration::{CameraCalibration, LensModel};
use eidos_reconstruction::{BLOCK_VOXELS, DepthImage, TsdfVolume, UpdatePlan};

use super::{GpuDevice, Readback, SweepForm, workgroups};

const TSDF: &str = include_str!("shaders/tsdf.wgsl");
const GATHER: &str = include_str!("shaders/tsdf_gather.wgsl");
const GATHER_ATLAS: &str = include_str!("shaders/tsdf_gather_atlas.wgsl");

/// The sections of `tsdf.wgsl` (cut at its `//@ name` lines).
fn section(name: &str) -> &'static str {
    let marker = format!("//@ {name}\n");
    let start = TSDF.find(&marker).expect("section") + marker.len();
    let end = TSDF[start..].find("//@ ").map_or(TSDF.len(), |e| start + e);
    &TSDF[start..end]
}

/// Atlas tiles (blocks) per row of the fragment form.
const ATLAS_COLS: usize = 64;

/// Blocks per volume page: a 4096x128 atlas (64 tiles across, 16 down) or
/// 4 MiB of storage buffer, within every target device's limits, and small
/// enough to make in a tick (a 16 MiB page took 10 ms on V3D).
pub const TSDF_PAGE_BLOCKS: usize = ATLAS_COLS * 16;

/// Visits a keyframe's update is warmed for (`GpuTsdf::warm`): the scratch
/// atlas and the visit buffer start this large.
const WARM_VISITS: usize = 8192;

/// The mesher's read lists' buffer, bytes: a piece's lists at their most
/// (4096 blocks and their seams).
const LIST_BYTES: usize = 256 << 10;

/// The largest read of a mesh's voxels, blocks (the dense node's mesh load
/// reads a whole load in one when it fits: 16 MiB, so it is packed before
/// the next sweep queues on the GPU), and the packed reads' buffer for it (a
/// block's slack: a read holds whole entries).
pub const GATHER_MAX_BLOCKS: usize = 4096;
const GATHER_MAX: usize = (GATHER_MAX_BLOCKS + 1) * BLOCK_VOXELS * 8;

/// Bytes the mesher's read buffer is warmed for: a dense node's load piece
/// (64 blocks) and a seam entry over.
const WARM_GATHER: usize = 65 * BLOCK_VOXELS * 8;

/// Bytes of one block on the GPU (two words a voxel).
pub const BLOCK_BYTES: u64 = (BLOCK_VOXELS * 8) as u64;

/// One volume page: blocks `index * page_blocks ..` of the volume.
struct Page {
    /// The compute form's voxels.
    buffer: Option<GpuStorage>,
    /// The fragment form's atlas, the rectangles of its two draws (the
    /// visits' scratch tiles, their page tiles) and per page slot the
    /// visit it was drawn from.
    texture: Option<GpuTexture>,
    update_rects: Option<FragmentRects>,
    copy_rects: Option<FragmentRects>,
    slot_visit: Option<GpuStorage>,
    slot_mirror: Vec<u32>,
    /// The compute form's page uniform: its first visit and visit count.
    uniform: wgpu::Buffer,
    /// Blocks it holds now (up to the page size).
    capacity: usize,
}

/// The fragment form's passes and its scratch atlas.
struct Fragment {
    update: FragmentPass,
    copy: FragmentPass,
    params: GpuStorage,
    scratch: Option<GpuTexture>,
}

/// The volume update on the GPU and the volume it keeps.
pub struct GpuTsdf {
    gpu: GpuDevice,
    form: SweepForm,
    page_blocks: usize,
    pages: Vec<Page>,
    /// The pipelines, built by `warm` (the fragment form's update pass
    /// while its copy pass is not).
    fragment: Option<Fragment>,
    update_pass: Option<FragmentPass>,
    pipeline: Option<wgpu::ComputePipeline>,
    gather_blocks: Option<wgpu::ComputePipeline>,
    gather_seams: Option<wgpu::ComputePipeline>,
    params: wgpu::Buffer,
    gathered: Option<GpuStorage>,
    /// The packed reads in host-cached memory the CPU reads in place (see
    /// [`super::mapped_reads`]), sized for a whole piece, and the ticket of
    /// the packing written into it.
    gathered_cached: Option<std::sync::Arc<GpuStorage>>,
    gather_ticket: Option<std::sync::Arc<GpuTicket>>,
    list: Option<GpuStorage>,
    visits: Option<GpuStorage>,
    image: Option<GpuStorage>,
    greys: Option<GpuStorage>,
    /// The image `upload_image` sent: size, grey, weight.
    uploaded: Option<(usize, usize, bool, bool)>,
    /// The warm-up's readback of the mesher's reads, and whether it ran.
    warm_readback: Option<Readback>,
    gather_warmed: bool,
    bounds: Option<GpuStorage>,
    ticket: Option<(GpuTicket, Instant)>,
    /// An update encoded and not yet given to the queue (see
    /// [`GpuTsdf::submit`]): the next poll submits it.
    encoded: std::collections::VecDeque<wgpu::CommandBuffer>,
    /// The update's pages still to encode (page, first visit, visits).
    page_queue: std::collections::VecDeque<(usize, usize, usize)>,
    gpu_ms: f64,
    scratch: Vec<u8>,
    order: Vec<u32>,
}

impl GpuTsdf {
    /// The update in `form`: fragment passes over atlas textures (V3D's
    /// fast path) or a compute kernel over storage buffers.
    pub fn new(gpu: &GpuDevice, form: SweepForm) -> Result<Self, String> {
        let mut tsdf = Self::deferred(gpu, form)?;
        while tsdf.warm_pipelines()? {}
        Ok(tsdf)
    }

    /// The update in `form`, its pipelines built by [`warm`](Self::warm) a
    /// piece a call (on idle ticks), or at the first submit.
    pub fn deferred(gpu: &GpuDevice, form: SweepForm) -> Result<Self, String> {
        Ok(Self {
            gpu: gpu.clone(),
            form,
            page_blocks: TSDF_PAGE_BLOCKS,
            pages: Vec::new(),
            fragment: None,
            update_pass: None,
            pipeline: None,
            gather_blocks: None,
            gather_seams: None,
            params: gpu.uniform("eidos.tsdf.params", 1152),
            gathered: None,
            gathered_cached: None,
            gather_ticket: None,
            list: None,
            visits: None,
            image: None,
            greys: None,
            uploaded: None,
            warm_readback: None,
            gather_warmed: false,
            bounds: None,
            ticket: None,
            encoded: std::collections::VecDeque::new(),
            page_queue: std::collections::VecDeque::new(),
            gpu_ms: 0.0,
            scratch: Vec::new(),
            order: Vec::new(),
        })
    }

    /// One piece of the GPU state, built ahead of the first keyframe (call
    /// it on idle ticks): a pipeline (the update kernel, the gathers, a
    /// fragment pass), then with the depth images' `size`, the first page,
    /// the image buffers and the scratch atlas. False once there is nothing
    /// left.
    pub fn warm(&mut self, size: Option<(usize, usize)>) -> Result<bool, String> {
        let tick = Instant::now();
        let result = self.warm_inner(size);
        super::trace(
            &format_args!("tsdf warm (pages {})", self.pages.len()),
            tick,
        );
        result
    }

    fn warm_inner(&mut self, size: Option<(usize, usize)>) -> Result<bool, String> {
        if self.warm_pipelines()? {
            return Ok(true);
        }
        let Some((width, height)) = size else {
            return Ok(false);
        };
        let gpu = self.gpu.clone();
        if self.pages.is_empty() {
            self.reserve(1)?;
            return Ok(true);
        }
        let n = width * height;
        if self.image.is_none() {
            grow_upload(&gpu, &mut self.image, "eidos.tsdf.image", 2 * n * 4)?;
            return Ok(true);
        }
        if self.greys.is_none() {
            grow_upload(
                &gpu,
                &mut self.greys,
                "eidos.tsdf.greys",
                n.next_multiple_of(4),
            )?;
            return Ok(true);
        }
        if self.visits.is_none() {
            grow_upload(
                &gpu,
                &mut self.visits,
                "eidos.tsdf.visits",
                WARM_VISITS * 32,
            )?;
            return Ok(true);
        }
        if let Some(fragment) = self.fragment.as_mut()
            && fragment.scratch.is_none()
        {
            let rows =
                (WARM_VISITS / ATLAS_COLS * 8).min(gpu.limits.max_texture_dimension_2d as usize);
            fragment.scratch = Some(
                super::audit::create(
                    &gpu,
                    "texture",
                    "eidos.tsdf.scratch",
                    (ATLAS_COLS * 64 * rows * 8) as u64,
                    || {
                        GpuTexture::new(
                            &gpu.context,
                            ((ATLAS_COLS * 64) as u32, rows as u32),
                            wgpu::TextureFormat::Rgba16Uint,
                            Some("eidos.tsdf.scratch"),
                        )
                    },
                )
                .map_err(|e| format!("GPU TSDF scratch: {e}"))?,
            );
            let tick = Instant::now();
            super::touch_texture(&gpu, fragment.scratch.as_ref().expect("made above"));
            super::audit::first_use(&"eidos.tsdf.scratch", tick);
            return Ok(true);
        }
        // The mesher's reads: their buffer (a piece's size) and a first
        // readback (its staging), so the first mesh makes neither.
        if self.gathered.is_none() {
            // A piece at its most when there is no host-cached buffer.
            let size = if super::mapped_reads() {
                WARM_GATHER
            } else {
                GATHER_MAX
            };
            grow(&gpu, &mut self.gathered, "eidos.tsdf.gathered", size)?;
            return Ok(true);
        }
        if super::mapped_reads() && self.gathered_cached.is_none() {
            let bytes = GATHER_MAX as u64;
            if let Ok(storage) = super::audit::create(
                &gpu,
                "storage (host-cached)",
                "eidos.tsdf.gathered",
                bytes,
                || GpuStorage::new_host_cached(&gpu.context, bytes, Some("eidos.tsdf.gathered")),
            ) {
                // Every page of the mapping faulted in now, not in a tick.
                let mut pages = vec![0u8; GATHER_MAX];
                let _ = storage.read_mapped(0, &mut pages);
                self.gathered_cached = Some(std::sync::Arc::new(storage));
            }
            return Ok(true);
        }
        if !self.gather_warmed {
            match self.warm_readback.as_mut() {
                None => {
                    let mut readback = Readback::new();
                    self.read_entries(&[0], &[], &[], &mut readback)?;
                    self.warm_readback = Some(readback);
                }
                Some(readback) => {
                    if matches!(
                        readback.poll(),
                        super::ReadState::Ready | super::ReadState::Failed
                    ) {
                        self.warm_readback = None;
                        self.gather_warmed = true;
                    }
                }
            }
            return Ok(true);
        }
        Ok(false)
    }

    /// One piece of the pipelines; false once they are all built.
    fn warm_pipelines(&mut self) -> Result<bool, String> {
        let gpu = self.gpu.clone();
        if self.pipeline.is_none() {
            let compute = format!("{}{}", section("common"), section("compute"));
            self.pipeline = Some(gpu.pipeline_checked("eidos.tsdf", &compute, "integrate")?);
            return Ok(true);
        }
        if self.gather_blocks.is_none() {
            let gather = match self.form {
                SweepForm::Compute => GATHER,
                SweepForm::Fragment => GATHER_ATLAS,
            };
            let mut gathers = gpu
                .pipelines_checked("eidos.tsdf.gather", gather, &["blocks", "seams"])?
                .into_iter();
            self.gather_blocks = gathers.next();
            self.gather_seams = gathers.next();
            return Ok(true);
        }
        if self.form == SweepForm::Fragment && self.fragment.is_none() {
            let ctx = &gpu.context;
            let format = wgpu::TextureFormat::Rgba16Uint;
            let err = |what: &'static str| {
                move |e: daedalus::gpu::GpuError| format!("GPU TSDF {what}: {e}")
            };
            match self.update_pass.take() {
                None => {
                    let source = format!("{}{}", section("common"), section("fragment"));
                    self.update_pass = Some(
                        FragmentPass::new(ctx, &source, &[format]).map_err(err("update pass"))?,
                    );
                }
                Some(update) => {
                    self.fragment = Some(Fragment {
                        update,
                        copy: FragmentPass::new(ctx, section("copy"), &[format])
                            .map_err(err("copy pass"))?,
                        params: gpu.persistent("eidos.tsdf.params", 1152)?,
                        scratch: None,
                    });
                }
            }
            return Ok(true);
        }
        Ok(false)
    }

    /// Pages of `blocks` blocks instead of [`TSDF_PAGE_BLOCKS`] (a multiple of
    /// 64): tests reach several pages with a small volume. Set before the
    /// first submit.
    #[doc(hidden)]
    pub fn set_page_blocks(&mut self, blocks: usize) {
        assert!(
            self.pages.is_empty(),
            "set the page size on an empty volume"
        );
        assert!(
            blocks >= ATLAS_COLS && blocks.is_multiple_of(ATLAS_COLS) && blocks <= TSDF_PAGE_BLOCKS
        );
        self.page_blocks = blocks;
    }

    /// Submit to completion of the last update, milliseconds.
    pub fn gpu_ms(&self) -> f64 {
        self.gpu_ms
    }

    /// Whether an update is in flight.
    pub fn is_pending(&self) -> bool {
        self.ticket.is_some()
    }

    /// Pages the volume spans.
    pub fn pages(&self) -> usize {
        self.pages.len()
    }

    /// Bytes the volume and the scratch atlas take on the GPU.
    pub fn memory_bytes(&self) -> u64 {
        let pages: u64 = self
            .pages
            .iter()
            .map(|p| p.capacity as u64 * BLOCK_BYTES)
            .sum();
        let scratch = self
            .fragment
            .as_ref()
            .and_then(|f| f.scratch.as_ref())
            .map_or(0, |t| u64::from(t.size().0) * u64::from(t.size().1) * 8);
        pages + scratch
    }

    /// Makes room for `blocks` blocks: whole pages, made one at a time as
    /// the volume reaches them (never grown or copied: a page is one bounded
    /// allocation, made on the tick a keyframe first needs it).
    fn reserve(&mut self, blocks: usize) -> Result<(), String> {
        while self.pages.len() * self.page_blocks < blocks.max(1) {
            let page = self.new_page(self.page_blocks)?;
            self.pages.push(page);
        }
        Ok(())
    }

    /// A page of `capacity` blocks in this form.
    fn new_page(&self, capacity: usize) -> Result<Page, String> {
        let gpu = &self.gpu;
        let ctx = &gpu.context;
        let err = |e: daedalus::gpu::GpuError| format!("GPU TSDF page: {e}");
        let mut page = Page {
            buffer: None,
            texture: None,
            update_rects: None,
            copy_rects: None,
            slot_visit: None,
            slot_mirror: Vec::new(),
            uniform: gpu.uniform("eidos.tsdf.page", 16),
            capacity,
        };
        match self.form {
            SweepForm::Compute => {
                let buffer = gpu.persistent("eidos.tsdf.volume", capacity as u64 * BLOCK_BYTES)?;
                super::touch_buffer(gpu, buffer.buffer());
                page.buffer = Some(buffer);
            }
            SweepForm::Fragment => {
                let size = (
                    (ATLAS_COLS * 64) as u32,
                    (capacity.div_ceil(ATLAS_COLS) * 8) as u32,
                );
                let max = gpu.limits.max_texture_dimension_2d;
                if size.0 > max || size.1 > max {
                    return Err(format!(
                        "the GPU volume atlas page needs {}x{} texels, the device allows {max}",
                        size.0, size.1
                    ));
                }
                let created = Instant::now();
                let bytes = u64::from(size.0) * u64::from(size.1) * 8;
                page.texture = Some(
                    super::audit::create(gpu, "texture", "eidos.tsdf.atlas", bytes, || {
                        GpuTexture::new(
                            ctx,
                            size,
                            wgpu::TextureFormat::Rgba16Uint,
                            Some("eidos.tsdf.atlas"),
                        )
                    })
                    .map_err(err)?,
                );
                super::trace(&"tsdf page texture: create", created);
                let tick = Instant::now();
                super::touch_texture(gpu, page.texture.as_ref().expect("made above"));
                super::trace(&"tsdf page texture: first use", tick);
                super::audit::first_use(&"eidos.tsdf.atlas", tick);
                let tick = Instant::now();
                let rects = || FragmentRects::new(ctx, capacity);
                page.update_rects = Some(
                    super::audit::create(gpu, "rects", "tsdf update", capacity as u64 * 16, rects)
                        .map_err(err)?,
                );
                page.copy_rects = Some(
                    super::audit::create(gpu, "rects", "tsdf copy", capacity as u64 * 16, rects)
                        .map_err(err)?,
                );
                page.slot_visit =
                    Some(gpu.persistent("eidos.tsdf.slot_visit", capacity as u64 * 4)?);
                super::trace(&"tsdf page rects and slots: create", tick);
                page.slot_mirror = vec![0; capacity];
            }
        }
        Ok(page)
    }

    /// Starts afresh (a new volume): the old blocks are dropped.
    pub fn clear(&mut self) {
        // The pages and the scratch atlas stay (a new volume's first update
        // takes every block fresh): no allocation on its first tick.
        self.ticket = None;
    }

    /// Whether the pages hold `blocks` blocks (a submit for a volume of
    /// that many makes no page).
    pub fn holds(&self, blocks: usize) -> bool {
        self.pages.len() * self.page_blocks >= blocks.max(1)
    }

    /// Makes pages until they hold `blocks` blocks (the setup's pool, sized
    /// from the map's block budget); how many it made.
    pub fn reserve_pool(&mut self, blocks: usize) -> Result<usize, String> {
        let mut made = 0;
        while self.reserve_ahead(0, blocks)? {
            made += 1;
        }
        Ok(made)
    }

    /// Makes one more page when the volume's `blocks` come within `spare`
    /// blocks of the pages' end (on an idle tick, ahead of the keyframe
    /// that would make it); true when it made one.
    pub fn reserve_ahead(&mut self, blocks: usize, spare: usize) -> Result<bool, String> {
        if self.pipeline.is_none() || (self.pages.len() * self.page_blocks) >= blocks + spare {
            return Ok(false);
        }
        let tick = Instant::now();
        let page = self.new_page(self.page_blocks)?;
        self.pages.push(page);
        super::trace(
            &format_args!("tsdf page ahead ({}, with its first use)", self.pages.len()),
            tick,
        );
        Ok(true)
    }

    /// Uploads the depth image the next [`submit`](Self::submit) folds in
    /// (an earlier tick's work: the submit then sends only the visits).
    pub fn upload_image(&mut self, image: &DepthImage<'_>) -> Result<(), String> {
        let tick = Instant::now();
        let result = self.upload_image_inner(image);
        super::trace(&"tsdf upload", tick);
        result
    }

    fn upload_image_inner(&mut self, image: &DepthImage<'_>) -> Result<(), String> {
        let gpu = self.gpu.clone();
        let (width, height) = (image.width(), image.height());
        let n = width * height;
        // The image: depth, then weight, as f32; grey packed four a word.
        self.scratch.clear();
        for y in 0..height {
            for x in 0..width {
                self.scratch
                    .extend_from_slice(&image.depth(x, y).to_le_bytes());
            }
        }
        if image.has_weight() {
            for y in 0..height {
                for x in 0..width {
                    self.scratch
                        .extend_from_slice(&image.weight(x, y).to_le_bytes());
                }
            }
        }
        let image_buffer = grow_upload(&gpu, &mut self.image, "eidos.tsdf.image", 2 * n * 4)?;
        upload_to(image_buffer, &self.scratch).map_err(|e| format!("GPU image upload: {e}"))?;

        self.scratch.clear();
        if image.has_grey() {
            for y in 0..height {
                for x in 0..width {
                    self.scratch.push(image.grey(x, y).unwrap_or(0));
                }
            }
        }
        self.scratch.resize(n.next_multiple_of(4), 0);
        let greys = grow_upload(
            &gpu,
            &mut self.greys,
            "eidos.tsdf.greys",
            self.scratch.len(),
        )?;
        upload_to(greys, &self.scratch).map_err(|e| format!("GPU grey upload: {e}"))?;

        self.uploaded = Some((width, height, image.has_grey(), image.has_weight()));
        Ok(())
    }

    /// Submits the voxel update `plan` of `volume` (its blocks allocated by
    /// the CPU walk) from `image`, taken by `calibration`. Nothing waits;
    /// [`poll`](Self::poll) says when it is done.
    pub fn submit(
        &mut self,
        volume: &TsdfVolume,
        plan: &UpdatePlan<'_>,
        image: &DepthImage<'_>,
        calibration: &CameraCalibration,
    ) -> Result<(), String> {
        let tick = Instant::now();
        let pages = self.pages.len();
        let result = self.submit_inner(volume, plan, image, calibration);
        super::trace(
            &format_args!(
                "tsdf submit ({} visits, pages {pages} -> {})",
                plan.visit.len(),
                self.pages.len()
            ),
            tick,
        );
        result
    }

    fn submit_inner(
        &mut self,
        volume: &TsdfVolume,
        plan: &UpdatePlan<'_>,
        image: &DepthImage<'_>,
        calibration: &CameraCalibration,
    ) -> Result<(), String> {
        while matches!(self.encode_next_page(), Ok(true)) {}
        while self.submit_part() {}
        if let Some((ticket, _)) = &self.ticket {
            // The warm-up's update, if still on its way (short).
            ticket.wait();
            self.ticket = None;
        }
        // Pipelines `warm` has not built yet, all at once.
        while self.warm_pipelines()? {}
        let gpu = self.gpu.clone();
        let mut encoder = gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("eidos.tsdf"),
            });
        let part_tick = Instant::now();
        self.reserve(volume.block_count())?;
        let (width, height) = (image.width(), image.height());
        // The image, unless `upload_image` sent it already.
        let key = (width, height, image.has_grey(), image.has_weight());
        if self.uploaded.take() != Some(key) {
            self.upload_image(image)?;
            self.uploaded = None;
        }
        let config = plan.config;
        let codec = volume.codec();
        let (r, t) = plan.camera_from_reference;
        let voxel = f64::from(volume.voxel_size());
        // Per visited block: its index and its first voxel's centre in the
        // camera frame, in f64 split as (hi, lo).
        let split = |v: f64| {
            let hi = v as f32;
            (hi, (v - f64::from(hi)) as f32)
        };
        // The visits ordered by page (one draw or dispatch a page).
        let page_blocks = self.page_blocks;
        let mut counts = vec![0usize; self.pages.len()];
        for &block in plan.visit {
            counts[block as usize / page_blocks] += 1;
        }
        let mut starts: Vec<usize> = counts
            .iter()
            .scan(0, |at, &c| {
                let start = *at;
                *at += c;
                Some(start)
            })
            .collect();
        let ranges: Vec<(usize, usize)> =
            starts.iter().copied().zip(counts.iter().copied()).collect();
        self.order.clear();
        self.order.resize(plan.visit.len(), 0);
        for &block in plan.visit {
            let page = block as usize / page_blocks;
            self.order[starts[page]] = block;
            starts[page] += 1;
        }
        super::trace(&"tsdf submit part: order", part_tick);
        let part_tick = Instant::now();
        let coords = volume.block_coords();
        self.scratch.clear();
        for &block in &self.order {
            let c = coords[block as usize];
            let origin = c.map(|c| (f64::from(c) * 8.0 + 0.5) * voxel);
            let o = [0, 1, 2]
                .map(|i| r[i][0] * origin[0] + r[i][1] * origin[1] + r[i][2] * origin[2] + t[i]);
            let (hx, lx) = split(o[0]);
            let (hy, ly) = split(o[1]);
            let (hz, lz) = split(o[2]);
            for w in [
                block,
                hx.to_bits(),
                hy.to_bits(),
                hz.to_bits(),
                0,
                lx.to_bits(),
                ly.to_bits(),
                lz.to_bits(),
            ] {
                self.scratch.extend_from_slice(&w.to_le_bytes());
            }
        }
        let visits = grow_upload(
            &gpu,
            &mut self.visits,
            "eidos.tsdf.visits",
            self.scratch.len(),
        )?;
        upload_to(visits, &self.scratch).map_err(|e| format!("GPU visit upload: {e}"))?;

        let image_buffer = self.image.as_ref().ok_or("no GPU TSDF image")?;
        let greys = self.greys.as_ref().ok_or("no GPU TSDF image")?;
        super::trace(&"tsdf submit part: visits", part_tick);
        let part_tick = Instant::now();
        // The depth bounds pyramid, the levels one after the other.
        self.scratch.clear();
        let mut levels = [[0u32; 4]; 16];
        let mut first = 0u32;
        for (l, (across, tiles)) in plan.bounds.iter().take(16).enumerate() {
            levels[l] = [*across as u32, first, 0, 0];
            for &(near, far) in tiles {
                self.scratch.extend_from_slice(&near.to_le_bytes());
                self.scratch.extend_from_slice(&far.to_le_bytes());
            }
            first += tiles.len() as u32;
        }
        let bounds = grow_upload(
            &gpu,
            &mut self.bounds,
            "eidos.tsdf.bounds",
            self.scratch.len(),
        )?;
        upload_to(bounds, &self.scratch).map_err(|e| format!("GPU bounds upload: {e}"))?;

        // The parameters.
        let (i, d) = (calibration.intrinsics, calibration.distortion);
        let fisheye = calibration.lens_model == LensModel::Fisheye;
        let focal = i.fx.abs().max(i.fy.abs()) as f32;
        let flags = u32::from(fisheye)
            | u32::from(codec.store_grey) << 1
            | u32::from(image.has_grey()) << 2
            | u32::from(image.has_weight()) << 3
            | u32::from(config.free_space_carving) << 4
            | u32::from(config.weight_dropoff) << 5;
        let mut words: Vec<u32> = vec![
            width as u32,
            height as u32,
            plan.visit.len() as u32,
            plan.new_from as u32,
            flags,
            plan.bounds.len().min(16) as u32,
            plan.bounds_tile_shift as u32,
            page_blocks as u32,
        ];
        let truncation = volume.config().truncation;
        for f in [
            config.min_depth,
            config.max_depth,
            truncation,
            volume.voxel_size(),
            codec.max_weight,
            codec.weight_scale,
            config.silhouette_weight,
            focal,
        ] {
            words.push(f.to_bits());
        }
        let lens = if fisheye {
            [
                i.fx, i.fy, i.cx, i.cy, i.skew, d.k1, d.k2, d.k3, d.k4, 0.0, 0.0, 0.0, 0.0, 0.0,
                0.0, 0.0,
            ]
        } else {
            [
                i.fx, i.fy, i.cx, i.cy, i.skew, d.k1, d.k2, d.k3, d.k4, d.k5, d.k6, d.p1, d.p2,
                0.0, 0.0, 0.0,
            ]
        };
        words.extend(lens.iter().map(|&v| (v as f32).to_bits()));
        for l in levels {
            words.extend_from_slice(&l);
        }
        // k * step for each axis, as (hi, lo): step_a = column a of the
        // rotation times the voxel size.
        for axis in 0..3 {
            let step = [r[0][axis] * voxel, r[1][axis] * voxel, r[2][axis] * voxel];
            let mut his = Vec::new();
            let mut los = Vec::new();
            for k in 0..8 {
                let v = step.map(|s| s * k as f64);
                let parts = v.map(split);
                his.push([parts[0].0, parts[1].0, parts[2].0, 0.0]);
                los.push([parts[0].1, parts[1].1, parts[2].1, 0.0]);
            }
            for v in his.iter().chain(&los) {
                words.extend(v.iter().map(|f| f.to_bits()));
            }
        }
        let audit_t4 = std::time::Instant::now();
        gpu.queue
            .write_buffer(&self.params, 0, &super::invert::words_bytes(&words));
        super::audit::copied(
            super::audit::CopyKind::WriteBuffer,
            concat!(file!(), ":", line!()),
            (words.len() * 4) as u64,
            Some(audit_t4),
        );

        super::trace(&"tsdf submit part: bounds and params", part_tick);
        let part_tick = Instant::now();
        match self.fragment.as_mut() {
            Some(fragment) => {
                let params = super::invert::words_bytes(&words);
                let audit_t5 = std::time::Instant::now();
                fragment
                    .params
                    .write(0, &params)
                    .map_err(|e| format!("GPU TSDF params: {e}"))?;
                super::audit::copied(
                    super::audit::CopyKind::WriteBuffer,
                    concat!(file!(), ":", line!()),
                    (params.len()) as u64,
                    Some(audit_t5),
                );
                // The scratch atlas: a tile per visit.
                let rows = plan.visit.len().div_ceil(ATLAS_COLS).max(1) * 8;
                let max = gpu.limits.max_texture_dimension_2d as usize;
                if rows > max {
                    return Err(format!(
                        "{} blocks visited at once, the GPU scratch atlas holds {}",
                        plan.visit.len(),
                        max / 8 * ATLAS_COLS
                    ));
                }
                if fragment
                    .scratch
                    .as_ref()
                    .is_none_or(|t| (t.size().1 as usize) < rows)
                {
                    let rows = rows.next_power_of_two().min(max / 8 * 8);
                    fragment.scratch = Some(
                        super::audit::create(
                            &gpu,
                            "texture (grown)",
                            "eidos.tsdf.scratch",
                            (ATLAS_COLS * 64 * rows * 8) as u64,
                            || {
                                GpuTexture::new(
                                    &gpu.context,
                                    ((ATLAS_COLS * 64) as u32, rows as u32),
                                    wgpu::TextureFormat::Rgba16Uint,
                                    Some("eidos.tsdf.scratch"),
                                )
                            },
                        )
                        .map_err(|e| format!("GPU TSDF scratch: {e}"))?,
                    );
                }
                // A page's draws a unit: encoded on later polls (one each)
                // with `split_submit`, all here otherwise.
                self.page_queue.clear();
                for (index, &(first, count)) in ranges.iter().enumerate() {
                    if count > 0 {
                        self.page_queue.push_back((index, first, count));
                    }
                }
                if super::split_submit() {
                    let next = gpu
                        .device
                        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                            label: Some("eidos.tsdf"),
                        });
                    self.encoded
                        .push_back(std::mem::replace(&mut encoder, next).finish());
                } else {
                    while let Some((index, first, count)) = self.page_queue.pop_front() {
                        self.encode_page(&mut encoder, index, first, count)?;
                    }
                }
            }
            None => {
                let pipeline = self.pipeline.as_ref().ok_or("GPU TSDF kernel not built")?;
                let mut groups = Vec::new();
                for (index, page) in self.pages.iter().enumerate() {
                    let (first, count) = ranges[index];
                    if count == 0 {
                        continue;
                    }
                    let audit_t9 = std::time::Instant::now();
                    gpu.queue.write_buffer(
                        &page.uniform,
                        0,
                        &super::invert::words_bytes(&[first as u32, count as u32, 0, 0]),
                    );
                    super::audit::copied(
                        super::audit::CopyKind::WriteBuffer,
                        concat!(file!(), ":", line!()),
                        16,
                        Some(audit_t9),
                    );
                    let group = gpu.bind_at(
                        pipeline,
                        &[
                            (0, &self.params),
                            (1, visits.buffer()),
                            (2, image_buffer.buffer()),
                            (3, greys.buffer()),
                            (4, bounds.buffer()),
                            (5, page.buffer.as_ref().expect("a buffer page").buffer()),
                            (6, &page.uniform),
                        ],
                    );
                    groups.push((group, count));
                }
                let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                    label: Some("eidos.tsdf.integrate"),
                    timestamp_writes: None,
                });
                pass.set_pipeline(pipeline);
                for (group, count) in &groups {
                    pass.set_bind_group(0, group, &[]);
                    let (x, y) = workgroups(*count as u32);
                    pass.dispatch_workgroups(x, y, 1);
                }
            }
        }
        super::trace(&"tsdf submit part: pages and encode", part_tick);
        let part_tick = Instant::now();
        let commands = encoder.finish();
        if super::split_submit() {
            // The queue's submissions on the next polls, one each.
            self.encoded.push_back(commands);
        } else {
            self.queue_submit(commands);
        }
        super::trace(&"tsdf submit part: submit", part_tick);
        Ok(())
    }

    /// Encodes page `index`'s update and copy draws (`count` visits from
    /// `first` of the visit order) into `encoder` (the fragment form).
    fn encode_page(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        index: usize,
        first: usize,
        count: usize,
    ) -> Result<(), String> {
        let page_blocks = self.page_blocks;
        let fragment = self.fragment.as_mut().ok_or("no fragment TSDF")?;
        let scratch = fragment.scratch.as_ref().ok_or("no GPU TSDF scratch")?;
        let visits = self.visits.as_ref().ok_or("no GPU TSDF visits")?;
        let image_buffer = self.image.as_ref().ok_or("no GPU TSDF image")?;
        let greys = self.greys.as_ref().ok_or("no GPU TSDF image")?;
        let bounds = self.bounds.as_ref().ok_or("no GPU TSDF bounds")?;
        let page = &mut self.pages[index];
        let err = |e: daedalus::gpu::GpuError| format!("GPU TSDF pass: {e}");
        let tile = |i: usize| {
            [
                ((i % ATLAS_COLS) * 64) as u32,
                ((i / ATLAS_COLS) * 8) as u32,
                64,
                8,
            ]
        };
        let texture = page.texture.as_ref().expect("an atlas page");
        let visits_here = &self.order[first..first + count];
        let update: Vec<[u32; 4]> = (first..first + count).map(tile).collect();
        let copy: Vec<[u32; 4]> = visits_here
            .iter()
            .map(|&b| tile(b as usize % page_blocks))
            .collect();
        let (mut lo, mut hi) = (usize::MAX, 0);
        for (i, &b) in visits_here.iter().enumerate() {
            let slot = b as usize % page_blocks;
            page.slot_mirror[slot] = (first + i) as u32;
            lo = lo.min(slot);
            hi = hi.max(slot);
        }
        let slot_visit = page.slot_visit.as_ref().expect("an atlas page");
        let audit_t6 = std::time::Instant::now();
        slot_visit
            .write(
                lo as u64 * 4,
                &super::invert::words_bytes(&page.slot_mirror[lo..=hi]),
            )
            .map_err(|e| format!("GPU TSDF slots: {e}"))?;
        super::audit::copied(
            super::audit::CopyKind::WriteBuffer,
            concat!(file!(), ":", line!()),
            ((hi + 1 - lo) * 4) as u64,
            Some(audit_t6),
        );
        let update_rects = page.update_rects.as_mut().expect("an atlas page");
        let audit_t7 = std::time::Instant::now();
        update_rects.write(scratch.size(), &update).map_err(err)?;
        super::audit::copied(
            super::audit::CopyKind::WriteBuffer,
            concat!(file!(), ":", line!()),
            (std::mem::size_of_val(&update[..])) as u64,
            Some(audit_t7),
        );
        let copy_rects = page.copy_rects.as_mut().expect("an atlas page");
        let audit_t8 = std::time::Instant::now();
        copy_rects.write(texture.size(), &copy).map_err(err)?;
        super::audit::copied(
            super::audit::CopyKind::WriteBuffer,
            concat!(file!(), ":", line!()),
            (std::mem::size_of_val(&copy[..])) as u64,
            Some(audit_t8),
        );
        let bound = fragment
            .update
            .bind(
                &[texture],
                &[&fragment.params, visits, image_buffer, greys, bounds],
            )
            .map_err(err)?;
        fragment
            .update
            .encode_rects(encoder, &bound, update_rects, &[scratch], true)
            .map_err(err)?;
        let bound = fragment.copy.bind(&[scratch], &[slot_visit]).map_err(err)?;
        fragment
            .copy
            .encode_rects(encoder, &bound, copy_rects, &[texture], true)
            .map_err(err)?;
        Ok(())
    }

    /// Encodes the next page of the update in progress (see `encode_page`);
    /// true while pages are left.
    fn encode_next_page(&mut self) -> Result<bool, String> {
        let Some((index, first, count)) = self.page_queue.pop_front() else {
            return Ok(false);
        };
        let tick = Instant::now();
        let mut encoder = self
            .gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("eidos.tsdf"),
            });
        self.encode_page(&mut encoder, index, first, count)?;
        self.encoded.push_back(encoder.finish());
        super::trace(&"tsdf encode (page)", tick);
        Ok(true)
    }

    /// Gives an encoded update to the queue.
    fn queue_submit(&mut self, commands: wgpu::CommandBuffer) {
        let tick = Instant::now();
        let ticket = self.gpu.submit_ticket([commands]);
        super::trace(&"tsdf queue submit", tick);
        super::timeline(&"tsdf update submit");
        self.ticket = Some((ticket, Instant::now()));
    }

    /// Gives the next encoded part of an update to the queue; the last one
    /// carries the update's ticket. True while parts are left.
    fn submit_part(&mut self) -> bool {
        let Some(commands) = self.encoded.pop_front() else {
            return false;
        };
        if self.encoded.is_empty() {
            self.queue_submit(commands);
            false
        } else {
            let tick = Instant::now();
            self.gpu.submit([commands]);
            super::trace(&"tsdf queue submit (part)", tick);
            true
        }
    }

    /// Whether an update is encoded and waiting for its queue submission
    /// (the next [`poll`](Self::poll) submits it).
    pub fn has_encoded(&self) -> bool {
        !self.encoded.is_empty() || !self.page_queue.is_empty()
    }

    /// True once the update in flight is done (one non-blocking poll); also
    /// with none in flight. An update that could not be encoded (a lost
    /// device) is abandoned and counts as done; [`poll_checked`](Self::poll_checked)
    /// says so instead.
    pub fn poll(&mut self) -> bool {
        self.poll_checked().unwrap_or(true)
    }

    /// As [`poll`](Self::poll), with an update that could not be encoded (a
    /// lost device) an `Err`: the update is abandoned, the volume's voxels
    /// are not to be trusted.
    pub fn poll_checked(&mut self) -> Result<bool, String> {
        match self.encode_next_page() {
            Ok(true) => return Ok(false),
            Ok(false) => {}
            Err(e) => {
                super::trace(&format_args!("tsdf encode failed: {e}"), Instant::now());
                self.page_queue.clear();
                self.encoded.clear();
                self.ticket = None;
                return Err(format!("GPU volume update not encoded: {e}"));
            }
        }
        if !self.encoded.is_empty() {
            self.submit_part();
            return Ok(false);
        }
        Ok(match &self.ticket {
            None => true,
            Some((ticket, start)) => {
                if ticket.try_complete().is_some() {
                    super::timeline(&"tsdf update ready");
                    self.gpu_ms = start.elapsed().as_secs_f64() * 1e3;
                    self.ticket = None;
                    true
                } else {
                    false
                }
            }
        })
    }

    /// Blocks until the update in flight is done (benches, tests, the
    /// whole-keyframe mode).
    pub fn wait(&mut self) {
        while matches!(self.encode_next_page(), Ok(true)) {}
        while self.submit_part() {}
        if let Some((ticket, _)) = &self.ticket {
            ticket.wait();
        }
        self.poll();
    }

    /// Packs, after the work submitted so far, the whole blocks `blocks`
    /// and then the seam voxels of `seams` (block and reach, as
    /// [`eidos_reconstruction::MeshReads`] lists them), both ascending by
    /// block, side by side in that order: a block in the layout of
    /// [`TsdfVolume::block_words`], then each seam's voxels
    /// (`MeshReads::seam_voxels`), two words each. One packing pass a page
    /// and kind on the GPU. Returns the packed bytes; read them with
    /// [`read_entries`](Self::read_entries), a piece at a time.
    /// `seam_lens` holds each seam's voxel count (`MeshReads::seam_len`).
    pub fn start_gather(
        &mut self,
        blocks: &[u32],
        seams: &[[u32; 2]],
        seam_lens: &[u32],
    ) -> Result<usize, String> {
        debug_assert!(blocks.is_sorted() && seams.is_sorted());
        debug_assert_eq!(seams.len(), seam_lens.len());
        if blocks.is_empty() && seams.is_empty() {
            return Ok(0);
        }
        while self.warm_pipelines()? {}
        if self.pages.is_empty() {
            return Err("no GPU volume".into());
        }
        let gpu = self.gpu.clone();
        let page_blocks = self.page_blocks as u32;
        let align = gpu.limits.min_storage_buffer_offset_alignment.max(16) as usize;
        // The list segments, each at an aligned offset: (page, seams,
        // byte offset, entries).
        let mut segments: Vec<(usize, bool, usize, usize)> = Vec::new();
        self.scratch.clear();
        let mut out_word = 0usize;
        let mut segment = |scratch: &mut Vec<u8>,
                           page: usize,
                           is_seams: bool,
                           words: &[u32],
                           count: usize,
                           first: usize| {
            scratch.resize(scratch.len().next_multiple_of(align), 0);
            let offset = scratch.len();
            for w in [count as u32, first as u32, 0, 0] {
                scratch.extend_from_slice(&w.to_le_bytes());
            }
            for w in words {
                scratch.extend_from_slice(&w.to_le_bytes());
            }
            segments.push((page, is_seams, offset, count));
        };
        let mut at = 0;
        while at < blocks.len() {
            let page = (blocks[at] / page_blocks) as usize;
            let end = at + blocks[at..].partition_point(|&b| (b / page_blocks) as usize == page);
            let words: Vec<u32> = blocks[at..end].iter().map(|b| b % page_blocks).collect();
            segment(&mut self.scratch, page, false, &words, end - at, out_word);
            out_word += (end - at) * 2 * BLOCK_VOXELS;
            at = end;
        }
        let mut at = 0;
        while at < seams.len() {
            let page = (seams[at][0] / page_blocks) as usize;
            let end = at + seams[at..].partition_point(|s| (s[0] / page_blocks) as usize == page);
            let mut words = Vec::with_capacity(3 * (end - at));
            for (&[block, reach], &len) in seams[at..end].iter().zip(&seam_lens[at..end]) {
                words.extend([block % page_blocks, reach, out_word as u32]);
                out_word += 2 * len as usize;
            }
            segment(&mut self.scratch, page, true, &words, end - at, 0);
            at = end;
        }
        let len = out_word * 4;
        // The read lists at their most for a piece (made once, at warm-up).
        let list = grow_upload(
            &gpu,
            &mut self.list,
            "eidos.tsdf.list",
            self.scratch.len().max(LIST_BYTES),
        )?;
        upload_to(list, &self.scratch).map_err(|e| format!("GPU list upload: {e}"))?;

        let list = self.list.as_ref().expect("made above");
        // Into the host-cached buffer when the piece fits it, else a device
        // buffer read through a staging copy.
        let cached = self
            .gathered_cached
            .as_ref()
            .filter(|c| len as u64 <= c.size())
            .cloned();
        let out = match &cached {
            Some(c) => c.as_ref(),
            None => grow(&gpu, &mut self.gathered, "eidos.tsdf.gathered", len)?,
        };
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("eidos.tsdf.gather"),
                timestamp_writes: None,
            });
            for &(page, is_seams, offset, count) in &segments {
                let (pipeline, entry_words) = if is_seams {
                    (self.gather_seams.as_ref().expect("built"), 3)
                } else {
                    (self.gather_blocks.as_ref().expect("built"), 1)
                };
                let page = &self.pages[page];
                let source = match (&page.texture, &page.buffer) {
                    (Some(texture), _) => wgpu::BindingResource::TextureView(texture.view()),
                    (None, Some(buffer)) => buffer.buffer().as_entire_binding(),
                    (None, None) => return Err("an empty GPU volume page".into()),
                };
                let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("eidos.tsdf.gather"),
                    layout: &pipeline.get_bind_group_layout(0),
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 0,
                            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                                buffer: list.buffer(),
                                offset: offset as u64,
                                size: wgpu::BufferSize::new((16 + 4 * entry_words * count) as u64),
                            }),
                        },
                        wgpu::BindGroupEntry {
                            binding: 1,
                            resource: source,
                        },
                        wgpu::BindGroupEntry {
                            binding: 2,
                            resource: out.buffer().as_entire_binding(),
                        },
                    ],
                });
                pass.set_pipeline(pipeline);
                pass.set_bind_group(0, &group, &[]);
                let (x, y) = workgroups(count as u32);
                pass.dispatch_workgroups(x, y, 1);
            }
        }
        let ticket = gpu.submit_ticket([encoder.finish()]);
        self.gather_ticket = cached.is_some().then(|| std::sync::Arc::new(ticket));
        super::timeline(&format_args!("tsdf gather submit"));
        Ok(len)
    }

    /// Packs `blocks` and `seams` (as [`start_gather`](Self::start_gather))
    /// and starts reading them back: a piece of a mesh's reads, its buffer
    /// and staging no larger than the piece. Returns the bytes.
    pub fn read_entries(
        &mut self,
        blocks: &[u32],
        seams: &[[u32; 2]],
        seam_lens: &[u32],
        readback: &mut Readback,
    ) -> Result<usize, String> {
        let len = self.start_gather(blocks, seams, seam_lens)?;
        if len > 0 {
            match (self.gather_ticket.take(), &self.gathered_cached) {
                (Some(ticket), Some(cached)) => {
                    readback.start_mapped_in_place(cached.clone(), ticket, len);
                }
                _ => readback.start(self.gathered.as_ref().expect("gathered"), len)?,
            }
        }
        Ok(len)
    }

    /// The packed reads of [`start_gather`](Self::start_gather), waited for
    /// (tests and benches).
    pub fn gather_blocking(
        &mut self,
        blocks: &[u32],
        seams: &[[u32; 2]],
    ) -> Result<Vec<u8>, String> {
        let lens: Vec<u32> = seams
            .iter()
            .map(|s| eidos_reconstruction::MeshReads::seam_len(s[1]) as u32)
            .collect();
        let len = self.start_gather(blocks, seams, &lens)?;
        if len == 0 {
            return Ok(Vec::new());
        }
        let mut readback = Readback::new();
        match (self.gather_ticket.take(), &self.gathered_cached) {
            (Some(ticket), Some(cached)) => readback.start_mapped(cached.clone(), ticket, len),
            _ => readback.start(self.gathered.as_ref().expect("gathered"), len)?,
        }
        match readback.wait() {
            super::ReadState::Ready => {
                super::audit::copied(
                    super::audit::CopyKind::CpuScratch,
                    "tsdf gather to_vec",
                    readback.bytes().len() as u64,
                    None,
                );
                Ok(readback.bytes().to_vec())
            }
            _ => Err("GPU volume readback failed".into()),
        }
    }
}

/// A storage buffer of at least `bytes`, grown (not kept) as needed.
/// [`grow`] for a buffer the CPU writes and the GPU reads: host-mapped where
/// the device allows it (written in place, no staging copy and no queue
/// copy; see [`super::mapped_uploads`]), a device buffer otherwise. Grown
/// to the largest size asked for.
fn grow_upload<'a>(
    gpu: &GpuDevice,
    slot: &'a mut Option<GpuStorage>,
    label: &str,
    bytes: usize,
) -> Result<&'a GpuStorage, String> {
    let need = (bytes as u64).max(16).next_multiple_of(16);
    if super::mapped_uploads()
        && slot
            .as_ref()
            .is_none_or(|s| !s.is_host_mapped() || s.size() < need)
    {
        let made = super::audit::create(gpu, "storage (host-mapped)", label, need, || {
            GpuStorage::new_host_mapped(&gpu.context, need, Some(label))
        });
        if let Ok(storage) = made {
            *slot = Some(storage);
            return Ok(slot.as_ref().expect("made above"));
        }
        // No host-mapped memory here (not Vulkan): a device buffer.
    }
    grow(gpu, slot, label, bytes)
}

/// Writes `bytes` at the start of `storage`: in place when it is host-mapped
/// (the caller keeps GPU work off it: the update before this one is done),
/// through the queue otherwise (padded to whole words).
fn upload_to(storage: &GpuStorage, bytes: &[u8]) -> Result<(), String> {
    let tick = Instant::now();
    if storage.is_host_mapped() {
        storage.write_mapped(0, bytes).map_err(|e| e.to_string())?;
        super::audit::copied(
            super::audit::CopyKind::WriteMapped,
            "tsdf upload, mapped",
            bytes.len() as u64,
            Some(tick),
        );
    } else {
        storage.write(0, bytes).map_err(|e| e.to_string())?;
        super::audit::copied(
            super::audit::CopyKind::WriteBuffer,
            "tsdf upload, queue",
            bytes.len() as u64,
            Some(tick),
        );
    }
    Ok(())
}

fn grow<'a>(
    gpu: &GpuDevice,
    slot: &'a mut Option<GpuStorage>,
    label: &str,
    bytes: usize,
) -> Result<&'a GpuStorage, String> {
    let bytes = (bytes as u64).max(16).next_multiple_of(16);
    match slot {
        Some(storage) => {
            if storage.size() < bytes {
                super::audit::create(gpu, "storage (grown)", label, bytes, || {
                    storage.ensure_size(bytes)
                })
                .map_err(|e| format!("GPU storage {label}: {e}"))?;
            }
        }
        None => *slot = Some(gpu.persistent(label, bytes)?),
    }
    Ok(slot.as_ref().expect("made above"))
}
