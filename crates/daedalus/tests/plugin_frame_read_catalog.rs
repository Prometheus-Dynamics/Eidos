//! The catalog's op nodes read the frame they are given, whoever made it: a
//! lease of this build with `()` metadata, a lease of this build whose pool
//! carries a host's own metadata (`FramePool<HostMeta>`), and a frame of
//! another build with no lease here (a plugin's host, read through the
//! `styx:frame` table). Every generated node with a frame input runs in a
//! graph on each of the three over the same pixels and gives the same
//! outputs, bit for bit; none faults. Each op crate has at least one node
//! whose `()` output depends on the frame (checked before the kinds are
//! compared), and a node reading another build's frame allocates per frame
//! exactly what it does on a `()` lease.
//!
//! The op crates reached are the nine with a catalog op that reads a frame
//! (aruco, color, draw, features, filter, geometry, mask, motion, sampling);
//! detectors are reached through their hand-written nodes in
//! `plugin_frame_read_catalog_address`. Two op crates have nothing to reach:
//! eidos-frame has no catalog of its own (it is the adapter layer every op
//! reads its frame through), and eidos-io's catalog only writes frames (its
//! frame ports are outputs).
//!
//! This binary uses only public API that predates the catalog's frame read,
//! so it also runs on a tree without it (the fail-before evidence).
#![allow(clippy::print_stderr)] // the node counts are the report

mod common;
mod plugin_frame;

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use common::alloc::{CountingAllocator, allocations_during};
use common::samples;
use common::{TestGraph, compile};
use daedalus::layers::graph::GraphBody;
use daedalus::layers::value::Value;
use daedalus::prelude::LoadedHost;
use eidos_core::FrameLease;
use eidos_core::catalog::{IoKind, OpDescriptor};
use eidos_daedalus::catalog::{
    HAND_WRITTEN, MAX_PORTS, descriptor, descriptors, feed_host, payload, type_key, value,
};
use eidos_daedalus::frames::StyxFrame;
use eidos_test_fixtures::{FixtureFormat, FixturePattern};
use plugin_frame::{KINDS, kinds};

#[global_allocator]
static GLOBAL: CountingAllocator = CountingAllocator;

/// Held by every test in this binary for its whole run. A node's output
/// frame takes a recycled owner from Styx's process-wide free list and boxes
/// a new one only when the list is empty, so a test making frames on another
/// thread can drain it and put that box on the counted thread: one
/// allocation more on a tick picked by the scheduler (FRAME-REF-ALLOC-FLAKE).
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

fn one_at_a_time() -> MutexGuard<'static, ()> {
    ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The op crates with a generated catalog node that reads a frame. The
/// other crates whose catalog code reads frames: `detectors` (both its frame
/// ops have hand-written nodes; their catalog ops are read on every kind in
/// `plugin_frame_read_catalog_address.rs`), `frame` (no catalog of its own:
/// the adapters every op above runs through) and `io` (no op reads a frame).
const OP_CRATES: [&str; 9] = [
    "aruco", "color", "draw", "features", "filter", "geometry", "mask", "motion", "sampling",
];

const INPUTS: [&str; MAX_PORTS] = ["in0", "in1", "in2", "in3", "in4", "in5", "in6", "in7"];
const OUTPUTS: [&str; MAX_PORTS] = [
    "out0", "out1", "out2", "out3", "out4", "out5", "out6", "out7",
];

/// Frame candidates, in the order the catalog's node tests try them.
const CANDIDATES: usize = 5;

/// Ticks per run: scenes 0, 1, 0 on the first frame input (the second gets
/// the other scene), so a stateful op sees a change and a return.
const TICKS: usize = 3;

fn generated() -> impl Iterator<Item = &'static OpDescriptor> {
    descriptors().filter(|descriptor| !HAND_WRITTEN.contains(&descriptor.name))
}

fn reads_a_frame(descriptor: &OpDescriptor) -> bool {
    descriptor
        .inputs
        .iter()
        .any(|port| port.kind == IoKind::Frame)
}

/// Frame candidate `index` (luma scene, RGB, RGBA, Bayer, YUYV), in one of
/// two scenes.
fn candidate(index: usize, scene: usize) -> FrameLease {
    if index == 0 {
        return samples::scene(6 * scene, 1 + scene as u64);
    }
    let format = [
        FixtureFormat::Rgb3,
        FixtureFormat::Rgba,
        FixtureFormat::BayerRggb,
        FixtureFormat::Yuyv,
    ][index - 1];
    let pattern = if scene == 0 {
        FixturePattern::HorizontalGradient
    } else {
        FixturePattern::Checkerboard {
            tile: 8,
            low: 24,
            high: 216,
        }
    };
    samples::fixture(format, pattern)
}

