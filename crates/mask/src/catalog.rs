//! The mask operations as catalog entries (`eidos_core::catalog`).
//!
//! Thresholds read any luma source and write a mask of its size; mask ops
//! read and write masks (`MaskFrame`, 255 foreground). Each entry's
//! parameters are its op's config struct, or a parameter struct here when the
//! op takes its settings as call arguments.

use eidos_core::catalog::{
    CatalogOp, IoKind, NoParams, OpDescriptor, OpInputs, OpOutputs, OpParams, OpPort, boxed,
    no_paths,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{CvOperationId, EidosError, MaskFrame};
use eidos_frame::catalog::{
    copy_plane, ensure_mask, frame_size, frame_to_mask, frame_to_r8, mask_in_place, mask_to_mask,
    stamp,
};

use crate::{
    AdaptiveGaussianThreshold, AdaptiveMeanThreshold, AdaptiveThresholdConfig, AreaCleanupConfig,
    BorderClear, BradleyRothThreshold, BradleyRothThresholdConfig, Components, ConnectedComponents,
    ConnectedComponentsArgs, Connectivity, DistanceMetric, DistanceTransform,
    DistanceTransformArgs, EidosResult, FloodFillOutputMode, GradientGate, GradientGateArgs,
    GradientGateConfig, GrayscaleArithmetic, GrayscaleArithmeticArgs, GrayscaleArithmeticConfig,
    GrayscaleArithmeticOp, GrayscaleMorphology3x3, GrayscaleMorphology3x3Args,
    GrayscaleMorphology3x3Config, HitOrMiss, HitOrMissArgs, HitOrMissKernel, HitOrMissValue,
    HoleFill, HysteresisThreshold, HysteresisThresholdConfig, IntegralNiblackThreshold,
    IntegralSauvolaThreshold, InvertMask, InvertMaskArgs, LabelImage, LocalThresholdConfig,
    LumaFloodFillArgs, LumaFloodFillConfig, MajorityFilter, MaskCombine, MaskCombineArgs,
    MaskCombineOp, MaskCopy, MaskCopyArgs, MaskDownscale, MaskDownscaleArgs, MaskDownscaleConfig,
    MaskFill, MaskFillArgs, MaskInPlaceArgs, MaskSparseApply, MaskSparseApplyArgs,
    MeanSauvolaCascadeThreshold, MeanSauvolaCascadeThresholdConfig, MorphologicalReconstruction,
    MorphologicalReconstructionArgs, Morphology, MorphologyArgs, MorphologyConfig,
    NeighborhoodConfig, NiblackThreshold, OtsuThreshold, OtsuThresholdArgs, RemoveSmallHoles,
    RemoveSmallNoise, SauvolaThreshold, SeededFloodFill, SeededFloodFillArgs,
    SeededFloodFillConfig, Skeletonize, SkeletonizeConfig, SparsePruner, ThresholdArgs,
    ThresholdConfig, ThresholdLuma, ThresholdPolarity, ToleranceLumaFloodFill, TriangleThreshold,
    WatershedPrep, WatershedPrepConfig,
};

const FRAME_IN: &[OpPort] = &[OpPort::new("frame", IoKind::Frame)];
const MASK_IN: &[OpPort] = &[OpPort::new("mask", IoKind::Mask)];
const MASK_OUT: &[OpPort] = &[OpPort::new("mask", IoKind::Mask)];
const TWO_MASKS_IN: &[OpPort] = &[
    OpPort::new("lhs", IoKind::Mask),
    OpPort::new("rhs", IoKind::Mask),
];

/// Parameters of `mask.adaptive_mean_threshold`: the adaptive threshold
/// and the polarity [`AdaptiveMeanThreshold::apply_with_polarity`] takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct AdaptiveMeanThresholdParams {
    /// Window radius in pixels; the window is `2 * radius + 1` wide.
    #[param(default = 3, range(1, 63), unit = "px")]
    pub radius: usize,
    /// Subtracted from the local mean.
    #[param(default = 7, range(-255, 255))]
    pub offset: i16,
    /// Invert: foreground where luma is below the local mean minus `offset`.
    #[param(default = false)]
    pub invert: bool,
}

impl AdaptiveMeanThresholdParams {
    pub fn config(self) -> AdaptiveThresholdConfig {
        AdaptiveThresholdConfig {
            radius: self.radius,
            offset: self.offset,
        }
    }

