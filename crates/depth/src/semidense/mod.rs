//! Semi-dense depth: a continuous, per-frame alternative to the keyframe
//! plane sweep. The reference keyframe carries one inverse-depth seed per
//! grid cell (the cell's highest-gradient pixel, or the seed carried into
//! the cell from the previous keyframe). Every new frame refines a fixed
//! number of seeds (round robin, so the cost is bounded by the pixel
//! budget). A seed's epipolar curve in the new frame is sampled at a few
//! inverse depths around its estimate, and the candidate whose zero-mean
//! NCC over a photometric pattern is best wins, refined to a sub-sample
//! position on a parabola. The measurement's variance adds the geometric
//! error (one pixel along the curve, mapped to inverse depth through the
//! curve's pixel step) and the photometric error (the match's NCC). It
//! folds into a Gaussian plus uniform-outlier mixture per seed (Vogiatzis
//! and Hernandez 2011; REMODE, Pizzoli, Forster and Scaramuzza 2014). When
//! the reference keyframe changes, seeds are carried into the new keyframe,
//! so each keeps accumulating baseline across keyframes.
//!
//! The curve is not a line for a fisheye lens: every candidate is projected
//! with the camera model, so the search follows the true curve.

use alloc::vec::Vec;

use eidos_calibration::{
    CameraCalibration, Point3, Se3Transform, project_camera_point_checked, se3_compose, se3_inverse,
};

#[allow(unused_imports)]
use eidos_core::prelude::*;

use crate::EidosResult;
use crate::depth_map::{DepthMap, Rays};
use eidos_frame::BorrowedLuma;

#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
mod rvv;
#[cfg(test)]
mod tests;

/// The photometric patterns, as offsets in units of `SemiDenseConfig::pattern_px`:
/// the five-point cross (`patch` 0) and the 3 x 3 block (`patch` 1).
const CROSS: &[(i32, i32)] = &[(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)];
const BLOCK: &[(i32, i32)] = &[
    (-1, -1),
    (0, -1),
    (1, -1),
    (-1, 0),
    (0, 0),
    (1, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
];
/// Most points of a photometric pattern.
const MAX_PATTERN: usize = 9;

/// Most candidates per search pass (a fixed array bound).
const MAX_SAMPLES: usize = 16;

/// Settings of [`SemiDenseFilter`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SemiDenseConfig {
    /// Nearest and farthest depth of the search range and of the outlier model.
    pub min_depth: f64,
    pub max_depth: f64,
    /// Smallest `|dI/dx| + |dI/dy|` (central differences, grey levels) of a
    /// reference pixel that gets a seed.
    pub gradient: f32,
    /// The seeds of a reference: at most one per grid cell of this many
    /// pixels a side (the cell's highest-gradient pixel, or its carried seed).
    pub cell_px: usize,
    /// Seeds refined per frame: round robin over the active pixels.
    pub max_pixels: usize,
    /// Candidates per search pass along the epipolar curve (3 to 16).
    pub samples: usize,
    /// Search passes; each searches a window one step either side of the
    /// previous pass's best candidate.
    pub passes: usize,
    /// Half width of the first search window, in standard deviations.
    pub search_sigmas: f32,
    /// ... and at least this many pixels along the epipolar curve.
    pub search_px: f32,
    /// Smallest NCC of an accepted match.
    pub min_ncc: f32,
    /// Distance in pixels between the points of the photometric pattern.
    pub pattern_px: u8,
    /// The pattern: 0 the five-point cross, 1 the 3 x 3 block.
    pub patch: u8,
    /// Pixel error of the geometric term of a measurement.
    pub geometry_px: f32,
    /// Pixel error per unit of `1 - NCC` (the photometric term).
    pub photometry_px: f32,
    /// A seed converges when its inverse depth's deviation is below this
    /// share of its inverse depth, which is the relative depth deviation.
    pub converged_rel: f32,
    /// ... and its inlier ratio is at least this.
    pub min_inlier: f32,
    /// Beta prior of the inlier ratio (both shapes).
    pub prior_shape: f32,
    /// A seed with at least `reset_after` measurements whose inlier ratio
    /// falls below `reset_inlier` is dropped (and seeded again at the next
    /// keyframe).
    pub reset_after: u8,
    pub reset_inlier: f32,
    /// At a keyframe change, seeds whose inlier ratio is below this are dropped.
    pub carry_inlier: f32,
}