fn node_graph(descriptor: &OpDescriptor) -> GraphBody {
    let mut b = TestGraph::new();
    for (index, port) in descriptor.inputs.iter().enumerate() {
        b.host_input(INPUTS[index], type_key(port.kind), false);
    }
    b.add_node(&format!("eidos:{}", descriptor.name), "op");
    for (index, port) in descriptor.inputs.iter().enumerate() {
        b.from_host(INPUTS[index], "op", port.name);
    }
    for (index, port) in descriptor.outputs.iter().enumerate() {
        b.to_host("op", port.name, OUTPUTS[index]);
    }
    b.build()
}

/// One op's inputs: for each tick and frame input, a frame of each kind;
/// the other inputs as samples.
struct Inputs {
    /// `frames[tick][frame input][kind]`.
    frames: Vec<Vec<[StyxFrame; 3]>>,
    others: Vec<Option<Value>>,
}

impl Inputs {
    fn new(descriptor: &OpDescriptor, frame_candidate: usize) -> Self {
        let scenes = [candidate(frame_candidate, 0), candidate(frame_candidate, 1)];
        let frame_ports = descriptor
            .inputs
            .iter()
            .filter(|port| port.kind == IoKind::Frame)
            .count();
        let frames = (0..TICKS)
            .map(|tick| {
                (0..frame_ports)
                    .map(|input| {
                        let scene = &scenes[(tick + input) % 2];
                        kinds(scene).map(|(_, frame)| frame)
                    })
                    .collect()
            })
            .collect();
        let others = descriptor
            .inputs
            .iter()
            .map(|port| {
                (port.kind != IoKind::Frame).then(|| {
                    let mut samples = samples::inputs(port.kind, 1);
                    payload(port.kind, samples.swap_remove(0))
                        .unwrap_or_else(|_| panic!("{} sample is not its kind", port.name))
                })
            })
            .collect();
        Self { frames, others }
    }
}

/// Faults of the last step, as "code at: reason".
fn faults(host: &mut LoadedHost) -> Vec<String> {
    host.fault_reports()
        .map(|fault| {
            format!(
                "{} {}: {}",
                fault.code,
                fault.at.unwrap_or("?"),
                fault.reason()
            )
        })
        .collect()
}

/// Feeds tick `tick`'s inputs of `kind` and steps once.
fn feed_and_step(
    host: &mut LoadedHost,
    descriptor: &OpDescriptor,
    inputs: &Inputs,
    tick: usize,
    kind: usize,
) -> Result<(), Vec<String>> {
    let mut frame_input = 0;
    for (index, port) in descriptor.inputs.iter().enumerate() {
        if port.kind == IoKind::Frame {
            let frame = &inputs.frames[tick][frame_input][kind];
            frame_input += 1;
            host.host()
                .feed_foreign(INPUTS[index], frame.handle())
                .expect("feed frame");
        } else {
            let value = inputs.others[index].as_ref().expect("sample input");
            feed_host(port.kind, host.host(), INPUTS[index], value).expect("feed input");
        }
    }
    let report = host.step().expect("tick");
    if report.faults != 0 {
        return Err(faults(host));
    }
    Ok(())
}

/// Takes and describes every output.
fn take_outputs(host: &mut LoadedHost, descriptor: &OpDescriptor) -> Vec<String> {
    descriptor
        .outputs
        .iter()
        .enumerate()
        .map(
            |(index, port)| match host.host().take_value(OUTPUTS[index]).expect("take output") {
                Some(output) => samples::describe(
                    value(port.kind, &output)
                        .unwrap_or_else(|| {
                            panic!("{}.{} is not its kind", descriptor.name, port.name)
                        })
                        .get(),
                ),
                None => String::from("(none)"),
            },
        )
        .collect()
}

/// What a node gave on each tick, on frames of `kind`; the faults of the
/// first faulting tick instead.
fn transcript(
    registry: &daedalus_registry::Registry,
    descriptor: &OpDescriptor,
    inputs: &Inputs,
    kind: usize,
) -> Result<Vec<Vec<String>>, Vec<String>> {
    let mut host = compile(registry, node_graph(descriptor));
    (0..TICKS)
        .map(|tick| {
            feed_and_step(&mut host, descriptor, inputs, tick, kind)?;
            Ok(take_outputs(&mut host, descriptor))
        })
        .collect()
}

/// One op's result.
struct Case {
    name: &'static str,
    group: &'static str,
    /// The `()` lease's output changes with the frame.
    frame_dependent: bool,
    /// A kind's transcript differs from the `()` lease's, or it faulted.
    differing: Vec<String>,
}

