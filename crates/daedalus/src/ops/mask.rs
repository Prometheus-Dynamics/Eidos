//! Masks: thresholds into a mask, morphology and mask cleanup.

use eidos_mask::{
    AdaptiveGaussianThreshold, AdaptiveMeanThreshold, AdaptiveThresholdConfig, AreaCleanupConfig,
    BorderClear, BradleyRothThreshold, BradleyRothThresholdConfig, HoleFill, HysteresisThreshold,
    HysteresisThresholdConfig, InvertMask, InvertMaskArgs, LocalThresholdConfig, MajorityFilter,
    MaskInPlaceArgs, Morphology, MorphologyArgs, MorphologyConfig, MorphologyOp,
    NeighborhoodConfig, NiblackThreshold, OtsuThreshold, OtsuThresholdArgs, RemoveSmallHoles,
    RemoveSmallNoise, SauvolaThreshold, Skeletonize, SkeletonizeAlgorithm, SkeletonizeConfig,
    ThresholdArgs, ThresholdConfig, ThresholdLuma, ThresholdPolarity, TriangleThreshold,
};

use super::op_nodes;
use crate::config::config_enum;

config_enum! {
    /// Morphological operation of `mask.morphology`.
    pub enum MorphologyOperation: "eidos:morphology_op" {
        Erode = "erode",
        Dilate = "dilate",
        /// Erode then dilate: removes small foreground specks.
        Open = "open",
        /// Dilate then erode: fills small holes.
        Close = "close",
        /// Dilation minus erosion: the outline.
        Gradient = "gradient",
        /// Mask minus its opening.
        TopHat = "top_hat",
        /// Closing minus the mask.
        BlackHat = "black_hat",
    }
}

impl MorphologyOperation {
    /// The Eidos operation.
    pub fn op(self) -> MorphologyOp {
        match self {
            Self::Erode => MorphologyOp::Erode,
            Self::Dilate => MorphologyOp::Dilate,
            Self::Open => MorphologyOp::Open,
            Self::Close => MorphologyOp::Close,
            Self::Gradient => MorphologyOp::Gradient,
            Self::TopHat => MorphologyOp::TopHat,
            Self::BlackHat => MorphologyOp::BlackHat,
        }
    }
}

config_enum! {
    /// Thinning algorithm of `mask.skeletonize`.
    pub enum SkeletonAlgorithm: "eidos:skeleton_algorithm" {
        /// Repeated erosion and opening.
        IterativeMorphology = "iterative_morphology",
        /// Zhang-Suen thinning.
        ZhangSuen = "zhang_suen",
    }
}

