//! Unified dropdown-ready AprilTag/ArUco 6-DOF pose + annotated preview nodes:
//!
//! - [`TAG_OVERLAY_NODE`] (`eidos:draw.tag_overlay`): single-pass annotated
//!   preview renderer (quads, corner indices `0..3`, `#<id>` badges, and
//!   optional 3D XYZ RGB pose axes projected through full `CameraCalibration`).
//! - [`APRILTAG_POSE_NODE`] (`eidos:detectors.apriltag_pose`): unified
//!   fiducial detector, 6-DOF tag pose, optional multi-tag camera/rig pose,
//!   and single-pass annotated preview frame, with a live-patchable `family`
//!   dropdown enum (`apriltag_36h11`, `apriltag_16h5`, `apriltag_25h9`,
//!   `apriltag_36h10`, `aruco_4x4_50`, ...).

use std::ops::Range;
use std::sync::Arc;

use daedalus::prelude::{NodeConfig, node};
use daedalus_cpu_author::{Ctx, Fault, Timed};
use eidos_aruco::{
    ArucoMaskPrep, ArucoQuads, CalibrationStatus, CameraCalibrationF32, CandidateQuadFinder,
    CompactRunImage, CornerRefineCornersArgs, CornerRefiner, DecodeSubpixelQuadsArgs,
    MarkerValidateSubpixelArgs, MarkerValidator, MultiTagPoseArgs, MultiTagPoseEstimator,
    PnpRefineConfig, PoseUncertainty, QuadDetectionDecoder, RefinedCorners as InnerRefinedCorners,
    TagCornersArgs, TagPose, TagPoseEstimator, TagPoseSolution, TagPoseSolutionF32,
    ValidatedDetections, estimate_tag_poses_f32_with_executor,
};
use eidos_calibration::{
    PixelCoordinate, PoseCandidate, RotationMatrix3, Se3Transform, SquarePoseSolution, Translation3,
};
use eidos_core::{BandExecutor, EidosError, FrameLease, InlineExecutor, ScopedThreadExecutor};
use eidos_detectors::aruco::{TrackedTagDetector, TrackedTagOutput};
use eidos_draw::{
    BlendMode, ClipMode, DrawConfig, PoseAxesStyle, Stroke, TagOverlayArgs, TagOverlayDrawer,
    TagOverlayStyle,
};
use eidos_frame::catalog::{copy_frame, ensure_like, stamp};
use eidos_frame::pyramid::{box_downscale_luma_into_ref, box_downscale_luma_ref};

use super::decode::compute_decision_margins;
use super::params::Dictionary;
use super::pose::MultiTagPoseConfig;
use super::quads::subpixel_quads_to_frame;
use super::{
    DecodeConfig, MaskPrepConfig, QuadConfig, RefineConfig, TrackedGroupConfig, ValidateConfig,
};
use crate::frames::{StyxFrame, read_frame, styx_frame};
use crate::support::{OutputPool, fast_fmt, frame_size, node_error};
use crate::types::{
    CameraCalibration, CameraExtrinsics, CornerSource, Detections, FrameStamp, KnownTagPoses,
    MultiTagPose, PyramidPlacement, RefinedCorners, TagPoseSolutions, TagPoses,
};

fn draw_config_with_thickness(thickness: u32) -> DrawConfig {
    DrawConfig {
        clip: ClipMode::Clip,
        blend: BlendMode::Replace,
        stroke: Stroke {
            thickness: thickness.max(1),
            ..Stroke::default()
        },
    }
}

/// Configuration for `eidos:draw.tag_overlay`.
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig)]
pub struct TagOverlayConfig {
    #[port(
        default = true,
        label = "Draw corner indices",
        description = "Draw corner markers and 0..3 corner index labels."
    )]
    pub draw_corner_indices: bool,
    #[port(
        default = true,
        label = "Draw tag IDs",
        description = "Draw #<id> label badges centered on each detected tag."
    )]
    pub draw_tag_ids: bool,
    #[port(
        default = true,
        label = "Draw 3D axes",
        description = "Draw projected 3D X/Y/Z (red/green/blue) axes when poses and calibration are supplied."
    )]
    pub draw_axes: bool,
    #[port(
        default = 0.08,
        min = 0.0001,
        max = 100.0,
        step = 0.01,
        unit = "m",
        label = "Axis length",
        description = "Length of the 3D pose axes in metres."
    )]
    pub axis_length_m: f64,
    #[port(
        default = 2,
        min = 1,
        max = 8,
        label = "Label scale",
        description = "5x7 bitmap font scale multiplier."
    )]
    pub label_scale: u32,
    #[port(
        default = 1,
        min = 1,
        max = 8,
        unit = "px",
        label = "Line thickness",
        description = "Stroke thickness of tag outlines and axes in pixels."
    )]
    pub thickness: u32,
}

impl Default for TagOverlayConfig {
    fn default() -> Self {
        Self {
            draw_corner_indices: true,
            draw_tag_ids: true,
            draw_axes: true,
            axis_length_m: 0.08,
            label_scale: 2,
            thickness: 1,
        }
    }
}

impl TagOverlayConfig {
    fn style(&self) -> TagOverlayStyle {
        TagOverlayStyle {
            draw_corner_indices: self.draw_corner_indices,
            draw_tag_ids: self.draw_tag_ids,
            draw_axes: self.draw_axes,
            label_scale: self.label_scale.max(1),
            axes: PoseAxesStyle {
                axis_length: self.axis_length_m,
                head_len: 5,
                ..PoseAxesStyle::default()
            },
            ..TagOverlayStyle::default()
        }
    }
}

enum OverlayFrameSlot {
    Free(FrameLease),
    Out(StyxFrame),
    Taken,
}

/// Pooled copies of a source frame for preview overlays: each preview is a
/// copy of the very frame it annotates (its timestamp stamped on).
#[derive(Default)]
pub(crate) struct OverlayFramePool {
    slots: Vec<OverlayFrameSlot>,
}

impl OverlayFramePool {
    pub(crate) fn acquire(
        &mut self,
        src: eidos_core::FrameRef<'_>,
    ) -> Result<FrameLease, EidosError> {
        let mut free_idx = None;
        for (idx, slot) in self.slots.iter_mut().enumerate() {
            match slot {
                OverlayFrameSlot::Free(_) => {
                    if free_idx.is_none() {
                        free_idx = Some(idx);
                    }
                }
                OverlayFrameSlot::Out(_) => {
                    let OverlayFrameSlot::Out(frame) =
                        core::mem::replace(slot, OverlayFrameSlot::Taken)
                    else {
                        unreachable!()
                    };
                    match frame.try_reclaim::<()>() {
                        Ok(lease) => {
                            *slot = OverlayFrameSlot::Free(lease);
                            if free_idx.is_none() {
                                free_idx = Some(idx);
                            }
                        }
                        Err(frame) => {
                            *slot = OverlayFrameSlot::Out(frame);
                        }
                    }
                }
                OverlayFrameSlot::Taken => {}
            }
        }
        let mut dst = if let Some(idx) = free_idx {
            let OverlayFrameSlot::Free(mut lease) =
                core::mem::replace(&mut self.slots[idx], OverlayFrameSlot::Taken)
            else {
                unreachable!()
            };
            self.slots.swap_remove(idx);
            ensure_like(&mut lease, src)?;
            lease
        } else {
            let (w, h) = frame_size(&src);
            eidos_frame::allocate_resized_like(src, w, h)?
        };
        stamp(&mut dst, src);
        copy_frame(src, &mut dst)?;
        Ok(dst)
    }

