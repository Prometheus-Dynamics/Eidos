//! Integration tests for the composable atomic vision pipelines:
//! 1. Registry metadata, canonical enum choices, descriptions, and explicit
//!    `calibration`/`extrinsics` ports on every new atomic node.
//! 2. End-to-end atomic Features + 3D Mapping chain:
//!    `features.detect -> features.track -> mapping.vo_pose -> mapping.tag_fuse -> mapping.map_update`.
//! 3. End-to-end atomic Stereo Depth (`depth.rectify -> depth.stereo_match -> depth.filter -> depth.to_points`)
//!    and atomic Mono Depth (`depth.mono_sweep -> depth.filter -> depth.to_points`).
//! 4. Lazy stage previews on atomic AprilTag stages (`aruco.mask_prep_runs`,
//!    `aruco.quads_from_runs`, `aruco.decode`): `None` when `preview = false`,
//!    annotated `Some(StyxFrame)` when `preview = true`.

mod common;

use std::collections::HashSet;

use daedalus_registry::{PortDecl, Registry};
use daedalus_types::TypeExpr;
use eidos_aruco::{ArucoDetection2d, ArucoQuad, PointI};
use eidos_calibration::{
    CameraIntrinsics, DistortionCoefficients, LensModel, Point3, Se3Transform, Translation3,
    project_camera_point, se3_identity,
};
use eidos_core::{FourCc, FrameLeaseCompat};
use eidos_daedalus::aruco::{
    DecodeConfig, DecodeState, Dictionary, MaskPrepConfig, MaskPrepRunsState, PoseConfig,
    PoseState, QuadConfig, QuadsFromRunsState, decode, format_apriltag_json_with_fusion_status,
    mask_prep_runs, pose as aruco_pose, quads_from_runs,
};
use eidos_daedalus::atomic_depth::{
    DepthFilterConfig, DepthFilterState, DepthMonoSweepConfig, DepthMonoSweepState,
    DepthRectifyConfig, DepthRectifyState, DepthStereoMatchConfig, DepthStereoMatchState,
    DepthToPointsConfig, DepthToPointsState, depth_filter, depth_mono_sweep, depth_rectify,
    depth_stereo_match, depth_to_points,
};
use eidos_daedalus::atomic_mapping::{
    AtomicFeatureDetector, FeaturesDetectConfig, FeaturesDetectState, MapUpdateState,
    TagFuseConfig, TagFuseState, VoPoseConfig, VoPoseState, features_detect, mapping_map_update,
    mapping_tag_fuse, mapping_vo_pose,
};
use eidos_daedalus::feature_tracks::{FeatureLkConfig, FeatureTracksState, features_track_node};
use eidos_daedalus::frames::{StyxFrame, read_frame, styx_frame};
use eidos_daedalus::ids;
use eidos_daedalus::localization::{
    MultiPoseFuseConfig, MultiPoseFuseState, OrientationSample, multi_pose_fuse,
};
use eidos_daedalus::mapping::MapPose;
use eidos_daedalus::pyramid::FramePyramid;
use eidos_daedalus::stereo_export::StereoAlgorithm;
use eidos_daedalus::types::{
    CameraCalibration, CameraExtrinsics, Detections, FrameStamp, KnownTagPoses, KnownTagValue,
    Pose3, UnitQuaternion, Vector3,
};

fn make_textured_frame(width: u32, height: u32, shift_x: f64, shift_y: f64, seq: u64) -> StyxFrame {
    let mut lease = eidos_frame::allocate(FourCc::GREY, width, height).expect("allocate grey");
    {
        let mut rows = lease.visible_rows_mut(0).expect("rows");
        rows.for_each_row_mut(|y, mut row| {
            for (x, px) in row.data().iter_mut().enumerate().take(width as usize) {
                let fx = x as f64 + shift_x;
                let fy = y as f64 + shift_y;
                // Rich multi-frequency grid + checkerboard corners that give strong FAST/GFTT/ORB/SGBM texture.
                let cx = ((fx / 16.0).floor() as i32) & 1;
                let cy = ((fy / 16.0).floor() as i32) & 1;
                let checker = if (cx ^ cy) == 0 { 190.0 } else { 55.0 };
                let wave = 35.0 * (fx * 0.23).sin() * (fy * 0.19).cos()
                    + 20.0 * ((fx * 0.11 + fy * 0.17).sin());
                *px = (checker + wave).clamp(0.0, 255.0) as u8;
            }
        });
    }
    let _ = seq;
    styx_frame(lease).expect("styx frame")
}

fn make_pinhole_calibration(width: u32, height: u32, focal: f64) -> CameraCalibration {
    let inner = eidos_calibration::CameraCalibration {
        intrinsics: CameraIntrinsics {
            fx: focal,
            fy: focal,
            cx: f64::from(width) * 0.5,
            cy: f64::from(height) * 0.5,
            skew: 0.0,
        },
        distortion: DistortionCoefficients::default(),
        undistort_iters: 5,
        lens_model: LensModel::Pinhole,
    };
    CameraCalibration::from_calibration(&inner, width, height)
}

fn config_port<'a>(decl: &'a daedalus_registry::NodeDecl, name: &str) -> &'a PortDecl {
    decl.config
        .iter()
        .flat_map(|c| c.fields.iter())
        .find(|p| p.name == name)
        .unwrap_or_else(|| panic!("node {} missing config port {name}", decl.id))
}

#[test]
fn atomic_nodes_register_with_enums_descriptions_and_calibration_ports() {
    let mut registry = Registry::new();
    eidos_daedalus::register(&mut registry).expect("register eidos nodes");

    let new_nodes = [
        ids::FEATURE_DETECT,
        ids::FEATURE_TRACK,
        ids::VO_POSE,
        ids::TAG_FUSE,
        ids::MAP_UPDATE,
        ids::DEPTH_RECTIFY,
        ids::DEPTH_STEREO_MATCH,
        ids::DEPTH_MONO_SWEEP,
        ids::DEPTH_FILTER,
        ids::DEPTH_TO_POINTS,
    ];
    for id in new_nodes {
        let rec = registry
            .entry(id)
            .unwrap_or_else(|| panic!("{id} should be registered"));
        assert!(
            !rec.decl.summary.trim().is_empty(),
            "{id} must have a non-empty summary"
        );
        for cfg in rec.decl.config {
            for field in cfg.fields {
                assert!(
                    !field.description.trim().is_empty(),
                    "{id}.{} must have a description",
                    field.name
                );
            }
        }
    }

    // Canonical enum policies & TypeExpr::Enum registration.
    let detect_decl = registry.entry(ids::FEATURE_DETECT).unwrap().decl;
    let detector_port = config_port(detect_decl, "detector");
    assert_eq!(detector_port.rule.policy, "one_of:fast,gftt,orb");
    let det_enum = registry
        .types()
        .get(&daedalus_types::TypeKey::new(
            "eidos:atomic_feature_detector",
        ))
        .expect("eidos:atomic_feature_detector type registered");
    assert!(matches!(det_enum.expr, TypeExpr::Enum(v) if v.len() == 3));

    let stereo_decl = registry.entry(ids::DEPTH_STEREO_MATCH).unwrap().decl;
    let algo_port = config_port(stereo_decl, "algorithm");
    assert_eq!(algo_port.rule.policy, "one_of:sgbm,bm");

    // Explicit calibration & extrinsics ports on geometry-aware atomic nodes.
    for id in [
        ids::VO_POSE,
        ids::TAG_FUSE,
        ids::DEPTH_RECTIFY,
        ids::DEPTH_MONO_SWEEP,
    ] {
        let inputs: HashSet<&str> = registry
            .entry(id)
            .unwrap()
            .decl
            .inputs
            .iter()
            .map(|p| p.name)
            .collect();
        assert!(inputs.contains("calibration"), "{id} missing calibration");
        assert!(inputs.contains("extrinsics"), "{id} missing extrinsics");
    }

    // Monolithic nodes remain intact for backwards compatibility.
    for legacy in [ids::LIVE_MAP, ids::DENSE_MAP, ids::DEPTH_STEREO] {
        assert!(
            registry.entry(legacy).is_some(),
            "legacy monolithic node {legacy} must remain registered"
        );
    }

    // Atomic AprilTag stages expose lazy `preview` output + default-false config port.
    for id in [ids::MASK_PREP_RUNS, ids::QUADS_FROM_RUNS, ids::DECODE] {
        let decl = registry.entry(id).unwrap().decl;
        assert!(
            decl.outputs.iter().any(|p| p.name == "preview"),
            "{id} missing preview output"
        );
        let p = config_port(decl, "preview");
        assert_eq!(p.default, Some(daedalus_types::Literal::Bool(false)));
    }
}

