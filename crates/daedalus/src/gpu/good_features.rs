//! `features.detect` on the GPU (`shaders/good_features.wgsl`): the corner
//! response maps ([`eidos_features::corner_min_eigen_val`],
//! [`eidos_features::corner_harris`]: OpenCV's running box sums in the CPU's
//! f64 order, in soft f64), good features to track
//! ([`GoodFeatures::detect`](eidos_features::GoodFeatures::detect): the
//! quality threshold, the 3x3 peaks, the strongest-first order and the
//! minimum-distance walk) and the region search
//! ([`GoodFeatures::detect_region`](eidos_features::GoodFeatures::detect_region):
//! the f32 reach bound with exact box sums where it passes, or the
//! sub-image's map).
//!
//! The map runs in bands of rows: each band's row sums are one serial chain
//! per row and the column sums one chain per column carried across bands,
//! so no step differs from the CPU's rounding. The greedy minimum-distance
//! walk is a fixed point: a candidate is taken exactly when no taken
//! stronger candidate lies within the distance, decided in rounds over the
//! CPU's grid cells until none is undecided.
//!
//! Refused where the CPU runs: images of 2^28 pixels or more, and a NaN
//! region threshold (the CPU's two region routes treat it differently).
//! `tests/backend_conformance.rs` holds every op to the CPU, value for value;
//! written, untested on board.

use eidos_features::{CornerMeasure, GoodFeaturesConfig, KeyPoint, MAX_BLOCK_SIZE};
use eidos_frame::BorrowedLuma;

use super::GpuDevice;
use super::filter_common::groups;
use super::kernel::{ComputeKernel, Dispatch, bytes_u32};

const SOURCE: &str = concat!(
    include_str!("shaders/exact.wgsl"),
    include_str!("shaders/wide.wgsl"),
    include_str!("shaders/good_features.wgsl")
);

const SRC: usize = 0;
const ROW_SUMS: usize = 1;
const COLUMNS: usize = 2;
const VALUES: usize = 3;
const MISC: usize = 4;
const SCAN: usize = 5;
const SUMS: usize = 6;
const KEYS: usize = 7;
const CELL_KEYS: usize = 8;
const CELLS: usize = 9;
const STATES: usize = 10;
const TAKEN: usize = 11;
const STAGE: usize = 12;
const SLOTS: usize = 13;

const ROW_SUMS_ENTRY: usize = 0;
const COLUMNS_ENTRY: usize = 1;
const MAX_BLOCKS: usize = 2;
const MAX_TOTAL: usize = 3;
const SCAN_BLOCKS: usize = 4;
const SCAN_SUMS: usize = 5;
const SCAN_ADD: usize = 6;
const EMIT_PEAKS: usize = 7;
const SORT_PAD: usize = 8;
const SORT_DESC: usize = 9;
const CELL_INIT: usize = 10;
const SORT_CELLS: usize = 11;
const CELLS_CLEAR: usize = 12;
const CELL_RANGES: usize = 13;
const STATES_CLEAR: usize = 14;
const SELECT_ROUND: usize = 15;
const PENDING_BLOCKS: usize = 16;
const PENDING_TOTAL: usize = 17;
const EMIT_KEPT: usize = 18;
const RING_VALUES: usize = 19;

const PARAMS_LEN: u64 = 160;

const SOURCE_PEAKS: u32 = 0;
const SOURCE_KEPT: u32 = 1;

/// The misc words: the threshold, the pending count, then block partials.
const MISC_THRESHOLD: usize = 1;
const MISC_PENDING: usize = 2;
const MISC_PARTIALS: usize = 16;

/// Output rows per band of the map.
const BAND_ROWS: usize = 64;
/// Selection rounds per submission (even: the states end in their first
/// half).
const ROUNDS: usize = 8;
/// The largest image the kernels index (32-bit pixel indices with room).
pub const GPU_GOOD_FEATURES_MAX_PIXELS: usize = 1 << 28;

