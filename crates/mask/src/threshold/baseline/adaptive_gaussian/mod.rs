pub(crate) use super::*;
pub(crate) fn adaptive_gaussian_threshold_rows(
    config: AdaptiveThresholdConfig,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Scratch,
    column_sums: &mut Vec<u64>,
    radius3_column_sums: &mut Vec<u16>,
    radius3_packed_column_sums: &mut Vec<u16>,
    luma_row_ring: &mut Vec<u8>,
    luma_row_tags: &mut Vec<usize>,
) -> EidosResult<()> {
    let height = src.len();
    let width = src.width();
    let radius = config.radius;
    if radius == 3 {
        if matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
            return adaptive_gaussian_radius3_strided_threshold_rows::<1>(
                config,
                src,
                dst,
                radius3_column_sums,
            );
        }
        if matches!(
            src.kind(),
            LumaSourceKind::Yuyv | LumaSourceKind::PackedColor(_)
        ) {
            return adaptive_gaussian_radius3_luma_ring_threshold_rows(
                config,
                src,
                dst,
                radius3_packed_column_sums,
                luma_row_ring,
                luma_row_tags,
            );
        }
        return adaptive_gaussian_radius3_source_threshold_rows(
            config,
            src,
            dst,
            radius3_column_sums,
        );
    }
    let values = scratch.named_bytes("adaptive-gaussian-luma", width.saturating_mul(height));
    materialize_luma(src, width, height, values)?;
    if radius == 3 {
        return adaptive_gaussian_radius3_threshold_rows(
            config,
            values,
            width,
            height,
            dst,
            radius3_column_sums,
        );
    }
    let kernel = gaussian_integer_kernel(radius);
    column_sums.resize(width, 0);
    let result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        column_sums.fill(0);
        let y_min = y.saturating_sub(radius);
        let y_max = y.saturating_add(radius).min(height.saturating_sub(1));
        let mut vertical_weight = 0u64;
        for yy in y_min..=y_max {
            let weight = kernel[yy + radius - y] as u64;
            vertical_weight = vertical_weight.saturating_add(weight);
            let src_row = &values[yy * width..(yy + 1) * width];
            for (sum, value) in column_sums.iter_mut().zip(src_row.iter().copied()) {
                *sum = sum.saturating_add(u64::from(value).saturating_mul(weight));
            }
        }

        let src_row = &values[y * width..(y + 1) * width];
        let dst_data = dst_row.data();
        for (x, dst) in dst_data.iter_mut().enumerate().take(width) {
            let x_min = x.saturating_sub(radius);
            let x_max = x.saturating_add(radius).min(width.saturating_sub(1));
            let mut window_sum = 0u64;
            let mut horizontal_weight = 0u64;
            for xx in x_min..=x_max {
                let weight = kernel[xx + radius - x] as u64;
                horizontal_weight = horizontal_weight.saturating_add(weight);
                window_sum = window_sum.saturating_add(column_sums[xx].saturating_mul(weight));
            }
            let count = horizontal_weight.saturating_mul(vertical_weight).max(1);
            let mean = ((window_sum + count / 2) / count) as i16;
            let value = src_row[x] as i16;
            if value >= mean.saturating_sub(config.offset) {
                *dst = 255;
            } else {
                *dst = 0;
            }
        }
    });
    result
}

