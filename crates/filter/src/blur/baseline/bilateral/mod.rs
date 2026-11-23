pub(crate) use super::*;
use crate::blur::bilateral_backend::ScalarBilateral3x3;
#[allow(unused_imports)]
use eidos_core::prelude::*;

mod vector;
use eidos_core::time::Instant;
use vector::{Bilateral3x3Weights, bilateral_3x3_interior_row_vector};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct BilateralStageTimings {
    enabled: bool,
    pub(crate) weight_prep_ns: u128,
    pub(crate) neighborhood_load_ns: u128,
    pub(crate) accumulation_ns: u128,
}

impl BilateralStageTimings {
    pub(crate) fn new(enabled: bool) -> Self {
        Self {
            enabled,
            ..Self::default()
        }
    }

    fn start(&self) -> Option<Instant> {
        self.enabled.then(Instant::now)
    }

    fn add_weight_prep(&mut self, started: Option<Instant>) {
        if let Some(started) = started {
            self.weight_prep_ns = self
                .weight_prep_ns
                .saturating_add(started.elapsed().as_nanos());
        }
    }

    fn add_neighborhood_load(&mut self, started: Option<Instant>) {
        if let Some(started) = started {
            self.neighborhood_load_ns = self
                .neighborhood_load_ns
                .saturating_add(started.elapsed().as_nanos());
        }
    }

    fn add_accumulation(&mut self, started: Option<Instant>) {
        if let Some(started) = started {
            self.accumulation_ns = self
                .accumulation_ns
                .saturating_add(started.elapsed().as_nanos());
        }
    }
}

#[derive(Debug)]
pub(crate) struct BilateralDerived3x3Scratch {
    luma_ring: Vec<u8>,
    luma_tags: Vec<usize>,
}

