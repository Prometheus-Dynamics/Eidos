//! Bouguet's stereo rectification (`cv::stereoRectify`) and its maps
//! (`cv::initUndistortRectifyMap`).
//!
//! Each camera turns by half the relative rotation, in opposite directions,
//! and then both turn together so the baseline lies along the rectified x
//! axis (or y, when the cameras are stacked vertically). Both rectified
//! cameras share one focal length; the principal points are chosen so the
//! undistorted image centres land at the output centre, then shared along
//! the epipolar axis (and across it too under `zero_disparity`). `alpha`
//! scales the focal length between keeping only valid pixels and keeping the
//! whole source view. Every step follows OpenCV 4's `cvStereoRectify`; see
//! `docs/stereo.md` for the conventions.

use super::linalg::{IDENTITY, cross, mat_vec, norm, scale};
use crate::lie::{Matrix3, transpose3};
use crate::types::mat3_mul;
use crate::{
    CameraCalibration, CameraIntrinsics, PixelCoordinate, Point3, ProjectionMatrix3x4,
    RodriguesVector, RotationMatrix3, StereoCameraModel, UndistortRemap, matrix_to_rodrigues,
    rodrigues_to_matrix, unproject_pixel,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

/// Grid samples per axis for the valid and the outer rectangles (OpenCV's
/// `getRectangles` uses 9).
const RECT_GRID: usize = 9;

/// Settings for [`stereo_rectify`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StereoRectifyConfig {
    /// OpenCV's `alpha`. `None` (OpenCV's `-1`) keeps the focal length at the
    /// mean of the two cameras' focal lengths across the epipolar axis (`fy`
    /// for side-by-side cameras) with no scaling. `Some(0.0)` zooms in until
    /// only valid pixels remain; `Some(1.0)` zooms out until every source
    /// pixel is in the output; values between interpolate. Values outside
    /// `[0, 1]` are clamped.
    pub alpha: Option<f64>,
    /// Output size `(width, height)`; `None` is the input size.
    pub new_size: Option<(u32, u32)>,
    /// Give both rectified cameras the same principal point, so a point at
    /// infinity has zero disparity (OpenCV's `CALIB_ZERO_DISPARITY`, set in
    /// `cv::stereoRectify`'s default flags). When `false` only the
    /// coordinate across the epipolar axis is shared.
    pub zero_disparity: bool,
}

impl Default for StereoRectifyConfig {
    fn default() -> Self {
        Self {
            alpha: None,
            new_size: None,
            zero_disparity: true,
        }
    }
}

/// A pixel rectangle of a rectified image, `x`, `y` the top-left corner.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PixelRect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

/// The result of [`stereo_rectify`], with OpenCV's names.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StereoRectification {
    /// Rotates left-camera points into the rectified left camera.
    pub r1: RotationMatrix3,
    /// Rotates right-camera points into the rectified right camera.
    pub r2: RotationMatrix3,
    /// `[K' | 0]`: rectified left camera points to rectified left pixels.
    pub p1: ProjectionMatrix3x4,
    /// `[K'' | K'' t]`: rectified *left* camera points to rectified right
    /// pixels. `p2[0][3] = f * t_x` (or `p2[1][3] = f * t_y` for vertical
    /// stereo), with `t = r2 T`.
    pub p2: ProjectionMatrix3x4,
    /// The disparity-to-depth matrix: `[X Y Z W]^T = Q [x y d 1]^T` with
    /// `d = x_left - x_right` (or the `y` difference for vertical stereo),
    /// giving the rectified left camera's point `(X/W, Y/W, Z/W)`.
    pub q: [[f64; 4]; 4],
    /// Output size `(width, height)`.
    pub size: (u32, u32),
    /// The output rectangle where every left pixel samples a valid source
    /// pixel (OpenCV's `validPixROI1`), clipped to the output.
    pub left_valid: PixelRect,
    /// The same for the right camera (`validPixROI2`).
    pub right_valid: PixelRect,
    /// The cameras are stacked vertically: the baseline is along y and
    /// disparity is a row difference.
    pub vertical: bool,
}

impl StereoRectification {
    /// The rectified left camera, from `p1`.
    pub fn left_intrinsics(&self) -> CameraIntrinsics {
        intrinsics_of(&self.p1)
    }

    /// The rectified right camera, from `p2`.
    pub fn right_intrinsics(&self) -> CameraIntrinsics {
        intrinsics_of(&self.p2)
    }

