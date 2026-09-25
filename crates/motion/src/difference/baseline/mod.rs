mod frame_difference;
pub(crate) use frame_difference::*;
mod roi_abs_diff;
pub(crate) use roi_abs_diff::*;
mod hysteresis;
pub(crate) use hysteresis::*;
mod utils;
pub(crate) use crate::{
    DifferenceMode, EidosResult, FrameDifferenceConfig, MotionCleanupConfig,
    ThresholdDifferenceConfig,
};
pub(crate) use eidos_core::{EidosError, FourCc};
pub(crate) use eidos_frame::{
    LumaDifferenceMode, LumaRow, LumaRows, LumaSourceKind, PackedChannels,
};
pub(crate) use utils::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct MotionRowExecutionReport {
    used_rayon: bool,
    worker_threads: usize,
}

impl MotionRowExecutionReport {
    pub(crate) const fn serial() -> Self {
        Self {
            used_rayon: false,
            worker_threads: 1,
        }
    }

    pub(crate) const fn from_rows(report: eidos_frame::row_execution::RowExecutionReport) -> Self {
        Self {
            used_rayon: report.used_rayon(),
            worker_threads: report.worker_threads(),
        }
    }

    pub(crate) const fn used_rayon(self) -> bool {
        self.used_rayon
    }

    pub(crate) const fn worker_threads(self) -> usize {
        self.worker_threads
    }
}