impl Default for SemiDenseConfig {
    fn default() -> Self {
        Self {
            min_depth: 0.3,
            max_depth: 8.0,
            gradient: 12.0,
            cell_px: 5,
            max_pixels: 2048,
            samples: 5,
            passes: 2,
            search_sigmas: 2.0,
            search_px: 1.5,
            min_ncc: 0.7,
            pattern_px: 2,
            patch: 0,
            geometry_px: 0.3,
            photometry_px: 1.0,
            converged_rel: 0.03,
            min_inlier: 0.7,
            prior_shape: 5.0,
            reset_after: 6,
            reset_inlier: 0.2,
            carry_inlier: 0.3,
        }
    }
}

/// What one [`SemiDenseFilter::update`] did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UpdateReport {
    /// Seeds refined this frame.
    pub refined: usize,
    /// Refinements that found an acceptable match.
    pub matched: usize,
}

/// One pixel's seed. An empty seed has `rho == 0`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Seed {
    /// Inverse depth (1/m, along the reference's optical axis).
    rho: f32,
    /// Variance of `rho`.
    var: f32,
    /// Beta prior of the inlier ratio.
    a: f32,
    b: f32,
    /// Measurements folded in (saturating).
    n: u16,
    /// The frame the seed was born in.
    born: u32,
}

/// The motion from the reference camera into another camera: a point `X` of
/// the reference camera is `R X + t` there.
#[derive(Clone, Copy, Debug)]
struct Motion {
    r: [[f64; 3]; 3],
    t: [f64; 3],
}

impl Motion {
    fn new(pose: Se3Transform) -> Self {
        Self {
            r: pose.rotation.m,
            t: [pose.translation.x, pose.translation.y, pose.translation.z],
        }
    }

    /// `R (x, y, 1)` for a reference ray `(x, y)`: the point at depth `z`
    /// is `z a + t` in the other camera.
    fn direction(&self, ray: [f64; 2]) -> [f64; 3] {
        let r = &self.r;
        let v = [ray[0], ray[1], 1.0];
        [
            r[0][0] * v[0] + r[0][1] * v[1] + r[0][2] * v[2],
            r[1][0] * v[0] + r[1][1] * v[1] + r[1][2] * v[2],
            r[2][0] * v[0] + r[2][1] * v[1] + r[2][2] * v[2],
        ]
    }
}

/// The semi-dense depth filter of one camera (see the module docs).
#[derive(Clone, Debug, Default)]
pub struct SemiDenseFilter {
    config: SemiDenseConfig,
    rays: Rays,
    width: usize,
    height: usize,
    /// The reference keyframe's grey, tight.
    reference: Vec<u8>,
    reference_pose: Option<Se3Transform>,
    /// Per pixel of the reference; empty where there is no seed.
    seeds: Vec<Seed>,
    scratch: Vec<Seed>,
    /// Active pixels (image gradient above the threshold), in raster order.
    active: Vec<u32>,
    /// Per grid cell: the highest-gradient pixel (gradient, index).
    pick: Vec<(f32, u32)>,
    /// Per grid cell: the carried seed with the lowest variance (variance, index).
    keep: Vec<(f32, u32)>,
    /// Next active pixel to refine.
    cursor: usize,
    /// Frames seen (the references and the updates).
    frame: u32,
}

impl SemiDenseFilter {
    pub fn new(config: SemiDenseConfig) -> Self {
        Self {
            config,
            ..Self::default()
        }
    }

    pub fn config(&self) -> &SemiDenseConfig {
        &self.config
    }

    /// Forgets every seed and the reference.
    pub fn reset(&mut self) {
        self.reference_pose = None;
        self.seeds.clear();
        self.active.clear();
        self.cursor = 0;
    }

    /// The active pixels of the reference.
    pub fn active_count(&self) -> usize {
        self.active.len()
    }

    /// The active pixels of the reference (raster indices).
    pub fn active_indices(&self) -> &[u32] {
        &self.active
    }

    /// The active pixels that hold a seed.
    pub fn seeded_count(&self) -> usize {
        self.active
            .iter()
            .filter(|&&i| self.seeds[i as usize].rho > 0.0)
            .count()
    }

    /// Frames since the seed at pixel `index` was born, `None` without one.
    pub fn seed_age(&self, index: usize) -> Option<u32> {
        let seed = self.seeds.get(index)?;
        (seed.rho > 0.0).then(|| self.frame.saturating_sub(seed.born))
    }

