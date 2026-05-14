pub(super) trait Bilateral3x3Backend {
    fn disc_interior(
        a: &[u8],
        b: &[u8],
        c: &[u8],
        x: usize,
        side_weights: &[u32],
        center_weight: u32,
    ) -> u8;

    fn square_interior(
        a: &[u8],
        b: &[u8],
        c: &[u8],
        x: usize,
        corner_weights: &[u32],
        side_weights: &[u32],
        center_weight: u32,
    ) -> u8;
}

pub(super) struct ScalarBilateral3x3;

#[derive(Clone, Copy)]
pub(super) struct BilateralWeightedSampleTables<'a> {
    pub(super) side_weights: &'a [u32],
    pub(super) side_weighted_samples: &'a [u32],
}

impl Bilateral3x3Backend for ScalarBilateral3x3 {
    #[inline(always)]
    fn disc_interior(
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
    fn square_interior(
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
}

impl ScalarBilateral3x3 {
    #[inline(always)]
    pub(super) fn disc_interior_row(
        a: &[u8],
        b: &[u8],
        c: &[u8],
        dst: &mut [u8],
        side_weights: &[u32],
        center_weight: u32,
    ) {
        let end = dst.len().saturating_sub(1);
        let mut x = 1usize;
        while x + 3 < end {
            dst[x] = Self::disc_interior(a, b, c, x, side_weights, center_weight);
            dst[x + 1] = Self::disc_interior(a, b, c, x + 1, side_weights, center_weight);
            dst[x + 2] = Self::disc_interior(a, b, c, x + 2, side_weights, center_weight);
            dst[x + 3] = Self::disc_interior(a, b, c, x + 3, side_weights, center_weight);
            x += 4;
        }
        while x < end {
            dst[x] = Self::disc_interior(a, b, c, x, side_weights, center_weight);
            x += 1;
        }
    }

    #[inline(always)]
    pub(super) fn disc_interior_row_with_tables(
        a: &[u8],
        b: &[u8],
        c: &[u8],
        dst: &mut [u8],
        tables: BilateralWeightedSampleTables<'_>,
        center_weight: u32,
    ) {
        let end = dst.len().saturating_sub(1);
        let mut x = 1usize;
        while x + 3 < end {
            dst[x] = Self::disc_interior_with_tables(a, b, c, x, tables, center_weight);
            dst[x + 1] = Self::disc_interior_with_tables(a, b, c, x + 1, tables, center_weight);
            dst[x + 2] = Self::disc_interior_with_tables(a, b, c, x + 2, tables, center_weight);
            dst[x + 3] = Self::disc_interior_with_tables(a, b, c, x + 3, tables, center_weight);
            x += 4;
        }
        while x < end {
            dst[x] = Self::disc_interior_with_tables(a, b, c, x, tables, center_weight);
            x += 1;
        }
    }

    #[inline(always)]
    pub(super) fn square_interior_row(
        a: &[u8],
        b: &[u8],
        c: &[u8],
        dst: &mut [u8],
        corner_weights: &[u32],
        side_weights: &[u32],
        center_weight: u32,
    ) {
        let end = dst.len().saturating_sub(1);
        let mut x = 1usize;
        while x + 3 < end {
            dst[x] = Self::square_interior(a, b, c, x, corner_weights, side_weights, center_weight);
            dst[x + 1] =
                Self::square_interior(a, b, c, x + 1, corner_weights, side_weights, center_weight);
            dst[x + 2] =
                Self::square_interior(a, b, c, x + 2, corner_weights, side_weights, center_weight);
            dst[x + 3] =
                Self::square_interior(a, b, c, x + 3, corner_weights, side_weights, center_weight);
            x += 4;
        }
        while x < end {
            dst[x] = Self::square_interior(a, b, c, x, corner_weights, side_weights, center_weight);
            x += 1;
        }
    }

    #[inline(always)]
    pub(super) fn disc_interior_with_tables(
        a: &[u8],
        b: &[u8],
        c: &[u8],
        x: usize,
        tables: BilateralWeightedSampleTables<'_>,
        center_weight: u32,
    ) -> u8 {
        let center = b[x];
        let center_index = usize::from(center) << 8;
        let mut weighted = u32::from(center) * center_weight;
        let mut weight_sum = center_weight;
        let sample = a[x];
        let diff = sample.abs_diff(center) as usize;
        weighted += tables.side_weighted_samples[center_index | usize::from(sample)];
        weight_sum += tables.side_weights[diff];
        let sample = b[x - 1];
        let diff = sample.abs_diff(center) as usize;
        weighted += tables.side_weighted_samples[center_index | usize::from(sample)];
        weight_sum += tables.side_weights[diff];
        let sample = b[x + 1];
        let diff = sample.abs_diff(center) as usize;
        weighted += tables.side_weighted_samples[center_index | usize::from(sample)];
        weight_sum += tables.side_weights[diff];
        let sample = c[x];
        let diff = sample.abs_diff(center) as usize;
        weighted += tables.side_weighted_samples[center_index | usize::from(sample)];
        weight_sum += tables.side_weights[diff];
        ((weighted + weight_sum / 2) / weight_sum) as u8
    }
}
