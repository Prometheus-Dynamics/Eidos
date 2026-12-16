//! What a node palette shows of each Eidos node: a short title, a `category`,
//! and for the stages of the tracked detector groups the `stage_of` groups
//! they make up, so a palette can show them under their group rather than as
//! nodes of their own.
//!
//! A test checks that every registered Eidos node is listed here.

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
    "ml",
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
        "detectors.apriltag_pose",
        "AprilTag 6-DOF pose & overlay",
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
    node("aruco.tag_map", "Tag map", "fiducials"),
    node("led.play", "LED animation", "io"),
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
    node("localization.imu_fuse", "IMU pose fusion", "estimation"),
    node(
        "localization.multi_pose_fuse",
        "Multi-camera pose fusion",
        "estimation",
    ),
    node(
        "localization.imu_attitude",
        "IMU up and heading",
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
    node(
        "draw.tag_overlay",
        "Draw tag overlay (quads, IDs, 3D axes)",
        "draw",
    ),
    node("export.apriltag_json", "Export AprilTag JSON", "fiducials"),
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
    node("features.detect", "Detect keypoints", "features"),
    node("features.track", "Feature tracks", "features"),
    // Mapping.
    node("mapping.live_map", "Live mapper", "mapping"),
    node("mapping.vo_pose", "Visual odometry pose", "mapping"),
    node("mapping.tag_fuse", "Tag pose fusion", "mapping"),
    node("mapping.map_update", "Map update", "mapping"),
    node("dense.map", "Dense map", "mapping"),
    node("depth.stereo", "Stereo depth", "mapping"),
    node("depth.rectify", "Stereo rectify", "mapping"),
    node("depth.stereo_match", "Stereo matching", "mapping"),
    node("depth.mono_sweep", "Mono plane sweep", "mapping"),
    node("depth.filter", "Depth filter", "mapping"),
    node("depth.to_points", "Depth to point cloud", "mapping"),
    node("stereo.split_sbs", "Split side-by-side stereo", "mapping"),
    node("export.map_json", "Export map JSON", "mapping"),
    node("export.depth_json", "Export depth JSON", "mapping"),
    node("export.mesh_json", "Export mesh JSON", "mapping"),
    // Filters.
    node("filter.apply_lut", "Apply LUT", "filter"),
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
    node("pyramid.build", "Frame pyramid", "filter"),
    node("pyramid.from_hardware", "Hardware pyramid", "filter"),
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
    // Machine learning.
    node("ml.yolo_detect", "YOLO 2D object detector", "ml"),
    node("ml.classify", "Image classifier", "ml"),
    node("ml.depth", "Monocular depth", "ml"),
    node("ml.infer", "ML Inference", "ml"),
    node(
        "export.detections_2d_json",
        "Export 2D detections JSON",
        "ml",
    ),
];

/// Look up a full node id. The hand-written records need this at compile
/// time, where string equality and `strip_prefix` are unavailable.
const fn entry(id: &str) -> Option<&'static Entry> {
    let [b'e', b'i', b'd', b'o', b's', b':', name @ ..] = id.as_bytes() else {
        return None;
    };
    let mut entries = ENTRIES;
    while let Some((candidate, rest)) = entries.split_first() {
        let key = candidate.id.as_bytes();
        if key.len() == name.len() {
            let mut i = 0;
            while i < key.len() && key[i] == name[i] {
                i += 1;
            }
            if i == key.len() {
                return Some(candidate);
            }
        }
        entries = rest;
    }
    None
}

/// Every public Eidos declaration has a palette entry.
pub(crate) const fn node_label(id: &str) -> &'static str {
    entry(id).expect("missing Eidos palette entry").title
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

/// Whether node `id` is an internal stage of the tracked detector groups.
pub fn is_tracked_stage(id: &str) -> bool {
    entry(id).is_some_and(|entry| entry.tracked_stage)
}

/// The detector groups node `id` is a stage of, or empty if it is a
/// standalone node.
pub fn stage_of(id: &str) -> &'static [&'static str] {
    if is_tracked_stage(id) {
        TRACKED_GROUPS
    } else {
        &[]
    }
}

/// A slider step for a float input spanning `min..=max`: the power of ten
/// that cuts the span into 100 to 1000 steps.
pub fn float_step(min: f64, max: f64) -> f64 {
    let span = max - min;
    if !(span.is_finite() && span > 0.0) {
        return 0.01;
    }
    10f64.powi((span / 1000.0).log10().ceil() as i32)
}
