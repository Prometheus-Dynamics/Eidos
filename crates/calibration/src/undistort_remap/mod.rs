//! Whole-frame undistortion maps: for every pixel of an output (rectified)
//! camera, the source pixel it samples.
//!
//! This is the `initUndistortRectifyMap` construction. An output pixel goes
//! to a normalized point through the new camera's intrinsics, the forward
//! lens model ([`distort_norm`]) gives the distorted normalized point, and
//! the source intrinsics give the source pixel. Each map entry costs one
//! forward distortion, so no per-pixel Newton inverse is needed.
//!
//! The map is [`UndistortRemap`]: one `[x, y]` source pixel per output pixel,
//! row-major, in the pixel-centre convention the remap uses (integer
//! `(0, 0)` is the centre of the top-left source pixel). Its layout is the
//! geometry remap's point (`x`, `y` as `f32`), so `eidos-geometry` converts it
//! into a [`PreparedRemapPlan`] once at build time and then runs the float
//! bilinear lanes with no further conversion.
//!
//! Source points outside the frame are kept unclamped. The remap's border
//! mode decides what they read: `Clamp` replicates the nearest edge pixel.
//! [`UndistortRemap::outside_source_count`] reports how many there are.

use crate::camera::with_lens_distortion;
use crate::{
    CalibrationStatus, CameraCalibration, CameraIntrinsics, PixelCoordinate, Point2,
    RotationMatrix3, distort_norm, undistort_norm, unproject_pixel,
};
use alloc::vec::Vec;
#[allow(unused_imports)]
use eidos_core::prelude::*;

/// Border samples per source edge when fitting a balanced camera.
const BORDER_SAMPLES: usize = 64;

/// The source coordinate of a rectified ray that points behind the source
/// camera: far outside any frame.
const BEHIND: f32 = -1.0e6;

/// How the output (new) camera is chosen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NewCamera {
    /// The source intrinsics, unchanged. The output keeps the source focal
    /// lengths and principal point; the output size may differ.
    Same,
    /// A camera fitted to the undistorted source border, with `balance` in
    /// `[0, 1]` (values outside are clamped):
    ///
    /// - `0.0`: every output pixel samples a source pixel inside the frame.
    ///   The output is fitted inside the largest axis-aligned rectangle of
    ///   the undistorted image that is inside the frame at every edge (found
    ///   from the edge samples and inset by one source pixel), so no output
    ///   pixel reads outside the source.
    /// - `1.0`: the whole source view fits the output, so the four
    ///   source corners (and every border point) land inside the output.
    /// - between: the focal length and the centre interpolate between the
    ///   two.
    ///
    /// The focal length is shared by both axes (square pixels). Balance 0
    /// zooms until the all-valid rectangle fills the output on its tighter
    /// axis; balance 1 zooms out until the whole border fits. This is the
    /// same trade-off as OpenCV's `balance`, not a bit-for-bit copy of its
    /// `fisheye::estimateNewCameraMatrixForUndistortRectify`.
    Balanced { balance: f64 },
    /// Explicit intrinsics for the output camera.
    Explicit(CameraIntrinsics),
}

impl NewCamera {
    /// The output camera's intrinsics for a source of `source_size` and an
    /// output of `output_size` (both `(width, height)`). `None` when the
    /// calibration is not usable, the sizes are too small to fit, or the
    /// lens has no inverse over the source border.
    pub fn resolve(
        self,
        calibration: &CameraCalibration,
        source_size: (u32, u32),
        output_size: (u32, u32),
    ) -> Option<CameraIntrinsics> {
        if calibration.status() != CalibrationStatus::Calibrated {
            return None;
        }
        match self {
            Self::Same => Some(calibration.intrinsics),
            Self::Explicit(intrinsics) => {
                let focal = |f: f64| f.is_finite() && f > 0.0;
                let finite = intrinsics.cx.is_finite()
                    && intrinsics.cy.is_finite()
                    && intrinsics.skew.is_finite();
                (focal(intrinsics.fx) && focal(intrinsics.fy) && finite).then_some(intrinsics)
            }
            Self::Balanced { balance } => {
                balanced_intrinsics(calibration, source_size, output_size, balance)
            }
        }
    }
}

/// An undistortion map: the source pixel per output pixel.
#[derive(Clone, Debug, PartialEq)]
pub struct UndistortRemap {
    /// Output width in pixels.
    pub width: u32,
    /// Output height in pixels.
    pub height: u32,
    /// The output camera the map was built for.
    pub new_intrinsics: CameraIntrinsics,
    /// Source `(x, y)` per output pixel, row-major, `width * height` entries.
    pub points: Vec<[f32; 2]>,
}