    /// Frames seen so far.
    pub fn frame(&self) -> u32 {
        self.frame
    }

    /// Makes `image`, seen from `reference_from_camera`, the reference
    /// keyframe. The previous reference's seeds move into it (each point is
    /// projected), seeds whose inlier ratio is below `carry_inlier` are
    /// dropped, and the seeds are kept to one per grid cell of `cell_px`
    /// pixels: the carried seed with the lowest variance, else the cell's
    /// highest-gradient pixel starts a seed mid-range with the range's
    /// quarter as its deviation. The cap keeps the active set within the
    /// per-frame budget.
    pub fn set_reference(
        &mut self,
        calibration: &CameraCalibration,
        image: BorrowedLuma<'_>,
        reference_from_camera: Se3Transform,
    ) -> EidosResult<()> {
        let (width, height) = (image.width(), image.height());
        if (width, height) != (self.width, self.height) {
            self.reset();
            self.width = width;
            self.height = height;
        }
        self.rays.update(calibration, width, height);
        let previous_pose = self.reference_pose;

        image.copy_tight_into(&mut self.reference);
        let cell = self.config.cell_px.max(1);
        let cells_x = width.div_ceil(cell);
        let cells = cells_x * height.div_ceil(cell);
        // The highest-gradient pixel of each cell.
        self.pick.clear();
        self.pick.resize(cells, (0.0, u32::MAX));
        for y in 0..height {
            for x in 0..width {
                let g = self.gradient_at(x, y);
                let c = (y / cell) * cells_x + x / cell;
                if g > self.pick[c].0 {
                    self.pick[c] = (g, (y * width + x) as u32);
                }
            }
        }
        // The previous reference's seeds, moved into this one.
        self.scratch.clear();
        self.scratch.resize(width * height, Seed::default());
        let same_size = self.seeds.len() == width * height;
        if let Some(previous) = previous_pose.filter(|_| same_size) {
            let motion = Motion::new(se3_compose(se3_inverse(reference_from_camera), previous));
            self.carry(calibration, &motion);
        }
        // One seed per cell: the carried one with the lowest variance.
        self.keep.clear();
        self.keep.resize(cells, (f32::INFINITY, u32::MAX));
        for (index, seed) in self.scratch.iter().enumerate() {
            if seed.rho > 0.0 {
                let (x, y) = (index % width, index / width);
                let c = (y / cell) * cells_x + x / cell;
                if seed.var < self.keep[c].0 {
                    self.keep[c] = (seed.var, index as u32);
                }
            }
        }
        self.seeds.clear();
        self.seeds.resize(width * height, Seed::default());
        let (rho_min, rho_max) = self.inverse_range();
        // A quarter of the range: a Gaussian whose peak beats the uniform
        // outlier density, so the first measurement near the prior is an inlier.
        let half = 0.25 * (rho_max - rho_min);
        let prior = Seed {
            rho: (0.5 * (rho_min + rho_max)) as f32,
            var: (half * half) as f32,
            a: self.config.prior_shape,
            b: self.config.prior_shape,
            n: 0,
            born: self.frame,
        };
        let threshold = self.config.gradient;
        for c in 0..cells {
            if self.keep[c].1 != u32::MAX {
                self.seeds[self.keep[c].1 as usize] = self.scratch[self.keep[c].1 as usize];
            } else if self.pick[c].0 >= threshold && self.pick[c].1 != u32::MAX {
                self.seeds[self.pick[c].1 as usize] = prior;
            }
        }
        self.active.clear();
        for (index, seed) in self.seeds.iter().enumerate() {
            if seed.rho > 0.0 {
                self.active.push(index as u32);
            }
        }
        self.reference_pose = Some(reference_from_camera);
        // The round robin carries on across keyframes: restarting it would
        // refine only the first rows whenever keyframes come often.
        self.cursor %= self.active.len().max(1);
        self.frame += 1;
        Ok(())
    }

