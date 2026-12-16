//! `undistort_iter` stops at a bit-exact fixed point; its result must equal
//! running every requested step, for every iteration count and lens model.

use crate::{DistortionCoefficients, LensModel, Point2, distort_norm, undistort_iter};

fn all_steps(
    distorted: Point2,
    dist: DistortionCoefficients,
    lens: LensModel,
    iters: u8,
) -> Point2 {
    let mut point = distorted;
    for _ in 0..iters.clamp(1, 32) {
        let projected = distort_norm(point, dist, lens);
        point.x -= projected.x - distorted.x;
        point.y -= projected.y - distorted.y;
    }
    point
}

fn lenses() -> [(LensModel, DistortionCoefficients); 3] {
    let radial = DistortionCoefficients {
        k1: -0.28,
        k2: 0.09,
        p1: 0.0012,
        p2: -0.0008,
        k3: -0.012,
        ..Default::default()
    };
    let fisheye = DistortionCoefficients {
        k1: 0.05,
        k2: -0.01,
        k3: 0.004,
        k4: -0.001,
        ..Default::default()
    };
    [
        (LensModel::Pinhole, radial),
        (LensModel::Fisheye, fisheye),
        (LensModel::Pinhole, DistortionCoefficients::default()),
    ]
}

#[test]
fn early_stop_matches_every_step_bit_for_bit() {
    let mut odd = vec![
        Point2 { x: 0.0, y: -0.0 },
        Point2 {
            x: f64::NAN,
            y: 0.1,
        },
        Point2 {
            x: f64::INFINITY,
            y: 0.0,
        },
        Point2 {
            x: 1e-300,
            y: -1e-300,
        },
        Point2 { x: 3.0, y: -2.5 },
    ];
    for j in -40..=40 {
        for i in -50..=50 {
            odd.push(Point2 {
                x: i as f64 * 0.0213,
                y: j as f64 * 0.0197,
            });
        }
    }
    for (lens, dist) in lenses() {
        for &p in &odd {
            for iters in [0u8, 1, 2, 3, 5, 10, 20, 32, 33, 255] {
                let got = undistort_iter(p, dist, lens, iters);
                let want = all_steps(p, dist, lens, iters);
                assert_eq!(
                    (got.x.to_bits(), got.y.to_bits()),
                    (want.x.to_bits(), want.y.to_bits()),
                    "{lens:?} {p:?} iters {iters}"
                );
            }
        }
    }
}
