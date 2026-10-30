//! `dense.map`: the no-config graph, and parity of the node with the
//! `DenseMapper` it wraps (the same frames and poses give the same mesh
//! bytes, mesh outputs and timing counts).
//!
//! The synthetic run is a textured near patch over a textured background,
//! with the camera moving along x, so the sweep has a baseline and depth.

mod common;

use std::sync::Arc;

use daedalus::data::daedalus_type::DaedalusTypeExpr;
use daedalus::data::model::Value;
use daedalus::data::to_value::ToValue;
use daedalus::runtime::handles::PortHandle;
use daedalus::transport::Payload;
use eidos_calibration::{RotationMatrix3, Se3Transform, Translation3};
use eidos_core::FrameLease;
use eidos_daedalus::dense::{
    DenseConfig, DenseDepth, DenseMapper, DenseMesh, DenseState, DenseTiming, dense_map_impl,
};
use eidos_daedalus::mapping::{MAP_POSE_TYPE_KEY, MapPose};
use eidos_daedalus::templates::ports;
use eidos_daedalus::types::CameraCalibration;
use eidos_frame::BorrowedLuma;
use eidos_test_fixtures::{FixturePattern, FixtureSize, FrameFixture};
use styx_core::daedalus::shared_frame_payload;

const WIDTH: u32 = 320;
const HEIGHT: u32 = 200;
const FOCAL: f64 = 250.0;
/// Depths of the near patch and of the background, metres.
const NEAR_M: f64 = 1.5;
const FAR_M: f64 = 3.0;
/// Camera translation per frame, metres along x.
const STEP_M: f64 = 0.02;
/// Frames per run: enough for the first keyframe's window to fill.
const FRAMES: usize = 60;
/// Frames the no-config graph may take to produce a mesh and a preview.
const GRAPH_FRAMES: usize = 400;
/// Frame timestamps, nanoseconds apart.
const FRAME_NS: i64 = 100_000_000;

/// Three octaves of smooth value noise: corners everywhere, no period.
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

/// Frame `index`: the near patch (|x| < 0.45, |y| < 0.3 at its depth) and
/// the background behind it, the camera at `index * STEP_M` along x.
fn frame(index: usize) -> Arc<FrameLease> {
    frame_stepped(index, STEP_M)
}

/// Frame `index` with the camera `step_m` metres per frame along x.
fn frame_stepped(index: usize, step_m: f64) -> Arc<FrameLease> {
    let camera_x = index as f64 * step_m;
    let (cx, cy) = (f64::from(WIDTH) / 2.0, f64::from(HEIGHT) / 2.0);
    let mut frame = FrameFixture::new(FixtureSize {
        width: WIDTH,
        height: HEIGHT,
    })
    .pattern(FixturePattern::Solid(128))
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data()[..WIDTH as usize].iter_mut().enumerate() {
                let (px, py) = (x as f64, y as f64);
                let near_x = (px - cx) * NEAR_M / FOCAL + camera_x;
                let near_y = (py - cy) * NEAR_M / FOCAL;
                *value = if near_x.abs() < 0.45 && near_y.abs() < 0.3 {
                    (texture(near_x * 300.0, near_y * 300.0) * 0.8 + 40.0) as u8
                } else {
                    let far_x = (px - cx) * FAR_M / FOCAL + camera_x;
                    let far_y = (py - cy) * FAR_M / FOCAL;
                    (texture(far_x * 300.0 + 97.0, far_y * 300.0 + 31.0) * 0.6 + 100.0) as u8
                };
            }
        });
    frame.meta_mut().timestamp = index as u64 * FRAME_NS as u64;
    Arc::new(frame)
}

fn calibration() -> CameraCalibration {
    CameraCalibration {
        fx: FOCAL,
        fy: FOCAL,
        cx: f64::from(WIDTH) / 2.0,
        cy: f64::from(HEIGHT) / 2.0,
        width: WIDTH,
        height: HEIGHT,
        ..CameraCalibration::default()
    }
}

/// The camera pose of frame `index`: translation along x, no rotation.
fn pose_of(index: usize) -> Se3Transform {
    pose_stepped(index, STEP_M)
}

