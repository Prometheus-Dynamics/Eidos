use crate::{OverlayFrame, PointF, PointI, Quad, RectI, RotatedRect};
use eidos_aruco::ArucoDetections;
use eidos_calibration::{CameraCalibration, DevicePose};
use eidos_contour::Contours;
use eidos_core::{FrameLease, HeatMapFrame, MaskFrame, Rgba8};
use eidos_mask::Components;
use eidos_motion::SparseFlowObservation;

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

trait DrawBoundsExt {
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
pub enum TextRasterStrategy {
    #[default]
    BuiltInBitmap5x7,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextAnchor {
    #[default]
    TopLeft,
    Top,
    TopRight,
    Left,
    Center,
    Right,
    BottomLeft,
    Bottom,
    BottomRight,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextStyle {
    pub color: Rgba8,
    pub background: Option<Rgba8>,
    pub scale: u32,
    pub padding: u32,
    pub raster: TextRasterStrategy,
}

impl Default for TextStyle {
    fn default() -> Self {
        Self {
            color: Rgba8 {
                r: 255,
                g: 255,
                b: 255,
                a: 255,
            },
            background: None,
            scale: 1,
            padding: 0,
            raster: TextRasterStrategy::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TextExtent {
    pub width: u32,
    pub height: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LabelText {
    pub text: String,
    pub position: PointI,
    pub anchor: TextAnchor,
    pub style: TextStyle,
}

#[derive(Clone, Debug, PartialEq)]
pub enum HudValue {
    Text(String),
    I64(i64),
    U64(u64),
    F64 { value: f64, decimals: u8 },
}

#[derive(Clone, Debug, PartialEq)]
pub struct HudItem {
    pub label: String,
    pub value: HudValue,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HudLayout {
    pub origin: PointI,
    pub anchor: TextAnchor,
    pub line_gap: u32,
    pub style: TextStyle,
}

impl Default for HudLayout {
    fn default() -> Self {
        Self {
            origin: PointI { x: 0, y: 0 },
            anchor: TextAnchor::TopLeft,
            line_gap: 2,
            style: TextStyle::default(),
        }
    }
}

impl TextStyle {
    pub fn normalized(self) -> Self {
        Self {
            scale: self.scale.max(1),
            ..self
        }
    }
}

impl LabelText {
    pub fn new(text: impl Into<String>, position: PointI) -> Self {
        Self {
            text: text.into(),
            position,
            anchor: TextAnchor::TopLeft,
            style: TextStyle::default(),
        }
    }

    pub fn extent(&self) -> TextExtent {
        estimate_text_extent(&self.text, self.style)
    }

    pub fn bounds(&self) -> RectI {
        self.anchor.resolve(self.position, self.extent())
    }
}

impl HudValue {
    pub fn display_text(&self) -> String {
        match self {
            Self::Text(value) => value.clone(),
            Self::I64(value) => value.to_string(),
            Self::U64(value) => value.to_string(),
            Self::F64 { value, decimals } => {
                format!("{value:.precision$}", precision = *decimals as usize)
            }
        }
    }
}

impl HudItem {
    pub fn new(label: impl Into<String>, value: HudValue) -> Self {
        Self {
            label: label.into(),
            value,
        }
    }

    pub fn display_text(&self) -> String {
        format!("{}: {}", self.label, self.value.display_text())
    }
}

impl HudLayout {
    pub fn labels_for(&self, items: &[HudItem]) -> Vec<LabelText> {
        let mut labels = Vec::with_capacity(items.len());
        self.labels_for_into(items, &mut labels);
        labels
    }

    pub fn labels_for_into(&self, items: &[HudItem], labels: &mut Vec<LabelText>) {
        labels.clear();
        if labels.capacity() < items.len() {
            labels.reserve(items.len());
        }
        let style = self.style.normalized();
        let line_step = estimate_text_extent("M", style)
            .height
            .saturating_add(self.line_gap) as i32;
        labels.extend(items.iter().enumerate().map(|(index, item)| {
            LabelText {
                text: item.display_text(),
                position: PointI {
                    x: self.origin.x,
                    y: self
                        .origin
                        .y
                        .saturating_add((index as i32).saturating_mul(line_step)),
                },
                anchor: self.anchor,
                style,
            }
        }));
    }
}

impl TextAnchor {
    pub fn resolve(self, position: PointI, extent: TextExtent) -> RectI {
        let width = extent.width as i32;
        let height = extent.height as i32;
        let x = match self {
            Self::TopLeft | Self::Left | Self::BottomLeft => position.x,
            Self::Top | Self::Center | Self::Bottom => position.x - width / 2,
            Self::TopRight | Self::Right | Self::BottomRight => position.x - width,
        };
        let y = match self {
            Self::TopLeft | Self::Top | Self::TopRight => position.y,
            Self::Left | Self::Center | Self::Right => position.y - height / 2,
            Self::BottomLeft | Self::Bottom | Self::BottomRight => position.y - height,
        };
        RectI {
            x,
            y,
            width: extent.width,
            height: extent.height,
        }
    }
}

pub fn estimate_text_extent(text: &str, style: TextStyle) -> TextExtent {
    let style = style.normalized();
    let char_count = text.chars().count() as u32;
    let glyph_width = 5_u32.saturating_mul(style.scale);
    let glyph_gap = style.scale;
    let text_width = if char_count == 0 {
        0
    } else {
        char_count
            .saturating_mul(glyph_width)
            .saturating_add(char_count.saturating_sub(1).saturating_mul(glyph_gap))
    };
    let text_height = 7_u32.saturating_mul(style.scale);
    let pad = style.padding.saturating_mul(2);
    TextExtent {
        width: text_width.saturating_add(pad),
        height: text_height.saturating_add(pad),
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrawConfig {
    pub clip: ClipMode,
    pub blend: BlendMode,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AntiAliasPolicy {
    #[default]
    Deferred,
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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BlendMode {
    #[default]
    Replace,
    SourceOver,
    Additive,
}

pub fn anti_alias_policy() -> AntiAliasPolicy {
    AntiAliasPolicy::Deferred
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

#[derive(Default)]
pub struct PrimitiveDrawer {
    pub(crate) config: DrawConfig,
}

pub struct MaskOverlay {
    pub(crate) color: Rgba8,
    pub(crate) config: DrawConfig,
}

pub struct ContourDrawer {
    pub(crate) color: Rgba8,
    pub(crate) config: DrawConfig,
}

pub struct DetectionDrawer {
    pub(crate) color: Rgba8,
    pub(crate) config: DrawConfig,
}

pub struct ComponentLabelDrawer {
    pub(crate) style: ComponentLabelStyle,
    pub(crate) config: DrawConfig,
}

pub struct PoseAxesDrawer {
    pub(crate) style: PoseAxesStyle,
    pub(crate) config: DrawConfig,
}

pub struct FlowVectorDrawer {
    pub(crate) style: FlowVectorStyle,
    pub(crate) config: DrawConfig,
}

pub struct HeatMapDrawer {
    pub(crate) style: HeatMapStyle,
    pub(crate) config: DrawConfig,
}

pub struct LabelMapDrawer {
    pub(crate) style: LabelMapStyle,
    pub(crate) config: DrawConfig,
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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HeatMapColorMap {
    #[default]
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
}
