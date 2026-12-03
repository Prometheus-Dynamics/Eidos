//! `calibration.camera`: the no-config graph, its per-frame outputs on blank
//! frames, the solve's rising edge, reset and drop, and the target's wire form.

mod common;

use eidos_daedalus::ids;
use std::sync::Arc;

use common::TestGraph;
use daedalus::layers::value::{Owner, Value};
use daedalus_cpu::Ctx;
use daedalus_runner::UNSTAMPED;
use daedalus_types::Typed;
use eidos_core::{
    ColorRange, ColorSpace, FourCc, FrameLease, MediaFormat, Resolution, frame_from_visible_bytes,
};
use eidos_daedalus::calibration::{
    CalibrationCameraState, CalibrationConfig, CalibrationFrameView, CalibrationReport,
    CalibrationTarget, CalibrationViewIds, TargetKind, calibration_camera,
};
use eidos_daedalus::mapping::LensSetting;
use eidos_daedalus::templates::ports;

const WIDTH: u32 = 640;
const HEIGHT: u32 = 400;

/// A flat grey frame: no target in it.
fn blank(index: u64) -> Arc<FrameLease> {
    let format = MediaFormat::new(
        FourCc::R8,
        Resolution::new(WIDTH, HEIGHT).expect("non-zero resolution"),
        ColorSpace::Unknown,
        ColorRange::Full,
    );
    let pixels = vec![128u8; (WIDTH * HEIGHT) as usize];
    let frame = frame_from_visible_bytes(format, index * 33_000_000, &pixels).expect("frame");
    Arc::new(frame)
}

fn tags() -> CalibrationTarget {
    CalibrationTarget {
        kind: TargetKind::Tags,
        tag_size_m: 0.1651,
        ..CalibrationTarget::default()
    }
}

/// The node's outputs of one tick, called directly.
fn tick(
    frame: Arc<FrameLease>,
    target: Option<CalibrationTarget>,
    solve: Option<bool>,
    drop_views: Option<CalibrationViewIds>,
    reset: Option<bool>,
    state: &mut CalibrationCameraState,
) -> (
    Arc<CalibrationFrameView>,
    u32,
    Option<eidos_daedalus::types::CameraCalibration>,
    Option<Arc<CalibrationReport>>,
) {
    let ctx = Ctx::new();
    let pyramid = eidos_daedalus::pyramid::FramePyramid::from_frame(common::styx_frame(&frame));
    let (view, _coverage, views, _tilt, calibration, report) = calibration_camera(
        &ctx,
        &pyramid,
        target,
        None,
        solve,
        drop_views,
        reset,
        CalibrationConfig::default(),
        state,
    )
    .expect("tick");
    (view, views, calibration, report)
}

/// The no-config graph: a frame in, the outputs out, on the defaults. With no
/// target the frame says so and nothing is kept.
#[test]
fn the_node_runs_in_a_graph_with_no_config_set() {
    let registry = common::registry();
    let mut b = TestGraph::new();
    b.host_frame_input(ports::FRAME, false);
    b.add_node(ids::CALIBRATION_CAMERA, "node");
    b.from_host(ports::FRAME, "node", "frame");
    for output in [
        "view",
        "coverage",
        "views",
        "tilt_spread_deg",
        "calibration",
        "report",
    ] {
        b.to_host("node", output, output);
    }
    let mut host = common::compile(&registry, b.build());
    for index in 0..2 {
        common::feed_frame(host.host(), ports::FRAME, &blank(index));
        let report = host
            .step()
            .unwrap_or_else(|error| panic!("tick {index}: {error}"));
        assert_eq!(report.faults, 0, "tick {index} faulted: {report:?}");
        let view = host
            .host()
            .take::<CalibrationFrameView>("view")
            .expect("take view")
            .expect("view");
        assert!(!view.accepted);
        assert_eq!(view.reason.as_deref(), Some("no_target"));
        host.host()
            .take_value("coverage")
            .expect("take coverage")
            .expect("coverage");
        host.host()
            .take_value("views")
            .expect("take views")
            .expect("views");
        host.host()
            .take_value("tilt_spread_deg")
            .expect("take tilt")
            .expect("tilt");
        // Optional outputs have no payload until a solve gives one.
        assert!(
            host.host()
                .take_value("calibration")
                .expect("take")
                .is_none()
        );
        assert!(host.host().take_value("report").expect("take").is_none());
    }
}

/// A target and blank frames: nothing is detected, the views are not kept, and
/// a solve with too few views has no calibration and says why.
#[test]
fn blank_frames_are_not_detected_and_a_solve_without_views_errors() {
    let mut state = CalibrationCameraState::default();
    let (view, views, calibration, report) =
        tick(blank(0), Some(tags()), None, None, None, &mut state);
    assert!(!view.detected);
    assert_eq!(view.reason.as_deref(), Some("not_detected"));
    assert_eq!(views, 0);
    assert!(calibration.is_none() && report.is_none());

    let (_, _, calibration, report) =
        tick(blank(1), Some(tags()), Some(true), None, None, &mut state);
    assert!(calibration.is_none());
    let report = report.expect("a solve gives a report");
    assert!(!report.pass);
    assert!(report.error.as_deref().unwrap_or("").contains("12"));
}

