//! Color operations for Eidos.
//!
//! Without the default `std` feature the crate is `no_std` + `alloc`.
// Unit tests link std (the harness) while the code under test takes the
// `no_std` paths.
#![cfg_attr(not(any(feature = "std", test)), no_std)]

extern crate alloc;

use eidos_core::EidosError;
pub use eidos_core::Rgb8;
pub use eidos_frame::rgb565;

pub type EidosResult<T> = Result<T, EidosError>;

#[cfg(test)]
mod accel;
pub mod catalog;
mod ops;
mod rows;
mod types;

pub use rows::{
    hsv_to_rgb, lab_to_rgb8, rgb_to_hsl, rgb_to_hsv, rgb_to_ycbcr, rgb8_to_lab, rgb8_to_luma,
    ycbcr_to_rgb,
};
pub use types::{
    AlphaPremultiply, AlphaUnpremultiply, ApplyMaskArgs, BayerColorPolicy, BayerDemosaicAlgorithm,
    BayerDemosaicToRgb, BayerToLuma, ChannelSwap, ColorAdjust, ColorAdjustArgs, ColorAdjustConfig,
    ColorAdjustmentBoundaries, ColorConversionAlgorithm, ColorConvertArgs, ColorConvertRoiArgs,
    ColorHistogram, ColorHistogramArgs, ColorHistogramResult, ColorHistogramRoiArgs,
    ColorHistogramView, ColorMask, ColorMaskArgs, ColorMaskConfig, ColorMaskMaskedArgs,
    ColorMaskRoiArgs, ColorPercentileStats, ColorPercentiles, ColorStats, ColorStatsArgs,
    ColorStatsMaskedArgs, ColorStatsResult, ColorStatsRoiArgs, ColorToLuma, ColorToLumaArgs,
    ColorToLumaRoiArgs, HighBitDepthColorPolicy, HlsToRgbFrame, HslRange, HsvRange, HsvToRgbFrame,
    InPlaceChannelSwap, JointHistogram, JointHistogramArgs, JointHistogramResult,
    JointHistogramView, LabConversionPolicy, LabF32, LabToRgbFrame, LumaCoefficientPolicy,
    LumaCoefficients, LuvToRgbFrame, MaskApplicator, MergeMasks, MergeMasksArgs,
    PreparedColorConvertPlan, RgbToHlsFrame, RgbToHsvFrame, RgbToLabFrame, RgbToLuvFrame,
    RgbToXyzFrame, RgbToYcbcrFrame, WeightedColorSample, XyzToRgbFrame, YcbcrToRgbFrame, YuvMatrix,
    YuvRange, YuvToRgbArgs, YuvToRgbConfig, YuvToRgbFrame,
};

#[cfg(test)]
mod tests;
