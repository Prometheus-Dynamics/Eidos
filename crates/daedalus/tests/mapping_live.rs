//! `mapping.live_map`: the no-config graph, a synthetic run with tags in view
//! (poses, delta sequence numbers, snapshot against the applied deltas), a
//! known layout that aligns the map, and the value shapes of its outputs.

mod common;

use eidos_daedalus::ids;
use std::sync::Arc;

use common::TestGraph;
use daedalus::host::HostValue;
use daedalus_types::Typed;
use eidos_aruco::ArucoDictionaryKind;
use eidos_core::{
    ColorRange, ColorSpace, FourCc, FrameLease, FrameLeaseCompat as _, MediaFormat, Resolution,
    allocate_host_frame, frame_from_visible_bytes,
};
use eidos_daedalus::mapping::{
    LensSetting, MapDelta, MapDeltaLog, MapPoints, MapPose, MapSnapshot, MapTrajectory,
    MappingConfig, MappingState, mapping_live_map as mapping_live_map_impl,
};
use eidos_daedalus::templates::ports;
use eidos_daedalus::types::{
    CameraCalibration, KnownTagPoses, KnownTagValue, Pose3, RejectedMarkers,
};

use common::alloc::{CountingAllocator, allocations_during};

#[global_allocator]
static GLOBAL: CountingAllocator = CountingAllocator;

const WIDTH: u32 = 640;
const HEIGHT: u32 = 400;
const KIND: ArucoDictionaryKind = ArucoDictionaryKind::AprilTag36h11;
/// Focal length in pixels; the principal point is the image centre.
const FOCAL: f64 = 500.0;
/// Depths of the near plane (the tags' plane) and of the background, metres.
const NEAR_M: f64 = 1.2;
const FAR_M: f64 = 3.0;
/// Camera translation per frame, metres along x.
const STEP_M: f64 = 0.01;
/// The tags' side, and their centres on the near plane (metres).
const TAG_SIDE_M: f64 = 0.1651;
const TAG_CENTRES: [(u32, f64, f64); 2] = [(1, -0.2, 0.0), (2, 0.2, 0.0)];

/// Three octaves of smooth value noise, as the feature tests use: corners
/// everywhere, no period.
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

/// The grey level of the tag with `id` at world point (x, y) of the near
/// plane, if the point is on its border or inside it.
fn tag_level(
    grid: &eidos_aruco::BitGrid,
    cells: usize,
    centre: (f64, f64),
    x: f64,
    y: f64,
) -> Option<u8> {
    let half = TAG_SIDE_M / 2.0;
    let (u, v) = (x - (centre.0 - half), y - (centre.1 - half));
    if !(0.0..TAG_SIDE_M).contains(&u) || !(0.0..TAG_SIDE_M).contains(&v) {
        return None;
    }
    let cell = TAG_SIDE_M / cells as f64;
    let (cx, cy) = ((u / cell) as usize, (v / cell) as usize);
    let border = cx == 0 || cy == 0 || cx == cells - 1 || cy == cells - 1;
    let white = !border && grid.bit(cx - 1, cy - 1);
    Some(if white { 240 } else { 15 })
}

/// Frame `index` of a synthetic run: a near plane with two tags and a
/// textured patch, a textured background behind it, and the camera moved
/// `index * STEP_M` along x. Near points shift further per frame than far
/// ones, so the scene has the parallax a moving camera gives.
fn frame(index: usize) -> Arc<FrameLease> {
    frame_at(index as f64 * STEP_M, index)
}

