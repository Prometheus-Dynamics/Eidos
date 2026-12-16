//! Ready-made graphs.
//!
//! [`detector_graph`] wires the ArUco/AprilTag stage nodes for one frame
//! input; [`detector_group_graph`] builds the same default detector chain.
//! [`tracked_detector_group_graph`] is the tracked variant (full search every
//! N frames, windows around tracked tags in between), and
//! [`detector_group_graph_for`] picks either by [`SearchMode`], so a host
//! chooses between full and tracked graphs with one value; both have the
//! same host ports. [`detector_document`], [`detector_group_document`] and
//! [`detector_group_document_for`] wrap them as [`GraphDoc`]s ready to store,
//! edit, and plan with `daedalus::prelude::plan`.
//!
//! Host ports are the same in every template (see [`ports`]): a `frame`
//! input and the outputs `detections`, `rejected`, `refined_corners` and,
//! with the optional pose tails, `poses` and `pose_solutions` (tag pose) and
//! `multi_tag_pose` (camera pose from known tags). The pose tails read the
//! camera ([`CameraInput`]) and, for the multi-tag pose, the camera's
//! extrinsics, as graph constants or from the held host inputs `camera` and
//! `extrinsics`.
//!
//! [`TrackedDetectorTemplate`] also takes the mapper tails: the live mapper
//! (`mapping.live_map`, with [`TrackedDetectorTemplate::with_live_map`]) on
//! the tracked tags, and the dense reconstruction (`dense.map`, with
//! [`TrackedDetectorTemplate::with_dense_map`]) on the live mapper's pose.
//! Their outputs are the `map_*` and `dense_*` ports of [`ports`].

use std::collections::BTreeMap;

use daedalus::host::HostValue;
use daedalus::layers::graph::{
    EdgeDoc, EdgePolicyDoc, GraphBody, GraphDoc, HostInputPolicy, Lit, LitField, NodeDoc,
    NodeKindDoc, PortRefDoc, Requirement,
};
use daedalus_types::Typed;
use eidos_detectors::aruco::LEVEL_MIN_COMPONENT_SIDE;

use crate::aruco::{
    CalibrationUncertainty, Dictionary, LossSearch, MultiTagPoseConfig, PoseConfig, ids,
};
use crate::backend::ComputeBackend;
use crate::dense::{
    DENSE_DEPTH_TYPE_KEY, DENSE_MESH_CHUNKS_TYPE_KEY, DENSE_STATUS_TYPE_KEY, DENSE_TIMING_TYPE_KEY,
    DENSE_TRANSFORMS_TYPE_KEY, DenseConfig,
};
use crate::mapping::{
    LensSetting, MAP_DELTA_LOG_TYPE_KEY, MAP_DELTA_TYPE_KEY, MAP_POSE_TYPE_KEY,
    MAP_SNAPSHOT_TYPE_KEY, MAP_TIMING_TYPE_KEY, MAP_TRAJECTORY_TYPE_KEY, MappingConfig,
};
use crate::types::{
    CameraCalibration, CameraExtrinsics, DETECTIONS_TYPE_KEY, FRAME_TYPE_KEY, KnownTagPoses,
    MULTI_TAG_POSE_TYPE_KEY, REFINED_CORNERS_TYPE_KEY, REJECTED_MARKERS_TYPE_KEY,
    TAG_POSE_SOLUTIONS_TYPE_KEY, TAG_POSES_TYPE_KEY,
};

/// Host port names of the templates.
pub mod ports {
    /// Input: the frame.
    pub const FRAME: &str = "frame";
    /// Output: validated detections (`eidos:detections`).
    pub const DETECTIONS: &str = "detections";
    /// Output: rejected markers (`eidos:rejected_markers`); only with a
    /// separate validation stage.
    pub const REJECTED: &str = "rejected";
    /// Output: refined corners (`eidos:refined_corners`).
    pub const REFINED_CORNERS: &str = "refined_corners";
    /// Output: tag poses (`eidos:tag_poses`); only with a pose stage.
    pub const POSES: &str = "poses";
    /// Output: full tag pose solutions (`eidos:tag_pose_solutions`); only
    /// with a pose stage.
    pub const POSE_SOLUTIONS: &str = "pose_solutions";
    /// Output: the camera (and rig) pose in the reference frame of the
    /// known tags (`eidos:multi_tag_pose`); only with a multi-tag pose
    /// stage.
    pub const MULTI_TAG_POSE: &str = "multi_tag_pose";
    /// Input: the camera (`eidos:camera_calibration`), held; only with a
    /// [`super::StructuredInput::GraphInput`] camera.
    pub const CAMERA: &str = "camera";
    /// Input: the camera's extrinsics (`eidos:camera_extrinsics`), held;
    /// only with [`super::StructuredInput::GraphInput`] extrinsics.
    pub const EXTRINSICS: &str = "extrinsics";
    /// Input: the known tag layout (`eidos:known_tag_poses`), held; only with
    /// [`super::StructuredInput::GraphInput`] layout on the live mapper.
    pub const LAYOUT: &str = "layout";
    /// Output: the live mapper's camera pose (`eidos:map_pose`); only with
    /// the live mapper.
    pub const MAP_POSE: &str = "map_pose";
    /// Output: the live mapper's map delta (`eidos:map_delta`); only with
    /// [`super::LiveMapTemplate::delta_outputs`].
    pub const MAP_DELTA: &str = "map_delta";
    /// Output: the live mapper's rate-limited map snapshot
    /// (`eidos:map_snapshot`); only with the live mapper.
    pub const MAP_SNAPSHOT: &str = "map_snapshot";
    /// Output: the live mapper's per-tick timing (`eidos:map_timing`); only
    /// with the live mapper.
    pub const MAP_TIMING: &str = "map_timing";
    /// Output: the live mapper's delta log (`eidos:map_delta_log`); only
    /// with [`super::LiveMapTemplate::delta_outputs`].
    pub const MAP_DELTA_LOG: &str = "map_delta_log";
    /// Output: the live mapper's trajectory stream (`eidos:map_trajectory`):
    /// the newly mapped poses and the corrections of earlier ones, over the
    /// last ticks; only with the live mapper.
    pub const MAP_TRAJECTORY: &str = "map_trajectory";
    /// Output: the dense reconstruction's per-tick timing
    /// (`eidos:dense_timing`); only with the dense reconstruction.
    pub const DENSE_TIMING: &str = "dense_timing";
    /// Output: the dense depth preview (`eidos:dense_depth`); only with
    /// [`super::DenseMapTemplate::depth_output`].
    pub const DENSE_DEPTH: &str = "dense_depth";
    /// Output: the dense reconstruction's submap mesh chunks
    /// (`eidos:dense_mesh_chunks`); only with the dense reconstruction.
    pub const DENSE_MESH_CHUNK: &str = "dense_mesh_chunk";
    /// Output: the dense reconstruction's submap transforms
    /// (`eidos:dense_transforms`); only with the dense reconstruction.
    pub const DENSE_TRANSFORMS: &str = "dense_transforms";
    /// Output: the dense reconstruction's status (`eidos:dense_status`);
    /// only with the dense reconstruction.
    pub const DENSE_STATUS: &str = "dense_status";
    /// Input: a calibration solve (`int`, held): a new value starts one.
    pub const SOLVE: &str = "solve";
    /// Input: a calibration capture (`int`, held): a new value keeps the
    /// frame's keepable views.
    pub const CAPTURE: &str = "capture";
    /// Input: a calibration reset (`int`, held): a new value drops every view.
    pub const RESET: &str = "reset";
    /// Input: calibration views to drop (`eidos:calibration_view_ids`,
    /// consume: each feed is read once).
    pub const DROP_VIEWS: &str = "drop_views";
    /// Input: a kept calibration view's id (`int`, consume: each feed is one
    /// request); its corners come out as [`VIEW_JSON`].
    pub const VIEW_ID: &str = "view_id";
    /// Output: the requested calibration view's detected and reprojected
    /// corners, JSON text (`str`), on the tick of a [`VIEW_ID`] feed.
    pub const VIEW_JSON: &str = "view_json";
    /// Output: the calibration's per-frame state, JSON text (`str`).
    pub const FRAME_JSON: &str = "frame_json";
    /// Output: a finished calibration solve's report and calibration, JSON
    /// text (`str`).
    pub const RESULT_JSON: &str = "result_json";
    /// Output: the calibration preview frame (`styx:frame`); only with
    /// [`super::CalibrationTemplate::preview`].
    pub const PREVIEW: &str = "preview";
}

