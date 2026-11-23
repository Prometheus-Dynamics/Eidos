//! `TrackedTagDetector::begin_frame` / `rows_ready` / `finish` refuse to go
//! on with state they cannot trust: a `begin_frame` that fails leaves
//! nothing started, and a sliced frame the detector moved past (another
//! `begin_frame`, or an `apply_into`) is refused instead of finished from
//! stale state. A frame begun and finished after either gives what
//! `apply_into` gives.

use eidos_aruco::{
    ArucoDictionaryKind, ArucoMaskPrepConfig, CandidateQuadFinderConfig, CornerRefiner,
    MarkerValidationConfig, MarkerValidator, QuadDecodePolicy, QuadDetectionDecoder,
    SUBPIXEL_QUAD_EDGE_OFFSET, dictionary,
};
use eidos_core::{BufferPool, ColorSpace, FourCc, FrameLease, FrameMeta, MediaFormat, Resolution};
use eidos_detectors::aruco::{
    TrackedTagArgs, TrackedTagConfig, TrackedTagDetector, TrackedTagOutput, TrackedTagSlices,
    TrackedTagStages,
};

fn detector() -> TrackedTagDetector {
    let dict = dictionary(ArucoDictionaryKind::AprilTag16h5);
    TrackedTagDetector::new(
        TrackedTagStages {
            mask: ArucoMaskPrepConfig::default(),
            quads: CandidateQuadFinderConfig::default(),
            decoder: QuadDetectionDecoder::new_with_policy(
                dict,
                dict.max_correction_bits,
                QuadDecodePolicy::ADAPTIVE,
            ),
            validator: MarkerValidator::new(dict, MarkerValidationConfig::DEFAULT),
            refiner: CornerRefiner::default(),
            edge_offset: SUBPIXEL_QUAD_EDGE_OFFSET,
        },
        TrackedTagConfig::DEFAULT,
    )
}

/// A `width` x `height` GREY frame of a dark square on a lighter ground.
fn frame(width: usize, height: usize, pool: &BufferPool) -> FrameLease {
    let mut buffer = pool.lease();
    buffer.resize(width * height);
    for (i, value) in buffer.as_mut_slice().iter_mut().enumerate() {
        let (x, y) = (i % width, i / width);
        let inside =
            (width / 4..width * 3 / 4).contains(&x) && (height / 4..height * 3 / 4).contains(&y);
        ColorRange::Unknown,
        *value = if inside {
            30
        } else {
            180 + ((x * 7 + y * 13) % 11) as u8
        };
    }
    let format = MediaFormat::new(
        FourCc::GREY,
        Resolution::new(width as u32, height as u32).expect("size"),
        ColorSpace::Unknown,
    );
    FrameLease::single_plane(FrameMeta::new(format, 0), buffer, width * height, width)
}

#[test]
fn a_begin_frame_that_fails_leaves_nothing_started() {
    let pool = BufferPool::with_limits(8, 65536 * 2, 8);
    let mut sliced = detector();
    let mut slices = TrackedTagSlices::default();
    let mut out = TrackedTagOutput::default();
    // A level wider than the run images' 16-bit coordinates: the first
    // frame is a full search, whose level search cannot start on it.
    let (wide, wide_level) = (frame(65536, 2, &pool), frame(65536, 1, &pool));
    let args = TrackedTagArgs {
        frame: &wide,
        level: &wide_level,
    };
    assert!(sliced.begin_frame(args, &mut slices).is_err());
    assert!(sliced.rows_ready(args, 1, 1, &mut slices).is_err());
    assert!(sliced.finish(args, &mut slices, &mut out).is_err());

    // The next frame begins clean and matches the whole-frame call.
    let (full, level) = (frame(320, 200, &pool), frame(160, 100, &pool));
    let args = TrackedTagArgs {
        frame: &full,
        level: &level,
    };
    let mut whole = detector();
    let mut expected = TrackedTagOutput::default();
    let report = whole.apply_into(args, &mut expected).expect("whole");
    sliced.begin_frame(args, &mut slices).expect("begin");
    sliced.rows_ready(args, 100, 47, &mut slices).expect("rows");
    let sliced_report = sliced.finish(args, &mut slices, &mut out).expect("finish");
    assert_eq!(sliced_report, report);
    assert_eq!(out, expected);
}

#[test]
fn a_sliced_frame_the_detector_moved_past_is_refused() {
    let pool = BufferPool::with_limits(8, 320 * 200, 8);
    let (full, level) = (frame(320, 200, &pool), frame(160, 100, &pool));
    let args = TrackedTagArgs {
        frame: &full,
        level: &level,
    };
    let mut detector = detector();
    let (mut first, mut second) = (TrackedTagSlices::default(), TrackedTagSlices::default());
    let mut out = TrackedTagOutput::default();

    // A whole-frame call between begin_frame and finish.
    detector.begin_frame(args, &mut first).expect("begin");
    detector.apply_into(args, &mut out).expect("whole");
    assert!(detector.rows_ready(args, 100, 47, &mut first).is_err());
    assert!(detector.finish(args, &mut first, &mut out).is_err());

    // A second begin_frame: the first frame's slices are stale, the
    // second's go on.
    detector.begin_frame(args, &mut first).expect("begin first");
    detector
        .begin_frame(args, &mut second)
        .expect("begin second");
    assert!(detector.rows_ready(args, 100, 47, &mut first).is_err());
    detector
        .rows_ready(args, 100, 47, &mut second)
        .expect("rows");
    detector
        .finish(args, &mut second, &mut out)
        .expect("finish");
    assert!(detector.finish(args, &mut first, &mut out).is_err());
}
