#[inline(always)]
unsafe fn add_u8x16_to_u16(values: uint8x16_t, column_sums: &mut [u16], x: usize) {
    let lo = vmovl_u8(vget_low_u8(values));
    let hi = vmovl_u8(vget_high_u8(values));
    vst1q_u16(
        column_sums.as_mut_ptr().add(x),
        vaddq_u16(vld1q_u16(column_sums.as_ptr().add(x)), lo),
    );
    vst1q_u16(
        column_sums.as_mut_ptr().add(x + 8),
        vaddq_u16(vld1q_u16(column_sums.as_ptr().add(x + 8)), hi),
    );
}

#[inline(always)]
unsafe fn subtract_u8x16_from_u16(values: uint8x16_t, column_sums: &mut [u16], x: usize) {
    let lo = vmovl_u8(vget_low_u8(values));
    let hi = vmovl_u8(vget_high_u8(values));
    vst1q_u16(
        column_sums.as_mut_ptr().add(x),
        vsubq_u16(vld1q_u16(column_sums.as_ptr().add(x)), lo),
    );
    vst1q_u16(
        column_sums.as_mut_ptr().add(x + 8),
        vsubq_u16(vld1q_u16(column_sums.as_ptr().add(x + 8)), hi),
    );
}

#[inline(always)]
unsafe fn add_sub_u8x16_to_u16(
    add_values: uint8x16_t,
    sub_values: uint8x16_t,
    column_sums: &mut [u16],
    x: usize,
) {
    let delta_lo = vsubl_u8(vget_low_u8(add_values), vget_low_u8(sub_values));
    let delta_hi = vsubl_high_u8(add_values, sub_values);
    vst1q_u16(
        column_sums.as_mut_ptr().add(x),
        vaddq_u16(vld1q_u16(column_sums.as_ptr().add(x)), delta_lo),
    );
    vst1q_u16(
        column_sums.as_mut_ptr().add(x + 8),
        vaddq_u16(vld1q_u16(column_sums.as_ptr().add(x + 8)), delta_hi),
    );
}

#[inline(always)]
unsafe fn add_sub_u8x8_to_u16_vec(
    add_data: &[u8],
    sub_data: &[u8],
    column_sums: &[u16],
    x: usize,
) -> uint16x8_t {
    let add = vld1_u8(add_data.as_ptr().add(x));
    let sub = vld1_u8(sub_data.as_ptr().add(x));
    let delta = vsubl_u8(add, sub);
    vaddq_u16(vld1q_u16(column_sums.as_ptr().add(x)), delta)
}

#[inline(always)]
unsafe fn add_sub_u8x16_to_u16_pair_vec(
    add_data: &[u8],
    sub_data: &[u8],
    column_sums: &[u16],
    x: usize,
) -> (uint16x8_t, uint16x8_t) {
    let add = vld1q_u8(add_data.as_ptr().add(x));
    let sub = vld1q_u8(sub_data.as_ptr().add(x));
    let delta_lo = vsubl_u8(vget_low_u8(add), vget_low_u8(sub));
    let delta_hi = vsubl_high_u8(add, sub);
    let lo = vaddq_u16(vld1q_u16(column_sums.as_ptr().add(x)), delta_lo);
    let hi = vaddq_u16(vld1q_u16(column_sums.as_ptr().add(x + 8)), delta_hi);
    (lo, hi)
}

#[inline(always)]
unsafe fn add_local_stats_u8x16(
    values: uint8x16_t,
    column_sums: &mut [u16],
    column_squared_sums: &mut [u32],
    x: usize,
) {
    let lo = vmovl_u8(vget_low_u8(values));
    let hi = vmovl_u8(vget_high_u8(values));
    add_local_stats_u16x8(lo, column_sums, column_squared_sums, x);
    add_local_stats_u16x8(hi, column_sums, column_squared_sums, x + 8);
}

