//! `draw.overlays` on the GPU (`shaders/draw.wgsl`): frame and mask overlays,
//! heat and label maps per pixel; primitives, contours, detections, component
//! boxes, pose axes and flow vectors painted in the CPU's draw order.
//!
//! Serial drawing keeps its order by painting tile by tile: each primitive is
//! lowered to one or more commands (exactly the pixel writes the CPU op's
//! control flow makes: which spans and points, in which order) and one
//! invocation per tile walks the command list in order, writing only its own
//! pixels, so a later primitive paints over an earlier one as on the CPU.
//! `tests/backend_conformance.rs` holds every op to the eidos-draw op, byte
//! for byte; written, untested on board.
//!
//! A segment whose extent exceeds 2^29 pixels on an axis is refused: the
//! walk's closed form needs it to fit.

use eidos_aruco::ArucoDetections;
use eidos_calibration::{CameraCalibration, DevicePose};
use eidos_contour::Contours;
use eidos_draw::{
    BlendMode, ComponentLabelDrawer, DrawConfig, DrawPrimitive, FlowVectorDrawer, FlowVectorStyle,
    HeatMapColorMap, HeatMapStyle, LabelMapStyle, LineType, PointF, PointI, PoseAxesDrawer,
    PoseAxesStyle, RectI, Rgba8, Stroke,
};
use eidos_frame::PackedChannels;
use eidos_mask::Components;
use eidos_motion::SparseFlowObservation;

use super::GpuDevice;
use super::filter_common::groups;
use super::kernel::{ComputeKernel, Dispatch};

const SOURCE: &str = concat!(
    include_str!("shaders/exact.wgsl"),
    include_str!("shaders/wide.wgsl"),
    include_str!("shaders/draw.wgsl")
);

const DST: usize = 0;
const CANVAS: usize = 1;
const OUT: usize = 2;
const SRC: usize = 3;
const CMDS: usize = 4;

const DECODE: usize = 0;
const ENCODE: usize = 1;
const OVERLAY_FRAME: usize = 2;
const OVERLAY_MASK: usize = 3;
const HEAT_MAP: usize = 4;
const LABEL_MAP: usize = 5;
const PAINT: usize = 6;

const PARAMS_LEN: u64 = 96;
/// A paint invocation's tile side (`TILE` in the shader).
const TILE: usize = 32;
/// Words per command (`RECORD` in the shader).
const RECORD: usize = 24;

const KIND_BOX: u32 = 0;
const KIND_LINE: u32 = 1;
const KIND_CIRCLE: u32 = 2;
const KIND_ELLIPSE: u32 = 3;
const KIND_FILL: u32 = 4;
const KIND_STROKE: u32 = 5;
const KIND_RING: u32 = 6;

/// The largest extent of a walked segment, per axis.
const MAX_SEGMENT: i64 = 1 << 29;

/// The slack the CPU's stroke tests add (`EDGE_EPSILON`).
const EDGE_EPSILON: f32 = 1e-4;

/// The frame a draw op writes.
#[derive(Clone, Copy, Debug)]
pub enum DrawSurface {
    Packed(PackedChannels),
    Luma,
}

/// Tight pixels of a frame of `width` x `height`, in the layout of `surface`.
#[derive(Clone, Copy, Debug)]
pub struct DrawImage<'a> {
    pub surface: DrawSurface,
    pub width: usize,
    pub height: usize,
    pub data: &'a [u8],
}

impl DrawSurface {
    fn bpp(self) -> usize {
        match self {
            Self::Packed(channels) => channels.bytes_per_pixel(),
            Self::Luma => 1,
        }
    }

    /// Bytes per pixel, red offset, blue offset, luma flag.
    fn layout(self) -> [u32; 4] {
        match self {
            Self::Packed(channels) => {
                let (r, b) = channel_offsets(channels);
                [channels.bytes_per_pixel() as u32, r, b, 0]
            }
            Self::Luma => [1, 0, 0, 1],
        }
    }
}

fn channel_offsets(channels: PackedChannels) -> (u32, u32) {
    match channels {
        PackedChannels::Rgb | PackedChannels::Rgba => (0, 2),
        PackedChannels::Bgr | PackedChannels::Bgra => (2, 0),
    }
}

fn blend_code(blend: BlendMode) -> u32 {
    match blend {
        BlendMode::Replace => 0,
        BlendMode::SourceOver => 1,
        BlendMode::Additive => 2,
    }
}

fn color_word(color: Rgba8) -> u32 {
    u32::from_le_bytes([color.r, color.g, color.b, color.a])
}

/// A blend that writes nothing for a transparent color: spans and masks
/// (their pixels are left as they are, unlike a point's write of alpha 255).
fn transparent_noop(color: Rgba8, blend: BlendMode) -> bool {
    color.a == 0 && !matches!(blend, BlendMode::Replace)
}

#[derive(Clone, Copy)]
struct Params {
    size: [u32; 4],
    dst: [u32; 4],
    src: [u32; 4],
    op: [u32; 4],
    extra: [u32; 4],
}

