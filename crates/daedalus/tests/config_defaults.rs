//! Every hand-written node's config ports have defaults on its registered
//! declaration. A graph built with no constants runs on those defaults, so a
//! config port without one (a `config = X` the node does not declare, or a
//! field added without a default) breaks every stored pipeline; this checks
//! each config field of each node against its declaration.
//!
//! The field names are the `pub` fields of the node's config structs, listed
//! per node (in the order of its `config = ...` inputs).

mod common;

use common::TestGraph;
use daedalus::layers::graph::Lit;
use daedalus_registry::PortDecl;
use daedalus_types::Literal;
use eidos_daedalus::ids;

/// Node id and the config fields its `config = ...` inputs declare.
const CONFIG_PORTS: &[(&str, &[&str])] = &[
    (ids::PNP_SQUARE, &["side", "refine_iterations"]),
    (ids::PNP, &["refine_iterations"]),
    (ids::PNP_RANSAC, &["max_iterations", "refine_iterations"]),
    (ids::PNP_REFINE, &["refine_iterations"]),
    (
        ids::LIVE_MAP,
        &[
            "tag_size_m",
            "dictionary",
            "target_tracks",
            "snapshot_hz",
            "delta_log_max_count",
            "delta_log_max_bytes",
            "online_calibration",
            "restart_every_frames",
        ],
    ),
    (
        ids::DENSE_MAP,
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
            "backend",
            "gpu_auto_off",
            "restart_every_frames",
        ],
    ),
    (ids::SIM3_POSE_GRAPH, &["max_iterations"]),
    (ids::MESH_JSON, &["max_bytes"]),
    (ids::DETECT_POINTS, &[]),
    (
        ids::FEATURE_TRACK,
        &[
            "window_radius",
            "pyramid_levels",
            "max_iterations",
            "epsilon",
            "min_eigenvalue",
            "window_size",
            "max_error",
            "min_tracks",
            "preview",
        ],
    ),
    (
        ids::MASK_PREP,
        &[
            "radius",
            "offset",
            "invert",
            "pyramid_level",
            "downscale_missing",
            "preview",
        ],
    ),
    (
        ids::MASK_PREP_RUNS,
        &[
            "radius",
            "offset",
            "invert",
            "pyramid_level",
            "downscale_missing",
            "preview",
        ],
    ),
    (
        ids::QUADS,
        &[
            "min_width",
            "min_height",
            "min_points",
            "dp_fraction_x1000",
            "dp_min_x100",
            "solid_max_side",
            "hull_fallback_min_side",
            "min_side",
            "preview",
        ],
    ),
    (
        ids::QUADS_FROM_RUNS,
        &[
            "min_width",
            "min_height",
            "min_points",
            "dp_fraction_x1000",
            "dp_min_x100",
            "solid_max_side",
            "hull_fallback_min_side",
            "min_side",
            "preview",
        ],
    ),
    (
        ids::DECODE,
        &[
            "dictionary",
            "sampler",
            "threshold",
            "max_correction_bits",
            "validate",
            "refine_weak",
            "require_dark_border",
            "preview",
        ],
    ),
    (
        ids::VALIDATE,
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
        ids::REFINE,
        &[
            "search_rate",
            "min_radius",
            "max_radius",
            "polish_radius",
            "min_step",
            "max_side_samples",
            "input_transfer",
        ],
    ),
    (
        ids::POSE,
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
        ids::MULTI_TAG_POSE,
        &[
            "calibration_uncertainty",
            "focal_sigma_px",
            "principal_sigma_px",
            "distortion_sigma",
            "mirror_odds",
            "rig_level",
            "rig_tilt_sigma_deg",
        ],
    ),
    (
        ids::APRILTAG_POSE,
        &[
            "family",
            "tracked",
            "pyramid_level",
            "full_search_every",
            "threads",
            "tag_size_m",
            "refine_iterations",
            "compute_covariance",
            "rig_level",
            "rig_tilt_sigma_deg",
            "draw_overlay",
            "draw_corner_indices",
            "draw_tag_ids",
            "draw_axes",
            "axis_length_m",
            "label_scale",
        ],
    ),
    (
        ids::TAG_OVERLAY,
        &[
            "draw_corner_indices",
            "draw_tag_ids",
            "draw_axes",
            "axis_length_m",
            "label_scale",
            "thickness",
        ],
    ),
    (
        ids::TRACK_PLAN,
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
            "input_transfer",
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
        ids::TRACK_WINDOWS,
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
            "min_side",
        ],
    ),
    (ids::STEREO_SPLIT_SBS, &["swap_eyes", "downscale"]),
    (
        ids::LOCALIZATION_IMU_FUSE,
        &[
            "max_coast_ms",
            "max_tilt_err_deg",
            "rot_alpha",
            "pos_alpha",
            "reject_flips",
            "board_from_imu_qw",
            "board_from_imu_qx",
            "board_from_imu_qy",
            "board_from_imu_qz",
            "rig_from_board_qw",
            "rig_from_board_qx",
            "rig_from_board_qy",
            "rig_from_board_qz",
        ],
    ),
    (
        ids::LOCALIZATION_IMU_ATTITUDE,
        &[
            "board_from_imu_qw",
            "board_from_imu_qx",
            "board_from_imu_qy",
            "board_from_imu_qz",
            "rig_from_board_qw",
            "rig_from_board_qx",
            "rig_from_board_qy",
            "rig_from_board_qz",
        ],
    ),
    (
        ids::LOCALIZATION_MULTI_POSE_FUSE,
        &[
            "max_age_ms",
            "sync_window_ms",
            "max_ambiguity",
            "outlier_gate_m",
            "max_coast_ms",
            "multi_tag_weight",
            "board_from_imu_qw",
            "board_from_imu_qx",
            "board_from_imu_qy",
            "board_from_imu_qz",
            "rig_from_board_qw",
            "rig_from_board_qx",
            "rig_from_board_qy",
            "rig_from_board_qz",
        ],
    ),
    (
        ids::ML_YOLO_DETECT,
        &[
            "model_path",
            "labels_path",
            "confidence",
            "iou_threshold",
            "accelerator",
            "npu_device",
            "lemnos_socket",
            "draw_overlay",
        ],
    ),
    (
        ids::ML_CLASSIFY,
        &[
            "model_path",
            "labels_path",
            "top_k",
            "accelerator",
            "npu_device",
            "lemnos_socket",
        ],
    ),
    (
        ids::ML_DEPTH,
        &[
            "model_path",
            "accelerator",
            "npu_device",
            "lemnos_socket",
            "pinhole_fov_deg",
            "preview",
        ],
    ),
    (
        ids::FEATURE_DETECT,
        &[
            "detector",
            "max_features",
            "threshold",
            "pyramid_level",
            "detect_interval",
            "preview",
        ],
    ),
    (
        ids::VO_POSE,
        &[
            "keyframe_min_parallax_px",
            "min_inliers",
            "ransac_threshold_px",
        ],
    ),
    (
        ids::TAG_FUSE,
        &["tag_weight", "max_reproj_px", "tag_size_m"],
    ),
    (ids::MAP_UPDATE, &[]),
    (ids::DEPTH_RECTIFY, &["baseline_m", "alpha", "preview"]),
    (
        ids::DEPTH_STEREO_MATCH,
        &[
            "algorithm",
            "min_disparity",
            "num_disparities",
            "block_size",
            "baseline_m",
            "min_depth_m",
            "max_depth_m",
            "preview",
        ],
    ),
    (
        ids::DEPTH_MONO_SWEEP,
        &[
            "min_depth_m",
            "max_depth_m",
            "num_planes",
            "min_perp_baseline_m",
            "halvings",
            "sweep_floor",
            "preview",
        ],
    ),
    (
        ids::DEPTH_FILTER,
        &[
            "min_confidence",
            "speckle_size",
            "min_depth_m",
            "max_depth_m",
            "preview",
        ],
    ),
    (
        ids::DEPTH_TO_POINTS,
        &["stride", "max_points", "transform_to_world"],
    ),
    (ids::TAG_MAP, &["tag_size_m", "map_name"]),
    (
        ids::ML_INFER,
        &[
            "model_path",
            "labels_path",
            "task",
            "confidence",
            "nms_iou",
            "top_k",
            "accelerator",
            "npu_device",
            "lemnos_socket",
            "draw_preview",
        ],
    ),
    (
        ids::LED_PLAY,
        &[
            "animation",
            "else_animation",
            "queue_mode",
            "priority",
            "ttl_ms",
            "duration_ms",
            "brightness",
            "source",
        ],
    ),
];

