//! Primitive drawing and structured overlays for writable packed-color frames.
//!
//! Mask production and direct R8 mask drawing stay in `eidos-mask`; this crate
//! consumes `MaskFrame` as an overlay source and writes visual results into
//! caller-provided packed-color frames. Text/HUD APIs define a dependency-free
//! bitmap-font strategy and layout contract; glyph rasterization lands behind
//! that contract.
//!
//! Without the default `std` feature the crate is `no_std` + `alloc`; the
//! `aruco` feature (in `default`, implies `std`) adds the marker and tag-pose
//! drawing that reads eidos-aruco's types.
// Unit tests link std (the harness) while the code under test takes the
// `no_std` paths.
#![cfg_attr(not(any(feature = "std", test)), no_std)]

extern crate alloc;

use eidos_core::EidosError;
#[allow(unused_imports)]
pub(crate) use eidos_core::FrameLeaseCompat as _;
pub use eidos_core::Rgba8;
pub use eidos_core::{HeatMapFrame, OverlayFrame};
pub use eidos_geometry::{PointF, PointI, Quad, RectI, RotatedRect, SizeF};

pub type EidosResult<T> = Result<T, EidosError>;

/// Packed color formats every draw operation writes.
pub(crate) const PACKED_FORMATS: [eidos_core::FourCc; 6] = [
    eidos_core::FourCc::RG24,
    eidos_core::FourCc::RGB3,
    eidos_core::FourCc::BGR3,
    eidos_core::FourCc::BG24,
    eidos_core::FourCc::RGBA,
    eidos_core::FourCc::BGRA,
];

/// Formats the primitive rasterizers write: packed color and 8-bit luma.
pub(crate) const DRAW_FORMATS: [eidos_core::FourCc; 8] = [
    eidos_core::FourCc::RG24,
    eidos_core::FourCc::RGB3,
    eidos_core::FourCc::BGR3,
    eidos_core::FourCc::BG24,
    eidos_core::FourCc::RGBA,
    eidos_core::FourCc::BGRA,
    eidos_core::FourCc::R8,
    eidos_core::FourCc::GREY,
];

#[cfg(test)]
mod accel;
mod adapters;
pub mod catalog;
mod overlays;
mod pixels;
#[path = "primitives/mod.rs"]
mod primitive;
mod raster;
mod types;

pub use types::{
    BlendMode, ClipMode, ComponentLabelDrawArgs, ComponentLabelDrawer, ComponentLabelStyle,
    ContourDrawArgs, ContourDrawer, DrawArgs, DrawConfig, DrawPrimitive, FlowVectorDrawArgs,
    FlowVectorDrawer, FlowVectorStyle, FrameOverlay, FrameOverlayArgs, GrayscaleDrawPolicy,
    HeatMapColorMap, HeatMapDrawArgs, HeatMapDrawer, HeatMapStyle, HudItem, HudLayout, HudValue,
    LabelMapDrawArgs, LabelMapDrawer, LabelMapStyle, LabelMapView, LabelText, LineType,
    MaskOverlay, MaskOverlayArgs, PoseAxesDrawArgs, PoseAxesDrawer, PoseAxesStyle,
    PreparedDrawBatch, PreparedDrawBatchArgs, PreparedFrameOverlayArgs, PreparedMaskOverlayArgs,
    PreparedOverlayWindow, PrimitiveDrawer, Stroke, TextAnchor, TextExtent, TextRasterStrategy,
    TextStyle, estimate_text_extent, grayscale_draw_policy,
};

#[cfg(feature = "aruco")]
pub use types::{
    DetectionDrawArgs, DetectionDrawer, TagOverlayArgs, TagOverlayDrawer, TagOverlayStyle,
};

#[cfg(test)]
mod tests;
