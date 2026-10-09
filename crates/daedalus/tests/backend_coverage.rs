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
//! pixels) or `by-design` (a scalar or unreported node listed in [`SCALAR_BY_DESIGN`]). Holes are
//! printed as warnings. They fail the test only with
//! `EIDOS_BACKEND_COVERAGE_STRICT=1`, which also fails on stale
//! [`SCALAR_BY_DESIGN`] entries.
//!
//! [`backend_tally`]: eidos_frame::backend_tally

#![allow(clippy::print_stdout, clippy::print_stderr)] // the report is the output

mod common;

use std::any::Any;

use common::samples::{self, Sample};
use eidos_core::CvBackendKind;
use eidos_core::catalog::{
    CatalogOp, IoKind, OpDescriptor, OpInputs, OpOutputs, ParamKind, ParamValue,
};
use eidos_daedalus::catalog::{MAX_PORTS, descriptors};
use eidos_frame::backend_tally::tally_summary;

/// Nodes that run scalar, or report no output pixels, by design, with why:
/// pure copies, rasterized primitives, contour and geometry math, decoders,
/// and passes whose policy is recorded in `docs/backend-coverage-policy.csv`.
/// A node here is reported as `by-design` rather than as a hole. The entry
/// covers the node in every format, so a format that does have a missing
/// kernel is listed in the coverage notes instead.
const SCALAR_BY_DESIGN: &[(&str, &str)] = &[
    (
        "aruco.decode",
        "composes pixel stages and decodes quads and bit grids; no output pixels",
    ),
    (
        "aruco.decode_bit_grids",
        "decodes bit grids into IDs; no output pixels",
    ),
    ("aruco.pose", "pose solve over detections; no pixel kernel"),
    (
        "aruco.quads",
        "quad fitting over a mask's contours; no pixel output",
    ),
    (
        "aruco.quads_from_runs",
        "quad fitting over run lists; no pixel output",
    ),
    (
        "aruco.refine",
        "corner refinement search over quads; no pixel output",
    ),
    (
        "aruco.sample_bit_grids",
        "samples bit grids from quads; no pixel output",
    ),
    ("aruco.validate", "validates decoded IDs; no pixel output"),
    (
        "calibration.reprojection_residuals",
        "camera model and residuals over point sets; no pixel kernel",
    ),
    (
        "contour.analyze",
        "contour geometry over point lists; no pixel output",
    ),
    (
        "contour.component_boundaries",
        "border following over a label map; no pixel output",
    ),
    (
        "contour.convex_hull",
        "hull of point lists; no pixel output",
    ),
    (
        "contour.convexity_defects",
        "hull defects over point lists; no pixel output",
    ),
    (
        "contour.enclosing_circle",
        "circle fit over point lists; no pixel output",
    ),
    (
        "contour.filter",
        "filters contour lists by their measures; no pixel output",
    ),
    (
        "contour.find",
        "border following over a mask; writes contours, not pixels",
    ),
    (
        "contour.largest",
        "ranks contour lists by their measures; no pixel output",
    ),
    (
        "contour.measure",
        "contour measures over point lists; no pixel output",
    ),
    (
        "contour.quads",
        "quad fitting over contour lists; no pixel output",
    ),
    (
        "contour.rank",
        "ranks contour lists by their measures; no pixel output",
    ),
    (
        "contour.simplify",
        "Douglas-Peucker over point lists; no pixel output",
    ),
    (
        "io.decode_pgm",
        "file decoder; byte parsing, no pixel kernel",
    ),
    (
        "io.decode_ppm",
        "file decoder; byte parsing, no pixel kernel",
    ),
    ("io.raw_frame", "raw byte-to-frame IO; no pixel kernel"),
    (
        "motion.regions",
        "run-length union-find region labeling; inherently sequential",
    ),
    (
        "motion.scene_change",
        "reduces each frame to a change score; no output pixels",
    ),
    (
        "mask.connected_components",
        "union-find run labeling with label merges across rows",
    ),
    (
        "color.histogram",
        "each pixel increments a data-dependent bin; no output pixels",
    ),
    (
        "color.joint_histogram",
        "each pixel increments a data-dependent bin; no output pixels",
    ),
    (
        "color.percentiles",
        "percentiles come from a data-dependent histogram scatter; no output pixels",
    ),
    ("color.stats", "statistics reduction; no output pixels"),
    (
        "color.bayer_to_luma",
        "one whole-row copy of the raw mosaic plane through memcpy",
    ),
    (
        "color.to_luma",
        "luma planes are copied row by row (memcpy or a strided Y gather); packed RGB is vector-weighted",
    ),
    (
        "color.alpha_premultiply",
        "rgb3 has no alpha channel, so nothing is written; rgba is vectorized",
    ),
    (
        "draw.primitives",
        "rasterizes a few lines, points or glyphs; per-pixel writes, no row spans",
    ),
    (
        "draw.contours",
        "1-px polyline rasterization; per-pixel line writes",
    ),
    (
        "draw.detections",
        "per-pixel line writes for the detection boxes",
    ),
    (
        "draw.flow_vectors",
        "per-pixel line writes for the flow arrows",
    ),
    (
        "draw.component_bounds",
        "per-pixel line writes for the component boxes",
    ),
    ("draw.pose_axes", "three 1-px arrows; per-pixel line writes"),
    (
        "draw.frame_overlay.replace",
        "same-layout row copy through memcpy",
    ),
    ("geometry.crop", "whole-row copy through memcpy"),
    ("mask.copy", "whole-row copy through memcpy"),
    (
        "mask.fill",
        "row fill through the platform memset on the portable build",
    ),
    (
        "mask.border_clear",
        "in-place scanline flood from the border; visit order follows connectivity",
    ),
    (
        "mask.seeded_flood_fill",
        "seeded scanline flood fill; visit order follows connectivity",
    ),
    (
        "mask.luma_flood_fill",
        "seeded scanline flood fill; visit order follows connectivity",
    ),
    (
        "mask.reconstruct",
        "geodesic reconstruction by queue propagation until stable",
    ),
    (
        "mask.remove_small_holes",
        "component labeling plus per-component area",
    ),
    (
        "mask.remove_small_noise",
        "component labeling plus per-component area",
    ),
    (
        "mask.distance_transform",
        "chamfer raster scans with a row-to-row dependency; L2 is a Felzenszwalb envelope scan",
    ),
    (
        "mask.watershed_prep",
        "Felzenszwalb lower-envelope scans with a data-dependent stack",
    ),
    (
        "mask.gradient_gate",
        "the radius-1 gate clears row interiors through the platform memset",
    ),
    (
        "sampling.patch",
        "rectangular patch copied row by row through memcpy; border rows read per pixel",
    ),
];

