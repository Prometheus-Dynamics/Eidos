use crate::{BorderMode, EdgeFrame, LumaFrame};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{CvMetricsState, FourCc, FrameLease, FrameRef};

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct BlurConfig {
    /// Kernel radius in pixels; the kernel is `2 * radius + 1` wide.
    #[param(default = 2, range(1, 63), unit = "px")]
    pub radius: u32,
    /// Pixels outside the frame.
    #[param(default = BorderMode::Reflect101)]
    pub border: BorderMode,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::ParamEnum)]
pub enum KernelNormalization {
    /// Divide by `divisor` as given.
    None,
    /// Divide by the sum of the kernel weights.
    Sum,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::ParamEnum)]
pub enum EdgeKernel {
    Sobel,
    Laplacian,
    Scharr,
    Prewitt,
    Roberts,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConvolutionConfig {
    pub kernel: &'static [i16],
    pub width: usize,
    pub height: usize,
    pub divisor: i32,
    pub offset: i32,
    pub border: BorderMode,
    pub normalization: KernelNormalization,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct EdgeConfig {
    /// Edge operator.
    #[param(default = EdgeKernel::Sobel, name = "operator")]
    pub kernel: EdgeKernel,
    /// Pixels outside the frame.
    #[param(default = BorderMode::Reflect101)]
    pub border: BorderMode,
}

impl EdgeConfig {
    pub fn sobel() -> Self {
        Self {
            kernel: EdgeKernel::Sobel,
            border: BorderMode::Clamp,
        }
    }

    pub fn laplacian() -> Self {
        Self {
            kernel: EdgeKernel::Laplacian,
            border: BorderMode::Clamp,
        }
    }

    pub fn scharr() -> Self {
        Self {
            kernel: EdgeKernel::Scharr,
            border: BorderMode::Clamp,
        }
    }

    pub fn prewitt() -> Self {
        Self {
            kernel: EdgeKernel::Prewitt,
            border: BorderMode::Clamp,
        }
    }

    pub fn roberts() -> Self {
        Self {
            kernel: EdgeKernel::Roberts,
            border: BorderMode::Clamp,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct ClaheConfig {
    /// Width of each CLAHE tile in pixels.
    ///
    /// This is not an OpenCV-style tile grid count. Use
    /// [`ClaheConfig::from_grid`] when translating a grid such as `8x8` into
    /// pixel tile dimensions for a known frame size.
    #[param(default = 64, range(8, 4096), unit = "px")]
    pub tile_width: u32,
    /// Height of each CLAHE tile in pixels.
    #[param(default = 64, range(8, 4096), unit = "px")]
    pub tile_height: u32,
    /// Per-bin clip limit. `0` disables clipping.
    #[param(default = 40, range(0, 65535))]
    pub clip_limit: u32,
}

impl ClaheConfig {
    pub fn pixel_tiles(tile_width: u32, tile_height: u32, clip_limit: u32) -> Self {
        Self {
            tile_width: tile_width.max(1),
            tile_height: tile_height.max(1),
            clip_limit,
        }
    }

    pub fn from_grid(
        frame_width: u32,
        frame_height: u32,
        grid_width: u32,
        grid_height: u32,
        clip_limit: u32,
    ) -> Self {
        let grid_width = grid_width.max(1);
        let grid_height = grid_height.max(1);
        Self {
            tile_width: frame_width.max(1).div_ceil(grid_width),
            tile_height: frame_height.max(1).div_ceil(grid_height),
            clip_limit,
        }
    }

    pub fn derived_grid(self, frame_width: u32, frame_height: u32) -> (u32, u32) {
        (
            frame_width.max(1).div_ceil(self.tile_width.max(1)),
            frame_height.max(1).div_ceil(self.tile_height.max(1)),
        )
    }
}

pub struct FrameToFrameArgs<'a> {
    pub src: FrameRef<'a>,
    pub dst: &'a mut LumaFrame,
}

/// A packed RGB, BGR, RGBA or BGRA frame filtered into a destination of the
/// same format and size.
pub struct ColorFrameArgs<'a> {
    pub src: FrameRef<'a>,
    pub dst: &'a mut FrameLease,
}

pub struct FrameToOwnedPyramidArgs<'a> {
    pub src: FrameRef<'a>,
}

pub struct EdgeArgs<'a> {
    pub src: FrameRef<'a>,
    pub dst: &'a mut EdgeFrame,
}

pub struct GradientOutputArgs<'a> {
    pub src: FrameRef<'a>,
    pub magnitude: &'a mut EdgeFrame,
    pub orientation: Option<&'a mut LumaFrame>,
}