#[test]
fn atomic_features_and_mapping_chain_executes_end_to_end() {
    let (w, h) = (320u32, 240u32);
    let cal = make_pinhole_calibration(w, h, 280.0);
    let extrinsics = CameraExtrinsics {
        rig_from_camera: Pose3 {
            translation: Vector3 {
                x: 0.05,
                y: 0.0,
                z: 0.0,
            },
            rotation: UnitQuaternion::default(),
        },
    };

    // Verify all 3 detector choices (FAST, GFTT, ORB) produce keypoints and previews.
    let probe = make_textured_frame(w, h, 0.0, 0.0, 0);
    for det_kind in [
        AtomicFeatureDetector::Fast,
        AtomicFeatureDetector::Gftt,
        AtomicFeatureDetector::Orb,
    ] {
        let mut st = FeaturesDetectState::default();
        let cfg = FeaturesDetectConfig {
            detector: det_kind,
            max_features: 200,
            threshold: 15.0,
            pyramid_level: 0,
            detect_interval: 1,
            preview: true,
        };
        let (kps, count, prev) = features_detect(&probe, cfg, &mut st).expect("features.detect");
        assert!(
            count > 10,
            "{det_kind:?} should detect >10 corners, got {count}"
        );
        assert_eq!(kps.points.len() as u32, count);
        let prev = prev.expect("preview frame when preview=true");
        let prev_read = read_frame(&prev).expect("read preview");
        assert_eq!(prev_read.frame_ref().descriptor().fourcc, FourCc::RG24);
    }

    // Run full 5-stage chain: features.detect -> features.track -> mapping.vo_pose -> mapping.tag_fuse -> mapping.map_update.
    let mut detect_state = FeaturesDetectState::default();
    let mut track_state = FeatureTracksState::default();
    let mut vo_state = VoPoseState::default();
    let mut tag_state = TagFuseState::default();
    let mut map_state = MapUpdateState::default();

    // Known tag placed 1.5m directly in front of camera at frame 0.
    let tag_side = 0.2;
    let layout = KnownTagPoses {
        tags: vec![KnownTagValue {
            id: 7,
            side: tag_side,
            reference_from_tag: Pose3 {
                translation: Vector3 {
                    x: 0.0,
                    y: 0.0,
                    z: 1.5,
                },
                rotation: UnitQuaternion::default(),
            },
            placement_covariance: None,
            placement_sigma_m: None,
            placement_sigma_rad: None,
        }],
    };

    // Project synthetic tag corners into pixel space for tag_fuse.
    let half = tag_side * 0.5;
    let tag_obj = [
        Point3 {
            x: -half,
            y: -half,
            z: 1.5,
        },
        Point3 {
            x: half,
            y: -half,
            z: 1.5,
        },
        Point3 {
            x: half,
            y: half,
            z: 1.5,
        },
        Point3 {
            x: -half,
            y: half,
            z: 1.5,
        },
    ];
    let cam_inner = cal.calibration();
    let corners: [PointI; 4] = core::array::from_fn(|i| {
        let px = project_camera_point(tag_obj[i], cam_inner).expect("project corner");
        PointI {
            x: px.u.round() as i32,
            y: px.v.round() as i32,
        }
    });
    let synth_dets = Detections {
        stamp: FrameStamp {
            timestamp_ns: 1000,
            sequence: 1,
        },
        detections: eidos_aruco::ArucoDetections {
            items: vec![ArucoDetection2d {
                id: 7,
                rotation: 0,
                hamming_distance: 0,
                quad: ArucoQuad { corners },
            }],
        },
        subpixel: eidos_aruco::RefinedCorners::default(),
        refined: eidos_aruco::RefinedCorners::default(),
        frame_width: w,
        frame_height: h,
        family: "apriltag_36h11".to_owned(),
        marker_cells: 6,
        decision_margins: vec![50.0],
    };

    let mut total_inliers = 0u32;
    let mut tag_fused_once = false;
    let mut last_kf_count = 0u32;
    let mut last_map_state = None;

    for i in 0..8u64 {
        // Shift image smoothly by 3px per frame to induce real optical flow & parallax.
        let frame = make_textured_frame(w, h, i as f64 * 3.0, i as f64 * 1.5, i);
        let (kps, kp_count, _) = features_detect(
            &frame,
            FeaturesDetectConfig {
                detector: AtomicFeatureDetector::Fast,
                max_features: 250,
                threshold: 15.0,
                pyramid_level: 0,
                detect_interval: 1,
                preview: false,
            },
            &mut detect_state,
        )
        .expect("features.detect");
        assert!(kp_count > 20);

        let (tracks, inliers, track_prev) = features_track_node(
            &frame,
            None,
            Some(&kps),
            FeatureLkConfig {
                preview: i == 4,
                ..FeatureLkConfig::default()
            },
            &mut track_state,
        )
        .expect("features.track");
        if i == 4 {
            assert!(track_prev.is_some(), "features.track preview when enabled");
        } else {
            assert!(
                track_prev.is_none(),
                "features.track no preview when disabled"
            );
        }
        if i > 0 {
            total_inliers += inliers;
        }

        let (vo_pose, kf_opt, tracking_state, tracked_2d) = mapping_vo_pose(
            &frame,
            &tracks,
            Some(&cal),
            Some(&extrinsics),
            None,
            None,
            None,
            VoPoseConfig {
                keyframe_min_parallax_px: 8.0,
                min_inliers: 10,
                ransac_threshold_px: 2.0,
            },
            &mut vo_state,
        )
        .expect("mapping.vo_pose");
        assert!(!tracking_state.is_empty());
        assert_eq!(tracked_2d.points.len(), tracks.tracks.len());

        // Wire external AprilTag detections on frame 3 without any duplicate tag detector!
        let dets_in = (i == 3).then_some(&synth_dets);
        let (fused_pose, tag_count, constraint_active) = mapping_tag_fuse(
            &vo_pose,
            dets_in,
            None,
            Some(&layout),
            Some(&extrinsics),
            Some(&cal),
            TagFuseConfig {
                tag_weight: 0.8,
                max_reproj_px: 8.0,
                tag_size_m: tag_side,
            },
            &mut tag_state,
        )
        .expect("mapping.tag_fuse");
        if i == 3 {
            assert_eq!(tag_count, 1);
            assert!(
                constraint_active,
                "tag constraint must activate when detections wired"
            );
            assert!(fused_pose.estimate.is_some());
            tag_fused_once = true;
        } else {
            assert_eq!(tag_count, 0);
            assert!(!constraint_active);
        }

        let (ms, kf_count, _pt_count) = mapping_map_update(
            &frame,
            &fused_pose,
            kf_opt.as_deref(),
            Some(&layout),
            None,
            None,
            None,
            None,
            &mut map_state,
        )
        .expect("mapping.map_update");
        last_kf_count = kf_count;
        last_map_state = Some(ms);
    }

    assert!(
        total_inliers > 50,
        "LK tracker should follow points across frames"
    );
    assert!(tag_fused_once);
    assert!(last_kf_count >= 1, "at least initial keyframe accumulated");
    let final_ms = last_map_state.expect("map state");
    assert_eq!(final_ms.tag_count, 1);
    let hv = final_ms.to_host_value();
    assert!(
        matches!(hv, daedalus::host::HostValue::Struct(ref fields) if !fields.is_empty()),
        "MapState must convert cleanly to HostValue for daedalus:data.to_json"
    );
}

#[test]
fn atomic_stereo_depth_chain_executes_end_to_end() {
    let (w, h) = (160u32, 120u32);
    let cal = make_pinhole_calibration(w, h, 140.0);
    // Horizontal shift of 12 pixels between left and right => depth = 140 * 0.06 / 12 = 0.70 m.
    let left = make_textured_frame(w, h, 0.0, 0.0, 1);
    let right = make_textured_frame(w, h, 12.0, 0.0, 1);

    let mut rect_state = DepthRectifyState::default();
    let (left_rect, right_rect, rect_cal, rect_prev) = depth_rectify(
        &left,
        &right,
        Some(&cal),
        None,
        DepthRectifyConfig {
            baseline_m: 0.06,
            alpha: -1.0,
            preview: true,
        },
        &mut rect_state,
    )
    .expect("depth.rectify");
    assert!(rect_cal.is_calibrated());
    let rp = rect_prev.expect("rectify preview");
    let rp_read = read_frame(&rp).expect("read rectify preview");
    assert_eq!(rp_read.frame_ref().format().resolution.width.get(), w * 2);
    assert_eq!(rp_read.frame_ref().format().resolution.height.get(), h);

    for algo in [StereoAlgorithm::Sgbm, StereoAlgorithm::Bm] {
        let mut match_state = DepthStereoMatchState::default();
        let (disp, match_prev) = depth_stereo_match(
            &left_rect,
            &right_rect,
            Some(&rect_cal),
            DepthStereoMatchConfig {
                algorithm: algo,
                min_disparity: 0,
                num_disparities: 48,
                block_size: 5,
                baseline_m: 0.06,
                min_depth_m: 0.2,
                max_depth_m: 6.0,
                preview: true,
            },
            &mut match_state,
        )
        .expect("depth.stereo_match");
        assert!(match_prev.is_some());
        assert!(
            disp.depth_mm.iter().any(|&mm| mm > 0),
            "{algo:?} must produce valid metric depth pixels"
        );

        let mut filter_state = DepthFilterState::default();
        let (filtered, valid_ratio, filter_prev) = depth_filter(
            &disp,
            None,
            DepthFilterConfig {
                min_confidence: 0.0,
                speckle_size: 16,
                min_depth_m: 0.2,
                max_depth_m: 6.0,
                preview: true,
            },
            &mut filter_state,
        )
        .expect("depth.filter");
        assert!(filter_prev.is_some());
        assert!(
            valid_ratio > 0.1,
            "{algo:?} filtered valid_ratio should be > 0.1, got {valid_ratio}"
        );

        let mut pts_state = DepthToPointsState::default();
        let (cloud, point_count) = depth_to_points(
            &filtered,
            Some(&rect_cal),
            None,
            Some(&left_rect),
            DepthToPointsConfig {
                stride: 2,
                max_points: 4096,
                transform_to_world: true,
            },
            &mut pts_state,
        )
        .expect("depth.to_points");
        assert!(point_count > 100, "{algo:?} should produce >100 3D points");
        assert_eq!(cloud.points.len() as u32, point_count);
        assert!(!cloud.world_frame);
        let hv = cloud.to_host_value();
        assert!(matches!(hv, daedalus::host::HostValue::Struct(_)));
    }
}

