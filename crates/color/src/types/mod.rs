use crate::EidosResult;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{CvMetricsState, FourCc, FrameLease, FrameRef, LumaFrame, MaskFrame, Rgb8};
use eidos_frame::{FrameFormatClass, FrameRoi, PackedChannels};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HsvRange {
    pub min_h: f32,
    pub max_h: f32,
    pub min_s: f32,
    pub max_s: f32,
    pub min_v: f32,
    pub max_v: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HslRange {
    pub min_h: f32,
    pub max_h: f32,
    pub min_s: f32,
    pub max_s: f32,
    pub min_l: f32,
    pub max_l: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ColorMaskConfig {
    RgbRange { min: Rgb8, max: Rgb8 },
    RgbRanges(Vec<(Rgb8, Rgb8)>),
    HsvRange(HsvRange),
    HsvRanges(Vec<HsvRange>),
    HslRange(HslRange),
    LumaRange { min: u8, max: u8 },
    AlphaRange { min: u8, max: u8 },
}

pub struct ColorMaskArgs<'a> {
    pub src: FrameRef<'a>,
    pub dst: &'a mut MaskFrame,
}

pub struct ColorMaskRoiArgs<'a> {
    pub src: FrameRef<'a>,
    pub dst: &'a mut MaskFrame,
    pub roi: FrameRoi,
}

pub struct ColorMaskMaskedArgs<'a> {
    pub src: FrameRef<'a>,
    pub gate: &'a MaskFrame,
    pub dst: &'a mut MaskFrame,
}

pub struct ColorMask {
    pub(crate) config: ColorMaskConfig,
    pub(crate) metrics: CvMetricsState,
}

pub struct ColorAdjustArgs<'a> {
    pub frame: &'a mut FrameLease,
}

#[derive(Clone, Copy, Debug, PartialEq, eidos_core::OpParams)]
pub struct ColorAdjustConfig {
    /// Added to every channel after the contrast, in luma steps.
    #[param(default = 0.0, range(-255.0, 255.0))]
    pub brightness: f32,
    /// Gain around mid-grey (128).
    #[param(default = 1.0, range(0.0, 10.0))]
    pub contrast: f32,
    /// Saturation gain.
    #[param(default = 1.0, range(0.0, 10.0))]
    pub saturation: f32,
    /// Hue rotation in degrees.
    #[param(default = 0.0, range(-360.0, 360.0), unit = "deg")]
    pub hue_degrees: f32,
}

impl Default for ColorAdjustConfig {
    fn default() -> Self {
        Self {
            brightness: 0.0,
            contrast: 1.0,
            saturation: 1.0,
            hue_degrees: 0.0,
        }
    }
}

pub struct ColorAdjust {
    pub(crate) config: ColorAdjustConfig,
    pub(crate) metrics: CvMetricsState,
}

pub struct ColorToLumaArgs<'a> {
    pub src: FrameRef<'a>,
    pub dst: &'a mut LumaFrame,
}

pub struct ColorToLumaRoiArgs<'a> {
    pub src: FrameRef<'a>,
    pub dst: &'a mut LumaFrame,
    pub roi: FrameRoi,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::ParamEnum)]
pub enum LumaCoefficients {
    /// BT.601 weights.
    Rec601,
    /// BT.709 weights.
    Rec709,
    /// The mean of the channels.
    Average,
}

pub struct ColorToLuma {
    pub(crate) metrics: CvMetricsState,
}

pub struct ColorConvertArgs<'a> {
    pub src: FrameRef<'a>,
    pub dst: &'a mut FrameLease,
}

pub struct ColorConvertRoiArgs<'a> {
    pub src: FrameRef<'a>,
    pub dst: &'a mut FrameLease,
    pub roi: FrameRoi,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, eidos_core::ParamEnum)]
