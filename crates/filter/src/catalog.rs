//! The filter operations as catalog entries (`eidos_core::catalog`).
//!
//! Filters read any luma source (R8, GREY, NV12, YUYV or packed RGB) and
//! write an R8 frame of its size. Each entry's parameters are its op's config
//! struct.

use eidos_core::catalog::{
    CatalogOp, IoKind, NoParams, OpDescriptor, OpInputs, OpOutputs, OpParams, OpPort, ParamKind,
    ParamSpec, ParamValue, no_paths,
};
use eidos_core::{CvOperationId, EidosError, FourCc, FrameLease, LumaFrame};
use eidos_frame::catalog::{
    Held, Lender, ensure_frame, frame_size, frame_to_edge, frame_to_luma, luma_in_place, stamp,
};

use crate::{
    ApplyLut, BilateralConfig, BilateralFilter, BlurConfig, BorderMode, BoxBlur, Canny,
    CannyConfig, Clahe, Clahe64, ClaheConfig, ContrastStretch, ContrastStretchConfig,
    ConvolutionConfig, ConvolveLuma, ConvolveLumaF32, DifferenceOfGaussians,
    DifferenceOfGaussiansConfig, EdgeArgs, EdgeConfig, EdgeFrame, EdgeLuma, EdgeToEdgeArgs,
    EidosResult, EqualizeHistogram, F32KernelConfig, F32KernelPlan, FastGuidedFilter,
    FastGuidedFilterConfig, FrameToFrameArgs, FrameToOwnedPyramidArgs, GammaConfig,
    GammaCorrection, GaussianBlur, GradientOutput, GradientOutputArgs, HighBoostConfig,
    HighBoostSharpen, ImagePyramid, ImagePyramidConfig, ImagePyramidOutput,
    IntegralMeanStddevNormalize, IntegralMeanStddevNormalizeConfig, KernelNormalization,
    LaplacianOfGaussian, LaplacianOfGaussianConfig, LocalFilter, LocalFilterConfig,
    LocalFilterMode, LogIntensityConfig, LogIntensityCorrection, LumaInPlaceArgs, LutArgs,
    MedianBlur, MinMaxNormalize, NonMaxSuppression, NonMaxSuppressionConfig, RecursiveGaussianBlur,
    RecursiveGaussianConfig, RowRingMeanStddevNormalize, RowRingMeanStddevNormalizeConfig,
    SobelEdges, SpeckleDenoise, SpeckleDenoiseConfig, TileMeanGainMapConfig,
    TileMeanGainMapCorrection, TileMeanStddevFixedPointNormalize, TileMeanStddevNormalize,
    TileMeanStddevNormalizeConfig, TilePercentileContrastConfig, TilePercentileContrastStretch,
    UnsharpMask, UnsharpMaskConfig,
};

const FRAME_IN: &[OpPort] = &[OpPort::new("frame", IoKind::Frame)];
const FRAME_OUT: &[OpPort] = &[OpPort::new("frame", IoKind::Frame)];

/// [`BlurConfig`]'s parameters with the radius defaulting to `default` in
/// `1..=max`: the Gaussian's integer kernel and the median window stay
/// narrower than the box filter's.
const fn blur_params(default: i64, max: i64) -> [ParamSpec; 2] {
    let mut params = [BlurConfig::PARAMS[0], BlurConfig::PARAMS[1]];
    params[0].kind = ParamKind::Int { min: 1, max };
    params[0].default = ParamValue::Int(default);
    params
}

const GAUSSIAN_BLUR_PARAMS: [ParamSpec; 2] = blur_params(2, 31);
const MEDIAN_BLUR_PARAMS: [ParamSpec; 2] = blur_params(1, 15);

/// Mode of `filter.local`: the window statistic each output pixel takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::ParamEnum)]
pub enum LocalStatistic {
    Min,
    Max,
    Median,
    Mean,
    /// Max minus min.
    Range,
    /// The value at percentile `rank` of the window.
    Rank,
}

