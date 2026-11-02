//! Frames handed to a graph while their rows are still being written
//! (sliced frames, `FrameLease::progress`). The tracked detector in one node
//! (`TrackedDetectorTemplate::single_node`) starts on the first rows and
//! reports exactly what it reports for the complete frames; a frame that
//! fails is an error and leaves the tracks as they were; a catalog node
//! reads a sliced frame once it is complete.
//!
//! The sliced frames start as garbage and a writer thread fills them a
//! slice at a time, publishing each slice's rows once written, so a node
//! reading rows that are not final yet would see the garbage.
#![allow(unsafe_code)]

mod common;

use std::cell::UnsafeCell;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use common::{Output, compile, registry, run_graph, testing_pgm, with_half_level};
use daedalus::engine::HostGraph;
use daedalus::runtime::handler_registry::HandlerRegistry;
use eidos_core::FrameLease;
use eidos_daedalus::aruco::Dictionary;
use eidos_daedalus::templates::{
    TrackedDetectorTemplate, TrackingOverrides, ports, tracked_detector_graph,
};
use styx_core::buffer::{
    CompanionKind, CpuAccess, ExternalBacking, FrameProgress, FrameProgressRef,
};
use styx_core::daedalus::shared_frame_payload;

/// Rows of a frame (and of its level, half as many) in each slice.
const SLICE_ROWS: usize = 64;

/// One plane written by a writer thread while readers read the rows it has
/// published. A reader only reads rows `FrameProgress` says are final.
struct GrowingPlane {
    bytes: Box<[UnsafeCell<u8>]>,
    progress: Arc<FrameProgress>,
    output: usize,
}

// SAFETY: the writer only writes rows not yet published, and readers only
// read published rows (what the test checks the nodes do); the published
// counts are atomics with release/acquire ordering.
unsafe impl Sync for GrowingPlane {}

impl GrowingPlane {
    fn new(len: usize, progress: &Arc<FrameProgress>, output: usize) -> Arc<Self> {
        Arc::new(Self {
            // Garbage a detection could not come from: alternating extremes.
            bytes: (0..len)
                .map(|i| UnsafeCell::new(if i % 3 == 0 { 0 } else { 255 }))
                .collect(),
            progress: Arc::clone(progress),
            output,
        })
    }

    /// Copies `rows` into bytes `at..` (not yet published).
    fn write(&self, at: usize, rows: &[u8]) {
        for (offset, &value) in rows.iter().enumerate() {
            // SAFETY: see the `Sync` impl; these bytes are not published.
            unsafe { *self.bytes[at + offset].get() = value };
        }
    }
}

/// The backing of one lease of the frame: its plane, its output's progress
/// and how the CPU reads it.
struct SlicedBacking(Arc<GrowingPlane>, CpuAccess);

impl ExternalBacking for SlicedBacking {
    fn plane_data(&self, index: usize) -> Option<&[u8]> {
        (index == 0).then(|| {
            // SAFETY: see `GrowingPlane`'s `Sync` impl.
            unsafe { core::slice::from_raw_parts(self.0.bytes.as_ptr().cast(), self.0.bytes.len()) }
        })
    }

    fn progress(&self) -> Option<FrameProgressRef<'_>> {
        Some(self.0.progress.output(self.0.output))
    }

    fn cpu_access(&self) -> CpuAccess {
        self.1
    }
}

/// A lease of `like` (its meta and layout) over `plane`, read with `access`.
fn lease(like: &FrameLease, plane: &Arc<GrowingPlane>, access: CpuAccess) -> FrameLease {
    FrameLease::from_external(
        like.meta().clone(),
        like.layouts(),
        styx_core::buffer::shared_backing(SlicedBacking(Arc::clone(plane), access)),
    )
}

/// The first plane's bytes of `frame`.
fn bytes(frame: &FrameLease) -> Vec<u8> {
    frame.planes()[0].data().to_vec()
}

