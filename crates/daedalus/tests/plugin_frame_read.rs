//! Every frame-reading node reads the frame it is given, whoever made it: a
//! lease of this build with `()` metadata, a lease of this build whose pool
//! carries a host's own metadata (`FramePool<HostMeta>`, TODO B15), and a
//! frame of another build with no lease here (a plugin's host, read through
//! the `styx:frame` table). Each node group gives the same outputs, bit for
//! bit, on the three, and none faults (no 107, "frame not in this build").
//!
//! This binary uses only the nodes' public handlers and graphs, so it runs on
//! a tree without the frame read as well (the fail-before evidence).

mod common;
mod plugin_frame;

use std::sync::Arc;

use common::{TestGraph, compile, marker_scene, registry, visible_bytes};
use daedalus::layers::graph::Lit;
use daedalus::prelude::LoadedHost;
use daedalus_cpu::Ctx;
use eidos_aruco::{ArucoDetection2d, ArucoDictionaryKind, RefinedQuad, RejectedMarker};
use eidos_calibration::{RotationMatrix3, Se3Transform, Translation3};
use eidos_core::{
    ColorRange, ColorSpace, FourCc, FrameLease, FrameLeaseCompat as _, MediaFormat, Resolution,
    allocate_host_frame,
};
use eidos_daedalus::aruco::{
    ARUCO_TRACKED_DETECTOR_GROUP_ID, Dictionary, MaskPrepConfig, MaskPrepRunsState, MaskPrepState,
    mask_prep, mask_prep_runs,
};
use eidos_daedalus::calibration::{
    CalibrationCameraState, CalibrationConfig, CalibrationTarget, TargetKind, calibration_camera,
};
use eidos_daedalus::dense::{DenseConfig, DenseState, dense_map};
use eidos_daedalus::feature_tracks::{
    DetectPointsState, FeatureLkConfig, FeatureTracksState, features_detect_points_node,
    features_track_node,
};
use eidos_daedalus::frames::StyxFrame;
use eidos_daedalus::mapping::MapPose;
use eidos_daedalus::pyramid::FramePyramid;
use eidos_daedalus::templates::{DetectorTemplate, detector_graph, ports};
use eidos_daedalus::types::{CameraCalibration, Detections, RefinedCorners, RejectedMarkers};
use eidos_detectors::calibration_target::CharucoBoard;
use plugin_frame::{KINDS, kinds, mask_has_structure};

/// What one detector graph tick reported.
#[derive(Clone, Debug, Default, PartialEq)]
struct Reported {
    detections: Vec<ArucoDetection2d>,
    subpixel: Vec<RefinedQuad>,
    rejected: Vec<RejectedMarker>,
    refined: Vec<RefinedQuad>,
}

/// Feeds `frame` (any `styx:frame` value), steps once, and takes the
/// detector outputs; a fault fails the test with its code and reason.
fn detector_tick(host: &mut LoadedHost, frame: &StyxFrame, kind: &str) -> Reported {
    host.host()
        .feed_foreign(ports::FRAME, frame.handle())
        .expect("feed frame");
    let report = host.step().expect("tick");
    if report.faults != 0 {
        let reasons: Vec<String> = host
            .fault_reports()
            .map(|fault| {
                format!(
                    "{} {}: {}",
                    fault.code,
                    fault.at.unwrap_or("?"),
                    fault.reason()
                )
            })
            .collect();
        panic!("{kind}: the graph faulted: {}", reasons.join("; "));
    }
    let mut out = Reported::default();
    if let Some(detections) = host
        .host()
        .take::<Detections>(ports::DETECTIONS)
        .expect("take detections")
    {
        out.detections = detections.detections.items.clone();
        out.subpixel = detections.subpixel.items.clone();
    }
    if let Some(rejected) = host
        .host()
        .take::<RejectedMarkers>(ports::REJECTED)
        .expect("take rejected")
    {
        out.rejected = rejected.items.clone();
    }
    if let Some(refined) = host
        .host()
        .take::<RefinedCorners>(ports::REFINED_CORNERS)
        .expect("take refined")
    {
        out.refined = refined.corners.items.clone();
    }
    out
}

/// Frames of a few markers drifting across a 640x400 scene.
fn drifting(count: usize) -> Vec<FrameLease> {
    (0..count)
        .map(|index| {
            marker_scene(
                ArucoDictionaryKind::Aruco4x4_50,
                &[3, 10, 17],
                640,
                400,
                4 * index,
                1_000 + index as u64,
            )
        })
        .collect()
}

