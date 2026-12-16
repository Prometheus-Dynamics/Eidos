//! The motion operations as catalog entries (`eidos_core::catalog`).
//!
//! The differences, the scene-change score and the background models
//! compare each frame with what came before: their op keeps the previous
//! frame's luma (or the background model) between calls, so a node runs
//! them on a stream of frames. The first frame, and the first after a size
//! change, gives an empty mask (or a zero heat map, or a zero score).

use eidos_core::catalog::{
    CatalogOp, IoKind, OpDescriptor, OpInputs, OpOutputs, OpParams, OpPort, boxed,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{
    CvOperationId, EidosError, FourCc, FrameLease, FrameRef, HeatMapFrame, MaskFrame, MotionMask,
};
use eidos_frame::LumaPolicy;
use eidos_frame::catalog::{
    Held, Lender, clear, copy_frame, copy_luma, ensure_frame, ensure_like, ensure_mask, frame_size,
    stamp,
};
use eidos_mask::Components;

use crate::{
    AbsoluteDifference, AbsoluteDifferenceArgs, DenseBlockMatcher, DenseBlockMatchingConfig,
    DenseFlowField, DifferenceMode, FrameDifference, FrameDifferenceArgs, FrameDifferenceConfig,
    HeatMapFade, HeatMapFadeArgs, HeatMapFadeConfig, HighlightColor, HighlightMotionArgs,
    HighlightMotionConfig, MotionCleanupConfig, MotionHighlightBlendMode, MotionHighlighter,
    MotionPoint, MotionRegionExtractor, MotionTrail, MotionTrailArgs, MotionTrailConfig,
    RunningAverageBackground, RunningAverageBackgroundArgs, RunningAverageBackgroundConfig,
    RunningVarianceBackground, RunningVarianceBackgroundArgs, RunningVarianceBackgroundConfig,
    SceneChangeConfig, SceneChangeScore, SceneChangeScorer, SparseFlowObservation,
    SparseFlowStatus, SparseLucasKanade, SparseLucasKanadeArgs, SparseLucasKanadeConfig,
    ThresholdDifference, ThresholdDifferenceConfig,
};

type EidosResult<T> = Result<T, EidosError>;

const FRAME_IN: &[OpPort] = &[OpPort::new("frame", IoKind::Frame)];
const MASK_OUT: &[OpPort] = &[OpPort::new("mask", IoKind::Mask)];

/// Sparse flow observations, the catalog's flow hand-off: a tracked point's
/// motion vector, status and error each.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FlowObservations {
    pub items: Vec<crate::SparseFlowObservation>,
}

/// Parameters of `motion.frame_difference` ([`FrameDifferenceConfig`] with
/// the cleanup's neighbour count as its own parameter).
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct FrameDifferenceParams {
    /// Smallest luma change that counts as motion.
    #[param(default = 16)]
    pub threshold: u8,
    /// Which changes count.
    #[param(default = DifferenceMode::Absolute)]
    pub mode: DifferenceMode,
    /// Keep a motion pixel only with at least this many motion neighbours (of 8); 0 keeps every pixel.
    #[param(default = 0, range(0, 8))]
    pub min_neighbors: u8,
}

impl FrameDifferenceParams {
    pub fn config(self) -> FrameDifferenceConfig {
        FrameDifferenceConfig {
            threshold: self.threshold,
            mode: self.mode,
            cleanup: (self.min_neighbors > 0).then_some(MotionCleanupConfig {
                min_neighbors: self.min_neighbors,
            }),
            ..FrameDifferenceConfig::default()
        }
    }
}

/// Parameters of `motion.highlight` ([`HighlightMotionConfig`] and the
/// blend mode `MotionHighlighter::apply_with_blend` takes).
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct HighlightParams {
    #[param(default = 255)]
    pub red: u8,
    #[param(default = 0)]
    pub green: u8,
    #[param(default = 0)]
    pub blue: u8,
    /// How the colour combines with the frame.
    #[param(default = MotionHighlightBlendMode::Replace)]
    pub blend: MotionHighlightBlendMode,
}

impl HighlightParams {
    pub fn config(self) -> HighlightMotionConfig {
        HighlightMotionConfig {
            color: HighlightColor {
                r: self.red,
                g: self.green,
                b: self.blue,
            },
        }
    }
}

