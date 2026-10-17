//! Ready-made graphs.
//!
//! [`detector_graph`] wires the ArUco/AprilTag stage nodes for one frame
//! input; [`detector_group_graph`] holds the same detector as one node
//! group. [`tracked_detector_group_graph`] is the tracked variant (full
//! search every N frames, windows around tracked tags in between), and
//! [`detector_group_graph_for`] picks either by [`SearchMode`], so a host
//! chooses between full and tracked graphs with one value; both have the
//! same ports. [`detector_document`], [`detector_group_document`] and
//! [`detector_group_document_for`] wrap them as `GraphDocument`s with their
//! plugin requirements filled in, ready to store, edit and compile with
//! `Engine::compile_document`.
//!
//! Host ports are the same in every template (see [`ports`]): a `frame`
//! input (a Styx `FrameLease`, declared with its type) and the outputs
//! `detections`, `rejected`, `refined_corners` and, with the optional pose
//! tails, `poses` and `pose_solutions` (tag pose) and `multi_tag_pose`
//! (camera pose from known tags). The pose tails read the camera
//! ([`CameraInput`]) and, for the multi-tag pose, the camera's extrinsics,
//! as graph constants or from the held host inputs `camera` and
//! `extrinsics`.

use daedalus::data::model::Value;
use daedalus::data::to_value::ToValue;
use daedalus::planner::{Graph, GraphDocument};
use daedalus::runtime::graph_builder::{GraphBuildError, GraphBuilder};
use daedalus::runtime::handles::PortHandle;
use daedalus::runtime::plugins::{PluginError, PluginRegistry};
use eidos_core::FrameLease;

use crate::aruco::{
    APRILTAG_DETECTOR_GROUP_ID, APRILTAG_TRACKED_DETECTOR_GROUP_ID, ARUCO_DETECTOR_GROUP_ID,
    ARUCO_TRACKED_DETECTOR_GROUP_ID, Dictionary, LossSearch, MultiTagPoseConfig, PoseConfig, ids,
};
use crate::types::{CameraCalibration, CameraExtrinsics, KnownTagPoses};

/// Host port names of the templates.
pub mod ports {
    /// Input: the frame, a Styx `FrameLease`.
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
}

