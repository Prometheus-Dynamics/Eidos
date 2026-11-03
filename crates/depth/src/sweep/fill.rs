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

#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
mod rvv;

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
/// Pixel-ray rows made per unit of work (`FillStage::Rays`).
const RAY_ROWS: usize = 8;

/// Where a fill is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum FillStage {
    #[default]
    Idle,
    Prepare,
    /// The pixel rays, [`RAY_ROWS`] rows a unit, before any use.
    Rays,
    /// The gradient energy and the textureless pixels, [`PREP_ROWS`] image
    /// rows a unit.
    Gradient,
    Textureless,
    /// The region starts, one image row per unit.
    Regions,
    Done,
}

/// Region pixels (gather, fill candidates) and neighbour depths (photometric
/// check) per unit of work.
const REGION_PIXELS: usize = 1024;
/// RANSAC rounds per unit of work.
const RANSAC_PER_UNIT: usize = 16;
/// Pixels a unit's flood visits (a region's flood runs over several units).
const FLOOD_PIXELS: usize = 8192;

/// Where a region's plane fit is (see `PlaneFill::fit_step`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum FitStage {
    #[default]
    Gather,
    Ransac,
    Plane,
    Fill,
    Photometric,
}

/// A region's plane fit and fill, kept between units of work: its
/// position in the region, the RANSAC state and best model so far, and the
/// photometric check's progress.
#[derive(Clone, Debug, Default)]
struct RegionFit {
    id: u32,
    stage: FitStage,
    cursor: usize,
    state: u64,
    best: Option<([f64; 3], f64, usize)>,
    /// The fitted plane: unit normal and offset (positive).
    normal: [f64; 3],
    offset: f64,
    view: usize,
    inside: usize,
    sum: f32,
    accepted: usize,
}

/// A fill's progress between calls of [`PlaneFill::advance`].
#[derive(Clone, Debug, Default)]
struct FillRun {
    stage: FillStage,
    row: usize,
    /// The next pixel to look at for a region start.
    next: usize,
    /// Whether a region's flood is in progress (its stack is in `stack`).
    flooding: bool,
    /// The region being fitted, if one is.
    fit: Option<RegionFit>,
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