fn all_config_ports(decl: &daedalus_registry::NodeDecl) -> Vec<&PortDecl> {
    decl.inputs
        .iter()
        .chain(decl.config.iter().flat_map(|cfg| cfg.fields.iter()))
        .collect()
}

fn literal_to_json(lit: &Literal) -> serde_json::Value {
    match lit {
        Literal::Unit => serde_json::json!({"type": "Unit"}),
        Literal::Bool(v) => serde_json::json!({"type": "Bool", "value": v}),
        Literal::Int(v) => serde_json::json!({"type": "Int", "value": v}),
        Literal::Float(v) => serde_json::json!({"type": "Float", "value": v}),
        Literal::Str(s) => serde_json::json!({"type": "String", "value": s}),
        Literal::Enum(name, None) => serde_json::json!({"type": "Enum", "value": {"name": name}}),
        other => panic!("unexpected default literal: {other:?}"),
    }
}

#[test]
fn every_hand_written_config_port_has_a_default() {
    let registry = common::registry();
    for (id, fields) in CONFIG_PORTS {
        let entry = registry
            .entry(id)
            .unwrap_or_else(|| panic!("{id} is registered"));
        let ports = all_config_ports(entry.decl);
        for field in fields.iter() {
            let port = ports
                .iter()
                .find(|port| port.name == *field)
                .unwrap_or_else(|| panic!("{id} has no input {field}"));
            assert!(
                port.default.is_some(),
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
    let mut b = TestGraph::new();
    b.add_node(ids::LIVE_MAP, "node");
    b.set_const("node", "map_budget_us", Lit::Int(0));
    common::compile(&registry, b.build());
}

/// Graphs stored before the knob cleanup still set the folded ports (a downstream
/// application sets most of them at their defaults): each such const input is skipped,
/// so the graph compiles and the value is ignored.
#[test]
fn graphs_still_setting_folded_ports_load() {
    let registry = common::registry();
    let folded: &[(&str, &str, Lit)] = &[
        (ids::DENSE_MAP, "window", Lit::Int(45)),
        (ids::DENSE_MAP, "adaptive_spacing", Lit::Bool(true)),
        (
            ids::FEATURE_TRACK,
            "detector",
            Lit::Str("shi_tomasi".into()),
        ),
        (ids::FEATURE_TRACK, "replenish_every", Lit::Int(5)),
        (ids::LIVE_MAP, "lk_window", Lit::Int(11)),
        (ids::LIVE_MAP, "placement_step_m", Lit::Float(0.002)),
        (ids::PNP, "algorithm", Lit::Str("sqpnp".into())),
        (ids::PNP_RANSAC, "sample", Lit::Str("p3p".into())),
        (
            ids::SIM3_POSE_GRAPH,
            "function_tolerance",
            Lit::Float(1e-10),
        ),
        (ids::MULTI_TAG_POSE, "inlier_threshold_px", Lit::Float(4.0)),
        (ids::QUADS, "subpixel", Lit::Bool(true)),
        (ids::CALIBRATION_CAMERA, "max_views", Lit::Int(400)),
    ];
    for (node, port, value) in folded {
        let mut b = TestGraph::new();
        b.add_node(node, "node");
        b.set_const("node", port, value.clone());
        common::compile(&registry, b.build());
    }
}

/// The composed effective default of every config port of the wired nodes, pinned:
/// what a graph built with no constants runs on. Each entry is `(node id,
/// [(port, default as JSON)])`; the port set of each node must match the table.
/// Changing a default (or a port) is a deliberate edit here.
const PINNED_DEFAULTS: &[(&str, &[(&str, &str)])] = &[
    (
        ids::PNP_SQUARE,
        &[
            ("refine_iterations", r#"{"type":"Int","value":20}"#),
            ("side", r#"{"type":"Float","value":0.1}"#),
        ],
    ),
    (
        ids::PNP,
        &[("refine_iterations", r#"{"type":"Int","value":20}"#)],
    ),
    (
        ids::PNP_RANSAC,
        &[
            ("max_iterations", r#"{"type":"Int","value":100}"#),
            ("refine_iterations", r#"{"type":"Int","value":20}"#),
        ],
    ),
    (
        ids::PNP_REFINE,
        &[("refine_iterations", r#"{"type":"Int","value":20}"#)],
    ),
    (
        ids::LIVE_MAP,
        &[
            ("delta_log_max_bytes", r#"{"type":"Int","value":1048576}"#),
            ("delta_log_max_count", r#"{"type":"Int","value":256}"#),
            (
                "dictionary",
                r#"{"type":"String","value":"apriltag_36h11"}"#,
            ),
            ("lens_model", r#"{"type":"String","value":"auto"}"#),
            ("online_calibration", r#"{"type":"Bool","value":false}"#),
            ("restart_every_frames", r#"{"type":"Int","value":0}"#),
            ("snapshot_hz", r#"{"type":"Float","value":2.0}"#),
            ("tag_size_m", r#"{"type":"Float","value":0.1651}"#),
            ("target_tracks", r#"{"type":"Int","value":250}"#),
        ],
    ),
    (
        ids::DENSE_MAP,
        &[
            ("backend", r#"{"type":"String","value":"auto"}"#),
            ("budget_ms", r#"{"type":"Float","value":2.0}"#),
            ("budget_steps", r#"{"type":"Int","value":0}"#),
            ("depth_hz", r#"{"type":"Float","value":0.5}"#),
            ("end_frame", r#"{"type":"Int","value":0}"#),
            ("gpu_auto_off", r#"{"type":"Bool","value":false}"#),
            ("key_every", r#"{"type":"Int","value":6}"#),
            ("max_depth_m", r#"{"type":"Float","value":8.0}"#),
            ("mesh_hz", r#"{"type":"Float","value":1.0}"#),
            ("min_depth_m", r#"{"type":"Float","value":0.3}"#),
            ("planes", r#"{"type":"Int","value":96}"#),
            ("restart_every_frames", r#"{"type":"Int","value":0}"#),
            ("sweep_opposite", r#"{"type":"Bool","value":false}"#),
            ("sweep_up", r#"{"type":"Bool","value":true}"#),
            ("voxel_m", r#"{"type":"Float","value":0.04}"#),
        ],
    ),
    (
        ids::SIM3_POSE_GRAPH,
        &[("max_iterations", r#"{"type":"Int","value":100}"#)],
    ),
    (ids::DETECT_POINTS, &[]),
    (
        ids::FEATURE_TRACK,
        &[
            ("epsilon", r#"{"type":"Float","value":0.01}"#),
            ("max_error", r#"{"type":"Float","value":30.0}"#),
            ("max_fb_error_px", r#"{"type":"Float","value":0.0}"#),
            ("max_iterations", r#"{"type":"Int","value":10}"#),
            ("min_eigenvalue", r#"{"type":"Float","value":0.001}"#),
            ("min_tracks", r#"{"type":"Int","value":40}"#),
            ("preview", r#"{"type":"Bool","value":false}"#),
            ("pyramid_levels", r#"{"type":"Int","value":4}"#),
            ("window_radius", r#"{"type":"Int","value":7}"#),
            ("window_size", r#"{"type":"Int","value":15}"#),
        ],
    ),
    (
        ids::MASK_PREP,
        &[
            ("downscale_missing", r#"{"type":"Bool","value":true}"#),
            ("invert", r#"{"type":"Bool","value":true}"#),
            ("offset", r#"{"type":"Int","value":7}"#),
            ("preview", r#"{"type":"Bool","value":false}"#),
            ("pyramid_level", r#"{"type":"Int","value":1}"#),
            ("radius", r#"{"type":"Int","value":3}"#),
        ],
    ),
    (
        ids::MASK_PREP_RUNS,
        &[
            ("downscale_missing", r#"{"type":"Bool","value":true}"#),
            ("invert", r#"{"type":"Bool","value":true}"#),
            ("offset", r#"{"type":"Int","value":7}"#),
            ("preview", r#"{"type":"Bool","value":false}"#),
            ("pyramid_level", r#"{"type":"Int","value":1}"#),
            ("radius", r#"{"type":"Int","value":3}"#),
        ],
    ),
    (
        ids::QUADS,
        &[
            ("dp_fraction_x1000", r#"{"type":"Int","value":50}"#),
            ("dp_min_x100", r#"{"type":"Int","value":100}"#),
            ("hull_fallback_min_side", r#"{"type":"Int","value":12}"#),
            ("min_height", r#"{"type":"Int","value":4}"#),
            ("min_points", r#"{"type":"Int","value":4}"#),
            ("min_side", r#"{"type":"Int","value":0}"#),
            ("min_width", r#"{"type":"Int","value":4}"#),
            ("preview", r#"{"type":"Bool","value":false}"#),
            ("solid_max_side", r#"{"type":"Int","value":12}"#),
        ],
    ),
    (
        ids::QUADS_FROM_RUNS,
        &[
            ("dp_fraction_x1000", r#"{"type":"Int","value":50}"#),
            ("dp_min_x100", r#"{"type":"Int","value":100}"#),
            ("hull_fallback_min_side", r#"{"type":"Int","value":12}"#),
            ("min_height", r#"{"type":"Int","value":4}"#),
            ("min_points", r#"{"type":"Int","value":4}"#),
            ("min_side", r#"{"type":"Int","value":0}"#),
            ("min_width", r#"{"type":"Int","value":4}"#),
            ("preview", r#"{"type":"Bool","value":false}"#),
            ("solid_max_side", r#"{"type":"Int","value":12}"#),
        ],
    ),
    (
        ids::DECODE,
        &[
            ("dictionary", r#"{"type":"String","value":"aruco_4x4_50"}"#),
            ("max_correction_bits", r#"{"type":"Int","value":-1}"#),
            ("preview", r#"{"type":"Bool","value":false}"#),
            ("refine_weak", r#"{"type":"Bool","value":true}"#),
            ("require_dark_border", r#"{"type":"Bool","value":true}"#),
            ("sampler", r#"{"type":"String","value":"mean3x3_otsu"}"#),
            ("threshold", r#"{"type":"Int","value":128}"#),
            ("validate", r#"{"type":"Bool","value":true}"#),
        ],
    ),
    (
        ids::VALIDATE,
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
        ids::REFINE,
        &[
            ("max_radius", r#"{"type":"Float","value":12.0}"#),
            ("max_side_samples", r#"{"type":"Int","value":32}"#),
            (
                "input_transfer",
                r#"{"type":"String","value":"from_frame"}"#,
            ),
            ("min_radius", r#"{"type":"Float","value":3.0}"#),
            ("min_step", r#"{"type":"Float","value":4.0}"#),
            ("polish_radius", r#"{"type":"Float","value":3.0}"#),
            ("search_rate", r#"{"type":"Float","value":0.06}"#),
        ],
    ),
    (
        ids::POSE,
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
        ids::MULTI_TAG_POSE,
        &[
            (
                "calibration_uncertainty",
                r#"{"type":"String","value":"from_calibration"}"#,
            ),
            ("distortion_sigma", r#"{"type":"Float","value":0.0}"#),
            ("focal_sigma_px", r#"{"type":"Float","value":0.0}"#),
            ("mirror_odds", r#"{"type":"Float","value":100.0}"#),
            ("principal_sigma_px", r#"{"type":"Float","value":0.0}"#),
            ("rig_level", r#"{"type":"Bool","value":false}"#),
            ("rig_tilt_sigma_deg", r#"{"type":"Float","value":2.0}"#),
        ],
    ),
    (
        ids::TRACK_PLAN,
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
            ("hull_fallback_min_side", r#"{"type":"Int","value":12}"#),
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
            (
                "input_transfer",
                r#"{"type":"String","value":"from_frame"}"#,
            ),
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
        ids::TRACK_WINDOWS,
        &[
            ("downscale_missing", r#"{"type":"Bool","value":true}"#),
            ("dp_fraction_x1000", r#"{"type":"Int","value":50}"#),
            ("dp_min_x100", r#"{"type":"Int","value":100}"#),
            ("hull_fallback_min_side", r#"{"type":"Int","value":12}"#),
            ("invert", r#"{"type":"Bool","value":true}"#),
            ("min_height", r#"{"type":"Int","value":4}"#),
            ("min_points", r#"{"type":"Int","value":4}"#),
            ("min_side", r#"{"type":"Int","value":0}"#),
            ("min_width", r#"{"type":"Int","value":4}"#),
            ("offset", r#"{"type":"Int","value":7}"#),
            ("pyramid_level", r#"{"type":"Int","value":1}"#),
            ("radius", r#"{"type":"Int","value":3}"#),
            ("solid_max_side", r#"{"type":"Int","value":12}"#),
        ],
    ),
    (
        ids::CALIBRATION_CAMERA,
        &[
            ("capture_mode", r#"{"type":"String","value":"auto"}"#),
            ("lens_model", r#"{"type":"String","value":"auto"}"#),
            ("preview", r#"{"type":"Bool","value":false}"#),
        ],
    ),
];

#[test]
fn composed_effective_defaults_are_pinned() {
    let registry = common::registry();
    for (id, pinned) in PINNED_DEFAULTS {
        let entry = registry
            .entry(id)
            .unwrap_or_else(|| panic!("{id} is registered"));
        let all_ports = all_config_ports(entry.decl);
        let mut ports: Vec<&str> = all_ports
            .iter()
            .filter(|port| port.default.is_some())
            .map(|port| port.name)
            .collect();
        ports.sort_unstable();
        let mut names: Vec<&str> = pinned.iter().map(|(name, _)| *name).collect();
        names.sort_unstable();
        assert_eq!(
            ports, names,
            "{id}: its config ports and the pinned defaults differ"
        );
        for (name, json) in pinned.iter() {
            let port = all_ports
                .iter()
                .find(|port| port.name == *name)
                .unwrap_or_else(|| panic!("{id} has no input {name}"));
            let actual = literal_to_json(port.default.as_ref().unwrap());
            let expected: serde_json::Value =
                serde_json::from_str(json).expect("pinned default is JSON");
            assert_eq!(actual, expected, "{id}.{name} has a different default");
        }
    }
}
