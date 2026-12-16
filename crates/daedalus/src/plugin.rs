//! Native `daedalus-loader` plugin definition (`cdylib`) exporting the full
//! Eidos node catalog:
//!
//! 1. All hand-written [`crate::STATIC_NODES`] (ArUco/AprilTag stages,
//!    `eidos:pyramid.build`, PnP, Sim(3), feature tracking, live mapping,
//!    dense mapping, camera calibration).
//! 2. Internal zero-cost copy-conversion nodes (`eidos_copy:*`).
//! 3. All four composed detector groups (`eidos:detectors.aruco`,
//!    `eidos:detectors.apriltag`, `eidos:detectors.aruco_tracked`,
//!    `eidos:detectors.apriltag_tracked`), backed inside the plugin by the
//!    same expanded stage pipelines.
//! 4. Every non-hand-written op-catalog node from all 13 Eidos op crates
//!    (`eidos:filter.*`, `eidos:mask.*`, `eidos:color.*`, `eidos:geometry.*`,
//!    `eidos:motion.*`, `eidos:features.*`, `eidos:contour.*`,
//!    `eidos:sampling.*`, `eidos:draw.*`, `eidos:calibration.*`,
//!    `eidos:io.*`, `eidos:aruco.*`), preserving full parameter metadata
//!    (`label`, `unit`, `description`, `default`, numeric `rule`) and live
//!    `patch_const` support across the `cdylib` boundary.

use std::any::Any;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock, Weak};

use daedalus::layers::graph::Lit;
use daedalus_abi::{OwnedStep, Slot, SlotState, Slots, Step, StepCx, StepEnd, retain_foreign};
use daedalus_loader::export::{Ask, MadeNode, PluginDef, PortDef};
use daedalus_registry::{ConfigDecl, Fire, NodeDecl, PortDecl, SourceAt, TypeRef};
use daedalus_runner::{InsideShelf, hand_inside};
use daedalus_types::{NodeIndex, TypeKey};
use eidos_aruco::{
    ArucoDetections, ArucoMaskPrep, ArucoQuads, CandidateQuadFinder, CompactRunImage,
    CornerRefineCornersArgs, CornerRefiner, DecodeSubpixelQuadsArgs, MarkerValidateSubpixelArgs,
    MarkerValidator, QuadDetectionDecoder, RefinedCorners as InnerRefinedCorners,
    ValidatedDetections,
};
use eidos_core::catalog::OpDescriptor;
use eidos_core::{EidosError, FrameLease, FrameRef};
use eidos_detectors::aruco::{TrackedTagDetector, TrackedTagOutput};
use eidos_frame::pyramid::{box_downscale_luma_into_ref, box_downscale_luma_ref};

use crate::aruco::{
    APRILTAG_DETECTOR_GROUP_ID, APRILTAG_TRACKED_DETECTOR_GROUP_ID,
    ARUCO_TRACKED_DETECTOR_GROUP_ID, Dictionary, InputTransferSetting, LossSearch, Sampler,
    TrackedGroupConfig, compute_decision_margins, subpixel_quads_to_frame,
};
use crate::catalog::kinds::{kind_spec, write_wire_to_cell};
use crate::catalog::node::{
    make_plugin_step, param_default_literal, param_port_rule, param_type_key,
};
use crate::catalog::{HAND_WRITTEN, MAX_PORTS, descriptors};
use crate::frames::{StyxFrame, read_frame};
use crate::support::{OutputPool, frame_size};
use crate::types::{
    Detections, FRAME_TYPE_KEY, FrameStamp, PyramidPlacement, RefinedCorners, RejectedMarkers,
};

fn kept<T>(value: T) -> &'static T {
    Box::leak(Box::new(value))
}

fn leak_slice<T>(items: Vec<T>) -> &'static [T] {
    Box::leak(items.into_boxed_slice())
}

