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

use eidos_calibration::{CameraCalibration, Point3, Se3Transform, se3_compose, se3_inverse};
use eidos_core::EidosError;
#[allow(unused_imports)]
use eidos_core::prelude::*;

use crate::EidosResult;
use crate::depth_map::{DepthMap, Rays};
use crate::sweep::{FastProject, transform_lanes as transform};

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
    /// Pixel neighborhood radius checked around `(u.round(), v.round())` in
    /// each other view (`0` checks only the single rounded pixel; `1` checks
    /// the 3x3 neighborhood to avoid grazing-angle half-pixel rounding drops).
    pub search_radius: usize,
}

impl Default for ConsistencyConfig {
    fn default() -> Self {
        Self {
            max_reprojection_px: 1.0,
            max_relative_depth: 0.01,
            min_views: 1,
            search_radius: 0,
        }
    }
}

/// One depth map and the pose of its camera.
#[derive(Clone, Copy, Debug)]
pub struct PosedDepth<'a> {
    pub map: &'a DepthMap,
    /// Reference-frame point `= reference_from_camera * camera point`.
    pub reference_from_camera: Se3Transform,
    /// Optional calibration of this depth map's camera (for cross-camera
    /// geometric consistency across heterogeneous cameras). When `None`, the
    /// reference `calibration` passed to [`ConsistencyFilter::apply`] is used.
    pub calibration: Option<&'a CameraCalibration>,
}

impl<'a> PosedDepth<'a> {
    /// Creates a posed depth map sharing the reference camera's calibration.
    #[inline]
    pub fn new(map: &'a DepthMap, reference_from_camera: Se3Transform) -> Self {
        Self {
            map,
            reference_from_camera,
            calibration: None,
        }
    }

    /// Creates a posed depth map with its own camera calibration (may differ
    /// in lens parameters or image dimensions from the reference depth map).
    #[inline]
    pub fn with_calibration(
        map: &'a DepthMap,
        reference_from_camera: Se3Transform,
        calibration: &'a CameraCalibration,
    ) -> Self {
        Self {
            map,
            reference_from_camera,
            calibration: Some(calibration),
        }
    }
}

/// The multi-view consistency check (see the module docs). It keeps the
/// camera's per-pixel rays between calls.
#[derive(Clone, Debug, Default)]
pub struct ConsistencyFilter {
    config: ConsistencyConfig,
    rays: Rays,
    /// Cached per-other-view rays when any entry in `others` specifies a
    /// distinct calibration or resolution.
    other_rays: Vec<Rays>,
    other_projs: Vec<FastProject>,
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
    /// `others` (each using its own `calibration` when set, else the reference
    /// `calibration` at the same size): writes each pixel's number of agreeing
    /// maps into `agreeing` and removes the depths with too few. Returns the
    /// depths kept.
    pub fn apply(
        &mut self,
        calibration: &CameraCalibration,
        map: &mut DepthMap,
        reference_from_camera: Se3Transform,
        others: &[PosedDepth<'_>],
        agreeing: &mut Vec<u8>,
    ) -> EidosResult<usize> {
        let (width, height) = (map.width(), map.height());
        let mut heterogeneous = false;
        for o in others {
            if let Some(other_cal) = o.calibration {
                if o.map.width() == 0 || o.map.height() == 0 {
                    return Err(EidosError::InvalidFrameDescriptor {
                        reason: "consistency check map is empty",
                    });
                }
                if other_cal != calibration || o.map.width() != width || o.map.height() != height {
                    heterogeneous = true;
                }
            } else if o.map.width() != width || o.map.height() != height {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "consistency check maps differ in size",
                });
            }
        }
        self.rays.update(calibration, width, height);
        if heterogeneous {
            if self.other_rays.len() < others.len() {
                self.other_rays.resize_with(others.len(), Rays::default);
            }
            for (idx, o) in others.iter().enumerate() {
                let other_cal = o.calibration.unwrap_or(calibration);
                let (ow, oh) = (o.map.width(), o.map.height());
                if other_cal != calibration || ow != width || oh != height {
                    self.other_rays[idx].update(other_cal, ow, oh);
                }
            }
        }
        let config = self.config;
        let ref_proj = FastProject::new(calibration);
        self.other_projs.clear();
        self.other_projs.extend(
            others
                .iter()
                .map(|o| o.calibration.map_or(ref_proj, FastProject::new)),
        );
        self.relative.clear();
        self.relative.extend(others.iter().map(|o| {
            let other_from_reference =
                se3_compose(se3_inverse(o.reference_from_camera), reference_from_camera);
            (other_from_reference, se3_inverse(other_from_reference))
        }));
        agreeing.clear();
        agreeing.resize(width * height, 0);
        #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
        if !heterogeneous
            && config.search_radius == 0
            && let Some(kept) = self.apply_lanes(calibration, map, others, agreeing)
        {
            return Ok(kept);
        }
        let rays_ref = &self.rays.rays;
        let other_rays_all = &self.other_rays;
        let other_projs = &self.other_projs;
        let relative = &self.relative;
        let max_reproj2 = config.max_reprojection_px * config.max_reprojection_px;

