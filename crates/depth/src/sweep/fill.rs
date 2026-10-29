//! Plane fill for textureless regions: depth where a plane sweep has none
//! because nothing matches (a bare wall, a floor under a sheet of paper).
//!
//! A textureless region is a connected set of pixels whose mean absolute
//! grey gradient is below a threshold. The depths the sweep found on a band
//! around it are fitted with a plane by RANSAC; the region's unfilled pixels
//! take the plane's depth, but only if the plane agrees with the neighbour
//! views through its homography: each neighbour's grey, sampled where the
//! plane sends the region, must match the reference's within a mean
//! absolute difference, over most of the region, in enough views.

use alloc::vec::Vec;

use eidos_calibration::{
    CameraCalibration, Point3, Se3Transform, project_camera_point_checked, se3_compose, se3_inverse,
};
use eidos_core::EidosError;
#[allow(unused_imports)]
use eidos_core::prelude::*;

use super::{SweepView, sample_fixed, transform};
use crate::DepthMap;
use crate::EidosResult;
use crate::depth_map::Rays;

/// RANSAC samples per region.
const RANSAC_ROUNDS: usize = 128;

/// Settings of [`PlaneFill`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlaneFillConfig {
    /// A pixel is textureless where the mean absolute grey gradient
    /// `(|dx| + |dy|) / 2`, averaged over its 5x5 window, is below this
    /// (grey levels).
    pub max_gradient: f32,
    /// Smallest textureless region that is filled (pixels).
    pub min_region: usize,
    /// Width of the band around a region whose depths the plane is fitted
    /// to (1 to 8 pixels).
    pub band: usize,
    /// Smallest confidence a band depth needs to take part in the fit.
    pub min_confidence: f32,
    /// Inlier tolerance of the fit, relative to the depth.
    pub tolerance: f64,
    /// Fewest band depths for a fit (and fewest inliers).
    pub min_points: usize,
    /// Largest mean absolute grey difference (levels) a neighbour may show
    /// through the plane.
    pub max_photometric: f32,
    /// Neighbour views that must agree with the plane (all of them, if
    /// there are fewer).
    pub min_views: usize,
    /// Confidence given to filled depths.
    pub confidence: f32,
}

impl Default for PlaneFillConfig {
    fn default() -> Self {
        Self {
            max_gradient: 3.0,
            min_region: 64,
            band: 6,
            min_confidence: 0.0,
            tolerance: 0.02,
            min_points: 12,
            max_photometric: 12.0,
            min_views: 2,
            confidence: 0.1,
        }
    }
}

/// What one [`PlaneFill::fill`] did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FillReport {
    /// Textureless pixels.
    pub textureless: usize,
    /// Textureless regions of the minimum size with an unfilled pixel.
    pub regions: usize,
    /// Regions whose plane fitted and agreed with the neighbours.
    pub planes: usize,
    /// Pixels filled.
    pub filled: usize,
}

/// Fills the textureless regions of a plane-sweep depth map from the planes
/// their border depths lie on (see the module docs). It keeps its scratch
/// between calls.
#[derive(Clone, Debug, Default)]
pub struct PlaneFill {
    config: PlaneFillConfig,
    rays: Rays,
    gradient: Vec<f32>,
    textureless: Vec<bool>,
    label: Vec<u32>,
    stamp: Vec<u32>,
    stack: Vec<usize>,
    region: Vec<usize>,
    points: Vec<[f64; 3]>,
    fill: Vec<(usize, f64)>,
    /// The progress of the fill begun by `begin`.
    run: FillRun,
}

/// Image rows of the gradient and textureless passes per unit of work.
const PREP_ROWS: usize = 40;

/// Where a fill is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum FillStage {
    #[default]
    Idle,
    Prepare,
    /// The gradient energy and the textureless pixels, [`PREP_ROWS`] image
    /// rows a unit.
    Gradient,
    Textureless,
    /// The region starts, one image row per unit.
    Regions,
    Done,
}

/// A fill's progress between calls of [`PlaneFill::advance`].
#[derive(Clone, Debug, Default)]
struct FillRun {
    stage: FillStage,
    row: usize,
    /// The last region label given.
    id: u32,
    report: FillReport,
}

impl PlaneFill {
    pub fn new(config: PlaneFillConfig) -> Self {
        Self {
            config,
            ..Self::default()
        }
    }

    pub fn config(&self) -> &PlaneFillConfig {
        &self.config
    }

    pub fn set_config(&mut self, config: PlaneFillConfig) {
        self.config = config;
    }

