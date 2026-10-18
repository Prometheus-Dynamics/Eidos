use super::*;
pub(crate) fn fixture_format_for_fourcc(fourcc: FourCc) -> Option<FixtureFormat> {
    match fourcc {
        FourCc::R8 => Some(FixtureFormat::R8),
        FourCc::GREY => Some(FixtureFormat::Grey),
        FourCc::RG24 => Some(FixtureFormat::Rgb3),
        FourCc::RGB3 => Some(FixtureFormat::Rgb3FourCc),
        FourCc::BGR3 => Some(FixtureFormat::Bgr3),
        FourCc::BG24 => Some(FixtureFormat::Bg24),
        FourCc::RGBA => Some(FixtureFormat::Rgba),
        FourCc::BGRA => Some(FixtureFormat::Bgra),
        FourCc::YUYV => Some(FixtureFormat::Yuyv),
        FourCc::NV12 => Some(FixtureFormat::Nv12),
        FourCc::NV21 => Some(FixtureFormat::Nv21),
        FourCc::UYVY => Some(FixtureFormat::Uyvy),
        FourCc::RGGB => Some(FixtureFormat::BayerRggb),
        FourCc::BGGR => Some(FixtureFormat::BayerBggr),
        FourCc::GBRG => Some(FixtureFormat::BayerGbrg),
        FourCc::GRBG => Some(FixtureFormat::BayerGrbg),
        _ => None,
    }
}

pub(crate) fn format_label(fourcc: FourCc) -> &'static str {
    match fourcc {
        FourCc::R8 => "r8",
        FourCc::GREY => "grey",
        FourCc::RG24 => "rg24",
        FourCc::RGB3 => "rgb3",
        FourCc::BGR3 => "bgr3",
        FourCc::BG24 => "bg24",
        FourCc::RGBA => "rgba",
        FourCc::BGRA => "bgra",
        FourCc::YUYV => "yuyv",
        FourCc::NV12 => "nv12",
        FourCc::NV21 => "nv21",
        FourCc::UYVY => "uyvy",
        FourCc::RGGB => "rggb",
        FourCc::BGGR => "bggr",
        FourCc::GBRG => "gbrg",
        FourCc::GRBG => "grbg",
        _ => "other",
    }
}

pub(crate) fn fourcc_label(fourcc: FourCc) -> String {
    fourcc.to_string().trim_end().to_owned()
}

pub(crate) fn yes_no(value: bool) -> &'static str {
    if value { "yes" } else { "no" }
}

pub(crate) fn path_cost_label(path_kind: CvPathKind) -> &'static str {
    match path_kind {
        CvPathKind::Native => "native",
        CvPathKind::DerivedLuma => "slow-derived-luma",
        CvPathKind::Converted => "slow-converted",
        CvPathKind::MaterializedIntermediate => "slow-materialized",
        CvPathKind::Unsupported => "unsupported",
    }
}

