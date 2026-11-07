//! The generated catalog nodes: every operation has a descriptor and a node,
//! node ids stay stable, each node in a graph produces what its op called
//! directly does, a running node allocates nothing in Eidos code per frame,
//! and `docs/daedalus.md` lists exactly the generated nodes.

mod common;

use eidos_daedalus::ids;
use std::any::Any;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::sync::Arc;

use common::alloc::{CountingAllocator, allocations_during};
use common::samples::{self, Sample};
use daedalus::data::model::{TypeExpr, Value};
use daedalus::engine::{Engine, EngineConfig, HostGraph, RuntimeMode};
use daedalus::planner::Graph;
use daedalus::registry::capability::NodeDecl;
use daedalus::registry::ids::NodeId;
use daedalus::runtime::NodeError;
use daedalus::runtime::handler_registry::HandlerRegistry;
use daedalus::runtime::handles::PortHandle;
use daedalus::runtime::plugins::PluginRegistry;
use daedalus::transport::Payload;
use eidos_core::CvOperationId;
use eidos_core::catalog::{IoKind, OpDescriptor, OpInputs, OpOutputs, ParamKind, ParamValue};
use eidos_daedalus::aruco::{APRILTAG_DETECTOR_GROUP_ID, APRILTAG_TRACKED_DETECTOR_GROUP_ID};
use eidos_daedalus::catalog::{
    HAND_WRITTEN, HAND_WRITTEN_ONLY, MAX_PORTS, catalogs, descriptor, descriptors, payload, share,
    type_key, value,
};

#[global_allocator]
static GLOBAL: CountingAllocator = CountingAllocator;

/// Most candidates a kind offers (frames: luma, RGB, RGBA, Bayer, YUYV).
const CANDIDATES: usize = 5;

/// The op nodes the plugin had before the catalog; their ids must not
/// change.
const EARLIER_IDS: &[&str] = &[
    "color.rgb_to_hsv",
    "color.rgb_to_ycbcr",
    "color.to_luma",
    "filter.bilateral",
    "filter.box_blur",
    "filter.clahe",
    "filter.contrast_stretch",
    "filter.difference_of_gaussians",
    "filter.edges",
    "filter.equalize_histogram",
    "filter.gamma",
    "filter.gaussian_blur",
    "filter.high_boost",
    "filter.laplacian_of_gaussian",
    "filter.median_blur",
    "filter.min_max_normalize",
    "filter.recursive_gaussian",
    "filter.sobel",
    "filter.speckle_denoise",
    "filter.unsharp_mask",
    "geometry.crop",
    "geometry.flip",
    "geometry.resize",
    "geometry.rotate",
    "mask.adaptive_gaussian_threshold",
    "mask.adaptive_mean_threshold",
    "mask.border_clear",
    "mask.bradley_roth_threshold",
    "mask.hole_fill",
    "mask.hysteresis_threshold",
    "mask.invert",
    "mask.majority",
    "mask.morphology",
    "mask.niblack_threshold",
    "mask.otsu_threshold",
    "mask.remove_small_holes",
    "mask.remove_small_noise",
    "mask.sauvola_threshold",
    "mask.skeletonize",
    "mask.threshold",
    "mask.triangle_threshold",
    "motion.frame_difference",
    "motion.threshold_difference",
];

fn generated() -> impl Iterator<Item = &'static OpDescriptor> {
    descriptors().filter(|descriptor| !HAND_WRITTEN.contains(&descriptor.name))
}

fn node_decls(registry: &PluginRegistry) -> BTreeMap<String, NodeDecl> {
    registry
        .combined_transport_capabilities()
        .expect("capabilities")
        .nodes()
        .values()
        .map(|decl| (decl.id.0.to_string(), decl.clone()))
        .collect()
}

/// A node metadata entry, decoded from the declaration's JSON.
fn meta(decl: &NodeDecl, key: &str) -> Option<Value> {
    serde_json::from_str(decl.metadata_json.get(key)?).ok()
}