fn leak_str(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

/// Attaches [`daedalus_registry::TypedRule`] to any enum config field in `decl`
/// so `daedalus_loader::decl::write_decl` encodes `port::STRUCTURE`
/// (`TypeExpr::Enum`) across the `cdylib` boundary.
fn enrich_enum_decl(decl: &'static NodeDecl) -> &'static NodeDecl {
    let needs_patch = decl.config.iter().any(|cfg| {
        cfg.fields.iter().any(|field| {
            field.typed.is_none()
                && matches!(&field.ty, TypeRef::Key(key) if crate::enum_typed_rule(key.as_str()).is_some())
        })
    });
    if !needs_patch {
        return decl;
    }
    let configs: Vec<ConfigDecl> = decl
        .config
        .iter()
        .map(|cfg| {
            let fields: Vec<PortDecl> = cfg
                .fields
                .iter()
                .map(|field| {
                    let mut out = field.clone();
                    if out.typed.is_none()
                        && let TypeRef::Key(key) = &out.ty
                    {
                        out.typed = crate::enum_typed_rule(key.as_str());
                    }
                    out
                })
                .collect();
            ConfigDecl {
                name: cfg.name,
                ty: cfg.ty.clone(),
                fields: leak_slice(fields),
                self_check: cfg.self_check,
            }
        })
        .collect();
    kept(NodeDecl {
        config: leak_slice(configs),
        ..*decl
    })
}

fn copy_made(node: &MadeNode) -> MadeNode {
    MadeNode {
        id: node.id,
        source: node.source,
        backend: node.backend,
        inputs: node.inputs,
        outputs: node.outputs,
        make: node.make,
        data: node.data,
        decl: node.decl.map(enrich_enum_decl),
    }
}

fn lit_as_str(lit: &Lit) -> Option<&str> {
    match lit {
        Lit::Str(s) => Some(s.as_str()),
        Lit::Enum {
            name,
            payload: None,
        } => Some(name.as_str()),
        _ => None,
    }
}

fn lit_as_i64(lit: &Lit) -> Option<i64> {
    match lit {
        Lit::Int(v) => Some(*v),
        Lit::Float(v) if v.is_finite() => Some(*v as i64),
        _ => None,
    }
}

fn lit_as_f64(lit: &Lit) -> Option<f64> {
    match lit {
        Lit::Float(v) => Some(*v),
        Lit::Int(v) => Some(*v as f64),
        _ => None,
    }
}

fn apply_detector_group_field(
    cfg: &mut TrackedGroupConfig,
    name: &str,
    value: &Lit,
) -> Result<(), String> {
    match name {
        "dictionary" | "family" => {
            let s = lit_as_str(value).ok_or_else(|| format!("expected string for `{name}`"))?;
            cfg.dictionary =
                Dictionary::parse(s).ok_or_else(|| format!("unknown tag family `{s}`"))?;
        }
        "sampler" => {
            let s = lit_as_str(value).ok_or_else(|| "expected string for `sampler`".to_owned())?;
            cfg.sampler = match s.to_ascii_lowercase().as_str() {
                "point" => Sampler::Point,
                "cross5_mean" => Sampler::Cross5Mean,
                "mean3x3" => Sampler::Mean3x3,
                "mean3x3_otsu" => Sampler::Mean3x3Otsu,
                "mean3x3_border_adaptive" => Sampler::Mean3x3BorderAdaptive,
                "mean3x3_border_sweep3" => Sampler::Mean3x3BorderSweep3,
                "mean3x3_minmax" => Sampler::Mean3x3MinMax,
                "mean3x3_threshold_sweep5" => Sampler::Mean3x3ThresholdSweep5,
                "mean3x3_threshold_sweep7" => Sampler::Mean3x3ThresholdSweep7,
                "mean3x3_best_hamming" => Sampler::Mean3x3BestHamming,
                _ => return Err(format!("unknown sampler `{s}`")),
            };
        }
        "input_transfer" => {
            let s = lit_as_str(value)
                .ok_or_else(|| "expected string for `input_transfer`".to_owned())?;
            cfg.input_transfer = InputTransferSetting::parse(s)
                .ok_or_else(|| format!("unknown input_transfer `{s}`"))?;
        }
        "loss_search" => {
            let s =
                lit_as_str(value).ok_or_else(|| "expected string for `loss_search`".to_owned())?;
            cfg.loss_search = match s.to_ascii_lowercase().as_str() {
                "recover" => LossSearch::Recover,
                "same_frame" => LossSearch::SameFrame,
                "next_frame" => LossSearch::NextFrame,
                _ => return Err(format!("unknown loss_search `{s}`")),
            };
        }
        "radius" => {
            cfg.radius = usize::try_from(
                lit_as_i64(value).ok_or_else(|| "expected int for `radius`".to_owned())?,
            )
            .map_err(|_| "negative `radius`".to_owned())?;
        }
        "offset" => {
            cfg.offset = i16::try_from(
                lit_as_i64(value).ok_or_else(|| "expected int for `offset`".to_owned())?,
            )
            .map_err(|_| "`offset` out of range".to_owned())?;
        }
        "invert" => {
            let Lit::Bool(v) = value else {
                return Err("expected bool for `invert`".to_owned());
            };
            cfg.invert = *v;
        }
        "pyramid_level" => {
            cfg.pyramid_level = u8::try_from(
                lit_as_i64(value).ok_or_else(|| "expected int for `pyramid_level`".to_owned())?,
            )
            .map_err(|_| "`pyramid_level` out of range".to_owned())?;
        }
        "downscale_missing" => {
            let Lit::Bool(v) = value else {
                return Err("expected bool for `downscale_missing`".to_owned());
            };
            cfg.downscale_missing = *v;
        }
        "min_width" => {
            cfg.min_width = u32::try_from(
                lit_as_i64(value).ok_or_else(|| "expected int for `min_width`".to_owned())?,
            )
            .map_err(|_| "`min_width` out of range".to_owned())?;
        }
        "min_height" => {
            cfg.min_height = u32::try_from(
                lit_as_i64(value).ok_or_else(|| "expected int for `min_height`".to_owned())?,
            )
            .map_err(|_| "`min_height` out of range".to_owned())?;
        }
        "min_points" => {
            cfg.min_points = usize::try_from(
                lit_as_i64(value).ok_or_else(|| "expected int for `min_points`".to_owned())?,
            )
            .map_err(|_| "`min_points` out of range".to_owned())?;
        }
        "dp_fraction_x1000" => {
            cfg.dp_fraction_x1000 = u32::try_from(
                lit_as_i64(value)
                    .ok_or_else(|| "expected int for `dp_fraction_x1000`".to_owned())?,
            )
            .map_err(|_| "`dp_fraction_x1000` out of range".to_owned())?;
        }
        "dp_min_x100" => {
            cfg.dp_min_x100 = u32::try_from(
                lit_as_i64(value).ok_or_else(|| "expected int for `dp_min_x100`".to_owned())?,
            )
            .map_err(|_| "`dp_min_x100` out of range".to_owned())?;
        }
        "solid_max_side" => {
            cfg.solid_max_side = u32::try_from(
                lit_as_i64(value).ok_or_else(|| "expected int for `solid_max_side`".to_owned())?,
            )
            .map_err(|_| "`solid_max_side` out of range".to_owned())?;
        }
        "hull_fallback_min_side" => {
            cfg.hull_fallback_min_side = u32::try_from(
                lit_as_i64(value)
                    .ok_or_else(|| "expected int for `hull_fallback_min_side`".to_owned())?,
            )
            .map_err(|_| "`hull_fallback_min_side` out of range".to_owned())?;
        }
        "threshold" => {
            cfg.threshold = u8::try_from(
                lit_as_i64(value).ok_or_else(|| "expected int for `threshold`".to_owned())?,
            )
            .map_err(|_| "`threshold` out of range".to_owned())?;
        }
        "max_correction_bits" => {
            cfg.max_correction_bits = i16::try_from(
                lit_as_i64(value)
                    .ok_or_else(|| "expected int for `max_correction_bits`".to_owned())?,
            )
            .map_err(|_| "`max_correction_bits` out of range".to_owned())?;
        }
        "refine_weak" => {
            let Lit::Bool(v) = value else {
                return Err("expected bool for `refine_weak`".to_owned());
            };
            cfg.refine_weak = *v;
        }
        "require_dark_border" => {
            let Lit::Bool(v) = value else {
                return Err("expected bool for `require_dark_border`".to_owned());
            };
            cfg.require_dark_border = *v;
        }
        "require_convex" => {
            let Lit::Bool(v) = value else {
                return Err("expected bool for `require_convex`".to_owned());
            };
            cfg.require_convex = *v;
        }
        "min_perimeter_permille" => {
            cfg.min_perimeter_permille = u16::try_from(
                lit_as_i64(value)
                    .ok_or_else(|| "expected int for `min_perimeter_permille`".to_owned())?,
            )
            .map_err(|_| "`min_perimeter_permille` out of range".to_owned())?;
        }
        "min_corner_distance_permille" => {
            cfg.min_corner_distance_permille = u16::try_from(
                lit_as_i64(value)
                    .ok_or_else(|| "expected int for `min_corner_distance_permille`".to_owned())?,
            )
            .map_err(|_| "`min_corner_distance_permille` out of range".to_owned())?;
        }
        "min_distance_to_border" => {
            cfg.min_distance_to_border = u16::try_from(
                lit_as_i64(value)
                    .ok_or_else(|| "expected int for `min_distance_to_border`".to_owned())?,
            )
            .map_err(|_| "`min_distance_to_border` out of range".to_owned())?;
        }
        "error_correction_percent" => {
            cfg.error_correction_percent = u8::try_from(
                lit_as_i64(value)
                    .ok_or_else(|| "expected int for `error_correction_percent`".to_owned())?,
            )
            .map_err(|_| "`error_correction_percent` out of range".to_owned())?;
        }
        "max_border_error_percent" => {
            cfg.max_border_error_percent = u8::try_from(
                lit_as_i64(value)
                    .ok_or_else(|| "expected int for `max_border_error_percent`".to_owned())?,
            )
            .map_err(|_| "`max_border_error_percent` out of range".to_owned())?;
        }
        "min_contrast" => {
            cfg.min_contrast = u8::try_from(
                lit_as_i64(value).ok_or_else(|| "expected int for `min_contrast`".to_owned())?,
            )
            .map_err(|_| "`min_contrast` out of range".to_owned())?;
        }
        "search_rate" => {
            cfg.search_rate = lit_as_f64(value)
                .ok_or_else(|| "expected float for `search_rate`".to_owned())?
                as f32;
        }
        "min_radius" => {
            cfg.min_radius = lit_as_f64(value)
                .ok_or_else(|| "expected float for `min_radius`".to_owned())?
                as f32;
        }
        "max_radius" => {
            cfg.max_radius = lit_as_f64(value)
                .ok_or_else(|| "expected float for `max_radius`".to_owned())?
                as f32;
        }
        "polish_radius" => {
            cfg.polish_radius = lit_as_f64(value)
                .ok_or_else(|| "expected float for `polish_radius`".to_owned())?
                as f32;
        }
        "min_step" => {
            cfg.min_step =
                lit_as_f64(value).ok_or_else(|| "expected float for `min_step`".to_owned())? as f32;
        }
        "max_side_samples" => {
            cfg.max_side_samples = usize::try_from(
                lit_as_i64(value)
                    .ok_or_else(|| "expected int for `max_side_samples`".to_owned())?,
            )
            .map_err(|_| "`max_side_samples` out of range".to_owned())?;
        }
        "full_search_every" => {
            cfg.full_search_every = u32::try_from(
                lit_as_i64(value)
                    .ok_or_else(|| "expected int for `full_search_every`".to_owned())?,
            )
            .map_err(|_| "`full_search_every` out of range".to_owned())?;
        }
        "max_tracks" => {
            cfg.max_tracks = usize::try_from(
                lit_as_i64(value).ok_or_else(|| "expected int for `max_tracks`".to_owned())?,
            )
            .map_err(|_| "`max_tracks` out of range".to_owned())?;
        }
        "full_search" => {
            let Lit::Bool(v) = value else {
                return Err("expected bool for `full_search`".to_owned());
            };
            cfg.full_search = *v;
        }
        "constant_velocity" => {
            let Lit::Bool(v) = value else {
                return Err("expected bool for `constant_velocity`".to_owned());
            };
            cfg.constant_velocity = *v;
        }
        "change_threshold" => {
            cfg.change_threshold = lit_as_f64(value)
                .ok_or_else(|| "expected float for `change_threshold`".to_owned())?
                as f32;
        }
        "config" => {
            if let Lit::Struct(fields) = value {
                for field in fields {
                    apply_detector_group_field(cfg, &field.name, &field.value)?;
                }
            }
        }
        _ => {}
    }
    Ok(())
}

struct LiveGroupConfig {
    node: NodeIndex,
    generation: AtomicU64,
    config: Mutex<TrackedGroupConfig>,
}

struct DetectorGroupRepatch {
    live: Weak<LiveGroupConfig>,
}

impl std::fmt::Debug for DetectorGroupRepatch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DetectorGroupRepatch")
            .finish_non_exhaustive()
    }
}

