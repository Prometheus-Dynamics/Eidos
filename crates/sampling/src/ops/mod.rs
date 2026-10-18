//! Instrumented operation types over the luma sampling kernels.
//!
//! Each type wraps the free sampling functions and records which path and
//! kernel backend a call used. The free functions take bare [`LumaRows`],
//! which do not carry the source [`FourCc`], so they remain the kernels and
//! these types add telemetry around them from a [`LumaSource`].

use crate::grid::{sample_grid_luma_centers_routed, sample_homography_grid_luma_centers_routed};
use crate::luma_sampling::{
    fill_luma_remap_bilinear_routed, fill_luma_remap_nearest_routed, sample_bilinear_clamp_luma,
};
use crate::{
    BorderMode, CellSamplerMode, DenseRemapMap, GridSampler, InterpolationKernel, PatchOrigin,
    SamplePoint, SampleSize, fill_luma_patch, sample_cell_grid_luma_routed, sample_luma_bilinear,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{
    CvBackendKind, CvDimensions, CvMetricsState, CvOperationId, CvPathDeclaration, CvPathKind,
    CvRun, EidosResult, FourCc,
};
use eidos_frame::derived_luma::DerivedLumaPlane;
use eidos_frame::row_execution::ExecutionSummary;
use eidos_frame::{LumaRows, LumaSource, LumaSourceKind};

/// Samples luma at grid cell centers, cell areas, or arbitrary points.
pub struct LumaGridSampler {
    metrics: CvMetricsState,
    /// Column sums of the vector cell-mean route; grows with the source
    /// width only.
    column_sums: Vec<i16>,
}

/// Copies a luma patch out of a source frame.
pub struct LumaPatchExtractor {
    metrics: CvMetricsState,
}

/// Fills a luma buffer through a dense remap map.
pub struct LumaRemapper {
    metrics: CvMetricsState,
    /// The decoded luma of a packed or YUYV source, reused across calls.
    derived_luma: DerivedLumaPlane,
}

impl LumaGridSampler {
    pub fn new() -> Self {
        Self {
            metrics: CvMetricsState::new(CvOperationId::SamplingGridSampler),
            column_sums: Vec::new(),
        }
    }

    /// Bilinearly samples each point into the matching `dst` entry.
    pub fn sample_points_bilinear(
        &mut self,
        border: BorderMode,
        src: LumaSource<'_>,
        points: &[SamplePoint],
        dst: &mut [u8],
    ) -> EidosResult<()> {
        measure_luma_sampling(&mut self.metrics, src, |rows, size| {
            if dst.len() != points.len() {
                return Err(eidos_core::EidosError::InvalidFrameDescriptor {
                    reason: "point luma output length must match point count",
                });
            }
            if border == BorderMode::Clamp {
                let mut points = points.iter();
                let backend = sample_bilinear_clamp_luma(rows, size, dst, || {
                    Ok(*points.next().expect("one point per output"))
                })?;
                return Ok(sampled(backend, dst.len(), 4));
            }
            for (point, out) in points.iter().zip(dst.iter_mut()) {
                *out =
                    sample_luma_bilinear(border, rows, size.width, size.height, point.x, point.y)?;
            }
            Ok(sampled(CvBackendKind::Scalar, points.len(), 4))
        })
    }

    /// Runs [`sample_grid_luma_centers_into`] over the whole source.
    pub fn sample_centers(
        &mut self,
        border: BorderMode,
        src: LumaSource<'_>,
        grid: GridSampler,
        interpolation: InterpolationKernel,
        dst: &mut [u8],
    ) -> EidosResult<()> {
        measure_luma_sampling(&mut self.metrics, src, |rows, size| {
            let backend =
                sample_grid_luma_centers_routed(border, rows, size, grid, interpolation, dst)?;
            Ok(sampled(
                backend,
                dst.len(),
                interpolation_reads(interpolation),
            ))
        })
    }

    /// Runs [`sample_homography_grid_luma_centers_into`] over the whole source.
    pub fn sample_homography_centers(
        &mut self,
        border: BorderMode,
        src: LumaSource<'_>,
        dst_to_src: [[f32; 3]; 3],
        grid: GridSampler,
        interpolation: InterpolationKernel,
        dst: &mut [u8],
    ) -> EidosResult<()> {
        measure_luma_sampling(&mut self.metrics, src, |rows, size| {
            let backend = sample_homography_grid_luma_centers_routed(
                border,
                rows,
                size,
                dst_to_src,
                grid,
                interpolation,
                dst,
            )?;
            Ok(sampled(
                backend,
                dst.len(),
                interpolation_reads(interpolation),
            ))
        })
    }

    /// Runs [`sample_cell_grid_luma_into`] over the whole source.
    pub fn sample_cells(
        &mut self,
        mode: CellSamplerMode,
        border: BorderMode,
        src: LumaSource<'_>,
        grid: GridSampler,
        cell: SampleSize,
        dst: &mut [u8],
    ) -> EidosResult<()> {
        let column_sums = &mut self.column_sums;
        measure_luma_sampling(&mut self.metrics, src, |rows, size| {
            let backend = sample_cell_grid_luma_routed(
                mode,
                border,
                rows,
                size,
                grid,
                cell,
                dst,
                column_sums,
            )?;
            Ok(sampled(
                backend,
                dst.len(),
                cell.width.saturating_mul(cell.height),
            ))
        })
    }
}

impl LumaPatchExtractor {
    pub fn new() -> Self {
        Self {
            metrics: CvMetricsState::new(CvOperationId::SamplingPatchExtractor),
        }
    }

    /// Runs [`fill_luma_patch`] over the whole source.
    pub fn fill(
        &mut self,
        border: BorderMode,
        src: LumaSource<'_>,
        origin: PatchOrigin,
        patch: SampleSize,
        dst: &mut [u8],
    ) -> EidosResult<()> {
        measure_luma_sampling(&mut self.metrics, src, |rows, size| {
            fill_luma_patch(border, rows, size, origin, patch, dst)?;
            Ok(sampled(CvBackendKind::Scalar, dst.len(), 1))
        })
    }
}

impl LumaRemapper {
    pub fn new() -> Self {
        Self {
            metrics: CvMetricsState::new(CvOperationId::SamplingRemapper),
            derived_luma: DerivedLumaPlane::new(),
        }
    }

    /// Runs [`crate::fill_luma_remap_nearest`] over the whole source.
    pub fn remap_nearest(
        &mut self,
        border: BorderMode,
        src: LumaSource<'_>,
        map: &DenseRemapMap,
        dst: &mut [u8],
    ) -> EidosResult<()> {
        measure_luma_sampling(&mut self.metrics, src, |rows, size| {
            let (backend, execution) =
                fill_luma_remap_nearest_routed(border, rows, size, map, dst)?;
            Ok(sampled(backend, dst.len(), 1).on(execution))
        })
    }

    /// Runs [`crate::fill_luma_remap_bilinear`] over the whole source.
    ///
    /// A dense map reads most of the source, so a packed or YUYV source is
    /// decoded once into the reusable luma plane and the native rows route
    /// samples that plane. Its rows read the same luma values as the derived
    /// rows, so the output is the same either way.
    pub fn remap_bilinear(
        &mut self,
        border: BorderMode,
        src: LumaSource<'_>,
        map: &DenseRemapMap,
        dst: &mut [u8],
    ) -> EidosResult<()> {
        let derived_luma = &mut self.derived_luma;
        measure_luma_sampling(&mut self.metrics, src, |rows, size| {
            let decoded = if matches!(
                rows.kind(),
                LumaSourceKind::Yuyv | LumaSourceKind::Uyvy | LumaSourceKind::PackedColor(_)
            ) {
                derived_luma.copy(rows)?;
                Some(derived_luma.rows_or(rows)?)
            } else {
                None
            };
            let rows = decoded.unwrap_or(rows);
            let (backend, execution) =
                fill_luma_remap_bilinear_routed(border, rows, size, map, dst)?;
            Ok(sampled(backend, dst.len(), 4).on(execution))
        })
    }
}

macro_rules! impl_sampling_op {
    ($type:ty, $operation:expr, $paths:ident) => {
        impl Default for $type {
            fn default() -> Self {
                Self::new()
            }
        }

        eidos_core::impl_cv_instrumented_op!($type, $operation, paths = $paths);

        const $paths: &[CvPathDeclaration] = &sampling_paths($operation);
    };
}

impl_sampling_op!(
    LumaGridSampler,
    CvOperationId::SamplingGridSampler,
    GRID_SAMPLER_PATHS
);
impl_sampling_op!(
    LumaPatchExtractor,
    CvOperationId::SamplingPatchExtractor,
    PATCH_EXTRACTOR_PATHS
);
impl_sampling_op!(
    LumaRemapper,
    CvOperationId::SamplingRemapper,
    REMAPPER_PATHS
);

/// Samples written, the kernel that wrote them and the executor that ran.
struct Sampled {
    backend: CvBackendKind,
    outputs: u64,
    reads: u64,
    execution: ExecutionSummary,
}

impl Sampled {
    fn on(self, execution: ExecutionSummary) -> Self {
        Self { execution, ..self }
    }
}

fn sampled(backend: CvBackendKind, outputs: usize, reads_per_output: usize) -> Sampled {
    let outputs = outputs as u64;
    Sampled {
        backend,
        outputs,
        reads: outputs.saturating_mul(reads_per_output as u64),
        execution: ExecutionSummary::serial(),
    }
}

const fn interpolation_reads(interpolation: InterpolationKernel) -> usize {
    match interpolation {
        InterpolationKernel::Nearest => 1,
        _ => 4,
    }
}

/// Times one sampling call over `src` and records its path and kernel.
/// Samples are 8-bit luma, so every path reports `R8` output.
fn measure_luma_sampling(
    metrics: &mut CvMetricsState,
    src: LumaSource<'_>,
    work: impl FnOnce(LumaRows<'_>, SampleSize) -> EidosResult<Sampled>,
) -> EidosResult<()> {
    let descriptor = src.frame().descriptor();
    metrics.measure(
        descriptor.fourcc,
        FourCc::R8,
        CvDimensions::from(&descriptor),
        || {
            let rows = src.rows()?;
            let path = match rows.kind() {
                LumaSourceKind::Native | LumaSourceKind::Nv12 => CvPathKind::Native,
                LumaSourceKind::PackedColor(_) | LumaSourceKind::Yuyv | LumaSourceKind::Uyvy => {
                    CvPathKind::DerivedLuma
                }
            };
            let size = SampleSize {
                width: rows.width(),
                height: rows.len(),
            };
            let sampled = work(rows, size)?;
            eidos_frame::backend_tally::note(sampled.backend, sampled.outputs as usize);
            let run = sampled
                .execution
                .on(CvRun::new(path, sampled.backend).with_pixels(sampled.reads, sampled.outputs));
            Ok(((), run))
        },
    )
}

/// Every luma source format the samplers read, each producing `R8` samples.
const fn sampling_paths(operation: CvOperationId) -> [CvPathDeclaration; 10] {
    const FORMATS: [(FourCc, CvPathKind); 10] = [
        (FourCc::R8, CvPathKind::Native),
        (FourCc::GREY, CvPathKind::Native),
        (FourCc::NV12, CvPathKind::Native),
        (FourCc::YUYV, CvPathKind::DerivedLuma),
        (FourCc::RG24, CvPathKind::DerivedLuma),
        (FourCc::RGB3, CvPathKind::DerivedLuma),
        (FourCc::BGR3, CvPathKind::DerivedLuma),
        (FourCc::BG24, CvPathKind::DerivedLuma),
        (FourCc::RGBA, CvPathKind::DerivedLuma),
        (FourCc::BGRA, CvPathKind::DerivedLuma),
    ];
    let mut paths =
        [CvPathDeclaration::new(operation, CvPathKind::Native, FourCc::R8, FourCc::R8, 1, 1); 10];
    let mut index = 0;
    while index < FORMATS.len() {
        paths[index].input_format = FORMATS[index].0;
        paths[index].path_kind = FORMATS[index].1;
        index += 1;
    }
    paths
}