    pub(crate) fn finish(&mut self, lease: FrameLease) -> Result<StyxFrame, Fault> {
        let frame = styx_frame(lease).ok_or(Fault {
            code: 1,
            reason: "failed to wrap annotated preview frame as styx:frame",
        })?;
        if self.slots.len() >= 4 {
            self.slots.remove(0);
        }
        self.slots.push(OverlayFrameSlot::Out(frame.clone()));
        Ok(frame)
    }
}

#[derive(Default)]
pub struct TagOverlayState {
    frame_pool: OverlayFramePool,
}

/// Draws tag quads (with edge 0->1 highlighted), corner markers & indices
/// (`0..3`), `#<id>` label badges, and optional 3D RGB pose axes in a single
/// frame pass.
#[node(
    id = "eidos:draw.tag_overlay",
    summary = "Single-pass annotated tag preview overlay: quads, corner indices, tag IDs, and optional 3D axes",
    inputs("frame", "detections", "refined_corners", "poses", "camera", config = TagOverlayConfig),
    outputs("frame"),
    state(TagOverlayState),
    shareable
)]
pub fn tag_overlay(
    frame: &StyxFrame,
    detections: &Detections,
    refined_corners: Option<&RefinedCorners>,
    poses: Option<&TagPoses>,
    camera: Option<&CameraCalibration>,
    config: TagOverlayConfig,
    state: &mut TagOverlayState,
) -> Result<StyxFrame, Fault> {
    let has_poses =
        config.draw_axes && poses.is_some_and(|p| !p.poses.items.is_empty()) && camera.is_some();
    if detections.detections.items.is_empty() && !has_poses {
        return Ok(frame.clone());
    }
    let read = read_frame(frame).map_err(node_error)?;
    let src = read.frame_ref();
    let mut dst = state.frame_pool.acquire(src).map_err(node_error)?;
    let mut drawer =
        TagOverlayDrawer::new(config.style(), draw_config_with_thickness(config.thickness));
    let cal = camera.map(CameraCalibration::calibration);
    drawer
        .apply(TagOverlayArgs {
            frame: &mut dst,
            detections: &detections.detections,
            refined_corners: refined_corners
                .map(|r| &r.corners)
                .or_else(|| detections.refined_corners()),
            poses: poses.map(|p| &p.poses),
            calibration: cal,
        })
        .map_err(node_error)?;
    state.frame_pool.finish(dst)
}

/// Configuration for `eidos:detectors.apriltag_pose`.
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig)]
pub struct AprilTagPoseConfig {
    #[port(
        default = "apriltag_36h11",
        label = "Tag family",
        group = "Detector",
        policy = "one_of:apriltag_36h11,apriltag_16h5,apriltag_25h9,apriltag_36h10,aruco_4x4_50,aruco_4x4_100,aruco_4x4_250,aruco_4x4_1000,aruco_5x5_50,aruco_5x5_100,aruco_5x5_250,aruco_5x5_1000,aruco_6x6_50,aruco_6x6_100,aruco_6x6_250,aruco_6x6_1000,aruco_7x7_50,aruco_7x7_100,aruco_7x7_250,aruco_7x7_1000,aruco_original,aruco_mip_36h12",
        description = "Marker family / dictionary (AprilTag 36h11, 16h5, 25h9, 36h10 or ArUco 4x4/5x5/6x6/7x7). Switchable live via patch_const."
    )]
    pub family: Dictionary,
    #[port(
        default = true,
        label = "Tracked mode",
        group = "Detector",
        description = "Use TrackedTagDetector with direct relock and lazy level-1 downscale for 120 FPS tracking; false runs untracked full-frame detection every tick."
    )]
    pub tracked: bool,
    #[port(
        default = 1,
        min = 0,
        max = 3,
        label = "Pyramid level",
        group = "Detector",
        description = "Downscale level for full-frame quad search (0 = full, 1 = half, 2 = quarter)."
    )]
    pub pyramid_level: u8,
    #[port(
        default = 12,
        min = 1,
        max = 1000,
        label = "Full search interval",
        group = "Detector",
        description = "Frames between periodic full-frame searches in tracked mode when discovery_slices < 2."
    )]
    pub full_search_every: u32,
    #[port(
        default = 6,
        min = 0,
        max = 32,
        label = "Discovery slices",
        group = "Detector",
        description = "Horizontal band slices for incremental FOV discovery in tracked mode (0/1 = legacy periodic full-frame search; >=2 spreads discovery evenly across N frames to eliminate P99/MAX frame spikes)."
    )]
    pub discovery_slices: u8,
    #[port(
        default = 1,
        min = 1,
        max = 8,
        label = "Worker threads",
        group = "Detector",
        description = "BandExecutor worker count (1 = inline single-core; 2..=8 uses a persistent zero-alloc worker pool)."
    )]
    pub threads: u8,
    #[port(
        default = 0.1651,
        min = 0.000001,
        max = 1000.0,
        step = 0.0001,
        unit = "m",
        label = "Tag size",
        group = "Pose",
        description = "Physical black-square edge length of the tag, in metres (the default, 0.1651 m, is a 6.5 in tag)."
    )]
    pub tag_size_m: f64,
    #[port(
        default = 0,
        min = 0,
        max = 100,
        label = "LM refine iterations",
        group = "Pose",
        description = "0 uses ultra-fast closed-form f32 IPPE (<1 us/tag); >0 runs f64 Levenberg-Marquardt pose refinement in the distorted image."
    )]
    pub refine_iterations: u32,
    #[port(
        default = false,
        label = "Compute covariance",
        group = "Pose",
        description = "Compute 6x6 pose covariances (adds overhead; turn on when feeding fusion filters that consume covariance)."
    )]
    pub compute_covariance: bool,
    #[port(
        default = true,
        label = "Draw overlay",
        group = "Preview",
        description = "Render annotated preview onto annotated_frame (false passes input frame through zero-copy)."
    )]
    pub draw_overlay: bool,
    #[port(
        default = true,
        label = "Draw corner indices",
        group = "Preview",
        description = "Draw corner markers and 0..3 corner index labels on annotated_frame."
    )]
    pub draw_corner_indices: bool,
    #[port(
        default = true,
        label = "Draw tag IDs",
        group = "Preview",
        description = "Draw #<id> label badges on annotated_frame."
    )]
    pub draw_tag_ids: bool,
    #[port(
        default = true,
        label = "Draw 3D axes",
        group = "Preview",
        description = "Draw 3D X/Y/Z pose axes on annotated_frame when calibrated."
    )]
    pub draw_axes: bool,
    #[port(
        default = 0.08,
        min = 0.0001,
        max = 100.0,
        step = 0.01,
        unit = "m",
        label = "Axis length",
        group = "Preview",
        description = "Length of the 3D pose axes in metres."
    )]
    pub axis_length_m: f64,
    #[port(
        default = 2,
        min = 1,
        max = 8,
        label = "Label scale",
        group = "Preview",
        description = "5x7 bitmap font scale multiplier."
    )]
    pub label_scale: u32,
}

impl Default for AprilTagPoseConfig {
    fn default() -> Self {
        Self {
            family: Dictionary::AprilTag36h11,
            tracked: true,
            pyramid_level: 1,
            full_search_every: 12,
            discovery_slices: 6,
            threads: 1,
            tag_size_m: 0.1651,
            refine_iterations: 0,
            compute_covariance: false,
            draw_overlay: true,
            draw_corner_indices: true,
            draw_tag_ids: true,
            draw_axes: true,
            axis_length_m: 0.08,
            label_scale: 2,
        }
    }
}

const MAX_BAND_WORKERS: usize = 8;

enum NodeBandExecutor<'a> {
    Inline,
    Scoped(&'a ScopedThreadExecutor),
}