/// `complete` (carrying its half level) as a sliced frame that starts as
/// garbage, with the writer that fills it. The frame's first slice is
/// written and published before it is returned. The writer publishes the
/// rest a slice at a time, `pause` apart, then completes the frame, or with
/// `fail` fails it halfway. The CPU reads both planes with `access`.
fn sliced(
    complete: &FrameLease,
    pause: Duration,
    fail: bool,
    access: CpuAccess,
) -> (Arc<FrameLease>, thread::JoinHandle<()>) {
    let level = complete.pyramid_level(1).expect("half level");
    let (frame_bytes, level_bytes) = (bytes(complete), bytes(level));
    let stride = complete.layouts()[0].stride;
    let level_stride = level.layouts()[0].stride;
    let heights = (
        complete.meta().format.resolution.height.get() as usize,
        level.meta().format.resolution.height.get() as usize,
    );
    let progress = Arc::new(FrameProgress::new([0, 0]));
    let frame_plane = GrowingPlane::new(frame_bytes.len(), &progress, 0);
    let level_plane = GrowingPlane::new(level_bytes.len(), &progress, 1);
    let sliced = lease(complete, &frame_plane, access)
        .with_companion(
            CompanionKind::Pyramid { level: 1 },
            lease(level, &level_plane, access),
        )
        .expect("level companion");
    // Writes and publishes the rows up to `rows` (and half as many level
    // rows), from `from`.
    let publish = move |from: usize, rows: usize| {
        let rows = rows.min(heights.0);
        // The level's last rows come with the frame's.
        let level_rows = if rows == heights.0 {
            heights.1
        } else {
            (rows / 2).min(heights.1)
        };
        let level_from = (from / 2).min(heights.1);
        frame_plane.write(from * stride, &frame_bytes[from * stride..rows * stride]);
        level_plane.write(
            level_from * level_stride,
            &level_bytes[level_from * level_stride..level_rows * level_stride],
        );
        progress.publish([rows as u32, level_rows as u32]);
        (rows, progress.clone())
    };
    publish(0, SLICE_ROWS);
    let writer = thread::spawn(move || {
        let mut rows = SLICE_ROWS;
        while rows < heights.0 {
            thread::sleep(pause);
            if fail && rows >= heights.0 / 2 {
                publish(rows, rows).1.fail();
                return;
            }
            let (next, progress) = publish(rows, rows + SLICE_ROWS);
            if next == heights.0 {
                progress.complete([heights.0 as u32, heights.1 as u32]);
                return;
            }
            rows = next;
        }
    });
    (Arc::new(sliced), writer)
}

/// The test scene, shifted `index` pixels right and down (edges repeated),
/// with its half level.
fn scene(index: usize) -> FrameLease {
    let wall = testing_pgm("apriltag16h5_wall/wall.pgm", 1);
    let width = wall.meta().format.resolution.width.get() as usize;
    let height = wall.meta().format.resolution.height.get() as usize;
    let stride = wall.layouts()[0].stride;
    let source = bytes(&wall);
    let mut frame =
        eidos_frame::allocate(eidos_core::FourCc::R8, width as u32, height as u32).expect("frame");
    frame.meta_mut().timestamp = index as u64 + 1;
    {
        let mut planes = frame.planes_mut();
        let out_stride = planes[0].stride();
        let data = planes[0].data();
        for y in 0..height {
            for x in 0..width {
                let (sx, sy) = (x.saturating_sub(index), y.saturating_sub(index));
                data[y * out_stride + x] = source[sy * stride + sx];
            }
        }
    }
    with_half_level(frame)
}

/// The tracked 16h5 template as one node, or as the group, with the
/// example tracking settings.
fn graph(single_node: bool) -> HostGraph<HandlerRegistry> {
    let registry = registry();
    let template = TrackedDetectorTemplate {
        tracking: TrackingOverrides {
            loss_full_search_after: Some(0),
            margin_growth_misses: Some(6),
            ..TrackingOverrides::default()
        },
        single_node,
        ..TrackedDetectorTemplate::new(Dictionary::AprilTag16h5, 8)
    };
    compile(
        &registry,
        tracked_detector_graph(&registry, &template).expect("tracked graph"),
    )
}

