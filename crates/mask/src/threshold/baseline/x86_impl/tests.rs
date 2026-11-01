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

    #[test]
    fn x86_column_sum_rows_match_scalar_tail_widths() {
        if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
            return;
        }
        for stride in [1, 2] {
            for width in [0, 1, 2, 7, 8, 9, 15, 16, 17, 31, 32, 33, 65] {
                let data = row(width, stride, 29);
                let base = u16_row(width, 5);
                let mut added = base.clone();
                let mut expected_added = base.clone();
                let written = add_u8_to_u16_row(&data, stride, &mut added);
                for (x, expected) in expected_added.iter_mut().enumerate().take(written) {
                    *expected += u16::from(strided_value(&data, stride, x));
                }
                assert_eq!(added, expected_added, "add stride {stride} width {width}");

                let mut subtracted = added.clone();
                let mut expected_subtracted = added.clone();
                let written = subtract_u8_from_u16_row(&data, stride, &mut subtracted);
                for (x, expected) in expected_subtracted.iter_mut().enumerate().take(written) {
                    *expected -= u16::from(strided_value(&data, stride, x));
                }
                assert_eq!(
                    subtracted, expected_subtracted,
                    "subtract stride {stride} width {width}"
                );
            }
        }
    }

    #[test]
    fn x86_local_stats_rows_match_scalar_tail_widths() {
        if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
            return;
        }
        for stride in [1, 2] {
            for width in [0, 1, 2, 7, 8, 9, 15, 16, 17, 31, 32, 33, 65] {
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
    fn x86_gaussian_radius3_vertical_row_matches_scalar_tail_widths() {
        if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
            return;
        }
        for width in [0, 1, 2, 7, 8, 15, 16, 17, 31, 32, 33, 65] {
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
    fn x86_adaptive_mean_radius3_row_matches_scalar_prefix() {

        if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
            return;
        }
    crate::accel::conform_all(&[("eidos.mask.threshold_adaptive_mean", daedalus_accel::Backend::X86Avx2), ("eidos.mask.threshold_adaptive_mean", daedalus_accel::Backend::X86Sse2)], || {        for stride in [1, 2] {
            for width in [0, 1, 2, 6, 7, 8, 15, 16, 17, 31, 32, 33, 65] {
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
    fn x86_hysteresis_classify_and_finalize_match_scalar_prefix() {

        if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
            return;
        }
    crate::accel::conform_all(&[("eidos.mask.threshold_hysteresis", daedalus_accel::Backend::X86Avx2), ("eidos.mask.threshold_hysteresis", daedalus_accel::Backend::X86Sse2)], || {        for width in [0, 1, 2, 7, 8, 15, 16, 17, 31, 32, 33, 65] {
            let data = row(width, 1, 43);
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
    });
}
}
