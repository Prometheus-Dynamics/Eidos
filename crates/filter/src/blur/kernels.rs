use super::*;
pub(super) fn blur_rows(
    config: BlurConfig,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    vertical_sums: &mut Vec<u32>,
    horizontal_sums: &mut Vec<u32>,
) -> EidosResult<()> {
    if config.radius == 1 && config.border == BorderMode::Clamp {
        return blur_rows_3x3_clamp(src, dst, vertical_sums, horizontal_sums);
    }
    let radius = config.radius as i32;
    let width = src.width();
    let height = src.len();
    let diameter = config.radius.saturating_mul(2).saturating_add(1);
    let area = diameter.saturating_mul(diameter).max(1);
    let ring_rows = diameter as usize;
    vertical_sums.resize(width, 0);
    horizontal_sums.resize(width.saturating_mul(ring_rows), 0);
    vertical_sums.fill(0);
    for yy in -radius..=radius {
        add_horizontal_sum_row(
            config.border,
            src,
            width,
            height,
            yy,
            radius,
            diameter,
            ring_rows,
            horizontal_sums,
            vertical_sums,
        )?;
    }
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            *dst = ((vertical_sums[x] + area / 2) / area).min(255) as u8;
        }
        if y + 1 < height {
            if let Err(err) = subtract_horizontal_sum_row(
                width,
                y as i32 - radius,
                radius,
                ring_rows,
                horizontal_sums,
                vertical_sums,
            )
            .and_then(|()| {
                add_horizontal_sum_row(
                    config.border,
                    src,
                    width,
                    height,
                    y as i32 + radius + 1,
                    radius,
                    diameter,
                    ring_rows,
                    horizontal_sums,
                    vertical_sums,
                )
            }) {
                result = Err(err);
            }
        }
    });
    result
}

fn blur_rows_3x3_clamp(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    vertical_sums: &mut Vec<u32>,
    horizontal_sums: &mut Vec<u32>,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    if width == 0 || height == 0 {
        return Ok(());
    }
    vertical_sums.resize(width, 0);
    horizontal_sums.resize(width.saturating_mul(3), 0);
    vertical_sums.fill(0);

    for logical_y in -1..=1 {
        let slot = horizontal_ring_slot(logical_y, 1, 3)?;
        let row_sums = scratch_row_mut(horizontal_sums, width, slot)?;
        horizontal_box_sums_3_clamp(src, width, clamp_row(logical_y, height), row_sums)?;
        for (sum, row_sum) in vertical_sums.iter_mut().zip(row_sums.iter()) {
            *sum += *row_sum;
        }
    }

    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            *dst = ((vertical_sums[x] + 4) / 9) as u8;
        }
        if y + 1 >= height {
            return;
        }

        let logical_old_y = y as i32 - 1;
        let logical_new_y = y as i32 + 2;
        let slot = match horizontal_ring_slot(logical_old_y, 1, 3) {
            Ok(slot) => slot,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        {
            let row_sums = match scratch_row(horizontal_sums, width, slot) {
                Ok(row) => row,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            for (sum, row_sum) in vertical_sums.iter_mut().zip(row_sums.iter()) {
                *sum -= *row_sum;
            }
        }
        {
            let row_sums = match scratch_row_mut(horizontal_sums, width, slot) {
                Ok(row) => row,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            if let Err(err) =
                horizontal_box_sums_3_clamp(src, width, clamp_row(logical_new_y, height), row_sums)
            {
                result = Err(err);
                return;
            }
            for (sum, row_sum) in vertical_sums.iter_mut().zip(row_sums.iter()) {
                *sum += *row_sum;
            }
        }
    });
    result
}

fn clamp_row(y: i32, height: usize) -> usize {
    y.clamp(0, height.saturating_sub(1) as i32) as usize
}

fn scratch_row(horizontal_sums: &[u32], width: usize, slot: usize) -> EidosResult<&[u32]> {
    let start = slot
        .checked_mul(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur scratch row offset overflowed",
        })?;
    let end = start
        .checked_add(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur scratch row end overflowed",
        })?;
    horizontal_sums
        .get(start..end)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur scratch row is outside buffer",
        })
}

fn scratch_row_mut(
    horizontal_sums: &mut [u32],
    width: usize,
    slot: usize,
) -> EidosResult<&mut [u32]> {
    let start = slot
        .checked_mul(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur scratch row offset overflowed",
        })?;
    let end = start
        .checked_add(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur scratch row end overflowed",
        })?;
    horizontal_sums
        .get_mut(start..end)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur scratch row is outside buffer",
        })
}

fn horizontal_sum_row_into(
    border: BorderMode,
    src: LumaRows<'_>,
    width: usize,
    height: usize,
    y: i32,
    radius: i32,
    diameter: u32,
    out: &mut [u32],
) -> EidosResult<()> {
    if y >= 0 && y < height as i32 {
        return horizontal_box_sums(border, src, width, height, y, radius, out);
    }
    match border {
        BorderMode::Constant(value) => {
            out.fill(u32::from(value).saturating_mul(diameter));
            Ok(())
        }
        BorderMode::Transparent => {
            out.fill(0);
            Ok(())
        }
        BorderMode::Skip => Err(EidosError::InvalidFrameDescriptor {
            reason: "sample skipped by border policy",
        }),
        BorderMode::Clamp | BorderMode::Mirror | BorderMode::Repeat | BorderMode::Reflect101 => {
            let Some((_, mapped_y)) = border_coord(border, 1, height, 0, y) else {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "source frame has no sampleable rows",
                });
            };
            horizontal_box_sums(border, src, width, height, mapped_y as i32, radius, out)
        }
    }
}

fn add_horizontal_sum_row(
    border: BorderMode,
    src: LumaRows<'_>,
    width: usize,
    height: usize,
    y: i32,
    radius: i32,
    diameter: u32,
    ring_rows: usize,
    horizontal_sums: &mut [u32],
    vertical_sums: &mut [u32],
) -> EidosResult<()> {
    {
        let row = horizontal_ring_row_mut(horizontal_sums, width, y, radius, ring_rows)?;
        horizontal_sum_row_into(border, src, width, height, y, radius, diameter, row)?;
    }
    let row = horizontal_ring_row(horizontal_sums, width, y, radius, ring_rows)?;
    for (sum, row_sum) in vertical_sums.iter_mut().zip(row.iter()) {
        *sum = sum.saturating_add(*row_sum);
    }
    Ok(())
}

fn subtract_horizontal_sum_row(
    width: usize,
    y: i32,
    radius: i32,
    ring_rows: usize,
    horizontal_sums: &mut [u32],
    vertical_sums: &mut [u32],
) -> EidosResult<()> {
    let row = horizontal_ring_row(horizontal_sums, width, y, radius, ring_rows)?;
    for (sum, row_sum) in vertical_sums.iter_mut().zip(row.iter()) {
        *sum = sum.saturating_sub(*row_sum);
    }
    Ok(())
}

