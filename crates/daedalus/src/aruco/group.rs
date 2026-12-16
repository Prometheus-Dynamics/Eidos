//! The detector as one node group: the stage nodes behind one node whose
//! config ports are the stages' parameters.
//!
//! Each group is registered as a [`NodeRecord`] whose [`NodeDecl::group`]
//! holds a [`GroupDef`] that Daedalus's planner expands into the individual
//! stage nodes.

use std::sync::OnceLock;

use daedalus::layers::graph::{EdgePolicy, GroupDef, StagePort};
use daedalus_registry::{
    BodyRecord, ConfigDecl, Fire, NoCode, NodeDecl, NodeRecord, PortDecl, RegError, Registry,
    SourceAt, TypeRef,
};
use daedalus_types::{Literal, TypeKey, Typed};
use eidos_detectors::aruco::LEVEL_MIN_COMPONENT_SIDE;

use super::ids;
use super::{
    DecodeConfig, Dictionary, MaskPrepConfig, QuadConfig, RefineConfig, TrackedGroupConfig,
    ValidateConfig,
};
use crate::types::{
    DETECTIONS_TYPE_KEY, FRAME_TYPE_KEY, REFINED_CORNERS_TYPE_KEY, REJECTED_MARKERS_TYPE_KEY,
};

/// The ArUco detector group id.
pub const ARUCO_DETECTOR_GROUP_ID: &str = "eidos:detectors.aruco";
/// The AprilTag detector group id.
pub const APRILTAG_DETECTOR_GROUP_ID: &str = "eidos:detectors.apriltag";
/// The tracked ArUco detector group id.
pub const ARUCO_TRACKED_DETECTOR_GROUP_ID: &str = "eidos:detectors.aruco_tracked";
/// The tracked AprilTag detector group id.
pub const APRILTAG_TRACKED_DETECTOR_GROUP_ID: &str = "eidos:detectors.apriltag_tracked";

/// One stage inside the detector pipeline: its alias, node id and config ports.
struct Stage {
    alias: &'static str,
    id: &'static str,
    ports: &'static [PortDecl],
}

fn stages() -> [Stage; 5] {
    [
        Stage {
            alias: "mask_prep",
            id: ids::MASK_PREP_RUNS,
            ports: MaskPrepConfig::FIELDS,
        },
        Stage {
            alias: "quads",
            id: ids::QUADS_FROM_RUNS,
            ports: QuadConfig::FIELDS,
        },
        Stage {
            alias: "decode",
            id: ids::DECODE,
            ports: DecodeConfig::FIELDS,
        },
        Stage {
            alias: "validate",
            id: ids::VALIDATE,
            ports: ValidateConfig::FIELDS,
        },
        Stage {
            alias: "refine",
            id: ids::REFINE,
            ports: RefineConfig::FIELDS,
        },
    ]
}

/// Mask-prep config ports the group fixes instead of exposing.
const FIXED_MASK_PORTS: &[&str] = &["preview"];

/// Decode config ports the group fixes instead of exposing: validation is
/// the group's separate stage and previews belong to atomic stage pipelines.
const FIXED_DECODE_PORTS: &[&str] = &["validate", "preview"];

/// Quad config ports the group fixes instead of exposing: `min_side` is the
/// tracked groups' level floor; the full group keeps every component (0).
const FIXED_QUAD_PORTS: &[&str] = &["min_side", "preview"];

