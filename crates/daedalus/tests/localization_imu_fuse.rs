//! End-to-end, physics/math, wire-compatibility, and steady-state zero-allocation
//! tests for `eidos:localization.imu_fuse` and the `fusion_status` extension on
//! `eidos:export.apriltag_json`.

mod common;

use std::f64::consts::PI;
use std::sync::Arc;

use common::alloc::{CountingAllocator, allocations_during, exclusive};
use common::{TestGraph, compile, registry};
use daedalus::layers::graph::Lit;
use daedalus_types::{Typed, WireForm};
use daedalus_wire::codec::Writer;
use daedalus_wire::{Schema, WireType, decode_placed, encode_bare};
use eidos_calibration::{
    CalibrationStatus, MultiTagPose as InnerMultiTagPose, MultiTagTagPose, PoseCandidate,
    RotationMatrix3, Se3Transform, SquarePoseSolution, Translation3, se3_compose, se3_identity,
    se3_inverse, se3_quaternion,
};
use eidos_daedalus::aruco::{
    format_apriltag_json, format_apriltag_json_with_camera_pose,
    format_apriltag_json_with_fusion_status,
};
use eidos_daedalus::ids;
use eidos_daedalus::localization::{
    ImuFuseConfig, ImuFuseState, ImuSample, MultiPoseFuseConfig, MultiPoseFuseState,
    OrientationSample, STATUS_IMU_COAST, STATUS_STANDBY, STATUS_VISION, STATUS_VISION_IMU,
    imu_fuse, multi_pose_fuse,
};
use eidos_daedalus::types::{Detections, FrameStamp, MultiTagPose};

#[global_allocator]
static GLOBAL: CountingAllocator = CountingAllocator;

fn euler_to_quat(roll: f64, pitch: f64, yaw: f64) -> [f64; 4] {
    let (sr, cr) = (0.5 * roll).sin_cos();
    let (sp, cp) = (0.5 * pitch).sin_cos();
    let (sy, cy) = (0.5 * yaw).sin_cos();
    [
        cr * cp * cy + sr * sp * sy,
        sr * cp * cy - cr * sp * sy,
        cr * sp * cy + sr * cp * sy,
        cr * cp * sy - sr * sp * cy,
    ]
}

fn quat_to_rot(q: [f64; 4]) -> RotationMatrix3 {
    let [w, x, y, z] = q;
    RotationMatrix3 {
        m: [
            [
                1.0 - 2.0 * (y * y + z * z),
                2.0 * (x * y - w * z),
                2.0 * (x * z + w * y),
            ],
            [
                2.0 * (x * y + w * z),
                1.0 - 2.0 * (x * x + z * z),
                2.0 * (y * z - w * x),
            ],
            [
                2.0 * (x * z - w * y),
                2.0 * (y * z + w * x),
                1.0 - 2.0 * (x * x + y * y),
            ],
        ],
    }
}

fn se3_from_euler(roll: f64, pitch: f64, yaw: f64, t: [f64; 3]) -> Se3Transform {
    Se3Transform {
        rotation: quat_to_rot(euler_to_quat(roll, pitch, yaw)),
        translation: Translation3 {
            x: t[0],
            y: t[1],
            z: t[2],
        },
    }
}

fn yaw_of_se3(se3: &Se3Transform) -> f64 {
    let q = se3_quaternion(se3);
    let siny = 2.0 * (q.w * q.z + q.x * q.y);
    let cosy = 1.0 - 2.0 * (q.y * q.y + q.z * q.z);
    siny.atan2(cosy)
}

fn wrap_pi(mut a: f64) -> f64 {
    while a > PI {
        a -= 2.0 * PI;
    }
    while a <= -PI {
        a += 2.0 * PI;
    }
    a
}

fn orient(timestamp_ns: u64, roll: f64, pitch: f64, yaw: f64) -> OrientationSample {
    let q = euler_to_quat(roll, pitch, yaw);
    OrientationSample {
        timestamp_ns,
        qw: q[0],
        qx: q[1],
        qy: q[2],
        qz: q[3],
        roll,
        pitch,
        yaw,
        valid: true,
    }
}

fn make_tag(id: u32) -> MultiTagTagPose {
    MultiTagTagPose {
        id,
        single: SquarePoseSolution {
            best: PoseCandidate {
                camera_from_object: se3_identity(),
                rms_px: 0.4,
            },
            alternative: None,
            ambiguity: 0.1,
        },
        camera_from_tag: se3_identity(),
        rms_px: 0.4,
        inlier: true,
    }
}

fn visual_pose(
    timestamp_ns: u64,
    roll: f64,
    pitch: f64,
    yaw: f64,
    t: [f64; 3],
    inlier_tags: u32,
    with_rig: bool,
) -> MultiTagPose {
    let se3 = se3_from_euler(roll, pitch, yaw, t);
    let rig_from_cam = se3_from_euler(0.0, 0.0, 0.0, [0.15, 0.0, 0.25]);
    let (reference_from_rig, reference_from_camera) = if with_rig {
        (Some(se3), se3_compose(se3, rig_from_cam))
    } else {
        (None, se3)
    };
    let tags = (0..inlier_tags).map(|i| make_tag(i + 1)).collect();
    MultiTagPose {
        stamp: FrameStamp {
            timestamp_ns,
            sequence: timestamp_ns / 16_000_000,
        },
        pose: InnerMultiTagPose {
            status: CalibrationStatus::Calibrated,
            valid: true,
            camera_from_reference: se3_inverse(reference_from_camera),
            reference_from_camera,
            reference_from_rig,
            rms_px: 0.35,
            inlier_tags,
            ambiguity: 0.12,
            unknown_tags: 0,
            unsolved_tags: 0,
            tags,
        },
        covariance: None,
        corners: Default::default(),
    }
}

