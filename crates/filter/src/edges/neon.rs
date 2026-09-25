#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

use std::arch::aarch64::{
    int16x8_t, uint16x8_t, vabsq_s16, vaddq_s16, vaddq_u8, vaddq_u16, vandq_u8, vandq_u16,
    vbicq_u16, vbslq_u8, vceqq_u8, vcgeq_u8, vcgtq_u16, vdupq_n_s16, vdupq_n_u8, vdupq_n_u16,
    vget_high_u8, vget_low_u8, vld1_u8, vld1q_u8, vld1q_u16, vmovl_u8, vqmovn_u16, vqmovun_s16,
    vreinterpretq_s16_u16, vshlq_n_u16, vshrq_n_u8, vshrq_n_u16, vst1_u8, vst1q_u8, vst1q_u16,
    vsubq_s16, vsubq_u16,
};

pub(crate) fn non_max_suppression_interior_row(
    prev: &[u8],
    curr: &[u8],
    next: &[u8],
    orientation: &[u8],
    dst: &mut [u8],
    threshold: u8,
) -> usize {
    let len = prev
        .len()
        .min(curr.len())
        .min(next.len())
        .min(orientation.len())
        .min(dst.len());
    if len < 18 {
        return 1;
    }
    unsafe { non_max_suppression_interior_row_neon(prev, curr, next, orientation, dst, threshold) }
}

pub(crate) fn laplacian_clamp_row(row0: &[u8], row1: &[u8], row2: &[u8], dst: &mut [u8]) -> usize {
    let len = row0.len().min(row1.len()).min(row2.len()).min(dst.len());
    if len < 10 {
        return 1;
    }
    unsafe { laplacian_clamp_row_neon(row0, row1, row2, &mut dst[..len]) }
}

pub(crate) fn cross_sharpen_clamp_row(
    row0: &[u8],
    row1: &[u8],
    row2: &[u8],
    dst: &mut [u8],
    offset: i32,
) -> usize {
    let len = row0.len().min(row1.len()).min(row2.len()).min(dst.len());
    if len < 10 || !(-31_747..=31_492).contains(&offset) {
        return len.min(1);
    }
    unsafe { cross_sharpen_clamp_row_neon(row0, row1, row2, &mut dst[..len], offset as i16) }
}

unsafe fn cross_sharpen_clamp_row_neon(
    row0: &[u8],
    row1: &[u8],
    row2: &[u8],
    dst: &mut [u8],
    offset: i16,
) -> usize {
    let len = dst.len();
    let offset = vdupq_n_s16(offset);
    let mut x = 1usize;
    while x + 8 < len {
        let top = load_u8x8_as_i16(row0.as_ptr().add(x));
        let left = load_u8x8_as_i16(row1.as_ptr().add(x - 1));
        let center = load_u8x8_as_i16(row1.as_ptr().add(x));
        let right = load_u8x8_as_i16(row1.as_ptr().add(x + 1));
        let bottom = load_u8x8_as_i16(row2.as_ptr().add(x));
        let center5 = add_u16x8_as_i16(
            vreinterpretq_s16_u16(vshlq_n_u16::<2>(vreinterpretq_u16_s16(center))),
            center,
        );
        let neighbors =
            add_u16x8_as_i16(add_u16x8_as_i16(top, bottom), add_u16x8_as_i16(left, right));
        let sharpened = vaddq_s16(vsubq_s16(center5, neighbors), offset);
        vst1_u8(dst.as_mut_ptr().add(x), vqmovun_s16(sharpened));
        x += 8;
    }
    x
}

pub(crate) fn horizontal_rows_u8_radius1_radius2(
    row: &[u8],
    radius1: &mut [u16],
    radius2: &mut [u16],
) -> bool {
    let len = row.len().min(radius1.len()).min(radius2.len());
    unsafe { horizontal_rows_u8_radius1_radius2_neon(&row[..len], radius1, radius2) };
    true
}