/// Ports of a detector group.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DetectorGroupPorts {
    /// Config ports, in order, each with the stage aliases it feeds
    /// (`dictionary` feeds both decode and validation).
    pub config: Vec<(String, Vec<&'static str>)>,
    pub outputs: [&'static str; 3],
}

/// The ports every detector group exposes.
pub fn detector_group_ports() -> DetectorGroupPorts {
    let mut config: Vec<(String, Vec<&'static str>)> = Vec::new();
    for stage in stages() {
        for port in stage.ports {
            if stage.id == ids::MASK_PREP_RUNS && FIXED_MASK_PORTS.contains(&port.name) {
                continue;
            }
            if stage.id == ids::DECODE && FIXED_DECODE_PORTS.contains(&port.name) {
                continue;
            }
            if stage.id == ids::QUADS_FROM_RUNS && FIXED_QUAD_PORTS.contains(&port.name) {
                continue;
            }
            match config.iter_mut().find(|(name, _)| name == port.name) {
                Some((_, feeds)) => feeds.push(stage.alias),
                None => config.push((port.name.to_owned(), vec![stage.alias])),
            }
        }
    }
    DetectorGroupPorts {
        config,
        outputs: ["detections", "rejected", "refined_corners"],
    }
}

/// Config ports of the tracked groups, in order: those of
/// [`TrackedGroupConfig`].
pub fn tracked_group_ports() -> Vec<String> {
    TrackedGroupConfig::FIELDS
        .iter()
        .map(|port| port.name.to_owned())
        .collect()
}

/// The `(alias, node_id)` pairs of a tracked detector pipeline, in pipeline
/// order.
pub fn tracked_group_stages() -> Vec<(&'static str, &'static str)> {
    vec![
        ("plan", ids::TRACK_PLAN),
        ("full_mask_prep", ids::MASK_PREP_RUNS),
        ("full_quads", ids::QUADS_FROM_RUNS),
        ("windows", ids::TRACK_WINDOWS),
        ("decode", ids::DECODE),
        ("validate", ids::VALIDATE),
        ("refine", ids::REFINE),
        ("fine_windows", ids::TRACK_FINE_WINDOWS),
        ("probation", ids::TRACK_PROBATION),
        ("loss", ids::TRACK_LOSS),
        ("same_frame_mask_prep", ids::MASK_PREP_RUNS),
        ("same_frame_quads", ids::QUADS_FROM_RUNS),
        ("second_windows", ids::TRACK_WINDOWS),
        ("second_decode", ids::DECODE),
        ("second_validate", ids::VALIDATE),
        ("second_refine", ids::REFINE),
        ("second_fine_windows", ids::TRACK_FINE_WINDOWS),
        ("coarse", ids::TRACK_COARSE),
        ("fine_band", ids::TRACK_FINE_BAND),
        ("update", ids::TRACK_UPDATE),
    ]
}

fn leak_slice<T>(items: Vec<T>) -> &'static [T] {
    Box::leak(items.into_boxed_slice())
}

fn leak_str(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

fn sp(stage: &'static str, port: &'static str) -> StagePort {
    StagePort { stage, port }
}

fn dictionary_str(dictionary: Dictionary) -> &'static str {
    match dictionary {
        Dictionary::Aruco4x4_50 => "aruco_4x4_50",
        Dictionary::AprilTag36h11 => "apriltag_36h11",
        other => leak_str(other.name()),
    }
}

const GROUP_INPUTS: &[PortDecl] = &[PortDecl::new(
    "frame",
    TypeRef::Key(TypeKey::new(FRAME_TYPE_KEY)),
)];

const GROUP_OUTPUTS: &[PortDecl] = &[
    PortDecl::new(
        "detections",
        TypeRef::Key(TypeKey::new(DETECTIONS_TYPE_KEY)),
    ),
    PortDecl::new(
        "rejected",
        TypeRef::Key(TypeKey::new(REJECTED_MARKERS_TYPE_KEY)),
    ),
    PortDecl::new(
        "refined_corners",
        TypeRef::Key(TypeKey::new(REFINED_CORNERS_TYPE_KEY)),
    ),
];

fn build_untracked_group(
    id: &'static str,
    summary: &'static str,
    dictionary: Dictionary,
) -> &'static NodeRecord {
    let dict = dictionary_str(dictionary);
    let stage_list = stages();
    let ports = detector_group_ports();

    let mut config_fields: Vec<PortDecl> = Vec::new();
    for (name, feeds) in &ports.config {
        let stage = stage_list
            .iter()
            .find(|s| s.alias == feeds[0])
            .expect("stage for config port");
        let mut port = stage
            .ports
            .iter()
            .find(|p| p.name == name)
            .expect("port decl")
            .clone();
        if port.name == "dictionary" {
            port.default = Some(Literal::Str(dict));
            port.label = "Tag family";
            port.rule.policy = Dictionary::CHOICES_POLICY;
        }
        // Each field carries its own limits and step (`PortDecl::rule`).
        config_fields.push(port);
    }

    let config_decl: &'static [ConfigDecl] = leak_slice(vec![ConfigDecl {
        name: "config",
        ty: TypeRef::Key(TypeKey::new("eidos:detectors.aruco_config")),
        fields: leak_slice(config_fields),
        // Assembled from the stages' fields: no config type of its own to check.
        self_check: daedalus_registry::self_check::nothing,
    }]);

    let group_stages: &'static [(&'static str, &'static str)] =
        leak_slice(stage_list.iter().map(|s| (s.alias, s.id)).collect());

    let connects: &'static [(StagePort, StagePort)] = leak_slice(vec![
        (sp("mask_prep", "runs"), sp("quads", "runs")),
        (sp("quads", "quads"), sp("decode", "quads")),
        (sp("decode", "detections"), sp("validate", "detections")),
        (sp("validate", "detections"), sp("refine", "detections")),
    ]);

    let mut inputs: Vec<(&'static str, &'static [StagePort])> = vec![(
        "frame",
        leak_slice(vec![
            sp("mask_prep", "frame"),
            sp("decode", "frame"),
            sp("validate", "frame"),
            sp("refine", "frame"),
        ]),
    )];
    for (name, feeds) in &ports.config {
        let port_name = leak_str(name.clone());
        let targets: Vec<StagePort> = feeds.iter().map(|alias| sp(alias, port_name)).collect();
        inputs.push((port_name, leak_slice(targets)));
    }

    let outputs: &'static [(&'static str, StagePort)] = leak_slice(vec![
        ("detections", sp("validate", "detections")),
        ("rejected", sp("validate", "rejected")),
        ("refined_corners", sp("refine", "refined_corners")),
    ]);

    let consts: &'static [(StagePort, Literal)] = leak_slice(vec![
        (sp("mask_prep", "preview"), Literal::Bool(false)),
        (sp("quads", "preview"), Literal::Bool(false)),
        (sp("decode", "preview"), Literal::Bool(false)),
        (sp("decode", "validate"), Literal::Bool(false)),
        (sp("decode", "dictionary"), Literal::Str(dict)),
        (sp("validate", "dictionary"), Literal::Str(dict)),
        (sp("quads", "min_side"), Literal::Int(0)),
    ]);

    let edge_policies: &'static [(StagePort, EdgePolicy)] =
        leak_slice(vec![(sp("mask_prep", "frame"), EdgePolicy::LatestOnly)]);

    let group_def: &'static GroupDef = Box::leak(Box::new(GroupDef {
        id,
        stages: group_stages,
        connects,
        edge_policies,
        inputs: leak_slice(inputs),
        outputs,
        consts,
        metadata: &[],
    }));

    let decl: &'static NodeDecl = Box::leak(Box::new(NodeDecl {
        id,
        at: SourceAt(concat!(file!(), ":", line!())),
        label: crate::palette::node_label(id),
        summary,
        description: summary,
        inputs: GROUP_INPUTS,
        outputs: GROUP_OUTPUTS,
        config: config_decl,
        fanin: &[],
        fire: Fire::All,
        reusable: false,
        shareable: false,
        conversion: None,
        group: Some(group_def),
        metrics: &[],
        provider: daedalus_registry::provider!(),
    }));

    Box::leak(Box::new(NodeRecord {
        decl,
        body: BodyRecord {
            backend: "group",
            at: SourceAt(concat!(file!(), ":", line!())),
            needs: &[],
            state: None,
            ports: &[],
            memory: &[],
            code: &NoCode,
            text: "",
        },
    }))
}

