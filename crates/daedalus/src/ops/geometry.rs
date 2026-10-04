//! Geometry: resize, rotate, flip and crop, in the source frame's format
//! (luma or packed colour).

use std::sync::Arc;

use daedalus::macros::{node, plugin};
use daedalus::runtime::NodeError;
use eidos_core::FrameLease;
use eidos_geometry::{
    CropArgs, FlipArgs, FlipAxis, FrameCropper, FrameFlipper, FrameRotator, Interpolation,
    NearestResizer, RectI, ResizeArgs, RotateArgs, Rotation,
};

use super::shape::SameFormatOutputs;
use crate::config::{config_enum, node_config};
use crate::support::frame_size;

config_enum! {
    /// Resize interpolation.
    pub enum ResizeInterpolation: "eidos:resize_interpolation" {
        Nearest = "nearest",
        /// Half-pixel bilinear, OpenCV's `INTER_LINEAR`.
        Linear = "linear",
        /// Box average; integer downscale ratios only.
        Area = "area",
    }
}

config_enum! {
    /// Clockwise rotation in quarter turns.
    pub enum Quarter: "eidos:rotation" {
        Rotate90 = "rotate90",
        Rotate180 = "rotate180",
        Rotate270 = "rotate270",
    }
}

config_enum! {
    /// Mirror axis.
    pub enum Mirror: "eidos:flip_axis" {
        /// Left-right.
        Horizontal = "horizontal",
        /// Top-bottom.
        Vertical = "vertical",
        /// Both (a half turn).
        Both = "both",
    }
}

node_config! {
    /// Output size and interpolation of `geometry.resize`.
    pub struct ResizeConfig {
        /// Output width in pixels.
        width: u32 = 640, range(1, 16384);
        /// Output height in pixels.
        height: u32 = 480, range(1, 16384);
        /// Interpolation.
        interpolation: ResizeInterpolation = ResizeInterpolation::Linear;
    }
}

#[derive(Default)]
pub struct ResizeState {
    op: NearestResizer,
    outputs: SameFormatOutputs,
}

/// Resizes `frame` to `width` x `height` (R8, GREY or packed RGB).
#[node(
    id = "geometry.resize",
    summary = "Resize",
    inputs("frame", config = ResizeConfig),
    outputs("frame"),
    state(ResizeState)
)]
pub fn resize(
    frame: &FrameLease,
    config: ResizeConfig,
    state: &mut ResizeState,
) -> Result<Arc<FrameLease>, NodeError> {
    let ResizeState { op, outputs } = state;
    let interpolation = match config.interpolation {
        ResizeInterpolation::Nearest => Interpolation::Nearest,
        ResizeInterpolation::Linear => Interpolation::Linear,
        ResizeInterpolation::Area => Interpolation::Area,
    };
    outputs.write(frame, config.width, config.height, |dst| {
        op.apply(ResizeArgs {
            src: frame,
            dst,
            interpolation,
        })
    })
}

node_config! {
    /// Rotation of `geometry.rotate`.
    pub struct RotateConfig {
        /// Clockwise quarter turns.
        rotation: Quarter = Quarter::Rotate90;
    }
}

#[derive(Default)]
pub struct RotateState {
    op: FrameRotator,
    outputs: SameFormatOutputs,
}

/// Rotates `frame` by quarter turns (R8, GREY or packed RGB).
#[node(
    id = "geometry.rotate",
    summary = "Rotate by quarter turns",
    inputs("frame", config = RotateConfig),
    outputs("frame"),
    state(RotateState)
)]
pub fn rotate(
    frame: &FrameLease,
    config: RotateConfig,
    state: &mut RotateState,
) -> Result<Arc<FrameLease>, NodeError> {
    let RotateState { op, outputs } = state;
    let rotation = match config.rotation {
        Quarter::Rotate90 => Rotation::Rotate90,
        Quarter::Rotate180 => Rotation::Rotate180,
        Quarter::Rotate270 => Rotation::Rotate270,
    };
    let (width, height) = frame_size(frame);
    let (width, height) = rotation.output_size(width, height);
    outputs.write(frame, width, height, |dst| {
        op.apply(RotateArgs {
            src: frame,
            dst,
            rotation,
        })
    })
}

node_config! {
    /// Axis of `geometry.flip`.
    pub struct FlipConfig {
        /// Mirror axis.
        axis: Mirror = Mirror::Horizontal;
    }
}

#[derive(Default)]
pub struct FlipState {
    op: FrameFlipper,
    outputs: SameFormatOutputs,
}

/// Mirrors `frame` (R8, GREY or packed RGB).
#[node(
    id = "geometry.flip",
    summary = "Flip",
    inputs("frame", config = FlipConfig),
    outputs("frame"),
    state(FlipState)
)]
pub fn flip(
    frame: &FrameLease,
    config: FlipConfig,
    state: &mut FlipState,
) -> Result<Arc<FrameLease>, NodeError> {
    let FlipState { op, outputs } = state;
    let axis = match config.axis {
        Mirror::Horizontal => FlipAxis::Horizontal,
        Mirror::Vertical => FlipAxis::Vertical,
        Mirror::Both => FlipAxis::Both,
    };
    let (width, height) = frame_size(frame);
    outputs.write(frame, width, height, |dst| {
        op.apply(FlipArgs {
            src: frame,
            dst,
            axis,
        })
    })
}

node_config! {
    /// Rectangle of `geometry.crop`, clipped to the frame.
    pub struct CropConfig {
        /// Left edge in pixels.
        x: i32 = 0, range(-16384, 16384);
        /// Top edge in pixels.
        y: i32 = 0, range(-16384, 16384);
        /// Width in pixels.
        width: u32 = 320, range(1, 16384);
        /// Height in pixels.
        height: u32 = 240, range(1, 16384);
    }
}

#[derive(Default)]
pub struct CropState {
    op: FrameCropper,
    outputs: SameFormatOutputs,
}

/// Crops `frame` to a rectangle, clipped to the frame (R8, GREY or packed
/// RGB). An empty intersection is an error.
#[node(
    id = "geometry.crop",
    summary = "Crop",
    inputs("frame", config = CropConfig),
    outputs("frame"),
    state(CropState)
)]
pub fn crop(
    frame: &FrameLease,
    config: CropConfig,
    state: &mut CropState,
) -> Result<Arc<FrameLease>, NodeError> {
    let CropState { op, outputs } = state;
    let rect = RectI {
        x: config.x,
        y: config.y,
        width: config.width,
        height: config.height,
    };
    let (frame_width, frame_height) = frame_size(frame);
    let left = i64::from(config.x).clamp(0, i64::from(frame_width));
    let top = i64::from(config.y).clamp(0, i64::from(frame_height));
    let right = (i64::from(config.x) + i64::from(config.width)).clamp(0, i64::from(frame_width));
    let bottom = (i64::from(config.y) + i64::from(config.height)).clamp(0, i64::from(frame_height));
    if right <= left || bottom <= top {
        return Err(NodeError::InvalidInput(
            "crop rectangle does not overlap the frame".to_owned(),
        ));
    }
    outputs.write(frame, (right - left) as u32, (bottom - top) as u32, |dst| {
        op.apply(CropArgs {
            src: frame,
            dst,
            rect,
        })
    })
}

/// The geometry nodes, registered by `EidosPlugin`.
#[plugin(
    id = "eidos",
    types(ResizeInterpolation, Quarter, Mirror),
    nodes(resize, rotate, flip, crop)
)]
pub struct GeometryNodes;
