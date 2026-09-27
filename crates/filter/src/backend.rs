//! Backend labels for filter telemetry.
//!
//! Labeling rule for multi-pass operations: an operation reports the backend
//! of the kernel that writes its primary output pixels (the vertical, blend,
//! magnitude or suppression pass). Passes that only fill intermediates
//! (horizontal sums, tile statistics, histograms, min/max scans) and secondary
//! outputs do not set the label, so a vector step used only there still
//! reports `ScalarSpecialized`. Row dispatchers return the backend they ran
//! and operations record that value rather than predicting it.

#[cfg(any(feature = "simd", feature = "rayon"))]
use eidos_core::CvBackendKind;

/// Label for the portable `simd` row kernels: `PortableSimd` when `wide`
/// lowers to hardware vectors on this target, otherwise its scalar fallback.
#[cfg(feature = "simd")]
pub(crate) const fn portable_simd_backend() -> CvBackendKind {
    if eidos_frame::row_kernels::simd::is_hardware_accelerated() {
        CvBackendKind::PortableSimd
    } else {
        CvBackendKind::ScalarSpecialized
    }
}

/// Collects the backend row kernels report from row-executor workers.
///
/// Every row of one call runs the same dispatcher at the same width, so the
/// first reported value stands for the call.
#[cfg(feature = "rayon")]
#[derive(Default)]
pub(crate) struct RowBackend(std::sync::OnceLock<CvBackendKind>);

#[cfg(feature = "rayon")]
impl RowBackend {
    pub(crate) fn note(&self, backend: CvBackendKind) {
        let _ = self.0.set(backend);
    }

    /// The reported backend, or `ScalarSpecialized` when no row ran.
    pub(crate) fn get(&self) -> CvBackendKind {
        self.0
            .get()
            .copied()
            .unwrap_or(CvBackendKind::ScalarSpecialized)
    }
}