impl Params {
    fn bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(PARAMS_LEN as usize);
        for v in [self.size, self.dst, self.src, self.op, self.extra]
            .iter()
            .flatten()
        {
            out.extend(v.to_le_bytes());
        }
        // exact_zero and the padding of the last vector.
        out.extend([0u8; 16]);
        out
    }
}

/// The draw ops with their buffers, kept across calls.
pub struct GpuDraw {
    kernel: ComputeKernel,
}

/// Lowers primitives to commands (`shaders/draw.wgsl`), following the CPU's
/// control flow for one destination.
struct Commands {
    surface: DrawSurface,
    width: i64,
    height: i64,
    config: DrawConfig,
    records: Vec<u32>,
    edges: Vec<u32>,
    count: usize,
}

fn stroke_width(stroke: Stroke) -> u32 {
    stroke.thickness.max(1)
}

fn stroke_is_plain(stroke: Stroke) -> bool {
    stroke_width(stroke) == 1 && stroke.line_type == LineType::Connected8
}

fn round_point(point: PointF) -> PointI {
    PointI {
        x: point.x.round() as i32,
        y: point.y.round() as i32,
    }
}

impl Commands {
    fn new(surface: DrawSurface, width: usize, height: usize, config: DrawConfig) -> Self {
        Self {
            surface,
            width: width as i64,
            height: height as i64,
            config,
            records: Vec::new(),
            edges: Vec::new(),
            count: 0,
        }
    }

    fn is_luma(&self) -> bool {
        matches!(self.surface, DrawSurface::Luma)
    }

    fn plain(&self) -> bool {
        stroke_is_plain(self.config.stroke)
    }

    /// Adds a command whose box is `[x0, y0, x1, y1]` (inclusive), clipped to
    /// the frame; nothing when the box misses the frame.
    fn push(&mut self, kind: u32, blend: u32, color: Rgba8, area: [i64; 4], args: &[u32]) {
        let x0 = area[0].max(0);
        let y0 = area[1].max(0);
        let x1 = area[2].min(self.width - 1);
        let y1 = area[3].min(self.height - 1);
        if x0 > x1 || y0 > y1 {
            return;
        }
        let mut record = [0u32; RECORD];
        record[0] = kind;
        record[1] = blend;
        record[2] = color_word(color);
        record[3] = x0 as u32;
        record[4] = y0 as u32;
        record[5] = x1 as u32;
        record[6] = y1 as u32;
        record[7..7 + args.len()].copy_from_slice(args);
        self.records.extend_from_slice(&record);
        self.count += 1;
    }

    fn blend(&self) -> u32 {
        blend_code(self.config.blend)
    }

    /// One pixel write (the CPU's `draw_point`), or a rectangle of them.
    fn points_box(&mut self, x0: i64, y0: i64, x1: i64, y1: i64, color: Rgba8) {
        self.push(KIND_BOX, self.blend(), color, [x0, y0, x1, y1], &[]);
    }

    fn point(&mut self, point: PointI, color: Rgba8) {
        let (x, y) = (i64::from(point.x), i64::from(point.y));
        self.points_box(x, y, x, y, color);
    }

    /// A row span or a filled rectangle (the CPU's `write_span`).
    fn span_box(&mut self, x0: i64, y0: i64, x1: i64, y1: i64, color: Rgba8) {
        if !transparent_noop(color, self.config.blend) {
            self.points_box(x0, y0, x1, y1, color);
        }
    }

    fn walk(&mut self, start: PointI, end: PointI, color: Rgba8) -> Result<(), String> {
        let dx = i64::from(end.x) - i64::from(start.x);
        let dy = i64::from(end.y) - i64::from(start.y);
        if dx.abs() >= MAX_SEGMENT || dy.abs() >= MAX_SEGMENT {
            return Err("draw: a segment's extent exceeds 2^29 pixels".to_string());
        }
        let area = [
            i64::from(start.x.min(end.x)),
            i64::from(start.y.min(end.y)),
            i64::from(start.x.max(end.x)),
            i64::from(start.y.max(end.y)),
        ];
        self.push(
            KIND_LINE,
            self.blend(),
            color,
            area,
            &[start.x as u32, start.y as u32, end.x as u32, end.y as u32],
        );
        Ok(())
    }

    /// The CPU's `draw_line` or `draw_luma_line`.
    fn line(&mut self, start: PointI, end: PointI, color: Rgba8) -> Result<(), String> {
        if !self.plain() {
            self.stroke_segment(start, end, color);
            return Ok(());
        }
        if !self.is_luma() && start.y == end.y {
            let (x0, x1) = (start.x.min(end.x), start.x.max(end.x));
            let y = i64::from(start.y);
            self.span_box(i64::from(x0), y, i64::from(x1), y, color);
            return Ok(());
        }
        self.walk(start, end, color)
    }

