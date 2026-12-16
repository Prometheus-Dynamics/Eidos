//! The colour operations as catalog entries (`eidos_core::catalog`).
//!
//! Colour-space conversions keep the packed layout of their input (Y, H or L
//! in the first channel); the channel swap and the Bayer demosaic write the
//! packed format their `format` parameter names.

use eidos_core::catalog::{
    CatalogOp, IoKind, NoParams, OpDescriptor, OpInputs, OpOutputs, OpParams, OpPort, boxed,
    no_paths,
};
use eidos_core::{CvOperationId, FourCc, FrameLease, LumaFrame, MaskFrame, Rgb8};
use eidos_frame::catalog::{
    Lender, copy_luma, ensure_frame, ensure_like, ensure_mask, frame_in_place, frame_size,
    frame_to_format, frame_to_luma, frame_to_mask, stamp,
};

use crate::{
    AlphaPremultiply, AlphaUnpremultiply, ApplyMaskArgs, BayerDemosaicAlgorithm,
    BayerDemosaicToRgb, BayerToLuma, ChannelSwap, ColorAdjust, ColorAdjustArgs, ColorAdjustConfig,
    ColorConversionAlgorithm, ColorConvertArgs, ColorHistogram, ColorHistogramArgs,
    ColorHistogramResult, ColorMask, ColorMaskArgs, ColorMaskConfig, ColorPercentileStats,
    ColorPercentiles, ColorStats, ColorStatsArgs, ColorStatsMaskedArgs, ColorStatsResult,
    ColorToLuma, ColorToLumaArgs, EidosResult, HlsToRgbFrame, HslRange, HsvRange, HsvToRgbFrame,
    InPlaceChannelSwap, JointHistogram, JointHistogramArgs, JointHistogramResult, LabToRgbFrame,
    LumaCoefficients, LuvToRgbFrame, MaskApplicator, MergeMasks, MergeMasksArgs, RgbToHlsFrame,
    RgbToHsvFrame, RgbToLabFrame, RgbToLuvFrame, RgbToXyzFrame, RgbToYcbcrFrame, XyzToRgbFrame,
    YcbcrToRgbFrame, YuvMatrix, YuvRange, YuvToRgbArgs, YuvToRgbConfig, YuvToRgbFrame,
};

const FRAME_IN: &[OpPort] = &[OpPort::new("frame", IoKind::Frame)];
const FRAME_OUT: &[OpPort] = &[OpPort::new("frame", IoKind::Frame)];
const MASK_OUT: &[OpPort] = &[OpPort::new("mask", IoKind::Mask)];

/// A packed colour format, as a parameter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::ParamEnum)]
pub enum PackedFormat {
    /// `RGB3`: R, G, B bytes.
    Rgb3,
    /// `BGR3`: B, G, R bytes.
    Bgr3,
    /// `RG24`: R, G, B bytes (V4L2 naming).
    Rg24,
    /// `BG24`: B, G, R bytes (V4L2 naming).
    Bg24,
    /// `RGBA`.
    Rgba,
    /// `BGRA`.
    Bgra,
}

impl PackedFormat {
    pub fn fourcc(self) -> FourCc {
        match self {
            Self::Rgb3 => FourCc::RGB3,
            Self::Bgr3 => FourCc::BGR3,
            Self::Rg24 => FourCc::RG24,
            Self::Bg24 => FourCc::BG24,
            Self::Rgba => FourCc::RGBA,
            Self::Bgra => FourCc::BGRA,
        }
    }
}

/// Parameters of `color.to_luma`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct ToLumaParams {
    /// Weights for packed RGB sources; luma, NV12 and YUYV sources keep their own luma.
    #[param(default = LumaCoefficients::Rec601)]
    pub weights: LumaCoefficients,
}

/// Parameters of the ops that write a chosen packed format.
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct PackedFormatParams {
    /// Output format.
    #[param(default = PackedFormat::Bgr3)]
    pub format: PackedFormat,
}

