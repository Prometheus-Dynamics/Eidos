use crate::{OverlayFrame, PointF, PointI, Quad, RectI, RotatedRect};
#[cfg(feature = "aruco")]
use eidos_aruco::{ArucoDetections, RefinedCorners, TagPoses};
use eidos_calibration::{CameraCalibration, DevicePose};
use eidos_contour::Contours;
use eidos_core::FrameLeaseCompat as _;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{FrameLease, HeatMapFrame, MaskFrame, Rgba8};
use eidos_mask::Components;
use eidos_motion::SparseFlowObservation;

mod text;

pub use text::*;

#[derive(Clone, Debug, PartialEq)]
pub enum DrawPrimitive {
    Point {
        point: PointI,
        color: Rgba8,
    },
    Line {
        start: PointI,
        end: PointI,
        color: Rgba8,
    },
    Arrow {
        start: PointI,
        end: PointI,
        color: Rgba8,
        head_len: u32,
    },
    Vector {
        start: PointI,
        dx: i32,
        dy: i32,
        color: Rgba8,
        head_len: u32,
    },
    Rect {
        rect: RectI,
        color: Rgba8,
        filled: bool,
    },
    Circle {
        center: PointI,
        radius: u32,
        color: Rgba8,
        filled: bool,
    },
    Ellipse {
        center: PointI,
        radius_x: u32,
        radius_y: u32,
        color: Rgba8,
        filled: bool,
    },
    Crosshair {
        center: PointI,
        arm: u32,
        color: Rgba8,
    },
    Keypoint {
        point: PointI,
        radius: u32,
        color: Rgba8,
    },
    Track {
        previous: PointI,
        current: PointI,
        color: Rgba8,
        head_len: u32,
    },
    Frustum {
        corners: [PointI; 8],
        color: Rgba8,
    },
    Points {
        points: Vec<PointI>,
        color: Rgba8,
    },
    Polyline {
        points: Vec<PointI>,
        closed: bool,
        color: Rgba8,
    },
    Polygon {
        points: Vec<PointI>,
        color: Rgba8,
        filled: bool,
    },
    Quad {
        quad: Quad,
        color: Rgba8,
        filled: bool,
    },
    RotatedRect {
        rect: RotatedRect,
        color: Rgba8,
        filled: bool,
    },
}

impl DrawPrimitive {
    pub fn bounds(&self) -> RectI {
        match self {
            Self::Point { point, .. } => point_bounds(*point),
            Self::Line { start, end, .. } => point_bounds2(*start, *end),
            Self::Arrow {
                start,
                end,
                head_len,
                ..
            } => point_bounds2(*start, *end).expanded(*head_len as i32),
            Self::Vector {
                start,
                dx,
                dy,
                head_len,
                ..
            } => point_bounds2(
                *start,
                PointI {
                    x: start.x.saturating_add(*dx),
                    y: start.y.saturating_add(*dy),
                },
            )
            .expanded(*head_len as i32),
            Self::Rect { rect, .. } => *rect,
            Self::Circle { center, radius, .. } => point_bounds(*center).expanded(*radius as i32),
            Self::Ellipse {
                center,
                radius_x,
                radius_y,
                ..
            } => RectI {
                x: center.x.saturating_sub(*radius_x as i32),
                y: center.y.saturating_sub(*radius_y as i32),
                width: radius_x.saturating_mul(2).saturating_add(1),
                height: radius_y.saturating_mul(2).saturating_add(1),
            },
            Self::Crosshair { center, arm, .. } => point_bounds(*center).expanded(*arm as i32),
            Self::Keypoint { point, radius, .. } => point_bounds(*point).expanded(*radius as i32),
            Self::Track {
                previous,
                current,
                head_len,
                ..
            } => point_bounds2(*previous, *current).expanded(*head_len as i32),
            Self::Frustum { corners, .. } => points_bounds(corners),
            Self::Points { points, .. } => points_bounds(points),
            Self::Polyline { points, .. } | Self::Polygon { points, .. } => points_bounds(points),
            Self::Quad { quad, .. } => pointf_bounds(&quad.corners),
            Self::RotatedRect { rect, .. } => pointf_bounds(&rect.corners()),
        }
    }
}

