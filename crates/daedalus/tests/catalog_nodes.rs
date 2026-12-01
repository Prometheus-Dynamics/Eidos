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

use common::TestGraph;
use common::alloc::{CountingAllocator, allocations_during, exclusive};
use common::samples::{self, Sample};
use daedalus::layers::graph::{GraphBody, Lit};
use daedalus::layers::value::Value;
use daedalus::prelude::LoadedHost;
use daedalus_abi::{OwnedStep, SlotState, Slots, Step, StepCx, StepEnd};
use daedalus_cpu::steps::CpuStepBody;
use daedalus_registry::{Entry, OwnedBody, OwnedDecl, OwnedPort, Registry, TypeRef};
use daedalus_runner::{UNSTAMPED, put_typed};
use eidos_core::CvOperationId;
use eidos_core::catalog::{IoKind, OpDescriptor, OpInputs, OpOutputs, ParamKind, ParamValue};
use eidos_daedalus::aruco::{APRILTAG_DETECTOR_GROUP_ID, APRILTAG_TRACKED_DETECTOR_GROUP_ID};
use eidos_daedalus::catalog::{
    HAND_WRITTEN, HAND_WRITTEN_ONLY, MAX_PORTS, ValueRef, catalogs, descriptor, descriptors,
    payload, type_key, value,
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

fn node_entries(registry: &Registry) -> BTreeMap<String, Entry> {
    registry
        .entries()
        .map(|entry| (entry.decl.id.to_owned(), entry.clone()))
        .collect()
}

fn port_type_key(entry: &Entry, port: &daedalus_registry::PortDecl) -> String {
    match entry.port_type(port) {
        TypeRef::Key(k) => k.as_str().to_owned(),
        TypeRef::Expr(daedalus_types::TypeExpr::Opaque(k)) => k.as_str().to_owned(),
        other => panic!("{}.{}: unexpected type {other:?}", entry.decl.id, port.name),
    }
}

#[test]
fn every_operation_has_a_descriptor_and_every_descriptor_a_node() {
    let _exclusive = exclusive();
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
    let nodes: BTreeSet<String> = node_entries(&registry)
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
    let _exclusive = exclusive();
    let registry = common::registry();
    let nodes = node_entries(&registry);
    for name in EARLIER_IDS {
        assert!(nodes.contains_key(&format!("eidos:{name}")), "{name}");
    }
    assert_eq!(EARLIER_IDS.len(), 43);
}

#[test]
fn generated_nodes_declare_their_descriptor() {
    let _exclusive = exclusive();
    let registry = common::registry();
    let nodes = node_entries(&registry);
    for descriptor in generated() {
        let id = format!("eidos:{}", descriptor.name);
        let entry = &nodes[&id];
        let decl = entry.decl;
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
                port_type_key(entry, declared),
                type_key(port.kind),
                "{id}.{}",
                port.name
            );
            assert_eq!(declared.optional, port.optional, "{id}.{}", port.name);
        }
        for spec in descriptor.params {
            let port = input(spec.name);
            assert!(port.optional, "{id}.{} param is optional", spec.name);
        }
        let outputs: Vec<(String, String)> = decl
            .outputs
            .iter()
            .map(|port| (port.name.to_owned(), port_type_key(entry, port)))
            .collect();
        let expected: Vec<(String, String)> = descriptor
            .outputs
            .iter()
            .map(|port| (port.name.to_owned(), type_key(port.kind).to_owned()))
            .collect();
        assert_eq!(outputs, expected, "{id} outputs");
    }
}

/// An op's inputs, as Eidos values inside payloads, and the op's output
/// descriptions after each of two direct calls on them.
struct Case {
    inputs: Vec<Value>,
    direct: [Vec<String>; 2],
}

