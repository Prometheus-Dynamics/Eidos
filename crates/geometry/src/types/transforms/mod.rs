use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AffineTransform {
    pub m: [[f32; 3]; 2],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PerspectiveTransform {
    pub m: [[f32; 3]; 3],
}
impl AffineTransform {
    pub const IDENTITY: Self = Self {
        m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
    };

    pub fn new(m: [[f32; 3]; 2]) -> Self {
        Self { m }
    }

    pub fn translation(dx: f32, dy: f32) -> Self {
        Self {
            m: [[1.0, 0.0, dx], [0.0, 1.0, dy]],
        }
    }

    pub fn scale(sx: f32, sy: f32) -> Self {
        Self {
            m: [[sx, 0.0, 0.0], [0.0, sy, 0.0]],
        }
    }

    pub fn rotation_degrees(angle_degrees: f32) -> Self {
        let radians = angle_degrees.to_radians();
        let cos = radians.cos();
        let sin = radians.sin();
        Self {
            m: [[cos, -sin, 0.0], [sin, cos, 0.0]],
        }
    }

    pub fn apply(self, point: PointF) -> PointF {
        PointF {
            x: self.m[0][0] * point.x + self.m[0][1] * point.y + self.m[0][2],
            y: self.m[1][0] * point.x + self.m[1][1] * point.y + self.m[1][2],
        }
    }

    pub fn then(self, next: Self) -> Self {
        let a = self.to_perspective();
        let b = next.to_perspective();
        let m = multiply_3x3(b.m, a.m);
        Self {
            m: [[m[0][0], m[0][1], m[0][2]], [m[1][0], m[1][1], m[1][2]]],
        }
    }

    pub fn inverse(self) -> Option<Self> {
        let a = self.m[0][0];
        let b = self.m[0][1];
        let c = self.m[0][2];
        let d = self.m[1][0];
        let e = self.m[1][1];
        let f = self.m[1][2];
        let det = a * e - b * d;
        if det.abs() <= f32::EPSILON {
            return None;
        }
        let inv_det = 1.0 / det;
        Some(Self {
            m: [
                [e * inv_det, -b * inv_det, (b * f - e * c) * inv_det],
                [-d * inv_det, a * inv_det, (d * c - a * f) * inv_det],
            ],
        })
    }

    pub fn to_perspective(self) -> PerspectiveTransform {
        PerspectiveTransform {
            m: [
                [self.m[0][0], self.m[0][1], self.m[0][2]],
                [self.m[1][0], self.m[1][1], self.m[1][2]],
                [0.0, 0.0, 1.0],
            ],
        }
    }
}

impl Default for AffineTransform {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl PerspectiveTransform {
    pub const IDENTITY: Self = Self {
        m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
    };

    pub fn new(m: [[f32; 3]; 3]) -> Self {
        Self { m }
    }

    pub fn apply(self, point: PointF) -> Option<PointF> {
        let x = self.m[0][0] * point.x + self.m[0][1] * point.y + self.m[0][2];
        let y = self.m[1][0] * point.x + self.m[1][1] * point.y + self.m[1][2];
        let w = self.m[2][0] * point.x + self.m[2][1] * point.y + self.m[2][2];
        if w.abs() <= f32::EPSILON {
            return None;
        }
        Some(PointF { x: x / w, y: y / w })
    }

    pub fn then(self, next: Self) -> Self {
        Self {
            m: multiply_3x3(next.m, self.m),
        }
    }

    pub fn inverse(self) -> Option<Self> {
        let m = self.m;
        let c00 = m[1][1] * m[2][2] - m[1][2] * m[2][1];
        let c01 = -(m[1][0] * m[2][2] - m[1][2] * m[2][0]);
        let c02 = m[1][0] * m[2][1] - m[1][1] * m[2][0];
        let c10 = -(m[0][1] * m[2][2] - m[0][2] * m[2][1]);
        let c11 = m[0][0] * m[2][2] - m[0][2] * m[2][0];
        let c12 = -(m[0][0] * m[2][1] - m[0][1] * m[2][0]);
        let c20 = m[0][1] * m[1][2] - m[0][2] * m[1][1];
        let c21 = -(m[0][0] * m[1][2] - m[0][2] * m[1][0]);
        let c22 = m[0][0] * m[1][1] - m[0][1] * m[1][0];
        let det = m[0][0] * c00 + m[0][1] * c01 + m[0][2] * c02;
        if det.abs() <= f32::EPSILON {
            return None;
        }
        let inv_det = 1.0 / det;
        Some(Self {
            m: [
                [c00 * inv_det, c10 * inv_det, c20 * inv_det],
                [c01 * inv_det, c11 * inv_det, c21 * inv_det],
                [c02 * inv_det, c12 * inv_det, c22 * inv_det],
            ],
        })
    }
}

impl Default for PerspectiveTransform {
    fn default() -> Self {
        Self::IDENTITY
    }
}
fn multiply_3x3(a: [[f32; 3]; 3], b: [[f32; 3]; 3]) -> [[f32; 3]; 3] {
    let mut out = [[0.0; 3]; 3];
    for row in 0..3 {
        for col in 0..3 {
            out[row][col] = a[row][0] * b[0][col] + a[row][1] * b[1][col] + a[row][2] * b[2][col];
        }
    }
    out
}