    /// The point in the rectified left camera seen at rectified left pixel
    /// `(x, y)` with disparity `d`, through `q` (OpenCV's
    /// `reprojectImageTo3D` for one pixel). `None` for a zero or non-finite
    /// `W`.
    pub fn reproject(&self, x: f64, y: f64, disparity: f64) -> Option<Point3> {
        let v = [x, y, disparity, 1.0];
        let h: [f64; 4] = core::array::from_fn(|i| (0..4).map(|k| self.q[i][k] * v[k]).sum());
        if !h[3].is_finite() || h[3].abs() < 1e-300 {
            return None;
        }
        let point = Point3 {
            x: h[0] / h[3],
            y: h[1] / h[3],
            z: h[2] / h[3],
        };
        (point.x.is_finite() && point.y.is_finite() && point.z.is_finite()).then_some(point)
    }
}

fn intrinsics_of(p: &ProjectionMatrix3x4) -> CameraIntrinsics {
    CameraIntrinsics {
        fx: p.m[0][0],
        fy: p.m[1][1],
        cx: p.m[0][2],
        cy: p.m[1][2],
        skew: p.m[0][1],
    }
}

/// Bouguet's rectification of a calibrated stereo pair whose frames are
/// `image_size` `(width, height)` (see the module docs).
///
/// `None` when either calibration is unusable, the cameras share a centre
/// (zero baseline), the sizes are empty, or the lens has no inverse at the
/// image corners.
pub fn stereo_rectify(
    model: &StereoCameraModel,
    image_size: (u32, u32),
    config: StereoRectifyConfig,
) -> Option<StereoRectification> {
    use crate::CalibrationStatus::Calibrated;
    if model.left.status() != Calibrated || model.right.status() != Calibrated {
        return None;
    }
    let new_size = config.new_size.unwrap_or(image_size);
    if image_size.0 == 0 || image_size.1 == 0 || new_size.0 == 0 || new_size.1 == 0 {
        return None;
    }
    let pose = model.right_from_left;
    let big_t = [pose.translation.x, pose.translation.y, pose.translation.z];

    // Half the relative rotation each way.
    let om = matrix_to_rodrigues(pose.rotation);
    let r_r = rodrigues_to_matrix(RodriguesVector {
        x: -0.5 * om.x,
        y: -0.5 * om.y,
        z: -0.5 * om.z,
    })
    .m;
    let t = mat_vec(r_r, big_t);
    let idx = if t[0].abs() > t[1].abs() { 0 } else { 1 };
    let c = t[idx];
    let nt = norm(t);
    if !(nt.is_finite() && nt > 1e-300) {
        return None;
    }
    // The turn that puts the baseline on the epipolar axis.
    let mut uu = [0.0; 3];
    uu[idx] = if c > 0.0 { 1.0 } else { -1.0 };
    let ww = cross(t, uu);
    let nw = norm(ww);
    let w_r = if nw > 0.0 {
        let ww = scale(ww, (c.abs() / nt).clamp(-1.0, 1.0).acos() / nw);
        rodrigues_to_matrix(RodriguesVector {
            x: ww[0],
            y: ww[1],
            z: ww[2],
        })
        .m
    } else {
        IDENTITY
    };
    let r1 = mat3_mul(w_r, transpose3(r_r));
    let r2 = mat3_mul(w_r, r_r);
    let t_new = mat_vec(r2, big_t);

    // The shared focal length, across the epipolar axis.
    let ratio = if idx == 1 {
        f64::from(new_size.0) / f64::from(image_size.0) / 2.0
    } else {
        f64::from(new_size.1) / f64::from(image_size.1) / 2.0
    };
    let focal_across = |k: CameraIntrinsics| if idx == 0 { k.fy } else { k.fx };
    let mut fc_new =
        (focal_across(model.left.intrinsics) + focal_across(model.right.intrinsics)) * ratio;

    // Principal points: the undistorted image corners centred.
    let (nx, ny) = (f64::from(image_size.0), f64::from(image_size.1));
    let centre = |camera: &CameraCalibration, r: &Matrix3| -> Option<[f64; 2]> {
        let k = CameraIntrinsics::new(fc_new, fc_new, 0.0, 0.0);
        let mut sum = [0.0; 2];
        for i in 0..4 {
            let pixel = PixelCoordinate {
                u: (i % 2) as f64 * (nx - 1.0),
                v: (i / 2) as f64 * (ny - 1.0),
            };
            let p = rectified_pixel(camera, r, k, pixel)?;
            sum[0] += p[0];
            sum[1] += p[1];
        }
        Some([
            (nx - 1.0) / 2.0 - sum[0] / 4.0,
            (ny - 1.0) / 2.0 - sum[1] / 4.0,
        ])
    };
    let mut cc = [centre(&model.left, &r1)?, centre(&model.right, &r2)?];
    if config.zero_disparity {
        for axis in 0..2 {
            let mean = (cc[0][axis] + cc[1][axis]) * 0.5;
            cc[0][axis] = mean;
            cc[1][axis] = mean;
        }
    } else {
        let across = 1 - idx;
        let mean = (cc[0][across] + cc[1][across]) * 0.5;
        cc[0][across] = mean;
        cc[1][across] = mean;
    }

    // Valid and outer rectangles before scaling, in input-size pixels.
    let k1 = CameraIntrinsics::new(fc_new, fc_new, cc[0][0], cc[0][1]);
    let k2 = CameraIntrinsics::new(fc_new, fc_new, cc[1][0], cc[1][1]);
    let (inner1, outer1) = rectangles(&model.left, &r1, k1, image_size)?;
    let (inner2, outer2) = rectangles(&model.right, &r2, k2, image_size)?;

    let (w_new, h_new) = (f64::from(new_size.0), f64::from(new_size.1));
    let c0 = cc;
    let scaled = |c: [f64; 2]| [w_new * c[0] / nx, h_new * c[1] / ny];
    let c_new = [scaled(c0[0]), scaled(c0[1])];
    let mut s = 1.0;
    if let Some(alpha) = config.alpha {
        if !alpha.is_finite() {
            return None;
        }
        let alpha = alpha.clamp(0.0, 1.0);
        let fit = |rect: &Rect, c: [f64; 2], c_0: [f64; 2]| -> [f64; 4] {
            [
                c[0] / (c_0[0] - rect.x),
                c[1] / (c_0[1] - rect.y),
                (w_new - 1.0 - c[0]) / (rect.x + rect.width - c_0[0]),
                (h_new - 1.0 - c[1]) / (rect.y + rect.height - c_0[1]),
            ]
        };
        let s0 = fit(&inner1, c_new[0], c0[0])
            .into_iter()
            .chain(fit(&inner2, c_new[1], c0[1]))
            .fold(f64::NEG_INFINITY, f64::max);
        let s1 = fit(&outer1, c_new[0], c0[0])
            .into_iter()
            .chain(fit(&outer2, c_new[1], c0[1]))
            .fold(f64::INFINITY, f64::min);
        s = s0 * (1.0 - alpha) + s1 * alpha;
        if !(s.is_finite() && s > 0.0) {
            return None;
        }
    }
    fc_new *= s;

    let mut p1 = [[0.0; 4]; 3];
    let mut p2 = [[0.0; 4]; 3];
    for (p, c) in [(&mut p1, c_new[0]), (&mut p2, c_new[1])] {
        p[0][0] = fc_new;
        p[1][1] = fc_new;
        p[0][2] = c[0];
        p[1][2] = c[1];
        p[2][2] = 1.0;
    }
    p2[idx][3] = t_new[idx] * fc_new;

    let roi = |rect: &Rect, c: [f64; 2], c_0: [f64; 2]| -> PixelRect {
        clip(
            ((rect.x - c_0[0]) * s + c[0]).ceil(),
            ((rect.y - c_0[1]) * s + c[1]).ceil(),
            (rect.width * s).floor(),
            (rect.height * s).floor(),
            new_size,
        )
    };
    let left_valid = roi(&inner1, c_new[0], c0[0]);
    let right_valid = roi(&inner2, c_new[1], c0[1]);

    let t_axis = t_new[idx];
    let q = [
        [1.0, 0.0, 0.0, -c_new[0][0]],
        [0.0, 1.0, 0.0, -c_new[0][1]],
        [0.0, 0.0, 0.0, fc_new],
        [
            0.0,
            0.0,
            -1.0 / t_axis,
            (c_new[0][idx] - c_new[1][idx]) / t_axis,
        ],
    ];

    let all_finite = p1.iter().chain(&p2).flatten().all(|v| v.is_finite())
        && q.iter().flatten().all(|v| v.is_finite());
    all_finite.then_some(StereoRectification {
        r1: RotationMatrix3 { m: r1 },
        r2: RotationMatrix3 { m: r2 },
        p1: ProjectionMatrix3x4::new(p1),
        p2: ProjectionMatrix3x4::new(p2),
        q,
        size: new_size,
        left_valid,
        right_valid,
        vertical: idx == 1,
    })
}