fn horizontal_ring_row<'a>(
    horizontal_sums: &'a [u32],
    width: usize,
    y: i32,
    radius: i32,
    ring_rows: usize,
) -> EidosResult<&'a [u32]> {
    let slot = horizontal_ring_slot(y, radius, ring_rows)?;
    let start = slot
        .checked_mul(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur scratch row offset overflowed",
        })?;
    let end = start
        .checked_add(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur scratch row end overflowed",
        })?;
    horizontal_sums
        .get(start..end)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur scratch row is outside buffer",
        })
}

fn horizontal_ring_row_mut<'a>(
    horizontal_sums: &'a mut [u32],
    width: usize,
    y: i32,
    radius: i32,
    ring_rows: usize,
) -> EidosResult<&'a mut [u32]> {
    let slot = horizontal_ring_slot(y, radius, ring_rows)?;
    let start = slot
        .checked_mul(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur scratch row offset overflowed",
        })?;
    let end = start
        .checked_add(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur scratch row end overflowed",
        })?;
    horizontal_sums
        .get_mut(start..end)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur scratch row is outside buffer",
        })
}

fn horizontal_ring_slot(y: i32, radius: i32, ring_rows: usize) -> EidosResult<usize> {
    if ring_rows == 0 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "box blur scratch row ring is empty",
        });
    }
    Ok((y + radius).rem_euclid(ring_rows as i32) as usize)
}

