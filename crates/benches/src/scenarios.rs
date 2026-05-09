use crate::{BenchFrameSize, BenchReusePolicy, BenchScenario};

pub fn frame_luma_access_scenario(
    format: &'static str,
    size: BenchFrameSize,
    stride_policy: &'static str,
    reuse_policy: BenchReusePolicy,
) -> BenchScenario {
    BenchScenario::new(
        "frame",
        "luma_access",
        format,
        size,
        stride_policy,
        reuse_policy,
    )
}

pub fn frame_packed_pixel_access_scenario(
    format: &'static str,
    size: BenchFrameSize,
    stride_policy: &'static str,
    reuse_policy: BenchReusePolicy,
) -> BenchScenario {
    BenchScenario::new(
        "frame",
        "packed_pixel_access",
        format,
        size,
        stride_policy,
        reuse_policy,
    )
}

pub fn mask_operation_scenario(
    operation: &'static str,
    format: &'static str,
    size: BenchFrameSize,
    stride_policy: &'static str,
    reuse_policy: BenchReusePolicy,
) -> BenchScenario {
    BenchScenario::new("mask", operation, format, size, stride_policy, reuse_policy)
}

pub fn filter_operation_scenario(
    operation: &'static str,
    format: &'static str,
    size: BenchFrameSize,
    stride_policy: &'static str,
    reuse_policy: BenchReusePolicy,
) -> BenchScenario {
    BenchScenario::new(
        "filter",
        operation,
        format,
        size,
        stride_policy,
        reuse_policy,
    )
}

pub fn contour_extraction_scenario(
    size: BenchFrameSize,
    stride_policy: &'static str,
    reuse_policy: BenchReusePolicy,
) -> BenchScenario {
    BenchScenario::new(
        "contour",
        "extract",
        "mask",
        size,
        stride_policy,
        reuse_policy,
    )
}

pub fn contour_operation_scenario(
    operation: &'static str,
    size: BenchFrameSize,
    stride_policy: &'static str,
    reuse_policy: BenchReusePolicy,
) -> BenchScenario {
    BenchScenario::new(
        "contour",
        operation,
        "mask",
        size,
        stride_policy,
        reuse_policy,
    )
}

pub fn draw_overlay_scenario(
    format: &'static str,
    size: BenchFrameSize,
    stride_policy: &'static str,
    reuse_policy: BenchReusePolicy,
) -> BenchScenario {
    BenchScenario::new("draw", "overlay", format, size, stride_policy, reuse_policy)
}

pub fn geometry_operation_scenario(
    operation: &'static str,
    format: &'static str,
    output_format: &'static str,
    size: BenchFrameSize,
    stride_policy: &'static str,
    reuse_policy: BenchReusePolicy,
) -> BenchScenario {
    BenchScenario::new(
        "geometry",
        operation,
        format,
        size,
        stride_policy,
        reuse_policy,
    )
    .with_output_format(output_format)
}

pub fn color_operation_scenario(
    operation: &'static str,
    format: &'static str,
    output_format: &'static str,
    size: BenchFrameSize,
    stride_policy: &'static str,
    reuse_policy: BenchReusePolicy,
) -> BenchScenario {
    BenchScenario::new(
        "color",
        operation,
        format,
        size,
        stride_policy,
        reuse_policy,
    )
    .with_output_format(output_format)
}

pub fn calibration_operation_scenario(
    operation: &'static str,
    size: BenchFrameSize,
    reuse_policy: BenchReusePolicy,
) -> BenchScenario {
    BenchScenario::new(
        "calibration",
        operation,
        "points_f32",
        size,
        "n/a",
        reuse_policy,
    )
    .with_output_format("calibration_model")
}

pub fn temporal_operation_scenario(
    operation: &'static str,
    reuse_policy: BenchReusePolicy,
) -> BenchScenario {
    BenchScenario::new(
        "temporal",
        operation,
        "observations_f32",
        BenchFrameSize {
            width: 256,
            height: 1,
        },
        "n/a",
        reuse_policy,
    )
    .with_output_format("state_f32")
}

pub fn aruco_detector_scenario(
    size: BenchFrameSize,
    stride_policy: &'static str,
    reuse_policy: BenchReusePolicy,
) -> BenchScenario {
    BenchScenario::new(
        "aruco",
        "full_detector",
        "bgr3",
        size,
        stride_policy,
        reuse_policy,
    )
}