#[test]
fn every_operation_has_a_descriptor_and_every_descriptor_a_node() {
    // Every operation the planners do not only plan is in a catalog, once.
    for descriptor in descriptors() {
        assert!(
            descriptor.id.is_catalog_operation(),
            "{} has id {:?}",
            descriptor.name,
            descriptor.id
        );
    }
    let missing: Vec<_> = CvOperationId::ALL
        .iter()
        .filter(|id| {
            id.is_catalog_operation() && !descriptors().any(|descriptor| descriptor.id == **id)
        })
        .collect();
    assert!(
        missing.is_empty(),
        "operations without a descriptor: {missing:?}"
    );

    // Names are unique, `crate.op`, and each catalog keeps to its crate.
    let mut names = BTreeSet::new();
    for catalog in catalogs() {
        let group = catalog.first().expect("a catalog lists operations").group();
        for descriptor in catalog {
            assert!(names.insert(descriptor.name), "{} twice", descriptor.name);
            assert_eq!(descriptor.group(), group, "{}", descriptor.name);
            assert!(
                descriptor.name.bytes().all(|byte| byte.is_ascii_lowercase()
                    || byte.is_ascii_digit()
                    || b"._".contains(&byte)),
                "{}",
                descriptor.name
            );
            assert!(!descriptor.summary.is_empty(), "{}", descriptor.name);
            assert!(!descriptor.outputs.is_empty(), "{}", descriptor.name);
            assert!(
                descriptor.inputs.len() <= MAX_PORTS && descriptor.outputs.len() <= MAX_PORTS,
                "{}",
                descriptor.name
            );
            descriptor
                .instantiate_default()
                .unwrap_or_else(|error| panic!("{}: {error}", descriptor.name));
        }
    }
    for name in HAND_WRITTEN {
        assert!(
            descriptor(name).is_some(),
            "{name} is hand-written but not in a catalog"
        );
    }

    // Every kind is some port's.
    for kind in IoKind::ALL {
        assert!(
            descriptors().any(|descriptor| descriptor
                .inputs
                .iter()
                .chain(descriptor.outputs)
                .any(|port| port.kind == *kind)),
            "no operation uses {kind:?}"
        );
    }

    // The plugin's nodes are exactly the catalog's.
    let registry = common::registry();
    let nodes: BTreeSet<String> = node_decls(&registry)
        .into_keys()
        .filter(|id| id.starts_with("eidos:"))
        .collect();
    // ...and the AprilTag detectors, the ArUco detector groups with an
    // AprilTag dictionary, and the hand-written nodes without an operation.
    let expected: BTreeSet<String> = descriptors()
        .map(|descriptor| format!("eidos:{}", descriptor.name))
        .chain([
            APRILTAG_DETECTOR_GROUP_ID.to_owned(),
            APRILTAG_TRACKED_DETECTOR_GROUP_ID.to_owned(),
        ])
        .chain(HAND_WRITTEN_ONLY.iter().map(|name| format!("eidos:{name}")))
        .collect();
    assert_eq!(nodes, expected);
}

#[test]
fn earlier_node_ids_are_kept() {
    let registry = common::registry();
    let nodes = node_decls(&registry);
    for name in EARLIER_IDS {
        assert!(nodes.contains_key(&format!("eidos:{name}")), "{name}");
    }
    assert_eq!(EARLIER_IDS.len(), 43);
}