pub(super) fn bilateral_rows(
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

fn bilateral_rows_3x3_clamp(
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

fn bilateral_rows_3x3_clamp_cached_luma(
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
    prepare_bilateral_fixed_weights(config, fixed_weights);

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
        dst_data[0] = bilateral_3x3_fixed_clamp_edge(config, a, b, c, 0, width, fixed_weights);
        let corner_weights = &fixed_weights[0..256];
        let side_weights = &fixed_weights[256..512];
        let center_weight = fixed_weights[2 * 256];
        if config.spatial_support == BilateralSpatialSupport::Disc {
            for x in 1..width.saturating_sub(1) {
                dst_data[x] =
                    bilateral_3x3_fixed_disc_interior(a, b, c, x, side_weights, center_weight);
            }
        } else {
            for x in 1..width.saturating_sub(1) {
                dst_data[x] = bilateral_3x3_fixed_interior(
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

fn bilateral_rows_3x3_clamp_native(
    config: BilateralConfig,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    fixed_weights: &mut Vec<u32>,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    prepare_bilateral_fixed_weights(config, fixed_weights);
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
            for x in 1..width.saturating_sub(1) {
                dst_data[x] =
                    bilateral_3x3_fixed_disc_interior(a, b, c, x, side_weights, center_weight);
            }
        } else {
            for x in 1..width.saturating_sub(1) {
                dst_data[x] = bilateral_3x3_fixed_interior(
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

fn prepare_bilateral_fixed_weights(config: BilateralConfig, fixed_weights: &mut Vec<u32>) {
    const WEIGHT_SCALE: f32 = 1_048_576.0;
    const REPEATED_CENTER_WEIGHT: usize = 4 * 256;
    if fixed_weights.len() == REPEATED_CENTER_WEIGHT + 1 {
        return;
    }
    let spatial_denom = 2.0 * config.spatial_sigma * config.spatial_sigma;
    let range_denom = 2.0 * config.range_sigma * config.range_sigma;
    let spatial = [
        (-(2.0f32) / spatial_denom).exp(),
        (-(1.0f32) / spatial_denom).exp(),
        1.0,
    ];
    fixed_weights.resize(REPEATED_CENTER_WEIGHT + 1, 0);
    for (position, spatial_weight) in spatial.into_iter().enumerate() {
        for dr in 0..=255usize {
            let diff = dr as f32;
            let weight = spatial_weight * (-(diff * diff) / range_denom).exp();
            fixed_weights[position * 256 + dr] = (weight * WEIGHT_SCALE).round().max(1.0) as u32;
        }
    }
    for dr in 0..=255usize {
        fixed_weights[3 * 256 + dr] = fixed_weights[256 + dr] + 2 * fixed_weights[dr];
    }
    fixed_weights[REPEATED_CENTER_WEIGHT] =
        fixed_weights[2 * 256] + 2 * fixed_weights[256] + 2 * fixed_weights[0];
}

fn ensure_bilateral_luma_ring_row(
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
fn bilateral_3x3_fixed_clamp_edge(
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
fn bilateral_3x3_fixed_disc_interior(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    x: usize,
    side_weights: &[u32],
    center_weight: u32,
) -> u8 {
    let center = b[x];
    let mut weighted = u32::from(center) * center_weight;
    let mut weight_sum = center_weight;
    let sample = a[x];
    let weight = side_weights[sample.abs_diff(center) as usize];
    weighted += u32::from(sample) * weight;
    weight_sum += weight;
    let sample = b[x - 1];
    let weight = side_weights[sample.abs_diff(center) as usize];
    weighted += u32::from(sample) * weight;
    weight_sum += weight;
    let sample = b[x + 1];
    let weight = side_weights[sample.abs_diff(center) as usize];
    weighted += u32::from(sample) * weight;
    weight_sum += weight;
    let sample = c[x];
    let weight = side_weights[sample.abs_diff(center) as usize];
    weighted += u32::from(sample) * weight;
    weight_sum += weight;
    ((weighted + weight_sum / 2) / weight_sum) as u8
}

#[inline(always)]
fn bilateral_3x3_fixed_interior(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    x: usize,
    corner_weights: &[u32],
    side_weights: &[u32],
    center_weight: u32,
) -> u8 {
    let center = b[x];
    let mut weighted = u32::from(center) * center_weight;
    let mut weight_sum = center_weight;
    let sample = a[x - 1];
    let weight = corner_weights[sample.abs_diff(center) as usize];
    weighted += u32::from(sample) * weight;
    weight_sum += weight;
    let sample = a[x];
    let weight = side_weights[sample.abs_diff(center) as usize];
    weighted += u32::from(sample) * weight;
    weight_sum += weight;
    let sample = a[x + 1];
    let weight = corner_weights[sample.abs_diff(center) as usize];
    weighted += u32::from(sample) * weight;
    weight_sum += weight;
    let sample = b[x - 1];
    let weight = side_weights[sample.abs_diff(center) as usize];
    weighted += u32::from(sample) * weight;
    weight_sum += weight;
    let sample = b[x + 1];
    let weight = side_weights[sample.abs_diff(center) as usize];
    weighted += u32::from(sample) * weight;
    weight_sum += weight;
    let sample = c[x - 1];
    let weight = corner_weights[sample.abs_diff(center) as usize];
    weighted += u32::from(sample) * weight;
    weight_sum += weight;
    let sample = c[x];
    let weight = side_weights[sample.abs_diff(center) as usize];
    weighted += u32::from(sample) * weight;
    weight_sum += weight;
    let sample = c[x + 1];
    let weight = corner_weights[sample.abs_diff(center) as usize];
    weighted += u32::from(sample) * weight;
    weight_sum += weight;
    ((weighted + weight_sum / 2) / weight_sum) as u8
}

#[inline(always)]
fn bilateral_3x3_fixed_samples(samples: [u8; 9], center: u8, weights: &[u32]) -> u8 {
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
fn bilateral_3x3_fixed_disc_samples(samples: [u8; 5], center: u8, weights: &[u32]) -> u8 {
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
fn accumulate_bilateral_sample(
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
fn bilateral_weight_index(position: usize, diff: usize) -> usize {
    const POSITION_TO_WEIGHT_CLASS: [usize; 9] = [0, 1, 0, 1, 2, 1, 0, 1, 0];
    POSITION_TO_WEIGHT_CLASS[position] * 256 + diff
}

pub(super) fn local_filter_rows(
    config: LocalFilterConfig,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    window: &mut Vec<u8>,
) -> EidosResult<()> {
    if config.radius == 1 && config.border == BorderMode::Clamp {
        window.reserve(9);
        return local_filter_rows_3x3_clamp(config.mode, src, dst, window);
    }
    let radius = config.radius as i32;
    let width = src.width();
    let height = src.len();
    let diameter = config.radius.saturating_mul(2).saturating_add(1) as usize;
    window.reserve(diameter.saturating_mul(diameter));
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            window.clear();
            for yy in y as i32 - radius..=y as i32 + radius {
                for xx in x as i32 - radius..=x as i32 + radius {
                    match sample_luma(config.border, src, width, height, xx, yy) {
                        Ok(value) => window.push(value),
                        Err(err) => {
                            result = Err(err);
                            return;
                        }
                    }
                }
            }
            *dst = local_filter_value(config.mode, window);
        }
    });
    result
}

pub(super) fn speckle_rows(
    config: SpeckleDenoiseConfig,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    window: &mut Vec<u8>,
) -> EidosResult<()> {
    if config.radius == 1 && config.border == BorderMode::Clamp {
        window.reserve(9);
        return speckle_rows_3x3_clamp(config, src, dst, window);
    }
    let local = LocalFilterConfig {
        radius: config.radius,
        mode: LocalFilterMode::Median,
        border: config.border,
    };
    let radius = config.radius as i32;
    let width = src.width();
    let height = src.len();
    window.reserve((config.radius.saturating_mul(2).saturating_add(1) as usize).pow(2));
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
            window.clear();
            for yy in y as i32 - radius..=y as i32 + radius {
                for xx in x as i32 - radius..=x as i32 + radius {
                    match sample_luma(local.border, src, width, height, xx, yy) {
                        Ok(value) => window.push(value),
                        Err(err) => {
                            result = Err(err);
                            return;
                        }
                    }
                }
            }
            let median = local_filter_value(local.mode, window);
            *dst = if center.abs_diff(median) >= config.threshold {
                median
            } else {
                center
            };
        }
    });
    result
}

fn local_filter_value(mode: LocalFilterMode, window: &mut [u8]) -> u8 {
    match mode {
        LocalFilterMode::Min => *window.iter().min().unwrap_or(&0),
        LocalFilterMode::Max => *window.iter().max().unwrap_or(&0),
        LocalFilterMode::Mean => {
            let sum: u32 = window.iter().map(|value| *value as u32).sum();
            ((sum + window.len() as u32 / 2) / window.len().max(1) as u32).min(255) as u8
        }
        LocalFilterMode::Range => {
            let min = *window.iter().min().unwrap_or(&0);
            let max = *window.iter().max().unwrap_or(&0);
            max.saturating_sub(min)
        }
        LocalFilterMode::Median => {
            window.sort_unstable();
            window[window.len() / 2]
        }
        LocalFilterMode::Rank { rank } => {
            window.sort_unstable();
            let index = ((rank as usize * window.len().saturating_sub(1)) + 50) / 100;
            window[index]
        }
    }
}

pub(super) fn validate_positive_sigma(value: f32, name: &'static str) -> EidosResult<()> {
    if value.is_finite() && value > 0.0 {
        Ok(())
    } else {
        Err(EidosError::InvalidFrameDescriptor { reason: name })
    }
}

pub(super) fn gaussian_blur_rows(
    config: BlurConfig,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    vertical_sums: &mut Vec<u32>,
    horizontal_sums: &mut Vec<u32>,
    horizontal_sums_u16: &mut Vec<u16>,
    horizontal_tags: &mut Vec<usize>,
    kernel: &mut Vec<u32>,
) -> EidosResult<()> {
    if config.radius == 1 && config.border == BorderMode::Clamp {
        horizontal_tags.clear();
        horizontal_tags.resize(3, usize::MAX);
        kernel.clear();
        kernel.extend_from_slice(&[1, 2, 1]);
        if matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
            vertical_sums.resize(src.width(), 0);
            horizontal_sums.resize(src.width().saturating_mul(3), 0);
            return gaussian_blur_rows_3x3_separable_clamp_u32(
                src,
                dst,
                horizontal_sums,
                horizontal_tags,
            );
        }
        vertical_sums.resize(src.width(), 0);
        horizontal_sums_u16.resize(src.width().saturating_mul(3), 0);
        return gaussian_blur_rows_3x3_separable_clamp_u16(
            src,
            dst,
            horizontal_sums_u16,
            horizontal_tags,
        );
    }
    let radius = config.radius as i32;
    let width = src.width();
    let height = src.len();
    *kernel = gaussian_integer_kernel(config.radius as usize);
    let kernel_sum = kernel.iter().copied().sum::<u32>().max(1);
    let area = kernel_sum.saturating_mul(kernel_sum).max(1);
    vertical_sums.resize(width, 0);
    horizontal_sums.resize(width.saturating_mul(height), 0);
    for y in 0..height {
        gaussian_horizontal_sum_row(
            config.border,
            src,
            width,
            height,
            y as i32,
            radius,
            kernel,
            kernel_sum,
            &mut horizontal_sums[y * width..(y + 1) * width],
        )?;
    }
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        vertical_sums.fill(0);
        for yy in y as i32 - radius..=y as i32 + radius {
            let wy = kernel[(yy - (y as i32 - radius)) as usize];
            if yy < 0 || yy >= height as i32 {
                match config.border {
                    BorderMode::Constant(value) => {
                        let horizontal = u32::from(value)
                            .saturating_mul(kernel_sum)
                            .saturating_mul(wy);
                        for sum in vertical_sums.iter_mut().take(width) {
                            *sum = sum.saturating_add(horizontal);
                        }
                        continue;
                    }
                    BorderMode::Transparent => continue,
                    BorderMode::Skip
                    | BorderMode::Clamp
                    | BorderMode::Mirror
                    | BorderMode::Repeat
                    | BorderMode::Reflect101 => {}
                }
            }
            let row = match gaussian_horizontal_row_for_y(
                config.border,
                horizontal_sums,
                width,
                height,
                yy,
            ) {
                Ok(row) => row,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            for (sum, horizontal) in vertical_sums.iter_mut().zip(row.iter()) {
                *sum = sum.saturating_add(horizontal.saturating_mul(wy));
            }
        }
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            *dst = ((vertical_sums[x] + area / 2) / area).min(255) as u8;
        }
    });
    result
}

fn gaussian_blur_rows_3x3_separable_clamp_u32(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    horizontal_sums: &mut [u32],
    horizontal_tags: &mut [usize],
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y0 = y.saturating_sub(1);
        let y1 = y;
        let y2 = (y + 1).min(height.saturating_sub(1));
        for yy in [y0, y1, y2] {
            if let Err(err) =
                ensure_gaussian_3tap_row_u32(src, width, yy, horizontal_sums, horizontal_tags)
            {
                result = Err(err);
                return;
            }
        }
        let row0 = gaussian_3tap_ring_row_u32(horizontal_sums, width, y0, horizontal_tags.len());
        let row1 = gaussian_3tap_ring_row_u32(horizontal_sums, width, y1, horizontal_tags.len());
        let row2 = gaussian_3tap_ring_row_u32(horizontal_sums, width, y2, horizontal_tags.len());
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            let sum = row0[x] + 2 * row1[x] + row2[x];
            *dst = ((sum + 8) >> 4) as u8;
        }
    });
    result
}

fn ensure_gaussian_3tap_row_u32(
    src: LumaRows<'_>,
    width: usize,
    y: usize,
    horizontal_sums: &mut [u32],
    horizontal_tags: &mut [usize],
) -> EidosResult<()> {
    let slot = y % horizontal_tags.len();
    if horizontal_tags[slot] == y {
        return Ok(());
    }
    let row = src.row(y)?;
    let out = &mut horizontal_sums[slot * width..(slot + 1) * width];
    match row.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            horizontal_3tap_native_row_u32(row.data(), width, out);
        }
        LumaSourceKind::Yuyv => {
            horizontal_3tap_strided_row_u32::<2>(row.data(), width, out);
        }
        LumaSourceKind::PackedColor(channels) => {
            horizontal_3tap_packed_row_u32(row.data(), width, channels, out);
        }
    }
    horizontal_tags[slot] = y;
    Ok(())
}

