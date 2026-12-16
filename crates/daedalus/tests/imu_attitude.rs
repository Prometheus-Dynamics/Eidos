//! `eidos:localization.imu_attitude`: one estimator gives world up (in the rig's axes, with
//! its sigma) and the heading at each frame's own timestamp; how the pose nodes take up
//! (`resolve_up_prior`: the IMU's up when usable, else the flat-floor prior, else none); and
//! the fusion nodes on its `heading` and `up` in place of their own estimator: the same
//! output, bit for bit, and one node feeding a pose node and `imu_fuse` in one graph.

mod common;

use std::sync::Arc;

use common::TestGraph;
use daedalus::layers::graph::Lit;
use daedalus::prelude::LoadedHost;
use eidos_aruco::ArucoDictionaryKind;
use eidos_calibration::{CameraExtrinsics, se3_identity};
use eidos_daedalus::aruco::{UP_PRIOR_MAX_SKEW_NS, resolve_up_prior};
use eidos_daedalus::ids;
use eidos_daedalus::localization::{Heading, HeadingEstimator, ImuBatch, ImuReading, UpPrior};

const G: f64 = 9.80665;
/// The board is pitched this much (nose down) on its rig.
const PITCH_DEG: f64 = 15.0;

/// Up in the board's axes for a board pitched by [`PITCH_DEG`] about its `x` (board axes as
/// a camera's: `x` right, `y` down, `z` forward; level, up is `-y`).
fn board_up() -> [f64; 3] {
    let p = PITCH_DEG.to_radians();
    [0.0, -p.cos(), p.sin()]
}

/// Readings of a still board every millisecond over `[from_ns, to_ns)`: no turn, gravity
/// along up.
fn still_batch(from_ns: u64, to_ns: u64) -> ImuBatch {
    let up = board_up();
    let mut batch = ImuBatch {
        valid: true,
        ..ImuBatch::default()
    };
    let mut t = from_ns;
    while t < to_ns {
        batch.gyro.push(ImuReading {
            at_ns: t,
            ..ImuReading::default()
        });
        batch.accel.push(ImuReading {
            at_ns: t,
            x: G * up[0],
            y: G * up[1],
            z: G * up[2],
            model: false,
        });
        t += 1_000_000;
    }
    batch
}

/// frame + imu_batch -> imu_attitude -> up, heading -> host, with `rig_from_board` = the rig's `x` forward,
/// `y` left, `z` up from the board's camera axes, pitched back level: the rig's up is `+z`.
fn graph() -> LoadedHost {
    let mut b = TestGraph::new();
    b.host_frame_input("frame", false);
    b.host_input_typed::<ImuBatch>("imu_batch", false);
    b.add_node(ids::LOCALIZATION_IMU_ATTITUDE, "up");
    b.from_host("frame", "up", "frame");
    b.from_host("imu_batch", "up", "imu_batch");
    b.to_host("up", "up", "up");
    b.to_host("up", "heading", "heading");
    // rig_from_board: a turn of PITCH about the board's x (back to level: it takes
    // board_up() to -y), then the camera axes into forward-left-up. As a quaternion
    // (w, x, y, z).
    let p = PITCH_DEG.to_radians();
    let level = [(0.5 * p).cos(), (0.5 * p).sin(), 0.0, 0.0];
    // flu_from_optical as a quaternion: (0.5, -0.5, 0.5, -0.5).
    let flu = [0.5, -0.5, 0.5, -0.5];
    let q = quat_mul(flu, level);
    for (port, value) in [
        ("rig_from_board_qw", q[0]),
        ("rig_from_board_qx", q[1]),
        ("rig_from_board_qy", q[2]),
        ("rig_from_board_qz", q[3]),
    ] {
        b.set_const("up", port, Lit::Float(value));
    }
    common::compile(&common::registry(), b.build())
}

fn quat_mul(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
    [
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
        a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
        a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
    ]
}

fn step(host: &mut LoadedHost, t_ns: u64, batch: Option<ImuBatch>) -> (UpPrior, Heading) {
    if let Some(batch) = batch {
        host.host()
            .feed_typed("imu_batch", Arc::new(batch))
            .expect("feed imu_batch");
    }
    let frame = common::marker_scene(ArucoDictionaryKind::Aruco4x4_50, &[3], 64, 48, 0, t_ns);
    common::feed_frame(host.host(), "frame", &frame);
    let report = host.step().expect("step");
    assert_eq!(report.faults, 0, "{report:?}");
    let up = host
        .host()
        .take::<UpPrior>("up")
        .expect("take up")
        .expect("an up each frame");
    let heading = host
        .host()
        .take::<Heading>("heading")
        .expect("take heading")
        .expect("a heading each frame");
    (up, heading)
}