fn invalid_pose(timestamp_ns: u64) -> MultiTagPose {
    MultiTagPose {
        stamp: FrameStamp {
            timestamp_ns,
            sequence: timestamp_ns / 16_000_000,
        },
        pose: InnerMultiTagPose {
            status: CalibrationStatus::Calibrated,
            valid: false,
            ..InnerMultiTagPose::default()
        },
        covariance: None,
        corners: Default::default(),
    }
}

#[test]
fn lemnos_types_have_exact_canonical_keys_and_wire_form_round_trip() {
    let _exclusive = exclusive();
    assert_eq!(ImuSample::KEY.as_str(), "lemnos:imu_sample");
    assert_eq!(OrientationSample::KEY.as_str(), "lemnos:orientation");

    fn check_wire<T: Typed + WireForm + PartialEq + std::fmt::Debug>(sample: &T) {
        let ty = WireType::from_expr(&T::EXPR);
        let schema = Schema::new();
        let mut buf = vec![0u8; sample.cell_len()];
        let written = sample.write_cell(&mut buf);
        assert_eq!(written, buf.len());
        let decoded = decode_placed(&ty, &buf, &schema).expect("structured codec decodes form");
        let mut writer = Writer::new();
        encode_bare(&ty, &decoded, &schema, &mut writer).expect("structured codec encodes form");
        assert_eq!(writer.buf, buf, "WireForm bytes must match TypeExpr codec");
        let back = T::read_cell(&writer.buf).expect("WireForm reads codec bytes");
        assert_eq!(&back, sample);
    }

    check_wire(&ImuSample {
        timestamp_ns: 123_456_789,
        ax: 0.12,
        ay: -0.34,
        az: 9.81,
        gx: 0.01,
        gy: -0.02,
        gz: 0.5,
        temp_c: 34.5,
        valid: true,
    });
    check_wire(&orient(987_654_321, 0.1, -0.05, 1.25));
}

#[test]
fn flip_rejection_blocks_single_tag_tilt_spike_but_accepts_multi_tag_and_disabled() {
    let _exclusive = exclusive();
    let cfg = ImuFuseConfig::default();
    let mut state = ImuFuseState::default();

    // Level IMU orientation.
    let level = orient(100_000_000, 0.0, 0.0, 0.4);
    // Flipped single-tag visual pose (45 deg roll disagreement > 20 deg threshold).
    let flipped_single = visual_pose(
        100_000_000,
        45.0_f64.to_radians(),
        0.0,
        1.0,
        [2.0, 1.0, 0.5],
        1,
        true,
    );
    let (out, status) = imu_fuse(Some(&flipped_single), None, Some(&level), cfg, &mut state);
    assert!(!out.pose.valid, "flipped single-tag pose must be rejected");
    assert_eq!(status.as_str(), STATUS_STANDBY);

    // Same flip with raw accelerometer gravity only (no OrientationSample), in SI m/s^2.
    let level_accel = ImuSample {
        timestamp_ns: 110_000_000,
        ax: 0.0,
        ay: 0.0,
        az: 9.81,
        valid: true,
        ..ImuSample::default()
    };
    let (out_accel, status_accel) = imu_fuse(
        Some(&flipped_single),
        Some(&level_accel),
        None,
        cfg,
        &mut state,
    );
    assert!(!out_accel.pose.valid, "gravity flip check must reject");
    assert_eq!(status_accel.as_str(), STATUS_STANDBY);

    // Multi-tag pose (2+ inliers) is trusted even with large tilt difference.
    let multi = visual_pose(
        120_000_000,
        35.0_f64.to_radians(),
        0.0,
        1.0,
        [2.0, 1.0, 0.5],
        2,
        true,
    );
    let (out_multi, status_multi) = imu_fuse(Some(&multi), None, Some(&level), cfg, &mut state);
    assert!(out_multi.pose.valid);
    assert_eq!(status_multi.as_str(), STATUS_VISION_IMU);

    // Disabling `reject_flips` accepts the single-tag flipped pose.
    let mut state_no_reject = ImuFuseState::default();
    let cfg_allow = ImuFuseConfig {
        reject_flips: false,
        ..cfg
    };
    let (out_allow, status_allow) = imu_fuse(
        Some(&flipped_single),
        None,
        Some(&level),
        cfg_allow,
        &mut state_no_reject,
    );
    assert!(out_allow.pose.valid);
    assert_eq!(status_allow.as_str(), STATUS_VISION_IMU);
}