pub(crate) fn adaptive_gaussian_radius3_strided_threshold_rows<const STRIDE: usize>(
    config: AdaptiveThresholdConfig,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    column_sums: &mut Vec<u16>,
) -> EidosResult<()> {
    const K0: u32 = 1;
    const K1: u32 = 6;
    const K2: u32 = 15;
    const K3: u32 = 20;
    const FULL_WEIGHT: u32 = K0 + K1 + K2 + K3 + K2 + K1 + K0;

    let height = src.len();
    let width = src.width();
    column_sums.resize(width.saturating_mul(7).max(width), 0);
    let full_count = FULL_WEIGHT * FULL_WEIGHT;
    let full_upper_table = rounded_threshold_upper_table(full_count, config.offset);
    let full_half_count = full_count / 2;
    let mut horizontal_tags = [usize::MAX; 7];
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        if y >= 3 && y + 3 < height {
            let row_indices = [y - 3, y - 2, y - 1, y, y + 1, y + 2, y + 3];
            let rows = match (
                src.row(row_indices[0]),
                src.row(row_indices[1]),
                src.row(row_indices[2]),
                src.row(row_indices[3]),
                src.row(row_indices[4]),
                src.row(row_indices[5]),
                src.row(row_indices[6]),
            ) {
                (Ok(r0), Ok(r1), Ok(r2), Ok(r3), Ok(r4), Ok(r5), Ok(r6)) => [
                    r0.data(),
                    r1.data(),
                    r2.data(),
                    r3.data(),
                    r4.data(),
                    r5.data(),
                    r6.data(),
                ],
                _ => {
                    result = Err(EidosError::InvalidFrameDescriptor {
                        reason: "adaptive Gaussian threshold source row is outside frame data",
                    });
                    return;
                }
            };
            if width > 6 {
                for (yy, row) in row_indices.into_iter().zip(rows) {
                    let slot = yy % horizontal_tags.len();
                    if horizontal_tags[slot] != yy {
                        let out = &mut column_sums[slot * width..(slot + 1) * width];
                        radius3_horizontal_full_strided_row::<STRIDE>(row, width, out);
                        horizontal_tags[slot] = yy;
                    }
                }
            }

            let src_data = rows[3];
            let dst_data = dst_row.data();
            let left_edge = width.min(3);
            for x in 0..left_edge {
                let (window_sum, horizontal_weight) =
                    radius3_strided_edge_window_from_rows::<STRIDE>(&rows, width, x);
                let count = (horizontal_weight * FULL_WEIGHT).max(1);
                dst_data[x] =
                    radius3_threshold_value(src_data[x * STRIDE], window_sum, count, config.offset);
            }
            if width > 6 {
                let row0 = radius3_horizontal_ring_row(column_sums, width, row_indices[0]);
                let row1 = radius3_horizontal_ring_row(column_sums, width, row_indices[1]);
                let row2 = radius3_horizontal_ring_row(column_sums, width, row_indices[2]);
                let row3 = radius3_horizontal_ring_row(column_sums, width, row_indices[3]);
                let row4 = radius3_horizontal_ring_row(column_sums, width, row_indices[4]);
                let row5 = radius3_horizontal_ring_row(column_sums, width, row_indices[5]);
                let row6 = radius3_horizontal_ring_row(column_sums, width, row_indices[6]);
                #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
                let x = if STRIDE == 1 && config.offset == 5 {
                    super::x86::adaptive_gaussian_radius3_offset5_threshold_row_u16(
                        src_data, STRIDE, row0, row1, row2, row3, row4, row5, row6, dst_data, width,
                    )
                } else {
                    3
                };
                #[cfg(not(all(
                    feature = "x86",
                    any(target_arch = "x86", target_arch = "x86_64")
                )))]
                let mut x = 3;
                for x in x..width - 3 {
                    let window_sum = u32::from(row0[x]) * K0
                        + u32::from(row1[x]) * K1
                        + u32::from(row2[x]) * K2
                        + u32::from(row3[x]) * K3
                        + u32::from(row4[x]) * K2
                        + u32::from(row5[x]) * K1
                        + u32::from(row6[x]) * K0;
                    dst_data[x] = rounded_mean_threshold_value_with_table(
                        src_data[x * STRIDE],
                        window_sum,
                        full_half_count,
                        &full_upper_table,
                    );
                }
            }
            for x in width.saturating_sub(3).max(left_edge)..width {
                let (window_sum, horizontal_weight) =
                    radius3_strided_edge_window_from_rows::<STRIDE>(&rows, width, x);
                let count = (horizontal_weight * FULL_WEIGHT).max(1);
                dst_data[x] =
                    radius3_threshold_value(src_data[x * STRIDE], window_sum, count, config.offset);
            }
            return;
        }

        let column_sums = &mut column_sums[..width];
        let vertical_weight = if y >= 3 && y + 3 < height {
            let rows = match (
                src.row(y - 3),
                src.row(y - 2),
                src.row(y - 1),
                src.row(y),
                src.row(y + 1),
                src.row(y + 2),
                src.row(y + 3),
            ) {
                (Ok(r0), Ok(r1), Ok(r2), Ok(r3), Ok(r4), Ok(r5), Ok(r6)) => [
                    r0.data(),
                    r1.data(),
                    r2.data(),
                    r3.data(),
                    r4.data(),
                    r5.data(),
                    r6.data(),
                ],
                _ => {
                    result = Err(EidosError::InvalidFrameDescriptor {
                        reason: "adaptive Gaussian threshold source row is outside frame data",
                    });
                    return;
                }
            };
            for x in 0..width {
                let sx = x * STRIDE;
                column_sums[x] = (u32::from(rows[0][sx]) * K0
                    + u32::from(rows[1][sx]) * K1
                    + u32::from(rows[2][sx]) * K2
                    + u32::from(rows[3][sx]) * K3
                    + u32::from(rows[4][sx]) * K2
                    + u32::from(rows[5][sx]) * K1
                    + u32::from(rows[6][sx]) * K0) as u16;
            }
            FULL_WEIGHT
        } else {
            column_sums.fill(0);
            let y_min = y.saturating_sub(3);
            let y_max = y.saturating_add(3).min(height.saturating_sub(1));
            let mut weight_sum = 0u32;
            for yy in y_min..=y_max {
                let Ok(src_row) = src.row(yy) else {
                    result = Err(EidosError::InvalidFrameDescriptor {
                        reason: "adaptive Gaussian threshold source row is outside frame data",
                    });
                    return;
                };
                let src_data = src_row.data();
                let weight = radius3_weight(yy + 3 - y);
                weight_sum += weight;
                for (x, sum) in column_sums.iter_mut().enumerate().take(width) {
                    *sum += (u32::from(src_data[x * STRIDE]) * weight) as u16;
                }
            }
            weight_sum
        };

        let Ok(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "adaptive Gaussian threshold source row is outside frame data",
            });
            return;
        };
        let src_data = src_row.data();
        let dst_data = dst_row.data();
        let left_edge = width.min(3);
        for x in 0..left_edge {
            let (window_sum, horizontal_weight) =
                radius3_horizontal_edge_window(column_sums, width, x);
            let count = (horizontal_weight * vertical_weight).max(1);
            dst_data[x] =
                radius3_threshold_value(src_data[x * STRIDE], window_sum, count, config.offset);
        }
        if width > 6 {
            let count = FULL_WEIGHT * vertical_weight;
            let row_upper_table;
            let (upper_table, half_count) = if vertical_weight == FULL_WEIGHT {
                (&full_upper_table, full_half_count)
            } else {
                row_upper_table = rounded_threshold_upper_table(count.max(1), config.offset);
                (&row_upper_table, count / 2)
            };
            for x in 3..width - 3 {
                let window_sum = radius3_horizontal_full_window(column_sums, x);
                dst_data[x] = rounded_mean_threshold_value_with_table(
                    src_data[x * STRIDE],
                    window_sum,
                    half_count,
                    &upper_table,
                );
            }
        }
        for x in width.saturating_sub(3).max(left_edge)..width {
            let (window_sum, horizontal_weight) =
                radius3_horizontal_edge_window(column_sums, width, x);
            let count = (horizontal_weight * vertical_weight).max(1);
            dst_data[x] =
                radius3_threshold_value(src_data[x * STRIDE], window_sum, count, config.offset);
        }
    });
    result
}