fn gaussian_3tap_ring_row_u32(
    horizontal_sums: &[u32],
    width: usize,
    y: usize,
    ring_rows: usize,
) -> &[u32] {
    let slot = y % ring_rows;
    &horizontal_sums[slot * width..(slot + 1) * width]
}

fn horizontal_3tap_native_row_u32(data: &[u8], width: usize, out: &mut [u32]) {
    if width == 0 {
        return;
    }
    out[0] = 3 * u32::from(data[0]) + u32::from(data[width.min(2) - 1]);
    for x in 1..width.saturating_sub(1) {
        out[x] = u32::from(data[x - 1]) + 2 * u32::from(data[x]) + u32::from(data[x + 1]);
    }
    if width > 1 {
        out[width - 1] = u32::from(data[width - 2]) + 3 * u32::from(data[width - 1]);
    }
}

fn horizontal_3tap_strided_row_u32<const STRIDE: usize>(
    data: &[u8],
    width: usize,
    out: &mut [u32],
) {
    if width == 0 {
        return;
    }
    out[0] = 3 * u32::from(data[0]) + u32::from(data[(width.min(2) - 1) * STRIDE]);
    for x in 1..width.saturating_sub(1) {
        out[x] = u32::from(data[(x - 1) * STRIDE])
            + 2 * u32::from(data[x * STRIDE])
            + u32::from(data[(x + 1) * STRIDE]);
    }
    if width > 1 {
        out[width - 1] =
            u32::from(data[(width - 2) * STRIDE]) + 3 * u32::from(data[(width - 1) * STRIDE]);
    }
}

fn horizontal_3tap_packed_row_u32(
    data: &[u8],
    width: usize,
    channels: eidos_frame::PackedChannels,
    out: &mut [u32],
) {
    if width == 0 {
        return;
    }
    let bpp = channels.bytes_per_pixel();
    let offsets = packed_rgb_offsets(channels);
    let mut prev = packed_luma_fast(&data[..bpp], offsets);
    let mut center = if width > 1 {
        packed_luma_fast(&data[bpp..2 * bpp], offsets)
    } else {
        prev
    };
    out[0] = 3 * u32::from(prev) + u32::from(center);
    for x in 1..width.saturating_sub(1) {
        let next_start = (x + 1) * bpp;
        let next = packed_luma_fast(&data[next_start..next_start + bpp], offsets);
        out[x] = u32::from(prev) + 2 * u32::from(center) + u32::from(next);
        prev = center;
        center = next;
    }
    if width > 1 {
        out[width - 1] = u32::from(prev) + 3 * u32::from(center);
    }
}

fn gaussian_blur_rows_3x3_separable_clamp_u16(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    horizontal_sums: &mut [u16],
    horizontal_tags: &mut [usize],
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y0 = y.saturating_sub(1);
        let y1 = y;
        let y2 = (y + 1).min(height.saturating_sub(1));
        for yy in [y0, y1, y2] {
            if let Err(err) =
                ensure_gaussian_3tap_row_u16(src, width, yy, horizontal_sums, horizontal_tags)
            {
                result = Err(err);
                return;
            }
        }
        let row0 = gaussian_3tap_ring_row_u16(horizontal_sums, width, y0, horizontal_tags.len());
        let row1 = gaussian_3tap_ring_row_u16(horizontal_sums, width, y1, horizontal_tags.len());
        let row2 = gaussian_3tap_ring_row_u16(horizontal_sums, width, y2, horizontal_tags.len());
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            let sum = row0[x] + 2 * row1[x] + row2[x];
            *dst = ((sum + 8) >> 4) as u8;
        }
    });
    result
}

fn ensure_gaussian_3tap_row_u16(
    src: LumaRows<'_>,
    width: usize,
    y: usize,
    horizontal_sums: &mut [u16],
    horizontal_tags: &mut [usize],
) -> EidosResult<()> {
    let slot = y % horizontal_tags.len();
    if horizontal_tags[slot] == y {
        return Ok(());
    }
    let row = src.row(y)?;
    let out = &mut horizontal_sums[slot * width..(slot + 1) * width];
    match row.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            horizontal_3tap_native_row(row.data(), width, out);
        }
        LumaSourceKind::Yuyv => {
            horizontal_3tap_strided_row::<2>(row.data(), width, out);
        }
        LumaSourceKind::PackedColor(channels) => {
            horizontal_3tap_packed_row(row.data(), width, channels, out);
        }
    }
    horizontal_tags[slot] = y;
    Ok(())
}

fn gaussian_3tap_ring_row_u16(
    horizontal_sums: &[u16],
    width: usize,
    y: usize,
    ring_rows: usize,
) -> &[u16] {
    let slot = y % ring_rows;
    &horizontal_sums[slot * width..(slot + 1) * width]
}