#[test]
fn up_from_imu_batches_comes_in_the_rigs_axes_at_the_frames_time() {
    let mut host = graph();
    // No IMU yet: not valid, stamped with the frame.
    let (none, no_heading) = step(&mut host, 1_000_000, None);
    assert!(!none.valid && !no_heading.valid && !no_heading.live);
    assert_eq!(none.timestamp_ns, 1_000_000);
    assert_eq!(no_heading.timestamp_ns, 1_000_000);
    // Batches every 20 ms, a frame after each; the same readings into one estimator here.
    let mut own = HeadingEstimator::default();
    let (mut up, mut heading) = (none, no_heading);
    for k in 0..50u64 {
        let (from, to) = (k * 20_000_000, (k + 1) * 20_000_000);
        let batch = still_batch(from, to);
        own.push_batch(&batch);
        (up, heading) = step(&mut host, to - 1_000_000, Some(batch));
    }
    assert!(up.valid);
    assert_eq!(up.timestamp_ns, 999_000_000);
    // The heading at the same time, from the same estimator: the standalone one's, bit for
    // bit; still, so 0 with the bias learnt.
    let (e, own_up) = own.estimate_and_up(999_000_000);
    assert!(heading.valid && heading.live && heading.bias_learnt);
    assert_eq!(heading.timestamp_ns, 999_000_000);
    assert_eq!(heading.heading_rad.to_bits(), e.heading_rad.to_bits());
    assert_eq!(heading.yaw_rate_rad_s.to_bits(), e.yaw_rate_rad_s.to_bits());
    assert_eq!(heading.sigma_rad.to_bits(), e.sigma_heading_rad.to_bits());
    assert_eq!(heading.ahead_ns, 0);
    assert_eq!(heading.newest_ns, 999_000_000);
    assert_eq!(up.sigma_rad.to_bits(), own_up.sigma_rad.to_bits());
    assert!(heading.heading_rad.abs() < 1e-12);
    // The board is pitched, the rig is level: up in the rig is +z.
    let angle = up.z.clamp(-1.0, 1.0).acos().to_degrees();
    assert!(angle < 0.05, "{angle} deg from the rig's +z: {up:?}");
    // The sigma: the accelerometer's offset (0.003 g) and the rig's own acceleration
    // (0.01 g), with little else on a still board.
    let sigma_deg = up.sigma_rad.to_degrees();
    assert!((0.59..0.7).contains(&sigma_deg), "{sigma_deg} deg");
    // A frame long after the newest reading (the stream stalled): not valid.
    let (stalled, stalled_heading) = step(&mut host, 1_200_000_000, None);
    assert!(!stalled.valid);
    // The heading too; the IMU still counts as live (the newest batch was valid), so a
    // fusion node holds its pose, as with its own estimator.
    assert!(!stalled_heading.valid && stalled_heading.live);
    assert_eq!(stalled_heading.newest_ns, 0);
}

#[test]
fn the_pose_nodes_take_the_imu_up_else_the_flat_floor_else_nothing() {
    let extrinsics = CameraExtrinsics::new(se3_identity());
    let tilt = 2f64.to_radians();
    let imu = UpPrior {
        timestamp_ns: 5_000_000_000,
        x: 0.0,
        y: 0.6,
        z: 0.8,
        sigma_rad: 0.004,
        valid: true,
    };
    // A usable IMU up: the rig's up is the input's, its sigma and the tilt in quadrature.
    let prior = resolve_up_prior(Some(&imu), 5_000_000_000, false, 2.0, None).expect("prior");
    assert_eq!(prior.reference_up, [0.0, 0.0, 1.0]);
    assert!((prior.rig_up[1] - 0.6).abs() < 1e-12 && (prior.rig_up[2] - 0.8).abs() < 1e-12);
    assert!((prior.sigma_rad - 0.004f64.hypot(tilt)).abs() < 1e-12);
    // Within the skew it is taken; past it, or not valid, the flat floor (with rig_level and
    // extrinsics) or nothing.
    let near = 5_000_000_000 + UP_PRIOR_MAX_SKEW_NS;
    assert!(resolve_up_prior(Some(&imu), near, false, 2.0, None).is_some());
    let far = near + 1;
    assert_eq!(resolve_up_prior(Some(&imu), far, false, 2.0, None), None);
    let level = resolve_up_prior(Some(&imu), far, true, 2.0, Some(&extrinsics)).expect("level");
    assert_eq!(level.rig_up, [0.0, 0.0, 1.0]);
    assert!((level.sigma_rad - tilt).abs() < 1e-12);
    let invalid = UpPrior {
        valid: false,
        ..imu
    };
    assert_eq!(
        resolve_up_prior(Some(&invalid), 5_000_000_000, false, 2.0, None),
        None
    );
    assert_eq!(
        resolve_up_prior(Some(&invalid), 5_000_000_000, true, 2.0, Some(&extrinsics))
            .map(|p| p.rig_up),
        Some([0.0, 0.0, 1.0])
    );
    // rig_level without extrinsics is no prior (the camera's own up is not known).
    assert_eq!(resolve_up_prior(None, 0, true, 2.0, None), None);
}

