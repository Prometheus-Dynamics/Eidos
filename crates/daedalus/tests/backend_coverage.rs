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
//! pixels), `by-design` (a scalar or unreported node listed in
//! [`SCALAR_BY_DESIGN`]) or `by-policy` (a scalar or unreported node whose
//! operation `docs/backend-coverage-policy.csv` marks inapplicable on this
//! axis for this input). A `by-policy` cell is followed by a line
//! `backend-policy <axis> <node> <input> <reason>` with the policy's reason.
//! Holes are printed as warnings. They fail the test only with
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
        "features.corner_subpix",
        "iterative refinement of given points; no pixel output",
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

/// The ledger operations a node runs, where they differ from its name: the
/// node `<crate>.<name>` runs the operation `<name>` of its crate unless it is
/// listed here. A node that runs several operations is `by-policy` only when
/// the policy marks every one of them inapplicable.
const NODE_OPS: &[(&str, &[&str])] = &[
    ("color.adjust", &["adjust_color"]),
    (
        "color.convert",
        &[
            "rgb_to_hsv",
            "hsv_to_rgb",
            "rgb_to_lab",
            "lab_to_rgb",
            "rgb_to_ycbcr",
            "ycbcr_to_rgb",
            "rgb_to_hls",
            "hls_to_rgb",
            "rgb_to_xyz",
            "xyz_to_rgb",
            "rgb_to_luv",
            "luv_to_rgb",
        ],
    ),
    ("color.histogram", &["histogram_color"]),
    ("color.mask", &["threshold_color"]),
    ("color.mask_apply", &["apply_mask"]),
    ("color.percentiles", &["measure_color_percentiles"]),
    ("color.stats", &["measure_color_stats"]),
    ("color.to_luma", &["convert_to_luma"]),
    ("color.bayer_demosaic", &["bayer_demosaic_to_rgb"]),
    ("color.swap_red_blue", &["in_place_channel_swap"]),
    ("draw.component_bounds", &["draw_component_labels"]),
    ("draw.frame_overlay.replace", &["overlay_frame_replace"]),
    (
        "draw.frame_overlay.source_over",
        &["overlay_frame_source_over"],
    ),
    ("draw.frame_overlay.additive", &["overlay_frame_additive"]),
    ("draw.mask_overlay.replace", &["overlay_mask_replace"]),
    (
        "draw.mask_overlay.source_over",
        &["overlay_mask_source_over"],
    ),
    ("draw.mask_overlay.additive", &["overlay_mask_additive"]),
    ("filter.gaussian_blur", &["blur_gaussian"]),
    ("filter.box_blur", &["blur_box"]),
    ("filter.median_blur", &["blur_median"]),
    ("filter.bilateral", &["filter_bilateral"]),
    ("filter.fast_guided", &["filter_fast_guided"]),
    ("filter.local", &["filter_local"]),
    ("filter.speckle_denoise", &["denoise_speckles"]),
    ("filter.convolve", &["convolve_luma"]),
    ("filter.convolve_f32", &["convolve_luma_f32"]),
    ("filter.gamma", &["gamma_correction"]),
    ("filter.log_intensity", &["log_intensity_correction"]),
    (
        "filter.tile_percentile_stretch",
        &["tile_percentile_contrast_stretch"],
    ),
    (
        "filter.tile_mean_stddev_normalize_fixed",
        &["tile_mean_stddev_fixed_point_normalize"],
    ),
    ("filter.tile_gain_map", &["tile_mean_gain_map_correction"]),
    ("filter.clahe64", &["clahe_64bin"]),
    ("filter.high_boost", &["high_boost_sharpen"]),
    ("filter.sobel", &["sobel_edges"]),
    (
        "filter.edges",
        &["edge_luma", "prewitt_edges", "scharr_edges", "sobel_edges"],
    ),
    ("filter.gradient", &["compute_gradient"]),
    ("filter.pyramid", &["build_pyramid"]),
    (
        "geometry.resize",
        &[
            "resize_nearest",
            "resize_area",
            "resize_linear",
            "resize_cubic",
            "resize_lanczos3",
        ],
    ),
    (
        "geometry.warp",
        &[
            "warp_affine_identity_copy",
            "warp_affine_linear",
            "warp_affine_translation_nearest",
            "warp_affine_cubic",
            "warp_affine_lanczos3",
            "warp_perspective_linear",
            "warp_perspective_cubic",
            "warp_perspective_lanczos3",
        ],
    ),
    ("sampling.grid", &["sample_grid"]),
    ("sampling.patch", &["extract_patch"]),
    ("sampling.remap", &["sample_remap"]),
    ("motion.frame_difference", &["difference"]),
    ("motion.highlight", &["highlight_motion"]),
    ("motion.regions", &["extract_regions"]),
    ("motion.trail", &["trail_motion"]),
    ("mask.threshold", &["threshold"]),
    ("mask.adaptive_mean_threshold", &["threshold_adaptive_mean"]),
    (
        "mask.adaptive_gaussian_threshold",
        &["threshold_adaptive_gaussian"],
    ),
    ("mask.bradley_roth_threshold", &["threshold_bradley_roth"]),
    ("mask.sauvola_threshold", &["threshold_sauvola"]),
    ("mask.niblack_threshold", &["threshold_niblack"]),
    (
        "mask.integral_sauvola_threshold",
        &["threshold_integral_sauvola"],
    ),
    (
        "mask.integral_niblack_threshold",
        &["threshold_integral_niblack"],
    ),
    (
        "mask.mean_sauvola_cascade_threshold",
        &["threshold_mean_sauvola_cascade"],
    ),
    ("mask.hysteresis_threshold", &["threshold_hysteresis"]),
    ("mask.otsu_threshold", &["threshold_otsu"]),
    ("mask.triangle_threshold", &["threshold_triangle"]),
    ("mask.grayscale_arithmetic", &["apply_luma_arithmetic"]),
    ("mask.grayscale_morphology", &["morphology"]),
    ("mask.reconstruct", &["reconstruct_morphology"]),
    ("mask.border_clear", &["clear_border"]),
    ("mask.hole_fill", &["fill_holes"]),
    ("mask.majority", &["filter_majority"]),
    ("mask.sparse_prune", &["prune_sparse"]),
    ("mask.sparse_apply", &["apply_sparse"]),
    ("mask.watershed_prep", &["prepare_watershed"]),
    ("mask.seeded_flood_fill", &["flood_fill_seeded"]),
    ("mask.luma_flood_fill", &["flood_fill_luma_tolerance"]),
    ("mask.gradient_gate", &["gate_by_gradient"]),
];