/// Parameters of `motion.sparse_flow` ([`SparseLucasKanadeConfig`] and the
/// grid of points it tracks).
#[derive(Clone, Copy, Debug, PartialEq, eidos_core::OpParams)]
pub struct SparseFlowParams {
    /// Pixels between tracked grid points (the first is half a spacing in).
    #[param(default = 16, range(2, 1024), unit = "px")]
    pub spacing: u32,
    /// The tracking window is `2 * window_radius + 1` pixels square.
    #[param(default = 7, range(1, 63), unit = "px")]
    pub window_radius: u32,
    /// Pyramid levels including the full-size one (OpenCV's `maxLevel + 1`).
    #[param(default = 3, range(1, 8))]
    pub pyramid_levels: u8,
    /// Newton steps per level at most.
    #[param(default = 10, range(1, 1000))]
    pub max_iterations: u16,
    /// A step at most this long, in pixels, ends a level.
    #[param(default = 0.01, range(0.000001, 10.0), unit = "px")]
    pub epsilon: f32,
    /// OpenCV's `minEigThreshold`: weaker windows are low texture.
    #[param(default = 0.0001, range(0.0, 1.0))]
    pub min_eigenvalue: f32,
}

impl SparseFlowParams {
    pub fn config(self) -> SparseLucasKanadeConfig {
        SparseLucasKanadeConfig {
            window_radius: self.window_radius,
            pyramid_levels: self.pyramid_levels,
            max_iterations: self.max_iterations,
            epsilon: self.epsilon,
            min_eigenvalue: self.min_eigenvalue,
            luma_policy: LumaPolicy::PreferNative,
        }
    }
}

/// Parameters of `motion.block_flow` ([`DenseBlockMatchingConfig`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct BlockFlowParams {
    /// Blocks are `2 * block_radius + 1` pixels square.
    #[param(default = 4, range(1, 32), unit = "px")]
    pub block_radius: u32,
    /// Largest displacement searched along each axis, in pixels.
    #[param(default = 8, range(1, 64), unit = "px")]
    pub search_radius: u32,
    /// Pixels between grid points.
    #[param(default = 8, range(1, 1024), unit = "px")]
    pub stride: u32,
}

impl BlockFlowParams {
    pub fn config(self) -> DenseBlockMatchingConfig {
        DenseBlockMatchingConfig {
            block_radius: self.block_radius,
            search_radius: self.search_radius,
            stride: self.stride,
            luma_policy: LumaPolicy::PreferNative,
        }
    }
}

/// The previous frame's luma, kept for the next difference. A copy, so the
/// caller's frame buffer is free to be reused once the call returns.
#[derive(Default)]
pub struct PreviousLuma {
    luma: Option<FrameLease>,
}

impl PreviousLuma {
    /// The stored luma when it has `frame`'s size.
    pub fn of_size(&self, frame: FrameRef<'_>) -> Option<&FrameLease> {
        self.luma
            .as_ref()
            .filter(|luma| frame_size(*luma) == frame_size(&frame))
    }

    /// Stores the luma of `frame` for the next call.
    pub fn store(&mut self, frame: FrameRef<'_>) -> EidosResult<()> {
        let (width, height) = frame_size(&frame);
        let luma = match &mut self.luma {
            Some(luma) => luma,
            empty => empty.insert(eidos_frame::allocate(FourCc::R8, width, height)?),
        };
        ensure_frame(luma, FourCc::R8, width, height)?;
        copy_luma(frame, luma)
    }
}

/// The two-frame motion masks: `apply` runs on the previous and the current
/// frame and writes a `MotionMask`.
struct DifferenceMaskOp<Op> {
    op: Op,
    previous: PreviousLuma,
    lender: Lender<MotionMask>,
    apply: fn(&mut Op, FrameRef<'_>, FrameRef<'_>, &mut MotionMask) -> EidosResult<()>,
}

