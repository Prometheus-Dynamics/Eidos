//! Sliced frames: frames handed out while their rows are still being
//! written (`FrameLease::progress`), with the searched pyramid level as a
//! companion that fills with them. [`drive_slices`] begins a tracked
//! detector's frame on the rows final when it runs and hands it each later
//! slice's rows as they land (`TrackedTagDetector::rows_ready`), so only
//! the rest of the work is left once the frame completes.

use daedalus::runtime::NodeError;
use eidos_core::FrameLease;
use eidos_detectors::EidosResult;
use eidos_detectors::aruco::{TrackedTagArgs, TrackedTagDetector, TrackedTagSlices};
use eidos_frame::ResidentLuma;
use styx_core::buffer::ProgressWait;

use crate::support::{FRAME_WAIT, frame_failed, frame_size, frame_stalled, node_error};

/// Whether `frame` is sliced (its rows still arriving) and carries pyramid
/// level `level`, the level a tracked detector searches: its level, which
/// [`drive_slices`] can start on. A sliced frame without it is read once
/// complete.
pub(crate) fn sliced_level(frame: &FrameLease, level: u8) -> Option<&FrameLease> {
    let sliced = frame
        .progress()
        .is_some_and(|progress| !progress.is_complete());
    if sliced {
        frame.pyramid_level(level)
    } else {
        None
    }
}

/// Runs `detector` over `frame` and its `level` while their rows arrive:
/// `begin` starts the frame (`TrackedTagDetector::begin_frame` or
/// `begin_frame_with`), then each slice's rows go to `rows_ready` as they
/// become final, until the frame is complete. An uncached level is copied
/// into host memory as its rows become final, and the detector reads the
/// copy: once this returns, `resident.get(0, level)` is the complete level
/// to finish the frame on. A frame that fails or stalls is abandoned
/// (`TrackedTagDetector::abandon`) and is an error.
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
) -> Result<(), NodeError> {
    // The level the detector reads: its copy when uncached (filled to the
    // rows final so far), else the level itself.
    resident.begin(0, args.level).map_err(node_error)?;
    fn read<'a>(args: TrackedTagArgs<'a>, resident: &'a ResidentLuma) -> TrackedTagArgs<'a> {
        TrackedTagArgs {
            level: resident.get(0, args.level),
            ..args
        }
    }
    begin(detector, read(args, resident), slices).map_err(node_error)?;
    if let Some(progress) = args.frame.progress() {
        let heights = (frame_size(args.frame).1, frame_size(args.level).1);
        // Rows final so far, within each buffer (a level without progress
        // of its own is complete).
        let final_rows = || {
            (
                progress.rows().min(heights.0),
                args.level
                    .progress()
                    .map_or(heights.1, |level| level.rows().min(heights.1)),
            )
        };
        let mut ready = (0, 0);
        loop {
            let rows = final_rows();
            if rows != ready {
                ready = rows;
                if let Err(error) = resident
                    .copy_rows(0, args.level, ready.1 as usize)
                    .and_then(|()| {
                        detector.rows_ready(
                            read(args, resident),
                            ready.0 as usize,
                            ready.1 as usize,
                            slices,
                        )
                    })
                {
                    detector.abandon(slices);
                    return Err(node_error(error));
                }
            }
            match progress.wait(ready.0 + 1, FRAME_WAIT) {
                ProgressWait::Rows(_) => {}
                ProgressWait::Complete => break,
                ProgressWait::Failed => {
                    detector.abandon(slices);
                    return Err(frame_failed());
                }
                ProgressWait::TimedOut => {
                    detector.abandon(slices);
                    return Err(frame_stalled());
                }
            }
        }
    }
    if let Err(error) = resident.copy_rows(0, args.level, usize::MAX) {
        detector.abandon(slices);
        return Err(node_error(error));
    }
    Ok(())
}
