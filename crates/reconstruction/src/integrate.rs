//! Fusing depth images into the volume.

#[allow(unused_imports)]
use eidos_core::prelude::*;

use eidos_calibration::{
    CameraCalibration, LensModel, PixelCoordinate, Point3, Se3Transform,
    project_camera_point_checked,
};
#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
use eidos_frame::vector::{F32Of, F32x, U8Kernel, U8x, dispatch};

use crate::depth::{DepthImage, ReconstructionError, ReconstructionResult};
use crate::rays::RayTable;
use crate::volume::{
    BLOCK_SIDE, BLOCK_VOXELS, GREY_SCALE, GREY_WEIGHT_SCALE, Rigid, TsdfVolume, decode_grey,
    decode_tsdf, encode_tsdf, floor_i32,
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

/// The voxel update of one integration, for a backend that runs it itself
/// ([`TsdfIntegrator::update_plan`]): the CPU has walked the image and
/// allocated the blocks, and each listed block's voxels are updated as
/// [`TsdfIntegrator::integrate`] would.
#[derive(Clone, Copy, Debug)]
pub struct UpdatePlan<'a> {
    /// The blocks to update (indices into [`TsdfVolume::block_coords`]).
    pub visit: &'a [u32],
    /// Blocks at this index and above were allocated by this integration
    /// (their voxels start unobserved).
    pub new_from: usize,
    /// The camera-from-reference rotation (row-major) and translation.
    pub camera_from_reference: ([[f64; 3]; 3], [f64; 3]),
    /// The depth bounds pyramid of the silhouette tests: per level, tiles
    /// across and each tile's (nearest, farthest) depth over it and its
    /// eight neighbours; level `l` tiles are `1 << (bounds_tile_shift + l)`
    /// pixels.
    pub bounds_tile_shift: usize,
    pub bounds: &'a [(usize, Vec<(f32, f32)>)],
    pub config: IntegrationConfig,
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
    run: Run,
}

/// Where an integration begun by [`TsdfIntegrator::begin`] is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Stage {
    #[default]
    Idle,
    /// The block walk, one image row per unit.
    Walk,
    /// The carving of allocated blocks in view (one unit).
    Carve,
    /// The voxel updates, [`UPDATE_BLOCKS`] visited blocks per unit.
    Update,
    Done,
}

/// Visited blocks per voxel-update unit.
const UPDATE_BLOCKS: usize = 8;
/// Volume blocks per carving unit.
const CARVE_BLOCKS: usize = 128;
/// Image columns of the block walk per unit (of a row).
const WALK_COLS: usize = 32;

/// An integration's progress between calls of [`TsdfIntegrator::advance`].
#[derive(Clone, Debug, Default)]
struct Run {
    stage: Stage,
    calibration: Option<CameraCalibration>,
    width: usize,
    height: usize,
    reference_from_camera: Rigid,
    camera_from_reference: Rigid,
    /// The camera's centre in block units.
    origin: [f64; 3],
    /// The next image row of the walk; the next visited block of the update.
    row: usize,
    /// The next image column of the walk's row.
    col: usize,
    block: usize,
    /// The next volume block the carving looks at.
    carve: usize,
    max_depth_seen: f32,
    /// The volume's block count at the begin: blocks from here on were
    /// allocated by this integration.
    new_from: usize,
    report: IntegrationReport,
}

impl TsdfIntegrator {
    pub fn new(config: IntegrationConfig) -> ReconstructionResult<Self> {
        config.validate()?;
        Ok(Self {
            config,
            rays: RayTable::default(),
            visit: Vec::new(),
            bounds: DepthBounds::default(),
            run: Run::default(),
        })
    }