/// Parameters of `color.bayer_demosaic`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct DemosaicParams {
    /// Output format.
    #[param(default = PackedFormat::Rgb3)]
    pub format: PackedFormat,
    /// Interpolation.
    #[param(default = BayerDemosaicAlgorithm::Bilinear3x3)]
    pub algorithm: BayerDemosaicAlgorithm,
}

/// Parameters of `color.yuv_to_rgb`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct YuvToRgbParams {
    /// Output format.
    #[param(default = PackedFormat::Bgr3)]
    pub format: PackedFormat,
    /// YUV matrix.
    #[param(default = YuvMatrix::Bt601)]
    pub matrix: YuvMatrix,
    /// Sample range.
    #[param(default = YuvRange::Limited)]
    pub range: YuvRange,
}

/// Parameters of `color.convert`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct ConvertParams {
    /// Conversion, in the input's packed layout.
    #[param(default = ColorConversionAlgorithm::RgbToHsv)]
    pub algorithm: ColorConversionAlgorithm,
}

/// Which colour test `color.mask` applies.
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::ParamEnum)]
pub enum ColorMaskMode {
    /// Each of R, G and B within its `min_*..=max_*` range.
    Rgb,
    /// Hue (degrees, wrapping when `min_h > max_h`), saturation and value (0..=1) within range.
    Hsv,
    /// Hue, saturation and lightness (`min_v`, `max_v`) within range.
    Hsl,
    /// Luma within `min_level..=max_level`.
    Luma,
    /// Alpha within `min_level..=max_level`.
    Alpha,
}

/// Parameters of `color.mask` ([`ColorMaskConfig`]'s single-range modes).
#[derive(Clone, Copy, Debug, PartialEq, eidos_core::OpParams)]
pub struct ColorMaskParams {
    /// Colour test.
    #[param(default = ColorMaskMode::Hsv)]
    pub mode: ColorMaskMode,
    #[param(default = 0)]
    pub min_r: u8,
    #[param(default = 0)]
    pub min_g: u8,
    #[param(default = 0)]
    pub min_b: u8,
    #[param(default = 255)]
    pub max_r: u8,
    #[param(default = 255)]
    pub max_g: u8,
    #[param(default = 255)]
    pub max_b: u8,
    /// Smallest hue, in degrees.
    #[param(default = 0.0, range(0.0, 360.0), unit = "deg")]
    pub min_h: f32,
    /// Largest hue, in degrees.
    #[param(default = 360.0, range(0.0, 360.0), unit = "deg")]
    pub max_h: f32,
    #[param(default = 0.0, range(0.0, 1.0))]
    pub min_s: f32,
    #[param(default = 1.0, range(0.0, 1.0))]
    pub max_s: f32,
    /// Smallest value (HSV) or lightness (HSL).
    #[param(default = 0.0, range(0.0, 1.0))]
    pub min_v: f32,
    /// Largest value (HSV) or lightness (HSL).
    #[param(default = 1.0, range(0.0, 1.0))]
    pub max_v: f32,
    /// Smallest luma or alpha.
    #[param(default = 0)]
    pub min_level: u8,
    /// Largest luma or alpha.
    #[param(default = 255)]
    pub max_level: u8,
}

impl ColorMaskParams {
    pub fn config(self) -> ColorMaskConfig {
        match self.mode {
            ColorMaskMode::Rgb => ColorMaskConfig::RgbRange {
                min: Rgb8 {
                    r: self.min_r,
                    g: self.min_g,
                    b: self.min_b,
                },
                max: Rgb8 {
                    r: self.max_r,
                    g: self.max_g,
                    b: self.max_b,
                },
            },
            ColorMaskMode::Hsv => ColorMaskConfig::HsvRange(HsvRange {
                min_h: self.min_h,
                max_h: self.max_h,
                min_s: self.min_s,
                max_s: self.max_s,
                min_v: self.min_v,
                max_v: self.max_v,
            }),
            ColorMaskMode::Hsl => ColorMaskConfig::HslRange(HslRange {
                min_h: self.min_h,
                max_h: self.max_h,
                min_s: self.min_s,
                max_s: self.max_s,
                min_l: self.min_v,
                max_l: self.max_v,
            }),
            ColorMaskMode::Luma => ColorMaskConfig::LumaRange {
                min: self.min_level,
                max: self.max_level,
            },
            ColorMaskMode::Alpha => ColorMaskConfig::AlphaRange {
                min: self.min_level,
                max: self.max_level,
            },
        }
    }
}

