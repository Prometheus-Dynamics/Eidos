//! Who takes the GPU: only a node that can use it, once. A tag graph never
//! takes the device or runs the backend probe, even on an engine with its GPU
//! on, and a GPU node takes the engine's device on its first tick and not on
//! the later ones (`gpu::device_uses`).
//!
//! One test, so no other test of the binary moves the process-wide count.
#![cfg(feature = "gpu")]

mod common;

use std::sync::Arc;

use daedalus::data::model::Value;
use daedalus::data::to_value::ToValue;
use daedalus::engine::{Engine, EngineConfig, GpuBackend, HostGraph};
use daedalus::planner::Graph;
use daedalus::runtime::handler_registry::HandlerRegistry;
use daedalus::runtime::handles::PortHandle;
use daedalus::runtime::plugins::PluginRegistry;
use eidos_core::FrameLease;
use eidos_daedalus::aruco::Dictionary;
use eidos_daedalus::backend::ComputeBackend;
use eidos_daedalus::gpu::device_uses;
use eidos_daedalus::gpu_invert::InvertConfig;
use eidos_daedalus::templates::{TrackedDetectorTemplate, ports, tracked_detector_graph};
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
