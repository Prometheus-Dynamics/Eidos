use crate::{
    CalibrationPointPair, CameraCalibration, DevicePose, Homography3, MarkerDefinition, MarkerMap,
    MarkerObservation, PixelCoordinate, PlanarPnpConfig, PlanarPnpRansacConfig, PlanarPnpResult,
    PnpMethodDecision, Point2, PoseEstimationError, PoseEstimationMethod, PoseQualityReport,
    Quaternion, Rotation3, RotationMatrix3, Se3Transform, Translation3, apply_homography,
    estimate_homography, estimate_homography_ransac, homography::solve_linear_8x8, undistort_iter,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

impl MarkerMap {
    pub fn marker(&self, id: u32) -> Option<&MarkerDefinition> {
        self.markers.iter().find(|marker| marker.id == id)
    }

    #[cfg(feature = "serde")]
    pub fn from_json_str(data: &str) -> serde_json::Result<Self> {
        serde_json::from_str(data)
    }

    #[cfg(feature = "serde")]
    pub fn to_json_string(&self) -> serde_json::Result<String> {
        serde_json::to_string_pretty(self)
    }

    pub fn estimate_pose(
        &self,
        observations: &[MarkerObservation],
        method: PoseEstimationMethod,
    ) -> Result<DevicePose, PoseEstimationError> {
        match method {
            PoseEstimationMethod::Centroid => centroid_pose(self, observations),
            PoseEstimationMethod::Procrustes => procrustes_pose(self, observations),
            PoseEstimationMethod::Pnp { calibration } => pnp_pose(self, observations, calibration),
        }
    }
}

impl MarkerObservation {
    pub fn new(id: u32) -> Self {
        Self {
            id,
            translation: None,
            rotation: None,
            pixel: None,
            weight: 1.0,
        }
    }

    pub fn with_translation(mut self, translation: Translation3) -> Self {
        self.translation = Some(translation);
        self
    }

    pub fn with_pixel(mut self, pixel: PixelCoordinate) -> Self {
        self.pixel = Some(pixel);
        self
    }
}
fn centroid_pose(
    map: &MarkerMap,
    observations: &[MarkerObservation],
) -> Result<DevicePose, PoseEstimationError> {
    if observations.is_empty() {
        return Err(PoseEstimationError::InsufficientMarkers {
            required: 1,
            provided: 0,
        });
    }
    let mut sx = 0.0;
    let mut sy = 0.0;
    let mut sz = 0.0;
    let mut sw = 0.0;
    let mut used = 0usize;
    for observation in observations {
        let marker = map
            .marker(observation.id)
            .ok_or(PoseEstimationError::UnknownMarkerId(observation.id))?;
        let observed = observation
            .translation
            .ok_or(PoseEstimationError::MissingTranslation(observation.id))?;
        let weight = f64::from(observation.weight.max(0.0));
        if weight == 0.0 {
            continue;
        }
        sx += (marker.translation.x - observed.x) * weight;
        sy += (marker.translation.y - observed.y) * weight;
        sz += (marker.translation.z - observed.z) * weight;
        sw += weight;
        used += 1;
    }
    if used == 0 || sw == 0.0 {
        return Err(PoseEstimationError::InsufficientMarkers {
            required: 1,
            provided: 0,
        });
    }
    Ok(DevicePose {
        translation: Translation3 {
            x: sx / sw,
            y: sy / sw,
            z: sz / sw,
        },
        rotation: Rotation3 {
            roll: 0.0,
            pitch: 0.0,
            yaw: 0.0,
        },
    })
}

fn procrustes_pose(
    map: &MarkerMap,
    observations: &[MarkerObservation],
) -> Result<DevicePose, PoseEstimationError> {
    if observations.len() < 2 {
        return Err(PoseEstimationError::InsufficientMarkers {
            required: 2,
            provided: observations.len(),
        });
    }
    let mut pairs = Vec::new();
    for observation in observations {
        let marker = map
            .marker(observation.id)
            .ok_or(PoseEstimationError::UnknownMarkerId(observation.id))?;
        let observed = observation
            .translation
            .ok_or(PoseEstimationError::MissingTranslation(observation.id))?;
        let weight = f64::from(observation.weight.max(0.0));
        if weight > 0.0 {
            pairs.push((marker.translation, observed, weight));
        }
    }
    if pairs.len() < 2 {
        return Err(PoseEstimationError::InsufficientMarkers {
            required: 2,
            provided: pairs.len(),
        });
    }

    let weight_sum: f64 = pairs.iter().map(|(_, _, weight)| *weight).sum();
    let mut world_center = Translation3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };
    let mut observed_center = Translation3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };
    for (world, observed, weight) in &pairs {
        world_center.x += world.x * weight;
        world_center.y += world.y * weight;
        world_center.z += world.z * weight;
        observed_center.x += observed.x * weight;
        observed_center.y += observed.y * weight;
        observed_center.z += observed.z * weight;
    }
    world_center.x /= weight_sum;
    world_center.y /= weight_sum;
    world_center.z /= weight_sum;
    observed_center.x /= weight_sum;
    observed_center.y /= weight_sum;
    observed_center.z /= weight_sum;

    let mut cos_term = 0.0;
    let mut sin_term = 0.0;
    for (world, observed, weight) in &pairs {
        let ox = observed.x - observed_center.x;
        let oy = observed.y - observed_center.y;
        let wx = world.x - world_center.x;
        let wy = world.y - world_center.y;
        cos_term += weight * (ox * wx + oy * wy);
        sin_term += weight * (ox * wy - oy * wx);
    }
    let yaw = sin_term.atan2(cos_term);
    let c = yaw.cos();
    let s = yaw.sin();
    let rotated_observed_center = Translation3 {
        x: c * observed_center.x - s * observed_center.y,
        y: s * observed_center.x + c * observed_center.y,
        z: observed_center.z,
    };

    Ok(DevicePose {
        translation: Translation3 {
            x: world_center.x - rotated_observed_center.x,
            y: world_center.y - rotated_observed_center.y,
            z: world_center.z - rotated_observed_center.z,
        },
        rotation: Rotation3 {
            roll: 0.0,
            pitch: 0.0,
            yaw,
        },
    })
}

