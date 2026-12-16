use crate::validation::validate_luma_dst;
use crate::{
    ApplyLut, ContrastStretch, ContrastStretchConfig, EidosResult, EqualizeHistogram,
    FrameToFrameArgs, GammaConfig, GammaCorrection, HighBoostConfig, HighBoostSharpen,
    IntegralMeanStddevNormalize, IntegralMeanStddevNormalizeConfig, LogIntensityConfig,
    LogIntensityCorrection, LumaInPlaceArgs, LutArgs, MinMaxNormalize, RowRingMeanStddevNormalize,
    RowRingMeanStddevNormalizeConfig, TileMeanGainMapConfig, TileMeanGainMapCorrection,
    TileMeanStddevFixedPointNormalize, TileMeanStddevNormalize, TileMeanStddevNormalizeConfig,
    TilePercentileContrastConfig, TilePercentileContrastStretch, UnsharpMask, UnsharpMaskConfig,
};
use eidos_core::FrameLeaseCompat as _;
use eidos_core::{
    CvBackendKind, CvDimensions, CvMetricsState, CvOperationId, CvParallelismKind,
    CvPathDeclaration, CvPathKind, CvRun, EidosError, FourCc,
};
use eidos_frame::row_execution::ExecutionSummary;
use eidos_frame::{
    LumaPolicy, LumaSourceKind, luma_source_ref, row_execution, validate_no_alias_if_required_ref,
    validate_same_dimensions_ref, validate_writable,
};

mod baseline;
// The min-max normalize test predicts the reciprocal route.
#[cfg(test)]
pub(crate) use baseline::derive_exact_u8_stretch_reciprocal;
pub(crate) mod blend_vector;
mod contrast;
mod equalize;
mod gamma;
mod high_boost;
mod integral_mean_stddev;
mod log_intensity;
mod lut;
mod lut_vector;
mod normalize;
mod row_ring_mean_stddev;
mod stretch_vector;
mod tile_gain_map;
mod tile_mean_stddev;
mod tile_parallel;
mod tile_percentile;
mod tile_vector;
pub(crate) use tile_parallel::{Histogram, Sum, SumSquares, TileBands};
pub(crate) use tile_vector::{AffineF32, AffineQ16, GainMilli, StretchRange};
mod unsharp;
mod window_normalize;

pub(crate) const fn in_place_luma_path(
    operation_id: CvOperationId,
    format: FourCc,
) -> CvPathDeclaration {
    CvPathDeclaration::new(operation_id, CvPathKind::Native, format, format, 1, 1)
        .with_scratch(true)
}

pub(crate) const fn in_place_luma_paths(
    operation_id: CvOperationId,
    input_reads_per_pixel: u8,
    expects_scratch: bool,
) -> [CvPathDeclaration; 2] {
    let r8 = CvPathDeclaration::new(
        operation_id,
        CvPathKind::Native,
        FourCc::R8,
        FourCc::R8,
        input_reads_per_pixel,
        1,
    );
    let grey = CvPathDeclaration::new(
        operation_id,
        CvPathKind::Native,
        FourCc::GREY,
        FourCc::GREY,
        input_reads_per_pixel,
        1,
    );
    if expects_scratch {
        [r8.with_scratch(true), grey.with_scratch(true)]
    } else {
        [r8, grey]
    }
}

pub(crate) fn luma_frame_bytes(width: u32, height: u32) -> u64 {
    u64::from(width) * u64::from(height)
}

/// A serial, in-place luma call whose output `backend` wrote, reading the
/// frame `passes` times and writing it once.
pub(crate) fn in_place_luma_run(
    descriptor: &eidos_core::FrameLeaseDescriptor,
    passes: u64,
    backend: CvBackendKind,
) -> CvRun {
    let pixels = luma_frame_bytes(descriptor.width, descriptor.height);
    CvRun::new(CvPathKind::Native, backend)
        .with_pixels(pixels, pixels)
        .with_io_bytes(pixels * passes, pixels)
}

/// Runs `op`, returning the backend that wrote most of its output pixels
/// (`ScalarSpecialized` when no vector kernel noted any).
pub(crate) fn tallied<T>(op: impl FnOnce() -> EidosResult<T>) -> EidosResult<(T, CvBackendKind)> {
    let (result, backend) = eidos_frame::backend_tally::tally(CvBackendKind::ScalarSpecialized, op);
    Ok((result?, backend))
}

/// Maps every pixel through `table` in place, returning the executor report
/// and the backend that wrote most rows. The vector lookup runs where the
/// backend has native table lookups (AVX2, NEON, RVV's indexed loads: 4.4x
/// fewer instructions than the scalar loop under qemu); SSE2 has no byte
/// shuffle, and `wide` measured 1.16-1.22x of the scalar loop on an x86-64
/// host.
pub(crate) fn apply_luma_lut_in_place(
    frame: &mut eidos_core::LumaFrame,
    table: &[u8; 256],
) -> EidosResult<(row_execution::RowExecutionReport, CvBackendKind)> {
    validate_luma_dst(frame)?;
    validate_writable(frame.as_frame_mut())?;
    let vector = matches!(
        crate::lanes::dispatched_lanes().1,
        CvBackendKind::X86Avx2 | eidos_frame::NEON_BACKEND | CvBackendKind::Rvv
    );
    // A table lookup per byte costs several compares, so the lookup takes
    // the automatic policy: at 640x480 it ran 1.6x faster on four Rayon
    // workers than serially.
    let policy = row_execution::RowExecutionPolicy::Auto;
    tallied(|| {
        for_each_span(frame, policy, |row| {
            if vector {
                let (full, backend) = lut_vector::lookup_row_in_place(row, table);
                crate::backend::note_vector_row(backend, row.len(), full);
            } else {
                eidos_frame::backend_tally::note(CvBackendKind::ScalarSpecialized, row.len());
                for value in row {
                    *value = table[*value as usize];
                }
            }
        })
    })
}