fn horizontal_3tap_native_row(data: &[u8], width: usize, out: &mut [u16]) {
    if width == 0 {
        return;
    }
    out[0] = 3 * u16::from(data[0]) + u16::from(data[width.min(2) - 1]);
    for x in 1..width.saturating_sub(1) {
        out[x] = u16::from(data[x - 1]) + 2 * u16::from(data[x]) + u16::from(data[x + 1]);
    }
    if width > 1 {
        out[width - 1] = u16::from(data[width - 2]) + 3 * u16::from(data[width - 1]);
    }
}

fn horizontal_3tap_strided_row<const STRIDE: usize>(data: &[u8], width: usize, out: &mut [u16]) {
    if width == 0 {
        return;
    }
    out[0] = 3 * u16::from(data[0]) + u16::from(data[(width.min(2) - 1) * STRIDE]);
    for x in 1..width.saturating_sub(1) {
        out[x] = u16::from(data[(x - 1) * STRIDE])
            + 2 * u16::from(data[x * STRIDE])
            + u16::from(data[(x + 1) * STRIDE]);
    }
    if width > 1 {
        out[width - 1] =
            u16::from(data[(width - 2) * STRIDE]) + 3 * u16::from(data[(width - 1) * STRIDE]);
    }
}

fn horizontal_3tap_packed_row(
    data: &[u8],
    width: usize,
    channels: eidos_frame::PackedChannels,
    out: &mut [u16],
) {
    if width == 0 {
        return;
    }
    let bpp = channels.bytes_per_pixel();
    let offsets = packed_rgb_offsets(channels);
    let mut prev = packed_luma_fast(&data[..bpp], offsets);
    let mut center = if width > 1 {
        packed_luma_fast(&data[bpp..2 * bpp], offsets)
    } else {
        prev
    };
    out[0] = 3 * u16::from(prev) + u16::from(center);
    for x in 1..width.saturating_sub(1) {
        let next_start = (x + 1) * bpp;
        let next = packed_luma_fast(&data[next_start..next_start + bpp], offsets);
        out[x] = u16::from(prev) + 2 * u16::from(center) + u16::from(next);
        prev = center;
        center = next;
    }
    if width > 1 {
        out[width - 1] = u16::from(prev) + 3 * u16::from(center);
    }
}

fn gaussian_horizontal_sum_row(
    border: BorderMode,
    src: LumaRows<'_>,
    width: usize,
    height: usize,
    y: i32,
    radius: i32,
    kernel: &[u32],
    kernel_sum: u32,
    out: &mut [u32],
) -> EidosResult<()> {
    if y < 0 || y >= height as i32 {
        match border {
            BorderMode::Constant(value) => {
                out.fill(u32::from(value).saturating_mul(kernel_sum));
                return Ok(());
            }
            BorderMode::Transparent => {
                out.fill(0);
                return Ok(());
            }
            BorderMode::Skip => {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "sample skipped by border policy",
                });
            }
            BorderMode::Clamp
            | BorderMode::Mirror
            | BorderMode::Repeat
            | BorderMode::Reflect101 => {}
        }
    }

    for (x, sum) in out.iter_mut().enumerate().take(width) {
        let mut horizontal = 0u32;
        for xx in x as i32 - radius..=x as i32 + radius {
            let wx = kernel[(xx - (x as i32 - radius)) as usize];
            let value = sample_luma(border, src, width, height, xx, y)?;
            horizontal = horizontal.saturating_add((value as u32).saturating_mul(wx));
        }
        *sum = horizontal;
    }
    Ok(())
}

fn gaussian_horizontal_row_for_y<'a>(
    border: BorderMode,
    horizontal_sums: &'a [u32],
    width: usize,
    height: usize,
    y: i32,
) -> EidosResult<&'a [u32]> {
    let mapped_y = if y >= 0 && y < height as i32 {
        y as usize
    } else {
        match border {
            BorderMode::Constant(_) | BorderMode::Transparent => {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "constant Gaussian border row must be handled before lookup",
                });
            }
            BorderMode::Skip => {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "sample skipped by border policy",
                });
            }
            BorderMode::Clamp
            | BorderMode::Mirror
            | BorderMode::Repeat
            | BorderMode::Reflect101 => {
                let Some((_, mapped_y)) = border_coord(border, 1, height, 0, y) else {
                    return Err(EidosError::InvalidFrameDescriptor {
                        reason: "source frame has no sampleable rows",
                    });
                };
                mapped_y
            }
        }
    };
    let start = mapped_y
        .checked_mul(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "Gaussian blur scratch row offset overflowed",
        })?;
    let end = start
        .checked_add(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "Gaussian blur scratch row end overflowed",
        })?;
    horizontal_sums
        .get(start..end)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "Gaussian blur scratch row is outside buffer",
        })
}

pub(super) fn median_blur_rows(
    config: BlurConfig,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    window: &mut Vec<u8>,
) -> EidosResult<()> {
    if config.radius == 1 && config.border == BorderMode::Clamp {
        window.reserve(9);
        return local_filter_rows_3x3_clamp(LocalFilterMode::Median, src, dst, window);
    }
    let radius = config.radius as i32;
    let width = src.width();
    let height = src.len();
    let diameter = config.radius.saturating_mul(2).saturating_add(1) as usize;
    let window_len = diameter.saturating_mul(diameter).max(1);
    window.clear();
    window.reserve(window_len);
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            window.clear();
            for yy in y as i32 - radius..=y as i32 + radius {
                for xx in x as i32 - radius..=x as i32 + radius {
                    match sample_luma(config.border, src, width, height, xx, yy) {
                        Ok(value) => window.push(value),
                        Err(err) => {
                            result = Err(err);
                            return;
                        }
                    }
                }
            }
            window.sort_unstable();
            *dst = window[window.len() / 2];
        }
    });
    result
}

fn local_filter_rows_3x3_clamp(
    mode: LocalFilterMode,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Vec<u8>,
) -> EidosResult<()> {
    if mode == LocalFilterMode::Median {
        return median_filter_rows_3x3_clamp(src, dst, scratch);
    }
    let width = src.width();
    let height = src.len();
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
            *dst = local_filter_value_3x3(mode, window);
        }
    });
    result
}