/// Scalar nodes that are by design for one input format only, as
/// `(node, input label, why)`. The input label is the frame's name in
/// `FRAME_LABELS`. A node-wide entry is in [`SCALAR_BY_DESIGN`]; this list
/// covers an op whose work vanishes for one input and so has no vector route
/// to take, while every other input of the node runs a kernel.
const SCALAR_BY_DESIGN_INPUTS: &[(&str, &str, &str)] = &[(
    "color.alpha_unpremultiply",
    "rgb3",
    "RGB has no alpha channel: unpremultiply is a no-op, so the node reports no pixels",
)];

/// One row of `docs/backend-coverage-policy.csv`: an inapplicable operation
/// on an axis, scoped by input format, output format and path. An empty
/// scope matches any value; the policy file is the same one the op-level
/// ledger reads (`scripts/backend-coverage.py`), so nothing is copied here.
struct PolicyRow {
    crate_name: String,
    operation: String,
    input: String,
    output: String,
    path: String,
    axis: String,
    reason: String,
}

/// The policy rows, read from the repository at test time.
fn load_policy() -> Vec<PolicyRow> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/backend-coverage-policy.csv"
    );
    let text =
        std::fs::read_to_string(path).unwrap_or_else(|error| panic!("cannot read {path}: {error}"));
    text.lines()
        .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
        .skip(1) // the header
        .map(|line| {
            // The reason is the last column and may contain commas.
            let cols: Vec<&str> = line.splitn(7, ',').collect();
            assert_eq!(cols.len(), 7, "policy row needs seven columns: {line}");
            PolicyRow {
                crate_name: cols[0].into(),
                operation: cols[1].into(),
                input: cols[2].into(),
                output: cols[3].into(),
                path: cols[4].into(),
                axis: cols[5].into(),
                reason: cols[6].into(),
            }
        })
        .collect()
}