pub fn sampling_luma_scenario(
    operation: &'static str,
    format: &'static str,
    size: BenchFrameSize,
    stride_policy: &'static str,
    reuse_policy: BenchReusePolicy,
) -> BenchScenario {
    BenchScenario::new(
        "sampling",
        operation,
        format,
        size,
        stride_policy,
        reuse_policy,
    )
}

pub fn sampling_aruco_quad_scenario(
    size: BenchFrameSize,
    stride_policy: &'static str,
    reuse_policy: BenchReusePolicy,
) -> BenchScenario {
    BenchScenario::new(
        "sampling",
        "aruco_quad_patch",
        "luma",
        size,
        stride_policy,
        reuse_policy,
    )
}

pub fn motion_frame_difference_scenario(
    format: &'static str,
    size: BenchFrameSize,
    stride_policy: &'static str,
    reuse_policy: BenchReusePolicy,
) -> BenchScenario {
    BenchScenario::new(
        "motion",
        "frame_difference",
        format,
        size,
        stride_policy,
        reuse_policy,
    )
}

pub fn motion_highlight_scenario(
    format: &'static str,
    size: BenchFrameSize,
    stride_policy: &'static str,
    reuse_policy: BenchReusePolicy,
) -> BenchScenario {
    BenchScenario::new(
        "motion",
        "highlight",
        format,
        size,
        stride_policy,
        reuse_policy,
    )
}

pub fn baseline_mask_scenarios() -> Vec<BenchScenario> {
    let size = BenchFrameSize::HD;
    let reuse = BenchReusePolicy::ReuseOperation;
    [
        ("threshold_fixed", "r8", "mask"),
        ("threshold_otsu", "r8", "mask"),
        ("threshold_triangle", "r8", "mask"),
        ("threshold_adaptive", "r8", "mask"),
        ("mask_arithmetic", "mask", "mask"),
        ("morphology", "mask", "mask"),
        ("connected_components", "mask", "labels_u32"),
        ("component_stats", "labels_u32", "components"),
        ("component_filter", "components", "mask"),
        ("flood_fill", "r8", "mask"),
        ("distance_transform", "mask", "f32"),
        ("thinning_skeleton", "mask", "mask"),
        ("watershed_prep", "mask", "markers"),
    ]
    .into_iter()
    .map(|(operation, format, output)| {
        mask_operation_scenario(operation, format, size, "padded", reuse).with_output_format(output)
    })
    .collect()
}

pub fn baseline_filter_scenarios() -> Vec<BenchScenario> {
    let size = BenchFrameSize::HD;
    let reuse = BenchReusePolicy::ReuseOperation;
    [
        "box_blur",
        "gaussian_blur",
        "bilateral",
        "convolution_f32",
        "sobel",
        "scharr",
        "roberts",
        "dog",
        "log",
        "non_maximum_suppression",
        "contrast_stretch",
        "lut",
        "high_boost",
        "denoise",
        "pyramid",
        "rank",
        "local_stats",
    ]
    .into_iter()
    .map(|operation| filter_operation_scenario(operation, "r8", size, "padded", reuse))
    .collect()
}

pub fn baseline_sampling_scenarios() -> Vec<BenchScenario> {
    let size = BenchFrameSize::HD;
    let reuse = BenchReusePolicy::ReuseOperation;
    [
        "nearest",
        "bilinear",
        "bicubic",
        "lanczos",
        "area",
        "cell_average",
        "cell_majority",
        "subpixel_patch",
        "perspective_patch",
        "dense_remap",
        "subsampled_luma",
        "high_bit_depth_luma",
    ]
    .into_iter()
    .map(|operation| sampling_luma_scenario(operation, "r8", size, "padded", reuse))
    .collect()
}

pub fn baseline_geometry_scenarios() -> Vec<BenchScenario> {
    let size = BenchFrameSize::HD;
    let reuse = BenchReusePolicy::ReuseOperation;
    [
        ("resize", "r8", "r8"),
        ("resize_roi", "bgr3", "bgr3"),
        ("affine_warp", "r8", "r8"),
        ("perspective_warp", "r8", "r8"),
        ("remap", "r8", "r8"),
        ("undistort_orchestration", "r8", "r8"),
        ("fixed_point_map", "map_f32", "map_i16"),
    ]
    .into_iter()
    .map(|(operation, format, output)| {
        let scenario =
            geometry_operation_scenario(operation, format, output, size, "padded", reuse);
        if operation.ends_with("_roi") {
            scenario.with_roi_size(BenchFrameSize::VGA)
        } else {
            scenario
        }
    })
    .collect()
}

