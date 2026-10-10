use crate::{
    CalibrationEvalReport, CalibrationOutputReport, CalibrationPointPair, CalibrationView,
    CameraCalibration, CameraCalibrationSolveConfig, CameraCalibrationSolvePlan,
    CameraCalibrationSolveResult, CameraIntrinsics, CharucoHandoffBoundary,
    CheckerboardObservation, CheckerboardPattern, CircleGridLayout, CircleGridObservation,
    CircleGridPattern, DistortionCoefficients, DistortionModelCoverage, LensModel,
    MapCoordinateKind, PixelCoordinate, Point2, Point3, ProjectionJacobian, SolverDiagnostics,
    UndistortMap, reprojection_residuals,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

use crate::CalibrationSolveError;

mod bundle;
pub use bundle::{CameraCalibrationConfig, CameraCalibrationFit, ViewPose, calibrate_camera};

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

impl CalibrationOutputReport {
    pub fn new(
        calibration: CameraCalibration,
        views: &[CalibrationView],
        object_points: &[Point3],
        image_points: &[PixelCoordinate],
    ) -> Self {
        let residuals = reprojection_residuals(object_points, image_points, calibration);
        Self {
            schema_version: 1,
            calibration,
            views: views.len(),
            total_points: views.iter().map(CalibrationView::len).sum(),
            rms_reprojection_error: residuals.rms,
            warnings: Vec::new(),
        }
    }

    #[cfg(feature = "serde")]
    pub fn to_json_string(&self) -> serde_json::Result<String> {
        serde_json::to_string_pretty(self)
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
        point.x -= projected.x - distorted.x;
        point.y -= projected.y - distorted.y;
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

pub fn project_camera_points(
    points: &[Point3],
    calibration: CameraCalibration,
) -> Vec<Option<PixelCoordinate>> {
    points
        .iter()
        .map(|&point| project_camera_point(point, calibration))
        .collect()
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

pub fn generate_undistort_map(
    width: u32,
    height: u32,
    calibration: CameraCalibration,
) -> Option<UndistortMap> {
    if width == 0 || height == 0 {
        return None;
    }
    let mut points = Vec::with_capacity(width as usize * height as usize);
    for y in 0..height {
        for x in 0..width {
            let normalized = calibration.intrinsics.normalize(PixelCoordinate {
                u: x as f64,
                v: y as f64,
            });
            let undistorted = undistort_iter(
                normalized,
                calibration.distortion,
                calibration.lens_model,
                calibration.undistort_iters,
            );
            points.push(Point2 {
                x: calibration.intrinsics.fx * undistorted.x + calibration.intrinsics.cx,
                y: calibration.intrinsics.fy * undistorted.y + calibration.intrinsics.cy,
            });
        }
    }
    Some(UndistortMap {
        width,
        height,
        kind: MapCoordinateKind::SourcePixel,
        points,
    })
}

pub fn camera_calibration_solve_plan() -> CameraCalibrationSolvePlan {
    CameraCalibrationSolvePlan {
        method: "Zhang initialization + fixed-intrinsics extrinsics + bundle adjustment".to_owned(),
        owns_intrinsics_solve: true,
        owns_extrinsics_solve: true,
        owns_bundle_adjustment: true,
        diagnostics: SolverDiagnostics {
            messages: vec![
                "baseline exposes solve ownership and diagnostics before full nonlinear solve"
                    .to_owned(),
            ],
            ..SolverDiagnostics::default()
        },
    }
}

pub fn solve_camera_calibration(
    views: &[CalibrationView],
    config: CameraCalibrationSolveConfig,
) -> Result<CameraCalibrationSolveResult, CalibrationSolveError> {
    if views.len() < config.min_views {
        return Err(CalibrationSolveError::InsufficientViews {
            required: config.min_views,
            provided: views.len(),
        });
    }

    let mut affine_views = Vec::with_capacity(views.len());
    for view in views {
        if view.len() < config.min_points_per_view {
            return Err(CalibrationSolveError::InsufficientPoints {
                required: config.min_points_per_view,
                provided: view.len(),
            });
        }
        affine_views.push(estimate_view_affine(view)?);
    }

    let mut fx = 0.0;
    let mut fy = 0.0;
    let mut skew = 0.0;
    let mut cx = 0.0;
    let mut cy = 0.0;
    for affine in &affine_views {
        fx += (affine.a * affine.a + affine.d * affine.d).sqrt();
        fy += (affine.b * affine.b + affine.e * affine.e).sqrt();
        skew += affine.a * affine.b + affine.d * affine.e;
        cx += affine.tx;
        cy += affine.ty;
    }
    let scale = affine_views.len() as f64;
    fx /= scale;
    fy /= scale;
    skew = if config.estimate_skew {
        skew / scale / fx.max(1e-12)
    } else {
        0.0
    };
    cx /= scale;
    cy /= scale;

    if !fx.is_finite() || !fy.is_finite() || fx <= 0.0 || fy <= 0.0 {
        return Err(CalibrationSolveError::DegenerateGeometry);
    }

    let calibration = CameraCalibration {
        intrinsics: CameraIntrinsics {
            fx,
            fy,
            cx,
            cy,
            skew,
        },
        distortion: DistortionCoefficients::default(),
        undistort_iters: config.undistort_iters,
        lens_model: config.lens_model,
    };
    let synthetic_object_points = solve_object_points(views);
    let synthetic_image_points = solve_image_points(views);
    let report = CalibrationOutputReport::new(
        calibration,
        views,
        &synthetic_object_points,
        &synthetic_image_points,
    );
    let diagnostics = SolverDiagnostics {
        iterations: affine_views.len(),
        initial_error: report.rms_reprojection_error,
        final_error: report.rms_reprojection_error,
        converged: true,
        messages: vec![
            "baseline camera solve estimates an affine planar intrinsics initialization".to_owned(),
            "distortion and nonlinear bundle refinement remain explicit follow-up stages"
                .to_owned(),
        ],
    };

    Ok(CameraCalibrationSolveResult {
        calibration,
        diagnostics,
        report,
    })
}

pub fn charuco_handoff_boundaries() -> [CharucoHandoffBoundary; 3] {
    [
        CharucoHandoffBoundary::DetectorProducesCornersAndIds,
        CharucoHandoffBoundary::ArucoOwnsMarkerDecode,
        CharucoHandoffBoundary::CalibrationOwnsBoardGeometryAndPose,
    ]
}

#[derive(Clone, Copy, Debug, Default)]
struct ViewAffine {
    a: f64,
    b: f64,
    d: f64,
    e: f64,
    tx: f64,
    ty: f64,
}

fn estimate_view_affine(view: &CalibrationView) -> Result<ViewAffine, CalibrationSolveError> {
    let mut normal = [[0.0; 4]; 3];
    for pair in &view.points {
        accumulate_affine_row(
            &mut normal,
            [pair.object.x, pair.object.y, 1.0],
            pair.image.x,
        );
    }
    let x = solve_linear_3x3(normal).ok_or(CalibrationSolveError::DegenerateGeometry)?;

    normal = [[0.0; 4]; 3];
    for pair in &view.points {
        accumulate_affine_row(
            &mut normal,
            [pair.object.x, pair.object.y, 1.0],
            pair.image.y,
        );
    }
    let y = solve_linear_3x3(normal).ok_or(CalibrationSolveError::DegenerateGeometry)?;
    Ok(ViewAffine {
        a: x[0],
        b: x[1],
        tx: x[2],
        d: y[0],
        e: y[1],
        ty: y[2],
    })
}

fn accumulate_affine_row(normal: &mut [[f64; 4]; 3], row: [f64; 3], rhs: f64) {
    for i in 0..3 {
        for j in 0..3 {
            normal[i][j] += row[i] * row[j];
        }
        normal[i][3] += row[i] * rhs;
    }
}

fn solve_linear_3x3(mut a: [[f64; 4]; 3]) -> Option<[f64; 3]> {
    for pivot in 0..3 {
        let mut best = pivot;
        for row in pivot + 1..3 {
            if a[row][pivot].abs() > a[best][pivot].abs() {
                best = row;
            }
        }
        if a[best][pivot].abs() < 1e-12 {
            return None;
        }
        a.swap(pivot, best);
        let div = a[pivot][pivot];
        for value in a[pivot].iter_mut().skip(pivot) {
            *value /= div;
        }
        let pivot_row = a[pivot];
        for (row, row_values) in a.iter_mut().enumerate() {
            if row == pivot {
                continue;
            }
            let factor = row_values[pivot];
            for (col, value) in row_values.iter_mut().enumerate().skip(pivot) {
                *value -= factor * pivot_row[col];
            }
        }
    }
    Some([a[0][3], a[1][3], a[2][3]])
}

fn solve_object_points(views: &[CalibrationView]) -> Vec<Point3> {
    views
        .iter()
        .flat_map(|view| {
            view.points.iter().map(|pair| Point3 {
                x: pair.object.x,
                y: pair.object.y,
                z: 1.0,
            })
        })
        .collect()
}

fn solve_image_points(views: &[CalibrationView]) -> Vec<PixelCoordinate> {
    views
        .iter()
        .flat_map(|view| {
            view.points.iter().map(|pair| PixelCoordinate {
                u: pair.image.x,
                v: pair.image.y,
            })
        })
        .collect()
}