    /// The unit the integration is at, for step traces.
    pub fn unit_name(&self) -> &'static str {
        match self.run.stage {
            Stage::Idle => "idle",
            Stage::Walk => "walk",
            Stage::Carve => "carve",
            Stage::Update => "update",
            Stage::Done => "done",
        }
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
        self.begin(volume, image, calibration, reference_from_camera)?;
        loop {
            if let Some(report) = self.advance(volume, image, usize::MAX)? {
                return Ok(report);
            }
        }
    }

    /// Starts the integration of `image` (see [`integrate`](Self::integrate)),
    /// to be run in steps by [`advance`](Self::advance). The volume and the
    /// image must be the same in every call until the report comes back.
    pub fn begin(
        &mut self,
        volume: &mut TsdfVolume,
        image: &DepthImage<'_>,
        calibration: &CameraCalibration,
        reference_from_camera: &Se3Transform,
    ) -> ReconstructionResult<()> {
        let reference_from_camera = Rigid::from_se3(reference_from_camera);
        if !reference_from_camera.is_finite() {
            return Err(ReconstructionError::InvalidConfig("pose is not finite"));
        }
        volume.pass = volume.pass.wrapping_add(1);
        if volume.pass == 0 {
            volume.stamp.fill(0);
            volume.pass = 1;
        }
        self.visit.clear();
        let block_size = f64::from(volume.block_size());
        let origin = scale(reference_from_camera.t, 1.0 / block_size);
        self.run = Run {
            stage: Stage::Walk,
            calibration: Some(*calibration),
            camera_from_reference: reference_from_camera.inverse(),
            reference_from_camera,
            origin,
            width: image.width(),
            height: image.height(),
            new_from: volume.block_count(),
            ..Run::default()
        };
        // The walk makes the rays of each row it reads (see `walk_row`).
        self.rays
            .prepare_rows(calibration, image.width(), image.height(), 0);
        Ok(())
    }

    /// Makes up to `rows` rows of the ray table a `width` x `height` image of
    /// `calibration` needs, ahead of the first [`begin`](Self::begin) for
    /// it (which otherwise makes the whole table at once); true once whole.
    pub fn warm(
        &mut self,
        calibration: &CameraCalibration,
        width: usize,
        height: usize,
        rows: usize,
    ) -> bool {
        self.rays.prepare_rows(calibration, width, height, rows)
    }

    /// Advances the integration begun by [`begin`](Self::begin) by up to
    /// `units` units: an image row of the block walk, the carving (one
    /// unit), or a few visited blocks of the voxel update. Returns the report
    /// once the integration is done.
    pub fn advance(
        &mut self,
        volume: &mut TsdfVolume,
        image: &DepthImage<'_>,
        units: usize,
    ) -> ReconstructionResult<Option<IntegrationReport>> {
        let config = self.config;
        let Some(calibration) = self.run.calibration else {
            return Err(ReconstructionError::InvalidConfig(
                "integration advanced before it began",
            ));
        };
        let truncation = volume.config().truncation;
        let block_size = f64::from(volume.block_size());
        let pass = volume.pass;
        let mut units = units;
        loop {
            match self.run.stage {
                Stage::Idle => {
                    return Err(ReconstructionError::InvalidConfig(
                        "integration advanced before it began",
                    ));
                }
                Stage::Done => return Ok(Some(self.run.report)),
                _ if units == 0 => return Ok(None),
                Stage::Walk => {
                    units -= 1;
                    let width = image.width();
                    let end = (self.run.col + WALK_COLS).min(width);
                    self.walk_cols(
                        volume,
                        image,
                        &config,
                        truncation,
                        block_size,
                        self.run.col..end,
                    );
                    self.run.col = end;
                    if end < width {
                        continue;
                    }
                    self.run.col = 0;
                    self.run.row += 1;
                    if self.run.row == image.height() {
                        self.run.stage = Stage::Carve;
                    }
                }
                Stage::Carve => {
                    units -= 1;
                    // The blocks in index order, [`CARVE_BLOCKS`] a unit.
                    let total = volume.block_count();
                    let carving = config.free_space_carving && self.run.report.valid_pixels > 0;
                    let end = if carving {
                        (self.run.carve + CARVE_BLOCKS).min(total)
                    } else {
                        total
                    };
                    self.carve(
                        volume,
                        &calibration,
                        block_size,
                        truncation,
                        pass,
                        self.run.carve..end,
                    );
                    self.run.carve = end;
                    if end == total {
                        self.run.report.visited_blocks = self.visit.len();
                        self.run.block = 0;
                        self.run.stage = Stage::Update;
                        self.bounds.build(image, &config);
                    }
                }
                Stage::Update => {
                    units -= 1;
                    let end = (self.run.block + UPDATE_BLOCKS).min(self.visit.len());
                    self.update_blocks(volume, image, &config, &calibration, end);
                    if end == self.visit.len() {
                        self.run.stage = Stage::Done;
                    }
                }
            }
        }
    }

    /// Advances the integration begun by [`begin`](Self::begin) through the
    /// block walk and the carving only, up to `units` units, for a backend
    /// that runs the voxel update itself (the GPU's): true once they are
    /// done and [`update_plan`](Self::update_plan) holds the blocks to
    /// update. Finish with [`finish_update`](Self::finish_update).
    pub fn advance_to_update(
        &mut self,
        volume: &mut TsdfVolume,
        image: &DepthImage<'_>,
        units: usize,
    ) -> ReconstructionResult<bool> {
        let mut units = units;
        while units > 0 {
            match self.run.stage {
                Stage::Update | Stage::Done => return Ok(true),
                Stage::Walk | Stage::Carve => {
                    // One unit at a time; `advance` stops before an update unit.
                    self.advance(volume, image, 1)?;
                    units -= 1;
                }
                Stage::Idle => {
                    return Err(ReconstructionError::InvalidConfig(
                        "integration advanced before it began",
                    ));
                }
            }
        }
        Ok(matches!(self.run.stage, Stage::Update | Stage::Done))
    }

    /// What the voxel update of the integration in progress needs, once
    /// [`advance_to_update`](Self::advance_to_update) is done.
    pub fn update_plan(&self) -> UpdatePlan<'_> {
        let r = &self.run.camera_from_reference;
        UpdatePlan {
            visit: &self.visit,
            new_from: self.run.new_from,
            camera_from_reference: (r.r, r.t),
            bounds_tile_shift: TILE_SHIFT,
            bounds: &self.bounds.levels,
            config: self.config,
        }
    }

    /// Ends an integration whose voxel update ran elsewhere, with the voxel
    /// updates it made; returns its report.
    pub fn finish_update(&mut self, updated_voxels: usize) -> IntegrationReport {
        self.run.report.updated_voxels = updated_voxels;
        self.run.report.visited_blocks = self.visit.len();
        self.run.stage = Stage::Done;
        self.run.report
    }

    /// One image row of the block walk: the blocks along each ray within
    /// the truncation band of its depth are allocated (on the allocating
    /// pixels) and listed to visit.
    #[allow(clippy::too_many_arguments)]
    fn walk_cols(
        &mut self,
        volume: &mut TsdfVolume,
        image: &DepthImage<'_>,
        config: &IntegrationConfig,
        truncation: f32,
        block_size: f64,
        cols: core::ops::Range<usize>,
    ) {
        let y = self.run.row;
        let (width, height) = (image.width(), image.height());
        let Some(calibration) = self.run.calibration else {
            return;
        };
        // The row's rays, made now if the walk has not reached them yet.
        if cols.start == 0 {
            self.rays.prepare_rows(&calibration, width, height, 1);
        }
        let rays = self.rays.table();
        let inv_block = 1.0 / block_size;
        let reference_from_camera = self.run.reference_from_camera;
        let origin = self.run.origin;
        let stride = config.allocation_stride;
        let mut report = self.run.report;
        let mut max_depth_seen = self.run.max_depth_seen;
        let visit = &mut self.visit;
        let pass = volume.pass;
        let depths = image.depth_row(y);
        let weights = image.weight_row(y);
        let row_rays = &rays[y * width..(y + 1) * width];
        let allocating_row = y.is_multiple_of(stride);
        for x in cols {
            let (depth, ray) = (depths[x], row_rays[x]);
            // Every `stride`-th column of an allocating row allocates.
            let allocating = allocating_row && x.is_multiple_of(stride);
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
            let list = |coords: [i32; 3]| match volume.block_index(coords) {
                Some(index) => {
                    if volume.stamp[index] != pass {
                        volume.stamp[index] = pass;
                        visit.push(index as u32);
                    }
                }
                None => match volume.allocate(coords) {
                    Some(index) => {
                        volume.stamp[index] = pass;
                        visit.push(index as u32);
                        report.new_blocks += 1;
                    }
                    None => report.dropped_blocks += 1,
                },
            };
            // The blocks the segment crosses, exactly: the blocks it only
            // grazes at a corner are not visited.
            walk_blocks(a, b, list);
        }
        self.run.report = report;
        self.run.max_depth_seen = max_depth_seen;
    }

    /// With carving, every other allocated block in view.
    fn carve(
        &mut self,
        volume: &mut TsdfVolume,
        calibration: &CameraCalibration,
        block_size: f64,
        truncation: f32,
        pass: u32,
        blocks: core::ops::Range<usize>,
    ) {
        let config = self.config;
        if !config.free_space_carving || self.run.report.valid_pixels == 0 {
            return;
        }
        let camera_from_reference = self.run.camera_from_reference;
        let radius = 0.5 * 3f64.sqrt() * block_size;
        let focal = calibration
            .intrinsics
            .fx
            .abs()
            .max(calibration.intrinsics.fy.abs());
        let far = f64::from(self.run.max_depth_seen + truncation) + radius;
        let (width, height) = (self.run.width, self.run.height);
        for index in blocks {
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

    /// Voxel updates of the visited blocks `self.run.block..end`.
    fn update_blocks(
        &mut self,
        volume: &mut TsdfVolume,
        image: &DepthImage<'_>,
        config: &IntegrationConfig,
        calibration: &CameraCalibration,
        end: usize,
    ) {
        let camera_from_reference = self.run.camera_from_reference;
        let mut report = self.run.report;
        let voxel = f64::from(volume.voxel_size());
        let max_weight = volume.config().max_weight;
        let store_grey = volume.config().store_grey && image.has_grey();
        let truncation = volume.config().truncation;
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
        let r = camera_from_reference.r;
        let step = [
            [r[0][0] * voxel, r[1][0] * voxel, r[2][0] * voxel],
            [r[0][1] * voxel, r[1][1] * voxel, r[2][1] * voxel],
            [r[0][2] * voxel, r[1][2] * voxel, r[2][2] * voxel],
        ];

        let voxel_projection = VoxelProjection::new(calibration);
        let mut centres = [[0.0f64; 3]; BLOCK_VOXELS];
        let mut pixels = [None; BLOCK_VOXELS];
        for &block in &self.visit[self.run.block..end] {
            let block = block as usize;
            let coords = volume.block_coords()[block];
            let origin = coords.map(|c| (f64::from(c) * BLOCK_SIDE as f64 + 0.5) * voxel);
            let origin = camera_from_reference.apply(origin);
            let base = block * BLOCK_VOXELS;
            // The voxel centres of the block, then their pixels: the lens
            // projection runs over the whole block at once.
            for (local, centre) in centres.iter_mut().enumerate() {
                let (ix, iy, iz) = (
                    (local & 7) as f64,
                    ((local >> 3) & 7) as f64,
                    (local >> 6) as f64,
                );
                *centre = [
                    origin[0] + ix * step[0][0] + iy * step[1][0] + iz * step[2][0],
                    origin[1] + ix * step[0][1] + iy * step[1][1] + iz * step[2][1],
                    origin[2] + ix * step[0][2] + iy * step[1][2] + iz * step[2][2],
                ];
            }
            voxel_projection.project_block(&centres, &mut pixels);
            for local in 0..BLOCK_VOXELS {
                let p = centres[local];
                if p[2] <= f64::from(config.min_depth) * 0.5 {
                    continue;
                }
                let Some(pixel) = pixels[local] else {
                    continue;
                };
                let (u, v) = (floor_i32(pixel.u + 0.5), floor_i32(pixel.v + 0.5));
                if u < 0 || v < 0 || u as usize >= image.width() || v as usize >= image.height() {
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
                    bilinear_depth(image, pixel.u, pixel.v, depth_tolerance, config)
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
                let old_weight = volume.weight_of(index);
                let total = old_weight + weight;
                let stored = decode_tsdf(volume.tsdf[index]);
                volume.tsdf[index] = encode_tsdf((stored * old_weight + observed * weight) / total);
                volume.weight[index] = volume.encode_weight(total.min(max_weight));
                if store_grey
                    && sdf.abs() <= grey_band
                    && let Some(grey) = image.grey(u, v)
                {
                    let old = f32::from(volume.grey_weight[index]) / GREY_WEIGHT_SCALE;
                    let grey_total = old + weight;
                    let average = (decode_grey(volume.grey[index]) * old
                        + f32::from(grey) * weight)
                        / grey_total;
                    volume.grey[index] = (average * GREY_SCALE).round() as u16;
                    volume.grey_weight[index] =
                        (grey_total.min(max_weight) * GREY_WEIGHT_SCALE).round() as u16;
                }
                report.updated_voxels += 1;
            }
        }
        self.run.block = end;
        self.run.report = report;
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

/// The projection of the voxel loop. A fisheye calibration runs in `f32`
/// with a polynomial arctangent ([`FisheyeF32`]); anything else takes the
/// checked `f64` projection of the calibration.
#[derive(Clone, Copy, Debug)]
enum VoxelProjection<'a> {
    Exact(&'a CameraCalibration),
    Fisheye(FisheyeF32),
}

impl<'a> VoxelProjection<'a> {
    fn new(calibration: &'a CameraCalibration) -> Self {
        match calibration.lens_model {
            LensModel::Fisheye => Self::Fisheye(FisheyeF32::new(calibration)),
            LensModel::Pinhole => Self::Exact(calibration),
        }
    }

    /// The pixels of the voxel centres `centres` (`None` where the lens
    /// gives none) into `out`.
    fn project_block(
        &self,
        centres: &[[f64; 3]; BLOCK_VOXELS],
        out: &mut [Option<PixelCoordinate>; BLOCK_VOXELS],
    ) {
        match self {
            Self::Exact(calibration) => {
                for (p, pixel) in centres.iter().zip(out.iter_mut()) {
                    *pixel = project_camera_point_checked(
                        Point3 {
                            x: p[0],
                            y: p[1],
                            z: p[2],
                        },
                        calibration,
                    );
                }
            }
            Self::Fisheye(fisheye) => fisheye.project_block(centres, out),
        }
    }
}

/// The equidistant (Kannala-Brandt) fisheye projection of camera points in
/// `f32`: `theta = atan(r)`, `theta_d = theta (1 + k1 theta^2 + ...)`, the
/// pixel at `theta_d / r` times the normalised point. The arctangent is
/// [`atan_f32`], within about 2e-7 of `f64::atan`, so a pixel differs from
/// the `f64` projection by well under a thousandth of a pixel. The vector
/// kernel and the scalar one run the same operations in the same order, so
/// they agree bit for bit.
#[derive(Clone, Copy, Debug)]
struct FisheyeF32 {
    fx: f32,
    fy: f32,
    cx: f32,
    cy: f32,
    skew: f32,
    k: [f32; 4],
}

impl FisheyeF32 {
    fn new(calibration: &CameraCalibration) -> Self {
        let (i, d) = (calibration.intrinsics, calibration.distortion);
        Self {
            fx: i.fx as f32,
            fy: i.fy as f32,
            cx: i.cx as f32,
            cy: i.cy as f32,
            skew: i.skew as f32,
            k: [d.k1, d.k2, d.k3, d.k4].map(|k| k as f32),
        }
    }

    /// The pixels of the block's centres into `out`: a voxel whose depth
    /// is not positive (or whose pixel is not finite) gives `None`.
    fn project_block(
        &self,
        centres: &[[f64; 3]; BLOCK_VOXELS],
        out: &mut [Option<PixelCoordinate>; BLOCK_VOXELS],
    ) {
        // Structure of arrays: the lanes of a register are consecutive voxels.
        let mut point = [[0.0f32; BLOCK_VOXELS]; 3];
        for (i, p) in centres.iter().enumerate() {
            point[0][i] = p[0] as f32;
            point[1][i] = p[1] as f32;
            point[2][i] = p[2] as f32;
        }
        let mut uv = [[0.0f32; BLOCK_VOXELS]; 2];
        #[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
        {
            let [u, v] = &mut uv;
            let _ = dispatch(KbBlock {
                fisheye: self,
                point: &point,
                u,
                v,
            });
        }
        #[cfg(not(any(feature = "simd", feature = "x86", feature = "neon")))]
        for i in 0..BLOCK_VOXELS {
            [uv[0][i], uv[1][i]] = self.uv(point[0][i], point[1][i], point[2][i]);
        }
        for (i, pixel) in out.iter_mut().enumerate() {
            let (u, v) = (uv[0][i], uv[1][i]);
            *pixel =
                (point[2][i] > 1e-9 && u.is_finite() && v.is_finite()).then_some(PixelCoordinate {
                    u: f64::from(u),
                    v: f64::from(v),
                });
        }
    }

    /// The pixel `[u, v]` of the camera point `(x, y, z)` (`f32`, `z` is
    /// taken as given; see [`FisheyeF32::project_block`]).
    #[inline(always)]
    fn uv(&self, px: f32, py: f32, pz: f32) -> [f32; 2] {
        let x = px / pz;
        let y = py / pz;
        let r = (x * x + y * y).sqrt();
        let scale = if r.is_finite() && r > 1e-6 {
            let theta = atan_f32(r);
            let t2 = theta * theta;
            let t4 = t2 * t2;
            let t6 = t4 * t2;
            let t8 = t4 * t4;
            let [k1, k2, k3, k4] = self.k;
            let theta_d = theta * (1.0 + k1 * t2 + k2 * t4 + k3 * t6 + k4 * t8);
            theta_d / r
        } else {
            1.0
        };
        let (xs, ys) = (x * scale, y * scale);
        [
            self.fx * xs + self.skew * ys + self.cx,
            self.fy * ys + self.cy,
        ]
    }
}

/// The fisheye pixels of a block's centres on the vector lanes: the same
/// operations as [`FisheyeF32::uv`], lane by lane.
#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
struct KbBlock<'a> {
    fisheye: &'a FisheyeF32,
    point: &'a [[f32; BLOCK_VOXELS]; 3],
    u: &'a mut [f32; BLOCK_VOXELS],
    v: &'a mut [f32; BLOCK_VOXELS],
}

#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
impl U8Kernel for KbBlock<'_> {
    type Output = ();
    #[inline(always)]
    fn run<V: U8x>(self) {
        let KbBlock {
            fisheye,
            point,
            u,
            v,
        } = self;
        kb_lanes::<F32Of<V>>(fisheye, point, u, v);
    }
}

/// [`FisheyeF32::uv`] over a block on the lanes of `F`.
#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
#[inline(always)]
fn kb_lanes<F: F32x>(
    f: &FisheyeF32,
    point: &[[f32; BLOCK_VOXELS]; 3],
    u_out: &mut [f32; BLOCK_VOXELS],
    v_out: &mut [f32; BLOCK_VOXELS],
) {
    let lanes = F::LANES;
    let c = F::splat;
    let (fx, fy, cx, cy, skew) = (c(f.fx), c(f.fy), c(f.cx), c(f.cy), c(f.skew));
    let [k1, k2, k3, k4] = f.k.map(c);
    let (t1, t3) = (c(TAN_PI_8), c(TAN_3PI_8));
    let (one, half_pi, quarter_pi, tiny) = (
        c(1.0),
        c(core::f32::consts::FRAC_PI_2),
        c(core::f32::consts::FRAC_PI_4),
        c(1e-6),
    );
    let [px, py, pz] = point;
    let mut lo = 0;
    while lo + lanes <= BLOCK_VOXELS {
        let (x, y) = (
            F::load(&px[lo..]).div(F::load(&pz[lo..])),
            F::load(&py[lo..]).div(F::load(&pz[lo..])),
        );
        let r = x.mul(x).add(y.mul(y)).sqrt();
        // `atan_f32`: every reduction evaluated, the right one selected.
        let big = r.gt_mask(t3);
        let mid = r.gt_mask(t1);
        let arg_big = one.div(r.max(t3));
        let rm = r.min(t3);
        let arg_mid = rm.sub(one).div(rm.add(one));
        let arg_small = r.min(t1);
        let theta = F::select(
            big,
            half_pi.sub(atan_reduced_lanes(arg_big)),
            F::select(
                mid,
                quarter_pi.add(atan_reduced_lanes(arg_mid)),
                atan_reduced_lanes(arg_small),
            ),
        );
        let t2 = theta.mul(theta);
        let t4 = t2.mul(t2);
        let t6 = t4.mul(t2);
        let t8 = t4.mul(t4);
        let series = one
            .add(k1.mul(t2))
            .add(k2.mul(t4))
            .add(k3.mul(t6))
            .add(k4.mul(t8));
        let theta_d = theta.mul(series);
        let scale = F::select(r.gt_mask(tiny), theta_d.div(r.max(tiny)), one);
        let (xs, ys) = (x.mul(scale), y.mul(scale));
        fx.mul(xs).add(skew.mul(ys)).add(cx).store(&mut u_out[lo..]);
        fy.mul(ys).add(cy).store(&mut v_out[lo..]);
        lo += lanes;
    }
    for i in lo..BLOCK_VOXELS {
        [u_out[i], v_out[i]] = f.uv(px[i], py[i], pz[i]);
    }
}

/// [`atan_reduced`] on the lanes `F` (the same operations, in the same
/// order). A function of its own, not a closure: the closure was called
/// rather than inlined into the target-feature entry point, so each lane
/// intrinsic in it was a call too (about 8x slower than the scalar block).
#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
#[inline(always)]
fn atan_reduced_lanes<F: F32x>(a: F) -> F {
    let z = a.mul(a);
    let p = F::splat(8.053_744_5e-2)
        .mul(z)
        .sub(F::splat(1.387_768_6e-1))
        .mul(z)
        .add(F::splat(1.997_771_1e-1))
        .mul(z)
        .sub(F::splat(3.333_295e-1));
    a.add(a.mul(z).mul(p))
}

const TAN_PI_8: f32 = 0.414_213_56;
const TAN_3PI_8: f32 = 2.414_213_6;

/// `atan(x)` for `x >= 0` (finite or infinite) in `f32`: the argument is
/// reduced to at most `tan(pi / 8)` (through `1 / x` and `(x - 1) / (x + 1)`)
/// and a degree-9 odd polynomial is evaluated there.
#[inline(always)]
fn atan_f32(x: f32) -> f32 {
    if x > TAN_3PI_8 {
        core::f32::consts::FRAC_PI_2 - atan_reduced(1.0 / x)
    } else if x > TAN_PI_8 {
        core::f32::consts::FRAC_PI_4 + atan_reduced((x - 1.0) / (x + 1.0))
    } else {
        atan_reduced(x)
    }
}

/// `atan(x)` for `0 <= x <= tan(pi / 8)`.
#[inline(always)]
fn atan_reduced(x: f32) -> f32 {
    let z = x * x;
    let poly = ((8.053_744_5e-2 * z - 1.387_768_6e-1) * z + 1.997_771_1e-1) * z - 3.333_295e-1;
    x + x * z * poly
}

#[cfg(test)]
mod projection_tests {
    use super::*;
    use eidos_calibration::{CameraIntrinsics, DistortionCoefficients};

    fn fisheye() -> CameraCalibration {
        CameraCalibration {
            intrinsics: CameraIntrinsics {
                fx: 569.07,
                fy: 567.11,
                cx: 616.95,
                cy: 356.22,
                skew: 0.0,
            },
            distortion: DistortionCoefficients {
                k1: -0.0211,
                k2: 0.0402,
                k3: -0.0124,
                k4: -0.0022,
                ..Default::default()
            },
            undistort_iters: 0,
            lens_model: LensModel::Fisheye,
        }
    }

    #[test]
    fn atan_f32_tracks_f64() {
        let mut worst = 0.0f64;
        for i in 0..=200_000 {
            let x = 10f64.powf(-4.0 + 8.0 * f64::from(i) / 200_000.0) as f32;
            let err = (f64::from(atan_f32(x)) - f64::from(x).atan()).abs();
            worst = worst.max(err);
        }
        assert!(worst < 2e-7, "worst atan error {worst}");
        assert_eq!(atan_f32(0.0), 0.0);
    }

    #[test]
    fn fisheye_block_matches_f64_projection_and_scalar() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.reconstruction.tsdf_integrate",
                    daedalus_accel::Backend::Neon32,
                ),
                (
                    "eidos.reconstruction.tsdf_integrate",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.reconstruction.tsdf_integrate",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.reconstruction.tsdf_integrate",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.reconstruction.tsdf_integrate",
                    daedalus_accel::Backend::X86Sse2,
                ),
            ],
            || {
                let calibration = fisheye();
                let f = FisheyeF32::new(&calibration);
                let mut seed = 0x51f1_5eed_0000_0001u64;
                let mut next = move || {
                    seed ^= seed << 13;
                    seed ^= seed >> 7;
                    seed ^= seed << 17;
                    (seed >> 11) as f64 / (1u64 << 53) as f64
                };
                for round in 0..20 {
                    let mut centres = [[0.0f64; 3]; BLOCK_VOXELS];
                    for c in centres.iter_mut() {
                        // Points in front, some near the optical axis, some far off it
                        // (wide fisheye angles), a few behind or on the plane.
                        let z = if round % 5 == 0 {
                            next() * 0.2 - 0.05
                        } else {
                            0.1 + next() * 6.0
                        };
                        let spread = if round % 3 == 0 { 3.0 } else { 0.8 };
                        *c = [
                            (next() * 2.0 - 1.0) * spread * z,
                            (next() * 2.0 - 1.0) * spread * z,
                            z,
                        ];
                    }
                    let mut out = [None; BLOCK_VOXELS];
                    f.project_block(&centres, &mut out);
                    for (c, pixel) in centres.iter().zip(&out) {
                        let [px, py, pz] = [c[0] as f32, c[1] as f32, c[2] as f32];
                        let expected = (pz > 1e-9).then(|| {
                            let [u, v] = f.uv(px, py, pz);
                            (u, v)
                        });
                        match (expected, pixel) {
                            (Some((u, v)), Some(p)) if u.is_finite() && v.is_finite() => {
                                assert_eq!((f64::from(u), f64::from(v)), (p.u, p.v));
                                // Within a thousandth of a pixel of the f64 projection.
                                let exact = eidos_calibration::project_camera_point_checked(
                                    Point3 {
                                        x: c[0],
                                        y: c[1],
                                        z: c[2],
                                    },
                                    &calibration,
                                )
                                .expect("in front");
                                assert!(
                                    (exact.u - p.u).abs() < 2e-3 && (exact.v - p.v).abs() < 2e-3,
                                    "pixel {:?} vs exact {:?}",
                                    p,
                                    exact
                                );
                            }
                            (_, None) => {}
                            other => panic!("mismatch {other:?}"),
                        }
                    }
                }
            },
        );
    }
}

