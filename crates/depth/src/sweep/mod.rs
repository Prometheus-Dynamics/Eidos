//! Multi-view plane-sweep stereo: dense depth for one reference image from
//! neighbouring images of the same camera with known poses.
//!
//! The sweep places `planes` fronto-parallel planes in front of the
//! reference camera, evenly spaced in inverse depth between `max_depth` and
//! `min_depth`. For every plane and neighbour it warps the neighbour into
//! the reference image through the plane (each reference pixel's ray, cut
//! by the plane, projected into the neighbour through the lens model), so a
//! fisheye image needs no rectification. The matching cost is the Hamming
//! distance of census transforms, summed over a small box; the costs of the
//! `best_views` best neighbours are averaged, so a point hidden from some
//! neighbours still matches in the others. Semi-global aggregation
//! ([`crate::sgm`]) then smooths the cost volume, and each pixel takes the
//! plane of least aggregated cost, refined between planes by a parabola.
//!
//! Projecting every pixel at every plane through the lens model would cost
//! more than the matching itself, so the warp is computed exactly
//! ([`project_camera_point_checked`]) on a grid of every `grid_step`-th
//! pixel at every `plane_step`-th plane, and interpolated in between
//! (bilinearly across the image, linearly in inverse depth). The positions
//! vary smoothly in both; the tests bound the interpolation error.

use alloc::vec::Vec;

use eidos_calibration::{
    CalibrationStatus, CameraCalibration, Point3, Se3Transform, project_camera_point_checked,
    se3_compose, se3_inverse,
};
use eidos_core::EidosError;
#[allow(unused_imports)]
use eidos_core::prelude::*;

use crate::EidosResult;
use crate::census::{BoxScratch, CensusWord, MAX_CENSUS_RADIUS, box_sum, census, census_bits};
use crate::depth_map::{DepthMap, Rays};
use crate::image::GreyImage;
use crate::sgm::{PathRows, SgmPaths, aggregate};

/// Most neighbour views one sweep takes.
pub const MAX_SWEEP_VIEWS: usize = 16;

/// The cost of a plane no neighbour sees (the highest cost).
const UNSEEN_COST: u8 = u8::MAX;

/// One image of the sweep and its camera pose.
#[derive(Clone, Copy, Debug)]
pub struct SweepView<'a> {
    pub image: GreyImage<'a>,
    /// The camera's pose in the common reference frame: reference-frame
    /// point `= reference_from_camera * camera point`.
    pub reference_from_camera: Se3Transform,
}

/// Settings of [`PlaneSweep`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlaneSweepConfig {
    /// Nearest depth swept, in the poses' length unit.
    pub min_depth: f64,
    /// Farthest depth swept.
    pub max_depth: f64,
    /// Depth planes, evenly spaced in inverse depth (at least 3).
    pub planes: usize,
    /// Census window radius: 2 is 5x5, 3 is 7x7 (1 to 3).
    pub census_radius: usize,
    /// Radius of the box the per-pixel census distances are summed over
    /// (0 to 2).
    pub cost_radius: usize,
    /// The number of lowest neighbour costs averaged per pixel and plane.
    pub best_views: usize,
    /// Fewest neighbours that must see a pixel's point for it to get a
    /// depth.
    pub min_views: usize,
    /// Semi-global aggregation, or `None` for the plane of least raw cost.
    pub paths: Option<SgmPaths>,
    /// SGM penalty for a one-plane step between neighbouring pixels, in
    /// cost units (a box-summed census distance scaled to 0..255).
    pub p1: u16,
    /// SGM penalty for a larger step.
    pub p2: u16,
    /// Smallest cost margin ([`DepthMap::confidence`]) a depth keeps.
    pub min_margin: f32,
    /// Pixel spacing of the exactly projected warp grid.
    pub grid_step: usize,
    /// Plane spacing of the exactly projected warps.
    pub plane_step: usize,
}

impl Default for PlaneSweepConfig {
    fn default() -> Self {
        Self {
            min_depth: 0.5,
            max_depth: 10.0,
            planes: 64,
            census_radius: 2,
            cost_radius: 1,
            best_views: 2,
            min_views: 1,
            paths: Some(SgmPaths::Eight),
            p1: 12,
            p2: 96,
            min_margin: 0.0,
            grid_step: 4,
            plane_step: 4,
        }
    }
}