#[inline(always)]
unsafe fn subtract_local_stats_u8x16(
    values: uint8x16_t,
    column_sums: &mut [u16],
    column_squared_sums: &mut [u32],
    x: usize,
) {
    let lo = vmovl_u8(vget_low_u8(values));
    let hi = vmovl_u8(vget_high_u8(values));
    subtract_local_stats_u16x8(lo, column_sums, column_squared_sums, x);
    subtract_local_stats_u16x8(hi, column_sums, column_squared_sums, x + 8);
}

#[inline(always)]
unsafe fn add_local_stats_u16x8(
    values: uint16x8_t,
    column_sums: &mut [u16],
    column_squared_sums: &mut [u32],
    x: usize,
) {
    let (sq_lo, sq_hi) = square_u16_to_u32(values);
    vst1q_u16(
        column_sums.as_mut_ptr().add(x),
        vaddq_u16(vld1q_u16(column_sums.as_ptr().add(x)), values),
    );
    vst1q_u32(
        column_squared_sums.as_mut_ptr().add(x),
        vaddq_u32(vld1q_u32(column_squared_sums.as_ptr().add(x)), sq_lo),
    );
    vst1q_u32(
        column_squared_sums.as_mut_ptr().add(x + 4),
        vaddq_u32(vld1q_u32(column_squared_sums.as_ptr().add(x + 4)), sq_hi),
    );
}

#[inline(always)]
unsafe fn subtract_local_stats_u16x8(
    values: uint16x8_t,
    column_sums: &mut [u16],
    column_squared_sums: &mut [u32],
    x: usize,
) {
    let (sq_lo, sq_hi) = square_u16_to_u32(values);
    vst1q_u16(
        column_sums.as_mut_ptr().add(x),
        vsubq_u16(vld1q_u16(column_sums.as_ptr().add(x)), values),
    );
    vst1q_u32(
        column_squared_sums.as_mut_ptr().add(x),
        vsubq_u32(vld1q_u32(column_squared_sums.as_ptr().add(x)), sq_lo),
    );
    vst1q_u32(
        column_squared_sums.as_mut_ptr().add(x + 4),
        vsubq_u32(vld1q_u32(column_squared_sums.as_ptr().add(x + 4)), sq_hi),
    );
}

#[inline(always)]
unsafe fn square_u16_to_u32(values: uint16x8_t) -> (uint32x4_t, uint32x4_t) {
    (
        vmull_u16(vget_low_u16(values), vget_low_u16(values)),
        vmull_u16(vget_high_u16(values), vget_high_u16(values)),
    )
}

#[inline(always)]
unsafe fn gaussian_radius3_vertical_half_u16(
    r0: uint16x8_t,
    r1: uint16x8_t,
    r2: uint16x8_t,
    r3: uint16x8_t,
    r4: uint16x8_t,
    r5: uint16x8_t,
    r6: uint16x8_t,
) -> uint16x8_t {
    sum7_u16(
        r0,
        r6,
        mul_u16_by_6(r1),
        mul_u16_by_6(r5),
        mul_u16_by_15(r2),
        mul_u16_by_15(r4),
        mul_u16_by_20(r3),
    )
}

#[inline(always)]
unsafe fn weighted_radius3_sum_u16x4(
    row0: &[u16],
    row1: &[u16],
    row2: &[u16],
    row3: &[u16],
    row4: &[u16],
    row5: &[u16],
    row6: &[u16],
    x: usize,
) -> uint32x4_t {
    let base = vaddq_u32(
        vmovl_u16(vld1_u16(row0.as_ptr().add(x))),
        vmovl_u16(vld1_u16(row6.as_ptr().add(x))),
    );
    let sum = vaddq_u32(
        base,
        vmlal_n_u16(vdupq_n_u32(0), vld1_u16(row1.as_ptr().add(x)), 6),
    );
    let sum = vaddq_u32(
        sum,
        vmlal_n_u16(vdupq_n_u32(0), vld1_u16(row5.as_ptr().add(x)), 6),
    );
    let sum = vaddq_u32(
        sum,
        vmlal_n_u16(vdupq_n_u32(0), vld1_u16(row2.as_ptr().add(x)), 15),
    );
    let sum = vaddq_u32(
        sum,
        vmlal_n_u16(vdupq_n_u32(0), vld1_u16(row4.as_ptr().add(x)), 15),
    );
    vaddq_u32(
        sum,
        vmlal_n_u16(vdupq_n_u32(0), vld1_u16(row3.as_ptr().add(x)), 20),
    )
}