impl<Op: Send> CatalogOp for DifferenceMaskOp<Op> {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let frame = inputs.frame(0)?;
        let dst = outputs.get::<MaskFrame>(0)?;
        let (width, height) = frame_size(&frame);
        ensure_mask(dst, width, height)?;
        stamp(dst.as_frame_mut(), frame);
        let Self {
            op,
            previous,
            lender,
            apply,
        } = self;
        match previous.of_size(frame) {
            Some(prev) => lender.lend(dst.as_frame_mut(), |motion| {
                apply(op, prev.into(), frame, motion)
            })?,
            None => clear(dst.as_frame_mut())?,
        }
        previous.store(frame)
    }
}

fn difference_mask<Op: Send + 'static>(
    op: Op,
    apply: fn(&mut Op, FrameRef<'_>, FrameRef<'_>, &mut MotionMask) -> EidosResult<()>,
) -> EidosResult<Box<dyn CatalogOp>> {
    boxed(DifferenceMaskOp {
        op,
        previous: PreviousLuma::default(),
        lender: Lender::default(),
        apply,
    })
}

/// `motion.absolute_difference`: per-pixel luma change as a heat map.
struct AbsoluteDifferenceOp {
    op: AbsoluteDifference,
    previous: PreviousLuma,
    lender: Lender<HeatMapFrame>,
}

impl CatalogOp for AbsoluteDifferenceOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let frame = inputs.frame(0)?;
        let dst = outputs.get::<FrameLease>(0)?;
        let (width, height) = frame_size(&frame);
        ensure_frame(dst, FourCc::R8, width, height)?;
        stamp(dst, frame);
        let Self {
            op,
            previous,
            lender,
        } = self;
        match previous.of_size(frame) {
            Some(prev) => lender.lend(dst, |heat| {
                op.apply(AbsoluteDifferenceArgs {
                    prev: prev.into(),
                    current: frame,
                    dst: heat,
                })
            })?,
            None => clear(dst)?,
        }
        previous.store(frame)
    }
}

/// `motion.scene_change`: how much of the frame changed since the last one.
struct SceneChangeOp {
    op: SceneChangeScorer,
    previous: PreviousLuma,
}

impl CatalogOp for SceneChangeOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let frame = inputs.frame(0)?;
        let score = outputs.get::<SceneChangeScore>(0)?;
        let (width, height) = frame_size(&frame);
        *score = match self.previous.of_size(frame) {
            Some(prev) => self.op.score(prev, frame)?,
            None => SceneChangeScore {
                width: width as usize,
                height: height as usize,
                total_pixels: width as usize * height as usize,
                changed_pixels: 0,
                changed_fraction: 0.0,
                mean_abs_delta: 0.0,
                normalized_score: 0.0,
                max_delta: 0,
                high_delta_pixels: 0,
            },
        };
        self.previous.store(frame)
    }
}

/// The background models: a mask of what differs from the model the op
/// keeps.
struct BackgroundOp<Op> {
    op: Op,
    lender: Lender<MotionMask>,
    apply: fn(&mut Op, FrameRef<'_>, &mut MotionMask) -> EidosResult<()>,
}

impl<Op: Send> CatalogOp for BackgroundOp<Op> {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let frame = inputs.frame(0)?;
        let dst = outputs.get::<MaskFrame>(0)?;
        let (width, height) = frame_size(&frame);
        ensure_mask(dst, width, height)?;
        stamp(dst.as_frame_mut(), frame);
        let Self { op, lender, apply } = self;
        lender.lend(dst.as_frame_mut(), |motion| apply(op, frame, motion))
    }
}

fn background<Op: Send + 'static>(
    op: Op,
    apply: fn(&mut Op, FrameRef<'_>, &mut MotionMask) -> EidosResult<()>,
) -> EidosResult<Box<dyn CatalogOp>> {
    boxed(BackgroundOp {
        op,
        lender: Lender::default(),
        apply,
    })
}

/// `motion.trail`: a heat map the motion mask warms and stillness cools,
/// kept across frames.
struct TrailOp {
    op: MotionTrail,
    mask: Held<MotionMask>,
    heat: Option<HeatMapFrame>,
}