/// The uniform block (the shader's `Params`).
#[derive(Clone, Copy, Default)]
struct Params {
    size: [u32; 4],
    resp: [u32; 4],
    band: [u32; 4],
    view: [u32; 4],
    win: [u32; 4],
    origin: [u32; 4],
    scan: [u32; 4],
    sort: [u32; 4],
    sel: [u32; 4],
    dist: [u32; 4],
}

impl Params {
    fn bytes(&self) -> Vec<u8> {
        [
            self.size,
            self.resp,
            self.band,
            self.view,
            self.win,
            self.origin,
            self.scan,
            self.sort,
            self.sel,
            self.dist,
        ]
        .iter()
        .flatten()
        .flat_map(|v| v.to_le_bytes())
        .collect()
    }
}

/// Dispatches with a uniform block each.
#[derive(Default)]
struct Plan {
    blocks: Vec<Vec<u8>>,
    dispatches: Vec<Dispatch>,
}

impl Plan {
    fn push(&mut self, params: &Params, entry: usize, groups: u32) {
        self.blocks.push(params.bytes());
        self.dispatches.push(Dispatch { entry, groups });
    }
}

fn f64_words(v: f64) -> [u32; 2] {
    let bits = v.to_bits();
    [bits as u32, (bits >> 32) as u32]
}

/// The value a sort key's high word was made from (the CPU's `key_value`).
fn key_value(ordered: u32) -> f32 {
    f32::from_bits(if ordered >> 31 == 1 {
        ordered & !(1 << 31)
    } else {
        !ordered
    })
}

/// [`eidos_features::GoodFeatures`] and the corner response maps on the
/// GPU, with their buffers kept across calls.
pub struct GpuGoodFeatures {
    kernel: ComputeKernel,
    tight: Vec<u8>,
}

impl GpuGoodFeatures {
    pub fn new(gpu: &GpuDevice) -> Result<Self, String> {
        Ok(Self {
            kernel: ComputeKernel::new(
                gpu,
                "eidos.features.good_features",
                SOURCE,
                &[
                    ("row_sums", &[SRC, ROW_SUMS]),
                    ("columns", &[ROW_SUMS, COLUMNS, VALUES]),
                    ("max_blocks", &[VALUES, MISC]),
                    ("max_total", &[MISC]),
                    ("scan_blocks", &[VALUES, MISC, SCAN, SUMS, STATES]),
                    ("scan_sums", &[SUMS]),
                    ("scan_add", &[SCAN, SUMS]),
                    ("emit_peaks", &[VALUES, MISC, SCAN, KEYS]),
                    ("sort_pad", &[KEYS]),
                    ("sort_desc", &[KEYS]),
                    ("cell_init", &[KEYS, CELL_KEYS]),
                    ("sort_cells", &[CELL_KEYS]),
                    ("cells_clear", &[CELLS]),
                    ("cell_ranges", &[CELL_KEYS, CELLS]),
                    ("states_clear", &[STATES]),
                    ("select_round", &[KEYS, CELL_KEYS, CELLS, STATES]),
                    ("pending_blocks", &[MISC, STATES]),
                    ("pending_total", &[MISC]),
                    ("emit_kept", &[SCAN, KEYS, STATES, TAKEN]),
                    ("ring_values", &[SRC, VALUES, MISC]),
                ],
                PARAMS_LEN,
                SLOTS,
            )?,
            tight: Vec::new(),
        })
    }

    /// `corner_min_eigen_val` (or `corner_harris` with `measure`) of
    /// `image` with `block_size` into `out` (row-major).
    pub fn response_map(
        &mut self,
        gpu: &GpuDevice,
        image: BorrowedLuma<'_>,
        block_size: u32,
        measure: CornerMeasure,
        out: &mut Vec<f32>,
    ) -> Result<(), String> {
        check_block(block_size)?;
        let (width, height) = (image.width(), image.height());
        let params = self.upload(gpu, image, block_size, measure)?;
        let mut plan = Plan::default();
        self.plan_map(gpu, &params, &mut plan)?;
        let read = self.kernel.run_blocks(
            gpu,
            STAGE,
            &plan.blocks,
            &plan.dispatches,
            &[(VALUES, width * height * 4)],
        )?;
        out.clear();
        out.extend(bytes_u32(&read[0]).map(f32::from_bits));
        Ok(())
    }

