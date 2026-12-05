//! `calibration.camera`: the no-config graph, its per-frame outputs, the
//! commands as counters, manual capture, the solve off the frame path, the
//! preview drawn from the detected frame, finite values only, the calibration
//! graph (`LatestOnly`, no converter node) and the target's wire form.

mod common;

use eidos_daedalus::ids;
use std::sync::Arc;
use std::time::{Duration, Instant};

use common::TestGraph;
use daedalus::host::HostValue;
use daedalus::layers::graph::{EdgePolicyDoc, NodeKindDoc};
use daedalus::layers::value::{Owner, Value};
use daedalus_cpu::Ctx;
use daedalus_runner::UNSTAMPED;
use daedalus_types::Typed;
use eidos_aruco::ArucoDictionaryKind;
use eidos_core::{
    ColorRange, ColorSpace, FourCc, FrameLease, MediaFormat, Resolution, frame_from_visible_bytes,
};
use eidos_daedalus::calibration::{
    CalibrationCameraState, CalibrationConfig, CalibrationFrameView, CalibrationReport,
    CalibrationTarget, CalibrationViewIds, CaptureMode, TargetKind, calibration_camera, report_of,
};
use eidos_daedalus::frames::{StyxFrame, lease_of};
use eidos_daedalus::mapping::LensSetting;
use eidos_daedalus::templates::{CalibrationTemplate, calibration_graph, ports};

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

/// A frame with three AprilTags in a row, shifted by `index`.
fn tags_frame(index: usize) -> Arc<FrameLease> {
    Arc::new(common::marker_scene(
        ArucoDictionaryKind::AprilTag36h11,
        &[1, 2, 3],
        WIDTH,
        HEIGHT,
        index * 3,
        index as u64 * 33_000_000 + 7,
    ))
}

fn tags() -> CalibrationTarget {
    CalibrationTarget {
        kind: TargetKind::Tags,
        tag_size_m: 0.1651,
        ..CalibrationTarget::default()
    }
}

/// The commands of one tick: counters (a new value is a command).
#[derive(Clone, Copy, Default)]
struct Commands {
    solve: Option<u64>,
    capture: Option<u64>,
    reset: Option<u64>,
}

/// The node's outputs of one tick.
struct Tick {
    view: Arc<CalibrationFrameView>,
    views: u32,
    solving: bool,
    calibration: Option<eidos_daedalus::types::CameraCalibration>,
    report: Option<Arc<CalibrationReport>>,
    preview: Option<StyxFrame>,
    frame_json: String,
    result_json: Option<String>,
}

fn tick_with(
    frame: Arc<FrameLease>,
    target: Option<CalibrationTarget>,
    commands: Commands,
    drop_views: Option<CalibrationViewIds>,
    config: CalibrationConfig,
    state: &mut CalibrationCameraState,
) -> Tick {
    let ctx = Ctx::new();
    let pyramid = eidos_daedalus::pyramid::FramePyramid::from_frame(common::styx_frame(&frame));
    let (
        view,
        _coverage,
        views,
        tilt,
        solving,
        calibration,
        report,
        preview,
        frame_json,
        result_json,
    ) = calibration_camera(
        &ctx,
        &pyramid,
        target,
        None,
        commands.solve,
        commands.capture,
        drop_views,
        commands.reset,
        config,
        state,
    )
    .expect("tick");
    assert!(tilt.is_finite());
    Tick {
        view,
        views,
        solving,
        calibration,
        report,
        preview,
        frame_json,
        result_json,
    }
}

fn tick(
    frame: Arc<FrameLease>,
    commands: Commands,
    drop_views: Option<CalibrationViewIds>,
    state: &mut CalibrationCameraState,
) -> Tick {
    tick_with(
        frame,
        Some(tags()),
        commands,
        drop_views,
        CalibrationConfig::default(),
        state,
    )
}