#[cfg(test)]
mod stepped_tests {
    use super::*;
    use crate::volume::{TsdfConfig, Voxel};
    use eidos_calibration::{
        CameraIntrinsics, DistortionCoefficients, RotationMatrix3, Translation3,
    };

    fn camera() -> CameraCalibration {
        CameraCalibration {
            intrinsics: CameraIntrinsics {
                fx: 120.0,
                fy: 120.0,
                cx: 48.0,
                cy: 36.0,
                skew: 0.0,
            },
            distortion: DistortionCoefficients::default(),
            undistort_iters: 0,
            lens_model: LensModel::Pinhole,
        }
    }

    /// A pose `x` metres along the reference's x axis, looking down +z.
    fn pose(x: f64) -> Se3Transform {
        Se3Transform {
            rotation: RotationMatrix3 {
                m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            },
            translation: Translation3 { x, y: 0.0, z: 0.0 },
        }
    }

    /// Depth, weight and grey of a slanted plane with a ripple, `shift` further.
    fn images(width: usize, height: usize, shift: f32) -> (Vec<f32>, Vec<f32>, Vec<u8>) {
        let mut depth = Vec::with_capacity(width * height);
        let mut weight = Vec::with_capacity(width * height);
        let mut grey = Vec::with_capacity(width * height);
        for y in 0..height {
            for x in 0..width {
                let (fx, fy) = (x as f32 / width as f32, y as f32);
                depth.push(2.0 + 0.4 * fx + 0.03 * (0.3 * (x + y) as f32).sin() + shift);
                weight.push(if (x + 3 * y) % 17 == 0 { 0.0 } else { 1.0 });
                grey.push(((x * 7 + y * 3) % 251) as u8 + (fy as u8 & 1));
            }
        }
        (depth, weight, grey)
    }