impl BandExecutor for NodeBandExecutor<'_> {
    #[inline]
    fn worker_count(&self) -> usize {
        match self {
            Self::Inline => 1,
            Self::Scoped(exec) => exec.worker_count(),
        }
    }

    #[inline]
    fn run_bands<F>(&self, total_rows: usize, f: F)
    where
        F: Fn(usize, Range<usize>) + Sync,
    {
        match self {
            Self::Inline => InlineExecutor.run_bands(total_rows, f),
            Self::Scoped(exec) => exec.run_bands(total_rows, f),
        }
    }

    #[inline]
    fn run_bands_mut<F>(&self, total_rows: usize, dst_stride: usize, dst: &mut [u8], f: F)
    where
        F: Fn(usize, Range<usize>, &mut [u8]) + Sync,
    {
        match self {
            Self::Inline => InlineExecutor.run_bands_mut(total_rows, dst_stride, dst, f),
            Self::Scoped(exec) => exec.run_bands_mut(total_rows, dst_stride, dst, f),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct DetectorKey {
    family: Dictionary,
    tracked: bool,
    pyramid_level: u8,
    full_search_every: u32,
    discovery_slices: u8,
}

struct UntrackedEngine {
    mask: ArucoMaskPrep,
    quads: CandidateQuadFinder,
    decoder: QuadDetectionDecoder,
    validator: MarkerValidator,
    refiner: CornerRefiner,
    runs: CompactRunImage,
    quad_out: ArucoQuads,
    subpixel_quads: InnerRefinedCorners,
    decoded: eidos_aruco::ArucoDetections,
    decoded_subpixel: InnerRefinedCorners,
    validated: ValidatedDetections,
    kept_subpixel: InnerRefinedCorners,
    refined: InnerRefinedCorners,
    level_buf: Option<FrameLease>,
    pyramid_level: u8,
}

impl UntrackedEngine {
    fn new(family: Dictionary, pyramid_level: u8) -> Self {
        let mask_cfg = MaskPrepConfig {
            pyramid_level,
            ..MaskPrepConfig::default()
        };
        let quad_cfg = QuadConfig::default();
        let decode_cfg = DecodeConfig {
            dictionary: family,
            validate: false,
            ..DecodeConfig::default()
        };
        let val_cfg = ValidateConfig {
            dictionary: family,
            ..ValidateConfig::default()
        };
        let ref_cfg = RefineConfig::default();
        let decoder = decode_cfg.decoder();
        let marker_cells = decoder.marker_cells();
        Self {
            mask: ArucoMaskPrep::new(mask_cfg.stage_config()),
            quads: CandidateQuadFinder::new(quad_cfg.stage_config()),
            decoder,
            validator: val_cfg.validator(),
            refiner: CornerRefiner::new(ref_cfg.stage_config()).with_marker_cells(marker_cells),
            runs: CompactRunImage::default(),
            quad_out: ArucoQuads::default(),
            subpixel_quads: InnerRefinedCorners::default(),
            decoded: eidos_aruco::ArucoDetections::default(),
            decoded_subpixel: InnerRefinedCorners::default(),
            validated: ValidatedDetections::default(),
            kept_subpixel: InnerRefinedCorners::default(),
            refined: InnerRefinedCorners::default(),
            level_buf: None,
            pyramid_level,
        }
    }

    fn marker_cells(&self) -> u8 {
        self.decoder.marker_cells()
    }

    fn run_with_executor(
        &mut self,
        frame: eidos_core::FrameRef<'_>,
        exec: &impl BandExecutor,
    ) -> Result<(), EidosError> {
        let (fw, fh) = frame_size(&frame);
        let shift = self.pyramid_level;
        if shift >= 1 && fw >= (1 << shift) && fh >= (1 << shift) {
            let can_fuse = (shift == 1 || shift == 2) && self.mask.radius() == 3;
            let (lw, lh) = if can_fuse
                && self
                    .mask
                    .apply_box_downscaled_runs_with_executor(
                        frame,
                        u32::from(shift),
                        &mut self.runs,
                        exec,
                    )
                    .is_ok()
            {
                (self.runs.width(), self.runs.height())
            } else {
                let need_alloc = self.level_buf.as_ref().is_none_or(|b| {
                    let (bw, bh) = frame_size(b);
                    bw != (fw >> shift) || bh != (fh >> shift)
                });
                if need_alloc {
                    self.level_buf = Some(box_downscale_luma_ref(frame, usize::from(shift))?);
                } else if let Some(buf) = self.level_buf.as_mut() {
                    box_downscale_luma_into_ref(frame, buf)?;
                }
                let level = self.level_buf.as_ref().expect("level_buf");
                let level_ref = eidos_core::FrameRef::from(level);
                self.mask
                    .apply_runs_with_executor(level_ref, &mut self.runs, exec)?;
                frame_size(level)
            };
            self.quads
                .apply_runs_into_with_executor(&self.runs, &mut self.quad_out, exec)?;
            let placement = PyramidPlacement {
                level: shift,
                width: lw,
                height: lh,
                frame_width: fw,
                frame_height: fh,
                ..PyramidPlacement::default()
            };
            subpixel_quads_to_frame(&self.quad_out, &placement, true, &mut self.subpixel_quads);
        } else {
            self.mask
                .apply_runs_with_executor(frame, &mut self.runs, exec)?;
            self.quads
                .apply_runs_into_with_executor(&self.runs, &mut self.quad_out, exec)?;
            let placement = PyramidPlacement {
                level: 0,
                width: fw,
                height: fh,
                frame_width: fw,
                frame_height: fh,
                ..PyramidPlacement::default()
            };
            subpixel_quads_to_frame(&self.quad_out, &placement, true, &mut self.subpixel_quads);
        }
        self.decoder.apply_subpixel_into_with_executor(
            DecodeSubpixelQuadsArgs {
                frame,
                quads: &self.subpixel_quads,
            },
            &mut self.decoded,
            &mut self.decoded_subpixel,
            exec,
        )?;
        self.validator.apply_subpixel_into_with_executor(
            MarkerValidateSubpixelArgs {
                frame,
                detections: &self.decoded,
                corners: &self.decoded_subpixel,
            },
            &mut self.validated,
            &mut self.kept_subpixel,
            exec,
        )?;
        self.refiner.apply_corners_into_with_executor(
            CornerRefineCornersArgs {
                frame,
                corners: &self.kept_subpixel,
            },
            &mut self.refined,
            exec,
        )?;
        Ok(())
    }
}

enum DetectorEngine {
    Tracked {
        detector: Box<TrackedTagDetector>,
        out: Box<TrackedTagOutput>,
        marker_cells: u8,
    },
    Untracked(Box<UntrackedEngine>),
}

struct BuiltMultiTag {
    known_tags: KnownTagPoses,
    estimator: MultiTagPoseEstimator,
}

#[derive(Default)]
pub struct AprilTagPoseState {
    det_key: Option<DetectorKey>,
    engine: Option<DetectorEngine>,
    band_exec: Option<(usize, ScopedThreadExecutor)>,
    f32_poses: Vec<TagPoseSolutionF32>,
    f64_estimator: Option<(f32, u32, TagPoseEstimator)>,
    multi_tag: Option<BuiltMultiTag>,
    detections_pool: OutputPool<Detections>,
    refined_pool: OutputPool<RefinedCorners>,
    poses_pool: OutputPool<TagPoses>,
    solutions_pool: OutputPool<TagPoseSolutions>,
    camera_pose_pool: OutputPool<MultiTagPose>,
    frame_pool: OverlayFramePool,
}

fn se3_from_f32(t: &eidos_calibration::Se3TransformF32) -> Se3Transform {
    let mut m = [[0.0f64; 3]; 3];
    for r in 0..3 {
        for c in 0..3 {
            m[r][c] = f64::from(t.rotation[r][c]);
        }
    }
    Se3Transform {
        rotation: RotationMatrix3 { m },
        translation: Translation3 {
            x: f64::from(t.translation[0]),
            y: f64::from(t.translation[1]),
            z: f64::from(t.translation[2]),
        },
    }
}

fn quat_xyzw_from_rot_f32(m: &[[f32; 3]; 3]) -> [f32; 4] {
    let trace = m[0][0] + m[1][1] + m[2][2];
    let (x, y, z, w) = if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        (
            (m[2][1] - m[1][2]) / s,
            (m[0][2] - m[2][0]) / s,
            (m[1][0] - m[0][1]) / s,
            0.25 * s,
        )
    } else if m[0][0] > m[1][1] && m[0][0] > m[2][2] {
        let s = (1.0 + m[0][0] - m[1][1] - m[2][2]).sqrt() * 2.0;
        (
            0.25 * s,
            (m[0][1] + m[1][0]) / s,
            (m[0][2] + m[2][0]) / s,
            (m[2][1] - m[1][2]) / s,
        )
    } else if m[1][1] > m[2][2] {
        let s = (1.0 + m[1][1] - m[0][0] - m[2][2]).sqrt() * 2.0;
        (
            (m[0][1] + m[1][0]) / s,
            0.25 * s,
            (m[1][2] + m[2][1]) / s,
            (m[0][2] - m[2][0]) / s,
        )
    } else {
        let s = (1.0 + m[2][2] - m[0][0] - m[1][1]).sqrt() * 2.0;
        (
            (m[0][2] + m[2][0]) / s,
            (m[1][2] + m[2][1]) / s,
            0.25 * s,
            (m[1][0] - m[0][1]) / s,
        )
    };
    let norm = (x * x + y * y + z * z + w * w).sqrt();
    if norm > 0.0 {
        [x / norm, y / norm, z / norm, w / norm]
    } else {
        [0.0, 0.0, 0.0, 1.0]
    }
}

/// Unified AprilTag/ArUco detector + 6-DOF tag pose + optional multi-tag
/// camera/rig pose + single-pass annotated preview node.
#[node(
    id = "eidos:detectors.apriltag_pose",
    summary = "Unified dropdown-ready AprilTag/ArUco detector, 6-DOF pose estimator, and single-pass annotated preview",
    inputs("frame", "camera", "known_tags", "extrinsics", config = AprilTagPoseConfig),
    outputs("annotated_frame", "detections", "refined_corners", "poses", "solutions", "camera_pose"),
    state(AprilTagPoseState),
    metrics(
        detect_ns = "ns",
        pose_ns = "ns",
        overlay_ns = "ns",
        detections = "count",
        poses = "count"
    ),
    shareable
)]
#[allow(clippy::type_complexity)]
pub fn apriltag_pose(
    ctx: &Ctx,
    frame: &StyxFrame,
    camera: Option<&CameraCalibration>,
    known_tags: Option<&KnownTagPoses>,
    extrinsics: Option<&CameraExtrinsics>,
    config: AprilTagPoseConfig,
    state: &mut AprilTagPoseState,
) -> Result<
    (
        StyxFrame,
        Arc<Detections>,
        Arc<RefinedCorners>,
        Arc<TagPoses>,
        Arc<TagPoseSolutions>,
        Arc<MultiTagPose>,
    ),
    Fault,