fn median_filter_rows_3x3_clamp(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Vec<u8>,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    if matches!(
        src.kind(),
        LumaSourceKind::PackedColor(_) | LumaSourceKind::Yuyv
    ) {
        return median_filter_packed_rows_3x3_cached(src, dst, scratch);
    }
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y0 = y.saturating_sub(1);
        let y1 = y;
        let y2 = (y + 1).min(height.saturating_sub(1));
        let rows = match (src.row(y0), src.row(y1), src.row(y2)) {
            (Ok(row0), Ok(row1), Ok(row2)) => (row0, row1, row2),
            _ => {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "median filter source row is outside frame data",
                });
                return;
            }
        };
        match rows.0.kind() {
            LumaSourceKind::Native | LumaSourceKind::Nv12 => {
                median_filter_contiguous_u8_rows_3x3(
                    rows.0.data(),
                    rows.1.data(),
                    rows.2.data(),
                    width,
                    dst_row.data(),
                );
            }
            LumaSourceKind::Yuyv => unreachable!("YUYV median rows use the luma row cache"),
            LumaSourceKind::PackedColor(channels) => {
                median_filter_packed_rows_3x3(
                    rows.0.data(),
                    rows.1.data(),
                    rows.2.data(),
                    channels,
                    width,
                    dst_row.data(),
                );
            }
        }
    });
    result
}

fn median_filter_packed_rows_3x3_cached(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Vec<u8>,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    scratch.resize(width.saturating_mul(3), 0);
    let mut tags = [usize::MAX; 3];
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y0 = y.saturating_sub(1);
        let y1 = y;
        let y2 = (y + 1).min(height.saturating_sub(1));
        for yy in [y0, y1, y2] {
            if let Err(err) = ensure_packed_luma_cache_row(src, width, yy, scratch, &mut tags) {
                result = Err(err);
                return;
            }
        }
        let row0 = packed_luma_cache_row(scratch, width, y0);
        let row1 = packed_luma_cache_row(scratch, width, y1);
        let row2 = packed_luma_cache_row(scratch, width, y2);
        median_filter_contiguous_u8_rows_3x3(row0, row1, row2, width, dst_row.data());
    });
    result
}

fn ensure_packed_luma_cache_row(
    src: LumaRows<'_>,
    width: usize,
    y: usize,
    scratch: &mut [u8],
    tags: &mut [usize; 3],
) -> EidosResult<()> {
    let slot = y % tags.len();
    if tags[slot] == y {
        return Ok(());
    }
    let row = src.row(y)?;
    let out = &mut scratch[slot * width..(slot + 1) * width];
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
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "median luma cache requires YUYV or packed color rows",
            });
        }
    }
    tags[slot] = y;
    Ok(())
}

fn packed_luma_cache_row(scratch: &[u8], width: usize, y: usize) -> &[u8] {
    let slot = y % 3;
    &scratch[slot * width..(slot + 1) * width]
}

fn median_filter_contiguous_u8_rows_3x3(
    row0: &[u8],
    row1: &[u8],
    row2: &[u8],
    width: usize,
    dst: &mut [u8],
) {
    if width == 0 {
        return;
    }
    dst[0] = median9([
        row0[0],
        row0[0],
        row0[1.min(row0.len().saturating_sub(1))],
        row1[0],
        row1[0],
        row1[1.min(row1.len().saturating_sub(1))],
        row2[0],
        row2[0],
        row2[1.min(row2.len().saturating_sub(1))],
    ]);
    for x in 1..width.saturating_sub(1) {
        dst[x] = median9([
            row0[x - 1],
            row0[x],
            row0[x + 1],
            row1[x - 1],
            row1[x],
            row1[x + 1],
            row2[x - 1],
            row2[x],
            row2[x + 1],
        ]);
    }
    if width > 1 {
        let x = width - 1;
        dst[x] = median9([
            row0[x - 1],
            row0[x],
            row0[x],
            row1[x - 1],
            row1[x],
            row1[x],
            row2[x - 1],
            row2[x],
            row2[x],
        ]);
    }
}

fn median_filter_packed_rows_3x3(
    row0: &[u8],
    row1: &[u8],
    row2: &[u8],
    channels: eidos_frame::PackedChannels,
    width: usize,
    dst: &mut [u8],
) {
    let bpp = channels.bytes_per_pixel();
    let offsets = packed_rgb_offsets(channels);
    for (x, dst) in dst.iter_mut().enumerate().take(width) {
        let x0 = x.saturating_sub(1) * bpp;
        let x1 = x * bpp;
        let x2 = (x + 1).min(width.saturating_sub(1)) * bpp;
        *dst = median9([
            packed_luma_fast(&row0[x0..x0 + bpp], offsets),
            packed_luma_fast(&row0[x1..x1 + bpp], offsets),
            packed_luma_fast(&row0[x2..x2 + bpp], offsets),
            packed_luma_fast(&row1[x0..x0 + bpp], offsets),
            packed_luma_fast(&row1[x1..x1 + bpp], offsets),
            packed_luma_fast(&row1[x2..x2 + bpp], offsets),
            packed_luma_fast(&row2[x0..x0 + bpp], offsets),
            packed_luma_fast(&row2[x1..x1 + bpp], offsets),
            packed_luma_fast(&row2[x2..x2 + bpp], offsets),
        ]);
    }
}

fn speckle_rows_3x3_clamp(
    config: SpeckleDenoiseConfig,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Vec<u8>,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    if matches!(
        src.kind(),
        LumaSourceKind::PackedColor(_) | LumaSourceKind::Yuyv
    ) {
        return speckle_packed_rows_3x3_cached(config, src, dst, scratch);
    }
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y0 = y.saturating_sub(1);
        let y1 = y;
        let y2 = (y + 1).min(height.saturating_sub(1));
        let rows = match (src.row(y0), src.row(y1), src.row(y2)) {
            (Ok(row0), Ok(row1), Ok(row2)) => (row0, row1, row2),
            _ => {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "speckle denoise source row is outside frame data",
                });
                return;
            }
        };
        match rows.0.kind() {
            LumaSourceKind::Native | LumaSourceKind::Nv12 => {
                speckle_contiguous_u8_rows_3x3(
                    rows.0.data(),
                    rows.1.data(),
                    rows.2.data(),
                    width,
                    config.threshold,
                    dst_row.data(),
                );
            }
            LumaSourceKind::Yuyv | LumaSourceKind::PackedColor(_) => {
                unreachable!("derived-luma speckle rows use the luma row cache")
            }
        }
    });
    result
}

fn speckle_packed_rows_3x3_cached(
    config: SpeckleDenoiseConfig,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Vec<u8>,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    scratch.resize(width.saturating_mul(3), 0);
    let mut tags = [usize::MAX; 3];
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y0 = y.saturating_sub(1);
        let y1 = y;
        let y2 = (y + 1).min(height.saturating_sub(1));
        for yy in [y0, y1, y2] {
            if let Err(err) = ensure_packed_luma_cache_row(src, width, yy, scratch, &mut tags) {
                result = Err(err);
                return;
            }
        }
        let row0 = packed_luma_cache_row(scratch, width, y0);
        let row1 = packed_luma_cache_row(scratch, width, y1);
        let row2 = packed_luma_cache_row(scratch, width, y2);
        speckle_contiguous_u8_rows_3x3(row0, row1, row2, width, config.threshold, dst_row.data());
    });
    result
}