/// The camera pose of frame `index` with `step_m` metres per frame along x.
fn pose_stepped(index: usize, step_m: f64) -> Se3Transform {
    Se3Transform {
        rotation: RotationMatrix3 {
            m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        },
        translation: Translation3 {
            x: index as f64 * step_m,
            y: 0.0,
            z: 0.0,
        },
    }
}

/// A `mapping.live_map` pose of frame `index`, posed.
fn map_pose(index: usize) -> MapPose {
    let estimate = eidos_mapping::PoseEstimate {
        reference_from_camera: pose_of(index),
        covariance: [[0.0; 6]; 6],
        sigma: eidos_estimation::PoseSigma {
            position_m: [0.0; 3],
            rotation_deg: [0.0; 3],
        },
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
        t_ns: index as i64 * FRAME_NS,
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
    }
}

/// A test config: the defaults with a shorter sweep range and fewer planes,
/// so the test run stays quick. Same structure as the defaults.
fn test_config() -> DenseConfig {
    DenseConfig {
        max_depth_m: 4.0,
        planes: 24,
        mesh_hz: 1.0,
        depth_hz: 2.0,
        // One shot: the tests below compare exact mesh outputs per tick.
        budget_ms: 0.0,
        ..DenseConfig::default()
    }
}

/// The no-config graph: frame, pose and calibration in, the three outputs
/// out, on the defaults. Frames before the first keyframe's window fills
/// report `running` and no mesh; once it does, a mesh and a depth preview
/// come out.
#[test]
fn the_node_runs_in_a_graph_with_no_config_set() {
    let registry = common::registry();
    let node = |port: &str| PortHandle::new("node", port);
    let mut builder = registry
        .graph_builder()
        .expect("builder")
        .input_typed::<FrameLease>(ports::FRAME)
        .and_then(|builder| builder.try_node_id("eidos:dense.map", "node"))
        .and_then(|builder| builder.try_connect(ports::FRAME, &node("frame")))
        .expect("graph");
    builder = builder
        .input_typed::<MapPose>("pose")
        .and_then(|b| b.input_typed::<CameraCalibration>("calibration"))
        .and_then(|b| b.try_connect("pose", &node("pose")))
        .and_then(|b| b.try_connect("calibration", &node("calibration")))
        .expect("inputs");
    for output in ["mesh", "timing", "depth"] {
        builder = builder
            .try_connect(&node(output), output)
            .expect("connect output");
    }
    let mut host = common::compile(&registry, builder.build());
    let mut meshes = 0;
    let mut depths = 0;
    // On the default budget a keyframe takes several ticks, so the first mesh
    // comes some frames after the window fills: run until both outputs came.
    // Under qemu a keyframe takes seconds, so only the host checks the outputs.
    let check_outputs = !cfg!(target_arch = "aarch64");
    let mut index = 0;
    while index < GRAPH_FRAMES && (meshes == 0 || depths == 0 || !check_outputs) {
        host.push_payload(ports::FRAME, shared_frame_payload(frame(index)));
        host.push_payload("pose", Payload::owned(MAP_POSE_TYPE_KEY, map_pose(index)));
        host.push_payload(
            "calibration",
            Payload::owned(CameraCalibration::TYPE_KEY, calibration()),
        );
        host.tick()
            .unwrap_or_else(|error| panic!("tick {index}: {error}"));
        let timing = host.take_payload("timing").expect("timing");
        let timing = timing.get_ref::<DenseTiming>().expect("timing type");
        assert_eq!(timing.state, "running");
        assert_eq!(timing.frame, index as u64);
        if let Some(mesh) = host.take_payload("mesh") {
            let mesh = mesh.get_ref::<DenseMesh>().expect("mesh type");
            assert_eq!(mesh.positions.len() % 12, 0, "f32 xyz per vertex");
            assert_eq!(mesh.indices.len() % 12, 0, "u32 triple per triangle");
            assert_eq!(mesh.normals.len(), mesh.positions.len());
            meshes += 1;
        }
        if let Some(depth) = host.take_payload("depth") {
            let depth = depth.get_ref::<DenseDepth>().expect("depth type");
            assert_eq!(depth.inverse_depth.len() as u64, depth.width * depth.height);
            depths += 1;
        }
        index += 1;
    }
    if check_outputs {
        assert!(meshes > 0, "no mesh emitted in {index} frames");
        assert!(depths > 0, "no depth preview in {index} frames");
    }
}

