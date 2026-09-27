#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

use std::arch::aarch64::{
    uint8x16_t, uint8x16x4_t, vaddq_u16, vandq_u8, vbicq_u8, vcombine_u8, vdupq_n_u8, vdupq_n_u16,
    vget_high_u8, vget_low_u8, vld1q_u8, vmovl_u8, vorrq_u8, vrhaddq_u8, vshrn_n_u16, vst1q_u8,
    vst4q_u8,
};

const EVEN_MASK: [u8; 16] = [
    0xff, 0, 0xff, 0, 0xff, 0, 0xff, 0, 0xff, 0, 0xff, 0, 0xff, 0, 0xff, 0,
];
const ODD_MASK: [u8; 16] = [
    0, 0xff, 0, 0xff, 0, 0xff, 0, 0xff, 0, 0xff, 0, 0xff, 0, 0xff, 0, 0xff,
];

pub(super) fn demosaic_rggb_standard_row<const BGR: bool, const BPP: usize>(
    top: &[u8],
    center: &[u8],
    bottom: &[u8],
    dst: &mut [u8],
    width: usize,
    mut x: usize,
    even_row: bool,
) -> (usize, Option<eidos_core::CvBackendKind>) {
    if BPP != 3 && BPP != 4 {
        return (x, None);
    }
    let start = x;
    let end = width.saturating_sub(1);
    while x + 15 < end {
        unsafe {
            demosaic_standard_chunk_16::<BGR, BPP>(top, center, bottom, dst, x, even_row, even_row);
        }
        x += 16;
    }
    (x, (x > start).then_some(eidos_core::CvBackendKind::Neon))
}

pub(super) fn demosaic_green_start_standard_row<
    const BGR: bool,
    const BPP: usize,
    const RED_FIRST_ON_EVEN: bool,
>(
    top: &[u8],
    center: &[u8],
    bottom: &[u8],
    dst: &mut [u8],
    width: usize,
    mut x: usize,
    even_row: bool,
) -> (usize, Option<eidos_core::CvBackendKind>) {
    if BPP != 3 && BPP != 4 {
        return (x, None);
    }
    let start = x;
    let end = width.saturating_sub(1);
    let primary_even = !even_row;
    let red_on_primary = RED_FIRST_ON_EVEN == even_row;
    while x + 15 < end {
        unsafe {
            demosaic_standard_chunk_16::<BGR, BPP>(
                top,
                center,
                bottom,
                dst,
                x,
                primary_even,
                red_on_primary,
            );
        }
        x += 16;
    }
    (x, (x > start).then_some(eidos_core::CvBackendKind::Neon))
}

unsafe fn demosaic_standard_chunk_16<const BGR: bool, const BPP: usize>(
    top: &[u8],
    center: &[u8],
    bottom: &[u8],
    dst: &mut [u8],
    x: usize,
    primary_even: bool,
    red_on_primary: bool,
) {
    let top_left = vld1q_u8(top.as_ptr().add(x - 1));
    let top_mid = vld1q_u8(top.as_ptr().add(x));
    let top_right = vld1q_u8(top.as_ptr().add(x + 1));
    let center_left = vld1q_u8(center.as_ptr().add(x - 1));
    let center_mid = vld1q_u8(center.as_ptr().add(x));
    let center_right = vld1q_u8(center.as_ptr().add(x + 1));
    let bottom_left = vld1q_u8(bottom.as_ptr().add(x - 1));
    let bottom_mid = vld1q_u8(bottom.as_ptr().add(x));
    let bottom_right = vld1q_u8(bottom.as_ptr().add(x + 1));

    let horizontal = vrhaddq_u8(center_left, center_right);
    let vertical = vrhaddq_u8(top_mid, bottom_mid);
    let cross = avg4_u8(center_left, center_right, top_mid, bottom_mid);
    let diagonal = avg4_u8(top_left, top_right, bottom_left, bottom_right);

    let primary_mask = parity_mask_for_x(x, primary_even);
    let (red, green, blue) = if red_on_primary {
        (
            blend_u8(horizontal, center_mid, primary_mask),
            blend_u8(center_mid, cross, primary_mask),
            blend_u8(vertical, diagonal, primary_mask),
        )
    } else {
        (
            blend_u8(vertical, diagonal, primary_mask),
            blend_u8(center_mid, cross, primary_mask),
            blend_u8(horizontal, center_mid, primary_mask),
        )
    };

    if BPP == 4 {
        store_4ch::<BGR>(dst, x * 4, red, green, blue);
    } else {
        store_3ch::<BGR>(dst, x * 3, red, green, blue);
    }
}