mod calibration;
pub use calibration::{CalibrationTemplate, calibration_document, calibration_graph};

/// Why a template could not be built.
#[derive(Debug, thiserror::Error)]
pub enum TemplateError {
    #[error("the dense map takes its pose from the live map: set a live map too")]
    DenseWithoutLiveMap,
}

/// How the foreground travels from mask prep to the quad search.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MaskRoute {
    /// A byte mask (`aruco.mask_prep`, `aruco.quads`).
    Mask,
    /// Foreground runs (`aruco.mask_prep_runs`, `aruco.quads_from_runs`):
    /// the same quads without writing a mask.
    #[default]
    Runs,
}

/// Where a structured pose input comes from.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum StructuredInput<T> {
    /// Not given: the pose nodes see none (no camera is `uncalibrated`; no
    /// extrinsics, no rig pose).
    #[default]
    None,
    /// A graph constant.
    Constant(T),
    /// A held host input ([`ports::CAMERA`] or [`ports::EXTRINSICS`]): the
    /// host pushes the value once (and again when it changes) and every
    /// frame sees the last one.
    GraphInput,
}

/// The camera of the pose tails.
pub type CameraInput = StructuredInput<CameraCalibration>;

/// The multi-tag pose tail of a detector graph: the node's parameters, the
/// known tag poses it solves against (a graph constant) and the camera's
/// extrinsics.
#[derive(Clone, Debug, PartialEq)]
pub struct MultiTagPoseTemplate {
    pub config: MultiTagPoseConfig,
    pub known_tags: KnownTagPoses,
    pub extrinsics: StructuredInput<CameraExtrinsics>,
}

/// Shape of a detector graph.
#[derive(Clone, Debug, PartialEq)]
pub struct DetectorTemplate {
    /// The family of the tags to detect.
    pub dictionary: Dictionary,
    pub route: MaskRoute,
    /// Pyramid level of mask prep and the quad search (see
    /// `MaskPrepConfig::pyramid_level`).
    pub pyramid_level: u8,
    /// Validate in an `aruco.validate` node (decode validation off) rather
    /// than in the decoder; adds the `rejected` output.
    pub validate_stage: bool,
    /// Add the `aruco.refine` stage and the `refined_corners` output.
    pub refine: bool,
    /// Add the `aruco.pose` stage, with these parameters, and the `poses`
    /// and `pose_solutions` outputs.
    pub pose: Option<PoseConfig>,
    /// Add the `aruco.multi_tag_pose` stage, with these parameters and
    /// known tags, and the `multi_tag_pose` output.
    pub multi_tag_pose: Option<MultiTagPoseTemplate>,
    /// The camera of the pose stages.
    pub camera: CameraInput,
}

impl Default for DetectorTemplate {
    fn default() -> Self {
        Self::aruco(Dictionary::Aruco4x4_50)
    }
}

impl DetectorTemplate {
    /// The full chain for `dictionary` without pose: runs route on the
    /// half-size level, a separate validation stage and refinement.
    pub fn aruco(dictionary: Dictionary) -> Self {
        Self {
            dictionary,
            route: MaskRoute::Runs,
            pyramid_level: 1,
            validate_stage: true,
            refine: true,
            pose: None,
            multi_tag_pose: None,
            camera: CameraInput::None,
        }
    }

    /// [`Self::aruco`] with AprilTag 36h11.
    pub fn apriltag() -> Self {
        Self::aruco(Dictionary::AprilTag36h11)
    }
}