> {
    let stamp = FrameStamp::of(frame);
    let read = read_frame(frame).map_err(node_error)?;
    let frame_ref = read.frame_ref();
    let (fw, fh) = frame_size(&frame_ref);

    // 1. Ensure detector engine and optional BandExecutor match live config.
    let threads = usize::from(config.threads).clamp(1, MAX_BAND_WORKERS);
    if threads > 1 {
        let need_exec = state.band_exec.as_ref().is_none_or(|(n, _)| *n != threads);
        if need_exec {
            state.band_exec = Some((threads, ScopedThreadExecutor::symmetric(threads)));
        }
    } else {
        state.band_exec = None;
    }
    let exec = match state.band_exec.as_ref() {
        Some((_, scoped)) => NodeBandExecutor::Scoped(scoped),
        None => NodeBandExecutor::Inline,
    };

    let key = DetectorKey {
        family: config.family,
        tracked: config.tracked,
        pyramid_level: config.pyramid_level,
        full_search_every: config.full_search_every,
        discovery_slices: config.discovery_slices,
    };
    if state.det_key != Some(key) {
        state.engine = Some(if config.tracked {
            let group_cfg = TrackedGroupConfig {
                dictionary: config.family,
                pyramid_level: config.pyramid_level,
                full_search_every: config.full_search_every,
                ..TrackedGroupConfig::default()
            };
            let mut det = group_cfg.detector().with_level_shift(config.pyramid_level);
            if config.discovery_slices >= 2 {
                det = det.with_discovery_slices(config.discovery_slices);
                // Seed cold-start frame 0 across the full FOV once so single-frame
                // callers and startup streams lock immediately; frames 1..∞ use
                // spike-free incremental band-sliced discovery.
                det.request_full_search();
            }
            let marker_cells = group_cfg.decode().decoder().marker_cells();
            DetectorEngine::Tracked {
                detector: Box::new(det),
                out: Box::new(TrackedTagOutput::default()),
                marker_cells,
            }
        } else {
            DetectorEngine::Untracked(Box::new(UntrackedEngine::new(
                config.family,
                config.pyramid_level,
            )))
        });
        state.det_key = Some(key);
    }

    // 2. Run detection + sub-pixel corner refinement, filling pooled outputs directly.
    let engine = state.engine.as_mut().expect("detector engine");
    let (detections, refined_corners) = match engine {
        DetectorEngine::Tracked {
            detector,
            out,
            marker_cells,
        } => {
            ctx.timed(ApriltagPoseMetric::DetectNs, || {
                detector.apply_frame_into_with_executor(frame_ref, out, &exec)
            })
            .map_err(node_error)?;
            let mc = *marker_cells;
            let det = state.detections_pool.fill::<Fault>(
                || Ok(Detections::default()),
                |dst| {
                    dst.stamp = stamp;
                    dst.frame_width = fw;
                    dst.frame_height = fh;
                    dst.marker_cells = mc;
                    dst.family.clear();
                    dst.family.push_str(config.family.as_str());
                    dst.detections.items.clear();
                    dst.detections
                        .items
                        .extend_from_slice(&out.validated.kept.items);
                    dst.subpixel.items.clear();
                    dst.subpixel.items.extend_from_slice(&out.corners.items);
                    dst.refined.items.clear();
                    dst.refined.items.extend_from_slice(&out.refined.items);
                    compute_decision_margins(
                        frame_ref,
                        &dst.detections,
                        mc,
                        &mut dst.decision_margins,
                    );
                    Ok(())
                },
            )?;
            let refined = state.refined_pool.fill::<Fault>(
                || Ok(RefinedCorners::default()),
                |dst| {
                    dst.stamp = stamp;
                    dst.corners.items.clear();
                    dst.corners.items.extend_from_slice(&out.refined.items);
                    Ok(())
                },
            )?;
            (det, refined)
        }
        DetectorEngine::Untracked(untracked) => {
            ctx.timed(ApriltagPoseMetric::DetectNs, || {
                untracked.run_with_executor(frame_ref, &exec)
            })
            .map_err(node_error)?;
            let mc = untracked.marker_cells();
            let det = state.detections_pool.fill::<Fault>(
                || Ok(Detections::default()),
                |dst| {
                    dst.stamp = stamp;
                    dst.frame_width = fw;
                    dst.frame_height = fh;
                    dst.marker_cells = mc;
                    dst.family.clear();
                    dst.family.push_str(config.family.as_str());
                    dst.detections.items.clear();
                    dst.detections
                        .items
                        .extend_from_slice(&untracked.validated.kept.items);
                    dst.subpixel.items.clear();
                    dst.subpixel
                        .items
                        .extend_from_slice(&untracked.kept_subpixel.items);
                    dst.refined.items.clear();
                    dst.refined
                        .items
                        .extend_from_slice(&untracked.refined.items);
                    compute_decision_margins(
                        frame_ref,
                        &dst.detections,
                        mc,
                        &mut dst.decision_margins,
                    );
                    Ok(())
                },
            )?;
            let refined = state.refined_pool.fill::<Fault>(
                || Ok(RefinedCorners::default()),
                |dst| {
                    dst.stamp = stamp;
                    dst.corners.items.clear();
                    dst.corners
                        .items
                        .extend_from_slice(&untracked.refined.items);
                    Ok(())
                },
            )?;
            (det, refined)
        }
    };

    // 3. Solve per-tag 6-DOF poses (ultra-fast f32 IPPE when refine_iterations == 0,
    //    or full f64 IPPE + LM refinement when refine_iterations > 0).
    let cam = camera.copied().unwrap_or_default();
    let cam_status = cam.status_for(fw, fh);
    let cal = if cam_status == CalibrationStatus::ImageSizeMismatch {
        CameraCalibration::default().calibration()
    } else {
        cam.calibration()
    };
    let tag_size_f32 = config.tag_size_m as f32;
    let calibrated = cam_status == CalibrationStatus::Calibrated;

    let (poses, solutions) = if !calibrated || detections.detections.items.is_empty() {
        let sol = state.solutions_pool.fill::<Fault>(
            || Ok(TagPoseSolutions::default()),
            |out| {
                out.stamp = stamp;
                out.solutions.status = cam_status;
                out.solutions.items.clear();
                out.covariances.clear();
                out.alternative_covariances.clear();
                Ok(())
            },
        )?;
        let pos = state.poses_pool.fill::<Fault>(
            || Ok(TagPoses::default()),
            |out| {
                out.stamp = stamp;
                out.poses.items.clear();
                out.covariances.clear();
                out.family.clear();
                out.family.push_str(config.family.as_str());
                out.corners.clear();
                out.reprojection_errors.clear();
                out.ambiguities.clear();
                out.decision_margins.clear();
                Ok(())
            },
        )?;
        (pos, sol)
    } else if config.refine_iterations == 0 && !config.compute_covariance {
        let cal_f32 = CameraCalibrationF32::from_calibration(&cal);
        ctx.timed(ApriltagPoseMetric::PoseNs, || {
            estimate_tag_poses_f32_with_executor(
                &detections.detections,
                Some(&refined_corners.corners),
                &cal_f32,
                tag_size_f32,
                &exec,
                &mut state.f32_poses,
            )
        })
        .map_err(node_error)?;
        let f32_items = &state.f32_poses;
        let sol = state.solutions_pool.fill::<Fault>(
            || Ok(TagPoseSolutions::default()),
            |out| {
                out.stamp = stamp;
                out.solutions.status = CalibrationStatus::Calibrated;
                out.solutions.items.clear();
                out.covariances.clear();
                out.alternative_covariances.clear();
                for item in f32_items {
                    let best = PoseCandidate {
                        camera_from_object: se3_from_f32(&item.solution.best.camera_from_object),
                        rms_px: f64::from(item.solution.best.rms_px),
                    };
                    let alternative = item.solution.alternative.map(|alt| PoseCandidate {
                        camera_from_object: se3_from_f32(&alt.camera_from_object),
                        rms_px: f64::from(alt.rms_px),
                    });
                    out.solutions.items.push(TagPoseSolution {
                        id: item.id,
                        corners: item.corners.map(|c| PixelCoordinate {
                            u: f64::from(c[0]),
                            v: f64::from(c[1]),
                        }),
                        solution: SquarePoseSolution {
                            best,
                            alternative,
                            ambiguity: f64::from(item.solution.ambiguity),
                        },
                    });
                }
                Ok(())
            },
        )?;
        let pos = state.poses_pool.fill::<Fault>(
            || Ok(TagPoses::default()),
            |out| {
                out.stamp = stamp;
                out.poses.items.clear();
                out.covariances.clear();
                out.family.clear();
                out.family.push_str(config.family.as_str());
                out.corners.clear();
                out.reprojection_errors.clear();
                out.ambiguities.clear();
                out.decision_margins.clear();
                for (pose_idx, item) in f32_items.iter().enumerate() {
                    let t = item.solution.best.camera_from_object.translation;
                    out.poses.items.push(TagPose {
                        id: item.id,
                        translation: t,
                        rotation: quat_xyzw_from_rot_f32(
                            &item.solution.best.camera_from_object.rotation,
                        ),
                    });
                    out.corners.push(item.corners);
                    out.reprojection_errors.push(item.solution.best.rms_px);
                    out.ambiguities.push(item.solution.ambiguity);
                    let margin = if detections
                        .detections
                        .items
                        .get(pose_idx)
                        .is_some_and(|d| d.id == item.id)
                    {
                        detections
                            .decision_margins
                            .get(pose_idx)
                            .copied()
                            .unwrap_or(0.0)
                    } else {
                        detections
                            .detections
                            .items
                            .iter()
                            .position(|d| d.id == item.id)
                            .and_then(|idx| detections.decision_margins.get(idx).copied())
                            .unwrap_or(0.0)
                    };
                    out.decision_margins.push(margin);
                }
                Ok(())
            },
        )?;
        (pos, sol)
    } else {
        let need_est = state.f64_estimator.as_ref().is_none_or(|(sz, it, _)| {
            (*sz - tag_size_f32).abs() > 1e-9 || *it != config.refine_iterations
        });
        if need_est {
            let est = TagPoseEstimator::new(tag_size_f32).with_refine(PnpRefineConfig {
                max_iterations: config.refine_iterations,
                ..PnpRefineConfig::default()
            });
            state.f64_estimator = Some((tag_size_f32, config.refine_iterations, est));
        }
        let (_, _, estimator) = state.f64_estimator.as_mut().expect("f64 estimator");
        let uncertainty = PoseUncertainty::default();
        let sol = state
            .solutions_pool
            .fill(
                || Ok(TagPoseSolutions::default()),
                |out| {
                    out.stamp = stamp;
                    estimator.apply_solutions_into(
                        TagCornersArgs {
                            detections: &detections.detections,
                            corners: Some(&refined_corners.corners),
                            calibration: &cal,
                        },
                        &mut out.solutions,
                    )?;
                    out.covariances.clear();
                    out.alternative_covariances.clear();
                    if config.compute_covariance {
                        for item in &out.solutions.items {
                            let (best, alt) = item.covariances_with(
                                &cal,
                                tag_size_f32,
                                item.residual_corner_sigma_px(),
                                &uncertainty,
                            );
                            out.covariances.push(best.map(|cov| {
                                let t = item.camera_from_tag_best().translation;
                                eidos_aruco::left_perturbation_covariance(&cov, [t.x, t.y, t.z])
                            }));
                            out.alternative_covariances.push(alt.and_then(|cov| {
                                item.camera_from_tag_alternative().map(|p| {
                                    let t = p.translation;
                                    eidos_aruco::left_perturbation_covariance(&cov, [t.x, t.y, t.z])
                                })
                            }));
                        }
                    }
                    Ok::<(), EidosError>(())
                },
            )
            .map_err(node_error)?;
        let pos = state.poses_pool.fill::<Fault>(
            || Ok(TagPoses::default()),
            |out| {
                out.stamp = stamp;
                out.poses.items.clear();
                out.poses
                    .items
                    .extend(sol.solutions.items.iter().map(TagPoseSolution::tag_pose));
                out.covariances.clear();
                out.covariances.extend(sol.covariances.iter().cloned());
                out.family.clear();
                out.family.push_str(config.family.as_str());
                out.corners.clear();
                out.reprojection_errors.clear();
                out.ambiguities.clear();
                out.decision_margins.clear();
                for s in &sol.solutions.items {
                    out.corners
                        .push(s.corners.map(|c| [c.u as f32, c.v as f32]));
                    out.reprojection_errors
                        .push(s.reprojection_error_px() as f32);
                    out.ambiguities.push(s.ambiguity() as f32);
                    let margin = detections
                        .detections
                        .items
                        .iter()
                        .position(|d| d.id == s.id)
                        .and_then(|idx| detections.decision_margins.get(idx).copied())
                        .unwrap_or(0.0);
                    out.decision_margins.push(margin);
                }
                Ok(())
            },
        )?;
        (pos, sol)
    };

    // 4. Optional multi-tag camera/rig pose in the known tags' reference frame when `known_tags` is wired.
    let camera_pose = if let Some(known) = known_tags
        && calibrated
        && !detections.detections.items.is_empty()
    {
        let stale = state
            .multi_tag
            .as_ref()
            .is_none_or(|b| b.known_tags != *known);
        if stale {
            let cfg = MultiTagPoseConfig::default().solver_config();
            state.multi_tag = Some(BuiltMultiTag {
                known_tags: known.clone(),
                estimator: MultiTagPoseEstimator::new(known.to_known_tags(), cfg),
            });
        }
        let built = state.multi_tag.as_mut().expect("multi_tag");
        let ext = extrinsics.map(CameraExtrinsics::extrinsics);
        state
            .camera_pose_pool
            .fill(
                || Ok(MultiTagPose::default()),
                |out| {
                    out.stamp = stamp;
                    built.estimator.apply_into(
                        MultiTagPoseArgs {
                            tags: TagCornersArgs {
                                detections: &detections.detections,
                                corners: Some(&refined_corners.corners),
                                calibration: &cal,
                            },
                            extrinsics: ext.as_ref(),
                        },
                        &mut out.pose,
                    )?;
                    out.covariance = None;
                    out.corners = CornerSource::Refined;
                    Ok::<(), EidosError>(())
                },
            )
            .map_err(node_error)?
    } else {
        state.camera_pose_pool.fill::<Fault>(
            || Ok(MultiTagPose::default()),
            |out| {
                out.stamp = stamp;
                out.pose.valid = false;
                out.pose.status = cam_status;
                out.pose.tags.clear();
                out.covariance = None;
                out.corners = CornerSource::None;
                Ok(())
            },
        )?
    };

    // 5. Annotated preview frame (single pass when draw_overlay is enabled and
    //    at least one tag is detected; zero-copy pass-through otherwise).
    let annotated_frame = ctx.timed(ApriltagPoseMetric::OverlayNs, || {
        if config.draw_overlay && !detections.detections.items.is_empty() {
            let mut dst = state.frame_pool.acquire(frame_ref).map_err(node_error)?;
            let style = TagOverlayStyle {
                draw_corner_indices: config.draw_corner_indices,
                draw_tag_ids: config.draw_tag_ids,
                draw_axes: config.draw_axes && calibrated,
                label_scale: config.label_scale.max(1),
                axes: PoseAxesStyle {
                    axis_length: config.axis_length_m,
                    head_len: 5,
                    ..PoseAxesStyle::default()
                },
                ..TagOverlayStyle::default()
            };
            let mut drawer = TagOverlayDrawer::new(style, draw_config_with_thickness(1));
            drawer
                .apply(TagOverlayArgs {
                    frame: &mut dst,
                    detections: &detections.detections,
                    refined_corners: Some(&refined_corners.corners),
                    poses: Some(&poses.poses),
                    calibration: calibrated.then_some(cal),
                })
                .map_err(node_error)?;
            state.frame_pool.finish(dst)
        } else {
            Ok(frame.clone())
        }
    })?;
    ctx.metric(
        ApriltagPoseMetric::Detections,
        detections.detections.items.len() as u64,
    );
    ctx.metric(ApriltagPoseMetric::Poses, poses.poses.items.len() as u64);

    Ok((
        annotated_frame,
        detections,
        refined_corners,
        poses,
        solutions,
        camera_pose,
    ))
}

