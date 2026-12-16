pub(crate) use crate::EidosResult;
pub(crate) use eidos_core::EidosError;
use eidos_frame::vector::{U8Kernel, U8x, dispatch};
pub(crate) use eidos_frame::{
    LumaPolicy, LumaRows, LumaSourceKind, luma_source, min_max_luma_rows, packed_luma,
};
pub(crate) use eidos_sampling::sample_luma;

/// The smallest and largest luma of `frame`. Native rows scan on the vector
/// layer, a tight plane in chunks, stopping once the range is `0..=255`;
/// the eidos-frame rows' scalar loop ran 4-5x slower (640x480 on AVX2).
pub(crate) fn min_max_luma(frame: &crate::LumaFrame) -> EidosResult<(u8, u8)> {
    /// Bytes scanned between checks for the full range.
    const CHUNK: usize = 64 * 1024;
    let rows = luma_source(frame.as_frame(), LumaPolicy::PreferNative)?.rows()?;
    if !matches!(rows.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
        return min_max_luma_rows(&rows);
    }
    let mut range = (u8::MAX, u8::MIN);
    let mut scan = |span: &[u8]| {
        let (low, high) = dispatch(MinMax { span }).0;
        range = (range.0.min(low), range.1.max(high));
        range == (u8::MIN, u8::MAX)
    };
    if let Some(data) = rows.contiguous_data() {
        for chunk in data.chunks(CHUNK) {
            if scan(chunk) {
                break;
            }
        }
        return Ok(range);
    }
    for y in 0..rows.len() {
        let row = rows.row(y)?;
        let data = row
            .data()
            .get(..rows.width())
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "luma min/max row is shorter than visible width",
            })?;
        if scan(data) {
            break;
        }
    }
    Ok(range)
}

/// The minimum and maximum byte of `span` (`(255, 0)` when empty).
struct MinMax<'a> {
    span: &'a [u8],
}

impl U8Kernel for MinMax<'_> {
    type Output = (u8, u8);

    #[inline(always)]
    fn run<V: U8x>(self) -> (u8, u8) {
        let span = self.span;
        // Two accumulator pairs, so consecutive registers do not chain.
        let (mut low, mut high) = ([V::splat(u8::MAX); 2], [V::splat(u8::MIN); 2]);
        let mut x = 0;
        while x + 2 * V::LANES <= span.len() {
            for k in 0..2 {
                let value = V::load(&span[x + k * V::LANES..]);
                low[k] = low[k].min(value);
                high[k] = high[k].max(value);
            }
            x += 2 * V::LANES;
        }
        if x + V::LANES <= span.len() {
            let value = V::load(&span[x..]);
            low[0] = low[0].min(value);
            high[0] = high[0].max(value);
            x += V::LANES;
        }
        let mut lanes = [0u8; eidos_frame::vector::MAX_LANES];
        low[0].min(low[1]).store(&mut lanes);
        let mut result_low = lanes[..V::LANES].iter().copied().min().unwrap_or(u8::MAX);
        high[0].max(high[1]).store(&mut lanes);
        let mut result_high = lanes[..V::LANES].iter().copied().max().unwrap_or(u8::MIN);
        for &value in &span[x..] {
            result_low = result_low.min(value);
            result_high = result_high.max(value);
        }
        (result_low, result_high)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vector_min_max_matches_the_scalar_scan_at_every_length() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.filter.min_max_normalize",
                    daedalus_accel::Backend::Neon32,
                ),
                (
                    "eidos.filter.min_max_normalize",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.filter.min_max_normalize",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.filter.min_max_normalize",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.filter.min_max_normalize",
                    daedalus_accel::Backend::X86Sse2,
                ),
            ],
            || {
                for len in (0..140).chain([1000, 4097]) {
                    for fill in [None, Some(0u8), Some(255)] {
                        let span: Vec<u8> = (0..len)
                            .map(|i| fill.unwrap_or(((i * 97 + len * 13) % 251 + 2) as u8))
                            .collect();
                        let expected = (
                            span.iter().copied().min().unwrap_or(u8::MAX),
                            span.iter().copied().max().unwrap_or(u8::MIN),
                        );
                        assert_eq!(dispatch(MinMax { span: &span }).0, expected, "len {len}");
                    }
                }
            },
        );
    }
}