/// Runs `run` once per frame kind over `frames`; `check` asserts the report
/// of the `()` lease is not trivial (something was found), then the other
/// kinds' reports are asserted equal to it. Returns that report.
fn same_on_every_kind<R: PartialEq + std::fmt::Debug>(
    frames: &[FrameLease],
    mut run: impl FnMut(&str, &[StyxFrame]) -> R,
    check: impl Fn(&R),
) -> R {
    let mut reports = Vec::new();
    for (index, name) in KINDS.iter().enumerate() {
        let values: Vec<StyxFrame> = frames
            .iter()
            .map(|frame| kinds(frame)[index].1.clone())
            .collect();
        reports.push(run(name, &values));
        if index == 0 {
            check(&reports[0]);
        }
    }
    let first = reports.remove(0);
    for (name, report) in KINDS[1..].iter().zip(reports) {
        assert_eq!(report, first, "{name} reports what lease<()> reports");
    }
    first
}

#[test]
fn mask_prep_reads_every_kind_of_frame() {
    let frames = drifting(2);
    let config = MaskPrepConfig::default();
    same_on_every_kind(
        &frames,
        |name, values| {
            let mut state = MaskPrepState::default();
            let mut runs_state = MaskPrepRunsState::default();
            values
                .iter()
                .map(|frame| {
                    let pyramid = FramePyramid::from_frame(frame.clone());
                    let mask = mask_prep(&pyramid, None, config, &mut state)
                        .unwrap_or_else(|fault| panic!("{name}: mask_prep: {fault:?}"));
                    let (runs, preview) = mask_prep_runs(&pyramid, None, config, &mut runs_state)
                        .unwrap_or_else(|fault| panic!("{name}: mask_prep_runs: {fault:?}"));
                    assert!(preview.is_none(), "preview off by default");
                    (
                        visible_bytes(mask.mask.as_frame()),
                        mask.placement,
                        runs.runs.runs().to_vec(),
                        runs.placement,
                    )
                })
                .collect::<Vec<_>>()
        },
        |out| {
            for (mask, _, runs, _) in out {
                assert!(
                    mask_has_structure(mask),
                    "the mask has set and clear pixels"
                );
                assert!(!runs.is_empty(), "foreground runs found");
            }
        },
    );
}

#[test]
fn mask_prep_reads_a_level_of_every_kind() {
    let frame = &drifting(1)[0];
    let level = common::half_level(frame);
    let config = MaskPrepConfig::default();
    same_on_every_kind(
        std::slice::from_ref(&level),
        |name, levels| {
            let mut state = MaskPrepState::default();
            let mut runs_state = MaskPrepRunsState::default();
            let frame = FramePyramid::from_frame(plugin_frame::unit(frame));
            let level = &levels[0];
            let mask = mask_prep(&frame, Some(level), config, &mut state)
                .unwrap_or_else(|fault| panic!("{name}: mask_prep: {fault:?}"));
            let (runs, preview) = mask_prep_runs(&frame, Some(level), config, &mut runs_state)
                .unwrap_or_else(|fault| panic!("{name}: mask_prep_runs: {fault:?}"));
            assert!(preview.is_none(), "preview off by default");
            (
                visible_bytes(mask.mask.as_frame()),
                mask.placement,
                runs.runs.runs().to_vec(),
            )
        },
        |(mask, placement, runs)| {
            assert_eq!(placement.level, 1);
            assert!(
                mask_has_structure(mask),
                "the mask has set and clear pixels"
            );
            assert!(!runs.is_empty(), "foreground runs found");
        },
    );
}

#[test]
fn the_detector_graph_reads_every_kind_of_frame() {
    let frames = drifting(3);
    let registry = registry();
    let template = DetectorTemplate::aruco(Dictionary::Aruco4x4_50);
    same_on_every_kind(
        &frames,
        |name, values| {
            let mut host = compile(&registry, detector_graph(&template).expect("graph"));
            values
                .iter()
                .map(|frame| detector_tick(&mut host, frame, name))
                .collect::<Vec<_>>()
        },
        |out| {
            assert!(
                out.iter().all(|tick| tick.detections.len() == 3),
                "every marker found: {out:?}"
            )
        },
    );
}