/// Parameters of `filter.local` ([`LocalFilterConfig`], with the rank of
/// [`LocalFilterMode::Rank`] as its own parameter).
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct LocalFilterParams {
    /// Window radius in pixels.
    #[param(default = 1, range(1, 15))]
    pub radius: u32,
    /// Window statistic.
    #[param(default = LocalStatistic::Median)]
    pub statistic: LocalStatistic,
    /// Percentile of the `rank` statistic: 0 the smallest value of the
    /// window, 100 the largest.
    #[param(default = 0, range(0, 100))]
    pub rank: u8,
    /// Pixels outside the frame.
    #[param(default = BorderMode::Reflect101)]
    pub border: BorderMode,
}

impl LocalFilterParams {
    /// The op configuration.
    pub fn config(self) -> LocalFilterConfig {
        LocalFilterConfig {
            radius: self.radius,
            mode: match self.statistic {
                LocalStatistic::Min => LocalFilterMode::Min,
                LocalStatistic::Max => LocalFilterMode::Max,
                LocalStatistic::Median => LocalFilterMode::Median,
                LocalStatistic::Mean => LocalFilterMode::Mean,
                LocalStatistic::Range => LocalFilterMode::Range,
                LocalStatistic::Rank => LocalFilterMode::Rank { rank: self.rank },
            },
            border: self.border,
        }
    }
}

/// The 3x3 kernels of `filter.convolve` ([`ConvolveLuma`] takes `'static`
/// kernels).
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::ParamEnum)]
pub enum ConvolutionKernel {
    /// Copies the input.
    Identity,
    /// Mean of the 3x3 window.
    Box,
    /// `[1 2 1]` binomial smoothing.
    Gaussian,
    /// The centre against its four neighbours.
    Sharpen,
    /// Four-neighbour Laplacian.
    Laplacian,
    /// Diagonal relief.
    Emboss,
}

impl ConvolutionKernel {
    /// The kernel weights, row-major.
    pub fn weights(self) -> &'static [i16] {
        match self {
            Self::Identity => &[0, 0, 0, 0, 1, 0, 0, 0, 0],
            Self::Box => &[1, 1, 1, 1, 1, 1, 1, 1, 1],
            Self::Gaussian => &[1, 2, 1, 2, 4, 2, 1, 2, 1],
            Self::Sharpen => &[0, -1, 0, -1, 5, -1, 0, -1, 0],
            Self::Laplacian => &[0, 1, 0, 1, -4, 1, 0, 1, 0],
            Self::Emboss => &[-2, -1, 0, -1, 1, 1, 0, 1, 2],
        }
    }

    /// Smoothing kernels divide by their weight sum, the others by 1.
    pub fn normalization(self) -> KernelNormalization {
        match self {
            Self::Box | Self::Gaussian => KernelNormalization::Sum,
            _ => KernelNormalization::None,
        }
    }
}

/// Parameters of `filter.convolve`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct ConvolveParams {
    /// Kernel.
    #[param(default = ConvolutionKernel::Gaussian)]
    pub kernel: ConvolutionKernel,
    /// Added to every result before saturating, e.g. 128 to centre a
    /// Laplacian.
    #[param(default = 0, range(-255, 255))]
    pub offset: i32,
    /// Pixels outside the frame.
    #[param(default = BorderMode::Reflect101)]
    pub border: BorderMode,
}

impl ConvolveParams {
    /// The op configuration.
    pub fn config(self) -> ConvolutionConfig {
        ConvolutionConfig {
            kernel: self.kernel.weights(),
            width: 3,
            height: 3,
            divisor: 1,
            offset: self.offset,
            border: self.border,
            normalization: self.kernel.normalization(),
        }
    }
}

/// `filter.convolve_f32`: a frame convolved with the kernel on the
/// `kernel` input, the plan rebuilt only when the kernel changes.
struct ConvolveF32Op {
    op: Option<ConvolveLumaF32>,
    lender: Lender<LumaFrame>,
}

