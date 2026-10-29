//! Every hand-written node's config ports have defaults on its registered
//! declaration. A graph built with no constants runs on those defaults, so a
//! config port without one (a `config = X` the node does not declare, or a
//! field added without a default) breaks every stored pipeline; this checks
//! each config field of each node against its declaration.
//!
//! The field names are the `pub` fields of the node's config structs, listed
//! per node (in the order of its `config = ...` inputs).

mod common;

use daedalus::data::model::Value;
use daedalus::registry::ids::NodeId;
use daedalus::runtime::handles::PortHandle;

/// Node id and the config fields its `config = ...` inputs declare.
const CONFIG_PORTS: &[(&str, &[&str])] = &[
    (
        "eidos:calibration.pnp_square",
        &["side", "refine_iterations"],
    ),
    ("eidos:calibration.pnp", &["algorithm", "refine_iterations"]),
    (
        "eidos:calibration.pnp_ransac",
        &[
            "threshold_px",
            "confidence",
            "max_iterations",
            "seed",
            "sample",
            "sample_points",
            "refine_iterations",
        ],
    ),
    ("eidos:calibration.pnp_refine", &["refine_iterations"]),
    (
        "eidos:mapping.live_map",
        &[
            "tag_size_m",
            "dictionary",
            "lk_window",
            "lk_levels",
            "target_tracks",
            "max_corners",
            "snapshot_hz",
            "calibration_frames",
            "calibration_seconds",
            "placement_step_m",
            "placement_step_rad",
            "delta_log_max_count",
            "delta_log_max_bytes",
            "online_calibration",
        ],
    ),
    (
        "eidos:dense.map",
        &[
            "key_every",
            "voxel_m",
            "min_depth_m",
            "max_depth_m",
            "planes",
            "sweep_up",
            "sweep_opposite",
            "mesh_hz",
            "depth_hz",
        ],
    ),
    (
        "eidos:estimation.sim3_pose_graph",
        &[
            "max_iterations",
            "function_tolerance",
            "gradient_tolerance",
            "parameter_tolerance",
            "initial_lambda",
        ],
    ),
    (
        "eidos:features.detect_points",
        &[
        ],
    ),
    (
        "eidos:features.track",
        &[
            "window_radius",
            "pyramid_levels",
            "max_iterations",
            "epsilon",
            "min_eigenvalue",
        ],
    ),
    (
        "eidos:aruco.mask_prep",
        &[
            "radius",
            "offset",
            "invert",
            "pyramid_level",
            "downscale_missing",
        ],
    ),
    (
        "eidos:aruco.mask_prep_runs",
        &[
            "radius",
            "offset",
            "invert",
            "pyramid_level",
            "downscale_missing",
        ],
    ),
    (
        "eidos:aruco.quads",
        &[
            "min_width",
            "min_height",
            "min_points",
            "dp_fraction_x1000",
            "dp_min_x100",
            "solid_max_side",
            "hull_fallback_min_side",
            "subpixel",
        ],
    ),
    (
        "eidos:aruco.quads_from_runs",
        &[
            "min_width",
            "min_height",
            "min_points",
            "dp_fraction_x1000",
            "dp_min_x100",
            "solid_max_side",
            "hull_fallback_min_side",
            "subpixel",
        ],
    ),
    (
        "eidos:aruco.decode",
        &[
            "dictionary",
            "sampler",
            "threshold",
            "max_correction_bits",
            "validate",
            "refine_weak",
            "require_dark_border",
        ],
    ),
    (
        "eidos:aruco.validate",
        &[
            "dictionary",
            "require_convex",
            "min_perimeter_permille",
            "min_corner_distance_permille",
            "min_distance_to_border",
            "error_correction_percent",
            "max_border_error_percent",
            "min_contrast",
        ],
    ),
    (
        "eidos:aruco.refine",
        &[
            "search_rate",
            "min_radius",
            "max_radius",
            "polish_radius",
            "min_step",
            "max_side_samples",
        ],
    ),
    (
        "eidos:aruco.pose",
        &[
            "tag_size_m",
            "refine_iterations",
            "calibration_uncertainty",
            "focal_sigma_px",
            "principal_sigma_px",
            "distortion_sigma",
        ],
    ),
    (
        "eidos:aruco.multi_tag_pose",
        &[
            "tag_refine_iterations",
            "joint_iterations",
            "huber_delta_px",
            "inlier_threshold_px",
            "min_inlier_tags",
            "calibration_uncertainty",
            "focal_sigma_px",
            "principal_sigma_px",
            "distortion_sigma",
        ],
    ),
    (
        "eidos:detectors.tracked_detect",
        &[
            "radius",
            "offset",
            "invert",
            "pyramid_level",
            "downscale_missing",
            "min_width",
            "min_height",
            "min_points",
            "dp_fraction_x1000",
            "dp_min_x100",
            "solid_max_side",
            "hull_fallback_min_side",
            "dictionary",
            "sampler",
            "threshold",
            "max_correction_bits",
            "refine_weak",
            "require_dark_border",
            "require_convex",
            "min_perimeter_permille",
            "min_corner_distance_permille",
            "min_distance_to_border",
            "error_correction_percent",
            "max_border_error_percent",
            "min_contrast",
            "search_rate",
            "min_radius",
            "max_radius",
            "polish_radius",
            "min_step",
            "max_side_samples",
            "full_search_every",
            "roi_margin",
            "roi_margin_side",
            "roi_margin_velocity",
            "max_tracks",
            "max_missed_frames",
            "margin_growth_misses",
            "prediction_horizon_frames",
            "loss_search",
            "recovery_margin_scale",
            "loss_full_search_after",
            "end_tracks_leaving_frame",
            "loss_escalation_change",
            "change_threshold",
            "change_step",
            "constant_velocity",
            "full_search",
            "window_threshold_offset",
        ],
    ),
    (
        "eidos:detectors.track_plan",
        &[
            "pyramid_level",
            "downscale_missing",
            "full_search_every",
            "roi_margin",
            "roi_margin_side",
            "roi_margin_velocity",
            "max_tracks",
            "max_missed_frames",
            "margin_growth_misses",
            "prediction_horizon_frames",
            "loss_search",
            "recovery_margin_scale",
            "loss_full_search_after",
            "end_tracks_leaving_frame",
            "loss_escalation_change",
            "change_threshold",
            "change_step",
            "constant_velocity",
            "full_search",
            "window_threshold_offset",
        ],
    ),
    (
        "eidos:detectors.track_windows",
        &[
            "radius",
            "offset",
            "invert",
            "pyramid_level",
            "downscale_missing",
            "min_width",
            "min_height",
            "min_points",
            "dp_fraction_x1000",
            "dp_min_x100",
            "solid_max_side",
            "hull_fallback_min_side",
            "subpixel",
        ],
    ),
    (
        "eidos:detectors.track_coarse",
        &[
            "radius",
            "offset",
            "invert",
            "pyramid_level",
            "downscale_missing",
            "min_width",
            "min_height",
            "min_points",
            "dp_fraction_x1000",
            "dp_min_x100",
            "solid_max_side",
            "hull_fallback_min_side",
            "dictionary",
            "sampler",
            "threshold",
            "max_correction_bits",
            "refine_weak",
            "require_dark_border",
            "require_convex",
            "min_perimeter_permille",
            "min_corner_distance_permille",
            "min_distance_to_border",
            "error_correction_percent",
            "max_border_error_percent",
            "min_contrast",
            "search_rate",
            "min_radius",
            "max_radius",
            "polish_radius",
            "min_step",
            "max_side_samples",
            "full_search_every",
            "roi_margin",
            "roi_margin_side",
            "roi_margin_velocity",
            "max_tracks",
            "max_missed_frames",
            "margin_growth_misses",
            "prediction_horizon_frames",
            "loss_search",
            "recovery_margin_scale",
            "loss_full_search_after",
            "end_tracks_leaving_frame",
            "loss_escalation_change",
            "change_threshold",
            "change_step",
            "constant_velocity",
            "full_search",
            "window_threshold_offset",
        ],
    ),
    (
        "eidos:detectors.track_fine_windows",
        &[
            "radius",
            "offset",
            "invert",
            "pyramid_level",
            "downscale_missing",
            "min_width",
            "min_height",
            "min_points",
            "dp_fraction_x1000",
            "dp_min_x100",
            "solid_max_side",
            "hull_fallback_min_side",
            "dictionary",
            "sampler",
            "threshold",
            "max_correction_bits",
            "refine_weak",
            "require_dark_border",
            "require_convex",
            "min_perimeter_permille",
            "min_corner_distance_permille",
            "min_distance_to_border",
            "error_correction_percent",
            "max_border_error_percent",
            "min_contrast",
            "search_rate",
            "min_radius",
            "max_radius",
            "polish_radius",
            "min_step",
            "max_side_samples",
            "full_search_every",
            "roi_margin",
            "roi_margin_side",
            "roi_margin_velocity",
            "max_tracks",
            "max_missed_frames",
            "margin_growth_misses",
            "prediction_horizon_frames",
            "loss_search",
            "recovery_margin_scale",
            "loss_full_search_after",
            "end_tracks_leaving_frame",
            "loss_escalation_change",
            "change_threshold",
            "change_step",
            "constant_velocity",
            "full_search",
            "window_threshold_offset",
        ],
    ),
    (
        "eidos:detectors.track_fine_band",
        &[
            "radius",
            "offset",
            "invert",
            "pyramid_level",
            "downscale_missing",
            "min_width",
            "min_height",
            "min_points",
            "dp_fraction_x1000",
            "dp_min_x100",
            "solid_max_side",
            "hull_fallback_min_side",
            "dictionary",
            "sampler",
            "threshold",
            "max_correction_bits",
            "refine_weak",
            "require_dark_border",
            "require_convex",
            "min_perimeter_permille",
            "min_corner_distance_permille",
            "min_distance_to_border",
            "error_correction_percent",
            "max_border_error_percent",
            "min_contrast",
            "search_rate",
            "min_radius",
            "max_radius",
            "polish_radius",
            "min_step",
            "max_side_samples",
            "full_search_every",
            "roi_margin",
            "roi_margin_side",
            "roi_margin_velocity",
            "max_tracks",
            "max_missed_frames",
            "margin_growth_misses",
            "prediction_horizon_frames",
            "loss_search",
            "recovery_margin_scale",
            "loss_full_search_after",
            "end_tracks_leaving_frame",
            "loss_escalation_change",
            "change_threshold",
            "change_step",
            "constant_velocity",
            "full_search",
            "window_threshold_offset",
        ],
    ),
];