/// Runs a per-byte in-place kernel over the visible luma of `frame` with
/// `policy`, once per executor band when its rows are tight (otherwise once
/// per row).
fn for_each_span(
    frame: &mut eidos_core::LumaFrame,
    policy: row_execution::RowExecutionPolicy,
    span: impl Fn(&mut [u8]) + Sync,
) -> EidosResult<row_execution::RowExecutionReport> {
    row_execution::for_each_visible_band_mut_with_policy_and_hint(
        frame.as_frame_mut(),
        0,
        policy,
        row_execution::RowExecutionWorkHint::Balanced,
        |_, mut band| {
            let (count, stride, width) = (band.len(), band.stride(), band.row_bytes());
            let data = band.data_mut();
            let (rows, len) = if stride == width {
                (1, count * width)
            } else {
                (count, width)
            };
            for row in 0..rows {
                span(&mut data[row * stride..row * stride + len]);
            }
            Ok(())
        },
    )
}

/// Whether the exact stretch runs on the vector layer: x86, NEON and RVV
/// builds. On `wide` alone it measured about 20% slower than the scalar loop,
/// which LLVM auto-vectorizes, so that build and the default one keep the
/// loop.
pub(crate) const STRETCH_ON_VECTOR_LAYER: bool = cfg!(any(
    all(
        feature = "x86",
        any(target_arch = "x86", target_arch = "x86_64")
    ),
    all(feature = "rvv", target_arch = "riscv64"),
    all(
        feature = "neon",
        any(
            target_arch = "aarch64",
            all(target_arch = "arm", target_os = "linux")
        )
    )
));

/// Stretches every row in place with the exact affine, returning the executor
/// report and the backend that wrote most pixels.
pub(crate) fn apply_luma_exact_stretch_affine_in_place(
    frame: &mut eidos_core::LumaFrame,
    low: u8,
    range: u8,
    affine: crate::ExactU8StretchAffine,
) -> EidosResult<(row_execution::RowExecutionReport, CvBackendKind)> {
    validate_luma_dst(frame)?;
    validate_writable(frame.as_frame_mut())?;
    let shape = frame.as_frame().plane_shape(0)?;
    let policy = row_execution::light_kernel_policy(shape.row_bytes * shape.height);
    let (report, backend) =
        eidos_frame::backend_tally::tally(CvBackendKind::ScalarSpecialized, || {
            for_each_span(frame, policy, |row| {
                if STRETCH_ON_VECTOR_LAYER {
                    let (vector, backend) =
                        stretch_vector::stretch_row_in_place(row, low, range, affine);
                    crate::backend::note_vector_row(backend, row.len(), vector);
                } else {
                    eidos_frame::backend_tally::note(CvBackendKind::ScalarSpecialized, row.len());
                    for value in row {
                        *value =
                            baseline::exact_u8_stretch_affine_value(*value, low, range, affine);
                    }
                }
            })
        });
    Ok((report?, backend))
}

/// Stretches every row in place with the exact reciprocal form, returning
/// the executor report and the backend that wrote most pixels.
pub(crate) fn apply_luma_exact_stretch_reciprocal_in_place(
    frame: &mut eidos_core::LumaFrame,
    low: u8,
    range: u8,
    reciprocal: crate::ExactU8StretchReciprocal,
) -> EidosResult<(row_execution::RowExecutionReport, CvBackendKind)> {
    validate_luma_dst(frame)?;
    validate_writable(frame.as_frame_mut())?;
    let shape = frame.as_frame().plane_shape(0)?;
    let policy = row_execution::light_kernel_policy(shape.row_bytes * shape.height);
    let (report, backend) =
        eidos_frame::backend_tally::tally(CvBackendKind::ScalarSpecialized, || {
            for_each_span(frame, policy, |row| {
                let (vector, backend) =
                    stretch_vector::stretch_row_reciprocal_in_place(row, low, range, reciprocal);
                crate::backend::note_vector_row(backend, row.len(), vector);
            })
        });
    Ok((report?, backend))
}

pub(crate) fn run_luma_lut_operation(
    metrics: &mut CvMetricsState,
    frame: &mut eidos_core::LumaFrame,
    table: &[u8; 256],
    retained_bytes: usize,
) -> EidosResult<()> {
    let descriptor = frame.as_frame().descriptor();
    let timer = metrics.begin(
        descriptor.fourcc,
        descriptor.fourcc,
        CvDimensions::from(&descriptor),
        None,
    );
    let result = apply_luma_lut_in_place(frame, table);
    if let Ok((execution, backend)) = &result {
        metrics.select_path(CvPathKind::Native);
        metrics.select_backend(*backend);
        execution.record_into(metrics);
        let pixels = luma_frame_bytes(descriptor.width, descriptor.height);
        metrics.record_pixels(pixels, pixels);
        metrics.record_io_bytes(pixels, pixels);
        metrics.record_scratch_high_water(0);
        metrics.record_retained_buffer_high_water(retained_bytes);
    }
    metrics.finish(timer);
    result.map(|_| ())
}