impl PlaneSweepConfig {
    fn validate(&self) -> EidosResult<()> {
        let invalid = |reason| Err(EidosError::InvalidFrameDescriptor { reason });
        if !(self.min_depth.is_finite() && self.min_depth > 0.0)
            || !(self.max_depth.is_finite() && self.max_depth > self.min_depth)
        {
            return invalid("plane sweep needs 0 < min_depth < max_depth");
        }
        if self.planes < 3 || self.planes > usize::from(u16::MAX) {
            return invalid("plane sweep needs 3 to 65535 planes");
        }
        if !(1..=MAX_CENSUS_RADIUS).contains(&self.census_radius) || self.cost_radius > 2 {
            return invalid("plane sweep census radius is 1 to 3, cost radius 0 to 2");
        }
        if self.best_views == 0 || self.grid_step == 0 || self.plane_step == 0 {
            return invalid("plane sweep best_views, grid_step and plane_step must be positive");
        }
        Ok(())
    }

    /// The inverse depth of plane `index` (`index` may be fractional):
    /// plane 0 is the farthest.
    pub fn inverse_depth(&self, index: f64) -> f64 {
        let far = 1.0 / self.max_depth;
        let near = 1.0 / self.min_depth;
        far + (near - far) * index / (self.planes - 1) as f64
    }
}

/// What one [`PlaneSweep::compute`] did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SweepReport {
    /// Reference pixels.
    pub pixels: usize,
    /// Pixels that got a depth.
    pub valid: usize,
    /// Planes swept.
    pub planes: usize,
    /// Neighbour views used.
    pub views: usize,
}

/// The pixel-to-grid-cell tables of one axis: per pixel, the cell's first
/// node and the position within the cell.
#[derive(Clone, Debug, Default)]
struct Axis {
    nodes: Vec<usize>,
    cell: Vec<(usize, f32)>,
}

impl Axis {
    fn build(&mut self, len: usize, step: usize) {
        self.nodes.clear();
        let mut at = 0;
        loop {
            self.nodes.push(at.min(len - 1));
            if at >= len - 1 {
                break;
            }
            at += step;
        }
        if self.nodes.len() == 1 {
            self.nodes.push(len - 1);
        }
        self.cell.clear();
        let mut i = 0;
        for p in 0..len {
            while i + 2 < self.nodes.len() && p >= self.nodes[i + 1] {
                i += 1;
            }
            let (a, b) = (self.nodes[i], self.nodes[i + 1]);
            let t = if b > a {
                (p - a) as f32 / (b - a) as f32
            } else {
                0.0
            };
            self.cell.push((i, t));
        }
    }
}

/// Multi-view plane-sweep stereo with semi-global aggregation (see the
/// module docs). It keeps its scratch between calls: once its buffers have
/// grown to the frame size a call allocates nothing.
#[derive(Clone, Debug, Default)]
pub struct PlaneSweep {
    config: PlaneSweepConfig,
    rays: Rays,
    relative: Vec<Se3Transform>,
    xs: Axis,
    ys: Axis,
    /// Per view: the warp grids of the lower and the upper control plane.
    lower: Vec<[f32; 2]>,
    upper: Vec<[f32; 2]>,
    blended: Vec<[f32; 2]>,
    row_nodes: Vec<[f32; 2]>,
    warped: Vec<u8>,
    seen: Vec<bool>,
    /// Census words: `u32` for windows up to 5x5, `u64` beyond.
    census32: [Vec<u32>; 2],
    census64: [Vec<u64>; 2],
    distances: Vec<u16>,
    boxed: Vec<u16>,
    box_scratch: BoxScratch,
    best: Vec<u16>,
    counts: Vec<u8>,
    planar: Vec<u8>,
    volume: Vec<u8>,
    sums: Vec<i16>,
    rows: PathRows,
}

impl PlaneSweep {
    pub fn new(config: PlaneSweepConfig) -> Self {
        Self {
            config,
            ..Self::default()
        }
    }

    pub fn config(&self) -> &PlaneSweepConfig {
        &self.config
    }

    pub fn set_config(&mut self, config: PlaneSweepConfig) {
        self.config = config;
    }