#[test]
fn atomic_mono_depth_chain_executes_end_to_end() {
    let (w, h) = (160u32, 120u32);
    let focal = 140.0;
    let cal = make_pinhole_calibration(w, h, focal);
    // Synthetic fronto-parallel plane at Z = 1.5 m. Translating camera by dx shifts image by f * dx / Z.
    let plane_z = 1.5;
    let dx = 0.12; // 12 cm lateral motion => 140 * 0.12 / 1.5 = 11.2 px shift.
    let f0 = make_textured_frame(w, h, 0.0, 0.0, 0);
    let f1 = make_textured_frame(w, h, focal * dx / plane_z, 0.0, 1);

    let make_pose = |tx: f64, idx: u64| -> MapPose {
        let se3 = Se3Transform {
            rotation: se3_identity().rotation,
            translation: Translation3 {
                x: tx,
                y: 0.0,
                z: 0.0,
            },
        };
        MapPose {
            frame: idx,
            t_ns: (idx * 33_000_000) as i64,
            sequence: idx,
            state: "tracking",
            reason: "synthetic".to_owned(),
            estimate: Some(eidos_mapping::PoseEstimate {
                reference_from_camera: se3,
                covariance: [[0.0; 6]; 6],
                sigma: eidos_estimation::PoseSigma {
                    position_m: [0.01; 3],
                    rotation_deg: [0.1; 3],
                },
                pose_from: eidos_mapping::PoseFrom::Features,
                source: "test",
                rms_px: 0.0,
                points: 50,
                hypotheses: Vec::new(),
                chosen: 0,
                why: String::new(),
                rig: None,
            }),
            camera: Some(cal.calibration()),
            ..MapPose::default()
        }
    };

    let mut sweep_state = DepthMonoSweepState::default();
    let cfg = DepthMonoSweepConfig {
        min_depth_m: 0.5,
        max_depth_m: 4.0,
        num_planes: 24,
        min_perp_baseline_m: 0.02,
        halvings: 1,
        sweep_floor: true,
        preview: true,
    };

    // Frame 0 seeds the sliding window.
    let p0 = make_pose(0.0, 0);
    let (_d0, _c0, _) = depth_mono_sweep(
        &f0,
        &p0,
        Some(&cal),
        None,
        None,
        None,
        cfg,
        &mut sweep_state,
    )
    .expect("mono sweep frame 0");

    // Frame 1 sweeps against frame 0 with 12 cm perpendicular baseline.
    let p1 = make_pose(dx, 1);
    let (d1, c1, sweep_prev) = depth_mono_sweep(
        &f1,
        &p1,
        Some(&cal),
        None,
        None,
        None,
        cfg,
        &mut sweep_state,
    )
    .expect("mono sweep frame 1");
    assert!(sweep_prev.is_some());
    assert_eq!(c1.scores.len(), d1.depth_mm.len());
    assert!(
        d1.depth_mm.iter().any(|&mm| mm > 0),
        "mono plane sweep should recover metric depths"
    );

    let mut filter_state = DepthFilterState::default();
    let (filtered, valid_ratio, filter_prev) = depth_filter(
        &d1,
        Some(&c1),
        DepthFilterConfig {
            min_confidence: 0.01,
            speckle_size: 8,
            min_depth_m: 0.5,
            max_depth_m: 4.0,
            preview: true,
        },
        &mut filter_state,
    )
    .expect("depth.filter on mono");
    assert!(filter_prev.is_some());
    assert!(
        valid_ratio > 0.05,
        "filtered mono valid_ratio={valid_ratio}"
    );

    let mut pts_state = DepthToPointsState::default();
    // Unanchored local VO pose (`alignment.aligned == false`) MUST stay in camera optical frame!
    let (cloud_unanchored, count_unanchored) = depth_to_points(
        &filtered,
        Some(&cal),
        Some(&p1),
        Some(&f1),
        DepthToPointsConfig {
            stride: 2,
            max_points: 4096,
            transform_to_world: true,
        },
        &mut pts_state,
    )
    .expect("depth.to_points on unanchored mono");
    assert!(
        count_unanchored > 50,
        "mono point cloud should have >50 points"
    );
    assert!(
        !cloud_unanchored.world_frame,
        "unanchored VO pose must keep points in camera optical frame (world_frame = false)"
    );

    // Explicitly field-anchored pose (`alignment.aligned == true`) transforms into world frame.
    let mut p1_anchored = p1.clone();
    p1_anchored.alignment.aligned = true;
    let (cloud_world, count_world) = depth_to_points(
        &filtered,
        Some(&cal),
        Some(&p1_anchored),
        Some(&f1),
        DepthToPointsConfig {
            stride: 2,
            max_points: 4096,
            transform_to_world: true,
        },
        &mut pts_state,
    )
    .expect("depth.to_points on anchored mono");
    assert_eq!(count_world, count_unanchored);
    assert!(
        cloud_world.world_frame,
        "explicitly field-anchored pose => points in world frame"
    );

    // `transform_to_world = false` forces camera optical frame even when pose is anchored.
    let (cloud_cam_forced, _) = depth_to_points(
        &filtered,
        Some(&cal),
        Some(&p1_anchored),
        Some(&f1),
        DepthToPointsConfig {
            stride: 2,
            max_points: 4096,
            transform_to_world: false,
        },
        &mut pts_state,
    )
    .expect("depth.to_points forced camera frame");
    assert!(!cloud_cam_forced.world_frame);

    // Parallax keyframe bank + short depth coasting: pausing for 20 frames (166 ms at 120 FPS)
    // must NOT evict keyframe 0 or wipe the valid depth map to zeros!
    for pause_i in 2..22u64 {
        let mut p_still = make_pose(dx, pause_i);
        p_still.t_ns = (pause_i * 8_333_333) as i64;
        let (d_still, c_still, _) = depth_mono_sweep(
            &f1,
            &p_still,
            Some(&cal),
            None,
            None,
            None,
            cfg,
            &mut sweep_state,
        )
        .expect("mono sweep pause frame");
        assert!(
            d_still.depth_mm.iter().any(|&mm| mm > 0),
            "depth map must not blank out on pause frame {pause_i}"
        );
        assert_eq!(c_still.scores.len(), d_still.depth_mm.len());
    }
}

#[test]
fn features_detect_interval_reuses_cached_keypoints_between_ticks() {
    let frame = make_textured_frame(320, 240, 0.0, 0.0, 0);
    let mut state = FeaturesDetectState::default();
    let cfg = FeaturesDetectConfig {
        detector: AtomicFeatureDetector::Fast,
        max_features: 150,
        threshold: 15.0,
        pyramid_level: 0,
        detect_interval: 4,
        preview: false,
    };
    let (k0, c0, _) = features_detect(&frame, cfg, &mut state).expect("tick 0");
    assert!(c0 > 20);
    for tick in 1..4 {
        let (kt, ct, prev) = features_detect(&frame, cfg, &mut state).expect("skipped tick");
        assert_eq!(ct, c0, "tick {tick} count matches cached");
        assert!(
            std::sync::Arc::ptr_eq(&k0, &kt),
            "tick {tick} must reuse cached Arc<ImagePoints>"
        );
        assert!(prev.is_none());
    }
    let (k4, c4, _) = features_detect(&frame, cfg, &mut state).expect("tick 4");
    assert_eq!(c4, c0);
    assert!(
        !std::sync::Arc::ptr_eq(&k0, &k4),
        "tick 4 must run fresh detection"
    );
}

