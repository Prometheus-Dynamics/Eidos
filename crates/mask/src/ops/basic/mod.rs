use super::*;
use crate::ops::baseline::{copy_mask_rows, fill_mask_rows, sparse_apply_mask_rows};
use crate::telemetry::{mask_run, pixel_count};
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
        self.metrics.select_backend(mask_pointwise_backend());
        let result = eidos_frame::row_execution::for_each_visible_row_mut(
            args.mask.as_frame_mut(),
            0,
            |_, row| {
                eidos_frame::invert_mask_row(row);
                Ok(())
            },
        );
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

fn mask_pointwise_backend() -> CvBackendKind {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if eidos_core::detected_neon_features().supports(eidos_core::NeonFeature::Neon) {
        return CvBackendKind::Neon;
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    if eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        return CvBackendKind::X86Sse2;
    }
    CvBackendKind::ScalarSpecialized
}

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
        self.metrics.measure(
            descriptor.fourcc,
            args.dst.as_frame().descriptor().fourcc,
            CvDimensions::from(&descriptor),
            || {
                validate_mask_dst(args.src)?;
                validate_mask_dst(args.dst)?;
                validate_same_dimensions(args.src.as_frame(), args.dst.as_frame())?;
                validate_no_alias_if_required(args.src.as_frame(), args.dst.as_frame())?;
                validate_writable(args.dst.as_frame_mut())?;
                let roi = copy_mask_rows(args.src, args.dst, args.roi)?;
                // Rows are copied with `copy_from_slice` (the platform memcpy).
                let pixels = pixel_count(roi.width, roi.height);
                Ok((
                    (),
                    mask_run(CvBackendKind::ScalarSpecialized, pixels, pixels),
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
        self.metrics.measure(
            descriptor.fourcc,
            descriptor.fourcc,
            CvDimensions::from(&descriptor),
            || {
                validate_mask_dst(args.mask)?;
                validate_writable(args.mask.as_frame_mut())?;
                let (roi, backend) = fill_mask_rows(args.mask, args.value, args.roi)?;
                Ok(((), mask_run(backend, 0, pixel_count(roi.width, roi.height))))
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
        self.metrics.measure(
            descriptor.fourcc,
            args.dst.as_frame().descriptor().fourcc,
            CvDimensions::from(&descriptor),
            || {
                validate_mask_dst(args.src)?;
                validate_mask_dst(args.dst)?;
                validate_same_dimensions(args.src.as_frame(), args.dst.as_frame())?;
                validate_no_alias_if_required(args.src.as_frame(), args.dst.as_frame())?;
                validate_writable(args.dst.as_frame_mut())?;
                let (changed, backend) = sparse_apply_mask_rows(args.src, args.dst, args.value)?;
                let pixels = pixel_count(descriptor.width, descriptor.height);
                // Reads the source mask and the destination it blends into.
                let run = mask_run(backend, pixels, pixels)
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
