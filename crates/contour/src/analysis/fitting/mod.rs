//! Shape fits and point tests on contour points: `fitEllipseDirect`,
//! `pointPolygonTest` and least-squares `fitLine` with OpenCV's output
//! conventions.

use crate::{Contour, PointF, PointI, RotatedRect, SizeF};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_geometry::{FitLineF, fit_line_pca_f32};

/// The ellipse that best fits `points` under Fitzgibbon's direct least
/// squares (the ellipse-specific constraint `4ac - b^2 = 1`, solved in
/// Halir and Flusser's reduced form), as OpenCV's `fitEllipseDirect`.
///
/// The result follows OpenCV's `fitEllipse` convention: `size.width` is the
/// minor axis and `size.height` the major axis (full lengths), and
/// `angle_degrees`, in `[0, 180)`, is the direction of the width axis from
/// +x towards +y (clockwise on screen).
///
/// `None` for fewer than five points or when no ellipse fits (collinear
/// points, a degenerate conic). OpenCV falls back to its general conic fit
/// there; this returns nothing instead.
pub fn fit_ellipse(points: &[PointI]) -> Option<RotatedRect> {
    let n = points.len();
    if n < 5 {
        return None;
    }
    let inv_n = 1.0 / n as f64;
    let (mut cx, mut cy) = (0.0f64, 0.0f64);
    for point in points {
        cx += f64::from(point.x);
        cy += f64::from(point.y);
    }
    cx *= inv_n;
    cy *= inv_n;
    // Centre and scale the points, as OpenCV does, for a well-conditioned
    // scatter matrix.
    let spread: f64 = points
        .iter()
        .map(|point| (f64::from(point.x) - cx).abs() + (f64::from(point.y) - cy).abs())
        .sum();
    let scale = 100.0 / spread.max(f64::from(f32::EPSILON));

    // Scatter blocks of the design rows [x², xy, y² | x, y, 1].
    let mut s1 = [[0.0f64; 3]; 3];
    let mut s2 = [[0.0f64; 3]; 3];
    let mut s3 = [[0.0f64; 3]; 3];
    for point in points {
        let x = (f64::from(point.x) - cx) * scale;
        let y = (f64::from(point.y) - cy) * scale;
        let quadratic = [x * x, x * y, y * y];
        let linear = [x, y, 1.0];
        for r in 0..3 {
            for c in 0..3 {
                s1[r][c] += quadratic[r] * quadratic[c];
                s2[r][c] += quadratic[r] * linear[c];
                s3[r][c] += linear[r] * linear[c];
            }
        }
    }

    // T = -S3⁻¹ S2ᵀ maps the quadratic coefficients to the linear ones.
    let s3_inv = invert3(s3)?;
    let mut t = [[0.0f64; 3]; 3];
    for r in 0..3 {
        for c in 0..3 {
            t[r][c] = -(0..3).map(|k| s3_inv[r][k] * s2[c][k]).sum::<f64>();
        }
    }
    // Reduced scatter S1 + S2 T, premultiplied by the inverse constraint.
    let mut reduced = [[0.0f64; 3]; 3];
    for r in 0..3 {
        for c in 0..3 {
            reduced[r][c] = s1[r][c] + (0..3).map(|k| s2[r][k] * t[k][c]).sum::<f64>();
        }
    }
    let m = [
        [
            reduced[2][0] * 0.5,
            reduced[2][1] * 0.5,
            reduced[2][2] * 0.5,
        ],
        [-reduced[1][0], -reduced[1][1], -reduced[1][2]],
        [
            reduced[0][0] * 0.5,
            reduced[0][1] * 0.5,
            reduced[0][2] * 0.5,
        ],
    ];

    // The eigenvector that is an ellipse (4ac - b² > 0).
    let mut best: Option<([f64; 3], f64)> = None;
    for lambda in real_eigenvalues3(m) {
        let Some(vector) = null_vector3(m, lambda) else {
            continue;
        };
        let condition = 4.0 * vector[0] * vector[2] - vector[1] * vector[1];
        if condition > 0.0 && best.is_none_or(|(_, best_condition)| condition > best_condition) {
            best = Some((vector, condition));
        }
    }
    let (quadratic, _) = best?;
    let linear: [f64; 3] = core::array::from_fn(|r| (0..3).map(|k| t[r][k] * quadratic[k]).sum());
    conic_to_rotated_rect(quadratic, linear, scale, cx, cy)
}