#[test]
fn generated_nodes_declare_their_descriptor() {
    let registry = common::registry();
    let nodes = node_decls(&registry);
    for descriptor in generated() {
        let id = format!("eidos:{}", descriptor.name);
        let decl = &nodes[&id];
        // Daedalus keeps ports in its own order; find them by name.
        let input = |name: &str| {
            decl.inputs
                .iter()
                .find(|port| port.name == name)
                .unwrap_or_else(|| panic!("{id} has no input {name}"))
        };
        assert_eq!(
            decl.inputs.len(),
            descriptor.inputs.len() + descriptor.params.len(),
            "{id} inputs"
        );
        for port in descriptor.inputs {
            let declared = input(port.name);
            assert_eq!(
                declared.type_key.as_str(),
                type_key(port.kind),
                "{id}.{}",
                port.name
            );
            assert_eq!(declared.optional, port.optional, "{id}.{}", port.name);
        }
        for spec in descriptor.params {
            let port = input(spec.name);
            assert!(
                port.const_value_json.is_some(),
                "{id}.{} default",
                spec.name
            );
            if let ParamKind::Int { min, max } = spec.kind {
                assert_eq!(
                    meta(decl, &format!("inputs.{}.min", spec.name)),
                    Some(Value::Int(min))
                );
                assert_eq!(
                    meta(decl, &format!("inputs.{}.max", spec.name)),
                    Some(Value::Int(max))
                );
            }
            if let ParamKind::Enum(variants) = spec.kind {
                let Some(TypeExpr::Enum(declared)) = &port.schema else {
                    panic!("{id}.{} is an enum port", spec.name);
                };
                // Daedalus normalizes enum types, sorting their variants.
                let declared: BTreeSet<&str> = declared
                    .iter()
                    .map(|variant| variant.name.as_str())
                    .collect();
                let expected: BTreeSet<&str> =
                    variants.iter().map(|variant| variant.name).collect();
                assert_eq!(declared, expected, "{id}.{}", spec.name);
            }
        }
        let outputs: Vec<(&str, &str)> = decl
            .outputs
            .iter()
            .map(|port| (port.name.as_str(), port.type_key.as_str()))
            .collect();
        let expected: Vec<(&str, &str)> = descriptor
            .outputs
            .iter()
            .map(|port| (port.name, type_key(port.kind)))
            .collect();
        assert_eq!(outputs, expected, "{id} outputs");
        assert_eq!(
            meta(decl, "eidos.operation"),
            Some(Value::String(descriptor.name.into())),
            "{id}"
        );
        assert_eq!(
            meta(decl, "eidos.operation_id"),
            Some(Value::Int(i64::from(descriptor.id as u16))),
            "{id}"
        );
    }
}

/// An op's inputs, as Eidos values inside payloads, and the op's output
/// descriptions after each of two direct calls on them.
struct Case {
    inputs: Vec<Payload>,
    direct: [Vec<String>; 2],
}

/// The first sample candidate `descriptor`'s op runs on with default
/// parameters, and what two direct calls produce.
fn direct_case(descriptor: &OpDescriptor) -> Case {
    let mut errors = Vec::new();
    for candidate in 0..CANDIDATES {
        let inputs: Vec<Payload> = descriptor
            .inputs
            .iter()
            .map(|port| {
                let mut samples = samples::inputs(port.kind, 1);
                let index = candidate.min(samples.len() - 1);
                payload(port.kind, samples.swap_remove(index))
                    .unwrap_or_else(|_| panic!("{} sample is not its kind", port.name))
            })
            .collect();
        let mut outputs: Vec<Sample> = descriptor
            .outputs
            .iter()
            .map(|port| samples::output(port.kind))
            .collect();
        let mut op = descriptor.instantiate_default().expect("op");
        let mut run = || {
            let values: Vec<Option<&dyn Any>> = descriptor
                .inputs
                .iter()
                .zip(&inputs)
                .map(|(port, payload)| value(port.kind, payload))
                .collect();
            let mut slots: Vec<&mut dyn Any> = outputs
                .iter_mut()
                .map(|value| &mut **value as &mut dyn Any)
                .collect();
            op.apply(&OpInputs::new(&values), &mut OpOutputs::new(&mut slots))?;
            Ok::<_, eidos_core::EidosError>(
                outputs
                    .iter()
                    .map(|value| samples::describe(&**value))
                    .collect::<Vec<_>>(),
            )
        };
        match (run(), run()) {
            (Ok(first), Ok(second)) => {
                return Case {
                    inputs,
                    direct: [first, second],
                };
            }
            (Err(error), _) | (_, Err(error)) => errors.push(error.to_string()),
        }
    }
    panic!("{} ran on no sample: {errors:?}", descriptor.name);
}

/// Host port names, by port index.
const INPUTS: [&str; MAX_PORTS] = ["in0", "in1", "in2", "in3", "in4", "in5", "in6", "in7"];
const OUTPUTS: [&str; MAX_PORTS] = [
    "out0", "out1", "out2", "out3", "out4", "out5", "out6", "out7",
];