#[inline(always)]
unsafe fn avg4_u8(a: uint8x16_t, b: uint8x16_t, c: uint8x16_t, d: uint8x16_t) -> uint8x16_t {
    let two = vdupq_n_u16(2);
    let lo = vaddq_u16(
        vaddq_u16(vmovl_u8(vget_low_u8(a)), vmovl_u8(vget_low_u8(b))),
        vaddq_u16(vmovl_u8(vget_low_u8(c)), vmovl_u8(vget_low_u8(d))),
    );
    let hi = vaddq_u16(
        vaddq_u16(vmovl_u8(vget_high_u8(a)), vmovl_u8(vget_high_u8(b))),
        vaddq_u16(vmovl_u8(vget_high_u8(c)), vmovl_u8(vget_high_u8(d))),
    );
    vcombine_u8(
        vshrn_n_u16::<2>(vaddq_u16(lo, two)),
        vshrn_n_u16::<2>(vaddq_u16(hi, two)),
    )
}

#[inline(always)]
unsafe fn blend_u8(a: uint8x16_t, b: uint8x16_t, mask: uint8x16_t) -> uint8x16_t {
    vorrq_u8(vbicq_u8(a, mask), vandq_u8(b, mask))
}

#[inline(always)]
unsafe fn parity_mask_for_x(x: usize, even_x: bool) -> uint8x16_t {
    let lane0_is_even = x & 1 == 0;
    let ptr = if lane0_is_even == even_x {
        EVEN_MASK.as_ptr()
    } else {
        ODD_MASK.as_ptr()
    };
    vld1q_u8(ptr)
}

unsafe fn store_4ch<const BGR: bool>(
    dst: &mut [u8],
    offset: usize,
    red: uint8x16_t,
    green: uint8x16_t,
    blue: uint8x16_t,
) {
    let alpha = vdupq_n_u8(255);
    let pixels = if BGR {
        uint8x16x4_t(blue, green, red, alpha)
    } else {
        uint8x16x4_t(red, green, blue, alpha)
    };
    vst4q_u8(dst.as_mut_ptr().add(offset), pixels);
}