/// Converts a [`HostValue`] into a graph document [`Lit`].
fn host_value_to_lit(value: HostValue) -> Lit {
    match value {
        HostValue::Unit => Lit::Unit,
        HostValue::Bool(v) => Lit::Bool(v),
        HostValue::Int(v) => Lit::Int(v),
        HostValue::Float(v) => Lit::Float(v),
        HostValue::Text(s) => Lit::Str(s),
        HostValue::List(items) => Lit::List(items.into_iter().map(host_value_to_lit).collect()),
        HostValue::Struct(fields) => Lit::Struct(
            fields
                .into_iter()
                .map(|(name, value)| LitField {
                    name,
                    value: host_value_to_lit(value),
                })
                .collect(),
        ),
    }
}

trait ToLit {
    fn to_lit(&self) -> Lit;
}

impl ToLit for bool {
    fn to_lit(&self) -> Lit {
        Lit::Bool(*self)
    }
}
impl ToLit for u8 {
    fn to_lit(&self) -> Lit {
        Lit::Int(i64::from(*self))
    }
}
impl ToLit for i16 {
    fn to_lit(&self) -> Lit {
        Lit::Int(i64::from(*self))
    }
}
impl ToLit for u32 {
    fn to_lit(&self) -> Lit {
        Lit::Int(i64::from(*self))
    }
}
impl ToLit for usize {
    fn to_lit(&self) -> Lit {
        Lit::Int(*self as i64)
    }
}
impl ToLit for f32 {
    fn to_lit(&self) -> Lit {
        Lit::Float(f64::from(*self))
    }
}
impl ToLit for f64 {
    fn to_lit(&self) -> Lit {
        Lit::Float(*self)
    }
}
impl ToLit for Dictionary {
    fn to_lit(&self) -> Lit {
        Lit::Str(self.name())
    }
}
impl ToLit for LossSearch {
    fn to_lit(&self) -> Lit {
        let name = match self {
            Self::Off => "off",
            Self::NextFrame => "next_frame",
            Self::SameFrame => "same_frame",
            Self::Recover => "recover",
        };
        Lit::Str(name.to_owned())
    }
}
impl ToLit for CalibrationUncertainty {
    fn to_lit(&self) -> Lit {
        let name = match self {
            Self::FromCalibration => "from_calibration",
            Self::Estimated => "estimated",
            Self::Known => "known",
            Self::Custom => "custom",
        };
        Lit::Str(name.to_owned())
    }
}
impl ToLit for LensSetting {
    fn to_lit(&self) -> Lit {
        let name = match self {
            Self::Auto => "auto",
            Self::Pinhole => "pinhole",
            Self::Fisheye => "fisheye",
        };
        Lit::Str(name.to_owned())
    }
}
impl ToLit for ComputeBackend {
    fn to_lit(&self) -> Lit {
        let name = match self {
            Self::Auto => "auto",
            Self::Cpu => "cpu",
            Self::Gpu => "gpu",
        };
        Lit::Str(name.to_owned())
    }
}
impl ToLit for CameraCalibration {
    fn to_lit(&self) -> Lit {
        host_value_to_lit(self.to_host_value())
    }
}
impl ToLit for CameraExtrinsics {
    fn to_lit(&self) -> Lit {
        host_value_to_lit(self.to_host_value())
    }
}
impl ToLit for KnownTagPoses {
    fn to_lit(&self) -> Lit {
        host_value_to_lit(self.to_host_value())
    }
}

/// Minimal `GraphBody` builder with node 0 as the `HostBridge`.
struct Builder {
    nodes: Vec<NodeDoc>,
    edges: Vec<EdgeDoc>,
    by_alias: BTreeMap<String, u32>,
}

impl Builder {
    fn new() -> Self {
        let mut bridge = NodeDoc::new("host");
        bridge.kind = NodeKindDoc::HostBridge;
        bridge.label = Some("host".to_owned());
        Self {
            nodes: vec![bridge],
            edges: Vec::new(),
            by_alias: BTreeMap::new(),
        }
    }

    fn host_input(&mut self, name: &str, type_key: &str, held: bool) {
        let bridge = &mut self.nodes[0];
        bridge
            .port_types
            .entry(name.to_owned())
            .or_insert_with(|| type_key.to_owned());
        if held {
            bridge
                .host_inputs
                .insert(name.to_owned(), HostInputPolicy::Held);
        }
    }

    fn add_node(&mut self, id: &str, alias: &str) -> u32 {
        let idx = self.nodes.len() as u32;
        let mut node = NodeDoc::new(id);
        node.label = Some(alias.to_owned());
        self.nodes.push(node);
        self.by_alias.insert(alias.to_owned(), idx);
        idx
    }

    fn idx(&self, alias: &str) -> u32 {
        self.by_alias[alias]
    }

    fn set_const(&mut self, alias: &str, port: &str, value: Lit) {
        let idx = self.idx(alias) as usize;
        self.nodes[idx].consts.insert(port.to_owned(), value);
    }

    fn set_config(&mut self, alias: &str, field: &str, value: Lit) {
        let idx = self.idx(alias) as usize;
        let entry = self.nodes[idx]
            .consts
            .entry("config".to_owned())
            .or_insert_with(|| Lit::Struct(Vec::new()));
        if let Lit::Struct(fields) = entry {
            if let Some(existing) = fields.iter_mut().find(|f| f.name == field) {
                existing.value = value;
            } else {
                fields.push(LitField {
                    name: field.to_owned(),
                    value,
                });
            }
        }
    }

    fn edge_with_policy(
        &mut self,
        from: u32,
        from_port: &str,
        to: u32,
        to_port: &str,
        policy: EdgePolicyDoc,
    ) {
        self.edges.push(EdgeDoc {
            from: PortRefDoc {
                node: from,
                port: from_port.to_owned(),
            },
            to: PortRefDoc {
                node: to,
                port: to_port.to_owned(),
            },
            policy,
        });
    }

    fn edge(&mut self, from: u32, from_port: &str, to: u32, to_port: &str) {
        self.edge_with_policy(from, from_port, to, to_port, EdgePolicyDoc::LatestOnly);
    }