#[test]
fn yaw_aligned_fusion_smoothing_and_occlusion_coasting_then_standby() {
    let _exclusive = exclusive();
    let cfg = ImuFuseConfig {
        max_coast_ms: 500,
        max_tilt_err_deg: 20.0,
        rot_alpha: 0.25,
        pos_alpha: 0.35,
        reject_flips: true,
    };
    let mut state = ImuFuseState::default();

    // Arbitrary IMU heading (-110 deg) while robot field heading is +170 deg (wraps across +/-180).
    let imu_yaw_0 = -110.0_f64.to_radians();
    let field_yaw_0 = 170.0_f64.to_radians();
    let o0 = orient(1_000_000_000, 0.02, -0.01, imu_yaw_0);
    let v0 = visual_pose(
        1_000_000_000,
        0.02,
        -0.01,
        field_yaw_0,
        [3.0, 2.0, 0.5],
        2,
        true,
    );
    let (f0, s0) = imu_fuse(Some(&v0), None, Some(&o0), cfg, &mut state);
    assert_eq!(s0.as_str(), STATUS_VISION_IMU);
    assert!(f0.pose.valid);
    let rig0 = f0.pose.reference_from_rig.expect("rig preserved");
    // First lock snaps translation immediately (zero startup lag).
    assert!((rig0.translation.x - 3.0).abs() < 1e-9);
    assert!((rig0.translation.y - 2.0).abs() < 1e-9);
    assert!(wrap_pi(yaw_of_se3(&rig0) - field_yaw_0).abs() < 1e-6);

    // Second visual fix steps translation by +1.0 m in X -> EMA moves by pos_alpha = 0.35 m.
    let o1 = orient(1_020_000_000, 0.02, -0.01, imu_yaw_0);
    let v1 = visual_pose(
        1_020_000_000,
        0.02,
        -0.01,
        field_yaw_0,
        [4.0, 2.0, 0.5],
        2,
        true,
    );
    let (f1, s1) = imu_fuse(Some(&v1), None, Some(&o1), cfg, &mut state);
    assert_eq!(s1.as_str(), STATUS_VISION_IMU);
    let rig1 = f1.pose.reference_from_rig.unwrap();
    assert!(
        (rig1.translation.x - 3.35).abs() < 1e-9,
        "expected EMA 3.35, got {}",
        rig1.translation.x
    );

    // Occlusion at +200 ms: visual drops out, IMU rotates +30 deg in yaw -> should coast.
    let o_coast = orient(
        1_220_000_000,
        0.02,
        -0.01,
        imu_yaw_0 + 30.0_f64.to_radians(),
    );
    let v_lost = invalid_pose(1_220_000_000);
    let (fc, sc) = imu_fuse(Some(&v_lost), None, Some(&o_coast), cfg, &mut state);
    assert_eq!(sc.as_str(), STATUS_IMU_COAST);
    assert!(fc.pose.valid);
    assert_eq!(fc.pose.inlier_tags, 0);
    assert!(fc.pose.tags.is_empty());
    let rig_c = fc.pose.reference_from_rig.unwrap();
    // Translation held strictly fixed (never fabricated).
    assert!((rig_c.translation.x - 3.35).abs() < 1e-9);
    assert!((rig_c.translation.y - 2.0).abs() < 1e-9);
    // Field yaw advanced by +30 deg across the +/-180 deg boundary (170 + 30 = -160 deg).
    let expected_yaw = wrap_pi(field_yaw_0 + 30.0_f64.to_radians());
    assert!(
        wrap_pi(yaw_of_se3(&rig_c) - expected_yaw).abs() < 1e-3,
        "expected coast yaw {:.3} rad, got {:.3} rad",
        expected_yaw,
        yaw_of_se3(&rig_c)
    );

    // Occlusion exceeds max_coast_ms (500 ms -> at +550 ms elapsed) -> standby!
    let o_expired = orient(
        1_570_000_000,
        0.02,
        -0.01,
        imu_yaw_0 + 40.0_f64.to_radians(),
    );
    let (fe, se) = imu_fuse(None, None, Some(&o_expired), cfg, &mut state);
    assert_eq!(se.as_str(), STATUS_STANDBY);
    assert!(!fe.pose.valid);
}

#[test]
fn raw_imu_gyro_coasting_and_vision_only_mode() {
    let _exclusive = exclusive();
    let cfg = ImuFuseConfig::default();
    let mut state = ImuFuseState::default();

    // Vision-only mode when no IMU/orientation is supplied.
    let v0 = visual_pose(100_000_000, 0.0, 0.0, 0.0, [1.5, -0.5, 0.3], 1, false);
    let (fv, sv) = imu_fuse(Some(&v0), None, None, cfg, &mut state);
    assert_eq!(sv.as_str(), STATUS_VISION);
    assert!(fv.pose.valid);
    assert!((fv.pose.reference_from_camera.translation.x - 1.5).abs() < 1e-9);

    // Lock with raw IMU sample (no OrientationSample), then coast with gyro gz = 1.0 rad/s for 0.1s.
    let imu0 = ImuSample {
        timestamp_ns: 200_000_000,
        ax: 0.0,
        ay: 0.0,
        az: 9.81,
        gx: 0.0,
        gy: 0.0,
        gz: 1.0,
        temp_c: 30.0,
        valid: true,
    };
    let v1 = visual_pose(200_000_000, 0.0, 0.0, 0.0, [1.5, -0.5, 0.3], 1, false);
    let (_, s1) = imu_fuse(Some(&v1), Some(&imu0), None, cfg, &mut state);
    assert_eq!(s1.as_str(), STATUS_VISION_IMU);

    let imu1 = ImuSample {
        timestamp_ns: 300_000_000,
        gz: 1.0,
        ..imu0
    };
    let (fc, sc) = imu_fuse(None, Some(&imu1), None, cfg, &mut state);
    assert_eq!(sc.as_str(), STATUS_IMU_COAST);
    assert!(fc.pose.valid);
    let yaw = yaw_of_se3(&fc.pose.reference_from_camera);
    assert!(
        (yaw - 0.1).abs() < 1e-3,
        "expected ~0.1 rad gyro-integrated yaw, got {yaw}"
    );
}