    /// Two volumes integrate the same views: one whole, one in unit steps of
    /// 1 (rows, carve, blocks of the update), and their blocks, voxels and
    /// reports agree exactly.
    #[test]
    fn stepped_integration_is_integrate() {
        let (width, height) = (96, 72);
        let calibration = camera();
        let views = [(0.0f32, 0.0f64), (0.02, 0.05), (-0.01, 0.12)];
        for free_space_carving in [false, true] {
            let config = IntegrationConfig {
                free_space_carving,
                ..IntegrationConfig::default()
            };
            let mut whole_integrator = TsdfIntegrator::new(config).unwrap();
            let mut stepped_integrator = TsdfIntegrator::new(config).unwrap();
            let mut whole = TsdfVolume::new(TsdfConfig::with_voxel_size(0.05)).unwrap();
            let mut stepped = TsdfVolume::new(TsdfConfig::with_voxel_size(0.05)).unwrap();
            for &(shift, x) in &views {
                let (depth, weight, grey) = images(width, height, shift);
                let image = DepthImage::tight(&depth, width, height)
                    .unwrap()
                    .with_weight(&weight)
                    .unwrap()
                    .with_grey(&grey, width)
                    .unwrap();
                let expected = whole_integrator
                    .integrate(&mut whole, &image, &calibration, &pose(x))
                    .unwrap();

                stepped_integrator
                    .begin(&mut stepped, &image, &calibration, &pose(x))
                    .unwrap();
                let mut steps = 0;
                let report = loop {
                    steps += 1;
                    if let Some(report) =
                        stepped_integrator.advance(&mut stepped, &image, 1).unwrap()
                    {
                        break report;
                    }
                };
                assert!(steps > height, "{steps} steps");
                assert_eq!(report, expected, "carving {free_space_carving}");
            }
            assert!(whole.block_count() > 10);
            assert_eq!(whole.block_count(), stepped.block_count());
            assert_eq!(whole.block_coords(), stepped.block_coords());
            for block in 0..whole.block_count() {
                let a: Vec<Voxel> = whole.block_voxels(block).collect();
                let b: Vec<Voxel> = stepped.block_voxels(block).collect();
                assert!(a == b, "block {block} differs");
            }
        }
    }
}