pub(crate) trait DrawBoundsExt {
    fn expanded(self, radius: i32) -> Self;
}

impl DrawBoundsExt for RectI {
    fn expanded(self, radius: i32) -> Self {
        if self.is_empty() {
            return self;
        }
        let radius = radius.max(0);
        let twice = radius.saturating_mul(2) as u32;
        Self {
            x: self.x.saturating_sub(radius),
            y: self.y.saturating_sub(radius),
            width: self.width.saturating_add(twice),
            height: self.height.saturating_add(twice),
        }
    }
}

fn point_bounds(point: PointI) -> RectI {
    RectI {
        x: point.x,
        y: point.y,
        width: 1,
        height: 1,
    }
}

fn point_bounds2(a: PointI, b: PointI) -> RectI {
    let x0 = a.x.min(b.x);
    let y0 = a.y.min(b.y);
    let x1 = a.x.max(b.x);
    let y1 = a.y.max(b.y);
    RectI {
        x: x0,
        y: y0,
        width: (x1 - x0) as u32 + 1,
        height: (y1 - y0) as u32 + 1,
    }
}

fn points_bounds(points: &[PointI]) -> RectI {
    let Some(first) = points.first().copied() else {
        return RectI {
            x: 0,
            y: 0,
            width: 0,
            height: 0,
        };
    };
    let mut min_x = first.x;
    let mut max_x = first.x;
    let mut min_y = first.y;
    let mut max_y = first.y;
    for point in &points[1..] {
        min_x = min_x.min(point.x);
        max_x = max_x.max(point.x);
        min_y = min_y.min(point.y);
        max_y = max_y.max(point.y);
    }
    RectI {
        x: min_x,
        y: min_y,
        width: (max_x - min_x) as u32 + 1,
        height: (max_y - min_y) as u32 + 1,
    }
}