pub enum ColorConversionAlgorithm {
    RgbToHsv,
    HsvToRgb,
    RgbToYcbcr,
    YcbcrToRgb,
    RgbToLab,
    LabToRgb,
    RgbToHls,
    HlsToRgb,
    RgbToXyz,
    XyzToRgb,
    RgbToLuv,
    LuvToRgb,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PreparedColorConvertPlan {
    pub algorithm: ColorConversionAlgorithm,
    pub src_format: FourCc,
    pub dst_format: FourCc,
    pub src_channels: PackedChannels,
    pub dst_channels: PackedChannels,
    pub width: u32,
    pub height: u32,
}

impl PreparedColorConvertPlan {
    pub fn new(
        algorithm: ColorConversionAlgorithm,
        src: &FrameLease,
        dst: &FrameLease,
    ) -> EidosResult<Self> {
        let src_descriptor = src.descriptor();
        let dst_descriptor = dst.descriptor();
        if src_descriptor.width != dst_descriptor.width
            || src_descriptor.height != dst_descriptor.height
        {
            return Err(eidos_core::EidosError::IncompatibleFrames {
                reason: "source and destination dimensions differ",
            });
        }
        let src_channels = match FrameFormatClass::from_fourcc(src_descriptor.fourcc) {
            FrameFormatClass::PackedColor(channels) => channels,
            _ => {
                return Err(eidos_core::EidosError::UnsupportedFormat {
                    fourcc: src_descriptor.fourcc,
                });
            }
        };
        let dst_channels = match FrameFormatClass::from_fourcc(dst_descriptor.fourcc) {
            FrameFormatClass::PackedColor(channels) => channels,
            _ => {
                return Err(eidos_core::EidosError::UnsupportedFormat {
                    fourcc: dst_descriptor.fourcc,
                });
            }
        };
        Ok(Self {
            algorithm,
            src_format: src_descriptor.fourcc,
            dst_format: dst_descriptor.fourcc,
            src_channels,
            dst_channels,
            width: src_descriptor.width,
            height: src_descriptor.height,
        })
    }

    pub fn validate_frames<'s>(
        &self,
        src: impl Into<FrameRef<'s>>,
        dst: &FrameLease,
    ) -> EidosResult<()> {
        let src_descriptor = src.into().descriptor();
        let dst_descriptor = dst.descriptor();
        if src_descriptor.fourcc != self.src_format {
            return Err(eidos_core::EidosError::UnsupportedFormat {
                fourcc: src_descriptor.fourcc,
            });
        }
        if dst_descriptor.fourcc != self.dst_format {
            return Err(eidos_core::EidosError::UnsupportedFormat {
                fourcc: dst_descriptor.fourcc,
            });
        }
        if src_descriptor.width != self.width || src_descriptor.height != self.height {
            return Err(eidos_core::EidosError::IncompatibleFrames {
                reason: "source frame does not match prepared color conversion plan dimensions",
            });
        }
        if dst_descriptor.width != self.width || dst_descriptor.height != self.height {
            return Err(eidos_core::EidosError::IncompatibleFrames {
                reason: "destination frame does not match prepared color conversion plan dimensions",
            });
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LabF32 {
    pub l: f32,
    pub a: f32,
    pub b: f32,
}

pub struct BayerToLuma {
    pub(crate) metrics: CvMetricsState,
}

pub struct BayerDemosaicToRgb {
    pub(crate) algorithm: BayerDemosaicAlgorithm,
    pub(crate) metrics: CvMetricsState,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, eidos_core::ParamEnum)]
pub enum BayerDemosaicAlgorithm {
    /// Standard 3x3 bilinear Bayer demosaic: measured color is copied at each
    /// site and missing colors are interpolated from axial/diagonal neighbors.
    #[param(name = "bilinear")]
    Bilinear3x3,
    /// Compatibility mode used by the original implementation. Green samples
    /// at green sites are smoothed with diagonal green neighbors.
    #[param(name = "green_smoothed_bilinear")]
    GreenSmoothedBilinear3x3,
}

pub struct ChannelSwap {
    pub(crate) metrics: CvMetricsState,
}

pub struct InPlaceChannelSwap {
    pub(crate) metrics: CvMetricsState,
}

pub struct AlphaPremultiply {
    pub(crate) metrics: CvMetricsState,
}

pub struct AlphaUnpremultiply {
    pub(crate) metrics: CvMetricsState,
}

pub struct RgbToHsvFrame {
    pub(crate) metrics: CvMetricsState,
}

pub struct HsvToRgbFrame {
    pub(crate) metrics: CvMetricsState,
}

pub struct RgbToYcbcrFrame {
    pub(crate) metrics: CvMetricsState,
}

pub struct YcbcrToRgbFrame {
    pub(crate) metrics: CvMetricsState,
}

pub struct RgbToLabFrame {
    pub(crate) metrics: CvMetricsState,
}

pub struct LabToRgbFrame {
    pub(crate) metrics: CvMetricsState,
}

/// The YUV matrix of [`YuvToRgbFrame`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, eidos_core::ParamEnum)]
pub enum YuvMatrix {
    /// ITU-R BT.601 (Kr = 0.299, Kb = 0.114), OpenCV's matrix.
    #[default]
    Bt601,
    /// ITU-R BT.709 (Kr = 0.2126, Kb = 0.0722).
    Bt709,
}

/// The sample range of [`YuvToRgbFrame`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, eidos_core::ParamEnum)]
pub enum YuvRange {
    /// Y in 16..=235 and chroma in 16..=240 (studio swing), OpenCV's range.
    #[default]
    Limited,
    /// Y and chroma over 0..=255 (full swing, as JPEG).
    Full,
}

/// Matrix and range of a YUV to RGB conversion; the default is OpenCV's
/// BT.601 limited range.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct YuvToRgbConfig {
    pub matrix: YuvMatrix,
    pub range: YuvRange,
}

pub struct YuvToRgbArgs<'a> {
    /// `NV12`, `NV21`, `YUYV` or `UYVY`.
    pub src: FrameRef<'a>,
    /// A packed RGB/BGR frame (with or without alpha, which is set to 255)
    /// of the same size.
    pub dst: &'a mut FrameLease,
    pub config: YuvToRgbConfig,
}