fn pnp_pose(
    map: &MarkerMap,
    observations: &[MarkerObservation],
    calibration: CameraCalibration,
) -> Result<DevicePose, PoseEstimationError> {
    if observations.len() < 4 {
        return Err(PoseEstimationError::InsufficientMarkers {
            required: 4,
            provided: observations.len(),
        });
    }
    let mut pairs = Vec::new();
    for observation in observations {
        let marker = map
            .marker(observation.id)
            .ok_or(PoseEstimationError::UnknownMarkerId(observation.id))?;
        let pixel = observation
            .pixel
            .ok_or(PoseEstimationError::MissingPixel(observation.id))?;
        if marker.translation.z.abs() > 1e-9 {
            return Err(PoseEstimationError::DegenerateGeometry);
        }
        let normalized = undistort_iter(
            calibration.intrinsics.normalize(pixel),
            calibration.distortion,
            calibration.lens_model,
            calibration.undistort_iters,
        );
        pairs.push(CalibrationPointPair {
            object: Point2 {
                x: marker.translation.x,
                y: marker.translation.y,
            },
            image: normalized,
        });
    }
    if pairs.len() < 4 {
        return Err(PoseEstimationError::InsufficientMarkers {
            required: 4,
            provided: pairs.len(),
        });
    }
    estimate_planar_pnp(&pairs, PlanarPnpConfig::default())
        .map(|result| result.pose)
        .ok_or(PoseEstimationError::DegenerateGeometry)
}

pub fn estimate_planar_pnp(
    pairs: &[CalibrationPointPair],
    config: PlanarPnpConfig,
) -> Option<PlanarPnpResult> {
    let homography = estimate_homography(pairs)?;
    let homography = refine_planar_pnp(homography, pairs, config.refinement_iterations)?;
    planar_pnp_result(homography, pairs, (0..pairs.len()).collect())
}