    /// `draw_stroke_segment`: the CPU's walk constants, computed as it does.
    fn stroke_segment(&mut self, start: PointI, end: PointI, color: Rgba8) {
        let stroke = self.config.stroke;
        let width = stroke_width(stroke);
        let (reach, cover, aa) = match stroke.line_type {
            LineType::Connected8 => (width.div_ceil(2) as f32, 0.0, false),
            LineType::AntiAliased => {
                let half = width as f32 / 2.0;
                (half + 0.5, half + 0.5, true)
            }
        };
        let ext = reach.ceil() as i64 + 1;
        let (dx, dy) = (
            i64::from(end.x) - i64::from(start.x),
            i64::from(end.y) - i64::from(start.y),
        );
        let x_major = dx.abs() >= dy.abs();
        let (major_start, minor_start, major_end, minor_end, major_size, minor_size) = if x_major {
            (start.x, start.y, end.x, end.y, self.width, self.height)
        } else {
            (start.y, start.x, end.y, end.x, self.height, self.width)
        };
        let major_span = (i64::from(major_end) - i64::from(major_start)).abs();
        let length = (dx as f32 * dx as f32 + dy as f32 * dy as f32).sqrt();
        let slope = if major_span > 0 {
            (minor_end as f32 - minor_start as f32) / (major_end as f32 - major_start as f32)
        } else {
            0.0
        };
        let half_band = if major_span > 0 {
            reach * length / major_span as f32 + 1.0
        } else {
            ext as f32
        };
        let lo = (i64::from(major_start.min(major_end)) - ext).max(0);
        let hi = (i64::from(major_start.max(major_end)) + ext).min(major_size - 1);
        // A box that holds the band at every column: the band's centre stays
        // within `ext` of the minor span past the segment's ends.
        let margin = half_band.ceil() as i64 + ext + 2;
        let minor_lo = (i64::from(minor_start.min(minor_end)) - margin).max(0);
        let minor_hi = (i64::from(minor_start.max(minor_end)) + margin).min(minor_size - 1);
        let (fdx, fdy) = (end.x as f32 - start.x as f32, end.y as f32 - start.y as f32);
        let area = if x_major {
            [lo, minor_lo, hi, minor_hi]
        } else {
            [minor_lo, lo, minor_hi, hi]
        };
        let flags = u32::from(x_major) | (u32::from(aa) << 1);
        self.push(
            KIND_STROKE,
            self.blend(),
            color,
            area,
            &[
                flags,
                lo as u32,
                hi as u32,
                (major_start as f32).to_bits(),
                (minor_start as f32).to_bits(),
                slope.to_bits(),
                half_band.to_bits(),
                (reach + EDGE_EPSILON).to_bits(),
                fdx.to_bits(),
                fdy.to_bits(),
                (fdx * fdx + fdy * fdy).to_bits(),
                (start.x as f32).to_bits(),
                (start.y as f32).to_bits(),
                f32::to_bits(cover),
            ],
        );
    }

    /// `draw_stroke_ring`.
    fn stroke_ring(&mut self, center: PointI, radius: u32, color: Rgba8) {
        let stroke = self.config.stroke;
        let width = stroke_width(stroke);
        let radius = radius as f32;
        let (half, aa) = match stroke.line_type {
            LineType::Connected8 => (width.div_ceil(2) as f32, false),
            LineType::AntiAliased => (width as f32 / 2.0, true),
        };
        let reach = radius + half + 0.5;
        let c = reach.ceil() as i64;
        let area = [
            i64::from(center.x) - c,
            i64::from(center.y) - c,
            i64::from(center.x) + c,
            i64::from(center.y) + c,
        ];
        self.push(
            KIND_RING,
            self.blend(),
            color,
            area,
            &[
                u32::from(aa),
                (center.x as f32).to_bits(),
                (center.y as f32).to_bits(),
                radius.to_bits(),
                (half + EDGE_EPSILON).to_bits(),
                (half + 0.5).to_bits(),
            ],
        );
    }

    fn polyline(&mut self, points: &[PointI], closed: bool, color: Rgba8) -> Result<(), String> {
        if points.len() < 2 {
            return Ok(());
        }
        for segment in points.windows(2) {
            self.line(segment[0], segment[1], color)?;
        }
        if closed {
            self.line(points[points.len() - 1], points[0], color)?;
        }
        Ok(())
    }

    /// `draw_arrow`: the head's two wings from the CPU's f32 geometry.
    fn arrow(
        &mut self,
        start: PointI,
        end: PointI,
        color: Rgba8,
        head_len: u32,
    ) -> Result<(), String> {
        self.line(start, end, color)?;
        if head_len == 0 || start == end {
            return Ok(());
        }
        let dx = (end.x - start.x) as f32;
        let dy = (end.y - start.y) as f32;
        let len = (dx * dx + dy * dy).sqrt();
        if len <= f32::EPSILON {
            return Ok(());
        }
        let ux = dx / len;
        let uy = dy / len;
        let px = -uy;
        let py = ux;
        let head = head_len as f32;
        let wing = head * 0.5;
        let base_x = end.x as f32 - ux * head;
        let base_y = end.y as f32 - uy * head;
        let left = PointI {
            x: (base_x + px * wing).round() as i32,
            y: (base_y + py * wing).round() as i32,
        };
        let right = PointI {
            x: (base_x - px * wing).round() as i32,
            y: (base_y - py * wing).round() as i32,
        };
        self.line(end, left, color)?;
        self.line(end, right, color)
    }