    /// The corners of `image` with `config`, replacing `out`, strongest
    /// first: as [`GoodFeatures::detect`](eidos_features::GoodFeatures::detect).
    pub fn detect(
        &mut self,
        gpu: &GpuDevice,
        image: BorrowedLuma<'_>,
        config: GoodFeaturesConfig,
        out: &mut Vec<KeyPoint>,
    ) -> Result<(), String> {
        validate(config)?;
        out.clear();
        let (width, height) = (image.width(), image.height());
        let n = width * height;
        let mut params = self.upload(gpu, image, config.block_size, measure_of(config))?;
        let mut plan = Plan::default();
        self.plan_map(gpu, &params, &mut plan)?;
        let blocks = n.div_ceil(256);
        self.kernel
            .reserve(gpu, MISC, ((MISC_PARTIALS + blocks) * 4) as u64)?;
        params.view = [width as u32, height as u32, n as u32, width as u32];
        params.origin = [0, 0, blocks as u32, 0];
        params.dist[2..].copy_from_slice(&f64_words(config.quality_level));
        plan.push(&params, MAX_BLOCKS, blocks as u32);
        plan.push(&params, MAX_TOTAL, 1);
        // The peaks: one pixel in from every border.
        params.win = if width >= 3 && height >= 3 {
            [1, 1, width as u32 - 1, height as u32 - 1]
        } else {
            [0; 4]
        };
        let found = self.scan(gpu, &mut params, plan, SOURCE_PEAKS, n)?;
        if found == 0 {
            return Ok(());
        }
        // The candidates, strongest first.
        let padded = found.next_power_of_two();
        self.kernel.reserve(gpu, KEYS, (padded * 8) as u64)?;
        params.sort = [0, 0, padded as u32, found as u32];
        let mut plan = Plan::default();
        plan.push(&params, EMIT_PEAKS, groups(n, 64));
        plan.push(&params, SORT_PAD, groups(padded, 64));
        sort_steps(&mut plan, &mut params, padded, SORT_DESC);
        let max_corners = config.max_corners as usize;
        let limit = if max_corners > 0 {
            max_corners.min(found)
        } else {
            found
        };
        let block = config.block_size as f32;
        let push = |out: &mut Vec<KeyPoint>, key: &[u32; 2]| {
            let index = key[1] as usize;
            let mut keypoint = KeyPoint::new((index % width) as f32, (index / width) as f32, block);
            keypoint.response = key_value(key[0]);
            out.push(keypoint);
        };
        if config.min_distance < 1.0 {
            let read = self.kernel.run_blocks(
                gpu,
                STAGE,
                &plan.blocks,
                &plan.dispatches,
                &[(KEYS, limit * 8)],
            )?;
            let words: Vec<u32> = bytes_u32(&read[0]).collect();
            for key in words.as_chunks::<2>().0 {
                push(out, key);
            }
            return Ok(());
        }
        // The CPU's grid of `round(min_distance)` cells (a cell past both
        // sides gives the same single cell).
        let side = width.max(height);
        let rounded = config.min_distance.round_ties_even();
        let cell = if rounded >= side as f64 {
            side
        } else {
            rounded as usize
        };
        let (grid_width, grid_height) = (width.div_ceil(cell), height.div_ceil(cell));
        let cells = grid_width * grid_height;
        self.kernel.reserve(gpu, CELL_KEYS, (padded * 8) as u64)?;
        self.kernel.reserve(gpu, CELLS, (cells * 8) as u64)?;
        self.kernel.reserve(gpu, STATES, (found * 8) as u64)?;
        let found_blocks = found.div_ceil(256);
        params.sel = [cell as u32, grid_width as u32, grid_height as u32, 0];
        let md2 = f64_words(config.min_distance * config.min_distance);
        params.dist[..2].copy_from_slice(&md2);
        params.origin[2] = found_blocks as u32;
        plan.push(&params, CELL_INIT, groups(padded, 64));
        sort_steps(&mut plan, &mut params, padded, SORT_CELLS);
        plan.push(&params, CELLS_CLEAR, groups(cells, 64));
        plan.push(&params, CELL_RANGES, groups(found, 64));
        plan.push(&params, STATES_CLEAR, groups(2 * found, 64));
        loop {
            for round in 0..ROUNDS {
                params.sel[3] = (round % 2) as u32;
                plan.push(&params, SELECT_ROUND, groups(found, 64));
            }
            plan.push(&params, PENDING_BLOCKS, found_blocks as u32);
            plan.push(&params, PENDING_TOTAL, 1);
            let read = self.kernel.run_blocks(
                gpu,
                STAGE,
                &plan.blocks,
                &plan.dispatches,
                &[(MISC, (MISC_PENDING + 1) * 4)],
            )?;
            plan = Plan::default();
            if bytes_u32(&read[0]).nth(MISC_PENDING) == Some(0) {
                break;
            }
        }
        let kept = self.scan(gpu, &mut params, plan, SOURCE_KEPT, found)?;
        let mut plan = Plan::default();
        self.kernel.reserve(gpu, TAKEN, (kept.max(1) * 8) as u64)?;
        plan.push(&params, EMIT_KEPT, groups(found, 64));
        let take = if max_corners > 0 {
            max_corners.min(kept)
        } else {
            kept
        };
        let read = self.kernel.run_blocks(
            gpu,
            STAGE,
            &plan.blocks,
            &plan.dispatches,
            &[(TAKEN, take * 8)],
        )?;
        let words: Vec<u32> = bytes_u32(&read[0]).collect();
        for key in words.as_chunks::<2>().0 {
            push(out, key);
        }
        Ok(())
    }

