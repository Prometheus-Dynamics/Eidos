//! Frames handed to a graph while their rows are still being written
//! (sliced frames, `FrameLease::progress`). The tracked group starts on
//! the first rows (it reads rows before the last one is written) and
//! reports exactly what it reports for the complete frames and what
//! `TrackedTagDetector` reports; a frame that fails is an error and leaves the tracks as they were; the
//! untracked group reads a sliced frame once it is complete.
//!
//! The sliced frames start as garbage and a writer thread fills them a
//! slice at a time, publishing each slice's rows once written, so a node
//! reading rows that are not final yet would see the garbage.
#![allow(unsafe_code)]
// Disabled on Styx `next`: `FrameLease::progress`, `ExternalBacking`,
// `FrameProgress`, `FrameProgressRef`, `CompanionKind`, and `CpuAccess` are
// not exposed on Styx `next` (frames are complete on acquisition).
#![cfg(any())]

mod common;

use std::cell::UnsafeCell;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use common::{compile, registry, run_graph, testing_pgm, with_half_level};
use daedalus::engine::HostGraph;
use daedalus::runtime::handler_registry::HandlerRegistry;
use eidos_core::FrameLease;
use eidos_daedalus::aruco::{Dictionary, TrackedGroupConfig};
use eidos_daedalus::templates::{
    DetectorTemplate, TrackedDetectorTemplate, TrackingOverrides, detector_graph, ports,
    tracked_detector_graph,
};
use eidos_detectors::aruco::{TrackedTagArgs, TrackedTagOutput};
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
    /// Times a reader took the plane's bytes.
    reads: AtomicUsize,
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
            reads: AtomicUsize::new(0),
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
            self.0.reads.fetch_add(1, Ordering::Relaxed);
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
    let (frame, writer) = sliced_gated(complete, pause, fail, access, None);
    (frame, thread::spawn(move || drop(writer.join())))
}

/// [`sliced`], holding the last slice back until a reader has read the
/// frame's or the level's bytes or `gate` has passed: the writer returns
/// how many reads came before the last row was written.
fn sliced_gated(
    complete: &FrameLease,
    pause: Duration,
    fail: bool,
    access: CpuAccess,
    gate: Option<Duration>,
) -> (Arc<FrameLease>, thread::JoinHandle<usize>) {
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
    let planes = (Arc::clone(&frame_plane), Arc::clone(&level_plane));
    let reads =
        move || planes.0.reads.load(Ordering::Relaxed) + planes.1.reads.load(Ordering::Relaxed);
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
                return reads();
            }
            let last = rows + SLICE_ROWS >= heights.0;
            let mut early = 0;
            if let (true, Some(gate)) = (last, gate) {
                let start = Instant::now();
                while reads() == 0 && start.elapsed() < gate {
                    thread::sleep(Duration::from_micros(200));
                }
            }
            if last {
                early = reads();
            }
            let (next, progress) = publish(rows, rows + SLICE_ROWS);
            if next == heights.0 {
                progress.complete([heights.0 as u32, heights.1 as u32]);
                return early;
            }
            rows = next;
        }
        0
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

/// The tracked 16h5 group with the example tracking settings.
fn graph() -> HostGraph<HandlerRegistry> {
    let registry = registry();
    let template = TrackedDetectorTemplate {
        tracking: TrackingOverrides {
            loss_full_search_after: Some(0),
            margin_growth_misses: Some(6),
            ..TrackingOverrides::default()
        },
        ..TrackedDetectorTemplate::new(Dictionary::AprilTag16h5, 8)
    };
    compile(
        &registry,
        tracked_detector_graph(&registry, &template).expect("tracked graph"),
    )
}

/// Drops what a failed tick left on the outputs.
fn drain(graph: &mut HostGraph<HandlerRegistry>) {
    for port in [ports::DETECTIONS, ports::REJECTED, ports::REFINED_CORNERS] {
        let _ = graph.take_payload(port);
    }
}