#[test]
fn every_hand_written_config_port_has_a_default() {
    let registry = common::registry();
    let caps = registry
        .combined_transport_capabilities()
        .expect("capabilities");
    for (id, fields) in CONFIG_PORTS {
        let decl = caps
            .nodes()
            .get(&NodeId::new(*id))
            .unwrap_or_else(|| panic!("{id} is registered"));
        for field in fields.iter() {
            let port = decl
                .inputs
                .iter()
                .find(|port| port.name == *field)
                .unwrap_or_else(|| panic!("{id} has no input {field}"));
            assert!(
                port.const_value_json.is_some(),
                "{id}'s config input {field} has no default"
            );
        }
    }
}

/// A stored graph may still set a config port that the node no longer
/// declares (here `map_budget_us`, removed with the unread budget): Daedalus
/// skips a const input it cannot type, so the graph compiles and the value is
/// ignored.
#[test]
fn a_graph_still_setting_a_removed_config_port_loads() {
    let registry = common::registry();
    let graph = registry
        .graph_builder()
        .expect("builder")
        .try_node_id("eidos:mapping.live_map", "node")
        .expect("node")
        .const_input(
            &PortHandle::new("node", "map_budget_us"),
            Some(Value::Int(0)),
        )
        .build();
    common::compile(&registry, graph);
}