    /// The depth of `reference` from `neighbours` (all images of the camera
    /// `calibration` describes, at its resolution) into `out`.
    pub fn compute(
        &mut self,
        calibration: &CameraCalibration,
        reference: SweepView<'_>,
        neighbours: &[SweepView<'_>],
        out: &mut DepthMap,
    ) -> EidosResult<SweepReport> {
        let config = self.config;
        config.validate()?;
        if calibration.status() != CalibrationStatus::Calibrated {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "plane sweep needs a calibrated camera",
            });
        }
        if neighbours.is_empty() || neighbours.len() > MAX_SWEEP_VIEWS {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "plane sweep takes 1 to 16 neighbour views",
            });
        }
        let (width, height) = (reference.image.width(), reference.image.height());
        if width < 2 || height < 2 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "plane sweep image too small",
            });
        }
        if neighbours
            .iter()
            .any(|n| n.image.width() != width || n.image.height() != height)
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "plane sweep views differ in size",
            });
        }
        let planes = config.planes;
        let pixels = width * height;
        let volume_len = pixels
            .checked_mul(planes)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "plane sweep cost volume overflows",
            })?;

        self.rays.update(calibration, width, height);
        self.xs.build(width, config.grid_step);
        self.ys.build(height, config.grid_step);
        let (gw, gh) = (self.xs.nodes.len(), self.ys.nodes.len());
        let grid_len = gw * gh;
        let views = neighbours.len();
        // Neighbour-from-reference transforms.
        let mut relative = core::mem::take(&mut self.relative);
        relative.clear();
        relative.extend(neighbours.iter().map(|n| {
            se3_compose(
                se3_inverse(n.reference_from_camera),
                reference.reference_from_camera,
            )
        }));

        compact_into(reference.image, &mut self.warped);
        if config.census_radius <= 2 {
            census(
                &self.warped,
                width,
                height,
                config.census_radius,
                &mut self.census32[0],
            );
        } else {
            census(
                &self.warped,
                width,
                height,
                config.census_radius,
                &mut self.census64[0],
            );
        }
        let bits = census_bits(config.census_radius);
        let box_side = 2 * config.cost_radius as u32 + 1;
        let max_sum = bits * box_side * box_side;

        let k = config.best_views.min(views);
        // The costs plane by plane, then transposed to pixel-major for SGM.
        self.planar.clear();
        self.planar.resize(volume_len, UNSEEN_COST);
        self.lower.clear();
        self.lower.resize(views * grid_len, [f32::NAN; 2]);
        self.upper.clear();
        self.upper.resize(views * grid_len, [f32::NAN; 2]);

        let step = config.plane_step;
        let mut lower_plane = 0usize;
        let mut upper_plane = usize::MAX;
        for plane in 0..planes {
            if upper_plane == usize::MAX || plane > upper_plane {
                if upper_plane == usize::MAX {
                    self.control_grids(&relative, calibration, &config, 0, true);
                } else {
                    core::mem::swap(&mut self.lower, &mut self.upper);
                    lower_plane = upper_plane;
                }
                upper_plane = (lower_plane + step).min(planes - 1);
                self.control_grids(&relative, calibration, &config, upper_plane, false);
            }
            let t = if upper_plane > lower_plane {
                (plane - lower_plane) as f32 / (upper_plane - lower_plane) as f32
            } else {
                0.0
            };
            self.best.clear();
            self.best.resize(k * pixels, u16::MAX);
            self.counts.clear();
            self.counts.resize(pixels, 0);
            for (v, neighbour) in neighbours.iter().enumerate() {
                self.view_cost(neighbour.image, v, grid_len, t, &config, max_sum, k);
            }
            // The mean of each pixel's best views (the kept ones are first).
            let out = &mut self.planar[plane * pixels..(plane + 1) * pixels];
            let min_views = config.min_views.max(1);
            for (i, (cost, &count)) in out.iter_mut().zip(&self.counts).enumerate() {
                if usize::from(count) < min_views {
                    continue;
                }
                let kept = usize::from(count).min(k);
                let sum: u32 = (0..kept)
                    .map(|j| u32::from(self.best[j * pixels + i]))
                    .sum();
                let mean = (sum + kept as u32 / 2) / kept as u32;
                *cost = mean.min(u32::from(UNSEEN_COST)) as u8;
            }
        }
        transpose(&self.planar, pixels, planes, &mut self.volume);

        // Aggregate and pick.
        let path_count = match config.paths {
            Some(paths) => {
                aggregate(
                    &self.volume,
                    width,
                    height,
                    planes,
                    paths,
                    i32::from(config.p1),
                    i32::from(config.p2),
                    &mut self.rows,
                    &mut self.sums,
                );
                paths.count()
            }
            None => {
                self.sums.clear();
                self.sums.extend(self.volume.iter().map(|&c| i16::from(c)));
                0
            }
        };
        let offset = path_count * i32::from(config.p2);
        out.reset(width, height);
        let mut valid = 0;
        for i in 0..pixels {
            let ray = self.rays.rays[i];
            if !ray[0].is_finite() {
                continue;
            }
            let costs = &self.sums[i * planes..(i + 1) * planes];
            let Some(Labels {
                best,
                position,
                margin,
            }) = pick_labels(costs, offset)
            else {
                continue;
            };
            if best == 0 || best == planes - 1 || margin < config.min_margin {
                continue;
            }
            // The aggregated costs flatten towards their minimum, which
            // biases the parabola toward whole planes; refine on the raw
            // costs when they bracket the winner.
            let raw = &self.volume[i * planes..(i + 1) * planes];
            let position = refine_raw(raw, best).unwrap_or(position);
            let rho = config.inverse_depth(position);
            if !(rho.is_finite() && rho > 0.0) {
                continue;
            }
            let z = 1.0 / rho;
            let point = Point3 {
                x: ray[0] * z,
                y: ray[1] * z,
                z,
            };
            let seen = relative
                .iter()
                .filter(|pose| {
                    let p = transform(pose, point);
                    project_camera_point_checked(p, calibration).is_some_and(|px| {
                        px.u >= 0.0
                            && px.v >= 0.0
                            && px.u <= (width - 1) as f64
                            && px.v <= (height - 1) as f64
                    })
                })
                .count();
            if seen < config.min_views.max(1) {
                continue;
            }
            out.depth[i] = z as f32;
            out.confidence[i] = margin;
            out.views[i] = seen as u8;
            valid += 1;
        }
        self.relative = relative;
        Ok(SweepReport {
            pixels,
            valid,
            planes,
            views,
        })
    }

    /// The warp grids of every view at control plane `plane`, into the
    /// lower or the upper grids.
    fn control_grids(
        &mut self,
        relative: &[Se3Transform],
        calibration: &CameraCalibration,
        config: &PlaneSweepConfig,
        plane: usize,
        lower: bool,
    ) {
        let rho = config.inverse_depth(plane as f64);
        let (gw, gh) = (self.xs.nodes.len(), self.ys.nodes.len());
        let width = self.xs.cell.len();
        let grids = if lower {
            &mut self.lower
        } else {
            &mut self.upper
        };
        for (pose, grid) in relative.iter().zip(grids.chunks_exact_mut(gw * gh)) {
            for (j, &ny) in self.ys.nodes.iter().enumerate() {
                for (i, &nx) in self.xs.nodes.iter().enumerate() {
                    let ray = self.rays.rays[ny * width + nx];
                    let z = 1.0 / rho;
                    let point = Point3 {
                        x: ray[0] * z,
                        y: ray[1] * z,
                        z,
                    };
                    grid[j * gw + i] = if ray[0].is_finite() {
                        project_camera_point_checked(transform(pose, point), calibration)
                            .map_or([f32::NAN; 2], |p| [p.u as f32, p.v as f32])
                    } else {
                        [f32::NAN; 2]
                    };
                }
            }
        }
    }

    /// The cost of every reference pixel against view `v` at the plane
    /// `t` of the way from the lower to the upper control plane, into
    /// each pixel's `k` best costs (`best`, ascending) and its count of
    /// views that see it (`counts`).
    fn view_cost(
        &mut self,
        image: GreyImage<'_>,
        v: usize,
        grid_len: usize,
        t: f32,
        config: &PlaneSweepConfig,
        max_sum: u32,
        k: usize,
    ) {
        let (width, height) = (image.width(), image.height());
        let pixels = width * height;
        let gw = self.xs.nodes.len();
        self.blended.clear();
        let lower = &self.lower[v * grid_len..(v + 1) * grid_len];
        let upper = &self.upper[v * grid_len..(v + 1) * grid_len];
        self.blended.extend(
            lower
                .iter()
                .zip(upper)
                .map(|(a, b)| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]),
        );
        self.warped.clear();
        self.warped.resize(pixels, 0);
        self.seen.clear();
        self.seen.resize(pixels, false);
        let (max_x, max_y) = ((width - 1) as f32, (height - 1) as f32);
        for y in 0..height {
            let (j, ty) = self.ys.cell[y];
            // The grid nodes interpolated to this row; along the row the
            // position is then linear within each cell.
            self.row_nodes.clear();
            self.row_nodes.extend(
                self.blended[j * gw..(j + 1) * gw]
                    .iter()
                    .zip(&self.blended[(j + 1) * gw..(j + 2) * gw])
                    .map(|(a, b)| [a[0] + (b[0] - a[0]) * ty, a[1] + (b[1] - a[1]) * ty]),
            );
            let warped = &mut self.warped[y * width..(y + 1) * width];
            let seen = &mut self.seen[y * width..(y + 1) * width];
            for i in 0..gw - 1 {
                let (x0, x1) = (self.xs.nodes[i], self.xs.nodes[i + 1]);
                let last = if i + 2 == gw { x1 + 1 } else { x1 };
                let (a, b) = (self.row_nodes[i], self.row_nodes[i + 1]);
                let span = (x1 - x0).max(1) as f32;
                let step = [(b[0] - a[0]) / span, (b[1] - a[1]) / span];
                for x in x0..last {
                    let t = (x - x0) as f32;
                    let (px, py) = (a[0] + step[0] * t, a[1] + step[1] * t);
                    // NaN fails every comparison.
                    if px >= 0.0 && py >= 0.0 && px <= max_x && py <= max_y {
                        warped[x] = sample_fixed(image, px, py);
                        seen[x] = true;
                    }
                }
            }
        }
        let bits = census_bits(config.census_radius) as u16;
        if config.census_radius <= 2 {
            let [reference, warped] = &mut self.census32;
            census(&self.warped, width, height, config.census_radius, warped);
            distances(reference, warped, &self.seen, bits, &mut self.distances);
        } else {
            let [reference, warped] = &mut self.census64;
            census(&self.warped, width, height, config.census_radius, warped);
            distances(reference, warped, &self.seen, bits, &mut self.distances);
        }
        box_sum(
            &self.distances,
            width,
            height,
            config.cost_radius,
            &mut self.box_scratch,
            &mut self.boxed,
        );
        // Merge into each pixel's ascending list of its `k` best costs.
        for (i, (&sum, &seen)) in self.boxed.iter().zip(&self.seen).enumerate() {
            if !seen {
                continue;
            }
            self.counts[i] = self.counts[i].saturating_add(1);
            let mut cost = if max_sum > 255 {
                ((u32::from(sum) * 255 + max_sum / 2) / max_sum) as u16
            } else {
                sum
            };
            for j in 0..k {
                let best = &mut self.best[j * pixels + i];
                let low = cost.min(*best);
                cost = cost.max(*best);
                *best = low;
            }
        }
    }
}

