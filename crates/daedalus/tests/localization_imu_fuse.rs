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
    ImuAttitudeConfig, ImuAttitudeState, ImuBatch, ImuFuseConfig, ImuFuseState, ImuReading,
    ImuSample, MultiPoseFuseConfig, MultiPoseFuseState, OrientationSample, STATUS_IMU_COAST,
    STATUS_STANDBY, STATUS_VISION, STATUS_VISION_IMU, imu_fuse, multi_pose_fuse,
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
            ..Default::default()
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
    assert_eq!(ImuReading::KEY.as_str(), "lemnos:imu_reading");
    assert_eq!(ImuBatch::KEY.as_str(), "lemnos:imu_batch");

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
    let mut batch = ImuBatch::default();
    fill_batch(&mut batch, 1_000_000_000, 0.25, 3);
    batch.gyro[1].model = false;
    check_wire(&batch);
    check_wire(&batch.accel[0]);
}

/// A 20 ms batch ending at `end_ns` as the IMU provider sends it: gyro at 1 kHz (stamps on
/// whole milliseconds) and accelerometer at 800 Hz (stamps 0.37 ms past each 1.25 ms), in
/// board axes with z up, level and turning about up at `rate` rad/s.
fn fill_batch(batch: &mut ImuBatch, end_ns: u64, rate: f64, lost: u32) {
    const ACCEL_PHASE_NS: u64 = 370_000;
    const ACCEL_STEP_NS: u64 = 1_250_000;
    let start = end_ns - 20_000_000;
    batch.gyro.clear();
    batch.accel.clear();
    let mut t = start + 1_000_000;
    while t <= end_ns {
        batch.gyro.push(ImuReading {
            at_ns: t,
            x: 0.0,
            y: 0.0,
            z: rate,
            model: true,
        });
        t += 1_000_000;
    }
    let mut t = if start < ACCEL_PHASE_NS {
        ACCEL_PHASE_NS
    } else {
        ACCEL_PHASE_NS + ((start - ACCEL_PHASE_NS) / ACCEL_STEP_NS + 1) * ACCEL_STEP_NS
    };
    while t <= end_ns {
        batch.accel.push(ImuReading {
            at_ns: t,
            x: 0.0,
            y: 0.0,
            z: 9.81,
            model: true,
        });
        t += ACCEL_STEP_NS;
    }
    batch.lost = lost;
    batch.valid = true;
}

#[test]
fn imu_fuse_turns_with_imu_batches_and_ignores_the_single_sample_input() {
    let _exclusive = exclusive();
    let cfg = ImuFuseConfig {
        max_coast_ms: 2_000,
        ..ImuFuseConfig::default()
    };
    let mut state = ImuFuseState::default();
    let mut batch = ImuBatch::default();
    // A sample on the `imu` port that would turn the heading fast: ignored with batches.
    let wild = ImuSample {
        timestamp_ns: 0,
        az: 9.81,
        gz: 5.0,
        valid: true,
        ..ImuSample::default()
    };
    let yaw_0 = 0.4;
    // Still for 0.3 s (the bias is learnt), a fix 5 ms after every batch.
    let mut end_ns = 20_000_000u64;
    while end_ns <= 300_000_000 {
        fill_batch(&mut batch, end_ns, 0.0, 0);
        let _ = imu_fuse(None, None, None, Some(&batch), None, None, cfg, &mut state);
        let v = visual_pose(
            end_ns + 5_000_000,
            0.0,
            0.0,
            yaw_0,
            [1.0, 2.0, 0.5],
            2,
            true,
        );
        let (_, s) = imu_fuse(Some(&v), None, None, None, None, None, cfg, &mut state);
        assert_eq!(s.as_str(), STATUS_VISION_IMU);
        end_ns += 20_000_000;
    }
    // Then dark for 0.5 s, turning at 0.3 rad/s about up, with a gap of 60 ms (three
    // batches lost, reported by the next) and the wild sample on every batch tick.
    let rate = 0.3;
    let turn_from_ns = end_ns - 20_000_000;
    let mut frame_ns = turn_from_ns;
    let mut last_yaw = yaw_0;
    let mut lost_total = 0;
    while end_ns <= 800_000_000 {
        let gap = (500_000_000..560_000_000).contains(&end_ns);
        if !gap {
            let lost = if end_ns == 560_000_000 { 60 } else { 0 };
            lost_total += lost;
            fill_batch(&mut batch, end_ns, rate, lost);
            let wild = ImuSample {
                timestamp_ns: end_ns,
                ..wild
            };
            let (_, s) = imu_fuse(
                None,
                Some(&wild),
                None,
                Some(&batch),
                None,
                None,
                cfg,
                &mut state,
            );
            assert!(s.starts_with(STATUS_IMU_COAST), "{s}");
        }
        while frame_ns + 16_666_667 <= end_ns {
            frame_ns += 16_666_667;
            let (out, s) = imu_fuse(
                Some(&invalid_pose(frame_ns)),
                None,
                None,
                None,
                None,
                None,
                cfg,
                &mut state,
            );
            if lost_total == 0 {
                assert_eq!(s.as_str(), STATUS_IMU_COAST);
            } else {
                assert_eq!(
                    s.as_str(),
                    format!("{STATUS_IMU_COAST} (lost={lost_total})")
                );
            }
            if !gap {
                let rig = out.pose.reference_from_rig.expect("rig");
                let want = yaw_0 + rate * (frame_ns - turn_from_ns) as f64 * 1e-9;
                last_yaw = yaw_of_se3(&rig);
                assert!(
                    wrap_pi(last_yaw - want).abs() < 0.2_f64.to_radians(),
                    "at {frame_ns} ns: yaw {last_yaw:.4} vs {want:.4}"
                );
            }
        }
        end_ns += 20_000_000;
    }
    assert!(last_yaw > yaw_0 + 0.14, "turned to {last_yaw:.4}");
}