fn speckle_contiguous_u8_rows_3x3(
    row0: &[u8],
    row1: &[u8],
    row2: &[u8],
    width: usize,
    threshold: u8,
    dst: &mut [u8],
) {
    if width == 0 {
        return;
    }
    dst[0] = speckle_value(
        [
            row0[0],
            row0[0],
            row0[1.min(row0.len().saturating_sub(1))],
            row1[0],
            row1[0],
            row1[1.min(row1.len().saturating_sub(1))],
            row2[0],
            row2[0],
            row2[1.min(row2.len().saturating_sub(1))],
        ],
        threshold,
    );
    for x in 1..width.saturating_sub(1) {
        dst[x] = speckle_value(
            [
                row0[x - 1],
                row0[x],
                row0[x + 1],
                row1[x - 1],
                row1[x],
                row1[x + 1],
                row2[x - 1],
                row2[x],
                row2[x + 1],
            ],
            threshold,
        );
    }
    if width > 1 {
        let x = width - 1;
        dst[x] = speckle_value(
            [
                row0[x - 1],
                row0[x],
                row0[x],
                row1[x - 1],
                row1[x],
                row1[x],
                row2[x - 1],
                row2[x],
                row2[x],
            ],
            threshold,
        );
    }
}

#[inline]
fn speckle_value(window: [u8; 9], threshold: u8) -> u8 {
    let center = window[4];
    let median = median9(window);
    if center.abs_diff(median) >= threshold {
        median
    } else {
        center
    }
}

fn luma_3x3(
    row0: eidos_frame::LumaRow<'_>,
    row1: eidos_frame::LumaRow<'_>,
    row2: eidos_frame::LumaRow<'_>,
    x0: usize,
    x1: usize,
    x2: usize,
) -> EidosResult<[u8; 9]> {
    match row0.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            let a = row0.data();
            let b = row1.data();
            let c = row2.data();
            Ok([
                a[x0], a[x1], a[x2], b[x0], b[x1], b[x2], c[x0], c[x1], c[x2],
            ])
        }
        LumaSourceKind::Yuyv => {
            let a = row0.data();
            let b = row1.data();
            let c = row2.data();
            let x0 = x0 * 2;
            let x1 = x1 * 2;
            let x2 = x2 * 2;
            Ok([
                a[x0], a[x1], a[x2], b[x0], b[x1], b[x2], c[x0], c[x1], c[x2],
            ])
        }
        LumaSourceKind::PackedColor(channels) => {
            let bpp = channels.bytes_per_pixel();
            let offsets = packed_rgb_offsets(channels);
            let a = row0.data();
            let b = row1.data();
            let c = row2.data();
            let x0 = x0 * bpp;
            let x1 = x1 * bpp;
            let x2 = x2 * bpp;
            Ok([
                packed_luma_fast(&a[x0..x0 + bpp], offsets),
                packed_luma_fast(&a[x1..x1 + bpp], offsets),
                packed_luma_fast(&a[x2..x2 + bpp], offsets),
                packed_luma_fast(&b[x0..x0 + bpp], offsets),
                packed_luma_fast(&b[x1..x1 + bpp], offsets),
                packed_luma_fast(&b[x2..x2 + bpp], offsets),
                packed_luma_fast(&c[x0..x0 + bpp], offsets),
                packed_luma_fast(&c[x1..x1 + bpp], offsets),
                packed_luma_fast(&c[x2..x2 + bpp], offsets),
            ])
        }
    }
}

#[inline]
fn packed_rgb_offsets(channels: eidos_frame::PackedChannels) -> (usize, usize, usize) {
    match channels {
        eidos_frame::PackedChannels::Rgb | eidos_frame::PackedChannels::Rgba => (0, 1, 2),
        eidos_frame::PackedChannels::Bgr | eidos_frame::PackedChannels::Bgra => (2, 1, 0),
    }
}

#[inline]
fn packed_luma_fast(pixel: &[u8], offsets: (usize, usize, usize)) -> u8 {
    let r = pixel[offsets.0] as usize;
    let g = pixel[offsets.1] as usize;
    let b = pixel[offsets.2] as usize;
    ((LUMA_R[r] + LUMA_G[g] + LUMA_B[b]) >> 8) as u8
}

const LUMA_R: [u16; 256] = weighted_luma_table(77);
const LUMA_G: [u16; 256] = weighted_luma_table(150);
const LUMA_B: [u16; 256] = weighted_luma_table(29);

const fn weighted_luma_table(weight: u16) -> [u16; 256] {
    let mut table = [0u16; 256];
    let mut index = 0usize;
    while index < 256 {
        table[index] = weight * index as u16;
        index += 1;
    }
    table
}

fn local_filter_value_3x3(mode: LocalFilterMode, window: [u8; 9]) -> u8 {
    match mode {
        LocalFilterMode::Min => window.into_iter().min().unwrap_or(0),
        LocalFilterMode::Max => window.into_iter().max().unwrap_or(0),
        LocalFilterMode::Mean => {
            let sum: u32 = window.into_iter().map(u32::from).sum();
            ((sum + 4) / 9) as u8
        }
        LocalFilterMode::Range => {
            let min = window.into_iter().min().unwrap_or(0);
            let max = window.into_iter().max().unwrap_or(0);
            max.saturating_sub(min)
        }
        LocalFilterMode::Median => median9(window),
        LocalFilterMode::Rank { rank } => {
            let mut sorted = window;
            sorted.sort_unstable();
            let index = ((rank as usize * 8) + 50) / 100;
            sorted[index]
        }
    }
}

fn median9(mut values: [u8; 9]) -> u8 {
    macro_rules! sort_pair {
        ($a:expr, $b:expr) => {
            if values[$a] > values[$b] {
                values.swap($a, $b);
            }
        };
    }
    sort_pair!(1, 2);
    sort_pair!(4, 5);
    sort_pair!(7, 8);
    sort_pair!(0, 1);
    sort_pair!(3, 4);
    sort_pair!(6, 7);
    sort_pair!(1, 2);
    sort_pair!(4, 5);
    sort_pair!(7, 8);
    sort_pair!(0, 3);
    sort_pair!(5, 8);
    sort_pair!(4, 7);
    sort_pair!(3, 6);
    sort_pair!(1, 4);
    sort_pair!(2, 5);
    sort_pair!(4, 7);
    sort_pair!(4, 2);
    sort_pair!(6, 4);
    sort_pair!(4, 2);
    values[4]
}

fn gaussian_integer_kernel(radius: usize) -> Vec<u32> {
    if radius == 0 {
        return vec![1];
    }
    let order = radius.saturating_mul(2);
    let mut weights = Vec::with_capacity(order.saturating_add(1));
    let mut value = 1u32;
    weights.push(value);
    for k in 1..=order {
        let numerator = order.saturating_sub(k).saturating_add(1) as u32;
        value = value.saturating_mul(numerator) / k as u32;
        weights.push(value.max(1));
    }
    weights
}

