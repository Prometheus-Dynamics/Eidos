use crate::{
    CalibrationEvalReport, CalibrationPointPair, CalibrationView, CameraCalibration,
    CameraIntrinsics, CheckerboardObservation, CheckerboardPattern, CircleGridLayout,
    CircleGridObservation, CircleGridPattern, DistortionCoefficients, DistortionModelCoverage,
    LensModel, PixelCoordinate, Point2, Point3, ProjectionJacobian, reprojection_residuals,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

pub(crate) mod bundle;
pub use bundle::{
    CameraCalibrationConfig, CameraCalibrationFit, CameraPrior, ViewPose, calibrate_camera,
    calibrate_camera_from, fit_view_pose,
};

impl CameraIntrinsics {
    pub fn new(fx: f64, fy: f64, cx: f64, cy: f64) -> Self {
        Self {
            fx,
            fy,
            cx,
            cy,
            skew: 0.0,
        }
    }

    pub fn normalize(self, pixel: PixelCoordinate) -> Point2 {
        let y = (pixel.v - self.cy) / self.fy;
        let x = (pixel.u - self.cx - self.skew * y) / self.fx;
        Point2 { x, y }
    }

    pub fn project_normalized(self, point: Point2) -> PixelCoordinate {
        PixelCoordinate {
            u: self.fx * point.x + self.skew * point.y + self.cx,
            v: self.fy * point.y + self.cy,
        }
    }
}

impl CalibrationView {
    pub fn new(points: Vec<CalibrationPointPair>) -> Self {
        Self { points }
    }

    pub fn len(&self) -> usize {
        self.points.len()
    }

    pub fn is_empty(&self) -> bool {
        self.points.is_empty()
    }
}

impl CheckerboardPattern {
    pub fn new(columns: u32, rows: u32, square_size: f64) -> Self {
        Self {
            columns,
            rows,
            square_size,
        }
    }

    pub fn point_count(self) -> usize {
        self.columns as usize * self.rows as usize
    }

    pub fn is_valid(self) -> bool {
        self.columns > 0 && self.rows > 0 && self.square_size.is_finite() && self.square_size > 0.0
    }

    pub fn object_points_2d(self) -> Option<Vec<Point2>> {
        if !self.is_valid() {
            return None;
        }
        let mut points = Vec::with_capacity(self.point_count());
        for row in 0..self.rows {
            for col in 0..self.columns {
                points.push(Point2 {
                    x: col as f64 * self.square_size,
                    y: row as f64 * self.square_size,
                });
            }
        }
        Some(points)
    }

    pub fn object_points_3d(self) -> Option<Vec<Point3>> {
        Some(
            self.object_points_2d()?
                .into_iter()
                .map(|point| Point3 {
                    x: point.x,
                    y: point.y,
                    z: 0.0,
                })
                .collect(),
        )
    }
}

impl CheckerboardObservation {
    pub fn new(pattern: CheckerboardPattern, image_points: Vec<PixelCoordinate>) -> Self {
        Self {
            pattern,
            image_points,
        }
    }

    pub fn is_complete(&self) -> bool {
        self.pattern.is_valid() && self.image_points.len() == self.pattern.point_count()
    }

    pub fn calibration_view(&self) -> Option<CalibrationView> {
        if !self.is_complete() {
            return None;
        }
        calibration_view_from_target_points(self.pattern.object_points_2d()?, &self.image_points)
    }
}

impl CircleGridPattern {
    pub fn new(columns: u32, rows: u32, spacing: f64, layout: CircleGridLayout) -> Self {
        Self {
            columns,
            rows,
            spacing,
            layout,
        }
    }

    pub fn point_count(self) -> usize {
        self.columns as usize * self.rows as usize
    }

    pub fn is_valid(self) -> bool {
        self.columns > 0 && self.rows > 0 && self.spacing.is_finite() && self.spacing > 0.0
    }

    pub fn object_points_2d(self) -> Option<Vec<Point2>> {
        if !self.is_valid() {
            return None;
        }
        let mut points = Vec::with_capacity(self.point_count());
        for row in 0..self.rows {
            for col in 0..self.columns {
                points.push(match self.layout {
                    CircleGridLayout::Symmetric => Point2 {
                        x: col as f64 * self.spacing,
                        y: row as f64 * self.spacing,
                    },
                    CircleGridLayout::Asymmetric => Point2 {
                        x: (2 * col + row % 2) as f64 * self.spacing,
                        y: row as f64 * self.spacing,
                    },
                });
            }
        }
        Some(points)
    }

    pub fn object_points_3d(self) -> Option<Vec<Point3>> {
        Some(
            self.object_points_2d()?
                .into_iter()
                .map(|point| Point3 {
                    x: point.x,
                    y: point.y,
                    z: 0.0,
                })
                .collect(),
        )
    }
}

impl CircleGridObservation {
    pub fn new(pattern: CircleGridPattern, image_points: Vec<PixelCoordinate>) -> Self {
        Self {
            pattern,
            image_points,
        }
    }

    pub fn is_complete(&self) -> bool {
        self.pattern.is_valid() && self.image_points.len() == self.pattern.point_count()
    }

    pub fn calibration_view(&self) -> Option<CalibrationView> {
        if !self.is_complete() {
            return None;
        }
        calibration_view_from_target_points(self.pattern.object_points_2d()?, &self.image_points)
    }
}

fn calibration_view_from_target_points(
    object_points: Vec<Point2>,
    image_points: &[PixelCoordinate],
) -> Option<CalibrationView> {
    if object_points.len() != image_points.len() {
        return None;
    }
    Some(CalibrationView::new(
        object_points
            .into_iter()
            .zip(image_points.iter())
            .map(|(object, image)| CalibrationPointPair {
                object,
                image: Point2 {
                    x: image.u,
                    y: image.v,
                },
            })
            .collect(),
    ))
}

impl CalibrationEvalReport {
    pub fn new(
        calibration: CameraCalibration,
        object_points: &[Point3],
        image_points: &[PixelCoordinate],
    ) -> Self {
        Self {
            calibration,
            residuals: reprojection_residuals(object_points, image_points, calibration),
            object_points: object_points.len(),
            image_points: image_points.len(),
        }
    }

    #[cfg(feature = "serde")]
    pub fn to_json_string(&self) -> serde_json::Result<String> {
        serde_json::to_string_pretty(self)
    }

    #[cfg(feature = "serde")]
    pub fn from_json_str(data: &str) -> serde_json::Result<Self> {
        serde_json::from_str(data)
    }
}

pub fn brown_conrady_model_coverage() -> DistortionModelCoverage {
    DistortionModelCoverage {
        brown_conrady_radial: true,
        brown_conrady_tangential: true,
        rational_radial: true,
        fisheye_equidistant: true,
    }
}

pub fn distort_norm(point: Point2, dist: DistortionCoefficients, lens_model: LensModel) -> Point2 {
    match lens_model {
        LensModel::Pinhole => distort_norm_pinhole(point, dist),
        LensModel::Fisheye => distort_norm_fisheye(point, dist),
    }
}

/// Runs `$body` with `$distort` bound to the lens model's own forward
/// distortion ([`distort_norm_pinhole`] or [`distort_norm_fisheye`]), one
/// copy of `$body` per model. A per-point loop inside `$body` matches the
/// model once instead of once per point through [`distort_norm`], and the
/// pinhole function inlines into it. Each copy calls the function
/// [`distort_norm`] would call with the same arguments, so results are equal
/// bit for bit. `$body` may `return` or `continue` like any inline block.
macro_rules! with_lens_distortion {
    ($model:expr, |$distort:ident| $body:expr) => {
        match $model {
            $crate::LensModel::Pinhole => {
                let $distort = $crate::camera::distort_norm_pinhole;
                $body
            }
            $crate::LensModel::Fisheye => {
                let $distort = $crate::camera::distort_norm_fisheye;
                $body
            }
        }
    };
}
pub(crate) use with_lens_distortion;

#[inline]
pub fn distort_norm_pinhole(point: Point2, dist: DistortionCoefficients) -> Point2 {
    let x = point.x;
    let y = point.y;
    let r2 = x * x + y * y;
    let r4 = r2 * r2;
    let r6 = r4 * r2;
    let numerator = 1.0 + dist.k1 * r2 + dist.k2 * r4 + dist.k3 * r6;
    let denominator = 1.0 + dist.k4 * r2 + dist.k5 * r4 + dist.k6 * r6;
    let radial = if denominator.abs() <= 1e-12 {
        numerator
    } else {
        numerator / denominator
    };
    let xy2 = 2.0 * x * y;
    let xt = dist.p1 * xy2 + dist.p2 * (r2 + 2.0 * x * x);
    let yt = dist.p1 * (r2 + 2.0 * y * y) + dist.p2 * xy2;
    Point2 {
        x: x * radial + xt,
        y: y * radial + yt,
    }
}

/// The equidistant fisheye model of `cv::fisheye`: `theta_d = theta (1 +
/// k1 theta^2 + k2 theta^4 + k3 theta^6 + k4 theta^8)`, `theta = atan(r)`.
/// The tangential and rational coefficients do not apply.
pub fn distort_norm_fisheye(point: Point2, dist: DistortionCoefficients) -> Point2 {
    let x = point.x;
    let y = point.y;
    let r = (x * x + y * y).sqrt();
    if !r.is_finite() || r <= 1e-12 {
        return point;
    }
    let theta = r.atan();
    let theta2 = theta * theta;
    let theta4 = theta2 * theta2;
    let theta6 = theta4 * theta2;
    let theta8 = theta4 * theta4;
    let theta_d =
        theta * (1.0 + dist.k1 * theta2 + dist.k2 * theta4 + dist.k3 * theta6 + dist.k4 * theta8);
    let scale = theta_d / r;
    Point2 {
        x: x * scale,
        y: y * scale,
    }
}

pub fn undistort_iter(
    distorted: Point2,
    dist: DistortionCoefficients,
    lens_model: LensModel,
    iters: u8,
) -> Point2 {
    let mut point = distorted;
    for _ in 0..iters.clamp(1, 32) {
        let projected = distort_norm(point, dist, lens_model);
        let next = Point2 {
            x: point.x - (projected.x - distorted.x),
            y: point.y - (projected.y - distorted.y),
        };
        // Each step is a pure function of `point`, so once a step leaves it
        // unchanged bit for bit every later step would too: stopping here
        // returns exactly what running all `iters` steps returns.
        if next.x.to_bits() == point.x.to_bits() && next.y.to_bits() == point.y.to_bits() {
            break;
        }
        point = next;
    }
    point
}

pub fn project_camera_point(
    point: Point3,
    calibration: CameraCalibration,
) -> Option<PixelCoordinate> {
    if point.z.abs() < 1e-12 {
        return None;
    }
    let normalized = Point2 {
        x: point.x / point.z,
        y: point.y / point.z,
    };
    let distorted = distort_norm(normalized, calibration.distortion, calibration.lens_model);
    Some(calibration.intrinsics.project_normalized(distorted))
}

/// [`project_camera_point`] with the lens model's distortion function given
/// (see [`with_lens_distortion`]): the same steps, for per-point loops that
/// chose the model once.
#[inline]
pub(crate) fn project_camera_point_with(
    point: Point3,
    calibration: &CameraCalibration,
    distort: impl Fn(Point2, DistortionCoefficients) -> Point2,
) -> Option<PixelCoordinate> {
    if point.z.abs() < 1e-12 {
        return None;
    }
    let normalized = Point2 {
        x: point.x / point.z,
        y: point.y / point.z,
    };
    let distorted = distort(normalized, calibration.distortion);
    Some(calibration.intrinsics.project_normalized(distorted))
}

pub fn project_camera_points(
    points: &[Point3],
    calibration: CameraCalibration,
) -> Vec<Option<PixelCoordinate>> {
    with_lens_distortion!(calibration.lens_model, |distort| {
        points
            .iter()
            .map(|&point| project_camera_point_with(point, &calibration, distort))
            .collect()
    })
}

pub fn undistort_points_iter(
    points: &[Point2],
    dist: DistortionCoefficients,
    lens_model: LensModel,
    iters: u8,
) -> Vec<Point2> {
    points
        .iter()
        .map(|&point| undistort_iter(point, dist, lens_model, iters))
        .collect()
}

pub fn projection_jacobian_numeric(
    point: Point3,
    calibration: CameraCalibration,
    epsilon: f64,
) -> Option<ProjectionJacobian> {
    let base = project_camera_point(point, calibration)?;
    let eps = epsilon.abs().max(1e-9);
    let mut du = [0.0; 3];
    let mut dv = [0.0; 3];
    for axis in 0..3 {
        let mut shifted = point;
        match axis {
            0 => shifted.x += eps,
            1 => shifted.y += eps,
            _ => shifted.z += eps,
        }
        let projected = project_camera_point(shifted, calibration)?;
        du[axis] = (projected.u - base.u) / eps;
        dv[axis] = (projected.v - base.v) / eps;
    }
    Some(ProjectionJacobian {
        du_d_point: du,
        dv_d_point: dv,
    })
}