pub(crate) fn adaptive_gaussian_radius3_source_threshold_rows(
    config: AdaptiveThresholdConfig,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    column_sums: &mut Vec<u16>,
) -> EidosResult<()> {
    const K0: u32 = 1;
    const K1: u32 = 6;
    const K2: u32 = 15;
    const K3: u32 = 20;
    const FULL_WEIGHT: u32 = K0 + K1 + K2 + K3 + K2 + K1 + K0;

    let height = src.len();
    let width = src.width();
    column_sums.resize(width, 0);
    let full_count = FULL_WEIGHT * FULL_WEIGHT;
    let full_upper_table = rounded_threshold_upper_table(full_count, config.offset);
    let full_half_count = full_count / 2;
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let vertical_weight = if y >= 3 && y + 3 < height {
            let rows = match (
                src.row(y - 3),
                src.row(y - 2),
                src.row(y - 1),
                src.row(y),
                src.row(y + 1),
                src.row(y + 2),
                src.row(y + 3),
            ) {
                (Ok(r0), Ok(r1), Ok(r2), Ok(r3), Ok(r4), Ok(r5), Ok(r6)) => {
                    [r0, r1, r2, r3, r4, r5, r6]
                }
                _ => {
                    result = Err(EidosError::InvalidFrameDescriptor {
                        reason: "adaptive Gaussian threshold source row is outside frame data",
                    });
                    return;
                }
            };
            for x in 0..width {
                column_sums[x] = (u32::from(radius3_luma_value(rows[0], x)) * K0
                    + u32::from(radius3_luma_value(rows[1], x)) * K1
                    + u32::from(radius3_luma_value(rows[2], x)) * K2
                    + u32::from(radius3_luma_value(rows[3], x)) * K3
                    + u32::from(radius3_luma_value(rows[4], x)) * K2
                    + u32::from(radius3_luma_value(rows[5], x)) * K1
                    + u32::from(radius3_luma_value(rows[6], x)) * K0)
                    as u16;
            }
            FULL_WEIGHT
        } else {
            column_sums.fill(0);
            let y_min = y.saturating_sub(3);
            let y_max = y.saturating_add(3).min(height.saturating_sub(1));
            let mut weight_sum = 0u32;
            for yy in y_min..=y_max {
                let Ok(src_row) = src.row(yy) else {
                    result = Err(EidosError::InvalidFrameDescriptor {
                        reason: "adaptive Gaussian threshold source row is outside frame data",
                    });
                    return;
                };
                let weight = radius3_weight(yy + 3 - y);
                weight_sum += weight;
                for (x, sum) in column_sums.iter_mut().enumerate().take(width) {
                    *sum += (u32::from(radius3_luma_value(src_row, x)) * weight) as u16;
                }
            }
            weight_sum
        };

        let Ok(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "adaptive Gaussian threshold source row is outside frame data",
            });
            return;
        };
        let dst_data = dst_row.data();
        let left_edge = width.min(3);
        for (x, dst) in dst_data.iter_mut().enumerate().take(left_edge) {
            let (window_sum, horizontal_weight) =
                radius3_horizontal_edge_window(column_sums, width, x);
            let count = (horizontal_weight * vertical_weight).max(1);
            *dst = radius3_threshold_value(
                radius3_luma_value(src_row, x),
                window_sum,
                count,
                config.offset,
            );
        }
        if width > 6 {
            let count = (FULL_WEIGHT * vertical_weight).max(1);
            let row_upper_table;
            let (upper_table, half_count) = if vertical_weight == FULL_WEIGHT {
                (&full_upper_table, full_half_count)
            } else {
                row_upper_table = rounded_threshold_upper_table(count, config.offset);
                (&row_upper_table, count / 2)
            };
            for x in 3..width - 3 {
                let window_sum = radius3_horizontal_full_window(column_sums, x);
                dst_data[x] = rounded_mean_threshold_value_with_table(
                    radius3_luma_value(src_row, x),
                    window_sum,
                    half_count,
                    &upper_table,
                );
            }
        }
        for x in width.saturating_sub(3).max(left_edge)..width {
            let (window_sum, horizontal_weight) =
                radius3_horizontal_edge_window(column_sums, width, x);
            let count = (horizontal_weight * vertical_weight).max(1);
            dst_data[x] = radius3_threshold_value(
                radius3_luma_value(src_row, x),
                window_sum,
                count,
                config.offset,
            );
        }
    });
    result
}

