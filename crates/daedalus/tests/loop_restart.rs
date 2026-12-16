//! A looping replay camera's new pass starts `mapping.live_map` and `dense.map`
//! over (`restart_every_frames`): a new epoch, once per pass, and never with 0.

mod common;

use std::sync::Arc;

use common::TestGraph;
use daedalus::layers::graph::Lit;
use eidos_core::{
    BufferSize, ColorRange, ColorSpace, FourCc, FrameEntry, FrameLease, FramePool, MediaFormat,
    Resolution, eidos_packed_layouts,
};
use eidos_daedalus::ids;
use eidos_daedalus::mapping::MapPose;
use eidos_daedalus::templates::ports;
use eidos_daedalus::types::CameraCalibration;

const WIDTH: u32 = 320;
const HEIGHT: u32 = 200;
/// Sequences of a replay that loops every `PASS` frames, starting mid-pass:
/// the first frame of pass 0 is skipped (8, 9), then pass 1 (11, 12).
const PASS: u64 = 10;
const SEQUENCES: [u64; 4] = [8, 9, 11, 12];

/// A blank grey frame with entry id (the camera's sequence) `sequence`.
fn blank_frame(sequence: u64) -> Arc<FrameLease> {
    let format = MediaFormat::new(
        FourCc::GREY,
        Resolution::new(WIDTH, HEIGHT).unwrap(),
        ColorSpace::Unknown,
        ColorRange::Full,
    );
    let layouts = eidos_packed_layouts(FourCc::GREY, WIDTH, HEIGHT, None, None).unwrap();
    let span = layouts.span().unwrap();
    let pool = FramePool::<()>::host(1, BufferSize::new(span, 0)).unwrap();
    let entry = FrameEntry::new(sequence, sequence * 33_000_000, format, layouts);
    Arc::new(pool.acquire(entry).unwrap())
}

fn calibration() -> CameraCalibration {
    CameraCalibration {
        fx: 300.0,
        fy: 300.0,
        cx: f64::from(WIDTH) / 2.0,
        cy: f64::from(HEIGHT) / 2.0,
        width: WIDTH,
        height: HEIGHT,
        ..CameraCalibration::default()
    }
}

/// The map's trajectory epoch on each tick of `live_map` over `sequences`,
/// with `restart_every_frames` set when given (else the default).
fn live_epochs(restart_every_frames: Option<i64>, sequences: &[u64]) -> Vec<u64> {
    let registry = common::registry();
    let mut b = TestGraph::new();
    b.host_frame_input(ports::FRAME, false);
    b.host_input_typed::<CameraCalibration>("calibration", false);
    b.add_node(ids::LIVE_MAP, "node");
    b.from_host(ports::FRAME, "node", "frame");
    b.from_host("calibration", "node", "calibration");
    b.to_host("node", "trajectory", "trajectory");
    if let Some(every) = restart_every_frames {
        b.set_const("node", "restart_every_frames", Lit::Int(every));
    }
    let mut host = common::compile(&registry, b.build());
    let mut epochs = Vec::new();
    for &sequence in sequences {
        common::feed_frame(host.host(), ports::FRAME, &blank_frame(sequence));
        host.host()
            .feed_typed("calibration", Arc::new(calibration()))
            .expect("feed calibration");
        let report = host.step().expect("step");
        assert_eq!(report.faults, 0, "sequence {sequence} faulted: {report:?}");
        let trajectory = host
            .host()
            .take::<eidos_daedalus::mapping::MapTrajectory>("trajectory")
            .expect("take trajectory")
            .expect("trajectory");
        epochs.push(trajectory.epoch);
    }
    epochs
}

/// The number of epoch changes between consecutive ticks.
fn changes(epochs: &[u64]) -> usize {
    epochs.windows(2).filter(|w| w[0] != w[1]).count()
}

/// No config set: the default is 0, so a replay crossing a pass boundary does
/// not restart the map.
#[test]
fn live_map_in_a_graph_with_no_config_set_never_restarts_at_a_pass() {
    let epochs = live_epochs(None, &SEQUENCES);
    assert_eq!(changes(&epochs), 0, "epochs {epochs:?}");
}

/// `restart_every_frames` 0 is off, the same as the default.
#[test]
fn live_map_with_zero_never_restarts() {
    let epochs = live_epochs(Some(0), &SEQUENCES);
    assert_eq!(changes(&epochs), 0, "epochs {epochs:?}");
}

