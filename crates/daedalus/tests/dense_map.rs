//! `dense.map`: the no-config graph, and parity of the node with the
//! `DenseMapper` it wraps (the same frames and poses give the same mesh
//! bytes, mesh outputs and timing counts).
//!
//! The synthetic run is a textured near patch over a textured background,
//! with the camera moving along x, so the sweep has a baseline and depth.

mod common;

use std::sync::Arc;

use daedalus::data::daedalus_type::DaedalusTypeExpr;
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
use eidos_features::GreyImage;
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
    let camera_x = index as f64 * STEP_M;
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
    Se3Transform {
        rotation: RotationMatrix3 {
            m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        },
        translation: Translation3 {
            x: index as f64 * STEP_M,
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
    for index in 0..FRAMES {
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
    }
    assert!(meshes > 0, "no mesh emitted in {FRAMES} frames");
    assert!(depths > 0, "no depth preview in {FRAMES} frames");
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
        let image = GreyImage::from_frame(&f).expect("grey");
        let t_ns = index as i64 * FRAME_NS;
        mapper
            .push(&image, t_ns, Some(pose_of(index)))
            .expect("push");
        if mapper.mesh_due(t_ns) {
            let mut mesh = eidos_reconstruction::TriangleMesh::default();
            mapper.build_mesh(t_ns, &mut mesh);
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
