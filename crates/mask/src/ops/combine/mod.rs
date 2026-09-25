use super::*;
use crate::ops::baseline::combine_frames;
impl MaskCombine {
    pub fn new(op: MaskCombineOp) -> Self {
        Self {
            op,
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MaskCombine),
        }
    }

    pub fn op(&self) -> MaskCombineOp {
        self.op
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        MASK_COMBINE_PATHS
    }

    pub fn with_metrics_level(mut self, level: CvMetricsLevel) -> Self {
        self.set_metrics_level(level);
        self
    }

    pub fn with_path_policy(mut self, policy: CvPathPolicy) -> Self {
        self.set_path_policy(policy);
        self
    }

    pub fn apply(&mut self, args: MaskCombineArgs<'_>) -> EidosResult<()> {
        let descriptor = args.lhs.as_frame().descriptor();
        let timer = self.metrics.begin(
            descriptor.fourcc,
            args.dst.as_frame().descriptor().fourcc,
            CvDimensions {
                width: descriptor.width,
                height: descriptor.height,
            },
            None,
        );
        validate_mask_dst(args.lhs)?;
        validate_mask_dst(args.rhs)?;
        validate_mask_dst(args.dst)?;
        validate_same_dimensions(args.lhs.as_frame(), args.rhs.as_frame())?;
        validate_same_dimensions(args.lhs.as_frame(), args.dst.as_frame())?;
        validate_no_alias_if_required(args.lhs.as_frame(), args.dst.as_frame())?;
        validate_no_alias_if_required(args.rhs.as_frame(), args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;

        self.metrics.select_path(CvPathKind::Native);
        self.metrics.select_backend(mask_combine_backend());
        let result = combine_frames(
            self.op,
            args.lhs.as_frame(),
            args.rhs.as_frame(),
            args.dst.as_frame_mut(),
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
            self.metrics.record_pixels(pixels.saturating_mul(2), pixels);
            self.metrics
                .record_io_bytes(pixels.saturating_mul(2), pixels);
        }
        self.metrics.finish(timer);
        result.map(|_| ())
    }
}

impl CvInstrumentedOp for MaskCombine {
    fn operation_id(&self) -> CvOperationId {
        CvOperationId::MaskCombine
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

fn mask_combine_backend() -> CvBackendKind {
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

const MASK_COMBINE_PATHS: &[CvPathDeclaration] = &[
    mask_combine_path(FourCc::R8, FourCc::R8),
    mask_combine_path(FourCc::R8, FourCc::GREY),
    mask_combine_path(FourCc::GREY, FourCc::R8),
    mask_combine_path(FourCc::GREY, FourCc::GREY),
];

const fn mask_combine_path(input: FourCc, output: FourCc) -> CvPathDeclaration {
    CvPathDeclaration::new(
        CvOperationId::MaskCombine,
        CvPathKind::Native,
        input,
        output,
        2,
        1,
    )
}