impl CatalogOp for TrailOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let mask_in = inputs.get::<MaskFrame>(0)?;
        let (width, height) = frame_size(mask_in.as_frame());
        let heat = match &mut self.heat {
            Some(heat) if frame_size(heat.as_frame()) == (width, height) => heat,
            slot => slot.insert(HeatMapFrame::from_frame_unchecked(eidos_frame::allocate(
                FourCc::R8,
                width,
                height,
            )?)),
        };
        let mask = self.mask.copy_of(mask_in.as_frame().into())?;
        self.op.apply(MotionTrailArgs {
            mask,
            heatmap: heat,
        })?;
        let dst = outputs.get::<FrameLease>(0)?;
        ensure_frame(dst, FourCc::R8, width, height)?;
        stamp(dst, mask_in.as_frame().into());
        copy_frame(heat.as_frame().into(), dst)
    }
}

/// `motion.heat_map_fade`: a heat map cooled by a fixed step.
struct FadeOp {
    op: HeatMapFade,
    lender: Lender<HeatMapFrame>,
}

impl CatalogOp for FadeOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let src = inputs.frame(0)?;
        let dst = outputs.get::<FrameLease>(0)?;
        ensure_like(dst, src)?;
        stamp(dst, src);
        copy_frame(src, dst)?;
        let op = &mut self.op;
        self.lender
            .lend(dst, |heatmap| op.apply(HeatMapFadeArgs { heatmap }))
    }
}

/// `motion.highlight`: a copy of the frame with the mask's pixels painted.
struct HighlightOp {
    op: MotionHighlighter,
    blend: MotionHighlightBlendMode,
}

impl CatalogOp for HighlightOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let src = inputs.frame(0)?;
        let mask = inputs.get::<MaskFrame>(1)?;
        let dst = outputs.get::<FrameLease>(0)?;
        ensure_like(dst, src)?;
        stamp(dst, src);
        copy_frame(src, dst)?;
        self.op
            .apply_with_blend(HighlightMotionArgs { frame: dst, mask }, self.blend)
    }
}

/// `motion.regions`: the motion mask's connected regions.
struct RegionsOp {
    op: MotionRegionExtractor,
    mask: Held<MotionMask>,
}

impl CatalogOp for RegionsOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let mask = self
            .mask
            .copy_of(inputs.get::<MaskFrame>(0)?.as_frame().into())?;
        self.op.apply(mask, outputs.get::<Components>(0)?)
    }
}

/// `motion.sparse_flow`: a grid of the previous frame's points tracked
/// into this frame by pyramidal Lucas-Kanade.
struct SparseFlowOp {
    op: SparseLucasKanade,
    spacing: u32,
    previous: PreviousLuma,
    points: Vec<MotionPoint>,
    grid_size: (u32, u32),
}

impl CatalogOp for SparseFlowOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let frame = inputs.frame(0)?;
        let flow = outputs.get::<FlowObservations>(0)?;
        let size = frame_size(&frame);
        if self.grid_size != size {
            self.grid_size = size;
            self.points.clear();
            let spacing = self.spacing.max(1);
            let mut y = spacing / 2;
            while y < size.1 {
                let mut x = spacing / 2;
                while x < size.0 {
                    self.points.push(MotionPoint {
                        x: x as f32,
                        y: y as f32,
                    });
                    x += spacing;
                }
                y += spacing;
            }
        }
        match self.previous.of_size(frame) {
            Some(prev) => self.op.track_into(
                SparseLucasKanadeArgs {
                    prev: prev.into(),
                    current: frame,
                    points: &self.points,
                },
                &mut flow.items,
            )?,
            None => flow.items.clear(),
        }
        self.previous.store(frame)
    }
}

/// `motion.block_flow`: block-matching flow of the previous frame's grid
/// points into this frame.
struct BlockFlowOp {
    op: DenseBlockMatcher,
    previous: PreviousLuma,
    field: DenseFlowField,
}

impl CatalogOp for BlockFlowOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let frame = inputs.frame(0)?;
        let flow = outputs.get::<FlowObservations>(0)?;
        flow.items.clear();
        if let Some(prev) = self.previous.of_size(frame) {
            self.op.apply_into(prev, frame, &mut self.field)?;
            let side = (2 * self.op.config().block_radius + 1) as f32;
            flow.items
                .extend(
                    self.field
                        .vectors
                        .iter()
                        .zip(&self.field.costs)
                        .map(|(&flow, &cost)| SparseFlowObservation {
                            flow,
                            status: SparseFlowStatus::Tracked,
                            error: cost as f32 / (side * side),
                        }),
                );
        }
        self.previous.store(frame)
    }
}

