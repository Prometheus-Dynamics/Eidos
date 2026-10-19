//! Synthetic ground truth for the solver: scenes, noise and error measures.

mod bundle;
mod covariance;
mod degenerate;
mod hypothesis;
mod jacobians;
mod linalg;
mod pose_graph;
mod sim3_graph;

use eidos_calibration::{
    CameraCalibration, CameraIntrinsics, DistortionCoefficients, LensModel, RotationMatrix3,
    Se3Transform, Translation3, se3_compose, se3_exp, se3_inverse, se3_log,
};

/// SplitMix64 with Box-Muller normals: deterministic across platforms.
pub(crate) struct Rng(u64);

impl Rng {
    pub(crate) fn new(seed: u64) -> Self {
        Self(seed)
    }

    pub(crate) fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// Uniform in `[0, 1)`.
    pub(crate) fn uniform(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    pub(crate) fn range(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.uniform()
    }

    pub(crate) fn normal(&mut self) -> f64 {
        let u1 = self.uniform().max(1e-300);
        let u2 = self.uniform();
        (-2.0 * u1.ln()).sqrt() * (2.0 * core::f64::consts::PI * u2).cos()
    }

    pub(crate) fn normal6(&mut self, translation_sigma: f64, rotation_sigma: f64) -> [f64; 6] {
        let t = translation_sigma;
        let r = rotation_sigma;
        [
            t * self.normal(),
            t * self.normal(),
            t * self.normal(),
            r * self.normal(),
            r * self.normal(),
            r * self.normal(),
        ]
    }
}

pub(crate) fn pose(xi: [f64; 6]) -> Se3Transform {
    se3_exp(xi)
}

/// `pose exp(delta)`.
pub(crate) fn perturb(pose: Se3Transform, delta: [f64; 6]) -> Se3Transform {
    se3_compose(pose, se3_exp(delta))
}

pub(crate) fn relative(a: &Se3Transform, b: &Se3Transform) -> Se3Transform {
    se3_compose(se3_inverse(*a), *b)
}

/// Translation distance and rotation angle between two poses.
pub(crate) fn pose_error(a: &Se3Transform, b: &Se3Transform) -> (f64, f64) {
    let d = [
        a.translation.x - b.translation.x,
        a.translation.y - b.translation.y,
        a.translation.z - b.translation.z,
    ];
    let xi = se3_log(relative(a, b));
    (
        (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt(),
        (xi[3] * xi[3] + xi[4] * xi[4] + xi[5] * xi[5]).sqrt(),
    )
}

pub(crate) fn rms(values: impl Iterator<Item = f64>) -> f64 {
    let (mut sum, mut n) = (0.0, 0usize);
    for v in values {
        sum += v * v;
        n += 1;
    }
    (sum / n.max(1) as f64).sqrt()
}

/// A 1280x800 pinhole camera with Brown-Conrady distortion.
pub(crate) fn pinhole() -> CameraCalibration {
    CameraCalibration {
        intrinsics: CameraIntrinsics::new(700.0, 702.0, 640.5, 399.0),
        distortion: DistortionCoefficients {
            k1: -0.12,
            k2: 0.03,
            p1: 0.0005,
            p2: -0.0003,
            ..DistortionCoefficients::default()
        },
        undistort_iters: 10,
        lens_model: LensModel::Pinhole,
    }
}

/// A 1280x800 equidistant fisheye camera.
pub(crate) fn fisheye() -> CameraCalibration {
    CameraCalibration {
        intrinsics: CameraIntrinsics::new(380.0, 380.0, 640.0, 400.0),
        distortion: DistortionCoefficients {
            k1: 0.05,
            k2: -0.01,
            k3: 0.002,
            k4: -0.0004,
            ..DistortionCoefficients::default()
        },
        undistort_iters: 10,
        lens_model: LensModel::Fisheye,
    }
}

pub(crate) fn translation(x: f64, y: f64, z: f64) -> Se3Transform {
    Se3Transform {
        rotation: RotationMatrix3 {
            m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        },
        translation: Translation3 { x, y, z },
    }
}
