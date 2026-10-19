//! A temporal depth filter: one depth seed per pixel of the current
//! keyframe, carried from keyframe to keyframe and refined by each new
//! depth map (Vogiatzis and Hernandez, "Video-based, real-time multi-view
//! stereo", 2011; the depth filter of SVO and REMODE).
//!
//! A seed is a Gaussian depth `mu` with variance `s2` and an inlier ratio
//! `a / (a + b)` (a Beta prior). Each measurement `x` with variance `tau2`
//! mixes an inlier Gaussian around `mu` and a uniform outlier over the depth
//! range; the posterior is a two-component mixture, moment-matched back to
//! one Gaussian. Seeds move with the camera: a seed's point is projected
//! into the next keyframe, and its variance scales with the depth change.
//! Only converged seeds (relative deviation and inlier ratio above their
//! thresholds) become output depth; the rest are left out.

use alloc::vec::Vec;

use eidos_calibration::{
    CameraCalibration, Point3, Se3Transform, project_camera_point_checked, se3_compose, se3_inverse,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

use crate::EidosResult;
use crate::depth_map::{DepthMap, Rays};
use crate::sweep::transform;

/// Settings of [`DepthFilter`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DepthFilterConfig {
    /// Nearest and farthest depth of the uniform outlier model.
    pub min_depth: f64,
    pub max_depth: f64,
    /// Standard deviation of a measurement, relative to its depth.
    pub measurement_rel: f64,
    /// Standard deviation of a new seed, relative to its depth.
    pub init_rel: f64,
    /// Beta prior of the inlier ratio (both shapes).
    pub prior_shape: f32,
    /// A seed converges when its deviation is below this share of its depth.
    pub converged_rel: f64,
    /// ... and its inlier ratio is at least this.
    pub min_inlier: f32,
}

impl Default for DepthFilterConfig {
    fn default() -> Self {
        Self {
            min_depth: 0.3,
            max_depth: 8.0,
            measurement_rel: 0.03,
            init_rel: 0.15,
            prior_shape: 10.0,
            converged_rel: 0.02,
            min_inlier: 0.7,
        }
    }
}

/// One pixel's seed. An empty seed has `mu == 0`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Seed {
    mu: f32,
    s2: f32,
    a: f32,
    b: f32,
    /// Measurements folded in (saturating).
    n: u8,
}

/// The per-pixel depth filter of one camera (see the module docs).
#[derive(Clone, Debug, Default)]
pub struct DepthFilter {
    config: DepthFilterConfig,
    rays: Rays,
    seeds: Vec<Seed>,
    scratch: Vec<Seed>,
    /// The pose of the keyframe the seeds are in.
    pose: Option<Se3Transform>,
    width: usize,
    height: usize,
}

impl DepthFilter {
    pub fn new(config: DepthFilterConfig) -> Self {
        Self {
            config,
            ..Self::default()
        }
    }

    pub fn config(&self) -> &DepthFilterConfig {
        &self.config
    }

    /// Forgets every seed.
    pub fn reset(&mut self) {
        self.pose = None;
        self.seeds.clear();
    }

    /// Carries the seeds into the keyframe at `reference_from_camera` and
    /// folds in `map`'s depths (the keyframe's own measurement). Pixels
    /// without depth in `map` keep their carried seed.
    pub fn update(
        &mut self,
        calibration: &CameraCalibration,
        reference_from_camera: Se3Transform,
        map: &DepthMap,
    ) -> EidosResult<()> {
        let (width, height) = (map.width(), map.height());
        if (width, height) != (self.width, self.height) {
            self.reset();
            self.width = width;
            self.height = height;
        }
        self.rays.update(calibration, width, height);
        if let (Some(previous), false) = (self.pose, self.seeds.is_empty()) {
            self.carry(calibration, previous, reference_from_camera);
        } else {
            self.seeds.clear();
            self.seeds.resize(width * height, Seed::default());
        }
        self.pose = Some(reference_from_camera);
        let config = self.config;
        let range = (config.max_depth - config.min_depth).max(1e-6) as f32;
        let uniform = 1.0 / range;
        for (seed, &d) in self.seeds.iter_mut().zip(&map.depth) {
            if d <= 0.0 {
                continue;
            }
            let x = d;
            let tau2 = (config.measurement_rel as f32 * x).powi(2);
            if seed.mu <= 0.0 {
                *seed = Seed {
                    mu: x,
                    s2: (config.init_rel as f32 * x).powi(2),
                    a: config.prior_shape,
                    b: config.prior_shape,
                    n: 1,
                };
                continue;
            }
            // Inlier and outlier responsibilities of the measurement.
            let (mu, s2) = (seed.mu as f64, seed.s2 as f64);
            let (xf, tau2f) = (x as f64, tau2 as f64);
            let pi = f64::from(seed.a / (seed.a + seed.b));
            let var = s2 + tau2f;
            let gauss = (-(xf - mu) * (xf - mu) / (2.0 * var)).exp()
                / (2.0 * core::f64::consts::PI * var).sqrt();
            let c1 = pi * gauss;
            let c2 = (1.0 - pi) * f64::from(uniform);
            let norm = c1 + c2;
            if !(norm > 0.0 && norm.is_finite()) {
                continue;
            }
            let (c1, c2) = (c1 / norm, c2 / norm);
            // Moments of the inlier component (fused with the seed) and of
            // the outlier one (the seed unchanged), moment-matched.
            let mu1 = (xf * s2 + mu * tau2f) / var;
            let s1 = s2 * tau2f / var;
            let mean = c1 * mu1 + c2 * mu;
            let spread = c1 * (s1 + mu1 * mu1) + c2 * (s2 + mu * mu) - mean * mean;
            seed.mu = mean as f32;
            seed.s2 = spread.max(1e-12) as f32;
            seed.a += c1 as f32;
            seed.b += (1.0 - c1) as f32;
            seed.n = seed.n.saturating_add(1);
        }
        Ok(())
    }