/// Ticks blank frames until a solve's result comes out, at most 30 s;
/// returns it and how many ticks ran meanwhile, each giving its frame view.
fn wait_for_result(state: &mut CalibrationCameraState, solve: u64) -> (Tick, u32) {
    let start = Instant::now();
    let mut ticks = 0;
    loop {
        let out = tick(
            blank(100 + u64::from(ticks)),
            Commands {
                solve: Some(solve),
                ..Commands::default()
            },
            None,
            state,
        );
        if out.report.is_some() {
            return (out, ticks);
        }
        assert!(out.solving, "no result and no solve running");
        assert!(
            !out.frame_json.is_empty(),
            "every tick gives its frame state"
        );
        ticks += 1;
        assert!(
            start.elapsed() < Duration::from_secs(30),
            "the solve did not end"
        );
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// Every float in a host value is finite.
fn assert_finite(value: &HostValue, path: &str) {
    match value {
        HostValue::Float(v) => assert!(v.is_finite(), "{path} is {v}"),
        HostValue::List(items) => {
            for (i, item) in items.iter().enumerate() {
                assert_finite(item, &format!("{path}[{i}]"));
            }
        }
        HostValue::Struct(fields) => {
            for (name, item) in fields {
                assert_finite(item, &format!("{path}.{name}"));
            }
        }
        _ => {}
    }
}

/// JSON text that parses and holds no NaN or infinity token.
fn assert_clean_json(text: &str) -> serde_json::Value {
    for token in ["NaN", "nan", "Infinity", "inf"] {
        assert!(!text.contains(token), "{token} in {text}");
    }
    serde_json::from_str(text).unwrap_or_else(|e| panic!("bad JSON {e}: {text}"))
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
        "solving",
        "calibration",
        "report",
        "frame_json",
        "result_json",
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
        for output in [
            "coverage",
            "views",
            "tilt_spread_deg",
            "solving",
            "frame_json",
        ] {
            host.host()
                .take_value(output)
                .unwrap_or_else(|e| panic!("take {output}: {e}"))
                .unwrap_or_else(|| panic!("{output} every tick"));
        }
        // Optional outputs have no payload until a solve gives one.
        for output in ["calibration", "report", "result_json"] {
            assert!(host.host().take_value(output).expect("take").is_none());
        }
    }
}

/// The ready calibration graph: one node (the planner places the pyramid
/// conversion, no converter node is wired), every edge `LatestOnly`, and it
/// runs on the camera's frames with its JSON state out every tick.
#[test]
fn the_calibration_graph_takes_the_newest_frame_and_runs() {
    let template = CalibrationTemplate::new(tags());
    let graph = calibration_graph(&template).expect("graph");
    let nodes: Vec<&str> = graph
        .nodes
        .iter()
        .filter(|n| n.kind != NodeKindDoc::HostBridge)
        .map(|n| n.id.as_str())
        .collect();
    assert_eq!(nodes, [ids::CALIBRATION_CAMERA]);
    assert!(!graph.edges.is_empty());
    for edge in &graph.edges {
        assert_eq!(edge.policy, EdgePolicyDoc::LatestOnly, "{edge:?}");
    }

    let registry = common::registry();
    let mut host = common::compile(&registry, graph);
    for index in 0..3 {
        common::feed_frame(host.host(), ports::FRAME, &tags_frame(index));
        let report = host.step().expect("tick");
        assert_eq!(report.faults, 0, "tick {index} faulted: {report:?}");
        let state = host
            .host()
            .take::<String>(ports::FRAME_JSON)
            .expect("take frame_json")
            .expect("frame_json every tick");
        let state = assert_clean_json(&state);
        assert_eq!(state["capture_mode"], "manual");
        assert_eq!(state["detected"], true, "{state}");
        assert!(
            host.host()
                .take_value(ports::PREVIEW)
                .expect("take")
                .is_some()
        );
    }
}

/// A target and blank frames: nothing is detected, nothing is kept, and a
/// solve with too few views gives no calibration and says why.
#[test]
fn blank_frames_are_not_detected_and_a_solve_without_views_errors() {
    let mut state = CalibrationCameraState::default();
    let out = tick(blank(0), Commands::default(), None, &mut state);
    assert!(!out.view.detected);
    assert_eq!(out.view.reason.as_deref(), Some("not_detected"));
    assert_eq!(out.views, 0);
    assert!(out.calibration.is_none() && out.report.is_none() && !out.solving);

    let first = tick(
        blank(1),
        Commands {
            solve: Some(1),
            ..Commands::default()
        },
        None,
        &mut state,
    );
    assert!(first.report.is_none(), "a solve never ends in its own tick");
    let (out, _) = wait_for_result(&mut state, 1);
    assert!(out.calibration.is_none());
    let report = out.report.expect("a solve gives a report");
    assert!(!report.pass);
    assert!(report.error.as_deref().unwrap_or("").contains("12"));
}

/// The solve runs off the frame path: the tick that asks for it returns at
/// once with `solving` and no result, the frames after it are still judged,
/// and the result comes out on a later tick.
#[test]
fn a_solve_runs_off_the_frame_path() {
    let mut state = CalibrationCameraState::default();
    for index in 0..4 {
        tick(tags_frame(index), Commands::default(), None, &mut state);
    }
    let asked = tick(
        tags_frame(4),
        Commands {
            solve: Some(1),
            ..Commands::default()
        },
        None,
        &mut state,
    );
    assert!(asked.solving, "the solve runs after the tick that asked");
    assert!(asked.report.is_none() && asked.result_json.is_none());
    assert!(asked.view.detected, "the asking frame is still judged");
    let while_solving = tick(
        tags_frame(5),
        Commands {
            solve: Some(1),
            ..Commands::default()
        },
        None,
        &mut state,
    );
    assert!(
        while_solving.view.detected,
        "frames are judged while it runs"
    );
    let (done, _) = if while_solving.report.is_some() {
        (while_solving, 0)
    } else {
        wait_for_result(&mut state, 1)
    };
    assert!(!done.solving);
    let result = assert_clean_json(done.result_json.as_deref().expect("result_json"));
    assert!(result["report"].is_object());
}

/// Commands are counters: a new value acts once, a held value does nothing
/// more, and a value set before the first tick acts on it.
#[test]
fn commands_act_once_per_new_value() {
    let manual = CalibrationConfig {
        capture_mode: CaptureMode::Manual,
        ..CalibrationConfig::default()
    };
    let mut state = CalibrationCameraState::default();
    let capture = |state: &mut CalibrationCameraState, index: usize, count: u64| {
        tick_with(
            tags_frame(index),
            Some(tags()),
            Commands {
                capture: Some(count),
                ..Commands::default()
            },
            None,
            manual,
            state,
        )
    };
    let first = capture(&mut state, 0, 1);
    assert!(
        first.view.accepted,
        "a value set before the first tick acts"
    );
    let kept = first.views;
    assert!(kept > 0);
    let held = capture(&mut state, 3, 1);
    assert!(!held.view.accepted, "a held value is not a new capture");
    assert_eq!(held.views, kept);
    let again = capture(&mut state, 6, 2);
    assert!(again.view.accepted, "a new value captures again");
    assert!(again.views > kept);

    let reset = tick_with(
        tags_frame(9),
        Some(tags()),
        Commands {
            capture: Some(2),
            reset: Some(1),
            ..Commands::default()
        },
        None,
        manual,
        &mut state,
    );
    assert_eq!(reset.views, 0, "a reset drops the views");
    let held_reset = capture(&mut state, 12, 3);
    assert!(held_reset.views > 0, "the held reset does not act again");
}

/// Manual capture: every frame says whether its views would be kept, and they
/// are kept only on a capture.
#[test]
fn manual_capture_keeps_views_only_on_capture() {
    let manual = CalibrationConfig {
        capture_mode: CaptureMode::Manual,
        ..CalibrationConfig::default()
    };
    let mut state = CalibrationCameraState::default();
    let looked = tick_with(
        tags_frame(0),
        Some(tags()),
        Commands::default(),
        None,
        manual,
        &mut state,
    );
    assert!(looked.view.detected && looked.view.acceptable && !looked.view.accepted);
    assert_eq!(looked.views, 0);
    assert!(looked.view.reason.is_none(), "{:?}", looked.view);
    let state_json = assert_clean_json(&looked.frame_json);
    assert_eq!(state_json["acceptable"], true);
    assert_eq!(state_json["boards"][0]["acceptable"], true);
}

/// The preview is the detected frame itself, annotated: same timestamp as the
/// frame the corners came from, and the corners drawn where `frame_json`
/// says they are.
#[test]
fn the_preview_is_drawn_on_the_detected_frame() {
    let config = CalibrationConfig {
        preview: true,
        ..CalibrationConfig::default()
    };
    let mut state = CalibrationCameraState::default();
    let frame = tags_frame(2);
    let out = tick_with(
        frame.clone(),
        Some(tags()),
        Commands::default(),
        None,
        config,
        &mut state,
    );
    let preview = lease_of(out.preview.as_ref().expect("preview")).expect("preview lease");
    assert_eq!(preview.entry().timestamp_ns, frame.entry().timestamp_ns);
    let state_json = assert_clean_json(&out.frame_json);
    assert_eq!(
        state_json["timestamp_ns"].as_u64(),
        Some(frame.entry().timestamp_ns)
    );
    let corner = &state_json["boards"][0]["corners"][0];
    let (x, y) = (
        corner[0].as_f64().expect("x").round() as usize,
        corner[1].as_f64().expect("y").round() as usize,
    );
    let bytes = common::visible_bytes(&preview);
    assert_eq!(bytes[y * WIDTH as usize + x], 255, "a cross on the corner");
    assert_ne!(
        common::visible_bytes(&frame),
        bytes,
        "the overlay is on a copy"
    );
}

/// No value is NaN: a fit with non-finite values gives a failing report whose
/// floats are all finite, and every JSON output is clean.
#[test]
fn no_value_is_nan() {
    let mut solution = eidos_calibration::Solution {
        pass: true,
        reasons: Vec::new(),
        calibration: eidos_calibration::CameraCalibration {
            intrinsics: eidos_calibration::CameraIntrinsics {
                fx: f64::NAN,
                fy: 500.0,
                cx: 320.0,
                cy: 200.0,
                skew: 0.0,
            },
            distortion: eidos_calibration::DistortionCoefficients::default(),
            undistort_iters: 5,
            lens_model: eidos_calibration::LensModel::Pinhole,
        },
        rms_px: f64::NAN,
        covariance: Vec::new(),
        iterations: 3,
        converged: false,
        lens_chosen: false,
        held_out_px: Some(f64::INFINITY),
        focal_sigma: Some(f64::NAN),
        principal_sigma_px: Some([f64::NAN, 1.0]),
        focal_asymmetry: f64::NAN,
        views: 1,
        per_view: vec![eidos_calibration::ViewError {
            view_id: 0,
            tag: 0,
            rms_px: f64::NAN,
        }],
        coverage: eidos_calibration::Coverage {
            counts: [[0; eidos_calibration::COVERAGE_GRID]; eidos_calibration::COVERAGE_GRID],
            cells: 0,
        },
        tilt: eidos_calibration::TiltSpread {
            max_deg: f64::NAN,
            spread_deg: 0.0,
        },
    };
    let report = report_of(&solution, WIDTH, HEIGHT);
    assert!(!report.pass);
    assert!(
        report.reasons.iter().any(|r| r.contains("non-finite")),
        "{report:?}"
    );
    assert!(report.fov_horizontal_deg.is_none());
    assert_finite(&report.to_host_value(), "report");
    assert_clean_json(&serde_json::to_string(&report).expect("json"));

    // A finite fit gives its field of view and mean error.
    solution.calibration.intrinsics.fx = 500.0;
    solution.rms_px = 0.3;
    solution.focal_asymmetry = 0.0;
    solution.per_view[0].rms_px = 0.25;
    solution.tilt.max_deg = 10.0;
    let report = report_of(&solution, WIDTH, HEIGHT);
    assert!(report.reasons.is_empty(), "{report:?}");
    assert_eq!(report.mean_px, 0.25);
    let fov = report.fov_horizontal_deg.expect("fov");
    assert!(fov > 60.0 && fov < 70.0, "{fov}");
    assert_finite(&report.to_host_value(), "report");

    // The node's own outputs on a failed solve.
    let mut state = CalibrationCameraState::default();
    tick(
        blank(0),
        Commands {
            solve: Some(1),
            ..Commands::default()
        },
        None,
        &mut state,
    );
    let (out, _) = wait_for_result(&mut state, 1);
    assert_finite(&out.report.expect("report").to_host_value(), "report");
    assert_clean_json(&out.frame_json);
    assert_clean_json(out.result_json.as_deref().expect("result_json"));
}

/// `drop_views` and `reset` take the kept views out.
#[test]
fn drop_views_and_reset_take_the_kept_views_out() {
    let mut state = CalibrationCameraState::default();
    let kept = tick(tags_frame(0), Commands::default(), None, &mut state);
    assert!(kept.views > 0);
    let id = kept.view.view_id.expect("a kept view");
    let dropped = tick(
        tags_frame(0),
        Commands::default(),
        Some(CalibrationViewIds { views: vec![id] }),
        &mut state,
    );
    assert!(dropped.views <= kept.views);
    let reset = tick(
        blank(1),
        Commands {
            reset: Some(1),
            ..Commands::default()
        },
        None,
        &mut state,
    );
    assert_eq!(reset.views, 0);
}

/// The config's defaults are the documented ones.
#[test]
fn the_config_defaults_are_the_documented_ones() {
    let config = CalibrationConfig::default();
    assert_eq!(config.lens_model, LensSetting::Auto);
    assert_eq!(config.capture_mode, CaptureMode::Auto);
    assert!(!config.preview);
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
                ArucoDictionaryKind::AprilTag36h11,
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
                let out = tick(frame, Commands::default(), None, &mut state);
                (*out.view).clone()
            })
            .collect::<Vec<_>>()
    };
    let host = views(false);
    assert!(host.iter().all(|view| view.detected), "{host:?}");
    assert_eq!(views(true), host);
}