    /// Refines up to `max_pixels` seeds (round robin) against `image`, the
    /// frame seen from `reference_from_camera`.
    pub fn update(
        &mut self,
        calibration: &CameraCalibration,
        image: BorrowedLuma<'_>,
        reference_from_camera: Se3Transform,
    ) -> EidosResult<UpdateReport> {
        self.frame += 1;
        let mut report = UpdateReport::default();
        let Some(reference_pose) = self.reference_pose else {
            return Ok(report);
        };
        if (image.width(), image.height()) != (self.width, self.height) || self.active.is_empty() {
            return Ok(report);
        }
        self.rays.update(calibration, self.width, self.height);
        let motion = Motion::new(se3_compose(
            se3_inverse(reference_from_camera),
            reference_pose,
        ));
        let budget = self.config.max_pixels.min(self.active.len());
        for _ in 0..budget {
            let index = self.active[self.cursor] as usize;
            self.cursor = (self.cursor + 1) % self.active.len();
            if self.seeds[index].rho <= 0.0 {
                continue;
            }
            report.refined += 1;
            let measurement = self.refine(calibration, image.as_borrowed(), &motion, index);
            if measurement.is_some() {
                report.matched += 1;
            }
            self.fold(index, measurement);
        }
        Ok(report)
    }

    /// Writes into `out` the depth of every converged seed, with its inlier
    /// ratio as confidence and its measurement count as views; other pixels
    /// stay empty. `deviation` receives each converged pixel's relative
    /// depth deviation (the depth's standard deviation over the depth; lower
    /// is better; zero elsewhere).
    pub fn converged(&self, out: &mut DepthMap, deviation: &mut Vec<f32>) {
        out.reset(self.width, self.height);
        deviation.clear();
        deviation.resize(self.width * self.height, 0.0);
        for &index in &self.active {
            let index = index as usize;
            let seed = self.seeds[index];
            if seed.rho <= 0.0 {
                continue;
            }
            let ratio = seed.a / (seed.a + seed.b);
            let rel = seed.var.sqrt() / seed.rho;
            if rel <= self.config.converged_rel && ratio >= self.config.min_inlier {
                out.depth[index] = 1.0 / seed.rho;
                out.confidence[index] = ratio;
                out.views[index] = seed.n.min(255) as u8;
                deviation[index] = rel;
            }
        }
    }

    /// The photometric pattern's radius, at least one pixel.
    fn pattern_radius(&self) -> usize {
        usize::from(self.config.pattern_px.max(1))
    }