#[inline]
fn finite_f32(v: f32) -> f32 {
    if v.is_finite() { v } else { 0.0 }
}

/// Formats `detections` and optional `poses` as a compact valid JSON string
/// suitable for scalar `str` IPC peeking over stock `daedalusd`.
pub fn format_apriltag_json(detections: &Detections, poses: Option<&TagPoses>) -> String {
    format_apriltag_json_with_camera_pose(detections, poses, None)
}

/// Formats `detections`, optional `poses`, and optional `camera_pose` as a
/// compact valid JSON string suitable for scalar `str` IPC peeking over stock
/// `daedalusd`. When `camera_pose` is `Some`, emits a `"robot_pose"` object;
/// when `None`, omits `"robot_pose"` for backwards compatibility.
pub fn format_apriltag_json_with_camera_pose(
    detections: &Detections,
    poses: Option<&TagPoses>,
    camera_pose: Option<&MultiTagPose>,
) -> String {
    format_apriltag_json_with_fusion_status(detections, poses, camera_pose, None)
}

/// Formats `detections`, optional `poses`, optional `camera_pose`, and optional
/// `fusion_status` (from `eidos:localization.imu_fuse`) as a compact valid JSON
/// string. When `fusion_status` is `Some` and non-empty, `"robot_pose"` includes
/// `"source"` and `"imu_fused"`; when `None`, both fields are omitted for
/// backwards compatibility.
pub fn format_apriltag_json_with_fusion_status(
    detections: &Detections,
    poses: Option<&TagPoses>,
    camera_pose: Option<&MultiTagPose>,
    fusion_status: Option<&str>,
) -> String {
    let fusion_status = fusion_status.filter(|s| !s.is_empty());
    let det_count = detections.detections.items.len();
    let pose_count = poses.map_or(0, |p| p.poses.items.len());
    let extra = if camera_pose.is_some() { 384 } else { 0 };
    let mut out = String::with_capacity(160 + det_count * 224 + pose_count * 224 + extra);

    let family = if !detections.family.is_empty() {
        detections.family.as_str()
    } else {
        poses.map_or("", |p| p.family.as_str())
    };
    let use_subpixel = detections.subpixel.items.len() == det_count;

    // The source frame's stamp first: a host pairs the detections with that
    // frame (its preview among them) by `timestamp_ns`; `sequence` counts the
    // camera's dropped frames.
    out.push_str("{\"timestamp_ns\":");
    fast_fmt::push_u64(&mut out, detections.stamp.timestamp_ns);
    out.push_str(",\"sequence\":");
    fast_fmt::push_u64(&mut out, detections.stamp.sequence);
    out.push_str(",\"frame_width\":");
    fast_fmt::push_u32(&mut out, detections.frame_width);
    out.push_str(",\"frame_height\":");
    fast_fmt::push_u32(&mut out, detections.frame_height);
    out.push_str(",\"family\":");
    fast_fmt::push_json_str(&mut out, family);
    out.push_str(",\"detections\":[");

    for (idx, det) in detections.detections.items.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        let corners: [[f32; 2]; 4] = if use_subpixel {
            detections.subpixel.items[idx]
                .corners
                .map(|c| [finite_f32(c.x), finite_f32(c.y)])
        } else {
            det.quad.corners.map(|c| [c.x as f32, c.y as f32])
        };
        let margin = finite_f32(detections.decision_margins.get(idx).copied().unwrap_or(0.0));
        out.push_str("{\"id\":");
        fast_fmt::push_u32(&mut out, det.id);
        out.push_str(",\"corners\":[");
        for (ci, [cx, cy]) in corners.iter().enumerate() {
            if ci > 0 {
                out.push(',');
            }
            out.push('[');
            fast_fmt::push_f32_fixed(&mut out, *cx, 4);
            out.push(',');
            fast_fmt::push_f32_fixed(&mut out, *cy, 4);
            out.push(']');
        }
        out.push_str("],\"decision_margin\":");
        fast_fmt::push_f32_fixed(&mut out, margin, 3);
        out.push_str(",\"hamming\":");
        fast_fmt::push_u8(&mut out, det.hamming_distance);
        out.push('}');
    }

    out.push_str("],\"poses\":[");
    if let Some(poses) = poses {
        for (idx, pose) in poses.poses.items.iter().enumerate() {
            if idx > 0 {
                out.push(',');
            }
            let [tx, ty, tz] = pose.translation.map(finite_f32);
            // `TagPose.rotation` is `[x, y, z, w]`; JSON `"quat"` is `[w, x, y, z]`.
            let [qx, qy, qz, qw] = pose.rotation.map(finite_f32);
            let reproj = finite_f32(poses.reprojection_errors.get(idx).copied().unwrap_or(0.0));
            let ambiguity = finite_f32(poses.ambiguities.get(idx).copied().unwrap_or(0.0));
            out.push_str("{\"id\":");
            fast_fmt::push_u32(&mut out, pose.id);
            out.push_str(",\"translation\":[");
            fast_fmt::push_f32_fixed(&mut out, tx, 4);
            out.push(',');
            fast_fmt::push_f32_fixed(&mut out, ty, 4);
            out.push(',');
            fast_fmt::push_f32_fixed(&mut out, tz, 4);
            out.push_str("],\"quat\":[");
            fast_fmt::push_f32_fixed(&mut out, qw, 5);
            out.push(',');
            fast_fmt::push_f32_fixed(&mut out, qx, 5);
            out.push(',');
            fast_fmt::push_f32_fixed(&mut out, qy, 5);
            out.push(',');
            fast_fmt::push_f32_fixed(&mut out, qz, 5);
            out.push_str("],\"reprojection_error\":");
            fast_fmt::push_f32_fixed(&mut out, reproj, 4);
            out.push_str(",\"ambiguity\":");
            fast_fmt::push_f32_fixed(&mut out, ambiguity, 4);
            out.push('}');
        }
    }
    out.push(']');

    if let Some(mp) = camera_pose {
        out.push_str(",\"robot_pose\":");
        if mp.pose.valid {
            let (frame_name, se3) = match mp.pose.reference_from_rig {
                Some(rig) => ("rig", rig),
                None => ("camera", mp.pose.reference_from_camera),
            };
            let q = eidos_calibration::se3_quaternion(&se3);
            out.push_str("{\"valid\":true,\"frame\":\"");
            out.push_str(frame_name);
            out.push_str("\",\"translation\":[");
            fast_fmt::push_f64_fixed(&mut out, se3.translation.x, 7);
            out.push(',');
            fast_fmt::push_f64_fixed(&mut out, se3.translation.y, 7);
            out.push(',');
            fast_fmt::push_f64_fixed(&mut out, se3.translation.z, 7);
            out.push_str("],\"quat\":[");
            fast_fmt::push_f64_fixed(&mut out, q.w, 7);
            out.push(',');
            fast_fmt::push_f64_fixed(&mut out, q.x, 7);
            out.push(',');
            fast_fmt::push_f64_fixed(&mut out, q.y, 7);
            out.push(',');
            fast_fmt::push_f64_fixed(&mut out, q.z, 7);
            out.push_str("],\"rms_px\":");
            fast_fmt::push_f64_fixed(&mut out, mp.pose.rms_px, 6);
            out.push_str(",\"ambiguity\":");
            fast_fmt::push_f64_fixed(&mut out, mp.pose.ambiguity, 6);
            out.push_str(",\"inlier_tags\":");
            fast_fmt::push_u32(&mut out, mp.pose.inlier_tags);
            out.push_str(",\"inlier_ids\":[");
            let mut first = true;
            for tag in &mp.pose.tags {
                if tag.inlier {
                    if !first {
                        out.push(',');
                    }
                    first = false;
                    fast_fmt::push_u32(&mut out, tag.id);
                }
            }
            out.push_str("],\"outlier_ids\":[");
            let mut first = true;
            for tag in &mp.pose.tags {
                if !tag.inlier {
                    if !first {
                        out.push(',');
                    }
                    first = false;
                    fast_fmt::push_u32(&mut out, tag.id);
                }
            }
            out.push(']');
            if let Some(status) = fusion_status {
                let imu_fused =
                    matches!(status, "vision+imu" | "imu_coast") || status.contains("IMU");
                out.push_str(",\"source\":");
                fast_fmt::push_json_str(&mut out, status);
                out.push_str(if imu_fused {
                    ",\"imu_fused\":true"
                } else {
                    ",\"imu_fused\":false"
                });
            }
            out.push('}');
        } else {
            out.push_str("{\"valid\":false,\"status\":\"");
            out.push_str(mp.pose.status.name());
            out.push_str("\",\"inlier_tags\":0");
            if let Some(status) = fusion_status {
                let imu_fused =
                    matches!(status, "vision+imu" | "imu_coast") || status.contains("IMU");
                out.push_str(",\"source\":");
                fast_fmt::push_json_str(&mut out, status);
                out.push_str(if imu_fused {
                    ",\"imu_fused\":true"
                } else {
                    ",\"imu_fused\":false"
                });
            }
            out.push('}');
        }
    }

    out.push('}');
    out
}