/// Centre, axes and angle of the conic `a x² + b xy + c y² + d x + e y + f`
/// fitted in coordinates shifted by `(cx, cy)` and multiplied by `scale`.
fn conic_to_rotated_rect(
    [a, b, c]: [f64; 3],
    [d, e, f]: [f64; 3],
    scale: f64,
    cx: f64,
    cy: f64,
) -> Option<RotatedRect> {
    let den = b * b - 4.0 * a * c;
    if den >= 0.0 {
        return None;
    }
    let x0 = (2.0 * c * d - b * e) / den;
    let y0 = (2.0 * a * e - b * d) / den;
    let numerator = 2.0 * (a * e * e + c * d * d - b * d * e + den * f);
    let root = ((a - c) * (a - c) + b * b).sqrt();
    let major = (numerator * (a + c + root)).sqrt() / -den;
    let minor = (numerator * (a + c - root)).sqrt() / -den;
    // Direction of the major axis.
    let major_angle = if b == 0.0 {
        if a < c {
            0.0
        } else {
            core::f64::consts::FRAC_PI_2
        }
    } else {
        (c - a - root).atan2(b)
    };
    let major = major / scale;
    let minor = minor / scale;
    if !(major.is_finite() && minor.is_finite() && major > 0.0 && minor > 0.0) {
        return None;
    }
    let width_angle = (major_angle.to_degrees() + 90.0).rem_euclid(180.0);
    Some(RotatedRect {
        center: PointF {
            x: (x0 / scale + cx) as f32,
            y: (y0 / scale + cy) as f32,
        },
        size: SizeF {
            width: (2.0 * minor) as f32,
            height: (2.0 * major) as f32,
        },
        angle_degrees: width_angle as f32,
    })
}

fn invert3(m: [[f64; 3]; 3]) -> Option<[[f64; 3]; 3]> {
    let cofactor =
        |r0: usize, r1: usize, c0: usize, c1: usize| m[r0][c0] * m[r1][c1] - m[r0][c1] * m[r1][c0];
    let c00 = cofactor(1, 2, 1, 2);
    let c01 = -cofactor(1, 2, 0, 2);
    let c02 = cofactor(1, 2, 0, 1);
    let det = m[0][0] * c00 + m[0][1] * c01 + m[0][2] * c02;
    if det.abs() <= f64::EPSILON * 1.0e-6 || !det.is_finite() {
        return None;
    }
    let inv_det = 1.0 / det;
    Some([
        [
            c00 * inv_det,
            -cofactor(0, 2, 1, 2) * inv_det,
            cofactor(0, 1, 1, 2) * inv_det,
        ],
        [
            c01 * inv_det,
            cofactor(0, 2, 0, 2) * inv_det,
            -cofactor(0, 1, 0, 2) * inv_det,
        ],
        [
            c02 * inv_det,
            -cofactor(0, 2, 0, 1) * inv_det,
            cofactor(0, 1, 0, 1) * inv_det,
        ],
    ])
}

/// Real roots of the characteristic polynomial of `m`.
fn real_eigenvalues3(m: [[f64; 3]; 3]) -> impl Iterator<Item = f64> {
    let trace = m[0][0] + m[1][1] + m[2][2];
    let minors = m[0][0] * m[1][1] - m[0][1] * m[1][0] + m[0][0] * m[2][2] - m[0][2] * m[2][0]
        + m[1][1] * m[2][2]
        - m[1][2] * m[2][1];
    let det = m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
    // λ³ + p2 λ² + p1 λ + p0 = 0.
    let (p2, p1, p0) = (-trace, minors, -det);
    let polish = move |mut x: f64| {
        for _ in 0..4 {
            let value = ((x + p2) * x + p1) * x + p0;
            let slope = (3.0 * x + 2.0 * p2) * x + p1;
            if slope == 0.0 {
                break;
            }
            x -= value / slope;
        }
        x
    };
    // Depressed cubic t³ + p t + q with λ = t - p2 / 3.
    let shift = p2 / 3.0;
    let p = p1 - p2 * p2 / 3.0;
    let q = 2.0 * p2 * p2 * p2 / 27.0 - p2 * p1 / 3.0 + p0;
    let discriminant = q * q / 4.0 + p * p * p / 27.0;
    let mut roots = [f64::NAN; 3];
    if discriminant > 0.0 {
        let sq = discriminant.sqrt();
        roots[0] = (-q / 2.0 + sq).cbrt() + (-q / 2.0 - sq).cbrt() - shift;
    } else if p == 0.0 {
        roots[0] = -shift;
    } else {
        let r = (-p / 3.0).sqrt();
        let phi = (3.0 * q / (2.0 * p * r)).clamp(-1.0, 1.0).acos() / 3.0;
        for (k, root) in roots.iter_mut().enumerate() {
            *root = 2.0 * r * (phi - 2.0 * core::f64::consts::PI * k as f64 / 3.0).cos() - shift;
        }
    }
    roots
        .into_iter()
        .filter(|root| root.is_finite())
        .map(polish)
}