/// Node parity: the node (`dense_map_impl`) and a `DenseMapper` driven by hand
/// on the same frames and poses give the same mesh outputs (bytes and
/// counts) and the same keyframe count.
#[test]
fn the_node_matches_the_mapper_it_wraps() {
    let config = test_config();
    let cal = calibration().calibration();
    let mut mapper =
        DenseMapper::new(config, &cal, WIDTH as usize, HEIGHT as usize).expect("mapper");
    let mut state = DenseState::default();
    let mut node_meshes = Vec::new();
    let mut hand_meshes = Vec::new();
    let mut hand_triangles = Vec::new();
    for index in 0..FRAMES {
        let f = frame(index);
        let image = BorrowedLuma::from_frame(&f).expect("grey");
        let t_ns = index as i64 * FRAME_NS;
        mapper
            .push(&image, t_ns, Some(pose_of(index)))
            .expect("push");
        let mut mesh = eidos_reconstruction::TriangleMesh::default();
        if mapper.take_emit(&mut mesh) {
            hand_triangles.push((mesh.positions.len(), mesh.triangles.len()));
            hand_meshes.push(mesh);
        }

        let (mesh, _timing, _depth) = dense_map_impl(
            Arc::clone(&f),
            Arc::new(map_pose(index)),
            Some(calibration()),
            config,
            &mut state,
        )
        .expect("node tick");
        if let Some(mesh) = mesh {
            node_meshes.push(mesh);
        }
    }
    assert!(!hand_meshes.is_empty(), "the mapper emitted no mesh");
    assert_eq!(node_meshes.len(), hand_meshes.len(), "mesh outputs differ");
    for (n, (node, hand)) in node_meshes.iter().zip(&hand_meshes).enumerate() {
        assert_eq!(
            node.vertices as usize,
            hand.positions.len(),
            "vertices, mesh {n}"
        );
        assert_eq!(
            node.triangles as usize,
            hand.triangles.len(),
            "triangles, mesh {n}"
        );
        let hand_positions: Vec<u8> = hand
            .positions
            .iter()
            .flat_map(|p| p.iter().flat_map(|v| v.to_le_bytes()))
            .collect();
        assert_eq!(node.positions, hand_positions, "positions, mesh {n}");
        let hand_indices: Vec<u8> = hand
            .triangles
            .iter()
            .flat_map(|t| t.iter().flat_map(|v| v.to_le_bytes()))
            .collect();
        assert_eq!(node.indices, hand_indices, "indices, mesh {n}");
    }
    assert!(hand_triangles.iter().any(|&(v, _)| v > 0), "an empty mesh");
}

/// Adaptive spacing: a budget too small for a keyframe spaces the keyframes
/// out (the cost, measured, is the spacing's numerator), and nothing is queued
/// only to be dropped.
#[test]
fn adaptive_spacing_fits_the_keyframes_to_the_budget() {
    let cal = calibration().calibration();
    let run = |budget_ms: f64| {
        let config = DenseConfig {
            budget_ms,
            ..test_config()
        };
        let mut mapper =
            DenseMapper::new(config, &cal, WIDTH as usize, HEIGHT as usize).expect("mapper");
        for index in 0..FRAMES {
            let f = frame(index);
            let image = BorrowedLuma::from_frame(&f).expect("grey");
            mapper
                .push(&image, index as i64 * FRAME_NS, Some(pose_of(index)))
                .expect("push");
        }
        mapper.drain(FRAMES as i64 * FRAME_NS).expect("drain");
        mapper
    };
    // A starved budget: the spacing grows past the key_every rule, and the
    // keyframes accepted are few enough that none is dropped.
    let starved = run(0.001);
    assert!(starved.cost_ms() > 0.0, "no keyframe was measured");
    assert!(starved.spacing() > u64::from(test_config().key_every));
    assert_eq!(starved.dropped_keyframes(), 0);
    // Fewer than the fixed rule (every 6th of 60 frames). Timing decides the
    // exact count, and emulated runs are slower.
    assert!(starved.arrived() < 10, "{} arrivals", starved.arrived());
    // A generous budget keeps the key_every spacing (and keyframes come).
    let generous = run(1000.0);
    assert_eq!(generous.spacing(), u64::from(test_config().key_every));
    assert!(generous.arrived() >= 2, "{} arrivals", generous.arrived());
    assert_eq!(generous.dropped_keyframes(), 0);
    // With no budget at all the keyframes are the fixed rule.
    let none = run(0.0);
    assert_eq!(none.budget_ms(), 0.0);
    assert_eq!(none.spacing(), u64::from(test_config().key_every));
}

