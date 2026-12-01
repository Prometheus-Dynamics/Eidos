use super::*;

/// Set at build time (`EIDOS_ISOLATION_PROBE=1`) by
/// `scripts/op-icount-check.sh` only. The probe build drops the frame rows
/// from this dispatcher, and every other case's count must stay the same
/// (docs/op-metrics.md#case-isolation).
const ISOLATION_PROBE: bool = option_env!("EIDOS_ISOLATION_PROBE").is_some();

pub(crate) fn run_support_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    match (row.crate_name, row.operation) {
        ("frame", _) if !ISOLATION_PROBE => run_frame_catalog_row(row, size, iterations),
        ("mask", "threshold") => run_threshold_row(row, size, iterations),
        ("mask", _) => run_mask_catalog_row(row, size, iterations),
        ("filter", "blur_box") => run_box_blur_row(row, size, iterations),
        ("filter", _) => run_filter_catalog_row(row, size, iterations),
        ("color", "convert_to_luma") => run_color_to_luma_row(row, size, iterations),
        ("color", _) => run_color_catalog_row(row, size, iterations),
        ("motion", "difference") => run_frame_difference_row(row, size, iterations),
        ("motion", _) => run_motion_catalog_row(row, size, iterations),
        ("geometry", "resize_nearest") => {
            run_resize_row(row, size, iterations, Interpolation::Nearest)
        }
        ("geometry", "resize_area") => run_resize_row(row, size, iterations, Interpolation::Area),
        ("geometry", "resize_linear") => {
            run_resize_row(row, size, iterations, Interpolation::Linear)
        }
        ("geometry", "resize_cubic") => run_resize_row(row, size, iterations, Interpolation::Cubic),
        ("geometry", "resize_lanczos3") => {
            run_resize_row(row, size, iterations, Interpolation::Lanczos3)
        }
        ("geometry", _) => run_geometry_catalog_row(row, size, iterations),
        ("contour", "connected_component_boundaries") => {
            run_connected_component_boundaries_row(row, size, iterations)
        }
        ("contour", "connected_component_external_boundaries") => {
            run_connected_component_boundaries_row(row, size, iterations)
        }
        ("contour", "raster_boundary_scan") => {
            run_connected_component_boundaries_row(row, size, iterations)
        }
        ("contour", "link_runs_external_boundaries") => {
            run_connected_component_boundaries_row(row, size, iterations)
        }
        ("contour", "link_runs_ccomp_boundaries") => {
            run_connected_component_boundaries_row(row, size, iterations)
        }
        ("contour", "suzuki_abe_external_border_following") => {
            run_connected_component_boundaries_row(row, size, iterations)
        }
        ("contour", "suzuki_abe_ccomp_border_following") => {
            run_connected_component_boundaries_row(row, size, iterations)
        }
        ("contour", "suzuki_abe_ccomp_border_following_release_scratch") => {
            run_connected_component_boundaries_row(row, size, iterations)
        }
        ("contour", _) => run_contour_analysis_catalog_row(row, size, iterations),
        ("draw", _) => run_draw_catalog_row(row, size, iterations),
        ("aruco", _) => run_aruco_catalog_row(row, size, iterations),
        ("detectors", _) => run_detector_catalog_row(row, size, iterations),
        ("sampling", _) => run_sampling_catalog_row(row, size, iterations),
        ("calibration", _) => run_calibration_catalog_row(row, size, iterations),
        ("temporal", _) => run_temporal_catalog_row(row, size, iterations),
        _ => Err(EidosError::OperationFailed {
            context: "eidos-benches::support_matrix".to_owned(),
            reason: "support matrix row has no benchmark runner".to_owned(),
        }),
    }
}
