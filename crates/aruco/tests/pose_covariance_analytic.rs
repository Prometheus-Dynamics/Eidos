//! The analytic corner Jacobians of the tag pose covariances against the
//! central differences they replaced, on random poses with both lens models.
//!
//! The reference below is the finite-difference covariance itself (the
//! stacked corners, the Jacobian by central differences in each parameter,
//! the full 8 x 8 or stacked residual), written here with the public
//! calibration API. The library's covariance must agree with it to about
//! 1e-6 relative to the covariance's largest entry, for the single-tag and the
//! multi-tag forms, with and without the placement, size and intrinsics terms.

use eidos_aruco::{
    CameraCalibration, CameraIntrinsics, DistortionCoefficients, IntrinsicsSigma, KnownTag,
    KnownTagPoses, LensModel, MultiTagCovarianceScratch, MultiTagPose, PoseCovarianceMatrix,
    PoseUncertainty, multi_tag_covariance_with, multi_tag_covariance_with_scratch,
    pose_covariance_with,
};
use eidos_calibration::{
    CalibrationStatus, INTRINSIC_PARAMETERS, MultiTagTagPose, PoseCandidate, RodriguesVector,
    RotationMatrix3, Se3Transform, SquarePoseSolution, Translation3, intrinsic_step,
    placement_sigma_covariance, project_camera_point, rodrigues_to_matrix, se3_compose,
    se3_inverse, shift_intrinsic_parameter, square_object_corners, transform_point,
};

/// Random poses per check.
const TRIALS: usize = 400;
/// The relative agreement required.
const TOLERANCE: f64 = 1e-6;

/// A small deterministic generator (xorshift64*), so the trials repeat.
struct Random(u64);

impl Random {
    fn unit(&mut self) -> f64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11) as f64 / (1u64 << 53) as f64
    }

    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.unit()
    }

    fn rotation(&mut self, max_angle: f64) -> RotationMatrix3 {
        let axis = [
            self.range(-1.0, 1.0),
            self.range(-1.0, 1.0),
            self.range(-1.0, 1.0),
        ];
        let norm = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
        let angle = self.range(0.0, max_angle);
        rodrigues_to_matrix(RodriguesVector {
            x: axis[0] / norm * angle,
            y: axis[1] / norm * angle,
            z: axis[2] / norm * angle,
        })
    }

    /// A random symmetric positive definite `n` x `n` matrix, scaled by `scale`.
    fn spd<const N: usize>(&mut self, scale: f64) -> [[f64; N]; N] {
        let mut a = [[0.0; N]; N];
        for row in a.iter_mut() {
            for value in row.iter_mut() {
                *value = self.range(-1.0, 1.0);
            }
        }
        let mut out = [[0.0; N]; N];
        for i in 0..N {
            for j in 0..N {
                out[i][j] = (0..N).map(|k| a[i][k] * a[j][k]).sum::<f64>() * scale;
            }
        }
        out
    }
}

fn pose(rotation: RotationMatrix3, translation: [f64; 3]) -> Se3Transform {
    Se3Transform {
        rotation,
        translation: Translation3 {
            x: translation[0],
            y: translation[1],
            z: translation[2],
        },
    }
}

/// A random lens: pinhole Brown-Conrady or equidistant fisheye, with the
/// coefficients of a real lens (small enough to keep the model well posed).
fn random_calibration(rng: &mut Random, lens_model: LensModel) -> CameraCalibration {
    let fx = rng.range(300.0, 900.0);
    let (k1, k2, k3, k4) = match lens_model {
        LensModel::Pinhole => (
            rng.range(-0.3, 0.3),
            rng.range(-0.1, 0.1),
            rng.range(-0.05, 0.05),
            rng.range(-0.05, 0.05),
        ),
        LensModel::Fisheye => (
            rng.range(-0.1, 0.1),
            rng.range(-0.05, 0.05),
            rng.range(-0.02, 0.02),
            rng.range(-0.02, 0.02),
        ),
    };
    CameraCalibration {
        intrinsics: CameraIntrinsics {
            fx,
            fy: fx * rng.range(0.98, 1.02),
            cx: rng.range(400.0, 900.0),
            cy: rng.range(250.0, 550.0),
            skew: rng.range(-0.5, 0.5),
        },
        distortion: DistortionCoefficients {
            k1,
            k2,
            k3,
            k4,
            k5: rng.range(-0.01, 0.01),
            k6: rng.range(-0.01, 0.01),
            p1: rng.range(-0.002, 0.002),
            p2: rng.range(-0.002, 0.002),
        },
        undistort_iters: 5,
        lens_model,
    }
}