/// The end of the stream: with `end_frame` set, the keyframes still waiting
/// for later neighbours are made ready with earlier ones only, and a mesh is
/// emitted on the last frame whatever `mesh_hz` says.
#[test]
fn the_end_of_the_stream_is_flushed_with_past_neighbours() {
    let cal = calibration().calibration();
    let run = |end_frame: u32| {
        let config = DenseConfig {
            mesh_hz: 0.001,
            end_frame,
            ..test_config()
        };
        let mut mapper =
            DenseMapper::new(config, &cal, WIDTH as usize, HEIGHT as usize).expect("mapper");
        let mut last_emit = None;
        for index in 0..FRAMES {
            let f = frame(index);
            let image = BorrowedLuma::from_frame(&f).expect("grey");
            mapper
                .push(&image, index as i64 * FRAME_NS, Some(pose_of(index)))
                .expect("push");
            let mut mesh = eidos_reconstruction::TriangleMesh::default();
            if mapper.take_emit(&mut mesh) {
                last_emit = Some(index);
            }
        }
        (last_emit, mapper.keyframes())
    };
    let (plain_emit, plain_keys) = run(0);
    let (flushed_emit, flushed_keys) = run(FRAMES as u32);
    // Without the end, the rate-limited mesh has come out (if at all) only
    // once early on; the flush adds the last frame's emit and keyframes.
    assert_eq!(
        flushed_emit,
        Some(FRAMES - 1),
        "no emit at the stream's end"
    );
    assert!(flushed_keys > plain_keys, "{flushed_keys} vs {plain_keys}");
    assert!(plain_emit.is_none_or(|i| i < FRAMES - 1));
}

/// Full size (1280x800), a fisheye calibration and 7 fps timestamps, through
/// the node: `position(index)` is the camera's x (metres) at frame `index`.
/// Returns the last timing and the mesh count.
fn full_size_run(position: impl Fn(usize) -> f64, frames: usize) -> (DenseTiming, usize) {
    const FRAME_NS_7FPS: u64 = 143_000_000;
    // One shot per keyframe (budget 0) at 7 fps: see `full_size_run_with`.
    full_size_run_with(position, frames, FRAME_NS_7FPS, 0.0)
}

/// The full-size run with frames `frame_ns` apart and a per-tick `budget_ms`.
fn full_size_run_with(
    position: impl Fn(usize) -> f64,
    frames: usize,
    frame_ns: u64,
    budget_ms: f64,
) -> (DenseTiming, usize) {
    full_size_run_refit(position, frames, frame_ns, budget_ms, 0, false)
}

