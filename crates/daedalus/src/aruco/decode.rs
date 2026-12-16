//! Stages 3 to 5: decode, marker validation and sub-pixel corners, all on
//! the full-resolution frame (pose is in `pose.rs`).

use std::sync::Arc;

use daedalus::prelude::{NodeConfig, node};
use daedalus_cpu_author::{Ctx, Fault, Timed};
use eidos_aruco::{
    CornerRefineArgs, CornerRefineCornersArgs, CornerRefiner, CornerRefinerConfig, DecodeQuadsArgs,
    DecodeSubpixelQuadsArgs, MarkerValidateArgs, MarkerValidateSubpixelArgs,
    MarkerValidationConfig, MarkerValidator, QuadDecodePolicy, QuadDetectionDecoder,
    ValidatedDetections, dictionary,
};
use eidos_core::{FourCc, FrameRef};

use super::OverlayFramePool;
use super::params::{Dictionary, InputTransferSetting, Sampler};
use crate::frames::{StyxFrame, read_frame};
use crate::support::{CachedStage, OutputPool, frame_size, node_error};
use crate::types::{Detections, FrameStamp, Quads, RefinedCorners, RejectedMarkers};
use eidos_draw::{DrawConfig, TagOverlayArgs, TagOverlayDrawer, TagOverlayStyle};

/// Errors when `frame` is not the frame the coordinates refer to.
fn check_frame(ctx: &Ctx, frame: FrameRef<'_>, width: u32, height: u32) -> Result<(), Fault> {
    if frame_size(&frame) == (width, height) {
        Ok(())
    } else {
        ctx.detail_fmt(format_args!(
            "frame is {:?} but the markers are in a {width}x{height} frame",
            frame_size(&frame)
        ));
        Err(Fault {
            code: 1,
            reason: "frame size does not match marker coordinates",
        })
    }
}

/// Computes per-detection bit-cell decision margin in luma units (`[0.0, 128.0]`)
/// directly from `frame`'s luma plane (or packed RGB/BGR luma approximation)
/// with zero heap allocations once `out` has capacity.
pub(crate) fn compute_decision_margins(
    frame: FrameRef<'_>,
    detections: &eidos_aruco::ArucoDetections,
    marker_cells: u8,
    out: &mut Vec<f32>,
) {
    out.clear();
    if detections.items.is_empty() {
        return;
    }
    let Ok(rows) = frame.visible_rows(0) else {
        out.resize(detections.items.len(), 0.0);
        return;
    };
    let h = rows.len() as i32;
    let w = rows.row(0).map_or(0, |r| r.data().len()) as i32;
    if w <= 0 || h <= 0 {
        out.resize(detections.items.len(), 0.0);
        return;
    }
    let fourcc = frame.descriptor().fourcc;
    let (step, is_bgr) = match fourcc {
        FourCc::R8 | FourCc::GREY | FourCc::NV12 | FourCc::NV21 | FourCc::I420 => (1usize, false),
        FourCc::RG24 | FourCc::RGB3 => (3usize, false),
        FourCc::BG24 | FourCc::BGR3 => (3usize, true),
        FourCc::RGBA => (4usize, false),
        FourCc::BGRA => (4usize, true),
        _ => (1usize, false),
    };
    let px_w = w / step as i32;
    if px_w <= 0 {
        out.resize(detections.items.len(), 0.0);
        return;
    }
    let cells = marker_cells.clamp(4, 10) as usize;
    let inv_cells = 1.0f32 / cells as f32;
    let mut samples = [0u8; 64];

    for det in &detections.items {
        let c = det.quad.corners;
        let (x0, y0) = (c[0].x as f32, c[0].y as f32);
        let (x1, y1) = (c[1].x as f32, c[1].y as f32);
        let (x2, y2) = (c[2].x as f32, c[2].y as f32);
        let (x3, y3) = (c[3].x as f32, c[3].y as f32);
        let mut count = 0usize;
        let mut sum = 0u32;
        for gy in 1..cells.saturating_sub(1) {
            let v = (gy as f32 + 0.5) * inv_cells;
            let omv = 1.0 - v;
            for gx in 1..cells.saturating_sub(1) {
                if count >= samples.len() {
                    break;
                }
                let u = (gx as f32 + 0.5) * inv_cells;
                let omu = 1.0 - u;
                let fx = omu * omv * x0 + u * omv * x1 + u * v * x2 + omu * v * x3;
                let fy = omu * omv * y0 + u * omv * y1 + u * v * y2 + omu * v * y3;
                let ix = (fx.round() as i32).clamp(0, px_w - 1) as usize;
                let iy = (fy.round() as i32).clamp(0, h - 1) as usize;
                let luma = if let Some(row) = rows.row(iy) {
                    let data = row.data();
                    if step == 1 {
                        data[ix]
                    } else {
                        let base = ix * step;
                        let (r, g, b) = if is_bgr {
                            (data[base + 2], data[base + 1], data[base])
                        } else {
                            (data[base], data[base + 1], data[base + 2])
                        };
                        ((u32::from(r) * 77 + u32::from(g) * 150 + u32::from(b) * 29) >> 8) as u8
                    }
                } else {
                    0
                };
                samples[count] = luma;
                sum += u32::from(luma);
                count += 1;
            }
        }
        if count == 0 {
            out.push(0.0);
            continue;
        }
        let thresh = (sum / count as u32) as u8;
        let mut dark_sum = 0u32;
        let mut dark_n = 0u32;
        let mut light_sum = 0u32;
        let mut light_n = 0u32;
        for &val in &samples[..count] {
            if val <= thresh {
                dark_sum += u32::from(val);
                dark_n += 1;
            } else {
                light_sum += u32::from(val);
                light_n += 1;
            }
        }
        let margin = if dark_n > 0 && light_n > 0 {
            let light_mean = light_sum as f32 / light_n as f32;
            let dark_mean = dark_sum as f32 / dark_n as f32;
            ((light_mean - dark_mean) * 0.5).max(0.0)
        } else {
            0.0
        };
        out.push(margin);
    }
}