#[test]
fn the_tracked_group_reads_every_kind_of_frame() {
    let frames = drifting(12);
    let registry = registry();
    same_on_every_kind(
        &frames,
        |name, values| {
            let mut b = TestGraph::new();
            b.host_frame_input(ports::FRAME, false);
            b.add_node(ARUCO_TRACKED_DETECTOR_GROUP_ID, "detector");
            b.from_host(ports::FRAME, "detector", "frame");
            b.to_host("detector", "detections", ports::DETECTIONS);
            b.to_host("detector", "rejected", ports::REJECTED);
            b.to_host("detector", "refined_corners", ports::REFINED_CORNERS);
            b.set_const(
                "detector",
                "dictionary",
                Lit::Str(Dictionary::Aruco4x4_50.name()),
            );
            b.set_const("detector", "full_search_every", Lit::Int(5));
            // Every frame measures its change on the level (`track_plan`).
            b.set_const("detector", "change_threshold", Lit::Float(0.5));
            let mut host = compile(&registry, b.build());
            values
                .iter()
                .map(|frame| detector_tick(&mut host, frame, name))
                .collect::<Vec<_>>()
        },
        |out| {
            assert!(
                out.iter().all(|tick| tick.detections.len() == 3),
                "every marker followed: {out:?}"
            )
        },
    );
}

/// Runs `calibration.camera` on `frames` with `target` once per frame kind:
/// every frame's view has corners, and the kinds' views, coverage and view
/// counts are equal.
fn calibration_on_every_kind(frames: &[FrameLease], target: CalibrationTarget) {
    same_on_every_kind(
        frames,
        |name, values| {
            let mut state = CalibrationCameraState::default();
            let ctx = Ctx::new();
            values
                .iter()
                .map(|frame| {
                    let (view, coverage, views, _tilt, _solving, calibration, ..) =
                        calibration_camera(
                            &ctx,
                            frame,
                            Some(target.clone()),
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            CalibrationConfig::default(),
                            &mut state,
                        )
                        .unwrap_or_else(|fault| panic!("{name}: calibration.camera: {fault:?}"));
                    ((*view).clone(), (*coverage).clone(), views, calibration)
                })
                .collect::<Vec<_>>()
        },
        |out| {
            for (view, coverage, ..) in out {
                assert!(view.detected, "the target is found: {view:?}");
                assert!(view.corner_count > 0, "with corners: {view:?}");
                assert!(view.targets > 0, "{view:?}");
                let _ = coverage;
            }
            let (_, coverage, views, _) = out.last().expect("ticks");
            assert!(*views > 0, "views were kept");
            assert!(coverage.cells > 0, "the kept corners cover the grid");
        },
    );
}

#[test]
fn calibration_reads_every_kind_of_frame() {
    // Two frames of the markers drifting: two views of different corners.
    calibration_on_every_kind(
        &[
            marker_scene(
                ArucoDictionaryKind::Aruco4x4_50,
                &[3, 10, 17],
                640,
                400,
                0,
                1,
            ),
            marker_scene(
                ArucoDictionaryKind::Aruco4x4_50,
                &[3, 10, 17],
                640,
                400,
                40,
                2,
            ),
        ],
        CalibrationTarget {
            kind: TargetKind::Tags,
            tag_size_m: 0.05,
            dictionary: Dictionary::Aruco4x4_50,
            ..CalibrationTarget::default()
        },
    );
}

#[test]
fn calibration_reads_a_chessboard_on_every_kind_of_frame() {
    calibration_on_every_kind(
        &[plugin_frame::chessboard_scene(5, 7, 1)],
        CalibrationTarget {
            kind: TargetKind::Chessboard,
            rows: 5,
            cols: 7,
            square_m: 0.03,
            ..CalibrationTarget::default()
        },
    );
}

#[test]
fn calibration_reads_a_charuco_board_on_every_kind_of_frame() {
    let board =
        CharucoBoard::new(6, 5, 0.04, 0.03, ArucoDictionaryKind::Aruco4x4_50).expect("board");
    calibration_on_every_kind(
        &[plugin_frame::charuco_scene(&board, 1)],
        CalibrationTarget {
            kind: TargetKind::Charuco,
            squares_x: 6,
            squares_y: 5,
            square_m: 0.04,
            marker_m: 0.03,
            dictionary: Dictionary::Aruco4x4_50,
            ..CalibrationTarget::default()
        },
    );
}