pub fn refine_planar_pnp(
    initial: Homography3,
    pairs: &[CalibrationPointPair],
    iterations: usize,
) -> Option<Homography3> {
    if pairs.len() < 4 {
        return None;
    }
    let mut params = [
        initial.m[0][0],
        initial.m[0][1],
        initial.m[0][2],
        initial.m[1][0],
        initial.m[1][1],
        initial.m[1][2],
        initial.m[2][0],
        initial.m[2][1],
    ];
    for _ in 0..iterations {
        let mut normal = [[0.0f64; 9]; 8];
        for pair in pairs {
            let x = pair.object.x;
            let y = pair.object.y;
            let w = params[6] * x + params[7] * y + 1.0;
            if w.abs() <= 1e-12 {
                return None;
            }
            let predicted_x = (params[0] * x + params[1] * y + params[2]) / w;
            let predicted_y = (params[3] * x + params[4] * y + params[5]) / w;
            let inv_w = 1.0 / w;
            accumulate_refinement_row(
                &mut normal,
                [
                    x * inv_w,
                    y * inv_w,
                    inv_w,
                    0.0,
                    0.0,
                    0.0,
                    -predicted_x * x * inv_w,
                    -predicted_x * y * inv_w,
                ],
                pair.image.x - predicted_x,
            );
            accumulate_refinement_row(
                &mut normal,
                [
                    0.0,
                    0.0,
                    0.0,
                    x * inv_w,
                    y * inv_w,
                    inv_w,
                    -predicted_y * x * inv_w,
                    -predicted_y * y * inv_w,
                ],
                pair.image.y - predicted_y,
            );
        }
        let delta = solve_linear_8x8(normal)?;
        let mut max_delta = 0.0f64;
        for (param, delta) in params.iter_mut().zip(delta) {
            *param += delta;
            max_delta = max_delta.max(delta.abs());
        }
        if max_delta < 1e-12 {
            break;
        }
    }
    Some(Homography3 {
        m: [
            [params[0], params[1], params[2]],
            [params[3], params[4], params[5]],
            [params[6], params[7], 1.0],
        ],
    })
}

pub fn estimate_planar_pnp_ransac(
    pairs: &[CalibrationPointPair],
    config: PlanarPnpRansacConfig,
) -> Option<PlanarPnpResult> {
    let ransac = estimate_homography_ransac(
        pairs,
        crate::HomographyRansacConfig {
            reprojection_threshold: config.reprojection_threshold,
            max_iterations: config.max_iterations,
            min_inliers: config.min_inliers,
        },
    )?;
    let inlier_pairs: Vec<_> = ransac.inliers.iter().map(|&index| pairs[index]).collect();
    let homography = refine_planar_pnp(
        ransac.homography,
        &inlier_pairs,
        config.refinement_iterations,
    )?;
    planar_pnp_result(homography, pairs, ransac.inliers)
}

pub fn pnp_method_decisions() -> [PnpMethodDecision; 3] {
    [
        PnpMethodDecision::PlanarHomography,
        PnpMethodDecision::EpnPDeferred,
        PnpMethodDecision::IppeDeferred,
    ]
}

pub fn pose_quality_report(result: &PlanarPnpResult) -> PoseQualityReport {
    let variance = result.mean_error * result.mean_error;
    PoseQualityReport {
        inliers: result.inliers.len(),
        mean_error: result.mean_error,
        covariance_diag: [variance; 6],
    }
}

pub fn quaternion_from_rotation_matrix(matrix: RotationMatrix3) -> Quaternion {
    let trace = matrix.m[0][0] + matrix.m[1][1] + matrix.m[2][2];
    let (w, x, y, z) = if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        (
            0.25 * s,
            (matrix.m[2][1] - matrix.m[1][2]) / s,
            (matrix.m[0][2] - matrix.m[2][0]) / s,
            (matrix.m[1][0] - matrix.m[0][1]) / s,
        )
    } else if matrix.m[0][0] > matrix.m[1][1] && matrix.m[0][0] > matrix.m[2][2] {
        let s = (1.0 + matrix.m[0][0] - matrix.m[1][1] - matrix.m[2][2]).sqrt() * 2.0;
        (
            (matrix.m[2][1] - matrix.m[1][2]) / s,
            0.25 * s,
            (matrix.m[0][1] + matrix.m[1][0]) / s,
            (matrix.m[0][2] + matrix.m[2][0]) / s,
        )
    } else if matrix.m[1][1] > matrix.m[2][2] {
        let s = (1.0 + matrix.m[1][1] - matrix.m[0][0] - matrix.m[2][2]).sqrt() * 2.0;
        (
            (matrix.m[0][2] - matrix.m[2][0]) / s,
            (matrix.m[0][1] + matrix.m[1][0]) / s,
            0.25 * s,
            (matrix.m[1][2] + matrix.m[2][1]) / s,
        )
    } else {
        let s = (1.0 + matrix.m[2][2] - matrix.m[0][0] - matrix.m[1][1]).sqrt() * 2.0;
        (
            (matrix.m[1][0] - matrix.m[0][1]) / s,
            (matrix.m[0][2] + matrix.m[2][0]) / s,
            (matrix.m[1][2] + matrix.m[2][1]) / s,
            0.25 * s,
        )
    };
    normalize_quaternion(Quaternion { w, x, y, z })
}

