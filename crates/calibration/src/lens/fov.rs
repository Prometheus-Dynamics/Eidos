//! The field of view a calibration describes, through its lens model.
//!
//! A pixel's angle off the optical axis comes from the lens model, not from a
//! pinhole formula: a fisheye's equidistant model maps the distorted radius to
//! the angle itself (`theta_d = theta (1 + k1 theta^2 + ...)`), so its view
//! can pass 180 degrees, which no pinhole ray can.

use crate::{
    CameraCalibration, DistortionCoefficients, LensModel, PixelCoordinate, undistort_norm,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

/// Newton steps of the fisheye angle; it converges in a handful.
const NEWTON_STEPS: usize = 32;

/// Largest fisheye angle off the axis, radians: just short of straight back.
const FISHEYE_MAX_THETA: f64 = core::f64::consts::PI - 1e-6;

/// The field of view of a `width` x `height` image, degrees.
///
/// `horizontal_deg` spans the left and right image edges on the principal
/// point's row, `vertical_deg` the top and bottom edges on its column, and
/// `diagonal_deg` the top-left and bottom-right corners. Each is the angle of
/// one end off the optical axis plus the other's (their difference when the
/// principal point lies outside that span).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FieldOfView {
    pub horizontal_deg: f64,
    pub vertical_deg: f64,
    pub diagonal_deg: f64,
}

/// The angle off the optical axis of the ray `pixel` sees, radians, through
/// the calibration's lens model; `None` when the model has no inverse there
/// or the intrinsics are not usable.
pub fn ray_angle_rad(pixel: PixelCoordinate, calibration: &CameraCalibration) -> Option<f64> {
    let k = calibration.intrinsics;
    if !k.fx.is_normal() || !k.fy.is_normal() || !k.cx.is_finite() || !k.cy.is_finite() {
        return None;
    }
    let distorted = k.normalize(pixel);
    let angle = match calibration.lens_model {
        LensModel::Pinhole => {
            let ray = undistort_norm(distorted, calibration.distortion, LensModel::Pinhole)?;
            (ray.x * ray.x + ray.y * ray.y).sqrt().atan()
        }
        LensModel::Fisheye => fisheye_theta(
            (distorted.x * distorted.x + distorted.y * distorted.y).sqrt(),
            calibration.distortion,
        )?,
    };
    angle.is_finite().then_some(angle)
}

/// The angle `theta` whose equidistant distortion is `theta_d`, by Newton's
/// method, up to just short of 180 degrees.
fn fisheye_theta(theta_d: f64, dist: DistortionCoefficients) -> Option<f64> {
    if !theta_d.is_finite() {
        return None;
    }
    if theta_d <= 1e-12 {
        return Some(0.0);
    }
    let mut theta = theta_d.min(FISHEYE_MAX_THETA);
    for _ in 0..NEWTON_STEPS {
        let t2 = theta * theta;
        let t4 = t2 * t2;
        let t6 = t4 * t2;
        let t8 = t4 * t4;
        let value = theta * (1.0 + dist.k1 * t2 + dist.k2 * t4 + dist.k3 * t6 + dist.k4 * t8);
        let derivative =
            1.0 + 3.0 * dist.k1 * t2 + 5.0 * dist.k2 * t4 + 7.0 * dist.k3 * t6 + 9.0 * dist.k4 * t8;
        if !derivative.is_finite() || derivative <= 1e-12 {
            return None;
        }
        let step = (value - theta_d) / derivative;
        theta = (theta - step).clamp(0.0, FISHEYE_MAX_THETA);
        if step.abs() <= 1e-14 * theta.max(1.0) {
            return Some(theta);
        }
    }
    None
}