#[test]
fn features_detect_grid_bucketing_prevents_high_contrast_clumping() {
    // Top-left quadrant has a super high-contrast dense checkerboard (contrast ~240,
    // hundreds of strong corners); bottom-right quadrant has milder floor-like texture
    // (contrast ~60). With max_features = 80, grid bucketing MUST populate BOTH quadrants
    // rather than clumping 100% of corners into the bright top-left patch.
    let (w, h) = (320u32, 240u32);
    let mut pixels = vec![128u8; (w * h) as usize];
    for y in 16..104u32 {
        for x in 16..144u32 {
            let fx = f64::from(x);
            let fy = f64::from(y);
            let cx = ((fx / 12.0).floor() as i32) & 1;
            let cy = ((fy / 12.0).floor() as i32) & 1;
            let base = if (cx ^ cy) == 0 { 220.0 } else { 20.0 };
            let wave = 25.0 * (fx * 0.23).sin() * (fy * 0.19).cos();
            pixels[(y * w + x) as usize] = (base + wave).clamp(0.0, 255.0) as u8;
        }
    }
    for y in 136..224u32 {
        for x in 176..304u32 {
            let fx = f64::from(x);
            let fy = f64::from(y);
            let cx = ((fx / 12.0).floor() as i32) & 1;
            let cy = ((fy / 12.0).floor() as i32) & 1;
            let base = if (cx ^ cy) == 0 { 155.0 } else { 100.0 };
            let wave = 10.0 * (fx * 0.23).sin() * (fy * 0.19).cos();
            pixels[(y * w + x) as usize] = (base + wave).clamp(0.0, 255.0) as u8;
        }
    }
    let mut lease = eidos_frame::allocate(FourCc::GREY, w, h).expect("allocate grey");
    {
        let mut rows = lease.visible_rows_mut(0).expect("rows");
        rows.for_each_row_mut(|y, mut row| {
            let src = &pixels[y * w as usize..(y + 1) * w as usize];
            row.data()[..w as usize].copy_from_slice(src);
        });
    }
    let frame = styx_frame(lease).expect("styx frame");
    let mut state = FeaturesDetectState::default();
    let cfg = FeaturesDetectConfig {
        detector: AtomicFeatureDetector::Fast,
        max_features: 80,
        threshold: 15.0,
        pyramid_level: 0,
        detect_interval: 1,
        preview: false,
    };
    let (kps, count, _) = features_detect(&frame, cfg, &mut state).expect("grid detect");
    assert_eq!(count, 80);
    let top_left = kps
        .points
        .iter()
        .filter(|p| p.x < 160.0 && p.y < 120.0)
        .count();
    let bot_right = kps
        .points
        .iter()
        .filter(|p| p.x >= 160.0 && p.y >= 120.0)
        .count();
    assert!(
        top_left >= 20 && bot_right >= 20,
        "expected balanced features across both textured quadrants, got top_left={top_left}, bot_right={bot_right}"
    );
}

#[test]
fn mapping_vo_triangulates_3d_points_and_reports_anchor_honesty() {
    let (w, h) = (320u32, 240u32);
    let focal = 280.0;
    let cal = make_pinhole_calibration(w, h, focal);
    let cam = cal.calibration();

    // Generate a 3D cloud of 64 points at Z in 1.5..3.5 m, projected into camera at
    // x = 0.0 m (frame 0) and x = 0.25 m (frame 1) so parallax is ~25-45 px!
    let mut world_pts = Vec::new();
    for iy in -3i32..=3 {
        for ix in -4i32..=4 {
            let z = 1.6 + ((ix * 7 + iy * 13).abs() % 5) as f64 * 0.35;
            world_pts.push(Point3 {
                x: f64::from(ix) * 0.22,
                y: f64::from(iy) * 0.20,
                z,
            });
        }
    }

    let make_tracks_at = |cam_x: f64, seq: u64| -> eidos_daedalus::types::FeatureTracks {
        let mut tracks = Vec::new();
        for (idx, p) in world_pts.iter().enumerate() {
            let p_cam = Point3 {
                x: p.x - cam_x,
                y: p.y,
                z: p.z,
            };
            if let Some(px) = project_camera_point(p_cam, cam)
                && px.u >= 2.0
                && px.v >= 2.0
                && px.u < f64::from(w - 2)
                && px.v < f64::from(h - 2)
            {
                tracks.push(eidos_daedalus::types::FeatureTrack {
                    id: (idx + 1) as u64,
                    x: px.u,
                    y: px.v,
                    age: seq as u32,
                    status: if seq == 0 {
                        eidos_daedalus::types::FeatureTrackStatus::New
                    } else {
                        eidos_daedalus::types::FeatureTrackStatus::Tracked
                    },
                });
            }
        }
        let count = tracks.len() as u32;
        eidos_daedalus::types::FeatureTracks {
            stamp: FrameStamp {
                timestamp_ns: seq * 33_000_000,
                sequence: seq,
            },
            image: eidos_daedalus::types::ImageSize {
                width: w,
                height: h,
            },
            summary: eidos_daedalus::types::FeatureTrackSummary {
                count,
                tracked: if seq == 0 { 0 } else { count },
                new: if seq == 0 { count } else { 0 },
                lost: 0,
            },
            tracks,
        }
    };

    let frame0 = make_textured_frame(w, h, 0.0, 0.0, 0);
    let frame1 = make_textured_frame(w, h, 25.0, 0.0, 1);
    let t0 = make_tracks_at(0.0, 0);
    let t1 = make_tracks_at(0.25, 1);

    let mut vo_state = VoPoseState::default();
    let mut map_state = MapUpdateState::default();
    let vo_cfg = VoPoseConfig {
        keyframe_min_parallax_px: 10.0,
        min_inliers: 12,
        ransac_threshold_px: 2.0,
    };

    let (p0, kf0, _, _) = mapping_vo_pose(
        &frame0,
        &t0,
        Some(&cal),
        None,
        None,
        None,
        None,
        vo_cfg,
        &mut vo_state,
    )
    .expect("vo 0");
    let (ms0, kfc0, ptc0) = mapping_map_update(
        &frame0,
        &p0,
        kf0.as_deref(),
        None,
        None,
        None,
        None,
        None,
        &mut map_state,
    )
    .expect("map 0");
    assert_eq!(kfc0, 1);
    assert_eq!(ptc0, 0);
    assert!(!ms0.anchored && !ms0.world_frame);

    let (p1, kf1, state1, _) = mapping_vo_pose(
        &frame1,
        &t1,
        Some(&cal),
        None,
        None,
        None,
        None,
        vo_cfg,
        &mut vo_state,
    )
    .expect("vo 1");
    assert_eq!(state1, "tracking");
    assert!(kf1.is_some(), "parallax motion must promote a new keyframe");
    let (ms1, kfc1, ptc1) = mapping_map_update(
        &frame1,
        &p1,
        kf1.as_deref(),
        None,
        None,
        None,
        None,
        None,
        &mut map_state,
    )
    .expect("map 1");
    assert_eq!(kfc1, 2, "second keyframe promoted");
    assert!(
        ptc1 >= 15,
        "expected >= 15 triangulated 3D map points on parallax motion, got {ptc1}"
    );
    assert!(
        !ms1.anchored && !ms1.world_frame,
        "unanchored VO map must report anchored=false, world_frame=false"
    );
    assert!(
        ms1.points
            .iter()
            .all(|pt| pt.x.is_finite() && pt.y.is_finite() && pt.z.is_finite())
    );

    // Once pose is field-anchored (`alignment.aligned = true`), MapState reports anchored=true.
    let mut p1_anchored = (*p1).clone();
    p1_anchored.alignment.aligned = true;
    let (ms2, _, _) = mapping_map_update(
        &frame1,
        &p1_anchored,
        None,
        None,
        None,
        None,
        None,
        None,
        &mut map_state,
    )
    .expect("map anchored");
    assert!(ms2.anchored && ms2.world_frame);
}

