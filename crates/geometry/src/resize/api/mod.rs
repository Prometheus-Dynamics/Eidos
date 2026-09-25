use super::*;
pub(crate) use crate::helpers::{copy_pixel, validate_compatible_format};
pub(crate) use crate::types::ResizeLinearIndex;
pub(crate) use crate::{EidosResult, Interpolation, NearestResizer, ResizeArgs, ResizeRoiArgs};
pub(crate) use eidos_core::{
    CvBackendKind, CvDimensions, CvInstrumentedOp, CvMetricsLevel, CvOperationId,
    CvOperationMetrics, CvPathDeclaration, CvPathKind, CvPathPolicy, EidosError, FourCc,
};
pub(crate) use eidos_frame::{validate_no_alias_if_required, validate_readable, validate_writable};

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
        }
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        NEAREST_RESIZE_PATHS
    }

    pub fn with_metrics_level(mut self, level: CvMetricsLevel) -> Self {
        self.set_metrics_level(level);
        self
    }

    pub fn with_path_policy(mut self, policy: CvPathPolicy) -> Self {
        self.set_path_policy(policy);
        self
    }

    pub fn apply(&mut self, args: ResizeArgs<'_>) -> EidosResult<()> {
        let src_descriptor = args.src.descriptor();
        let dst_descriptor = args.dst.descriptor();
        let timer = self.metrics.begin(
            src_descriptor.fourcc,
            dst_descriptor.fourcc,
            CvDimensions {
                width: src_descriptor.width,
                height: src_descriptor.height,
            },
            None,
        );
        validate_compatible_format(args.src, args.dst)?;
        validate_no_alias_if_required(args.src, args.dst)?;
        let kernel = nearest_resize_kernel(src_descriptor.fourcc, dst_descriptor.fourcc)?;
        validate_readable(args.src)?;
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

        if args.interpolation == Interpolation::Linear {
            // A half-size half-pixel bilinear sample is exactly the rounded
            // average of each 2x2 source block, so reuse the faster shared
            // kernel instead of constructing general coordinate maps.
            if let Some(result) = resize_area_half_fast(
                &src_rows, args.dst, src_width, src_height, dst_width, dst_height, bpp,
            ) {
                let (result, backend) = result;
                self.metrics.select_backend(backend);
                return self.finish_resize_metrics(timer, result, metrics_input);
            }
            let output_bytes = dst_width.saturating_mul(dst_height).saturating_mul(bpp);
            if !eidos_frame::row_execution::auto_prefers_rayon_with_hint(
                dst_height,
                output_bytes,
                eidos_frame::row_execution::RowExecutionWorkHint::ComputeHeavy,
            ) && let Some(result) = resize_linear_double_paired_serial_fast(
                &src_rows, args.dst, src_width, src_height, dst_width, dst_height, bpp,
            ) {
                self.metrics
                    .select_backend(CvBackendKind::ScalarSpecialized);
                return self.finish_serial_resize_metrics(timer, result, metrics_input);
            }
            if let Some(result) = resize_linear_double_fast(
                &src_rows, args.dst, src_width, src_height, dst_width, dst_height, bpp,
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
                    .saturating_mul(std::mem::size_of::<ResizeLinearIndex>()),
            );
            self.metrics
                .select_backend(CvBackendKind::ScalarSpecialized);
            let result = resize_linear(src_rows, args.dst, &self.linear_x, &self.linear_y, bpp);
            self.finish_resize_metrics(timer, result, metrics_input)
        } else if args.interpolation == Interpolation::Area {
            if let Some(result) = resize_area_half_fast(
                &src_rows, args.dst, src_width, src_height, dst_width, dst_height, bpp,
            ) {
                let (result, backend) = result;
                self.metrics.select_backend(backend);
                return self.finish_resize_metrics(timer, result, metrics_input);
            }
            if let Some(result) = resize_area_quarter_fast(
                &src_rows, args.dst, src_width, src_height, dst_width, dst_height, bpp,
            ) {
                let (result, backend) = result;
                self.metrics.select_backend(backend);
                return self.finish_resize_metrics(timer, result, metrics_input);
            }
            self.metrics
                .select_backend(CvBackendKind::ScalarSpecialized);
            let result = resize_area_downscale(
                src_rows, args.dst, src_width, src_height, dst_height, dst_width, bpp,
            );
            self.finish_resize_metrics(timer, result, metrics_input)
        } else {
            if args.interpolation != Interpolation::Nearest {
                return Err(EidosError::IncompatibleFrames {
                    reason: "unsupported resize interpolation",
                });
            }
            if let Some(result) = resize_nearest_integer_downscale_fast(
                &src_rows, args.dst, src_width, src_height, dst_width, dst_height, bpp,
            ) {
                let (result, backend) = result;
                self.metrics.select_backend(backend);
                return self.finish_resize_metrics(timer, result, metrics_input);
            }
            if let Some(result) = resize_nearest_integer_upscale_fast(
                &src_rows, args.dst, src_width, src_height, dst_width, dst_height, bpp,
            ) {
                let (result, backend) = result;
                self.metrics.select_backend(backend);
                return self.finish_resize_metrics(timer, result, metrics_input);
            }
            self.metrics
                .select_backend(CvBackendKind::ScalarSpecialized);
            let result =
                eidos_frame::row_execution::for_each_visible_row_mut(args.dst, 0, |dy, dst_row| {
                    let sy = dy.saturating_mul(src_height) / dst_height;
                    let src_row = src_rows.row(sy).ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "resize source row is outside frame data",
                    })?;
                    for dx in 0..dst_width {
                        let sx = dx.saturating_mul(src_width) / dst_width;
                        copy_pixel(src_row.data(), dst_row, sx, dx, bpp, "resize")?;
                    }
                    Ok(())
                });
            self.finish_resize_metrics(timer, result, metrics_input)
        }
    }

    pub fn apply_roi(&mut self, args: ResizeRoiArgs<'_>) -> EidosResult<()> {
        let src_descriptor = args.src.descriptor();
        let dst_descriptor = args.dst.descriptor();
        let timer = self.metrics.begin(
            src_descriptor.fourcc,
            dst_descriptor.fourcc,
            CvDimensions {
                width: src_descriptor.width,
                height: src_descriptor.height,
            },
            Some(CvDimensions {
                width: args.src_roi.width,
                height: args.src_roi.height,
            }),
        );
        validate_compatible_format(args.src, args.dst)?;
        validate_no_alias_if_required(args.src, args.dst)?;
        let kernel = nearest_resize_kernel(src_descriptor.fourcc, dst_descriptor.fourcc)?;
        validate_readable(args.src)?;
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
            Interpolation::Nearest => {
                resize_roi_nearest(src_rows, args.dst, args.src_roi, dst_width, dst_height, bpp)
            }
            Interpolation::Linear => {
                resize_roi_linear(src_rows, args.dst, args.src_roi, dst_width, dst_height, bpp)
            }
            Interpolation::Area | Interpolation::Cubic | Interpolation::Lanczos3 => {
                Err(EidosError::IncompatibleFrames {
                    reason: "ROI resize supports nearest and linear interpolation",
                })
            }
        };
        self.finish_resize_metrics(timer, result, metrics_input)
    }

    fn finish_resize_metrics(
        &mut self,
        timer: eidos_core::CvTimer,
        result: EidosResult<eidos_frame::row_execution::RowExecutionReport>,
        input: ResizeMetricsInput,
    ) -> EidosResult<()> {
        if let Ok(execution) = &result {
            self.metrics.select_parallelism(
                if execution.used_rayon() {
                    eidos_core::CvParallelismKind::Rayon
                } else {
                    eidos_core::CvParallelismKind::Serial
                },
                execution.worker_threads(),
            );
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

    fn finish_serial_resize_metrics(
        &mut self,
        timer: eidos_core::CvTimer,
        result: EidosResult<()>,
        input: ResizeMetricsInput,
    ) -> EidosResult<()> {
        if result.is_ok() {
            self.metrics
                .select_parallelism(eidos_core::CvParallelismKind::Serial, 1);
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
        result
    }
}

impl Default for NearestResizer {
    fn default() -> Self {
        Self::new()
    }
}

impl CvInstrumentedOp for NearestResizer {
    fn operation_id(&self) -> CvOperationId {
        CvOperationId::GeometryNearestResize
    }

    fn supported_paths(&self) -> &'static [CvPathDeclaration] {
        Self::supported_paths()
    }

    fn metrics_level(&self) -> CvMetricsLevel {
        self.metrics.level()
    }

    fn set_metrics_level(&mut self, level: CvMetricsLevel) {
        self.metrics.set_level(level);
    }

    fn path_policy(&self) -> CvPathPolicy {
        self.metrics.path_policy()
    }

    fn set_path_policy(&mut self, policy: CvPathPolicy) {
        self.metrics.set_path_policy(policy);
    }

    fn metrics(&self) -> &CvOperationMetrics {
        self.metrics.metrics()
    }

    fn reset_metrics(&mut self) {
        self.metrics.reset();
    }
}