/// The scene from `camera_x` metres along x, as frame `index`.
fn frame_at(camera_x: f64, index: usize) -> Arc<FrameLease> {
    let dictionary = eidos_aruco::dictionary(KIND);
    let cells = usize::from(dictionary.marker_size) + 2;
    let grids: Vec<(u32, (f64, f64), eidos_aruco::BitGrid)> = TAG_CENTRES
        .iter()
        .map(|&(id, x, y)| {
            (
                id,
                (x, y),
                eidos_aruco::BitGrid::from_marker(dictionary, id, 0).expect("marker"),
            )
        })
        .collect();
    let (cx, cy) = (f64::from(WIDTH) / 2.0, f64::from(HEIGHT) / 2.0);
    let format = MediaFormat::new(
        FourCc::R8,
        Resolution::new(WIDTH, HEIGHT).expect("non-zero resolution"),
        ColorSpace::Unknown,
        ColorRange::Full,
    );
    let mut frame =
        allocate_host_frame(format, index as u64 * 500_000_000, None, None).expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data()[..WIDTH as usize].iter_mut().enumerate() {
                let (px, py) = (x as f64, y as f64);
                // The near plane through this pixel, in its world coordinates.
                let near_x = (px - cx) * NEAR_M / FOCAL + camera_x;
                let near_y = (py - cy) * NEAR_M / FOCAL;
                let tag = grids
                    .iter()
                    .find_map(|(_, centre, grid)| tag_level(grid, cells, *centre, near_x, near_y));
                *value = if let Some(level) = tag {
                    level
                } else if near_x.abs() < 0.45 && near_y.abs() < 0.3 {
                    (texture(near_x * 300.0, near_y * 300.0) * 0.8 + 40.0) as u8
                } else {
                    let far_x = (px - cx) * FAR_M / FOCAL + camera_x;
                    let far_y = (py - cy) * FAR_M / FOCAL;
                    (texture(far_x * 300.0 + 97.0, far_y * 300.0 + 31.0) * 0.6 + 100.0) as u8
                };
            }
        });
    Arc::new(frame)
}

fn calibration() -> CameraCalibration {
    CameraCalibration {
        fx: 500.0,
        fy: 500.0,
        cx: f64::from(WIDTH) / 2.0,
        cy: f64::from(HEIGHT) / 2.0,
        width: WIDTH,
        height: HEIGHT,
        ..CameraCalibration::default()
    }
}

/// A test config: the defaults with the tag family of the scene.
fn config() -> MappingConfig {
    MappingConfig {
        dictionary: eidos_daedalus::aruco::Dictionary::AprilTag36h11,
        ..MappingConfig::default()
    }
}

/// One tick's pose, delta, snapshot (when due), delta log and trajectory.
type Tick = (
    Arc<MapPose>,
    Arc<MapDelta>,
    Option<Arc<MapSnapshot>>,
    Arc<MapDeltaLog>,
    Arc<MapTrajectory>,
);

/// Runs `frames` ticks with `calibration` set and `config`; returns the
/// outputs of each.
fn run_with(frames: usize, layout: Option<KnownTagPoses>, config: MappingConfig) -> Vec<Tick> {
    let mut state = MappingState::default();
    let calibration = Some(calibration());
    (0..frames)
        .map(|index| {
            let (pose, delta, snapshot, _timing, log, _saved, trajectory) = mapping_live_map_impl(
                &common::styx_frame(&frame(index)),
                calibration.as_ref(),
                None,
                None,
                None,
                None,
                layout.as_ref(),
                None,
                None,
                config,
                &mut state,
            )
            .expect("tick");
            (pose, delta, snapshot, log, trajectory)
        })
        .collect()
}

/// Runs `frames` ticks with the test config.
fn run(frames: usize, layout: Option<KnownTagPoses>) -> Vec<Tick> {
    run_with(frames, layout, config())
}

/// The node reads a frame the CPU maps uncached (and its pyramid levels)
/// through its host copy: poses and deltas are bit for bit those of the
/// same bytes in host memory.
#[test]
fn uncached_frames_map_exactly_as_host_frames() {
    let run_frames = |uncached: bool| {
        let mut state = MappingState::default();
        (0..12)
            .map(|index| {
                let host = frame(index);
                let Ok(host) = Arc::try_unwrap(host) else {
                    unreachable!("a new frame has one owner")
                };
                let host = Arc::new(common::with_half_level(host));
                let frame = if uncached {
                    Arc::new(common::uncached(&host))
                } else {
                    host
                };
                let (pose, delta, ..) = mapping_live_map_impl(
                    &common::styx_frame(&frame),
                    Some(&calibration()),
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    config(),
                    &mut state,
                )
                .expect("tick");
                // The run id is new per run.
                let delta = MapDelta {
                    run_id: 0,
                    ..(*delta).clone()
                };
                ((*pose).clone(), delta)
            })
            .collect::<Vec<_>>()
    };
    let host = run_frames(false);
    assert!(host.iter().any(|(pose, _)| pose.estimate.is_some()));
    assert_eq!(run_frames(true), host);
}