/// The bilinear sample of `image` at `(x, y)` (inside the image) with
/// 8-bit weights, rounded.
#[inline]
fn sample_fixed(image: GreyImage<'_>, x: f32, y: f32) -> u8 {
    let (xi, yi) = ((x * 256.0) as u32, (y * 256.0) as u32);
    let (mut x0, mut fx) = ((xi >> 8) as usize, xi & 255);
    let (mut y0, mut fy) = ((yi >> 8) as usize, yi & 255);
    // The last column or row: sample from the one before at weight 1.
    if x0 + 1 >= image.width() {
        x0 = image.width() - 2;
        fx = 256;
    }
    if y0 + 1 >= image.height() {
        y0 = image.height() - 2;
        fy = 256;
    }
    let (r0, r1) = (image.row(y0), image.row(y0 + 1));
    let top = u32::from(r0[x0]) * (256 - fx) + u32::from(r0[x0 + 1]) * fx;
    let bottom = u32::from(r1[x0]) * (256 - fx) + u32::from(r1[x0 + 1]) * fx;
    ((top * (256 - fy) + bottom * fy + (1 << 15)) >> 16) as u8
}

/// The census distance per pixel, `bits` (the most) where the view does
/// not see it.
fn distances<W: CensusWord>(
    reference: &[W],
    warped: &[W],
    seen: &[bool],
    bits: u16,
    out: &mut Vec<u16>,
) {
    out.clear();
    out.extend(
        reference
            .iter()
            .zip(warped)
            .zip(seen)
            .map(|((&a, &b), &seen)| if seen { (a ^ b).ones() as u16 } else { bits }),
    );
}

