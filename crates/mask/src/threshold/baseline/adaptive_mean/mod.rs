pub(crate) use super::*;
use crate::BitMaskImage;
use crate::ThresholdPolarity;

include!("impl_parts/dispatch.rs");
include!("impl_parts/radius3_radius5_runs.rs");
include!("impl_parts/compact_bitmask_runs.rs");
include!("impl_parts/packed_luma_rows.rs");
include!("impl_parts/radius3_radius5_row_runs.rs");
include!("impl_parts/compact_row_core.rs");
include!("impl_parts/bitmask_row_core.rs");

#[cfg(test)]
mod radius5_row_tests {
    use super::*;
    use crate::CompactRunImage;

    struct Rng(u64);

    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }

        fn below(&mut self, n: u64) -> u64 {
            self.next() % n
        }
    }

    /// The row as 0/1 bytes, from the compact row kernel's runs.
    fn row_bytes<const STRIDE: usize>(
        src: &[u8],
        sums: &[u16],
        width: usize,
        vertical: u32,
        offset: i16,
        polarity: ThresholdPolarity,
    ) -> Vec<u8> {
        let mut runs = CompactRunImage::new(width as u32, 1);
        runs.reserve_runs(width + 1);
        runs.begin_row(0);
        adaptive_mean_radius5_threshold_luma_row_compact_runs_u16::<STRIDE>(
            src, sums, width, vertical, offset, polarity, &mut runs,
        );
        runs.end_row(0);
        runs.finish_rows();
        let mut bytes = vec![0u8; width];
        for run in runs.row_runs(0) {
            assert!(run.start_x < run.end_x, "empty run {run:?}");
            for byte in &mut bytes[usize::from(run.start_x)..usize::from(run.end_x)] {
                assert_eq!(*byte, 0, "overlapping runs");
                *byte = 1;
            }
        }
        bytes
    }

    /// Each pixel by the rounded mean rule over its clamped 11 x `vertical`
    /// window, one at a time.
    fn oracle<const STRIDE: usize>(
        src: &[u8],
        sums: &[u16],
        width: usize,
        vertical: u32,
        offset: i16,
        polarity: ThresholdPolarity,
    ) -> Vec<u8> {
        (0..width)
            .map(|x| {
                let (window, horizontal) = adaptive_box_edge_window_u16(sums, width, 5, x);
                let value = rounded_mean_threshold_value(
                    src[x * STRIDE],
                    window,
                    horizontal.saturating_mul(vertical).max(1),
                    offset,
                );
                u8::from((value != 0) ^ (polarity == ThresholdPolarity::BinaryInv))
            })
            .collect()
    }

    fn check<const STRIDE: usize>(rng: &mut Rng, width: usize) {
        for round in 0..6 {
            let vertical = 1 + rng.below(11) as u32;
            let src: Vec<u8> = (0..width * STRIDE).map(|_| rng.next() as u8).collect();
            // Column sums near the row's own values make both outcomes
            // common; every few rounds they are uniform over the range.
            let sums: Vec<u16> = (0..width)
                .map(|x| {
                    if round % 3 == 2 {
                        rng.below(u64::from(vertical) * 255 + 1) as u16
                    } else {
                        let around = u64::from(src[x * STRIDE]) * u64::from(vertical);
                        let spread = 8 * u64::from(vertical);
                        (around + rng.below(2 * spread + 1))
                            .saturating_sub(spread)
                            .min(u64::from(vertical) * 255) as u16
                    }
                })
                .collect();
            for offset in [-300i16, -256, -255, -20, -1, 0, 1, 2, 5, 10, 40, 255, 300] {
                for polarity in [ThresholdPolarity::Binary, ThresholdPolarity::BinaryInv] {
                    let got = row_bytes::<STRIDE>(&src, &sums, width, vertical, offset, polarity);
                    let want = oracle::<STRIDE>(&src, &sums, width, vertical, offset, polarity);
                    assert_eq!(
                        got, want,
                        "stride {STRIDE} width {width} vertical {vertical} offset {offset} {polarity:?}"
                    );
                }
            }
        }
    }

    /// The radius-5 compact row (the x86, NEON and RVV interior kernels
    /// where they apply, else the scalar sliding window) gives every pixel
    /// the rounded mean rule at every width up to 80 and around the
    /// 64-pixel words and 256-pixel chunks, for strides 1 and 2.
    #[test]
    fn radius5_compact_rows_match_the_pixel_rule_at_every_width_and_tail() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.mask.threshold_adaptive_mean_radius5",
                    daedalus_accel::Backend::Neon32,
                ),
                (
                    "eidos.mask.threshold_adaptive_mean_radius5",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.mask.threshold_adaptive_mean_radius5",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.mask.threshold_adaptive_mean_radius5",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.mask.threshold_adaptive_mean_radius5",
                    daedalus_accel::Backend::X86Sse2,
                ),
            ],
            || {
                let mut rng = Rng(0x5eed_0005_ad5e_ed05);
                let widths = (0..=80).chain([127, 128, 129, 255, 256, 257, 266, 300, 513, 1001]);
                for width in widths {
                    check::<1>(&mut rng, width);
                    check::<2>(&mut rng, width);
                }
            },
        );
    }
}