    /// Appends to `out` the corners of `image` inside `rect` (`(x0, y0, x1,
    /// y1)`, ends exclusive) whose response exceeds `threshold`, in
    /// row-major order: as
    /// [`GoodFeatures::detect_region`](eidos_features::GoodFeatures::detect_region)
    /// with `config`.
    pub fn detect_region(
        &mut self,
        gpu: &GpuDevice,
        image: BorrowedLuma<'_>,
        config: GoodFeaturesConfig,
        rect: (usize, usize, usize, usize),
        threshold: f32,
        out: &mut Vec<KeyPoint>,
    ) -> Result<(), String> {
        const MARGIN: usize = 4;
        validate(config)?;
        if threshold.is_nan() {
            return Err("good features: a NaN region threshold".into());
        }
        let (width, height) = (image.width(), image.height());
        let (x0, y0) = (rect.0, rect.1);
        let (x1, y1) = (rect.2.min(width), rect.3.min(height));
        if x0 >= x1 || y0 >= y1 {
            return Ok(());
        }
        let (sx0, sy0) = (x0.saturating_sub(MARGIN), y0.saturating_sub(MARGIN));
        let (sx1, sy1) = ((x1 + MARGIN).min(width), (y1 + MARGIN).min(height));
        let (cx0, cy0) = (x0.max(1), y0.max(1));
        let (cx1, cy1) = (
            x1.min(width.saturating_sub(1)),
            y1.min(height.saturating_sub(1)),
        );
        if cx0 >= cx1 || cy0 >= cy1 {
            return Ok(());
        }
        if threshold == f32::INFINITY {
            // No response exceeds it (on either CPU route).
            return Ok(());
        }
        let measure = measure_of(config);
        let block = config.block_size;
        let bounded = block == 3 && measure == CornerMeasure::MinEigenValue;
        let mut params;
        let mut plan = Plan::default();
        if bounded {
            // The window and the ring around it, on the whole image.
            params = self.upload(gpu, image, block, measure)?;
            let (rx0, ry0) = (cx0 - 1, cy0 - 1);
            let (rw, rh) = (cx1 + 1 - rx0, cy1 + 1 - ry0);
            self.kernel.reserve(gpu, VALUES, (rw * rh * 4) as u64)?;
            params.view = [rw as u32, rh as u32, (rw * rh) as u32, width as u32];
            params.origin = [rx0 as u32, ry0 as u32, 0, 0];
            params.band[3] = u32::from(threshold == f32::NEG_INFINITY);
            params.win = [1, 1, rw as u32 - 1, rh as u32 - 1];
        } else {
            let stride = image.stride();
            let data = &image.data()[sy0 * stride + sx0..];
            let sub = BorrowedLuma::grey(data, sx1 - sx0, sy1 - sy0, stride)
                .map_err(|e| format!("good features: {e}"))?;
            params = self.upload(gpu, sub, block, measure)?;
            self.plan_map(gpu, &params, &mut plan)?;
            let (sw, sh) = (sx1 - sx0, sy1 - sy0);
            params.view = [sw as u32, sh as u32, (sw * sh) as u32, width as u32];
            params.origin = [sx0 as u32, sy0 as u32, 0, 0];
            params.win = [
                (cx0 - sx0) as u32,
                (cy0 - sy0) as u32,
                (cx1 - sx0) as u32,
                (cy1 - sy0) as u32,
            ];
        }
        self.kernel.reserve(gpu, MISC, 64)?;
        self.kernel.write_at(
            gpu,
            MISC,
            (MISC_THRESHOLD * 4) as u64,
            &threshold.to_le_bytes(),
        )?;
        let count = params.view[2] as usize;
        if bounded {
            plan.push(&params, RING_VALUES, groups(count, 64));
        }
        let found = self.scan(gpu, &mut params, plan, SOURCE_PEAKS, count)?;
        if found == 0 {
            return Ok(());
        }
        self.kernel.reserve(gpu, KEYS, (found * 8) as u64)?;
        let mut plan = Plan::default();
        plan.push(&params, EMIT_PEAKS, groups(count, 64));
        let read = self.kernel.run_blocks(
            gpu,
            STAGE,
            &plan.blocks,
            &plan.dispatches,
            &[(KEYS, found * 8)],
        )?;
        let words: Vec<u32> = bytes_u32(&read[0]).collect();
        for &[ordered, index] in words.as_chunks::<2>().0 {
            let index = index as usize;
            let mut keypoint =
                KeyPoint::new((index % width) as f32, (index / width) as f32, block as f32);
            keypoint.response = key_value(ordered);
            out.push(keypoint);
        }
        Ok(())
    }

