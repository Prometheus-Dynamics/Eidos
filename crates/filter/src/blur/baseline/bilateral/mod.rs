pub(crate) use super::*;
use crate::blur::bilateral_backend::{Bilateral3x3Backend, ScalarBilateral3x3};
pub(crate) fn bilateral_rows(
    config: BilateralConfig,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    spatial_weights: &mut Vec<f32>,
    range_weights: &mut Vec<f32>,
    fixed_weights: &mut Vec<u32>,
    luma_ring: &mut Vec<u8>,
    luma_tags: &mut Vec<usize>,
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
        );
    }
    let radius = config.radius as i32;
    let width = src.width();
    let height = src.len();
    let spatial_denom = 2.0 * config.spatial_sigma * config.spatial_sigma;
    let range_denom = 2.0 * config.range_sigma * config.range_sigma;
    let diameter = config.radius.saturating_mul(2).saturating_add(1) as usize;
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
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            let center = match sample_luma(config.border, src, width, height, x as i32, y as i32) {
                Ok(value) => value,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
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
        }
    });
    result
}

pub(crate) fn bilateral_rows_3x3_clamp(
    config: BilateralConfig,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    range_weights: &mut Vec<f32>,
    fixed_weights: &mut Vec<u32>,
    luma_ring: &mut Vec<u8>,
    luma_tags: &mut Vec<usize>,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    if matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
        return bilateral_rows_3x3_clamp_native(config, src, dst, fixed_weights);
    }
    if matches!(
        src.kind(),
        LumaSourceKind::Yuyv | LumaSourceKind::PackedColor(_)
    ) {
        return bilateral_rows_3x3_clamp_cached_luma(
            config,
            src,
            dst,
            fixed_weights,
            luma_ring,
            luma_tags,
        );
    }
    let spatial_denom = 2.0 * config.spatial_sigma * config.spatial_sigma;
    let range_denom = 2.0 * config.range_sigma * config.range_sigma;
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
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y0 = y.saturating_sub(1);
        let y1 = y;
        let y2 = (y + 1).min(height.saturating_sub(1));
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
    });
    result
}

pub(crate) fn bilateral_rows_3x3_clamp_cached_luma(
    config: BilateralConfig,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    fixed_weights: &mut Vec<u32>,
    luma_ring: &mut Vec<u8>,
    luma_tags: &mut Vec<usize>,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    luma_ring.resize(width.saturating_mul(3), 0);
    luma_tags.clear();
    luma_tags.resize(3, usize::MAX);
    let common_fixed_weights = common_bilateral_fixed_weights(config);
    if common_fixed_weights.is_none() && config.spatial_support == BilateralSpatialSupport::Disc {
        prepare_bilateral_disc_fixed_weights(config, fixed_weights);
    } else if common_fixed_weights.is_none() {
        prepare_bilateral_fixed_weights(config, fixed_weights);
    }

    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y0 = y.saturating_sub(1);
        let y1 = y;
        let y2 = (y + 1).min(height.saturating_sub(1));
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
        let a = &luma_ring[slot0 * width..(slot0 + 1) * width];
        let b = &luma_ring[slot1 * width..(slot1 + 1) * width];
        let c = &luma_ring[slot2 * width..(slot2 + 1) * width];
        let dst_data = dst_row.data();
        if width == 0 {
            return;
        }
        if config.spatial_support == BilateralSpatialSupport::Disc {
            let (side_weights, center_weight) = if let Some(common_weights) = common_fixed_weights {
                (&common_weights[256..512], common_weights[2 * 256])
            } else {
                (&fixed_weights[0..256], fixed_weights[256])
            };
            dst_data[0] =
                bilateral_3x3_fixed_disc_clamp_edge(a, b, c, 0, width, side_weights, center_weight);
            if let Some(side_weighted_samples) = common_bilateral_disc_weighted_sample_table(config)
            {
                let tables = crate::blur::bilateral_backend::BilateralWeightedSampleTables {
                    side_weights,
                    side_weighted_samples,
                };
                for x in 1..width.saturating_sub(1) {
                    dst_data[x] = ScalarBilateral3x3::disc_interior_with_tables(
                        a,
                        b,
                        c,
                        x,
                        tables,
                        center_weight,
                    );
                }
            } else {
                for x in 1..width.saturating_sub(1) {
                    dst_data[x] =
                        ScalarBilateral3x3::disc_interior(a, b, c, x, side_weights, center_weight);
                }
            }
            if width > 1 {
                let x = width - 1;
                dst_data[x] = bilateral_3x3_fixed_disc_clamp_edge(
                    a,
                    b,
                    c,
                    x,
                    width,
                    side_weights,
                    center_weight,
                );
            }
        } else {
            dst_data[0] = bilateral_3x3_fixed_clamp_edge(config, a, b, c, 0, width, fixed_weights);
            let corner_weights = &fixed_weights[0..256];
            let side_weights = &fixed_weights[256..512];
            let center_weight = fixed_weights[2 * 256];
            for x in 1..width.saturating_sub(1) {
                dst_data[x] = ScalarBilateral3x3::square_interior(
                    a,
                    b,
                    c,
                    x,
                    corner_weights,
                    side_weights,
                    center_weight,
                );
            }
            if width > 1 {
                let x = width - 1;
                dst_data[x] =
                    bilateral_3x3_fixed_clamp_edge(config, a, b, c, x, width, fixed_weights);
            }
        }
    });
    result
}