impl BilateralDerived3x3Scratch {
    fn new(width: usize) -> Self {
        Self {
            luma_ring: vec![0; width.saturating_mul(3)],
            luma_tags: vec![usize::MAX; 3],
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct BilateralParallelExecution {
    pub(crate) report: eidos_frame::row_execution::RowExecutionReport,
    pub(crate) transient_scratch_per_worker: usize,
}

/// Uses independent output rows only when the shared scheduler's work gate
/// selects Rayon. Returning `None` keeps the existing retained, low-memory
/// serial implementation (including its three-row derived-luma cache).
#[allow(clippy::too_many_arguments)]
pub(crate) fn try_bilateral_rows_parallel(
    config: BilateralConfig,
    src: &LumaRows<'_>,
    dst: &mut eidos_core::FrameLease,
    spatial_weights: &mut Vec<f32>,
    range_weights: &mut Vec<f32>,
    fixed_weights: &mut Vec<u32>,
    timings: &mut BilateralStageTimings,
    derived_pool: &eidos_frame::worker_scratch::WorkerScratchPool<BilateralDerived3x3Scratch>,
) -> EidosResult<Option<BilateralParallelExecution>> {
    let width = src.width();
    let height = src.len();
    if !eidos_frame::row_execution::auto_prefers_rayon(height, width.saturating_mul(height)) {
        return Ok(None);
    }

    let prep_stage = timings.start();
    if config.radius == 1 && config.border == BorderMode::Clamp {
        prepare_bilateral_3x3_fixed_weights(config, fixed_weights);
    } else {
        prepare_bilateral_float_weights(config, spatial_weights, range_weights);
    }
    timings.add_weight_prep(prep_stage);

    let output_stage = timings.start();
    let (report, transient_scratch_per_worker) = if config.radius == 1
        && config.border == BorderMode::Clamp
    {
        match src.kind() {
            LumaSourceKind::Native | LumaSourceKind::Nv12 => {
                let report =
                    eidos_frame::row_execution::for_each_visible_row_mut(dst, 0, |y, dst_row| {
                        bilateral_3x3_clamp_independent_row(config, src, fixed_weights, y, dst_row)
                    })?;
                (report, 0)
            }
            LumaSourceKind::Yuyv | LumaSourceKind::Uyvy | LumaSourceKind::PackedColor(_) => {
                let report = eidos_frame::row_execution::for_each_visible_row_mut_with_state(
                    dst,
                    0,
                    crate::scratch_pool::task_scratch(derived_pool, width),
                    |scratch, y, dst_row| {
                        bilateral_3x3_clamp_cached_independent_row(
                            config,
                            src,
                            fixed_weights,
                            scratch,
                            y,
                            dst_row,
                        )
                    },
                )?;
                let transient = width
                    .saturating_mul(3)
                    .saturating_add(3 * core::mem::size_of::<usize>());
                (report, transient)
            }
        }
    } else {
        let report = eidos_frame::row_execution::for_each_visible_row_mut(dst, 0, |y, dst_row| {
            bilateral_independent_row(config, src, spatial_weights, range_weights, y, dst_row)
        })?;
        (report, 0)
    };
    timings.add_accumulation(output_stage);
    debug_assert!(report.used_rayon());
    Ok(Some(BilateralParallelExecution {
        report,
        transient_scratch_per_worker,
    }))
}

fn prepare_bilateral_float_weights(
    config: BilateralConfig,
    spatial_weights: &mut Vec<f32>,
    range_weights: &mut Vec<f32>,
) {
    let radius = config.radius as i32;
    let diameter = config.radius.saturating_mul(2).saturating_add(1) as usize;
    let spatial_denom = 2.0 * config.spatial_sigma * config.spatial_sigma;
    let range_denom = 2.0 * config.range_sigma * config.range_sigma;
    spatial_weights.resize(diameter.saturating_mul(diameter), 0.0);
    for ky in 0..diameter {
        for kx in 0..diameter {
            let dx = kx as i32 - radius;
            let dy = ky as i32 - radius;
            spatial_weights[ky * diameter + kx] =
                (-((dx * dx + dy * dy) as f32) / spatial_denom).exp();
        }
    }
    range_weights.resize(256, 0.0);
    for (dr, weight) in range_weights.iter_mut().enumerate() {
        let dr = dr as f32;
        *weight = (-(dr * dr) / range_denom).exp();
    }
}

fn prepare_bilateral_3x3_fixed_weights(config: BilateralConfig, fixed_weights: &mut Vec<u32>) {
    if common_bilateral_disc_fixed_weights(config).is_none()
        && config.spatial_support == BilateralSpatialSupport::Disc
    {
        prepare_bilateral_disc_fixed_weights(config, fixed_weights);
    } else if config.spatial_support == BilateralSpatialSupport::Square {
        prepare_bilateral_fixed_weights(config, fixed_weights);
    }
}

fn bilateral_independent_row(
    config: BilateralConfig,
    src: &LumaRows<'_>,
    spatial_weights: &[f32],
    range_weights: &[f32],
    y: usize,
    dst_row: &mut [u8],
) -> EidosResult<()> {
    let radius = config.radius as i32;
    let width = src.width();
    let height = src.len();
    let diameter = config.radius.saturating_mul(2).saturating_add(1) as usize;
    let dst_row = dst_row
        .get_mut(..width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "bilateral destination row is shorter than visible width",
        })?;
    for (x, dst) in dst_row.iter_mut().enumerate() {
        let center = sample_luma(config.border, src, width, height, x as i32, y as i32)?;
        let mut weighted = 0.0f32;
        let mut weights = 0.0f32;
        for yy in y as i32 - radius..=y as i32 + radius {
            for xx in x as i32 - radius..=x as i32 + radius {
                let dx = xx - x as i32;
                let dy = yy - y as i32;
                if config.spatial_support == BilateralSpatialSupport::Disc
                    && dx * dx + dy * dy > radius * radius
                {
                    continue;
                }
                let sample = sample_luma(config.border, src, width, height, xx, yy)?;
                let spatial_index = ((dy + radius) as usize) * diameter + (dx + radius) as usize;
                let weight = spatial_weights[spatial_index]
                    * range_weights[sample.abs_diff(center) as usize];
                weighted += sample as f32 * weight;
                weights += weight;
            }
        }
        *dst = (weighted / weights.max(f32::EPSILON))
            .round()
            .clamp(0.0, 255.0) as u8;
    }
    Ok(())
}

fn bilateral_3x3_clamp_independent_row(
    config: BilateralConfig,
    src: &LumaRows<'_>,
    fixed_weights: &[u32],
    y: usize,
    dst_row: &mut [u8],
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    let row0 = src.row(y.saturating_sub(1))?;
    let row1 = src.row(y)?;
    let row2 = src.row((y + 1).min(height.saturating_sub(1)))?;
    let a = row0
        .data()
        .get(..width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "bilateral source row is shorter than visible width",
        })?;
    let b = row1
        .data()
        .get(..width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "bilateral source row is shorter than visible width",
        })?;
    let c = row2
        .data()
        .get(..width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "bilateral source row is shorter than visible width",
        })?;
    let weights = bilateral_3x3_weights(config, fixed_weights);
    bilateral_3x3_fixed_output_row(config, [a, b, c], weights, fixed_weights, dst_row)
}