    /// Uploads `image` (tight) and returns the uniform block of its map.
    fn upload(
        &mut self,
        gpu: &GpuDevice,
        image: BorrowedLuma<'_>,
        block_size: u32,
        measure: CornerMeasure,
    ) -> Result<Params, String> {
        let (width, height) = (image.width(), image.height());
        let n = width
            .checked_mul(height)
            .ok_or("good features: image size overflowed")?;
        if n == 0 {
            return Err("good features: the image is empty".into());
        }
        if n >= GPU_GOOD_FEATURES_MAX_PIXELS {
            return Err("good features: an image of 2^28 pixels or more".into());
        }
        image.copy_tight_into(&mut self.tight);
        self.kernel.write(gpu, SRC, &self.tight)?;
        let scale = (1.0 / (4.0 * f64::from(block_size) * 255.0)) as f32;
        let (kind, k) = match measure {
            CornerMeasure::MinEigenValue => (0, 0.0f32),
            CornerMeasure::Harris { k } => (1, k),
        };
        Ok(Params {
            size: [width as u32, height as u32, block_size, block_size / 2],
            resp: [kind, k.to_bits(), scale.to_bits(), 0f32.to_bits()],
            ..Params::default()
        })
    }

    /// The bands of the uploaded image's response map (into `VALUES`).
    fn plan_map(
        &mut self,
        gpu: &GpuDevice,
        params: &Params,
        plan: &mut Plan,
    ) -> Result<(), String> {
        let (width, height) = (params.size[0] as usize, params.size[1] as usize);
        let block = params.size[2] as usize;
        let band_rows = BAND_ROWS.min(height);
        let slots = band_rows + block - 1;
        self.kernel
            .reserve(gpu, ROW_SUMS, (slots * width * 24) as u64)?;
        self.kernel.reserve(gpu, COLUMNS, (width * 24) as u64)?;
        self.kernel
            .reserve(gpu, VALUES, (width * height * 4) as u64)?;
        let mut params = *params;
        for y0 in (0..height).step_by(band_rows) {
            let rows = band_rows.min(height - y0);
            params.band[..3].copy_from_slice(&[y0 as u32, rows as u32, (rows + block - 1) as u32]);
            plan.push(&params, ROW_SUMS_ENTRY, groups(rows + block - 1, 64));
            plan.push(&params, COLUMNS_ENTRY, groups(width, 64));
        }
        Ok(())
    }