#[inline(always)]
unsafe fn mul_u16_by_49(value: uint16x8_t) -> uint16x8_t {
    vaddq_u16(
        vaddq_u16(vshlq_n_u16::<5>(value), vshlq_n_u16::<4>(value)),
        value,
    )
}

#[inline(always)]
unsafe fn mul_u16_by_121(value: uint16x8_t) -> uint16x8_t {
    vaddq_u16(
        vsubq_u16(vshlq_n_u16::<7>(value), vshlq_n_u16::<3>(value)),
        value,
    )
}

#[inline(always)]
unsafe fn mul_u16_by_225(value: uint16x8_t) -> uint16x8_t {
    vaddq_u16(
        vsubq_u16(vshlq_n_u16::<8>(value), vshlq_n_u16::<5>(value)),
        value,
    )
}

#[inline(always)]
unsafe fn mul_u16_by_box_count<const RADIUS: usize>(
    value: uint16x8_t,
    count_vec: uint16x8_t,
) -> uint16x8_t {
    match RADIUS {
        4 => vaddq_u16(
            vaddq_u16(vshlq_n_u16::<6>(value), vshlq_n_u16::<4>(value)),
            value,
        ),
        5 => vaddq_u16(
            vsubq_u16(vshlq_n_u16::<7>(value), vshlq_n_u16::<3>(value)),
            value,
        ),
        6 => vaddq_u16(
            vaddq_u16(vshlq_n_u16::<7>(value), vshlq_n_u16::<5>(value)),
            vaddq_u16(vshlq_n_u16::<3>(value), value),
        ),
        7 => vaddq_u16(
            vsubq_u16(vshlq_n_u16::<8>(value), vshlq_n_u16::<5>(value)),
            value,
        ),
        _ => vmulq_u16(value, count_vec),
    }
}

#[inline(always)]
unsafe fn mul_u16_by_6(value: uint16x8_t) -> uint16x8_t {
    vaddq_u16(vshlq_n_u16::<2>(value), vshlq_n_u16::<1>(value))
}

#[inline(always)]
unsafe fn mul_u16_by_15(value: uint16x8_t) -> uint16x8_t {
    vsubq_u16(vshlq_n_u16::<4>(value), value)
}

#[inline(always)]
unsafe fn mul_u16_by_20(value: uint16x8_t) -> uint16x8_t {
    vaddq_u16(vshlq_n_u16::<4>(value), vshlq_n_u16::<2>(value))
}

#[inline(always)]
unsafe fn sum7_u16(
    a: uint16x8_t,
    b: uint16x8_t,
    c: uint16x8_t,
    d: uint16x8_t,
    e: uint16x8_t,
    f: uint16x8_t,
    g: uint16x8_t,
) -> uint16x8_t {
    vaddq_u16(
        vaddq_u16(vaddq_u16(a, b), vaddq_u16(c, d)),
        vaddq_u16(vaddq_u16(e, f), g),
    )
}