fn tracked_stage_ports(id: &str) -> Vec<&'static str> {
    match id {
        ids::TRACK_PLAN => TrackedGroupConfig::FIELDS.iter().map(|p| p.name).collect(),
        ids::MASK_PREP_RUNS => MaskPrepConfig::FIELDS.iter().map(|p| p.name).collect(),
        ids::QUADS_FROM_RUNS => QuadConfig::FIELDS.iter().map(|p| p.name).collect(),
        ids::TRACK_WINDOWS => MaskPrepConfig::FIELDS
            .iter()
            .chain(QuadConfig::FIELDS.iter())
            .map(|p| p.name)
            .collect(),
        ids::DECODE => DecodeConfig::FIELDS.iter().map(|p| p.name).collect(),
        ids::VALIDATE => ValidateConfig::FIELDS.iter().map(|p| p.name).collect(),
        ids::REFINE => RefineConfig::FIELDS.iter().map(|p| p.name).collect(),
        _ => Vec::new(),
    }
}

fn build_tracked_group(
    id: &'static str,
    summary: &'static str,
    dictionary: Dictionary,
) -> &'static NodeRecord {
    let dict = dictionary_str(dictionary);
    let stage_pairs = tracked_group_stages();

    let mut config_fields: Vec<PortDecl> = TrackedGroupConfig::FIELDS.to_vec();
    for field in &mut config_fields {
        if field.name == "dictionary" {
            field.default = Some(Literal::Str(dict));
            field.label = "Tag family";
            field.rule.policy = Dictionary::CHOICES_POLICY;
        }
    }
    let config_decl: &'static [ConfigDecl] = leak_slice(vec![ConfigDecl {
        name: "config",
        ty: TypeRef::Key(TrackedGroupConfig::KEY),
        fields: leak_slice(config_fields),
        self_check: TrackedGroupConfig::self_check,
    }]);

    let connects: &'static [(StagePort, StagePort)] = leak_slice(vec![
        // Full search.
        (sp("plan", "search_frame"), sp("full_mask_prep", "frame")),
        (sp("full_mask_prep", "runs"), sp("full_quads", "runs")),
        // Window search, or the full search's quads passed on.
        (sp("plan", "windows"), sp("windows", "windows")),
        (sp("full_quads", "quads"), sp("windows", "full_quads")),
        // inactive on next until Styx row progress (B2); never written
        (sp("plan", "sliced_quads"), sp("windows", "sliced_quads")),
        // the windows stage reads no track state on next (complete frames, B2)
        (sp("plan", "track"), sp("windows", "track")),
        // First pass decode / validate / refine.
        (sp("windows", "quads"), sp("decode", "quads")),
        (sp("decode", "detections"), sp("validate", "detections")),
        (sp("validate", "detections"), sp("refine", "detections")),
        // Second pass decode / validate / refine.
        (sp("second_windows", "quads"), sp("second_decode", "quads")),
        (
            sp("second_decode", "detections"),
            sp("second_validate", "detections"),
        ),
        (
            sp("second_validate", "detections"),
            sp("second_refine", "detections"),
        ),
        // Full-resolution fallback of first pass.
        (sp("plan", "track"), sp("fine_windows", "track")),
        (sp("plan", "windows"), sp("fine_windows", "windows")),
        (
            sp("validate", "detections"),
            sp("fine_windows", "detections"),
        ),
        (sp("validate", "rejected"), sp("fine_windows", "rejected")),
        (
            sp("refine", "refined_corners"),
            sp("fine_windows", "refined_corners"),
        ),
        (sp("plan", "full_frame"), sp("fine_windows", "full_frame")),
        // Full-resolution fallback of second pass.
        (sp("plan", "track"), sp("second_fine_windows", "track")),
        (
            sp("loss", "recovery_windows"),
            sp("second_fine_windows", "windows"),
        ),
        (
            sp("second_validate", "detections"),
            sp("second_fine_windows", "detections"),
        ),
        (
            sp("second_validate", "rejected"),
            sp("second_fine_windows", "rejected"),
        ),
        (
            sp("second_refine", "refined_corners"),
            sp("second_fine_windows", "refined_corners"),
        ),
        // Probation windows.
        (sp("plan", "probation"), sp("probation", "probation")),
        (sp("plan", "track"), sp("probation", "track")),
        (sp("plan", "full_frame"), sp("update", "full_frame")),
        (sp("validate", "rejected"), sp("update", "full_rejected")),
        (
            sp("probation", "detections"),
            sp("loss", "probation_detections"),
        ),
        (
            sp("probation", "refined_corners"),
            sp("loss", "probation_refined_corners"),
        ),
        // Loss: second pass, recovery windows or same-frame full search.
        (sp("plan", "track"), sp("loss", "track")),
        (sp("plan", "windows"), sp("loss", "windows")),
        (sp("fine_windows", "detections"), sp("loss", "detections")),
        (
            sp("fine_windows", "refined_corners"),
            sp("loss", "refined_corners"),
        ),
        (
            sp("loss", "full_frame"),
            sp("same_frame_mask_prep", "frame"),
        ),
        (
            sp("same_frame_mask_prep", "runs"),
            sp("same_frame_quads", "runs"),
        ),
        (sp("loss", "second_frame"), sp("second_windows", "frame")),
        (
            sp("loss", "recovery_windows"),
            sp("second_windows", "windows"),
        ),
        (
            sp("same_frame_quads", "quads"),
            sp("second_windows", "full_quads"),
        ),
        // Coarse pass.
        (sp("plan", "track"), sp("coarse", "track")),
        (sp("plan", "coarse_windows"), sp("coarse", "windows")),
        (sp("loss", "second_pass"), sp("coarse", "second_pass")),
        (sp("fine_windows", "detections"), sp("coarse", "detections")),
        (
            sp("fine_windows", "refined_corners"),
            sp("coarse", "refined_corners"),
        ),
        (
            sp("probation", "detections"),
            sp("coarse", "probation_detections"),
        ),
        (
            sp("probation", "refined_corners"),
            sp("coarse", "probation_refined_corners"),
        ),
        // Full-resolution band.
        (sp("plan", "track"), sp("fine_band", "track")),
        (sp("plan", "band_windows"), sp("fine_band", "windows")),
        (sp("loss", "second_pass"), sp("fine_band", "second_pass")),
        // Update.
        (sp("plan", "track"), sp("update", "track")),
        (sp("fine_windows", "detections"), sp("update", "detections")),
        (sp("fine_windows", "rejected"), sp("update", "rejected")),
        (
            sp("fine_windows", "refined_corners"),
            sp("update", "refined_corners"),
        ),
        (sp("second_windows", "quads"), sp("update", "second_quads")),
        (
            sp("second_fine_windows", "detections"),
            sp("update", "second_detections"),
        ),
        (
            sp("second_fine_windows", "rejected"),
            sp("update", "second_rejected"),
        ),
        (
            sp("second_fine_windows", "refined_corners"),
            sp("update", "second_refined_corners"),
        ),
        (
            sp("probation", "detections"),
            sp("update", "probation_detections"),
        ),
        (
            sp("probation", "rejected"),
            sp("update", "probation_rejected"),
        ),
        (
            sp("probation", "refined_corners"),
            sp("update", "probation_refined_corners"),
        ),
        (
            sp("coarse", "detections"),
            sp("update", "coarse_detections"),
        ),
        (sp("coarse", "rejected"), sp("update", "coarse_rejected")),
        (
            sp("coarse", "refined_corners"),
            sp("update", "coarse_refined_corners"),
        ),
        (
            sp("fine_band", "detections"),
            sp("update", "band_detections"),
        ),
        (sp("fine_band", "rejected"), sp("update", "band_rejected")),
        (
            sp("fine_band", "refined_corners"),
            sp("update", "band_refined_corners"),
        ),
    ]);

    let mut inputs: Vec<(&'static str, &'static [StagePort])> = vec![(
        "frame",
        leak_slice(vec![
            sp("plan", "frame"),
            sp("windows", "frame"),
            sp("decode", "frame"),
            sp("validate", "frame"),
            sp("refine", "frame"),
            sp("second_decode", "frame"),
            sp("second_validate", "frame"),
            sp("second_refine", "frame"),
            sp("fine_windows", "frame"),
            sp("second_fine_windows", "frame"),
            sp("probation", "frame"),
            sp("loss", "frame"),
            sp("coarse", "frame"),
            sp("fine_band", "frame"),
        ]),
    )];
    for port in TrackedGroupConfig::FIELDS {
        let mut targets = Vec::new();
        for &(alias, stage_id) in &stage_pairs {
            if tracked_stage_ports(stage_id).contains(&port.name) {
                targets.push(sp(alias, port.name));
            }
        }
        inputs.push((port.name, leak_slice(targets)));
    }

    let outputs: &'static [(&'static str, StagePort)] = leak_slice(vec![
        ("detections", sp("update", "detections")),
        ("rejected", sp("update", "rejected")),
        ("refined_corners", sp("update", "refined_corners")),
    ]);

    let min_side = Literal::Int(i64::from(LEVEL_MIN_COMPONENT_SIDE));
    let consts: &'static [(StagePort, Literal)] = leak_slice(vec![
        (sp("plan", "dictionary"), Literal::Str(dict)),
        (sp("full_quads", "min_side"), min_side),
        (sp("windows", "min_side"), min_side),
        (sp("decode", "validate"), Literal::Bool(false)),
        (sp("decode", "dictionary"), Literal::Str(dict)),
        (sp("validate", "dictionary"), Literal::Str(dict)),
        (sp("same_frame_quads", "min_side"), min_side),
        (sp("second_windows", "min_side"), min_side),
        (sp("second_decode", "validate"), Literal::Bool(false)),
        (sp("second_decode", "dictionary"), Literal::Str(dict)),
        (sp("second_validate", "dictionary"), Literal::Str(dict)),
    ]);

    let per_tick_targets = [
        // plan.windows -> all three readers
        sp("windows", "windows"),
        sp("fine_windows", "windows"),
        sp("loss", "windows"),
        // plan.full_frame -> both readers
        sp("fine_windows", "full_frame"),
        sp("update", "full_frame"),
        // loss.recovery_windows -> both readers
        sp("second_windows", "windows"),
        sp("second_fine_windows", "windows"),
        // second_windows.quads -> both readers
        sp("second_decode", "quads"),
        sp("update", "second_quads"),
        // second_validate.detections -> both readers
        sp("second_refine", "detections"),
        sp("second_fine_windows", "detections"),
    ];
    let latest_only_frame_stages = [
        "plan",
        "windows",
        "fine_windows",
        "second_decode",
        "second_validate",
        "second_refine",
        "second_fine_windows",
        "probation",
        "loss",
        "coarse",
        "fine_band",
    ];
    let edge_policies: &'static [(StagePort, EdgePolicy)] = leak_slice(
        connects
            .iter()
            .map(|&(_, to)| {
                let policy = if per_tick_targets.contains(&to) {
                    EdgePolicy::PerTick
                } else {
                    EdgePolicy::LatestOnly
                };
                (to, policy)
            })
            .chain(
                latest_only_frame_stages
                    .into_iter()
                    .map(|stage| (sp(stage, "frame"), EdgePolicy::LatestOnly)),
            )
            .collect(),
    );

    let group_def: &'static GroupDef = Box::leak(Box::new(GroupDef {
        id,
        stages: leak_slice(stage_pairs),
        connects,
        edge_policies,
        inputs: leak_slice(inputs),
        outputs,
        consts,
        metadata: &[],
    }));

    let decl: &'static NodeDecl = Box::leak(Box::new(NodeDecl {
        id,
        at: SourceAt(concat!(file!(), ":", line!())),
        label: crate::palette::node_label(id),
        summary,
        description: summary,
        inputs: GROUP_INPUTS,
        outputs: GROUP_OUTPUTS,
        config: config_decl,
        fanin: &[],
        fire: Fire::All,
        reusable: false,
        shareable: false,
        conversion: None,
        group: Some(group_def),
        metrics: &[],
        provider: daedalus_registry::provider!(),
    }));

    Box::leak(Box::new(NodeRecord {
        decl,
        body: BodyRecord {
            backend: "group",
            at: SourceAt(concat!(file!(), ":", line!())),
            needs: &[],
            state: None,
            ports: &[],
            memory: &[],
            code: &NoCode,
            text: "",
        },
    }))
}