/// The tracked group on sliced frames reports exactly what it and
/// `TrackedTagDetector` report for the complete frames, sliced at every
/// phase of the full-search schedule (full searches, tracked frames, the
/// coarse and band passes).
#[test]
fn the_group_on_sliced_frames_reports_what_it_reports_for_complete_ones() {
    let mut whole = graph();
    let mut sliced_graph = graph();
    let mut detector = TrackedGroupConfig {
        dictionary: Dictionary::AprilTag16h5,
        full_search_every: 8,
        loss_full_search_after: 0,
        margin_growth_misses: 6,
        ..TrackedGroupConfig::default()
    }
    .detector();
    let mut out = TrackedTagOutput::default();
    let mut found = 0;
    for index in 0..20 {
        let complete = Arc::new(scene(index));
        let expected = run_graph(&mut whole, &complete);
        let level = complete.pyramid_level(1).expect("half level");
        detector
            .apply_into(
                TrackedTagArgs {
                    frame: &complete,
                    level,
                },
                &mut out,
            )
            .expect("direct");
        assert_eq!(
            expected.detections.items, out.validated.kept.items,
            "library detector, frame {index}"
        );
        assert_eq!(
            expected.refined.items, out.refined.items,
            "library detector corners, frame {index}"
        );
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
    assert_eq!(found, 3 * 20);
}

/// The tracked group starts on a sliced frame's first rows: it reads its
/// bytes before the last row is written (the writer holds the last slice
/// back until it does, up to a second). The untracked group waits for the
/// complete frame and reads nothing before.
#[test]
fn the_tracked_group_starts_before_the_last_row() {
    let mut sliced_graph = graph();
    for index in 0..10 {
        let complete = Arc::new(scene(index));
        let (frame, writer) = sliced_gated(
            &complete,
            Duration::from_micros(100),
            false,
            CpuAccess::Cached,
            Some(Duration::from_secs(1)),
        );
        run_graph(&mut sliced_graph, &frame);
        let early = writer.join().expect("writer");
        assert!(early > 0, "frame {index}: no read before the last row");
    }
    let registry = registry();
    let mut untracked = compile(
        &registry,
        detector_graph(
            &registry,
            &DetectorTemplate::aruco(Dictionary::AprilTag16h5),
        )
        .expect("detector graph"),
    );
    for index in 0..2 {
        let complete = Arc::new(scene(index));
        let (frame, writer) = sliced_gated(
            &complete,
            Duration::from_micros(100),
            false,
            CpuAccess::Cached,
            Some(Duration::from_millis(200)),
        );
        untracked.push_payload(ports::FRAME, shared_frame_payload(frame));
        untracked.tick().expect("tick");
        drain(&mut untracked);
        assert_eq!(
            writer.join().expect("writer"),
            0,
            "untracked, frame {index}"
        );
    }
}

/// A failed sliced frame is an error for the group too, and the next
/// frames report what the complete frames report.
#[test]
fn a_sliced_frame_that_fails_is_an_error_for_the_group_and_the_next_frames_go_on() {
    let mut whole = graph();
    let mut sliced_graph = graph();
    for index in 0..10 {
        let complete = Arc::new(scene(index));
        if index == 3 || index == 8 {
            let (frame, writer) = sliced(
                &complete,
                Duration::from_micros(200),
                true,
                CpuAccess::Cached,
            );
            sliced_graph.push_payload(ports::FRAME, shared_frame_payload(frame));
            let t = sliced_graph.tick().expect("tick");
            assert!(
                t.errors
                    .iter()
                    .any(|e| e.node_id == "eidos:detectors.track_plan"),
                "frame {index} failed: {:?}",
                t.errors
            );
            // The two nodes that read the frame's rows each drop theirs.
            assert_eq!(
                t.recovery.as_ref().map(|r| r.skipped_frames),
                Some(2),
                "frame {index}"
            );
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

/// Uncached frames (an ISP's buffers mapped write-combined): the group
/// copies the level's rows into host memory as they become final and reads
/// the copy, and reports what it reports for complete host frames; on
/// complete uncached frames it reports the same.
#[test]
fn uncached_frames_report_what_host_frames_report() {
    let mut whole = graph();
    let mut sliced_graph = graph();
    let mut sliced_group = graph();
    let mut complete_graph = graph();
    let mut group = graph();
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
        let (frame, writer) = sliced(
            &complete,
            Duration::from_micros(300),
            false,
            CpuAccess::Uncached,
        );
        assert_eq!(
            run_graph(&mut sliced_group, &frame),
            expected,
            "sliced group, frame {index}"
        );
        writer.join().expect("writer");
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