#[inline(always)]
unsafe fn sum_ext_width_u16<const RADIUS: usize>(
    a: uint16x8_t,
    b: uint16x8_t,
    c: uint16x8_t,
) -> uint16x8_t {
    if RADIUS == 5 {
        return sum11_ext_u16(a, b, c);
    }
    let mut sum = a;
    sum = vaddq_u16(sum, vextq_u16::<1>(a, b));
    sum = vaddq_u16(sum, vextq_u16::<2>(a, b));
    sum = vaddq_u16(sum, vextq_u16::<3>(a, b));
    sum = vaddq_u16(sum, vextq_u16::<4>(a, b));
    sum = vaddq_u16(sum, vextq_u16::<5>(a, b));
    sum = vaddq_u16(sum, vextq_u16::<6>(a, b));
    sum = vaddq_u16(sum, vextq_u16::<7>(a, b));
    sum = vaddq_u16(sum, b);
    // The base sum is the 9-tap window of radius 4. Radius 5 is `sum11_ext_u16`;
    // the arms here add two taps at radius 5 (the general path is radius 6 and 7
    // only), four at radius 6, and six at radius 7.
    if RADIUS >= 5 {
        sum = vaddq_u16(sum, vextq_u16::<1>(b, c));
    }
    if RADIUS >= 5 {
        sum = vaddq_u16(sum, vextq_u16::<2>(b, c));
    }
    if RADIUS >= 6 {
        sum = vaddq_u16(sum, vextq_u16::<3>(b, c));
        sum = vaddq_u16(sum, vextq_u16::<4>(b, c));
    }
    if RADIUS >= 7 {
        sum = vaddq_u16(sum, vextq_u16::<5>(b, c));
        sum = vaddq_u16(sum, vextq_u16::<6>(b, c));
    }
    sum
}

#[inline(always)]
unsafe fn sum11_ext_u16(a: uint16x8_t, b: uint16x8_t, c: uint16x8_t) -> uint16x8_t {
    let s01 = vaddq_u16(a, vextq_u16::<1>(a, b));
    let s23 = vaddq_u16(vextq_u16::<2>(a, b), vextq_u16::<3>(a, b));
    let s45 = vaddq_u16(vextq_u16::<4>(a, b), vextq_u16::<5>(a, b));
    let s67 = vaddq_u16(vextq_u16::<6>(a, b), vextq_u16::<7>(a, b));
    let s89 = vaddq_u16(b, vextq_u16::<1>(b, c));
    let s03 = vaddq_u16(s01, s23);
    let s47 = vaddq_u16(s45, s67);
    let s010 = vaddq_u16(s89, vextq_u16::<2>(b, c));
    vaddq_u16(vaddq_u16(s03, s47), s010)
}

