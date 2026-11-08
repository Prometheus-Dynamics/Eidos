//! Frames handed over while their rows are still being read out
//! (`--slices`): a frame and its half-size level over host buffers whose
//! `FrameProgress` a camera thread advances a slice at a time. The pixels
//! are final from the start; only the progress moves, so a reader that reads
//! just the published rows sees what it would see on a camera.

use std::sync::Arc;
use std::thread;
use std::time::Duration;

use eidos_core::FrameLease;
use styx_core::buffer::{
    CompanionKind, CpuAccess, ExternalBacking, FrameProgress, FrameProgressRef, shared_backing,
};

use super::BoxResult;

/// One plane's bytes and its output in the frame's progress.
struct Rows {
    bytes: Vec<u8>,
    progress: Arc<FrameProgress>,
    output: usize,
}

impl ExternalBacking for Rows {
    fn plane_data(&self, index: usize) -> Option<&[u8]> {
        (index == 0).then_some(self.bytes.as_slice())
    }

    fn progress(&self) -> Option<FrameProgressRef<'_>> {
        Some(self.progress.output(self.output))
    }

    fn cpu_access(&self) -> CpuAccess {
        CpuAccess::Cached
    }
}

/// `frame` (one plane, with its level 1) as a frame being read out: its
/// first slice published, and the camera thread that publishes the rest,
/// `slices` slices spread over `readout`, then completes it.
pub(super) fn hand_over(
    frame: &FrameLease,
    slices: usize,
    readout: Duration,
) -> BoxResult<(FrameLease, thread::JoinHandle<()>)> {
    let level = frame
        .pyramid_level(1)
        .ok_or("--slices needs the half-size level")?;
    let height = |frame: &FrameLease| frame.meta().format.resolution.height.get();
    let heights = [height(frame), height(level)];
    let progress = Arc::new(FrameProgress::new([0, 0]));
    let over = |plane: &FrameLease, output: usize| {
        let mut meta = plane.meta().clone();
        meta.residency = None;
        // The plane's bytes from 0, whatever its offset in its own buffer.
        let mut layouts = plane.layouts();
        layouts.truncate(1);
        layouts[0].offset = 0;
        FrameLease::from_external(
            meta,
            layouts,
            shared_backing(Rows {
                bytes: plane.planes()[0].data().to_vec(),
                progress: Arc::clone(&progress),
                output,
            }),
        )
    };
    let sliced =
        over(frame, 0).with_companion(CompanionKind::Pyramid { level: 1 }, over(level, 1))?;
    let slices = slices.max(1) as u32;
    let rows_at = move |slice: u32| {
        let rows = (heights[0] * slice).div_ceil(slices).min(heights[0]);
        // The level's rows come with the frame's; its last with the last.
        let level_rows = if rows == heights[0] {
            heights[1]
        } else {
            (rows / 2).min(heights[1])
        };
        [rows, level_rows]
    };
    progress.publish(rows_at(1));
    let pause = readout / slices;
    let camera = thread::spawn(move || {
        for slice in 2..=slices {
            thread::sleep(pause);
            progress.publish(rows_at(slice));
        }
        progress.complete(heights);
    });
    Ok((sliced, camera))
}