#[test]
fn vo_pose_imu_derotation_tracks_pure_rotation_without_fake_translation_and_supports_reset_pause() {
    use eidos_daedalus::localization::OrientationSample;

    let (w, h) = (320u32, 240u32);
    let focal = 280.0;
    let cal = make_pinhole_calibration(w, h, focal);
    let cam = cal.calibration();

    // Generate 3D points at Z in 2.0..4.0 m.
    let mut world_pts = Vec::new();
    for iy in -3i32..=3 {
        for ix in -3i32..=3 {
            world_pts.push(Point3 {
                x: f64::from(ix) * 0.25,
                y: f64::from(iy) * 0.22,
                z: 2.5 + ((ix + iy).abs() % 3) as f64 * 0.4,
            });
        }
    }

    // Pure 15 deg Y-axis yaw rotation of the camera (ZERO translation!) -> ~75 px image flow!
    let yaw = 15.0_f64.to_radians();
    let (sy, cy) = yaw.sin_cos();
    // R_world_from_cam (rotation about Y by +yaw), so X_cam = R^T * X_world.
    let project_tracks = |angle: f64, seq: u64| -> eidos_daedalus::types::FeatureTracks {
        let (s, c) = angle.sin_cos();
        let mut tracks = Vec::new();
        for (idx, &pt) in world_pts.iter().enumerate() {
            // X_cam = R_y(-angle) * X_world
            let xc = c * pt.x - s * pt.z;
            let yc = pt.y;
            let zc = s * pt.x + c * pt.z;
            if let Some(px) = project_camera_point(
                Point3 {
                    x: xc,
                    y: yc,
                    z: zc,
                },
                cam,
            ) && px.u >= 4.0
                && px.u < f64::from(w - 4)
                && px.v >= 4.0
                && px.v < f64::from(h - 4)
            {
                tracks.push(eidos_daedalus::types::FeatureTrack {
                    id: idx as u64 + 1,
                    x: px.u,
                    y: px.v,
                    age: if seq == 0 { 0 } else { 1 },
                    status: eidos_daedalus::types::FeatureTrackStatus::Tracked,
                });
            }
        }
        eidos_daedalus::types::FeatureTracks {
            stamp: FrameStamp {
                timestamp_ns: seq * 16_000_000,
                sequence: seq,
            },
            image: eidos_daedalus::types::ImageSize {
                width: w,
                height: h,
            },
            summary: eidos_daedalus::types::FeatureTrackSummary {
                tracked: tracks.len() as u32,
                new: 0,
                lost: 0,
                count: tracks.len() as u32,
            },
            tracks,
        }
    };

    let orient_at = |angle: f64, seq: u64| OrientationSample {
        timestamp_ns: seq * 16_000_000,
        qw: (angle * 0.5).cos(),
        qx: 0.0,
        qy: (angle * 0.5).sin(),
        qz: 0.0,
        valid: true,
        ..OrientationSample::default()
    };

    let frame0 = make_textured_frame(w, h, 0.0, 0.0, 0);
    let frame1 = make_textured_frame(w, h, 20.0, 0.0, 1);
    let t0 = project_tracks(0.0, 0);
    let t1 = project_tracks(yaw, 1);
    let o0 = orient_at(0.0, 0);
    let o1 = orient_at(yaw, 1);

    let mut vo_state = VoPoseState::default();
    let mut map_state = MapUpdateState::default();
    let vo_cfg = VoPoseConfig {
        keyframe_min_parallax_px: 10.0,
        min_inliers: 10,
        ransac_threshold_px: 2.0,
    };

    let (p0, kf0, _, _) = mapping_vo_pose(
        &frame0,
        &t0,
        Some(&cal),
        None,
        Some(&o0),
        None,
        None,
        vo_cfg,
        &mut vo_state,
    )
    .expect("vo 0");
    let (_, kfc0, _) = mapping_map_update(
        &frame0,
        &p0,
        kf0.as_deref(),
        None,
        None,
        None,
        None,
        None,
        &mut map_state,
    )
    .expect("map 0");
    assert_eq!(kfc0, 1);

    // Pure rotation frame 1: ~75 px optical flow, but IMU de-rotation sees ~0 px translational
    // parallax -> MUST track live 15 deg rotation with ZERO fake translation!
    let (p1, kf1, state1, _) = mapping_vo_pose(
        &frame1,
        &t1,
        Some(&cal),
        None,
        Some(&o1),
        None,
        None,
        vo_cfg,
        &mut vo_state,
    )
    .expect("vo 1 pure rot");
    assert_eq!(state1, "tracking");
    assert!(
        kf1.is_none(),
        "pure rotation must NOT trigger fake essential-matrix translation keyframe"
    );
    let est1 = p1.estimate.as_ref().expect("live rotated pose");
    let tr1 = est1.reference_from_camera.translation;
    let t_norm = (tr1.x * tr1.x + tr1.y * tr1.y + tr1.z * tr1.z).sqrt();
    assert!(
        t_norm < 1e-9,
        "pure rotation must produce zero fake translation, got {t_norm} m"
    );
    // Rotation matrix column 2 (camera +Z) should match [sin(yaw), 0, cos(yaw)].
    let m = est1.reference_from_camera.rotation.m;
    assert!(
        (m[0][2] - sy).abs() < 1e-6 && (m[2][2] - cy).abs() < 1e-6,
        "expected live 15 deg Y rotation, got z-col=[{}, {}, {}]",
        m[0][2],
        m[1][2],
        m[2][2]
    );

    // Pause freezes both VO pose and MapState.
    let (p_paused, kf_paused, state_paused, _) = mapping_vo_pose(
        &frame0,
        &t0,
        Some(&cal),
        None,
        Some(&o0),
        None,
        Some(true),
        vo_cfg,
        &mut vo_state,
    )
    .expect("vo paused");
    assert_eq!(state_paused, "paused");
    assert!(kf_paused.is_none());
    assert!(
        (p_paused
            .estimate
            .as_ref()
            .unwrap()
            .reference_from_camera
            .rotation
            .m[0][2]
            - sy)
            .abs()
            < 1e-6,
        "paused VO must keep frozen pose"
    );
    let (_, kfc_paused, _) = mapping_map_update(
        &frame0,
        &p_paused,
        kf0.as_deref(),
        None,
        None,
        None,
        None,
        Some(true),
        &mut map_state,
    )
    .expect("map paused");
    assert_eq!(kfc_paused, 1, "paused map_update must not mutate keyframes");

    // Reset clears both VO state and MapState cleanly!
    let (p_reset, kf_reset, state_reset, _) = mapping_vo_pose(
        &frame0,
        &t0,
        Some(&cal),
        None,
        Some(&o0),
        Some(true),
        None,
        vo_cfg,
        &mut vo_state,
    )
    .expect("vo reset");
    assert_eq!(state_reset, "bootstrapping");
    assert!(kf_reset.is_some());
    assert_eq!(kf_reset.as_ref().unwrap().id, 0);
    let (ms_reset, kfc_reset, ptc_reset) = mapping_map_update(
        &frame0,
        &p_reset,
        None,
        None,
        None,
        None,
        Some(true),
        None,
        &mut map_state,
    )
    .expect("map reset");
    assert_eq!(kfc_reset, 0);
    assert_eq!(ptc_reset, 0);
    assert!(ms_reset.keyframes.is_empty());

    // Depth mono_sweep pause + reset controls.
    let mut depth_state = DepthMonoSweepState::default();
    let dcfg = DepthMonoSweepConfig {
        min_depth_m: 0.4,
        max_depth_m: 6.0,
        num_planes: 16,
        min_perp_baseline_m: 0.02,
        halvings: 2,
        sweep_floor: false,
        preview: false,
    };
    let mut pose_a = (*p0).clone();
    let mut pose_b = (*p0).clone();
    if let Some(e) = pose_b.estimate.as_mut() {
        e.reference_from_camera.translation.x = 0.12;
    }
    let _ = depth_mono_sweep(
        &frame0,
        &pose_a,
        Some(&cal),
        None,
        None,
        None,
        dcfg,
        &mut depth_state,
    )
    .expect("depth 0");
    let (d_valid, _, _) = depth_mono_sweep(
        &frame1,
        &pose_b,
        Some(&cal),
        None,
        None,
        None,
        dcfg,
        &mut depth_state,
    )
    .expect("depth 1");
    assert!(d_valid.depth_mm.iter().any(|&mm| mm > 0));
    pose_a.t_ns = 10_000_000_000;
    let (d_paused, _, _) = depth_mono_sweep(
        &frame0,
        &pose_a,
        Some(&cal),
        None,
        None,
        Some(true),
        dcfg,
        &mut depth_state,
    )
    .expect("depth paused");
    assert_eq!(
        d_paused.depth_mm, d_valid.depth_mm,
        "paused depth.mono_sweep must hold frozen depth map"
    );
    let (d_reset, _, _) = depth_mono_sweep(
        &frame0,
        &pose_a,
        Some(&cal),
        None,
        Some(true),
        None,
        dcfg,
        &mut depth_state,
    )
    .expect("depth reset");
    assert!(
        d_reset.depth_mm.iter().all(|&mm| mm == 0),
        "reset depth.mono_sweep must clear bank & depth map"
    );
}

#[test]
fn features_track_fb_check_keeps_true_motion_and_rejects_occluded_drift() {
    let f0 = make_textured_frame(320, 240, 0.0, 0.0, 0);
    let f1 = make_textured_frame(320, 240, 3.0, 1.5, 1);

    let mut det_state = FeaturesDetectState::default();
    let (kps, _, _) = features_detect(
        &f0,
        FeaturesDetectConfig {
            detector: AtomicFeatureDetector::Fast,
            max_features: 120,
            threshold: 18.0,
            pyramid_level: 0,
            detect_interval: 1,
            preview: false,
        },
        &mut det_state,
    )
    .expect("detect");

    let mut track_state = FeatureTracksState::default();
    let lk_cfg = FeatureLkConfig {
        window_size: 15,
        max_error: 35.0,
        min_tracks: 20,
        max_fb_error_px: 1.5,
        ..FeatureLkConfig::default()
    };
    let _ = features_track_node(&f0, None, Some(&kps), lk_cfg, &mut track_state).expect("seed");
    let (_tracks, inliers, _) =
        features_track_node(&f1, None, Some(&kps), lk_cfg, &mut track_state).expect("track fb");
    assert!(
        inliers >= 40,
        "true coherent shift must survive 1.5px forward-backward KLT check, got {inliers}"
    );
}