pub(crate) fn horizontal_row_u8_radius2(row: &[u8], out: &mut [u16]) -> bool {
    let len = row.len().min(out.len());
    unsafe { horizontal_row_u8_radius2_neon(&row[..len], out) };
    true
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn dog_combine_1_2_clamp_row(
    s0: &[u16],
    s1: &[u16],
    s2: &[u16],
    l0: &[u16],
    l1: &[u16],
    l2: &[u16],
    l3: &[u16],
    l4: &[u16],
    dst: &mut [u8],
) -> usize {
    let len = dst
        .len()
        .min(s0.len())
        .min(s1.len())
        .min(s2.len())
        .min(l0.len())
        .min(l1.len())
        .min(l2.len())
        .min(l3.len())
        .min(l4.len());
    unsafe { dog_combine_1_2_clamp_row_neon(s0, s1, s2, l0, l1, l2, l3, l4, &mut dst[..len]) }
}

unsafe fn non_max_suppression_interior_row_neon(
    prev: &[u8],
    curr: &[u8],
    next: &[u8],
    orientation: &[u8],
    dst: &mut [u8],
    threshold: u8,
) -> usize {
    let len = prev
        .len()
        .min(curr.len())
        .min(next.len())
        .min(orientation.len())
        .min(dst.len());
    let add_round = vdupq_n_u8(16);
    let sector_mask = vdupq_n_u8(3);
    let threshold_v = vdupq_n_u8(threshold);
    let sector0 = vdupq_n_u8(0);
    let sector1 = vdupq_n_u8(1);
    let sector2 = vdupq_n_u8(2);

    let mut x = 1usize;
    while x + 16 <= len - 1 {
        let value = vld1q_u8(curr.as_ptr().add(x));
        let ori = vld1q_u8(orientation.as_ptr().add(x));
        let sector = vandq_u8(vshrq_n_u8::<5>(vaddq_u8(ori, add_round)), sector_mask);

        let left = vld1q_u8(curr.as_ptr().add(x - 1));
        let right = vld1q_u8(curr.as_ptr().add(x + 1));
        let up_left = vld1q_u8(prev.as_ptr().add(x - 1));
        let up = vld1q_u8(prev.as_ptr().add(x));
        let up_right = vld1q_u8(prev.as_ptr().add(x + 1));
        let down_left = vld1q_u8(next.as_ptr().add(x - 1));
        let down = vld1q_u8(next.as_ptr().add(x));
        let down_right = vld1q_u8(next.as_ptr().add(x + 1));

        let mask0 = vceqq_u8(sector, sector0);
        let mask1 = vceqq_u8(sector, sector1);
        let mask2 = vceqq_u8(sector, sector2);

        let n0 = vbslq_u8(
            mask0,
            left,
            vbslq_u8(mask1, up_right, vbslq_u8(mask2, up, up_left)),
        );
        let n1 = vbslq_u8(
            mask0,
            right,
            vbslq_u8(mask1, down_left, vbslq_u8(mask2, down, down_right)),
        );
        let keep = vandq_u8(
            vcgeq_u8(value, threshold_v),
            vandq_u8(vcgeq_u8(value, n0), vcgeq_u8(value, n1)),
        );
        vst1q_u8(dst.as_mut_ptr().add(x), vandq_u8(value, keep));
        x += 16;
    }
    x
}

unsafe fn laplacian_clamp_row_neon(row0: &[u8], row1: &[u8], row2: &[u8], dst: &mut [u8]) -> usize {
    let len = dst.len();
    let mut x = 1usize;
    while x + 8 <= len - 1 {
        let up = load_u8x8_as_i16(row0.as_ptr().add(x));
        let center = load_u8x8_as_i16(row1.as_ptr().add(x));
        let down = load_u8x8_as_i16(row2.as_ptr().add(x));
        let left = load_u8x8_as_i16(row1.as_ptr().add(x - 1));
        let right = load_u8x8_as_i16(row1.as_ptr().add(x + 1));
        let neighbors = add_u16x8_as_i16(add_u16x8_as_i16(up, down), add_u16x8_as_i16(left, right));
        let response = vsubq_s16(
            vreinterpretq_s16_u16(vshlq_n_u16::<2>(vreinterpretq_u16_s16(center))),
            neighbors,
        );
        vst1_u8(dst.as_mut_ptr().add(x), vqmovun_s16(vabsq_s16(response)));
        x += 8;
    }
    x
}

unsafe fn horizontal_rows_u8_radius1_radius2_neon(
    row: &[u8],
    radius1: &mut [u16],
    radius2: &mut [u16],
) {
    let width = row.len();
    if width == 0 {
        return;
    }
    write_radius_edges(row, Some(radius1), radius2);
    let mut x = 2usize;
    while x + 18 <= width {
        let lm2 = vld1q_u8(row.as_ptr().add(x - 2));
        let lm1 = vld1q_u8(row.as_ptr().add(x - 1));
        let c = vld1q_u8(row.as_ptr().add(x));
        let rp1 = vld1q_u8(row.as_ptr().add(x + 1));
        let rp2 = vld1q_u8(row.as_ptr().add(x + 2));
        let lm2_lo = vmovl_u8(vget_low_u8(lm2));
        let lm1_lo = vmovl_u8(vget_low_u8(lm1));
        let c_lo = vmovl_u8(vget_low_u8(c));
        let rp1_lo = vmovl_u8(vget_low_u8(rp1));
        let rp2_lo = vmovl_u8(vget_low_u8(rp2));
        vst1q_u16(
            radius1.as_mut_ptr().add(x),
            radius1_sum(lm1_lo, c_lo, rp1_lo),
        );
        vst1q_u16(
            radius2.as_mut_ptr().add(x),
            radius2_sum(lm2_lo, lm1_lo, c_lo, rp1_lo, rp2_lo),
        );
        let lm2_hi = vmovl_u8(vget_high_u8(lm2));
        let lm1_hi = vmovl_u8(vget_high_u8(lm1));
        let c_hi = vmovl_u8(vget_high_u8(c));
        let rp1_hi = vmovl_u8(vget_high_u8(rp1));
        let rp2_hi = vmovl_u8(vget_high_u8(rp2));
        vst1q_u16(
            radius1.as_mut_ptr().add(x + 8),
            radius1_sum(lm1_hi, c_hi, rp1_hi),
        );
        vst1q_u16(
            radius2.as_mut_ptr().add(x + 8),
            radius2_sum(lm2_hi, lm1_hi, c_hi, rp1_hi, rp2_hi),
        );
        x += 16;
    }
    while x < width.saturating_sub(2) {
        radius1[x] = u16::from(row[x - 1]) + 2 * u16::from(row[x]) + u16::from(row[x + 1]);
        radius2[x] = radius2_scalar(row, x);
        x += 1;
    }
}

unsafe fn horizontal_row_u8_radius2_neon(row: &[u8], out: &mut [u16]) {
    let width = row.len();
    if width == 0 {
        return;
    }
    write_radius_edges(row, None, out);
    let mut x = 2usize;
    while x + 18 <= width {
        let lm2 = vld1q_u8(row.as_ptr().add(x - 2));
        let lm1 = vld1q_u8(row.as_ptr().add(x - 1));
        let c = vld1q_u8(row.as_ptr().add(x));
        let rp1 = vld1q_u8(row.as_ptr().add(x + 1));
        let rp2 = vld1q_u8(row.as_ptr().add(x + 2));
        vst1q_u16(
            out.as_mut_ptr().add(x),
            radius2_sum(
                vmovl_u8(vget_low_u8(lm2)),
                vmovl_u8(vget_low_u8(lm1)),
                vmovl_u8(vget_low_u8(c)),
                vmovl_u8(vget_low_u8(rp1)),
                vmovl_u8(vget_low_u8(rp2)),
            ),
        );
        vst1q_u16(
            out.as_mut_ptr().add(x + 8),
            radius2_sum(
                vmovl_u8(vget_high_u8(lm2)),
                vmovl_u8(vget_high_u8(lm1)),
                vmovl_u8(vget_high_u8(c)),
                vmovl_u8(vget_high_u8(rp1)),
                vmovl_u8(vget_high_u8(rp2)),
            ),
        );
        x += 16;
    }
    while x < width.saturating_sub(2) {
        out[x] = radius2_scalar(row, x);
        x += 1;
    }
}

#[allow(clippy::too_many_arguments)]
unsafe fn dog_combine_1_2_clamp_row_neon(
    s0: &[u16],
    s1: &[u16],
    s2: &[u16],
    l0: &[u16],
    l1: &[u16],
    l2: &[u16],
    l3: &[u16],
    l4: &[u16],
    dst: &mut [u8],
) -> usize {
    let len = dst.len();
    let round_small = vdupq_n_u16(8);
    let round_large = vdupq_n_u16(128);
    let mut x = 0usize;
    while x + 8 <= len {
        let small = vshrq_n_u16::<4>(vaddq_u16(
            vaddq_u16(vld1q_u16(s0.as_ptr().add(x)), vld1q_u16(s2.as_ptr().add(x))),
            vaddq_u16(vshlq_n_u16::<1>(vld1q_u16(s1.as_ptr().add(x))), round_small),
        ));
        let large = vshrq_n_u16::<8>(vaddq_u16(
            vaddq_u16(vld1q_u16(l0.as_ptr().add(x)), vld1q_u16(l4.as_ptr().add(x))),
            vaddq_u16(
                vaddq_u16(
                    vshlq_n_u16::<2>(vaddq_u16(
                        vld1q_u16(l1.as_ptr().add(x)),
                        vld1q_u16(l3.as_ptr().add(x)),
                    )),
                    round_large,
                ),
                vaddq_u16(
                    vshlq_n_u16::<2>(vld1q_u16(l2.as_ptr().add(x))),
                    vshlq_n_u16::<1>(vld1q_u16(l2.as_ptr().add(x))),
                ),
            ),
        ));
        let small_gt = vcgtq_u16(small, large);
        let diff_a = vsubq_u16(small, large);
        let diff_b = vsubq_u16(large, small);
        let diff = vaddq_u16(vandq_u16(small_gt, diff_a), vbicq_u16(diff_b, small_gt));
        vst1_u8(dst.as_mut_ptr().add(x), vqmovn_u16(diff));
        x += 8;
    }
    while x < len {
        let small = (s0[x] + 2 * s1[x] + s2[x] + 8) >> 4;
        let large = (l0[x] + 4 * l1[x] + 6 * l2[x] + 4 * l3[x] + l4[x] + 128) >> 8;
        dst[x] = small.abs_diff(large) as u8;
        x += 1;
    }
    x
}

#[inline(always)]
unsafe fn load_u8x8_as_i16(ptr: *const u8) -> int16x8_t {
    vreinterpretq_s16_u16(vmovl_u8(vld1_u8(ptr)))
}

#[inline(always)]
unsafe fn add_u16x8_as_i16(a: int16x8_t, b: int16x8_t) -> int16x8_t {
    vreinterpretq_s16_u16(vaddq_u16(
        vreinterpretq_u16_s16(a),
        vreinterpretq_u16_s16(b),
    ))
}

#[inline(always)]
unsafe fn radius1_sum(left: uint16x8_t, center: uint16x8_t, right: uint16x8_t) -> uint16x8_t {
    vaddq_u16(vaddq_u16(left, right), vshlq_n_u16::<1>(center))
}

#[inline(always)]
unsafe fn radius2_sum(
    lm2: uint16x8_t,
    lm1: uint16x8_t,
    c: uint16x8_t,
    rp1: uint16x8_t,
    rp2: uint16x8_t,
) -> uint16x8_t {
    vaddq_u16(
        vaddq_u16(lm2, rp2),
        vaddq_u16(
            vshlq_n_u16::<2>(vaddq_u16(lm1, rp1)),
            vaddq_u16(vshlq_n_u16::<2>(c), vshlq_n_u16::<1>(c)),
        ),
    )
}

fn write_radius_edges(row: &[u8], mut radius1: Option<&mut [u16]>, radius2: &mut [u16]) {
    let width = row.len();
    if width == 1 {
        if let Some(radius1) = radius1.as_mut() {
            radius1[0] = 4 * u16::from(row[0]);
        }
        radius2[0] = 16 * u16::from(row[0]);
        return;
    }
    if width == 2 {
        let left = u16::from(row[0]);
        let right = u16::from(row[1]);
        if let Some(radius1) = radius1.as_mut() {
            radius1[0] = 3 * left + right;
            radius1[1] = left + 3 * right;
        }
        radius2[0] = 11 * left + 5 * right;
        radius2[1] = 5 * left + 11 * right;
        return;
    }
    if let Some(radius1) = radius1.as_mut() {
        radius1[0] = 3 * u16::from(row[0]) + u16::from(row[1]);
        radius1[1] = u16::from(row[0]) + 2 * u16::from(row[1]) + u16::from(row[2]);
        radius1[width - 2] =
            u16::from(row[width - 3]) + 2 * u16::from(row[width - 2]) + u16::from(row[width - 1]);
        radius1[width - 1] = u16::from(row[width - 2]) + 3 * u16::from(row[width - 1]);
    }
    radius2[0] = 11 * u16::from(row[0]) + 4 * u16::from(row[1]) + u16::from(row[2]);
    radius2[1] = 5 * u16::from(row[0])
        + 6 * u16::from(row[1])
        + 4 * u16::from(row[2])
        + u16::from(row[3.min(width - 1)]);
    radius2[width - 2] = u16::from(row[width.saturating_sub(4)])
        + 4 * u16::from(row[width - 3])
        + 6 * u16::from(row[width - 2])
        + 5 * u16::from(row[width - 1]);
    radius2[width - 1] =
        u16::from(row[width - 3]) + 4 * u16::from(row[width - 2]) + 11 * u16::from(row[width - 1]);
}

#[inline(always)]
fn radius2_scalar(row: &[u8], x: usize) -> u16 {
    u16::from(row[x - 2])
        + 4 * u16::from(row[x - 1])
        + 6 * u16::from(row[x])
        + 4 * u16::from(row[x + 1])
        + u16::from(row[x + 2])
}

#[inline(always)]
fn vreinterpretq_u16_s16(value: int16x8_t) -> uint16x8_t {
    unsafe { std::arch::aarch64::vreinterpretq_u16_s16(value) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(width: usize) -> Vec<u8> {
        (0..width)
            .map(|x| ((x * 29 + x / 5 * 17 + 3) & 0xff) as u8)
            .collect()
    }

    fn radius1(row: &[u8], x: usize) -> u16 {
        let width = row.len();
        if width == 1 {
            return 4 * u16::from(row[0]);
        }
        if x == 0 {
            return 3 * u16::from(row[0]) + u16::from(row[1]);
        }
        if x + 1 == width {
            return u16::from(row[width - 2]) + 3 * u16::from(row[width - 1]);
        }
        u16::from(row[x - 1]) + 2 * u16::from(row[x]) + u16::from(row[x + 1])
    }

    fn radius2(row: &[u8], x: usize) -> u16 {
        let width = row.len();
        if width == 1 {
            return 16 * u16::from(row[0]);
        }
        let xm2 = x.saturating_sub(2);
        let xm1 = x.saturating_sub(1);
        let xp1 = (x + 1).min(width - 1);
        let xp2 = (x + 2).min(width - 1);
        u16::from(row[xm2])
            + 4 * u16::from(row[xm1])
            + 6 * u16::from(row[x])
            + 4 * u16::from(row[xp1])
            + u16::from(row[xp2])
    }

    fn laplacian(row0: &[u8], row1: &[u8], row2: &[u8], x: usize) -> u8 {
        let width = row1.len();
        let left = x.saturating_sub(1);
        let right = (x + 1).min(width - 1);
        let response = 4 * i16::from(row1[x])
            - i16::from(row0[x])
            - i16::from(row2[x])
            - i16::from(row1[left])
            - i16::from(row1[right]);
        response.unsigned_abs().min(255) as u8
    }

    #[test]
    fn neon_laplacian_row_matches_scalar_tail_widths() {
        for width in [0, 1, 2, 3, 7, 8, 9, 15, 16, 17, 31, 32, 33, 65, 1920] {
            let row0 = row(width);
            let row1: Vec<u8> = (0..width)
                .map(|x| ((x * 13 + x / 3 * 11 + 19) & 0xff) as u8)
                .collect();
            let row2: Vec<u8> = (0..width)
                .map(|x| ((x * 7 + x / 2 * 23 + 31) & 0xff) as u8)
                .collect();
            let mut actual = vec![0; width];
            if width > 0 {
                actual[0] = laplacian(&row0, &row1, &row2, 0);
            }
            let mut x = laplacian_clamp_row(&row0, &row1, &row2, &mut actual);
            while x < width.saturating_sub(1) {
                actual[x] = laplacian(&row0, &row1, &row2, x);
                x += 1;
            }
            if width > 1 {
                actual[width - 1] = laplacian(&row0, &row1, &row2, width - 1);
            }
            let expected: Vec<u8> = (0..width)
                .map(|x| laplacian(&row0, &row1, &row2, x))
                .collect();
            assert_eq!(actual, expected, "width {width}");
        }
    }

    #[test]
    fn neon_horizontal_radius1_radius2_rows_match_scalar_tail_widths() {
        for width in [0, 1, 2, 3, 7, 8, 9, 15, 16, 17, 31, 32, 33, 65, 1920] {
            let row = row(width);
            let mut actual_r1 = vec![0; width];
            let mut actual_r2 = vec![0; width];
            assert!(horizontal_rows_u8_radius1_radius2(
                &row,
                &mut actual_r1,
                &mut actual_r2
            ));
            let expected_r1: Vec<u16> = (0..width).map(|x| radius1(&row, x)).collect();
            let expected_r2: Vec<u16> = (0..width).map(|x| radius2(&row, x)).collect();
            assert_eq!(actual_r1, expected_r1, "radius1 width {width}");
            assert_eq!(actual_r2, expected_r2, "radius2 width {width}");
        }
    }

    #[test]
    fn neon_horizontal_radius2_row_matches_scalar_tail_widths() {
        for width in [0, 1, 2, 3, 7, 8, 9, 15, 16, 17, 31, 32, 33, 65, 1920] {
            let row = row(width);
            let mut actual = vec![0; width];
            assert!(horizontal_row_u8_radius2(&row, &mut actual));
            let expected: Vec<u16> = (0..width).map(|x| radius2(&row, x)).collect();
            assert_eq!(actual, expected, "width {width}");
        }
    }

    #[test]
    fn neon_dog_combine_row_matches_scalar_tail_widths() {
        for width in [0, 1, 2, 7, 8, 9, 15, 16, 17, 31, 32, 33, 65, 1920] {
            let s0: Vec<u16> = (0..width).map(|x| ((x * 3 + 5) & 0xff) as u16).collect();
            let s1: Vec<u16> = (0..width).map(|x| ((x * 7 + 9) & 0xff) as u16).collect();
            let s2: Vec<u16> = (0..width).map(|x| ((x * 11 + 13) & 0xff) as u16).collect();
            let l0: Vec<u16> = (0..width).map(|x| ((x * 17 + 3) & 0xff) as u16).collect();
            let l1: Vec<u16> = (0..width).map(|x| ((x * 19 + 7) & 0xff) as u16).collect();
            let l2: Vec<u16> = (0..width).map(|x| ((x * 23 + 11) & 0xff) as u16).collect();
            let l3: Vec<u16> = (0..width).map(|x| ((x * 29 + 15) & 0xff) as u16).collect();
            let l4: Vec<u16> = (0..width).map(|x| ((x * 31 + 21) & 0xff) as u16).collect();
            let mut actual = vec![0; width];
            assert_eq!(
                dog_combine_1_2_clamp_row(&s0, &s1, &s2, &l0, &l1, &l2, &l3, &l4, &mut actual),
                width
            );
            let expected: Vec<u8> = (0..width)
                .map(|x| {
                    let small = (s0[x] + 2 * s1[x] + s2[x] + 8) >> 4;
                    let large = (l0[x] + 4 * l1[x] + 6 * l2[x] + 4 * l3[x] + l4[x] + 128) >> 8;
                    small.abs_diff(large) as u8
                })
                .collect();
            assert_eq!(actual, expected, "width {width}");
        }
    }
}
