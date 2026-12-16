use super::*;
use crate::ops::baseline::{copy_mask_rows, fill_mask_rows, sparse_apply_mask_rows};
use crate::telemetry::MeasureNoted as _;
use crate::telemetry::{mask_run, pixel_count};
use eidos_core::FrameLeaseCompat as _;
pub struct InvertMask {
    metrics: eidos_core::CvMetricsState,
}

impl InvertMask {
    pub fn new() -> Self {
        Self {
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MaskInvert),
        }
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        INVERT_MASK_PATHS
    }

    pub fn apply(&mut self, args: InvertMaskArgs<'_>) -> EidosResult<()> {
        let descriptor = args.mask.as_frame().descriptor();
        let timer = self.metrics.begin(
            descriptor.fourcc,
            descriptor.fourcc,
            CvDimensions::from(&descriptor),
            None,
        );
        validate_mask_dst(args.mask)?;
        validate_writable(args.mask.as_frame_mut())?;
        self.metrics.select_path(CvPathKind::Native);
        // Native x86/NEON lanes run the vector rows; on `wide` they measured
        // 1.1-1.16x slower than the eidos-frame word rows (2160x2880). Only
        // the vector rows note their backend; the word rows are the fallback.
        // `wide` inverts on the vector layer on x86-64 hosts (0.79-0.88x of
        // the word rows); on the CM5 it tied (0.96-0.97x) and keeps them.
        let native = crate::luma_vector::native_or_wide(!cfg!(target_arch = "aarch64"));
        let (result, backend) = crate::telemetry::tally_route(
            CvBackendKind::ScalarSpecialized,
            crate::telemetry::pixel_count(descriptor.width, descriptor.height),
            || {
                eidos_frame::row_execution::for_each_visible_band_mut_with_policy_and_hint(
                    args.mask.as_frame_mut(),
                    0,
                    eidos_frame::row_execution::light_kernel_policy(pixel_count(
                        descriptor.width,
                        descriptor.height,
                    ) as usize),
                    eidos_frame::row_execution::RowExecutionWorkHint::Balanced,
                    |_, mut band| {
                        let (count, stride, width) = (band.len(), band.stride(), band.row_bytes());
                        let data = band.data_mut();
                        // Tight rows invert as one span.
                        let (rows, span) = if stride == width {
                            (1, count * width)
                        } else {
                            (count, width)
                        };
                        for row in 0..rows {
                            let row = &mut data[row * stride..row * stride + span];
                            if native {
                                crate::luma_vector::map_in_place(crate::luma_vector::Not, row);
                            } else {
                                eidos_frame::invert_mask_row(row);
                            }
                        }
                        Ok(())
                    },
                )
            },
        );
        self.metrics.select_backend(backend);
        if let Ok(execution) = &result {
            execution.record_into(&mut self.metrics);
            let pixels = u64::from(descriptor.width) * u64::from(descriptor.height);
            self.metrics.record_pixels(pixels, pixels);
            self.metrics.record_io_bytes(pixels, pixels);
        }
        self.metrics.finish(timer);
        result.map(|_| ())
    }
}

impl Default for InvertMask {
    fn default() -> Self {
        Self::new()
    }
}

eidos_core::impl_cv_instrumented_op!(InvertMask, CvOperationId::MaskInvert);

const INVERT_MASK_PATHS: &[CvPathDeclaration] =
    &[invert_mask_path(FourCc::R8), invert_mask_path(FourCc::GREY)];

const fn invert_mask_path(format: FourCc) -> CvPathDeclaration {
    CvPathDeclaration::new(
        CvOperationId::MaskInvert,
        CvPathKind::Native,
        format,
        format,
        1,
        1,
    )
}