/// Host inputs `in<i>` into node `id`'s data inputs, its outputs to host
/// outputs `out<i>`, and `constants` on its parameter ports.
fn node_graph(
    registry: &PluginRegistry,
    descriptor: &OpDescriptor,
    id: &str,
    constants: &[(&str, Value)],
) -> Graph {
    let mut builder = registry.graph_builder().expect("builder");
    for (index, port) in descriptor.inputs.iter().enumerate() {
        builder = builder.input_as(
            INPUTS[index],
            TypeExpr::Opaque(type_key(port.kind).to_owned()),
        );
    }
    let mut builder = builder.try_node_id(id, "op").expect("node");
    for (index, port) in descriptor.inputs.iter().enumerate() {
        builder = builder
            .try_connect(INPUTS[index], &PortHandle::new("op", port.name))
            .unwrap_or_else(|error| panic!("{id}.{}: {error}", port.name));
    }
    for (index, port) in descriptor.outputs.iter().enumerate() {
        builder = builder
            .try_connect(&PortHandle::new("op", port.name), OUTPUTS[index])
            .unwrap_or_else(|error| panic!("{id}.{}: {error}", port.name));
    }
    for (port, value) in constants {
        builder = builder.const_input(&PortHandle::new("op", *port), Some(value.clone()));
    }
    builder.build()
}

fn compile(registry: &PluginRegistry, graph: Graph) -> HostGraph<HandlerRegistry> {
    Engine::new(EngineConfig::default().with_runtime_mode(RuntimeMode::Serial))
        .expect("engine")
        .compile_registry(registry, graph)
        .expect("compile graph")
}

/// Pushes `inputs`, ticks once and takes every output.
fn tick(host: &mut HostGraph<HandlerRegistry>, inputs: &[Payload], outputs: usize) -> Vec<Payload> {
    for (index, input) in inputs.iter().enumerate() {
        host.push_payload(INPUTS[index], input.clone());
    }
    let telemetry = host.tick().expect("tick");
    host.recycle_telemetry(telemetry);
    (0..outputs)
        .map(|index| {
            host.take_payload(OUTPUTS[index])
                .unwrap_or_else(|| panic!("no output {index}"))
        })
        .collect()
}

#[test]
fn every_generated_node_matches_its_op_called_directly() {
    let registry = common::registry();
    // Each node gets its own graph, so the nodes are independent.
    let generated: Vec<_> = generated().collect();
    common::for_each_parallel(&generated, |_, &descriptor| {
        let id = format!("eidos:{}", descriptor.name);
        let case = direct_case(descriptor);
        let mut host = compile(&registry, node_graph(&registry, descriptor, &id, &[]));
        for direct in &case.direct {
            let outputs = tick(&mut host, &case.inputs, descriptor.outputs.len());
            let graph: Vec<String> = descriptor
                .outputs
                .iter()
                .zip(&outputs)
                .map(|(port, payload)| {
                    samples::describe(
                        value(port.kind, payload)
                            .unwrap_or_else(|| panic!("{id}.{} is not its kind", port.name)),
                    )
                })
                .collect();
            assert_eq!(&graph, direct, "{id}");
        }
    });
}

#[test]
fn patched_parameters_rebuild_the_op() {
    let registry = common::registry();
    let blur = descriptor("filter.gaussian_blur").expect("blur");
    let radius = blur
        .params
        .iter()
        .position(|spec| spec.name == "radius")
        .expect("radius");
    let border = blur
        .params
        .iter()
        .position(|spec| spec.name == "border")
        .expect("border");
    let mut values: Vec<ParamValue> = blur.params.iter().map(|spec| spec.default).collect();
    values[radius] = ParamValue::Int(5);
    values[border] = blur.params[border].variant("clamp").expect("clamp");
    let frame = samples::scene(0, 1);
    let mut expected = samples::output(IoKind::Frame);
    (blur.instantiate)(&values)
        .expect("op")
        .apply(
            &OpInputs::new(&[Some(&frame as &dyn Any)]),
            &mut OpOutputs::new(&mut [&mut *expected as &mut dyn Any]),
        )
        .expect("blur");

    let graph = node_graph(
        &registry,
        blur,
        "eidos:filter.gaussian_blur",
        &[
            ("radius", Value::Int(5)),
            // Variant names match case-insensitively.
            ("border", Value::String("Clamp".into())),
        ],
    );
    let mut host = compile(&registry, graph);
    let input = payload(IoKind::Frame, Box::new(frame)).expect("frame payload");
    let output = tick(&mut host, &[input], 1);
    assert_eq!(
        samples::describe(value(IoKind::Frame, &output[0]).expect("frame")),
        samples::describe(&*expected)
    );
}

