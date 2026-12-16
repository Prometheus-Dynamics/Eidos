//! Every catalog operation, built from its descriptor with default
//! parameters, runs on sample inputs and, once warm, makes no heap
//! allocation per call.
//!
//! This calls the ops through `eidos_core::catalog` directly, as any
//! integration would; `catalog_nodes.rs` runs them as Daedalus nodes.

mod common;

use std::any::Any;

use common::alloc::{CountingAllocator, allocations_during, exclusive};
use common::samples::{self, Sample};
use eidos_core::catalog::{CatalogOp, OpDescriptor, OpInputs, OpOutputs};
use eidos_daedalus::catalog::{MAX_PORTS, descriptors};

#[global_allocator]
static GLOBAL: CountingAllocator = CountingAllocator;

/// Ops that allocate inside their own call, with why; everything else must
/// allocate nothing once warm.
const ALLOCATING: &[(&str, &str)] = &[];

/// Most candidates a kind offers (frames: luma, RGB, RGBA, Bayer, YUYV).
const CANDIDATES: usize = 5;

struct Case {
    op: Box<dyn CatalogOp>,
    inputs: Vec<Sample>,
    outputs: Vec<Sample>,
}

impl Case {
    /// One call; the port arrays live on the stack, so the call allocates
    /// only what the op does.
    fn apply(&mut self) -> Result<(), String> {
        let (input_count, output_count) = (self.inputs.len(), self.outputs.len());
        let mut inputs: [Option<&dyn Any>; MAX_PORTS] = [None; MAX_PORTS];
        for (slot, value) in inputs.iter_mut().zip(&self.inputs) {
            *slot = Some(&**value as &dyn Any);
        }
        let mut placeholders = [(); MAX_PORTS];
        let mut outputs: [&mut dyn Any; MAX_PORTS] = placeholders
            .each_mut()
            .map(|placeholder| placeholder as &mut dyn Any);
        for (slot, value) in outputs.iter_mut().zip(&mut self.outputs) {
            *slot = &mut **value as &mut dyn Any;
        }
        self.op
            .apply(
                &OpInputs::new(&inputs[..input_count]),
                &mut OpOutputs::new(&mut outputs[..output_count]),
            )
            .map_err(|error| error.to_string())
    }
}

/// `descriptor`'s op on the `candidate`-th sample of each input kind (the
/// last one where a kind has fewer), applied twice so stateful ops have a
/// previous frame and pooled scratch has grown.
fn warm_case(descriptor: &OpDescriptor, candidate: usize) -> Result<Case, String> {
    let inputs = descriptor
        .inputs
        .iter()
        .map(|port| {
            let mut samples = samples::inputs(port.kind, 1);
            let index = candidate.min(samples.len() - 1);
            samples.swap_remove(index)
        })
        .collect();
    let outputs = descriptor
        .outputs
        .iter()
        .map(|port| samples::output(port.kind))
        .collect();
    let mut case = Case {
        op: descriptor
            .instantiate_default()
            .map_err(|error| error.to_string())?,
        inputs,
        outputs,
    };
    case.apply()?;
    case.apply()?;
    Ok(case)
}

#[test]
fn every_catalog_op_runs_and_allocates_nothing_once_warm() {
    let _exclusive = exclusive();
    let mut failures = Vec::new();
    let mut allocating = Vec::new();
    let mut ran = 0;
    for descriptor in descriptors() {
        let mut errors = Vec::new();
        let case = (0..CANDIDATES).find_map(|candidate| match warm_case(descriptor, candidate) {
            Ok(case) => Some(case),
            Err(error) => {
                errors.push(error);
                None
            }
        });
        let Some(mut case) = case else {
            failures.push(format!("{}: {errors:?}", descriptor.name));
            continue;
        };
        ran += 1;
        let (count, result) = allocations_during(|| {
            for _ in 0..3 {
                case.apply()?;
            }
            Ok::<(), String>(())
        });
        if let Err(error) = result {
            failures.push(format!("{}: warm call failed: {error}", descriptor.name));
        }
        let known = ALLOCATING.iter().any(|(name, _)| *name == descriptor.name);
        if (count > 0) != known {
            allocating.push(format!(
                "{} ({count} allocations in 3 calls)",
                descriptor.name
            ));
        }
    }
    assert!(failures.is_empty(), "ops that did not run: {failures:#?}");
    assert!(
        allocating.is_empty(),
        "ops whose warm calls allocate (or no longer do): {allocating:#?}"
    );
    assert_eq!(ran, descriptors().count());
}
