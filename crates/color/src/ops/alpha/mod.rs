use super::*;
use crate::ops::baseline::{AlphaRowsExecution, alpha_rows};

const ALPHA_PREMULTIPLY_PATHS: &[CvPathDeclaration] = &[
    alpha_path(CvOperationId::ColorAlphaPremultiply, FourCc::RGBA),
    alpha_path(CvOperationId::ColorAlphaPremultiply, FourCc::BGRA),
];
const ALPHA_UNPREMULTIPLY_PATHS: &[CvPathDeclaration] = &[
    alpha_path(CvOperationId::ColorAlphaUnpremultiply, FourCc::RGBA),
    alpha_path(CvOperationId::ColorAlphaUnpremultiply, FourCc::BGRA),
];

impl AlphaPremultiply {
    pub fn new() -> Self {
        Self {
            metrics: eidos_core::CvMetricsState::new(CvOperationId::ColorAlphaPremultiply),
        }
    }

    pub fn apply(&mut self, args: ColorAdjustArgs<'_>) -> EidosResult<()> {
        apply_alpha(&mut self.metrics, args.frame, true)
    }
}

impl Default for AlphaPremultiply {
    fn default() -> Self {
        Self::new()
    }
}

eidos_core::impl_cv_instrumented_op!(
    AlphaPremultiply,
    CvOperationId::ColorAlphaPremultiply,
    paths = ALPHA_PREMULTIPLY_PATHS
);

impl AlphaUnpremultiply {
    pub fn new() -> Self {
        Self {
            metrics: eidos_core::CvMetricsState::new(CvOperationId::ColorAlphaUnpremultiply),
        }
    }

    pub fn apply(&mut self, args: ColorAdjustArgs<'_>) -> EidosResult<()> {
        apply_alpha(&mut self.metrics, args.frame, false)
    }
}

impl Default for AlphaUnpremultiply {
    fn default() -> Self {
        Self::new()
    }
}

eidos_core::impl_cv_instrumented_op!(
    AlphaUnpremultiply,
    CvOperationId::ColorAlphaUnpremultiply,
    paths = ALPHA_UNPREMULTIPLY_PATHS
);

fn apply_alpha(
    metrics: &mut eidos_core::CvMetricsState,
    frame: &mut eidos_core::FrameLease,
    premultiply: bool,
) -> EidosResult<()> {
    let descriptor = frame.descriptor();
    let dimensions = CvDimensions {
        width: descriptor.width,
        height: descriptor.height,
    };
    let timer = metrics.begin(descriptor.fourcc, descriptor.fourcc, dimensions, None);
    let result = alpha_rows(frame, premultiply);
    if let Ok(execution) = &result {
        let has_alpha = matches!(
            execution.channels,
            PackedChannels::Rgba | PackedChannels::Bgra
        );
        metrics.select_path(if has_alpha {
            CvPathKind::Native
        } else {
            CvPathKind::Unsupported
        });
        metrics.select_backend(alpha_backend(premultiply, execution));
        if let Some(rows) = execution.rows {
            record_row_parallelism(metrics, rows);
            let pixels = u64::from(descriptor.width) * u64::from(descriptor.height);
            metrics.record_pixels(pixels, pixels);
            let bytes = pixels.saturating_mul(execution.channels.bytes_per_pixel() as u64);
            metrics.record_io_bytes(bytes, bytes);
        } else {
            metrics.select_parallelism(eidos_core::CvParallelismKind::Serial, 1);
        }
    }
    metrics.finish(timer);
    result.map(|_| ())
}

fn alpha_backend(premultiply: bool, execution: &AlphaRowsExecution) -> CvBackendKind {
    if premultiply
        && matches!(
            execution.channels,
            PackedChannels::Rgba | PackedChannels::Bgra
        )
    {
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        if eidos_core::detected_neon_features().supports(eidos_core::NeonFeature::Neon) {
            return CvBackendKind::Neon;
        }
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        if eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Ssse3) {
            return CvBackendKind::X86Ssse3;
        }
    }
    let _ = premultiply;
    CvBackendKind::ScalarSpecialized
}

const fn alpha_path(operation_id: CvOperationId, format: FourCc) -> CvPathDeclaration {
    CvPathDeclaration::new(operation_id, CvPathKind::Native, format, format, 4, 4)
}