/// Every motion operation.
pub fn operations() -> &'static [OpDescriptor] {
    OPERATIONS
}

const OPERATIONS: &[OpDescriptor] = &[
    OpDescriptor {
        id: CvOperationId::MotionFrameDifference,
        name: "motion.frame_difference",
        summary: "Motion mask of a frame against the previous frame of the stream (255 where the luma changed).",
        inputs: FRAME_IN,
        outputs: MASK_OUT,
        params: FrameDifferenceParams::PARAMS,
        paths: FrameDifference::supported_paths,
        instantiate: |params| {
            difference_mask(
                FrameDifference::new(FrameDifferenceParams::from_params(params).config()),
                |op, prev, current, dst| op.apply(FrameDifferenceArgs { prev, current, dst }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::MotionThresholdDifference,
        name: "motion.threshold_difference",
        summary: "Hysteresis motion mask against the previous frame: changes above `high` start motion, changes above `low` connected to them extend it.",
        inputs: FRAME_IN,
        outputs: MASK_OUT,
        params: ThresholdDifferenceConfig::PARAMS,
        paths: ThresholdDifference::supported_paths,
        instantiate: |params| {
            difference_mask(
                ThresholdDifference::new(ThresholdDifferenceConfig::from_params(params)),
                |op, prev, current, dst| op.apply(FrameDifferenceArgs { prev, current, dst }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::MotionAbsoluteDifference,
        name: "motion.absolute_difference",
        summary: "Per-pixel luma change against the previous frame, as an R8 heat map.",
        inputs: FRAME_IN,
        outputs: &[OpPort::new("frame", IoKind::Frame)],
        params: eidos_core::catalog::NoParams::PARAMS,
        paths: AbsoluteDifference::supported_paths,
        instantiate: |_| {
            boxed(AbsoluteDifferenceOp {
                op: AbsoluteDifference::new(LumaPolicy::PreferNative),
                previous: PreviousLuma::default(),
                lender: Lender::default(),
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::MotionSceneChange,
        name: "motion.scene_change",
        summary: "How much of the frame changed since the previous frame: changed pixels, mean change and a normalized score.",
        inputs: FRAME_IN,
        outputs: &[OpPort::new("score", IoKind::SceneChange)],
        params: SceneChangeConfig::PARAMS,
        paths: SceneChangeScorer::supported_paths,
        instantiate: |params| {
            boxed(SceneChangeOp {
                op: SceneChangeScorer::new(SceneChangeConfig::from_params(params)),
                previous: PreviousLuma::default(),
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::MotionRunningAverageBackground,
        name: "motion.running_average_background",
        summary: "Foreground mask against a running-average background model the node keeps.",
        inputs: FRAME_IN,
        outputs: MASK_OUT,
        params: RunningAverageBackgroundConfig::PARAMS,
        paths: RunningAverageBackground::supported_paths,
        instantiate: |params| {
            background(
                RunningAverageBackground::new(RunningAverageBackgroundConfig::from_params(params)),
                |op, frame, dst| op.apply(RunningAverageBackgroundArgs { frame, dst }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::MotionRunningVarianceBackground,
        name: "motion.running_variance_background",
        summary: "Foreground mask against a running mean-and-variance background model the node keeps.",
        inputs: FRAME_IN,
        outputs: MASK_OUT,
        params: RunningVarianceBackgroundConfig::PARAMS,
        paths: RunningVarianceBackground::supported_paths,
        instantiate: |params| {
            background(
                RunningVarianceBackground::new(RunningVarianceBackgroundConfig::from_params(
                    params,
                )),
                |op, frame, dst| op.apply(RunningVarianceBackgroundArgs { frame, dst }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::MotionTrail,
        name: "motion.trail",
        summary: "A heat map the motion mask warms and stillness cools, kept across frames (R8).",
        inputs: &[OpPort::new("mask", IoKind::Mask)],
        outputs: &[OpPort::new("frame", IoKind::Frame)],
        params: MotionTrailConfig::PARAMS,
        paths: MotionTrail::supported_paths,
        instantiate: |params| {
            boxed(TrailOp {
                op: MotionTrail::new(MotionTrailConfig::from_params(params)),
                mask: Held::default(),
                heat: None,
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::MotionHeatMapFade,
        name: "motion.heat_map_fade",
        summary: "A heat map cooled by a fixed step.",
        inputs: FRAME_IN,
        outputs: &[OpPort::new("frame", IoKind::Frame)],
        params: HeatMapFadeConfig::PARAMS,
        paths: HeatMapFade::supported_paths,
        instantiate: |params| {
            boxed(FadeOp {
                op: HeatMapFade::new(HeatMapFadeConfig::from_params(params)),
                lender: Lender::default(),
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::MotionHighlighter,
        name: "motion.highlight",
        summary: "A copy of packed colour with the mask's pixels painted in a colour.",
        inputs: &[
            OpPort::new("frame", IoKind::Frame),
            OpPort::new("mask", IoKind::Mask),
        ],
        outputs: &[OpPort::new("frame", IoKind::Frame)],
        params: HighlightParams::PARAMS,
        paths: MotionHighlighter::supported_paths,
        instantiate: |params| {
            let params = HighlightParams::from_params(params);
            boxed(HighlightOp {
                op: MotionHighlighter::new(params.config()),
                blend: params.blend,
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::MotionRegionTracks,
        name: "motion.regions",
        summary: "Connected regions of a motion mask: area and bounding box of each.",
        inputs: &[OpPort::new("mask", IoKind::Mask)],
        outputs: &[OpPort::new("components", IoKind::Components)],
        params: eidos_core::catalog::NoParams::PARAMS,
        paths: MotionRegionExtractor::supported_paths,
        instantiate: |_| {
            boxed(RegionsOp {
                op: MotionRegionExtractor::new(),
                mask: Held::default(),
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::MotionSparseLucasKanade,
        name: "motion.sparse_flow",
        summary: "Pyramidal Lucas-Kanade flow of a grid of points from the previous frame of the stream: each point's motion, status and mean window error.",
        inputs: FRAME_IN,
        outputs: &[OpPort::new("flow", IoKind::Flow)],
        params: SparseFlowParams::PARAMS,
        paths: SparseLucasKanade::supported_paths,
        instantiate: |params| {
            let params = SparseFlowParams::from_params(params);
            boxed(SparseFlowOp {
                op: SparseLucasKanade::new(params.config()),
                spacing: params.spacing,
                previous: PreviousLuma::default(),
                points: Vec::new(),
                grid_size: (0, 0),
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::MotionDenseBlockMatching,
        name: "motion.block_flow",
        summary: "Block-matching flow of a grid against the previous frame of the stream: the displacement with the least absolute difference per grid point.",
        inputs: FRAME_IN,
        outputs: &[OpPort::new("flow", IoKind::Flow)],
        params: BlockFlowParams::PARAMS,
        paths: DenseBlockMatcher::supported_paths,
        instantiate: |params| {
            boxed(BlockFlowOp {
                op: DenseBlockMatcher::new(BlockFlowParams::from_params(params).config()),
                previous: PreviousLuma::default(),
                field: DenseFlowField::default(),
            })
        },
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derived_defaults_match_the_config_defaults() {
        assert_eq!(
            ThresholdDifferenceConfig::from_defaults(),
            ThresholdDifferenceConfig::default()
        );
        assert_eq!(
            MotionTrailConfig::from_defaults(),
            MotionTrailConfig::default()
        );
        assert_eq!(
            HeatMapFadeConfig::from_defaults(),
            HeatMapFadeConfig::default()
        );
        assert_eq!(
            RunningAverageBackgroundConfig::from_defaults(),
            RunningAverageBackgroundConfig::default()
        );
        assert_eq!(
            RunningVarianceBackgroundConfig::from_defaults(),
            RunningVarianceBackgroundConfig::default()
        );
        assert_eq!(
            SceneChangeConfig::from_defaults(),
            SceneChangeConfig::default()
        );
        assert_eq!(
            HighlightParams::from_defaults().config(),
            HighlightMotionConfig::default()
        );
        assert_eq!(
            SparseFlowParams::from_defaults().config(),
            SparseLucasKanadeConfig::default()
        );
        assert_eq!(
            BlockFlowParams::from_defaults().config(),
            DenseBlockMatchingConfig {
                stride: 8,
                ..DenseBlockMatchingConfig::default()
            }
        );
    }
}
