//! Fusing depth images into the volume.

#[allow(unused_imports)]
use eidos_core::prelude::*;

use eidos_calibration::{CameraCalibration, Point3, Se3Transform, project_camera_point_checked};

use crate::depth::{DepthImage, ReconstructionError, ReconstructionResult};
use crate::rays::RayTable;
use crate::volume::{
    BLOCK_SIDE, BLOCK_VOXELS, GREY_WEIGHT_SCALE, Rigid, TsdfVolume, decode_tsdf, encode_tsdf,
    floor_i32,
};

/// How a depth image is integrated.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IntegrationConfig {
    /// Depths below this (metres) are ignored.
    pub min_depth: f32,
    /// Depths above this (metres) are ignored.
    pub max_depth: f32,
    /// Allocate blocks from every `allocation_stride`-th pixel in each
    /// direction (1: every pixel). Voxels in allocated blocks are updated
    /// from every pixel either way; a stride only risks missing blocks
    /// that a surface touches over fewer pixels than the stride.
    pub allocation_stride: usize,
    /// Update allocated voxels in clear free space too: voxels more than
    /// the truncation distance in front of the surface along their ray,
    /// with no surface within a truncation distance of them across the
    /// image either. They take `+1` at full weight, so surfaces that have
    /// moved away are carved out. Carving never allocates blocks: it
    /// clears space where blocks already exist.
    pub free_space_carving: bool,
    /// Weight factor of observations near silhouettes, where a voxel may
    /// lie beside the surface rather than in front of or behind it:
    /// `+1` observations of voxels beyond the band in front of the surface
    /// with a surface within a truncation distance across the image, and
    /// negative ones of voxels behind the surface with something more than
    /// a truncation distance farther within that distance (background, or
    /// no measurement past an edge). At full weight the first erode convex
    /// shapes seen against a background and the second leave stray surface
    /// beyond edges that rays grazed; a reduced weight lets the views that
    /// see such a voxel squarely decide it, while still marking it
    /// observed, which closes meshes around silhouettes and corners. 0
    /// skips them; 1 treats them as any other observation.
    pub silhouette_weight: f32,
    /// Lower the weight of observations behind the surface linearly from
    /// one voxel behind it to zero at the truncation distance (noisy depth
    /// then thickens surfaces less).
    pub weight_dropoff: bool,
}

impl Default for IntegrationConfig {
    /// Depths from 0.1 m to 10 m, every pixel allocates, carving and
    /// weight drop-off on, silhouette observations at 20 % weight.
    fn default() -> Self {
        Self {
            min_depth: 0.1,
            max_depth: 10.0,
            allocation_stride: 1,
            free_space_carving: true,
            weight_dropoff: true,
            silhouette_weight: 0.2,
        }
    }
}

impl IntegrationConfig {
    fn validate(&self) -> ReconstructionResult<()> {
        if !(self.min_depth.is_finite() && self.min_depth >= 0.0 && self.max_depth > self.min_depth)
        {
            return Err(ReconstructionError::InvalidConfig(
                "depth range must satisfy 0 <= min_depth < max_depth",
            ));
        }
        if !(self.silhouette_weight.is_finite() && (0.0..=1.0).contains(&self.silhouette_weight)) {
            return Err(ReconstructionError::InvalidConfig(
                "silhouette_weight must be in [0, 1]",
            ));
        }
        if self.allocation_stride == 0 {
            return Err(ReconstructionError::InvalidConfig(
                "allocation_stride must be at least 1",
            ));
        }
        Ok(())
    }
}

/// What one integration did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IntegrationReport {
    /// Pixels with a depth in range, a ray and a positive weight.
    pub valid_pixels: usize,
    /// Blocks allocated by this image.
    pub new_blocks: usize,
    /// Blocks whose voxels were visited.
    pub visited_blocks: usize,
    /// Voxel updates made.
    pub updated_voxels: usize,
    /// Blocks a pixel's ray needed but could not allocate (past the block
    /// limit or the coordinate range), counted once per ray.
    pub dropped_blocks: usize,
}

