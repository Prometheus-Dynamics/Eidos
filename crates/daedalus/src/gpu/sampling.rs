//! `sampling.grid` on the GPU (`shaders/sampling.wgsl`): the luma grid-centre
//! samplers, the cell samplers (mean, majority, min, max, adaptive), the
//! homography grids, the dense nearest and bilinear remaps and patch
//! extraction of eidos-sampling, on any luma layout, with every border.
//! Coordinate tables are built on the host with the CPU's own f32 arithmetic;
//! the homography steps its i128 numerators and takes the CPU's f64 quotients
//! in soft f64. `tests/backend_conformance.rs` holds every op to the
//! eidos-sampling op, byte for byte; written, untested on board.
//!
//! `Err` is the CPU op's error (a read outside the image under `Skip`, a
//! non-finite point or coefficient, a denominator of zero, a grid the op
//! refuses). A source with no pixels is refused, and a grid too large for
//! the GPU's 32-bit indexing is `Err`; neither has a frame on the CPU side.

use eidos_frame::LumaSourceKind;
use eidos_sampling::{
    BorderMode, CellSamplerMode, DenseRemapMap, GridSampler, InterpolationKernel, PatchOrigin,
    SamplePoint, SampleSize,
};

use super::filter_common::{LUMA, PARAMS_LEN, Params, SRC, groups, upload_luma};
use super::kernel::{ComputeKernel, Dispatch, bytes_u32};
use super::{GpuDevice, LumaImage};

const SOURCE: &str = concat!(
    include_str!("shaders/exact.wgsl"),
    include_str!("shaders/exact_fma.wgsl"),
    include_str!("shaders/wide.wgsl"),
    include_str!("shaders/luma_source.wgsl"),
    include_str!("shaders/sampling.wgsl")
);

const DST: usize = 2;
const FLAGS: usize = 3;
const COORDS: usize = 4;
const SLOTS: usize = 5;

const DECODE: usize = 0;
const RUN: usize = 1;

const OP_GRID: u32 = 0;
const OP_REMAP: u32 = 1;
const OP_HOMOGRAPHY: u32 = 2;
const OP_CELL: u32 = 3;
const OP_PATCH: u32 = 4;

const SAMPLER_NEAREST: u32 = 0;
const SAMPLER_LINEAR: u32 = 1;

const CELL_MEAN: u32 = 0;
const CELL_MAJORITY: u32 = 1;
const CELL_MIN: u32 = 2;
const CELL_MAX: u32 = 3;
const CELL_ADAPTIVE: u32 = 4;

/// The CPU's homography fixed-point scale (`HOMOGRAPHY_SCALE_BITS`).
const HOMOGRAPHY_SCALE_BITS: u32 = 16;
const HOMOGRAPHY_SCALE: f32 = 65536.0;

/// The most output pixels one call may ask for: the kernels index in u32.
const MAX_OUTPUT: usize = u32::MAX as usize / 4;

fn border_code(border: BorderMode) -> [u32; 4] {
    match border {
        BorderMode::Clamp => [0, 0, 0, 0],
        BorderMode::Constant(value) => [1, u32::from(value), 0, 0],
        BorderMode::Mirror => [2, 0, 0, 0],
        BorderMode::Repeat => [3, 0, 0, 0],
        BorderMode::Reflect101 => [4, 0, 0, 0],
        BorderMode::Transparent => [5, 0, 0, 0],
        BorderMode::Skip => [6, 0, 0, 0],
    }
}

fn sampler_of(interpolation: InterpolationKernel, what: &str) -> Result<u32, String> {
    match interpolation {
        InterpolationKernel::Nearest => Ok(SAMPLER_NEAREST),
        InterpolationKernel::Bilinear => Ok(SAMPLER_LINEAR),
        InterpolationKernel::Bicubic { .. } | InterpolationKernel::Lanczos { .. } => Err(format!(
            "{what}: direct sampling supports nearest and bilinear interpolation"
        )),
    }
}

/// `validate_grid_sampler` of the CPU, and the output size.
fn check_grid(grid: GridSampler) -> Result<usize, String> {
    if grid.cells_x == 0
        || grid.cells_y == 0
        || !grid.step_x.is_finite()
        || !grid.step_y.is_finite()
    {
        return Err("sampling: grid dimensions and steps must be valid".to_string());
    }
    grid.cells_x
        .checked_mul(grid.cells_y)
        .ok_or_else(|| "sampling: grid point count overflowed".to_string())
}

