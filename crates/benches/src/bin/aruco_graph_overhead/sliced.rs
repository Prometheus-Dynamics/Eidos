//! Frames handed over while simulating readout pacing (`--slices`): on Styx
//! `next`, frames are complete on acquisition (no `FrameProgress` or companion
//! pyramid levels on `FrameLease`), so `hand_over` returns a shared handle to
//! the complete frame alongside a camera pacing thread sleeping across the
//! slice intervals.

use std::sync::Arc;
use std::thread;
use std::time::Duration;

use eidos_core::FrameLease;

use super::BoxResult;

/// Hands over `frame` alongside a pacing thread that sleeps across `slices`
/// intervals spanning `readout`.
pub(super) fn hand_over(
    frame: &Arc<FrameLease>,
    slices: usize,
    readout: Duration,
) -> BoxResult<(Arc<FrameLease>, thread::JoinHandle<()>)> {
    let slices = slices.max(1) as u32;
    let pause = readout / slices;
    let camera = thread::spawn(move || {
        for _ in 2..=slices {
            thread::sleep(pause);
        }
    });
    Ok((Arc::clone(frame), camera))
}