/// Parameter values that a node runs with instead of its catalog defaults,
/// `(node, [(param, value)])`. The defaults of these nodes pick a scalar
/// route that the vector kernels do not serve (a `Reflect101` border, which
/// only the `Clamp` routes vectorize), so the check runs the node where its
/// vector route applies. An enum value is its variant name; numbers and
/// bools are written as text.
const PARAM_OVERRIDES: &[(&str, &[(&str, &str)])] = &[
    ("filter.box_blur", &[("radius", "1"), ("border", "clamp")]),
    ("filter.gaussian_blur", &[("border", "clamp")]),
    ("filter.median_blur", &[("border", "clamp")]),
    ("filter.bilateral", &[("radius", "1"), ("border", "clamp")]),
    ("filter.local", &[("border", "clamp")]),
    ("filter.speckle_denoise", &[("border", "clamp")]),
    // The 1-2 pair is the clamp route with a vector kernel; 1-3 is the general one.
    (
        "filter.difference_of_gaussians",
        &[("large_radius", "2"), ("border", "clamp")],
    ),
    ("filter.convolve", &[("border", "clamp")]),
    (
        "filter.unsharp_mask",
        &[("radius", "1"), ("border", "clamp")],
    ),
    ("filter.high_boost", &[("radius", "1"), ("border", "clamp")]),
    ("filter.laplacian_of_gaussian", &[("border", "clamp")]),
    ("filter.edges", &[("border", "clamp")]),
    ("filter.gradient", &[("border", "clamp")]),
    // The 640x480 default is a 4-5x upscale of these frames, which no fast
    // path covers; 320x192 is the 2x linear enlargement.
    ("geometry.resize", &[("width", "320"), ("height", "192")]),
];

/// `descriptor`'s op at its defaults, with [`PARAM_OVERRIDES`] applied.
fn instantiate(descriptor: &OpDescriptor) -> Result<Box<dyn CatalogOp>, String> {
    let overrides = PARAM_OVERRIDES
        .iter()
        .find(|(name, _)| *name == descriptor.name)
        .map_or(&[][..], |(_, overrides)| *overrides);
    let mut values: Vec<ParamValue> = descriptor.params.iter().map(|spec| spec.default).collect();
    for (param, text) in overrides {
        let index = descriptor
            .params
            .iter()
            .position(|spec| spec.name == *param)
            .unwrap_or_else(|| panic!("{} has no parameter {param}", descriptor.name));
        let spec = &descriptor.params[index];
        let value = match spec.kind {
            ParamKind::Bool => ParamValue::Bool(text.parse().expect("a bool")),
            ParamKind::Int { .. } => ParamValue::Int(text.parse().expect("an integer")),
            ParamKind::Float { .. } => ParamValue::Float(text.parse().expect("a number")),
            ParamKind::Enum(variants) => ParamValue::Enum(
                variants
                    .iter()
                    .position(|variant| variant.name == *text)
                    .unwrap_or_else(|| panic!("{param} has no variant {text}"))
                    as u16,
            ),
        };
        values[index] = spec
            .coerce(value)
            .unwrap_or_else(|| panic!("{param}={text} does not fit {}", descriptor.name));
    }
    (descriptor.instantiate)(&values).map_err(|error| error.to_string())
}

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
    let op = match instantiate(descriptor) {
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
            let mut status = if summary.pixels == 0 {
                "unreported"
            } else if is_vector(summary.backend) {
                "vector"
            } else {
                "scalar"
            };
            if by_design && matches!(status, "scalar" | "unreported") {
                status = "by-design";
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
        assert!(
            holes.is_empty(),
            "{axis_label} backend coverage holes: {holes:#?}"
        );
        assert!(
            axis().is_none() || stale.is_empty(),
            "stale SCALAR_BY_DESIGN entries: {stale:?}"
        );
    }
}
