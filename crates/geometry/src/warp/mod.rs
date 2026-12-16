use eidos_core::CvBackendKind;
use eidos_frame::row_execution::ExecutionSummary;

#[derive(Clone, Copy, Debug)]
pub(crate) struct WarpRowExecution {
    pub(crate) rows: ExecutionSummary,
    pub(crate) backend: CvBackendKind,
}

impl WarpRowExecution {
    pub(crate) fn scalar(rows: impl Into<ExecutionSummary>) -> Self {
        Self {
            rows: rows.into(),
            backend: CvBackendKind::ScalarSpecialized,
        }
    }
}

mod api;
pub(crate) use api::*;
mod fast_paths;
pub(crate) use fast_paths::*;
mod kernel_lanes;
mod kernel_remap;
pub(crate) use kernel_remap::*;
mod lane_points;
pub(crate) use lane_points::{
    AffineRowPoints, NearestLanePoints, PerspectiveRowPoints, SpanPoints,
};
mod linear_clamp;
pub(crate) use linear_clamp::*;
mod linear_fixed;
pub(crate) use linear_fixed::*;
mod linear_lanes;
pub(crate) use linear_lanes::{LinearMath, linear_math};
mod nearest_clamp;
pub(crate) use nearest_clamp::*;
mod remap_sampling;
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
pub(crate) mod rvv;
pub(crate) use remap_sampling::*;