/// `planar` (`planes` rows of `pixels`) transposed into `out` (`pixels`
/// rows of `planes`), in blocks of pixels that stay in cache.
fn transpose(planar: &[u8], pixels: usize, planes: usize, out: &mut Vec<u8>) {
    const BLOCK: usize = 64;
    out.clear();
    out.resize(pixels * planes, 0);
    for start in (0..pixels).step_by(BLOCK) {
        let end = (start + BLOCK).min(pixels);
        for plane in 0..planes {
            let row = &planar[plane * pixels..];
            for i in start..end {
                out[i * planes + plane] = row[i];
            }
        }
    }
}

/// `image` copied tight into `out`.
fn compact_into(image: GreyImage<'_>, out: &mut Vec<u8>) {
    out.clear();
    for y in 0..image.height() {
        out.extend_from_slice(image.row(y));
    }
}

/// `pose * point`.
#[inline]
pub(crate) fn transform(pose: &Se3Transform, point: Point3) -> Point3 {
    let m = &pose.rotation.m;
    let t = &pose.translation;
    Point3 {
        x: m[0][0] * point.x + m[0][1] * point.y + m[0][2] * point.z + t.x,
        y: m[1][0] * point.x + m[1][1] * point.y + m[1][2] * point.z + t.y,
        z: m[2][0] * point.x + m[2][1] * point.y + m[2][2] * point.z + t.z,
    }
}