impl daedalus_backend::Repatch for DetectorGroupRepatch {
    fn offer(
        &self,
        node: NodeIndex,
        port: &str,
        value: &Lit,
    ) -> Result<(), daedalus_backend::NotTaken> {
        let Some(live) = self.live.upgrade() else {
            return Err(daedalus_backend::NotTaken::NoReader);
        };
        if live.node != node {
            return Err(daedalus_backend::NotTaken::NoReader);
        }
        let mut guard = live.config.lock().unwrap_or_else(|e| e.into_inner());
        let mut updated = *guard;
        apply_detector_group_field(&mut updated, port, value)
            .map_err(daedalus_backend::NotTaken::Refused)?;
        *guard = updated;
        live.generation.fetch_add(1, Ordering::Release);
        Ok(())
    }

    fn reads(&self) -> bool {
        self.live.strong_count() > 0
    }
}

struct DirectUntrackedEngine {
    mask: ArucoMaskPrep,
    quads: CandidateQuadFinder,
    decoder: QuadDetectionDecoder,
    validator: MarkerValidator,
    refiner: CornerRefiner,
    runs: CompactRunImage,
    quad_out: ArucoQuads,
    subpixel_quads: InnerRefinedCorners,
    decoded: ArucoDetections,
    decoded_subpixel: InnerRefinedCorners,
    validated: ValidatedDetections,
    kept_subpixel: InnerRefinedCorners,
    refined: InnerRefinedCorners,
    level_buf: Option<FrameLease>,
}

