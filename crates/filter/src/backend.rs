//! Backend labels for filter telemetry.
//!
//! Labeling rule for multi-pass operations: an operation reports the backend
//! of the kernel that writes its primary output pixels (the vertical, blend,
//! magnitude or suppression pass). Passes that only fill intermediates
//! (horizontal sums, tile statistics, histograms, min/max scans) and secondary
//! outputs do not set the label, so a vector step used only there still
//! reports `ScalarSpecialized`. Row dispatchers return the backend they ran
//! and operations record that value rather than predicting it.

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

/// Notes one output row whose first `vector_pixels` came from `backend`'s
/// full registers and whose borders and tail ran as single lanes.
pub(crate) fn note_vector_row(backend: CvBackendKind, width: usize, vector_pixels: usize) {
    eidos_frame::backend_tally::note(backend, vector_pixels);
    eidos_frame::backend_tally::note(
        CvBackendKind::ScalarSpecialized,
        width.saturating_sub(vector_pixels),
    );
}