/// `validate_patch_size` of the CPU, and the area.
fn check_patch(size: SampleSize) -> Result<usize, String> {
    if size.width == 0 || size.height == 0 {
        return Err("sampling: patch width and height must be non-zero".to_string());
    }
    size.width
        .checked_mul(size.height)
        .ok_or_else(|| "sampling: patch pixel count overflowed".to_string())
}

fn fits(output: usize) -> Result<(), String> {
    if output > MAX_OUTPUT {
        return Err("sampling: the output is too large for the GPU".to_string());
    }
    Ok(())
}

fn push_bits(out: &mut Vec<u8>, value: f32) {
    out.extend(value.to_bits().to_le_bytes());
}

fn push_i32(out: &mut Vec<u8>, value: i32) {
    out.extend(value.to_le_bytes());
}

fn push_i128(out: &mut Vec<u8>, value: i128) {
    out.extend(value.to_le_bytes());
}

/// `sampling.grid`'s kernels with their buffers, kept across calls.
pub struct GpuSampling {
    kernel: ComputeKernel,
}

impl GpuSampling {
    pub fn new(gpu: &GpuDevice) -> Result<Self, String> {
        Ok(Self {
            kernel: ComputeKernel::new(
                gpu,
                "eidos.sampling.grid",
                SOURCE,
                &[
                    ("decode_luma", &[SRC, LUMA]),
                    ("run_sampling", &[LUMA, DST, FLAGS, COORDS]),
                ],
                PARAMS_LEN,
                SLOTS,
            )?,
        })
    }

    /// `LumaGridSampler::sample_points_bilinear`, one sample per point.
    pub fn sample_points_bilinear(
        &mut self,
        gpu: &GpuDevice,
        border: BorderMode,
        src: LumaImage<'_>,
        source: SampleSize,
        points: &[SamplePoint],
    ) -> Result<Vec<u8>, String> {
        if points.is_empty() {
            return Ok(Vec::new());
        }
        fits(points.len())?;
        let mut table = Vec::with_capacity(8 * points.len());
        for point in points {
            push_bits(&mut table, point.x);
            push_bits(&mut table, point.y);
        }
        let mut params = self.params(border, source, points.len(), 1, OP_REMAP)?;
        params.args[3] = SAMPLER_LINEAR;
        self.finish(gpu, params, src, source, &table)
    }

    /// `LumaGridSampler::sample_centers` and `sample_grid_luma_centers_into`:
    /// the luma at the grid's cell centres, row by row.
    pub fn sample_centers(
        &mut self,
        gpu: &GpuDevice,
        border: BorderMode,
        src: LumaImage<'_>,
        source: SampleSize,
        grid: GridSampler,
        interpolation: InterpolationKernel,
    ) -> Result<Vec<u8>, String> {
        let output = check_grid(grid)?;
        fits(output)?;
        let sampler = sampler_of(interpolation, "sample_centers")?;
        let mut table = Vec::with_capacity(4 * (grid.cells_x + grid.cells_y));
        for x in 0..grid.cells_x {
            push_bits(&mut table, grid.origin.x + (x as f32 + 0.5) * grid.step_x);
        }
        for y in 0..grid.cells_y {
            push_bits(&mut table, grid.origin.y + (y as f32 + 0.5) * grid.step_y);
        }
        let mut params = self.params(border, source, grid.cells_x, grid.cells_y, OP_GRID)?;
        params.args[3] = sampler;
        self.finish(gpu, params, src, source, &table)
    }