pub(crate) fn adaptive_gaussian_radius3_luma_ring_threshold_rows(
    config: AdaptiveThresholdConfig,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    column_sums: &mut Vec<u16>,
    luma_row_ring: &mut Vec<u8>,
    luma_row_tags: &mut Vec<usize>,
) -> EidosResult<()> {
    const K0: u32 = 1;
    const K1: u32 = 6;
    const K2: u32 = 15;
    const K3: u32 = 20;
    const FULL_WEIGHT: u32 = K0 + K1 + K2 + K3 + K2 + K1 + K0;

    let height = src.len();
    let width = src.width();
    column_sums.resize(width, 0);
    luma_row_ring.resize(width.saturating_mul(7), 0);
    luma_row_tags.clear();
    luma_row_tags.resize(7, usize::MAX);
    let full_count = FULL_WEIGHT * FULL_WEIGHT;
    let full_upper_table = rounded_threshold_upper_table(full_count, config.offset);
    let full_half_count = full_count / 2;

    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let vertical_weight = if y >= 3 && y + 3 < height {
            let row_indices = [y - 3, y - 2, y - 1, y, y + 1, y + 2, y + 3];
            let mut slots = [0usize; 7];
            for (slot, yy) in slots.iter_mut().zip(row_indices) {
                match ensure_luma_ring_row(src, width, yy, luma_row_ring, luma_row_tags) {
                    Ok(row_slot) => *slot = row_slot,
                    Err(err) => {
                        result = Err(err);
                        return;
                    }
                }
            }
            let row0 = &luma_row_ring[slots[0] * width..(slots[0] + 1) * width];
            let row1 = &luma_row_ring[slots[1] * width..(slots[1] + 1) * width];
            let row2 = &luma_row_ring[slots[2] * width..(slots[2] + 1) * width];
            let row3 = &luma_row_ring[slots[3] * width..(slots[3] + 1) * width];
            let row4 = &luma_row_ring[slots[4] * width..(slots[4] + 1) * width];
            let row5 = &luma_row_ring[slots[5] * width..(slots[5] + 1) * width];
            let row6 = &luma_row_ring[slots[6] * width..(slots[6] + 1) * width];
            #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
            let start = super::x86::gaussian_radius3_vertical_u16(
                [row0, row1, row2, row3, row4, row5, row6],
                column_sums,
                width,
            );
            #[cfg(not(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))))]
            let start = 0;
            for x in start..width {
                column_sums[x] = (u32::from(row0[x]) * K0
                    + u32::from(row1[x]) * K1
                    + u32::from(row2[x]) * K2
                    + u32::from(row3[x]) * K3
                    + u32::from(row4[x]) * K2
                    + u32::from(row5[x]) * K1
                    + u32::from(row6[x]) * K0) as u16;
            }
            FULL_WEIGHT
        } else {
            column_sums.fill(0);
            let y_min = y.saturating_sub(3);
            let y_max = y.saturating_add(3).min(height.saturating_sub(1));
            let mut weight_sum = 0u32;
            for yy in y_min..=y_max {
                let weight = radius3_weight(yy + 3 - y);
                weight_sum += weight;
                let row_slot =
                    match ensure_luma_ring_row(src, width, yy, luma_row_ring, luma_row_tags) {
                        Ok(row_slot) => row_slot,
                        Err(err) => {
                            result = Err(err);
                            return;
                        }
                    };
                let src_row = &luma_row_ring[row_slot * width..(row_slot + 1) * width];
                for (sum, value) in column_sums.iter_mut().zip(src_row.iter().copied()) {
                    *sum += (u32::from(value) * weight) as u16;
                }
            }
            weight_sum
        };

        let src_row_slot = match ensure_luma_ring_row(src, width, y, luma_row_ring, luma_row_tags) {
            Ok(row_slot) => row_slot,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let src_row = &luma_row_ring[src_row_slot * width..(src_row_slot + 1) * width];
        let dst_data = dst_row.data();
        let left_end = width.min(3);
        for x in 0..left_end {
            let (window_sum, horizontal_weight) =
                radius3_horizontal_edge_window(column_sums, width, x);
            let count = (horizontal_weight * vertical_weight).max(1);
            dst_data[x] = radius3_threshold_value(src_row[x], window_sum, count, config.offset);
        }
        if width > 6 {
            let count = (FULL_WEIGHT * vertical_weight).max(1);
            let row_upper_table;
            let (upper_table, half_count) = if vertical_weight == FULL_WEIGHT {
                (&full_upper_table, full_half_count)
            } else {
                row_upper_table = rounded_threshold_upper_table(count, config.offset);
                (&row_upper_table, count / 2)
            };
            for x in 3..width - 3 {
                let window_sum = radius3_horizontal_full_window(column_sums, x);
                dst_data[x] = rounded_mean_threshold_value_with_table(
                    src_row[x],
                    window_sum,
                    half_count,
                    &upper_table,
                );
            }
        }
        let right_start = if width > 6 { width - 3 } else { left_end };
        for x in right_start..width {
            let (window_sum, horizontal_weight) =
                radius3_horizontal_edge_window(column_sums, width, x);
            let count = (horizontal_weight * vertical_weight).max(1);
            dst_data[x] = radius3_threshold_value(src_row[x], window_sum, count, config.offset);
        }
    });
    result
}

