//! Primitive drawing and structured overlays for writable packed-color frames.
//!
//! Mask production and direct R8 mask drawing stay in `eidos-mask`; this crate
//! consumes `MaskFrame` as an overlay source and writes visual results into
//! caller-provided packed-color frames. Text/HUD APIs define a dependency-free
//! bitmap-font strategy and layout contract; glyph rasterization lands behind
//! that contract.

use eidos_core::EidosError;
pub use eidos_core::Rgba8;
pub use eidos_core::{HeatMapFrame, OverlayFrame};
pub use eidos_geometry::{PointF, PointI, Quad, RectI, RotatedRect, SizeF};

pub type EidosResult<T> = Result<T, EidosError>;

mod adapters;
mod overlays;
mod pixels;
#[path = "primitives/mod.rs"]
mod primitive;
mod raster;
mod types;

pub use types::{
    AntiAliasPolicy, BlendMode, ClipMode, ComponentLabelDrawArgs, ComponentLabelDrawer,
    ComponentLabelStyle, ContourDrawArgs, ContourDrawer, DetectionDrawArgs, DetectionDrawer,
    DrawArgs, DrawConfig, DrawPrimitive, FlowVectorDrawArgs, FlowVectorDrawer, FlowVectorStyle,
    FrameOverlay, FrameOverlayArgs, GrayscaleDrawPolicy, HeatMapColorMap, HeatMapDrawArgs,
    HeatMapDrawer, HeatMapStyle, HudItem, HudLayout, HudValue, LabelMapDrawArgs, LabelMapDrawer,
    LabelMapStyle, LabelMapView, LabelText, MaskOverlay, MaskOverlayArgs, PoseAxesDrawArgs,
    PoseAxesDrawer, PoseAxesStyle, PreparedDrawBatch, PreparedDrawBatchArgs,
    PreparedFrameOverlayArgs, PreparedMaskOverlayArgs, PreparedOverlayWindow, PrimitiveDrawer,
    TextAnchor, TextExtent, TextRasterStrategy, TextStyle, anti_alias_policy, estimate_text_extent,
    grayscale_draw_policy,
};

#[cfg(test)]
mod tests;