#[test]
fn both_fusion_nodes_take_imu_batches_without_allocating_once_warm() {
    let _exclusive = exclusive();
    let cfg = ImuFuseConfig::default();
    let mut state = ImuFuseState::default();
    let multi_cfg = MultiPoseFuseConfig::default();
    let mut multi_state = MultiPoseFuseState::default();
    let mut batch = ImuBatch::default();
    let mut v = visual_pose(0, 0.0, 0.0, 0.2, [1.0, 0.0, 0.5], 2, true);
    // 40 ms of ticks: a batch with a fix, a batch alone (coasting), a fix alone; each node
    // sees each batch once. Returns the five statuses.
    let mut tick = |end_ns: u64,
                    lost: u32,
                    batch: &mut ImuBatch,
                    state: &mut ImuFuseState,
                    multi_state: &mut MultiPoseFuseState|
     -> [Arc<String>; 5] {
        fill_batch(batch, end_ns, 0.0, lost);
        v.stamp.timestamp_ns = end_ns;
        let (_, sa) = imu_fuse(Some(&v), None, None, Some(batch), None, None, cfg, state);
        let (_, sd) = multi_pose_fuse(
            Some(&v),
            None,
            None,
            None,
            None,
            None,
            Some(batch),
            None,
            None,
            None,
            None,
            multi_cfg,
            multi_state,
        );
        fill_batch(batch, end_ns + 20_000_000, 0.0, 0);
        let (_, sb) = imu_fuse(None, None, None, Some(batch), None, None, cfg, state);
        let (_, se) = multi_pose_fuse(
            None,
            None,
            None,
            None,
            None,
            None,
            Some(batch),
            None,
            None,
            None,
            None,
            multi_cfg,
            multi_state,
        );
        v.stamp.timestamp_ns = end_ns + 28_000_000;
        let (_, sc) = imu_fuse(Some(&v), None, None, None, None, None, cfg, state);
        [sa, sb, sc, sd, se]
    };
    // Warm up: pools, the batch's lists and the estimators' history.
    let mut end_ns = 20_000_000;
    for _ in 0..10 {
        let _ = tick(end_ns, 0, &mut batch, &mut state, &mut multi_state);
        end_ns += 40_000_000;
    }
    let statuses = tick(end_ns, 4, &mut batch, &mut state, &mut multi_state);
    assert_eq!(statuses[0].as_str(), "vision+imu (lost=4)");
    assert_eq!(statuses[1].as_str(), "imu_coast (lost=4)");
    assert_eq!(statuses[2].as_str(), "vision+imu (lost=4)");
    assert_eq!(
        statuses[3].as_str(),
        "Vision+IMU (sources=1, rejected=0, w=[1.00], lost=4)"
    );
    assert_eq!(
        statuses[4].as_str(),
        "IMU Coast (sources=0, rejected=0, lost=4)"
    );
    drop(statuses);
    end_ns += 40_000_000;
    for _ in 0..3 {
        let _ = tick(end_ns, 0, &mut batch, &mut state, &mut multi_state);
        end_ns += 40_000_000;
    }

    // Steady state: the batch refilled in place, every tick kind of both nodes.
    let (count, _) = allocations_during(|| {
        for _ in 0..5 {
            let statuses = tick(end_ns, 0, &mut batch, &mut state, &mut multi_state);
            drop(statuses);
            end_ns += 40_000_000;
        }
    });
    assert_eq!(
        count, 0,
        "both nodes must take batches with 0 heap allocations once warm, observed {count}"
    );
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
    let (out, status) = imu_fuse(
        Some(&flipped_single),
        None,
        Some(&level),
        None,
        None,
        None,
        cfg,
        &mut state,
    );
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
        None,
        None,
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
    let (out_multi, status_multi) = imu_fuse(
        Some(&multi),
        None,
        Some(&level),
        None,
        None,
        None,
        cfg,
        &mut state,
    );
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
        None,
        None,
        None,
        cfg_allow,
        &mut state_no_reject,
    );
    assert!(out_allow.pose.valid);
    assert_eq!(status_allow.as_str(), STATUS_VISION_IMU);
}

/// A chip mounted with its x axis up: IMU x -> board z, IMU y -> board y, IMU z -> board -x
/// (a quarter turn about board +y), as `board_from_imu` quaternion components.
const X_UP_MOUNT_Q: [f64; 4] = [
    std::f64::consts::FRAC_1_SQRT_2,
    0.0,
    -std::f64::consts::FRAC_1_SQRT_2,
    0.0,
];

/// A raw sample of a chip mounted with its x axis up on a level board turning at
/// `yaw_rate` about up: the whole turn and gravity are on the chip's x axis.
fn x_up_sample(timestamp_ns: u64, yaw_rate: f64) -> ImuSample {
    ImuSample {
        timestamp_ns,
        ax: 9.81,
        gx: yaw_rate,
        temp_c: 30.0,
        valid: true,
        ..ImuSample::default()
    }
}