fn run_case(registry: &daedalus_registry::Registry, descriptor: &'static OpDescriptor) -> Case {
    let mut errors = Vec::new();
    for frame_candidate in 0..CANDIDATES {
        let inputs = Inputs::new(descriptor, frame_candidate);
        let unit = match transcript(registry, descriptor, &inputs, 0) {
            Ok(unit) => unit,
            Err(faults) => {
                errors.push(format!("candidate {frame_candidate}: {faults:?}"));
                continue;
            }
        };
        // The `()` lease first: the output is checked before any other kind
        // is compared to it.
        let frame_dependent = unit[0] != unit[1];
        let mut differing = Vec::new();
        for (kind, name) in KINDS.iter().enumerate().skip(1) {
            match transcript(registry, descriptor, &inputs, kind) {
                Ok(other) if other == unit => {}
                Ok(other) => differing.push(format!(
                    "{}: {name} gives {other:?}, lease<()> gives {unit:?}",
                    descriptor.name
                )),
                Err(faults) => {
                    differing.push(format!("{}: {name} faulted: {faults:?}", descriptor.name))
                }
            }
        }
        return Case {
            name: descriptor.name,
            group: descriptor.group(),
            frame_dependent,
            differing,
        };
    }
    panic!(
        "{} ran on no frame candidate with a lease<()>: {errors:?}",
        descriptor.name
    );
}

#[test]
fn every_catalog_node_reads_every_kind_of_frame() {
    let _alone = one_at_a_time();
    let registry = common::registry();
    let ops: Vec<&'static OpDescriptor> = generated().filter(|d| reads_a_frame(d)).collect();
    let cases = std::sync::Mutex::new(Vec::new());
    common::for_each_parallel(&ops, |_, &descriptor| {
        let case = run_case(&registry, descriptor);
        cases.lock().expect("cases").push(case);
    });
    let cases = cases.into_inner().expect("cases");

    // Per op crate, the nodes whose `()` output depends on the frame.
    let mut dependent: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for case in &cases {
        if case.frame_dependent {
            dependent.entry(case.group).or_default().push(case.name);
        }
    }
    let without: Vec<&str> = OP_CRATES
        .iter()
        .copied()
        .filter(|group| !dependent.contains_key(group))
        .collect();
    let frame_dependent = cases.iter().filter(|case| case.frame_dependent).count();
    eprintln!(
        "{} catalog nodes with a frame input; {frame_dependent} with a frame-dependent lease<()> output; per crate: {:?}",
        cases.len(),
        dependent
            .iter()
            .map(|(group, names)| (*group, names.len()))
            .collect::<Vec<_>>()
    );
    let differing: Vec<&String> = cases.iter().flat_map(|case| &case.differing).collect();
    // The `()` lease first: every crate has a node whose output follows
    // the frame; then the other kinds give what it gives.
    assert!(
        without.is_empty() && differing.is_empty(),
        "op crates with no node whose lease<()> output depends on the frame: {without:?}; \
         {} of {} nodes differ or fault on a frame that is not a lease<()>: {differing:#?}",
        cases
            .iter()
            .filter(|case| !case.differing.is_empty())
            .count(),
        cases.len()
    );
}

/// Allocations per frame over eight frames of `kind`, after four warm-up
/// frames.
fn allocations_per_frame(
    registry: &daedalus_registry::Registry,
    descriptor: &OpDescriptor,
    inputs: &Inputs,
    kind: usize,
) -> Vec<u64> {
    let mut host = compile(registry, node_graph(descriptor));
    let mut run = |tick: usize| {
        feed_and_step(&mut host, descriptor, inputs, tick % TICKS, kind)
            .unwrap_or_else(|faults| panic!("{}: {}: {faults:?}", descriptor.name, KINDS[kind]));
        take_outputs(&mut host, descriptor);
    };
    for tick in 0..4 {
        run(tick);
    }
    (4..12)
        .map(|tick| allocations_during(|| run(tick)).0)
        .collect()
}

/// A node reading a frame of another build or another metadata type copies
/// nothing into a new allocation: no frame of those kinds allocates more
/// than the cheapest frame of a `()` lease does (the per-tick allocations
/// outside the node are the same for every kind).
#[test]
fn reading_another_kind_of_frame_allocates_nothing_more() {
    let _alone = one_at_a_time();
    let registry = common::registry();
    for name in [
        "filter.gaussian_blur",
        "color.to_luma",
        "geometry.resize",
        "mask.threshold",
        "motion.frame_difference",
    ] {
        let descriptor = descriptor(name).unwrap_or_else(|| panic!("no {name}"));
        let inputs = Inputs::new(descriptor, 0);
        let unit = allocations_per_frame(&registry, descriptor, &inputs, 0);
        let floor = *unit.iter().min().expect("frames");
        for kind in 1..KINDS.len() {
            let other = allocations_per_frame(&registry, descriptor, &inputs, kind);
            assert!(
                other.iter().all(|&count| count <= floor),
                "{name}: allocations per frame on {}: {other:?}, lease<()>: {unit:?}",
                KINDS[kind]
            );
        }
    }
}