/// A saved map starts a run that poses on its first frame: the run saves on
/// the rising edge of `save` (once, not on every tick it stays high), and a
/// new run given the bytes poses from the map's tags with no calibration input.
#[test]
fn a_saved_map_starts_a_run_that_poses_on_its_first_frame() {
    let mut state = MappingState::default();
    let mut saved = Vec::new();
    for index in 0..12 {
        // `save` high from frame 9 on: one save, at its rising edge.
        let save = Some(index >= 9);
        let (_, _, _, _, _, out, _) = mapping_live_map_impl(
            &common::styx_frame(&frame(index)),
            Some(&calibration()),
            None,
            None,
            None,
            None,
            None,
            None,
            save,
            config(),
            &mut state,
        )
        .expect("tick");
        if let Some(bytes) = out {
            saved.push(bytes);
        }
    }
    assert_eq!(saved.len(), 1, "one save on the rising edge");
    let map = saved.pop().expect("saved");
    assert!(!map.bytes.is_empty());

    let mut loaded = MappingState::default();
    let (pose, _delta, _snapshot, _timing, _log, out, _) = mapping_live_map_impl(
        &common::styx_frame(&frame(12)),
        None,
        None,
        None,
        None,
        None,
        None,
        Some(Arc::clone(&map)),
        None,
        config(),
        &mut loaded,
    )
    .expect("first tick of the loaded run");
    assert!(out.is_none());
    // The map's tag places the first frame, as a candidate: it is not output
    // until independent evidence confirms it, and it is not a bootstrap.
    assert_eq!(pose.state, "lost", "reason: {}", pose.reason);
    assert_eq!(pose.reason, "relocalization candidate, not verified yet");
    assert!(
        pose.estimate.is_none(),
        "no pose before the candidate is confirmed"
    );
    let (pose, _delta, snapshot, _timing, _log, _out, _) = mapping_live_map_impl(
        &common::styx_frame(&frame(13)),
        None,
        None,
        None,
        None,
        None,
        None,
        Some(Arc::clone(&map)),
        None,
        config(),
        &mut loaded,
    )
    .expect("second tick of the loaded run");
    assert_eq!(pose.state, "relocalized", "reason: {}", pose.reason);
    assert!(pose.estimate.is_some(), "posed on the second frame");
    let snapshot = snapshot.expect("the first tick takes a snapshot");
    assert_eq!(snapshot.snapshot.tags.len(), TAG_CENTRES.len());
}

/// The mapper's delta of a node delta (the records, as the node emits them).
fn mapper_delta(delta: &MapDelta) -> eidos_mapping::MapDelta {
    eidos_mapping::MapDelta {
        seq: delta.seq,
        run_id: delta.run_id,
        points: delta.points.points.clone(),
        removed_point_ids: delta.removed_point_ids.clone(),
        new_keyframes: delta.keyframes.iter().map(|k| k.frame).collect(),
        poses: delta.poses.clone(),
        tags: delta.tags.clone(),
        loop_corrections: delta.loop_corrections.clone(),
    }
}