/// N = 10: the skipped first frame of pass 0 (8, 9) and pass 1 (11, 12) give
/// one new epoch, at the first frame of pass 1, and no other.
#[test]
fn live_map_starts_a_new_epoch_once_per_pass() {
    let epochs = live_epochs(Some(PASS as i64), &SEQUENCES);
    assert_eq!(epochs[0], epochs[1], "epochs {epochs:?}");
    assert_eq!(epochs[2], epochs[1] + 1, "epochs {epochs:?}");
    assert_eq!(epochs[3], epochs[2], "epochs {epochs:?}");
    assert_eq!(changes(&epochs), 1, "epochs {epochs:?}");
}

/// Three full passes: one new epoch at each boundary.
#[test]
fn live_map_restarts_at_each_boundary_of_a_long_loop() {
    let sequences: Vec<u64> = (0..35).collect();
    let epochs = live_epochs(Some(PASS as i64), &sequences);
    assert_eq!(changes(&epochs), 3, "epochs {epochs:?}");
}

/// The `dense.map` status epoch on each tick over `sequences`.
fn dense_epochs(restart_every_frames: Option<i64>, sequences: &[u64]) -> Vec<u64> {
    let registry = common::registry();
    let mut b = TestGraph::new();
    b.host_frame_input(ports::FRAME, false);
    b.host_input_typed::<MapPose>("pose", false);
    b.host_input_typed::<CameraCalibration>("calibration", false);
    b.add_node(ids::DENSE_MAP, "node");
    b.from_host(ports::FRAME, "node", "frame");
    b.from_host("pose", "node", "pose");
    b.from_host("calibration", "node", "calibration");
    b.to_host("node", "status", "status");
    if let Some(every) = restart_every_frames {
        b.set_const("node", "restart_every_frames", Lit::Int(every));
    }
    let mut host = common::compile(&registry, b.build());
    let mut epochs = Vec::new();
    for &sequence in sequences {
        common::feed_frame(host.host(), ports::FRAME, &blank_frame(sequence));
        host.host()
            .feed_typed("pose", Arc::new(pose_at(sequence)))
            .expect("feed pose");
        host.host()
            .feed_typed("calibration", Arc::new(calibration()))
            .expect("feed calibration");
        let report = host.step().expect("step");
        assert_eq!(report.faults, 0, "sequence {sequence} faulted: {report:?}");
        let status = host
            .host()
            .take::<eidos_daedalus::dense::DenseStatus>("status")
            .expect("take status")
            .expect("status");
        epochs.push(status.epoch);
    }
    epochs
}

/// A camera at rest at the origin (the mapper needs a pose to key on).
fn pose_at(sequence: u64) -> MapPose {
    let mut pose = MapPose {
        frame: sequence,
        t_ns: (sequence * 33_000_000) as i64,
        sequence,
        state: "tracking",
        ..MapPose::default()
    };
    pose.estimate = Some(eidos_mapping::PoseEstimate {
        reference_from_camera: eidos_calibration::Se3Transform {
            rotation: eidos_calibration::RotationMatrix3 {
                m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            },
            translation: eidos_calibration::Translation3 {
                x: 0.0,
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
        source: "map",
        rms_px: 0.2,
        points: 50,
        hypotheses: Vec::new(),
        chosen: 0,
        why: String::new(),
        rig: None,
    });
    pose
}

/// `dense.map` with no config set: a pass boundary does not drop the volume.
#[test]
fn dense_map_in_a_graph_with_no_config_set_never_restarts_at_a_pass() {
    let epochs = dense_epochs(None, &SEQUENCES);
    assert_eq!(changes(&epochs), 0, "epochs {epochs:?}");
}

/// `dense.map` with N = 10: one new epoch, at the first frame of pass 1.
#[test]
fn dense_map_starts_a_new_epoch_once_per_pass() {
    let epochs = dense_epochs(Some(PASS as i64), &SEQUENCES);
    assert_eq!(epochs[0], epochs[1], "epochs {epochs:?}");
    assert_ne!(epochs[2], epochs[1], "epochs {epochs:?}");
    assert_eq!(epochs[3], epochs[2], "epochs {epochs:?}");
    assert_eq!(changes(&epochs), 1, "epochs {epochs:?}");
}
