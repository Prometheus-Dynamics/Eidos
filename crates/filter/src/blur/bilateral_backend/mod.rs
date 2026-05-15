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
        while x + 7 < end {
            dst[x] = Self::disc_interior(a, b, c, x, side_weights, center_weight);
            dst[x + 1] = Self::disc_interior(a, b, c, x + 1, side_weights, center_weight);
            dst[x + 2] = Self::disc_interior(a, b, c, x + 2, side_weights, center_weight);
            dst[x + 3] = Self::disc_interior(a, b, c, x + 3, side_weights, center_weight);
            dst[x + 4] = Self::disc_interior(a, b, c, x + 4, side_weights, center_weight);
            dst[x + 5] = Self::disc_interior(a, b, c, x + 5, side_weights, center_weight);
            dst[x + 6] = Self::disc_interior(a, b, c, x + 6, side_weights, center_weight);
            dst[x + 7] = Self::disc_interior(a, b, c, x + 7, side_weights, center_weight);
            x += 8;
        }
        while x < end {
            dst[x] = Self::disc_interior(a, b, c, x, side_weights, center_weight);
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
        while x + 7 < end {
            dst[x] = Self::square_interior(a, b, c, x, corner_weights, side_weights, center_weight);
            dst[x + 1] =
                Self::square_interior(a, b, c, x + 1, corner_weights, side_weights, center_weight);
            dst[x + 2] =
                Self::square_interior(a, b, c, x + 2, corner_weights, side_weights, center_weight);
            dst[x + 3] =
                Self::square_interior(a, b, c, x + 3, corner_weights, side_weights, center_weight);
            dst[x + 4] =
                Self::square_interior(a, b, c, x + 4, corner_weights, side_weights, center_weight);
            dst[x + 5] =
                Self::square_interior(a, b, c, x + 5, corner_weights, side_weights, center_weight);
            dst[x + 6] =
                Self::square_interior(a, b, c, x + 6, corner_weights, side_weights, center_weight);
            dst[x + 7] =
                Self::square_interior(a, b, c, x + 7, corner_weights, side_weights, center_weight);
            x += 8;
        }
        while x < end {
            dst[x] = Self::square_interior(a, b, c, x, corner_weights, side_weights, center_weight);
            x += 1;
        }
    }
}