#[test]
fn imu_fuse_allocates_nothing_once_warm() {
    let _exclusive = exclusive();
    let cfg = ImuFuseConfig::default();
    let mut state = ImuFuseState::default();

    let v = visual_pose(1_000_000_000, 0.0, 0.0, 0.5, [2.0, 1.0, 0.5], 2, true);
    let o = orient(1_000_000_000, 0.0, 0.0, 0.1);
    let imu = ImuSample {
        timestamp_ns: 1_000_000_000,
        az: 9.81,
        gz: 0.2,
        valid: true,
        ..ImuSample::default()
    };

    // Warm up the pool and tag Vec capacity.
    for i in 0..4u64 {
        let o_w = orient(1_000_000_000 + i * 20_000_000, 0.0, 0.0, 0.1);
        let _ = imu_fuse(Some(&v), Some(&imu), Some(&o_w), cfg, &mut state);
    }

    // Steady-state vision+imu, coast, and standby ticks must perform ZERO heap allocations.
    let o_vis = orient(1_100_000_000, 0.0, 0.0, 0.12);
    let o_coast = orient(1_250_000_000, 0.0, 0.0, 0.25);
    let o_expired = orient(2_000_000_000, 0.0, 0.0, 0.30);

    let (count, _) = allocations_during(|| {
        let (a, sa) = imu_fuse(Some(&v), Some(&imu), Some(&o_vis), cfg, &mut state);
        assert_eq!(sa.as_str(), STATUS_VISION_IMU);
        drop(a);
        drop(sa);

        let (b, sb) = imu_fuse(None, Some(&imu), Some(&o_coast), cfg, &mut state);
        assert_eq!(sb.as_str(), STATUS_IMU_COAST);
        drop(b);
        drop(sb);

        let (c, sc) = imu_fuse(None, Some(&imu), Some(&o_expired), cfg, &mut state);
        assert_eq!(sc.as_str(), STATUS_STANDBY);
        drop(c);
        drop(sc);

        let (d, sd) = imu_fuse(Some(&v), None, None, cfg, &mut state);
        assert_eq!(sd.as_str(), STATUS_VISION);
        drop(d);
        drop(sd);
    });
    assert_eq!(
        count, 0,
        "imu_fuse must perform 0 heap allocations once warm, observed {count}"
    );
    let _ = o;
}