/// Readings of a still board every millisecond over `(from_ns, to_ns]` with gravity along
/// `up` (board axes).
fn still_batch_along(from_ns: u64, to_ns: u64, up: [f64; 3]) -> ImuBatch {
    let n = up.iter().map(|v| v * v).sum::<f64>().sqrt();
    let mut batch = ImuBatch {
        valid: true,
        ..ImuBatch::default()
    };
    let mut t = from_ns + 1_000_000;
    while t <= to_ns {
        batch.gyro.push(ImuReading {
            at_ns: t,
            ..ImuReading::default()
        });
        batch.accel.push(ImuReading {
            at_ns: t,
            x: G * up[0] / n,
            y: G * up[1] / n,
            z: G * up[2] / n,
            model: false,
        });
        t += 1_000_000;
    }
    batch
}

/// World up (the known tags' +z) in a camera pose's own axes.
fn up_in_camera(reference_from_camera: &eidos_calibration::Se3Transform) -> [f64; 3] {
    let m = reference_from_camera.rotation.m;
    [m[2][0], m[2][1], m[2][2]]
}

/// One `imu_attitude` feeds `aruco.multi_tag_pose`'s `up_prior` and `imu_fuse`'s `heading`
/// and `up` in one graph, on the tags of a synthetic frame; returns the pose node's and the
/// fusion node's outputs after `ticks` frames 20 ms apart, the IMU reading gravity along
/// `imu_up` (camera axes; the board is the camera here), or no IMU.
fn one_imu_graph(
    imu_up: Option<[f64; 3]>,
    ticks: u64,
) -> (
    eidos_daedalus::types::MultiTagPose,
    eidos_daedalus::types::MultiTagPose,
    String,
    UpPrior,
) {
    use eidos_daedalus::types::{
        CameraCalibration, KnownTagPoses, KnownTagValue, MultiTagPose, Pose3, UnitQuaternion,
        Vector3,
    };
    // A long lens, its axis 14 deg off the tags: the tag spans about 1 deg and is seen
    // obliquely (its plane faces the image plane, not the line of sight), so its mirror fits
    // about as well as the pose, as for a tag far off.
    let camera = CameraCalibration {
        fx: 6000.0,
        fy: 6000.0,
        cx: -1180.0,
        cy: 200.0,
        width: 640,
        height: 400,
        ..CameraCalibration::default()
    };
    let tag = |id: u32, x: f64, y: f64| KnownTagValue {
        id,
        side: 0.1,
        reference_from_tag: Pose3 {
            translation: Vector3 { x, y, z: 2.0 },
            rotation: UnitQuaternion::default(),
        },
        placement_covariance: None,
        placement_sigma_m: None,
        placement_sigma_rad: None,
    };
    // One known tag of the three in view: a lone tag, head-on.
    let known = KnownTagPoses {
        tags: vec![tag(3, -0.6, 0.0)],
    };
    let mut b = TestGraph::new();
    b.host_frame_input("frame", false);
    b.host_input_typed::<ImuBatch>("imu_batch", false);
    b.add_node(ids::APRILTAG_POSE, "det");
    b.from_host("frame", "det", "frame");
    b.set_const(
        "det",
        "camera",
        common::host_value_to_lit(camera.to_host_value()),
    );
    b.set_const("det", "family", Lit::Str("apriltag_36h11".to_owned()));
    b.set_const("det", "draw_overlay", Lit::Bool(false));
    b.add_node(ids::LOCALIZATION_IMU_ATTITUDE, "imu");
    b.from_host("frame", "imu", "frame");
    b.from_host("imu_batch", "imu", "imu_batch");
    b.add_node(ids::MULTI_TAG_POSE, "mp");
    b.connect("det", "detections", "mp", "detections");
    b.connect("det", "refined_corners", "mp", "refined_corners");
    b.connect("imu", "up", "mp", "up_prior");
    for (port, value) in [
        ("known_tags", known.to_host_value()),
        ("camera", camera.to_host_value()),
    ] {
        b.set_const("mp", port, common::host_value_to_lit(value));
    }
    b.add_node(ids::LOCALIZATION_IMU_FUSE, "fuse");
    b.connect("mp", "camera_pose", "fuse", "camera_pose");
    b.connect("imu", "heading", "fuse", "heading");
    b.connect("imu", "up", "fuse", "up");
    // The fusion node's own mount is ignored when `heading` is wired: set a wrong one.
    b.set_const("fuse", "rig_from_board_qw", Lit::Float(0.0));
    b.set_const("fuse", "rig_from_board_qx", Lit::Float(1.0));
    b.to_host("mp", "camera_pose", "camera_pose");
    b.to_host("fuse", "fused_pose", "fused_pose");
    b.to_host("fuse", "status", "status");
    b.to_host("imu", "up", "up");
    let mut host = common::compile(&common::registry(), b.build());
    let mut outputs = None;
    for k in 1..=ticks {
        let t = k * 20_000_000;
        if let Some(up) = imu_up {
            host.host()
                .feed_typed(
                    "imu_batch",
                    Arc::new(still_batch_along(t - 20_000_000, t, up)),
                )
                .expect("feed imu_batch");
        }
        let frame = common::marker_scene(
            ArucoDictionaryKind::AprilTag36h11,
            &[3, 10, 17],
            640,
            400,
            0,
            t,
        );
        common::feed_frame(host.host(), "frame", &frame);
        let report = host.step().expect("step");
        assert_eq!(report.faults, 0, "{report:?}");
        let take = |host: &mut LoadedHost, port: &str| {
            host.host()
                .take::<MultiTagPose>(port)
                .expect("take")
                .expect(port)
        };
        let pose = take(&mut host, "camera_pose");
        let fused = take(&mut host, "fused_pose");
        let status = host
            .host()
            .take::<String>("status")
            .expect("take status")
            .expect("status");
        let up = host
            .host()
            .take::<UpPrior>("up")
            .expect("take up")
            .expect("up");
        outputs = Some((pose, fused, status, up));
    }
    let (pose, fused, status, up) = outputs.expect("ticks");
    (pose, fused, status.to_string(), up)
}

