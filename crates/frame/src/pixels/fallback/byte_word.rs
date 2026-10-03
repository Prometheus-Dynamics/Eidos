#[inline(always)]
fn read_u64(values: &[u8], start: usize) -> u64 {
    u64::from_ne_bytes(
        values[start..start + 8]
            .try_into()
            .expect("byte-word load has exactly eight bytes"),
    )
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

