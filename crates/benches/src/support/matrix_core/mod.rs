use super::*;
pub fn support_matrix_rows() -> Vec<SupportMatrixRow> {
    let mut rows = Vec::new();
    append_paths(
        &mut rows,
        "mask",
        "threshold",
        ThresholdLuma::supported_paths(),
    );
    append_paths(&mut rows, "filter", "blur_box", BoxBlur::supported_paths());
    append_paths(
        &mut rows,
        "color",
        "convert_to_luma",
        ColorToLuma::supported_paths(),
    );
    append_paths(
        &mut rows,
        "motion",
        "difference",
        FrameDifference::supported_paths(),
    );
    append_paths(
        &mut rows,
        "geometry",
        "resize_nearest",
        NearestResizer::supported_paths(),
    );
    append_paths(
        &mut rows,
        "geometry",
        "resize_area",
        NearestResizer::supported_paths(),
    );
    append_paths(
        &mut rows,
        "geometry",
        "resize_linear",
        NearestResizer::supported_paths(),
    );
    append_paths(
        &mut rows,
        "geometry",
        "resize_cubic",
        NearestResizer::supported_paths(),
    );
    append_paths(
        &mut rows,
        "geometry",
        "resize_lanczos3",
        NearestResizer::supported_paths(),
    );
    append_paths(
        &mut rows,
        "contour",
        "connected_component_boundaries",
        ContourFinder::supported_paths(),
    );
    append_paths(
        &mut rows,
        "contour",
        "connected_component_external_boundaries",
        ContourFinder::supported_paths(),
    );
    append_paths(
        &mut rows,
        "contour",
        "raster_boundary_scan",
        ContourFinder::supported_paths(),
    );
    append_paths(
        &mut rows,
        "contour",
        "link_runs_external_boundaries",
        ContourFinder::supported_paths(),
    );
    append_paths(
        &mut rows,
        "contour",
        "link_runs_ccomp_boundaries",
        ContourFinder::supported_paths(),
    );
    append_paths(
        &mut rows,
        "contour",
        "suzuki_abe_external_border_following",
        ContourFinder::supported_paths(),
    );
    append_paths(
        &mut rows,
        "contour",
        "suzuki_abe_ccomp_border_following",
        ContourFinder::supported_paths(),
    );
    append_paths(
        &mut rows,
        "contour",
        "suzuki_abe_ccomp_border_following_release_scratch",
        ContourFinder::supported_paths(),
    );
    append_frame_catalog_paths(&mut rows);
    append_mask_catalog_paths(&mut rows);
    append_filter_catalog_paths(&mut rows);
    append_color_catalog_paths(&mut rows);
    append_geometry_catalog_paths(&mut rows);
    append_motion_catalog_paths(&mut rows);
    append_draw_catalog_paths(&mut rows);
    append_aruco_catalog_paths(&mut rows);
    append_detector_catalog_paths(&mut rows);
    append_contour_analysis_catalog_paths(&mut rows);
    append_sampling_catalog_paths(&mut rows);
    append_calibration_catalog_paths(&mut rows);
    append_temporal_catalog_paths(&mut rows);
    rows
}