/// The pose with `translation` and the rotation of `rotation`, as
/// [`DevicePose`] keeps it (roll, pitch and yaw).
pub fn device_pose_from_quaternion(translation: Translation3, rotation: Quaternion) -> DevicePose {
    DevicePose {
        translation,
        rotation: euler_from_rotation_matrix(rotation_matrix_from_quaternion(rotation)),
    }
}

pub fn rotation_matrix_from_quaternion(q: Quaternion) -> RotationMatrix3 {
    let q = normalize_quaternion(q);
    let xx = q.x * q.x;
    let yy = q.y * q.y;
    let zz = q.z * q.z;
    let xy = q.x * q.y;
    let xz = q.x * q.z;
    let yz = q.y * q.z;
    let wx = q.w * q.x;
    let wy = q.w * q.y;
    let wz = q.w * q.z;
    RotationMatrix3 {
        m: [
            [1.0 - 2.0 * (yy + zz), 2.0 * (xy - wz), 2.0 * (xz + wy)],
            [2.0 * (xy + wz), 1.0 - 2.0 * (xx + zz), 2.0 * (yz - wx)],
            [2.0 * (xz - wy), 2.0 * (yz + wx), 1.0 - 2.0 * (xx + yy)],
        ],
    }
}

pub fn se3_identity() -> Se3Transform {
    Se3Transform {
        rotation: RotationMatrix3 {
            m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        },
        translation: Translation3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
    }
}

pub fn se3_inverse(transform: Se3Transform) -> Se3Transform {
    let r_t = rotation_transpose(transform.rotation);
    let t = mat3_mul_vec3(
        r_t,
        [
            -transform.translation.x,
            -transform.translation.y,
            -transform.translation.z,
        ],
    );
    Se3Transform {
        rotation: r_t,
        translation: Translation3 {
            x: t[0],
            y: t[1],
            z: t[2],
        },
    }
}

pub fn se3_compose(a: Se3Transform, b: Se3Transform) -> Se3Transform {
    let rotation = rotation_multiply(a.rotation, b.rotation);
    let bt = mat3_mul_vec3(
        a.rotation,
        [b.translation.x, b.translation.y, b.translation.z],
    );
    Se3Transform {
        rotation,
        translation: Translation3 {
            x: a.translation.x + bt[0],
            y: a.translation.y + bt[1],
            z: a.translation.z + bt[2],
        },
    }
}

fn planar_pnp_result(
    homography: Homography3,
    pairs: &[CalibrationPointPair],
    inliers: Vec<usize>,
) -> Option<PlanarPnpResult> {
    let pose = planar_pose_from_homography(homography)?;
    let mut sum_error = 0.0;
    for &index in &inliers {
        let mapped = apply_homography(homography, pairs[index].object)?;
        let dx = mapped.x - pairs[index].image.x;
        let dy = mapped.y - pairs[index].image.y;
        sum_error += (dx * dx + dy * dy).sqrt();
    }
    let mean_error = if inliers.is_empty() {
        f64::INFINITY
    } else {
        sum_error / inliers.len() as f64
    };
    Some(PlanarPnpResult {
        pose,
        homography,
        inliers,
        mean_error,
    })
}

fn accumulate_refinement_row(normal: &mut [[f64; 9]; 8], jacobian: [f64; 8], residual: f64) {
    for r in 0..8 {
        for c in 0..8 {
            normal[r][c] += jacobian[r] * jacobian[c];
        }
        normal[r][8] += jacobian[r] * residual;
    }
}

