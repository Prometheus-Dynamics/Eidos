//! The quick backend coverage check for Daedalus nodes: every catalog op runs
//! once per input candidate inside a [`backend_tally`] scope, and the
//! backend that wrote most of its output pixels is reported. In a build with
//! a vector backend (`simd`, `x86` or `neon`), a node that ran scalar or
//! noted no pixels is a hole.
//!
//! Every run prints one line per node and input, for `scripts/simd-coverage.sh`:
//!
//! ```text
//! backend-coverage <axis> <node> <input> <status> <backend> <pixels>
//! ```
//!
//! `status` is `vector`, `scalar`, `unreported` (the node noted no output
//! pixels) or `scalar-by-design` (listed in [`SCALAR_BY_DESIGN`]). Holes are
//! printed as warnings. They fail the test only with
//! `EIDOS_BACKEND_COVERAGE_STRICT=1`, which also fails on stale
//! [`SCALAR_BY_DESIGN`] entries.
//!
//! [`backend_tally`]: eidos_frame::backend_tally

mod common;

use std::any::Any;

use common::samples::{self, Sample};
use eidos_core::catalog::IoKind;
use eidos_core::CvBackendKind;
use eidos_core::catalog::{CatalogOp, OpDescriptor, OpInputs, OpOutputs};
use eidos_daedalus::catalog::{MAX_PORTS, descriptors};
use eidos_frame::backend_tally::tally_summary;

/// Nodes that run scalar in every build, with why. A node here is reported
/// as `scalar-by-design` rather than as a hole.
const SCALAR_BY_DESIGN: &[(&str, &str)] = &[];

/// Most candidates a kind offers (frames: luma, RGB, RGBA, Bayer, YUYV).
const CANDIDATES: usize = 5;

/// The vector backend this build should select, if it has one. `neon` and
/// `x86` win over `simd` on their own targets, matching the dispatchers.
fn axis() -> Option<&'static str> {
    if cfg!(all(feature = "neon", target_arch = "aarch64")) {
        Some("neon")
    } else if cfg!(all(
        feature = "x86",
        any(target_arch = "x86_64", target_arch = "x86")
    )) {
        Some("x86")
    } else if cfg!(feature = "simd") {
        Some("portable-simd")
    } else {
        None
    }
}

fn is_vector(backend: CvBackendKind) -> bool {
    !matches!(
        backend,
        CvBackendKind::Unknown | CvBackendKind::Scalar | CvBackendKind::ScalarSpecialized
    )
}

struct Case {
    op: Box<dyn CatalogOp>,
    inputs: Vec<Sample>,
    outputs: Vec<Sample>,
    /// The first input's kind, and for frames which sample format.
    label: String,
}

/// The sample frames' names, in `samples::frame_candidates` order.
const FRAME_LABELS: [&str; CANDIDATES] = ["luma_scene", "rgb3", "rgba", "bayer_rggb", "yuyv"];

fn input_label(descriptor: &OpDescriptor, candidate: usize) -> String {
    match descriptor.inputs.first() {
        None => "none".into(),
        Some(port) if port.kind == IoKind::Frame => FRAME_LABELS[candidate].into(),
        Some(port) => format!("{:?}", port.kind).to_lowercase(),
    }
}

impl Case {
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

/// `descriptor`'s op on the `candidate`-th sample of each input kind, applied
/// once so stateful ops have a previous frame. `None` when the descriptor's
/// kinds offer no `candidate`-th sample, so each distinct input is run once.
fn warm_case(descriptor: &OpDescriptor, candidate: usize) -> Option<Result<Case, String>> {
    let mut any_new = candidate == 0;
    let inputs = descriptor
        .inputs
        .iter()
        .map(|port| {
            let mut samples = samples::inputs(port.kind, 1);
            any_new |= candidate < samples.len();
            let index = candidate.min(samples.len() - 1);
            samples.swap_remove(index)
        })
        .collect();
    if !any_new {
        return None;
    }
    let outputs = descriptor
        .outputs
        .iter()
        .map(|port| samples::output(port.kind))
        .collect();
    let op = match descriptor.instantiate_default() {
        Ok(op) => op,
        Err(error) => return Some(Err(error.to_string())),
    };
    let mut case = Case {
        op,
        inputs,
        outputs,
        label: input_label(descriptor, candidate),
    };
    Some(case.apply().map(|()| case))
}

#[test]
fn every_catalog_node_reports_its_backend() {
    let axis_label = axis().unwrap_or("scalar");
    let strict = std::env::var_os("EIDOS_BACKEND_COVERAGE_STRICT").is_some_and(|v| v == "1");
    let mut holes = Vec::new();
    let mut by_design_used = Vec::new();
    for descriptor in descriptors() {
        let by_design = SCALAR_BY_DESIGN
            .iter()
            .any(|(name, _)| *name == descriptor.name);
        for candidate in 0..CANDIDATES {
            let Some(case) = warm_case(descriptor, candidate) else {
                break;
            };
            // An input this op rejects is not a coverage cell.
            let Ok(mut case) = case else {
                continue;
            };
            let input = case.label.clone();
            let (result, summary) = tally_summary(CvBackendKind::Unknown, || case.apply());
            if result.is_err() {
                continue;
            }
            let status = if summary.pixels == 0 {
                "unreported"
            } else if is_vector(summary.backend) {
                "vector"
            } else if by_design {
                "scalar-by-design"
            } else {
                "scalar"
            };
            if by_design && status == "scalar-by-design" {
                by_design_used.push(descriptor.name);
            }
            println!(
                "backend-coverage {axis_label} {} {input} {status} {:?} {}",
                descriptor.name, summary.backend, summary.pixels
            );
            if axis().is_some() && matches!(status, "scalar" | "unreported") {
                holes.push(format!("{} on {input}: {status}", descriptor.name));
            }
        }
    }
    if !holes.is_empty() {
        eprintln!(
            "warning: {} {axis_label} backend coverage holes:\n  {}",
            holes.len(),
            holes.join("\n  ")
        );
    }
    let stale: Vec<_> = SCALAR_BY_DESIGN
        .iter()
        .filter(|(name, _)| !by_design_used.contains(name))
        .map(|(name, _)| *name)
        .collect();
    if axis().is_some() && !stale.is_empty() {
        eprintln!("warning: SCALAR_BY_DESIGN entries that ran vector or not at all: {stale:?}");
    }
    if strict {
        assert!(holes.is_empty(), "{axis_label} backend coverage holes: {holes:#?}");
        assert!(
            axis().is_none() || stale.is_empty(),
            "stale SCALAR_BY_DESIGN entries: {stale:?}"
        );
    }
}