pub(crate) fn detector_group_records() -> &'static [&'static NodeRecord; 4] {
    static RECORDS: OnceLock<[&'static NodeRecord; 4]> = OnceLock::new();
    RECORDS.get_or_init(|| {
        [
            build_untracked_group(
                ARUCO_DETECTOR_GROUP_ID,
                "Full ArUco detector pipeline: mask prep, quads, decode, validate, refine.",
                Dictionary::Aruco4x4_50,
            ),
            build_untracked_group(
                APRILTAG_DETECTOR_GROUP_ID,
                "Full AprilTag detector pipeline: mask prep, quads, decode, validate, refine.",
                Dictionary::AprilTag36h11,
            ),
            build_tracked_group(
                ARUCO_TRACKED_DETECTOR_GROUP_ID,
                "Tracked ArUco detector pipeline with full-frame and window passes.",
                Dictionary::Aruco4x4_50,
            ),
            build_tracked_group(
                APRILTAG_TRACKED_DETECTOR_GROUP_ID,
                "Tracked AprilTag detector pipeline with full-frame and window passes.",
                Dictionary::AprilTag36h11,
            ),
        ]
    })
}

/// Registers [`ARUCO_DETECTOR_GROUP_ID`], [`APRILTAG_DETECTOR_GROUP_ID`],
/// [`ARUCO_TRACKED_DETECTOR_GROUP_ID`], and [`APRILTAG_TRACKED_DETECTOR_GROUP_ID`].
pub fn register_detector_groups(registry: &mut Registry) -> Result<(), RegError> {
    for record in detector_group_records() {
        registry.register(record)?;
    }
    Ok(())
}