    fn circle(&mut self, center: PointI, radius: u32, color: Rgba8, filled: bool) {
        if !filled && !self.plain() {
            self.stroke_ring(center, radius, color);
            return;
        }
        let r = radius as i32;
        let area = [
            i64::from(center.x) - i64::from(r),
            i64::from(center.y) - i64::from(r),
            i64::from(center.x) + i64::from(r),
            i64::from(center.y) + i64::from(r),
        ];
        self.push(
            KIND_CIRCLE,
            self.blend(),
            color,
            area,
            &[
                center.x as u32,
                center.y as u32,
                r as u32,
                u32::from(filled),
            ],
        );
    }

    fn ellipse(&mut self, center: PointI, radii: (u32, u32), color: Rgba8, filled: bool) {
        let (radius_x, radius_y) = radii;
        if radius_x == 0 || radius_y == 0 {
            return;
        }
        let (rx, ry) = (radius_x as i32, radius_y as i32);
        let rx2 = rx.wrapping_mul(rx) as f32;
        let ry2 = ry.wrapping_mul(ry) as f32;
        let area = [
            i64::from(center.x) - i64::from(rx),
            i64::from(center.y) - i64::from(ry),
            i64::from(center.x) + i64::from(rx),
            i64::from(center.y) + i64::from(ry),
        ];
        self.push(
            KIND_ELLIPSE,
            self.blend(),
            color,
            area,
            &[
                center.x as u32,
                center.y as u32,
                u32::from(filled),
                rx2.to_bits(),
                ry2.to_bits(),
            ],
        );
    }

    /// `fill_polygon`: the edges the CPU's scan reads (horizontal ones never
    /// cross), appended after the records.
    fn fill(&mut self, points: &[PointI], color: Rgba8) {
        let Some(min_y) = points.iter().map(|p| p.y).min() else {
            return;
        };
        let max_y = points.iter().map(|p| p.y).max().unwrap_or(min_y);
        let min_x = points.iter().map(|p| p.x).min().unwrap_or(0);
        let max_x = points.iter().map(|p| p.x).max().unwrap_or(0);
        let offset = self.edges.len() as u32;
        let mut edges = 0u32;
        for index in 0..points.len() {
            let a = points[index];
            let b = points[(index + 1) % points.len()];
            if a.y == b.y {
                continue;
            }
            edges += 1;
            self.edges.push((a.x as f32).to_bits());
            self.edges.push((a.y as f32).to_bits());
            self.edges.push((b.y as f32).to_bits());
            self.edges.push(((b.x - a.x) as f32).to_bits());
        }
        // Crossings lie within the points' columns, up to rounding of the
        // interpolation: a pixel past them by one is tested and left unset.
        self.push(
            KIND_FILL,
            self.blend(),
            color,
            [
                i64::from(min_x) - 1,
                i64::from(min_y),
                i64::from(max_x) + 1,
                i64::from(max_y),
            ],
            &[offset, edges],
        );
    }

    fn rect(&mut self, rect: RectI, color: Rgba8, filled: bool) -> Result<(), String> {
        if rect.width == 0 || rect.height == 0 {
            return Ok(());
        }
        let x0 = rect.x;
        let y0 = rect.y;
        let x1 = rect.x.saturating_add(rect.width as i32).saturating_sub(1);
        let y1 = rect.y.saturating_add(rect.height as i32).saturating_sub(1);
        if filled {
            self.span_box(
                i64::from(x0),
                i64::from(y0),
                i64::from(x1),
                i64::from(y1),
                color,
            );
            return Ok(());
        }
        if !self.plain() {
            let corners = [
                PointI { x: x0, y: y0 },
                PointI { x: x1, y: y0 },
                PointI { x: x1, y: y1 },
                PointI { x: x0, y: y1 },
            ];
            return self.polyline(&corners, true, color);
        }
        let (fx0, fy0, fx1, fy1) = (i64::from(x0), i64::from(y0), i64::from(x1), i64::from(y1));
        self.points_box(fx0, fy0, fx1, fy0, color);
        if y1 != y0 {
            self.points_box(fx0, fy1, fx1, fy1, color);
        }
        let (inner_lo, inner_hi) = (fy0 + 1, fy1 - 1);
        self.points_box(fx0, inner_lo, fx0, inner_hi, color);
        if x1 != x0 {
            self.points_box(fx1, inner_lo, fx1, inner_hi, color);
        }
        Ok(())
    }

    /// The luma rectangle outline of [`DrawPrimitive::Rect`]: a closed
    /// polyline, whose corners blend twice.
    fn luma_rect_primitive(&mut self, rect: RectI, color: Rgba8) -> Result<(), String> {
        if rect.width == 0 || rect.height == 0 {
            return Ok(());
        }
        let x0 = rect.x;
        let y0 = rect.y;
        let x1 = rect.x.saturating_add(rect.width as i32).saturating_sub(1);
        let y1 = rect.y.saturating_add(rect.height as i32).saturating_sub(1);
        self.polyline(
            &[
                PointI { x: x0, y: y0 },
                PointI { x: x1, y: y0 },
                PointI { x: x1, y: y1 },
                PointI { x: x0, y: y1 },
            ],
            true,
            color,
        )
    }

