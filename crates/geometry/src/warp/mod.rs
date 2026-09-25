use eidos_core::CvBackendKind;
use eidos_frame::row_execution::RowExecutionReport;

#[derive(Clone, Copy, Debug)]
pub(crate) struct WarpRowExecution {
    pub(crate) rows: RowExecutionReport,
    pub(crate) backend: CvBackendKind,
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
mod linear_clamp;
pub(crate) use linear_clamp::*;
mod nearest_clamp;
pub(crate) use nearest_clamp::*;
mod remap_sampling;
pub(crate) use remap_sampling::*;
