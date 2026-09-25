#[inline(always)]
fn read_u64(values: &[u8], start: usize) -> u64 {
    u64::from_ne_bytes(
        values[start..start + 8]
            .try_into()
            .expect("byte-word load has exactly eight bytes"),
    )
}

#[inline(always)]
fn splat_byte_u64(value: u8) -> u64 {
    u64::from(value).wrapping_mul(0x0101_0101_0101_0101)
}

#[inline(always)]
fn nonzero_byte_high_bits_u64(value: u64) -> u64 {
    const LOW_BITS: u64 = 0x7f7f_7f7f_7f7f_7f7f;
    const HIGH_BITS: u64 = 0x8080_8080_8080_8080;

    (((value & LOW_BITS).wrapping_add(LOW_BITS)) | value | LOW_BITS) & HIGH_BITS
}

#[inline(always)]
fn nonzero_byte_mask_u64(value: u64) -> u64 {
    (nonzero_byte_high_bits_u64(value) >> 7).wrapping_mul(u64::from(u8::MAX))
}

#[inline(always)]
fn equal_byte_mask_u64(value: u64, expected: u64) -> u64 {
    !nonzero_byte_mask_u64(value ^ expected)
}

#[cfg(test)]
mod scalar_byte_word_tests {
    use super::{equal_byte_mask_u64, splat_byte_u64};

    #[test]
    fn equal_byte_mask_matches_every_expected_and_lane_value() {
        for expected in u8::MIN..=u8::MAX {
            let expected_lanes = splat_byte_u64(expected);
            for lane in 0..8 {
                for value in u8::MIN..=u8::MAX {
                    let mut input = [expected.wrapping_add(1); 8];
                    input[lane] = value;
                    let actual = equal_byte_mask_u64(u64::from_ne_bytes(input), expected_lanes)
                        .to_ne_bytes();
                    let oracle = core::array::from_fn(|index| {
                        0u8.wrapping_sub((input[index] == expected) as u8)
                    });
                    assert_eq!(actual, oracle);
                }
            }
        }
    }
}