    /// Runs `plan`, then the exclusive prefix of `source`'s flags over
    /// `len` items; returns their total.
    fn scan(
        &mut self,
        gpu: &GpuDevice,
        params: &mut Params,
        mut plan: Plan,
        source: u32,
        len: usize,
    ) -> Result<usize, String> {
        let blocks = len.div_ceil(256);
        self.kernel.reserve(gpu, SCAN, (len * 4) as u64)?;
        self.kernel.reserve(gpu, SUMS, ((blocks + 1) * 4) as u64)?;
        params.scan = [blocks as u32, len as u32, source, 0];
        plan.push(params, SCAN_BLOCKS, blocks as u32);
        plan.push(params, SCAN_SUMS, 1);
        plan.push(params, SCAN_ADD, groups(len, 256));
        let read = self.kernel.run_blocks(
            gpu,
            STAGE,
            &plan.blocks,
            &plan.dispatches,
            &[(SUMS, (blocks + 1) * 4)],
        )?;
        Ok(bytes_u32(&read[0]).nth(blocks).unwrap_or(0) as usize)
    }
}

/// The bitonic steps sorting `padded` keys with `entry`.
fn sort_steps(plan: &mut Plan, params: &mut Params, padded: usize, entry: usize) {
    let mut k = 2;
    while k <= padded {
        let mut j = k / 2;
        while j > 0 {
            params.sort[0] = k as u32;
            params.sort[1] = j as u32;
            plan.push(params, entry, groups(padded, 64));
            j /= 2;
        }
        k *= 2;
    }
}

fn measure_of(config: GoodFeaturesConfig) -> CornerMeasure {
    if config.use_harris {
        CornerMeasure::Harris { k: config.harris_k }
    } else {
        CornerMeasure::MinEigenValue
    }
}

fn check_block(block_size: u32) -> Result<(), String> {
    if block_size == 0 || block_size > MAX_BLOCK_SIZE {
        return Err("good features: corner block size must be in 1..=31".into());
    }
    Ok(())
}

/// The CPU's configuration checks.
fn validate(config: GoodFeaturesConfig) -> Result<(), String> {
    check_block(config.block_size)?;
    if config.quality_level.is_nan() || config.quality_level <= 0.0 {
        return Err("good features quality level must be positive".into());
    }
    if config.min_distance.is_nan() || config.min_distance < 0.0 {
        return Err("good features minimum distance must not be negative".into());
    }
    if !config.harris_k.is_finite() {
        return Err("Harris k must be finite".into());
    }
    Ok(())
}