    fn pattern(&self) -> &'static [(i32, i32)] {
        if self.config.patch == 0 { CROSS } else { BLOCK }
    }

    fn inverse_range(&self) -> (f64, f64) {
        (1.0 / self.config.max_depth, 1.0 / self.config.min_depth)
    }

    /// `|dI/dx| + |dI/dy|` at a reference pixel (0 on the border).
    fn gradient_at(&self, x: usize, y: usize) -> f32 {
        let w = self.width;
        if x == 0 || y == 0 || x + 1 >= w || y + 1 >= self.height {
            return 0.0;
        }
        let at = |x: usize, y: usize| f32::from(self.reference[y * w + x]);
        (at(x + 1, y) - at(x - 1, y)).abs() + (at(x, y + 1) - at(x, y - 1)).abs()
    }

    /// Moves every seed of the previous reference into `self.scratch` (the
    /// new reference's pixels, active ones only; the lowest variance wins
    /// where two land on one pixel). A seed's inverse depth `rho` gives a
    /// depth `z = 1/rho`; the new depth `z'` scales its deviation of the
    /// inverse depth by `z / z'`.
    fn carry(&mut self, calibration: &CameraCalibration, motion: &Motion) {
        let (width, height) = (self.width, self.height);
        let (max_x, max_y) = ((width - 1) as f64, (height - 1) as f64);
        let carry_inlier = self.config.carry_inlier;
        for index in 0..self.seeds.len() {
            let seed = self.seeds[index];
            if seed.rho <= 0.0 || seed.a / (seed.a + seed.b) < carry_inlier {
                continue;
            }
            let ray = self.rays.rays[index];
            if !ray[0].is_finite() {
                continue;
            }
            let z = 1.0 / f64::from(seed.rho);
            let moved = transform(
                motion,
                Point3 {
                    x: ray[0] * z,
                    y: ray[1] * z,
                    z,
                },
            );
            if moved.z <= 1e-9 {
                continue;
            }
            let Some(pixel) = project_camera_point_checked(moved, calibration) else {
                continue;
            };
            let (u, v) = (pixel.u.round(), pixel.v.round());
            if !(u >= 0.0 && v >= 0.0 && u <= max_x && v <= max_y) {
                continue;
            }
            let target = v as usize * width + u as usize;
            let scale = z / moved.z;
            let candidate = Seed {
                rho: (1.0 / moved.z) as f32,
                var: (f64::from(seed.var) * scale * scale) as f32,
                ..seed
            };
            let slot = &mut self.scratch[target];
            if slot.rho <= 0.0 || candidate.var < slot.var {
                *slot = candidate;
            }
        }
    }

    /// The measurement of the seed at pixel `index` in `image`: its inverse
    /// depth and variance, or `None` when no candidate matches well.
    fn refine(
        &self,
        calibration: &CameraCalibration,
        image: BorrowedLuma<'_>,
        motion: &Motion,
        index: usize,
    ) -> Option<(f64, f64)> {
        let (w, h) = (self.width, self.height);
        let (u, v) = (index % w, index / w);
        let r = self.pattern_radius();
        if u < r + 1 || v < r + 1 || u + r + 1 >= w || v + r + 1 >= h {
            return None;
        }
        let ray = self.rays.rays[index];
        if !ray[0].is_finite() || !ray[1].is_finite() {
            return None;
        }
        let direction = motion.direction(ray);
        let reference = self.reference_pattern(u, v);
        let seed = self.seeds[index];
        let (rho_min, rho_max) = self.inverse_range();
        let rho0 = f64::from(seed.rho);
        let sigma = f64::from(seed.var.sqrt());
        // The window: sigmas of the estimate, and at least `search_px` of
        // pixel travel along the curve (a seed's variance can shrink below
        // what the lens and the matcher resolve).
        let delta = 0.01 * rho0;
        let step_px = match (
            project_at(calibration, &direction, &motion.t, rho0 + delta),
            project_at(calibration, &direction, &motion.t, rho0 - delta),
        ) {
            (Some(near), Some(far)) => (near.0 - far.0).hypot(near.1 - far.1) / (2.0 * delta),
            _ => 0.0,
        };
        let half = (f64::from(self.config.search_sigmas) * sigma)
            .max(f64::from(self.config.search_px) / step_px.max(1e-9));
        let samples = self.config.samples.clamp(3, MAX_SAMPLES);
        let mut lo = (rho0 - half).max(rho_min);
        let mut hi = (rho0 + half).min(rho_max);
        let mut result = None;
        for pass in 0..self.config.passes.max(1) {
            let step = (hi - lo) / (samples - 1) as f64;
            let mut scores = [-2.0f32; MAX_SAMPLES];
            let mut best: Option<(usize, f32)> = None;
            for (k, score) in scores.iter_mut().enumerate().take(samples) {
                let rho = lo + step * k as f64;
                if let Some(ncc) = self.score(
                    calibration,
                    image.as_borrowed(),
                    &direction,
                    &motion.t,
                    rho,
                    &reference,
                ) {
                    *score = ncc;
                    if best.is_none_or(|(_, top)| ncc > top) {
                        best = Some((k, ncc));
                    }
                }
            }
            let best = best.map(|(k, _)| k);
            let k_best = best?;
            let rho_best = lo + step * k_best as f64;
            if pass + 1 == self.config.passes.max(1) {
                let offset = peak_offset(&scores[..samples], k_best);
                let rho = (lo + step * (k_best as f64 + offset)).clamp(rho_min, rho_max);
                result = Some((rho, scores[k_best]));
            }
            lo = (rho_best - step).max(rho_min);
            hi = (rho_best + step).min(rho_max);
        }
        let (rho, ncc) = result?;
        if ncc < self.config.min_ncc {
            return None;
        }
        // The pixel step of the curve per unit inverse depth, at the match.
        let delta = 0.01 * rho;
        let near = project_at(calibration, &direction, &motion.t, rho + delta)?;
        let far = project_at(calibration, &direction, &motion.t, rho - delta)?;
        let step = (near.0 - far.0).hypot(near.1 - far.1) / (2.0 * delta);
        if !(step > 1e-9 && step.is_finite()) {
            return None;
        }
        // Geometric and photometric pixel errors, combined in quadrature.
        let photometric = f64::from(self.config.photometry_px) * f64::from(1.0 - ncc);
        let geometric = f64::from(self.config.geometry_px);
        let pixels = geometric.hypot(photometric);
        let deviation = pixels / step;
        Some((rho, deviation * deviation))
    }

    /// The reference's grey levels at the pattern's points around `(u, v)`
    /// (the pattern's length is used; the rest stays 0). `(u, v)` lies at
    /// least the pattern's radius inside the image.
    fn reference_pattern(&self, u: usize, v: usize) -> [f32; MAX_PATTERN] {
        let (w, r) = (self.width, self.pattern_radius() as i32);
        let mut reference = [0.0f32; MAX_PATTERN];
        for (value, &(dx, dy)) in reference.iter_mut().zip(self.pattern()) {
            let x = (u as i32 + dx * r) as usize;
            let y = (v as i32 + dy * r) as usize;
            *value = f32::from(self.reference[y * w + x]);
        }
        reference
    }

    /// The zero-mean NCC, over the pattern's points, of `reference` (from
    /// [`Self::reference_pattern`]) against the new frame around the
    /// candidate at inverse depth `rho` (`None` outside the frame).
    fn score(
        &self,
        calibration: &CameraCalibration,
        image: BorrowedLuma<'_>,
        direction: &[f64; 3],
        translation: &[f64; 3],
        rho: f64,
        reference: &[f32; MAX_PATTERN],
    ) -> Option<f32> {
        let (x, y) = project_at(calibration, direction, translation, rho)?;
        let r = self.pattern_radius() as f64;
        let (w, h) = (self.width as f64, self.height as f64);
        if !(x >= r + 1.0 && y >= r + 1.0 && x <= w - r - 2.0 && y <= h - r - 2.0) {
            return None;
        }
        let pattern = self.pattern();
        let mut values = [0.0f32; MAX_PATTERN];
        for (value, &(dx, dy)) in values.iter_mut().zip(pattern) {
            *value = bilinear(
                image.as_borrowed(),
                x + f64::from(dx) * r,
                y + f64::from(dy) * r,
            );
        }
        // Both means over the pattern's points only: the arrays' unused
        // tail would pull them toward 0 and break the zero-mean.
        let n = pattern.len();
        #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
        if eidos_frame::rvv::available() {
            return rvv::zncc(&reference[..n], &values[..n]);
        }
        zncc(&reference[..n], &values[..n])
    }

    /// Folds a measurement (inverse depth and variance, or none for a failed
    /// search) into the seed at `index`: a Gaussian inlier around the
    /// measurement and a uniform outlier over the range, moment-matched.
    fn fold(&mut self, index: usize, measurement: Option<(f64, f64)>) {
        let (rho_min, rho_max) = self.inverse_range();
        let uniform = 1.0 / (rho_max - rho_min);
        let init_var = {
            let half = 0.5 * (rho_max - rho_min);
            half * half
        };
        let config = self.config;
        let seed = &mut self.seeds[index];
        let (a, b) = (f64::from(seed.a), f64::from(seed.b));
        let pi = a / (a + b);
        match measurement {
            None => seed.b += 1.0,
            Some((x, tau2)) if seed.n == 0 => {
                // The first match of a seed sets its estimate: the prior's
                // centre is only a range guess. Its variance is widened, as
                // the first match is not yet confirmed.
                seed.rho = x as f32;
                seed.var = (4.0 * tau2).min(init_var) as f32;
                seed.a += 1.0;
            }
            Some((x, tau2)) => {
                let (mu, s2) = (f64::from(seed.rho), f64::from(seed.var));
                let var = s2 + tau2;
                let gauss = (-(x - mu) * (x - mu) / (2.0 * var)).exp()
                    / (2.0 * core::f64::consts::PI * var).sqrt();
                let c1 = pi * gauss;
                let c2 = (1.0 - pi) * uniform;
                let norm = c1 + c2;
                if norm > 0.0 && norm.is_finite() {
                    let c1 = c1 / norm;
                    let c2 = 1.0 - c1;
                    let mu1 = (x * s2 + mu * tau2) / var;
                    let s1 = s2 * tau2 / var;
                    let mean = c1 * mu1 + c2 * mu;
                    let spread = c1 * (s1 + mu1 * mu1) + c2 * (s2 + mu * mu) - mean * mean;
                    seed.rho = mean as f32;
                    seed.var = spread.clamp(1e-12, init_var) as f32;
                    seed.a += c1 as f32;
                    seed.b += c2 as f32;
                } else {
                    seed.b += 1.0;
                }
            }
        }
        seed.n = seed.n.saturating_add(1);
        seed.rho = seed.rho.clamp(rho_min as f32, rho_max as f32);
        if seed.n >= u16::from(config.reset_after)
            && seed.a / (seed.a + seed.b) < config.reset_inlier
        {
            *seed = Seed::default();
        }
    }
}

