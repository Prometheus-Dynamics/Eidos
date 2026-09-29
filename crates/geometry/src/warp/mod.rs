use eidos_core::CvBackendKind;
use eidos_frame::row_execution::RowExecutionReport;

#[derive(Clone, Copy, Debug)]
pub(crate) struct WarpRowExecution {
    pub(crate) rows: RowExecutionReport,
    pub(crate) backend: CvBackendKind,
}

/// The backend stored in an atomic row-backend accumulator.
pub(crate) fn warp_backend_from_u8(value: u8) -> CvBackendKind {
    [
        CvBackendKind::X86Sse2,
        CvBackendKind::X86Ssse3,
        CvBackendKind::X86Sse41,
        CvBackendKind::X86Avx2,
        CvBackendKind::Neon,
        CvBackendKind::PortableSimd,
    ]
    .into_iter()
    .find(|&kind| kind as u8 == value)
    .unwrap_or(CvBackendKind::ScalarSpecialized)
}

impl WarpRowExecution {
    pub(crate) const fn scalar(rows: RowExecutionReport) -> Self {
        Self {
            rows,
            backend: CvBackendKind::ScalarSpecialized,
        }
    }
}

mod api;
pub(crate) use api::*;
mod fast_paths;
pub(crate) use fast_paths::*;
mod lane_points;
pub(crate) use lane_points::{
    AffineRowPoints, NearestLanePoints, PerspectiveRowPoints, SpanPoints,
};
mod linear_clamp;
pub(crate) use linear_clamp::*;
mod nearest_clamp;
pub(crate) use nearest_clamp::*;
mod remap_sampling;
pub(crate) use remap_sampling::*;