fn planar_pose_from_homography(h: Homography3) -> Option<DevicePose> {
    let h1 = [h.m[0][0], h.m[1][0], h.m[2][0]];
    let h2 = [h.m[0][1], h.m[1][1], h.m[2][1]];
    let h3 = [h.m[0][2], h.m[1][2], h.m[2][2]];
    let n1 = vec3_norm(h1);
    let n2 = vec3_norm(h2);
    if !n1.is_finite() || !n2.is_finite() || n1 <= 1e-12 || n2 <= 1e-12 {
        return None;
    }
    let scale = 2.0 / (n1 + n2);
    let mut r1 = vec3_scale(h1, scale);
    let mut r2 = vec3_scale(h2, scale);
    let mut r3 = vec3_cross(r1, r2);
    let n3 = vec3_norm(r3);
    if !n3.is_finite() || n3 <= 1e-12 {
        return None;
    }
    r3 = vec3_scale(r3, 1.0 / n3);
    r2 = vec3_cross(r3, r1);
    let n2 = vec3_norm(r2);
    if !n2.is_finite() || n2 <= 1e-12 {
        return None;
    }
    r2 = vec3_scale(r2, 1.0 / n2);
    r1 = vec3_cross(r2, r3);
    let t = vec3_scale(h3, scale);
    let rotation = euler_from_rotation_matrix(RotationMatrix3 {
        m: [
            [r1[0], r2[0], r3[0]],
            [r1[1], r2[1], r3[1]],
            [r1[2], r2[2], r3[2]],
        ],
    });
    Some(DevicePose {
        translation: Translation3 {
            x: t[0],
            y: t[1],
            z: t[2],
        },
        rotation,
    })
}

fn vec3_norm(v: [f64; 3]) -> f64 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

fn vec3_scale(v: [f64; 3], scale: f64) -> [f64; 3] {
    [v[0] * scale, v[1] * scale, v[2] * scale]
}

fn vec3_cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn euler_from_rotation_matrix(matrix: RotationMatrix3) -> Rotation3 {
    let sy = (-matrix.m[2][0]).clamp(-1.0, 1.0);
    let pitch = sy.asin();
    let cos_pitch = pitch.cos();
    if cos_pitch.abs() > 1e-9 {
        Rotation3 {
            roll: matrix.m[2][1].atan2(matrix.m[2][2]),
            pitch,
            yaw: matrix.m[1][0].atan2(matrix.m[0][0]),
        }
    } else {
        Rotation3 {
            roll: 0.0,
            pitch,
            yaw: (-matrix.m[0][1]).atan2(matrix.m[1][1]),
        }
    }
}

fn normalize_quaternion(q: Quaternion) -> Quaternion {
    let norm = (q.w * q.w + q.x * q.x + q.y * q.y + q.z * q.z).sqrt();
    if !norm.is_finite() || norm <= 1e-12 {
        return Quaternion {
            w: 1.0,
            x: 0.0,
            y: 0.0,
            z: 0.0,
        };
    }
    Quaternion {
        w: q.w / norm,
        x: q.x / norm,
        y: q.y / norm,
        z: q.z / norm,
    }
}

fn rotation_transpose(rotation: RotationMatrix3) -> RotationMatrix3 {
    RotationMatrix3 {
        m: [
            [rotation.m[0][0], rotation.m[1][0], rotation.m[2][0]],
            [rotation.m[0][1], rotation.m[1][1], rotation.m[2][1]],
            [rotation.m[0][2], rotation.m[1][2], rotation.m[2][2]],
        ],
    }
}

fn rotation_multiply(a: RotationMatrix3, b: RotationMatrix3) -> RotationMatrix3 {
    let mut m = [[0.0; 3]; 3];
    for (r, row) in m.iter_mut().enumerate() {
        for (c, value) in row.iter_mut().enumerate() {
            *value = a.m[r][0] * b.m[0][c] + a.m[r][1] * b.m[1][c] + a.m[r][2] * b.m[2][c];
        }
    }
    RotationMatrix3 { m }
}

fn mat3_mul_vec3(matrix: RotationMatrix3, vector: [f64; 3]) -> [f64; 3] {
    [
        matrix.m[0][0] * vector[0] + matrix.m[0][1] * vector[1] + matrix.m[0][2] * vector[2],
        matrix.m[1][0] * vector[0] + matrix.m[1][1] * vector[1] + matrix.m[1][2] * vector[2],
        matrix.m[2][0] * vector[0] + matrix.m[2][1] * vector[1] + matrix.m[2][2] * vector[2],
    ]
}