/// The winning label of one pixel's aggregated costs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Labels {
    /// The label of least cost (the first of equal ones).
    pub(crate) best: usize,
    /// `best` refined by the parabola through it and its neighbours.
    pub(crate) position: f64,
    /// `(S2 - S1) / S2`, `S1` the least cost and `S2` the least cost more
    /// than one label away, both with `offset` added.
    pub(crate) margin: f32,
}

/// The winner of `costs` (offset-form sums; `offset` makes them the plain
/// sums), `None` for fewer than three labels.
pub(crate) fn pick_labels(costs: &[i16], offset: i32) -> Option<Labels> {
    if costs.len() < 3 {
        return None;
    }
    let mut best = 0;
    for (d, &c) in costs.iter().enumerate() {
        if c < costs[best] {
            best = d;
        }
    }
    let s1 = i32::from(costs[best]) + offset;
    let s2 = costs
        .iter()
        .enumerate()
        .filter(|&(d, _)| d.abs_diff(best) > 1)
        .map(|(_, &c)| i32::from(c) + offset)
        .min()
        .unwrap_or(s1);
    let margin = if s2 > 0 {
        ((s2 - s1).max(0) as f32 / s2 as f32).min(1.0)
    } else {
        0.0
    };
    let mut position = best as f64;
    if best > 0 && best + 1 < costs.len() {
        let (a, b, c) = (
            f64::from(costs[best - 1]),
            f64::from(costs[best]),
            f64::from(costs[best + 1]),
        );
        let denom = a + c - 2.0 * b;
        if denom > 0.0 {
            position += (a - c) / (2.0 * denom);
        }
    }
    Some(Labels {
        best,
        position,
        margin,
    })
}

/// `best` refined by the parabola through the raw costs around it, when
/// they bracket it (neither neighbour lower).
fn refine_raw(raw: &[u8], best: usize) -> Option<f64> {
    if best == 0 || best + 1 >= raw.len() {
        return None;
    }
    let (a, b, c) = (
        f64::from(raw[best - 1]),
        f64::from(raw[best]),
        f64::from(raw[best + 1]),
    );
    let denom = a + c - 2.0 * b;
    (a >= b && c >= b && denom > 0.0).then(|| best as f64 + (a - c) / (2.0 * denom))
}