#[test]
fn one_imu_node_feeds_the_pose_nodes_up_prior_and_imu_fuses_heading() {
    use eidos_calibration::MirrorStatus;
    // Without the IMU: the lone tag head-on, and the mirror beside the pose.
    let (alone, _, _, up) = one_imu_graph(None, 3);
    assert!(!up.valid);
    assert_eq!(alone.pose.mirror, MirrorStatus::Ambiguous);
    assert!(!alone.pose.valid);
    let alternative = alone.pose.alternative.expect("a mirror minimum");
    let (pose_up, mirror_up) = (
        up_in_camera(&alone.pose.reference_from_camera),
        up_in_camera(&alternative.reference_from_camera),
    );
    // The IMU says up is the mirror's: the pose node takes the mirror.
    let (pose, fused, status, up) = one_imu_graph(Some(mirror_up), 15);
    assert!(up.valid);
    assert_eq!(pose.pose.mirror, MirrorStatus::Disambiguated);
    let got = up_in_camera(&pose.pose.reference_from_camera);
    let angle = |a: [f64; 3], b: [f64; 3]| {
        (a[0] * b[0] + a[1] * b[1] + a[2] * b[2])
            .clamp(-1.0, 1.0)
            .acos()
            .to_degrees()
    };
    assert!(angle(got, mirror_up) < 1.0, "{got:?} {mirror_up:?}");
    // And the IMU's own up (the pose's): the pose.
    let (pose_b, _, _, _) = one_imu_graph(Some(pose_up), 15);
    assert!(angle(up_in_camera(&pose_b.pose.reference_from_camera), pose_up) < 1.0);
    // imu_fuse runs on the same node's heading and up (its own mount ignored).
    assert!(fused.pose.valid);
    assert!(status.starts_with("vision+imu"), "{status}");
}