/// Parameters of `color.joint_histogram`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct JointHistogramParams {
    /// Bins per channel; the histogram has its square.
    #[param(default = 256, range(1, 256))]
    pub bins_per_channel: usize,
}

/// `color.to_luma`: luma planes are copied, packed RGB is weighted.
struct ToLumaOp {
    op: ColorToLuma,
    weights: LumaCoefficients,
    lender: Lender<LumaFrame>,
}

impl CatalogOp for ToLumaOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let src = inputs.frame(0)?;
        let dst = outputs.get::<FrameLease>(0)?;
        let (width, height) = frame_size(&src);
        ensure_frame(dst, FourCc::R8, width, height)?;
        stamp(dst, src);
        let packed = matches!(
            eidos_frame::luma_source_ref(src, eidos_frame::LumaPolicy::PreferNative)
                .map(|source| source.kind()),
            Ok(eidos_frame::LumaSourceKind::PackedColor(_))
        );
        if !packed {
            return copy_luma(src, dst);
        }
        let Self {
            op,
            weights,
            lender,
        } = self;
        lender.lend(dst, |dst| {
            op.apply_with_coefficients(ColorToLumaArgs { src, dst }, *weights)
        })
    }
}

/// The colour-space conversions behind one op.
enum Conversion {
    RgbToHsv(RgbToHsvFrame),
    HsvToRgb(HsvToRgbFrame),
    RgbToYcbcr(RgbToYcbcrFrame),
    YcbcrToRgb(YcbcrToRgbFrame),
    RgbToLab(RgbToLabFrame),
    LabToRgb(LabToRgbFrame),
    RgbToHls(RgbToHlsFrame),
    HlsToRgb(HlsToRgbFrame),
    RgbToXyz(RgbToXyzFrame),
    XyzToRgb(XyzToRgbFrame),
    RgbToLuv(RgbToLuvFrame),
    LuvToRgb(LuvToRgbFrame),
}

impl Conversion {
    fn new(algorithm: ColorConversionAlgorithm) -> Self {
        match algorithm {
            ColorConversionAlgorithm::RgbToHsv => Self::RgbToHsv(RgbToHsvFrame::new()),
            ColorConversionAlgorithm::HsvToRgb => Self::HsvToRgb(HsvToRgbFrame::new()),
            ColorConversionAlgorithm::RgbToYcbcr => Self::RgbToYcbcr(RgbToYcbcrFrame::new()),
            ColorConversionAlgorithm::YcbcrToRgb => Self::YcbcrToRgb(YcbcrToRgbFrame::new()),
            ColorConversionAlgorithm::RgbToLab => Self::RgbToLab(RgbToLabFrame::new()),
            ColorConversionAlgorithm::LabToRgb => Self::LabToRgb(LabToRgbFrame::new()),
            ColorConversionAlgorithm::RgbToHls => Self::RgbToHls(RgbToHlsFrame::new()),
            ColorConversionAlgorithm::HlsToRgb => Self::HlsToRgb(HlsToRgbFrame::new()),
            ColorConversionAlgorithm::RgbToXyz => Self::RgbToXyz(RgbToXyzFrame::new()),
            ColorConversionAlgorithm::XyzToRgb => Self::XyzToRgb(XyzToRgbFrame::new()),
            ColorConversionAlgorithm::RgbToLuv => Self::RgbToLuv(RgbToLuvFrame::new()),
            ColorConversionAlgorithm::LuvToRgb => Self::LuvToRgb(LuvToRgbFrame::new()),
        }
    }