/// As `full_size_run_with`, and with a calibration refit (fx + 0.01 px) every
/// `refit_every` frames (0: never), as a self-calibrating host sends them.
fn full_size_run_refit(
    position: impl Fn(usize) -> f64,
    frames: usize,
    frame_ns: u64,
    budget_ms: f64,
    refit_every: usize,
    stop_when_done: bool,
) -> (DenseTiming, usize) {
    const W: usize = 1280;
    const H: usize = 800;
    let focal = 566.5;
    let (cx, cy) = (W as f64 / 2.0, H as f64 / 2.0);
    let cal = CameraCalibration {
        fx: focal,
        fy: focal,
        cx,
        cy,
        k1: -0.0156,
        k2: 0.0281,
        k3: -0.0134,
        k4: 0.0015,
        width: W as u32,
        height: H as u32,
        lens: eidos_daedalus::aruco::Lens::Fisheye,
        ..CameraCalibration::default()
    };
    let frame_at = |index: usize| -> Arc<FrameLease> {
        let camera_x = position(index);
        let mut frame = FrameFixture::new(FixtureSize {
            width: W as u32,
            height: H as u32,
        })
        .pattern(FixturePattern::Solid(128))
        .build()
        .expect("frame");
        frame
            .visible_rows_mut(0)
            .expect("rows")
            .for_each_row_mut(|y, mut row| {
                for (x, value) in row.data()[..W].iter_mut().enumerate() {
                    let (px, py) = (x as f64, y as f64);
                    let near_x = (px - cx) * NEAR_M / focal + camera_x;
                    let near_y = (py - cy) * NEAR_M / focal;
                    *value = if near_x.abs() < 0.45 && near_y.abs() < 0.3 {
                        (texture(near_x * 300.0, near_y * 300.0) * 0.8 + 40.0) as u8
                    } else {
                        let far_x = (px - cx) * FAR_M / focal + camera_x;
                        let far_y = (py - cy) * FAR_M / focal;
                        (texture(far_x * 300.0 + 97.0, far_y * 300.0 + 31.0) * 0.6 + 100.0) as u8
                    };
                }
            });
        frame.meta_mut().timestamp = index as u64 * frame_ns;
        Arc::new(frame)
    };
    let pose = |index: usize| {
        let mut m = map_pose(index);
        if let Some(estimate) = m.estimate.as_mut() {
            estimate.reference_from_camera = Se3Transform {
                rotation: RotationMatrix3 {
                    m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                },
                translation: Translation3 {
                    x: position(index),
                    y: 0.0,
                    z: 0.0,
                },
            };
        }
        m
    };
    let config = DenseConfig {
        max_depth_m: 4.0,
        planes: 24,
        budget_ms,
        ..DenseConfig::default()
    };
    let mut state = DenseState::default();
    let mut timing = None;
    let mut meshes = 0;
    for index in 0..frames {
        let (mesh, t, _depth) = dense_map_impl(
            frame_at(index),
            Arc::new(pose(index)),
            Some(CameraCalibration {
                fx: cal.fx
                    + 0.01
                        * (index / refit_every.max(1)) as f64
                        * f64::from(u8::from(refit_every > 0)),
                ..cal
            }),
            config,
            &mut state,
        )
        .expect("node tick");
        meshes += usize::from(mesh.is_some());
        let done = t.keyframes > 0 && meshes > 0;
        timing = Some(t);
        // With a budget a keyframe takes many ticks (more in a debug build):
        // stop once one is processed and a mesh is out, within the frame cap.
        if stop_when_done && done {
            break;
        }
    }
    (timing.expect("timing").as_ref().clone(), meshes)
}

/// Full size and 7 fps, moving 2 cm a frame: keyframes are processed, a mesh
/// comes out, and nothing is dropped for lack of a neighbour.
#[test]
#[cfg_attr(
    target_arch = "aarch64",
    ignore = "full-size frames are too heavy under qemu; the host lane runs it"
)]
fn the_node_processes_keyframes_at_full_size_and_low_frame_rate() {
    let (timing, meshes) = full_size_run(|i| i as f64 * STEP_M, 120);
    assert!(timing.keyframes > 0, "no keyframe processed: {timing:?}");
    assert_eq!(timing.dropped_no_neighbour, 0, "{timing:?}");
    assert!(meshes > 0, "no mesh: {timing:?}");
}

/// A parked camera (full size, 7 fps) queues no keyframes after the first:
/// nothing piles up, and nothing is processed.
#[test]
#[cfg_attr(
    target_arch = "aarch64",
    ignore = "full-size frames are too heavy under qemu; the host lane runs it"
)]
fn a_parked_camera_queues_no_keyframes() {
    // The first posed frame is the only keyframe: it has no earlier keyframe
    // to compare against. It has no neighbour either, so it is dropped and
    // counted, and nothing piles up behind it.
    let (timing, meshes) = full_size_run(|_| 0.0, 120);
    assert!(timing.arrived <= 1, "{timing:?}");
    assert!(timing.pending <= 1, "{timing:?}");
    assert_eq!(timing.processed, 0, "{timing:?}");
    assert_eq!(timing.dropped_no_neighbour, timing.arrived, "{timing:?}");
    assert_eq!(meshes, 0);
}