fn bilateral_3x3_clamp_cached_independent_row(
    config: BilateralConfig,
    src: &LumaRows<'_>,
    fixed_weights: &[u32],
    scratch: &mut BilateralDerived3x3Scratch,
    y: usize,
    dst_row: &mut [u8],
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    let slot0 = ensure_bilateral_luma_ring_row(
        src,
        width,
        y.saturating_sub(1),
        &mut scratch.luma_ring,
        &mut scratch.luma_tags,
    )?;
    let slot1 = ensure_bilateral_luma_ring_row(
        src,
        width,
        y,
        &mut scratch.luma_ring,
        &mut scratch.luma_tags,
    )?;
    let slot2 = ensure_bilateral_luma_ring_row(
        src,
        width,
        (y + 1).min(height.saturating_sub(1)),
        &mut scratch.luma_ring,
        &mut scratch.luma_tags,
    )?;
    let a = &scratch.luma_ring[slot0 * width..(slot0 + 1) * width];
    let b = &scratch.luma_ring[slot1 * width..(slot1 + 1) * width];
    let c = &scratch.luma_ring[slot2 * width..(slot2 + 1) * width];
    let weights = bilateral_3x3_weights(config, fixed_weights);
    bilateral_3x3_fixed_output_row(config, [a, b, c], weights, fixed_weights, dst_row)
}

// Clippy's lazy-evaluation lint assumes building the error is free, but
// EidosError has drop glue: built eagerly, every call drops it again.
#[allow(clippy::unnecessary_lazy_evaluations)]
fn bilateral_3x3_fixed_output_row(
    config: BilateralConfig,
    [a, b, c]: [&[u8]; 3],
    weights: Bilateral3x3Weights<'_>,
    fixed_weights: &[u32],
    dst_row: &mut [u8],
) -> EidosResult<()> {
    let width = b.len();
    let dst = dst_row
        .get_mut(..width)
        .ok_or_else(|| EidosError::InvalidFrameDescriptor {
            reason: "bilateral destination row is shorter than visible width",
        })?;
    if width == 0 {
        return Ok(());
    }
    for x in [0, width - 1] {
        dst[x] = match weights.corner {
            None => {
                bilateral_3x3_fixed_disc_clamp_edge(a, b, c, x, width, weights.side, weights.center)
            }
            Some(_) => bilateral_3x3_fixed_clamp_edge(config, a, b, c, x, width, fixed_weights),
        };
    }
    bilateral_3x3_interior_row([a, b, c], dst, weights);
    Ok(())
}

/// The fixed-point weight tables of a radius-1 clamp configuration, from
/// the shared common-disc table or the prepared `fixed_weights`.
fn bilateral_3x3_weights(
    config: BilateralConfig,
    fixed_weights: &[u32],
) -> Bilateral3x3Weights<'_> {
    let table = |start: usize| -> &[u32; 256] {
        fixed_weights[start..start + 256]
            .try_into()
            .expect("256-entry bilateral weight table")
    };
    if config.spatial_support == BilateralSpatialSupport::Disc {
        match common_bilateral_disc_fixed_weights(config) {
            Some(common) => Bilateral3x3Weights {
                corner: None,
                side: common[..256]
                    .try_into()
                    .expect("256-entry bilateral weight table"),
                center: common[256],
            },
            None => Bilateral3x3Weights {
                corner: None,
                side: table(0),
                center: fixed_weights[256],
            },
        }
    } else {
        Bilateral3x3Weights {
            corner: Some(table(0)),
            side: table(256),
            center: fixed_weights[2 * 256],
        }
    }
}