    /// The unit the fill is at, for step traces (a region's fit by its
    /// step, a region's flood by `flood`).
    pub fn unit_name(&self) -> &'static str {
        if let Some(fit) = &self.run.fit {
            return match fit.stage {
                FitStage::Gather => "fit-gather",
                FitStage::Ransac => "fit-ransac",
                FitStage::Plane => "fit-plane",
                FitStage::Fill => "fit-fill",
                FitStage::Photometric => "fit-photometric",
            };
        }
        match self.run.stage {
            FillStage::Idle => "idle",
            FillStage::Prepare => "prepare",
            FillStage::Rays => "rays",
            FillStage::Gradient => "gradient",
            FillStage::Textureless => "textureless",
            FillStage::Regions if self.run.flooding => "flood",
            FillStage::Regions => "regions",
            FillStage::Done => "done",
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
        self.rays.begin(calibration, width, height);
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
                    self.run.stage = FillStage::Rays;
                }
                FillStage::Rays => {
                    units -= 1;
                    let made = self.rays.rows_made().unwrap_or(height);
                    if self.rays.build_rows(made + RAY_ROWS) {
                        self.run.stage = FillStage::Gradient;
                    }
                }
                FillStage::Gradient => {
                    units -= 1;
                    // Gradient energy, a band of image rows a unit.
                    let end = (self.run.row + PREP_ROWS).min(height - 1);
                    for y in self.run.row..end {
                        let (up, row, down) = (image.line(y - 1), image.line(y), image.line(y + 1));
                        let out = &mut self.gradient[y * width..(y + 1) * width];
                        #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
                        if rvv::available() {
                            rvv::gradient_row(up, row, down, out);
                            continue;
                        }
                        gradient_row(up, row, down, out);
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
                        let window = &self.gradient[(y - 2) * width..(y + 3) * width];
                        let out = &mut self.textureless[y * width..(y + 1) * width];
                        #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
                        if rvv::available() {
                            self.run.report.textureless +=
                                rvv::textureless_row(window, width, config.max_gradient, out);
                            continue;
                        }
                        self.run.report.textureless +=
                            textureless_row(window, width, config.max_gradient, out);
                    }
                    self.run.row = end;
                    if end == height - 2 {
                        // Connected textureless regions, labelled 1, 2, ...
                        self.label.clear();
                        self.label.resize(pixels, 0);
                        self.stamp.clear();
                        self.stamp.resize(pixels, 0);
                        self.run.row = 0;
                        self.run.next = 0;
                        self.run.stage = FillStage::Regions;
                    }
                }
                FillStage::Regions => {
                    units -= 1;
                    // A region in progress takes one unit of its fit.
                    if let Some(mut fit) = self.run.fit.take() {
                        match self.fit_step(
                            &mut fit,
                            calibration,
                            reference,
                            neighbours,
                            depth_range,
                            out,
                        ) {
                            None => self.run.fit = Some(fit),
                            Some(filled) => {
                                if let Some(n) = filled {
                                    self.run.report.planes += 1;
                                    self.run.report.filled += n;
                                }
                            }
                        }
                        continue;
                    }
                    // A region's flood, a bounded number of pixels a unit.
                    if !self.run.flooding {
                        // The next region start (in scan order).
                        let mut start = self.run.next;
                        while start < pixels && !(self.textureless[start] && self.label[start] == 0)
                        {
                            start += 1;
                        }
                        if start == pixels {
                            self.run.stage = FillStage::Done;
                            continue;
                        }
                        self.run.next = start + 1;
                        self.run.id += 1;
                        let id = self.run.id;
                        self.region.clear();
                        self.stack.clear();
                        self.stack.push(start);
                        self.label[start] = id;
                        self.run.flooding = true;
                        continue;
                    }
                    let id = self.run.id;
                    for _ in 0..FLOOD_PIXELS {
                        let Some(p) = self.stack.pop() else {
                            break;
                        };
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
                    if !self.stack.is_empty() {
                        continue;
                    }
                    self.run.flooding = false;
                    if self.region.len() < config.min_region
                        || !self.region.iter().any(|&p| out.depth[p] == 0.0)
                    {
                        continue;
                    }
                    self.run.report.regions += 1;
                    self.points.clear();
                    self.fill.clear();
                    self.run.fit = Some(RegionFit {
                        id,
                        ..RegionFit::default()
                    });
                }
            }
        }
    }

    /// One unit of a region's fit (see [`RegionFit`]): a chunk of its
    /// gather, a few RANSAC rounds, the plane, a chunk of its fill, or a
    /// neighbour's photometric check (the last one commits the fill). Returns
    /// the result once the region is done: `Some(Some(n))` when `n` pixels
    /// were filled, `Some(None)` when no plane was accepted.
    fn fit_step(
        &mut self,
        fit: &mut RegionFit,
        calibration: &CameraCalibration,
        reference: SweepView<'_>,
        neighbours: &[SweepView<'_>],
        depth_range: (f64, f64),
        out: &mut DepthMap,
    ) -> Option<Option<usize>> {
        let config = self.config;
        let (width, height) = (reference.image.width(), reference.image.height());
        let tolerance = config.tolerance;
        let inlier = |normal: &[f64; 3], d: f64, p: &[f64; 3]| {
            let dot = normal[0] * p[0] + normal[1] * p[1] + normal[2] * p[2];
            (dot - d).abs() <= tolerance * p[2]
        };
        match fit.stage {
            FitStage::Gather => {
                // The confident depths of the band around the region.
                let band = config.band as isize;
                let end = (fit.cursor + REGION_PIXELS).min(self.region.len());
                for idx in fit.cursor..end {
                    let p = self.region[idx];
                    let (x, y) = ((p % width) as isize, (p / width) as isize);
                    for dy in -band..=band {
                        for dx in -band..=band {
                            let (nx, ny) = (x + dx, y + dy);
                            if nx < 0 || ny < 0 || nx >= width as isize || ny >= height as isize {
                                continue;
                            }
                            let q = ny as usize * width + nx as usize;
                            if self.label[q] == fit.id || self.stamp[q] == fit.id {
                                continue;
                            }
                            self.stamp[q] = fit.id;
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
                fit.cursor = end;
                if end < self.region.len() {
                    return None;
                }
                if self.points.len() < config.min_points {
                    return Some(None);
                }
                fit.stage = FitStage::Ransac;
                fit.cursor = 0;
                fit.state = 0x9E37_79B9_7F4A_7C15u64 ^ u64::from(fit.id);
                None
            }
            FitStage::Ransac => {
                // RANSAC over three-point planes; deterministic per region.
                let count = self.points.len();
                let end = (fit.cursor + RANSAC_PER_UNIT).min(RANSAC_ROUNDS);
                for _ in fit.cursor..end {
                    let a = next_index(&mut fit.state, count);
                    let b = next_index(&mut fit.state, count);
                    let c = next_index(&mut fit.state, count);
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
                        (normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2])
                            .sqrt();
                    if length.is_nan() || length <= 1e-12 {
                        continue;
                    }
                    normal = normal.map(|x| x / length);
                    let d = normal[0] * pa[0] + normal[1] * pa[1] + normal[2] * pa[2];
                    let inliers = self.points.iter().filter(|p| inlier(&normal, d, p)).count();
                    if fit.best.is_none_or(|(_, _, n)| inliers > n) {
                        fit.best = Some((normal, d, inliers));
                    }
                }
                fit.cursor = end;
                if end < RANSAC_ROUNDS {
                    return None;
                }
                fit.stage = FitStage::Plane;
                None
            }
            FitStage::Plane => {
                // The median offset of the best model's inliers.
                let Some((mut normal, model, _)) = fit.best else {
                    return Some(None);
                };
                let count = self.points.len();
                let mut offsets: Vec<f64> = self
                    .points
                    .iter()
                    .filter(|p| inlier(&normal, model, p))
                    .map(|p| normal[0] * p[0] + normal[1] * p[1] + normal[2] * p[2])
                    .collect();
                if offsets.len() < config.min_points || offsets.len() * 10 < count * 6 {
                    return Some(None);
                }
                offsets.sort_by(f64::total_cmp);
                let mut d = offsets[offsets.len() / 2];
                if d < 0.0 {
                    normal = normal.map(|x| -x);
                    d = -d;
                }
                if d.is_nan() || d <= 0.0 {
                    return Some(None);
                }
                fit.normal = normal;
                fit.offset = d;
                fit.stage = FitStage::Fill;
                fit.cursor = 0;
                None
            }
            FitStage::Fill => {
                // The region's unfilled pixels that the plane meets in front.
                let end = (fit.cursor + REGION_PIXELS).min(self.region.len());
                let normal = fit.normal;
                for idx in fit.cursor..end {
                    let p = self.region[idx];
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
                    let z = fit.offset / dot;
                    if z >= depth_range.0 && z <= depth_range.1 {
                        self.fill.push((p, z));
                    }
                }
                fit.cursor = end;
                if end < self.region.len() {
                    return None;
                }
                if self.fill.is_empty() {
                    return Some(None);
                }
                fit.stage = FitStage::Photometric;
                fit.cursor = 0;
                fit.view = 0;
                fit.inside = 0;
                fit.sum = 0.0;
                fit.accepted = 0;
                None
            }
            FitStage::Photometric => {
                // Each neighbour's grey where the plane sends the reference
                // pixel must match the reference's; the last one commits.
                let required = config.min_views.min(neighbours.len()).max(1);
                if fit.view == neighbours.len() {
                    if fit.accepted < required {
                        return Some(None);
                    }
                    for &(p, z) in &self.fill {
                        out.depth[p] = z as f32;
                        out.confidence[p] = config.confidence;
                        out.views[p] = fit.accepted.min(usize::from(u8::MAX)) as u8;
                    }
                    return Some(Some(self.fill.len()));
                }
                let view = neighbours[fit.view];
                let relative = se3_compose(
                    se3_inverse(view.reference_from_camera),
                    reference.reference_from_camera,
                );
                let end = (fit.cursor + REGION_PIXELS).min(self.fill.len());
                self.photometric_chunk(
                    &self.fill[fit.cursor..end],
                    &relative,
                    calibration,
                    reference,
                    view,
                    &mut fit.inside,
                    &mut fit.sum,
                );
                fit.cursor = end;
                if end < self.fill.len() {
                    return None;
                }
                let (inside, sum) = (fit.inside, fit.sum);
                if inside * 2 >= self.fill.len()
                    && inside > 0
                    && sum / inside as f32 <= config.max_photometric
                {
                    fit.accepted += 1;
                }
                fit.view += 1;
                fit.cursor = 0;
                fit.inside = 0;
                fit.sum = 0.0;
                None
            }
        }
    }

    /// The photometric samples of the fill entries `entries` through
    /// `relative` into `view`: the count that project inside the view and
    /// the sum of the grey differences (see `fit_step`).
    #[allow(clippy::too_many_arguments)]
    fn photometric_chunk(
        &self,
        entries: &[(usize, f64)],
        relative: &Se3Transform,
        calibration: &CameraCalibration,
        reference: SweepView<'_>,
        view: SweepView<'_>,
        inside: &mut usize,
        sum: &mut f32,
    ) {
        let (width, height) = (view.image.width(), view.image.height());
        let (max_x, max_y) = ((width - 1) as f64, (height - 1) as f64);
        let ref_width = reference.image.width();
        for &(p, z) in entries {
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
            *inside += 1;
            *sum += f32::from(grey.abs_diff(here));
        }
    }
}

/// A uniform index below `len` from a xorshift state.
/// The gradient energy of an image row: `out[x] = (|dx| + |dy|) / 2` with
/// central differences from the rows above (`up`) and below (`down`), for
/// `x` in `1..width - 1` (the ends are left as they are).
fn gradient_row(up: &[u8], row: &[u8], down: &[u8], out: &mut [f32]) {
    let width = row.len();
    for x in 1..width - 1 {
        let dx = (i32::from(row[x + 1]) - i32::from(row[x - 1])).abs();
        let dy = (i32::from(down[x]) - i32::from(up[x])).abs();
        out[x] = (dx + dy) as f32 * 0.5;
    }
}

/// The textureless pixels of an image row: `out[x]` is set where the mean
/// gradient energy over the 5x5 window at `x` is below `max_gradient`, for
/// `x` in `2..width - 2`. `window` holds the five gradient rows centred on
/// the row (`width` values each). Returns how many pixels were set.
fn textureless_row(window: &[f32], width: usize, max_gradient: f32, out: &mut [bool]) -> usize {
    let mut count = 0;
    for x in 2..width - 2 {
        let mut sum = 0.0;
        for dy in 0..5 {
            let row = dy * width + x - 2;
            sum += window[row..row + 5].iter().sum::<f32>();
        }
        if sum / 25.0 < max_gradient {
            out[x] = true;
            count += 1;
        }
    }
    count
}

fn next_index(state: &mut u64, len: usize) -> usize {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    (*state % len as u64) as usize
}
