//! The 7-tap Gaussian passes on portable 8-lane `f32` vectors (`wide`),
//! with the scalar pass's operation order.

use super::GAUSSIAN_7;
use wide::f32x8;

fn widen(bytes: &[u8]) -> f32x8 {
    f32x8::new(core::array::from_fn(|i| f32::from(bytes[i])))
}

/// Row taps for the first whole blocks of 8 outputs; returns how many
/// outputs it wrote.
pub(crate) fn blur_row(src: &[u8], dst: &mut [f32]) -> usize {
    let k = GAUSSIAN_7.map(f32x8::splat);
    let mut x = 0;
    while x + 8 <= dst.len() {
        let mut sum = k[0] * widen(&src[x..x + 8]);
        for i in 1..7 {
            sum += k[i] * widen(&src[x + i..x + i + 8]);
        }
        dst[x..x + 8].copy_from_slice(&sum.to_array());
        x += 8;
    }
    x
}

/// Column taps and rounding for the first whole blocks of 8 outputs.
pub(crate) fn blur_column(rows: &[&[f32]; 7], dst: &mut [u8]) -> usize {
    let k = GAUSSIAN_7.map(f32x8::splat);
    let load = |row: &[f32], x: usize| f32x8::new(row[x..x + 8].try_into().expect("8 lanes"));
    let mut x = 0;
    while x + 8 <= dst.len() {
        let mut sum = k[3] * load(rows[3], x);
        for i in 1..4 {
            sum += k[3 + i] * (load(rows[3 + i], x) + load(rows[3 - i], x));
        }
        // Round half to even by adding and subtracting 2^23 (the sums are
        // non-negative and far below 2^22), as the scalar pass does.
        let magic = f32x8::splat(8_388_608.0);
        let rounded = ((sum + magic) - magic).to_array();
        for (o, v) in dst[x..x + 8].iter_mut().zip(rounded) {
            *o = v.clamp(0.0, 255.0) as u8;
        }
        x += 8;
    }
    x
}