#[test]
fn the_single_node_on_sliced_frames_reports_what_it_reports_for_complete_ones() {
    let mut whole = graph(false);
    let mut sliced_graph = graph(true);
    let mut found = 0;
    for index in 0..12 {
        let complete = Arc::new(scene(index));
        let expected = run_graph(&mut whole, &complete);
        let (frame, writer) = sliced(
            &complete,
            Duration::from_micros(300),
            false,
            CpuAccess::Cached,
        );
        let actual = run_graph(&mut sliced_graph, &frame);
        writer.join().expect("writer");
        assert_eq!(actual, expected, "frame {index}");
        found += actual.detections.items.len();
    }
    // Tags 1, 3 and 5 on every frame.
    assert_eq!(found, 3 * 12);
}

#[test]
fn a_sliced_frame_that_fails_is_an_error_and_the_next_frames_go_on() {
    let mut whole = graph(true);
    let mut sliced_graph = graph(true);
    for index in 0..6 {
        let complete = Arc::new(scene(index));
        if index == 3 {
            // The failed frame: an error, and the tracks as they were.
            let (frame, writer) = sliced(
                &complete,
                Duration::from_micros(200),
                true,
                CpuAccess::Cached,
            );
            sliced_graph.push_payload(ports::FRAME, shared_frame_payload(frame));
            assert!(sliced_graph.tick().is_err(), "frame {index} failed");
            writer.join().expect("writer");
            drain(&mut sliced_graph);
            continue;
        }
        let expected = run_graph(&mut whole, &complete);
        let (frame, writer) = sliced(
            &complete,
            Duration::from_micros(200),
            false,
            CpuAccess::Cached,
        );
        let actual = run_graph(&mut sliced_graph, &frame);
        writer.join().expect("writer");
        assert_eq!(actual, expected, "frame {index}");
    }
}

/// Drops what a failed tick left on the outputs.
fn drain(graph: &mut HostGraph<HandlerRegistry>) {
    for port in [ports::DETECTIONS, ports::REJECTED, ports::REFINED_CORNERS] {
        let _ = graph.take_payload(port);
    }
}

#[test]
fn the_group_reads_a_sliced_frame_once_it_is_complete() {
    let mut whole = graph(false);
    let mut sliced_graph = graph(false);
    for index in 0..4 {
        let complete = Arc::new(scene(index));
        let expected: Output = run_graph(&mut whole, &complete);
        let (frame, writer) = sliced(
            &complete,
            Duration::from_micros(500),
            false,
            CpuAccess::Cached,
        );
        let actual = run_graph(&mut sliced_graph, &frame);
        writer.join().expect("writer");
        assert_eq!(actual, expected, "frame {index}");
    }
}

/// Uncached frames (an ISP's buffers mapped write-combined): the single node
/// copies the level's rows into host memory as they become final and reads
/// the copy, and reports what it reports for complete host frames; the
/// group, and the single node on complete uncached frames, read them once
/// complete and report the same.
#[test]
fn uncached_frames_report_what_host_frames_report() {
    let mut whole = graph(false);
    let mut sliced_graph = graph(true);
    let mut complete_graph = graph(true);
    let mut group = graph(false);
    let mut found = 0;
    for index in 0..8 {
        let complete = Arc::new(scene(index));
        let expected = run_graph(&mut whole, &complete);
        let (frame, writer) = sliced(
            &complete,
            Duration::from_micros(300),
            false,
            CpuAccess::Uncached,
        );
        let actual = run_graph(&mut sliced_graph, &frame);
        writer.join().expect("writer");
        assert_eq!(actual, expected, "sliced frame {index}");
        let uncached = Arc::new(common::uncached(&complete));
        assert_eq!(
            run_graph(&mut complete_graph, &uncached),
            expected,
            "complete frame {index}"
        );
        assert_eq!(
            run_graph(&mut group, &uncached),
            expected,
            "group, frame {index}"
        );
        found += actual.detections.items.len();
    }
    assert_eq!(found, 3 * 8);
}
