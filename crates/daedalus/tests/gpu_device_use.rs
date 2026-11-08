//! Who takes the GPU: only a node that can use it, once. A tag graph never
//! takes the device or runs the backend probe, even on an engine with its GPU
//! on, a GPU node takes the engine's device on its first tick and not on the
//! later ones, and `dense.map` waits for its first pose (`gpu::device_uses`).
//!
//! One test, so no other test of the binary moves the process-wide count.
#![cfg(feature = "gpu")]

mod common;

use std::sync::Arc;

use daedalus::data::daedalus_type::DaedalusTypeExpr;
use daedalus::data::model::Value;
use daedalus::data::to_value::ToValue;
use daedalus::engine::{Engine, EngineConfig, GpuBackend, HostGraph};
use daedalus::planner::Graph;
use daedalus::runtime::handler_registry::HandlerRegistry;
use daedalus::runtime::handles::PortHandle;
use daedalus::runtime::plugins::PluginRegistry;
use daedalus::transport::Payload;
use eidos_calibration::{RotationMatrix3, Se3Transform, Translation3};
use eidos_core::FrameLease;
use eidos_daedalus::aruco::Dictionary;
use eidos_daedalus::backend::ComputeBackend;
use eidos_daedalus::gpu::device_uses;
use eidos_daedalus::gpu_invert::InvertConfig;
use eidos_daedalus::mapping::{MAP_POSE_TYPE_KEY, MapPose};
use eidos_daedalus::templates::{TrackedDetectorTemplate, ports, tracked_detector_graph};
use eidos_daedalus::types::CameraCalibration;
use eidos_frame::BorrowedLuma;
use styx_core::daedalus::shared_frame_payload;

/// `graph` on an engine with its GPU on, as a host that always opens one.
fn compile_on_gpu_engine(registry: &PluginRegistry, graph: Graph) -> HostGraph<HandlerRegistry> {
    let config = EngineConfig {
        gpu: GpuBackend::Device,
        ..EngineConfig::default()
    };
    Engine::new(config)
        .expect("engine")
        .compile_registry(registry, graph)
        .expect("compile graph")
}

fn invert_graph(registry: &PluginRegistry) -> HostGraph<HandlerRegistry> {
    let node = |port: &str| PortHandle::new("node", port);
    let mut builder = registry
        .graph_builder()
        .expect("builder")
        .input_typed::<FrameLease>(ports::FRAME)
        .and_then(|b| b.try_node_id("eidos:gpu.invert", "node"))
        .and_then(|b| b.try_connect(ports::FRAME, &node("frame")))
        .and_then(|b| b.try_connect(&node("image"), "image"))
        .and_then(|b| b.try_connect(&node("backend"), "backend"))
        .expect("graph");
    let config = InvertConfig {
        backend: ComputeBackend::Gpu,
    };
    if let Value::Struct(members) = config.to_value() {
        for member in members {
            builder = builder.const_input(&node(&member.name), Some(member.value));
        }
    }
    compile_on_gpu_engine(registry, builder.build())
}

/// A `dense.map` graph on its defaults (`backend: auto`).
fn dense_graph(registry: &PluginRegistry) -> HostGraph<HandlerRegistry> {
    let node = |port: &str| PortHandle::new("node", port);
    let builder = registry
        .graph_builder()
        .expect("builder")
        .input_typed::<FrameLease>(ports::FRAME)
        .and_then(|b| b.input_typed::<MapPose>("pose"))
        .and_then(|b| b.input_typed::<CameraCalibration>("calibration"))
        .and_then(|b| b.try_node_id("eidos:dense.map", "node"))
        .and_then(|b| b.try_connect(ports::FRAME, &node("frame")))
        .and_then(|b| b.try_connect("pose", &node("pose")))
        .and_then(|b| b.try_connect("calibration", &node("calibration")))
        .and_then(|b| b.try_connect(&node("timing"), "timing"))
        .expect("graph");
    compile_on_gpu_engine(registry, builder.build())
}

/// A `mapping.live_map` output of frame `index`, with a pose or without one.
fn map_pose(index: u64, posed: bool) -> MapPose {
    let estimate = posed.then(|| eidos_mapping::PoseEstimate {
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
        source: "test",
        rms_px: 0.0,
        points: 0,
        hypotheses: Vec::new(),
        chosen: 0,
        why: String::new(),
        rig: None,
    });
    MapPose {
        frame: index,
        t_ns: index as i64 * 33_000_000,
        state: if posed { "tracking" } else { "lost" },
        reason: String::new(),
        estimate,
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

fn tick_dense(graph: &mut HostGraph<HandlerRegistry>, index: u64, posed: bool) {
    let frame = Arc::new(common::samples::scene(0, index * 33_000_000));
    let image = BorrowedLuma::from_frame(&frame).expect("luma");
    let calibration = CameraCalibration {
        fx: 500.0,
        fy: 500.0,
        cx: image.width() as f64 / 2.0,
        cy: image.height() as f64 / 2.0,
        width: image.width() as u32,
        height: image.height() as u32,
        ..CameraCalibration::default()
    };
    graph.push_payload(ports::FRAME, shared_frame_payload(frame));
    graph.push_payload(
        "pose",
        Payload::owned(MAP_POSE_TYPE_KEY, map_pose(index, posed)),
    );
    graph.push_payload(
        "calibration",
        Payload::owned(CameraCalibration::TYPE_KEY, calibration),
    );
    graph.tick().expect("tick");
    let _ = graph.take_payload("timing");
}

#[test]
fn only_a_gpu_node_takes_the_device_and_only_once() {
    let before = device_uses();
    let registry = common::registry();
    let template = TrackedDetectorTemplate::new(Dictionary::Aruco4x4_50, 8);
    let mut tags = compile_on_gpu_engine(
        &registry,
        tracked_detector_graph(&registry, &template).expect("tracked graph"),
    );
    for t in 0..6 {
        let frame = Arc::new(common::samples::scene(t as usize, t * 33_000_000));
        common::run_graph(&mut tags, &frame);
    }
    assert_eq!(
        device_uses(),
        before,
        "loading, registering or running a tag graph took the GPU"
    );
    assert_eq!(eidos_daedalus::gpu::probe::sweeps_run(), 0);

    // `dense.map`, calibrated: nothing GPU before its first pose.
    let mut dense = dense_graph(&registry);
    for t in 0..6 {
        tick_dense(&mut dense, t, false);
    }
    assert_eq!(
        device_uses(),
        before,
        "dense.map touched the GPU on a calibrated tick without a pose"
    );
    tick_dense(&mut dense, 6, true);
    assert!(
        device_uses() > before,
        "dense.map's first pose starts its GPU path"
    );

    let before = device_uses();
    let mut invert = invert_graph(&registry);
    for t in 0..20u64 {
        let frame = Arc::new(common::samples::scene(0, t * 33_000_000));
        invert.push_payload(ports::FRAME, shared_frame_payload(frame));
        invert.tick().expect("tick");
        let _ = invert.take_payload("image");
        let _ = invert.take_payload("backend");
    }
    assert_eq!(
        device_uses(),
        before + 1,
        "gpu.invert takes the engine's device on its first tick only"
    );
}