/// Whether the fixed-point interior runs on the vector layer. 32-lane AVX2
/// measured twice as fast as the scalar rows and 16-lane `wide` 10% slower:
/// the per-lane weight gather dominates narrow registers, so x86 without
/// AVX2 and `wide` keep the scalar rows. NEON (16 lanes, but a slower scalar
/// divide) takes the vector route pending a CM5 measurement.
fn bilateral_vector_route() -> bool {
    use eidos_core::sync::OnceLock;
    static ROUTE: OnceLock<bool> = OnceLock::new();
    *ROUTE.get_or_init(|| {
        cfg!(all(
            feature = "neon",
            any(
                target_arch = "aarch64",
                all(target_arch = "arm", target_os = "linux")
            )
        )) || (cfg!(all(
            feature = "x86",
            any(target_arch = "x86", target_arch = "x86_64")
        )) && crate::lanes::dispatched_lanes().0 >= 32)
    })
}

/// Writes columns `1..width - 1` of one row and notes the backend of each
/// pixel (the two clamped border columns are scalar).
fn bilateral_3x3_interior_row(rows: [&[u8]; 3], dst: &mut [u8], weights: Bilateral3x3Weights<'_>) {
    let width = dst.len();
    if bilateral_vector_route() {
        let (vector, backend) = bilateral_3x3_interior_row_vector(rows, dst, weights);
        crate::backend::note_vector_row(backend, width, vector);
        return;
    }
    let [a, b, c] = rows;
    match weights.corner {
        None => {
            ScalarBilateral3x3::disc_interior_row(a, b, c, dst, weights.side, weights.center);
        }
        Some(corner) => ScalarBilateral3x3::square_interior_row(
            a,
            b,
            c,
            dst,
            corner,
            weights.side,
            weights.center,
        ),
    }
    eidos_frame::backend_tally::note(CvBackendKind::ScalarSpecialized, width);
}

pub(crate) fn bilateral_rows(
    config: BilateralConfig,
    src: &LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    spatial_weights: &mut Vec<f32>,
    range_weights: &mut Vec<f32>,
    fixed_weights: &mut Vec<u32>,
    luma_ring: &mut Vec<u8>,
    luma_tags: &mut Vec<usize>,
    timings: &mut BilateralStageTimings,
) -> EidosResult<()> {
    if config.radius == 1 && config.border == BorderMode::Clamp {
        return bilateral_rows_3x3_clamp(
            config,
            src,
            dst,
            range_weights,
            fixed_weights,
            luma_ring,
            luma_tags,
            timings,
        );
    }
    let radius = config.radius as i32;
    let width = src.width();
    let height = src.len();
    let spatial_denom = 2.0 * config.spatial_sigma * config.spatial_sigma;
    let range_denom = 2.0 * config.range_sigma * config.range_sigma;
    let diameter = config.radius.saturating_mul(2).saturating_add(1) as usize;
    let stage = timings.start();
    spatial_weights.resize(diameter.saturating_mul(diameter), 0.0);
    for ky in 0..diameter {
        for kx in 0..diameter {
            let dx = kx as i32 - radius;
            let dy = ky as i32 - radius;
            spatial_weights[ky * diameter + kx] =
                (-((dx * dx + dy * dy) as f32) / spatial_denom).exp();
        }
    }
    range_weights.resize(256, 0.0);
    for (dr, weight) in range_weights.iter_mut().enumerate() {
        let dr = dr as f32;
        *weight = (-(dr * dr) / range_denom).exp();
    }
    timings.add_weight_prep(stage);
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            let stage = timings.start();
            let center = match sample_luma(config.border, src, width, height, x as i32, y as i32) {
                Ok(value) => value,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            timings.add_neighborhood_load(stage);
            let stage = timings.start();
            let mut weighted = 0.0f32;
            let mut weights = 0.0f32;
            for yy in y as i32 - radius..=y as i32 + radius {
                for xx in x as i32 - radius..=x as i32 + radius {
                    let dx_i = xx - x as i32;
                    let dy_i = yy - y as i32;
                    if config.spatial_support == BilateralSpatialSupport::Disc
                        && dx_i * dx_i + dy_i * dy_i > radius * radius
                    {
                        continue;
                    }
                    let sample = match sample_luma(config.border, src, width, height, xx, yy) {
                        Ok(value) => value,
                        Err(err) => {
                            result = Err(err);
                            return;
                        }
                    };
                    let spatial_index =
                        ((dy_i + radius) as usize) * diameter + (dx_i + radius) as usize;
                    let dr = sample.abs_diff(center) as usize;
                    let weight = spatial_weights[spatial_index] * range_weights[dr];
                    weighted += sample as f32 * weight;
                    weights += weight;
                }
            }
            *dst = (weighted / weights.max(f32::EPSILON))
                .round()
                .clamp(0.0, 255.0) as u8;
            timings.add_accumulation(stage);
        }
    });
    result
}