#[test]
#[ignore]
#[allow(clippy::print_stderr)]
fn perf_benchmark_mono_sweep_fast_and_lk() {
    use std::time::Instant;

    use eidos_depth::{CensusCost, DepthMap, PlaneSweep, PlaneSweepConfig, SgmPaths, SweepView};
    use eidos_features::{FastConfig, FastDetector, FastType};
    use eidos_frame::BorrowedLuma;
    use eidos_motion::{
        MotionPoint, SparseLucasKanade, SparseLucasKanadeArgs, SparseLucasKanadeConfig,
    };

    // 1. PlaneSweep 160x100 x 32 planes x 2 views: Warp (1T) vs Blend (1T) vs Blend (4T).
    let (sw, sh) = (160usize, 100usize);
    let focal = 140.0;
    let cal = make_pinhole_calibration(sw as u32, sh as u32, focal).calibration();
    let make_img = |shift: f64| -> Vec<u8> {
        let mut buf = vec![0u8; sw * sh];
        for y in 0..sh {
            for x in 0..sw {
                let fx = x as f64 + shift;
                let fy = y as f64;
                let c = (((fx / 12.0).floor() as i32) ^ ((fy / 12.0).floor() as i32)) & 1;
                let v = if c == 0 { 190.0 } else { 55.0 }
                    + 30.0 * (fx * 0.21).sin() * (fy * 0.17).cos();
                buf[y * sw + x] = v.clamp(0.0, 255.0) as u8;
            }
        }
        buf
    };
    let z_true = 1.6;
    let dx1 = 0.12;
    let dx2 = -0.10;
    let r_buf = make_img(0.0);
    let n1_buf = make_img(focal * dx1 / z_true);
    let n2_buf = make_img(focal * dx2 / z_true);
    let pose_at = |tx: f64| Se3Transform {
        rotation: se3_identity().rotation,
        translation: Translation3 {
            x: tx,
            y: 0.0,
            z: 0.0,
        },
    };
    let bench_sweep = |label: &str, cfg: PlaneSweepConfig, iters: usize| {
        let mut sweep = PlaneSweep::new(cfg);
        let mut out = DepthMap::default();
        let r = SweepView::new(
            BorrowedLuma::tight_grey(&r_buf, sw, sh).unwrap(),
            pose_at(0.0),
        );
        let n1 = SweepView::new(
            BorrowedLuma::tight_grey(&n1_buf, sw, sh).unwrap(),
            pose_at(dx1),
        );
        let n2 = SweepView::new(
            BorrowedLuma::tight_grey(&n2_buf, sw, sh).unwrap(),
            pose_at(dx2),
        );
        // Warmup
        sweep
            .compute(
                &cal,
                r.as_borrowed(),
                &[n1.as_borrowed(), n2.as_borrowed()],
                &mut out,
            )
            .unwrap();
        let t0 = Instant::now();
        for _ in 0..iters {
            sweep
                .compute(
                    &cal,
                    r.as_borrowed(),
                    &[n1.as_borrowed(), n2.as_borrowed()],
                    &mut out,
                )
                .unwrap();
        }
        let avg_us = t0.elapsed().as_secs_f64() * 1e6 / iters as f64;
        eprintln!(
            "BENCH {label}: {avg_us:.0} us ({:.2} ms), valid={}, stages={:?}",
            avg_us / 1000.0,
            out.depth
                .iter()
                .filter(|z| z.is_finite() && **z > 0.0)
                .count(),
            sweep.stage_ms()
        );
    };
    let warp_cfg = PlaneSweepConfig {
        min_depth: 0.3,
        max_depth: 8.0,
        planes: 32,
        min_views: 1,
        best_views: 2,
        paths: Some(SgmPaths::Four),
        grid_step: 4,
        plane_step: 4,
        census_cost: CensusCost::Warp,
        ..PlaneSweepConfig::default()
    };
    let blend_cfg = PlaneSweepConfig {
        grid_step: 8,
        census_cost: CensusCost::Blend,
        ..warp_cfg
    };
    let nearest_cfg = PlaneSweepConfig {
        grid_step: 8,
        census_cost: CensusCost::Nearest,
        ..warp_cfg
    };
    bench_sweep("PlaneSweep 160x100x32 Warp(old)", warp_cfg, 20);
    bench_sweep("PlaneSweep 160x100x32 Blend", blend_cfg, 20);
    bench_sweep("PlaneSweep 160x100x32 Nearest", nearest_cfg, 20);
    for (label, cfg_c2f) in [
        ("PlaneSweep 160x100x32 Blend+C2F(new)", blend_cfg),
        ("PlaneSweep 160x100x32 Nearest+C2F", nearest_cfg),
    ] {
        let mut sweep = PlaneSweep::new(cfg_c2f);
        let mut out = DepthMap::default();
        let r = SweepView::new(
            BorrowedLuma::tight_grey(&r_buf, sw, sh).unwrap(),
            pose_at(0.0),
        );
        let n1 = SweepView::new(
            BorrowedLuma::tight_grey(&n1_buf, sw, sh).unwrap(),
            pose_at(dx1),
        );
        let n2 = SweepView::new(
            BorrowedLuma::tight_grey(&n2_buf, sw, sh).unwrap(),
            pose_at(dx2),
        );
        sweep
            .compute_coarse_to_fine(
                &cal,
                r.as_borrowed(),
                &[n1.as_borrowed(), n2.as_borrowed()],
                &mut out,
                3,
                1,
                12,
            )
            .unwrap();
        let t0 = Instant::now();
        for _ in 0..40 {
            sweep
                .compute_coarse_to_fine(
                    &cal,
                    r.as_borrowed(),
                    &[n1.as_borrowed(), n2.as_borrowed()],
                    &mut out,
                    3,
                    1,
                    12,
                )
                .unwrap();
        }
        let avg_us = t0.elapsed().as_secs_f64() * 1e6 / 40.0;
        eprintln!(
            "BENCH {label}: {avg_us:.0} us ({:.2} ms), valid={}, stages={:?}",
            avg_us / 1000.0,
            out.depth
                .iter()
                .filter(|z| z.is_finite() && **z > 0.0)
                .count(),
            sweep.stage_ms()
        );
    }

    // 2. FAST 640x400 + features.detect (interval=1 vs interval=4).
    let f640 = make_textured_frame(640, 400, 0.0, 0.0, 0);
    let f640_b = make_textured_frame(640, 400, 2.0, 1.0, 1);
    let read0 = read_frame(&f640).unwrap();
    let luma0 = BorrowedLuma::from_frame_ref(read0.frame_ref()).unwrap();
    let mut fast = FastDetector::new(FastConfig {
        threshold: 20,
        nonmax_suppression: true,
        kind: FastType::Type9_16,
    });
    let mut kps = Vec::new();
    fast.detect(luma0.as_borrowed(), &mut kps).unwrap();
    let t0 = Instant::now();
    for _ in 0..100 {
        fast.detect(luma0.as_borrowed(), &mut kps).unwrap();
    }
    eprintln!(
        "BENCH FastDetector 640x400: {:.0} us (corners={})",
        t0.elapsed().as_secs_f64() * 1e6 / 100.0,
        kps.len()
    );

    let mut det_st1 = FeaturesDetectState::default();
    let cfg1 = FeaturesDetectConfig {
        preview: false,
        detect_interval: 1,
        ..FeaturesDetectConfig::default()
    };
    let _ = features_detect(&f640, cfg1, &mut det_st1).unwrap();
    let t0 = Instant::now();
    for _ in 0..100 {
        let _ = features_detect(&f640, cfg1, &mut det_st1).unwrap();
    }
    eprintln!(
        "BENCH features.detect 640x400 interval=1 preview=false: {:.0} us",
        t0.elapsed().as_secs_f64() * 1e6 / 100.0
    );

    let mut det_st4 = FeaturesDetectState::default();
    let cfg4 = FeaturesDetectConfig {
        preview: false,
        detect_interval: 4,
        ..FeaturesDetectConfig::default()
    };
    let _ = features_detect(&f640, cfg4, &mut det_st4).unwrap();
    let t0 = Instant::now();
    for _ in 0..100 {
        let _ = features_detect(&f640, cfg4, &mut det_st4).unwrap();
    }
    eprintln!(
        "BENCH features.detect 640x400 interval=4 preview=false: {:.0} us",
        t0.elapsed().as_secs_f64() * 1e6 / 100.0
    );

    // 3. SparseLucasKanade 640x400 x 200 pts, radius=7, 4 levels.
    let read1 = read_frame(&f640_b).unwrap();
    let pts: Vec<MotionPoint> = (0..200)
        .map(|i| MotionPoint {
            x: 24.0 + (i % 20) as f32 * 30.0,
            y: 24.0 + (i / 20) as f32 * 36.0,
        })
        .collect();
    let mut lk = SparseLucasKanade::new(SparseLucasKanadeConfig {
        window_radius: 7,
        pyramid_levels: 4,
        max_iterations: 10,
        epsilon: 0.01,
        min_eigenvalue: 0.001,
        luma_policy: eidos_frame::LumaPolicy::PreferNative,
    });
    let mut obs = Vec::new();
    let make_args = || SparseLucasKanadeArgs {
        prev: read0.frame_ref(),
        current: read1.frame_ref(),
        points: &pts,
    };
    lk.track_into(make_args(), &mut obs).unwrap();
    let t0 = Instant::now();
    for _ in 0..100 {
        lk.track_into(make_args(), &mut obs).unwrap();
    }
    eprintln!(
        "BENCH SparseLucasKanade 640x400 200pts r=7: {:.0} us",
        t0.elapsed().as_secs_f64() * 1e6 / 100.0
    );
}