/// Plays a consumer that holds the last snapshot and reads each tick's delta
/// log: a log that is not truncated must start right after that snapshot, and
/// on a snapshot tick the snapshot must equal the snapshot plus the log. The
/// consumer starts from the empty map, so the first log is checked too.
/// Returns the number of log checks made and of truncated logs seen.
fn check_delta_logs(runs: &[Tick]) -> (usize, usize) {
    let mut base = eidos_mapping::MapSnapshot::empty(
        eidos_mapping::CalibrationInfo::default(),
        calibration().calibration(),
        config().tag_size_m,
    );
    let (mut checked, mut truncated) = (0, 0);
    for (_, delta, snapshot, log, _) in runs {
        if log.truncated {
            truncated += 1;
        } else {
            assert_eq!(log.from_seq, base.seq + 1, "log does not follow the base");
            assert_eq!(log.to_seq, delta.seq, "log does not end at this tick");
            assert_eq!(log.run_id, delta.run_id);
            checked += 1;
        }
        if let Some(snapshot) = snapshot {
            if !log.truncated {
                let mut applied = base.clone();
                applied.apply(&mapper_delta(&log.changes));
                let target = &snapshot.snapshot;
                assert_eq!(applied.seq, target.seq);
                assert_eq!(
                    applied.points, target.points,
                    "points at seq {}",
                    target.seq
                );
                assert_eq!(applied.keyframe_poses, target.keyframe_poses);
                assert_eq!(applied.keyframes, target.keyframes);
                assert_eq!(applied.tags, target.tags);
            }
            base = snapshot.snapshot.clone();
        }
    }
    (checked, truncated)
}

/// The no-config graph: a frame in, and the four outputs out, on the
/// defaults. Without a calibration the first ticks calibrate, and say so.
#[test]
fn the_node_runs_in_a_graph_with_no_config_set() {
    let registry = common::registry();
    let mut b = TestGraph::new();
    b.host_frame_input(ports::FRAME, false);
    b.add_node(ids::LIVE_MAP, "node");
    b.from_host(ports::FRAME, "node", "frame");
    for output in ["pose", "delta", "snapshot", "timing", "delta_log"] {
        b.to_host("node", output, output);
    }
    let mut host = common::compile(&registry, b.build());
    for index in 0..3 {
        common::feed_frame(host.host(), ports::FRAME, &frame(index));
        let report = host
            .step()
            .unwrap_or_else(|error| panic!("tick {index}: {error}"));
        assert_eq!(report.faults, 0, "tick {index} faulted: {report:?}");
        let pose = host
            .host()
            .take::<MapPose>("pose")
            .expect("take pose")
            .expect("pose");
        assert_eq!(pose.state, "bootstrapping");
        assert!(pose.reason.starts_with("calibrating"), "{}", pose.reason);
        assert!(pose.estimate.is_none());
        host.host()
            .take_value("delta")
            .expect("take delta")
            .expect("delta");
        host.host()
            .take_value("timing")
            .expect("take timing")
            .expect("timing");
        host.host()
            .take_value("delta_log")
            .expect("take delta_log")
            .expect("delta_log");
    }
}

/// An uncalibrated camera (`fx` and `fy` 0, the default) is no calibration:
/// pushed on the `calibration` input, the node self-calibrates and says so.
#[test]
fn a_zero_calibration_input_is_absent_and_the_node_calibrates() {
    let registry = common::registry();
    let mut b = TestGraph::new();
    b.host_frame_input(ports::FRAME, false);
    b.host_input_typed::<CameraCalibration>("calibration", false);
    b.add_node(ids::LIVE_MAP, "node");
    b.from_host(ports::FRAME, "node", "frame");
    b.from_host("calibration", "node", "calibration");
    for output in ["pose", "delta", "snapshot", "timing", "delta_log"] {
        b.to_host("node", output, output);
    }
    let mut host = common::compile(&registry, b.build());
    for index in 0..2 {
        common::feed_frame(host.host(), ports::FRAME, &frame(index));
        host.host()
            .feed_typed("calibration", Arc::new(CameraCalibration::default()))
            .expect("feed calibration");
        let report = host
            .step()
            .unwrap_or_else(|error| panic!("tick {index}: {error}"));
        assert_eq!(report.faults, 0, "tick {index} faulted: {report:?}");
        let pose = host
            .host()
            .take::<MapPose>("pose")
            .expect("take pose")
            .expect("pose");
        assert!(
            pose.reason
                .starts_with(&format!("calibrating {}/7200 frames", index + 1)),
            "{}",
            pose.reason
        );
        assert!(pose.camera.is_none());
        assert!(!pose.calibration.estimated);
        host.host()
            .take_value("delta")
            .expect("take delta")
            .expect("delta");
        host.host()
            .take_value("timing")
            .expect("take timing")
            .expect("timing");
        host.host()
            .take_value("delta_log")
            .expect("take delta_log")
            .expect("delta_log");
    }
}

