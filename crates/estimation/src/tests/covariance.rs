//! Pose covariance mapped from the camera's to the reference frame.

use crate::{pose_sigma, reference_pose_covariance};
use eidos_calibration::{Se3Transform, Translation3, se3_identity, se3_inverse};

fn diagonal(values: [f64; 6]) -> [[f64; 6]; 6] {
    let mut m = [[0.0; 6]; 6];
    for (i, v) in values.into_iter().enumerate() {
        m[i][i] = v;
    }
    m
}

#[test]
fn translation_spread_picks_up_the_rotation_it_is_levered_by() {
    // Camera at (0, 0, 2) looking along the reference: the reference pose
    // is the inverse, so its translation is -(0, 0, 2) with identity rotation.
    // A camera rotation about x or y swings it by 2 m, so those rotation
    // spreads add to the translation's across x and y; z is unaffected.
    let camera = Se3Transform {
        rotation: se3_identity().rotation,
        translation: Translation3 {
            x: 0.0,
            y: 0.0,
            z: 2.0,
        },
    };
    let reference = se3_inverse(camera);
    let cov = diagonal([1e-6, 4e-6, 9e-6, 1e-4, 4e-4, 9e-4]);
    let out = reference_pose_covariance(&cov, &reference);
    assert!((out[3][3] - (1e-4 + 4.0 * 4e-6)).abs() < 1e-12, "{out:?}");
    assert!((out[4][4] - (4e-4 + 4.0 * 1e-6)).abs() < 1e-12, "{out:?}");
    assert!((out[5][5] - 9e-4).abs() < 1e-12, "{out:?}");
    let sigma = pose_sigma(&out);
    assert!((sigma.position_m[2] - 0.03).abs() < 1e-9, "{sigma:?}");
    assert!((sigma.rotation_deg[1] - (4e-6f64).sqrt().to_degrees()).abs() < 1e-9);
}

#[test]
fn rotation_spread_at_the_origin_is_the_same_in_either_frame() {
    let out = reference_pose_covariance(
        &diagonal([1e-4, 4e-4, 9e-4, 0.0, 0.0, 0.0]),
        &se3_identity(),
    );
    assert!((out[1][1] - 4e-4).abs() < 1e-12);
    assert!((out[2][2] - 9e-4).abs() < 1e-12);
}