pub(crate) fn adaptive_gaussian_radius3_threshold_rows(
    config: AdaptiveThresholdConfig,
    values: &[u8],
    width: usize,
    height: usize,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    column_sums: &mut Vec<u16>,
) -> EidosResult<()> {
    const K0: u32 = 1;
    const K1: u32 = 6;
    const K2: u32 = 15;
    const K3: u32 = 20;
    const FULL_WEIGHT: u32 = K0 + K1 + K2 + K3 + K2 + K1 + K0;

    column_sums.resize(width, 0);
    let full_count = FULL_WEIGHT * FULL_WEIGHT;
    let full_upper_table = rounded_threshold_upper_table(full_count, config.offset);
    let full_half_count = full_count / 2;
    let result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let vertical_weight = if y >= 3 && y + 3 < height {
            let y0 = (y - 3) * width;
            let y1 = (y - 2) * width;
            let y2 = (y - 1) * width;
            let y3 = y * width;
            let y4 = (y + 1) * width;
            let y5 = (y + 2) * width;
            let y6 = (y + 3) * width;
            for x in 0..width {
                column_sums[x] = (u32::from(values[y0 + x]) * K0
                    + u32::from(values[y1 + x]) * K1
                    + u32::from(values[y2 + x]) * K2
                    + u32::from(values[y3 + x]) * K3
                    + u32::from(values[y4 + x]) * K2
                    + u32::from(values[y5 + x]) * K1
                    + u32::from(values[y6 + x]) * K0) as u16;
            }
            FULL_WEIGHT
        } else {
            column_sums.fill(0);
            let y_min = y.saturating_sub(3);
            let y_max = y.saturating_add(3).min(height.saturating_sub(1));
            let mut weight_sum = 0u32;
            for yy in y_min..=y_max {
                let weight = radius3_weight(yy + 3 - y);
                weight_sum += weight;
                let src_row = &values[yy * width..(yy + 1) * width];
                for (sum, value) in column_sums.iter_mut().zip(src_row.iter().copied()) {
                    *sum += (u32::from(value) * weight) as u16;
                }
            }
            weight_sum
        };

        let src_row = &values[y * width..(y + 1) * width];
        let dst_data = dst_row.data();
        let left_edge = width.min(3);
        for (x, dst) in dst_data.iter_mut().enumerate().take(left_edge) {
            let (window_sum, horizontal_weight) =
                radius3_horizontal_edge_window(column_sums, width, x);
            let count = (horizontal_weight * vertical_weight).max(1);
            *dst = radius3_threshold_value(src_row[x], window_sum, count, config.offset);
        }
        if width > 6 {
            let count = (FULL_WEIGHT * vertical_weight).max(1);
            let row_upper_table;
            let (upper_table, half_count) = if vertical_weight == FULL_WEIGHT {
                (&full_upper_table, full_half_count)
            } else {
                row_upper_table = rounded_threshold_upper_table(count, config.offset);
                (&row_upper_table, count / 2)
            };
            for x in 3..width - 3 {
                let window_sum = radius3_horizontal_full_window(column_sums, x);
                dst_data[x] = rounded_mean_threshold_value_with_table(
                    src_row[x],
                    window_sum,
                    half_count,
                    &upper_table,
                );
            }
        }
        for x in width.saturating_sub(3).max(left_edge)..width {
            let (window_sum, horizontal_weight) =
                radius3_horizontal_edge_window(column_sums, width, x);
            let count = (horizontal_weight * vertical_weight).max(1);
            dst_data[x] = radius3_threshold_value(src_row[x], window_sum, count, config.offset);
        }
    });
    result
}