/// A random uncertainty: the corner floor, the tag size, and the intrinsics
/// either estimated, known, or with a correlated covariance.
fn random_uncertainty(rng: &mut Random) -> PoseUncertainty {
    let intrinsics = match (rng.unit() * 3.0) as u32 {
        0 => None,
        1 => Some(IntrinsicsSigma::known()),
        _ => Some(IntrinsicsSigma {
            fx: 0.0,
            fy: 0.0,
            cx: 0.0,
            cy: 0.0,
            distortion: [0.0; 8],
            covariance: Some(rng.spd::<INTRINSIC_PARAMETERS>(1e-4)),
        }),
    };
    PoseUncertainty {
        corner_floor_px: rng.range(0.0, 0.5),
        intrinsics,
        tag_size_rel: rng.range(0.0, 0.01),
        placement_m: rng.range(0.0, 0.02),
        placement_rad: rng.range(0.0, 0.02),
    }
}

/// The largest absolute entry of a 6 x 6 matrix.
fn largest(m: &PoseCovarianceMatrix) -> f64 {
    m.iter().flatten().fold(0.0f64, |acc, v| acc.max(v.abs()))
}

fn assert_agrees(analytic: &PoseCovarianceMatrix, reference: &PoseCovarianceMatrix, what: &str) {
    let scale = largest(reference).max(f64::MIN_POSITIVE);
    let mut worst = 0.0f64;
    for a in 0..6 {
        for b in 0..6 {
            worst = worst.max((analytic[a][b] - reference[a][b]).abs() / scale);
        }
    }
    assert!(
        worst <= TOLERANCE,
        "{what}: analytic and finite-difference covariances differ by {worst:e} relative"
    );
}

// --- The finite-difference reference ------------------------------------

/// The stacked corner pixels of a tag at `camera_from_tag`.
fn reference_square(
    camera_from_tag: Se3Transform,
    side: f64,
    calibration: CameraCalibration,
) -> Option<[f64; 8]> {
    let mut out = [0.0; 8];
    for (k, object) in square_object_corners(side).iter().enumerate() {
        let pixel = project_camera_point(transform_point(&camera_from_tag, *object), calibration)?;
        out[2 * k] = pixel.u;
        out[2 * k + 1] = pixel.v;
    }
    Some(out)
}

fn rotated(delta: [f64; 3], rotation: RotationMatrix3) -> RotationMatrix3 {
    let w = RodriguesVector {
        x: delta[0],
        y: delta[1],
        z: delta[2],
    };
    RotationMatrix3 {
        m: mat3_mul(rodrigues_to_matrix(w).m, rotation.m),
    }
}