/// The ledger format codes a coverage input stands for. A luma frame is an R8
/// or GREY frame; the other fixtures name the one format they are.
fn input_codes(label: &str) -> &'static [&'static str] {
    match label {
        "luma_scene" => &["R8", "GREY"],
        "rgb3" => &["RGB3"],
        "rgba" => &["RGBA"],
        "bayer_rggb" => &["RGGB"],
        "yuyv" => &["YUYV"],
        _ => &[],
    }
}

/// The path an input takes, as the ledger names it. Luma planes run native,
/// packed colour and YUYV are derived to luma, and Bayer is converted. The
/// output format is taken to be the input format: these nodes write their
/// output in the layout they read.
fn input_path(codes: &[&str]) -> &'static str {
    if codes.is_empty() {
        ""
    } else if codes
        .iter()
        .any(|code| matches!(*code, "R8" | "GREY" | "NV12"))
    {
        "native"
    } else if codes.contains(&"RGGB") {
        "converted"
    } else {
        "derived-luma"
    }
}

/// Whether `text` matches `pattern`, which is `*`, an exact name, or a name
/// with a `*` at one end (`*A`, `*24`, `blur_*`).
fn glob(pattern: &str, text: &str) -> bool {
    if pattern == "*" || pattern == text {
        true
    } else if let Some(suffix) = pattern.strip_prefix('*') {
        text.ends_with(suffix)
    } else if let Some(prefix) = pattern.strip_suffix('*') {
        text.starts_with(prefix)
    } else {
        false
    }
}

/// The policy row that marks `operation` of `crate_name` inapplicable on
/// `axis` for an input with `codes` on `path`, if any.
fn policy_row<'a>(
    policy: &'a [PolicyRow],
    crate_name: &str,
    operation: &str,
    axis: &str,
    codes: &[&str],
    path: &str,
) -> Option<&'a PolicyRow> {
    policy.iter().find(|row| {
        row.crate_name == crate_name
            && glob(&row.operation, operation)
            && (row.axis == "*" || row.axis == axis)
            && (row.input.is_empty() || codes.iter().any(|code| glob(&row.input, code)))
            && (row.output.is_empty() || codes.iter().any(|code| glob(&row.output, code)))
            && (row.path.is_empty() || glob(&row.path, path))
    })
}

/// The policy reason for a scalar or unreported `node` on `axis` with the
/// input `label`, when the policy marks every operation the node runs
/// inapplicable there. `None` when any of them is not marked.
fn policy_reason(policy: &[PolicyRow], node: &str, label: &str, axis: &str) -> Option<String> {
    let (crate_name, name) = node.split_once('.')?;
    let explicit = NODE_OPS.iter().find(|(entry, _)| *entry == node);
    let default = [name];
    let operations: &[&str] = explicit.map_or(&default[..], |(_, ops)| *ops);
    let codes = input_codes(label);
    let path = input_path(codes);
    let mut reasons: Vec<&str> = Vec::new();
    for operation in operations {
        let row = policy_row(policy, crate_name, operation, axis, codes, path)?;
        if !reasons.contains(&row.reason.as_str()) {
            reasons.push(&row.reason);
        }
    }
    (!reasons.is_empty()).then(|| reasons.join("; "))
}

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
    let policy = load_policy();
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
            let mut policy_why = None;
            if by_design && matches!(status, "scalar" | "unreported") {
                status = "by-design";
                by_design_used.push(descriptor.name);
            } else if SCALAR_BY_DESIGN_INPUTS
                .iter()
                .any(|(name, label, _)| *name == descriptor.name && *label == input)
                && matches!(status, "scalar" | "unreported")
            {
                status = "by-design";
            } else if axis().is_some() && matches!(status, "scalar" | "unreported") {
                policy_why = policy_reason(&policy, descriptor.name, &input, axis_label);
                if policy_why.is_some() {
                    status = "by-policy";
                }
            }
            println!(
                "backend-coverage {axis_label} {} {input} {status} {:?} {}",
                descriptor.name, summary.backend, summary.pixels
            );
            if let Some(why) = policy_why {
                println!(
                    "backend-policy {axis_label} {} {input} {why}",
                    descriptor.name
                );
            }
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
