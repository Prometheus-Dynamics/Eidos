//! Colour: luma extraction and colour-space conversion.

use std::sync::Arc;

use daedalus::macros::{node, plugin};
use daedalus::runtime::NodeError;
use eidos_color::{ColorConvertArgs, LumaCoefficients, RgbToHsvFrame, RgbToYcbcrFrame};
use eidos_core::{FrameLease, LumaFrame};

use super::shape::{FrameOutputs, SameFormatOutputs, copy_luma};
use crate::config::{config_enum, node_config};
use crate::support::frame_size;

config_enum! {
    /// Luma weights of `color.to_luma` for packed RGB sources.
    pub enum LumaWeights: "eidos:luma_weights" {
        /// BT.601.
        Rec601 = "rec601",
        /// BT.709.
        Rec709 = "rec709",
        /// The mean of the channels.
        Average = "average",
    }
}

node_config! {
    /// Luma extraction of `color.to_luma`.
    pub struct ToLumaConfig {
        /// Weights for packed RGB sources; luma, NV12 and YUYV sources keep their own luma.
        weights: LumaWeights = LumaWeights::Rec601;
    }
}

#[derive(Default)]
pub struct ToLumaState {
    op: eidos_color::ColorToLuma,
    outputs: FrameOutputs<LumaFrame>,
}

/// The luma plane of `frame` as an R8 frame: luma planes (R8, GREY, NV12,
/// YUYV) are copied, packed RGB is weighted.
#[node(
    id = "color.to_luma",
    summary = "Luma plane",
    inputs("frame", config = ToLumaConfig),
    outputs("frame"),
    state(ToLumaState)
)]
pub fn to_luma(
    frame: &FrameLease,
    config: ToLumaConfig,
    state: &mut ToLumaState,
) -> Result<Arc<FrameLease>, NodeError> {
    let ToLumaState { op, outputs } = state;
    let packed = matches!(
        eidos_frame::luma_source(frame, eidos_frame::LumaPolicy::PreferNative)
            .map(|source| source.kind()),
        Ok(eidos_frame::LumaSourceKind::PackedColor(_))
    );
    outputs.write_like(frame, |dst| {
        if packed {
            let coefficients = match config.weights {
                LumaWeights::Rec601 => LumaCoefficients::Rec601,
                LumaWeights::Rec709 => LumaCoefficients::Rec709,
                LumaWeights::Average => LumaCoefficients::Average,
            };
            op.apply_with_coefficients(
                eidos_color::ColorToLumaArgs { src: frame, dst },
                coefficients,
            )
        } else {
            copy_luma(frame, dst.as_frame_mut())
        }
    })
}

node_config! {
    /// No parameters.
    pub struct ColorConvertConfig {}
}

#[derive(Default)]
pub struct RgbToHsvState {
    op: RgbToHsvFrame,
    outputs: SameFormatOutputs,
}

/// Packed RGB to HSV in the same packed layout (H scaled to 0..=255).
#[node(
    id = "color.rgb_to_hsv",
    summary = "RGB to HSV",
    inputs("frame", config = ColorConvertConfig),
    outputs("frame"),
    state(RgbToHsvState)
)]
pub fn rgb_to_hsv(
    frame: &FrameLease,
    config: ColorConvertConfig,
    state: &mut RgbToHsvState,
) -> Result<Arc<FrameLease>, NodeError> {
    let _ = config;
    let RgbToHsvState { op, outputs } = state;
    let (width, height) = frame_size(frame);
    outputs.write(frame, width, height, |dst| {
        op.apply(ColorConvertArgs { src: frame, dst })
    })
}

#[derive(Default)]
pub struct RgbToYcbcrState {
    op: RgbToYcbcrFrame,
    outputs: SameFormatOutputs,
}

/// Packed RGB to full-range BT.601 YCbCr in the same packed layout (Y in
/// the first channel).
#[node(
    id = "color.rgb_to_ycbcr",
    summary = "RGB to YCbCr",
    inputs("frame", config = ColorConvertConfig),
    outputs("frame"),
    state(RgbToYcbcrState)
)]
pub fn rgb_to_ycbcr(
    frame: &FrameLease,
    config: ColorConvertConfig,
    state: &mut RgbToYcbcrState,
) -> Result<Arc<FrameLease>, NodeError> {
    let _ = config;
    let RgbToYcbcrState { op, outputs } = state;
    let (width, height) = frame_size(frame);
    outputs.write(frame, width, height, |dst| {
        op.apply(ColorConvertArgs { src: frame, dst })
    })
}

/// The colour nodes, registered by `EidosPlugin`.
#[plugin(
    id = "eidos",
    types(LumaWeights),
    nodes(to_luma, rgb_to_hsv, rgb_to_ycbcr)
)]
pub struct ColorNodes;
