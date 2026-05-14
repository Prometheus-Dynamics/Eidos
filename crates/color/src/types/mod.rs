use eidos_core::{CvMetricsState, FrameLease, LumaFrame, MaskFrame, Rgb8};
use eidos_frame::FrameRoi;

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
    pub src: &'a FrameLease,
    pub dst: &'a mut MaskFrame,
}

pub struct ColorMaskRoiArgs<'a> {
    pub src: &'a FrameLease,
    pub dst: &'a mut MaskFrame,
    pub roi: FrameRoi,
}

pub struct ColorMaskMaskedArgs<'a> {
    pub src: &'a FrameLease,
    pub gate: &'a MaskFrame,
    pub dst: &'a mut MaskFrame,
}

pub struct ColorMask {
    pub(crate) config: ColorMaskConfig,
}

pub struct ColorAdjustArgs<'a> {
    pub frame: &'a mut FrameLease,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColorAdjustConfig {
    pub brightness: f32,
    pub contrast: f32,
    pub saturation: f32,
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
}

pub struct ColorToLumaArgs<'a> {
    pub src: &'a FrameLease,
    pub dst: &'a mut LumaFrame,
}

pub struct ColorToLumaRoiArgs<'a> {
    pub src: &'a FrameLease,
    pub dst: &'a mut LumaFrame,
    pub roi: FrameRoi,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LumaCoefficients {
    Rec601,
    Rec709,
    Average,
}

pub struct ColorToLuma {
    pub(crate) metrics: CvMetricsState,
}

pub struct ColorConvertArgs<'a> {
    pub src: &'a FrameLease,
    pub dst: &'a mut FrameLease,
}

pub struct ColorConvertRoiArgs<'a> {
    pub src: &'a FrameLease,
    pub dst: &'a mut FrameLease,
    pub roi: FrameRoi,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LabF32 {
    pub l: f32,
    pub a: f32,
    pub b: f32,
}

#[derive(Default)]
pub struct BayerToLuma;

pub struct BayerDemosaicToRgb {
    pub(crate) algorithm: BayerDemosaicAlgorithm,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BayerDemosaicAlgorithm {
    /// Standard 3x3 bilinear Bayer demosaic: measured color is copied at each
    /// site and missing colors are interpolated from axial/diagonal neighbors.
    Bilinear3x3,
    /// Compatibility mode used by the original implementation. Green samples
    /// at green sites are smoothed with diagonal green neighbors.
    GreenSmoothedBilinear3x3,
}

#[derive(Default)]
pub struct ChannelSwap;

#[derive(Default)]
pub struct InPlaceChannelSwap;

#[derive(Default)]
pub struct AlphaPremultiply;

#[derive(Default)]
pub struct AlphaUnpremultiply;

#[derive(Default)]
pub struct RgbToHsvFrame;

#[derive(Default)]
pub struct HsvToRgbFrame;

#[derive(Default)]
pub struct RgbToYcbcrFrame;

#[derive(Default)]
pub struct YcbcrToRgbFrame;

#[derive(Default)]
pub struct RgbToLabFrame;

#[derive(Default)]
pub struct LabToRgbFrame;

pub struct ColorHistogramArgs<'a> {
    pub src: &'a FrameLease,
}

pub struct ColorHistogramRoiArgs<'a> {
    pub src: &'a FrameLease,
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

#[derive(Default)]
pub struct ColorHistogram;

pub struct JointHistogramArgs<'a> {
    pub src: &'a FrameLease,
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

#[derive(Default)]
pub struct JointHistogram;

pub struct ColorStatsArgs<'a> {
    pub src: &'a FrameLease,
}

pub struct ColorStatsRoiArgs<'a> {
    pub src: &'a FrameLease,
    pub roi: FrameRoi,
}

pub struct ColorStatsMaskedArgs<'a> {
    pub src: &'a FrameLease,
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

#[derive(Default)]
pub struct ColorStats;

#[derive(Clone, Debug, PartialEq)]
pub struct ColorPercentiles {
    pub channel_count: usize,
    pub p50: [u8; 4],
    pub p90: [u8; 4],
}

#[derive(Default)]
pub struct ColorPercentileStats;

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

#[derive(Default)]
pub struct MaskApplicator;

pub struct MergeMasksArgs<'a> {
    pub masks: &'a [&'a MaskFrame],
    pub dst: &'a mut MaskFrame,
}

#[derive(Default)]
pub struct MergeMasks;