type GroupDetOutputs = (Arc<Detections>, Arc<RejectedMarkers>, Arc<RefinedCorners>);

impl DirectUntrackedEngine {
    fn new(cfg: &TrackedGroupConfig) -> Self {
        let decoder = cfg.decode().decoder();
        let marker_cells = decoder.marker_cells();
        Self {
            mask: ArucoMaskPrep::new(cfg.mask().stage_config()),
            quads: CandidateQuadFinder::new(cfg.quads().stage_config()),
            decoder,
            validator: cfg.validate().validator(),
            refiner: CornerRefiner::new(cfg.refine().stage_config())
                .with_marker_cells(marker_cells),
            runs: CompactRunImage::default(),
            quad_out: ArucoQuads::default(),
            subpixel_quads: InnerRefinedCorners::default(),
            decoded: ArucoDetections::default(),
            decoded_subpixel: InnerRefinedCorners::default(),
            validated: ValidatedDetections::default(),
            kept_subpixel: InnerRefinedCorners::default(),
            refined: InnerRefinedCorners::default(),
            level_buf: None,
        }
    }

    fn run(
        &mut self,
        frame: FrameRef<'_>,
        cfg: &TrackedGroupConfig,
        det_pool: &mut OutputPool<Detections>,
        rej_pool: &mut OutputPool<RejectedMarkers>,
        ref_pool: &mut OutputPool<RefinedCorners>,
    ) -> Result<GroupDetOutputs, EidosError> {
        let stamp = FrameStamp::of_ref(&frame);
        let (fw, fh) = frame_size(&frame);
        let shift = cfg.pyramid_level;
        if shift >= 1 && cfg.downscale_missing && fw >= (1 << shift) && fh >= (1 << shift) {
            let can_fuse = (shift == 1 || shift == 2) && self.mask.radius() == 3;
            let (lw, lh) = if can_fuse
                && self
                    .mask
                    .apply_box_downscaled_runs_with_executor(
                        frame,
                        u32::from(shift),
                        &mut self.runs,
                        &eidos_core::InlineExecutor,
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
                let level_ref = FrameRef::from(level);
                self.mask.apply_runs_into(level_ref, &mut self.runs)?;
                frame_size(level)
            };
            self.quads.apply_runs_into(&self.runs, &mut self.quad_out)?;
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
            self.mask.apply_runs_into(frame, &mut self.runs)?;
            self.quads.apply_runs_into(&self.runs, &mut self.quad_out)?;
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
        self.decoder.apply_subpixel_into(
            DecodeSubpixelQuadsArgs {
                frame,
                quads: &self.subpixel_quads,
            },
            &mut self.decoded,
            &mut self.decoded_subpixel,
        )?;
        self.validator.apply_subpixel_into(
            MarkerValidateSubpixelArgs {
                frame,
                detections: &self.decoded,
                corners: &self.decoded_subpixel,
            },
            &mut self.validated,
            &mut self.kept_subpixel,
        )?;
        let marker_cells = self.decoder.marker_cells();
        self.refiner.apply_corners_into(
            CornerRefineCornersArgs {
                frame,
                corners: &self.kept_subpixel,
            },
            &mut self.refined,
        )?;

        let det = det_pool.fill(
            || Ok(Detections::default()),
            |out| {
                out.stamp = stamp;
                out.frame_width = fw;
                out.frame_height = fh;
                out.marker_cells = marker_cells;
                out.family.clear();
                out.family.push_str(cfg.dictionary.as_str());
                out.detections.items.clear();
                out.detections
                    .items
                    .extend_from_slice(&self.validated.kept.items);
                out.subpixel.items.clear();
                out.subpixel
                    .items
                    .extend_from_slice(&self.kept_subpixel.items);
                out.refined.items.clear();
                out.refined.items.extend_from_slice(&self.refined.items);
                compute_decision_margins(
                    frame,
                    &out.detections,
                    marker_cells,
                    &mut out.decision_margins,
                );
                Ok::<(), EidosError>(())
            },
        )?;
        let rej = rej_pool.fill(
            || Ok(RejectedMarkers::default()),
            |out| {
                out.stamp = stamp;
                out.items.clear();
                out.items.extend_from_slice(&self.validated.rejected);
                Ok::<(), EidosError>(())
            },
        )?;
        let refined = ref_pool.fill(
            || Ok(RefinedCorners::default()),
            |out| {
                out.stamp = stamp;
                out.corners.items.clear();
                out.corners.items.extend_from_slice(&self.refined.items);
                Ok::<(), EidosError>(())
            },
        )?;
        Ok((det, rej, refined))
    }
}

enum DirectGroupEngine {
    Untracked(Box<DirectUntrackedEngine>),
    Tracked {
        detector: Box<TrackedTagDetector>,
        out: Box<TrackedTagOutput>,
        marker_cells: u8,
    },
}

/// Direct native runtime step for composed detector groups
/// (`eidos:detectors.{aruco,apriltag,aruco_tracked,apriltag_tracked}`) inside
/// the plugin: executes directly without a nested `LoadedHost` and supports
/// live `patch_const` on `family` / `dictionary` and all config parameters.
struct DetectorGroupStep {
    tracked: bool,
    config: TrackedGroupConfig,
    engine: DirectGroupEngine,
    live: Arc<LiveGroupConfig>,
    live_seen: u64,
    node: u32,
    inner_outputs: Vec<u16>,
    det_pool: OutputPool<Detections>,
    rej_pool: OutputPool<RejectedMarkers>,
    ref_pool: OutputPool<RefinedCorners>,
    det_shelf: InsideShelf<Arc<Detections>>,
    rej_shelf: InsideShelf<Arc<RejectedMarkers>>,
    ref_shelf: InsideShelf<Arc<RefinedCorners>>,
    wire_pools: [Vec<Arc<Vec<u8>>>; 3],
}

impl DetectorGroupStep {
    fn build_engine(tracked: bool, cfg: &TrackedGroupConfig) -> DirectGroupEngine {
        if tracked {
            let detector = cfg
                .staged_mask_detector()
                .with_level_shift(cfg.pyramid_level);
            let marker_cells = cfg.decode().decoder().marker_cells();
            DirectGroupEngine::Tracked {
                detector: Box::new(detector),
                out: Box::new(TrackedTagOutput::default()),
                marker_cells,
            }
        } else {
            DirectGroupEngine::Untracked(Box::new(DirectUntrackedEngine::new(cfg)))
        }
    }

