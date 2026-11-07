//! What a node palette shows of each Eidos node: a short title (the node
//! declaration's `label`; the sentence stays in the `summary` metadata),
//! a `category` metadata key, and for the stages of the tracked detector
//! groups a `stage_of` key listing the groups they make up, so a palette
//! can show them under their group rather than as nodes of their own. Float
//! config inputs also get an `inputs.<name>.step` beside their range.
//!
//! The table is applied at the end of [`crate::EidosPlugin`]'s install,
//! over every node the plugin registered; a test checks that every one is
//! listed here.

use daedalus::data::model::Value;
use daedalus::registry::capability::NodeDecl;
use daedalus::runtime::plugins::PluginRegistry;
use std::borrow::Cow;

/// Palette categories, by `category` value.
pub const CATEGORIES: &[&str] = &[
    "fiducials",
    "calibration",
    "color",
    "contour",
    "draw",
    "estimation",
    "features",
    "filter",
    "geometry",
    "io",
    "mapping",
    "mask",
    "motion",
    "sampling",
];

/// The tracked detector groups the `detectors.track_*` stages make up.
const TRACKED_GROUPS: &[&str] = &[
    crate::aruco::ARUCO_TRACKED_DETECTOR_GROUP_ID,
    crate::aruco::APRILTAG_TRACKED_DETECTOR_GROUP_ID,
];

/// One node's palette entry: id without the `eidos:` prefix, title,
/// category, and whether it is a stage of the tracked groups.
struct Entry {
    id: &'static str,
    title: &'static str,
    category: &'static str,
    tracked_stage: bool,
}

const fn node(id: &'static str, title: &'static str, category: &'static str) -> Entry {
    Entry {
        id,
        title,
        category,
        tracked_stage: false,
    }
}

const fn stage(id: &'static str, title: &'static str) -> Entry {
    Entry {
        id,
        title,
        category: "fiducials",
        tracked_stage: true,
    }
}