#[inline(always)]
pub(crate) fn radius3_horizontal_full_strided_row<const STRIDE: usize>(
    data: &[u8],
    width: usize,
    out: &mut [u16],
) {
    for x in 3..width.saturating_sub(3) {
        let sx = x * STRIDE;
        out[x] = (u32::from(data[(x - 3) * STRIDE])
            + u32::from(data[(x - 2) * STRIDE]) * 6
            + u32::from(data[(x - 1) * STRIDE]) * 15
            + u32::from(data[sx]) * 20
            + u32::from(data[(x + 1) * STRIDE]) * 15
            + u32::from(data[(x + 2) * STRIDE]) * 6
            + u32::from(data[(x + 3) * STRIDE])) as u16;
    }
}

#[inline(always)]
pub(crate) fn radius3_horizontal_ring_row(
    horizontal_sums: &[u16],
    width: usize,
    y: usize,
) -> &[u16] {
    let slot = y % 7;
    &horizontal_sums[slot * width..(slot + 1) * width]
}

#[inline(always)]
pub(crate) fn radius3_strided_edge_window_from_rows<const STRIDE: usize>(
    rows: &[&[u8]; 7],
    width: usize,
    x: usize,
) -> (u32, u32) {
    let x_min = x.saturating_sub(3);
    let x_max = x.saturating_add(3).min(width.saturating_sub(1));
    let mut sum = 0u32;
    let mut horizontal_weight = 0u32;
    for xx in x_min..=x_max {
        let wx = radius3_weight(xx + 3 - x);
        horizontal_weight += wx;
        let sx = xx * STRIDE;
        sum += u32::from(rows[0][sx]) * wx
            + u32::from(rows[1][sx]) * (6 * wx)
            + u32::from(rows[2][sx]) * (15 * wx)
            + u32::from(rows[3][sx]) * (20 * wx)
            + u32::from(rows[4][sx]) * (15 * wx)
            + u32::from(rows[5][sx]) * (6 * wx)
            + u32::from(rows[6][sx]) * wx;
    }
    (sum, horizontal_weight)
}