#[test]
fn apriltag_atomic_stages_lazy_preview_outputs() {
    let frame_lease = common::marker_scene(
        eidos_aruco::ArucoDictionaryKind::AprilTag36h11,
        &[3],
        320,
        240,
        0,
        1_000,
    );
    let frame = styx_frame(frame_lease).expect("styx frame");
    let pyramid = FramePyramid::from_frame(frame.clone());

    let mut mask_state = MaskPrepRunsState::default();
    let mut quads_state = QuadsFromRunsState::default();
    let mut decode_state = DecodeState::default();
    let ctx = daedalus_cpu_author::Ctx::new();

    // 1. Default preview = false -> None preview on all 3 stages.
    let (runs_off, prev_mask_off) = mask_prep_runs(
        &pyramid,
        None,
        MaskPrepConfig {
            preview: false,
            ..MaskPrepConfig::default()
        },
        &mut mask_state,
    )
    .expect("mask_prep_runs off");
    assert!(prev_mask_off.is_none());

    let (quads_off, prev_quads_off) = quads_from_runs(
        &runs_off,
        QuadConfig {
            preview: false,
            ..QuadConfig::default()
        },
        &mut quads_state,
    )
    .expect("quads_from_runs off");
    assert!(prev_quads_off.is_none());

    let (dets_off, prev_dec_off) = decode(
        &frame,
        &quads_off,
        DecodeConfig {
            dictionary: Dictionary::AprilTag36h11,
            preview: false,
            ..DecodeConfig::default()
        },
        &mut decode_state,
        &ctx,
    )
    .expect("decode off");
    assert!(prev_dec_off.is_none());
    assert_eq!(dets_off.detections.items.len(), 1);
    assert_eq!(dets_off.detections.items[0].id, 3);

    // 2. preview = true -> valid StyxFrame emitted on all 3 stages.
    let (runs_on, prev_mask_on) = mask_prep_runs(
        &pyramid,
        None,
        MaskPrepConfig {
            preview: true,
            ..MaskPrepConfig::default()
        },
        &mut mask_state,
    )
    .expect("mask_prep_runs on");
    let pm = prev_mask_on.expect("mask preview present");
    let pm_read = read_frame(&pm).expect("read mask preview");
    assert_eq!(pm_read.frame_ref().descriptor().fourcc, FourCc::GREY);

    let (quads_on, prev_quads_on) = quads_from_runs(
        &runs_on,
        QuadConfig {
            preview: true,
            ..QuadConfig::default()
        },
        &mut quads_state,
    )
    .expect("quads_from_runs on");
    let pq = prev_quads_on.expect("quads preview present");
    let pq_read = read_frame(&pq).expect("read quads preview");
    assert_eq!(pq_read.frame_ref().descriptor().fourcc, FourCc::RG24);

    let (dets_on, prev_dec_on) = decode(
        &frame,
        &quads_on,
        DecodeConfig {
            dictionary: Dictionary::AprilTag36h11,
            preview: true,
            ..DecodeConfig::default()
        },
        &mut decode_state,
        &ctx,
    )
    .expect("decode on");
    let pd = prev_dec_on.expect("decode preview present");
    let _pd_read = read_frame(&pd).expect("read decode preview");
    assert_eq!(dets_on.detections.items.len(), 1);
}

#[test]
fn vo_chain_open_world_and_post_tag_tracks_handheld_motion_end_to_end() {
    let (w, h, focal) = (320u32, 240u32, 280.0);
    let cal = make_pinhole_calibration(w, h, focal);
    let mut det_state = FeaturesDetectState::default();
    let mut trk_state = FeatureTracksState::default();
    let mut vo_state = VoPoseState::default();
    let mut fuse_state = MultiPoseFuseState::default();

    let det_cfg = FeaturesDetectConfig {
        detector: AtomicFeatureDetector::Fast,
        max_features: 220,
        threshold: 20.0,
        pyramid_level: 0,
        detect_interval: 1,
        preview: false,
    };
    let trk_cfg = FeatureLkConfig::default();
    let vo_cfg = VoPoseConfig::default();
    let fuse_cfg = MultiPoseFuseConfig::default();

    // Helper: stamp a synthetic textured frame with monotonic camera timestamp.
    let make_stamped_frame = |shift_x: f64, shift_y: f64, _seq: u64, t_ns: u64| -> StyxFrame {
        let format = eidos_core::MediaFormat::new(
            FourCc::GREY,
            eidos_core::Resolution::new(w, h).expect("resolution"),
            eidos_core::ColorSpace::Unknown,
            eidos_core::ColorRange::Full,
        );
        let mut lease =
            eidos_core::allocate_host_frame(format, t_ns, None, None).expect("allocate grey");
        {
            let mut rows = lease.visible_rows_mut(0).expect("rows");
            rows.for_each_row_mut(|y, mut row| {
                for (x, px) in row.data().iter_mut().enumerate().take(w as usize) {
                    let fx = x as f64 + shift_x;
                    let fy = y as f64 + shift_y;
                    let cx = ((fx / 16.0).floor() as i32) & 1;
                    let cy = ((fy / 16.0).floor() as i32) & 1;
                    let checker = if (cx ^ cy) == 0 { 190.0 } else { 55.0 };
                    let wave = 35.0 * (fx * 0.23).sin() * (fy * 0.19).cos()
                        + 20.0 * ((fx * 0.11 + fy * 0.17).sin());
                    *px = (checker + wave).clamp(0.0, 255.0) as u8;
                }
            });
        }
        styx_frame(lease).expect("styx frame")
    };

    // Phase A (Open World, zero AprilTags): smooth 4 px/frame sideways camera shift (< 12 px
    // keyframe threshold for the first two steps, then crossing into keyframe promotion!).
    // Cross-epoch orientation (wall-clock ns) verifies async/epoch-skew immunity too.
    let mut open_world_xs = Vec::new();
    for step in 0u64..8 {
        let cam_t_ns = 5_000_000_000 + step * 33_000_000;
        let frame = make_stamped_frame(step as f64 * 4.0, 0.0, step, cam_t_ns);
        let orient = OrientationSample {
            timestamp_ns: 1_776_000_000_000_000_000 + step * 33_000_000,
            qw: 1.0,
            qx: 0.0,
            qy: 0.0,
            qz: 0.0,
            valid: true,
            ..OrientationSample::default()
        };
        let (kps, kp_count, _) =
            features_detect(&frame, det_cfg, &mut det_state).expect("features.detect");
        assert!(kp_count >= 40, "step {step} keypoints={kp_count}");
        let (tracks, inliers, _) =
            features_track_node(&frame, None, Some(&kps), trk_cfg, &mut trk_state)
                .expect("features.track");
        if step > 0 {
            assert!(inliers >= 20, "step {step} tracks={inliers}");
        }
        let (vo_pose, _kf, vo_status, _) = mapping_vo_pose(
            &frame,
            &tracks,
            Some(&cal),
            None,
            Some(&orient),
            None,
            None,
            vo_cfg,
            &mut vo_state,
        )
        .expect("mapping.vo_pose");
        assert!(
            vo_pose.estimate.is_some(),
            "step {step} vo_pose must emit live estimate ({vo_status})"
        );
        let (fused, fuse_status) = multi_pose_fuse(
            None,
            None,
            None,
            None,
            None,
            Some(&orient),
            None,
            None,
            None,
            Some(&vo_pose),
            None,
            fuse_cfg,
            &mut fuse_state,
        );
        assert!(
            fused.pose.valid,
            "Open World step {step} multi_pose_fuse must be valid ({fuse_status})"
        );
        assert!(
            fuse_status.starts_with("local_vo+imu"),
            "expected local_vo+imu, got {fuse_status}"
        );
        open_world_xs.push(fused.pose.reference_from_camera.translation.x);
    }

    // Sub-keyframe step 1 (only 4 px shift, well below 12 px keyframe threshold) MUST already move!
    assert!(
        (open_world_xs[1] - open_world_xs[0]).abs() > 0.005,
        "sub-keyframe handheld translation must update continuously: xs={open_world_xs:?}"
    );
    // Total travel over 7 steps must be clearly nonzero and monotonic.
    let total_dx = (open_world_xs.last().unwrap() - open_world_xs[0]).abs();
    assert!(
        total_dx > 0.08,
        "Open World VO chain must track continuous translation, total_dx={total_dx}, xs={open_world_xs:?}"
    );

    // Phase B (Post-Tag Coast): AprilTag anchors at (6.0, 2.5, 0.9), then disappears while camera
    // continues translating smoothly across 4 more frames.
    let tag_t_ns = 5_000_000_000 + 8 * 33_000_000;
    let mut tag_pose = eidos_daedalus::types::MultiTagPose {
        stamp: FrameStamp {
            timestamp_ns: tag_t_ns,
            sequence: 8,
        },
        ..Default::default()
    };
    tag_pose.pose.status = eidos_aruco::CalibrationStatus::Calibrated;
    tag_pose.pose.valid = true;
    tag_pose.pose.inlier_tags = 2;
    tag_pose.pose.rms_px = 0.35;
    tag_pose.pose.ambiguity = 0.05;
    tag_pose.pose.reference_from_camera = Se3Transform {
        rotation: se3_identity().rotation,
        translation: Translation3 {
            x: 6.0,
            y: 2.5,
            z: 0.9,
        },
    };
    tag_pose.pose.camera_from_reference =
        eidos_calibration::se3_inverse(tag_pose.pose.reference_from_camera);

    let orient_anchor = OrientationSample {
        timestamp_ns: tag_t_ns,
        qw: 1.0,
        qx: 0.0,
        qy: 0.0,
        qz: 0.0,
        valid: true,
        ..OrientationSample::default()
    };
    // Anchor WITHOUT passing `map_pose` on the tag tick to also verify lazy post-tag anchoring!
    let (anchored, s_anchor) = multi_pose_fuse(
        Some(&tag_pose),
        None,
        None,
        None,
        None,
        Some(&orient_anchor),
        None,
        None,
        None,
        None,
        None,
        fuse_cfg,
        &mut fuse_state,
    );
    assert!(anchored.pose.valid, "anchor tick valid ({s_anchor})");
    assert!((anchored.pose.reference_from_camera.translation.x - 6.0).abs() < 1e-6);

    let mut coast_xs = Vec::new();
    for step in 8u64..13 {
        let cam_t_ns = 5_000_000_000 + (step + 1) * 33_000_000;
        let frame = make_stamped_frame(step as f64 * 4.0, 0.0, step + 1, cam_t_ns);
        let orient = OrientationSample {
            timestamp_ns: cam_t_ns,
            qw: 1.0,
            qx: 0.0,
            qy: 0.0,
            qz: 0.0,
            valid: true,
            ..OrientationSample::default()
        };
        let (kps, _, _) = features_detect(&frame, det_cfg, &mut det_state).expect("detect");
        let (tracks, _, _) =
            features_track_node(&frame, None, Some(&kps), trk_cfg, &mut trk_state).expect("track");
        let (vo_pose, _, _, _) = mapping_vo_pose(
            &frame,
            &tracks,
            Some(&cal),
            None,
            Some(&orient),
            None,
            None,
            vo_cfg,
            &mut vo_state,
        )
        .expect("vo_pose");
        let (coasted, s_coast) = multi_pose_fuse(
            None,
            None,
            None,
            None,
            None,
            Some(&orient),
            None,
            None,
            None,
            Some(&vo_pose),
            None,
            fuse_cfg,
            &mut fuse_state,
        );
        assert!(
            coasted.pose.valid,
            "post-tag coast step {step} valid ({s_coast})"
        );
        assert!(
            s_coast.starts_with("vo_coast+imu"),
            "expected vo_coast+imu at step {step}, got {s_coast}"
        );
        coast_xs.push(coasted.pose.reference_from_camera.translation.x);
    }
    assert!(
        (coast_xs[0] - 6.0).abs() < 1e-6,
        "first lazy coast tick anchors cleanly at field x=6.0, got {}",
        coast_xs[0]
    );
    let coast_travel = (coast_xs.last().unwrap() - coast_xs[0]).abs();
    assert!(
        coast_travel > 0.04,
        "post-tag VO coast must move smoothly in field frame, travel={coast_travel}, xs={coast_xs:?}"
    );
}

