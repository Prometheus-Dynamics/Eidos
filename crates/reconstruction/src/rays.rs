//! Per-pixel viewing rays of one calibration, kept between frames.

#[allow(unused_imports)]
use eidos_core::prelude::*;

use eidos_calibration::{CameraCalibration, PixelCoordinate, unproject_pixel};

/// The ray through one pixel centre: the undistorted normalised point
/// `(x/z, y/z)` and `|(x/z, y/z, 1)|`, the range per unit of depth. A
/// pixel the lens model cannot unproject has a NaN `x`.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Ray {
    pub x: f32,
    pub y: f32,
    pub range_per_depth: f32,
}

impl Ray {
    #[inline]
    pub fn is_valid(&self) -> bool {
        !self.x.is_nan()
    }
}

/// The rays of every pixel for the calibration and size last asked for;
/// rebuilt only when either changes.
#[derive(Clone, Debug, Default)]
pub(crate) struct RayTable {
    key: Option<(CameraCalibration, usize, usize)>,
    /// The camera whose rows are being made (`prepare_rows`).
    pending: Option<(CameraCalibration, usize, usize)>,
    rays: Vec<Ray>,
}

impl RayTable {
    pub fn prepare(
        &mut self,
        calibration: &CameraCalibration,
        width: usize,
        height: usize,
    ) -> &[Ray] {
        while !self.prepare_rows(calibration, width, height, usize::MAX) {}
        &self.rays
    }

    /// The table as made so far (the rows [`prepare_rows`](Self::prepare_rows)
    /// has returned).
    pub fn table(&self) -> &[Ray] {
        &self.rays
    }

    /// Makes up to `rows` more rows of the table for this camera (a
    /// previous call's rows for it kept); true once it is whole.
    pub fn prepare_rows(
        &mut self,
        calibration: &CameraCalibration,
        width: usize,
        height: usize,
        rows: usize,
    ) -> bool {
        let key = (*calibration, width, height);
        if self.key == Some(key) {
            return true;
        }
        if self.pending != Some(key) {
            self.rays.clear();
            self.rays.reserve(width * height);
            self.pending = Some(key);
        }
        let first = self.rays.len() / width.max(1);
        let end = first.saturating_add(rows).min(height);
        {
            for y in first..end {
                for x in 0..width {
                    let pixel = PixelCoordinate {
                        u: x as f64,
                        v: y as f64,
                    };
                    let ray = match unproject_pixel(pixel, calibration) {
                        Some(n) if n.x.is_finite() && n.y.is_finite() => Ray {
                            x: n.x as f32,
                            y: n.y as f32,
                            range_per_depth: (n.x * n.x + n.y * n.y + 1.0).sqrt() as f32,
                        },
                        _ => Ray {
                            x: f32::NAN,
                            y: f32::NAN,
                            range_per_depth: f32::NAN,
                        },
                    };
                    self.rays.push(ray);
                }
            }
        }
        if end < height {
            return false;
        }
        self.key = Some(key);
        self.pending = None;
        true
    }
}
