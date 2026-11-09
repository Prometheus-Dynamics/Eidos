#![allow(unsafe_code)]
//! NEON halves of the histogram row counts: the packed pixels split into
//! channel registers (and, for the joint histogram, into bin indices) sixteen
//! pixels a step; each index then counts in its own scalar store, as there
//! is no vector store-increment. Saturation stays per increment.

use core::arch::aarch64::*;

#[inline(always)]
fn bump(bin: &mut u32) {
    *bin = bin.saturating_add(1);
}

/// Adds `width` packed pixels of `row` to `histograms`, channel `c` taking
/// byte `order[c]`; four-byte pixels count four channels.
#[inline]
pub(crate) fn count_packed_row(
    histograms: &mut [[u32; 256]; 4],
    row: &[u8],
    width: usize,
    order: [usize; 4],
    bytes_per_pixel: usize,
) {
    let width = width.min(row.len() / bytes_per_pixel);
    // SAFETY: NEON is baseline on aarch64; `width` pixels are inside `row`.
    unsafe { count_packed_row_neon(histograms, row, width, order, bytes_per_pixel) }
}

#[target_feature(enable = "neon")]
fn count_packed_row_neon(
    histograms: &mut [[u32; 256]; 4],
    row: &[u8],
    width: usize,
    order: [usize; 4],
    bytes_per_pixel: usize,
) {
    let channels = bytes_per_pixel.min(4);
    let mut pixel = 0;
    let mut split = [[0u8; 16]; 4];
    while pixel + 16 <= width {
        // SAFETY: the 16 pixels from `pixel` are inside `row`, and each
        // `split` entry holds 16 bytes.
        unsafe {
            let src = row.as_ptr().add(pixel * bytes_per_pixel);
            if bytes_per_pixel == 4 {
                let v = vld4q_u8(src);
                vst1q_u8(split[0].as_mut_ptr(), v.0);
                vst1q_u8(split[1].as_mut_ptr(), v.1);
                vst1q_u8(split[2].as_mut_ptr(), v.2);
                vst1q_u8(split[3].as_mut_ptr(), v.3);
            } else {
                let v = vld3q_u8(src);
                vst1q_u8(split[0].as_mut_ptr(), v.0);
                vst1q_u8(split[1].as_mut_ptr(), v.1);
                vst1q_u8(split[2].as_mut_ptr(), v.2);
            }
        }
        for (histogram, offset) in histograms.iter_mut().zip(order).take(channels) {
            for &value in &split[offset] {
                bump(&mut histogram[usize::from(value)]);
            }
        }
        pixel += 16;
    }
    for px in row[pixel * bytes_per_pixel..width * bytes_per_pixel].chunks_exact(bytes_per_pixel) {
        for (histogram, offset) in histograms.iter_mut().zip(order).take(channels) {
            bump(&mut histogram[usize::from(px[offset])]);
        }
    }
}

/// Adds `width` packed pixels to the joint histogram of the bytes at
/// `first` and `second`, `bins` bins (`1..=256`) per channel.
#[inline]
pub(crate) fn count_joint_row(
    histogram: &mut [u32],
    row: &[u8],
    width: usize,
    [first, second]: [usize; 2],
    bytes_per_pixel: usize,
    bins: usize,
) {
    let width = width.min(row.len() / bytes_per_pixel);
    // SAFETY: NEON is baseline on aarch64; `width` pixels are inside `row`.
    unsafe {
        count_joint_row_neon(
            histogram,
            row,
            width,
            [first, second],
            bytes_per_pixel,
            bins,
        );
    }
}