/// Bit sampling and dictionary decode (`QuadDetectionDecoder` with a
/// `QuadDecodePolicy`).
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig)]
pub struct DecodeConfig {
    #[port(
        default = "aruco_4x4_50",
        label = "Tag family",
        policy = "one_of:apriltag_36h11,apriltag_16h5,apriltag_25h9,apriltag_36h10,aruco_4x4_50,aruco_4x4_100,aruco_4x4_250,aruco_4x4_1000,aruco_5x5_50,aruco_5x5_100,aruco_5x5_250,aruco_5x5_1000,aruco_6x6_50,aruco_6x6_100,aruco_6x6_250,aruco_6x6_1000,aruco_7x7_50,aruco_7x7_100,aruco_7x7_250,aruco_7x7_1000,aruco_original,aruco_mip_36h12",
        description = "Marker dictionary, ArUco or AprilTag."
    )]
    pub dictionary: Dictionary,
    #[port(
        default = "mean3x3_otsu",
        policy = "one_of:point,cross5_mean,mean3x3,mean3x3_otsu,mean3x3_border_adaptive,mean3x3_border_sweep3,mean3x3_minmax,mean3x3_threshold_sweep5,mean3x3_threshold_sweep7,mean3x3_best_hamming,mean3x3_best_hamming_perspective",
        description = "How each bit cell is read and thresholded."
    )]
    pub sampler: Sampler,
    #[port(
        default = 128,
        min = 0,
        max = 255,
        description = "Fixed threshold of the fixed-threshold samplers, and the fallback of the adaptive ones."
    )]
    pub threshold: u8,
    #[port(
        default = -1,
        min = -1,
        max = 64,
        description = "Most bits the decoder corrects; -1 uses the dictionary's own maximum.",
    )]
    pub max_correction_bits: i16,
    #[port(
        default = true,
        description = "Run the decoder's built-in marker validation (default gates); turn it off when an `aruco.validate` node follows."
    )]
    pub validate: bool,
    #[port(
        default = true,
        description = "Refine the corners of weak decodes (one bit past the correction limit, or more corrections than validation allows) and decode them again."
    )]
    pub refine_weak: bool,
    #[port(
        default = true,
        description = "Reject quads whose sampled border is mostly bright (Otsu level) before the dictionary lookup."
    )]
    pub require_dark_border: bool,
    #[port(
        default = false,
        description = "Emit an annotated preview frame with decoded tag outlines and IDs drawn (disabled by default for zero overhead)."
    )]
    pub preview: bool,
}