const ENTRIES: &[Entry] = &[
    // Fiducials: the detector groups, the single tracked node, the stages.
    node("detectors.aruco", "ArUco detector", "fiducials"),
    node("detectors.apriltag", "AprilTag detector", "fiducials"),
    node(
        "detectors.aruco_tracked",
        "ArUco detector (tracked)",
        "fiducials",
    ),
    node(
        "detectors.apriltag_tracked",
        "AprilTag detector (tracked)",
        "fiducials",
    ),
    node(
        "detectors.tracked_detect",
        "Tracked tag detector",
        "fiducials",
    ),
    node("aruco.mask_prep", "Mask prep", "fiducials"),
    node("aruco.mask_prep_runs", "Mask prep (runs)", "fiducials"),
    node("aruco.quads", "Candidate quads", "fiducials"),
    node(
        "aruco.quads_from_runs",
        "Candidate quads (runs)",
        "fiducials",
    ),
    node("aruco.sample_bit_grids", "Sample bit grids", "fiducials"),
    node("aruco.decode_bit_grids", "Decode bit grids", "fiducials"),
    node("aruco.decode", "Decode markers", "fiducials"),
    node("aruco.validate", "Validate markers", "fiducials"),
    node("aruco.refine", "Refine corners", "fiducials"),
    node("aruco.pose", "Tag pose", "fiducials"),
    node("aruco.multi_tag_pose", "Multi-tag pose", "fiducials"),
    stage("detectors.track_plan", "Track plan"),
    stage("detectors.track_windows", "Track windows"),
    stage("detectors.track_loss", "Track loss"),
    stage("detectors.track_probation", "Probation windows"),
    stage("detectors.track_coarse", "Coarse pass"),
    stage("detectors.track_fine_windows", "Full-resolution windows"),
    stage("detectors.track_fine_band", "Full-resolution band"),
    stage("detectors.track_update", "Track update"),
    // Calibration.
    node(
        "calibration.reprojection_residuals",
        "Reprojection residuals",
        "calibration",
    ),
    node("calibration.pnp_square", "Square pose", "calibration"),
    node("calibration.pnp", "Pose from points", "calibration"),
    node(
        "calibration.pnp_ransac",
        "Pose from points (RANSAC)",
        "calibration",
    ),
    node("calibration.pnp_refine", "Refine pose", "calibration"),
    node("calibration.camera", "Camera from target", "calibration"),
    // Estimation.
    node(
        "estimation.sim3_pose_graph",
        "Sim(3) pose graph",
        "estimation",
    ),
    // Colour.
    node("color.adjust", "Colour adjust", "color"),
    node("color.alpha_premultiply", "Alpha premultiply", "color"),
    node("color.alpha_unpremultiply", "Alpha unpremultiply", "color"),
    node("color.bayer_demosaic", "Bayer demosaic", "color"),
    node("color.bayer_to_luma", "Bayer to luma", "color"),
    node("color.channel_swap", "Channel swap", "color"),
    node("color.convert", "Colour convert", "color"),
    node("color.histogram", "Histogram", "color"),
    node("color.hls_to_rgb", "HLS to RGB", "color"),
    node("color.hsv_to_rgb", "HSV to RGB", "color"),
    node("color.joint_histogram", "Joint histogram", "color"),
    node("color.lab_to_rgb", "Lab to RGB", "color"),
    node("color.luv_to_rgb", "Luv to RGB", "color"),
    node("color.mask", "Colour mask", "color"),
    node("color.mask_apply", "Apply mask", "color"),
    node("color.merge_masks", "Merge masks", "color"),
    node("color.percentiles", "Percentiles", "color"),
    node("color.rgb_to_hls", "RGB to HLS", "color"),
    node("color.rgb_to_hsv", "RGB to HSV", "color"),
    node("color.rgb_to_lab", "RGB to Lab", "color"),
    node("color.rgb_to_luv", "RGB to Luv", "color"),
    node("color.rgb_to_xyz", "RGB to XYZ", "color"),
    node("color.rgb_to_ycbcr", "RGB to YCbCr", "color"),
    node("color.stats", "Colour statistics", "color"),
    node("color.swap_red_blue", "Swap red and blue", "color"),
    node("color.to_luma", "To luma", "color"),
    node("color.xyz_to_rgb", "XYZ to RGB", "color"),
    node("color.ycbcr_to_rgb", "YCbCr to RGB", "color"),
    node("color.yuv_to_rgb", "YUV to RGB", "color"),
    // Contours.
    node("contour.analyze", "Analyze contours", "contour"),
    node(
        "contour.component_boundaries",
        "Component boundaries",
        "contour",
    ),
    node("contour.convex_hull", "Convex hull", "contour"),
    node("contour.convexity_defects", "Convexity defects", "contour"),
    node("contour.enclosing_circle", "Enclosing circle", "contour"),
    node("contour.filter", "Filter contours", "contour"),
    node("contour.find", "Find contours", "contour"),
    node("contour.largest", "Largest contour", "contour"),
    node("contour.measure", "Measure contours", "contour"),
    node("contour.quads", "Contour quads", "contour"),
    node("contour.rank", "Rank contours", "contour"),
    node("contour.simplify", "Simplify contours", "contour"),
    // Drawing.
    node("draw.component_bounds", "Draw component bounds", "draw"),
    node("draw.contours", "Draw contours", "draw"),
    node("draw.detections", "Draw detections", "draw"),
    node("draw.flow_vectors", "Draw flow vectors", "draw"),
    node(
        "draw.frame_overlay.additive",
        "Frame overlay (additive)",
        "draw",
    ),
    node(
        "draw.frame_overlay.replace",
        "Frame overlay (replace)",
        "draw",
    ),
    node(
        "draw.frame_overlay.source_over",
        "Frame overlay (source over)",
        "draw",
    ),
    node("draw.heat_map", "Draw heat map", "draw"),
    node("draw.label_map", "Draw label map", "draw"),
    node(
        "draw.mask_overlay.additive",
        "Mask overlay (additive)",
        "draw",
    ),
    node(
        "draw.mask_overlay.replace",
        "Mask overlay (replace)",
        "draw",
    ),
    node(
        "draw.mask_overlay.source_over",
        "Mask overlay (source over)",
        "draw",
    ),
    node("draw.pose_axes", "Draw pose axes", "draw"),
    node("draw.primitives", "Draw primitives", "draw"),
    // Features.
    node("features.fast", "FAST corners", "features"),
    node(
        "features.good_features",
        "Good features to track",
        "features",
    ),
    node("features.corner_subpix", "Sub-pixel corners", "features"),
    node("features.orb", "ORB features", "features"),
    node("features.brief", "BRIEF descriptors", "features"),
    node("features.match", "Descriptor matching", "features"),
    node("features.detect_points", "Detect points", "features"),
    node("features.track", "Feature tracks", "features"),
    // Mapping.
    node("mapping.live_map", "Live mapper", "mapping"),
    node("dense.map", "Dense map", "mapping"),
    // Filters.
    node("filter.apply_lut", "Apply LUT", "filter"),
    node("gpu.invert", "Invert (CPU or GPU)", "filter"),
    node("filter.bilateral", "Bilateral filter", "filter"),
    node("filter.box_blur", "Box blur", "filter"),
    node("filter.canny", "Canny edges", "filter"),
    node("filter.clahe", "CLAHE", "filter"),
    node("filter.clahe64", "CLAHE (64 bins)", "filter"),
    node("filter.contrast_stretch", "Contrast stretch", "filter"),
    node("filter.convolve", "Convolve", "filter"),
    node("filter.convolve_f32", "Convolve (float kernel)", "filter"),
    node(
        "filter.difference_of_gaussians",
        "Difference of Gaussians",
        "filter",
    ),
    node("filter.edges", "Edges", "filter"),
    node("filter.equalize_histogram", "Equalize histogram", "filter"),
    node("filter.fast_guided", "Fast guided filter", "filter"),
    node("filter.gamma", "Gamma", "filter"),
    node("filter.gaussian_blur", "Gaussian blur", "filter"),
    node("filter.gradient", "Gradient", "filter"),
    node("filter.high_boost", "High boost", "filter"),
    node(
        "filter.integral_mean_stddev_normalize",
        "Mean/stddev normalize (integral)",
        "filter",
    ),
    node(
        "filter.laplacian_of_gaussian",
        "Laplacian of Gaussian",
        "filter",
    ),
    node("filter.local", "Local statistic", "filter"),
    node("filter.log_intensity", "Log intensity", "filter"),
    node("filter.median_blur", "Median blur", "filter"),
    node("filter.min_max_normalize", "Min-max normalize", "filter"),
    node(
        "filter.non_max_suppression",
        "Non-maximum suppression",
        "filter",
    ),
    node("filter.pyramid", "Gaussian pyramid", "filter"),
    node("filter.recursive_gaussian", "Recursive Gaussian", "filter"),
    node(
        "filter.row_ring_mean_stddev_normalize",
        "Mean/stddev normalize (row ring)",
        "filter",
    ),
    node("filter.sobel", "Sobel", "filter"),
    node("filter.speckle_denoise", "Speckle denoise", "filter"),
    node("filter.tile_gain_map", "Tile gain map", "filter"),
    node(
        "filter.tile_mean_stddev_normalize",
        "Mean/stddev normalize (tiles)",
        "filter",
    ),
    node(
        "filter.tile_mean_stddev_normalize_fixed",
        "Mean/stddev normalize (tiles, fixed point)",
        "filter",
    ),
    node(
        "filter.tile_percentile_stretch",
        "Percentile stretch (tiles)",
        "filter",
    ),
    node("filter.unsharp_mask", "Unsharp mask", "filter"),
    // Geometry.
    node("geometry.crop", "Crop", "geometry"),
    node("geometry.flip", "Flip", "geometry"),
    node("geometry.remap", "Remap", "geometry"),
    node("geometry.resize", "Resize", "geometry"),
    node("geometry.rotate", "Rotate", "geometry"),
    node("geometry.warp", "Warp", "geometry"),
    // Input.
    node("io.decode_pgm", "Decode PGM", "io"),
    node("io.decode_ppm", "Decode PPM", "io"),
    node("io.raw_frame", "Raw frame", "io"),
    // Masks.
    node(
        "mask.adaptive_gaussian_threshold",
        "Adaptive Gaussian threshold",
        "mask",
    ),
    node(
        "mask.adaptive_mean_threshold",
        "Adaptive mean threshold",
        "mask",
    ),
    node("mask.border_clear", "Clear border", "mask"),
    node(
        "mask.bradley_roth_threshold",
        "Bradley-Roth threshold",
        "mask",
    ),
    node("mask.combine", "Combine masks", "mask"),
    node("mask.connected_components", "Connected components", "mask"),
    node("mask.copy", "Copy mask", "mask"),
    node("mask.distance_transform", "Distance transform", "mask"),
    node("mask.downscale", "Downscale mask", "mask"),
    node("mask.fill", "Fill mask", "mask"),
    node("mask.gradient_gate", "Gradient gate", "mask"),
    node("mask.grayscale_arithmetic", "Grayscale arithmetic", "mask"),
    node("mask.grayscale_morphology", "Grayscale morphology", "mask"),
    node("mask.hit_or_miss", "Hit-or-miss", "mask"),
    node("mask.hole_fill", "Fill holes", "mask"),
    node("mask.hysteresis_threshold", "Hysteresis threshold", "mask"),
    node(
        "mask.integral_niblack_threshold",
        "Niblack threshold (integral)",
        "mask",
    ),
    node(
        "mask.integral_sauvola_threshold",
        "Sauvola threshold (integral)",
        "mask",
    ),
    node("mask.invert", "Invert mask", "mask"),
    node("mask.luma_flood_fill", "Luma flood fill", "mask"),
    node("mask.majority", "Majority filter", "mask"),
    node(
        "mask.mean_sauvola_cascade_threshold",
        "Mean-Sauvola cascade threshold",
        "mask",
    ),
    node("mask.morphology", "Morphology", "mask"),
    node("mask.niblack_threshold", "Niblack threshold", "mask"),
    node("mask.otsu_threshold", "Otsu threshold", "mask"),
    node("mask.reconstruct", "Reconstruct", "mask"),
    node("mask.remove_small_holes", "Remove small holes", "mask"),
    node("mask.remove_small_noise", "Remove small noise", "mask"),
    node("mask.sauvola_threshold", "Sauvola threshold", "mask"),
    node("mask.seeded_flood_fill", "Seeded flood fill", "mask"),
    node("mask.skeletonize", "Skeletonize", "mask"),
    node("mask.sparse_apply", "Sparse apply", "mask"),
    node("mask.sparse_prune", "Sparse prune", "mask"),
    node("mask.threshold", "Threshold", "mask"),
    node("mask.triangle_threshold", "Triangle threshold", "mask"),
    node("mask.watershed_prep", "Watershed seeds", "mask"),
    // Motion.
    node(
        "motion.absolute_difference",
        "Absolute difference",
        "motion",
    ),
    node("motion.block_flow", "Block-matching flow", "motion"),
    node("motion.frame_difference", "Frame difference", "motion"),
    node("motion.heat_map_fade", "Heat map fade", "motion"),
    node("motion.highlight", "Motion highlight", "motion"),
    node("motion.regions", "Motion regions", "motion"),
    node(
        "motion.running_average_background",
        "Running average background",
        "motion",
    ),
    node(
        "motion.running_variance_background",
        "Running variance background",
        "motion",
    ),
    node("motion.scene_change", "Scene change", "motion"),
    node("motion.sparse_flow", "Sparse optical flow (LK)", "motion"),
    node(
        "motion.threshold_difference",
        "Threshold difference",
        "motion",
    ),
    node("motion.trail", "Motion trail", "motion"),
    // Sampling.
    node("sampling.grid", "Sample grid", "sampling"),
    node("sampling.patch", "Sample patch", "sampling"),
    node("sampling.remap", "Sample remap", "sampling"),
];