pub fn baseline_color_scenarios() -> Vec<BenchScenario> {
    let size = BenchFrameSize::HD;
    let reuse = BenchReusePolicy::ReuseOperation;
    [
        ("bayer_to_luma", "bayer_rggb8", "r8"),
        ("bayer_demosaic", "bayer_rggb8", "rgb3"),
        ("rgb_to_lab", "rgb3", "lab_f32"),
        ("lab_to_rgb", "lab_f32", "rgb3"),
        ("grayscale", "rgb3", "r8"),
        ("premultiply_alpha", "rgba", "rgba"),
        ("threshold_hsv", "rgb3", "mask"),
        ("histogram_joint", "rgb3", "histogram"),
        ("roi_statistics", "rgb3", "stats"),
        ("white_balance", "rgb3", "rgb3"),
        ("gamma", "rgb3", "rgb3"),
    ]
    .into_iter()
    .map(|(operation, format, output)| {
        let scenario = color_operation_scenario(operation, format, output, size, "padded", reuse);
        if operation.starts_with("roi_") {
            scenario.with_roi_size(BenchFrameSize::VGA)
        } else {
            scenario
        }
    })
    .collect()
}

pub fn baseline_contour_scenarios() -> Vec<BenchScenario> {
    let size = BenchFrameSize::HD;
    let reuse = BenchReusePolicy::ReuseOperation;
    [
        "extract",
        "extract_hierarchy",
        "measure",
        "rank_top_n",
        "simplify",
        "convex_hull",
        "min_area_rect",
        "quad_candidate",
        "shape_match",
    ]
    .into_iter()
    .map(|operation| contour_operation_scenario(operation, size, "padded", reuse))
    .collect()
}

pub fn baseline_calibration_scenarios() -> Vec<BenchScenario> {
    let reuse = BenchReusePolicy::ReuseOperation;
    [
        "project_points",
        "undistort_points",
        "projection_jacobian",
        "homography_dlt",
        "homography_decompose",
        "pnp_pose",
        "pose_quality",
        "undistort_map",
        "stereo_rectify_map",
    ]
    .into_iter()
    .map(|operation| calibration_operation_scenario(operation, BenchFrameSize::VGA, reuse))
    .collect()
}

pub fn baseline_motion_temporal_scenarios() -> Vec<BenchScenario> {
    let size = BenchFrameSize::HD;
    let reuse = BenchReusePolicy::ReuseOperation;
    let mut scenarios = vec![
        motion_frame_difference_scenario("r8", size, "padded", reuse).with_output_format("mask"),
        motion_frame_difference_scenario("bgr3", size, "padded", reuse).with_output_format("mask"),
        motion_highlight_scenario("rgb3", size, "padded", reuse).with_output_format("rgb3"),
        BenchScenario::new("motion", "absolute_difference", "r8", size, "padded", reuse)
            .with_output_format("heatmap"),
        BenchScenario::new(
            "motion",
            "threshold_difference",
            "r8",
            size,
            "padded",
            reuse,
        )
        .with_output_format("mask"),
        BenchScenario::new(
            "motion",
            "background_running_average",
            "r8",
            size,
            "padded",
            reuse,
        )
        .with_output_format("mask"),
        BenchScenario::new(
            "motion",
            "background_running_variance",
            "r8",
            size,
            "padded",
            reuse,
        )
        .with_output_format("mask"),
        BenchScenario::new("motion", "motion_regions", "mask", size, "padded", reuse)
            .with_output_format("components"),
        BenchScenario::new("motion", "scene_change", "r8", size, "padded", reuse)
            .with_output_format("score"),
    ];
    scenarios.extend([
        temporal_operation_scenario("smooth_point", reuse),
        temporal_operation_scenario("smooth_keypoint", reuse),
        temporal_operation_scenario("smooth_pose", reuse),
        temporal_operation_scenario("predict_velocity", reuse),
    ]);
    scenarios
}

pub fn all_baseline_scenarios() -> Vec<BenchScenario> {
    let mut scenarios = Vec::new();
    scenarios.extend(baseline_mask_scenarios());
    scenarios.extend(baseline_filter_scenarios());
    scenarios.extend(baseline_sampling_scenarios());
    scenarios.extend(baseline_geometry_scenarios());
    scenarios.extend(baseline_color_scenarios());
    scenarios.extend(baseline_contour_scenarios());
    scenarios.extend(baseline_calibration_scenarios());
    scenarios.extend(baseline_motion_temporal_scenarios());
    scenarios
}
