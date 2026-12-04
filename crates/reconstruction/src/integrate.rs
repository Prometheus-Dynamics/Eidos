//! Fusing depth images into the volume.

#[allow(unused_imports)]
use eidos_core::prelude::*;

use eidos_calibration::{
    CameraCalibration, LensModel, Point3, Se3Transform, project_camera_point_checked,
};
#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
use eidos_frame::vector::{F32Of, F32x, I32x, U8Kernel, U8x, dispatch};

use crate::depth::{DepthImage, ReconstructionError, ReconstructionResult};
use crate::rays::RayTable;
use crate::volume::{
    BLOCK_SIDE, BLOCK_VOXELS, GREY_SCALE, GREY_WEIGHT_SCALE, INV_GREY_WEIGHT_SCALE, Rigid,
    TsdfVolume, VoxelData, WEIGHT_CODE_MAX, WEIGHT8_CODE_MAX, decode_grey_fast, decode_tsdf_fast,
    decode_tsdf8_fast, encode_tsdf, encode_tsdf8, floor_i32, floor_i32_f32, round_pos_u8,
    round_pos_u16,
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
    camera_from_reference: Rigid,
    /// Integer block holding the camera origin, and the fractional offset
    /// within that block in `[0, 1)` for local-`f32` block walking.
    origin_block: [i32; 3],
    origin_frac: [f32; 3],
    /// `reference_from_camera.r / block_size` in `f32`.
    ref_from_cam_block: [[f32; 3]; 3],
    /// Recent block coordinates confirmed stamped during this walk pass (4-way
    /// ring cache avoids thrashing when every ray crosses 2-3 blocks).
    last_stamped: [[i32; 3]; 4],
    last_stamped_next: usize,
    /// Previous pixel's `(cell, end)` when `manhattan <= 1` and both cells
    /// were confirmed stamped, for O(1) scanline deduplication.
    prev_pair: ([i32; 3], [i32; 3]),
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
        let inv_block = 1.0 / block_size;
        let origin = scale(reference_from_camera.t, inv_block);
        let origin_block = origin.map(floor_i32);
        let origin_frac = [
            (origin[0] - f64::from(origin_block[0])) as f32,
            (origin[1] - f64::from(origin_block[1])) as f32,
            (origin[2] - f64::from(origin_block[2])) as f32,
        ];
        let ref_from_cam_block = reference_from_camera
            .r
            .map(|row| row.map(|v| (v * inv_block) as f32));
        self.run = Run {
            stage: Stage::Walk,
            calibration: Some(*calibration),
            camera_from_reference: reference_from_camera.inverse(),
            origin_block,
            origin_frac,
            ref_from_cam_block,
            last_stamped: [[i32::MIN; 3]; 4],
            last_stamped_next: 0,
            prev_pair: ([i32::MIN; 3], [i32::MIN; 3]),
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
                    let width = image.width();
                    let remaining_cols = width - self.run.col;
                    let chunks_left = remaining_cols.div_ceil(WALK_COLS);
                    let take_chunks = units.min(chunks_left);
                    units -= take_chunks;
                    let end = self
                        .run
                        .col
                        .saturating_add(take_chunks.saturating_mul(WALK_COLS))
                        .min(width);
                    self.walk_cols(volume, image, &config, truncation, self.run.col..end);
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
                    let remaining = self.visit.len() - self.run.block;
                    let chunks_left = remaining.div_ceil(UPDATE_BLOCKS);
                    let take_chunks = units.min(chunks_left);
                    units -= take_chunks;
                    let end = self
                        .run
                        .block
                        .saturating_add(take_chunks.saturating_mul(UPDATE_BLOCKS))
                        .min(self.visit.len());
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
    fn walk_cols(
        &mut self,
        volume: &mut TsdfVolume,
        image: &DepthImage<'_>,
        config: &IntegrationConfig,
        truncation: f32,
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
        let row_off = y * width;
        let row_rx = &rays.x[row_off..row_off + width];
        let row_ry = &rays.y[row_off..row_off + width];
        let row_inv_rpd = &rays.inv_range_per_depth[row_off..row_off + width];
        let origin_block = self.run.origin_block;
        let origin_frac = self.run.origin_frac;
        let r = self.run.ref_from_cam_block;
        let stride = config.allocation_stride;
        let min_depth = config.min_depth;
        let max_depth = config.max_depth;
        let half_min_depth = min_depth * 0.5;
        let mut report = self.run.report;
        let mut max_depth_seen = self.run.max_depth_seen;
        let mut last_stamped = self.run.last_stamped;
        let mut last_stamped_next = self.run.last_stamped_next;
        let mut prev_pair = self.run.prev_pair;
        let visit = &mut self.visit;
        let pass = volume.pass;
        let depths = image.depth_row(y);
        let weights = image.weight_row(y);
        let allocating_row = stride == 1 || y.is_multiple_of(stride);
        if !allocating_row {
            for x in cols {
                let depth = depths[x];
                if !(depth >= min_depth && depth <= max_depth) || row_rx[x].is_nan() {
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
            }
            self.run.report = report;
            self.run.max_depth_seen = max_depth_seen;
            return;
        }

        let mut stamp_cell = |coords: [i32; 3]| -> bool {
            if coords == last_stamped[0]
                || coords == last_stamped[1]
                || coords == last_stamped[2]
                || coords == last_stamped[3]
            {
                return true;
            }
            match volume.block_index(coords) {
                Some(index) => {
                    if volume.stamp[index] != pass {
                        volume.stamp[index] = pass;
                        visit.push(index as u32);
                    }
                    last_stamped[last_stamped_next] = coords;
                    last_stamped_next = (last_stamped_next + 1) & 3;
                    true
                }
                None => match volume.allocate(coords) {
                    Some(index) => {
                        volume.stamp[index] = pass;
                        visit.push(index as u32);
                        report.new_blocks += 1;
                        last_stamped[last_stamped_next] = coords;
                        last_stamped_next = (last_stamped_next + 1) & 3;
                        true
                    }
                    None => {
                        report.dropped_blocks += 1;
                        false
                    }
                },
            }
        };

        #[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
        {
            let mut out = WalkBatchOut::default();
            let mut col = cols.start;
            while col < cols.end {
                let n = (cols.end - col).min(WALK_BATCH);
                let _ = dispatch(WalkBatch {
                    depths: &depths[col..col + n],
                    weights: weights.map(|w| &w[col..col + n]),
                    rx: &row_rx[col..col + n],
                    ry: &row_ry[col..col + n],
                    inv_rpd: &row_inv_rpd[col..col + n],
                    origin_frac,
                    r,
                    min_depth,
                    max_depth,
                    half_min_depth,
                    truncation,
                    out: &mut out,
                });
                for i in 0..n {
                    if out.valid[i] == 0 {
                        continue;
                    }
                    let depth = depths[col + i];
                    report.valid_pixels += 1;
                    max_depth_seen = max_depth_seen.max(depth);
                    if out.walk_ok[i] == 0 || (stride != 1 && !(col + i).is_multiple_of(stride)) {
                        continue;
                    }
                    let c = [out.cx[i], out.cy[i], out.cz[i]];
                    let e = [out.ex[i], out.ey[i], out.ez[i]];
                    let manhattan = (e[0] - c[0]).unsigned_abs()
                        + (e[1] - c[1]).unsigned_abs()
                        + (e[2] - c[2]).unsigned_abs();
                    if manhattan <= 1 {
                        if (c, e) == prev_pair {
                            continue;
                        }
                        let wc = [
                            origin_block[0].wrapping_add(c[0]),
                            origin_block[1].wrapping_add(c[1]),
                            origin_block[2].wrapping_add(c[2]),
                        ];
                        let ok = if manhattan == 0 {
                            stamp_cell(wc)
                        } else {
                            let we = [
                                origin_block[0].wrapping_add(e[0]),
                                origin_block[1].wrapping_add(e[1]),
                                origin_block[2].wrapping_add(e[2]),
                            ];
                            let ok0 = stamp_cell(wc);
                            let ok1 = stamp_cell(we);
                            ok0 && ok1
                        };
                        if ok {
                            prev_pair = (c, e);
                        }
                    } else {
                        walk_blocks_f32_from_cells(
                            origin_block,
                            [out.ax[i], out.ay[i], out.az[i]],
                            [out.bx[i], out.by[i], out.bz[i]],
                            c,
                            e,
                            manhattan,
                            |coords| {
                                let _ = stamp_cell(coords);
                            },
                        );
                    }
                }
                col += n;
            }
        }
        #[cfg(not(any(feature = "simd", feature = "x86", feature = "neon")))]
        for x in cols {
            let depth = depths[x];
            let rx = row_rx[x];
            if !(depth >= min_depth && depth <= max_depth) || rx.is_nan() {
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
            if stride != 1 && !x.is_multiple_of(stride) {
                continue;
            }
            let delta_depth = truncation * row_inv_rpd[x];
            let near = (depth - delta_depth).max(half_min_depth);
            let far = depth + delta_depth;
            let ry = row_ry[x];
            let dx = r[0][0] * rx + r[0][1] * ry + r[0][2];
            let dy = r[1][0] * rx + r[1][1] * ry + r[1][2];
            let dz = r[2][0] * rx + r[2][1] * ry + r[2][2];
            let a = [
                origin_frac[0] + dx * near,
                origin_frac[1] + dy * near,
                origin_frac[2] + dz * near,
            ];
            let b = [
                origin_frac[0] + dx * far,
                origin_frac[1] + dy * far,
                origin_frac[2] + dz * far,
            ];
            if !(a[0].abs() < 1e8
                && a[1].abs() < 1e8
                && a[2].abs() < 1e8
                && b[0].abs() < 1e8
                && b[1].abs() < 1e8
                && b[2].abs() < 1e8)
            {
                continue;
            }
            let c = [
                floor_i32_f32(a[0]),
                floor_i32_f32(a[1]),
                floor_i32_f32(a[2]),
            ];
            let e = [
                floor_i32_f32(b[0]),
                floor_i32_f32(b[1]),
                floor_i32_f32(b[2]),
            ];
            let manhattan = (e[0] - c[0]).unsigned_abs()
                + (e[1] - c[1]).unsigned_abs()
                + (e[2] - c[2]).unsigned_abs();
            if manhattan <= 1 {
                if (c, e) == prev_pair {
                    continue;
                }
                let wc = [
                    origin_block[0].wrapping_add(c[0]),
                    origin_block[1].wrapping_add(c[1]),
                    origin_block[2].wrapping_add(c[2]),
                ];
                let ok = if manhattan == 0 {
                    stamp_cell(wc)
                } else {
                    let we = [
                        origin_block[0].wrapping_add(e[0]),
                        origin_block[1].wrapping_add(e[1]),
                        origin_block[2].wrapping_add(e[2]),
                    ];
                    let ok0 = stamp_cell(wc);
                    let ok1 = stamp_cell(we);
                    ok0 && ok1
                };
                if ok {
                    prev_pair = (c, e);
                }
            } else {
                walk_blocks_f32_from_cells(origin_block, a, b, c, e, manhattan, |coords| {
                    let _ = stamp_cell(coords);
                });
            }
        }
        self.run.report = report;
        self.run.max_depth_seen = max_depth_seen;
        self.run.last_stamped = last_stamped;
        self.run.last_stamped_next = last_stamped_next;
        self.run.prev_pair = prev_pair;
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
        let voxel_size = volume.voxel_size();
        let voxel = f64::from(voxel_size);
        let max_weight = volume.config().max_weight;
        let weight_scale = volume.weight_scale();
        let inv_weight_scale = volume.inv_weight_scale();
        let store_grey = volume.config().store_grey && image.has_grey();
        let truncation = volume.config().truncation;
        let inv_truncation = 1.0 / truncation;
        let inv_dropoff_span = 1.0 / (truncation - voxel_size).max(1e-6);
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
            .max(calibration.intrinsics.fy.abs()) as f32;
        let focal_trunc = focal * truncation;
        let min_z_gate = (config.min_depth * 0.5).max(1e-9);
        let min_depth = config.min_depth;
        let max_depth = config.max_depth;
        let width_f = image.width() as f32;
        let height_f = image.height() as f32;
        let r = camera_from_reference.r;
        let step = [
            [
                (r[0][0] * voxel) as f32,
                (r[1][0] * voxel) as f32,
                (r[2][0] * voxel) as f32,
            ],
            [
                (r[0][1] * voxel) as f32,
                (r[1][1] * voxel) as f32,
                (r[2][1] * voxel) as f32,
            ],
            [
                (r[0][2] * voxel) as f32,
                (r[1][2] * voxel) as f32,
                (r[2][2] * voxel) as f32,
            ],
        ];
        let max_z_offset = 7.0 * (step[0][2].max(0.0) + step[1][2].max(0.0) + step[2][2].max(0.0));

        let voxel_projection = VoxelProjection::new(calibration);
        let mut points = [[0.0f32; BLOCK_VOXELS]; 3];
        let mut u_arr = [0.0f32; BLOCK_VOXELS];
        let mut v_arr = [0.0f32; BLOCK_VOXELS];
        let mut rpd_arr = [0.0f32; BLOCK_VOXELS];
        for &block in &self.visit[self.run.block..end] {
            let block = block as usize;
            let coords = volume.block_coords()[block];
            let origin_world = coords.map(|c| (f64::from(c) * BLOCK_SIDE as f64 + 0.5) * voxel);
            let origin_f64 = camera_from_reference.apply(origin_world);
            let origin = [
                origin_f64[0] as f32,
                origin_f64[1] as f32,
                origin_f64[2] as f32,
            ];
            if origin[2] + max_z_offset <= min_z_gate {
                continue;
            }
            // The voxel centres of the block in SoA layout, then their pixels
            // and range-per-depth ratios across the whole block at once.
            let mut idx = 0usize;
            let (mut ozx, mut ozy, mut ozz) = (origin[0], origin[1], origin[2]);
            for _ in 0..BLOCK_SIDE {
                let (mut oyx, mut oyy, mut oyz) = (ozx, ozy, ozz);
                for _ in 0..BLOCK_SIDE {
                    let (mut px, mut py, mut pz) = (oyx, oyy, oyz);
                    for _ in 0..BLOCK_SIDE {
                        points[0][idx] = px;
                        points[1][idx] = py;
                        points[2][idx] = pz;
                        idx += 1;
                        px += step[0][0];
                        py += step[0][1];
                        pz += step[0][2];
                    }
                    oyx += step[1][0];
                    oyy += step[1][1];
                    oyz += step[1][2];
                }
                ozx += step[2][0];
                ozy += step[2][1];
                ozz += step[2][2];
            }
            voxel_projection.project_block(&points, &mut u_arr, &mut v_arr, &mut rpd_arr);
            match &mut volume.data {
                VoxelData::Standard {
                    tsdf,
                    weight,
                    grey,
                    grey_weight,
                } => {
                    let tsdf_block = tsdf.block_slice_mut(block);
                    let weight_block = weight.block_slice_mut(block);
                    let (mut grey_block, mut grey_weight_block) = if store_grey {
                        (
                            Some(grey.block_slice_mut(block)),
                            Some(grey_weight.block_slice_mut(block)),
                        )
                    } else {
                        (None, None)
                    };
                    for local in 0..BLOCK_VOXELS {
                        let z = points[2][local];
                        if z <= min_z_gate {
                            continue;
                        }
                        let pu = u_arr[local];
                        let pv = v_arr[local];
                        let pu_shift = pu + 0.5;
                        let pv_shift = pv + 0.5;
                        if !(pu_shift >= 0.0
                            && pu_shift < width_f
                            && pv_shift >= 0.0
                            && pv_shift < height_f)
                        {
                            continue;
                        }
                        let (u, v) = (pu_shift as usize, pv_shift as usize);
                        let mut depth = image.depth(u, v);
                        if !(depth >= min_depth && depth <= max_depth) {
                            continue;
                        }
                        let mut w = image.weight(u, v);
                        if !(w > 0.0 && w.is_finite()) {
                            continue;
                        }
                        if depth + depth_tolerance - z < -truncation {
                            continue;
                        }
                        let sdf = if depth - depth_tolerance - z > truncation {
                            (depth - z) * rpd_arr[local]
                        } else {
                            if let Some(smooth) =
                                bilinear_depth(image, pu, pv, depth_tolerance, min_depth, max_depth)
                            {
                                depth = smooth;
                            }
                            let sdf = (depth - z) * rpd_arr[local];
                            if sdf < -truncation {
                                continue;
                            }
                            sdf
                        };
                        if sdf > truncation {
                            let radius = focal_trunc / z;
                            let (nearest, _) = self.bounds.around(u, v, radius);
                            if nearest - z > truncation {
                                if !config.free_space_carving {
                                    continue;
                                }
                            } else {
                                w *= config.silhouette_weight;
                                if w <= 0.0 {
                                    continue;
                                }
                            }
                        } else if sdf < 0.0 && config.silhouette_weight != 1.0 {
                            let radius = focal_trunc / z;
                            let (_, farthest) = self.bounds.around(u, v, radius);
                            if farthest - z > truncation {
                                w *= config.silhouette_weight;
                                if w <= 0.0 {
                                    continue;
                                }
                            }
                        }
                        if config.weight_dropoff && sdf < -voxel_size {
                            w *= (truncation + sdf) * inv_dropoff_span;
                            if w <= 0.0 {
                                continue;
                            }
                        }
                        let observed = (sdf * inv_truncation).min(1.0);
                        let old_code = weight_block[local];
                        let total = if old_code == 0 {
                            tsdf_block[local] = encode_tsdf(observed);
                            w
                        } else {
                            let old_weight = f32::from(old_code) * inv_weight_scale;
                            let total = old_weight + w;
                            let stored = decode_tsdf_fast(tsdf_block[local]);
                            tsdf_block[local] =
                                encode_tsdf((stored * old_weight + observed * w) / total);
                            total
                        };
                        weight_block[local] = round_pos_u16(
                            (total.min(max_weight) * weight_scale).clamp(1.0, WEIGHT_CODE_MAX),
                        );
                        if let (Some(g_block), Some(gw_block)) =
                            (grey_block.as_deref_mut(), grey_weight_block.as_deref_mut())
                            && sdf.abs() <= grey_band
                            && let Some(g) = image.grey(u, v)
                        {
                            let old = f32::from(gw_block[local]) * INV_GREY_WEIGHT_SCALE;
                            let grey_total = old + w;
                            let average =
                                (decode_grey_fast(g_block[local]) * old + f32::from(g) * w)
                                    / grey_total;
                            g_block[local] =
                                round_pos_u16((average * GREY_SCALE).clamp(0.0, WEIGHT_CODE_MAX));
                            gw_block[local] = round_pos_u16(
                                (grey_total.min(max_weight) * GREY_WEIGHT_SCALE)
                                    .clamp(0.0, WEIGHT_CODE_MAX),
                            );
                        }
                        report.updated_voxels += 1;
                    }
                }
                VoxelData::Compact8 { tsdf, weight } => {
                    let tsdf_block = tsdf.block_slice_mut(block);
                    let weight_block = weight.block_slice_mut(block);
                    for local in 0..BLOCK_VOXELS {
                        let z = points[2][local];
                        if z <= min_z_gate {
                            continue;
                        }
                        let pu = u_arr[local];
                        let pv = v_arr[local];
                        let pu_shift = pu + 0.5;
                        let pv_shift = pv + 0.5;
                        if !(pu_shift >= 0.0
                            && pu_shift < width_f
                            && pv_shift >= 0.0
                            && pv_shift < height_f)
                        {
                            continue;
                        }
                        let (u, v) = (pu_shift as usize, pv_shift as usize);
                        let mut depth = image.depth(u, v);
                        if !(depth >= min_depth && depth <= max_depth) {
                            continue;
                        }
                        let mut w = image.weight(u, v);
                        if !(w > 0.0 && w.is_finite()) {
                            continue;
                        }
                        if depth + depth_tolerance - z < -truncation {
                            continue;
                        }
                        let sdf = if depth - depth_tolerance - z > truncation {
                            (depth - z) * rpd_arr[local]
                        } else {
                            if let Some(smooth) =
                                bilinear_depth(image, pu, pv, depth_tolerance, min_depth, max_depth)
                            {
                                depth = smooth;
                            }
                            let sdf = (depth - z) * rpd_arr[local];
                            if sdf < -truncation {
                                continue;
                            }
                            sdf
                        };
                        if sdf > truncation {
                            let radius = focal_trunc / z;
                            let (nearest, _) = self.bounds.around(u, v, radius);
                            if nearest - z > truncation {
                                if !config.free_space_carving {
                                    continue;
                                }
                            } else {
                                w *= config.silhouette_weight;
                                if w <= 0.0 {
                                    continue;
                                }
                            }
                        } else if sdf < 0.0 && config.silhouette_weight != 1.0 {
                            let radius = focal_trunc / z;
                            let (_, farthest) = self.bounds.around(u, v, radius);
                            if farthest - z > truncation {
                                w *= config.silhouette_weight;
                                if w <= 0.0 {
                                    continue;
                                }
                            }
                        }
                        if config.weight_dropoff && sdf < -voxel_size {
                            w *= (truncation + sdf) * inv_dropoff_span;
                            if w <= 0.0 {
                                continue;
                            }
                        }
                        let observed = (sdf * inv_truncation).min(1.0);
                        let old_code = weight_block[local];
                        let total = if old_code == 0 {
                            tsdf_block[local] = encode_tsdf8(observed);
                            w
                        } else {
                            let old_weight = f32::from(old_code) * inv_weight_scale;
                            let total = old_weight + w;
                            let stored = decode_tsdf8_fast(tsdf_block[local]);
                            tsdf_block[local] =
                                encode_tsdf8((stored * old_weight + observed * w) / total);
                            total
                        };
                        weight_block[local] = round_pos_u8(
                            (total.min(max_weight) * weight_scale).clamp(1.0, WEIGHT8_CODE_MAX),
                        );
                        report.updated_voxels += 1;
                    }
                }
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
    u: f32,
    v: f32,
    tolerance: f32,
    min_depth: f32,
    max_depth: f32,
) -> Option<f32> {
    if !(u >= 0.0 && v >= 0.0) {
        return None;
    }
    let (x, y) = (u as usize, v as usize);
    if x + 1 >= image.width() || y + 1 >= image.height() {
        return None;
    }
    let row0 = image.depth_row(y);
    let row1 = image.depth_row(y + 1);
    let d00 = row0[x];
    let d10 = row0[x + 1];
    let d01 = row1[x];
    let d11 = row1[x + 1];
    if !(d00 >= min_depth
        && d00 <= max_depth
        && d10 >= min_depth
        && d10 <= max_depth
        && d01 >= min_depth
        && d01 <= max_depth
        && d11 >= min_depth
        && d11 <= max_depth)
    {
        return None;
    }
    let lo = d00.min(d10).min(d01.min(d11));
    let hi = d00.max(d10).max(d01.max(d11));
    if hi - lo > tolerance {
        return None;
    }
    let (fx, fy) = (u - x as f32, v - y as f32);
    let top = d00 + (d10 - d00) * fx;
    let bottom = d01 + (d11 - d01) * fx;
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
        let min_depth = config.min_depth;
        let max_depth = config.max_depth;
        let mut across = width.div_ceil(TILE);
        let mut down = height.div_ceil(TILE);
        self.raw.clear();
        self.raw.resize(across * down, NO_BOUNDS);
        for y in 0..height {
            let row = (y / TILE) * across;
            let raw_row = &mut self.raw[row..row + across];
            let depths = image.depth_row(y);
            let mut chunks = depths.chunks_exact(TILE);
            for (tile, chunk) in raw_row.iter_mut().zip(&mut chunks) {
                let (mut lo, mut hi) = *tile;
                for &depth in chunk {
                    if depth >= min_depth && depth <= max_depth {
                        lo = lo.min(depth);
                        hi = hi.max(depth);
                    } else {
                        hi = f32::INFINITY;
                    }
                }
                *tile = (lo, hi);
            }
            let rem = chunks.remainder();
            if !rem.is_empty() {
                let tile = &mut raw_row[across - 1];
                let (mut lo, mut hi) = *tile;
                for &depth in rem {
                    if depth >= min_depth && depth <= max_depth {
                        lo = lo.min(depth);
                        hi = hi.max(depth);
                    } else {
                        hi = f32::INFINITY;
                    }
                }
                *tile = (lo, hi);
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
    fn around(&self, x: usize, y: usize, radius: f32) -> (f32, f32) {
        let max_level = self.levels.len() - 1;
        let level = if radius > TILE as f32 {
            let bits = radius.to_bits();
            let exp = ((bits >> 23) & 0xff) as i32 - 127;
            let ceil_log2 = exp + i32::from((bits & 0x007f_ffff) != 0);
            ((ceil_log2 - TILE_SHIFT as i32).max(0) as usize).min(max_level)
        } else {
            0
        };
        let (across, dilated) = &self.levels[level];
        let shift = TILE_SHIFT + level;
        dilated[(y >> shift) * across + (x >> shift)]
    }
}

#[inline]
fn scale(v: [f64; 3], s: f64) -> [f64; 3] {
    [v[0] * s, v[1] * s, v[2] * s]
}

/// Batch size for SIMD ray-endpoint + cell computation in `walk_cols`.
#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
const WALK_BATCH: usize = 64;

#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
struct WalkBatchOut {
    valid: [i32; WALK_BATCH],
    walk_ok: [i32; WALK_BATCH],
    cx: [i32; WALK_BATCH],
    cy: [i32; WALK_BATCH],
    cz: [i32; WALK_BATCH],
    ex: [i32; WALK_BATCH],
    ey: [i32; WALK_BATCH],
    ez: [i32; WALK_BATCH],
    ax: [f32; WALK_BATCH],
    ay: [f32; WALK_BATCH],
    az: [f32; WALK_BATCH],
    bx: [f32; WALK_BATCH],
    by: [f32; WALK_BATCH],
    bz: [f32; WALK_BATCH],
}

#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
impl Default for WalkBatchOut {
    fn default() -> Self {
        Self {
            valid: [0; WALK_BATCH],
            walk_ok: [0; WALK_BATCH],
            cx: [0; WALK_BATCH],
            cy: [0; WALK_BATCH],
            cz: [0; WALK_BATCH],
            ex: [0; WALK_BATCH],
            ey: [0; WALK_BATCH],
            ez: [0; WALK_BATCH],
            ax: [0.0; WALK_BATCH],
            ay: [0.0; WALK_BATCH],
            az: [0.0; WALK_BATCH],
            bx: [0.0; WALK_BATCH],
            by: [0.0; WALK_BATCH],
            bz: [0.0; WALK_BATCH],
        }
    }
}

#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
struct WalkBatch<'a> {
    depths: &'a [f32],
    weights: Option<&'a [f32]>,
    rx: &'a [f32],
    ry: &'a [f32],
    inv_rpd: &'a [f32],
    origin_frac: [f32; 3],
    r: [[f32; 3]; 3],
    min_depth: f32,
    max_depth: f32,
    half_min_depth: f32,
    truncation: f32,
    out: &'a mut WalkBatchOut,
}

#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
impl U8Kernel for WalkBatch<'_> {
    type Output = ();
    #[inline(always)]
    fn run<V: U8x>(self) {
        walk_batch_lanes::<F32Of<V>>(self);
    }
}

#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
#[inline(always)]
fn floor_lanes<F: F32x>(v: F) -> F::I32 {
    let t = v.to_i32_trunc();
    t.wrapping_add(t.to_f32().gt_mask(v))
}

#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
#[inline(always)]
fn walk_batch_lanes<F: F32x>(b: WalkBatch<'_>) {
    let n = b.depths.len();
    let lanes = F::LANES;
    let c = F::splat;
    let v_zero = c(0.0);
    let v_min = c(b.min_depth);
    let v_max = c(b.max_depth);
    let v_half_min = c(b.half_min_depth);
    let v_trunc = c(b.truncation);
    let v_lim = c(1e8);
    let (ofx, ofy, ofz) = (
        c(b.origin_frac[0]),
        c(b.origin_frac[1]),
        c(b.origin_frac[2]),
    );
    let (r00, r01, r02) = (c(b.r[0][0]), c(b.r[0][1]), c(b.r[0][2]));
    let (r10, r11, r12) = (c(b.r[1][0]), c(b.r[1][1]), c(b.r[1][2]));
    let (r20, r21, r22) = (c(b.r[2][0]), c(b.r[2][1]), c(b.r[2][2]));
    let mut i = 0;
    while i + lanes <= n {
        let depth = F::load(&b.depths[i..]);
        let rx = F::load(&b.rx[i..]);
        let ry = F::load(&b.ry[i..]);
        let inv_rpd = F::load(&b.inv_rpd[i..]);
        let mut valid = depth
            .ge_mask(v_min)
            .and(v_max.ge_mask(depth))
            .and(rx.eq_mask(rx));
        if let Some(weights) = b.weights {
            let w = F::load(&weights[i..]);
            let w_ok = w.gt_mask(v_zero).and(w.sub(w).eq_mask(v_zero));
            valid = valid.and(w_ok);
        }
        let delta = v_trunc.mul(inv_rpd);
        let near = depth.sub(delta).max(v_half_min);
        let far = depth.add(delta);
        let dx = r00.mul(rx).add(r01.mul(ry)).add(r02);
        let dy = r10.mul(rx).add(r11.mul(ry)).add(r12);
        let dz = r20.mul(rx).add(r21.mul(ry)).add(r22);
        let ax = ofx.add(dx.mul(near));
        let ay = ofy.add(dy.mul(near));
        let az = ofz.add(dz.mul(near));
        let bx = ofx.add(dx.mul(far));
        let by = ofy.add(dy.mul(far));
        let bz = ofz.add(dz.mul(far));
        let in_range = v_lim
            .gt_mask(ax.abs())
            .and(v_lim.gt_mask(ay.abs()))
            .and(v_lim.gt_mask(az.abs()))
            .and(v_lim.gt_mask(bx.abs()))
            .and(v_lim.gt_mask(by.abs()))
            .and(v_lim.gt_mask(bz.abs()));
        let walk_ok = valid.and(in_range);
        valid.store(&mut b.out.valid[i..]);
        walk_ok.store(&mut b.out.walk_ok[i..]);
        ax.store(&mut b.out.ax[i..]);
        ay.store(&mut b.out.ay[i..]);
        az.store(&mut b.out.az[i..]);
        bx.store(&mut b.out.bx[i..]);
        by.store(&mut b.out.by[i..]);
        bz.store(&mut b.out.bz[i..]);
        floor_lanes(F::select(walk_ok, ax, v_zero)).store(&mut b.out.cx[i..]);
        floor_lanes(F::select(walk_ok, ay, v_zero)).store(&mut b.out.cy[i..]);
        floor_lanes(F::select(walk_ok, az, v_zero)).store(&mut b.out.cz[i..]);
        floor_lanes(F::select(walk_ok, bx, v_zero)).store(&mut b.out.ex[i..]);
        floor_lanes(F::select(walk_ok, by, v_zero)).store(&mut b.out.ey[i..]);
        floor_lanes(F::select(walk_ok, bz, v_zero)).store(&mut b.out.ez[i..]);
        i += lanes;
    }
    while i < n {
        let depth = b.depths[i];
        let rx = b.rx[i];
        let mut valid = depth >= b.min_depth && depth <= b.max_depth && !rx.is_nan();
        if valid && let Some(weights) = b.weights {
            let w = weights[i];
            valid = w > 0.0 && w.is_finite();
        }
        b.out.valid[i] = if valid { -1 } else { 0 };
        if !valid {
            b.out.walk_ok[i] = 0;
            i += 1;
            continue;
        }
        let delta = b.truncation * b.inv_rpd[i];
        let near = (depth - delta).max(b.half_min_depth);
        let far = depth + delta;
        let ry = b.ry[i];
        let dx = b.r[0][0] * rx + b.r[0][1] * ry + b.r[0][2];
        let dy = b.r[1][0] * rx + b.r[1][1] * ry + b.r[1][2];
        let dz = b.r[2][0] * rx + b.r[2][1] * ry + b.r[2][2];
        let ax = b.origin_frac[0] + dx * near;
        let ay = b.origin_frac[1] + dy * near;
        let az = b.origin_frac[2] + dz * near;
        let bx = b.origin_frac[0] + dx * far;
        let by = b.origin_frac[1] + dy * far;
        let bz = b.origin_frac[2] + dz * far;
        let ok = ax.abs() < 1e8
            && ay.abs() < 1e8
            && az.abs() < 1e8
            && bx.abs() < 1e8
            && by.abs() < 1e8
            && bz.abs() < 1e8;
        b.out.walk_ok[i] = if ok { -1 } else { 0 };
        if ok {
            b.out.ax[i] = ax;
            b.out.ay[i] = ay;
            b.out.az[i] = az;
            b.out.bx[i] = bx;
            b.out.by[i] = by;
            b.out.bz[i] = bz;
            b.out.cx[i] = floor_i32_f32(ax);
            b.out.cy[i] = floor_i32_f32(ay);
            b.out.cz[i] = floor_i32_f32(az);
            b.out.ex[i] = floor_i32_f32(bx);
            b.out.ey[i] = floor_i32_f32(by);
            b.out.ez[i] = floor_i32_f32(bz);
        }
        i += 1;
    }
}

/// DDA walk for local-`f32` segments with `manhattan >= 2` and precomputed
/// start/end cells `(cell, end)`.
#[inline]
fn walk_blocks_f32_from_cells(
    origin_block: [i32; 3],
    a: [f32; 3],
    b: [f32; 3],
    mut cell: [i32; 3],
    end: [i32; 3],
    manhattan: u32,
    mut visit: impl FnMut([i32; 3]),
) {
    let mut step = [0i32; 3];
    let mut t_max = [f32::INFINITY; 3];
    let mut t_delta = [f32::INFINITY; 3];
    for axis in 0..3 {
        let d = b[axis] - a[axis];
        if d > 0.0 {
            let inv_d = 1.0 / d;
            step[axis] = 1;
            t_delta[axis] = inv_d;
            t_max[axis] = (cell[axis] as f32 + 1.0 - a[axis]) * inv_d;
        } else if d < 0.0 {
            let inv_d = -1.0 / d;
            step[axis] = -1;
            t_delta[axis] = inv_d;
            t_max[axis] = (a[axis] - cell[axis] as f32) * inv_d;
        }
    }
    let budget = manhattan + 1;
    for _ in 0..budget {
        visit([
            origin_block[0].wrapping_add(cell[0]),
            origin_block[1].wrapping_add(cell[1]),
            origin_block[2].wrapping_add(cell[2]),
        ]);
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

/// Visits every grid cell the local-`f32` segment `a`-`b` (in cell units
/// relative to `origin_block`) passes through, in order. Fast-paths
/// segments staying within one cell or stepping across a single face (no
/// divisions or DDA setup).
#[cfg(test)]
#[inline]
fn walk_blocks_f32(
    origin_block: [i32; 3],
    a: [f32; 3],
    b: [f32; 3],
    mut visit: impl FnMut([i32; 3]),
) {
    let cell = [
        floor_i32_f32(a[0]),
        floor_i32_f32(a[1]),
        floor_i32_f32(a[2]),
    ];
    let end = [
        floor_i32_f32(b[0]),
        floor_i32_f32(b[1]),
        floor_i32_f32(b[2]),
    ];
    let world = |c: [i32; 3]| {
        [
            origin_block[0].wrapping_add(c[0]),
            origin_block[1].wrapping_add(c[1]),
            origin_block[2].wrapping_add(c[2]),
        ]
    };
    if cell == end {
        visit(world(cell));
        return;
    }
    let manhattan = (end[0] - cell[0]).unsigned_abs()
        + (end[1] - cell[1]).unsigned_abs()
        + (end[2] - cell[2]).unsigned_abs();
    if manhattan == 1 {
        visit(world(cell));
        visit(world(end));
        return;
    }
    walk_blocks_f32_from_cells(origin_block, a, b, cell, end, manhattan, visit);
}

/// Visits every grid cell the segment `a`-`b` (in cell units) passes
/// through, in order (Amanatides and Woo's traversal).
#[cfg(test)]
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

/// The projection of the voxel loop. Both pinhole (Brown-Conrady) and
/// equidistant fisheye (Kannala-Brandt) project an entire 512-voxel block in
/// `f32` SoA SIMD, also outputting `range_per_depth = sqrt(x^2 + y^2 + 1)`.
#[derive(Clone, Copy, Debug)]
enum VoxelProjection {
    Pinhole(PinholeF32),
    Fisheye(FisheyeF32),
}

impl VoxelProjection {
    fn new(calibration: &CameraCalibration) -> Self {
        match calibration.lens_model {
            LensModel::Fisheye => Self::Fisheye(FisheyeF32::new(calibration)),
            LensModel::Pinhole => Self::Pinhole(PinholeF32::new(calibration)),
        }
    }

    /// Projects the block's SoA camera-frame points into pixel coordinates
    /// `(u, v)` and `range_per_depth`. Points with `z <= 1e-9` or non-finite
    /// results produce `NaN` in `u`.
    fn project_block(
        &self,
        points: &[[f32; BLOCK_VOXELS]; 3],
        u: &mut [f32; BLOCK_VOXELS],
        v: &mut [f32; BLOCK_VOXELS],
        rpd: &mut [f32; BLOCK_VOXELS],
    ) {
        match self {
            Self::Pinhole(pinhole) => pinhole.project_block(points, u, v, rpd),
            Self::Fisheye(fisheye) => fisheye.project_block(points, u, v, rpd),
        }
    }
}

/// Pinhole (optional Brown-Conrady radial + tangential + rational distortion)
/// projection in `f32` SoA SIMD. The vector kernel and scalar path execute
/// identical operations in identical order.
#[derive(Clone, Copy, Debug)]
struct PinholeF32 {
    fx: f32,
    fy: f32,
    cx: f32,
    cy: f32,
    skew: f32,
    k1: f32,
    k2: f32,
    k3: f32,
    k4: f32,
    k5: f32,
    k6: f32,
    p1: f32,
    p2: f32,
    has_distortion: bool,
    has_rational: bool,
}

impl PinholeF32 {
    fn new(calibration: &CameraCalibration) -> Self {
        let (i, d) = (calibration.intrinsics, calibration.distortion);
        let has_rational = d.k4 != 0.0 || d.k5 != 0.0 || d.k6 != 0.0;
        let has_distortion =
            has_rational || d.k1 != 0.0 || d.k2 != 0.0 || d.k3 != 0.0 || d.p1 != 0.0 || d.p2 != 0.0;
        Self {
            fx: i.fx as f32,
            fy: i.fy as f32,
            cx: i.cx as f32,
            cy: i.cy as f32,
            skew: i.skew as f32,
            k1: d.k1 as f32,
            k2: d.k2 as f32,
            k3: d.k3 as f32,
            k4: d.k4 as f32,
            k5: d.k5 as f32,
            k6: d.k6 as f32,
            p1: d.p1 as f32,
            p2: d.p2 as f32,
            has_distortion,
            has_rational,
        }
    }

    fn project_block(
        &self,
        point: &[[f32; BLOCK_VOXELS]; 3],
        u: &mut [f32; BLOCK_VOXELS],
        v: &mut [f32; BLOCK_VOXELS],
        rpd: &mut [f32; BLOCK_VOXELS],
    ) {
        #[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
        {
            let _ = dispatch(PinholeBlock {
                pinhole: self,
                point,
                u,
                v,
                rpd,
            });
        }
        #[cfg(not(any(feature = "simd", feature = "x86", feature = "neon")))]
        for i in 0..BLOCK_VOXELS {
            [u[i], v[i], rpd[i]] = self.uv_rpd(point[0][i], point[1][i], point[2][i]);
        }
    }

    #[inline(always)]
    fn uv_rpd(&self, px: f32, py: f32, pz: f32) -> [f32; 3] {
        let x = px / pz;
        let y = py / pz;
        let r2 = x * x + y * y;
        let (xs, ys) = if !self.has_distortion {
            (x, y)
        } else {
            let r4 = r2 * r2;
            let r6 = r4 * r2;
            let num = 1.0 + self.k1 * r2 + self.k2 * r4 + self.k3 * r6;
            let radial = if self.has_rational {
                let den = 1.0 + self.k4 * r2 + self.k5 * r4 + self.k6 * r6;
                if den.abs() > 1e-12 { num / den } else { num }
            } else {
                num
            };
            let xy2 = 2.0 * x * y;
            (
                x * radial + self.p1 * xy2 + self.p2 * (r2 + 2.0 * x * x),
                y * radial + self.p1 * (r2 + 2.0 * y * y) + self.p2 * xy2,
            )
        };
        [
            self.fx * xs + self.skew * ys + self.cx,
            self.fy * ys + self.cy,
            (r2 + 1.0).sqrt(),
        ]
    }
}

#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
struct PinholeBlock<'a> {
    pinhole: &'a PinholeF32,
    point: &'a [[f32; BLOCK_VOXELS]; 3],
    u: &'a mut [f32; BLOCK_VOXELS],
    v: &'a mut [f32; BLOCK_VOXELS],
    rpd: &'a mut [f32; BLOCK_VOXELS],
}

#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
impl U8Kernel for PinholeBlock<'_> {
    type Output = ();
    #[inline(always)]
    fn run<V: U8x>(self) {
        let PinholeBlock {
            pinhole,
            point,
            u,
            v,
            rpd,
        } = self;
        pinhole_lanes::<F32Of<V>>(pinhole, point, u, v, rpd);
    }
}

#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
#[inline(always)]
fn pinhole_lanes<F: F32x>(
    p: &PinholeF32,
    point: &[[f32; BLOCK_VOXELS]; 3],
    u_out: &mut [f32; BLOCK_VOXELS],
    v_out: &mut [f32; BLOCK_VOXELS],
    rpd_out: &mut [f32; BLOCK_VOXELS],
) {
    let lanes = F::LANES;
    let c = F::splat;
    let (fx, fy, cx, cy, skew) = (c(p.fx), c(p.fy), c(p.cx), c(p.cy), c(p.skew));
    let one = c(1.0);
    let [px, py, pz] = point;
    let mut lo = 0;
    if !p.has_distortion {
        while lo + lanes <= BLOCK_VOXELS {
            let z = F::load(&pz[lo..]);
            let x = F::load(&px[lo..]).div(z);
            let y = F::load(&py[lo..]).div(z);
            let r2 = x.mul(x).add(y.mul(y));
            fx.mul(x).add(skew.mul(y)).add(cx).store(&mut u_out[lo..]);
            fy.mul(y).add(cy).store(&mut v_out[lo..]);
            r2.add(one).sqrt().store(&mut rpd_out[lo..]);
            lo += lanes;
        }
    } else {
        let (k1, k2, k3) = (c(p.k1), c(p.k2), c(p.k3));
        let (p1, p2, two) = (c(p.p1), c(p.p2), c(2.0));
        let (k4, k5, k6, eps) = (c(p.k4), c(p.k5), c(p.k6), c(1e-12));
        while lo + lanes <= BLOCK_VOXELS {
            let z = F::load(&pz[lo..]);
            let x = F::load(&px[lo..]).div(z);
            let y = F::load(&py[lo..]).div(z);
            let x2 = x.mul(x);
            let y2 = y.mul(y);
            let r2 = x2.add(y2);
            let r4 = r2.mul(r2);
            let r6 = r4.mul(r2);
            let num = one.add(k1.mul(r2)).add(k2.mul(r4)).add(k3.mul(r6));
            let radial = if p.has_rational {
                let den = one.add(k4.mul(r2)).add(k5.mul(r4)).add(k6.mul(r6));
                F::select(den.abs().gt_mask(eps), num.div(den), num)
            } else {
                num
            };
            let xy2 = two.mul(x).mul(y);
            let xs = x
                .mul(radial)
                .add(p1.mul(xy2))
                .add(p2.mul(r2.add(two.mul(x2))));
            let ys = y
                .mul(radial)
                .add(p1.mul(r2.add(two.mul(y2))))
                .add(p2.mul(xy2));
            fx.mul(xs).add(skew.mul(ys)).add(cx).store(&mut u_out[lo..]);
            fy.mul(ys).add(cy).store(&mut v_out[lo..]);
            r2.add(one).sqrt().store(&mut rpd_out[lo..]);
            lo += lanes;
        }
    }
    for i in lo..BLOCK_VOXELS {
        [u_out[i], v_out[i], rpd_out[i]] = p.uv_rpd(px[i], py[i], pz[i]);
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

    /// Projects the block's SoA centres into `(u, v, rpd)` in `f32`.
    fn project_block(
        &self,
        point: &[[f32; BLOCK_VOXELS]; 3],
        u: &mut [f32; BLOCK_VOXELS],
        v: &mut [f32; BLOCK_VOXELS],
        rpd: &mut [f32; BLOCK_VOXELS],
    ) {
        #[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
        {
            let _ = dispatch(KbBlock {
                fisheye: self,
                point,
                u,
                v,
                rpd,
            });
        }
        #[cfg(not(any(feature = "simd", feature = "x86", feature = "neon")))]
        for i in 0..BLOCK_VOXELS {
            [u[i], v[i], rpd[i]] = self.uv_rpd(point[0][i], point[1][i], point[2][i]);
        }
    }

    /// The pixel `[u, v]` and `range_per_depth` of the camera point `(x, y, z)`.
    #[inline(always)]
    fn uv_rpd(&self, px: f32, py: f32, pz: f32) -> [f32; 3] {
        let x = px / pz;
        let y = py / pz;
        let r2 = x * x + y * y;
        let r = r2.sqrt();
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
            (r2 + 1.0).sqrt(),
        ]
    }
}

/// The fisheye pixels of a block's centres on the vector lanes: the same
/// operations as [`FisheyeF32::uv_rpd`], lane by lane.
#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
struct KbBlock<'a> {
    fisheye: &'a FisheyeF32,
    point: &'a [[f32; BLOCK_VOXELS]; 3],
    u: &'a mut [f32; BLOCK_VOXELS],
    v: &'a mut [f32; BLOCK_VOXELS],
    rpd: &'a mut [f32; BLOCK_VOXELS],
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
            rpd,
        } = self;
        kb_lanes::<F32Of<V>>(fisheye, point, u, v, rpd);
    }
}

/// [`FisheyeF32::uv_rpd`] over a block on the lanes of `F`.
#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
#[inline(always)]
fn kb_lanes<F: F32x>(
    f: &FisheyeF32,
    point: &[[f32; BLOCK_VOXELS]; 3],
    u_out: &mut [f32; BLOCK_VOXELS],
    v_out: &mut [f32; BLOCK_VOXELS],
    rpd_out: &mut [f32; BLOCK_VOXELS],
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
        let z = F::load(&pz[lo..]);
        let (x, y) = (F::load(&px[lo..]).div(z), F::load(&py[lo..]).div(z));
        let r2 = x.mul(x).add(y.mul(y));
        let r = r2.sqrt();
        // `atan_f32`: select the reduced argument first, then evaluate the
        // degree-9 polynomial once instead of three times per vector.
        let big = r.gt_mask(t3);
        let mid = r.gt_mask(t1);
        let arg_big = one.div(r.max(t3));
        let rm = r.min(t3);
        let arg_mid = rm.sub(one).div(rm.add(one));
        let arg_small = r.min(t1);
        let arg = F::select(big, arg_big, F::select(mid, arg_mid, arg_small));
        let poly = atan_reduced_lanes(arg);
        let theta = F::select(
            big,
            half_pi.sub(poly),
            F::select(mid, quarter_pi.add(poly), poly),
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
        r2.add(one).sqrt().store(&mut rpd_out[lo..]);
        lo += lanes;
    }
    for i in lo..BLOCK_VOXELS {
        [u_out[i], v_out[i], rpd_out[i]] = f.uv_rpd(px[i], py[i], pz[i]);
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
                    let mut points = [[0.0f32; BLOCK_VOXELS]; 3];
                    for (i, c) in centres.iter_mut().enumerate() {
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
                        points[0][i] = c[0] as f32;
                        points[1][i] = c[1] as f32;
                        points[2][i] = c[2] as f32;
                    }
                    let mut u_arr = [0.0f32; BLOCK_VOXELS];
                    let mut v_arr = [0.0f32; BLOCK_VOXELS];
                    let mut rpd_arr = [0.0f32; BLOCK_VOXELS];
                    f.project_block(&points, &mut u_arr, &mut v_arr, &mut rpd_arr);
                    for (i, c) in centres.iter().enumerate() {
                        let [px, py, pz] = [points[0][i], points[1][i], points[2][i]];
                        if pz <= 1e-9 {
                            continue;
                        }
                        let [eu, ev, erpd] = f.uv_rpd(px, py, pz);
                        if eu.is_finite() && ev.is_finite() {
                            assert_eq!(
                                (eu.to_bits(), ev.to_bits(), erpd.to_bits()),
                                (u_arr[i].to_bits(), v_arr[i].to_bits(), rpd_arr[i].to_bits())
                            );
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
                                (exact.u - f64::from(u_arr[i])).abs() < 2e-3
                                    && (exact.v - f64::from(v_arr[i])).abs() < 2e-3,
                                "pixel ({}, {}) vs exact {:?}",
                                u_arr[i],
                                v_arr[i],
                                exact
                            );
                        }
                    }
                }
            },
        );
    }

    #[test]
    fn pinhole_block_matches_f64_projection_and_scalar() {
        let configs = [
            CameraCalibration {
                intrinsics: CameraIntrinsics {
                    fx: 640.0,
                    fy: 638.5,
                    cx: 640.25,
                    cy: 400.5,
                    skew: 0.0,
                },
                distortion: DistortionCoefficients::default(),
                undistort_iters: 0,
                lens_model: LensModel::Pinhole,
            },
            CameraCalibration {
                intrinsics: CameraIntrinsics {
                    fx: 640.0,
                    fy: 638.5,
                    cx: 640.25,
                    cy: 400.5,
                    skew: 0.15,
                },
                distortion: DistortionCoefficients {
                    k1: -0.18,
                    k2: 0.045,
                    p1: 0.0012,
                    p2: -0.0008,
                    k3: -0.005,
                    ..Default::default()
                },
                undistort_iters: 0,
                lens_model: LensModel::Pinhole,
            },
            CameraCalibration {
                intrinsics: CameraIntrinsics {
                    fx: 640.0,
                    fy: 638.5,
                    cx: 640.25,
                    cy: 400.5,
                    skew: 0.0,
                },
                distortion: DistortionCoefficients {
                    k1: -0.12,
                    k2: 0.03,
                    p1: 0.001,
                    p2: -0.001,
                    k3: -0.002,
                    k4: 0.05,
                    k5: -0.01,
                    k6: 0.002,
                },
                undistort_iters: 0,
                lens_model: LensModel::Pinhole,
            },
        ];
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
                for calibration in &configs {
                    let p = PinholeF32::new(calibration);
                    let mut seed = 0x9e37_79b9_7f4a_7c15u64;
                    let mut next = move || {
                        seed ^= seed << 13;
                        seed ^= seed >> 7;
                        seed ^= seed << 17;
                        (seed >> 11) as f64 / (1u64 << 53) as f64
                    };
                    let mut centres = [[0.0f64; 3]; BLOCK_VOXELS];
                    let mut points = [[0.0f32; BLOCK_VOXELS]; 3];
                    for (i, c) in centres.iter_mut().enumerate() {
                        let z = 0.1 + next() * 6.0;
                        *c = [
                            (next() * 2.0 - 1.0) * 0.9 * z,
                            (next() * 2.0 - 1.0) * 0.9 * z,
                            z,
                        ];
                        points[0][i] = c[0] as f32;
                        points[1][i] = c[1] as f32;
                        points[2][i] = c[2] as f32;
                    }
                    let mut u_arr = [0.0f32; BLOCK_VOXELS];
                    let mut v_arr = [0.0f32; BLOCK_VOXELS];
                    let mut rpd_arr = [0.0f32; BLOCK_VOXELS];
                    p.project_block(&points, &mut u_arr, &mut v_arr, &mut rpd_arr);
                    for (i, c) in centres.iter().enumerate() {
                        let [eu, ev, erpd] = p.uv_rpd(points[0][i], points[1][i], points[2][i]);
                        assert_eq!(
                            (eu.to_bits(), ev.to_bits(), erpd.to_bits()),
                            (u_arr[i].to_bits(), v_arr[i].to_bits(), rpd_arr[i].to_bits())
                        );
                        let exact = eidos_calibration::project_camera_point_checked(
                            Point3 {
                                x: c[0],
                                y: c[1],
                                z: c[2],
                            },
                            calibration,
                        )
                        .expect("in front");
                        assert!(
                            (exact.u - f64::from(u_arr[i])).abs() < 2e-3
                                && (exact.v - f64::from(v_arr[i])).abs() < 2e-3,
                            "pixel ({}, {}) vs exact {:?}",
                            u_arr[i],
                            v_arr[i],
                            exact
                        );
                    }
                }
            },
        );
    }

    #[test]
    fn walk_blocks_f32_matches_f64() {
        let mut seed = 0x1234_5678_9abc_def0u64;
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed >> 11) as f64 / (1u64 << 53) as f64
        };
        for _ in 0..500 {
            let origin = [
                (next() * 200.0 - 100.0) as i32,
                (next() * 200.0 - 100.0) as i32,
                (next() * 200.0 - 100.0) as i32,
            ];
            let a_f32 = [
                (next() * 4.0 - 2.0) as f32,
                (next() * 4.0 - 2.0) as f32,
                (next() * 4.0 - 2.0) as f32,
            ];
            let b_f32 = [
                a_f32[0] + (next() * 2.5 - 1.25) as f32,
                a_f32[1] + (next() * 2.5 - 1.25) as f32,
                a_f32[2] + (next() * 2.5 - 1.25) as f32,
            ];
            let a_f64 = [
                f64::from(origin[0]) + f64::from(a_f32[0]),
                f64::from(origin[1]) + f64::from(a_f32[1]),
                f64::from(origin[2]) + f64::from(a_f32[2]),
            ];
            let b_f64 = [
                f64::from(origin[0]) + f64::from(b_f32[0]),
                f64::from(origin[1]) + f64::from(b_f32[1]),
                f64::from(origin[2]) + f64::from(b_f32[2]),
            ];
            let mut got = Vec::new();
            walk_blocks_f32(origin, a_f32, b_f32, |c| got.push(c));
            let expected = walk_blocks_for_test(a_f64, b_f64);
            assert_eq!(got, expected, "origin={origin:?} a={a_f32:?} b={b_f32:?}");
        }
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
