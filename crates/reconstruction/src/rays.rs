//! Per-pixel viewing rays of one calibration, kept between frames.

#[allow(unused_imports)]
use eidos_core::prelude::*;

use eidos_calibration::{CameraCalibration, unproject_rows};

/// Structure-of-arrays view of pixel rays for SIMD-friendly streaming.
#[derive(Clone, Copy, Debug)]
pub(crate) struct RaysSoA<'a> {
    pub x: &'a [f32],
    pub y: &'a [f32],
    pub range_per_depth: &'a [f32],
    pub inv_range_per_depth: &'a [f32],
}

/// The rays of every pixel for the calibration and size last asked for;
/// rebuilt only when either changes. Stored in structure-of-arrays layout so
/// row walks and raycasting load contiguous `f32` lanes directly.
#[derive(Clone, Debug, Default)]
pub(crate) struct RayTable {
    key: Option<(CameraCalibration, usize, usize)>,
    /// The camera whose rows are being made (`prepare_rows`).
    pending: Option<(CameraCalibration, usize, usize)>,
    x: Vec<f32>,
    y: Vec<f32>,
    range_per_depth: Vec<f32>,
    inv_range_per_depth: Vec<f32>,
}

impl RayTable {
    pub fn prepare(
        &mut self,
        calibration: &CameraCalibration,
        width: usize,
        height: usize,
    ) -> RaysSoA<'_> {
        while !self.prepare_rows(calibration, width, height, usize::MAX) {}
        self.table()
    }

    /// The table as made so far (the rows [`prepare_rows`](Self::prepare_rows)
    /// has returned).
    pub fn table(&self) -> RaysSoA<'_> {
        RaysSoA {
            x: &self.x,
            y: &self.y,
            range_per_depth: &self.range_per_depth,
            inv_range_per_depth: &self.inv_range_per_depth,
        }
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
            let cap = width * height;
            self.x.clear();
            self.y.clear();
            self.range_per_depth.clear();
            self.inv_range_per_depth.clear();
            self.x.reserve(cap);
            self.y.reserve(cap);
            self.range_per_depth.reserve(cap);
            self.inv_range_per_depth.reserve(cap);
            self.pending = Some(key);
        }
        let first = self.x.len() / width.max(1);
        let end = first.saturating_add(rows).min(height);
        for ray in unproject_rows(calibration, width, first..end) {
            match ray {
                Some(n) if n.x.is_finite() && n.y.is_finite() => {
                    let rpd = (n.x * n.x + n.y * n.y + 1.0).sqrt();
                    self.x.push(n.x as f32);
                    self.y.push(n.y as f32);
                    self.range_per_depth.push(rpd as f32);
                    self.inv_range_per_depth.push((1.0 / rpd) as f32);
                }
                _ => {
                    self.x.push(f32::NAN);
                    self.y.push(f32::NAN);
                    self.range_per_depth.push(f32::NAN);
                    self.inv_range_per_depth.push(f32::NAN);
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