    fn sync_live_config(&mut self) {
        let generation = self.live.generation.load(Ordering::Acquire);
        if generation != self.live_seen {
            let new_cfg = *self.live.config.lock().unwrap_or_else(|e| e.into_inner());
            self.live_seen = generation;
            if new_cfg.shape() != self.config.shape() {
                self.engine = Self::build_engine(self.tracked, &new_cfg);
            }
            self.config = new_cfg;
        }
    }
}

impl OwnedStep for DetectorGroupStep {
    fn run(&mut self, slots: &mut Slots, cx: &mut StepCx) -> StepEnd {
        let all_cells = slots.as_mut_slice();
        if all_cells.is_empty() {
            cx.fault(Some(self.node), "detector group missing frame input slot");
            return StepEnd::Fault;
        }
        let (in_cells, out_cells) = all_cells.split_at_mut(1);
        let frame_cell = &in_cells[0];
        if frame_cell.state != SlotState::Full as u32 {
            cx.fault(
                Some(self.node),
                "detector group missing required input `frame`",
            );
            return StepEnd::Fault;
        }
        let Some(shared) = retain_foreign(frame_cell) else {
            cx.fault(
                Some(self.node),
                "detector group input `frame` is not a foreign handle",
            );
            return StepEnd::Fault;
        };
        let frame = match StyxFrame::checked(shared) {
            Ok(frame) => frame,
            Err(err) => {
                cx.detail_fmt(format_args!("frame: {err}"));
                cx.fault(
                    Some(self.node),
                    "detector group input `frame` is not a styx:frame",
                );
                return StepEnd::Fault;
            }
        };
        let read = match read_frame(&frame) {
            Ok(read) => read,
            Err(err) => {
                cx.detail_fmt(format_args!("read_frame: {err}"));
                cx.fault(Some(self.node), "detector group failed to read frame");
                return StepEnd::Fault;
            }
        };
        let frame_ref = read.frame_ref();
        let stamp = FrameStamp::of(&frame);
        self.sync_live_config();

        let (detections, rejected, refined) = match &mut self.engine {
            DirectGroupEngine::Untracked(untracked) => match untracked.run(
                frame_ref,
                &self.config,
                &mut self.det_pool,
                &mut self.rej_pool,
                &mut self.ref_pool,
            ) {
                Ok(out) => out,
                Err(err) => {
                    cx.detail_fmt(format_args!("untracked detect: {err}"));
                    cx.fault(Some(self.node), "detector group failed");
                    return StepEnd::Fault;
                }
            },
            DirectGroupEngine::Tracked {
                detector,
                out,
                marker_cells,
            } => {
                if self.config.full_search {
                    detector.request_full_search();
                }
                if let Err(err) = detector.apply_frame_into_ref(frame_ref, out) {
                    cx.detail_fmt(format_args!("tracked detect: {err}"));
                    cx.fault(Some(self.node), "tracked detector group failed");
                    return StepEnd::Fault;
                }
                let (fw, fh) = frame_size(&frame_ref);
                let mc = *marker_cells;
                let det = match self.det_pool.fill(
                    || Ok(Detections::default()),
                    |dst| {
                        dst.stamp = stamp;
                        dst.frame_width = fw;
                        dst.frame_height = fh;
                        dst.marker_cells = mc;
                        dst.family.clear();
                        dst.family.push_str(self.config.dictionary.as_str());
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
                        Ok::<(), EidosError>(())
                    },
                ) {
                    Ok(v) => v,
                    Err(err) => {
                        cx.detail_fmt(format_args!("detections pool: {err}"));
                        cx.fault(Some(self.node), "detector group output failed");
                        return StepEnd::Fault;
                    }
                };
                let rej = match self.rej_pool.fill(
                    || Ok(RejectedMarkers::default()),
                    |dst| {
                        dst.stamp = stamp;
                        dst.items.clear();
                        dst.items.extend_from_slice(&out.validated.rejected);
                        Ok::<(), EidosError>(())
                    },
                ) {
                    Ok(v) => v,
                    Err(err) => {
                        cx.detail_fmt(format_args!("rejected pool: {err}"));
                        cx.fault(Some(self.node), "detector group output failed");
                        return StepEnd::Fault;
                    }
                };
                let refined = match self.ref_pool.fill(
                    || Ok(RefinedCorners::default()),
                    |dst| {
                        dst.stamp = stamp;
                        dst.corners.items.clear();
                        dst.corners.items.extend_from_slice(&out.refined.items);
                        Ok::<(), EidosError>(())
                    },
                ) {
                    Ok(v) => v,
                    Err(err) => {
                        cx.detail_fmt(format_args!("refined pool: {err}"));
                        cx.fault(Some(self.node), "detector group output failed");
                        return StepEnd::Fault;
                    }
                };
                (det, rej, refined)
            }
        };

        // `daedalus-loader`'s `PluginBackend` exposes declared outputs at their
        // declared indices; retain inner-output fallback for compacted regions.
        let out_count = out_cells.len();
        let mapped_by_inner = out_count < 3 && out_count == self.inner_outputs.len();
        for (slot_idx, cell) in out_cells.iter_mut().enumerate() {
            let port_idx = if mapped_by_inner {
                usize::from(self.inner_outputs[slot_idx])
            } else {
                slot_idx
            };
            let is_inner = self.inner_outputs.contains(&(port_idx as u16));
            match port_idx {
                0 => {
                    if is_inner {
                        if hand_inside(
                            Arc::clone(&detections),
                            Some(&self.det_shelf),
                            cx,
                            slot_idx,
                            cell,
                        )
                        .is_err()
                        {
                            cx.fault(
                                Some(self.node),
                                "host lent no hand-over room for detections",
                            );
                            return StepEnd::Fault;
                        }
                    } else {
                        write_wire_to_cell(
                            &*detections,
                            &mut self.wire_pools[0],
                            cx,
                            slot_idx,
                            cell,
                        );
                    }
                }
                1 => {
                    if is_inner {
                        if hand_inside(
                            Arc::clone(&rejected),
                            Some(&self.rej_shelf),
                            cx,
                            slot_idx,
                            cell,
                        )
                        .is_err()
                        {
                            cx.fault(Some(self.node), "host lent no hand-over room for rejected");
                            return StepEnd::Fault;
                        }
                    } else {
                        write_wire_to_cell(&*rejected, &mut self.wire_pools[1], cx, slot_idx, cell);
                    }
                }
                2 => {
                    if is_inner {
                        if hand_inside(
                            Arc::clone(&refined),
                            Some(&self.ref_shelf),
                            cx,
                            slot_idx,
                            cell,
                        )
                        .is_err()
                        {
                            cx.fault(
                                Some(self.node),
                                "host lent no hand-over room for refined_corners",
                            );
                            return StepEnd::Fault;
                        }
                    } else {
                        write_wire_to_cell(&*refined, &mut self.wire_pools[2], cx, slot_idx, cell);
                    }
                }
                _ => {}
            }
        }

        StepEnd::Done
    }
}

fn make_detector_group(
    data: &'static (dyn Any + Send + Sync),
    ask: &Ask<'_>,
) -> Result<Step, String> {
    let group_id = *data
        .downcast_ref::<&'static str>()
        .ok_or("expected detector group id")?;

    let tracked = group_id == ARUCO_TRACKED_DETECTOR_GROUP_ID
        || group_id == APRILTAG_TRACKED_DETECTOR_GROUP_ID;
    let default_dict = if group_id == APRILTAG_DETECTOR_GROUP_ID
        || group_id == APRILTAG_TRACKED_DETECTOR_GROUP_ID
    {
        Dictionary::AprilTag36h11
    } else {
        Dictionary::Aruco4x4_50
    };

    let mut config = TrackedGroupConfig {
        dictionary: default_dict,
        ..TrackedGroupConfig::default()
    };
    for (port, bytes) in ask.consts {
        let value = daedalus_made::lit_from_bytes(bytes).map_err(|error| {
            format!("the constant for port `{port}` of {group_id} can't be read: {error}")
        })?;
        apply_detector_group_field(&mut config, port, &value)?;
    }

    let engine = DetectorGroupStep::build_engine(tracked, &config);
    let live = Arc::new(LiveGroupConfig {
        node: NodeIndex(ask.position),
        generation: AtomicU64::new(0),
        config: Mutex::new(config),
    });
    ask.patch(Arc::new(DetectorGroupRepatch {
        live: Arc::downgrade(&live),
    }));

    Ok(Step::boxed(DetectorGroupStep {
        tracked,
        config,
        engine,
        live,
        live_seen: 0,
        node: ask.position,
        inner_outputs: ask.inner_outputs.to_vec(),
        det_pool: OutputPool::default(),
        rej_pool: OutputPool::default(),
        ref_pool: OutputPool::default(),
        det_shelf: InsideShelf::default(),
        rej_shelf: InsideShelf::default(),
        ref_shelf: InsideShelf::default(),
        wire_pools: [Vec::new(), Vec::new(), Vec::new()],
    }))
}

fn make_catalog_node(
    data: &'static (dyn Any + Send + Sync),
    ask: &Ask<'_>,
) -> Result<Step, String> {
    let descriptor = *data
        .downcast_ref::<&'static OpDescriptor>()
        .ok_or("expected catalog op descriptor")?;
    make_plugin_step(descriptor, ask)
}

fn port_defs_from_decls(
    ports: &[PortDecl],
    node: &str,
    side: &str,
) -> Result<&'static [PortDef], String> {
    let mut out = Vec::with_capacity(ports.len());
    for port in ports {
        let TypeRef::Key(key) = &port.ty else {
            return Err(format!(
                "node `{node}` can't be exported: its {side} `{}` has no type key",
                port.name
            ));
        };
        out.push(PortDef {
            name: port.name,
            key: leak_str(key.as_str().to_owned()),
            optional: port.optional,
            copy_refused: false,
        });
    }
    Ok(leak_slice(out))
}