/// Smooth texture frames shifted by `dx` pixels per frame.
fn textured(count: usize) -> Vec<FrameLease> {
    let (width, height) = (320u32, 200u32);
    (0..count)
        .map(|index| {
            let format = MediaFormat::new(
                FourCc::R8,
                Resolution::new(width, height).expect("size"),
                ColorSpace::Unknown,
                ColorRange::Full,
            );
            let mut frame =
                allocate_host_frame(format, 100_000_000 * index as u64, None, None).expect("frame");
            let shift = 2.0 * index as f64;
            frame
                .visible_rows_mut(0)
                .expect("rows")
                .for_each_row_mut(|y, mut row| {
                    for (x, value) in row.data()[..width as usize].iter_mut().enumerate() {
                        let (px, py) = (x as f64 + shift, y as f64);
                        let v = 128.0
                            + 50.0 * (px * 0.11).sin() * (py * 0.07).cos()
                            + 30.0 * (px * 0.031 + py * 0.047).sin();
                        *value = v.clamp(0.0, 255.0) as u8;
                    }
                });
            frame
        })
        .collect()
}

#[test]
fn feature_nodes_read_every_kind_of_frame() {
    let frames = textured(5);
    same_on_every_kind(
        &frames,
        |name, values| {
            let mut points_state = DetectPointsState::default();
            let mut tracks_state = FeatureTracksState::default();
            values
                .iter()
                .map(|frame| {
                    let points = features_detect_points_node(frame, None, &mut points_state)
                        .unwrap_or_else(|fault| {
                            panic!("{name}: features.detect_points: {fault:?}")
                        });
                    let (tracks, _inliers, preview) = features_track_node(
                        frame,
                        None,
                        None,
                        FeatureLkConfig::default(),
                        &mut tracks_state,
                    )
                    .unwrap_or_else(|fault| panic!("{name}: features.track: {fault:?}"));
                    assert!(preview.is_none(), "preview off by default");
                    ((*points).clone(), (*tracks).clone())
                })
                .collect::<Vec<_>>()
        },
        |out| {
            for (points, tracks) in out {
                assert!(!points.points.is_empty(), "corners detected");
                assert!(!tracks.tracks.is_empty(), "tracks live");
            }
            let last = &out.last().expect("ticks").1;
            assert!(
                last.tracks.iter().any(|track| track.age > 0),
                "tracks followed from the previous frame"
            );
        },
    );
}

#[test]
fn dense_map_reads_every_kind_of_frame() {
    let frames: Vec<FrameLease> = (0..DENSE_FRAMES).map(parallax_frame).collect();
    let calibration = CameraCalibration {
        fx: 250.0,
        fy: 250.0,
        cx: 160.0,
        cy: 100.0,
        width: 320,
        height: 200,
        ..CameraCalibration::default()
    };
    // `dense_map.rs`'s test config: one shot per tick, so the outputs do not
    // depend on the host's speed.
    let config = DenseConfig {
        max_depth_m: 4.0,
        planes: 24,
        mesh_hz: 1.0,
        depth_hz: 2.0,
        budget_ms: 0.0,
        ..DenseConfig::default()
    };
    same_on_every_kind(
        &frames,
        |name, values| {
            let mut state = DenseState::default();
            let ctx = Ctx::new();
            values
                .iter()
                .enumerate()
                .map(|(index, frame)| {
                    let (timing, depth, mesh, transforms, status) = dense_map(
                        &ctx,
                        frame,
                        Arc::new(map_pose(index)),
                        Some(&calibration),
                        None,
                        config,
                        &mut state,
                    )
                    .unwrap_or_else(|fault| panic!("{name}: dense.map: {fault:?}"));
                    (
                        (timing.state, timing.frame),
                        depth.map(|depth| (*depth).clone()),
                        mesh.map(|mesh| {
                            let mut mesh = (*mesh).clone();
                            mesh.epoch = 0;
                            mesh
                        }),
                        transforms.map(|transforms| {
                            let mut transforms = (*transforms).clone();
                            transforms.epoch = 0;
                            transforms
                        }),
                        {
                            // The epoch names the mapper instance (random per
                            // state), not the frames.
                            let mut status = (*status).clone();
                            status.epoch = 0;
                            status
                        },
                    )
                })
                .collect::<Vec<_>>()
        },
        |out| {
            let (_, depth, _, _, status) = out.last().expect("ticks");
            assert!(status.keyframes > 0, "a keyframe was made: {status:?}");
            assert!(
                out.iter().any(|tick| tick.1.is_some()) || depth.is_some(),
                "a depth preview came"
            );
        },
    );
}