#[inline(always)]
pub(crate) fn radius3_horizontal_full_window(column_sums: &[u16], x: usize) -> u32 {
    u32::from(column_sums[x - 3])
        + u32::from(column_sums[x - 2]) * 6
        + u32::from(column_sums[x - 1]) * 15
        + u32::from(column_sums[x]) * 20
        + u32::from(column_sums[x + 1]) * 15
        + u32::from(column_sums[x + 2]) * 6
        + u32::from(column_sums[x + 3])
}

#[inline(always)]
pub(crate) fn radius3_horizontal_edge_window(
    column_sums: &[u16],
    width: usize,
    x: usize,
) -> (u32, u32) {
    let x_min = x.saturating_sub(3);
    let x_max = x.saturating_add(3).min(width.saturating_sub(1));
    let mut sum = 0u32;
    let mut weight_sum = 0u32;
    for xx in x_min..=x_max {
        let weight = radius3_weight(xx + 3 - x);
        weight_sum += weight;
        sum += u32::from(column_sums[xx]) * weight;
    }
    (sum, weight_sum)
}

#[inline(always)]
pub(crate) fn radius3_threshold_value(value: u8, window_sum: u32, count: u32, offset: i16) -> u8 {
    rounded_mean_threshold_value(value, window_sum, count, offset)
}

#[inline(always)]
pub(crate) fn rounded_mean_threshold_value(
    value: u8,
    window_sum: u32,
    count: u32,
    offset: i16,
) -> u8 {
    let adjusted = i32::from(value) + i32::from(offset);
    if adjusted < 0 {
        return 0;
    }
    let rounded_numerator = u64::from(window_sum) + u64::from(count / 2);
    let upper = (adjusted as u64 + 1).saturating_mul(u64::from(count));
    if rounded_numerator < upper { 255 } else { 0 }
}

