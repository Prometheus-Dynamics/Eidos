//! Sliced frames: on Styx `next`, frames are complete when acquired
//! (no `FrameLease::progress` or companion pyramid levels), so `sliced_level`
//! returns `None` and `drive_slices` completes the single pass immediately.

use daedalus_cpu_author::Fault;
use eidos_core::FrameLease;
use eidos_detectors::EidosResult;
use eidos_detectors::aruco::{TrackedTagArgs, TrackedTagDetector, TrackedTagSlices};
use eidos_frame::ResidentLuma;

use crate::support::node_error;

/// On Styx `next`, frames are complete on acquisition (no sliced progress),
/// so no frame is in-flight sliced.
pub(crate) fn sliced_level(_frame: &FrameLease, _level: u8) -> Option<&FrameLease> {
    None
}

/// Runs `detector` over `frame` and its `level`: begins the frame and copies
/// the level into `resident`.
pub(crate) fn drive_slices(
    detector: &mut TrackedTagDetector,
    args: TrackedTagArgs<'_>,
    slices: &mut TrackedTagSlices,
    resident: &mut ResidentLuma,
    begin: impl FnOnce(
        &mut TrackedTagDetector,
        TrackedTagArgs<'_>,
        &mut TrackedTagSlices,
    ) -> EidosResult<()>,
) -> Result<(), Fault> {
    resident.begin(0, args.level).map_err(node_error)?;
    fn read<'a>(args: TrackedTagArgs<'a>, resident: &'a ResidentLuma) -> TrackedTagArgs<'a> {
        TrackedTagArgs {
            level: resident.get(0, args.level),
            ..args
        }
    }
    begin(detector, read(args, resident), slices).map_err(node_error)?;
    if let Err(error) = resident.copy_rows(0, args.level, usize::MAX) {
        detector.abandon(slices);
        return Err(node_error(error));
    }
    Ok(())
}