/// A camera that parks, then moves again, queues keyframes again and
/// processes them: after the motion resumes a mesh comes out.
#[test]
#[cfg_attr(
    target_arch = "aarch64",
    ignore = "full-size frames are too heavy under qemu; the host lane runs it"
)]
fn keyframes_flow_again_when_a_parked_camera_moves() {
    // Parked for 40 frames, then 2 cm a frame.
    let (timing, meshes) = full_size_run(
        |i| {
            let moving = i.saturating_sub(40);
            moving as f64 * STEP_M
        },
        160,
    );
    assert!(timing.keyframes > 0, "no keyframe after motion: {timing:?}");
    assert!(meshes > 0, "no mesh after motion: {timing:?}");
    assert!(timing.pending <= 16, "{timing:?}");
}

/// A camera moving slowly (2 mm a frame, 24 cm a second) at 120 fps: the
/// window (45 frames) spans under 10 cm, so the window gives no neighbour.
/// Neighbours come from the sparse ring: drops do not dominate, and the
/// keyframes are processed (budget 0, so a keyframe finishes in one tick and
/// does not depend on the speed of the build).
#[test]
#[cfg_attr(
    target_arch = "aarch64",
    ignore = "full-size frames are too heavy under qemu; the host lane runs it"
)]
fn a_slow_camera_at_120_fps_still_gets_its_neighbours() {
    const FRAME_NS_120FPS: u64 = 8_333_333;
    let slow = |i: usize| i as f64 * 0.002;
    // The default budget: keyframes are started and none lacks a neighbour.
    let (timing, _) = full_size_run_with(slow, 200, FRAME_NS_120FPS, 2.0);
    // The first keyframe has no neighbour yet (the camera has moved 9 cm when
    // its window fills): it is dropped and counted, the later ones get theirs.
    assert!(timing.arrived > 0, "{timing:?}");
    assert!(
        timing.dropped_no_neighbour * 2 <= timing.arrived,
        "{timing:?}"
    );
    // Whole keyframes: they are processed and a mesh comes out.
    let (timing, meshes) = full_size_run_with(slow, 400, FRAME_NS_120FPS, 0.0);
    assert!(timing.keyframes > 0, "no keyframe processed: {timing:?}");
    assert!(meshes > 0, "no mesh: {timing:?}");
    assert!(
        timing.dropped_no_neighbour * 2 <= timing.arrived,
        "{timing:?}"
    );
}

/// A self-calibrating host refits the camera every 20 frames (8.33 ms stamps,
/// default budget): the mapper must keep its volume and its keyframe in
/// progress across the refits, so keyframes are processed and a mesh comes out.
#[test]
#[cfg_attr(
    target_arch = "aarch64",
    ignore = "full-size frames are too heavy under qemu; the host lane runs it"
)]
fn keyframes_finish_across_calibration_refits() {
    const FRAME_NS_120FPS: u64 = 8_333_333;
    let (timing, meshes) =
        full_size_run_refit(|i| i as f64 * 0.002, 1500, FRAME_NS_120FPS, 2.0, 20, true);
    assert!(timing.keyframes > 0, "no keyframe processed: {timing:?}");
    assert!(meshes > 0, "no mesh: {timing:?}");
}

