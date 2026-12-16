//! The dense depth output, and the per-pixel rays of a camera it is read
//! back with.

use alloc::vec::Vec;

use eidos_calibration::{CameraCalibration, unproject_rows};

/// A dense depth map of one camera image: per pixel, the depth along the
/// optical axis (the camera-frame `z`, in the poses' length unit) or `0.0`
/// where there is none, a confidence in `[0, 1]` and the number of views
/// behind it. The caller owns it; a matcher resizes it to the frame and
/// overwrites every pixel.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DepthMap {
    width: usize,
    height: usize,
    /// Depth per pixel, row-major; `0.0` where there is none.
    pub depth: Vec<f32>,
    /// Per pixel, the margin of the winning cost: `(S2 - S1) / S2` with `S1`
    /// the best aggregated cost and `S2` the best one more than a label away
    /// (0 where there is no depth).
    pub confidence: Vec<f32>,
    /// Per pixel, the neighbour views that see the point at its depth (in
    /// front of the camera and inside the image); 0 where there is no depth.
    pub views: Vec<u8>,
}

impl DepthMap {
    /// An empty map; the matchers size it.
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    /// Sizes the map to `width x height` and clears every pixel.
    pub fn reset(&mut self, width: usize, height: usize) {
        self.width = width;
        self.height = height;
        let len = width * height;
        for buffer in [&mut self.depth, &mut self.confidence] {
            buffer.clear();
            buffer.resize(len, 0.0);
        }
        self.views.clear();
        self.views.resize(len, 0);
    }

    /// Depth at pixel `(x, y)`, `None` where there is none.
    pub fn at(&self, x: usize, y: usize) -> Option<f32> {
        let depth = self.depth[y * self.width + x];
        (depth > 0.0).then_some(depth)
    }

    /// The pixels with a depth.
    pub fn valid_count(&self) -> usize {
        self.depth.iter().filter(|&&d| d > 0.0).count()
    }

    /// The share of pixels with a depth.
    pub fn coverage(&self) -> f64 {
        if self.depth.is_empty() {
            0.0
        } else {
            self.valid_count() as f64 / self.depth.len() as f64
        }
    }

    /// Clears pixel `index` (no depth).
    pub(crate) fn clear_pixel(&mut self, index: usize) {
        self.depth[index] = 0.0;
        self.confidence[index] = 0.0;
        self.views[index] = 0;
    }
}

/// Maximum number of additional camera ray tables retained by [`Rays`] so a
/// single [`crate::PlaneSweep`], [`crate::PlaneFill`], or
/// [`crate::ConsistencyFilter`] shared across a multi-camera rig switches
/// cameras in O(1) with zero recomputation and zero steady-state allocation.
const MAX_CACHED_CAMERAS: usize = 8;

type RaysKey = (CameraCalibration, usize, usize);

/// The undistorted normalized ray (`x/z`, `y/z`) of every pixel of one
/// camera, kept while the calibration and size stay the same (and retained in
/// a small multi-camera cache when alternating across rig cameras). The table
/// is made a row at a time ([`begin`](Self::begin), then
/// [`build_rows`](Self::build_rows)) so a stage can make the rows it reads.
#[derive(Clone, Debug, Default)]
pub(crate) struct Rays {
    key: Option<RaysKey>,
    /// The camera whose table is being made (rows `..rays.len() / width`).
    pending: Option<RaysKey>,
    /// Per pixel, row-major; `NaN` where the lens has no inverse.
    pub(crate) rays: Vec<[f64; 2]>,
    /// Recently completed ray tables for other cameras on the same rig.
    cache: Vec<(RaysKey, Vec<[f64; 2]>)>,
}

impl Rays {
    /// The rays of `calibration` at `width x height`, computed when either
    /// changed since the last call.
    pub(crate) fn update(&mut self, calibration: &CameraCalibration, width: usize, height: usize) {
        self.begin(calibration, width, height);
        self.build_rows(height);
    }

    /// Starts the table of `calibration` at `width x height` (nothing is
    /// made yet, unless it is whole already). Rows are made by
    /// [`build_rows`](Self::build_rows) before they are read.
    pub(crate) fn begin(&mut self, calibration: &CameraCalibration, width: usize, height: usize) {
        let key = (*calibration, width, height);
        if self.key == Some(key) || self.pending == Some(key) {
            return;
        }
        if let Some(pos) = self.cache.iter().position(|(k, _)| *k == key) {
            if let Some(prev_key) = self.key.take() {
                let (cached_key, cached_rays) = &mut self.cache[pos];
                core::mem::swap(&mut self.rays, cached_rays);
                *cached_key = prev_key;
            } else {
                let (_, cached_rays) = self.cache.swap_remove(pos);
                self.rays = cached_rays;
            }
            self.key = Some(key);
            self.pending = None;
            return;
        }
        if let Some(prev_key) = self.key.take() {
            if self.cache.len() < MAX_CACHED_CAMERAS {
                let prev_rays = core::mem::take(&mut self.rays);
                self.cache.push((prev_key, prev_rays));
            } else {
                self.rays.clear();
            }
        } else {
            self.rays.clear();
        }
        self.rays.reserve(width * height);
        self.pending = Some(key);
    }

    /// The rows of the table begun and not yet whole (`None` once whole).
    pub(crate) fn rows_made(&self) -> Option<usize> {
        let (_, width, _) = self.pending?;
        Some(self.rays.len() / width.max(1))
    }

    /// Makes the rows of the table begun by [`begin`](Self::begin) up to
    /// row `rows` (exclusive, at most the height); true once it is whole.
    pub(crate) fn build_rows(&mut self, rows: usize) -> bool {
        let Some(key) = self.pending else {
            return true;
        };
        let (calibration, width, height) = key;
        let first = self.rays.len() / width.max(1);
        let end = rows.min(height);
        self.rays.extend(
            unproject_rows(&calibration, width, first..end)
                .map(|ray| ray.map_or([f64::NAN; 2], |point| [point.x, point.y])),
        );
        if self.rays.len() < width * height {
            return false;
        }
        self.key = Some(key);
        self.pending = None;
        true
    }
}
