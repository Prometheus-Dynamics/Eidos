use super::*;
use crate::ops::baseline::{copy_mask_rows, fill_mask_rows, sparse_apply_mask_rows};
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

    pub fn with_metrics_level(mut self, level: CvMetricsLevel) -> Self {
        self.set_metrics_level(level);
        self
    }

    pub fn with_path_policy(mut self, policy: CvPathPolicy) -> Self {
        self.set_path_policy(policy);
        self
    }

    pub fn apply(&mut self, args: InvertMaskArgs<'_>) -> EidosResult<()> {
        let descriptor = args.mask.as_frame().descriptor();
        let timer = self.metrics.begin(
            descriptor.fourcc,
            descriptor.fourcc,
            CvDimensions {
                width: descriptor.width,
                height: descriptor.height,
            },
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
            self.metrics.select_parallelism(
                if execution.used_rayon() {
                    eidos_core::CvParallelismKind::Rayon
                } else {
                    eidos_core::CvParallelismKind::Serial
                },
                execution.worker_threads(),
            );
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

impl CvInstrumentedOp for InvertMask {
    fn operation_id(&self) -> CvOperationId {
        CvOperationId::MaskInvert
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
        Self
    }

    pub fn apply(&mut self, args: MaskCopyArgs<'_>) -> EidosResult<()> {
        validate_mask_dst(args.src)?;
        validate_mask_dst(args.dst)?;
        validate_same_dimensions(args.src.as_frame(), args.dst.as_frame())?;
        validate_no_alias_if_required(args.src.as_frame(), args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;
        copy_mask_rows(args.src, args.dst, args.roi)
    }
}

impl MaskFill {
    pub fn new() -> Self {
        Self
    }

    pub fn apply(&mut self, args: MaskFillArgs<'_>) -> EidosResult<()> {
        validate_mask_dst(args.mask)?;
        validate_writable(args.mask.as_frame_mut())?;
        fill_mask_rows(args.mask, args.value, args.roi)
    }
}

impl MaskSparseApply {
    pub fn new() -> Self {
        Self
    }

    pub fn apply(&mut self, args: MaskSparseApplyArgs<'_>) -> EidosResult<u32> {
        validate_mask_dst(args.src)?;
        validate_mask_dst(args.dst)?;
        validate_same_dimensions(args.src.as_frame(), args.dst.as_frame())?;
        validate_no_alias_if_required(args.src.as_frame(), args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;
        sparse_apply_mask_rows(args.src, args.dst, args.value)
    }
}