#[test]
fn heading_aligned_fusion_smoothing_and_occlusion_coasting_then_standby() {
    let _exclusive = exclusive();
    let cfg = ImuFuseConfig {
        max_coast_ms: 500,
        max_tilt_err_deg: 20.0,
        rot_alpha: 0.25,
        pos_alpha: 0.35,
        reject_flips: true,
        board_from_imu_qw: X_UP_MOUNT_Q[0],
        board_from_imu_qx: X_UP_MOUNT_Q[1],
        board_from_imu_qy: X_UP_MOUNT_Q[2],
        board_from_imu_qz: X_UP_MOUNT_Q[3],
        ..ImuFuseConfig::default()
    };
    let mut state = ImuFuseState::default();

    // Robot field heading +170 deg (the turn below wraps across +/-180). The chip's z axis is
    // level, so the old ZYX yaw of its orientation was no heading at all.
    let field_yaw_0 = 170.0_f64.to_radians();
    let v0 = visual_pose(
        1_000_000_000,
        0.02,
        -0.01,
        field_yaw_0,
        [3.0, 2.0, 0.5],
        2,
        true,
    );
    let (f0, s0) = imu_fuse(
        Some(&v0),
        Some(&x_up_sample(1_000_000_000, 0.0)),
        None,
        None,
        None,
        None,
        cfg,
        &mut state,
    );
    assert_eq!(s0.as_str(), STATUS_VISION_IMU);
    assert!(f0.pose.valid);
    let rig0 = f0.pose.reference_from_rig.expect("rig preserved");
    // First lock snaps translation immediately (zero startup lag).
    assert!((rig0.translation.x - 3.0).abs() < 1e-9);
    assert!((rig0.translation.y - 2.0).abs() < 1e-9);
    assert!(wrap_pi(yaw_of_se3(&rig0) - field_yaw_0).abs() < 1e-6);

    // Still samples at 1 kHz up to the second fix (each tick without a frame coasts).
    for k in 1..20u64 {
        let _ = imu_fuse(
            None,
            Some(&x_up_sample(1_000_000_000 + k * 1_000_000, 0.0)),
            None,
            None,
            None,
            None,
            cfg,
            &mut state,
        );
    }
    // Second visual fix steps translation by +1.0 m in X -> EMA moves by pos_alpha = 0.35 m.
    let v1 = visual_pose(
        1_020_000_000,
        0.02,
        -0.01,
        field_yaw_0,
        [4.0, 2.0, 0.5],
        2,
        true,
    );
    let (f1, s1) = imu_fuse(
        Some(&v1),
        Some(&x_up_sample(1_020_000_000, 0.0)),
        None,
        None,
        None,
        None,
        cfg,
        &mut state,
    );
    assert_eq!(s1.as_str(), STATUS_VISION_IMU);
    let rig1 = f1.pose.reference_from_rig.unwrap();
    assert!(
        (rig1.translation.x - 3.35).abs() < 1e-9,
        "expected EMA 3.35, got {}",
        rig1.translation.x
    );
    assert!(wrap_pi(yaw_of_se3(&rig1) - field_yaw_0).abs() < 1e-6);

    // Occlusion: the robot turns +30 deg about up over the next 200 ms (1 kHz samples; the
    // rate starts at the 1.021 s sample, so the trapezoid turn is rate * 0.1995 s).
    let rate = 30.0_f64.to_radians() / 0.1995;
    for k in 21..220u64 {
        let _ = imu_fuse(
            None,
            Some(&x_up_sample(1_000_000_000 + k * 1_000_000, rate)),
            None,
            None,
            None,
            None,
            cfg,
            &mut state,
        );
    }
    let v_lost = invalid_pose(1_220_000_000);
    let (fc, sc) = imu_fuse(
        Some(&v_lost),
        Some(&x_up_sample(1_220_000_000, rate)),
        None,
        None,
        None,
        None,
        cfg,
        &mut state,
    );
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
        "expected coast yaw {:.4} rad, got {:.4} rad",
        expected_yaw,
        yaw_of_se3(&rig_c)
    );

    // A single-tag pose whose up agrees with the chip's x axis (board z through the mount)
    // passes flip rejection; one rolled 45 deg is rejected (it coasts instead).
    let single_level = visual_pose(1_221_000_000, 0.0, 0.0, 0.0, [3.0, 2.0, 0.5], 1, true);
    let (fl, sl) = imu_fuse(
        Some(&single_level),
        Some(&x_up_sample(1_221_000_000, rate)),
        None,
        None,
        None,
        None,
        cfg,
        &mut state,
    );
    assert!(fl.pose.valid && fl.pose.inlier_tags == 1, "{sl}");
    let single_rolled = visual_pose(
        1_222_000_000,
        45.0_f64.to_radians(),
        0.0,
        0.0,
        [3.0, 2.0, 0.5],
        1,
        true,
    );
    let (_, sr) = imu_fuse(
        Some(&single_rolled),
        Some(&x_up_sample(1_222_000_000, rate)),
        None,
        None,
        None,
        None,
        cfg,
        &mut state,
    );
    assert_eq!(sr.as_str(), STATUS_IMU_COAST);

    // Occlusion exceeds max_coast_ms (500 ms -> at +550 ms after the last fix) -> standby!
    let o_expired = orient(1_772_000_000, 0.02, -0.01, 0.0);
    let (fe, se) = imu_fuse(
        None,
        None,
        Some(&o_expired),
        None,
        None,
        None,
        cfg,
        &mut state,
    );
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
    let (fv, sv) = imu_fuse(Some(&v0), None, None, None, None, None, cfg, &mut state);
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
    let (_, s1) = imu_fuse(
        Some(&v1),
        Some(&imu0),
        None,
        None,
        None,
        None,
        cfg,
        &mut state,
    );
    assert_eq!(s1.as_str(), STATUS_VISION_IMU);

    let imu1 = ImuSample {
        timestamp_ns: 300_000_000,
        gz: 1.0,
        ..imu0
    };
    let (fc, sc) = imu_fuse(None, Some(&imu1), None, None, None, None, cfg, &mut state);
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
        let _ = imu_fuse(
            Some(&v),
            Some(&imu),
            Some(&o_w),
            None,
            None,
            None,
            cfg,
            &mut state,
        );
    }

    // Steady-state vision+imu, coast, and standby ticks must perform ZERO heap allocations.
    let o_vis = orient(1_100_000_000, 0.0, 0.0, 0.12);
    let o_coast = orient(1_250_000_000, 0.0, 0.0, 0.25);
    let o_expired = orient(2_000_000_000, 0.0, 0.0, 0.30);

    let (count, _) = allocations_during(|| {
        let (a, sa) = imu_fuse(
            Some(&v),
            Some(&imu),
            Some(&o_vis),
            None,
            None,
            None,
            cfg,
            &mut state,
        );
        assert_eq!(sa.as_str(), STATUS_VISION_IMU);
        drop(a);
        drop(sa);

        let (b, sb) = imu_fuse(
            None,
            Some(&imu),
            Some(&o_coast),
            None,
            None,
            None,
            cfg,
            &mut state,
        );
        assert_eq!(sb.as_str(), STATUS_IMU_COAST);
        drop(b);
        drop(sb);

        let (c, sc) = imu_fuse(
            None,
            Some(&imu),
            Some(&o_expired),
            None,
            None,
            None,
            cfg,
            &mut state,
        );
        assert_eq!(sc.as_str(), STATUS_STANDBY);
        drop(c);
        drop(sc);

        let (d, sd) = imu_fuse(Some(&v), None, None, None, None, None, cfg, &mut state);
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
    // With lost IMU readings the status carries a count; still IMU-fused.
    for (status, fused) in [
        ("vision+imu (lost=3)", true),
        ("imu_coast (lost=3)", true),
        ("vision (lost=3)", false),
    ] {
        let j: serde_json::Value = serde_json::from_str(&format_apriltag_json_with_fusion_status(
            &dets,
            None,
            Some(&pose),
            Some(status),
        ))
        .expect("valid json");
        assert_eq!(j["robot_pose"]["imu_fused"], fused, "{status}");
    }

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
            ..Default::default()
        },
        covariance: None,
        corners: Default::default(),
    }
}

