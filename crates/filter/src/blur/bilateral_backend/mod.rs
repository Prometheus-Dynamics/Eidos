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