#[test]
fn apriltag_json_is_backwards_compatible_and_emits_fusion_status_when_wired() {
    let _exclusive = exclusive();
    let dets = Detections::default();
    let pose = visual_pose(500_000_000, 0.0, 0.0, 0.2, [1.0, 2.0, 0.5], 2, true);

    // 2-input and 3-input formatters omit "source" and "imu_fused".
    let j2: serde_json::Value =
        serde_json::from_str(&format_apriltag_json(&dets, None)).expect("valid json");
    assert!(j2.get("robot_pose").is_none());

    let j3: serde_json::Value = serde_json::from_str(&format_apriltag_json_with_camera_pose(
        &dets,
        None,
        Some(&pose),
    ))
    .expect("valid json");
    assert_eq!(j3["robot_pose"]["valid"], true);
    assert!(j3["robot_pose"].get("source").is_none());
    assert!(j3["robot_pose"].get("imu_fused").is_none());

    // 4-input formatter emits "source" and "imu_fused".
    let j4: serde_json::Value = serde_json::from_str(&format_apriltag_json_with_fusion_status(
        &dets,
        None,
        Some(&pose),
        Some(STATUS_VISION_IMU),
    ))
    .expect("valid json");
    assert_eq!(j4["robot_pose"]["source"], "vision+imu");
    assert_eq!(j4["robot_pose"]["imu_fused"], true);

    let j4_vis: serde_json::Value = serde_json::from_str(&format_apriltag_json_with_fusion_status(
        &dets,
        None,
        Some(&pose),
        Some(STATUS_VISION),
    ))
    .expect("valid json");
    assert_eq!(j4_vis["robot_pose"]["source"], "vision");
    assert_eq!(j4_vis["robot_pose"]["imu_fused"], false);

    // Full Daedalus graph E2E: imu_fuse -> export.apriltag_json
    let reg = registry();
    let mut b = TestGraph::new();
    b.host_input("detections", Detections::KEY.as_str(), false);
    b.host_input("camera_pose", MultiTagPose::KEY.as_str(), false);
    b.host_input("orientation", OrientationSample::KEY.as_str(), false);

    b.add_node(ids::LOCALIZATION_IMU_FUSE, "fuse");
    b.from_host("camera_pose", "fuse", "camera_pose");
    b.from_host("orientation", "fuse", "orientation");
    b.set_const("fuse", "max_coast_ms", Lit::Int(500));

    b.add_node(ids::APRILTAG_JSON, "export");
    b.from_host("detections", "export", "detections");
    b.connect("fuse", "fused_pose", "export", "camera_pose");
    b.connect("fuse", "status", "export", "fusion_status");

    b.to_host("export", "json", "json");
    b.to_host("fuse", "status", "status");

    let mut host = compile(&reg, b.build());

    // Tick 1: valid vision + orientation -> "vision+imu", imu_fused: true.
    host.host()
        .feed_typed("detections", Arc::new(dets.clone()))
        .expect("feed detections");
    host.host()
        .feed_typed("camera_pose", Arc::new(pose))
        .expect("feed pose");
    host.host()
        .feed_typed("orientation", Arc::new(orient(500_000_000, 0.0, 0.0, -0.3)))
        .expect("feed orientation");
    let report = host.step().expect("step 1");
    assert_eq!(report.faults, 0, "step 1 faulted: {report:?}");

    let status1 = host
        .host()
        .take::<String>("status")
        .expect("take status")
        .expect("status");
    assert_eq!(status1, "vision+imu");

    let json1: serde_json::Value = serde_json::from_str(
        &host
            .host()
            .take::<String>("json")
            .expect("take json")
            .expect("json"),
    )
    .expect("valid json");
    assert_eq!(json1["robot_pose"]["valid"], true);
    assert_eq!(json1["robot_pose"]["source"], "vision+imu");
    assert_eq!(json1["robot_pose"]["imu_fused"], true);

    // Tick 2: invalid vision + orientation at +100ms -> "imu_coast", imu_fused: true.
    host.host()
        .feed_typed("detections", Arc::new(dets))
        .expect("feed detections");
    host.host()
        .feed_typed("camera_pose", Arc::new(invalid_pose(600_000_000)))
        .expect("feed invalid pose");
    host.host()
        .feed_typed("orientation", Arc::new(orient(600_000_000, 0.0, 0.0, -0.1)))
        .expect("feed orientation");
    let report2 = host.step().expect("step 2");
    assert_eq!(report2.faults, 0, "step 2 faulted: {report2:?}");

    let json2: serde_json::Value = serde_json::from_str(
        &host
            .host()
            .take::<String>("json")
            .expect("take json")
            .expect("json"),
    )
    .expect("valid json");
    assert_eq!(json2["robot_pose"]["valid"], true);
    assert_eq!(json2["robot_pose"]["source"], "imu_coast");
    assert_eq!(json2["robot_pose"]["imu_fused"], true);
}

#[allow(clippy::too_many_arguments)]
fn visual_pose_detailed(
    timestamp_ns: u64,
    roll: f64,
    pitch: f64,
    yaw: f64,
    t: [f64; 3],
    inlier_tags: u32,
    avg_dist_m: f64,
    ambiguity: f64,
    rms_px: f64,
    tag_id_base: u32,
) -> MultiTagPose {
    let se3 = se3_from_euler(roll, pitch, yaw, t);
    let rig_from_cam = se3_from_euler(0.0, 0.0, 0.0, [0.15, 0.0, 0.25]);
    let reference_from_camera = se3_compose(se3, rig_from_cam);
    let tags = (0..inlier_tags)
        .map(|i| {
            let mut tag = make_tag(tag_id_base + i);
            tag.camera_from_tag.translation = Translation3 {
                x: 0.0,
                y: 0.0,
                z: avg_dist_m,
            };
            tag.rms_px = rms_px;
            tag.single.ambiguity = ambiguity;
            tag
        })
        .collect();
    MultiTagPose {
        stamp: FrameStamp {
            timestamp_ns,
            sequence: timestamp_ns / 16_000_000,
        },
        pose: InnerMultiTagPose {
            status: CalibrationStatus::Calibrated,
            valid: true,
            camera_from_reference: se3_inverse(reference_from_camera),
            reference_from_camera,
            reference_from_rig: Some(se3),
            rms_px,
            inlier_tags,
            ambiguity,
            unknown_tags: 0,
            unsolved_tags: 0,
            tags,
        },
        covariance: None,
        corners: Default::default(),
    }
}