impl Default for DecodeConfig {
    fn default() -> Self {
        Self {
            dictionary: Dictionary::Aruco4x4_50,
            sampler: Sampler::Mean3x3Otsu,
            threshold: 128,
            max_correction_bits: -1,
            validate: true,
            refine_weak: true,
            require_dark_border: true,
            preview: false,
        }
    }
}

impl DecodeConfig {
    /// The decode policy.
    pub fn policy(&self) -> QuadDecodePolicy {
        QuadDecodePolicy {
            sample_mode: self.sampler.mode(),
            threshold: self.threshold,
            validation: self.validate.then_some(MarkerValidationConfig::DEFAULT),
            refine_weak: self.refine_weak,
            require_dark_border: self.require_dark_border,
        }
    }

    /// The decoder these settings describe.
    pub fn decoder(&self) -> QuadDetectionDecoder {
        let dictionary = dictionary(self.dictionary.kind());
        let max_correction_bits =
            u8::try_from(self.max_correction_bits).unwrap_or(dictionary.max_correction_bits);
        QuadDetectionDecoder::new_with_policy(dictionary, max_correction_bits, self.policy())
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct DecodeStageKey {
    dictionary: Dictionary,
    sampler: Sampler,
    threshold: u8,
    max_correction_bits: i16,
    validate: bool,
    refine_weak: bool,
    require_dark_border: bool,
}

#[derive(Default)]
pub struct DecodeState {
    stage: CachedStage<DecodeStageKey, QuadDetectionDecoder>,
    outputs: OutputPool<Detections>,
    preview_pool: OverlayFramePool,
}

/// Samples each quad's bit grid on the full frame and decodes it
/// (`eidos:quads` to `eidos:detections`), with an optional annotated preview.
#[node(
    id = "eidos:aruco.decode",
    summary = "ArUco/AprilTag decode: bit-grid sampling and dictionary lookup with optional annotated preview",
    inputs("frame", "quads", config = DecodeConfig),
    outputs("detections", "preview"),
    state(DecodeState),
    metrics(decode_ns = "ns", decoded = "count"),
    shareable
)]
pub fn decode(
    frame: &StyxFrame,
    quads: &Quads,
    config: DecodeConfig,
    state: &mut DecodeState,
    ctx: &Ctx,
) -> Result<(Arc<Detections>, Option<StyxFrame>), Fault> {
    let stamp = FrameStamp::of(frame);
    let read = read_frame(frame).map_err(node_error)?;
    let frame = read.frame_ref();
    check_frame(ctx, frame, quads.frame_width, quads.frame_height)?;
    let DecodeState {
        stage,
        outputs,
        preview_pool,
    } = state;
    let dec_key = DecodeStageKey {
        dictionary: config.dictionary,
        sampler: config.sampler,
        threshold: config.threshold,
        max_correction_bits: config.max_correction_bits,
        validate: config.validate,
        refine_weak: config.refine_weak,
        require_dark_border: config.require_dark_border,
    };
    let decoder = stage.get(dec_key, |_| config.decoder());
    let out = ctx
        .timed(DecodeMetric::DecodeNs, || {
            outputs.fill(
                || Ok(Detections::default()),
                |out| {
                    out.stamp = stamp;
                    out.frame_width = quads.frame_width;
                    out.frame_height = quads.frame_height;
                    out.marker_cells = decoder.marker_cells();
                    out.family.clear();
                    out.family.push_str(config.dictionary.as_str());
                    let exec = super::stage_band_executor();
                    let res = match quads.subpixel_corners() {
                        Some(subpixel) => decoder.apply_subpixel_into_with_executor(
                            DecodeSubpixelQuadsArgs {
                                frame,
                                quads: subpixel,
                            },
                            &mut out.detections,
                            &mut out.subpixel,
                            &exec,
                        ),
                        None => {
                            out.subpixel.items.clear();
                            decoder.apply_into_with_executor(
                                DecodeQuadsArgs {
                                    frame,
                                    quads: &quads.quads,
                                },
                                &mut out.detections,
                                &exec,
                            )
                        }
                    };
                    if res.is_ok() {
                        compute_decision_margins(
                            frame,
                            &out.detections,
                            out.marker_cells,
                            &mut out.decision_margins,
                        );
                    }
                    res
                },
            )
        })
        .map_err(node_error)?;
    ctx.metric(DecodeMetric::Decoded, out.detections.items.len() as u64);

    let preview = if config.preview {
        let mut dst = preview_pool.acquire(frame).map_err(node_error)?;
        let mut drawer = TagOverlayDrawer::new(
            TagOverlayStyle {
                draw_corner_indices: true,
                draw_tag_ids: true,
                draw_axes: false,
                ..TagOverlayStyle::default()
            },
            DrawConfig::default(),
        );
        drawer
            .apply(TagOverlayArgs {
                frame: &mut dst,
                detections: &out.detections,
                refined_corners: out.refined_corners(),
                poses: None,
                calibration: None,
            })
            .map_err(node_error)?;
        Some(preview_pool.finish(dst)?)
    } else {
        None
    };

    Ok((out, preview))
}