    /// The component boxes' luma outline, drawn without blending a corner
    /// twice.
    fn luma_rect_adapter(&mut self, rect: RectI, color: Rgba8) -> Result<(), String> {
        if rect.width == 0 || rect.height == 0 {
            return Ok(());
        }
        let x0 = rect.x;
        let y0 = rect.y;
        let x1 = rect.x.saturating_add(rect.width as i32).saturating_sub(1);
        let y1 = rect.y.saturating_add(rect.height as i32).saturating_sub(1);
        self.line(PointI { x: x0, y: y0 }, PointI { x: x1, y: y0 }, color)?;
        if y1 != y0 {
            self.line(PointI { x: x0, y: y1 }, PointI { x: x1, y: y1 }, color)?;
        }
        if y1 > y0.saturating_add(1) {
            let (top, bottom) = (y0.saturating_add(1), y1.saturating_sub(1));
            self.line(PointI { x: x0, y: top }, PointI { x: x0, y: bottom }, color)?;
            if x1 != x0 {
                self.line(PointI { x: x1, y: top }, PointI { x: x1, y: bottom }, color)?;
            }
        }
        Ok(())
    }

    fn polygon(&mut self, points: &[PointI], color: Rgba8, filled: bool) -> Result<(), String> {
        if points.len() < 2 {
            return Ok(());
        }
        if filled && points.len() >= 3 {
            self.fill(points, color);
        }
        self.polyline(points, true, color)
    }

    fn primitive(&mut self, primitive: &DrawPrimitive) -> Result<(), String> {
        if self.is_luma() {
            self.luma_primitive(primitive)
        } else {
            self.packed_primitive(primitive)
        }
    }

    fn packed_primitive(&mut self, primitive: &DrawPrimitive) -> Result<(), String> {
        match primitive {
            DrawPrimitive::Point { point, color } => self.point(*point, *color),
            DrawPrimitive::Line { start, end, color } => self.line(*start, *end, *color)?,
            DrawPrimitive::Arrow {
                start,
                end,
                color,
                head_len,
            } => self.arrow(*start, *end, *color, *head_len)?,
            DrawPrimitive::Vector {
                start,
                dx,
                dy,
                color,
                head_len,
            } => self.arrow(
                *start,
                PointI {
                    x: start.x.saturating_add(*dx),
                    y: start.y.saturating_add(*dy),
                },
                *color,
                *head_len,
            )?,
            DrawPrimitive::Rect {
                rect,
                color,
                filled,
            } => self.rect(*rect, *color, *filled)?,
            DrawPrimitive::Circle {
                center,
                radius,
                color,
                filled,
            } => self.circle(*center, *radius, *color, *filled),
            DrawPrimitive::Ellipse {
                center,
                radius_x,
                radius_y,
                color,
                filled,
            } => self.ellipse(*center, (*radius_x, *radius_y), *color, *filled),
            DrawPrimitive::Crosshair { center, arm, color } => {
                let arm = *arm as i32;
                self.line(
                    PointI {
                        x: center.x - arm,
                        y: center.y,
                    },
                    PointI {
                        x: center.x + arm,
                        y: center.y,
                    },
                    *color,
                )?;
                self.line(
                    PointI {
                        x: center.x,
                        y: center.y - arm,
                    },
                    PointI {
                        x: center.x,
                        y: center.y + arm,
                    },
                    *color,
                )?;
            }
            DrawPrimitive::Keypoint {
                point,
                radius,
                color,
            } => {
                self.circle(*point, *radius, *color, false);
                let arm = *radius as i32;
                self.line(
                    PointI {
                        x: point.x.saturating_sub(arm),
                        y: point.y,
                    },
                    PointI {
                        x: point.x.saturating_add(arm),
                        y: point.y,
                    },
                    *color,
                )?;
                self.line(
                    PointI {
                        x: point.x,
                        y: point.y.saturating_sub(arm),
                    },
                    PointI {
                        x: point.x,
                        y: point.y.saturating_add(arm),
                    },
                    *color,
                )?;
            }
            DrawPrimitive::Track {
                previous,
                current,
                color,
                head_len,
            } => self.arrow(*previous, *current, *color, *head_len)?,
            DrawPrimitive::Frustum { corners, color } => {
                for (a, b) in FRUSTUM_EDGES {
                    self.line(corners[a], corners[b], *color)?;
                }
            }
            DrawPrimitive::Points { points, color } => {
                for point in points {
                    self.point(*point, *color);
                }
            }
            DrawPrimitive::Polyline {
                points,
                closed,
                color,
            } => self.polyline(points, *closed, *color)?,
            DrawPrimitive::Polygon {
                points,
                color,
                filled,
            } => self.polygon(points, *color, *filled)?,
            DrawPrimitive::Quad {
                quad,
                color,
                filled,
            } => {
                let points = quad.corners.map(round_point);
                self.polygon(&points, *color, *filled)?;
            }
            DrawPrimitive::RotatedRect {
                rect,
                color,
                filled,
            } => {
                let points = rect.corners().map(round_point);
                self.polygon(&points, *color, *filled)?;
            }
        }
        Ok(())
    }