pub(crate) fn bilateral_rows_3x3_clamp(
    config: BilateralConfig,
    src: &LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    range_weights: &mut Vec<f32>,
    fixed_weights: &mut Vec<u32>,
    luma_ring: &mut Vec<u8>,
    luma_tags: &mut Vec<usize>,
    timings: &mut BilateralStageTimings,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    if matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
        return bilateral_rows_3x3_clamp_native(config, src, dst, fixed_weights, timings);
    }
    if matches!(
        src.kind(),
        LumaSourceKind::Yuyv | LumaSourceKind::Uyvy | LumaSourceKind::PackedColor(_)
    ) {
        return bilateral_rows_3x3_clamp_cached_luma(
            config,
            src,
            dst,
            fixed_weights,
            luma_ring,
            luma_tags,
            timings,
        );
    }
    let spatial_denom = 2.0 * config.spatial_sigma * config.spatial_sigma;
    let range_denom = 2.0 * config.range_sigma * config.range_sigma;
    let stage = timings.start();
    let corner_weight = (-(2.0f32) / spatial_denom).exp();
    let side_weight = (-(1.0f32) / spatial_denom).exp();
    let spatial = [
        corner_weight,
        side_weight,
        corner_weight,
        side_weight,
        1.0,
        side_weight,
        corner_weight,
        side_weight,
        corner_weight,
    ];
    range_weights.resize(256, 0.0);
    for (dr, weight) in range_weights.iter_mut().enumerate() {
        let dr = dr as f32;
        *weight = (-(dr * dr) / range_denom).exp();
    }
    timings.add_weight_prep(stage);
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y0 = y.saturating_sub(1);
        let y1 = y;
        let y2 = (y + 1).min(height.saturating_sub(1));
        let stage = timings.start();
        let row0 = match src.row(y0) {
            Ok(row) => row,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let row1 = match src.row(y1) {
            Ok(row) => row,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let row2 = match src.row(y2) {
            Ok(row) => row,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        timings.add_neighborhood_load(stage);
        let stage = timings.start();
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            let x0 = x.saturating_sub(1);
            let x1 = x;
            let x2 = (x + 1).min(width.saturating_sub(1));
            let window = match luma_3x3(row0, row1, row2, x0, x1, x2) {
                Ok(window) => window,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            let center = window[4];
            let mut weighted = 0.0f32;
            let mut weights = 0.0f32;
            for (sample, spatial_weight) in window.into_iter().zip(spatial) {
                let weight = spatial_weight * range_weights[sample.abs_diff(center) as usize];
                weighted += sample as f32 * weight;
                weights += weight;
            }
            *dst = (weighted / weights.max(f32::EPSILON))
                .round()
                .clamp(0.0, 255.0) as u8;
        }
        timings.add_accumulation(stage);
    });
    result
}