#[target_feature(enable = "neon")]
fn count_joint_row_neon(
    histogram: &mut [u32],
    row: &[u8],
    width: usize,
    [first, second]: [usize; 2],
    bytes_per_pixel: usize,
    bins: usize,
) {
    let mut pixel = 0;
    let mut indices = [0u16; 16];
    while pixel + 16 <= width {
        // SAFETY: the 16 pixels from `pixel` are inside `row`, and `indices`
        // holds sixteen `u16`.
        unsafe {
            let src = row.as_ptr().add(pixel * bytes_per_pixel);
            let (a, b) = if bytes_per_pixel == 4 {
                let v = vld4q_u8(src);
                let lanes = [v.0, v.1, v.2, v.3];
                (lanes[first], lanes[second])
            } else {
                let v = vld3q_u8(src);
                let lanes = [v.0, v.1, v.2];
                (lanes[first], lanes[second])
            };
            let (low, high) = joint_indices(a, b, bins);
            vst1q_u16(indices.as_mut_ptr(), low);
            vst1q_u16(indices.as_mut_ptr().add(8), high);
        }
        for &index in &indices {
            bump(&mut histogram[usize::from(index)]);
        }
        pixel += 16;
    }
    for px in row[pixel * bytes_per_pixel..width * bytes_per_pixel].chunks_exact(bytes_per_pixel) {
        let a = usize::from(px[first]);
        let b = usize::from(px[second]);
        let index = if bins == 256 {
            a * 256 + b
        } else {
            (a * bins / 256) * bins + b * bins / 256
        };
        bump(&mut histogram[index]);
    }
}

/// The bin indices of sixteen pixels, low and high eight.
#[inline]
#[target_feature(enable = "neon")]
fn joint_indices(a: uint8x16_t, b: uint8x16_t, bins: usize) -> (uint16x8_t, uint16x8_t) {
    if bins == 256 {
        // `b | a << 8` by byte order.
        return (
            vreinterpretq_u16_u8(vzip1q_u8(b, a)),
            vreinterpretq_u16_u8(vzip2q_u8(b, a)),
        );
    }
    let bins = bins as u16;
    let quantize = |wide: uint16x8_t| vshrq_n_u16::<8>(vmulq_n_u16(wide, bins));
    let index = |wa: uint16x8_t, wb: uint16x8_t| vmlaq_n_u16(quantize(wb), quantize(wa), bins);
    (
        index(vmovl_u8(vget_low_u8(a)), vmovl_u8(vget_low_u8(b))),
        index(vmovl_high_u8(a), vmovl_high_u8(b)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use daedalus_accel::Backend::Neon64;
    use std::vec::Vec;

    fn row_bytes(len: usize, seed: u32) -> Vec<u8> {
        let mut state = seed;
        (0..len)
            .map(|_| {
                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                (state >> 16) as u8
            })
            .collect()
    }

    #[test]
    fn packed_counts_match_the_pixel_counts_at_every_tail() {
        crate::accel::conform_all(
            &[
                ("eidos.color.histogram_color", Neon64),
                ("eidos.color.measure_color_percentiles", Neon64),
            ],
            || {
                for width in (0usize..=72).chain([95, 127, 129, 257]) {
                    for (bpp, order) in [
                        (3usize, [0, 1, 2, 3]),
                        (3, [2, 1, 0, 3]),
                        (4, [2, 1, 0, 3]),
                        (4, [0, 1, 2, 3]),
                    ] {
                        let row = row_bytes(width * bpp + 5, width as u32 + 1);
                        let mut got = [[3u32; 256]; 4];
                        got[1][0] = u32::MAX;
                        let mut want = got;
                        count_packed_row(&mut got, &row, width, order, bpp);
                        for px in row.chunks_exact(bpp).take(width) {
                            for (channel, histogram) in want.iter_mut().enumerate().take(bpp) {
                                let bin = &mut histogram[usize::from(px[order[channel]])];
                                *bin = bin.saturating_add(1);
                            }
                        }
                        assert_eq!(got, want, "width {width} bpp {bpp}");
                    }
                }
            },
        );
    }

    #[test]
    fn joint_counts_match_the_pixel_counts_for_every_bin_size() {
        crate::accel::conform_all(&[("eidos.color.joint_histogram", Neon64)], || {
            for bins in [1usize, 2, 3, 7, 16, 32, 100, 255, 256] {
                for width in (0usize..=72).chain([95, 127, 129, 257]) {
                    for bpp in [3usize, 4] {
                        let row = row_bytes(width * bpp + 3, (bins * 251 + width) as u32);
                        let mut got = vec![0u32; bins * bins];
                        let mut want = vec![0u32; bins * bins];
                        count_joint_row(&mut got, &row, width, [0, 1], bpp, bins);
                        for px in row.chunks_exact(bpp).take(width) {
                            let first = usize::from(px[0]) * bins / 256;
                            let second = usize::from(px[1]) * bins / 256;
                            want[first * bins + second] += 1;
                        }
                        assert_eq!(got, want, "bins {bins} width {width} bpp {bpp}");
                    }
                }
            }
        });
    }
}