pub(crate) fn bilateral_rows_3x3_clamp_native(
    config: BilateralConfig,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    fixed_weights: &mut Vec<u32>,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    let fixed_weights = if let Some(weights) = common_bilateral_fixed_weights(config) {
        &weights[..]
    } else {
        prepare_bilateral_fixed_weights(config, fixed_weights);
        &fixed_weights[..]
    };
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y0 = y.saturating_sub(1);
        let y1 = y;
        let y2 = (y + 1).min(height.saturating_sub(1));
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
        let a = row0.data();
        let b = row1.data();
        let c = row2.data();
        let dst_data = dst_row.data();
        if width == 0 {
            return;
        }
        dst_data[0] = bilateral_3x3_fixed_clamp_edge(config, a, b, c, 0, width, fixed_weights);
        let corner_weights = &fixed_weights[0..256];
        let side_weights = &fixed_weights[256..512];
        let center_weight = fixed_weights[2 * 256];
        if config.spatial_support == BilateralSpatialSupport::Disc {
            if let Some(side_weighted_samples) = common_bilateral_disc_weighted_sample_table(config)
            {
                let tables = crate::blur::bilateral_backend::BilateralWeightedSampleTables {
                    side_weights,
                    side_weighted_samples,
                };
                for x in 1..width.saturating_sub(1) {
                    dst_data[x] = ScalarBilateral3x3::disc_interior_with_tables(
                        a,
                        b,
                        c,
                        x,
                        tables,
                        center_weight,
                    );
                }
            } else {
                for x in 1..width.saturating_sub(1) {
                    dst_data[x] =
                        ScalarBilateral3x3::disc_interior(a, b, c, x, side_weights, center_weight);
                }
            }
        } else {
            for x in 1..width.saturating_sub(1) {
                dst_data[x] = ScalarBilateral3x3::square_interior(
                    a,
                    b,
                    c,
                    x,
                    corner_weights,
                    side_weights,
                    center_weight,
                );
            }
        }
        if width > 1 {
            let x = width - 1;
            dst_data[x] = bilateral_3x3_fixed_clamp_edge(config, a, b, c, x, width, fixed_weights);
        }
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
    for dr in 0..=255usize {
        let diff = dr as f32;
        let weight = side_spatial * (-(diff * diff) / range_denom).exp();
        fixed_weights[dr] = (weight * WEIGHT_SCALE).round().max(1.0) as u32;
    }
    fixed_weights[256] = WEIGHT_SCALE as u32;
}

pub(crate) fn common_bilateral_disc_weighted_sample_table(
    config: BilateralConfig,
) -> Option<&'static [u32]> {
    use std::sync::OnceLock;
    if config.radius != 1
        || config.spatial_support != BilateralSpatialSupport::Disc
        || config.spatial_sigma.to_bits() != 1.5f32.to_bits()
        || config.range_sigma.to_bits() != 16.0f32.to_bits()
    {
        return None;
    }
    static TABLE: OnceLock<Box<[u32; 256 * 256]>> = OnceLock::new();
    let table = TABLE.get_or_init(|| {
        let mut weights = Vec::new();
        prepare_bilateral_disc_fixed_weights(config, &mut weights);
        let side_weights = &weights[0..256];
        let mut table = Box::new([0u32; 256 * 256]);
        for center in 0..256usize {
            for sample in 0..256usize {
                let diff = sample.abs_diff(center);
                table[(center << 8) | sample] = sample as u32 * side_weights[diff];
            }
        }
        table
    });
    Some(&table[..])
}

pub(crate) fn common_bilateral_fixed_weights(
    config: BilateralConfig,
) -> Option<&'static [u32; 768]> {
    use std::sync::OnceLock;
    if config.radius != 1
        || config.spatial_support != BilateralSpatialSupport::Disc
        || config.spatial_sigma.to_bits() != 1.5f32.to_bits()
        || config.range_sigma.to_bits() != 16.0f32.to_bits()
    {
        return None;
    }
    static WEIGHTS: OnceLock<[u32; 768]> = OnceLock::new();
    Some(WEIGHTS.get_or_init(|| {
        let mut weights = Vec::new();
        prepare_bilateral_fixed_weights(config, &mut weights);
        let mut fixed = [0u32; 768];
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
    src: LumaRows<'_>,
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
            for (dst, pixel) in out.iter_mut().zip(row.data().chunks_exact(2)) {
                *dst = pixel[0];
            }
        }
        LumaSourceKind::PackedColor(channels) => {
            let bpp = channels.bytes_per_pixel();
            let offsets = packed_rgb_offsets(channels);
            for (dst, pixel) in out.iter_mut().zip(row.data().chunks_exact(bpp)) {
                *dst = packed_luma_fast(pixel, offsets);
            }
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