/// Marker validation gates (`MarkerValidationConfig`), OpenCV-equivalent
/// by default.
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig)]
pub struct ValidateConfig {
    #[port(
        default = "aruco_4x4_50",
        label = "Tag family",
        policy = "one_of:apriltag_36h11,apriltag_16h5,apriltag_25h9,apriltag_36h10,aruco_4x4_50,aruco_4x4_100,aruco_4x4_250,aruco_4x4_1000,aruco_5x5_50,aruco_5x5_100,aruco_5x5_250,aruco_5x5_1000,aruco_6x6_50,aruco_6x6_100,aruco_6x6_250,aruco_6x6_1000,aruco_7x7_50,aruco_7x7_100,aruco_7x7_250,aruco_7x7_1000,aruco_original,aruco_mip_36h12",
        description = "Marker dictionary the detections were decoded with."
    )]
    pub dictionary: Dictionary,
    #[port(
        default = true,
        description = "Reject quads that are not strictly convex."
    )]
    pub require_convex: bool,
    #[port(
        default = 38,
        min = 0,
        max = 4000,
        description = "Smallest quad perimeter, in per mille of the frame's larger dimension; 0 turns the gate off."
    )]
    pub min_perimeter_permille: u16,
    #[port(
        default = 50,
        min = 0,
        max = 250,
        description = "Smallest distance between neighbouring corners, in per mille of the perimeter; 0 turns the gate off."
    )]
    pub min_corner_distance_permille: u16,
    #[port(
        default = 3,
        min = 0,
        max = 1000,
        description = "Smallest distance of every corner from the frame edge, in pixels."
    )]
    pub min_distance_to_border: u16,
    #[port(
        default = 60,
        min = 0,
        max = 100,
        description = "Corrected bits allowed, in percent of the dictionary's maximum, rounded down."
    )]
    pub error_correction_percent: u8,
    #[port(
        default = 35,
        min = 0,
        max = 100,
        description = "Largest share of border cells, in percent, that may read bright."
    )]
    pub max_border_error_percent: u8,
    #[port(
        default = 20,
        min = 0,
        max = 255,
        description = "Smallest luma difference between the mean bright and mean dark cells."
    )]
    pub min_contrast: u8,
}

impl Default for ValidateConfig {
    fn default() -> Self {
        Self {
            dictionary: Dictionary::Aruco4x4_50,
            require_convex: true,
            min_perimeter_permille: 38,
            min_corner_distance_permille: 50,
            min_distance_to_border: 3,
            error_correction_percent: 60,
            max_border_error_percent: 35,
            min_contrast: 20,
        }
    }
}

impl ValidateConfig {
    /// The validation gates.
    pub fn gates(&self) -> MarkerValidationConfig {
        MarkerValidationConfig {
            require_convex: self.require_convex,
            min_perimeter_permille: self.min_perimeter_permille,
            min_corner_distance_permille: self.min_corner_distance_permille,
            min_distance_to_border: self.min_distance_to_border,
            error_correction_percent: self.error_correction_percent,
            max_border_error_percent: self.max_border_error_percent,
            min_contrast: self.min_contrast,
        }
    }