pub(crate) fn rounded_threshold_upper_table(count: u32, offset: i16) -> [u32; 256] {
    let mut table = [0u32; 256];
    for (value, upper) in table.iter_mut().enumerate() {
        let adjusted = value as i32 + i32::from(offset);
        if adjusted >= 0 {
            *upper = (adjusted as u32 + 1).saturating_mul(count);
        }
    }
    table
}

#[inline(always)]
pub(crate) fn rounded_mean_threshold_value_with_table(
    value: u8,
    window_sum: u32,
    half_count: u32,
    upper_table: &[u32; 256],
) -> u8 {
    let upper = upper_table[value as usize];
    if upper != 0 && window_sum + half_count < upper {
        255
    } else {
        0
    }
}

pub(crate) fn ensure_luma_ring_row(
    src: eidos_frame::LumaRows<'_>,
    width: usize,
    y: usize,
    luma_row_ring: &mut [u8],
    luma_row_tags: &mut [usize],
) -> EidosResult<usize> {
    let slot = y % luma_row_tags.len();
    if luma_row_tags[slot] == y {
        return Ok(slot);
    }
    let row = src.row(y)?;
    let out = &mut luma_row_ring[slot * width..(slot + 1) * width];
    match row.kind() {
        LumaSourceKind::Yuyv => {
            for (dst, pixel) in out.iter_mut().zip(row.data().chunks_exact(2)) {
                *dst = pixel[0];
            }
        }
        LumaSourceKind::PackedColor(channels) => {
            fill_packed_luma_row_for_channels(row.data(), width, channels, out)
        }
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "adaptive Gaussian luma row ring requires a derived-luma source row",
            });
        }
    }
    luma_row_tags[slot] = y;
    Ok(slot)
}

#[inline]
pub(crate) fn fill_packed_luma_row(
    data: &[u8],
    width: usize,
    bpp: usize,
    offsets: (usize, usize, usize),
    out: &mut [u8],
) {
    match (bpp, offsets) {
        (3, (0, 1, 2)) => eidos_frame::packed_luma_row(PackedChannels::Rgb, width, data, out),
        (3, (2, 1, 0)) => eidos_frame::packed_luma_row(PackedChannels::Bgr, width, data, out),
        (4, (0, 1, 2)) => eidos_frame::packed_luma_row(PackedChannels::Rgba, width, data, out),
        (4, (2, 1, 0)) => eidos_frame::packed_luma_row(PackedChannels::Bgra, width, data, out),
        _ => {
            for (dst, pixel) in out.iter_mut().zip(data.chunks_exact(bpp)).take(width) {
                *dst = packed_luma_fast(pixel, offsets);
            }
        }
    }
}

#[inline]
pub(crate) fn fill_packed_luma_row_for_channels(
    data: &[u8],
    width: usize,
    channels: PackedChannels,
    out: &mut [u8],
) {
    eidos_frame::packed_luma_row(channels, width, data, out);
}

#[inline]
pub(crate) fn radius3_weight(index: usize) -> u32 {
    const WEIGHTS: [u32; 7] = [1, 6, 15, 20, 15, 6, 1];
    WEIGHTS[index]
}

#[inline]
pub(crate) fn radius3_luma_value(row: eidos_frame::LumaRow<'_>, x: usize) -> u8 {
    match row.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => row.data()[x],
        LumaSourceKind::Yuyv => row.data()[x * 2],
        LumaSourceKind::PackedColor(channels) => {
            let bpp = channels.bytes_per_pixel();
            let start = x * bpp;
            packed_luma_fast(
                &row.data()[start..start + bpp],
                packed_rgb_offsets(channels),
            )
        }
    }
}

pub(crate) fn materialize_luma(
    src: eidos_frame::LumaRows<'_>,
    width: usize,
    height: usize,
    dst: &mut [u8],
) -> EidosResult<()> {
    for y in 0..height {
        let row = src.row(y)?;
        let out = &mut dst[y * width..(y + 1) * width];
        match row.kind() {
            LumaSourceKind::Native | LumaSourceKind::Nv12 => {
                out.copy_from_slice(&row.data()[..width]);
            }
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
        }
    }
    Ok(())
}
