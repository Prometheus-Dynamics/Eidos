#[inline(always)]
pub(crate) fn row_stride(width: usize) -> usize {
    width.saturating_add(7) / 8
}

#[inline(always)]
pub(crate) fn row_len(width: usize, height: usize) -> usize {
    row_stride(width).saturating_mul(height)
}

#[inline(always)]
pub(crate) fn row_get(bits: &[u8], stride: usize, x: usize, y: usize) -> bool {
    let index = y * stride + (x >> 3);
    (bits[index] & (1u8 << (x & 7))) != 0
}

#[inline(always)]
pub(crate) fn row_set(bits: &mut [u8], stride: usize, x: usize, y: usize) {
    let index = y * stride + (x >> 3);
    bits[index] |= 1u8 << (x & 7);
}

#[inline(always)]
pub(crate) fn flat_get(bits: &[u8], index: usize) -> bool {
    let byte = bits[index >> 3];
    let mask = 1u8 << (index & 7);
    byte & mask != 0
}

#[inline(always)]
pub(crate) fn flat_len(bits: usize) -> usize {
    bits.saturating_add(7) / 8
}

#[inline]
pub(crate) fn flat_set_range(bits: &mut [u8], start: usize, end: usize) {
    debug_assert!(start <= end);
    let start_byte = start >> 3;
    let end_byte = end >> 3;
    let start_bit = start & 7;
    let end_bit = end & 7;
    if start_byte == end_byte {
        let start_mask = u8::MAX << start_bit;
        let end_mask = u8::MAX >> (7 - end_bit);
        bits[start_byte] |= start_mask & end_mask;
        return;
    }
    bits[start_byte] |= u8::MAX << start_bit;
    if start_byte + 1 < end_byte {
        bits[start_byte + 1..end_byte].fill(u8::MAX);
    }
    bits[end_byte] |= u8::MAX >> (7 - end_bit);
}
