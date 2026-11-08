#[allow(unused_imports)]
use eidos_core::prelude::*;

#[cfg(all(feature = "x86", target_arch = "x86"))]
use core::arch::x86::{
    __m128i, _mm_and_si128, _mm_cmpeq_epi8, _mm_loadu_si128, _mm_max_epu8, _mm_min_epu8,
    _mm_movemask_epi8, _mm_set1_epi8, _mm_storeu_si128, _mm_subs_epu8,
};

#[allow(dead_code)]
fn local_contrast_active(
    luma: &[u8],
    width: usize,
    height: usize,
    x: usize,
    y: usize,
    radius: usize,
    contrast: u8,
) -> bool {
    let y0 = y.saturating_sub(radius);
    let y1 = (y + radius + 1).min(height);
    let x0 = x.saturating_sub(radius);
    let x1 = (x + radius + 1).min(width);
    let mut min_v = u8::MAX;
    let mut max_v = u8::MIN;
    for yy in y0..y1 {
        let row = &luma[yy * width + x0..yy * width + x1];
        for value in row {
            min_v = min_v.min(*value);
            max_v = max_v.max(*value);
        }
    }
    max_v.saturating_sub(min_v) >= contrast
}

#[cfg(test)]
mod tests {}