    pub fn polarity(self) -> ThresholdPolarity {
        if self.invert {
            ThresholdPolarity::BinaryInv
        } else {
            ThresholdPolarity::Binary
        }
    }
}

/// Parameters of the Niblack thresholds: [`LocalThresholdConfig`] with
/// Niblack's usual `k` of -0.2 as the default.
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct NiblackParams {
    /// Window radius in pixels.
    #[param(default = 7, range(1, 255), unit = "px")]
    pub radius: usize,
    /// `k`, in thousandths: the threshold is `mean + k * stddev`.
    #[param(default = -200, range(-2000, 2000))]
    pub k_milli: i16,
}

impl NiblackParams {
    pub fn config(self) -> LocalThresholdConfig {
        LocalThresholdConfig {
            radius: self.radius,
            k_milli: self.k_milli,
        }
    }
}

/// Parameters of `mask.grayscale_arithmetic` ([`GrayscaleArithmeticConfig`]
/// with its optional threshold as a flag and a level).
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct GrayscaleArithmeticParams {
    /// Per-pixel operation on the two luma planes.
    #[param(default = GrayscaleArithmeticOp::AbsDiff)]
    pub op: GrayscaleArithmeticOp,
    /// Write 255 where the result is at least `threshold`, 0 elsewhere,
    /// instead of the result.
    #[param(default = true)]
    pub binarize: bool,
    /// Threshold of `binarize`.
    #[param(default = 16)]
    pub threshold: u8,
}

impl GrayscaleArithmeticParams {
    pub fn config(self) -> GrayscaleArithmeticConfig {
        GrayscaleArithmeticConfig {
            op: self.op,
            threshold: self.binarize.then_some(self.threshold),
        }
    }
}

/// Parameters of `mask.combine`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct CombineParams {
    /// How `lhs` and `rhs` combine.
    #[param(default = MaskCombineOp::And, name = "operation")]
    pub op: MaskCombineOp,
}

/// Parameters of ops that take only a pixel connectivity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct ConnectivityParams {
    /// Which neighbours connect.
    #[param(default = Connectivity::Eight)]
    pub connectivity: Connectivity,
}

/// Parameters of `mask.hit_or_miss`: a 3x3 structuring element, row by row
/// (`k00` the top-left cell, `k11` the centre).
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct HitOrMissParams {
    #[param(default = HitOrMissValue::Any)]
    pub k00: HitOrMissValue,
    #[param(default = HitOrMissValue::Any)]
    pub k01: HitOrMissValue,
    #[param(default = HitOrMissValue::Any)]
    pub k02: HitOrMissValue,
    #[param(default = HitOrMissValue::Any)]
    pub k10: HitOrMissValue,
    #[param(default = HitOrMissValue::Foreground)]
    pub k11: HitOrMissValue,
    #[param(default = HitOrMissValue::Any)]
    pub k12: HitOrMissValue,
    #[param(default = HitOrMissValue::Any)]
    pub k20: HitOrMissValue,
    #[param(default = HitOrMissValue::Any)]
    pub k21: HitOrMissValue,
    #[param(default = HitOrMissValue::Any)]
    pub k22: HitOrMissValue,
}

impl HitOrMissParams {
    pub fn kernel(self) -> HitOrMissKernel {
        HitOrMissKernel::new(
            3,
            3,
            1,
            1,
            vec![
                self.k00, self.k01, self.k02, self.k10, self.k11, self.k12, self.k20, self.k21,
                self.k22,
            ],
        )
    }
}

/// Parameters of `mask.distance_transform`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct DistanceTransformParams {
    /// Distance metric; distances saturate at 255.
    #[param(default = DistanceMetric::L2)]
    pub metric: DistanceMetric,
}

/// Parameters of `mask.seeded_flood_fill`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct SeededFloodFillParams {
    /// Seed column.
    #[param(default = 0)]
    pub seed_x: u32,
    /// Seed row.
    #[param(default = 0)]
    pub seed_y: u32,
    /// Value written into the region connected to the seed.
    #[param(default = 255)]
    pub fill: u8,
}

/// What `mask.luma_flood_fill` writes into the filled region.
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::ParamEnum)]
pub enum FloodFillOutput {
    /// 255 in the region, 0 elsewhere.
    Mask,
    /// The source luma in the region, 0 elsewhere.
    Copy,
    /// `fill_value` in the region, 0 elsewhere.
    Fill,
}

