//! The compute backend of the nodes with a GPU path (`gpu.invert`, and
//! `dense.map`): the CPU by default, the GPU when the config asks for it and
//! the build and the machine have one, the CPU with a status otherwise; and
//! no device round trip in their graphs' plans.
//!
//! The GPU cases run on the build's GPU (`gpu` feature) when an adapter
//! opens, and check the CPU fallback's status otherwise; they never fail for
//! want of a GPU.

#![allow(clippy::print_stderr)] // the backend and the plan are reported

mod common;

use std::sync::Arc;

use daedalus::data::model::Value;
use daedalus::data::to_value::ToValue;
use daedalus::engine::HostGraph;
use daedalus::runtime::handler_registry::HandlerRegistry;
use daedalus::runtime::handles::PortHandle;
use eidos_core::FrameLease;
use eidos_daedalus::backend::{BackendStatus, ComputeBackend, gpu_backend_name};
use eidos_daedalus::gpu_invert::InvertConfig;
use eidos_daedalus::templates::ports;
use eidos_daedalus::types::Bytes;
use eidos_test_fixtures::{FixturePattern, FixtureSize, FrameFixture};
use styx_core::daedalus::shared_frame_payload;

const WIDTH: u32 = 130;
const HEIGHT: u32 = 37;

fn frame(seed: u8) -> Arc<FrameLease> {
    let mut frame = FrameFixture::new(FixtureSize {
        width: WIDTH,
        height: HEIGHT,
    })
    .pattern(FixturePattern::Solid(0))
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data()[..WIDTH as usize].iter_mut().enumerate() {
                *value = (x * 7 + y * 13) as u8 ^ seed;
            }
        });
    Arc::new(frame)
}

fn invert_graph(config: Option<InvertConfig>) -> HostGraph<HandlerRegistry> {
    let registry = common::registry();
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
    if let Some(config) = config
        && let Value::Struct(members) = config.to_value()
    {
        for member in members {
            builder = builder.const_input(&node(&member.name), Some(member.value));
        }
    }
    compile_with_gpu(&registry, builder.build())
}

/// Compiles `graph` on an engine with its GPU on (the `gpu` build), so the
/// nodes see the engine's wgpu device when there is an adapter; the default
/// engine (GPU off) without the feature.
fn compile_with_gpu(
    registry: &daedalus::runtime::plugins::PluginRegistry,
    graph: daedalus::planner::Graph,
) -> HostGraph<HandlerRegistry> {
    #[allow(unused_mut)]
    let mut config = daedalus::engine::EngineConfig::default();
    #[cfg(feature = "gpu")]
    {
        config.gpu = daedalus::engine::GpuBackend::Device;
    }
    daedalus::engine::Engine::new(config)
        .expect("engine")
        .compile_registry(registry, graph)
        .expect("compile graph")
}

fn expected(frame: &FrameLease) -> Vec<u8> {
    let image = eidos_frame::BorrowedLuma::from_frame(frame).expect("luma");
    (0..image.height())
        .flat_map(|y| image.line(y).iter().map(|&p| 255 - p).collect::<Vec<_>>())
        .collect()
}

