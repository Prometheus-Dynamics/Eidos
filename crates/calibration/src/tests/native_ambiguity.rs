//! The same projection can have a very small residual on the wrong branch.
//! The corner uncertainty comes from the observation process, independently
//! of that residual. Exercise the camera and rig outputs as well as IPPE.

use super::*;

fn camera(lens_model: LensModel) -> CameraCalibration {
    CameraCalibration {
        intrinsics: CameraIntrinsics::new(576.6, 576.6, 639.5, 399.5),
        lens_model,
        distortion: DistortionCoefficients::default(),
        undistort_iters: 5,
    }
}

fn one_tag() -> MultiTagPoseSolver {
    MultiTagPoseSolver::new(
        KnownTagPoses::new(vec![KnownTag::new(1, 0.1651, se3_identity())]),
        MultiTagPoseConfig::default(),
    )
}

#[test]
fn independent_corner_noise_flags_mirrors_with_small_residuals() {
    // Projections at 2 m (20 and 30 degrees) and 3 m (65 degrees),
    // perturbed by 0.6 px per coordinate. The wrong branch wins all three.
    let cases = [
        (
            LensModel::Pinhole,
            20.0_f64,
            [
                [618.0418333100256, 375.30262840583106],
                [662.555631051361, 375.9688411697177],
                [661.8909296956565, 423.0305549845734],
                [616.8599383596955, 423.8404537800799],
            ],
        ),
        (
            LensModel::Pinhole,
            30.0,
            [
                [619.7033509635601, 375.73063710363914],
                [660.2725849318538, 377.1979281927997],
                [660.4213868464182, 423.07450261375595],
                [619.2928904515114, 423.3229941025749],
            ],
        ),
        (
            LensModel::Fisheye,
            65.0,
            [
                [633.6159547422343, 383.1263084874279],
                [646.4558524794143, 384.0433332021698],
                [646.3103860679164, 414.6963502081993],
                [633.7764423474559, 415.1667842061363],
            ],
        ),
    ];
    let mut solver = one_tag();
    let mut out = MultiTagPose::default();
    let ext = CameraExtrinsics::new(se3_identity());
    for (lens, turn, pixels) in cases {
        let cal = camera(lens);
        let corners = pixels.map(|[u, v]| PixelCoordinate { u, v });
        let obs = [TagCorners { id: 1, corners }];
        let solve = |sigma| {
            solve_square_pnp_with_corner_sigma(
                &corners,
                0.1651,
                &cal,
                PnpRefineConfig::DEFAULT,
                sigma,
            )
            .unwrap()
        };
        let original = solve_square_pnp(&corners, 0.1651, &cal, PnpRefineConfig::DEFAULT).unwrap();
        assert_eq!(original, solve(0.3));
        let adjusted = solve(0.6);
        assert_eq!(adjusted.best, original.best);
        assert_eq!(adjusted.alternative, original.alternative);
        let half = 0.5 * turn.to_radians();
        let truth = rotation_matrix_from_quaternion(Quaternion {
            w: half.cos(),
            x: 0.0,
            y: half.sin(),
            z: 0.0,
        });
        let error = |p: PoseCandidate| {
            rotation_angle_between(&truth, &p.camera_from_object.rotation).to_degrees()
        };
        assert!(error(adjusted.best) > 30.0 && error(adjusted.alternative.unwrap()) < 5.0);
        assert!(adjusted.best.rms_px < 0.2);
        assert!(original.ambiguity < 0.4 && adjusted.ambiguity >= 0.4);
        // The joint mirror check can independently refuse a solved pair.
        // Measuring the corner noise must not change its geometry or verdict.
        let accepted = solver.solve_with_corner_sigma_into(&obs, &cal, Some(&ext), 0.6, &mut out);
        assert_eq!(accepted, out.valid);
        assert_eq!(accepted, out.mirror != MirrorStatus::Ambiguous);
        let mirror = out.mirror;
        let alternative = out.alternative;
        let pose = out.reference_from_rig;
        assert_eq!(out.ambiguity, adjusted.ambiguity);
        assert_eq!(out.tags[0].single, adjusted);
        assert!(out.reference_from_rig.is_some());
        assert_eq!(
            solver.solve_into(&obs, &cal, Some(&ext), &mut out),
            accepted
        );
        assert_eq!(out.mirror, mirror);
        assert_eq!(out.alternative, alternative);
        assert_eq!(out.reference_from_rig, pose);
        assert_eq!(out.ambiguity, original.ambiguity);
        for invalid in [
            f64::NAN,
            f64::INFINITY,
            0.0,
            -0.2,
            f64::MAX,
            f64::MIN_POSITIVE,
        ] {
            assert!(!solver.solve_with_corner_sigma_into(
                &obs,
                &cal,
                Some(&ext),
                invalid,
                &mut out
            ));
            assert!(!out.valid && out.tags.is_empty() && out.reference_from_rig.is_none());
            assert_eq!(out.mirror, MirrorStatus::Unique);
            assert!(out.alternative.is_none());
        }
    }
}

#[test]
fn measured_precision_separates_a_clear_branch_without_moving_the_pose() {
    let cal = camera(LensModel::Pinhole);
    let angle = 15_f64.to_radians();
    let truth = Se3Transform {
        rotation: rotation_matrix_from_quaternion(Quaternion {
            w: angle.cos(),
            x: 0.0,
            y: angle.sin(),
            z: 0.0,
        }),
        translation: Translation3 {
            x: 0.0,
            y: 0.0,
            z: 2.0,
        },
    };
    let corners = square_object_corners(0.1651)
        .map(|p| project_camera_point_checked(transform_point(&truth, p), &cal).unwrap());
    let solve = |sigma| {
        solve_square_pnp_with_corner_sigma(&corners, 0.1651, &cal, PnpRefineConfig::DEFAULT, sigma)
            .unwrap()
    };
    let precise = solve(0.1);
    let assumed = solve(0.3);
    assert_eq!(precise.best, assumed.best);
    assert_eq!(precise.alternative, assumed.alternative);
    assert!(
        precise.ambiguity < 0.2 && assumed.ambiguity > 0.2,
        "{} vs {}",
        precise.ambiguity,
        assumed.ambiguity
    );
    assert!(
        rotation_angle_between(&precise.best.camera_from_object.rotation, &truth.rotation) < 1e-6
    );
}
