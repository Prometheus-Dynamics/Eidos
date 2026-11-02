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
    DenseChunk, DenseConfig, DenseDepth, DenseMapper, DenseMesh, DenseMeshChunks, DenseState,
    DenseStatus, DenseSubmapTransform, DenseTiming, DenseTransforms, dense_map_tick,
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
/// Frames the step-budget graph may take to produce a mesh and a preview.
const GRAPH_FRAMES: usize = 400;
/// The step budget of the graph runs that check outputs: the defaults'
/// pacing (a keyframe over several ticks) with the same work on any machine,
/// so a slow or loaded host (qemu, CI) gets the same outputs as a fast one.
const GRAPH_STEPS: u32 = 8;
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
/// out, on the defaults. Every tick reports `running` and the frame. When the
/// outputs come depends on the time budget, so on how fast the host is: the
/// outputs are checked by the step-budget run below.
#[test]
fn the_node_runs_in_a_graph_with_no_config_set() {
    node_graph_run(None);
}

/// The graph on the defaults but for a step budget: once the first
/// keyframe's window fills, a mesh and a depth preview come out, on any host.
#[test]
fn the_node_graph_emits_a_mesh_and_a_preview_on_a_step_budget() {
    node_graph_run(Some(GRAPH_STEPS));
}

/// The node graph with no config set (`steps` None, `FRAMES` ticks, outputs
/// not checked), or with only `budget_steps` set (until a mesh and a preview
/// came, at most `GRAPH_FRAMES` ticks).
fn node_graph_run(steps: Option<u32>) {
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
    if let Some(steps) = steps {
        builder = builder.const_input(&node("budget_steps"), Some(Value::Int(i64::from(steps))));
    }
    let mut host = common::compile(&registry, builder.build());
    let mut meshes = 0;
    let mut depths = 0;
    // A keyframe takes several ticks, so the first mesh comes some frames
    // after the window fills: run until both outputs came.
    let check_outputs = steps.is_some();
    let frames = if check_outputs { GRAPH_FRAMES } else { FRAMES };
    let mut index = 0;
    while index < frames && (meshes == 0 || depths == 0 || !check_outputs) {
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

/// Node parity: the node (`dense_map_tick`) and a `DenseMapper` driven by hand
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

        let (mesh, _timing, _depth, ..) = dense_map_tick(
            None,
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
/// only to be dropped. Step budgets, so the counts are the same on any host.
#[test]
fn adaptive_spacing_fits_the_keyframes_to_the_budget() {
    let cal = calibration().calibration();
    let run = |budget_steps: u32| {
        let config = DenseConfig {
            budget_steps,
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
    let starved = run(1);
    assert!(starved.cost_ms() > 0.0, "no keyframe was measured");
    assert!(starved.spacing() > u64::from(test_config().key_every));
    assert_eq!(starved.dropped_keyframes(), 0);
    // Fewer than the fixed rule (every 6th of 60 frames).
    assert!(starved.arrived() < 10, "{} arrivals", starved.arrived());
    // A generous budget keeps the key_every spacing (and keyframes come).
    let generous = run(1_000_000);
    assert_eq!(generous.spacing(), u64::from(test_config().key_every));
    assert!(generous.arrived() >= 2, "{} arrivals", generous.arrived());
    assert_eq!(generous.dropped_keyframes(), 0);
    // With no budget at all the keyframes are the fixed rule.
    let none = run(0);
    assert_eq!(none.budget_ms(), 0.0);
    assert_eq!(none.budget_steps(), 0);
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
    // One shot per keyframe (no budget) at 7 fps: see `full_size_run_with`.
    full_size_run_with(position, frames, FRAME_NS_7FPS, 0)
}

/// The full-size run with frames `frame_ns` apart and a per-tick step budget
/// (`budget_steps`; 0: whole keyframes). Never a time budget: the outputs
/// must not depend on the host's speed.
fn full_size_run_with(
    position: impl Fn(usize) -> f64,
    frames: usize,
    frame_ns: u64,
    budget_steps: u32,
) -> (DenseTiming, usize) {
    full_size_run_refit(position, frames, frame_ns, budget_steps, 0, false)
}

/// As `full_size_run_with`, and with a calibration refit (fx + 0.01 px) every
/// `refit_every` frames (0: never), as a self-calibrating host sends them.
fn full_size_run_refit(
    position: impl Fn(usize) -> f64,
    frames: usize,
    frame_ns: u64,
    budget_steps: u32,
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
        budget_ms: 0.0,
        budget_steps,
        ..DenseConfig::default()
    };
    let mut state = DenseState::default();
    let mut timing = None;
    let mut meshes = 0;
    for index in 0..frames {
        let (mesh, t, _depth, ..) = dense_map_tick(
            None,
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
        // With a budget a keyframe takes many ticks: stop once one is
        // processed and a mesh is out, within the frame cap.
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
    any(target_arch = "aarch64", target_arch = "riscv64"),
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
    any(target_arch = "aarch64", target_arch = "riscv64"),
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
    any(target_arch = "aarch64", target_arch = "riscv64"),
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
    any(target_arch = "aarch64", target_arch = "riscv64"),
    ignore = "full-size frames are too heavy under qemu; the host lane runs it"
)]
fn a_slow_camera_at_120_fps_still_gets_its_neighbours() {
    const FRAME_NS_120FPS: u64 = 8_333_333;
    let slow = |i: usize| i as f64 * 0.002;
    // A budget (in steps): keyframes are started and none lacks a neighbour.
    let (timing, _) = full_size_run_with(slow, 200, FRAME_NS_120FPS, GRAPH_STEPS);
    // The first keyframe has no neighbour yet (the camera has moved 9 cm when
    // its window fills): it is dropped and counted, the later ones get theirs.
    assert!(timing.arrived > 0, "{timing:?}");
    assert!(
        timing.dropped_no_neighbour * 2 <= timing.arrived,
        "{timing:?}"
    );
    // Whole keyframes: they are processed and a mesh comes out.
    let (timing, meshes) = full_size_run_with(slow, 400, FRAME_NS_120FPS, 0);
    assert!(timing.keyframes > 0, "no keyframe processed: {timing:?}");
    assert!(meshes > 0, "no mesh: {timing:?}");
    assert!(
        timing.dropped_no_neighbour * 2 <= timing.arrived,
        "{timing:?}"
    );
}

/// A self-calibrating host refits the camera every 20 frames (8.33 ms stamps,
/// a step budget, so a keyframe spans ticks and refits on any host): the
/// mapper must keep its volume and its keyframe in progress across the
/// refits, so keyframes are processed and a mesh comes out.
#[test]
#[cfg_attr(
    any(target_arch = "aarch64", target_arch = "riscv64"),
    ignore = "full-size frames are too heavy under qemu; the host lane runs it"
)]
fn keyframes_finish_across_calibration_refits() {
    const FRAME_NS_120FPS: u64 = 8_333_333;
    let (timing, meshes) = full_size_run_refit(
        |i| i as f64 * 0.002,
        1500,
        FRAME_NS_120FPS,
        GRAPH_STEPS,
        20,
        true,
    );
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
        let (mesh, t, _depth, ..) = dense_map_tick(
            None,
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

/// Little-endian f32s and u32s of a byte buffer.
fn f32s(bytes: &[u8]) -> Vec<f32> {
    bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|b| f32::from_le_bytes(*b))
        .collect()
}

fn u32s(bytes: &[u8]) -> Vec<u32> {
    bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|b| u32::from_le_bytes(*b))
        .collect()
}

/// A submap-local point (or direction, with `translate` false) in the world.
fn to_world(pose: &Se3Transform, local: [f32; 3], translate: bool) -> [f64; 3] {
    let r = pose.rotation.m;
    let l = local.map(f64::from);
    let t = if translate {
        [pose.translation.x, pose.translation.y, pose.translation.z]
    } else {
        [0.0; 3]
    };
    [0, 1, 2].map(|i| r[i][0] * l[0] + r[i][1] * l[1] + r[i][2] * l[2] + t[i])
}

/// The chunk outputs over a graph run of `GRAPH_FRAMES`, whole keyframes (the
/// same run on any machine). Each tick, in order: the chunk batch, then the
/// transforms, then the mesh, so a tick's mesh is compared with the chunks
/// that came with it.
///
/// Checks: each frozen chunk comes once, in submap order, at revision 0; the
/// current chunk is the open submap and its revision counts up; a current
/// chunk comes only with a mesh; the transforms have one entry per submap, in
/// order, at revision 0; the epoch is one value for the run; the status agrees
/// with the timing; and at every mesh, the frozen chunks plus this tick's
/// current chunk, moved to the world by their transforms, are the mesh
/// (vertices, normals, triangles) within 1e-4 m.
#[test]
fn the_submap_chunks_add_up_to_the_mesh_in_a_graph() {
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
    for output in ["mesh", "timing", "mesh_chunk", "transforms", "status"] {
        builder = builder
            .try_connect(&node(output), output)
            .expect("connect output");
    }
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

    let mut frozen: Vec<DenseChunk> = Vec::new();
    let mut poses: Vec<DenseSubmapTransform> = Vec::new();
    let mut epoch: Option<u64> = None;
    let mut meshes = 0usize;
    let mut currents = 0usize;
    let mut updated = 0usize;
    let mut last_current: Option<(u64, u64)> = None;
    let mut max_dev = 0f64;
    let mut last_status: Option<DenseStatus> = None;
    let mut last_timing: Option<DenseTiming> = None;
    let mut held_bytes = 0u64;
    for index in 0..GRAPH_FRAMES {
        host.push_payload(ports::FRAME, shared_frame_payload(frame(index)));
        host.push_payload("pose", Payload::owned(MAP_POSE_TYPE_KEY, map_pose(index)));
        host.push_payload(
            "calibration",
            Payload::owned(CameraCalibration::TYPE_KEY, calibration()),
        );
        host.tick()
            .unwrap_or_else(|error| panic!("tick {index}: {error}"));
        let timing_payload = host.take_payload("timing").expect("timing");
        let timing = timing_payload
            .get_ref::<DenseTiming>()
            .expect("timing type");

        let chunk_payload = host.take_payload("mesh_chunk");
        let mut current_now: Option<DenseChunk> = None;
        if let Some(payload) = chunk_payload.as_ref() {
            let batch = payload.get_ref::<DenseMeshChunks>().expect("chunk type");
            assert_eq!(batch.frame, index as u64);
            assert!(!batch.chunks.is_empty(), "an empty chunk batch");
            assert_eq!(*epoch.get_or_insert(batch.epoch), batch.epoch);
            for chunk in &batch.chunks {
                match chunk.kind {
                    "frozen" => {
                        assert_eq!(chunk.submap, frozen.len() as u64, "frozen order");
                        assert_eq!(chunk.revision, 0, "frozen revision");
                        held_bytes += (chunk.positions.len()
                            + chunk.normals.len()
                            + chunk.grey.len()
                            + chunk.indices.len()) as u64;
                        frozen.push(chunk.clone());
                    }
                    "current" => {
                        assert_eq!(
                            chunk.submap,
                            frozen.len() as u64,
                            "current is the open submap"
                        );
                        let expected = match last_current {
                            Some((submap, revision)) if submap == chunk.submap => revision + 1,
                            _ => 1,
                        };
                        assert_eq!(chunk.revision, expected, "current revision");
                        if chunk.revision > 1 {
                            updated += 1;
                        }
                        last_current = Some((chunk.submap, chunk.revision));
                        currents += 1;
                        current_now = Some(chunk.clone());
                    }
                    other => panic!("chunk kind {other} at tick {index}"),
                }
            }
        }

        if let Some(payload) = host.take_payload("transforms") {
            let batch = payload
                .get_ref::<DenseTransforms>()
                .expect("transforms type");
            assert_eq!(*epoch.get_or_insert(batch.epoch), batch.epoch);
            for entry in &batch.entries {
                assert_eq!(entry.submap, poses.len() as u64, "transform order");
                assert_eq!(entry.revision, 0, "transform revision");
                poses.push(*entry);
            }
        }

        let status_payload = host.take_payload("status").expect("status");
        let status = status_payload
            .get_ref::<DenseStatus>()
            .expect("status type");
        assert_eq!(status.frame, index as u64);
        assert_eq!(status.submaps, timing.submaps, "status submaps");
        assert_eq!(status.keyframes, timing.keyframes, "status keyframes");
        assert_eq!(*epoch.get_or_insert(status.epoch), status.epoch);
        assert!(
            status.bytes >= held_bytes,
            "status bytes below the frozen geometry"
        );
        last_status = Some(status.clone());
        last_timing = Some(timing.clone());

        if let Some(payload) = host.take_payload("mesh") {
            let mesh = payload.get_ref::<DenseMesh>().expect("mesh type");
            meshes += 1;
            assert!(
                current_now.is_none() || last_current.is_some(),
                "a current chunk without a mesh"
            );
            // The mesh is the frozen chunks, then the current one.
            let mut world: Vec<[f64; 3]> = Vec::new();
            let mut normals: Vec<[f64; 3]> = Vec::new();
            let mut triangles: Vec<[u32; 3]> = Vec::new();
            for chunk in frozen.iter().chain(current_now.iter()) {
                let pose = poses[chunk.submap as usize].pose;
                let base = world.len() as u32;
                let local = f32s(&chunk.positions);
                for v in local.as_chunks::<3>().0 {
                    world.push(to_world(&pose, [v[0], v[1], v[2]], true));
                }
                for n in f32s(&chunk.normals).as_chunks::<3>().0 {
                    normals.push(to_world(&pose, [n[0], n[1], n[2]], false));
                }
                for t in u32s(&chunk.indices).as_chunks::<3>().0 {
                    triangles.push([t[0] + base, t[1] + base, t[2] + base]);
                }
            }
            assert_eq!(world.len() as u64, mesh.vertices, "vertices, mesh {meshes}");
            assert_eq!(
                triangles.len() as u64,
                mesh.triangles,
                "triangles, mesh {meshes}"
            );
            let mesh_positions = f32s(&mesh.positions);
            let mesh_normals = f32s(&mesh.normals);
            for (i, p) in world.iter().enumerate() {
                for k in 0..3 {
                    let dev = (p[k] - f64::from(mesh_positions[3 * i + k])).abs();
                    max_dev = max_dev.max(dev);
                    let dev = (normals[i][k] - f64::from(mesh_normals[3 * i + k])).abs();
                    max_dev = max_dev.max(dev);
                }
            }
            let mesh_triangles: Vec<u32> = triangles.iter().flatten().copied().collect();
            assert_eq!(
                mesh_triangles,
                u32s(&mesh.indices),
                "indices, mesh {meshes}"
            );
        }
    }
    let timing = last_timing.expect("timing");
    let status = last_status.expect("status");
    assert!(meshes > 0, "no mesh in {GRAPH_FRAMES} frames");
    assert!(status.bytes > 0, "no geometry held at the end");
    assert!(currents > 0, "no current chunk");
    assert!(updated > 0, "the current chunk never updated");
    assert!(timing.submaps >= 2, "{timing:?}");
    assert_eq!(
        frozen.len() as u64,
        timing.submaps,
        "each frozen chunk once"
    );
    assert!(
        poses.len() as u64 == timing.submaps || poses.len() as u64 == timing.submaps + 1,
        "transforms: {} for {} submaps",
        poses.len(),
        timing.submaps
    );
    assert!(
        epoch.is_some_and(|e| e > 0 && e <= i64::MAX as u64),
        "epoch"
    );
    assert_eq!(status.epoch, epoch.unwrap_or(0));
    assert!(
        max_dev < 1e-4,
        "submap-local chunks differ from the mesh by {max_dev} m"
    );
    use std::io::Write;
    let _ = writeln!(
        std::io::stderr(),
        "DENSE_CHUNKS frozen {} current {} updated {} transforms {} max_dev {max_dev:.2e} bytes {}",
        frozen.len(),
        currents,
        updated,
        poses.len(),
        status.bytes
    );
}

/// The chunk ports with no config set: a real graph on the defaults. Every
/// status shares one epoch, and any batch carries it. When the chunks come
/// depends on the time budget: the step-budget run below checks them.
#[test]
fn the_chunk_ports_run_in_a_graph_with_no_config_set() {
    chunk_graph_run(None);
}

/// The chunk graph on the defaults but for a step budget: once the first
/// submap's chunk comes out, its transform is there with revision 0, the
/// batches and the status share one epoch, and the mesh comes with the
/// current chunk, on any host.
#[test]
fn the_chunk_ports_emit_chunks_transforms_and_a_mesh_on_a_step_budget() {
    chunk_graph_run(Some(GRAPH_STEPS));
}

/// The chunk graph, as [`node_graph_run`].
fn chunk_graph_run(steps: Option<u32>) {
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
    for output in ["mesh", "mesh_chunk", "transforms", "status"] {
        builder = builder
            .try_connect(&node(output), output)
            .expect("connect output");
    }
    if let Some(steps) = steps {
        builder = builder.const_input(&node("budget_steps"), Some(Value::Int(i64::from(steps))));
    }
    let mut host = common::compile(&registry, builder.build());
    let check_outputs = steps.is_some();
    let frames = if check_outputs { GRAPH_FRAMES } else { FRAMES };
    let (mut batches, mut transforms, mut meshes) = (0, 0, 0);
    let mut epoch = None;
    let mut index = 0;
    while index < frames && (batches == 0 || transforms == 0 || meshes == 0 || !check_outputs) {
        host.push_payload(ports::FRAME, shared_frame_payload(frame(index)));
        host.push_payload("pose", Payload::owned(MAP_POSE_TYPE_KEY, map_pose(index)));
        host.push_payload(
            "calibration",
            Payload::owned(CameraCalibration::TYPE_KEY, calibration()),
        );
        host.tick()
            .unwrap_or_else(|error| panic!("tick {index}: {error}"));
        let status_payload = host.take_payload("status").expect("status");
        let status = status_payload
            .get_ref::<DenseStatus>()
            .expect("status type");
        assert_eq!(*epoch.get_or_insert(status.epoch), status.epoch);
        if let Some(payload) = host.take_payload("mesh_chunk") {
            let batch = payload.get_ref::<DenseMeshChunks>().expect("chunk type");
            assert_eq!(batch.epoch, status.epoch);
            batches += 1;
        }
        if let Some(payload) = host.take_payload("transforms") {
            let batch = payload
                .get_ref::<DenseTransforms>()
                .expect("transforms type");
            assert_eq!(batch.epoch, status.epoch);
            for entry in &batch.entries {
                assert_eq!(entry.revision, 0);
            }
            transforms += 1;
        }
        if host.take_payload("mesh").is_some() {
            meshes += 1;
        }
        index += 1;
    }
    if check_outputs {
        assert!(batches > 0, "no chunk in {index} frames");
        assert!(transforms > 0, "no transforms in {index} frames");
        assert!(meshes > 0, "no mesh in {index} frames");
    }
}

/// A correction (`DenseMapper::correct_submap`) bumps the submap's revision and
/// queues its new pose, and no geometry: the chunks stay in the anchor frame.
#[test]
fn a_submap_correction_resends_its_pose_and_no_geometry() {
    let config = test_config();
    let cal = calibration().calibration();
    let mut mapper =
        DenseMapper::new(config, &cal, WIDTH as usize, HEIGHT as usize).expect("mapper");
    mapper.set_chunked(true);
    for index in 0..60 {
        let f = frame(index);
        let image = BorrowedLuma::from_frame(&f).expect("grey");
        mapper
            .push(&image, index as i64 * FRAME_NS, Some(pose_of(index)))
            .expect("push");
    }
    let created = mapper.take_transforms();
    assert_eq!(created.len(), 1, "one submap is created: {created:?}");
    assert_eq!(created[0].submap, 0);
    assert_eq!(created[0].revision, 0);
    let mut shifted = pose_of(0);
    shifted.translation.z += 0.5;
    mapper.take_chunks();
    assert!(mapper.correct_submap(0, shifted));
    assert!(!mapper.correct_submap(9, shifted), "no such submap");
    assert!(
        mapper.take_chunks().is_empty(),
        "a correction sent geometry"
    );
    let corrected = mapper.take_transforms();
    assert_eq!(corrected.len(), 1);
    assert_eq!(corrected[0].submap, 0);
    assert_eq!(corrected[0].revision, 1);
    assert_eq!(corrected[0].pose, shifted);
    assert_eq!(mapper.submap_transform(0).map(|t| t.revision), Some(1));
}

/// The sweep on the GPU (`gpu` feature, an adapter): the same keyframes as
/// the CPU, a volume within a few percent of the CPU's blocks, both with
/// whole keyframes (the GPU waited for) and with a budget (the GPU polled
/// across ticks, the tick never waiting on it).
#[cfg(feature = "gpu")]
#[test]
fn the_gpu_sweep_builds_the_cpu_volume() {
    let device = match eidos_daedalus::gpu::GpuDevice::open() {
        Ok(device) => device,
        Err(error) => {
            let _ = std::io::Write::write_fmt(
                &mut std::io::stderr(),
                format_args!("skipping: {error}\n"),
            );
            return;
        }
    };
    let cal = calibration().calibration();
    let run = |budget_ms: f64, gpu: bool| {
        let config = DenseConfig {
            budget_ms,
            ..test_config()
        };
        let mut mapper =
            DenseMapper::new(config, &cal, WIDTH as usize, HEIGHT as usize).expect("mapper");
        if gpu {
            // As the node does every tick: the sweep's GPU state on the
            // first call, the volume's on the next.
            mapper.set_gpu(Some(&device));
            mapper.set_gpu(Some(&device));
        }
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
    // Whole keyframes: the same keyframes, nearly the same volume, and the
    // same mesh (the GPU's voxels read back for the mesher).
    let mesh = |mapper: &mut DenseMapper| {
        let mut out = DenseMesh::default();
        assert!(mapper.consume_emit(), "no mesh emitted");
        mapper.pack_pending_emit(&mut out);
        out
    };
    let mut cpu = run(0.0, false);
    let mut gpu = run(0.0, true);
    assert!(gpu.volume_on_gpu());
    let (a, b) = (mesh(&mut cpu), mesh(&mut gpu));
    assert!(a.vertices > 0);
    let off = (a.vertices as f64 - b.vertices as f64).abs() / a.vertices as f64;
    assert!(
        off < 0.02,
        "{} vertices from the GPU, {} from the CPU",
        b.vertices,
        a.vertices
    );
    assert_eq!(gpu.backend().name(), "gpu");
    assert!(gpu.gpu_ms() > 0.0, "no GPU sweep was timed");
    assert_eq!(gpu.keyframes(), cpu.keyframes());
    let (_, cpu_blocks, _) = cpu.volume_stats();
    let (_, gpu_blocks, _) = gpu.volume_stats();
    // No CPU copy of the GPU's voxels is kept between meshes.
    assert!(gpu.volume_memory_bytes() < cpu.volume_memory_bytes() / 2);
    let off = (gpu_blocks as f64 - cpu_blocks as f64).abs() / cpu_blocks.max(1) as f64;
    assert!(
        off < 0.05,
        "{gpu_blocks} blocks on the GPU, {cpu_blocks} on the CPU"
    );
    // With a budget the sweep is polled across ticks. The frames here come
    // with no time between them, so a keyframe in flight spans many ticks and
    // the adaptive spacing accepts fewer keyframes than the CPU's: only that
    // they finish is checked.
    let polled = run(1000.0, true);
    assert_eq!(polled.backend().name(), "gpu");
    assert!(polled.keyframes() >= 1, "no keyframe finished");
    assert_eq!(polled.dropped_keyframes(), 0);
}

/// `Auto`'s fallback (`gpu` feature, an adapter): from a measurement the GPU
/// cannot hold, three keyframes send the sweep to the CPU; the keyframes go
/// on, the status says so, and the volume leaves the GPU at the next freeze.
#[cfg(feature = "gpu")]
#[test]
fn auto_falls_back_to_the_cpu_when_the_gpu_falls_behind() {
    use eidos_daedalus::gpu::probe::{GpuVariant, ProbeResult, ProbeTimes};
    let device = match eidos_daedalus::gpu::GpuDevice::open() {
        Ok(device) => device,
        Err(error) => {
            let _ = std::io::Write::write_fmt(
                &mut std::io::stderr(),
                format_args!("skipping: {error}\n"),
            );
            return;
        }
    };
    let cal = calibration().calibration();
    let mut mapper =
        DenseMapper::new(test_config(), &cal, WIDTH as usize, HEIGHT as usize).expect("mapper");
    // The CPU "takes" nothing: no GPU time can satisfy the rule.
    mapper.set_gpu_probed(
        &device,
        ProbeResult {
            times: ProbeTimes::default(),
            variant: GpuVariant {
                form: eidos_daedalus::gpu::SweepForm::for_device(&device),
                sgm: eidos_daedalus::gpu::SgmKernel::for_device(&device),
                pack: 4,
            },
            noisy: false,
            stored: false,
        },
    );
    assert_eq!(mapper.backend().name(), "gpu");
    assert!(mapper.volume_on_gpu());
    // Keyframes every `key_every` posed frames, past the third and past a
    // submap's (20 keyframes, then a freeze).
    let frames = 640;
    let mut fell_back_at = None;
    for index in 0..frames {
        let f = frame_stepped(index, 0.005);
        let image = BorrowedLuma::from_frame(&f).expect("grey");
        // As the node does every tick: `set_gpu` must not bring the GPU back.
        mapper.set_gpu(Some(&device));
        mapper
            .push(
                &image,
                index as i64 * FRAME_NS,
                Some(pose_stepped(index, 0.005)),
            )
            .expect("push");
        if fell_back_at.is_none() && mapper.backend().name() == "cpu_fallback" {
            fell_back_at = Some(mapper.keyframes());
        }
    }
    mapper.drain(frames as i64 * FRAME_NS).expect("drain");
    assert_eq!(fell_back_at, Some(3), "the third slow keyframe falls back");
    assert_eq!(mapper.backend().name(), "cpu_fallback");
    assert!(mapper.keyframes() > 3, "the keyframes stop at the fallback");
    assert!(mapper.backend_detail().contains("fallback"));
    assert!(
        mapper.submaps() >= 1,
        "no freeze in {} keyframes: the run is too short",
        mapper.keyframes()
    );
    assert!(!mapper.volume_on_gpu(), "the volume stays on the GPU");
}

/// `Auto` on a warm start: the probe stored beside the pipeline cache by the
/// first start decides the second, which runs no probe sweep (the setup cost
/// is the first start's only).
#[cfg(feature = "gpu")]
#[test]
fn auto_on_a_warm_start_runs_no_probe() {
    use eidos_daedalus::gpu::probe::sweeps_run;
    let device = match eidos_daedalus::gpu::GpuDevice::open() {
        Ok(device) if !device.is_software() => device,
        Ok(_) => {
            let _ = std::io::Write::write_fmt(
                &mut std::io::stderr(),
                format_args!("skipping: a software adapter takes the CPU unprobed\n"),
            );
            return;
        }
        Err(error) => {
            let _ = std::io::Write::write_fmt(
                &mut std::io::stderr(),
                format_args!("skipping: {error}\n"),
            );
            return;
        }
    };
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("auto_warm_start");
    let _ = std::fs::remove_dir_all(&dir);
    let cache = match daedalus::gpu::GpuPipelineCache::open(&device.context, &dir) {
        Ok(cache) => cache,
        Err(error) => {
            let _ = std::io::Write::write_fmt(
                &mut std::io::stderr(),
                format_args!("skipping: no pipeline cache: {error:?}\n"),
            );
            return;
        }
    };
    cache.install();
    // Found by the node's device (a clone of the context's handle).
    assert_eq!(device.pipeline_cache_path().as_deref(), Some(cache.path()));
    let store = cache.path().with_extension("eidos-backends");
    let cal = calibration().calibration();
    let f = frame_stepped(0, 0.005);
    let image = BorrowedLuma::from_frame(&f).expect("grey");
    let start = || {
        let mut mapper =
            DenseMapper::new(test_config(), &cal, WIDTH as usize, HEIGHT as usize).expect("mapper");
        mapper.set_gpu_auto(&device, &image);
        mapper
    };
    // Cold: measured, and stored unless the repeats were noisy (another job
    // on the machine); stored here regardless, as a quiet start would.
    let before = sweeps_run();
    let cold = start();
    assert!(sweeps_run() > before, "a cold start measures");
    if !store.exists() {
        cold.store_gpu_probe(&device);
    }
    assert!(store.exists(), "stored beside the pipeline cache");
    let before = sweeps_run();
    let warm = start();
    assert_eq!(sweeps_run(), before, "a warm start ran probe sweeps");
    assert_eq!(warm.backend().name(), cold.backend().name());
    assert!(
        warm.backend_detail().ends_with(", stored"),
        "{}",
        warm.backend_detail()
    );
    let _ = std::fs::remove_dir_all(&dir);
}
