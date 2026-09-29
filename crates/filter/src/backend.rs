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

/// Runs `route`, which returns the backend of the rows it ran, and returns
/// the backend that wrote most output pixels. Rows that note their pixels
/// decide it; a route that noted none wrote all `pixels` itself with the
/// backend it returned, and that is noted for it.
pub(crate) fn noted_route<T>(
    pixels: u64,
    route: impl FnOnce() -> crate::EidosResult<(T, CvBackendKind)>,
) -> crate::EidosResult<(T, CvBackendKind)> {
    let (result, summary) =
        eidos_frame::backend_tally::tally_summary(CvBackendKind::ScalarSpecialized, route);
    let (value, backend) = result?;
    if summary.pixels != 0 {
        return Ok((value, summary.backend));
    }
    eidos_frame::backend_tally::note(backend, usize::try_from(pixels).unwrap_or(usize::MAX));
    Ok((value, backend))
}

/// [`eidos_frame::backend_tally::tally`] for a whole operation call: the
/// backend that wrote most output pixels, where the rows noted theirs. A
/// route whose rows note nothing wrote its `pixels` output pixels itself
/// with the `route` backend, and that is noted, so every route reports.
pub(crate) fn tally_route<T>(
    route: CvBackendKind,
    pixels: u64,
    work: impl FnOnce() -> T,
) -> (T, CvBackendKind) {
    let (value, summary) = eidos_frame::backend_tally::tally_summary(route, work);
    if summary.pixels == 0 {
        eidos_frame::backend_tally::note(route, usize::try_from(pixels).unwrap_or(usize::MAX));
    }
    (value, summary.backend)
}

/// Notes that `backend` wrote all `pixels` output pixels of a route whose
/// rows do not note their own.
pub(crate) fn note_route_pixels(backend: CvBackendKind, pixels: u64) {
    eidos_frame::backend_tally::note(backend, usize::try_from(pixels).unwrap_or(usize::MAX));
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