    /// Fills the textureless regions of `out` (the sweep's depth of
    /// `reference` from `neighbours`, through `calibration`). `depth_range`
    /// is the sweep's `(min_depth, max_depth)`; filled depths stay in it.
    pub fn fill(
        &mut self,
        calibration: &CameraCalibration,
        reference: SweepView<'_>,
        neighbours: &[SweepView<'_>],
        depth_range: (f64, f64),
        out: &mut DepthMap,
    ) -> EidosResult<FillReport> {
        self.begin(calibration, reference, out)?;
        loop {
            if let Some(report) = self.advance(
                calibration,
                reference,
                neighbours,
                depth_range,
                out,
                usize::MAX,
            )? {
                return Ok(report);
            }
        }
    }

    /// Starts a fill of `out` (the sweep's depth of `reference`) to be run in
    /// steps by [`advance`](Self::advance). The inputs of every call are the
    /// same as here.
    pub fn begin(
        &mut self,
        calibration: &CameraCalibration,
        reference: SweepView<'_>,
        out: &DepthMap,
    ) -> EidosResult<()> {
        let config = self.config;
        if !(1..=8).contains(&config.band)
            || config.min_points < 3
            || (config.tolerance.is_nan() || config.tolerance <= 0.0)
            || config.min_region == 0
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "plane fill needs a band of 1 to 8, at least 3 points and a tolerance",
            });
        }
        let image = reference.image;
        let (width, height) = (image.width(), image.height());
        if width < 5 || height < 5 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "plane fill image too small",
            });
        }
        if out.width() != width || out.height() != height {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "plane fill depth map differs in size",
            });
        }
        self.rays.update(calibration, width, height);
        self.run = FillRun {
            stage: FillStage::Prepare,
            ..FillRun::default()
        };
        Ok(())
    }

    /// Advances the fill begun by [`begin`](Self::begin) by up to `units`
    /// units: the gradient and textureless pixels (one unit), then one image
    /// row of region starts each. Returns the report once done.
    pub fn advance(
        &mut self,
        calibration: &CameraCalibration,
        reference: SweepView<'_>,
        neighbours: &[SweepView<'_>],
        depth_range: (f64, f64),
        out: &mut DepthMap,
        units: usize,
    ) -> EidosResult<Option<FillReport>> {
        let config = self.config;
        let image = reference.image;
        let (width, height) = (image.width(), image.height());
        let pixels = width * height;
        let mut units = units;
        loop {
            match self.run.stage {
                FillStage::Idle => {
                    return Err(EidosError::InvalidFrameDescriptor {
                        reason: "plane fill advanced before it began",
                    });
                }
                FillStage::Done => return Ok(Some(self.run.report)),
                _ if units == 0 => return Ok(None),
                FillStage::Prepare => {
                    units -= 1;
                    self.gradient.clear();
                    self.gradient.resize(pixels, 0.0);
                    self.textureless.clear();
                    self.textureless.resize(pixels, false);
                    self.run.row = 1;
                    self.run.stage = FillStage::Gradient;
                }
                FillStage::Gradient => {
                    units -= 1;
                    // Gradient energy, a band of image rows a unit.
                    let end = (self.run.row + PREP_ROWS).min(height - 1);
                    for y in self.run.row..end {
                        let (up, row, down) = (image.line(y - 1), image.line(y), image.line(y + 1));
                        for x in 1..width - 1 {
                            let dx = (i32::from(row[x + 1]) - i32::from(row[x - 1])).abs();
                            let dy = (i32::from(down[x]) - i32::from(up[x])).abs();
                            self.gradient[y * width + x] = (dx + dy) as f32 * 0.5;
                        }
                    }
                    self.run.row = end;
                    if end == height - 1 {
                        self.run.row = 2;
                        self.run.stage = FillStage::Textureless;
                    }
                }
                FillStage::Textureless => {
                    units -= 1;
                    // The textureless pixels (5x5 windows), a band of rows a unit.
                    let end = (self.run.row + PREP_ROWS).min(height - 2);
                    for y in self.run.row..end {
                        for x in 2..width - 2 {
                            let mut sum = 0.0;
                            for dy in 0..5 {
                                let row = (y + dy - 2) * width + x - 2;
                                sum += self.gradient[row..row + 5].iter().sum::<f32>();
                            }
                            if sum / 25.0 < config.max_gradient {
                                self.textureless[y * width + x] = true;
                                self.run.report.textureless += 1;
                            }
                        }
                    }
                    self.run.row = end;
                    if end == height - 2 {
                        // Connected textureless regions, labelled 1, 2, ...
                        self.label.clear();
                        self.label.resize(pixels, 0);
                        self.stamp.clear();
                        self.stamp.resize(pixels, 0);
                        self.run.row = 0;
                        self.run.stage = FillStage::Regions;
                    }
                }
                FillStage::Regions => {
                    units -= 1;
                    let y = self.run.row;
                    for start in y * width..(y + 1) * width {
                        if !self.textureless[start] || self.label[start] != 0 {
                            continue;
                        }
                        self.run.id += 1;
                        let id = self.run.id;
                        self.region.clear();
                        self.stack.clear();
                        self.stack.push(start);
                        self.label[start] = id;
                        while let Some(p) = self.stack.pop() {
                            self.region.push(p);
                            let (x, y) = (p % width, p / width);
                            let visit = |q: usize, stack: &mut Vec<usize>, label: &mut Vec<u32>| {
                                if self.textureless[q] && label[q] == 0 {
                                    label[q] = id;
                                    stack.push(q);
                                }
                            };
                            if x > 0 {
                                visit(p - 1, &mut self.stack, &mut self.label);
                            }
                            if x + 1 < width {
                                visit(p + 1, &mut self.stack, &mut self.label);
                            }
                            if y > 0 {
                                visit(p - width, &mut self.stack, &mut self.label);
                            }
                            if y + 1 < height {
                                visit(p + width, &mut self.stack, &mut self.label);
                            }
                        }
                        if self.region.len() < config.min_region
                            || !self.region.iter().any(|&p| out.depth[p] == 0.0)
                        {
                            continue;
                        }
                        self.run.report.regions += 1;
                        let region = core::mem::take(&mut self.region);
                        let filled = self.fill_region(
                            &region,
                            id,
                            calibration,
                            reference,
                            neighbours,
                            depth_range,
                            out,
                        );
                        self.region = region;
                        if let Some(n) = filled {
                            self.run.report.planes += 1;
                            self.run.report.filled += n;
                        }
                    }
                    self.run.row += 1;
                    if self.run.row == height {
                        self.run.stage = FillStage::Done;
                    }
                }
            }
        }
    }

    /// Fits the plane of region `region` (label `id`) and fills its
    /// unfilled pixels if the plane agrees with the neighbours. Returns the
    /// number filled, `None` when no plane was accepted.
    fn fill_region(
        &mut self,
        region: &[usize],
        id: u32,
        calibration: &CameraCalibration,
        reference: SweepView<'_>,
        neighbours: &[SweepView<'_>],
        depth_range: (f64, f64),
        out: &mut DepthMap,
    ) -> Option<usize> {
        let config = self.config;
        let (width, height) = (reference.image.width(), reference.image.height());
        // The confident depths of the band around the region.
        self.points.clear();
        let band = config.band as isize;
        for &p in region {
            let (x, y) = ((p % width) as isize, (p / width) as isize);
            for dy in -band..=band {
                for dx in -band..=band {
                    let (nx, ny) = (x + dx, y + dy);
                    if nx < 0 || ny < 0 || nx >= width as isize || ny >= height as isize {
                        continue;
                    }
                    let q = ny as usize * width + nx as usize;
                    if self.label[q] == id || self.stamp[q] == id {
                        continue;
                    }
                    self.stamp[q] = id;
                    let z = f64::from(out.depth[q]);
                    if z > 0.0 && out.confidence[q] >= config.min_confidence {
                        let r = self.rays.rays[q];
                        if r[0].is_finite() {
                            self.points.push([r[0] * z, r[1] * z, z]);
                        }
                    }
                }
            }
        }
        if self.points.len() < config.min_points {
            return None;
        }

        // RANSAC over three-point planes, then the median offset of the
        // inliers. Deterministic: the same frame gives the same planes.
        let count = self.points.len();
        let mut state = 0x9E37_79B9_7F4A_7C15u64 ^ u64::from(id);
        let mut best: Option<([f64; 3], f64, usize)> = None;
        let inlier = |normal: &[f64; 3], d: f64, p: &[f64; 3]| {
            let dot = normal[0] * p[0] + normal[1] * p[1] + normal[2] * p[2];
            (dot - d).abs() <= config.tolerance * p[2]
        };
        for _ in 0..RANSAC_ROUNDS {
            let a = next_index(&mut state, count);
            let b = next_index(&mut state, count);
            let c = next_index(&mut state, count);
            if a == b || b == c || a == c {
                continue;
            }
            let (pa, pb, pc) = (self.points[a], self.points[b], self.points[c]);
            let u = [pb[0] - pa[0], pb[1] - pa[1], pb[2] - pa[2]];
            let v = [pc[0] - pa[0], pc[1] - pa[1], pc[2] - pa[2]];
            let mut normal = [
                u[1] * v[2] - u[2] * v[1],
                u[2] * v[0] - u[0] * v[2],
                u[0] * v[1] - u[1] * v[0],
            ];
            let length =
                (normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2]).sqrt();
            if length.is_nan() || length <= 1e-12 {
                continue;
            }
            normal = normal.map(|x| x / length);
            let d = normal[0] * pa[0] + normal[1] * pa[1] + normal[2] * pa[2];
            let inliers = self.points.iter().filter(|p| inlier(&normal, d, p)).count();
            if best.is_none_or(|(_, _, n)| inliers > n) {
                best = Some((normal, d, inliers));
            }
        }
        let (mut normal, model, _) = best?;
        // The median offset of the model's inliers.
        let mut offsets: Vec<f64> = self
            .points
            .iter()
            .filter(|p| inlier(&normal, model, p))
            .map(|p| normal[0] * p[0] + normal[1] * p[1] + normal[2] * p[2])
            .collect();
        if offsets.len() < config.min_points || offsets.len() * 10 < count * 6 {
            return None;
        }
        offsets.sort_by(f64::total_cmp);
        let mut d = offsets[offsets.len() / 2];
        if d < 0.0 {
            normal = normal.map(|x| -x);
            d = -d;
        }
        if d.is_nan() || d <= 0.0 {
            return None;
        }

        // The region's unfilled pixels that the plane meets in front.
        self.fill.clear();
        for &p in region {
            if out.depth[p] != 0.0 {
                continue;
            }
            let r = self.rays.rays[p];
            if !r[0].is_finite() {
                continue;
            }
            let dot = normal[0] * r[0] + normal[1] * r[1] + normal[2];
            if dot.is_nan() || dot <= 0.0 {
                continue;
            }
            let z = d / dot;
            if z >= depth_range.0 && z <= depth_range.1 {
                self.fill.push((p, z));
            }
        }
        if self.fill.is_empty() {
            return None;
        }

        // Photometric check through the plane: each neighbour's grey where
        // the plane sends the reference pixel must match the reference's.
        let required = config.min_views.min(neighbours.len()).max(1);
        let mut accepted = 0usize;
        for view in neighbours {
            let relative = se3_compose(
                se3_inverse(view.reference_from_camera),
                reference.reference_from_camera,
            );
            if self.photometric_agrees(&relative, calibration, reference, *view) {
                accepted += 1;
            }
        }
        if accepted < required {
            return None;
        }

        for &(p, z) in &self.fill {
            out.depth[p] = z as f32;
            out.confidence[p] = config.confidence;
            out.views[p] = accepted.min(usize::from(u8::MAX)) as u8;
        }
        Some(self.fill.len())
    }

    /// Whether `view` agrees with the planar depths in `self.fill`: over
    /// most of them the view's grey matches the reference's to within the
    /// photometric threshold.
    fn photometric_agrees(
        &self,
        relative: &Se3Transform,
        calibration: &CameraCalibration,
        reference: SweepView<'_>,
        view: SweepView<'_>,
    ) -> bool {
        let (width, height) = (view.image.width(), view.image.height());
        let (max_x, max_y) = ((width - 1) as f64, (height - 1) as f64);
        let ref_width = reference.image.width();
        let (mut inside, mut sum) = (0usize, 0f32);
        for &(p, z) in &self.fill {
            let r = self.rays.rays[p];
            let point = Point3 {
                x: r[0] * z,
                y: r[1] * z,
                z,
            };
            let Some(px) = project_camera_point_checked(transform(relative, point), calibration)
            else {
                continue;
            };
            if px.u < 0.0 || px.v < 0.0 || px.u > max_x || px.v > max_y {
                continue;
            }
            let grey = sample_fixed(view.image, px.u as f32, px.v as f32);
            let here = reference.image.at(p % ref_width, p / ref_width);
            inside += 1;
            sum += f32::from(grey.abs_diff(here));
        }
        inside * 2 >= self.fill.len()
            && inside > 0
            && sum / inside as f32 <= self.config.max_photometric
    }
}

/// A uniform index below `len` from a xorshift state.
fn next_index(state: &mut u64, len: usize) -> usize {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    (*state % len as u64) as usize
}