/// Integrates depth images into a [`TsdfVolume`], keeping its scratch
/// (the pixel rays and the list of blocks to visit) between calls.
///
/// Once the blocks a view needs exist, integrating more images of it
/// allocates nothing.
#[derive(Clone, Debug, Default)]
pub struct TsdfIntegrator {
    config: IntegrationConfig,
    rays: RayTable,
    visit: Vec<u32>,
    bounds: DepthBounds,
}

impl TsdfIntegrator {
    pub fn new(config: IntegrationConfig) -> ReconstructionResult<Self> {
        config.validate()?;
        Ok(Self {
            config,
            rays: RayTable::default(),
            visit: Vec::new(),
            bounds: DepthBounds::default(),
        })
    }

    pub fn config(&self) -> &IntegrationConfig {
        &self.config
    }

    /// Fuses `image`, taken by a camera with `calibration` at
    /// `reference_from_camera`, into `volume`.
    ///
    /// Each voxel of each block near the observed surface (and, with
    /// carving, of each allocated block in view) is projected into the
    /// image through the lens model; the depth at the nearest pixel gives
    /// the signed distance along the voxel's ray, which is truncated,
    /// normalised and folded into the voxel's weighted running average
    /// with the pixel's weight, the accumulated weight capped at
    /// [`crate::TsdfConfig::max_weight`]. The depth is interpolated between
    /// the four pixels around the projection where they agree (within half
    /// the truncation distance), else taken from the nearest pixel; grey
    /// is averaged into voxels within two voxels of the surface.
    pub fn integrate(
        &mut self,
        volume: &mut TsdfVolume,
        image: &DepthImage<'_>,
        calibration: &CameraCalibration,
        reference_from_camera: &Se3Transform,
    ) -> ReconstructionResult<IntegrationReport> {
        let reference_from_camera = Rigid::from_se3(reference_from_camera);
        if !reference_from_camera.is_finite() {
            return Err(ReconstructionError::InvalidConfig("pose is not finite"));
        }
        let camera_from_reference = reference_from_camera.inverse();
        let (width, height) = (image.width(), image.height());
        let rays = self.rays.prepare(calibration, width, height);
        let mut report = IntegrationReport::default();

        volume.pass = volume.pass.wrapping_add(1);
        if volume.pass == 0 {
            volume.stamp.fill(0);
            volume.pass = 1;
        }
        let pass = volume.pass;
        self.visit.clear();

        let config = self.config;
        let truncation = volume.config().truncation;
        let block_size = f64::from(volume.block_size());
        let inv_block = 1.0 / block_size;
        let mut max_depth_seen = 0.0f32;

        // Blocks along each ray within the truncation band of its depth.
        let mut last_run: Option<([i32; 3], [i32; 3])> = None;
        let stride = config.allocation_stride;
        let origin = scale(reference_from_camera.t, inv_block);
        for y in 0..height {
            let depths = image.depth_row(y);
            let weights = image.weight_row(y);
            let row_rays = &rays[y * width..(y + 1) * width];
            let allocating_row = y % stride == 0;
            let mut countdown = 0;
            for (x, (&depth, ray)) in depths.iter().zip(row_rays).enumerate() {
                let allocating = allocating_row && countdown == 0;
                countdown = if countdown == 0 {
                    stride - 1
                } else {
                    countdown - 1
                };
                if !(depth >= config.min_depth && depth <= config.max_depth) || !ray.is_valid() {
                    continue;
                }
                if let Some(weights) = weights {
                    let weight = weights[x];
                    if !(weight > 0.0 && weight.is_finite()) {
                        continue;
                    }
                }
                report.valid_pixels += 1;
                max_depth_seen = max_depth_seen.max(depth);
                if !allocating {
                    continue;
                }
                let range = depth * ray.range_per_depth;
                let near = ((range - truncation) / ray.range_per_depth).max(config.min_depth * 0.5);
                let far = (range + truncation) / ray.range_per_depth;
                // The ray in the reference frame, in block units.
                let d = scale(
                    reference_from_camera.rotate([f64::from(ray.x), f64::from(ray.y), 1.0]),
                    inv_block,
                );
                let (near, far) = (f64::from(near), f64::from(far));
                let a = [
                    origin[0] + d[0] * near,
                    origin[1] + d[1] * near,
                    origin[2] + d[2] * near,
                ];
                let b = [
                    origin[0] + d[0] * far,
                    origin[1] + d[1] * far,
                    origin[2] + d[2] * far,
                ];
                if !a
                    .iter()
                    .chain(b.iter())
                    .all(|v| v.is_finite() && v.abs() < 1e9)
                {
                    continue;
                }
                let mut visit = |coords: [i32; 3]| match volume.block_index(coords) {
                    Some(index) => {
                        if volume.stamp[index] != pass {
                            volume.stamp[index] = pass;
                            self.visit.push(index as u32);
                        }
                    }
                    None => match volume.allocate(coords) {
                        Some(index) => {
                            volume.stamp[index] = pass;
                            self.visit.push(index as u32);
                            report.new_blocks += 1;
                        }
                        None => report.dropped_blocks += 1,
                    },
                };
                let (first, last) = (a.map(floor_i32), b.map(floor_i32));
                if (0..3).all(|i| (first[i] - last[i]).abs() <= 1) {
                    // Ends in neighbouring blocks: list every block of the
                    // box they span (at most 2x2x2), which holds the
                    // segment, and which the previous pixel listed already
                    // when its segment ended in the same two blocks. (At
                    // most a few blocks beside the band come in extra.)
                    if last_run == Some((first, last)) {
                        continue;
                    }
                    last_run = Some((first, last));
                    let lo = [0, 1, 2].map(|i| first[i].min(last[i]));
                    let hi = [0, 1, 2].map(|i| first[i].max(last[i]));
                    for z in lo[2]..=hi[2] {
                        for y in lo[1]..=hi[1] {
                            for x in lo[0]..=hi[0] {
                                visit([x, y, z]);
                            }
                        }
                    }
                } else {
                    last_run = None;
                    walk_blocks(a, b, visit);
                }
            }
        }

        // With carving, every other allocated block in view.
        if config.free_space_carving && report.valid_pixels > 0 {
            let radius = 0.5 * 3f64.sqrt() * block_size;
            let focal = calibration
                .intrinsics
                .fx
                .abs()
                .max(calibration.intrinsics.fy.abs());
            let far = f64::from(max_depth_seen + truncation) + radius;
            for index in 0..volume.block_count() {
                if volume.stamp[index] == pass {
                    continue;
                }
                let coords = volume.block_coords()[index];
                let centre = coords.map(|c| (f64::from(c) + 0.5) * block_size);
                let c = camera_from_reference.apply(centre);
                if c[2] > far {
                    continue;
                }
                if c[2] > radius {
                    let Some(pixel) = project_camera_point_checked(
                        Point3 {
                            x: c[0],
                            y: c[1],
                            z: c[2],
                        },
                        calibration,
                    ) else {
                        continue;
                    };
                    // Generous: twice the block's pinhole footprint.
                    let margin = 2.0 * focal * radius / c[2];
                    if pixel.u < -margin
                        || pixel.v < -margin
                        || pixel.u > width as f64 + margin
                        || pixel.v > height as f64 + margin
                    {
                        continue;
                    }
                } else if c[2] < -radius {
                    continue;
                }
                volume.stamp[index] = pass;
                self.visit.push(index as u32);
            }
        }

        report.visited_blocks = self.visit.len();
        let voxel = f64::from(volume.voxel_size());
        let max_weight = volume.config().max_weight;
        let store_grey = volume.config().store_grey && image.has_grey();
        let inv_truncation = 1.0 / truncation;
        let voxel_size = volume.voxel_size();
        let dropoff_span = (truncation - voxel_size).max(1e-6);
        // Four neighbouring depths further apart than this straddle an
        // occlusion edge, and the nearest one is used alone.
        let depth_tolerance = 0.5 * truncation;
        // Grey comes from voxels near the surface only: further along a
        // grazing ray the pixel shows a point well to the side.
        let grey_band = truncation.min(2.0 * voxel_size);
        let focal = calibration
            .intrinsics
            .fx
            .abs()
            .max(calibration.intrinsics.fy.abs());
        self.bounds.build(image, &config);
        let r = camera_from_reference.r;
        let step = [
            [r[0][0] * voxel, r[1][0] * voxel, r[2][0] * voxel],
            [r[0][1] * voxel, r[1][1] * voxel, r[2][1] * voxel],
            [r[0][2] * voxel, r[1][2] * voxel, r[2][2] * voxel],
        ];

        for &block in &self.visit {
            let block = block as usize;
            let coords = volume.block_coords()[block];
            let origin = coords.map(|c| (f64::from(c) * BLOCK_SIDE as f64 + 0.5) * voxel);
            let origin = camera_from_reference.apply(origin);
            let base = block * BLOCK_VOXELS;
            for local in 0..BLOCK_VOXELS {
                let (ix, iy, iz) = (
                    (local & 7) as f64,
                    ((local >> 3) & 7) as f64,
                    (local >> 6) as f64,
                );
                let p = [
                    origin[0] + ix * step[0][0] + iy * step[1][0] + iz * step[2][0],
                    origin[1] + ix * step[0][1] + iy * step[1][1] + iz * step[2][1],
                    origin[2] + ix * step[0][2] + iy * step[1][2] + iz * step[2][2],
                ];
                if p[2] <= f64::from(config.min_depth) * 0.5 {
                    continue;
                }
                let Some(pixel) = project_camera_point_checked(
                    Point3 {
                        x: p[0],
                        y: p[1],
                        z: p[2],
                    },
                    calibration,
                ) else {
                    continue;
                };
                let (u, v) = (floor_i32(pixel.u + 0.5), floor_i32(pixel.v + 0.5));
                if u < 0 || v < 0 || u as usize >= width || v as usize >= height {
                    continue;
                }
                let (u, v) = (u as usize, v as usize);
                let mut depth = image.depth(u, v);
                if !(depth >= config.min_depth && depth <= config.max_depth) {
                    continue;
                }
                let mut weight = image.weight(u, v);
                if !(weight > 0.0 && weight.is_finite()) {
                    continue;
                }
                let z = p[2] as f32;
                // The interpolated depth lies within `depth_tolerance` of
                // the nearest one, and `range_per_depth` is at least 1, so
                // a voxel this far behind the surface is always skipped
                // below: stop before the interpolation and the square root.
                if depth + depth_tolerance - z < -truncation {
                    continue;
                }
                if let Some(smooth) =
                    bilinear_depth(image, pixel.u, pixel.v, depth_tolerance, &config)
                {
                    depth = smooth;
                }
                let range_per_depth =
                    ((p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt() / p[2]) as f32;
                let sdf = (depth - z) * range_per_depth;
                if sdf < -truncation {
                    continue;
                }
                // Silhouettes: a voxel within a truncation distance (across
                // the image) of a depth edge may lie beside the surface
                // rather than in front of or behind it.
                let radius = focal * f64::from(truncation) / p[2];
                if sdf > truncation {
                    // Free space along this ray. It is clear free space
                    // when every surface around is a truncation distance
                    // farther too; otherwise the voxel may sit beside a
                    // silhouette.
                    let (nearest, _) = self.bounds.around(u, v, radius);
                    if nearest - z > truncation {
                        if !config.free_space_carving {
                            continue;
                        }
                    } else {
                        weight *= config.silhouette_weight;
                        if weight <= 0.0 {
                            continue;
                        }
                    }
                } else if sdf < 0.0 {
                    // Behind the surface along this ray. Where the image
                    // shows something more than a truncation distance
                    // farther around (background, or no measurement past
                    // an edge), the ray may only have grazed an edge with
                    // the voxel outside it.
                    let (_, farthest) = self.bounds.around(u, v, radius);
                    if farthest - z > truncation {
                        weight *= config.silhouette_weight;
                        if weight <= 0.0 {
                            continue;
                        }
                    }
                }
                if config.weight_dropoff && sdf < -voxel_size {
                    weight *= (truncation + sdf) / dropoff_span;
                    if weight <= 0.0 {
                        continue;
                    }
                }
                let observed = (sdf * inv_truncation).min(1.0);
                let index = base + local;
                let old_weight = volume.weight[index];
                let total = old_weight + weight;
                let stored = decode_tsdf(volume.tsdf[index]);
                volume.tsdf[index] = encode_tsdf((stored * old_weight + observed * weight) / total);
                volume.weight[index] = total.min(max_weight);
                if store_grey
                    && sdf.abs() <= grey_band
                    && let Some(grey) = image.grey(u, v)
                {
                    let old = f32::from(volume.grey_weight[index]) / GREY_WEIGHT_SCALE;
                    let grey_total = old + weight;
                    volume.grey[index] =
                        (volume.grey[index] * old + f32::from(grey) * weight) / grey_total;
                    volume.grey_weight[index] =
                        (grey_total.min(max_weight) * GREY_WEIGHT_SCALE).round() as u16;
                }
                report.updated_voxels += 1;
            }
        }
        Ok(report)
    }
}

/// The depth at sub-pixel `(u, v)` interpolated between the four pixels
/// around it, when all four hold a depth in the configured range and lie
/// within `tolerance` of each other.
#[inline]
fn bilinear_depth(
    image: &DepthImage<'_>,
    u: f64,
    v: f64,
    tolerance: f32,
    config: &IntegrationConfig,
) -> Option<f32> {
    let (x0, y0) = (floor_i32(u), floor_i32(v));
    if x0 < 0 || y0 < 0 {
        return None;
    }
    let (x, y) = (x0 as usize, y0 as usize);
    if x + 1 >= image.width() || y + 1 >= image.height() {
        return None;
    }
    let d = [
        image.depth(x, y),
        image.depth(x + 1, y),
        image.depth(x, y + 1),
        image.depth(x + 1, y + 1),
    ];
    let (mut lo, mut hi) = (d[0], d[0]);
    for &value in &d {
        if !(value >= config.min_depth && value <= config.max_depth) {
            return None;
        }
        lo = lo.min(value);
        hi = hi.max(value);
    }
    if hi - lo > tolerance {
        return None;
    }
    let (fx, fy) = ((u - f64::from(x0)) as f32, (v - f64::from(y0)) as f32);
    let top = d[0] + (d[1] - d[0]) * fx;
    let bottom = d[2] + (d[3] - d[2]) * fx;
    Some(top + (bottom - top) * fy)
}

/// Pixel tiles at the finest level of [`DepthBounds`].
const TILE: usize = 1 << TILE_SHIFT;
const TILE_SHIFT: usize = 2;

/// The nearest and the farthest depth around each pixel at several radii:
/// a pyramid of square tiles (4, 8, 16, ... pixels) holding the smallest
/// and the largest depth over each tile and its eight neighbours. A pixel
/// without a measurement counts as infinitely far (anything may be
/// there).
#[derive(Clone, Debug, Default)]
struct DepthBounds {
    /// Per level: tiles across, and the dilated `(nearest, farthest)` row
    /// by row.
    levels: Vec<(usize, Vec<(f32, f32)>)>,
    raw: Vec<(f32, f32)>,
    next: Vec<(f32, f32)>,
}

const NO_BOUNDS: (f32, f32) = (f32::INFINITY, f32::NEG_INFINITY);

#[inline]
fn merge(a: (f32, f32), b: (f32, f32)) -> (f32, f32) {
    (a.0.min(b.0), a.1.max(b.1))
}

impl DepthBounds {
    fn build(&mut self, image: &DepthImage<'_>, config: &IntegrationConfig) {
        let (width, height) = (image.width(), image.height());
        let mut across = width.div_ceil(TILE);
        let mut down = height.div_ceil(TILE);
        self.raw.clear();
        self.raw.resize(across * down, NO_BOUNDS);
        for y in 0..height {
            let row = (y / TILE) * across;
            for x in 0..width {
                let depth = image.depth(x, y);
                let tile = &mut self.raw[row + x / TILE];
                *tile = if depth >= config.min_depth && depth <= config.max_depth {
                    merge(*tile, (depth, depth))
                } else {
                    (tile.0, f32::INFINITY)
                };
            }
        }
        let mut level = 0;
        loop {
            if self.levels.len() <= level {
                self.levels.push((0, Vec::new()));
            }
            let (tiles_across, dilated) = &mut self.levels[level];
            *tiles_across = across;
            dilated.clear();
            dilated.resize(across * down, NO_BOUNDS);
            for ty in 0..down {
                for tx in 0..across {
                    let mut bounds = NO_BOUNDS;
                    for ny in ty.saturating_sub(1)..(ty + 2).min(down) {
                        for nx in tx.saturating_sub(1)..(tx + 2).min(across) {
                            bounds = merge(bounds, self.raw[ny * across + nx]);
                        }
                    }
                    dilated[ty * across + tx] = bounds;
                }
            }
            if across == 1 && down == 1 {
                break;
            }
            // The next level: bounds over 2x2 tiles.
            let (next_across, next_down) = (across.div_ceil(2), down.div_ceil(2));
            self.next.clear();
            self.next.resize(next_across * next_down, NO_BOUNDS);
            for ty in 0..down {
                for tx in 0..across {
                    let tile = &mut self.next[(ty / 2) * next_across + tx / 2];
                    *tile = merge(*tile, self.raw[ty * across + tx]);
                }
            }
            core::mem::swap(&mut self.raw, &mut self.next);
            (across, down) = (next_across, next_down);
            level += 1;
        }
        self.levels.truncate(level + 1);
    }