pub(crate) fn bilateral_rows_3x3_clamp_cached_luma(
    config: BilateralConfig,
    src: &LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    fixed_weights: &mut Vec<u32>,
    luma_ring: &mut Vec<u8>,
    luma_tags: &mut Vec<usize>,
    timings: &mut BilateralStageTimings,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    luma_ring.resize(width.saturating_mul(3), 0);
    luma_tags.clear();
    luma_tags.resize(3, usize::MAX);
    let stage = timings.start();
    let common_disc_weights = common_bilateral_disc_fixed_weights(config);
    if common_disc_weights.is_none() && config.spatial_support == BilateralSpatialSupport::Disc {
        prepare_bilateral_disc_fixed_weights(config, fixed_weights);
    } else if config.spatial_support == BilateralSpatialSupport::Square {
        prepare_bilateral_fixed_weights(config, fixed_weights);
    }
    timings.add_weight_prep(stage);
    let fixed_weights: &[u32] = fixed_weights;
    let weights = bilateral_3x3_weights(config, fixed_weights);

    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y0 = y.saturating_sub(1);
        let y1 = y;
        let y2 = (y + 1).min(height.saturating_sub(1));
        let stage = timings.start();
        let slot0 = match ensure_bilateral_luma_ring_row(src, width, y0, luma_ring, luma_tags) {
            Ok(slot) => slot,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let slot1 = match ensure_bilateral_luma_ring_row(src, width, y1, luma_ring, luma_tags) {
            Ok(slot) => slot,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let slot2 = match ensure_bilateral_luma_ring_row(src, width, y2, luma_ring, luma_tags) {
            Ok(slot) => slot,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        timings.add_neighborhood_load(stage);
        let a = &luma_ring[slot0 * width..(slot0 + 1) * width];
        let b = &luma_ring[slot1 * width..(slot1 + 1) * width];
        let c = &luma_ring[slot2 * width..(slot2 + 1) * width];
        let stage = timings.start();
        if let Err(err) = bilateral_3x3_fixed_output_row(
            config,
            [a, b, c],
            weights,
            fixed_weights,
            dst_row.data(),
        ) {
            result = Err(err);
            return;
        }
        timings.add_accumulation(stage);
    });
    result
}

pub(crate) fn bilateral_rows_3x3_clamp_native(
    config: BilateralConfig,
    src: &LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    fixed_weights: &mut Vec<u32>,
    timings: &mut BilateralStageTimings,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    let stage = timings.start();
    let common_disc_weights = common_bilateral_disc_fixed_weights(config);
    if common_disc_weights.is_none() && config.spatial_support == BilateralSpatialSupport::Disc {
        prepare_bilateral_disc_fixed_weights(config, fixed_weights);
    } else if config.spatial_support == BilateralSpatialSupport::Square {
        prepare_bilateral_fixed_weights(config, fixed_weights);
    }
    timings.add_weight_prep(stage);
    let fixed_weights: &[u32] = fixed_weights;
    let weights = bilateral_3x3_weights(config, fixed_weights);
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y0 = y.saturating_sub(1);
        let y1 = y;
        let y2 = (y + 1).min(height.saturating_sub(1));
        let stage = timings.start();
        let Ok(row0) = src.row(y0) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "bilateral source row is outside frame data",
            });
            return;
        };
        let Ok(row1) = src.row(y1) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "bilateral source row is outside frame data",
            });
            return;
        };
        let Ok(row2) = src.row(y2) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "bilateral source row is outside frame data",
            });
            return;
        };
        timings.add_neighborhood_load(stage);
        let Some(a) = row0.data().get(..width) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "bilateral source row is shorter than visible width",
            });
            return;
        };
        let Some(b) = row1.data().get(..width) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "bilateral source row is shorter than visible width",
            });
            return;
        };
        let Some(c) = row2.data().get(..width) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "bilateral source row is shorter than visible width",
            });
            return;
        };
        let stage = timings.start();
        if let Err(err) = bilateral_3x3_fixed_output_row(
            config,
            [a, b, c],
            weights,
            fixed_weights,
            dst_row.data(),
        ) {
            result = Err(err);
            return;
        }
        timings.add_accumulation(stage);
    });
    result
}