    fn apply(&mut self, args: ColorConvertArgs<'_>) -> EidosResult<()> {
        match self {
            Self::RgbToHsv(op) => op.apply(args),
            Self::HsvToRgb(op) => op.apply(args),
            Self::RgbToYcbcr(op) => op.apply(args),
            Self::YcbcrToRgb(op) => op.apply(args),
            Self::RgbToLab(op) => op.apply(args),
            Self::LabToRgb(op) => op.apply(args),
            Self::RgbToHls(op) => op.apply(args),
            Self::HlsToRgb(op) => op.apply(args),
            Self::RgbToXyz(op) => op.apply(args),
            Self::XyzToRgb(op) => op.apply(args),
            Self::RgbToLuv(op) => op.apply(args),
            Self::LuvToRgb(op) => op.apply(args),
        }
    }
}

/// `color.mask_apply`: a copy of the frame with the pixels outside the mask
/// cleared.
struct MaskApplyOp {
    op: MaskApplicator,
}

impl CatalogOp for MaskApplyOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let src = inputs.frame(0)?;
        let mask = inputs.get::<MaskFrame>(1)?;
        let dst = outputs.get::<FrameLease>(0)?;
        ensure_like(dst, src)?;
        stamp(dst, src);
        eidos_frame::catalog::copy_frame(src, dst)?;
        self.op.apply(ApplyMaskArgs { frame: dst, mask })
    }
}

/// `color.merge_masks`: the union of two to four masks.
struct MergeOp {
    op: MergeMasks,
}

impl CatalogOp for MergeOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let first = inputs.get::<MaskFrame>(0)?;
        let second = inputs.get::<MaskFrame>(1)?;
        let mut masks = [first, second, first, first];
        let mut count = 2;
        for index in 2..4 {
            if let Some(mask) = inputs.optional::<MaskFrame>(index)? {
                masks[count] = mask;
                count += 1;
            }
        }
        let dst = outputs.get::<MaskFrame>(0)?;
        let (width, height) = frame_size(first.as_frame());
        ensure_mask(dst, width, height)?;
        stamp(dst.as_frame_mut(), first.as_frame().into());
        self.op.apply(MergeMasksArgs {
            masks: &masks[..count],
            dst,
        })
    }
}

/// `color.histogram`: per-channel 256-bin histograms.
struct HistogramOp {
    op: ColorHistogram,
}

impl CatalogOp for HistogramOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let src = inputs.frame(0)?;
        let out = outputs.get::<ColorHistogramResult>(0)?;
        let view = self
            .op
            .calculate_into(ColorHistogramArgs { src }, &mut out.channels)?;
        out.channel_count = view.channel_count;
        Ok(())
    }
}

/// `color.joint_histogram`: the 2D histogram of the first two channels.
struct JointHistogramOp {
    op: JointHistogram,
    bins_per_channel: usize,
}

impl CatalogOp for JointHistogramOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let src = inputs.frame(0)?;
        let out = outputs.get::<JointHistogramResult>(0)?;
        let bins = self.bins_per_channel;
        out.bins.resize(bins * bins, 0);
        let view =
            self.op
                .calculate_quantized_into(JointHistogramArgs { src }, bins, &mut out.bins)?;
        out.first_channel = view.first_channel;
        out.second_channel = view.second_channel;
        Ok(())
    }
}

/// `color.stats`: per-channel mean, standard deviation, min and max, over
/// the pixels the optional mask selects.
struct StatsOp {
    op: ColorStats,
}

impl CatalogOp for StatsOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let src = inputs.frame(0)?;
        let mask = inputs.optional::<MaskFrame>(1)?;
        let stats = match mask {
            Some(mask) => self
                .op
                .calculate_masked(ColorStatsMaskedArgs { src, mask })?,
            None => self.op.calculate(ColorStatsArgs { src })?,
        };
        *outputs.get::<ColorStatsResult>(0)? = stats;
        Ok(())
    }
}

/// `color.percentiles`: per-channel medians and 90th percentiles.
struct PercentilesOp {
    op: ColorPercentileStats,
}

impl CatalogOp for PercentilesOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let src = inputs.frame(0)?;
        *outputs.get::<ColorPercentiles>(0)? = self.op.calculate(ColorStatsArgs { src })?;
        Ok(())
    }
}