/// The field of view of a `width` x `height` image of `calibration`, or
/// `None` when the lens has no inverse at an image edge or corner. The image
/// spans pixel edges `-0.5` to `width - 0.5` (pixel centres at integers).
pub fn field_of_view(
    calibration: &CameraCalibration,
    width: u32,
    height: u32,
) -> Option<FieldOfView> {
    if width == 0 || height == 0 {
        return None;
    }
    let k = calibration.intrinsics;
    let (left, right) = (-0.5, f64::from(width) - 0.5);
    let (top, bottom) = (-0.5, f64::from(height) - 0.5);
    let angle = |u: f64, v: f64| ray_angle_rad(PixelCoordinate { u, v }, calibration);
    // Both ends' angles off the axis, added when the axis lies between them.
    let span =
        |a: f64, b: f64, axis_between: bool| if axis_between { a + b } else { (a - b).abs() };
    let horizontal = span(
        angle(left, k.cy)?,
        angle(right, k.cy)?,
        (left..=right).contains(&k.cx),
    );
    let vertical = span(
        angle(k.cx, top)?,
        angle(k.cx, bottom)?,
        (top..=bottom).contains(&k.cy),
    );
    let diagonal = span(
        angle(left, top)?,
        angle(right, bottom)?,
        (left..=right).contains(&k.cx) && (top..=bottom).contains(&k.cy),
    );
    let fov = FieldOfView {
        horizontal_deg: horizontal.to_degrees(),
        vertical_deg: vertical.to_degrees(),
        diagonal_deg: diagonal.to_degrees(),
    };
    (fov.horizontal_deg.is_finite() && fov.vertical_deg.is_finite() && fov.diagonal_deg.is_finite())
        .then_some(fov)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CameraIntrinsics;

    fn camera(lens_model: LensModel, f: f64, w: u32, h: u32) -> CameraCalibration {
        CameraCalibration {
            intrinsics: CameraIntrinsics {
                fx: f,
                fy: f,
                cx: (f64::from(w) - 1.0) / 2.0,
                cy: (f64::from(h) - 1.0) / 2.0,
                skew: 0.0,
            },
            distortion: DistortionCoefficients::default(),
            undistort_iters: 5,
            lens_model,
        }
    }

    /// A pinhole camera: twice the half-width's arctangent over the focal length.
    #[test]
    fn a_pinhole_view_is_twice_the_arctangent() {
        let fov =
            field_of_view(&camera(LensModel::Pinhole, 500.0, 1000, 600), 1000, 600).expect("fov");
        assert!((fov.horizontal_deg - 2.0 * (500.0f64 / 500.0).atan().to_degrees()).abs() < 1e-9);
        assert!((fov.vertical_deg - 2.0 * (300.0f64 / 500.0).atan().to_degrees()).abs() < 1e-9);
        assert!(fov.diagonal_deg > fov.horizontal_deg && fov.diagonal_deg < 180.0);
    }

    /// A fisheye camera: the angle is the radius over the focal length, so a
    /// short focal length passes 180 degrees, which a pinhole never does.
    #[test]
    fn a_fisheye_view_can_pass_180_degrees() {
        let fisheye =
            field_of_view(&camera(LensModel::Fisheye, 300.0, 1000, 600), 1000, 600).expect("fov");
        assert!((fisheye.horizontal_deg - (1000.0f64 / 300.0).to_degrees()).abs() < 1e-6);
        assert!(fisheye.horizontal_deg > 180.0, "{fisheye:?}");
        let pinhole =
            field_of_view(&camera(LensModel::Pinhole, 300.0, 1000, 600), 1000, 600).expect("fov");
        assert!(pinhole.horizontal_deg < 180.0 && pinhole.horizontal_deg < fisheye.horizontal_deg);
    }

    /// No usable intrinsics: no field of view, never NaN.
    #[test]
    fn unusable_intrinsics_give_no_field_of_view() {
        let mut broken = camera(LensModel::Pinhole, 0.0, 640, 480);
        assert!(field_of_view(&broken, 640, 480).is_none());
        broken.intrinsics.fx = f64::NAN;
        assert!(field_of_view(&broken, 640, 480).is_none());
        assert!(field_of_view(&camera(LensModel::Fisheye, 300.0, 640, 480), 0, 480).is_none());
    }
}
