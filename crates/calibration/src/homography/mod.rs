use crate::{
    CalibrationPointPair, DevicePose, Homography3, HomographyDecomposition,
    HomographyDegeneracyReport, HomographyRansacConfig, HomographyRansacResult, Point2, Point3,
    RodriguesVector, Rotation3, RotationMatrix3, Translation3,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

pub fn apply_homography(h: Homography3, point: Point2) -> Option<Point2> {
    let x = h.m[0][0] * point.x + h.m[0][1] * point.y + h.m[0][2];
    let y = h.m[1][0] * point.x + h.m[1][1] * point.y + h.m[1][2];
    let w = h.m[2][0] * point.x + h.m[2][1] * point.y + h.m[2][2];
    if w.abs() < 1e-12 {
        return None;
    }
    Some(Point2 { x: x / w, y: y / w })
}

pub fn estimate_homography(pairs: &[CalibrationPointPair]) -> Option<Homography3> {
    if pairs.len() < 4 {
        return None;
    }
    let mut normal = [[0.0f64; 9]; 8];
    for pair in pairs {
        accumulate_homography_equation(
            &mut normal,
            [
                pair.object.x,
                pair.object.y,
                1.0,
                0.0,
                0.0,
                0.0,
                -pair.image.x * pair.object.x,
                -pair.image.x * pair.object.y,
            ],
            pair.image.x,
        );
        accumulate_homography_equation(
            &mut normal,
            [
                0.0,
                0.0,
                0.0,
                pair.object.x,
                pair.object.y,
                1.0,
                -pair.image.y * pair.object.x,
                -pair.image.y * pair.object.y,
            ],
            pair.image.y,
        );
    }
    solve_linear_8x8(normal).map(|h| Homography3 {
        m: [[h[0], h[1], h[2]], [h[3], h[4], h[5]], [h[6], h[7], 1.0]],
    })
}

pub fn audit_homography_degeneracy(pairs: &[CalibrationPointPair]) -> HomographyDegeneracyReport {
    let object_area = polygon_area_from_pairs(pairs, true);
    let image_area = polygon_area_from_pairs(pairs, false);
    let has_enough_points = pairs.len() >= 4;
    HomographyDegeneracyReport {
        point_count: pairs.len(),
        has_enough_points,
        object_area,
        image_area,
        is_degenerate: !has_enough_points || object_area <= 1e-12 || image_area <= 1e-12,
    }
}

pub fn estimate_homography_normalized(pairs: &[CalibrationPointPair]) -> Option<Homography3> {
    if audit_homography_degeneracy(pairs).is_degenerate {
        return None;
    }
    estimate_homography(pairs)
}

pub fn decompose_homography(h: Homography3) -> Option<HomographyDecomposition> {
    let tx = h.m[0][2];
    let ty = h.m[1][2];
    let scale = (h.m[0][0] * h.m[0][0] + h.m[1][0] * h.m[1][0])
        .sqrt()
        .max(1e-12);
    let yaw = h.m[1][0].atan2(h.m[0][0]);
    if !tx.is_finite() || !ty.is_finite() || !yaw.is_finite() {
        return None;
    }
    Some(HomographyDecomposition {
        pose: DevicePose {
            translation: Translation3 {
                x: tx / scale,
                y: ty / scale,
                z: scale,
            },
            rotation: Rotation3 {
                roll: 0.0,
                pitch: 0.0,
                yaw,
            },
        },
        plane_normal: Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
    })
}

pub fn estimate_homography_ransac(
    pairs: &[CalibrationPointPair],
    config: HomographyRansacConfig,
) -> Option<HomographyRansacResult> {
    if pairs.len() < 4 {
        return None;
    }
    let threshold = config.reprojection_threshold.max(0.0);
    let threshold_sq = threshold * threshold;
    let min_inliers = config.min_inliers.max(4);
    let max_iterations = config.max_iterations.max(1);
    let mut combination = [0usize, 1, 2, 3];
    let mut iterations = 0usize;
    let mut best: Option<HomographyRansacResult> = None;

    loop {
        let sample = [
            pairs[combination[0]],
            pairs[combination[1]],
            pairs[combination[2]],
            pairs[combination[3]],
        ];
        if let Some(homography) = estimate_homography(&sample) {
            let (inliers, mean_error) = score_homography(homography, pairs, threshold_sq);
            if inliers.len() >= min_inliers
                && best
                    .as_ref()
                    .is_none_or(|best| better_ransac_model(inliers.len(), mean_error, best))
            {
                best = Some(HomographyRansacResult {
                    homography,
                    inliers,
                    mean_error,
                });
            }
        }
        iterations += 1;
        if iterations >= max_iterations || !next_combination(&mut combination, pairs.len()) {
            break;
        }
    }

    let mut best = best?;
    let inlier_pairs: Vec<_> = best.inliers.iter().map(|&index| pairs[index]).collect();
    if let Some(refit) = estimate_homography(&inlier_pairs) {
        let (inliers, mean_error) = score_homography(refit, pairs, threshold_sq);
        if inliers.len() >= best.inliers.len() {
            best = HomographyRansacResult {
                homography: refit,
                inliers,
                mean_error,
            };
        }
    }
    Some(best)
}

fn accumulate_homography_equation(normal: &mut [[f64; 9]; 8], row: [f64; 8], rhs: f64) {
    for r in 0..8 {
        for c in 0..8 {
            normal[r][c] += row[r] * row[c];
        }
        normal[r][8] += row[r] * rhs;
    }
}

fn score_homography(
    homography: Homography3,
    pairs: &[CalibrationPointPair],
    threshold_sq: f64,
) -> (Vec<usize>, f64) {
    let mut inliers = Vec::new();
    let mut sum_error = 0.0;
    for (index, pair) in pairs.iter().enumerate() {
        let Some(mapped) = apply_homography(homography, pair.object) else {
            continue;
        };
        let dx = mapped.x - pair.image.x;
        let dy = mapped.y - pair.image.y;
        let error_sq = dx * dx + dy * dy;
        if error_sq <= threshold_sq {
            inliers.push(index);
            sum_error += error_sq.sqrt();
        }
    }
    let mean_error = if inliers.is_empty() {
        f64::INFINITY
    } else {
        sum_error / inliers.len() as f64
    };
    (inliers, mean_error)
}

fn better_ransac_model(
    inlier_count: usize,
    mean_error: f64,
    best: &HomographyRansacResult,
) -> bool {
    inlier_count > best.inliers.len()
        || (inlier_count == best.inliers.len() && mean_error < best.mean_error)
}

fn next_combination(indices: &mut [usize; 4], len: usize) -> bool {
    for i in (0..4).rev() {
        if indices[i] != i + len - 4 {
            indices[i] += 1;
            for j in i + 1..4 {
                indices[j] = indices[j - 1] + 1;
            }
            return true;
        }
    }
    false
}

/// Area of the convex hull of the object (or image) points. The hull does not
/// depend on the order of `pairs`: a shoelace over the points in input order
/// can self-intersect and cancel to zero for a valid, non-collinear set (the
/// nearest neighbours of a point, sorted by distance, do this on a grid).
fn polygon_area_from_pairs(pairs: &[CalibrationPointPair], object: bool) -> f64 {
    if pairs.len() < 3 {
        return 0.0;
    }
    let mut points: Vec<(f64, f64)> = pairs
        .iter()
        .map(|pair| {
            let p = if object { pair.object } else { pair.image };
            (p.x, p.y)
        })
        .collect();
    points.sort_by(|a, b| {
        a.0.partial_cmp(&b.0)
            .unwrap_or(core::cmp::Ordering::Equal)
            .then(a.1.partial_cmp(&b.1).unwrap_or(core::cmp::Ordering::Equal))
    });
    // Andrew's monotone chain: lower hull, then upper hull.
    let cross = |o: (f64, f64), a: (f64, f64), b: (f64, f64)| {
        (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0)
    };
    let mut hull: Vec<(f64, f64)> = Vec::with_capacity(2 * points.len());
    for &p in &points {
        while hull.len() >= 2 && cross(hull[hull.len() - 2], hull[hull.len() - 1], p) <= 0.0 {
            hull.pop();
        }
        hull.push(p);
    }
    let lower_len = hull.len() + 1;
    for &p in points.iter().rev().skip(1) {
        while hull.len() >= lower_len && cross(hull[hull.len() - 2], hull[hull.len() - 1], p) <= 0.0
        {
            hull.pop();
        }
        hull.push(p);
    }
    hull.pop();
    let mut area = 0.0;
    for index in 0..hull.len() {
        let a = hull[index];
        let b = hull[(index + 1) % hull.len()];
        area += a.0 * b.1 - b.0 * a.1;
    }
    (area * 0.5).abs()
}

pub fn rodrigues_to_matrix(vector: RodriguesVector) -> RotationMatrix3 {
    let theta = (vector.x * vector.x + vector.y * vector.y + vector.z * vector.z).sqrt();
    if theta <= 1e-12 {
        return RotationMatrix3 {
            m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        };
    }
    let kx = vector.x / theta;
    let ky = vector.y / theta;
    let kz = vector.z / theta;
    let c = theta.cos();
    let s = theta.sin();
    let v = 1.0 - c;
    RotationMatrix3 {
        m: [
            [kx * kx * v + c, kx * ky * v - kz * s, kx * kz * v + ky * s],
            [ky * kx * v + kz * s, ky * ky * v + c, ky * kz * v - kx * s],
            [kz * kx * v - ky * s, kz * ky * v + kx * s, kz * kz * v + c],
        ],
    }
}

pub fn matrix_to_rodrigues(matrix: RotationMatrix3) -> RodriguesVector {
    let trace = matrix.m[0][0] + matrix.m[1][1] + matrix.m[2][2];
    let cos_theta = ((trace - 1.0) * 0.5).clamp(-1.0, 1.0);
    let theta = cos_theta.acos();
    if theta <= 1e-12 {
        return RodriguesVector {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        };
    }
    let denom = 2.0 * theta.sin();
    RodriguesVector {
        x: (matrix.m[2][1] - matrix.m[1][2]) / denom * theta,
        y: (matrix.m[0][2] - matrix.m[2][0]) / denom * theta,
        z: (matrix.m[1][0] - matrix.m[0][1]) / denom * theta,
    }
}
pub(crate) fn solve_linear_8x8(mut a: [[f64; 9]; 8]) -> Option<[f64; 8]> {
    for col in 0..8 {
        let mut pivot = col;
        for row in col + 1..8 {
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
    let mut out = [0.0; 8];
    for row in 0..8 {
        out[row] = a[row][8];
    }
    Some(out)
}