#[test]
fn multi_pose_fuse_close_multi_tag_dominates_noisy_far_single_tag_and_is_antipodal_safe() {
    let _exclusive = exclusive();
    let cfg = MultiPoseFuseConfig::default();
    let mut state = MultiPoseFuseState::default();

    // Cam 0: close 3-tag fix at 1.0 m, clean RMS.
    let cam0 = visual_pose_detailed(
        1_000_000_000,
        0.0,
        0.0,
        30.0_f64.to_radians(),
        [2.0, 1.0, 0.5],
        3,
        1.0,
        0.04,
        0.25,
        1,
    );
    // Cam 1: noisy far 1-tag fix at 4.5 m, higher ambiguity & RMS, offset by ~0.72 m (within 1.5 m gate).
    let cam1 = visual_pose_detailed(
        1_000_000_000,
        0.0,
        0.0,
        38.0_f64.to_radians(),
        [2.6, 1.4, 0.5],
        1,
        4.5,
        0.18,
        1.4,
        10,
    );

    let (fused, status) = multi_pose_fuse(
        Some(&cam0),
        Some(&cam1),
        None,
        None,
        None,
        None,
        cfg,
        &mut state,
    );
    assert!(fused.pose.valid);
    assert!(
        status.starts_with("MultiVision (sources=2, rejected=0,"),
        "unexpected status: {status}"
    );
    let rig = fused.pose.reference_from_rig.expect("rig preserved");
    assert!(
        (rig.translation.x - 2.0).abs() < 0.05 && (rig.translation.y - 1.0).abs() < 0.05,
        "close multi-tag must dominate translation, got ({:.3}, {:.3})",
        rig.translation.x,
        rig.translation.y
    );
    let yaw_deg = yaw_of_se3(&rig).to_degrees();
    assert!(
        (yaw_deg - 30.0).abs() < 1.0,
        "close multi-tag must dominate yaw, got {yaw_deg:.2} deg"
    );
    assert_eq!(fused.pose.inlier_tags, 4);

    // Antipodal-safe Markley quaternion average across +/-180 deg boundary.
    let mut state_anti = MultiPoseFuseState::default();
    let a = visual_pose_detailed(
        2_000_000_000,
        0.0,
        0.0,
        178.0_f64.to_radians(),
        [1.0, 2.0, 0.5],
        2,
        1.5,
        0.05,
        0.3,
        1,
    );
    let b = visual_pose_detailed(
        2_000_000_000,
        0.0,
        0.0,
        -178.0_f64.to_radians(),
        [1.0, 2.0, 0.5],
        2,
        1.5,
        0.05,
        0.3,
        5,
    );
    let (fused_anti, _) = multi_pose_fuse(
        Some(&a),
        Some(&b),
        None,
        None,
        None,
        None,
        cfg,
        &mut state_anti,
    );
    let anti_yaw = yaw_of_se3(&fused_anti.pose.reference_from_rig.unwrap()).abs();
    assert!(
        (anti_yaw - PI).abs() < 1e-2,
        "antipodal Markley average of +178 and -178 deg must be ~180 deg, got {:.2} deg",
        anti_yaw.to_degrees()
    );
}

#[test]
fn multi_pose_fuse_rejects_single_outlier_high_ambiguity_and_stale_sources() {
    let _exclusive = exclusive();
    let cfg = MultiPoseFuseConfig::default();
    let mut state = MultiPoseFuseState::default();

    // Lock at (2.0, 1.0, 0.5).
    let lock = visual_pose_detailed(
        1_000_000_000,
        0.0,
        0.0,
        0.0,
        [2.0, 1.0, 0.5],
        2,
        1.2,
        0.05,
        0.3,
        1,
    );
    let o0 = orient(1_000_000_000, 0.0, 0.0, 0.0);
    let (f0, s0) = multi_pose_fuse(
        Some(&lock),
        None,
        None,
        None,
        None,
        Some(&o0),
        cfg,
        &mut state,
    );
    assert!(f0.pose.valid);
    assert!(
        s0.starts_with("Vision+IMU (sources=1, rejected=0,"),
        "s0={s0}"
    );

    // Next tick:
    // - cam0 valid near lock
    // - cam1 outlier teleported 6 m away (> 1.5 m outlier_gate_m)
    // - cam2 single-tag high ambiguity 0.45 (> 0.20 max_ambiguity)
    // - cam3 stale 400 ms old (> 250 ms max_age_ms)
    let t1 = 1_050_000_000u64;
    let cam0 = visual_pose_detailed(t1, 0.0, 0.0, 0.0, [2.04, 1.02, 0.5], 2, 1.2, 0.05, 0.3, 1);
    let cam1_outlier =
        visual_pose_detailed(t1, 0.0, 0.0, 0.0, [8.0, 4.0, 0.5], 2, 1.0, 0.05, 0.2, 5);
    let cam2_ambig = visual_pose_detailed(t1, 0.0, 0.0, 0.0, [2.1, 1.0, 0.5], 1, 1.5, 0.45, 0.3, 9);
    let cam3_stale = visual_pose_detailed(
        t1 - 400_000_000,
        0.0,
        0.0,
        0.0,
        [2.0, 1.0, 0.5],
        2,
        1.2,
        0.05,
        0.3,
        12,
    );
    let o1 = orient(t1, 0.0, 0.0, 0.0);

    let (f1, s1) = multi_pose_fuse(
        Some(&cam0),
        Some(&cam1_outlier),
        Some(&cam2_ambig),
        Some(&cam3_stale),
        None,
        Some(&o1),
        cfg,
        &mut state,
    );
    assert!(f1.pose.valid);
    assert!(
        s1.starts_with("Vision+IMU (sources=1, rejected=3,"),
        "expected 1 accepted & 3 rejected, got {s1}"
    );
    let rig1 = f1.pose.reference_from_rig.unwrap();
    assert!((rig1.translation.x - 2.02).abs() < 0.05);

    // Single-source teleport alone while locked -> rejected, coasts on IMU instead of teleporting!
    let t2 = 1_100_000_000u64;
    let solo_outlier =
        visual_pose_detailed(t2, 0.0, 0.0, 0.0, [9.5, 5.0, 0.5], 2, 1.0, 0.04, 0.2, 5);
    let o2 = orient(t2, 0.0, 0.0, 0.05);
    let (f2, s2) = multi_pose_fuse(
        Some(&solo_outlier),
        None,
        None,
        None,
        None,
        Some(&o2),
        cfg,
        &mut state,
    );
    assert!(f2.pose.valid);
    assert_eq!(s2.as_str(), "IMU Coast (sources=0, rejected=1)");
    let rig2 = f2.pose.reference_from_rig.unwrap();
    assert!(
        (rig2.translation.x - rig1.translation.x).abs() < 1e-9,
        "solo outlier must not teleport translation"
    );
}