    fn connect(&mut self, from_alias: &str, from_port: &str, to_alias: &str, to_port: &str) {
        let from = self.idx(from_alias);
        let to = self.idx(to_alias);
        self.edge(from, from_port, to, to_port);
    }

    fn connect_per_tick(
        &mut self,
        from_alias: &str,
        from_port: &str,
        to_alias: &str,
        to_port: &str,
    ) {
        let from = self.idx(from_alias);
        let to = self.idx(to_alias);
        self.edge_with_policy(from, from_port, to, to_port, EdgePolicyDoc::PerTick);
    }

    #[allow(clippy::wrong_self_convention)]
    fn from_host(&mut self, host_port: &str, to_alias: &str, to_port: &str) {
        let to = self.idx(to_alias);
        self.edge(0, host_port, to, to_port);
    }

    #[allow(clippy::wrong_self_convention)]
    fn to_host(&mut self, from_alias: &str, from_port: &str, host_port: &str, type_key: &str) {
        self.nodes[0]
            .port_types
            .entry(host_port.to_owned())
            .or_insert_with(|| type_key.to_owned());
        let from = self.idx(from_alias);
        self.edge(from, from_port, 0, host_port);
    }

    fn build(self) -> GraphBody {
        GraphBody {
            nodes: self.nodes,
            edges: self.edges,
            groups: Vec::new(),
        }
    }
}

fn set_pose_config(b: &mut Builder, alias: &str, cfg: &PoseConfig) {
    b.set_config(alias, "tag_size_m", cfg.tag_size_m.to_lit());
    b.set_config(alias, "refine_iterations", cfg.refine_iterations.to_lit());
    b.set_config(
        alias,
        "calibration_uncertainty",
        cfg.calibration_uncertainty.to_lit(),
    );
    b.set_config(alias, "focal_sigma_px", cfg.focal_sigma_px.to_lit());
    b.set_config(alias, "principal_sigma_px", cfg.principal_sigma_px.to_lit());
    b.set_config(alias, "distortion_sigma", cfg.distortion_sigma.to_lit());
}

fn set_multi_tag_pose_config(b: &mut Builder, alias: &str, cfg: &MultiTagPoseConfig) {
    b.set_config(
        alias,
        "calibration_uncertainty",
        cfg.calibration_uncertainty.to_lit(),
    );
    b.set_config(alias, "focal_sigma_px", cfg.focal_sigma_px.to_lit());
    b.set_config(alias, "principal_sigma_px", cfg.principal_sigma_px.to_lit());
    b.set_config(alias, "distortion_sigma", cfg.distortion_sigma.to_lit());
    b.set_config(alias, "mirror_odds", cfg.mirror_odds.to_lit());
    b.set_config(alias, "rig_level", cfg.rig_level.to_lit());
    b.set_config(alias, "rig_tilt_sigma_deg", cfg.rig_tilt_sigma_deg.to_lit());
}

fn set_mapping_config(b: &mut Builder, alias: &str, cfg: &MappingConfig) {
    b.set_config(alias, "tag_size_m", cfg.tag_size_m.to_lit());
    b.set_config(alias, "dictionary", cfg.dictionary.to_lit());
    b.set_config(alias, "target_tracks", cfg.target_tracks.to_lit());
    b.set_config(alias, "snapshot_hz", cfg.snapshot_hz.to_lit());
    b.set_config(alias, "lens_model", cfg.lens_model.to_lit());
    b.set_config(
        alias,
        "delta_log_max_count",
        cfg.delta_log_max_count.to_lit(),
    );
    b.set_config(
        alias,
        "delta_log_max_bytes",
        cfg.delta_log_max_bytes.to_lit(),
    );
    b.set_config(alias, "online_calibration", cfg.online_calibration.to_lit());
}

fn set_dense_config(b: &mut Builder, alias: &str, cfg: &DenseConfig) {
    b.set_config(alias, "key_every", cfg.key_every.to_lit());
    b.set_config(alias, "voxel_m", cfg.voxel_m.to_lit());
    b.set_config(alias, "min_depth_m", cfg.min_depth_m.to_lit());
    b.set_config(alias, "max_depth_m", cfg.max_depth_m.to_lit());
    b.set_config(alias, "planes", cfg.planes.to_lit());
    b.set_config(alias, "sweep_up", cfg.sweep_up.to_lit());
    b.set_config(alias, "sweep_opposite", cfg.sweep_opposite.to_lit());
    b.set_config(alias, "mesh_hz", cfg.mesh_hz.to_lit());
    b.set_config(alias, "depth_hz", cfg.depth_hz.to_lit());
    b.set_config(alias, "budget_ms", cfg.budget_ms.to_lit());
    b.set_config(alias, "budget_steps", cfg.budget_steps.to_lit());
    b.set_config(alias, "end_frame", cfg.end_frame.to_lit());
    b.set_config(alias, "backend", cfg.backend.to_lit());
    b.set_config(alias, "gpu_auto_off", cfg.gpu_auto_off.to_lit());
}

fn host_input<T: Typed + ToLit>(
    b: &mut Builder,
    alias: &str,
    node_name: &str,
    host_name: &str,
    input: &StructuredInput<T>,
) {
    match input {
        StructuredInput::None => {}
        StructuredInput::Constant(value) => {
            b.set_const(alias, node_name, value.to_lit());
        }
        StructuredInput::GraphInput => {
            b.host_input(host_name, T::KEY.as_str(), true);
            b.from_host(host_name, alias, node_name);
        }
    }
}