/// The composed effective default of every config port of the wired nodes, pinned:
/// what a graph built with no constants runs on. Each entry is `(node id,
/// [(port, default as JSON)])`; the port set of each node must match the table.
/// Changing a default (or a port) is a deliberate edit here.
const PINNED_DEFAULTS: &[(&str, &[(&str, &str)])] = &[
    (
        "eidos:calibration.pnp_square",
        &[
            ("refine_iterations", r#"{"type":"Int","value":20}"#),
            ("side", r#"{"type":"Float","value":0.1}"#),
        ],
    ),
    (
        "eidos:calibration.pnp",
        &[
            ("algorithm", r#"{"type":"String","value":"sqpnp"}"#),
            ("refine_iterations", r#"{"type":"Int","value":20}"#),
        ],
    ),
    (
        "eidos:calibration.pnp_ransac",
        &[
            ("confidence", r#"{"type":"Float","value":0.99}"#),
            ("max_iterations", r#"{"type":"Int","value":100}"#),
            ("refine_iterations", r#"{"type":"Int","value":20}"#),
            ("sample", r#"{"type":"String","value":"p3p"}"#),
            ("sample_points", r#"{"type":"Int","value":5}"#),
            ("seed", r#"{"type":"Int","value":0}"#),
            ("threshold_px", r#"{"type":"Float","value":8.0}"#),
        ],
    ),
    (
        "eidos:calibration.pnp_refine",
        &[("refine_iterations", r#"{"type":"Int","value":20}"#)],
    ),
    (
        "eidos:mapping.live_map",
        &[
            ("calibration_frames", r#"{"type":"Int","value":7200}"#),
            ("calibration_seconds", r#"{"type":"Float","value":60.0}"#),
            ("delta_log_max_bytes", r#"{"type":"Int","value":1048576}"#),
            ("delta_log_max_count", r#"{"type":"Int","value":256}"#),
            (
                "dictionary",
                r#"{"type":"String","value":"apriltag_36h11"}"#,
            ),
            ("lens_model", r#"{"type":"String","value":"auto"}"#),
            ("lk_levels", r#"{"type":"Int","value":4}"#),
            ("lk_window", r#"{"type":"Int","value":11}"#),
            ("max_corners", r#"{"type":"Int","value":450}"#),
            ("online_calibration", r#"{"type":"Bool","value":false}"#),
            ("placement_step_m", r#"{"type":"Float","value":0.002}"#),
            ("placement_step_rad", r#"{"type":"Float","value":0.0006}"#),
            ("snapshot_hz", r#"{"type":"Float","value":2.0}"#),
            ("tag_size_m", r#"{"type":"Float","value":0.1651}"#),
            ("target_tracks", r#"{"type":"Int","value":250}"#),
        ],
    ),
    (
        "eidos:dense.map",
        &[
            ("budget_ms", r#"{"type":"Float","value":2.0}"#),
            ("depth_hz", r#"{"type":"Float","value":0.5}"#),
            ("end_frame", r#"{"type":"Int","value":0}"#),
            ("key_every", r#"{"type":"Int","value":6}"#),
            ("max_depth_m", r#"{"type":"Float","value":8.0}"#),
            ("mesh_hz", r#"{"type":"Float","value":1.0}"#),
            ("min_depth_m", r#"{"type":"Float","value":0.3}"#),
            ("planes", r#"{"type":"Int","value":96}"#),
            ("sweep_opposite", r#"{"type":"Bool","value":false}"#),
            ("sweep_up", r#"{"type":"Bool","value":true}"#),
            ("voxel_m", r#"{"type":"Float","value":0.04}"#),
        ],
    ),
    (
        "eidos:estimation.sim3_pose_graph",
        &[
            ("function_tolerance", r#"{"type":"Float","value":1e-10}"#),
            ("gradient_tolerance", r#"{"type":"Float","value":1e-10}"#),
            ("initial_lambda", r#"{"type":"Float","value":0.0001}"#),
            ("max_iterations", r#"{"type":"Int","value":100}"#),
            ("parameter_tolerance", r#"{"type":"Float","value":1e-10}"#),
        ],
    ),
    (
        "eidos:features.detect_points",
        &[
        ],
    ),
    (
        "eidos:features.track",
        &[
            ("epsilon", r#"{"type":"Float","value":0.01}"#),
            ("max_iterations", r#"{"type":"Int","value":10}"#),
            ("min_eigenvalue", r#"{"type":"Float","value":0.001}"#),
            ("pyramid_levels", r#"{"type":"Int","value":4}"#),
            ("window_radius", r#"{"type":"Int","value":7}"#),
        ],
    ),
    (
        "eidos:aruco.mask_prep",
        &[
            ("downscale_missing", r#"{"type":"Bool","value":true}"#),
            ("invert", r#"{"type":"Bool","value":true}"#),
            ("offset", r#"{"type":"Int","value":7}"#),
            ("pyramid_level", r#"{"type":"Int","value":1}"#),
            ("radius", r#"{"type":"Int","value":3}"#),
        ],
    ),
    (
        "eidos:aruco.mask_prep_runs",
        &[
            ("downscale_missing", r#"{"type":"Bool","value":true}"#),
            ("invert", r#"{"type":"Bool","value":true}"#),
            ("offset", r#"{"type":"Int","value":7}"#),
            ("pyramid_level", r#"{"type":"Int","value":1}"#),
            ("radius", r#"{"type":"Int","value":3}"#),
        ],
    ),
    (
        "eidos:aruco.quads",
        &[
            ("dp_fraction_x1000", r#"{"type":"Int","value":50}"#),
            ("dp_min_x100", r#"{"type":"Int","value":100}"#),
            ("hull_fallback_min_side", r#"{"type":"Int","value":16}"#),
            ("min_height", r#"{"type":"Int","value":4}"#),
            ("min_points", r#"{"type":"Int","value":4}"#),
            ("min_width", r#"{"type":"Int","value":4}"#),
            ("solid_max_side", r#"{"type":"Int","value":12}"#),
            ("subpixel", r#"{"type":"Bool","value":true}"#),
        ],
    ),
    (
        "eidos:aruco.quads_from_runs",
        &[
            ("dp_fraction_x1000", r#"{"type":"Int","value":50}"#),
            ("dp_min_x100", r#"{"type":"Int","value":100}"#),
            ("hull_fallback_min_side", r#"{"type":"Int","value":16}"#),
            ("min_height", r#"{"type":"Int","value":4}"#),
            ("min_points", r#"{"type":"Int","value":4}"#),
            ("min_width", r#"{"type":"Int","value":4}"#),
            ("solid_max_side", r#"{"type":"Int","value":12}"#),
            ("subpixel", r#"{"type":"Bool","value":true}"#),
        ],
    ),
    (
        "eidos:aruco.decode",
        &[
            ("dictionary", r#"{"type":"String","value":"aruco_4x4_50"}"#),
            ("max_correction_bits", r#"{"type":"Int","value":-1}"#),
            ("refine_weak", r#"{"type":"Bool","value":true}"#),
            ("require_dark_border", r#"{"type":"Bool","value":true}"#),
            ("sampler", r#"{"type":"String","value":"mean3x3_otsu"}"#),
            ("threshold", r#"{"type":"Int","value":128}"#),
            ("validate", r#"{"type":"Bool","value":true}"#),
        ],
    ),
    (
        "eidos:aruco.validate",
        &[
            ("dictionary", r#"{"type":"String","value":"aruco_4x4_50"}"#),
            ("error_correction_percent", r#"{"type":"Int","value":60}"#),
            ("max_border_error_percent", r#"{"type":"Int","value":35}"#),
            ("min_contrast", r#"{"type":"Int","value":20}"#),
            (
                "min_corner_distance_permille",
                r#"{"type":"Int","value":50}"#,
            ),
            ("min_distance_to_border", r#"{"type":"Int","value":3}"#),
            ("min_perimeter_permille", r#"{"type":"Int","value":38}"#),
            ("require_convex", r#"{"type":"Bool","value":true}"#),
        ],
    ),
    (
        "eidos:aruco.refine",
        &[
            ("max_radius", r#"{"type":"Float","value":12.0}"#),
            ("max_side_samples", r#"{"type":"Int","value":32}"#),
            ("min_radius", r#"{"type":"Float","value":3.0}"#),
            ("min_step", r#"{"type":"Float","value":4.0}"#),
            ("polish_radius", r#"{"type":"Float","value":3.0}"#),
            ("search_rate", r#"{"type":"Float","value":0.06}"#),
        ],
    ),
    (
        "eidos:aruco.pose",
        &[
            (
                "calibration_uncertainty",
                r#"{"type":"String","value":"from_calibration"}"#,
            ),
            ("distortion_sigma", r#"{"type":"Float","value":0.0}"#),
            ("focal_sigma_px", r#"{"type":"Float","value":0.0}"#),
            ("principal_sigma_px", r#"{"type":"Float","value":0.0}"#),
            ("refine_iterations", r#"{"type":"Int","value":20}"#),
            ("tag_size_m", r#"{"type":"Float","value":0.1}"#),
        ],
    ),
    (
        "eidos:aruco.multi_tag_pose",
        &[
            (
                "calibration_uncertainty",
                r#"{"type":"String","value":"from_calibration"}"#,
            ),
            ("distortion_sigma", r#"{"type":"Float","value":0.0}"#),
            ("focal_sigma_px", r#"{"type":"Float","value":0.0}"#),
            ("huber_delta_px", r#"{"type":"Float","value":2.0}"#),
            ("inlier_threshold_px", r#"{"type":"Float","value":4.0}"#),
            ("joint_iterations", r#"{"type":"Int","value":30}"#),
            ("min_inlier_tags", r#"{"type":"Int","value":1}"#),
            ("principal_sigma_px", r#"{"type":"Float","value":0.0}"#),
            ("tag_refine_iterations", r#"{"type":"Int","value":20}"#),
        ],
    ),
    (
        "eidos:detectors.tracked_detect",
        &[
            ("change_step", r#"{"type":"Int","value":8}"#),
            ("change_threshold", r#"{"type":"Float","value":24.0}"#),
            ("constant_velocity", r#"{"type":"Bool","value":true}"#),
            ("dictionary", r#"{"type":"String","value":"aruco_4x4_50"}"#),
            ("downscale_missing", r#"{"type":"Bool","value":true}"#),
            ("dp_fraction_x1000", r#"{"type":"Int","value":50}"#),
            ("dp_min_x100", r#"{"type":"Int","value":100}"#),
            (
                "end_tracks_leaving_frame",
                r#"{"type":"Bool","value":true}"#,
            ),
            ("error_correction_percent", r#"{"type":"Int","value":60}"#),
            ("full_search", r#"{"type":"Bool","value":false}"#),
            ("full_search_every", r#"{"type":"Int","value":8}"#),
            ("hull_fallback_min_side", r#"{"type":"Int","value":16}"#),
            ("invert", r#"{"type":"Bool","value":true}"#),
            ("loss_escalation_change", r#"{"type":"Float","value":12.0}"#),
            ("loss_full_search_after", r#"{"type":"Int","value":1}"#),
            ("loss_search", r#"{"type":"String","value":"recover"}"#),
            ("margin_growth_misses", r#"{"type":"Int","value":3}"#),
            ("max_border_error_percent", r#"{"type":"Int","value":35}"#),
            ("max_correction_bits", r#"{"type":"Int","value":-1}"#),
            ("max_missed_frames", r#"{"type":"Int","value":12}"#),
            ("max_radius", r#"{"type":"Float","value":12.0}"#),
            ("max_side_samples", r#"{"type":"Int","value":32}"#),
            ("max_tracks", r#"{"type":"Int","value":32}"#),
            ("min_contrast", r#"{"type":"Int","value":20}"#),
            (
                "min_corner_distance_permille",
                r#"{"type":"Int","value":50}"#,
            ),
            ("min_distance_to_border", r#"{"type":"Int","value":3}"#),
            ("min_height", r#"{"type":"Int","value":4}"#),
            ("min_perimeter_permille", r#"{"type":"Int","value":38}"#),
            ("min_points", r#"{"type":"Int","value":4}"#),
            ("min_radius", r#"{"type":"Float","value":3.0}"#),
            ("min_step", r#"{"type":"Float","value":4.0}"#),
            ("min_width", r#"{"type":"Int","value":4}"#),
            ("offset", r#"{"type":"Int","value":7}"#),
            ("polish_radius", r#"{"type":"Float","value":3.0}"#),
            ("prediction_horizon_frames", r#"{"type":"Int","value":3}"#),
            ("pyramid_level", r#"{"type":"Int","value":1}"#),
            ("radius", r#"{"type":"Int","value":3}"#),
            ("recovery_margin_scale", r#"{"type":"Float","value":2.0}"#),
            ("refine_weak", r#"{"type":"Bool","value":true}"#),
            ("require_convex", r#"{"type":"Bool","value":true}"#),
            ("require_dark_border", r#"{"type":"Bool","value":true}"#),
            ("roi_margin", r#"{"type":"Float","value":16.0}"#),
            ("roi_margin_side", r#"{"type":"Float","value":0.5}"#),
            ("roi_margin_velocity", r#"{"type":"Float","value":0.75}"#),
            ("sampler", r#"{"type":"String","value":"mean3x3_otsu"}"#),
            ("search_rate", r#"{"type":"Float","value":0.06}"#),
            ("solid_max_side", r#"{"type":"Int","value":12}"#),
            ("threshold", r#"{"type":"Int","value":128}"#),
            ("window_threshold_offset", r#"{"type":"Int","value":3}"#),
        ],
    ),
    (
        "eidos:detectors.track_plan",
        &[
            ("change_step", r#"{"type":"Int","value":8}"#),
            ("change_threshold", r#"{"type":"Float","value":24.0}"#),
            ("constant_velocity", r#"{"type":"Bool","value":true}"#),
            ("downscale_missing", r#"{"type":"Bool","value":true}"#),
            (
                "end_tracks_leaving_frame",
                r#"{"type":"Bool","value":true}"#,
            ),
            ("full_search", r#"{"type":"Bool","value":false}"#),
            ("full_search_every", r#"{"type":"Int","value":8}"#),
            ("loss_escalation_change", r#"{"type":"Float","value":12.0}"#),
            ("loss_full_search_after", r#"{"type":"Int","value":1}"#),
            ("loss_search", r#"{"type":"String","value":"recover"}"#),
            ("margin_growth_misses", r#"{"type":"Int","value":3}"#),
            ("max_missed_frames", r#"{"type":"Int","value":12}"#),
            ("max_tracks", r#"{"type":"Int","value":32}"#),
            ("prediction_horizon_frames", r#"{"type":"Int","value":3}"#),
            ("pyramid_level", r#"{"type":"Int","value":1}"#),
            ("recovery_margin_scale", r#"{"type":"Float","value":2.0}"#),
            ("roi_margin", r#"{"type":"Float","value":16.0}"#),
            ("roi_margin_side", r#"{"type":"Float","value":0.5}"#),
            ("roi_margin_velocity", r#"{"type":"Float","value":0.75}"#),
            ("window_threshold_offset", r#"{"type":"Int","value":3}"#),
        ],
    ),
    (
        "eidos:detectors.track_windows",
        &[
            ("downscale_missing", r#"{"type":"Bool","value":true}"#),
            ("dp_fraction_x1000", r#"{"type":"Int","value":50}"#),
            ("dp_min_x100", r#"{"type":"Int","value":100}"#),
            ("hull_fallback_min_side", r#"{"type":"Int","value":16}"#),
            ("invert", r#"{"type":"Bool","value":true}"#),
            ("min_height", r#"{"type":"Int","value":4}"#),
            ("min_points", r#"{"type":"Int","value":4}"#),
            ("min_width", r#"{"type":"Int","value":4}"#),
            ("offset", r#"{"type":"Int","value":7}"#),
            ("pyramid_level", r#"{"type":"Int","value":1}"#),
            ("radius", r#"{"type":"Int","value":3}"#),
            ("solid_max_side", r#"{"type":"Int","value":12}"#),
            ("subpixel", r#"{"type":"Bool","value":true}"#),
        ],
    ),
    (
        "eidos:detectors.track_coarse",
        &[
            ("change_step", r#"{"type":"Int","value":8}"#),
            ("change_threshold", r#"{"type":"Float","value":24.0}"#),
            ("constant_velocity", r#"{"type":"Bool","value":true}"#),
            ("dictionary", r#"{"type":"String","value":"aruco_4x4_50"}"#),
            ("downscale_missing", r#"{"type":"Bool","value":true}"#),
            ("dp_fraction_x1000", r#"{"type":"Int","value":50}"#),
            ("dp_min_x100", r#"{"type":"Int","value":100}"#),
            (
                "end_tracks_leaving_frame",
                r#"{"type":"Bool","value":true}"#,
            ),
            ("error_correction_percent", r#"{"type":"Int","value":60}"#),
            ("full_search", r#"{"type":"Bool","value":false}"#),
            ("full_search_every", r#"{"type":"Int","value":8}"#),
            ("hull_fallback_min_side", r#"{"type":"Int","value":16}"#),
            ("invert", r#"{"type":"Bool","value":true}"#),
            ("loss_escalation_change", r#"{"type":"Float","value":12.0}"#),
            ("loss_full_search_after", r#"{"type":"Int","value":1}"#),
            ("loss_search", r#"{"type":"String","value":"recover"}"#),
            ("margin_growth_misses", r#"{"type":"Int","value":3}"#),
            ("max_border_error_percent", r#"{"type":"Int","value":35}"#),
            ("max_correction_bits", r#"{"type":"Int","value":-1}"#),
            ("max_missed_frames", r#"{"type":"Int","value":12}"#),
            ("max_radius", r#"{"type":"Float","value":12.0}"#),
            ("max_side_samples", r#"{"type":"Int","value":32}"#),
            ("max_tracks", r#"{"type":"Int","value":32}"#),
            ("min_contrast", r#"{"type":"Int","value":20}"#),
            (
                "min_corner_distance_permille",
                r#"{"type":"Int","value":50}"#,
            ),
            ("min_distance_to_border", r#"{"type":"Int","value":3}"#),
            ("min_height", r#"{"type":"Int","value":4}"#),
            ("min_perimeter_permille", r#"{"type":"Int","value":38}"#),
            ("min_points", r#"{"type":"Int","value":4}"#),
            ("min_radius", r#"{"type":"Float","value":3.0}"#),
            ("min_step", r#"{"type":"Float","value":4.0}"#),
            ("min_width", r#"{"type":"Int","value":4}"#),
            ("offset", r#"{"type":"Int","value":7}"#),
            ("polish_radius", r#"{"type":"Float","value":3.0}"#),
            ("prediction_horizon_frames", r#"{"type":"Int","value":3}"#),
            ("pyramid_level", r#"{"type":"Int","value":1}"#),
            ("radius", r#"{"type":"Int","value":3}"#),
            ("recovery_margin_scale", r#"{"type":"Float","value":2.0}"#),
            ("refine_weak", r#"{"type":"Bool","value":true}"#),
            ("require_convex", r#"{"type":"Bool","value":true}"#),
            ("require_dark_border", r#"{"type":"Bool","value":true}"#),
            ("roi_margin", r#"{"type":"Float","value":16.0}"#),
            ("roi_margin_side", r#"{"type":"Float","value":0.5}"#),
            ("roi_margin_velocity", r#"{"type":"Float","value":0.75}"#),
            ("sampler", r#"{"type":"String","value":"mean3x3_otsu"}"#),
            ("search_rate", r#"{"type":"Float","value":0.06}"#),
            ("solid_max_side", r#"{"type":"Int","value":12}"#),
            ("threshold", r#"{"type":"Int","value":128}"#),
            ("window_threshold_offset", r#"{"type":"Int","value":3}"#),
        ],
    ),
    (
        "eidos:detectors.track_fine_windows",
        &[
            ("change_step", r#"{"type":"Int","value":8}"#),
            ("change_threshold", r#"{"type":"Float","value":24.0}"#),
            ("constant_velocity", r#"{"type":"Bool","value":true}"#),
            ("dictionary", r#"{"type":"String","value":"aruco_4x4_50"}"#),
            ("downscale_missing", r#"{"type":"Bool","value":true}"#),
            ("dp_fraction_x1000", r#"{"type":"Int","value":50}"#),
            ("dp_min_x100", r#"{"type":"Int","value":100}"#),
            (
                "end_tracks_leaving_frame",
                r#"{"type":"Bool","value":true}"#,
            ),
            ("error_correction_percent", r#"{"type":"Int","value":60}"#),
            ("full_search", r#"{"type":"Bool","value":false}"#),
            ("full_search_every", r#"{"type":"Int","value":8}"#),
            ("hull_fallback_min_side", r#"{"type":"Int","value":16}"#),
            ("invert", r#"{"type":"Bool","value":true}"#),
            ("loss_escalation_change", r#"{"type":"Float","value":12.0}"#),
            ("loss_full_search_after", r#"{"type":"Int","value":1}"#),
            ("loss_search", r#"{"type":"String","value":"recover"}"#),
            ("margin_growth_misses", r#"{"type":"Int","value":3}"#),
            ("max_border_error_percent", r#"{"type":"Int","value":35}"#),
            ("max_correction_bits", r#"{"type":"Int","value":-1}"#),
            ("max_missed_frames", r#"{"type":"Int","value":12}"#),
            ("max_radius", r#"{"type":"Float","value":12.0}"#),
            ("max_side_samples", r#"{"type":"Int","value":32}"#),
            ("max_tracks", r#"{"type":"Int","value":32}"#),
            ("min_contrast", r#"{"type":"Int","value":20}"#),
            (
                "min_corner_distance_permille",
                r#"{"type":"Int","value":50}"#,
            ),
            ("min_distance_to_border", r#"{"type":"Int","value":3}"#),
            ("min_height", r#"{"type":"Int","value":4}"#),
            ("min_perimeter_permille", r#"{"type":"Int","value":38}"#),
            ("min_points", r#"{"type":"Int","value":4}"#),
            ("min_radius", r#"{"type":"Float","value":3.0}"#),
            ("min_step", r#"{"type":"Float","value":4.0}"#),
            ("min_width", r#"{"type":"Int","value":4}"#),
            ("offset", r#"{"type":"Int","value":7}"#),
            ("polish_radius", r#"{"type":"Float","value":3.0}"#),
            ("prediction_horizon_frames", r#"{"type":"Int","value":3}"#),
            ("pyramid_level", r#"{"type":"Int","value":1}"#),
            ("radius", r#"{"type":"Int","value":3}"#),
            ("recovery_margin_scale", r#"{"type":"Float","value":2.0}"#),
            ("refine_weak", r#"{"type":"Bool","value":true}"#),
            ("require_convex", r#"{"type":"Bool","value":true}"#),
            ("require_dark_border", r#"{"type":"Bool","value":true}"#),
            ("roi_margin", r#"{"type":"Float","value":16.0}"#),
            ("roi_margin_side", r#"{"type":"Float","value":0.5}"#),
            ("roi_margin_velocity", r#"{"type":"Float","value":0.75}"#),
            ("sampler", r#"{"type":"String","value":"mean3x3_otsu"}"#),
            ("search_rate", r#"{"type":"Float","value":0.06}"#),
            ("solid_max_side", r#"{"type":"Int","value":12}"#),
            ("threshold", r#"{"type":"Int","value":128}"#),
            ("window_threshold_offset", r#"{"type":"Int","value":3}"#),
        ],
    ),
    (
        "eidos:detectors.track_fine_band",
        &[
            ("change_step", r#"{"type":"Int","value":8}"#),
            ("change_threshold", r#"{"type":"Float","value":24.0}"#),
            ("constant_velocity", r#"{"type":"Bool","value":true}"#),
            ("dictionary", r#"{"type":"String","value":"aruco_4x4_50"}"#),
            ("downscale_missing", r#"{"type":"Bool","value":true}"#),
            ("dp_fraction_x1000", r#"{"type":"Int","value":50}"#),
            ("dp_min_x100", r#"{"type":"Int","value":100}"#),
            (
                "end_tracks_leaving_frame",
                r#"{"type":"Bool","value":true}"#,
            ),
            ("error_correction_percent", r#"{"type":"Int","value":60}"#),
            ("full_search", r#"{"type":"Bool","value":false}"#),
            ("full_search_every", r#"{"type":"Int","value":8}"#),
            ("hull_fallback_min_side", r#"{"type":"Int","value":16}"#),
            ("invert", r#"{"type":"Bool","value":true}"#),
            ("loss_escalation_change", r#"{"type":"Float","value":12.0}"#),
            ("loss_full_search_after", r#"{"type":"Int","value":1}"#),
            ("loss_search", r#"{"type":"String","value":"recover"}"#),
            ("margin_growth_misses", r#"{"type":"Int","value":3}"#),
            ("max_border_error_percent", r#"{"type":"Int","value":35}"#),
            ("max_correction_bits", r#"{"type":"Int","value":-1}"#),
            ("max_missed_frames", r#"{"type":"Int","value":12}"#),
            ("max_radius", r#"{"type":"Float","value":12.0}"#),
            ("max_side_samples", r#"{"type":"Int","value":32}"#),
            ("max_tracks", r#"{"type":"Int","value":32}"#),
            ("min_contrast", r#"{"type":"Int","value":20}"#),
            (
                "min_corner_distance_permille",
                r#"{"type":"Int","value":50}"#,
            ),
            ("min_distance_to_border", r#"{"type":"Int","value":3}"#),
            ("min_height", r#"{"type":"Int","value":4}"#),
            ("min_perimeter_permille", r#"{"type":"Int","value":38}"#),
            ("min_points", r#"{"type":"Int","value":4}"#),
            ("min_radius", r#"{"type":"Float","value":3.0}"#),
            ("min_step", r#"{"type":"Float","value":4.0}"#),
            ("min_width", r#"{"type":"Int","value":4}"#),
            ("offset", r#"{"type":"Int","value":7}"#),
            ("polish_radius", r#"{"type":"Float","value":3.0}"#),
            ("prediction_horizon_frames", r#"{"type":"Int","value":3}"#),
            ("pyramid_level", r#"{"type":"Int","value":1}"#),
            ("radius", r#"{"type":"Int","value":3}"#),
            ("recovery_margin_scale", r#"{"type":"Float","value":2.0}"#),
            ("refine_weak", r#"{"type":"Bool","value":true}"#),
            ("require_convex", r#"{"type":"Bool","value":true}"#),
            ("require_dark_border", r#"{"type":"Bool","value":true}"#),
            ("roi_margin", r#"{"type":"Float","value":16.0}"#),
            ("roi_margin_side", r#"{"type":"Float","value":0.5}"#),
            ("roi_margin_velocity", r#"{"type":"Float","value":0.75}"#),
            ("sampler", r#"{"type":"String","value":"mean3x3_otsu"}"#),
            ("search_rate", r#"{"type":"Float","value":0.06}"#),
            ("solid_max_side", r#"{"type":"Int","value":12}"#),
            ("threshold", r#"{"type":"Int","value":128}"#),
            ("window_threshold_offset", r#"{"type":"Int","value":3}"#),
        ],
    ),
    (
        "eidos:calibration.camera",
        &[
            ("lens_model", r#"{"type":"String","value":"auto"}"#),
        ],
    ),
];

#[test]
fn composed_effective_defaults_are_pinned() {
    let registry = common::registry();
    let caps = registry
        .combined_transport_capabilities()
        .expect("capabilities");
    for (id, pinned) in PINNED_DEFAULTS {
        let decl = caps
            .nodes()
            .get(&NodeId::new(*id))
            .unwrap_or_else(|| panic!("{id} is registered"));
        let mut ports: Vec<&str> = decl
            .inputs
            .iter()
            .filter(|port| port.const_value_json.is_some())
            .map(|port| port.name.as_str())
            .collect();
        ports.sort_unstable();
        let mut names: Vec<&str> = pinned.iter().map(|(name, _)| *name).collect();
        names.sort_unstable();
        assert_eq!(
            ports, names,
            "{id}: its config ports and the pinned defaults differ"
        );
        for (name, json) in pinned.iter() {
            let port = decl
                .inputs
                .iter()
                .find(|port| port.name == *name)
                .unwrap_or_else(|| panic!("{id} has no input {name}"));
            let actual: serde_json::Value =
                serde_json::from_str(port.const_value_json.as_deref().unwrap())
                    .expect("default is JSON");
            let expected: serde_json::Value =
                serde_json::from_str(json).expect("pinned default is JSON");
            assert_eq!(actual, expected, "{id}.{name} has a different default");
        }
    }
}