/// A known camera is reported as the camera the mapper runs with, not
/// estimated. A camera that slides parallel to its fronto-parallel tags gives
/// the self-calibration no tilt to fit from: the window stays open (refusing
/// at each cap and starting again), and the camera is not reported as estimated.
#[test]
fn the_camera_is_reported_known_or_estimated() {
    let known = run(3, None);
    let (pose, ..) = known.last().expect("tick");
    let camera = pose.camera.expect("a known camera is reported");
    assert_eq!(camera.intrinsics.fx, 500.0);
    assert_eq!(camera.lens_model, eidos_calibration::LensModel::Pinhole);
    assert!(!pose.calibration.estimated);
    // The image size the intrinsics are for, and the self-calibration state.
    assert_eq!(
        (pose.calibration.width, pose.calibration.height),
        (WIDTH as usize, HEIGHT as usize)
    );
    assert_eq!(
        (pose.calibration.revision, pose.calibration.converged),
        (0, false)
    );

    let mut state = MappingState::default();
    // A fixed pinhole, so the lens choice does not decide the test.
    let config = MappingConfig {
        lens_model: LensSetting::Pinhole,
        ..config()
    };
    let mut last_reason = String::new();
    for index in 0..240 {
        let (pose, ..) = mapping_live_map_impl(
            &common::styx_frame(&frame(index)),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            config,
            &mut state,
        )
        .expect("tick");
        assert!(!pose.calibration.estimated, "tick {index}: {}", pose.reason);
        last_reason = pose.reason.clone();
    }
    assert!(last_reason.starts_with("calibrating"), "{last_reason}");
}

/// With tags in view the mapper reaches tracking, every tick gets a delta
/// with the next sequence number, and the snapshot equals the deltas applied
/// in order.
#[test]
fn a_synthetic_run_tracks_and_its_snapshot_is_the_applied_deltas() {
    let runs = run(40, None);
    assert!(
        runs.iter()
            .any(|(pose, _, _, _, _)| pose.state == "tracking"),
        "the mapper never reached tracking"
    );
    let posed = runs
        .iter()
        .filter(|(pose, _, _, _, _)| pose.estimate.is_some())
        .count();
    assert!(posed >= 20, "only {posed} of 40 frames posed");

    let mut applied = eidos_mapping::MapSnapshot::empty(
        eidos_mapping::CalibrationInfo::default(),
        calibration().calibration(),
        config().tag_size_m,
    );
    let mut last_seq = 0;
    let mut last_snapshot = None;
    for (_, delta, snapshot, _, _) in &runs {
        assert_eq!(delta.seq, last_seq + 1, "delta sequence numbers jump");
        last_seq = delta.seq;
        applied.apply(&eidos_mapping::MapDelta {
            seq: delta.seq,
            run_id: delta.run_id,
            points: delta.points.points.clone(),
            removed_point_ids: delta.removed_point_ids.clone(),
            new_keyframes: delta.keyframes.iter().map(|k| k.frame).collect(),
            poses: delta.poses.clone(),
            tags: delta.tags.clone(),
            loop_corrections: delta.loop_corrections.clone(),
        });
        if let Some(snapshot) = snapshot {
            last_snapshot = Some(Arc::clone(snapshot));
        }
    }
    let snapshot = last_snapshot.expect("a snapshot at 2 Hz on 0.5 s frames");
    assert_eq!(snapshot.snapshot.seq, applied.seq);
    assert_eq!(snapshot.snapshot.points, applied.points);
    assert_eq!(snapshot.snapshot.keyframe_poses, applied.keyframe_poses);
    assert_eq!(snapshot.snapshot.keyframes, applied.keyframes);
    assert_eq!(snapshot.snapshot.tags, applied.tags);
}