op_nodes! {
    plugin MaskNodes;

    /// Fixed threshold: foreground where luma is at least `level`.
    threshold threshold("mask.threshold", "Fixed threshold", ThresholdState)
    ThresholdNodeConfig {
        /// Smallest foreground luma.
        level: u8 = 128, range(0, 255);
    }
    op ThresholdLuma = |config| ThresholdLuma::new(ThresholdConfig { level: config.level }),
    apply |op, src, dst| op.apply(ThresholdArgs { src, dst });

    /// Adaptive-mean threshold: foreground where luma is at least the local
    /// mean minus `offset`.
    threshold adaptive_mean_threshold("mask.adaptive_mean_threshold", "Adaptive mean threshold", AdaptiveMeanThresholdState)
    AdaptiveMeanThresholdNodeConfig {
        /// Window radius in pixels; the window is `2 * radius + 1` wide.
        radius: usize = 3, range(1, 63);
        /// Subtracted from the local mean.
        offset: i16 = 7, range(-255, 255);
        /// Invert: foreground where luma is below the local mean minus `offset`.
        invert: bool = false;
    }
    op AdaptiveMeanThreshold = |config| AdaptiveMeanThreshold::new(AdaptiveThresholdConfig {
        radius: config.radius,
        offset: config.offset,
    }),
    apply |op, src, dst| op.apply_with_polarity(
        ThresholdArgs { src, dst },
        if config.invert { ThresholdPolarity::BinaryInv } else { ThresholdPolarity::Binary },
    );

    /// Adaptive Gaussian threshold: like the adaptive mean, with a Gaussian
    /// window.
    threshold adaptive_gaussian_threshold("mask.adaptive_gaussian_threshold", "Adaptive Gaussian threshold", AdaptiveGaussianThresholdState)
    AdaptiveGaussianThresholdNodeConfig {
        /// Window radius in pixels.
        radius: usize = 3, range(1, 63);
        /// Subtracted from the local weighted mean.
        offset: i16 = 7, range(-255, 255);
    }
    op AdaptiveGaussianThreshold = |config| AdaptiveGaussianThreshold::new(AdaptiveThresholdConfig {
        radius: config.radius,
        offset: config.offset,
    }),
    apply |op, src, dst| op.apply(ThresholdArgs { src, dst });

    /// Bradley-Roth local threshold.
    threshold bradley_roth_threshold("mask.bradley_roth_threshold", "Bradley-Roth threshold", BradleyRothThresholdState)
    BradleyRothThresholdNodeConfig {
        /// Window radius in pixels.
        radius: usize = 7, range(1, 255);
        /// Foreground when brighter than the local mean less this fraction, in thousandths.
        sensitivity_milli: u16 = 150, range(0, 1000);
    }
    op BradleyRothThreshold = |config| BradleyRothThreshold::new(BradleyRothThresholdConfig {
        radius: config.radius,
        sensitivity_milli: config.sensitivity_milli,
    }),
    apply |op, src, dst| op.apply(ThresholdArgs { src, dst });

    /// Sauvola local threshold: `mean * (1 + k * (stddev / 128 - 1))`.
    threshold sauvola_threshold("mask.sauvola_threshold", "Sauvola threshold", SauvolaThresholdState)
    SauvolaThresholdNodeConfig {
        /// Window radius in pixels.
        radius: usize = 7, range(1, 255);
        /// `k`, in thousandths.
        k_milli: i16 = 340, range(-2000, 2000);
    }
    op SauvolaThreshold = |config| SauvolaThreshold::new(LocalThresholdConfig {
        radius: config.radius,
        k_milli: config.k_milli,
    }),
    apply |op, src, dst| op.apply(ThresholdArgs { src, dst });

    /// Niblack local threshold: `mean + k * stddev`.
    threshold niblack_threshold("mask.niblack_threshold", "Niblack threshold", NiblackThresholdState)
    NiblackThresholdNodeConfig {
        /// Window radius in pixels.
        radius: usize = 7, range(1, 255);
        /// `k`, in thousandths.
        k_milli: i16 = -200, range(-2000, 2000);
    }
    op NiblackThreshold = |config| NiblackThreshold::new(LocalThresholdConfig {
        radius: config.radius,
        k_milli: config.k_milli,
    }),
    apply |op, src, dst| op.apply(ThresholdArgs { src, dst });

    /// Hysteresis threshold: luma at least `high` starts foreground, luma
    /// at least `low` connected to it extends it.
    threshold hysteresis_threshold("mask.hysteresis_threshold", "Hysteresis threshold", HysteresisThresholdState)
    HysteresisThresholdNodeConfig {
        /// Weak foreground.
        low: u8 = 64, range(0, 255);
        /// Strong foreground.
        high: u8 = 128, range(0, 255);
    }
    op HysteresisThreshold = |config| HysteresisThreshold::new(HysteresisThresholdConfig {
        low: config.low,
        high: config.high,
    }),
    apply |op, src, dst| op.apply(ThresholdArgs { src, dst });

    /// Otsu's global threshold.
    threshold otsu_threshold("mask.otsu_threshold", "Otsu threshold", OtsuThresholdState)
    OtsuThresholdConfig {}
    op OtsuThreshold = |_config| OtsuThreshold::new(),
    apply |op, src, dst| op.apply(OtsuThresholdArgs { src, dst }).map(|_| ());

    /// Triangle global threshold.
    threshold triangle_threshold("mask.triangle_threshold", "Triangle threshold", TriangleThresholdState)
    TriangleThresholdConfig {}
    op TriangleThreshold = |_config| TriangleThreshold::new(),
    apply |op, src, dst| op.apply(OtsuThresholdArgs { src, dst }).map(|_| ());

    /// Binary morphology with a square structuring element.
    mask_to_mask morphology("mask.morphology", "Morphology", MorphologyState)
    MorphologyNodeConfig {
        /// Operation.
        operation: MorphologyOperation = MorphologyOperation::Open;
        /// Structuring element radius; the square is `2 * radius + 1` wide.
        radius: usize = 1, range(0, 63);
    }
    op Morphology = |config| Morphology::new(MorphologyConfig {
        op: config.operation.op(),
        radius: config.radius,
    }),
    apply |op, src, dst| op.apply(MorphologyArgs { src, dst });

    /// One-pixel-wide skeleton of the mask.
    mask_to_mask skeletonize("mask.skeletonize", "Skeletonize", SkeletonizeState)
    SkeletonizeNodeConfig {
        /// Thinning algorithm.
        algorithm: SkeletonAlgorithm = SkeletonAlgorithm::IterativeMorphology;
    }
    op Skeletonize = |config| Skeletonize::with_config(SkeletonizeConfig {
        algorithm: match config.algorithm {
            SkeletonAlgorithm::IterativeMorphology => SkeletonizeAlgorithm::IterativeMorphology,
            SkeletonAlgorithm::ZhangSuen => SkeletonizeAlgorithm::ZhangSuenThinning,
        },
    }),
    apply |op, src, dst| op.apply(MorphologyArgs { src, dst });

    /// Inverts the mask.
    mask_in_place invert("mask.invert", "Invert mask", InvertState)
    InvertConfig {}
    op InvertMask = |_config| InvertMask::new(),
    apply |op, src, dst| op.apply(InvertMaskArgs { mask: dst });

    /// Removes foreground components that touch the frame border.
    mask_in_place border_clear("mask.border_clear", "Clear border components", BorderClearState)
    BorderClearConfig {}
    op BorderClear = |_config| BorderClear::new(),
    apply |op, src, dst| op.apply(MaskInPlaceArgs { mask: dst });

    /// Fills background holes enclosed by foreground.
    mask_in_place hole_fill("mask.hole_fill", "Fill holes", HoleFillState)
    HoleFillConfig {}
    op HoleFill = |_config| HoleFill::new(),
    apply |op, src, dst| op.apply(MaskInPlaceArgs { mask: dst });

    /// Majority vote over a square window.
    mask_in_place majority("mask.majority", "Majority filter", MajorityState)
    MajorityConfig {
        /// Window radius; the window is `2 * radius + 1` wide.
        radius: u32 = 1, range(0, 31);
        /// Foreground when at least this many window pixels are; 0 is half the window plus one.
        threshold: u32 = 0, range(0, 16129);
    }
    op MajorityFilter = |config| MajorityFilter::new(NeighborhoodConfig {
        radius: config.radius,
        threshold: config.threshold,
    }),
    apply |op, src, dst| op.apply(MaskInPlaceArgs { mask: dst });

    /// Removes foreground components of at most `max_area` pixels.
    mask_in_place remove_small_noise("mask.remove_small_noise", "Remove small components", RemoveSmallNoiseState)
    RemoveSmallNoiseConfig {
        /// Largest component area removed, in pixels.
        max_area: u32 = 16, range(0, 100000000);
    }
    op RemoveSmallNoise = |config| RemoveSmallNoise::new(AreaCleanupConfig { max_area: config.max_area }),
    apply |op, src, dst| op.apply(MaskInPlaceArgs { mask: dst });

    /// Fills enclosed background holes of at most `max_area` pixels.
    mask_in_place remove_small_holes("mask.remove_small_holes", "Fill small holes", RemoveSmallHolesState)
    RemoveSmallHolesConfig {
        /// Largest hole area filled, in pixels.
        max_area: u32 = 16, range(0, 100000000);
    }
    op RemoveSmallHoles = |config| RemoveSmallHoles::new(AreaCleanupConfig { max_area: config.max_area }),
    apply |op, src, dst| op.apply(MaskInPlaceArgs { mask: dst });
}