/// The palette entry of node `id` (with its `eidos:` prefix).
fn entry(id: &str) -> Option<&'static Entry> {
    let id = id.strip_prefix("eidos:")?;
    ENTRIES.iter().find(|entry| entry.id == id)
}

/// The ids the palette lists, without the `eidos:` prefix.
pub fn listed_ids() -> impl Iterator<Item = &'static str> {
    ENTRIES.iter().map(|entry| entry.id)
}

/// The palette title of node `id`, if it is an Eidos node.
pub fn title(id: &str) -> Option<&'static str> {
    entry(id).map(|entry| entry.title)
}

/// The palette category of node `id`, if it is an Eidos node.
pub fn category(id: &str) -> Option<&'static str> {
    entry(id).map(|entry| entry.category)
}

/// A slider step for a float input spanning `min..=max`: the power of ten
/// that cuts the span into 100 to 1000 steps.
fn float_step(min: f64, max: f64) -> f64 {
    let span = max - min;
    if !(span.is_finite() && span > 0.0) {
        return 0.01;
    }
    10f64.powi((span / 1000.0).log10().ceil() as i32)
}

/// The number of a declaration's JSON value, `{"type":"Float","value":2.5}`
/// or `{"type":"Int","value":3}`.
fn number_value(json: &str) -> Option<f64> {
    let rest = &json[json.find("\"value\":")? + "\"value\":".len()..];
    let end = rest
        .find(|c: char| !(c.is_ascii_digit() || matches!(c, '-' | '+' | '.' | 'e' | 'E')))
        .unwrap_or(rest.len());
    rest[..end].trim().parse().ok()
}