pub struct LumaInPlaceArgs<'a> {
    pub frame: &'a mut LumaFrame,
}

pub struct LutArgs<'a> {
    pub frame: &'a mut LumaFrame,
}

pub struct EdgeToEdgeArgs<'a> {
    pub magnitude: &'a EdgeFrame,
    pub orientation: &'a LumaFrame,
    pub dst: &'a mut EdgeFrame,
}

#[derive(Clone, Debug, PartialEq)]
pub struct F32KernelConfig {
    pub kernel: Vec<f32>,
    pub width: usize,
    pub height: usize,
    pub anchor_x: usize,
    pub anchor_y: usize,
    pub scale: f32,
    pub offset: f32,
    pub border: BorderMode,
}

#[derive(Clone, Debug, PartialEq)]
pub struct F32KernelPlan {
    pub(crate) config: F32KernelConfig,
}

pub struct ConvolveLumaF32 {
    pub(crate) plan: F32KernelPlan,
    pub(crate) luma_ring: Vec<u8>,
    pub(crate) luma_tags: Vec<usize>,
    pub(crate) derived_luma: eidos_frame::derived_luma::DerivedLumaPlane,
    pub(crate) rings: eidos_frame::worker_scratch::WorkerScratchPool<crate::lanes::LumaRing<3>>,
    pub(crate) metrics: CvMetricsState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct ContrastStretchConfig {
    /// Luma mapped to 0; below `high`.
    #[param(default = 16)]
    pub low: u8,
    /// Luma mapped to 255.
    #[param(default = 235)]
    pub high: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ExactU8StretchAffine {
    pub(crate) multiplier: u16,
    pub(crate) bias: u16,
}

/// `(delta * 255 + range / 2) / range` for every `delta` in `0..=range`
/// as `((delta * 255 + range / 2) * multiplier >> 16) >> shift`, `shift`
/// in `1..=8`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ExactU8StretchReciprocal {
    pub(crate) multiplier: u16,
    pub(crate) shift: u8,
}

pub struct ContrastStretch {
    pub(crate) config: ContrastStretchConfig,
    pub(crate) table: [u8; 256],
    pub(crate) exact_affine: Option<ExactU8StretchAffine>,
    pub(crate) metrics: CvMetricsState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct TilePercentileContrastConfig {
    /// Tile width in pixels.
    #[param(default = 64, range(1, 4096), unit = "px")]
    pub tile_width: u32,
    /// Tile height in pixels.
    #[param(default = 64, range(1, 4096), unit = "px")]
    pub tile_height: u32,
    /// Percentile mapped to 0, in thousandths.
    #[param(default = 10, range(0, 1000), unit = "‰")]
    pub low_percentile_milli: u16,
    /// Percentile mapped to 255, in thousandths.
    #[param(default = 990, range(0, 1000), unit = "‰")]
    pub high_percentile_milli: u16,
}

pub struct TilePercentileContrastStretch {
    pub(crate) config: TilePercentileContrastConfig,
    pub(crate) histogram: [u32; 256],
    pub(crate) bands: crate::adjustments::TileBands<
        crate::adjustments::Histogram,
        crate::adjustments::StretchRange,
    >,
    pub(crate) metrics: CvMetricsState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct TileMeanStddevNormalizeConfig {
    /// Tile width in pixels.
    #[param(default = 64, range(1, 4096), unit = "px")]
    pub tile_width: u32,
    /// Tile height in pixels.
    #[param(default = 64, range(1, 4096), unit = "px")]
    pub tile_height: u32,
    /// Mean each tile is mapped to.
    #[param(default = 128)]
    pub target_mean: u8,
    /// Standard deviation each tile is mapped to.
    #[param(default = 48)]
    pub target_stddev: u8,
    /// Smallest tile standard deviation that is stretched.
    #[param(default = 4)]
    pub min_stddev: u8,
}

pub struct TileMeanStddevNormalize {
    pub(crate) config: TileMeanStddevNormalizeConfig,
    pub(crate) bands: crate::adjustments::TileBands<
        crate::adjustments::SumSquares,
        crate::adjustments::AffineF32,
    >,
    pub(crate) metrics: CvMetricsState,
}

pub struct TileMeanStddevFixedPointNormalize {
    pub(crate) config: TileMeanStddevNormalizeConfig,
    pub(crate) bands: crate::adjustments::TileBands<
        crate::adjustments::SumSquares,
        crate::adjustments::AffineQ16,
    >,
    pub(crate) metrics: CvMetricsState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct IntegralMeanStddevNormalizeConfig {
    /// Window radius in pixels.
    #[param(default = 15, range(1, 255), unit = "px")]
    pub radius: usize,
    /// Mean each window is mapped to.
    #[param(default = 128)]
    pub target_mean: u8,
    /// Standard deviation each window is mapped to.
    #[param(default = 48)]
    pub target_stddev: u8,
    /// Smallest window standard deviation that is stretched.
    #[param(default = 4)]
    pub min_stddev: u8,
}

pub struct IntegralMeanStddevNormalize {
    pub(crate) config: IntegralMeanStddevNormalizeConfig,
    pub(crate) integral: Vec<u32>,
    /// The integral when a window can sum past `u32`.
    pub(crate) wide_integral: Vec<u64>,
    pub(crate) squared_integral: Vec<u64>,
    pub(crate) window: eidos_frame::window_stats::WindowStatsBuffers,
    pub(crate) parallel: eidos_frame::window_stats::ParallelWindowStats,
    pub(crate) metrics: CvMetricsState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct RowRingMeanStddevNormalizeConfig {
    /// Window radius in pixels.
    #[param(default = 15, range(1, 255), unit = "px")]
    pub radius: usize,
    /// Mean each window is mapped to.
    #[param(default = 128)]
    pub target_mean: u8,
    /// Standard deviation each window is mapped to.
    #[param(default = 48)]
    pub target_stddev: u8,
    /// Smallest window standard deviation that is stretched.
    #[param(default = 4)]
    pub min_stddev: u8,
}

pub struct RowRingMeanStddevNormalize {
    pub(crate) config: RowRingMeanStddevNormalizeConfig,
    pub(crate) column_sums: Vec<u32>,
    pub(crate) column_squared_sums: Vec<u64>,
    pub(crate) window: eidos_frame::window_stats::WindowStatsBuffers,
    pub(crate) parallel: eidos_frame::window_stats::ParallelWindowStats,
    pub(crate) metrics: CvMetricsState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct TileMeanGainMapConfig {
    /// Tile width in pixels.
    #[param(default = 64, range(1, 4096), unit = "px")]
    pub tile_width: u32,
    /// Tile height in pixels.
    #[param(default = 64, range(1, 4096), unit = "px")]
    pub tile_height: u32,
    /// Mean each tile is brought to.
    #[param(default = 128)]
    pub target_mean: u8,
    /// Darkest tile mean a gain is computed from, which bounds the gain.
    #[param(default = 8, range(1, 255))]
    pub min_mean: u8,
    /// Largest gain, in thousandths.
    #[param(default = 4000, range(1, 65535))]
    pub max_gain_milli: u16,
}

pub struct TileMeanGainMapCorrection {
    pub(crate) config: TileMeanGainMapConfig,
    pub(crate) gains_milli: Vec<u16>,
    pub(crate) bands:
        crate::adjustments::TileBands<crate::adjustments::Sum, crate::adjustments::GainMilli>,
    pub(crate) metrics: CvMetricsState,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MinMaxNormalize {
    pub(crate) metrics: CvMetricsState,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApplyLut {
    pub(crate) table: [u8; 256],
    pub(crate) metrics: CvMetricsState,
}

#[derive(Clone, Copy, Debug, PartialEq, eidos_core::OpParams)]
pub struct BilateralConfig {
    /// Window radius in pixels.
    #[param(default = 2, range(1, 15), unit = "px")]
    pub radius: u32,
    /// Spatial Gaussian sigma, in pixels.
    #[param(default = 3.0, range(0.01, 100.0), unit = "px")]
    pub spatial_sigma: f32,
    /// Range (luma difference) Gaussian sigma.
    #[param(default = 25.0, range(0.01, 255.0))]
    pub range_sigma: f32,
    /// Pixels outside the frame.
    #[param(default = BorderMode::Reflect101)]
    pub border: BorderMode,
    /// Window shape.
    #[param(default = BilateralSpatialSupport::Disc)]
    pub spatial_support: BilateralSpatialSupport,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::ParamEnum)]
pub enum BilateralSpatialSupport {
    /// Square support samples every pixel in the `(2r + 1) x (2r + 1)` window.
    Square,
    /// Disc support samples offsets whose Euclidean distance is within `radius`.
    /// This matches OpenCV's `bilateralFilter` spatial support for explicit `d`.
    Disc,
}

pub struct BilateralFilter {
    pub(crate) config: BilateralConfig,
    pub(crate) spatial_weights: Vec<f32>,
    pub(crate) range_weights: Vec<f32>,
    pub(crate) fixed_weights: Vec<u32>,
    pub(crate) luma_ring: Vec<u8>,
    pub(crate) luma_tags: Vec<usize>,
    pub(crate) derived_pool: eidos_frame::worker_scratch::WorkerScratchPool<
        crate::blur::baseline::BilateralDerived3x3Scratch,
    >,
    pub(crate) color_taps: Vec<crate::blur::BilateralColorTap>,
    pub(crate) color_range_weights: Vec<f32>,
    pub(crate) metrics: CvMetricsState,
}

#[derive(Clone, Copy, Debug, PartialEq, eidos_core::OpParams)]
pub struct FastGuidedFilterConfig {
    /// Window radius in pixels, at full resolution.
    #[param(default = 4, range(1, 63), unit = "px")]
    pub radius: u32,
    /// Regularization: larger smooths more across edges.
    #[param(default = 100.0, range(0.0, 65025.0))]
    pub epsilon: f32,
    /// Downscale factor of the coefficient pass.
    #[param(default = 2, range(1, 16))]
    pub subsampling: u32,
    /// Pixels outside the frame; the filter supports `Clamp` only.
    #[param(skip = BorderMode::Clamp)]
    pub border: BorderMode,
}

pub struct FastGuidedFilter {
    pub(crate) config: FastGuidedFilterConfig,
    pub(crate) low_luma: Vec<u8>,
    pub(crate) integral: Vec<u32>,
    pub(crate) squared_integral: Vec<u64>,
    pub(crate) coeff_a: Vec<f32>,
    pub(crate) coeff_b: Vec<f32>,
    pub(crate) f32_integral: Vec<f32>,
    /// Full-width coefficient rows of the subsampled output pass, one pair
    /// per row task.
    pub(crate) expanded_rows: eidos_frame::worker_scratch::WorkerScratchPool<(Vec<f32>, Vec<f32>)>,
    pub(crate) metrics: CvMetricsState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LocalFilterMode {
    Min,
    Max,
    Median,
    Mean,
    Range,
    /// The window's value at percentile `rank`, 0 the smallest and
    /// [`LOCAL_FILTER_MAX_RANK`] the largest; a larger rank is an error.
    Rank {
        rank: u8,
    },
}

/// The largest [`LocalFilterMode::Rank`]: the percentile of the window's
/// largest value.
pub const LOCAL_FILTER_MAX_RANK: u8 = 100;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocalFilterConfig {
    pub radius: u32,
    pub mode: LocalFilterMode,
    pub border: BorderMode,
}

pub struct LocalFilter {
    pub(crate) config: LocalFilterConfig,
    pub(crate) window: Vec<u8>,
    pub(crate) row_tags: Vec<usize>,
    pub(crate) derived_luma: eidos_frame::derived_luma::DerivedLumaPlane,
    pub(crate) local_pool:
        eidos_frame::worker_scratch::WorkerScratchPool<crate::blur::baseline::Local5x5RowScratch>,
    pub(crate) derived_pool: eidos_frame::worker_scratch::WorkerScratchPool<
        crate::blur::baseline::DerivedLuma3x3Scratch,
    >,
    pub(crate) metrics: CvMetricsState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct SpeckleDenoiseConfig {
    /// Window radius in pixels.
    #[param(default = 1, range(1, 7), unit = "px")]
    pub radius: u32,
    /// Smallest difference from the local median that counts as speckle.
    #[param(default = 24)]
    pub threshold: u8,
    /// Pixels outside the frame.
    #[param(default = BorderMode::Reflect101)]
    pub border: BorderMode,
}

pub struct SpeckleDenoise {
    pub(crate) config: SpeckleDenoiseConfig,
    pub(crate) window: Vec<u8>,
    pub(crate) pair_pool: eidos_frame::worker_scratch::WorkerScratchPool<
        crate::blur::baseline::Speckle3x3PairScratch,
    >,
    pub(crate) metrics: CvMetricsState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct DifferenceOfGaussiansConfig {
    /// Radius of the narrow Gaussian; at most `large_radius`.
    #[param(default = 1, range(1, 31))]
    pub small_radius: u32,
    /// Radius of the wide Gaussian.
    #[param(default = 3, range(1, 31))]
    pub large_radius: u32,
    /// Pixels outside the frame.
    #[param(default = BorderMode::Reflect101)]
    pub border: BorderMode,
}

pub struct DifferenceOfGaussians {
    pub(crate) config: DifferenceOfGaussiansConfig,
    pub(crate) luma: Vec<u8>,
    pub(crate) small: Vec<u8>,
    pub(crate) large: Vec<u8>,
    pub(crate) gaussian_sums: Vec<u32>,
    pub(crate) gaussian_vertical_sums: Vec<u32>,
    pub(crate) small_horizontal_ring: Vec<crate::edges::DogSum>,
    pub(crate) large_horizontal_ring: Vec<crate::edges::DogSum>,
    pub(crate) small_ring_tags: Vec<usize>,
    pub(crate) large_ring_tags: Vec<usize>,
    pub(crate) packed_luma_ring: Vec<u8>,
    pub(crate) packed_luma_tags: Vec<usize>,
    /// Gaussian weights, rebuilt in place per blur.
    pub(crate) kernel: Vec<u32>,
    /// The exact Gaussian's scratch for each radius past 6.
    pub(crate) small_exact: crate::blur::baseline::GaussianExactScratch,
    pub(crate) large_exact: crate::blur::baseline::GaussianExactScratch,
    pub(crate) metrics: CvMetricsState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct LaplacianOfGaussianConfig {
    /// Gaussian radius in pixels.
    #[param(default = 2, range(1, 31), unit = "px")]
    pub radius: u32,
    /// Pixels outside the frame.
    #[param(default = BorderMode::Reflect101)]
    pub border: BorderMode,
}

pub struct LaplacianOfGaussian {
    pub(crate) config: LaplacianOfGaussianConfig,
    pub(crate) blurred: Vec<u8>,
    pub(crate) gaussian_sums: Vec<u32>,
    pub(crate) gaussian_vertical_sums: Vec<u32>,
    pub(crate) radius1: crate::edges::LogRadius1Scratch,
    pub(crate) bands: eidos_frame::worker_scratch::WorkerScratchPool<crate::edges::LogBand>,
    pub(crate) derived_luma: eidos_frame::derived_luma::DerivedLumaPlane,
    /// Gaussian weights, rebuilt in place per blur.
    pub(crate) kernel: Vec<u32>,
    /// The exact Gaussian's scratch, for radii past 6.
    pub(crate) exact: crate::blur::baseline::GaussianExactScratch,
    pub(crate) metrics: CvMetricsState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct NonMaxSuppressionConfig {
    /// Weakest magnitude kept.
    #[param(default = 32)]
    pub threshold: u8,
}

pub struct NonMaxSuppression {
    pub(crate) config: NonMaxSuppressionConfig,
    pub(crate) metrics: CvMetricsState,
}

/// Gradient operator of [`Canny`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::ParamEnum)]
pub enum CannyAperture {
    /// 3x3 Sobel derivatives, OpenCV's `apertureSize = 3`.
    Sobel,
    /// 3x3 Scharr derivatives, as OpenCV's `Canny` over `Scharr` `dx`/`dy`.
    Scharr,
}

#[derive(Clone, Copy, Debug, PartialEq, eidos_core::OpParams)]
pub struct CannyConfig {
    /// Magnitude a pixel connected to a strong one must exceed.
    #[param(default = 50.0, range(0.0, 100000.0))]
    pub low_threshold: f32,
    /// Magnitude a pixel must exceed to start an edge.
    #[param(default = 150.0, range(0.0, 100000.0))]
    pub high_threshold: f32,
    /// Derivative operator.
    #[param(default = CannyAperture::Sobel)]
    pub aperture: CannyAperture,
    /// `sqrt(dx^2 + dy^2)` rather than `|dx| + |dy|`.
    #[param(default = false)]
    pub l2_gradient: bool,
}

impl CannyConfig {
    /// OpenCV's `Canny(image, low, high)`: Sobel, L1 magnitude.
    pub fn new(low_threshold: f32, high_threshold: f32) -> Self {
        Self {
            low_threshold,
            high_threshold,
            aperture: CannyAperture::Sobel,
            l2_gradient: false,
        }
    }
}

/// Canny edge detector writing a binary [`EdgeFrame`] (255 on edges).
/// Smoothing ahead of it, as in OpenCV, is the caller's: run a
/// [`GaussianBlur`] first when the input is noisy.
pub struct Canny {
    pub(crate) config: CannyConfig,
    pub(crate) scratch: crate::edges::CannyScratch,
    pub(crate) metrics: CvMetricsState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilterMethod {
    Blur,
    Convolution,
    Edge,
    Adjustment,
    Pyramid,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilterFormatSupport {
    NativeLuma8,
    DerivedLuma8,
    UnsupportedHighBitDepth,
    UnsupportedBayer,
    UnsupportedCompressed,
    UnsupportedFormat,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FilterFormatPolicy {
    pub method: FilterMethod,
    pub fourcc: FourCc,
    pub support: FilterFormatSupport,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuidedFilterDecision {
    BelongsInFilter,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NonLocalMeansBoundary {
    DenoisePrimitiveBelongsInFilter,
    PatchSearchAccelerationDeferred,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GaborFrequencyBoundary {
    SpatialGaborBelongsInFilter,
    FrequencyDomainTransformsBelongOutsideFilter,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HistogramEqualizationHandoff {
    UnmaskedLumaEqualizationInFilter,
    MaskedHistogramAndColorStatsInColor,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct ImagePyramidConfig {
    /// Levels, including the full-size one.
    #[param(default = 3, range(1, 16))]
    pub levels: usize,
    /// Pixels outside the frame.
    #[param(default = BorderMode::Reflect101)]
    pub border: BorderMode,
}

pub struct ImagePyramid {
    pub(crate) config: ImagePyramidConfig,
    pub(crate) metrics: CvMetricsState,
}

#[derive(Default)]
pub struct ImagePyramidOutput {
    pub levels: Vec<LumaFrame>,
}

/// Reusable image-pyramid workspace and output storage.
///
/// The output object owns retained pyramid levels so callers can rebuild a
/// pyramid across frames without reallocating level buffers.
pub type PyramidWorkspace = ImagePyramidOutput;

#[derive(Clone, Copy, Debug, PartialEq, eidos_core::OpParams)]
/// Unsharp-mask parameters.
///
/// Weighted output values are rounded to nearest with ties to even, then
/// saturated to the accepted luma range.
pub struct UnsharpMaskConfig {
    /// Blur radius in pixels.
    #[param(default = 2, range(1, 31), unit = "px")]
    pub radius: u32,
    /// Strength: output is `input + amount * (input - blurred)`.
    #[param(default = 1.0, range(0.0, 10.0))]
    pub amount: f32,
    /// Pixels outside the frame.
    #[param(default = BorderMode::Reflect101)]
    pub border: BorderMode,
}

#[derive(Clone, Copy, Debug, PartialEq, eidos_core::OpParams)]
/// High-boost sharpening parameters.
///
/// Weighted output values are rounded to nearest with ties to even, then
/// saturated to the accepted luma range.
pub struct HighBoostConfig {
    /// Blur radius in pixels.
    #[param(default = 2, range(1, 31), unit = "px")]
    pub radius: u32,
    /// Boost factor, at least 1: output is `boost * input - blurred`.
    #[param(default = 1.5, range(1.0, 10.0))]
    pub boost: f32,
    /// Pixels outside the frame.
    #[param(default = BorderMode::Reflect101)]
    pub border: BorderMode,
}

pub struct BoxBlur {
    pub(crate) config: BlurConfig,
    pub(crate) vertical_sums: Vec<u32>,
    pub(crate) horizontal_sums: Vec<u32>,
    pub(crate) horizontal_sums_u16: Vec<u16>,
    pub(crate) horizontal_sums_i16: Vec<i16>,
    pub(crate) horizontal_tags: Vec<usize>,
    pub(crate) luma_ring: Vec<u8>,
    pub(crate) luma_tags: Vec<usize>,
    pub(crate) derived_luma: eidos_frame::derived_luma::DerivedLumaPlane,
    pub(crate) band_pool:
        eidos_frame::worker_scratch::WorkerScratchPool<crate::blur::baseline::Box3x3BandState>,
    pub(crate) ring_pools: crate::blur::baseline::RingPools,
    pub(crate) luma_rings:
        eidos_frame::worker_scratch::WorkerScratchPool<crate::blur::baseline::BoxLumaRing>,
    pub(crate) color_planes: crate::blur::ColorChannelPlanes,
    pub(crate) metrics: CvMetricsState,
}

pub struct GaussianBlur {
    pub(crate) config: BlurConfig,
    pub(crate) vertical_sums: Vec<u32>,
    pub(crate) horizontal_sums: Vec<u32>,
    pub(crate) horizontal_sums_u16: Vec<u16>,
    pub(crate) horizontal_sums_i16: Vec<i16>,
    pub(crate) horizontal_tags: Vec<usize>,
    pub(crate) luma_ring: Vec<u8>,
    pub(crate) luma_tags: Vec<usize>,
    pub(crate) kernel: Vec<u32>,
    pub(crate) exact: crate::blur::baseline::GaussianExactScratch,
    pub(crate) derived_luma: eidos_frame::derived_luma::DerivedLumaPlane,
    pub(crate) band_pool:
        eidos_frame::worker_scratch::WorkerScratchPool<crate::blur::baseline::Gaussian3x3BandState>,
    pub(crate) ring_pools: crate::blur::baseline::RingPools,
    pub(crate) color_planes: crate::blur::ColorChannelPlanes,
    pub(crate) metrics: CvMetricsState,
}

#[derive(Clone, Copy, Debug, PartialEq, eidos_core::OpParams)]
pub struct RecursiveGaussianConfig {
    /// Gaussian sigma in pixels.
    #[param(default = 2.0, range(0.1, 200.0), unit = "px")]
    pub sigma: f32,
    /// Pixels outside the frame.
    #[param(default = BorderMode::Clamp)]
    pub border: BorderMode,
}

pub struct RecursiveGaussianBlur {
    pub(crate) config: RecursiveGaussianConfig,
    pub(crate) temp: Vec<f32>,
    pub(crate) row_f32: Vec<f32>,
    pub(crate) luma_row: Vec<u8>,
}

pub struct MedianBlur {
    pub(crate) config: BlurConfig,
    pub(crate) window: Vec<u8>,
    pub(crate) luma_ring: Vec<u8>,
    pub(crate) luma_tags: Vec<usize>,
    pub(crate) derived_luma: eidos_frame::derived_luma::DerivedLumaPlane,
    #[cfg(any(feature = "rayon", feature = "simd", feature = "x86", feature = "neon"))]
    pub(crate) pair_pool:
        eidos_frame::worker_scratch::WorkerScratchPool<crate::blur::baseline::Median5x5PairScratch>,
    pub(crate) derived_pool: eidos_frame::worker_scratch::WorkerScratchPool<
        crate::blur::baseline::DerivedLuma3x3Scratch,
    >,
    pub(crate) color_planes: crate::blur::ColorChannelPlanes,
    pub(crate) metrics: CvMetricsState,
}

pub struct ConvolveLuma {
    pub(crate) config: ConvolutionConfig,
    pub(crate) luma_ring: Vec<u8>,
    pub(crate) luma_tags: Vec<usize>,
    pub(crate) derived_luma: eidos_frame::derived_luma::DerivedLumaPlane,
    pub(crate) metrics: CvMetricsState,
}

pub struct EdgeLuma {
    pub(crate) config: EdgeConfig,
    pub(crate) luma_scratch: Vec<u8>,
    pub(crate) derived_luma: eidos_frame::derived_luma::DerivedLumaPlane,
    pub(crate) rings: eidos_frame::worker_scratch::WorkerScratchPool<crate::lanes::LumaRing<3>>,
    pub(crate) metrics: CvMetricsState,
}

pub struct GradientOutput {
    pub(crate) config: EdgeConfig,
    pub(crate) orientation_values: Vec<u8>,
    pub(crate) luma_scratch: Vec<u8>,
    pub(crate) derived_luma: eidos_frame::derived_luma::DerivedLumaPlane,
    pub(crate) metrics: CvMetricsState,
}

pub struct SobelEdges {
    pub(crate) edge: EdgeLuma,
}

#[derive(Clone, Copy, Debug, PartialEq, eidos_core::OpParams)]
pub struct GammaConfig {
    /// Output is `255 * (input / 255) ^ gamma`.
    #[param(default = 1.0, range(0.01, 10.0))]
    pub gamma: f32,
}

pub struct GammaCorrection {
    pub(crate) config: GammaConfig,
    pub(crate) table: [u8; 256],
    pub(crate) metrics: CvMetricsState,
}

#[derive(Clone, Copy, Debug, PartialEq, eidos_core::OpParams)]
pub struct LogIntensityConfig {
    /// Output is `255 * ln(1 + gain * input / 255) / ln(1 + gain)`.
    #[param(default = 1.0, range(0.001, 1000.0))]
    pub gain: f32,
}

pub struct LogIntensityCorrection {
    pub(crate) config: LogIntensityConfig,
    pub(crate) table: [u8; 256],
    pub(crate) metrics: CvMetricsState,
}

pub struct EqualizeHistogram {
    pub(crate) histogram: [u32; 256],
    pub(crate) table: [u8; 256],
    pub(crate) metrics: CvMetricsState,
}

pub struct UnsharpMask {
    pub(crate) config: UnsharpMaskConfig,
    pub(crate) blurred: Vec<u8>,
    pub(crate) kernel: Vec<u32>,
    /// The exact Gaussian's scratch, for radii past 6.
    pub(crate) exact: crate::blur::baseline::GaussianExactScratch,
    pub(crate) horizontal_sums: Vec<u16>,
    /// Source rows the vector blend reads while it overwrites them.
    pub(crate) source_rows: Vec<u8>,
    pub(crate) blend_table: Vec<u8>,
    pub(crate) blend_table_amount: Option<f32>,
    pub(crate) metrics: CvMetricsState,
}

pub struct HighBoostSharpen {
    pub(crate) config: HighBoostConfig,
    pub(crate) blurred: Vec<u8>,
    pub(crate) kernel: Vec<u32>,
    /// The exact Gaussian's scratch, for radii past 6.
    pub(crate) exact: crate::blur::baseline::GaussianExactScratch,
    pub(crate) horizontal_sums: Vec<u16>,
    /// Source rows the vector blend reads while it overwrites them.
    pub(crate) source_rows: Vec<u8>,
    pub(crate) blend_table: Vec<u8>,
    pub(crate) blend_table_boost: Option<f32>,
    pub(crate) metrics: CvMetricsState,
}

pub struct Clahe {
    pub(crate) config: ClaheConfig,
    pub(crate) histogram: [u32; 256],
    pub(crate) table: [u8; 256],
    pub(crate) touched_bins: Vec<u8>,
    pub(crate) parallel: eidos_frame::worker_scratch::WorkerScratchPool<crate::clahe::ClaheScratch>,
    pub(crate) metrics: CvMetricsState,
}

pub struct Clahe64 {
    pub(crate) config: ClaheConfig,
    pub(crate) histogram: [u32; 64],
    pub(crate) table: [u8; 64],
    pub(crate) touched_bins: Vec<u8>,
    pub(crate) parallel:
        eidos_frame::worker_scratch::WorkerScratchPool<crate::clahe::Clahe64Scratch>,
    pub(crate) metrics: CvMetricsState,
}