/// Parameters of `mask.luma_flood_fill` ([`LumaFloodFillConfig`] and the
/// seed).
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct LumaFloodFillParams {
    /// Seed column.
    #[param(default = 0)]
    pub seed_x: u32,
    /// Seed row.
    #[param(default = 0)]
    pub seed_y: u32,
    /// Largest luma difference from the seed that joins the region.
    #[param(default = 8)]
    pub tolerance: u8,
    /// What the region holds.
    #[param(default = FloodFillOutput::Mask)]
    pub output: FloodFillOutput,
    /// Value of `fill`.
    #[param(default = 255)]
    pub fill_value: u8,
}

impl LumaFloodFillParams {
    pub fn config(self) -> LumaFloodFillConfig {
        LumaFloodFillConfig {
            tolerance: self.tolerance,
            output: match self.output {
                FloodFillOutput::Mask => FloodFillOutputMode::Mask,
                FloodFillOutput::Copy => FloodFillOutputMode::Copy,
                FloodFillOutput::Fill => FloodFillOutputMode::Fill {
                    value: self.fill_value,
                },
            },
        }
    }
}

/// Parameters of `mask.fill` and `mask.sparse_apply`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct MaskValueParams {
    /// Value written.
    #[param(default = 255)]
    pub value: u8,
}

/// `mask.threshold` and the other frame-to-mask thresholds, built by
/// `frame_to_mask`; this adapter is for ops with a second input.
struct TwoMasksToMask<Op> {
    op: Op,
    apply: fn(&mut Op, &MaskFrame, &MaskFrame, &mut MaskFrame) -> EidosResult<()>,
}

impl<Op: Send> CatalogOp for TwoMasksToMask<Op> {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let lhs = inputs.get::<MaskFrame>(0)?;
        let rhs = inputs.get::<MaskFrame>(1)?;
        let dst = outputs.get::<MaskFrame>(0)?;
        let (width, height) = frame_size(lhs.as_frame());
        ensure_mask(dst, width, height)?;
        stamp(dst.as_frame_mut(), lhs.as_frame().into());
        (self.apply)(&mut self.op, lhs, rhs, dst)
    }
}

fn two_masks_to_mask<Op: Send + 'static>(
    op: Op,
    apply: fn(&mut Op, &MaskFrame, &MaskFrame, &mut MaskFrame) -> EidosResult<()>,
) -> EidosResult<Box<dyn CatalogOp>> {
    boxed(TwoMasksToMask { op, apply })
}

/// `mask.grayscale_arithmetic`: two frames to a mask.
struct ArithmeticOp {
    op: GrayscaleArithmetic,
}

impl CatalogOp for ArithmeticOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let lhs = inputs.frame(0)?;
        let rhs = inputs.frame(1)?;
        let dst = outputs.get::<MaskFrame>(0)?;
        let (width, height) = frame_size(&lhs);
        ensure_mask(dst, width, height)?;
        stamp(dst.as_frame_mut(), lhs);
        self.op.apply(GrayscaleArithmeticArgs { lhs, rhs, dst })
    }
}

/// `mask.connected_components`: the components of a mask.
struct ComponentsOp {
    op: ConnectedComponents,
}

impl CatalogOp for ComponentsOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let mask = inputs.get::<MaskFrame>(0)?;
        let components = self.op.apply(ConnectedComponentsArgs { mask })?;
        let (out, labels) = outputs.pair::<Components, LabelImage>()?;
        out.items.clear();
        out.items.extend_from_slice(&components.items);
        self.op.label_image_into(labels);
        Ok(())
    }
}

/// `mask.downscale`: a mask shrunk by an integer factor.
struct DownscaleOp {
    op: MaskDownscale,
    factor: u32,
}

impl CatalogOp for DownscaleOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let src = inputs.get::<MaskFrame>(0)?;
        let dst = outputs.get::<MaskFrame>(0)?;
        let (width, height) = frame_size(src.as_frame());
        let factor = self.factor.max(1);
        ensure_mask(dst, (width / factor).max(1), (height / factor).max(1))?;
        stamp(dst.as_frame_mut(), src.as_frame().into());
        self.op.apply(MaskDownscaleArgs { src, dst })
    }
}

/// `mask.luma_flood_fill`: the region of a frame connected to a seed.
struct LumaFloodFillOp {
    op: ToleranceLumaFloodFill,
    seed: (u32, u32),
}

