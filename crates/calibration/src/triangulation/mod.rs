use crate::{CalibrationSolveError, Point2, Point3, ProjectionMatrix3x4, TriangulatedPoint};
#[allow(unused_imports)]
use eidos_core::prelude::*;

impl ProjectionMatrix3x4 {
    pub fn new(m: [[f64; 4]; 3]) -> Self {
        Self { m }
    }

    pub fn project(self, point: Point3) -> Option<Point2> {
        let x =
            self.m[0][0] * point.x + self.m[0][1] * point.y + self.m[0][2] * point.z + self.m[0][3];
        let y =
            self.m[1][0] * point.x + self.m[1][1] * point.y + self.m[1][2] * point.z + self.m[1][3];
        let w =
            self.m[2][0] * point.x + self.m[2][1] * point.y + self.m[2][2] * point.z + self.m[2][3];
        if !w.is_finite() || w.abs() < 1e-12 {
            return None;
        }
        Some(Point2 { x: x / w, y: y / w })
    }
}

pub fn triangulate_point(
    left_projection: ProjectionMatrix3x4,
    right_projection: ProjectionMatrix3x4,
    left: Point2,
    right: Point2,
) -> Result<TriangulatedPoint, CalibrationSolveError> {
    let equations = [
        projection_equation(left_projection, left.x, 0),
        projection_equation(left_projection, left.y, 1),
        projection_equation(right_projection, right.x, 0),
        projection_equation(right_projection, right.y, 1),
    ];
    let mut normal = [[0.0f64; 4]; 3];
    for equation in equations {
        let row = [equation[0], equation[1], equation[2]];
        let rhs = -equation[3];
        for r in 0..3 {
            for c in 0..3 {
                normal[r][c] += row[r] * row[c];
            }
            normal[r][3] += row[r] * rhs;
        }
    }
    let solution = solve_linear_3x3(normal).ok_or(CalibrationSolveError::DegenerateGeometry)?;
    let point = Point3 {
        x: solution[0],
        y: solution[1],
        z: solution[2],
    };
    if !point.x.is_finite() || !point.y.is_finite() || !point.z.is_finite() {
        return Err(CalibrationSolveError::DegenerateGeometry);
    }
    let left_reprojection = left_projection
        .project(point)
        .ok_or(CalibrationSolveError::DegenerateGeometry)?;
    let right_reprojection = right_projection
        .project(point)
        .ok_or(CalibrationSolveError::DegenerateGeometry)?;
    let mean_reprojection_error =
        (point_error(left, left_reprojection) + point_error(right, right_reprojection)) * 0.5;
    Ok(TriangulatedPoint {
        point,
        left_reprojection,
        right_reprojection,
        mean_reprojection_error,
    })
}

pub fn triangulate_points(
    left_projection: ProjectionMatrix3x4,
    right_projection: ProjectionMatrix3x4,
    left: &[Point2],
    right: &[Point2],
) -> Result<Vec<TriangulatedPoint>, CalibrationSolveError> {
    if left.len() != right.len() {
        return Err(CalibrationSolveError::MismatchedPointCounts {
            object_points: left.len(),
            image_points: right.len(),
        });
    }
    left.iter()
        .zip(right)
        .map(|(&left, &right)| triangulate_point(left_projection, right_projection, left, right))
        .collect()
}

fn projection_equation(projection: ProjectionMatrix3x4, coordinate: f64, row: usize) -> [f64; 4] {
    [
        coordinate * projection.m[2][0] - projection.m[row][0],
        coordinate * projection.m[2][1] - projection.m[row][1],
        coordinate * projection.m[2][2] - projection.m[row][2],
        coordinate * projection.m[2][3] - projection.m[row][3],
    ]
}

fn point_error(expected: Point2, actual: Point2) -> f64 {
    let dx = actual.x - expected.x;
    let dy = actual.y - expected.y;
    (dx * dx + dy * dy).sqrt()
}

fn solve_linear_3x3(mut a: [[f64; 4]; 3]) -> Option<[f64; 3]> {
    for col in 0..3 {
        let mut pivot = col;
        for row in col + 1..3 {
            if a[row][col].abs() > a[pivot][col].abs() {
                pivot = row;
            }
        }
        if a[pivot][col].abs() < 1e-12 {
            return None;
        }
        if pivot != col {
            a.swap(pivot, col);
        }
        let div = a[col][col];
        for value in a[col].iter_mut().skip(col) {
            *value /= div;
        }
        let pivot_row = a[col];
        for (row, row_values) in a.iter_mut().enumerate() {
            if row == col {
                continue;
            }
            let factor = row_values[col];
            for (value, pivot_value) in row_values.iter_mut().zip(pivot_row.iter()).skip(col) {
                *value -= factor * *pivot_value;
            }
        }
    }
    Some([a[0][3], a[1][3], a[2][3]])
}