/// The first sample candidate `descriptor`'s op runs on with default
/// parameters, and what two direct calls produce.
fn direct_case(descriptor: &OpDescriptor) -> Case {
    let mut errors = Vec::new();
    for candidate in 0..CANDIDATES {
        let inputs: Vec<Value> = descriptor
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
            let read: Vec<Option<ValueRef<'_>>> = descriptor
                .inputs
                .iter()
                .zip(&inputs)
                .map(|(port, payload)| value(port.kind, payload))
                .collect();
            let values: Vec<Option<&dyn Any>> = read
                .iter()
                .map(|value| value.as_ref().map(ValueRef::get))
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
fn node_graph(descriptor: &OpDescriptor, id: &str, constants: &[(&str, Lit)]) -> GraphBody {
    let mut b = TestGraph::new();
    for (index, port) in descriptor.inputs.iter().enumerate() {
        b.host_input(INPUTS[index], type_key(port.kind), false);
    }
    b.add_node(id, "op");
    for (index, port) in descriptor.inputs.iter().enumerate() {
        b.from_host(INPUTS[index], "op", port.name);
    }
    for (index, port) in descriptor.outputs.iter().enumerate() {
        b.to_host("op", port.name, OUTPUTS[index]);
    }
    for (port, value) in constants {
        b.set_const("op", port, value.clone());
    }
    b.build()
}

fn compile(registry: &Registry, graph: GraphBody) -> LoadedHost {
    common::compile(registry, graph)
}

/// Pushes `inputs`, ticks once and takes every output.
fn tick(host: &mut LoadedHost, descriptor: &OpDescriptor, inputs: &[Value]) -> Vec<Value> {
    for (index, (port, input)) in descriptor.inputs.iter().zip(inputs).enumerate() {
        eidos_daedalus::catalog::feed_host(port.kind, host.host(), INPUTS[index], input)
            .expect("feed input");
    }
    let report = host.step().expect("tick");
    assert_eq!(report.faults, 0, "step faulted: {report:?}");
    (0..descriptor.outputs.len())
        .map(|index| {
            host.host()
                .take_value(OUTPUTS[index])
                .expect("take output")
                .unwrap_or_else(|| panic!("no output {index}"))
        })
        .collect()
}

#[test]
fn every_generated_node_matches_its_op_called_directly() {
    let _exclusive = exclusive();
    let registry = common::registry();
    // Each node gets its own graph, so the nodes are independent.
    let generated: Vec<_> = generated().collect();
    common::for_each_parallel(&generated, |_, &descriptor| {
        let id = format!("eidos:{}", descriptor.name);
        let case = direct_case(descriptor);
        let mut host = compile(&registry, node_graph(descriptor, &id, &[]));
        for direct in &case.direct {
            let outputs = tick(&mut host, descriptor, &case.inputs);
            let graph: Vec<String> = descriptor
                .outputs
                .iter()
                .zip(&outputs)
                .map(|(port, payload)| {
                    samples::describe(
                        value(port.kind, payload)
                            .unwrap_or_else(|| panic!("{id}.{} is not its kind", port.name))
                            .get(),
                    )
                })
                .collect();
            assert_eq!(&graph, direct, "{id}");
        }
    });
}

#[test]
fn patched_parameters_rebuild_the_op() {
    let _exclusive = exclusive();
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
        blur,
        "eidos:filter.gaussian_blur",
        &[
            ("radius", Lit::Int(5)),
            // Variant names match case-insensitively.
            ("border", Lit::Str("Clamp".into())),
        ],
    );
    let mut host = compile(&registry, graph);
    let input = payload(IoKind::Frame, Box::new(frame)).expect("frame payload");
    let output = tick(&mut host, blur, &[input]);
    assert_eq!(
        samples::describe(value(IoKind::Frame, &output[0]).expect("frame").get()),
        samples::describe(&*expected)
    );
}

/// The constant a parameter's default stands for on its port: the variant's
/// name for an enum, the value otherwise.
fn default_lit(spec: &eidos_core::catalog::ParamSpec) -> Lit {
    match (spec.default, spec.kind) {
        (ParamValue::Bool(v), _) => Lit::Bool(v),
        (ParamValue::Int(v), _) => Lit::Int(v),
        (ParamValue::Float(v), _) => Lit::Float(v),
        (ParamValue::Enum(index), ParamKind::Enum(variants)) => {
            Lit::Str(variants[usize::from(index)].name.to_owned())
        }
        (ParamValue::Enum(index), _) => Lit::Int(i64::from(index)),
    }
}

#[test]
fn the_planner_gives_every_unset_parameter_its_default() {
    let _exclusive = exclusive();
    let registry = common::registry();
    let config = daedalus::layers::planner::Config::default();
    let mut checked = 0usize;
    for descriptor in generated() {
        let id = format!("eidos:{}", descriptor.name);
        // Inputs only: solving needs no outputs, and no constants are set.
        let mut graph = TestGraph::new();
        for (index, port) in descriptor.inputs.iter().enumerate() {
            graph.host_input(INPUTS[index], type_key(port.kind), false);
        }
        graph.add_node(&id, "op");
        for (index, port) in descriptor.inputs.iter().enumerate() {
            graph.from_host(INPUTS[index], "op", port.name);
        }
        let solved = daedalus::layers::planner::solve(&graph.build(), &registry, &config)
            .unwrap_or_else(|errors| panic!("{id}: {errors:?}"));
        let node = solved
            .nodes
            .iter()
            .find(|node| node.doc.id == id)
            .unwrap_or_else(|| panic!("{id} is not in the solved graph"));
        for spec in descriptor.params {
            assert_eq!(
                node.consts.get(spec.name),
                Some(&default_lit(spec)),
                "{id}.{}",
                spec.name
            );
            checked += 1;
        }
    }
    assert!(checked > 300, "only {checked} parameters checked");
}

#[test]
fn catalog_masks_feed_the_aruco_quad_search() {
    let _exclusive = exclusive();
    let registry = common::registry();
    let frame = Arc::new(common::marker_scene(
        eidos_aruco::ArucoDictionaryKind::Aruco4x4_50,
        &[3, 10, 17],
        320,
        200,
        0,
        1,
    ));
    let mut b = TestGraph::new();
    b.host_frame_input("frame", false);
    b.add_node("eidos:mask.adaptive_mean_threshold", "threshold");
    b.add_node(ids::QUADS, "quads");
    b.add_node(ids::DECODE, "decode");
    b.from_host("frame", "threshold", "frame");
    b.from_host("frame", "decode", "frame");
    b.connect("threshold", "mask", "quads", "mask");
    b.connect("quads", "quads", "decode", "quads");
    b.to_host("decode", "detections", "out");
    b.set_const("threshold", "invert", Lit::Bool(true));
    let mut host = compile(&registry, b.build());
    common::feed_frame(host.host(), "frame", &frame);
    let report = host.step().expect("tick");
    assert_eq!(report.faults, 0, "step faulted: {report:?}");
    let detections = host
        .host()
        .take::<eidos_daedalus::types::Detections>("out")
        .expect("take detections")
        .expect("detections");
    let ids: Vec<u32> = detections
        .detections
        .items
        .iter()
        .map(|detection| detection.id)
        .collect();
    assert_eq!(ids.len(), 3, "{ids:?}");
}

struct ShadowStep {
    descriptor: &'static OpDescriptor,
    dummy: Arc<()>,
}

impl OwnedStep for ShadowStep {
    fn run(&mut self, slots: &mut Slots, cx: &mut StepCx) -> StepEnd {
        let total_in = self.descriptor.inputs.len() + self.descriptor.params.len();
        let all_cells = slots.as_mut_slice();
        let (in_cells, out_cells) = all_cells.split_at_mut(total_in);
        for (port, cell) in self.descriptor.inputs.iter().zip(in_cells.iter()) {
            if cell.state != SlotState::Full as u32 && !port.optional {
                cx.fault(None, "missing required input");
                return StepEnd::Fault;
            }
        }
        for out_cell in out_cells.iter_mut().take(self.descriptor.outputs.len()) {
            put_typed(out_cell, UNSTAMPED.0, UNSTAMPED.1, Arc::clone(&self.dummy));
        }
        StepEnd::Done
    }
}

/// Registers `shadow:<name>`: `descriptor`'s node declaration with a handler
/// that reads every input as the real node does and pushes pooled dummy
/// outputs without running the op.
fn register_shadow(registry: &mut Registry, descriptor: &'static OpDescriptor) -> String {
    let id = format!("shadow:{}", descriptor.name);
    let real = registry
        .entry(&format!("eidos:{}", descriptor.name))
        .expect("real catalog node")
        .clone();
    let inputs = real
        .decl
        .inputs
        .iter()
        .map(|port| {
            let mut owned = OwnedPort::new(port.name, real.port_type(port));
            owned.optional = port.optional;
            owned
        })
        .collect();
    let outputs_decl = real
        .decl
        .outputs
        .iter()
        .map(|port| OwnedPort::new(port.name, real.port_type(port)))
        .collect();
    let body = OwnedBody::code(
        "cpu",
        &id,
        Arc::new(CpuStepBody::new(move |_setup| {
            Ok(Step::boxed(ShadowStep {
                descriptor,
                dummy: Arc::new(()),
            }))
        })),
    );
    registry
        .register_owned(OwnedDecl::new(
            id.clone(),
            format!("shadow::{}", descriptor.name),
            inputs,
            outputs_decl,
            body,
        ))
        .expect("shadow decl");
    id
}

/// Allocations per frame over eight frames, after four warm-up frames.
fn allocations_per_frame(
    host: &mut LoadedHost,
    descriptor: &OpDescriptor,
    inputs: &[Value],
) -> Vec<u64> {
    for _ in 0..4 {
        tick(host, descriptor, inputs);
    }
    (0..8)
        .map(|_| {
            allocations_during(|| {
                tick(host, descriptor, inputs);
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
    let _exclusive = exclusive();
    let mut registry = common::registry();
    let mut cases = Vec::new();
    for descriptor in generated() {
        let case = direct_case(descriptor);
        let id = format!("eidos:{}", descriptor.name);
        let shadow = register_shadow(&mut registry, descriptor);
        cases.push((descriptor, id, shadow, case.inputs));
    }
    let mut differing = Vec::new();
    for (descriptor, id, shadow, inputs) in cases {
        let mut real = compile(&registry, node_graph(descriptor, &id, &[]));
        let mut baseline = compile(&registry, node_graph(descriptor, &shadow, &[]));
        let real = allocations_per_frame(&mut real, descriptor, &inputs);
        let baseline = allocations_per_frame(&mut baseline, descriptor, &inputs);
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
    let _exclusive = exclusive();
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

/// A catalog op's failure reaches the host with its Eidos error's stable
/// code and reason, at the op's node (not a generic "op failed").
#[test]
fn a_catalog_op_failure_carries_its_code_and_reason() {
    let _exclusive = exclusive();
    let registry = common::registry();
    let mut b = TestGraph::new();
    b.host_frame_input("magnitude", false);
    b.host_frame_input("orientation", false);
    b.add_node("eidos:filter.non_max_suppression", "nms");
    b.from_host("magnitude", "nms", "magnitude");
    b.from_host("orientation", "nms", "orientation");
    b.to_host("nms", "frame", "frame");
    let mut host = common::compile(&registry, b.build());
    let frame = |width, height| {
        eidos_frame::allocate(eidos_core::FourCc::GREY, width, height).expect("frame")
    };
    common::feed_frame(host.host(), "magnitude", &frame(32, 20));
    common::feed_frame(host.host(), "orientation", &frame(16, 10));
    let report = host.step().expect("tick");
    assert_eq!(report.faults, 1, "{report:?}");
    let faults: Vec<(u32, Option<&str>, String)> = host
        .fault_reports()
        .map(|fault| (fault.code, fault.at, fault.reason().to_owned()))
        .collect();
    assert_eq!(
        faults,
        [(
            eidos_daedalus::faults::INCOMPATIBLE_FRAMES,
            Some("nms"),
            "magnitude and orientation sizes differ".to_owned()
        )]
    );
}