fn build_catalog_made_node(descriptor: &'static OpDescriptor) -> Result<MadeNode, String> {
    if descriptor.inputs.len() > MAX_PORTS || descriptor.outputs.len() > MAX_PORTS {
        return Err(format!(
            "catalog op `{}` exceeds MAX_PORTS ({MAX_PORTS})",
            descriptor.name
        ));
    }
    let id = leak_str(format!("{}:{}", crate::PLUGIN_ID, descriptor.name));

    let total_inputs = descriptor.inputs.len() + descriptor.params.len();
    let mut input_ports = Vec::with_capacity(total_inputs);
    let mut input_decls = Vec::with_capacity(total_inputs);
    for port in descriptor.inputs {
        let spec = kind_spec(port.kind);
        input_ports.push(PortDef {
            name: port.name,
            key: spec.key,
            optional: port.optional,
            copy_refused: false,
        });
        let mut decl = PortDecl::new(port.name, TypeRef::Key(TypeKey::new(spec.key)));
        decl.optional = port.optional;
        input_decls.push(decl);
    }
    for param in descriptor.params {
        let key = param_type_key(param);
        let key_str = leak_str(key.as_str().to_owned());
        input_ports.push(PortDef {
            name: param.name,
            key: key_str,
            optional: true,
            copy_refused: false,
        });
        let mut decl = PortDecl::new(param.name, TypeRef::Key(key));
        decl.optional = true;
        decl.label = param.label;
        decl.unit = param.unit;
        decl.description = param.summary;
        decl.default = Some(param_default_literal(param));
        decl.rule = param_port_rule(param);
        input_decls.push(decl);
    }

    let mut output_ports = Vec::with_capacity(descriptor.outputs.len());
    let mut output_decls = Vec::with_capacity(descriptor.outputs.len());
    for port in descriptor.outputs {
        let spec = kind_spec(port.kind);
        output_ports.push(PortDef {
            name: port.name,
            key: spec.key,
            optional: false,
            copy_refused: false,
        });
        output_decls.push(PortDecl::new(
            port.name,
            TypeRef::Key(TypeKey::new(spec.key)),
        ));
    }

    let decl: &'static NodeDecl = kept(NodeDecl {
        id,
        at: SourceAt(concat!(file!(), ":", line!())),
        label: crate::palette::node_label(id),
        summary: descriptor.summary,
        description: descriptor.summary,
        inputs: leak_slice(input_decls),
        outputs: leak_slice(output_decls),
        config: &[],
        fanin: &[],
        fire: Fire::All,
        reusable: false,
        shareable: false,
        conversion: None,
        group: None,
        metrics: &[],
        provider: daedalus_registry::provider!(),
    });
    daedalus_loader::decl::write_decl(decl)
        .map_err(|why| format!("node `{id}` can't be exported: {why}"))?;

    Ok(MadeNode {
        id,
        source: crate::PLUGIN_ID,
        backend: crate::PLUGIN_ID,
        inputs: leak_slice(input_ports),
        outputs: leak_slice(output_ports),
        make: make_catalog_node,
        data: kept(descriptor),
        decl: Some(decl),
    })
}