fn pointf_bounds(points: &[PointF]) -> RectI {
    let Some(first) = points.first().copied() else {
        return RectI {
            x: 0,
            y: 0,
            width: 0,
            height: 0,
        };
    };
    let mut min_x = first.x.floor() as i32;
    let mut max_x = first.x.ceil() as i32;
    let mut min_y = first.y.floor() as i32;
    let mut max_y = first.y.ceil() as i32;
    for point in &points[1..] {
        min_x = min_x.min(point.x.floor() as i32);
        max_x = max_x.max(point.x.ceil() as i32);
        min_y = min_y.min(point.y.floor() as i32);
        max_y = max_y.max(point.y.ceil() as i32);
    }
    RectI {
        x: min_x,
        y: min_y,
        width: (max_x - min_x) as u32 + 1,
        height: (max_y - min_y) as u32 + 1,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PreparedDrawBatch {
    primitives: Vec<DrawPrimitive>,
    bounds: Vec<RectI>,
}

impl PreparedDrawBatch {
    pub fn new(primitives: impl Into<Vec<DrawPrimitive>>) -> Self {
        let primitives = primitives.into();
        let mut bounds = Vec::with_capacity(primitives.len());
        Self::fill_bounds_for(&primitives, &mut bounds);
        Self { primitives, bounds }
    }

    pub fn replace(&mut self, primitives: impl Into<Vec<DrawPrimitive>>) {
        self.primitives = primitives.into();
        Self::fill_bounds_for(&self.primitives, &mut self.bounds);
    }

    pub fn fill_bounds_for(primitives: &[DrawPrimitive], bounds: &mut Vec<RectI>) {
        bounds.clear();
        if bounds.capacity() < primitives.len() {
            bounds.reserve(primitives.len());
        }
        bounds.extend(primitives.iter().map(DrawPrimitive::bounds));
    }

    pub fn primitives(&self) -> &[DrawPrimitive] {
        &self.primitives
    }

    pub fn bounds(&self) -> &[RectI] {
        &self.bounds
    }

    pub fn bounds_capacity(&self) -> usize {
        self.bounds.capacity()
    }

    pub fn is_empty(&self) -> bool {
        self.primitives.is_empty()
    }

    pub fn len(&self) -> usize {
        self.primitives.len()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrawConfig {
    pub clip: ClipMode,
    pub blend: BlendMode,
    /// The thickness and rasterization of lines and outlines.
    pub stroke: Stroke,
}

/// How a line or outline is rasterized.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, eidos_core::ParamEnum)]
pub enum LineType {
    #[default]
    /// Aliased: every pixel is fully drawn or not at all (OpenCV `LINE_8`).
    Connected8,
    /// Anti-aliased: edge pixels are blended by their coverage of the stroke.
    AntiAliased,
}

/// The stroke of lines, polylines, polygon and rectangle outlines, and circle
/// outlines.
///
/// Thickness 1 with [`LineType::Connected8`] is the single-pixel line every
/// other mode is measured against. Filled circles and rectangles ignore the
/// stroke; a filled polygon still draws its outline, stroked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stroke {
    /// Width in pixels; 0 draws as 1.
    pub thickness: u32,
    pub line_type: LineType,
}

impl Default for Stroke {
    fn default() -> Self {
        Self {
            thickness: 1,
            line_type: LineType::Connected8,
        }
    }
}

impl Stroke {
    /// The pixel width, at least 1.
    pub(crate) fn width(self) -> u32 {
        self.thickness.max(1)
    }

    /// Whether the stroke is the single-pixel aliased line the original
    /// rasterizers draw.
    pub(crate) fn is_plain(self) -> bool {
        self.width() == 1 && self.line_type == LineType::Connected8
    }

    /// How far a stroke can reach past its geometry, in pixels: bounds
    /// culling grows by this much.
    pub(crate) fn halo(self) -> u32 {
        if self.is_plain() {
            0
        } else {
            self.width().div_ceil(2) + 1
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GrayscaleDrawPolicy {
    #[default]
    RgbaLuma,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ClipMode {
    #[default]
    Clip,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, eidos_core::ParamEnum)]
pub enum BlendMode {
    #[default]
    /// The colour replaces the pixel.
    Replace,
    /// The colour blends over the pixel by its alpha.
    SourceOver,
    /// The colour is added to the pixel, saturating.
    Additive,
}

pub fn grayscale_draw_policy() -> GrayscaleDrawPolicy {
    GrayscaleDrawPolicy::RgbaLuma
}

pub struct DrawArgs<'a> {
    pub frame: &'a mut FrameLease,
    pub primitives: &'a [DrawPrimitive],
}

pub struct PreparedDrawBatchArgs<'a> {
    pub frame: &'a mut FrameLease,
    pub batch: &'a PreparedDrawBatch,
}

pub struct MaskOverlayArgs<'a> {
    pub frame: &'a mut FrameLease,
    pub mask: &'a MaskFrame,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PreparedOverlayWindow {
    pub width: u32,
    pub height: u32,
}

impl PreparedOverlayWindow {
    pub fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    pub fn from_mask(mask: &MaskFrame) -> Self {
        let descriptor = mask.as_frame().descriptor();
        Self {
            width: descriptor.width,
            height: descriptor.height,
        }
    }

    pub fn from_overlay_frame(frame: &OverlayFrame) -> Self {
        let descriptor = frame.as_frame().descriptor();
        Self {
            width: descriptor.width,
            height: descriptor.height,
        }
    }
}

pub struct PreparedMaskOverlayArgs<'a> {
    pub frame: &'a mut FrameLease,
    pub mask: &'a MaskFrame,
    pub window: PreparedOverlayWindow,
}

pub struct ContourDrawArgs<'a> {
    pub frame: &'a mut FrameLease,
    pub contours: &'a Contours,
}

#[cfg(feature = "aruco")]
pub struct DetectionDrawArgs<'a> {
    pub frame: &'a mut FrameLease,
    pub detections: &'a ArucoDetections,
}

