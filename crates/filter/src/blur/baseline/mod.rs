pub(in crate::blur) use super::*;
mod box_blur;
pub(crate) use box_blur::*;
mod bilateral;
pub(crate) use bilateral::*;
mod local_3x3;
pub(crate) use local_3x3::*;
mod local_filters;
pub(crate) use local_filters::*;
mod gaussian;
pub(crate) use gaussian::*;
mod median_speckle;
pub(crate) use median_speckle::*;
mod utils;
pub(crate) use utils::*;
#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
mod neon;
#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
mod x86;

/// Execution details for a composed blur whose Rayon workers each retain a
/// private three-row horizontal ring.
///
/// The task-local rings are deliberately transient rather than retained by the
/// operation facade. `transient_scratch_bytes` is their peak concurrent heap
/// footprint (one ring per available worker), so facade metrics can account
/// for the memory even though it is released before `apply` returns.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ParallelBlurExecution {
    pub(crate) report: eidos_frame::row_execution::RowExecutionReport,
    pub(crate) transient_scratch_bytes: usize,
}

/// Mirrors the shared row executor's conservative automatic scheduling gate.
///
/// Full-frame separable filters trade their small serial row ring for a full
/// horizontal intermediate when rows can be consumed independently. Keeping
/// this gate aligned with `eidos-frame` prevents allocating that intermediate
/// only for the output dispatcher to select its serial route.
#[cfg(feature = "rayon")]
pub(crate) fn rayon_blur_work_is_sufficient(width: usize, height: usize) -> bool {
    let workers = rayon::current_num_threads().max(1);
    workers > 1
        && height >= workers.saturating_mul(2)
        && width.saturating_mul(height)
            >= workers.saturating_mul(eidos_frame::row_execution::AUTO_MIN_VISIBLE_BYTES_PER_WORKER)
}