/// A refined mirror can agree geometrically with a clearer estimate while
/// its competing hypothesis still fits well. That source must not get the
/// same weight just because both cameras saw two tags.
#[test]
fn multi_pose_fuse_weights_multi_tag_ambiguity_and_keeps_its_evidence() {
    let _exclusive = exclusive();
    let t = 1_000_000_000;
    let source = |x, ambiguity, id| {
        visual_pose_detailed(t, 0.0, 0.0, 0.0, [x, 0.0, 0.0], 2, 4.0, ambiguity, 0.25, id)
    };
    let clear = source(1.0, 0.25, 1);
    let uncertain = source(1.5, 0.75, 3);
    let fuse = |a, b| {
        multi_pose_fuse(
            a,
            b,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            MultiPoseFuseConfig::default(),
            &mut MultiPoseFuseState::default(),
        )
        .0
    };
    let lone = fuse(Some(&uncertain), None);
    assert_eq!(lone.pose.ambiguity, uncertain.pose.ambiguity);
    let mut unresolved = uncertain.clone();
    unresolved.pose.valid = false;
    unresolved.pose.mirror = eidos_calibration::MirrorStatus::Ambiguous;
    assert!(!fuse(Some(&unresolved), None).pose.valid);
    for (a, b) in [(&clear, &uncertain), (&uncertain, &clear)] {
        let fused = fuse(Some(a), Some(b));
        assert_eq!(fused.pose.inlier_tags, 4);
        let x = fused.pose.reference_from_rig.unwrap().translation.x;
        assert!((x - 1.05).abs() < 1e-9, "{x}");
        assert!((fused.pose.ambiguity - 0.30).abs() < 1e-9);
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
        None,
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
        None,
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
        None,
        None,
        None,
        None,
        None,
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
        None,
        None,
        None,
        None,
        None,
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
        None,
        None,
        None,
        None,
        None,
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
    // The chip is mounted with its x axis up: its z axis is level, so the old ZYX yaw of a
    // chip-frame orientation was no heading. The mount comes from board_from_imu.
    let cfg = MultiPoseFuseConfig {
        board_from_imu_qw: X_UP_MOUNT_Q[0],
        board_from_imu_qx: X_UP_MOUNT_Q[1],
        board_from_imu_qy: X_UP_MOUNT_Q[2],
        board_from_imu_qz: X_UP_MOUNT_Q[3],
        ..MultiPoseFuseConfig::default()
    };
    let mut state = MultiPoseFuseState::default();

    let t0 = 1_000_000_000u64;
    let field_yaw_0 = 60.0_f64.to_radians();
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

    let (f0, s0) = multi_pose_fuse(
        Some(&cam0),
        Some(&cam1),
        None,
        None,
        Some(&x_up_sample(t0, 0.0)),
        None,
        None,
        None,
        None,
        None,
        None,
        cfg,
        &mut state,
    );
    assert!(f0.pose.valid);
    assert!(
        s0.starts_with("MultiVision+IMU (sources=2, rejected=0,"),
        "s0={s0}"
    );

    // All cameras drop out; over the next 200 ms the robot turns +25 deg about up (1 kHz
    // samples; the trapezoid turn from the still first sample is rate * 0.1995 s).
    let rate = 25.0_f64.to_radians() / 0.1995;
    for k in 1..200u64 {
        let (_, sk) = multi_pose_fuse(
            None,
            None,
            None,
            None,
            Some(&x_up_sample(t0 + k * 1_000_000, rate)),
            None,
            None,
            None,
            None,
            None,
            None,
            cfg,
            &mut state,
        );
        assert!(sk.starts_with("IMU Coast"), "{sk}");
    }
    let t_coast = t0 + 200_000_000;
    let inv = invalid_pose(t_coast);
    let (fc, sc) = multi_pose_fuse(
        Some(&inv),
        None,
        None,
        None,
        Some(&x_up_sample(t_coast, rate)),
        None,
        None,
        None,
        None,
        None,
        None,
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
        wrap_pi(yaw_of_se3(&rig_c) - expected_yaw).abs() < 1e-3,
        "expected coast yaw {:.4}, got {:.4}",
        expected_yaw,
        yaw_of_se3(&rig_c)
    );

    // A single-tag source whose up is the chip's x axis (board z through the mount) passes
    // the flip check; one rolled 45 deg is rejected and the node keeps coasting.
    let t_s = t_coast + 1_000_000;
    let single_rolled = visual_pose_detailed(
        t_s,
        45.0_f64.to_radians(),
        0.0,
        expected_yaw,
        [3.0, 1.5, 0.5],
        1,
        1.2,
        0.05,
        0.3,
        7,
    );
    let (_, sr) = multi_pose_fuse(
        Some(&single_rolled),
        None,
        None,
        None,
        Some(&x_up_sample(t_s, rate)),
        None,
        None,
        None,
        None,
        None,
        None,
        cfg,
        &mut state,
    );
    assert_eq!(sr.as_str(), "IMU Coast (sources=0, rejected=1)");
    let t_l = t_s + 1_000_000;
    let single_level = visual_pose_detailed(
        t_l,
        0.0,
        0.0,
        expected_yaw,
        [3.0, 1.5, 0.5],
        1,
        1.2,
        0.05,
        0.3,
        7,
    );
    let (fl, sl) = multi_pose_fuse(
        Some(&single_level),
        None,
        None,
        None,
        Some(&x_up_sample(t_l, rate)),
        None,
        None,
        None,
        None,
        None,
        None,
        cfg,
        &mut state,
    );
    assert!(fl.pose.valid);
    assert!(sl.starts_with("Vision+IMU (sources=1, rejected=0,"), "{sl}");

    // Past max_coast_ms (500 ms after the last fix) -> Standby.
    let o_exp = orient(t_l + 600_000_000, 0.0, 0.0, 0.0);
    let (fe, se) = multi_pose_fuse(
        None,
        None,
        None,
        None,
        None,
        Some(&o_exp),
        None,
        None,
        None,
        None,
        None,
        cfg,
        &mut state,
    );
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
            None,
            None,
            None,
            None,
            None,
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
            None,
            None,
            None,
            None,
            None,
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
            None,
            None,
            None,
            None,
            None,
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
            None,
            None,
            None,
            None,
            None,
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
            None,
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

/// Four cameras on newest-wins edges (one slot each): every tick brings one camera's
/// newest pose, the others' already taken. Each camera's newest valid pose is held and
/// fused while it is within the window of the newest stamp.
#[test]
fn multi_pose_fuse_holds_each_sources_newest_pose_across_staggered_ticks() {
    let _exclusive = exclusive();
    let cfg = MultiPoseFuseConfig::default();
    let mut state = MultiPoseFuseState::default();
    let fuse = |slot: usize, pose: &MultiTagPose, state: &mut MultiPoseFuseState| {
        let mut inputs = [None; 4];
        inputs[slot] = Some(pose);
        multi_pose_fuse(
            inputs[0], inputs[1], inputs[2], inputs[3], None, None, None, None, None, None, None,
            cfg, state,
        )
    };
    let t0 = 1_000_000_000u64;
    let step = 8_000_000u64;
    let at = [
        [2.00, 1.00, 0.5],
        [2.04, 1.02, 0.5],
        [1.98, 0.98, 0.5],
        [2.02, 1.00, 0.5],
    ];
    let pose = |k: usize, t: u64| {
        visual_pose_detailed(t, 0.0, 0.0, 0.0, at[k], 2, 1.2, 0.05, 0.3, 1 + 4 * k as u32)
    };
    for k in 0..4 {
        let t = t0 + k as u64 * step;
        let (f, s) = fuse(k, &pose(k, t), &mut state);
        let label = if k == 0 { "Vision" } else { "MultiVision" };
        assert!(
            s.starts_with(&format!("{label} (sources={}, rejected=0,", k + 1)),
            "tick {k}: {s}"
        );
        assert!(f.pose.valid);
        assert_eq!(f.pose.inlier_tags, 2 * (k as u32 + 1), "tick {k}");
        assert_eq!(f.stamp.timestamp_ns, t, "stamped with the newest pose");
    }
    // Camera 0's next frame sees no tag: its pose is gone, cameras 1 to 3's (8 to 24 ms
    // old) still place the robot. Before the hold this fell to standby.
    let t4 = t0 + 4 * step;
    let (f4, s4) = fuse(0, &invalid_pose(t4), &mut state);
    assert!(f4.pose.valid, "{s4}");
    assert!(
        s4.starts_with("MultiVision (sources=3, rejected=0,"),
        "{s4}"
    );
    let rig4 = f4.pose.reference_from_rig.unwrap();
    assert!((rig4.translation.x - 2.013).abs() < 0.01, "{rig4:?}");
    assert_eq!(f4.stamp.timestamp_ns, t0 + 3 * step);
    // Camera 1 again, 40 ms after the start: cameras 2 and 3 (24 and 16 ms older) join.
    let t5 = t0 + 5 * step;
    let (_, s5) = fuse(1, &pose(1, t5), &mut state);
    assert!(
        s5.starts_with("MultiVision (sources=3, rejected=0,"),
        "{s5}"
    );
    // Camera 2, 100 ms after the start: camera 1's pose (60 ms older) and camera 3's
    // (76 ms) are past the window and dropped, not refused.
    let t6 = t0 + 100_000_000;
    let (f6, s6) = fuse(2, &pose(2, t6), &mut state);
    assert!(s6.starts_with("Vision (sources=1, rejected=0,"), "{s6}");
    let rig6 = f6.pose.reference_from_rig.unwrap();
    assert!((rig6.translation.x - 1.98).abs() < 1e-9);
    // Camera 3 at the same instant: camera 2's held pose joins it, once, for this stamp.
    let (_, s7) = fuse(3, &pose(3, t6), &mut state);
    assert!(
        s7.starts_with("MultiVision (sources=2, rejected=0,"),
        "{s7}"
    );
}

/// The hold in a graph with no config set: four cameras' poses, one per step, 8 ms apart;
/// each step fuses every camera seen so far (the default window), and a camera's frame
/// without tags leaves the other three.
#[test]
fn multi_pose_fuse_graph_without_config_fuses_staggered_cameras() {
    let _exclusive = exclusive();
    let reg = registry();
    let mut b = TestGraph::new();
    for slot in 0..4 {
        let name = format!("pose_{slot}");
        b.host_input(&name, MultiTagPose::KEY.as_str(), false);
    }
    b.add_node(ids::LOCALIZATION_MULTI_POSE_FUSE, "fuse");
    for slot in 0..4 {
        let name = format!("pose_{slot}");
        b.from_host(&name, "fuse", &name);
    }
    b.to_host("fuse", "status", "status");
    let mut host = compile(&reg, b.build());
    let t0 = 1_000_000_000u64;
    let step = 8_000_000u64;
    let mut feed = |slot: usize, pose: MultiTagPose| -> String {
        host.host()
            .feed_typed(&format!("pose_{slot}"), Arc::new(pose))
            .expect("feed pose");
        let r = host.step().expect("step");
        assert_eq!(r.faults, 0, "{r:?}");
        host.host()
            .take::<String>("status")
            .unwrap()
            .unwrap()
            .to_string()
    };
    for k in 0..4usize {
        let t = t0 + k as u64 * step;
        let x = 2.0 + 0.01 * k as f64;
        let status = feed(
            k,
            visual_pose_detailed(
                t,
                0.0,
                0.0,
                0.0,
                [x, 1.0, 0.5],
                2,
                1.2,
                0.05,
                0.3,
                1 + 4 * k as u32,
            ),
        );
        assert!(
            status.contains(&format!("(sources={}, rejected=0,", k + 1)),
            "step {k}: {status}"
        );
    }
    let status = feed(0, invalid_pose(t0 + 4 * step));
    assert!(
        status.starts_with("MultiVision (sources=3, rejected=0,"),
        "{status}"
    );
}

/// Drives `multi_pose_fuse` with four cameras, one pose per tick in stamp order: camera `k`
/// at `offset_ns[k] + n * period_ns[k]` up to `end_ns`, skipping the stamps in `drop`.
/// Returns each tick's (stamp, camera, status) and the state.
fn staggered_cameras(
    cfg: MultiPoseFuseConfig,
    period_ns: [u64; 4],
    offset_ns: [u64; 4],
    end_ns: u64,
    drop: &[(usize, u64)],
) -> (Vec<(u64, usize, String)>, MultiPoseFuseState) {
    let t0 = 1_000_000_000u64;
    let mut events = Vec::new();
    for k in 0..4 {
        let mut t = offset_ns[k];
        while t <= end_ns {
            if !drop.contains(&(k, t)) {
                events.push((t0 + t, k));
            }
            t += period_ns[k];
        }
    }
    events.sort_unstable();
    let mut state = MultiPoseFuseState::default();
    let mut out = Vec::new();
    for (t, k) in events {
        let pose = visual_pose_detailed(t, 0.0, 0.0, 0.0, [2.0, 1.0, 0.5], 2, 1.2, 0.05, 0.3, 1);
        let mut inputs = [None; 4];
        inputs[k] = Some(&pose);
        let (_, status) = multi_pose_fuse(
            inputs[0], inputs[1], inputs[2], inputs[3], None, None, None, None, None, None, None,
            cfg, &mut state,
        );
        out.push((t - t0, k, status.to_string()));
    }
    (out, state)
}

fn sources_of(status: &str) -> usize {
    status
        .split("sources=")
        .nth(1)
        .and_then(|s| s.split(',').next())
        .and_then(|n| n.parse().ok())
        .unwrap_or(0)
}

/// The auto window is the slowest camera's frame period plus 10%: four 120 fps cameras
/// (8.33 ms, staggered 2 ms) fuse within 9.17 ms, so a camera's dropped frame leaves its
/// pose out (14 ms old) where a fixed 35 ms window would keep it; with one camera at
/// 30 fps the window is 36.67 ms and its pose, up to 33 ms old, pairs with every other.
#[test]
fn multi_pose_fuse_auto_window_follows_the_slowest_cameras_frame_period() {
    let _exclusive = exclusive();
    let auto = MultiPoseFuseConfig::default();
    assert_eq!(auto.sync_window_ms, 0, "auto by default");
    let fast = 8_333_333u64;
    let slow = 33_333_333u64;
    let offsets = [0, 2_000_000, 4_000_000, 6_000_000];
    let end = 300_000_000u64;

    // 120 fps: 9.17 ms once every camera has 3 steps; four sources on every later tick.
    let (ticks, state) = staggered_cameras(auto, [fast; 4], offsets, end, &[]);
    assert_eq!(state.sync_window_ns(), fast + fast / 10);
    for (t, k, s) in ticks.iter().filter(|(t, ..)| *t > 40_000_000) {
        assert_eq!(sources_of(s), 4, "{t} camera {k}: {s}");
    }
    // Camera 3 drops one frame: until its next, its held pose is past the window.
    let dropped = 6_000_000 + 20 * fast;
    let (ticks, state) = staggered_cameras(auto, [fast; 4], offsets, end, &[(3, dropped)]);
    assert_eq!(
        state.sync_window_ns(),
        fast + fast / 10,
        "a drop is no period"
    );
    let after: Vec<usize> = ticks
        .iter()
        .filter(|(t, ..)| *t > dropped && *t < dropped + fast)
        .map(|(_, _, s)| sources_of(s))
        .collect();
    assert_eq!(after, [3, 3, 3], "{ticks:?}");
    // A fixed 35 ms window keeps the 14 ms-old pose.
    let fixed = MultiPoseFuseConfig {
        sync_window_ms: 35,
        ..auto
    };
    let (ticks, state) = staggered_cameras(fixed, [fast; 4], offsets, end, &[(3, dropped)]);
    assert_eq!(state.sync_window_ns(), 35_000_000);
    assert!(
        ticks
            .iter()
            .filter(|(t, ..)| *t > dropped && *t < dropped + fast)
            .all(|(_, _, s)| sources_of(s) == 4)
    );

    // 30 + 120 fps: the window follows the 30 fps camera.
    let (ticks, state) = staggered_cameras(auto, [fast, fast, fast, slow], offsets, end, &[]);
    assert_eq!(state.sync_window_ns(), slow + slow / 10);
    for (t, k, s) in ticks.iter().filter(|(t, ..)| *t > 110_000_000) {
        assert_eq!(sources_of(s), 4, "{t} camera {k}: {s}");
    }
}

/// One 60 Hz input often reaches the graph at half rate. A single 16.67 ms
/// step must not collapse the pairing window on the next 33.33 ms delivery.
#[test]
fn recurring_gaps_keep_a_peer_through_the_second_frame() {
    let _exclusive = exclusive();
    let mut state = MultiPoseFuseState::default();
    let cfg = MultiPoseFuseConfig::default();
    let step = 16_666_667;
    let t0 = 1_000_000_000;
    // Observe invalid solves too. In this stream the camera only sees a tag
    // on its last delivery.
    for i in [0, 2, 3, 5, 6, 8, 9, 11, 12, 14, 15, 17] {
        let p = invalid_pose(t0 + i * step);
        let _ = multi_pose_fuse(
            Some(&p),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            cfg,
            &mut state,
        );
    }
    let t = t0 + 18 * step;
    let good = visual_pose(t, 0.0, 0.0, 0.0, [1.0, 2.0, 0.5], 2, true);
    let _ = multi_pose_fuse(
        Some(&good),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        cfg,
        &mut state,
    );
    let late = invalid_pose(t + 2 * step);
    let (out, _) = multi_pose_fuse(
        None,
        Some(&late),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        cfg,
        &mut state,
    );
    assert_eq!(state.sync_window_ns(), 2 * step + 2 * step / 10);
    assert!(out.pose.valid);
    assert_eq!(out.stamp.timestamp_ns, t);

    let stale = invalid_pose(t + 3 * step);
    let (out, _) = multi_pose_fuse(
        None,
        Some(&stale),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        cfg,
        &mut state,
    );
    assert!(!out.pose.valid);
}

#[test]
fn pairing_does_not_reuse_unstamped_reset_or_rejected_sources() {
    let _exclusive = exclusive();
    let mut state = MultiPoseFuseState::default();
    let config = MultiPoseFuseConfig::default();
    let tick =
        |state: &mut MultiPoseFuseState, a: Option<&MultiTagPose>, b: Option<&MultiTagPose>| {
            multi_pose_fuse(
                a, b, None, None, None, None, None, None, None, None, None, config, state,
            )
            .0
        };
    let mut p = visual_pose(0, 0.0, 0.0, 0.0, [1.0, 2.0, 0.5], 2, true);
    let miss = invalid_pose(10_000_000);
    assert!(tick(&mut state, Some(&p), None).pose.valid);
    assert!(!tick(&mut state, None, Some(&miss)).pose.valid);

    p.stamp.timestamp_ns = 5_000_000;
    assert!(tick(&mut state, Some(&p), None).pose.valid);
    assert!(!tick(&mut state, None, None).pose.valid);
    state.reset();
    assert!(!tick(&mut state, None, Some(&miss)).pose.valid);

    p.pose.inlier_tags = 1;
    p.pose.ambiguity = 0.9;
    assert!(!tick(&mut state, Some(&p), None).pose.valid);
    assert!(!tick(&mut state, None, Some(&miss)).pose.valid);
}

/// A held single-tag pose and the lock derived from it are one observation.
/// A stronger new multi-tag solve can win even when the two disagree in Z.
#[test]
fn held_pose_does_not_corroborate_its_own_lock() {
    let _exclusive = exclusive();
    let mut state = MultiPoseFuseState::default();
    let cfg = MultiPoseFuseConfig::default();
    let old = visual_pose_detailed(
        1_000_000_000,
        0.0,
        0.0,
        0.0,
        [2.0, 1.0, 1.45],
        1,
        4.0,
        0.0,
        0.1,
        1,
    );
    let fresh = visual_pose_detailed(
        1_016_666_667,
        0.0,
        0.0,
        0.0,
        [2.1, 1.0, -0.2],
        2,
        1.2,
        0.34,
        0.1,
        2,
    );
    let _ = multi_pose_fuse(
        Some(&old),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        cfg,
        &mut state,
    );
    let (out, status) = multi_pose_fuse(
        None,
        Some(&fresh),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        cfg,
        &mut state,
    );
    assert!(out.pose.valid, "{status}");
    assert_eq!(out.stamp, fresh.stamp);
    assert_eq!(out.pose.inlier_tags, 2);
    assert_eq!(out.pose.ambiguity, fresh.pose.ambiguity);
    assert_eq!(out.pose.reference_from_rig.unwrap().translation.z, -0.2);
}

/// A tilted, turning board's batch over `(end - 20 ms, end]`: gyro at 1 kHz (rate `rate` about
/// up, plus a bias and a small deterministic noise), accelerometer at 800 Hz on its own
/// stamps, gravity along the tilted up; `lost` readings reported lost.
fn tilted_batch(batch: &mut ImuBatch, end_ns: u64, rate: f64, lost: u32, seed: &mut u64) {
    const ACCEL_PHASE_NS: u64 = 370_000;
    const ACCEL_STEP_NS: u64 = 1_250_000;
    // Up in the board's axes: tilted 6 deg about y.
    let up = [6f64.to_radians().sin(), 0.0, 6f64.to_radians().cos()];
    let mut noise = || {
        *seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((*seed >> 11) as f64 / (1u64 << 53) as f64 - 0.5) * 2e-3
    };
    let start = end_ns - 20_000_000;
    batch.gyro.clear();
    batch.accel.clear();
    let mut t = start + 1_000_000;
    while t <= end_ns {
        batch.gyro.push(ImuReading {
            at_ns: t,
            x: rate * up[0] + 0.002 + noise(),
            y: -0.001 + noise(),
            z: rate * up[2] + 0.003 + noise(),
            model: true,
        });
        t += 1_000_000;
    }
    let mut t = if start < ACCEL_PHASE_NS {
        ACCEL_PHASE_NS
    } else {
        ACCEL_PHASE_NS + ((start - ACCEL_PHASE_NS) / ACCEL_STEP_NS + 1) * ACCEL_STEP_NS
    };
    while t <= end_ns {
        batch.accel.push(ImuReading {
            at_ns: t,
            x: 9.81 * up[0] + 10.0 * noise(),
            y: 10.0 * noise(),
            z: 9.81 * up[2] + 10.0 * noise(),
            model: true,
        });
        t += ACCEL_STEP_NS;
    }
    batch.lost = lost;
    batch.valid = true;
}

/// Both fusion nodes on `imu_attitude`'s `heading` and `up` give what they give on their own
/// estimator from the same batches, bit for bit, over locking, fusing, flip rejection,
/// dropouts (coasting), ticks without a pose, a stalled stream (held, then resumed) and lost
/// readings; the fusion node's own mount is ignored when wired (a wrong one is set).
#[test]
fn fusion_nodes_on_the_imu_nodes_heading_match_their_own_estimator_bit_for_bit() {
    let _exclusive = exclusive();
    // The mount that levels the board's 6 deg tilt: rig_from_board about y by -6 deg.
    let (s, c) = (-3f64.to_radians()).sin_cos();
    let own_imu = ImuFuseConfig {
        rig_from_board_qw: c,
        rig_from_board_qy: s,
        ..ImuFuseConfig::default()
    };
    let wired_imu = ImuFuseConfig {
        rig_from_board_qw: 0.0,
        rig_from_board_qx: 1.0,
        board_from_imu_qw: 0.0,
        board_from_imu_qz: 1.0,
        ..ImuFuseConfig::default()
    };
    let own_multi = MultiPoseFuseConfig {
        rig_from_board_qw: c,
        rig_from_board_qy: s,
        ..MultiPoseFuseConfig::default()
    };
    let wired_multi = MultiPoseFuseConfig {
        rig_from_board_qw: 0.0,
        rig_from_board_qx: 1.0,
        ..MultiPoseFuseConfig::default()
    };
    let attitude = ImuAttitudeConfig {
        rig_from_board_qw: c,
        rig_from_board_qy: s,
        ..ImuAttitudeConfig::default()
    };
    let (mut own_state, mut wired_state) = (ImuFuseState::default(), ImuFuseState::default());
    let (mut own_mp, mut wired_mp) = (MultiPoseFuseState::default(), MultiPoseFuseState::default());
    let mut imu_node = ImuAttitudeState::default();
    let mut batch = ImuBatch::default();
    let mut seed = 7u64;
    let mut heading_truth = 0.0;
    let mut seen = std::collections::BTreeMap::<String, usize>::new();
    for k in 1..=140u64 {
        let end = k * 20_000_000;
        let t_s = end as f64 * 1e-9;
        let rate = if (0.4..1.6).contains(&t_s) { 0.6 } else { 0.0 };
        heading_truth += rate * 0.02;
        // 1.80 s to 1.94 s: the stream stalls (no batches).
        let stalled = (1.8..1.95).contains(&t_s);
        let batch_in = if stalled {
            None
        } else {
            tilted_batch(&mut batch, end, rate, u32::from(k % 37 == 0), &mut seed);
            Some(&batch)
        };
        // The frame 3 ms before the batch's end; none every 11th tick; dropouts at 1.0-1.2 s;
        // every 5th a single-tag pose, every 10th of those flipped 40 deg.
        let frame_ns = end - 3_000_000;
        let pose = if k % 11 == 0 {
            None
        } else if (1.0..1.2).contains(&t_s) {
            Some(invalid_pose(frame_ns))
        } else if k % 5 == 0 {
            let roll = if k % 10 == 0 {
                40f64.to_radians()
            } else {
                0.01
            };
            Some(visual_pose(
                frame_ns,
                roll,
                0.0,
                heading_truth + 0.3,
                [1.0, 2.0, 0.3],
                1,
                true,
            ))
        } else {
            Some(visual_pose(
                frame_ns,
                0.0,
                0.0,
                heading_truth + 0.3,
                [1.0, 2.0, 0.3],
                2,
                true,
            ))
        };
        let (up, heading) =
            imu_node.step(&attitude, pose.as_ref().map(|_| frame_ns), batch_in, None);

        let own = imu_fuse(
            pose.as_ref(),
            None,
            None,
            batch_in,
            None,
            None,
            own_imu,
            &mut own_state,
        );
        let wired = imu_fuse(
            pose.as_ref(),
            None,
            None,
            None,
            Some(&heading),
            Some(&up),
            wired_imu,
            &mut wired_state,
        );
        assert_eq!(*own.0, *wired.0, "imu_fuse pose, tick {k}");
        assert_eq!(*own.1, *wired.1, "imu_fuse status, tick {k}");
        *seen
            .entry(format!(
                "imu_fuse {}",
                own.1.split(' ').next().unwrap_or("")
            ))
            .or_default() += 1;

        let second = pose.as_ref().map(|p| {
            let mut q = p.clone();
            if let Some(r) = q.pose.reference_from_rig.as_mut() {
                r.translation.x += 0.05;
            }
            q
        });
        let own = multi_pose_fuse(
            pose.as_ref(),
            second.as_ref(),
            None,
            None,
            None,
            None,
            batch_in,
            None,
            None,
            None,
            None,
            own_multi,
            &mut own_mp,
        );
        let wired = multi_pose_fuse(
            pose.as_ref(),
            second.as_ref(),
            None,
            None,
            None,
            None,
            None,
            Some(&heading),
            Some(&up),
            None,
            None,
            wired_multi,
            &mut wired_mp,
        );
        assert_eq!(*own.0, *wired.0, "multi_pose_fuse pose, tick {k}");
        assert_eq!(*own.1, *wired.1, "multi_pose_fuse status, tick {k}");
        *seen
            .entry(format!("multi {}", own.1.split(' ').next().unwrap_or("")))
            .or_default() += 1;
    }
    // Every path ran: fused with the IMU, coasting, and lost readings shown.
    for key in [
        "imu_fuse vision+imu",
        "imu_fuse imu_coast",
        "multi MultiVision+IMU",
        "multi IMU",
    ] {
        assert!(
            seen.get(key).copied().unwrap_or(0) > 0,
            "{key} never ran: {seen:?}"
        );
    }
}

#[test]
fn paired_vision_checks_up_at_each_sources_stamp() {
    let _exclusive = exclusive();
    use eidos_daedalus::localization::{Heading, UpPrior};
    let t = 1_000_000_000;
    let heading = Heading {
        timestamp_ns: t,
        newest_ns: t,
        valid: true,
        live: true,
        ..Default::default()
    };
    let up = UpPrior {
        timestamp_ns: t,
        z: 1.0,
        valid: true,
        ..Default::default()
    };
    for (sample, age, replacement, rejected) in [
        (up, 50_000_000, None, true),
        (up, 50_000_001, None, false),
        (up, 1, Some(UpPrior::default()), false),
        (
            UpPrior {
                timestamp_ns: 0,
                ..up
            },
            1,
            None,
            false,
        ),
    ] {
        let mut state = MultiPoseFuseState::default();
        let cfg = MultiPoseFuseConfig::default();
        let _ = multi_pose_fuse(
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            Some(&heading),
            Some(&sample),
            None,
            None,
            cfg,
            &mut state,
        );
        let tilted = visual_pose(t + age, 0.7, 0.0, 0.0, [1.0, 2.0, 0.3], 1, true);
        let (out, status) = multi_pose_fuse(
            Some(&tilted),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            replacement.as_ref(),
            None,
            None,
            cfg,
            &mut state,
        );
        assert_eq!(out.pose.valid, !rejected, "age {age}: {status}");
    }
}