    fn luma_primitive(&mut self, primitive: &DrawPrimitive) -> Result<(), String> {
        match primitive {
            DrawPrimitive::Point { point, color } => self.point(*point, *color),
            DrawPrimitive::Line { start, end, color }
            | DrawPrimitive::Arrow {
                start, end, color, ..
            } => self.line(*start, *end, *color)?,
            DrawPrimitive::Vector {
                start,
                dx,
                dy,
                color,
                ..
            } => self.line(
                *start,
                PointI {
                    x: start.x.saturating_add(*dx),
                    y: start.y.saturating_add(*dy),
                },
                *color,
            )?,
            DrawPrimitive::Rect { rect, color, .. } => self.luma_rect_primitive(*rect, *color)?,
            DrawPrimitive::Circle {
                center,
                radius,
                color,
                ..
            } => self.circle(*center, *radius, *color, false),
            DrawPrimitive::Ellipse { .. } => {}
            DrawPrimitive::Crosshair { center, arm, color } => {
                let arm = *arm as i32;
                self.line(
                    PointI {
                        x: center.x.saturating_sub(arm),
                        y: center.y,
                    },
                    PointI {
                        x: center.x.saturating_add(arm),
                        y: center.y,
                    },
                    *color,
                )?;
                self.line(
                    PointI {
                        x: center.x,
                        y: center.y.saturating_sub(arm),
                    },
                    PointI {
                        x: center.x,
                        y: center.y.saturating_add(arm),
                    },
                    *color,
                )?;
            }
            DrawPrimitive::Keypoint {
                point,
                radius,
                color,
            } => {
                let arm = *radius as i32;
                self.point(*point, *color);
                self.point(
                    PointI {
                        x: point.x.saturating_sub(arm),
                        y: point.y,
                    },
                    *color,
                );
                self.point(
                    PointI {
                        x: point.x.saturating_add(arm),
                        y: point.y,
                    },
                    *color,
                );
                self.point(
                    PointI {
                        x: point.x,
                        y: point.y.saturating_sub(arm),
                    },
                    *color,
                );
                self.point(
                    PointI {
                        x: point.x,
                        y: point.y.saturating_add(arm),
                    },
                    *color,
                );
            }
            DrawPrimitive::Track {
                previous,
                current,
                color,
                ..
            } => self.line(*previous, *current, *color)?,
            DrawPrimitive::Frustum { corners, color } => {
                for (a, b) in FRUSTUM_EDGES {
                    self.line(corners[a], corners[b], *color)?;
                }
            }
            DrawPrimitive::Points { points, color } => {
                for point in points {
                    self.point(*point, *color);
                }
            }
            DrawPrimitive::Polyline {
                points,
                closed,
                color,
            } => self.polyline(points, *closed, *color)?,
            DrawPrimitive::Polygon { points, color, .. } => self.polyline(points, true, *color)?,
            DrawPrimitive::Quad { quad, color, .. } => {
                let points = quad.corners.map(round_point);
                self.polyline(&points, true, *color)?;
            }
            DrawPrimitive::RotatedRect { rect, color, .. } => {
                let points = rect.corners().map(round_point);
                self.polyline(&points, true, *color)?;
            }
        }
        Ok(())
    }
}

const FRUSTUM_EDGES: [(usize, usize); 12] = [
    (0, 1),
    (1, 2),
    (2, 3),
    (3, 0),
    (4, 5),
    (5, 6),
    (6, 7),
    (7, 4),
    (0, 4),
    (1, 5),
    (2, 6),
    (3, 7),
];

fn require_len(what: &str, got: usize, want: usize) -> Result<(), String> {
    if got == want {
        Ok(())
    } else {
        Err(format!("draw: {what} holds {got} bytes, not {want}"))
    }
}

impl GpuDraw {
    pub fn new(gpu: &GpuDevice) -> Result<Self, String> {
        Ok(Self {
            kernel: ComputeKernel::new(
                gpu,
                "eidos.draw.overlays",
                SOURCE,
                &[
                    ("decode_dst", &[DST, CANVAS]),
                    ("encode_out", &[CANVAS, OUT]),
                    ("overlay_frame", &[CANVAS, SRC]),
                    ("overlay_mask", &[CANVAS, SRC]),
                    ("heat_map", &[CANVAS, SRC]),
                    ("label_map", &[CANVAS, SRC]),
                    ("paint", &[CANVAS, CMDS]),
                ],
                PARAMS_LEN,
                5,
            )?,
        })
    }

    /// Runs one pass over the decoded canvas (`pass`, if any) and encodes it.
    fn run(
        &mut self,
        gpu: &GpuDevice,
        dst: DrawImage<'_>,
        mut params: Params,
        pass: Option<Dispatch>,
    ) -> Result<Vec<u8>, String> {
        let bytes = dst.width * dst.height * dst.surface.bpp();
        require_len("the frame", dst.data.len(), bytes)?;
        if bytes == 0 {
            return Ok(Vec::new());
        }
        let n = dst.width * dst.height;
        params.size[0] = dst.width as u32;
        params.size[1] = dst.height as u32;
        params.dst = dst.surface.layout();
        self.kernel.write(gpu, DST, dst.data)?;
        self.kernel.reserve(gpu, CANVAS, 4 * n as u64)?;
        let words = bytes.div_ceil(4);
        self.kernel.reserve(gpu, OUT, 4 * words as u64)?;
        let mut dispatches = vec![Dispatch {
            entry: DECODE,
            groups: groups(n, 256),
        }];
        if let Some(pass) = pass {
            dispatches.push(pass);
        }
        dispatches.push(Dispatch {
            entry: ENCODE,
            groups: groups(words, 256),
        });
        let mut read = self
            .kernel
            .run(gpu, &params.bytes(), &dispatches, &[(OUT, bytes)])?;
        Ok(read.remove(0))
    }