impl UndistortRemap {
    /// Builds the map from `calibration` (the source camera) to an output of
    /// `output_size` through `new_camera`. `source_size` is the frame size the
    /// calibration describes; it bounds the balance fit and the border policy
    /// reported by [`Self::outside_source_count`].
    ///
    /// `None` when the calibration is unusable, the output is empty, the new
    /// camera does not resolve (see [`NewCamera::resolve`]), or a map entry is
    /// not finite (only possible for degenerate explicit intrinsics).
    pub fn build(
        calibration: &CameraCalibration,
        source_size: (u32, u32),
        output_size: (u32, u32),
        new_camera: NewCamera,
    ) -> Option<Self> {
        let (width, height) = output_size;
        if width == 0 || height == 0 {
            return None;
        }
        let new_intrinsics = new_camera.resolve(calibration, source_size, output_size)?;
        let count = (width as usize).checked_mul(height as usize)?;
        let mut points = Vec::with_capacity(count);
        for v in 0..height {
            for u in 0..width {
                let normalized = new_intrinsics.normalize(PixelCoordinate {
                    u: f64::from(u),
                    v: f64::from(v),
                });
                let distorted =
                    distort_norm(normalized, calibration.distortion, calibration.lens_model);
                let source = calibration.intrinsics.project_normalized(distorted);
                let (x, y) = (source.u as f32, source.v as f32);
                if !x.is_finite() || !y.is_finite() {
                    return None;
                }
                points.push([x, y]);
            }
        }
        Some(Self {
            width,
            height,
            new_intrinsics,
            points,
        })
    }

    /// The rectification map of one camera of a stereo pair
    /// (`cv::initUndistortRectifyMap` with `R` and `P`): each output pixel
    /// goes through `new_intrinsics` (the rectified camera, from
    /// [`crate::StereoRectification`]) to a ray, through the inverse of
    /// `rotation` (`r1` or `r2`) into the source camera, then through the
    /// source lens. A ray that turns behind the source camera maps to a
    /// point far outside the frame.
    ///
    /// `None` when the calibration is unusable, the output is empty, the
    /// intrinsics are degenerate, or a map entry is not finite.
    pub fn build_rectified(
        calibration: &CameraCalibration,
        output_size: (u32, u32),
        rotation: RotationMatrix3,
        new_intrinsics: CameraIntrinsics,
    ) -> Option<Self> {
        let (width, height) = output_size;
        if width == 0 || height == 0 {
            return None;
        }
        let new_intrinsics =
            NewCamera::Explicit(new_intrinsics).resolve(calibration, output_size, output_size)?;
        let r = rotation.m;
        let count = (width as usize).checked_mul(height as usize)?;
        let mut points = Vec::with_capacity(count);
        for v in 0..height {
            for u in 0..width {
                let n = new_intrinsics.normalize(PixelCoordinate {
                    u: f64::from(u),
                    v: f64::from(v),
                });
                // R^T [n.x, n.y, 1]: back into the source camera.
                let x = r[0][0] * n.x + r[1][0] * n.y + r[2][0];
                let y = r[0][1] * n.x + r[1][1] * n.y + r[2][1];
                let z = r[0][2] * n.x + r[1][2] * n.y + r[2][2];
                if z.is_nan() || z <= 1e-12 {
                    points.push([BEHIND, BEHIND]);
                    continue;
                }
                let normalized = Point2 { x: x / z, y: y / z };
                let distorted =
                    distort_norm(normalized, calibration.distortion, calibration.lens_model);
                let source = calibration.intrinsics.project_normalized(distorted);
                let (sx, sy) = (source.u as f32, source.v as f32);
                if !sx.is_finite() || !sy.is_finite() {
                    return None;
                }
                points.push([sx, sy]);
            }
        }
        Some(Self {
            width,
            height,
            new_intrinsics,
            points,
        })
    }

    /// The number of output pixels whose source point lies outside a source
    /// frame of `source_size` (pixel centres `0..width-1`, `0..height-1`).
    pub fn outside_source_count(&self, source_size: (u32, u32)) -> usize {
        let max_x = source_size.0.saturating_sub(1) as f32;
        let max_y = source_size.1.saturating_sub(1) as f32;
        self.points
            .iter()
            .filter(|p| p[0] < 0.0 || p[1] < 0.0 || p[0] > max_x || p[1] > max_y)
            .count()
    }
}

/// Source pixels to output pixels: each source point's ray through the source
/// lens, then the output camera. An entry is `None` where the lens has no
/// inverse (a fisheye ray at or past 90 degrees off axis).
///
/// Use this to undistort detected corners before solving in the output
/// camera.
pub fn undistort_points(
    points: &[PixelCoordinate],
    calibration: &CameraCalibration,
    new_intrinsics: CameraIntrinsics,
) -> Vec<Option<PixelCoordinate>> {
    points
        .iter()
        .map(|&pixel| {
            unproject_pixel(pixel, calibration)
                .map(|normalized| new_intrinsics.project_normalized(normalized))
        })
        .collect()
}