/// A known layout of the tags the run placed aligns the second run's map to
/// it: `aligned`, with both tags matched and a small residual.
#[test]
fn a_known_layout_aligns_the_map() {
    let first = run(40, None);
    let placed = first
        .iter()
        .rev()
        .find_map(|(_, _, snapshot, _, _)| snapshot.clone())
        .expect("a snapshot")
        .snapshot
        .tags
        .clone();
    assert!(
        placed.iter().any(|record| record.covariance[3][3] > 0.0),
        "the snapshot's tags carry no placement covariance"
    );
    let mut tags: Vec<KnownTagValue> = Vec::new();
    for record in placed {
        if tags.iter().all(|tag| tag.id != record.id) {
            // The snapshot's placement covariance goes back in with the pose.
            tags.push(KnownTagValue {
                id: record.id,
                side: config().tag_size_m,
                reference_from_tag: Pose3::from_se3(&record.pose),
                placement_covariance: Some(record.covariance.iter().flatten().copied().collect()),
                placement_sigma_m: None,
                placement_sigma_rad: None,
            });
        }
    }
    assert!(tags.len() >= 2, "the first run placed {} tags", tags.len());
    let layout = KnownTagPoses { tags };
    let second = run(40, Some(layout));
    let (pose, _, _, _, _) = second.last().expect("frames");
    assert!(pose.alignment.aligned, "the map did not align");
    assert!(pose.alignment.matched_tags >= 2);
    assert!(
        pose.alignment.residual_m < 0.05,
        "residual {}",
        pose.alignment.residual_m
    );
}

/// The trajectory port read every third tick only (a consumer that keeps
/// the latest value): its logs of the last ticks rebuild the same whole
/// trajectory as reading every tick, through a layout alignment that moves
/// every frame, and its keyframes are the snapshot's keyframe poses.
#[test]
fn the_trajectory_port_rebuilds_the_whole_trajectory() {
    let first = run(40, None);
    let placed = first
        .iter()
        .rev()
        .find_map(|(_, _, snapshot, _, _)| snapshot.clone())
        .expect("a snapshot")
        .snapshot
        .tags
        .clone();
    let layout = KnownTagPoses {
        tags: placed
            .iter()
            .map(|record| KnownTagValue {
                id: record.id,
                side: config().tag_size_m,
                reference_from_tag: Pose3::from_se3(&record.pose),
                placement_covariance: None,
                placement_sigma_m: None,
                placement_sigma_rad: None,
            })
            .collect(),
    };
    let mut every = MappingConfig {
        snapshot_hz: 100.0,
        ..config()
    };
    every.dictionary = config().dictionary;
    let runs = run_with(40, Some(layout), every);
    let mut consumer = eidos_mapping::StreamedTrajectory::default();
    let mut every_tick = eidos_mapping::StreamedTrajectory::default();
    let mut epoch = None;
    let mut corrections = 0;
    for (k, (_, _, snapshot, _, trajectory)) in runs.iter().enumerate() {
        if *epoch.get_or_insert(trajectory.epoch) != trajectory.epoch {
            consumer.clear();
            every_tick.clear();
            epoch = Some(trajectory.epoch);
        }
        corrections = corrections.max(trajectory.changes.corrections.len());
        every_tick.apply(&trajectory.changes);
        if k % 3 == 2 || k + 1 == runs.len() {
            consumer.apply(&trajectory.changes);
        }
        if k + 1 == runs.len() {
            let snapshot = snapshot.as_ref().expect("a snapshot every tick");
            // Reading every third tick misses nothing.
            assert_eq!(consumer, every_tick);
            assert!(consumer.poses().len() > snapshot.snapshot.keyframe_poses.len());
            // The rebuilt keyframes are the snapshot's keyframe poses.
            for k in &snapshot.snapshot.keyframe_poses {
                let p = consumer
                    .poses()
                    .iter()
                    .find(|p| p.frame == k.frame)
                    .expect("a streamed keyframe");
                let (a, b) = (p.pose.translation, k.pose.translation);
                let d = ((a.x - b.x).powi(2) + (a.y - b.y).powi(2) + (a.z - b.z).powi(2)).sqrt();
                assert!(d < 1e-9, "keyframe {} {d} m off", k.frame);
            }
        }
    }
    assert!(corrections > 0, "nothing was corrected");
    let HostValue::Struct(fields) = runs[39].4.to_host_value() else {
        panic!("trajectory is not a struct");
    };
    let names: Vec<&str> = fields.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(
        names,
        [
            "run_id",
            "epoch",
            "from_seq",
            "to_seq",
            "poses",
            "corrections"
        ]
    );
    assert_eq!(MapTrajectory::KEY.as_str(), "eidos:map_trajectory");
}

