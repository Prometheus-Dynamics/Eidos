use super::*;
pub(crate) fn demosaic_pixel_from_rows(
    rows: BayerRows<'_>,
    plan: BayerDemosaicPlan,
    y: usize,
    width: usize,
    x: usize,
) -> crate::Rgb8 {
    let mut sums = [0u16; 3];
    let mut counts = [0u16; 3];
    let x_start = x.saturating_sub(1);
    let x_end = x.saturating_add(1).min(width.saturating_sub(1));
    for row in rows.rows.iter().take(rows.len).copied() {
        for xx in x_start..=x_end {
            let value = row.data[xx] as u16;
            let index = plan.color_index(xx, row.y);
            sums[index] += value;
            counts[index] += 1;
        }
    }
    let measured = rows.center[x];
    let measured_index = plan.color_index(x, y);
    crate::Rgb8 {
        r: average_or_measured(0, measured_index, sums[0], counts[0], measured),
        g: average_or_measured(1, measured_index, sums[1], counts[1], measured),
        b: average_or_measured(2, measured_index, sums[2], counts[2], measured),
    }
}

#[inline(always)]
pub(crate) fn avg_bayer_sum2(sum: u16) -> u8 {
    AVG2_TABLE[sum as usize]
}

#[inline(always)]
pub(crate) fn avg_bayer_sum4(sum: u16) -> u8 {
    AVG4_TABLE[sum as usize]
}

#[inline(always)]
pub(crate) fn avg_bayer_sum5(sum: u16) -> u8 {
    AVG5_TABLE[sum as usize]
}

const AVG2_TABLE: [u8; 511] = avg2_table();
const AVG4_TABLE: [u8; 1021] = avg4_table();
const AVG5_TABLE: [u8; 1276] = avg5_table();

const fn avg2_table() -> [u8; 511] {
    let mut table = [0u8; 511];
    let mut i = 0usize;
    while i < table.len() {
        table[i] = ((i as u16 + 1) >> 1) as u8;
        i += 1;
    }
    table
}

const fn avg4_table() -> [u8; 1021] {
    let mut table = [0u8; 1021];
    let mut i = 0usize;
    while i < table.len() {
        table[i] = ((i as u16 + 2) >> 2) as u8;
        i += 1;
    }
    table
}

const fn avg5_table() -> [u8; 1276] {
    let mut table = [0u8; 1276];
    let mut i = 0usize;
    while i < table.len() {
        table[i] = ((i as u16 + 2) / 5) as u8;
        i += 1;
    }
    table
}

pub(crate) fn average_or_measured(
    channel_index: usize,
    measured_index: usize,
    sum: u16,
    count: u16,
    measured: u8,
) -> u8 {
    if channel_index == measured_index {
        measured
    } else {
        (sum + count / 2)
            .checked_div(count)
            .map_or(measured, |average| average as u8)
    }
}