/// Output-camera pixels back to source pixels, through the forward lens
/// model. The inverse of [`undistort_points`] on the ray: no iteration.
/// `None` only for a non-finite result.
pub fn distort_points(
    points: &[PixelCoordinate],
    calibration: &CameraCalibration,
    new_intrinsics: CameraIntrinsics,
) -> Vec<Option<PixelCoordinate>> {
    with_lens_distortion!(calibration.lens_model, |distort| {
        points
            .iter()
            .map(|&pixel| {
                let normalized = new_intrinsics.normalize(pixel);
                let distorted = distort(normalized, calibration.distortion);
                let source = calibration.intrinsics.project_normalized(distorted);
                (source.u.is_finite() && source.v.is_finite()).then_some(source)
            })
            .collect()
    })
}

/// The undistorted normalized point of each source border sample, grouped by
/// edge: top, bottom, left, right. `None` when a border point has no inverse.
fn border_points(
    calibration: &CameraCalibration,
    source_size: (u32, u32),
) -> Option<[Vec<Point2>; 4]> {
    let w = f64::from(source_size.0.checked_sub(1)?);
    let h = f64::from(source_size.1.checked_sub(1)?);
    let mut edges: [Vec<Point2>; 4] = [Vec::new(), Vec::new(), Vec::new(), Vec::new()];
    for i in 0..=BORDER_SAMPLES {
        let t = i as f64 / BORDER_SAMPLES as f64;
        let samples = [
            PixelCoordinate { u: t * w, v: 0.0 },
            PixelCoordinate { u: t * w, v: h },
            PixelCoordinate { u: 0.0, v: t * h },
            PixelCoordinate { u: w, v: t * h },
        ];
        for (edge, pixel) in edges.iter_mut().zip(samples) {
            let normalized = undistort_norm(
                calibration.intrinsics.normalize(pixel),
                calibration.distortion,
                calibration.lens_model,
            )?;
            edge.push(normalized);
        }
    }
    Some(edges)
}

fn balanced_intrinsics(
    calibration: &CameraCalibration,
    source_size: (u32, u32),
    output_size: (u32, u32),
    balance: f64,
) -> Option<CameraIntrinsics> {
    if !balance.is_finite() || output_size.0 < 2 || output_size.1 < 2 {
        return None;
    }
    let balance = balance.clamp(0.0, 1.0);
    let [top, bottom, left, right] = border_points(calibration, source_size)?;
    let all = || top.iter().chain(&bottom).chain(&left).chain(&right);
    // Outer: the whole undistorted border.
    let outer = (
        all().map(|p| p.x).fold(f64::INFINITY, f64::min),
        all().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max),
        all().map(|p| p.y).fold(f64::INFINITY, f64::min),
        all().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max),
    );
    // Inner: every edge's own bound, inset by one source pixel so that the
    // edge samples (a finite set) cannot put the rectangle outside the frame.
    let margin_x = 1.0 / calibration.intrinsics.fx.abs();
    let margin_y = 1.0 / calibration.intrinsics.fy.abs();
    let inner = (
        left.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max) + margin_x,
        right.iter().map(|p| p.x).fold(f64::INFINITY, f64::min) - margin_x,
        top.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max) + margin_y,
        bottom.iter().map(|p| p.y).fold(f64::INFINITY, f64::min) - margin_y,
    );
    let inner_span = (inner.1 - inner.0, inner.3 - inner.2);
    let outer_span = (outer.1 - outer.0, outer.3 - outer.2);
    if !(inner_span.0 > 0.0 && inner_span.1 > 0.0 && outer_span.0 > 0.0 && outer_span.1 > 0.0) {
        return None;
    }
    let (out_w, out_h) = (f64::from(output_size.0 - 1), f64::from(output_size.1 - 1));
    let focal_all_valid = (out_w / inner_span.0).max(out_h / inner_span.1);
    let focal_full_fov = (out_w / outer_span.0).min(out_h / outer_span.1);
    let focal = focal_all_valid + (focal_full_fov - focal_all_valid) * balance;
    let lerp = |a: f64, b: f64| a + (b - a) * balance;
    let center_x = lerp((inner.0 + inner.1) / 2.0, (outer.0 + outer.1) / 2.0);
    let center_y = lerp((inner.2 + inner.3) / 2.0, (outer.2 + outer.3) / 2.0);
    if !(focal.is_finite() && focal > 0.0) {
        return None;
    }
    let cx = out_w / 2.0 - focal * center_x;
    let cy = out_h / 2.0 - focal * center_y;
    Some(CameraIntrinsics::new(focal, focal, cx, cy))
}