impl CatalogOp for ConvolveF32Op {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let src = inputs.get::<FrameLease>(0)?;
        let kernel = inputs.get::<F32KernelConfig>(1)?;
        if self
            .op
            .as_ref()
            .is_none_or(|op| op.plan().config() != kernel)
        {
            self.op = Some(ConvolveLumaF32::new(F32KernelPlan::new(kernel.clone())?));
        }
        let Some(op) = &mut self.op else {
            return Ok(());
        };
        let dst = outputs.get::<FrameLease>(0)?;
        let (width, height) = frame_size(src);
        ensure_frame(dst, FourCc::R8, width, height)?;
        stamp(dst, src);
        self.lender
            .lend(dst, |dst| op.apply(FrameToFrameArgs { src, dst }))
    }
}

/// `filter.apply_lut`: the frame's luma mapped through the 256-entry table
/// on the `lut` input.
struct ApplyLutOp {
    op: ApplyLut,
    table: [u8; 256],
    lender: Lender<LumaFrame>,
}

impl CatalogOp for ApplyLutOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let src = inputs.get::<FrameLease>(0)?;
        let table = inputs.get::<[u8; 256]>(1)?;
        if *table != self.table {
            self.table = *table;
            self.op = ApplyLut::new(*table);
        }
        let dst = outputs.get::<FrameLease>(0)?;
        let (width, height) = frame_size(src);
        ensure_frame(dst, FourCc::R8, width, height)?;
        stamp(dst, src);
        eidos_frame::catalog::copy_luma(src, dst)?;
        let op = &mut self.op;
        self.lender.lend(dst, |frame| op.apply(LutArgs { frame }))
    }
}

/// `filter.gradient`: magnitude and quantized orientation.
struct GradientOp {
    op: GradientOutput,
    magnitude: Lender<EdgeFrame>,
    orientation: Lender<LumaFrame>,
}

impl CatalogOp for GradientOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let src = inputs.get::<FrameLease>(0)?;
        let (width, height) = frame_size(src);
        let (magnitude, orientation) = outputs.pair::<FrameLease, FrameLease>()?;
        for dst in [&mut *magnitude, &mut *orientation] {
            ensure_frame(dst, FourCc::R8, width, height)?;
            stamp(dst, src);
        }
        let Self {
            op,
            magnitude: magnitude_lender,
            orientation: orientation_lender,
        } = self;
        magnitude_lender.lend(magnitude, |magnitude| {
            orientation_lender.lend(orientation, |orientation| {
                op.apply(GradientOutputArgs {
                    src,
                    magnitude,
                    orientation: Some(orientation),
                })
            })
        })
    }
}

/// `filter.non_max_suppression`: edge thinning along the gradient. The
/// inputs are copied into raster wrappers the op reads (it takes an
/// `EdgeFrame` and a `LumaFrame`, not frames).
struct NonMaxOp {
    op: NonMaxSuppression,
    magnitude: Held<EdgeFrame>,
    orientation: Held<LumaFrame>,
    lender: Lender<EdgeFrame>,
}

impl CatalogOp for NonMaxOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let magnitude_in = inputs.get::<FrameLease>(0)?;
        let orientation_in = inputs.get::<FrameLease>(1)?;
        let (width, height) = frame_size(magnitude_in);
        if frame_size(orientation_in) != (width, height) {
            return Err(EidosError::IncompatibleFrames {
                reason: "magnitude and orientation sizes differ",
            });
        }
        let Self {
            op,
            magnitude,
            orientation,
            lender,
        } = self;
        let magnitude = magnitude.copy_of(magnitude_in)?;
        let orientation = orientation.copy_of(orientation_in)?;
        let dst = outputs.get::<FrameLease>(0)?;
        ensure_frame(dst, FourCc::R8, width, height)?;
        stamp(dst, magnitude_in);
        lender.lend(dst, |dst| {
            op.apply(EdgeToEdgeArgs {
                magnitude,
                orientation,
                dst,
            })
        })
    }
}

