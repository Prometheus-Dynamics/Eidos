//! Overlapping-FOV discovery for calibrated multi-camera rigs.
//!
//! Given each camera's intrinsics, image resolution and rigid pose in a common
//! rig frame, [`discover_rig_overlaps`] evaluates every ordered camera pair
//! `(reference, neighbour)` by sampling rays across the reference image,
//! placing 3D points along each ray at configured depths, transforming them
//! into the neighbour camera frame and checking projection bounds through the
//! neighbour's lens model (pinhole or equidistant fisheye).
//!
//! Pairs meeting the minimum baseline and FOV overlap thresholds are returned
//! sorted per `reference` camera by stereo geometry quality
//! (`overlap_fraction * sin(mean_triangulation_angle_rad)`), so downstream
//! multi-camera plane-sweep stereo can pick the strongest simultaneous sibling
//! views automatically without hard-coding camera pairs.

use alloc::vec::Vec;

use eidos_calibration::{
    CalibrationStatus, CameraCalibration, PixelCoordinate, Point3, Se3Transform,
    project_camera_point_checked, se3_compose, se3_inverse, unproject_pixel,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

use crate::sweep::transform;

/// One calibrated camera mounted on a rigid multi-camera rig.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RigCameraSpec {
    /// Intrinsics and lens distortion of this camera at `width x height`.
    pub calibration: CameraCalibration,
    /// Image width in pixels corresponding to `calibration`.
    pub width: usize,
    /// Image height in pixels corresponding to `calibration`.
    pub height: usize,
    /// Rigid transform from camera frame to the common rig frame
    /// (`p_rig = rig_from_camera * p_cam`).
    pub rig_from_camera: Se3Transform,
}

/// Settings for [`discover_rig_overlaps`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RigOverlapConfig {
    /// Pixel stride across the reference image (`>= 1`).
    pub sample_step: usize,
    /// Depths along each reference ray (metres) tested for co-visibility.
    pub sample_depths_m: [f64; 3],
    /// Minimum baseline (metres) between two cameras for a useful stereo pair.
    pub min_baseline_m: f64,
    /// Minimum fraction of valid ray-depth samples landing inside the
    /// neighbour's image bounds (`0.0..=1.0`).
    pub min_overlap: f32,
}

impl Default for RigOverlapConfig {
    fn default() -> Self {
        Self {
            sample_step: 16,
            sample_depths_m: [1.0, 2.5, 5.0],
            min_baseline_m: 0.05,
            min_overlap: 0.08,
        }
    }
}

/// One discovered overlapping camera pair on a rig.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RigOverlapPair {
    /// Index of the reference camera in the input slice.
    pub reference: usize,
    /// Index of the overlapping neighbour camera in the input slice.
    pub neighbour: usize,
    /// Euclidean distance (metres) between the two optical centres.
    pub baseline_m: f64,
    /// Angle (radians) between the two cameras' optical axes (`+Z`).
    pub optical_axis_angle_rad: f64,
    /// Fraction of valid reference ray-depth samples projecting inside the
    /// neighbour's image bounds.
    pub overlap_fraction: f32,
    /// Mean triangulation angle (radians) between the reference and neighbour
    /// viewing rays across all co-visible samples.
    pub mean_triangulation_angle_rad: f32,
}

impl RigOverlapPair {
    /// Stereo pair quality score used to rank neighbours per reference camera:
    /// `overlap_fraction * sin(mean_triangulation_angle_rad)`.
    #[inline]
    pub fn stereo_score(&self) -> f32 {
        self.overlap_fraction * self.mean_triangulation_angle_rad.sin()
    }
}