pub(crate) fn operation_method(crate_name: &str, operation: &str) -> &'static str {
    match (crate_name, operation) {
        ("frame", "luma_access") => "shared row-wise luma access without frame materialization",
        ("mask", "threshold") => "fixed >= scalar threshold over luma source",
        ("mask", "threshold_otsu") => "Otsu between-class variance histogram threshold",
        ("mask", "threshold_triangle") => "Zack-Rogers-Latt triangle histogram threshold",
        ("mask", "threshold_adaptive_mean") => "box-window local mean adaptive threshold",
        ("mask", "threshold_adaptive_mean_radius8") => {
            "box-window local mean adaptive threshold, radius 8"
        }
        ("mask", "threshold_adaptive_gaussian") => "Gaussian-weighted local adaptive threshold",
        ("mask", "threshold_bradley_roth") => "Bradley-Roth integral-image adaptive threshold",
        ("mask", "threshold_hysteresis") => "two-level 8-connected hysteresis threshold",
        ("mask", "threshold_sauvola") => "Sauvola local statistics threshold",
        ("mask", "threshold_niblack") => "Niblack local statistics threshold",
        ("mask", "threshold_integral_sauvola") => {
            "integral-image Sauvola local statistics threshold"
        }
        ("mask", "threshold_integral_niblack") => {
            "integral-image Niblack local statistics threshold"
        }
        ("mask", "threshold_mean_sauvola_cascade") => {
            "local-mean threshold with Sauvola fallback near the decision boundary"
        }
        ("mask", "invert") => "in-place mask inversion",
        ("mask", "apply_luma_arithmetic") => "two-source luma arithmetic with optional threshold",
        ("mask", "combine") => "binary mask combine",
        ("mask", "morphology") => "3x3 rectangular binary morphology open",
        ("mask", "morphology_erode_rect_radius2") => "separable 5x5 rectangular binary erosion",
        ("mask", "morphology_dilate_rect_radius2") => "separable 5x5 rectangular binary dilation",
        ("mask", "hit_or_miss") => "centered 3x3 ternary hit-or-miss transform",
        ("mask", "reconstruct_morphology") => "iterative geodesic morphological reconstruction",
        ("mask", "connected_components") => "run-length connected component labeling",
        ("mask", "component_stats_run_length") => {
            "run-length connected component stats only, no label image materialization"
        }
        ("mask", "component_stats_block2x2_run_length") => {
            "2-pixel block-decision run-length connected component stats, no label image materialization"
        }
        ("mask", "component_stats_quad_like_candidates") => {
            "label-first run-length component stats with quad-like candidate rejection, no contour tracing"
        }
        ("mask", "component_stats_run_length_release_workspace") => {
            "run-length connected component stats with output handoff and workspace release"
        }
        ("mask", "downscale") => "binary block-average downscale",
        ("mask", "fill_holes") => "background flood-fill hole filling",
        ("mask", "clear_border") => "scanline flood-fill 4-connected border component removal",
        ("mask", "flood_fill_seeded") => "seeded 4-connected binary flood fill",
        ("mask", "flood_fill_luma_tolerance") => "seeded 4-connected luma tolerance flood fill",
        ("mask", "distance_transform") => "two-pass city-block L1 distance transform",
        ("mask", "distance_transform_cityblock") => "two-pass city-block L1 distance transform",
        ("mask", "distance_transform_chessboard") => {
            "two-pass chessboard Chebyshev distance transform"
        }
        ("mask", "distance_transform_l2") => {
            "Felzenszwalb-Huttenlocher squared Euclidean distance transform, exact to u8 cap"
        }
        ("mask", "distance_transform_signed_l2_bias128") => {
            "signed Felzenszwalb-Huttenlocher Euclidean distance transform, bias-128 u8 encoding"
        }
        ("mask", "remove_small_noise") => "run-length component max-area foreground cleanup",
        ("mask", "remove_small_holes") => "background inversion plus component max-area hole fill",
        ("mask", "prepare_watershed") => {
            "Felzenszwalb-Huttenlocher squared Euclidean EDT with exact seed threshold"
        }
        ("mask", "filter_majority") => "integral-image 3x3 majority filter",
        ("mask", "prune_sparse") => "integral-image 3x3 sparse-neighborhood pruning",
        ("mask", "skeletonize") => "iterative binary morphology skeletonization",
        ("mask", "skeletonize_zhang_suen") => "Zhang-Suen binary thinning skeletonization",
        ("mask", "gate_by_gradient") => "3x3 rectangular morphological-gradient mask gate",
        ("mask", "copy") => "mask copy",
        ("mask", "fill") => "mask fill",
        ("mask", "apply_sparse") => "sparse mask value application",
        ("filter", "blur_box") => "separable sliding-window box blur, clamp border",
        ("filter", "blur_gaussian") => "separable binomial Gaussian blur, clamp border",
        ("filter", "blur_median") => "3x3 windowed median blur, clamp border",
        ("filter", "blur_median_radius2") => "5x5 sliding-histogram median blur, clamp border",
        ("filter", "convolve_luma") => "3x3 i16 sharpen convolution, clamp border",
        ("filter", "edge_luma") => "3x3 Laplacian edge response",
        ("filter", "sobel_edges") => "3x3 Sobel edge magnitude",
        ("filter", "canny") => "Canny edges: 3x3 Sobel, non-maximum suppression, hysteresis",
        ("filter", "prewitt_edges") => "3x3 Prewitt edge magnitude",
        ("filter", "scharr_edges") => "3x3 Scharr edge magnitude",
        ("filter", "compute_gradient") => "3x3 Sobel magnitude and orientation",
        ("filter", "convolve_luma_f32") => "3x3 f32 sharpen convolution, clamp border",
        ("filter", "contrast_stretch") => "linear low/high contrast stretch",
        ("filter", "tile_percentile_contrast_stretch") => {
            "tile-local percentile linear contrast stretch"
        }
        ("filter", "tile_mean_stddev_normalize") => "tile-local mean/stddev luma normalization",
        ("filter", "tile_mean_stddev_fixed_point_normalize") => {
            "tile-local fixed-point scale/offset mean/stddev luma normalization"
        }
        ("filter", "integral_mean_stddev_normalize") => {
            "integral-image local mean/stddev luma normalization"
        }
        ("filter", "row_ring_mean_stddev_normalize") => {
            "row-ring local mean/stddev luma normalization"
        }
        ("filter", "tile_mean_gain_map_correction") => {
            "downscaled tile-mean fixed-point gain-map luma correction"
        }
        ("filter", "min_max_normalize") => "linear min/max normalization",
        ("filter", "apply_lut") => "in-place lookup table transform",
        ("filter", "filter_bilateral") => "radius-1 disc bilateral filter, clamp border",
        ("filter", "filter_fast_guided") => "integral-image fast guided filter, self guidance",
        ("filter", "filter_local") => "3x3 local median rank filter, clamp border",
        ("filter", "filter_local_range_radius2") => "5x5 local min/max range filter, clamp border",
        ("filter", "denoise_speckles") => "3x3 local median speckle denoise",
        ("filter", "difference_of_gaussians") => "separable binomial difference of Gaussians",
        ("filter", "laplacian_of_gaussian") => "separable binomial Gaussian plus 3x3 Laplacian",
        ("filter", "non_max_suppression") => "Sobel-gradient directional non-maximum suppression",
        ("filter", "build_pyramid") => "iterative half-scale luma image pyramid build",
        ("filter", "gamma_correction") => "in-place gamma lookup-table correction",
        ("filter", "log_intensity_correction") => {
            "in-place logarithmic lookup-table intensity correction"
        }
        ("filter", "equalize_histogram") => "CDF histogram equalization",
        ("filter", "unsharp_mask") => "separable Gaussian unsharp mask",
        ("filter", "high_boost_sharpen") => "separable Gaussian high-boost sharpening",
        ("filter", "clahe") => "tile-local CLAHE histogram equalization",
        ("filter", "clahe_64bin") => "tile-local 64-bin CLAHE histogram equalization",
        ("color", "convert_to_luma") => "BT.601 integer weighted luma conversion",
        ("color", "threshold_color") => "luma-range color mask threshold",
        ("color", "adjust_color") => "per-channel brightness/contrast adjustment",
        ("color", "bayer_to_luma") => "raw Bayer plane copy to luma",
        ("color", "bayer_demosaic_to_rgb") => "green-smoothed 3x3 Bayer demosaic",
        ("color", "bayer_demosaic_bilinear_3x3_to_rgb") => "standard 3x3 bilinear Bayer demosaic",
        ("color", "channel_swap") => "out-of-place RGB/BGR channel-order swap",
        ("color", "in_place_channel_swap") => "in-place RGB/BGR channel-order swap",
        ("color", "alpha_premultiply") => "straight-alpha RGB premultiply",
        ("color", "alpha_unpremultiply") => "straight-alpha RGB unpremultiply",
        ("color", "rgb_to_hsv") => "RGB->HSV cylindrical encoded transform",
        ("color", "hsv_to_rgb") => "HSV->RGB cylindrical fixed-point encoded transform",
        ("color", "rgb_to_ycbcr") => "BT.601 fixed-point integer RGB->YCbCr",
        ("color", "ycbcr_to_rgb") => "BT.601 fixed-point integer YCbCr->RGB",
        ("color", "rgb_to_lab") => "CIE Lab D65 encoded sRGB transform",
        ("color", "lab_to_rgb") => "CIE Lab D65 encoded sRGB inverse transform",
        ("color", "rgb_to_hls") => "OpenCV 8-bit RGB->HLS transform",
        ("color", "hls_to_rgb") => "OpenCV 8-bit HLS->RGB transform",
        ("color", "rgb_to_xyz") => "OpenCV 12-bit fixed-point linear RGB->XYZ",
        ("color", "xyz_to_rgb") => "OpenCV 12-bit fixed-point linear XYZ->RGB",
        ("color", "rgb_to_luv") => "CIE Luv D65 encoded sRGB transform",
        ("color", "luv_to_rgb") => "CIE Luv D65 encoded sRGB inverse transform",
        ("color", "yuv_to_rgb") => "BT.601 limited-range 20-bit fixed-point YUV->RGB",
        ("color", "histogram_color") => "streamed per-channel 8-bit color histogram",
        ("color", "joint_histogram") => "streamed 2D joint channel histogram",
        ("color", "measure_color_stats") => "streamed per-channel mean/stddev/min/max",
        ("color", "measure_color_percentiles") => "streamed exact 8-bit histogram percentiles",
        ("color", "apply_mask") => "mask-gated RGB zeroing",
        ("color", "merge_masks") => "row-wise OR merge of masks",
        ("motion", "difference") => "absolute luma difference with fixed threshold",
        ("motion", "absolute_difference") => "absolute luma difference heat map",
        ("motion", "threshold_difference") => "low/high threshold luma hysteresis motion mask",
        ("motion", "trail_motion") => "saturating motion trail heat-map accumulation",
        ("motion", "heat_map_fade") => "saturating heat-map decay",
        ("motion", "highlight_motion") => "packed-frame mask highlight",
        ("motion", "running_average_background") => "exponential running-average background model",
        ("motion", "running_variance_background") => {
            "running mean/variance sigma-gated background model"
        }
        ("motion", "sparse_lucas_kanade") => "sparse Lucas-Kanade planning",
        ("motion", "dense_block_matching") => "dense block-matching planning",
        ("motion", "extract_regions") => "run-length connected motion-region extraction",
        ("motion", "scene_change") => "global absolute luma scene-change sum",
        ("geometry", "resize_nearest") => "nearest-neighbor downscale resampling",
        ("geometry", "resize_area") => "2x2 area-average downscale resampling",
        ("geometry", "resize_linear") => "bilinear downscale resampling",
        ("geometry", "resize_cubic") => "OpenCV bicubic (A = -0.75) downscale resampling",
        ("geometry", "resize_lanczos3") => "Lanczos a = 3 downscale resampling",
        ("geometry", "rotate") => "180-degree frame rotation copy",
        ("geometry", "flip") => "horizontal frame flip copy",
        ("geometry", "crop") => "identity rectangular crop copy",
        ("geometry", "remap") => "identity point-map nearest remap, clamp border",
        ("geometry", "remap_linear") => "half-pixel point-map bilinear remap, clamp border",
        ("geometry", "remap_general_nearest") => {
            "general non-affine point-map nearest remap, clamp border"
        }
        ("geometry", "remap_prepared_translation_nearest") => {
            "zero-storage prepared integer-translation nearest remap, clamp border"
        }
        ("geometry", "remap_prepared_fixed_point_linear") => {
            "prepared fixed-point point-map bilinear remap, clamp border"
        }
        ("geometry", "remap_prepared_compact_fixed_point_linear") => {
            "prepared compact fixed-point point-map bilinear remap, clamp border"
        }
        ("geometry", "warp_affine_identity_copy") => {
            "identity affine nearest warp copy fast path, clamp border"
        }
        ("geometry", "warp_affine_translation_nearest") => {
            "translated affine nearest warp, clamp border"
        }
        ("geometry", "warp_affine_linear") => "half-pixel affine bilinear warp, clamp border",
        ("geometry", "warp_affine_cubic") => "general affine bicubic warp, clamp border",
        ("geometry", "warp_affine_lanczos3") => "general affine Lanczos3 warp, clamp border",
        ("geometry", "warp_perspective_linear") => "perspective bilinear warp, clamp border",
        ("geometry", "warp_perspective_cubic") => "perspective bicubic warp, clamp border",
        ("geometry", "warp_perspective_lanczos3") => "perspective Lanczos3 warp, clamp border",
        ("geometry", "remap_cubic") => "half-pixel point-map bicubic remap, clamp border",
        ("geometry", "remap_lanczos3") => "half-pixel point-map Lanczos3 remap, clamp border",
        ("contour", "connected_component_boundaries") => {
            "scanline four-connected components, boundary pixels, background-component hole hierarchy"
        }
        ("contour", "connected_component_external_boundaries") => {
            "scanline four-connected components, external boundary pixels only"
        }
        ("contour", "raster_boundary_scan") => {
            "raster boundary-pixel scan, external boundary groups only"
        }
        ("contour", "link_runs_external_boundaries") => {
            "run-length linked components, external boundary pixels only"
        }
        ("contour", "link_runs_ccomp_boundaries") => {
            "run-length linked foreground/background components with CCOMP-style hole hierarchy"
        }
        ("contour", "suzuki_abe_external_border_following") => {
            "Suzuki-Abe-style Moore-neighbor external border following"
        }
        ("contour", "suzuki_abe_ccomp_border_following") => {
            "Suzuki-Abe raster border following with CCOMP outer/hole hierarchy"
        }
        ("contour", "suzuki_abe_ccomp_border_following_release_scratch") => {
            "Suzuki-Abe CCOMP border following with explicit transient scratch release"
        }
        ("contour", "measure_contours") => "axis-aligned contour bounds and point count scan",
        ("contour", "filter_contours") => "predicate filter over contour measurements",
        ("contour", "select_largest_contour") => "single-pass largest contour selection",
        ("contour", "rank_contours") => "sort contour indices by configured metric",
        ("contour", "analyze_contours") => "spatial moments, Hu moments, and shape metrics",
        ("contour", "convex_hull") => "monotonic-chain convex hull",
        ("contour", "convexity_defects") => "convex-hull edge farthest-point defects",
        ("contour", "enclosing_circle") => "Ritter-style minimum enclosing circle approximation",
        ("contour", "simplify_contours") => "Douglas-Peucker contour simplification",
        ("contour", "extract_quads") => "Douglas-Peucker quad candidate extraction",
        ("contour", "shape_matching") => "Hu-moment contour shape distance",
        ("draw", "draw_primitives") => "Bresenham lines, filled rectangles, and circles",
        ("draw", "overlay_mask") => "alpha mask overlay over packed color frame",
        ("draw", "overlay_mask_replace") => "masked packed color replace overlay",
        ("draw", "overlay_mask_source_over") => "masked packed color source-over overlay",
        ("draw", "overlay_mask_additive") => "masked packed color additive overlay",
        ("draw", "draw_contours") => "polyline contour rasterization",
        ("draw", "draw_detections") => "detection bounding-box overlay",
        ("draw", "draw_component_labels") => "component label colorization overlay",
        ("draw", "draw_pose_axes") => "projected pose-axis line rasterization",
        ("draw", "draw_flow_vectors") => "sparse optical-flow vector rasterization",
        ("draw", "draw_heat_map") => "heat-map lookup colorization",
        ("draw", "draw_label_map") => "label-map palette colorization",
        ("draw", "overlay_frame") => "alpha blend packed color frame overlay",
        ("draw", "overlay_frame_replace") => "packed color frame replace overlay",
        ("draw", "overlay_frame_source_over") => "packed color frame source-over overlay",
        ("draw", "overlay_frame_additive") => "packed color frame additive overlay",
        ("sampling", "sample_grid") => "regular luma grid point sampling",
        ("sampling", "sample_grid_direct") => "direct borrowed-output luma grid-center sampling",
        ("sampling", "sample_homography_grid_direct") => {
            "fixed-point stepped homography luma grid-center sampling"
        }
        ("sampling", "sample_cell_grid_direct") => {
            "direct borrowed-output luma cell-grid reduction"
        }
        ("sampling", "extract_patch") => "rectangular luma patch extraction",
        ("sampling", "sample_remap") => "nearest-neighbor luma remap sampling",
        ("sampling", "sample_remap_linear") => "bilinear luma remap sampling",
        ("calibration", "solve_fixed_intrinsics") => "fixed-intrinsics calibration solve",
        ("calibration", "calibrate_camera") => {
            "camera calibration: Zhang initialisation and bundle adjustment"
        }
        ("calibration", "undistort_map") => "Brown-Conrady undistort map generation",
        ("calibration", "estimate_pose") => "planar pose estimation solve",
        ("calibration", "solve_stereo") => "Bouguet stereo rectification",
        ("temporal", "smooth_detections") => "exponential detection smoothing",
        ("temporal", "smooth_observations") => "exponential observation smoothing",
        ("temporal", "smooth_pose_observations") => "exponential pose observation smoothing",
        ("temporal", "stabilize_tracks") => "track stabilization state update",
        ("temporal", "fuse_observations") => "weighted observation fusion",
        ("temporal", "predict") => "constant-velocity temporal prediction",
        ("aruco", "sample_bit_grid") => "perspective-correct ArUco bit-grid sampling",
        ("aruco", "detect_and_decode_quads") => "quad candidate ArUco decode pipeline",
        ("aruco", "decode_quad") => "ArUco dictionary Hamming decode",
        ("aruco", "estimate_tag_pose") => "single-tag planar pose estimate",
        ("detectors", "aruco_mask_prep") => "adaptive-threshold ArUco mask preparation",
        ("detectors", "find_candidate_quads") => "contour quad candidate detector",
        ("detectors", "detect_aruco") => "ArUco marker detection pipeline",
        ("detectors", "run_pipeline") => "configured detector pipeline dispatch",
        _ => "not benchmarked",
    }
}