    /// `LumaGridSampler::sample_homography_centers` and
    /// `sample_homography_grid_luma_centers_into`: the luma at the grid's
    /// centres through `dst_to_src`.
    pub fn sample_homography_centers(
        &mut self,
        gpu: &GpuDevice,
        border: BorderMode,
        src: LumaImage<'_>,
        source: SampleSize,
        dst_to_src: [[f32; 3]; 3],
        grid: GridSampler,
        interpolation: InterpolationKernel,
    ) -> Result<Vec<u8>, String> {
        let output = check_grid(grid)?;
        fits(output)?;
        let mut fixed = [[0i64; 3]; 3];
        for (out, row) in fixed.iter_mut().zip(dst_to_src) {
            for (out, value) in out.iter_mut().zip(row) {
                if !value.is_finite() {
                    return Err("sampling: homography coefficients must be finite".to_string());
                }
                *out = (value * HOMOGRAPHY_SCALE).round() as i64;
            }
        }
        let sampler = sampler_of(interpolation, "sample_homography_centers")?;
        let scale = |v: f32| (v * HOMOGRAPHY_SCALE).round() as i64;
        let start_x = scale(grid.origin.x + 0.5 * grid.step_x);
        let start_y = scale(grid.origin.y + 0.5 * grid.step_y);
        let step_x = scale(grid.step_x);
        let step_y = scale(grid.step_y);
        let mut table = Vec::with_capacity(48 * (1 + grid.cells_y));
        for row in &fixed {
            push_i128(
                &mut table,
                i128::from(row[0]).wrapping_mul(i128::from(step_x)),
            );
        }
        for y in 0..grid.cells_y {
            let yq = start_y.saturating_add((y as i64).saturating_mul(step_y));
            for row in &fixed {
                let numerator = i128::from(row[0])
                    .wrapping_mul(i128::from(start_x))
                    .wrapping_add(i128::from(row[1]).wrapping_mul(i128::from(yq)))
                    .wrapping_add(i128::from(row[2]).wrapping_mul(1i128 << HOMOGRAPHY_SCALE_BITS));
                push_i128(&mut table, numerator);
            }
        }
        let mut params = self.params(border, source, grid.cells_x, grid.cells_y, OP_HOMOGRAPHY)?;
        params.args[3] = sampler;
        self.finish(gpu, params, src, source, &table)
    }

    /// `LumaGridSampler::sample_cells` and `sample_cell_grid_luma_into`: the
    /// cell statistic of each grid cell.
    pub fn sample_cells(
        &mut self,
        gpu: &GpuDevice,
        mode: CellSamplerMode,
        border: BorderMode,
        src: LumaImage<'_>,
        source: SampleSize,
        grid: GridSampler,
        cell: SampleSize,
    ) -> Result<Vec<u8>, String> {
        let output = check_grid(grid)?;
        let area = check_patch(cell)?;
        fits(output)?;
        if area > u32::MAX as usize {
            return Err("sampling: the cell is too large for the GPU".to_string());
        }
        let mut table = Vec::with_capacity(4 * (grid.cells_x + grid.cells_y));
        for x in 0..grid.cells_x {
            let origin = (grid.origin.x + x as f32 * grid.step_x).round() as i32;
            push_i32(&mut table, origin);
        }
        for y in 0..grid.cells_y {
            let origin = (grid.origin.y + y as f32 * grid.step_y).round() as i32;
            push_i32(&mut table, origin);
        }
        let (code, argument) = match mode {
            CellSamplerMode::Mean => (CELL_MEAN, 0),
            CellSamplerMode::Majority { threshold } => (CELL_MAJORITY, u32::from(threshold)),
            CellSamplerMode::Min => (CELL_MIN, 0),
            CellSamplerMode::Max => (CELL_MAX, 0),
            CellSamplerMode::AdaptiveThreshold { offset } => {
                (CELL_ADAPTIVE, i32::from(offset) as u32)
            }
        };
        let mut params = self.params(border, source, grid.cells_x, grid.cells_y, OP_CELL)?;
        params.extra = [cell.width as u32, cell.height as u32, code, argument];
        // The specialized Mean/Clamp route on native luma saturates its
        // offsets; every other cell route adds them plainly.
        if mode == CellSamplerMode::Mean
            && border == BorderMode::Clamp
            && matches!(src.kind, LumaSourceKind::Native | LumaSourceKind::Nv12)
        {
            params.border[2] = 1;
        }
        self.finish(gpu, params, src, source, &table)
    }

    /// `LumaPatchExtractor::fill` and `fill_luma_patch`: the patch at
    /// `origin`, through the border rule outside the image.
    pub fn extract_patch(
        &mut self,
        gpu: &GpuDevice,
        border: BorderMode,
        src: LumaImage<'_>,
        source: SampleSize,
        origin: PatchOrigin,
        patch: SampleSize,
    ) -> Result<Vec<u8>, String> {
        fits(check_patch(patch)?)?;
        let mut params = self.params(border, source, patch.width, patch.height, OP_PATCH)?;
        params.extra = [origin.x as u32, origin.y as u32, 0, 0];
        self.finish(gpu, params, src, source, &[])
    }