impl CatalogOp for LumaFloodFillOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let src = inputs.frame(0)?;
        let dst = outputs.get::<MaskFrame>(0)?;
        let (width, height) = frame_size(&src);
        ensure_mask(dst, width, height)?;
        stamp(dst.as_frame_mut(), src);
        self.op
            .apply(LumaFloodFillArgs {
                src,
                dst,
                seed_x: self.seed.0,
                seed_y: self.seed.1,
            })
            .map(|_| ())
    }
}

/// `mask.gradient_gate`: a copy of the mask, gated by the frame's gradient.
struct GradientGateOp {
    op: GradientGate,
}

impl CatalogOp for GradientGateOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let mask = inputs.get::<MaskFrame>(0)?;
        let gray = inputs.frame(1)?;
        let dst = outputs.get::<MaskFrame>(0)?;
        let (width, height) = frame_size(mask.as_frame());
        ensure_mask(dst, width, height)?;
        stamp(dst.as_frame_mut(), mask.as_frame().into());
        copy_plane(mask.as_frame().into(), dst.as_frame_mut())?;
        self.op.apply(GradientGateArgs { mask: dst, gray })
    }
}

/// `mask.sparse_apply`: a copy of `mask` with `value` written where
/// `selection` is foreground.
struct SparseApplyOp {
    op: MaskSparseApply,
    value: u8,
}

impl CatalogOp for SparseApplyOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let mask = inputs.get::<MaskFrame>(0)?;
        let selection = inputs.get::<MaskFrame>(1)?;
        let dst = outputs.get::<MaskFrame>(0)?;
        let (width, height) = frame_size(mask.as_frame());
        if frame_size(selection.as_frame()) != (width, height) {
            return Err(EidosError::IncompatibleFrames {
                reason: "mask and selection sizes differ",
            });
        }
        ensure_mask(dst, width, height)?;
        stamp(dst.as_frame_mut(), mask.as_frame().into());
        copy_plane(mask.as_frame().into(), dst.as_frame_mut())?;
        self.op
            .apply(MaskSparseApplyArgs {
                src: selection,
                dst,
                value: self.value,
            })
            .map(|_| ())
    }
}

/// Every mask operation.
pub fn operations() -> &'static [OpDescriptor] {
    OPERATIONS
}