/// Exports AprilTag/ArUco detections, optional 6-DOF tag poses, optional
/// multi-tag camera/rig localization pose, and optional IMU fusion status as a
/// compact JSON string (`str`), natively peekable over stock `daedalusd` IPC.
#[node(
    id = "eidos:export.apriltag_json",
    summary = "Exports AprilTag/ArUco detections, optional 6-DOF poses, and optional multi-tag camera/rig pose as a compact JSON string",
    inputs("detections", "poses", "camera_pose", "fusion_status"),
    outputs("json"),
    shareable
)]
pub fn apriltag_json(
    detections: &Detections,
    poses: Option<&TagPoses>,
    camera_pose: Option<&MultiTagPose>,
    fusion_status: Option<&String>,
) -> String {
    format_apriltag_json_with_fusion_status(
        detections,
        poses,
        camera_pose,
        fusion_status.map(String::as_str),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use eidos_aruco::{ArucoDetection2d, ArucoQuad, PointF, PointI, RefinedQuad};

    #[test]
    fn apriltag_json_serializes_subpixel_detections_and_wxyz_poses() {
        let mut detections = Detections {
            stamp: FrameStamp {
                timestamp_ns: 987_654_321_012,
                sequence: 4_242,
            },
            frame_width: 640,
            frame_height: 400,
            marker_cells: 6,
            family: "apriltag_36h11".to_owned(),
            ..Detections::default()
        };
        detections.detections.items.push(ArucoDetection2d {
            id: 7,
            rotation: 0,
            hamming_distance: 1,
            quad: ArucoQuad {
                corners: [
                    PointI { x: 10, y: 20 },
                    PointI { x: 50, y: 20 },
                    PointI { x: 50, y: 60 },
                    PointI { x: 10, y: 60 },
                ],
            },
        });
        detections.subpixel.items.push(RefinedQuad {
            corners: [
                PointF { x: 10.25, y: 20.5 },
                PointF { x: 50.25, y: 20.5 },
                PointF { x: 50.25, y: 60.5 },
                PointF { x: 10.25, y: 60.5 },
            ],
            refined: true,
        });
        detections.decision_margins.push(82.5);

        let mut poses = TagPoses {
            family: "apriltag_36h11".to_owned(),
            ..TagPoses::default()
        };
        poses.poses.items.push(TagPose {
            id: 7,
            translation: [0.1, -0.2, 1.5],
            rotation: [0.0, 0.25, 0.0, 0.9682458],
        });
        poses.reprojection_errors.push(0.21);
        poses.ambiguities.push(0.04);

        let json = apriltag_json(&detections, Some(&poses), None, None);
        let parsed: serde_json::Value =
            serde_json::from_str(&json).expect("output must be valid JSON");
        assert!(
            parsed.get("robot_pose").is_none(),
            "camera_pose = None must omit robot_pose"
        );
        assert_eq!(parsed["timestamp_ns"], 987_654_321_012_u64);
        assert_eq!(parsed["sequence"], 4_242);
        assert_eq!(parsed["frame_width"], 640);
        assert_eq!(parsed["frame_height"], 400);
        assert_eq!(parsed["family"], "apriltag_36h11");
        assert_eq!(parsed["detections"][0]["id"], 7);
        assert_eq!(parsed["detections"][0]["corners"][0][0], 10.25);
        assert_eq!(parsed["detections"][0]["corners"][0][1], 20.5);
        assert_eq!(parsed["detections"][0]["decision_margin"], 82.5);
        assert_eq!(parsed["detections"][0]["hamming"], 1);
        assert_eq!(parsed["poses"][0]["id"], 7);
        let t = parsed["poses"][0]["translation"].as_array().unwrap();
        assert!((t[0].as_f64().unwrap() - 0.1).abs() < 1e-6);
        assert!((t[1].as_f64().unwrap() - (-0.2)).abs() < 1e-6);
        assert!((t[2].as_f64().unwrap() - 1.5).abs() < 1e-6);
        // Verify [w, x, y, z] quaternion ordering in JSON.
        let q = parsed["poses"][0]["quat"].as_array().unwrap();
        assert!((q[0].as_f64().unwrap() - 0.9682458).abs() < 1e-5);
        assert!((q[1].as_f64().unwrap() - 0.0).abs() < 1e-6);
        assert!((q[2].as_f64().unwrap() - 0.25).abs() < 1e-6);
        assert!((q[3].as_f64().unwrap() - 0.0).abs() < 1e-6);
        assert!((parsed["poses"][0]["reprojection_error"].as_f64().unwrap() - 0.21).abs() < 1e-5);
        assert!((parsed["poses"][0]["ambiguity"].as_f64().unwrap() - 0.04).abs() < 1e-5);

        // Fallback to integer corners & empty poses when poses = None.
        detections.subpixel.items.clear();
        let json_no_pose = apriltag_json(&detections, None, None, None);
        let parsed2: serde_json::Value =
            serde_json::from_str(&json_no_pose).expect("valid JSON without poses");
        assert_eq!(parsed2["detections"][0]["corners"][0][0], 10.0);
        assert_eq!(parsed2["poses"].as_array().unwrap().len(), 0);
        assert!(parsed2.get("robot_pose").is_none());

        // Valid multi-tag pose (camera frame, then rig frame).
        let id_rot = RotationMatrix3 {
            m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        };
        let id_se3 = Se3Transform {
            rotation: id_rot,
            translation: Translation3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
        };
        let dummy_single = SquarePoseSolution {
            best: PoseCandidate {
                camera_from_object: id_se3,
                rms_px: 0.0,
            },
            alternative: None,
            ambiguity: 0.0,
        };
        let cam_se3 = Se3Transform {
            rotation: id_rot,
            translation: Translation3 {
                x: 1.25,
                y: -0.5,
                z: 0.75,
            },
        };
        let rig_se3 = Se3Transform {
            rotation: id_rot,
            translation: Translation3 {
                x: 2.0,
                y: 3.0,
                z: 0.25,
            },
        };
        let mut mp = MultiTagPose::default();
        mp.pose.status = CalibrationStatus::Calibrated;
        mp.pose.valid = true;
        mp.pose.reference_from_camera = cam_se3;
        mp.pose.reference_from_rig = None;
        mp.pose.rms_px = 0.42;
        mp.pose.ambiguity = 0.07;
        mp.pose.inlier_tags = 2;
        mp.pose.tags.push(eidos_calibration::MultiTagTagPose {
            id: 7,
            single: dummy_single,
            camera_from_tag: id_se3,
            rms_px: 0.3,
            inlier: true,
        });
        mp.pose.tags.push(eidos_calibration::MultiTagTagPose {
            id: 11,
            single: dummy_single,
            camera_from_tag: id_se3,
            rms_px: 8.5,
            inlier: false,
        });
        mp.pose.tags.push(eidos_calibration::MultiTagTagPose {
            id: 12,
            single: dummy_single,
            camera_from_tag: id_se3,
            rms_px: 0.5,
            inlier: true,
        });
        let parsed_cam: serde_json::Value =
            serde_json::from_str(&apriltag_json(&detections, Some(&poses), Some(&mp), None))
                .expect("valid JSON with camera robot_pose");
        let rp = &parsed_cam["robot_pose"];
        assert_eq!(rp["valid"], true);
        assert_eq!(rp["frame"], "camera");
        let rp_t: Vec<f64> = rp["translation"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_f64().unwrap())
            .collect();
        assert_eq!(rp_t, vec![1.25, -0.5, 0.75]);
        let rp_q: Vec<f64> = rp["quat"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_f64().unwrap())
            .collect();
        assert_eq!(rp_q, vec![1.0, 0.0, 0.0, 0.0]);
        assert!((rp["rms_px"].as_f64().unwrap() - 0.42).abs() < 1e-9);
        assert!((rp["ambiguity"].as_f64().unwrap() - 0.07).abs() < 1e-9);
        assert_eq!(rp["inlier_tags"], 2);
        assert_eq!(rp["inlier_ids"], serde_json::json!([7, 12]));
        assert_eq!(rp["outlier_ids"], serde_json::json!([11]));

        // Prefer reference_from_rig with frame = "rig" when present.
        mp.pose.reference_from_rig = Some(rig_se3);
        let parsed_rig: serde_json::Value =
            serde_json::from_str(&apriltag_json(&detections, Some(&poses), Some(&mp), None))
                .expect("valid JSON with rig robot_pose");
        assert_eq!(parsed_rig["robot_pose"]["frame"], "rig");
        let rig_t: Vec<f64> = parsed_rig["robot_pose"]["translation"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_f64().unwrap())
            .collect();
        assert_eq!(rig_t, vec![2.0, 3.0, 0.25]);

        // Invalid multi-tag pose emits status + valid: false + inlier_tags: 0.
        for (status, name) in [
            (CalibrationStatus::Calibrated, "calibrated"),
            (CalibrationStatus::Uncalibrated, "uncalibrated"),
            (CalibrationStatus::ImageSizeMismatch, "image_size_mismatch"),
        ] {
            let mut inv = MultiTagPose::default();
            inv.pose.valid = false;
            inv.pose.status = status;
            let parsed_inv: serde_json::Value =
                serde_json::from_str(&apriltag_json(&detections, None, Some(&inv), None))
                    .expect("valid JSON with invalid robot_pose");
            assert_eq!(
                parsed_inv["robot_pose"],
                serde_json::json!({
                    "valid": false,
                    "status": name,
                    "inlier_tags": 0,
                })
            );
        }
    }
}
