use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PointI {
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PointF {
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Size {
    pub width: u32,
    pub height: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RectI {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RectF {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LineSegment {
    pub start: PointF,
    pub end: PointF,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Quad {
    pub corners: [PointF; 4],
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RotatedRect {
    pub center: PointF,
    pub size: SizeF,
    pub angle_degrees: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SizeF {
    pub width: f32,
    pub height: f32,
}

impl RectI {
    pub fn is_empty(self) -> bool {
        self.width == 0 || self.height == 0
    }

    pub fn right(self) -> i32 {
        self.x.saturating_add(self.width as i32)
    }

    pub fn bottom(self) -> i32 {
        self.y.saturating_add(self.height as i32)
    }

    pub fn contains(self, point: PointI) -> bool {
        point.x >= self.x && point.y >= self.y && point.x < self.right() && point.y < self.bottom()
    }

    pub fn intersects(self, other: Self) -> bool {
        !self.intersection(other).is_empty()
    }

    pub fn intersection(self, other: Self) -> Self {
        let x0 = self.x.max(other.x);
        let y0 = self.y.max(other.y);
        let x1 = self.right().min(other.right());
        let y1 = self.bottom().min(other.bottom());
        if x1 <= x0 || y1 <= y0 {
            return Self {
                x: x0,
                y: y0,
                width: 0,
                height: 0,
            };
        }
        Self {
            x: x0,
            y: y0,
            width: (x1 - x0) as u32,
            height: (y1 - y0) as u32,
        }
    }

    pub fn clipped_to(self, bounds: Self) -> Self {
        self.intersection(bounds)
    }

    pub fn to_frame_roi(self) -> EidosResult<FrameRoi> {
        if self.x < 0 || self.y < 0 || self.width == 0 || self.height == 0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "ROI must have non-negative origin and non-zero dimensions",
            });
        }
        Ok(FrameRoi {
            x: self.x as u32,
            y: self.y as u32,
            width: self.width,
            height: self.height,
        })
    }
}

impl PointF {
    pub fn distance_squared(self, other: Self) -> f32 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        dx * dx + dy * dy
    }

    pub fn distance(self, other: Self) -> f32 {
        self.distance_squared(other).sqrt()
    }
}

impl From<PointI> for PointF {
    fn from(point: PointI) -> Self {
        Self {
            x: point.x as f32,
            y: point.y as f32,
        }
    }
}

impl LineSegment {
    pub fn new(start: PointF, end: PointF) -> Self {
        Self { start, end }
    }

    pub fn vector(self) -> PointF {
        PointF {
            x: self.end.x - self.start.x,
            y: self.end.y - self.start.y,
        }
    }

    pub fn length_squared(self) -> f32 {
        self.start.distance_squared(self.end)
    }

    pub fn length(self) -> f32 {
        self.length_squared().sqrt()
    }

    pub fn midpoint(self) -> PointF {
        PointF {
            x: (self.start.x + self.end.x) * 0.5,
            y: (self.start.y + self.end.y) * 0.5,
        }
    }
}

impl Quad {
    pub fn new(corners: [PointF; 4]) -> Self {
        Self { corners }
    }

    pub fn from_points_i(corners: [PointI; 4]) -> Self {
        Self {
            corners: corners.map(PointF::from),
        }
    }

    pub fn area(self) -> f32 {
        polygon_area(&self.corners)
    }

    pub fn signed_area(self) -> f32 {
        polygon_signed_area(&self.corners)
    }

    pub fn center(self) -> PointF {
        let mut x = 0.0;
        let mut y = 0.0;
        for point in self.corners {
            x += point.x;
            y += point.y;
        }
        PointF {
            x: x * 0.25,
            y: y * 0.25,
        }
    }

    pub fn bounds(self) -> RectF {
        let mut min_x = f32::INFINITY;
        let mut min_y = f32::INFINITY;
        let mut max_x = f32::NEG_INFINITY;
        let mut max_y = f32::NEG_INFINITY;
        for point in self.corners {
            min_x = min_x.min(point.x);
            min_y = min_y.min(point.y);
            max_x = max_x.max(point.x);
            max_y = max_y.max(point.y);
        }
        RectF {
            x: min_x,
            y: min_y,
            width: max_x - min_x,
            height: max_y - min_y,
        }
    }

    pub fn contains(self, point: PointF) -> bool {
        convex_polygon_contains(&self.corners, point)
    }

    pub fn edge(self, index: usize) -> LineSegment {
        let i = index & 3;
        LineSegment::new(self.corners[i], self.corners[(i + 1) & 3])
    }
}

impl RotatedRect {
    pub fn new(center: PointF, size: SizeF, angle_degrees: f32) -> Self {
        Self {
            center,
            size,
            angle_degrees,
        }
    }

    pub fn area(self) -> f32 {
        self.size.width.abs() * self.size.height.abs()
    }

    pub fn corners(self) -> [PointF; 4] {
        let half_w = self.size.width * 0.5;
        let half_h = self.size.height * 0.5;
        let radians = self.angle_degrees.to_radians();
        let cos = radians.cos();
        let sin = radians.sin();
        [
            rotate_offset(-half_w, -half_h, cos, sin, self.center),
            rotate_offset(half_w, -half_h, cos, sin, self.center),
            rotate_offset(half_w, half_h, cos, sin, self.center),
            rotate_offset(-half_w, half_h, cos, sin, self.center),
        ]
    }

    pub fn to_quad(self) -> Quad {
        Quad::new(self.corners())
    }

    pub fn bounds(self) -> RectF {
        self.to_quad().bounds()
    }
}
fn rotate_offset(x: f32, y: f32, cos: f32, sin: f32, center: PointF) -> PointF {
    PointF {
        x: center.x + x * cos - y * sin,
        y: center.y + x * sin + y * cos,
    }
}
fn polygon_signed_area(points: &[PointF]) -> f32 {
    if points.len() < 3 {
        return 0.0;
    }
    let mut area = 0.0;
    for i in 0..points.len() {
        let a = points[i];
        let b = points[(i + 1) % points.len()];
        area += a.x * b.y - b.x * a.y;
    }
    area * 0.5
}

fn polygon_area(points: &[PointF]) -> f32 {
    polygon_signed_area(points).abs()
}

fn convex_polygon_contains(points: &[PointF], point: PointF) -> bool {
    if points.len() < 3 {
        return false;
    }
    let mut sign = 0i8;
    for i in 0..points.len() {
        let a = points[i];
        let b = points[(i + 1) % points.len()];
        let cross = (b.x - a.x) * (point.y - a.y) - (b.y - a.y) * (point.x - a.x);
        if cross.abs() <= f32::EPSILON {
            continue;
        }
        let current = if cross > 0.0 { 1 } else { -1 };
        if sign == 0 {
            sign = current;
        } else if sign != current {
            return false;
        }
    }
    true
}