/// NV12, NV21, YUYV or UYVY to packed RGB/BGR (OpenCV's
/// `COLOR_YUV2RGB_NV12`, `_NV21`, `_YUYV` and `_UYVY` and their BGR and
/// alpha forms), for BT.601 or BT.709 in limited or full range.
pub struct YuvToRgbFrame {
    pub(crate) metrics: CvMetricsState,
}

/// Packed RGB to OpenCV's 8-bit HLS (`COLOR_RGB2HLS`): H = degrees / 2,
/// L and S scaled to 0..=255, in the same packed layout (H first).
pub struct RgbToHlsFrame {
    pub(crate) metrics: CvMetricsState,
}

/// OpenCV's 8-bit HLS back to packed RGB (`COLOR_HLS2RGB`).
pub struct HlsToRgbFrame {
    pub(crate) metrics: CvMetricsState,
}

/// Packed RGB to OpenCV's 8-bit CIE XYZ (`COLOR_RGB2XYZ`: linear D65, no
/// gamma; Z saturates at 255), X first.
pub struct RgbToXyzFrame {
    pub(crate) metrics: CvMetricsState,
}

/// OpenCV's 8-bit CIE XYZ back to packed RGB (`COLOR_XYZ2RGB`).
pub struct XyzToRgbFrame {
    pub(crate) metrics: CvMetricsState,
}

/// Packed sRGB to OpenCV's 8-bit CIE L*u*v* (`COLOR_RGB2Luv`), L first.
pub struct RgbToLuvFrame {
    pub(crate) metrics: CvMetricsState,
}

/// OpenCV's 8-bit CIE L*u*v* back to packed sRGB (`COLOR_Luv2RGB`).
pub struct LuvToRgbFrame {
    pub(crate) metrics: CvMetricsState,
}

pub struct ColorHistogramArgs<'a> {
    pub src: FrameRef<'a>,
}