pub(crate) fn prepare_bilateral_disc_fixed_weights(
    config: BilateralConfig,
    fixed_weights: &mut Vec<u32>,
) {
    const WEIGHT_SCALE: f32 = 1_048_576.0;
    const WEIGHT_COUNT: usize = 257;
    if fixed_weights.len() == WEIGHT_COUNT {
        return;
    }
    let spatial_denom = 2.0 * config.spatial_sigma * config.spatial_sigma;
    let range_denom = 2.0 * config.range_sigma * config.range_sigma;
    let side_spatial = (-(1.0f32) / spatial_denom).exp();
    fixed_weights.resize(WEIGHT_COUNT, 0);
    for (dr, weight_slot) in fixed_weights.iter_mut().enumerate().take(256) {
        let diff = dr as f32;
        let weight = side_spatial * (-(diff * diff) / range_denom).exp();
        *weight_slot = (weight * WEIGHT_SCALE).round().max(1.0) as u32;
    }
    fixed_weights[256] = WEIGHT_SCALE as u32;
}

pub(crate) fn common_bilateral_disc_fixed_weights(
    config: BilateralConfig,
) -> Option<&'static [u32; 257]> {
    use eidos_core::sync::OnceLock;
    if config.radius != 1
        || config.spatial_support != BilateralSpatialSupport::Disc
        || config.spatial_sigma.to_bits() != 1.5f32.to_bits()
        || config.range_sigma.to_bits() != 16.0f32.to_bits()
    {
        return None;
    }
    static WEIGHTS: OnceLock<[u32; 257]> = OnceLock::new();
    Some(WEIGHTS.get_or_init(|| {
        let mut weights = Vec::new();
        prepare_bilateral_disc_fixed_weights(config, &mut weights);
        let mut fixed = [0u32; 257];
        fixed.copy_from_slice(&weights);
        fixed
    }))
}

pub(crate) fn prepare_bilateral_fixed_weights(
    config: BilateralConfig,
    fixed_weights: &mut Vec<u32>,
) {
    const WEIGHT_SCALE: f32 = 1_048_576.0;
    const WEIGHT_CLASSES: usize = 3;
    const WEIGHT_COUNT: usize = WEIGHT_CLASSES * 256;
    if fixed_weights.len() == WEIGHT_COUNT {
        return;
    }
    let spatial_denom = 2.0 * config.spatial_sigma * config.spatial_sigma;
    let range_denom = 2.0 * config.range_sigma * config.range_sigma;
    let spatial = [
        (-(2.0f32) / spatial_denom).exp(),
        (-(1.0f32) / spatial_denom).exp(),
        1.0,
    ];
    fixed_weights.resize(WEIGHT_COUNT, 0);
    for (position, spatial_weight) in spatial.into_iter().enumerate() {
        for dr in 0..=255usize {
            let diff = dr as f32;
            let weight = spatial_weight * (-(diff * diff) / range_denom).exp();
            fixed_weights[position * 256 + dr] = (weight * WEIGHT_SCALE).round().max(1.0) as u32;
        }
    }
}

pub(crate) fn ensure_bilateral_luma_ring_row(
    src: &LumaRows<'_>,
    width: usize,
    y: usize,
    luma_ring: &mut [u8],
    luma_tags: &mut [usize],
) -> EidosResult<usize> {
    let slot = y % luma_tags.len();
    if luma_tags[slot] == y {
        return Ok(slot);
    }
    let row = src.row(y)?;
    let out = &mut luma_ring[slot * width..(slot + 1) * width];
    match row.kind() {
        LumaSourceKind::Yuyv => {
            eidos_frame::luma_strided_row(2, width, row.data(), out);
        }
        LumaSourceKind::Uyvy => {
            row.copy_luma_to(out)?;
        }
        LumaSourceKind::PackedColor(channels) => {
            eidos_frame::packed_luma_row(channels, width, row.data(), out);
        }
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            out.copy_from_slice(&row.data()[..width]);
        }
    }
    luma_tags[slot] = y;
    Ok(slot)
}