    fn base_params(blend: BlendMode) -> Params {
        Params {
            size: [0; 4],
            dst: [0; 4],
            src: [0; 4],
            op: [blend_code(blend), 0, 0, 0],
            extra: [0; 4],
        }
    }

    /// `FrameOverlay`: `src` (tight, its layout) over `dst`.
    pub fn overlay_frame(
        &mut self,
        gpu: &GpuDevice,
        src: (PackedChannels, &[u8]),
        dst: (PackedChannels, &[u8]),
        width: usize,
        height: usize,
        blend: BlendMode,
    ) -> Result<Vec<u8>, String> {
        let n = width * height;
        let (src_channels, src_bytes) = src;
        require_len(
            "the overlay",
            src_bytes.len(),
            n * src_channels.bytes_per_pixel(),
        )?;
        let (r, b) = channel_offsets(src_channels);
        let mut params = Self::base_params(blend);
        params.src = [
            src_channels.bytes_per_pixel() as u32,
            r,
            b,
            if src_channels.bytes_per_pixel() == 4 {
                3
            } else {
                u32::MAX
            },
        ];
        if n > 0 {
            self.kernel.write(gpu, SRC, src_bytes)?;
        }
        self.run(
            gpu,
            DrawImage {
                surface: DrawSurface::Packed(dst.0),
                width,
                height,
                data: dst.1,
            },
            params,
            Some(Dispatch {
                entry: OVERLAY_FRAME,
                groups: groups(n, 256),
            }),
        )
    }

    /// `MaskOverlay`: `color` over the pixels whose `mask` byte is not zero.
    #[allow(clippy::too_many_arguments)]
    pub fn overlay_mask(
        &mut self,
        gpu: &GpuDevice,
        mask: &[u8],
        dst: (PackedChannels, &[u8]),
        width: usize,
        height: usize,
        color: Rgba8,
        blend: BlendMode,
    ) -> Result<Vec<u8>, String> {
        let n = width * height;
        require_len("the mask", mask.len(), n)?;
        let image = DrawImage {
            surface: DrawSurface::Packed(dst.0),
            width,
            height,
            data: dst.1,
        };
        let mut params = Self::base_params(blend);
        params.op[1] = color_word(color);
        if transparent_noop(color, blend) {
            return self.run(gpu, image, params, None);
        }
        if n > 0 {
            self.kernel.write(gpu, SRC, mask)?;
        }
        self.run(
            gpu,
            image,
            params,
            Some(Dispatch {
                entry: OVERLAY_MASK,
                groups: groups(n, 256),
            }),
        )
    }

    /// `HeatMapDrawer`: `heat` colorized over `dst`. The CPU's normalization
    /// divides by `max - min`, so a style with `min_value` 255 is refused
    /// (the CPU panics dividing by zero).
    #[allow(clippy::too_many_arguments)]
    pub fn heat_map(
        &mut self,
        gpu: &GpuDevice,
        heat: &[u8],
        dst: (PackedChannels, &[u8]),
        width: usize,
        height: usize,
        style: HeatMapStyle,
        blend: BlendMode,
    ) -> Result<Vec<u8>, String> {
        let n = width * height;
        require_len("the heat map", heat.len(), n)?;
        let divisor = style
            .max_value
            .max(style.min_value.saturating_add(1))
            .saturating_sub(style.min_value);
        if divisor == 0 {
            return Err("draw: the heat style's value range is empty".to_string());
        }
        let map = u32::from(matches!(style.color_map, HeatMapColorMap::Grayscale));
        let mut params = Self::base_params(blend);
        params.extra = [
            u32::from(style.min_value),
            u32::from(divisor),
            map,
            u32::from(style.alpha),
        ];
        if n > 0 {
            self.kernel.write(gpu, SRC, heat)?;
        }
        self.run(
            gpu,
            DrawImage {
                surface: DrawSurface::Packed(dst.0),
                width,
                height,
                data: dst.1,
            },
            params,
            Some(Dispatch {
                entry: HEAT_MAP,
                groups: groups(n, 256),
            }),
        )
    }

    /// `LabelMapDrawer`: each label hashed to its color over `dst`.
    #[allow(clippy::too_many_arguments)]
    pub fn label_map(
        &mut self,
        gpu: &GpuDevice,
        labels: &[u32],
        dst: (PackedChannels, &[u8]),
        width: usize,
        height: usize,
        style: LabelMapStyle,
        blend: BlendMode,
    ) -> Result<Vec<u8>, String> {
        let n = width * height;
        if labels.len() < n {
            return Err(format!("draw: {} labels, not {n}", labels.len()));
        }
        let mut params = Self::base_params(blend);
        params.extra = [
            u32::from(style.background.is_some()),
            style.background.map_or(0, color_word),
            u32::from(style.alpha),
            0,
        ];
        if n > 0 {
            let bytes: Vec<u8> = labels[..n].iter().flat_map(|l| l.to_le_bytes()).collect();
            self.kernel.write(gpu, SRC, &bytes)?;
        }
        self.run(
            gpu,
            DrawImage {
                surface: DrawSurface::Packed(dst.0),
                width,
                height,
                data: dst.1,
            },
            params,
            Some(Dispatch {
                entry: LABEL_MAP,
                groups: groups(n, 256),
            }),
        )
    }