const OPERATIONS: &[OpDescriptor] = &[
    OpDescriptor {
        id: CvOperationId::MaskThresholdLuma,
        name: "mask.threshold",
        summary: "Fixed threshold: foreground where luma is at least `level`.",
        inputs: FRAME_IN,
        outputs: MASK_OUT,
        params: ThresholdConfig::PARAMS,
        paths: ThresholdLuma::supported_paths,
        instantiate: |params| {
            frame_to_mask(
                ThresholdLuma::new(ThresholdConfig::from_params(params)),
                |op, src, dst| op.apply(ThresholdArgs { src, dst }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::MaskAdaptiveMeanThreshold,
        name: "mask.adaptive_mean_threshold",
        summary: "Adaptive-mean threshold: foreground where luma is at least the local mean minus `offset`.",
        inputs: FRAME_IN,
        outputs: MASK_OUT,
        params: AdaptiveMeanThresholdParams::PARAMS,
        paths: AdaptiveMeanThreshold::supported_paths,
        instantiate: |params| {
            let params = AdaptiveMeanThresholdParams::from_params(params);
            frame_to_mask(
                (
                    AdaptiveMeanThreshold::new(params.config()),
                    params.polarity(),
                ),
                |(op, polarity), src, dst| {
                    op.apply_with_polarity(ThresholdArgs { src, dst }, *polarity)
                },
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::MaskAdaptiveGaussianThreshold,
        name: "mask.adaptive_gaussian_threshold",
        summary: "Adaptive Gaussian threshold: like the adaptive mean, with a Gaussian window.",
        inputs: FRAME_IN,
        outputs: MASK_OUT,
        params: AdaptiveThresholdConfig::PARAMS,
        paths: AdaptiveGaussianThreshold::supported_paths,
        instantiate: |params| {
            frame_to_mask(
                AdaptiveGaussianThreshold::new(AdaptiveThresholdConfig::from_params(params)),
                |op, src, dst| op.apply(ThresholdArgs { src, dst }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::MaskBradleyRothThreshold,
        name: "mask.bradley_roth_threshold",
        summary: "Bradley-Roth local threshold.",
        inputs: FRAME_IN,
        outputs: MASK_OUT,
        params: BradleyRothThresholdConfig::PARAMS,
        paths: BradleyRothThreshold::supported_paths,
        instantiate: |params| {
            frame_to_mask(
                BradleyRothThreshold::new(BradleyRothThresholdConfig::from_params(params)),
                |op, src, dst| op.apply(ThresholdArgs { src, dst }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::MaskSauvolaThreshold,
        name: "mask.sauvola_threshold",
        summary: "Sauvola local threshold: `mean * (1 + k * (stddev / 128 - 1))`.",
        inputs: FRAME_IN,
        outputs: MASK_OUT,
        params: LocalThresholdConfig::PARAMS,
        paths: SauvolaThreshold::supported_paths,
        instantiate: |params| {
            frame_to_mask(
                SauvolaThreshold::new(LocalThresholdConfig::from_params(params)),
                |op, src, dst| op.apply(ThresholdArgs { src, dst }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::MaskNiblackThreshold,
        name: "mask.niblack_threshold",
        summary: "Niblack local threshold: `mean + k * stddev`.",
        inputs: FRAME_IN,
        outputs: MASK_OUT,
        params: NiblackParams::PARAMS,
        paths: NiblackThreshold::supported_paths,
        instantiate: |params| {
            frame_to_mask(
                NiblackThreshold::new(NiblackParams::from_params(params).config()),
                |op, src, dst| op.apply(ThresholdArgs { src, dst }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::MaskIntegralSauvolaThreshold,
        name: "mask.integral_sauvola_threshold",
        summary: "Sauvola local threshold from integral images; the cost does not grow with the radius.",
        inputs: FRAME_IN,
        outputs: MASK_OUT,
        params: LocalThresholdConfig::PARAMS,
        paths: IntegralSauvolaThreshold::supported_paths,
        instantiate: |params| {
            frame_to_mask(
                IntegralSauvolaThreshold::new(LocalThresholdConfig::from_params(params)),
                |op, src, dst| op.apply(ThresholdArgs { src, dst }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::MaskIntegralNiblackThreshold,
        name: "mask.integral_niblack_threshold",
        summary: "Niblack local threshold from integral images; the cost does not grow with the radius.",
        inputs: FRAME_IN,
        outputs: MASK_OUT,
        params: NiblackParams::PARAMS,
        paths: IntegralNiblackThreshold::supported_paths,
        instantiate: |params| {
            frame_to_mask(
                IntegralNiblackThreshold::new(NiblackParams::from_params(params).config()),
                |op, src, dst| op.apply(ThresholdArgs { src, dst }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::MaskMeanSauvolaCascadeThreshold,
        name: "mask.mean_sauvola_cascade_threshold",
        summary: "Adaptive-mean threshold that hands the pixels close to the local mean to a Sauvola threshold.",
        inputs: FRAME_IN,
        outputs: MASK_OUT,
        params: MeanSauvolaCascadeThresholdConfig::PARAMS,
        paths: MeanSauvolaCascadeThreshold::supported_paths,
        instantiate: |params| {
            frame_to_mask(
                MeanSauvolaCascadeThreshold::new(MeanSauvolaCascadeThresholdConfig::from_params(
                    params,
                )),
                |op, src, dst| op.apply(ThresholdArgs { src, dst }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::MaskHysteresisThreshold,
        name: "mask.hysteresis_threshold",
        summary: "Hysteresis threshold: luma at least `high` starts foreground, luma at least `low` connected to it extends it.",
        inputs: FRAME_IN,
        outputs: MASK_OUT,
        params: HysteresisThresholdConfig::PARAMS,
        paths: HysteresisThreshold::supported_paths,
        instantiate: |params| {
            frame_to_mask(
                HysteresisThreshold::new(HysteresisThresholdConfig::from_params(params)),
                |op, src, dst| op.apply(ThresholdArgs { src, dst }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::MaskOtsuThreshold,
        name: "mask.otsu_threshold",
        summary: "Otsu's global threshold.",
        inputs: FRAME_IN,
        outputs: MASK_OUT,
        params: NoParams::PARAMS,
        paths: OtsuThreshold::supported_paths,
        instantiate: |_| {
            frame_to_mask(OtsuThreshold::new(), |op, src, dst| {
                op.apply(OtsuThresholdArgs { src, dst }).map(|_| ())
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::MaskTriangleThreshold,
        name: "mask.triangle_threshold",
        summary: "Triangle global threshold.",
        inputs: FRAME_IN,
        outputs: MASK_OUT,
        params: NoParams::PARAMS,
        paths: TriangleThreshold::supported_paths,
        instantiate: |_| {
            frame_to_mask(TriangleThreshold::new(), |op, src, dst| {
                op.apply(OtsuThresholdArgs { src, dst }).map(|_| ())
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::MaskGrayscaleArithmetic,
        name: "mask.grayscale_arithmetic",
        summary: "Per-pixel arithmetic of two luma planes, optionally thresholded into a mask.",
        inputs: &[
            OpPort::new("lhs", IoKind::Frame),
            OpPort::new("rhs", IoKind::Frame),
        ],
        outputs: MASK_OUT,
        params: GrayscaleArithmeticParams::PARAMS,
        paths: GrayscaleArithmetic::supported_paths,
        instantiate: |params| {
            boxed(ArithmeticOp {
                op: GrayscaleArithmetic::new(
                    GrayscaleArithmeticParams::from_params(params).config(),
                ),
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::MaskCombine,
        name: "mask.combine",
        summary: "Combines two masks of one size: and, or, xor, subtract or replace.",
        inputs: TWO_MASKS_IN,
        outputs: MASK_OUT,
        params: CombineParams::PARAMS,
        paths: MaskCombine::supported_paths,
        instantiate: |params| {
            two_masks_to_mask(
                MaskCombine::new(CombineParams::from_params(params).op),
                |op, lhs, rhs, dst| op.apply(MaskCombineArgs { lhs, rhs, dst }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::MaskMorphology,
        name: "mask.morphology",
        summary: "Binary morphology with a square structuring element.",
        inputs: MASK_IN,
        outputs: MASK_OUT,
        params: MorphologyConfig::PARAMS,
        paths: Morphology::supported_paths,
        instantiate: |params| {
            mask_to_mask(
                Morphology::new(MorphologyConfig::from_params(params)),
                |op, src, dst| op.apply(MorphologyArgs { src, dst }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::MaskMorphology,
        name: "mask.grayscale_morphology",
        summary: "3x3 grayscale morphology of a luma plane: erosion, dilation or gradient.",
        inputs: FRAME_IN,
        outputs: &[OpPort::new("frame", IoKind::Frame)],
        params: GrayscaleMorphology3x3Config::PARAMS,
        paths: GrayscaleMorphology3x3::supported_paths,
        instantiate: |params| {
            frame_to_r8(
                GrayscaleMorphology3x3::new(GrayscaleMorphology3x3Config::from_params(params)),
                |op, src, dst| op.apply(GrayscaleMorphology3x3Args { src, dst }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::MaskHitOrMiss,
        name: "mask.hit_or_miss",
        summary: "Hit-or-miss transform with a 3x3 element: foreground where every cell matches.",
        inputs: MASK_IN,
        outputs: MASK_OUT,
        params: HitOrMissParams::PARAMS,
        paths: HitOrMiss::supported_paths,
        instantiate: |params| {
            mask_to_mask(
                HitOrMiss::new(HitOrMissParams::from_params(params).kernel()),
                |op, src, dst| op.apply(HitOrMissArgs { src, dst }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::MaskMorphologicalReconstruction,
        name: "mask.reconstruct",
        summary: "Morphological reconstruction: the components of `mask` that `marker` touches.",
        inputs: &[
            OpPort::new("marker", IoKind::Mask),
            OpPort::new("mask", IoKind::Mask),
        ],
        outputs: MASK_OUT,
        params: ConnectivityParams::PARAMS,
        paths: MorphologicalReconstruction::supported_paths,
        instantiate: |params| {
            two_masks_to_mask(
                MorphologicalReconstruction::new(
                    ConnectivityParams::from_params(params).connectivity,
                ),
                |op, marker, mask, dst| {
                    op.apply(MorphologicalReconstructionArgs { marker, mask, dst })
                },
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::MaskConnectedComponents,
        name: "mask.connected_components",
        summary: "Connected components of a mask: label, area and bounding box of each, and the label image.",
        inputs: MASK_IN,
        outputs: &[
            OpPort::new("components", IoKind::Components),
            OpPort::new("labels", IoKind::Labels),
        ],
        params: ConnectivityParams::PARAMS,
        paths: ConnectedComponents::supported_paths,
        instantiate: |params| {
            boxed(ComponentsOp {
                op: ConnectedComponents::with_connectivity(
                    ConnectivityParams::from_params(params).connectivity,
                ),
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::MaskDownscale,
        name: "mask.downscale",
        summary: "Shrinks a mask by an integer factor; a pixel is foreground when any of its block is.",
        inputs: MASK_IN,
        outputs: MASK_OUT,
        params: MaskDownscaleConfig::PARAMS,
        paths: MaskDownscale::supported_paths,
        instantiate: |params| {
            let config = MaskDownscaleConfig::from_params(params);
            boxed(DownscaleOp {
                op: MaskDownscale::new(config),
                factor: config.factor,
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::MaskInvert,
        name: "mask.invert",
        summary: "Inverts the mask.",
        inputs: MASK_IN,
        outputs: MASK_OUT,
        params: NoParams::PARAMS,
        paths: InvertMask::supported_paths,
        instantiate: |_| {
            mask_in_place(InvertMask::new(), |op, mask| {
                op.apply(InvertMaskArgs { mask })
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::MaskBorderClear,
        name: "mask.border_clear",
        summary: "Removes foreground components that touch the frame border.",
        inputs: MASK_IN,
        outputs: MASK_OUT,
        params: NoParams::PARAMS,
        paths: BorderClear::supported_paths,
        instantiate: |_| {
            mask_in_place(BorderClear::new(), |op, mask| {
                op.apply(MaskInPlaceArgs { mask })
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::MaskHoleFill,
        name: "mask.hole_fill",
        summary: "Fills background holes enclosed by foreground.",
        inputs: MASK_IN,
        outputs: MASK_OUT,
        params: NoParams::PARAMS,
        paths: HoleFill::supported_paths,
        instantiate: |_| {
            mask_in_place(HoleFill::new(), |op, mask| {
                op.apply(MaskInPlaceArgs { mask })
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::MaskMajorityFilter,
        name: "mask.majority",
        summary: "Majority vote over a square window.",
        inputs: MASK_IN,
        outputs: MASK_OUT,
        params: NeighborhoodConfig::PARAMS,
        paths: MajorityFilter::supported_paths,
        instantiate: |params| {
            mask_in_place(
                MajorityFilter::new(NeighborhoodConfig::from_params(params)),
                |op, mask| op.apply(MaskInPlaceArgs { mask }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::MaskSparsePruner,
        name: "mask.sparse_prune",
        summary: "Removes foreground pixels with at most `threshold` foreground neighbours (at least 1).",
        inputs: MASK_IN,
        outputs: MASK_OUT,
        params: NeighborhoodConfig::PARAMS,
        paths: SparsePruner::supported_paths,
        instantiate: |params| {
            mask_in_place(
                SparsePruner::new(NeighborhoodConfig::from_params(params)),
                |op, mask| op.apply(MaskInPlaceArgs { mask }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::MaskRemoveSmallNoise,
        name: "mask.remove_small_noise",
        summary: "Removes foreground components of at most `max_area` pixels.",
        inputs: MASK_IN,
        outputs: MASK_OUT,
        params: AreaCleanupConfig::PARAMS,
        paths: RemoveSmallNoise::supported_paths,
        instantiate: |params| {
            mask_in_place(
                RemoveSmallNoise::new(AreaCleanupConfig::from_params(params)),
                |op, mask| op.apply(MaskInPlaceArgs { mask }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::MaskRemoveSmallHoles,
        name: "mask.remove_small_holes",
        summary: "Fills enclosed background holes of at most `max_area` pixels.",
        inputs: MASK_IN,
        outputs: MASK_OUT,
        params: AreaCleanupConfig::PARAMS,
        paths: RemoveSmallHoles::supported_paths,
        instantiate: |params| {
            mask_in_place(
                RemoveSmallHoles::new(AreaCleanupConfig::from_params(params)),
                |op, mask| op.apply(MaskInPlaceArgs { mask }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::MaskSkeletonize,
        name: "mask.skeletonize",
        summary: "One-pixel-wide skeleton of the mask.",
        inputs: MASK_IN,
        outputs: MASK_OUT,
        params: SkeletonizeConfig::PARAMS,
        paths: no_paths,
        instantiate: |params| {
            mask_to_mask(
                Skeletonize::with_config(SkeletonizeConfig::from_params(params)),
                |op, src, dst| op.apply(MorphologyArgs { src, dst }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::MaskDistanceTransform,
        name: "mask.distance_transform",
        summary: "Distance of each foreground pixel to the background, saturated at 255.",
        inputs: MASK_IN,
        outputs: MASK_OUT,
        params: DistanceTransformParams::PARAMS,
        paths: DistanceTransform::supported_paths,
        instantiate: |params| {
            mask_to_mask(
                (
                    DistanceTransform::new(),
                    DistanceTransformParams::from_params(params).metric,
                ),
                |(op, metric), src, dst| {
                    op.apply_metric(*metric, DistanceTransformArgs { src, dst })
                },
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::MaskWatershedPrep,
        name: "mask.watershed_prep",
        summary: "Watershed seeds: foreground pixels at least `min_seed_distance` from the background.",
        inputs: MASK_IN,
        outputs: MASK_OUT,
        params: WatershedPrepConfig::PARAMS,
        paths: WatershedPrep::supported_paths,
        instantiate: |params| {
            mask_to_mask(
                WatershedPrep::new(WatershedPrepConfig::from_params(params)),
                |op, src, dst| op.apply(DistanceTransformArgs { src, dst }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::MaskSeededFloodFill,
        name: "mask.seeded_flood_fill",
        summary: "Fills the region of the mask connected to a seed pixel with a value.",
        inputs: MASK_IN,
        outputs: MASK_OUT,
        params: SeededFloodFillParams::PARAMS,
        paths: SeededFloodFill::supported_paths,
        instantiate: |params| {
            let params = SeededFloodFillParams::from_params(params);
            mask_in_place(
                (
                    SeededFloodFill::new(SeededFloodFillConfig { fill: params.fill }),
                    (params.seed_x, params.seed_y),
                ),
                |(op, (seed_x, seed_y)), mask| {
                    op.apply(SeededFloodFillArgs {
                        mask,
                        seed_x: *seed_x,
                        seed_y: *seed_y,
                    })
                    .map(|_| ())
                },
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::MaskToleranceLumaFloodFill,
        name: "mask.luma_flood_fill",
        summary: "The region of a frame connected to a seed within a luma tolerance, as a mask.",
        inputs: FRAME_IN,
        outputs: MASK_OUT,
        params: LumaFloodFillParams::PARAMS,
        paths: ToleranceLumaFloodFill::supported_paths,
        instantiate: |params| {
            let params = LumaFloodFillParams::from_params(params);
            boxed(LumaFloodFillOp {
                op: ToleranceLumaFloodFill::new(params.config()),
                seed: (params.seed_x, params.seed_y),
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::MaskGradientGate,
        name: "mask.gradient_gate",
        summary: "Keeps the mask's foreground only where the frame's luma gradient is at least `min_gradient`.",
        inputs: &[
            OpPort::new("mask", IoKind::Mask),
            OpPort::new("frame", IoKind::Frame),
        ],
        outputs: MASK_OUT,
        params: GradientGateConfig::PARAMS,
        paths: GradientGate::supported_paths,
        instantiate: |params| {
            boxed(GradientGateOp {
                op: GradientGate::new(GradientGateConfig::from_params(params)),
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::MaskCopy,
        name: "mask.copy",
        summary: "Copies the mask.",
        inputs: MASK_IN,
        outputs: MASK_OUT,
        params: NoParams::PARAMS,
        paths: MaskCopy::supported_paths,
        instantiate: |_| {
            mask_to_mask(MaskCopy::new(), |op, src, dst| {
                op.apply(MaskCopyArgs {
                    src,
                    dst,
                    roi: None,
                })
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::MaskFill,
        name: "mask.fill",
        summary: "A mask the size of the input, every pixel set to `value`.",
        inputs: MASK_IN,
        outputs: MASK_OUT,
        params: MaskValueParams::PARAMS,
        paths: MaskFill::supported_paths,
        instantiate: |params| {
            mask_in_place(
                (MaskFill::new(), MaskValueParams::from_params(params).value),
                |(op, value), mask| {
                    op.apply(MaskFillArgs {
                        mask,
                        value: *value,
                        roi: None,
                    })
                },
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::MaskSparseApply,
        name: "mask.sparse_apply",
        summary: "A copy of `mask` with `value` written wherever `selection` is foreground.",
        inputs: &[
            OpPort::new("mask", IoKind::Mask),
            OpPort::new("selection", IoKind::Mask),
        ],
        outputs: MASK_OUT,
        params: MaskValueParams::PARAMS,
        paths: MaskSparseApply::supported_paths,
        instantiate: |params| {
            boxed(SparseApplyOp {
                op: MaskSparseApply::new(),
                value: MaskValueParams::from_params(params).value,
            })
        },
    },
];