fn mat3_mul(a: [[f64; 3]; 3], b: [[f64; 3]; 3]) -> [[f64; 3]; 3] {
    let mut out = [[0.0; 3]; 3];
    for (i, row) in out.iter_mut().enumerate() {
        for (j, value) in row.iter_mut().enumerate() {
            *value = (0..3).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    out
}

/// Gauss-Jordan inverse of a 6 x 6 matrix.
fn reference_invert6(mut m: [[f64; 6]; 6]) -> Option<[[f64; 6]; 6]> {
    let mut inv = [[0.0; 6]; 6];
    for (i, row) in inv.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    for col in 0..6 {
        let pivot = (col..6).max_by(|&a, &b| m[a][col].abs().total_cmp(&m[b][col].abs()))?;
        if m[pivot][col].abs() <= 1e-300 {
            return None;
        }
        m.swap(col, pivot);
        inv.swap(col, pivot);
        let p = m[col][col];
        for value in m[col].iter_mut() {
            *value /= p;
        }
        for value in inv[col].iter_mut() {
            *value /= p;
        }
        for row in 0..6 {
            if row != col {
                let f = m[row][col];
                let (pivot_row, pivot_inv) = (m[col], inv[col]);
                for k in 0..6 {
                    m[row][k] -= f * pivot_row[k];
                    inv[row][k] -= f * pivot_inv[k];
                }
            }
        }
    }
    Some(inv)
}

/// `(J^T J)^-1 J^T R J (J^T J)^-1` for `rows` x 6 `columns` (column-major)
/// and the row-major `rows` x `rows` residual covariance.
fn reference_sandwich(columns: &[Vec<f64>], residual: &[Vec<f64>]) -> Option<PoseCovarianceMatrix> {
    let rows = columns[0].len();
    let mut normal = [[0.0; 6]; 6];
    for i in 0..6 {
        for j in 0..6 {
            normal[i][j] = (0..rows).map(|k| columns[i][k] * columns[j][k]).sum();
        }
    }
    let inverse = reference_invert6(normal)?;
    let mut jtr = vec![[0.0; 6]; rows];
    for k in 0..rows {
        for c in 0..6 {
            jtr[k][c] = (0..rows).map(|l| residual[k][l] * columns[c][l]).sum();
        }
    }
    let mut sandwich = [[0.0; 6]; 6];
    for a in 0..6 {
        for b in 0..6 {
            sandwich[a][b] = (0..rows).map(|k| columns[a][k] * jtr[k][b]).sum();
        }
    }
    let mut out = [[0.0; 6]; 6];
    for a in 0..6 {
        for b in 0..6 {
            out[a][b] = (0..6)
                .map(|k| {
                    (0..6)
                        .map(|l| inverse[a][k] * sandwich[k][l] * inverse[l][b])
                        .sum::<f64>()
                })
                .sum();
        }
    }
    Some(out)
}

/// The single-tag covariance by central differences (the former code).
fn reference_pose_covariance(
    camera_from_tag: Se3Transform,
    side: f64,
    calibration: &CameraCalibration,
    corner_sigma_px: f64,
    uncertainty: &PoseUncertainty,
) -> Option<PoseCovarianceMatrix> {
    const STEP: f64 = 1e-6;
    let project = |delta: [f64; 6]| {
        let rotation = rotated([delta[0], delta[1], delta[2]], camera_from_tag.rotation);
        let t = camera_from_tag.translation;
        let moved = pose(rotation, [t.x + delta[3], t.y + delta[4], t.z + delta[5]]);
        reference_square(moved, side, *calibration)
    };
    let mut columns = vec![vec![0.0; 8]; 6];
    for j in 0..6 {
        let mut plus = [0.0; 6];
        let mut minus = [0.0; 6];
        plus[j] = STEP;
        minus[j] = -STEP;
        let (hi, lo) = (project(plus)?, project(minus)?);
        for k in 0..8 {
            columns[j][k] = (hi[k] - lo[k]) / (2.0 * STEP);
        }
    }
    let floor = uncertainty.corner_floor_px * uncertainty.corner_floor_px;
    let corner = corner_sigma_px * corner_sigma_px + floor;
    let mut residual = vec![vec![0.0; 8]; 8];
    for (k, row) in residual.iter_mut().enumerate() {
        row[k] = corner;
    }
    let add_rank_one = |residual: &mut Vec<Vec<f64>>, g: &[f64], variance: f64| {
        for a in 0..8 {
            for b in 0..8 {
                residual[a][b] += variance * g[a] * g[b];
            }
        }
    };
    if uncertainty.tag_size_rel > 0.0 {
        const SIZE_STEP: f64 = 1e-4;
        let hi = reference_square(camera_from_tag, side * (1.0 + SIZE_STEP), *calibration)?;
        let lo = reference_square(camera_from_tag, side * (1.0 - SIZE_STEP), *calibration)?;
        let g: Vec<f64> = (0..8)
            .map(|k| (hi[k] - lo[k]) / (2.0 * SIZE_STEP))
            .collect();
        add_rank_one(
            &mut residual,
            &g,
            uncertainty.tag_size_rel * uncertainty.tag_size_rel,
        );
    }
    let intrinsics = uncertainty
        .intrinsics
        .unwrap_or_else(|| IntrinsicsSigma::estimated(calibration));
    let sigma = intrinsics.covariance_matrix();
    let mut sensitivities = vec![vec![0.0; 8]; INTRINSIC_PARAMETERS];
    for (param, g) in sensitivities.iter_mut().enumerate() {
        let step = intrinsic_step(param);
        let hi = reference_square(
            camera_from_tag,
            side,
            shift_intrinsic_parameter(calibration, param, step),
        )?;
        let lo = reference_square(
            camera_from_tag,
            side,
            shift_intrinsic_parameter(calibration, param, -step),
        )?;
        for k in 0..8 {
            g[k] = (hi[k] - lo[k]) / (2.0 * step);
        }
    }
    for p in 0..INTRINSIC_PARAMETERS {
        for q in 0..INTRINSIC_PARAMETERS {
            for a in 0..8 {
                for b in 0..8 {
                    residual[a][b] += sigma[p][q] * sensitivities[p][a] * sensitivities[q][b];
                }
            }
        }
    }
    reference_sandwich(&columns, &residual)
}

/// The multi-tag covariance by central differences (the former code): the
/// stacked corners of the inlier tags, each tag's size and placement
/// differenced in turn, and the shared intrinsics.
fn reference_multi_covariance(
    pose: &MultiTagPose,
    known_tags: &KnownTagPoses,
    calibration: &CameraCalibration,
    corner_sigma_px: f64,
    uncertainty: &PoseUncertainty,
) -> Option<PoseCovarianceMatrix> {
    let mut tags: Vec<ReferenceTag> = Vec::new();
    for tag in pose.tags.iter().filter(|tag| tag.inlier) {
        let known = known_tags.tag(tag.id)?;
        let placement = known.placement.unwrap_or_else(|| {
            placement_sigma_covariance(
                known.reference_from_tag,
                uncertainty.placement_m,
                uncertainty.placement_rad,
            )
        });
        tags.push((known.side, known.reference_from_tag, placement));
    }
    let camera = pose.camera_from_reference;
    const STEP: f64 = 1e-6;
    let rows = 8 * tags.len();
    let mut columns = vec![vec![0.0; rows]; 6];
    for j in 0..6 {
        let mut plus = [0.0; 6];
        let mut minus = [0.0; 6];
        plus[j] = STEP;
        minus[j] = -STEP;
        let hi = stacked_with_camera(&tags, perturbed_reference(camera, plus), calibration)?;
        let lo = stacked_with_camera(&tags, perturbed_reference(camera, minus), calibration)?;
        for k in 0..rows {
            columns[j][k] = (hi[k] - lo[k]) / (2.0 * STEP);
        }
    }
    let floor = uncertainty.corner_floor_px * uncertainty.corner_floor_px;
    let corner = corner_sigma_px * corner_sigma_px + floor;
    let mut residual = vec![vec![0.0; rows]; rows];
    for (k, row) in residual.iter_mut().enumerate() {
        row[k] = corner;
    }
    let add_rank_one = |residual: &mut Vec<Vec<f64>>, g: &[f64], variance: f64| {
        for a in 0..g.len() {
            for b in 0..g.len() {
                residual[a][b] += variance * g[a] * g[b];
            }
        }
    };
    for k in 0..tags.len() {
        if uncertainty.tag_size_rel > 0.0 {
            const SIZE_STEP: f64 = 1e-4;
            let hi = stacked_size(&tags, camera, calibration, k, SIZE_STEP)?;
            let lo = stacked_size(&tags, camera, calibration, k, -SIZE_STEP)?;
            let g: Vec<f64> = (0..rows)
                .map(|r| (hi[r] - lo[r]) / (2.0 * SIZE_STEP))
                .collect();
            add_rank_one(
                &mut residual,
                &g,
                uncertainty.tag_size_rel * uncertainty.tag_size_rel,
            );
        }
        let covariance = tags[k].2;
        if covariance.iter().flatten().any(|&v| v != 0.0) {
            const PLACEMENT_STEP: f64 = 1e-3;
            let mut gradients = vec![vec![0.0; rows]; 6];
            for axis in 0..6 {
                let mut plus = [0.0; 6];
                let mut minus = [0.0; 6];
                plus[axis] = PLACEMENT_STEP;
                minus[axis] = -PLACEMENT_STEP;
                let hi = placed_corners(&tags, camera, calibration, k, plus)?;
                let lo = placed_corners(&tags, camera, calibration, k, minus)?;
                for r in 0..rows {
                    gradients[axis][r] = (hi[r] - lo[r]) / (2.0 * PLACEMENT_STEP);
                }
            }
            for p in 0..6 {
                for q in 0..6 {
                    for a in 0..rows {
                        for b in 0..rows {
                            residual[a][b] += covariance[p][q] * gradients[p][a] * gradients[q][b];
                        }
                    }
                }
            }
        }
    }
    let intrinsics = uncertainty
        .intrinsics
        .unwrap_or_else(|| IntrinsicsSigma::estimated(calibration));
    let sigma = intrinsics.covariance_matrix();
    let mut sensitivities = vec![vec![0.0; rows]; INTRINSIC_PARAMETERS];
    for (param, g) in sensitivities.iter_mut().enumerate() {
        let step = intrinsic_step(param);
        let hi = stacked_with_camera(
            &tags,
            camera,
            &shift_intrinsic_parameter(calibration, param, step),
        )?;
        let lo = stacked_with_camera(
            &tags,
            camera,
            &shift_intrinsic_parameter(calibration, param, -step),
        )?;
        for r in 0..rows {
            g[r] = (hi[r] - lo[r]) / (2.0 * step);
        }
    }
    for p in 0..INTRINSIC_PARAMETERS {
        for q in 0..INTRINSIC_PARAMETERS {
            for a in 0..rows {
                for b in 0..rows {
                    residual[a][b] += sigma[p][q] * sensitivities[p][a] * sensitivities[q][b];
                }
            }
        }
    }
    reference_sandwich(&columns, &residual)
}

type ReferenceTag = (f64, Se3Transform, [[f64; 6]; 6]);

fn stacked_with_camera(
    tags: &[ReferenceTag],
    camera: Se3Transform,
    calibration: &CameraCalibration,
) -> Option<Vec<f64>> {
    let mut out = Vec::new();
    for (side, reference_from_tag, _) in tags {
        out.extend(reference_square(
            se3_compose(camera, *reference_from_tag),
            *side,
            *calibration,
        )?);
    }
    Some(out)
}

fn placed_corners(
    tags: &[ReferenceTag],
    camera: Se3Transform,
    calibration: &CameraCalibration,
    placed: usize,
    delta: [f64; 6],
) -> Option<Vec<f64>> {
    let mut out = Vec::new();
    for (k, (side, reference_from_tag, _)) in tags.iter().enumerate() {
        let tag_pose = if k == placed {
            left_perturbed(*reference_from_tag, delta)
        } else {
            *reference_from_tag
        };
        out.extend(reference_square(
            se3_compose(camera, tag_pose),
            *side,
            *calibration,
        )?);
    }
    Some(out)
}

fn stacked_size(
    tags: &[ReferenceTag],
    camera: Se3Transform,
    calibration: &CameraCalibration,
    sized: usize,
    relative: f64,
) -> Option<Vec<f64>> {
    let mut out = Vec::new();
    for (k, (side, reference_from_tag, _)) in tags.iter().enumerate() {
        let scale = if k == sized { 1.0 + relative } else { 1.0 };
        out.extend(reference_square(
            se3_compose(camera, *reference_from_tag),
            side * scale,
            *calibration,
        )?);
    }
    Some(out)
}

/// `camera_from_reference` with the rotation perturbed on the left and the
/// translation added (the joint solve's camera convention).
fn perturbed_reference(camera: Se3Transform, delta: [f64; 6]) -> Se3Transform {
    let rotation = rotated([delta[0], delta[1], delta[2]], camera.rotation);
    let t = camera.translation;
    pose(rotation, [t.x + delta[3], t.y + delta[4], t.z + delta[5]])
}

/// A tag pose moved by the left perturbation `delta` (rotation first).
fn left_perturbed(tag: Se3Transform, delta: [f64; 6]) -> Se3Transform {
    let rotation = rotated([delta[0], delta[1], delta[2]], tag.rotation);
    let t = tag.translation;
    pose(
        rotation,
        [
            t.x + delta[1] * t.z - delta[2] * t.y + delta[3],
            t.y + delta[2] * t.x - delta[0] * t.z + delta[4],
            t.z + delta[0] * t.y - delta[1] * t.x + delta[5],
        ],
    )
}

// --- The checks ----------------------------------------------------------

#[test]
fn single_tag_covariance_matches_finite_differences() {
    let mut rng = Random(0x9E37_79B9_7F4A_7C15);
    for trial in 0..TRIALS {
        let lens_model = if trial % 2 == 0 {
            LensModel::Pinhole
        } else {
            LensModel::Fisheye
        };
        let calibration = random_calibration(&mut rng, lens_model);
        let uncertainty = random_uncertainty(&mut rng);
        let side = rng.range(0.05, 0.5);
        let z = rng.range(0.6, 6.0);
        let camera_from_tag = pose(
            rng.rotation(1.2),
            [rng.range(-0.4, 0.4) * z, rng.range(-0.4, 0.4) * z, z],
        );
        let sigma = rng.range(0.1, 2.0);
        let analytic =
            pose_covariance_with(camera_from_tag, side, &calibration, sigma, &uncertainty)
                .expect("analytic covariance");
        let reference =
            reference_pose_covariance(camera_from_tag, side, &calibration, sigma, &uncertainty)
                .expect("finite-difference covariance");
        assert_agrees(
            &analytic,
            &reference,
            &format!("single trial {trial} ({lens_model:?})"),
        );
    }
}

/// `count` tags on random placements of the reference frame, the camera
/// seeing all of them, and the joint pose with every tag an inlier.
fn random_multi(rng: &mut Random, count: usize) -> (MultiTagPose, KnownTagPoses) {
    let mut known = Vec::new();
    for id in 0..count {
        let z = rng.range(-0.3, 0.3);
        let tag_from = pose(
            rng.rotation(3.0),
            [rng.range(-0.6, 0.6), rng.range(-0.6, 0.6), z],
        );
        let mut tag = KnownTag::new(id as u32, rng.range(0.05, 0.4), tag_from);
        if rng.unit() < 0.7 {
            tag.placement = Some(rng.spd::<6>(1e-4));
        }
        known.push(tag);
    }
    let known = KnownTagPoses::new(known);
    let camera_from_reference = pose(
        rng.rotation(0.8),
        [
            rng.range(-0.2, 0.2),
            rng.range(-0.2, 0.2),
            rng.range(2.0, 6.0),
        ],
    );
    let tags = known
        .tags
        .iter()
        .map(|tag| {
            let camera_from_tag = se3_compose(camera_from_reference, tag.reference_from_tag);
            MultiTagTagPose {
                id: tag.id,
                single: SquarePoseSolution {
                    best: PoseCandidate {
                        camera_from_object: camera_from_tag,
                        rms_px: 0.0,
                    },
                    alternative: None,
                    ambiguity: 0.0,
                },
                camera_from_tag,
                rms_px: 0.0,
                inlier: true,
            }
        })
        .collect();
    let pose = MultiTagPose {
        status: CalibrationStatus::Calibrated,
        valid: true,
        camera_from_reference,
        reference_from_camera: se3_inverse(camera_from_reference),
        reference_from_rig: None,
        rms_px: 0.0,
        inlier_tags: count as u32,
        ambiguity: 0.0,
        unknown_tags: 0,
        unsolved_tags: 0,
        tags,
        ..Default::default()
    };
    (pose, known)
}

#[test]
fn multi_tag_covariance_matches_finite_differences() {
    let mut rng = Random(0x0123_4567_89AB_CDEF);
    let mut scratch = MultiTagCovarianceScratch::default();
    for trial in 0..TRIALS {
        let lens_model = if trial % 2 == 0 {
            LensModel::Pinhole
        } else {
            LensModel::Fisheye
        };
        let calibration = random_calibration(&mut rng, lens_model);
        let uncertainty = random_uncertainty(&mut rng);
        let count = 1 + (trial % 4);
        let (pose, known) = random_multi(&mut rng, count);
        let sigma = rng.range(0.1, 2.0);
        let analytic = multi_tag_covariance_with(&pose, &known, &calibration, sigma, &uncertainty)
            .expect("analytic covariance");
        let reference =
            reference_multi_covariance(&pose, &known, &calibration, sigma, &uncertainty)
                .expect("finite-difference covariance");
        assert_agrees(
            &analytic,
            &reference,
            &format!("multi trial {trial} ({count} tags, {lens_model:?})"),
        );
        let reused = multi_tag_covariance_with_scratch(
            &pose,
            &known,
            &calibration,
            sigma,
            &uncertainty,
            &mut scratch,
        )
        .expect("scratch covariance");
        assert_eq!(reused, analytic, "the scratch form is the same covariance");
    }
}