/// `decl` with its palette title as label and the palette metadata.
pub(crate) fn apply_to(mut decl: NodeDecl) -> NodeDecl {
    let id = decl.id.to_string();
    let Some(entry) = entry(&id) else {
        return decl;
    };
    decl.label = Some(entry.title.to_owned());
    let mut steps = Vec::new();
    for port in &decl.inputs {
        let Some(constant) = &port.const_value_json else {
            continue;
        };
        if !constant.contains("\"Float\"") {
            continue;
        }
        let bound = |key: &str| {
            decl.metadata_json
                .get(&format!("inputs.{}.{key}", port.name))
                .and_then(|json| number_value(json))
        };
        if let (Some(min), Some(max)) = (bound("min"), bound("max")) {
            steps.push((format!("inputs.{}.step", port.name), float_step(min, max)));
        }
    }
    let mut decl = decl.metadata("category", Value::String(Cow::Borrowed(entry.category)));
    if entry.tracked_stage {
        decl = decl.metadata(
            "stage_of",
            Value::List(
                TRACKED_GROUPS
                    .iter()
                    .map(|group| Value::String(Cow::Borrowed(*group)))
                    .collect(),
            ),
        );
    }
    for (key, step) in steps {
        if !decl.metadata_json.contains_key(&key) {
            decl = decl.metadata(key, Value::Float(step));
        }
    }
    decl
}

/// Gives every Eidos node in `registry` its palette title and metadata.
pub(crate) fn apply(registry: &mut PluginRegistry) {
    let decls: Vec<NodeDecl> = registry
        .transport_capabilities
        .nodes()
        .values()
        .filter(|decl| decl.id.to_string().starts_with("eidos:"))
        .cloned()
        .collect();
    for decl in decls {
        registry.transport_capabilities.replace_node(apply_to(decl));
    }
}