fn horizontal_box_sums(
    border: BorderMode,
    src: LumaRows<'_>,
    width: usize,
    height: usize,
    y: i32,
    radius: i32,
    sums: &mut [u32],
) -> EidosResult<()> {
    if sums.is_empty() {
        return Ok(());
    }
    if border == BorderMode::Clamp {
        return horizontal_box_sums_clamp(src, width, y as usize, radius, sums);
    }
    let mut sum = 0u32;
    for xx in -radius..=radius {
        sum += sample_luma(border, src, width, height, xx, y)? as u32;
    }
    sums[0] = sum;
    for (x, value) in sums.iter_mut().enumerate().take(width).skip(1) {
        sum = sum
            .saturating_sub(
                sample_luma(border, src, width, height, x as i32 - radius - 1, y)? as u32,
            )
            .saturating_add(sample_luma(border, src, width, height, x as i32 + radius, y)? as u32);
        *value = sum;
    }
    Ok(())
}

fn horizontal_box_sums_clamp(
    src: LumaRows<'_>,
    width: usize,
    y: usize,
    radius: i32,
    sums: &mut [u32],
) -> EidosResult<()> {
    let row = src.row(y)?;
    if row.data().len() < luma_row_required_bytes(row.kind(), width) {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "luma row is shorter than the visible width",
        });
    }
    let max_x = width.saturating_sub(1) as i32;
    let mut sum = 0u32;
    for xx in -radius..=radius {
        sum = sum.saturating_add(fast_luma(row, xx.clamp(0, max_x) as usize) as u32);
    }
    sums[0] = sum;
    for (x, value) in sums.iter_mut().enumerate().take(width).skip(1) {
        let left = (x as i32 - radius - 1).clamp(0, max_x) as usize;
        let right = (x as i32 + radius).clamp(0, max_x) as usize;
        sum = sum
            .saturating_sub(fast_luma(row, left) as u32)
            .saturating_add(fast_luma(row, right) as u32);
        *value = sum;
    }
    Ok(())
}

fn horizontal_box_sums_3_clamp(
    src: LumaRows<'_>,
    width: usize,
    y: usize,
    sums: &mut [u32],
) -> EidosResult<()> {
    let row = src.row(y)?;
    if row.data().len() < luma_row_required_bytes(row.kind(), width) {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "luma row is shorter than the visible width",
        });
    }
    match row.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            horizontal_box_sums_3_stride(row.data(), width, 1, sums)
        }
        LumaSourceKind::Yuyv => horizontal_box_sums_3_stride(row.data(), width, 2, sums),
        LumaSourceKind::PackedColor(eidos_frame::PackedChannels::Rgb)
        | LumaSourceKind::PackedColor(eidos_frame::PackedChannels::Rgba) => {
            horizontal_box_sums_3_rgb(row.data(), width, row.kind(), sums)
        }
        LumaSourceKind::PackedColor(eidos_frame::PackedChannels::Bgr)
        | LumaSourceKind::PackedColor(eidos_frame::PackedChannels::Bgra) => {
            horizontal_box_sums_3_bgr(row.data(), width, row.kind(), sums)
        }
    }
}

fn horizontal_box_sums_3_stride(
    data: &[u8],
    width: usize,
    stride: usize,
    sums: &mut [u32],
) -> EidosResult<()> {
    let first = u32::from(data[0]);
    let mut sum = first + first + u32::from(data[usize::from(width > 1) * stride]);
    sums[0] = sum;
    for (x, value) in sums.iter_mut().enumerate().take(width).skip(1) {
        let left = x.saturating_sub(2) * stride;
        let right = (x + 1).min(width - 1) * stride;
        sum = sum - u32::from(data[left]) + u32::from(data[right]);
        *value = sum;
    }
    Ok(())
}

fn horizontal_box_sums_3_rgb(
    data: &[u8],
    width: usize,
    kind: LumaSourceKind,
    sums: &mut [u32],
) -> EidosResult<()> {
    let stride = packed_stride(kind);
    let first = u32::from(rgb_luma(data[0], data[1], data[2]));
    let second = usize::from(width > 1) * stride;
    let mut sum =
        first + first + u32::from(rgb_luma(data[second], data[second + 1], data[second + 2]));
    sums[0] = sum;
    for (x, value) in sums.iter_mut().enumerate().take(width).skip(1) {
        let left = x.saturating_sub(2) * stride;
        let right = (x + 1).min(width - 1) * stride;
        sum = sum - u32::from(rgb_luma(data[left], data[left + 1], data[left + 2]))
            + u32::from(rgb_luma(data[right], data[right + 1], data[right + 2]));
        *value = sum;
    }
    Ok(())
}

fn horizontal_box_sums_3_bgr(
    data: &[u8],
    width: usize,
    kind: LumaSourceKind,
    sums: &mut [u32],
) -> EidosResult<()> {
    let stride = packed_stride(kind);
    let first = u32::from(rgb_luma(data[2], data[1], data[0]));
    let second = usize::from(width > 1) * stride;
    let mut sum =
        first + first + u32::from(rgb_luma(data[second + 2], data[second + 1], data[second]));
    sums[0] = sum;
    for (x, value) in sums.iter_mut().enumerate().take(width).skip(1) {
        let left = x.saturating_sub(2) * stride;
        let right = (x + 1).min(width - 1) * stride;
        sum = sum - u32::from(rgb_luma(data[left + 2], data[left + 1], data[left]))
            + u32::from(rgb_luma(data[right + 2], data[right + 1], data[right]));
        *value = sum;
    }
    Ok(())
}

fn packed_stride(kind: LumaSourceKind) -> usize {
    match kind {
        LumaSourceKind::PackedColor(channels) => channels.bytes_per_pixel(),
        LumaSourceKind::Native | LumaSourceKind::Nv12 | LumaSourceKind::Yuyv => 1,
    }
}

fn luma_row_required_bytes(kind: LumaSourceKind, width: usize) -> usize {
    match kind {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => width,
        LumaSourceKind::Yuyv => width.saturating_mul(2),
        LumaSourceKind::PackedColor(channels) => width.saturating_mul(channels.bytes_per_pixel()),
    }
}

fn fast_luma(row: eidos_frame::LumaRow<'_>, x: usize) -> u8 {
    let data = row.data();
    match row.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => data[x],
        LumaSourceKind::Yuyv => data[x * 2],
        LumaSourceKind::PackedColor(channels) => {
            let start = x * channels.bytes_per_pixel();
            match channels {
                eidos_frame::PackedChannels::Rgb | eidos_frame::PackedChannels::Rgba => {
                    rgb_luma(data[start], data[start + 1], data[start + 2])
                }
                eidos_frame::PackedChannels::Bgr | eidos_frame::PackedChannels::Bgra => {
                    rgb_luma(data[start + 2], data[start + 1], data[start])
                }
            }
        }
    }
}

fn rgb_luma(r: u8, g: u8, b: u8) -> u8 {
    ((77u16 * r as u16 + 150u16 * g as u16 + 29u16 * b as u16) >> 8) as u8
}