impl MaskCopy {
    pub fn new() -> Self {
        Self {
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MaskCopy),
        }
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        MASK_COPY_PATHS
    }

    pub fn apply(&mut self, args: MaskCopyArgs<'_>) -> EidosResult<()> {
        let descriptor = args.src.as_frame().descriptor();
        self.metrics.measure_noted(
            descriptor.fourcc,
            args.dst.as_frame().descriptor().fourcc,
            CvDimensions::from(&descriptor),
            || {
                validate_mask_dst(args.src)?;
                validate_mask_dst(args.dst)?;
                validate_same_dimensions(args.src.as_frame(), args.dst.as_frame())?;
                validate_no_alias_if_required(args.src.as_frame(), args.dst.as_frame())?;
                validate_writable(args.dst.as_frame_mut())?;
                let (roi, executor) = copy_mask_rows(args.src, args.dst, args.roi)?;
                // Rows are copied with `copy_from_slice` (the platform memcpy).
                let pixels = pixel_count(roi.width, roi.height);
                Ok((
                    (),
                    executor.on(mask_run(CvBackendKind::ScalarSpecialized, pixels, pixels)),
                ))
            },
        )
    }
}

impl Default for MaskCopy {
    fn default() -> Self {
        Self::new()
    }
}

eidos_core::impl_cv_instrumented_op!(MaskCopy, CvOperationId::MaskCopy);

const MASK_COPY_PATHS: &[CvPathDeclaration] =
    &CvPathDeclaration::native_for(CvOperationId::MaskCopy, crate::MASK_FORMATS, 1, 1);

impl MaskFill {
    pub fn new() -> Self {
        Self {
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MaskFill),
        }
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        MASK_FILL_PATHS
    }

    pub fn apply(&mut self, args: MaskFillArgs<'_>) -> EidosResult<()> {
        let descriptor = args.mask.as_frame().descriptor();
        self.metrics.measure_noted(
            descriptor.fourcc,
            descriptor.fourcc,
            CvDimensions::from(&descriptor),
            || {
                validate_mask_dst(args.mask)?;
                validate_writable(args.mask.as_frame_mut())?;
                let (result, backend) =
                    eidos_frame::backend_tally::tally(CvBackendKind::Scalar, || {
                        fill_mask_rows(args.mask, args.value, args.roi)
                    });
                let (roi, executor) = result?;
                Ok((
                    (),
                    executor.on(mask_run(backend, 0, pixel_count(roi.width, roi.height))),
                ))
            },
        )
    }
}

impl Default for MaskFill {
    fn default() -> Self {
        Self::new()
    }
}

eidos_core::impl_cv_instrumented_op!(MaskFill, CvOperationId::MaskFill);

const MASK_FILL_PATHS: &[CvPathDeclaration] =
    &CvPathDeclaration::native_for(CvOperationId::MaskFill, crate::MASK_FORMATS, 0, 1);

impl MaskSparseApply {
    pub fn new() -> Self {
        Self {
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MaskSparseApply),
        }
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        MASK_SPARSE_APPLY_PATHS
    }

    pub fn apply(&mut self, args: MaskSparseApplyArgs<'_>) -> EidosResult<u32> {
        let descriptor = args.src.as_frame().descriptor();
        self.metrics.measure_noted(
            descriptor.fourcc,
            args.dst.as_frame().descriptor().fourcc,
            CvDimensions::from(&descriptor),
            || {
                validate_mask_dst(args.src)?;
                validate_mask_dst(args.dst)?;
                validate_same_dimensions(args.src.as_frame(), args.dst.as_frame())?;
                validate_no_alias_if_required(args.src.as_frame(), args.dst.as_frame())?;
                validate_writable(args.dst.as_frame_mut())?;
                let (result, backend) =
                    eidos_frame::backend_tally::tally(CvBackendKind::Scalar, || {
                        sparse_apply_mask_rows(args.src, args.dst, args.value)
                    });
                let (changed, executor) = result?;
                let pixels = pixel_count(descriptor.width, descriptor.height);
                // Reads the source mask and the destination it blends into.
                let run = executor
                    .on(mask_run(backend, pixels, pixels))
                    .with_io_bytes(pixels.saturating_mul(2), pixels);
                Ok((changed, run))
            },
        )
    }
}

impl Default for MaskSparseApply {
    fn default() -> Self {
        Self::new()
    }
}

eidos_core::impl_cv_instrumented_op!(MaskSparseApply, CvOperationId::MaskSparseApply);

const MASK_SPARSE_APPLY_PATHS: &[CvPathDeclaration] =
    &CvPathDeclaration::native_for(CvOperationId::MaskSparseApply, crate::MASK_FORMATS, 2, 1);