unsafe fn store_3ch<const BGR: bool>(
    dst: &mut [u8],
    offset: usize,
    red: uint8x16_t,
    green: uint8x16_t,
    blue: uint8x16_t,
) {
    let mut r = [0u8; 16];
    let mut g = [0u8; 16];
    let mut b = [0u8; 16];
    vst1q_u8(r.as_mut_ptr(), red);
    vst1q_u8(g.as_mut_ptr(), green);
    vst1q_u8(b.as_mut_ptr(), blue);
    let mut out = offset;
    for lane in 0..16 {
        if BGR {
            dst[out] = b[lane];
            dst[out + 1] = g[lane];
            dst[out + 2] = r[lane];
        } else {
            dst[out] = r[lane];
            dst[out + 1] = g[lane];
            dst[out + 2] = b[lane];
        }
        out += 3;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(width: usize, seed: usize) -> Vec<u8> {
        (0..width)
            .map(|x| ((x * seed + x / 3 * 17 + 11) & 0xff) as u8)
            .collect()
    }

    fn avg2(a: u8, b: u8) -> u8 {
        ((u16::from(a) + u16::from(b) + 1) >> 1) as u8
    }

    fn avg4(a: u8, b: u8, c: u8, d: u8) -> u8 {
        ((u16::from(a) + u16::from(b) + u16::from(c) + u16::from(d) + 2) >> 2) as u8
    }

    fn expected(
        top: &[u8],
        center: &[u8],
        bottom: &[u8],
        x: usize,
        primary_even: bool,
        red_on_primary: bool,
    ) -> (u8, u8, u8) {
        let primary = (x & 1 == 0) == primary_even;
        let horizontal = avg2(center[x - 1], center[x + 1]);
        let vertical = avg2(top[x], bottom[x]);
        let cross = avg4(center[x - 1], center[x + 1], top[x], bottom[x]);
        let diagonal = avg4(top[x - 1], top[x + 1], bottom[x - 1], bottom[x + 1]);
        if red_on_primary {
            (
                if primary { center[x] } else { horizontal },
                if primary { cross } else { center[x] },
                if primary { diagonal } else { vertical },
            )
        } else {
            (
                if primary { diagonal } else { vertical },
                if primary { cross } else { center[x] },
                if primary { center[x] } else { horizontal },
            )
        }
    }

    fn write_expected<const BGR: bool, const BPP: usize>(
        dst: &mut [u8],
        x: usize,
        red: u8,
        green: u8,
        blue: u8,
    ) {
        let offset = x * BPP;
        if BGR {
            dst[offset] = blue;
            dst[offset + 1] = green;
            dst[offset + 2] = red;
        } else {
            dst[offset] = red;
            dst[offset + 1] = green;
            dst[offset + 2] = blue;
        }
        if BPP == 4 {
            dst[offset + 3] = 255;
        }
    }

    fn assert_rggb_standard<const BGR: bool, const BPP: usize>() {
        for width in [0, 1, 2, 17, 31, 32, 33, 65, 1920] {
            for even_row in [false, true] {
                let top = row(width + 32, 5);
                let center = row(width + 32, 7);
                let bottom = row(width + 32, 11);
                let mut actual = vec![0x7f; width * BPP];
                let mut expected_dst = actual.clone();
                let (written, backend) = demosaic_rggb_standard_row::<BGR, BPP>(
                    &top,
                    &center,
                    &bottom,
                    &mut actual,
                    width,
                    1,
                    even_row,
                );
                for x in 1..written {
                    let (red, green, blue) =
                        expected(&top, &center, &bottom, x, even_row, even_row);
                    write_expected::<BGR, BPP>(&mut expected_dst, x, red, green, blue);
                }
                assert_eq!(actual, expected_dst, "width {width} even_row {even_row}");
                assert_eq!(
                    backend,
                    (written > 1).then_some(eidos_core::CvBackendKind::Neon)
                );
            }
        }
    }

    fn assert_green_start_standard<const BGR: bool, const BPP: usize, const RED_FIRST: bool>() {
        for width in [0, 1, 2, 17, 31, 32, 33, 65, 1920] {
            for even_row in [false, true] {
                let top = row(width + 32, 13);
                let center = row(width + 32, 17);
                let bottom = row(width + 32, 19);
                let mut actual = vec![0x7f; width * BPP];
                let mut expected_dst = actual.clone();
                let (written, backend) = demosaic_green_start_standard_row::<BGR, BPP, RED_FIRST>(
                    &top,
                    &center,
                    &bottom,
                    &mut actual,
                    width,
                    1,
                    even_row,
                );
                let primary_even = !even_row;
                let red_on_primary = RED_FIRST == even_row;
                for x in 1..written {
                    let (red, green, blue) =
                        expected(&top, &center, &bottom, x, primary_even, red_on_primary);
                    write_expected::<BGR, BPP>(&mut expected_dst, x, red, green, blue);
                }
                assert_eq!(actual, expected_dst, "width {width} even_row {even_row}");
                assert_eq!(
                    backend,
                    (written > 1).then_some(eidos_core::CvBackendKind::Neon)
                );
            }
        }
    }

    #[test]
    fn neon_rggb_standard_rows_match_scalar_tail_widths() {
        assert_rggb_standard::<false, 3>();
        assert_rggb_standard::<true, 3>();
        assert_rggb_standard::<false, 4>();
        assert_rggb_standard::<true, 4>();
    }

    #[test]
    fn neon_green_start_standard_rows_match_scalar_tail_widths() {
        assert_green_start_standard::<false, 3, false>();
        assert_green_start_standard::<true, 3, false>();
        assert_green_start_standard::<false, 4, false>();
        assert_green_start_standard::<true, 4, false>();
        assert_green_start_standard::<false, 3, true>();
        assert_green_start_standard::<true, 3, true>();
        assert_green_start_standard::<false, 4, true>();
        assert_green_start_standard::<true, 4, true>();
    }
}