/// Where the candidate at inverse depth `rho` projects in the other camera
/// (the point `z a + t` with `z = 1/rho`), `None` behind the camera or off
/// the lens model.
fn project_at(
    calibration: &CameraCalibration,
    direction: &[f64; 3],
    translation: &[f64; 3],
    rho: f64,
) -> Option<(f64, f64)> {
    if rho <= 0.0 || !rho.is_finite() {
        return None;
    }
    let z = 1.0 / rho;
    let point = Point3 {
        x: direction[0] * z + translation[0],
        y: direction[1] * z + translation[1],
        z: direction[2] * z + translation[2],
    };
    let pixel = project_camera_point_checked(point, calibration)?;
    Some((pixel.u, pixel.v))
}

/// The sub-sample offset (in candidate steps, within +-0.5) of the parabola
/// through the peak at `k` and its neighbours; 0 at the ends or when the
/// neighbourhood is not a peak.
fn peak_offset(scores: &[f32], k: usize) -> f64 {
    if k == 0 || k + 1 >= scores.len() {
        return 0.0;
    }
    let (l, c, r) = (scores[k - 1], scores[k], scores[k + 1]);
    if l < -1.5 || r < -1.5 {
        return 0.0;
    }
    let denom = f64::from(l - 2.0 * c + r);
    if denom.is_nan() || denom >= 0.0 {
        return 0.0;
    }
    (0.5 * f64::from(l - r) / denom).clamp(-0.5, 0.5)
}

