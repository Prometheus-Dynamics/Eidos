use crate::{
    EidosResult, HighlightColor, HighlightMotionArgs, HighlightMotionConfig,
    MotionDrawBlendAlignment, MotionHighlightBlendMode, MotionHighlighter,
};
use eidos_core::{
    CvBackendKind, CvDimensions, CvOperationId, CvParallelismKind, CvPathDeclaration, CvPathKind,
    EidosError, FourCc, FrameLeaseCompat as _,
};
use eidos_frame::backend_tally::{note, tally};
use eidos_frame::{
    FrameFormatClass, MaskHighlightPackedRowPlan, PackedChannels, validate_mask_dst,
    validate_no_alias_if_required, validate_same_dimensions, validate_writable,
};

mod lanes;

const MOTION_HIGHLIGHTER_PATHS: &[CvPathDeclaration] = &[
    motion_highlighter_path(FourCc::RG24),
    motion_highlighter_path(FourCc::RGB3),
    motion_highlighter_path(FourCc::BG24),
    motion_highlighter_path(FourCc::BGR3),
    motion_highlighter_path(FourCc::RGBA),
    motion_highlighter_path(FourCc::BGRA),
];

const fn motion_highlighter_path(format: FourCc) -> CvPathDeclaration {
    CvPathDeclaration::new(
        CvOperationId::MotionHighlighter,
        CvPathKind::Native,
        format,
        format,
        2,
        1,
    )
}

fn prepare_highlight_plan(
    channels: PackedChannels,
    width: usize,
    color: HighlightColor,
    blend: MotionHighlightBlendMode,
) -> MaskHighlightPackedRowPlan {
    match blend {
        MotionHighlightBlendMode::Replace => {
            MaskHighlightPackedRowPlan::replace(channels, width, color.r, color.g, color.b)
        }
        MotionHighlightBlendMode::SourceOver => {
            MaskHighlightPackedRowPlan::average(channels, width, color.r, color.g, color.b)
        }
        MotionHighlightBlendMode::Additive => {
            MaskHighlightPackedRowPlan::additive(channels, width, color.r, color.g, color.b)
        }
    }
}

impl MotionHighlighter {
    pub fn new(config: HighlightMotionConfig) -> Self {
        Self {
            config,
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MotionHighlighter),
        }
    }

    pub fn config(&self) -> HighlightMotionConfig {
        self.config
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        MOTION_HIGHLIGHTER_PATHS
    }

    pub fn apply(&mut self, args: HighlightMotionArgs<'_>) -> EidosResult<()> {
        self.apply_with_blend(args, MotionHighlightBlendMode::Replace)
    }

    pub fn apply_with_blend(
        &mut self,
        args: HighlightMotionArgs<'_>,
        blend: MotionHighlightBlendMode,
    ) -> EidosResult<()> {
        let descriptor = args.frame.descriptor();
        let timer = self.metrics.begin(
            descriptor.fourcc,
            descriptor.fourcc,
            CvDimensions::from(&descriptor),
            None,
        );
        validate_same_dimensions(args.mask.as_frame(), args.frame)?;
        validate_mask_dst(args.mask)?;
        validate_no_alias_if_required(args.mask.as_frame(), args.frame)?;
        let writable = validate_writable(args.frame)?;
        let channels = match writable.format_class() {
            FrameFormatClass::PackedColor(channels) => channels,
            _ => {
                self.metrics.finish(timer);
                return Err(EidosError::UnsupportedFormat {
                    fourcc: args.frame.descriptor().fourcc,
                });
            }
        };
        self.metrics.select_path(CvPathKind::Native);
        let width = descriptor.width as usize;
        let height = descriptor.height as usize;
        width
            .checked_mul(height)
            .and_then(|pixels| pixels.checked_mul(channels.bytes_per_pixel()))
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "motion highlight visible byte count overflowed",
            })?;
        let color = self.config.color;
        let on_lanes = highlight_on_lanes(channels, blend);
        let plan = (!on_lanes).then(|| prepare_highlight_plan(channels, width, color, blend));
        // Per-row writer: the prepared `eidos_frame` plan, or the lane kernel.
        let write_row = |mask: &[u8], row: &mut [u8]| match &plan {
            Some(plan) => {
                plan.apply(mask, row);
                plan.backend()
            }
            None => lanes::highlight_row(channels, blend, color, width, mask, row),
        };
        // Tight planes run as whole-row bands, sparing the per-row setup;
        // a band's plan covers its pixels.
        let tight_mask = args.mask.as_frame().try_as_contiguous_visible_plane(0)?;
        let result: EidosResult<(CvParallelismKind, usize, CvBackendKind)> = if let Some(mask_plane) =
            tight_mask
            && let Some(mut frame_plane) = args.frame.try_as_contiguous_visible_plane_mut(0)?
        {
            let bpp = channels.bytes_per_pixel();
            let (execution, backend) = tally(CvBackendKind::ScalarSpecialized, || {
                eidos_frame::row_execution::for_each_tight_band_mut(
                    frame_plane.data(),
                    height,
                    width * bpp,
                    eidos_frame::row_execution::RowExecutionPolicy::Auto,
                    eidos_frame::row_execution::RowExecutionWorkHint::Balanced,
                    |band, row| {
                        let pixels = band.len() * width;
                        let mask = &mask_plane[band.start * width..band.end * width];
                        let backend = if on_lanes {
                            lanes::highlight_row(channels, blend, color, pixels, mask, row)
                        } else {
                            let plan = prepare_highlight_plan(channels, pixels, color, blend);
                            plan.apply(mask, row);
                            plan.backend()
                        };
                        note(backend, pixels);
                        Ok(())
                    },
                )
            });
            execution
                .map(|execution| (execution.parallelism(), execution.worker_threads(), backend))
        } else {
            let mask_rows = args.mask.as_frame().visible_rows(0)?;
            let (execution, backend) = tally(CvBackendKind::ScalarSpecialized, || {
                eidos_frame::row_execution::for_each_visible_row_mut(args.frame, 0, |y, row| {
                    let mask_row = mask_rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "motion highlight mask row is outside frame data",
                    })?;
                    note(write_row(mask_row.data(), row), width);
                    Ok(())
                })
            });
            execution
                .map(|execution| (execution.parallelism(), execution.worker_threads(), backend))
        };
        if let Ok(&(parallelism, worker_threads, backend)) = result.as_ref() {
            self.metrics.select_backend(backend);
            self.metrics.select_parallelism(parallelism, worker_threads);
            let metric_pixels = u64::from(descriptor.width) * u64::from(descriptor.height);
            let metric_packed_bytes =
                metric_pixels.saturating_mul(channels.bytes_per_pixel() as u64);
            self.metrics
                .record_pixels(metric_pixels.saturating_mul(2), metric_pixels);
            self.metrics.record_io_bytes(
                metric_packed_bytes.saturating_add(metric_pixels),
                metric_packed_bytes,
            );
        }
        self.metrics.finish(timer);
        result.map(|_| ())
    }
}