    /// `LumaRemapper::remap_nearest` and `fill_luma_remap_nearest`.
    pub fn remap_nearest(
        &mut self,
        gpu: &GpuDevice,
        border: BorderMode,
        src: LumaImage<'_>,
        source: SampleSize,
        map: &DenseRemapMap,
    ) -> Result<Vec<u8>, String> {
        self.remap(gpu, border, src, source, map, SAMPLER_NEAREST)
    }

    /// `LumaRemapper::remap_bilinear` and `fill_luma_remap_bilinear`.
    pub fn remap_bilinear(
        &mut self,
        gpu: &GpuDevice,
        border: BorderMode,
        src: LumaImage<'_>,
        source: SampleSize,
        map: &DenseRemapMap,
    ) -> Result<Vec<u8>, String> {
        self.remap(gpu, border, src, source, map, SAMPLER_LINEAR)
    }

    fn remap(
        &mut self,
        gpu: &GpuDevice,
        border: BorderMode,
        src: LumaImage<'_>,
        source: SampleSize,
        map: &DenseRemapMap,
        sampler: u32,
    ) -> Result<Vec<u8>, String> {
        if map.width == 0 || map.height == 0 {
            return Ok(Vec::new());
        }
        let output = map
            .width
            .checked_mul(map.height)
            .ok_or_else(|| "sampling: the remap size overflowed".to_string())?;
        if map.points.len() != output {
            return Err("sampling: dense remap dimensions must match point count".to_string());
        }
        fits(output)?;
        let mut table = Vec::with_capacity(8 * output);
        for point in &map.points {
            push_bits(&mut table, point.x);
            push_bits(&mut table, point.y);
        }
        let mut params = self.params(border, source, map.width, map.height, OP_REMAP)?;
        params.args[3] = sampler;
        self.finish(gpu, params, src, source, &table)
    }

    /// The uniform block of an `op` writing `cols` x `rows` samples.
    fn params(
        &self,
        border: BorderMode,
        source: SampleSize,
        cols: usize,
        rows: usize,
        op: u32,
    ) -> Result<Params, String> {
        if source.width == 0 || source.height == 0 {
            return Err("sampling: the source has no pixels".to_string());
        }
        if u32::try_from(source.width).is_err()
            || u32::try_from(source.height).is_err()
            || u32::try_from(source.width * source.height).is_err()
        {
            return Err("sampling: the source is too large for the GPU".to_string());
        }
        let mut params = Params::new(source.width, source.height, BorderMode::Clamp);
        params.size[3] = op;
        params.border = border_code(border);
        params.args = [
            cols as u32,
            rows as u32,
            (cols * rows).div_ceil(4) as u32,
            0,
        ];
        Ok(params)
    }

    /// Uploads the source and the coordinate table, decodes the luma, runs
    /// the sampler and reads the samples back.
    fn finish(
        &mut self,
        gpu: &GpuDevice,
        mut params: Params,
        src: LumaImage<'_>,
        source: SampleSize,
        table: &[u8],
    ) -> Result<Vec<u8>, String> {
        upload_luma(
            &mut self.kernel,
            gpu,
            &mut params,
            src,
            source.width,
            source.height,
        )?;
        if table.is_empty() {
            self.kernel.reserve(gpu, COORDS, 16)?;
        } else {
            self.kernel.write(gpu, COORDS, table)?;
        }
        let words = params.args[2] as usize;
        let samples = params.args[0] as usize * params.args[1] as usize;
        self.kernel.reserve(
            gpu,
            LUMA,
            4 * (source.width * source.height).div_ceil(4) as u64,
        )?;
        self.kernel.reserve(gpu, DST, 4 * words as u64)?;
        self.kernel.reserve(gpu, FLAGS, 4 * words as u64)?;
        let reads = self.kernel.run(
            gpu,
            &params.bytes(),
            &[
                Dispatch {
                    entry: DECODE,
                    groups: groups((source.width * source.height).div_ceil(4), 64),
                },
                Dispatch {
                    entry: RUN,
                    groups: groups(words, 64),
                },
            ],
            &[(DST, samples), (FLAGS, 4 * words)],
        )?;
        let [out, flags]: [Vec<u8>; 2] = reads
            .try_into()
            .map_err(|_| "sampling: readback".to_string())?;
        if bytes_u32(&flags).any(|flag| flag != 0) {
            return Err("sampling: sample refused by the CPU's error rule".to_string());
        }
        Ok(out)
    }
}