    /// The validator these settings describe.
    pub fn validator(&self) -> MarkerValidator {
        MarkerValidator::new(dictionary(self.dictionary.kind()), self.gates())
    }
}

#[derive(Default)]
pub struct ValidateState {
    stage: CachedStage<ValidateConfig, MarkerValidator>,
    validated: ValidatedDetections,
    kept_subpixel: eidos_aruco::RefinedCorners,
    kept: OutputPool<Detections>,
    rejected: OutputPool<RejectedMarkers>,
}

/// Validates decoded markers as a stage of its own: the kept detections in
/// input order, and the rejected ones with the gate that dropped each.
#[node(
    id = "eidos:aruco.validate",
    summary = "ArUco/AprilTag marker validation gates",
    inputs("frame", "detections", config = ValidateConfig),
    outputs("detections", "rejected"),
    state(ValidateState),
    metrics(validate_ns = "ns", kept = "count", rejected = "count"),
    shareable
)]
pub fn validate(
    frame: &StyxFrame,
    detections: &Detections,
    config: ValidateConfig,
    state: &mut ValidateState,
    ctx: &Ctx,
) -> Result<(Arc<Detections>, Arc<RejectedMarkers>), Fault> {
    let stamp = FrameStamp::of(frame);
    let read = read_frame(frame).map_err(node_error)?;
    let frame = read.frame_ref();
    check_frame(ctx, frame, detections.frame_width, detections.frame_height)?;
    let ValidateState {
        stage,
        validated,
        kept_subpixel,
        kept,
        rejected,
    } = state;
    let validator = stage.get(config, ValidateConfig::validator);
    let subpixel = detections.subpixel_corners();
    ctx.timed(ValidateMetric::ValidateNs, || match subpixel {
        Some(corners) => validator.apply_subpixel_into(
            MarkerValidateSubpixelArgs {
                frame,
                detections: &detections.detections,
                corners,
            },
            validated,
            kept_subpixel,
        ),
        None => validator.apply_into(
            MarkerValidateArgs {
                frame,
                detections: &detections.detections,
            },
            validated,
        ),
    })
    .map_err(node_error)?;
    ctx.metric(ValidateMetric::Kept, validated.kept.items.len() as u64);
    ctx.metric(ValidateMetric::Rejected, validated.rejected.len() as u64);
    let kept = kept.fill::<Fault>(
        || Ok(Detections::default()),
        |out| {
            out.stamp = stamp;
            out.frame_width = detections.frame_width;
            out.frame_height = detections.frame_height;
            out.marker_cells = detections.marker_cells;
            out.family.clear();
            if detections.family.is_empty() {
                out.family.push_str(config.dictionary.as_str());
            } else {
                out.family.push_str(&detections.family);
            }
            out.detections.items.clear();
            out.detections
                .items
                .extend_from_slice(&validated.kept.items);
            out.subpixel.items.clear();
            if subpixel.is_some() {
                out.subpixel.items.extend_from_slice(&kept_subpixel.items);
            }
            compute_decision_margins(
                frame,
                &out.detections,
                out.marker_cells,
                &mut out.decision_margins,
            );
            Ok(())
        },
    )?;
    let rejected = rejected.fill::<Fault>(
        || Ok(RejectedMarkers::default()),
        |out| {
            out.stamp = stamp;
            out.items.clear();
            out.items.extend_from_slice(&validated.rejected);
            Ok(())
        },
    )?;
    Ok((kept, rejected))
}

/// Sub-pixel corner refinement (`CornerRefinerConfig`).
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig)]
pub struct RefineConfig {
    #[port(
        default = 0.06,
        min = 0.0,
        max = 0.5,
        description = "First-pass search radius as a fraction of the side length."
    )]
    pub search_rate: f32,
    #[port(
        default = 3.0,
        min = 0.5,
        max = 15.75,
        description = "Lower bound of the first-pass radius, in pixels."
    )]
    pub min_radius: f32,
    #[port(
        default = 12.0,
        min = 0.5,
        max = 15.75,
        description = "Upper bound of the first-pass radius, in pixels."
    )]
    pub max_radius: f32,
    #[port(
        default = 3.0,
        min = 0.0,
        max = 15.75,
        description = "Largest radius of the polishing passes (a tenth of the side, at least 1.5 px); 0 skips them."
    )]
    pub polish_radius: f32,
    #[port(
        default = 4.0,
        min = 0.0,
        max = 255.0,
        description = "Weakest accepted edge step, as the luma difference across one pixel."
    )]
    pub min_step: f32,
    #[port(
        default = 32,
        min = 4,
        max = 64,
        description = "Most edge points per side."
    )]
    pub max_side_samples: usize,
    #[port(
        default = "from_frame",
        policy = "one_of:from_frame,linear,srgb,bt709",
        description = "The curve undone before edges are located: from_frame (the frame's colour space; unknown frames read as codes), linear, srgb or bt709. Set it for gamma-encoded frames that declare no colour space."
    )]
    pub input_transfer: InputTransferSetting,
}