#[test]
fn multi_pose_fuse_coasts_on_imu_when_all_cameras_drop_out_then_standby() {
    let _exclusive = exclusive();
    let cfg = MultiPoseFuseConfig::default();
    let mut state = MultiPoseFuseState::default();

    let t0 = 1_000_000_000u64;
    let field_yaw_0 = 60.0_f64.to_radians();
    let imu_yaw_0 = -20.0_f64.to_radians();
    let cam0 = visual_pose_detailed(
        t0,
        0.0,
        0.0,
        field_yaw_0,
        [3.0, 1.5, 0.5],
        2,
        1.2,
        0.05,
        0.3,
        1,
    );
    let cam1 = visual_pose_detailed(
        t0,
        0.0,
        0.0,
        field_yaw_0,
        [3.0, 1.5, 0.5],
        2,
        1.4,
        0.05,
        0.3,
        5,
    );
    let o0 = orient(t0, 0.0, 0.0, imu_yaw_0);

    let (f0, s0) = multi_pose_fuse(
        Some(&cam0),
        Some(&cam1),
        None,
        None,
        None,
        Some(&o0),
        cfg,
        &mut state,
    );
    assert!(f0.pose.valid);
    assert!(
        s0.starts_with("MultiVision+IMU (sources=2, rejected=0,"),
        "s0={s0}"
    );

    // All cameras drop out at +200 ms, IMU rotates +25 deg yaw.
    let t_coast = t0 + 200_000_000;
    let o_coast = orient(t_coast, 0.0, 0.0, imu_yaw_0 + 25.0_f64.to_radians());
    let inv = invalid_pose(t_coast);
    let (fc, sc) = multi_pose_fuse(
        Some(&inv),
        None,
        None,
        None,
        None,
        Some(&o_coast),
        cfg,
        &mut state,
    );
    assert!(fc.pose.valid);
    assert_eq!(sc.as_str(), "IMU Coast (sources=0, rejected=0)");
    let rig_c = fc.pose.reference_from_rig.unwrap();
    assert!((rig_c.translation.x - 3.0).abs() < 1e-9);
    assert!((rig_c.translation.y - 1.5).abs() < 1e-9);
    let expected_yaw = wrap_pi(field_yaw_0 + 25.0_f64.to_radians());
    assert!(
        wrap_pi(yaw_of_se3(&rig_c) - expected_yaw).abs() < 1e-2,
        "expected coast yaw {:.3}, got {:.3}",
        expected_yaw,
        yaw_of_se3(&rig_c)
    );

    // Past max_coast_ms (500 ms -> +600 ms) -> Standby.
    let o_exp = orient(
        t0 + 600_000_000,
        0.0,
        0.0,
        imu_yaw_0 + 30.0_f64.to_radians(),
    );
    let (fe, se) = multi_pose_fuse(None, None, None, None, None, Some(&o_exp), cfg, &mut state);
    assert!(!fe.pose.valid);
    assert_eq!(se.as_str(), "Standby (sources=0, rejected=0)");
}

#[test]
fn multi_pose_fuse_allocates_nothing_once_warm() {
    let _exclusive = exclusive();
    let cfg = MultiPoseFuseConfig::default();
    let mut state = MultiPoseFuseState::default();

    let cam0 = visual_pose_detailed(
        1_000_000_000,
        0.0,
        0.0,
        0.4,
        [2.0, 1.0, 0.5],
        2,
        1.2,
        0.05,
        0.3,
        1,
    );
    let cam1 = visual_pose_detailed(
        1_000_000_000,
        0.0,
        0.0,
        0.42,
        [2.05, 1.02, 0.5],
        2,
        1.5,
        0.05,
        0.4,
        5,
    );
    let imu = ImuSample {
        timestamp_ns: 1_000_000_000,
        az: 9.81,
        gz: 0.1,
        valid: true,
        ..ImuSample::default()
    };

    // Warm up both OutputPools (pose_pool tags capacity + status_pool 160-byte String capacity).
    for i in 0..4u64 {
        let o_w = orient(1_000_000_000 + i * 20_000_000, 0.0, 0.0, 0.1);
        let out = multi_pose_fuse(
            Some(&cam0),
            Some(&cam1),
            None,
            None,
            Some(&imu),
            Some(&o_w),
            cfg,
            &mut state,
        );
        drop(out);
    }

    let o_vis = orient(1_100_000_000, 0.0, 0.0, 0.12);
    let o_coast = orient(1_250_000_000, 0.0, 0.0, 0.25);
    let o_exp = orient(2_000_000_000, 0.0, 0.0, 0.30);

    let (count, _) = allocations_during(|| {
        let (a, sa) = multi_pose_fuse(
            Some(&cam0),
            Some(&cam1),
            None,
            None,
            Some(&imu),
            Some(&o_vis),
            cfg,
            &mut state,
        );
        assert!(sa.starts_with("MultiVision+IMU"));
        drop(a);
        drop(sa);

        let (b, sb) = multi_pose_fuse(
            None,
            None,
            None,
            None,
            Some(&imu),
            Some(&o_coast),
            cfg,
            &mut state,
        );
        assert!(sb.starts_with("IMU Coast"));
        drop(b);
        drop(sb);

        let (c, sc) = multi_pose_fuse(
            None,
            None,
            None,
            None,
            Some(&imu),
            Some(&o_exp),
            cfg,
            &mut state,
        );
        assert!(sc.starts_with("Standby"));
        drop(c);
        drop(sc);

        let (d, sd) = multi_pose_fuse(
            Some(&cam0),
            Some(&cam1),
            None,
            None,
            None,
            None,
            cfg,
            &mut state,
        );
        assert!(sd.starts_with("MultiVision"));
        drop(d);
        drop(sd);
    });
    assert_eq!(
        count, 0,
        "multi_pose_fuse must perform 0 heap allocations once warm, observed {count}"
    );
}