/// `filter.pyramid`: the frame and its 2x-downsampled levels.
struct PyramidOp {
    op: ImagePyramid,
}

impl CatalogOp for PyramidOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let src = inputs.get::<FrameLease>(0)?;
        let pyramid = outputs.get::<ImagePyramidOutput>(0)?;
        self.op
            .apply_into(FrameToOwnedPyramidArgs { src }, pyramid)?;
        for level in &mut pyramid.levels {
            stamp(level.as_frame_mut(), src);
        }
        Ok(())
    }
}

/// Every filter operation.
pub fn operations() -> &'static [OpDescriptor] {
    OPERATIONS
}

const OPERATIONS: &[OpDescriptor] = &[
    OpDescriptor {
        id: CvOperationId::FilterGaussianBlur,
        name: "filter.gaussian_blur",
        summary: "Gaussian blur of the luma plane.",
        inputs: FRAME_IN,
        outputs: FRAME_OUT,
        params: &GAUSSIAN_BLUR_PARAMS,
        paths: GaussianBlur::supported_paths,
        instantiate: |params| {
            frame_to_luma(
                GaussianBlur::new(BlurConfig::from_params(params)),
                |op, src, dst| op.apply(FrameToFrameArgs { src, dst }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::FilterBoxBlur,
        name: "filter.box_blur",
        summary: "Box (mean) blur of the luma plane.",
        inputs: FRAME_IN,
        outputs: FRAME_OUT,
        params: BlurConfig::PARAMS,
        paths: BoxBlur::supported_paths,
        instantiate: |params| {
            frame_to_luma(
                BoxBlur::new(BlurConfig::from_params(params)),
                |op, src, dst| op.apply(FrameToFrameArgs { src, dst }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::FilterMedianBlur,
        name: "filter.median_blur",
        summary: "Median blur of the luma plane.",
        inputs: FRAME_IN,
        outputs: FRAME_OUT,
        params: &MEDIAN_BLUR_PARAMS,
        paths: MedianBlur::supported_paths,
        instantiate: |params| {
            frame_to_luma(
                MedianBlur::new(BlurConfig::from_params(params)),
                |op, src, dst| op.apply(FrameToFrameArgs { src, dst }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::FilterBilateral,
        name: "filter.bilateral",
        summary: "Edge-preserving bilateral filter of the luma plane.",
        inputs: FRAME_IN,
        outputs: FRAME_OUT,
        params: BilateralConfig::PARAMS,
        paths: BilateralFilter::supported_paths,
        instantiate: |params| {
            frame_to_luma(
                BilateralFilter::new(BilateralConfig::from_params(params)),
                |op, src, dst| op.apply(FrameToFrameArgs { src, dst }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::FilterGaussianBlur,
        name: "filter.recursive_gaussian",
        summary: "Recursive (IIR) Gaussian blur of the luma plane; its cost does not grow with sigma.",
        inputs: FRAME_IN,
        outputs: FRAME_OUT,
        params: RecursiveGaussianConfig::PARAMS,
        paths: no_paths,
        instantiate: |params| {
            frame_to_luma(
                RecursiveGaussianBlur::new(RecursiveGaussianConfig::from_params(params)),
                |op, src, dst| op.apply(FrameToFrameArgs { src, dst }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::FilterFastGuided,
        name: "filter.fast_guided",
        summary: "Fast guided filter of the luma plane, self-guided: edge-preserving smoothing.",
        inputs: FRAME_IN,
        outputs: FRAME_OUT,
        params: FastGuidedFilterConfig::PARAMS,
        paths: FastGuidedFilter::supported_paths,
        instantiate: |params| {
            frame_to_luma(
                FastGuidedFilter::new(FastGuidedFilterConfig::from_params(params)),
                |op, src, dst| op.apply(FrameToFrameArgs { src, dst }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::FilterLocal,
        name: "filter.local",
        summary: "Local window statistic of the luma plane: min, max, median, mean, range or rank.",
        inputs: FRAME_IN,
        outputs: FRAME_OUT,
        params: LocalFilterParams::PARAMS,
        paths: LocalFilter::supported_paths,
        instantiate: |params| {
            frame_to_luma(
                LocalFilter::new(LocalFilterParams::from_params(params).config()),
                |op, src, dst| op.apply(FrameToFrameArgs { src, dst }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::FilterSpeckleDenoise,
        name: "filter.speckle_denoise",
        summary: "Speckle denoise: replaces isolated outliers with the local median.",
        inputs: FRAME_IN,
        outputs: FRAME_OUT,
        params: SpeckleDenoiseConfig::PARAMS,
        paths: SpeckleDenoise::supported_paths,
        instantiate: |params| {
            frame_to_luma(
                SpeckleDenoise::new(SpeckleDenoiseConfig::from_params(params)),
                |op, src, dst| op.apply(FrameToFrameArgs { src, dst }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::FilterDifferenceOfGaussians,
        name: "filter.difference_of_gaussians",
        summary: "Difference of Gaussians (band-pass) of the luma plane.",
        inputs: FRAME_IN,
        outputs: FRAME_OUT,
        params: DifferenceOfGaussiansConfig::PARAMS,
        paths: DifferenceOfGaussians::supported_paths,
        instantiate: |params| {
            frame_to_luma(
                DifferenceOfGaussians::new(DifferenceOfGaussiansConfig::from_params(params)),
                |op, src, dst| op.apply(FrameToFrameArgs { src, dst }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::FilterConvolveLuma,
        name: "filter.convolve",
        summary: "3x3 integer convolution of the luma plane with a built-in kernel.",
        inputs: FRAME_IN,
        outputs: FRAME_OUT,
        params: ConvolveParams::PARAMS,
        paths: ConvolveLuma::supported_paths,
        instantiate: |params| {
            frame_to_luma(
                ConvolveLuma::new(ConvolveParams::from_params(params).config()),
                |op, src, dst| op.apply(FrameToFrameArgs { src, dst }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::FilterConvolveLumaF32,
        name: "filter.convolve_f32",
        summary: "Convolution of the luma plane with the floating-point kernel on the `kernel` input.",
        inputs: &[
            OpPort::new("frame", IoKind::Frame),
            OpPort::new("kernel", IoKind::Kernel),
        ],
        outputs: FRAME_OUT,
        params: NoParams::PARAMS,
        paths: ConvolveLumaF32::supported_paths,
        instantiate: |_| {
            eidos_core::catalog::boxed(ConvolveF32Op {
                op: None,
                lender: Lender::default(),
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::FilterGammaCorrection,
        name: "filter.gamma",
        summary: "Gamma correction of the luma plane.",
        inputs: FRAME_IN,
        outputs: FRAME_OUT,
        params: GammaConfig::PARAMS,
        paths: GammaCorrection::supported_paths,
        instantiate: |params| {
            luma_in_place(
                GammaCorrection::new(GammaConfig::from_params(params)),
                |op, frame| op.apply(LumaInPlaceArgs { frame }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::FilterLogIntensityCorrection,
        name: "filter.log_intensity",
        summary: "Logarithmic intensity correction of the luma plane: brightens the shadows.",
        inputs: FRAME_IN,
        outputs: FRAME_OUT,
        params: LogIntensityConfig::PARAMS,
        paths: LogIntensityCorrection::supported_paths,
        instantiate: |params| {
            luma_in_place(
                LogIntensityCorrection::new(LogIntensityConfig::from_params(params)),
                |op, frame| op.apply(LumaInPlaceArgs { frame }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::FilterApplyLut,
        name: "filter.apply_lut",
        summary: "The luma plane mapped through the 256-entry table on the `lut` input.",
        inputs: &[
            OpPort::new("frame", IoKind::Frame),
            OpPort::new("lut", IoKind::Lut),
        ],
        outputs: FRAME_OUT,
        params: NoParams::PARAMS,
        paths: ApplyLut::supported_paths,
        instantiate: |_| {
            let mut identity = [0u8; 256];
            for (index, value) in identity.iter_mut().enumerate() {
                *value = index as u8;
            }
            eidos_core::catalog::boxed(ApplyLutOp {
                op: ApplyLut::new(identity),
                table: identity,
                lender: Lender::default(),
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::FilterEqualizeHistogram,
        name: "filter.equalize_histogram",
        summary: "Histogram equalization of the luma plane.",
        inputs: FRAME_IN,
        outputs: FRAME_OUT,
        params: NoParams::PARAMS,
        paths: EqualizeHistogram::supported_paths,
        instantiate: |_| {
            luma_in_place(EqualizeHistogram::new(), |op, frame| {
                op.apply(LumaInPlaceArgs { frame })
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::FilterContrastStretch,
        name: "filter.contrast_stretch",
        summary: "Linear contrast stretch of `low..=high` to the full luma range.",
        inputs: FRAME_IN,
        outputs: FRAME_OUT,
        params: ContrastStretchConfig::PARAMS,
        paths: ContrastStretch::supported_paths,
        instantiate: |params| {
            luma_in_place(
                ContrastStretch::new(ContrastStretchConfig::from_params(params)),
                |op, frame| op.apply(LumaInPlaceArgs { frame }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::FilterMinMaxNormalize,
        name: "filter.min_max_normalize",
        summary: "Min-max normalization of the luma plane to the full range.",
        inputs: FRAME_IN,
        outputs: FRAME_OUT,
        params: NoParams::PARAMS,
        paths: MinMaxNormalize::supported_paths,
        instantiate: |_| {
            luma_in_place(MinMaxNormalize::new(), |op, frame| {
                op.apply(LumaInPlaceArgs { frame }).map(|_| ())
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::FilterTilePercentileContrastStretch,
        name: "filter.tile_percentile_stretch",
        summary: "Per-tile percentile contrast stretch of the luma plane, interpolated between tiles.",
        inputs: FRAME_IN,
        outputs: FRAME_OUT,
        params: TilePercentileContrastConfig::PARAMS,
        paths: TilePercentileContrastStretch::supported_paths,
        instantiate: |params| {
            luma_in_place(
                TilePercentileContrastStretch::new(TilePercentileContrastConfig::from_params(
                    params,
                )),
                |op, frame| op.apply(LumaInPlaceArgs { frame }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::FilterTileMeanStddevNormalize,
        name: "filter.tile_mean_stddev_normalize",
        summary: "Per-tile mean and standard deviation normalization of the luma plane.",
        inputs: FRAME_IN,
        outputs: FRAME_OUT,
        params: TileMeanStddevNormalizeConfig::PARAMS,
        paths: TileMeanStddevNormalize::supported_paths,
        instantiate: |params| {
            luma_in_place(
                TileMeanStddevNormalize::new(TileMeanStddevNormalizeConfig::from_params(params)),
                |op, frame| op.apply(LumaInPlaceArgs { frame }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::FilterTileMeanStddevFixedPointNormalize,
        name: "filter.tile_mean_stddev_normalize_fixed",
        summary: "`filter.tile_mean_stddev_normalize` in fixed point.",
        inputs: FRAME_IN,
        outputs: FRAME_OUT,
        params: TileMeanStddevNormalizeConfig::PARAMS,
        paths: TileMeanStddevFixedPointNormalize::supported_paths,
        instantiate: |params| {
            luma_in_place(
                TileMeanStddevFixedPointNormalize::new(TileMeanStddevNormalizeConfig::from_params(
                    params,
                )),
                |op, frame| op.apply(LumaInPlaceArgs { frame }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::FilterIntegralMeanStddevNormalize,
        name: "filter.integral_mean_stddev_normalize",
        summary: "Sliding-window mean and standard deviation normalization of the luma plane (integral images).",
        inputs: FRAME_IN,
        outputs: FRAME_OUT,
        params: IntegralMeanStddevNormalizeConfig::PARAMS,
        paths: IntegralMeanStddevNormalize::supported_paths,
        instantiate: |params| {
            luma_in_place(
                IntegralMeanStddevNormalize::new(IntegralMeanStddevNormalizeConfig::from_params(
                    params,
                )),
                |op, frame| op.apply(LumaInPlaceArgs { frame }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::FilterRowRingMeanStddevNormalize,
        name: "filter.row_ring_mean_stddev_normalize",
        summary: "Sliding-window mean and standard deviation normalization of the luma plane (row ring).",
        inputs: FRAME_IN,
        outputs: FRAME_OUT,
        params: RowRingMeanStddevNormalizeConfig::PARAMS,
        paths: RowRingMeanStddevNormalize::supported_paths,
        instantiate: |params| {
            frame_to_luma(
                RowRingMeanStddevNormalize::new(RowRingMeanStddevNormalizeConfig::from_params(
                    params,
                )),
                |op, src, dst| op.apply(FrameToFrameArgs { src, dst }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::FilterTileMeanGainMapCorrection,
        name: "filter.tile_gain_map",
        summary: "Per-tile gain toward a target mean (vignetting and shading correction) of the luma plane.",
        inputs: FRAME_IN,
        outputs: FRAME_OUT,
        params: TileMeanGainMapConfig::PARAMS,
        paths: TileMeanGainMapCorrection::supported_paths,
        instantiate: |params| {
            luma_in_place(
                TileMeanGainMapCorrection::new(TileMeanGainMapConfig::from_params(params)),
                |op, frame| op.apply(LumaInPlaceArgs { frame }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::FilterClahe,
        name: "filter.clahe",
        summary: "Contrast-limited adaptive histogram equalization (CLAHE).",
        inputs: FRAME_IN,
        outputs: FRAME_OUT,
        params: ClaheConfig::PARAMS,
        paths: Clahe::supported_paths,
        instantiate: |params| {
            luma_in_place(Clahe::new(ClaheConfig::from_params(params)), |op, frame| {
                op.apply(LumaInPlaceArgs { frame })
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::FilterClahe64,
        name: "filter.clahe64",
        summary: "CLAHE with 64-bin histograms: faster, coarser tone curves.",
        inputs: FRAME_IN,
        outputs: FRAME_OUT,
        params: ClaheConfig::PARAMS,
        paths: Clahe64::supported_paths,
        instantiate: |params| {
            luma_in_place(
                Clahe64::new(ClaheConfig::from_params(params)),
                |op, frame| op.apply(LumaInPlaceArgs { frame }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::FilterUnsharpMask,
        name: "filter.unsharp_mask",
        summary: "Unsharp mask sharpening of the luma plane.",
        inputs: FRAME_IN,
        outputs: FRAME_OUT,
        params: UnsharpMaskConfig::PARAMS,
        paths: UnsharpMask::supported_paths,
        instantiate: |params| {
            luma_in_place(
                UnsharpMask::new(UnsharpMaskConfig::from_params(params)),
                |op, frame| op.apply(LumaInPlaceArgs { frame }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::FilterHighBoostSharpen,
        name: "filter.high_boost",
        summary: "High-boost sharpening of the luma plane.",
        inputs: FRAME_IN,
        outputs: FRAME_OUT,
        params: HighBoostConfig::PARAMS,
        paths: HighBoostSharpen::supported_paths,
        instantiate: |params| {
            luma_in_place(
                HighBoostSharpen::new(HighBoostConfig::from_params(params)),
                |op, frame| op.apply(LumaInPlaceArgs { frame }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::FilterSobelEdges,
        name: "filter.sobel",
        summary: "Sobel gradient magnitude of the luma plane.",
        inputs: FRAME_IN,
        outputs: FRAME_OUT,
        params: NoParams::PARAMS,
        paths: SobelEdges::supported_paths,
        instantiate: |_| {
            frame_to_edge(SobelEdges::new(), |op, src, dst| {
                op.apply(EdgeArgs { src, dst })
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::FilterEdgeLuma,
        name: "filter.edges",
        summary: "Gradient magnitude of the luma plane with a choice of operator.",
        inputs: FRAME_IN,
        outputs: FRAME_OUT,
        params: EdgeConfig::PARAMS,
        paths: EdgeLuma::supported_paths,
        instantiate: |params| {
            frame_to_edge(
                EdgeLuma::new(EdgeConfig::from_params(params)),
                |op, src, dst| op.apply(EdgeArgs { src, dst }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::FilterCanny,
        name: "filter.canny",
        summary: "Canny edges of the luma plane: Sobel or Scharr gradient, non-maximum suppression and hysteresis; 255 on edges.",
        inputs: FRAME_IN,
        outputs: FRAME_OUT,
        params: CannyConfig::PARAMS,
        paths: Canny::supported_paths,
        instantiate: |params| {
            frame_to_edge(
                Canny::new(CannyConfig::from_params(params)),
                |op, src, dst| op.apply(EdgeArgs { src, dst }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::FilterGradientOutput,
        name: "filter.gradient",
        summary: "Gradient magnitude and orientation of the luma plane.",
        inputs: FRAME_IN,
        outputs: &[
            OpPort::new("magnitude", IoKind::Frame),
            OpPort::new("orientation", IoKind::Frame),
        ],
        params: EdgeConfig::PARAMS,
        paths: GradientOutput::supported_paths,
        instantiate: |params| {
            eidos_core::catalog::boxed(GradientOp {
                op: GradientOutput::new(EdgeConfig::from_params(params)),
                magnitude: Lender::default(),
                orientation: Lender::default(),
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::FilterNonMaxSuppression,
        name: "filter.non_max_suppression",
        summary: "Non-maximum suppression of a gradient magnitude along its orientation (`filter.gradient`).",
        inputs: &[
            OpPort::new("magnitude", IoKind::Frame),
            OpPort::new("orientation", IoKind::Frame),
        ],
        outputs: FRAME_OUT,
        params: NonMaxSuppressionConfig::PARAMS,
        paths: NonMaxSuppression::supported_paths,
        instantiate: |params| {
            eidos_core::catalog::boxed(NonMaxOp {
                op: NonMaxSuppression::new(NonMaxSuppressionConfig::from_params(params)),
                magnitude: Held::default(),
                orientation: Held::default(),
                lender: Lender::default(),
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::FilterLaplacianOfGaussian,
        name: "filter.laplacian_of_gaussian",
        summary: "Laplacian of Gaussian of the luma plane.",
        inputs: FRAME_IN,
        outputs: FRAME_OUT,
        params: LaplacianOfGaussianConfig::PARAMS,
        paths: LaplacianOfGaussian::supported_paths,
        instantiate: |params| {
            frame_to_edge(
                LaplacianOfGaussian::new(LaplacianOfGaussianConfig::from_params(params)),
                |op, src, dst| op.apply(EdgeArgs { src, dst }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::FilterImagePyramid,
        name: "filter.pyramid",
        summary: "Gaussian image pyramid of the luma plane: the frame and its 2x-downsampled levels.",
        inputs: FRAME_IN,
        outputs: &[OpPort::new("pyramid", IoKind::Pyramid)],
        params: ImagePyramidConfig::PARAMS,
        paths: ImagePyramid::supported_paths,
        instantiate: |params| {
            eidos_core::catalog::boxed(PyramidOp {
                op: ImagePyramid::new(ImagePyramidConfig::from_params(params)),
            })
        },
    },
];

#[cfg(test)]
mod tests {
    use eidos_core::catalog::ParamEnum;

    use super::*;

    #[test]
    fn convolution_kernels_are_valid() {
        for index in 0..ConvolutionKernel::VARIANTS.len() {
            let kernel = ConvolutionKernel::from_index(index as u16).expect("kernel");
            let params = ConvolveParams {
                kernel,
                ..ConvolveParams::from_defaults()
            };
            assert!(
                crate::convolution::validate_kernel(params.config()).is_ok(),
                "{kernel:?}"
            );
        }
    }
}
