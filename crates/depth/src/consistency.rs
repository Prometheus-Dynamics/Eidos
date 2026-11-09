//! Multi-view consistency of depth maps: a depth survives where other
//! views' depth maps see the same point.
//!
//! For each pixel with a depth, its point goes into every other view and
//! that view's depth at the nearest pixel comes back: the other view's
//! point is projected into the reference image. The pair agrees when that
//! reprojection lands within `max_reprojection_px` of the pixel and its
//! depth within `max_relative_depth` of the pixel's depth (the forward-
//! backward check of multi-view stereo pipelines such as COLMAP's
//! geometric consistency). A depth agreed with by fewer than `min_views`
//! other maps is removed. It is the multi-view counterpart of the
//! left-right check of two-view stereo.

use alloc::vec::Vec;

use eidos_calibration::{
    CameraCalibration, Point3, Se3Transform, project_camera_point_checked, se3_compose, se3_inverse,
};
use eidos_core::EidosError;
#[allow(unused_imports)]
use eidos_core::prelude::*;

use crate::EidosResult;
use crate::depth_map::{DepthMap, Rays};
use crate::sweep::transform_lanes as transform;

/// Settings of [`ConsistencyFilter`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConsistencyConfig {
    /// Largest distance, in reference pixels, between a pixel and the
    /// reprojection of the other view's point.
    pub max_reprojection_px: f64,
    /// Largest relative difference between the pixel's depth and that of
    /// the reprojected point.
    pub max_relative_depth: f64,
    /// Fewest agreeing other maps a depth needs.
    pub min_views: usize,
}

impl Default for ConsistencyConfig {
    fn default() -> Self {
        Self {
            max_reprojection_px: 1.0,
            max_relative_depth: 0.01,
            min_views: 1,
        }
    }
}

/// One depth map and the pose of its camera.
#[derive(Clone, Copy, Debug)]
pub struct PosedDepth<'a> {
    pub map: &'a DepthMap,
    /// Reference-frame point `= reference_from_camera * camera point`.
    pub reference_from_camera: Se3Transform,
}

/// The multi-view consistency check (see the module docs). It keeps the
/// camera's per-pixel rays between calls.
#[derive(Clone, Debug, Default)]
pub struct ConsistencyFilter {
    config: ConsistencyConfig,
    rays: Rays,
    relative: Vec<(Se3Transform, Se3Transform)>,
}

impl ConsistencyFilter {
    pub fn new(config: ConsistencyConfig) -> Self {
        Self {
            config,
            ..Self::default()
        }
    }

    pub fn config(&self) -> &ConsistencyConfig {
        &self.config
    }

    /// Checks `map` (of the camera at `reference_from_camera`) against
    /// `others` (all maps of the camera `calibration` describes, at the same
    /// size): writes each pixel's number of agreeing maps into `agreeing`
    /// and removes the depths with too few. Returns the depths kept.
    pub fn apply(
        &mut self,
        calibration: &CameraCalibration,
        map: &mut DepthMap,
        reference_from_camera: Se3Transform,
        others: &[PosedDepth<'_>],
        agreeing: &mut Vec<u8>,
    ) -> EidosResult<usize> {
        let (width, height) = (map.width(), map.height());
        if others
            .iter()
            .any(|o| o.map.width() != width || o.map.height() != height)
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "consistency check maps differ in size",
            });
        }
        self.rays.update(calibration, width, height);
        let config = self.config;
        self.relative.clear();
        self.relative.extend(others.iter().map(|o| {
            let other_from_reference =
                se3_compose(se3_inverse(o.reference_from_camera), reference_from_camera);
            (other_from_reference, se3_inverse(other_from_reference))
        }));
        agreeing.clear();
        agreeing.resize(width * height, 0);
        let (max_x, max_y) = ((width - 1) as f64, (height - 1) as f64);
        #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
        if let Some(kept) = self.apply_lanes(calibration, map, others, agreeing) {
            return Ok(kept);
        }
        let mut kept = 0;
        for y in 0..height {
            for x in 0..width {
                let i = y * width + x;
                let z = f64::from(map.depth[i]);
                let ray = self.rays.rays[i];
                if z <= 0.0 || !ray[0].is_finite() {
                    continue;
                }
                let point = Point3 {
                    x: ray[0] * z,
                    y: ray[1] * z,
                    z,
                };
                let mut count = 0u8;
                for (other, (other_from_reference, reference_from_other)) in
                    others.iter().zip(&self.relative)
                {
                    let Some(pixel) = project_camera_point_checked(
                        transform(other_from_reference, point),
                        calibration,
                    ) else {
                        continue;
                    };
                    let (u, v) = (pixel.u.round(), pixel.v.round());
                    if !(u >= 0.0 && v >= 0.0 && u <= max_x && v <= max_y) {
                        continue;
                    }
                    let j = v as usize * width + u as usize;
                    let other_z = f64::from(other.map.depth[j]);
                    let other_ray = self.rays.rays[j];
                    if other_z <= 0.0 || !other_ray[0].is_finite() {
                        continue;
                    }
                    let back = transform(
                        reference_from_other,
                        Point3 {
                            x: other_ray[0] * other_z,
                            y: other_ray[1] * other_z,
                            z: other_z,
                        },
                    );
                    let Some(reprojected) = project_camera_point_checked(back, calibration) else {
                        continue;
                    };
                    let (du, dv) = (reprojected.u - x as f64, reprojected.v - y as f64);
                    if du * du + dv * dv <= config.max_reprojection_px * config.max_reprojection_px
                        && (back.z - z).abs() <= config.max_relative_depth * z
                    {
                        count = count.saturating_add(1);
                    }
                }
                agreeing[i] = count;
                if usize::from(count) >= config.min_views {
                    kept += 1;
                } else {
                    map.clear_pixel(i);
                }
            }
        }
        Ok(kept)
    }
}

#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
mod rvv;