impl Default for RefineConfig {
    fn default() -> Self {
        Self {
            search_rate: 0.06,
            min_radius: 3.0,
            max_radius: 12.0,
            polish_radius: 3.0,
            min_step: 4.0,
            max_side_samples: 32,
            input_transfer: InputTransferSetting::FromFrame,
        }
    }
}

impl RefineConfig {
    /// The refiner configuration.
    pub fn stage_config(&self) -> CornerRefinerConfig {
        CornerRefinerConfig {
            search_rate: self.search_rate,
            min_radius: self.min_radius,
            max_radius: self.max_radius,
            polish_radius: self.polish_radius,
            min_step: self.min_step,
            max_side_samples: self.max_side_samples,
            input_transfer: self.input_transfer.transfer(),
        }
    }
}

#[derive(Default)]
pub struct RefineState {
    stage: CachedStage<RefineConfig, CornerRefiner>,
    outputs: OutputPool<RefinedCorners>,
    detections: OutputPool<Detections>,
}

/// Fits sub-pixel corners to the detections on the full frame
/// (`eidos:detections` to `eidos:refined_corners`, parallel to them),
/// starting from their sub-pixel corners when they carry them. `detections`
/// out is the input with those corners in [`Detections::refined`], so a pose
/// or map wired to it solves from them without a `refined_corners` wire.
#[node(
    id = "eidos:aruco.refine",
    summary = "ArUco/AprilTag sub-pixel corner refinement",
    inputs("frame", "detections", config = RefineConfig),
    outputs("refined_corners", "detections"),
    state(RefineState),
    metrics(refine_ns = "ns", refined = "count"),
    shareable
)]
pub fn refine(
    frame: &StyxFrame,
    detections: &Detections,
    config: RefineConfig,
    state: &mut RefineState,
    ctx: &Ctx,
) -> Result<(Arc<RefinedCorners>, Arc<Detections>), Fault> {
    let stamp = FrameStamp::of(frame);
    let read = read_frame(frame).map_err(node_error)?;
    let frame = read.frame_ref();
    check_frame(ctx, frame, detections.frame_width, detections.frame_height)?;
    let RefineState {
        stage,
        outputs,
        detections: detections_pool,
    } = state;
    let refiner = stage.get(config, |config| CornerRefiner::new(config.stage_config()));
    refiner.set_marker_cells(detections.marker_cells);
    let out = ctx
        .timed(RefineMetric::RefineNs, || {
            outputs.fill(
                || Ok(RefinedCorners::default()),
                |out| {
                    out.stamp = stamp;
                    let exec = super::stage_band_executor();
                    match detections.subpixel_corners() {
                        Some(corners) => refiner.apply_corners_into_with_executor(
                            CornerRefineCornersArgs { frame, corners },
                            &mut out.corners,
                            &exec,
                        ),
                        None => refiner.apply_into(
                            CornerRefineArgs {
                                frame,
                                detections: &detections.detections,
                            },
                            &mut out.corners,
                        ),
                    }
                },
            )
        })
        .map_err(node_error)?;
    ctx.metric(RefineMetric::Refined, out.corners.items.len() as u64);
    let with_refined = detections_pool.fill::<Fault>(
        || Ok(Detections::default()),
        |dst| {
            dst.copy_from(detections);
            dst.refined.items.clear();
            dst.refined.items.extend_from_slice(&out.corners.items);
            Ok(())
        },
    )?;
    Ok((out, with_refined))
}