#[test]
fn catalog_masks_feed_the_aruco_quad_search() {
    let registry = common::registry();
    let frame = Arc::new(common::marker_scene(
        eidos_aruco::ArucoDictionaryKind::Aruco4x4_50,
        &[3, 10, 17],
        320,
        200,
        0,
        1,
    ));
    let port = PortHandle::new;
    let graph = registry
        .graph_builder()
        .expect("builder")
        .input_typed::<eidos_core::FrameLease>("frame")
        .expect("frame input")
        .try_node_id("eidos:mask.adaptive_mean_threshold", "threshold")
        .and_then(|builder| builder.try_node_id(ids::QUADS, "quads"))
        .and_then(|builder| builder.try_node_id(ids::DECODE, "decode"))
        .and_then(|builder| builder.try_connect("frame", &port("threshold", "frame")))
        .and_then(|builder| builder.try_connect("frame", &port("decode", "frame")))
        .and_then(|builder| builder.try_connect(&port("threshold", "mask"), &port("quads", "mask")))
        .and_then(|builder| builder.try_connect(&port("quads", "quads"), &port("decode", "quads")))
        .and_then(|builder| builder.try_connect(&port("decode", "detections"), "out"))
        .expect("graph")
        .const_input(&port("threshold", "invert"), Some(Value::Bool(true)))
        .build();
    let mut host = compile(&registry, graph);
    host.push_payload(
        "frame",
        styx_core::daedalus::shared_frame_payload(Arc::clone(&frame)),
    );
    let telemetry = host.tick().expect("tick");
    host.recycle_telemetry(telemetry);
    let detections = host.take_payload("out").expect("detections");
    let ids: Vec<u32> = detections
        .get_ref::<eidos_daedalus::types::Detections>()
        .expect("detections")
        .detections
        .items
        .iter()
        .map(|detection| detection.id)
        .collect();
    assert_eq!(ids.len(), 3, "{ids:?}");
}

/// Registers `shadow:<name>`: `descriptor`'s node declaration with a handler
/// that reads every input as the real node does and pushes `outputs` (new
/// payloads sharing them, as the real node pushes its pooled outputs)
/// without running the op.
fn register_shadow(
    registry: &mut PluginRegistry,
    descriptor: &'static OpDescriptor,
    outputs: Vec<Payload>,
) -> String {
    let id = format!("shadow:{}", descriptor.name);
    let mut decl = node_decls(registry)[&format!("eidos:{}", descriptor.name)].clone();
    decl.id = NodeId::new(id.clone());
    registry.register_node_decl(decl).expect("shadow decl");
    registry
        .handlers
        .try_on(&id, move |_node, _ctx, io| {
            for port in descriptor.inputs {
                if io.get_payload(port.name).is_none() && !port.optional {
                    return Err(NodeError::InvalidInput(port.name.to_owned()));
                }
            }
            for spec in descriptor.params {
                let _ = io.get_payload(spec.name);
            }
            for (port, output) in descriptor.outputs.iter().zip(&outputs) {
                let shared = share(port.kind, output).expect("output of its kind");
                io.push_payload(port.name, shared);
            }
            Ok(())
        })
        .expect("shadow handler");
    id
}

/// Allocations per frame over eight frames, after four warm-up frames.
fn allocations_per_frame(
    host: &mut HostGraph<HandlerRegistry>,
    inputs: &[Payload],
    outputs: usize,
) -> Vec<u64> {
    for _ in 0..4 {
        tick(host, inputs, outputs);
    }
    (0..8)
        .map(|_| {
            allocations_during(|| {
                tick(host, inputs, outputs);
            })
            .0
        })
        .collect()
}