/// The two rectification maps of `rectification` for `model`: each output
/// pixel's source pixel, through the rectified camera, the inverse
/// rectifying rotation and the source lens. Remap each frame with its map
/// (`eidos_geometry::undistort_remap_plan`).
pub fn stereo_rectify_maps(
    model: &StereoCameraModel,
    rectification: &StereoRectification,
) -> Option<(UndistortRemap, UndistortRemap)> {
    Some((
        UndistortRemap::build_rectified(
            &model.left,
            rectification.size,
            rectification.r1,
            rectification.left_intrinsics(),
        )?,
        UndistortRemap::build_rectified(
            &model.right,
            rectification.size,
            rectification.r2,
            rectification.right_intrinsics(),
        )?,
    ))
}

/// Source pixels to rectified pixels (`cv::undistortPoints` with `R` and
/// `P`): each pixel's undistorted ray, rotated by `rotation` (`r1` or `r2`),
/// projected through `new_intrinsics` (`left_intrinsics()` or
/// `right_intrinsics()`). `None` where the lens has no inverse or the ray
/// turns behind the rectified camera.
pub fn rectify_points(
    points: &[PixelCoordinate],
    calibration: &CameraCalibration,
    rotation: RotationMatrix3,
    new_intrinsics: CameraIntrinsics,
) -> Vec<Option<PixelCoordinate>> {
    points
        .iter()
        .map(|&pixel| {
            let p = rectified_pixel(calibration, &rotation.m, new_intrinsics, pixel)?;
            Some(PixelCoordinate { u: p[0], v: p[1] })
        })
        .collect()
}