    /// The nearest and farthest depths within at least `radius` pixels of
    /// `(x, y)`.
    #[inline]
    fn around(&self, x: usize, y: usize, radius: f64) -> (f32, f32) {
        let mut level = 0;
        let mut tile = TILE as f64;
        while tile < radius && level + 1 < self.levels.len() {
            level += 1;
            tile *= 2.0;
        }
        let (across, dilated) = &self.levels[level];
        let shift = TILE_SHIFT + level;
        dilated[(y >> shift) * across + (x >> shift)]
    }
}

#[inline]
fn scale(v: [f64; 3], s: f64) -> [f64; 3] {
    [v[0] * s, v[1] * s, v[2] * s]
}

/// Visits every grid cell the segment `a`-`b` (in cell units) passes
/// through, in order (Amanatides and Woo's traversal).
#[inline]
fn walk_blocks(a: [f64; 3], b: [f64; 3], mut visit: impl FnMut([i32; 3])) {
    if !a
        .iter()
        .chain(b.iter())
        .all(|v| v.is_finite() && v.abs() < 1e9)
    {
        return;
    }
    let mut cell = a.map(floor_i32);
    let end = b.map(floor_i32);
    let mut step = [0i32; 3];
    let mut t_max = [f64::INFINITY; 3];
    let mut t_delta = [f64::INFINITY; 3];
    for axis in 0..3 {
        let d = b[axis] - a[axis];
        if d > 0.0 {
            step[axis] = 1;
            t_delta[axis] = 1.0 / d;
            t_max[axis] = (f64::from(cell[axis]) + 1.0 - a[axis]) / d;
        } else if d < 0.0 {
            step[axis] = -1;
            t_delta[axis] = -1.0 / d;
            t_max[axis] = (a[axis] - f64::from(cell[axis])) / -d;
        }
    }
    let budget = (0..3)
        .map(|i| (end[i] - cell[i]).unsigned_abs())
        .sum::<u32>()
        + 1;
    for _ in 0..budget {
        visit(cell);
        if cell == end {
            break;
        }
        let axis = if t_max[0] < t_max[1] {
            if t_max[0] < t_max[2] { 0 } else { 2 }
        } else if t_max[1] < t_max[2] {
            1
        } else {
            2
        };
        if t_max[axis] > 1.0 {
            break;
        }
        cell[axis] += step[axis];
        t_max[axis] += t_delta[axis];
    }
}

#[cfg(test)]
pub(crate) fn walk_blocks_for_test(a: [f64; 3], b: [f64; 3]) -> Vec<[i32; 3]> {
    let mut cells = Vec::new();
    walk_blocks(a, b, |c| cells.push(c));
    cells
}