        let eval_row = |y: usize,
                        depth_row: &mut [f32],
                        conf_row: &mut [f32],
                        views_row: &mut [u8],
                        agree_row: &mut [u8]|
         -> usize {
            let row_off = y * width;
            let mut row_kept = 0usize;
            for x in 0..width {
                let z = f64::from(depth_row[x]);
                let ray = rays_ref[row_off + x];
                if z <= 0.0 || !ray[0].is_finite() {
                    continue;
                }
                let point = Point3 {
                    x: ray[0] * z,
                    y: ray[1] * z,
                    z,
                };
                let max_dz = config.max_relative_depth * z;
                let mut count = 0u8;
                for (idx, (other, (other_from_reference, reference_from_other))) in
                    others.iter().zip(relative).enumerate()
                {
                    let other_cal = other.calibration.unwrap_or(calibration);
                    let (ow, oh) = (other.map.width(), other.map.height());
                    let (max_x, max_y) = ((ow - 1) as f32, (oh - 1) as f32);
                    let p_other = transform(other_from_reference, point);
                    let Some([pu, pv]) = other_projs[idx].project_checked(
                        p_other.x as f32,
                        p_other.y as f32,
                        p_other.z as f32,
                    ) else {
                        continue;
                    };
                    let (u0, v0) = (pu.round(), pv.round());
                    if !(u0 >= 0.0 && v0 >= 0.0 && u0 <= max_x && v0 <= max_y) {
                        continue;
                    }
                    let use_other_rays =
                        heterogeneous && (other_cal != calibration || ow != width || oh != height);
                    let other_rays_slice = if use_other_rays {
                        &other_rays_all[idx].rays
                    } else {
                        rays_ref
                    };
                    let check_pixel = |uu: usize, vv: usize| -> bool {
                        let j = vv * ow + uu;
                        let other_z = f64::from(other.map.depth[j]);
                        let other_ray = other_rays_slice[j];
                        if other_z <= 0.0 || !other_ray[0].is_finite() {
                            return false;
                        }
                        let back = transform(
                            reference_from_other,
                            Point3 {
                                x: other_ray[0] * other_z,
                                y: other_ray[1] * other_z,
                                z: other_z,
                            },
                        );
                        // Reject depth mismatches before paying for fisheye/pinhole reprojection.
                        if (back.z - z).abs() > max_dz {
                            return false;
                        }
                        let Some([ru, rv]) =
                            ref_proj.project_checked(back.x as f32, back.y as f32, back.z as f32)
                        else {
                            return false;
                        };
                        let (du, dv) = (f64::from(ru) - x as f64, f64::from(rv) - y as f64);
                        du * du + dv * dv <= max_reproj2
                    };
                    let (uc, vc) = (u0 as usize, v0 as usize);
                    let mut matched = check_pixel(uc, vc);
                    if !matched && config.search_radius > 0 {
                        let r = config.search_radius;
                        let u_lo = uc.saturating_sub(r);
                        let u_hi = (uc + r).min(ow - 1);
                        let v_lo = vc.saturating_sub(r);
                        let v_hi = (vc + r).min(oh - 1);
                        'nb: for vv in v_lo..=v_hi {
                            for uu in u_lo..=u_hi {
                                if uu == uc && vv == vc {
                                    continue;
                                }
                                if check_pixel(uu, vv) {
                                    matched = true;
                                    break 'nb;
                                }
                            }
                        }
                    }
                    if matched {
                        count = count.saturating_add(1);
                    }
                }
                agree_row[x] = count;
                if usize::from(count) >= config.min_views {
                    row_kept += 1;
                } else {
                    depth_row[x] = 0.0;
                    conf_row[x] = 0.0;
                    views_row[x] = 0;
                }
            }
            row_kept
        };

        #[cfg(feature = "rayon")]
        let kept: usize = if height >= 32 && rayon::current_num_threads() > 1 {
            use rayon::prelude::*;
            let band_rows = height.div_ceil(rayon::current_num_threads() * 2).max(16);
            let band_px = band_rows * width;
            map.depth
                .par_chunks_mut(band_px)
                .zip(map.confidence.par_chunks_mut(band_px))
                .zip(map.views.par_chunks_mut(band_px))
                .zip(agreeing.par_chunks_mut(band_px))
                .enumerate()
                .map(|(bi, (((db, cb), vb), ab))| {
                    let y0 = bi * band_rows;
                    let mut sum = 0usize;
                    for (dy, (((d, c), v), a)) in db
                        .chunks_mut(width)
                        .zip(cb.chunks_mut(width))
                        .zip(vb.chunks_mut(width))
                        .zip(ab.chunks_mut(width))
                        .enumerate()
                    {
                        sum += eval_row(y0 + dy, d, c, v, a);
                    }
                    sum
                })
                .sum()
        } else {
            map.depth
                .chunks_mut(width)
                .zip(map.confidence.chunks_mut(width))
                .zip(map.views.chunks_mut(width))
                .zip(agreeing.chunks_mut(width))
                .enumerate()
                .map(|(y, (((d, c), v), a))| eval_row(y, d, c, v, a))
                .sum()
        };

        #[cfg(not(feature = "rayon"))]
        let kept: usize = map
            .depth
            .chunks_mut(width)
            .zip(map.confidence.chunks_mut(width))
            .zip(map.views.chunks_mut(width))
            .zip(agreeing.chunks_mut(width))
            .enumerate()
            .map(|(y, (((d, c), v), a))| eval_row(y, d, c, v, a))
            .sum();

        Ok(kept)
    }
}

#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
mod rvv;