macro_rules! colorspace {
    ($id:ident, $name:literal, $summary:literal, $op:ident) => {
        OpDescriptor {
            id: CvOperationId::$id,
            name: $name,
            summary: $summary,
            inputs: FRAME_IN,
            outputs: FRAME_OUT,
            params: NoParams::PARAMS,
            paths: $op::supported_paths,
            instantiate: |_| {
                frame_to_format($op::new(), None, |op, src, dst| {
                    op.apply(ColorConvertArgs {
                        src: src.into(),
                        dst,
                    })
                })
            },
        }
    };
}

/// Every colour operation.
pub fn operations() -> &'static [OpDescriptor] {
    OPERATIONS
}

const OPERATIONS: &[OpDescriptor] = &[
    OpDescriptor {
        id: CvOperationId::ColorToLuma,
        name: "color.to_luma",
        summary: "The luma plane of a frame as an R8 frame: luma planes (R8, GREY, NV12, YUYV) are copied, packed RGB is weighted.",
        inputs: FRAME_IN,
        outputs: FRAME_OUT,
        params: ToLumaParams::PARAMS,
        paths: ColorToLuma::supported_paths,
        instantiate: |params| {
            boxed(ToLumaOp {
                op: ColorToLuma::new(),
                weights: ToLumaParams::from_params(params).weights,
                lender: Lender::default(),
            })
        },
    },
    colorspace!(
        ColorRgbToHsv,
        "color.rgb_to_hsv",
        "Packed RGB to HSV in the same packed layout (H scaled to 0..=255).",
        RgbToHsvFrame
    ),
    colorspace!(
        ColorHsvToRgb,
        "color.hsv_to_rgb",
        "Packed HSV (H scaled to 0..=255) back to RGB in the same packed layout.",
        HsvToRgbFrame
    ),
    colorspace!(
        ColorRgbToYcbcr,
        "color.rgb_to_ycbcr",
        "Packed RGB to full-range BT.601 YCbCr in the same packed layout (Y in the first channel).",
        RgbToYcbcrFrame
    ),
    colorspace!(
        ColorYcbcrToRgb,
        "color.ycbcr_to_rgb",
        "Packed full-range BT.601 YCbCr back to RGB in the same packed layout.",
        YcbcrToRgbFrame
    ),
    colorspace!(
        ColorRgbToLab,
        "color.rgb_to_lab",
        "Packed sRGB to 8-bit CIE L*a*b* in the same packed layout (L in the first channel).",
        RgbToLabFrame
    ),
    colorspace!(
        ColorLabToRgb,
        "color.lab_to_rgb",
        "Packed 8-bit CIE L*a*b* back to sRGB in the same packed layout.",
        LabToRgbFrame
    ),
    colorspace!(
        ColorRgbToHls,
        "color.rgb_to_hls",
        "Packed RGB to OpenCV's 8-bit HLS (H = degrees / 2) in the same packed layout (H first).",
        RgbToHlsFrame
    ),
    colorspace!(
        ColorHlsToRgb,
        "color.hls_to_rgb",
        "Packed OpenCV 8-bit HLS (H = degrees / 2) back to RGB in the same packed layout.",
        HlsToRgbFrame
    ),
    colorspace!(
        ColorRgbToXyz,
        "color.rgb_to_xyz",
        "Packed RGB to OpenCV's 8-bit linear D65 CIE XYZ in the same packed layout (X first).",
        RgbToXyzFrame
    ),
    colorspace!(
        ColorXyzToRgb,
        "color.xyz_to_rgb",
        "Packed OpenCV 8-bit CIE XYZ back to RGB in the same packed layout.",
        XyzToRgbFrame
    ),
    colorspace!(
        ColorRgbToLuv,
        "color.rgb_to_luv",
        "Packed sRGB to OpenCV's 8-bit CIE L*u*v* in the same packed layout (L first).",
        RgbToLuvFrame
    ),
    colorspace!(
        ColorLuvToRgb,
        "color.luv_to_rgb",
        "Packed OpenCV 8-bit CIE L*u*v* back to sRGB in the same packed layout.",
        LuvToRgbFrame
    ),
    OpDescriptor {
        id: CvOperationId::ColorConvert,
        name: "color.convert",
        summary: "A colour-space conversion chosen by parameter, in the input's packed layout.",
        inputs: FRAME_IN,
        outputs: FRAME_OUT,
        params: ConvertParams::PARAMS,
        paths: no_paths,
        instantiate: |params| {
            frame_to_format(
                Conversion::new(ConvertParams::from_params(params).algorithm),
                None,
                |op, src, dst| op.apply(ColorConvertArgs { src, dst }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::ColorChannelSwap,
        name: "color.channel_swap",
        summary: "Packed colour reordered into another packed format (RGB/BGR, with or without alpha).",
        inputs: FRAME_IN,
        outputs: FRAME_OUT,
        params: PackedFormatParams::PARAMS,
        paths: ChannelSwap::supported_paths,
        instantiate: |params| {
            frame_to_format(
                ChannelSwap::new(),
                Some(PackedFormatParams::from_params(params).format.fourcc()),
                |op, src, dst| op.apply(ColorConvertArgs { src, dst }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::ColorInPlaceChannelSwap,
        name: "color.swap_red_blue",
        summary: "Swaps the red and blue channels of packed colour, keeping the format code.",
        inputs: FRAME_IN,
        outputs: FRAME_OUT,
        params: NoParams::PARAMS,
        paths: InPlaceChannelSwap::supported_paths,
        instantiate: |_| {
            frame_in_place(InPlaceChannelSwap::new(), |op, frame| {
                op.apply(ColorAdjustArgs { frame })
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::ColorBayerToLuma,
        name: "color.bayer_to_luma",
        summary: "Luma of a raw Bayer frame.",
        inputs: FRAME_IN,
        outputs: FRAME_OUT,
        params: NoParams::PARAMS,
        paths: BayerToLuma::supported_paths,
        instantiate: |_| {
            frame_to_luma(BayerToLuma::new(), |op, src, dst| {
                op.apply(ColorToLumaArgs { src, dst })
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::ColorBayerDemosaicToRgb,
        name: "color.bayer_demosaic",
        summary: "Raw Bayer frame demosaiced to packed colour.",
        inputs: FRAME_IN,
        outputs: FRAME_OUT,
        params: DemosaicParams::PARAMS,
        paths: BayerDemosaicToRgb::supported_paths,
        instantiate: |params| {
            let params = DemosaicParams::from_params(params);
            frame_to_format(
                BayerDemosaicToRgb::new_with_algorithm(params.algorithm),
                Some(params.format.fourcc()),
                |op, src, dst| op.apply(ColorConvertArgs { src, dst }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::ColorYuvToRgb,
        name: "color.yuv_to_rgb",
        summary: "NV12, NV21, YUYV or UYVY to packed colour (BT.601 or BT.709, limited or full range).",
        inputs: FRAME_IN,
        outputs: FRAME_OUT,
        params: YuvToRgbParams::PARAMS,
        paths: YuvToRgbFrame::supported_paths,
        instantiate: |params| {
            let params = YuvToRgbParams::from_params(params);
            let config = YuvToRgbConfig {
                matrix: params.matrix,
                range: params.range,
            };
            frame_to_format(
                (YuvToRgbFrame::new(), config),
                Some(params.format.fourcc()),
                |(op, config), src, dst| {
                    op.apply(YuvToRgbArgs {
                        src,
                        dst,
                        config: *config,
                    })
                },
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::ColorAdjust,
        name: "color.adjust",
        summary: "Brightness, contrast, saturation and hue of packed colour.",
        inputs: FRAME_IN,
        outputs: FRAME_OUT,
        params: ColorAdjustConfig::PARAMS,
        paths: ColorAdjust::supported_paths,
        instantiate: |params| {
            frame_in_place(
                ColorAdjust::new(ColorAdjustConfig::from_params(params)),
                |op, frame| op.apply(ColorAdjustArgs { frame }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::ColorAlphaPremultiply,
        name: "color.alpha_premultiply",
        summary: "Multiplies the colour channels of RGBA/BGRA by alpha.",
        inputs: FRAME_IN,
        outputs: FRAME_OUT,
        params: NoParams::PARAMS,
        paths: AlphaPremultiply::supported_paths,
        instantiate: |_| {
            frame_in_place(AlphaPremultiply::new(), |op, frame| {
                op.apply(ColorAdjustArgs { frame })
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::ColorAlphaUnpremultiply,
        name: "color.alpha_unpremultiply",
        summary: "Divides the colour channels of premultiplied RGBA/BGRA by alpha.",
        inputs: FRAME_IN,
        outputs: FRAME_OUT,
        params: NoParams::PARAMS,
        paths: AlphaUnpremultiply::supported_paths,
        instantiate: |_| {
            frame_in_place(AlphaUnpremultiply::new(), |op, frame| {
                op.apply(ColorAdjustArgs { frame })
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::ColorMask,
        name: "color.mask",
        summary: "Foreground where a pixel's colour is within a range: RGB, HSV, HSL, luma or alpha.",
        inputs: FRAME_IN,
        outputs: MASK_OUT,
        params: ColorMaskParams::PARAMS,
        paths: ColorMask::supported_paths,
        instantiate: |params| {
            frame_to_mask(
                ColorMask::new(ColorMaskParams::from_params(params).config()),
                |op, src, dst| op.apply(ColorMaskArgs { src, dst }),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::ColorMaskApplicator,
        name: "color.mask_apply",
        summary: "A copy of packed colour with the pixels outside the mask cleared.",
        inputs: &[
            OpPort::new("frame", IoKind::Frame),
            OpPort::new("mask", IoKind::Mask),
        ],
        outputs: FRAME_OUT,
        params: NoParams::PARAMS,
        paths: MaskApplicator::supported_paths,
        instantiate: |_| {
            boxed(MaskApplyOp {
                op: MaskApplicator::new(),
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::ColorMergeMasks,
        name: "color.merge_masks",
        summary: "The union of two to four masks of one size.",
        inputs: &[
            OpPort::new("a", IoKind::Mask),
            OpPort::new("b", IoKind::Mask),
            OpPort::new("c", IoKind::Mask).optional(),
            OpPort::new("d", IoKind::Mask).optional(),
        ],
        outputs: MASK_OUT,
        params: NoParams::PARAMS,
        paths: MergeMasks::supported_paths,
        instantiate: |_| {
            boxed(MergeOp {
                op: MergeMasks::new(),
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::ColorHistogram,
        name: "color.histogram",
        summary: "Per-channel 256-bin histograms.",
        inputs: FRAME_IN,
        outputs: &[OpPort::new("histogram", IoKind::Histogram)],
        params: NoParams::PARAMS,
        paths: ColorHistogram::supported_paths,
        instantiate: |_| {
            boxed(HistogramOp {
                op: ColorHistogram::new(),
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::ColorJointHistogram,
        name: "color.joint_histogram",
        summary: "Joint 2D histogram of the first two channels.",
        inputs: FRAME_IN,
        outputs: &[OpPort::new("histogram", IoKind::JointHistogram)],
        params: JointHistogramParams::PARAMS,
        paths: JointHistogram::supported_paths,
        instantiate: |params| {
            boxed(JointHistogramOp {
                op: JointHistogram::new(),
                bins_per_channel: JointHistogramParams::from_params(params).bins_per_channel,
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::ColorStats,
        name: "color.stats",
        summary: "Per-channel mean, standard deviation, min and max, over the pixels an optional mask selects.",
        inputs: &[
            OpPort::new("frame", IoKind::Frame),
            OpPort::new("mask", IoKind::Mask).optional(),
        ],
        outputs: &[OpPort::new("stats", IoKind::ColorStats)],
        params: NoParams::PARAMS,
        paths: ColorStats::supported_paths,
        instantiate: |_| {
            boxed(StatsOp {
                op: ColorStats::new(),
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::ColorPercentileStats,
        name: "color.percentiles",
        summary: "Per-channel medians and 90th percentiles.",
        inputs: FRAME_IN,
        outputs: &[OpPort::new("percentiles", IoKind::ColorPercentiles)],
        params: NoParams::PARAMS,
        paths: ColorPercentileStats::supported_paths,
        instantiate: |_| {
            boxed(PercentilesOp {
                op: ColorPercentileStats::new(),
            })
        },
    },
];