/// A unit vector `v` with `(m - λI) v = 0`: the longest cross product of two
/// rows of `m - λI`.
fn null_vector3(m: [[f64; 3]; 3], lambda: f64) -> Option<[f64; 3]> {
    let mut rows = m;
    for (i, row) in rows.iter_mut().enumerate() {
        row[i] -= lambda;
    }
    let cross = |a: [f64; 3], b: [f64; 3]| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    let norm2 = |v: [f64; 3]| v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
    let best = [
        cross(rows[0], rows[1]),
        cross(rows[0], rows[2]),
        cross(rows[1], rows[2]),
    ]
    .into_iter()
    .max_by(|a, b| norm2(*a).total_cmp(&norm2(*b)))?;
    let norm = norm2(best).sqrt();
    (norm > 0.0 && norm.is_finite()).then(|| best.map(|value| value / norm))
}

/// Where `point` lies against the closed polygon `contour`, as OpenCV's
/// `pointPolygonTest`: positive inside, negative outside, zero on an edge.
///
/// Without `measure_distance` the result is `1`, `-1` or `0`; with it, the
/// signed Euclidean distance to the nearest edge. An empty contour is
/// outside (`-1`, or `-f64::MAX` with distance).
pub fn point_polygon_test(contour: &[PointI], point: PointF, measure_distance: bool) -> f64 {
    let Some(&last) = contour.last() else {
        return if measure_distance { -f64::MAX } else { -1.0 };
    };
    let (px, py) = (f64::from(point.x), f64::from(point.y));
    // A ray towards +x crosses the edge (v0, v) when the edge straddles the
    // point's row and is not wholly left of it.
    let misses_ray = |x0: f64, y0: f64, x1: f64, y1: f64| {
        (y0 <= py && y1 <= py) || (y0 > py && y1 > py) || (x0 < px && x1 < px)
    };
    let mut crossings = 0usize;
    let mut v = last;
    if !measure_distance {
        for &next in contour {
            let v0 = v;
            v = next;
            let (x0, y0, x1, y1) = (
                f64::from(v0.x),
                f64::from(v0.y),
                f64::from(v.x),
                f64::from(v.y),
            );
            if misses_ray(x0, y0, x1, y1) {
                if py == y1
                    && (px == x1
                        || (py == y0 && ((x0 <= px && px <= x1) || (x1 <= px && px <= x0))))
                {
                    return 0.0;
                }
                continue;
            }
            let mut side = (py - y0) * (x1 - x0) - (px - x0) * (y1 - y0);
            if side == 0.0 {
                return 0.0;
            }
            if y1 < y0 {
                side = -side;
            }
            crossings += usize::from(side > 0.0);
        }
        return if crossings.is_multiple_of(2) {
            -1.0
        } else {
            1.0
        };
    }

    // Nearest squared distance kept as a fraction num / denom.
    let mut min_num = f64::from(f32::MAX);
    let mut min_denom = 1.0f64;
    for &next in contour {
        let v0 = v;
        v = next;
        let (x0, y0, x1, y1) = (
            f64::from(v0.x),
            f64::from(v0.y),
            f64::from(v.x),
            f64::from(v.y),
        );
        let (dx, dy) = (x1 - x0, y1 - y0);
        let (dx1, dy1) = (px - x0, py - y0);
        let (dx2, dy2) = (px - x1, py - y1);
        let (num, denom) = if dx1 * dx + dy1 * dy <= 0.0 {
            (dx1 * dx1 + dy1 * dy1, 1.0)
        } else if dx2 * dx + dy2 * dy >= 0.0 {
            (dx2 * dx2 + dy2 * dy2, 1.0)
        } else {
            let cross = dy1 * dx - dx1 * dy;
            (cross * cross, dx * dx + dy * dy)
        };
        if num * min_denom < min_num * denom {
            min_num = num;
            min_denom = denom;
            if min_num == 0.0 {
                break;
            }
        }
        if misses_ray(x0, y0, x1, y1) {
            continue;
        }
        let mut side = dy1 * dx - dx1 * dy;
        if dy < 0.0 {
            side = -side;
        }
        crossings += usize::from(side > 0.0);
    }
    let distance = (min_num / min_denom).sqrt();
    if crossings.is_multiple_of(2) {
        -distance
    } else {
        distance
    }
}

/// The least-squares (`DIST_L2`) line through a contour's points, as
/// OpenCV's `fitLine`: a point on the line (the centroid) and a unit
/// direction `(cos θ, sin θ)`; `None` for fewer than two points.
pub fn fit_line(contour: &Contour) -> Option<FitLineF> {
    let points: Vec<(f32, f32)> = contour
        .points
        .iter()
        .map(|point| (point.x as f32, point.y as f32))
        .collect();
    fit_line_pca_f32(&points)
}