fn pose_tails(
    b: &mut Builder,
    det_alias: &str,
    det_port: &str,
    refined: Option<(&str, &str)>,
    pose: Option<&PoseConfig>,
    multi_tag_pose: Option<&MultiTagPoseTemplate>,
    camera: &CameraInput,
) {
    if let Some(pose) = pose {
        b.add_node(ids::POSE, "pose");
        b.connect(det_alias, det_port, "pose", "detections");
        b.to_host("pose", "poses", ports::POSES, TAG_POSES_TYPE_KEY);
        b.to_host(
            "pose",
            "solutions",
            ports::POSE_SOLUTIONS,
            TAG_POSE_SOLUTIONS_TYPE_KEY,
        );
        if let Some((ref_alias, ref_port)) = refined {
            b.connect(ref_alias, ref_port, "pose", "refined_corners");
        }
        set_pose_config(b, "pose", pose);
        host_input(b, "pose", ports::CAMERA, ports::CAMERA, camera);
    }
    if let Some(multi) = multi_tag_pose {
        b.add_node(ids::MULTI_TAG_POSE, "multi_tag_pose");
        b.connect(det_alias, det_port, "multi_tag_pose", "detections");
        b.to_host(
            "multi_tag_pose",
            "camera_pose",
            ports::MULTI_TAG_POSE,
            MULTI_TAG_POSE_TYPE_KEY,
        );
        if let Some((ref_alias, ref_port)) = refined {
            b.connect(ref_alias, ref_port, "multi_tag_pose", "refined_corners");
        }
        b.set_const("multi_tag_pose", "known_tags", multi.known_tags.to_lit());
        set_multi_tag_pose_config(b, "multi_tag_pose", &multi.config);
        host_input(b, "multi_tag_pose", ports::CAMERA, ports::CAMERA, camera);
        host_input(
            b,
            "multi_tag_pose",
            ports::EXTRINSICS,
            ports::EXTRINSICS,
            &multi.extrinsics,
        );
    }
}

/// The stage nodes wired for `template`.
pub fn detector_graph(template: &DetectorTemplate) -> Result<GraphBody, TemplateError> {
    let (prep_id, quads_id, prep_out, quads_in) = match template.route {
        MaskRoute::Mask => (ids::MASK_PREP, ids::QUADS, "mask", "mask"),
        MaskRoute::Runs => (ids::MASK_PREP_RUNS, ids::QUADS_FROM_RUNS, "runs", "runs"),
    };
    let mut b = Builder::new();
    b.host_input(ports::FRAME, FRAME_TYPE_KEY, false);
    b.add_node(prep_id, "mask_prep");
    b.add_node(quads_id, "quads");
    b.add_node(ids::DECODE, "decode");
    b.from_host(ports::FRAME, "mask_prep", "frame");
    b.connect("mask_prep", prep_out, "quads", quads_in);
    b.from_host(ports::FRAME, "decode", "frame");
    b.connect("quads", "quads", "decode", "quads");

    b.set_config(
        "mask_prep",
        "pyramid_level",
        template.pyramid_level.to_lit(),
    );
    b.set_config("decode", "dictionary", template.dictionary.to_lit());
    b.set_config("decode", "validate", (!template.validate_stage).to_lit());

    let mut det_alias = "decode";
    if template.validate_stage {
        b.add_node(ids::VALIDATE, "validate");
        b.from_host(ports::FRAME, "validate", "frame");
        b.connect("decode", "detections", "validate", "detections");
        b.to_host(
            "validate",
            "rejected",
            ports::REJECTED,
            REJECTED_MARKERS_TYPE_KEY,
        );
        b.set_config("validate", "dictionary", template.dictionary.to_lit());
        det_alias = "validate";
    }
    b.to_host(
        det_alias,
        "detections",
        ports::DETECTIONS,
        DETECTIONS_TYPE_KEY,
    );
    if template.refine {
        b.add_node(ids::REFINE, "refine");
        b.from_host(ports::FRAME, "refine", "frame");
        b.connect(det_alias, "detections", "refine", "detections");
        b.to_host(
            "refine",
            "refined_corners",
            ports::REFINED_CORNERS,
            REFINED_CORNERS_TYPE_KEY,
        );
    }
    let refined = template.refine.then_some(("refine", "refined_corners"));
    // The pose tails read the refine node's detections (the validation's,
    // carrying the refined corners), so they hold the refined corners even
    // without the `refined_corners` wire.
    let pose_detections = if template.refine { "refine" } else { det_alias };
    pose_tails(
        &mut b,
        pose_detections,
        "detections",
        refined,
        template.pose.as_ref(),
        template.multi_tag_pose.as_ref(),
        &template.camera,
    );
    Ok(b.build())
}

/// The default full detector chain for `dictionary`.
pub fn detector_group_graph(dictionary: Dictionary) -> Result<GraphBody, TemplateError> {
    detector_graph(&DetectorTemplate::aruco(dictionary))
}

/// How a detector searches each frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum SearchMode {
    /// The whole frame, every frame.
    #[default]
    Full,
    /// Tag tracking: the whole frame every `full_search_every` frames (and on
    /// a loss, a frame change or request), windows around predicted tags in
    /// between.
    Tracked { full_search_every: u32 },
}

/// The tracked detector pipeline for `dictionary`, searching in full every
/// `full_search_every` frames; the host ports of [`detector_group_graph`].
pub fn tracked_detector_group_graph(
    dictionary: Dictionary,
    full_search_every: u32,
) -> Result<GraphBody, TemplateError> {
    tracked_detector_graph(&TrackedDetectorTemplate::new(dictionary, full_search_every))
}