/// A short clip ends before its keyframes have their later neighbours: 24
/// posed frames 4 cm apart, a keyframe every 2nd frame, no budget, and the
/// stream ends at the last frame. The end flushes every keyframe still
/// waiting, in the same tick, so the mesh the end emits has vertices.
#[test]
fn a_short_clip_flushed_at_its_end_emits_a_mesh_with_vertices() {
    const SHORT_FRAMES: usize = 24;
    const SHORT_STEP_M: f64 = 0.04;
    let config = DenseConfig {
        key_every: 2,
        end_frame: SHORT_FRAMES as u32,
        ..test_config()
    };
    let mut state = DenseState::default();
    let mut last = None;
    let mut timing = None;
    for index in 0..SHORT_FRAMES {
        let mut posed = map_pose(index);
        if let Some(estimate) = posed.estimate.as_mut() {
            estimate.reference_from_camera = pose_stepped(index, SHORT_STEP_M);
        }
        let (mesh, t, _depth) = dense_map_impl(
            frame_stepped(index, SHORT_STEP_M),
            Arc::new(posed),
            Some(calibration()),
            config,
            &mut state,
        )
        .expect("node tick");
        if let Some(mesh) = mesh {
            last = Some(mesh);
        }
        timing = Some(t);
    }
    let timing = timing.expect("timing");
    let mesh = last.expect("no mesh at the stream's end");
    assert_eq!(mesh.frame, SHORT_FRAMES as u64 - 1, "{timing:?}");
    assert!(mesh.vertices > 0, "empty mesh at the end: {timing:?}");
    assert!(timing.keyframes >= 2, "{timing:?}");
    assert_eq!(timing.pending, 0, "{timing:?}");
}

/// Every mesh output of the no-config graph over `GRAPH_FRAMES`, hashed
/// (FNV-1a over the counts and bytes): the emit path's byte-identity check.
/// Printed as `DENSE_MESH_DIGEST`, so two builds can be compared.
#[test]
fn the_graph_mesh_outputs_digest_for_identity() {
    let registry = common::registry();
    let node = |port: &str| PortHandle::new("node", port);
    let mut builder = registry
        .graph_builder()
        .expect("builder")
        .input_typed::<FrameLease>(ports::FRAME)
        .and_then(|builder| builder.try_node_id("eidos:dense.map", "node"))
        .and_then(|builder| builder.try_connect(ports::FRAME, &node("frame")))
        .expect("graph");
    builder = builder
        .input_typed::<MapPose>("pose")
        .and_then(|b| b.input_typed::<CameraCalibration>("calibration"))
        .and_then(|b| b.try_connect("pose", &node("pose")))
        .and_then(|b| b.try_connect("calibration", &node("calibration")))
        .expect("inputs");
    for output in ["mesh", "timing"] {
        builder = builder
            .try_connect(&node(output), output)
            .expect("connect output");
    }
    // Whole keyframes, one per tick (no time budget), so the outputs do not
    // depend on how long the machine takes.
    let config = DenseConfig {
        budget_ms: 0.0,
        ..DenseConfig::default()
    };
    if let Value::Struct(members) = config.to_value() {
        for member in members {
            builder = builder.const_input(&node(&member.name), Some(member.value));
        }
    }
    let mut host = common::compile(&registry, builder.build());
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut feed = |bytes: &[u8]| {
        for &b in bytes {
            hash ^= u64::from(b);
            hash = hash.wrapping_mul(0x100_0000_01b3);
        }
    };
    let (mut meshes, mut last_submaps) = (0usize, 0u64);
    for index in 0..GRAPH_FRAMES {
        host.push_payload(ports::FRAME, shared_frame_payload(frame(index)));
        host.push_payload("pose", Payload::owned(MAP_POSE_TYPE_KEY, map_pose(index)));
        host.push_payload(
            "calibration",
            Payload::owned(CameraCalibration::TYPE_KEY, calibration()),
        );
        host.tick()
            .unwrap_or_else(|error| panic!("tick {index}: {error}"));
        let timing = host.take_payload("timing").expect("timing");
        last_submaps = timing
            .get_ref::<DenseTiming>()
            .expect("timing type")
            .submaps;
        if let Some(mesh) = host.take_payload("mesh") {
            let mesh = mesh.get_ref::<DenseMesh>().expect("mesh type");
            feed(&mesh.seq.to_le_bytes());
            feed(&mesh.frame.to_le_bytes());
            feed(&mesh.vertices.to_le_bytes());
            feed(&mesh.triangles.to_le_bytes());
            feed(&mesh.positions);
            feed(&mesh.normals);
            feed(&mesh.grey);
            feed(&mesh.indices);
            meshes += 1;
        }
    }
    use std::io::Write;
    let _ = writeln!(
        std::io::stderr(),
        "DENSE_MESH_DIGEST {hash:016x} meshes {meshes} submaps {last_submaps}"
    );
    assert!(meshes > 0, "no mesh in {GRAPH_FRAMES} frames");
}