pub struct ComponentLabelDrawArgs<'a> {
    pub frame: &'a mut FrameLease,
    pub components: &'a Components,
}

pub struct PoseAxesDrawArgs<'a> {
    pub frame: &'a mut FrameLease,
    pub pose: DevicePose,
    pub calibration: CameraCalibration,
}

pub struct FlowVectorDrawArgs<'a> {
    pub frame: &'a mut FrameLease,
    pub observations: &'a [SparseFlowObservation],
}

pub struct HeatMapDrawArgs<'a> {
    pub frame: &'a mut FrameLease,
    pub heatmap: &'a HeatMapFrame,
}

pub struct LabelMapView<'a> {
    pub labels: &'a [u32],
    pub width: u32,
    pub height: u32,
}

pub struct LabelMapDrawArgs<'a> {
    pub frame: &'a mut FrameLease,
    pub labels: LabelMapView<'a>,
}

pub struct FrameOverlayArgs<'a> {
    pub src: &'a OverlayFrame,
    pub dst: &'a mut FrameLease,
}

pub struct PreparedFrameOverlayArgs<'a> {
    pub src: &'a OverlayFrame,
    pub dst: &'a mut FrameLease,
    pub window: PreparedOverlayWindow,
}

pub struct PrimitiveDrawer {
    pub(crate) config: DrawConfig,
    pub(crate) metrics: eidos_core::CvMetricsState,
}

pub struct MaskOverlay {
    pub(crate) color: Rgba8,
    pub(crate) config: DrawConfig,
    pub(crate) metrics: eidos_core::CvMetricsState,
}

pub struct ContourDrawer {
    pub(crate) color: Rgba8,
    pub(crate) config: DrawConfig,
    pub(crate) metrics: eidos_core::CvMetricsState,
}

#[cfg(feature = "aruco")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TagOverlayStyle {
    /// Quad border colour.
    pub quad_color: Rgba8,
    /// Highlight colour for corner 0 and edge 0 -> 1.
    pub origin_color: Rgba8,
    /// Corner marker and index text colour.
    pub corner_color: Rgba8,
    /// Tag ID text foreground colour.
    pub label_color: Rgba8,
    /// Optional pill background behind tag ID text.
    pub label_bg: Option<Rgba8>,
    /// Draw corner index labels (`0`..`3`) and corner markers.
    pub draw_corner_indices: bool,
    /// Draw `#<id>` label badges on each tag.
    pub draw_tag_ids: bool,
    /// Draw projected 3D X/Y/Z axes when poses and calibration are supplied.
    pub draw_axes: bool,
    /// Bitmap text scale multiplier (1 = 5x7 px, 2 = 10x14 px).
    pub label_scale: u32,
    /// Style of the optional 3D pose axes.
    pub axes: PoseAxesStyle,
}

#[cfg(feature = "aruco")]
impl Default for TagOverlayStyle {
    fn default() -> Self {
        Self {
            quad_color: Rgba8::GREEN,
            origin_color: Rgba8 {
                r: 255,
                g: 165,
                b: 0,
                a: 255,
            },
            corner_color: Rgba8 {
                r: 255,
                g: 255,
                b: 0,
                a: 255,
            },
            label_color: Rgba8 {
                r: 255,
                g: 255,
                b: 255,
                a: 255,
            },
            label_bg: Some(Rgba8 {
                r: 0,
                g: 0,
                b: 0,
                a: 255,
            }),
            draw_corner_indices: true,
            draw_tag_ids: true,
            draw_axes: true,
            label_scale: 2,
            axes: PoseAxesStyle {
                axis_length: 0.08,
                head_len: 5,
                ..PoseAxesStyle::default()
            },
        }
    }
}

#[cfg(feature = "aruco")]
pub struct TagOverlayArgs<'a> {
    pub frame: &'a mut FrameLease,
    pub detections: &'a ArucoDetections,
    pub refined_corners: Option<&'a RefinedCorners>,
    pub poses: Option<&'a TagPoses>,
    pub calibration: Option<CameraCalibration>,
}