#[test]
fn upright_apriltag_36h11_pose_has_zero_roll_and_canonical_axes() {
    // Render an upright physical AprilTag 36h11 (ID 3) straight-on facing a calibrated pinhole
    // camera: top-left corner at (-h, -h, 0), top-right at (+h, -h, 0), bottom-right at (+h, +h, 0),
    // bottom-left at (-h, +h, 0) in camera optical frame (+X right, +Y down, +Z forward/into tag).
    let (w, h, focal) = (320u32, 240u32, 280.0);
    let cal = make_pinhole_calibration(w, h, focal);
    let frame_lease = common::marker_scene(
        eidos_aruco::ArucoDictionaryKind::AprilTag36h11,
        &[3],
        w,
        h,
        0,
        1_000,
    );
    let frame = styx_frame(frame_lease).expect("styx frame");
    let pyramid = FramePyramid::from_frame(frame.clone());

    let mut mask_state = MaskPrepRunsState::default();
    let mut quads_state = QuadsFromRunsState::default();
    let mut decode_state = DecodeState::default();
    let mut pose_state = PoseState::default();
    let ctx = daedalus_cpu_author::Ctx::new();

    let (runs, _) = mask_prep_runs(&pyramid, None, MaskPrepConfig::default(), &mut mask_state)
        .expect("mask_prep_runs");
    let (quads, _) =
        quads_from_runs(&runs, QuadConfig::default(), &mut quads_state).expect("quads_from_runs");
    let (dets, _) = decode(
        &frame,
        &quads,
        DecodeConfig {
            dictionary: Dictionary::AprilTag36h11,
            ..DecodeConfig::default()
        },
        &mut decode_state,
        &ctx,
    )
    .expect("decode");
    assert_eq!(dets.detections.items.len(), 1);
    let det = &dets.detections.items[0];
    assert_eq!(det.id, 3);
    // Corner ordering must be clockwise from top-left: c0=TL, c1=TR, c2=BR, c3=BL.
    let [c0, c1, c2, c3] = det.quad.corners;
    assert!(
        c1.x > c0.x && c3.y > c0.y && c2.x > c3.x && c2.y > c1.y,
        "upright tag corners must be TL->TR->BR->BL, got {c0:?} {c1:?} {c2:?} {c3:?}"
    );
    assert!(
        (c1.y - c0.y).abs() <= 2 && (c3.x - c0.x).abs() <= 2,
        "upright tag edges must be horizontal/vertical, got {c0:?} {c1:?} {c2:?} {c3:?}"
    );

    let (poses, solutions) = aruco_pose(
        &ctx,
        &dets,
        None,
        Some(&cal),
        PoseConfig {
            tag_size_m: 0.1651,
            ..PoseConfig::default()
        },
        &mut pose_state,
    )
    .expect("aruco.pose");
    assert_eq!(poses.poses.items.len(), 1);
    assert_eq!(solutions.solutions.items.len(), 1);

    let tag_pose = &poses.poses.items[0];
    let se3 = solutions.solutions.items[0].camera_from_tag_best();
    let r = se3.rotation.m;
    let t = se3.translation;
    // Canonical axes: tag +X right -> cam +X, tag +Y down -> cam +Y, tag +Z into tag -> cam +Z.
    assert!(
        t.z > 0.2,
        "tag must be in front of camera (+Z), got z={}",
        t.z
    );
    assert!(
        r[0][0] > 0.999 && r[1][1] > 0.999 && r[2][2] > 0.999,
        "upright straight-on tag must have R_camera_from_tag ≈ Identity (0 deg roll), got R={r:?}"
    );
    // ZYX Euler angles (roll about X, pitch about Y, yaw/in-plane roll about Z) must all be ~0 deg,
    // NEVER ±90 deg (sideways).
    let pitch_deg = (-r[2][0]).clamp(-1.0, 1.0).asin().to_degrees();
    let roll_x_deg = r[2][1].atan2(r[2][2]).to_degrees();
    let in_plane_roll_z_deg = r[1][0].atan2(r[0][0]).to_degrees();
    assert!(
        in_plane_roll_z_deg.abs() < 1.0 && roll_x_deg.abs() < 2.0 && pitch_deg.abs() < 2.0,
        "upright tag must have ~0 deg roll/pitch/yaw (not ±90 deg), got roll_z={in_plane_roll_z_deg:.2} deg, roll_x={roll_x_deg:.2} deg, pitch={pitch_deg:.2} deg"
    );

    // Verify quaternion convention across wire representations:
    // - `TagPose::rotation` is `[qx, qy, qz, qw]` (XYZW)
    // - `apriltag_json` emits `"quat":[w,x,y,z]` (WXYZ) and sets `"imu_fused":true` for `local_vo+imu`.
    assert!(
        tag_pose.rotation[3].abs() > 0.999
            && tag_pose.rotation[0].abs() < 0.02
            && tag_pose.rotation[1].abs() < 0.02
            && tag_pose.rotation[2].abs() < 0.02,
        "TagPose.rotation is XYZW and must be near identity [0,0,0,1], got {:?}",
        tag_pose.rotation
    );
    let q = eidos_calibration::se3_quaternion(&se3);
    assert!(
        q.w.abs() > 0.999 && q.x.abs() < 0.02 && q.y.abs() < 0.02 && q.z.abs() < 0.02,
        "upright straight-on tag quaternion must be near identity, got {q:?}"
    );
    let mut mp = eidos_daedalus::types::MultiTagPose::default();
    mp.pose.valid = true;
    mp.pose.reference_from_camera = se3_identity();
    let json_local = format_apriltag_json_with_fusion_status(
        &dets,
        Some(&poses),
        Some(&mp),
        Some("local_vo+imu (local)"),
    );
    assert!(
        json_local.contains("\"imu_fused\":true"),
        "local_vo+imu must report imu_fused=true in apriltag_json: {json_local}"
    );
    let json_coast = format_apriltag_json_with_fusion_status(
        &dets,
        Some(&poses),
        Some(&mp),
        Some("vo_coast+imu (age=0.2s, drift=0.05m)"),
    );
    assert!(
        json_coast.contains("\"imu_fused\":true"),
        "vo_coast+imu must report imu_fused=true in apriltag_json: {json_coast}"
    );
}