/// The delta log on the default snapshot rate: a log merges the deltas since
/// the previous snapshot (several per log), and every snapshot tick the
/// consumer's last snapshot plus the log is the new snapshot.
#[test]
fn the_delta_log_merges_the_deltas_since_the_snapshot() {
    // A snapshot every 4 frames (0.5 Hz on 0.5 s frames).
    let config = MappingConfig {
        snapshot_hz: 0.5,
        ..config()
    };
    let runs = run_with(40, None, config);
    let (checked, truncated) = check_delta_logs(&runs);
    assert_eq!(truncated, 0, "a log truncated with the default caps");
    assert!(checked >= 36, "only {checked} log checks");
    let longest = runs.iter().map(|(_, _, _, log, _)| log.count).max();
    assert!(longest >= Some(3), "logs never merged more than one delta");
}

/// A log that goes over its cap is flagged until the next snapshot, and the
/// logs after that snapshot are checked again.
#[test]
fn a_full_delta_log_is_flagged_until_the_next_snapshot() {
    let config = MappingConfig {
        snapshot_hz: 0.5,
        delta_log_max_count: 2,
        ..config()
    };
    let runs = run_with(40, None, config);
    let (checked, truncated) = check_delta_logs(&runs);
    assert!(truncated > 0, "no log was truncated at a cap of 2");
    assert!(checked > 0, "no log was checked after a snapshot");
    for (_, _, _, log, _) in &runs {
        assert!(log.count <= 2 || log.truncated);
    }
}

/// Rejected or refined corners without the detections they belong to are
/// refused: the node takes the detector's three outputs together.
#[test]
fn rejected_markers_need_their_detections() {
    let mut state = MappingState::default();
    let result = mapping_live_map_impl(
        &common::styx_frame(&frame(0)),
        Some(&calibration()),
        None,
        Some(Arc::new(RejectedMarkers::default())),
        None,
        None,
        None,
        None,
        None,
        config(),
        &mut state,
    );
    assert!(result.is_err());
}

/// A delta's packed point buffer decodes to the arrays it was packed from,
/// and a pose without an estimate keeps the same shape with `valid: false`.
#[test]
fn the_outputs_serialize_to_their_documented_shapes() {
    let delta = MapDelta {
        run_id: 7,
        seq: 1,
        points: MapPoints {
            points: eidos_mapping::PointBuffer {
                ids: vec![3, 7],
                xyz: vec![0.5, -0.25, 2.0, 1.0, 0.0, 4.5],
                observations: vec![2, 9],
                grey: vec![40, 201],
            },
        },
        ..MapDelta::default()
    };
    let HostValue::Struct(fields) = delta.to_host_value() else {
        panic!("delta is not a struct");
    };
    let points = fields
        .iter()
        .find(|(name, _)| name == "points")
        .and_then(|(_, value)| match value {
            HostValue::Struct(points) => Some(points),
            _ => None,
        })
        .expect("points");
    let bytes = |name: &str| -> Vec<u8> {
        points
            .iter()
            .find(|(k, _)| k == name)
            .and_then(|(_, value)| match value {
                HostValue::List(items) => Some(
                    items
                        .iter()
                        .map(|v| match v {
                            HostValue::Int(b) => *b as u8,
                            other => panic!("expected byte int, got {other:?}"),
                        })
                        .collect(),
                ),
                _ => None,
            })
            .expect(name)
    };
    let ids: Vec<u32> = bytes("ids")
        .as_chunks::<4>()
        .0
        .iter()
        .map(|c| u32::from_le_bytes(*c))
        .collect();
    let xyz: Vec<f32> = bytes("xyz")
        .as_chunks::<4>()
        .0
        .iter()
        .map(|c| f32::from_le_bytes(*c))
        .collect();
    let observations: Vec<u16> = bytes("observations")
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| u16::from_le_bytes(*c))
        .collect();
    assert_eq!(ids, delta.points.points.ids);
    assert_eq!(xyz, delta.points.points.xyz);
    assert_eq!(observations, delta.points.points.observations);
    assert_eq!(bytes("grey"), delta.points.points.grey);

    let pose = MapPose::default();
    let HostValue::Struct(fields) = pose.to_host_value() else {
        panic!("pose is not a struct");
    };
    assert!(
        fields
            .iter()
            .any(|(name, value)| name == "valid" && *value == HostValue::Bool(false))
    );
}