/// Daedalus allocates a fixed amount per tick (payload envelopes, host
/// queues), so each node is measured against a shadow with the same
/// declaration that does no work: in steady state both must allocate the
/// same per frame.
#[test]
fn generated_nodes_allocate_nothing_in_eidos_code_per_frame() {
    let mut registry = common::registry();
    let mut cases = Vec::new();
    for descriptor in generated() {
        let case = direct_case(descriptor);
        let id = format!("eidos:{}", descriptor.name);
        let mut host = compile(&registry, node_graph(&registry, descriptor, &id, &[]));
        let outputs = tick(&mut host, &case.inputs, descriptor.outputs.len());
        drop(host);
        let shadow = register_shadow(&mut registry, descriptor, outputs);
        cases.push((descriptor, id, shadow, case.inputs));
    }
    let mut differing = Vec::new();
    for (descriptor, id, shadow, inputs) in cases {
        let outputs = descriptor.outputs.len();
        let mut real = compile(&registry, node_graph(&registry, descriptor, &id, &[]));
        let mut baseline = compile(&registry, node_graph(&registry, descriptor, &shadow, &[]));
        let real = allocations_per_frame(&mut real, &inputs, outputs);
        let baseline = allocations_per_frame(&mut baseline, &inputs, outputs);
        if real != baseline {
            differing.push(format!("{id}: {real:?} vs shadow {baseline:?}"));
        }
    }
    assert!(
        differing.is_empty(),
        "nodes allocating per frame: {differing:#?}"
    );
}

/// The generated nodes as `docs/daedalus.md` lists them.
fn catalog_table() -> String {
    let mut text = String::new();
    let mut group = "";
    for descriptor in generated() {
        if descriptor.group() != group {
            group = descriptor.group();
            let _ = write!(
                text,
                "\n#### {group}\n\n| Node | Inputs | Outputs | Parameters |\n| --- | --- | --- | --- |\n"
            );
        }
        let ports = |ports: &[eidos_core::catalog::OpPort]| {
            ports
                .iter()
                .map(|port| {
                    let optional = if port.optional { " (optional)" } else { "" };
                    format!("`{}`: {}{optional}", port.name, port.kind.name())
                })
                .collect::<Vec<_>>()
                .join(", ")
        };
        let params = descriptor
            .params
            .iter()
            .map(|spec| {
                let value = match (spec.kind, spec.default) {
                    (ParamKind::Enum(variants), ParamValue::Enum(index)) => {
                        let names: Vec<&str> =
                            variants.iter().map(|variant| variant.name).collect();
                        format!(
                            "`{}` of {}",
                            variants[usize::from(index)].name,
                            names.join("/")
                        )
                    }
                    (ParamKind::Int { min, max }, ParamValue::Int(value)) => {
                        format!("{value}, {min}..={max}")
                    }
                    (ParamKind::Float { min, max }, ParamValue::Float(value)) => {
                        format!("{value}, {min}..={max}")
                    }
                    (_, ParamValue::Bool(value)) => format!("{value}"),
                    (kind, default) => panic!("{kind:?} with default {default:?}"),
                };
                format!("`{}` ({value})", spec.name)
            })
            .collect::<Vec<_>>()
            .join(", ");
        let _ = writeln!(
            text,
            "| `eidos:{}` | {} | {} | {params} |",
            descriptor.name,
            ports(descriptor.inputs),
            ports(descriptor.outputs)
        );
    }
    text
}

#[test]
fn the_docs_list_every_generated_node() {
    const START: &str = "<!-- catalog:start -->\n";
    const END: &str = "<!-- catalog:end -->";
    let docs = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/daedalus.md"),
    )
    .expect("docs/daedalus.md");
    let start = docs.find(START).expect("catalog start marker") + START.len();
    let end = docs.find(END).expect("catalog end marker");
    let table = catalog_table();
    assert!(
        docs[start..end] == table,
        "docs/daedalus.md's catalog is stale; between the markers it should read:\n{table}"
    );
}