/// Why a template could not be built.
#[derive(Debug, thiserror::Error)]
pub enum TemplateError {
    #[error("plugin registry: {0}")]
    Registry(#[from] PluginError),
    #[error("graph: {0}")]
    Graph(#[from] GraphBuildError),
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
    /// The family of the tags to detect. It must be the family the tags
    /// are printed in: quads of another family never decode, so the graph
    /// then reports no detections and no rejections at all.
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
    /// and `pose_solutions` outputs. Pose reads the refined corners with
    /// `refine`, and the decoded integer corners without it.
    pub pose: Option<PoseConfig>,
    /// Add the `aruco.multi_tag_pose` stage, with these parameters and
    /// known tags, and the `multi_tag_pose` output; it reads the corners as
    /// pose does.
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

fn port(alias: &str, port: &str) -> PortHandle {
    PortHandle::new(alias, port)
}

fn set(builder: GraphBuilder, alias: &str, name: &str, value: impl ToValue) -> GraphBuilder {
    builder.const_input(&port(alias, name), Some(value.to_value()))
}

/// The stage nodes wired for `template`.
pub fn detector_graph(
    registry: &PluginRegistry,
    template: &DetectorTemplate,
) -> Result<Graph, TemplateError> {
    let (prep_id, quads_id, prep_out, quads_in) = match template.route {
        MaskRoute::Mask => (ids::MASK_PREP, ids::QUADS, "mask", "mask"),
        MaskRoute::Runs => (ids::MASK_PREP_RUNS, ids::QUADS_FROM_RUNS, "runs", "runs"),
    };
    let mut builder = registry
        .graph_builder()?
        .input_typed::<FrameLease>(ports::FRAME)?
        .try_node_id(prep_id, "mask_prep")?
        .try_node_id(quads_id, "quads")?
        .try_node_id(ids::DECODE, "decode")?
        .try_connect(ports::FRAME, &port("mask_prep", "frame"))?
        .try_connect(&port("mask_prep", prep_out), &port("quads", quads_in))?
        .try_connect(ports::FRAME, &port("decode", "frame"))?
        .try_connect(&port("quads", "quads"), &port("decode", "quads"))?;
    builder = set(
        builder,
        "mask_prep",
        "pyramid_level",
        template.pyramid_level,
    );
    builder = set(builder, "decode", "dictionary", template.dictionary);
    builder = set(builder, "decode", "validate", !template.validate_stage);

    let mut detections = port("decode", "detections");
    if template.validate_stage {
        builder = builder
            .try_node_id(ids::VALIDATE, "validate")?
            .try_connect(ports::FRAME, &port("validate", "frame"))?
            .try_connect(&detections, &port("validate", "detections"))?
            .try_connect(&port("validate", "rejected"), ports::REJECTED)?;
        builder = set(builder, "validate", "dictionary", template.dictionary);
        detections = port("validate", "detections");
    }
    builder = builder.try_connect(&detections, ports::DETECTIONS)?;
    if template.refine {
        builder = builder
            .try_node_id(ids::REFINE, "refine")?
            .try_connect(ports::FRAME, &port("refine", "frame"))?
            .try_connect(&detections, &port("refine", "detections"))?
            .try_connect(&port("refine", "refined_corners"), ports::REFINED_CORNERS)?;
    }
    let refined = template.refine.then(|| port("refine", "refined_corners"));
    builder = pose_tails(
        builder,
        &detections,
        refined.as_ref(),
        template.pose.as_ref(),
        template.multi_tag_pose.as_ref(),
        &template.camera,
    )?;
    Ok(builder.build())
}

/// The optional tag pose and multi-tag pose stages after `detections`,
/// reading `refined` corners when given (the decoded corners otherwise) and
/// the `camera`, with their outputs bound to the host ports.
fn pose_tails(
    mut builder: GraphBuilder,
    detections: &PortHandle,
    refined: Option<&PortHandle>,
    pose: Option<&PoseConfig>,
    multi_tag_pose: Option<&MultiTagPoseTemplate>,
    camera: &CameraInput,
) -> Result<GraphBuilder, TemplateError> {
    if let Some(pose) = pose {
        builder = builder
            .try_node_id(ids::POSE, "pose")?
            .try_connect(detections, &port("pose", "detections"))?
            .try_connect(&port("pose", "poses"), ports::POSES)?
            .try_connect(&port("pose", "solutions"), ports::POSE_SOLUTIONS)?;
        // `refined_corners` is optional: unconnected, pose reads the
        // decoded corners.
        if let Some(refined) = refined {
            builder = builder.try_connect(refined, &port("pose", "refined_corners"))?;
        }
        builder = set_config(builder, "pose", pose);
        builder = structured_input(builder, "pose", ports::CAMERA, camera)?;
    }
    if let Some(multi) = multi_tag_pose {
        builder = builder
            .try_node_id(ids::MULTI_TAG_POSE, "multi_tag_pose")?
            .try_connect(detections, &port("multi_tag_pose", "detections"))?
            .try_connect(
                &port("multi_tag_pose", "camera_pose"),
                ports::MULTI_TAG_POSE,
            )?;
        if let Some(refined) = refined {
            builder = builder.try_connect(refined, &port("multi_tag_pose", "refined_corners"))?;
        }
        builder = builder.const_input(
            &port("multi_tag_pose", "known_tags"),
            Some(multi.known_tags.to_value()),
        );
        builder = set_config(builder, "multi_tag_pose", &multi.config);
        builder = structured_input(builder, "multi_tag_pose", ports::CAMERA, camera)?;
        builder = structured_input(
            builder,
            "multi_tag_pose",
            ports::EXTRINSICS,
            &multi.extrinsics,
        )?;
    }
    Ok(builder)
}

/// Feeds node `alias`'s input `name` from `input`: a constant, or the held
/// host input of the same name (declared once, shared by every node that
/// reads it).
fn structured_input<T>(
    mut builder: GraphBuilder,
    alias: &str,
    name: &str,
    input: &StructuredInput<T>,
) -> Result<GraphBuilder, TemplateError>
where
    T: ToValue + 'static,
{
    match input {
        StructuredInput::None => {}
        StructuredInput::Constant(value) => {
            builder = builder.const_input(&port(alias, name), Some(value.to_value()));
        }
        StructuredInput::GraphInput => {
            builder = builder
                .input_typed::<T>(name)?
                .held_input(name)
                .try_connect(name, &port(alias, name))?;
        }
    }
    Ok(builder)
}

/// Every field of a node config as a constant on its port.
fn set_config(mut builder: GraphBuilder, alias: &str, config: &impl ToValue) -> GraphBuilder {
    if let Value::Struct(fields) = config.to_value() {
        for field in fields {
            builder = builder.const_input(&port(alias, &field.name), Some(field.value));
        }
    }
    builder
}

/// One detector group node (`eidos:detectors.aruco`, or
/// `eidos:detectors.apriltag` for the AprilTag families) for `dictionary`:
/// the [`DetectorTemplate::aruco`] chain as one editable unit.
pub fn detector_group_graph(
    registry: &PluginRegistry,
    dictionary: Dictionary,
) -> Result<Graph, TemplateError> {
    let group = if dictionary.is_apriltag() {
        APRILTAG_DETECTOR_GROUP_ID
    } else {
        ARUCO_DETECTOR_GROUP_ID
    };
    let builder = registry
        .graph_builder()?
        .input_typed::<FrameLease>(ports::FRAME)?
        .try_node_id(group, "detector")?
        .try_connect(ports::FRAME, &port("detector", "frame"))?
        .try_connect(&port("detector", "detections"), ports::DETECTIONS)?
        .try_connect(&port("detector", "rejected"), ports::REJECTED)?
        .try_connect(&port("detector", "refined_corners"), ports::REFINED_CORNERS)?;
    Ok(set(builder, "detector", "dictionary", dictionary).build())
}

/// How a detector group searches each frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum SearchMode {
    /// The whole frame, every frame (`eidos:detectors.aruco`,
    /// `eidos:detectors.apriltag`).
    #[default]
    Full,
    /// Tag tracking (`eidos:detectors.aruco_tracked`,
    /// `eidos:detectors.apriltag_tracked`): the whole frame every
    /// `full_search_every` frames (and on a loss, a frame change or
    /// request), windows around predicted tags in between.
    Tracked { full_search_every: u32 },
}

/// The tracked detector group for `dictionary`
/// (`eidos:detectors.aruco_tracked`, or `eidos:detectors.apriltag_tracked`
/// for the AprilTag families), searching in full every
/// `full_search_every` frames; the ports of [`detector_group_graph`].
pub fn tracked_detector_group_graph(
    registry: &PluginRegistry,
    dictionary: Dictionary,
    full_search_every: u32,
) -> Result<Graph, TemplateError> {
    tracked_detector_graph(
        registry,
        &TrackedDetectorTemplate::new(dictionary, full_search_every),
    )
}

macro_rules! tracking_overrides {
    ($($(#[$doc:meta])* $name:ident: $ty:ty,)*) => {
        /// Values for the tracked group's tracking ports, each `None` to keep
        /// the port's default. The field names are the port names; see the
        /// tracked group in `docs/daedalus.md` for what each one does. The
        /// group's `full_search_every` is the template's own field, and its
        /// on-demand `full_search` input is not a setting.
        ///
        /// ```
        /// use eidos_daedalus::templates::TrackingOverrides;
        /// // A full search every 8 frames (the template's), no escalation of
        /// // a miss to a full search, window growth over 6 misses.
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

            fn apply(&self, mut builder: GraphBuilder, alias: &str) -> GraphBuilder {
                $(
                    if let Some(value) = self.$name {
                        builder = set(builder, alias, stringify!($name), value);
                    }
                )*
                builder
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

/// Shape of a tracked detector graph: the tracked group and the same
/// optional pose tails as [`DetectorTemplate`].
#[derive(Clone, Debug, PartialEq)]
pub struct TrackedDetectorTemplate {
    /// The family of the tags to detect. It must be the family the tags
    /// are printed in: quads of another family never decode, so the graph
    /// then reports no detections and no rejections at all.
    pub dictionary: Dictionary,
    /// Full search at least every this many frames (the group's
    /// `full_search_every`).
    pub full_search_every: u32,
    /// The group's other tracking ports; the defaults leave them unset.
    pub tracking: TrackingOverrides,
    /// Add the `aruco.pose` stage on the refined corners, with the `poses`
    /// and `pose_solutions` outputs.
    pub pose: Option<PoseConfig>,
    /// Add the `aruco.multi_tag_pose` stage on the refined corners, with the
    /// `multi_tag_pose` output.
    pub multi_tag_pose: Option<MultiTagPoseTemplate>,
    /// The camera of the pose stages.
    pub camera: CameraInput,
    /// Run the detector as one node (`eidos:detectors.tracked_detect`, same
    /// ports and detections) instead of the group of stage nodes. The graph
    /// then has no per-stage nodes to time or inspect, but it ticks about
    /// 0.1 ms faster, holds about half the memory, and starts on a sliced
    /// frame's first rows rather than at its last one.
    pub single_node: bool,
}

impl TrackedDetectorTemplate {
    /// The tracked group for `dictionary` without pose tails.
    pub fn new(dictionary: Dictionary, full_search_every: u32) -> Self {
        Self {
            dictionary,
            full_search_every,
            tracking: TrackingOverrides::default(),
            pose: None,
            multi_tag_pose: None,
            camera: CameraInput::None,
            single_node: false,
        }
    }
}

/// The tracked detector group (`eidos:detectors.aruco_tracked`, or
/// `eidos:detectors.apriltag_tracked` for the AprilTag families), or with
/// [`TrackedDetectorTemplate::single_node`] the one tracked node
/// (`eidos:detectors.tracked_detect`), with the template's pose tails.
pub fn tracked_detector_graph(
    registry: &PluginRegistry,
    template: &TrackedDetectorTemplate,
) -> Result<Graph, TemplateError> {
    let dictionary = template.dictionary;
    let full_search_every = template.full_search_every;
    let group = if template.single_node {
        crate::aruco::ids::TRACKED_DETECT
    } else if dictionary.is_apriltag() {
        APRILTAG_TRACKED_DETECTOR_GROUP_ID
    } else {
        ARUCO_TRACKED_DETECTOR_GROUP_ID
    };
    let builder = registry
        .graph_builder()?
        .input_typed::<FrameLease>(ports::FRAME)?
        .try_node_id(group, "detector")?
        .try_connect(ports::FRAME, &port("detector", "frame"))?
        .try_connect(&port("detector", "detections"), ports::DETECTIONS)?
        .try_connect(&port("detector", "rejected"), ports::REJECTED)?
        .try_connect(&port("detector", "refined_corners"), ports::REFINED_CORNERS)?;
    let builder = set(builder, "detector", "dictionary", dictionary);
    let builder = set(
        builder,
        "detector",
        "full_search_every",
        full_search_every.max(1),
    );
    let builder = template.tracking.apply(builder, "detector");
    let builder = pose_tails(
        builder,
        &port("detector", "detections"),
        Some(&port("detector", "refined_corners")),
        template.pose.as_ref(),
        template.multi_tag_pose.as_ref(),
        &template.camera,
    )?;
    Ok(builder.build())
}

/// [`detector_group_graph`] or [`tracked_detector_group_graph`], by `mode`.
pub fn detector_group_graph_for(
    registry: &PluginRegistry,
    dictionary: Dictionary,
    mode: SearchMode,
) -> Result<Graph, TemplateError> {
    match mode {
        SearchMode::Full => detector_group_graph(registry, dictionary),
        SearchMode::Tracked { full_search_every } => {
            tracked_detector_group_graph(registry, dictionary, full_search_every)
        }
    }
}

fn document(registry: &PluginRegistry, graph: Graph, title: &str) -> GraphDocument {
    let mut document = registry.graph_document(graph);
    document
        .metadata
        .insert("title".to_owned(), title.to_owned().into());
    document
}

/// [`detector_graph`] as a graph document.
pub fn detector_document(
    registry: &PluginRegistry,
    template: &DetectorTemplate,
) -> Result<GraphDocument, TemplateError> {
    let title = format!("Eidos {} detector", template.dictionary.name());
    Ok(document(
        registry,
        detector_graph(registry, template)?,
        &title,
    ))
}

/// [`detector_group_graph`] as a graph document.
pub fn detector_group_document(
    registry: &PluginRegistry,
    dictionary: Dictionary,
) -> Result<GraphDocument, TemplateError> {
    let title = format!("Eidos {} detector group", dictionary.name());
    Ok(document(
        registry,
        detector_group_graph(registry, dictionary)?,
        &title,
    ))
}

/// [`detector_group_graph_for`] as a graph document.
pub fn detector_group_document_for(
    registry: &PluginRegistry,
    dictionary: Dictionary,
    mode: SearchMode,
) -> Result<GraphDocument, TemplateError> {
    let title = match mode {
        SearchMode::Full => format!("Eidos {} detector group", dictionary.name()),
        SearchMode::Tracked { .. } => format!("Eidos {} tracked detector group", dictionary.name()),
    };
    Ok(document(
        registry,
        detector_group_graph_for(registry, dictionary, mode)?,
        &title,
    ))
}