/// Whether `wide` runs the three-byte highlight lanes: additive blends
/// measured 1.15x faster on x86-64 and 0.9x on the CM5; replace and
/// source-over blends lose on x86-64 (0.5-0.95x, 0.82x).
fn wide_highlight(blend: MotionHighlightBlendMode) -> bool {
    blend == MotionHighlightBlendMode::Additive && cfg!(target_arch = "x86_64")
}

/// Whether the lane kernel runs instead of `eidos_frame`'s packed plans,
/// chosen once per frame by measured speed. It blends rows byte by byte
/// against a spread mask. On three-byte rows it beats the plans where the
/// backend splits channels natively, for replace and additive blends (AVX2
/// 1.2-2.5x) and on AVX2 for source-over too (1.3x); `wide` runs per
/// [`wide_highlight`]. On four-byte rows it beats the plans' in-place
/// SSSE3 shuffles on AVX2 for replace and additive blends (1.0-1.7x), not
/// for source-over (0.9x), and on `wide` for additive ones (1.8-2.6x on
/// x86-64). NEON keeps its plans where they were not timed against it.
pub(crate) fn highlight_on_lanes(
    channels: PackedChannels,
    blend: MotionHighlightBlendMode,
) -> bool {
    use MotionHighlightBlendMode::{Additive, Replace, SourceOver};
    let avx2 = crate::lanes::selected_backend() == CvBackendKind::X86Avx2;
    match (channels.bytes_per_pixel(), blend) {
        (3, SourceOver) => avx2,
        (3, _) => crate::lanes::packed_lanes(wide_highlight(blend)),
        (_, SourceOver) => false,
        (_, Replace) => avx2,
        (_, Additive) => {
            avx2 || (wide_highlight(blend)
                && crate::lanes::selected_backend() == CvBackendKind::PortableSimd)
        }
    }
}

eidos_core::impl_cv_instrumented_op!(MotionHighlighter, CvOperationId::MotionHighlighter);

pub fn draw_blend_alignment() -> MotionDrawBlendAlignment {
    MotionDrawBlendAlignment {
        replace: MotionHighlightBlendMode::Replace,
        source_over: MotionHighlightBlendMode::SourceOver,
        additive: MotionHighlightBlendMode::Additive,
    }
}