#[inline(always)]
pub(crate) fn bilateral_3x3_fixed_clamp_edge(
    config: BilateralConfig,
    a: &[u8],
    b: &[u8],
    c: &[u8],
    x: usize,
    width: usize,
    weights: &[u32],
) -> u8 {
    let x0 = x.saturating_sub(1);
    let x1 = x;
    let x2 = (x + 1).min(width.saturating_sub(1));
    if config.spatial_support == BilateralSpatialSupport::Disc {
        return bilateral_3x3_fixed_disc_samples(
            [a[x1], b[x0], b[x1], b[x2], c[x1]],
            b[x1],
            weights,
        );
    }
    bilateral_3x3_fixed_samples(
        [
            a[x0], a[x1], a[x2], b[x0], b[x1], b[x2], c[x0], c[x1], c[x2],
        ],
        b[x1],
        weights,
    )
}

#[inline(always)]
pub(crate) fn bilateral_3x3_fixed_disc_clamp_edge(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    x: usize,
    width: usize,
    side_weights: &[u32],
    center_weight: u32,
) -> u8 {
    let x0 = x.saturating_sub(1);
    let x1 = x;
    let x2 = (x + 1).min(width.saturating_sub(1));
    let center = b[x1];
    let mut weighted = u32::from(center) * center_weight;
    let mut weight_sum = center_weight;
    let sample = a[x1];
    let weight = side_weights[sample.abs_diff(center) as usize];
    weighted += u32::from(sample) * weight;
    weight_sum += weight;
    let sample = b[x0];
    let weight = side_weights[sample.abs_diff(center) as usize];
    weighted += u32::from(sample) * weight;
    weight_sum += weight;
    let sample = b[x2];
    let weight = side_weights[sample.abs_diff(center) as usize];
    weighted += u32::from(sample) * weight;
    weight_sum += weight;
    let sample = c[x1];
    let weight = side_weights[sample.abs_diff(center) as usize];
    weighted += u32::from(sample) * weight;
    weight_sum += weight;
    ((weighted + weight_sum / 2) / weight_sum) as u8
}

#[inline(always)]
pub(crate) fn bilateral_3x3_fixed_samples(samples: [u8; 9], center: u8, weights: &[u32]) -> u8 {
    let center_weight = weights[2 * 256];
    let mut weighted = u32::from(center) * center_weight;
    let mut weight_sum = center_weight;
    for (position, sample) in samples.into_iter().enumerate() {
        if position == 4 {
            continue;
        }
        accumulate_bilateral_sample(
            sample,
            center,
            position,
            weights,
            &mut weighted,
            &mut weight_sum,
        );
    }
    ((weighted + weight_sum / 2) / weight_sum) as u8
}

#[inline(always)]
pub(crate) fn bilateral_3x3_fixed_disc_samples(
    samples: [u8; 5],
    center: u8,
    weights: &[u32],
) -> u8 {
    let side_weights = &weights[256..512];
    let center_weight = weights[2 * 256];
    let mut weighted = u32::from(center) * center_weight;
    let mut weight_sum = center_weight;
    for (position, sample) in samples.into_iter().enumerate() {
        if position == 2 {
            continue;
        }
        let weight = side_weights[sample.abs_diff(center) as usize];
        weighted += u32::from(sample) * weight;
        weight_sum += weight;
    }
    ((weighted + weight_sum / 2) / weight_sum) as u8
}

#[inline(always)]
pub(crate) fn accumulate_bilateral_sample(
    sample: u8,
    center: u8,
    position: usize,
    weights: &[u32],
    weighted: &mut u32,
    weight_sum: &mut u32,
) {
    let weight = weights[bilateral_weight_index(position, sample.abs_diff(center) as usize)];
    *weighted += u32::from(sample) * weight;
    *weight_sum += weight;
}

#[inline(always)]
pub(crate) fn bilateral_weight_index(position: usize, diff: usize) -> usize {
    const POSITION_TO_WEIGHT_CLASS: [usize; 9] = [0, 1, 0, 1, 2, 1, 0, 1, 0];
    POSITION_TO_WEIGHT_CLASS[position] * 256 + diff
}

impl crate::scratch_pool::Reusable for BilateralDerived3x3Scratch {
    type Shape = usize;

    fn build(width: usize) -> Self {
        Self::new(width)
    }

    fn reset(&mut self, width: usize) -> bool {
        crate::scratch_pool::refill(&mut self.luma_tags, 3, usize::MAX)
            && crate::scratch_pool::fits(&self.luma_ring, width.saturating_mul(3))
    }
}