    /// Writes into `out` the depth of every converged seed (the
    /// measurement's pixel-wise mean), with the inlier ratio as confidence
    /// and the measurement count as views; other pixels stay empty.
    pub fn converged(&self, out: &mut DepthMap) {
        out.reset(self.width, self.height);
        let config = self.config;
        for (i, seed) in self.seeds.iter().enumerate() {
            if seed.mu <= 0.0 {
                continue;
            }
            let ratio = seed.a / (seed.a + seed.b);
            let deviation = f64::from(seed.s2.sqrt()) / f64::from(seed.mu);
            if deviation <= config.converged_rel && ratio >= config.min_inlier {
                out.depth[i] = seed.mu;
                out.confidence[i] = ratio;
                out.views[i] = seed.n;
            }
        }
    }

    /// Moves the seeds of the keyframe at `previous` into the keyframe at
    /// `next`: each seed's point is projected into the new view and keeps
    /// the lowest variance where two land on one pixel.
    fn carry(
        &mut self,
        calibration: &CameraCalibration,
        previous: Se3Transform,
        next: Se3Transform,
    ) {
        let (width, height) = (self.width, self.height);
        let next_from_previous = se3_compose(se3_inverse(next), previous);
        self.scratch.clear();
        self.scratch.resize(width * height, Seed::default());
        let (max_x, max_y) = ((width - 1) as f64, (height - 1) as f64);
        for (i, seed) in self.seeds.iter().enumerate() {
            if seed.mu <= 0.0 {
                continue;
            }
            let ray = self.rays.rays[i];
            if !ray[0].is_finite() {
                continue;
            }
            let mu = f64::from(seed.mu);
            let point = Point3 {
                x: ray[0] * mu,
                y: ray[1] * mu,
                z: mu,
            };
            let moved = transform(&next_from_previous, point);
            if moved.z <= 0.0 {
                continue;
            }
            let Some(pixel) = project_camera_point_checked(moved, calibration) else {
                continue;
            };
            let (u, v) = (pixel.u.round(), pixel.v.round());
            if !(u >= 0.0 && v >= 0.0 && u <= max_x && v <= max_y) {
                continue;
            }
            let j = v as usize * width + u as usize;
            let scale = (moved.z / mu) as f32;
            let candidate = Seed {
                mu: moved.z as f32,
                s2: seed.s2 * scale * scale,
                ..*seed
            };
            let slot = &mut self.scratch[j];
            if slot.mu <= 0.0 || candidate.s2 < slot.s2 {
                *slot = candidate;
            }
        }
        core::mem::swap(&mut self.seeds, &mut self.scratch);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eidos_calibration::{
        CameraIntrinsics, DistortionCoefficients, LensModel, RotationMatrix3, Translation3,
    };

    /// A 160 x 120 pinhole camera without distortion.
    fn pinhole() -> (CameraCalibration, usize, usize) {
        (
            CameraCalibration {
                intrinsics: CameraIntrinsics {
                    fx: 300.0,
                    fy: 300.0,
                    cx: 79.5,
                    cy: 59.5,
                    skew: 0.0,
                },
                distortion: DistortionCoefficients::default(),
                undistort_iters: 10,
                lens_model: LensModel::Pinhole,
            },
            160,
            120,
        )
    }

    fn identity() -> Se3Transform {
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

    /// A map of `width x height` pixels, every one at depth `d`.
    fn flat(width: usize, height: usize, d: f32) -> DepthMap {
        let mut map = DepthMap::new();
        map.reset(width, height);
        map.depth.fill(d);
        map
    }

    #[test]
    fn converges_on_a_steady_depth_and_ignores_one_outlier() {
        let (calibration, width, height) = pinhole();
        let mut filter = DepthFilter::new(DepthFilterConfig::default());
        let mut out = DepthMap::new();
        let pose = identity();
        // Seeds start at an inlier ratio of one half and need about 15
        // consistent keyframes to pass 0.7.
        for _ in 0..16 {
            filter
                .update(&calibration, pose, &flat(width, height, 2.0))
                .unwrap();
        }
        // One wild measurement at the centre pixel must not break it.
        let mut outlier = flat(width, height, 2.0);
        let centre = (height / 2) * width + width / 2;
        outlier.depth[centre] = 5.0;
        filter.update(&calibration, pose, &outlier).unwrap();
        filter.converged(&mut out);
        assert!(
            out.depth
                .iter()
                .all(|&d| d == 0.0 || (d - 2.0).abs() < 0.02)
        );
        assert!(out.coverage() > 0.99, "coverage {}", out.coverage());
        assert_eq!(
            out.depth[centre], 0.0,
            "the outlier pixel stays unconverged"
        );
    }

    #[test]
    fn a_single_measurement_does_not_converge() {
        let (calibration, width, height) = pinhole();
        let mut filter = DepthFilter::new(DepthFilterConfig::default());
        let mut out = DepthMap::new();
        filter
            .update(&calibration, identity(), &flat(width, height, 2.0))
            .unwrap();
        filter.converged(&mut out);
        assert_eq!(out.valid_count(), 0);
    }
}