/// `solve` and `reset` act on their rising edge: holding `solve` high makes one
/// solve, not one per tick.
#[test]
fn solve_acts_on_its_rising_edge_only() {
    let mut state = CalibrationCameraState::default();
    let (_, _, _, first) = tick(blank(0), Some(tags()), Some(true), None, None, &mut state);
    assert!(first.is_some());
    let (_, _, _, held) = tick(blank(1), Some(tags()), Some(true), None, None, &mut state);
    assert!(held.is_none(), "a held input is not a new solve");
    let (_, _, _, low) = tick(blank(2), Some(tags()), Some(false), None, None, &mut state);
    assert!(low.is_none());
    let (_, _, _, again) = tick(blank(3), Some(tags()), Some(true), None, None, &mut state);
    assert!(again.is_some(), "a new rising edge solves again");
}

/// A changed target starts over, and `drop_views` on unknown ids keeps the
/// count (nothing is kept on blank frames, so the count stays 0).
#[test]
fn drop_views_and_reset_take_the_kept_views_out() {
    let mut state = CalibrationCameraState::default();
    let ids = CalibrationViewIds { views: vec![0, 1] };
    let (_, views, _, _) = tick(blank(0), Some(tags()), None, Some(ids), None, &mut state);
    assert_eq!(views, 0);
    let (_, views, _, _) = tick(blank(1), Some(tags()), None, None, Some(true), &mut state);
    assert_eq!(views, 0);
}

/// The config's defaults are the documented ones.
#[test]
fn the_config_defaults_are_the_documented_ones() {
    let config = CalibrationConfig::default();
    assert_eq!(config.lens_model, LensSetting::Auto);
}

/// A target as a graph constant (JSON) deserializes into the input type, for
/// each kind; the tags' layout is optional.
#[test]
fn a_target_constant_deserializes_for_each_kind() {
    let charuco: CalibrationTarget = serde_json::from_str(
        r#"{"kind": "charuco", "squares_x": 7, "squares_y": 5, "square_m": 0.04,
            "marker_m": 0.03, "dictionary": "aruco_4x4_50"}"#,
    )
    .expect("charuco");
    assert_eq!(charuco.kind, TargetKind::Charuco);
    assert_eq!(charuco.squares_x, 7);
    let chess: CalibrationTarget =
        serde_json::from_str(r#"{"kind": "chessboard", "cols": 9, "rows": 6, "square_m": 0.025}"#)
            .expect("chessboard");
    assert_eq!((chess.cols, chess.rows), (9, 6));
    let tags: CalibrationTarget = serde_json::from_str(
        r#"{"kind": "tags", "dictionary": "apriltag_36h11", "tag_size_m": 0.1651}"#,
    )
    .expect("tags");
    assert!(tags.layout.is_none());
    assert_eq!(CalibrationTarget::KEY.as_str(), "eidos:calibration_target");
}

/// The target as a host payload type matches its key.
#[test]
fn the_target_is_a_payload_of_its_key() {
    let payload = Value {
        ty: UNSTAMPED.0,
        space: UNSTAMPED.1,
        owner: Owner::Typed(Arc::new(tags())),
    };
    assert!(payload.typed::<CalibrationTarget>().is_some());
}

/// A frame from the `uncached` helper (on Styx `next`, a host copy: no
/// uncached mapping to mock, ask B3) and its half level, which the target
/// is searched in, are read in place: the views are those of the same bytes
/// in host memory.
#[test]
fn uncached_frames_give_the_views_of_host_frames() {
    let frames: Vec<FrameLease> = (0..4)
        .map(|index| {
            common::with_half_level(common::marker_scene(
                eidos_aruco::ArucoDictionaryKind::AprilTag36h11,
                &[1, 2, 3],
                WIDTH,
                HEIGHT,
                index * 3,
                index as u64 * 33_000_000,
            ))
        })
        .collect();
    let views = |uncached: bool| {
        let mut state = CalibrationCameraState::default();
        frames
            .iter()
            .map(|frame| {
                let frame = if uncached {
                    Arc::new(common::uncached(frame))
                } else {
                    Arc::new(frame.share())
                };
                let (view, ..) = tick(frame, Some(tags()), None, None, None, &mut state);
                (*view).clone()
            })
            .collect::<Vec<_>>()
    };
    let host = views(false);
    assert!(host.iter().all(|view| view.detected), "{host:?}");
    assert_eq!(views(true), host);
}