macro_rules! tracking_overrides {
    ($($(#[$doc:meta])* $name:ident: $ty:ty,)*) => {
        /// Values for the tracked pipeline's tracking ports, each `None` to
        /// keep the port's default.
        ///
        /// ```
        /// use eidos_daedalus::templates::TrackingOverrides;
        /// let tracking = TrackingOverrides {
        ///     loss_full_search_after: Some(0),
        ///     margin_growth_misses: Some(6),
        ///     ..TrackingOverrides::default()
        /// };
        /// # let _ = tracking;
        /// ```
        #[derive(Clone, Copy, Debug, Default, PartialEq)]
        pub struct TrackingOverrides {
            $($(#[$doc])* pub $name: Option<$ty>,)*
        }

        impl TrackingOverrides {
            /// The ports these fields set, in field order.
            pub const PORTS: &'static [&'static str] = &[$(stringify!($name)),*];

            fn apply(&self, b: &mut Builder, plan_alias: &str) {
                $(
                    if let Some(value) = self.$name {
                        b.set_config(plan_alias, stringify!($name), value.to_lit());
                    }
                )*
            }
        }
    };
}

tracking_overrides! {
    /// Pyramid level to threshold (0 full frame, 1 half size, 2 quarter).
    pyramid_level: u8,
    /// Build the companion level when the frame has none.
    downscale_missing: bool,
    /// Window margin around a track's predicted corners, in full-frame
    /// pixels.
    roi_margin: f32,
    /// Window margin as a fraction of the tag's side.
    roi_margin_side: f32,
    /// Window margin as a fraction of the predicted corner travel.
    roi_margin_velocity: f32,
    /// Most tracks kept at once.
    max_tracks: usize,
    /// Consecutive misses before a track is dropped (dormant tracks).
    max_missed_frames: u32,
    /// Misses over which the window margin keeps growing.
    margin_growth_misses: u32,
    /// Frames past the last sighting that prediction extrapolates.
    prediction_horizon_frames: u32,
    /// What a missed track brings on.
    loss_search: LossSearch,
    /// Recovery's widened margin, as a multiple of the normal margin.
    recovery_margin_scale: f32,
    /// Consecutive misses after which recovery escalates to a full search;
    /// 0 never escalates.
    loss_full_search_after: u32,
    /// End a missed track whose prediction leaves the frame.
    end_tracks_leaving_frame: bool,
    /// Change measure a frame needs for a blind miss to escalate; 0
    /// escalates on every blind miss.
    loss_escalation_change: f32,
    /// Mean grey change from the previous frame that makes the frame a full
    /// search; 0 turns the cue off.
    change_threshold: f32,
    /// Grid step of the change cue on the thresholded level, in pixels.
    change_step: usize,
    /// Predict tags with constant velocity.
    constant_velocity: bool,
    /// Adaptive-mean offset of the window searches; full search keeps the
    /// mask offset.
    window_threshold_offset: i16,
}

/// The live mapper tail of a tracked detector graph (`mapping.live_map`).
#[derive(Clone, Debug, PartialEq)]
pub struct LiveMapTemplate {
    pub config: MappingConfig,
    /// The known tag layout (`layout` input).
    pub layout: StructuredInput<KnownTagPoses>,
    /// The camera's extrinsics (`extrinsics` input).
    pub extrinsics: StructuredInput<CameraExtrinsics>,
    /// Wire the per-tick map delta and delta log as the host ports
    /// `map_delta` and `map_delta_log`.
    pub delta_outputs: bool,
}

/// The dense reconstruction tail of a tracked detector graph (`dense.map`),
/// fed by the live mapper's pose.
#[derive(Clone, Debug, PartialEq)]
pub struct DenseMapTemplate {
    pub config: DenseConfig,
    /// Wire the depth preview as the host port `dense_depth`.
    pub depth_output: bool,
}

/// Shape of a tracked detector graph: the tracked stages, optional pose
/// tails, and optional mapper tails.
#[derive(Clone, Debug, PartialEq)]
pub struct TrackedDetectorTemplate {
    pub dictionary: Dictionary,
    pub full_search_every: u32,
    pub tracking: TrackingOverrides,
    pub pose: Option<PoseConfig>,
    pub multi_tag_pose: Option<MultiTagPoseTemplate>,
    pub camera: CameraInput,
    pub live_map: Option<LiveMapTemplate>,
    pub dense_map: Option<DenseMapTemplate>,
}

impl TrackedDetectorTemplate {
    pub fn new(dictionary: Dictionary, full_search_every: u32) -> Self {
        Self {
            dictionary,
            full_search_every,
            tracking: TrackingOverrides::default(),
            pose: None,
            multi_tag_pose: None,
            camera: CameraInput::None,
            live_map: None,
            dense_map: None,
        }
    }

    pub fn with_live_map(mut self, config: MappingConfig) -> Self {
        self.live_map = Some(LiveMapTemplate {
            config,
            layout: StructuredInput::None,
            extrinsics: StructuredInput::None,
            delta_outputs: false,
        });
        self
    }

    pub fn with_dense_map(mut self, config: DenseConfig) -> Self {
        self.dense_map = Some(DenseMapTemplate {
            config,
            depth_output: false,
        });
        self
    }
}

/// The tracked detector stages wired together with the template's pose and
/// mapper tails.
pub fn tracked_detector_graph(
    template: &TrackedDetectorTemplate,
) -> Result<GraphBody, TemplateError> {
    let mut b = Builder::new();
    b.host_input(ports::FRAME, FRAME_TYPE_KEY, false);

    for (alias, id) in crate::aruco::tracked_group_stages() {
        b.add_node(id, alias);
    }

    // Plan and full search.
    b.from_host(ports::FRAME, "plan", "frame");
    b.connect("plan", "search_frame", "full_mask_prep", "frame");
    b.connect("full_mask_prep", "runs", "full_quads", "runs");

    // First-pass window search.
    b.from_host(ports::FRAME, "windows", "frame");
    b.connect_per_tick("plan", "windows", "windows", "windows");
    b.connect("full_quads", "quads", "windows", "full_quads");
    // inactive on next until Styx row progress (B2); never written
    b.connect("plan", "sliced_quads", "windows", "sliced_quads");
    // the windows stage reads no track state on next (complete frames, B2)
    b.connect("plan", "track", "windows", "track");

    // Decode / validate / refine for first and second passes.
    for (prefix, quads) in [("", "windows"), ("second_", "second_windows")] {
        let decode = format!("{prefix}decode");
        let validate = format!("{prefix}validate");
        let refine = format!("{prefix}refine");
        b.from_host(ports::FRAME, &decode, "frame");
        b.from_host(ports::FRAME, &validate, "frame");
        b.from_host(ports::FRAME, &refine, "frame");
        if prefix.is_empty() {
            b.connect(quads, "quads", &decode, "quads");
            b.connect(&decode, "detections", &validate, "detections");
            b.connect(&validate, "detections", &refine, "detections");
        } else {
            b.connect_per_tick(quads, "quads", &decode, "quads");
            b.connect(&decode, "detections", &validate, "detections");
            b.connect_per_tick(&validate, "detections", &refine, "detections");
        }
        b.set_config(&decode, "dictionary", template.dictionary.to_lit());
        b.set_config(&decode, "validate", Lit::Bool(false));
        b.set_config(&validate, "dictionary", template.dictionary.to_lit());
    }

    // Fixed tracked-detector settings on mask/quad/window stages.
    let min_side = Lit::Int(i64::from(LEVEL_MIN_COMPONENT_SIDE));
    for quads_alias in [
        "full_quads",
        "same_frame_quads",
        "windows",
        "second_windows",
    ] {
        b.set_config(quads_alias, "subpixel", Lit::Bool(true));
        b.set_config(quads_alias, "min_side", min_side.clone());
    }
    if let Some(level) = template.tracking.pyramid_level {
        for alias in [
            "full_mask_prep",
            "same_frame_mask_prep",
            "windows",
            "second_windows",
        ] {
            b.set_config(alias, "pyramid_level", level.to_lit());
        }
    }
    if let Some(downscale) = template.tracking.downscale_missing {
        for alias in [
            "full_mask_prep",
            "same_frame_mask_prep",
            "windows",
            "second_windows",
        ] {
            b.set_config(alias, "downscale_missing", downscale.to_lit());
        }
    }

    // Plan configuration.
    b.set_config("plan", "dictionary", template.dictionary.to_lit());
    b.set_config(
        "plan",
        "full_search_every",
        template.full_search_every.max(1).to_lit(),
    );
    template.tracking.apply(&mut b, "plan");

    // Full-resolution fallback windows of both passes.
    for (prefix, (win_alias, win_port)) in [
        ("", ("plan", "windows")),
        ("second_", ("loss", "recovery_windows")),
    ] {
        let fine = format!("{prefix}fine_windows");
        let validate = format!("{prefix}validate");
        let refine = format!("{prefix}refine");
        b.from_host(ports::FRAME, &fine, "frame");
        b.connect("plan", "track", &fine, "track");
        b.connect_per_tick(win_alias, win_port, &fine, "windows");
        // The refine node's detections: the validation's, carrying the
        // refined corners (`Detections::refined`).
        if prefix.is_empty() {
            b.connect(&refine, "detections", &fine, "detections");
        } else {
            b.connect_per_tick(&refine, "detections", &fine, "detections");
        }
        b.connect(&validate, "rejected", &fine, "rejected");
        b.connect(&refine, "refined_corners", &fine, "refined_corners");
    }
    b.connect_per_tick("plan", "full_frame", "fine_windows", "full_frame");

    // Probation windows.
    b.from_host(ports::FRAME, "probation", "frame");
    b.connect("plan", "probation", "probation", "probation");
    b.connect("plan", "track", "probation", "track");
    b.connect_per_tick("plan", "full_frame", "update", "full_frame");
    b.connect("validate", "rejected", "update", "full_rejected");
    b.connect("probation", "detections", "loss", "probation_detections");
    b.connect(
        "probation",
        "refined_corners",
        "loss",
        "probation_refined_corners",
    );

    // Loss & second pass.
    b.from_host(ports::FRAME, "loss", "frame");
    b.connect("plan", "track", "loss", "track");
    b.connect_per_tick("plan", "windows", "loss", "windows");
    b.connect("fine_windows", "detections", "loss", "detections");
    b.connect("fine_windows", "refined_corners", "loss", "refined_corners");
    b.connect("loss", "full_frame", "same_frame_mask_prep", "frame");
    b.connect("same_frame_mask_prep", "runs", "same_frame_quads", "runs");
    b.connect("loss", "second_frame", "second_windows", "frame");
    b.connect_per_tick("loss", "recovery_windows", "second_windows", "windows");
    b.connect("same_frame_quads", "quads", "second_windows", "full_quads");

    // Coarse pass.
    b.from_host(ports::FRAME, "coarse", "frame");
    b.connect("plan", "track", "coarse", "track");
    b.connect("plan", "coarse_windows", "coarse", "windows");
    b.connect("loss", "second_pass", "coarse", "second_pass");
    b.connect("fine_windows", "detections", "coarse", "detections");
    b.connect(
        "fine_windows",
        "refined_corners",
        "coarse",
        "refined_corners",
    );
    b.connect("probation", "detections", "coarse", "probation_detections");
    b.connect(
        "probation",
        "refined_corners",
        "coarse",
        "probation_refined_corners",
    );

    // Full-resolution band.
    b.from_host(ports::FRAME, "fine_band", "frame");
    b.connect("plan", "track", "fine_band", "track");
    b.connect("plan", "band_windows", "fine_band", "windows");
    b.connect("loss", "second_pass", "fine_band", "second_pass");

    // Update.
    b.connect("plan", "track", "update", "track");
    b.connect("fine_windows", "detections", "update", "detections");
    b.connect("fine_windows", "rejected", "update", "rejected");
    b.connect(
        "fine_windows",
        "refined_corners",
        "update",
        "refined_corners",
    );
    b.connect_per_tick("second_windows", "quads", "update", "second_quads");
    b.connect(
        "second_fine_windows",
        "detections",
        "update",
        "second_detections",
    );
    b.connect(
        "second_fine_windows",
        "rejected",
        "update",
        "second_rejected",
    );
    b.connect(
        "second_fine_windows",
        "refined_corners",
        "update",
        "second_refined_corners",
    );
    b.connect("probation", "detections", "update", "probation_detections");
    b.connect("probation", "rejected", "update", "probation_rejected");
    b.connect(
        "probation",
        "refined_corners",
        "update",
        "probation_refined_corners",
    );
    b.connect("coarse", "detections", "update", "coarse_detections");
    b.connect("coarse", "rejected", "update", "coarse_rejected");
    b.connect(
        "coarse",
        "refined_corners",
        "update",
        "coarse_refined_corners",
    );
    b.connect("fine_band", "detections", "update", "band_detections");
    b.connect("fine_band", "rejected", "update", "band_rejected");
    b.connect(
        "fine_band",
        "refined_corners",
        "update",
        "band_refined_corners",
    );

    // Host outputs.
    b.to_host(
        "update",
        "detections",
        ports::DETECTIONS,
        DETECTIONS_TYPE_KEY,
    );
    b.to_host(
        "update",
        "rejected",
        ports::REJECTED,
        REJECTED_MARKERS_TYPE_KEY,
    );
    b.to_host(
        "update",
        "refined_corners",
        ports::REFINED_CORNERS,
        REFINED_CORNERS_TYPE_KEY,
    );

    // Optional pose and mapper tails.
    pose_tails(
        &mut b,
        "update",
        "detections",
        Some(("update", "refined_corners")),
        template.pose.as_ref(),
        template.multi_tag_pose.as_ref(),
        &template.camera,
    );
    map_tails(
        &mut b,
        &template.camera,
        template.live_map.as_ref(),
        template.dense_map.as_ref(),
        ("update", "detections"),
        ("update", "rejected"),
        ("update", "refined_corners"),
    )?;
    Ok(b.build())
}

fn map_tails(
    b: &mut Builder,
    camera: &CameraInput,
    live: Option<&LiveMapTemplate>,
    dense: Option<&DenseMapTemplate>,
    detections: (&str, &str),
    rejected: (&str, &str),
    refined: (&str, &str),
) -> Result<(), TemplateError> {
    let Some(live) = live else {
        if dense.is_some() {
            return Err(TemplateError::DenseWithoutLiveMap);
        }
        return Ok(());
    };
    b.add_node(crate::ids::LIVE_MAP, "live_map");
    b.from_host(ports::FRAME, "live_map", "frame");
    b.connect(detections.0, detections.1, "live_map", "detections");
    b.connect(rejected.0, rejected.1, "live_map", "rejected");
    b.connect(refined.0, refined.1, "live_map", "refined_corners");
    b.to_host("live_map", "pose", ports::MAP_POSE, MAP_POSE_TYPE_KEY);
    b.to_host(
        "live_map",
        "snapshot",
        ports::MAP_SNAPSHOT,
        MAP_SNAPSHOT_TYPE_KEY,
    );
    b.to_host("live_map", "timing", ports::MAP_TIMING, MAP_TIMING_TYPE_KEY);
    b.to_host(
        "live_map",
        "trajectory",
        ports::MAP_TRAJECTORY,
        MAP_TRAJECTORY_TYPE_KEY,
    );
    let mut live_config = live.config;
    if live.delta_outputs {
        b.to_host("live_map", "delta", ports::MAP_DELTA, MAP_DELTA_TYPE_KEY);
        b.to_host(
            "live_map",
            "delta_log",
            ports::MAP_DELTA_LOG,
            MAP_DELTA_LOG_TYPE_KEY,
        );
    } else {
        // Neither `delta` nor `delta_log` is wired out: cap the log to its
        // minimum (1) so `live_map` does not accumulate and re-copy up to 60
        // ticks of points per frame for an unconnected output port.
        live_config.delta_log_max_count = 1;
    }
    set_mapping_config(b, "live_map", &live_config);
    host_input(b, "live_map", "calibration", ports::CAMERA, camera);
    host_input(b, "live_map", ports::LAYOUT, ports::LAYOUT, &live.layout);
    host_input(
        b,
        "live_map",
        ports::EXTRINSICS,
        ports::EXTRINSICS,
        &live.extrinsics,
    );
    if let Some(dense) = dense {
        b.add_node(crate::ids::DENSE_MAP, "dense_map");
        b.from_host(ports::FRAME, "dense_map", "frame");
        b.connect("live_map", "pose", "dense_map", "pose");
        b.to_host(
            "dense_map",
            "timing",
            ports::DENSE_TIMING,
            DENSE_TIMING_TYPE_KEY,
        );
        b.to_host(
            "dense_map",
            "mesh_chunk",
            ports::DENSE_MESH_CHUNK,
            DENSE_MESH_CHUNKS_TYPE_KEY,
        );
        b.to_host(
            "dense_map",
            "transforms",
            ports::DENSE_TRANSFORMS,
            DENSE_TRANSFORMS_TYPE_KEY,
        );
        b.to_host(
            "dense_map",
            "status",
            ports::DENSE_STATUS,
            DENSE_STATUS_TYPE_KEY,
        );
        if dense.depth_output {
            b.to_host(
                "dense_map",
                "depth",
                ports::DENSE_DEPTH,
                DENSE_DEPTH_TYPE_KEY,
            );
        }
        set_dense_config(b, "dense_map", &dense.config);
        host_input(b, "dense_map", "calibration", ports::CAMERA, camera);
    }
    Ok(())
}

/// [`detector_group_graph`] or [`tracked_detector_group_graph`], by `mode`.
pub fn detector_group_graph_for(
    dictionary: Dictionary,
    mode: SearchMode,
) -> Result<GraphBody, TemplateError> {
    match mode {
        SearchMode::Full => detector_group_graph(dictionary),
        SearchMode::Tracked { full_search_every } => {
            tracked_detector_group_graph(dictionary, full_search_every)
        }
    }
}

fn document(graph: GraphBody) -> GraphDoc {
    let mut doc = GraphDoc::new(graph);
    doc.requires.push(Requirement {
        id: crate::PLUGIN_ID.to_owned(),
        version: None,
    });
    doc
}

/// [`detector_graph`] as a graph document.
pub fn detector_document(template: &DetectorTemplate) -> Result<GraphDoc, TemplateError> {
    Ok(document(detector_graph(template)?))
}

/// [`detector_group_graph`] as a graph document.
pub fn detector_group_document(dictionary: Dictionary) -> Result<GraphDoc, TemplateError> {
    Ok(document(detector_group_graph(dictionary)?))
}

/// [`detector_group_graph_for`] as a graph document.
pub fn detector_group_document_for(
    dictionary: Dictionary,
    mode: SearchMode,
) -> Result<GraphDoc, TemplateError> {
    Ok(document(detector_group_graph_for(dictionary, mode)?))
}