/// Discovers ordered overlapping camera pairs `(reference, neighbour)` from
/// calibrated rig extrinsics and lens models.
///
/// Returned pairs are ordered by `reference` ascending, and within each
/// `reference` descending by
/// `overlap_fraction * sin(mean_triangulation_angle_rad)`.
pub fn discover_rig_overlaps(
    cameras: &[RigCameraSpec],
    config: &RigOverlapConfig,
) -> Vec<RigOverlapPair> {
    let mut pairs = Vec::new();
    let step = config.sample_step.max(1);
    let min_baseline = if config.min_baseline_m.is_finite() {
        config.min_baseline_m.max(0.0)
    } else {
        0.0
    };

    // Pre-unproject sampled unit rays per camera once so N cameras do O(N)
    // unprojections instead of O(N^2).
    let mut camera_rays: Vec<Vec<([f64; 2], [f64; 3])>> = Vec::with_capacity(cameras.len());
    for cam in cameras {
        let mut rays = Vec::new();
        if cam.width > 0
            && cam.height > 0
            && cam.calibration.status() == CalibrationStatus::Calibrated
        {
            for y in (0..cam.height).step_by(step) {
                for x in (0..cam.width).step_by(step) {
                    let Some(pt) = unproject_pixel(
                        PixelCoordinate {
                            u: x as f64,
                            v: y as f64,
                        },
                        &cam.calibration,
                    ) else {
                        continue;
                    };
                    if !(pt.x.is_finite() && pt.y.is_finite()) {
                        continue;
                    }
                    let inv_norm = 1.0 / (pt.x * pt.x + pt.y * pt.y + 1.0).sqrt();
                    rays.push(([pt.x, pt.y], [pt.x * inv_norm, pt.y * inv_norm, inv_norm]));
                }
            }
        }
        camera_rays.push(rays);
    }

    for (i, cam_i) in cameras.iter().enumerate() {
        let rays_i = &camera_rays[i];
        if rays_i.is_empty() {
            continue;
        }
        for (j, cam_j) in cameras.iter().enumerate() {
            if i == j
                || cam_j.width == 0
                || cam_j.height == 0
                || cam_j.calibration.status() != CalibrationStatus::Calibrated
            {
                continue;
            }
            let cam_j_from_cam_i =
                se3_compose(se3_inverse(cam_j.rig_from_camera), cam_i.rig_from_camera);
            let t = cam_j_from_cam_i.translation;
            let baseline_m = (t.x * t.x + t.y * t.y + t.z * t.z).sqrt();
            if !(baseline_m.is_finite() && baseline_m >= min_baseline) {
                continue;
            }

            let m = &cam_j_from_cam_i.rotation.m;
            let optical_axis_angle_rad = m[2][2].clamp(-1.0, 1.0).acos();
            let max_u = (cam_j.width - 1) as f64;
            let max_v = (cam_j.height - 1) as f64;

            let mut total = 0usize;
            let mut hits = 0usize;
            let mut angle_sum = 0.0f64;

            for &(ray_xy, unit_i) in rays_i {
                // Reference unit ray rotated into neighbour camera frame.
                let r_i_in_j = [
                    m[0][0] * unit_i[0] + m[0][1] * unit_i[1] + m[0][2] * unit_i[2],
                    m[1][0] * unit_i[0] + m[1][1] * unit_i[1] + m[1][2] * unit_i[2],
                    m[2][0] * unit_i[0] + m[2][1] * unit_i[1] + m[2][2] * unit_i[2],
                ];
                for &depth in &config.sample_depths_m {
                    if !(depth.is_finite() && depth > 0.0) {
                        continue;
                    }
                    total += 1;
                    let p_i = Point3 {
                        x: ray_xy[0] * depth,
                        y: ray_xy[1] * depth,
                        z: depth,
                    };
                    let p_j = transform(&cam_j_from_cam_i, p_i);
                    let Some(px) = project_camera_point_checked(p_j, &cam_j.calibration) else {
                        continue;
                    };
                    if px.u >= 0.0 && px.v >= 0.0 && px.u <= max_u && px.v <= max_v {
                        hits += 1;
                        let norm_j = (p_j.x * p_j.x + p_j.y * p_j.y + p_j.z * p_j.z).sqrt();
                        if norm_j > 1e-12 {
                            let inv_j = 1.0 / norm_j;
                            let cos_tri = (r_i_in_j[0] * p_j.x * inv_j
                                + r_i_in_j[1] * p_j.y * inv_j
                                + r_i_in_j[2] * p_j.z * inv_j)
                                .clamp(-1.0, 1.0);
                            angle_sum += cos_tri.acos();
                        }
                    }
                }
            }

            if total == 0 {
                continue;
            }
            let overlap_fraction = hits as f32 / total as f32;
            if overlap_fraction < config.min_overlap {
                continue;
            }
            let mean_triangulation_angle_rad = if hits > 0 {
                (angle_sum / hits as f64) as f32
            } else {
                0.0
            };
            pairs.push(RigOverlapPair {
                reference: i,
                neighbour: j,
                baseline_m,
                optical_axis_angle_rad,
                overlap_fraction,
                mean_triangulation_angle_rad,
            });
        }
    }

    pairs.sort_by(|a, b| {
        a.reference
            .cmp(&b.reference)
            .then_with(|| b.stereo_score().total_cmp(&a.stereo_score()))
            .then_with(|| a.neighbour.cmp(&b.neighbour))
    });
    pairs
}