#[cfg(feature = "aruco")]
pub struct DetectionDrawer {
    pub(crate) color: Rgba8,
    pub(crate) draw_corner_indices: bool,
    pub(crate) draw_tag_ids: bool,
    pub(crate) label_scale: u32,
    pub(crate) config: DrawConfig,
    pub(crate) metrics: eidos_core::CvMetricsState,
}

#[cfg(feature = "aruco")]
pub struct TagOverlayDrawer {
    pub(crate) style: TagOverlayStyle,
    pub(crate) config: DrawConfig,
    pub(crate) metrics: eidos_core::CvMetricsState,
}

pub struct ComponentLabelDrawer {
    pub(crate) style: ComponentLabelStyle,
    pub(crate) config: DrawConfig,
    pub(crate) metrics: eidos_core::CvMetricsState,
}

pub struct PoseAxesDrawer {
    pub(crate) style: PoseAxesStyle,
    pub(crate) config: DrawConfig,
    pub(crate) metrics: eidos_core::CvMetricsState,
}

pub struct FlowVectorDrawer {
    pub(crate) style: FlowVectorStyle,
    pub(crate) config: DrawConfig,
    pub(crate) metrics: eidos_core::CvMetricsState,
}

pub struct HeatMapDrawer {
    pub(crate) style: HeatMapStyle,
    pub(crate) config: DrawConfig,
    pub(crate) metrics: eidos_core::CvMetricsState,
}

pub struct LabelMapDrawer {
    pub(crate) style: LabelMapStyle,
    pub(crate) config: DrawConfig,
    pub(crate) metrics: eidos_core::CvMetricsState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComponentLabelStyle {
    pub bounds_color: Rgba8,
    pub label_style: TextStyle,
    pub show_area: bool,
}

impl Default for ComponentLabelStyle {
    fn default() -> Self {
        Self {
            bounds_color: Rgba8 {
                r: 0,
                g: 255,
                b: 0,
                a: 255,
            },
            label_style: TextStyle::default(),
            show_area: true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PoseAxesStyle {
    pub axis_length: f64,
    pub head_len: u32,
    pub x_color: Rgba8,
    pub y_color: Rgba8,
    pub z_color: Rgba8,
}

impl Default for PoseAxesStyle {
    fn default() -> Self {
        Self {
            axis_length: 1.0,
            head_len: 4,
            x_color: Rgba8::RED,
            y_color: Rgba8::GREEN,
            z_color: Rgba8::BLUE,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlowVectorStyle {
    pub tracked_color: Rgba8,
    pub rejected_color: Rgba8,
    pub draw_rejected: bool,
    pub scale: f32,
    pub head_len: u32,
}

impl Default for FlowVectorStyle {
    fn default() -> Self {
        Self {
            tracked_color: Rgba8::GREEN,
            rejected_color: Rgba8::RED,
            draw_rejected: false,
            scale: 1.0,
            head_len: 3,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, eidos_core::ParamEnum)]
pub enum HeatMapColorMap {
    #[default]
    /// Cold blue to hot red.
    BlueRed,
    Grayscale,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HeatMapStyle {
    pub color_map: HeatMapColorMap,
    pub min_value: u8,
    pub max_value: u8,
    pub alpha: u8,
}

impl Default for HeatMapStyle {
    fn default() -> Self {
        Self {
            color_map: HeatMapColorMap::default(),
            min_value: 0,
            max_value: 255,
            alpha: 255,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LabelMapStyle {
    pub background: Option<Rgba8>,
    pub alpha: u8,
}

impl Default for LabelMapStyle {
    fn default() -> Self {
        Self {
            background: None,
            alpha: 255,
        }
    }
}

pub struct FrameOverlay {
    pub(crate) config: DrawConfig,
    pub(crate) metrics: eidos_core::CvMetricsState,
}