/// Ticks `graph` with frames until an image comes out (the GPU's comes a
/// tick or more after its frame); returns it, the frame it is of, and the
/// backend the node reported.
fn run_until_image(graph: &mut HostGraph<HandlerRegistry>) -> (Vec<u8>, Vec<u8>, String) {
    let mut sent = Vec::new();
    for tick in 0..2000 {
        let f = frame(tick as u8);
        sent.push(expected(&f));
        graph.push_payload(ports::FRAME, shared_frame_payload(f));
        graph.tick().expect("tick");
        let backend = graph
            .take_payload("backend")
            .and_then(|p| p.get_ref::<String>().cloned())
            .expect("backend output");
        if let Some(image) = graph.take_payload("image") {
            let bytes = image.get_ref::<Bytes>().expect("bytes").bytes.clone();
            // The GPU path's image is of an earlier frame: find it.
            let of = sent
                .iter()
                .rev()
                .find(|e| **e == bytes)
                .cloned()
                .unwrap_or_default();
            return (bytes, of, backend);
        }
        if backend == "gpu" {
            // Give the GPU time between ticks (the node never waits).
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    }
    panic!("no image in 2000 ticks");
}

#[test]
fn the_default_backend_is_the_cpu() {
    assert_eq!(InvertConfig::default().backend, ComputeBackend::Cpu);
    let mut graph = invert_graph(None);
    let (image, of, backend) = run_until_image(&mut graph);
    assert_eq!(backend, BackendStatus::Cpu.name());
    assert_eq!(image, of);
    assert_eq!(image, expected(&frame(0)));
}

#[test]
fn the_gpu_backend_matches_the_cpu_or_falls_back_with_a_status() {
    let mut graph = invert_graph(Some(InvertConfig {
        backend: ComputeBackend::Gpu,
    }));
    let (image, of, backend) = run_until_image(&mut graph);
    eprintln!("gpu.invert asked for the GPU ran on: {backend}");
    assert!(!of.is_empty(), "the image is no frame's inverse");
    assert_eq!(image, of);
    if gpu_backend_name() == "none" {
        assert_eq!(backend, BackendStatus::CpuNoGpuBuild.name());
    } else {
        assert!(
            backend == BackendStatus::Gpu.name() || backend == BackendStatus::CpuNoAdapter.name(),
            "backend {backend}"
        );
        if backend != "gpu" {
            eprintln!("skipping the GPU check: no adapter ({backend})");
        }
    }
}

/// The plans of the GPU-capable nodes' graphs move no payload between
/// residencies: the GPU work is inside the node (upload, kernels and
/// readback in one handler), so a chain never goes CPU -> GPU -> CPU through
/// the planner's adapters.
#[test]
fn the_plans_have_no_device_round_trips() {
    let graph = invert_graph(Some(InvertConfig {
        backend: ComputeBackend::Gpu,
    }));
    assert_no_device_transfers(&graph);
    assert_configured_device(&graph, "eidos:gpu.invert", ComputeBackend::Gpu);
    let graph = invert_graph(None);
    assert_configured_device(&graph, "eidos:gpu.invert", ComputeBackend::Cpu);
    // dense.map with its sweep on the GPU: frame, pose and calibration in,
    // CPU outputs; the sweep's uploads and readback are inside the node.
    let registry = common::registry();
    let node = |port: &str| PortHandle::new("node", port);
    let mut builder = registry
        .graph_builder()
        .expect("builder")
        .input_typed::<FrameLease>(ports::FRAME)
        .and_then(|b| b.input_typed::<eidos_daedalus::mapping::MapPose>("pose"))
        .and_then(|b| b.input_typed::<eidos_daedalus::types::CameraCalibration>("calibration"))
        .and_then(|b| b.try_node_id("eidos:dense.map", "node"))
        .and_then(|b| b.try_connect(ports::FRAME, &node("frame")))
        .and_then(|b| b.try_connect("pose", &node("pose")))
        .and_then(|b| b.try_connect("calibration", &node("calibration")))
        .and_then(|b| b.try_connect(&node("mesh_chunk"), "mesh_chunk"))
        .and_then(|b| b.try_connect(&node("depth"), "depth"))
        .and_then(|b| b.try_connect(&node("timing"), "timing"))
        .expect("graph");
    let config = eidos_daedalus::dense::DenseConfig {
        backend: ComputeBackend::Gpu,
        ..Default::default()
    };
    if let Value::Struct(members) = config.to_value() {
        for member in members {
            builder = builder.const_input(&node(&member.name), Some(member.value));
        }
    }
    let graph = compile_with_gpu(&registry, builder.build());
    assert_no_device_transfers(&graph);
    assert_configured_device(&graph, "eidos:dense.map", ComputeBackend::Gpu);
}

/// The plan reports the device the node's `backend` config chose: the GPU
/// with a GPU engine (the `gpu` build), the CPU with the fallback's reason
/// without one, the CPU for the default config; its `compute` stays the
/// CPU's either way (the GPU work is inside the node).
fn assert_configured_device(graph: &HostGraph<HandlerRegistry>, id: &str, backend: ComputeBackend) {
    use daedalus::runtime::NodeDevice;
    let plan = graph.explain_plan();
    let node = plan
        .nodes
        .iter()
        .find(|n| n.id == id)
        .unwrap_or_else(|| panic!("{id} in the plan: {plan}"));
    let reason = node.device_reason.as_deref().unwrap_or_default();
    eprintln!("{id}: {:?} ({reason})", node.device);
    assert_eq!(node.compute, daedalus::ComputeAffinity::CpuOnly);
    match (backend, cfg!(feature = "gpu")) {
        (ComputeBackend::Gpu, true) => {
            assert_eq!(node.device, NodeDevice::Gpu);
            assert_eq!(reason, "config backend = gpu");
        }
        (ComputeBackend::Gpu, false) => {
            assert_eq!(node.device, NodeDevice::Cpu);
            assert_eq!(reason, "config backend = gpu, no GPU backend: CPU fallback");
        }
        (ComputeBackend::Cpu | ComputeBackend::Auto, _) => {
            assert_eq!(node.device, NodeDevice::Cpu);
        }
    }
}

fn assert_no_device_transfers(graph: &HostGraph<HandlerRegistry>) {
    let plan = graph.explain_plan();
    eprintln!("{plan}");
    assert!(
        plan.crossing_edges.is_empty(),
        "edges cross residencies: {plan}"
    );
    assert!(
        plan.device_round_trips().is_empty(),
        "CPU -> GPU -> CPU round trips: {:?}\n{plan}",
        plan.device_round_trips()
    );
    for edge in &plan.edges {
        let (up, down) = edge
            .transport
            .as_ref()
            .map_or((0, 0), |t| t.device_transfers());
        assert_eq!((up, down), (0, 0), "edge {} transfers: {plan}", edge.index);
    }
}

/// `Auto` is quiet and takes the CPU without a device; with one the node
/// measures (`gpu::probe`), so it resolves to the GPU only with the feature.
#[test]
fn auto_is_the_default_and_needs_a_device() {
    use eidos_daedalus::backend::resolve_backend;
    assert_eq!(ComputeBackend::default(), ComputeBackend::Auto);
    assert_eq!(
        resolve_backend(ComputeBackend::Auto, false),
        BackendStatus::Cpu
    );
    let with_device = resolve_backend(ComputeBackend::Auto, true);
    if cfg!(feature = "gpu") {
        assert_eq!(with_device, BackendStatus::Gpu);
    } else {
        assert_eq!(with_device, BackendStatus::Cpu);
    }
}