/// Frames of the dense run: enough for the first keyframe's window.
const DENSE_FRAMES: usize = 60;

/// `dense_map.rs`'s scene: a textured near patch (1.5 m) over a textured
/// background (3 m), the camera 2 cm along x a frame (as [`map_pose`]).
fn parallax_frame(index: usize) -> FrameLease {
    const FOCAL: f64 = 250.0;
    let (width, height) = (320u32, 200u32);
    let camera_x = index as f64 * 0.02;
    let (cx, cy) = (f64::from(width) / 2.0, f64::from(height) / 2.0);
    let format = MediaFormat::new(
        FourCc::R8,
        Resolution::new(width, height).expect("size"),
        ColorSpace::Unknown,
        ColorRange::Full,
    );
    let mut frame =
        allocate_host_frame(format, index as u64 * 100_000_000, None, None).expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data()[..width as usize].iter_mut().enumerate() {
                let (px, py) = (x as f64, y as f64);
                let near_x = (px - cx) * 1.5 / FOCAL + camera_x;
                let near_y = (py - cy) * 1.5 / FOCAL;
                *value = if near_x.abs() < 0.45 && near_y.abs() < 0.3 {
                    (texture(near_x * 300.0, near_y * 300.0) * 0.8 + 40.0) as u8
                } else {
                    let far_x = (px - cx) * 3.0 / FOCAL + camera_x;
                    let far_y = (py - cy) * 3.0 / FOCAL;
                    (texture(far_x * 300.0 + 97.0, far_y * 300.0 + 31.0) * 0.6 + 100.0) as u8
                };
            }
        });
    frame
}

/// Three octaves of smooth value noise (`dense_map.rs`).
fn texture(x: f64, y: f64) -> f64 {
    0.5 * value_noise(x, y, 40.0, 1)
        + 0.3 * value_noise(x, y, 13.0, 2)
        + 0.2 * value_noise(x, y, 5.0, 3)
}

fn value_noise(x: f64, y: f64, cell: f64, seed: u32) -> f64 {
    let lattice = |i: i64, j: i64| -> f64 {
        let mut h = (i as u32).wrapping_mul(0x9E37_79B1)
            ^ (j as u32).wrapping_mul(0x85EB_CA77)
            ^ seed.wrapping_mul(0xC2B2_AE3D);
        h ^= h >> 15;
        h = h.wrapping_mul(0x2C1B_3C6D);
        h ^= h >> 12;
        f64::from(h & 0xFF)
    };
    let (gx, gy) = (x / cell, y / cell);
    let (i, j) = (gx.floor() as i64, gy.floor() as i64);
    let smooth = |t: f64| t * t * (3.0 - 2.0 * t);
    let (u, v) = (smooth(gx - gx.floor()), smooth(gy - gy.floor()));
    let top = lattice(i, j) * (1.0 - u) + lattice(i + 1, j) * u;
    let bottom = lattice(i, j + 1) * (1.0 - u) + lattice(i + 1, j + 1) * u;
    top * (1.0 - v) + bottom * v
}

/// A posed `mapping.live_map` pose of frame `index`: 2 cm along x a frame.
fn map_pose(index: usize) -> MapPose {
    let estimate = eidos_mapping::PoseEstimate {
        reference_from_camera: Se3Transform {
            rotation: RotationMatrix3 {
                m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            },
            translation: Translation3 {
                x: index as f64 * 0.02,
                y: 0.0,
                z: 0.0,
            },
        },
        covariance: [[0.0; 6]; 6],
        sigma: eidos_estimation::PoseSigma {
            position_m: [0.0; 3],
            rotation_deg: [0.0; 3],
        },
        pose_from: eidos_mapping::PoseFrom::Tags,
        source: "test",
        rms_px: 0.0,
        points: 0,
        hypotheses: Vec::new(),
        chosen: 0,
        why: String::new(),
        rig: None,
    };
    MapPose {
        frame: index as u64,
        t_ns: index as i64 * 100_000_000,
        sequence: index as u64,
        state: "tracking",
        reason: String::new(),
        estimate: Some(estimate),
        weak: None,
        camera: None,
        calibration: eidos_mapping::CalibrationInfo::default(),
        alignment: eidos_mapping::AlignmentState {
            aligned: false,
            matched_tags: 0,
            residual_m: 0.0,
        },
        features: Vec::new(),
        predicted: None,
    }
}