/// Bilinear grey value at a fractional position; the caller keeps the
/// position inside the image.
fn bilinear(image: BorrowedLuma<'_>, x: f64, y: f64) -> f32 {
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = ((x - x0) as f32, (y - y0) as f32);
    let (x0, y0) = (x0 as usize, y0 as usize);
    // The far neighbours clamp at the border (a position on the last row or
    // column has no far neighbour).
    let (x1, y1) = (
        (x0 + 1).min(image.width() - 1),
        (y0 + 1).min(image.height() - 1),
    );
    let p = |xx: usize, yy: usize| f32::from(image.at(xx, yy));
    let top = p(x0, y0) + (p(x1, y0) - p(x0, y0)) * fx;
    let bottom = p(x0, y1) + (p(x1, y1) - p(x0, y1)) * fx;
    top + (bottom - top) * fy
}

/// The zero-mean normalized cross-correlation of two patches of the same
/// size, or `None` where one is flat.
fn zncc(a: &[f32], b: &[f32]) -> Option<f32> {
    debug_assert_eq!(a.len(), b.len(), "zncc over patches of different sizes");
    let n = a.len().min(b.len()) as f32;
    let mean_a = a.iter().sum::<f32>() / n;
    let mean_b = b.iter().sum::<f32>() / n;
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    let (sab, saa, sbb) = crate::rigid_neon::zncc_sums(a, b, mean_a, mean_b);
    #[cfg(not(all(feature = "neon", target_arch = "aarch64")))]
    let (sab, saa, sbb) = {
        let (mut sab, mut saa, mut sbb) = (0.0f32, 0.0f32, 0.0f32);
        for (&x, &y) in a.iter().zip(b.iter()) {
            let (dx, dy) = (x - mean_a, y - mean_b);
            sab += dx * dy;
            saa += dx * dx;
            sbb += dy * dy;
        }
        (sab, saa, sbb)
    };
    let den = (saa * sbb).sqrt();
    (den > 1e-6).then(|| sab / den)
}

/// Rigid map of a point of the reference camera (the motion's `R X + t`).
fn transform(motion: &Motion, p: Point3) -> Point3 {
    let r = &motion.r;
    let t = &motion.t;
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if cfg!(target_feature = "neon") {
        return crate::rigid_neon::rigid(r, *t, p);
    }
    Point3 {
        x: r[0][0] * p.x + r[0][1] * p.y + r[0][2] * p.z + t[0],
        y: r[1][0] * p.x + r[1][1] * p.y + r[1][2] * p.z + t[1],
        z: r[2][0] * p.x + r[2][1] * p.y + r[2][2] * p.z + t[2],
    }
}
