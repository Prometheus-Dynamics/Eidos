use super::*;
pub(crate) use crate::helpers::{copy_pixel, validate_compatible_format};
pub(crate) use crate::types::ResizeLinearIndex;
pub(crate) use crate::{EidosResult, Interpolation, NearestResizer, ResizeArgs, ResizeRoiArgs};
#[allow(unused_imports)]
use eidos_core::prelude::*;
pub(crate) use eidos_core::{
    CvBackendKind, CvDimensions, CvOperationId, CvPathDeclaration, CvPathKind, EidosError, FourCc,
};
pub(crate) use eidos_frame::{
    validate_no_alias_if_required_ref, validate_readable_ref, validate_writable,
};

/// The visible pixels of `frame`.
fn frame_pixels(frame: &eidos_core::FrameLease) -> usize {
    let descriptor = frame.descriptor();
    (descriptor.width as usize).saturating_mul(descriptor.height as usize)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ResizeMetricsInput {
    src_width: usize,
    src_height: usize,
    dst_width: usize,
    dst_height: usize,
    bytes_per_pixel: usize,
}

impl NearestResizer {
    pub fn new() -> Self {
        Self {
            metrics: eidos_core::CvMetricsState::new(CvOperationId::GeometryNearestResize),
            linear_x: Vec::new(),
            linear_y: Vec::new(),
            kernel_tables: Default::default(),
        }
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        NEAREST_RESIZE_PATHS
    }

    pub fn apply(&mut self, args: ResizeArgs<'_>) -> EidosResult<()> {
        let pixels = frame_pixels(args.dst);
        let (result, noted) =
            eidos_frame::backend_tally::tally_summary(CvBackendKind::Unknown, || self.resize(args));
        self.note_unless_noted(&result, noted, pixels);
        result
    }

    pub fn apply_roi(&mut self, args: ResizeRoiArgs<'_>) -> EidosResult<()> {
        let pixels = frame_pixels(args.dst);
        let (result, noted) =
            eidos_frame::backend_tally::tally_summary(CvBackendKind::Unknown, || {
                self.resize_roi(args)
            });
        self.note_unless_noted(&result, noted, pixels);
        result
    }

    /// Notes the backend the call reported when no row kernel noted its
    /// output: that route then wrote all of it.
    fn note_unless_noted(
        &self,
        result: &EidosResult<()>,
        noted: eidos_frame::backend_tally::TallySummary,
        pixels: usize,
    ) {
        if result.is_ok() {
            crate::helpers::note_unless_noted(
                noted,
                self.metrics.metrics().selected_backend,
                pixels,
            );
        }
    }

    fn resize(&mut self, args: ResizeArgs<'_>) -> EidosResult<()> {
        let src_descriptor = args.src.descriptor();
        let dst_descriptor = args.dst.descriptor();
        let timer = self.metrics.begin(
            src_descriptor.fourcc,
            dst_descriptor.fourcc,
            CvDimensions::from(&src_descriptor),
            None,
        );
        validate_compatible_format(args.src, args.dst)?;
        validate_no_alias_if_required_ref(args.src, args.dst)?;
        let kernel = nearest_resize_kernel(src_descriptor.fourcc, dst_descriptor.fourcc)?;
        validate_readable_ref(args.src)?;
        validate_writable(args.dst)?;
        let bpp = kernel.bytes_per_pixel as usize;
        let src_width = args.src.descriptor().width as usize;
        let src_height = args.src.descriptor().height as usize;
        let dst_width = args.dst.descriptor().width as usize;
        let dst_height = args.dst.descriptor().height as usize;
        if src_width == 0 || src_height == 0 || dst_width == 0 || dst_height == 0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "resize source and destination dimensions must be non-zero",
            });
        }
        let metrics_input = ResizeMetricsInput {
            src_width,
            src_height,
            dst_width,
            dst_height,
            bytes_per_pixel: bpp,
        };
        self.metrics.select_path(kernel.path_kind);
        let src_rows = args.src.visible_rows(0)?;

        if matches!(
            args.interpolation,
            Interpolation::Linear | Interpolation::LinearFixedPoint
        ) {
            // A half-size half-pixel bilinear sample is exactly the rounded
            // average of each 2x2 source block, so reuse the faster shared
            // kernel instead of constructing general coordinate maps.
            if let Some(result) = resize_area_half_fast(
                src_rows.slice(),
                args.dst,
                src_width,
                src_height,
                dst_width,
                dst_height,
                bpp,
            ) {
                let (result, backend) = result;
                self.metrics.select_backend(backend);
                return self.finish_resize_metrics(timer, result, metrics_input);
            }
            if let Some(result) = resize_linear_double_fast(
                src_rows.slice(),
                args.dst,
                src_width,
                src_height,
                dst_width,
                dst_height,
                bpp,
            ) {
                let (result, backend) = result;
                self.metrics.select_backend(backend);
                return self.finish_resize_metrics(timer, result, metrics_input);
            }
            build_linear_indices(&mut self.linear_x, src_width, dst_width);
            build_linear_indices(&mut self.linear_y, src_height, dst_height);
            self.metrics.record_scratch_high_water(
                self.linear_x
                    .capacity()
                    .saturating_add(self.linear_y.capacity())
                    .saturating_mul(core::mem::size_of::<ResizeLinearIndex>()),
            );
            self.metrics
                .select_backend(CvBackendKind::ScalarSpecialized);
            let result = resize_linear(
                src_rows.slice(),
                args.dst,
                &self.linear_x,
                &self.linear_y,
                bpp,
            );
            self.finish_resize_metrics(timer, result, metrics_input)
        } else if args.interpolation == Interpolation::Area {
            if let Some(result) = resize_area_half_fast(
                src_rows.slice(),
                args.dst,
                src_width,
                src_height,
                dst_width,
                dst_height,
                bpp,
            ) {
                let (result, backend) = result;
                self.metrics.select_backend(backend);
                return self.finish_resize_metrics(timer, result, metrics_input);
            }
            if let Some(result) = resize_area_quarter_fast(
                src_rows.slice(),
                args.dst,
                src_width,
                src_height,
                dst_width,
                dst_height,
                bpp,
            ) {
                let (result, backend) = result;
                self.metrics.select_backend(backend);
                return self.finish_resize_metrics(timer, result, metrics_input);
            }
            self.metrics
                .select_backend(CvBackendKind::ScalarSpecialized);
            let result = resize_area_downscale(
                src_rows.slice(),
                args.dst,
                src_width,
                src_height,
                dst_height,
                dst_width,
                bpp,
            );
            self.finish_resize_metrics(timer, result, metrics_input)
        } else if let Some(kernel) =
            crate::interp_weights::SeparableKernel::from_interpolation(args.interpolation)
        {
            let whole = crate::RectI {
                x: 0,
                y: 0,
                width: src_width as u32,
                height: src_height as u32,
            };
            let result = self.resize_kernel_rows(
                src_rows.slice(),
                args.dst,
                whole,
                dst_width,
                dst_height,
                bpp,
                kernel,
            );
            self.finish_resize_metrics(timer, result, metrics_input)
        } else {
            if args.interpolation != Interpolation::Nearest {
                return Err(EidosError::IncompatibleFrames {
                    reason: "unsupported resize interpolation",
                });
            }
            if let Some(result) = resize_nearest_integer_downscale_fast(
                src_rows.slice(),
                args.dst,
                src_width,
                src_height,
                dst_width,
                dst_height,
                bpp,
            ) {
                let (result, backend) = result;
                self.metrics.select_backend(backend);
                return self.finish_resize_metrics(timer, result, metrics_input);
            }
            if let Some(result) = resize_nearest_integer_upscale_fast(
                src_rows.slice(),
                args.dst,
                src_width,
                src_height,
                dst_width,
                dst_height,
                bpp,
            ) {
                let (result, backend) = result;
                self.metrics.select_backend(backend);
                return self.finish_resize_metrics(timer, result, metrics_input);
            }
            self.metrics
                .select_backend(CvBackendKind::ScalarSpecialized);
            let result = crate::helpers::for_each_work_row(
                args.dst,
                crate::helpers::RowWork::Kernel,
                |dy, dst_row| {
                    let sy = dy.saturating_mul(src_height) / dst_height;
                    let src_row = src_rows.row(sy).ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "resize source row is outside frame data",
                    })?;
                    for dx in 0..dst_width {
                        let sx = dx.saturating_mul(src_width) / dst_width;
                        copy_pixel(src_row.data(), dst_row, sx, dx, bpp, "resize")?;
                    }
                    Ok(())
                },
            );
            self.finish_resize_metrics(timer, result, metrics_input)
        }
    }

    fn resize_roi(&mut self, args: ResizeRoiArgs<'_>) -> EidosResult<()> {
        let src_descriptor = args.src.descriptor();
        let dst_descriptor = args.dst.descriptor();
        let timer = self.metrics.begin(
            src_descriptor.fourcc,
            dst_descriptor.fourcc,
            CvDimensions::from(&src_descriptor),
            Some(CvDimensions {
                width: args.src_roi.width,
                height: args.src_roi.height,
            }),
        );
        validate_compatible_format(args.src, args.dst)?;
        validate_no_alias_if_required_ref(args.src, args.dst)?;
        let kernel = nearest_resize_kernel(src_descriptor.fourcc, dst_descriptor.fourcc)?;
        validate_readable_ref(args.src)?;
        validate_writable(args.dst)?;
        let bpp = kernel.bytes_per_pixel as usize;
        let src_width = args.src.descriptor().width as usize;
        let src_height = args.src.descriptor().height as usize;
        if args.src_roi.x < 0
            || args.src_roi.y < 0
            || args.src_roi.width == 0
            || args.src_roi.height == 0
            || args.src_roi.right() as usize > src_width
            || args.src_roi.bottom() as usize > src_height
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "resize ROI must be inside source bounds",
            });
        }
        let dst_width = args.dst.descriptor().width as usize;
        let dst_height = args.dst.descriptor().height as usize;
        if dst_width == 0 || dst_height == 0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "resize destination dimensions must be non-zero",
            });
        }
        let metrics_input = ResizeMetricsInput {
            src_width: args.src_roi.width as usize,
            src_height: args.src_roi.height as usize,
            dst_width,
            dst_height,
            bytes_per_pixel: bpp,
        };
        self.metrics.select_path(kernel.path_kind);
        let src_rows = args.src.visible_rows(0)?;
        self.metrics
            .select_backend(CvBackendKind::ScalarSpecialized);
        let result = match args.interpolation {
            Interpolation::Nearest => resize_roi_nearest(
                src_rows.slice(),
                args.dst,
                args.src_roi,
                dst_width,
                dst_height,
                bpp,
            ),
            Interpolation::Linear | Interpolation::LinearFixedPoint => resize_roi_linear(
                src_rows.slice(),
                args.dst,
                args.src_roi,
                dst_width,
                dst_height,
                bpp,
            ),
            Interpolation::Cubic | Interpolation::Lanczos3 => {
                let kernel =
                    crate::interp_weights::SeparableKernel::from_interpolation(args.interpolation)
                        .ok_or(EidosError::IncompatibleFrames {
                            reason: "unsupported ROI resize interpolation",
                        })?;
                self.resize_kernel_rows(
                    src_rows.slice(),
                    args.dst,
                    args.src_roi,
                    dst_width,
                    dst_height,
                    bpp,
                    kernel,
                )
            }
            Interpolation::Area => Err(EidosError::IncompatibleFrames {
                reason: "ROI resize supports nearest, linear, cubic and Lanczos3 interpolation",
            }),
        };
        self.finish_resize_metrics(timer, result, metrics_input)
    }

    /// Cubic or Lanczos3 rows over `roi`, reusing the resizer's tap tables.
    #[allow(clippy::too_many_arguments)]
    fn resize_kernel_rows(
        &mut self,
        src_rows: eidos_core::RowSlice<'_>,
        dst: &mut eidos_core::FrameLease,
        roi: crate::RectI,
        dst_width: usize,
        dst_height: usize,
        bpp: usize,
        kernel: crate::interp_weights::SeparableKernel,
    ) -> EidosResult<eidos_frame::row_execution::ExecutionSummary> {
        self.metrics
            .select_backend(CvBackendKind::ScalarSpecialized);
        let result = resize_kernel(
            &mut self.kernel_tables,
            src_rows,
            dst,
            roi,
            dst_width,
            dst_height,
            bpp,
            kernel,
        );
        self.metrics
            .record_scratch_high_water(self.kernel_tables.scratch_bytes());
        result
    }

    fn finish_resize_metrics(
        &mut self,
        timer: eidos_core::CvTimer,
        result: EidosResult<eidos_frame::row_execution::ExecutionSummary>,
        input: ResizeMetricsInput,
    ) -> EidosResult<()> {
        if let Ok(execution) = &result {
            execution.record_into(&mut self.metrics);
            let input_pixels = input.src_width.saturating_mul(input.src_height);
            let output_pixels = input.dst_width.saturating_mul(input.dst_height);
            self.metrics
                .record_pixels(input_pixels as u64, output_pixels as u64);
            self.metrics.record_io_bytes(
                input_pixels.saturating_mul(input.bytes_per_pixel) as u64,
                output_pixels.saturating_mul(input.bytes_per_pixel) as u64,
            );
        }
        self.metrics.finish(timer);
        result.map(|_| ())
    }
}

impl Default for NearestResizer {
    fn default() -> Self {
        Self::new()
    }
}

eidos_core::impl_cv_instrumented_op!(NearestResizer, CvOperationId::GeometryNearestResize);