    /// Paints `commands` over `dst`.
    fn paint(
        &mut self,
        gpu: &GpuDevice,
        dst: DrawImage<'_>,
        commands: Commands,
    ) -> Result<Vec<u8>, String> {
        let Commands {
            records,
            edges,
            count,
            ..
        } = commands;
        let tiles_x = dst.width.div_ceil(TILE);
        let tiles_y = dst.height.div_ceil(TILE);
        let mut params = Self::base_params(BlendMode::Replace);
        params.op[2] = count as u32;
        params.size[2] = tiles_x as u32;
        params.size[3] = tiles_y as u32;
        let pass = if count == 0 {
            None
        } else {
            let mut words = records;
            words.extend_from_slice(&edges);
            let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
            self.kernel.write(gpu, CMDS, &bytes)?;
            Some(Dispatch {
                entry: PAINT,
                groups: (tiles_x * tiles_y).max(1) as u32,
            })
        };
        self.run(gpu, dst, params, pass)
    }

    /// `PrimitiveDrawer`: `primitives` in order. A primitive with no pixels
    /// in the frame adds no command, so the prepared-batch route's culling
    /// by bounds has nothing left to skip.
    pub fn primitives(
        &mut self,
        gpu: &GpuDevice,
        dst: DrawImage<'_>,
        primitives: &[DrawPrimitive],
        config: DrawConfig,
    ) -> Result<Vec<u8>, String> {
        let mut commands = Commands::new(dst.surface, dst.width, dst.height, config);
        for primitive in primitives {
            commands.primitive(primitive)?;
        }
        self.paint(gpu, dst, commands)
    }

    /// `ContourDrawer`: each contour's segments, open, in `color`.
    pub fn contours(
        &mut self,
        gpu: &GpuDevice,
        dst: DrawImage<'_>,
        contours: &Contours,
        color: Rgba8,
        config: DrawConfig,
    ) -> Result<Vec<u8>, String> {
        let mut commands = Commands::new(dst.surface, dst.width, dst.height, config);
        for contour in &contours.items {
            for segment in contour.points.windows(2) {
                commands.line(segment[0], segment[1], color)?;
            }
        }
        self.paint(gpu, dst, commands)
    }

    /// `DetectionDrawer`: each detection's quad, its four edges in `color`.
    pub fn detections(
        &mut self,
        gpu: &GpuDevice,
        dst: DrawImage<'_>,
        detections: &ArucoDetections,
        color: Rgba8,
        config: DrawConfig,
    ) -> Result<Vec<u8>, String> {
        let mut commands = Commands::new(dst.surface, dst.width, dst.height, config);
        for detection in &detections.items {
            let corners = detection.quad.corners;
            for index in 0..4 {
                commands.line(corners[index], corners[(index + 1) & 3], color)?;
            }
        }
        self.paint(gpu, dst, commands)
    }

    /// `ComponentLabelDrawer`: each component's box (the label texts are
    /// host data the caller takes from the drawer).
    pub fn component_labels(
        &mut self,
        gpu: &GpuDevice,
        dst: DrawImage<'_>,
        drawer: &ComponentLabelDrawer,
        components: &Components,
        config: DrawConfig,
    ) -> Result<Vec<u8>, String> {
        let mut commands = Commands::new(dst.surface, dst.width, dst.height, config);
        for primitive in drawer.component_primitives(components) {
            let DrawPrimitive::Rect { rect, color, .. } = primitive else {
                continue;
            };
            if commands.is_luma() {
                commands.luma_rect_adapter(rect, color)?;
            } else {
                commands.rect(rect, color, false)?;
            }
        }
        self.paint(gpu, dst, commands)
    }

    /// `PoseAxesDrawer`: the axes as the drawer projects them.
    pub fn pose_axes(
        &mut self,
        gpu: &GpuDevice,
        dst: DrawImage<'_>,
        pose: DevicePose,
        calibration: CameraCalibration,
        style: PoseAxesStyle,
        config: DrawConfig,
    ) -> Result<Vec<u8>, String> {
        let drawer = PoseAxesDrawer::new(style, config);
        self.primitives(gpu, dst, &drawer.axes_primitives(pose, calibration), config)
    }

    /// `FlowVectorDrawer`: the observations' arrows as the drawer builds them.
    pub fn flow_vectors(
        &mut self,
        gpu: &GpuDevice,
        dst: DrawImage<'_>,
        observations: &[SparseFlowObservation],
        style: FlowVectorStyle,
        config: DrawConfig,
    ) -> Result<Vec<u8>, String> {
        let drawer = FlowVectorDrawer::new(style, config);
        self.primitives(
            gpu,
            dst,
            &drawer.observation_primitives(observations),
            config,
        )
    }
}