#[inline(always)]
unsafe fn vld1_u16(ptr: *const u16) -> uint16x4_t {
    neon_arch::vld1_u16(ptr)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(width: usize, stride: usize, seed: usize) -> Vec<u8> {
        let len = width.saturating_mul(stride).saturating_add(stride);
        (0..len)
            .map(|x| ((x * seed + x / 3 * 11 + 7) & 0xff) as u8)
            .collect()
    }

    fn u16_row(width: usize, seed: usize) -> Vec<u16> {
        (0..width)
            .map(|x| ((x * seed + x / 5 * 13 + 19) & 0x3ff) as u16)
            .collect()
    }

    fn u32_row(width: usize, seed: usize) -> Vec<u32> {
        (0..width)
            .map(|x| ((x * seed + x / 7 * 17 + 23) & 0xffff) as u32)
            .collect()
    }

    fn strided_value(data: &[u8], stride: usize, x: usize) -> u8 {
        data[x * stride]
    }

    /// Each lane of `sum_ext_width_u16::<R>(a, b, c)` must be the sum of the
    /// `2R + 1` values starting at that lane, over the 24 values of `a`, `b`, `c`.
    #[test]
    fn sum_ext_width_is_the_centred_window_sum() {
        fn check<const R: usize>() {
            let values: [u16; 24] = core::array::from_fn(|i| (i * 37 % 101) as u16 + 1);
            let (a, b, c) = unsafe {
                (
                    vld1q_u16(values.as_ptr()),
                    vld1q_u16(values.as_ptr().add(8)),
                    vld1q_u16(values.as_ptr().add(16)),
                )
            };
            let mut lanes = [0u16; 8];
            unsafe { vst1q_u16(lanes.as_mut_ptr(), sum_ext_width_u16::<R>(a, b, c)) };
            for (lane, &actual) in lanes.iter().enumerate() {
                let expected: u16 = values[lane..lane + 2 * R + 1].iter().sum();
                assert_eq!(actual, expected, "radius {R} lane {lane}");
            }
        }
        check::<4>();
        check::<5>();
        check::<6>();
        check::<7>();
    }

    #[test]
    fn neon_column_sum_rows_match_scalar_tail_widths() {
        for stride in [1, 2] {
            for width in [0, 1, 2, 7, 8, 9, 15, 16, 17, 31, 32, 33, 65, 1920] {
                let data = row(width, stride, 29);
                let base = u16_row(width, 5);
                let mut added = base.clone();
                let mut expected_added = base.clone();
                let written = add_u8_to_u16_row(&data, stride, &mut added);
                for x in 0..written {
                    expected_added[x] += u16::from(strided_value(&data, stride, x));
                }
                assert_eq!(added, expected_added, "add stride {stride} width {width}");

                let mut subtracted = added.clone();
                let mut expected_subtracted = added.clone();
                let written = subtract_u8_from_u16_row(&data, stride, &mut subtracted);
                for x in 0..written {
                    expected_subtracted[x] -= u16::from(strided_value(&data, stride, x));
                }
                assert_eq!(
                    subtracted, expected_subtracted,
                    "subtract stride {stride} width {width}"
                );
            }
        }
    }

    #[test]
    fn neon_local_stats_rows_match_scalar_tail_widths() {
        for stride in [1, 2] {
            for width in [0, 1, 2, 7, 8, 9, 15, 16, 17, 31, 32, 33, 65, 1920] {
                let data = row(width, stride, 31);
                let base_sums = u16_row(width, 3);
                let base_sq = u32_row(width, 11);
                let mut sums = base_sums.clone();
                let mut sq = base_sq.clone();
                let mut expected_sums = base_sums.clone();
                let mut expected_sq = base_sq.clone();
                let written = add_local_stats_radius3_row(&data, stride, &mut sums, &mut sq, width);
                for x in 0..written {
                    let value = u16::from(strided_value(&data, stride, x));
                    expected_sums[x] += value;
                    expected_sq[x] += u32::from(value * value);
                }
                assert_eq!(
                    sums, expected_sums,
                    "add sums stride {stride} width {width}"
                );
                assert_eq!(sq, expected_sq, "add squares stride {stride} width {width}");

                let written =
                    subtract_local_stats_radius3_row(&data, stride, &mut sums, &mut sq, width);
                for x in 0..written {
                    let value = u16::from(strided_value(&data, stride, x));
                    expected_sums[x] -= value;
                    expected_sq[x] -= u32::from(value * value);
                }
                assert_eq!(
                    sums, expected_sums,
                    "subtract sums stride {stride} width {width}"
                );
                assert_eq!(
                    sq, expected_sq,
                    "subtract squares stride {stride} width {width}"
                );
            }
        }
    }

    #[test]
    fn neon_gaussian_radius3_vertical_row_matches_scalar_tail_widths() {
        for width in [0, 1, 2, 7, 8, 15, 16, 17, 31, 32, 33, 65, 1920] {
            let rows = [
                row(width, 1, 3),
                row(width, 1, 5),
                row(width, 1, 7),
                row(width, 1, 11),
                row(width, 1, 13),
                row(width, 1, 17),
                row(width, 1, 19),
            ];
            let views = [
                rows[0].as_slice(),
                rows[1].as_slice(),
                rows[2].as_slice(),
                rows[3].as_slice(),
                rows[4].as_slice(),
                rows[5].as_slice(),
                rows[6].as_slice(),
            ];
            let mut actual = vec![0; width];
            let written = gaussian_radius3_vertical_u16(views, &mut actual, width);
            let weights = [1u16, 6, 15, 20, 15, 6, 1];
            let mut expected = vec![0; width];
            for x in 0..written {
                expected[x] = weights
                    .iter()
                    .zip(rows.iter())
                    .map(|(weight, row)| weight * u16::from(row[x]))
                    .sum();
            }
            assert_eq!(actual, expected, "width {width}");
        }
    }

    #[test]
    fn neon_adaptive_mean_radius3_row_matches_scalar_prefix() {
    crate::accel::conform_all(&[("eidos.mask.threshold_adaptive_mean", daedalus_accel::Backend::Neon32), ("eidos.mask.threshold_adaptive_mean", daedalus_accel::Backend::Neon64)], || {
        for stride in [1, 2] {
            for width in [0, 1, 2, 6, 7, 8, 15, 16, 17, 31, 32, 33, 65, 1920] {
                let src = row(width, stride, 37);
                let columns = u16_row(width, 41);
                let mut actual = vec![0x7f; width];
                let mut expected = actual.clone();
                let written = adaptive_mean_radius3_offset5_threshold_row_u16(
                    &src,
                    stride,
                    &columns,
                    &mut actual,
                    width,
                );
                for x in 3..written {
                    let window: u16 = columns[x - 3..=x + 3].iter().copied().sum();
                    let source = u16::from(strided_value(&src, stride, x));
                    expected[x] = if source * 49 + 294 > window + 24 {
                        255
                    } else {
                        0
                    };
                }
                assert_eq!(actual, expected, "stride {stride} width {width}");
            }
        }
    });
}

    #[test]
    fn neon_adaptive_gaussian_radius3_row_matches_scalar_prefix() {
    crate::accel::conform_all(&[("eidos.mask.threshold_adaptive_gaussian", daedalus_accel::Backend::Neon32), ("eidos.mask.threshold_adaptive_gaussian", daedalus_accel::Backend::Neon64)], || {
        for width in [0, 1, 2, 6, 7, 8, 15, 16, 17, 31, 32, 33, 65, 1920] {
            let src = row(width, 1, 43);
            let rows = [
                u16_row(width, 3),
                u16_row(width, 5),
                u16_row(width, 7),
                u16_row(width, 11),
                u16_row(width, 13),
                u16_row(width, 17),
                u16_row(width, 19),
            ];
            let mut actual = vec![0x7f; width];
            let mut expected = actual.clone();
            let written = adaptive_gaussian_radius3_offset5_threshold_row_u16(
                &src,
                1,
                &rows[0],
                &rows[1],
                &rows[2],
                &rows[3],
                &rows[4],
                &rows[5],
                &rows[6],
                &mut actual,
                width,
            );
            let weights = [1u32, 6, 15, 20, 15, 6, 1];
            for x in 3..written {
                let window: u32 = weights
                    .iter()
                    .zip(rows.iter())
                    .map(|(weight, row)| weight * u32::from(row[x]))
                    .sum();
                let source = u32::from(src[x]);
                expected[x] = if source * 4096 + 24_576 > window + 2048 {
                    255
                } else {
                    0
                };
            }
            assert_eq!(actual, expected, "width {width}");
        }
    });
}

    #[test]
    fn neon_hysteresis_classify_and_finalize_match_scalar_prefix() {
        for width in [0, 1, 2, 7, 8, 15, 16, 17, 31, 32, 33, 65, 1920] {
            let data = row(width, 1, 47);
            let mut actual = vec![0x7f; width];
            let mut expected = actual.clone();
            let written = classify_hysteresis_native_row(&data, 73, 151, &mut actual);
            for x in 0..written {
                expected[x] = if data[x] >= 151 {
                    2
                } else if data[x] >= 73 {
                    1
                } else {
                    0
                };
            }
            assert_eq!(actual, expected, "classify width {width}");

            let yuyv = row(width, 2, 59);
            let mut actual = vec![0x7f; width];
            let mut expected = actual.clone();
            let written = classify_hysteresis_strided2_row(&yuyv, 73, 151, &mut actual);
            for x in 0..written {
                let value = yuyv[x * 2];
                expected[x] = if value >= 151 {
                    2
                } else if value >= 73 {
                    1
                } else {
                    0
                };
            }
            assert_eq!(actual, expected, "strided classify width {width}");
        }
    }
}