pub struct ColorHistogramRoiArgs<'a> {
    pub src: FrameRef<'a>,
    pub roi: FrameRoi,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ColorHistogramResult {
    pub channel_count: usize,
    pub channels: [[u32; 256]; 4],
}

#[derive(Debug, PartialEq, Eq)]
pub struct ColorHistogramView<'a> {
    pub channel_count: usize,
    pub channels: &'a [[u32; 256]; 4],
}

pub struct ColorHistogram {
    pub(crate) channels: [[u32; 256]; 4],
    pub(crate) metrics: CvMetricsState,
}

pub struct JointHistogramArgs<'a> {
    pub src: FrameRef<'a>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JointHistogramResult {
    pub first_channel: usize,
    pub second_channel: usize,
    pub bins: Vec<u32>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct JointHistogramView<'a> {
    pub first_channel: usize,
    pub second_channel: usize,
    pub bins: &'a [u32],
}

pub struct JointHistogram {
    pub(crate) metrics: CvMetricsState,
    /// One bin array per worker for parallel counts, kept across calls.
    pub(crate) partials: Vec<u32>,
}

pub struct ColorStatsArgs<'a> {
    pub src: FrameRef<'a>,
}

pub struct ColorStatsRoiArgs<'a> {
    pub src: FrameRef<'a>,
    pub roi: FrameRoi,
}

pub struct ColorStatsMaskedArgs<'a> {
    pub src: FrameRef<'a>,
    pub mask: &'a MaskFrame,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WeightedColorSample {
    pub rgb: Rgb8,
    pub weight: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ColorStatsResult {
    pub channel_count: usize,
    pub count: u64,
    pub mean: [f64; 4],
    pub stddev: [f64; 4],
    pub min: [u8; 4],
    pub max: [u8; 4],
}

pub struct ColorStats {
    pub(crate) metrics: CvMetricsState,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ColorPercentiles {
    pub channel_count: usize,
    pub p50: [u8; 4],
    pub p90: [u8; 4],
}

pub struct ColorPercentileStats {
    pub(crate) histograms: [[u32; 256]; 4],
    pub(crate) metrics: CvMetricsState,
}

impl Default for ColorHistogram {
    fn default() -> Self {
        Self {
            channels: [[0; 256]; 4],
            metrics: CvMetricsState::new(eidos_core::CvOperationId::ColorHistogram),
        }
    }
}

impl Default for JointHistogram {
    fn default() -> Self {
        Self {
            metrics: CvMetricsState::new(eidos_core::CvOperationId::ColorJointHistogram),
            partials: Vec::new(),
        }
    }
}

impl Default for ColorPercentileStats {
    fn default() -> Self {
        Self {
            histograms: [[0; 256]; 4],
            metrics: CvMetricsState::new(eidos_core::CvOperationId::ColorPercentileStats),
        }
    }
}

impl Default for ColorStats {
    fn default() -> Self {
        Self {
            metrics: CvMetricsState::new(eidos_core::CvOperationId::ColorStats),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BayerColorPolicy {
    DemosaicBelongsInColor,
    BayerToLumaBelongsInColor,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HighBitDepthColorPolicy {
    PreservePrecisionAtBoundaries,
    ExplicitDownconvertRequired,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LabConversionPolicy {
    AcceptedInColor,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LumaCoefficientPolicy {
    Rec601Integer,
    Rec709Float,
    Average,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColorAdjustmentBoundaries {
    pub white_balance_in_color: bool,
    pub gain_offset_in_color: bool,
    pub gamma_in_color: bool,
}

pub struct ApplyMaskArgs<'a> {
    pub frame: &'a mut FrameLease,
    pub mask: &'a MaskFrame,
}

pub struct MaskApplicator {
    pub(crate) metrics: CvMetricsState,
}

pub struct MergeMasksArgs<'a> {
    pub masks: &'a [&'a MaskFrame],
    pub dst: &'a mut MaskFrame,
}

pub struct MergeMasks {
    pub(crate) metrics: CvMetricsState,
}
