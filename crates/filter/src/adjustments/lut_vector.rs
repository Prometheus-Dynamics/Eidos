//! 256-entry byte tables over luma rows on the vector layer.

use crate::lanes::{LaneStep, load_at, run_lanes};
use eidos_core::CvBackendKind;
use eidos_frame::vector::{U8Kernel, U8x, dispatch};

/// Replaces every byte of `row` with `table[byte]` and returns the columns
/// full registers wrote and the backend that ran.
pub(super) fn lookup_row_in_place(row: &mut [u8], table: &[u8; 256]) -> (usize, CvBackendKind) {
    dispatch(Lookup { row, table })
}

struct Lookup<'a> {
    row: &'a mut [u8],
    table: &'a [u8; 256],
}

impl LaneStep for Lookup<'_> {
    #[inline(always)]
    fn step<V: U8x>(&mut self, x: usize) {
        let value = load_at::<V>(self.row, x);
        value
            .lookup256(self.table)
            .store(&mut self.row[x..x + V::LANES]);
    }
}

impl U8Kernel for Lookup<'_> {
    /// Columns written by full registers.
    type Output = usize;

    #[inline(always)]
    fn run<V: U8x>(mut self) -> usize {
        let count = self.row.len();
        run_lanes::<V, _>(&mut self, 0, count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vector_lookup_matches_the_table_for_every_value_and_tail() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.filter.gamma_correction",
                    daedalus_accel::Backend::Neon32,
                ),
                (
                    "eidos.filter.gamma_correction",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.filter.gamma_correction",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.filter.gamma_correction",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.filter.gamma_correction",
                    daedalus_accel::Backend::X86Sse2,
                ),
                (
                    "eidos.filter.log_intensity_correction",
                    daedalus_accel::Backend::Neon32,
                ),
                (
                    "eidos.filter.log_intensity_correction",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.filter.log_intensity_correction",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.filter.log_intensity_correction",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.filter.log_intensity_correction",
                    daedalus_accel::Backend::X86Sse2,
                ),
                (
                    "eidos.filter.equalize_histogram",
                    daedalus_accel::Backend::Neon32,
                ),
                (
                    "eidos.filter.equalize_histogram",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.filter.equalize_histogram",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.filter.equalize_histogram",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.filter.equalize_histogram",
                    daedalus_accel::Backend::X86Sse2,
                ),
                ("eidos.filter.apply_lut", daedalus_accel::Backend::Neon32),
                ("eidos.filter.apply_lut", daedalus_accel::Backend::Rvv),
                ("eidos.filter.apply_lut", daedalus_accel::Backend::Neon64),
                ("eidos.filter.apply_lut", daedalus_accel::Backend::X86Avx2),
                ("eidos.filter.apply_lut", daedalus_accel::Backend::X86Sse2),
            ],
            || {
                let table: [u8; 256] = core::array::from_fn(|v| (v as u8).wrapping_mul(167) ^ 0x5A);
                for len in (0..70).chain([256, 1000]) {
                    let src: Vec<u8> = (0..len).map(|i| (i * 97 + len) as u8).collect();
                    let mut row = src.clone();
                    lookup_row_in_place(&mut row, &table);
                    let expected: Vec<u8> = src.iter().map(|&v| table[v as usize]).collect();
                    assert_eq!(row, expected, "len={len}");
                }
                let mut every: Vec<u8> = (0..=255).collect();
                lookup_row_in_place(&mut every, &table);
                assert_eq!(every, table);
            },
        );
    }
}