fn rectified_pixel(
    camera: &CameraCalibration,
    rotation: &Matrix3,
    k: CameraIntrinsics,
    pixel: PixelCoordinate,
) -> Option<[f64; 2]> {
    let ray = unproject_pixel(pixel, camera)?;
    let x = mat_vec(*rotation, [ray.x, ray.y, 1.0]);
    if x[2].is_nan() || x[2] <= 1e-12 {
        return None;
    }
    let p = k.project_normalized(crate::Point2 {
        x: x[0] / x[2],
        y: x[1] / x[2],
    });
    (p.u.is_finite() && p.v.is_finite()).then_some([p.u, p.v])
}

struct Rect {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

/// OpenCV's `getRectangles`: a 9 x 9 grid over the source pixel centres
/// (`0..=width-1`, `0..=height-1`), rectified;
/// `inner` is bounded by the outermost grid rows and columns (the region
/// every edge keeps), `outer` is the bounding box of the whole grid.
fn rectangles(
    camera: &CameraCalibration,
    rotation: &Matrix3,
    k: CameraIntrinsics,
    size: (u32, u32),
) -> Option<(Rect, Rect)> {
    let (w, h) = (f64::from(size.0 - 1), f64::from(size.1 - 1));
    let last = (RECT_GRID - 1) as f64;
    let (mut ix0, mut ix1, mut iy0, mut iy1) = (
        f64::NEG_INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::INFINITY,
    );
    let (mut ox0, mut ox1, mut oy0, mut oy1) = (
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
    );
    for y in 0..RECT_GRID {
        for x in 0..RECT_GRID {
            let pixel = PixelCoordinate {
                u: x as f64 * w / last,
                v: y as f64 * h / last,
            };
            let p = rectified_pixel(camera, rotation, k, pixel)?;
            ox0 = ox0.min(p[0]);
            ox1 = ox1.max(p[0]);
            oy0 = oy0.min(p[1]);
            oy1 = oy1.max(p[1]);
            if x == 0 {
                ix0 = ix0.max(p[0]);
            }
            if x == RECT_GRID - 1 {
                ix1 = ix1.min(p[0]);
            }
            if y == 0 {
                iy0 = iy0.max(p[1]);
            }
            if y == RECT_GRID - 1 {
                iy1 = iy1.min(p[1]);
            }
        }
    }
    Some((
        Rect {
            x: ix0,
            y: iy0,
            width: ix1 - ix0,
            height: iy1 - iy0,
        },
        Rect {
            x: ox0,
            y: oy0,
            width: ox1 - ox0,
            height: oy1 - oy0,
        },
    ))
}

/// `Rect(x, y, width, height) & Rect(0, 0, size)`; empty when they do not
/// overlap.
fn clip(x: f64, y: f64, width: f64, height: f64, size: (u32, u32)) -> PixelRect {
    let (w, h) = (f64::from(size.0), f64::from(size.1));
    let x0 = x.max(0.0);
    let y0 = y.max(0.0);
    let x1 = (x + width).min(w);
    let y1 = (y + height).min(h);
    if !(x1 > x0 && y1 > y0) {
        return PixelRect::default();
    }
    PixelRect {
        x: x0 as u32,
        y: y0 as u32,
        width: (x1 - x0) as u32,
        height: (y1 - y0) as u32,
    }
}