fn build_definition() -> Result<&'static PluginDef, String> {
    let static_def = daedalus_cpu_plugin::definition(crate::PLUGIN_ID, crate::STATIC_NODES)?;
    let copy_def = daedalus_cpu_plugin::definition(crate::PLUGIN_ID, crate::COPY_NODES)?;
    let groups = crate::aruco::detector_group_records();

    let mut made =
        Vec::with_capacity(static_def.made.len() + copy_def.made.len() + groups.len() + 160);
    made.extend(static_def.made.iter().map(copy_made));
    made.extend(copy_def.made.iter().map(copy_made));

    for record in groups {
        let decl = enrich_enum_decl(record.decl);
        daedalus_loader::decl::write_decl(decl)
            .map_err(|why| format!("node `{}` can't be exported: {why}", decl.id))?;
        made.push(MadeNode {
            id: decl.id,
            source: crate::PLUGIN_ID,
            backend: crate::PLUGIN_ID,
            inputs: port_defs_from_decls(decl.inputs, decl.id, "input")?,
            outputs: port_defs_from_decls(decl.outputs, decl.id, "output")?,
            make: make_detector_group,
            data: kept(decl.id),
            decl: Some(decl),
        });
    }

    for descriptor in descriptors() {
        if HAND_WRITTEN.contains(&descriptor.name) {
            continue;
        }
        made.push(build_catalog_made_node(descriptor)?);
    }

    let mut foreign_types: Vec<&'static str> = Vec::new();
    for key in static_def
        .foreign_types
        .iter()
        .chain(copy_def.foreign_types.iter())
        .copied()
        .chain(std::iter::once(FRAME_TYPE_KEY))
    {
        if !foreign_types.contains(&key) {
            foreign_types.push(key);
        }
    }

    let backends: &'static [&'static str] = kept([crate::PLUGIN_ID]);
    Ok(kept(PluginDef {
        name: crate::PLUGIN_ID,
        backends,
        nodes: &[],
        made: leak_slice(made),
        codecs: &[],
        produce: None,
        foreign_types: leak_slice(foreign_types),
    }))
}

/// Returns the cached [`PluginDef`] exporting every Eidos node (hand-written
/// stages, copy conversions, detector groups, and all op-catalog nodes).
pub fn definition() -> Result<&'static PluginDef, &'static str> {
    static DEF: OnceLock<Result<&'static PluginDef, &'static str>> = OnceLock::new();
    *DEF.get_or_init(|| build_definition().map_err(leak_str))
}

// Compile-time check that `DetectorGroupStep` is `Send` (required by `OwnedStep`).
const _: fn() = || {
    fn assert_send<T: Send>() {}
    assert_send::<DetectorGroupStep>();
    let _ = size_of::<Slot>();
};