#[test]
fn multi_pose_fuse_e2e_graph_with_apriltag_json() {
    let _exclusive = exclusive();
    let reg = registry();
    let dets = Detections::default();

    let mut b = TestGraph::new();
    b.host_input("detections", Detections::KEY.as_str(), false);
    b.host_input("pose_0", MultiTagPose::KEY.as_str(), false);
    b.host_input("pose_1", MultiTagPose::KEY.as_str(), false);
    b.host_input("orientation", OrientationSample::KEY.as_str(), false);

    b.add_node(ids::LOCALIZATION_MULTI_POSE_FUSE, "fuse");
    b.from_host("pose_0", "fuse", "pose_0");
    b.from_host("pose_1", "fuse", "pose_1");
    b.from_host("orientation", "fuse", "orientation");
    b.set_const("fuse", "max_age_ms", Lit::Int(250));
    b.set_const("fuse", "max_coast_ms", Lit::Int(500));

    b.add_node(ids::APRILTAG_JSON, "export");
    b.from_host("detections", "export", "detections");
    b.connect("fuse", "fused_pose", "export", "camera_pose");
    b.connect("fuse", "status", "export", "fusion_status");

    b.to_host("export", "json", "json");
    b.to_host("fuse", "status", "status");

    let mut host = compile(&reg, b.build());

    // Tick 1: 2 cameras + IMU orientation -> MultiVision+IMU, imu_fused=true.
    let p0 = visual_pose_detailed(
        500_000_000,
        0.0,
        0.0,
        0.2,
        [1.5, 2.0, 0.5],
        2,
        1.2,
        0.05,
        0.3,
        1,
    );
    let p1 = visual_pose_detailed(
        500_000_000,
        0.0,
        0.0,
        0.22,
        [1.6, 2.0, 0.5],
        1,
        2.5,
        0.10,
        0.5,
        5,
    );
    host.host()
        .feed_typed("detections", Arc::new(dets.clone()))
        .expect("feed detections");
    host.host()
        .feed_typed("pose_0", Arc::new(p0))
        .expect("feed pose_0");
    host.host()
        .feed_typed("pose_1", Arc::new(p1))
        .expect("feed pose_1");
    host.host()
        .feed_typed("orientation", Arc::new(orient(500_000_000, 0.0, 0.0, -0.3)))
        .expect("feed orientation");
    let r1 = host.step().expect("step 1");
    assert_eq!(r1.faults, 0, "step 1 faulted: {r1:?}");

    let status1 = host.host().take::<String>("status").unwrap().unwrap();
    assert!(
        status1.starts_with("MultiVision+IMU (sources=2, rejected=0,"),
        "status1={status1}"
    );

    let json1: serde_json::Value =
        serde_json::from_str(&host.host().take::<String>("json").unwrap().unwrap())
            .expect("valid json");
    assert_eq!(json1["robot_pose"]["valid"], true);
    assert_eq!(json1["robot_pose"]["imu_fused"], true);
    assert!(
        json1["robot_pose"]["source"]
            .as_str()
            .unwrap()
            .starts_with("MultiVision+IMU")
    );

    // Tick 2: both cameras drop out -> IMU Coast, imu_fused=true.
    host.host()
        .feed_typed("detections", Arc::new(dets))
        .expect("feed detections");
    host.host()
        .feed_typed("pose_0", Arc::new(invalid_pose(600_000_000)))
        .expect("feed pose_0");
    host.host()
        .feed_typed("pose_1", Arc::new(invalid_pose(600_000_000)))
        .expect("feed pose_1");
    host.host()
        .feed_typed("orientation", Arc::new(orient(600_000_000, 0.0, 0.0, -0.1)))
        .expect("feed orientation");
    let r2 = host.step().expect("step 2");
    assert_eq!(r2.faults, 0, "step 2 faulted: {r2:?}");

    let json2: serde_json::Value =
        serde_json::from_str(&host.host().take::<String>("json").unwrap().unwrap())
            .expect("valid json");
    assert_eq!(json2["robot_pose"]["valid"], true);
    assert_eq!(json2["robot_pose"]["imu_fused"], true);
    assert!(
        json2["robot_pose"]["source"]
            .as_str()
            .unwrap()
            .starts_with("IMU Coast")
    );
}