/// A mapper that fails past recovery (injected: three frames) is never given
/// up: it is rebuilt after a backoff (250, 500, 1000 ms of frame time), the
/// node putting out a waiting pose meanwhile, and the rebuilt one maps.
#[test]
fn a_failed_mapper_is_rebuilt_after_its_backoff() {
    let mut state = MappingState::default();
    state.inject_mapper_faults(3);
    let mut errors = Vec::new();
    for index in 0..25usize {
        let base = frame(index);
        let pixels = common::visible_bytes(&base);
        // 100 ms apart.
        let f = frame_from_visible_bytes(*base.format(), index as u64 * 100_000_000, &pixels)
            .expect("frame");
        let result = mapping_live_map_impl(
            &common::styx_frame(&f),
            Some(&calibration()),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            config(),
            &mut state,
        );
        match result {
            Err(_) => errors.push(index),
            Ok((pose, ..)) => {
                let waiting = pose.reason.contains("mapper failed");
                assert_eq!(waiting, index < 18, "frame {index}: {}", pose.reason);
            }
        }
    }
    assert_eq!(errors, [0, 3, 8], "the failed frames");
    assert_eq!(state.mapper_builds(), 4);
}

/// Tags and the live map on one core, once the map has seen the whole of a
/// back-and-forth sweep: no tick allocates. The camera sweeps the scene
/// forward and back (`SWEEP` frames each way). Revisits add no map keyframes
/// and no budget cells, but the tag map's refit samples a log of every
/// keyframe's sightings, whose sampled views grow until the log holds twice
/// the refit's 150 keyframes (1500 frames); after `WARM_SWEEPS` (1800 frames)
/// the ticks of the next sweeps make no heap allocation (frames are made, and
/// outputs dropped, outside the counted call). The node is called directly:
/// the Daedalus runtime's own per-tick allocations are upstream's. About
/// 3 minutes at the test profile's opt-level 1, so it runs in release (CI's
/// `release-tests` job).
#[test]
#[ignore = "2,000 ticks: the release job runs it (cargo test --release -- --ignored)"]
fn tags_and_the_live_map_allocate_nothing_once_warm() {
    const SWEEP: usize = 30;
    const WARM_SWEEPS: usize = 30;
    const MEASURED_SWEEPS: usize = 4;
    let position = |tick: usize| {
        let phase = tick % (2 * SWEEP);
        let step = if phase < SWEEP {
            phase
        } else {
            2 * SWEEP - phase
        };
        step as f64 * STEP_M
    };
    let mut state = MappingState::default();
    let calibration = Some(calibration());
    let config = config();
    let mut counts = Vec::new();
    for tick in 0..(WARM_SWEEPS + MEASURED_SWEEPS) * 2 * SWEEP {
        let image = frame_at(position(tick), tick);
        let (count, result) = allocations_during(|| {
            mapping_live_map_impl(
                &common::styx_frame(&image),
                calibration.as_ref(),
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                config,
                &mut state,
            )
        });
        let outputs = result.expect("tick");
        drop(outputs);
        if tick >= WARM_SWEEPS * 2 * SWEEP {
            counts.push((tick, count));
        }
    }
    let allocating: Vec<_> = counts.iter().filter(|(_, count)| *count > 0).collect();
    assert!(
        allocating.is_empty(),
        "{} of {} warm ticks allocate: {:?}",
        allocating.len(),
        counts.len(),
        &allocating[..allocating.len().min(20)]
    );
}
